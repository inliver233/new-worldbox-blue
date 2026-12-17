# 19-citybound 深度调研报告：Citybound

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径 / commit
  - 项目：Citybound（`citybound`，版本 0.3.0，`Cargo.toml:2-3`）
  - 仓库 URL：`https://github.com/citybound/citybound`（`git remote -v`）
  - 本地路径：`repos/19-citybound`
  - commit：`817de551d2bc96c90d0b7c74af4872454f42b44c`，作者 `aeickhoff`，时间 `2020-11-20T19:39:03+01:00`，提交信息 `Newest version of procedural architecture`。注意：本地 `.git` 仅有 1 条提交（`git log --oneline | wc -l` = 1），是单快照仓库，无法借助历史考察演进过程。
- 规模（`find`/`wc` 统计，排除 `.git`）
  - 文件 212 个、目录 74 个。
  - Rust：124 个 `.rs` 文件，共 22,004 行；其中 44 个 `kay_auto.rs` 为构建期自动生成，共 6,378 行（约 29%），手写 Rust 约 15,626 行。
  - 按 crate 分：`cb_simulation` 15,456 行、`cb_browser_ui` 2,693 行、`cb_planning` 1,873 行、`cb_util` 885 行、`cb_time` 706 行、`cb_server` 391 行。
  - 前端脚本：13 个 `.tsx`、17 个 `.js`、2 个 `.ts`，共 2,958 行；另有 1 个 `.less`、1 个 `index.html`。
  - 数据/配置：`modding/architecture_rules.yaml` 是仓内唯一显式"内容/规则"文件；3 个姓名文本表（`first_names.txt` 等）。
- 许可证 / 维护状态
  - 许可证：AGPL-3.0（`Cargo.toml:4`、`LICENSE.txt`）。
  - 状态：实验/半成品。最后提交停在 2020-11；`CONTRIBUTING.md` 明言采用 trunk-based development、"newest commits on master might temporarily be broken or represent work-in-progress state"。Cargo.lock 锁定 `kay 0.5.1`、`kay_codegen 0.3.10`、`compact 0.2.16`、`descartes 0.1.20`、`michelangelo 0.2.5`、`stdweb 0.4.20`、`noise 0.5.1`、`roaring 0.5.2`；构建脚本 `repo_scripts/tooling.js:4-6` 固定 Rust `nightly-2020-03-10` 与 `cargo-web 0.6.24`，今天已难直接构建。CI 为 GitHub Actions 三平台构建（`.github/workflows/build.yml`）与旧 `.travis.yml`。
- 一句话定位与核心玩法/用途
  - 一个"服务端 Rust 常驻模拟进程 + 浏览器 WASM/React 客户端"的城市建造模拟游戏：玩家在浏览器里用"手势（gesture）"规划道路/分区/建筑/植被，规划器把意图确定性地推导为"原型（prototype）"并 diff 成建造动作；模拟里道路车道、建筑、地块、家庭、企业、出行（Trip）、路口构造等各自是 Actor，家庭按资源需求在市场上找报价、步行/开车出行完成消费与生产，移民与开发经理动态地把新家庭/企业安置进空置地块并建造。核心卖点是 README 声称的"realism, collaborative planning and simulation of microscopic details"，但由代码可见当前落地的是微观交通 + 小型农业食物链经济 + 程序化建筑规则语言，离"完整城市"尚远。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

从源码结构可读出的设计目标（`README.md`、`Cargo.toml`、`cb_simulation/src/lib.rs`）：

1. **模拟与渲染彻底分进程**：模拟是独立 Rust 服务端（`cb_server/main.rs`），浏览器只做交互与渲染；服务端通过 HTTP 提供静态 WASM/JS 页面（`cb_server/browser_ui_server.rs:8-47`），通过 WebSocket 与浏览器里的 WASM 模拟节点互通。
2. **Actor 作为唯一并发/解耦单位**：几乎所有"有身份、有状态、会收到消息的东西"都是 Actor——车道 `Lane`、变道车道 `SwitchLane`、建筑 `Building`、空置地块 `VacantLot`、地块 `Lot` 构造、家庭（`Family`/`GroceryShop`/各农场等）、每次出行 `Trip`、市场 `Market`、规划管理器 `PlanManager`、建造协调器 `Construction`、时间 `Time`、植被 `Plant`、配置管理器、日志器，甚至浏览器侧的 UI 适配器也是 Actor。
3. **"规划 = 声明式意图 + 纯函数推导 + 差分动作"**：`cb_planning` 是独立的通用规划库，把用户的 `Gesture`（道路/分区/建筑/植被）存为版本化的 `PlanHistory`，用一组纯函数 `PlanningStepFn` 算出 `PlanResult`（原型集合 + 空间网格），再与旧结果做差分得到 `Construct`/`Morph`/`Destruct` 动作组，交给 `Construction` Actor 分帧执行。
4. **可协作、可撤销/重做、可局部预览**：每个 `Project` 保存 undoable/ongoing/redoable 三段历史，UI 只传 `KnownProjectState`/`KnownHistoryState`，服务端只回传增量 `PlanHistoryUpdate`/`ProjectUpdate`/`PlanResultUpdate`（`cb_planning/src/lib.rs:146-228, 290-317, 570-592`；`cb_planning/src/plan_manager/interaction/mod.rs:79-154`）。
5. **可持久化的 world**：服务端用 `ActorSystem::new_mmap_persisted(...)` 把整个模拟世界以 mmap 方式持久化到存档目录，可随时 Ctrl-C 或崩溃（`cb_server/main.rs:51-61, 75-76`）。

### 1.2 顶层模块图

```
+---------------------------- 浏览器 (Chrome/Firefox/Safari) ----------------------------+
|  React 16 + TS/TSX + antd + parcel (WebGL 渲染, Stage.js, gl-matrix, instancing)      |
|        ^  window.cbReactApp.boundSetState(...)  (WASM 用 stdweb js! 直接改 React state) |
|  cb_browser_ui (Rust -> wasm32-unknown-unknown, cdylib):                              |
|     Browser*UI actors (Planning/Transport/LandUse/Households/Vegetation/Time/Debug)    |
|     + 复用 cb_simulation / cb_planning / cb_time / cb_util (browser feature)            |
|     + kay::ActorSystem (Networking node id=1)  -- WebSocket --> ws://host:9999          |
+-------------------------------------------|--------------------------------------------+
                                            | kay 网络消息（ActorID 寻址 + 批处理/回合）
+-------------------------------------------|--------------------------------------------+
|  cb_server (Rust bin "citybound")         v                                            |
|  main.rs: 单线程主循环 -> Time::progress -> Temporal 广播 tick -> sleepers            |
|  init.rs: CLI/网络参数, FrameCounter, panic hook                                       |
|  browser_ui_server.rs: rouille 静态服务器(另一个线程), 注入 CB_* 网络参数到 index.html    |
|  ActorSystem::new_mmap_persisted(..., city_folder)                                     |
|  +-- cb_time:     Time, Temporal/Sleeper trait, 时间单位                                |
|  +-- cb_planning: PlanManager<Logic>, Construction<PK>, PlanHistory/PlanResult/Action  |
|  +-- cb_simulation:                                                                    |
|        planning (CBPlanningLogic: 3 个 step fn 组合)                                   |
|        transport (transport_planning / construction / lane / microtraffic /            |
|                   pathfinding{road_pathfinding, trip} / ui)                            |
|        land_use  (zone_planning / vacant_lots / buildings{architecture{language,…}} /  |
|                   construction / ui)                                                   |
|        economy   (resources / market / households{offer,task,8 种 kind}/               |
|                   immigration_and_development)                                         |
|        environment (vegetation: NaturalGrowth 植被)                                    |
|  +-- cb_util:    config_manager(YAML+notify 热重载), log, random(FnvRng), async_counter|
+-----------------------------------------------------------------------------------------+
```

### 1.3 目录职责表

| 目录 | 职责 | 关键入口/符号 |
|---|---|---|
| `cb_server/` | 可执行进程、CLI、HTTP 静态服务、主循环 | `main.rs:17 fn main`、`init.rs:38 match_cmd_line_args`、`browser_ui_server.rs:8 start_browser_ui_server` |
| `cb_time/` | 模拟时间单位与 Time Actor、定时唤醒 | `units.rs:1 TICKS_PER_SIM_SECOND`、`actors/mod.rs:18 struct Time`、`actors/mod.rs:9 trait Temporal`、`actors/mod.rs:13 trait Sleeper` |
| `cb_planning/` | 通用"规划-建造"框架：Gesture/Plan/Project/PlanHistory/PlanResult/Prototype/Action/Construction/PlanManager/PlanningLogic | `lib.rs:753 trait PlanningLogic`、`construction/mod.rs:49 struct Construction`、`plan_manager/mod.rs:25 struct PlanManager` |
| `cb_simulation/` | 具体城市模拟逻辑与数据模型 | `lib.rs:33 setup_common`、`lib.rs:48 spawn_for_server` |
| `cb_simulation/src/transport/` | 道路几何规划、车道/变道/路口构造、微观交通、分布式寻路、出行 | `transport_planning/mod.rs:189 calculate_prototypes`、`microtraffic/mod.rs:248 impl Temporal for Lane`、`pathfinding/mod.rs:13 trait Link` |
| `cb_simulation/src/land_use/` | 分区/建筑地块规划、空置地块切分、建筑与程序化建筑语言 | `zone_planning/mod.rs:135 calculate_prototypes`、`vacant_lots/mod.rs:69 split_for`、`buildings/architecture/language.rs:64 enum ArchitectureRule` |
| `cb_simulation/src/economy/` | 资源/库存、市场撮合、家庭决策与生产、移民与开发 | `households/mod.rs:50 trait Household`、`market/mod.rs:42 struct Market`、`immigration_and_development/mod.rs:67 struct ImmigrationManager` |
| `cb_simulation/src/environment/` | 植被（噪声自然生长 + 农田边缘） | `vegetation/mod.rs:105 calculate_prototypes` |
| `cb_util/` | 随机种子、异步计数器、日志 Actor、配置管理器与文件监视 | `random.rs:34 seed`、`async_counter.rs:2 struct AsyncCounter`、`config_manager/mod.rs:10 struct ConfigManager` |
| `cb_browser_ui/` | 浏览器 WASM UI Actor、JS 导出、React/TS 渲染 | `src/lib.rs:41 start`、`src/planning_browser/mod.rs`、`src/transport_browser/mod.rs` |
| `modding/` | 建筑规则 YAML | `architecture_rules.yaml`（`FamilyHouse` 定义在 143-149 行） |

### 1.4 构建期代码生成与 Actor 约定

每个 crate 的 `build.rs` 只有一行 `kay_codegen::scan_and_generate("src")`（如 `cb_simulation/build.rs`、`cb_planning/build.rs`）。`kay_codegen 0.3.10` 扫描源码中的 `struct`/`trait`/`impl`，为每个文件生成同目录 `kay_auto.rs`。以 `cb_time/src/actors/kay_auto.rs` 为例能清楚看到 Actor 系统的"编译期胶水"形态：

- 每个 Actor 结构体必须有一个 `id: XxxID` 字段，生成 `impl Actor for X`（`kay_auto.rs:141-150`）；Actor 句柄 `XxxID` 是 `RawID` 的 newtype（`kay_auto.rs:153-186`），`Copy`、可序列化、可哈希。
- 每个方法生成一个消息结构体 `MSG_Xxx_method(...)`，派生 `Compact, Clone`（`kay_auto.rs:72-73, 205-210`），并生成句柄上的发送方法 `world.send(self.as_raw(), MSG_...)`（`kay_auto.rs:196-202`）。
- `spawn` 先 `world.allocate_instance_id::<Time>()` 申请 ID，再向 `world.local_broadcast::<Time>()` 的本地 swarm 发送 `MSG_Time_spawn`，由注册的 spawner 构造实例（`kay_auto.rs:189-194, 219-223`）。
- trait 也被当作"Actor 接口"处理：如 `TemporalID`/`SleeperID`，通过 `register_trait`、`register_trait_message`、`register_implementor`、`add_handler` 注册（`kay_auto.rs:52-70, 118-136`）；实现该 trait 的任意 Actor 都能接收该 trait 消息，于是可以"面向接口广播"。
- 返回值 `Fate::Live`/`Fate::Die` 决定 Actor 是否在本次消息处理后销毁（例如 `Trip::finish` 返回 `Fate::Die`，`cb_simulation/src/transport/pathfinding/trip/mod.rs:70-105`；`Lane::unbuild` 在最后一个连接断开后 `Fate::Die`，`transport/construction/mod.rs:390-430`）。

### 1.5 一次典型运行的数据流/控制流

1. 启动：`main.rs:17` 解析 CLI（存档目录默认 `./city`、模式 local/lan/internet、HTTP 端口 1234、模拟端口 9999、`batch_msg_bytes=500000`、`ok_turn_dist` local=2/lan=10/internet=30、`skip_ratio=5`，`init.rs:38-119`）；新开线程跑 rouille 静态服务；主线程（Windows 下额外起一个 32MB 栈线程，`init.rs:121-135`）创建 mmap 持久化的 `ActorSystem` 并挂上 `Networking::new(0, [bind_sim, "ws-client"], …)`（`main.rs:51-61`）。
2. 注册与生成：`cb_simulation::setup_common(&mut system)` 依次调用时间、日志、`plan_manager::setup`、`construction::setup`、交通、经济、土地利用、环境各模块的 `setup`（`cb_simulation/src/lib.rs:33-46`）；`system.networking_connect()`；若无存档则 `spawn_for_server(world)` 创建根 Actor 并返回 `TimeID`（`lib.rs:48-58`）；`vegetation::spawn` 还会在启动时直接实现一个 `PlantIntent::NaturalGrowth` 的人工项目（`environment/vegetation/mod.rs:255-265`）。
3. 主循环每帧：`frame_counter.start_frame()` → `process_all_messages()` → 若 `skip_turns == 0` 则 `time.progress(world)` 再 `process_all_messages()` → `networking_send_and_receive()` 再 `process_all_messages()` → `networking_finish_turn()` 得到下一轮要跳过的回合数 `skip_turns = min(x, 100)` → `sleep_if_faster_than(120)`（`cb_server/main.rs:84-107`）。
4. `Time::progress` 对全局 `TemporalID` 广播 `tick(dt=1/TICKS_PER_SIM_SECOND, instant)`，然后唤醒所有到期的 `Sleeper`（`cb_time/src/actors/mod.rs:35-56`）。
5. 用户在浏览器画一条路：TS 调 WASM 导出 `start_new_gesture`/`set_intent` → WASM 里 `CBPlanManagerID::global_first(world)` 发消息到服务端 `PlanManager`（`cb_browser_ui/src/planning_browser/mod.rs:21-78`）→ 服务端更新 `Project.ongoing`，使预览缓存失效；下一帧浏览器对 `get_all_plans`/`get_project_preview_update` 带去 `Known*State` 拉取增量（`cb_browser_ui/src/planning_browser/mod.rs:245-274`）→ 浏览器端用同一套 `CBPrototypeKind` 生成预览 mesh；`implement_project` 时服务端把项目并入 `master_plan`、重算 `PlanResult`、差分出动作组交给 `Construction`，`Construction::tick` 再分帧、分组调用各原型的 `construct`/`morph`/`destruct` 生成 `Lane`/`SwitchLane`/`Building`/`VacantLot`/`Plant` Actor（`cb_planning/src/plan_manager/mod.rs:76-107`、`cb_planning/src/construction/mod.rs:136-160`）。
6. 模拟进行中：`ImmigrationManager` 定时尝试让新家庭搬入（`economy/immigration_and_development/mod.rs:100-180`）；家庭 Actor 随机选空闲成员，按需求挑报价、发 `Trip`；`Lane` Actor 在每 tick 推进其 `CVec<LaneCar>`；建筑、车道、植被的状态变化通过 `LandUseUI`/`TransportUI`/`VegetationUI` 等 trait 广播给浏览器里的 `Browser*UI` Actor，后者把 mesh/实例数组写入 React state 完成渲染。

## 2. 核心模拟循环与时间调度

### 2.1 主循环位置与结构

- 服务端主循环在 `cb_server/main.rs:84-107`（见上文 1.5 第 3 步），帧率上限 120 FPS（`init.rs:221-227 sleep_if_faster_than`）。页面静态服务在单独 OS 线程（`main.rs:32-34`），除此之外**模拟本身是单线程事件循环**：没有 `rayon`/线程池/分片运行时。
- 循环中三次 `system.process_all_messages()` 把"读网络消息→处理→广播 tick/产出消息→处理→发网络"切成清晰的阶段；`networking_send_and_receive()` 与 `networking_finish_turn()` 是 kay 的网络回合协议。
- 浏览器端主循环在 `cb_browser_ui/src/lib.rs:114-160`：用 `window.request_animation_frame` 驱动，每帧 `networking_send_and_receive()` → `process_all_messages()` → `FrameListenerID::local_broadcast(world).on_frame(world)`（各 `Browser*UI` 在此拉取数据）→ 再次收发 → 把 `networkingTurns`/`queueLengths`/`messageStats` 塞给 React 调试面板 → `networking_finish_turn()`，同样有 `skip_turns` 跳过机制（`lib.rs:121-156`）。

### 2.2 时间单位与固定步长

- `cb_time/src/units.rs:1-2`：`TICKS_PER_SIM_SECOND = 3`，`TICKS_PER_SIM_MINUTE = 60 * TICKS_PER_SIM_SECOND`。即 1 个模拟秒 = 3 tick，1 个 tick 的 `dt = 1/3` "模拟秒"（`cb_time/src/actors/mod.rs:37-41` 传入 `1.0 / (TICKS_PER_SIM_SECOND as f32)`）。
- `Ticks(u32)`、`Instant(u32)` 是 tick 计数；`Duration(u32)` 以秒为单位，有 `as_hours()/as_days()` 等换算（`units.rs:4-44, 60-103`）。`TimeOfDay` 以 `minutes_of_day: u16` 表示，`BEGINNING_TIME_OF_DAY = 7`，由 `Instant` 换算 `TimeOfDay::from`（`units.rs:105-165`）；`TimeOfDayRange` 支持跨午夜区间 `contains`（`units.rs:201-245`）。
- `Time` Actor（`cb_time/src/actors/mod.rs:17-23`）字段仅 `id`、`current_instant`、`sleepers: CVec<(Instant, SleeperID)>`、`speed: u16`。`progress` 每次被主循环调用时，执行 `for _ in 0..self.speed` 循环，每轮：广播 `TemporalID::tick`，弹出所有 `end < current_instant` 的 sleeper 并调用 `wake`，然后 `current_instant += Ticks(1)`（`actors/mod.rs:35-56`）。因此：
  - "模拟速度"只是每帧推进的 tick 数（倍数），没有时间缩放或暂停标志；`speed = 0` 时自然停表 `[推断]`。浏览器通过 `TimeID::global_first(world).set_speed(new_speed, world)` 设置（`cb_time/src/actors/ui/mod.rs:13-15`、`cb_browser_ui/src/time_browser/mod.rs:12-17`）。
  - 模拟时间与真实时间无绑定：服务端 120FPS、每帧至少 1 tick 时，1 个模拟秒（3 tick）在真实时间约 1/40 秒内走完；`[推断]` 这是"快进式"模拟而非实时。输出端仅用 `FrameCounter` 限帧。
- 定时唤醒：`wake_up_in(remaining_ticks, sleeper_id)` 计算 `wake_up_at = current_instant + remaining_ticks`，用键 `-(t.iticks())` 在 `sleepers` 上二分查找并插入（`actors/mod.rs:58-67`），由于按唤醒时间降序存放，`progress` 中 `last()` 是最早到期者，`pop()` 为 O(1)。注释自带的语义是 "wake when `end < current_instant`"，因此实际唤醒比名义时间晚不到 1 tick（`end <`, 且在本轮 `current_instant += 1` 之前判断）。
- `Sleeper` 的典型用途：`Construction::tick` 本身是 `Temporal`；`ImmigrationManager` 用 `IMMIGRATION_PACE = Duration(10)` 自我续约（`immigration_and_development/mod.rs:81, 98, 177-178`）；`DevelopmentManager` 用同样时长做超时清空；`Building` 每 10 分钟重试连接到道路（`land_use/buildings/mod.rs:234-261`）；`TripCreator` 在凑够 ≥2 条 lane 后 `wake_up_in(Ticks(50), …)` 再批量生成出行（`pathfinding/trip/mod.rs:209-238`）；`Household` 无问题时 `wake_up_in(DECISION_PAUSE = Ticks(200), …)`（`economy/households/mod.rs:40, 278, 544`）。
- 另有独立的任务结束调度器 `TaskEndScheduler`（`economy/households/tasks/mod.rs:38-89`）：一个 `CVec<(Instant, HouseholdID, MemberIdx)>`，`schedule` 以 `-(end.iticks())` 二分插入，`Temporal::tick` 在每 tick 弹出 `end < current_instant` 的条目并调用 `household.task_succeeded(member)`。`deschedule` 用 `retain` 线性删除。它把"成员干活需要若干模拟小时"从各自 household 的每 tick 检查收敛为一个全局有序数组。

### 2.3 系统执行顺序与分频/节流

- **执行顺序**由"谁先被 `process_all_messages` 处理"隐式决定：消息按产生顺序进入队列；`Time::progress` 先广播 tick，所有 `Temporal` Actor 依次收到（顺序未在仓内代码显式定义，`[推断]` 取决于 kay 内部队列与实例注册顺序），睡眠者在本 tick 的 tick 消息之后被唤醒。每个系统的阶段顺序实质上是"规划（PlanManager/Construction）→ 交通（Lane 等）→ 家庭/任务 → 市场/出行反馈"的任意交错，因为跨 Actor 全部走异步消息。
- **分频不是集中式系统调度器，而是"按 Actor 取模错峰"**，这是本项目最鲜明的节流手法：
  - `Lane::tick`：只有 `current_instant.ticks() % TRAFFIC_LOGIC_THROTTLING == instance_id % TRAFFIC_LOGIC_THROTTLING`（`TRAFFIC_LOGIC_THROTTLING = 10`）才做跟驰加速度计算；寻路同理按 `PATHFINDING_THROTTLING = 10`（`microtraffic/mod.rs:151-152, 254-255, 286-288`）。位置积分（`position += dt * velocity`）仍每 tick 执行（`microtraffic/mod.rs:352-357`）。
  - `Household::on_tick`：`(ticks + instance_id) % (UPDATE_EVERY_N_SECS * TICKS_PER_SIM_SECOND) == 0` 才 `decay(dt)`，即每 4 模拟秒衰减一次，且按实例错开相位（`economy/households/mod.rs:41, 745-752`）。
  - 车道间障碍物推送也按 `(ticks + 1) % 10 == partner.instance_id % 10` 错峰（`microtraffic/mod.rs:444-464`、`694-734`）。
  - 信号灯相位基于 `timings[(ticks / 30) % len]`，即每个相位 30 tick = 10 模拟秒，并用 `(ticks + 100) / 30` 生成黄灯过渡标志（`microtraffic/mod.rs:258-275`）。
- 这种设计的代价是可见的：各 Actor 的计算不同步（某车道在算加速度时邻车位置可能不同 tick），并且 `households/mod.rs:43` 注释抱怨代码生成器无法自动推导 `impl Into<RoughLocationID> for HouseholdID`。收益是无需中心调度表即可把 N 个 Actor 的计算摊到 N 个 tick 上，TRAFFIC 每 tick 只处理约 1/10 的车道逻辑。

### 2.4 事件队列、延迟任务与状态机

- 消息队列：kay `World::send` 发出的消息进入系统队列，`process_all_messages()` 排空（`main.rs:79-95`）。
- 延迟任务：`Time.sleepers`（一次性）与 `TaskEndScheduler.task_ends`（一次性）两类；没有通用的 cron/周期任务表。
- 状态机：
  - 家庭成员任务 `TaskState::{IdleAt, GettingReadyAt, InTrip(TripID), StartedAt(Instant, RoughLocationID)}`（`economy/households/tasks/mod.rs:12-18`）；`DecisionState::{None, Choosing(member, instant, top_problems, entries), WaitingForTrip(member)}`（`households/mod.rs:996-1005`）。
  - 移民管理器 `ImmigrationManagerState::{Idle, FindingBuilding(HouseholdTypeToSpawn)}`（`immigration_and_development/mod.rs:92-97`）。
  - 路口施工 `Construction` 以 `pending_constructables` + `queued_action_groups` 驱动：仅当 `pending_constructables` 为空时才从队首取出一个 `IndependentActions` 组并对其每个动作 `start_action`，子构造对象完成后回调 `action_done` 把自身从 pending 移除（`cb_planning/src/construction/mod.rs:70-73, 120-159`）。这实现了"按组、等全部完成再下一组"的分阶段施工流控。
- 后台/离屏模拟：无独立后台线程；服务端本身就是"离屏"的，浏览器只是视图。

## 3. 世界生成与环境模拟

### 3.1 生成管线

**不适用（常规地形/水文/气候类）：本仓库没有任何地形高度、水体、气候、生物群系或资源矿藏生成管线。** 世界是一个无界的二维笛卡尔平面（`descartes::P2`/`LinePath`，单位为米）；没有地图块、没有世界坐标原点以外的网格。能称之为"环境模拟"的只有 `cb_simulation/src/environment/vegetation/`：

1. **自然植被（`PlantIntent::NaturalGrowth`）**：`vegetation::spawn` 在启动时把该意图作为一个 `Project` 交给 `plan_manager.implement_artificial_project`（`environment/vegetation/mod.rs:255-265`）。推导函数 `calculate_prototypes`（`mod.rs:105-247`）：
   - 首次调用时用 `OCC_VEG_CELLS: static mut *mut Vec<(i32,i32)>` 懒惰缓存占据单元（`mod.rs:103, 170-195`）。以 `BasicMulti::new().set_seed(gesture_id.0.as_fields().0).set_octaves(9).set_persistence(0.98)` 为噪声（`mod.rs:171-174`），在 `-50..50 × -50..50` 的 100×100 单元上采样 `multi_noise.get([x/50.0, y/50.0]) > 0.12` 的单元才长植被（`mod.rs:176-192`）——覆盖约 1000m×1000m 的方形区域，单元边长 10m。
   - 每个占据单元在 `[x*10, y*10] ± 10.0` 抖动得到位置，类型由 `seed((x_cell,y_cell)).choose(&VEGETATION_TYPES)` 选（`mod.rs:199-207`）；`VegetationType` 共 5 级：`Shrub/Bush/SmallTree/MediumTree/LargeTree`（`mod.rs:18-34`）。原型 ID 由 `(gesture_id, x_cell, y_cell)` 哈希得到（`mod.rs:209-216`），因此同一意图重复推导是稳定集合。
   - 用 `area.add_winding_numbers_batching(&positions, …)` 对所有已建区域（道路铺装 `PavedArea`、已占用建筑 footprint、农田 `Field` 地块边界）批量算环绕数，剔除 `|winding| >= 0.01` 的植被点（`mod.rs:112-155, 219-240`）。即"建筑与道路会清掉其覆盖范围内的自然植被"。
   - 该缓存从未被清理，且 `[推断]` 只有当 gesture_id 首次生成时计算；`NaturalGrowth` 只有一个固定项目，所以实际只跑一次。
2. **农田边缘植被**：对 `Fact` 无——在遍历既有 `LotPrototype{occupancy: Occupied(BuildingStyle::Field)}` 时，沿地块外边界以 `seed(lot.original_lot_id)` 生成的 5–60m 随机间隔循环布置植物，类型随机从 5 类中选（`mod.rs:128-152`）。
3. **邻镇连接（`NeighboringTownConnection`）**：不是地形生成，而是"宏观周边"的几何占位：在 `zone_planning::calculate_prototypes` 中扫描所有非路口 `LanePrototype`，对 `|path.start()| > 300.0` 的 lane 按八分圆（octant 0..7，`mod.rs:244-348`）记录最远者，并在该处用 11 个顶点拼出一个"箭头"形区域（注释里给出 SVG 路径，`zone_planning/mod.rs:290-316`），生成 `LotPrototype{occupancy: Occupied(BuildingStyle::NeighboringTownConnection)}`。这些"邻镇"随后会被 `NeighboringTownTrade` 家庭占用为外部交易市场。
4. **人工添加的植被**：`PlantIntent::Individual(PlantPrototype)` 直接进入原型集合（`mod.rs:161-165`）；但仓内没有对外暴露的手势来画它（`CBGestureIntent` 有 `Plant(PlantIntent)`，UI 侧未见调用 `[推断]`）。

### 3.2 关键参数小结

| 项 | 值 | 锚点 |
|---|---|---|
| 植被单元大小/范围 | 10m；100×100 单元（-50..50） | `environment/vegetation/mod.rs:176-200` |
| 噪声 | `BasicMulti`，octaves=9，persistence=0.98，阈值 0.12 | `environment/vegetation/mod.rs:171-183` |
| 位置抖动 | ±10m | `environment/vegetation/mod.rs:201-203` |
| 邻镇距离阈值 | 300m | `land_use/zone_planning/mod.rs:260` |
| 车道宽/间距 | `LANE_WIDTH=3.9`，`LANE_DISTANCE=0.8*LANE_WIDTH=3.12`，`CENTER_LANE_DISTANCE=1.1*LANE_DISTANCE` | `dimensions.rs:5-7` |
| 道路端帽深度 | `ROAD_CAP_DEPTH=15.0` | `transport/transport_planning/mod.rs:238` |

### 3.3 元胞自动机/流体/热/化学

不适用：没有此类底层规则。植被只是规划原型而非演替模拟；没有土壤肥力、水源、污染物扩散等。

## 4. 实体、AI 与任务系统

### 4.1 实体表示

- 没有统一实体表/ECS/ID 池；每个实体类型是独立 Actor 结构体 + 专属 ID newtype（`RawID` + 泛型标记）。**"实体引用"就是消息句柄**：`LaneID`、`SwitchLaneID`、`BuildingID`、`VacantLotID`、`PlantID`、`FamilyID`/`GroceryShopID`/…、`TripID`、`HouseholdID`、`PlanManagerID`、`ConstructionID<PK>`。
- 特殊的是**"子实体"不占 Actor**：一辆车不是 Actor 而是 `Lane.microtraffic.cars: CVec<LaneCar>` 中的值（仅 `TripID` 指向独立的 `Trip` Actor，`microtraffic/mod.rs:79-86`；`trip/mod.rs:16-23`）；建筑内的户（`Unit`）也是 `Building.units: CVec<Unit>` 的值（`land_use/buildings/mod.rs:24-25, 63-72`）；家庭成员是 `HouseholdCore.member_resources`/`member_tasks` 的下标 `MemberIdx`（`households/mod.rs:18-29`）。这构成一个隐式的"批量实体"层：少量 Actor + 大量值类型数组。

### 4.2 需求/目标/计划/决策 AI

家庭 AI 是"效用评分 + 市场撮合 + 状态机"，不是行为树/GOAP：

1. **需求建模**：`Resource` 枚举 11 项：`Wakefulness, Satiety, Money, Groceries, Produce, Grain, Flour, BakedGoods, Meat, DairyGoods`（`economy/resources.rs:1-20`，注释掉了 Entertainment/Services/Wood/Furniture/TextileGoods/Clothes/Devices 等）。库存 `Inventory = ResourceMap<f32>`，以按 `Resource` 排序的 `CVec<Entry>` 实现，`get/insert/remove` 二分，`ResourceMap` 共 11 个可能键，线性/小常数开销（`economy/resources.rs:58-128`）。
2. **对齐**（trait `Household`，`economy/households/mod.rs:50-64`）：每个 kind 实现 `is_shared`（资源是全家共享还是成员私有）、`supplier_shared`、`importance(resource, TimeOfDay)`（12 格两小时重要度查表）、`interesting_resources`、`decay`，以及默认的 `graveness = -amount * importance`（`mod.rs:60-62`）。例：`Family::importance` 对 Wakefulness/Satiety/Money/Groceries 给出 12 个两小时权重（`household_kinds/family/mod.rs:140-154`）。
3. **问题排序**：`top_problems` 把家庭共享库存与指定成员私有库存中的资源按 `graveness > 0.1` 过滤、按 graveness 升序排序（注意比较器按 `OrderedFloat(i)` 升序，而 graveness 为负缺口绝对值乘以 importance，缺口越大 graveness 越负→排越前），截断 `N_TOP_PROBLEMS = 5`（`households/mod.rs:39, 244-263`）。`[推断]` 实际含义是"最缺的前 5 种资源"。
4. **触发决策**：`update_core` 在 `decision_state == None` 时收集所有 `IdleAt(loc)` 成员；用 `seed((current_instant.ticks(), self.id()))` 选一个；调用 `find_new_task_for`（`households/mod.rs:219-242`）。注意随机只由当前 tick 与自身 ID 决定，同一时刻不同家庭只靠 ID 区分 `[推断]` 会呈现某种确定性轮流。
5. **市场查询与异步聚合**：对每个 top problem：
   - 如果已有惯用报价（`used_offers`/`member_used_offers`），直接 `offer.household.evaluate(...)`，`AsyncCounter::with_target(1)`；
   - 否则向单例 `MarketID::global_first(world).search(instant, location, resource, requester)`（`mod.rs:285-340`；`market/mod.rs:55-76`），`Market` 按资源存 `CVec<OfferID>`（`offers_by_resource: CDict<Resource, CVec<OfferID>>`），逐个让出售方家庭的 offer 调用 `evaluate`，并先回调 `expect_n_results(resource, n)` 设置期望计数（`market/mod.rs:36-39, 63-75`）。
   - `Household::evaluate` 检查 `opening_hours.end_after_on_same_day(TimeOfDay::from(instant))`，若开着就 spawn 一个瞬态 `TripCostEstimator` 计算"从求购者位置到本店"的出行成本（`households/mod.rs:762-811`）。`TripCostEstimator` 解析起终点的 `RoughLocation` → `PreciseLocation`，然后向起点 lane 发 `get_distance_to`（走路由表），拿到距离后以 `ASSUMED_AVG_SPEED = 10.0 m/s` 估算旅行时间 `Duration((distance / 10.0) as u32)`，把它加到 `deal.duration` 上，并把 `opening_hours` `earlier_by(travel_time)`（`market/mod.rs:193-233`）。完成后返回给求购家庭并 `Fate::Die`。
   - 求购方 `update_results` 收到 `ResultAspect::SetTarget/AddDeals`，只保留"现在正在营业"的 deal，计算 usefulness：`deal_usefulness = Σ_r (delta_r * graveness_r) / deal.duration.as_seconds()`（`households/mod.rs:347-456`）；`AsyncCounter.is_done()`（`count == target`）时进入 `choose_deal`（`cb_util/src/async_counter.rs:30-32`）。这里用"计数到齐"而非超时来做并发扇出的汇聚；若某个出售方从不回复，决策将一直挂起 `[推断]`（虽然 `evaluate` 的两条分支都会回调一次）。
6. **成交**：`choose_deal` 取 usefulness 最大的 `EvaluatedDeal`，把成员任务改写为 `GettingReadyAt`，登记 `started_using`，向出售家庭发 `request_receive_deal`（出售方立即 `provide_deal` 扣除库存、求购方 `receive_deal` 入账，形成"瞬时转账"），再 `start_trip` 生成 `Trip`（`households/mod.rs:458-574, 813-835`）。若没找到合适 deal，回到 `None` 并睡 `DECISION_PAUSE`。
7. **出行**：`Trip` Actor 创建时并行解析起点与终点 `RoughLocation`（`trip/mod.rs:46-68, 108-174`）；两端都解析后，`location_resolved` 直接向起点 lane 发 `add_car(LaneCar{ trip, position: source.offset, velocity: 0, max_velocity: 8.0, destination, next_hop_interaction: None })`。之后 `Trip` 只在完成时被 lane 回调 `finish(TripResult)`，并转发给 `TripListener`（即家庭）`trip_result`，自身 `Fate::Die`。
8. **到达后**：家庭 `on_trip_result`：成功则 `start_task`→`TaskEndScheduler.schedule(start + task.duration)`，标记 `offer.started_actively_using`，状态进入 `StartedAt`；失败则撤销 deal（`request_receive_undo_deal` 反向转账）并 `stop_task`（`households/mod.rs:587-743`）。任务到期由 `TaskEndScheduler` 调 `task_succeeded`→`stop_task` 回 `IdleAt` 并以 `wake_up_in(Ticks(0))` 立刻重新决策。
9. **生产/衰减**：各 kind 在 `decay(dt)` 中按 `dt.as_days()`/`dt.as_hours()` 计算产出与消耗。例如 `Family::decay` 用 `seed((self.id, i))` 生成 0.8–1.2 的个性系数（`family/mod.rs:169-207`）；`GroceryShop` 每 sim 天"生产"500 Groceries 并消耗 Meat 20%、Dairy 10%、Produce 10%、Grain 5%、Flour 1%、BakedGoods 30%（`grocery_shop/mod.rs:102-137`）；`Mill` 每天 +800 Flour、-800 Grain（`mill/mod.rs:95-110`）——本质是自给自足的"转换配方"，不是基于投入约束的产业链。

### 4.3 任务分配、优先级与抢占

- 任务的所有权在家庭内部（`member_tasks: CVec<Task>`），没有全局工作队列；市场是"分布式撮合"。`Offer` 有 `max_users`（如 Grocery 的 Groceries 报价限 16 人，工资报价限 5 人；`grocery_shop/mod.rs:36-55`；`neighboring_town_trade/mod.rs:29-132` 各种上限），`started_using` 在 `users.len() >= max_users` 时从市场撤下报价；并带一个明显的 hack：若并发超额（`users.len() > max_users`），就调用后来者的 `user.stop_using(...)` 回滚（`households/mod.rs:837-872`，注释自承 "super hacky… Replace this with a proper contract where the households waits for confirmation"）。`withdrawal_confirmed` 处也留有竞态 TODO（`households/mod.rs:944-950`），即"撤销确认后才通知旧用户"期间新用户仍可能挂上报价。
- 抢占：`reset_member_task` 可强制 `stop_task`；若成员 `InTrip`，`stop_task` 以 `TripFate::ForceStopped` 结束 trip 走失败路径（`households/mod.rs:703-743`）。
- 无优先级队列、无时间片、无小队/群体行为。

### 4.4 寻路与空间索引

**寻路是"分布式路由表"而不是中心化 A***，实现在 `cb_simulation/src/transport/pathfinding/mod.rs`，通过 `trait Link`（`mod.rs:13-265`）同时被 `Lane` 实现（`road_pathfinding/mod.rs:9-116`）：

- 节点是 `Lane`/`SwitchLane`；`Link::successors()` 返回 `Next` lane 与 `Switch` 目标（带车道变换代价：左 5.0、右 3.0，`road_pathfinding/mod.rs:48-90, 136-137`）；`predecessors()` 返回 `Previous` 与反向 `Switch`。
- 路由的"锚点"是 landmark：非路口 lane（`can_be_landmark() = !on_intersection`，`road_pathfinding/mod.rs:34-36`）在其 `predecessors().len() >= MIN_LANDMARK_INCOMING(3)` 且自身尚无 `location` 时自任 landmark（`mod.rs:53-65`）。其他 lane 从后继 `join_landmark(...)` 学习位置（`Location{landmark: LinkID, link: LinkID}`，`mod.rs:286-325`），保留 `hops_from_landmark: u8` 并只传 `hops < IDEAL_LANDMARK_RADIUS(3)` 的路由（`mod.rs:350`，`on_routes` 过滤条件在 `mod.rs:135-142`）；`learned_landmark_from` 用于同一来源的更新覆盖。
- 每个 lane 维护 `routes: CHashMap<Location, StoredRoutingEntry{outgoing_idx: u8, distance: f32, distance_hops: u8, learned_from: LinkID}>`（`mod.rs:273-284, 336-342`）：`outgoing_idx` 直接作为该 lane `connectivity.interactions` 的下标用于下一跳选择（`microtraffic/mod.rs:178-194` 读取 `StoredRoutingEntry.outgoing_idx`）。
- 收敛机制：`on_connect()` 设 `routing_timeout = ROUTING_TIMEOUT_AFTER_CHANGE(15)`；`on_disconnect()` 清空 routes 并置 `routes_changed`、`query_routes_next_tick`（`mod.rs:25-35`）。`pathfinding_tick` 中 `routing_timeout` 递减到 0 后才处理：若 `query_routes_next_tick` 则向每个 successor 发 `query_routes`；若 `tell_to_forget_next_tick` 非空则向所有 predecessor 发 `forget_routes`；若 `routes_changed` 则重新向上游 predecessor 推送 `query_routes`（`mod.rs:67-97`）。`query_routes` 把自有 routes 加上连接代价和 `self_as_route()`（仅非路口 lane 自报，代价为自己的长度）发给请求者；`on_routes` 只接受"比现有距离更短"的条目，并只接受满足 landmark/跳数/同 landmark 条件的目的地（`mod.rs:99-171`）；`forget_routes` 只删 `learned_from == from` 的条目并把被删项转告上游（`mod.rs:173-188`）。`join_landmark` 在改变位置前先把旧路由及旧 location 作为 `tell_to_forget_next_tick`，并通知 `attachees` `location_changed`（`mod.rs:217-239`）——`Building` 就是 `Attachee`（`buildings/mod.rs:211-232`），道路拆除时 `on_unbuild` 通知建筑位置失效（`road_pathfinding/mod.rs:118-122`），建筑继而每 10 分钟尝试重连（`buildings/mod.rs:234-261, 470-507`）。
- `Location` 是 `(landmark lane, link lane)` 二元组，`Location::landmark_destination()` 用于查询"只到 landmark 层"的粗略路由：`get_distance_to` 先查精确 location，再退回 `destination.landmark_destination()`（`mod.rs:243-256, 312-325`）。这相当于用 landmark 分层压缩路由表规模（`[归纳]` 类似层次路由/地标路由）。
- 没有空间索引（R-tree/网格）用于临近查询：所有"附近"关系都通过几何库 `descartes` 的 `project_with_max_distance`、`Area` 包含/相交计算，或通过 Actor 间关系（`connectivity.interactions`）遍历。`[推断]` 在万级车道时会成为瓶颈。
- 路口寻路：`Trip` 创建后沿 `next_hop_interaction` 在 lane 间跳转；每个 lane 的 `Interaction::{Next, Previous, Conflicting, Switch}` 同时承载交通让行语义与寻路图边（`lane/connectivity.rs:30-54`）。

## 5. 宏观系统

本仓库的"宏观"只有**经济—人口—土地开发闭环**，且是微缩演示级；**没有国家/文明/文化/宗教/政治/军事/健康/税收/财政/污染/交通需求预测（RCI）等系统**。

### 5.1 经济体

- 8 种家庭/企业 kind 在 `households::setup` 注册（`economy/households/mod.rs:1053-1065`）：`Family`（3 口人，`immigration_and_development/mod.rs:191`）、`GroceryShop`、`GrainFarm`、`CowFarm`、`VegetableFarm`、`Mill`、`Bakery`、`NeighboringTownTrade`。各自在 `move_into` 里写死初始 `Offer` 列表与 `decay` 配方（如 `grocery_shop/mod.rs`、`mill/mod.rs`、`family/mod.rs:36-57` 给自家提供 16:00–11:00 的 "Wakefulness +3.0，1 小时，内部报价"——即成员可通过消费自己的内部报价"睡觉"；`neighboring_town_trade/mod.rs:29-183` 给外部市场提供 Money 50/5h（300 人上限）、Groceries/Produce/Grain/Flour/BakedGoods/Meat/DairyGoods 等固定价格报价，是其与外界唯一的贸易接口）。
- `Deal { duration, delta: Inventory }`，`main_given()` 取 delta 中第一个正量资源作为主商品（`market/mod.rs:10-34`）；一笔交易是"同时转移多种资源"，因此买卖双方库存同步变动（`receive_deal`/`provide_deal`，`households/mod.rs:69-89`）。
- 市场是单例 Actor（`MarketID::spawn`），无价格发现、无供需定价、无货币总量约束——价格全部硬编码在各 kind 的 `Offer::new` 参数中。

### 5.2 微观—宏观耦合点与更新频率

| 耦合 | 机制 | 频率/触发 | 锚点 |
|---|---|---|---|
| 人口→住房 | `ImmigrationManager` 按权重随机选 `HouseholdTypeToSpawn`（Family 1.0、GroceryShop 0.2、CowFarm 0.3、VegetableFarm 0.26、GrainFarm 0.2、Mill 0.2、Bakery 0.2，归一化后 `seed(current_instant).gen_range(0, total)`） | 每 10 模拟秒（`IMMIGRATION_PACE = Duration(10)`） | `immigration_and_development/mod.rs:98-149` |
| 住房匹配 | `BuildingID::global_broadcast(world).try_offer_unit(required_unit_type, self.id, world)`；第一个有该空 `UnitType` 的建筑回调 `on_unit_offer` 即搬入 | 每次 wake 的 Idle→FindingBuilding 状态转换 | `mod.rs:158-167, 182-222`；`land_use/buildings/mod.rs:99-126` |
| 供给不足→开发 | 若一个周期后仍处于 `FindingBuilding`，则 `DevelopmentManager::try_develop(style)` | 下一个 10 sim 秒 wake | `mod.rs:168-174, 248-261` |
| 选址 | `VacantLotID::global_broadcast(world).suggest_lot(style, self.id, world)`；所有空置地块检查 `zone_configs` 中是否有 `building_style.can_appear_in(land_use)` 并几何试切，**第一个成功回调者**被采纳，其余忽略（`on_suggested_lot` 只检查 style 相等后即清空 `building_to_develop`） | 事件驱动 | `vacant_lots/mod.rs:304-338`；`immigration_and_development/mod.rs:263-290` |
| 人工开发项目 | `plan_manager.implement_artificial_project(Project::from_plan(Plan::from_gestures(Building(intent))), based_on: vec![prototype_id])`，前提是 `based_on` 原型仍在 `master_result` 中，否则记日志丢弃 | 事件驱动 | `cb_planning/src/plan_manager/mod.rs:109-130` |
| 建筑单元↔家庭 | `Building.units: CVec<Unit(Option<HouseholdID>, UnitType)>`，`units_for_style` 决定每种风格提供哪些单元：`FamilyHouse` 1×Dwelling、`GroceryShop` 1×Retail、`Field` 1×Agriculture、`Mill` 1×Mill、`Bakery` 1×Bakery、`NeighboringTownConnection` 1×NeighboringTownTrade + 5×Dwelling（`FAMILIES_PER_NEIGHBORING_TOWN = 5`） | 构造时 | `land_use/buildings/mod.rs:24-48, 293-313` |
| 拆除→家庭消失 | `Building::destruct` 把所有家庭 `destroy()`，家庭注销市场报价、停止使用他人报价，待建筑内无家庭时 `finally_destroy` | 事件驱动 | `buildings/mod.rs:159-168, 192-204`；`households/mod.rs:184-216` |

## 6. 关键数据模型与数据结构

### 6.1 基础容器与序列化约定

- 使用 `compact` crate（0.2.16）的容器：`CVec<T>`（可重定位的紧凑向量，`Compact` trait）、`CHashMap<K,V>`、`CDict<K,V>`（按键有序的 map，见 `market/mod.rs:44`、`households/mod.rs:280` 的 `CDict::<Resource, _>::new()`）、`COption<T>`、`CString`；派生 `#[derive(Compact, Clone)]` 或配合 `compact_macros`。这些类型同时满足 kay 的跨节点消息序列化（`serde-serialization` feature）与 mmap 持久化所需的"可整体搬移、内部指针为相对偏移"的内存布局 `[归纳]`（见 `cb_simulation/Cargo.toml` `compact = { version = "0.2.16", features = ["serde-serialization"] }`、`kay = { version = "0.5.1", …, features = ["serde-serialization"] }`）。
- **非持久化状态**用 `kay::External<T>`：`ConfigFileWatcher` 的 notify watcher/receiver（`cb_util/src/config_manager/mod.rs:83`）与浏览器 UI Actor 的 `Browser*UINonPersistedState`（`cb_browser_ui/src/planning_browser/mod.rs:140, 157-172`、`transport_browser/mod.rs:11, 28-36`）。
- `AsyncCounter { count, target: Option<usize> }`（`cb_util/src/async_counter.rs`）是轻量"扇出-汇聚"计数器；没有超时字段。
- 随机：`FnvRng` 以 `FnvHasher` 反复哈希当前 seed 产生下一个 u64；`seed(x)` 把任意 `Hash` 值哈希为 RNG（`cb_util/src/random.rs:8-40`）。`uuid()` 使用 `thread_rng`（`random.rs:42-44`），用于 `GestureID`/`StepID`/`ProjectID` 等身份标识（`cb_planning/src/lib.rs:38-48`）。

### 6.2 核心结构字段表（节选）

| 结构 | 关键字段 | 语义 | 锚点 |
|---|---|---|---|
| `Time` | `current_instant`, `sleepers: CVec<(Instant, SleeperID)>`, `speed` | 全局 tick 与定时器 | `cb_time/src/actors/mod.rs:17-23` |
| `Lane` | `id`, `construction: ConstructionInfo{length, path: LinePath, progress, unbuilding_for, disconnects_remaining}`, `connectivity: ConnectivityInfo{interactions: CVec<Interaction>, on_intersection}`, `microtraffic: Microtraffic`, `pathfinding: PathfindingCore` | 一段有向车道 = 一个 Actor | `transport/lane/mod.rs:11-18`；`transport/construction/mod.rs:108-115` |
| `SwitchLane` | `construction`, `connectivity: SwitchConnectivityInfo{left, right, left_distance_map, right_distance_map}`, `microtraffic: TransferringMicrotraffic` | 相邻平行车道间的变道带 | `lane/mod.rs:42-48`；`lane/connectivity.rs:21-27` |
| `Microtraffic` | `obstacles: CVec<(Obstacle, LaneLikeID)>`, `cars: CVec<LaneCar>`, `timings: CVec<bool>`, `green/yellow_to_green/yellow_to_red` | 车道内交通状态 | `microtraffic/mod.rs:19-27` |
| `Obstacle` | `position: OrderedFloat<f32>`, `velocity`, `max_velocity` | 一维车道坐标系中的障碍 | `microtraffic/mod.rs:53-58` |
| `LaneCar` | `trip: TripID`, `as_obstacle`, `acceleration`, `destination: PreciseLocation`, `next_hop_interaction: Option<u8>` | 车是值，唯一身份是 trip | `microtraffic/mod.rs:79-86` |
| `Interaction` | `Previous{previous, previous_length}` / `Next{next, green}` / `Conflicting{conflicting, start, conflicting_start, end, conflicting_end, can_weave}` / `Switch{via, to, is_left, start, end}` | 车道拓扑 + 让行关系 | `lane/connectivity.rs:29-54` |
| `PathfindingCore` | `location: Option<Location>`, `hops_from_landmark: u8`, `learned_landmark_from`, `routes: CHashMap<Location, StoredRoutingEntry>`, `routes_changed`, `tell_to_forget_next_tick`, `query_routes_next_tick`, `routing_timeout: u16`, `attachees` | 分布式路由状态 | `pathfinding/mod.rs:273-284` |
| `Trip` | `id`, `rough_source`, `rough_destination`, `source/destination: Option<PreciseLocation>`, `listener: Option<TripListenerID>` | 一次出行 Actor | `trip/mod.rs:16-23` |
| `TripFate` | `Success(Instant)`, `SourceOrDestinationNotResolvable`, `NoRoute`, `RouteForgotten`, `HopDisconnected`, `LaneUnbuilt`, `ForceStopped` | 失败原因分类 | `trip/mod.rs:32-41` |
| `HouseholdCore` | `resources: Inventory`, `member_resources: CVec<Inventory>`, `member_tasks: CVec<Task>`, `decision_state`, `used_offers`/`member_used_offers: ResourceMap<OfferID>`, `provided_offers: CVec<Offer>`, `being_destroyed` | 家庭共享状态（trait 默认方法基于它） | `economy/households/mod.rs:1008-1017` |
| `Offer` | `offering_member`, `opening_hours: TimeOfDayRange`, `deal: Deal`, `max_users`, `is_internal`, `users: CVec<(HouseholdID, Option<MemberIdx>)>`, `active_users`, `being_withdrawn` | 一个可供市场检索/使用的报价 | `households/offers/mod.rs:15-25` |
| `Plan` / `PlanHistory` | `step_id`, `gestures: CHashMap<GestureID, Gesture<GI>>`；`gestures: CHashMap<GestureID, VersionedGesture<GI>>`, `steps: CVec<StepID>` | 一次编辑步骤；全部步骤的有序历史 | `cb_planning/src/lib.rs:50-54, 77-81` |
| `Project` | `undoable_history: CVec<Plan>`, `ongoing: Plan`, `redoable_history: CVec<Plan>` | 一个用户项目的三段历史 | `cb_planning/src/lib.rs:230-235` |
| `PlanResult` / `Prototype` | `prototypes: CHashMap<PrototypeID, Prototype<PK>>`, `grid: PrototypesSpatialGrid<PK>`；`Prototype{id, kind, representative_position}` | 推导结果与确定性身份 | `cb_planning/src/lib.rs:475-479, 611-616` |
| `PrototypeID` / `Constants` | `PrototypeID(u64)`；`from_influences`：`seed(influences).next_u64()`；`add_influences`：`seed((self.0, influences)).next_u64()` | 内容寻址的确定性 ID | `cb_planning/src/lib.rs:632-643` |
| `Building` | `units: CVec<Unit>`, `lot: Lot`, `location: Option<PreciseLocation>`, `style: BuildingStyle`, `being_destroyed_for`, `started_reconnect` | 建筑 Actor | `land_use/buildings/mod.rs:63-72` |
| `Lot` | `area: Area`, `original_area: Area`, `original_lot_id: u32`, `zone_configs: CVec<ZoneConfig>`, `road_boundaries: CVec<LinePath>` | 地块几何与用途 | `land_use/zone_planning/mod.rs:56-63` |
| `LotPrototype` | `lot: Lot`, `occupancy: LotOccupancy::{Vacant, Occupied(BuildingStyle)}` | 地块的原型 | `zone_planning/mod.rs:123-133` |

### 6.3 精炼代码片段

**（1）`Time::progress`（`cb_time/src/actors/mod.rs:35-56`）——速度倍率与定时器都在一个 tick 循环里：**

```rust
pub fn progress(&mut self, world: &mut World) {
    for _ in 0..self.speed {
        TemporalID::global_broadcast(world).tick(
            1.0 / (TICKS_PER_SIM_SECOND as f32),
            self.current_instant,
            world,
        );
        while self.sleepers.last()
            .map(|&(end, _)| end < self.current_instant).unwrap_or(false)
        {
            let (_, sleeper) = self.sleepers.pop().expect("just checked that there are sleepers");
            sleeper.wake(self.current_instant, world);
        }
        self.current_instant += Ticks(1);
    }
}
```

**（2）智能驾驶员模型（IDM）加速度（`transport/microtraffic/intelligent_acceleration.rs:5-35`）：**

```rust
pub fn intelligent_acceleration(car: &Obstacle, obstacle: &Obstacle, safe_time_headway: f32) -> f32 {
    let car_length = 4.0;
    let acceleration = 0.4;
    let max_deceleration: f32 = 5.0;
    let desired_velocity = car.max_velocity;
    let acceleration_exponent = 4.0;
    let minimum_spacing = 4.0;
    let net_distance = *obstacle.position - *car.position - car_length;
    let velocity_difference = car.velocity - obstacle.velocity;
    let s_star = minimum_spacing + 0.0f32.max(
        car.velocity * safe_time_headway
            + (car.velocity * velocity_difference / (2.0 * (acceleration * COMFORTABLE_BREAKING_DECELERATION).sqrt())),
    );
    (-max_deceleration).max(
        acceleration * (1.0 - (car.velocity / desired_velocity).powf(acceleration_exponent)
            - (s_star / net_distance).powf(2.0)),
    )
}
```

即标准 IDM：`a = a_max·[1 − (v/v0)^4 − (s*/s)^2]`，`s* = s0 + max(0, v·T + v·Δv/(2√(a_max·b)))`，`a_max=0.4`、`b=0.4`、`s0=4`、T 为 2.0/3.0/1.0（分别用于前车/障碍物/变道场景），并钳制不小于 `-5.0`。

**（3）`Building` 的建造/拆除/变形回调（`land_use/buildings/mod.rs:175-205`）——原型到 Actor 的落地：**

```rust
impl Constructable<CBPrototypeKind> for Building {
    fn destruct(&mut self, report_to: CBConstructionID, world: &mut World) -> Fate {
        self.being_destroyed_for = COption(Some(report_to));
        if self.all_households().is_empty() {
            self.finally_destroy(world)
        } else {
            for household in &self.all_households() { household.destroy(world); }
            Fate::Live
        }
    }
}
```

### 6.4 AoS/SoA 与句柄风格

- 宏观上全部是 AoS（每个 Actor 结构体自带数组字段）；微观热路径（`CVec<LaneCar>`、`CVec<Obstacle>`）是手工设计的紧凑 AoS + 按一维位置排序，且 `cars` 的不变式是"位置单调不减"（`microtraffic/mod.rs:363-370` 每 tick 后向扫描取 min 保证不超车）。
- "句柄"是 `u32` 包装的 RawID；`[推断]` kay 0.5 的 `RawID` 由 `instance_id` 与 `type_id` 组成，因为代码里直接读取 `self.id().as_raw().instance_id` 做错峰取模（`microtraffic/mod.rs:255`、`households/mod.rs:746`、`trip/mod.rs:234`）并用 `as_raw().type_id` 判断农场种类（`architecture/mod.rs:197-209`）。

## 7. 架构范式与解耦机制

### 7.1 范式占比

- **Actor 模型：~100% 的运行时结构**。所有子系统状态都住在 Actor 里，交互全部是 `world.send(msg)`；Actor 之间没有共享可变状态（除少量 `static mut` 全局缓存：`MEMOIZED_BANDS_OUTLINES`、`OCC_VEG_CELLS`、浏览器 `SYSTEM`）。
- **数据驱动**：建筑生成规则完全由 `modding/architecture_rules.yaml` 驱动（`serde_yaml` 反序列化到 `ArchitectureRule` 枚举树，`cb_util/src/config_manager/mod.rs:102-113`、`architecture/language.rs:63-78`），运行时通过 `notify` 文件监视热重载（`config_manager/mod.rs:116-147`），并经 `ConfigManager::update_all_entries` 向所有 `ConfigUser` 广播（`config_manager/mod.rs:47-57`）。其他系统（经济配方、交通参数、尺寸）都是硬编码常量，不是数据驱动。
- **函数式/纯计算内核**：规划推导 `PlanningLogic::calculate_result` 接收不可变 `&PlanHistory`、遍历 `planning_step_functions()` 返回的纯函数列表依次叠加原型（`cb_planning/src/lib.rs:753-777`）；差分 `PlanResult::actions_to` 同样是无副作用计算（`lib.rs:489-568`）。
- **OOP/泛型分层**：`cb_planning` 通过 `PlanningLogic`/`PrototypeKind`/`GestureIntent`/`Constructable` 四个泛型 trait 参数化，具体城市逻辑在 `cb_simulation/src/planning/mod.rs:12-82` 组装（`CBPlanningLogic` 组合 `transport::transport_planning::calculate_prototypes`、`land_use::zone_planning::calculate_prototypes`、`environment::vegetation::calculate_prototypes` 三个 step fn）。
- **ECS：无**；**事件总线：kay 消息队列 + trait 广播**（`global_broadcast`/`local_broadcast`/`global_first`/`local_first` 等 TypedID 辅助方法见 `cb_time/src/actors/mod.rs:37`、`cb_simulation/src/lib.rs:52`、`households/mod.rs:205, 278, 321`）。

### 7.2 如何避免"系统爆炸"

1. **trait 即接口，实现即插件**：`Temporal`、`Sleeper`、`Constructable<PK>`、`Link`、`Household`、`TransportUI`、`LandUseUI`、`VegetationUI`、`PlanningUI`、`EvaluationRequester`、`TripListener`、`RoughLocation`、`Attachee`、`ConfigUser` 等 20 余个 trait，把"服务端模拟逻辑"与"客户端 UI 适配"拆成同一 trait 的不同实现者；新增一种植物/道路/家庭只需实现对应 trait 并注册。
2. **代码生成替代手写样板**：`kay_codegen` 自动为每个 `pub fn` 生成消息 struct 与 handler 注册，避免"每加一个方法改三处"；代价是 44 个 `kay_auto.rs`、约 29% 的代码量，且 rust-analyzer/IDE 跳转与错误信息受影响 `[推断]`。
3. **组合式规划管线**：道路/分区/植被分别以 `PlanningStepFn` 形式叠加，后一步可读取前一步的 `current_result`（如分区阶段读取道路 `PavedArea` 来裁剪建筑与生成空置地块，`zone_planning/mod.rs:148-157, 180-190`），避免把三者写成一个巨型函数。
4. **Actor 作为"天然事务边界"**：一个 `Lane`、一个 `Building`、一个 `Household` 的字段只被自己的消息处理器修改，跨对象修改必须发消息；死亡用 `Fate::Die` 显式声明。
5. **版本化/已知状态协议**：所有 UI 增量同步都以 `Known*State` 为请求参数、服务端计算最小 diff（`PlanHistory::update_for` 用 `zip().take_while().count()` 求首个分歧点，`cb_planning/src/lib.rs:152-181`；`PrototypesSpatialGrid::difference` 以 100m 网格单元内容哈希比较后归并，`lib.rs:362-472`）。

### 7.3 进程/节点间解耦

- 浏览器节点与服务端节点注册同一套 `cb_simulation` 类型（`cb_browser_ui/src/lib.rs:74-82` 同样调用 `setup_common(&mut system)`）。`cb_browser_ui/src/lib.rs:84-86` 把 `system.get_actor_type_id_to_name_mapping()` 导出给 JS（`window.cbTypeIdMapping`），这佐证了 kay 的网络寻址依赖"两端一致的 Actor 类型 ID 表" `[归纳]`。
- 服务端只"注册"UI trait（`transport/ui/mod.rs:184-186` 的 `auto_setup` 调用 `TransportUIID::register_trait`）却不 spawn 任何 `Browser*UI` 实现者；实现者在浏览器端注册（`cb_browser_ui/src/transport_browser/mod.rs:244-251`）。因此服务端发起的 `TransportUIID::global_broadcast(world)` 必须跨网络投递给浏览器中的实现者 —— 这是 kay "actor 可位于任意节点、ID 全局可寻址"设计的直接使用 `[归纳，kay 内部源码不在仓内]`。
- 网络参数在 `init.rs:38-119` 定义，由 `browser_ui_server.rs:19-32` 注入 `index.html` 的 `window.cbNetworkSettings`；客户端 `lib.rs:66-72` 读取它们构造 `Networking::new(1, [server_host:9999, "ws-client"], …)`。服务端节点 id 为 0，浏览器为 1（单客户端假设，`[推断]` 多客户端共享时以 kay 内部机制为准）。

## 8. 性能优化、并发与 GPU

### 8.1 并发模型（重要事实：没有并行模拟）

- **服务端模拟是单线程的**：`main.rs:36-108` 的全部模拟代码在 `ensure_crossplatform_proper_thread` 的单个回调里；仓库中没有 `std::thread::spawn` 用于模拟分片（唯二的线程是 `main.rs:32-34` 的 HTTP 静态服务线程和 `init.rs:126-131` 在 Windows 上为避免栈溢出而起的 32MB 栈线程）。也没有 `rayon`、`crossbeam`、channel 驱动的工作池。
- 因此本项目的"并发/分片"体现在**逻辑上的异步解耦**与**时间上的错峰节流**，而不是多核并行；这一点与任务书设想的"分片/并行调度"有实质差距，迁移时需自行补并行层。
- 明确标出线程不安全的全局缓存：`transport/construction/mod.rs:131-132` `static mut MEMOIZED_BANDS_OUTLINES: Option<FnvHashMap<LaneLikeID, (Band, ClosedLinePath)>> = None;`（其使用代码随后被注释掉，但清理函数 `unbuild` 仍在 `unsafe` 中访问，`construction/mod.rs:416-420`）；`environment/vegetation/mod.rs:103` 的 `OCC_VEG_CELLS`；`cb_browser_ui/src/lib.rs:38` 的 `static mut SYSTEM`。
- 唯一显式"避免重复计算"的是 `smooth_path` 的简化阈值、`AreaEmbedding` 的空间划分、以及 `kay_codegen` 静态注册。

### 8.2 批处理、聚合与近似（LOD 视角）

- **车不是 Actor**：N 辆车只是 `Lane.microtraffic.cars` 数组元素，每 tick 一个 `for c in 0..cars.len()` 循环处理整条车道的车；跟驰用已排序数组取"下一辆"而非查询空间索引（`microtraffic/mod.rs:305-311`）。
- **障碍物惰性推送**：每条车道不直接读邻车道的车，而是由邻车道周期性把"会影响你"的车导出成 `Obstacle` 推送（`obstacles_for_interaction`，`microtraffic/mod.rs:743-799`；`add_obstacles` 先按 `from` 保留删除旧集合再追加，`microtraffic/mod.rs:224-231`）。`Previous` 只推最近一辆（位置 ≥ -2.0 的第一辆）；`Conflicting` 在不可 weave 时只推一个挡路障碍（位置 `conflicting_start`，速度 0）；`Switch` 推范围内所有车。通信量按交互边界而非全局广播。
- **近似速度**：交通以 `MICROTRAFFIC_UNREALISTIC_SLOWDOWN = 6.0` 放慢（`microtraffic/mod.rs:42-44` 注释：为了在保持真实单位值的同时让车看起来不那么快）；`dt` 先除以 6 再积分。
- **寻路近似**：landmark 路由表（每条 lane 仅存有限 `Location` 条目，`IDEAL_LANDMARK_RADIUS=3` 跳内传播）、`ASSUMED_AVG_SPEED=10 m/s` 的行程时间估算、`distance_hops` 作为二级代价、`routing_timeout=15` tick 合并连续拓扑变更后一次性重算（`pathfinding/mod.rs:350-352`）。
- **批量几何**：植被剔除使用 `add_winding_numbers_batching` 一次算所有点的环绕数（`vegetation/mod.rs:219-226`）；规划结果差异用 100m 网格的内容哈希跳过未变单元（`cb_planning/src/lib.rs:362-472`）；规划预览采用 `ActionGroups` 与 `PlanResultUpdate` 增量更新（`planning_browser/mod.rs:351+`）。
- **容量预估**：浏览器车辆实例缓冲预留 600,000（`cb_browser_ui/src/transport_browser/mod.rs:64` `Vec::with_capacity(600_000)`）；植被原型 `Vec::with_capacity(100_000)`（`vegetation/mod.rs:110`）；`MeshGrouper::new(2000)`（每 2000 个一组重建 GPU 缓冲，`planning_browser/mod.rs:228-239`、`transport_browser/mod.rs:51-53`）。

### 8.3 增量/脏标记

- 没有通用脏标记；靠"事件驱动 + 已知状态 diff"：`PlanManager::ui_state.invalidate(project_id)` 在每次手势变更后丢弃该项目的预览缓存、下次查询重算（`cb_planning/src/plan_manager/interaction/mod.rs:30-36, 173, 202, 211, 216`）；`PrototypesSpatialGrid` 的 `content_hash` 是单元级 hash（`cb_planning/src/lib.rs:357-360, 389, 421`）。
- 每次手势拖动都会触发 `set_intent`→`invalidate`→ 重算 `calculate_result`，代码自留 TODO："can we update only part of the preview for better rendering performance while dragging?"（`interaction/mod.rs:200-201`）。

### 8.4 GPU 与渲染

- 模拟端无 GPU 计算。渲染在浏览器：React 管理状态，WebGL 通过 `gl-matrix`/`Stage.js` 绘制（`cb_browser_ui/package.json`、`src/stage/Stage.js`、`src/camera/Camera.js`）；几何 mesh 由 Rust 侧的 `michelangelo`（`Mesh`/`Sculpture`/`FlatSurface`/`SkeletonSpine`/`Instance`/`MeshGrouper`）生成，再以 `TypedArray` 传入 React（`cb_browser_ui/src/browser_utils/mod.rs:7-42` 用 `unsafe { slice::from_raw_parts }` 把 `Vec<Vertex>`（每顶点 3 个 f32）与 `Vec<Instance>`（每实例 8 个 f32）零拷贝展平）。车辆、窗户等使用实例化渲染（`Instance{instance_position, instance_direction, instance_color}`）。
- 实测性能数字：仓内没有 benchmark、profiling 结果或目标 fps 的文档记录；只有 `FrameCounter` 的 120 FPS 上限与上述容量预估。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档

- 服务端以 `ActorSystem::new_mmap_persisted(Networking::new(...), &city_folder, Tuning::default())` 创建（`cb_server/main.rs:51-61`），即整个 Actor 世界由 kay 持久化到 `city_folder`（默认 `./city`）的 mmap 文件中；启动时若 `city_folder/__cb_version.txt` 存在则读取并比较版本，不一致仅打印 `POTENTIALLY INCOMPATIBLE SAVEGAME!` 而不迁移（`main.rs:37-49`）；不存在则创建目录并写入版本文件、走 `spawn_for_server` 新建世界（`main.rs:69-73`）。
- 存档格式由外部 crate kay + compact 定义（仓内看不到格式细节），`compact` 的 `is_still_compact/dynamic_size_bytes/compact/decompact` 与 `External<T>` 的区别（`cb_planning/src/plan_manager/compact_workaround.rs`、`cb_util/src/config_manager/mod.rs:83`）说明持久化只覆盖 `Compact` 字段。仓内 `compact_workaround.rs` 两个文件存在但在 `mod.rs` 中被注释掉（`plan_manager/mod.rs:34` `//mod compact_workaround;`、`construction/mod.rs:57`），`[推断]` 是曾为泛型 Actor 手写 Compact 的临时方案，后由宏/重新设计取代。
- 崩溃处理：`init.rs:142-193` 安装 panic hook，把消息、位置、backtrace 写到系统临时目录 `cb_last_error.txt`，控制台打印 "SIMULATION BROKE :(" 与 "THIS CRASH PROBABLY CORRUPTED YOUR SAVEGAME :("；`main.rs:75-76` 则宣称可随时停止而存档应无碍（依赖 mmap 的持续落盘）。浏览器端在 `index.html` 的 `#errors` 区显示 "USER INTERFACE BROKE 😔 … The simulation is most likely still running! Try just reloading this browser window to reconnect"，`cb_browser_ui/src/lib.rs:42-46` 把 Rust panic 通过 `js!{ throw new Error(...) }` 抛给 JS，`citybound.tsx:1-30` 用 StackTrace.js 渲染。
- 版本迁移：无。

### 9.2 确定性与回放

- 没有回放/命令日志系统；`[推断]` kay 的持久化保存的是消息处理后的 Actor 状态快照而非输入日志，因此回放须自行录制外部输入。
- 确定性做得相当刻意：
  - 规划原型 ID 完全由输入哈希派生：`PrototypeID::from_influences` 与 `add_influences`（`cb_planning/src/lib.rs:632-643`）；`Lot::original_lot_id = seed(influenced_id).next_u32()`（`zone_planning/mod.rs:443`、`335`）；
  - 所有"个体差异/随机外观"由 `seed((lot.original_lot_id, ident))` 或 `seed((self.id, i))` 派生（`architecture/language.rs:28-35, 52-60`；`architecture/mod.rs:88, 107`；`family/mod.rs:172-184`）；
  - 交通的 `TripCreator::wake` 却调用 `::rand::thread_rng().shuffle(&mut self.lanes)`（`trip/mod.rs:222`），家庭 `update_core` 使用 `seed((ticks, id))`（确定），但出生、`TripID` 等身份分配的顺序与消息调度顺序仍可能引入不确定性；`uuid()` 用 `thread_rng`（`cb_util/src/random.rs:42-44`）生成 `GestureID`/`StepID`/`ProjectID`，这些 ID 会被并入原型 ID 的哈希（如 `PrototypeID::from_influences((gesture_id, step_id, offset_i))`，`transport_planning/mod.rs:339`），意味着同一操作在不同会话产生不同原型 ID——只影响"稳定标识"而不影响几何结果，但会破坏"跨会话可复现 diff" `[推断]`。
  - 客户端与服务端各自构造同一套 `initial` 植被项目也会生成新的随机 `GestureID`（`vegetation/mod.rs:256`），两侧 `calculate_result` 结果中的 `PrototypeID` 不同 `[推断]`，但客户端并不自行推导植被原型，而是由服务端广播事件（见 §10），所以不影响正确性。

### 9.3 数据驱动与 Mod

- 唯一可改的数据文件是 `modding/architecture_rules.yaml`：`ConfigManager<ArchitectureRule>` 由 `architecture::spawn` 创建，`ConfigFileWatcher` 监视该路径（`architecture/mod.rs:536-550`）；服务端在每 tick 轮询 watcher 的 `try_recv()`，有事件就整文件重新解析并 `update_all_entries` 广播给所有 `ConfigUser`（`cb_util/src/config_manager/mod.rs:102-147`）。浏览器端的 `BrowserLandUseUI` 实现 `ConfigUser<ArchitectureRule>`，收到配置变更即对全部 `BuildingID::global_broadcast` 重新 `get_render_info`，使所有已建建筑即时按新规则重生成几何（`cb_browser_ui/src/land_use_browser/mod.rs:47-63`）。
- 没有 Mod 加载器、没有脚本/Lua、没有 API 稳定性约定；`Name = ArrayString<[u8; 16]>`（`cb_util/src/config_manager/mod.rs:6`）把规则名限制在 16 字节内；`Variable<T>::Random` 的 `ident` 也只允许 16 字节（`architecture/language.rs:13-26`，`expect("Random ident too long")`）。

## 10. 表现层与交互/网络

### 10.1 渲染与模拟解耦

- **服务端只产出语义数据，不产出几何 mesh**：建筑生成函数 `build_building(lot, style, architecture_rules, household_ids, world)` 与 `lot`/`style` 一起在客户端调用（`cb_browser_ui/src/land_use_browser/mod.rs:76`），服务端发送的是 `LandUseUI::on_building_constructed(id, lot: &Lot, households, style)`（`land_use/ui/mod.rs:7-17`、`buildings/rendering/mod.rs:18-36`）。车道同理：服务端 `TransportUI::on_lane_constructed(id: RawID, lane_path, is_switch, on_intersection)` 只发路径与标志，mesh 生成（`lane_mesh`/`marker_mesh`）在客户端（`transport/ui/mod.rs:20-38, 66-94`；`cb_browser_ui/src/transport_browser/mod.rs:101-166`）。植被在客户端由 `PlantPrototype` 生成树形实例（`cb_browser_ui/src/vegetation_browser/mod.rs`）。
- **每帧拉取类数据**：`BrowserTransportUI::on_frame` 每帧对全部 `LaneID::global_broadcast` 与 `SwitchLaneID::global_broadcast` 发 `get_car_info(self.id_as())`；每条车道把车内位置/方向/`TripID` 按路径段投影成 `CarRenderInfo{position:[f32;2], direction:[f32;2], trip}` 并回调（`transport/ui/mod.rs:40-64`、`microtraffic` 侧的 `get_car_info` 实现见 `transport/ui/kay_auto.rs:118-135` 的 handler 注册与 `transport/ui/mod.rs:96-149`）；客户端把回调按 `from_lane: RawID` 存入 `car_instance_buffers` HashMap，帧末把全部实例展平成 `TypedArray<f32>` 一次性写入 React state（`transport_browser/mod.rs:59-97, 227-238`）；车颜色按 `trip.as_raw().instance_id % car_colors.len()` 取色（`mod.rs:233-234`）。这是"每帧全量车辆状态"而非增量 diff。
- **UI 写入方式**：WASM 通过 stdweb 的 `js!` 直接调用 `window.cbReactApp.boundSetState(oldState => update(oldState, {… "$set": … "$add": …}))`（`immutability-helper` 语法），React 重渲染并把 mesh/instance 数组交给 `Stage.js` 的 WebGL 渲染层。Rust 与 JS 的桥接函数用 `#[cfg_attr(…, js_export)]` 导出：`cb_browser_ui/src/planning_browser/mod.rs:21-135` 导出 `start_new_gesture`、`set_intent`、`undo`、`redo`、`implement_project`、`start_new_project`、`new_road_intent`、`new_zone_intent`、`with_control_point_added` 等；`cb_browser_ui/src/debug/mod.rs:13-69` 导出 `plan_grid`（一键生成 N×N 网格道路，用于压测/演示）与 `spawn_cars`；`let_use_browser/mod.rs:17-24` 导出 `get_building_info`；`households_browser/mod.rs:7-14` 导出 `get_household_info`；`time_browser/mod.rs:12-17` 导出 `set_sim_speed`；`lib.rs:164-191` 导出 `point_in_area`、`point_close_to_path`（供 JS 命中测试）。
- **调试面板**：每帧把 `networkingTurns`、`queueLengths`、`messageStats` 序列化到 React state（`cb_browser_ui/src/lib.rs:131-141`），并有 `Debug.js`、`debug/mod.rs` 的日志 UI（通过 `Log` Actor 增量拉取日志条目，`cb_util/src/log/mod.rs:69-89`、`cb_browser_ui/src/debug/mod.rs:71-155`）。

### 10.2 交互流程（规划）

- 浏览器端 `BrowserPlanningUI` 持有非持久化的 `master_plan: PlanHistory`、`projects: HashMap<ProjectID, Project>`、`result_preview: PlanResult`、`actions_preview: ActionGroups` 与若干 `MeshGrouper<PrototypeID>`（`planning_browser/mod.rs:157-172`）用于增量渲染预览。
- 每帧 `on_frame`（`FrameListener`）做两件事：`get_all_plans(self.id_as(), master_plan.as_known_state(), {project_id: project.as_known_state()}, world)`；若当前处于规划模式且有 `currentProject` 且不处于 `awaiting_preview_update`，则 `get_project_preview_update(self.id_as(), current_project_id, result_preview.as_known_state(), world)` 并置位等待回包；`on_project_preview_update` 回来后才复位 `awaiting_preview_update`（`planning_browser/mod.rs:245-360`）。即客户端驱动的"拉模型"增量同步，一次最多一个未决预览请求。
- 拖拽交互时 `set_intent(…, is_move_finished)` 每步更新 `ongoing` 并 `invalidate(project_id)`；`is_move_finished == true` 时 `start_new_step()` 把 `ongoing` 推入 `undoable_history`（`cb_planning/src/plan_manager/interaction/mod.rs:176-207`）；每次 `set_intent` 先调用 `project.set_ongoing_step(current_change)`，其内部 `redoable_history.clear()`（`cb_planning/src/lib.rs:259-262`）——形成标准的 undo/redo 语义。`start_new_gesture` 里 `set_ongoing_step(new_step)` 后立刻 `start_new_step()`（`interaction/mod.rs:165-171`），使手势的初值成为一步历史。

### 10.3 网络同步

- kay 的网络层以"回合（turn）"为单位：两端每帧调用 `networking_send_and_receive()` 收发、`networking_finish_turn()` 结束本回合；若某端落后超过 `ok_turn_dist`（local=2/lan=10/internet=30 回合），另一端会让它跳过 `skip_ratio`（默认 5）个回合，并在 `lib.rs:152-156`/`main.rs:97-104` 翻倍累积（服务端上限 100，`main.rs:102`）。消息按 `batch_msg_bytes`（默认 500,000 字节）批处理（`init.rs:82-87`）。
- 没有客户端预测/回滚/插值/服务器权威纠正等机制；浏览器不会本地推进 `Time`，只通过 `FrameListener` 拉取并等待渲染，"WASM 里跑 ActorSystem"实质是作为网络节点发送命令和接收广播（`[归纳]`）。

### 10.4 多人同步

- 无专门的多人对战/协作编辑功能；设计上 kay 允许浏览器与服务端组成的分布式 Actor 世界，剧情上可多开浏览器连同一服务端（`[推断]` 协作规划的雏形，但仓内未见并发编辑冲突合并机制；`PlanManager` 只有一个 `master_plan`，所有 `Project` 在 `implement` 时按顺序 `apply_to`，后提交者覆盖同 ID gesture）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：WorldBox-like 更偏"大量离散个体 + 宏观世界演化 + 快节奏上帝视角"；Citybound 的 Actor 粒度（每条车道/每栋建筑/每次出行一个 Actor）不适直直接照搬到"百万级个体"。下表按"机制—为什么—落地要点—锚点—适配代价"给出，并标注哪些需要改造。

### Must

1. **声明式意图 → 纯函数推导 → 差分动作 → 分阶段施工**（`cb_planning`）
   - 为什么：把"玩家编辑"与"世界状态变更"解耦，天然支持预览、撤销/重做、增量同步、客户端/服务端一致推导，且推导函数无副作用便于测试与并行化。
   - 落地要点：`PlanHistory{gestures: Map<GestureID, (Gesture, StepID)>, steps: Vec<StepID>}`；`calculate_result(history) -> PlanResult{prototypes: Map<PrototypeID, Proto>, grid}`；`actions_to(old, new) -> ActionGroups`（先 Destruct、后 Morph、再 Construct 三组）；`Construction` 每 tick 只领一组，`pending` 清空再领下一组；每个原型满足 `construct/morph/destruct/ morphable_from`。
   - 锚点：`cb_planning/src/lib.rs:489-568, 753-777`；`cb_planning/src/construction/mod.rs:70-160`。
   - 适配代价：中；需为 WorldBox 的"地图编辑/势力指令"设计自己的 `GestureIntent` 与 `PrototypeKind`。

2. **内容寻址的确定性 PrototypeID（哈希派生）**
   - 为什么：使"同一决策输入"永远得到同一 ID，diff 只依赖 ID 集合差异而非对象指针；重算、跨端预览、持久化、回放都稳定。
   - 落地要点：`PrototypeID::from_influences(hashable_inputs)`（FNV 哈希链）；几何结论（起点坐标 bit、交叉的相遇原型 ID 等）纳入 influences；可变的"随机"用 `seed((lot_id, ident))` 而非全局 RNG。
   - 锚点：`cb_planning/src/lib.rs:632-643`；`cb_util/src/random.rs:8-40`；`transport_planning/mod.rs:289-298, 510-518`；`zone_planning/mod.rs:197-219, 394-414`。
   - 适配代价：低；注意 `uuid()` 用线程 RNG 会破坏跨会话一致性，建议改为确定性计数器/哈希。

3. **带 KnownState 的增量同步协议（服务端只发 diff）**
   - 为什么：WorldBox 类游戏每帧世界变化大，全量状态同步不可行；带版本向量的 diff 把带宽压在"变化部分"。
   - 落地要点：请求参数携带 `KnownHistoryState`/`KnownProjectState`/`KnownPlanResultState`；服务端 `update_for` 计算最小增量；大集合用"空间网格 + 单元内容哈希"做差（`PrototypesSpatialGrid::difference`）。
   - 锚点：`cb_planning/src/lib.rs:146-228, 362-472, 570-608`；`plan_manager/interaction/mod.rs:40-154`。
   - 适配代价：中。

4. **"少量 Actor + 大量值类型数组"的分层聚合（车的批处理原型）**
   - 为什么：百万个体逐 Actor 消息派发不可承受；Citybound 把每辆车的状态压进 `Lane.microtraffic.cars: CVec<LaneCar>`，用排序数组 + 每 tick 线性扫描实现 IDM 跟驰，只有跨车道边界与"产生/到达"才发消息。
   - 落地要点：把"同类个体"按空间容器（车道/格子/地块）分组为字典序数组；个体只存 `id/位置/速度/目标` 等紧凑字段；容器内用单调位置不变式与后向 min 保证不超车；跨容器用"只推边界附近个体"的障碍物列表（`obstacles_for_interaction`）。
   - 锚点：`transport/microtraffic/mod.rs:19-27, 79-86, 248-370, 743-799`。
   - 适配代价：高（需重写为适合 WorldBox 的网格/群体结构，但思想直接可用）。

5. **按实例错峰的节流调度（staggered throttling）+ 定时器表**
   - 为什么：无中心调度器也能把重计算摊平到多 tick；比"每 N tick 全局更新一次"抖动更小、峰值更低。
   - 落地要点：`if (ticks + instance_id) % N == 0 { … }`；定时任务用按时间排序的 `Vec<(wake_at, id)>`（负键二分插入、从尾部 pop 到期者），而不是每 tick 扫描所有实体。
   - 锚点：`cb_time/src/actors/mod.rs:35-67`；`microtraffic/mod.rs:151-152, 254-255, 286-288`；`households/mod.rs:745-752`；`tasks/mod.rs:37-89`。
   - 适配代价：低。

6. **模拟/表现分离 + 服务端权威 + 客户端程序化几何**
   - 为什么：同一套模拟逻辑可在独立进程/独立节点运行，前端崩溃不影响模拟（`index.html` 的 "The simulation is most likely still running! … reloading to reconnect"）；服务端只发语义（地块+风格+家庭），客户端根据本地缓存的规则生成 mesh，避免大网格塞满网络。
   - 落地要点：定义 UI trait（`on_x_constructed/destructed/updated`）作为"下行事件"；几何/网格生成函数放在共享 crate 并让客户端持有配置缓存；大数组用扁平 `TypedArray` 一次传递。
   - 锚点：`land_use/ui/mod.rs:7-26`；`cb_browser_ui/src/land_use_browser/mod.rs:67-120`；`cb_browser_ui/src/browser_utils/mod.rs:7-42`；`index.html` 错误区文案。
   - 适配代价：中（若用 Unity/Godot 内嵌单进程，可退化为模块边界）。

### Should

7. **配置 YAML + 热重载 + ConfigUser 本地缓存广播**
   - 为什么：程序化内容/规则可在不重启模拟下调整，且客户端能即时重生成视觉。
   - 落地要点：`ConfigManager<C>` 存 `CHashMap<Name, C>`；`ConfigFileWatcher` 用 notify 监视 YAML、解析成功后 `update_all_entries` 广播；各系统实现 `ConfigUser`，初始时 `get_initial_config` 拉全量；变更后客户端对相关实体重发渲染信息。
   - 锚点：`cb_util/src/config_manager/mod.rs:10-58, 102-164`；`architecture/mod.rs:536-550`；`land_use_browser/mod.rs:47-63`。
   - 适配代价：低。

8. **分布式 landmark 路由协议**（若做交通/物流网络）
   - 为什么：无需全局最短路计算即可在每个节点本地回答"去往某个目的地从哪条边出去、距离多少"；拓扑变化时按局部传播 + 忘记消息收敛，天然适配 Actor/分片。
   - 落地要点：每条有向边/节点保存 `routes: Map<Destination, {outgoing_idx, distance, hops, learned_from}>`；landmark = 入度≥3 的非路口边；只传 hop < 3 的路由；`on_connect` 设超时合并变更；`on_disconnect` 清空并向邻边 ask/forget。
   - 锚点：`transport/pathfinding/mod.rs:13-265, 350-352`；`road_pathfinding/mod.rs:9-137`。
   - 适配代价：高（若只需单机小世界，可用静态图 + 缓存 Dijkstra/A* 替代，此为"Nice"）。

9. **IDM 跟驰 + 车道交互角色（Next/Previous/Conflicting/Switch）**
   - 为什么：公式简单、参数少、行为稳定，适合任何"一维流"（道路、传送带、队列）；交互角色把"路口让行/变道/并线"统一为障碍物推送。
   - 落地要点：见 §6.3（2）；`Conflicting` 在不可 weave 时以`挡路位置=conflicting_start`的单障碍迫使停车，`can_weave` 时推真实车流供间隙判断；`Switch` 用 `switch_position/switch_velocity/switch_acceleration` 做横向二次运动。
   - 锚点：`microtraffic/intelligent_acceleration.rs:3-35`；`microtraffic/mod.rs:322-349, 532-736, 743-799`。
   - 适配代价：低–中。

10. **资源需求表 + 市场撮合 + 效用评分（自然人/家族的轻量需求 AI）**
    - 为什么：用数据表描述一天中不同时段的需求权重，用统一"报价"市场解耦供需双方，用 `Σ(delta×graveness)/duration` 排序候选交易，避免硬编码决策树。
    - 落地要点：`Resource` 枚举 + `Inventory`（小 map）；`importance(resource, TimeOfDay)` 返回 12 格两小时权重；`top_problems` 取缺口最大的 5 项；用 `AsyncCounter` 汇聚并发的报价评估；`evaluate` 阶段把出行成本折算进交易时长。
    - 锚点：`economy/resources.rs`；`households/mod.rs:39-41, 244-555`；`market/mod.rs:10-233`。
    - 适配代价：中。

11. **几何切地（VacantLot::split_for）——把任意分区多边形切成合适建筑地块**
    - 为什么：玩家/系统按区域划用途后，需要在任意多边形内递归切出满足建筑风格宽/深/紧凑度要求的子地块。
    - 落地要点：对每条临路边算 `(宽, 深)`；`0.5 < 宽/需宽 < 2.0 && 0.5 < 深/需深 < 2.0` 且紧凑度达标则接受；宽比 >2 时用与路边平行的切分多边形（`AreaEmbedding` 求交）左右递归，每轮将允许宽度乘 0.66，深度不足/无临路面则失败。
    - 锚点：`land_use/vacant_lots/mod.rs:28-288`；`architecture/mod.rs:20-29`。
    - 适配代价：高（依赖 descartes 几何库；WorldBox 网格地图可用整数网格版近似）。

### Nice

12. **架构规则 DSL（Building→Corpus→Fundament/Floor/Facade/Roof→装饰）与 `Variable/Choice` 随机引用**
    - 为什么：把建筑外观拆成可复用的规则引用树，同一 `ident` 变量在同一 lot 上稳定求值，既富变化又可复现。
    - 落地要点：见 `language.rs:13-78, 247-327, 543-733` 与 `architecture_rules.yaml`；`seed((lot.original_lot_id, ident))` 作为"每地块每变量"的确定性随机源；`FacadeRule::Subdivision(WeightedRule)` 按权重切分立面。
    - 适配代价：中–高；注意 `CorpusRule::collect_geometry` 中层选择 `ratio = n_floors / f`（`language.rs:308`）`[推断]` 当 f=1、n_floors=2 时 ratio=2 → idx 被 `min(len-1)` 钳位，工程量小但需按本意修正。

13. **同构 WASM UI Actor（客户端也跑 CB actor 类型）**
    - 为什么：UI 适配器与模拟共用同一 crate 的类型和序列化，可像本地 Actor 一样接收远端广播。
    - 落地要点：`cb_browser_ui` cdylib + stdweb `js_export`；`setup_common` 两端都执行；导出控制函数直接对 `global_first(world)` 发消息；用 `TypedArray` 与 `js!` 写 React state。
    - 锚点：`cb_browser_ui/src/lib.rs:40-107`；`cb_browser_ui/src/browser_utils/mod.rs`。
    - 适配代价：中（若不用 Web 前端可忽略）。

14. **Compact 可重定位容器 + mmap 持久化**
    - 为什么：把"存档整个模拟"简化为把 world 连续内存映射到文件，无逐对象序列化停顿。
    - 落地要点：全程使用 `CVec/CHashMap/COption/CString` 等相对偏移容器，非持久化运行时状态放 `External<T>`；版本文件只做警告不做迁移。
    - 锚点：`cb_server/main.rs:37-61`；`cb_planning/src/plan_manager/mod.rs:25-32, 34`；`config_manager/mod.rs:77-84`。
    - 适配代价：高（与语言/运行时绑定强，且 kay/compact 是外部 crate；若用 C#/Rust 自研需评估）。

15. **日志 Actor 增量拉取**
    - 为什么：模拟端日志统一存储、按 `last_known`/`max_diff` 增量给客户端，避免刷屏与全量传输。
    - 锚点：`cb_util/src/log/mod.rs:13-89`。
    - 适配代价：低。

### 与 ECS 方案的对比结论（可迁移的取舍）

| 维度 | Citybound 的 Actor 方案 | 典型 ECS（Bevy/EnTT/自研 SoA） | 迁移建议 |
|---|---|---|---|
| 状态布局 | 每实体一个堆上 Actor 结构体（AoS），内嵌 Compact 数组 | 组件按类型连续数组（SoA），查询批处理 | 热路径（车辆、人口个体）用 SoA/数组；冷而重的"设施型"实体（Lane、Building、Household）保持对象/Actor 粒度。Citybound 自己已经这么做了：`LaneCar` 是值数组，不是 Actor。 |
| 跨实体交互 | 显式消息 `world.send`，天然异步、可跨进程/跨节点、延迟与顺序解耦 | 直接读写组件，立刻生效；系统按注册顺序执行 | 若要客户端/服务端分离或做协作/回放，Actor/消息边界极有价值；纯单机高频模拟用 ECS 查询更省开销。可做"混合"：ECS 管微观个体，消息管系统间与网络。 |
| 解耦与扩展 | 新增 trait 实现 + 注册即可；代码生成胶水 | 新增 Component/System，插件式调度 | ECS 的 System 顺序需人工设计；Citybound 用"每个 Agent 自己取模错峰"避免集中排序，适合海量独立实体但难保证帧间一致。 |
| 增量/持久化 | 哈希内容 ID + KnownState diff；mmap 全量持久化 | 通常快照/序列化，增量需自行设计 | "内容寻址 + 已知状态 diff"是 Citybound 真正独特且不依赖 Actor 的部分，可直接移植到 ECS 项目。 |
| 并行 | 单线程事件循环；并行需自行分片（按 lane/空间格） | 天然支持按 archetype/分块并行（rayon） | WorldBox 百万个体：选 ECS + 空间分块并行，把 Actor 式的消息队列降级为"跨区块/跨系统命令缓冲"。 |
| 调试成本 | 消息流可追踪、Actor 可单独观测；但调用栈断裂、因果链靠日志 | 调用栈直观、profiler 友好；隐式耦合易蔓延 | 用调试面板展示队列长度/消息统计（`cb_browser_ui/src/lib.rs:131-141`）是值得保留的工程习惯。 |

**结论**：Citybound 告诉我们三件可迁移的事——(a) 把"计划/输入"与"世界变更"做成可 diff 的纯函数管线；(b) 把海量同类个体聚合成容器内的紧凑数组，只在不同容器边界发消息；(c) 用时间错峰与事件驱动替代每 tick 全量扫描。但它的单线程 Actor-System + 每条 lane 一个 Actor 的粒度，并不适合直接承载 WorldBox 式百万级个体的高频模拟；更合理的是 ECS/数据导向内核 + 消息化/分块化的系统边界。

## 12. 避坑、失败教训与未竟之处

### 12.1 已废弃/半成品/TODO

- **代码完整度**：`README.md` 与 Living Design Doc 描述的宏大范围（realism、collaborative planning、microscopic details）在代码中仅覆盖：道路手势规划、分区与空置地块、6 种建筑风格、7 种资源与 8 种 household（其中 `NeighboringTownTrade` 是唯一对外接口）、自然植被、单一模式微观交通。没有地形/水/气候/建筑层数混合/人口统计/财政/公共服务/污染/交通需求模型/寻路多模式换乘/多人编辑冲突合并。
- **资源系统注释掉的扩展**：`economy/resources.rs:4-19, 15-19` 注释掉 Entertainment、Services、Wood、Furniture、TextileGoods、Clothes、Devices；`family/mod.rs:159-166, 186-206` 对应的衰减逻辑全被注释；`neighboring_town_trade/mod.rs:37-56, 133-182` 的娱乐/服务/工业品报价被注释。
- **占位实现**：
  - `Lane::morph`/`SwitchLane::morph` 只调用 `action_done` 不真正改变几何（`transport/construction/mod.rs:78-91, 93-106`），`RoadPrototype::PavedArea` 的 `construct` 返回空（`construction/mod.rs:73`）。
  - `VacantLot::morph` 是 `unreachable!()`（`vacant_lots/mod.rs:342-349`）；`BuildingStyle::NeighboringTownConnection` 用箭头多边形占位（`zone_planning/mod.rs:290-316`；`architecture/mod.rs:350-358` 直接把箭头 area 做成白墙 mesh）。
  - `Lot::morphable_from` 注释 "TODO: improve this"（`land_use/construction/mod.rs:28-33`）；`IntersectionPrototype::morphable_from` "TODO: make this better!!"（`transport_planning/mod.rs:144-147`）。
  - `FailedTripDebugger` 只有占位，"TODO: render this again"（`trip/mod.rs:299-304`）。
  - `DEBUG_MANUALLY_SPAWN_CARS = false`（`trip/mod.rs:240`）、`DEBUG_FAILED_TRIPS_VISUALLY = false`（`trip/mod.rs:43`）；`cb_simulation/src/lib.rs:2` 等仍带 `#![feature(custom_inner_attributes)]` 与夜间版特性。
- **注释暗示的未完成/遗留**：
  - `transport/construction/mod.rs:131-132, 253-275`：曾计划把 `Band` 外轮廓 memoize 到 `static mut`，后注释掉并改回每次 `connect_overlaps` 现算；`unbuild` 仍在 `unsafe` 里删除它（`416-420`），属于悬挂的遗留代码。
  - `microtraffic/mod.rs` 8 处 TODO：多处"optimize using BinaryHeap?"、`add_car` 用 `position()` 线性找插入点（`202-212`）、合并所有循环为一个大 `retain` 循环（`17, 372`）、`untyped RawID shenanigans`（`502`）。`SwitchLane::tick` 中对每辆车用 `iter().find` 找下一辆是 O(n²)（`554-557`），`Lane::add_car` 在拥挤时反复插入 O(n)。
  - 节流依赖 `instance_id % 10` 与 `(ticks+1) % 10` 的配对；`[推断]` 若同一条道的 `instance_id` 分布不均或 10 不是网络回合数的因子，会出现邻居障碍物偶尔延迟 1 tick 的情况，但代码以 "ASSUMPTION: only one interaction per Lane/Lane pair" 明确标出前提（`microtraffic/mod.rs:444`）。
  - `architecture/mod.rs:87, 106` "TODO keep original building if lot changes"：地块变化时建筑几何在外观上会重滚随机数（虽然同一 `original_lot_id` 下大部分不变，但 `generate_house_footprint` 取用的 rng 序列可能因调用路径而变 `[推断]`）。
  - `language.rs:490` "TODO: rotate according to major_axis_angle_rel_to_road"：`major_axis_angle_rel_to_road` 字段被解析但未实现（`FundamentRule::evaluate` 直接取 `road_direction`，`language.rs:489-492`）。
  - `cb_util/src/config_manager/mod.rs:48` "TODO: handle disappearing entries?"：YAML 删除一条规则时不会通知 `ConfigUser` 移除旧缓存 `[推断]`。
  - `plan_manager/interaction/mod.rs:200-201` 拖动时全量重算预览的 TODO。
  - `cb_browser_ui/src/households_browser/mod.rs:48-60` 自承 "horrible workaround for Compact mis-serialising the best_offer COption (probably because it's inside a CDict)" —— 这是 `compact` 容器嵌套泛型的序列化缺陷。若迁移到 compact 系容器，需要避开 `CDict<_, COption<_>>` 这类嵌套 `[推断]`。
  - `cb_simulation/src/economy/households/mod.rs:43` 需要手写 `impl Into<RoughLocationID> for HouseholdID`（kay_codegen 不会自动推导 ID 强转）。
  - `households/mod.rs:858-869` 超卖回滚 hack 与 `944-950` 竞态 TODO（见 §4.3）。
  - `cb_server/init.rs:192` `set_hook(unsafe { ::std::mem::transmute(callback) })`：把 `Box<dyn FnMut>` 硬转成 `fn(&PanicInfo)`，属于危险 unsafe（回调还捕获了 panic payload 的引用），且 nightly 特性可能已失效。

### 12.2 "不要照抄"清单

1. **不要把"每条 lane 一个 Actor"当成海量路网的默认设计**：Actor 数量随道路切段（每个路口、每段路、每条变道带、每个交叉口连接车道都是独立 Actor + 消息）线性膨胀；对 WorldBox 这种尺度的世界，应按区块/格子聚合。
2. **不要照抄手动重复的 household kind 样板**：`immigration_and_development/mod.rs:25-26` 自己吐槽 "horrible duplication… pointer to an abstract Household trait"；8 个 kind 都在 `match` 里写一遍 ID 构造、`on_unit_offer` 写一遍搬入分支。应做成数据驱动/工厂表。
3. **不要沿用 `unreachable!()`/`unwrap()`/`expect()` 作为正常控制流**：例如 `VCeval` 的 `morph` 直接 `unreachable!()`、`Household` 的 `supplier_shared` 对未知资源 `unimplemented!()`（`family/mod.rs:132-138`），一旦数据扩展即 panic，而 panic hook 会直接告知"存档可能已损坏"。
4. **不要照搬"每帧全量拉取车辆状态"**：`BrowserTransportUI::on_frame` 每帧向全部车道请求 `get_car_info`，再全量展平进 React，只适合车辆数很少的演示；真实规模需改为脏区增量 + GPU 实例缓冲直接更新。
5. **不要依赖 `static mut` 全局缓存在多线程下**：`MEMOIZED_BANDS_OUTLINES`（已注释）、`OCC_VEG_CELLS`、`SYSTEM` 都标明 "not thread safe for now"；一旦要并行必须重构为每线程/每世界拥有。
6. **不要把 `thread_rng()`/`Uuid::from_random_bytes` 混进可复现的推导链**：见 §9.2，会破坏确定性；应统一走从实体/步骤 ID 派生的种子。
7. **不要照搬单线程"progress 循环 speed 次"的模拟加速**：没有真实时间预算/帧时间控制，`speed` 越大整帧越卡；WorldBox 需要固定步长配时间预算（catch-up 上限）与独立的暂停/倍速。
8. **不要照抄"用 `as_raw().instance_id` 当类型/hash 用途"的不透明做法**：`type_id` 判农场类型（`architecture/mod.rs:197-209`）、`instance_id % carColors` 取车色（`transport_browser/mod.rs:233-234`）、`instance_id % 10` 错峰等，把 ID 内部布局变成了隐式契约。
9. **不要沿用 2020 年 nightly + cargo-web 0.6 的工具链**：构建可复现性问题很大；若借鉴 WASM 思路应改用现代 wasm-bindgen/wasm-pack 或独立协议层。

## 13. 关键源码导读路径

1. `cb_server/main.rs:51-107` — 进程全貌：mmap 持久化 `ActorSystem`、`Networking` 参数、主循环顺序、`time.progress`、网络回合与 `skip_turns`、120FPS 限帧。
2. `cb_server/init.rs:38-119, 195-227` — CLI 与网络调节参数（batch 500KB、ok-turn-dist、skip-ratio）及 `FrameCounter`。
3. `cb_time/src/actors/mod.rs:17-67` — `struct Time`、`Temporal`/`Sleeper` trait、`progress` 的倍速+tick 广播+定时器弹出、`wake_up_in` 的负键二分。
4. `cb_time/src/units.rs:1-165` — tick/秒/分钟的换算、`Duration`/`Instant`/`TimeOfDay` 语义（起始 7:00）。
5. `cb_time/src/actors/kay_auto.rs:52-70, 141-235` — 看懂 kay 生成的 ID、`world.send`、trait 注册与 handler 的范本。
6. `cb_planning/src/lib.rs:27-235, 230-354` — `Gesture/Plan/PlanHistory/Project` 与 `update_for/apply_update/as_known_state` 增量协议。
7. `cb_planning/src/lib.rs:356-608, 632-643` — `PrototypesSpatialGrid`（100m 网格内容哈希 diff）、`PlanResult::actions_to` 动作分组、`PrototypeID` 哈希派生。
8. `cb_planning/src/lib.rs:746-777` — `PlanningLogic` 与 `calculate_result` 的 step-function 管线。
9. `cb_planning/src/construction/mod.rs:49-160` — `Construction` Actor：动作组队列、`pending_constructables` 流控、`Constructable` trait（morph/destruct）。
10. `cb_planning/src/plan_manager/mod.rs:25-130` 与 `interaction/mod.rs:79-218` — `implement` 的全流程（并入 master_plan→重算→差分→交给 Construction）、预览缓存与 undo/redo。
11. `cb_simulation/src/planning/mod.rs:12-82` — `CBPlanningLogic` 如何把道路、分区、植被三个 step 函数组合进通用规划器；`CBGestureIntent`/`CBPrototypeKind`。
12. `cb_simulation/src/transport/transport_planning/mod.rs:164-568` — 手势→平滑路径→路口区域（`AreaEmbedding` 15m）→车道/变道带/交叉口连接原型的完整推导；注意 `PrototypeID::from_influences`（289-298, 339, 444-445）。
13. `cb_simulation/src/transport/construction/mod.rs:25-76, 135-322, 470-507` — 原型如何变成 `Lane`/`SwitchLane` Actor；车道 `connect`/`connect_overlaps`（Band 4.5m、可穿插 `can_weave`）；建筑重连车道。
14. `cb_simulation/src/transport/microtraffic/mod.rs:19-105, 151-152, 248-465, 743-799` — `Microtraffic`/`LaneCar`/`Obstacle`、10-tick 错峰、信号灯相位、IDM 调度、车跨车道交接、面向交互对象的障碍物导出。
15. `cb_simulation/src/transport/microtraffic/intelligent_acceleration.rs:3-35` — IDM 公式与全部参数。
16. `cb_simulation/src/transport/pathfinding/mod.rs:13-352` — `Link` trait 的 landmark 路由协议（join/query/on_routes/forget）、`PathfindingCore`、常量。
17. `cb_simulation/src/transport/pathfinding/trip/mod.rs:16-249` — `Trip` Actor 生命周期、`TripFate`、起点加车（`max_velocity 8.0`）、`TripCreator` 批量造车与 `thread_rng().shuffle`。
18. `cb_simulation/src/economy/households/mod.rs:50-64, 219-555, 676-752, 1008-1051` — `Household` trait 默认方法：需求→市场查询→效用评分→成交→出行→任务调度；`HouseholdCore`。
19. `cb_simulation/src/economy/market/mod.rs:10-233` — `Deal`、`Market`、`TripCostEstimator`（10 m/s 估算、把出行时间并入 deal）。
20. `cb_simulation/src/land_use/vacant_lots/mod.rs:28-339` 与 `zone_planning/mod.rs:135-462` — 空置地块切分算法、`calculate_prototypes` 三个分区步骤（建筑残留、邻镇箭头、分区→空置地块）。
21. `cb_simulation/src/land_use/buildings/architecture/mod.rs:20-360, 488-550` 与 `language.rs:13-78, 247-361, 543-733` — 程序化建筑的规则树求值与 `Footprint` mesh 生成；`modding/architecture_rules.yaml` 为样例。
22. `cb_simulation/src/economy/immigration_and_development/mod.rs:98-297` — 人口/开发经理的加权抽样、`BuildingID::global_broadcast`、`VacantLot::suggest_lot`、`implement_artificial_project` 闭环。
23. `cb_simulation/src/land_use/buildings/mod.rs:99-313` — 建筑的 `try_offer_unit`/`add_household`/`destruct`、`Attachee`/`Sleeper` 重连、`units_for_style`。
24. `cb_browser_ui/src/lib.rs:40-160` 与 `src/transport_browser/mod.rs:59-97` — 浏览器节点 `ActorSystem` 启动、每帧驱动、网络参数读取、车辆实例化数据传递。
25. `cb_browser_ui/src/planning_browser/mod.rs:137-360` — 非持久化 UI 状态、`External<T>`、`FrameListener` 拉预览、`PlanningUI` 增量处理器。
26. `cb_util/src/random.rs:8-44`、`config_manager/mod.rs:10-164` — `FnvRng`/`seed` 与 YAML 热重载配置流。

（累计 26 条，均可按行号定位；`kay_auto.rs` 行号仅供理解生成模式，非手写逻辑。）

## 14. 局限与未验证项

### 14.1 未读到的部分

- **外部 crate 源码完读**：kay 0.5.1（ActorSystem、消息队列、网络回合协议、mmap 持久化格式）、compact 0.2.16（`CVec`/`CHashMap`/`CDict`/`Compact` 布局）、descartes 0.1.20（`Area`/`AreaEmbedding`/`LinePath`/`Band` 几何）、michelangelo 0.2.5（`Mesh`/`Sculpture`/`SkeletonSpine`/`MeshGrouper`）、noise 0.5.1 均不在仓库内，仅基于使用侧与生成的 `kay_auto.rs` 做出归纳；`kay` 内部如何保证消息在单线程内跨节点路由、`ActorSystem::new_mmap_persisted` 的落盘策略未在本仓验证。
- **未逐行读**：`cb_simulation/src/transport/transport_planning/intersection_connections.rs`（372 行，仅读前 100 行）、`smooth_path.rs`（465 行，仅读前 60 行）、部分 household kind（`grain_farm`、`cow_farm`、`vegetable_farm`、`bakery` 仅读文件名与同类结构，`bakery`/`cow_farm` 的 `decay` 常量未摘录）、`cb_browser_ui/src/planning_browser/` 下的 TSX 组件、`Stage.js`/`Camera.js`、`land_use_browser/propMeshes.js` 等 2,958 行前端代码仅抽样阅读。
- **未构建、未运行**：按调研纪律未执行 `cargo build`、`npm install` 或任何仓库脚本；因此运行时行为（例如消息处理顺序、跨网络广播的实际投递、浏览器内存/mmap 是否真的可正常恢复）均为静态阅读结论。
- **历史**：`.git` 只有 1 个快照提交，无法考察设计演进、被放弃的分支、旧版 ECS/并行尝试等。

### 14.2 推断项清单（正文已标 `[推断]`/`[归纳]` 处）

1. kay 的 `global_first`/`global_broadcast`/`local_first`/`local_broadcast` 的具体语义（全局网络 vs 本地节点、跨节点自动路由）来自调用模式归纳，未读 kay 源码。
2. 服务端不 spawn UI 实现者、浏览器端 spawn 后 `global_broadcast` 跨网络送达浏览器 UI Actor 的工作方式为归纳。
3. `RawID` 由 `instance_id` 与 `type_id` 构成的判断来自代码对 `as_raw().instance_id`/`type_id` 的直接使用。
4. 模拟时间与真实时间不绑定、`speed=0` 等价暂停、模拟总体呈"快进式"为推断。
5. `top_problems` 按 graveness 升序截断 5 项等价于"缺口最大的 5 项"（因为 graveness 为负）为推断。
6. `AsyncCounter` 无超时可能导致某个未回调报价方把家庭决策挂起，属推断。
7. `CorpusRule` 楼层选择公式中 `ratio = n_floors / f` 疑似笔误（按常规应为 `f / n_floors` 或类似），为推断，未运行验证。
8. 同一操作跨会话产生不同 `GestureID`，从而 `PrototypeID` 在会话间不稳定，为推断。
9. 多浏览器共享同一服务端时无冲突合并机制、后提交覆盖，为推断。
10. 浏览器在客户端重算植被原型会与服务端 ID 不一致、但因渲染由事件驱动而不影响正确性，为推断。
11. 告警中提到的"map 迭代顺序/消息调度顺序导致不确定性"、`std::HashMap` 在客户端配置缓存中的非确定顺序等为一般性推断。
12. `compact` 嵌套容器（`CDict<_, COption<_>>`）序列化缺陷的真实原因未在 compact 源码中验证，仅依据作者注释 `cb_browser_ui/src/households_browser/mod.rs:48-49`。
13. 工具链 degraded（nightly-2020-03-10、cargo-web 0.6.24）导致"当前难构建"为推断。

### 14.3 文档与代码不一致处

- `README.md` 的"realism, collaborative planning and simulation of microscopic details" 是定位宣传；代码中"microscopic"只到单车道 IDM 跟驰与 8 种 household 的资源表，"collaborative planning"没有冲突合并实现，livings design doc 不在仓库内（README 仅外链 Notion）。
- `CONTRIBUTING.md` 的 "newest commits on master might temporarily be broken" 与当前快照：代码中存在 `#![feature(custom_inner_attributes)]`、注释掉的模块、`unreachable!()` 与 `compact_workaround.rs` 但未被引用等半成品迹象，与"work-in-progress"自述一致。
- `cb_server/main.rs:75-76` 声明 "savegame should be fine" 可随时停止，但 `init.rs:177` 的 panic hook 又说崩溃 "PROBABLY CORRUPTED YOUR SAVEGAME"——正常退出与 panic 的恢复性不同，文档未细述 `[归纳]`。

### 14.4 置信度

- 对"结构、字段、常量、协议字段名、算法公式、文件与行号"的置信度：**高**（均直接来自源码）。
- 对"kay 内部网络/持久化语义、并行度与运行时性能、多客户端协作行为"的置信度：**中**（依赖外部 crate 与推断，未运行验证）。
