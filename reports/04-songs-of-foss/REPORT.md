# 04-songs-of-foss 深度调研报告：Songs of the Eons (v0.3 FOSS / SongsOfFOSS)

> 本文所有路径均相对仓库根 `repos/04-songs-of-foss/`；行号以本地克隆 commit `4c9f23e` 为准。推断性结论以 `[推断]` / `[归纳]` 标注，仓库自述（README / 注释）以 `[自述]` 标注。核心目标：为自研 WorldBox-like 的“百万格行星环境模拟”提取可迁移的算法、参数、管线顺序与工程取舍。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：Songs of the Eons（FOSS 版，README 首行自称 “Songs of GPL”） / https://github.com/Calandiel/SongsOfFOSS / `repos/04-songs-of-foss`。
- commit：`4c9f23e2568ca2f17892afa2c57b90fff11cd661`，时间 `2025-02-08T15:14:47+01:00`，提交信息 `Merge pull request #225 from dsecrieru/worldgen_12`（`git log` 仅有 1 条，属浅克隆，无法据提交史评估迭代节奏）。
- 规模：714 个文件（不含 `.git`），约 52MB；`.lua` 322 个、合计 67,209 行；`.png` 242 个 + `.PNG` 56 个；`.wav` 65 个；`.drawio` 2 个；`.dll` 8 个、`.exe` 2 个（LÖVE 运行时与 `libSOTE.dll`）。
- 按目录的代码行分布（`wc -l` 实测）：`sote/game/raws` 6,499 行/31 文件；`sote/cpml/modules` 5,698 行/16 文件（第三方数学库，vec2/vec3/mat4/quat/octree/bvh/intersect 等）；`sote/game/scenes/game` 5,089 行/16 文件；`sote/game/entities` 4,441 行/15 文件；`sote/libsote` 3,967 行/23 文件（世界生成管线 Lua 部分）；`sote/game/scenes` 3,956 行/10 文件；`sote/game/raws/events` 3,898 行/17 文件；`sote/engine` 3,887 行/9 文件；`sote/libsote/hydrology` 1,836 行/8 文件；`sote/libsote/soils` 1,625 行/10 文件；`sote/game/world-gen` 1,606 行/8 文件；`sote/game/climate` 1,193 行/12 文件；`sote/libsote/glaciation` 958 行/2 文件；`sote/game/economy` 2,319 行/8 文件；`sote/game/ecology` 722 行/3 文件。
- 许可证：`LICENSE:1-10` 声明除 `/sote/emblems/`、`/sote/engine/`、`/sote/icons/`、`/sote/music/`、`/sote/data/` 外均为 MIT（Copyright 2024 Calandiel）；第三方库/素材见 `sote/licensed_libraries_and_assets.txt`（LÖVE 11.5、LuaJIT、ENet、LZ4、lua-enet、glslang 等）。
- 维护状态：实验性半成品。`VERSION_STRING = "v0.3.0 (Midgard)"`（`sote/main.lua:31`），README 路线图列出 0.3 已完成项、0.4/0.5 部分完成项（Linux 支持、更复杂生产模型、古迹等），并明确列出已放弃功能（多人、Wiki、动物 POP 与迁徙、地图编辑器、Mac 支持）；`sote/main.lua:30` 注释 “since multiplayer isn't a thing, lol”。多处 2024 年 7 月的移植注释（如 `sote/libsote/glaciation/glacial-formation.lua:3`、`sote/libsote/soils/gen-bias-matrix.lua:3`）与 PR 名 `worldgen_12` 说明 2024–2025 年的主要工作是**把原 C++ 世界生成逐步移植回 Lua**。
- 一句话定位：基于 LÖVE2D（LuaJIT 2.1）的“从零生成行星 + 宏观历史模拟”硬核大战略实验；世界生成分两段——阶段 01 由预编译 Windows DLL `libSOTE.dll` 完成板块构造级生成，阶段 02 由 Lua 在约 100 万格的高德堡多面体六边形球面上完成气候、水文、冰川、土壤、群系；运行时则把数据搬到 6 面立方球网格（约 100 万格）上跑省份—王国—角色—经济—科技月度模拟。

**关键辨析（README 与仓库实际内容不一致）**：README 首段写 “includes the game part of the project, notably not including the original world generator”；但仓库实际带有 `sote/engine/bins/win/libSOTE.dll`（1,299,456 字节）与完整的 `sote/libsote/` 世界生成后处理管线（气候/水文/冰川/土壤约 4,900 行 Lua），且 `sote/game/defines.lua:20-22` 中 `world_gen = true` 是默认新游戏路径。准确说法应是：**板块/地形主生成器以 Windows 预编译 DLL 形式存在、源码未公开；后处理与生态推导已在 Lua 中开源** `[归纳]`。这解释了为何在非 Windows 系统上 `libsote.init()` 直接返回失败（`sote/libsote/libsote.lua:156-163`：“libSOTE only supported on Windows for now”）。

- README 的已放弃功能清单（`README.md:24-30`）：多人（离开 Unity 后不再投入）、Wiki、动物 POP 与迁徙（“可以用蒸散与植物生产力推断所需数据”）、地图编辑器（改为直接导入 PNG）、未被定居者占领的边疆、Mac 支持。

## 1. 项目定位与架构总览

### 1.1 顶层模块图

```
sote/
├─ main.lua / conf.lua            LÖVE 入口：love.load / update / draw / 输入；PROFILER；bitser 类注册
├─ engine/                        ui.lua(立即模式UI,1637行)、bitser.lua(二进制存档,1018行)、
│                                 hot-load.lua(F9/F12热重载)、lovebird.lua(HTTP调试控制台,8000端口)、
│                                 queue.lua、table.lua、string.lua、binary.lua、graph.lua
├─ cpml/                          第三方向量/矩阵/四元数/octree/BVH/球体求交/色彩/单纯形噪声
├─ libsote/                       【世界生成管线：FFI 直接操作 SoA 数组】
│   ├─ libsote.lua                FFI 绑定 libSOTE.dll、sote_params 参数表、取瓦片数据
│   ├─ world-generator.lua        生成状态机：phase_01(DLL) → post_tectonic → phase_02(Lua)
│   ├─ world-allocator.lua        高德堡多面体（20面六边形网格）分配与索引/邻接
│   ├─ world.lua                  ≈45 个 ffi 数组（SoA）、高程堆排序、水体系接口、气候缓存
│   ├─ post-tectonic.lua          相邻等高微扰（打破平台，保证严格下水方向）
│   ├─ gen-rocks.lua / gen-climate.lua / rock-*.lua / rock-layers.lua / heap-sort.lua
│   ├─ hydrology/                 calculate-waterflow、gen-initial-waterbodies、def-prelim-waterbodies、
│   │                             gen-dynamic-lakes、gen-rivers、waterbody、open-issues、test-waterflow
│   ├─ glaciation/                glacial-formation、open-issues
│   ├─ soils/                     gen-parent-material、gen-volcanic-silt、gen-sand-dunes、thinning-silts、
│   │                             gen-bedrock-buffer、gen-sediment-load、weather_alluvial_texture、
│   │                             gen-alluvial-soils、gen-bias-matrix、open-issues
│   ├─ world-loader.lua           把 libsote 世界搬到运行时 WORLD（高程/岩性/水流/冰）
│   └─ hex-utils.lua / icosa-defines.lua  经纬↔六边形↔二十面体面映射
├─ game/                          【运行时模拟与玩法】
│   ├─ scenes/                    scene-manager、world-loader(空/默认PNG/生成/读档)、world-gen(生成进度与预览)、game(主场景 2696 行)
│   ├─ climate/                   256×256 气候格网：distance-to-sea、saldo、continentality、post-process、simulation、utils、koppen、sun
│   ├─ entities/                  world、tile、province、realm、pop(兼角色)、culture、religion、language、warband、army、war、building、plate、climate-cell、raws_manager
│   ├─ world-gen/                 province-gen、resource-gen、province-hydration、province-movement-cost、determine-pathfinding-index、spawn-tribes、initialize_education、plate-gen(遗留)
│   ├─ ecology/                   plant-simulation(植被功能型)、recalculate-biomes、carrying-capacity
│   ├─ economy/                   production-and-consumption(1236行)、diet-breadth-model、employment、buildings-updates、realm-economic-update、upkeep、wealth-decay、province-infrastructure
│   ├─ society/                   pop-growth、pop-aging、education、research、recruitment、court
│   ├─ ai/                        decide(概率决策链)、events、construction、exploration、military、treasury、pathfinding
│   ├─ raws/                      数据驱动定义：biomes(42)、bedrocks(28)、races(11)、building-types、production-methods、technologies、trade-goods、resources、decisions(65 处 new)、events、effects、triggers、values、jobs、needs、unit-types、ranks、traits、laws
│   ├─ map-modes/                 9 个文件、44 个地图模式的重算函数（geologic/climate/ecology/soils/political/demographic/economic/debug）
│   └─ scenes/game/               planet.lua(立方球网格)、planet-shader.lua(783行 GLSL)、map-modes.lua、tile-inspector、各 inspector 与 widgets
├─ data/ default/ portraits/ textures/ sfx/ music/ icons/ emblems/  素材与 default/ 下 PNG 世界图
├─ test/                          lovetest(发现 test-*.lua)、lunatest(1142行 xUnit 风格框架)、test-hydrology
└─ logs/ utils/                   libSOTE 日志目录、win32api FFI 声明
```

### 1.2 两层世界表示与网格

项目存在**两套并行网格**，二者格数几乎相同但拓扑不同，是理解整个架构的钥匙：

| 维度 | 世界生成世界（libsote） | 运行时世界（game） |
|---|---|---|
| 文件 | `sote/libsote/world.lua`、`world-allocator.lua` | `sote/game/entities/world.lua`、`tile.lua`、`cube.lua` |
| 拓扑 | 高德堡多面体（Goldberg polyhedron）：20 个二十面体面上的六边形网格 + 12 个五边形顶角 | 立方球：6 个正方形面，每面 `world_size × world_size` |
| 尺寸参数 | `WorldSize = 183`（`sote/libsote/libsote.lua:18`） | `world_size = 410`（`sote/game/defines.lua:18`） |
| 格数公式 | `size*size*30 + 2`（`sote/libsote/world.lua:46`）= 1,004,672 | `6 * world_size * world_size`（`sote/game/entities/world.lua:163-165`）= 1,008,600 |
| 邻接 | 预存 `int32_t[tile_count*6]`，五边形 5 邻（`neighbors_count`，`world.lua:205-207`） | 运行期 `get_neighbor(1..4)` 四邻，跨面查表（`sote/game/entities/tile.lua:187-337`） |
| 气候承载 | 共用 256×256 圆柱等距气候格网 `WORLD.climate_cells`（`sote/game/entities/world.lua:94`） | 同左 |
| 数据落位 | ≈45 个 FFI 定长数组（SoA） | Lua table 对象（`Tile` 等） |

两套网格通过**经纬度**对齐：`sote/game/scenes/world-gen.lua:21-29` 的 `map_tiles_to_hex()` 对每个运行时 tile 调 `hex.latlon_to_hex_coords(lat, lon, wg.world.size)`（`sote/libsote/hex-utils.lua:55`）找到对应六边形格，写入 `world.square_to_hex`；随后 `sote/libsote/world-loader.lua` 的 `wl.load_maps_from(world)` 用 `world:get_tile_coord(tile.tile_id)` 逐格搬运。另有调试用 CSV 坐标映射（`sote/game/scenes/world-gen.lua:31-46` 的 `load_mapping_from_file` 读 `d:` 盘 temp 下的 `hex_mapping2.csv`，仅 `debug.map_tiles_from_file` 开启时使用）。这种“生成用一种球面铺砌、模拟用另一种”的双网格是项目为兼容旧 PNG 地图（立方等距 6 面）与旧六边形生成器付出的主要复杂度 `[归纳]`。

### 1.3 入口与一次典型运行的数据流

- LÖVE 回调：`sote/main.lua:138` `love.load(args)` 解析 `--dev/--windowed/--profile/-t` 等参数、加载选项、设置窗口、调用 `require("game.scene-manager").init()`；`sote/main.lua:229` `love.update(dt)` 转发 scene-manager 与音乐；`sote/main.lua:238` `love.draw()` 转发并 `ui.finalize_frame()`；`f9` 全量热重载、`f12` 按 `__hot-load-targets.lua` 列表热重载、`f10` 打印心跳、`f4` 切全屏（`sote/main.lua:245-280`）。
- `main.lua` 启动时用 `bs.registerClass(...)` 注册可序列化类：`Queue`、11 个 raws 类（Bedrock、BiogeographicRealm、Biome、BuildingType、Job、ProductionMethod、Race、UnitType、Resource、Technology、TradeGood、TradeGoodUseCase）与 15 个实体类（Building、ClimateCell、Culture、CultureGroup、Language、Plate、POP、Province、Realm、Religion、Faith、Tile、World、Warband、Army）（`sote/main.lua:101-131`）。
- `sote/game/scene-manager.lua:36-60`：场景注册表 + `transition(name)`；场景延迟 `require`，切换时调用新场景 `init`。
- 新游戏进入 `game.scenes.world-gen` 场景（`sote/game/scenes/world-gen.lua`），`wg.init()` 创建行星网格、GLSL 着色器、256×256 颜色 ImageData；`wg.generate_coro()` 创建协程 `world_generator.get_gen_coro(seed)`，每帧 `wg.update(dt)` 恢复一次直到 `completed`，期间实时显示生成进度并在可交互后支持 WASD/鼠标拖拽旋转球体、`e/r/t/k` 切换高程/降雨/温度/柯本预览（`sote/game/scenes/world-gen.lua:160-263`）。完整阶段见第 3 章。
- 生成完成后 `wg.state = STATES.load_maps`，`wl.load_maps_from(wg.world)` 搬数据，`dump_maps_from`（调试）导出 2000×1000 等距投影 PNG；随后切入 `game` 场景；`game/entities/world.empty()` 已在 `phase_02` 开始时被调用（`sote/game/scenes/world-gen.lua:103-117`），因为 Lua 气候模块操作的是全局 `WORLD.climate_cells`。
- `sote/game/scenes/world-loader.lua:37-51` 的 `wl.draw()` 根据 `DEFINES` 四选一：`empty` → `wl.empty()`；`default` → `wl.load_default()` 从 `default/*.png` 读入板块/水文/高程/土壤/冰/岩性并重算气候—植被—群系—省份—资源；`world_gen` → `wl.generate()`（不生成地形的简化路径：只算气候/植被/群系/寻路/资源）；否则 `wl.load_save()` 用 bitser 读档。`DEFINES.init()` 默认 `observer = true, world_gen = true, world_size = 410`（`sote/game/defines.lua:16-23`）。

### 1.4 依赖方向与分层边界

- 方向总体是 `game.scenes → game.entities / game.* 子系统 → raws（纯数据）`；`game.climate` 被 `game.ecology`、`game.economy.diet-breadth-model`、`game.entities.tile` 反向引用，属于共享底层；`libsote.*` 只依赖 `libsote`、`engine.queue/table`、`game.climate.utils` 与 `game.file-utils`，不依赖 `game.entities`（但**气候模块在 `libsote` 阶段直接读写全局 `WORLD`**，形成隐式耦合：`sote/game/climate/utils.lua:97-122` `ut.get_climate_cell` 读 `WORLD.climate_cells`，`sote/game/climate/buffer-tile-data.lua:17-21` 的 `buf.run_hex(world)` 同时接收 `world` 与使用 `WORLD`）。
- 大量“函数内 require”（如 `sote/game/entities/world.lua:430-455` 在 tick 里逐项 require 子系统）是为配合 `engine/hot-load.lua` 热重载与避免启动期循环依赖 `[归纳]`。
- 全局单例：`WORLD`、`RAWS_MANAGER`、`OPTIONS`、`DEFINES`、`ASSETS`、`WORLD_PROGRESS`、`PROFILER`、`PAUSE_REQUESTED`、`CACHED_MAP_MODE` 等，分散定义在 `sote/main.lua` 与各模块。

## 2. 核心模拟循环与时间调度

### 2.1 帧循环与加速/暂停

- `sote/game/scenes/game.lua:442` `gam.update(dt)` 每帧先调 `handle_map_refresh()`（`sote/game/scenes/game.lua:424-439`）：只要存在进行中的地图模式重算协程，就在 `timer_threshold = 1/120` 秒（`sote/game/scenes/game.lua:421`）的时间片内循环 `coroutine.resume` 直到协程结束；若仍有重算任务则本帧直接 `return`，即**地图重算优先占用帧预算**。
- 暂停请求 `PAUSE_REQUESTED` 在 update 开头消费（`game.lua:448-451`）；暂停期间当 `ticks_without_map_update > ticks_per_hour*24*10` 时触发一次地图刷新与王国边界重算（`game.lua:453-460`）。
- 时间推进采用**真实时间节拍 + 固定 tick**：`gam.time_since_last_tick` 累加 `dt`，超过 `1/30` 秒（约 30 次/秒）才进入推进块（`game.lua:463-464`）。未暂停且无待处理的玩家事件/决策选择时：
  - 普通速度：`for _ = 1, 4 ^ gam.speed do WORLD:tick() ... if love.timer.getTime() - start > timer_threshold then break end end`（`game.lua:479-485`），即速度档 1/2/3… 每帧尝试 4/16/64 个 tick，但**超过 1/120 秒就中止**，因此高速档在慢机器上会自动降速（“尽力而为”的时间预算）。
  - `gam.turbo` 模式：在 `1/10` 秒内尽可能多地 `WORLD:tick()`（`game.lua:471-478`）。
  - 速度档位来自 UI，`gam.speed` 初始 1（`game.lua:300`）。

### 2.2 tick 粒度与层级

`world.ticks_per_hour = 120`、`world.ticks_per_month = 30 * 24 * 120 = 86,400`（`sote/game/entities/world.lua:772-773`）。`world.World:tick()`（`sote/game/entities/world.lua:368-689`）单次调用包含：

1. **事件队列优先处理**（`world.lua:373-392`）：`while WORLD.events_queue:length() > 0`，取队首事件 `event_tick(eve, root, dat)`。
   - 若 `root == WORLD.player_character`：置 `WORLD.pending_player_event_reaction = true` 并 `return`，此后 update 不再推进 tick，直到界面（`sote/game/scenes/game.lua:656-662`）渲染事件屏并让玩家选择；选择后 `handle_event` 里用 `ai_preference` 最高者 `outcome()`（对玩家则是选项按钮）。
   - 否则立即出队并 `handle_event(event, root, dat)`（`world.lua:302-344`）：从 `RAWS_MANAGER.events_by_name[event]` 取 `options(root, data)`，遍历 `viable()` 选项取 `ai_preference()` 最大者执行 `best.outcome()`。
2. `sub_hourly_tick` 与 `current_tick_in_month` 各 +1（`world.lua:396-397`）。
3. **经度错峰的“月度”省份更新**（`world.lua:399-579`）：检查 `WORLD.settled_provinces_by_identifier[WORLD.current_tick_in_month]` 是否非空。`set_settled_province`（`world.lua:137-148`）把已定居省份登记到 `timz = ceil(min(world_sections, max(0.001, lon_norm * ticks_per_hour*24*30)))` 槽位（`lon_norm = (lon+π)/(2π)`）。也就是说**每个省份的“月度经济/社会更新”被安排在该月内与其经度对应的那一个 tick 上执行**，86,400 个 tick 均匀摊开整月工作量，而不是在月初一次性处理全部省份 `[归纳]`。同一省份下一次被更新恰好是一个月后，因此语义上仍是“每月一次”，同时天然按位置形成时间上的错峰。
4. 月度更新的内部顺序（同一 `settled_province` 循环体内）：
   - 植被弛豫 + 觅食产出累计（`world.lua:406-427`）：对省内每个 tile 执行 `tile.conifer = tile.conifer * (1 - VEGETATION_GROWTH) + tile.ideal_conifer * VEGETATION_GROWTH`（四类植被同式；`VEGETATION_GROWTH = 0.005`，`sote/main.lua:96`），并 `dbm.accumulate_foraging_production` 汇总 8 类觅食资源；`dbm.set_foraging_targets(province, accumulate)`；当 `current_tick_in_month % 10 == WORLD.month == WORLD.year % 12` 时刷新文化偏好觅食目标（`dbm.cultural_foragable_targets`）。
   - 王国预更新（`world.lua:429-443`）：仅首都省调用 `realm_economic_update.prerun(realm)`，清理已无王国的省。
   - 省份更新（`world.lua:446-485`）：`employ.run` → `buildings-updates.run` → `production-and-consumption.run` → `upkeep.run` → `wealth-decay.run` → `province-infrastructure.run` → `research.run` → `recruitment.run` → `pop-growth.growth`。每步用 `PROFILER:start_timer/end_timer` 打点。
   - 王国更新（`world.lua:487-565`）：仅首都省执行；非玩家控制的王国运行 `exploration.run`、`treasury.run`、`military.run`；随后 `construction.run`、`court.run`、`education.run`、`realm_economic_update.run`、`ai.events.run`（自动事件）；再对各省巡逻队调用 `military_effects.patrol`。
   - 角色决策（`world.lua:567-577`）：省内每个非玩家角色执行 `decide.run_character(character)`。
5. **小时 tick**（`world.lua:583-586`）：`sub_hourly_tick == 120` 时归零并 `hour + 1`。
6. **日 tick**（`world.lua:588-657`）：`hour == 24` 时 `hour = 0, day + 1`；遍历 `deferred_events_queue` 与 `deferred_actions_queue`：取出队首，`check[4] = check[4] - 1`（天数倒计时），`<= 0` 则事件用 `emit_event` 重新入队走正常流程（显示/玩家反应），行动则直接调用 `RAWS_MANAGER.events_by_name[check[1]]:on_trigger(character, check[3])`，否则重新入队。队列长度在循环前缓存为 `l`，因此本次只推进截至处理时已存在的前 `l` 条。
7. **月 tick**（`world.lua:658-683`）：`day == 31` 时 `day = 0, current_tick_in_month = 0, month + 1`；若 `month == 12` 则归零并 `year + 1`，执行 `pop-aging.age(province)`（所有省份而非仅定居省）并清零 `realm.tax_collected_this_year`；月结束时若 `OPTIONS.update_map` 开启则 `game.refresh_map_mode()`。
8. 全程由 `PROFILER` 计时（`sote/main.lua:61-88`）：仅在 `--profile` 启动参数下启用（`main.lua:169-171`），记录各 tag 的累计/均值；游戏内调试面板会显示各 tag 占 tick 的比例（`sote/game/scenes/game.lua:1816-1824`）。

### 2.3 事件、延迟任务与协程调度

- **事件队列**：`events_queue`（即时事件，tick 开头消费）、`deferred_events_queue`（按天倒计时后转为即时事件）、`deferred_actions_queue`（按天倒计时后直接执行 `on_trigger`，即“不弹窗、不让 AI 反应”的行动），见 `sote/game/entities/world.lua:102-107` 与 `:219-296`。`emit_action` 还会把玩家可见的行动挂到 `player_deferred_actions` 以便 UI 预告。
- **协程**：世界生成（`wg.generate_coro` 每帧 resume 一次，内部又创建 `worldgen_coro` 并逐帧转发）、读档/存档（`bitser-world-loading.lua`、`world-saver.lua` 用 `coroutine.create` + `resume` 推进序列化并显示进度）、地图模式异步刷新（`gam.map_update_coroutine`）、加载界面的分步 `yield` 伪进度（`sote/game/scenes/world-loader.lua:91-100` 连续多个 `coroutine.yield()` 让进度条有节奏）。
- **关键设计点**：月度系统不是“只在每月 1 日跑”，而是**按经度摊到全月每一个 tick**；同时用 `4^speed` 时间预算保证帧率。迁移到 WorldBox-like 的启发是：把重负载的“省份/区块月结”拆成 tick 级流水并在帧预算内限流。

### 2.4 玩家输入到状态变更到渲染的端到端调用链（示例：点击地块并查看）

1. 鼠标释放 → `love.mousepressed` / `love.mousereleased`（`sote/main.lua:286-296`）→ `ui.on_mousereleased` 记录输入状态。
2. `gam.draw()`（`sote/game/scenes/game.lua:650`）中把屏幕坐标映射到射线：`ui.mouse_position()` → 用 `projection * view` 的逆矩阵变换得到射线方向 → `cpml.intersect.ray_sphere` 与半径 1 的球求交（`game.lua:718-738`）；若有交点且本帧鼠标释放，则 `tile.cart_to_index(x,y,z)`（`sote/game/entities/tile.lua:483-491` 经 `cube.pos_to_cube`）得到 `tile_id`，置 `click_detected`。
3. 更新 `gam.clicked_tile_id` 后，`lerp` 到 UI 点击回调/地图模式 `click_callback`（`game.lua:1480-1505` 注册的 elevation/biomes/terrain/koppen 等）；`gam.click_tile(tile_id)`（`game.lua:628`）打开地块检查器（`tile-inspector.lua`），读取 `tile:latlon()`、`tile:get_climate_data()`（双线性插值 256 网格 + 高程递减 4.3°C/km）、资源、省份等。
4. 着色器每帧以 `clicked_tile` uniform 高亮该格；检查器只读取数据，不改变模拟状态。若点击的是“决策/建设”类按钮，则经 `decide`/`decisions/*` 的 `effect` 修改省份/王国状态，下一个月度槽位 tick 生效，并在 `OPTIONS.update_map` 时月度结束刷新地图纹理。

（生成阶段的完整端到端链见第 3 章 3.1–3.3 及附录 D。）

### 1.5 全模块覆盖表（每个顶层模块一行）

| 顶层模块 | 职责 | 代表文件与锚点 | 本报告阅读深度 | 迁移价值 |
|---|---|---|---|---|
| `sote/main.lua`、`conf.lua` | LÖVE 入口、参数解析、PROFILER、bitser 类注册、热键 | `main.lua:138` `love.load`；`:101-131` `bs.registerClass`；`:96` `VEGETATION_GROWTH` | 全文 | 高（类注册表/时间常量） |
| `sote/engine/` | UI 工具箱、二进制序列化、热重载、HTTP 调试控制台、队列/表/字符串工具 | `bitser.lua:155-440`（编码）、`:962` `registerClass`；`queue.lua`；`lovebird.lua`；`hot-load.lua` | `bitser.lua`、`hot-load.lua`、`lovebird.lua` 头部 全文/分段；`ui.lua` 抽查 | 高（存档/调试） |
| `sote/cpml/` | 第三方 Lua 数学库（向量/矩阵/四元数/球求交/octree/BVH/单纯形噪声/色彩） | `cpml/modules/intersect.lua`（ray_sphere 用于拾取）；`mat4.lua`；`vec3.lua` | 目录统计+接口抽查 | 中（可复用库替代） |
| `sote/libsote/`（根） | 世界生成 FFI 绑定、参数表、高德堡多面体分配、后构造修正、岩性、气候入口、调试 CSV 覆盖 | `libsote.lua:16-67` `sote_params`；`world-generator.lua:171` `gen_phase_02`；`world.lua:38-111` 数组分配；`world-allocator.lua:477` `wa.allocate` | 全文（`gen-climate.lua`、`post-tectonic.lua`、`gen-rocks.lua`、`world-loader.lua` 均通读） | 极高 |
| `sote/libsote/hydrology/` | 水量平衡、湖泊蓄水/溢流/合并、排水盆地与河网、湿地、水体对象 | `calculate-waterflow.lua:51`、`:489`；`gen-dynamic-lakes.lua:317`；`gen-rivers.lua:517`；`waterbody.lua` | 全文 | 极高 |
| `sote/libsote/glaciation/` | 冰期与现今两套冰盖生长、冰流、磨蚀物搬运与融冰省沉积、 silt 保留 | `glacial-formation.lua:600` `process_age`、`:731` `gf.run`、`:620` 保留率 | 全文 | 高 |
| `sote/libsote/soils/` | 基岩风化母质、火山灰、沙丘、粉砂减薄、基岩缓冲扩散、泥沙负荷与有机质、冲积土、土壤 open-issues | `gen-parent-material.lua:14-21` 常量；`gen-sediment-load.lua:32`、`:255`；`gen-bedrock-buffer.lua:34`；`gen-alluvial-soils.lua:20`、`:215` | 全部 10 个文件通读（`gen-sand-dunes`、`gen-volcanic-silt` 首 90 行+函数表） | 高（可裁剪） |
| `sote/libsote/docs/` | 两张 draw.io 流程图（水流的与冰川形成的），2024-06/07 制作 | `waterflow_01.drawio`、`glacial_formation_01.drawio` | 仅确认 XML 头部（未逐图元解码） | 中 |
| `sote/game/scenes/` | 场景管理、四种加载路径、世界生成进度与预览、主游戏场景、存档场景 | `scene-manager.lua:36-60`；`world-loader.lua:37-51`；`world-gen.lua:90-135`；`game.lua:442` | `world-gen.lua`、`world-loader.lua` 全文；`game.lua` 关键 4 段 | 高 |
| `sote/game/scenes/game/` | 立方球网格与 GLSL 着色器、地图模式注册表、44 个地图模式、检查器与控件 | `planet.lua:5` `get_planet_mesh`；`planet-shader.lua`；`map-modes.lua:18`；`tile-inspector.lua` | `map-modes.lua` 全文、着色器 200 行、其余按需 | 中（渲染思路） |
| `sote/game/entities/` | 运行期世界与实体：`World`、`Tile`、`Province`、`Realm`、`POP/Character`、`Culture`、`Religion`、`Language`、`Warband`、`Army` 等 | `world.lua:65-125`、`:368`；`tile.lua:46`、`:187`；`pop.lua:1-60`；`province.lua:10-88`；`raws_manager.lua:1-60` | `world.lua`、`tile.lua`、`raws_manager.lua`、`language.lua` 全文；其余字段表 | 高 |
| `sote/game/climate/` | 256×256 气候格网推导：距海、经向陆海盈余、Hadley/ITCZ/地中海带、大陆度/雨影、平滑、模拟、柯本、太阳辐射 | `buffer-tile-data.lua:11-21`；`climate-simulation.lua:35`、`:276-285`；`utils.lua:124-196` | 全文 | 极高 |
| `sote/game/ecology/` | 四类植被功能型理想丰度、月度弛豫、群系按序匹配、承载力 | `plant-simulation.lua:38`；`recalculate-biomes.lua:3`；`carrying-capacity.lua:14` | 全文 | 极高 |
| `sote/game/world-gen/` | 省份生成、资源放置、省份水文与移动成本、寻路连通域索引、初始部落/文化/宗教、教育初始化、遗留 plate-gen | `province-gen.lua:71`；`resource-gen.lua`；`determine-pathfinding-index.lua`；`spawn-tribes.lua:151` | `province-gen.lua`、`spawn-tribes.lua`、`determine-pathfinding-index.lua`、`resource-gen.lua` 全文；`plate-gen.lua` 首 140 行 | 高 |
| `sote/game/economy/` | 生产—消费与价格期望、就业、建筑、王国经济预/后处理、维护费、财富衰减、基础设施、饮食广度模型（觅食/承载力） | `diet-breadth-model.lua:65`、`:79`、`:116`、`:261`；`production-and-consumption.lua:102`、`:134-145`；`employment.lua:8` | `diet-breadth-model.lua` 全文；其余首 90/关键片段 | 中 |
| `sote/game/ai/` | 概率式决策链（王国与角色）、自动事件、建设、探索、财政、军事、省份图 Dijkstra | `decide.lua:5`、`:59`；`events.lua:4`；`pathfinding.lua:34` | `decide.lua`、`events.lua`、`pathfinding.lua` 全文；其余目录表 | 中 |
| `sote/game/raws/` | 全部可调数据表：群系 42、基岩 28、种族 11、建筑、生产方法、科技、贸易品、资源、决策（约 65 处注册）、事件（约 65 处）、效果、触发器、价值观、职业、需求、兵种、等级、特质、法律 | `raws.lua`；`biomes-loader.lua:5`、`:428-472` 载入顺序；`events/template.lua:1-45`；`decisions.lua:9-70` | `biomes-loader.lua`、`raws.lua`、`events/_localisation.lua` 片段、`decisions.lua`、`template.lua` | 高（数据驱动范式） |
| `sote/game/map-modes/` | 9 类共 44 个地图模式重算函数与色阶工具 | `scenes/game/map-modes.lua:18` 注册 44 项；`map-modes/utils.lua` | 目录表+注册表通读 | 中 |
| `sote/game/society/` | 人口增长/年龄、教育、科研、招募、宫廷 | `pop-growth.lua:97`、`pop-aging.lua`、`research.lua` | 目录统计+位置抽查 | 低-中 |
| `sote/test/`、`sote/libsote/hydrology/test-waterflow.lua` | `lovetest` 发现 `test-*.lua`，`lunatest`（1142 行）驱动；目前只有单格水文黄金值测试 | `test/lovetest.lua:18-35`；`libsote/hydrology/test-waterflow.lua:6-50` | 全文 | 中（测试范式） |
| `sote/data/`、`sote/default/`、`portraits/`、`textures/`、`sfx/`、`music/`、`icons/`、`emblems/` | 字体/背景/肖像分层/地表图集/音效/音乐；`default/` 下 PNG 世界图（板块、1/7 月水流、高程、土壤、冰、岩性） | `scenes/world-loader.lua:103-415` `load_default` 读取协议 | 协议通读；二进制未逐一查看 | 中（PNG 导入/导出范式） |
| `sote/engine/bins/` | Windows 版 LÖVE 11.5 与 `libSOTE.dll`；Linux AppImage | `bins/win/libSOTE.dll`（1.3MB）、`bins/win/lua51.dll`；`libsote.lua:125-185` 调用协议 | 通过 Lua 绑定间接阅读 | DLL 内部不可读（局限） |
| `sote/logs/`、`sote/utils/`、`sote/textures/description.lua` | 日志目录（空 `.gitkeep`）、win32 FFI 声明、地表图集索引 | `utils/win32api.lua`；`textures/description.lua` | 抽查 | 低 |

## 3. 世界生成与环境模拟

世界生成由 `sote/libsote/world-generator.lua` 的状态机驱动（`wg.states`：`idle=0, init=1, phase_01=10, cleanup=11, post_tectonic=12, phase_02=13, constraints_failed=99, error=999, completed=1000`，`world-generator.lua:4-17`），入口 `wg.get_gen_coro(seed)`（`world-generator.lua:242-286`）是一个每帧 `yield` 的协程。全程按固定顺序执行、不做回溯（除了失败重试）。

### 3.1 阶段 00/01：FFI 调用预编译 DLL 完成构造级生成

`libsote` 通过 LuaJIT FFI 加载 `libSOTE.dll` 并声明 7 个 C 接口（`sote/libsote/libsote.lua:6-15`）：`LIBSOTE_Init`、`LIBSOTE_StartTask`、`LIBSOTE_WaitEndTask`、`LIBSOTE_SetVar`、`LIBSOTE_GetVar`、`LIBSOTE_IsRunning`、`LIBSOTE_GetLoadMessage`。`init()`（`libsote.lua:156-185`）先做内存保留：调用 `kernel32.VirtualAlloc(0x8000000000, 0x5000002000, MEM_RESERVE, PAGE_EXECUTE_READWRITE)`，要求必须恰好分配到该固定地址否则失败（`init_mem_reserve`，`libsote.lua:125-154`），随后 `ffi.load(bins_dir .. "libSOTE.dll")` 并 `LIBSOTE_Init(err_msg, 日志路径)`；`ffi.os ~= "Windows"` 时直接失败返回。这是为 DLL 内部使用固定地址数据结构/指针压缩而做的地址预留 `[推断]`。

**输入参数**：`sote_params`（`libsote.lua:16-67`）共 50 项，逐项 `LIBSOTE_SetVar(desc, index, ctype[1](value))` 写入；这是理解原 C++ 世界生成器最直接的窗口（DLL 本身无源码）：

| 参数名（index） | 默认值 | 语义推断 |
|---|---|---|
| `randomSeed`(0) | 51804（会被 `seed` 覆盖） | 根种子 |
| `WorldSize`(1) | 183 | 六边形网格尺寸（决定 `30*size^2+2` 格） |
| `SuperOceans`(2) / `SuperContinents`(3) | 2 / 1 | 超级大洋/超大陆数量 |
| `MajorPlates`(4) / `MinorPlates`(5) | 4 / 11 | 主/次板块数 |
| `MajorHotspots`(6) / `ModerateHotspots`(7) / `MinorHotspots`(8) / `HotspotWidth`(9) | 4 / 6 / 15 / 1.0 | 热点（火山）数量与宽度 |
| `majPlateExpansion`(10) / `minPlateExpansion`(11) / `plateRandomness`(12) / `PlateSpeed`(14) | 4 / 3 / 50 / 1.0 | 板块生长/随机性/速度 |
| `PercentCrust`(15) | 40 | 大陆地壳比例（%） |
| `OldMountains`(16) / `OldHills`(17) / `AncientMountains`(18) / `MountainPasses`(19) / `MountainWidth`(20) / `BeltLength`(21) / `BeltFrequency`(22) | 均 1.0 | 造山带/山丘/鞍部/山脉宽度/山带长度与频率的倍率 |
| `MinorOceanPlates`(23) / `LargeIslandArcs`(24) / `SunkenContinents`(25) | 8 / 2.0 / 0.0 | 大洋小板块/岛弧/沉没大陆 |
| `ContinentalShelves`(26) / `ContinentalSlopes`(27) / `AbyssalPlains`(28) | 1.0 | 大陆架/陆坡/深海平原倍率 |
| `evaporationConstant`(29) | 5000.0 | 蒸发常数 |
| `rainfallMultiplier`(30) / `vapourAbsorptionFactor`(31) | 1.0 / 0.00175 | 降水倍率/水汽吸收系数（指数衰减型降水） |
| `backgroundGreenhouseEffectFactor`(32) | 0.21 | 背景温室效应 |
| `rainfallThreshold`(33) | 0.99 | 成雨阈值 |
| `diffusionUpdatesPerClimateUpdate`(34) / `diffusionStrength`(35) | 3 / 1/80 | 气候扩散迭代次数/强度 |
| `passiveRainCoefficient`(36) / `advectionStrength`(37) | 0.1 / 0.4 | 被动降水/平流强度 |
| `iceCapCorrection`(38) | 0.09 | 冰盖修正 |
| `hadleyDrynessFactor`(39) / `hadleyTemperatureImpact`(40) / `hadleyTargetTemperature`(41) | 0.75 / 0.75 / 306.15 K | 哈德莱带干燥/温度影响/目标温度 |
| `hadleyMinLat`(42) / `hadleyMaxLat`(43) | 0.349066 / 0.6108655 rad | 约 20° 与 35° 纬线（回归线附近） |
| `worldScaling`(44) / `numOfPlates`(45) / `numOfBoundaries`(46) / `numWaterBodies`(47) | 1.0 / 10 / 1 / 1 | 杂项 |
| `initialClimateTicks`(48) / `iceAgeSeverity`(49) | 跳过 / 1.0 | 初始气候迭代（未用）/冰期强度 |

这组参数表明原 C++ 生成器包含完整的板块运动、热点、地形（山带/鞍部）、大陆架分带、以及一套基于蒸发/平流/扩散的 2D 气候求解器；Lua 侧阶段 02 的气候实现是它后来的同类重写，参数体系并不相同 `[归纳]`。迁移时应把这类参数整理为独立于代码的“世界生成配置 schema”。

**任务执行与取数**：`worldgen_phase01_coro(seed)`（`libsote.lua:318-353`）设置参数、`LIBSOTE_StartTask(init_world=1)`，随后协程每帧轮询 `is_running()` 并读取进度消息，直到结束调 `LIBSOTE_WaitEndTask` 并打印耗时（ms）。`generate_world(seed)`（`libsote.lua:355-395`）先 `world-allocator.allocate(world_size, seed)` 建好网格，再对每个合法 `(q,r)` 与 20 个面逐格调用 `get_tile_data` 取 7 个量：

```
sote_vals = { latitude=40(余纬), longitude=41, elevation=1, rugosity=43, rock_type=35, volcanic_activity=5, plate=15 }  -- libsote.lua:76-86
坐标编码 hex_coord_to_hex_number(face,q,r) = min_int | face<<26 | (r & ~mask)<<13 | (q & ~mask)   -- libsote.lua:202-213
```

取回字段写入 SoA 数组（`world:set_tile_data`，`sote/libsote/world.lua:244-255`：`colatitude`、`minus_longitude = -longitude`、`elevation`、`hilliness = rugosity`、`rock_type`、`volcanic_activity`、`is_land = elevation > 0`、`plate`）。`debug-control-panel.align_to_sote_coords` 为真时可用 `d:` 盘 temp 下 CSV 重映射坐标与邻接（`remap_coords_from_sote`，`libsote.lua:103-122`），否则使用 `world-allocator.lua` 自行生成的网格；另有调试 CSV 可覆盖气候/水流/冰川/土壤数据（`world-generator.lua:42-108` 的 `override_*`，仅在 `debug.use_sote_*_data` 开启时调用）。

### 3.2 高德堡多面体网格分配与 SoA 内存布局

`world-allocator.lua` 的思路是用“二十面体的 20 个面 × 每面六边形网格（轴向坐标 q,r，`is_valid` 满足 `q-s<=size, r-q<=size, s-r<=size`，其中 `s=-(q+r)`，`sote/libsote/world.lua:113-116`）”拼成球面，顶点处相邻面共享一个五边形格，棱处两侧面共享边界格：

- `calc_edge_tile_count(size) = size - 1`（`world-allocator.lua:7-9`）；`build_icosa(size)` 为 20 面各建 3 条边记录 `neighbor_face/neighbor_edge`（来自 `icosa-defines.lua` 的二十面体顶点/面/邻接表）。
- 分配索引 `wa.allocate(size, seed)`（`world-allocator.lua:477-524`）：按面遍历所有 `(q,r)`，普通内部格 `index+1`；棱上的格用 `resolve_index_for_edge` 与对面棱共享同一索引；五边形顶角用 `resolve_index_for_penta` 使相邻 5 个面的顶点格指向同一索引（`world-allocator.lua:100-166`）。最终格数正是 `30*size^2 + 2`（`sote/libsote/world.lua:46` `obj.tile_count = obj.size * obj.size * 30 + 2`），对 `size=183` 为 1,004,672；`world:check()` 重新计数 `pairs(self.coord)` 校验无哈希冲突（`sote/libsote/world.lua:659-680`）。
- 坐标哈希：`_key_from_coord(q,r,face)` 用位移把 `(q+size, r+size, face)` 压成一个整数键（`hash = (q+size)<<16 | (r+size)<<5 | face`，`sote/libsote/world.lua:138-146`），存入 Lua 哈希表 `self.coord`，用于坐标↔索引查询；`coord_by_ti` 反向记录每个 tile 的 `{q,r,face}`（`world:map_hex_coords`，`:257-261`）。
- 邻接表 `build_neighbors(world)`（`world-allocator.lua:417-474`）：内部格直接 6 方向 helper（north/northeast/southeast/south/southwest/northwest）；棱格前 3 个邻居在本面、后 3 个通过 `resolve_neighbors_for_edge` 跨面计算；次棱（subedge）5+1；五边形单独收集 5 个相邻面的次五边形格作为邻居。所有邻接写入扁平 `int32_t` 数组 `neighbors[tile*6 + 0..5]`，五边形第 6 项为 -1，`neighbors_count` 据此返回 5 或 6（`sote/libsote/world.lua:205-207`）。

**内存布局（SoA）**：`world:new`（`sote/libsote/world.lua:38-111`）以 `allocate_array(name, size, type) = ffi.new(type .. "[?]", size)`（`:6-10`）分配约 45 个定长 FFI 数组，并累计打印总占用（`ffi_mem_tally` 以 MB 计，`:108`）。按 `size=183` 粗算：每 tile 常驻数据约 `elevation/true_elevation/hilliness` 3×4B + `colatitude/minus_longitude` 2×4B + 10 个月度气候量×4B + `water_movement/snow/soil_moisture` 3×4B + 整型/短整型约 16B + 临时缓冲约 40B ≈ 120B → 全图约 120MB 量级 `[推断，按字段表估算]`。迁移要点：**大世界绝对不要为每个格建 Lua table**，而是定长 typed array + 整数索引；临时数组全部预分配复用（`tmp_float_1..5`、`tmp_bool_1..3`、`tmp_int_1..4`、`carry_float_1`）。

**打破平台**：DLL 阶段 01 之后 `post_tectonic.lua`（`pt.run`，`:28-32`）反复扫全图：若某格与邻格 elevation 完全相等，就给该格加 `rng:random()*0.001` 直到没有相邻等高对（`fix_elevation`，`:5-27`），打印被修正格数。原因注释未明说，但后续所有水流算法都假定“严格按高程降序遍历时，低邻居尚未处理、高邻居已处理”（`calculate-waterflow.lua` / `gen-dynamic-lakes.lua`），等高会破坏该不变量 `[归纳]`。这是很实用的一招：**用极小随机扰动 + 迭代消平保证无环/无平台**。

**岩性**：`gen-rocks.lua:13-20` 对陆地上 `rock_type == no_type` 的格补 `acid_volcanics`；再以 `pcg_hash(rock_type + plate + seed) % #rock_layers[rock_type] + 1` 选具体基岩层（`world.rock_layer` 为 `uint16_t`）。`rock-layers.lua:9-77` 把 28 种基岩按酸度/粒度/沉积/变质/是否海洋归类到 14 个 `rock_type` 层列表；`rock-qualities.lua` 为每种岩石给 `sand/silt/clay` 百分比、`mass_conversion`、`weathering_rate`、`mineral_nutrients`（如 limestone `45/30/25, mass 25, weathering 1, nutrients 40`；mudstone `20/10/70, 100, 1, 60`；basic_plutonics `25/0/75, 100, 0.8, 150`）。这套“岩性→风化产物比例→土壤质地/养分”的链条是土壤模拟的物理锚点。

### 3.3 气候模拟（`sote/game/climate/`，Lua 重写版）

#### 3.3.1 格网与采样

- 气候模拟不在 100 万 tile 上做，而在独立的 **256×256 等距圆柱格网**上做：`WORLD.climate_grid_size = 256`（`sote/game/entities/world.lua:94`），共 65,536 个 `ClimateCell`；`ut.get_x_y(index)` 把 1 基索引转为 0 基 `(x,y)`（`sote/game/climate/utils.lua:39-48`），`ut.latitude(y) = -((y+0.5)/N - 0.5)*π`（`:69-77`，北纬为正），`ut.longitude(x) = (((x+0.5)/N)*2-1)*π`（`:58-67`，x 方向环绕 `get_x`，y 方向截断 `get_y`）。
- tile 与气候格的关系：`ut.get_climate_cell(lat, lon)` 按经纬度向下取整到格（`:97-122`）；tile 取气候值时用双线性插值 `get_tile_lerp_factors(lat, lon)` 返回 4 个格及权重（`:124-152`），`ut.get_climate_data(lat, lon, elevation)`（`:154-179`）对 1 月/7 月的降水、温度做四格插值，再按 **`TEMP_DELTA_PER_KM = 4.3`** 做高程递减：`t -= 4.3 * (elevation / 1000)`。湿度和风速同理插值（`:181-196`）。
- 月内插值：`world:get_temperature_for(ti, month) = lerp(jan, jul, 1 - |month-6|/6)`（`sote/libsote/world.lua:408-410`），降水/湿度同式并截断到 ≥0（`:414-422`）。因此气候只有 1 月/7 月两个“端点月”，其余 10 个月是光滑过渡。

#### 3.3.2 预处理管线（`run_hex`）

`gen-climate.lua` 的 `climate.run(world)` 先调 `game.climate.climate-simulation.run_hex(world)` 再 `world:cache_climate_data()`（把逐格气候写到每个 tile 的 `jan_rainfall` 等字段，`sote/libsote/world.lua:384-397`）。`run_hex` 顺序由 `buffer-tile-data.lua:17-21` 固定：

1. `reset-cell-data.run_hex(world)`：重建 65,536 个 `ClimateCell` 并按经纬度把每个 tile 映射到气候格（`world.climate_cells[tile+1] = ut.get_climate_cell(lat, lon)`）。注意 `reset_climate_cells` 与 `ut.get_climate_cell` 操作的是**全局 `WORLD.climate_cells`**（`reset-cell-data.lua:5-11`），`world.climate_cells` 只作 tile→格引用，这是生成期对全局世界的隐式依赖。
2. `calculate-grid-elevation.run_hex(world)`：统计每格 `land_tiles/water_tiles`，`elevation` 取（本应）平均，`water_fraction = water_tiles / total`；空格按 `water_tiles=1, water_fraction=1` 处理（`calculate-grid-elevation.lua:4-26`）。**疑似缺陷**：`run_hex` 中 `cell.elevation = world.elevation[i]` 是覆盖赋值而非累加（`:38`），随后 `update_climate_cells` 又除以 `tt`（`:8`），使格平均高程被错误缩小；`run` 路径（旧 tile 版）同样如此（`:29`）。这会让后续依赖 `cell.elevation` 的风速项偏小 `[归纳，未运行验证]`。
3. `calculate-distance-to-sea.run()`（`:3-101`）：从所有 `water_fraction > 0` 的格出发做多源 BFS（8 邻域，边界 y 截断），首次出队时取已标记邻居 `distance_to_sea + 1` 的最小值。复杂度 O(格数×8)。**疑似缺陷**：`top_cell` 取的是 `get_id(right, up)`、`bottom_cell` 取 `get_id(right, down)`（`:84`、`:92`），与 `top_right_cell`/`bottom_right_cell` 重复，漏掉正上与正下，使北南方向距海距离出现偏斜 `[归纳]`。
4. `calculate-saldo.run()`（`:8-35`）：对每个经度列，按 `val = (1 - water_fraction) * |sin(纬度弧度)| / N` 分别累加到北半球 `saldo_north` 与南半球 `saldo_south`，写回该列所有格。用途见下条：用每列陆地的“半球偏重”把 ITCZ/Hadley/地中海带整体向陆地更多的一侧移动。
5. `calculate-saldo-based-zones.run()`（`:41-67`）：`apply_saldo_based_variable(center, thickness, saldo_influence, mirror, apply)`（`:9-39`）先算 `cont = clamp(saldo_north - saldo_south, ±0.22)/0.22`，`dist = cont * cells_per_degree * saldo_influence`，带中心（以北纬度数计）`new_center = N/2 + center*cells_per_degree + dist`（镜像带 `mirr_center = N/2 - center*cells_per_degree + dist`），带内线性权重 `influence = 1 - |center - y|/thickness` 写入：`hadley_influence`（24°，厚 10°，影响 6，镜像）、`itcz_january`（-8°，厚 15°，影响 3，不镜像）、`itcz_july`（+8°，厚 15°，影响 -3）、`med_influence`（32°，厚 8°，影响 4，镜像）。之后 ITCZ 按 `dist_factor = min(N, distance_to_sea/0.1)/N` 衰减（越靠海越强），地中海按 `distance_to_sea/0.05` 衰减。
6. `calculate-continentality.run()`（`:4-118`）：对每一行分别从左向右、从右向左各做一次扫描（`do_one`）。起点先找到行内第一个 `water_fraction>0` 的格；沿固定方向逐格：
   - 遇水：`cont = max(0, cont - (1/N)*0.5*4)`，`rain_shadow = max(0, rain_shadow - water_fraction*(1/N)*30)`，输出 0；
   - 遇陆：先输出当前 `cont/rain_shadow`，再 `cont = min(1, cont + (1/N)*0.5)`；
   - 每步雨影增量：`delta = max(0, ele - prev_ele)`，`rain_shadow = clamp(rain_shadow + delta/10000, 0, 1)`，再 `rain_shadow = max(0, rain_shadow - (1/N)*6)`（常量 `CONTINENTALITY_INCREASE=0.5, MAX_INC_ELE=10000, RAIN_SHADOW_DECREASE_RATE=30, RAIN_SHADOW_BASE_DECAY=6`）。
   - 行内无任何水时整行陆地 `cont=1, rs=0`（`else` 分支，`:65-80`）。
   - 两方向结果按纬度融合以廉价模拟盛行风：`scaled = 6*lat/90`，`w_LR = sigmoid(scaled)^6 + sigmoid(-scaled)^6`，`true_rain_shadow = LR*w_LR + RL*(1-w_LR)`，`true_continentality` 同式后乘 **2/3**（代码注释“don't ask me why”，`:107-115`）。赤道/低纬 `sigmoid(6x)^6 + sigmoid(-6x)^6 → 1` 近似→以左→右（西风/信风向东）为主，中纬度→以右→左（西风带向东）为主，合乎“热带信风自东向西、中纬西风自西向东”的简化 `[归纳]`。
7. `post-process-tile-data.run()`（`:4-64`）：对 `true_continentality`、`true_rain_shadow`、`med_influence` 各做 **6 次** 五邻域（上/下/左/右/自身）均值平滑；再对 `hadley_influence` 先 `had *= (1 - clamp(left_to_right_continentality/0.025, 0, 1))` 并按 `sqrt` 收缩，再 **6 次** 五邻域平滑。

#### 3.3.3 气候合成公式（`climate-simulation.lua:35-275`）

常量定义在 `:4-33`（`BASE_*_DEVIATION=0`、`HADLEY_CONTINENTALITY_DIVISOR=0.05`、`HADLEY_TEMPERATURE_IMPACT=6.0`、`ITCZ_RAINFALL_IMPACT=200.0`、`SEASONALITY_TEMPERATURE_BASE=400`、`SEASONALITY_RAINFALL_BASE=200`、`AXIAL_TILT_SUMMER/WINTER_TEMPERATURE_DIVISOR=30/1`、`AXIAL_TILT_SUMMER/WINTER_RAINFALL_DIVISOR=10/40`、`MEDITERRANEAN_SUBTRACTION_CONSTANT=0.05`、`MEDITERRANEAN_COAST_IMPACT_MULTIPLIER=1.0`、`HUMIDITY_DISTANCE_TO_SEA_DIVISOR=25`、`HUMIDITY_DISTANCE_TO_SEA_FACTOR=0.25`、`HUMIDITY_RAINFALL_DIVISOR=350`、`HUMIDITY_TEMPERATURE_DIVISOR=50`、`WIND_SPEED_*` 共 9 个常量）。对每个格：

1. **预处理**：`hadley = sqrt(sqrt(cell.hadley_influence))`；`land_in_cell = 1 - water_fraction`；`rs_mult = max(0, 1 - true_rain_shadow)`；`itcz_jan = itcz_january * rs_mult`，`itcz_jul` 同理。
2. **纬向基温（℃）** 按 `|lat|` 分段线性（`:82-115`），每段给出 `lower`（冬季）与 `higher`（夏季）：
   - `>80°`：`lower = -20 - (|lat|-80)*10`，`higher = 0 - (|lat|-80)*10`；
   - `68.5–80°`：-10→-20 / 10→0；
   - `59.5–68.5°`：-3→-10 / 18→10；
   - `43.1–59.5°`：6→-3 / 22→18；
   - `21–43.1°`：30→6 / 32→22；
   - `5–21°`：29→30 / 30→32；
   - `0–5°`：28→29 / 28→30。
   北半球 `jan_temp_base = lower`、`jul = higher`，南半球互换；轴向倾角偏差常量当前为 0（`AXIAL_TILT_TEMPERATURE_DEVIATION=0`）。
3. **基础降水** = 70 mm/月（两月相同），叠加 **ITCZ**：`rain_base += itcz_influence * 200`（`:117-128`）。
4. **大陆度季节性**：`f = true_continentality`；`is_tropics = 1 - (sigmoid(7*lat)^6 + sigmoid(-7*lat)^6)`，`is_temperate = 1 - is_tropics`；`f = 16*f*f`；`|lat|<30` 时 `f *= |lat|/30`；`|lat|>75` 时 `f *= (|lat|-90 绝对值 /15)^3`（极地涡旋区减弱）。`temp_diff = clamp(f * 400 * is_temperate, 0, 40) * (1 - hadley)`；`rain_diff = f * 200 * is_temperate`。在北半球：1 月（冬）`jan_temp -= temp_diff/1`、7 月（夏）`jul_temp -= temp_diff/30`；1 月 `jan_rain -= rain_diff/40`、7 月 `jul_rain -= rain_diff/10`（南半球对调）。注意代码对冬季与夏季都是“减”，冬季减得多、夏季几乎不减；结合 `temp_diff` 的 `is_temperate` 权重，属于经验调参而非守恒推导 `[归纳]`。
5. **内陆干燥**：`cont_dryness = sqrt(true_continentality)`，`rain *= 1 - min(0.9, cont_dryness)`。
6. **距海干燥**：`rain *= 1 - min(0.9, max(0, (distance_to_sea - 10)/75))`。
7. **地中海气候**：`val = max(0, med_influence - 0.05)`；`q = left_to_right_continentality * 30`；`we_val = max(0, val*(1-q))`；若 `we_val < 0.1` 则 `ew_val = val^2 * min(1, val)`；北半球冬月（1 月）`rain *= 1 + (we_val - ew_val)`，夏月 `*= 1 - (we_val - ew_val)`（南半球对调）。效果是西岸冬雨夏干、东岸反之 `[归纳]`。
8. **哈德莱带**：`cont_hadley_factor = min(1, true_continentality/0.05)`；`hadley = hadley * land_in_cell * (1 - max(0, itcz_jan + itcz_jul)) * cont_hadley_factor`；温度 `+= hadley * 6.0`；降水 `*= 1 - hadley^0.25`（`:211-216`）。
9. **雨影**：`rain *= rs_mult` 连续乘两次（`:221-225`，原代码如此，等效平方）。
10. **写回**：降水截断 `[0, 350]` mm；温度不截断；`extra_deposit = 0.0` 与 `OROGRAPHIC_LIFT_MULTIPLIER = 1.0` 预留未用（`:73`、`:227-228`、`:234-235`）。
11. **湿度**：`dist_factor = 1 - min(distance_to_sea/25, 1)`；`humidity = 0.25*dist_factor + 0.75 * max(rain/350, min(1, 1 - temp/50))`（`:244-249`）。
12. **风速（标量）**：`elev_factor = (clamp(cell.elevation, 0, 4500)/4500)^2`；`lat_factor = min(1, |lat|/40)`；`base_wind = dist_factor*1 + (1-rs_mult)*3 + elev_factor*8 + lat_factor*1 + true_continentality*1 + hadley*5 + dist_factor*lat_factor*2`；`itcz_factor = (1 - 0.9*(itcz_jan+itcz_jul)/2)^2`；`wind = base_wind * itcz_factor`（`:254-272`）。

**柯本气候分类**：`kopp.get_koppen(janT, julT, janR, julR, is_land)`（`sote/game/climate/koppen.lua:57-190`）使用两季近似：`average_temp = (janT+julT)/2`，`average_precipitation_total = 12*(janR+julR)/2`（毫米/年），`threshold_b = average_temp*20`，若 `seasons_factor = 夏雨/(夏雨+冬雨) >= 0.7` 则再加 280、`>= 0.3` 加 140（柯本干燥线的两季变体）；年降水低于 `threshold_b` 归 B 类（各带 0.5 阈值细分 BW/BS，`average_temp>18` 分 h/k），否则按最冷月 `>=18`→A（按最干月 `>=60 → Af`、`>= 100 - P/25 → Am`、否则 Aw），最热月 `>10`→C（最冷月 `>=-3`）或 D，按冬雨/夏雨比例 `>0.7` 分 s/w/f、最热月 22/18 分 a/b/c，其余 ET（最热月>=0）/EF；非陆地返回 `'W'`。共 28 个分类码与 `KOPPEN_COLORS` 色表（`:11-54`）。

**迁移动手**：这套气候管线全部是标量场、规则表与 O(N) 扫描，不依赖迭代求解，非常适合在生成期一次性跑完并缓存；关键是**先粗格（256²）求解、再双线性上采样到 tile 并叠高程递减**，计算量降低约 15 倍（65,536 格 vs 1,004,672 格）。

### 3.4 水文系统（`sote/libsote/hydrology/`）

水文由四个相互衔接的模块组成：初始水体识别 → 地表水量平衡（`calculate-waterflow`，生成期跑一次 `world_gen` 模式）→ 动态湖泊（`gen-dynamic-lakes`）→ 河流/湿地（`gen-rivers`），最后生成期结束前再用 `current/january/july` 三种模式重算水量场供土壤与游戏使用（`world-generator.lua:150-159`）。

#### 3.4.1 初始水体与分类

- `gen-initial-waterbodies.lua` 的 `giw.run(world)`（`:34-37`）对每个 `is_land == false` 且尚未归属水体的格做 BFS 洪水填充，全部先建为 `ocean` 类型（`waterbody.TYPES`：`ocean=0, sea=1, saltwater_lake=2, freshwater_lake=3, river=4, wetland=5, invalid=6`，`waterbody.lua:4-12`）。
- `def-prelim-waterbodies.lua` 随后按规模分类：`tiles_count > 5000 → ocean`，否则 `saltwater_lake`；为每个水体 `build_perimeter(world)`（相邻陆地格集合）并 `set_lowest_shore_tile(world)`（周边陆地中 `true_elevation_for_waterflow` 最低者，`waterbody.lua:119-133`），`water_level = 0`。
- 水体的数据类型：`tiles`（Lua 数组）、`perimeter`（Lua 哈希集合 `ti→true`）、`lowest_shore_tile`、`water_level`、`lake_open`、`source`/`drain`（河网拓扑）、`river_slope`、`sand_load/silt_load/clay_load/mineral_load/organic_load`、`tmp_float_1`、`basin`（`waterbody.lua:14-37`）；`world`: `waterbodies` 数组、`killed_waterbodies` 空闲 id 回收表（`sote/libsote/world.lua:500-534` `create_waterbody`/`kill_waterbody`）、`waterbody_id_by_tile` 为 `uint32_t` 数组。

#### 3.4.2 地表水量平衡（`calculate-waterflow.lua`）

入口 `cwf.run(world, flow_type, month, year)`（`:489-517`）：清空临时数组 → 清湖面当前水位 → `process_waterflow`（**按 `tiles_by_elevation` 从高到低**逐格调 `process_tile_waterflow`，`:370-375`）→ `apply_waterflow` 写回 `water_movement`（`flow_type` 为 `january/july/current` 时分别写 `jan_water_movement/jul_water_movement/water_movement`，`:377-391`）→ 仅当 `flow_type == current` 时再跑土壤水：`initialize_soil_moisture`（湖泊格 `soil_moisture = wb.tmp_float_1^0.6`（淡水）/`^0.55`（咸水），`capacity tmp_float_3 = 3000`，`:393-421`）→ `soil_waterflow`（`:423-476`）→ `apply_soil_moisture`（`:478-486`）。`process_tile_waterflow`（`:51-367`）的规则：

1. **降水→可动水**：若 `ice > 0`，只在暖季释放：`january` 模式且 1 月更暖时 `= jul_rainfall + jan_rainfall`；`july` 模式且 7 月更暖时 `= jan + jul`；`world_gen` 模式 `= (jan + jul)/2`；`current` 模式先算 `x = 北半球 ? month : (month+5)%12`，当 `3 <= x < 9`（`MONTH_OF_FIRST_MELT = 3`，`:31`）时 `tmp_float_2 = (250 + x^3) * 6 * (janR + julR) * (sin(π*(x-3+1)/7)/946)`（`:107-108`）。
2. 若当月温度 `seasonal_temperature <= 0`：陆地按 `temp_mult = min(1, seasonal_temp / -10)` 把 `rain*temp_mult` 存为 `snow`，其余 `(1-temp_mult)` 直接作为径流；水面调用 `add_sea_ice`（`hydrology/open-issues.lua:10-12` 仅把 `snow` 置 0，**未实现**）。
3. 否则温暖：径流 = 该月降水（或 `world_gen` 的两月均值）；若 `flow_type == current` 且 `snow > 0` 则融雪：`melt_mult = (sand*0.65 + silt*0.85 + clay*1)/3`，`soil_depth_factor` 对 `total_soil < 1000` 用 `0.75*(total/1000)+0.25`，否则 1；`melt_qty = (seasonal_temp*15 + seasonal_temp*snow*melt_mult) * soil_depth_factor`，不超过存量（`:167-180`）。
4. 水面格：若水体 `lake_open`（有出水口的湖），把该格累计水 `tmp_float_1 + tmp_float_2` 送给 `body.lowest_shore_tile` 并累加到 `body.tmp_float_1`；否则若为湖（淡水/咸水）只累加 `body.tmp_float_1`（不向下游流）（`:211-235`）。
5. 陆地格（无冰）：先算下渗容量 `capacity = ((sand*0.25 + silt*0.75 + clay*1) * min(total_soil,1000)/1000) * 5000`（`:239-246`）；按 `winter_depression_factor` 算多年冻土折减；从现有土壤水按质地/有机质损失；入渗系数 `infiltration = (sand*0.9 + silt*0.75 + clay*0.1) * (1 - current_saturation)`（`current_saturation` 在 open-issues 中被覆盖为恒 0，`:15-18`）；`rain_in = tmp_float_2 * infiltration * SOIL_MOISTURE_MULTIPLIER(4)`，漫流水入渗 `moving_water_in = (tmp_float_1^0.6 / 4) * infiltration * 4`；土壤水不超过容量，超出部分回到 `tmp_float_1`（`:256-275`）；有冰时降水直接入 `tmp_float_1`（`:276-280`）。
6. **蒸发**：仅当 `seasonal_temperature > 0` 且 `tmp_float_1 < 6000` 时 `evaporation_volume = sqrt(tmp_float_1) / seasonal_humidity`，扣减不超过存量（`:290-301`）。注释直言 “Don't evaporate big rivers — we don't want to kill our Niles!”（`:292`）——**大流量河道（≥6000）永不蒸发**，保证大河水系长存。
7. **汇流**：`total_elevation_diff = Σ (tile_elev - true_elevation[nti])` 对尚未处理的邻居（`tmp_bool_1[nti]` 为真；因按高程降序处理，这些即更低或未访问的格），再按 `elev_diff / total_elevation_diff * tmp_float_1[ti]` 把全部地表水分配给各低邻居（`:303-333`）；若总差为 0 直接 `error`。这是 D8/多流向（MFD）按高差加权的简化版，依赖 3.2 的“无等高”不变量。
8. **土壤水侧向流**（仅 `current`）：对每个有土壤水的陆地格或淡水湖格，找出容量饱和度低于自身的邻居，`deficit_difference = 自身饱和度 - 邻居加权平均饱和度`，`water_up_for_grabs = deficit_difference * tile_soil_moisture / 2`，按邻居亏缺占比转移，沿上坡方向乘 `elevation_mult = 0.75^(elev_diff/50)`（`elev_diff = 邻格高程 - 本格高程`，仅当邻格更高时 <1）（`:423-476`）。

**流量分级**（供显示与河流判定）：`gen_water_movement_rank(val)`：`<100` 黏土红、`<500` 红、`<2000` 橙、`<6000` 黄、`<15000` 绿、`<100000` 青蓝、`<1000000` 深蓝、否则 7 级（`sote/libsote/world-loader.lua:21-40`）。`gen-rivers` 用 `>2000` 判“河网候选”、`>=6000` 判“干流/源头”（下文）。`true_elevation_for_waterflow(ti)`（`sote/libsote/world.lua:432-438`）= 陆地 `elevation + ice`，水面 `elevation*0.001 + ice`（把深海深度压扁并加上冰厚）。

#### 3.4.3 动态湖泊（`gen-dynamic-lakes.lua`，`dl.run` `:317-405`）

这是“填洼 + 蓄水 + 溢流/合并”的迭代算法，核心是把每格降水作为水量沿坡面逐轮推进并让洼地积水成湖：

- `find_start_tiles`（`:19-45`）：每格 `tmp_float_2 = jan_rainfall + jul_rainfall`，若 `< 15` 则再乘 0.75（沙漠降水折减）；仅 `true_elevation >= 0` 且**没有更高邻居**（局部高点）的格作为第一批 `water_flow_now`。
- `water_flow_from_tile_to_tile`（`:47-145`）：按 `water_movement` 估算额外蒸发：`<25` 加 1、`<20` 加 2、`<10` 加 3，乘两月平均湿度；`water_to_give = max(0, tmp_float_2 - evap)`。若存在更低邻居，按 `(true_elev - 低邻高程)/total_diff` 分配（水体取 `wb.water_level`）；进入水体的计入 `nwb.tmp_float_1`，进入陆地的累计在 `tmp_float_3[nti]` 并进入下一轮边界列表（保证同轮只扩一次）。若**没有任何更低邻居且格上无水体**，则创建新水体 `saltwater_lake`，`is_land[ti] = false`，邻格加入其 perimeter，`water_level = true_elevation_for_waterflow`，把 `water_to_give` 记入水体（`:118-144`）。
- `resize_lakes`（`:256-273`）与 `manage_expansion_and_drainage`（`:171-254`）：每轮把各湖累计水除以 `lake_divisor = 20` 作为本轮可分配水量 `water_to_disburse`。`volume_to_fill = (lowest_shore_elev - water_level) * size`：若水量不足，`water_level += water / size` 返回 0；否则把水位抬到最低岸格高程并扣掉体积，检查最低岸格邻域——若存在同水位水体则 `merge_waterbodies`（合并后把该岸格并入并继续）；若存在更低邻居，则该湖成为 `lake_open = true` 的 `freshwater_lake`（开始排水），把剩余水 `× lake_divisor` 写回岸格 `tmp_float_2` 与 `water_movement` 并加入下一轮边界；否则把最低岸格并入湖体（湖面扩大）并返回剩余水量继续循环（每吸收一格更新 `lowest_shore_tile`）。
- 一轮结束后 `prep_for_next_round`（`:275-295`）把本轮结果 `tmp_float_3` 加到 `tmp_float_2` 与 `water_movement`，交换 `water_flow_now/later` 列表；直到边界为空。最后把水体内所有格 `is_land = false`。

**要点**：该算法与 `water_level` 的物理单位是“高程×格数”的水量（`volume = 高差 × 格数`），并非真实体积；`lake_divisor=20` 是经验阻尼，防止湖面暴涨；`is_land` 会在湖泊扩张时被改写，因此后续阶段（`gen-rivers`、土壤）都以新的 `is_land`/`true_elevation` 为准——而 `true_elevation_for_waterflow` 是预先按旧高程与冰算好的（`dl.run` 开头 `update_true_elevation_for_waterflow`），所以新淹没格的高程在后续仍可与水位比较 `[归纳]`。

#### 3.4.4 河流、排水盆地与湿地（`gen-rivers.lua`，`rivers.run` `:517-537`）

`rivers.run` 固定执行 10 个阶段（每阶段都包在 `run_with_profiling` 里并打印耗时）：

| 序 | 函数（行号） | 做什么 | 关键阈值/规则 |
|---|---|---|---|
| 1 | `construct_start_locations`（`:41`） | 收集所有湖泊/海洋 perimeter 上的“河口”候选；把水体内格的 `water_movement` 清零 | `water_movement >= 6000` 入候选；水体类型须 `is_lake_or_ocean` |
| 2 | 候选按高程升序堆排（`:520-528`） | 最低的河口先处理（先占下游） | `heap_sort_indices_with_lambdas2` |
| 3 | `construct_drainage_basins`→`process_drainage_basins`（`:59-109`） | 从河口向上游 BFS 扩张“汇水盆地”，把 `>2000` 且更高的陆地格纳入一个类型为 `river` 的临时水体；撞见淡水湖时把该格改为指向当前盆地并记录 `stored_bodies[nti]`、`nwb.basin = wb`，借湖的出口继续向上游 | `water_movement > 2000` 且 `true_elevation[nti] > true_elev[ti]` |
| 4 | `tag_and_prep_all_tributaries`（`:145`） | 找源头（headwater）：格本身 `>=6000`、非冰、在有效水体内，且同水体中没有更高且 `>=6000` 的邻居；再把所有淡水湖的 `lowest_shore_tile`（出口）也加为候选并标 `true_lake`；按高程升序排序；从每个候选沿唯一“最低的下游水体格”走，给沿途 `fork_count[ti] += 1`，直到无路或已计数 | 源头 `>=6000`；干流判定也 `>=6000` |
| 5 | `kill_old_basins`（`:213`） | 记录旧盆地水体到 `watershed[ti]` 并销毁旧 river 水体；海洋/咸水湖格 `fork_count = 1e6`、`true_river = true` | 为分叉计数建立基准 |
| 6 | `split_river_up_into_tributaries`→`process_tributary`（`:270-315`） | 从每个候选开始沿 `watershed` 向下游走：只要 `fork_count[lowest_nti] == fork_count[ti]` 就继续（同一支流）；一旦遇到分叉计数不同或已是 `true_river`，把已收集的 `members` 建为一个独立 `river` 类型水体并结束该支流。这样每条支流成为独立水体，便于后续求 `drain` 拓扑 | 分叉计数不同的格即汇入点；`find_path_using_watershed` 只选严格更低邻居，遇淡水湖直接跳到其出口、遇海洋/咸水湖即终点 |
| 7 | `reassign_proper_tile_waterbody_to_lakes`（`:319`） | 把湖格重新指回湖水体；对 river 水体统计“冰覆盖份额”：`ice==0` 不计；`>1000` 计 2、`>500` 计 1.75、`>200` 计 1.5、`>100` 计 1.25、`>50` 计 1、`>25` 计 0.75、否则 0.51；若加权数/总格数 `> 0.5` 则删除该河（冰下河不可见） | 冰深权重表（见常量表） |
| 8 | `connect_all_waterbodies`（`:353`） | 为每段 river：检查首格邻域（上游端）是否有高于首格高程的水体 → 有线作为 `source`；`lake_open = #source > 0`；检查末格邻域选高程最低者（湖/海用 `water_level`，否则 `true_elevation`）作为 `drain`，找不到则 `error("River ... does not feed into a waterbody")`；若 `drain` 是淡水湖则改为该湖出口处所在水体。湖/海：perimeter 中高于 `water_level` 且属于其他水体的格计入 `source`；淡水湖以其 `lowest_shore_tile` 所在水体为 `drain`，否则 `lake_open=false`、`drain=nil` | 拓扑不变量：每个水体有唯一 `drain` 且不指向自己 |
| 9 | `assigning_drainage_basin_value_to_rivers`（`:441`） | `wb.basin = watershed[wb.tiles[1]]`，把支流关联回大盆地（流域着色/地图用） | |
| 10 | `construct_wetlands`（`:448-515`） | 标记湿地：非水体格、`water_movement > 2000`、且 6 邻中 ≥3 个是有效水体或 `water_movement > 2000`；再把相连的湿地格 BFS 成 `wetland` 类型水体（`lake_open=true`） | 湿地阈值 2000；邻数 ≥3 |

`connect_all_waterbodies` 建立的有向图（`source`/`drain`）在土壤阶段 `weather_alluvial_texture.lua:29-57` 用来计算“下游链长”（对每个可排水淡水湖/河流，沿 `drain` 走到海洋或内陆咸水湖，最多 1000 步，途中 `current_wb.tmp_float_1 += 1`），并以此排序处理泥沙风化（`process_waterbody_drainage_and_degradation`）。

### 3.5 冰川模拟（`sote/libsote/glaciation/glacial-formation.lua`，793 行）

`gf.run(world)`（`:731-793`）用 `tmp_bool_1/2`、`tmp_float_2..5`、`tmp_int_1..4`、`carry_float_1` 作工作数组，依次 `process_age(AGE_TYPES.ice_age)`（历史冰期冰盖，写入 `ice_age_ice` `uint8_t`）与 `process_age(AGE_TYPES.game_age)`（当前冰盖，写入 `ice` `uint16_t`），然后 `cull_back_silt_based_on_moisture_and_slope`（`:620-718`）与 `assign_ice_biomes_and_set_variables`（`:720-729`）。`process_age` 的 14 步（`:600-618`）如下：

1. `create_glacial_start_locations(is_ice_age)`（`:57-85`）：冰期 `ice_age_factor = -10`、种子阈值 `seed_threshold = 0`；非冰期 `+5`、`-15`。`avg_temp = jan_temp + jul_temp + ice_age_factor`（注释承认这是“奇怪的求平均”，即两月直接相加）；若 `avg_temp >= threshold` 或 `waterbody_size >= 20000`（暖大洋阻挡冰川）则跳过；`ice_depth = avg_temp * -0.25 * (jan_rainfall + jul_rainfall/80)`（`rainfall_contrib_to_ice_depth`，`glaciation/open-issues.lua:13-15`），>0 则设为种子并记 `ice_flow`。
2. `find_glacial_perimeter`（`:87-111`）：种子格的邻居为 1 环，`distance_from_edge = 1`。
3. `find_distance_of_each_glacier_tile_from_edge`（`:113-171`）：从 1 环向外做前沿扩散，每格累积 `invasion_ticker += floor(base_expansion / invasion_modifier)`，其中 `invasion_modifier = max(500, true_elevation)/elevation_factor(500)`、`base_expansion = 100`，当累计 `> expansion_threshold(300)` 时该格被纳入冰川并获得当前层号 `distance_from_edge`。即**低地每轮 +100/1=100（3 轮过阈），5000 米高地每轮 +10（30 轮）**——用“高程惩罚的扩散轮数”近似冰川从源头沿地形推进的距离 `[归纳]`。
4. `calculate_initial_ice_depth`：`ice_flow[ti] = ice_flow[ti] * distance_from_edge[ti] / 4`（Open-issues 注释：原名“初始冰厚”但用途可疑，`glaciation/open-issues.lua:23-31`）。
5. `sort_glacial_seeds`（`:186-216`）：把种子按 `distance_from_edge` 从大到小（核心→边缘）排序。
6. `ice_expansion_loops`（`:268-287`）：普通 25 轮、冰期 10 轮（“冰期耗时更长、精度要求低”）；前 10% 轮次开启 `boost_ice`。每轮对每个种子调 `process_ice_expansion`（`:218-266`）：若陆地 `ice_flow >= 25` 或水面 `ice_flow > -elevation` 才可流动；`ultimate_elevation = true_elev + ice_flow`；以 `rng:random_int_max(num_neighs)` 随机起点轮转邻居；若 `ultimate_elevation > 邻格's`，`elevation_diff = 差`，`ice_available = ice_flow/3`，`max_to_give = diff/2`，`ice_to_give = min(...)`；若向边缘移动（`distance_from_edge[ti] > distance_from_edge[nti]`）且处于 boost 轮则额外 `+ ice_flow/40`，否则 `ice_to_give /= 3`；随后转移并累计 `ice_moved[nti]`，新格加入种子表。注意它向迭代中的表追加元素（源码注释自问“is it safe?”）。
7. `set_permanent_ice_variables`（`:289-335`）：冰期 `ice_age_ice = clamp(floor(ice_flow/100), 1, 250)`；非冰期 `world.ice = ice_flow`。同时对所有陆地格、且 `ice_age_ice <= 50` 的格做**化学风化**：`chemical_weathering = max(1, (jan_rainfall + jul_rainfall)/40)`，火山岩修正 `basic_volcanics 0.3 / mixed 0.5 / acid 0.65`，`ice_age_inhibitor = 1 - ice_age_ice/50`，`material_removed = mineral_richness * (1 - 1/chemical_weathering) * ice_age_inhibitor`，扣减 `mineral_richness`。
8. `creating_material_from_glacial_action`（`:337-351`）：对每个种子，用岩石特征 `texture_material = ice_moved * rock_mass_conversion * rock_weathering_rate / 100`，`material_richness = texture_material * mineral_richness / 100 / 2`（冰川粉砂养分减半）。
9. `push_material_to_the_melt_zones`（`:353-372`）：按 `distance_from_edge` 从大到小把磨蚀物沿“更靠近边缘”的邻居推下去（`open-issues.move_material`：份额 `ice_moved[ti] / total_ice_movement`，`total_ice_movement = 1 + Σ 更近邻格的 ice_moved`）。
10. `remove_ineligible_ocean_ice_tiles`（`:374-396`）：只保留 `texture_material > 0`、水体规模 `< 20000`、当前有冰的格为“融冰格”，其余清除。
11. `construct_glacial_melt_provinces_and_disperse_silt`（`:504-583`）：对每个融冰格，用 `create_melt_province` 向外 BFS 至多 50 环组成“融冰省”；统计总粉砂与总养分；`sample_expansion = floor(total_material^0.25) + 5`，超过 75 后按 `75 + floor(sqrt(sample_expansion - 75))` 软封顶（`:535-538`）；`expand_melt_province` 随机扩张：每环每邻居以 `rng:random_int_max(100) < 20`（冰期冰）或 `< 50`（现代）概率吸收新格，并记 `invasion_ticker = sample_expansion - k`；最终按 `invasion_ticker / total_points` 把总粉砂与总矿质分摊到受影响格。
12. `reset_variables`。

随后 **`cull_back_silt_based_on_moisture_and_slope`**（`:620-718`）是冰川粉砂保留的关键：`steepest_face = 最大正高差`，`slope_retention = steepest_face > 0 ? min((10/steepest_face)^2, 1) : 1`；风速因子 `wind_factor = 0.35 + 0.65*(1 - min(jan_wind_speed/25, 1))`；`true_water_calc = (janR+julR) * wind_factor * permeability`（仅陆地）；温度保持率由 `calculate_temp_factor_for_retention_mult` 分段表给（-20..-10 到 60..70 共 10 档，`glaciation/open-issues.lua:149-170`）；`retention_multiplier = min((true_water_calc / 60)^2 * slope_retention * temp_factor, 1)`。随后按粉砂量的四档（`silt_rank_one=50, two=200, three=1000, four=5000`）用不同幂次保留：低于 50 全留；50–200 段乘 `r^0.25`；200–1000 段乘 `r^0.75`；1000–5000 段乘 `r^1`；>5000 段先乘 `r^1` 再对超出 50 的部分额外乘 `r^2`（代码注释：Demian 确认这是有意“偏向特定结果而扭曲”）；超过 `silt_limit=10000` 时按 `10000 + (x-10000)^0.8` 收敛。矿质养分按 `altered_silt / original_silt` 比例同步缩放。最后 `assign_ice_biomes_and_set_variables`（`:720-729`）：当前无冰的格把 `silt_storage`、`mineral_storage` 加到 `world.silt` 与 `world.mineral_richness`。

### 3.6 土壤、沉积与风化（`sote/libsote/soils/`，10 个模块）

`world-generator.lua:171-227` 中土壤相关阶段顺序为：`gen-parent-material`（早于冰川，在 `glaciers()` 内先调）→ 冰川 → `gen-volcanic-silt` → `gen-sand-dunes` → `thinning-silts` → `gen-bedrock-buffer` → `gen-sediment-load` → `weather_alluvial_texture` → `gen-alluvial-soils`。各模块要点：

- **母质风化**（`gen-parent-material.lua`，`gpm.run` `:110-120`）：常量 `base_weathering=1, base_ice_wedging=3, global_ice_wedging_intensity=15, biological_tuning_factor=200, weathered_volume_tuner=10`（`:14-21`）。`process_tile`（`:72-104`）对陆地格：冰劈风化 = 若 1 月/7 月温度跨过 0℃，`(3 + min(|janT|, |julT|)) / 15`；流水风化 = `water_movement^(1/3)/10 + total_rainfall/100`（`soils/open-issues.lua:4-6`，注释“NEED REVISION BASED ON ELEVATION CHANGE”）；生物风化 = `1 + total_rainfall/200`；`weathering_multiplier = 1 + 冰劈 + 流水 + 生物`；`base_weathered_rock = mult * 10`；`final_weathered_rock = base * rock_mass_conversion * rock_weathering_rate`（按岩石类型）；再经 `apply_bias` 用 `sand_clay_bias`（`gen-bias-matrix.lua` 目前把 `tmp_float_2/3` 全置 1，即偏置中性，并注明原偏置矩阵未完成）与 `silt_multiplier` 调整砂/粉砂/黏土比例；写入 `sand/silt/clay += (pct/100)*final_weathered_rock`，`mineral_richness += floor(mineral*final/100)`；非火山岩的养分再乘坡度风化因子 `max((max_drop/100)^0.5, 0.75)`。
- **火山灰**（`gen-volcanic-silt.lua`，`gvc.run`）：`MAX_ITERATIONS=35`、`VOLCANO_SPLOOGE_TUNER=50`（`:14-15`）。对每个火山活动格 `expand_from_tile`（`:17-57`）：最多 35 轮随机扩张（每步每邻居 0.5 概率扩散，否则原地停留），记录剩余轮数 `distance_factor`；结束后每个陆地受影响格 `local_silt = silt_qty * 50 * (100*remaining/35) * slope_retention / 100`，加到 `silt` 与 `mineral_richness`。
- **沙丘**（`gen-sand-dunes.lua`，`gsd.run` `:284`）：`DUNE_DEATH_SIZE=8`、`SUPER_DUNE_THRESHOLD=100`（`:21-22`）；`trimmed_dune` 迭代剪除邻居 `<2` 的格、剩余 `<8` 则整丘消亡；按沙丘矿物组成（砂岩/灰岩/粉砂岩/泥岩/各类火山岩与深成岩占比）计算养分价值。
- **粉砂减薄**（`thinning-silts.lua`）：按 `true_water_for_tile` 对 `silt` 做三段衰减：`<=60` 乘 `w/60`；`<=30` 再乘 `(w/30)^2`；`<=15` 再乘 `(w/15)^2`，并等比缩放 `mineral_richness`。
- **基岩缓冲扩散**（`gen-bedrock-buffer.lua:34`）：`tiles_to_expand = 100` 轮；每轮每个陆地格把 `floor(sand/(num_neighs+1))` 分给每个陆地邻居并从自身扣除，先写暂存数组再统一加回。**这是全管线最昂贵的 O(100 × 陆地格数 × 6) 扩散**，源码注释自认 “More is technically better, but will become costly quickly”；1M 格时约 6 亿次邻居读写，在 LuaJIT 下也会成为世界生成的主要耗时项之一 `[归纳]`。
- **泥沙负荷与有机质**（`gen-sediment-load.lua`，`gsl.run` `:255-333`）：`calculate_organics`（`:35-76`）：`soil_organics[ti] = floor(100 * (min(true_water,300)/50) * ((mineral/total)/0.6)^0.5 * temp_factor * irradiance * wetland_modifier)`，其中 `wetland_modifier` 按 `water_movement` 超过 `1e6 ×3`、`1e5 ×2`、`15000 ×1.5`、`lowest_wetland_thresh(=1500) ×1.25`；`calculate_material_to_move`（`:78-125`）：对每个陆地格，`gross = Σ_{低邻} water_movement[ti] * (elev_diff/total_diff) * (elev_diff/MATERIAL_SLOPE=100)`，再乘 `slope_weathering = max((steepest_face/100)^0.5, 0.75)` 与 `(total_material/gross)^0.5`；得到 `moving_sand/silt/clay` 按质地占比、`moving_minerals` 按比例、`moving_organics = gross*(soil_organics/gross)^0.5`；`propagate_drainage`（`:150-227`）：从局部高点沿低邻按高差份额逐轮传递，每经过一个无冰格存留 5%（`stash += floor(moving*0.05)`，`:204-209`），进入非湿地水体则计入 `wb.*_load`；`apply_dropped_material`（`:229-252`）：沉积量超过 20000 的部分按 ^0.8 收敛，矿质按新旧总量比例缩放。`MATERIAL_SLOPE=100`、`BASE_ORGANIC_PRODUCTION=100`（`:32-33`）。
- **冲积质地风化与搬运**（`weather_alluvial_texture.lua`）：`prep_waterbodies`（`:10-58`）算 `river_slope = ((首格高程 - 末格高程)/#tiles)/10`，并把 `wb.water_level` 设为河道平均 `water_movement`（此处 `water_level` 被复用作“年平均流量”）；`process_waterbody_drainage_and_degradation`（`:64-...`）按下游链长从远到近处理：对 river，`for _ = 1, #wb.tiles` 迭代 `sand_friction = temp_sand / wb.water_level`，`sand_converted = (temp_sand * sand_friction * wb.river_slope) / BASE_SILTATION_TUNER(700)`，累计 `extra_silt` 加回 `silt_load`；随后把 load 累加到 `wb.drain`。
- **冲积土**（`gen-alluvial-soils.lua`，`gas.run` `:215-251`）：`thin_soils`（`:20-37`）：`erosion_factor = min(1, 50/steepest_face)`，按坡度削薄砂/粉砂/黏土并等比缩养分。`flood_banks`（`:136-155`）与 `flood_from_tile`（`:73-134`）：对每条河/湖/咸水湖计算“洪水位” `water_height = river ? floor((wb.water_level/100)^0.5) : floor((total_body_material/200)^0.5)`；从每个河道格（或湖 perimeter 格）向外扩张至多 `ring_num < 20` 环，每环对邻格算穿透值 `penetration`（受高差、环号、随机 4–15 扰动、湿地/河格折扣影响）；扩张结束后把水体总沉积 `base_dispersed_material = total_body_material^0.5` 按 `sand_load/silt/clay` 占比与 `scaled_contribution = 1 - min(penetration, water_height)/water_height` 分配给所有受影响格；`scale_and_set_soils` 对沉积总量超过 `SCALING_THRESHOLD=30000` 的格用 `(x-30000)^0.8` 收敛后加回 `world.sand/silt/clay/mineral_richness`。

**通用工具**（`sote/libsote/world-gen-utils.lua`）：`permiation_calc`（`:22-52`）以 2.5 为最大持水，砂>0.15 线性扣到 2、粉砂>0.85 扣 0.25、黏土>0.2 扣 1.25，最后 `/2.5` 归一；`true_water_for_tile`（`:87-98`）= `(janR + julR + max(0, sqrt(water_movement) - 10)) * wind_factor * permeability`，`wind_factor = (1 - min(25, jan_wind)/25)*0.65 + 0.35`；`temperature_factor_for_tile`（`:100-113`）= 有冰 0，否则 `max(0, (janT+julT)/2/15)+0.1`（≥15℃ 取 1+0.1）。

### 3.7 植被、群系与承载力（`sote/game/ecology/`）

**植被功能型计算**（`plant-simulation.lua:38-500`，`gen.run`）。对每个 tile：

1. 输入：`ice`、`soil_depth = sand+silt+clay`、质地占比、`soil_minerals`、1/7 月降水与温度、`sun.yearly_irradiance(lat_deg)`（`= max(0, -colat*(colat-π)+1.7)`，`colat = π/2*(90-lat)/90`，`climate/sun.lua:12-23`，注释称近似自旧 C# 代码的“年辐照度”公式）。
2. 若 `ice > 0` 四类植物 kill 全为 0（即理想丰度 0）；`permafrost_threshold = -20`；`annual_average_temp = (janT+julT)/2`；`seasonal_rain_extreme_factor = (min(janR,julR)/max(janR,julR))^1.75`（雨量季节差惩罚，作用于针叶与阔叶）。
3. 质地→持水：`tilePerm = 2.5`，砂>0.15 扣最多 2、粉砂>0.85 扣最多 0.25、黏土>0.2 扣最多 1.25，`/2.5`（与 `wgu.permiation_calc` 同式）；`available_water = annual_rainfall * tilePerm`。
4. 通气/有机质：砂/粉砂/黏土超过 `sand_max=0.50, silt_max=0.50, clay_max=0.30` 时扣通气分（**疑似缺陷**：`:155-156` 用 `if sand >= sand_max` 判断黏土通气损失，条件应比较 `clay`；另外 `clay_aeration_loss` 被写作 `clay_aeration_loss = ((clay - clay_max)/clay_max)*clay_max_loss` 在 sand 超阈时可能为负 `[归纳]`）；`temperature_soil_factor = clamp(annual_avg, -20, 30)/50`（偏移 20）；`soil_organics = 0.015 * aeration_factor * sunlight_factor * (available_water/60) * temperature_soil_factor * (soil_depth/3)^0.75`；`real_nutrient_factor = minerals * temperature_soil_factor + soil_organics`（`:160-170`）。
5. 四个功能型的乘子模型（`:175-430`）：每类有 `base_growth`（灌木 30000、草 40000、针叶 30000、阔叶 50000）、水/养分/光/土层深度/温度的“下限—上限”分段幂函数乘子，例如草的 `temp_multiplier = 2^((10 - |annual_avg_temp - 10|)/10)`，针叶温度在 `0–15℃` 为偏好区、`15–30℃` 按平方衰减到 0，阔叶 `5–30℃` 偏好、低于 `-20℃`（叠加 permafrost 偏移后）为 0；总式 `value = base * water_mult * nutrient_mult * light_mult * depth_mult * temp_mult (* seasonal_rain_extreme_factor)`。**疑似缺陷**：`shrub_soildepth_floor`、`conifer_soildepth_floor` 在 `:229`、`:343` 被直接赋值为乘子，却只在 `soil_depth <= floor` 时赋值、缺省为 1（局部变量 `shrub_soildepth_floor` 初值 1），与阔叶的 `broadleaf_soildepth_multiplier` 写法不一致 `[归纳]`。
6. 竞争与归一（`:440-500`）：若 `total_biomass > 60000`，对每个超过 60000 的类型加 `excess ^ (0.025*excess/60000 + 1)^0.5` 的软增长；若仍 `< 60000`，各占比 = 值/60000；否则占比 = 值/总量；若占比和 >1 再归一；写 `tile.grass/shrub/conifer/broadleaf` 并复制到 `ideal_*`。运行期每月只做线性弛豫：`tile.conifer = tile.conifer*(1-0.005) + ideal_conifer*0.005`（四类同式，`sote/game/entities/world.lua:412-415`）。

**群系判定**（`recalculate-biomes.lua:3-118`）：先算坡度 `slopeiness = (Σ4 邻 |Δelevation|)/4`；然后严格按 `RAWS_MANAGER.biomes_load_order` 顺序（`biomes-loader.lua:429-472`，第一个匹配者胜出）逐条检查范围条件：坡度、`aquatic == (not is_land)`、`marsh == has_marsh`、`icy == (ice > 0.001)`、高程、`rain = (janR+julR)/2`、`available_water = rain * 2 * soil_permeability()`、年均温/最热月/最冷月、`soil_depth`、`soil_minerals`、砂/黏土/粉砂占比、`shrubs/grass/trees/dead_land/conifer_frac`（`trees = broadleaf+conifer`、`dead_land = 1 - 四者之和`、`conifer_frac = conifer/trees`）。`biomes-loader.lua:5-472` 共定义 42 个群系，关键阈值：`arctic_threshold = 16.5`（最大夏季月均温）、`forest_threshold = 0.65`、`woodland_threshold = 0.4`、`savanna_threshold = 0.2`、`shrubland = 0.65`、`scrubland_threshold = 0.4`、`tropical_threshold = 18.0`（最低冬季温度）、`warm_forest_threshold = 9.0`、`desert_threshold = 0.35`，以及文件后部的 `moderate_desert_threshold = 0.15`、`sparse_desert_threshold = 0.50`、`severe_desert_threshold = 0.90`（按 dead_land 比例分荒漠强度，`:278-280`）；`rocky-wasteland` 是默认兜底（无任何检查，加载顺序第一，`biomes-loader.lua:308-314`）。列表还包括 3 种水体群系（abyssal-plains ≤-300m、continental-shelf ≥-300m、trench ≤-6000m）、glacier/glaciated-sea、森林/疏林/稀树草原/灌丛/草地/荒漠/山坡/沼泽（bog/marsh/swamp）等。

**承载力与觅食产出**（`diet-breadth-model.lua`）：`total_production(tile)`（`:79-113`）用类似 Holdridge 生物温度的公式 `effective_temperature = (18*warmest - 10*coldest)/(warmest - coldest + 8)`，`temperature_weighting = 1/(1+exp(-0.2*(Te-10)))`；`primary_production = weighting*(0.5*grass + 0.4*shrub + 0.3*broadleaf + 0.2*conifer)`；`wood = weighting*(0.3*conifer + 0.2*broadleaf + 0.1*shrub)`；海洋产出 `marine = 0.5*(has_marsh) + 0.5*(has_river) + 0.25*(每个海洋邻居)`。`net_foraging_production(tile)`（`:116-148`）再把初级产出分为 8 种觅食资源：动物 `game = 0.125*(pp+wood)`（同时把 pp、wood 乘 0.875）、果实/种子按 `fruit_percentage = 0.5/(1+exp(-10*(fruit_plants/flora_total - 0.5)))` 分配（`fruit_plants = shrub+broadleaf`，`seed_plants = conifer+grass`，`fruit = pp*(0.25+fp)`，`seeds = pp*(0.75-fp)`）、海洋按 `temperature_weight = 0.75/(1+exp(-0.125*(Te-16)))` 分为贝类/鱼类、`fungi = net_production*0.125`。`set_foraging_targets(province, amounts)`（`:184-238`）把 8 类资源映射到具体产出品（如浆果 1.6、谷物 2、树皮 1.25+木材 0.25、肉 1+皮 0.25、贝类 1+海藻 2、鱼 1.25、水 2）并设 `province.foragers_limit = amounts.net_pp`（即承载力 CC 的近似）。`foraging_efficiency(carrying_capacity, foragers)`（`:65-73`）：`foragers > CC` 时 `CC/foragers`，否则 `2 - exp(-0.7*(CC-foragers)/CC)`（低于承载力时效率可最高接近 2 倍）。`cultural_foragable_targets(province)`（`:261-392`）用“饮食广度模型”：每种食物用途下各资源的 `search_time = amount/province_size`、`handle_time = amount / mean_race_job_efficiency * search_time`、`output = energy * amount * search_time`；只保留回报率 ≥ 该类平均回报的资源并按回报率归一；文化传统目标按每次 5% 新值 + 95% 旧值滑动并重新归一（`:356-383`）。`car.calculate()`（`carrying-capacity.lua:14-24`）在省份生成后对每个省跑一遍。

### 3.8 阶段 02 管线总表与运行期环境更新

| 序 | 阶段（`world-generator.lua:171-227`） | 主要产物（libsote SoA 字段） | 依赖 |
|---|---|---|---|
| 1 | `gen-rocks` | `rock_type`（默认补火山岩）、`rock_layer` | 阶段 01 的岩性/板块/种子 |
| 2 | `gen-climate` | `jan/jul_rainfall/temperature/humidity/wind_speed` | `is_land`、`elevation`、纬经度 |
| 3 | `gen-initial-waterbodies`、`def-prelim-waterbodies` | `waterbody_id_by_tile`、`waterbodies`、`is_lake_or_ocean` 类型 | `is_land` |
| 4 | `initial_waterflow`（`waterflow.run(world_gen)`） | `water_movement`（先以统一质地 333/334/333 临时跑） | 高程排序 |
| 5 | `gen-bias-matrix`、`gen-parent-material`、`glacial-formation` | `sand/silt/clay`、`mineral_richness`、`ice`、`ice_age_ice`、`silt` | 气候、岩性、水体规模 |
| 6 | `gen-dynamic-lakes` | 湖泊水体、`water_level`、`lake_open`、`is_land` 更新 | 气候、降水、`true_elevation` |
| 7 | `gen-rivers` | `river/wetland` 水体、`source`/`drain`、`basin` | 湖/海 perimeter、`water_movement` |
| 8 | `gen-volcanic-silt`、`gen-sand-dunes`、`thinning-silts`、`gen-bedrock-buffer`、`gen-sediment-load`、`weather_alluvial_texture`、`gen-alluvial-soils` | 调整 `silt/sand/clay/mineral_richness/soil_organics`、`wb.*_load`、`river_slope` | 前序全部结果 |
| 9 | `recalc_waterflow` | `water_movement`、`jan/jul_water_movement`、`soil_moisture` | 最终地形/土壤/水体 |

生成后 `world:cache_climate_data()` 把控件的双线性气候写到 tile 数组（`sote/libsote/world.lua:384-397`），`world-loader.lua` 只搬运高程、`is_land`、岩性、水流、冰（`wl.load_maps_from`，`:169-232`），**不搬运土壤、降水等**——运行时 tile 的土壤/生物量/群系由游戏侧的 PNG 导入或 `wl.generate()` 路径重新计算 `climate-simulation.run()`、`plant-simulation.run()`、`recalculate-biomes.run()`（`sote/game/scenes/world-loader.lua:317-340`）。注意 `lm.load_maps_from` 把 `tile.january_waterflow = tile.july_waterflow = world.water_movement[ti]`（`:192-196`），即运行时只保留年平均水量，月度水流信息丢失；这是移植中的简化 `[归纳]`。运行期环境不会每 tick 重算——唯一持续演化的是定居省份的植被线性弛豫（`VEGETATION_GROWTH=0.005`，e 折时间约 200 个月≈16.7 年）和基于植被的觅食/承载力刷新。原 C++ 版按 `sote_params` 有动态气候，但当前 Lua 版选择“生成时一次性求解”的权衡：牺牲地质时间尺度的气候/侵蚀动态，换取运行时 O(1) 的环境查询。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：无 ECS 的“Lua 表 + 元表”对象模型

运行期**没有 ECS**，全部是 Lua 表对象 + 元表方法，字段在 `---@class (exact)` 注解中穷举（供 LuaLS 静态检查）。核心容器是全局 `WORLD`（`World` 实例，`sote/game/entities/world.lua:24-56`、`65-125`）：`tiles` 为长度 `6*world_size^2` 的 Lua 数组（1 基，`tile_id` 即下标，`:120-122`），`climate_cells` 长度 65,536（`:123-125`）；`provinces`、`realms` 是以自增 `entity_counter`（初始 2）为 id 的哈希表；`tile_to_province`、`tile_to_plate`、`tile_to_climate_cell` 以 `Tile` 表本身作键的反查表（`:78-80`）；`ordered_provinces_list` 供渲染顺序遍历（`game.lua:2397`、`:2477`、`:2658`）；`settled_provinces` 及 86,400 槽的 `settled_provinces_by_identifier`（`:82-85`）；队列 `notification_queue`、`events_queue`、`deferred_events_queue`、`deferred_actions_queue`、`treasury_effects`、`old_treasury_effects`（`:102-107`）。

- `Tile`（`sote/game/entities/tile.lua:8-46`）：约 30 个标量字段，包括 `elevation`、四类植被当前值/理想值（`grass/shrub/conifer/broadleaf`、`ideal_*`）、土壤 `sand/silt/clay` 与 `soil_minerals/soil_organics`、水流 `january_waterflow/july_waterflow/waterlevel`、`has_river/has_marsh`、`ice/ice_age_ice`、`bedrock`/`biome`/`resource` 引用、`real_r/g/b` 与 `debug_r/g/b` 颜色缓存、`pathfinding_index`。方法：`latlon()` 把 `tile_id` 转立方体坐标再转经纬（`:125-129`、`:505-535`）；`get_neighbor(1..4)` 通过 cube.TOP/BOTTOM/FRONT/BACK/LEFT/RIGHT 六面查表处理跨面五/六个邻居映射（`:187-337`，例如 `NEIGH_TOP` 且 `y == ws-1` 时按当前面 `f` 落到相邻面、翻转 x 或 y）；`move_across_face` 再修正跨面后的方向（`:359-409`）；`line_iterator(direction, length)` 提供沿方向走一段的迭代器（`:415-427`）；`perlin(frequency, seed)` 把球面笛卡尔坐标映射到 [0,1]³ 后调用 `love.math.noise(x*freq+seed, ...)`（`:135-151`）；`distance_to(other)` 用 Vincenty 球面公式 `angle * 6371` 公里（`:540-565`）；`soil_permeability()`（`:437-442`）。
- `POP` 兼作 `Character`（`sote/game/entities/pop.lua:1-60`）：`POP:new(race, faith, culture, female, age, home, location, character_flag)`（`:60`）中 `character_flag=true` 时 `location:add_character(r)`，否则 `location:add_guest_pop(r)`；字段包括 `savings`、`parent/children`、`need_satisfaction`、`inventory/price_memory`、`forage_ratio/work_ratio`、`employer`、`owned_buildings`、`leading_warband`、`province/home_province`、`realm`、`leader_of`、`current_negotiations`、`rank/traits/dna` 等——同一个类同时扮演“人口聚合体”和“可玩角色/精英”，用 `character_flag` 与 `former_pop` 区分 `[归纳]`。
- `Province`（`sote/game/entities/province.lua:10-88`）：`tiles` 集合、`neighbors`、`center`、`movement_cost`、`hydration`、`movement_cost/infrastructure`、`buildings`、`all_pops`/`characters`/`home_to`、`technologies_present/researchable`、`buildable_buildings`、本地市场 `local_production/consumption/demand/storage/prices/local_wealth/trade_wealth`、`foragers/foragers_limit/foragers_targets`、`local_resources`（哈希）+ `local_resources_location`（数组）、`warbands`、`throughput_boosts` 等。`Realm`（`realm.lua:130` `Realm:new`）持有 `capitol`、`provinces`、`primary_race/culture/faith`、颜色、`budget`、`patrols`、`known_provinces`、`tax_collected_this_year`、`leader` 等。
- `ClimateCell`（`sote/game/entities/climate-cell.lua`）与 `Waterbody`（`sote/libsote/hydrology/waterbody.lua:14-66`）见附录字段表。

### 4.2 决策系统：概率门控 + 目标选取 + 效用掷骰

AI 是“王国/角色 -> 遍历全部决策 -> 逐门概率筛选 -> 执行 effect”的 Crusader Kings 风格数据驱动作法。`sote/game/ai/decide.lua` 有两个函数：`de.run(realm)`（`:5-54`）与 `de.run_character(character)`（`:59-118`），循环体完全同构（`:11-50` 与 `:65-114`），区别只在遍历 `RAWS_MANAGER.decisions_by_name` 还是 `decisions_characters_by_name`。对每个决策 `d` 的链：

1. `love.math.random() < d.base_probability`：基础触发概率，用于**廉价地剪枝**（大多数决策在大多数月不会进入后续计算）。
2. `d.pretrigger(root)`：快速前置条件（如是否成年、是否首都等）。
3. 最多 `d.ai_targetting_attempts` 次循环：`d.ai_target(root)` 选主目标 → `d.clickable(root, target)` 可见性检查 → `d.ai_secondary_target(root, target)` 选次目标 → `d.available(root, target, secondary_target)` 可用性检查 → `love.math.random() < d.ai_will_do(root, target, secondary_target)` 最终效用掷骰 → `d.effect(root, target, secondary_target)` 并 `break`。任何一步失败则 `goto CONTINUE` 重试下一个目标，达到次数上限后放弃该决策。
4. 对玩家控制的王国，`de.run` 不被调用（`world.lua:514` 只在非玩家时运行 AI 模块），玩家通过 `Decision` 数据里的 `clickable/available` 决定 UI 中哪些选项可点，点击相当于直接调用 `effect`。

决策对象由 `sote/game/raws/decisions.lua:9-70` 定义字段契约：`primary_target/secondary_target`（`'none'|'character'|'tile'|'province'|'realm'|'building'`）、`sorting`、`name/ui_name`、`tooltip`、`effect`、`pretrigger`、`clickable`、`available`、`ai_will_do`、`ai_targetting_attempts`、`ai_target`、`ai_secondary_target`、`base_probability`、`get_secondary_targets`。仓库内 `Decision.Character:new` 37 处、`Decision.CharacterProvince:new` 15 处、`Decision.Realm:new` 8 处、`Decision.CharacterCharacter:new` 2 处（`grep` 统计），覆盖外交、经济、军事、旅行、官职、党争、人际等。

**事件系统**：`sote/game/ai/events.lua:4-18` 的 `ev.run(realm)`：对王国每省每角色，遍历 `RAWS_MANAGER.events_by_name`，若 `ev.automatic` 且 `love.math.random() < ev.base_probability` 且 `ev:trigger(character)` 则 `ev:on_trigger(character)`。事件模板见 `sote/game/raws/events/template.lua:5-44`：`name`、`event_text`、`event_background_path`、`automatic`、`base_probability`、`trigger`、`on_trigger`、`options`（每项 `text/tooltip/viable/outcome/ai_preference`）。**事件也走概率门控**；玩家事件进入 `events_queue` 后 `world:tick` 检测到 `root == player_character` 就挂起模拟（`world.lua:352-357`），由 `sote/game/scenes/game.lua:656-662` 的事件屏接管，玩家选择后调用 `handle_event` 里预先用 `ai_preference` 挑选的 `best.outcome` 或玩家所选选项（`world.lua:320-344`）。带延迟的事件/行动以“天”为倒计时，在每日 tick 递减（`world.lua:596-653`）。

### 4.3 任务调度、寻路与空间查询

- **无显式任务队列/行为树**：AI 的“意图”体现为概率决策 + 事件/行动队列；角色行动（如旅行、建设、外交）通过 `emit_action(event, root, data, delay_days, hidden)` 排入 `deferred_actions_queue`，每日 tick 递减到 0 时直接调用事件的 `on_trigger`（`world.lua:279-296`、`:611-653`）。没有优先级抢占；队列是 FIFO，玩家事件以“提前挂起 tick”而非优先级队列的方式获得最高优先。
- **寻路**：`sote/game/ai/pathfinding.lua:34-118` 的 `pa.pathfind(origin, target, speed_modifier, allowed_provinces)` 在**省份图**上跑 Dijkstra：`qq` 为待处理集合（Lua 哈希表，值=距离），`get_min` 线性扫描取最小（`:8-19`，文件首行 `-- TODO: use an actual min heap`）；先用 `origin.center.pathfinding_index ~= target.center.pathfinding_index` 快速拒绝跨海/跨陆不可达（`determine-pathfinding-index.lua:4-28` 以 BFS 给每个同 `is_land` 连通块编号并写到 `tile.pathfinding_index`）；然后返回以小时计的旅行时间与省份路径。复杂度在省份数 5,000 量级时 O(V²)，对每次旅行/外交请求按需调用。`province-movement-cost.lua` 在生成期计算各省 `movement_cost`（地形、河流、基础设施等因素，供部落扩张与寻路速度修饰）。
- **空间查询**：没有四叉树/空间哈希；位置关系全部靠 `tile_id` 整数下标与立方球几何公式（`tile.cart_to_index`、`lat_lont_to_index`）以及 `WORLD.tile_to_province` 哈希表。渲染拾取用射线—单位球求交（`game.lua:718-738`）。
- **角色决策的调用频率**：每月一次（经度槽位触发的 `world:tick` 中 `decide.run_character`，`world.lua:567-577`）；王国 AI 模块（探索/财政/军事）也在月度槽内仅对首都省执行（`world.lua:510-524`）；`ai.events.run` 同样每月。事件队列即时部分每个 tick 开头清空。

## 5. 宏观系统

### 5.1 省份生成（`sote/game/world-gen/province-gen.lua:71-583`）

- 目标省份数 `prov_count = 5000`（`:73`），总格数 `tile_count = world_size^2*6`，陆地省期望规模 `expected_land_province_size = tile_count*0.3/prov_count`（约 60 格），水域省 `expected_water_province_size = tile_count*2/prov_count`（约 403 格）（`:75-79`）。
- 生成顺序：①“沿河省” `floor(prov_count/8)` 个（`:272-286`）：随机取有水流（`average_waterflow() >= water_thre=2000`，`:98`）的陆地格为中心，`waterflow_recursion(tile, depth=20, low_waterflow_counter=water_seek=3, province)` 沿河道递归吸收（`:222-256`），并以 `river_search` 搜索 4 步内河道；②“沿海省” `floor(prov_count/5)` 个（`:289-313`）：`coastal_recursion(tile, depth=60, province)`（`:173-192`）只沿 `is_coast` 的同类格扩张；③余下陆地省（`:316-338`）：随机无省陆格为中心，吸收邻居入队；`fill_out(true)`（严格模式：高程差 `< 350`）按期望规模 `×1.1` 上限 BFS 生长，陆地格生长概率 0.5（在河上时 0.3）（`:132-135`），超出规模则原地重入队等下一轮（`:146-147`）；④水域省 `prov_count` 个（`:343-351`），`fill_out(false)`（高程差 `< 700`，`:153`）；⑤补齐所有未归属格（`:355-363`）。
- 省中心重算 `recalculate_provincial_centers`（`:365-400`）：随机抽 20 个格求经纬度平均，取省内曼哈顿经纬距离最近的格为新中心；生成结束后再算一次（`:550`）。源文件中 `Attempting province mergers` 区块（`:404-492`）被 `---[==[ ... --]==]` 整段注释——合并小省逻辑**未启用**；跨省归属校验（`:495-518`）也被注释。最后 `calculate_province_neighbors`（`:10-69`）遍历省格邻居收集邻省，并计算 `on_a_forest`（森林类群系超过一半省格，`:552-577`）与 `on_a_river`。

### 5.2 资源、部落、文化与宗教生成

- **资源**（`resource-gen.lua`）：对每个 tile 遍历 `RAWS_MANAGER.resources_by_name`，依次过滤：陆地/水域（`res.land/water`）、海岸（`coastal`）、必需基岩（`required_bedrock`）、必需群系（`required_biome`）、高程范围、林木覆盖（`conifer+broadleaf`）、是否冰期资源（`ice_age_ice == 0` 跳过），通过后以 `1/base_frequency` 概率落到 tile；最后把每个省的资源汇总到 `province.local_resources` 与 `local_resources_location`（供生产与地图模式使用）。这是**规则表 + 概率放置**，非噪声场。
- **初始部落**（`spawn-tribes.lua`，`st.run` `:151-282`）：种族按专长排序：先 `requires_large_river`，再 `requires_large_forest`，再其余（`:157-179`）；每个种族 `civs = 500 / #order` 个（`:181`；11 个种族 → 500/11 ≈ 45，总计约 500 个初始王国）。随机抽省并 `ProvinceCheck(race, province)`（`:134-149`）：中心为陆地、`foragers_limit >= 5 * race.carrying_capacity_weight`、未被王国占据、若种族需要大河/大林则省必须 `on_a_river/on_a_forest`、`minimum_comfortable_temperature` 与 `minimum_absolute_temperature`（注意代码用 `ja_t + ju_t` 与 `ja_r` 比较，疑似把温度/降水字段弄混，`:145-146` `[归纳]`）、`minimum_comfortable_elevation` 等。`make_new_realm(capitol, race, culture, faith)`（`:21-131`）：建王国、设首都、探索、主种族/文化/信仰；王国颜色 = 文化色 ± 随机 0.2；王国名用文化语言的 `get_random_realm_name()`；`WORLD:set_settled_province(capitol)` 启用其月度更新；初始人口 `pop_to_spawn = max(5, capitol.foragers_limit / race.carrying_capacity_weight * race.fecundity * 0.5)` 个 POP，年龄 `floor(|normal(adult_age, adult_age)|)+1`；生成领袖 `generate_new_noble` 并 `transfer_power`，再生成 `pop_to_spawn/5 + 1` 个贵族竞争者；首都给随机 `infrastructure/local_wealth/trade_wealth = rand*10+10`、初始预算与国库 `rand*20+100`、解锁 `paleolithic-knowledge` 并给 3 次 0.1 概率的早期科技；为未成年 POP 匹配父母（`:108-118`）。之后按队列 BFS 向邻省扩张：`love.math.random() > 0.001 + prov.movement_cost/1000.0` 才考虑扩张（河上省必过），邻省需 `random() > 0.001 + neigh.movement_cost/1000.0 * river_bonus`、同陆地/水域类型、无主、`foragers_limit > 8`（`:223-262`），成功则为同种族/文化/信仰新王国并入队。内陆与山地因 `movement_cost` 高而扩张慢 `[归纳]`。
- **文化/宗教/语言**：`CultureGroup`、`Culture`（`entities/culture.lua:49`）、`Religion`、`Faith`（`entities/religion.lua:26`，如 `burial_rites` 按权重 1/0.8/0.2 抽 burial/cremation/none，`spawn-tribes.lua:210-221`）。`Language`（`entities/language.lua:6-110`）：音素池按频次排序，以“衰减系数”随机截断——`DROPOFF_C=0.96`（辅音）、`DROPOFF_V=0.87`（元音）、`DROPOFF_S=0.80`（音节型），保底 `MIN_C=6, MIN_V=3, MIN_S=2`；音节型 `V/CV/CVn/CVr/CVl/CVC/VC`；再采样 `SAMPLES_ending_province=10, ending_realm=10, ending_adj=5, ranks=2` 个后缀词，供 `get_random_name/get_random_realm_name/get_random_province_name` 组合。
- **教育初始化**（`world-gen/initialize_education.lua`）、**省份水文与移动成本**在 `wl.load_default`/`load_maps` 后的世界初始化链中顺序执行（`sote/game/scenes/world-loader.lua:372-411`）。

### 5.3 经济、社会与政治（`game/economy`、`game/society`、`game/raws`）

- **生产—消费与价格**（`economy/production-and-consumption.lua:102` `pro.run(province)`，1,236 行）：对省内每种贸易品取 `ev.get_local_price(province, good)` 填入 FFI 数组 `market_data`（`price`、`feature`），其中 `feature = exp(-sqrt(price) / (1 + max(storage + production - consumption, 0)))`（`:138`）——价格越高/库存越充足，该商品的“特征权重”越低 `[推断]`；每个用途 `use_case` 的加权价格期望 `get_price_expectation_weighted`（`:82-96`）：`Σ price * feature / total_exp / weight`；随后按 `POP` 的储蓄、需求满足度逐项购买/消费/生产/征用，觅食按 `foragers_targets` 产出具体商品（`forage`，`:264-302`）；就业（`employment.lua:8-…`）：随机抽一个适龄 POP，对每个建筑按当前价格估算利润，装满岗位则跳过，利润极低时 25% 概率解雇，被雇佣者进入 `building.workers`。全局价格动态常量在 `main.lua:97-99`：`PRICE_SIGNAL_PER_UNIT = 0.1`、`PRICE_SIGNAL_PER_STOCKPILED_UNIT = 0.05`、`PRICE_DIFFUSION = 0.3`（价格信号随供需与库存扩散）。
- **省级月度更新**（`realm-economic-update`、`upkeep`、`wealth-decay`、`province-infrastructure`、`society/research`、`society/recruitment`、`society/pop-growth`、`society/court`、`society/education`）与**王国月度更新**（预算、税、教育/国库分支、建筑 `construction`、外交/军事行动）。`society/pop-aging.lua` 每年执行一次年龄与税年重置（`world.lua:669-675`）。
- **军事与外交**：`entities/warband.lua`、`army.lua`、`war.lua`；`raws/events/` 下 diplomacy/negotiations（928 行）、migration（903 行）、raid-events（640 行）、war-events、succession、coup、administration 等事件表（17 个文件、约 3,898 行）；`raws/decisions/diplomacy.lua`（732 行）、`military/_loader.lua`（420 行）定义决策。
- **宏观—微观耦合点**：宏观（省/王国/角色）只在**月度槽位**读取微观环境：`tile:get_climate_data()`（从气候格双线性插值 + 高程递减，读取 256×256 网格）、`tile.sand/silt/clay/soil_minerals`、`tile.grass/shrub/conifer/broadleaf`（植被），再经 `diet-breadth-model` 变为 `foragers_limit`、产出品、温度与承载力；环境本身在运行期不反向随宏观变化（除地形未建模的“世界改造”外），是一个**单向、低频耦合**的设计 `[归纳]`。

## 6. 关键数据模型与数据结构

### 6.1 世界生成期 SoA 数组（`sote/libsote/world.lua:38-111`）

| 数组名 | 元素类型 | 每格字节 | 语义 |
|---|---|---|---|
| `neighbors` | `int32_t[?]`（长 `tile_count*6`） | 24 | 6 邻接索引；五边形第 6 项 -1（5 邻） |
| `colatitude` / `minus_longitude` | `float[?]` | 4+4 | 余纬（弧度）、负经度（弧度） |
| `elevation` | `float[?]` | 4 | 原始高程（米，海平面 0） |
| `true_elevation` | `float[?]` | 4 | 供水流/冰川用的“有效高程”（陆=elev+ice，水=water_level+ice） |
| `hilliness` | `float[?]` | 4 | 粗糙度（来自 DLL `rugosity`） |
| `rock_type` | `uint8_t[?]` | 1 | 14 类岩石枚举（`rock-type.lua`） |
| `rock_layer` | `uint16_t[?]` | 2 | 具体基岩层下标 |
| `volcanic_activity` | `int16_t[?]` | 2 | 火山活动强度（来自 DLL） |
| `plate` | `uint8_t[?]` | 1 | 板块 id（来自 DLL） |
| `is_land` | `bool[?]` | 1 | 陆地标志（湖扩时会被改写） |
| `jan_rainfall/jan_temperature/jan_humidity/jan_wind_speed/jan_water_movement` | `float[?]` | 5×4 | 1 月气候与水流 |
| `jul_*`（5 个） | `float[?]` | 5×4 | 7 月气候与水流 |
| `water_movement` | `float[?]` | 4 | 年平均（或当前模式）地表水流量 |
| `ice` / `ice_age_ice` | `uint16_t` / `uint8_t` | 2+1 | 当前冰厚、冰期冰盖厚度编码 |
| `snow` | `float[?]` | 4 | 积雪水量（融雪模拟用） |
| `sand/silt/clay` | `uint16_t[?]` | 6 | 土壤质地（整数“厘米/单位”） |
| `soil_organics` / `mineral_richness` | `uint16_t[?]` | 4 | 有机质、矿质养分 |
| `soil_moisture` | `float[?]` | 4 | 土壤水 |
| `waterbody_id_by_tile` | `uint32_t[?]` | 4 | 所属水体 id（0=无） |
| `tiles_by_elevation` / `tiles_by_elevation_for_waterflow` | `uint32_t[?]` | 8 | 按高程排序的 tile 索引表 |
| `tmp_float_1..5`、`carry_float_1`、`tmp_bool_1..3`、`tmp_int_1..4` | 混合 | ≈ 6×4 + 3 + 4×4 ≈ 43 | 管线各阶段**复用的暂存数组**（约定见第 7 章） |

设计要点：①数组下标均为 0 基 C 下标（与 Lua 表 1 基不同，所有 `for_each_tile` 回调传 0 基 `ti`，`sote/libsote/world.lua:168-172`）；②`ffi.new(type.."[?]", n)` 定长、无 GC 压力、缓存连续；③用统一命名的工作区数组（`tmp_*`）在阶段间“借”内存，每个阶段开头 `fill_ffi_array` 清零（如 `glacial-formation.lua:748-760`、`gen-sediment-load.lua:269-278`）。代价是**隐式耦合**：阶段 A 的临时结果若未清空会影响阶段 B，必须严格按管线次序调用且各模块开头显式重置（第 12 章列为避坑）。

### 6.2 运行期核心对象字段（节选）

| 对象.字段 | 类型/取值 | 语义 | 布局/容器 |
|---|---|---|---|
| `Tile.tile_id` | number 1..`6*ws*ws` | 主键；`index_to_coords(id)` 得 `(x,y,f)`：`f = floor((id-1)/ws²)`，`y = floor(rem/ws)`，`x = rem - y*ws`（`tile.lua:458-471`） | Lua 数组 `WORLD.tiles[tile_id]` |
| `Tile.is_land / is_fresh` | boolean | 陆/淡水 | 标量 |
| `Tile.elevation` / `waterlevel` | number（米） | 高程；`load_maps` 后陆 ≥1、水 ≤-1 | 标量 |
| `Tile.grass/shrub/conifer/broadleaf` + `ideal_*` | number 0..1 | 四类植被当前占比与理想占比（月度弛豫目标） | 标量 |
| `Tile.sand/silt/clay`、`soil_minerals/soil_organics` | number | 土壤质地（PNG 导入时为深度×比例）与养分 | 标量 |
| `Tile.january_waterflow/july_waterflow` | number | 地表水流量（`load_maps` 中两者都设为年平均 `water_movement`） | 标量 |
| `Tile.has_river/has_marsh` | boolean | 河流/沼泽标志 | 标量 |
| `Tile.ice/ice_age_ice` | number | 冰厚（来自生成世界） | 标量 |
| `Tile.bedrock` / `Tile.biome` / `Tile.resource` | 引用 | 指向 raws 单例 `Bedrock`/`Biome`/`Resource` | 引用 |
| `Tile.real_r/g/b`、`debug_r/g/b` | number 0..1 | 地图模式颜色缓存（每 tile 3 个浮点） | 标量 |
| `Tile.pathfinding_index` | number | 连通域编号（`determine-pathfinding-index` 生成） | 标量 |
| `World.tile_to_province[tile]` | table<Tile,Province> | tile→省反查 | Lua 哈希，键为 Tile 表（对象身份） |
| `World.settled_provinces_by_identifier[k]` | table<Province,Province> × 86,400 | 经度错峰槽位 | Lua 哈希数组 |
| `POP.need_satisfaction` | `table<NEED, table<UseCase, {consumed, demanded}>>` | 需求满足明细 | 嵌套 Lua 表 |
| `POP.price_memory/inventory` | `table<TradeGoodReference, number>` | 记忆价格/库存 | 哈希表 |
| `Waterbody.tiles` / `perimeter` | 数组 / 集合 | 水体格、岸线陆地格 | Lua 数组 / 哈希集合 |
| `Waterbody.type` | 枚举 0..6 | ocean/sea/saltwater_lake/freshwater_lake/river/wetland/invalid | 标量 |
| `Waterbody.water_level / lake_open / drain / source` | number / bool / 引用 / 数组 | 湖水位（或河流流量）、是否排水、汇入水体、来源水体 | 标量/引用/数组 |

**容器选型理由** `[归纳]`：生成期用 FFI 数组是为 1M 规模的遍历吞吐与内存；运行期用 Lua 表是因为需要以对象为键的多对多关系（`tile_to_province`、`province.tiles`、`POP.employer`、`source/drain`）与稀疏属性，且运行时只对**已定居省份**按月做细粒度计算，规模被限制在数百个省份以内（`prov_count = 5000`，但只有被王国占据的省份进入 `settled_provinces`）。

**代码片段（≤30 行，生成期数组分配与邻接存储）**：

```lua
-- sote/libsote/world.lua:6-10, 38-57
local function allocate_array(name, size, type)
    ffi_mem_tally = ffi_mem_tally + size * ffi.sizeof(type) / 1024 / 1024
    return ffi.new(type .. "[?]", size)
end
function world:new(world_size, seed)
    local obj = {}
    setmetatable(obj, self); self.__index = self
    obj.size = world_size
    obj.tile_count = obj.size * obj.size * 30 + 2
    obj.neighbors = allocate_array("neighbors", obj.tile_count * 6, "int32_t")
    obj.elevation = allocate_array("elevation", obj.tile_count, "float")
    ...
end
-- sote/libsote/world.lua:204-207  五边形格第 6 邻居为 -1
function world:neighbors_count(index)
    return self.neighbors[index * 6 + 5] == -1 and 5 or 6
end
```

## 7. 架构范式与解耦机制

### 7.1 范式占比

| 范式 | 在项目中的体现 | 占比判断 |
|---|---|---|
| 数据驱动（RAWS） | `sote/game/raws/` 约 6,500 行 + 子目录（events/decisions/effects/triggers/values 等合计约 1.5 万行）的声明式表；`RAWS_MANAGER` 统一注册表 | 高（玩法数据几乎全在 raws） |
| 过程式管线 + SoA | `libsote/` 世界生成 14 个模块，全部 `xxx.run(world)` 读写共享 FFI 数组与 `tmp_*` 暂存区 | 高（生成期） |
| OOP（Lua 表+元表） | `Tile`、`POP`、`Province`、`Realm`、`Waterbody`、`Culture` 等类；`main.lua` 用 `bs.registerClass` 注册存档类 | 中（运行期实体） |
| 概率式决策/事件 | `decide.lua` 决策链、`ai/events.lua` 自动事件、`Event.options` 的 `ai_preference` | 中（AI 层） |
| 协程分帧 | 世界生成、读档/存档、地图模式刷新、加载界面 | 中（调度层） |
| ECS / Actor / 事件总线 / 插件 | 无 ECS；无真正消息总线，但有事件队列（`events_queue`/`deferred_*`）；无外部插件系统 | 无/弱 |
| 数值模拟 | 气候、水文、冰川、土壤、植被均为手写标量公式（无 PDE 求解器、无流体格子法） | 中（生成期） |

### 7.2 数据驱动 RAWS：注册表 + 构造器 + 载入顺序

`raws.lua:4-80` 的 `load(do_logging)` 每次新世界或读档前重建 `RAWS_MANAGER = require "game.entities.raws_manager":new()`，再按固定顺序调用各 loader：`bedrocks-loader` → `biomes-loader` → 写死一个 `palearctic` 生物地理界 → `needs` → `race-loader` → `jobs-loader` → `trade-goods-use-case-loader` → `trade-goods-loader` → `resource-loader` → `production-methods-loader` → `technology-loader`（并回填 `unlocked_by.potentially_unlocks`）→ `building-types-loader`（回填 `unlocked_buildings`）→ `unit-types-loader`（回填 `unlocked_unit_types`）→ `decisions-loader` → `events-loader`。`RAWS_MANAGER`（`sote/game/entities/raws_manager.lua:1-60`）只是 18 张 `*_by_name`/`*_by_color` 哈希表 + 3 个特殊表：`biomes_load_order`（**数组顺序即匹配优先级**，`biomes-loader.lua:429`）、`trade_goods_list` 与 `trade_good_to_index`（把贸易品名映射到 FFI 数组下标，`production-and-consumption.lua:134-145` 用 `market_data[good_index-1]` 的 SoA 布局）。

- **声明式定义**：如 `Biome:new { name=..., r=..., minimum_trees=forest_threshold, ... }`（`biomes-loader.lua:72-79`）；`Biome:new`（`sote/game/raws/biomes.lua:56-…`）先给所有阈值填 `MIN=-99999999/MAX=99999999` 再覆盖传入字段——**缺省即不限制**，所以 `rocky-wasteland` 只需声明 name/颜色就能作为兜底（`biomes-loader.lua:308-314`）。事件用 `Event:new{ automatic, base_probability, trigger, on_trigger, options }`（`events/template.lua`）；决策用 `Decision.Character:new{...}`（`decisions.lua` 的字段契约）。`events/_loader.lua` 只 `require` 经济、探索、外交三个子目录 `_loader`，与 `sote/game/raws/events/*.lua` 的 17 个文件并存。
- **效果/触发器/价值观模块化**：`raws/effects/` 10 个文件按领域拆分（economic 921 行、political 402 行、military、diplomacy、geography、death、interpersonal、player、messages、generic）；`raws/triggers/` 4 个文件；`raws/values/` 5 个文件（character 价值观、economical、military、political、ai_preferences）。决策/事件的 `effect` 与 `trigger` 大多是对这些模块函数的组合调用 `[归纳]`。
- **mod 与数据扩展**：README 路线图声称 “Modding support for races / resources / technologies / Harmony based mods / Portrait modding” 已完成，但代码里没有独立 mod 目录扫描、清单或热加载机制；实际形态是**把新条目直接写进对应的 `*-loader.lua` Lua 文件**（例如 `race-loader.lua:44-90` 的 `Race:new{...}` 含肖像分层、寿命、温度、效率、需求等全部字段；`portraits/` 下每种族一个肖像目录）。可视为“源码级数据 mod”而非“运行期 mod 包” `[归纳]`。PNG 地图导入（`world-loader.load_default`）是另一种外部数据入口。

### 7.3 管线模块契约与 open-issues 模式

- 生成期模块一律 `xxx.run(world)`（有的带 `world_obj` 参数），内部 `world:for_each_tile(function(ti) ... end)` 或 `for_each_waterbody` / `for_each_tile_by_elevation` 遍历；共享约定：`world.rng`（`libsote.randomness`）用于随机；`world.tmp_*` 作工作区（各模块开头自己 `fill_ffi_array` 清零并绑定局部名，如 `glacial-formation.lua:731-760`、`gen-sediment-load.lua:255-292`）；`enable_debug` 本地开关 + `world:set_debug_rgba` 输出调试热图（`gen-volcanic-silt.lua` 等）。
- **open-issues 模式**（非常值得借鉴的“移植不确定性与原逻辑隔离”手段）：在 `libsote/hydrology/open-issues.lua`、`libsote/glaciation/open-issues.lua`、`libsote/soils/open-issues.lua` 中集中存放“与原 C++ 行为有出入、待确认”的小函数，每个函数附注释解释原实现与取舍，如 `seasonal_humidity`（“Calandiel said it was meant to be phased out, so just use a hardcoded value for now”但最终返回 `world:get_humidity_for`）、`current_saturation` 被恒置 0（“formula in the original is overriden by 0, for as yet unknown reasons”）、`lowest_wetland_thresh` 改为 1500（注释指出原值 15000 疑为复制错误，Demian 说 1500 即可）、`adjust_material_for_province_size_before/after` 与 `use_original` 开关、`calculate_temp_factor_for_retention_mult` 的十档温度表。这样做的好处是把“照抄原版还是修正”的决策从算法主体里剥离，便于逐条对照与回归测试。
- **use_original / align_rng 调试开关**：`glacial-formation.lua:26` `local use_original = true`；`debug-control-panel` 下 `glaciation.align_rng`、`soils.align_rng` 可让某阶段使用 `randomness:new(seed + 19832)` 的独立 RNG 以对齐原 C++ 版的随机序列（`glacial-formation.lua:739-742`、`gen-alluvial-soils.lua:228-230`）。这是移植期**可复现对拍**的实用技巧。

### 7.4 事件队列、协程与热重载

- 事件与延迟行动（见 2.3/4.2）是项目里最接近“事件总线”的部分，但它是显式队列 + 固定消费点（tick 开头、日 tick），没有主题订阅/多播。
- 全局 `WORLD` 是事实上的服务定位器（各模块直接 `WORLD.tiles`、`WORLD.provinces`、`WORLD.climate_cells`）；`libsote` 的气候模块在生成期也直接读全局 `WORLD.climate_cells`（`game/climate/utils.lua:97-122`），说明生成世界与运行世界通过全局单例耦合。
- 热重载：`engine/hot-load.lua` 的 `full_hotswap` 遍历 `package.loaded`，对以 `engine/data/game` 开头的模块逐个 `hotswap`（清缓存并重新 require，同时保持 `_G` 与 UI 输入缓存）；`f9` 执行全量+恢复 `GAME_STATE`/UI 缓存，`f12` 按 `__hot-load-targets.lua` 只重载列表。配合大量“函数内 require”，作者可在不重启 LÖVE 的情况下改代码热更新（`main.lua:246-271`）。

### 7.5 如何避免“系统爆炸”

1. **显式月度流水线**：`world:tick` 中把省份/王国/角色系统排成固定顺序的 `xxx.run(...)` 列表（`world.lua:446-577`），新增系统就是加一行 require + 调用，不引入复杂依赖图；顺序即依赖（先就业→建筑→生产→维护→衰减→基建→科研→招募→人口→王国 AI→角色决策）。
2. **数据表 + 通用执行器**：决策/事件/地图模式都是“注册数据条目（含回调）+ 统一遍历器”，新增玩法只写一个 `new{}` 条目而不是改主循环。
3. **按领域拆分文件**：`raws/effects|triggers|values`、`economy/`、`society/`、`map-modes/`、`world-gen/`、`libsote/{hydrology,glaciation,soils}`。
4. **共享数学/工具模块**：`world-gen-utils.lua`、`climate/utils.lua`、`math-utils.lua`、`color.lua`、`float-utils.lua`。

## 8. 性能优化、并发与 GPU

### 8.1 并发模型

项目**没有多线程**：LuaJIT 2.1 + LÖVE 11.5（`hn` 内 `lua51.dll`、`love.dll`）单线程执行；全部“并行”是协作式协程分帧（世界生成/读档/存档/地图刷新）与 `sote_params` 里交给 DLL 的单任务（`LIBSOTE_StartTask` 只有一个任务在跑并由 `LIBSOTE_IsRunning` 轮询）。README 的已放弃列表也说明多人（曾用 ENet）不再维护；`sote/licensed_libraries_and_assets.txt` 中的 Enet 只是 LÖVE 依赖。

### 8.2 已实证的性能手段

- **粗格气候**：65,536 格气候 vs ~100 万 tile（约 1:15.3），先粗求解后双线性上采样 + 高程递减（`game/climate/utils.lua:154-179`），月内温度/降水/湿度用双端点线性插值（`libsote/world.lua:408-422`）。
- **FFI SoA + 定长数组 + 索引堆排序**：`libsote/heap-sort.lua` 对 `uint32_t` 索引数组做迭代式堆排（`heapify_iterative_with_lambdas2`，`:16-70`），按高程一次排序、后续按序单趟扫描（`world:create_elevation_list`，`libsote/world.lua:469-472`）；避免了 Lua 表排序和重复比较 `[归纳]`。
- **暂存数组复用**：`tmp_float_1..5` 等被各阶段反复借用并 `fill_ffi_array` 清零（如 `calculate-waterflow.lua:15-21`、`gen-dynamic-lakes.lua:317-330`），零 GC。
- **只算已定居省份**：月度经济/社会/角色计算只遍历 `settled_provinces_by_identifier[current_tick_in_month]`（`world.lua:399-402`），未定居省份的环境属性保持静态；并且通过经度把省份分到 86,400 个槽位（`world:set_settled_province`，`:137-148`）把月结工作摊平到整月。
- **帧预算限流**：地图刷新协程每帧最多 `1/120` 秒（`game.lua:421-439`）；tick 推进每帧最多 `1/120` 秒且每 1/30 秒才触发一次（`game.lua:463-485`）；`turbo` 1/10 秒；地图纹理写入循环每 1000 省格/100 省 `coroutine.yield`（`game.lua:2488-2490`、`:2595-2597`）。
- **静态地图模式与空纹理缓存**：`TILE_MAP_MODE_CACHE`/`PROVINCE_MAP_MODE_CACHE`/`DATA_TEXTURES_CACHE`（`game.lua:302-306`、`:2446-2463`、`:2553-2574`）；切换地图模式时先用纯色 `empty_texture` 占位以即时反馈（`game.lua:2352-2353`、`:2362-2363`）；初始化时把所有非 DYNAMIC 地图模式预计算一遍（`game.lua:399-403`）。
- **启动/生成期专用捷径**：`world-gen.lua` 支持从 CSV 预载 hex 坐标映射（`debug.map_tiles_from_file`，“比实时计算更快”，`:29-33`）；土壤生成 `initial_waterflow` 临时把全部质地设为 `333/334/333` 再清零（`world-generator.lua:139-148`）以避免额外场；`gen-rivers`/`gen-sediment-load` 等大量用 `ffi` 整数数组保存 `tmp_int_*` 暂存。
- **确定性哈希代替随机数**：岩层选择用 PCG 哈希 `pcg_hash(rock_type + plate + seed)`（`sote/libsote/gen-rocks.lua:13-20`；`libsote/randomness.lua:75-80` 的 `rand.pcg_hash`）。

### 8.3 主要性能瓶颈（源码证据）

- `gen-bedrock-buffer.lua:34-90`：`tiles_to_expand = 100` 轮，每轮遍历全图两次（贡献与回收），对 1,004,672 格约 1 亿格次 × 每格 6 邻居 → 数百亿级基本操作量级的循环体（实际以合法陆地格与邻居计），是生成期最可疑的耗时点；作者在注释里承认 “More is technically better, but will become costly quickly”。
- `plant-simulation.lua:38-500`：对 ~100 万 tile 逐格做约 100 次浮点运算与 4 套分段函数，纯 Lua 表字段访问（非 FFI），是 `wl.generate()`/`load_default` 中的重量级循环。
- `province-gen.lua`：`prov_count = 5000`，多个随机重试 `while ... WORLD:random_tile()` 循环带 `failsafe > tile_count/2` 上限（`:283`、`:301`、`:326`），最坏情况下退化为 O(随机次数 × 省份数)。
- `libsote/soils/gen-sediment-load.lua` 的 `propagate_drainage` 与 `gen-dynamic-lakes.lua` 的 `water_flow_phase` 都是多轮前沿推进（轮数取决于地形），最坏轮数可达路径长度；均依赖 3.2 的“无等高”保证收敛。
- 运行期的 `production-and-consumption.lua:64` 顶部写着 `-- TODO: rewrite to ffi`，其内层循环对每个商品/用途/需求使用 Lua 表；`pathfinding.lua:1` 的 `-- TODO: use an actual min heap` 表示省份 Dijkstra 为 O(V²)。
- 地图纹理重建：每次刷新先由地图模式 `recalculation` 写 `tile.real_r/g/b`，再由 `_refresh_map_mode` 用 FFI 指针 `ffi.cast("uint8_t*", imageData:getFFIPointer())` 直接写像素（`game.lua:2547`、`:2610-2613`），最后 `love.graphics.newImage` 重新上传整张纹理（1230×1230 RGBA ≈ 6MB，`game.lua:2623`）——CPU 侧循环 + 整纹理重传是动态地图模式的主要开销 `[归纳]`。

### 8.4 GPU 与渲染侧

- 行星网格：`sote/game/scenes/game/planet.lua:5-…` 的 `get_planet_mesh()` 用 8 个立方体顶点与 6 面三角化生成带属性 `VertexPosition(3f)`、`VertexTexCoord(2f)`、`Face(1f)` 的网格；顶点着色器把 `Face` 传给片元着色器（`planet-shader.lua:4-17`）。
- 片元着色器（`game/scenes/game/planet-shader.lua`，783 行）：用 `get_face_offset(face_value)` 把 6 个面映射到 `3×2` 的图集偏移（`:48-66`）；`sample_value_from_sphere` 用四角 `smoothstep` 权重在 tile 中心值间插值（`:170-184`）；另有 `rand_3_1`/`smooth_noise` 三线性值噪声（`:114-127`）与 `simple_function/fancy_function/soft_box/pretty_function` 等插值核（`:149-168`）。由 `game.lua:752-800` 每帧发送的 uniform 包括 `model/view/projection`、`tile_colors`、`province_colors`、`fog_of_war`、`province_index`、`tile_provinces`、`tile_neighbor_province`、`tile_corner_neighbor_realm`、`tile_neighbor_realm`、`world_size`、`clicked_tile`、`player_tile`、`camera_distance_from_sphere`、`time`、`face_id_cubemap` 等；可见领地边界/省份边界/战争迷雾/地表细节混合都在 GPU 完成。
- 颜色数据以 `ImageData` 尺寸 `dim = world_size*3 = 1230`（6 面各 410×410 拼成 3×2）存放（`game.lua:325-336`、`world-gen.lua:68-80`）；`tile_id_to_color_coords(tile)` 把 `index_to_coords` 的 `(x,y,f)` 按面偏移到图集（`game.lua:1846-1877`）。
- 省份 id 纹理固定 256×256，`WORLD.province_count > 256*256` 直接 `error`（`game.lua:348-353`），`_recalculate_province_texture` 以 R,G 两通道编码 id（`game.lua:2388-2417`）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 自研二进制序列化器 `engine/bitser.lua`（1,018 行）

bitser 是从头实现的类型标注式二进制格式（不是 protobuf/CBOR），关键设计：

- **单字节类型标签**（编码 `:155-300`，解码 `:467-684` 对应）：
  - `0..127`：小整数（值 `tag - 27`，覆盖 `-27..100`，最常见值 1 字节）；`245` + int32；`250` + int16；`246` + 8 字节 double；
  - `192..223`：短字符串（`tag*? ` 长度 = `tag - 192`，<32 字节）；`244` + 长度数字 + 原始字节；
  - `128..191`：小引用（`seen[tag - 127]`，<64 号对象）；`243` + 引用号；
  - `224..239`：小资源（已注册资源名字符串，长度 `tag - 224`）；`241` + 资源名；
  - `240`：普通表；`242`：带类名 `classname` 的类实例；`247` nil、`248` false、`249` true、`251` ctype、`252` cdata。
- **共享引用/环**：编码端 `seen` 表把每个非标量对象映射到自增编号（`serialize_value`，`:318-360`），重复出现时只写引用（小引用/长引用）；解码端 `add_to_seen`/`reserve_seen` 对称地维护 `seen` 数组（`:442-450`），所以 `Province.neighbors`、`POP.employer`、`tile_to_province` 等任意图结构可完整往返 `[归纳]`。
- **非递归编码**：`write_table` 等返回一个 `engine.queue` 回调队列，`serialize` 用 `callback_stack` 栈式展开（`:370-394`），避免深递归爆栈（`world.lua:193` 的历史注释“when it crashes its just a stack overflow due to province neighbors”说明曾经的痛点）。
- **可让出协程的异步模式**：`serialize_async`（`:396-440`）在每 1000 个 `Tile` 实例后 `coroutine.yield(tiles_counter.counter)`；`dumpLoveFile_async(fname, value)`（`:871-…`）通过 `coroutine.wrap` 逐步写盘并返回进度；解码 `deserialize`（`:544-745`）是显式的 `tables_queue` + `TableReader` 状态机（`await init/await array value/await dict key/await dict value`），每 10000 个 Tile `coroutine.yield("tiles count", tiles_counter)`；`loadLoveFile_async(fname, progress_table)`（`:917-946`）供加载界面逐帧推进并更新 `WORLD_PROGRESS.total`（`sote/game/scenes/bitser-world-loading.lua:1-30`）。存档场景 `world-saver.lua:25-30` 调用 `dumpLoveFile_async(DEFINES.world_to_load, WORLD)`。
- **类注册**：`registerClass(name, class, classkey, deserializer)`（`:962-1008`）依据类库风格（MiddleClass/SECL/hump.class/Slither/Moonscript）或自定义 deserializer 建立 `class_registry/classkey_registry/class_deserialize_registry/class_name_registry`；本项目类风格是 `Class.__index = Class`（hump.class 风格），因此走 `class.__index == class` 分支选 `deserialize_humpclass`；`main.lua:101-131` 在启动时注册全部可序列化类；未注册类在解码时 `class_registry[classname]` 为 nil 会失败。
- **资源注册**：`register(name, resource)`（`:976-982`）可把大对象（如图片/枚举单例）以短名引用，但主流程未见大规模使用 `[归纳]`。
- **存档一致性**：保存的是整个 `WORLD` 对象图（含 `tiles`、各省/王国/POP/文化/语言/信仰、`climate_cells` 以及作为实例引用的 raws 对象——`Biome`、`Race`、`Technology` 等也在 `registerClass` 列表里）；`OPTIONS` 单独存（`game/options.lua`）；没有找到存档版本号字段或迁移函数（`bitser.lua` 顶部有 `VERSION` 常量但只用于能力判断），升级数据结构时旧档存在兼容风险 `[归纳]`。玩家状态 `player_character/player_province` 都在 `WORLD` 中。

### 9.2 随机性与确定性

- 世界生成：`world.rng = require("libsote.randomness"):new(seed)`（`libsote/world.lua:45`；`randomness.lua:10-16` 封装 `love.math.newRandomGenerator(seed)`，并提供 `get_state/set_state` 以便保存流状态）；`world-gen.lua` 场景以 `math.randomseed(os.time()); seed = math.random(1, 100000)` 随机取种子，调试时用 `debug.fixed_seed` 固定（`world-gen.lua:95-100`）；DLL 侧使用同一 `seed` 作为 `randomSeed`（`libsote.lua:226-251`）。生成世界的随机性依赖 `world.rng` 与若干确定哈希（PCG）。
- 运行期：大量直接使用 `love.math.random()` / `love.math.randomNormal`（决策、事件、POP 生成、省份中心、资源放置等），**全局 RNG 未按世界种子初始化**（只有 `world-gen.lua` 场景里 `randomseed(os.time())`），读档也不恢复全局 RNG 状态，因此运行期结果并非按种子确定；`bitser` 不保存 RNG 状态。README 提到的“checksums and compatibility tests in multiplayer / out-of-sync detection”对应的代码在 FOSS 版中未找到 `[归纳]`。

### 9.3 PNG 地图导入、CSV 覆盖与 Mod 边界

- `sote/game/scenes/world-loader.lua:103-415` 的 `load_default()` 展示了一套完整的“外部 PNG 世界协议”：`default/tectonics.png` 按颜色识别板块（`color.rgb_to_id`）；`waterflow-january/july.png` 的颜色精确对应水流等级（如 `(129,9,9)` 无水流 → `(2,8,209)` 海洋、`(30,125,255)` 咸水湖、`(15,239,255)` 淡水湖、多种彩色对应 800/2000/5259/11250/20000/30000 的流量档位）；`heightmap.png` 灰度以 `sea_level = 94` 线性映射到 ±8000 米；`soil-depth/organics/minerals/texture.png` 用 HSV 的色相编码深度/有机质/矿物与 RGB 比例编码砂/粉/黏比；`ice.png`/`ice-age-ice.png` 按亮度映射 10/25/40 冰厚；`rocks.png` 按颜色映射到 28 种基岩（找不到时回退 `limestone`）。生成后可用 `libsote/world-loader.lua` 的 `dump_maps_from(world)`（`debug.save_maps` 开启）输出 2000×1000 等距投影 PNG（高程按线性灰阶、年降水按HSV、水流分级色、水体/流域循环色、debug 通道）；调试用 CSV 覆盖气候/冰川/土壤（`world-generator.lua:42-108`）。
- 结论：项目的“Mod 支持”实质是 **Lua 数据文件即模组 + PNG/CSV 作为世界数据交换格式**；没有运行期沙箱、脚本 API 版本约定或 mod 加载器。

## 10. 表现层与交互/网络

- **渲染与模拟解耦**：模拟层（`WORLD.tiles[i].real_r/g/b`）只负责把“当前地图模式”下每格/每省的代表色写入字段；渲染层 `_refresh_map_mode`/`_refresh_provincial_map_mode` 把颜色批量拷入 `ImageData`（FFI 指针直写）生成纹理，GPU 着色器负责插值、混合、边界与噪声细节。这种“CPU 写颜色缓存 + GPU 做外观”的分层使新增地图模式只需写颜色函数（`map-modes/*.lua`）而无需改着色器 `[归纳]`。
- **地图模式注册表**：`scenes/game/map-modes.lua:18-…` 的 `new_map_mode(name, icon_name, description, recalculation, granularity, updates_type, texture_interaction, secondary_recalculation)`，共 44 项，如 `diplomacy`、`military`、`races`、`cultures`、`faiths`、`technologies`、`population`、`tile_carrying_capacity`、`biomes`、`itcz`、`plants`、`jan_flow`、`jul_flow`、`koppen`、`jan_rain`、`jul_rain`、`jan_temp`、`jul_temp`、`soil_*`、`plates`、`rocks`、`elevation`、`terrain`、`selected_tile`、`debug` 等。粒度分 `TILE`/`PROVINCE`/`MIXED`，更新类型分 `STATIC`/`DYNAMIC`/`DYNAMIC_PROVINCE_STATIC_TILE`；`refresh_map_mode(async)`（`game.lua:2332-2386`）按粒度创建对应 `update_function` 协程并同时刷新战争迷雾（`_refresh_fog_of_war`，`:2644-2694`，每省 yield）。
- **相机与拾取**：`gam.camera_position` 是球心到相机的三维向量，长度即距离（钳制在 1.015–3.0，`game.lua:581-626`），旋转通过 `cpml.vec3:rotate` 绕上方向/叉积轴实现；`view:look_at` 在靠近极点时翻转 up 向量；透视 60° FOV；鼠标拾取用投影视图逆矩阵求射线并与单位球求交（见 2.4）。
- **UI**：自研立即模式 UI（`engine/ui.lua` 1,637 行：`ui.text_panel`、`layout_builder`、`is_key_held`、`mouse_wheel`、`finalize_frame` 等；`game/ui-utils.lua` 969 行）；场景层级为 `scene-manager` → `world-gen`/`world-loader`/`game`/`main-menu` 等；检查器 Panel 按 `inspectors_table`（`game.lua:135-155`）延迟加载，含 tile/realm/character/market/population/warband/army/building 等 19 个。
- **调试工具**：`--dev` 启用 `engine/lovebird.lua`（本地 HTTP 控制台 `127.0.0.1:8000`，可在浏览器执行 Lua 语句，`main.lua:229-235`）；`f9` 全量热重载、`f12` 有限热重载、`f10` 响应性计数；`PROFILER` 在 `--profile` 下统计并在游戏内显示（`game.lua:1816-1824`）；`libsote/debug-control-panel.lua` 集中调试开关（`fixed_seed`、`save_maps`、`use_sote_*_data`、`align_to_sote_coords`、`glaciation.align_rng` 等）；`libsote/debug-loggers.lua`（多处 logger 调用已被注释掉）；`dump_maps_from` 与 `debug_channels` 热图。
- **世界生成预览场景**（`scenes/world-gen.lua:180-222`）：生成过程中可旋转球体，按 `e/r/t/k/Shift+w` 切换高程/降雨/温度/柯本/水流预览（`refresh_map_mode` 直接复用游戏地图模式函数与 `tile.real_r/g/b`）。
- **网络**：不存在。`README.md:24-27` 明确多人已放弃；`main.lua:30` 注释；存档/输入均本地。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：WorldBox-like 的尺度（平铺网格、几千到几万格、以“上帝之手”改造地形/生物/文明为主）与 SotE（百万格球面、一次性生成、宏观历史）不同。以下按“Must（直接决定环境模拟骨架）/ Should（显著提升真实感或工程效率）/ Nice（锦上添花）”分组，并附适配代价估计（低/中/高）。

### Must

1. **分层生成管线 + 显式状态机** — *为什么*：环境量之间依赖关系严格（岩性→土壤→水文→植被→群系），拆成独立 `run(world)` 阶段可单测、可调序、可替换。*落地*：`enum GenState { Init, Tectonic, Climate, Waterbodies, Waterflow, Glaciers, Soils, Rivers, Ecology, Done }`，每阶段输入/输出字段清单化；世界配置用 JSON/表描述。*来源*：`sote/libsote/world-generator.lua:4-17`、`:171-227`、`:242-286`。*代价*：低。
2. **粗格气候格网 + 双线性上采样 + 高程递减** — *为什么*：气候是空间平滑的大尺度场，没必要逐格求解；256² 格网比 100 万 tile 少约 15 倍计算量。*落地*：`climateGrid[N×N]`（elevation、water_fraction、distance_to_sea、continentality、rain_shadow、hadley、itcz_jan/jul、med、jan/jul rain/temp/humidity/wind），tile 采样 `get_tile_lerp_factors`（4 格权重）+ `TEMP_DELTA_PER_KM=4.3`。*来源*：`sote/game/climate/utils.lua:124-196`、`sote/game/entities/world.lua:94`。*代价*：低（对 WorldBox-like 可用 128×64 或按地图大小自适应）。
3. **气候分量可解释的推导管线**（距海 BFS → 经向陆海盈余移动 ITCZ/Hadley/地中海 → 大陆度/雨影双向扫描 → 5 点平滑 → 合成公式 → 双月插值）— *为什么*：每一量物理含义清楚、参数可调，产生“西岸地中海、内陆干旱、雨影、副热带高压带”等玩家能理解的效果。*落地*：直接照搬顺序与公式；常量见附录 B；用 `sigmoid(±6·lat/90)^6` 加权的东西向扫描做“盛行风”近似。*来源*：`game/climate/buffer-tile-data.lua:17-21`、`calculate-distance-to-sea.lua:3-101`、`calculate-saldo-based-zones.lua:9-67`、`calculate-continentality.lua:4-118`、`post-process-tile-data.lua:4-64`、`climate-simulation.lua:35-275`。*代价*：中（约 600 行）。
4. **按高程排序的单趟多流向汇流 + 大流量不蒸发规则** — *为什么*：一次堆排序后 `for_each_tile_by_elevation` 即可把“降水→下渗/土壤水→蒸发→按高差分配给低邻”全部算完，无需迭代求解；保护大河水系不枯竭。*落地*：`elev` 降序索引数组；每格 `runoff` 分给所有严格更低邻居，权重 `(e_tile - e_nbr)/Σ`；`evap = sqrt(water)/humidity` 仅当 `water < cap` 且温度 >0；提前做等高微扰消平。*来源*：`libsote/world.lua:469-479`、`calculate-waterflow.lua:51-367`、`post-tectonic.lua:5-32`。*代价*：中。
5. **洼地蓄水/溢流/合并的湖泊生成 + 河网分级** — *为什么*：把“水往低处流”自然变成湖泊与水系，河流来自实际的流量场而非噪声。*落地*：多轮前沿推进（`tmp_float_2/3` + 边界列表），无低邻且非水体→建湖、`water_level=elev`、岸线集；水位涨到最低岸时检查合并/排水（`lake_open+drain`）或吞并岸格；河流用 `>2000` 候选、`>=6000` 源头，从河口反向 BFS 建盆地，再按分叉计数拆支流；湿地阈值 `>2000` 且 ≥3 邻达标。*来源*：`gen-dynamic-lakes.lua:19-145`、`:171-315`、`gen-rivers.lua:41-109`、`:145-315`、`:448-515`。*代价*：中-高（最复杂的部分，可先只做汇流+简化的“流到海”）。
6. **大世界用 FFI/typed-array 的 SoA，配固定长度索引与一次性堆排序** — *为什么*：百万级格子在 Lua 里只能是定长数组；临时缓冲区复用避免 GC。*落地*：每个环境量一个 `float[N]`/`uint16[N]` 数组；tile 索引 0 基；`tmp_*` 工作区按阶段清零；邻接表扁平 `N*6`。*来源*：`libsote/world.lua:6-111`、`libsote/heap-sort.lua:111-160`。*代价*：中（若改用 C#/Rust 则用 `Span<T>`/`Vec<T>` 即可）。
7. **tick 分层 + 按空间错峰的周期任务 + 帧预算限流** — *为什么*：把月/年结的重负载均匀摊入 tick，并保证帧时间可控；WorldBox-like 的“每区块 N 月更新”可直接套用。*落地*：`ticks_per_hour=120`、`ticks_per_month=86400`；`slot = floor(经度归一化 × 月内 tick 数)`，`settled_by_slot[slot][province]`；`for _ = 1, 4^speed do tick() ... 超 1/120s break end`；协程刷新每帧 1/120s。*来源*：`world.lua:137-148`、`:368-689`、`:772-773`；`game.lua:421-491`。*代价*：低-中。
8. **植被功能型的乘子模型 + 月度线性弛豫** — *为什么*：四个植物功能型（草/灌木/针叶/阔叶）由水、养分、光、土层深、温度的分段乘子决定理想丰度，玩家从地图模式一看就懂；运行期只需 `v += (ideal - v)*0.005`。*落地*：按 `plant-simulation.lua:175-430` 的参数表（见附录 B）实现，竞争在总量 60000 处软封顶。*来源*：`sote/game/ecology/plant-simulation.lua:38-500`、`world.lua:412-415`。*代价*：低-中。
9. **群系 = 有序的范围匹配表** — *为什么*：无需分类器或决策树，改阈值/改顺序即改地图；可把“第一个匹配者胜出 + 通配兜底”直接搬来。*落地*：`Biome{condMin/condMax}` 数组 + `biomes_load_order`；`slope、aquatic、marsh、icy、elevation、rain、available_water、temp/summer/winter、soil depth/minerals、sand/clay/silt、trees/grass/shrub/dead_land/conifer_frac` 共约 28 个可空条件。*来源*：`sote/game/ecology/recalculate-biomes.lua:3-118`、`sote/game/raws/biomes-loader.lua:5-472`。*代价*：低。
10. **数据驱动 raws + 统一注册表** — *为什么*：把平衡性参数、事件、决策与代码分离；新增内容只写数据条目。*落地*：loader 函数 `Race:new{...}`/`Biome:new{...}`/`Event:new{...}`，`RAWS_MANAGER.*_by_name` + `*_load_order`；在加载完后再做关联回填（`unlocked_by` 等）。*来源*：`sote/game/raws/raws.lua:4-80`、`entities/raws_manager.lua:1-60`。*代价*：低。
11. **存档：带类注册表的二进制序列化 + 协程分帧 + 显式 RNG 状态** — *为什么*：百万格世界无法用文本 JSON 存；bitser 的“类型标签+共享引用+迭代展开”是自研序列化的好范本，但要补上版本号与迁移。*落地*：对象图用类名+字段表；保存 `world.rng` 状态（`get_state`）、全局 RNG 状态与种子。*来源*：`sote/engine/bitser.lua:155-440`、`:544-745`、`:962-1008`；`libsote/randomness.lua:10-40`。*代价*：高（但可先用成熟序列化库替代，关键在字段 schema 与版本迁移）。
12. **开发者工具链：PROFILER、调试热图、PNG 世界导入/导出、固定种子** — *为什么*：环境模拟调参没有可视化几乎无法迭代；SotE 的做法是 `debug_channels` 写 RGBA 热图 + `dump_maps_from` 输出等距 PNG + `fixed_seed`。*落地*：每个生成阶段可选输出一张调试图层；`world_colors` 实时预览；命令行 `--seed --profile`。*来源*：`sote/libsote/world.lua:12-36`、`:587-629`；`sote/libsote/world-loader.lua:261-…` `dump_maps_from`；`sote/main.lua:61-88`、`:169-171`。*代价*：低-中。

### Should

13. **冰川作为独立“冰期+现代”两趟过程**（种子阈值、高程惩罚扩散、冰流、磨蚀物→粉砂→坡度/湿度/温度保留率）。*为什么*：在气候变化或“上帝之手”制造冰河时能给出自然的冰蚀地貌与肥沃冲积带。*落地要点*：直接复用 `glacial-formation.lua:57-84`、`:113-171`、`:218-287`、`:620-718` 的参数；WorldBox-like 可把网格缩到 256²/512² 以控制开销。*代价*：中-高。
14. **岩性/母质驱动的土壤质地与养分** — 用 `rock-qualities.lua` 的 13 类岩石表（砂/粉/黏比例、块状转换、风化率、养分）× 风化乘子（冰劈/流水/生物/坡度）生成 `sand/silt/clay/mineral_richness`，让“山脉=贫瘠、河谷=肥沃”有物理来源。*来源*：`libsote/soils/gen-parent-material.lua:14-104`、`rock-qualities.lua:5-130`。*代价*：低-中。
15. **火山灰/沙丘/冲积等“沉积物事件”做成可插拔扩散器** — 火山灰 35 轮随机扩散（`gen-volcanic-silt.lua:14-57`）、沙丘阈值 8/100（`gen-sand-dunes.lua:21-22`）、冲积沿河洪水位 `sqrt(flow/100)` + 环状沉积（`gen-alluvial-soils.lua:73-155`）。*代价*：中。
16. **概率门控的决策/事件链 + 延迟行动队列** — `base_probability → pretrigger → 目标尝试 → clickable → available → ai_will_do → effect`，以及以“天”倒计时的 `deferred_actions_queue`；很适合 WorldBox 的王国/英雄事件。*来源*：`sote/game/ai/decide.lua:5-118`、`events.lua:4-18`、`world.lua:219-296`、`:596-653`。*代价*：低。
17. **省份/区域生成策略**（沿河/沿海优先 + BFS 生长 + 中心重算 + 邻接表）— 使行政区贴合地形；注意其可配置合并逻辑被注释掉，实际会产生大量小省。*来源*：`sote/game/world-gen/province-gen.lua:71-583`。*代价*：中。
18. **承载力/觅食产出模型**（Holdridge 生物温度 + 植被加权 NPP + 8 类觅食资源 + 饮食广度搜索/处理时间）— 把植被直接变成人口上限与经济产出，连接生态与文明。*来源*：`sote/game/economy/diet-breadth-model.lua:65-148`、`:184-392`。*代价*：中。
19. **open-issues 隔离 + 对拍随机流** — 把“没把握/与原版不一致”的经验规则单列文件、每条配注释与开关（`use_original`、`align_rng`），便于回归对比与后续修正。*来源*：`libsote/hydrology/open-issues.lua`、`glaciation/open-issues.lua`、`soils/open-issues.lua`、`glacial-formation.lua:26`、`:739-742`。*代价*：低（管理习惯）。
20. **地图模式即“颜色函数 + 注册表” + 静态缓存** — 新增图层零渲染代码；把 DOM 式 UI 与模拟解耦。*来源*：`game/scenes/game/map-modes.lua:18-…`、`game.lua:2332-2642`。*代价*：中。

### Nice

21. **柯本气候分类图**（`koppen.lua:57-190`）与太阳年辐照度近似公式（`sun.lua:12-23`）——可直接用于“气候带”图层与植物生长输入。
22. **PNG 世界导入/导出协议**（`world-loader.lua:103-415`、`libsote/world-loader.lua:261-…`）——既可做关卡/地图编辑器替代，也可做生成结果外挂校验。
23. **语言/文化程序化生成**（音素衰减采样 `language.lua:6-110`）——给文明命名增色。
24. **热重载（F9/F12）与 lovebird HTTP 控制台**——开发期提效（`engine/hot-load.lua`、`engine/lovebird.lua`、`main.lua:246-271`）。
25. **fog of war / 省份 id 纹理 / minimap**（`game.lua:2644-2694`、`:2388-2417`、`:388`）——小地图与探索迷雾。

### 该抄什么 / 不该照抄什么（取舍对照）

| 维度 | 值得抄 | 代价 | 不该照抄 | 原因 |
|---|---|---|---|---|
| 气候求解时机 | 生成期在 256² 粗格网一次性求解并缓存（`climate-simulation.lua`、`utils.lua:124-179`） | 不支持地质时间气候漂移（除非重跑整条管线） | 每个 tick 在 100 万 tile 上逐格重算 | 开销增加约 15 倍以上且结果每帧几乎不变 |
| 世界网格 | “生成网格”与“渲染/运行网格”解耦、通过经纬度搬运（`world-gen.lua:17-24`） | 坐标映射代码复杂、penta/edge 特例多、两套索引 0/1 基易错 | 同时维护 Goldberg 六边形与立方球两套网格 | 除非必须兼容两种旧格式；新项目应统一一种球面/平面网格 |
| 内存布局 | 生成期 FFI SoA 定长数组（`libsote/world.lua:38-111`） | 手写索引、无边界检查、共享暂存数组脆弱 | 运行期也给每格建带 30+ 字段的 Lua 对象表并频繁遍历 | 1M 对象表在 Lua 中 GC 与缓存都不友好；运行期只对已定居省做细粒度计算才可接受 |
| 存档 | 类型标签二进制 + 共享引用 + 协程分帧（`bitser.lua`） | 无版本迁移、无校验和；类名硬绑定 | 不写版本号/迁移就上线；把全局 RNG 留空 | 读档后行为不可复现、升级即坏档 |
| 土壤/冰川细节 | 作为可裁剪的可选阶段，阈值/倍率集中在常量与 open-issues | 代码量约 2,600 行、`gen-bedrock-buffer` 100 轮扩散非常耗时 | 原样全量搬到小地图并每帧重跑 | 对 WorldBox-like 应以“一次性地图生成/按需局部刷新”为限 |

## 12. 避坑、失败教训与未竟之处

每条均给出源码证据与触发条件；标注“疑似缺陷”的均未运行验证，需在复现后确认。

1. **README 与代码不一致**：README 写“不包含原始世界生成器”，但 `sote/engine/bins/win/libSOTE.dll`（1.3MB）与 `sote/libsote/` 全套后处理管线（气候/水文/冰川/土壤）均在仓库内且默认 `world_gen = true`（`sote/game/defines.lua:20-22`、`sote/libsote/libsote.lua:156-185`）。*触发*：仅按 README 判断可移植性会漏掉 DLL 依赖。*教训*：移植前先查入口与默认路径。
2. **Windows-only 与固定地址内存保留**：`libsote.init()` 在 `ffi.os ~= "Windows"` 直接失败（`libsote.lua:157-160`）；`init_mem_reserve` 要求 `VirtualAlloc(0x8000000000, 0x5000002000, MEM_RESERVE, PAGE_EXECUTE_READWRITE)` 恰好返回该地址，否则失败（`libsote.lua:125-154`）；`LIBSOTE_Init` 需 Windows 路径。*触发*：Linux/Mac 上新建世界直接报错（README 路线图却把“Linux support”标为已完成，实际是运行器可用而世界生成不可用 `[归纳]`）。*教训*：不要依赖固定虚拟地址；跨平台需自研生成器或纯 Lua 生成。
3. **硬编码调试路径**：`libsote.lua:103-122`（`d:` 盘 `temp` 下 `sote_tilettes.csv`、`sote_world_coord.csv`）与 `world-generator.lua:42-108`（CSV 气候/冰川/土壤覆盖，`d:` 盘 temp 下按 seed 分目录）只在调试开关下启用，但路径硬编码。*触发*：误开 `debug.use_sote_*` 或 `align_to_sote_coords` 即报文件不存在。*教训*：调试输入路径应走配置。
4. **双网格与 0/1 基索引混用**：libsote 全部 0 基 C 下标（`world.lua:168-172`），运行期 `Tile.tile_id` 为 1 基（`tile.lua:46-52`、`:458-471`）；`world:get_elevation_by_index(index)` 返回 `elevation[index - 1]`（`libsote/world.lua:314-316`）便是为跨层适配；此外 `latlon_to_hex_coords`（`hex-utils.lua:55`）对经纬翻转/平移有 `-lat`、`lon+π` 等多处约定（`sote/game/scenes/world-gen.lua:19-20`、`libsote/world.lua:292-297`“using -lat to flip the world vertically”）。*触发*：映射错位一格或南北颠倒。*教训*：只保留一种索引约定并在类型层面区分。
5. **五边形/边/次边邻接特例**：`neighbors` 固定 6 槽、五边形第 6 槽为 -1（`libsote/world.lua:205-207`），任何假设“每格 6 邻”的循环都必须用 `neighbors_count(ti)`；`world-allocator.lua:417-474` 的内/边/次边/五边形四套邻居解析极易在改尺寸时出错（需 `world:check()` 校验格数 `30s²+2`，`world.lua:659-680`）。*触发*：硬编码 6 邻遍历会读到 -1 索引导致越界/错格。*教训*：用度数可变的邻接存储。
6. **共享暂存数组的隐式契约**：`gen-rivers.lua:521-523` 直接把 `world.tmp_bool_1/tmp_bool_2/tmp_int_1` 当作 `true_lake/true_river/fork_count`；`calculate-waterflow.lua` 用 `tmp_bool_1` 标记“未处理”；`gen-sediment-load.lua:258-267` 复用同一批数组作 `moving_*` 与 `stash`；`glacial-formation.lua:731-747` 同样绑定 `tmp_*`。每个阶段靠开头 `fill_ffi_array` 清零（`glacial-formation.lua:748-760`、`calculate-waterflow.lua:15-21`）来保证正确。*触发*：新增阶段或跳过某次清零 → 上一阶段的残留数值污染下一阶段，症状是“换个顺序结果全变”。*教训*：为工作区起语义化名字或每阶段显式借用/归还；不要把 A 阶段的语义映射到 B 阶段而不加文档。
7. **疑似缺陷：气候格平均高程被覆盖而非累加**：`calculate-grid-elevation.lua:29`、`:38` 中 `cell.elevation = world.elevation[i]`（应为 `+=`），随后 `update_climate_cells` 又 `/= tt`（`:8`），导致 `cell.elevation` 被缩小约陆地格数倍；它被风速公式的 `elevation_factor` 使用（`climate-simulation.lua:271-274`）。*触发*：任何依赖格平均高程的风速项都会偏小。*教训*：聚合统计要有断言/自测。
8. **疑似缺陷：距海 BFS 的邻居重复**：`calculate-distance-to-sea.lua:83-95` 中 `top_cell` 用了 `get_id(right, up)`、`bottom_cell` 用了 `get_id(right, down)`，与 `top_right_cell/bottom_right_cell` 重复，缺正上/正下；且第 46-48 行注释分不清 water_fraction 语义。*触发*：距海距离在南北方向偏差。*教训*：八邻域用循环写，不要手抄 8 行。
9. **死代码与永不成立的分支**：`calculate-continentality.lua:43-52` 在 `cell.water_fraction > 0` 分支里又判断 `if cell.water_fraction == 0 then`（永不成立），导致水格 `cont/rs` 恒为 0 的意图只实现了一半；`plant-simulation.lua:155-157` 用 `if sand >= sand_max` 判断黏土通气损失（变量写错）；`:229`、`:343` 把 `shrub_soildepth_floor`/`conifer_soildepth_floor` 当作乘子变量复用（缺省 1，仅在土层过浅时赋值），与阔叶的 `broadleaf_soildepth_multiplier` 写法不一致。*触发*：异常气候/植被分布或与作者截图不符。*教训*：照搬公式前先过一遍变量含义与条件。
10. **预览/导入路径的小 bug**：`world-loader.lua:295-298` 两次都用 `get_ice(r, g, b)` 读 `ice` 图像（`ice_age_ice` 本应读 `ice-age-ice.png`）；`spawn-tribes.lua:142-143` 用 `ja_r` 对比 `race.minimum_absolute_temperature`（应为 `ja_t`）、用 `(ja_t + ju_t)/2` 对比 `minimum_comfortable_temperature`——字段疑似错位。*触发*：default PNG 导入时冰期冰与当前冰相同；部落温度门槛失真。*教训*：成对读写用同一加载函数封装。
11. **已废弃/半成品模块**：`sote/game/world-gen/plate-gen.lua` 是旧版在运行期 WORLD 上做板块生成的遗留（`disable_plate_gen = true`，`:13`），文件内多次 `repeat ... until` 无上限重试（`:110-128`）与混淆的板间扩张逻辑；`province-gen.lua:404-492` 省份合并整段注释；`libsote/soils/gen-bias-matrix.lua:44-56` 明确写“原意图未完成，只把偏置置 1 作占位”；`libsote/hydrology/open-issues.lua:10-25` 的 `add_sea_ice` 仅清雪、`current_saturation` 恒返回 0、`set_water_movement_for_lakes` 把水量清零（“wiping out water movement”）；`climate-simulation.lua:58` `extra_deposit = 0.0` 使 `OROGRAPHIC_LIFT_MULTIPLIER` 项永不生效；`AXIAL_TILT_TEMPERATURE_DEVIATION = 0.0`（`:6`）使轴向倾角项无效；`sote_params` 的 `initialClimateTicks` 被标 SKIPPED（`libsote.lua:63`）；`gen-rocks.lua:30` 注释 “resources, but skip for now”。*触发*：期待这些功能存在。*教训*：以代码实际为准，把“未完成的物理项”显式列出。
12. **性能陷阱**：`gen-bedrock-buffer.lua:34-90` 的 100 轮扩散；`plant-simulation.lua` 对 100 万 Lua 表逐格计算；`province-gen.lua` 大量拒绝采样（`:278-284`、`:296-302`、`:321-327`，各带 `failsafe` 上限防死循环但极端地图下耗时）；`pathfinding.lua:8-19` 线性扫描最小值；`production-and-consumption.lua:64` 自注 `TODO: rewrite to ffi`；`_refresh_map_mode` 每次整张 1230² 纹理 `love.graphics.newImage`（`game.lua:2623`）。*触发*：大地图首次生成分钟级、切图模式卡顿数百毫秒。*教训*：把大循环移到 C/Rust 或改增量；用脏区而不是整图重传。
13. **确定性与存档缺口**：运行期用未设种子的 `love.math.random`（决策 `decide.lua:16`、事件 `events.lua:13`、`spawn-tribes.lua:184` 等），存档不含 RNG 状态；`world.lua:193` 旧注释显示曾因 `province.neighbors` 循环引用而爆栈（现由 bitser 的 `seen` 处理）；无存档版本号/迁移。*触发*：读档后同种子重放不一致、更新字段后旧档加载失败。*教训*：把 RNG 状态纳入存档、存档头写 schema 版本与迁移表。
14. **全局单例与隐式耦合**：`WORLD` 被 `game/climate/utils.lua:97-122`、`reset-cell-data.lua`、`game.scenes.game`、`game.lua` 等直接读写；`libsote` 阶段需要先生成运行期 `WORLD.climate_cells`（`world-gen.lua:110-112` 调 `world.empty()` 的原因）。*触发*：想单独测试生成管线或同时加载两个世界时冲突。*教训*：把世界对象作为参数传递（虽然改动大），至少测试时注入。
15. **文档中的“已完成”与代码现状**：README 声称“Harmony 式 mods”“资源/科技 mod”“Linux support”“multiplayer checksum/out-of-sync detection”等已完成/曾完成，但 FOSS 版代码里没有对应的通用 mod 包加载器、校验和或网络层；`README.md:24-30` 已明确列出放弃项。*触发*：按 README 估功能范围。*教训*：只信代码与测试。

**“不要照抄”清单**：①在 Lua 对象表上对百万格做全量逐格计算（改 SoA 或原生代码）；②`gen-bedrock-buffer` 式 100 轮全图扩散；③每 tick 重算气候/水文；④运行期同时保留两套世界网格（除非确需兼容）；⑤无版本号的二进制存档；⑥共享 `tmp_*` 隐式复用而无文档/断言；⑦未设种子的全局 RNG。

## 13. 关键源码导读路径

1. `sote/main.lua:138-300` — LÖVE 入口 `love.load/update/draw`、bitser 类注册、热键、PROFILER（`main.lua:61-88`）。
2. `sote/libsote/libsote.lua:16-67` — `sote_params` 50 项世界生成参数（原 C++ 模型的全部门面）；`:318-395` 阶段 01 协程与逐格取数。
3. `sote/libsote/world-generator.lua:171-227` — `gen_phase_02` 阶段顺序总表；`:242-286` 生成状态机协程。
4. `sote/libsote/world-allocator.lua:477-524` — 高德堡多面体 `allocate`；`:417-474` `build_neighbors`（六边形/五边形邻接）。
5. `sote/libsote/world.lua:38-111` — 45 个 FFI SoA 数组；`:205-207` 五边形 5 邻；`:469-479` 高程堆排序遍历。
6. `sote/game/climate/buffer-tile-data.lua:17-21` — 气候预处理管线顺序（`run_hex`）。
7. `sote/game/climate/climate-simulation.lua:35-275` — 气候合成公式主体；`:4-33` 常量表；`:276-285` 入口。
8. `sote/game/climate/calculate-continentality.lua:4-118` — 双向扫描大陆度/雨影 + 纬度盛行风加权。
9. `sote/game/climate/calculate-distance-to-sea.lua:3-101` — 多源 BFS 距海（含疑似重复邻居 bug）。
10. `sote/game/climate/koppen.lua:57-190` — 两季近似的柯本分类决策树。
11. `sote/libsote/hydrology/calculate-waterflow.lua:51-367` — 单格水量平衡（雪/融雪/下渗/土壤水/蒸发/汇流）；`:489-517` `cwf.run`。
12. `sote/libsote/hydrology/gen-dynamic-lakes.lua:19-145`、`:171-315` — 前沿水量推进 + 湖泊蓄水/溢流/合并。
13. `sote/libsote/hydrology/gen-rivers.lua:41-109`、`:145-315`、`:353-439`、`:448-515` — 排水盆地、支流拆分、水体拓扑连接、湿地。
14. `sote/libsote/glaciation/glacial-formation.lua:600-618` — `process_age` 的 14 步；`:620-718` 粉砂保留率；`:731-793` `gf.run`。
15. `sote/libsote/soils/gen-parent-material.lua:14-104` — 母质风化乘子；`gen-sediment-load.lua:35-251` — 有机质与泥沙搬运；`gen-alluvial-soils.lua:20-155` — 冲积扇。
16. `sote/game/ecology/plant-simulation.lua:38-500` — 四类植被功能型的阈值与乘子；`recalculate-biomes.lua:3-118` — 群系有序匹配；`biomes-loader.lua:5-472` — 42 群系阈值与载入顺序。
17. `sote/game/economy/diet-breadth-model.lua:65-148`、`:184-392` — 生物温度 NPP、8 类觅食资源、饮食广度模型。
18. `sote/game/entities/world.lua:65-125`、`:137-148`、`:368-689` — 运行期 World 容器、经度错峰槽、tick 全流程。
19. `sote/game/scenes/game.lua:421-491` — 帧预算/加速/tick 推进；`:2332-2694` — 地图模式异步刷新与纹理写入；`:650-850` — 行星渲染与拾取。
20. `sote/game/ai/decide.lua:5-118` — 决策概率链（王国/角色）；`sote/game/ai/events.lua:4-18` — 自动事件；`sote/game/raws/events/template.lua:5-44` — 事件 schema。
21. `sote/engine/bitser.lua:155-440`（编码/标签）、`:544-745`（解码状态机）、`:962-1008`（类注册）。
22. `sote/game/scenes/world-loader.lua:104-390` — default PNG 世界导入协议；`sote/libsote/world-loader.lua:21-40`（流量分级色）、`:261-…` `dump_maps_from`。

## 14. 局限与未验证项

- **`libSOTE.dll` 不可读**：阶段 01（板块构造、板块运动、热点/火山、初始地形、造山带、大陆架/深海分带、DLL 内气候求解）只有一个 1.3MB 预编译二进制；本报告只能从其暴露的 50 项 `sote_params`（`sote/libsote/libsote.lua:16-67`）与输出字段（`sote_vals`）反推其功能范围，**无法给出其算法公式、参数含义的精确验证**。README 所谓“not including the original world generator”与仓库内 DLL 并存，源码层面只能确认 Lua 后处理部分。
- **未逐图元解译的 `sote/libsote/docs/*.drawio`**：已确认是 2024-06/07 制作的 draw.io XML 流程图（`waterflow_01.drawio`、`glacial_formation_01.drawio`），但未解码节点文本，可能包含作者对水流/冰川算法的补充说明。
- **未通读的子系统**：`sote/game/economy/production-and-consumption.lua`（仅读前 90 行与价格公式段，其余 1,100+ 行未逐行）、`sote/game/raws/events/*` 与 `decisions/*` 仅查代表性文件与计数、`sote/game/scenes/game/*inspector*.lua` 与 `widgets/*` 未逐一阅读、`sote/game/scenes/game/planet-shader.lua` 第 200 行之后的 GLSL 细节未逐行、`sote/game/scenes/game/planet.lua` 顶点数组后半、`sote/engine/ui.lua` 与 `game/ui-utils.lua` 未通读、`cpml/` 仅按用途抽查。这些不影响环境模拟与架构结论，但对“玩法/UI 复刻”需补读。
- **未运行验证的疑似缺陷**：第 12 章第 7–10 条的 `calculate-grid-elevation` 覆盖赋值、距海 BFS 邻居重复、大陆度死分支、植被通气条件/土层变量、`world-loader` 冰图重复读取、`spawn-tribes` 温度字段——均基于静态阅读推断，没有执行游戏或编写复现脚本（任务禁止运行仓库代码）。可能在作者的实际环境中因字段默认值/调用顺序而表现不同；迁移前应写最小复现用例确认。
- **性能数字**：仓库没有基准测试输出；本报告关于“约 120MB 内存”“生成分钟级”“纹理 6MB”等均为按字段与尺寸的估算 `[推断]`，未实测。`PROFILER`/`profiling-helper` 会在运行时打印各阶段毫秒数（`libsote/profiling-helper.lua:13`、各模块 `run_with_profiling`），如能运行可验证。
- **提交史**：本地仓库仅 1 条提交（浅克隆），无法确认各模块演进顺序、哪些代码属于“原版移植”、哪些是后来新增；PR 名 `worldgen_12` 与文件内 2024-07 注释只提供间接线索。
- **测试覆盖极低**：`sote/test/` 只有 `test-hydrology.lua`（5 行）调用 `libsote/hydrology/test-waterflow.lua` 的单格黄金值断言（`test_c1` 因代码路径不可达而留空，`:21-24`）；`lunatest.lua` 是通用框架。气候、冰川、土壤、经济、AI 均无测试。
- **README 声明未证实项**：Harmony 式 mods、资源/科技 mod、多人校验/失步检测、Linux 支持、海洋洋流（README 写“静态 model implemented for world generation”，但 Lua 代码中未找到洋流实现）、`soils/gen-sand-dunes.lua` 与 `gen-sediment-load.lua` 的完整分支等未逐一验证。
- **外部资料**：未联网查证官方 Wiki/itch 页面或旧版 C#/Rust 代码；所有结论仅来自本仓库。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`love.load(args)`（`sote/main.lua:138-227`）→ 解析参数/选项 → `scene-manager.init()`（`sote/game/scene-manager.lua:36`）；主菜单“新游戏”经 `scene-manager.transition("world-loader")`（`:57-…`）进入 `world-loader` 场景，按 `DEFINES` 分支创建协程（`sote/game/scenes/world-loader.lua:37-51`）：`world_gen` → `wl.generate()` 或经 `world-gen` 场景的 `world_generator.get_gen_coro`；完成后 `transition("game")`。进入游戏后每帧：`love.update(dt)`（`main.lua:229-236`）→ `scene-manager.update(dt)` → `gam.update(dt)`（`game.lua:442`）→ `handle_map_refresh()` 若地图协程活跃则只推进它并 `return`；否则 `time_since_last_tick += dt`，超过 `1/30` 秒且未暂停/无玩家事件时执行 `for _ = 1, 4^gam.speed do WORLD:tick() ... end`，单帧最多累计 `timer_threshold = 1/120` 秒的 tick 时间（`game.lua:421`、`:463-485`）。`WORLD:tick()`（`world.lua:368`）从消费 `events_queue` 开始，随后进入经度错峰的月度槽位与小时/日/月/年推进。绘制：`love.draw()`（`main.lua:238-242`）→ `scene-manager.draw()` → `gam.draw()`（`game.lua:650`）→ 相机/拾取 → 以行星着色器与 `tile_color_texture` 等绘制 `planet_mesh`。

**(2) 一次 tick 的状态变化顺序与系统依赖？**
（a）清空 `events_queue`：每个事件 `handle_event` 选最优选项执行 `outcome`；若根是玩家角色则置 `pending_player_event_reaction=true` 并提前返回（`world.lua:352-392`）。（b）`sub_hourly_tick`、`current_tick_in_month` 自增（`:396-397`）。（c）若当前槽位有已定居省份：① 植被弛豫 `tile.conifer = conifer*(1-0.005)+ideal_conifer*0.005` 等四类 + `dbm.accumulate_foraging_production` → `set_foraging_targets`（必要时 `cultural_foragable_targets`）② 首都省 `realm_economic_update.prerun(realm)` ③ 每省 `employ` → `buildings-updates` → `production-and-consumption` → `upkeep` → `wealth-decay` → `province-infrastructure` → `research` → `recruitment` → `pop-growth` ④ 每王国（非玩家）`exploration`/`treasury`/`military` AI → `construction` → `court` → `education` → `realm_economic_update` → `ai.events` → 巡逻队 `military_effects.patrol` ⑤ 每角色 `decide.run_character`（`:399-579`）。依赖顺序即“就业→建筑→生产→维护/衰减/基建/科研/招募→人口→王国→角色”。（d）`sub_hourly_tick == 120` → 小时+1（`:583-586`）；（e）`hour == 24` → 日+1，推进 `deferred_events_queue`/`deferred_actions_queue` 的日倒计时（`:588-657`）；（f）`day == 31` → 月+1、`current_tick_in_month = 0`，若到 12 月则年+1并 `pop-aging.age` 所有省份、清 `tax_collected_this_year`；月末 `OPTIONS.update_map` 为真时 `game.refresh_map_mode()`（`:658-683`）。（g）`PROFILER:end_timer("tick")`。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
全部走 `raws/` 数据层：新增种族改 `sote/game/raws/race-loader.lua` 加一个 `Race:new{...}`（并准备 `portraits/<race>/` 分层图，见 `race-loader.lua:44-90`）；新增群系在 `sote/game/raws/biomes-loader.lua` 加 `Biome:new{...}` 并把对象插入 `RAWS_MANAGER.biomes_load_order` 的正确优先级（`:429-472`，越靠前越优先）；新增贸易品/用途在 `trade-goods-loader.lua` / `trade-goods-use-case-loader.lua` 与 `raws.lua` 的加载顺序；新增建筑/生产方法/科技/兵种/资源分别在 `building-types-loader.lua`、`production-methods-loader.lua`、`technology-loader.lua`、`unit-types-loader.lua`、`resource-loader.lua`，`raws.lua:37-55` 会在加载后自动回填 `unlocked_by.potentially_unlocks/unlocked_buildings/unlocked_unit_types`；新增事件/决策写在 `raws/events/**`（`_loader.lua` 汇总 require）或 `raws/decisions/**`，`effect` 调用 `raws/effects/*` 与 `raws/triggers/*`、`raws/values/*`；本地化文本放 `events/_localisation.lua`；若新增的是**实体类**（新 Lua 类而非数据条目），必须在 `sote/main.lua:101-131` 用 `bs.registerClass("Name", require "...").Class` 注册，否则存档无法反序列化。旧版 `world-gen/plate-gen.lua` 不在主流程（运行时 `WORLD` 已由 `world_generator` 生成或 PNG 导入）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
以角色为例（`Character` 即 `POP`，`pop.lua:1-60`）：月度槽位触发 `decide.run_character(character)`（`decide.lua:59-118`）→ 遍历 `RAWS_MANAGER.decisions_characters_by_name` → `base_probability` 掷骰 → `pretrigger(character)`（快速前置，如年龄/身份）→ 至多 `ai_targetting_attempts` 轮：`ai_target(character)`（读该角色所在省/王国状态，返回目标省/角色/地块）→ `clickable` 可见性 → `ai_secondary_target` → `available`（资源、距离、关系等条件）→ `ai_will_do(...)` 概率掷骰 → `effect(character, target, secondary)`。`effect` 往往修改状态并调用 `WORLD:emit_action(event, root, data, delay_days, hidden)` 排入 `deferred_actions_queue`（`world.lua:279-296`）；随后每日 tick 递减 `delay`，归零时执行 `RAWS_MANAGER.events_by_name[event]:on_trigger(character, data)`（`world.lua:611-653`）；任务完成时可再 `emit_event(...)` 或修改省/王国属性。若该结果涉及玩家，则 `emit_event` 把事件放入 `events_queue`，下一 tick 开头 `event_tick` 发现 `root == player_character` 后挂起模拟并弹出事件屏（`world.lua:352-357`、`game.lua:656-662`），玩家选择后 `handle_event` 用选项 `outcome()` 执行（`world.lua:320-344`）。自动事件（不弹窗）由 `ai.events.run` 每月对每省每角色做 `automatic && random < base_probability && trigger` 判定（`ai/events.lua:4-18`）。

**(5) 实体如何存储、索引、查找、销毁？**
- 存储：`Tile` 存 `WORLD.tiles[tile_id]` 数组，`tile_id` 1 基、由 `coords_to_index(x,y,f)=1+(x + y*ws + f*ws²)`（`tile.lua:473-476`）唯一确定；`Province`、`Realm` 以 `WORLD.entity_counter` 自增 id 存哈希表（`province.lua:84`、`world.lua:90`、`:117-122`）；`POP` 存于 `province.all_pops`/`province.characters`（角色）与 `building.workers`（雇员），并有 `home_province`/`province` 位置；`Waterbody` 存 `WORLD.waterbodies[id]`（`waterbody.lua:14-37`）。
- 索引：`WORLD.tile_to_province[tile]`、`tile_to_plate[tile]`、`tile_to_climate_cell[tile]`（以 Tile 对象为键，`world.lua:78-80`、`:133-135`）；`province.neighbors`、`province.tiles`；`realm.provinces`；`settled_provinces` 与 `settled_provinces_by_identifier`（`:78-85`）；`ordered_provinces_list` 供渲染顺序遍历；raws 用 `RAWS_MANAGER.*_by_name`/`_by_color`；寻路用 `tile.pathfinding_index`（连通域编号）。
- 销毁/回收：水体有显式回收表 `killed_waterbodies`（`libsote/world.lua:500-534` `create_waterbody` 复用被 kill 的 id，`kill_waterbody` 清空 `wb.tiles` 并把 id 归还）；`POP.dead` 标记 + 省份检查 `province.characters[character]` 确保一致性（`world.lua:629-645`）；省份删除逻辑在 `province-gen` 中被注释掉（`province-gen.lua:483-491` 仅演示 `WORLD.provinces[id] = nil`）。运行期没有通用对象池，依赖 Lua GC。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路在**省份图**上：`pa.pathfind(origin, target, speed_modifier, allowed_provinces)`（`ai/pathfinding.lua:34-118`）用 Dijkstra，`qq` 哈希表存待处理省及距离、`get_min`（`:8-19`）线性扫描取最小（文件首行 TODO 明说未用堆），故单次最坏 O(V²)（V 为可达省份数，省份总数 5,000，实际受 `allowed_provinces` 与连通域限制）；先用 `origin.center.pathfinding_index ~= target.center.pathfinding_index` 拒绝跨陆/跨海请求（`determine-pathfinding-index.lua:4-28` 以 BFS 给每个同 `is_land` 连通块编号），`prev`/`distance_cache` 为本次调用局部表，**没有跨请求路径缓存**（`visited/distance_cache/prev/qq` 均为函数内局部，`:45-54`）；`speed_modifier` 默认返回 1，可由调用方传入基于 `province.movement_cost` 的速度场；返回时间为小时单位。空间查询无四叉树/网格哈希：坐标→索引是 O(1) 立方球算术（`tile.cart_to_index`/`index_to_coords`、`lat_lont_to_index`），邻接由固定偏移/立方翻面表（`get_neighbor`）；渲染拾取用射线—球求交（`game.lua:718-738`）；距离用 Vincenty 球面公式（`tile.lua:540-565`）。`libsote` 侧六边形世界用预计算扁平邻接表（`neighbors[tile*6+k]`，O(1)）。

**(7) 世界如何生成、随机性/种子如何管理？**
流程：`world-gen` 场景取 `seed = math.random(1,100000)`（`debug.fixed_seed` 可固定，`world-gen.lua:95-100`）→ `world_generator.get_gen_coro(seed)` → `libsote.init()` → `worldgen_phase01_coro(seed)` 把 seed 写入 DLL 参数 `randomSeed` 并执行任务 `init_world`（`libsote.lua:226-251`、`:318-353`）→ `generate_world(seed)` 分配高德堡网格并逐格取数 → `post-tectonic` → `gen_phase_02()`（第 3 章表）。随机性来源：DLL 内的 `randomSeed`；Lua 侧 `world.rng = libsote.randomness:new(seed)`（封装 `love.math.newRandomGenerator(seed)`，可 `get_state/set_state`，`libsote/randomness.lua:10-40`、`libsote/world.lua:45`）用于冰川/沙丘/火山灰/冲积等扩散；确定哈希 `rand.pcg_hash(rock_type + plate + seed)` 用于岩层选择（`gen-rocks.lua:13-20`）。运行期：决策/事件/POP/省份生成等使用全局 `love.math.random`（`decide.lua:16`、`events.lua:13`、`spawn-tribes.lua:56`、`province-gen.lua:132`），而 `math.randomseed(os.time())` 只在 `world-gen.lua:96` 附近调过一次，读档不恢复 RNG 状态，因此运行期行为与种子无确定绑定。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
保存入口 `game/scenes/world-saver.lua:25-30`：`bitser.dumpLoveFile_async(DEFINES.world_to_load, WORLD)` + `clearBuffer()`；读取 `scenes/bitser-world-loading.lua:1-30`：`bs.loadLoveFile_async(...)` 并把返回的根对象赋给 `WORLD`。覆盖的是整个 `WORLD` 对象图（`tiles`、`provinces`、`realms`、`climate_cells`、`settled_provinces*`、队列、玩家角色/省份、以及被序列化为实例的 raws 对象），`OPTIONS` 单独由 `game/options.lua` 读写；适用类必须已在 `main.lua:101-131` 注册，编码用类型标签 + `seen` 共享引用保证环/别名一致（`bitser.lua:210-360`、`:442-745`），解码是 `tables_queue` + `TableReader` 状态机。**不一致点**：没有存档头/版本号/迁移表（`bitser.version` 只是格式版本）；RNG 状态未保存（运行期全局 RNG 与 `world.rng` 都不在 `WORLD` 中——运行期 `world.lua:65-125` 无 `rng` 字段；`libsote.world` 的 `rng` 不随存档保存）；保存/读取过程依赖协程 `yield` 推进进度条（`bitser.lua:396-440`、`:544-554`），中途异常难以恢复；`defines.lua` 的 `world_size` 改变会使旧档 tile 几何失配。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
生成期：①冰川前沿/冰流、湖泊前沿、沉积物前沿、河网拆分都是多轮 BFS/前沿扫描（`glacial-formation.lua:268-287`、`gen-dynamic-lakes.lua:297-315`、`gen-sediment-load.lua:150-227`）；②`gen-bedrock-buffer.lua:34-90` 的 100 轮全图扩散是明显热点；③`plant-simulation.lua` 对百万 Lua 表逐格计算。作者的缓解：FFI SoA + 堆排序（`libsote/world.lua:38-111`、`heap-sort.lua`）、粗格气候（256² vs 100 万 tile）、`gen_phase_02` 各阶段 `run_with_profiling` 计时并打印毫秒（`libsote/profiling-helper.lua:36-40`）、调试开关临时关闭昂贵阶段/载入预计算映射（`world-gen.lua:29-33`）、`fixed_seed`/`align_rng` 复现。运行期：①`world:tick` 只在 `1/30` 秒节拍触发，每帧最多 1/120 秒预算、速度档 `4^speed` 但超时即止（`game.lua:463-485`）；②月度省份结按经度分到 86,400 槽（`world.lua:137-148`）；③只更新 `settled_provinces`（`world.lua:399-409`）；④地图模式刷新协程每帧 1/120 秒（`game.lua:421-439`）、静态模式缓存与空纹理占位（`game.lua:2446-2463`、`:2553-2574`）；⑤纹理写入用 FFI 指针直写（`game.lua:2599-2613`）。仍然低效的地方见第 8.3 节与第 12 章第 12 条（`pathfinding.lua:1` TODO、`production-and-consumption.lua:64` TODO）。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **加一个地图图层/信息视图**（如“水源/肥力/危险度”）：在 `sote/game/map-modes/<category>.lua` 写一个 `function(clicked_tile_id) ... 写 tile.real_r/g/b 或 province.center.real_r/g/b ... end`，并在 `sote/game/scenes/game/map-modes.lua:18-…` 调 `new_map_mode(...)` 注册（粒度/更新类型/是否纹理交互），无 rendershader 改动；异步刷新与缓存由 `game.lua:2332-2642` 自动处理。
- **加一个“上帝行动”/新玩法指令**：若作用于角色/王国，沿用 `raws/decisions/*` 的 `Decision.CharacterProvince:new{...}`/`Decision.Realm:new{...}`（`raws/decisions.lua:26-70` 字段契约），写 `pretrigger/target/available/ai_will_do/effect`，UI 会自动出现在决策面板（`sote/game/scenes/game/inspector-character-decisions.lua`、`macrobuilder`/`macrodecision`），效果调用 `raws/effects/*`；若是一次性脚本动作，可在 `sote/game/scenes/game.lua:283-408` 的 `gam.init` 注册热键或按钮回调，直接改 `WORLD` 状态后调 `gam.refresh_map_mode()` / `gam.update_map_mode(...)`。
- **原地改造地形/气候**（真正“上帝之手”）：`Tile` 的 `elevation/is_land/sand/silt/clay/ice/biome/resource` 都是可写字段；改完后可重新调用独立阶段函数——`game.climate.climate-simulation.run()`（会重算全局 `WORLD.climate_cells` 需要 `reset-cell-data.run()` 等，注意其操作全局 `WORLD`）、`game.ecology.plant-simulation.run()`、`game.ecology.recalculate-biomes.run()`、`game.world-gen.resource-gen.run()`、`determine-pathfinding-index.determine()`，再 `refresh_map_mode()`；生成期的细粒度函数同理按 `world-generator.lua:171-227` 的次序可单独调用（如 `gen-dynamic-lakes.run(wg.world)`），但需保持 `tmp_*` 清零与 `true_elevation`/`soil` 等前置字段一致（第 12 章坑 6、7）。
- **加生成期阶段**：在 `world-generator.lua:171-227` 的 `gen_phase_02()` 中插入一个 `run_with_profiling(function() require "libsote.xxx".run(wg.world) end, "xxx")`，新模块照 `libsote/glaciation/open-issues.lua` 的 `run(world)` 约定读写 SoA 数组。
- **加事件/剧情**：`raws/events/*` + `_localisation.lua`，自动事件由 `ai/events.lua` 月度触发，带延迟的行动由 `emit_action` 入队，玩家可见事件走 `emit_event` 并在下一 tick 暂停等待选择。

