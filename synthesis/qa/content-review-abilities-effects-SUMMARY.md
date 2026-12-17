# 内容审校摘要：content-review-abilities-effects

**审校对象**：`CONTENT_ABILITIES_EFFECTS.md`（v1.0，1048 行）、`-SUMMARY.md`、`data/abilities_effects.sample.ron`（48 条）。**详版**：`synthesis/qa/content-review-abilities-effects.md`。

**结论**：**需修后通过，评分 6.0/10**；**P0 3 / P1 8 / P2 13**。

**覆盖**：蓝图样例 `data/*.sample.ron` 的 **50/50 状态 id + 2/2 能力事件 100% 命中**（脚本复核，属实）；表内计数全部复核通过（88=50+38、8 类分布、72=6×12、A46/P4/R11/U11、24、12；id 正则全过；仅 `trample` 跨表撞名）。**但游戏内容包 `content-batch2`/`i6-content` 实测引用 33 个 id，仅 30 覆盖，缺 `enraged`/`frenzied`/`soothed`**（rules/70:83-84,143、40:60、50:156,168、80:36、creatures/batch2/27:16）；`registry.status_effects`（39）与 88 表有 6 漂移（`trampled`/`surprised`/`marked`/`soothed`/`enraged`/`frenzied`），88 中 55 个未登记。

**RON 校验**：括号/引号配平复跑通过（`check_ron_balance`：6 files / 0 failed）；**真实解析（Rust 探针：`ron 0.12.3` + `wb_data` 真实 `Effect/Condition/DmgType/Dice/Q12`）48 条仅 23 过、25 败**（状态 11/24、能力 6/16、法术 2/4、疾病 4/4）。根因：`Damage("fire", 2)`/`Damage("fire", Dice(...))`/`Heal("hp", N)`/2 参 `If`/`Event(...)` 条件/`Log("status")`/`Spread("plague"/"fertility"/"purify")`/单参 `HasTag`/`Nearest(Tag(...),r)`/`EventArg(...)==...` 与 `wb_data::dsl::atoms` 不兼容（P0-1）。

**主要 P0/P1**：P0-1 原子方言不兼容（样例 25/48 不可解析）；P0-2 游戏内容包 3 个引用 id 缺失 + registry 漂移；P0-3 新 tags/intents/states/events/items/species/jobs/buildings 未登记 `registry.ron`，§9.3 路径未含 registry。P1：字段/Q12 约定冲突（`name_zh/loc_key` vs `loc`、`Modifier.value` 5120 若用 `Q12` 会 ×4096）；6 处校验规则与表数据自相矛盾（AB-V03 半径≤6 vs 8 条超限、AB-V09 Spawn≤4 vs phoenix 5、DI-V06 vs `chilled` 症状、SE-V04 词表等）；语义 bug（`cleanse` 只清自身、`phoenix_rebirth` 缺 `SetFlag("reborn_once")`、`trample` 撞名）；caster/物种/物品引用不存在（`fire_mage` 等 4 职业、`necromancer`/`witch`、`mosquito`/`fly`/`flea`、`log`/`ingot_iron`/`potion_heal`/`herb_antidote`、`fire_burst`）；动画 `cast@2`/`projectile@0` 与 ART 表 `(1,"cast"),(2,"projectile")` 冲突；DoT/HoT 数值与 HP 量级失配（burning 2/tick×40、bleeding 1/tick×120×5、blessed Heal 1/tick×400 vs person 80 HP、`Heal("hp",9999)` 超 2000 上限）；AE-T01/T20 命令不存在、T11/T13 前提不符。

**正面**：结构/边界表/校验编号/开放问题质量高；13 个 sfx cue 在 `AUDIO_PLAN.md` 与游戏 `wb_render/src/audio/table.rs` 全部存在；`red_fever` 与 21 §4.3 逐字段一致；12 条 BlessingDef、96 规则引用、R-xx 抽检全部属实。

**Top 5 最需修**：① 原子方言对齐 `wb_data::dsl::atoms` 并重跑解析；② 补 `enraged`/`frenzied`/`soothed` + 统一 `trample/trampled`、`surprise/surprised`、`marked` + 同步 registry；③ 给出 registry 增补清单并入 §9.3；④ 修 AB-V03/AB-V09/DI-V06/SE-V04 与 `cleanse`/`phoenix_rebirth`/`trample`；⑤ 定死 `Modifier.value` i32/Q12 与 `loc` 约定、重标 DoT/HoT 数值。

---

**修复复核（2026-12-18，`content-abilities-effects-fix`）**：P0 3/3、P1 8/8、P2 13/13 已处置；`CONTENT_ABILITIES_EFFECTS.md` v1.1（92 状态 = 50 引用含 2 迁移别名 + 42 新增；72 能力；24 法术/仪式；12 疾病）；`abilities_effects.sample.ron` 重写为 61 条（30/16/4/4/7）；新增只读验证工具 `synthesis/qa/abilities_effects_verify/`（wb_data 真实 DSL 原子 + 拟议 R0 v0.4 镜像 schema）：**61/61 解析通过、validate_effect/validate_condition 0 error、2 warning（content 侧待补 `locust`/`bat` 的 `vector` 标签）**；content-batch2 引用 33 个状态 33/33 覆盖、registry 39 项 0 漂移（53 项待登记，§8.7 + `content-abilities-effects-registry-addendum.md`）；配平 0 failed。详见本报告 §11 与 `synthesis/qa/content-abilities-effects-fix-log.md`。
