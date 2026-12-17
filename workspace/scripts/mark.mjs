// 主进程状态机工具：更新 manifest.json 中单个目标状态并写事件日志。
// 用法:
//   node workspace/scripts/mark.mjs <id> <status> [--agent <agentId>] [--note <text>]
//   node workspace/scripts/mark.mjs --queue            # 按既定优先级打印未完成队列
//   node workspace/scripts/mark.mjs --summary          # 打印各状态计数
import { readFileSync, writeFileSync, appendFileSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const MANIFEST = resolve(ROOT, "workspace/manifest.json");
const LOG = resolve(ROOT, "workspace/logs/state_events.jsonl");
mkdirSync(resolve(ROOT, "workspace/logs"), { recursive: true });
const m = JSON.parse(readFileSync(MANIFEST, "utf8"));
const args = process.argv.slice(2);
const save = () => { m.updated_at = new Date().toISOString(); writeFileSync(MANIFEST, JSON.stringify(m, null, 2) + "\n", "utf8"); };
const logEv = (ev) => appendFileSync(LOG, JSON.stringify({ ts: new Date().toISOString(), ...ev }) + "\n", "utf8");

if (args[0] === "--queue") {
  const pending = m.items.filter((i) => !["researched", "reviewed"].includes(i.research.status));
  for (const it of pending) console.log(`${it.id}\t${it.category}\ttier=${it.tier}\tkind=${it.kind}\tstatus=${it.status}\tresearch=${it.research.status}`);
  process.exit(0);
}
if (args[0] === "--summary") {
  const c = {};
  for (const it of m.items) { const k = `${it.status}/${it.research.status}`; c[k] = (c[k] ?? 0) + 1; }
  console.log(c);
  process.exit(0);
}

const id = args[0], status = args[1];
const getOpt = (f) => { const i = args.indexOf(f); return i >= 0 ? args[i + 1] : undefined; };
const it = m.items.find((x) => x.id === id);
if (!it) { console.error("unknown id", id); process.exit(1); }
it.status = status;
if (it.research && ["pending", "researching", "researched", "reviewed", "rework"].includes(status)) it.research.status = status;
const agent = getOpt("--agent"); if (agent) it.research.agent_id = agent;
const note = getOpt("--note");
const now = new Date().toISOString();
if (status === "researching") it.research.started_at = now;
if (status === "researched") it.research.finished_at = now;
logEv({ id, status, agent: agent ?? null, note: note ?? null });
save();
console.log(`[mark] ${id} -> ${status}${agent ? " agent=" + agent : ""}`);
