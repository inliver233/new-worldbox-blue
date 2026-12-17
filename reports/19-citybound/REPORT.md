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

### 1.6 全模块覆盖表（每个顶层目录 / crate / 子模块一行）

| 模块 / crate | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `cb_server/` | 可执行进程、CLI/网络参数、HTTP 静态服务、主循环、panic 存档告警 | `main.rs`、`init.rs`、`browser_ui_server.rs` | 全文精读 | mmap 持久化 `ActorSystem`；每帧 `process_all_messages → time.progress → networking_send_and_receive → networking_finish_turn`；`FrameCounter` 120FPS 限帧；`Networking` 客户端参数由 `index.html` 模板注入 | 模拟进程与 UI 进程分离；网络参数可调（batch/ok_turn_dist/skip_ratio）；崩溃现场落盘 |
| `cb_time/` | 时间单位、Time Actor、Temporal/Sleeper trait、速度设定 | `units.rs`、`actors/mod.rs`、`actors/ui/mod.rs` | 全文精读 | `TICKS_PER_SIM_SECOND=3`；`progress` 按 `speed` 倍率循环广播 `TemporalID::tick` 并弹出到期 sleeper；负键二分插入定时器 | 定时任务有序表 + 按 Actor 定时唤醒替代每 tick 扫描 |
| `cb_planning/` | 通用规划-建造框架：Gesture/Plan/PlanHistory/Project/PlanResult/Prototype/Action/Construction/PlanManager/PlanningLogic | `lib.rs`、`construction/mod.rs`、`plan_manager/mod.rs`、`plan_manager/interaction/mod.rs`、`plan_manager/ui/mod.rs` | 全文精读 | 纯函数 `PlanningLogic::calculate_result`；`PrototypeID` 内容哈希；`PrototypesSpatialGrid` 100m 单元哈希差分；动作三组（Destruct/Morph/Construct）；`Construction` 分阶段施工；`Project` 三段历史 + KnownState 增量同步 | 声明式编辑 + 可 diff 推导 + 撤销/重做与预览共享一套语义（本仓库最值得抄的架构决策） |
| `cb_planning/`（辅助） | 泛型 Actor Compact workaround（遗留） | `plan_manager/compact_workaround.rs`、`construction/compact_workaround.rs` | 全文精读 | 手写 `Compact` 直接 `ptr::copy`/`ptr::read`，但 `mod` 声明已注释 | 警示：泛型容器曾需绕过宏/序列化 |
| `cb_simulation/` 根 | 模块装配与根 Actor 生成 | `lib.rs`、`planning/mod.rs`、`dimensions.rs` | 全文精读 | `setup_common` 依次注册 8 个 setup；`spawn_for_server` 生成 log/time/plan_manager/construction/land_use/transport/economy/vegetation 根；`CBPlanningLogic` 组合 3 个 step fn | 组合式规划管线；模块注册集中一处 |
| `cb_simulation/transport/transport_planning/` | 手势 → 平滑路径 → 车道/变道/路口/铺装原型 | `mod.rs`、`smooth_path.rs`、`intersection_connections.rs` | `mod.rs`、`intersection_connections.rs` 全文；`smooth_path.rs` 前 60 行 | `EditArcLinePath` 平滑（max angle 0.12）；`AreaEmbedding` 求路口（15m 分辨率，端帽 15m）；车道偏移 `CENTER_LANE_DISTANCE/2 + i*LANE_DISTANCE`；路口车道角色（直行/内转/外转/掉头）与相位生成 | 几何求交直接产出拓扑与信号配时的思路；注意其几何库耦合成本高 |
| `cb_simulation/transport/construction/` | 道路原型 → `Lane`/`SwitchLane` Actor 及车道互联/断开/重连 | `mod.rs` | 全文精读 | `connect` 按首尾点近似相等建 `Next`/`Previous`；`connect_overlaps` 用 4.5m Band 求交得 `Conflicting` 与 `can_weave`；`unbuild` 引用计数 `disconnects_remaining` 后 `Fate::Die`；`try_reconnect_building` 3×LANE_DISTANCE | 车道连接即 Actor 间消息协商；拆除的延迟销毁计数 |
| `cb_simulation/transport/lane/` | 车道 Actor 状态容器与连接信息 | `mod.rs`、`connectivity.rs` | 全文精读 | `Lane{construction, connectivity, microtraffic, pathfinding}`；`Interaction` 四型枚举；`SwitchLane` 距离映射 | 拓扑与动力学同属一个 Actor，避免跨表同步 |
| `cb_simulation/transport/microtraffic/` | 微观跟驰、信号灯、变道、障碍物导出、车辆渲染信息 | `mod.rs`、`intelligent_acceleration.rs` | 全文精读 | 车为 `CVec<LaneCar>`；IDM；10-tick 按实例错峰；`MICROTRAFFIC_UNREALISTIC_SLOWDOWN=6`；障碍物按交互对象推送 | 少量 Actor + 值数组 + 边界消息的批处理范式 |
| `cb_simulation/transport/pathfinding/` | 分布式 landmark 路由、路口寻路、`Trip` 与 `TripCreator` | `mod.rs`、`road_pathfinding/mod.rs`、`trip/mod.rs` | 全文精读 | `Link` trait：landmark 自荐（前驱≥3）、3 跳内路由传播、`routes_changed`/超时 15 tick、forget 传播；`Trip` 解析起终点后向起点 lane 加车，到达 `Fate::Die` | 图拓扑内的局部路由收敛协议；注意 `thread_rng().shuffle` 破坏确定性 |
| `cb_simulation/transport/ui/` | 模拟侧 → UI 的下行 trait 与渲染数据打包 | `mod.rs`、`kay_auto.rs` | 全文精读 | `TransportUIID::global_broadcast().on_lane_constructed/on_car_info`；`car_info()` 按路径段把车位置投影为 `CarRenderInfo` | 模拟端只发语义/位置，不生成 mesh |
| `cb_simulation/land_use/zone_planning/` | 分区/建筑/邻镇/空置地块原型推导 | `mod.rs` | 全文精读 | `AreaEmbedding` 30m；建筑地块扣铺装；邻镇在 300m 外八分圆取最远 lane 生成箭头 lot；按 6 种 `LandUse` 求 vacant lot 并记录 `road_boundaries`、`original_lot_id` | 分区规则与几何叠加顺序（道路→建筑→分区→空置）可复用 |
| `cb_simulation/land_use/vacant_lots/` | 空置地块 Actor、几何切地建议 | `mod.rs` | 全文精读 | `split_for`：临路宽/深比与紧凑度判定，宽比 >2 时左右切分并递归（宽度上限 ×0.66）；`suggest_lot` 回调 `DevelopmentManager` | 几何递归切地算法；注意依赖 `descartes::AreaEmbedding` |
| `cb_simulation/land_use/buildings/` | 建筑 Actor、单元与家庭绑定、渲染事件、`architecture/` 程序化建筑语言 | `mod.rs`、`rendering/mod.rs`、`architecture/mod.rs`、`architecture/language.rs`、`materials_and_props.rs` | 全文精读 | `BuildingStyle` 6 种；`units_for_style`；`Attachee` 道路重连；`Sleeper` 每 10 分钟重试；规则树 Building→Corpus→Fundament/Floor/Facade/Roof→装饰；`Variable/Choice` 以 `(lot.original_lot_id, ident)` 取随机；YAML 热重载 | 数据驱动建筑生成的完整骨架（规则引用树 + 稳定随机 + 热重载） |
| `cb_simulation/land_use/construction/` & `ui/` | 地块原型落地为 `VacantLot`/`Building`；`LandUseUI` trait | `construction/mod.rs`、`ui/mod.rs` | 全文精读 | `LotPrototype::construct` 二选一生成 Actor；`LandUseUI::{on_building_constructed, on_building_destructed, on_building_ui_info}` | 原型→Actor 的最小分发点 |
| `cb_simulation/economy/resources.rs` | 资源枚举与库存容器 | `resources.rs` | 全文精读 | 11 种 `Resource`；`ResourceMap = CVec<Entry>` 二分；`Inventory = ResourceMap<f32>` 共享/私有转移 | 小枚举键的排序数组 map，零哈希开销 |
| `cb_simulation/economy/market/` | `Deal`/`EvaluatedDeal`/`Market`/`TripCostEstimator` | `mod.rs` | 全文精读 | 市场按资源存 `OfferID` 列表；search 扇出 `evaluate` 并告知期望数；`TripCostEstimator` 用 10 m/s 估算行程并把时长并入 `deal.duration`、前移营业时间 | 异步扇出 + 计数汇聚的轻量市场；行程成本折算方式 |
| `cb_simulation/economy/households/` | `Household` trait、决策状态机、任务调度、报价、8 种 kind、UI | `mod.rs`、`tasks/mod.rs`、`offers/mod.rs`、`household_kinds/*/mod.rs`、`ui/mod.rs` | 全文精读（8 种 kind 均读；`cow_farm`/`grain_farm`/`vegetable_farm`/`bakery` 读报价与 `decay` 关键段） | 需求 `importance` 两小时查表 → top 5 problems → 市场评估 → 效用评分 → 成交/出行/任务状态机；`TaskEndScheduler` 定时；超卖回滚 hack 与竞态 TODO；5 种生产型 kind 的 `EvaluationRequester` 为空实现 | 需求-市场-出行闭环可裁剪复用；生产型 kind 的空实现是重要避坑点 |
| `cb_simulation/economy/immigration_and_development/` | 移民与开发经理：人口生成、住房匹配、空置地块→建造 | `mod.rs` | 全文精读 | 加权随机选 household 类型；`BuildingID::global_broadcast.try_offer_unit`；未找到则 `DevelopmentManager::try_develop` → `VacantLot::global_broadcast.suggest_lot` → `implement_artificial_project` | 宏观人口/开发请求与微观看地的桥接模式 |
| `cb_simulation/environment/vegetation/` | 自然植被与农田边植被原型、植物 Actor、UI trait | `mod.rs`、`ui/mod.rs` | 全文精读 | `BasicMulti`（octaves 9, persistence 0.98）在 100×100×10m 网格取 >0.12；`add_winding_numbers_batching` 剔除建筑/道路范围；`static mut OCC_VEG_CELLS` 缓存 | 噪声+环绕数批量剔除；注意全局可变缓存 |
| `cb_util/` | 随机种子、异步计数、日志 Actor、配置管理器与 YAML 文件监视 | `random.rs`、`async_counter.rs`、`log/mod.rs`、`config_manager/mod.rs` | 全文精读 | `FnvRng` 链式哈希；`AsyncCounter{count,target}`；`Log` 文本池 + 偏移条目，`get_after(last_known, max_diff=500)` 增量；`ConfigFileWatcher` notify 1s 防抖 | 日志增量拉取；配置热重载广播；FNV 内容随机 |
| `cb_browser_ui/`（Rust） | 浏览器 WASM 节点、`Browser*UI` Actor、JS 导出、WASM 启动循环 | `src/lib.rs`、`src/planning_browser/mod.rs`、`transport_browser/mod.rs`、`land_use_browser/mod.rs`、`vegetation_browser/mod.rs`、`households_browser/mod.rs`、`time_browser/mod.rs`、`debug/mod.rs`、`browser_utils/mod.rs` | 全文精读 | `request_animation_frame` 驱动；`FrameListener` 每帧拉取；`External<T>` 非持久化 UI 状态；`js_export` 上行命令；`js!` + `boundSetState` 下行；`TypedArray` 零拷贝传 mesh/实例；客户端 `build_building` 生成几何 | 同构 WASM UI + 语义下行 + 客户端程序化渲染 |
| `cb_browser_ui/`（TS/JS/LESS/HTML） | React 16 + antd + Monet WebGL 渲染层、相机、规划画布、Typescript 互动控件 | `src/citybound.tsx`、`src/planning_browser/*.tsx`、`src/transport_browser/*.js`、`src/land_use_browser/*.js`、`src/stage/Stage.js`、`src/camera/Camera.js`、`index.html` | 抽样（`citybound.tsx` 全文；其余按检索与关键段） | 动态 `import()` WASM 后 `ReactDOM.render` 再 `cbRustBrowser.start()`；共享 state 分片 `planning/transport/landUse/households/vegetation/debug/system/time/camera/settings`；`immutability-helper` 更新 | state 分片与 UI 模式切换；错误浮层 `#errors` |
| `modding/` | 建筑规则 YAML（当前仅 `FamilyHouse` 一套规则） | `architecture_rules.yaml` | 全文精读 | 规则引用 `ResWindowedFac`/`FamilyHouseCorp`/`FamilyHouseFund` 等；`Random:[min,max,ident]` 与 `Specific` | 规则名 16 字节上限；可作为自研内容 DSL 范例 |
| `repo_scripts/` | 工具链固定脚本 | `tooling.js` | 前 50 行精读 | 固定 `nightly-2020-03-10` 与 `cargo-web 0.6.24`；不匹配则 `rustup override set` | 工具链锁定做法与其过期风险 |
| `.github/`、`.travis.yml`、根配置 | CI、workspace、依赖、npm 脚本 | `Cargo.toml`、`package.json`、`.github/workflows/build.yml`、`.travis.yml` | 全文精读 | workspace 4 成员 + 排除 `cb_browser_ui`；CI 三平台构建 server bundle + browser | 构建顺序：先 browser 后 server bundle |

### 1.7 端到端调用链（示例 A：从拖拽一条路到道路建成并渲染）

1. **输入**：用户在 `PlanningMenu.tsx` 点击"Road"按钮，调用 `cbRustBrowser.new_road_intent(1, 1)` 得到 `RoadIntent`；`GestureCanvas.tsx:16-35` 在按下/拖动/松开时调用 `window.cbRustBrowser.start_new_gesture(projectId, gestureId, intent)`、`with_control_point_added(intent, point, addToEnd)`、`set_intent(currentProject, editedGesture, newIntent, doneAdding)`（`cb_browser_ui/src/planning_browser/GestureCanvas.tsx:16-35`、`cb_browser_ui/src/planning_browser/PlanningMenu.tsx:102`）。
2. **进入 WASM Actor 世界**：`set_intent` 导出函数取全局 `SYSTEM`，`let world = &mut system.world()`，调用 `CBPlanManagerID::global_first(world).set_intent(project_id.0, gesture_id.0, intent.0, commit, world)`（`cb_browser_ui/src/planning_browser/mod.rs:62-78`）；该消息由 kay 自动生成 `world.send(raw_id, MSG_PlanManager_set_intent(...))`（生成形式见 `cb_planning/src/plan_manager/interaction/kay_auto.rs:25-26`，handler 注册见同文件 `76-77`）。
3. **状态变更（服务端）**：`PlanManager::set_intent` 取 `get_current_version_of(gesture_id, project_id)`（在项目历史中逆序找最新版本，找不到再退回 `master_plan`，`cb_planning/src/plan_manager/mod.rs:48-70`），构造新的 `Plan::from_gestures(...)` 写入 `Project.ongoing`（`set_ongoing_step` 同时清空 redo 栈，`cb_planning/src/lib.rs:259-262`），`invalidate(project_id)` 丢弃预览缓存；`is_move_finished` 为真时 `start_new_step()` 把 ongoing 推入 undo 栈并开启新步骤（`cb_planning/src/plan_manager/interaction/mod.rs:176-207`）。
4. **预览拉取与重算**：每帧 `BrowserPlanningUI::on_frame` 调 `get_all_plans(self.id_as(), master_plan.as_known_state(), projects 的已知状态集合, world)`；若在规划模式且有 `currentProject` 且不等待回包，则 `get_project_preview_update(..., result_preview.as_known_state(), world)`（`cb_browser_ui/src/planning_browser/mod.rs:245-274`）。服务端 `try_ensure_preview` 以"项目历史叠加在 master_plan 上"构造 `preview_history`，调用 `Logic::calculate_result(&preview_history)`（此时依次执行道路、分区、植被三个 step fn），失败则记录 `Preview Plan Error`；成功后用 `master_result.actions_to(preview_result)` 生成预览动作组并缓存（`cb_planning/src/plan_manager/interaction/mod.rs:101-154`、`cb_simulation/src/planning/mod.rs:19-25`）。
5. **预览渲染（客户端）**：`on_project_preview_update` 对 `PlanResultUpdate` 中新/删原型逐个匹配 `ActionGroups::corresponding_action`，只为 `Action::Construct` 生成几何：普通车道 `lane_mesh(path)`、变道带 `switch_marker_gap_mesh`、路口把每条连接车道 mesh 相加、地块用 `Mesh::from_area` 与轮廓带；经 `MeshGrouper::update(rem, add)` 增量更新分组后 `js!` 写入 `planning.rendering.currentPreview`（`cb_browser_ui/src/planning_browser/mod.rs:351-560`）。
6. **提交并施工**：用户点 Implement → `implement_project` 导出函数 → `CBPlanManagerID::global_first(world).implement(project_id, world)`（`cb_browser_ui/src/planning_browser/mod.rs:94-99`）。服务端 `PlanManager::implement` 把项目从 `projects` 移除、`project.apply_to(&self.master_plan)` 合并历史、`Logic::calculate_result` 重算 `result`、`self.master_result.actions_to(&result)` 得到 `(actions, new_prototypes)`、调用 `ConstructionID::global_first(world).implement(actions, new_prototypes, world)`，成功则替换 `master_result` 并把项目记入 `implemented_projects`（`cb_planning/src/plan_manager/mod.rs:76-107`）。
7. **动作落地为 Actor**：`Construction::implement` 把动作组追加到 `queued_action_groups`、新原型存入 `new_prototypes`（`cb_planning/src/construction/mod.rs:120-133`）；每个 tick（`Temporal for Construction`）当 `pending_constructables` 为空时取出一组，`start_action` 对 `Construct` 调 `prototype.construct(self.id, world)`、对 `Morph` 逐个 `id.morph(...)`、对 `Destruct` 逐个 `id.destruct(...)`，并把返回的 `ConstructableID` 加入 pending（`cb_planning/src/construction/mod.rs:75-118, 136-160`）。道路侧 `RoadPrototype::construct` 对 `Lane` 调 `LaneID::spawn_and_connect(path, false, CVec::new(), report_to, world)`、对 `SwitchLane` 调 `SwitchLaneID::spawn_and_connect(...)`、对 `Intersection` 为 `connecting_lanes` 中每条 `LanePrototype` 调 `LaneID::spawn_and_connect(path, true, timings, report_to, world)` 并互相 `start_connecting_overlaps`（`cb_simulation/src/transport/construction/mod.rs:25-75`）。
8. **状态再变更与 UI 广播**：`Lane::spawn_and_connect` 先 `LaneID::global_broadcast(world).connect(...)` 让所有已有车道检查首尾相接，非路口再 `SwitchLaneID::global_broadcast(world).connect_switch_to_normal(...)`，然后 `report_to.action_done(id.into(), world)`，最后 `Lane::spawn` 中 `super::ui::on_build(&lane, world)` 广播 `TransportUIID::global_broadcast(world).on_lane_constructed(lane.id.as_raw(), path, false, on_intersection, world)`（`cb_simulation/src/transport/construction/mod.rs:135-156`、`cb_simulation/src/transport/lane/mod.rs:21-39`、`cb_simulation/src/transport/ui/mod.rs:151-159`）。
9. **浏览器渲染落地**：`BrowserTransportUI::on_lane_constructed` 用 `lane_mesh(lane_path)` / `marker_mesh(lane_path)` 生成 `MeshGrouper` 更新并 `js!` 写 `transport.rendering.laneAsphaltGroups`/`laneMarkerGroups`（`cb_browser_ui/src/transport_browser/mod.rs:101-166`）；`on_lane_destructed` 以 `grouper.update(Some(id), None)` 移除（`mod.rs:168-225`）。
10. **存档**：以上所有 Actor 状态（`PlanManager`、`Construction`、`Lane` 等）都位于服务端 mmap 持久化 `ActorSystem` 的 `World` 内（`cb_server/main.rs:51-61`），对 `Compact` 字段的修改随 kay/compact 的持久化机制落盘；浏览器侧 `BrowserPlanningUI` 的状态放在 `External<BrowserPlanningUINonPersistedState>`，不进入持久化（`cb_browser_ui/src/planning_browser/mod.rs:137-172`）。

**示例 B（一次家庭采购的决策链）**：`Family::move_into` 睡 `Ticks(0)`（`household_kinds/family/mod.rs:34`）→ `Family::wake`→`update_core` 选空闲成员→`find_new_task_for` 取 `top_problems`（例如 Satiety 低）→ 无惯用报价则 `MarketID::global_first(world).search(instant, home, Groceries, household_id, world)`（`economy/households/mod.rs:321-327`）→ `Market::search` 对 `offers_by_resource[Groceries]` 中每个 `OfferID` 调 `offer.household.evaluate(...)` 并 `requester.expect_n_results(resource, n)`（`economy/market/mod.rs:55-76`）→ `GroceryShop::evaluate` 在营业时间内 spawn `TripCostEstimator`（`households/mod.rs:762-811`）→ `TripCostEstimator` 解析两端、`source.link.get_distance_to(destination.location, ...)`、`on_distance` 以 `ASSUMED_AVG_SPEED=10.0` 调时长与营业时间（`market/mod.rs:148-233`）→ 回调 `Family::on_result` → `update_results` 以 `deal_usefulness` 更新最优并 `AsyncCounter` 计数到齐后 `choose_deal`（`households/mod.rs:347-555`）→ `request_receive_deal` 即时转账、`TripID::spawn` 生成出行（`households/mod.rs:528-574, 813-823`）→ `Trip` 在两端解析后向起点 lane `add_car`（`pathfinding/trip/mod.rs:136-155`），车道推进并最终回调 `TripListener::trip_result`（`households/mod.rs:587-674`）→ 成功后 `TaskEndScheduler.schedule(start + duration, ...)`（`households/mod.rs:676-701`）→ 到期 `task_succeeded`→`stop_task` 回 `IdleAt` 并 `wake_up_in(Ticks(0))` 重新决策（`households/mod.rs:91-123, 703-743`；`tasks/mod.rs:74-89`）。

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

> 本章关键锚点：`cb_simulation/src/environment/vegetation/mod.rs:105-247`（`calculate_prototypes` 噪声+环绕数剔除）、`cb_simulation/src/environment/vegetation/mod.rs:255-265`（`spawn` 注入 `NaturalGrowth`）、`cb_simulation/src/land_use/zone_planning/mod.rs:244-348`（邻镇八分圆）、`cb_simulation/src/dimensions.rs:5-17`（几何常量）。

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

### 4.5 路口的"角色—连接车道—信号相位"推导（`intersection_connections.rs` 精读）

规划阶段对每个 `IntersectionPrototype` 调用 `create_connecting_lanes(intersection)`（`cb_simulation/src/transport/transport_planning/mod.rs:529-537`），它把几何相遇结果进一步变成可通行的车道与配时：

- **入/出连接器排序**：对每个 `incoming`/`outgoing` 组（`CHashMap<GestureSideID, CVec<IntersectionConnector>>`），以 `incoming_group[0]` 为基准点、其方向右正交为轴，用 `(position - base).dot(direction_right)` 升序排序，从而从内到外编号（`intersection_connections.rs:10-26`）。
- **连接角色判定** `role_between_groups`：取 `incoming[0].direction` 为直行方向、`outgoing[0].position - incoming[0].position` 为连接方向；夹角绝对值小于 `STRAIGHT_ANGLE_THRESHOLD = FRAC_PI_6`（30°）判 `straight`；否则按 `connection_direction.dot(straight.orthogonal_right()) > 0` 判 `outer_turn`（右转），否则若 `outgoing[0].position` 与 `incoming[0].position` 近似相等（`LANE_DISTANCE*4.0`）且方向相反（0.1 容差）判 `u_turn`，其余为 `inner_turn`（`intersection_connections.rs:28-79`）。
- **按车道分配角色**：对每个入组统计是否存在内转/掉头、直行、外转（`has_inner_turn/has_straight/has_outer_turn`），再按 7 种组合决定 `n_inner_turn_lanes`/`n_outer_turn_lanes`：三者都有时各 `(n_lanes/4).max(1)`、仅直行+外转时 `(0, (n_lanes/3).max(1))`、仅内转+直行时 `((n_lanes/3).max(1), 0)`、仅内转（含掉头）时 `(n_lanes, 0)`、仅外转时 `(0, n_lanes)`、仅内转+外转时各 `(n_lanes/2).max(1)`；然后按车道序号 `l` 打标：`l==0 && has_inner_turn` 同时标 `u_turn`，`l < n_inner_turn_lanes` 标 `inner_turn`，`n_lanes < 3 || (l >= 内转数 && l < n_lanes - 外转数)` 标 `straight`，`l >= n_lanes - n_outer_turn_lanes` 标 `outer_turn`（`intersection_connections.rs:82-176`）；出组做对称处理（`178-229`）。
- **连接车道生成**：对每一对 `(incoming_gesture_side_id, outgoing_gesture_side_id)` 求角色，从入组/出组各筛出角色匹配的连接器（`u_turn` 匹配 `u_turn`、`inner_turn` 匹配 `inner_turn`、`straight` 匹配 `straight`、`outer_turn` 匹配 `outer_turn`），取 `max(入数, 出数)` 条，逐条 `ArcLinePath::biarc(start.position, start.direction, end.position, end.direction)?.to_line_path_with_max_angle(0.6)` 生成 `LanePrototype(path, CVec::new())`；不足时用 `l.min(len-1)` 重复最后一个连接器（`intersection_connections.rs:232-268`）。
- **信号相位贪心分组**：`compatible(lanes_a, lanes_b)` 要求两束中任一对车道满足"若起点相同（0.1 容差）则兼容，否则终点不同且两路径不相交"（`intersection_connections.rs:283-291`）。随后 `while !unused_connecting_bundles.is_empty()` 逐相位贪心：偶数相位先收 `straight`、再 `outer_turn`、再 `inner_turn||u_turn`；奇数相位按相反优先级（先 `inner_turn||u_turn`、再 `outer_turn`、再 `straight`）；每轮先用 `retain` 从未分配束中取出兼容者，再从已分配束中 `reuse_compatible_where` 补齐同角色兼容者，记下 `phases[iteration].1 = current_lanes.len()` 作为该相位时长（`intersection_connections.rs:293-355`）。最后对每条连接车道生成 `timings: CVec<bool>`：把每个相位展开成 `vec![in_phase; duration]` 再拼接（`intersection_connections.rs:357-371`）。`Lane::tick` 以 `timings[(ticks / 30) % len]` 取当前绿/红（30 tick=10 模拟秒/相位单位）（`microtraffic/mod.rs:258-275`）。
- **与既有车道的衔接**：交叉口连接车道 `on_intersection = true`（`transport/construction/mod.rs:42-72`），故 `can_be_landmark() = !on_intersection` 为假（`road_pathfinding/mod.rs:34-36`），`self_as_route()` 返回 `None`（`road_pathfinding/mod.rs:18-32`）——路口只作为过境边，不被选为 landmark，路由表以路口外的普通车道为地标节点。

**这项实现的设计洞察**：把"路网拓扑 + 转向合法性 + 信号配时"全部从几何意图一次性推导成与车流无关的静态结构，运行时 `Lane` 只需查 `Interaction` 与 `timings`，无需在线计算转向或相位冲突。**代价**：强依赖 `descartes` 的 `Band`/`AreaEmbedding`/biarc 几何，`to_line_path_with_max_angle(0.6)` 离散分段；相位贪心是启发式且 `compatible` 的"起点相同即兼容"假设同一起点的车道不会冲突 `[推断]`；对多路口的协调绿波、公交优先等没有任何扩展点。

> 本章关键锚点：`cb_simulation/src/economy/households/mod.rs:50-64`（`Household` trait 超 trait 与 `graveness`）、`cb_simulation/src/transport/pathfinding/trip/mod.rs:16-23`（`Trip` 结构）、`cb_simulation/src/transport/microtraffic/mod.rs:79-86`（`LaneCar` 值结构）、`cb_simulation/src/transport/pathfinding/mod.rs:13-265`（`Link` trait 分布式路由）、`cb_simulation/src/transport/transport_planning/intersection_connections.rs:10-79`（路口连接器角色判定）。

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

### 5.3 生产型 household 的配方与"半实现"现状（逐 kind 精读）

各 household kind 在 `move_into` 中硬编码 `Offer::new(member, TimeOfDayRange, Deal::new(delta, duration), max_users, is_internal)`，在 `decay(dt)` 中按 `dt.as_days()` 线性增减库存（相当于每天固定产量/消耗，没有输入约束，见下表）。`Temporal::tick` 每 4 模拟秒一次、按 `(ticks + instance_id) % 12 == 0` 错峰（`cb_simulation/src/economy/households/household_kinds/grocery_shop/mod.rs:177-185`，其余 kind 同构）。特别注意：`Bakery`、`CowFarm`、`GrainFarm`、`Mill`、`VegetableFarm` 的 `impl EvaluationRequester` 全部是空函数体（`expect_n_results`/`on_result` 均为 `{}`），即它们发起 `Market::search` 后会停在 `DecisionState::Choosing` 而**不消费返回结果**（`bakery/mod.rs:152-155`、`cow_farm/mod.rs:162-165`、`grain_farm/mod.rs:130-133`、`mill/mod.rs:139-142`、`vegetable_farm/mod.rs:130-133`；`Family`/`GroceryShop`/`NeighboringTownTrade` 则有真实转发实现，如 `family/mod.rs:73-90`）。因此当前真正跑通"找市场→出行→消费"闭环的只有家庭、杂货店与邻镇贸易。

| kind | 读取的初始 Offer（营业时段；内容；max_users） | `decay` 每日变化 | 锚点 |
|---|---|---|---|
| `Family`（3 人） | 内部 Wakefulness +3.0，16:00–11:00，1h，max 1，`is_internal=true` | 成员 Wakefulness −1.0×个性×dt 小时；Satiety <0 时扣 1 Groceries 补 1 Satiety，之后 Satiety −3.0×个性×dt 天 | `family/mod.rs:36-57, 169-207` |
| `GroceryShop`（1 人） | Groceries +30 / Money −81，7:00–20:00，30min，max 16；Money +50 / 5h，7:00–15:00，max 5 | Groceries +500；Meat −100；Dairy −50；Produce −50；Grain −25；Flour −5；BakedGoods −150（均 ×dt 天） | `grocery_shop/mod.rs:25-56, 102-137` |
| `CowFarm`（1 人） | Meat 5 / Money −15，10min，max 4；DairyGoods 10 / Money −13.1，10min，max 4；Money +40 / 4h，5:00–15:00，max 2 | Meat +20；Dairy +40；Grain −(20×0.2 + 40×0.1)=−8（×dt 天） | `cow_farm/mod.rs:25-62, 113-124` |
| `GrainFarm`（1 人） | Grain 200 / Money −26，10min，max 4；Money +40 / 4h，max 2 | Grain +800 | `grain_farm/mod.rs:36-58, 91-92` |
| `VegetableFarm`（1 人） | Produce 20 / Money −26，10min，max 4；Money +40 / 4h，max 2 | Produce +80 | `vegetable_farm/mod.rs:36-58, 91-92` |
| `Mill`（1 人） | Flour 200 / Money −60，10min，max 4；Money +40 / 4h，max 3 | Flour +800；Grain −800 | `mill/mod.rs:22-49, 95-110` |
| `Bakery`（1 人） | BakedGoods 100 / Money −250，10min，max 30；Money +50 / 5h，max 3 | BakedGoods +300；Flour +30；Dairy +15（全部为正，配方明显是占位/笔误） | `bakery/mod.rs:25-60, 101-116` |
| `NeighboringTownTrade`（10 人） | 以 2.7×Groceries、1.3×Produce、0.13×Grain、0.3×Flour、2.5×BakedGoods、3.0×Meat、1.31×Dairy 的价格出售并回收 Money；Money +50 / 5h，max 300 | 无 | `neighboring_town_trade/mod.rs:29-183, 232` |

这张表说明了三件事：其一，经济是**没有真正生产函数的"固定配方 + 固定价格"**，价格从未变化、供需不影响定价；其二，玩法闭环实际靠 `NeighboringTownTrade` 作为外部"资源水龙头/回收站"维持（它每天向系统注入 Money、商品）；其三，多个 kind 的决策链尚未接通（空 `EvaluationRequester`）且 `Bakery::decay` 出现原材料只增不减，是典型的"演示先行、模型未完成"。

> 本章关键锚点：`cb_simulation/src/economy/resources.rs:1-20`（`Resource` 11 项）、`cb_simulation/src/economy/market/mod.rs:10-88`（`Deal`/`Market`）、`cb_simulation/src/economy/households/mod.rs:1007-1017`（`HouseholdCore`）、`cb_simulation/src/economy/immigration_and_development/mod.rs:98-180`（移民经理 10 秒节奏与权重抽样）。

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

### 8.5 关键常量与参数总表

| 常量 / 参数 | 值 | 位置与作用 | 锚点 |
|---|---|---|---|
| `TICKS_PER_SIM_SECOND` | 3 | 1 模拟秒 = 3 tick，tick 的 `dt=1/3` | `cb_time/src/units.rs:1`、`cb_time/src/actors/mod.rs:37-41` |
| `TICKS_PER_SIM_MINUTE` | 180 | 分钟换算 | `cb_time/src/units.rs:2` |
| `BEGINNING_TIME_OF_DAY` | 7（时） | `Instant 0` 对应 07:00 | `cb_time/src/units.rs:110, 157-165` |
| `MINUTES_PER_DAY` | 1440 | 时刻环绕 | `cb_time/src/units.rs:111` |
| 主循环限帧 | 120 FPS | `sleep_if_faster_than(120)` | `cb_server/main.rs:106` |
| `skip_turns` 上限 | 100 | 网络落后时跳过的回合上限 | `cb_server/main.rs:97-104` |
| `batch_msg_bytes` 默认 | 500,000 字节 | kay 网络批处理上限 | `cb_server/init.rs:82-87` |
| `ok_turn_dist`（local/lan/internet） | 2 / 10 / 30 回合 | 允许落后回合数 | `cb_server/init.rs:88-98` |
| `skip_ratio` 默认 | 5 | 落后时每次跳过的回合数 | `cb_server/init.rs:99-105` |
| HTTP / 模拟端口默认 | 1234 / 9999 | `rouille` 静态服务与 WS 模拟连接 | `cb_server/init.rs:59-80`、`cb_browser_ui/src/lib.rs:66-72` |
| Windows 模拟线程栈 | 32 MB | 仅为 Windows 起带自定义栈的线程 | `cb_server/init.rs:121-135` |
| `N_TOP_PROBLEMS` | 5 | 家庭决策只看最缺的 5 种资源 | `cb_simulation/src/economy/households/mod.rs:39` |
| `DECISION_PAUSE` | 200 tick（≈66.7 模拟秒） | 无问题/无合适 deal 时的休眠 | `cb_simulation/src/economy/households/mod.rs:40, 278, 544` |
| `UPDATE_EVERY_N_SECS` | 4 模拟秒 | household `decay` 周期与错峰模数（12 tick） | `economy/households/mod.rs:41, 745-752` |
| `graveness` 阈值 | > 0.1 | 进入 top problems 的最低缺口 | `economy/households/mod.rs:252` |
| `ASSUMED_AVG_SPEED` | 10.0 m/s | 交易行程时间估算 `distance / 10.0` | `economy/market/mod.rs:195, 204` |
| 车长 / 加速度 / 最大减速度 / 最小间距 | 4.0 / 0.4 / 5.0 / 4.0 | IDM 参数 | `transport/microtraffic/intelligent_acceleration.rs:12-17` |
| IDM 加速度指数 / 舒适减速度 | 4.0 / 0.4 | `(v/v0)^4` 与 `s*` 分母 | `intelligent_acceleration.rs:3, 16` |
| 车辆 `max_velocity` | 8.0 m/s | `Trip::location_resolved` 生成的 `LaneCar` 初值 | `transport/pathfinding/trip/mod.rs:141-146` |
| `MICROTRAFFIC_UNREALISTIC_SLOWDOWN` | 6.0 | 交通 `dt` 缩慢系数 | `transport/microtraffic/mod.rs:42-44, 250, 533` |
| `TRAFFIC_LOGIC_THROTTLING` / `PATHFINDING_THROTTLING` | 10 / 10 tick | `Lane` 交通计算与寻路节流模数 | `transport/microtraffic/mod.rs:151-152, 254-255, 286-288` |
| 信号相位单位 | 30 tick（10 模拟秒） | `(ticks / 30) % len` | `transport/microtraffic/mod.rs:258-275`、`intersection_connections.rs:357-371` |
| 变道横向速度上限 | `velocity / 12.0` | `switch_velocity` 钳制 | `transport/microtraffic/mod.rs:623-625` |
| 变道交接阈值 | `position > length`、`switch_position > 1.0` | 车从开/关车道交接 | `mod.rs:410-421, 651-678` |
| 车道宽 / 车道间距 / 中央车道距离 | 3.9 / 3.12 / 3.432 m | `LANE_WIDTH`、`LANE_DISTANCE=0.8×`、`CENTER_LANE_DISTANCE=1.1×` | `cb_simulation/src/dimensions.rs:5-7` |
| 控制点手柄半径 | 1.5 m | `CONTROL_POINT_HANDLE_RADIUS` | `dimensions.rs:3` |
| `LANE_CONNECTION_TOLERANCE` | 0.1 m | 首尾点近似相等阈值 | `dimensions.rs:14`、`transport/construction/mod.rs:179, 200` |
| `MAX_SWITCHING_LANE_DISTANCE` / `MIN_SWITCHING_LANE_LENGTH` / `SWITCHING_LANE_OVERLAP_TOLERANCE` | 1.872 m / 6.0 m / 0.3 m | 变道带投影与最短长度 | `dimensions.rs:15-17` |
| `connect_overlaps` Band 半宽 | 4.5 m | 交叉口重叠检测与冲突区 | `transport/construction/mod.rs:242, 248` |
| 建筑重连搜索半径 | `3.0 × LANE_DISTANCE` ≈ 9.36 m | `try_reconnect_building` 与 `project_with_max_distance(..., 0.5, 3.0*LANE_DISTANCE)` | `transport/construction/mod.rs:492-495` |
| 道路端帽深度 | 15.0 m | 起终点路口区域 | `transport/transport_planning/mod.rs:238` |
| 路口/分区 `AreaEmbedding` 分辨率 | 15.0 m / 30.0 m | 区域求交的空间划分粒度 | `transport_planning/mod.rs:221`、`land_use/zone_planning/mod.rs:146` |
| `ROAD_CAP_DEPTH` 宽度系数 | 0.4× 车道间距（无车道时） | 端帽宽度 | `transport_planning/mod.rs:201-212, 250-255` |
| 路径平滑最大角度 | 0.12 rad / 路口连接 0.6 rad | `to_line_path_with_max_angle` | `transport_planning/mod.rs:178`、`intersection_connections.rs:252-255` |
| 路口直行角阈值 | `FRAC_PI_6`（30°） | 角色分类 | `intersection_connections.rs:28, 37` |
| 车道变换寻路代价 | 左 5.0 / 右 3.0 | `LANE_CHANGE_COST_LEFT/RIGHT` | `transport/pathfinding/road_pathfinding/mod.rs:136-137` |
| `IDEAL_LANDMARK_RADIUS` / `MIN_LANDMARK_INCOMING` / `ROUTING_TIMEOUT_AFTER_CHANGE` | 3 跳 / 3 个前驱 / 15 tick | landmark 路由传播与变更合并 | `transport/pathfinding/mod.rs:350-352` |
| `PROTO_SPATIAL_GRID_CELL_SIZE` | 100.0 m | 规划结果空间网格 | `cb_planning/src/lib.rs:362` |
| 理想地块（宽, 深, 紧凑度） | FamilyHouse (20,30,0.5)；GroceryShop (15,20,0.5)；Bakery/Mill (20,30,0.5)；Field (50,100,0.1)；NeighboringTownConnection (5,5,0.1) | `ideal_lot_shape`，切地判定用 | `land_use/buildings/architecture/mod.rs:20-29` |
| 建筑足迹基准（宽, 深） | FamilyHouse (12,8)；其余 (15,10)；实际 × `rng.gen_range(0.7, 1.3)` | `footprint_dimensions`、`generate_house_footprint` | `architecture/mod.rs:31-36, 499-500` |
| 切地比例窗口 / 递归宽度上限 | 宽深比 ∈ (0.5, 2.0) 接受；宽比 >2.0 时切分；递归上限 `width * 0.66` | `split_for` | `land_use/vacant_lots/mod.rs:114-127, 195, 242` |
| 邻镇生成距离阈值 | 300.0 m | 距原点 >300m 的非路口 lane 参与八分圆邻镇 | `land_use/zone_planning/mod.rs:259-261` |
| `FAMILIES_PER_NEIGHBORING_TOWN` | 5 | 邻镇连接建筑附带的 Dwelling 单元数 | `land_use/buildings/mod.rs:293, 302-310` |
| 建筑重连重试间隔 | 10 模拟分钟（`Duration::from_minutes(10)`） | `Building::spawn` 与 `Sleeper::wake` 自我续约 | `land_use/buildings/mod.rs:82-86, 225-229, 254-258` |
| 植被噪声参数 | `BasicMulti`，octaves=9，persistence=0.98，阈值 0.12 | `NaturalGrowth` 生成 | `environment/vegetation/mod.rs:171-183` |
| 植被网格范围/步长/抖动 | `-50..50` 单元、10 m/格、±10 m 抖动 | 约 1 km×1 km | `vegetation/mod.rs:176-203` |
| 建筑重连/开发/移民节奏 | `IMMIGRATION_PACE = Duration(10)` 秒；`DEVELOPMENT_WAKE` 同 | 移民经理与开发经理每 10 模拟秒唤醒 | `economy/immigration_and_development/mod.rs:98, 177-178, 258-259` |
| 移民权重 | Family 1.0、GroceryShop 0.2、CowFarm 0.3、VegetableFarm 0.26、GrainFarm 0.2、Mill 0.2、Bakery 0.2 | 归一化后按 `seed(instant).gen_range(0, total)` 抽类型 | `immigration_and_development/mod.rs:104-149` |
| 植物渲染实例容量 / 车辆实例容量 | `prototypes Vec::with_capacity(100_000)` / `car_instances Vec::with_capacity(600_000)` | 预分配提示 | `environment/vegetation/mod.rs:110`、`cb_browser_ui/src/transport_browser/mod.rs:64` |
| `MeshGrouper` 分组大小 | 2000 个原型/组 | 预览与车道网格增量重建 | `cb_browser_ui/src/planning_browser/mod.rs:228-239`、`transport_browser/mod.rs:51-53` |
| 日志增量拉取上限 | 500 条 | `get_after(last_log_entry, 500, ...)` | `cb_browser_ui/src/debug/mod.rs:127-135`、`cb_util/src/log/mod.rs:69-89` |
| 配置防抖 | notify 1 秒 | `notify::watcher(tx, Duration::from_secs(1))` | `cb_util/src/config_manager/mod.rs:126` |
| 网络类型 ID 映射 | 启动时导出到 JS | `window.cbTypeIdMapping` | `cb_browser_ui/src/lib.rs:84-86` |
| 固定工具链 | Rust `nightly-2020-03-10`、`cargo-web 0.6.24` | `repo_scripts/tooling.js:4-6` | 同左 |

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

- **经济决策链断点与配方笔误（精读发现）**：`Bakery`、`CowFarm`、`GrainFarm`、`Mill`、`VegetableFarm` 五个生产型 kind 的 `impl EvaluationRequester` 为空函数体（`bakery/mod.rs:152-155`、`cow_farm/mod.rs:162-165`、`grain_farm/mod.rs:130-133`、`mill/mod.rs:139-142`、`vegetable_farm/mod.rs:130-133`），它们被 `find_new_task_for` 置为 `DecisionState::Choosing` 后不会处理任何 `on_result`，无法完成 `choose_deal`；`Bakery::decay` 中 `Flour`、`DairyGoods` 也是 `+=`（`bakery/mod.rs:101-116`），原材料只增不减，明显是占位/笔误。触发条件：当这些 kind 的 `top_problems` 非空（如 Mill 库存 Grain 耗尽、Bakery 缺 Flour）时会发起市场搜索，但永远等不到结果聚合，`decision_state` 停在 `Choosing`。迁移时必须让 `EvaluationRequester` 委托给 `Household::update_results`（参照 `family/mod.rs:73-90`）或重构默认实现。
- **`AsyncCounter` 无超时**：`is_done()` 仅判 `target == Some(count)`（`cb_util/src/async_counter.rs:30-32`），若某个被查询的 offer 家庭在响应过程中被销毁或从不回调，`find_new_task_for` 设置的 `DecisionState::Choosing` 不会被清除（`households/mod.rs:347-425`），该家庭将不再决策 `[推断]`。触发条件：家庭销毁与市场搜索并发、或新增未转发回调的 requester（见上一条）。
- **`Mill` 等 kind 的 `Sleeper` 与 `Temporal` 重复实现**：每个 kind 各自复制 `UPDATE_EVERY_N_SECS = 4` 与 `(ticks + instance_id) % 12 == 0` 的 `Temporal::tick`（如 `grocery_shop/mod.rs:177-185`、`mill/mod.rs:122-130`），而 `Household::on_tick` 已有通用版本（`households/mod.rs:745-752`）；新增 kind 容易漏写或写出不一致的节流周期。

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

> 本章关键锚点：`cb_simulation/src/transport/transport_planning/smooth_path.rs:1-60`（路径平滑仅读前 60 行）、`cb_simulation/src/land_use/buildings/architecture/language.rs:489-492`（`major_axis_angle_rel_to_road` 未实现）、`cb_simulation/src/economy/households/household_kinds/bakery/mod.rs:101-116`（原料为 `+=`）、`cb_server/init.rs:142-193`（panic hook 存档告警）。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`cb_server/main.rs:17 fn main` → `init::match_cmd_line_args(VERSION)` 解析 CLI 与网络参数（`cb_server/init.rs:38-119`）→ `init::print_start_message` → 注册 `ctrlc` 置 `running=false` → `std::thread::spawn(start_browser_ui_server)` 起 HTTP 静态服务线程（`main.rs:22-34`）→ 主线程进入 `ensure_crossplatform_proper_thread`（Windows 下新建 32MB 栈线程并 `join`，`init.rs:121-135`）→ 检查/创建 `city_folder/__cb_version.txt`（`main.rs:37-49`）→ `ActorSystem::new_mmap_persisted(Networking::new(0, [bind_sim, "ws-client"], ...), &city_folder, Tuning::default())`（`main.rs:51-61`）→ `init::set_error_hook()` → `cb_simulation::setup_common(&mut system)` 依次调用 `cb_time::actors::setup`、`log::setup`、`plan_manager::setup::<CBPlanningLogic>`、`cb_planning::construction::setup::<CBPrototypeKind>`、`transport::setup`、`economy::setup`、`land_use::setup`、`environment::setup`（`cb_simulation/src/lib.rs:33-46`）→ `system.networking_connect()` → 有新存档时 `spawn_for_server(world)` 依次 `log::spawn`、`cb_time::actors::spawn`（返回 `TimeID`）、`plan_manager::spawn`、`cb_planning::construction::spawn`、`land_use::spawn`（`buildings::spawn`→`architecture::spawn` 创建 `ConfigManager` 与监视 `modding/architecture_rules.yaml` 的 `ConfigFileWatcher`）、`transport::spawn`（`pathfinding::spawn`→`trip::spawn` 创建 `TripCreator`）、`economy::spawn`（`market::spawn`、`households::spawn`→`tasks::spawn` 创建 `TaskEndScheduler`、`immigration_and_development::spawn` 创建 `DevelopmentManager` 与 `ImmigrationManager`）、`environment::vegetation::spawn(plan_manager)`（提交 `NaturalGrowth` 人工项目）（`cb_simulation/src/lib.rs:48-58`；`land_use/buildings/architecture/mod.rs:542-550`；`economy/mod.rs:17-21`；`economy/immigration_and_development/mod.rs:305-308`；`transport/mod.rs:20-22`；`transport/pathfinding/trip/mod.rs:315-317`）→ `system.process_all_messages()`（`main.rs:79`）→ 进入 `while running` 主循环（`main.rs:84-107`）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
主循环每帧：`frame_counter.start_frame()` → `process_all_messages()`（排空上一轮网络/内部消息）→ 若 `skip_turns == 0`：`time.progress(world)`（`Time` Actor 消息，被处理时对 `TemporalID::global_broadcast(world).tick(dt, current_instant, world)` 广播，随后弹出到期 `SleeperID` 并 `wake`，最后 `current_instant += Ticks(1)`，`cb_time/src/actors/mod.rs:35-56`）→ `process_all_messages()`（执行全部 Temporal/Sleeper 产生的消息）→ `networking_send_and_receive()` → `process_all_messages()` → `networking_finish_turn()` 并可能设置 `skip_turns`（`cb_server/main.rs:84-104`）。依赖关系：`Time` 先于所有 `Temporal` 提供 `current_instant`；`Household` 决策依赖 `Market` 与各 offer 的 `evaluate`（异步往返，下一 tick 或后续消息中聚合）；`Household` 的 `Trip` 由 `TripCreator` 或 `start_trip` 创建，`Trip` 依赖于起点 `Lane` 的 `pathfinding.routes` 与 `Location`；`Lane` 交通依赖 `connectivity.interactions` 与邻居周期推送的 `obstacles`；`Construction` 依赖 `PlanManager::implement` 灌入动作组与原型；`Building`/`VacantLot` 依赖 `PlanManager` 的 `calculate_result` 原型构建。由于所有跨 Actor 修改都是异步消息，仓内没有显式的全局系统顺序表（顺序由消息产生与队列顺序隐式决定，`[推断]` 取决于 kay 内部实现）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新增**建筑风格**：在 `land_use/buildings/mod.rs:40-48` 的 `BuildingStyle` 加枚举项 → `can_appear_in` 加可用分区（50-60）→ `units_for_style` 定义单元（295-313）→ `architecture/mod.rs:20-36` 的 `ideal_lot_shape`/`footprint_dimensions` → `architecture/mod.rs:99-360` 的 `build_building` 分支（或改为读取 YAML 的 `BuildingRule`）→ `economy/immigration_and_development/mod.rs:53-64` 的 `building_style_for` 与 `40-51` 的 `unit_type_for` 接上移民流程 → `materials_and_props.rs:1-55` 若有新材料/道具 → 在 `modding/architecture_rules.yaml` 写 `Building/Corpus/Lot/...` 规则（热重载生效，无需重启）。
- 新增 **household/企业 kind**：新建 `economy/households/household_kinds/<kind>/mod.rs`，实现 `Household`（含 `is_shared`/`supplier_shared`/`importance`/`interesting_resources`/`decay`/`on_destroy`/名字）以及 `EvaluationRequester`（必须转发 `update_results`，否则决策链断，见 §5.3）、`Temporal`、`Sleeper`、`TripListener`、`RoughLocation`（`SameAs(self.site())`），提供 `move_into(id, building_id, time, world)` 并 `time.wake_up_in(Ticks(0), id.into(), world)`，写 `setup(system)` 调 `system.register::<X>()` + `auto_setup(system)`（见 `family/mod.rs:236-239`），在 `household_kinds/mod.rs` 导出、在 `economy/households/mod.rs:1053-1065 setup` 里调用其 `setup`、在 `economy/immigration_and_development/mod.rs:28-38` 的 `HouseholdTypeToSpawn` 加项并在 `unit_type_for`/`building_style_for`/权重抽样/`on_unit_offer` 的 `match` 四处接线。
- 新增**资源/物品**：`economy/resources.rs:1-20` 的 `Resource` 加项并在 `description` 补文案；在相关 kind 的 `importance`、`interesting_resources`、`Offer`/`Deal` 与 `decay` 中使用；`ResourceMap` 依赖枚举排序，新枚举项插入位置会改变排序但二分查找按 `Ord` 自动工作（`resources.rs:74-128`）。
- 新增**手势/原型类型**：在 `cb_simulation/src/planning/mod.rs:33-48` 的 `CBGestureIntent` 与 `CBPrototypeKind` 加变体，实现其 `construct`/`morphable_from`，写一个 `calculate_prototypes(history, current_result) -> Result<Vec<Prototype<CBPrototypeKind>>, AreaError>` 纯函数并在 `planning_step_functions()`（19-25 行）登记顺序；原型对应的 Actor 实现 `Constructable<CBPrototypeKind>`；如需下行渲染，定义/实现一个 `XxxUI` trait 并在 `cb_browser_ui` 的 `Browser*UI` 中消费。
- 新增**事件/消息**：在 Actor 结构体的 `impl` 中加 `pub fn` 即可，`kay_codegen` 在 `build.rs` 自动生成 `MSG_*` 与 handler；trait 方法则加在 trait 上并确保所有 implementor 通过 `register_implementor` 注册。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以 `Family` 成员为例：`Sleeper::wake(current_instant)`（由 `Time` 的 `sleepers` 定时唤醒，`cb_time/src/actors/mod.rs:42-53`）→ `update_core` 仅当 `decision_state == None` 时收集 `IdleAt(loc)` 成员，`seed((ticks, self.id()))` 随机选一人 → `find_new_task_for`：`top_problems` 以 `graveness = -amount * importance(resource, time)` 取 >0.1 的前 5 项 → 对每项用惯用 offer（`used_offers`/`member_used_offers`）`evaluate` 或 `Market::search` → 进入 `DecisionState::Choosing(member, instant, problems, entries)`（`economy/households/mod.rs:219-345, 347-425`）→ 卖方 `evaluate`/`TripCostEstimator` 返回 `EvaluatedSearchResult` → `update_results` 过滤营业中的 deal 并按 `Σ(delta_r × graveness_r) / deal.duration.as_seconds()` 更新最优 → `AsyncCounter.is_done()` 全部到齐后 `choose_deal`：写入 `member_tasks[member] = Task{goal: Some((resource, offer)), duration, state: GettingReadyAt}`，`started_using` 锁名额，`request_receive_deal` 让卖方 `provide_deal` 立即扣库存、买方 `receive_deal` 加库存，`start_trip`→`TripID::spawn`，`decision_state = WaitingForTrip(member)` → `TripCreator`/`on_trip_created` 置 `InTrip(trip)` 并 `wake_up_in(DECISION_PAUSE)` 让后续决策等待 → `Trip` 解析起终点、起点 lane `add_car`、沿 `next_hop_interaction`（由 `routes` 的 `outgoing_idx` 索引）换道/过路口/到达 → `Trip::finish` 回调 `TripListener::trip_result` → `on_trip_result`：成功则 `start_task`（`TaskEndScheduler.schedule(start + duration, ...)`、`offer.started_actively_using`、状态 `StartedAt`），失败则 `request_receive_undo_deal` 反向转账并 `stop_task` → 到期 `TaskEndScheduler` pop 并 `household.task_succeeded(member)` → `stop_task` 置 `IdleAt(location)` 并 `wake_up_in(Ticks(0), self.id_as())` 立即重新决策（`economy/households/mod.rs:91-123, 458-574, 587-743`；`tasks/mod.rs:51-89`）。感知上的"缺口"来自每 4 模拟秒一次的 `decay` 对 `Satiety/Wakefulness` 等资源的线性消耗（`family/mod.rs:169-207`）。

**(5) 实体如何存储、索引、查找、销毁？**
存储：每个实体类型是独立 Actor 结构体（`Lane`、`SwitchLane`、`Building`、`VacantLot`、`Plant`、各类 `Household`、`Trip`），由 kay `World` 持有并可通过 `RawID` 寻址；`ActorSystem::new_mmap_persisted` 将其放入 mmap 持久化区域（`cb_server/main.rs:51-61`）。子实体不独立成 Actor：车辆是 `Lane.microtraffic.cars: CVec<LaneCar>` 的值（`microtraffic/mod.rs:19-27, 79-86`），建筑单元是 `Building.units: CVec<Unit>`（`buildings/mod.rs:24-25, 63-72`），家庭成员是 `HouseholdCore` 数组下标（`households/mod.rs:18-29, 1008-1017`）。索引：规划结果有 `PrototypesSpatialGrid{ cells: CHashMap<(i32,i32), PrototypesSpatialCell{content_hash, members: CVec<PrototypeID>}}` 以 100m 单元索引原型（`cb_planning/src/lib.rs:356-373`）；市场按资源以 `CDict<Resource, CVec<OfferID>>` 索引报价（`market/mod.rs:41-45`）；车道图以 `connectivity.interactions` 邻接表与 `pathfinding.routes: CHashMap<Location, StoredRoutingEntry>` 索引目的地（`pathfinding/mod.rs:273-284`）；日志是 `CVec<Entry>` + 单一 `CString` 偏移池（`log/mod.rs:21-26`）。没有通用空间索引用于邻近实体查询；`AreaEmbedding` 只在规划推导期间临时使用。查找：句柄调用即 `world.send(self.as_raw(), MSG_...)`；单例用 `MarketID::global_first(world)`/`LogID::local_first(world)`，集合广播用 `XxxID::global_broadcast(world)`。销毁：`Fate::Die` 返回给 kay 释放实例（如 `Trip::finish`、`Lane::finalize`、`Plant::destruct`、`Construction` 的 `destruct` 回调链），拆除车道用 `disconnects_remaining` 计数等待对端 `on_confirm_disconnect` 归零后 `Fate::Die`（`transport/construction/mod.rs:390-445`），建筑等待全部 household `destroy` 后 `finally_destroy`（`buildings/mod.rs:159-168, 192-204`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路：分布式 landmark 路由表，无中心 A*。每条 `Lane` Actor 持 `routes: CHashMap<Location, StoredRoutingEntry{outgoing_idx: u8, distance: f32, distance_hops: u8, learned_from: LinkID}>`，通过 `Link::pathfinding_tick` 每 10 tick（错峰）向上游 `predecessors` 传播变化、向下游 `successors` 查询，`on_routes` 只接受更短距离且满足 `destination.is_landmark() || hops <= 3 || 同 landmark` 的条目（`pathfinding/mod.rs:99-171, 350-352`）；`query_routes` 把整张路由表（加上连接代价与自身作为路标一项）发给请求者，意味着一次查询的消息大小与该 lane 知道的 landmark 数成正比 `[推断]`。`Location = (landmark: LinkID, link: LinkID)`，查询时先精确匹配再退化到 `landmark_destination()`（`pathfinding/mod.rs:243-256, 286-325`）。车辆行驶时每到一个路口/交互末端用 `StoredRoutingEntry.outgoing_idx` 直接索引 `connectivity.interactions`，O(1) 选下一跳（`microtraffic/mod.rs:178-194, 394-429`）；若 `next_hop_interaction` 是 `Switch` 则在 `via` 变道带中横向移动并交接（`microtraffic/mod.rs:405-438, 468-528`）。`TripCostEstimator` 仅需起点 lane 的 `get_distance_to(dest)`（一次往返消息）。缓存：路由表是每 lane 的持久缓存，拓扑变化时 `on_connect` 设 15 tick 的 `routing_timeout` 合并重算、`on_disconnect` 清空并向上游传播 `tell_to_forget_next_tick`（`pathfinding/mod.rs:25-35, 173-188`）；拆除/改线会通过 `after_route_forgotten` 中止受影响的 `Trip`（`road_pathfinding/mod.rs:92-115`）。空间查询目前只用于规划推导（`AreaEmbedding`、`Band`、`project_with_max_distance`、`line.project`）与建筑重连（对全部非路口 lane 广播 `try_reconnect_building` 再各自做几何投影，`transport/construction/mod.rs:249-253, 470-507`），没有 R-tree/哈希网格等运行时空间索引。

**(7) 世界如何生成、随机性/种子如何管理？**
世界初始化：无地形/地图生成，仅有 `spawn_for_server` 建立的根 Actor 与 `vegetation::spawn` 提交的 `NaturalGrowth` 项目（`environment/vegetation/mod.rs:255-265`）。自然植被由 `BasicMulti`（种子取 `gesture_id.0.as_fields().0`，octaves 9，persistence 0.98，阈值 0.12，100×100 个 10m 单元）加坐标抖动和按单元 `seed((x,y)).choose(VEGETATION_TYPES)` 生成，再用 `add_winding_numbers_batching` 避开建筑/道路（`vegetation/mod.rs:105-247`）。随机性管理：`cb_util::random::seed(x)` 把任意 `Hash` 值（元组、ID、枚举）经 `FnvHasher` 得到 `FnvRng`，链式 `next_u64`（`cb_util/src/random.rs:8-40`）。确定性来源包括 `PrototypeID::from_influences`、建筑规则 `Variable/Choice` 的 `seed((lot.original_lot_id, ident))`、房屋足迹 `seed(lot.original_lot_id)`、家庭个性 `seed((id, i))`、家庭决策选人 `seed((ticks, id))`、移民抽类型 `seed(current_instant)`、`TripCreator` 洗牌（此处却用 `thread_rng().shuffle`，`trip/mod.rs:222`）、`uuid()` 用 `thread_rng` 生成 `GestureID`/`StepID`/`ProjectID`（`random.rs:42-44`）。E 部分列出的常量与 §9.2 说明了哪些是确定、哪些是线程随机。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
`ActorSystem::new_mmap_persisted(..., &city_folder, Tuning::default())` 由 kay 将 `World` 中实现 `Compact` 的状态持久化到 `city_folder`（`cb_server/main.rs:51-61`）；启动时按 `city_folder/__cb_version.txt` 是否存在判断读档或新建，版本字符串不同仅打印 `POTENTIALLY INCOMPATIBLE SAVEGAME!` 仍继续加载（`main.rs:37-49`）；读档路径取 `cb_time::actors::TimeID::global_first(world)` 找回已存在的 `Time` Actor，新建路径才 `spawn_for_server` 返回 `TimeID`（`main.rs:69-73`）。覆盖状态：所有服务端 Actor（`Time`、`PlanManager`、`Construction`、`Lane`/`SwitchLane`、`Building`、`VacantLot`、`Plant`、各 household、`Market`、`ImmigrationManager`/`DevelopmentManager`、`Log`、`ConfigManager`）的 `Compact` 字段；不覆盖：所有 `kay::External<T>`（`ConfigFileWatcher` 的 notify watcher、`Browser*UI` 的非持久化渲染状态，`cb_util/src/config_manager/mod.rs:83`、`cb_browser_ui/src/planning_browser/mod.rs:140`）。一致性：仓内没有事务/校验/迁移代码，唯一"一致性"保障是 kay 持久化机制本身与 `main.rs:75-76` 的"可随时停止，存档应无碍"提示；panic hook 则警告 "THIS CRASH PROBABLY CORRUPTED YOUR SAVEGAME :("（`cb_server/init.rs:177`），`[推断]` 正常退出与异常崩溃的落盘完整度可能不同。无版本迁移函数、无存档 schema 定义在仓内。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
按仓内证据，瓶颈与对策依次是：① **单线程事件循环**（`cb_server/main.rs:36-108` 全部模拟在单回调内，仓内无并行运行时），作者用"按实例取模错峰"（车道 `% 10`，`microtraffic/mod.rs:254-255, 286-288`；家庭 `% 12`，`households/mod.rs:745-752`）、`Time.sleepers` 定时器有序表（`cb_time/src/actors/mod.rs:58-67`）、`TaskEndScheduler` 有序表（`tasks/mod.rs:51-89`）减少每 tick 工作量。② **车辆数与车道内线性/平方扫描**：`add_car` 线性找插入点、`SwitchLane` 每车 `find` 下一辆、`obstacles` 每 tick `sort_by_key`，代码多处 TODO "optimize using BinaryHeap?"（`microtraffic/mod.rs:202-212, 293-296, 494-497, 541-557`）。③ **规划重算全量且拖动时反复失效**：`set_intent` 每次 `invalidate(project_id)`（`plan_manager/interaction/mod.rs:202`），TODO 询问能否局部更新（`200-201`）；作者用 `PrototypesSpatialGrid` 100m 哈希单元做 diff、`MeshGrouper(2000)` 增量重建网格、`PlanHistoryUpdate`/`PlanResultUpdate` 增量下发来缓解。④ **跨车道障碍物与寻路**：障碍物只在 10-tick 相位推给 `direct_partner`（`microtraffic/mod.rs:444-464`）、寻路按 10-tick 错峰（`286-290`）、landmark 路由表限 3 跳（`pathfinding/mod.rs:350`）。⑤ **渲染端每帧全量拉车**：`BrowserTransportUI::on_frame` 对全部车道请求 `get_car_info` 并展平进 React（`transport_browser/mod.rs:59-97`），仅靠 `Vec::with_capacity(600_000)` 与实例化渲染（`michelangelo::Instance`）硬扛；`BrowserVegetationUI` 仅在植被变化或颜色变化时重建实例（`vegetation_browser/mod.rs:153-311`）。⑥ **线程不安全的全局缓存**：`static mut MEMOIZED_BANDS_OUTLINES`（已注释使用但清理仍在）、`OCC_VEG_CELLS`、浏览器 `static mut SYSTEM`，是并行化的直接障碍（`transport/construction/mod.rs:131-132, 416-420`；`vegetation/mod.rs:103, 170-195`；`cb_browser_ui/src/lib.rs:37-38`）。仓内没有 benchmark/实测数字。

**(10) 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？**
- **直接改世界（上帝权力）**：走 `PlanManager::implement_artificial_project(project: &Project<GI>, based_on: &CVec<PrototypeID>, world)`，它把外部构造的项目当作普通 `Project` 并入 `master_plan` 并触发标准 `calculate_result`→`actions_to`→`Construction` 流程，同时校验 `based_on` 原型仍存在（`cb_planning/src/plan_manager/mod.rs:109-130`）；现有先例是 `vegetation::spawn`（`environment/vegetation/mod.rs:255-265`）与 `DevelopmentManager::on_suggested_lot`（`economy/immigration_and_development/mod.rs:263-290`）。例如批量删除/替换可构造一个只含 `BuildingIntent`/`ZoneIntent` 的 `Plan` 项目调用它。
- **新增一次性世界事件（灾害/奖励）**：新增一个 Actor，实现 `Temporal`/`Sleeper`，在 `cb_simulation/src/lib.rs:33-46` 的 `setup_common` 列表里加入它的 `setup`，在 `spawn_for_server` 里 `spawn`；通过已有 ID 句柄向 `LaneID::global_broadcast`（`manually_spawn_car_add_lane` 见 `transport/pathfinding/trip/mod.rs:240-249` 与 `cb_browser_ui/src/debug/mod.rs:62-69`）、`BuildingID::global_broadcast`（`remove_household`/`destroy`）、`VacantLotID::global_broadcast`、`MarketID::global_first`（`register`/`withdraw`）发消息即可，无需改既有系统内部。
- **新增调试/玩法命令入口**：在 `cb_browser_ui/src/debug/mod.rs`（或任一 `*_browser/mod.rs`）加 `#[js_export] pub fn`，通过 `js!` 读 React state 参数并调 `global_first`/`global_broadcast`；TS 侧在 `Debug.js`/`MainUIModes` 加按钮（已有 `plan_grid`、`spawn_cars`、`get_newest_log_messages` 范例，`debug/mod.rs:13-69, 118-136`）。
- **UI 侧新视图**：仿照 `Browser*UI` 模式：定义 UI trait（如 `TransportUI`）→ 模拟侧在状态变化处 `XxxUIID::global_broadcast(world).on_...` → 浏览器 crate 注册实现并 `spawn`（`cb_browser_ui/src/lib.rs:74-96`）、实现 `FrameListener` 每帧拉数据、用 `js!` 写入 React 新 state 分片。
- **新造物/新分类**：若属于既有 `Gesture` 体系的，按 (3) 加 `CBGestureIntent`/`CBPrototypeKind` 变体与 step fn 是本仓库最"正统"的最小侵入路径；若要与既有存档/网络兼容，避免修改 `Compact` 容器的既有字段顺序/类型（仓内无迁移）。

**自测结论**：Citybound 的扩展点设计（`impl` 加 `pub fn` 即自动生成消息、`global_broadcast` 面向 trait、`implement_artificial_project` 统一走规划管线、YAML 规则热重载）是它最值得复用的部分；其"未完成/不可扩展"集中在单线程事件循环、硬编码 kind 工厂与无迁移的持久化格式。
