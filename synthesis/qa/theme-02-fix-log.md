# 专题 02 修订日志（theme-02-fix-log）

> 依据：`synthesis/qa/theme-review-round2.md` R2-01（P0）、R2-13/R2-14（P2）；`synthesis/CONFLICT_ADJUDICATION.md` A-01、D-01、D-07；`synthesis/blueprint/CONTRACTS-R0.md` v0.1 §C-01（12 字段零填充 16 B，`resource` 在热层 offset 1）。日期：2026-12-17。

## 改动清单

1. **R2-01（P0）字段表按 CONTRACTS-R0 §C-01 / D-01 重写（`02-ecology-biomes.md` 共识 12、§0 `TerrainBaseCell`→`TerrainBase`、§3 顶极恢复、§6 火、R1、附录索引；Agent Note 同步）** — `TerrainBase` 改为 12 字段零填充 16 B：`biome u8, resource u8, elev i16, water u8, moist u8, temp i8, veg u8, tree u8, flags u8, flow_dir u8, state u8, owner u32`（offset 0..15，`size_of==16`/`align==4` 断言）；`state` 为火/冰唯一权威（位 0–1 火 0 无/1 燃烧/2 焦土、位 2–3 冰 0 无/1 薄冰/2 厚冰、位 4–7 stage 0 稳定/1–7 退化深度/8–15 恢复阶段），`flags` 移除火/冰位（仅 FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7），`rsv` 删除，`flow_dir` 高 3 位方向、低 5 位河流等级（level=0 无下游，禁止 `8<<5`），`resource` 保留在热层；`state.fire==1` ⇔ `Burns` 同格条目；`EcoDynamic` 64×64 块懒分配 `grazed/recover`（2 B/格，可选 aux 3 B；`recover`=剩余恢复季度 0–20，`grazed` 每 10 tick 衰减 1）；`shadow: Vec<i8>`、`NPP`、`river_flow`/`RiverClass` 为派生（不存档、不入 `world_hash`）；同步修正 L117「火/冰复用 flags 位」、L297「flags.FIRE/ICE」、L370「state=焦土」等混用表述。
2. **R2-01 附带 · D-07 一致性（群系语义与随机派生）** — 群系由「priority 降序 + 命中即 break」改为 D-07「后者覆盖」：有序表从前往后逐条匹配、匹配即覆盖、最后匹配者胜出、不提前 break，`rocky-wasteland` 首位无条件兜底，`priority` 随表序单调不减（冲突 2、共识 1、C07、§0 `BiomeRule`/§1 伪代码、决策矩阵、避坑 1、M1、R1/R9、锚点 85 同步）；随机统一为 `hash(worldSeed, 用途, 代, 区域, 物种[, cell, tick/时间桶])`（共识 5/9、冲突 6、§3/§5/§6 伪代码、避坑 4、M4/M5）。
3. **R2-13/R2-14（P2，顺手修正）** — `05:src/...` 补全为 `05-stella-dei:src/simulation/planet.zig:1402-1453`；`16-veloren:rtsim/src/rule/replenish_resources.rs:11-52`→`:11-45`（文件 45 行）；`01-ashfolk:src/simulation/society/jobs/chop-job.ts:13-21,46-87`→`:13-21,46-81`（文件 81 行）。
4. **Q 表/交互修正** — `INBOX.md` 中本人（theme-02）三条记录的 `flags` 火/冰表述同步改为 `state` 口径（不改他人行）。

## 验证

- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
- 残余检索（`02-ecology-biomes.md` 与 Agent Note）：`TerrainBaseCell`=0、`flags.FIRE`=0、`flags.ICE`=0、`hash01(seed`=0、`命中即 break`=0、`rsv`=0、`bit2 ICE`=0、`bit4 FIRE`=0；`break` 仅出现在「不提前 break/无 break」的否定表述。
