# I-07 裁决 — 世界种子 DSL / SeedShare / WorldSeedDoc（"世界配方与分享"）

- **裁决日期**：2026-12-17
- **裁决人**：主进程（Master Orchestrator）
- **输入**：`exploration.md`（探索）、`debate.md`（正反辩论 21,362 汉字 / 555 行，推荐 B 分阶段）
- **关联**：`I-01`（裁决 B：数据 DSL，不建 wb_script）、`I-03`（内容 API / `data_hash`）、`I-04`（M-10 缩放独裁不涉）、`SHARED_CONTEXT` §9–§15、`CONTRACTS-R0` v0.3.1 / v0.3.2 errata、`从零开始…/03`（WorldHeader / `content_hash`）、`24`（分享/种子）、`27`（T-WG-33 往返一致、T-13 等）

## 一、裁决结论（逐项）

| 方向 | 内容 | 裁决 | 阶段 | 说明 |
|---|---|---|---|---|
| **B（采纳，分阶段）** | 种子/世界配方文档化与分享体系 | **采纳（A 起步、B 主体分阶段）** | P0 / P1 / P2 | 与 U36/U37（完整游戏、可分享可复现）一致 |
| B-P0 | **SeedShare v2 完整参数卡**：把世界生成全部实际生效参数纳入可读可复制的种子分享串/卡；补齐 `sea_level_dm`、`wind_belt_mode`、`data_hash` 与完整哈希；补齐实现已有参数 `enable_prewarm` / `enable_sites` / `tuning(GenTuning 50+ 字段)` 并以命名档 `tuning_profile` 固定；**零契约改动** | **采纳（P0）** | 立即（下一实现批次） | 修复草案 `wb1` 短串漏字段/截断哈希与 T-WG-33 往返一致矛盾；`gen_content_hash` 暂仅作“可选展示 + 同版本比对”，**不做硬拒绝**（因 `content_hash` 仍为草案 `Hasher256`，blake3 尚未接入；实现 `GEN_VERSION=2`） |
| B-P1 | **WorldSeedDoc**：结构化世界配方文档（JSON/RON）+ **闭集校验** + 规则包 `RulePack`（开关进 `data_hash`、效果进 `world_hash`、运行中不可切换）+ **Genesis 叙事/创世说明** + 本地种子库（收藏/标签/浏览/导入导出） | **采纳（P1，需 R0 v0.4 小幅增量）** | I6 后续 / V1 前 | R0 v0.4 增量：`gen_meta` 可选字段 `rule_pack_id`/`genesis_spec_hash`/`seed_schema`、槽 16 `GEN_HISTORY`、`TYPE-36`、段 1 `passport` meta、`gen_content_hash` 术语、`wb_headless seed` 职责注记 |
| B-P2 | **D-lite**（LLM 仅输出闭集 `SeedIntent`，归属 `wb_narrative`，默认关）、每日种子、生成回执、种子搜索/排行 | **部分采纳（P2，可选，默认关）** | V2 | 只允许闭集输出、无自由文本直入生成器；随 LLM 可选能力一起评估 |
| **C（脚本 DSL 写世界生成）** | 用脚本/表达式 DSL 编写世界生成规则 | **延后（defer）** | 不排期 | 与 I-01 裁决 B（不建 `wb_script`、`SCRIPT` 保留）一致；若 B-P1 实测闭集不足再议 |
| **LLM 自由生成种子/世界** | 由 LLM 自由输出世界参数直接生成 | **驳回** | — | 不可复现、不可校验、越权风险；只允许经闭集 `SeedIntent` 的 D-lite |

**一句话裁决**：采纳 **B 分阶段**——**P0 立刻做 SeedShare v2 完整参数卡（零契约改动）；P1 做 WorldSeedDoc + 闭集校验 + RulePack + Genesis + 本地库（R0 v0.4 小幅增量）；P2 可选 D-lite/每日种子/回执/搜索**；C 延后，脚本 DSL 与 LLM 自由生成驳回。

## 二、理由（要点）

1. **可分享、可复现、可校验**是完整游戏（U36/U37）的基础体验：好种子要能记录、复制、再生成出同一世界；P0 参数卡成本最低、收益立竿见影，且不碰 R0。
2. **闭集校验优先**：继承 I-01「数据 DSL、不建脚本引擎」的精神——世界配方必须是有限、枚举化的闭集，任何字段缺省/越界都明确报错，避免“魔法字符串/隐式默认值”长期腐化。
3. **哈希口径要诚实**：实现 `GEN_VERSION=2`、`content_hash` 仍为草案 `Hasher256`（blake3 尚未接入）的现状下，`gen_content_hash` 只能做“同版本比对/展示”，不能作为硬拒绝依据；R2 需要给 03 章 `WorldHeader.content_hash` 改名或加注 `gen_content_hash`，以免与最终内容哈希混淆（术语冲突 Q-07-01 转 R2 登记）。
4. **RulePack 的可复现语义**：开关进 `data_hash`、效果进 `world_hash`、运行中不可切换——保证同一存档回放/分享不因规则包差异而分叉。
5. **D-lite 的边界**：LLM 只做「把自然语言意图翻译为闭集 `SeedIntent`」，默认关闭，归属 `wb_narrative`，输出仍走闭集校验与确定性生成；这是对 I-05（LLM 可选 P2）与 I-01 驳回 LLM 自由脚本的延续。
6. **反对意见的吸收**：辩论中「C 脚本 DSL 表达力更强」「LLM 直出配方更惊艳」被记录但驳回/延后；核心论据是可复现性、安全边界与维护成本，且 P1 的闭集 + 叙事 Genesis 已能覆盖绝大多数“世界故事感”需求。

## 三、落地清单（回填/派生任务）

1. **P0（实现，game 仓）**：`i6-seedshare-v2`（或并入 `wb_data`/`wb_headless seed` 任务）：
   - SeedShare v2 完整参数卡（含 `sea_level_dm`/`wind_belt_mode`/`data_hash`/`tuning_profile`/`enable_prewarm`/`enable_sites` 等，完整哈希不截断）；`GenParams` ↔ 分享卡 ↔ `WorldHeader` ↔ `gen_meta` 逐字段往返测试（≥往返一致、缺字段拒绝、越界拒绝、未知字段拒绝、旧格式兼容提示）；
   - `wb_headless seed` 输出/解析参数卡 JSON；基准（解析耗时）纳入 perf-regress 观测。
2. **R0 v0.4 草案（docs 仓，随 P1 或提前准备）**：`gen_meta` 可选字段 `rule_pack_id`/`genesis_spec_hash`/`seed_schema`；槽 16 `GEN_HISTORY`（与 `StageSeeds[16]` 对齐）；`TYPE-36`（WorldSeedDoc 类型）；段 1 `passport` meta；03 章 `WorldHeader.content_hash` → 标注 `gen_content_hash` 或改名；`wb_headless seed` 职责注记。
3. **P1（实现，排在 P0 后）**：WorldSeedDoc 类型 + 闭集校验器 + `RulePack`（哈希口径）+ Genesis 说明生成（确定性、数据驱动）+ 本地种子库（收藏/标签/导入导出；存储格式版本化）。
4. **P2（可选，默认关）**：D-lite（归属 `wb_narrative`）、每日种子（UTC 日期派生 + 可验证）、生成回执、种子搜索。
5. **测试/验收**：跨版本种子兼容策略（`seed_schema` 版本 + 迁移/拒绝）、同种子同版本逐字节一致、RulePack 差异导致 `data_hash`/`world_hash` 变化的可见性、非法输入 fuzz/边界。
6. **IDEAS LAB 回填**：`I-07/verdict.md` 本文件；`apply-ideas-verdicts` 批次（后续统一）同步 03/24/27 相关条款与 `CONTRACTS-R0` v0.4 需求清单。

## 四、与已有裁决/约束的关系

- 不与 I-01 冲突：不新建 `wb_script`、不启用 `SCRIPT` SystemId。
- 与 I-05 一致：D-lite 属 LLM 可选 P2、默认关。
- 与 M-13/M-14 一致：哈希单源（未来 blake3 接入后再评估 `gen_content_hash` 强化为硬校验，需新裁决）。
- 与 D38/U38 一致：WorldSeedDoc 与 RulePack 需版本化 schema、清晰模块边界（wb_data/wb_narrative 承载，渲染/UI 不感知细节）。

## 五、开放问题（转后续）

- Q-07-01：`WorldHeader.content_hash` 与 `gen_content_hash` 命名收敛（R2/03 章）。
- Q-07-02：blake3 接入后 `gen_content_hash` 是否升级为硬拒绝（保留门控：需 R0 变更 + 兼容迁移方案）。
- Q-07-03：C 脚本 DSL 的重访条件（仅当 P1 实测闭集无法表达 ≥N 类主流世界配方且需求明确）。
- Q-07-04：D-lite 的 `SeedIntent` 闭集词表与 I-05 导演系统的边界。
