// 记录一次派发批次：stdin 传入 JSON 数组 [{id, agent}]，更新 manifest 为 researching 并写并发日志。
import { readFileSync, writeFileSync, appendFileSync } from "node:fs";
import { resolve } from "node:path";
const ROOT = resolve(import.meta.dirname, "../..");
const MANIFEST = resolve(ROOT, "workspace/manifest.json");
const CONC = resolve(ROOT, "workspace/logs/concurrency.log");
const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
let input = "";
process.stdin.setEncoding("utf8");
for await (const c of process.stdin) input += c;
const batch = JSON.parse(input);
const now = new Date().toISOString();
for (const { id, agent, kind } of batch) {
  const it = m.items.find((x) => x.id === id);
  if (!it) { console.error("unknown", id); continue; }
  it.status = "researching";
  it.research.status = "researching";
  it.research.agent_id = agent ?? null;
  it.research.kind = kind ?? "project";
  it.research.started_at = now;
}
m.updated_at = now;
writeFileSync(MANIFEST, JSON.stringify(m, null, 2) + "\n", "utf8");
const inflight = m.items.filter((i) => i.research.status === "researching");
const line = `${now} event=dispatch batch=${batch.length} inflight=${inflight.length} ids=${batch.map((b) => b.id).join(",")}\n`;
appendFileSync(CONC, line, "utf8");
console.log(line.trim());
