# 专题冻结就绪检查（themes-freeze-readiness）

- 日期：2026-12-17（21:20 +08:00）｜任务：`fix-themes-final` 自查｜依据：`themes-final-signoff.md` §0/§5、`fix-themes-final-log.md`、`CONTRACTS-R0.md` v0.3.1/v0.3.2、`SHARED_CONTEXT.md` §9–§14。
- 对象：`synthesis/themes/01…20*.md`（20 主文 + 6 附录：01/04/10/12/15/20）、`synthesis/themes/notes/`（20 篇）、`synthesis/themes/EXTRA_INDEX.md`。
- 结论：**残余 P1 = 0；20 篇专题（含 6 附录）+ 20 Note + EXTRA_INDEX 可冻结**。16 篇已冻结专题未动；4 篇需小修专题（01/03/14/19）的 4 条 P1（TH-01…TH-04）全部关闭。

---

## §1 4 条 P1 关闭复核（逐项 grep + 人工确认）

| 编号 | 专题 | 检查 | 结果 | 现盘证据（修后行号） |
|---|---|---|---|---|
| **TH-01** | 01 (+附录) | 旧 11 字段 / `位 4–7 保留` / `1 B 对齐填充` / `NO_DOWNSTREAM` / `resource 移出热层` | **0 有效命中** | 01:13,72–75,92,311–321,329,401；附录:3,5,11–14,16–32,34–53,73,215；均为 R0 v0.3.1 `C-01` 12 字段零填充（`resource@1`、`state@11` 位 4–7 `stage`、`flags` 8 位名含 `SPARE7`、`flow_dir` level=0 方向清零）。grep 仅剩否定句“无 1 B 对齐填充行”“不另加热层”“不作无下游”“12 字段” |
| **TH-02** | 03 | `ElemCell` / `stamp: u16` / `SystemId::Elem`（非 `ELEM`） | **0 命中** | 03:158,212–233,378–379,389,398,419,453,480,492,514–530；`ElemChunk` 持久 4 B/格=`kind+aux+temp_cx10`（`size_of==4096`）+ 瞬态 `moved:[u64;16]`（128 B/块，每 tick 重建、不入档、不入每格预算）；`SystemId::ELEM`。全 20 篇中 `ElemCell` 仅 15:238（“不扩 03 的 4 B `ElemCell`”历史指称，属已冻结篇） |
| **TH-03** | 14 (+Note) | `hash_every_ticks` / `H=50` 承载全图 `world_hash` / `world_hash: world_hash(world)` 每 50 tick | **0 有效命中** | 14:81,257–264,296–302,326,336,608；Note-14:16。改为 `state_hash_ticks=50` 只报轻量 `StateHash`/`PartsHash`；全图 `world_hash` 仅低频（`world_hash_ticks=400` 或命令驱动 `HashCadence`）；含“禁止每 50 tick 全图 `world_hash`（save-bench 1024² 23.2 ms / 2048² 93.7 ms）”。grep 仅剩 L261/L264 的禁止句/低频句 |
| **TH-04** | 19 (+Note) | `相机驱动模拟 LOD` / `逻辑 LOD 由相机驱动`（非反例语境） | **0 有效命中** | 19:18（06-rim-rs 行标“**反例：违背 C-03/D-02，自研不照搬**”）、82（“渲染 LOD 随缩放/镜头；**模拟 LOD 由持久模拟状态分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定，不得由渲染相机决定**”）、83（机制句尾标反例）；Note-19:18 同步。L18 的“逻辑 LOD 由相机驱动”仅出现在反例标注内 |

## §2 顺带关闭的 P2（仅 4 篇内，signoff §5.2 归入 01/03/14/19 的项）

| 项 | 专题 | 结果 | 证据 |
|---|---|---|---|
| 一句话结论 ≤80（TH-01 附带 / TH-13） | 01、14 | PASS（57 / 70 字） | 01:7、14:7（CJK 计数脚本） |
| 省略号锚点回填（TH-13 / TH-20 同类） | 14（9 处 → 0）、19（1 处 → 0） | PASS | 14:21,24,109,111,115,476,495,501 全路径（`ecs.md:313-439` 截到文件 439 行末）；19:217 `19-citybound:cb_simulation/src/land_use/ui/mod.rs`；01/03/14/19 `\.\.\./` = 0 |
| Q7“帧同步”→“锁步”（TH-13） | 14 | PASS | 14:178 |
| M-03/M-08-7 纹理三档表（TH-18） | 19 (+Note) | PASS | 19:150,404；Note-19:23（low ≤16 / medium ≤64 / high ≤128 MiB；high 主图集 `atlas_entities` 4096²、其余 ≤2048²） |
| EV-P17…P24 带戳引用（TH-18） | 19 (+Note) | PASS | 19:192,253,313,398–404,501（【原型实测·开发机】[原型未迁移]；rt640 20k 串行 P95 0.933 ms；Bevy 内置 20k 未达 B4） |
| `performance.ts` 行号（TH-18/R2-14） | 19 | PASS | 19:584 `:8-12,53-61`（文件 61 行） |
| M-13 渲染 LOD 裁决对齐（并发写入保留 + 对齐） | 19 (+Note) | PASS | 19:86,192（并发进程 M-13 注）；19:211,313,501 与 Note-19:18 由“待 R0-OPEN-12 裁定”对齐为“主进程 M-13 已裁：以蓝图 10 章 §4.3/§9.3 为唯一来源”；`待主进程按 R0-OPEN-12` = 0 |

## §3 全 20 篇（+6 附录）残余 P1 扫描（行级正则；2026-12-17 21:20 实测）

| 扫描项（应改为） | 命中文件 | 有效命中 | 说明 |
|---|---|---:|---|
| `11 个?字段` / `位 4[–-]7 保留` / `1 B 对齐填充` / `NO_DOWNSTREAM` | 01 主文 72、附录 11 | 0 | 均为否定句（“无 1 B 对齐填充行”“不作无下游标记”） |
| `ElemCell` / `stamp: ?u16` / `SystemId::Elem(?![A-Z])` | 15:238 | 0 | 15 为“不扩 03 的 4 B `ElemCell`”历史指称（已冻结篇，非旧布局） |
| `hash_every_ticks` / `world_hash: world_hash(world)` / `H=50.*world_hash` | 14:261,264 | 0 | 均为“全图低频；禁止每 50 tick 全图”句 / `H=50` 仅承载 `StateHash` 注 |
| `相机驱动模拟 ?LOD` | — | 0 | 全 0 |
| `\.\.\./`（01/03/14/19） | — | 0 | 全 0 |
| 19“待主进程按 R0-OPEN-12 裁定” | — | 0 | 已对齐 M-13 |

## §4 notes verify（实跑）

```text
AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
→ ok: 20 note(s) tree and relative links verified   (exit 0)
AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
→ ok: 20 note(s) verified                           (exit 0)
```

- 同步修订 4 篇 Note（01/03/14/19）；其余 16 篇 Note 未动。

## §5 冻结判定（20 篇）

| 专题 | 残余 P1 | 残余 P2（有效） | 可冻结 |
|---|---:|---:|---|
| 01 worldgen-terrain (+附录) | 0 | 0（签名/锚点/结论已顺手清） | 是 |
| 02 ecology-biomes | 0 | 1（TH-05 v0.1 版本标签） | 是（冻结时按 signoff 原判） |
| 03 cellular-automata-grid-physics | 0 | 0（派内 P2 仅 SystemId，已随 TH-02 清） | 是 |
| 04 architecture-paradigms (+附录) | 0 | 1（TH-20 wb_engine） | 是 |
| 05 simulation-loop-scheduling | 0 | 1 组（TH-06） | 是 |
| 06 agent-ai-jobs | 0 | 1（TH-21） | 是 |
| 07 pathfinding-spatial-index | 0 | 1（TH-07） | 是 |
| 08 civilization-politics | 0 | 1 组（TH-08） | 是 |
| 09 economy-trade-production | 0 | 1（TH-09） | 是 |
| 10 evolution-alife (+附录) | 0 | 1（TH-10） | 是 |
| 11 performance-parallel-gpu | 0 | 1（TH-11） | 是 |
| 12 save-determinism-replay (+附录) | 0 | 0 | 是 |
| 13 data-driven-modding-reverse | 0 | 1 组（TH-12） | 是 |
| 14 multiplayer-networking | 0 | 0（派内 P2 已随 TH-03 清） | 是 |
| 15 combat-health (+附录) | 0 | 1（TH-14 可选） | 是 |
| 16 social-simulation-narrative | 0 | 1 组（TH-15） | 是 |
| 17 llm-agent-world-sim | 0 | 1（TH-16） | 是 |
| 18 map-generators-editors | 0 | 1 组（TH-17） | 是 |
| 19 rendering-ui-god-tools | 0 | 0（派内 P2 已随 TH-04/TH-18 清） | 是 |
| 20 engineering-pitfalls (+附录) | 0 | 1 组（TH-19） | 是 |

- **20/20 可冻结**（严格口径：残余 P1 = 0；未关闭 P2 仅剩 signoff §5.2 的 TH-05…TH-22 中 02/04/05/06/07/08/09/10/11/13/15/16/17/18/20 条，按 signoff §0 原判为“可冻结（P2 清理）”，并入 R2 融合/分册批处理，不阻塞冻结）。
- 冻结后如再发现与 R0 v0.3.1/v0.3.2 冲突，按 signoff 约定以 `CONTRACTS-R0.md` 为准走 `[CONTRACT-CHANGE]`，不回写已冻结专题。

---

*（本报告由 `fix-themes-final` 子进程产出；同批写入 `fix-themes-final-log.md` 并在 `themes-final-signoff.md` 末尾追加「fix-themes-final 之后」节。）*
