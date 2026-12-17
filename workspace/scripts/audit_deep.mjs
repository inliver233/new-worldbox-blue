// 终极深度审查：检查每个项目产物（REPORT / parts / APPENDIX / READING_LOG / ESSENCE / notes / EXTRA_INDEX）并汇总。
// 用法：node workspace/scripts/audit_deep.mjs [--update] [--json]
import { readFileSync, writeFileSync, existsSync, readdirSync, statSync } from "node:fs";
import { resolve, join } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const MANIFEST = resolve(ROOT, "workspace/manifest.json");
const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
const CJK = /[\u4e00-\u9fff]/g;
const cjk = (s) => (s.match(CJK) || []).length;
const read = (p) => (existsSync(p) ? readFileSync(p, "utf8") : "");
function walkMd(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, e.name);
    if (e.isDirectory()) walkMd(p, out);
    else if (e.name.endsWith(".md")) out.push(p);
  }
  return out;
}
const rows = [];
for (const it of m.items) {
  const base = resolve(ROOT, "reports", it.id);
  if (!existsSync(base)) continue;
  const report = read(join(base, "REPORT.md"));
  const extra = walkMd(base).filter((p) => !/[\\/](REPORT|SUMMARY)\.md$/.test(p));
  let extraCjk = 0;
  for (const p of extra) extraCjk += cjk(read(p));
  const appendix = walkMd(base).filter((p) => /APPENDIX/i.test(p)).reduce((a, p) => a + cjk(read(p)), 0);
  const reading = read(join(base, "READING_LOG.md"));
  const readingRows = reading.split(/\r?\n/).filter((l) => /^\|/.test(l) && !/^\|\s*-+/.test(l) && !/文件\s*\|/.test(l)).length;
  const essence = read(join(base, "ESSENCE.md"));
  const essenceCount = (essence.match(/^###\s*精华/mg) || []).length;
  const notesDir = join(base, "notes");
  const notes = walkMd(notesDir);
  const notesImpl = notes.filter((p) => /[\\/]implemented[\\/]/.test(p)).length;
  const notesRej = notes.filter((p) => /[\\/]rejected[\\/]/.test(p)).length;
  const hasSelfTest = /##\s*15[.\s、]?.*架构自测/.test(report) || /架构自测/.test(report);
  const summary = read(join(base, "SUMMARY.md"));
  const tier = it.tier, cat = it.category;
  const minReport = cat === "W" ? 3000 : tier === 1 ? 13000 : tier === 2 ? 7000 : 4000;
  const row = {
    id: it.id, tier, cat,
    reportCjk: cjk(report), minReport, summaryCjk: cjk(summary),
    extraFiles: extra.length, extraCjk, appendixCjk: appendix, readingRows, essenceCount,
    notes: notes.length, notesImpl, notesRej, hasSelfTest,
  };
  row.ok = row.reportCjk >= minReport && readingRows > 0 && essenceCount > 0 && notes.length > 0 && appendix > 0;
  rows.push(row);
  if (process.argv.includes("--update")) {
    const item = m.items.find((x) => x.id === it.id);
    item.research.deep = { ...row, updated_at: new Date().toISOString() };
  }
}
const width = 26;
console.log(`id`.padEnd(width) + "REPORT/min".padEnd(16) + "SUMMARY".padEnd(9) + "extra(files/cjk)".padEnd(19) + "APPENDIX".padEnd(10) + "READLOG".padEnd(9) + "ESSENCE".padEnd(9) + "notes(i/r)".padEnd(11) + "selfTest");
for (const r of rows) {
  console.log(r.id.padEnd(width) + `${r.reportCjk}/${r.minReport}`.padEnd(16) + String(r.summaryCjk).padEnd(9) + `${r.extraFiles}/${r.extraCjk}`.padEnd(19) + String(r.appendixCjk).padEnd(10) + String(r.readingRows).padEnd(9) + String(r.essenceCount).padEnd(9) + `${r.notes}(${r.notesImpl}/${r.notesRej})`.padEnd(11) + (r.hasSelfTest ? "Y" : "-"));
}
console.log(`\n[audit_deep] rows=${rows.length} ok=${rows.filter((r) => r.ok).length} warn=${rows.filter((r) => !r.ok).length}`);
if (process.argv.includes("--update")) {
  m.updated_at = new Date().toISOString();
  writeFileSync(MANIFEST, JSON.stringify(m, null, 2) + "\n", "utf8");
  console.log("[audit_deep] manifest updated (research.deep)");
}
