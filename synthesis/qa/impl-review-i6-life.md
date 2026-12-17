# I6 `wb_sim::life` 具名个体/家庭/健康/情绪/关系/人生事件 实现审校报告（task `i6-life`，commit `795c18b`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-life`，分支 `feat/i6-life`，commit `795c18b`（父 `5362bc0` = `merge(I3): sync main … into feat/i3-wbsim`；`git merge-base main HEAD == 5362bc0`；当前 `main = 1736fc8`）。
> 改动面：`crates/wb_sim/src/life/{mod,roster,needs,health,mood,relations,events,tests}.rs`（7 模块 + 测试，共 6,712 行）、`crates/wb_sim/src/lib.rs`（+3：`pub mod life;` 与 `pub use life::{LifeConfig, LifeState, tick_life};`）、`crates/wb_sim/examples/life_bench.rs`（356 行）、`crates/wb_sim/results/life_run1..3.txt`、`docs/I6_LIFE_REPORT.md`（194 行）。未动 `Cargo.toml`/`Cargo.lock`/根配置/其他 crate。
> 权威依据：草案 `从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md`（v0.4 R1，下称 06，L1–1265）+ `synthesis/blueprint/r1-changes/CH-06.md`、`CONTRACTS-R0.md` v0.3 + `r0-v031-changes.md`（v0.3.1）、`wb_core/src/{sys,rng}.rs`（`due`/`stream`/`SystemId`）、`docs/DEV_STANDARDS.md`、`docs/TESTING.md`。
> 审校方式：只读审查全部源码/测试/基准/报告 + `git show --stat`/`git diff`；不修改代码、不做 git 写、未访问 `repos/`；在 worktree 内独立运行 fmt/clippy/test 与 release 基准重跑；另用 worktree **之外**的一次性临时 crate（`E:/rust/verify-life-check`，仅调用 `wb_sim::life` 公开 API，跑完已删除）复现两条行为缺陷。复核后 worktree `git status --short` 为空。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-life`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 7 模块范围克制、与 06/R0 v0.3 口径高度一致：`Person`/`Roster`（世代槽位稳定 `PersonId` + BTreeSet 升序 + 四档 LOD + 迟滞 2/4 + `MAX_NAMED_LOADED=2,000`）、`Where`/`Presence`、8 项 Q12 需求（`HUNGER_CURVE[101]`/`HUNGER_LUT[101]` 锚点逐一钉住）、`HealthState`（4 区段/9 条件/伤口/体温/暴露/疾病）与 15 变体 `DeathCause`（生态 7 + 人/文明 8，`code() 1..=15`、`Ledger` 7 列映射）、`MoodState`（分组均值×堆叠幂 `3277`、`seek 2458/4096`、脉冲 `492/4096`、阈值 350/200/50、`MIN_TICKS_BELOW 400`、MTB 1600/320/200、冷却 400）、`MemorySlots`（8+8）、`RelGraph`（8 `RelKind`、有向、≤32 边、身份边保护、100 tick 漂移/400 tick 回归、1 跳）、孕期 300 tick/产后 200/分娩扣 2 粮、P0 12 类 `LifeEvent` + 4 辅助与单调 `seq` 输出队列；全整数、零外部依赖、`#![forbid(unsafe_code)]`、零 `unwrap/expect/panic` 路径；`stream(seed, SystemId::{NEEDS,MOOD,REPRO,RELATION,LIFE_EVENT,HAZARD}, entity, tick, salt)` 全部正确接入，双实例 10,000 tick 哈希一致（复核通过）。报告 open 清单诚实、覆盖任务点名的 6 项。**无 P0。**

但存在 **2 条 P1 行为缺陷**（均为报告未披露或与报告表述相反，修复量小）：
1. **P1-1（继承在非户主死亡时也触发并改写户主）**：`events.rs:714-716` 只要死者有 `home` 就无条件调用 `inherit_in_household`；后者（`events.rs:759-822`，尤其 `816-820`）不检查死者是否户主，直接把 `h.head` 设为"存活伴侣→最年长子女→最年长成员"并输出 `Inherit` 事件（importance 55）。已用公开 API 复现：3 人户（户主 22 岁、55 岁长者、1 岁婴儿），**婴儿（非户主）死亡 → 户主从 22 岁变为 55 岁长者**并多出一条 `Inherit`；随后长者（非户主）死亡 → 户主再变回 22 岁并再出一条 `Inherit`。这与报告 open #7“仅实现户主继承”矛盾；06 §2.6 继承由户主死亡/有遗产触发（`Inherit` 硬守卫“有遗产”）。正常长跑中每名非户主成员死亡都会改动户主并产生编年史级 `Inherit` 事件。
2. **P1-2（`LIFE_EVENT` 季评估上限 64 无轮转/顺延，96.8% 具名个体永远不被评估）**：`events.rs:1282-1310` 每季（tick%100==0）从 `alive_set` 升序取前 `life_event_eval_cap`(默认 64) 人，其余仅 `deferred += 1` 后丢弃；无游标、无跨 tick/跨季补算（`evaluate_life_events` 只在 100 的倍数被 `evolve` 调用，`mod.rs:358-361`）。实测 200 人 ×5 季 → `evaluated=320, deferred=680`（每季恒为同一批最低 64 个 `PersonId`）；2,000 具名时只有 64 人（3.2%）能通过季评估器成婚/交友/入职/升迁/迁居等。与 06 §4.5“超限 `deferred` 顺延”及报告 §3“超限 `deferred_life_evals` 顺延”不符；`t44` 只断言了计数，未断言顺延可达。不影响确定性/守恒，但使人生事件引擎在默认档规模下基本失效。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 06 章 / R0 v0.3.1 一致性 | 8.0 | 类型/常量/曲线/阈值/表与 06 逐项对齐；Needs 取 Q12 0..=4096 而非任务书提示的 0..=1000（以 06/BL-C-10 为准，报告已声明）；关系边简化为单 `strength`（已披露）；继承触发条件偏离（P1-1，未披露）；评估上限无顺延（P1-2，未披露）。 |
| 2. 确定性 / 守恒 | 9.0 | 全整数、无浮点/无 HashMap/无墙钟；随机流五参口径全对；双实例 10k tick 哈希一致；`audit()` 覆盖存活/分档/Presence/亲缘/家庭/伴侣/关系/出生=登记/死亡不重复；`state_hash` 少量遗漏（P2-3）、`audit` 未自验人口方程（P2-12）。 |
| 3. 基准与可复现 | 8.5 | 方法学正确（3 reps 中位、warmup 100、`black_box`、release）；3 份结果文件 + 审校重跑：确定性哈希与 births/events 计数逐字复现，计时同量级（±25%，100k 边漂移本次 1.12 ms vs 报告 0.80）；2,000 具名 157 µs 超 06 份额 0.10 ms 但如实标注并给出两条出路，落在 BUD-CYC 0.20/0.30 内。 |
| 4. 测试 / 工程 / 诚实性 | 8.0 | 45 测正/反/边界/确定性/守恒覆盖扎实，fmt/clippy/test 全绿，零 panic 路径，open 清单诚实且覆盖点名的 6 项；缺口：无“非户主死亡不继承”反例测试、`t44` 只测计数不测顺延、无“spawn/birth 不破 Loaded 上限”测试；大量 open 已披露，P1-1/P1-2 与若干 P2 未披露。 |
| 5. 可合并性 | 8.5 | 基于 `5362bc0`；`wb_core`/`wb_api` 自 base 到 main 零改动；分支未动 `Cargo.toml`/`Cargo.lock`/`wb_sim/Cargo.toml`；预计仅 `crates/wb_sim/src/lib.rs` 2–3 处文本冲突，解决后即可编译；合并后须在 main 复跑门禁+基准。 |
| **总评** | **8.3 / 10** | 可合并；建议合并前（或紧随合并）修 P1-1、P1-2（各约 5–15 行 + 各加 1 条测试）并顺手处理 P2-1/P2-2。 |

**复核结果（本地实跑，只读）：**
- `cargo fmt --check` → 退出码 0。
- `cargo clippy --workspace --all-targets -- -D warnings` → 退出码 0（0 warning）。
- `cargo test --workspace` → 退出码 0；`wb_sim` **110 passed**（既有 65 + life 45，`life::tests::t01..t45` 45 项全过）；`wb_core` 120 + 4/3/2/5 属性测试、`wb_world` 51 + 5/10、其余 crate 全过，无失败。
- `cargo run --release -p wb_sim --example life_bench` → 退出码 0，结果见 §3。
- 外部只读 API 复现（`E:/rust/verify-life-check`，已删）：非户主死亡改户主+多出 `Inherit`；`max_named_loaded=2` 下 spawn 5 人 → `loaded_count=5`；200 人 ×5 季 → `evaluated=320, deferred=680`；`do_migrate` 需 4 粮、存粮 10，出发后仍为 10。

---

## 1. `crates/wb_sim/src/life/**` 与 06 章 / R0 v0.3.1 一致性 —— **PARTIAL（P1-1/P1-2；其余 PASS）**

路径均相对 `E:/新worldbox项目调查/game-worktrees/i6-life/`。

### 1.1 身份/名册/位置/家庭/档案（PASS，附 P2）
- **稳定 ID**：`PersonId` 复用 `wb_core::PersonId`（`wb_api::ids`），`NONE=0`、`next_id` 从 1 单调（`roster.rs:481-492`）；槽位复用 `generation` 在 remove 与复用各 +1（`roster.rs:534-540,655-668`），t01 验证。`saturating_add` 而非 06 §1.1 的 `u64::MAX` panic（理论边界，P2 级观察）。
- **Roster**：世代槽位 + `id_to_slot` 派生索引 + `alive_set: BTreeSet`（升序遍历）+ `tier_counts[4]`（`roster.rs:459-467`）；`MAX_NAMED_LOADED=2_000`（`roster.rs:24`）、`MAX_BACKGROUND_POP=20_000`（`:27`）。**但 `spawn` 恒置 `Loaded` 且不查上限**（`roster.rs:502,552`），上限只在 `lod_check` 的 `Settled→Loaded` 升级处生效（`mod.rs:889-892`）；外部复现 `max_named_loaded=2` 下 spawn 5 人 → `loaded_count=5`，`t36` 本身也先出现 3>2 再降档（P2-1）。
- **LOD 四档**：`LodTier::{Loaded,Settled,Periphery,Background}`（`roster.rs:121-158`）、`LOD 2 热 / 4 冷` 迟滞（`mod.rs:868-943`，每 8 tick）、降档清组件（Settled 清短记忆、Periphery 去情绪/健康、Background 全清）、`deferred_lod` 顺延；t35/t36/t40 覆盖。`catch_up` 与 `GroupAgent::expand` 未建（报告 open #9 已披露；`GroupAgent` 占位 `roster.rs:682-695`、`group_population` `:698-700`）。
- **`Where` / `Presence`**：变体与 06 §1.2 一致（`roster.rs:67-81,100-107`）；`cell` 为派生缓存，`move_to` 唯一写入口（`roster.rs:628-637`，`Aboard/Inside` 保留缓存，t02）；`Presence` 与 `settlement` 正交、`Settled ⇔ settlement≠0`（I4，`audit` `mod.rs:1024-1026`）。
- **Family/Household**：`Household` + `Family` 别名（`roster.rs:381-412`，字段含 `head/members/lineage/founded/origin/food_store/transit_until/dest_settlement/active`；`dwelling/store/clan/tenure/care` 未建，占位裁剪）；`members` 与 `Person::home` 双向对账由 `audit` 检查（`mod.rs:1027-1064`）。
- **LifeArchive**：`roster.rs:416-443`（06 §1.7 裁剪：无 `milestones/cause_chain/name/top_title` 等 R1 扩展字段，属最小范围；报告未逐项列，可接受）。
- **GroupAgent / expand 归 06**：类型占位与计数齐；`expand` 公式未实现，报告 open #9 明确待 12/13 章裁决。PASS（占位）。

### 1.2 需求（PASS；任务书“0..=1000/40 分频”口径说明）
- **8 项** `NeedKind`：Hunger/Energy/Health/Social/Safety(派生)+Hygiene/Recreation/Shelter 占位（`needs.rs:78-108`）。
- **尺度取 Q12 `0..=4096`**（`needs.rs:14,269-284`）而非审校任务项提示的 `0..=1000`：06 §3.1 与 R0 `BL-C-10` 明确需求为 Q12 `u16 [0,4096]`（0–100 仅显示层），实现选 06 为权威并在报告 §2 明示覆盖理由——**判定正确**；任务项中 `0..=1000` 系旧摘要/与 mood 混淆（mood 才是 0..=1000，`mood.rs:17-19`）。
- **衰减/阈值与节拍**：速率表逐项等于 06 §3.2–3.4/§3.7（`needs.rs:17-56`）；`HUNGER_CURVE[101]` 锚点 0/5/20/40/60/80/100 → 0/496/1376/2160/2864/3520/4096 并单调（`needs.rs:61-73`，t03）；`meal_drop` 锚点 4096→2458、819→825、205→297 与 06 §3.2 表一致（`needs.rs:215-218`）；`HUNGER_LUT` 锚点 20→410、40→819、60→2458、80→4096（`needs.rs:222-235`，t04）；迟滞 `enter/exit` 四类等于 06 §4.1（`needs.rs:164-181`）。节拍按 R0 v0.3 表：`NEEDS 0x0063` 周期 **4**（`mod.rs:191,446-517`，t42 断言）；任务项“40 分频”对应的是健康/体温/疾病 40 tick 子步（随 `MOOD` 每 5 次，`mod.rs:591,615`）与 `RELATION/REPRO` 40——均与 06 §4.5 一致。
- 进食：饥饿 ≥2253 且有粮 → 扣 1 单位 `food_store` + `Needs::eat()` 饱和降幅（`mod.rs:483-500`），单餐即跌破 exit 1024（无需显式 exit 状态）；`Needs::get(Health)` 恒返 4096 是易误用点（`needs.rs:306`，P2-10）。

### 1.3 健康与死因（PASS，附 P2）
- `HealthState` 4 区段、9 `COND_*`、`wounds ≤4`、`pain_q12`、`temp_q8`、`exposure_cold/hot`、`sick_until`、`disease`（4 种占位）、`immunity`（`health.rs:34-50,364-385`）；`apply_damage` 最小版（扣区段/伤口上限/INJURED/BLEEDING/疼痛，`health.rs:421-454`；四段伤害管线未建，报告未列此点为 open，但属裁剪范围）。
- **`DeathCause` 15 变体**与 06 §1.5 枚举逐字一致（生态 7：`Predated{by:Option<AgentId>}/Harvested{by:Option<PersonId>}/Starved/Aged/Environment(EnvKind)/Culled/Accident`；人/文明 8：`Disease/Violence{by}/Battle(BattleId)/Disaster(HazardKind)/Drowning/Exposure/Execution/Unknown`，`health.rs:173-213`）；`code()` 1..=15 只追加（`:236-254`）；`LedgerColumn` 7 列映射与 06 表逐项一致（`:257-273`），t10 断言 15 变体、7+8 分组、码值 1..=15 与全部映射。`EnvKind`/`HazardKind`/`BattleId` 为本地占位并注明待对齐（`health.rs:131-167`，报告 open #2）。
- 死因优先级：`SICK→Disease > COLD|HEATSTROKE→Exposure > 饿极→Starved > 超寿→Aged > Unknown`（`health.rs:555-576`）；较 06 §3.3 缺“显式 `DamageCause`（Battle/Disaster/Violence/Execution/Accident）优先”与 `Drowning` 档，且 `Unknown` 前无 `debug_assert!`（文档称由调用方断言，`mod.rs:687-688` 实际没有）（P2-5）。
- 健康增量公式逐项等于 06 §3.3 原式（`health.rs:519-549`，t09 覆盖 13 组正/反/叠加）；`step_health` 以 `delta × 40` 应用（`mod.rs:679-681`）——饿极满血约 3 子步/120 tick 死亡，t08 钉住，报告 open #11 诚实披露。
- 体温/暴露：`comfy 16–26 ℃ ±10`（`health.rs:71-75`）、40 tick 累积、阈值 4096 置 `COLD/HEATSTROKE`、回舒适区衰减（`:480-512`，t13）；`temp_q8` 恒回写 37 ℃（`:484`）、无衣物/活动/饥饿修正、`64*t as u16` 在配置 `health_period>1023` 时会溢出 panic（`:490,498,503-504`）（P2-6/P2-7）。
- 疾病：4 种占位、病程 200–400 tick、痊愈 +10 免疫、同格传播 50‰/40 tick（`health.rs:457-474`、`mod.rs:699-755`，t11/t12）；**未建模 40–100 tick 潜伏期**（P2-9）。

### 1.4 情绪与记忆（PASS）
- `MoodState` 基线 500、0..=1000（`mood.rs:17-19,210-220`）；`recompute_instant` 分组均值×堆叠幂 `3277/4096`（`mood.rs:266-288`，注意 `sum` 按 `offset*stack`、`n` 为 `Σstack`，与 06 伪代码等价），t14 手算钉住；`seek 2458/4096` 每 40 tick、`pulse_8 492/4096` 每 8 tick（5 次≈0.6，`:291-306`，t15）；想法表 9 个代表偏移值与 06 §3.5 一致（`:96-160`）、`age+40` 老化到期、8 条上限、同 def 堆叠（`:231-263,309-314`，t16）；崩溃阈值 350/200/50、`below[3]` 计数 ≥400 tick、MTB 200/320/1600 且每 40 tick 概率 `40/MTB`、冷却 400、四类 `MentalBreak`（`:320-393`，t17/t18）。`MOOD` 周期 8 符合 R0。
- `MemorySlots` 短 8 + 长 8（`mood.rs:457-462`）：同 `(kind,subject)` 合并、满 8 按 `(strength,tick,subject)` 升序淘汰、`|valence|≥80` 或里程碑晋升、长槽优先淘汰非里程碑、`expires<=tick` 清理、L1 清短槽（`:471-550`，t19）。与 06 §3.6 一致（“环形 N”以有界 8+8 槽 + 确定性淘汰键实现，合理）。

### 1.5 关系（PASS，附 P2）
- `RelKind` 8 类 ≤8 约束（Kin/Parent/Child/Sibling/Spouse/Friend/Rival/Mentor，`relations.rs:30-47`；06 的 `Mentor/Student`、`Rival/Enemy` 合并，`Colleague/Liege/Vassal` 暂缺，报告 §2/open #15 披露）。
- `RelEdge{to,kind,strength,interactions,last_tick}`（`relations.rs:100-112`）；有向不对称、`get` 只读不建边（`:205-224`）、`add_edge` 上限 32 + 身份边保护 + `( |strength|,to,kind )` 剪枝（`:229-288`）、`shock`（`:303-324`）、`remove_person` 清出边+入边（`:341-353`）、`one_hop`/`incoming`/`observers_of` 1 跳（`:356-397`，权重注释 90/90/90/70）；`drift_all` 每 100 tick、100‰、`RELATION` 流 `entity=owner/tick/salt`，Rival 反向，`regress_all` 每 400 tick 身份 2/其他 1（`:401-454`，`mod.rs:771-778`）；另有 40 tick `nurture_spouse` 向 60 粘合（`:190-202`）。t20–t22 覆盖。
- 相对 06 §1.6.2 的简化：单 `strength` 替代 trust/affection/fear/respect 四轴 + `kinds` 位集 + `stance` 迟滞 10/冷却 480/`last_shock_tick`（`stance()` 为阈值派生，`:114-128`）；报告 open #15 已披露。`lint_symmetry`（`:458-476`）存在但周期未接。

### 1.6 家庭/婚配/生育/成长/断代/迁居（PASS，P1-1/P2-2 见 §5）
- 婚配 `do_marry`（`events.rs:829-936`）：冷却 1600、性别/重婚、16–60 岁、年龄差 ≤20、`kin_depth≤3`、同地，另立新户（Neolocal）、Spouse 边 +60、`MARRIED` 想法 + 双向 `Marriage` 记忆、`stats.marriages`、`Marry` 事件 importance 70；t23 覆盖正/反（重婚/同性/年龄差24/同胞）。`kin_depth` 三代祖先表（`events.rs:354-401`，t24：0/1/2/None）；亡故祖先不可见（报告 open #6 披露）。七约束枚举顺序与 `will_permille` 五因子/`MarriageBlock` 未建（报告 open #6 披露）。
- 生育：`fertility_q12` 按 06 §2.4 字面（`window_pm 550/1000/750/350`、`health²`、`nutr_f/social_f`，`events.rs:417-438`）；单位不一致导致满状态仅 44 Q12（≈10%/年）已在报告 open #10 诚实披露并请 M13 校准；`conceive` 前置（16–40、未孕、过产后、`health>2458`、伴侣存活且 `health>2458`、存粮 ≥6）置 `pregnant_until = tick+300`（`:444-489`，t25）；`birth` 到期分娩、扣 2 粮、`birth_blocked` 顺延 40 tick 重试（`:500-640`，t26）；`REPRO 0x0094` 40 tick `IdMod(household_id)`（`mod.rs:782-865`，t27）。`birth` 中重复添加 `FIRST_CHILD` 想法（`conceive :485-487` 与 `birth :625-627`，stack_max=1 无实害，P2-8）。
- 断代 `check_lineage_extinct`（`events.rs:1246-1278`）：按 `households` 的 `LineageId` 升序、活跃且成员存活则未断代，只报一次并输出 `LineageExtinct`（importance 50）；`evolve` 每 4000 tick 触发（`mod.rs:365-367`）；t34 通过。
- 分家 `do_move_out`（`events.rs:1131-1199`）：≥18、户内 ≥2 成人或户主 ≥60、每人 3 单位存粮转入新户（同世系）、不透支；t32 通过（较 06 §2.7 的“住所容量/已婚”守卫为裁剪）。
- 迁居 `do_migrate`（`events.rs:1203-1238`）：户级、路粮 ≥2×人数、成员清 `settlement` 置 `InTransit` 保留 `home`、在途 100 tick、`FAMILY` 抵达结算（`mod.rs:520-585`）；t32 覆盖失败/成功/抵达。**但出发不扣路粮**（`:1210-1213` 只检查不扣减，外部复现存粮 10 出发后仍 10；06 §2.8 要求 transfer 到 caravan/Consumed）（P2-2）。
- 成长阶段 `LifeStage` 0–3/4–11/12–15/16–59/60+（`roster.rs:162-190`，t45）；技能/`Persona`/`BeliefStore` 未建（报告 open #8 披露，超出本任务最小范围）。

### 1.7 P0 12 类 `LifeEvent` 与输出队列（PARTIAL：P1-2；触发与效果齐备）
- 枚举 P0 12 + 辅助 4（`events.rs:37-107`）：`Marry/HaveChild/Apprentice/Migrate/MoveOut/Inherit/StartJob/QuitJob/Promote/ConvertFaith/Befriend/Feud` + `Birth/Death/LineageExtinct/MentalBreak`；`importance` 与 06 §5.4 表逐项一致（`:165-184`）；`LifeEvent{seq,tick,kind,subject,target,household,value,importance}`、`emit_event` 单调 `seq`、`drain_events`（`mod.rs:962-990`），t43 覆盖。
- 概率公式 `eval_probability_q12`（`events.rs:231-245`）：`p=(base+Σ正项)/(1+#正项)`，0 否决、负忽略、clamp 4096；t28 钉住手算值 3276、否决、忽略、阈值 2048/2047。
- 效果方法全部实现 + 硬守卫 + 冷却/每季 ≤1（`last_life_tick + 100`，`events.rs:1321-1327`）：`do_marry`、`do_have_child/conceive`、`do_apprentice`（12–19 + 20–60 同地非近亲）、`do_start_job`（16+ 空岗）、`do_promote`（同岗 ≥800、level<3、冷却 400）、`do_quit_job`（冷却 400）、`do_convert_faith`（16+ 新信仰）、`do_befriend`（同地非敌对单向 Friend +30）、`do_feud`（同地或已有 Rival，双向 −40/−30，再触发 shock −10）、`do_move_out`、`do_migrate`、`do_inherit`、`kill`④b、`check_lineage_extinct`；t23–t34 覆盖正/反/边界。
- 评估器 `evaluate_life_events`/`evaluate_person_life_events`（`events.rs:1282-1489`）：`LIFE_EVENT 0x0073` 周期 100、`Stagger::None` 全局边界触发（`mod.rs:358-361`）；按 `PersonId` 升序、`Background` 跳过、0 冷却/每季 ≤1、salt 分事件固定标签。缺点见 §0 **P1-2**（cap 无轮转）；另：`marry` 考虑项中近亲 0 否决不可达（候选已过滤，`events.rs:1414`，P2-15）；候选加权抽签未建（报告 open #5 披露）。`do_inherit`/`kill` 见 **P1-1**。

---

## 2. 确定性、守恒与审计 —— **PASS（附 P2）**

- **随机流**：全部经 `wb_core::stream(seed, SystemId::…, entity, tick, salt)`（v0.3 五参，`wb_core/src/rng.rs:295-303`）：
  - `NEEDS`：`mod.rs:465-471`（entity=pid，salt `NEEDS_JITTER`）✓
  - `MOOD`：`mod.rs:627-630`（entity=pid，salt `MOOD_MTB`，每 40 tick 子步）✓
  - `REPRO`：`mod.rs:854-860`（entity=household_id，salt `REPRO_CONCEIVE`）；`events.rs:530-536,543-549`（entity=mother，salt `REPRO_SEX`/`REPRO_LIFESPAN`）✓
  - `RELATION`：`relations.rs:405-411`（entity=owner，salt `SALT_RELATION_DRIFT`；与 `mod.rs:91` `salt::RELATION_DRIFT` 同值重复定义，P2-14）✓
  - `LIFE_EVENT`：`events.rs:1312-1314`（entity=pid，10 个固定 salt）✓
  - `HAZARD` 0x0016：`mod.rs:729-735`（entity=target，salt `DISEASE_SPREAD`，`chance_permille`）✓
  - 全部 salt 为固定标签非计数器；未依赖调用顺序。
- **无浮点/无 HashMap/无墙钟**：`grep` `life/**.rs` 无 `f32/f64/HashMap/HashSet/Instant/SystemTime/powf/unsafe`；`mood.rs` 仅用 `BTreeMap` 于分组；遍历均为 `BTreeSet`/`BTreeMap`/升序 `Vec`（`alive_set`、`households.keys()`、`relations.edges`、`cooldowns`、`mood/memory/health` 稀疏表）；`examples/life_bench.rs` 的 `Instant`/`f64` 仅在基准。`due_with` 对全部系统硬编码 `SystemId::NEEDS` 且 `sym:""`（`mod.rs:375-384`）——`wb_core::due` 只看 `period/stagger/entity/tick`，当前行为正确但具误导性（P2-4）。
- **双实例 10,000 tick 哈希一致**：`t37`（`tests.rs:1615-1642`）6 户 12 成人、5,000 中点与 10,000 终态哈希一致 + 异种子不同；复核通过。基准 N=500 / 2,000 在审校重跑的末态哈希（`0x5236c1f65f9ad6c2` / `0x469d5f1d887d21ea`）与 3 份结果文件逐字相同。
- **守恒/审计** `audit()`（`mod.rs:1005-1098`）：存活计数三处一致、`tier_counts` 和=存活、`Presence⇔settlement≠0`、父母引用不悬空（存活或档案）、`home`/`members` 双向一致、`head∈members`、伴侣互逆且存活、关系边两端存活、`births==births_registered==Birth 事件数`、`deaths==Death 事件数==archives.len()==deaths.len()`；`t38` 每 500 tick 审计至 10,000 tick 全过，并外验 `alive == initial + births + joins − deaths − emigrations`。注意：`audit()` 自身不校验人口方程（无基线计数），`stats.joins/emigrations` 全程恒 0（P2-12）。
- **哈希覆盖** `state_hash()`（`mod.rs:1106-1310`）：覆盖 tick、stats、全部存活 `Person` 权威字段、全部家庭、关系边、情绪/记忆/健康稀疏表、事件队列、死亡记录、档案、断代世系、冷却、`next_event_seq`；**未覆盖** `next_household_id`/`next_lineage_id`/`groups`/`cfg`（P2-3：今日确定性无碍，但 ID 分配分化或配置差异时哈希不敏感）。`kill`/`spawn`/降级后扩展表清理无悬空键（`kill` `events.rs:742-744`，`lod_check` `mod.rs:920-938`）。

---

## 3. 基准与可复现性 —— **PASS**

`examples/life_bench.rs`：release、`Instant` 仅作计时、3 reps 取中位、warmup 100 tick、`black_box`；场景为 N/2 对配偶同聚落、存粮 100k、全员 `FLAG_ACTIVE_CHUNK`（最坏全 `Loaded` 全分频）、`LifeConfig::default()`、seed=135、ticks=1000；另含 L1 确定性冒烟。与报告/预算对照：

| 基准 | 规模 | 报告（3 次中位） | 审校重跑（1 次，3 reps 中位） | 对照预算/结论 |
|---|---|---:|---:|---|
| `tick_life` 全分频 µs/tick | N=500 | 34.14（29–34） | 26.40 | 06 份额 0.10 ms 内 |
| `tick_life` 全分频 µs/tick | N=2,000 | **157.09**（144–202） | **138.62**（134–181） | 超 06 `[推算]` 份额 0.10 ms；在 R0 `BUD-CYC` 常规 0.20/峰值 0.30 内；报告如实标注并提议改份额至 ≤0.18 或做相位分组，未冒称达标 |
| `RelGraph::drift_all`/100 tick | 10k 边 | 0.081 ms | 0.086 ms | 摊薄 ≈0.86 µs/tick |
| 同上 | 100k 边 | 0.804 ms（0.71–0.88） | 1.120 ms（1.08–1.21） | 同量级；审校机负载下略超报告 3 次范围（摊薄 ≈11 µs/tick），仍可接受 |
| `REPRO` 40t 全户一轮 µs | 250 户/1000 户 | 87.6 / 499.0 | 104.3 / 551.3 | 摊薄 ≈2.6 / 13.8 µs/tick，报告已在预算内 |
| `check_lineage_extinct` µs | 250 户/1000 户 | 53.4 / 904.9 | 52.8 / 780.4 | 每 4000 tick 一次，可忽略 |
| `evaluate_life_events`/季 µs cap=64 | N=500 / 2,000 | 76.9 / 54.3（范围 38–77） | 35.0 / 50.3 | 摊薄 <1 µs/tick；须注意 cap=64 的覆盖度问题（P1-2） |
| 同上 cap=N | N=500 / 2,000 | 126.0 / 571.5 | 114.6 / 715.9 | 摊薄 ≈1.3–7.2 µs/tick，远低于 `bench_life_event_10k <0.3 ms/tick` |
| 仅 MOOD+HEALTH µs/tick | N=2,000 | 88.2 | 81.3 | 超 `bench_mood_2000/health_2000 ≤0.05 ms/tick [设计初值]`；报告如实标注并解释（每 tick/8 tick 全名册 due 过滤，待相位分组） |

- **可复现**：确定性输出（hash、births、life_events）3 次结果与审校重跑完全一致；计时随同机负载波动 ±10–40%（报告已注明非冻结阈值）。`life_run1..3.txt` 与报告 §7 表格逐项吻合。
- **对照预算**：报告正确区分 06 份额（0.10 ms，`[推算]`）与 R0 冻结行（BUD-CYC 0.20/0.30）；`bench_mood_2000`/`health_2000` 未达标已写明原因与建议（相位分组 `EV-P15`）；`bench_life_event_10k` 未单独做 10k 人场景（以 cap=N 2,000 外推），可接受。

---

## 4. 测试质量、工程约束与报告 open —— **PARTIAL（P1-1/P1-2 测试缺口；其余 PASS）**

- **45 项测试**（`tests.rs`，t01–t45，全部通过）：覆盖身份/世代复用(t01)、`Where`/I4(t02)、曲线/降幅/LUT 锚点与单调(t03/t04)、需求速率/进食/迟滞(t05–t07)、饿极死亡+幂等(t08)、健康公式 13 组(t09)、15 死因/码/账本/优先级(t10)、疾病/伤口(t11/t12)、体温暴露(t13)、情绪分组堆叠/seek/脉冲/老化/MTB/冷却/事件(t14–t18)、记忆合并/淘汰/晋升/过期/清短槽(t19)、关系有向/上限/保护/删除/漂移/回归/1 跳(t20–t22)、婚配约束/kin_depth/受孕-孕期-分娩-扣粮/食不足重试/产后窗口(t23–t27)、概率公式(t28)、季评估触发 Marry(t29)、学徒/交友/结仇(t30)、职业/升迁/离职/改信(t31)、分家/迁居出发-抵达(t32)、kill 幂等/继承/丧亲/清理(t33)、断代只报一次(t34)、LOD 降级/升级/上限顺延(t35/t36)、双实例 10k(t37)、长跑守恒(t38)、空世界/满员/全死+哈希敏感(t39–t41)、salt 流确定性与独立性+SystemId/周期对齐(t42)、队列 seq/importance/drain/P0 清单(t43)、评估上限顺延计数(t44)、mul_q12/成长阶段/NeedKind 自洽(t45)。正/反/边界/确定性/守恒结构好。
- **缺口**：(1) 无“非户主成员死亡不得继承/改户主”的反例测试（t33 只杀户主父亲→户主母亲）；(2) `t44` 仅断言 `evaluated=4, deferred=6`，未断言被顺延者最终被评估、未覆盖默认 2,000 规模的公平性；(3) t36 反而以“spawn 3 人超过 `max_named_loaded=2`”作为初始态，未断言上限在出生/生成时也成立；(4) 未测 `do_migrate` 路粮扣减（代码本就不扣）；(5) 未测非户主/同胞“无 `Inherit` 事件”；(6) P0 评估器路径仅直接测了 `Marry`(t29)，其余 9 类经 `do_*` 直接测，可接受。
- **工程约束**：`lib.rs:32 #![forbid(unsafe_code)]`；`life/**` 无 `unsafe`；`wb_sim/Cargo.toml` 仅 5 个 path 依赖、零外部依赖、未改 `Cargo.lock`；非测试代码 `unwrap()/expect(/panic!/unreachable!/todo!/unimplemented!` 0 处；潜在溢出仅 `health.rs:490/498/503-504` 的 `64 * t as u16`（配置边界，P2-7）；`roster.rs` 槽位索引均由 `slot_of`/`free` 校验，未见可触发 panic 路径。`cargo fmt --check` / `clippy --workspace --all-targets -D warnings` / `test --workspace` 全绿（见 §0）。
- **报告 open 核对**（任务点名的 6 项）：`wb_data` 内容表对齐 open #1 ✓；`DeathCause/HazardKind/EnvKind/BattleId` 对齐 open #2 ✓；22 章消费 `LifeEvent`（缺 `EventLog/parent_event_id/text_key/args/tags/visibility`）open #3 ✓；07 `custody` 接入（`food_store` 占位）open #4 ✓；相位分组优化 open #12（§7 建议 ②）✓；生育力公式单位不一致校准 open #10 ✓（并正确指出 44 Q12 ≈10%/年 vs 注释 40%/年）。另披露 health 速率字面实现 #11、`Presence` 变体 #13、`gen`→`generation`/`born_tick:i64` #14、关系种类合并/`stance` 派生 #15、LOD `catch_up`/`expand` #9、继承五法 #7、婚配规则 #6、`LifeEventDef` RON/事务/`LifeEventBlocked` #5、`Persona/SkillSet/BeliefStore` #8。**未披露**：P1-1（且与 open #7“仅实现户主继承”表述相反）、P1-2（§3 称“顺延”，实际丢弃）、P2-1（Loaded 上限 spawn/birth 不查）、P2-2（迁居不扣路粮）、P2-3/P2-4/P2-5/P2-6/P2-9 等（详见 §5）。

---

## 5. 可合并性 —— **PASS（仅 `lib.rs` 文本冲突）**

- **基线**：`git merge-base main feat/i6-life == 5362bc0`；`main = 1736fc8`，`5362bc0..main` 含 `7fe50bf`(I3 wb_sim 合并)、`5988ad2`(wb_sim P1 修复：FreqSpec/INTEGRATE、时间轮)、`a7c7d46`/`e5deeba`(wb_path)、`410b7f1`/`43dca04`(wb_world elem)、`1736fc8`/`2ddd284`(wb_save) 等。
- **依赖稳定性**：`git diff --stat 5362bc0..main -- crates/wb_core crates/wb_api` **为空**——`life` 所依赖的 `PersonId/SettlementId/BuildId/AgentId/Tick/WorldSeed/FreqSpec/Stagger/SystemId/due/stream/StateHasher/Cell/Layer` 在 main 上零变化，静态核对合并后可编译（`life` 仅用 `wb_core`/`wb_api`，不引用 `wb_sim` 其他模块）。
- **冲突文件**：仅 `crates/wb_sim/src/lib.rs`。分支侧只加 3 行（`pub mod life;` 在 `pub mod freq;` 后；`pub use life::{LifeConfig, LifeState, tick_life};` 在模块表与 `pub use budget` 之间）；main 自 base 改了文件头文档（L1–34）、模块/导出段（`pub use budget/command/freq/phase` 增删符号，`Command/CommandKind/make_batch`、`phase_budget_1024_us`、`TICKS_PER_YEAR` 等）。预计 2–3 处文本冲突（文件头文档 hunk 与模块/导出 hunk），解决方式机械：保留 main 版本 + 追加 `pub mod life;` 与 `pub use life::{LifeConfig, LifeState, tick_life};`。`Cargo.toml`/`Cargo.lock`/`crates/wb_sim/Cargo.toml` 分支未改，3-way 自动取 main，**零冲突**；`crates/wb_sim/examples/bench.rs`/`results/run1.txt` 同（分支新增 `life_bench.rs`/`life_run*.txt`，不冲突）；`docs/I6_LIFE_REPORT.md` 新文件。
- **合并顺序建议**：(1) 先把 `main`（1736fc8+）merge/rebase 进 `feat/i6-life`，按上述方式解决 `lib.rs`，在分支上复跑 `fmt/clippy/test` 与 `life_bench`（确认 main 的 `wb_sim` 改动不触 `life`）；(2) 合并 `feat/i6-life` → `main`（或等主进程决定 i6 系列顺序；`i6-econ/i6-poli/i6-wx` 等同样只加 `pub mod`/`pub use`，先合 i6-life 或后合都只在 `lib.rs` 产生同型附加冲突，逐条保留双方导出即可）；(3) 若先合并 i6-life，修复 P1-1/P1-2 后打 tag。合并后建议清理 `crates/wb_sim/src/life/mod.rs:105-114` 顶部文档中“`P0 12 类最小触发`”措辞与 §3“顺延”表述（随 P1-2 修复同步更新报告 §3/open）。

---

## 6. 缺陷清单（P0 = 0；P1 = 2；P2 = 16）

| ID | 级别 | 位置 | 问题与证据 | 建议 |
|---|---|---|---|---|
| P1-1 | P1 | `events.rs:714-716` + `events.rs:759-822`（`816-820`） | `kill` 对**任意有户成员**死亡都调用 `inherit_in_household`，后者不判死者是否户主即改写 `h.head` 并输出 `Inherit`。外部复现：3 人户 head=1(22 岁)、elder=2(55 岁)、infant=3；杀 infant → head 变 2 且多 `Inherit(subject=2,target=3,55)`；杀 elder → head 变 1 再出一条 `Inherit`。与报告 open #7“仅实现户主继承”及 06 §2.6/§5.4（有遗产才触发）不符；长跑中污染编年史级事件与户主。 | `kill` 在 `h.head == victim` 时记 `was_head`，仅 `was_head`（或确有可继承财产）才调 `inherit_in_household`；非户主死亡不动 `head`、不发 `Inherit`。加测试：非户主死亡 `head` 不变且无 `Inherit`。 |
| P1-2 | P1 | `events.rs:1282-1310`（`1293-1296`）+ `mod.rs:358-361`；`tests.rs:1824-1840` | `LIFE_EVENT` 季评估上限 64 恒取 `alive_set` 最小 64 个 ID，其余只加 `deferred_life_evals` 后丢弃，无游标/补算；200 人×5 季实测 `evaluated=320, deferred=680`，同一批 64 人每季重复评估。默认 2,000 具名时 96.8% 个体永远不会通过评估器成婚/交友/入职/升迁/迁居，与 06 §4.5“超限 deferred 顺延”与报告 §3 不符。确定性/守恒不受影响。 | 在 `LifeState` 维护持久 `eval_cursor`（入 `state_hash`）：每季从游标起评估至 wrap，或把 64/季改为每 tick ≤64、100 tick 内覆盖全部 2,000 人；补测试：N>cap 连跑 2 季后所有存活者至少被评估一次。 |
| P2-1 | P2 | `roster.rs:502,552`；`mod.rs:889-892` | `spawn`/`birth` 恒置 `Loaded` 不查 `max_named_loaded`；复现 `max_named_loaded=2` + 5 spawn → `loaded_count=5`；已知 2,000 起会越限。 | `spawn_person`/`birth` 按上限落入 `Settled` 或超限计入 `deferred_lod`；补出生越限测试。 |
| P2-2 | P2 | `events.rs:1210-1213` | `do_migrate` 只校验 `food_store ≥ 2×人数`，出发/抵达均不扣减路粮（复现存粮 10 出发后仍 10）；06 §2.8 要求 transfer 到 caravan→途中 Consumed。 | 出发扣 `2×人数`（或 `food_store` 迁移到 caravan 占位字段），抵达余粮处理写清；补扣减测试。 |
| P2-3 | P2 | `mod.rs:1106-1310` | `state_hash` 未覆盖 `next_household_id`/`next_lineage_id`/`groups`/`cfg`。 | 追加写入上述字段。 |
| P2-4 | P2 | `mod.rs:371-386` | `due_with` 对所有系统硬编码 `SystemId::NEEDS`、`sym:""`；`due` 当前忽略 `sys` 故行为正确，但语义误导且未来脆弱；测试 t42 未发现。 | 传入真实 `SystemId`（NEEDS/FAMILY/MOOD/RELATION/REPRO）。 |
| P2-5 | P2 | `health.rs:555-576`；`mod.rs:687-688` | `determine_death_cause` 缺 06 §3.3 的“显式 `DamageCause` 优先”与 `Drowning` 档；`Unknown` 前无 `debug_assert!`（文档称调用方断言但未写）。 | 加 `explicit_cause: Option<DeathCause>`/`Drowning` 参数与 `debug_assert!(cause != Unknown)`。 |
| P2-6 | P2 | `health.rs:480-494` | `temp_q8` 每子步恒回写 37 ℃，未体现环境；`feels = ambient` 未叠加衣物/活动/饥饿修正（06 §3.3 `[设计初值]`）。 | 至少令 `temp_q8` 随 `feels` 限速逼近，或注明占位。 |
| P2-7 | P2 | `health.rs:490,498,503-504` | `64 * t as u16`：`t=ticks`（配置 `health_period`）>1023 时 u16 溢出 panic（debug）；默认 40 安全。且低于 6 ℃ 一个子步即满暴露。 | 用 `u32` 计算并 clamp；暴露增量按 06 `thermo.ron` 占位说明。 |
| P2-8 | P2 | `events.rs:485-487,625-627` | `FIRST_CHILD` 想法在受孕与分娩各加一次（`stack_max=1` 无实害，仅重置老化）。 | 只保留受孕或分娩一处。 |
| P2-9 | P2 | `health.rs:457-474` | 疾病无 40–100 tick 潜伏期；`infect` 立即 `COND_SICK` 并按 200–400 tick 病程。 | 加 `infect_tick`/潜伏状态或报告 open 写明。 |
| P2-10 | P2 | `needs.rs:301-313` | `Needs::get(Health)` 恒返回 `Q12_MAX`，不反映 `Person::health_q12`，API 易误用。 | 移除 `Health` 或返回 `Option`/文档强提示。 |
| P2-11 | P2 | `events.rs:279-327` | `create_household_with_lineage`/`add_to_household` 改 `p.home` 但不从旧户 `members` 移除（公开 API 误用会留悬空，`audit` 可捕获）。 | 迁移前自动 `remove_from_household` 旧户。 |
| P2-12 | P2 | `mod.rs:1005-1098` | `audit()` 不校验人口方程本身；`stats.joins/emigrations` 无任何递增点（恒 0）；`partner` 字段已死亡不校验。 | 存 `alive_prev` 或 `initial_population` 并校验方程；注明 join/emigration 未接。 |
| P2-13 | P2 | `relations.rs:100-128` | 关系边缺失 06 §1.6.2 的 trust/affection/fear/respect 四轴、`kinds` 位集、`stance` 迟滞 10/冷却 480、`last_shock_tick`；`lint_symmetry` 未按季调用。 | 已在报告 open #15 披露；后续里程碑对齐 06 字段。 |
| P2-14 | P2 | `mod.rs:91` vs `relations.rs:25` | `RELATION_DRIFT` 常量重复定义（同值 `0x5245_4C41_0001`）；`drift_all` 用 `relations` 侧，`salt` 模块侧未被引用。 | 统一为 `salt::RELATION_DRIFT`。 |
| P2-15 | P2 | `events.rs:1410-1425` | `marry` 考虑项 4 恒为 4096（近亲否决不可达）；候选仅按概率逐个判定，未实现“候选中按 p 加权抽 1”（报告 open #5 已列 RON 引擎缺失，但未点到此死代码）。 | 删死项或接入 `NotKin` 检查；后续补候选池加权抽签。 |
| P2-16 | P2 | `results/life_run*.txt` / 报告 §7 | 审校重跑 100k 边 `drift_all` 为 1.12 ms（报告 3 次 0.71–0.88 ms），其余同量级；计时环境敏感，报告已注明“非冻结阈值”，但表中 100k 行建议注明范围。 | 报告措辞/范围补充；正式基线空闲机复测（DR-06）。 |

---

## 7. 给主进程的裁决建议

1. **可合并**（无 P0、门禁全绿、确定性/守恒通过）；建议合并前在 `feat/i6-life` 上修 **P1-1、P1-2**（各约 5–15 行 + 新增 2 条测试）并顺手修 **P2-1、P2-2**，重跑 fmt/clippy/test + `life_bench` 后再合入 `main`；
2. 若时间不允许，也可先合并并在 `main` 上立即跟进修复（P1-1/P1-2 不影响确定性、存档格式与已有测试；当前 `main` 尚无 `i6-*` 消费方）；
3. 预算裁决：把 06 §4.5 的“06 份额 ≤0.10 ms”修订为 ≤0.18 ms（在 `BUD-CYC` 0.20/0.30 内）**或**要求后续按 `EV-P15` 做相位分组把 2,000 具名降到 ≤0.10 ms；`bench_mood_2000/health_2000` 目标 ≤0.05 ms 同步放宽至 ≤0.10 ms 或随相位分组收敛（报告 §7 建议合理）；
4. 合并顺序：先 `main`→`feat/i6-life` 解 `lib.rs` 冲突（仅 2–3 处，保留 main 导出 + 追加 `life` 两行），再合入 `main`；`Cargo.toml`/`Cargo.lock` 无冲突；与后续 `i6-*` 分支只在 `lib.rs` 产生同型附加冲突；
5. 跟踪 open：`wb_data` RON 表、`wb_core::death`/`HazardKind` 对齐、22 章 `EventLog` 消费、07 `custody` 接管 `food_store`、生育力公式单位校准（44 Q12 vs 184）、关系四轴/`kinds` 化、LOD `catch_up`/`GroupAgent::expand`。
