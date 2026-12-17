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

## 2. 架构与数据流

### 2.1 crate 边界与开关

- **crate**：`wb_narrative` 是 13 个 active crate 之一（`C-03/CRATE-12`），L3，职责＝`TaskSpec` 注册表、`LLMGateway`、录制/回放、解析校验、`NarrativeScheduler`、模板 fallback；**默认 feature 关闭**；允许依赖 `wb_core`、`wb_api`、`wb_save`；**不依赖 `wb_sim` 内部、`bevy_*`；只经 `wb_api` 通道与模拟交互；不持世界锁**（〔R0:C-03/CRATE-12〕；[依据: CONTRACTS-R0.md:469]）。
- **依赖门禁**：`wb_sim` 不得依赖 `wb_narrative`（`C-03/CRATE-15`：`cargo tree -p wb_sim` 出现 `wb_narrative` 即 FAIL）；`wb_app` / `wb_headless` 以可选 feature `narrative` 注入（〔R0:C-03/CRATE-13/14〕；[依据: CONTRACTS-R0.md:495]；[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:80-104,337-341]）。
- **SystemId 与阶段**：`SystemId::NARRATIVE = 0x0084`，归属阶段 **8 Event（外部提案）**，事件驱动（`period=0`，不生成 `FreqSpec`），预算键 `BUD-EVT`，确定性说明「LLM 提案只经 `Command`/裁决；输出进段 21；不进 `world_hash`；无 LLM 时模板 fallback」（〔R0:C-02/SYS-0084〕；[依据: CONTRACTS-R0.md:250]；[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:362（FD-56）]）。
- **不新增 `Phase`**：沿用 8 阶段 + `Publish` I/O 子步（〔R0:C-02/STAGE-01..08、STAGE-IO〕）；叙事输入在阶段 1 `Command` 开始处收割并裁决，叙事产出在阶段 8 之后异步产生、下一 tick 的 `Command` 收割生效（[依据: synthesis/blueprint/research-multiplayer-mod-llm.md:1030-1037（§4.3 线程与生命周期规则）]）。
- **双闸开关**：① 编译期 feature `narrative`；② 运行期配置 `narrative.enabled` 默认 `false`；CLI 默认 `--no-llm`，调试/回放用 `--llm-replay strict|if-miss|off|template`（与 12 §10.4 的 CLI 一致；[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:556,611-616]）。

### 2.2 数据流（ASCII）

```text
┌──────────────────────── wb_sim 线程（唯一写者；独占 World）─────────────────────────┐
│ Phase 1 Command:  Drain NarrativeProposals → Adjudicator（纯函数/确定性）            │
│   ├─ 接受：NarrativeLog.append(NarrativeRecord{source=Llm|Template|Replay})          │
│   │        （仅展示性）或 NarrativeCmd → Command{issuer=Issuer::Narrative(id)}       │
│   └─ 拒绝：Reject{code,field,hint} → last_rejected（≤3）回灌；写审计                   │
│ Phase 2..7：确定性模拟（不读 LLM 文本；不等待任何 IO）                                   │
│ Phase 8 Event: 生成 Fact → FactLog.append（段 14；进 world_hash）                       │
│   → NarrativeTrigger（纯函数、种子化 hash01）→ 入队 NarrativeRequest → mpsc（有界）     │
│ 发布：Publish 子步（三缓冲差量）；NarrativeLog 追加（展示用，不进 world_hash）            │
└───────────────┬──────────────────────────────────────────────────────────────────────┘
                │ NarrativeRequest（只读快照切片：facts、brief、world 摘要、time、预算、generation）
                ▼
┌────────────────────── wb_narrative 后台线程（IO，不持 World）───────────────────────┐
│ NarrativeScheduler: 优先级队列 / 幂等键（recording_key）去重 / 配额 / 取消表(generation)   │
│   → ContextBuilder: 观察者投影 + static brief + dynamic brief(ChronicleBrief)            │
│                     + 最近 K 条 Fact + pending + time(tick/date/dt) + candidates + last_rejected │
│   → LLMGateway.call_task(TaskSpec):                                                       │
│        test_mode?   → registered test_fallback 或 TestModeUnsupported（失败封闭）          │
│        replay?      → 查录制（recording_key）命中返回 / miss 按 ReplayPolicy                │
│        budget.charge → 信号量 acquire → provider HTTP（timeout/abort）                      │
│        recorder.write（JSONL）→ parse_with_repair（重试 ≤max_retries）→ schema.validate    │
│   → 产出 NarrativeProposal{raw, body, warnings, prompt_hash, recording_key, model, source}  │
└───────────────┬────────────────────────────────────────────────────────────────────────────┘
                │ ProposalQueue（有界 mpsc；带 world_id + epoch；仅在下一 tick 阶段 1 收割）
                ▼
┌──────────────────────── wb_sim 线程 Phase 1（下一 tick）─────────────────────────────┐
│ 过滤 generation ≠ 当前 (world_id, epoch) → 丢弃；Adjudicator 全流程（见 §4）             │
│ 接受 → 段 21 NarrativeLog / 白名单 NarrativeCmd→Command；审计 JSONL；拒绝 → 回灌反馈        │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

**线程与生命周期规则**（来源：[依据: synthesis/blueprint/research-multiplayer-mod-llm.md:999-1037（§4.3）]；[依据: synthesis/themes/17-llm-agent-world-sim.md:88-94（共识 5）]）：

1. **模拟线程永不阻塞等待 LLM**：`NarrativeRequest` 经有界 `mpsc`（默认容量 64 `[设计估算]`）发出，`NarrativeProposal` 经有界 `mpsc` 收回；只在 `Phase::Command` 收割（非阻塞 `try_recv`）。
2. **`generation = (world_id, epoch)`**：读档、换世界、撤销、重置、联机 resync 时 `generation += 1` 并对任务表 `cancel_all()`（HTTP 层 abort）；旧结果到达直接丢弃（与 12 的 `epoch` 语义一致）。
3. **取消表**：所有异步任务登记到可取消任务表；世界卸载/读档/实体死亡/取消外交时统一 `cancel()`；同一任务的两次调用（`DiplomacyReply` + `DiplomacyJudge`）串行编排在调度器内完成，只有最终 `NarrativeProposal` 回主线程。
4. **无孤儿任务**：不 `detach`、不丢弃句柄；`Drop` 时取消在途请求（修 28 `MutualAction` `create_task` 不取消的缺陷，见 §10）。
5. **多人（见 23 章（R1 进行中））**：由排序者/主机统一调用 LLM 并广播 `NarrativeRecord` 与 `Command{issuer: Issuer::Narrative}`；客户端可本地关闭显示或本地化渲染，但不回写规则、不各自计费（[依据: synthesis/blueprint/research-multiplayer-mod-llm.md:1035]）。
6. **回放不调用 provider**：`ReplayPolicy::Strict` 下命中录制返回 `source=Replay`；miss 即 `ReplayMiss` 错误（CI 失败）。

### 2.3 Rust 结构体 / 枚举草案（本章 owner）

> 类型登记：`NarrativeRecord` / `NarrativeProposal` / `ExternalInput` / `TaskSpec` 已在 02 类型登记簿 #56 登记（[依据: 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:303]）；本章新增的 `LlmTaskKind` / `NarrativeLog` / `AdjudicationResult` / `NarrativeCmd` / `Budget` / `ReplayPolicy` / `SanitizeWarning` / `NarrativeNotice` / `ChronicleBrief` 需在 02 登记簿追加行（已列 O-24-03 与 INBOX）。`Fact`/`HistoryEvent`/`EventKind` 不在此定义（见 22 章 §x（R1 进行中））。所有跨线程/入档结构只用整数、定点、稳定 ID 与 `String`/`Box<str>`；**不得**含 `f32/f64`（温度等模型参数只以十进制规范字符串存放在录制参数侧，不入世界状态）。

```rust
// wb_api / wb_narrative 公共纯类型（草案；字段语义为契约，加字段须升 schema_version）
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LlmTaskKind {
    StoryExtend = 0,        // "story.extend.v1"
    ChronicleSummary = 1,   // "chronicle.summary.v1"
    DiplomacyReply = 2,     // "diplomacy.reply.v1"
    DiplomacyJudge = 3,     // "diplomacy.judge.v1"
    LoreRewrite = 4,        // "lore.rewrite.v1"
    NameSuggest = 5,        // "name.suggest.v1"
    PolicyPropose = 6,      // "policy.propose.v1"
    // 7..=15 保留；新增任务须先入 TaskSpec 注册表与 schema_version
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModelMode { Fast, Normal }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parser { StrictJson, Json5, Text }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frequency { OnFact(LlmTaskKind /*触发来源 kind 由配置映射*/), EveryTicks(u32), OnDemand }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NarrativeSource { Template, Llm, Replay }   // NarrativeRecord.source

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProposalSource { Llm, TestFallback, Replay, Template }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplayPolicy { Strict, RecordIfMiss, Record, Template }

// 段 21 记录：字段严格等于〔R0:C-03/SAVE-21〕（不加不减；扩展走 NarrativeLog 侧车）
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NarrativeRecord {
    pub id: NarrativeId,
    pub task: LlmTaskKind,
    pub tick: Tick,
    pub locale: LocaleId,              // 内容/本地化 ID（owner 20/11），0 = 默认 zh-CN
    pub text: String,
    pub cited_fact_ids: Vec<EventId>,  // ≤4；必须 ⊆ 输入 fact_ids
    pub prompt_hash: [u8; 32],         // blake3(rendered_prompt)
    pub model: String,                 // 生成模型 ID；模板/回放时可为 "template"/原模型
    pub source: NarrativeSource,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bullet { pub text: String, pub source_event_ids: Vec<EventId> } // ≤3 个事件

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ChronicleBrief {
    pub realm: RealmId,
    pub from_tick: Tick,
    pub to_tick: Tick,
    pub bullets: Vec<Bullet>,          // 3..=5
    pub updated_by: NarrativeSource,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BreakerReason { BudgetExhausted, KeyInvalid, ProviderUnavailable, ReplayMiss }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NarrativeNotice {
    BudgetExhausted { tick: Tick, calls_used: u32, tokens_used: u32 },
    KeyInvalid { tick: Tick },
    ProviderUnavailable { tick: Tick, retries: u8 },
    ReplayMiss { tick: Tick, task: LlmTaskKind },
    ParseFailedFinal { tick: Tick, task: LlmTaskKind },
    QueueFull { tick: Tick, task: LlmTaskKind },
    EffectsDisabled { tick: Tick },
}

// 段 21 内容（records 行严格按 R0；briefs/meta 为本段侧车子记录，见 O-24-03）
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NarrativeLog {
    pub schema_version: u32,
    pub records: Vec<NarrativeRecord>,     // append-only，按 NarrativeId 升序
    pub briefs: Vec<ChronicleBrief>,       // 每政权至多一条，增量合并
    pub meta: NarrativeMeta,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NarrativeMeta {
    pub schema_version: u32,
    pub test_mode: bool,                   // 单局字段，随存档保存与恢复
    pub effects_enabled: bool,             // 默认 false（展示性 only）
    pub budget: Budget,
    pub notices: Vec<NarrativeNotice>,     // 最近 N 条（默认 16），仅展示/审计，不入 world_hash
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Budget {
    pub max_calls: u32,                    // 默认 400 / 预算窗口
    pub max_tokens: u32,                   // 默认 300_000 / 预算窗口
    pub max_cost_micros: Option<u64>,      // 可选硬上限（微美元）
    pub calls_used: u32,
    pub tokens_used: u32,
    pub cost_micros_used: u64,
    pub window_anchor_tick: Tick,          // 预算窗口起算 tick（见 O-24-12）
    pub breaker: Option<BreakerReason>,    // Some = 熔断 OPEN
}

// 提案（LLM 输出经解析/归一后；不含任何世界写权限）
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NarrativeProposal {
    pub schema_version: u32,
    pub world_id: WorldId,
    pub epoch: u64,                        // 与 world_id 组成 generation
    pub tick: Tick,
    pub task: LlmTaskKind,
    pub model: String,
    pub prompt_hash: [u8; 32],
    pub recording_key: [u8; 32],
    pub raw: String,                       // 截断保存 ≤2 KiB（审计/诊断）
    pub body: serde_json::Value,           // canonical JSON；数值只允许整数/Q12 文本
    pub warnings: Vec<SanitizeWarning>,
    pub source: ProposalSource,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AdjudicationResult {
    pub accepted: Vec<NarrativeAction>,
    pub rejected: Vec<Reject>,
    pub warnings: Vec<SanitizeWarning>,
    pub feedback: Vec<RejectHint>,         // ≤3 条，回灌 last_rejected
    pub accepted_source: ProposalSource,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NarrativeAction {
    AppendRecord(NarrativeRecord),
    UpsertBrief(ChronicleBrief),
    EnqueueCmd(NarrativeCmd),              // 转为 Command{issuer: Issuer::Narrative(id)}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reject { pub code: RejectCode, pub field: &'static str }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RejectHint { pub task: LlmTaskKind, pub code: RejectCode, pub hint: &'static str }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RejectCode {
    SchemaInvalid, NotInCandidates, EntityMissing, TargetDead, OnCooldown,
    OutOfRange, CitedFactNotAllowed, EnumMismatch, EffectsDisabled,
    Cooldown, QuotaExceeded, StaleGeneration, UnsupportedTask,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SanitizeWarning {
    Clamped { field: &'static str, from: i64, to: i64 },
    Rounded { field: &'static str, from: &'static str, to: i64 },
    Inherited { field: &'static str },
    UnknownKey { key: String },
    AddedKey { key: String },
    RemovedKey { key: String },
    TypeCoerced { field: &'static str, to: &'static str },
    AliasNormalized { from: String, to: String },
}

// 白名单叙事命令（挂在 12 §5.3 的 CommandKind::Narrative(NarrativeCmd) 下；默认只允许展示性变体）
#[repr(u16)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NarrativeCmd {
    DiplomacyReplyDelivered { from: RealmId, to: RealmId, record: NarrativeId }, // 展示性：仅记“已送达”
    MarkFactNotable { fact: EventId, bump: u8 },                               // 展示/重要性：bump ≤ 8
    DiplomacyAgreement {                                                       // 效果性：effects_enabled=true 才可用
        a: RealmId, b: RealmId, agreement: AgreementKind, // AgreementKind owner 08
        relation_delta: i16, economy_delta_q12: i32, source_fact: EventId,
    },
    PolicyIntent {                                                             // 效果性：effects_enabled=true 才可用
        realm: RealmId, action: PolicyActionId, params: SmallVec<[u32; 4]>, source_fact: EventId,
    },
}

// 段 22 记录：字段严格等于〔R0:C-03/SAVE-22〕
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExternalInput {
    pub seq: u64,                          // 与 Command 共用 seq 命名空间
    pub tick: Tick,
    pub kind: ExternalInputKind,           // Llm | Manual | Patch
    pub prompt_hash: [u8; 32],
    pub body: Vec<u8>,                     // canonical JSON bytes: {task, recording_key, parsed, source}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExternalInputKind { Llm, Manual, Patch }

// 任务注册表条目（单一数据源；由 RON 加载为常量表，见 §3.1）
#[derive(Clone)]
pub struct TaskSpec {
    pub kind: LlmTaskKind,
    pub task_name: &'static str,
    pub mode: ModelMode,
    pub template_id: TemplateId,
    pub schema_id: SchemaId,
    pub schema_version: u32,
    pub parser: Parser,
    pub max_retries: u8,                   // 解析重试；默认 2
    pub timeout_ms: u32,                   // 默认 20_000
    pub max_tokens: u32,
    pub concurrency: u8,                   // 单任务并发上限，受全局信号量约束
    pub frequency: Frequency,
    pub context_budget_tokens: u16,
    pub daily_cap: u16,                    // 每预算窗口每任务上限；0 = 仅受全局预算约束
    pub priority: u8,                      // 越大越优先；见 §6.3
    pub template_fallback: fn(&NarrativeContext) -> TemplateOutput, // 必有
    pub test_fallback: Option<fn(&NarrativeContext) -> RawResponse>, // None = test_mode 失败封闭
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NarrativeContext {
    pub world_id: WorldId,
    pub tick: Tick,
    pub locale: LocaleId,
    // 只读快照切片（Canonical 序列化见 §5.2）；不含渲染帧/绝对路径/主机名/时间戳
    pub static_brief: String,
    pub dynamic_brief: Vec<Bullet>,
    pub recent_facts: Vec<FactRef>,        // ≤K（默认 8）
    pub pending: Vec<PendingRef>,          // ≤M（默认 4）
    pub candidates: Option<CandidateSet>,
    pub last_rejected: Vec<RejectHint>,    // ≤3
    pub observer: Option<ObserverKey>,     // 观察者投影键（见 §4.3）
}
```

**各任务 payload 字段与约束（摘要；完整 JSON Schema 见同目录 fusion-notes §2）**（[依据: synthesis/blueprint/research-multiplayer-mod-llm.md:1094-1104（§4.4 各任务 schema 约束）]）：

| 任务 | 必填字段 | 约束（解析层 + 裁决层） | 业务校验（Adjudicator） |
|---|---|---|---|
| `StoryExtend` | `text` | `text ≤ 280` 字符；`locale` 枚举；`cited_fact_ids` 数组 ≤4 | `cited_fact_ids ⊆ 输入 fact_ids`；专名须在输入事实/候选名表中（否则 warning，可配为拒绝）；纯展示 |
| `ChronicleSummary` | `bullets` | 3–5 条；每条 `{text ≤ 60 字符, source_event_ids ≤ 3}` | 每条 `source_event_ids ⊆ 输入事件`；不生成新事实；失败保留旧 brief |
| `DiplomacyReply` | `reply`（可流式） | `≤ 400` 字符；按外交对象语言/语气 | 仅展示；**不当裁判** |
| `DiplomacyJudge` | `agreement_reached: bool`、`agreement_type: enum`、`summary`、`relation_delta`、`economy_delta`、`domestic_events[]` | `relation_delta ∈ [-10, 20]`；`economy_delta ∈ [-0.02, 0.03]`（Q12 `[-82, 123]`）；`domestic_events ≤ 1`；枚举来自代码常量 | 世界校验（双方存在/未亡国/条约不冲突）；引擎层二次 clamp；仅白名单字段；枚举与 08 章共用同一 `const` |
| `LoreRewrite` | `items[]`（与输入 chunk 等长、ID 精确匹配） | `name ≤ 40`、`desc ≤ 260`；禁机制词表（"攻击力/防御/加成/%/数值/系统"等）；去重 | 长度/数量/ID 集合相等/禁用词/去重；失败逐块 fallback；结果写本局数据副本 |
| `NameSuggest` | `name`、`reason` | 长度/字符集/禁用词；语言音系（`name_bases.ron`） | 重名检测；候选集或音系规则；确定性风格哈希只作提示 |
| `PolicyPropose` | `action: enum`、`params{...}`、`thinking` | 动作 ∈ 给定动作集；参数值只能取 `params` 候选中的稳定 ID（每次候选 ≤20，分页） | 动作 ∈ 候选；`can_start` 二次校验；每实体/每政权冷却；失败写 `last_rejected`（≤3） |

**触发概率与种子化判定**（`P10`，[依据: synthesis/themes/17-llm-agent-world-sim.md:488-498（P10）]）：`StoryExtend` 只对 `Fact.is_major == true` 或 `kind` 在触发表内的 `Fact` 生成请求；`p_permille` 默认 `combat=400, relationship=600, social=80`（千分比；可配；`[设计估算]` 来源 28 的 0.4/0.6/0.08）；判定 `stream(world_seed, SystemId::NARRATIVE, fact.id.0, fact.tick, SALT_NARRATIVE_TRIGGER).next_u64() % 1000 < p_permille`；**回放时不再掷骰决定是否生成**（由 `ExternalInput` 与录制决定）。

```rust
// Phase 1：收割叙事提案（模拟线程，非阻塞；不 await）
pub fn harvest_narrative_proposals(sim: &mut Sim, inbox: &mut ProposalReceiver, tick: Tick) {
    let gen = Generation { world_id: sim.world_id, epoch: sim.epoch };
    while let Ok(p) = inbox.try_recv() {
        if Generation { world_id: p.world_id, epoch: p.epoch } != gen { audit.stale_generation(&p); continue; }
        let view = sim.snapshot_view_for(p.tick);                  // 只读快照（与 12 截止点一致）
        let res = Adjudicator::new(&sim.task_registry, &sim.narrative_cfg, &view)
            .adjudicate(&p, tick);                                  // 纯函数、可单测、无 IO
        for act in res.accepted {
            match act {
                NarrativeAction::AppendRecord(rec) => sim.narrative_log.append(rec), // 唯一写入点
                NarrativeAction::UpsertBrief(b) => sim.narrative_log.upsert_brief(b),
                NarrativeAction::EnqueueCmd(cmd) => sim.cmd_queue.push(Command {
                    seq: sim.next_seq(), commit_tick: tick,
                    issuer: Issuer::Narrative(p.recording_key_to_id()), // NarrativeId（稳定）
                    kind: CommandKind::Narrative(cmd),
                }),
            }
        }
        sim.narrative_log.meta.last_rejected = res.feedback;        // ≤3，注入下一轮上下文
        audit.record_llm_call(&p, &res);                            // LLM_CALL JSONL
    }
}

// Phase 8：由 Fact 决定“是否请求叙事”（种子化、纯函数）
pub fn on_fact_slice(sim: &Sim, facts: &[FactRef], out: &mut RequestSender) {
    if !sim.narrative_cfg.enabled { return; }                       // 默认关闭 → 模板层另由 22 驱动
    for f in facts {
        let p = sim.narrative_cfg.story_prob_permille[f.kind];
        let h = stream(sim.world_seed, SystemId::NARRATIVE, f.id.0, f.tick, SALT_NARRATIVE_TRIGGER)
                    .next_u64() % 1000;
        if f.is_major && h < p as u64 {
            out.try_send(NarrativeRequest::Story { fact_ids: vec![f.id], tick: f.tick,
                generation: Generation { world_id: sim.world_id, epoch: sim.epoch } });
        }
    }
}
```

## 3. 接口 schema（RON / JSON 样例）

> 全部样例的完整版（`task_registry.ron`、`narrative_cfg.ron`、`narrative_record.json`、`narrative_log.json`、`recording_line.jsonl`、`external_input.json`、`narrative_proposal.json`、`adjudication_result.json`）见同目录 `24-LLM叙述层可选架构.fusion-notes.md` §2。主文件给最小可施工片段。

### 3.1 `task_registry.ron`（任务注册表＝单一数据源；节选）

```ron
// wb_data/narrative/task_registry.ron（由 wb_narrative 加载为常量表；schema_version 随文件）
TaskRegistry(
    schema_version: 1,
    global: GlobalBudget(
        max_concurrent_requests: 4,        // 1..=16
        daily_call_budget: 400,            // 每预算窗口，默认 400 [设计估算]
        daily_token_budget: 300_000,       // 每预算窗口，默认 300000 [设计估算]
        max_candidates: 20,                // 选择型任务单次候选上限（硬上限）
        max_parse_retries: 2,
        default_timeout_ms: 20_000,
        ext_key_cap: 12,                   // 扩展字段每类键数上限
    ),
    tasks: [
        TaskSpec(
            kind: StoryExtend, task_name: "story.extend.v1", mode: Fast,
            template_id: "tpl_story_extend_zh", schema_id: "story.extend", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 20_000, max_tokens: 300,
            concurrency: 4, frequency: OnFact(Combat), context_budget_tokens: 1_200,
            daily_cap: 200, priority: 40,
            test_fallback: Some("fallback_story_extend"),
        ),
        TaskSpec(
            kind: ChronicleSummary, task_name: "chronicle.summary.v1", mode: Fast,
            template_id: "tpl_chronicle_summary_zh", schema_id: "chronicle.summary", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 30_000, max_tokens: 600,
            concurrency: 1, frequency: EveryTicks(400), context_budget_tokens: 1_800,
            daily_cap: 10, priority: 30,
            test_fallback: Some("fallback_chronicle_summary"),
        ),
        TaskSpec(
            kind: DiplomacyJudge, task_name: "diplomacy.judge.v1", mode: Fast,
            template_id: "tpl_diplomacy_judge_zh", schema_id: "diplomacy.judge", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 15_000, max_tokens: 200,
            concurrency: 2, frequency: OnDemand, context_budget_tokens: 1_000,
            daily_cap: 0, priority: 60,       // 0 = 仅受全局预算
            test_fallback: None,              // test_mode 下失败封闭（见 §5.5）
        ),
        // ... DiplomacyReply / LoreRewrite / NameSuggest / PolicyPropose 同构（完整见 fusion-notes §2.1）
    ],
)
```

### 3.2 叙事记录与叙事日志（JSON；段 21）

```json
{
  "schema_version": 1,
  "records": [
    {
      "id": 1007,
      "task": "story.extend.v1",
      "tick": 12840,
      "locale": "zh-CN",
      "text": "第七年秋，北境渡口燃起烽火；三日之内，黑旗压境，守军退守石桥。",
      "cited_fact_ids": [88231, 88245],
      "prompt_hash": "blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90",
      "model": "fast-provider-model-v1",
      "source": "Llm"
    }
  ],
  "briefs": [
    { "realm": 12, "from_tick": 12400, "to_tick": 12800,
      "bullets": [
        { "text": "北境与河谷连年争渡，烽火三起。", "source_event_ids": [88231, 88245] },
        { "text": "石桥失守后，商路改走东岭。", "source_event_ids": [88260] }
      ],
      "updated_by": "Llm" }
  ],
  "meta": {
    "schema_version": 1, "test_mode": false, "effects_enabled": false,
    "budget": { "max_calls": 400, "max_tokens": 300000, "max_cost_micros": null,
                "calls_used": 37, "tokens_used": 21400, "cost_micros_used": 0,
                "window_anchor_tick": 12800, "breaker": null },
    "notices": []
  }
}
```

> `records[]` 的每行字段严格等于〔R0:C-03/SAVE-21〕；`briefs`/`meta` 是段 21 侧车（见 O-24-03）。`meta.notices` 与 `budget` 是运营性状态，**不入 `world_hash`**（INV-24-15）。

### 3.3 录制行与外部输入（JSONL / JSON；段 22）

```json
{"key":"blake3:3a7f0c92d4e6b8a1c3e5f7091b2d4f6a8c0e2f4a6b8c0d2e4f6a8b0c2d4e6f80","schema_version":1,"task":"story.extend.v1","task_name":"story.extend.v1","world_id":"0x8f3a","tick":12840,"model":"fast-provider-model-v1","params":{"temperature":"0.7","max_tokens":300,"seed":null},"prompt_hash":"blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90","raw":"{\"text\":\"……\",\"cited_fact_ids\":[88231,88245]}","parsed":{"text":"……","cited_fact_ids":[88231,88245]},"provider":"openai_compatible","latency_ms":812,"created_at":"2026-12-17T10:00:00Z"}
```

```json
{
  "seq": 10457,
  "tick": 12841,
  "kind": "Llm",
  "prompt_hash": "blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90",
  "body": "{\"task\":\"story.extend.v1\",\"recording_key\":\"blake3:3a7f0c92…\",\"parsed\":{\"text\":\"……\",\"cited_fact_ids\":[88231,88245]},\"source\":\"Llm\"}"
}
```

> 上例 `ExternalInput` 是**已裁决并接受**的提案（`Adjudicator` 接受后写入输入日志；被拒提案只进审计 `LLM_CALL`，不进 `ExternalInput`，因为被拒不改变世界也不需要回放）。

### 3.4 字段表（关键字段：名称 / 类型 / 默认 / 范围 / 来源戳）

| 字段 | 类型 | 默认 | 范围/约束 | 来源戳 |
|---|---|---|---|---|
| `TaskSpec.timeout_ms` | `u32` | 20 000（长任务 15 000–60 000） | 1 000–240 000 | `[设计估算]`（R-MM §4.6.1；28 的 `urlopen(timeout=120)` 为 120 s 旧值） |
| `TaskSpec.max_tokens` | `u32` | 200–800 按任务 | 32–4 096 | `[设计估算]`（R-MM §4.6.1） |
| `TaskSpec.max_retries` | `u8` | 2 | 0–3 | `[设计估算]`（28 用 3；本作默认 2） |
| `TaskSpec.concurrency` | `u8` | 1–4 按任务 | 1–16，且 ≤ 全局信号量 | `[设计估算]`（R-MM §4.6.1） |
| `GlobalBudget.max_concurrent_requests` | `u8` | 4 | 1–16 | `[设计估算]`（28 默认 10/1–50 为 9 NPC 尺度；见 R-MM §4.6.1） |
| `GlobalBudget.daily_call_budget` | `u32` | 400 / 世界 | 0–100 000（0＝禁用硬预算，不推荐） | `[设计估算]`（R-MM §4.6.1） |
| `GlobalBudget.daily_token_budget` | `u32` | 300 000 / 世界 | 0–100 000 000 | `[设计估算]`（R-MM §4.6.1） |
| `GlobalBudget.max_candidates` | `u16` | 20 | 1–20（硬上限；不得提高） | `[代码事实]` 28 `MAX_PARAM_OPTIONS=20`（`param_options.py:11`，转引 专题 17 §2）；本作沿用并改为稳定 ID |
| `GlobalBudget.max_parse_retries` | `u8` | 2 | 0–3 | `[设计估算]`（28 用 3，`client.py:444`，转引 专题 17 §1） |
| `GlobalBudget.ext_key_cap` | `u8` | 12 / 类 | 0–32 | `[推断]`（28 DEEP_DIVE §9.2 建议；仅对扩展字段生效） |
| `story_prob_permille.combat` | `u16` | 400 | 0–1000 | `[设计估算]`（28 故事触发概率 0.4，`story_event_service.py:16-60`，转引 专题 17 §1） |
| `story_prob_permille.relationship` | `u16` | 600 | 0–1000 | `[设计估算]`（28 0.6，同上） |
| `story_prob_permille.social` | `u16` | 80 | 0–1000 | `[设计估算]`（28 0.08，同上） |
| `relation_delta`（`DiplomacyJudge`） | `i16` | — | `[-10, 20]`（解析层 + 引擎层双 clamp） | `[代码事实]` 29 `ai_service.py:847-890`（转引 R-MM §4.4） |
| `economy_delta`（`DiplomacyJudge`） | Q12 `i32` | — | `[-82, 123]`＝`[-0.02, 0.03] × 4096` | `【推算】` 由 29 范围换算；`[代码事实]` 29 原值 |
| `domestic_events`（`DiplomacyJudge`） | `u8` | 0 | ≤1 | `[代码事实]` 29 `ai_service.py:847-890` |
| `text`（`StoryExtend`） | 字符数 | — | ≤280 字符 | `[设计估算]`（R-MM §4.4） |
| `bullets.len`（`ChronicleSummary`） | `u8` | — | 3–5；每条 ≤60 字符；`source_event_ids ≤3` | `[设计估算]`（R-MM §4.4） |
| `name` / `desc`（`LoreRewrite`） | 字符数 | — | ≤40 / ≤260；禁机制词 | `[设计估算]`（R-MM §4.4；28 禁用词表） |
| `raw` 日志截断 | 字节 | 2 048 | ≤2 KiB | `[设计估算]`（R-MM §4.7 安全条） |

## 4. 裁决与钳制 / 候选集 / 双 System

### 4.1 `Adjudicator`（纯函数、无 IO、无全局状态）

输入：`&NarrativeProposal`、`&dyn WorldView`（只读快照，按 `proposal.tick` 的截止点，与 12 的截止点表一致）、`&TaskRegistry`、`&NarrativeConfig`、`tick`；输出 `AdjudicationResult`。执行顺序固定：

1. **schema 校验**：`schema::validate(task, schema_version, body)`，闭集 `additionalProperties=false`；必填/长度/枚举/数组上限。
2. **归一化 + 解析层 clamp**：`normalize_aliases`（仅对允许的扩展层，别名表静态常量）→ `coerce_types` → `clamp_ranges`（逐字段）→ `fill_missing`（核心层缺字段 = 拒绝；扩展层继承 `prev` 并记 `Inherited`）→ `unknown_keys`（核心层拒绝；扩展层记 `UnknownKey` 并受 `ext_key_cap` 限制）。**禁止全量替换状态**：本设计不接受任何"整份世界状态"payload；扩展字段一律 `prev ∪ new` 并集合并 + 别名归一 + 变化率上限（`|new−old| ≤ max(5%·old, 10)` `[推断]`，可按题材配置），并生成 raw↔sanitized 差分 `warnings`（修 30 的"只查类型"与"全量替换失忆"）。
3. **世界校验**（只读 `WorldView`）：
   - 实体存在性：涉及的所有 `PermId`/`RealmId`/`SettlementId`/`EventId` 必须存在且未亡/未死；
   - 候选 `⊆`：动作/目标/参数 ID ∈ 请求时冻结的候选集 `C`（`NotInCandidates` 拒绝，不作猜测）；
   - 冷却与配额：每实体/每政权冷却（如 `PolicyPropose` 每政权 3 年）；`daily_cap` 与任务配额；
   - 资源/条件：`can_start` 等规则 predicate 由 owner 系统（08/21）提供（`PolicyIntent` 二次校验；`DiplomacyAgreement` 校验双方存在、未亡国、条约不冲突）。
4. **引擎层二次 clamp + 白名单效果**：数值一律整数/Q12；对允许字段再钳一次（双层钳制：解析层只信字段、引擎层不信任解析层）；效果仅限 `NarrativeAction::{AppendRecord, UpsertBrief, EnqueueCmd}`；`NarrativeCmd` 的展示性变体直接接受，效果性变体要求 `effects_enabled=true` 否则 `RejectCode::EffectsDisabled`。
5. **拒绝与回灌**：`rejected[]` 收集 `{code, field, hint}`；按优先级取 ≤3 条写入 `feedback`，由下一轮 `build_context` 注入 `last_rejected`（修 28 "非法计划只写日志、不回灌 → 连续发呆"）；每次裁决写审计 `LLM_CALL` 的 `rejected_plans` 与 `warnings`。

**代码级约束**：`Adjudicator` 不访问 `&mut World`、不读系统时间、不取随机；同类输入必须同输出（纯函数测试 `adjudicator_vector_set`）。唯一的"写"是返回的 `NarrativeAction` 列表，由模拟线程在 `Phase::Command` 应用（[依据: synthesis/themes/17-llm-agent-world-sim.md:248-287（P1）]）。

### 4.2 双层钳制表（节选）

| 字段/任务 | 解析层 clamp | 引擎层（Adjudicator/owner 系统） | 依据 |
|---|---|---|---|
| `DiplomacyJudge.relation_delta` | `[-10, 20]` 整数 | 叠加前按 08 章关系 `[-100, 100]` 再钳 + 对称写入 | 29 `ai_service.py:847-890`（转引 R-MM §4.4）；`[代码事实]` |
| `DiplomacyJudge.economy_delta` | Q12 `[-82, 123]` | 按 08 章经济不变量再钳 + 只作用于白名单字段 | 29 原值 `[-0.02, 0.03]` 换算 `【推算】` |
| `DiplomacyJudge.domestic_events` | 长度 ≤1 | 事件类型 ∈ 08 枚举常量；severity 1–3；`stability_impact` 再钳 | 29 `ai_service.py:847-890` |
| `StoryExtend.cited_fact_ids` | 长度 ≤4、去重 | `⊆ 输入 fact_ids`，否则拒绝整条或降级为 warning（可配） | R-MM §4.4；28 `is_story` |
| `PolicyPropose.action` | 枚举 ∈ 候选 | `can_start` 二次校验 + 冷却 + 资源 | 28 `actions.py:39-58`、`action_mixin.py:74-124`（转引 专题 17 §2） |
| `PolicyPropose.params.*` | 值 ∈ 动态候选（稳定 ID） | 提交时再次 `⊆` 校验 + 冷却 | 28 `param_options.py:11,15-40,220-247`（转引 专题 17 共识 2） |
| `LoreRewrite.items[]` | 等长、ID 精确匹配、`name ≤40`、`desc ≤260`、禁机制词 | 集合相等 + 去重 + 长度 + 禁用词；失败逐块 fallback | 28 `world_lore_rewrite/runner.py:31-148`、`validation.py:73-115`（转引 R-MM §4.2.1） |
| 全部文本字段 | 控制字符/换行归一、长度上限 | 仅入 `NarrativeLog`，永不进入规则记忆与规则判定 | 28 `is_story` 不进长期记忆（`event.py:14-40`，转引 专题 17 §4） |

### 4.3 候选集（闭集、稳定 ID、≤20、分页）

- **生成**：`CandidateSet { kind: CandidateKind, page: u8, total: u16, items: SmallVec<[Candidate; 20]> }`；`Candidate { id: u32 /*稳定 ID：RealmId/PersonId/PlaceId/ActionId/ParamId 的域内稳定值*/, display: StrId /*显示名，仅供渲染*/, hint_key: StrId /*可选说明*/ }`。
- **上限**：`MAX_CANDIDATES = 20` 是硬上限；**不得硬截断**——候选按相关度/稳定键排序后**分页**（`page` + `total` 随上下文给出），下一页由确定性规则决定是否请求（默认只在玩家/实体需要时请求下一页），避免 28 的"截断前 20 条 → 头部偏置"（[依据: synthesis/themes/17-llm-agent-world-sim.md:67-72（共识 2）]）。
- **预过滤**：生成前调用各 owner 系统的 `can_possibly_start()` 式纯函数过滤（不满足者不进候选）；动作注册表与参数来源静态登记（13 个来源类别可借鉴，本作按 08/06 领域裁剪）。
- **提交校验**：`⊆` + `can_start` 二次校验；`NotInCandidates` 进 `last_rejected`。
- **观察者投影**：上下文按「事实可见性」裁剪（参与/传播/同地可配）；`include_only_observed_facts` 默认 `true`；投影键 `ObserverKey::{Person(PersonId), Realm(RealmId), Public}`（与 06 `BeliefStore`、22 `ObserverView` 对齐，见 §8）。

### 4.4 双 System 消息隔离（防提示注入）

消息结构固定三条（[依据: synthesis/themes/17-llm-agent-world-sim.md:109-115（共识 8）]；[依据: reports/30-worldbox-llm/DEEP_DIVE_lineage_28_29_30.md:35-42（§3）]）：

| 消息 | 角色 | 内容 | 可含不可信文本？ |
|---|---|---|---|
| 消息 1 | `system` | 风格/人格/语气指引（可由内容包、Mod 模板、玩家自定义世界提示词提供） | **可以**（玩家/Mod 文本只进这里） |
| 消息 2 | `system` | 格式契约 + 输出 schema 要点 + 枚举 + 范围（由引擎从代码常量/`TaskSpec` 渲染，永不被用户文本覆盖） | **绝不** |
| 消息 3 | `user` | `tick`/游戏日期/`dt` + 事实摘要 + 候选集 + `last_rejected` +（外交时的双方消息/世界状态摘要） | 玩家外交消息作为数据放入（标注为「玩家发言」），不含格式细则 |

`render_style(user_text)` 必须与格式契约分属不同消息；回归测试 `prompt_injection_isolation` 断言 `render_style(user_text)` 不含任何格式契约子串（仿 30 `test/server.test.js:370-378` 的做法）；若 provider 支持 JSON 模式仅作辅助，**不替代** schema 校验与 `Adjudicator`。

### 4.5 外交表演 + 独立裁判（双调用，串行编排）

- `Stage 1 DiplomacyReply`（Normal、可流式、≤400 字符）：输入＝风格 + 格式契约 + brief + 关系/条约/战争状态 + 最近 ≤6 轮（每轮 ≤120 字符）+ 玩家消息。
- `Stage 2 DiplomacyJudge`（Fast、15 s、≤200 tokens）：输入＝玩家消息 + 回复文本 + **世界状态摘要**（当前关系值、条约、是否交战、稳定度、GDP 代理量——修复 29 裁判不看世界状态的缺陷）；输出 `{agreement_reached, agreement_type, summary, relation_delta, economy_delta, domestic_events}`；枚举从 08 章的 `AgreementKind` 常量渲染。
- `Stage 3 engine`：`Adjudicator` 世界校验（双方存在/未亡国/条约不冲突/枚举 ∈ 常量）→ 引擎层 clamp → 仅 `effects_enabled=true` 时产出 `NarrativeCmd::DiplomacyAgreement`（由 08 章 `DIPLOMACY`/`TREATY` 系统在阶段 7 应用，写入 `Fact` 并带 `caused_by`）；`effects_enabled=false` 时只记 `DiplomacyReplyDelivered`（展示）。
- 玩家在生成中途取消 → 同一调度任务整体取消、不落库（[依据: synthesis/themes/17-llm-agent-world-sim.md:162-168（K17-3）]）。

### 4.6 诊断：raw↔sanitized 差分与四态

`SanitizeWarning` 由 raw 与 sanitized 的结构差分生成（越界钳制/取整/继承/别名/未知键/新增键/删除键/类型塌缩各一条），**不是**只查类型（修 30 `summarizeWarnings` 只查类型的缺陷）；`source ∈ {Llm, TestFallback, Replay, Template}` 进返回值；任务状态四态 `LlmStatus::{Idle, Queued, Done, Failed}` + `LastRejectReason` 对 UI 可见（仿 33 `LlmAiStatus` 四态与 `LastRejectReason/LastError`，[依据: reports/33-zhulu-rebuild/ESSENCE.md:105-118（精华 8）]）。

