# I6 实现审校报告：`i6-story`（`wb_sim::story`）

> 审校对象：`E:/新worldbox项目调查/game-worktrees/i6-story`，分支 `feat/i6-story`，commit `f138702`（`impl(I6): wb_sim::story HistoryEvent log, chronicle tiers/trim, observer projection, importance, StoryPattern sifting + benches`），基于 `main b210788`。diff：14 文件 / +12,251 行（`crates/wb_sim/src/story/**` 9 个 .rs、`crates/wb_sim/src/lib.rs` +2 行、`results/story_run1..3.txt`、`docs/I6_STORY_REPORT.md`）。
> 审校方式：只读审查全部 story 源码（mod/event/causal/chronicle/observer/importance/sift/bench，tests 抽查与全量测试名清点）、`docs/I6_STORY_REPORT.md`、`results/story_run1..3.txt`；对照蓝图 R1 `从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md` + `.fusion-notes.md`（FN-22）、`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（SYS-0080/0081/0082/0083/0089、SAVE-14、BUD-EVT）、game main 的 `crates/wb_sim`。未修改任何 game 文件、未做 git 写、未访问 `repos/`。
> 复核环境：`CARGO_TARGET_DIR='E:\rust\target-review-story'`，Rust 1.100.1；日志 `game-worktrees/review-story-{fmt,clippy,test}.log`。

---

## 0. 总体结论

**结论：有条件通过（Conditional Pass）——可合并，但建议合入前（或紧随其后）闭合 3 项 P1；P0 × 0，P1 × 3，P2 × 12。**

`wb_sim::story` 三层模型（`EventLog` 事实层 → `ChronicleIndex` 索引层 → `ObserverView`/`Sift` 派生层）真实落地、结构清晰、确定性纪律好（纯整数 / `BTreeMap` / 排序 `Vec`，无 `unsafe`、无第三方依赖、非测试代码无 `unwrap/expect/panic`、无浮点/`HashMap`/墙钟），12 条故事模式与 58 个测试覆盖正/反/边界，基准数字与 results 文件逐项吻合且对 100k 裁剪超 2 ms 如实披露。**主要偏差**：
1. `promotion_tier` 对非重要类 `importance >= 70` 返回 `Important`，而 22 章 §3.3/§5.1 规定默认 `Permanent`（测试固化了该偏差）；
2. `EventLog::append_event` 提交期不校验 `cause.tick <= tick`（仅 `validate_causes` 审计），违反 §1.2/§2.1 提交期不变量；
3. `EventKind::WorldEvent` 映射到 `MythDeity`，应为 `WorldCreation`（§1.4 #27 / FN-22 §2 #26），连带 `world=true` 与默认重要性偏斜。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 结构 / 纪律（模块、零依赖、forbid unsafe、文档） | 8.5 | 8 模块职责清晰；内联 doc 与报告详尽；无 panic 路径。 |
| 事实层 `HistoryEvent`/`EventLog`/32 类/因果 | 7.5 | 32 类齐全、facts/narrative 分离单测扎实；payload 池/`cause_ids`/blake3 未做（open 已认）；WorldEvent 映射错、提交期 cause tick 未校验。 |
| 编年史（tier/晋升/十年裁剪/索引/归档/重建） | 7.5 | 阈值、桶、600/2000 软上限、引用保护、归档、查询等价、重建等价全有测试；70→tier 偏差；缺 `calendar` 字段；100k 未裁剪 31–39 ms 超 2 ms 目标（如实）。 |
| ObserverView（1 跳 90/70、读取改写、不复制） | 8.5 | 3686/2867 精确；自有优先/去重/排序正确；`PERMILLE` 命名单位错；Household/Settlement/Realm/Faith 为占位（open 已认）。 |
| Importance / Salience / 准入去重 | 8.0 | 公式、窗口、阈值 2458、top20/年、冷却 8000、Jaccard 80%（与 FN-22 §5.1 一致）均有边界测试；默认 12 模式总计均 clamp 4096 → 阈值/top20 对默认模式退化。 |
| StoryPattern DSL / 12 模式 / StoryCard | 7.5 | 12/12 正反边界命中、模板无残留、变体走 `STORY_SIFT` 流；DSL 简化（Aggregate.role、house_fall 顺序/聚合角色、缺 has_tag 等）；`validate_pattern` 漏“可选子句首绑新变量”检查。 |
| 集成 / 确定性 / 基准 / 报告诚实度 | 7.5 | `tick_story` 原型胶水、`stream` 确定性、双实例 10k 全等 全过；未接 Scheduler/时间轮/16C（open 未列）；bench `kept` 打印失真；open 大部分诚实但漏列 P1-1/P1-3 等。 |
| 可合并性 | 8.5 | 仅 `crates/wb_sim/src/lib.rs` 两处 union 冲突；`wb_core`/`wb_api`/`wb_sim/Cargo.toml` 自 b210788 未变。 |

---

## 1. 检查项逐项结论

| # | 检查项 | 结论 | 关键证据 |
|---:|---|---|---|
| 1 | 目录结构 8 模块（EventLog/因果预约/Chronicle/Observer/Importance/Sift/tick_story/bench） | **PASS** | `story/{mod,event,causal,chronicle,observer,importance,sift}.rs` + `tests.rs` + `bench.rs`（共 9 个 .rs；报告写“8 模块”未计 tests） |
| 2 | `HistoryEvent` 字段 / `EventCategory` 32 类 / facts 与 narrative 分离 | **PARTIAL** | 32 类名与顺序=22 章 §1.4 ✓（`event.rs:184-411`）；`facts_hash` 排除 `narrative_ref`/`text_key` 有单测（`tests.rs:221`）；缺 `payload_ref`/`cause_ids`/TagId 池/blake3 128-bit（open #4）；**WorldEvent→MythDeity 错**（`event.rs:1103`，应 `WorldCreation`）；`DisasterSurvived` 等映射歧义（§2.2） |
| 3 | `schedule_event` 不变式 SCH-01…07 | **PARTIAL** | 全序键 `(due_tick, category, serial)`、历史拒绝、20,000t 期限、SCH-04 来源、SCH-05 因果回指、SCH-07 取消+幽灵丢弃均有测试（`causal.rs:99-240`、`tests.rs:635-780,4445-4507`）；SCH-02（16C 存档/时间轮重建）未实现且 open 未列；`StoryScheduler` 独立于 `TimingWheel`；提交期 `cause.tick<=tick` 缺失（P1-2） |
| 4 | Chronicle 分层与十年裁剪阈值 | **PARTIAL** | 五级 scope、三级 tier、100y 全留/5y/20y 桶、600/2000、引用保护、归档、查询等价、重建等价 ✓（`chronicle.rs:688-853`；`tests.rs:1037-1625`）；**晋升 70→Important 偏离 §3.3 默认 Permanent**（P1-1）；缺 `calendar` 字段（P2-1） |
| 5 | ObserverView 1 跳权重（90/70） | **PASS** | `Kin90=3686`、`Mentor70=2867`、`Self=4096`、`importance>=40` 1 跳、读取改写“你得知”、自有优先、不复制事件（`observer.rs:18-40,244-278,456-517`；`tests.rs:1626-1810`）；命名 `PERMILLE` 实为百分比（P2-7）；四类非人观察者占位（open #6） |
| 6 | Importance 0–100 / salience_q12 / top20 / 去重 | **PASS** | 公式分量、`rarity_bonus`/`repetition_penalty`/`spread_bonus`、`SalienceDef::total` clamp、`mul_q12`、2457/2458 边界、21→top20、冷却 7999/8000、重叠 Jaccard 80%（`importance.rs`、`sift.rs:1571-1655`、`tests.rs:1811-2002,4051-4210`）；默认 12 模式 salience 均 clamp 4096 → 阈值/top20 退化（P2-8） |
| 7 | `StoryPattern` DSL 12 模式与 `StoryCard` | **PARTIAL** | 12/12 名称/窗口/冷却/salience 基准/text_key/variants 与 §6.6 一致（`sift.rs:725-942`）；每条正/反/边界测试；模板变体与 `STORY_SIFT` 流确定；但 Aggregate 用 `role` 而非 `of: VarName`、`house_fall` 顺序/聚合角色偏差、`validate_pattern` 漏检查（P2-3/P2-4） |
| 8 | `tick_story` 胶水 | **PASS** | 到期提交/幽灵丢弃/重要性公式/晋升/周期环境预约/4000t 裁剪/观察重建/`SiftState::step`（`mod.rs:443-554`）；未接 `Scheduler`/阶段 8/时间轮（P2-6）；`ambient_period_ticks` 与固定 100 周期不一致（P2-11）；`EVENT` 流原型用法与 §9.6 不同（P2-11） |
| 9 | `stream(seed, SystemId::EVENT/CHRONICLE/STORY_SIFT…)` | **PASS** | `chronicle_variant=stream(seed, CHRONICLE, event_id, 0, SALT_CHRONICLE_VARIANT)%n`、`story_variant=stream(seed, STORY_SIFT, thread_id, 0, SALT_STORY_VARIANT)%n`、周期事件 `stream(seed, EVENT, season, tick, SALT_EVENT_PERIODIC)`；与 `wb_core::stream` 逐位一致测试（`tests.rs:4550-4584`） |
| 10 | 双实例 10k tick 一致 | **PASS** | `story_state_double_instance_10k_hash_equal`（`tests.rs:4587-4621`）双跑指纹/账本/编年史/卡片/预约表全等、异种子不同；范围限于原型周期事件（open #8 诚实） |
| 11 | 58 测试质量 | **PASS** | 58 个 `#[test]` 全过（与 `grep -c` 一致）；12 模式各含正/反/边界、阈值/冷却/重叠/裁剪/归档/重建/只读哈希；弱点：`tick_story_ambient_and_scheduler_followup` 后果断言为 `if let` 条件式（P2-9）；报告分组计数小误（P2-12） |
| 12 | 基准复核 | **PARTIAL** | 报告表 2 位数字与 `results/story_run1..3.txt` 逐项吻合（append 5006.5/5286.3/5679.4 µs→~0.5–0.57 µs/条；compact 2k 0.601/0.885/0.740 ms；100k 39.370/30.908/36.797 ms；sift 1k×8 224.6/290.4/166.9 µs；×12 262.6/284.7/198.9 µs）；3×中位法合理；100k 超 2 ms 如实；`kept` 打印失真与 fixture 构成（P2-5） |
| 13 | `#![forbid(unsafe_code)]`、零外部依赖、无 panic | **PASS** | `lib.rs:34`、`story/mod.rs:35`；`wb_sim/Cargo.toml` 仅 workspace 路径依赖；非测试代码 0 个 `unwrap/expect/panic/unreachable/todo`（`Bindings` 索引有 `len<MAX_VARS` 守卫）；无 `HashMap/HashSet/Instant/f32/f64/std::fs/std::net` |
| 14 | 报告 open 诚实 | **PARTIAL** | 已认：全量重筛非 partial、无动态 rarity、exodus 同主体、blood_feud Killer 建模、无 RON 解析、模板内嵌、actors 4 槽/args 内联/无 payload 池/无 blake3/无 ColdFold、100k 裁剪超 2 ms、S0–S4 未运行、count_kind 线性、Household 等占位、parent_id 调用方给。未认：P1-1 晋升 70 偏差、P1-3 WorldEvent 映射、P2-1 calendar、P2-3 聚合/顺序、P2-4 validate 漏检、P2-5 bench kept、P2-6 Scheduler/16C 未接（P2 清单见 §4） |
| 15 | 可合并性（基于 b210788 vs main） | **PASS（有小冲突）** | 见 §5：仅 `crates/wb_sim/src/lib.rs` 两处 union 冲突；main 现 `e557e4f`（任务书写的 `68ad7c2` 已过时，之后又合入 `feat/i6-life`） |

---

## 2. 22 章 / R0 v0.3.1 对照细则

### 2.1 事实层（22 章 §1；R0 `EVENT 0x0080`/`FACT_ARCHIVE 0x0081`/SAVE-14）

- **`HistoryEvent`**（`event.rs:1586-1620`）：`event_id/tick/kind/category/actors[Option<ActorRef>;4]+actor_len/place/cause_event_id/importance/flags/tags/facts_hash(u64)/narrative_ref:Option<u32>/text_key:u32/args:[i32;4]+arg_len`。对照 22 章 §1.2：`actors` 固定 4 槽= `SmallVec<ActorRef,4>` ✓；`category` 追加时强制 `kind.category()`（`event.rs:2019`）✓；`importance` 经 `with_importance` 钳制 0..=100 ✓。缺 `payload_ref`/payload 池（`cause_ids` 多证据、`data/amounts`）、`tags` 的 `TagId` 池、`facts_hash:[u8;16]` blake3（现为 64-bit `StateHasher`）；`text_key` 不入 `facts_hash` 也不入 `log_hash`（22 章 §10.3 将 `text_key` 列入 `world_hash` 覆盖）。open #4 已认大部分。
- **`EventCategory` 32 类**（`event.rs:184-411`）：0–31 名称、顺序、`as_str`、`from_u8`、`base_importance()≤60` 与 22 章 §1.4 表逐一一致 ✓；`EventKind` 144 变体（含 7 个折叠项）每个恰映射 1 类、`ALL[32]` 每类至少 1 个 kind 有测试（`tests.rs:179-220`）。
- **`facts_hash`/叙事分离**（`event.rs:1799-1834`）：吸收 `event_id/tick/kind/category/actors/place/cause/importance/flags/tags/args`；不吸收 `narrative_ref` 与 `text_key`；`tests.rs:221-251` 验证叙事引用/模板键变化不改 `facts_hash`、事实字段变化会改。✓
- **入账门槛**（`event.rs:1976-1995`）：`FACT && !folded && (importance>=20 || structural || FORCE_LOG)`，被拒不耗号 ✓（`tests.rs:143-176`）。注意公共 `append_event` 本身不校验门槛（`EventLog::append_checked` 才是带门槛入口；`append_event` 可直接写入 folded/低重要性事件，P2-13）。
- **分段与全序**：`DEFAULT_SEGMENT_CAPACITY=1<<20`、`SEGMENT_SHIFT=20` 对齐 §1.2 `seg=event_id>>20`；`by_tick` 维护 `(tick,event_id)` 稳定序（乱序 tick 二分插入）；`rebuild_indexes()` 幂等重算状态链哈希 ✓（`tests.rs:353-406`）。
- **因果**（`causal.rs`）：`caused_by/led_to/ancestors/cause_chain/consequences/cause_tree(QueryBudget 256)/validate_causes/is_caused_by/causes_of` 齐全；`cause_tree` BFS + 预算截断 + `(depth,event_id)` 排序 ✓（`tests.rs:523-634`）。

### 2.2 映射偏差（EventKind → EventCategory）

逐项核对 22 章 §1.4 与 FN-22 §2/§4：
- **`EventKind::WorldEvent => EventCategory::MythDeity`**（`event.rs:1103`）——两份规格均归 `WorldCreation`（主表 #27、FN §2 #26）。连带 `default_importance(WorldEvent)` 落 MythDeity 基准 60，`promote_event` 的 `category==WorldCreation → world=true`（`chronicle.rs:560-562`）对其失效。**P1-3**。
- `DisasterSurvived => DisasterBiotic`（`event.rs:1141`）：FN-22 §4 归 `DisasterNatural`（主表未列）；**P2-2**。
- 规格自身两表冲突、实现跟 FN-22 §4 的项：`Usurped→PoliticsRealm`（主表 #23 PoliticsRebel）、`TabooBroken→CultureEvent`（主表 #29 SocialConflict）、`Routed→LifeHealth`（主表 #20 WarBattle）；**P2-2**（建议登记口径）。
- 折叠项：`Meal/Birthday→LifeSocial`、`SeasonLabor/Deliver/LifeEventBlocked/Decision/FxEvent→Custom`（FN RON 样例 `SeasonLabor→LifeWork`、`Deliver→LifeMove`）；因折叠项不进账本，仅 `by_category` 直接写入时可见，**P2-2 附注**。

### 2.3 因果与预约（22 章 §2.3；SCH-01…07）

- `StoryScheduler`（`causal.rs:97-240`）：`BTreeMap<(due_tick, category, serial)>`；`schedule_event(now,due_tick,kind,actors,cause)` 任务书签名 ✓；`schedule_event_with_origin` 校验 `due<now→ScheduleInPast`、`due>now+20000→ScheduleHorizonExceeded`、`origin==Cause && cause==None→ScheduleMissingOrigin`（SCH-04）、`cause==Some(NONE)→CauseMissing`；`serial` 从 1 单调；`pop_due` 取出全部 `due<=now` 不丢；`cancel_for_cause/cancel_serial`（SCH-07）✓。
- `tick_story`（`mod.rs:446-479`）：到期项起因不存在→`ghosts_dropped`；否则新建事件 `cause_event_id` 指回起因（SCH-05）✓；`tests.rs:4445-4507` 覆盖正常+幽灵。
- **缺口**：① `EventLog::append_event`（`event.rs:2011-2018`）只校验 `cause < event_id` 与存在性，**不校验 `cause.tick <= ev.tick`**；`StoryError::CauseFutureTick` 仅由 `validate_causes`（`causal.rs:435-437`）返回；`tests.rs:567-579` 依赖 `append` 接受未来 tick 起因。违反 §1.2 约束表与 §2.1 不变量 1（提交期检查）。**P1-2**。② SCH-02（`ScheduledOp` 入 16C、读档按 `due_tick%4096` 重建时间轮）未实现，`StoryScheduler` 也非 `wb_sim::timewheel::TimingWheel`；open 未列。**P2-6**。③ SCH-01 属结构性不变量，仅原型胶水（瘟疫 +200t、灾害 +100t、`origin=WorldRule`）体现。

### 2.4 编年史（22 章 §3）

- `ChronicleEntry`（`chronicle.rs:109-153`）：`id/event_id/tick/year(=tick/400+1)/kind/category/tier/scope/place/actors[4]/parent_id/text_key/args[4]/auto/world/variant/faith/deity/era`；只存 `text_key+args` 不存句子 ✓；**缺 §3.2 四内容字段中的 `calendar`**（仅 faith/deity/era 占位 0）**P2-1**。
- `promotion_tier`（`chronicle.rs:245-266`）：`auto=false→Permanent` ✓；`is_permanent→Permanent`（17 类与 FN §2 逐一吻合）✓；`is_important→importance>=40 ? Important : None` ✓；**其余 `importance>=70→Important` ×（规格：`Permanent`，默认；按 08 种类归 Important 时才 Important）**；`>=40→Minor`；`world = importance>=85 || category==WorldCreation || flags.WORLD` ✓。`tests.rs:834-882` 固化 70→Important。**P1-1**。
- 裁剪 `compact_chronicle`（`chronicle.rs:688-816`）：保护 Permanent/Important/auto=false 与被 `parent_id` 引用的 Minor；`age<=40000` 全留；`40000<age<=100000` 按 `tick/2000` 留最新；`age>100000` 按 `tick/8000` 留最新；每 Realm 600、全局 2000 只删最旧可删 Minor；归档冻结不裁；`CompactStats{removed,kept,buckets,elapsed_tick,deferred:false}`；确定性 O(C log C) ✓。`tests.rs:1037-1439` 覆盖 100 年全留/5/20 年桶/600/2000/引用保护/查询等价；`1440-1625` 归档与重建等价。
- `archive_realm`（`chronicle.rs:820-836`）移入冻结 `archives`；`rebuild_chronicle`（`:842-853`）与增量共用 `promote_event`，单测等价（<100 年无裁）。
- 查询（`chronicle.rs:589-677`）：`ChronicleQuery{scope,category,actor,place,year_range,tier_min,limit,cursor}` 走 `by_actor→by_scope→by_category→by_place` 索引，按 `(tick,id)` 返回 ✓；`timeline_year`、`by_parent`、`get` ✓。

### 2.5 观察者投影（22 章 §4）

- 权重：`permille_to_q12(90)=3686`、`(70)=2867`、`Self=4096` ✓（`observer.rs:31-40`；命名问题 P2-7）。`RelationMap` 无向对称、`one_hop` 直系优先去重排序 ✓。
- `ObservationIndex::build`（`observer.rs:244-278`）：只对 `importance>=40`；按 `iter_ordered()` 顺序、每唯一 actor 为 subject、1 跳写行；`(observer,event)` 只留首条；`Rumor` 不入 ✓；`tests.rs:1665-1768` 验证 90/3686、70/2867、低重要性不传播、读取改写含“你得知”、`ProjectedEvent` ≤48 B。
- `ObserverView::visible_events`（`observer.rs:456-495`）：World/Spectator 全量；Person=自有 ∪ 1 跳，去重自有优先，按 `(tick,event_id)` 排序 ✓；Household/Settlement/Realm/Faith 为 actor 命中占位（open #6）；`visible_events()` 无分页查询参数（蓝图 `ObserverQuery` 简化）；`event_text` 读取时改写不写回 ✓。

### 2.6 重要性 / Salience / 准入（22 章 §5）

- `importance`（`importance.rs:84-217`）：`clamp(0,100, base + rarity + centrality + consequence + spread − repetition)`；`base_by_category` 全在 §1.4 带内（取中值）；`rarity_bonus` 查表 0→15,1→10,2→7,3→5,4→4,5..8→3,9..16→2,>16→1；`centrality` 0/8/15；`consequence` 15/10/5/2/0；`spread` 0/3/6/10；`repetition` 2×次 cap10；账本窗口排除自身 ✓（`tests.rs:1811-1923`）。
- `SalienceDef::total()` 求和钳制 ≤4096；6 分量 `salience_formula` 权重 1434/819/614/410/410/410、`mul_q12` 四舍五入、外层 clamp ✓（`tests.rs:1924-2002`）。
- 准入 `admit_threads`（`sift.rs:1571-1655`）：①同 `(pattern,subject)` 按 `end_tick` 升序，`end-prev < max(cooldown,2000)` 拒绝（恰等允许、差 1 拒绝，`tests.rs:4124-4171`）；②按 `(score desc, created_tick asc, pattern_id, thread_id)` 排序，按 `end_tick/400` 分年 top-20，`salience>=2458 || in_top`（`tests.rs:4051-4121`）；③同 subject 与已留集合 Jaccard≥800‰ 去重保留先到（高分）者（`tests.rs:4174-4210`）；④`max_cards=5000`；输出排序一致 ✓。
- **退化现象**：12 条默认模式 `base+type+rarity(+perm)` 全部 ≥4096 经 clamp 均为 4096（`tests.rs:2015` 亦断言），故默认模式下阈值恒过、top-20/年永不触发；只有自定义低分模式受阈值/top20 约束。报告 §6.2 未点明该后果（open #1 提了“rarity 未动态缩放”）。**P2-8**。

### 2.7 StoryPattern DSL / 12 模式 / StoryCard（22 章 §6；FN-22 §5）

- 12 条模式 id/中文名/window/cooldown/salience 基准/text_key/variants 与 §6.6 表及 FN-22 §5.2 标题逐项一致 ✓；`rise/dynasty/exodus/forbidden` 的 `start_tick/records` 有替代句式，模板占位与 args 对齐、渲染无 `{` 残留（`tests.rs:2036-3879` 每条正/反/边界，含超窗、谓词不满足、变量不一致、可选/重复/回溯、冷却、因果、TraitDiff）。
- `StoryThread`（`sift.rs:339-362`）：`thread_id=derive_thread_id(pattern_id,subject,first_event)` 非 0；`events/binds/clause_counts/start_tick/end_tick/salience_q12/aggregations` ✓。
- `StoryCard`（`sift.rs:364-393`）：`card_id=thread_id`、`event_ids=thread.events` ⊆ 账本、`template_key`、`text`（已渲染）、`args`、`variant`（`STORY_SIFT` 流）、`created_tick=end_tick`、`text_source=Template` ✓；`build_card`（`:1353-1569`）各模式 args 取值合理；自定义模式回退变量名/year/n ✓。
- **DSL/模式偏差**（`sift.rs:239-247,645-722`）：① `Aggregate { kind, min, role: ActorRole }`，蓝图 `of: VarName`；`dynasty_turnover` 聚合 `CountDistinct(Ruler)≥2`（与 FN 夹具一致），`house_fall` 聚合 `CountDistinct(Ruler)≥3`（FN 写 `of: B`/Founder，事件须携 `Ruler` 角色）；② `house_fall` 子句序 `DynastyFounded→DynastyChanged→RealmFell`，与主表 §6.6 `Founded→Fell→Changed` 不同，但跟 FN-22 §5.2 [正]夹具顺序一致（规格自相矛盾，实现取正例夹具合理）；③ `exodus` 重复 Migrate 须同 `A`（open #2 已认）；④ `blood_feud` 用 `Killer` 角色代替 `caused_by_actor` 谓词（open #2 已认）；⑤ `Pred` 未实现 `has_tag/sum/count/min/max/year/place_of/None` 字面量，`ArgCmp` 仅 arg-常量；`within_ticks` 已实现但 12 模式未用。**P2-3**。
- `validate_pattern`（`sift.rs:469-546`）：id/window/cooldown/clauses 1..=6/variants 1..=4/text_key 前缀/分量≤4096/args↔template 正向/首子句非可选 Once 且绑定/每子句至少 1 绑定/禁折叠 kind/变量≤8 均校验 ✓；**注释（`:519`）声称“可选子句不得首现绑定变量”但无对应检查**，`tests.rs:2018` 注释也声称但未构造该用例。**P2-4**。
- `SiftState::step`（`sift.rs:1745-1765`）：游标门控 + `now%400==0` 年度刷新 + 全量重筛；结果≡离线 `sift_full`（`tests.rs:4376-4438`）；非 partial、无游标续跑/降级（open #1 已认，`threads_seen` 累计语义 open #9 已认）。

### 2.8 `tick_story`、确定性、双实例、10 年回归（`mod.rs`）

- `tick_story`（`mod.rs:443-554`）：①`pop_due`→幽灵丢弃/入账/评分/晋升；②`ambient_period_ticks>0` 且 `tick%period==0` 调 `periodic_ambient_event`（内部固定 100t 周期），瘟疫→`+200t PlagueEnded`、灾害→`+100t DisasterSurvived`（`WorldRule`、`cause=Some(ev)`）；③`tick>0 && tick%4000==0` 裁剪；④有新增事件时重建观察索引并记 `stats.observations`；⑤`SiftState::step`；更新 `last_tick/total_events`。`state_fingerprint` 哈希账本/编年史/预约/卡片/观察计数 ✓。
- `replay_fingerprint(seed,cfg,ticks)` 跑 `0..=ticks` 与 `tests.rs:4614` 一致 ✓；双实例 10k（`tests.rs:4587-4621`）✓；10 年 4000 回归（`tests.rs:4626-4689`）查 id 连续/tick 非降/因果合法/裁剪 1 次/rebuild 等价/观察/卡片不变量/双跑一致 ✓，范围诚实标注 `[原型]`（open #8）。
- `StoryError` 11 变体 Display+Error ✓；`StoryConfig`/`StoryTickStats`/`StoryState` 字段与默认值对齐 §8。

---

## 3. 测试与基准复核

### 3.1 门禁（`CARGO_TARGET_DIR='E:\rust\target-review-story'`）

| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | **exit 0**（`review-story-fmt.log`） |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**，无 warning（`review-story-clippy.log`） |
| `cargo test --workspace` | **exit 0**（`review-story-test.log`）；`wb_sim` lib `128 passed; 0 failed; 1 ignored`（129 = 70 既有 + 58 story + 1 ignored bench `story_bench`）；其余 crate 全过 |

54 个 story 测试函数名与报告分组核对：EventLog/分类实 **12**（报告写 11）、因果/预约 6、编年史 8、Observer 4、重要性/准入 7、12 模式 16、集成/确定性实 **5**（报告写 4，但列表列了 5 个）→ 合计 58 ✓（**P2-12**）。`grep -c "story::tests::.* ok" = 58`。

### 3.2 基准数字复核（对照 `results/story_run1..3.txt`）

| 项 | 报告值（run1/2/3） | results 实读 | 结论 |
|---|---|---|---|
| append 10k | 5006.5 / 5286.3 / 5679.4 µs（500.6/528.6/567.9 ns·条⁻¹） | 同 | 吻合；~0.5–0.57 µs/条 |
| append 100k | 47726.0 / 56760.1 / 48132.0 µs（477.3/567.6/481.3 ns） | 同 | 吻合 |
| compact 2k | 0.601 / 0.885 / 0.740 ms | 同 | 吻合，<2 ms |
| compact 100k | 39.370 / 30.908 / 36.797 ms | 同 | 吻合；超 2 ms 目标已在 open #7/表注如实写出 |
| range_ticks @100k | 6.20 / 6.40 / 4.60 µs | 同 | 吻合 |
| by_actor / by_category / count_window | 0.3µs / 567/544/518µs / 195/468/256µs | 同 | 吻合 |
| chronicle query(actor) @10k | 2.60 / 2.90 / 2.60 µs | 同 | 吻合 |
| Observer person/world @10k | 27.20/34.60/20.60 µs；132.5/334.4/123.1 µs | 同 | 吻合 |
| Sift 1k×8 | 224.6 / 290.4 / 166.9 µs | 同 | 吻合（cards=50） |
| Sift 1k×12 | 262.6 / 284.7 / 198.9 µs | 同 | 吻合（cards=50） |

**基准方法问题（P2-5）**：`bench_chronicle_compact` 输出行用 `base.len().min(cfg.soft_cap_world)` 打印 `kept`（`bench.rs:150`），不是 `stats.kept`：2k 用例构造 30% Permanent + 30% Important + 40% Minor（60% 不可裁），真实保留 ≈1200+10（old 桶），100k 用例真实保留 ≈60,000（40k Minor 仅剩 ~500 old 桶，剩余 60,000 Permanent/Important 无法再降），而 results 写 `kept=2000` 失真；且 60% 永久/重要不符合“软上限 2000 条”的真实构成（以 Minor 为主）。`compact` 31–39 ms 的结论方向不受影响，但“2k 软上限规模”口径应重述。

---

## 4. 问题清单

### P0（阻断合并）
无。

### P1（契约/正确性，建议合并前修或主进程书面裁决并入 open）

- **P1-1 晋升阈值 70 → tier 方向与蓝图相反**
  `chronicle.rs:259-260`：非 Permanent/Important 类、`importance >= important_threshold(70)` 返回 `Some(Important)`；22 章 §3.3：「`else if importance >= 70 → tier = Permanent（默认；若 kind 按 08 归 Important 则 Important）`」，§5.1：「70–84 永久候选 → 编年史 `Permanent`（默认）或 `Important`（按 08 种类）」；FN-22 §8 仅写“70（Important/Permanent 候选）”。`tests.rs:841-848`（`promotion_tiers_at_thresholds`）断言 `birth(70)`、`birth(85)` 为 `Important`，把偏差固化。影响：tier 语义、`tier_min` 查询与 08/12 对齐；不丢数据（Important 亦不裁）。建议：默认分支改 `Permanent` 并同步测试；若坚持 `Important`，须写入报告 open 并走蓝图口径裁决。
- **P1-2 提交期未校验 `cause.tick <= ev.tick`**
  `event.rs:2011-2018` 只查 `cause.raw() >= ev.event_id.raw()` 与 `self.get(cause).is_none()`；`StoryError::CauseFutureTick` 只在 `validate_causes`（`causal.rs:435-437`）使用。22 章 §1.2 字段约束表「因果合法：`cause_event_id < event_id` 且 `cause.tick <= tick`；不得成环｜T-HS-04」与 §2.1 不变量 1/§11.4 不变量 2（提交期/加载期检查）。现状：`append_event` 可写入几何上合法的“明天发生的事导致今天的事”，直到显式调用 `validate_causes` 才暴露（`tick_story` 等路径不调用它；`tests.rs:567-579` 依赖该行为）。建议：在存在性检查后取 `cause_ev.tick > ev.tick → Err(StoryError::CauseFutureTick)`（返回前不修改日志/不消耗 id），测试改为断言 append 拒绝 + 保留 `validate_causes` 作审计。
- **P1-3 `WorldEvent` 分类映射错误**
  `event.rs:1102-1103` `EventKind::WorldEvent` 与 `MiracleWitnessed/CurseSent/Doom*` 同归 `MythDeity`；22 章 §1.4 #27 `WorldCreation` 代表事件含 `Genesis/WorldEvent/世界级奇迹`，FN-22 §2 #26 同。`event.rs:1151` `WorldCreation` 仅 `Genesis`。影响：`default_importance(WorldEvent)` = MythDeity 基准 60（应 WorldCreation 带 70–100）；`promote_event` 的 `category == WorldCreation → world=true`（`chronicle.rs:560-562`）对 WorldEvent 失效（除非 importance≥85 或 `flags.WORLD`）。1 行修复（移入 `WorldCreation` 分支），补一条 `EventKind::WorldEvent.category()==WorldCreation` 断言。

### P2（文档/偏差/小缺陷）

- **P2-1** `ChronicleEntry` 缺 `calendar` 字段（22 章 §3.2 四字段 `calendar/faith/deity/era`；实现只有 `faith/deity/era` 占位 0）。`chronicle.rs:109-153`；open #4 未提。
- **P2-2** `EventKind→EventCategory` 歧义/偏差未登记：`DisasterSurvived→DisasterBiotic`（FN-22 §4 归 `DisasterNatural`，`event.rs:1141`）；`Usurped→PoliticsRealm`、`TabooBroken→CultureEvent`、`Routed→LifeHealth`（主表 §1.4 与 FN-22 §4 自相矛盾，实现统一跟 FN §4）；折叠项 `SeasonLabor/Deliver→Custom`（FN RON 样例 LifeWork/LifeMove）。建议加逐 kind 精确映射测试并在报告 open 登记口径。
- **P2-3** DSL 偏差未全部入 open：`Aggregate.role: ActorRole` 取代 `of: VarName`，`house_fall` 聚合按 `Ruler` 计（FN 写 `of: B`/Founder），`house_fall` 子句序与主表 §6.6 不同（与 FN 正例夹具一致），`Pred` 缺 `has_tag/sum/count/min/max/year/place_of/None` 字面量。`sift.rs:239-247,645-722`；报告 §6.3/§10.2。
- **P2-4** `validate_pattern` 未实现“可选子句不得首现绑定新变量”（注释 `sift.rs:519` 与测试注释 `tests.rs:2018` 声称但代码/用例均无）；建议补检查 + 补一个反例用例。
- **P2-5** `bench_chronicle_compact` 的 `kept` 打印 `base.len().min(soft_cap_world)` 而非 `stats.kept`（`bench.rs:150`），results 的 `kept=2000` 失真（真实 ≈1210 / ≈60000）；fixture 60% Permanent/Important 不代表软上限构成；报告“2k 软上限规模”措辞需注明口径。
- **P2-6** `tick_story`/`StoryScheduler` 未接入 `wb_sim::Scheduler` 8 阶段、`TimingWheel`/`ScheduledOp`（16C/SCH-02 存档重建）；报告 open 未列，建议补入（当前是原型胶水与独立 `BTreeMap`）。
- **P2-7** 观察者权重命名单位错：`WEIGHT_KIN_PERMILLE=90`/`WEIGHT_MENTOR_PERMILLE=70`/`permille_to_q12(90)` 实为百分数 90%/70%（Q12 3686/2867 值正确）。`observer.rs:18-40`。建议改名 `*_PCT`/`percent_to_q12` 或在文档写明“90/70 为蓝图百分记号”。
- **P2-8** 12 条默认模式 salience 合计 clamp 后均为 4096，`admit_q12=2458` 对默认模式恒真、top20/年不生效；open #1 只提 rarity 未动态；建议在 open 点明（待动态 rarity/6 分量公式接入后恢复区分度）。
- **P2-9** `tick_story_ambient_and_scheduler_followup`（`tests.rs:4532-4543`）预约后果断言在 `if let Some(plague)` 内，种子 3271 下 tick≤200 可能无 `PlagueStarted` → 断言空转；建议直接调用 `tick_story` 于手工注入的 `PlagueStarted` 事件路径或固定 seed/构造确保覆盖 +200t 分支。`sift_incremental_equals_full` 因全量重筛同义反复（open #1 已诚实标注）。
- **P2-10** 事实字段/哈希覆盖：无 `payload_ref`/payload 池、`cause_ids` 多证据、`tags` 的 TagId 池（open #4 部分认）；`facts_hash` 为 64-bit `StateHasher` 非 blake3 128-bit（open 已认）；`text_key` 既不进 `facts_hash` 也不进 `log_hash`，而 22 章 §10.3 将 `text_key` 列入 `world_hash` 覆盖。`event.rs:1586-1620,1799-1834`。
- **P2-11** 原型 `[原型]` 周期环境事件使用 `SystemId::EVENT` 流（`mod.rs:303-417`），与 22 章 §9.6「EVENT/CHRONICLE/FACT_ARCHIVE/HASH 不取随机」不符；`StoryConfig.ambient_period_ticks` 可配但 `periodic_ambient_event` 固定 100t（`mod.rs:304,483-485`）；仅原型胶水，建议 open 登记。
- **P2-12** 报告小笔误：测试分组“EventLog 11（实 12）”“集成/确定性 4（实 5，列表 5 项）”；`story/**` 写“8 模块”（实 9 个 .rs：7 模块 + tests + bench）；§8 总数 58 正确。
- **P2-13** 公共 `EventLog::append_event` 绕过 `ledger_accept`（`event.rs:2001`），可写入 folded/低重要性事件（仅 `append_checked` 有门槛）；建议改 `pub(crate)`/文档警示或明确“低层构造口，入账必须走 `append_checked`”。

---

## 5. 可合并性分析

- **基线与 main 现状**：分支基于 `b210788`；审校时 main HEAD 已是 `e557e4f`（`merge(I6): wb_sim::life …`），任务书写的 `68ad7c2` 已过时（其后合入 `feat/i6-life`）。`b210788..e557e4f` 对 `wb_core`/`wb_api`/`wb_sim/Cargo.toml` 零改动；对 `wb_sim/src/lib.rs` 的改动为：doc 增加 `econ` 条目、`+pub mod econ; +pub mod life;`、`+pub use life::{LifeConfig, LifeState, tick_life};`、`+pub use econ::{EconState, step_economy};`。main 新增 `crates/wb_sim/src/econ/`、`crates/wb_sim/src/life/`；**无 `wx`/scheduler 新模块**（`budget/command/econ/freq/life/phase/schedule/timewheel` + 本分支 `story`）。
- **预期冲突（仅 1 文件 2 处）**：`crates/wb_sim/src/lib.rs`
  1. 模块表 hunk：main 有 `... command; econ; freq; life; phase; schedule; timewheel;`，分支赛入 `pub mod story;`（位于 `schedule` 与 `timewheel` 之间）。解决：并集，按字母序 `... schedule; story; timewheel;`。
  2. 再导出 hunk：main 在 `pub use life`（位于模块表后、`pub use budget` 前）与 `pub use econ`（`pub use command` 后）有新增；分支在 `pub use schedule{...};` 与 `pub use timewheel` 之间加 `pub use story::{StoryConfig, StoryState, StoryTickStats, tick_story};`。解决：并集，`pub use story::{...}` 保留在 `pub use schedule` 之后、`pub use timewheel` 之前。
  - `docs/I6_STORY_REPORT.md`、`crates/wb_sim/results/story_run*.txt`、`crates/wb_sim/src/story/**` 均为新增，无冲突；`crates/wb_sim/Cargo.toml` 未改。
- **合并后语义检查**：无根级重名（story 根仅再导出 `StoryConfig/StoryState/StoryTickStats/tick_story`）；`life::relations::RelKind` 与 `story::observer::RelKind` 仅在子模块内，不冲突但概念重复；`life::LifeEvent/LifeEventKind` 与 story 的 `EventKind`/`HistoryEvent` 尚无适配层（06 衔接留后续）。`wb_headless`/`wb_save` 未引用新导出，不受影响。
- **合并顺序建议**：
  1. `econ`/`life` 已在 main；story 无依赖它们，可随时合。推荐：`git merge main`（或 rebase 到 `e557e4f`）→ 手工 union 解 `crates/wb_sim/src/lib.rs` 两处 → `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` → 可选 `cargo test --release -p wb_sim story_bench -- --ignored --nocapture` 复跑。
  2. 合入前或合入后立即处理 P1-1/P1-2/P1-3（每项 ≤10 行，含测试调整），或在 `docs/I6_STORY_REPORT.md` §10 增加对应 open 并由主进程裁决。
  3. 提示：`wb_sim` 的 `Cargo.toml` description 与 `ARCHITECTURE.md`/`lib.rs` doc 模块清单需在合并时补 `story` 条目（非阻塞）。

---

## 6. 复核命令

```bash
cd "E:/新worldbox项目调查/game-worktrees/i6-story"
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'
export CARGO_TARGET_DIR='E:\rust\target-review-story'
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# 可选：cargo test --release -p wb_sim story_bench -- --ignored --nocapture
```

---

## 7. 修复复验（`i6-story-fix`，2026-12-17）

> 修复分支：`feat/i6-story`（`E:/新worldbox项目调查/game-worktrees/i6-story`），先 `git merge main`（`5e37b6e`，`crates/wb_sim/src/lib.rs` 自动并集：`econ`/`life`/`story` 模块与 `pub use` 均保留，无手工冲突），修复 commit 见 `git log feat/i6-story`。复验环境：`CARGO_TARGET_DIR='E:\rust\target-story'`，Rust 1.100.1。

### 7.1 P1 逐项闭合

| 项 | 处理 | 证据（源码 / 测试） |
|---|---|---|
| P1-1 晋升 70 默认 Permanent | `promotion_tier` 非 Permanent/Important 类 `importance >= important_threshold(70)` 改返回 `Permanent`；Important 类仍走 `kind.is_important()` 分支（§3.3 括号条款） | `chronicle.rs:245-268`；`promotion_tiers_at_thresholds` 断言 `birth(70/85/100) → Permanent`、`WarDeclared(70) → Important` |
| P1-2 提交期 `cause.tick <= tick` | `EventLog::append_event` 在起因存在性检查后校验 `cause_ev.tick.0 > ev.tick.0 → Err(CauseFutureTick)`；全部校验先于分段/`by_tick`/索引/`state_hash` 修改（不消耗 id）；`commit_validated_event` 抽出提交流程 | `event.rs` `append_event`/`commit_validated_event`；新增 `event_log_rejects_future_tick_cause_without_mutation`（拒绝 + len/last_id/hash/children 不变 + 后续 id 连续=2）；`event_log_cause_must_be_earlier_and_exist` 补 `cause.tick == tick` 允许边界；`causal_validate_rejects_future_tick_cause` 改用 `#[cfg(test)] append_event_unchecked_for_test` 构造坏日志验证 `validate_causes` 审计仍捕获 |
| P1-3 `WorldEvent → WorldCreation` | `EventKind::WorldEvent` 移入 `WorldCreation` 分支（与 `Genesis` 同列），不再归 `MythDeity` | `event.rs:1096-1150`；新增 `event_kind_category_mapping_table_exhaustive`：144 kind 精确映射表（32 类全覆盖、无重无漏），并断言 `WorldEvent` `category=WorldCreation`、`is_permanent()`、晋升 `tier=Permanent` 且 `world=true` |

### 7.2 P2 处理

- 已修：**P2-5** bench `compact` 打印 `stats.kept`（复跑 kept=1210 / 60000，原 `results/story_run1..3.txt` 保留为修复前存档并在报告 open #16 记新数）；**P2-7** `observer.rs` 权重单位文档正名（90/70 为蓝图百分记号，常量名/字段名保留兼容）；**P2-9** `tick_story_ambient_and_scheduler_followup` 改为确定性种子直验 `PlagueStarted → +200t PlagueEnded` 且 `cause` 指回；**P2-12** 报告测试计数更正（EventLog/分类实 13、集成/确定性实 5、总数 60）。
- 登记入 `docs/I6_STORY_REPORT.md` §10 open：**P2-1**（缺 `calendar`，open #14）、**P2-2**（映射歧义由逐 kind 表锁定，open #11）、**P2-3**（DSL 偏差，open #12）、**P2-4**（`validate_pattern` 未拒绝“可选子句首绑新变量”：试加检查会使起步模式 `exodus` 的 `SettlementFounded(R2, opt)` 校验失败，与 FN-22 §5.2 正例/边界夹具冲突；按 12 模式表落地并登记待蓝图裁决，open #13）、**P2-6**（未接 Scheduler/TimingWheel，open #15）、**P2-8**（默认 salience 均 clamp 4096 致阈值/top20 退化，open #17）、**P2-10**（`text_key` 未入哈希，open #18）、**P2-11**（`EVENT` 流原型用法，open #19）、**P2-13**（`append_event` 绕过入账门槛，open #20）。

### 7.3 门禁复验

| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | exit 0；`wb_sim` lib **224 passed / 0 failed / 2 ignored**；`story::` **60 passed / 0 failed / 1 ignored**（原 58 + 新增 2：`event_log_rejects_future_tick_cause_without_mutation`、`event_kind_category_mapping_table_exhaustive`） |
| `cargo test --release -p wb_sim story_bench -- --ignored --nocapture` | 1 passed；compact 2k 0.533 ms kept=1210；100k 24.258 ms kept=60000；append 10k 3201.7 µs、100k 30856.8 µs（开发机 `[原型实测]`） |

**复验结论**：P1×3 全部闭合且各有 ≥1 新/改单测（边界、非法因果 tick、全枚举映射覆盖）；P2 修 4 项、其余全部登记 open；`main` 已并入且门禁全绿 → **可合并**。
