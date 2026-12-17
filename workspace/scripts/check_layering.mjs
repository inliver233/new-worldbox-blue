#!/usr/bin/env node
// check_layering.mjs — 游戏仓（E:/新worldbox项目调查/game）架构分层 / 依赖方向 / 度量门禁（只读）。
//
// 依据：synthesis/qa/arch-layering-u38.md §5.2/§7、synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md §1、
//       synthesis/blueprint/CONTRACTS-R0.md v0.3.x §3.1（C-03/CRATE-01..14）。
// 零第三方依赖（仅 node:fs / node:path / node:url / node:child_process），Node >= 18，跨平台。
//
// 用法：
//   node workspace/scripts/check_layering.mjs                      # 人类摘要（默认对比 workspace/state/arch_metrics_baseline.json 若存在）
//   node workspace/scripts/check_layering.mjs --json               # stdout 仅输出 JSON
//   node workspace/scripts/check_layering.mjs --out <file>         # 同时把 JSON 写入文件
//   node workspace/scripts/check_layering.mjs --strict             # P0 违规（非法依赖/环/unsafe/未授予第三方）→ 退出码 1
//   node workspace/scripts/check_layering.mjs --snapshot <file>    # 保存指标快照（供下轮 --compare / 默认基线）
//   node workspace/scripts/check_layering.mjs --compare <file>     # 与指定快照对比并输出复检表
//   node workspace/scripts/check_layering.mjs --no-baseline        # 不自动读取 workspace/state/arch_metrics_baseline.json
//   node workspace/scripts/check_layering.mjs --since <ref>        # 仅保留 <ref>..HEAD/工作区改动文件相关的 findings（PR 级，best-effort）
//   node workspace/scripts/check_layering.mjs --path <gameDir>     # 指定游戏仓（默认 <docsRoot>/../game 或 env GAME_REPO）
//   node workspace/scripts/check_layering.mjs --cargo <bin>        # 指定 cargo（默认 env CARGO 或 PATH/E:\rust\cargo\bin）
//   node workspace/scripts/check_layering.mjs --help
//
// 退出码：0 = 正常完成（默认不因违规失败）；1 = --strict 且存在 P0 违规/unsafe；2 = 参数/致命错误（找不到游戏仓/cargo metadata 失败）。
//
// 环境变量：GAME_REPO（游戏仓路径）、CARGO（cargo 可执行文件）、CARGO_HOME/RUSTUP_HOME（cargo metadata 兜底）。

import { existsSync, readFileSync, writeFileSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { resolve, join, dirname, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const DOCS_ROOT = resolve(SCRIPT_DIR, "../..");
const DEFAULT_GAME_DIR = process.env.GAME_REPO || resolve(DOCS_ROOT, "../game");
const DEFAULT_BASELINE = resolve(DOCS_ROOT, "workspace/state/arch_metrics_baseline.json");

const SCHEMA_RESULT = "arch_layering/v1";
const SCHEMA_BASELINE = "arch_metrics_baseline/v1";

// ---------------------------------------------------------------------------
// 规则常量（单一来源：ARCHITECTURE_LAYERING_GUIDELINES.md §1 / CONTRACTS-R0 §3.1）
// ---------------------------------------------------------------------------

const LAYERS = {
  wb_core: 0,
  wb_api: 1,
  wb_data: 1,
  wb_world: 2,
  wb_path: 2,
  wb_mod: 2,
  wb_sim: 2,
  wb_save: 3,
  wb_net: 3,
  wb_narrative: 3,
  wb_render: 4,
  wb_app: 4,
  wb_headless: 4,
};
const LAYER_NAMES = ["L0 基础", "L1 契约/内容", "L2 世界/模拟", "L3 服务", "L4 表现/装配"];

const ALLOWED_INTERNAL = {
  wb_core: [],
  wb_api: ["wb_core"],
  wb_data: ["wb_core", "wb_api"],
  wb_world: ["wb_core", "wb_api", "wb_data"],
  wb_path: ["wb_core", "wb_api", "wb_data"],
  wb_mod: ["wb_core", "wb_api", "wb_data"],
  wb_sim: ["wb_core", "wb_api", "wb_world", "wb_path", "wb_data"],
  wb_save: ["wb_core", "wb_api", "wb_world", "wb_data"],
  wb_net: ["wb_core", "wb_api", "wb_save"],
  wb_narrative: ["wb_core", "wb_api", "wb_save"],
  wb_render: ["wb_core", "wb_api"],
  // D44（V04-CRATE-01，2026-12-18）：L4 wb_app 可依赖下层 L0–L3（含 wb_world/wb_data/wb_path/wb_headless）；
  // 按 feature 保留 wb_mod/wb_net/wb_narrative；下层反向依赖 wb_app 仍禁止（LAY-DEP-04 / FORBIDDEN_TRANSITIVE）。
  wb_app: ["wb_core", "wb_api", "wb_sim", "wb_save", "wb_render", "wb_world", "wb_data", "wb_path", "wb_headless", "wb_mod", "wb_net", "wb_narrative"],
  wb_headless: ["wb_core", "wb_api", "wb_sim", "wb_save", "wb_world", "wb_path", "wb_data", "wb_mod", "wb_net", "wb_narrative"],
};

// 第三方依赖授予表（DEV_STANDARDS §2.4 / CI deps job 同步；blake3@wb_data 为 M-14 待移除的过渡项）
const ALLOWED_THIRD_PARTY = {
  wb_data: ["serde", "ron", "blake3"],
  wb_mod: ["serde", "ron"],
  wb_app: ["bevy"], // 仅 optional + feature bevy_view，默认关
};
const THIRD_PARTY_TRANSITIONAL = new Map([
  ["wb_data:blake3", "M-14：wb_data 直依赖 blake3 待移除（改用 wb_core::blake3）"],
]);
const ENGINE_PKGS = ["bevy", "wgpu", "winit", "kira"];

const EXPECTED_CRATES = Object.keys(LAYERS);
const RESERVED_NAMES = ["wb_script"];

// 传递闭包禁止项（基于默认 feature 的 normal 非 optional 边）
const FORBIDDEN_TRANSITIVE = {
  wb_core: /^(bevy|wgpu|winit|kira|wb_(?!core$))/,
  wb_api: /^(bevy|wgpu|winit|kira|wb_(?!core$|api$))/,
  wb_data: /^(bevy|wgpu|winit|kira|wb_(world|path|mod|sim|save|net|narrative|render|app|headless)$)/,
  wb_world: /^(bevy|wgpu|winit|kira|wb_(path|mod|sim|save|net|narrative|render|app|headless)$)/,
  wb_path: /^(bevy|wgpu|winit|kira|wb_(world|mod|sim|save|net|narrative|render|app|headless)$)/,
  wb_mod: /^(bevy|wgpu|winit|kira|wb_(world|path|sim|save|net|narrative|render|app|headless)$)/,
  wb_sim: /^(bevy|wgpu|winit|kira|wb_(save|net|narrative|mod|render|app|headless)$)/,
  wb_save: /^(bevy|wgpu|winit|kira|wb_(path|mod|sim|net|narrative|render|app|headless)$)/,
  // 注：wb_net/wb_narrative → wb_save → wb_world 为 R0 允许链（CRATE-10 允许 wb_save→wb_world；CRATE-11/12 仅禁止 wb_sim 内部/bevy），
  //     故传递闭包禁止项不含 wb_world/wb_data（仅当直接依赖越界时由 LAY-DEP-01 拦截）。
  wb_net: /^(bevy|wgpu|winit|kira|wb_(path|mod|sim|render|app|headless)$)/,
  wb_narrative: /^(bevy|wgpu|winit|kira|wb_(path|mod|sim|render|app|headless)$)/,
  wb_render: /^(bevy|wgpu|winit|kira|wb_(world|path|mod|sim|save|net|narrative|app|headless)$)/,
  wb_headless: /^(bevy|wgpu|winit|kira|wb_(render|app)$)/,
  // D44：wb_app 可传递依赖全部下层 L0–L3（含 wb_headless）；仍禁止 wb_script 与 wgpu/winit/kira（bevy 仅 optional feature 由 LAY-DEP-03 管）。
  wb_app: /^(wgpu|winit|kira|wb_(?!core$|api$|data$|world$|path$|mod$|sim$|save$|net$|narrative$|render$|app$|headless$))/,
};

// 已知重点重复类型（跨 crate 同名异义，ARCHITECTURE_LAYERING_GUIDELINES §7 / arch-layering-u38 §1.5）
const DUPLICATE_TYPE_WATCHLIST = new Set([
  "Layer", "Cell", "CellCoord", "CellPos", "Phase", "Q12", "Command", "FirstDivergence",
  "HashCadence", "StateHash", "PartsHash", "Intent", "Effect", "Trigger", "RuleDef", "Cmp",
  "Condition", "CondAtom", "Needs", "NeedKind", "LifeEvent", "LifeEventKind", "RelKind",
  "Settlement", "ChronicleEntry", "HazardKind", "IgniteCause", "PatchOp", "PatchList",
  "PatchValue", "CueKind", "Reaction", "Recipe", "Value", "JsonValue", "Reader", "Writer",
  "Hasher", "Hasher256", "PeriodicBucket", "Season", "Stage", "GenOutput", "GroupAgent",
  "Poll", "Loaded", "EventKind", "AnimState", "AnimPlayer", "AnimEvent", "AnimEventKind",
]);

// std::fs 允许的 crate（宿主/加载边界；wb_data 为过渡期登记项，见 arch-layering-u38 P1-2）
const FS_ALLOWED = new Set(["wb_data", "wb_mod", "wb_save", "wb_headless", "wb_app"]);
const FS_TRANSITIONAL = new Set(["wb_data"]);
// 墙钟允许的 crate（宿主/CLI 报告层；wb_render 为 CPU 表现契约，不允许墙钟）
const CLOCK_ALLOWED = new Set(["wb_headless", "wb_app"]);
// 已知墙钟豁免（遥测/守卫统计，待 Clock 注入：arch-layering-u38 P1-12）
const CLOCK_KNOWN = new Set(["wb_path"]);

const OVERSIZED_WARN = 800;
const OVERSIZED_HARD = 1500;
const BASELINE_DRIFT_PCT = 15;

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

function parseArgs(argv) {
  const o = {
    gamePath: DEFAULT_GAME_DIR,
    json: false,
    out: null,
    snapshot: null,
    compare: null,
    noBaseline: false,
    strict: false,
    since: null,
    cargo: process.env.CARGO || null,
    help: false,
  };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--json") o.json = true;
    else if (a === "--strict") o.strict = true;
    else if (a === "--no-baseline") o.noBaseline = true;
    else if (a === "--path" || a === "--game") {
      o.gamePath = argv[++i];
      if (!o.gamePath) fatal("--path requires a directory");
    } else if (a === "--out") {
      o.out = argv[++i];
      if (!o.out) fatal("--out requires a file path");
    } else if (a === "--snapshot") {
      o.snapshot = argv[++i];
      if (!o.snapshot) fatal("--snapshot requires a file path");
    } else if (a === "--compare") {
      o.compare = argv[++i];
      if (!o.compare) fatal("--compare requires a file path");
    } else if (a === "--since") {
      o.since = argv[++i];
      if (!o.since) fatal("--since requires a git ref");
    } else if (a === "--cargo") {
      o.cargo = argv[++i];
      if (!o.cargo) fatal("--cargo requires a binary path");
    } else if (a === "--help" || a === "-h") o.help = true;
    else fatal(`unknown argument: ${a} (try --help)`);
  }
  return o;
}

function fatal(msg) {
  console.error(`check_layering: ${msg}`);
  process.exit(2);
}

const HELP = `check_layering.mjs — 游戏仓架构分层 / 依赖方向 / 度量门禁（只读）

用法：
  node workspace/scripts/check_layering.mjs [options]

选项：
  --path <dir>, --game <dir>  游戏仓路径（默认 <docsRoot>/../game 或 env GAME_REPO）
  --json                      stdout 仅输出 JSON（不打印人类摘要）
  --out <file>                将 JSON 结果写入文件（可与 --json/摘要同用）
  --strict                    P0 违规/unsafe 非 0 退出（退出码 1）
  --snapshot <file>           保存指标快照（arch_metrics_baseline/v1），供 --compare 或默认基线
  --compare <file>            与指定快照对比并输出复检表（覆盖默认基线）
  --no-baseline               不自动读取 ${DEFAULT_BASELINE.replace(DOCS_ROOT, "<docsRoot>")}
  --since <ref>               仅报告 <ref>..HEAD + 工作区改动文件相关 findings（best-effort）
  --cargo <bin>               指定 cargo（默认 env CARGO，其次 PATH，其次 E:\\rust\\cargo\\bin\\cargo）
  --help, -h                  显示本帮助

检查项（规则 ID）：
  LAY-DEP-01  直接内部依赖 ∈ R0 允许列（P0）
  LAY-DEP-02  非 optional 第三方 ∈ 授予表（P0）
  LAY-DEP-03  optional 第三方/引擎泄漏：bevy 仅 wb_app optional + feature bevy_view（P0）
  LAY-DEP-04  环检测 / 反向（向上层）依赖（P0）
  LAY-DEP-05  wb_script 保留名不得存在（P0）
  LAY-DEP-06  传递闭包禁止项（内核/渲染/无头越层、引擎泄漏）（P0）
  LAY-MEMBER-01/02  13 active crate 名单（缺 WARN / 多 P0）
  LAY-SAFE-01 unsafe 词元（非注释/字符串）必须为 0（P0）
  LAY-HOLLOW-01 空壳边：声明未使用 / 仅 'use wb_x as _;'（P1 WARN）
  LAY-UNDECL-01 使用了未声明的内部 crate（P1 WARN）
  LAY-PUB-01  'pub use ...::*;' 通配重导出（P1 WARN）
  LAY-TYPE-01 跨 crate 同名 pub 类型（P1/P2 WARN）
  LAY-IO-01   非 IO crate 出现 std::fs（P1 WARN）
  LAY-CLK-01  非墙钟 crate 出现 Instant/SystemTime（P2 WARN）
  LAY-PANIC-01 生产代码 unwrap()/expect()/panic!()/unreachable!()（P2 WARN，计数）
  LAY-STUB-01  生产代码 todo!()/unimplemented!()（P1 WARN）
  LAY-ALLOW-01 #[allow(...)] 计数（P2 WARN）
  LAY-TODO-01  TODO/FIXME/HACK 注释计数（P2 WARN）
  LAY-SIZE-01  超大文件 >${OVERSIZED_WARN} 行清单（P1/P2 WARN）

退出码：0 正常；1 --strict 且存在 P0/unsafe；2 参数/致命错误。
`;

// ---------------------------------------------------------------------------
// 工具
// ---------------------------------------------------------------------------

function relPosix(p, base) {
  return relative(base, p).split(sep).join("/");
}

function readJson(p) {
  return JSON.parse(readFileSync(p, "utf8").replace(/^\uFEFF/, ""));
}

function pct(base, cur) {
  if (!base) return cur ? 100 : 0;
  return Math.round(((cur - base) / base) * 1000) / 10;
}

function lineStarts(text) {
  const arr = [0];
  for (let i = 0; i < text.length; i++) if (text[i] === "\n") arr.push(i + 1);
  return arr;
}

function lineOf(starts, idx) {
  let lo = 0, hi = starts.length - 1;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (starts[mid] <= idx) lo = mid; else hi = mid - 1;
  }
  return lo + 1;
}

function collectMatches(text, re) {
  const out = [];
  re.lastIndex = 0;
  let m;
  while ((m = re.exec(text))) {
    out.push({ index: m.index, match: m[0] });
    if (m.index === re.lastIndex) re.lastIndex++;
  }
  return out;
}

// 剥离 Rust 注释 / 字符串 / 字符字面量，保留换行与字符偏移（行号不变）。
function stripRust(src) {
  const n = src.length;
  const out = src.split("");
  const blank = (a, b) => {
    const e = Math.min(b, n);
    for (let k = a; k < e; k++) if (out[k] !== "\n") out[k] = " ";
  };
  const isIdent = (ch) => /[A-Za-z0-9_]/.test(ch || "");
  let i = 0;
  while (i < n) {
    const c = src[i];
    if (c === "/" && src[i + 1] === "/") {
      let j = i + 2;
      while (j < n && src[j] !== "\n") j++;
      blank(i, j);
      i = j;
      continue;
    }
    if (c === "/" && src[i + 1] === "*") {
      let j = i + 2, depth = 1;
      while (j < n && depth > 0) {
        if (src[j] === "/" && src[j + 1] === "*") { depth++; j += 2; }
        else if (src[j] === "*" && src[j + 1] === "/") { depth--; j += 2; }
        else j++;
      }
      blank(i, j);
      i = j;
      continue;
    }
    // raw string: r"..." / r#"..."# / br#"..."# / cr#"..."#
    if ((c === "r" || c === "b" || c === "c") && !isIdent(src[i - 1])) {
      const m = /^(?:b|c)?r(#*)"/.exec(src.slice(i, i + 12));
      if (m) {
        const hashes = m[1];
        const start = i + m[0].length;
        const close = '"' + hashes;
        let j = src.indexOf(close, start);
        j = j < 0 ? n : j + close.length;
        blank(i, j);
        i = j;
        continue;
      }
    }
    // normal string: "..." / b"..." / c"..."
    if (c === '"' || ((c === "b" || c === "c") && src[i + 1] === '"' && !isIdent(src[i - 1]))) {
      let j = c === '"' ? i + 1 : i + 2;
      while (j < n) {
        if (src[j] === "\\") { j += 2; continue; }
        if (src[j] === '"') { j++; break; }
        j++;
      }
      blank(i, j);
      i = j;
      continue;
    }
    // char literal vs lifetime
    if (c === "'") {
      if (src[i + 1] === "\\") {
        let j = i + 2;
        if (src[j] === "u" && src[j + 1] === "{") {
          j += 2;
          while (j < n && src[j] !== "}") j++;
          j++;
          if (src[j] === "'") j++;
        } else {
          while (j < n && src[j] !== "'" && src[j] !== "\n") j++;
          if (src[j] === "'") j++;
        }
        blank(i, j);
        i = j;
        continue;
      }
      if (src[i + 2] === "'" && src[i + 1] !== "\n") {
        blank(i, i + 3);
        i += 3;
        continue;
      }
      i++; // lifetime
      continue;
    }
    i++;
  }
  return out.join("");
}

// 移除 `#[cfg(test)]` 标注的 item（保留换行/偏移）。
function removeCfgTest(code) {
  const out = code.split("");
  const re = /#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]/g;
  let m;
  while ((m = re.exec(code))) {
    let j = m.index + m[0].length;
    for (;;) {
      while (j < code.length && /\s/.test(code[j])) j++;
      if (code[j] === "#" && code[j + 1] === "[") {
        let depth = 0, k = j + 1;
        for (; k < code.length; k++) {
          if (code[k] === "[") depth++;
          else if (code[k] === "]") { depth--; if (depth === 0) { k++; break; } }
        }
        j = k;
        continue;
      }
      break;
    }
    let k = j;
    while (k < code.length && code[k] !== "{" && code[k] !== ";" && code[k] !== "}") k++;
    let end;
    if (code[k] === "{") {
      let depth = 0, p = k;
      for (; p < code.length; p++) {
        if (code[p] === "{") depth++;
        else if (code[p] === "}") { depth--; if (depth === 0) { p++; break; } }
      }
      end = p;
    } else if (code[k] === ";") {
      end = k + 1;
    } else {
      end = j;
    }
    for (let p = m.index; p < end; p++) if (out[p] !== "\n") out[p] = " ";
    re.lastIndex = end;
  }
  return out.join("");
}

function walkRs(dir, out) {
  let entries;
  try { entries = readdirSync(dir, { withFileTypes: true }); } catch { return out; }
  for (const e of entries.sort((a, b) => a.name.localeCompare(b.name))) {
    const p = join(dir, e.name);
    if (e.isDirectory()) walkRs(p, out);
    else if (e.isFile() && e.name.endsWith(".rs")) out.push(p);
  }
  return out;
}

function isTestPath(rel) {
  const parts = rel.split("/");
  const base = parts[parts.length - 1];
  if (parts.includes("tests") || parts.includes("benches") || parts.includes("examples")) return true;
  // 测试伴随文件：tests.rs / *_tests.rs（如 gen/progress_tests.rs）/ bench*.rs 均不计入生产 panic 面等指标（patrol-A r2 / P2-R2-2）
  if (base === "tests.rs" || base.endsWith("_tests.rs") || base === "bench.rs" || base === "benches.rs") return true;
  return false;
}

function countLines(text) {
  if (!text) return 0;
  const n = text.split(/\r?\n/).length;
  return text.endsWith("\n") ? n - 1 : n;
}

function locateCargo(preferred) {
  const candidates = [];
  if (preferred) candidates.push(preferred);
  if (process.env.CARGO && !candidates.includes(process.env.CARGO)) candidates.push(process.env.CARGO);
  candidates.push("cargo");
  if (process.platform === "win32") {
    candidates.push("E:\\rust\\cargo\\bin\\cargo.exe", "E:/rust/cargo/bin/cargo.exe");
  } else {
    candidates.push("/e/rust/cargo/bin/cargo", "/usr/local/cargo/bin/cargo");
  }
  for (const c of candidates) {
    const r = spawnSync(c, ["--version"], { encoding: "utf8", timeout: 20000, windowsHide: true, env: cargoEnv() });
    if (!r.error && r.status === 0) return c;
  }
  return null;
}

function cargoEnv() {
  const env = { ...process.env, NO_COLOR: "1", FORCE_COLOR: "0" };
  if (!env.CARGO_HOME && existsSync("E:\\rust\\cargo")) env.CARGO_HOME = "E:\\rust\\cargo";
  if (!env.RUSTUP_HOME && existsSync("E:\\rust\\rustup")) env.RUSTUP_HOME = "E:\\rust\\rustup";
  const extra = process.platform === "win32" ? ["E:\\rust\\cargo\\bin"] : ["/e/rust/cargo/bin", "E:/rust/cargo/bin"];
  const pathKey = Object.keys(env).find((k) => k.toLowerCase() === "path") || "PATH";
  const cur = env[pathKey] || "";
  env[pathKey] = [...extra, cur].filter(Boolean).join(process.platform === "win32" ? ";" : ":");
  return env;
}

function gitOut(gamePath, args) {
  const r = spawnSync("git", ["-C", gamePath, ...args], { encoding: "utf8", timeout: 20000, windowsHide: true });
  if (r.error || r.status !== 0) return null;
  return (r.stdout || "").trim();
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------

function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.help) {
    process.stdout.write(HELP);
    process.exit(0);
  }
  const gamePath = resolve(process.cwd(), opts.gamePath);
  if (!existsSync(gamePath) || !existsSync(join(gamePath, "Cargo.toml")) || !existsSync(join(gamePath, "crates"))) {
    fatal(`game repo not found or invalid (need Cargo.toml + crates/): ${gamePath}`);
  }
  const cargoBin = locateCargo(opts.cargo);
  if (!cargoBin) fatal("cargo not found (set CARGO or add E:\\rust\\cargo\\bin to PATH)");

  // ---- 1) cargo metadata ----
  const metaRun = spawnSync(
    cargoBin,
    ["metadata", "--format-version", "1", "--no-deps", "--offline"],
    { cwd: gamePath, env: cargoEnv(), encoding: "utf8", timeout: 120000, maxBuffer: 64 * 1024 * 1024, windowsHide: true }
  );
  if (metaRun.error || metaRun.status !== 0) {
    fatal(`cargo metadata failed (exit=${metaRun.status}): ${(metaRun.stderr || metaRun.error || "").toString().split(/\r?\n/).slice(0, 6).join(" | ")}`);
  }
  let meta;
  try { meta = JSON.parse(metaRun.stdout); } catch (e) { fatal(`cargo metadata JSON parse failed: ${e.message}`); }

  const pkgs = new Map(meta.packages.map((p) => [p.name, p]));
  const memberIds = new Set(meta.workspace_members || []);
  const memberNames = (meta.packages || []).filter((p) => memberIds.has(p.id)).map((p) => p.name).sort();
  const crateSet = new Set(memberNames);

  // 非库目标源文件（bin/bench/example/test target）：不计入生产代码度量
  const nonLibTargets = new Set();
  const LIB_KINDS = new Set(["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"]);
  for (const p of meta.packages || []) {
    for (const t of p.targets || []) {
      const kinds = t.kind || [];
      const isLib = kinds.some((k) => LIB_KINDS.has(k));
      if (!isLib && t.src_path) nonLibTargets.add(relPosix(resolve(t.src_path), gamePath));
    }
  }

  const gameHead = gitOut(gamePath, ["rev-parse", "HEAD"]) || "unknown";
  const gameBranch = gitOut(gamePath, ["rev-parse", "--abbrev-ref", "HEAD"]) || "unknown";
  const gitStatus = gitOut(gamePath, ["status", "--porcelain"]) || "";

  const findings = [];
  const addFinding = (severity, id, crate, detail, extra = {}) => {
    findings.push({
      id,
      severity, // P0 | P1 | P2
      level: severity === "P0" ? "FAIL" : "WARN",
      crate: crate || null,
      detail,
      file: extra.file ?? null,
      line: extra.line ?? null,
      suggestion: extra.suggestion ?? null,
    });
  };

  // ---- 2) crate 名单 ----
  for (const c of EXPECTED_CRATES) {
    if (!crateSet.has(c)) addFinding("P1", "LAY-MEMBER-01", c, `R0 13 active crate 名单缺失：${c}（工作区成员：${memberNames.join(", ")}）`, { suggestion: "确认 Cargo.toml members 是否误删该 crate；若为 R0 变更需走 [CONTRACT-CHANGE]" });
  }
  for (const c of memberNames) {
    if (!EXPECTED_CRATES.includes(c)) {
      addFinding("P0", "LAY-MEMBER-02", c, `工作区出现 R0 13 crate 名单外的成员：${c}`, { suggestion: "R0 冻结 13 active crate（wb_script 为保留名不创建）；新增 crate 须走 [CONTRACT-CHANGE] 主程序裁决" });
    }
  }
  for (const rn of RESERVED_NAMES) {
    if (crateSet.has(rn) || existsSync(join(gamePath, "crates", rn))) {
      addFinding("P0", "LAY-DEP-05", rn, `保留名 ${rn} 不得创建/出现在依赖树（R0 C-03/CRATE-06；I-01 裁决 B）`, { file: `crates/${rn}`, suggestion: `删除 crates/${rn} 与任何 ${rn} 依赖声明` });
    }
  }

  // ---- 3) 依赖边 / 环 / 反向 / 第三方 / 传递闭包 ----
  const matrix = {};
  const edges = [];
  const internalAdj = new Map(); // crate -> [dep crate] (normal, non-optional + optional internal)
  const normalAdj = new Map(); // crate -> [dep crate] (normal, non-optional)
  for (const name of memberNames) {
    matrix[name] = {
      layer: LAYERS[name] ?? null,
      internal: [],
      internal_optional: [],
      third_party: [],
      third_party_optional: [],
      dev_internal: [],
    };
    internalAdj.set(name, []);
    normalAdj.set(name, []);
  }

  for (const name of memberNames) {
    const p = pkgs.get(name);
    const m = matrix[name];
    for (const d of p.dependencies || []) {
      const kind = d.kind === null || d.kind === undefined ? "normal" : d.kind;
      if (kind === "build") continue;
      const isInternal = crateSet.has(d.name);
      if (kind === "dev") {
        if (isInternal) {
          m.dev_internal.push(d.name);
          if (!(ALLOWED_INTERNAL[name] || []).includes(d.name)) {
            addFinding("P1", "LAY-DEP-01", name, `dev-dependency 内部边越界：${name} → ${d.name}（不在 R0 允许列）`, { suggestion: `移除 dev 依赖或走 R0 §3.1 变更` });
          }
        }
        continue;
      }
      // normal
      if (isInternal) {
        (d.optional ? m.internal_optional : m.internal).push(d.name);
        if (d.optional) m.internal_optional.sort();
        edges.push({ from: name, to: d.name, layer_from: LAYERS[name] ?? null, layer_to: LAYERS[d.name] ?? null, optional: !!d.optional });
        if (d.optional) {
          addFinding("P1", "LAY-DEP-03", name, `internal optional dependency：${name} → ${d.name}（R0 允许列未声明 optional 内部依赖；确认 feature 与默认关闭语义）`, { file: `crates/${name}/Cargo.toml`, suggestion: "在 crate README/ARCHITECTURE_LAYERING_GUIDELINES 登记 feature，或改为必选依赖" });
        }
        if (!(ALLOWED_INTERNAL[name] || []).includes(d.name)) {
          addFinding("P0", "LAY-DEP-01", name, `非法直接依赖：${name} → ${d.name}（不在 R0 允许列 [${(ALLOWED_INTERNAL[name] || []).join(", ")}]）`, {
            file: `crates/${name}/Cargo.toml`,
            suggestion: `删除 ${name} 对 ${d.name} 的依赖；跨层经 wb_api 契约/纯类型；若确需新增边先改 CONTRACTS-R0 §3.1 并同步 CI deps 白名单`,
          });
        } else if ((LAYERS[name] ?? 0) < (LAYERS[d.name] ?? 0)) {
          addFinding("P0", "LAY-DEP-04", name, `反向（向上层）依赖：${name}(L${LAYERS[name]}) → ${d.name}(L${LAYERS[d.name]})`, {
            file: `crates/${name}/Cargo.toml`,
            suggestion: "只允许向下依赖；上层能力经 wb_api trait/消息反转（依赖倒置）",
          });
        }
        if (!d.optional) normalAdj.get(name).push(d.name);
        internalAdj.get(name).push(d.name);
      } else {
        const opt = !!d.optional;
        (opt ? m.third_party_optional : m.third_party).push(d.name);
        const allowed = ALLOWED_THIRD_PARTY[name] || [];
        if (!allowed.includes(d.name)) {
          if (opt) {
            addFinding("P0", "LAY-DEP-03", name, `optional 第三方未授予：${name} → ${d.name}（授予表：[${allowed.join(", ")}]）`, {
              file: `crates/${name}/Cargo.toml`,
              suggestion: "更新 DEV_STANDARDS §2.4 依赖授予表 + CI deps 白名单后重跑；引擎类（bevy/wgpu/winit/kira）仅 wb_app 可选",
            });
          } else {
            addFinding("P0", "LAY-DEP-02", name, `非 optional 第三方未授予：${name} → ${d.name}（授予表：[${allowed.join(", ")}]）`, {
              file: `crates/${name}/Cargo.toml`,
              suggestion: "能由 wb_core 自实现/包装的优先 wb_core（如 BLAKE3）；确需引入须更新 DEV_STANDARDS §2.4 与 CI 白名单",
            });
          }
        } else if (THIRD_PARTY_TRANSITIONAL.has(`${name}:${d.name}`)) {
          addFinding("P2", "LAY-DEP-02", name, `第三方过渡项：${name} → ${d.name}（${THIRD_PARTY_TRANSITIONAL.get(`${name}:${d.name}`)}）`, {
            file: `crates/${name}/Cargo.toml`,
            suggestion: "按 M-14 收口：wb_data 改 wb_core::blake3 并移除 blake3 crate 直依赖",
          });
        }
        if (d.name === "bevy") {
          if (name !== "wb_app" || !opt) {
            addFinding("P0", "LAY-DEP-03", name, `bevy 仅允许 wb_app 的 optional 依赖 + feature bevy_view：${name} → bevy（optional=${opt}）`, {
              file: `crates/${name}/Cargo.toml`,
              suggestion: "将 bevy 从该 crate 移除；渲染/内核 crate 保持零第三方",
            });
          } else {
            const feats = p.features || {};
            const bevyFeatures = Object.entries(feats).filter(([, arr]) => (arr || []).some((x) => x === "bevy" || x === "dep:bevy")).map(([k]) => k);
            if (!bevyFeatures.length) {
              addFinding("P0", "LAY-DEP-03", name, "wb_app 的 optional bevy 未被任何 feature 引用（应经 feature = \"bevy_view\" 门控）", { file: `crates/${name}/Cargo.toml`, suggestion: "在 [features] 声明 bevy_view = [\"dep:bevy\"]（默认关）" });
            }
            if ((feats.default || []).some((x) => x === "bevy" || x === "dep:bevy" || bevyFeatures.includes(x))) {
              addFinding("P0", "LAY-DEP-03", name, "wb_app 的 default feature 启用了 bevy（必须默认关闭）", { file: `crates/${name}/Cargo.toml`, suggestion: "default = []；bevy 仅经 --features bevy_view 启用" });
            }
            if (bevyFeatures.length && !bevyFeatures.includes("bevy_view")) {
              addFinding("P1", "LAY-DEP-03", name, `wb_app 的 bevy feature 命名非约定：${bevyFeatures.join(", ")}（应为 bevy_view）`, { file: `crates/${name}/Cargo.toml` });
            }
          }
        }
      }
    }
    m.internal.sort();
    m.third_party.sort();
    m.third_party_optional.sort();
    m.dev_internal.sort();
  }

  // 环检测（含 optional 内部边；DFS 找环）
  const cycles = [];
  {
    const color = new Map(); // 0 unvisited 1 in-stack 2 done
    const stack = [];
    const dfs = (u) => {
      color.set(u, 1);
      stack.push(u);
      for (const v of internalAdj.get(u) || []) {
        if (!crateSet.has(v)) continue;
        if (color.get(v) === 1) {
          const idx = stack.indexOf(v);
          cycles.push([...stack.slice(idx), v]);
        } else if (!color.get(v)) {
          dfs(v);
        }
      }
      stack.pop();
      color.set(u, 2);
    };
    for (const c of [...crateSet].sort()) if (!color.get(c)) dfs(c);
    for (const cyc of cycles) {
      addFinding("P0", "LAY-DEP-04", cyc[0], `循环依赖：${cyc.join(" → ")}`, { suggestion: "拆分共享类型到 wb_api/wb_core，或经 trait 反转依赖，打破环" });
    }
  }

  // 传递闭包（默认 feature：normal 非 optional 内部边）
  const closure = {};
  for (const c of memberNames) {
    const seen = new Set();
    const q = [...(normalAdj.get(c) || [])];
    while (q.length) {
      const x = q.shift();
      if (seen.has(x)) continue;
      seen.add(x);
      for (const y of normalAdj.get(x) || []) if (!seen.has(y)) q.push(y);
    }
    closure[c] = [...seen].sort();
    const re = FORBIDDEN_TRANSITIVE[c];
    if (re) {
      const bad = closure[c].filter((x) => re.test(x));
      if (bad.length) {
        addFinding("P0", "LAY-DEP-06", c, `传递闭包命中禁止项：${c} → … → ${bad.join(", ")}`, {
          file: `crates/${c}/Cargo.toml`,
          suggestion: "移除越层/引擎依赖链；内核 crate 任何 feature 下不得见 bevy/wgpu/winit；wb_render 不得见 wb_world/wb_sim/wb_save",
        });
      }
    }
    // 引擎泄漏（非 wb_app 任何 crate 的默认闭包）
    if (c !== "wb_app") {
      const eng = closure[c].filter((x) => ENGINE_PKGS.includes(x));
      if (eng.length) addFinding("P0", "LAY-DEP-06", c, `非 wb_app crate 传递闭包出现引擎依赖：${eng.join(", ")}`, { suggestion: "引擎仅允许 wb_app 的 optional feature bevy_view" });
    }
  }

  // ---- 4) 源码扫描与度量 ----
  const cratesDir = join(gamePath, "crates");
  const crateStats = {};
  const oversizedFiles = [];
  const typeDefs = new Map(); // name -> [{crate,file,line,kind}]
  const allFiles = [];

  for (const name of memberNames) {
    const srcDir = join(cratesDir, name, "src");
    const files = walkRs(srcDir, []);
    const st = {
      files: 0,
      loc: 0,
      prod_loc: 0,
      test_files: 0,
      pub_lines: 0,
      pub_items: { mod: 0, use: 0, fn: 0, struct: 0, enum: 0, trait: 0, type: 0, const: 0, static: 0 },
      unsafe: 0,
      unsafe_hits: [],
      unwrap: 0,
      expect: 0,
      panic: 0,
      todo_macro: 0,
      unimplemented: 0,
      unreachable: 0,
      panic_hits: [],
      allow_attr: 0,
      allow_attr_prod: 0,
      todo_comments: 0,
      fixme: 0,
      hack: 0,
      todo_v03: 0,
      tests: 0,
      ignored: 0,
      glob_reexports: [],
      fs_hits: [],
      clock_hits: [],
      usage: new Set(),
      test_usage: new Set(),
      as_underscore: [],
      type_defs: [],
      max_file: { file: null, lines: 0 },
    };
    for (const abs of files) {
      const rel = relPosix(abs, gamePath);
      const raw = readFileSync(abs, "utf8");
      const lines = countLines(raw);
      const testFile = isTestPath(rel) || nonLibTargets.has(rel);
      const stripped = stripRust(raw);
      const prod = testFile ? "" : removeCfgTest(stripped);
      const starts = lineStarts(raw);
      const pStarts = lineStarts(prod);

      st.files++;
      st.loc += lines;
      st.prod_loc += testFile ? 0 : countLines(prod);
      if (testFile) st.test_files++;
      if (lines > st.max_file.lines) st.max_file = { file: rel, lines };
      allFiles.push({ crate: name, rel, lines, testFile });
      if (lines > OVERSIZED_WARN) {
        oversizedFiles.push({ file: rel, crate: name, lines, test: testFile, hard: lines > OVERSIZED_HARD });
      }

      // 原始文本上的注释级统计
      st.todo_comments += collectMatches(raw, /\bTODO\b/g).length;
      st.fixme += collectMatches(raw, /\bFIXME\b/g).length;
      st.hack += collectMatches(raw, /\bHACK\b/g).length;
      st.todo_v03 += collectMatches(raw, /\bTODO\s*\(\s*v0\.3\s*\)/g).length;
      st.tests += collectMatches(raw, /#\s*\[\s*test\s*\]/g).length;
      st.ignored += collectMatches(raw, /#\s*\[\s*ignore\b/g).length;

      // unsafe：去注释/字符串后的全部 src（含测试）
      for (const m of collectMatches(stripped, /\bunsafe\b/g)) {
        st.unsafe++;
        st.unsafe_hits.push({ file: rel, line: lineOf(starts, m.index) });
      }

      // 生产代码（非测试文件 + 去 cfg(test)）
      const prodLines = prod.split(/\r?\n/);
      for (let li = 0; li < prodLines.length; li++) {
        const ln = prodLines[li];
        if (/^\s*pub\s/.test(ln)) st.pub_lines++;
        const pm = /^\s*pub\s+(?:(fn|struct|enum|trait|type|const|static|mod|use)\b)/.exec(ln);
        if (pm) {
          st.pub_items[pm[1]] = (st.pub_items[pm[1]] || 0) + 1;
        }
      }

      // 宏/方法 panic 面
      const countProd = (re) => {
        const hits = collectMatches(prod, re);
        return hits.map((h) => ({ file: rel, line: lineOf(pStarts, h.index), snippet: (prodLines[lineOf(pStarts, h.index) - 1] || "").trim().slice(0, 140) }));
      };
      const hUnwrap = countProd(/\.unwrap\s*\(\s*\)/g);
      const hExpect = countProd(/\.expect\s*\(/g);
      const hPanic = countProd(/\bpanic!\s*\(/g);
      const hTodoM = countProd(/\btodo!\s*\(/g);
      const hUnimpl = countProd(/\bunimplemented!\s*\(/g);
      const hUnreach = countProd(/\bunreachable!\s*\(/g);
      st.unwrap += hUnwrap.length;
      st.expect += hExpect.length;
      st.panic += hPanic.length;
      st.todo_macro += hTodoM.length;
      st.unimplemented += hUnimpl.length;
      st.unreachable += hUnreach.length;
      st.panic_hits.push(...hUnwrap.map((h) => ({ ...h, kind: "unwrap" })), ...hExpect.map((h) => ({ ...h, kind: "expect" })), ...hPanic.map((h) => ({ ...h, kind: "panic" })), ...hUnreach.map((h) => ({ ...h, kind: "unreachable" })), ...hTodoM.map((h) => ({ ...h, kind: "todo!" })), ...hUnimpl.map((h) => ({ ...h, kind: "unimplemented!" })));

      st.allow_attr += collectMatches(raw, /#\s*\[\s*allow\s*\(/g).length;
      st.allow_attr_prod += collectMatches(prod, /#\s*\[\s*allow\s*\(/g).length;

      for (const h of collectMatches(prod, /^\s*pub\s+use\s+[^;]*\*/gm)) {
        st.glob_reexports.push({ file: rel, line: lineOf(pStarts, h.index), text: (prodLines[lineOf(pStarts, h.index) - 1] || "").trim().slice(0, 120) });
      }

      // IO / 墙钟（生产代码）
      const fsRe = /\bstd::fs\b|\buse\s+(?:std::)?fs\b|\bFile::(?:open|create|options)\b|\bOpenOptions\b|\bread_dir\b|\bfs::(?:read|write|read_to_string|create_dir|create_dir_all|metadata|remove_file|rename|copy|read_dir)\b/g;
      for (const h of collectMatches(prod, fsRe)) {
        st.fs_hits.push({ file: rel, line: lineOf(pStarts, h.index), snippet: (prodLines[lineOf(pStarts, h.index) - 1] || "").trim().slice(0, 120) });
      }
      const clkRe = /\bInstant::now\b|\bSystemTime::now\b|\bstd::time::(?:Instant|SystemTime)\b/g;
      for (const h of collectMatches(prod, clkRe)) {
        st.clock_hits.push({ file: rel, line: lineOf(pStarts, h.index), snippet: (prodLines[lineOf(pStarts, h.index) - 1] || "").trim().slice(0, 120) });
      }

      // 跨 crate 同名 pub 类型
      for (const m of collectMatches(prod, /^\s*pub\s+(struct|enum|trait|type)\s+([A-Z][A-Za-z0-9_]*)/gm)) {
        const parts = /^\s*pub\s+(struct|enum|trait|type)\s+([A-Z][A-Za-z0-9_]*)/.exec(m.match);
        if (!parts) continue;
        const line = lineOf(pStarts, m.index);
        const td = { crate: name, file: rel, line, kind: parts[1] };
        st.type_defs.push({ name: parts[2], ...td });
        if (!typeDefs.has(parts[2])) typeDefs.set(parts[2], []);
        typeDefs.get(parts[2]).push(td);
      }

      // 真实使用边 / `as _` 空壳标记
      const asUnderscoreRe = /\buse\s+(wb_[a-z_]+)\s+as\s+_\s*;/g;
      for (const m of collectMatches(prod, asUnderscoreRe)) {
        const mm = /\buse\s+(wb_[a-z_]+)\s+as\s+_\s*;/.exec(m.match);
        if (mm) st.as_underscore.push({ target: mm[1], file: rel, line: lineOf(pStarts, m.index) });
      }
      const prodNoPlaceholder = prod.replace(asUnderscoreRe, " ");
      for (const m of collectMatches(prodNoPlaceholder, /\b(wb_[a-z_]+)\b/g)) {
        const t = m.match;
        if (crateSet.has(t) && t !== name) st.usage.add(t);
      }
      const strippedNoPlaceholder = stripped.replace(asUnderscoreRe, " ");
      for (const m of collectMatches(strippedNoPlaceholder, /\b(wb_[a-z_]+)\b/g)) {
        const t = m.match;
        if (crateSet.has(t) && t !== name) st.test_usage.add(t);
      }
    }
    st.usage = [...st.usage].sort();
    st.test_usage = [...st.test_usage].sort();
    crateStats[name] = st;
  }

  // ---- 5) 空壳边 / 未声明使用 ----
  const hollowEdges = [];
  const undeclared = [];
  for (const name of memberNames) {
    const st = crateStats[name];
    const m = matrix[name];
    const declared = [...new Set([...(m.internal || []), ...(m.internal_optional || [])])].sort();
    const used = new Set(st.usage);
    for (const d of declared) {
      if (used.has(d)) continue;
      const markers = st.as_underscore.filter((x) => x.target === d).map((x) => ({ file: x.file, line: x.line }));
      const kind = markers.length ? "use-as-underscore" : "declared-unused";
      const usedInTestsOnly = st.test_usage.includes(d);
      const entry = { crate: name, target: d, kind, markers, used_in_tests_only: usedInTestsOnly };
      hollowEdges.push(entry);
      const loc = markers.length ? `${markers[0].file}:${markers[0].line}` : `crates/${name}/src/lib.rs`;
      addFinding("P1", "LAY-HOLLOW-01", name, `空壳依赖边：${name} → ${d}（${kind}${usedInTestsOnly ? "；仅测试使用" : ""}）`, {
        file: markers.length ? markers[0].file : `crates/${name}/Cargo.toml`,
        line: markers.length ? markers[0].line : null,
        suggestion: "真实调用后移除 `use wb_x as _;` 占位；若为预留边，登记 docs/HOLLOW_EDGES.md 并给出到期里程碑；不再需要则删 Cargo.toml 依赖",
      });
      void loc;
    }
    for (const u of st.usage) {
      if (!declared.includes(u)) {
        undeclared.push({ crate: name, target: u });
        addFinding("P1", "LAY-UNDECL-01", name, `使用了未声明的内部 crate：${name} 引用 ${u}:: 但 Cargo.toml 未声明（或仅经重导出/feature）`, {
          file: `crates/${name}/Cargo.toml`,
          suggestion: `在 crates/${name}/Cargo.toml 声明 ${u}（须在 R0 允许列内），或改为经 wb_api 契约`,
        });
      }
    }
  }

  // ---- 6) 源码级 findings ----
  for (const name of memberNames) {
    const st = crateStats[name];
    // unsafe（P0）
    for (const h of st.unsafe_hits) {
      addFinding("P0", "LAY-SAFE-01", name, `出现 unsafe 词元：${h.file}:${h.line}（应 0；#![forbid(unsafe_code)]）`, { file: h.file, line: h.line, suggestion: "移除 unsafe 代码；需要底层能力时用安全封装或走主进程裁决" });
    }
    // 通配重导出（P1）
    for (const g of st.glob_reexports) {
      addFinding("P1", "LAY-PUB-01", name, `pub use 通配重导出：${g.file}:${g.line} ${g.text}`, { file: g.file, line: g.line, suggestion: "改为显式 `pub use module::{A, B};` 清单，收窄公共 API 面" });
    }
    // IO（非 IO crate）
    if (st.fs_hits.length && !FS_ALLOWED.has(name)) {
      const first = st.fs_hits[0];
      addFinding("P1", "LAY-IO-01", name, `非 IO crate 出现 std::fs（${st.fs_hits.length} 处）：${first.file}:${first.line}`, {
        file: first.file, line: first.line,
        suggestion: "库 crate 不做文件 I/O：改为 ContentSource/SaveStore 宿主注入；把读盘逻辑移到 wb_headless/wb_app",
      });
    } else if (st.fs_hits.length && FS_TRANSITIONAL.has(name)) {
      addFinding("P2", "LAY-IO-01", name, `过渡期 std::fs：${name} ${st.fs_hits.length} 处（首处 ${st.fs_hits[0].file}:${st.fs_hits[0].line}；P1-2 待改 ContentSource）`, {
        file: st.fs_hits[0].file, line: st.fs_hits[0].line,
        suggestion: "引入 ContentSource trait（wb_api/wb_data），wb_data::load_sources 纯函数；FsContentSource 放宿主",
      });
    }
    // 墙钟
    if (st.clock_hits.length && !CLOCK_ALLOWED.has(name)) {
      const first = st.clock_hits[0];
      const known = CLOCK_KNOWN.has(name);
      addFinding("P2", "LAY-CLK-01", name, `${known ? "已知遥测豁免（待 Clock 注入）" : "非墙钟 crate"} 出现 Instant/SystemTime（${st.clock_hits.length} 处）：${first.file}:${first.line}`, {
        file: first.file, line: first.line,
        suggestion: "内核/库路径不得读墙钟；遥测改 Clock/Telemetry 注入或 feature gate（arch-layering-u38 P1-12）",
      });
    }
    // panic 面（生产）
    const hardPanic = st.unwrap + st.expect + st.panic + st.unreachable;
    if (hardPanic > 0) {
      const sample = st.panic_hits.filter((h) => ["unwrap", "expect", "panic", "unreachable"].includes(h.kind)).slice(0, 4).map((h) => `${h.kind}@${h.file}:${h.line}`).join(", ");
      addFinding("P2", "LAY-PANIC-01", name, `生产代码 panic 面：unwrap=${st.unwrap} expect=${st.expect} panic!=${st.panic} unreachable!=${st.unreachable}（${sample}${hardPanic > 4 ? " …" : ""}）`, {
        file: st.panic_hits[0]?.file ?? null, line: st.panic_hits[0]?.line ?? null,
        suggestion: "可恢复路径改 Result/错误枚举；不变量 expect 必须写 `// invariant: 理由` 并附 `# Panics`；新增计数不得高于基线",
      });
    }
    if (st.todo_macro + st.unimplemented > 0) {
      addFinding("P1", "LAY-STUB-01", name, `生产代码存在 todo!/unimplemented!：todo!=${st.todo_macro} unimplemented!=${st.unimplemented}`, {
        file: st.panic_hits.find((h) => h.kind === "todo!" || h.kind === "unimplemented!")?.file ?? null,
        suggestion: "补齐实现或返回显式错误/占位 trait 默认实现；库生产路径不得留 todo!/unimplemented!",
      });
    }
  }
  // 聚合型 finding
  {
    const todoSum = { todo: 0, fixme: 0, hack: 0, v03: 0 };
    const allowSum = { all: 0, prod: 0 };
    for (const name of memberNames) {
      const st = crateStats[name];
      todoSum.todo += st.todo_comments;
      todoSum.fixme += st.fixme;
      todoSum.hack += st.hack;
      todoSum.v03 += st.todo_v03;
      allowSum.all += st.allow_attr;
      allowSum.prod += st.allow_attr_prod;
    }
    if (todoSum.todo + todoSum.fixme + todoSum.hack > 0) {
      addFinding("P2", "LAY-TODO-01", null, `注释 TODO/FIXME/HACK：TODO=${todoSum.todo}（其中 TODO(v0.3)=${todoSum.v03}） FIXME=${todoSum.fixme} HACK=${todoSum.hack}`, {
        suggestion: "只减不增；TODO(v0.3) 随契约定稿清理；FIXME/HACK 须关联 owner/到期",
      });
    }
    if (allowSum.all > 0) {
      addFinding("P2", "LAY-ALLOW-01", null, `#[allow(...)] 计数：全部=${allowSum.all}（生产=${allowSum.prod}）`, {
        suggestion: "每个 allow 应带理由注释；优先拆函数/加类型而不是压制 lint",
      });
    }
  }
  // 超大文件
  if (oversizedFiles.length) {
    const sorted = [...oversizedFiles].sort((a, b) => b.lines - a.lines);
    const hard = sorted.filter((f) => f.hard);
    const top = sorted.slice(0, 6).map((f) => `${f.file}(${f.lines}${f.test ? ",test" : ""})`).join(", ");
    addFinding(hard.length ? "P1" : "P2", "LAY-SIZE-01", null, `超大文件 >${OVERSIZED_WARN} 行：${sorted.length} 个（>${OVERSIZED_HARD} 行 ${hard.length} 个）；最大：${top}`, {
      file: sorted[0].file,
      suggestion: "按职责拆分子模块（validate/{…}.rs、rules/{…}.rs、story/event/{…}.rs）；测试移 tests/ 或拆文件",
    });
  }
  // 跨 crate 同名类型
  const duplicateTypes = [];
  for (const [tname, occ] of [...typeDefs.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
    const crates = [...new Set(occ.map((o) => o.crate))].sort();
    if (crates.length < 2) continue;
    const entry = {
      name: tname,
      crates,
      count: occ.length,
      occurrences: occ.map((o) => ({ crate: o.crate, file: o.file, line: o.line, kind: o.kind })),
      watchlist: DUPLICATE_TYPE_WATCHLIST.has(tname),
    };
    duplicateTypes.push(entry);
    const watch = entry.watchlist;
    addFinding(watch ? "P1" : "P2", "LAY-TYPE-01", null, `跨 crate 同名类型 ${tname}：${occ.map((o) => `${o.crate}(${o.file}:${o.line})`).join(", ")}`, {
      file: occ[0].file, line: occ[0].line,
      suggestion: watch
        ? "单一 owner：跨 crate 契约类型收归 wb_api/wb_core；内容定义归 wb_data；运行态归 owner crate；其余改名（见 ARCHITECTURE_LAYERING_GUIDELINES §1.1/§7）"
        : "确认是否同名异义；若为跨层共享类型应上移 wb_api/wb_core 或改名区分",
    });
  }

  // --since 过滤（best-effort）：仅保留 <ref>..HEAD + 工作区改动文件相关的 findings（无 file 的全局项保留）
  let sinceInfo = null;
  if (opts.since) {
    const changed = new Set();
    const diff = gitOut(gamePath, ["diff", "--name-only", `${opts.since}...HEAD`]);
    if (diff) diff.split(/\r?\n/).filter(Boolean).forEach((f) => changed.add(f.replace(/\\/g, "/")));
    if (gitStatus) {
      for (const ln of gitStatus.split(/\r?\n/)) {
        const f = ln.slice(3).trim().replace(/^"|"$/g, "");
        if (f) changed.add(f.replace(/\\/g, "/"));
      }
    }
    const before = findings.length;
    for (let i = findings.length - 1; i >= 0; i--) {
      const f = findings[i];
      if (f.file && !changed.has(f.file.replace(/\\/g, "/"))) findings.splice(i, 1);
    }
    sinceInfo = { ref: opts.since, changed_files: changed.size, findings_before: before, findings_after: findings.length };
  }

  // ---- 7) 汇总 ----
  const p0 = findings.filter((f) => f.severity === "P0").length;
  const warn = findings.filter((f) => f.level === "WARN").length;
  const totals = {
    crates: memberNames.length,
    files: 0,
    loc: 0,
    prod_loc: 0,
    pub_lines: 0,
    unsafe: 0,
    unwrap: 0,
    expect: 0,
    panic: 0,
    todo_macro: 0,
    unimplemented: 0,
    unreachable: 0,
    allow_attr: 0,
    allow_attr_prod: 0,
    todo_comments: 0,
    fixme: 0,
    hack: 0,
    todo_v03: 0,
    tests: 0,
    ignored: 0,
    glob_reexports: 0,
    fs_hits: 0,
    clock_hits: 0,
    hollow_edges: hollowEdges.length,
    undeclared: undeclared.length,
    duplicate_type_names: duplicateTypes.length,
    duplicate_types_watchlist: duplicateTypes.filter((d) => d.watchlist).length,
    oversized_files: oversizedFiles.length,
    oversized_hard: oversizedFiles.filter((f) => f.hard).length,
    findings_p0: p0,
    findings_warn: warn,
  };
  const cratesOut = {};
  for (const name of memberNames) {
    const st = crateStats[name];
    for (const k of ["files", "loc", "prod_loc", "pub_lines", "unsafe", "unwrap", "expect", "panic", "todo_macro", "unimplemented", "unreachable", "allow_attr", "allow_attr_prod", "todo_comments", "fixme", "hack", "todo_v03", "tests", "ignored"]) {
      totals[k] += st[k];
    }
    totals.glob_reexports += st.glob_reexports.length;
    totals.fs_hits += st.fs_hits.length;
    totals.clock_hits += st.clock_hits.length;
    cratesOut[name] = {
      layer: LAYERS[name] ?? null,
      files: st.files,
      test_files: st.test_files,
      loc: st.loc,
      prod_loc: st.prod_loc,
      pub_lines: st.pub_lines,
      pub_items: st.pub_items,
      unsafe: st.unsafe,
      unwrap: st.unwrap,
      expect: st.expect,
      panic: st.panic,
      todo_macro: st.todo_macro,
      unimplemented: st.unimplemented,
      unreachable: st.unreachable,
      allow_attr: st.allow_attr,
      allow_attr_prod: st.allow_attr_prod,
      todo_comments: st.todo_comments,
      fixme: st.fixme,
      hack: st.hack,
      todo_v03: st.todo_v03,
      tests: st.tests,
      ignored: st.ignored,
      glob_reexports: st.glob_reexports.length,
      fs_hits: st.fs_hits.length,
      clock_hits: st.clock_hits.length,
      hollow_out: hollowEdges.filter((h) => h.crate === name).length,
      hollow_in: hollowEdges.filter((h) => h.target === name).length,
      max_file: st.max_file,
      panic_hit_details: st.panic_hits.slice(0, 40),
      fs_hit_details: st.fs_hits.slice(0, 40),
      clock_hit_details: st.clock_hits.slice(0, 40),
      unsafe_hit_details: st.unsafe_hits.slice(0, 40),
    };
  }

  // --since 过滤已在汇总前完成（见上）
  const sortedFindings = [...findings].sort((a, b) => {
    const rank = { P0: 0, P1: 1, P2: 2 };
    return rank[a.severity] - rank[b.severity] || String(a.id).localeCompare(String(b.id)) || String(a.crate || "").localeCompare(String(b.crate || ""));
  });
  const status = p0 > 0 ? "FAIL" : warn > 0 ? "WARN" : "PASS";

  const snapshot = {
    schema: SCHEMA_BASELINE,
    generated_at: new Date().toISOString(),
    game_path: gamePath,
    game_head: gameHead,
    game_branch: gameBranch,
    game_dirty: !!gitStatus,
    totals,
    crates: cratesOut,
    hollow_edges: hollowEdges.map((h) => ({ crate: h.crate, target: h.target, kind: h.kind, markers: h.markers, used_in_tests_only: h.used_in_tests_only })),
    duplicate_types: duplicateTypes.map((d) => ({ name: d.name, crates: d.crates, count: d.count, watchlist: d.watchlist })),
    oversized_files: oversizedFiles.map((f) => ({ file: f.file, crate: f.crate, lines: f.lines, test: f.test, hard: f.hard })),
    dependency_matrix: Object.fromEntries(memberNames.map((n) => [n, { layer: LAYERS[n] ?? null, internal: matrix[n].internal, internal_optional: matrix[n].internal_optional, third_party: matrix[n].third_party, third_party_optional: matrix[n].third_party_optional }])),
    findings_summary: { p0, warn, total: sortedFindings.length },
  };

  // ---- 8) 基线对比 ----
  let baselinePath = null;
  if (opts.compare) baselinePath = resolve(process.cwd(), opts.compare);
  else if (!opts.noBaseline && existsSync(DEFAULT_BASELINE)) baselinePath = DEFAULT_BASELINE;
  let comparison = null;
  if (baselinePath) {
    if (!existsSync(baselinePath)) {
      console.error(`check_layering: compare baseline not found: ${baselinePath}`);
    } else {
      try {
        const base = readJson(baselinePath);
        comparison = compareWithBaseline(snapshot, base, baselinePath);
      } catch (e) {
        console.error(`check_layering: compare baseline parse failed: ${e.message}`);
      }
    }
  }

  const result = {
    schema: SCHEMA_RESULT,
    generated_at: snapshot.generated_at,
    game_path: gamePath,
    game_head: gameHead,
    game_branch: gameBranch,
    game_dirty: !!gitStatus,
    rules: {
      layers: LAYERS,
      allowed_internal: ALLOWED_INTERNAL,
      allowed_third_party: ALLOWED_THIRD_PARTY,
      expected_crates: EXPECTED_CRATES,
      oversized_warn: OVERSIZED_WARN,
      oversized_hard: OVERSIZED_HARD,
    },
    summary: {
      status,
      p0,
      warn,
      findings_total: sortedFindings.length,
      ...totals,
    },
    findings: sortedFindings,
    dependencies: {
      matrix,
      edges,
      closure,
      hollow_edges: hollowEdges,
      undeclared,
      cycles,
    },
    metrics: {
      totals,
      crates: cratesOut,
      oversized_files: [...oversizedFiles].sort((a, b) => b.lines - a.lines),
      duplicate_types: duplicateTypes,
      io_clock: {
        fs_allowed: [...FS_ALLOWED],
        fs_transitional: [...FS_TRANSITIONAL],
        clock_allowed: [...CLOCK_ALLOWED],
        clock_known: [...CLOCK_KNOWN],
        fs_by_crate: Object.fromEntries(memberNames.filter((n) => crateStats[n].fs_hits.length).map((n) => [n, crateStats[n].fs_hits])),
        clock_by_crate: Object.fromEntries(memberNames.filter((n) => crateStats[n].clock_hits.length).map((n) => [n, crateStats[n].clock_hits])),
      },
    },
    since: sinceInfo,
    comparison,
  };

  // ---- 9) 输出 ----
  if (opts.out) {
    const outAbs = resolve(process.cwd(), opts.out);
    mkdirSync(dirname(outAbs), { recursive: true });
    writeFileSync(outAbs, JSON.stringify(result, null, 2) + "\n", "utf8");
  }
  if (opts.snapshot) {
    const snapAbs = resolve(process.cwd(), opts.snapshot);
    mkdirSync(dirname(snapAbs), { recursive: true });
    writeFileSync(snapAbs, JSON.stringify(snapshot, null, 2) + "\n", "utf8");
  }
  if (opts.json) {
    process.stdout.write(JSON.stringify(result, null, 2) + "\n");
  } else {
    process.stdout.write(renderHuman(result) + "\n");
  }

  const failedStrict = opts.strict && (result.summary.p0 > 0 || totals.unsafe > 0);
  process.exit(failedStrict ? 1 : 0);
}

// ---------------------------------------------------------------------------
// 基线对比
// ---------------------------------------------------------------------------

function compareWithBaseline(cur, base, basePath) {
  const rows = [];
  const drift = [];
  const bCrates = base.crates || {};
  const cCrates = cur.crates || {};
  const names = [...new Set([...Object.keys(bCrates), ...Object.keys(cCrates)])].sort();
  const num = (o, k) => Number(o?.[k] ?? 0);
  const bHollow = base.hollow_edges || [];
  const cHollow = cur.hollow_edges || [];
  for (const c of names) {
    const a = bCrates[c] || {};
    const b = cCrates[c] || {};
    const row = {
      crate: c,
      loc: { base: num(a, "loc"), cur: num(b, "loc"), delta: num(b, "loc") - num(a, "loc"), pct: pct(num(a, "loc"), num(b, "loc")) },
      pub_lines: { base: num(a, "pub_lines"), cur: num(b, "pub_lines"), delta: num(b, "pub_lines") - num(a, "pub_lines"), pct: pct(num(a, "pub_lines"), num(b, "pub_lines")) },
      unsafe: { base: num(a, "unsafe"), cur: num(b, "unsafe") },
      panics: { base: num(a, "unwrap") + num(a, "expect") + num(a, "panic") + num(a, "unreachable"), cur: num(b, "unwrap") + num(b, "expect") + num(b, "panic") + num(b, "unreachable") },
      tests: { base: num(a, "tests"), cur: num(b, "tests"), delta: num(b, "tests") - num(a, "tests") },
      hollow_out: { base: bHollow.filter((h) => h.crate === c).length, cur: cHollow.filter((h) => h.crate === c).length },
    };
    row.panics.delta = row.panics.cur - row.panics.base;
    rows.push(row);
    if (Math.abs(row.loc.pct) > BASELINE_DRIFT_PCT && row.loc.base >= 200) drift.push(`${c}: LOC ${row.loc.base}→${row.loc.cur} (${row.loc.pct > 0 ? "+" : ""}${row.loc.pct}%) 超过 ±${BASELINE_DRIFT_PCT}%`);
    if (Math.abs(row.pub_lines.pct) > BASELINE_DRIFT_PCT && row.pub_lines.base >= 50) drift.push(`${c}: pub 行 ${row.pub_lines.base}→${row.pub_lines.cur} (${row.pub_lines.pct > 0 ? "+" : ""}${row.pub_lines.pct}%) 超过 ±${BASELINE_DRIFT_PCT}%`);
    if (row.unsafe.cur > row.unsafe.base) drift.push(`${c}: unsafe ${row.unsafe.base}→${row.unsafe.cur}`);
    if (row.panics.cur > row.panics.base) drift.push(`${c}: 生产 panic 面 ${row.panics.base}→${row.panics.cur}（+${row.panics.delta}）`);
    if (row.hollow_out.cur > row.hollow_out.base) drift.push(`${c}: 空壳边 ${row.hollow_out.base}→${row.hollow_out.cur}`);
  }
  const bT = base.totals || {};
  const cT = cur.totals || {};
  const keys = ["crates", "files", "loc", "pub_lines", "unsafe", "unwrap", "expect", "panic", "todo_macro", "allow_attr", "todo_comments", "fixme", "hack", "tests", "hollow_edges", "duplicate_type_names", "oversized_files"];
  const totals = {};
  for (const k of keys) {
    const b = num(bT, k), c = num(cT, k);
    totals[k] = { base: b, cur: c, delta: c - b, pct: k === "loc" || k === "pub_lines" || k === "tests" ? pct(b, c) : null };
  }
  // 新依赖边
  const bDeps = base.dependency_matrix || {};
  const cDeps = cur.dependency_matrix || {};
  const depAdded = [];
  for (const c of Object.keys(cDeps)) {
    const bInt = new Set([...(bDeps[c]?.internal || []), ...(bDeps[c]?.internal_optional || [])]);
    const cInt = new Set([...(cDeps[c].internal || []), ...(cDeps[c].internal_optional || [])]);
    for (const x of cInt) if (!bInt.has(x)) depAdded.push(`${c} → ${x}`);
    const bTp = new Set([...(bDeps[c]?.third_party || []), ...(bDeps[c]?.third_party_optional || [])]);
    const cTp = new Set([...(cDeps[c].third_party || []), ...(cDeps[c].third_party_optional || [])]);
    for (const x of cTp) if (!bTp.has(x)) depAdded.push(`${c} → ${x} (third-party)`);
  }
  if (depAdded.length) drift.push(`新增依赖边：${depAdded.join(", ")}`);
  // 新同名类型
  const bDup = new Set((base.duplicate_types || []).map((d) => d.name));
  const newDup = (cur.duplicate_types || []).map((d) => d.name).filter((n) => !bDup.has(n));
  if (newDup.length) drift.push(`新增跨 crate 同名类型：${newDup.join(", ")}`);
  if (num(cT, "unsafe") > 0) drift.push(`unsafe=${num(cT, "unsafe")}（应为 0）`);
  if (num(cT, "findings_p0") > 0 || (cur.findings_summary && cur.findings_summary.p0 > 0)) drift.push(`P0 findings=${cur.findings_summary?.p0 ?? cT.findings_p0}`);

  return {
    baseline: basePath,
    baseline_generated_at: base.generated_at || null,
    baseline_game_head: base.game_head || null,
    current_game_head: cur.game_head || null,
    rows,
    totals,
    new_duplicate_types: newDup,
    new_dependency_edges: depAdded,
    drift,
  };
}

// ---------------------------------------------------------------------------
// 人类摘要
// ---------------------------------------------------------------------------

function pad(s, n) {
  s = String(s ?? "");
  const w = [...s].reduce((a, ch) => a + (ch.charCodeAt(0) > 0x2e80 ? 2 : 1), 0);
  return s + " ".repeat(Math.max(0, n - w));
}

function renderHuman(r) {
  const L = [];
  const s = r.summary;
  L.push(`check_layering — game @ ${r.game_head.slice(0, 9)} (${r.game_branch}${r.game_dirty ? ", dirty" : ""}) | ${r.generated_at}`);
  L.push(`Status: ${s.status}  (P0=${s.p0}, WARN=${s.warn}, crates=${s.crates}, files=${s.files}, LOC=${s.loc}, pub=${s.pub_lines}, unsafe=${s.unsafe}, hollow=${s.hollow_edges}, dupTypes=${s.duplicate_type_names}, oversized=${s.oversized_files})`);
  L.push("");
  L.push("== 1. 依赖矩阵（内部 / 第三方 / 空壳）==");
  L.push(`${pad("crate", 14)} ${pad("layer", 5)} ${pad("internal deps", 46)} ${pad("third-party", 26)} hollow`);
  for (const c of Object.keys(r.dependencies.matrix)) {
    const m = r.dependencies.matrix[c];
    const hollow = s.hollow_edges ? r.dependencies.hollow_edges.filter((h) => h.crate === c).map((h) => h.target) : [];
    L.push(`${pad(c, 14)} ${pad(m.layer === null ? "?" : "L" + m.layer, 5)} ${pad(m.internal.length ? m.internal.join(", ") : "—", 46)} ${pad([...m.third_party, ...m.third_party_optional.map((x) => x + "?"), ...m.internal_optional.map((x) => x + "?")].join(", ") || "—", 26)} ${hollow.length ? hollow.join(",") : "-"}`);
  }
  L.push("");
  L.push("== 2. 违规（P0 → FAIL）==");
  const p0s = r.findings.filter((f) => f.severity === "P0");
  if (!p0s.length) L.push("无（依赖方向/环/unsafe/第三方授予全部通过）");
  else for (const f of p0s) L.push(`[FAIL] ${f.id} ${f.crate || "-"}: ${f.detail}${f.file ? ` (${f.file}${f.line ? ":" + f.line : ""})` : ""}`);
  L.push("");
  L.push("== 3. 警告（WARN）按规则汇总 ==");
  const warnBy = new Map();
  for (const f of r.findings.filter((x) => x.level === "WARN")) {
    if (!warnBy.has(f.id)) warnBy.set(f.id, []);
    warnBy.get(f.id).push(f);
  }
  if (!warnBy.size) L.push("无");
  for (const [id, arr] of warnBy) L.push(`  ${pad(id, 14)} × ${String(arr.length).padStart(3)}  ${arr.slice(0, 3).map((f) => f.detail).join(" | ").slice(0, 220)}${arr.length > 3 ? " …" : ""}`);
  L.push("");
  L.push("== 4. crate 度量 ==");
  L.push(`${pad("crate", 14)} ${pad("files", 5)} ${pad("LOC", 7)} ${pad("pub", 6)} ${pad("unsafe", 6)} ${pad("unwrap", 6)} ${pad("expect", 6)} ${pad("panic", 5)} ${pad("todo!", 5)} ${pad("allow", 5)} ${pad("TODO", 5)} ${pad("FIXME", 5)} ${pad("HACK", 4)} ${pad("tests", 5)} fs clk`);
  for (const [c, m] of Object.entries(r.metrics.crates)) {
    L.push(`${pad(c, 14)} ${pad(m.files, 5)} ${pad(m.loc, 7)} ${pad(m.pub_lines, 6)} ${pad(m.unsafe, 6)} ${pad(m.unwrap, 6)} ${pad(m.expect, 6)} ${pad(m.panic, 5)} ${pad(m.todo_macro + m.unimplemented, 5)} ${pad(m.allow_attr, 5)} ${pad(m.todo_comments, 5)} ${pad(m.fixme, 5)} ${pad(m.hack, 4)} ${pad(m.tests, 5)} ${m.fs_hits} ${m.clock_hits}`);
  }
  L.push(`${pad("TOTAL", 14)} ${pad(s.files, 5)} ${pad(s.loc, 7)} ${pad(s.pub_lines, 6)} ${pad(s.unsafe, 6)} ${pad(s.unwrap, 6)} ${pad(s.expect, 6)} ${pad(s.panic, 5)} ${pad(s.todo_macro + s.unimplemented, 5)} ${pad(s.allow_attr, 5)} ${pad(s.todo_comments, 5)} ${pad(s.fixme, 5)} ${pad(s.hack, 4)} ${pad(s.tests, 5)} ${s.fs_hits} ${s.clock_hits}`);
  L.push("");
  L.push(`== 5. 超大文件（>${r.rules.oversized_warn} 行）==`);
  const big = r.metrics.oversized_files;
  if (!big.length) L.push("无");
  else for (const f of big.slice(0, 20)) L.push(`  ${String(f.lines).padStart(6)}  ${f.file}${f.test ? "  [test]" : ""}${f.hard ? "  [>1500]" : ""}`);
  if (big.length > 20) L.push(`  … 共 ${big.length} 个`);
  L.push("");
  L.push("== 6. 跨 crate 同名类型 ==");
  const dups = r.metrics.duplicate_types;
  if (!dups.length) L.push("无");
  else for (const d of dups) L.push(`  ${d.watchlist ? "*" : " "} ${pad(d.name, 22)} ${d.crates.join(", ")}`);
  L.push("  （* = 重点观察名单）");
  L.push("");
  L.push("== 7. IO / 墙钟命中（生产代码）==");
  const io = r.metrics.io_clock;
  const fsCrates = Object.keys(io.fs_by_crate);
  if (!fsCrates.length) L.push("  std::fs: 无");
  else for (const c of fsCrates) L.push(`  std::fs  ${c}: ${io.fs_by_crate[c].length} 处（首处 ${io.fs_by_crate[c][0].file}:${io.fs_by_crate[c][0].line}）${io.fs_allowed.includes(c) ? (io.fs_transitional.includes(c) ? " [过渡期允许]" : " [允许]") : " [越界]"}`);
  const clkCrates = Object.keys(io.clock_by_crate);
  if (!clkCrates.length) L.push("  Instant/SystemTime: 无");
  else for (const c of clkCrates) L.push(`  clock   ${c}: ${io.clock_by_crate[c].length} 处（首处 ${io.clock_by_crate[c][0].file}:${io.clock_by_crate[c][0].line}）${io.clock_allowed.includes(c) ? " [允许]" : io.clock_known.includes(c) ? " [已知遥测豁免]" : " [越界]"}`);
  L.push("");
  if (r.comparison) {
    const c = r.comparison;
    L.push(`== 8. 基线对比（${c.baseline}${c.baseline_game_head ? ` @ ${String(c.baseline_game_head).slice(0, 9)}` : ""} → 当前 @ ${String(c.current_game_head).slice(0, 9)}）==`);
    L.push(`${pad("crate", 14)} ${pad("LOC", 20)} ${pad("pub", 16)} ${pad("panic面", 12)} ${pad("tests", 10)} ${pad("hollow", 8)} unsafe`);
    for (const row of c.rows) {
      L.push(`${pad(row.crate, 14)} ${pad(`${row.loc.base}→${row.loc.cur} (${row.loc.delta >= 0 ? "+" : ""}${row.loc.delta}, ${row.loc.pct >= 0 ? "+" : ""}${row.loc.pct}%)`, 20)} ${pad(`${row.pub_lines.base}→${row.pub_lines.cur} (${row.pub_lines.delta >= 0 ? "+" : ""}${row.pub_lines.delta})`, 16)} ${pad(`${row.panics.base}→${row.panics.cur}`, 12)} ${pad(`${row.tests.base}→${row.tests.cur}`, 10)} ${pad(`${row.hollow_out.base}→${row.hollow_out.cur}`, 8)} ${row.unsafe.base}→${row.unsafe.cur}`);
    }
    const t = c.totals;
    L.push(`${pad("TOTAL", 14)} LOC ${t.loc.base}→${t.loc.cur} (${t.loc.pct >= 0 ? "+" : ""}${t.loc.pct}%) | pub ${t.pub_lines.base}→${t.pub_lines.cur} (${t.pub_lines.pct >= 0 ? "+" : ""}${t.pub_lines.pct}%) | unsafe ${t.unsafe.base}→${t.unsafe.cur} | hollow ${t.hollow_edges.base}→${t.hollow_edges.cur} | dupTypes ${t.duplicate_type_names.base}→${t.duplicate_type_names.cur} | oversized ${t.oversized_files.base}→${t.oversized_files.cur}`);
    if (c.drift.length) {
      L.push("  漂移提示：");
      for (const d of c.drift) L.push(`    - ${d}`);
    } else {
      L.push("  无漂移告警（±15% 阈值内，无新增 unsafe/空壳边/同名类型/依赖边）。");
    }
    L.push("");
  }
  L.push("提示：JSON 输出用 --json；保存基线 --snapshot <file>；对比 --compare <file>；严格门禁 --strict；帮助 --help。");
  return L.join("\n");
}

main();
