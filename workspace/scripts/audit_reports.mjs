// 机械审查 reports/ 与 synthesis/ 产物：存在性、字数和章节、锚点统计；可选回写 manifest。
// 用法：node workspace/scripts/audit_reports.mjs [--reports] [--themes] [--volumes] [--update]
import { readFileSync, writeFileSync, existsSync, readdirSync } from "node:fs";
import { resolve, join } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const MANIFEST = resolve(ROOT, "workspace/manifest.json");
const args = process.argv.slice(2);
const flags = new Set(args.filter((a) => a.startsWith("--")));
const ALL = !flags.has("--reports") && !flags.has("--themes") && !flags.has("--volumes") || flags.has("--all");

const CJK = /[\u4e00-\u9fff]/g;
const lines = (s) => s.split(/\r?\n/);
const countCjk = (s) => (s.match(CJK) || []).length;
const h2 = (s) => lines(s).filter((l) => /^##\s/.test(l)).map((l) => l.replace(/^##\s+/, "").trim());

const REPORT_SECTIONS = ["元信息", "定位与架构总览", "核心模拟循环", "世界生成与环境", "实体、AI", "宏观系统", "关键数据模型", "架构范式", "性能优化", "存档、序列化", "表现层", "可直接迁移", "避坑", "关键源码导读", "局限与未验证"];
const SUMMARY_SECTIONS = ["五大精华", "可复用设计", "避坑与不要照抄", "独特亮点", "对自研 WorldBox-like", "局限与未验证", "关键源码路径", "置信度与推荐精读指数"];

function checkSections(h2s, needed) {
  const missing = [];
  for (const n of needed) if (!h2s.some((h) => h.includes(n))) missing.push(n);
  return missing;
}
function anchorCount(s) {
  // 反引号里带路径+行号，或裸 path:line
  const m = s.match(/`[^`\n]*?[A-Za-z0-9_\-./\\]+\.[A-Za-z0-9]+:\d+[^`\n]*`|`[^`\n]*?[A-Za-z0-9_\-./\\]+:\d+[^`\n]*`|[A-Za-z0-9_\-]+\.(?:cs|cpp|hpp|h|c|rs|ts|tsx|js|lua|py|java|zig|xml|json|md|yml|yaml|toml|txt|gd|mjs):\d+/g);
  return m ? m.length : 0;
}

const manifest = flags.has("--update") ? JSON.parse(readFileSync(MANIFEST, "utf8")) : null;
const rows = [];

if (ALL || flags.has("--reports")) {
  const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
  for (const it of m.items) {
    const rp = resolve(ROOT, it.research.report), sp = resolve(ROOT, it.research.summary);
    const tier = it.tier, cat = it.category;
    const minReport = cat === "W" ? 1200 : tier === 1 ? 9000 : tier === 2 ? 4500 : 2000;
    const r = existsSync(rp) ? readFileSync(rp, "utf8") : null;
    const s = existsSync(sp) ? readFileSync(sp, "utf8") : null;
    const row = {
      id: it.id, tier, cat, report: !!r, reportCjk: r ? countCjk(r) : 0, reportMin: minReport,
      reportSecMissing: r ? checkSections(h2(r), REPORT_SECTIONS) : REPORT_SECTIONS,
      anchors: r ? anchorCount(r) : 0,
      summary: !!s, summaryCjk: s ? countCjk(s) : 0,
      summarySecMissing: s ? checkSections(h2(s), SUMMARY_SECTIONS) : SUMMARY_SECTIONS,
    };
    row.ok = row.report && row.summary && row.reportCjk >= minReport && row.reportSecMissing.length === 0 && row.summarySecMissing.length === 0;
    rows.push(row);
    if (manifest) {
      const item = manifest.items.find((x) => x.id === it.id);
      item.research.size_bytes = r ? Buffer.byteLength(r) : null;
      item.research.chars = r ? r.length : 0;
      item.research.cjk = row.reportCjk;
      item.research.summary_chars = s ? s.length : 0;
      item.research.anchors = row.anchors;
      item.research.audit_ok = row.ok;
    }
  }
}

if (flags.has("--themes") || flags.has("--volumes")) {
  const dir = flags.has("--volumes") && !flags.has("--themes") ? "synthesis/volumes" : "synthesis/themes";
  const d = resolve(ROOT, dir);
  if (existsSync(d)) {
    for (const f of readdirSync(d).filter((f) => f.endsWith(".md")).sort()) {
      const txt = readFileSync(join(d, f), "utf8");
      const min = dir.endsWith("volumes") ? 8000 : 5000;
      const cjk = countCjk(txt);
      const hasExec = /##\s*执行摘要/.test(txt);
      const hasConf = /##\s*(分歧|开放冲突)/.test(txt);
      rows.push({ id: `${dir}/${f}`, cjk, min, ok: cjk >= min && hasExec, meta: `exec=${hasExec} conflict=${hasConf}` });
    }
  }
}

let bad = 0;
for (const r of rows) {
  if (!r.ok) bad++;
  if (r.report !== undefined) {
    console.log(`${r.ok ? "OK  " : "WARN"} ${r.id.padEnd(26)} report=${r.report ? r.reportCjk + "/" + r.reportMin : "MISSING"}${r.reportSecMissing.length ? " secMiss=" + r.reportSecMissing.join("|") : ""} anchors=${r.anchors} summary=${r.summary ? r.summaryCjk : "MISSING"}${r.summarySecMissing.length ? " sumMiss=" + r.summarySecMissing.join("|") : ""}`);
  } else {
    console.log(`${r.ok ? "OK  " : "WARN"} ${r.id.padEnd(52)} cjk=${r.cjk}/${r.min} ${r.meta}`);
  }
}
console.log(`\n[audit] total=${rows.length} ok=${rows.length - bad} warn=${bad}`);
if (manifest) { manifest.updated_at = new Date().toISOString(); writeFileSync(MANIFEST, JSON.stringify(manifest, null, 2) + "\n", "utf8"); console.log("[audit] manifest updated"); }
