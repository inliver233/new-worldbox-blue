# 专题 01 修订日志（theme-01-fix-log）

> 依据：`synthesis/CONFLICT_ADJUDICATION.md` §A A-01、§D D-01/D-02；`synthesis/qa/theme-review-round1.md` R1-01（P0）、R1-04、R1-06、R1-15。日期：2026-12-17。

## 改动清单

1. **P0 字段口径对齐 D-01（`01-worldgen-terrain.md` 摘要 L13、冲突 1 L71–75、§6 注册表 L307–329、M2 行）**
   - 热层 TerrainBase 16 B/格改为 D-01 字段表：`biome u8, elev i16, water u8, moist u8, temp i8, veg u8, tree u8, owner u32, state u8, flags u8, flow_dir u8`（11 字段 15 B + 1 B 对齐填充 = 16 B）。
   - `state u8` 为火/冰唯一权威（位 0–1 火、位 2–3 冰、位 4–7 保留）；`flags` 移除火/冰位（原 bit2/bit4 释放）；`rsv` 删除/并入 → `state`；`resource` 移出热层（按块稀疏资源表/派生）。
   - `flow_dir` 低 5 位为河流等级，level=0 即无下游、方向位清零（禁止 `8<<5` 溢出写法）。
   - `EcoDynamic` 改为 2–3 B/格（recover、grazed、可选扩展 ext），按 64×64 块懒分配；不再承载 state。
   - `shadow`、`river_flow` 明确为派生、不入热层。
   - 治理行改为“新增字段先改注册表与 `size_of::<CellFields>() == 16` 断言，热层已满不得再扩”。
2. **P0 附录 A 同步（`01-worldgen-terrain.appendix.md` 附录 A 标题、A.1、A.2、A.3、A.5、A.7、A.8）**
   - A.2 字段表：`rsv` 行改 `state`，新增 1 B 对齐填充行，`flags`/`flow_dir` 说明同步 D-01；合计仍 16 B。
   - A.3 flags 位表：bit2/bit4 标为“释放（原 ICE/FIRE）”；删除“若主进程采纳/不采纳”两方案段，改为单一冻结口径并引用 A-01/D-01。
   - A.5 EcoDynamic：删除“可选 state”行，改 2–3 B/格（recover/grazed/ext）；A.7 内存表按 2–3 B 更新；A.8 写入示例去 resource。
3. **P1 确定性标签统一 L1/L2/L3（主文 L7、L13、L82–86、L163、§7 表 L331–338、场景表 L349、M3 行；Agent Note 同步）**
   - L1=同构建×同平台×同种子×同命令 → 逐字节一致（首版硬门禁；生成期用冻结阶段子种子 + 哈希噪声 + 固定 LUT + 量化）；L2=跨平台/跨构建一致（目标，非首版门禁）；L3=全定点（仅锁步/哈希对比失败时对热点启用，可选）。
   - 引用 D-02 与专题 12 D12-03。
4. **P1 简写锚点补全（主文与附录 D）**
   - 正文与伪代码中 30+ 处省略 `project_id` 或子目录的锚点补全为 `project_id:路径:行号`（如 `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109`、`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/PaintTileCommand.cs:19`、`26-worldengine:tests/simulation_test.py:22-50`）；草稿文档锚点统一 `草案:NN-*.md:行`，基线审查统一 `synthesis/blueprint/00-baseline-review.md:行`。
   - 顺带修正 R1-08：`02-gaia-maker:src/planet/mod.rs:135-151` 由“11 阶段”改为“12 阶段（含 update；11 个模块阶段函数）”。
5. **P1 EXTRA_INDEX 补登（`synthesis/themes/EXTRA_INDEX.md` 末尾追加 7 行）**
   - 补登遗漏的 notes 条目：专题 04、05、06、07、09、10、11（仅追加，未改他人行）。
6. **Agent Note 同步（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-01-worldgen-terrain.md`）**
   - 字段预算段、flow_dir 表述、Consequences 与重访信号中的 Tier 0/1 改为 D-01 字段表与 L1/L2/L3 口径。

## 验证

- 锚点回读校验：主文 209 条、附录 66 条 `project_id:path:line` 全部可解析且行号不越界（0 失配）。
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
- 残余 `Tier` 字样：0（主文/附录/Note）。
