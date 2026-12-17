# I3 `wb_narrative` 实现审校报告（task `i3-wbnarrative`，commit `3d7b3cf`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i3-wbnarrative`，分支 `feat/i3-wbnarrative`，commit `3d7b3cf`（父 `b210788`；当前 `main` 为 `1736fc8`）。`git diff b210788..3d7b3cf --stat`：16 文件 / +7763 −11 —— `crates/wb_narrative/{Cargo.toml 未改; src/{lib,value,hash,types,context,schema,adjudicator,provider,recording,gateway}.rs; tests/narrative.rs; examples/bench.rs; results/run1..3.txt}` + `docs/I3_WBNARRATIVE_REPORT.md`；未触碰根 `Cargo.toml`/`Cargo.lock`、`wb_core`/`wb_api`/`wb_save`/`wb_sim` 等。
> 权威依据：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md`（v0.3.1：`C-02/SYS-0084`、`C-03/CRATE-12`、`C-03/TYPE-15/17`、`C-03/ID-02`、`C-03/SAVE-21/22`、`C-04/GATE-15`）；草案 `从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md`（§1–§14）；`22-宏观历史与涌现叙事.md` §8.5；`synthesis/blueprint/SHARED_CONTEXT.md` §11 `M-08-2`/`M-08-5`；`synthesis/blueprint/ext-research-llm-narrative-local.md`（LN-13/LN-14 等）；`docs/DEV_STANDARDS.md`、`docs/TESTING.md`。
> 审校方式：只读审查全部源码/测试/示例/报告与全量 diff；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test -p wb_narrative`、`cargo tree -p wb_narrative`，并重跑 release 基准；未修改 game 仓库任何文件、未做 git 写操作（复核后 `git status --short` 为空）；未访问 `repos/`。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbnarr`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 代码质量高、边界克制、确定性纪律好：纯 Rust、零第三方依赖、`#![forbid(unsafe_code)]`、库代码无墙钟/无浮点/无 `HashMap`/无线程/无网络；`Value`→`KeyBuilder`→录制键→`ReplayNarrator`→网关状态机构成完整的最小闭环；76 个测试全过（24 单元 + 52 集成）；门禁全绿；报告数字与 `results/run1..3.txt` 逐项一致，open 项总体诚实。**无 P0。** 需处理 **4 条 P1**：

1. **P1-1（契约常量顺序）**：`LlmTaskKind` 判别值与 24 章 §2.3 草案相反——实现 `NameSuggest = 4, LoreRewrite = 5`（`types.rs:23-36`），蓝图是 `LoreRewrite = 4, NameSuggest = 5`（24 章 `:128-137`）；`#[repr(u8)]` 且 `NarrativeCmd.task: u16` 将取该判别值，属可冻结的 wire 契约。
2. **P1-2（段 21 记录多字段）**：`NarrativeRecord` 除 R0 `C-03/SAVE-21` 九字段外新增 `proposal_ref: Hash32`、`facts_hash: Hash32`（`types.rs:372-375`），且 `locale` 为 `String` 而非 `LocaleId`；违 24 章 `:157`“字段严格等于〔R0:C-03/SAVE-21〕（不加不减；扩展走 `NarrativeLog` 侧车）”。报告 §2.2 展示该结构但 §10 open 未列为契约偏差。
3. **P1-3（`ExternalInput` 与段 22 不符）**：R0 `C-03/SAVE-22` 为 `{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；实现 `ExternalInput { key, schema_version, task, tick, model, params, input_hash, output, latency_ms, ok }`（`types.rs:560-582`）实际是录制行 `llm.jsonl` 的形态，缺 `seq/kind/prompt_hash/body`，把“录制行”与“段 22 外部输入”合并为同一类型；报告 §10-5 只说序列化待 I4，未披露字段集冲突。
4. **P1-4（重试不扣预算，弱化预算阀门）**：`gateway.rs:959-974` 在进入重试循环前只 `budget.charge()` 一次；循环内 `Unavailable`/`InvalidOutput`/裁决拒绝的至多 2 次重试（`gateway.rs:983-1157`）不再扣 `calls_used`/`tokens_used`。`max_calls=400` 实际可发出至多 1200 次 provider 调用，违 24 章 §6.3“`charge(...)` 在任何 provider 调用前扣减；已发请求按实际 token 计费；重试计入 `retry_count`”与 OWASP LLM06 预算阀本意；报告 §5.2/§10-10 未披露。

另有 14 条 P2（模板 fallback 边界、裁决拒绝重试策略、`test_mode` 语义、未列入 open 的 24 章 MUST/类型缺口、`LoreRewrite` 匹配、`domestic_events` 可选、引擎层钳制实际不可达、`KeyBuilder` panic 面、规范化细节、单线程并发语义、测试缺口、open 诚实性、小项、基准口径），均不阻塞合并。**最严重项：P1-4**（预算阀可被重试放大 3×）与 **P1-2/P1-3**（段 21/22 契约字段不一致，影响 I4 存档序列化与回放等式）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 契约一致性（24 章 / R0 v0.3.1 / M-08 / LN） | 7.0 | 6 任务、`effects_enabled` 默认关、候选 ≤20、只读投影、录制键 7 域（含 `schema_hash` 且已列 open）、回放失败封闭、模式 fail-closed、`NotHashed` 均对齐；任务判别值序、段 21/22 字段集、重试预算、`LoreRewrite` 等偏差（P1-1..4、P2-1..6）。 |
| 2. 确定性 | 8.8 | 库内无墙钟/浮点/`HashMap`/随机/线程；`BTreeMap` 规范化；录制→回放逐字节一致；两上下文无全局状态；按设计单线程（P2-10 说明）。 |
| 3. 测试与安全 | 8.0 | 76 测（24+52）全过，正/反/边界/安全/熔断均有覆盖；`forbid(unsafe_code)`、零外部依赖、零网络 token；1 个公开 `expect` panic 面；测试缺口与 open 未列项（P2-4/8/11/12）。 |
| 4. 基准与报告真实性 | 8.7 | 表值与 `run1..3.txt` 逐项吻合、中位计算正确、口径与 caveat 诚实；独立复跑同量级（P2-14）。 |
| 5. 路径/越界 | 9.5 | 仅 `crates/wb_narrative/**` + 报告；根 `Cargo.toml` 未改；无越界；未见误拼目录残留。 |
| 6. 可合并性 | 9.0 | 与 `main` 零文件重叠、`git merge-tree` 干净（`13d0ee5d…`）；`wb_api`/`wb_core` 自基线未变；合并后可直接用 `main` 的 `wb_save::blake3` 替代占位摘要（见 §7）。 |
| **总评** | **7.5 / 10** | 可合并；强烈建议合并前/紧随补丁修 P1-1（改 2 个判别值）、P1-4（循环内逐次 charge）、P1-2/P1-3（迁到侧车/审计或列入 open + R0 变更请求），并在报告 §10 补齐 P2-4/5/6/12。 |

复核门禁（本地实跑，只读）：
- `cargo fmt --check` → OK（exit 0）。
- `cargo clippy --workspace --all-targets -- -D warnings` → OK（exit 0，全部 workspace crate 0 warning）。
- `cargo test --workspace` → OK（exit 0）；`cargo test -p wb_narrative` → **24 单测 + 52 集成 = 76 passed, 0 failed**（报告 §1/§7 一致）。
- `cargo tree -p wb_narrative` → 仅路径依赖 `wb_api`/`wb_core`/`wb_save`（后者传递 `wb_data`/`wb_core`）；零第三方 crate。
- 重跑 `cargo run --release -p wb_narrative --example bench`（复跑，主机同报告）：[1] 10.666 µs/提案；[2] 2.937 µs/条；[3] 12.556 µs/键；[4] 162.098 ms/10k；[4b] 312.396 ms/10k——与报告同量级（共享机波动，见 §5）。
- `git status --short` → 空（未改任何文件）。

---

## 1. 范围、路径与合并性（检查项 5、6）— **PASS**

### 1.1 改动范围（PASS）
- `git show --name-status 3d7b3cf`：15 个新增/修改文件全部在 `crates/wb_narrative/**`（`src/*.rs` 9 个 + `lib.rs` 改写 + `tests/narrative.rs` + `examples/bench.rs` + `results/run1..3.txt`）+ `docs/I3_WBNARRATIVE_REPORT.md`。根 `Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml` 未改（`wb_narrative` 在基线已是 workspace member）；`crates/wb_narrative/Cargo.toml` 未改（沿用占位依赖 `wb_core`/`wb_api`/`wb_save`，无新增依赖、无 feature）。
- 工作树 `crates/` 仅 13 个正常 crate 目录，无任何误拼/残留目录；`git status --short` 为空。未发现需恢复的误删目录（正常）。
- 与报告自述一致：`docs/I3_WBNARRATIVE_REPORT.md:3-5`“改动范围 `crates/wb_narrative/**` + 本报告；未改 `wb_core`/`wb_api`/`wb_world`/`wb_sim`/根配置”。

### 1.2 可合并性（PASS，附合并后事项）
- 基线 `b210788` 之后 `main` 的增量（`git diff --name-status b210788..main`）：`Cargo.lock`、`crates/wb_path/**`（I3）、`crates/wb_save/**`（I4）、`crates/wb_world/**`（I1/I6）、`docs/{I1_WBELEM,I3_WBPATH,I4_WBSAVE,I6_WORLDGEN}_REPORT.md`；**未触碰 `crates/wb_narrative/**`、`docs/I3_WBNARRATIVE_REPORT.md`、`crates/wb_api/**`、`crates/wb_core/**`、根 `Cargo.toml`**。
- 冲突文件：**无**。`git merge-tree --write-tree main HEAD` 退出码 0，返回干净 tree `13d0ee5d96cfbd59bfb3de1abf1a93ff701b07a3`。`Cargo.lock` 仅 `main` 改动（`wb_path`/`wb_save` 依赖变化），本分支无新增依赖，合并无锁文件语义冲突。
- 语义兼容：`wb_api`/`wb_core` 自 `b210788` 未变，本 crate 用到的 `NarrativeId::NONE/from_raw/raw`、`WorldId::new/raw`、`EventId`、`PersonId`/`RealmId`、`Tick` 合并后不变；`wb_narrative` 仅 `use wb_save as _;`（`lib.rs:55`），不调用 `wb_save` API，故 `main` 上 `wb_save` 的扩展（新增 `wb_world`/`wb_data` 依赖）不影响编译；合并后 `cargo tree -p wb_narrative` 会多出 `wb_save → wb_world/wb_data` 传递边（仍在 CRATE-12 允许的 `wb_core/wb_api/wb_save` 内）。
- **合并后建议（非阻断）**：`main` 的 `crates/wb_save/src/blake3.rs` 已提供纯 Rust BLAKE3 标量实现并通过官方向量（`pub fn hash(data: &[u8]) -> [u8; 32]`，`main:crates/wb_save/src/lib.rs:75` `pub mod blake3`），且 `wb_narrative` 本就允许依赖 `wb_save`；合并后可把 `hash::digest32`（`hash.rs:30-42`）替换为 `wb_save::blake3::hash`（或待 `wb_core` 统一后切 `wb_core::hash::Digest32`），随后重录录制键/金样并复测基准（占位摘要比真 BLAKE3 快，切换后 [3]/[4]/[4b] 会变慢）。
- **合并顺序建议**：① 先 `git merge main`（或把 `feat/i3-wbnarrative` 直接 `--no-ff` 并入 `main`）——三方均无冲突，顺序不影响；② 合并前/紧随补丁修 P1-1（2 个判别值）与 P1-4（逐次 `charge`），并把 P1-2/P1-3 要么迁字段到侧车/审计结构、要么在 `docs/I3_WBNARRATIVE_REPORT.md` §10 与 `INBOX.md` 登记为契约变更待 R2/R0 裁决；③ 合并后全量 `fmt/clippy/test --workspace` + 复跑 bench（记录新 `results/` 到 `results/run4` 或覆盖并注明）；④ 后续与 I4 `wb_save` 段 21/22、I6 `wb_headless` CLI（`--no-llm`/`--llm-replay`）的接线任务统一段 21/22 字段与 `NarrativeCmd`。

---

## 2. 契约一致性（检查项 1）— **PARTIAL**

### 2.1 6 任务类型 — **PARTIAL（P1-1）**
- 6 个变体齐备：`StoryExtend=0, ChronicleSummary=1, DiplomacyReply=2, DiplomacyJudge=3, NameSuggest=4, LoreRewrite=5`（`.../crates/wb_narrative/src/types.rs:20-36`）；`name()` 与蓝图 24 章 `:128-136` 的任务字符串逐字一致（`story.extend.v1`/`chronicle.summary.v1`/`diplomacy.reply.v1`/`diplomacy.judge.v1`/`name.suggest.v1`/`lore.rewrite.v1`），`from_u8` 未知值 `None`、`from_name` 失败封闭（`types.rs:68-86`）。`PolicyPropose` 未纳入（报告 §10-11 诚实说明；蓝图 §1.3 标注后置/默认关，可接受）。
- **P1-1**：蓝图 24 章 §2.3 草案（`:128-137`）的判别值为 `LoreRewrite = 4, NameSuggest = 5`（`PolicyPropose = 6`）；实现相反（`types.rs:33-35`）。报告 §2.1 表格称“对齐蓝图 24 章 §1.3”，但 §1.3 表只给岗位行未给判别值，真正的判别值在 §2.3；`NarrativeCmd.task: u16`（24 章 `:289`）将要取该判别值，且 `repr(u8)` 属持久化/线格式契约。修法：按蓝图改为 `LoreRewrite = 4, NameSuggest = 5`（`ALL` 同步；测试/模板轮转不受影响），或把差异写入 §10 open 并申请 R0 裁决（成本更低的是直接改）。

### 2.2 最小 JSON `Value` — **PASS（附 P2-9/P2-13）**
- `Value` 仅 `Null/Bool/Int(i64)/Str/Array/Object(BTreeMap)`（`value.rs:16-31`）：无浮点（Q12/整数）、键升序、紧凑输出、字符串转义完整（含控制字符 `\u00XX`、代理对解析），`parse_json` 深度上限 32、无 panic（`value.rs:276-506`）。单测 3 + 集成 1 覆盖排序/往返/非法输入。
- 与 24 章 §5.2 canonical 口径差异（P2-9/P2-13）：未做 UTF-8 NFC 归一；`parse_json` 接受前导零（`"01"`）与 `"-0"`（严格 JSON 不允许，`value.rs:352-370`）；`normalize_text` 做 `\r\n|\r → \n`、去控制字符、trim（`schema.rs:100-117`），但 `dynamic_brief`/`static_brief` 入 canonical 前未做同款归一。均不影响本 crate 内部确定性，但跨实现 canonical 兼容前应补。

### 2.3 核心类型 — **PARTIAL（P1-2/P1-3 + P2-4）**
- `LlmTaskKind`/`NarrativeSource`（四值 `Template=0/Llm=1/Replay=2/TestFallback=3`，对齐 22 §8.5 与 24 章 `:149`）/`RejectCode`（13 值闭集，逐字对齐 24 章 `:266-270`）/`Reject{code, field}`/`ClampLayer`/`ClampedField`/`SubjectRef`/`Generation{world_id, epoch}`/`NarrativeMode{Off, Replay, Template, Live}`（默认 `Off`）/`ReplayPolicy{Strict, RecordIfMiss, Record, Template}` + `from_cli`（`strict|if-miss|off|template`，未知 `None`）均与 24 章/12 章 CLI 一致（`types.rs:95-126,128-197,246-277,618-686`）。
- `NarrativeProposal`（`types.rs:279-349`）：字段为 `schema_version/world_id/epoch/task/tick/subject_ref/payload/model/source`；24 章 §2.3 草案（`:228-242`）为 `…prompt_hash/recording_key/raw/body/warnings/source: ProposalSource`。实现是**最小可用子集**：缺 `prompt_hash`/`recording_key`/`raw`/`warnings`，`source` 复用 `NarrativeSource` 而非独立 `ProposalSource`；报告 §2.2 透明展示实现结构但未标记与草案差异（归入 P2-4）。
- **P1-2**：`NarrativeRecord`（`types.rs:351-376`）字段 = R0 `C-03/SAVE-21` 的 9 字段（`id/task/tick/locale/text/cited_fact_ids/prompt_hash/model/source`）+ **`proposal_ref: Hash32` + `facts_hash: Hash32`**；24 章 `:157` 明确“字段严格等于〔R0:C-03/SAVE-21〕（不加不减；扩展走 `NarrativeLog` 侧车）”，R0 `SAVE-21` 仅列 9 字段且列 `否`（不入 `world_hash`，入 `file_hash`）。`locale` 实现为 `String("zh-CN")`（`context.rs:354`）而非 24 章 `:163` 的 `LocaleId`（0=默认 zh-CN）。报告 §2.2 写明 `proposal_ref/facts_hash` 为“最小审计引用”，但 §10 open 未列为契约偏差。修法：把两字段移入独立 `NarrativeAudit`/侧车或 `NarrativeLog` 侧车，或提交 R0/24 契约变更草案并在报告与 `INBOX.md` 登记；`locale` 在 I4 编码前定稿为 `LocaleId` 或保留字符串并申明。
- **P1-3**：R0 `C-03/SAVE-22`（`CONTRACTS-R0.md:618`）与 24 章 `:306-314`/`:501-514` 的 `ExternalInput` 为 `{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body: canonical JSON bytes}`，且 `seq` 与 `Command` 共用命名空间；实现 `ExternalInput`（`types.rs:555-582`）字段为 `key/schema_version/task/tick/model/params/input_hash/output/latency_ms/ok`，是 24 章 §3.3 录制行 `llm.jsonl` 的简化（还缺 `task_name/world_id/prompt_hash/raw/parsed/provider/created_at`），**不是**段 22 记录：缺 `seq/kind/prompt_hash/body`。报告 §2.2/§6.2 把它称作“录制行 / 外部输入（存档段 22 的最小录制格式）”，§10-5 只说“序列化待 I4”，未披露字段集冲突。修法：拆为 `RecordingEntry`（录制行，`llm.jsonl`）与 `ExternalInput{seq,tick,kind,prompt_hash,body}`（段 22），`Recording` 存 `RecordingEntry`；或在 §10 列为待 R2 裁决的契约变更（R0 §4 Q10 已把 `ExternalInput` 双落点/体积口径列为待裁决，可顺势并入）。

### 2.4 `Adjudicator`、双层钳制、`effects_enabled`、引用/候选 — **PARTIAL（P2-5/6/7）**
- 纯函数、无 IO/随机/墙钟（`adjudicator.rs:86-414`）：`schema_version != 1 → SchemaInvalid`、`expected_generation` 不符 → `StaleGeneration`、解析层 `sanitize_payload` → 引擎层 `engine_clamp_payload` → 世界校验 → 记录构建；`Adjudicator::new` 默认 `effects_enabled=false`，`GatewayConfig::default()` 同样 false（`gateway.rs:78-95`）。
- 解析层逐项：`StoryExtend.text` 归一后 ≤280 截断记 `ClampLayer::Parse`、>8192 直接拒绝（`schema.rs:65-66,191-229`）；`ChronicleSummary.bullets` 3..=5、每条 `text ≤60`、`source_event_ids ≤3`（`schema.rs:328-360`）；`DiplomacyReply.reply ≤400`（`:362-366`）；`DiplomacyJudge` 必填 5 键、`agreement_type ∈ AGREEMENT_TYPES[6]` 否则 `EnumMismatch`、`summary ≤120`、`relation_delta [-10,20]`、`economy_delta [-82,123]`、`domestic_events ≤1`、`kind ∈ [unrest,boon,reform]`、`severity [1,3]`、`stability_impact [-10,10]`（`:368-455`）；`NameSuggest.name ≤40/reason ≤120/candidate_id u32`（`:457-476`）；`LoreRewrite.items 1..=10`、`id` 去重、`name ≤40/desc ≤260`、禁机制词（`攻击力/防御/加成/%/数值/系统`）`SchemaInvalid`（`:478-523`）。
- 通用规则：未知键 `SchemaInvalid("unknown_field")`、载荷出现 `effects_enabled` 键一律 `RejectCode::EffectsDisabled`（即使配置开启也拒绝；`schema.rs:178-189`，由 `adjudicator_rejects_effects_enabled_instruction_bit` 覆盖）。效果性变体 `agreement_reached=true || agreement_type!="none"`：默认 `EffectsDisabled("agreement_reached")`，开启也只产出 `NarrativeRecord`（无 `NarrativeCmd`，报告 §10-4 诚实；`adjudicator.rs:235-271`）；`reached` 与 `type!="none"` 不一致 → `EnumMismatch`。引用 ⊆ `context.fact_ids()`（`adjudicator.rs:154-226`，`StoryExtend.cited_fact_ids` 去重后 ⊆；`ChronicleSummary` 每条 `source_event_ids` ⊆ 且取并集去重截断 ≤4）；`NameSuggest.candidate_id`/`LoreRewrite.items[].id` 在候选集非空时须 ∈ 候选集（`:275-283,295-301`）。
- `effects_enabled` 默认关、`M-08-5`：**PASS**（默认 `GatewayConfig::default()`/`Adjudicator::new` 均 false；`with_effects_enabled(true)` 仅配置层；测试 `adjudicator_effects_disabled_rejects_agreement`、`adjudicator_rejects_effects_enabled_instruction_bit`、`adjudicator_effects_enabled_config_accepts_agreement_as_record_only` 覆盖）。
- **P2-7（引擎层钳制实际不可达）**：`adjudicate` 先经 `sanitize_payload`（已按同一 `RELATION_DELTA_MIN/MAX`、`ECONOMY_DELTA_MIN/MAX` 钳到合法区间，`schema.rs:394-407`），随后 `engine_clamp_payload` 用同一范围再钳（`adjudicator.rs:349-413`），故通过 `adjudicate` 永远不会触发 `ClampLayer::Engine`；测试 `adjudicator_clamps_relation_delta_double_layer`（`tests/narrative.rs:291-335`）只断言 Parse 层并直接调用 `engine_clamp` 辅助函数。蓝图要求的引擎层二次钳制是对 08 章关系 `[-100,100]`/经济不变量在**叠加时**再钳（24 章 `:563-564`），属 owner 系统/后续接线；建议报告 §3.2 明确“`adjudicate` 内 Engine 层结构性存在但当前范围同源、经公开路径不可触发；真实二次钳制待 08 接入”，避免把 `double_layer` 读成已实测双层触发。
- **P2-5（`LoreRewrite` 匹配）**：蓝图要求 `items[]` “与输入 chunk 等长、ID 精确匹配”（24 章 `:365`、§4.2 `:569`）；实现只做 1..=10 条、id 去重、候选非空时 `id ∈` 候选集（`adjudicator.rs:287-308`），未校验与输入 chunk 的等长/集合相等；候选集为空时任意 `id` 接受。报告 §3.1 如实写“候选集非空时每个 id 必须 ∈ 候选集”，但 §10 未标为与蓝图差异。修法：`NarrativeContext` 携带 `lore_chunk_ids`（或要求候选集必给），裁决层校验 `items.ids` 集合相等；补测试。
- **P2-6（`domestic_events` 必填/可选）**：24 章 §2.3/§3.1 任务表（`:364`）把 `domestic_events[]` 列在“必填字段”；实现缺省视为 `[]`（`schema.rs:409-445`，仅 `agreement_reached/agreement_type/summary/relation_delta/economy_delta` 必填；`tests/narrative.rs:338-366` 不带该键也接受）。报告 §3.1 写“可选”但未列 open；建议与蓝图对齐（必填）或登记 open。
- **P2-4（未实现且未列 open 的 24 章 MUST/类型）**：`AdjudicationResult`（`types.rs:495-503`）只有 `accepted: Vec<NarrativeRecord>`/`clamped_fields`/`rejects`；未产出 `feedback: Vec<RejectHint>`（≤3 回灌 `last_rejected`，`M-24-04`/24 章 `:249,555`；`NarrativeContext` 支持 `with_last_rejected` 但没有生成方）、无 `AdjudicatedAction::{AppendRecord,UpsertBrief,EnqueueCmd}`、无 `SanitizeWarning` 差分与 `accepted_source`；`NarrativeLog`（`types.rs:381-486`）无 `briefs: Vec<ChronicleBrief>`/`meta: NarrativeMeta`（24 章 `:197-213`）；全 crate 无 `migrate_narrative(vN→vN+1)`（`M-24-11`/24 章 §5.6）、无 prompt 渲染与双 System 隔离（`render_style`/`prompt_injection_isolation`，`M-24-06`）、无 `parse_with_repair`/LLM-T01 解析向量集、无 `Notice::QueueFull/EffectsDisabled`。报告 §10 仅覆盖 `NarrativeCmd`（op-4）、段 21/22（op-5）、调度（op-6）、provider（op-7）、CLI（op-8）、test_mode 粒度（op-9）、重试/熔断细节（op-10）、PolicyPropose/世界校验（op-11）、ReplayPolicy（op-12）；上述缺口应在 §10 显式列出（或补最小实现：`RejectHint`/feedback ≤3、`SanitizeWarning` 差分、`migrate_narrative` 桩+golden）。

### 2.5 模板、`StubNarrator`、`test_mode` — **PASS（附 P2-1/P2-3）**
- `TemplateNarrator`：10 种 `TemplateKind`（Battle/Birth/Death/Treaty/Founding/Disaster/Discovery/Harvest/Diplomacy/Default，≥8；`provider.rs:145-240`），每种独立骨架含 `{t}/{actors}/{place}/{key}` 占位；按最近事件 `kind` 选择，无事件 → `Default`（`:281-287`）；6 个任务模板输出齐全：`StoryExtend` 引用最近 ≤4 事件、`ChronicleSummary` 无事件补 3 条占位 bullet、`DiplomacyJudge` 安全默认 `reached=false/type="none"`、`NameSuggest` 候选首项或 `新邑{tick}`、`LoreRewrite` 候选项或 `id=0` 占位（`:323-468`）。确定性：无随机/墙钟，测试 `template_narrator_is_deterministic`、`template_narrator_covers_at_least_8_templates`、`template_fallback_passes_adjudicator_for_all_tasks`、`edge_empty_events_template_valid`。
- `StubNarrator`（`provider.rs:506-583`）：默认确定性模板渲染，`with_faults`/`push_fault`/`push_response`/`push_response_body`/`with_fixed`/`calls()`；测试 `stub_narrator_fault_injection_and_calls`。
- **P2-1（模板 fallback 完备性边界）**：`LoreRewrite` 模板把候选显示名直接嵌入 `desc`（`provider.rs:447-450`：`format!("据旧闻所载，{}乃此地遗存之物。", c.display)`）；`display` 来自玩家/Mod 数据，若含禁词（如 `系统`、`%`、`攻击力`），`sanitize_lore_rewrite` 会拒绝 `desc`（`schema.rs:512-515`），导致 `finish_template` 返回 `OutcomeStatus::Rejected` 且 `record=None`（`gateway.rs:667-680`），违反 `INV-24-05`“模板 fallback 完备”。修法：模板文案不得原样嵌入 `display`（或先过滤/替换禁词再截断），并补一条候选显示名含禁词的回归测试。
- **P2-3（`test_mode` 语义）**：24 章 §5.5 要求 `test_mode=true` 时“注入的 transport 调用计数必须为 0”，已注册任务走确定性 `test_fallback`。实现中 `generate_test_mode` 在注入 provider 存在时**会调用 provider**（`gateway.rs:716-721`），测试 `test_mode_full_flow_zero_network` 断言 `provider_calls==6`（`tests/narrative.rs:703-726`）；因本 crate 无真实网络 provider、注入的是 `StubNarrator`，crate 内仍零网络，且报告 §4 如实写“provider 正常时 source = TestFallback；provider 失败或输出被拒时落模板”。但若宿主在 `test_mode` 下注入真实 `Live` provider，网关不会拒绝/屏蔽。建议：`test_mode` 仅接受模板/桩（或在 `GatewayConfig`/构造期强制“test_mode 下 provider 不得调用/只能为 Stub”），或把该语义差异写入 §10 open；测试名可改 `test_mode_stub_flow` 并在注释说明与蓝图“transport 0 调用”的区别。

### 2.6 录制键、录制、`ReplayNarrator` — **PASS（附 open 已列）**
- 键公式（`recording.rs:98-108`，`hash.rs:65-105`）：`task_name ‖ schema_version ‖ schema_hash ‖ template_hash ‖ context_view ‖ model_id ‖ params`，7 域顺序与 24 章 §5.2 6 域 + LN-13 `schema_hash` 增补一致；`KeyBuilder` 对 tag 加 u16 LE 长度、对 value 加 u32 LE 长度、标签后 `0x1F` 分隔；`context_view` 为 canonical JSON（键升序、整数/十进制字符串、不含时间戳/延迟/运营计数）；`params` 默认 `temperature="0.0" / top_p="1.0" / max_tokens="300" / seed="0" / reasoning="off"`（`recording.rs:286-294`），`temperature` 等以字符串表示避免浮点文本（24 章 §5.2 `:623`）。`latency_ms`/`ok` 不进键（`tests/narrative.rs:994-1002` 断言不同 latency 同 key）。测试：`recording_key_is_deterministic`、`recording_key_changes_on_each_domain`（7 域逐一扰动）、`recording_key_canonical_context_is_stable_and_sensitive`、`recording_key_is_deterministic_and_domain_sensitive`（单测）。
- 报告 §6.1/§10-2/§10-3 **诚实列出**：`schema_hash` 域为 LN-13 建议、相对蓝图 6 域为增补待主进程/R2 裁决；`KeyBuilder` 值长度前缀为对字面公式的澄清（若与既有录制逐位兼容需改 `KeyBuilder::field`）；`digest32` 为 FNV-128+wyhash+mix64 占位（非 blake3，`hash.rs:25-42`），`prefixed_hex32` 沿用 `blake3:` 前缀仅为展示对齐——均已在 open 标注，**PASS**（主进程/R2 需裁决 schema_hash 域与值长度前缀，建议保留值长度前缀并在 R0 记录明确公式）。
- `Recording`（`recording.rs:145-214`）：插入顺序 `Vec<ExternalInput>` + `BTreeMap<Hash32, usize>`；重复 key first-wins 返回 `false`（测试 `recording_first_entry_wins_on_duplicate_key`）；`to_jsonl()` 每行一条 canonical JSON；无 `from_jsonl` 读取器（见 P2-9）。`build_external_input`（`:125-143`）以 `req`/`RawOutput` 生成录制行，`output=raw.canonical_text()`。
- `ReplayNarrator`（`recording.rs:216-282`）：按 key 查录制，命中且 `ok` → `parse_json(entry.output)` 还原 `RawOutput`，`raw.canonical_text()` 与录制 `output` 逐字节一致（`tests/narrative.rs:842-872` 断言）；key 缺失 → `Err(ReplayMiss)`；`ok=false` → `Err(Unavailable)`；解析失败 → `Err(InvalidOutput)`（`tests/narrative.rs:954-971` 覆盖 miss 与 ok=false）。记录 `output` 由 `canonical_text()` 产生故回放逐字节一致；若外部手工写入非规范 JSON，回放返回规范化后的文本（与“canonical text”契约一致，建议文档注明）。
- **回放 fail-closed**：网关 `Replay` 模式 miss 时 `Notices::ReplayMiss` + `FallbackReason::ReplayMiss` + 转模板，且即使挂了 provider 也 0 调用（`gateway.rs:806-894`；`tests/narrative.rs:874-929`、`replay_miss_for_other_context_does_not_cross` 覆盖跨上下文不串）。全部 **PASS**。

### 2.7 网关状态机（模式、超时/重试/熔断/预算）— **PARTIAL（P1-4 + P2-2/P2-3）**
- 模式路由（`gateway.rs:576-592`）：`Off`（默认）直接 `OutcomeStatus::Off`、0 调用；`Template` 只走模板、0 provider 调用（`gateway_template_mode_never_calls_provider`）；`Replay` 只查录制、0 provider 调用；`Live` 构造期要求 `live_configured=true` 且有 provider，否则 `Err(GatewayError::LiveNotConfigured)`（`gateway.rs:501-507`，`gateway_live_rejected_when_not_configured`）；`test_mode` 优先于 Replay/Template/Live（在 `Off` 之后）。`ReplayPolicy::from_cli` 映射 `strict→Replay`、`if-miss/off→Live`、`template→Template`（`types.rs:664-686`；报告 §10-12 说明 `RecordIfMiss`/`Record` 的追加录制行为由宿主完成）。
- 熔断器（`gateway.rs:115-238`）：`Closed` 连续失败 +1，达到 `failure_threshold`（默认 5）→ `Open{open_until: tick+cooldown_ticks(默认 600), budget:false}` 返回新打开；`is_open(tick)=tick<open_until`；`allow()` 冷却结束后放行半开探测；成功 `record_success()` 清零闭合；半开失败 `record_failure` 重开并 `trips+=1`；`open_auth` 立即打开（鉴权 401/403 不重试）；`open_budget` 设 `open_until=u64::MAX,budget=true` 直到 `reset_budget_window`；全部逻辑刻 `Tick`，无墙钟。测试 `breaker_threshold_and_half_open`、`circuit_breaker_opens_after_threshold_and_skips_provider`、`circuit_breaker_half_open_after_cooldown`、`unauthorized_opens_breaker_without_retry` 覆盖。
- 预算账本（`gateway.rs:240-327`）：默认 `max_calls=400`/`max_tokens=300_000`/`tokens_per_call=300`（与 24 章 §6.1/§6.6 一致）；`max_calls=0` 立即耗尽；`can_spend` 为 `calls_used<max_calls && tokens_used<max_tokens`；预算耗尽/熔断 OPEN 时先于 provider 检查、不扣额度、推恰一条 `Notice::BudgetExhausted`（`mark_notice_sent`）并返回 `Fallback(BudgetExhausted)`；`reset_budget_window` 清零用量/通知并解除预算熔断（`gateway.rs:568-573,900-925`；`budget_exhaustion_opens_breaker_and_emits_single_notice`、`budget_not_charged_while_breaker_open` 覆盖）。`Notice` 仅展示/审计、不写 `Fact`/不进 `world_hash`（`gateway.rs:329-372`，文档与报告 §5.4 一致；持久化侧车待 I4）。
- 重试矩阵（`gateway.rs:977-1157`）：`max_retries` 夹到 ≤3，默认 2；`Timeout` 至多 1 次重试（受 `max_retries` 约束，`timeout_retries_at_most_once` 断言 provider_calls=2）；`Unavailable`/`InvalidOutput` 重试 ≤ `max_retries`（`retry_limit_is_two` 断言 3 次调用）；`Unauthorized` 不重试、立即 `open_auth` + `Notice::KeyInvalid`；`ReplayMiss` 不重试 `Notice::ReplayMiss`；`TestModeUnsupported` 返回 `OutcomeStatus::TestModeUnsupported` 无记录；`LiveNotConfigured` 转模板；重试耗尽落模板（`OutcomeStatus::Fallback`，携带 `rejects`/`fallback_reason`）并记录 `provider_calls`/`retries`；`Unavailable` 耗尽记一次 `record_breaker_failure` 并推 `Notice::ProviderUnavailable{retries}`；`InvalidOutput` 耗尽推 `Notice::ParseFailedFinal`；`AdjudicatorRejected` 耗尽落模板携带 rejects（`gateway_rejected_output_falls_back_to_template`）。
- **P1-4（重试不扣预算）**：`gateway.rs:959-974` 只 `charge()` 一次，随后 `loop` 内每次 `calls`/`provider_calls` 自增但不 `charge()`；`budget.calls_used()` 只记 1 次/`generate`。与 24 章 §6.3（`charge(...)` 在任何 provider 调用前扣减；重试计入 `retry_count`；已发请求计费）不符，且让 `max_calls` 上限在重试风暴下放大至 `max_calls × (1+max_retries)`（默认 ×3），削弱六层阀门第 5 层。修法：在 `loop` 每次 `provider.propose` 前 `if !self.budget.charge() { ... 预算熔断/fallback }`（或按尝试次数先扣后调），`budget.calls_used` 反映真实尝试数；补测试“max_calls=2 + 两次 Unavailable → 第二次不发出/或用尽预算”。同步报告 §5.2 与 §10-10。
- **P2-2（裁决拒绝后重试当前提案）**：`gateway.rs:1006-1011` 对 `Adjudicator` 拒绝的同一提案/同一上下文继续重试至 `max_retries`（默认 3 次调用，`gateway_rejected_output_falls_back_to_template` 断言 3 次）。24 章 §6.3/§6.4 与 LN 失败矩阵明确“schema 过但值越界/枚举非法/候选外 ID → 拒绝整条，**不重试当前提案**；回灌 `last_rejected` 下一轮带 hint”。报告 §5.2 如实披露了该行为，但未列入 §10 open；建议要么改为不重试（直接 `Fallback(AdjudicatorRejected)` 携带 `rejects`）、要么在 open 里记录为有意设计并给出理由（例如与传输重试分离的“解析修复重试”口径）。
- **P2-3** 见 §2.5（`test_mode` 调用注入 provider）。

### 2.8 候选 ≤20 截断 / 事件史只读投影 / `NotHashed` 标记 / 零网络 — **PASS**
- 候选：`MAX_CANDIDATES=20` 硬上限，`CandidateSet::new` 截断并记录 `dropped`（`context.rs:13-14,230-249`），`page/total/kind` 表达分页；`Candidate{id: u32, display, hint_key}` 稳定 ID 与显示名分离；`contains(id)` 校验（测试 `candidate_cap_20_truncates_with_dropped_count`、`candidate_cap_is_twenty`）。注：蓝图 24 §4.3 强调“不得硬截断——按相关度/稳定键排序后分页”；本任务要求“候选 ≤20 截断”，实现按任务做硬截断且 `dropped` 不静默，建议在 §10 open 记该口径差异（归 P2-9）。
- 事件史只读投影：`NarrativeContext` 字段私有 + builder 强制截断——`recent_events` 保留最后 8 条（丢最旧）、`dynamic_brief` 取前 5 条且每条 ≤60 字符、`last_rejected` 取前 3 条、`candidates` ≤20；`EventView` 仅 `fact_id/kind/tick/actors/place/text_key/text_args/major`（`context.rs:334-476`，测试 `context_truncates_recent_events_to_8`、`context_truncates_events_and_brief`）；`canonical_value` 不含时间戳/主机名/路径/渲染帧/运营计数（`context.rs:478-510`），`input_hash()=digest32(canonical_bytes)`。
- `NotHashed<T>` + `not_hashed`（`types.rs:513-553`）：类型层标注不进 `world_hash`，`Deref`/`get`/`into_inner`，零大小（`size_of::<NotHashed<u8>>()==1`）；测试 `narrative_not_in_world_hash_marker`；`NarrativeLog` 文档/`content_hash` 注释强调仅用于回放等式/测试、不是 `world_hash`；段 21 侧车与 `file_hash` 接线在 §10-5 诚实列为待 I4。`lib.rs:25-26`/`types.rs:513-517` 与 24 章 `INV-24-01`/`M-08-2` 对齐。**PASS**。
- 零网络：`Cargo.toml` 仅 `wb_core`/`wb_api`/`wb_save` 路径依赖（无 dev-deps）；`cargo tree -p wb_narrative` 无第三方 crate；源码无 `std::net`/`TcpStream`/`UdpSocket`/`reqwest`/`hyper`/`tokio`/`ureq`/`curl`（`tests/narrative.rs:729-778` 静态扫描自测通过）；`src/` 无 `std::process`/socket/`http` 实现；`NarratorProvider` 仅 trait/测试桩。真实 provider 适配器未实现且 §10-7 诚实列 open。**PASS**。

---

## 3. 确定性（检查项 2）— **PASS（附 P2-10）**

- **无墙钟**：`grep SystemTime|Instant|thread|static` 在 `crates/wb_narrative/src/` 零命中；`Instant` 仅出现在 `examples/bench.rs:18` 用于计时报告；库内冷却/预算通知用逻辑刻 `Tick`（`gateway.rs:14` 注释、`:174,203,218,227`）。熔断/半开/预算重置全由 `Tick`/调用计数驱动。
- **无浮点**：库内无 `f32/f64`（`Value` 仅 `Int(i64)`，`value.rs:16-31`；参数为 `BTreeMap<String,String>` 十进制字符串，`recording.rs:286-294`）；`f64` 仅 `examples/bench.rs` 计时与中位数。
- **无 `HashMap` 顺序**：库内无 `HashMap`/`HashSet`，统一 `BTreeMap`/`BTreeSet`/`Vec`（`value.rs:13`、`types.rs:8`、`adjudicator.rs:13`、`recording.rs:21,149`）；`Value::object` 键自动排序；`Recording` 用 `Vec` 保插入序 + `BTreeMap<Hash32, usize>` 索引；候选集/事件保持调用方输入顺序。
- **录制→回放一致**：`recording.rs:261-275` 命中→`parse_json(output)`→`RawOutput::canonical_text()`；`tests/narrative.rs:842-872` 断言 `raw.canonical_text().as_bytes() == entry.output.as_bytes()` 且 `ReplayNarrator` 命中 `hits=1,misses=0`；网关回放 10k/bench 全命中断言（`examples/bench.rs:187,209`）。相同 seed 概念下本 crate 无随机源（无 `rand`/`thread_rng`）；模板/裁决/键均为纯函数。
- **两上下文隔离**：库内无全局可变状态（无 `static mut`/`thread_local`/`OnceLock`）；`NarrativeGateway` 持有独立 `config/provider/template/recording/breaker/budget/notices` 值（`gateway.rs:468-478`）；`NarrativeContext` 按值传入。测试 `concurrency_two_contexts_isolated`（`tests/narrative.rs:1661-1716`）与 `replay_miss_for_other_context_does_not_cross`（`:905-929`）验证两世界交错调用不串写。
- **单线程说明（P2-10）**：crate 设计为单线程同步状态机——`NarrativeGateway` 内 `provider: Option<Box<dyn NarratorProvider>>` 未加 `Send` bound（`gateway.rs:470`），无内部线程/通道/锁；`test_mode` 的 `CountingProvider` 用 `Arc<AtomicU32>` 仅为测试计数。故上述“并发隔离”测试为**同线程交错两个 gateway**，不是多线程并发；真实并发使用时每个世界/线程各持一个 gateway 或由宿主串行化/加锁。报告 §7 表与 §10-6 提到无调度线程但未明确“gateway 非 Send、单线程设计”，建议补一句。

---

## 4. 测试质量与安全（检查项 3）— **PARTIAL（P2-4/8/11/12）**

### 4.1 测试数量与门禁（PASS）
- `cargo test -p wb_narrative`：**24 个单元测试**（`src/` 内联：`value` 3、`hash` 2、`types` 2、`context` 2、`schema` 4、`adjudicator` 4、`provider` 3、`recording` 2、`gateway` 2 = 24）+ **52 个集成测试**（`tests/narrative.rs`）= **76**，与报告 §1/§7 完全一致；`cargo test --workspace` 退出码 0；`fmt --check`、`clippy --workspace --all-targets -- -D warnings` 均通过。
- 覆盖矩阵抽查（全部对应到实际测试）：正向（`adjudicator_accepts_valid_story_extend`、`recording_key_is_deterministic`、`replay_hits_recorded_output_byte_identical`、`template_narrator_is_deterministic`、`template_fallback_passes_adjudicator_for_all_tasks`）；反向（未知字段/缺必填/非法枚举/越界候选/引用非 ⊆/禁词/坏 schema_version/指令位 `effects_enabled`/不一致 `reached` 与 `type`/`gateway_live_rejected_when_not_configured`/`test_mode_unregistered_task_fails_closed`）；边界（空事件 `edge_empty_events_template_valid`、80→60 字符截断、300→280、9000 拒、控制字符归一、`chronicle_summary_bullets_bounds` 2/6 条拒、候选 33→20 `dropped=13`、事件 15→8）；安全（`adjudicator_rejects_effects_enabled_instruction_bit` 含开启配置仍拒、`test_mode_full_flow_zero_network`、`crate_has_no_network_dependencies`）；熔断/预算（`retry_limit_is_two`、`timeout_retries_at_most_once`、`unauthorized_opens_breaker_without_retry`、`circuit_breaker_opens_after_threshold_and_skips_provider`、`circuit_breaker_half_open_after_cooldown`、`budget_exhaustion_opens_breaker_and_emits_single_notice`、`budget_not_charged_while_breaker_open`）；确定性/回放/隔离（`recording_key_changes_on_each_domain`、`recording_key_canonical_context_is_stable_and_sensitive`、`replay_missing_key_falls_back_to_template_fail_closed`、`replay_miss_for_other_context_does_not_cross`、`recording_first_entry_wins_on_duplicate_key`、`concurrency_two_contexts_isolated`）；日志/不进哈希（`narrative_log_append_only_assigns_monotonic_ids`、`narrative_not_in_world_hash_marker`）。

### 4.2 安全与规范（PASS/PARTIAL）
- `#![forbid(unsafe_code)]`：`src/lib.rs:42` 与 `examples/bench.rs:15`；全 crate 无 `unsafe`。
- 零外部依赖：`Cargo.toml` 仅 3 个 workspace 路径依赖；`cargo tree -p wb_narrative` 无第三方 crate；`tests/narrative.rs:729-778` 扫描 `Cargo.toml` 与 `src/*.rs` 黑名单 token。
- **P2-8（panic 面）**：全库无 `unwrap()/panic!/unreachable!/todo!`；唯一 panic 点为 `hash::KeyBuilder::field` 的两个 `expect`（`hash.rs:84` `u16::try_from(tag.len()).expect("tag fits u16")`、`:88` `u32::try_from(value.len()).expect("value fits u32")`）——它是 `pub fn`，虽所有调用方用静态短标签不可能触发，但严格“无 panic 路径”要求下应改为 `Result`/`u32` tag 长度/`debug_assert`+饱和，并补边界单测。`Value::parse_json` 深度上限 32、切片均用 `get`/安全范围（`value.rs:290,344,400,440,449-505`），畸形输入返回 `ParseError` 不 panic（报告 §7 说明合理，UTF-8 入参本身就是 `&str`）。

### 4.3 `open` 诚实性 — **PARTIAL（P2-12）**
- 报告 §10（`docs/I3_WBNARRATIVE_REPORT.md:281-294`）12 项 open 中，**已诚实覆盖**：blake3 占位（op-1）、`schema_hash` 域与值长度前缀待裁决（op-2/3）、`NarrativeCmd` 未落地（op-4）、段 21/22 编解码待 I4（op-5）、调度线程/取消/mpsc 未含（op-6）、真实 provider 未实现（op-7）、CLI 未接（op-8）、`test_mode` 粒度（op-9）、重试/熔断细节（op-10：timeout 1 次、≤3、无退避、token 常量估算）、`PolicyPropose`/世界校验/`RejectCode` 保留项（op-11）、`ReplayPolicy` 映射（op-12）。报告 §8 明确基准数字为【开发机实测·本任务】量级参考（DR-06），§12 列出 `LlmTaskKind` 表/模板 open。
- **P2-12（未列 open 的偏差/缺口）**：§10 未提及 P1-1（判别值序）、P1-2（`NarrativeRecord` 额外字段/locale 类型）、P1-3（`ExternalInput` 字段集与 SAVE-22 不符）、P1-4（重试不扣预算）、P2-2（裁决拒绝重试当前提案）、P2-4（`feedback`/`RejectHint`≤3、`migrate_narrative`、`SanitizeWarning`、`ChronicleBrief`/`NarrativeMeta`、`NarrativeProposal`/`AdjudicationResult` 字段与 24 §2.3 草案差异、prompt 渲染/双 System 隔离/parse_with_repair）、P2-5（`LoreRewrite` chunk 等长匹配）、P2-6（`domestic_events` 可选）、P2-1（模板嵌入 display 被禁词拒）、P2-7（engine 钳制不可达）。建议合并前把这些并入 §10 或修复后注明。

### 4.4 测试缺口（P2-11）
- `test_mode` provider 失败→模板 `TestFallback`、`test_mode` 且 `provider=None` 未测；网关 `Replay` 下 `ok=false` 录制条目未测（仅 `ReplayNarrator` 直测）；`domestic_events` >1 拒绝未测；预算与重试交互（P1-4）无测试；`NarrativeLog` 归零/显式 ID 交错更细用例；`parse_json` 边界（前导零/`-0`/lone surrogate/深度 33）未测；模板候选显示名含禁词未测；`crate_has_no_network_dependencies` 只非递归扫 `src/*.rs` token 黑名单（未扫 `tests/`/`examples/`，黑名单不含 `socket`/`http`/`ureq` 以外的潜在封装），可加强为递归 + 依赖白名单。

---

## 5. 基准复核（检查项 4）— **PASS**

### 5.1 报告表与原始文件核对
| 基准 | run1 中位 | run2 中位 | run3 中位 | 报告“中位的中位” | 核对 |
|---|---:|---:|---:|---:|---|
| [1] Adjudicator 1k（µs） | 10031.20 | 10334.60 | 11521.90 | 10334.60 | `run1..3.txt` 逐字一致；`median(10031.20,10334.60,11521.90)=10334.60` ✓ |
| [2] 模板 1k（µs） | 1717.60 | 1741.40 | 2840.70 | 1741.40 | 逐字一致；中位 ✓ |
| [3] 录制键 1k（µs） | 14135.00 | 11505.70 | 16702.90 | 14135.00 | 逐字一致；中位 ✓ |
| [4] 回放 10k（ms） | 148.803 | 172.910 | 145.878 | 148.803 | 逐字一致；中位 ✓ |
| [4b] 网关回放 10k（ms） | 259.414 | 306.238 | 261.846 | 261.846 | 逐字一致；中位 ✓ |

- 单次耗时换算（报告 §8 末列）均正确：10334.60/1000=10.33 µs；1741.40/1000=1.74 µs；14135.00/1000=14.14 µs；148.803 ms/10000=14.88 µs；261.846 ms/10000=26.18 µs。
- 基准代码（`examples/bench.rs`）：`REPS=3`、`median3` 排序取 `[1]` 中位；计时仅用 `std::time::Instant` 且不入逻辑/哈希；`black_box` 防优化消除；回放/网关回放的录制与上下文在计时前构造（`:179,200-204`），计时仅覆盖 `replay.propose`/`gw.generate`；断言全命中（`:187,209`）。[4b]−[4]≈10.5 µs/条，与 [1] 的 ≈10.3 µs/条（裁决+记录）高度自洽；[3] 14.1 µs/键与 [4] 14.9 µs/条（键计算+查找+JSON 解析）差异合理（键计算占主导）。
- 口径与 caveat 诚实：报告 §8 说明 release、`wb_narrative` 未启 `overflow-checks`（`digest32` 占位比 blake3 快，替换后需复测）、无 IO/网络、数字仅作量级参考非验收阈值（DR-06），并保留 run3 波动解释与三次原始文件。**报告真实性 PASS。**

### 5.2 独立复跑（P2-14）
- 审校复跑 `cargo run --release -p wb_narrative --example bench`：`[1] 10666.10 µs（10.666 µs/提案）`、`[2] 2936.80 µs（2.937 µs/条）`、`[3] 12555.60 µs（12.556 µs/键）`、`[4] 162.098 ms（16.210 µs/条）`、`[4b] 312.396 ms（31.240 µs/条）`。与报告同量级；[2] 偏高（共享机后台负载，报告已披露 run3 同样偏高）、[3] 略低、[1]/[4]/[4b] 在 ±15–20% 内。基准方法合理；建议后续在 `results/run*.txt` 头部加日期/主机负载或备注“共享开发机”，避免把单次数值当验收阈值（当前报告已标 DR-06，可接受）。

---

## 6. 问题清单

| ID | 级别 | 位置（绝对路径） | 问题 | 修法 |
|---|---|---|---|---|
| P1-1 | P1 | `E:/新worldbox项目调查/game-worktrees/i3-wbnarrative/crates/wb_narrative/src/types.rs:20-36`；`E:/新worldbox项目调查/参考项目/从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:128-137` | `LlmTaskKind` 判别值 `NameSuggest=4, LoreRewrite=5` 与蓝图 24 章 §2.3 草案 `LoreRewrite=4, NameSuggest=5` 相反；`repr(u8)` + 未来 `NarrativeCmd.task:u16` 取该值，属契约/Wire 常量 | 改为 `LoreRewrite=4, NameSuggest=5`（或 `PolicyPropose=6` 预留），同步 `ALL`/测试/报告 §2.1；若坚持现状须列 open 并申请 R0/R2 裁决 |
| P1-2 | P1 | `.../crates/wb_narrative/src/types.rs:351-376`；`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md:617`（`C-03/SAVE-21`）；24 章 `:157` | `NarrativeRecord` 多出 `proposal_ref`/`facts_hash` 两字段（超出 R0 SAVE-21 九字段“不加不减”）；`locale: String` 而非 `LocaleId`；报告 §10 未列契约偏差 | 两字段移入 `NarrativeAudit`/段 21 侧车或 `NarrativeLog` 侧车；或提交 R0/24 变更并登记 `INBOX.md`；`locale` 在 I4 编码前定稿 |
| P1-3 | P1 | `.../crates/wb_narrative/src/types.rs:555-582`；`.../src/recording.rs:125-143,145-214`；R0 `CONTRACTS-R0.md:618`（`C-03/SAVE-22`）；24 章 `:306-314,501-514` | `ExternalInput` 字段集是录制行 `llm.jsonl` 形态（`key/schema_version/task/tick/model/params/input_hash/output/latency_ms/ok`），非 R0 SAVE-22 `{seq,tick,kind,prompt_hash,body}`；缺 `seq/kind/prompt_hash/body`；报告 §10-5 未披露字段冲突 | 拆 `RecordingEntry`（录制行）与 `ExternalInput{seq,tick,kind,prompt_hash,body}`（段 22，`seq` 与 `Command` 共用）；或在报告 §10 + INBOX 登记为待 R2/R0 裁决（R0 §4 Q10 已含 ExternalInput 双落点） |
| P1-4 | P1 | `.../crates/wb_narrative/src/gateway.rs:959-974,977-1157`；`docs/I3_WBNARRATIVE_REPORT.md:163,292`；24 章 `:703`、§6.3 | 预算在进入重试循环前只 `charge()` 一次，重试（Unavailable/InvalidOutput/裁决拒绝，至多 2 次）不扣 `calls_used`/`tokens_used`；`max_calls=400` 可放大到 ≤1200 次 provider 调用，违“任何 provider 调用前扣减/重试计费”，弱化 OWASP LLM06 预算阀门 | 重试循环内每次调用 provider 前 `charge()`；预算不足则 `open_budget`/`Fallback(BudgetExhausted)` 不调用；补重试与预算交互测试；更新报告 §5.2/§10-10 |
| P2-1 | P2 | `.../src/provider.rs:447-450`；`.../src/schema.rs:508-515`；`.../src/gateway.rs:649-682` | `LoreRewrite` 模板把候选 `display` 嵌入 `desc`；若显示名含禁词（`系统`/`%`/`攻击力` 等），模板自身被裁决器拒绝 → `OutcomeStatus::Rejected`、`record=None`，破坏模板 fallback 完备性（`INV-24-05`） | 模板文案不直接嵌入 `display`，或先过滤/替换禁词并截断；补“候选显示名含禁词”回归测试 |
| P2-2 | P2 | `.../src/gateway.rs:993-1025`；24 章 `:555,723-725`；`ext-research-llm-narrative-local.md:250-251` | 裁决器拒绝后对同一提案重试至 `max_retries`（默认 3 次调用），而蓝图/LN 失败矩阵要求“schema 过但越界/枚举非法/候选外 → 不重试当前提案，回灌 `last_rejected`”；报告 §5.2 披露行为但未列 open | 改为直接 `Fallback(AdjudicatorRejected)` 不重试（解析修复重试另设口径）；或列 §10 open 说明理由与与蓝图差异 |
| P2-3 | P2 | `.../src/gateway.rs:684-778`（`:716-721`）；`tests/narrative.rs:703-726`；24 章 §5.5 `:648-652` | `test_mode=true` 仍调用注入 provider（测试断言 `provider_calls=6`）；蓝图要求“注入的 transport 调用计数必须为 0”，零网络仅因当前注入 `StubNarrator`；若宿主注入真实 provider 不会被拒 | `test_mode` 只走模板/桩或构造期拒绝非桩 provider；或明确文档化并列入 open；测试名/注释说明与蓝图口径差异 |
| P2-4 | P2 | `.../src/types.rs:279-349,381-486,494-511`；`.../src/adjudicator.rs:121-334`；报告 §10 | 未实现且未列 open 的 24 章 MUST/类型：`AdjudicationResult.feedback`/`RejectHint` ≤3 回灌（M-24-04）、`migrate_narrative`（M-24-11）、`SanitizeWarning` 差分/`accepted_source`/`AdjudicatedAction`、`ChronicleBrief`/`NarrativeMeta`（段 21 侧车类型）、prompt 渲染与双 System 隔离（M-24-06）、`parse_with_repair`/LLM-T01；`NarrativeProposal`/`AdjudicationResult` 字段与 24 §2.3 草案不同（无 `raw/prompt_hash/recording_key/warnings/feedback/rejected` 命名差异） | 在 §10 逐项列为 open；或补最小实现（`RejectHint`/feedback ≤3、`SanitizeWarning` 最小差分、`migrate_narrative` 恒等桩 + golden、`ChronicleBrief`/`NarrativeMeta` 类型） |
| P2-5 | P2 | `.../src/adjudicator.rs:287-308`；`.../src/schema.rs:478-523`；24 章 `:365,569` | `LoreRewrite` 未做“与输入 chunk 等长、ID 精确匹配”；仅 `items 1..=10`、id 去重、候选集非空时 `id ∈` 候选集，候选集空时任意 id 通过；报告未列与蓝图差异 | `NarrativeContext` 增加输入 chunk IDs 集合（或强制候选集），裁决层校验集合相等/等长；补测试；或列 open |
| P2-6 | P2 | `.../src/schema.rs:409-445`；24 章 `:364`；报告 §3.1 | `DiplomacyJudge.domestic_events` 解析层按可选处理（缺省 `[]`），蓝图任务表列在必填字段；报告 §3.1 写可选但未列 open | 改为必填或登记 open/与 24 章 owner 对齐后改表 |
| P2-7 | P2 | `.../src/adjudicator.rs:139-151,349-413`；`tests/narrative.rs:291-335`；24 章 `:559-570` | 引擎层 `engine_clamp` 与解析层同范围且在其后，经 `adjudicate` 不可达 `ClampLayer::Engine`；`double_layer` 测试只直调辅助函数；报告 §3.2 措辞未澄清；蓝图真实二次钳制是 08 章关系/经济边界 | 报告明确“Engine 层结构性存在但当前不可触发，08 边界二次钳制待 owner 系统接入”；可加 `#[cfg(test)]` 注入非法 payload 的路径测试或保留现状并注释 |
| P2-8 | P2 | `.../src/hash.rs:83-92` | `KeyBuilder::field` 两个 `expect`（tag > u16::MAX / value > u32::MAX）为公开 API panic 面；其余库代码无 panic/数组越界/解析器深度受限 | 改 `field` 返回 `Result` 或 tag 用 `u32` 长度/安全截断；补边界测试；报告 §4/§10 说明 |
| P2-9 | P2 | `.../src/schema.rs:100-117`；`.../src/context.rs:378-387,235-249`；`.../src/recording.rs:204-213`；`.../src/value.rs:352-370`；24 章 `:575,623` | 规范化差异：无 NFC；`dynamic_brief` 保留前 5、丢弃最新（蓝图截断丢最旧）；候选硬截断（本任务要求 ≤20 截断但蓝图 §4.3 要求排序分页不硬截断，应记 open）；`Recording` 仅 `to_jsonl` 无 `from_jsonl` 读取器；`parse_json` 接受前导零/`-0` | 补 NFC（或文档声明 v1 不含 NFC）；`dynamic_brief` 改保留最后 5 或说明；`Recording::from_jsonl`；`parse_json` 严格整数语法；报告 open 记差异 |
| P2-10 | P2 | `.../src/gateway.rs:468-478`；`tests/narrative.rs:1661-1716`；报告 §7/§10-6 | crate 按设计单线程（`NarrativeGateway` 含 `Box<dyn NarratorProvider>` 无 `Send`，无内部线程/锁/全局态）；`concurrency_two_contexts_isolated` 为同线程两 gateway 交错，非真实多线程并发；报告未明说单线程约束 | 报告 §7/§10 注明单线程设计、gateway 非 `Send`、每世界/线程独立 gateway 或宿主串行；测试注释同步 |
| P2-11 | P2 | `tests/narrative.rs:703-726,729-778,1661-1716` 等；报告 §7 | 测试缺口：`test_mode` provider 失败→TestFallback/无 provider；网关 Replay `ok=false`；`domestic_events >1`；预算-重试交互；`parse_json` 前导零/`-0`/lone surrogate/深度 33；模板 display 禁词；网络扫描非递归且仅 token 黑名单（未扫 tests/examples） | 按上述补测试；网络扫描递归化并检查依赖表/关键字（`socket`/`http`/`ureq` 等） |
| P2-12 | P2 | `docs/I3_WBNARRATIVE_REPORT.md:281-294` 等 | 报告 open 未列 P1-1/2/3/4 与 P2-1/2/4/5/6/7 的偏差/缺口；§6.2 把 `ExternalInput` 称作录制行/段 22 最小格式未做 R0 逐字段对照 | 按本表更新 §10 open 与 §2.2/§6.2；能修的（P1-1/P1-4）直接修，其余列 open/INBOX |
| P2-13 | P2 | `.../src/types.rs:361`；`.../src/schema.rs:67,389`；`.../src/context.rs:354` | 小项：`locale: String("zh-CN")` vs `LocaleId`；`sanitize_diplomacy_judge` 注释“小写规范化”但未做大小写归一（`"Trade"` 会 `EnumMismatch`）；`NarrativeLog` 无 `briefs/meta` 侧车 | I4 前定稿 `locale` 类型；`agreement_type` 明确大小写策略（蓝图枚举小写，建议拒绝非小写或归一后校验并在报告注明）；侧车类型随 I4 补 |
| P2-14 | P2 | `.../examples/bench.rs:1-13,214-280`；`.../results/run1..3.txt`；报告 §8 | 基准口径：复跑同量级但共享机波动明显（[2] 2.94 vs 报告 1.74 µs、[4b] 312 vs 261.8 ms）；`results` 未记日期/负载；[4]/[4b] 固定 `StoryExtend` 场景（模板覆盖 6 任务） | 保留 3 次中位并注明共享开发机/日期/负载；报告已标 DR-06 可接受；可选补 6 任务混合的网关回放基准 |

---

## 7. 合并建议

1. **可合并（PASS）**：无冲突文件、`merge-tree` 干净；`main` 未触碰 `crates/wb_narrative/**` 与 `wb_api`/`wb_core`；零新增依赖/无锁冲突。合并顺序：直接 `--no-ff` 合并本分支到 `main`（或先 `git merge main` 进分支验证），之后全量 `fmt/clippy/test --workspace` 并复跑 bench。
2. **合并前或紧随补丁（≤半天）**：
   - P1-1：交换 `NameSuggest`/`LoreRewrite` 判别值（`types.rs:33-35`），同步 `ALL` 与报告 §2.1/§12。
   - P1-4：重试循环内逐次 `budget.charge()`（`gateway.rs:983-1157`），补重试-预算测试，更新 §5.2/§10-10。
   - P1-2/P1-3：要么把 `proposal_ref`/`facts_hash` 移入审计/侧车、拆 `RecordingEntry` 与 R0 SAVE-22 `ExternalInput{seq,tick,kind,prompt_hash,body}`；要么在 `docs/I3_WBNARRATIVE_REPORT.md` §10 与 `INBOX.md` 登记为 R0/24 契约变更待 R2/R0 裁决（推荐后者与 I4 同步，避免阻塞本分支）。
   - 报告 §10 补 P2-1/2/4/5/6/7/12 的 open 项；顺手修 P2-1（模板不嵌入 display）、P2-8（KeyBuilder 去 expect）成本极低。
3. **合并后跟进**：① 用 `main` 已落盘的 `wb_save::blake3::hash`（或待 `wb_core::hash::Digest32`）替换 `hash::digest32` 占位并重录金样/复测基准（P1 之后、I4 存档前必须完成，否则录制键/world 存档哈希不可互认）；② R2 裁决 `schema_hash` 域 + 值长度前缀（建议保留值长度前缀并在 R0 明确公式）；③ I4 `wb_save` 段 21/22 与 I6 `wb_headless` CLI 接线时统一 `NarrativeRecord`/`ExternalInput` 字段、`NarrativeLog.briefs/meta`、`Result::feedback` 与 `last_rejected`；④ I-02/I-03 或后续任务补 prompt 渲染/双 System 隔离、`parse_with_repair`、`migrate_narrative`、`NarrativeCmd` 白名单与 08 引擎层二次钳制接口。

---

## 8. 复核命令与结果（本机实跑）

```text
cwd = E:/新worldbox项目调查/game-worktrees/i3-wbnarrative
CARGO_TARGET_DIR = E:\rust\target-review-wbnarr
cargo fmt --check                                              -> exit 0
cargo clippy --workspace --all-targets -- -D warnings          -> exit 0 (0 warnings)
cargo test --workspace                                         -> exit 0
cargo test -p wb_narrative                                     -> 24 passed + 52 passed = 76, 0 failed
cargo tree -p wb_narrative --offline                           -> wb_api/wb_core/wb_save(+wb_data) only, no third-party
cargo run --release -p wb_narrative --example bench            -> exit 0:
  [1] 10666.10 µs/1k (10.666 µs/提案)
  [2]  2936.80 µs/1k (2.937 µs/条)
  [3] 12555.60 µs/1k (12.556 µs/键)
  [4]   162.098 ms/10k (16.210 µs/条)
  [4b]  312.396 ms/10k (31.240 µs/条)
git status --short                                             -> (empty)
```

**最严重项**：**P1-4**（重试不扣预算，`max_calls` 可被放大 3×，直接削弱预算熔断阀门）+ **P1-2/P1-3**（`NarrativeRecord`/`ExternalInput` 与 R0 SAVE-21/22 字段不一致，影响 I4 存档与回放等式）+ **P1-1**（任务判别值与 24 章 §2.3 草案相反）。建议“修 P1-1/P1-4 + 登记/迁出 P1-2/P1-3 + 报告 §10 补 open”后合并；本分支本身无 P0 与结构性缺陷，基础件质量良好。
