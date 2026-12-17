# I6 天气与灾害（`wb_sim::wx`）实现审校报告（task `i6-wx`，commit `a8074d7`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-wx`，分支 `feat/i6-wx`，commit `a8074d7`（父 `5362bc0` = `feat/i3-wbsim`；`git merge-base HEAD main == 5362bc0`，当前 `main` 为 `e557e4f`，较任务书送达时的 `68ad7c2` 又合入了 `feat/i6-life`）。
> 改动面：`crates/wb_sim/src/wx/{mod,params,weather,hazard,schedule,tests,bench}.rs`（8,507 行）、`crates/wb_sim/src/lib.rs`（+7，78 行）、`crates/wb_sim/results/wx_run{1,2,3}.txt`（32×3）、`docs/I6_WX_REPORT.md`（265 行）；未动 `Cargo.toml`/其他 crate/根配置。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（`C-02/SYS-0015/0016/008B`、`C-01/FLAG-02`、`C-03/SAVE-16`、`C-04/ENV-01/STG-2A`、T-10）；草案 `21-天气灾害与神话神力.md`（R1 稿，含 Ideas 回填）与 `21-…fusion-notes.md`（§1/§2/§7）；`prototype-results-weather-elem.md` 与 `prototype/weather-elem-bench/src/weather.rs`；`09-寻路与空间索引.md` `DIR8`；`docs/DEV_STANDARDS.md`、`docs/TESTING.md`。
> 审校方式：只读审查全部源码/测试/基准/报告；在 worktree 内独立运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、release 基准一次（`CARGO_TARGET_DIR='E:\rust\target-review-wx'`，未写 C 盘）；只用 `git show/diff/merge-tree` 做只读合并面分析；未修改代码、未做 git 写、未访问 `repos/`。复核后 worktree `git status --short` 为空。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），无 P0；2 条 P1（其中 P1-1 为逻辑缺陷、建议合并前修）+ 1 条 21 章/原型级契约问题（P2 合同备注）+ 16 条 P2。** 13 种 `WeatherKind`/14 种 `HazardKind`、`weather.ron` 等价 13 行参数表与 10 行 `CELL_PARAMS`、`WeatherState`（13 字段）/`WeatherCell`（≤24，Q4 定点 8 tick 平流）、只改 `moist`/`SNOW` 的格级效果、7 态 `HazardPhase` FSM（Warning 随机提前量、Active 线性衰减、6 类最小效果经 sink 通知）、`TimingWheel` 排程、`BudgetGuard` 记账、`stream(seed, SystemId, entity, tick, SaltTag)` 确定性、双实例 10,000 tick 一致、`#![forbid(unsafe_code)]`/零外部依赖/非测试路径无 panic 均已落地且逐项可核对；`T-WX-M-21-01` 用**真实 `WorldMap`** 逐字段断言只改 `moist` 与 `FLAG_SNOW`，含金量高；基准结论**诚实未称达标**，确定性计数跨进程逐字复现。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 21 章 / R0 v0.3.1 一致性 | 7.8 | 枚举/参数表/字段/FSM/6 类效果对齐良好；**P1-1 半活跃块错相实为每块 400 tick 一次**（报告称 40 tick/等价）；**P1-2 Clear/Cloudy/Overcast 自然生成概率 0/0/200‰ vs 21 章 5%**（报告称 50‰）；SnowPack 归属/阈值、Wildfire 入表、类型暂驻 `wb_sim` 等 6 处已如实登记 open。 |
| 2. 确定性 | 9.5 | 全整数/查表；随机唯一入口 `wb_core::rng::stream` 五参 + 固定 `SaltTag`；`BTreeMap`/升序 `Vec`；无浮点/墙钟/镜头；双实例 10k tick 三路哈希一致（实跑通过）。小偏差见 P2-4（雷击 entity=0 vs `weather_id`）。 |
| 3. 基准与可复现 | 7.3 | 框架/口径正确（3 rep 中位、warmup 40、`effect_tick = tick%10==0`、FlatSink 隔离模块开销）；计数完全复现；我独立复跑：天气 0 体 0.047 µs、24 体 mean 42.8 µs / effect P95 **509 µs**（仍 3.9× 超 0.13 ms）、灾害 5/20/100 P95 167/247/301 µs、100 个 deferred **6,831,424** 精确一致、集成 P95 389 µs。天气 24 体 effect 子帽**未达标已如实披露**（open-3）；报告宣称的 3 次中位范围与 `wx_run*.txt` 逐项吻合。 |
| 4. 测试质量与门禁 | 8.3 | 28 测（+1 `#[ignore]` 基准）覆盖参数表、平流/折返/风、WorldMap 只写约束、错相/上限、融雪、上限/校验、预算、自然生成、雷击、FSM 五类、随机提前量、衰减、效果、取消链、时间轮、10k 双实例、龙卷风路径；fmt/clippy/test 全绿（`wb_sim` 93 passed + 1 ignored）。缺口见 P2-14（复抽/epoch/manual/季节分布/概率未测；错相测试为同式自证未发现 P1-1）。 |
| 5. 可合并性 | 8.8 | 与 `main`（`e557e4f`）仅 `crates/wb_sim/src/lib.rs` **1 处冲突**（wx re-export 块 vs main 注释/`use` 行）；其余 11 文件全为新增无冲突；wx 用到的 `BudgetGuard`/`TimingWheel`/`wb_core` ID 与 rng/`wb_world::WorldMap` API 在 main 均存在。见 §9。 |
| **总评** | **8.0 / 10** | 可合并；建议合并前修 P1-1（错相公式）、P1-2（生成概率 + 报告），并修 P2-1（重复 `f_lut` 初始化）。 |

**门禁复核（本审校实跑，只读）**：`cargo fmt --all -- --check` → 0；`cargo clippy --workspace --all-targets -- -D warnings` → 0（0 warning）；`cargo test --workspace` → 0（`wb_sim` **93 passed / 0 failed / 1 ignored**，其中 `wx::tests` 28/28 全过；其余 crate 全过）；`cargo test --release -p wb_sim --lib wx::bench -- --ignored --nocapture` → 0（1 passed，0.81 s）。

---

## 1. 检查项结论表

| # | 检查项 | 结论 | 关键位置与说明 |
|---:|---|---|---|
| 1 | 13 `WeatherKind` / 14 `HazardKind`（判别值、名称、预留/投影标记） | **PASS** | `params.rs:20-47, 51-65, 601-630, 634-649, 708-722`；与 21 章 §1.4 L86-93 逐字一致（含 `Gale=8`、`Blight=12`、`Wildfire=13`）；测试 `tests.rs:241-316, 1196-1276`。 |
| 2 | `weather.ron` 等价 13 行参数表 + 10 行 `CELL_PARAMS` | **PASS** | `params.rs:166-414` 13 行与 fusion-notes §1.1 表逐字段核对全部一致（含 `sight_q12` 4096/3891/3686/1843/3277/2867/1638/2662/3686/4096/3686/4096/1434、季节权重、`duration_min/default/max`、`ease`）；`params.rs:451-542` 10 行与 §1.2 `cells` 一致。无 `assets/weather.ron` 文件（数据层未建，报告 open-1 已披露，属可接受的编译期常量等价）。 |
| 3 | `WeatherState` / `WeatherCell`（≤24、8 tick 平流、只改 moist/雪位） | **PASS（P2 小偏差）** | 字段 13 个与 21 §2.2 一致（`weather.rs:160-188`）；`WeatherCell` 含 `cx_q/cy_q` 与 12 个 21 章字段（`:271-301`）；上限 24 / 自然 16 / 校验（`:608-653`）；平流 8 tick 门控 + 定点换算（`:659-707`，8 m/s→13 Q4=0.8125 格/8t≈0.8 ✓）；`advance_weather_state` 缓动/季节抽签/风/阵风/气溶胶（`:1240-1296`）。偏差：`r=1..=192`（21 章 `4..=192`，P2-10）、初始风向随机（P2-5）、`Drought/HeatWave` 覆海强度减半未实现（P2-11）。 |
| 4 | 只写 `moist`/`SNOW`、不改 `shadow`/基值——`WorldMap` 断言是否真实 | **PASS** | `tests.rs:636-734` 用 `WorldMap::new(64,64)` 填满 biome/resource/elev/water/moist/temp/veg/tree/flow/stage/owner/road/fire 后快照 400 tick：逐格断言除 `moist` 与 `FLAG_SNOW` 外 11 项逐字节不变、寒冷区 `is_snow` 置位/暖区不置位、双实例逐字节一致；`tests.rs:2812-2888` 再有 500 tick 真实 sink 集成。适配器只调 `WorldMap::set_moist`/`set_flag(Flag::Snow)`（`weather.rs:1611-1651`）。**真实有效**。 |
| 5 | Hazard FSM（7 态/Pending→…→Done/Warning 随机提前量/强度衰减/6 类效果） | **PASS** | `hazard.rs:1472-1530`（`tick_hazard`）、`1544-1568`（进入 Warning 抽 `[warn_min,warn_max]`、Active 线性衰减 `/active_ticks`、火山 `Swell/Erupting/Cooling`）；6 类效果 `hazard.rs:960-1308` 全经 `HazardSink` 通知、无热层直写；取消链 `:1414-1454`。测试 `tests.rs:1281-1526, 2066-2362, 2445-2520`。P2：Wildfire 入表 vs 21 章仅投影（已披露，P2-13）；`rng <=` 偏 1（P2-16）；地震/火山等时长/参数为自拟 `[设计初值]`（`HazardDef` 无 21 章逐项表，报告称“对齐”略宽）。 |
| 6 | `TimingWheel` 调度 | **PASS** | `schedule.rs:17-21`（`0x0015/0x0016/0x008B` 直接取 `SystemId::raw()`）、`:34-46` 负载打包、`:53-162` 六函数、`:166-179` 解码/过滤；测试 `tests.rs:2524-2632` 验证天气周期 5/2 条、余震 45/125/245 解码、子龙卷 120、`Full` 传播。 |
| 7 | `BudgetGuard` deferred | **PARTIAL** | `step_weather`（`weather.rs:1528-1576`）8t 步/生成 1 单位、平流按体数 `try_consume`，不足 `defer`；`HazardTable::step`（`hazard.rs:808-913`）每灾害 `take=min(want, remaining)`、差额 `defer` + `BudgetExceeded` 事件、单 tick ≤4096。测试 `tests.rs:1005-1066, 2367-2441`。**局限**：两边“顺延”均为**记账**而非真正跨 tick 重排/续做（丢弃未做部分只累加 `deferred`）；天气 `apply` 更是先做完再事后记账（有 `COVER_CHUNK_CAP` 兜底所以有界）。报告 §4.2 描述与代码一致，但 21 §7.1 的“顺延（不静默丢）”只做到“不静默”，未做到“续做”（P2-7）。 |
| 8 | `stream(seed, SystemId::WEATHER/HAZARD/WIND, entity, tick, salt)` | **PASS（P2）** | 全部随机调用点经 `wb_core::rng::stream` 5 参 + 固定 `SaltTag`（`params.rs:1091-1154`，31 项 `0x5758_0001..0026`，追加式）；无 salt 计数器、无全局 RNG、无浮点。偏差：自然雷击流用 `entity=0` 而非 21 §7.3 表的 `weather_id`（`weather.rs:1101-1107`，P2-4）；`SaltTag` 未落 `wb_data/salt_tags.ron`（open-1 已披露）。 |
| 9 | 双实例 10,000 tick 一致 | **PASS** | `tests.rs:2639-2755` 脚本化世界每 800 tick 轮换 6 类灾害 + 3 个天气体，每 250 tick 比较天气/灾害/地形哈希，10,000 tick 双实例全等且计数器相等；实跑通过。`hash_weather_into/hash_hazards_into` 覆盖 16C 权威字段（缓存/计数不入哈希）。 |
| 10 | `SnowPack` 缓存归属/阈值冲突 | **PARTIAL（已披露）** | 实现在 `Weather.snow_pack`（分块 `BTreeMap<block,[u8;1024]>`，`weather.rs:432-514`），`HazardTable.snow_pack` 保留未用（`hazard.rs:528`）；阈值取 fusion-notes “≥1”而非 21 章 §2.4 正文“≥2”（报告偏差 #14/open-2、#6/open-7 如实登记）。语义上 `temp_at≤0` 累积、`temp_at>0` 每 40t −1 并清 `SNOW` 与条目、缺失按 1 处理均正确。 |
| 11 | `Wildfire` 投影 vs FSM | **PARTIAL（已披露）** | 21 章 §3.1 规定 `Wildfire` 仅 `Cue::Hazard` 投影、不入 `Hazards.list`；本实现按任务书提供最小 FSM（`hazard.rs:960-997`，`rng < 250+speed/2 ‰` → `ignite(350, Ember)`、`moist −8`、`wildfire_wind` 通知），并用 `is_cue_only()`（`params.rs:714-716`）与 `HAZARD_ID_VIRTUAL_ID`（`hazard.rs:46`）标记，报告偏差 #2/open-4 已披露待裁决。 |
| 12 | 半活跃块错相与 `%4` 差异 | **FAIL（P1-1，报告不实）** | `weather.rs:966-991` 的公式实际使每个半活跃块**每 400 tick 才处理一次**（见 §3/P1-1），而非报告所称“等价每块每 40 tick 一次”；同时 21 章 `b%4 == (tick/40)%4` 在 `tick%40==0` 下为每块 160 tick。测试 `tests.rs:768-776` 复用了同一错误式，未捕获。活跃块公式与 21 章 §2.6 逐字一致（但该公式本身使每块每 100 tick 才处理一次，见 P2-8）。 |
| 13 | 28 测试质量 | **PASS（缺口见 P2-14）** | 28 个测试均具实质断言（非烟雾），逐一对应报告 §6 表；fmt/clippy/test 实跑全绿。缺口：未测 `advance_weather_state` 重抽/排除当前/`epoch`/`manual` 冻结、T-WX-01 季节分布、T-WX-02、Clear/Cloudy/Overcast 概率、`Inland8`、半活跃长周期节拍；错相测试是“同式自证”。 |
| 14 | 基准可复现与诚实性（含天气 24 体 effect 超 0.13 ms 3–5×） | **PASS（未达标如实）** | 报告 §7.2 全部数字与 `wx_run1..3.txt` 逐项核对一致（中位数取法正确）：天气 0 体 0.033–0.040 µs；天气 24 体 mean 34.4/43.3/33.5 µs、effect P95 413.6/676.0/404.0 µs（超 0.13 ms 3.1–5.2×，**明确写未达标**，open-3）；灾害 5 个 P50 49.2/51.8/58.3、P95 70.2/92.3/85.3；20 个 P50 44.9/37.7/45.5、P95 217.7/203.2/227.5；100 个 P50 214.1/204.9/225.4、P95 375.7/299.3/321.3，deferred 6,831,424；集成 P95 446.5/399.0/436.3 µs（2a 常规 300/峰值 600，报告写“约 1.3–1.5× 常规、低于峰值”，未称达标）。**本审校复跑**见 §7。 |
| 15 | `#![forbid(unsafe_code)]`、零外部依赖、无 panic | **PASS** | `lib.rs:36`；Cargo.toml 未改；非测试模块无 `unsafe`/`unwrap`/`expect`/`panic!`/`Instant`/`f32`/`HashMap`（仅 `debug_assert!(den>0)` `weather.rs:49` 与编译期 `const` 断言 `hazard.rs:1962-1970`）；`below(0)` 在 `wb_core` 返回 0 不 panic。 |
| 16 | 报告 open 诚实 | **PARTIAL** | 12 条 open 清单与偏差表 #1–#15 覆盖主要问题（性能未达标、SnowPack 阈值/归属、Wildfire、budget、雷击公式、类型归属）且诚实；但 §3.2 的“晴/多云/阴 50‰”与 §3.3/§8#4 的“等价每块每 40 tick 一次/等价频次”**与代码事实不符**（P1-1/P1-2）；§7.3 行数/规模数字与文件一致。 |
| 17 | 可合并性（基于 `5362bc0`，main `e557e4f`） | **PASS（1 处冲突）** | 见 §9。 |

---

## 2. 参数表与契约逐项核对要点

- **`WEATHER_DEFS` 13 行**（`params.rs:166-414`）：逐行对照 fusion-notes §1.1，13×16 字段全部一致；`kind`/`id` 与枚举 `as_str()` 一致（`params.rs:96-111`）。`storm` 仅 `Thunderstorm=255`、`fog` 仅 `Fog=200`（`params.rs:311, 236`）与 21 §2.4/表一致。
- **`HAZARD_DEFS` 14 行**（`params.rs:769-1008`）：21 章有明确值的项均对齐（地震 70..=225/默认 100/active 1/work 2048/cue 1500；火山 pending 4/Swell 60/active 200+500s/Cooling 400/radius 15..=65/cue 1450；龙卷 11..=35/cue 2500/work 256；陨石 10..=80/默认 35/cue 4000/pending 10；瘟疫 radius 0..=0；雪崩/滑坡 cue 2000；`MAX_HAZARDS=32`、`HAZARD_BUDGET_CELLS_PER_TICK=4096`、`WILDFIRE_CUE_MIN=16` 等常量 `params.rs:1011-1085`）。其余各 kind 的 `pending/warn/active/waning/recover/work_per_tick` 为 21 章未给的 `[设计初值]`（自拟，合理但报告宜标“自拟初值”而非仅“对齐”）。
- **`WEATHER_KIND` / `HAZARD_KIND` 判别值**：`#[repr(u8)]` 与 21 §1.4 逐字一致；`from_u8` 越界 `None`；编译期断言 `HAZARD_DEFS[i].kind as usize == i`（`hazard.rs:1962-1970`）。
- **类型归属偏差（已披露）**：21 章原拟 `wb_core::{weather,hazard}` 与 `wb_world::{weather,hazard}`；本任务范围禁改，暂驻 `wb_sim::wx`，命名/语义可迁（报告偏差 #1）。
- **ID 宽度偏差（已披露）**：21 章文中 `HazardId(u32)`/`WeatherId(u16)`；实现用 `wb_core` 现行 `u64` newtype（偏差 #7，对齐 `O-21-02`）。

---

## 3. 天气系统审阅

### 3.1 全局态与平流（PASS）
- `WeatherState::initial`（`weather.rs:193-223`）：`stream(WEATHER,0,0,WeatherInit)` 先抽 `kind`（第 0 季权重），再同流抽 `left∈[min,max]`；风初值取自 `stream(WIND,0,0,WindDir).below(360)`；各分量初始化为目标值。与 21 §2.3(A) 一致（风初值偏差见 P2-5）。
- `advance_weather_state`（`:1240-1296`）：`left<=8` 重抽（`pick_seasonal` 排除当前，仅当其余权重全 0 时回退允许当前，`:1175-1215`）；`cloud/precip/storm/fog/air_temp_c` 整数缓动（`k=max(1,|d|×ease/1000)`，`precip` 上升用 `ease/2`）；`air_temp` 目标 `clamp(temp_c − aerosol/64, −30, 30)`；`wind_mps = clamp(8×wind_mult×gust/1e6)`，`gust=850+300×sin_lut_64(tick)/1000`（64 项 LUT `:89-100`）；每季 ±30° 漂移 + `aerosol −8`。与 21 §2.3 逐条一致。
- `advect`/`advect_now`（`:659-707`）：仅 `tick%8==0`；`step_q4=(mps×adv×32+5000)/10000`（8 m/s→13 Q4，约 0.81 格/8t）；16 向 `WIND_LUT_Q8`；越界反射位置并翻转 `vx/vy`；`cx/cy` 四舍五入。测试 `tests.rs:426-521` 验证 8t 门控、位移、左右边界折返（实测 `wind 20 → 32 Q4`）。
- `wind_sample`（`:885-910`）：块级 ±30° 摆动 `stream(WIND, (bx<<32)|by, tick>>7, WindWobble)`；`dir8_from_deg = ((deg+22)/45)%8` 与 09 章 `DIR8`（0=E,2=S,4=W,6=N）一致；但 doc 注释与测试注释写成“0=北”且测试数据 `dir_8: 2, dir_deg: 0` 自相矛盾（P2-3，代码本身正确）。

### 3.2 局部天气体自然生成（P1-2）
- `try_spawn_natural`（`weather.rs:794-838`）：`Clear|Cloudy => return 0`，`Overcast => Fog`，其余按 `cell_params(kind)`；`roll = rng.below(1000)`，`roll >= cp.spawn_permille` 拒绝。因此实际概率：Clear/Cloudy **0**、Overcast→Fog **200‰ (20%)**、Gale 200‰、其余按表（极端类 2‰）。
- 21 章 §2.3(B)（`21-天气灾害与神话神力.md:204`）：“降水/风暴类 20%，**Clear/Cloudy/Overcast 5%**，HeatWave/ColdWave/Drought 2‰”；fusion-notes `:75` 也写“晴/多云/阴 5% 不进表”。
- 报告 §3.2（`docs/I6_WX_REPORT.md:65`）却写“晴/多云/阴 50‰ 且不生成/阴→雾”，与代码（0/0/200‰）不符。→ **P1-2**：要么实现 50‰ 的 Clear/Cloudy/Overcast 分支（Overcast→Fog 用 50‰ 而非 Fog 的 200‰；Clear/Cloudy 由 21 owner 明确生成何物或明确不生成），要么列入偏差/open 并改正报告。测试 `tests.rs:1069-1118` 仅覆盖 Rain。
- 其它：`WetOrCoast`（`water>0 || moist>=110`）、`Inland8` 近似（`!wet`，未接 03 `dist_coast`，open-9）、`Cold` 用 `temp_base + air_temp_c <= 0`（未含季节偏移，已披露）；重试 ≤4 次、失败计 `cells_dropped`、半径/ttl/intensity 按范围抽签（`160+rng.below(96)`）与报告一致。

### 3.3 覆盖块与格级效果（P1-1 + P2 若干）
- `rebuild_covered`（`weather.rs:710-784`）：以“圆外接块盒 ∩ 块”判定覆盖，权重取块中心 `intensity × falloff_q8(切比雪夫 1−d²/r²)`；`>64 → covered_active`，否则 `covered_dormant`；升序去重。无除法热路径：`apply_block` 用倒数乘 `f_lut`（`:1402-1424`）。
- `apply`（`:919-998`）：
  - 活跃块：`tick%10==0`，`phase10=(tick/10)%10`，处理 `b%10==phase10` 的 `covered_active`，`ticks=10`，单窗口 ≤`COVER_CHUNK_CAP=128`，超出记 `cover_blocked`（测试 `tests.rs:739-781`）。
  - **半活跃块（P1-1）**：`:966-991` 在 `b%10==phase10` 之外再加 `((q - qb)/10).is_multiple_of(4)`（`q=tick/10, qb=b%10`）。因外层已保证 `q%10==qb`，该式化简为 `(tick/100)%4==0` → 每个块在 `tick = 10*(b%10) + 400m` 被处理，即**每 400 tick 一次**。21 章 §2.6 的 `b%4 == (tick/40)%4`（在 `tick%40==0` 执行）为每块每 **160 tick** 一次；报告/代码注释/偏差 #4 声称“每块每 40 tick 一次、等价频次”均不成立（实际比 21 公式慢 2.5×、比宣称慢 10×）。测试 `tests.rs:768-776` 用同一公式计算期望，故未暴露。**建议**：按 `b%4 == (tick/40)%4` 独立分相（在 `tick%40==0`），或把 10 相位访问改为每 10 tick 可命中（见 P2-8 的合同问题）后再取每 4 次；并补一条跨 800 tick 的每块处理次数断言（期望 21 公式下每块 5 次/800t 或按裁决）。
  - **活跃块频率合同备注（P2-8）**：21 章公式本身使每块每 100 tick 才处理一次（`ticks=10` → 实际 0.1/40t 满权重），与正文“活跃块每 10 tick、半活跃 40 tick”及原型注释“每块每 10 tick 一次、权重 10/40”相差 10×；原型 `prototype/weather-elem-bench/src/weather.rs:376-383` 同为该式。实现忠实于公式，但有效湿度/降水速率只有正文口径的 1/10，需 21/13/R0 裁决（若按正文，`phase` 应为 `tick%10` 或每块每 10 tick 分相位）。
- `apply_block`（`:1345-1511`）：选块中心得分最大天气体（跳过 `moist==0 && snow==0` 的 Cloudy/Overcast），逐格 `w_cell=(bint*f)>>8`，与 `g_w=intensity×350/1000` 比较取大，按来源取 `d_m/d_s`；`dm=round_shift(d_m*w, shift)`（ticks=10→shift 10，40→shift 8，等价 `round(Δ×w×ticks/(40×256))`）；`clamp(moist+dm,0,255)`；雪 `temp_at<=0` 时累加至 0..=3，`nd>=1 && !cur_snow` 调 `set_snow(true)`。只调 `set_moist`/`set_snow`。
  - P2-9：21 §2.5 伪代码为“逐格 `strongest_cover(cells, cell)`”，实现为块中心选一（报告已注明）；且当块仅被零增量天气体（Cloudy/Overcast）覆盖时 `best=None` 直接返回，全局天气的弱效果也被跳过。
  - P2-1：`:1409-1424` 对 `f_lut` 做了两次完全相同的 `let mut f_lut = [0u16; 256]` 初始化（前一份被立即遮蔽，死代码/双倍循环；clippy 未报因通过 `iter_mut` 写入）。应删前一份。
- `melt_sweep`（`:1000-1087`，每 40t、上限 512 个非零条目、旋转块游标、`temp_at>0` 深度 −1、归零删条目并 `set_snow(false)`）正确；但 1024² 场景 15.6 万雪格需约 12k tick 才能全扫一遍（报告偏差 #5/open-6 披露，P2-12）。
- 自然雷击（`:1089-1158`）：`storm>128` 每 8t 递减 `cd`；归零重装 `25+rng.below(70)`（偏差 #12/open-10：21 章原式量纲得 1–6 tick，已披露）；候选 Thunderstorm 且 `intensity>96` 按 `WeatherId` 升序加权；半径内 ≤4 次圆内/界内/旱地+植被采样；`lightning(x,y,900)` 通知。不读镜头（测试 `tests.rs:1123-1188` 双实例序列一致、落点在活动体半径内）。P2-4：流 entity 用 0 而非 `weather_id`；`WorldMap` 适配器未覆写 `lightning`（默认空操作），真实 `WorldMap` 集成下自然雷击会被静默丢弃，待 04 火系统接入。
- `step_weather`（`:1528-1576`）：`guard.begin_tick()`；8t：全局(1)→40t 生成(1)→平流/旱地衰减/老化（按天气体数一次性 `try_consume`，不足整步 `defer(work)`）→脏则重建覆盖；随后 `apply`（处理块数事后记账）。预算语义见 §1 项 7。
- `WeatherSink`（`:1582-1651`）：`WorldMap` 适配实现只读 6 查询 + `set_moist`/`set_flag(Snow)`；`set_moist` 忽略 `Result`（坐标由调用方保证界内，可接受）。

---

## 4. 灾害系统审阅

### 4.1 FSM 与引擎（PASS）
- `tick_hazard`（`hazard.rs:1472-1530`）：
  - `Pending`：`phase_left -= 1`，归零 → `enter_warning`（在进入 `Warning` 的这一 tick 抽 `warn_ticks`，`stream(HAZARD, id, tick, HazardWarn)`，`warn_min..=warn_max`）；`pending_ticks==0` 的种类首 tick 即由 Pending→Warning 并发 `Cue`（`step` 中 `to==Warning` 分支，`:836-853`，`radius=cue_radius`，`remaining_ticks` 含后续阶段）。
  - `Warning`：倒计时归零 → `enter_active`（`active_ticks=active_duration(kind, peak)`、`strength=peak`、`seq=0`、火山 `Erupting`）。
  - `Active`：每 tick `phase_left-=1`，`strength = peak × phase_left / active_ticks`；`phase_left==0 || strength==0` → `Waning`（火山 `Cooling`）。进入 Active 当 tick 即执行一次效果；`active_ticks` 计数与测试 Volcano 600→500 tick 相符。
  - `Waning → Recover → Done`；`Done/Cancelled` 终态不再推进（`age` 也不变）。
- `HazardTable::step`（`:808-885`）：`begin_tick`；按 `HazardId` 升序（列表天然按插入升序）逐一 `tick_hazard` → 发 `PhaseChanged`/`Cue` → 按阶段：Active（6 类有持续效果）/Waning（Flood·Tsunami 退水、Volcano 冷却）按 `take_budget` 批准量执行；`Done/Cancelled` 立即 `finalize_owned`；末尾 `retain` 非终态。`in_flight/in_active/in_waning/cells_processed/budget_exceeded/deferred/cues/ended/cancelled` 统计与报告一致。
- 取消链（`:795-806, 1414-1454`）：`cancel` 置 Cancelled；下一次 `step` 对终态项 `finalize_owned(cancelled=true)`：清 `flood/lava` 自有条目并逐个发 `flood_changed(0)/lava_changed(0)`，把直接 `Chain{parent}` 子项置 Cancelled（子项轮到自身时再 finalize 并递归其子），发 `Cancelled` 恰一次；测试 `tests.rs:2445-2520` 验证父+子 `cancelled=2` 且事件顺序 `[parent, child]`。
- 触发/换算纯函数（`:1572-1711, 1658-1696, 1776-1779`）：`active_duration/waning_duration`、`cue_radius`、`tornado_stride_cells`、`quake_jolt_dm`、`flood_transfer_dm`、`magnitude_to_strength`、`should_trigger_{tsunami,avalanche,landslide,river_flood}`、`tsunami_height0_dm`、`volcano_erupt_ticks`、`aftershock_strength` 均齐全且有边界测试（`tests.rs:1734-2061`）。

### 4.2 6 类最小效果（PASS，含 P2）
- Wildfire（`:960-997`）：每 tick `wildfire_wind(id, dir, speed)`；每次采样 `moist_delta(-8)`；`rng < (250 + speed_x10/2)‰`（代码 `<=`，P2-16）→ `ignite(350, Ember)`。
- Flood（`:999-1044`）：圆内采样陆地格（跳过水格），`flood[key]={depth 8..=23, ttl 40, source}`（≤4096），`flood_changed(depth)`；Waning 按 `Cell`（行主序 `y,x,layer`）升序每格深度 −1，归零删并通知 0；Done 清空自有项。
- Tsunami（`:1046-1107`）：`seq+1` 切比雪夫环带，`h = H0×(r−d+1)/(r+1)` 钳 4..=48；水格或 `elev ≤ h` 写 `flood{h, ttl 60}`；逐 tick 推进 `seq`。
- Volcano（`:1109-1178`）：火口 `max(2,r/4)` 采样写 `lava{heat:255, owner}`（≤4096）；每 tick 以 `160×(0.5+s)‰` 向 `0.5r..2.2r` 抛火山弹 `ignite(600, VolcanoBomb)`；Waning 每访问 `heat−16`，归零删除并通知 0；Done 清空。
- Earthquake（`:1180-1211`）：单 Active tick 采样 ≤`work=2048` 格，`u01=below(1000)`，`jolt=clamp(round((u01−450)×strength/35000), ±12)`，`quake_jolt(x,y,jolt)`。
- Tornado（`:1213-1308`）：路径在 spawn 时预生成（`generate_tornado_path` `:1717-1762`，朝向 1/256 圈整数更新 `Δ/4 + wander×35/100`，16 向 LUT，越界截断）；每 8 tick 前进一步，下一步越界或 `water>0` → 立即 `PhaseChanged Active→Waning`（离岛停止）；每 tick 采样 `take` 格发 `moist_delta(-1)` 与 `tornado_cell(x,y,core=d≤0.55R,strength)`。
- 其余 8 类（Hurricane/Meteor/Plague/Locust/Avalanche/Landslide/Drought/Blight）仅 FSM + 参数校验（`Blight` 拒绝），与报告 §4.3 一致。
- P2-6：`generate_tornado_path` 用 `steps=(def.active_ticks/8).clamp(1,64)`（固定 10 步）而非 21 §3.6 的 `steps = ttl / 8`（ttl 50–600），`ttl` 不参与路径长度，`TORNADO_TTL_MIN/MAX` 仅被测试引用。
- P2-15：`step` 每 tick 构造 `ids: Vec<HazardId>`（`:816`）并线性 `position` 查找（O(n²)）；`take_budget` 见 P2-7。

---

## 5. 调度 / 预算 / 哈希（PASS）

- `schedule.rs`：常量、负载打包/解码、六函数与 `wx_ops_from` 均按 21 §7.3/`C-02/WHEEL-01` 实现；`SystemId::WEATHER.raw()==0x0015`、`HAZARD==0x0016`、`WIND==0x008B` 已由测试 `tests.rs:2622-2624` 断言。
- `hash_weather_into`（`weather.rs:1654-1714`）：`width/height/state 13 字段/next_id/cells 全字段(含 cx_q/cy_q、source、last_cue_epoch)/snow_pack 非零格/ melt_cursor`；不含缓存/计数器。`hash_hazards_into`（`hazard.rs:1782-1833`）：`list` 全字段（含 `phase_left/warn_ticks/active_ticks/affected_cells/salt/strength_peak`、`origin`、`data` 全变体含龙卷路径）+ 四张稀疏表；不含 `BudgetGuard`/计数器/limits。P2-18：`melt_cursor` 属派生游标、`width/height` 属地图元数据，是否入 `world_hash` 宜与 12/21 §7.4 清单再对齐。
- 确定性实测：`t0_wx_hash_dual_instance_10000_ticks` 通过；10k 内发生自然生成/到期、灾害结束等非平凡事件（`ended_total > 0` 断言）。

---

## 6. 测试质量（PASS，缺口 P2-14）

- 28 测全部在 `tests.rs`，与报告 §6 表格一一对应，实跑 28/28 通过；断言具体（枚举判别值/表值抽查、定点位移数值手算、边界折返、真实 WorldMap 逐字段、上限拒绝码、预算欠账精确值、雷击落点约束、FSM 全阶段序列、Warning 分布与固定火山 60、衰减单调与 500 tick、触发器边界 2399/2400 与 449/450、六类效果事件/稀疏表范围、取消链、时间轮顺序与负载解码、10k 双实例、零尺寸安全、龙卷风路径偏下风与越界截断）。
- 缺口（P2-14）：
  1. 无 `advance_weather_state` 的到期重抽、排除当前 kind、`epoch+1`、`manual` 冻结、季节权重分布（T-WX-01）测试；`T-WX-02`（manual+Clear 无自然雷击/生成）未单测。
  2. 自然生成仅测 Rain（湿地/干地），未测 Clear/Cloudy/Overcast 5%（故 P1-2 漏网）、2‰ 极端类、`Inland8` 近似、`Cold` 约束。
  3. 错相测试 `tests.rs:768-776` 用与实现相同的表达式计算期望，属自证；应改为对照 21 §2.6 闭式并跨 ≥400 tick 统计每块访问次数（可捕获 P1-1）。
  4. 无 `SnowPack` 块回收后 `len()`/`for_each` 与 `SNOW` 不一致的不变量测试（非覆盖块外部清位场景）；无 `melt_sweep` 游标跨块轮转测试。
  5. 无 `Weather::apply` 中“全局 Rain 覆盖 Cloudy 天气体块”的边界测试（P2-9）。

---

## 7. 基准复核（本审校实跑一次 release，`E:\rust\target-review-wx`）

命令：`cargo test --release -p wb_sim --lib wx::bench -- --ignored --nocapture`（1 passed，0.81 s）。与 `wx_run1..3.txt` 及报告 §7.2 对照：

| 场景 | 报告 3 次中位（run1/2/3） | 本审校复跑（单次 3 rep 中位） | 结论 |
|---|---|---|---|
| 天气 0 体 mean | 0.033 / 0.040 / 0.036 µs | 0.047 µs | 同量级 ✓ |
| 天气 24 体 mean | 34.4 / 43.3 / 33.5 µs | 42.8 µs | 同量级 ✓ |
| 天气 24 体 effect P95 | 413.6 / 676.0 / 404.0 µs | **509.2 µs** | 仍 3.9× 超 0.13 ms；**未达标诚实** ✓ |
| 天气 24 体状态计数 | cells=24, active=374, dormant=222, blocks=1763, blocked=0, snow_pack=155836 | **完全相同** | 确定性计数逐字复现 ✓ |
| 灾害 0 个 mean | 0.032 / 0.051 / 0.030 µs | 0.030 µs | ✓ |
| 灾害 5 个 P50 / P95 | 49.2–58.3 / 70.2–92.3 µs | 57.9 / 166.9 µs | P50 同量级；P95 偏高（本机本轮有负载，max 2.78 ms）；状态计数 cells_processed_total=125476、ended=12、flood=797、lava=596 完全一致 ✓ |
| 灾害 20 个 P50 / P95 | 44.9–45.5 / 203.2–227.5 µs | 40.8 / 246.5 µs | 同量级；budget_exceeded=15、deferred=7552、cells=169232、ended=17 完全一致 ✓ |
| 灾害 100 个 P50 / P95 / deferred | 214–225 / 299–376 µs / 6,831,424 | 209.6 / 301.3 µs / **6,831,424** | 完全一致 ✓ |
| 集成 P95 | 446.5 / 399.0 / 436.3 µs | 389.4 µs | 同量级；>2a 常规 300、<峰值 600 ✓ |

结论：报告基准数字可复现、计数确定、未达标项（天气 24 体 effect 超 0.13 ms 3–5×、100 个灾害远超契约上限仅作压力对照、集成超常规但低于峰值）**如实披露，未写成达标**；`hazard(5)` 本轮 P95 偏高属同机负载波动，不影响结论。P2-2：`bench.rs:8-16` 顶部注释仍写天气/集成用 `WorldMap` adapter sink，而代码与报告 §7.1 实际用 `FlatSink`（`bench.rs:78-146`），注释需改一致。

---

## 8. 工程约束与安全（PASS）

- `#![forbid(unsafe_code)]` 位于 `crates/wb_sim/src/lib.rs:36`；wx 及整个 crate 无 `unsafe`。
- `Cargo.toml` 未变更，wx 仅用 `std` + `wb_core`/`wb_api`/`wb_world`；零外部依赖。
- 非 `#[cfg(test)]` 代码无 `Instant`/墙钟/`f32`/`f64`/`HashMap`/全局 RNG；`Instant` 仅 `bench.rs`（`#[cfg(test)]`）。
- 非测试路径无 `unwrap/expect/panic!/unreachable!`；仅 `debug_assert!(den > 0)`（`weather.rs:49`）与 `const` 断言。零尺寸世界、空表、越界输入均安全（`below(0)` 安全返回 0；`spawn_cell`/`spawn` 校验零尺寸与越界）。
- 工作树范围与报告 §1/§9 一致（12 文件，+8875）；`git status --short` 为空。

---

## 9. 可合并性分析与合并顺序建议

- **基线与冲突面**：`git merge-base a8074d7 main == 5362bc0`；main 现为 `e557e4f`（自 5362bc0 起 main 在 `wb_sim` 合入 `econ`、`life`、`poli` 等，`wb_sim/src/lib.rs` 与 `budget.rs`/`freq.rs`/`timewheel.rs`/`phase.rs`/`schedule.rs`/`command.rs` 有改动）。`a8074d7` 仅改 `crates/wb_sim/src/lib.rs` 与新增 `wx/**`、`results/wx_run*`、`docs/I6_WX_REPORT.md`。
- **`git merge-tree 5362bc0 main HEAD` 结果：唯一冲突文件 `crates/wb_sim/src/lib.rs`，1 处冲突块**（`pub mod wx;` 自动并入模块表；冲突在 `pub use timewheel::{…};` 之后：main 为 `// 保留对依赖 crate 的编译边（本任务实际使用 wb_core / wb_api；其余待 I3 后续）。` + `use wb_core as _; use wb_data as _; use wb_path as _; use wb_world as _;`，wx 一侧插入 `pub use wx::{…}` 块并保留 `use wb_api as _;`）。解决：保留 main 的注释与 `use wb_core as _;` 等行，在 `pub use timewheel` 块后追加：
  ```rust
  // I6 `wx`：天气/灾害（21 章 §2/§3）。
  pub mod wx; // 已在模块表
  pub use wx::{
      HAZARD_DEFS, Hazard, HazardKind, HazardPhase, HazardSink, HazardTable, WEATHER_DEFS, Weather,
      WeatherCell, WeatherKind, WeatherSink, WeatherState,
  };
  ```
  （`pub mod wx;` 自动合并在 `pub mod timewheel;` 之后即可；`use wb_api as _;` 无需保留，main 直接使用 wb_api 类型。）
- **静态 API 兼容核对（main `e557e4f`）**：`BudgetGuard::{new,begin_tick,remaining,try_consume,consume_or_defer,defer}` 存在（`budget.rs:96,131,178,187,198,208`）；`WheelEvent::logic`、`TimingWheel::{new,schedule,pop_due,is_empty}`、`ScheduledOp{kind,payload,due_tick,category,serial}`、`WheelError::Full{capacity}`、`DefaultTimingWheel` 存在（`timewheel.rs:51,75-98,166,249,330,413`）；`wb_core::{WeatherId,HazardId}`（`wb_core/src/ids.rs:208-212`）、`rng::{stream,RngStream,WorldSeed}` / `below(0)` 安全、`hash::{mix64,StateHasher}`、`time::Tick`、`SystemId::{WEATHER,HAZARD,WIND}` 存在；`wb_world::{WorldMap,Flag,FireState,FLAG_SNOW}` 与 `WorldMap::{cell,width,height,set_moist,set_flag,cells_row_major,set_biome,...,is_snow}` 存在（`wb_world/src/grid.rs:168,304,322-479,651`、`terrain.rs:104,164,442`）；`wb_api::{Cell,Layer,PowerId,FaithId,RefuseReason}` 存在；`econ`/`life` 无同名导出冲突。预计解冲突后可直接编译，但需在合并副本实跑 fmt/clippy/test（本审校未做写操作/未建合并副本）。
- **合并顺序建议**：① 修 P1-1/P1-2（及 P2-1）→ ② `merge main`（或 rebase `e557e4f`+）进 `feat/i6-wx`，按上述解 `lib.rs` 冲突 → ③ 在 main profile（含 `overflow-checks=true`、`opt-level` 配置）重跑 fmt/clippy/`cargo test --workspace` 与一次 release 基准并更新 `wx_run*`/报告（若数值漂移）→ ④ 合入 main → ⑤ 清理 worktree。注意 main 上 `wb_sim` 另有在飞 `i3-wbai`/`poli`/`story` 等也在 `lib.rs` 注册模块，先合者先占冲突；`feat/i6-wx` 与它们无文件名/类型名冲突（`wx::*` 无 `Hazard`/`Weather` 同名导出）。

---

## 10. 问题清单

### P0（阻塞）— 无

### P1（建议合并前修复）

1. **P1-1 半活跃覆盖块错相公式实为每块每 400 tick 一次（报告/注释宣称 40 tick、与 21 §2.6 “等价频次”不成立）**
   - 位置：`crates/wb_sim/src/wx/weather.rs:963-991`（尤其 `:970-974`）；`crates/wb_sim/src/wx/tests.rs:768-776`；`docs/I6_WX_REPORT.md:71, 224`。
   - 事实：内层条件 `((q - qb)/10).is_multiple_of(4)`（`q=tick/10`，且外层已使 `q%10==b%10`）等价于 `(tick/100)%4==0`，故块在 `tick = 10*(b%10)+400m` 被处理，每块 **400 tick** 一次；21 章 §2.6 公式 `b%4==(tick/40)%4`（`tick%40==0`）为每块 160 tick 一次。实际效果频率比报告/注释所称“每 40 tick 一次”低 10×、比 21 公式低 2.5×。
   - 修复：改回 21 公式（独立于活跃块的 40t 相位：`tick%40==0 && b%4==(tick/40)%4`，`ticks=40`），或经 21/13 裁决后明确新口径；同步改注释/报告偏差 #4/open-5；在测试中跨 ≥800 tick 统计每块命中次数以锁死节拍。
2. **P1-2 Clear/Cloudy/Overcast 自然生成概率 0/0/200‰ vs 21 章 5%，且报告 §3.2 写成“50‰”与代码不符**
   - 位置：`crates/wb_sim/src/wx/weather.rs:798-815`；`params.rs:451-541`；`docs/I6_WX_REPORT.md:65`；21 章 `21-天气灾害与神话神力.md:204`、fusion-notes `:75`；`tests.rs:1069-1118`。
   - 事实：代码对 Clear/Cloudy 直接返回 0，Overcast 映射 Fog 后使用 Fog 的 `spawn_permille=200`（20%/40t）；21 章规定 Clear/Cloudy/Overcast 为 5%（50‰）。报告称“晴/多云/阴 50‰ 且不生成/阴→雾”，既与代码不符，自身语义也矛盾。
   - 修复：按 21 章对 Clear/Cloudy/Overcast 加 50‰ 门（Overcast→Fog 用 50‰；Clear/Cloudy 生成何物或不生成请 21 owner 明确），或登记为偏差；改正报告；补对应测试。

### P2（记录/建议，不阻塞合并）

1. **P2-1 重复 `f_lut` 初始化死代码**：`weather.rs:1409-1415` 与 `1418-1424` 两段完全相同，前一份被立即遮蔽；每块多算一遍 192 项查表，应删前一份。
2. **P2-2 `bench.rs` 顶部注释与代码/报告不符**：`bench.rs:8-16` 写天气/集成用 `WorldMap` sink，实际代码（`FlatSink` `:78-146`）与报告 §7.1 L194 用 `FlatSink`；改注释。
3. **P2-3 `WindSample.dir_8` 方向约定注释与测试数据矛盾**：`weather.rs:111-113` 与 `tests.rs:594-598` 写“0=北、2=东”，但 `dir8_from_deg` 实际输出 0=E、2=S、4=W、6=N，与 `dir_deg`（0°=+x 东）、`advect`、`WIND_LUT_Q8` 及 09 章 `DIR8`（`09-寻路与空间索引.md:58,63`）一致；测试还构造 `WindSample{dir_8:2, dir_deg:0}`（`tests.rs:2300-2302, 2894-2897`）自相矛盾。代码正确，须改注释/测试数据以免 04 消费方误读。
4. **P2-4 自然雷击流 entity 用 0（21 §7.3 表为 `weather_id`），且 `WorldMap` 适配器未覆写 `lightning`**：`weather.rs:1101-1107`（`stream(WEATHER, 0, tick, Lightning)`）、`:1611-1651`（`lightning` 走默认空实现 → 真实 `WorldMap` 集成下雷击无效果）。在 04 火系统接入前至少写明“待接线”，并考虑改 entity 为选中雷暴体 id（需同步 21 §7.3 与测试）。
5. **P2-5 初始风向随机 0..359，未对齐 R0 v0.3.1 T-10 “v1 单一 wind.dir（默认 West）”**：`weather.rs:206-207`；报告偏差 #11 只提了新增 `WindDir` salt，未提默认 West；建议在未接 `WorldHeader.wind_dir` 前默认 180°（西）或登记 open。
6. **P2-6 龙卷风路径长度用 `active_ticks/8`（固定 10 步）而非 21 §3.6 的 `ttl/8`**：`hazard.rs:1726`；`TORNADO_TTL_MIN/MAX`（`params.rs:1037-1039`）未被逻辑使用；路径总长与强度/ttl 无关（离岛仍按步停止）。
7. **P2-7 预算“顺延”仅记账不续做**：`hazard.rs:887-913` 差额只 `defer` 丢弃；`weather.rs:1566-1571` apply 结束后才记账；21 §7.1 语义为“顺延、不静默丢”。建议至少注明是“欠账计数、下 tick 不补做”，或为灾害加欠账回补队列（在 4096 上限内）。
8. **P2-8 活跃块错相合同本身的 10× 衰减（需 21/13/R0 裁决）**：`weather.rs:928-962` 忠实于 21 §2.6 `b%10==(tick/10)%10`，但该式使每块每 100 tick 才处理一次（权重 `ticks=10`），有效速率是正文“活跃块每 10 tick”与原型注释“每块每 10 tick、权重 10/40”的 1/10；原型 `prototype/weather-elem-bench/src/weather.rs:376-383` 同为该式。建议在 21/13 裁决是否改为 `b%10 == tick%10`（每块每 10 tick）或接受 10× 衰减并修订正文/T-WX-06 期望。
9. **P2-9 覆盖天气体按块中心选一、零增量体不参与**：`weather.rs:1371-1384, 1450-1454`；21 §2.5 为逐格 `strongest_cover`；且仅被 Cloudy/Overcast 覆盖的块 `best=None` 直接返回，连全局天气的弱效果也跳过。报告 §3.3 已注明近似，建议补“全局效果不应被零增量局部体吞掉”或注明已知偏差。
10. **P2-10 天气体半径校验允许 1..=192，21 §2.3 为 4..=192（按 kind）**：`weather.rs:613-616, 1163-1165`（`invalid_radius` 只拒 0 与 >192）；神力默认半径 ≥12 不受影响。
11. **P2-11 未实现 21 §2.3(B) “覆盖海面的 Drought/HeatWave 强度减半”**：`weather.rs:864-882` 只有旱地降水衰减；报告未列为偏差/open，宜补实现或登记。
12. **P2-12 `melt_sweep` 固定 512 条/40t 导致大图融雪极慢（1024² 15.6 万雪格约 1.2 万 tick 清完）+ 分块 `SnowPack` 内存上限 1 MiB@1024²/4 MiB@2048²**：`weather.rs:1000-1087, 432-514`；报告偏差 #5/#6、open-6/7 已披露；待 04 `CLIMATE` 收口。
13. **P2-13 契约偏差（均已披露，需主进程裁决）**：`Wildfire` 写入 `Hazards.list` 走最小 FSM（21 章仅 `Cue` 投影；`params.rs:714-716`、`hazard.rs:960-997`、open-4）；`SnowPack` 位于 `Weather` 而非 `Hazards` 16C 子区（`hazard.rs:528` 未用、open-7）；雪位阈值取 fusion-notes ≥1 而非 21 §2.4 正文 ≥2（`weather.rs:1486-1497`、open-2）；类型暂驻 `wb_sim::wx` 而非 `wb_core`/`wb_world`（偏差 #1）。
14. **P2-14 测试缺口**：见 §6 五项（`advance_weather_state` 重抽/排除/epoch/manual/季节分布、T-WX-02、5%/2‰/Inland8/Cold 生成、半活跃长周期节拍、非覆盖块外部清位不变量）。
15. **P2-15 `HazardTable::step` 每 tick 分配 `ids` Vec 并 O(n²) 查找**：`hazard.rs:816-820`；100 灾害下贡献部分开销；可按索引遍历或复用缓冲（注意 finalize/取消会改相但不在循环内删元素）。
16. **P2-16 野火余烬概率用 `<=` 而非报告/公式的 `<`**：`hazard.rs:991`（偏 1‰，可忽略，但应与报告一致）。
17. **P2-17 自拟 `[设计初值]` 宜标明**：`HAZARD_DEFS` 中除 21 章明确项外的 `pending/warn/active/waning/recover/work_per_tick/default_ttl`（`params.rs:769-1008`）与野火 `work 384/active 60` 等为自拟；报告 §2.2 统称“对齐 21 章”，建议加“其余为自拟初值”。
18. **P2-18 `hash_weather` 含派生 `melt_cursor`、`width/height`**：`weather.rs:1654-1671, 1707-1713`；`melt_cursor` 是扫描游标而非 16C 权威事实，进 `world_hash` 会使哈希依赖扫描进度；建议与 12/21 §7.4 清单核对（可改为排除或不入档重建）。

---

## 11. Open 清单诚实性核对（对照 `docs/I6_WX_REPORT.md` §10）

| open | 报告内容 | 核对 |
|---:|---|---|
| 1 | `SaltTag` 待落 `salt_tags.ron` | 如实；数值固定追加式（`params.rs:1091-1154`）。 |
| 2 | 雪深置位阈值 ≥2 vs ≥1 | 如实（open-2）；实现 ≥1 与 fusion-notes 一致、与 21 正文不一致。 |
| 3 | 天气 effect tick 未达 0.13 ms | 如实且复跑证实（509 µs）。 |
| 4 | Wildfire 投影 vs FSM | 如实；当前允许入表并标 `is_cue_only`。 |
| 5 | 半活跃错相式 | **不实**：声称“等价每 40 tick 一次”，实际 400 tick（P1-1）。 |
| 6 | 融雪归属 | 如实。 |
| 7 | `SnowPack` 位置/存档 | 如实。 |
| 8 | 洪水 CA/海啸上岸/火山抬锥等完整算法 | 如实；仅 6 类最小效果（报告 §4.3 表第 8 行与代码一致）。 |
| 9 | `Inland8` 近似 | 如实（`weather.rs:1306-1314`）。 |
| 10 | 雷击倒计时公式量纲 | 如实；实现 25+rng(0..70) tick。 |
| 11 | `HAZARD_BUDGET_CELLS_PER_TICK=4096` | 如实；20 个场景实测超 0.08 子拆。 |
| 12 | 主种子/存档/`world_hash` 接入 | 如实；已提供 `hash_*_into`，未接 `wb_save`/`wb_headless`。 |
| 额外发现 | — | P1-2（生成概率+报告 §3.2）、P2-1（重复 `f_lut`）、P2-2/3/4/5/6/7/9/10/11/14/15/16/17/18 未在报告偏差/ open 中体现。 |

---

## 12. 复核记录

- 只读审阅：`crates/wb_sim/src/wx/*.rs`（7 文件 8,507 行）、`lib.rs`、`results/wx_run1..3.txt`、`docs/I6_WX_REPORT.md`、21 章及 fusion-notes 相关节、`CONTRACTS-R0.md` v0.3.1、`prototype-results-weather-elem.md` 与原型 `weather.rs`、`09-寻路与空间索引.md` `DIR8`、`git show main:…` 各 API。
- 实跑（`CARGO_TARGET_DIR='E:\rust\target-review-wx'`，日志 `E:\rust\target-review-wx-logs\`）：
  - `cargo fmt --all -- --check` → `FMT_EXIT=0`
  - `cargo clippy --workspace --all-targets -- -D warnings` → `CLIPPY_EXIT=0`（0 warning）
  - `cargo test --workspace` → `TEST_EXIT=0`（`wb_sim` 93 passed / 0 failed / 1 ignored；`wx::tests` 28 全过；其他 crate 全过）
  - `cargo test --release -p wb_sim --lib wx::bench -- --ignored --nocapture` → `BENCH_EXIT=0`，数字见 §7
- 只读合并面：`git merge-tree 5362bc0 main HEAD` → 仅 `crates/wb_sim/src/lib.rs` 1 处冲突；`git show main:...` 核对 API 存在。
- 未修改 game 仓库/worktree 任何文件；未做 git 写操作；未访问 `repos/`。复核后 `git status --short` 为空。

---

## 13. 修复复验（`i6-wx-fix`，分支 `feat/i6-wx`）

> 修复提交：`b8528cd`（`fix(I6): wb_wx P1 (semi-active 400t phase, weather probs per ch21) + merge main`）；合并 main 提交 `6312a81`（main 基线 `d422a0c`，含 econ/life/story/ai/wb_data/wb_world edit 等）。worktree `E:/新worldbox项目调查/game-worktrees/i6-wx`；`CARGO_TARGET_DIR=E:\rust\target-wx`；未改 main/其他 worktree，未 push/merge 到 main。
> **结论：通过（复验）。P1×2 全部闭合；P2×18 全部处置（代码修复 13 项 + 文档/报告 5 项）；合并 main 完成（仅 `crates/wb_sim/src/lib.rs` 1 处冲突，按并集解决）；门禁与基准复跑全绿。**

### 13.1 P1 闭合

| 编号 | 处置 | 证据 |
|---|---|---|
| P1-1 半活跃块错相实为每块 400 tick、与 21 §2.6 不符 | **已修**：按 21 章 §2.6 逐字实现独立 40 tick 相位：`tick % 40 == 0 && block % 4 == (tick / 40) % 4`，`ticks=40`（`active_block_due`/`dormant_block_due`；新增常量 `WEATHER_ACTIVE_PHASES=10`、`WEATHER_DORMANT_PHASES=4` 与编译期断言 `40 = 10×4`）；活跃块保持 `tick%10==0 && b%10==(tick/10)%10`（10t 档 × 10 相位 → 每块 100t）。半活跃公式下每块 **160t** 一次（4 相位 × 40t 档；800t 内 5 次）。报告 §3.3/§8#4/open-5 与注释改为如实口径，**不再**声称“每块每 40 tick 一次/等价频次”；与正文“半活跃 40 tick 一次”的 4× 差（及活跃档 10× 差）作为 21 公式自身合同问题登记待 21/13/R0 裁决（P2-8 同族，未越权改公式） | `t0_wx_apply_stagger_and_cap` 重写（逐 tick 活跃/半活跃精确计数 + 非 10t 边界 0 块 + 2048² cap 选非 40t 倍数 tick）；新增 `t0_wx_semi_active_cadence_21_formula`（`T-WX-STAGGER-02`）：跨 800 tick 逐块统计半活跃 **5 次**（首命中 `40×(b%4)`、相邻间隔 **160t**、全部 `tick%40==0`）、活跃 **8 次**（首命中 `10×(b%10)`、间隔 **100t**）；非 40t 边界不得处理半活跃块 |
| P1-2 Clear/Cloudy/Overcast 生成概率 0/0/200‰ vs 21 章 5% | **已修**：`params.rs` 新增 `NATURAL_SPAWN_TABLE: [SpawnProb; 13]`（`SpawnClass::{PrecipStorm, Mild, Extreme}`；每行 `spawn_permille + no_spawn_permille = 1000‰`）：Clear/Cloudy/Overcast **50‰**（5%）、Fog/Rain/Snow/Blizzard/Thunderstorm/Gale/Sandstorm **200‰**、Drought/ColdWave/HeatWave **2‰**；`try_spawn_natural` 按表门控（`natural_spawn_roll = stream(seed,WEATHER,0,tick,TAG_CELL_SPAWN).below(1000)`）：`Overcast → Fog` 用 **50‰**（不再用 Fog 行 200‰）；Clear/Cloudy 5% 门通过后无局部体（不进 `CELL_PARAMS`）→ 不生成（登记 open-13 待 21 owner 明确）；Gale 按 `weather.ron cells` 表 200‰（§2.3(B) 正文列举漏写，报告注明）。报告 §2.1/§3.2/§8#16 重写 | 新增 `t0_wx_natural_spawn_table_per_ch21`（`T-WX-PARAM-03`：13 行/行序/三类概率/每行和 1000‰/Overcast→Fog 50‰/Clear·Cloudy None/与 `CELL_PARAMS` 一致）；新增 `t0_wx_natural_spawn_gate_rates_and_overcast`（`T-WX-SPAWN-02`：1000 次门抽样统计 5%/20%/2‰；Clear/Cloudy 门通过 0 生成；Overcast 每次门通过生成 Fog；Rain 门通过生成 Rain） |

### 13.2 P2 处置（18 项）

- **P2-1** 删除 `apply_block` 重复 `f_lut` 初始化（首段死代码 192 项表）。
- **P2-2** `bench.rs` 头注释改为 `FlatSink`/`NullHazardSink`，并说明 10t/40t 相位。
- **P2-3** `WindSample.dir_8` 注释/测试改为 0=东、2=南、4=西、6=北（含 45° 档断言）；测试数据 `dir_8:0,dir_deg:0`（东）、西风 `dir_8:4`。
- **P2-4** 自然雷击落点采样改用选中雷暴体 `weather_id` 作 `entity`（`stream(seed, WEATHER, weather_id, tick, TAG_LIGHTNING)`；倒计时/候选仍 `entity=0`）；`WorldMap` 适配注明 `lightning` 待 04 接线。新增 `t0_wx_lightning_site_uses_weather_id_stream`（逐点复算吻合）。
- **P2-5** `WeatherState::initial` 风向初值固定 `DEFAULT_WIND_DIR_DEG=180`（West；R0 v0.3.1 T-10），季节 ±30° 漂移保留；初始态测试断言 180。
- **P2-6** 龙卷风 `ttl = tornado_ttl_ticks(strength) ∈ 50..=600` 写入 `Hazard.ttl`；路径 `steps = tornado_path_steps(ttl) = clamp(ttl/8, 1, 64)`（不再固定 `active_ticks/8=10`）；`TORNADO_TTL_MIN/MAX` 接入逻辑。tornado 测试增 41 点（强度 500）/14 点（强度 100）断言。
- **P2-7** 注释/报告明确 `deferred` 为欠账计数、下一 tick 不补做（`step_weather`、`take_budget`、报告 §4.2/open-11）。
- **P2-8** 活跃档 10× 衰减：不改 21 公式（预算/原型口径），报告 §3.3/§7.3/open-5 明确有效节奏 100t/块与待裁决。
- **P2-9** `apply_block` 的 `best=None`（仅零增量局部体 Cloudy/Overcast 覆盖）改走 `apply_global_only` 按全局权重作用于整块；块中心选一注明近似。新增 `t0_wx_global_effect_not_masked_by_zero_delta_cell`。
- **P2-10** `invalid_radius` 改 `!(4..=192).contains(&r)`（21 §2.3(B)）；测试增 r=3 拒绝 / r=4 接受。
- **P2-11** 新增 `halve_drought_heatwave_over_sea`（中心 `water>0` 时每 8t 步 `intensity >>= 1`，`<=24` 老化移除），接入 `step_weather`；登记 open-15（[设计口径]）。新增测试 `t0_wx_drought_heatwave_halve_over_sea`（200→100→50→25→移除；陆地 HeatWave 不变）。
- **P2-12/13** 未改实现，维持 open 登记。
- **P2-14** 新增/加强 10 个测试：`advance_weather_state` 重抽/排除当前/epoch/manual、T-WX-02（manual Clear 无雷击/无生成/不重抽）、季节分布（冬雪>春雪、夏雷暴/热浪>冬、春晴≈23%）、自然生成概率、海面减半、全局覆盖、雷击流、melt_cursor、800t 节拍；另更新 initial/stagger/wind/snow/spawn/tornado 测试。
- **P2-15** `HazardTable::step` 改索引单趟 `while idx < self.list.len()`（本轮不增删/不重排），去掉每 tick `Vec<HazardId>` 分配与 O(n²) `position`；行为不变（既有测试全过），基准 hazard 20/100 P95 明显下降。
- **P2-16** 野火余烬判定 `<=` 改 `<`（`rng.below(1000) < ignite_permille`）。
- **P2-17** 报告 §2.2 标注 21 章未给字段为自拟 `[设计初值]`。
- **P2-18** `hash_weather_into` 排除派生扫描游标 `melt_cursor`；`width/height` 保留作元数据/域分隔并在文档说明。新增 `t0_wx_hash_excludes_derived_melt_cursor`。

### 13.3 合并 main

`git merge main`（`d422a0c`）：唯一冲突 `crates/wb_sim/src/lib.rs`（wx 的 `pub use wx::{…}` 块 vs main 的注释/`use` 行），解决为并集——保留 `pub use wx::{HAZARD_DEFS, Hazard, HazardKind, HazardPhase, HazardSink, HazardTable, WEATHER_DEFS, Weather, WeatherCell, WeatherKind, WeatherSink, WeatherState};` 与 main 的 `// 保留对依赖 crate 的编译边…` + `use wb_core/wb_data/wb_path/wb_world as _;`（`wb_api` 由 wx 代码实际使用）；`ai/econ/life/story` 模块与导出全部保留。合并提交 `6312a81`。

### 13.4 复验门禁（`CARGO_TARGET_DIR=E:\rust\target-wx`）

| 门禁 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0（0 warning；1 处 `manual_range_contains` 已改为 `!(4..=192).contains(&r)`） |
| `cargo test --workspace --locked` | exit 0：**1193 passed / 0 failed / 6 ignored**（`wb_sim` 322 passed / 3 ignored） |
| `cargo test -p wb_sim --lib wx --locked` | **38 passed / 0 failed / 1 ignored**（原 28 + 新增 10；`wb_wx` 不是独立 crate，测试在 `wb_sim::wx` 子模块） |
| release 基准 `cargo test --release -p wb_sim --lib wx::bench --locked -- --ignored --nocapture` ×3 | 3 次 exit 0 → `crates/wb_sim/results/wx_run{1,2,3}.txt`（合并 main 后 profile 含 `wb_sim overflow-checks=true`） |
| 合并/安全/范围 | `#![forbid(unsafe_code)]`、零外部依赖、`Cargo.toml` 未改；只改 `crates/wb_sim/src/wx/**`、`lib.rs`（并集）、`results/wx_run*`、`docs/I6_WX_REPORT.md` |

### 13.5 基准复验（v1.1，3 次独立 release 进程，中位 `run1/run2/run3`，单位 µs）

| 场景 | mean/tick | P95/tick | effect P95 | 结论（预算口径未改） |
|---|---:|---:|---:|---|
| 天气 0 体 | 0.030 / 0.029 / 0.029 | 0.1 | 0.1 | 远低于 130 µs |
| 天气 24 体（活跃 10t + 半活跃 40t；`covered_active=375 / dormant=201 / blocks_processed=2060 / cover_blocked=0`） | 28.3 / 35.4 / 25.2 | 196–309 | **420.0 / 590.8 / 367.9** | **超 `ENV-01 ≤0.13 ms` 2.8–4.5×，未达标**（v1.0：404–676，审校复跑 509；半活跃按 21 公式实际运行使访问量 1763→2060，并已做 P2-1 删重复 `f_lut`） |
| 灾害 5 个 | 45.2 / 41.0 / 34.0 | 50–65 | 47.4–61.7 | 优于原型（60/120）；P2-15 后较 v1.0（70–92）下降 |
| 灾害 20 个 | 118.7 / 57.6 / 49.1（run1 受负载） | 136–190 | 123.5–172.2 | 较 v1.0（P95 203–228）下降；`budget_exceeded=15 deferred=7552` 复现 |
| 灾害 100 个 | 399.2 / 186.6 / 173.4（run1 受负载） | 226–448 | 209.9–448.2 | `deferred=6,831,424`、`cells_processed_total=186062`、`ended=252` **逐字复现** |
| 集成（24 体 + 8 灾害） | 170.2 / 83.5 / 82.6（run1 受负载） | 263–613 | 469.2–1280.6 | 干净两跑 P95 263–306 µs（≈0.9–1.0× 常规 300）、受负载跑 612.7 µs（≈峰值 600）；**未称达标** |

### 13.6 剩余风险 / open

- 天气 effect P95（368–591 µs）仍超 0.13 ms 2.8–4.5×：模块内需 `wb_world` 块级 SoA 批量接口或预算/错相口径裁决（O-21-01）；未改预算口径。
- 半活跃/活跃 21 §2.6 公式有效速率（160t/100t 每块）与正文“40t/10t 每块”及 T-WX-06 闭式等效的 4×/10× 差：实现按公式逐字，待 21/13/R0 裁决（若按正文将增 4×/10× 工作量）。
- Clear/Cloudy 5% 门后无局部体（21 章未定义目标，open-13）；`WorldMap` 的 `lightning` 待 04 `ignite` 接线（open-14）；海面 Drought/HeatWave 每步减半与龙卷风强度→ttl 映射为 `[设计初值]`/`[设计口径]`（open-15/16）。
- 合并后 `lib.rs` 若与其它在飞 `wb_sim` 分支（ai/story 等）冲突仍按并集处理。
