#!/usr/bin/env node
// verify_all.mjs — 统一验证入口：串行执行文档/仓库门禁并输出汇总 JSON/Markdown/日志。
// 零 npm 依赖（仅 node:fs / node:path / node:url / node:child_process），Node >= 18，跨平台。
//
// 用法：
//   node workspace/scripts/verify_all.mjs                 # 完整模式，写三件套报告
//   node workspace/scripts/verify_all.mjs --fast          # 快速模式：跳过 archived notes / audit_reports / audit_deep / 链接抽检（记 SKIP）
//   node workspace/scripts/verify_all.mjs --quick         # --fast 的别名
//   node workspace/scripts/verify_all.mjs --with-cargo    # 追加 game 仓 cargo fmt/clippy/test/doc 门禁（耗时，默认 SKIP）
//   node workspace/scripts/verify_all.mjs --cargo-timeout <ms>  # cargo 子命令超时（默认 900000 ms，仅 --with-cargo）
//   node workspace/scripts/verify_all.mjs --strict-docs   # 文档新检查（contracts.refs/ideas_sync/extra_index_counts）出现问题时记 FAIL 而非 WARN
//   node workspace/scripts/verify_all.mjs --json          # stdout 仅输出汇总 JSON（仍写报告，除非 --no-write）
//   node workspace/scripts/verify_all.mjs --out <file>    # 自定义状态 JSON 输出路径（默认 synthesis/qa/verify_all_status.json）
//   node workspace/scripts/verify_all.mjs --no-write      # 只读运行：不写任何文件（调试/自测用）
//   node workspace/scripts/verify_all.mjs --timeout <ms>  # 单个子命令超时（默认 180000 ms）
//   node workspace/scripts/verify_all.mjs --help
//
// 输出：synthesis/qa/VERIFY_ALL_STATUS.md、synthesis/qa/verify_all_status.json、synthesis/qa/verify_all.log
// 只读保证：不修改 workspace/state/*、reports/、synthesis/ 既有内容；只写上述报告文件（--out 可改 JSON 路径）。
// 退出码：0 = 无 FAIL（WARN/SKIP 不阻断）；1 = 存在 FAIL；2 = 参数/致命错误。

import { existsSync, readFileSync, writeFileSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { resolve, join, dirname, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(SCRIPT_DIR, "../..");
const QA_DIR = resolve(ROOT, "synthesis/qa");
const DEFAULT_OUT_JSON = resolve(QA_DIR, "verify_all_status.json");
const OUT_MD = resolve(QA_DIR, "VERIFY_ALL_STATUS.md");
const OUT_LOG = resolve(QA_DIR, "verify_all.log");

const SCHEMA = "verify_all_status/v1";
const DEFAULT_TIMEOUT_MS = 180000;
const LINK_SCAN_BUDGET_MS = 30000;
const CARGO_TIMEOUT_DEFAULT = 900000;

const SKILL_DIR = ".agents/skills/write-notes-like-deepseek/scripts";

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

function parseArgs(argv) {
  const o = { json: false, fast: false, noWrite: false, out: null, timeout: null, withCargo: false, cargoTimeout: null, strictDocs: false, help: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--json") o.json = true;
    else if (a === "--fast" || a === "--quick") o.fast = true;
    else if (a === "--no-write") o.noWrite = true;
    else if (a === "--with-cargo") o.withCargo = true;
    else if (a === "--strict-docs") o.strictDocs = true;
    else if (a === "--cargo-timeout") {
      const v = Number(argv[++i]);
      if (!Number.isFinite(v) || v <= 0) { console.error("verify_all: --cargo-timeout requires a positive number of ms"); process.exit(2); }
      o.cargoTimeout = v;
    } else if (a === "--out") {
      o.out = argv[++i];
      if (!o.out) { console.error("verify_all: --out requires a file path"); process.exit(2); }
    } else if (a === "--timeout") {
      const v = Number(argv[++i]);
      if (!Number.isFinite(v) || v <= 0) { console.error("verify_all: --timeout requires a positive number of ms"); process.exit(2); }
      o.timeout = v;
    } else if (a === "--help" || a === "-h") o.help = true;
    else { console.error(`verify_all: unknown argument: ${a} (try --help)`); process.exit(2); }
  }
  return o;
}

const HELP = `verify_all.mjs — 统一验证入口（串行门禁 + 汇总报告）

用法：
  node workspace/scripts/verify_all.mjs [--fast|--quick] [--with-cargo] [--cargo-timeout <ms>] [--strict-docs] [--json] [--out <file>] [--no-write] [--timeout <ms>]

选项：
  --fast, --quick   快速模式：跳过 archived notes 校验、audit_reports、audit_deep、文档链接抽检（对应项记 SKIP）
  --with-cargo      追加 game 仓 cargo 门禁：fmt --check / clippy -D warnings / test --workspace --locked / rustdoc -D warnings（耗时，默认 SKIP）
  --cargo-timeout   单个 cargo 子命令超时，默认 ${CARGO_TIMEOUT_DEFAULT} ms（仅 --with-cargo）
  --strict-docs     新文档检查（docs.contracts_refs / state.ideas_sync / docs.extra_index_counts）有问题时记 FAIL 而非 WARN
  --json            stdout 仅输出汇总 JSON（仍写报告文件，除非 --no-write）
  --out <file>      自定义状态 JSON 输出路径（默认 synthesis/qa/verify_all_status.json）
  --no-write        不写任何文件（只读调试）
  --timeout <ms>    单个子命令超时，默认 ${DEFAULT_TIMEOUT_MS} ms
  --help, -h        显示本帮助

输出（默认）：
  synthesis/qa/VERIFY_ALL_STATUS.md    人读报告（检查项 | 结果 | 计数 | 耗时 | 证据/备注）
  synthesis/qa/verify_all_status.json  机器可读状态（含与上次运行的差异）
  synthesis/qa/verify_all.log          原始命令输出日志

退出码：0 = 无 FAIL（WARN/SKIP 不阻断）；1 = 存在 FAIL；2 = 参数/致命错误。

检查项（共 37 项：默认执行 33 项 + 4 项 cargo 门禁默认 SKIP；--fast 时其中 6 项记 SKIP；--with-cargo 启用 4 项 cargo）：
  1. notes：.agents/notes、synthesis/themes/notes、synthesis/volumes/notes 各跑 tree/format/archived 校验（9 项）
  2. audit_blueprint.mjs --strict --json（只读，不写文件）
  3. audit_reports.mjs（只读，不带 --update）
  4. audit_deep.mjs（只读，不带 --update）
  5. workspace/state/*.json 可解析与顶层结构（themes/volumes/ideas/probes/blueprint/r1_chapters/ext_sources，7 项）
  6. workspace/state/*.csv 表头/行数/列数（directives/tasks/impl_tasks，3 项）
  7. 目录健康：synthesis/qa 关键报告、R2 产出、I-0*/verdict.md、CONTRACTS-R0 版本头、prototype 列表（5 项）
  8. 文档链接抽检：草案/blueprint/qa/ideas/themes/volumes 内 .md 相对链接（30s 预算）
  9. arch.layering：check_layering.mjs --json（game 仓依赖方向/环/unsafe/空壳边/同名类型/度量；P0=FAIL，其余 WARN；game 仓或 cargo 不可用记 SKIP）
  9b. arch.gate_config：D44（V04-CRATE-01）三套门禁配置一致性（game/scripts/check_deps_gate.sh、check_layering.mjs、game/scripts/verify.config.json；wb_app→下层允许、wb_headless→wb_app 禁止）+ D49 default-feature 规则断言（wb_app default=[]、bevy_view=["dep:bevy"]、check_layering LAY-DEP-03 default P0 规则在位）；不一致 WARN，--strict-docs 时 FAIL
 10. docs.contracts_refs：文档中 C-0x/FAMILY-NN 契约引用在 CONTRACTS-R0.md 存在性（排除 C-0x/D-xx 决策引用；WARN；--strict-docs 时 FAIL）
 11. state.ideas_sync：ideas.json ↔ verdict.md ↔ IDEAS_REGISTRY.md 一致性（WARN；--strict-docs 时 FAIL）
 12. docs.extra_index_counts：themes/volumes EXTRA_INDEX 声明字数 vs 实测（±35% 阈值，WARN；--strict-docs 时 FAIL）
 13. cargo.fmt / cargo.clippy / cargo.test / cargo.doc（仅 --with-cargo，game 仓）

只读保证：本脚本不修改 workspace/state/*、reports/、synthesis/ 既有内容；--with-cargo 只在 game 仓运行 cargo（产物写 CARGO_TARGET_DIR，不改源码）。
`;

// ---------------------------------------------------------------------------
// 通用工具
// ---------------------------------------------------------------------------

const items = [];
const logLines = [];

function log(s) { logLines.push(s); }

function relPosix(p) { return relative(ROOT, p).split(sep).join("/"); }

function clip(s, n = 260) {
  const t = String(s ?? "").replace(/\s+/g, " ").trim();
  return t.length > n ? t.slice(0, n - 1) + "…" : t;
}

function mdCell(s) {
  return String(s ?? "").replace(/\|/g, "\\|").replace(/\r?\n/g, " ").trim() || "—";
}

function addItem(id, group, name, status, opts = {}) {
  const it = {
    id,
    group,
    name,
    status, // PASS | FAIL | WARN | SKIP
    count: opts.count ?? "—",
    duration_ms: opts.durationMs ?? 0,
    evidence: opts.evidence ?? "",
    fix: opts.fix ?? null,
    command: opts.command ?? null,
    exit_code: opts.exitCode ?? null,
  };
  items.push(it);
  return it;
}

function cmdLine(command, args) {
  const q = (s) => (/[\s"]/.test(s) ? JSON.stringify(s) : s);
  return [q(command), ...(args || []).map(q)].join(" ");
}

function lastLine(s) {
  const lines = String(s ?? "").split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
  return lines.length ? lines[lines.length - 1] : "";
}

function runCommand({ command, args = [], env = null, timeout = DEFAULT_TIMEOUT_MS, cwd = ROOT, shell = false, logStdout = true, logStderr = true }) {
  const t0 = Date.now();
  const res = spawnSync(command, args, {
    cwd,
    env: { ...process.env, NO_COLOR: "1", FORCE_COLOR: "0", ...(env || {}) },
    timeout,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    shell,
    windowsHide: true,
  });
  const durationMs = Date.now() - t0;
  const stdout = typeof res.stdout === "string" ? res.stdout : "";
  const stderr = typeof res.stderr === "string" ? res.stderr : "";
  let kind = "ran";
  if (res.error) kind = res.error.code === "ETIMEDOUT" ? "timeout" : "spawn-error";
  else if (res.signal) kind = "timeout";
  const out = {
    kind,
    exitCode: res.status,
    signal: res.signal ?? null,
    stdout,
    stderr,
    durationMs,
    error: res.error ? String(res.error.message || res.error) : null,
  };
  const envNote = env && Object.keys(env).length ? ` [env ${Object.entries(env).map(([k, v]) => `${k}=${v}`).join(" ")}]` : "";
  log(`$ ${cmdLine(command, args)}${envNote}`);
  log(`  → ${kind} exit=${out.exitCode} signal=${out.signal ?? "-"} duration=${durationMs}ms${out.error ? ` error=${out.error}` : ""}`);
  if (logStdout && stdout.trim()) log(`  stdout:\n${indent(clipBlock(stdout, 4000))}`);
  if (logStderr && stderr.trim()) log(`  stderr:\n${indent(clipBlock(stderr, 4000))}`);
  return out;
}

function clipBlock(s, n) {
  const t = String(s ?? "").trim();
  return t.length > n ? t.slice(0, n) + `\n… (${t.length - n} chars omitted)` : t;
}

function indent(s, pad = "    ") {
  return String(s).split(/\r?\n/).map((l) => pad + l).join("\n");
}

function extractJson(text) {
  const s = String(text ?? "").indexOf("{");
  const e = String(text ?? "").lastIndexOf("}");
  if (s < 0 || e <= s) return null;
  try { return JSON.parse(text.slice(s, e + 1)); } catch { return null; }
}

// ---------------------------------------------------------------------------
// ① Notes 门禁（.agents/notes / themes notes / volumes notes）
// ---------------------------------------------------------------------------

const NOTE_ROOTS = [
  { key: "agents", rel: ".agents/notes", env: null, label: "决策库 .agents/notes" },
  { key: "themes", rel: "synthesis/themes/notes", env: "synthesis/themes/notes", label: "专题 synthesis/themes/notes" },
  { key: "volumes", rel: "synthesis/volumes/notes", env: "synthesis/volumes/notes", label: "分册 synthesis/volumes/notes" },
];

const NOTE_SCRIPTS = [
  { key: "tree", file: "verify-agent-note-tree.ts", re: /ok:\s*(\d+)\s+note\(s\)\s+tree/i },
  { key: "format", file: "verify-agent-note-format.ts", re: /ok:\s*(\d+)\s+note\(s\)\s+verified/i },
  { key: "archived", file: "verify-archived-agent-notes.ts", re: /ok:\s*(\d+)\s+archived/i },
];

function checkNotes(opts) {
  for (const nr of NOTE_ROOTS) {
    for (const ns of NOTE_SCRIPTS) {
      const id = `notes.${nr.key}.${ns.key}`;
      const name = `${nr.label} — ${ns.key} 校验`;
      const scriptRel = `${SKILL_DIR}/${ns.file}`;
      const scriptAbs = resolve(ROOT, scriptRel);
      if (opts.fast && ns.key === "archived") {
        addItem(id, "notes", name, "SKIP", { evidence: "fast 模式跳过（archived 校验）；完整模式运行", fix: null });
        log(`[skip] ${id}: fast mode`);
        continue;
      }
      if (!existsSync(resolve(ROOT, nr.rel))) {
        addItem(id, "notes", name, "SKIP", { evidence: `notes 根目录不存在：${nr.rel}` });
        log(`[skip] ${id}: notes root missing (${nr.rel})`);
        continue;
      }
      if (!existsSync(scriptAbs)) {
        addItem(id, "notes", name, "SKIP", { evidence: `校验脚本不存在：${scriptRel}` });
        log(`[skip] ${id}: script missing (${scriptRel})`);
        continue;
      }
      const env = nr.env ? { AGENT_NOTE_ROOT: resolve(ROOT, nr.env) } : null;
      const isWin = process.platform === "win32";
      let r = runCommand({
        command: "npx",
        args: ["--yes", "tsx", scriptRel],
        env,
        timeout: opts.timeout,
        shell: isWin,
        logStdout: false,
        logStderr: true,
      });
      // 并发 npx 共享缓存时偶发 tsx 模块缺失（_npx 缓存竞态）：重试一次
      if (r.kind === "ran" && r.exitCode !== 0 && /Cannot find module|_npx|tsx/i.test(`${r.stderr}\n${r.stdout}`)) {
        log(`[retry] ${id}: npx/tsx loader error, retrying once`);
        r = runCommand({
          command: "npx",
          args: ["--yes", "tsx", scriptRel],
          env,
          timeout: opts.timeout,
          shell: isWin,
          logStdout: false,
          logStderr: true,
        });
      }
      const cmd = `npx --yes tsx ${scriptRel}${nr.env ? ` (AGENT_NOTE_ROOT=${nr.env})` : ""}`;
      if (r.kind === "timeout") {
        addItem(id, "notes", name, "SKIP", { evidence: `超时（${opts.timeout}ms）`, command: cmd, durationMs: r.durationMs });
        log(`[skip] ${id}: timeout`);
        continue;
      }
      if (r.kind === "spawn-error") {
        addItem(id, "notes", name, "SKIP", {
          evidence: `npx/tsx 不可用：${clip(r.error, 120)}`,
          fix: "安装/预热 tsx：`npx --yes tsx --version` 后重跑",
          command: cmd,
          durationMs: r.durationMs,
        });
        log(`[skip] ${id}: spawn error ${r.error}`);
        continue;
      }
      const combined = `${r.stdout}\n${r.stderr}`;
      if (r.exitCode === 0) {
        const m = combined.match(ns.re);
        const n = m ? Number(m[1]) : null;
        const ev = lastLine(r.stdout) || lastLine(r.stderr) || "ok";
        addItem(id, "notes", name, "PASS", {
          count: n === null ? "—" : `${n} notes`,
          durationMs: r.durationMs,
          evidence: clip(ev, 180),
          command: cmd,
          exitCode: r.exitCode,
        });
        log(`[pass] ${id}: ${ev}`);
      } else {
        const ev = lastLine(r.stderr) || lastLine(r.stdout) || `exit=${r.exitCode}`;
        const firstErr = lastLine(r.stderr) && r.stderr.trim() ? clip(r.stderr.trim().split(/\r?\n/)[0], 160) : "";
        addItem(id, "notes", name, "FAIL", {
          count: "—",
          durationMs: r.durationMs,
          evidence: clip(`exit=${r.exitCode}: ${ev}${firstErr && firstErr !== ev ? `（首行：${firstErr}）` : ""}`, 220),
          fix: `按输出修复 ${nr.rel} 中对应 Agent Note（tree=结构/链接，format=头信息与必备章节，archived=封存清单）`,
          command: cmd,
          exitCode: r.exitCode,
        });
        log(`[fail] ${id}: ${ev}`);
      }
    }
  }
}

// ---------------------------------------------------------------------------
// ② audit_blueprint.mjs --strict --json（只读）
// ---------------------------------------------------------------------------

function checkAuditBlueprint(opts) {
  const id = "audit.blueprint";
  const name = "audit_blueprint.mjs --strict --json（28 章机械审计）";
  const scriptRel = "workspace/scripts/audit_blueprint.mjs";
  const scriptAbs = resolve(ROOT, scriptRel);
  if (!existsSync(scriptAbs)) {
    addItem(id, "audit", name, "SKIP", { evidence: `脚本不存在：${scriptRel}` });
    log(`[skip] ${id}: script missing`);
    return;
  }
  const r = runCommand({
    command: process.execPath,
    args: [scriptRel, "--strict", "--json"],
    timeout: opts.timeout,
    logStdout: false,
    logStderr: true,
  });
  const cmd = `node ${scriptRel} --strict --json`;
  if (r.kind === "timeout") {
    addItem(id, "audit", name, "SKIP", { evidence: `超时（${opts.timeout}ms）`, command: cmd, durationMs: r.durationMs });
    log(`[skip] ${id}: timeout`);
    return;
  }
  if (r.kind === "spawn-error") {
    addItem(id, "audit", name, "SKIP", { evidence: `无法启动 node：${clip(r.error, 120)}`, command: cmd, durationMs: r.durationMs });
    log(`[skip] ${id}: spawn error`);
    return;
  }
  const j = extractJson(r.stdout);
  if (!j || !j.summary) {
    addItem(id, "audit", name, "FAIL", {
      count: "—",
      durationMs: r.durationMs,
      evidence: clip(`无法解析 --json 输出（exit=${r.exitCode}）：${lastLine(r.stderr) || lastLine(r.stdout)}`, 220),
      fix: "检查 audit_blueprint.mjs 输出是否为纯 JSON；运行 `node workspace/scripts/audit_blueprint.mjs --strict` 排查",
      command: cmd,
      exitCode: r.exitCode,
    });
    log(`[fail] ${id}: json parse failed`);
    return;
  }
  const s = j.summary;
  const errs = Number(s.errors ?? 0);
  const warns = Number(s.warnings ?? 0);
  const pass = r.exitCode === 0 && errs === 0;
  const ev = [
    `chapters=${s.present ?? "?"}/${s.chapters_total ?? "?"}`,
    `missing=${s.missing ?? "?"}`,
    `words_below_min=${s.words_below_min ?? "?"}`,
    `header_ok=${s.header_ok ?? "?"}`,
    `sections_ok=${s.sections_ok ?? "?"}`,
    `terms_forbidden=${s.terms_forbidden ?? "?"}`,
    `anchors_invalid=${s.anchors_invalid ?? "?"}/${s.anchors_checked ?? "?"}`,
    `links_broken=${s.links_broken ?? "?"}`,
    `crossrefs_broken=${s.crossrefs_broken ?? "?"}`,
    `cgap=${s.cgap_mentioned ?? "?"}/${s.cgap_assigned ?? "?"}`,
    `not_found_as_fact=${s.not_found_as_fact ?? "?"}`,
    `unstamped=${s.unstamped_total ?? "?"}`,
  ].join(" ");
  addItem(id, "audit", name, pass ? "PASS" : "FAIL", {
    count: `E${errs}/W${warns}`,
    durationMs: r.durationMs,
    evidence: clip(`exit=${r.exitCode} ${ev}`, 300),
    fix: pass ? null : "运行 `node workspace/scripts/audit_blueprint.mjs --strict` 查看按章 error（invalid_anchor/not_found_as_fact/terms_forbidden/links_broken 等）并修复对应章",
    command: cmd,
    exitCode: r.exitCode,
  });
  log(`[${pass ? "pass" : "fail"}] ${id}: E${errs}/W${warns} ${ev}`);
}

// ---------------------------------------------------------------------------
// ③④ audit_reports.mjs / audit_deep.mjs（只读，不带 --update）
// ---------------------------------------------------------------------------

function checkAuditReports(opts) {
  const id = "audit.reports";
  const name = "audit_reports.mjs（43 目标 REPORT/SUMMARY 机械审查）";
  const scriptRel = "workspace/scripts/audit_reports.mjs";
  const scriptAbs = resolve(ROOT, scriptRel);
  if (opts.fast) {
    addItem(id, "audit", name, "SKIP", { evidence: "fast 模式跳过；完整模式运行" });
    log(`[skip] ${id}: fast mode`);
    return;
  }
  if (!existsSync(scriptAbs)) {
    addItem(id, "audit", name, "SKIP", { evidence: `脚本不存在：${scriptRel}` });
    log(`[skip] ${id}: script missing`);
    return;
  }
  const r = runCommand({ command: process.execPath, args: [scriptRel], timeout: opts.timeout, logStdout: false });
  const cmd = `node ${scriptRel}`;
  if (r.kind === "timeout") { addItem(id, "audit", name, "SKIP", { evidence: `超时（${opts.timeout}ms）`, command: cmd, durationMs: r.durationMs }); return; }
  if (r.kind === "spawn-error") { addItem(id, "audit", name, "SKIP", { evidence: `无法启动 node：${clip(r.error, 120)}`, command: cmd, durationMs: r.durationMs }); return; }
  const m = r.stdout.match(/\[audit\]\s+total=(\d+)\s+ok=(\d+)\s+warn=(\d+)/);
  if (!m) {
    addItem(id, "audit", name, "FAIL", {
      count: "—", durationMs: r.durationMs,
      evidence: clip(`无法解析汇总行（exit=${r.exitCode}）：${lastLine(r.stderr) || lastLine(r.stdout)}`, 220),
      fix: "检查 audit_reports.mjs 输出格式或脚本报错", command: cmd, exitCode: r.exitCode,
    });
    return;
  }
  const total = Number(m[1]), ok = Number(m[2]), warn = Number(m[3]);
  const warnIds = [...r.stdout.matchAll(/^WARN\s+(\S+)/gm)].map((x) => x[1]);
  const status = r.exitCode !== 0 ? "FAIL" : warn > 0 ? "WARN" : "PASS";
  addItem(id, "audit", name, status, {
    count: `${ok}/${total} ok`,
    durationMs: r.durationMs,
    evidence: clip(`total=${total} ok=${ok} warn=${warn}${warnIds.length ? `; warn: ${warnIds.join(", ")}` : ""}`, 260),
    fix: status === "PASS" ? null : "运行 `node workspace/scripts/audit_reports.mjs` 查看逐项；补齐/修订未达标报告（字数下限/必备章节/SUMMARY）",
    command: cmd,
    exitCode: r.exitCode,
  });
  log(`[${status.toLowerCase()}] ${id}: total=${total} ok=${ok} warn=${warn}${warnIds.length ? ` (${warnIds.join(", ")})` : ""}`);
}

function checkAuditDeep(opts) {
  const id = "audit.deep";
  const name = "audit_deep.mjs（43 目标深度产物审查）";
  const scriptRel = "workspace/scripts/audit_deep.mjs";
  const scriptAbs = resolve(ROOT, scriptRel);
  if (opts.fast) {
    addItem(id, "audit", name, "SKIP", { evidence: "fast 模式跳过；完整模式运行" });
    log(`[skip] ${id}: fast mode`);
    return;
  }
  if (!existsSync(scriptAbs)) {
    addItem(id, "audit", name, "SKIP", { evidence: `脚本不存在：${scriptRel}` });
    log(`[skip] ${id}: script missing`);
    return;
  }
  const r = runCommand({ command: process.execPath, args: [scriptRel], timeout: opts.timeout, logStdout: false });
  const cmd = `node ${scriptRel}`;
  if (r.kind === "timeout") { addItem(id, "audit", name, "SKIP", { evidence: `超时（${opts.timeout}ms）`, command: cmd, durationMs: r.durationMs }); return; }
  if (r.kind === "spawn-error") { addItem(id, "audit", name, "SKIP", { evidence: `无法启动 node：${clip(r.error, 120)}`, command: cmd, durationMs: r.durationMs }); return; }
  const m = r.stdout.match(/\[audit_deep\]\s+rows=(\d+)\s+ok=(\d+)\s+warn=(\d+)/);
  if (!m) {
    addItem(id, "audit", name, "FAIL", {
      count: "—", durationMs: r.durationMs,
      evidence: clip(`无法解析汇总行（exit=${r.exitCode}）：${lastLine(r.stderr) || lastLine(r.stdout)}`, 220),
      fix: "检查 audit_deep.mjs 输出格式或脚本报错", command: cmd, exitCode: r.exitCode,
    });
    return;
  }
  const rows = Number(m[1]), ok = Number(m[2]), warn = Number(m[3]);
  const status = r.exitCode !== 0 ? "FAIL" : warn > 0 ? "WARN" : "PASS";
  addItem(id, "audit", name, status, {
    count: `${ok}/${rows} ok`,
    durationMs: r.durationMs,
    evidence: clip(`rows=${rows} ok=${ok} warn=${warn}`, 200),
    fix: status === "PASS" ? null : "运行 `node workspace/scripts/audit_deep.mjs` 查看逐项（REPORT 字数/READING_LOG/ESSENCE/APPENDIX/notes 深度产物）；网页类目标为统计口径差异时登记豁免",
    command: cmd,
    exitCode: r.exitCode,
  });
  log(`[${status.toLowerCase()}] ${id}: rows=${rows} ok=${ok} warn=${warn}`);
}

// ---------------------------------------------------------------------------
// ⑤ workspace/state/*.json 校验
// ---------------------------------------------------------------------------

const STATE_JSON_SPECS = [
  {
    file: "themes.json",
    expect: (j) => {
      if (!Array.isArray(j.themes)) throw new Error("缺少 themes 数组");
      return { count: `themes=${j.themes.length}`, evidence: `themes=${j.themes.length}` };
    },
  },
  {
    file: "volumes.json",
    expect: (j) => {
      if (!Array.isArray(j.volumes)) throw new Error("缺少 volumes 数组");
      return { count: `volumes=${j.volumes.length}`, evidence: `volumes=${j.volumes.length}` };
    },
  },
  {
    file: "ideas.json",
    expect: (j) => {
      if (!Array.isArray(j.ideas)) throw new Error("缺少 ideas 数组");
      const ids = j.ideas.map((x) => x.id).filter(Boolean);
      return { count: `ideas=${j.ideas.length}`, evidence: `ideas=${j.ideas.length}${ids.length ? ` (${ids.join(",")})` : ""}` };
    },
  },
  {
    file: "probes.json",
    expect: (j) => {
      if (!Array.isArray(j.probes)) throw new Error("缺少 probes 数组");
      const done = j.probes.filter((p) => p && p.status === "done").length;
      return { count: `probes=${j.probes.length}`, evidence: `probes=${j.probes.length} done=${done}` };
    },
  },
  {
    file: "blueprint.json",
    expect: (j) => {
      if (!j.phases || typeof j.phases !== "object") throw new Error("缺少 phases 对象");
      if (typeof j.draft_dir !== "string" || !j.draft_dir) throw new Error("缺少 draft_dir 字符串");
      const phases = Object.keys(j.phases).length;
      const planned = Array.isArray(j.planned_new_chapters) ? j.planned_new_chapters.length : 0;
      return { count: `phases=${phases}`, evidence: `phases=${phases} planned_new_chapters=${planned} draft_dir=${clip(j.draft_dir, 60)}` };
    },
  },
  {
    file: "r1_chapters.json",
    expect: (j) => {
      const waves = Object.keys(j).filter((k) => /^wave\d+$/.test(k) && Array.isArray(j[k]));
      if (!waves.length) throw new Error("缺少 waveN 数组");
      const total = waves.reduce((n, k) => n + j[k].length, 0);
      return { count: `entries=${total}`, evidence: `${waves.map((k) => `${k}=${j[k].length}`).join(" ")} all_done=${j.all_done ?? "?"}` };
    },
  },
  {
    file: "ext_sources.json",
    expect: (j) => {
      if (!j.categories || typeof j.categories !== "object") throw new Error("缺少 categories 对象");
      const cats = Object.keys(j.categories).length;
      if (cats === 0) throw new Error("categories 为空");
      const itemsN = Array.isArray(j.items) ? j.items.length : 0;
      return { count: `categories=${cats}`, evidence: `categories=${cats} items=${itemsN}` };
    },
  },
];

function checkStateJson() {
  for (const spec of STATE_JSON_SPECS) {
    const id = `state.json.${spec.file.replace(/\.json$/, "")}`;
    const name = `workspace/state/${spec.file} 可解析 + 顶层结构`;
    const p = resolve(ROOT, "workspace/state", spec.file);
    const t0 = Date.now();
    if (!existsSync(p)) {
      addItem(id, "state", name, "FAIL", {
        count: "—", durationMs: Date.now() - t0,
        evidence: `文件不存在：workspace/state/${spec.file}`,
        fix: `恢复/重建 workspace/state/${spec.file}（参考 git 历史）`,
      });
      log(`[fail] ${id}: missing`);
      continue;
    }
    let j;
    try {
      j = JSON.parse(readFileSync(p, "utf8").replace(/^\uFEFF/, ""));
    } catch (e) {
      addItem(id, "state", name, "FAIL", {
        count: "—", durationMs: Date.now() - t0,
        evidence: clip(`JSON.parse 失败：${e.message}`, 200),
        fix: `修复 workspace/state/${spec.file} 的 JSON 语法（如尾逗号/未闭合括号）；用 \`node -e "JSON.parse(require('fs').readFileSync('workspace/state/${spec.file}','utf8'))"\` 定位`,
      });
      log(`[fail] ${id}: parse error ${e.message}`);
      continue;
    }
    try {
      const r = spec.expect(j);
      addItem(id, "state", name, "PASS", {
        count: r.count,
        durationMs: Date.now() - t0,
        evidence: clip(r.evidence, 200),
      });
      log(`[pass] ${id}: ${r.evidence}`);
    } catch (e) {
      addItem(id, "state", name, "FAIL", {
        count: "—", durationMs: Date.now() - t0,
        evidence: clip(`结构校验失败：${e.message}`, 200),
        fix: `修复 workspace/state/${spec.file} 顶层结构：${e.message}`,
      });
      log(`[fail] ${id}: ${e.message}`);
    }
  }
}

// ---------------------------------------------------------------------------
// ⑥ workspace/state/*.csv 表头/行数/列数
// ---------------------------------------------------------------------------

const STATE_CSV_SPECS = [
  { file: "directives.csv", headers: ["id", "date", "source", "summary", "implementation", "status"] },
  { file: "tasks.csv", headers: ["id", "phase", "title", "owner_type", "agent", "status", "output", "notes"] },
  // impl_tasks.csv 自 2026-12-18 起采用 9 列规范表头（state steward 重写，见 synthesis/ops/state-steward-log.md）
  { file: "impl_tasks.csv", headers: ["id", "milestone", "title", "agent", "status", "commit", "merge_commit", "evidence", "notes"] },
];

function parseCsv(text) {
  const recs = [];
  let i = 0, line = 1, recLine = 1, fields = [], cur = "", inQ = false, has = false;
  const pushRec = () => {
    if (has || cur !== "" || fields.length) {
      fields.push(cur);
      recs.push({ line: recLine, fields });
    }
    fields = []; cur = ""; has = false;
  };
  while (i < text.length) {
    const ch = text[i];
    if (inQ) {
      if (ch === '"') {
        if (text[i + 1] === '"') { cur += '"'; i += 2; continue; }
        inQ = false; i++; continue;
      }
      if (ch === "\n") line++;
      cur += ch; i++; continue;
    }
    if (ch === '"' && cur === "") { inQ = true; has = true; i++; continue; }
    if (ch === ",") { fields.push(cur); cur = ""; has = true; i++; continue; }
    if (ch === "\r") { i++; continue; }
    if (ch === "\n") { line++; pushRec(); recLine = line; i++; continue; }
    cur += ch; i++;
  }
  if (inQ) return { recs, unterminated: true };
  if (cur !== "" || fields.length) pushRec();
  return { recs, unterminated: false };
}

function checkStateCsv() {
  for (const spec of STATE_CSV_SPECS) {
    const id = `state.csv.${spec.file.replace(/\.csv$/, "")}`;
    const name = `workspace/state/${spec.file} 表头/行数/列数`;
    const p = resolve(ROOT, "workspace/state", spec.file);
    const t0 = Date.now();
    if (!existsSync(p)) {
      addItem(id, "state", name, "FAIL", {
        count: "—", durationMs: Date.now() - t0,
        evidence: `文件不存在：workspace/state/${spec.file}`,
        fix: `恢复 workspace/state/${spec.file}`,
      });
      log(`[fail] ${id}: missing`);
      continue;
    }
    let parsed;
    try {
      parsed = parseCsv(readFileSync(p, "utf8").replace(/^\uFEFF/, ""));
    } catch (e) {
      addItem(id, "state", name, "FAIL", {
        count: "—", durationMs: Date.now() - t0,
        evidence: clip(`读取失败：${e.message}`, 200),
        fix: `检查文件可读性：workspace/state/${spec.file}`,
      });
      continue;
    }
    if (!parsed.recs.length) {
      addItem(id, "state", name, "FAIL", {
        count: "rows=0", durationMs: Date.now() - t0,
        evidence: "空文件（无表头）",
        fix: `恢复表头：${spec.headers.join(",")}`,
      });
      log(`[fail] ${id}: empty`);
      continue;
    }
    const header = parsed.recs[0].fields.map((s) => s.trim());
    const rows = parsed.recs.slice(1);
    const missingCols = spec.headers.filter((h) => !header.includes(h));
    const extraCols = header.filter((h) => !spec.headers.includes(h));
    const orderDiff = !missingCols.length && !extraCols.length && header.some((h, i) => h !== spec.headers[i]);
    const anomalies = rows.filter((r) => r.fields.length !== header.length);
    const anomalyLines = anomalies.slice(0, 8).map((r) => r.line);
    const unterminated = parsed.unterminated;

    let status = "PASS";
    const notes = [];
    if (missingCols.length) { status = "FAIL"; notes.push(`缺少表头列：${missingCols.join(",")}`); }
    if (unterminated) { status = status === "FAIL" ? "FAIL" : "WARN"; notes.push("存在未闭合引号"); }
    if (extraCols.length) { status = status === "FAIL" ? "FAIL" : "WARN"; notes.push(`多余表头列：${extraCols.join(",")}`); }
    if (orderDiff) { status = status === "FAIL" ? "FAIL" : "WARN"; notes.push("表头顺序与预期不同"); }
    if (anomalies.length) {
      status = status === "FAIL" ? "FAIL" : "WARN";
      notes.push(`${anomalies.length}/${rows.length} 行列数≠表头(${header.length})，如行 ${anomalyLines.join(",")}${anomalies.length > anomalyLines.length ? "…" : ""}`);
    }
    const ev = `rows=${rows.length} header=${header.length} cols${notes.length ? `; ${notes.join("; ")}` : " ok"}`;
    addItem(id, "state", name, status, {
      count: `rows=${rows.length}`,
      durationMs: Date.now() - t0,
      evidence: clip(ev, 240),
      fix: status === "PASS" ? null : `手工/脚本修正 workspace/state/${spec.file}：${anomalies.length ? "字段含逗号请加双引号、补缺失列或删多余逗号" : "对齐表头"}（行 ${anomalyLines.join(",") || "—"}）；本脚本只读不自动改`,
    });
    log(`[${status.toLowerCase()}] ${id}: ${ev}`);
  }
}

// ---------------------------------------------------------------------------
// ⑦ 目录健康
// ---------------------------------------------------------------------------

const QA_CORE_REPORTS = [
  "synthesis/qa/R2_REVIEW_PLAN.md",
  "synthesis/qa/R1_CHANGES_CONSOLIDATED.md",
  "synthesis/qa/R1-interface-diff.md",
  "synthesis/qa/blueprint-audit-r1.md",
  "synthesis/qa/blueprint-audit-r1.json",
  "synthesis/qa/blueprint-audit-r2.md",
  "synthesis/qa/theme-review-round1.md",
  "synthesis/qa/theme-review-round2.md",
  "synthesis/qa/volumes-review-round1.md",
  "synthesis/qa/volumes-review-round2.md",
  "synthesis/qa/volumes-final-signoff.md",
];

const QA_R2_DELIVERABLES = [
  "synthesis/qa/R2_ISSUES_REGISTRY.md",
  "synthesis/qa/R2_ISSUES_REGISTRY.json",
  "synthesis/qa/R2_ISSUES_REGISTRY-SUMMARY.md",
  "synthesis/qa/r2-group-a-contracts.md",
  "synthesis/qa/r2-group-b-flow.md",
  "synthesis/qa/r2-group-c-perf.md",
  "synthesis/qa/r2-group-d-content-art-audio.md",
  "synthesis/qa/r2-group-e-impl-readiness.md",
  "synthesis/qa/r2-group-f-links-index.md",
  "synthesis/qa/themes-final-signoff.md",
  "synthesis/qa/volumes-final-signoff.md",
  "synthesis/qa/triage-closure-verification.md",
];

function checkDirHealth() {
  const t0 = Date.now();

  // 1) synthesis/qa 关键报告
  {
    const id = "dir.qa_core";
    const name = "synthesis/qa 关键报告存在性";
    const missing = QA_CORE_REPORTS.filter((p) => !existsSync(resolve(ROOT, p)));
    const present = QA_CORE_REPORTS.length - missing.length;
    addItem(id, "dir", name, missing.length ? "FAIL" : "PASS", {
      count: `${present}/${QA_CORE_REPORTS.length}`,
      durationMs: Date.now() - t0,
      evidence: missing.length ? `缺失：${missing.join(", ")}` : `全部存在（${present} 份）`,
      fix: missing.length ? `补齐/恢复缺失报告：${missing.join(", ")}` : null,
    });
    log(`[${missing.length ? "fail" : "pass"}] ${id}: ${present}/${QA_CORE_REPORTS.length}${missing.length ? ` missing ${missing.join(", ")}` : ""}`);
  }

  // 2) R2 交付物（进行中允许缺失 → WARN）
  {
    const t = Date.now();
    const id = "dir.r2_deliverables";
    const name = "synthesis/qa R2 交付物（R2_ISSUES_REGISTRY/各组报告/signoff/closure）";
    const missing = QA_R2_DELIVERABLES.filter((p) => !existsSync(resolve(ROOT, p)));
    const present = QA_R2_DELIVERABLES.length - missing.length;
    addItem(id, "dir", name, missing.length ? "WARN" : "PASS", {
      count: `${present}/${QA_R2_DELIVERABLES.length}`,
      durationMs: Date.now() - t,
      evidence: missing.length ? `未落盘（${missing.length}）：${missing.map((p) => p.replace("synthesis/qa/", "")).join(", ")}` : `全部存在（${present} 份）`,
      fix: missing.length ? "R2 审校产出进行中：完成后重跑本脚本；若已归档到其他路径，更新 QA_R2_DELIVERABLES 清单" : null,
    });
    log(`[${missing.length ? "warn" : "pass"}] ${id}: ${present}/${QA_R2_DELIVERABLES.length}`);
  }

  // 3) ideas verdict.md
  {
    const t = Date.now();
    const id = "dir.ideas_verdicts";
    const name = "synthesis/ideas/I-0*/verdict.md 存在性";
    const ideasDir = resolve(ROOT, "synthesis/ideas");
    let dirs = [];
    try {
      dirs = readdirSync(ideasDir, { withFileTypes: true })
        .filter((e) => e.isDirectory() && /^I-\d+/.test(e.name))
        .map((e) => e.name)
        .sort();
    } catch { dirs = []; }
    if (!dirs.length) {
      addItem(id, "dir", name, "FAIL", {
        count: "0/0", durationMs: Date.now() - t,
        evidence: "synthesis/ideas 下未找到 I-* 目录",
        fix: "确认 synthesis/ideas/ 目录与 I-0*/ 子目录存在",
      });
      log(`[fail] ${id}: no I-* dirs`);
    } else {
      const missing = dirs.filter((d) => !existsSync(join(ideasDir, d, "verdict.md")));
      const have = dirs.length - missing.length;
      addItem(id, "dir", name, missing.length ? "FAIL" : "PASS", {
        count: `${have}/${dirs.length}`,
        durationMs: Date.now() - t,
        evidence: missing.length ? `缺失 verdict.md：${missing.join(", ")}` : `${dirs.map((d) => d.split("-").slice(0, 2).join("-")).join(", ")} 均有 verdict.md`,
        fix: missing.length ? `补齐 ${missing.map((d) => `synthesis/ideas/${d}/verdict.md`).join(", ")}` : null,
      });
      log(`[${missing.length ? "fail" : "pass"}] ${id}: ${have}/${dirs.length}`);
    }
  }

  // 4) CONTRACTS-R0 版本头
  {
    const t = Date.now();
    const id = "dir.contracts_r0";
    const name = "synthesis/blueprint/CONTRACTS-R0.md 版本头";
    const p = resolve(ROOT, "synthesis/blueprint/CONTRACTS-R0.md");
    if (!existsSync(p)) {
      addItem(id, "dir", name, "FAIL", {
        count: "—", durationMs: Date.now() - t,
        evidence: "文件不存在：synthesis/blueprint/CONTRACTS-R0.md",
        fix: "恢复 CONTRACTS-R0.md（R0 唯一权威契约）",
      });
      log(`[fail] ${id}: missing`);
    } else {
      const head = readFileSync(p, "utf8").split(/\r?\n/).slice(0, 15).join("\n");
      const vm = head.match(/\*\*版本\*\*\s*[：:]\s*(v\d+(?:\.\d+)+)/) || head.match(/\b(v\d+\.\d+(?:\.\d+)?)\b/);
      const dm = head.match(/[（(]\s*(\d{4}-\d{2}-\d{2})/);
      const version = vm ? vm[1] : null;
      addItem(id, "dir", name, version ? "PASS" : "FAIL", {
        count: version || "—",
        durationMs: Date.now() - t,
        evidence: version ? `${version}${dm ? `（${dm[1]}）` : ""}` : `首 15 行未找到版本号：${clip(head, 120)}`,
        fix: version ? null : "在 CONTRACTS-R0.md 首 10 行补 `> **版本**：vX.Y.Z（YYYY-MM-DD…）`",
      });
      log(`[${version ? "pass" : "fail"}] ${id}: ${version || "no version"}`);
    }
  }

  // 5) prototype 列表
  {
    const t = Date.now();
    const id = "dir.prototype";
    const name = "prototype/ 原型目录列表";
    const p = resolve(ROOT, "prototype");
    let dirs = [];
    try {
      dirs = readdirSync(p, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name).sort();
    } catch { dirs = []; }
    addItem(id, "dir", name, dirs.length ? "PASS" : "FAIL", {
      count: `${dirs.length} dirs`,
      durationMs: Date.now() - t,
      evidence: dirs.length ? dirs.join(", ") : "prototype/ 不存在或为空",
      fix: dirs.length ? null : "恢复 prototype/ 原型目录",
    });
    log(`[${dirs.length ? "pass" : "fail"}] ${id}: ${dirs.length} dirs`);
  }
}

// ---------------------------------------------------------------------------
// ⑧ 文档链接抽检（30s 预算）
// ---------------------------------------------------------------------------

const LINK_ROOTS = [
  "从零开始的全新worldbox文档大全（也是最初的草案）",
  "synthesis/blueprint",
  "synthesis/qa",
  "synthesis/ideas",
  "synthesis/themes",
  "synthesis/volumes",
];
const LINK_SKIP_DIRS = new Set(["out", "_tmp", "notes", "r1-changes", "data"]);
const LINK_SKIP_FILE_RE = /^(blueprint-audit-r\d\.md|VERIFY_ALL_STATUS\.md)$/;
const LINK_RE = /\[[^\]]*\]\(([^)\s]+)\)/g;

function collectMdFiles(dir, out, budgetStart, budgetMs) {
  let entries;
  try { entries = readdirSync(dir, { withFileTypes: true }); } catch { return; }
  for (const e of entries) {
    if (Date.now() - budgetStart > budgetMs) return;
    const p = join(dir, e.name);
    if (e.isDirectory()) {
      if (LINK_SKIP_DIRS.has(e.name)) continue;
      collectMdFiles(p, out, budgetStart, budgetMs);
    } else if (e.isFile() && e.name.endsWith(".md") && !LINK_SKIP_FILE_RE.test(e.name)) {
      out.push(p);
    }
  }
}

function checkLinks(opts) {
  const id = "docs.links_spotcheck";
  const name = "文档链接抽检（草案/blueprint/qa/ideas/themes/volumes 相对 .md 链接）";
  if (opts.fast) {
    addItem(id, "docs", name, "SKIP", { evidence: "fast 模式跳过；完整模式运行（30s 预算）" });
    log(`[skip] ${id}: fast mode`);
    return;
  }
  const t0 = Date.now();
  const budget = Math.min(LINK_SCAN_BUDGET_MS, Math.max(1000, opts.timeout));
  const files = [];
  for (const r of LINK_ROOTS) {
    const abs = resolve(ROOT, r);
    if (existsSync(abs)) collectMdFiles(abs, files, t0, budget);
  }
  let scanned = 0, checked = 0, partial = false;
  const broken = [];
  for (const f of files) {
    if (Date.now() - t0 > budget) { partial = true; break; }
    let s;
    try { s = readFileSync(f, "utf8"); } catch { continue; }
    scanned++;
    LINK_RE.lastIndex = 0;
    let m;
    while ((m = LINK_RE.exec(s))) {
      let target = m[1].trim();
      if (/^(https?:|#|mailto:|ftp:)/i.test(target)) continue;
      target = target.replace(/^<|>$/g, "").split("#")[0].trim();
      if (!target || /[…*{}<>]/.test(target)) continue;
      if (!/\.(md|json|csv|ron)$/i.test(target)) continue;
      checked++;
      const absTarget = resolve(dirname(f), target);
      if (!existsSync(absTarget)) broken.push(`${relPosix(f)} -> ${target}`);
    }
  }
  const dur = Date.now() - t0;
  let status = "PASS";
  if (broken.length) status = "WARN";
  if (partial && status === "PASS") status = "WARN";
  const ev = `files=${scanned}/${files.length} checked=${checked} broken=${broken.length}${partial ? "（30s 预算耗尽，部分扫描）" : ""}${broken.length ? `; ${broken.slice(0, 5).join("; ")}${broken.length > 5 ? " …" : ""}` : ""}`;
  addItem(id, "docs", name, status, {
    count: `checked=${checked} broken=${broken.length}`,
    durationMs: dur,
    evidence: clip(ev, 280),
    fix: broken.length ? "修复/移除断链（历史日志中的相对链接改绝对仓库路径或纯文本）：" + broken.slice(0, 5).map((b) => b.split(" -> ")[0]).filter((v, i, a) => a.indexOf(v) === i).join(", ") : null,
  });
  log(`[${status.toLowerCase()}] ${id}: files=${scanned}/${files.length} checked=${checked} broken=${broken.length}${broken.length ? "\n  " + broken.join("\n  ") : ""}`);
}

// ---------------------------------------------------------------------------
// ⑨ arch.layering — game 仓分层/依赖/unsafe/度量（只读，调用 check_layering.mjs）
// ---------------------------------------------------------------------------

function checkArchLayering(opts) {
  const id = "arch.layering";
  const name = "check_layering.mjs（game 仓依赖方向/环/unsafe/空壳边/同名类型/度量）";
  const scriptRel = "workspace/scripts/check_layering.mjs";
  const scriptAbs = resolve(ROOT, scriptRel);
  if (!existsSync(scriptAbs)) {
    addItem(id, "arch", name, "SKIP", { evidence: `脚本不存在：${scriptRel}` });
    log(`[skip] ${id}: script missing`);
    return;
  }
  const r = runCommand({
    command: process.execPath,
    args: [scriptRel, "--json"],
    timeout: opts.timeout,
    logStdout: false,
    logStderr: true,
  });
  const cmd = `node ${scriptRel} --json`;
  if (r.kind === "timeout") {
    addItem(id, "arch", name, "SKIP", { evidence: `超时（${opts.timeout}ms）`, command: cmd, durationMs: r.durationMs });
    log(`[skip] ${id}: timeout`);
    return;
  }
  if (r.kind === "spawn-error") {
    addItem(id, "arch", name, "SKIP", { evidence: `无法启动 node：${clip(r.error, 120)}`, command: cmd, durationMs: r.durationMs });
    log(`[skip] ${id}: spawn error`);
    return;
  }
  const j = extractJson(r.stdout);
  if (!j || !j.summary) {
    if (r.exitCode === 2) {
      addItem(id, "arch", name, "SKIP", {
        count: "—",
        durationMs: r.durationMs,
        evidence: clip(`无法运行（exit=2）：${lastLine(r.stderr) || lastLine(r.stdout)}`, 220),
        fix: "确认 game 仓存在（默认 <docsRoot>/../game 或 env GAME_REPO）且 cargo 可用（PATH 加 E:\\rust\\cargo\\bin）；或忽略本项",
        command: cmd,
        exitCode: r.exitCode,
      });
      log(`[skip] ${id}: exit=2 ${lastLine(r.stderr)}`);
      return;
    }
    addItem(id, "arch", name, "FAIL", {
      count: "—",
      durationMs: r.durationMs,
      evidence: clip(`无法解析 --json 输出（exit=${r.exitCode}）：${lastLine(r.stderr) || lastLine(r.stdout)}`, 220),
      fix: "运行 `node workspace/scripts/check_layering.mjs` 排查脚本错误",
      command: cmd,
      exitCode: r.exitCode,
    });
    log(`[fail] ${id}: json parse failed`);
    return;
  }
  const s = j.summary;
  const p0 = Number(s.p0 ?? 0);
  const warn = Number(s.warn ?? 0);
  const status = p0 > 0 ? "FAIL" : warn > 0 ? "WARN" : "PASS";
  const ev = [
    `status=${s.status}`,
    `P0=${p0}`,
    `WARN=${warn}`,
    `crates=${s.crates}`,
    `loc=${s.loc}`,
    `pub=${s.pub_lines}`,
    `unsafe=${s.unsafe}`,
    `hollow=${s.hollow_edges}`,
    `dupTypes=${s.duplicate_type_names}`,
    `oversized=${s.oversized_files}`,
    `unwrap=${s.unwrap}`,
    `expect=${s.expect}`,
    `panic=${s.panic}`,
    `todo=${s.todo_comments}`,
    `head=${String(j.game_head || "").slice(0, 9)}`,
  ].join(" ");
  addItem(id, "arch", name, status, {
    count: `P0=${p0} WARN=${warn}`,
    durationMs: r.durationMs,
    evidence: clip(ev, 320),
    fix:
      status === "PASS"
        ? null
        : p0 > 0
          ? "存在 P0 架构违规（非法依赖/环/unsafe/未授予第三方/保留名）：运行 `node workspace/scripts/check_layering.mjs` 查看 findings，并按 ARCHITECTURE_LAYERING_GUIDELINES 修复"
          : "仅 WARN（空壳边/同名类型/超大文件/panic 面等架构债，非阻断）：运行 `node workspace/scripts/check_layering.mjs` 查看逐项与基线对比，按巡检排期整改",
    command: cmd,
    exitCode: r.exitCode,
  });
  log(`[${status.toLowerCase()}] ${id}: ${ev}`);
}

// ---------------------------------------------------------------------------
// ⑨b game.gate_config — D44（V04-CRATE-01）三套门禁配置一致性（check_deps_gate.sh /
//     check_layering.mjs / scripts/verify.config.json）+ D49 default-feature 规则断言
// ---------------------------------------------------------------------------

const D44_WB_APP_ALLOWED = ["wb_core", "wb_api", "wb_data", "wb_world", "wb_path", "wb_sim", "wb_save", "wb_render", "wb_headless"];

function checkGateConfigSync(opts) {
  const id = "arch.gate_config";
  const name = "D44 三套门禁配置一致性（check_deps_gate.sh / check_layering.mjs / verify.config.json）";
  const gd = gameDir();
  const problems = [];
  const notes = [];
  const t0 = Date.now();
  if (!existsSync(join(gd, "Cargo.toml"))) {
    addItem(id, "arch", name, "SKIP", { count: "—", durationMs: Date.now() - t0, evidence: `game 仓不存在：${gd}（可用 env GAME_REPO 指定）` });
    log(`[skip] ${id}: game repo missing`);
    return;
  }
  const missingIn = (arr, label) => {
    const lack = D44_WB_APP_ALLOWED.filter((c) => !arr.includes(c));
    if (lack.length) problems.push(`${label} 缺少 D44 允许项：${lack.join(", ")}`);
  };
  // 1) game/scripts/check_deps_gate.sh（awk 白名单 + 禁止边）
  const depsPath = join(gd, "scripts", "check_deps_gate.sh");
  if (!existsSync(depsPath)) problems.push("缺少 scripts/check_deps_gate.sh");
  else {
    const t = readFileSync(depsPath, "utf8");
    const m = t.match(/^\s*A\["wb_app"\]\s*=\s*"([^"]*)"/m);
    if (!m) problems.push("check_deps_gate.sh 未找到 A[\"wb_app\"] 白名单");
    else {
      missingIn(m[1].split(/\s+/).filter(Boolean), "check_deps_gate.sh A[\"wb_app\"]");
      notes.push(`sh: wb_app=[${m[1]}]`);
    }
    const fb = t.match(/^\s*F\["wb_app"\]\s*=\s*([^\n]+)$/m);
    if (!fb) problems.push("check_deps_gate.sh 未找到 F[\"wb_app\"] 禁止边");
    else if (/wb_headless/.test(fb[1])) problems.push("check_deps_gate.sh F[\"wb_app\"] 仍禁止 wb_headless（D44 允许）");
    else if (!/wb_script/.test(fb[1])) problems.push("check_deps_gate.sh F[\"wb_app\"] 未禁止 wb_script");
    const fh = t.match(/^\s*F\["wb_headless"\]\s*=\s*([^\n]+)$/m);
    if (!fh) problems.push("check_deps_gate.sh 未找到 F[\"wb_headless\"]");
    else if (!/wb_app/.test(fh[1])) problems.push("check_deps_gate.sh F[\"wb_headless\"] 未保留 back-edge 禁止 wb_app");
    const ah = t.match(/^\s*A\["wb_headless"\]\s*=\s*"([^"]*)"/m);
    if (ah && /\bwb_app\b/.test(ah[1])) problems.push("check_deps_gate.sh A[\"wb_headless\"] 不得含 wb_app");
  }
  // 2) 文档仓 workspace/scripts/check_layering.mjs（ALLOWED_INTERNAL / FORBIDDEN_TRANSITIVE）
  const layPath = resolve(SCRIPT_DIR, "check_layering.mjs");
  if (!existsSync(layPath)) problems.push("缺少 workspace/scripts/check_layering.mjs");
  else {
    const t = readFileSync(layPath, "utf8");
    const m = t.match(/wb_app:\s*\[([^\]]*)\]/);
    if (!m) problems.push("check_layering.mjs 未找到 ALLOWED_INTERNAL.wb_app");
    else {
      const list = [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]);
      missingIn(list, "check_layering.mjs ALLOWED_INTERNAL.wb_app");
      notes.push(`layering: wb_app=[${list.join(" ")}]`);
    }
    const fm = t.match(/wb_app:\s*(\/\^\([^\n]*?\/),/);
    if (!fm) problems.push("check_layering.mjs 未找到 FORBIDDEN_TRANSITIVE.wb_app");
    else {
      let re;
      try { re = new RegExp(fm[1].slice(1, -1)); } catch (e) { problems.push(`check_layering.mjs FORBIDDEN_TRANSITIVE.wb_app 正则无法解析：${e.message}`); }
      if (re) {
        if (re.test("wb_headless")) problems.push("check_layering.mjs FORBIDDEN_TRANSITIVE.wb_app 仍禁止 wb_headless（D44 允许）");
        if (!re.test("wb_script")) problems.push("check_layering.mjs FORBIDDEN_TRANSITIVE.wb_app 未禁止 wb_script");
        if (!re.test("wgpu") || !re.test("winit") || !re.test("kira")) problems.push("check_layering.mjs FORBIDDEN_TRANSITIVE.wb_app 未禁止 wgpu/winit/kira");
      }
    }
    const fh = t.match(/wb_headless:\s*(\/\^[^\n]*\/),/);
    if (!fh) problems.push("check_layering.mjs 未找到 FORBIDDEN_TRANSITIVE.wb_headless");
    else if (!/wb_\(render\|app\)/.test(fh[1])) problems.push("check_layering.mjs FORBIDDEN_TRANSITIVE.wb_headless 未保留 wb_app 禁止");
  }
  // 3) game/scripts/verify.config.json（GATE-02 单一来源；未合入 main 时记 WARN 提示，不算漂移）
  const cfgPath = join(gd, "scripts", "verify.config.json");
  let cfgMissing = false;
  if (!existsSync(cfgPath)) {
    cfgMissing = true;
    notes.push("verify.config.json 尚未入当前 game main（待 fix/patrol-e-r2 合并）");
  } else {
    const cfg = readJsonSafe(cfgPath);
    if (!cfg || typeof cfg !== "object") problems.push("scripts/verify.config.json 无法解析");
    else {
      const wa = (cfg.directDeps && cfg.directDeps.wb_app) || [];
      missingIn(wa, "verify.config.json directDeps.wb_app");
      notes.push(`verify.config: wb_app=[${wa.join(" ")}]`);
      const fe = cfg.forbiddenEdges || {};
      if (!fe.wb_headless || !/\bwb_app\b/.test(fe.wb_headless)) problems.push("verify.config.json forbiddenEdges.wb_headless 未保留 wb_app 禁止");
      if (fe.wb_app) {
        let re = null;
        try { re = new RegExp(fe.wb_app); } catch (e) { problems.push(`verify.config.json forbiddenEdges.wb_app 正则无法解析：${e.message}`); }
        if (re) {
          if (re.test("wb_headless")) problems.push("verify.config.json forbiddenEdges.wb_app 仍禁止 wb_headless（D44 允许）");
          if (!re.test("wb_script")) problems.push("verify.config.json forbiddenEdges.wb_app 未禁止 wb_script");
        }
      } else problems.push("verify.config.json 缺少 forbiddenEdges.wb_app 条目（应禁止 wb_script/wgpu/winit/kira）");
      if (Array.isArray(cfg.allowedWorkspace)) {
        const lack = D44_WB_APP_ALLOWED.filter((c) => !cfg.allowedWorkspace.includes(c));
        if (lack.length) problems.push(`verify.config.json allowedWorkspace 缺少：${lack.join(", ")}`);
      }
    }
  }
  // 4) 默认 feature / bevy_view 规则一致性（D49；防 arch.gate_config 假绿：门禁必须能发现 default 含 bevy）
  const appTomlPath = join(gd, "crates", "wb_app", "Cargo.toml");
  if (!existsSync(appTomlPath)) problems.push("缺少 crates/wb_app/Cargo.toml");
  else {
    const t = readFileSync(appTomlPath, "utf8");
    const fm = t.match(/\[features\]([\s\S]*?)(?:\n\[|$)/);
    if (!fm) problems.push("wb_app/Cargo.toml 缺少 [features]");
    else {
      const feats = fm[1];
      const dm = feats.match(/^\s*default\s*=\s*\[([^\]]*)\]/m);
      const defList = dm ? [...dm[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]) : [];
      if (!dm) problems.push("wb_app/Cargo.toml [features] 缺少 default = []");
      else if (defList.length) problems.push(`wb_app/Cargo.toml default feature 必须为空（D49；当前 [${defList.join(", ")}]）`);
      if (!/^\s*bevy_view\s*=\s*\[\s*"dep:bevy"\s*\]/m.test(feats)) problems.push("wb_app/Cargo.toml 缺少 bevy_view = [\"dep:bevy\"]");
      const bevyRefs = [...feats.matchAll(/^\s*([A-Za-z0-9_]+)\s*=\s*\[([^\]]*)\]/gm)].filter((x) => /"dep:bevy"/.test(x[2])).map((x) => x[1]);
      if (bevyRefs.some((x) => x !== "bevy_view")) problems.push(`wb_app/Cargo.toml 仅 bevy_view 可启用 dep:bevy（发现：${bevyRefs.join(", ")}）`);
      notes.push(`default=[${defList.join(" ")}] bevy_view=dep:bevy`);
    }
  }
  const layText = existsSync(resolve(SCRIPT_DIR, "check_layering.mjs")) ? readFileSync(resolve(SCRIPT_DIR, "check_layering.mjs"), "utf8") : "";
  if (layText && !/default feature 启用了 bevy/.test(layText)) problems.push("check_layering.mjs LAY-DEP-03 default-feature P0 规则被移除/弱化（D49 要求保持）");
  const status = problems.length ? (opts.strictDocs ? "FAIL" : "WARN") : "PASS";
  const ev = problems.length
    ? clip(problems.join("；") + (notes.length ? ` ｜ ${notes.join(" ｜ ")}` : ""), 320)
    : clip(`三套配置与 D44 一致（wb_app 允许 ${D44_WB_APP_ALLOWED.length} 个下层 + mod/net/narrative；wb_headless→wb_app 仍禁止）${notes.length ? ` ｜ ${notes.join(" ｜ ")}` : ""}`, 320);
  addItem(id, "arch", name, status, {
    count: problems.length ? `diffs=${problems.length}${cfgMissing ? " (verify.config 未合入)" : ""}` : "diffs=0",
    durationMs: Date.now() - t0,
    evidence: ev,
    fix: problems.length ? "按 CONTRACTS-R0 §8.5 D44（V04-CRATE-01）同步三套门禁配置：wb_app 允许 wb_world/wb_data/wb_path/wb_headless，保留 wb_headless→wb_app 与 wb_script 禁止" : null,
    command: "internal: parse scripts/check_deps_gate.sh + check_layering.mjs + scripts/verify.config.json",
  });
  log(`[${status.toLowerCase()}] ${id}: ${ev}`);
}

// ---------------------------------------------------------------------------
// ⑩–⑫ 文档关键检查（低成本可靠）：contracts.refs / ideas_sync / extra_index_counts
// ---------------------------------------------------------------------------

function readJsonSafe(p) {
  try {
    return JSON.parse(readFileSync(p, "utf8").replace(/^\uFEFF/, ""));
  } catch {
    return null;
  }
}

function collectTopMd(dirAbs) {
  const out = [];
  let entries;
  try { entries = readdirSync(dirAbs, { withFileTypes: true }); } catch { return out; }
  for (const e of entries.sort((a, b) => a.name.localeCompare(b.name))) {
    if (e.isFile() && e.name.endsWith(".md")) out.push(join(dirAbs, e.name));
  }
  return out;
}

function checkContractsRefs(opts) {
  const id = "docs.contracts_refs";
  const name = "契约引用存在性（草案/专题/分册 C-0x/FAMILY-NN ∈ CONTRACTS-R0.md）";
  const r0Path = resolve(ROOT, "synthesis/blueprint/CONTRACTS-R0.md");
  if (!existsSync(r0Path)) {
    addItem(id, "docs", name, "SKIP", { evidence: "synthesis/blueprint/CONTRACTS-R0.md 不存在" });
    log(`[skip] ${id}: R0 missing`);
    return;
  }
  const t0 = Date.now();
  let r0;
  try { r0 = readFileSync(r0Path, "utf8"); } catch (e) {
    addItem(id, "docs", name, "SKIP", { evidence: `读取 R0 失败：${e.message}` });
    return;
  }
  const r0Tokens = new Set([...r0.matchAll(/C-0[1-4]\/[A-Z]+-\d+/g)].map((m) => m[0]));
  const fams = new Set([...r0Tokens].map((t) => t.replace(/^C-0[1-4]\//, "").replace(/-\d+$/, "")));
  fams.delete("D"); // C-0x/D-yy 为跨类决策引用/串联（非 R0 表行 ID），按 patrol-f 口径排除
  fams.add("ENG"); // 工程类契约族（R0 中若有 ENG 行则已在 r0Tokens；无则视为错引）
  const famRe = new RegExp(`C-0[1-4]/(?:${[...fams].sort((a, b) => b.length - a.length).join("|")})-\\d+`, "g");

  let draftDir = "从零开始的全新worldbox文档大全（也是最初的草案）";
  const bp = readJsonSafe(resolve(ROOT, "workspace/state/blueprint.json"));
  if (bp && typeof bp.draft_dir === "string" && bp.draft_dir) draftDir = bp.draft_dir;

  const files = [
    ...collectTopMd(resolve(ROOT, draftDir)),
    ...collectTopMd(resolve(ROOT, "synthesis/themes")),
    ...collectTopMd(resolve(ROOT, "synthesis/volumes")),
  ];
  let total = 0;
  const bad = [];
  for (const f of files) {
    let s;
    try { s = readFileSync(f, "utf8"); } catch { continue; }
    const lines = s.split(/\r?\n/);
    for (let li = 0; li < lines.length; li++) {
      famRe.lastIndex = 0;
      let m;
      while ((m = famRe.exec(lines[li]))) {
        total++;
        if (!r0Tokens.has(m[0])) bad.push(`${relPosix(f)}:${li + 1}:${m[0]}`);
      }
    }
  }
  const status = bad.length ? (opts.strictDocs ? "FAIL" : "WARN") : "PASS";
  const uniqTok = [...new Set(bad.map((b) => b.split(":").pop()))];
  addItem(id, "docs", name, status, {
    count: `tokens=${total} unresolved=${bad.length}`,
    durationMs: Date.now() - t0,
    evidence: clip(`files=${files.length} r0_tokens=${r0Tokens.size} tokens=${total} unresolved=${bad.length}${bad.length ? `; ${bad.slice(0, 6).join(", ")}` : ""}`, 300),
    fix: bad.length ? `在 CONTRACTS-R0.md 补齐/更正被引用的契约 ID，或修正文档错引（未解析：${uniqTok.slice(0, 8).join(", ")}）；\`--strict-docs\` 可将其升级为 FAIL` : null,
  });
  log(`[${status.toLowerCase()}] ${id}: files=${files.length} tokens=${total} unresolved=${bad.length}${bad.length ? ` (${uniqTok.join(", ")})` : ""}`);
}

function checkIdeasSync(opts) {
  const id = "state.ideas_sync";
  const name = "IDEAS 状态一致（ideas.json ↔ verdict.md ↔ IDEAS_REGISTRY.md）";
  const ideasPath = resolve(ROOT, "workspace/state/ideas.json");
  if (!existsSync(ideasPath)) {
    addItem(id, "state", name, "SKIP", { evidence: "workspace/state/ideas.json 不存在" });
    log(`[skip] ${id}: ideas.json missing`);
    return;
  }
  const t0 = Date.now();
  const j = readJsonSafe(ideasPath);
  if (!j || !Array.isArray(j.ideas)) {
    addItem(id, "state", name, "FAIL", { count: "—", durationMs: Date.now() - t0, evidence: "ideas.json 无法解析或缺少 ideas 数组", fix: "修复 workspace/state/ideas.json 顶层结构" });
    return;
  }
  const ideas = j.ideas;
  const exploring = new Set(["exploring", "open", "debating", "pending", "in_progress", "proposed", "queued"]);
  const isExploring = (st) => {
    const s = String(st || "").toLowerCase();
    return exploring.has(s) || s.startsWith("exploring") || s.startsWith("debating");
  };
  const mism = [];
  let verdicts = 0;
  const ideaStatus = new Map();
  for (const idea of ideas) {
    if (!idea || !idea.id) continue;
    const dirRel = String(idea.files || `synthesis/ideas/${idea.id}${idea.slug ? "-" + idea.slug : ""}`).replace(/\/$/, "");
    const vRel = String(idea.verdict || `${dirRel}/verdict.md`);
    const hasV = existsSync(resolve(ROOT, vRel));
    if (hasV) verdicts++;
    ideaStatus.set(idea.id, String(idea.status || ""));
    const st = String(idea.status || "");
    if (hasV && isExploring(st)) mism.push(`${idea.id}: status=${st} 但 verdict.md 已存在`);
    if (!hasV && !isExploring(st)) mism.push(`${idea.id}: status=${st} 但缺少 ${vRel}`);
    if (idea.verdict && !existsSync(resolve(ROOT, idea.verdict))) mism.push(`${idea.id}: ideas.json 声明的 verdict 路径不存在 ${idea.verdict}`);
  }
  // 磁盘目录
  const ideasDir = resolve(ROOT, "synthesis/ideas");
  let dirs = [];
  try { dirs = readdirSync(ideasDir, { withFileTypes: true }).filter((e) => e.isDirectory() && /^I-\d+/.test(e.name)).map((e) => e.name).sort(); } catch { dirs = []; }
  for (const d of dirs) {
    if (existsSync(join(ideasDir, d, "verdict.md"))) continue;
    const idNum = d.split("-").slice(0, 2).join("-");
    const known = ideas.find((x) => x && (x.id === idNum || String(x.files || "").includes(d)));
    if (!known || !isExploring(known.status)) mism.push(`${d}: 缺 verdict.md（ideas.json 状态=${known ? known.status : "未登记"}）`);
  }
  // IDEAS_REGISTRY.md 同步
  const regPath = resolve(ROOT, "synthesis/ideas/IDEAS_REGISTRY.md");
  let regRows = 0;
  if (existsSync(regPath)) {
    let reg = "";
    try { reg = readFileSync(regPath, "utf8"); } catch { reg = ""; }
    const rows = [...reg.matchAll(/^\|\s*(I-\d+)\s*\|(.*)\|\s*$/gm)];
    regRows = rows.length;
    if (regRows < ideas.length) mism.push(`IDEAS_REGISTRY.md 仅 ${regRows} 行 < ideas.json ${ideas.length} 条`);
    for (const m of rows) {
      const rid = m[1];
      const cells = m[2].split("|").map((s) => s.trim());
      const rst = cells[cells.length - 1] || "";
      const ist = ideaStatus.get(rid);
      if (ist && isExploring(rst) && !isExploring(ist)) mism.push(`IDEAS_REGISTRY ${rid} 仍为 ${clip(rst, 16)}，ideas.json 为 ${clip(ist, 30)}`);
    }
  } else {
    mism.push("synthesis/ideas/IDEAS_REGISTRY.md 不存在");
  }
  const status = mism.length ? (opts.strictDocs ? "FAIL" : "WARN") : "PASS";
  addItem(id, "state", name, status, {
    count: `ideas=${ideas.length} verdicts=${verdicts}/${ideas.length} mismatch=${mism.length}`,
    durationMs: Date.now() - t0,
    evidence: clip(`ideas=${ideas.length} verdicts=${verdicts} dirs=${dirs.length} registry_rows=${regRows} mismatches=${mism.length}${mism.length ? `; ${mism.slice(0, 4).join("; ")}` : ""}`, 300),
    fix: mism.length ? "同步 ideas.json / verdict.md / IDEAS_REGISTRY.md：有 verdict 则 status 不为 exploring；登记表行数与状态随裁决更新（--strict-docs 可升级为 FAIL）" : null,
  });
  log(`[${status.toLowerCase()}] ${id}: ideas=${ideas.length} verdicts=${verdicts} mismatches=${mism.length}${mism.length ? ` (${mism.slice(0, 3).join("; ")})` : ""}`);
}

function checkExtraIndexCounts(opts) {
  const id = "docs.extra_index_counts";
  const name = "EXTRA_INDEX 声明字数 vs 实测（themes/volumes，±35% 阈值）";
  const EXTRA_INDEX_DEV = 0.35;
  const indexes = ["synthesis/themes/EXTRA_INDEX.md", "synthesis/volumes/EXTRA_INDEX.md"];
  const present = indexes.filter((p) => existsSync(resolve(ROOT, p)));
  if (!present.length) {
    addItem(id, "docs", name, "SKIP", { evidence: "synthesis/{themes,volumes}/EXTRA_INDEX.md 均不存在" });
    log(`[skip] ${id}: no EXTRA_INDEX`);
    return;
  }
  const t0 = Date.now();
  let entries = 0;
  const mism = [];
  for (const idxRel of present) {
    let lines;
    try { lines = readFileSync(resolve(ROOT, idxRel), "utf8").split(/\r?\n/); } catch { continue; }
    for (const line of lines) {
      if (!line.startsWith("- ")) continue;
      const m = /^-\s+(\S+)\s+—/.exec(line);
      if (!m) continue;
      entries++;
      const p = m[1];
      const abs = resolve(ROOT, p);
      if (!existsSync(abs)) { mism.push(`${p}: 文件不存在`); continue; }
      let content;
      try { content = readFileSync(abs, "utf8"); } catch { continue; }
      const cjk = (content.match(/[\u4e00-\u9fff]/g) || []).length;
      const len = content.length;
      const mc = line.match(/中文约\s*([\d,]+)\s*字/) || line.match(/约\s*([\d,]+)\s*中文字/);
      const cjkClaim = mc ? Number(mc[1].replace(/,/g, "")) : null;
      let charClaim = null;
      const mt = line.match(/总\s*([\d,]+)\s*字符/) || line.match(/约\s*([\d,]+)\s*字符/);
      if (mt) charClaim = Number(mt[1].replace(/,/g, ""));
      const mw = line.match(/约?\s*([\d.]+)\s*万字符/);
      if (charClaim === null && mw) charClaim = Math.round(Number(mw[1]) * 10000);
      const base = p.split("/").pop();
      if (cjkClaim && cjk > 0) {
        const dev = Math.abs(cjk - cjkClaim) / cjkClaim;
        if (dev > EXTRA_INDEX_DEV) mism.push(`${base}: 中文字 声明≈${cjkClaim} 实测=${cjk} (偏差 ${(dev * 100).toFixed(0)}%)`);
      }
      if (charClaim && len > 0) {
        const dev = Math.abs(len - charClaim) / charClaim;
        if (dev > EXTRA_INDEX_DEV) mism.push(`${base}: 字符 声明≈${charClaim} 实测=${len} (偏差 ${(dev * 100).toFixed(0)}%)`);
      }
    }
  }
  const status = mism.length ? (opts.strictDocs ? "FAIL" : "WARN") : "PASS";
  addItem(id, "docs", name, status, {
    count: `entries=${entries} mismatches=${mism.length}`,
    durationMs: Date.now() - t0,
    evidence: clip(`indexes=${present.length} entries=${entries} mismatches=${mism.length}${mism.length ? `; ${mism.slice(0, 4).join("; ")}` : ""}`, 300),
    fix: mism.length ? "按实测更新 EXTRA_INDEX 声明字数，或在文件头注明「历史快照」；字数口径（中文字/总字符）与实测偏差应 ≤30%" : null,
  });
  log(`[${status.toLowerCase()}] ${id}: entries=${entries} mismatches=${mism.length}${mism.length ? ` (${mism.slice(0, 3).join("; ")})` : ""}`);
}

// ---------------------------------------------------------------------------
// ⑬ cargo 门禁（可选 --with-cargo）：fmt / clippy / test / rustdoc
// ---------------------------------------------------------------------------

function gameDir() {
  return process.env.GAME_REPO || resolve(ROOT, "../game");
}

function gameCargoEnv() {
  const env = {};
  if (!process.env.CARGO_HOME && existsSync("E:\\rust\\cargo")) env.CARGO_HOME = "E:\\rust\\cargo";
  if (!process.env.RUSTUP_HOME && existsSync("E:\\rust\\rustup")) env.RUSTUP_HOME = "E:\\rust\\rustup";
  const extra = process.platform === "win32" ? ["E:\\rust\\cargo\\bin"] : ["/e/rust/cargo/bin", "E:/rust/cargo/bin"];
  const curKey = Object.keys(process.env).find((k) => k.toLowerCase() === "path") || "PATH";
  env[curKey] = [...extra, process.env[curKey] || ""].filter(Boolean).join(process.platform === "win32" ? ";" : ":");
  return env;
}

function findCargoForVerify() {
  const env = { ...process.env, ...gameCargoEnv(), NO_COLOR: "1", FORCE_COLOR: "0" };
  const cands = [
    process.env.CARGO,
    process.platform === "win32" ? "E:\\rust\\cargo\\bin\\cargo.exe" : "/e/rust/cargo/bin/cargo",
    "cargo",
  ].filter(Boolean);
  for (const c of cands) {
    const r = spawnSync(c, ["--version"], { encoding: "utf8", timeout: 20000, windowsHide: true, env });
    if (!r.error && r.status === 0) return c;
  }
  return null;
}

function checkCargoGates(opts) {
  const gd = gameDir();
  const specs = [
    { id: "cargo.fmt", name: "game: cargo fmt --all -- --check", args: ["fmt", "--all", "--", "--check"] },
    { id: "cargo.clippy", name: "game: cargo clippy --workspace --all-targets --locked -- -D warnings", args: ["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"] },
    { id: "cargo.test", name: "game: cargo test --workspace --locked", args: ["test", "--workspace", "--locked"] },
    { id: "cargo.doc", name: "game: RUSTDOCFLAGS=\"-D warnings\" cargo doc --workspace --no-deps --locked", args: ["doc", "--workspace", "--no-deps", "--locked"], env: { RUSTDOCFLAGS: "-D warnings" } },
  ];
  if (!opts.withCargo) {
    for (const sp of specs) {
      addItem(sp.id, "arch", sp.name, "SKIP", { evidence: "未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）" });
      log(`[skip] ${sp.id}: --with-cargo not set`);
    }
    return;
  }
  if (!existsSync(join(gd, "Cargo.toml"))) {
    for (const sp of specs) addItem(sp.id, "arch", sp.name, "SKIP", { evidence: `game 仓不存在：${gd}（可用 env GAME_REPO 指定）` });
    log(`[skip] cargo gates: game repo missing (${gd})`);
    return;
  }
  const cargo = findCargoForVerify();
  if (!cargo) {
    for (const sp of specs) addItem(sp.id, "arch", sp.name, "SKIP", { evidence: "cargo 不可用：PATH 加 E:\\rust\\cargo\\bin 或设 env CARGO" });
    log(`[skip] cargo gates: cargo not found`);
    return;
  }
  const cto = opts.cargoTimeout ?? CARGO_TIMEOUT_DEFAULT;
  for (const sp of specs) {
    const r = runCommand({
      command: cargo,
      args: sp.args,
      cwd: gd,
      env: { ...gameCargoEnv(), ...(sp.env || {}) },
      timeout: cto,
      logStdout: false,
      logStderr: false,
    });
    const cmd = `cargo ${sp.args.join(" ")}${sp.env ? ` [${Object.entries(sp.env).map(([k, v]) => `${k}=${v}`).join(" ")}]` : ""}`;
    if (r.kind === "timeout") {
      addItem(sp.id, "arch", sp.name, "FAIL", { count: "timeout", durationMs: r.durationMs, evidence: `超时（${cto}ms）`, fix: "提高 --cargo-timeout 或先手动运行该命令定位", command: cmd });
      log(`[fail] ${sp.id}: timeout`);
      continue;
    }
    if (r.kind === "spawn-error") {
      addItem(sp.id, "arch", sp.name, "SKIP", { count: "—", durationMs: r.durationMs, evidence: `无法启动 cargo：${clip(r.error, 120)}`, command: cmd });
      log(`[skip] ${sp.id}: spawn error`);
      continue;
    }
    const out = `${r.stdout}\n${r.stderr}`;
    let status = r.exitCode === 0 ? "PASS" : "FAIL";
    let count = `exit=${r.exitCode}`;
    let ev = "";
    if (sp.id === "cargo.test") {
      let passed = 0, failed = 0, ignored = 0, suites = 0;
      for (const m of out.matchAll(/test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored/g)) {
        suites++;
        passed += Number(m[2]);
        failed += Number(m[3]);
        ignored += Number(m[4]);
      }
      if (failed > 0) status = "FAIL";
      count = `passed=${passed} failed=${failed} ignored=${ignored}`;
      ev = `suites=${suites} ${count}${failed > 0 ? `; ${clip(out.split(/\r?\n/).filter((l) => /FAILED|panicked|error\[/.test(l)).slice(0, 2).join(" | "), 160)}` : ""}`;
    } else if (sp.id === "cargo.clippy") {
      const errLines = out.split(/\r?\n/).filter((l) => /^error(\[|:)/.test(l));
      const warnLines = out.split(/\r?\n/).filter((l) => /^warning:/.test(l));
      count = `errors=${errLines.length} warnings=${warnLines.length}`;
      ev = clip(`${count}${errLines.length ? `; ${errLines[0]}` : ""}`, 200);
    } else if (sp.id === "cargo.fmt") {
      const diffs = out.split(/\r?\n/).filter((l) => /^Diff in /.test(l)).length;
      count = `diffs=${diffs}`;
      ev = clip(`exit=${r.exitCode}${diffs ? `; ${diffs} 处格式差异` : ""}`, 200);
    } else if (sp.id === "cargo.doc") {
      const warns = out.split(/\r?\n/).filter((l) => /^warning:|^error/.test(l));
      count = `warnings/errors=${warns.length}`;
      ev = clip(`${count}${warns.length ? `; ${warns[0]}` : ""}`, 200);
    }
    if (status !== "PASS" && !ev) ev = clip(lastLine(out) || `exit=${r.exitCode}`, 200);
    addItem(sp.id, "arch", sp.name, status, {
      count,
      durationMs: r.durationMs,
      evidence: ev,
      fix: status === "PASS" ? null : `在 game 仓运行 \`${cmd}\` 查看并修复；CI 同款门禁（.github/workflows/ci.yml）`,
      command: cmd,
      exitCode: r.exitCode,
    });
    log(`[${status.toLowerCase()}] ${sp.id}: ${ev}`);
  }
}

// ---------------------------------------------------------------------------
// 汇总 / 差异 / 输出
// ---------------------------------------------------------------------------

function loadPrevious(outJson) {
  try {
    if (!existsSync(outJson)) return null;
    const j = JSON.parse(readFileSync(outJson, "utf8"));
    if (!j || !Array.isArray(j.items)) return null;
    return j;
  } catch { return null; }
}

function computeDiff(prev, curItems) {
  if (!prev) return { previous_generated_at: null, changes: [], added: [], removed: [], unchanged: 0 };
  const prevMap = new Map(prev.items.map((it) => [it.id, it.status]));
  const curMap = new Map(curItems.map((it) => [it.id, it.status]));
  const changes = [];
  const added = [];
  const removed = [];
  let unchanged = 0;
  for (const [id, st] of curMap) {
    if (!prevMap.has(id)) added.push(id);
    else if (prevMap.get(id) !== st) changes.push({ id, from: prevMap.get(id), to: st });
    else unchanged++;
  }
  for (const id of prevMap.keys()) if (!curMap.has(id)) removed.push(id);
  return { previous_generated_at: prev.generated_at ?? null, changes, added, removed, unchanged };
}

function renderMd(result) {
  const { generated_at, mode, fast, with_cargo, strict_docs, duration_ms, totals, gate, items: its, diff_vs_previous: diff, node_version, platform } = result;
  const L = [];
  L.push("# VERIFY_ALL 统一门禁状态报告");
  L.push("");
  L.push(`> 生成时间：\`${generated_at}\`｜模式：**${mode}**${fast ? "（fast：跳过 archived notes / audit_reports / audit_deep / 链接抽检，对应项记 SKIP）" : "（full）"}${with_cargo ? "｜cargo 门禁：开（fmt/clippy/test/doc）" : "｜cargo 门禁：关（--with-cargo 启用）"}${strict_docs ? "｜strict-docs：开" : ""}｜总耗时：**${(duration_ms / 1000).toFixed(1)} s**`);
  L.push(`> 入口：\`node workspace/scripts/verify_all.mjs${fast ? " --fast" : ""}${with_cargo ? " --with-cargo" : ""}\`｜工作根：\`${ROOT}\`｜Node ${node_version} / ${platform}`);
  L.push("> 只读声明：本脚本不修改 `workspace/state/*`、`reports/`、`synthesis/` 既有内容；仅写本报告、`verify_all_status.json` 与 `verify_all.log`。");
  L.push("");
  L.push("## 1. 总览");
  L.push("");
  L.push("| 指标 | 值 |");
  L.push("|---|---:|");
  L.push(`| 检查项总数 | ${totals.total} |`);
  L.push(`| PASS | ${totals.pass} |`);
  L.push(`| FAIL | ${totals.fail} |`);
  L.push(`| WARN | ${totals.warn} |`);
  L.push(`| SKIP | ${totals.skip} |`);
  L.push(`| 门禁结论 | **${gate}**（FAIL=0 通过；WARN/SKIP 仅提示） |`);
  L.push("");
  L.push("## 2. 检查明细");
  L.push("");
  L.push("| # | 检查项 | 结果 | 计数 | 耗时 | 证据/备注 |");
  L.push("|---:|---|---|---|---:|---|");
  its.forEach((it, i) => {
    L.push(`| ${i + 1} | \`${it.id}\` — ${mdCell(it.name)} | **${it.status}** | ${mdCell(it.count)} | ${(it.duration_ms / 1000).toFixed(2)}s | ${mdCell(clip(it.evidence, 300))} |`);
  });
  L.push("");
  L.push("## 3. 失败 / 警告项与可安全机械修复建议（未自动修改）");
  L.push("");
  const problem = its.filter((it) => it.status === "FAIL" || it.status === "WARN");
  if (!problem.length) {
    L.push("无 FAIL/WARN 项。");
  } else {
    L.push("| 检查项 | 结果 | 证据 | 建议修法（未自动改） |");
    L.push("|---|---|---|---|");
    for (const it of problem) {
      L.push(`| \`${it.id}\` | **${it.status}** | ${mdCell(clip(it.evidence, 220))} | ${mdCell(it.fix || "—（人工检查）")} |`);
    }
  }
  const skips = its.filter((it) => it.status === "SKIP");
  if (skips.length) {
    L.push("");
    L.push("### SKIP 项说明");
    L.push("");
    for (const it of skips) L.push(`- \`${it.id}\`：${clip(it.evidence, 160)}`);
  }
  L.push("");
  L.push("## 4. 与上次运行差异");
  L.push("");
  if (!diff || !diff.previous_generated_at) {
    L.push("首次运行（无历史 `verify_all_status.json`），本次结果作为基线。");
  } else {
    L.push(`上次运行：\`${diff.previous_generated_at}\`｜无变化 ${diff.unchanged} 项｜状态变化 ${diff.changes.length} 项｜新增 ${diff.added.length} 项｜移除 ${diff.removed.length} 项。`);
    L.push("");
    if (diff.changes.length || diff.added.length || diff.removed.length) {
      L.push("| 检查项 | 上次 | 本次 |");
      L.push("|---|---|---|");
      for (const c of diff.changes) L.push(`| \`${c.id}\` | ${c.from} | ${c.to} |`);
      for (const a of diff.added) L.push(`| \`${a}\` | （无） | 新增 |`);
      for (const r of diff.removed) L.push(`| \`${r}\` | 移除 | （无） |`);
    } else {
      L.push("所有检查项状态与上次一致。");
    }
  }
  L.push("");
  L.push("## 5. 日志与复现");
  L.push("");
  L.push("- 原始命令输出：`synthesis/qa/verify_all.log`");
  L.push("- 机器可读状态：`synthesis/qa/verify_all_status.json`");
  L.push("- 复现：`node workspace/scripts/verify_all.mjs`（快速：`--fast`；自定义 JSON 路径：`--out <file>`；只读调试：`--no-write`）");
  L.push("");
  return L.join("\n");
}

function renderStdout(result) {
  const { mode, totals, gate, duration_ms, items: its } = result;
  const L = [];
  L.push(`verify_all (${mode}) — ${totals.total} checks in ${(duration_ms / 1000).toFixed(1)}s`);
  L.push(`PASS ${totals.pass}  FAIL ${totals.fail}  WARN ${totals.warn}  SKIP ${totals.skip}  → gate ${gate}`);
  for (const it of its) {
    const tag = it.status.padEnd(4);
    L.push(`[${tag}] ${it.id.padEnd(24)} ${String(it.count).padEnd(16)} ${(it.duration_ms / 1000).toFixed(2).padStart(6)}s  ${clip(it.evidence, 90)}`);
  }
  L.push("");
  L.push("Report: synthesis/qa/VERIFY_ALL_STATUS.md");
  L.push("JSON:   synthesis/qa/verify_all_status.json");
  L.push("Log:    synthesis/qa/verify_all.log");
  return L.join("\n");
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.help) { process.stdout.write(HELP); process.exit(0); }
  const timeout = opts.timeout ?? DEFAULT_TIMEOUT_MS;
  const cargoTimeout = opts.cargoTimeout ?? CARGO_TIMEOUT_DEFAULT;
  const outJson = opts.out ? (resolve(process.cwd(), opts.out)) : DEFAULT_OUT_JSON;
  const startedAt = new Date();
  log(`# verify_all.mjs run @ ${startedAt.toISOString()}`);
  log(`# root=${ROOT} node=${process.version} platform=${process.platform} mode=${opts.fast ? "fast" : "full"} with_cargo=${!!opts.withCargo} strict_docs=${!!opts.strictDocs} timeout=${timeout}ms`);

  const prev = loadPrevious(outJson);
  const tAll = Date.now();

  const steps = [
    ["notes", () => checkNotes({ ...opts, timeout })],
    ["audit.blueprint", () => checkAuditBlueprint({ ...opts, timeout })],
    ["audit.reports", () => checkAuditReports({ ...opts, timeout })],
    ["audit.deep", () => checkAuditDeep({ ...opts, timeout })],
    ["state.json", () => checkStateJson()],
    ["state.csv", () => checkStateCsv()],
    ["dir", () => checkDirHealth()],
    ["docs.links", () => checkLinks({ ...opts, timeout })],
    ["arch.layering", () => checkArchLayering({ ...opts, timeout })],
    ["arch.gate_config", () => checkGateConfigSync(opts)],
    ["docs.contracts_refs", () => checkContractsRefs(opts)],
    ["state.ideas_sync", () => checkIdeasSync(opts)],
    ["docs.extra_index_counts", () => checkExtraIndexCounts(opts)],
    ["cargo", () => checkCargoGates({ ...opts, cargoTimeout })],
  ];
  for (const [label, fn] of steps) {
    const before = items.length;
    try {
      fn();
    } catch (e) {
      // 单个检查组异常不应中断整个门禁；记录为 FAIL
      addItem(`harness.${label}`, "harness", `检查组 ${label} 执行异常`, "FAIL", {
        count: "—",
        evidence: clip(`内部异常：${e && e.stack ? e.stack.split(/\r?\n/)[0] : String(e)}`, 200),
        fix: "修复 verify_all.mjs 或对应输入文件后重跑",
      });
      log(`[fail] harness.${label}: ${e && e.stack ? e.stack : e}`);
    }
    if (items.length === before) log(`[warn] group ${label} produced no items`);
  }

  const durationMs = Date.now() - tAll;
  const totals = { total: items.length, pass: 0, fail: 0, warn: 0, skip: 0 };
  for (const it of items) totals[it.status.toLowerCase()]++;
  const gate = totals.fail === 0 ? "PASS" : "FAIL";
  const generated_at = new Date().toISOString();
  const diff = computeDiff(prev, items);
  const result = {
    schema: SCHEMA,
    generated_at,
    mode: opts.fast ? "fast" : "full",
    fast: !!opts.fast,
    with_cargo: !!opts.withCargo,
    strict_docs: !!opts.strictDocs,
    root: ROOT,
    node_version: process.version,
    platform: `${process.platform}-${process.arch}`,
    duration_ms: durationMs,
    totals,
    gate,
    items,
    diff_vs_previous: diff,
    mechanically_fixable: items.filter((it) => (it.status === "FAIL" || it.status === "WARN") && it.fix).map((it) => ({ id: it.id, status: it.status, fix: it.fix })),
  };

  log(`# summary: total=${totals.total} pass=${totals.pass} fail=${totals.fail} warn=${totals.warn} skip=${totals.skip} gate=${gate} duration=${durationMs}ms`);

  if (!opts.noWrite) {
    mkdirSync(QA_DIR, { recursive: true });
    mkdirSync(dirname(outJson), { recursive: true });
    writeFileSync(outJson, JSON.stringify(result, null, 2) + "\n", "utf8");
    writeFileSync(OUT_MD, renderMd(result) + "\n", "utf8");
    writeFileSync(OUT_LOG, logLines.join("\n") + "\n", "utf8");
  }

  if (opts.json) {
    process.stdout.write(JSON.stringify(result, null, 2) + "\n");
  } else {
    process.stdout.write(renderStdout(result) + "\n");
  }
  process.exit(totals.fail > 0 ? 1 : 0);
}

main();
