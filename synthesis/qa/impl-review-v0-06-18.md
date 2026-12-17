# V0-06 `wb_sim::fauna` 与 V0-18 `wb_headless longrun` 独立审校报告（任务 `review-v0-06-18`）

> **审校对象（只读，不合并、不改分支源码）**
> 1. `feat/v0-06-fauna-behavior` @ `45d87ab`（父/基线 `096e541`；13 文件 / +4968 −1）：`crates/wb_sim/src/fauna/{mod,species,habitat,state,events,view}.rs`、`crates/wb_sim/tests/behaviors.rs`、`crates/wb_sim/examples/fauna_bench.rs`、`crates/wb_sim/results/fauna_run{1,2,3}.txt`、`docs/V0_06_FAUNA_BEHAVIOR_REPORT.md`。
> 2. `feat/v0-18-soak-longrun` @ `5c7db0e`（父/基线 `b574f0c`；7 文件 / +3401 −8）：`crates/wb_headless/src/longrun.rs`、`cli.rs`、`lib.rs`、`tests/longrun.rs`、`scripts/soak.mjs`、`docs/benchmarks/longrun_thresholds.json`、`docs/V0_18_SOAK_LONGRUN_REPORT.md`。
>
> **审校方式**：只读审查全部新增/修改源码、测试、脚本、阈值与报告；对照 `wb_api::{view,ids,sim}`、`wb_sim::{story,life,session}`、`wb_path`、`wb_world`、`wb_headless` 现行 main；在独立 detached worktree（`game-worktrees/review-v0-06-18-{fauna,longrun}`，`CARGO_TARGET_DIR=E:\rust\target-review-v0618`）实跑 fmt/clippy/test/基准/长跑；`git merge-tree` 核对与现行 main 的合并冲突。
>
> **快照口径**：审校期间 main 由 `96a9a4a` 推进到 **`b0eeaf6`**（合入 V0-01 `wb_api` 契约增量，含 `wb_api::EntityExtView`）。本文所有「main 现状」以 `b0eeaf6` 为准；V0-06 分支基线为 `096e541`（早于 V0-01、SimSession 组合根、RealDriver 合并），V0-18 分支基线为 `b574f0c`（早于 SimSession/RealDriver/V0-01/GenProgress 合并）。
>
> **环境**：Windows 11 Home China 10.0.26100 / x86_64-pc-windows-msvc / rustc 1.100.1（`E:\rust\cargo\bin`）；共享开发机（非空闲机）；未写 C 盘（构建产物均在 E 盘）。

---

## 0. 结论与评分

| 分支 | 结论 | 可合并 | 评分 | P0 / P1 / P2 | 合并前必修 |
|---|---|---|---|---:|---|
| `feat/v0-06-fauna-behavior` @ `45d87ab` | **有条件通过（Conditional Pass）** | **可合并**（对 main `b0eeaf6` 无冲突） | **8.2 / 10** | 0 / 4 / 12 | 无 P0；合并后立即排期 4 项 P1 适配（V0-01 `EntityExtView` 13 字段/facing、content 物种 id 对齐、SimSession/V0-05 桥接、`arch-passgrid-cell-fix` 适配） |
| `feat/v0-18-soak-longrun` @ `5c7db0e` | **有条件通过（Conditional Pass）** | **可合并（带合并提交适配）** | **7.6 / 10** | 0 / 4 / 11 | 合并提交必须：① 解决 `cli.rs`/`lib.rs` 冲突取并集；② `longrun.rs` 测试 `PanicDriver` 补 `type Command = Command;`；③ 接入 main 已有 `RealDriver`（`--driver auto` 不再回退 toy）或把 toy 判定标为非门禁（`gate_eligible=false`/`PENDING`）；**在接 RealDriver 前不得宣称 V0-18/V0-P15 性能门禁通过** |

**一句话**：两个分支都是**诚实、确定性、测试充分的模块级交付**（V0-06 26 测试全绿、双跑哈希一致、基准量级可复现；V0-18 报告数字与复跑哈希/内存/计数逐项吻合、toy 驱动与 RSS N/A 在报告与报告 JSON `notes` 中如实注明）。但两者都**尚未进入游戏主循环**：V0-06 未接 `SimSession`/V0-05/EventLog 场景且与已合入 main 的 V0-01 `EntityExtView` 契约漂移；V0-18 的 `PASS` 是 toy 驱动的 `PASS`，在 main 已有 `SimSession`+`RealDriver` 后仍是 toy-only 且机器可读 verdict 未区分门禁资格。

| 维度 | V0-06 评分 | V0-18 评分 |
|---|---:|---:|
| ① 正确性 / 确定性 | 8.8 | 8.0 |
| ② 真实性与报告一致性 | 8.3 | 7.5（文字如实，机器 verdict 易误读） |
| ③ 测试有效性与覆盖 | 8.5 | 8.0 |
| ④ API / 分层 / 可维护性 | 8.0 | 7.8 |
| ⑤ 与 main / 其它在飞分支兼容性 | 7.0 | 6.5 |
| **总评** | **8.2** | **7.6** |

---

## 1. `feat/v0-06-fauna-behavior`（`45d87ab`）

### 1.1 正确性 / 确定性 — PASS（附 P2）

**已核实成立：**
- **状态机转换**（`crates/wb_sim/src/fauna/state.rs:1450-1800`）：每 tick 顺序为 计时/需求衰减 → 年老/饥饿掉血死亡 → Flee（最高优先）→ Rest → Hunt → Forage/Eat → Breed → Wander；`Flee` 用 `detect_radius` 搜索捕食者、`detect_radius + 2` 维持目标；`Hunt` 攻击冷却 `attack_period`、击杀后 `Predation → Died(Predation) → Ate(Prey)` 顺序固定；`Forage` 按 `eat_gain * got / graze_amount` 比例进食、一餐首 tick 才发 `Ate(Vegetation)`；`Breed` 检查 成年+能量+饥饿+冷却+容量 后同格产 1 幼体；`Die` 本 tick 末按槽位升序清理。与报告 §3.1/§3.2 逐条一致。
- **捕食/繁殖/死亡/饥饿**：`attack_prey`（`state.rs:1160-1225`）只扣血并置 `Die`/`Flee`，击杀同时更新 `deaths/predations` 且不重复走 `kill_entry`；`spawn_child`（`:1227-1277`）在父代 `process_slot` 已 `take()` 期间调用，`parent_species` 回退为 `species` 恰好正确（父代与幼体同种）；死亡清理只遍历 tick 起始 `order`，新生幼体不会误删；`stats.deaths == starvations + predations + old_age_deaths` 由测试 24 断言。
- **空间索引**（`state.rs:499-538, 881-991`）：16×16 桶、`rebuild_spatial_index` 按槽位升序重建、`neighbors`/`nearest_in` 按 `(距离², FaunaId)` 升序、桶范围 clamp 且 `bx0 > bx1` 时 `RangeInclusive` 安全空转；`neighbor_query_matches_bruteforce` 在 4 个中心 × 半径 0/1/5/12 下与全表暴力逐项一致（跨 16 格桶边界样本 6 只）。`get_mut` 后索引失效需手动重建已在文档声明。
- **`WorldPassGrid` / `WorldMapHabitat`**（`crates/wb_sim/src/fauna/habitat.rs`）：`impl wb_path::PassGrid for WorldPassGrid<'_>` 的 `size/profile/stand/step/occludes/chunk_revision/revision/adjacency` 与 main `crates/wb_path/src/grid.rs:127-160` 现行 trait 签名一致；`stand` 按 `Mode::{Walk,Swim,Fly,Sail,Burrow}` 分支；`step` 对角穿角检查（两侧正交格至少一个可站）；`WorldMapHabitat::step_cost` 走 `WorldPassGrid::stand`、`veg` 读 `TerrainBase.veg`、`graze` 经 `WorldMap::set_veg` 写回（`WorldMap::set_veg` → `ChunkHot::touch` 推进块修订并置 dirty，确定性热层写）。
- **`append_fauna_events` 与 `wb_sim::story::EventLog` 一致性**（`crates/wb_sim/src/fauna/events.rs:244-312`）：`HistoryEvent::new(tick, kind, &[(ActorRole, PermId)], Option<Cell>)`、`with_arg(idx, i32)`（`MAX_ARGS=4`）、`EventLog::append_event(&mut self, HistoryEvent) -> Result<HistoryEvent, StoryError>` 与 main `crates/wb_sim/src/story/event.rs` 逐项匹配（`git diff 096e541 main -- crates/wb_sim/src/story/event.rs` 为空）；`ActorRole::{Subject,Other,Deceased,Killer,Victim}`、`EventKind::{Birth,Death,Migrate,Custom}` 均存在；`Spawned` 跳过、`Born/Died/Predation/Ate/Migrated` 5 类入账；`event_log_bridge_maps_fauna_events_to_history` 逐条核对 tick/角色/args/类别计数与重复写入 id 单调，实测通过。
- **确定性**：无浮点、无墙钟、无 `HashMap` 迭代序、无全局 RNG；随机仅 `wb_core::stream(seed, SystemId::ECOLOGY, id.raw(), tick, SALT_MOVE_DIR)`；`BTreeMap` 物种计数；`state_hash` 按槽位升序写入全部权威字段。`deterministic_double_run_600_ticks_with_observable_events`（seed 3271，600 tick）双实例 `state_hash`、事件序列、统计逐项一致；实测 `cargo test -p wb_sim --test behaviors --locked` **26 passed / 0 failed**（0.25 s）。

**P2 正确性/健壮性小项**（不阻塞）：
- `neighbors`/`nearest_in`/`dist2` 的 `dx*dx + dy*dy` 用 `i32`（`state.rs:925,978,1824-1827`）：地图边长 `u16` 允许到 65535，>46340 时平方溢出；`wb_sim` release 开启 `overflow-checks=true` → 会 panic。实际地图 ≤4096 不触发。
- `SimpleHabitat::set_cost` 接受任意 `u16 ≥ 10`，而 `move_acc` 上限 255（`state.rs:96,1336,1429`）：自定义栖息地把某格代价设 >255 时动物永远无法进入该格（应 clamp 或文档注明）。
- `spawn`（`state.rs:831-871`）只校验物种/越界/容量，不校验该格对物种移动介质可通行（鱼可投在陆地、鹿可投在水域）；调用方（V0-05 bootstrap / V0-07 神力）须自行保证，建议文档明示或提供 `spawn_checked`。
- `FaunaTickStats.events` 文档写「本 tick 产生的事件条数」，但 `step` 赋值 `out.events = self.events.len()`（`state.rs:495,1091`），未 drain 时是队列累计长度。
- Hunt 目标丢失分支（`state.rs:1648-1652`）置 `Wander/TargetLost` 后因 `had_hunt` 在 `:1685-1687` 提前 return，该 tick 的 `action` 仍保留 `Attack/Hunt` 一 tick（状态与动作短暂不一致）。
- 空间索引是 tick 起始快照：本 tick 内先移动的个体仍在旧桶、新生幼体下一 tick 才入索引 → 捕食/逃跑感知最多滞后 1 tick（确定性，可接受，报告未提）。
- `state_hash`（`:994-1037`）未覆盖 `starvations/old_age_deaths/fled/hunts_started/attacks/migrated/processed/deferred`、`cfg` 与待 drain 事件；报告 §3.3 只列了已覆盖项，但测试比较事件序列时才覆盖其余。
- `from_defs` 未校验 `adult_age_ticks <= max_age_ticks`、`forage_exit <= forage_threshold`、`prey` id 存在/不自食、杂食 `graze_amount > 0`；非法组合可构造出永不进食/永不成年等退化物种。
- `events` 队列在调用方长期不 drain 时无上限增长；`FaunaState::new` 对 65535² 会分配 4096² 桶（≈400 MB）；正常 1024²/2048² 无虞。

### 1.2 集成 / 兼容 / API / 文档 — 有条件（P1×4）

#### P1-1 `EntityExtView` 与已合入 main 的 `wb_api::EntityExtView` 契约漂移（V0-01 已合 `b0eeaf6`）
- V0-06 本地 `EntityExtView`（`crates/wb_sim/src/fauna/view.rs:76-101`）仅 **9 字段**：`{id, kind, species, action, anim, facing, age, needs, health_q12}`，并在 `wb_sim` 根 re-export（`lib.rs`）。
- main `wb_api::EntityExtView`（`crates/wb_api/src/view.rs:198-225`）为 **13 字段**：`{id, kind, species, action, reason, target, anim, facing, sex, age_years, needs, health_q12, name_key}`。缺失：`reason`、`target`、`sex`、`name_key`，`age` 命名应为 `age_years`。
- **`facing` 语义冲突**：V0-06 直接写入 `wb_path::DIR8` 索引 `0..=7`（0=E,1=SE,2=S,…,7=NE；`view.rs:88,144`）；V0-01/main 冻结 `facing` 为 **4 向** `0=E,1=S,2=W,3=N`（`wb_api/src/view.rs:229-236`）。直接搬用会把 1/2/3 解释错、4..7 越界。
- 报告 §8.7 / §4.2 称「合入后仅替换类型导入/删除本地定义，映射逻辑不变」「字段严格对齐」**不成立**：需做 DIR8→4 向映射、补 `reason/target/sex/name_key`（`FaunaEntry.reason` 已有；`target` 可映射 `TargetRef`；人类 `sex` 可由 `Person.sex` 映射），并删除 `wb_sim` 根的同名 `EntityExtView` 导出避免两套类型混淆。
- 动作/原因/动画编号值本身与 `wb_api::view` 的 `ACTION_*`（0..11）、`REASON_*`（0..14）、`ANIM_*`（0..7）**逐值一致**（已核对），但 V0-06 在 `fauna/view.rs:33-74` 复制了一份常量；V0-01 注释要求「V0-06/12/17 直接引用本模块常量与表函数，不再各自维护副本」——建议合并后改为 re-export/引用 `wb_api::view` 常量。

#### P1-2 内置 5 物种 id/名称与 `content/` 101 物种不对应（content 审校 CP-P0-02 / CP-P0-04 / CP-P1-11 已登记）
- `crates/wb_sim/src/fauna/species.rs:14-28`：`SPECIES_DEER=2 / WOLF=3 / RABBIT=4 / BIRD=5 / FISH=6`；`:224` `name:"rabbit"`、`:252` `name:"bird"`。
- `content/creatures/batch1/` 只有 `deer`(01)、`hare`(02)、`wolf`(11)、`fish`(16) 等 **字符串 id**（无 `rabbit`/`bird`；兔=`hare`，鸟=`swallow`/`eagle`/`gull`/`falcon`/`heron`/`owl`），且 content 的 `CreatureDef.id` 是 `String`，不存在与 `u16 2..6` 的对应表。
- 此外 content `deer`/`hare`/`fish` 的 `lod_class: Stat`、`sheep`/`swallow` 为 `Herd`，而 V0-06 按个体模拟；CP-P1-11 要求 V0-06 报告明示「V0 对所有 V0 物种按 LOD2 个体处理」的例外——**报告 §8 未写 LOD 例外**。
- 报告 §7 称「`i6-content` 合入后由适配器替换 `FaunaSpeciesTable::builtin()`」，但未给出 content id ↔ `u16` 的映射规则；在适配器落地前，观察器/编年史/渲染按 `species` 编号查 content 物种表会断裂（`rabbit`/`bird` 查无此物种）。建议：① 至少把内置名改为 `hare`/`swallow`（或保留别名表）；② 交付 `from_content`/适配器任务与稳定 `u16 ↔ content id` 映射表；③ 报告补 LOD 例外与 content 字段映射（`hp`/`speed`/`diet`/`prey_of`/`habitat`/`lifespan`/`mature`）。

#### P1-3 未接入 `SimSession` / V0-05 bootstrap / 场景断言，V0-P06 端到端尚未成立
- V0-06 任务行要求 `crates/wb_sim/src/{fauna/*.rs, session/systems.rs, life/*.rs}`、`EntityExtView{…}`、行为输出、事件 → EventLog、`wb_headless scenario` 断言计数。本分支只交付独立 `fauna` 模块 + 映射函数 + `append_fauna_events`；**未改** `session/systems.rs`、未把 `FaunaState` 挂入 `SimSession` tick 管线、未入存档、未接入 `v0_slice` 场景。报告 §7 已把这些列为后续。
- 与在飞 `feat/v0-05-session-bootstrap`（`ba5eaa0`）不兼容：V0-05 的 `BootstrapContent::default()` 自带 **8 物种** `[deer, wolf, rabbit, sheep, fish, bird, boar, dragon]`（`bootstrap.rs:412-520`），`AnimalSpawn.species` 是 **0-based 下标**；V0-06 物种 id 从 **2** 起且只有 5 种（无 `sheep`/`boar`/`dragon`）。直接把 V0-05 的 `species` 下标传入 `FaunaState::spawn` 会整体错位（0 非法、1=人类、2=deer…）。V0-05 报告 §223 也写明「`InitialFauna` 是过渡表，V0-06 落地后需把 `bs.fauna.animals` 逐个 `spawn`」。需要一个显式桥接任务（映射表 + 缺物种补齐 + rabbit→hare/bird→swallow 对齐）。

#### P1-4 与排队中的 `fix/arch-passgrid-cell-fix`（`f9c6a06`，**尚未合入 main**）合并时会编译失败
- main `b0eeaf6` 上 `PassGrid` 仍在 `wb_path`（`crates/wb_path/src/grid.rs:127`），`Cell`/`Layer` 为 `wb_path` 本地类型 → 本分支现在可编译。
- `fix/arch-passgrid-cell-fix` 把 `PassGrid`/`Profile`/`Mode` 上移 `wb_api::path` 并在 `wb_path` re-export；`wb_path::Cell`/`Layer` 改为 re-export `wb_api::ids::{Cell, Layer}`（六层枚举 `Layer::Ground=0…`）；`wb_api::Cell::new(x, y, layer: u8)`，另提供 `Cell::at(x: u32, y: u32, layer: Layer)`；`wb_world` 直接 `impl PassGrid for WorldMap`（`crates/wb_world/src/passgrid.rs:150`）。
- 因此 `crates/wb_sim/src/fauna/habitat.rs:260-261` 的 `wb_path::Cell::new(to.x, from.y, from.layer())` 与 `:312` 的 `wb_path::Cell::new(x, y, wb_path::Layer::Ground)` 会因第三参是 `Layer` 枚举而非 `u8` 报 E0308；`WorldPassGrid` 适配器也变为冗余（`WorldMap` 自身已实现 `PassGrid`）。报告 §8.8「改导入与类型转换即可（<20 行）」方向正确但低估了调用点改动。建议 `passgrid` 修复合并时同步改 `habitat.rs`（或直接把 `FaunaHabitat::step_cost` 接到 `wb_world::passgrid`/`wb_sim::path_bridge`），并删除/降级 `WorldPassGrid`。

#### 文档/API 其它 P2
- 报告 §1 行 15 把 `WorldPassGrid` 写成「`impl wb_path::PassGrid for &WorldMap` 本地适配」，实际是 `impl PassGrid for WorldPassGrid<'_>`（`habitat.rs:207`）。
- 报告 §2.4 行 120「`WorldMap::set_veg` 写回会 bump 修订号」：实际只推进 `ChunkHot::touch` 的块 `meta.revision` 与 dirty 位，`WorldMap` 无全局修订字段。
- 报告 §8.10 行 314 写「P95 856 µs」与 §5 表 **1094 µs** 不一致（后者与 `fauna_run*.txt` 一致）。
- 报告未提 `WorldPassGrid::revision/chunk_revision` 返回 0 之外，`occludes` 恒 false（仅用于 `stand/step` 可接受）。
- `WorldMapHabitat::graze` 直接写 `WorldMap::set_veg` 绕过生态层（报告 §8.6 已列为限制；`i6-eco` 合入后需改经生态记账，避免双源植被）。

### 1.3 测试有效性 — PASS（26/26，覆盖充分；少量边界缺口）
- 覆盖：Wander/地形减速、Forage 就地吃/寻植被、饿死、年老、全不可通行、四角不越界、Flee 反应/脱离、Hunt 击杀/快兔逃脱、Rest、Breed（冷却/全局容量/物种容量）、spawn/despawn 错误与 id 不复用、自定义物种注入、动物/人 `EntityExtView` 映射、邻居与暴力一致、分片预算公平+双跑一致、真实 `WorldMap`+`PassGrid` 适配、600 tick 确定性双跑（断言移动/觅食/出生/死亡/捕食/饿死/年老/迁徙/逃跑/追猎均发生）、事件顺序与 drain、`EventLog` 桥逐条核对。
- 无明显假阳性：测试 24 的 JSON 指标断言与 `stats` 对账（`born==births`、`died==starvations+predations+old_age_deaths`、`len<=2048`）；测试 26 用独立 `EventLog` 核对类别与 actor 角色。
- 缺口（P2）：无「地图宽度 >46340 溢出」「`set_cost` >255」「`spawn` 不可通行格」「自定义杂食 `graze_amount=0`」「`FaunaTickStats.events` 未 drain」「`get_mut` 改位后未 rebuild 的邻居查询」边界；无「同 tick 多捕食者争同一猎物」与「幼体同 tick 不再处理」的直接断言；基准只在 `SimpleHabitat`，未对 `WorldMapHabitat` 做基准。

### 1.4 基准复跑
- 报告数字来自 3 次独立进程（`crates/wb_sim/results/fauna_run{1,2,3}.txt`）：N=1000（终态 2303）mean 589.7 µs / P95 1094.1 µs；N=200 mean 51.6 µs / P95 91.1 µs；`neighbors(r=8)` 0.124–0.133 µs、`nearest(WOLF,r=10)` 0.068–0.071 µs、全表扫描 1.096–1.112 µs（加速 8.4–8.9×）。
- 本次复跑（release，`crates/wb_sim/examples/fauna_bench.rs`，与另一 release 构建并发、宿主有负载）：**确定性结果逐项一致**——N=200 终态 484、`births=341 deaths=57 predations=56 moved=119161 ate=876 migrated=5118 hash=0x3ff160f025d021d6`；N=1000 终态 2303、`births=1587 deaths=284 predations=277 moved=585597 ate=4074 migrated=26003 hash=0xc1bc5d85325ce40d`。耗时因负载偏高：N=1000 P95 1655 µs（报告 1094）、N=200 P95 105.6 µs（报告 91.1）、`neighbors` 0.268 µs、`nearest` 0.103 µs、全表 1.882 µs（加速 7.0×）；仍远低于 4000 µs 预算。结论：**行为/哈希可复现；耗时量级与报告一致，绝对值受共享机负载影响**（与 `patrol-e` P1-E2 的「开发机非空闲」口径一致）。

---

## 2. `feat/v0-18-soak-longrun`（`5c7db0e`）

### 2.1 真实性与数字复现 — 如实标注，但机器判定有误导风险（P1-1）

**报告与代码一致性（已核实）：**
- `crates/wb_headless/src/longrun.rs`：`run_longrun_core` 逐 tick `Instant` 取纳秒样本并 `catch_unwind`（panic 计 `panics/errors` 并 FAIL）；`StepSummary` 复用 `report::StepStats::from_nanos`（最近秩）；`tick_debt = Σ max(0, step_ms − regular_ms)`；`evaluate_budget`：`panics/errors>0` 或 `p95>peak` 或 `p99>peak` → FAIL；`p95>regular` 或 `p99>regular`（未破 peak）→ WARN；否则 PASS；`ticks=0` → PASS 并注明未采样。与报告 §5 一致。
- `sample_rss`：Linux 读 `/proc/self/status VmRSS`；非 Linux 返回 `supported=false`、`rss_mb=None`（N/A，不伪造 0）——报告 §3.5/§6.1 一致。
- `prepare_gen`：默认真实调用 `wb_world::gen::generate(GenParams::new(size, seed, style))`，`GenOutput` 持有至结束，`gen.ms` 不计入 `step_ms`；`--no-gen` 跳过并记 `gen.ran=false`。
- **`--driver auto` 在本分支构建上回退 `toy`**，`driver_fallback` 与 `notes` 均写明「sim/real driver unavailable in this build (wb_sim::SimSession / real driver not merged on main)」「driver=toy: … step_ms is not a full-kernel measurement」；报告 §3.3/§7.1/§6.1 明确写「`step_ms` 是玩具驱动耗时，不代表完整内核 4 ms 预算」「toy 驱动不做世界步进」。**文字披露是诚实的。**
- 但**机器可读结果**：`verdict.verdict = "PASS"`、退出码 `0`、`soak.mjs overall_verdict = "PASS"`、`exit 0`；报告 JSON 顶层没有 `gate_eligible`/`driver_is_full_kernel` 字段。若 CI/verify 直接以 `soak.mjs --quick` 退出码或 `verdict=PASS` 作为 V0-18 性能门禁，会得到「toy 空转 0.0002 ms 通过预算」的虚假通过。
- **复跑（release，`CARGO_TARGET_DIR=E:\rust\target-review-v0618`）**：

| 运行 | 报告值 | 本次复跑 | 一致性 |
|---|---|---|---|
| 512²/2000t `--driver auto` | gen 281.3 ms（冷）；wall 1.383 ms；p50 0.0001 / p95 0.0002 / p99 0.0004 / max 0.0249 ms；hash `0x1bb5ba426067a825`；live 64→8；events 20；PASS TIER-01 | gen 166.2 ms；wall 0.494 ms（4.05M tps）；p50 0.0002 / p95 0.0002 / p99 0.0002 / max 0.0288 ms；hash `0x1bb5ba426067a825`；live 64→8；events 20；PASS TIER-01 | 哈希/内存/计数/land/tree/biome/content_hash **逐项相同**；耗时量级一致（共享机波动） |
| 1024²/2000t | gen 1420.2 ms（§6.2 汇总 719.5 ms）；wall 1.701 ms；p99 0.0003 ms；hash `0x7d2007686e4c02ff`；PASS TIER-02 | gen 700.1 ms；wall 0.329 ms；p99 0.0007 ms；hash `0x7d2007686e4c02ff`；PASS TIER-02 | 同上（`content_hash a223e452…d1d974c1`、`world_mem_bytes 16,943,232`、`land 568,857`、`tree 61,090`、`biome 25` 相同） |
| 512²/60000t | gen 154.9 ms；wall 7.964 ms；p99 0.0003 ms；hash `0xeab04bc95b2bbdaa`；events 600；PASS | gen 259.2 ms；wall 9.796 ms；p99 0.0006 ms；hash `0xeab04bc95b2bbdaa`；events 600；PASS | 哈希/events 相同 |
| `node scripts/soak.mjs --quick` | overall PASS；exit 0；p95 0.0002 ms；gen_ms_median 273.2 | overall PASS；exit 0；p95_max 0.0002 ms；gen_ms_median 205.1；打印 `driver=toy (auto-selected toy: … not merged on main)` | 一致 |

- `soak.mjs`：零依赖、读 `docs/benchmarks/longrun_thresholds.json`（缺失回退内置并注明）、`judge` 与报告 verdict 口径一致并叠加 RSS 上限、多 repeat 取最差、`--strict` 使 WARN 失败；逻辑正确。

### 2.2 P1 问题

#### P1-1 toy 驱动的 `PASS` 不是门禁资格（核心风险：误导）
- `crates/wb_headless/src/longrun.rs:427-471` 仅 `DriverKind::Toy`；`:1320-1324` 非 FAIL 即 exit 0；`scripts/soak.mjs:466-520` `overall_verdict` 仅由 `judge()` 的 PASS/WARN/FAIL 取最差。
- 报告文字已如实披露（§3.3、§6.1、§7.1、§7.5），但**报告 JSON/退出码/`soak_summary.json` 没有「非门禁」标记**；`mem_growth_proxy.world_mem_delta_bytes=0` 与 `leak_suspected=false` 也因 toy 不步进世界而平凡成立（报告 §7.5 提及，但字段名易被误读为内存无泄漏）。
- **最小修法**：① `LongrunReport` 增加 `gate_eligible: bool`（仅 `driver ∈ {sim,real}` 且 `gen.ran` 时为 true）与 `verdict.verdict` 在 toy 下输出 `"PASS_TOY"`/`"PENDING"`（或 `notes` 之外的结构化字段）；② `soak.mjs` 在 `driver==toy` 时 `overall_verdict="PENDING"`、默认退出码非 0（除非显式 `--allow-toy`），并在 `soak_summary.json` 写 `gate_eligible=false`；③ 主进程/CI 在接入 RealDriver 前**不得**把本分支的 `PASS` 计入 V0-18/V0-P15 通过证据。

#### P1-2 main 已有 `SimSession` + `RealDriver`，本分支 `DriverKind`/`resolve_driver` 仍 toy-only 且提示过时
- 审校时 main `b0eeaf6` 已有 `crates/wb_headless/src/real_driver.rs`（`RealDriver` 包装 `wb_sim::session::SimSession`，实现 `wb_api::SimDriver`，`driver_name()=="sim"`）与 `crates/wb_headless/src/sim_save.rs`；`wb_headless list` 已打印 `drivers: toy …, sim/real (wb_sim::session::SimSession via RealDriver)`。
- 本分支 `resolve_driver("auto")` 返回 `(Toy, Some("auto-selected toy: sim/real driver unavailable in this build (wb_sim::SimSession / real driver not merged on main)"))`；`--driver sim|real` 也回退 toy；`available_drivers()==["toy"]`；`cli.rs` 的 `list` 仍打印「sim/real pending wb_sim::SimSession merge」；`tests/longrun.rs::longrun_cli_driver_sim_and_real_fallback_to_toy` 断言 `driver=="toy"` 且 `auto` 也回退。
- 合并后必须：`DriverKind::{Toy, Sim}`（`sim`/`real` 统一走 `RealDriver`）；`auto` 优先 `Sim`（失败才回退 toy 并注明）；显式 `--driver sim|real` 不再静默回退（报错或明确回退）；更新 `list`/USAGE/测试。否则 V0-18 对真实内核完全无效，且提示文本与 main 事实不符。

#### P1-3 与现行 main 的合并冲突 + `SimDriver` 关联类型编译适配
- `git merge-tree --write-tree main(b0eeaf6) feat/v0-18-soak-longrun`：冲突文件 **`crates/wb_headless/src/cli.rs`** 与 **`crates/wb_headless/src/lib.rs`**。
  - `cli.rs`：main 新增 `CliCommand::GenProgress(GenProgressArgs)`、`gen_progress` 解析分支/`execute` 分支、`list`/USAGE 文本、scenario `--driver`；分支新增 `CliCommand::Longrun(LongrunArgs)`、`longrun|soak` 分支/`run_longrun_command`、USAGE `longrun` 段/`LONGRUN OPTIONS`/退出码说明、`list` 的 `longrun_budget` 行。需取并集（枚举、USAGE、parse_args、execute、list、`use`）。
  - `lib.rs`：main 新增 `gen_progress`/`real_driver`/`scenario_runner`/`sim_save` 模块与导出；分支新增 `pub mod longrun;` 与 `pub use longrun::{…}`；取并集即可。
- **`longrun.rs` 单元测试 `PanicDriver`（`longrun.rs:1673-1698`）缺 `type Command = Command;`**：本分支基线 `b574f0c` 的 `SimDriver` 无关联类型；main 的 `wb_api::sim::SimDriver`（经 `wb_headless::driver` re-export）有 `type Command;`（`crates/wb_api/src/sim.rs`；`toy.rs:126-127` 已写 `type Command = Command;`）。合并后 `cargo test -p wb_headless --lib` 会编译失败，需补该行；`run_longrun_core<D: SimDriver>` 的 `driver.step(tick, &[])` 与 `ToyDriver::init` 可继续编译（`crate::driver::{SimDriver, SimParams}` re-export 仍在）。
- 其余 `longrun.rs` 依赖（`report::{HostInfo, StepStats, format_hash, git_sha, placeholder_hash, unix_millis_now}`、`scenario_file::MAX_TICKS`、`runner::{EXIT_OK, validate_safe_path}`、`toy::ToyDriver`、`json::JsonValue`）在 main 均存在且签名未变（`report.rs` 自 `b574f0c` 无改动）。

#### P1-4 与 `feat/i0-verify-entry` 的统一 verify 链接口不一致（报告 §8 已自述）
- `feat/i0-verify-entry` `scripts/verify.mjs:859-864` 的 `longrun` 探针调用：
  `wb_headless longrun --ticks 20000 --maps 512:135,512:136,512:3271 --audit-every 400 --save-at 10000 --compare-end` 与 `longrun --ticks 32000 --maps 512:135 --genealogy --audit-every 400`。
- 本分支 CLI 只接受 `--seed/--size/--ticks/--driver/--out/--json/--progress-every/--no-gen/--style/--content/--persons/--threads`；`--maps/--audit-every/--save-at/--compare-end/--genealogy` 会以「unknown option」exit 1，且单次只跑一个 `size/seed`。两分支合并后统一 verify 链的 `longrun` 阶段会失败。需 V0-16 统一探针参数（循环调用多 seed，或本 CLI 增加兼容别名）——建议主进程在合并 V0-18 时同步登记协调任务。

### 2.3 P2 问题（11 项）
1. **测试计数**：报告 §1 行 13 与 §9 行 174 写「单测 11 项」，实际 `longrun.rs` 有 **12** 个 `#[test]`（§9 列表 1–14 也列了 12 个 longrun + 2 个 cli）；`wb_headless --lib` 实测 68 = 基线 54 + longrun 12 + cli 2，`tests/longrun.rs` 7。仅计数笔误。
2. **阈值口径与 V0-18 行措辞**：`V0_PLAYABLE_SLICE.md:503` 写「C-04 1024² 常规 2.32/峰值 4.00 ms」；本分支按 `CONTRACTS-R0.md:637-638` `TIER-02`（P95≤4 ms、P99≤8 ms）取 `regular=4.0 / peak=8.0`，`TIER-01` 512² 取 `2.0/4.0`。R0 是预算数字唯一权威，分支引用正确；但报告/阈值未解释 2.32/4.00 是 4.0 ms P95 目标内的阶段「常规/峰值」分配，且 V0-18 门禁的 tick-debt 阈值因此比 V0-18 行的「常规 2.32」宽。建议在 `longrun_thresholds.json`/报告注明或加可选 `--strict-regular-ms 2.32`。
3. **`--ticks 0` → PASS exit 0**（`longrun.rs:275-276,1320-1324`）：理由注明「ticks=0: no step samples collected」，但门禁可被 `--ticks 0` 绕过；建议 `ticks==0` 判 WARN/exit 1 或 `gate_eligible=false`。
4. **`mem_growth_proxy` 平凡成立**：toy 不步进世界，`world_mem_delta_bytes=0` 与 `leak_suspected=false` 不证明内核无泄漏（报告 §7.5 已说明）；建议报告 JSON 增 `world_stepped: bool`。
5. **`events_total` 语义**：统计的是 `StepReport.events`，toy 下为每 100 tick 的 `TickMilestone`（2000 tick=20、60000 tick=600），非世界事件；字段名易误读，建议注为驱动事件或改名。
6. **`soak.mjs` 健壮性**：`judge()` 对缺失 `step_ms` 默认 0（`Number(step.p95 ?? 0)`）→ 若报告缺字段会误判 PASS；未校验 `ticks_completed == ticks_requested`（panic 路径仍由 `panics>0` FAIL 兜底）；`--bin` 指向非 JSON 输出会抛错；建议加 schema 校验与 `gate_eligible` 透传。
7. **真实生成路径无自动化测试**：`tests/longrun.rs` 7 项全部 `--no-gen`；`gen.ran=true` 路径只靠手工 release 实跑覆盖（报告 §3/§6 已说明）。建议加一个 `#[ignore]` 或 release-only 测试。
8. **`format_command_line` 未给 `--out` 加引号**：路径含空格时 `command_line` 不可直接复制复现；纯展示问题。
9. **报告 §4 键顺序描述**：把 `git_sha` 列在 `timestamp_unix_ms` 后，实际 JSON 中 `git_sha` 位于 `host` 之后（键序固定，仅描述顺序不一致）。
10. **`--persons` / `--progress-every` 直接 API 未限界**：CLI 解析只校验 `--threads` 1..=256（共享 `parse_threads`）与 `--ticks ≤ 10_000_000`；`validate_longrun_args` 不校验 `persons`/`progress_every`/`threads`；`ToyDriver::init` 对 `persons` clamp 100k，实际无 DoS。
11. **单元测试写系统临时目录**：`longrun.rs` 单元测试用 `std::env::temp_dir().join("wb_longrun_unit_*")`（Windows 下为 C 盘 `%TEMP%`）并 `remove_dir_all`；虽是小文件，但与报告「未写 C 盘」表述及项目「C 盘勿写」约定不完全一致（集成测试用 `CARGO_TARGET_TMPDIR` 在 E 盘）。另 `run_longrun_core` 用 `AssertUnwindSafe` 捕获 panic 时默认 panic hook 仍向 stderr 打印（可接受）。

### 2.4 门禁复跑记录（V0-18）
- `cargo fmt --all -- --check`：exit 0。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：**首次因共享 target 目录复用另一 worktree（V0-06 基线更旧）的 `wb_net`/`wb_data` 产物而报 E0425/E0432/E0609**（非本分支缺陷：`wb_net/src/lib.rs` 在 `5c7db0e` 有完整导出、`wb_data::Registry.auras` 存在；本分支基线 `b574f0c` 晚于 V0-06 基线 `096e541`，后者 `wb_net` 仅 17 行占位）；`cargo clean` 后在独立/干净 target 上重跑 **exit 0**。
- `cargo test --workspace --locked`（clean 后）：**1598 passed / 0 failed / 10 ignored**（报告称 0 failed，一致；报告未给总数）。
- `cargo test -p wb_headless --lib --locked`：**68 passed**；`cargo test -p wb_headless --test longrun --locked`：**7 passed**；`tests/cli.rs` 33、`tests/full_stack.rs` 16（2 ignored）与报告一致。
- `cargo build -p wb_headless --release --locked`：成功（2m22s）。
- 无新外部依赖（`Cargo.toml`/`Cargo.lock` 未改）、`#![forbid(unsafe_code)]`、无 `unsafe`、分层未变（`wb_headless` 仍只依赖内核 crate）。

---

## 3. 合并与主进程建议

1. **`feat/v0-06-fauna-behavior`（`45d87ab`）**：对 main `b0eeaf6` **无文件冲突**（`git merge-tree` 仅返回树哈希）。可合并；建议合并后立即登记 4 个 follow-up（按优先）：
   - **A（P1-1）**：`wb_api::EntityExtView` 13 字段适配（DIR8→4 向 `facing`、补 `reason/target/sex/name_key`、`age_years`），删本地 `EntityExtView` 与 `wb_sim` 根同名导出，改用 `wb_api::view` 的 `ACTION_*/REASON_*/ANIM_*`。
   - **B（P1-2）**：content 物种对齐（`rabbit→hare`、`bird→swallow/eagle`；稳定 `u16 ↔ content id` 映射/`from_content` 适配器；报告补 LOD2 例外与 content 字段映射）。
   - **C（P1-3）**：`FaunaState` 接入 `SimSession` tick/事件/存档 + V0-05 `InitialFauna` 桥接（0-based 8 物种下标 → V0-06 2-based id；补 `sheep/boar/dragon` 或裁剪），使 `wb_headless scenario v0_slice` 可断言 V0-P06。
   - **D（P1-4）**：随 `fix/arch-passgrid-cell-fix` 合并适配 `habitat.rs`（`Cell::new` 第三参改 `u8`/用 `Cell::at`；评估直接复用 `WorldMap: PassGrid` 并移除 `WorldPassGrid`）。
2. **`feat/v0-18-soak-longrun`（`5c7db0e`）**：**可合并，但合并提交必须包含**：① `cli.rs`/`lib.rs` 冲突取并集；② `longrun.rs` `PanicDriver` 补 `type Command = Command;`；③ 接入 `RealDriver`（`DriverKind::Sim`，`auto` 优先 sim，显式 `sim/real` 不静默回退）与 `list`/测试更新；④ 机器判定加 `gate_eligible`/toy 非门禁（`soak.mjs` 默认对 toy 报 PENDING/非 0 退出，除非 `--allow-toy`）；⑤ 与 `feat/i0-verify-entry` 的 `verify.mjs` longrun 探针参数统一（P1-4）。在 ③④ 完成前，**不得**用本分支的 PASS 作为 V0-18/V0-P15 性能门禁或预算达标证据。
3. **审校环境提示**：共享 `CARGO_TARGET_DIR` 跨不同基线的 worktree 并行/先后构建会因 mtime 复用旧 crate 产物（本次实测 `wb_net`/`wb_data` 假失败）；建议各 worktree 用独立 target 目录或在切换 worktree 后 `cargo clean`（可写入 `COLLAB_WORKFLOW.md`）。

---

## 4. 局限
- 只读审校；未合并、未改分支源码；未在真实 1024² `v0_slice` 会话中运行 `FaunaState`（该接线尚未存在），故 V0-06 的真实生态/性能是在 `SimpleHabitat`/64² 测试场景与 256² 基准下评估。
- 基准与长跑在共享开发机（非空闲）上复跑；耗时绝对值受并发构建影响，仅确定性结果（哈希/计数/内存估算/生成哈希）可逐位对账。
- 审校期间 main 由 `96a9a4a` 推进到 `b0eeaf6`（合入 V0-01）；V0-06/V0-18 后续合并时若 main 再前进，需以最新头复核冲突与 `SimDriver`/`EntityExtView` 契约。
- 未运行 `wb_app --soak 600`（FPS/draw_calls/整机 RSS）——属 V0-10/12/16 范围，本审校只覆盖无头 `wb_headless longrun` 与 `scripts/soak.mjs`。

---

## 5. 修复复验（任务 `v0-18-soak-fix`，分支 `feat/v0-18-soak-longrun` @ `3debb34`）

> 复验对象：`feat/v0-18-soak-longrun` 修复提交 `3debb34`（worktree `game-worktrees/v0-18-soak-longrun`），已 `git merge main`（合入 `a84e261`，含 `9a12f0e` M-14 哈希单源/`GEN_VERSION=3` 与 `195a3c5` 测试金值重录）。修复环境：`CARGO_TARGET_DIR=E:ust	arget-soak`，Windows 11，rustc 1.100.1，共享非空闲机。
>
> 结论：**P1×4 已全部修复，P2×11 已全部修复（11/11）；真实 driver 已接入，真实门禁复跑产生真实 FAIL（内核尖峰），门禁不再被 toy 假通过**；可合并。

### 5.1 P1 修复核验（4/4）

| 编号 | 修复内容 | 核验证据 |
|---|---|---|
| P1-1 `gate_eligible` | `LongrunReport` 新增 `gate_eligible`/`gate_status`/`world_stepped`/`events_semantics` 与 `verdict.gate_eligible`；`compute_gate_eligibility`（仅 `driver=="sim"` + `gen.ran` + `ticks>0` + 无 panic/error + 完整 tick 为 `ELIGIBLE`，否则 `NOT_ELIGIBLE_*`）；`--ticks 0` 改判 WARN；退出码：0=门禁 PASS/WARN，2=FAIL，**3=PASS/WARN 但非门禁**；`soak.mjs` 对非门禁 `overall_verdict=PENDING`、默认退出码 3、`--allow-toy` 才 0（摘要仍 PENDING/`gate_eligible=false`）；`longrun_thresholds.json` 增 `gate_eligibility` 规则 | release 实跑：`--driver toy` 512²/2000t → `gate_eligible=false`、`gate_status=NOT_ELIGIBLE_TOY_DRIVER`、`world_stepped=false`、退出码 **3**；`soak.mjs --quick --driver toy` → `overall_verdict=PENDING`、退出码 **3**（`--allow-toy` → 0） |
| P1-2 RealDriver 接入 | `DriverKind::{Toy,Sim}`；`resolve_driver("auto"/"sim"/"real") → Sim`（`RealDriver` 包装 `wb_sim::session::SimSession`，`driver="sim"`）；`execute_longrun` 真实构造 `RealDriver`；`auto` 仅 `SimSession` 初始化失败回退 toy 并注明，显式 `sim/real` 失败报错（退出码 1）；`list`/USAGE/notes 更新 | 单测 `longrun_driver_selection_and_availability`/`longrun_gate_eligibility_matrix` 通过；集成 `longrun_cli_driver_sim_and_real_use_real_driver`（`auto/sim/real` → `driver="sim"`、`world_stepped=true`、无回退）、`longrun_cli_auto_real_gen_is_gate_eligible`（真实生成 + auto → `gate_eligible=true`/`ELIGIBLE`）通过；release `--driver auto` 实际步进 `SimSession`（hash `0x6094ad35a6b073aa`，metrics `tick=2000/due_systems=114415`） |
| P1-3 合并 main + `type Command` | 合并 main `a84e261`；`cli.rs`/`lib.rs` 冲突取并集（main 的 `gen_progress`/`real_driver`/`scenario_runner`/`sim_save` + 本分支 `longrun`）；`PanicDriver` 补 `type Command = Command;`；main 最新金值/测试（`GEN_VERSION=3`）保留 | `cargo check -p wb_headless --all-targets --locked` 通过；`cargo test -p wb_headless --test full_stack` 16 passed + 2 ignored；workspace 测试全绿 |
| P1-4 verify.mjs 参数 | 带入 `scripts/verify.mjs` + `scripts/verify.config.json`（源 `feat/i0-verify-entry`）；`stageLongrun` 重写为本 CLI 实际参数：3 个 seed（135/136/3271）× 20,000 tick + seed 135 × 32,000 tick，`--driver auto --progress-every 0 --out <evidence>/longrun_*`；移除 `--maps/--audit-every/--save-at/--compare-end/--genealogy` | `node --check scripts/verify.mjs` 通过；`node scripts/verify.mjs --list` 显示 `longrun 512^2×20,000 (seeds 135/136/3271) + 32,000 real-driver soak`；`grep` 确认旧参数仅存于注释 |

### 5.2 P2 修复核验（11/11）

1. 测试计数改正（`longrun.rs` 单测 14 项 + `cli.rs` 2 项、集成 8 项；`wb_headless --lib` 82 项）。
2. 阈值口径注：`longrun_thresholds.json` v1.1 + 报告 §5 说明 2.32/4.00 阶段分配 vs R0 TIER-02 4.0/8.0。
3. `--ticks 0` → `evaluate_budget` WARN（`ticks=0` 理由）+ `gate_eligible=false` + 退出码 3（单测/集成覆盖）。
4. `world_stepped: bool` 顶层字段；toy 下 notes 明示内存代理平凡。
5. `events_total` 语义：`events_semantics="driver_step_report_events"` + notes。
6. `soak.mjs`：schema 校验（缺/非数值 `step_ms`/`kind`/ticks → FAIL，不再默认 0）、`ticks_completed!=ticks_requested` → FAIL、`ticks==0` → WARN、`gate_eligible` 透传、PENDING 退出码 3。
7. 真实生成路径自动化测试 `longrun_cli_auto_real_gen_is_gate_eligible`（debug 测试中真实 `wb_world::gen` + `RealDriver`，约 1–2 s）。
8. `format_command_line` 对含空白/引号/反斜杠的 `--out` 加双引号（`quote_arg` + 单测）。
9. 报告 §4 键顺序按实际输出重写（`host` 后 `git_sha`，新增字段位置一致）。
10. `validate_longrun_args` 增加 `persons<=4096`、`threads 1..=256`、`progress_every<=MAX_TICKS`、`driver` 白名单校验 + 单测。
11. 单测临时目录改为 `CARGO_TARGET_DIR` → `CARGO_TARGET_TMPDIR` → crate 下 `target/tmp-longrun-unit`（无 `..`，不写 C 盘 TEMP）。

### 5.3 门禁与实跑复验

- `cargo fmt --all -- --check`：**通过**。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：**通过**。
- `cargo test --workspace --locked`：**通过，1773 passed / 0 failed / 12 ignored**（`wb_headless` lib 82、`tests/cli.rs` 33、`tests/longrun.rs` 8、`tests/full_stack.rs` 16 + 2 ignored）。
- `cargo build -p wb_headless --release --locked`：通过。

release 实跑（共享非空闲机；`rss_supported=false` Windows N/A）：

| 运行 | 结果 |
|---|---|
| `longrun --seed 3271 --size 512 --ticks 2000 --driver auto`（→ sim） | 退出码 **2** / `verdict=FAIL`（p99 44.1507 > peak 4.0 ms）；`driver=sim`、`world_stepped=true`、**`gate_eligible=true`/`ELIGIBLE`**；`gen.ran=true`（269.7 ms，content_hash `eaf2a6bd…fcc9d61a`）、`world_mem_bytes=4,235,808`、`land=138,820`、`tree=16,551`；`step_ms` p50 0.0175 / p95 0.0375 / p99 44.1507 / max 95.1548 / mean 0.9684 ms；`tick_debt` 40 超预算 / 1818.95 ms；`live` 64→0；`events_total=20`；`final_state_hash=0x6094ad35a6b073aa`；panics/errors 0 |
| `longrun --seed 3271 --size 512 --ticks 2000 --driver toy` | 退出码 **3** / `verdict=PASS`；`gate_eligible=false`/`NOT_ELIGIBLE_TOY_DRIVER`、`world_stepped=false`；p99 0.0005 ms；hash `0x1bb5ba426067a825`（旧 toy 哈希不变） |
| `longrun --seed 3271 --size 1024 --ticks 2000 --driver auto`（→ sim） | 退出码 **2** / `verdict=FAIL`（p99 279.89 > peak 8.0 ms）；`gate_eligible=true`；gen 2659 ms（`30067415…b02f8ea4`）、`world_mem_bytes=16,943,232`、`land=568,857`、`tree=61,090`；`step_ms` p50 0.0213 / p95 0.1485 / p99 279.89 / max 450.92 / mean 5.823 ms；`tick_debt` 41 / 11410.3 ms；`final_state_hash=0x788e900a3121604e`；panics/errors 0 |
| `node scripts/soak.mjs --quick --driver auto` | `overall_verdict=FAIL`、`budget_verdict=FAIL`、`gate_eligible=true`、`driver=sim`、p95 0.296 / p99 123.18 / max 136.72 ms；退出码 2 |
| `node scripts/soak.mjs --quick --driver toy` | `overall_verdict=PENDING`、`budget_verdict=PASS`、`gate_eligible=false`、`gate_status=NOT_ELIGIBLE_TOY_DRIVER`、p95 0.0002 / p99 0.0002 ms；退出码 **3**（`--allow-toy` → 0） |

> 关键发现（真实内核）：`SimSession` 真实步进下 P50/P95 远低于预算（512² P95 0.0375 ms、1024² P95 0.1485 ms），但 2000 tick 中稳定出现 40–41 个毫秒级尖峰（约 2%），使 P99 分别达 44.15 ms / 279.89 ms 而超 `peak_ms` 硬限 → 真实门禁 FAIL。这是对 main 内核周期性子系统/尖峰的有效性能缺陷线索（非本轮 V0-18 修复范围），也验证了 P1-1 的价值：此前 toy 驱动的 PASS 会掩盖该问题。

### 5.4 复验局限与合并提示

- 实跑在共享非空闲开发机，绝对耗时受后台负载影响；确定性字段（gen content_hash、land/tree/biome、world_mem_bytes、tick 计数、panics/errors、`gate_eligible`）可逐项对账。
- 合并提示：`scripts/verify.mjs`/`verify.config.json` 来自 `feat/i0-verify-entry` 并已在其上更新 `stageLongrun`；后续该分支与 main/其他分支合并时若冲突，应保留本分支 `stageLongrun` 参数实现。
- 仍属后续（非本修复范围）：定位并消除 sim 内核 ~2% tick 尖峰；Linux RSS / Windows RSS（整机侧）；`wb_app --soak 600` FPS/draw_calls。

---

## 5. V0-06 修复复验（任务 `v0-06-fauna-fix`，2026-12-18）

> 对象：`feat/v0-06-fauna-behavior`（修复提交 `c6738e5` + 最终提交；已合入 main `9a12f0e` 与 `5d1bc45`（含 V0-05 bootstrap、GEN_VERSION=3））。报告：`game/docs/V0_06_FAUNA_BEHAVIOR_REPORT.md`（已更新）。

### 5.1 P1×4 处理

| # | 问题 | 处理 | 证据 |
|---|---|---|---|
| P1-1 | 本地 `EntityExtView` 9 字段/DIR8 facing vs `wb_api::EntityExtView` 13 字段/4 向 | 删除本地结构、本地 `ACTION_*/ANIM_*` 副本与 `wb_sim` 根同名导出；`view.rs` 直接返回 `wb_api::EntityExtView`（13 字段：补 `reason/target/sex/name_key`、`age→age_years`、`facing` 经 `dir8_to_facing4` 映射 4 向；`target` 映射 `TargetRef::Agent/Cell`；人 `sex` 映射 `Person.sex`）；re-export `wb_api::view` 常量 | `crates/wb_sim/src/fauna/view.rs`；测试 `entity_ext_view_fauna_mapping`、`dir8_to_facing4_maps_all_directions`（全 8 方向）、`human_ext_view_mapping` |
| P1-2 | 内置 5 物种 `rabbit`/`bird`/id 2..6 与 content 101 不对应；缺 LOD2 例外 | 内置表扩为 **8** 物种，`name` = content id：`deer/wolf/hare/swallow/fish/sheep/boar/dragon` ↔ id `2..=9`（`SPECIES_CONTENT_IDS`）；`rabbit→hare`、`bird→swallow` 仅作别名；新增 `content_id_of/species_by_content_id/content_ids/from_content_species`（校验 8 content id + `SpeciesView.hp` 覆盖 `max_hp`）；报告补 LOD2 例外（Stat/Herd 仍按个体模拟）与 content 字段映射 | `crates/wb_sim/src/fauna/species.rs`；测试 `builtin_species_match_content_ids` |
| P1-3 | 未接入 `SimSession`/V0-05/场景；V0-05 0-based 8 物种与 V0-06 编号不兼容 | main 已合入 V0-05（`5d1bc45`）：新增 `fauna/v005.rs`（`V005_SPECIES_KEYS/IDS`、`species_id_for_v005_index/key`、`spawn_v005_animals(_checked)`、`spawn_initial_fauna(_checked)`、`fauna_system_from_initial_fauna`）与 `fauna/system.rs`（`FaunaSystem: SimSystem`，`Phase::Cycle`/order 40，经 `WorldMapHabitat` 步进，`EntityView` 投影，`event_count`）；`SimSession::register_system` 可一行接入；默认不自动注册（不改 main 既有会话哈希） | `crates/wb_sim/src/fauna/{v005.rs,system.rs}`；测试 `v005_species_index_adapter_aligns_ids`、`fauna_system_integrates_with_sim_session`、`v005_initial_fauna_real_bootstrap_bridge`（真实 `SessionBuilder` → `InitialFauna` → `SimSession::from_bootstrapped`） |
| P1-4 | `fix/arch-passgrid-cell-fix` 合入后 `habitat.rs` 旧 `Cell::new(x,y,Layer)` 编译失败 | 该分支截至 main `5d1bc45` **仍未合入**；按 main 现状写兼容：`habitat.rs` 与测试 24 全部改用结构字面量 `wb_path::Cell { x, y, layer }` + `wb_path::Layer::Ground as u8`（避开旧构造器；passgrid 分支 `wb_path` re-export `wb_api::path::{PassGrid,Profile,Mode}` 与 `wb_api::ids::{Cell,Layer}`，字段仍 `pub`，预期合入后可原样编译）；`WorldPassGrid` 保留，届时可删除并直接复用 `WorldMap: wb_api::PassGrid`（报告 §2.4/§8.5 注明） | `crates/wb_sim/src/fauna/habitat.rs`、`tests/behaviors.rs`（`wb_cell` 兼容构造）；`worldmap_habitat_and_passgrid_adapter` 通过 |

### 5.2 P2 处理（12 项中修 12 项）

1. 距离平方 `i32` 溢出 → `i64` 中间量 + `u32::MAX` 饱和（`d2_from_delta`/`dist2`）；测试 `large_map_distance_no_overflow`（宽度 50000）。
2. `SimpleHabitat::set_cost` 夹到 `10..=255`（`MOVE_ACC_CAP`）；测试 `simple_habitat_cost_clamp_and_spawn_checked`。
3. 新增 `spawn_checked` + `FaunaError::Impassable`；`spawn` 文档明示不校验落点；测试同上 + V0-05 checked 测试。
4. `FaunaTickStats.events` 改为本 tick 新入队条数（`step` 记录前后长度差）；测试 `tick_stats_events_counts_only_new_events`。
5. Hunt 目标丢失分支置 `action=Idle`（消除状态 Wander 与 action Attack/Hunt 一 tick 不一致）；测试 `hunt_target_lost_clears_action`。
6. `state_hash` 覆盖扩展：全部累计统计、配置、待 drain 事件队列、物种表；测试 `state_hash_covers_cfg_stats_events_and_species`；600 tick hash/基准 hash 已重录。
7. `from_defs` 校验扩展：成年≤寿命、阈值/休息阈值顺序、草食/杂食 graze>0、肉食 prey 非空且伤害>0、非捕食者无 prey、prey 存在/不自食；测试 `from_defs_rejects_degenerate_species`。
8. 事件队列上限 `FaunaConfig::max_pending_events`（默认 65536；0=不限）+ `FaunaStats::events_dropped`；测试 `events_queue_capped_and_counts_dropped`。
9. 报告勘误：`WorldPassGrid` 描述、`set_veg` 修订口径（块 `meta.revision`/dirty）、§8.10 P95 数值统一、`occludes=false`/`revision=0` 说明、LOD2 例外、EntityExtView/PassGrid/content 更新。
10. 测试缺口补齐：新增 12 个测试（内容 id、V0-05 适配、SimSession 集成、cost 夹紧、spawn_checked、events 计数、from_defs 退化、队列上限、大图距离、目标丢失、state_hash、V0-05 真实 bootstrap 桥）。
11. 空间索引 tick 起始快照（感知滞后 ≤1 tick）写入报告 §8.12。
12. 65535² 空间桶内存（≈400 MB）写入报告 §8.13；基准标签改为 hare/swallow 并重跑 3 次。

### 5.3 合并与门禁

- 合并：`git merge main`（`9a12f0e`，无冲突）→ 再合 `main` `5d1bc45`（V0-05 bootstrap + GEN_VERSION=3，无冲突）；`wb_sim/src/lib.rs`、`Cargo.lock` 并集；`full_stack` 金值随 main（GEN_VERSION=3）。
- 环境：`CARGO_TARGET_DIR=E:\rust\target-fauna-v2`（E 盘曾满，清理旧 `target-*` 可再生成缓存后新建）。
- `cargo fmt --all -- --check`：通过。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过（0 warning）。
- `cargo test --workspace --locked`：**1811 passed / 0 failed / 13 ignored**；`wb_sim` `behaviors`：**38 passed / 0 failed**。
- 基准复跑（release，3 进程，`crates/wb_sim/results/fauna_run{1,2,3}.txt`）：行为量逐项一致；N=1000 P95 中位 **958 µs**（758.8–1150.3，预算 4000 µs 的 ~24%）；N=200 P95 中位 69.8 µs；hash 重录为 `0x95f6f7812ba08fdc`（N=200）/`0x566e07fb6e99efcb`（N=1000）；600 tick 场景 hash `0xa852223c3fcdaa44`（行为量不变）。
- 结论：**4/4 P1 + 12/12 P2 已处理；可合并**（V0-05 已真实对接；passgrid 合入后仅需小改/删除 `WorldPassGrid`；`FaunaSystem` 需宿主显式注册，默认不改变既有会话行为）。
