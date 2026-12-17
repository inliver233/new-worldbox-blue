# 24 LLM 叙述层可选架构

> 文档版本: v0.1（R1 初融） | 最近修订: 2026-12-17 R1（R1-CH24） | 主责: R1-CH24 | 上游: 01 §5 X8、02 §2–§4、12 §5/§6/§10、13 §5（FD-56）、16 §C6、CONTRACTS-R0 v0.2、22（R1 进行中）、23（R1 进行中）、专题 17、R-MM | 下游: 14、22、26、27

## 0. 一句话结论与范围

1. **一句话结论**：LLM 在本作只是「被严格约束的提案者、演员与写手」——可选 crate `wb_narrative`（feature `narrative` 默认关闭、`--no-llm` 为默认），仅做叙述扩写、编年史摘要、外交表演/独立裁判、命名与低频策略提案；**永不直接写世界、永不裁决、永不持世界锁、永不进 `world_hash`**。
2. **三层分离**：`Fact`（规则产生，进段 14 / 进 `world_hash`）／`Narrative`（模板或 LLM 文本，进段 21 `narrative_log`、不进 `world_hash` 但进 `file_hash`）／`Proposal·ExternalInput`（提案与录制，进段 22 `external_inputs`，供回放）。
3. **唯一通路**：`NarrativeProposal → Adjudicator（纯函数规则裁决）→ NarrativeLog / NarrativeCmd（白名单 Command，`Issuer::Narrative`）→ 事件日志`；模板 fallback 永远存在；失败必须告警 + 重试 + 记录，**绝不静默归零**。
4. **离线可复现**：录制键 `blake3(task ‖ schema ‖ template ‖ canonical(context) ‖ model ‖ params)`；回放等式 = `seed + rule_hash + data_hash + Command 日志 + ExternalInput 日志`；`test_mode` 零网络且未知任务失败封闭。
5. **定位**：SHOULD／可选扩展，**不进 01 MUST 门禁**（与 23 章同级，16 章 C6 的 P2 后置项）（[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:180（X8）]；[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:44（C6）]；[依据: synthesis/blueprint/00-baseline-review.md:288,331（GAP-16）]）。
6. **范围**：`wb_narrative` 边界与开关、三层不变量、数据流与线程生命周期、接口 schema、裁决/钳制/候选集/双 System、录制回放/`test_mode`/`schemaVersion`、成本/并发/超时/熔断、安全与内容治理、与 12/22/02/16/23 衔接、测试与死路径。
7. **非范围（不做）**：不写世界/不写数值/不裁决生死与守恒量/不决定坐标与拓扑/不当随机源/不在每 tick 或每实体调用/不重写已落档历史叙事/不替代 22 章故事筛选/不提供外部 AI 控制面（32 式另议）/不建 `wb_script`（I-01 裁决 B）。
8. **修订**：2026-12-17 R1 初融新建（R1-CH24）；存档段号按 `CONTRACTS-R0` v0.2——段 21 `narrative_log`、段 22 `external_inputs`（任务卡旧称「段 20–22 / 21/22」按 v0.2 现行表写作：20 为 `mod_data` 属 23 章，21/22 属本章）；`SystemId::NARRATIVE = 0x0084` 以〔R0:C-02/SYS-0084〕为准。

## 1. 不变量：事实 / 叙事 / 提案三层

### 1.1 三层数据分离（贯穿全章）

| 层 | 内容 | 谁写 | 入档 | 入 `world_hash` | 入 `file_hash` | 说明 |
|---|---|---|---|---|---|---|
| **Fact（事实）** | 规则产生的事件（出生/死亡/战争/条约/饥荒/建筑完成/灾害…）与规则结算结果 | 仅 `wb_sim`（阶段 8 归档/事件提交；字段与 `EventKind` 以 22 章（R1 进行中）与 12 章为准） | 段 14 `facts`（〔R0:C-03/SAVE-14〕） | **是** | 是 | 权威、可测试、可回放；带 `source`；`Fact.source = Narrative` 仅用于展示性标注，不进规则记忆索引 |
| **Narrative（叙事）** | 模板/LLM 生成的文本：事件扩写、编年史摘要 bullet、碑文、外交辞令、命名理由、史官评语 | `wb_narrative` 经 `Adjudicator` 接受分支追加（唯一写入点） | 段 21 `narrative_log`（〔R0:C-03/SAVE-21〕） | **否** | 是（整档校验，防读档后评语翻变） | 展示层；不参与规则；带 `cited_fact_ids` 可追溯；UI 标注「AI 生成文本」 |
| **Proposal / ExternalInput（提案/外部输入）** | LLM 原始返回、解析后提案、裁决结果、拒绝原因、录制键与录制索引 | `wb_narrative` 录制；`Adjudicator` 结果写审计 | 段 22 `external_inputs`（〔R0:C-03/SAVE-22〕）；录制本体可外置，段内留 key 索引 | **否** | 是 | 离线可复现的关键；`seq` 与 `Command` 共用同一命名空间（见 12 §10.4） |

来源：[依据: synthesis/blueprint/research-multiplayer-mod-llm.md:933-954（§4.1）]；[依据: CONTRACTS-R0.md:586-598（〔R0:C-03/SAVE-14/21/22〕）]；[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:341-344,462-476（段 21/22、`world_hash` 排除项）]。

> 说明：本章不重定义 `Fact`、`HistoryEvent`、`EventKind`（owner＝22 章，R1 进行中；本稿按「见 22 章 §x（R1 进行中）」占位）。`NarrativeId`、`EventId`、`RealmId`、`PersonId` 等域 ID 以〔R0:C-03/ID-02〕与 02 章类型登记簿为准；`NarrativeRecord`/`NarrativeProposal`/`ExternalInput`/`TaskSpec` 在 02 章类型登记簿表 #56 已登记 owner＝24（[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:303]）。

### 1.2 不变量清单（`INV-24-*`，每条配测试）

| 编号 | 不变量 | 验证方式（测试名） |
|---|---|---|
| `INV-24-01` | 三层分离：`Fact` 入 `world_hash`；`Narrative` 入段 21 不进 `world_hash` 但入 `file_hash`；`ExternalInput` 入段 22 不进 `world_hash` | `narrative_not_in_world_hash`（12 章 M-12-05 同款）、`save_roundtrip_with_narrative` |
| `INV-24-02` | LLM 无写权：`wb_narrative` 不持有 `&mut World` 或其他可变世界引用；只能产出 `NarrativeProposal`；效果只经 `Adjudicator` 与 `Command{issuer: Issuer::Narrative(_), kind: CommandKind::Narrative(_)}` 落地 | 类型系统（`wb_narrative` 依赖表无 `wb_sim`）+ CI 检索 `wb_narrative → wb_sim`/`World` 可变引用为 0：`llm_no_state_write_api` |
| `INV-24-03` | IO 无锁：`prepare`（模拟线程持锁快照）→ LLM（后台线程，无锁）→ `commit`（模拟线程 `Phase::Command` 持锁裁决/落档）；模拟线程从不 `await`/阻塞于网络 | 代码审查 + `sim_step_unaffected_by_llm`（注入 500 ms 延迟，模拟步 P95 不变）；`concurrency_no_cross_world` |
| `INV-24-04` | 默认关闭、双闸：编译 feature `narrative` 关闭；`narrative.enabled=false` 默认；`--no-llm` 为默认入口行为 | `no_llm_default_run`（`--no-llm` 整局零网络、模板可读） |
| `INV-24-05` | 模板 fallback 完备：每个已注册任务必须有 `template_fallback`；运行期任何失败（超时/解析/校验/预算/401）落到模板或显式占位；`test_mode` 下 `test_fallback=None` 的任务与未知任务**失败封闭** | `template_fallback_exists`（注册表遍历）、`test_mode_unknown_task_fails` |
| `INV-24-06` | 候选集封闭：选择型任务的目标/动作/参数 ID 只能取自已冻结候选集 `C`，提交时做 `⊆` 校验；单次候选 ≤ `MAX_CANDIDATES=20`；候选用稳定 ID（`u32`/域 ID），显示名分离 | `candidate_cap_20`、`candidate_out_of_set_rejected` |
| `INV-24-07` | 双 System 隔离：消息 1＝风格/人格（可含玩家/Mod 文本）；消息 2＝格式契约+枚举+范围（引擎生成、永不被用户文本覆盖）；消息 3＝事实与候选集 | `prompt_injection_isolation`（断言 `render_style(user_text)` 不含格式契约子串） |
| `INV-24-08` | 单一数据源：prompt 中的枚举/范围/Schema 校验/模板参数由同一份代码常量与 `TaskSpec` 注册表渲染 | `enum_single_source`（逐字段比对 prompt 渲染文本与校验器常量） |
| `INV-24-09` | 读档不重算：`NarrativeLog`/`ChronicleBrief`/`test_mode`/`NarrativeMeta` 从段 21 恢复；读档后绝不重新调用 LLM，历史文本逐字节不变 | `load_no_llm_recompute`（读档前后 `NarrativeLog` 哈希相等、provider 调用计数不增） |
| `INV-24-10` | 触发种子化：是否生成/是否提交某叙事任务由纯函数 `hash01(world_seed, SystemId::NARRATIVE, fact.id, fact.tick, SALT_NARRATIVE_TRIGGER) < p_permille[kind]` 决定；世界 RNG 永不取自 LLM；`temperature/seed` 只记入录制与参数 | `narrative_trigger_seeded`（同世界同事实重复调用同结果）、`world_rng_never_from_llm`（源码检索） |
| `INV-24-11` | `generation` 门控：每请求携带 `(world_id, epoch)`；读档/换世界/撤销/重置时 `generation += 1` 并 `cancel_all()`；过期结果直接丢弃 | `generation_discard_stale`、`cancel_all_on_load` |
| `INV-24-12` | `NarrativeCmd` 白名单最小化：默认 `effects_enabled=false` 时只接受展示性变体；效果性变体须配置开启且由 08/21 规则系统二次校验与 clamp；文本不入 `world_hash`，已裁决效果作为 `Command` 进哈希（与 12 D-12-06 一致） | `narrative_cmd_whitelist`、`effects_disabled_rejects_effect_variants` |
| `INV-24-13` | 可观测：每次调用写 `LLM_CALL` 审计（`task/model/mode/prompt_hash/tokens/latency/retry/parse_failed/warnings/fallback_used/fallback_reason`）；`source ∈ {Llm, TestFallback, Replay, Template}`；warnings 为 raw↔sanitized 差分 | `audit_jsonl_fields`、`warnings_diff_vector` |
| `INV-24-14` | 版本化：提案/记录/存档/录制/模板/JSON Schema 全带 `schema_version`；`migrate(vN→vN+1)` 为纯函数 + golden 夹具 | `schema_migrate_golden` |
| `INV-24-15` | 预算/熔断/限额不改世界：通知走 `NarrativeNotice`（段 21 侧车 + UI），**不写 `Fact`、不进 `world_hash`**（见 D-24-08） | `budget_notice_not_in_world_hash`、`budget_breaker` |

### 1.3 合法岗位与禁止岗位

**合法岗位（五类 + 一类后置；全部低频、可等待、失败可降级）**（[依据: synthesis/themes/17-llm-agent-world-sim.md:540-553（任务类型 → 推荐形态）]；[依据: synthesis/blueprint/research-multiplayer-mod-llm.md:945-951（§4.1）]）：

| # | 岗位 | `LlmTaskKind` | 触发/频率 | 输出去向 | 备注 |
|---:|---|---|---|---|---|
| 1 | 叙述扩写（事件故事/墓志铭/碑文） | `StoryExtend` | `Fact` 触发 + 种子化概率 | `NarrativeLog` | `cited_fact_ids ⊆ 输入 fact_ids`（≤4）；正文 ≤280 字；纯展示 |
| 2 | 编年史摘要 | `ChronicleSummary` | 每游戏年（400 tick）或 50 条重大 `Fact` 增量合并 | `ChronicleBrief`（段 21 侧车） | 3–5 条 bullet、每条 ≤60 字、`source_event_ids ≤3`；失败保留旧 brief |
| 3 | 外交表演 + 独立裁判 | `DiplomacyReply` + `DiplomacyJudge` | 玩家发起外交时（回复完成 1 次裁判） | `NarrativeLog` +（开启效果时）`NarrativeCmd::DiplomacyAgreement` | 双调用串行于同一调度任务；裁判**必须**看世界状态摘要；枚举单源（修 29 缺陷） |
| 4 | 命名 / 传说 / 开局设定重写 | `NameSuggest`、`LoreRewrite` | 命名按需；开局一次性分块（≤10 项/job） | `NarrativeLog` / 本局数据副本 | 命名候选集/音系规则；重写逐块强校验 + 逐块 fallback + 写本局副本 |
| 5 | 低频策略提案（可选、默认关） | `PolicyPropose` | 每政权每 3 年（可配） | 经 `Adjudicator` + `can_start` 后转 `NarrativeCmd::PolicyIntent`（`effects_enabled=true` 才可用） | 合法动作清单 + 动态参数候选（每次 ≤20，分页）；每政权冷却与配额 |
| 6 | 扮演模式（单角色） | （后置 P3） | 玩家接管时 | — | 不在首发；见专题 17 K17-2/Nice 与 28 `single_choice` 参考；若做走同一网关 |

**禁止岗位（"LLM 不做什么"）**：战斗胜负/伤害/经济守恒/人口/资源/合法性/冷却/距离/坐标系/拓扑/实体存在性/生老病死/随机数/存档结构——这些由确定性规则承担（28 的战斗公式 `clamp(sigmoid(0.15·diff), 0.01, 0.99)` 等确定性规则是范本；29 的 POI 坐标改随机抖动而非模型给定；30 全外包给 LLM 得到的"能跑但不守恒"的世界是直接反例）（[依据: synthesis/themes/17-llm-agent-world-sim.md:59-66（共识 1）]；[依据: reports/28-cultivation-world-sim/DEEP_DIVE_llm_worldsim_patterns.md:313-318（§7.1）]）。

**默认策略**：`narrative.enabled=false`；启用后仍以「模板事件层（零 LLM）+ 按事件类型概率触发 + 每世界预算 + 熔断」运行（六层阀门见 §6.1）。

