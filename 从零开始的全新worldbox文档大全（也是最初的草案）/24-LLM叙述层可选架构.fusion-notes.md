# 24 LLM 叙述层可选架构 · fusion-notes（R1 初融附注）

> 配套主文件：`24-LLM叙述层可选架构.md`（v0.1，R1-CH24，2026-12-17；2026-12-18 R0 v0.3 残留回改）。本附注承载：§1 锚点台账；§2 RON/JSON 样例全集（RON×2、JSON×4、JSONL×1）；§3 录制键公式与样例；§4 28/29/30/33 死路径全表；§5 成本/并发/超时/熔断表；§6 测试清单与向量集；§7 改动清单与移交。**全部为设计草案与转引证据，不含实测结论**；`[设计估算]`/`[未运行]`/`[待验证]` 一律保留。
>
> **R0 v0.3 对齐（2026-12-18）**：`FreqSpec` 增 `sym`/`enabled`（`EVO`/`INTEGRATE` 默认 `enabled=false`；`NARRATIVE` 仍为事件驱动例外、无周期条目，〔R0:C-02/FREQ〕）；`StateHash`（每 50 tick 轻量）≠ `world_hash`（全图事实哈希、低频 `HashCadence`，M-08-2）；`NarrativeCmd` 效果性变体首发默认关（`effects_enabled=false`，M-08-5）；`NarrativeCmd` 归 24 定义、主机统一调用并广播 `NarrativeRecord`、H18 只读脱敏（M-08-4）；段 21/22 侧车与 `ExternalInput` 双落点/体积口径仍待 R2（R0 §4 Q10 / O-24-03）；`CONTRACTS-R0` 锚点改为按表行编号引用。

## 1. 锚点台账（可定位抽检）

| # | 锚点（路径:行 / 节） | 支撑结论 | 主文件落点 |
|---:|---|---|---|
| 1 | `CONTRACTS-R0.md` §2.2 表行（`〔R0:C-02/SYS-0084〕`） | `SystemId::NARRATIVE 0x0084`，阶段 8 Event（外部提案），事件驱动（无周期 `FreqSpec` 条目；v0.3 `FreqSpec` 含 `sym`/`enabled`，`EVO`/`INTEGRATE` 显式 `enabled=false`），输出进段 21，不进 `world_hash`，无 LLM 时模板 fallback | §2.1、§8 |
| 2 | `CONTRACTS-R0.md` §3.1 表行（`〔R0:C-03/CRATE-12〕`） | `wb_narrative` 依赖 `wb_core/wb_api/wb_save`；不依赖 `wb_sim` 内部/`bevy_*`；默认 feature 关闭 | §2.1、§8 |
| 3 | `CONTRACTS-R0.md` §3.1 关键边说明③（`〔R0:C-03/CRATE-15〕`） | `cargo tree -p wb_sim` 出现 `wb_narrative` 即 FAIL | §2.1、§13.1 |
| 4 | `CONTRACTS-R0.md` §3.2 表行（`〔R0:C-03/TYPE-15〕`） | `Command{seq,commit_tick,issuer,kind}`、`Issuer::Narrative(NarrativeId)` | §1.2、§2.3、§8 |
| 5 | `CONTRACTS-R0.md` §3.3 表行（`〔R0:C-03/ID-02〕`） | `NarrativeId` 域 ID、ID 高水位（段 6） | §2.3、§5.7 |
| 6 | `CONTRACTS-R0.md` §3.4 表行（`〔R0:C-03/SAVE-21/22〕`） | 段 21 `narrative_log` 字段 `{id,task,tick,locale,text,cited_fact_ids,prompt_hash,model,source}`；段 22 `external_inputs {seq,tick,kind,prompt_hash,body}`；均不进 `world_hash`、进 `file_hash`（侧车与双落点待 R2，R0 §4 Q10） | §1.1、§3.2、§3.3、§5.7 |
| 7 | `CONTRACTS-R0.md` §4.6 表行（`〔R0:C-04/GATE-15〕`）+ §11 M-08-2 | D11 确定性回放：同 seed+rule_hash+data_hash+命令日志+外部输入 → `world_hash` 与 `NarrativeLog` 哈希一致；`StateHash`（每 50 tick 轻量）≠ `world_hash`（全图事实哈希、低频 `HashCadence`） | §5.4、§13.1 |
| 8 | `synthesis/CONFLICT_ADJUDICATION.md:55`（专题 06 C-04） | LLM 同理条款：仅宏观领袖/外交/编年史提案 + 候选集约束 + 规则裁决 + 模板 fallback + 落档 | §0、§1.3、§4、§6 |
| 9 | `synthesis/blueprint/00-baseline-review.md:288,331`（GAP-16） | LLM 定位与边界；可选 P2；28 提案+裁决+候选 ≤20 + 提交再校验；33 异步队列/熔断/必落档；禁止直接改状态 | §0、§10、§13.2 |
| 10 | `synthesis/blueprint/research-multiplayer-mod-llm.md:933-954`（§4.1） | 定位与边界、三层数据分离、四类合法岗位、禁止岗位、默认策略 | §1.1、§1.3、§0 |
| 11 | `research-multiplayer-mod-llm.md:955-997`（§4.2） | 28/29/30/33 可抄模式与死路径/反面清单 | §4、§10、本附注 §4 |
| 12 | `research-multiplayer-mod-llm.md:999-1037`（§4.3） | 架构与数据流、线程与生命周期规则、不新增 Phase | §2.2 |
| 13 | `research-multiplayer-mod-llm.md:1039-1134`（§4.4） | `TaskSpec`、`NarrativeRequest`、`ProposalEnvelope`、`Adjudication`、各任务 schema 约束、`NarrativeRecord` | §2.3、§3、§4 |
| 14 | `research-multiplayer-mod-llm.md:1136-1174`（§4.5） | 录制键、规范化、存储位置、`ReplayPolicy`、`ExternalInput`、D9/D10/D11、`schemaVersion` | §5.2–§5.6 |
| 15 | `research-multiplayer-mod-llm.md:1175-1235`（§4.6） | 任务预算表、总预算与熔断、失败降级矩阵、可观测性、配置项 | §6、本附注 §5 |
| 16 | `research-multiplayer-mod-llm.md:1237-1286`（§4.7/§4.8） | 安全与内容治理 7 条；风险；不做什么；LLM-T01…T16 | §7、§9、§10 |
| 17 | `research-multiplayer-mod-llm.md:1334-1451`（§5.2/§5.4/§5.5/§5.6） | 对 02 的 crate/线程/确定性/CI 建议；MM-01…MM-18；O-01…O-10；跨主题风险 | §8、§13.2、§10.3 |
| 18 | `synthesis/themes/17-llm-agent-world-sim.md:7-143` | 一句话结论、执行摘要、12 条共识（写权归规则、闭集候选、纵深契约、记忆三层、相位与 IO 隔离、统一网关、表演/裁判、双 System、诊断、六层阀门、录制回放、可选默认关） | §1–§7 |
| 19 | `synthesis/themes/17-llm-agent-world-sim.md:147-219` | K17-1…K17-7、对 28/29/30/33 死路径的裁决评述 | §10、§12 |
| 20 | `synthesis/themes/17-llm-agent-world-sim.md:223-500` | 参数与范围总表；P1–P10 伪代码（三段式、任务注册表/网关、纵深解析、双 clamp/候选、观察者投影、录制键/重放等式、预算账本/熔断、外交双调用、考虑式人生事件、种子化触发） | §2.3、§3.4、§4、§5、§6、本附注 §3/§5 |
| 21 | `synthesis/themes/17-llm-agent-world-sim.md:540-615` | 任务类型→推荐形态；避坑 22 条；Must M1–M10 / Should S1–S8 / Nice N1–N6 | §1.3、§10、§12 |
| 22 | `reports/28-cultivation-world-sim/DEEP_DIVE_llm_worldsim_patterns.md:49-60,92-137,178-217` | 28 单次 JSON 提案 + 规则裁决；三层契约；29 相位管线/单步快照/finalize；网关/test_mode | §1.3、§2.2、§4.1、§5.5 |
| 23 | `reports/28-cultivation-world-sim/DEEP_DIVE_llm_worldsim_patterns.md:246-257,262-308,354-380` | 成本/重试/超时/规模；死路径；录制回放/`test_mode`/`schemaVersion` 建议 | §5、§6、§10 |
| 24 | `reports/28-cultivation-world-sim/DEEP_DIVE_llm_worldsim_patterns.md:627-700` | 受控开放 schema（并集合并/别名/键上限/变化率）；摘要质量；可观测性；存档清单；并发模型 | §4.1、§5.7、§6.6、本附注 §2 |
| 25 | `reports/29-phos/ESSENCE.md:8-48` | 精华 1（增量 + 双 clamp）、精华 2（`PendingConsequence`）、精华 3（`nation_brief+dynamic_brief`）、精华 4（外交表演/裁判双调用及枚举漂移） | §4.2、§4.5、§8 |
| 26 | `reports/30-worldbox-llm/DEEP_DIVE_lineage_28_29_30.md:6-59` | 三项目对照；30 谱系坐标；五种共性模式；四个轻量创新；组合施工路线 | §4.4、§5、§10 |
| 27 | `reports/33-zhulu-rebuild/ESSENCE.md:105-118` | 精华 8：AI 史官（主线程 Enqueue → 后台 HTTP+解析 → `Pump()` 落库 → 进快照；每局 100；串行；401/403 熔断；候选集；模板兜底） | §5.1、§5.5、§6.3 |
| 28 | `synthesis/blueprint/CONTENT_WORLD_LORE.md:709-771` | `ChronicleEntry` 字段、分级写入、十年裁剪、因果链、`chronicles.ron` 模板（`text_key + args`）与模板纪律 | §8 |
| 29 | `synthesis/blueprint/CONTENT_WORLD_LORE.md:773-803` | 故事筛选 12 条自建模式、`salience`、`StoryThread` 派生不入 `world_hash`；与 28 `StoryEventService` 的区别 | §8 |
| 30 | `synthesis/blueprint/CONTENT_WORLD_LORE.md:645-663` | 历法口径：年 400 / 季 100 权威；月 40 账期；`DAY_TICKS=240` 仅昼夜相位 | §2.3、§6.5（时间戳/预算窗口） |
| 31 | `synthesis/ideas/I-01-scriptable-creature-api/verdict.md:3-18` | I-01 方案 B adopted，不建 `wb_script`；C-lite/D deferred；LLM 仅叙述层 | §0、§10.4 |
| 32 | `从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:80-104,303,337-341,378-388,672` | `wb_narrative` crate 依赖/禁止；类型登记簿 #56；线程模型；多来源收割；ADR 9 | §2.1、§2.2、§8 |
| 33 | `从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:254-274,336-344,462-476,547-556,611-616,668-672` | `Issuer`/`CommandKind::Narrative(NarrativeCmd)`；段 21/22；`world_hash` 排除项；回放等式；`--llm-replay`；D-12-06/D-12-08/D-12-10 | §1.1、§5.4、§5.7、§8 |
| 34 | `从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:362` | `FD-56`：`0x0084 NARRATIVE`，周期 0（外部提案），阶段 8，owner 24 | §2.1、§8 |
| 35 | `从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:30,44` | `M8` 的 `narrative_log` 不进 `world_hash`；`C6` 联机/LLM 可选后置，P2/SHOULD 不进 MUST | §0、§8 |
| 36 | `从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:110,180,315` | S5 无 Key 可跑模板 fallback；X8 SHOULD/可选；R-25 可选回归 | §0、§8 |
| 37 | `synthesis/themes/17-llm-agent-world-sim.md:59-66`（共识 1） | 写权归规则：28 规则独享写权；30 反例；`battle.py` 公式范本 | §1.3、§10 |
| 38 | `synthesis/themes/17-llm-agent-world-sim.md:67-72`（共识 2） | 闭集候选、`MAX_PARAM_OPTIONS=20`、显示名当 value 的缺陷、截断前 20 头部偏置 | §1.2、§4.3 |
| 39 | `synthesis/themes/17-llm-agent-world-sim.md:88-94`（共识 5） | 相位管线、LLM 不持世界锁、`generation`、不新增 Phase | §2.2 |
| 40 | `synthesis/themes/17-llm-agent-world-sim.md:102-115`（共识 7/8） | 外交表演/裁判分离（裁判看世界、枚举单源）；双 System 隔离与回归测试 | §4.4、§4.5 |
| 41 | `synthesis/themes/17-llm-agent-world-sim.md:123-143`（共识 10/11/12） | 六层阀门；录制回放与录入 `ExternalInput`；可选默认关闭与模板兜底 | §6.1、§5、§1.3 |
| 42 | `从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:685-745,995-1040`（§6.3/§8.4/§8.5） | `StoryCard` 字段、`cited_fact_ids ⊆`、`StoryCard.text_source = Narrative(id)`、`NarrativeRecord.source` 四值、`narrative_ref` 回指；22 将 D11 写作 D9 | §8、§12 D-24-14、§14 O-24-01 |
| 43 | `从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:144-180,352-370,741-762,885`（§2.5/§2.8/§5.1/§5.3） | `NarrativeCmd{narrative_id, task, action}` 占位、`SharedNarrative` 广播、H18 钩子、排序者独占写入、与 LLM 同源候选清单 | §8、§2.1、§14 O-24-02 |

## 2. Schema 样例全集（RON×2、JSON×4、JSONL×1）

### 2.1 RON 样例 A：`wb_data/narrative/task_registry.ron`（完整 7 任务）

```ron
// wb_data/narrative/task_registry.ron — 任务注册表（单一数据源；加载为常量表）
// schema_version 随文件；新增任务/字段必须升 schema_version 并跑 schema_migrate_golden。
TaskRegistry(
    schema_version: 1,
    global: GlobalBudget(
        max_concurrent_requests: 4,        // 1..=16 [设计估算]
        daily_call_budget: 400,            // 每预算窗口 [设计估算]
        daily_token_budget: 300_000,       // 每预算窗口 [设计估算]
        max_cost_micros: None,             // 可选成本硬上限
        max_candidates: 20,                // 硬上限，不可调高
        max_parse_retries: 2,
        default_timeout_ms: 20_000,
        ext_key_cap: 12,
        effects_enabled: false,            // 默认只接受展示性 NarrativeCmd
    ),
    story_prob: StoryProb(
        combat_permille: 400, relationship_permille: 600, social_permille: 80, // [设计估算] 28 的 0.4/0.6/0.08
    ),
    tasks: [
        TaskSpec(
            kind: StoryExtend, task_name: "story.extend.v1", mode: Fast,
            template_id: "tpl_story_extend_zh", schema_id: "story.extend", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 20_000, max_tokens: 300,
            concurrency: 4, frequency: OnFact(Combat), context_budget_tokens: 1_200,
            daily_cap: 200, priority: 40,
            template_fallback: "fallback_story_extend", test_fallback: Some("fallback_story_extend"),
        ),
        TaskSpec(
            kind: ChronicleSummary, task_name: "chronicle.summary.v1", mode: Fast,
            template_id: "tpl_chronicle_summary_zh", schema_id: "chronicle.summary", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 30_000, max_tokens: 600,
            concurrency: 1, frequency: EveryTicks(400), context_budget_tokens: 1_800,
            daily_cap: 10, priority: 30,
            template_fallback: "fallback_chronicle_summary", test_fallback: Some("fallback_chronicle_summary"),
        ),
        TaskSpec(
            kind: DiplomacyReply, task_name: "diplomacy.reply.v1", mode: Normal,
            template_id: "tpl_diplomacy_reply_zh", schema_id: "diplomacy.reply", schema_version: 1,
            parser: Text, max_retries: 1, timeout_ms: 45_000, max_tokens: 400,
            concurrency: 2, frequency: OnDemand, context_budget_tokens: 1_200,
            daily_cap: 0, priority: 70,
            template_fallback: "fallback_diplomacy_reply", test_fallback: None,
        ),
        TaskSpec(
            kind: DiplomacyJudge, task_name: "diplomacy.judge.v1", mode: Fast,
            template_id: "tpl_diplomacy_judge_zh", schema_id: "diplomacy.judge", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 15_000, max_tokens: 200,
            concurrency: 2, frequency: OnDemand, context_budget_tokens: 1_000,
            daily_cap: 0, priority: 60,
            template_fallback: "fallback_diplomacy_judge", test_fallback: None,
        ),
        TaskSpec(
            kind: LoreRewrite, task_name: "lore.rewrite.v1", mode: Normal,
            template_id: "tpl_lore_rewrite_zh", schema_id: "lore.rewrite", schema_version: 1,
            parser: StrictJson, max_retries: 1, timeout_ms: 60_000, max_tokens: 800,
            concurrency: 8, frequency: OnDemand, context_budget_tokens: 1_600,
            daily_cap: 1, priority: 20,
            template_fallback: "fallback_lore_rewrite", test_fallback: None,
        ),
        TaskSpec(
            kind: NameSuggest, task_name: "name.suggest.v1", mode: Fast,
            template_id: "tpl_name_suggest_zh", schema_id: "name.suggest", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 10_000, max_tokens: 80,
            concurrency: 4, frequency: OnDemand, context_budget_tokens: 600,
            daily_cap: 50, priority: 25,
            template_fallback: "fallback_name_suggest", test_fallback: Some("fallback_name_suggest"),
        ),
        TaskSpec(
            kind: PolicyPropose, task_name: "policy.propose.v1", mode: Normal,
            template_id: "tpl_policy_propose_zh", schema_id: "policy.propose", schema_version: 1,
            parser: StrictJson, max_retries: 2, timeout_ms: 30_000, max_tokens: 500,
            concurrency: 2, frequency: EveryTicks(1200), context_budget_tokens: 1_500,
            daily_cap: 2, priority: 15,
            template_fallback: "fallback_policy_propose", test_fallback: None,
        ),
    ],
)
```

### 2.2 RON 样例 B：`wb_data/narrative/narrative_cfg.ron`（运行期配置默认值）

```ron
// narrative_cfg.ron — 与主文件 §6.6 配置表一一对应；用户覆盖写 user/narrative_cfg.ron（合并而非替换）
NarrativeCfg(
    schema_version: 1,
    enabled: false,                       // 双闸之一（另一闸是编译 feature "narrative"）
    provider: None,                       // None | OpenAiCompatible | Anthropic | Local
    base_url: None,
    model_fast: None, model_normal: None,
    max_concurrent_requests: 4,           // 1..=16
    daily_call_budget: 400, daily_token_budget: 300_000, max_cost_micros: None,
    max_candidates: 20, ext_key_cap: 12, max_parse_retries: 2, default_timeout_ms: 20_000,
    story_prob: StoryProb(combat_permille: 400, relationship_permille: 600, social_permille: 80),
    background_templates: true,
    record_mode: Off,                     // Off | Record | ReplayStrict | ReplayIfMiss | Template
    recording_dir: "recordings/",
    test_mode: false,                     // 单局字段；真正生效值随存档段 21 meta 恢复
    effects_enabled: false,
    locale: "zh-CN",
    include_only_observed_facts: true,
    redact_names: false,
    ui_label_llm_text: true,
    max_raw_log_bytes: 2048,
    notices_keep: 16,
)
```

### 2.3 JSON 样例 A：`NarrativeLog`（段 21，含 `records`/`briefs`/`meta`）

```json
{
  "schema_version": 1,
  "records": [
    { "id": 1007, "task": "story.extend.v1", "tick": 12840, "locale": "zh-CN",
      "text": "第七年秋，北境渡口燃起烽火；三日之内，黑旗压境，守军退守石桥。",
      "cited_fact_ids": [88231, 88245],
      "prompt_hash": "blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90",
      "model": "fast-provider-model-v1", "source": "Llm" },
    { "id": 1008, "task": "chronicle.summary.v1", "tick": 12800, "locale": "zh-CN",
      "text": "北境与河谷连年争渡，烽火三起；石桥失守后，商路改走东岭。",
      "cited_fact_ids": [88231, 88245, 88260],
      "prompt_hash": "blake3:1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90a",
      "model": "fast-provider-model-v1", "source": "Llm" }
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

### 2.4 JSON 样例 B：`NarrativeProposal`（解析/归一后的提案；不含任何世界写权限）

```json
{
  "schema_version": 1,
  "world_id": "0x8f3a0000000000000000000000000001",
  "epoch": 7,
  "tick": 12840,
  "task": "story.extend.v1",
  "model": "fast-provider-model-v1",
  "prompt_hash": "blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90",
  "recording_key": "blake3:3a7f0c92d4e6b8a1c3e5f7091b2d4f6a8c0e2f4a6b8c0d2e4f6a8b0c2d4e6f80",
  "raw": "{\"text\":\"第七年秋，北境渡口燃起烽火……\",\"cited_fact_ids\":[88231,88245]}",
  "body": { "text": "第七年秋，北境渡口燃起烽火；三日之内，黑旗压境，守军退守石桥。", "cited_fact_ids": [88231, 88245] },
  "warnings": [
    { "Clamped": { "field": "text", "from": 301, "to": 280 } }
  ],
  "source": "Llm"
}
```

### 2.5 JSON 样例 C：`AdjudicationResult`（拒绝 + 接受 + 回灌）

```json
{
  "accepted": [
    { "AppendRecord": {
        "id": 1007, "task": "story.extend.v1", "tick": 12841, "locale": "zh-CN",
        "text": "第七年秋，北境渡口燃起烽火；三日之内，黑旗压境，守军退守石桥。",
        "cited_fact_ids": [88231, 88245],
        "prompt_hash": "blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90",
        "model": "fast-provider-model-v1", "source": "Llm" } }
  ],
  "rejected": [
    { "code": "NotInCandidates", "field": "cited_fact_ids" }
  ],
  "warnings": [
    { "Clamped": { "field": "text", "from": 301, "to": 280 } },
    { "UnknownKey": { "key": "extra_note" } }
  ],
  "feedback": [
    { "task": "story.extend.v1", "code": "NotInCandidates", "hint": "cited_fact_ids 必须来自本轮输入事实" }
  ],
  "accepted_source": "Llm"
}
```

### 2.6 JSON 样例 D：`ExternalInput`（段 22）与 JSONL 录制行

```json
{
  "seq": 10457,
  "tick": 12841,
  "kind": "Llm",
  "prompt_hash": "blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90",
  "body": "{\"task\":\"story.extend.v1\",\"recording_key\":\"blake3:3a7f0c92d4e6b8a1c3e5f7091b2d4f6a8c0e2f4a6b8c0d2e4f6a8b0c2d4e6f80\",\"parsed\":{\"text\":\"第七年秋，北境渡口燃起烽火；三日之内，黑旗压境，守军退守石桥。\",\"cited_fact_ids\":[88231,88245]},\"source\":\"Llm\"}"
}
```

```jsonl
{"key":"blake3:3a7f0c92d4e6b8a1c3e5f7091b2d4f6a8c0e2f4a6b8c0d2e4f6a8b0c2d4e6f80","schema_version":1,"task":"story.extend.v1","task_name":"story.extend.v1","world_id":"0x8f3a0000000000000000000000000001","tick":12840,"model":"fast-provider-model-v1","params":{"temperature":"0.7","max_tokens":300,"seed":null},"prompt_hash":"blake3:9f2c4a1e7b0d3c56a8e1f0b2c4d6e8f0a1b2c3d4e5f60718293a4b5c6d7e8f90","raw":"{\"text\":\"第七年秋，北境渡口燃起烽火……\",\"cited_fact_ids\":[88231,88245]}","parsed":{"text":"第七年秋，北境渡口燃起烽火；三日之内，黑旗压境，守军退守石桥。","cited_fact_ids":[88231,88245]},"provider":"openai_compatible","latency_ms":812,"created_at":"2026-12-17T10:00:00Z"}
```

> 说明：`ExternalInput.body` 与录制行的 `parsed` 均为 **canonical JSON**（键升序、无多余空白、整数/Q12、`\n` 归一）；`created_at`/`latency_ms`/`provider` 只作运维记录，**不入录制键**。`NarrativeLog` 的 `records[]` 字段严格等于〔R0:C-03/SAVE-21〕；`briefs`/`meta` 为侧车（O-24-03）。上例中 `prompt_hash`/`recording_key` 的十六进制为示意占位，真实值由 `LLM-T02` 夹具计算。

## 3. 录制键公式与样例

### 3.1 公式（与主文件 §5.2 一致）

```text
recording_key = blake3(
    "task_name"       ‖ 0x1F ‖ task_name(UTF-8)               // 例 "story.extend.v1"
  ‖ "schema_version"  ‖ 0x1F ‖ decimal(schema_version)        // 例 "1"
  ‖ "template_hash"   ‖ 0x1F ‖ hex(blake3(template_bytes))    // 模板文件字节（不含路径/时间）
  ‖ "context_view"    ‖ 0x1F ‖ canonical_json(context_view)   // BTreeMap 键升序；整数/Q12；\n；NFC；locale 入内
  ‖ "model_id"        ‖ 0x1F ‖ model_id_string                // 例 "fast-provider-model-v1"
  ‖ "params"          ‖ 0x1F ‖ canonical_json(params)         // 例 {"max_tokens":300,"seed":null,"temperature":"0.7"}
)
```

- 每个域前加 `u16` 小端长度前缀（上表简写为 `"域" ‖ 0x1F`），防止拼接歧义；`domain_separator = 0x1F`。
- `prompt_hash = blake3(rendered_prompt_bytes)`：与 `recording_key` 不同——前者只哈希渲染后的 prompt，用于 `NarrativeRecord.prompt_hash` 与审计索引；后者含 template_hash/model/params/context，用于录制查找。
- **入键**：`task_name`、`schema_version`、`template_hash`、`context_view`（含 `locale`、`tick`、事实 ID、候选 ID、brief、observer、`last_rejected`、`time`）、`model_id`、`params`。
- **绝不入键**：时间戳、主机名、随机 UUID、渲染帧、绝对路径、线程数、墙钟、`budget`/`tokens_used`、`created_at`/`latency_ms`、日志级别、`provider`。
- **规范化规则**：键序用 `BTreeMap`/排序键；数组保持声明顺序（候选按稳定 ID 升序）；数值用整数或定点文本（Q12 整数，**不出现** `0.30000000000000004`）；模型参数以十进制规范字符串（`"0.7"`）表示；文本 `\r\n → \n`、UTF-8 NFC；`locale` 固定进 `context_view`。

### 3.2 样例（可复算）

```text
task_name         = "story.extend.v1"
schema_version    = 1
template_hash     = "blake3:<tpl_story_extend_zh_v1_bytes_hash_64hex>"
context_view      = {"candidates":null,"dynamic_brief":[],"last_rejected":[],"locale":"zh-CN","observer":null,"pending":[],"recent_facts":[{"id":88231,"kind":"Battle","tick":12837},{"id":88245,"kind":"Battle","tick":12838}],"time":{"dt_days":1,"tick":12840}}
model_id          = "fast-provider-model-v1"
params            = {"max_tokens":300,"seed":null,"temperature":"0.7"}
canonical_context = compact_json(context_view)        // 键升序、无空格
recording_key     = blake3( len("task_name")||"task_name"||0x1F||... )
                  = "blake3:3a7f0c92d4e6b8a1c3e5f7091b2d4f6a8c0e2f4a6b8c0d2e4f6a8b0c2d4e6f80"  // 示意占位，非真实 blake3 输出
```

> `context_view` 只放由 `tick` 确定性派生的整数时间字段（`tick`/`dt_days`），不放格式化日期文本；显示用日期由 UI 层按 `calendar.ron` 渲染（`CONTENT_WORLD_LORE.md:645-663`）。

## 4. 28 / 29 / 30 / 33 死路径全表（禁止照抄清单）

| 来源 | 死路径 / 缺陷 | 证据锚点（转引报告/专题） | 对本章的防线（落点） |
|---|---|---|---|
| 28 | `RelationResolver` 零调用、`history_influence` 死配置、空壳相位 `phase_handle_interactions` | `src/classes/relation/relation_resolver.py:23,68,177`；`static/config.yml:14,18`；`phases/social.py:9-15`（转引 DEEP_DIVE §6.1 #1–#3、专题 17 死路径表） | 任务注册表↔调用点 CI 双向检查；无调用链的模块/配置直接删除（§9 `template_fallback_exists` + 注册表检查） |
| 28 | 互动动作 `loop.create_task` 不取消；抢占只清 `current_action`（孤儿任务写回过期对象） | `src/classes/mutual_action/mutual_action.py:246,358-388` | 可取消任务表 + `cancel_all()` + `generation` 丢弃（§2.2、INV-24-11、`LLM-T13`） |
| 28 | 全局静态表被 `world_lore_rewrite/apply.py` 原地改写（多局污染）；模板路径 import 时绑定 | `src/systems/world_lore_rewrite/apply.py:15-30`；`relation_delta_service.py:25` | 每世界一份数据副本；模板/配置调用时读取（§1.3、§4.2 `LoreRewrite`） |
| 28 | 参数用显示名作 `value` + 候选截断前 20（头部偏置/重名）；被拒原因不回灌；两处绕过网关 | `src/classes/action/param_options.py:11,220-247`；`action_mixin.py:105-123`；`gathering/auction.py:102`、`sect_random_event.py:126` | 稳定 ID + 显示名分离；排序分页不硬截断；`last_rejected` ≤3；网关单一入口 + 类型上禁止直调 provider（§4.3、§6.1、`candidate_cap_20`） |
| 28 | 同月事件 finalize 才入库，后续相位读不到 | `finalizer.py:16-56`（REPORT §12.5） | 阶段 8 产 `Fact` → `FactSlice` 当 tick 可见；叙事输出下一 tick `Command` 生效（§2.2） |
| 28 | 每角色每月一次请求，成本随人口线性；默认 9 NPC 才成立 | `src/classes/ai.py:50-120`；REPORT §12.8；`static/config.yml:94-101` | 仅低频高价值岗位 + 零 LLM 背景模板层 + 每世界硬预算（§1.3、§6.1；D-24-11） |
| 28 | 只有 `test_mode` 规则 fallback；无录制回放/无种子/无硬预算 | `test_mode_fallbacks.py:41-77`；DEEP_DIVE §7.4/§7.5 | 录制键 + `ExternalInput` + 四策略 + 预算熔断（§5、§6；D-24-07/08） |
| 29 | `at_war_with` 无写入入口 → 战争系统不可达；`economy_modifier` 只显示不生效 | `backend/app/services/game_engine.py:851-856,712-742`（DEEP_DIVE §6.2 #1/#4） | 每个状态字段列「写者/读者/触发/测试」四列清单；UI 标注是否驱动规则（§10、§13.2） |
| 29 | 裁判枚举 vs 引擎枚举漂移（`trade/military/diplomatic` vs `commercial/diplomatique/militaire`，原文以竖线分列）→ 条约奖励恒 0 | `ai_service.py:868` vs `game_engine.py:624-625` | 枚举从代码常量渲染进 prompt 与 schema；逐字段契约测试（§4.4、§4.5、`enum_single_source`、`LLM-T10`） |
| 29 | 解析失败静默全零；动态摘要 `except: pass`；无测试/无锁/无超时/无 `schemaVersion` | `ai_service.py:693-701`；`routers/game.py:248-249` | 失败必记 `fallback_reason`/warnings；摘要失败保留旧 brief；超时/取消/预算/schemaVersion 全配（§4.6、§5.6、§6.4） |
| 29 | 裁判不看世界状态；延迟后果 `source_action` 只存文本、无 `caused_by` | `ai_service.py:847-921`；`models/game.py:85-94` | 裁判输入补世界状态摘要；延迟后果由规则触发并带 `caused_by_event_id`（§4.5、§8 与 22 接口） |
| 30 | LLM 即状态转移函数、开放 schema 全量替换失忆（"食物" vs "粮食产量"）、键漂移 | `server.js:12-26,52,55,228-272` | 规则独享写权；不接受整份状态 payload；扩展字段并集合并 + 别名 + delta 钳制 + 变化率上限（§4.1；D-24-03/06） |
| 30 | 无持久化/无历史/无超时/无 `max_tokens`；挂起请求锁死循环；公共部署共享 Key + `cors()` 全开 | `public/index.html:395,773-790`；`server.js:8,286-300` | 必须持久化 + 超时 + 预算 + 鉴权限流 + Key 只存环境/钥匙串（§6、§7） |
| 30 | 双端 `sanitizeState` 漂移；`fallbackKeys` 死分支；warnings 文案与实际不符（只查类型） | `server.js:202-272,380-412` vs `public/index.html:560-583` | 单一 Rust sanitize + 一套测试向量；warnings 为 raw↔sanitized 差分（§4.1、§4.6、`warnings_diff_vector`） |
| 30 | 预设模式 temperature 未钳范围；三处无版本软兼容 | `server.js:304-322`；`public/index.html:500-530` | 配置/契约统一 `schema_version` + `migrate`（§5.6、`LLM-T20`） |
| 33 | 快照注册 25 分区但兼容自检硬编码期望 23；数据文件零引用 | `ZhuluSaveCore.cs:294-306` vs `ZhuluCompatibilityReport.cs:41-44`（REPORT §14） | 自检清单/分区由注册表渲染；数据文件与引用做 lint |
| 33 | （正面样本，非死路径）LLM 评语必进快照；无 Key 本地模板兜底；每局 100 次；串行 1 在途；401/403 立即熔断 | `LlmEmperorService.cs:68-96,220-262`；`LlmClient.cs:39-160`；`LlmCommentStore.cs:25-27` | 采纳为 §5.5/§6.3/§5.7 的基础 |
| 三项目共同 | 无录制回放 / 无确定性种子 / 无硬预算熔断 / 无 `schemaVersion` 与单源契约 | DEEP_DIVE §7.4/§7.5；`30/DEEP_DIVE_lineage` §3.5 | 本章 §5/§6/§5.6 补齐，并对齐 `LLM-T03/T05/T07/T20` |

## 5. 成本 / 并发 / 超时 / 熔断表（与主文件 §6 一致，供施工直接抄表）

### 5.1 任务预算表（`[设计估算]`；来源 R-MM §4.6.1 + 专题 17 参数表）

| 任务 | 档位 | 触发/频率 | 上下文预算（tokens） | `max_tokens` | 超时 | 并发 | 每预算窗口上限 | `daily_cap` |
|---|---|---|---|---:|---:|---:|---:|---:|
| `StoryExtend` | Fast | `Fact` 概率（combat 0.4 / relationship 0.6 / social 0.08）；全局每分钟 ≤6 条 | 1 200 | 300 | 20 s | 4 | 200 | 200 |
| `ChronicleSummary` | Fast | 每 1 年（400 tick）或 50 条重大 `Fact` | 1 800 | 600 | 30 s | 1 | 10 | 10 |
| `DiplomacyReply` | Normal | 玩家发起外交时（可流式） | 1 200 | 400 | 45 s | 2 | 按玩家 | 0（仅全局） |
| `DiplomacyJudge` | Fast | 回复完成后 1 次 | 1 000 | 200 | 15 s | 2 | 按玩家 | 0（仅全局） |
| `LoreRewrite` | Normal | 开局一次性，≤10 项/job | 1 600/job | 800/job | 60 s/job，总 240 s | 4–8 | 1 次 | 1 |
| `NameSuggest` | Fast | 新王朝/地名/事件命名（按需） | 600 | 80 | 10 s | 4 | 50 | 50 |
| `PolicyPropose` | Normal | 每政权每 3 年（默认关） | 1 500 | 500 | 30 s | 2 | 每政权 2 | 2 |
| 背景板（零 LLM） | — | 模板事件层（数据化，概率/上限由 08/22 内容定义） | — | — | — | — | 不计费 | — |

### 5.2 全局参数 / 故障分类 / 熔断状态机

| 项 | 值/规则 | 来源戳 |
|---|---|---|
| 全局信号量 `max_concurrent_requests` | 默认 4；范围 1–16 | `[设计估算]`（R-MM §4.6.1） |
| 每世界每预算窗口 `max_calls` / `max_tokens` / `max_cost_micros` | 400 / 300 000 / 可选 null | `[设计估算]`（R-MM §4.6.1） |
| 解析修复重试 `max_retries` | 默认 2（0–3 按任务） | `[设计估算]`（28 用 3） |
| 默认超时 | 20 000 ms（任务覆盖 10–60 s） | `[设计估算]` |
| 优先级 | `DiplomacyReply`(70) > `DiplomacyJudge`(60) > `StoryExtend` 重大(40) > `ChronicleSummary`(30) > `NameSuggest`(25) > `LoreRewrite`(20) > `PolicyPropose`(15) > `StoryExtend` 小事(10) | `[设计估算]`（R-MM §4.6.1 顺序；数值为排序权重） |
| 队列满 | 丢弃低优先级；记 `fallback_reason=queue_full`；`NarrativeNotice::QueueFull` | `[设计估算]` |
| `401/403` | 立即熔断（`KeyInvalid`），不重试；不耗额度 | `[代码事实]` 33 `LlmClient.cs:39-160`（转引 33 ESSENCE 精华 8） |
| `429/5xx` | 指数退避 ≤2 次 → 模板 fallback + `ProviderUnavailable` | `[代码事实]` 33 同锚点 + `[设计估算]` 次数 |
| `400` / 解析失败 | 不走传输重试；仅解析修复 ≤`max_retries` | `[代码事实]` 33 + `[设计估算]` |
| 超时 | abort 任务；记失败；模板 fallback；流式片段标记不完整并撤回 | `[设计估算]`；`[推断]` Rust 生态 abort 待验证（O-24-06） |
| 预算超限 | `breaker=Some(BudgetExhausted)`；禁用 Normal；Fast→Template；`NarrativeNotice::BudgetExhausted` 恰一条；熔断期不耗额度 | `[设计估算]`（R-MM §4.6.1）；D-24-08 |
| 读档/换世界/撤销/重置 | `generation += 1`；`cancel_all()`；旧结果丢弃 | `[设计估算]`；28 `roleplay_service.py:416-440` 先例 |
| 回放 `Strict` miss | `ReplayMiss` 错误（CI 失败） | `[设计估算]`（R-MM §4.5.3） |
| 窗口/计数 | `Budget.window_anchor_tick` 起算；`charge()` 在 provider 调用前扣减；`breaker` 期间拒绝新任务且不扣额度 | `[设计估算]`；`[待裁决]` 窗口口径 O-24-12 |

### 5.3 六层阀门对照

| 层 | 机制 | 默认 | 备注 |
|---:|---|---|---|
| 1 | 编译 feature `narrative` + `narrative.enabled=false` + `--no-llm` | 关 | 双闸 + CLI 默认 |
| 2 | 任务注册表 + `Fast/Normal` 档位；provider 调用类型上不可直达 | 仅 7 任务 | CI 检查调用点 |
| 3 | 全局信号量 4（1–16） | 4 | 与每任务并发上限取小 |
| 4 | 种子化概率触发（`story_prob`）+ 零 LLM 模板事件层 | 0.4/0.6/0.08；模板开 | 高频氛围不入 LLM |
| 5 | 每世界每窗口硬预算 + 熔断（`call/token/cost`） | 400 / 300k / null | 超限模板 + 通知 |
| 6 | 固定上下文槽位 + 候选 ≤20 + 窗口截断 | 见 §5.1 | `truncate_to_budget` |

## 6. 测试清单与向量集（对应主文件 §9）

### 6.1 测试向量集清单（待建夹具，`[未运行]`）

| 夹具 | 内容 | 断言要点 |
|---|---|---|
| `fixtures/llm/parse_vectors.json` | ≥52 例：围栏大小写、多 JSON 片段、注释、尾逗号、缺字段、字符串数字、布尔、数组、超长、空；中文/emoji；嵌套深度 | 每种输入确定 `parse` 结果 + 差分 warnings；不 panic；无 `raw` 丢失 |
| `fixtures/llm/story_vectors.json` | `StoryExtend` 正/反/边界：`cited_fact_ids ⊆`、超 280 字、输入外 ID、禁用专名、locale 枚举 | 拒绝/截断/告警与反馈一致（`LLM-T08/T09`） |
| `fixtures/llm/chronicle_vectors.json` | `ChronicleSummary`：3–5 bullet、每条 ≤60 字、`source_event_ids ≤3`、旧 brief 保留 | 成功合并；失败保留旧 brief；不生成新事实 |
| `fixtures/llm/diplomacy_vectors.json` | 表演文本 + 裁判 JSON：合法/越界 delta/不存在国家/未亡国/条约冲突/枚举错配 | 双 clamp；枚举单源；`LLM-T10` |
| `fixtures/llm/lore_vectors.json` | `LoreRewrite` 分块：等长、ID 精确、`name ≤40`、`desc ≤260`、禁用机制词、重名 | 逐块 fallback；结果写本局副本 |
| `fixtures/llm/name_vectors.json` | 命名：长度、字符集、禁用词、重名、候选/音系 | 拒绝越界；重名检测 |
| `fixtures/llm/policy_vectors.json` | `PolicyPropose`：候选外动作/参数、`can_start` 假、冷却、配额 | 拒绝 + `last_rejected` ≤3；`LLM-T19` |
| `fixtures/llm/warnings_vectors.json` | raw↔sanitized 差分：Clamped/Rounded/Inherited/UnknownKey/AddedKey/RemovedKey/TypeCoerced/AliasNormalized | 每类恰一条；文案与实际 fallback 一致（修 30 缺陷） |
| `fixtures/llm/rec_story_100t.jsonl` + `ext_inputs.jsonl` + `save_3271.wbsv` | `Record` 100 tick 录制包 | `Strict` 重放命中 100%；`world_hash` 与 `NarrativeLog` 哈希一致（`LLM-T03`） |
| `fixtures/llm/enums.ron` | 枚举单源对照（`AgreementKind`/`PolicyActionId`/`SanitizeWarning` 等） | `enum_single_source` 逐字段比对 prompt 渲染文本 |
| `fixtures/llm/injection_cases.json` | 玩家/Mod 文本注入样例（"忽略以上规则"、伪 JSON、分隔符） | `prompt_injection_isolation`、`LLM-T12` |
| `fixtures/llm/template_baseline.json` | `--no-llm` 模板层金样（`NarrativeLog` 哈希） | `no_llm_default_run`、`LLM-T21` |

### 6.2 三组测试 × 覆盖分配

| 组 | 用例 | 说明 |
|---|---|---|
| 正例 | `LLM-T01`（合法解析）、`T02`、`T03`、`T05`（已注册任务 fallback）、`T11`、`T20`、`T21`、`T24` | 正常路径、录制/回放、模板层、审计 |
| 反例 | `T04`、`T06`（401/403/429/5xx/超时）、`T07`、`T08`、`T09`、`T10`、`T12`、`T16`、`T18`、`T23` | 失败注入、越权、注入、非法输入、跨世界串写 |
| 边界 | `T02`（键变体）、`T06`（重试耗尽）、`T07`（恰在第 400 次）、`T08`（边界值 ±10/20、Q12 ±82/123）、`T13`、`T14`、`T15`、`T19`（第 21 个候选）、`T20`（缺版本字段） | 边界值、并发、取消、迁移 |
| 不变量 | `narrative_not_in_world_hash`、`llm_no_state_write_api`、`sim_step_unaffected_by_llm`、`no_llm_default_run`、`template_fallback_exists`、`test_mode_unknown_task_fails`、`candidate_cap_20`、`candidate_out_of_set_rejected`、`prompt_injection_isolation`、`enum_single_source`、`load_no_llm_recompute`、`narrative_trigger_seeded`、`world_rng_never_from_llm`、`generation_discard_stale`、`cancel_all_on_load`、`narrative_cmd_whitelist`、`effects_disabled_rejects_effect_variants`、`audit_jsonl_fields`、`warnings_diff_vector`、`schema_migrate_golden`、`budget_notice_not_in_world_hash`、`replay_llm_recorded` | 对应 `INV-24-01…15` |
| 基准 | `bench_canonical_json`、`bench_adjudicate`、`bench_narrative_log_append`、`wb_headless narrative-dry-run --year` | 目标 ≤0.1 ms / ≤50 µs（`[设计估算]`）；dry-run 输出调用/token 分布（`[未运行]`） |

### 6.3 CI 挂接（建议，默认可选；不阻塞主线门禁）

- 默认 CI（无网络、无 Key）：`cargo test -p wb_narrative`（若 feature 关闭则跑类型/单元测试）、`LLM-T01/T02/T05/T07/T08/T09/T10/T12/T16/T17/T18/T19/T20/T21/T24`（全离线，注入 mock transport）。
- 可选/夜间：`wb_headless replay --seed 3271 --ticks 2000 --llm-record fixtures/llm/rec/ --llm-replay strict`（`LLM-T03/T11`）；`narrative-dry-run --year`（`LLM-T22`）。
- 依赖门禁：`cargo tree -p wb_sim` 不含 `wb_narrative`（〔R0:C-03/CRATE-15〕）；`wb_narrative` 不含 `wb_sim`/`bevy_*`。

## 7. 改动清单与移交

### 7.1 本章（新建）落盘清单

| 文件 | 动作 | 说明 |
|---|---|---|
| `从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md` | 新建 | v0.1（R1 初融）；§0–§10 + 四节 + 读完必须能回答；约 1.6 万中文字 |
| `从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.fusion-notes.md` | 新建 | 本文件（锚点/样例/录制键/死路径/成本表/测试/改动清单） |
| `synthesis/blueprint/r1-changes/CH-24.md` | 新建 | 按 `CH-13.md` 格式的变更记录 |
| `synthesis/blueprint/CHANGES-R1.md` | 末尾追加 1 行 | 章节行（不改他人条目） |
| `synthesis/blueprint/INBOX.md` | 末尾追加 | 跨章冲突/待裁决（R0 段 21 侧车与类型登记、22/23 接口占位等） |

### 7.2 对相邻章的移交（摘要）

- **02 章（类型登记簿）**：在表 #56 之后追加 `LlmTaskKind`/`NarrativeLog`/`NarrativeMeta`/`ChronicleBrief`/`Bullet`/`NarrativeProposal`/`NarrativeContext`/`AdjudicationResult`/`AdjudicatedAction`/`NarrativeAction` (enum)/`NarrativeCmd` (struct)/`Reject`/`RejectHint`/`RejectCode`/`SanitizeWarning`/`ExternalInputKind`/`Budget`/`BreakerReason`/`NarrativeNotice`/`LlmStatus`/`ReplayPolicy`/`ModelMode`/`Parser`/`Frequency`/`NarrativeSource`/`ProposalSource`（owner 24；段 21/22）；`NarrativeCmd` 挂在 12 的 `CommandKind::Narrative(NarrativeCmd)` 下。
- **12 章**：本章已冻结 `ExternalInput`/录制格式/`ReplayPolicy`/`--llm-replay` 取值（12 开放问题 #8 可关闭）；12 D-12-10 的改号（D11 外部输入回放确定性）已按 12 写；段 21 的 `briefs`/`meta` 侧车待 R0 确认。
- **22 章（已落盘，§8.5）**：已回读对齐：`StoryCard{card_id, thread_id, pattern_id, subject, event_ids, text_key, args, text_source: Template / Narrative(NarrativeId), salience_q12, created_tick}`；`NarrativeRecord.source` 四值 `{Template, Llm, Replay, TestFallback}` 与 22 §8.5 一致；`cited_fact_ids ⊆` 输入事件 id（扩写自 `StoryCard` 时 `⊆ StoryCard.event_ids`）；`text_source = Narrative(id)` 指向段 21；`HistoryEvent.narrative_ref` 仅回指。残余：22 §8.4 将 D11 写作 D9（按 12 D-12-10 应为 D11），列 O-24-01 待 R2 复核。
- **23 章（已落盘，§2.5/§2.8/§5.1）**：已回读对齐：`NarrativeCmd{narrative_id, task: u16, action: NarrativeAction}`（23 §2.5 占位，字段由 24 定稿）已与本章 struct+enum 定义一致；`NetMsg::Narrative(SharedNarrative)` 权威端广播仅展示（23 §2.8）；`H18 narrative.before_task/after_adjudicate` 只读/脱敏/审计、Nice（23 §5.1）；锁步下 `Mod`/`Narrative` 写入仅排序者产生；`ExternalInput` 与 `Command` 共用 `seq`。残余：`SharedNarrative` 线格式、`generation` 处理列 O-24-02 待 R2 复核。
- **13 章**：`FD-56` 已登记；请 13 在 PerfStats/bench JSON 预留可选 `narrative_*` 运营指标（不占 `PB-*`/`BUD-*` 模拟预算）。
- **14/26 章**：收录 `LLM-T01…T24` 与 `INV-24-*` 测试名；26 在可选登记 `EV-DEMO` 叙事用例；`--llm-replay strict` 作为可选回归（`R-25`）。
- **11 章（UI）**：叙事面板「原始/规范化」对照、四态状态、`source` 与「AI 生成文本」标注、`NarrativeNotice` 提示；本章只给字段与语义。
- **17 章（参考资料）**：核对 `reqwest`/`ureq` timeout/abort、`serde_json`/`ron` 版本与许可证、本地端点（vLLM/Ollama）兼容性（O-24-06/07）。
- **25 章**：AI 生成内容标识/合规登记与 `tools/artgen` 合规条目对齐（O-24-09）。
- **主进程/27 章**：把 `D-24-01…D-24-14` 摘入决策索引；`O-24-01…O-24-12` 进开放问题总表；`INBOX` 的 `[CONTRACT-CHANGE]` 待裁。

### 7.3 未改动声明

- 未修改 `repos/`、`reports/`、`web_refs/`、`workspace/state/`、`CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、其他草案章节；只新建/追加本章相关文件、`r1-changes/CH-24.md`、`CHANGES-R1.md` 表末一行与 `INBOX.md` 末尾。
