# 19-citybound 精炼摘要

- 项目：Citybound | 来源：https://github.com/citybound/citybound | commit：`817de551d2bc96c90d0b7c74af4872454f42b44c`（2020-11-20，单快照） | 许可证：AGPL-3.0
- 技术栈：Rust（nightly-2020-03-10，服务端 bin + 浏览器 wasm32 cdylib via cargo-web 0.6.24）+ React 16/TS/antd/Monet(WebGL)；核心库 kay 0.5.1（Actor 运行时/网络/持久化）、kay_codegen 0.3.10、compact 0.2.16、descartes 0.1.20、michelangelo 0.2.5 | 规模：212 文件 / Rust 22,004 行（含 44 个生成 `kay_auto.rs` 6,378 行，手写约 15,626 行）+ 前端 TS/JS 2,958 行；6 个 crate
- 架构范式：纯 Actor 事件驱动（单线程事件循环）+ 声明式规划的纯函数推导/差分 + YAML 规则数据驱动；无 ECS、无并行模拟线程
- 一句话定位：服务端权威的微观城市模拟——手势规划道路/分区/建筑，车道/建筑/家庭/出行各自是 Actor，家庭按需求在市场找报价并开车采购，程序化建筑由规则树生成
- 成熟度：实验/半成品（依据：最后提交 2020-11；CONTRIBUTING 自述 master 可能坏；多处 `unreachable!()`/空实现/被注释模块；无地形、无财政、5 种生产 kind 决策链断开）

## 五大精华
1. **声明式规划差分管线**：`Gesture→Plan→PlanHistory→Project` 经纯函数 `PlanningLogic::calculate_result` 推导为 `PlanResult`，用内容哈希 `PrototypeID::from_influences` 做身份，`PrototypesSpatialGrid`（100m 单元内容哈希）做 diff，`actions_to` 输出 `[Destruct, Morph, Construct]` 动作组，`Construction` 每 tick 只领一组（`cb_planning/src/lib.rs:489-568, 632-643, 753-777`；`cb_planning/src/construction/mod.rs:136-160`）。
2. **KnownState 增量同步 + 同构 WASM UI Actor**：服务端节点 0（mmap 持久化）与浏览器节点 1 注册同一套 `cb_simulation`；模拟侧经 `XxxUIID::global_broadcast` 发语义事件，浏览器 `Browser*UI` 用 `build_building`/`lane_mesh` 本地生成几何并 `js!` 写 React；预览带 `KnownProjectState/KnownPlanResultState` 拉最小增量（`cb_browser_ui/src/lib.rs:66-160`；`cb_planning/src/lib.rs:146-228`；`cb_simulation/src/land_use/ui/mod.rs:7-26`）。
3. **车道 Actor 聚合车辆数组**：车是 `Lane.microtraffic.cars: CVec<LaneCar>` 值（唯一身份 `TripID`），IDM 跟驰（`a=0.4·[1-(v/v0)^4-(s*/s)^2]` 钳制到 −5），按 `ticks%10==instance_id%10` 错峰，跨车道只推障碍物并消息交接；`MICROTRAFFIC_UNREALISTIC_SLOWDOWN=6.0`（`cb_simulation/src/transport/microtraffic/mod.rs:19-105, 248-465, 743-799`；`intelligent_acceleration.rs:5-35`）。
4. **分布式 landmark 路由 + Trip 生命周期 Actor**：每条 `Lane` 实现 `Link`，非路口车道（入度≥3）自任 landmark，3 跳内传播路由、15 tick 合并拓扑变更、`forget_routes` 反向传播；`Trip` 解析起终点→起点 lane `add_car`（限速 8.0）→到达/失败回调 `TripListener` 后 `Fate::Die`（`cb_simulation/src/transport/pathfinding/mod.rs:13-265, 350-352`；`pathfinding/trip/mod.rs:16-105`）。
5. **Household 通用代理 + 极简市场**：`trait Household` 默认方法实现 `graveness=-amount*importance` → top5 缺口 → `Market::search` 扇出 `evaluate` → `TripCostEstimator`（10 m/s 折算行程并前移营业时间）→ `deal_usefulness=Σ(delta·graveness)/duration` → `AsyncCounter` 汇聚 → `choose_deal`→`Trip`→`TaskEndScheduler`；8 种 kind 写入固定报价与配方（`cb_simulation/src/economy/households/mod.rs:50-64, 219-555, 587-752`；`market/mod.rs:10-233`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **内容哈希原型 ID + 纯函数推导 + 差分动作组**：预览/撤销/同步/施工共享一套语义（`cb_planning/src/lib.rs:489-568, 632-643`）
- [Must] **容器内值数组 + 按实例错峰 + 边界消息**：海量个体不逐 Actor 化（`cb_simulation/src/transport/microtraffic/mod.rs:19-27, 254-255`；`cb_time/src/actors/mod.rs:35-67`）
- [Must] **服务端权威 + 语义下行 + 客户端程序化几何**：`XxxUIID::global_broadcast` + `Known*State` 增量（`cb_simulation/src/transport/ui/mod.rs:151-186`；`cb_browser_ui/src/planning_browser/mod.rs:245-360`）
- [Should] **YAML 规则树 + (lot_seed, ident) 随机 + notify 热重载广播**（`cb_simulation/src/land_use/buildings/architecture/language.rs:13-78`；`cb_util/src/config_manager/mod.rs:102-164`）
- [Should] **有序定时器表 + 任务结束调度器**：`Time.sleepers` / `TaskEndScheduler` 二分插入、到期 pop（`cb_time/src/actors/mod.rs:58-67`；`cb_simulation/src/economy/households/tasks/mod.rs:51-89`）

## 避坑与不要照抄 Top 3
1. **单线程 + `static mut` + 每车道/每出行一个 Actor**：`cb_server/main.rs:36-108` 全模拟在单回调；`MEMOIZED_BANDS_OUTLINES` 注 "not thread safe"（`transport/construction/mod.rs:131-132`）；`OCC_VEG_CELLS`（`environment/vegetation/mod.rs:103`）；`static mut SYSTEM`（`cb_browser_ui/src/lib.rs:37-38`）。不可直接扩成百万个体并行；且 `global_broadcast` 全量广播无空间过滤。
2. **半成品决策链与配方笔误**：`Bakery/CowFarm/GrainFarm/Mill/VegetableFarm` 的 `EvaluationRequester` 全为空函数体（`mill/mod.rs:139-142` 等），发起市场搜索后停在 `Choosing`；`Bakery::decay` 的 Flour/Dairy 为 `+=`（`bakery/mod.rs:101-116`）；`AsyncCounter` 无超时（`cb_util/src/async_counter.rs:30-32`）；超卖回滚 hack 与竞态 TODO（`households/mod.rs:837-872, 944-950`）。
3. **不确定性混入与性能陷阱**：`uuid()`/`TripCreator` 用 `thread_rng`（`cb_util/src/random.rs:42-44`；`trip/mod.rs:222`）破坏跨会话内容 ID；`add_car` 线性插入、`SwitchLane` O(n²) 查找、obstacles 每 tick sort（`microtraffic/mod.rs:202-212, 554-557`）；车辆渲染每帧全量拉取（`transport_browser/mod.rs:59-97`）；拖动时预览全量重算（`interaction/mod.rs:200-201`）。

## 独特亮点（其他项目没有的）
- 用"内容哈希原型"让编辑推导结果可集合化 diff，并同时驱动预览、撤销、增量同步与施工；
- 模拟侧只广播语义（`Lot`+`BuildingStyle`+住户 ID），客户端用共享规则树现场生成整栋建筑网格；YAML 热重载后全客户端即时重生成；
- 浏览器 WASM 不是渲染壳，而是 kay 节点上的一等 Actor，可直接对 `global_first` 单例发命令并与服务端 UI trait 互通；
- 路口的"几何求交 → 车道角色（直/内/外/掉头）→ biarc 连接车道 → 奇偶相位贪心配时"一次推导成静态 `timings`。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 世界编辑/神谕/剧本统一走"可 diff 的声明式计划"，微观演化走 ECS/分块循环；两者以命令/事件衔接。
- 百万个体用"容器内 SoA 数组 + 相位错峰 + 定时器最小堆"，不要一实体一 Actor/一线程一锁。
- 内容寻址 ID + KnownState 增量是存档 diff、回放校验、多人同步的公共底座；随机必须可寻址 `(entity_id, var_name)`。
- 模拟只发语义、渲染本地程序化生成；配置/规则 YAML + 热重载 + 广播可显著提升内容迭代速度。
- 网络/倍速必须加帧预算与超时（Citybound 的 `speed` 是单帧线性放大、`AsyncCounter` 无超时）。

## 局限与未验证项
- kay/compact/descartes/michelangelo 源码不在仓库，网络路由、mmap 持久化格式、内存布局均为使用侧归纳；未构建/运行任何代码。
- `.git` 仅 1 个快照提交，无演进历史；前端 2,958 行 TS/JS 仅抽样；`smooth_path.rs` 仅读前 60 行；`kay_auto.rs` 44 个只精读 6 个范本。
- `CorpusRule` 楼层索引 `ratio=n_floors/f` 疑似笔误、`major_axis_angle_rel_to_road` 未实现、多客户端协作无冲突合并，均为静态推断/待验证。
- 详细证据、字段表、参数表、公式、调用链见 `APPENDIX.md`，逐文件台账见 `READING_LOG.md`，精华卡见 `ESSENCE.md`，笔记见 `notes/`。

## 关键源码路径
- `cb_server/main.rs:51-107` — mmap 持久化 ActorSystem 与主循环
- `cb_planning/src/lib.rs:489-568, 632-643, 753-777` — 差分动作组、内容哈希 ID、规划管线
- `cb_planning/src/construction/mod.rs:70-160` — 分阶段施工
- `cb_planning/src/plan_manager/interaction/mod.rs:40-218` — 预览缓存与增量同步
- `cb_time/src/actors/mod.rs:17-67` — Time/定时器/倍速 tick
- `cb_simulation/src/transport/microtraffic/mod.rs:19-105, 248-465, 743-799` — 车道聚合与 IDM
- `cb_simulation/src/transport/pathfinding/mod.rs:13-265, 350-352` — landmark 路由
- `cb_simulation/src/transport/transport_planning/mod.rs:164-568` 与 `intersection_connections.rs:10-372` — 道路/路口/相位推导
- `cb_simulation/src/economy/households/mod.rs:219-752` — 家庭决策链
- `cb_simulation/src/economy/market/mod.rs:10-233` — 市场与行程估价
- `cb_simulation/src/land_use/vacant_lots/mod.rs:69-257` — 几何切地
- `cb_simulation/src/land_use/buildings/architecture/language.rs:13-78, 247-733` — 程序化建筑规则
- `cb_browser_ui/src/lib.rs:40-160` 与 `src/transport_browser/mod.rs:59-97` — WASM 节点与渲染数据
- `modding/architecture_rules.yaml` — 数据驱动规则样例

## 置信度与推荐精读指数
- 置信度：高（结构/字段/常量/公式/行号直接来自源码；外部 crate 内部机制为中） | 精读指数：★★★★☆（4/5，规划-差分与 Actor/WASM 分层设计极具借鉴价值，但项目未完成且无并行能力） | 原文报告：`reports/19-citybound/REPORT.md`（约 18,000+ 中文字符）
