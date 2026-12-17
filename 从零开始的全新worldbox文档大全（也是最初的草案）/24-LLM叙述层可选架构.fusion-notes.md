# 24 LLM 叙述层可选架构 · fusion-notes（R1 初融附注）

> 配套主文件：`24-LLM叙述层可选架构.md`（v0.1，R1-CH24，2026-12-17）。本附注承载：§1 锚点台账；§2 RON/JSON 样例全集（RON×2、JSON×4、JSONL×1）；§3 录制键公式与样例；§4 28/29/30/33 死路径全表；§5 成本/并发/超时/熔断表；§6 测试清单与向量集；§7 改动清单与移交。**全部为设计草案与转引证据，不含实测结论**；`[设计估算]`/`[未运行]`/`[待验证]` 一律保留。

## 1. 锚点台账（可定位抽检）

| # | 锚点（路径:行 / 节） | 支撑结论 | 主文件落点 |
|---:|---|---|---|
| 1 | `CONTRACTS-R0.md:250`（`C-02/SYS-0084`） | `SystemId::NARRATIVE 0x0084`，阶段 8 Event（外部提案），事件驱动，输出进段 21，不进 `world_hash`，无 LLM 时模板 fallback | §2.1、§8 |
| 2 | `CONTRACTS-R0.md:469`（`C-03/CRATE-12`） | `wb_narrative` 依赖 `wb_core/wb_api/wb_save`；不依赖 `wb_sim` 内部/`bevy_*`；默认 feature 关闭 | §2.1、§8 |
| 3 | `CONTRACTS-R0.md:495`（`C-03/CRATE-15`） | `cargo tree -p wb_sim` 出现 `wb_narrative` 即 FAIL | §2.1、§13.1 |
| 4 | `CONTRACTS-R0.md:521`（`C-03/TYPE-15`） | `Command{seq,commit_tick,issuer,kind}`、`Issuer::Narrative(NarrativeId)` | §1.2、§2.3、§8 |
| 5 | `CONTRACTS-R0.md:558`（`C-03/ID-02`） | `NarrativeId` 域 ID、ID 高水位（段 6） | §2.3、§5.7 |
| 6 | `CONTRACTS-R0.md:594-595`（`C-03/SAVE-21/22`） | 段 21 `narrative_log` 字段 `{id,task,tick,locale,text,cited_fact_ids,prompt_hash,model,source}`；段 22 `external_inputs {seq,tick,kind,prompt_hash,body}`；均不进 `world_hash`、进 `file_hash` | §1.1、§3.2、§3.3、§5.7 |
| 7 | `CONTRACTS-R0.md:730`（`C-04/GATE-15`） | D11 确定性回放：同 seed+rule_hash+data_hash+命令日志+外部输入 → `world_hash` 与 `NarrativeLog` 哈希一致 | §5.4、§13.1 |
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
