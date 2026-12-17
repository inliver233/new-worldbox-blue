# 02-gaia-maker 深度调研报告：Gaia Maker

> 本报告基于 `repos/02-gaia-maker` 源码快照（单一 commit）逐文件精读；所有路径均为相对仓库根的路径。推断均标注 `[推断]` / `[归纳]` / `[自述]`。行号以本次读取的源码为准。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：Gaia Maker / https://github.com/garkimasera/gaia-maker / `repos/02-gaia-maker`
- commit：`246ba31bf7f7e5341b865bf18e9fea175d04c0fb`，提交时间 `2026-06-24T17:20:20+09:00`（`git log` 仅 1 条提交“Pngcrush”，为压缩后的源码快照而非完整开发历史）。
- 规模：309 个文件（不含 `.git`）；74 个 `.rs` 文件，Rust 代码合计 17,543 行（`src/` 下 `wc -l`）；160 个 png、31 个 ron、18 个 toml、17 个 ogg。`src/` 仅 3 个子目录：`src/planet/`（28 个模块）、`src/ui/`（21 个模块）、`src/platform/`（4 个文件）。
- 许可证：代码 GPL-3.0（`Cargo.toml:5`、`LICENSE`）；`assets` 下为 CC BY 4.0（除字体外），README 注明预编译包含不在仓库中的非自由素材（`README.md`）。
- 版本 / 平台：`Cargo.toml:3` 版本 `1.0.1`，Rust edition 2024；Steam 版本对应 app 3662040；同时有 wasm/itch 构建（`Cargo.toml` 的 `wasm32` 依赖、`src/platform/wasm.rs`）与 deb 打包元数据（`Cargo.toml` `[package.metadata.deb]`）。
- 维护状态：CI 为 `cargo check/test/fmt/clippy -D warnings`（`.github/workflows/ci.yml`），但源码内 grep `#[test]` 为空，仓库无单元测试；有持续打磨迹象（clippy 白名单、profiling profile、`.clippy.toml`）。综合判断为“已发布 1.0.1 的独立游戏、以快照形式开源、单人维护”[归纳]。
- 关键锚点：版本号与许可证在 `Cargo.toml:3-5`；窗口标题由 `APP_NAME` 拼接（`src/main.rs:38`）；native 数据目录为 `dirs::data_dir()/gaia-maker`（`src/platform/native.rs:24-26`），wasm 端 `SAVE_DIRS_LIMIT = true`（`src/platform/wasm.rs:5`）；CI 在 33 行内串跑 `check/test/fmt --check/clippy -D warnings`（`.github/workflows/ci.yml:20-33`），但 `src/` 中 `#[test]`/`#[cfg(test)]` 计数为 0；`TILE_SIZE=48`、`KELVIN_CELSIUS=273.15`、`RAINFALL_DURATION=360`、`AnimalId=ArrayString<20>` 见 `src/planet/defs.rs:13-19`；默认参数文件 477 行（`assets/planet.params.ron:1`），生物群系 142 行（`assets/biomes/list.biomes.ron:1`），建筑 75 行（`assets/structures/list.structures.ron:1`）。
- 一句话定位：以真实天文/热力学量纲为骨架、用查表函数逼近行星气候与碳循环，再叠加生态位/演化/文明/事件模拟的“行星改造（terraforming）上帝模拟器”；Bevy 0.15 只承担应用框架、渲染与 UI，模拟本体是纯数据 + 过程式函数。

## 1. 项目定位与架构总览

### 1.1 设计目标

玩家在一个 128×64（默认，`assets/planet.params.ron:399`）的全球经纬网格上，通过放置设施（制氧机、造雨机、加热器、碳捕获器、施肥厂、赠礼塔）、太空工程（聚变堆、戴森群单元、轨道镜、冰/氮/碳输入器、离子辐照器）、动物投放与文明催化、以及天灾式工具（火、黑尘、气溶胶注入、瘟疫、火山、太阳射线），把不同初始条件的星球（大陆、沙漠、冰封、荒芜、群岛、教程 6 种）改造成宜居世界并观测文明的兴衰。

与《WorldBox》的差异很关键：它**没有逐格生命/国家代理对象**，而是“全球物理场 + 每格标量属性 + 极少数离散实体（每格一个建筑、至多 3 个动物槽）= 宏观统计式模拟”。这让“行星尺度物理一致性”成为核心，而个体自由度非常低。

### 1.2 顶层模块图

```
main.rs (App 组装 / 插件注册 / GameState / GameSpeed / GameSystemSet)
├── src/planet/            —— 纯模拟领域层（除 Resource 标记外基本不依赖 Bevy）
│   ├── defs.rs        —— 所有数据类型、枚举、Params/SimParams/EventParams
│   ├── mod.rs         —— Tile / Planet / Building 及 Planet::advance 主流程
│   ├── sim.rs         —— Sim 临时工作区（双缓冲数组）与刷怪/演化辅助
│   ├── new.rs / map_generator.rs / initial_conditions.rs —— 世界生成
│   ├── heat_transfer.rs / water.rs / atmo.rs / biome.rs —— 物理-气候-生态底层
│   ├── animal.rs      —— 动物种群、扩散、进化、文明起源概率
│   ├── civ.rs / civ_energy.rs / war.rs / plague.rs / decadence.rs / exodus.rs —— 文明宏观
│   ├── tile_event.rs / event.rs / geological_event.rs —— 时效事件与全球事件
│   ├── buildings.rs / action.rs / resources.rs —— 建筑效果、玩家操作、资源
│   └── stat.rs / report.rs / monitoring.rs / achivement.rs / requirement.rs / debug.rs
├── manage_planet.rs   —— 模拟驱动系统（节流推进、存档事件、GlobalData）
├── saveload.rs        —— MessagePack + 头部长度的存档格式
├── src/platform/          —— native.rs / wasm.rs 平台抽象（文件、窗口、日志、线程池）
├── assets.rs          —— RON 数据资产加载并合并为 Params 资源
├── draw.rs / overlay.rs / screen.rs —— 2D 精灵地图渲染、叠加层、相机与输入
├── action.rs          —— CursorAction 事件 → 调用 Planet 的上帝工具
├── src/ui/                —— bevy_egui 面板（toolbar/map/stat/control/animals/…）
├── audio.rs / title_screen.rs / text_assets.rs / conf.rs / tutorial.rs / …
└── assets/            —— planet.params.ron、biomes、structures、animals、start_planets、text
```

依赖方向是严格的单向：`src/ui/`、`draw.rs`、`action.rs`、`manage_planet.rs` 依赖 `src/planet/`；`src/planet/` 不引用任何 UI/渲染类型（仅 `src/planet/civ.rs:238` 读取 `crate::tutorial::CIVILIZEABLE` 这个 `AtomicBool` 全局开关，是一个轻微的反向耦合）。

### 1.3 入口与插件组装

`src/main.rs:79-113` 通过 `App::new()` 注册 `DefaultPlugins`（限制 feature 为 `bevy_asset/bevy_core_pipeline/bevy_image/bevy_render/bevy_sprite/bevy_window/bevy_winit/multi_threaded/x11/webgl2/webp`，见 `Cargo.toml`），再装配 14 个自定义插件：`GzPlugin`、`TextAssetsPlugin`、`ImageAssetsPlugin`、`ConfPlugin`、`AssetsPlugin`、`OverlayPlugin`、`ScreenPlugin`、`UiPlugin`、`GameAudioPlugin`、`TitleScreenPlugin`、`DrawPlugin`、`ActionPlugin`、`ManagePlanetPlugin`、`AchivementPlugin`，最后插入 `WinitSettings::game()` 与 `GameSpeed` 资源。命令行参数 `--num_threads`（默认 4）、`--log_file`、`--launcher_port` 在 `src/main.rs:40-61` 解析；线程数同时传给 rayon 全局池与 Bevy `TaskPoolPlugin`。

### 1.4 一次典型运行的数据流

1. 启动进入 `GameState::AssetLoading`；`AssetsPlugin`（`src/assets.rs:40-51`）用 `bevy_asset_loader` 加载文本、`PlanetAssetCollection`、UI 贴图、生物群系/建筑贴图、音效、音乐、致谢。
2. `OnExit(AssetLoading)` 时 `create_assets_list`（`src/assets.rs:182-411`）把 `planet.params.ron`、`list.biomes.ron`、`list.structures.ron`、所有 `*.animal.ron`、`*.start_planet.ron` 合并成一个 `Params` 资源；同时为每个生物群系按 3×3 拼块生成 `TextureAtlasLayout`、为动物 3×2 图集、建筑图集建布局（`src/assets.rs:242-358`）。`set_text_global` 合并多语言 TOML 到全局 `RwLock<HashMap>`。
3. MainMenu 选择/新建星球 → 发送 `ManagePlanet::New(start_params)` 或 `Load{..}` 事件（`src/ui/main_menu.rs`、`src/ui/saveload.rs`）。
4. `manage_planet` 系统（`src/manage_planet.rs:253-399`）构造 `Planet::new`（内部已完成约 150+ 周期的预热模拟，见 §3.2）、`Sim::new`，插入/替换资源并切换到 `GameState::Running`，通知 `Centering` 到地图中心。
5. 运行期：`FixedUpdate` 中的 `update` 系统（`src/manage_planet.rs:160-245`）按 `GameSpeed` 与真实时间节流，调用 `planet.advance(&mut sim, &params)`；达到刷新帧率时置位 `UpdateDraw`。
6. `DrawPlugin`（`src/draw.rs:67-93`）只在 `UpdateDraw` 置位时，清空并重建**屏幕可见瓦片范围**内的精灵（生物群系拼块、建筑、动物、事件动画、叠加层网格）。
7. 玩家输入：`screen.rs` 的 `mouse_event` 产生 `CursorAction` → `action.rs` 调用 `planet.place / demolition / cause_tile_event / spawn_animal / edit_biome / change_height / civilize_animal` 等 → 这些方法内部调用 `planet.update` 并 `update_draw.update()`，立刻刷新画面（即使暂停）。
### 1.5 端到端调用链（输入/事件 → 状态变更 → 渲染/存档）

**链路 A：玩家用“Build → OxygenGenerator”放置制氧机**

1. **UI 选工具**：`build_menu`（`src/ui/toolbar.rs:255-290`）遍历 `StructureKind::iter().filter(|kind| kind.buildable_by_player())`，点击后写 `*cursor_mode = CursorMode::Build(kind)`（`src/ui/toolbar.rs:269-275`）。
2. **地图输入事件**：`mouse_event`（`src/screen.rs:139-224`）在左键按下且鼠标未被 UI 占用时读取 `HoverTile`，`ew_cursor_action.send(CursorAction { p, _drag: false })`（`src/screen.rs:206-214`）；按住拖动跨格时以 `_drag: true` 连发（`src/screen.rs:216-222`），右键复位为 `CursorMode::Normal`（`:161-163`）。
3. **动作系统校验**：`cursor_action`（`src/action.rs:32-146`）匹配 `CursorMode::Build(kind)`，先 `planet.buildable(params.structures[&kind].as_ref()).is_ok()` 检查功率余量与材料（`src/planet/action.rs:4-12`），再 `planet.placeable(p)` 要求目标格 `structure.is_none()`（`src/planet/action.rs:14-19`）。
4. **状态变更**：`planet.place(p, new_structure(kind), &mut sim, &params)`（`src/planet/action.rs:21-29`）写 `map[p].structure`、扣 `res.material`，随后调用 `planet.update(sim, params)`（`src/planet/mod.rs:154-167`）：`res.reset_before_update()` → `update_civ_domain` → `buildings::update`（`src/planet/buildings.rs:29-60`，重新统计 `working_buildings` 并汇总 `res.power/used_power/diff_material/solar_power_multiplier`）→ 重算 `state.solar_power` 与 `res.diff_gene_point`。
5. **置脏与渲染**：`cursor_action` 在改动前先调用 `update_draw.update()`（`src/action.rs:77-84`）；随后 `DrawPlugin` 在 `GameSystemSet::Draw` 中运行 `spawn_structure_textures`（`src/draw.rs:222-315`），只为 `InScreenTileRange` 内的格子以 `Sprite::from_atlas_image` 生成建筑精灵（z≈300），然后 `reset_update_draw` 清除脏标记（`src/draw.rs:546-548`）。若此时 `GameSpeed::Paused`，画面仍即时更新，但模拟不推进。
6. **后续周期生效**：下一次 `planet.advance` 的 `buildings::advance`（`src/planet/buildings.rs:62-99`）按 `working_buildings[BuildingKind::Structure(OxygenGenerator)]` 计数执行 `BuildingEffect::SprayToAtmo { kind: Oxygen, mass: 4000, limit_atm: 0.21 }`（数据在 `assets/structures/list.structures.ron`），向大气加 O₂；`sim_atmosphere` 重算 `mole_ratio/atm`（`src/planet/atmo.rs:118-132`）；`heat_transfer`、`biome`、`animal` 在后续阶段读取新大气分压。
7. **存档路径**：`manage_planet::update` 在 `planet.cycles % conf.autosave_cycle_duration(1000) == 0` 时发送 `ManagePlanet::Save { auto: true, _new_name: None }`（`src/manage_planet.rs:227-232`）；`manage_planet` 系统读取事件后调用 `saveload::save_to`（`src/manage_planet.rs:307-320`）→ `rmp_serde::to_vec(planet)` 全量序列化含新建筑的 `Planet`（`src/saveload.rs:57-65`）→ `SaveFile::to_bytes()` 拼版本/时间/名称/元数据头（`src/saveload.rs:128-143`）→ `platform::write_savefile` 以 zstd level 3 写盘（`src/platform/native.rs:44-58`）→ `check_save_files_limit` 淘汰最旧档（`src/saveload.rs:284-307`）。

**链路 B：读档恢复（`ManagePlanet::Load`）**

`ui/saveload.rs` 发 `ManagePlanet::Load { sub_dir_name, auto, n }` → `manage_planet` 的 Load 分支（`src/manage_planet.rs:321-345`）→ `saveload::load_from`（`src/saveload.rs:87-99`）→ `SaveFile::from_reader` 读头 + `rmp_serde::from_slice::<Planet>` → 返回 `(planet, metadata)` 并在统一出口处 `Sim::new(&new_planet, &params)`（`src/manage_planet.rs:388`）重建 SoA 工作区，同时从 `Tile.temp/vapor` 回填 `atemp/vapor`（`src/planet/sim.rs:88-94`）→ `command.insert_resource(sim)` 并替换 `Planet`（`src/manage_planet.rs:390-397`）→ `SwitchPlanet` 事件把速度置 Paused（`:182-185`）、UI 清空对话框（`src/ui/mod.rs:334-341`）→ 下一帧 `DrawPlugin` 重建可见区域精灵。
### 1.6 全模块覆盖表（每个顶层模块/子模块一行）

> “精读”= 用 Read 逐行读完全文；“分段”= Read 指定起止行；“检索”= 仅 rg/片段级浏览；样例资产（`assets/`）按类型标注。

| 模块 / 文件 | 行数 | 职责 | 精读状态 | 核心机制与可借鉴点 |
|---|---|---|---|---|
| `src/main.rs` | 176 | App 组装、CLI、全局状态/SystemSet | 精读 | 插件注册顺序、`GameState/GameSpeed/GameSystemSet`、`asset_tar/deb` 资产归档分支 |
| `src/manage_planet.rs` | 399 | 模拟驱动、存档事件、`GlobalData` | 精读 | 真实时间门控、自适应 Fast 节流、`impl Resource for Planet/Sim/Params/SaveState` |
| `src/planet/mod.rs` | 251 | `Tile/Building/Planet` 与主流水线 | 精读 | `Planet::advance` 固定 12 阶段、`update` 不推进周期、经度纬度/面积换算 |
| `src/planet/defs.rs` | 1109 | 全部领域类型与参数结构 | 精读 | `SimParams` 110+ 字段查表、`EnumDiscriminants`、Celsius/Percent 自定义 serde |
| `src/planet/sim.rs` | 240 | `Sim` 工作区、演化表、`CivSum` | 精读 | SoA 双缓冲场、`AnimalEvolutionTable` 加权反向索引、`CoordsConverter` |
| `src/planet/atmo.rs` | 141 | 大气气体质量/摩尔比/气溶胶/云量 | 精读 | 4 气体质量↔摩尔↔分压、CO₂/O₂ 化学计量、气溶胶松弛 |
| `src/planet/heat_transfer.rs` | 228 | 日照、反照率、温室、大气/海洋热传导 | 精读 | 能量平衡 EBM、6 次子迭代双缓冲、海拔温室衰减、海气交换 |
| `src/planet/water.rs` | 162 | 海平面、降水/湿度、积雪融冰 | 精读 | 海平面二分、水汽扩散 4 次迭代、干燥因子、融雪阈值 |
| `src/planet/biome.rs` | 362 | 肥力、生物量、碳循环、群系相变 | 精读 | 查表上限、碳埋藏比例、`process_biome_transition` 优先级+平均转移时间 |
| `src/planet/animal.rs` | 292 | 动物生长/分裂/演化/文明化/游走 | 精读 | 格子三槽存量模型、5×5 拥挤核、梯形适宜度、文明概率乘积 |
| `src/planet/civ.rs` | 515 | 定居点人口、状态、科技、扩张、随机事件轮盘 | 精读 | Logistic 人口、8/7/5 分频、`CHANGE_WEIGHT` 缺陷、载具生成 |
| `src/planet/civ_energy.rs` | 303 | 文明领域、拥挤度、能源供给与分配、化石碳 | 精读 | 6×6 能源矩阵、双效率档贪心分配、生态冲击耦合 |
| `src/planet/tile_event.rs` | 346 | 格上事件（火/黑尘/气溶胶/太阳射线/核爆/战争）、载具 | 精读 | `TileEvents` SmallVec、事件去重/清理、载具殖民 |
| `src/planet/event.rs` | 145 | 全球进行中事件容器与推进/结束判定 | 精读 | `Events.in_progress`、按事件类型去重后分发、持续时长/条件结束 |
| `src/planet/war.rs` | 558 | 战争发起、兵力、部队移动与战斗 | 精读（分段 1-260 + 260-558） | 文明对组合、平方和侵略度、部队格子搬运、平方差决胜 |
| `src/planet/plague.rs` | 155 | 瘟疫投放、传播、致死与治愈 | 精读 | 邻接/远距传播、目标人口减半恢复、`cause_plague_random` 为空 |
| `src/planet/decadence.rs` | 160 | 颓废事件与传播 | 精读 | 文明级衰亡、升代治愈、邻接传播 |
| `src/planet/exodus.rs` | 154 | 出埃及检测与文明移除 | 精读 | 科技/人口/滑条概率、逐城倒计时、`delete_civ` 清理 |
| `src/planet/geological_event.rs` | 115 | 随机/人为火山喷发 | 精读 | 地热倍数调节概率、抬升与气体/气溶胶释放 |
| `src/planet/new.rs` | 153 | 新星球构造与预热 | 精读 | 高度图→埋碳→水量二分→三阶段预热→150 周期 |
| `src/planet/map_generator.rs` | 53 | 球面 Perlin 高度图 | 精读 | `SphereMapBuilder` + `height_table` 重映射 |
| `src/planet/initial_conditions.rs` | 28 | 初始条件（雪球） | 精读 | 全图冰封/降温/去水汽 |
| `src/planet/buildings.rs` | 155 | 建筑统计、全球效果、逐格碳捕获 | 精读 | 每周期重统计 `working_buildings`、效果枚举分发 |
| `src/planet/action.rs` | 136 | 放置/拆除/太空建筑/工具/动物/文明化 API | 精读 | 成本校验、`place` 后调用 `update`、`animal_spawnable` |
| `src/planet/resources.rs` | 67 | 功率/材料/基因点 | 精读 | 功率余量模型、`Cost::Power` 的 `todo!()` |
| `src/planet/requirement.rs` | 108 | 8 种要求条件枚举 | 精读 | 成就/教程/UI 门槛复用的声明式条件 |
| `src/planet/stat.rs` | 97 | 全局统计与历史环形缓冲 | 精读 | `VecDeque<Record>` 101 条、`record(cycles)` 反查 |
| `src/planet/report.rs` | 172 | 报告与持续告警 | 精读 | `BTreeMap<Reverse<u64>>`、持久告警判别式清理 |
| `src/planet/monitoring.rs` | 46 | 温度/气体告警 | 精读 | 每 100 周期 4 阈值 |
| `src/planet/achivement.rs` | 202 | 成就枚举与条件 | 精读 | `#[repr(u16)]` 分组、条件复用 `Requirement` |
| `src/planet/misc.rs` | 172 | 插值/二分/梯形隶属/拥挤核/控制公式/RNG | 精读 | 通用数学工具、`ConstantDist` 区间缺陷 |
| `src/planet/serde_with_types.rs` | 60 | Celsius/Percent serde 适配 | 精读 | RON 用人类单位、内存用 K 与小数 |
| `src/planet/debug.rs` | 182 | `PlanetDebug` 工具与格调试信息 | 精读 | 调试改地形/种族/文明、`tile_debug_info` |
| `src/ui/mod.rs` | 388 | Egui 插件、窗口状态、纹理/字体/样式 | 精读 | `WindowsOpenState`、`UiWindowsSystemSet` 顺序、Bevy→egui 纹理转换 |
| `src/ui/toolbar.rs` | 424 | 顶部工具栏/菜单/速度/资源 | 精读 | `cursor_mode` 写入点、`Building` 帮助提示 |
| `src/ui/map.rs` | 547 | 小地图、图层、图例、视口框 | 精读（1-380 全文、其余略） | `map_img` 3×采样、60 帧节流、`MapLayer` 10 项 |
| `src/ui/control.rs` | 297 | 星球/文明滑条面板 | 精读 | 滑条门槛（轨道镜/施肥厂）、能源权重、`apply_control_value` 入口 |
| `src/ui/new_planet.rs` | 297 | 新星球选择/自定义 | 精读 | 5 个自定义滑条的换算与 `ManagePlanet::New` |
| `src/ui/animals.rs` | 181 | 动物图鉴与投放 | 精读 | 属性展示、`CursorMode::SpawnAnimal`、遗留字段 |
| `src/ui/space_buildings.rs` | 303 | 太空建筑 +/- 与滑条 | 精读 | `BuildingImage` 自绘控件、不可建原因提示、减建按钮不对称 |
| `src/ui/stat.rs` | 465 | 统计/历史图表窗口 | 分段（前 80 行） | 4 个 Panel、`egui_plot` 历史曲线 |
| `src/ui/saveload.rs` | 364 | 读档/存档列表与上限提示 | 检索 | 与 `ManagePlanet::{Load,Save,Delete}` 交互 |
| `src/ui/help.rs` | 278 | 帮助面板与 HelpItem 悬浮 | 分段（200-240） | 帮助文案按建筑/事件动态拼装、`todo!()` 分支 |
| `src/ui/tutorial.rs` | 251 | 教程弹窗与检查清单 | 检索 | `TutorialState` 步骤控制、`move_next/back/complete` |
| `src/ui/debug_tools.rs` | 245 | 调试工具窗口（Alt+F12） | 检索 | 调用 `PlanetDebug` 与代金/动物清除 |
| `src/ui/main_menu.rs` | 293 | 主菜单与新建/读取入口 | 检索 | `MainMenuMode` 切换、触发 `ManagePlanet` |
| `src/ui/reports.rs` | 113 | 事件报告列表 | 检索 | 读取 `Planet.reports` 并定位事件位置 |
| `src/ui/achivements.rs` | 64 | 成就展示 | 检索 | 读 `UnlockedAchivements` |
| `src/ui/preferences.rs` | 88 | 偏好设置 | 检索 | 设置 `Conf` 并发 `ConfChange` |
| `src/ui/dialogs.rs` | 93 | 文明化对话框与错误弹窗 | 检索 | `Dialog::Civilize`、`ManagePlanetError` |
| `src/ui/hover_tile_tooltip.rs` | 58 | 悬停缺资源提示 | 精读 | `cursor_mode_lack_and_cost` 红字提示 |
| `src/ui/indicators.rs` | 389 | 电力/材料/基因点指示器 | 检索 | 资源图标与数值展示 |
| `src/ui/tools_expander.rs` | 60 | 工具展开按钮 | 检索 | 写 `WindowsOpenState` |
| `src/ui/misc.rs` | 95 | egui 窗口公共样式/标签 | 检索 | `small_window_frame`、`label_with_icon` |
| `src/platform/mod.rs` | 23 | 平台条件编译导出 | 精读 | `cfg(target_arch = "wasm32")` 切换 |
| `src/platform/native.rs` | 294 | 原生文件/窗口/日志/rayon | 精读 | zstd level 3、数据目录、`init_rayon`、日志层 |
| `src/platform/wasm.rs` | 248 | 浏览器 localStorage/窗口 | 精读 | gzip+base64、配额限制、窗口尺寸同步 |
| `src/platform/client.rs` | 92 | launcher 本地客户端 | 检索 | `--launcher_port` 启动的 TCP/HTTP 客户端 [推断] |
| `src/saveload.rs` | 341 | `SaveFile` 头部/rmp/zstd 编排 | 精读 | 头部长度的二进制布局、文件名规则、元数据 |
| `src/assets.rs` | 411 | 资产加载与 `Params` 合并 | 精读 | `AssetCollection`、图集布局生成、RON 多文件合并 |
| `src/action.rs` | 200 | `CursorAction` 分发与成本检查 | 精读 | 工具→`Planet` API 映射 |
| `src/draw.rs` | 656 | 精灵地图/叠加层/动画 | 精读 | 分层拼块、可见范围重建、脏标记、2 Hz 动画 |
| `src/overlay.rs` | 345 | 叠加层配色材质 | 精读 | 64 级渐变材质、6 层标量映射 |
| `src/screen.rs` | 599 | 相机、输入、悬停、屏幕占用 | 精读 | 缩放 4 档、横向环绕、像素对齐、`OccupiedScreenSpace` |
| `src/conf.rs` | 110 | 配置加载/保存/默认值 | 精读 | `conf.toml` + RON 默认值、`ConfChange` 事件 |
| `src/text_assets.rs` | 264 | 多语言 TOML/随机名加载与 `t!` | 精读 | 嵌套表拍平 `/` 键、`{$var}` 模板、`RwLock` 全局 |
| `src/tutorial.rs` | 282 | 教程状态机与检查逻辑 | 精读 | 17 步 `ORDER`、`CIVILIZEABLE` 原子开关、`Requirement` 复用 |
| `src/achivement_save.rs` | 142 | 成就解锁持久化与周期检查 | 精读 | base64+rmp 文件、FixedUpdate 每 10 周期 |
| `src/audio.rs` | 376 | BGM/音效播放 | 检索 | `SoundEffectPlayer`、`bevy_kira_audio` |
| `src/image_assets.rs` | 74 | 图像资产插件 | 检索 | 贴图集合加载 |
| `src/title_screen.rs` | 144 | 标题画面 | 检索 | 启动画面与状态切换 |
| `src/gz.rs` | 43 | `.gz` 解压资产加载器 | 检索 | 字体 `GunzipBin` 解压 |
| `src/text.rs` | 108 | 带单位数值显示 | 检索 | `WithUnitDisplay`（GJ/Mt/ppm 等） |
| `src/tools.rs` | 56 | 小工具函数 | 检索 | 数学/格式辅助 |
| `assets/*.ron / *.toml` | 1,042+ | 参数/群系/建筑/动物/星球/文本 | 按类型精读 | 数据驱动全部可调项（见 §9） |

## 2. 核心模拟循环与时间调度

### 2.1 状态机与 SystemSet

- `GameState { AssetLoading, MainMenu, Running }`（`src/main.rs:116-122`），所有模拟/渲染系统带 `run_if(in_state(GameState::Running))`。
- `GameSpeed { Paused, Slow, Medium, Fast }`（`src/main.rs:124-131`，默认 Paused）。
- 全局 `GameSystemSet { Draw, StartSim, UpdateHoverTile }`（`src/main.rs:133-138`）；另有 `ManagePlanetSystemSet`（`src/manage_planet.rs:55`）、`UiWindowsSystemSet`/`MainPanelsSystemSet`（`src/ui/mod.rs:102-106`）、`AssetsListSystemSet`、`ConfLoadSystemSet`。
- 顺序约束示例：`manage_planet` 在 `GameSystemSet::Draw` 之前；`cursor_action` 在 `Draw` 之前；`update_hover_tile` 在 `UiWindowsSystemSet` 之后（因为 UI 面板需要先写入 `OccupiedScreenSpace`，`src/screen.rs:73-79`）；`mouse_event` 在 `UpdateHoverTile` 之后；`reset_update_draw` 在 `Draw` 之后（`src/draw.rs:86`）。

### 2.2 “固定步长”其实不固定：真实时间门控

值得警惕的点：`update` 虽注册在 `FixedUpdate`（`src/manage_planet.rs:79`），但内部不使用 `Time<Fixed>` 的步长做累积，而是读取 `Res<Time<Real>>` 并用四个 `Local<Duration>`/`Local<u8>`（`last_advance_planet`、`last_update_draw`、`last_frame`、`delay_counter`）自行判断是否推进（`src/manage_planet.rs:171-217`）：

- `Paused`：不推进。
- `Slow`：距上次推进 > `conf.slow_speed_sim_duration_ms`（默认 250 ms，`assets/default.conf.toml:14`），约 4 周期/秒。
- `Medium`：> `medium_speed_sim_duration_ms`（默认 100 ms），约 10 周期/秒。
- `Fast`：自适应。若帧间隔 > 20 ms，则 `delay_counter += diff.subsec_millis()/(1000/60)`；否则 `delay_counter -= 1`（饱和）。当 `delay_counter < 100` 时每帧都推进；超过 100 说明持续卡顿，改为按 `medium/2 = 50 ms` 的步调推进（`src/manage_planet.rs:197-211`）。这是“先尝试每帧一次，跑不动就降频”的实用节流。
- 所有速度共有的硬限制：只有 `now - last_frame < 33 ms` 才推进（`src/manage_planet.rs:213-217`），即最快约 30 周期/秒。

关键节选（`src/manage_planet.rs:189-217`）：

```rust
let advance_planet = match *speed {
    GameSpeed::Paused => false,
    GameSpeed::Slow => now - *last_advance_planet > Duration::from_millis(conf.slow_speed_sim_duration_ms),
    GameSpeed::Medium => now - *last_advance_planet > Duration::from_millis(conf.medium_speed_sim_duration_ms),
    GameSpeed::Fast => {
        let diff = now - *last_frame;
        if diff > Duration::from_millis(1000 / 50) {
            let n = diff.subsec_millis() / (1000 / 60);
            *delay_counter = delay_counter.saturating_add(n as u8);
        } else {
            *delay_counter = delay_counter.saturating_sub(1);
        }
        if *delay_counter < 100 { true }
        else { now - *last_advance_planet > Duration::from_millis(conf.medium_speed_sim_duration_ms / 2) }
    }
};
let advance_planet = if advance_planet {
    now - *last_frame < Duration::from_millis(1000 / 30)
} else { advance_planet };
```

由于 `FixedUpdate` 默认 64 Hz 且真实时间门控，模拟推进速率与物理帧率解耦、但**不是确定性锁步**；同一存档在不同帧率机器上推进行数会不同，且随机数未持久化（见 §9、§12）。

### 2.3 单周期内的执行顺序

`Planet::advance`（`src/planet/mod.rs:135-151`）是唯一主循环，顺序固定：

```
self.update(sim, params);              // 预计算：资源 reset、civ domain、建筑 update、solar_power、gene_point 收入
self.cycles += 1;
self.res.apply_diff();                 // 材料/基因点结算
atmo::sim_atmosphere                   // 气体摩尔比、大气压、气溶胶衰减/云量
civ_energy::update_civ_energy          // civ 统计 reset、domain、拥挤度 cr、风/光/水/地热/化石/赠礼供给
tile_event::advance                    // 地质事件、逐格事件（火/黑尘/气溶胶/太阳射线/战争/核爆）、载具、部队
buildings::advance                     // 太空建筑全球效应 + 逐格碳捕获
heat_transfer::advance                 // 日照→热容→反照率→温室→大气温度迭代→海洋温度
water::sim_water                       // 海平面二分、降雨（水汽迭代）、积雪/融冰
biome::sim_biome                       // 肥力、生物量、碳交换、群系转移
animal::sim_animal                     // 每 5 周期：生长/分裂/进化/文明化/死亡/随机游走
civ::sim_civs                          // 能量、状态、科技、人口、扩张、事件、文明存亡
event::advance                         // 瘟疫/颓废/战争/出埃及 进度、结束判定、发起新出埃及
stat::record_stats                     // 每 100 周期写一条历史记录
```

调用者随后执行 `planet.monitor(&params, conf.report_lifespan)`（每 100 周期告警）与自动存档判定（每 `autosave_cycle_duration=1000` 周期，`src/manage_planet.rs:227-232`）。

这个固定顺序隐含因果：`tile_event` 先于 `heat_transfer`，使火灾/黑尘/气溶胶在本周期即影响反照率；`heat_transfer` 先于 `water`，使降雨/融雪使用新温度；`biome` 先用新降雨与温度更新生物量，再触发群系迁移；`animal`、`civ` 最后读取当期环境与 `sim` 缓存（如 `domain`、`settlement_cr`、`energy_eff` 是 civ_energy 阶段预计算的）。

### 2.4 玩家操作与“不推进周期的 update”

`Planet::update`（`src/planet/mod.rs:154-167`）注释写明“Update after user action without advance the cycle”：重算 `res.reset_before_update()`、`update_civ_domain`、`buildings::update`（汇总工作建筑数量与全局供电/材料/太阳倍率），并更新 `solar_power` 和基因点收入 `diff_gene_point = sqrt(sum_biomass / coef_gene_point_income)`（`coef_gene_point_income = 3e6`）。放置/拆除建筑、改变地形、购买工具时都会调用它，使 UI 资源栏与即时效果立刻一致。

### 2.5 分频与延迟更新汇总

| 频率 | 机制 | 锚点 |
|---|---|---|
| 每周期 | 物理、气候、生物量、建筑、全局事件推进 | `src/planet/mod.rs:135` |
| 每 3 周期 | 定居点兵力补给；部队生成/目标更新（偏移 1） | `src/planet/war.rs:5, 193, 211` |
| 每 4 周期 | 尝试发起“出埃及” | `src/planet/exodus.rs:5, 53` |
| 每 5 周期 | 动物模拟；科技经验结算 | `src/planet/animal.rs:20`；`src/planet/civ.rs:50` |
| 每 7 周期 | 定居点扩张与科技传播 | `src/planet/civ.rs:104`；params `settlement_spread_interval_cycles: 7` |
| 每 8 周期 | 定居点状态迁移评估 | `src/planet/civ.rs:12, 45` |
| 每 10 周期 | 随机事件之一：载具/瘟疫/颓废/战争（`cycles % 10 == 1..4`）；成就检查 | `src/planet/civ.rs:13, 315-320`；`src/achivement_save.rs:23` |
| 每 50 周期 | 状态改变后的冷静期（`settlement_state_changeable_cycles`） | params |
| 每 100 周期 | 历史记录（保留 101 条）；监控告警；民意报告过期清理 | `src/planet/stat.rs:60`；`src/planet/monitoring.rs:5` |
| 每 300/1000 等 | 出埃及单城倒计时 300、自动存档 1000 | params；`src/manage_planet.rs:227` |
| 每周期内子迭代 | 大气热传导 6 次；水汽扩散 4 次 | params `n_loop_atmo_heat_calc=6`、`n_loop_vapor_calc=4` |
| 渲染 | 模拟刷新 7/15/30 FPS（Low/Medium/High）+ 动画 2 Hz | `src/manage_planet.rs:235-243`；`src/draw.rs:88-92` |
| 小地图 | 至多每 60 帧或 `NeedUpdate` 时重绘 | `src/ui/map.rs:120` |

暂停条件：保存/加载/对话框打开时 `update` 直接返回（`src/manage_planet.rs:178-180`）；切换星球会把速度重置为 Paused（`src/manage_planet.rs:182-185`）。所有时间单位为“周期”，`secs_per_cycle = 86400`（`assets/planet.params.ron:4`），即 **1 周期 = 1 天**；`RAINFALL_DURATION = 360.0` 用于把年降水量换算成“每 360 天量”（`src/planet/defs.rs:17`、`src/planet/water.rs:84, 119`）。

## 3. 世界生成与环境模拟

### 3.1 高度图生成

`src/planet/map_generator.rs:16-38`：若 `start_params.height_map` 非空且长度匹配则直接使用（教程/预设用）；否则用 `noise` crate 的 `Perlin`（随机种子）经 `ScalePoint` 缩放 2.0，`SphereMapBuilder` 以经度 -180..180、纬度 -80..80 采样成 `w×h` 的球面噪声图（`set_size(w, h)` 实际是经纬等距柱状映射），归一化到 0..1，经 `height_table` 线性映射成高度分布曲线（大陆星球把 0.2 以下压到接近 0、0.4 抬到 0.5，制造海陆双峰，见 `assets/start_planets/continental.start_planet.ron`），再乘 `difference_in_elevation`（默认 7000 m）得海拔。**没有板块构造、没有侵蚀、没有河流—沉积模拟**；运行期的“地质”只有火山抬升与太阳射线挖掘的单格高度增减（`src/planet/geological_event.rs:76-84`、`src/planet/tile_event.rs:118-122`）。README 的“基于真实物理与地质”应理解为“量纲真实 + 查表近似”，而非数值地学模型[归纳]。

每个格子的水平面积由球面公式反推：`tile_area = 4πR²/(w·h)`（`src/planet/sim.rs:83-84`）。以默认半径 6300 km、128×64 计，每格约 6.1×10¹⁰ m²（约 247 km 见方）——这是“行星气候格点”而非《WorldBox》式小格[归纳]。

### 3.2 新星球预热管线（`src/planet/new.rs:6-119`）

1. 生成高度图写入 `Array2d<Tile>`；创建 `Atmosphere::new`、`Water::new`、`Resources`、`Stat`、空 `Civs`、`Reports`；写入初始太空建筑数量。
2. `locate_initial_buried_carbon`（`src/planet/new.rs:122-153`）：按 `n_spot` 随机取点数，质量在 `[mass.0, mass.1]` 上**对数均匀**（`10^random_range(log10..)`），圆形范围、半径与散布系数 `scattering=0.4`，把总质量摊到圆内格子的 `buried_carbon`。
3. 水量校正（`src/planet/new.rs:48-79`）：若配置了 `target_sea_level` 或 `target_sea_area`，对 `water_volume` 做二分（20 次迭代，误差阈值 50 m 或 0.02 海洋面积占比），每次重算海平面。教程星球用 `target_sea_area: 0.52` 保证稳定开局。
4. 预演：`planet.advance` → 应用 `InitialCondition`（目前仅 `Snowball`，把所有陆地变 `IceSheet`、海变 `SeaIce`、温度设 250 K、冰厚按对称线性分布、水汽清零，`src/planet/initial_conditions.rs:5-28`）→ `advance` → `heat_transfer::init_temp` 用斯蒂芬-玻尔兹曼平衡公式 `T = ((1-α)S/(σ(1-G)))^(1/4)` 初始化温度（`src/planet/heat_transfer.rs:209-222`）→ `advance` → 将 `sim.before_start=true`，再推进 `cycles_before_start=150` 个周期（雪球条件时强制反照率 0.8，`src/planet/new.rs:101-110`）。
5. 重置 `cycles=0`、清空历史、材料归零、写首条统计（`src/planet/new.rs:112-116`）。

因此玩家进入时看到的是一个已经“自洽”的星球；`before_start` 标记只影响群系转移概率（0.5 而非 1/mean_transition_time，`src/planet/biome.rs:212-216, 256-259`）。预热 150 周期约等于让新生地表和大气在物理与生态上先跑半年。

### 3.3 大气模型（`src/planet/atmo.rs`）

`Atmosphere` 保存 `atm: f32`（大气压，atm 单位）、`mass: FnvHashMap<GasKind, f64>`（单位 Mt=10¹² g）、`mole_ratio`、`cloud_amount`（%）、`aerosol`。气体四种：O₂、N₂、CO₂、Ar，分子量常量 32/28/44/40（`src/planet/atmo.rs:9-24`）。

- 初始质量：`atm × mol_per_atm(1.85e8 mol/atm) × 分子量`（`src/planet/atmo.rs:43-52`）。
- 每周期 `sim_atmosphere`（`src/planet/atmo.rs:118-141`）：`mole = mass/分子量`，摩尔比 = 各气体摩尔/总摩尔，`atm = 总摩尔 / mol_per_atm`。
- 气溶胶一阶线性松弛：先加平衡补给 `(1-remain)*1.0` 再乘衰减 `remain`，即每周期向 1.0 收敛；`cloud_amount = linear_interpolation(aerosol_cloud_table, aerosol)`（`src/planet/atmo.rs:134-141`；const `AEROSOL_EQUILIBRIUM_TARGET=1.0` at `src/planet/atmo.rs:26`，注意 RON 里同名 `aerosol_equilibrium_target: 1.0` 是无对应字段的冗余数据，见 §12）。
- 碳-氧化学计量：`remove_carbon(v)` 从 CO₂ 扣 `v×(44/12)` 质量并向 O₂ 加 `v×(44/32)`（`src/planet/atmo.rs:89-100`）；`release_carbon` 反向但 O₂ 先扣（可为负则被 `add` clamp 到 0，`src/planet/atmo.rs:102-105`）；`remove_atmo` 按各气体质量占比等比移除（离子辐照器用）。
- 4 种气体意味着氮循环、碳循环、氧循环、氩仅为惰性示踪/压强填充；没有水汽作为温室气体进入大气质量（水汽是独立格点场），甲烷等缺席。

### 3.4 温度与热传导（`src/planet/heat_transfer.rs`）

每周期 `advance`：

1. **日照缓存**：`calc_insolation` 仅当 `solar_power` 变化 >1e-3 时重算：`insolation[p] = solar_power × interp(latitude_insolation_table, |lat|)`（`src/planet/heat_transfer.rs:194-206`）。表从赤道 0.315 到极地 0.131（`assets/planet.params.ron:9-20`）；太阳常数×轨道镜倍率进入 `state.solar_power`。经度/纬度由格心等距柱状坐标算出并 `asin` 映射到 [-π/2, π/2]（`src/planet/mod.rs:174-184`）。
2. **热容**（并行）：`atmo_heat_cap = 每格大气质量×air_heat_cap(1000 J/kgK)×1e9 + 地表热容×tile_area`，其中陆地取 `land_surface_heat_cap=5e6 J/(K·m²)`，海洋取 `sea_heat_cap=4e6 × sea_surface_depth(10 m)`；`sea_heat_cap = 4e6 × 深海层厚 ×tile_area`，深海层厚 = `clamp(-h_above_sea - 10, 0, 300)`（`src/planet/heat_transfer.rs:19-34, 177-181`）。
3. **反照率**（并行）：黑尘事件格用 `black_dust_albedo=0.05`；否则 `albedo = sqrt(α_biome² + α_cloud²)`（`src/planet/heat_transfer.rs:37-46`）。云反照率查 `cloud_albedo_table`（0%→0，50%→0.30，100%→0.80，1000%→0.92）。
4. **温室效应**：`G = clamp(interp(co2_green_house_effect_table, pCO₂) + interp(cloud_green_house_effect_table, cloud_amount), 0, 1)`（`src/planet/heat_transfer.rs:183-192`；CO₂ 分压 0.0001→0.20、0.01→0.40、1→0.50、80→0.75）。
5. **大气温度迭代 6 次**（并行、双缓冲 `atemp/atemp_new`）：对每格 `p`，
   - `G_eff = G × max(0, 1 - 8e-5 × max(h_above_sea,0) × atm)`（海拔削弱温室）；
   - `inflow = insolation×(1-albedo)×tile_area + geothermal_power_per_tile`；
   - `outflow = σ·T⁴·tile_area·(1-G_eff)`，`σ=5.67e-8`；
   - 四邻扩散 `Σ 0.5 × air_diffusion_factor(0.30) × air_heat_cap_per_tile × (T_adj - T_p)`；
   - 加热器建筑额外 `heat=1e18`；
   - `T_new = (C·T_old + (inflow-outflow)·(86400/6) + 邻格流 + 加热) / C`（`src/planet/heat_transfer.rs:50-102`）。
6. **海洋内部热扩散**（并行）：仅 `sea_heat_cap>0` 的格，四邻取两格热容较小者 `c`，流量 `0.5×sea_diffusion_factor(0.02)×c×ΔT`（`src/planet/heat_transfer.rs:104-133`）。
7. **海气交换**（串行）：`ΔQ = 0.25 × (T_deep - T_air) × tile_area × d × sea_heat_cap`，`d=min(8 m, 深海层厚)`；大气与深海分别加/减 `ΔQ/C`；非海格 `sea_temp` 被写成 `NaN` 作哨兵（`src/planet/heat_transfer.rs:135-159`）。
8. 汇总平均气温、海温写入 `stat`（`src/planet/heat_transfer.rs:161-174`）。

核心更新式（`src/planet/heat_transfer.rs:57-99` 节选）：

```rust
let old_heat_amount = sim.atmo_heat_cap[p] * sim.atemp[p];
let insolation = sim.insolation[p] * (1.0 - sim.albedo[p]);
let greenhouse_effect = greenhouse_effect
    * (1.0 - params.sim.green_house_effect_height_decrease
        * planet.height_above_sea_level(p).max(0.0) * planet.atmo.atm()).max(0.0);
let inflow = insolation * sim.tile_area + sim.geothermal_power_per_tile;
let outflow = STEFAN_BOLTZMANN_CONSTANT * sim.atemp[p].powi(4)
    * sim.tile_area * (1.0 - greenhouse_effect);
let adjacent_tile_flow: f32 = Direction::FOUR_DIRS.into_iter().map(|dir| {
    if let Some(a) = coords_converter.conv(p + dir.as_coords()) {
        0.5 * params.sim.air_diffusion_factor * air_heat_cap_per_tile * (sim.atemp[a] - sim.atemp[p])
    } else { 0.0 }
}).sum();
let heat_amount = old_heat_amount + (inflow - outflow) * secs_per_loop
    + adjacent_tile_flow + structure_heat;
*atemp_new = heat_amount / sim.atmo_heat_cap[p];
```

这是一个 0 维辐射平衡 + 1 维（4 邻）扩散的“能量平衡模型”（EBM），时间步长 1 天、每周期内迭代 6 次用来缓解显式格式的稳定限制[推断]；对流/风带/纬度热输送以扩散系数近似，能耗与地球量级一致（大气柱热容、地壳表层 5e6 J/K·m²、海洋混合层）。

### 3.5 水文模型（`src/planet/water.rs`）

1. **海平面**：`update_sea_level` 用二分法求 `Σ_{h<L}(L-h)·tile_area = water_volume - ice_volume` 的根，范围 0..10000 m、10 次迭代、容差 10 m（`src/planet/water.rs:38-66`）。海平面上/下切换格子的 `Ocean/Rock` 群系；从海洋变回陆地时肥力乘 `change_from_ocean_fertility_factor=0.2`（`src/planet/water.rs:44-50`）。注意每次二分调用都会遍历全图并改群系，代价 O(10N)，但 N=8192 可接受。
2. **蒸散发、水汽扩散与降水**（`src/planet/water.rs:68-129`）：
   - 迭代 4 次（并行双缓冲 `vapor/vapor_new`）：海洋格按 `ocean_vaporization_table(temp)`（年 mm：0 °C→200，20 °C→1000，40 °C→4000）除以 360；造雨机格 `value/360`（5000→约 13.9 mm/天）；其他格从四邻“高于自己水汽”的格扩散：`d = 0.03 / (1 + Δh·0.04)`（高差越大扩散越弱，阻止水汽翻山），`0.5·d·max(vapor_adj - vapor_p, 0)`，再减损失 `vapor·0.005·(1 - revaporization_ratio)`（森林 0.7 的再蒸发起源比裸地 0.1 高，见 `list.biomes.ron`）。
   - 最终 `vapor` 即格点水汽，`rainfall = vapor × 360`；`humidity = max(0, rainfall - 24×(temp°C - 10))`（干燥因子 `(24.0, 10.0)`，`src/planet/water.rs:122-126`）。即温度每升 1 °C 需要多 24 mm 降水才维持同等湿度，体现“热则干”。
3. **融雪/积雪**（`src/planet/water.rs:131-162`）：温度 > `ice_melting_temp=260 K` 时每 K 融化 0.8 m；低于时用 `a = rainfall + 0.1×(-temp°C)` 查 `ice_thickness_limit_table`，每周期新增冰 = `rainfall×0.015`（`fallen_snow_factor`），不超过上限；`ice_volume = Σice×tile_area` 反馈给海平面。冰厚 ≥2 m 的陆地转为 `IceSheet`（`src/planet/biome.rs:224-229`）。

### 3.6 肥力、生物量与碳循环（`src/planet/biome.rs`）

**肥力**（0–100）：

- 格点最大肥力 `= 100 × f_temp(temp) × f_humidity(humidity) × f_N(pN₂)`（`src/planet/biome.rs:43-54`；表见 `assets/planet.params.ron:76-105`：温度 -20..50 °C、湿度 0..12000、氮分压 0..2）。氮限制强调土壤氮与大气氮交换。
- 变化：若低于最大肥力，增长 = 四邻高肥力差之和 × `fertility_adjacent_factor=0.01` + `fertility_growth_from_biomass_table(biomass)`；若高于最大肥力，按 `diff × 0.02` 衰减；海洋格额外 `-0.004×fertility`；最后叠加建筑/定居点效果（施肥厂半径 2 内 +0.1 至上限 40；定居点按时代扣 `fertility × fertility_settlement_impact[age]`，石器 0 到工业 0.0016），并 clamp 到 [0, 100]（`src/planet/biome.rs:20-106`）。
- 氮守恒：`atmo.add(Nitrogen, -ΣΔfertility × soil_nitrogen(4e-11) × tile_area)`，把土壤肥力变化折算成大气氮的消耗/释放（`src/planet/biome.rs:107-110`）。

**生物量**（kg/m²，陆地上限约 16；`max_biomass_fertility_table`）：

- `max = min(max_by_fertility(fertility) × planet_O2_factor × land_or_sea_sea_factor(0.05), max_by_humidity(humidity), max_by_pop)`（`src/planet/biome.rs:284-325`）。O₂ 最优 0.15–0.3 atm 全速（>1.0 atm 反而降到 0.8、2.0 降到 0.2），体现高氧抑制/毒性。定居点人口会压低本格及 8 邻格生物量上限（`max_biomass_pop_table`：pop 0→16、4000→8；邻格取 `max_by_pop_zero - 0.7×diff`），把“人类开垦”直接编码进承载力。
- 增长：`diff_to_max = max - biomass`；若为正且 `speed_factor_by_atmo > 0`，增量 = `base_biomass_increase_speed(0.01) × min(f_atm(atm), f_co2(pCO₂))`，其中可被玩家 `forestation_speed` 滑条调节（`apply_control_value(..., biomass_increase_speed_control_ratio=0.9, control)`）；否则 = `diff_to_max × base_biomass_decrease_speed(0.06)`。再减去定居点消费 `biomass_consumption / density_to_mass`；若位于 `sim.domain`（定居点及 8 邻），增长乘 0.24（`src/planet/biome.rs:136-165`）。`f_atm` 在 0.2 atm 为 0、1.0 为 1、4.0 为 0、8.0 为 -1；`f_co2` 在 350 ppm 为 1、1000 ppm 为 2（CO₂ 施肥效应）。
- 碳交换（串行）：增长时调用 `atmo.remove_carbon(Δbiomass_mass)` 成功才实增（碳来自大气并产 O₂）；衰减时 `carbon = |Δ|×density_to_mass`，按 `(1 - ratio)` 释放到大气，按 `ratio` 埋入 `buried_carbon`（`src/planet/biome.rs:167-188`）。埋藏比例 `ratio = min(f_O2(pO₂), f_CO2(pCO₂))`：O₂ 0→1.0、0.1→0.2、0.5→0.001；CO₂ 0→0、0.001→0.05、0.2→1.0——即**低氧高二氧化碳的原始环境把碳封存成煤/油**，高氧后枯枝落叶主要氧化返回大气。这是一个很值得复用的“碳循环简化闭环”。
- 计量：`sum_biomass = Σbiomass(kg/m²)×tile_area×1e-9`（Mt）；`sum_buried_carbon` 为 Mt。

### 3.7 群系与查表驱动的“相变”

10 个群系分为 Barren（Rock）、水（Ocean/SeaIce）、草原（Grassland/Tundra）、森林（Boreal/Temperate/Tropical）三组，定义在 `list.biomes.ron`：每个群系带 `z`（绘制层级，如热带雨林 33 最低、Rock 80、SeaIce 95 最高）、`albedo`、`revaporization_ratio`、`priority`（Rock 1、Desert/IceSheet 2、Tundra 5、Grassland 10、Boreal 15、Temperate 20、Tropical 25）、`mean_transition_time`（80–200 周期）、阈值 `(temp, rainfall, fertility, biomass)` 与颜色。

每周期 `process_biome_transition`（`src/planet/biome.rs:194-265`，按格并行）：

- 海洋格：`temp < -20 °C` → SeaIce，否则 Ocean，转移概率 `1/mean_transition_time`；
- 冰厚 ≥2 m → IceSheet（立即）；
- 陆地格：在满足阈值且优先级高于当前（当前不满足阈值时优先级视为 0）的群系中取最高优先级者，按 `1/mean_transition_time` 概率切换；若格上有 Fire 或 NuclearExplosion 事件则概率为 1.0（快速烧成裸地）；`before_start` 阶段用 0.5。
- 高优先级意味着更“生态成熟”的群系优先（只要阈值满足就取代低优先级）；优先级只升不降的判定配合阈值失效会让群落退回到满足条件的低优先级群系（因为“当前优先级=0”），整体呈迟滞带 80–200 周期时间常数的相变系统。

### 3.8 特殊构造：雪球、岩浆/荒芜等

初始条件目前只有 `Snowball{thickness}`（`src/planet/defs.rs:1106-1109`）；冰封星球与冰期通过反照率 0.7 的 SeaIce/IceSheet 形成正反馈（雪球—温室逃逸难度），`src/planet/initial_conditions.rs:13-25` 把温度统一设 250 K、水汽清零，靠 `cycles_before_start=150` 演化。太阳射线（SolarRay）与火山是玩家/随机改变地形与大气成分（O₂/N₂/CO₂/Ar 直接加质量、抽海洋水、埋碳燃烧）的主要手段（`src/planet/tile_event.rs:100-137`、`src/planet/geological_event.rs:41-92`）。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：没有实体 ID，只有格子里的槽位

`Tile`（`src/planet/mod.rs:54-74`）：

```rust
pub struct Tile {
    pub biome: Biome,
    pub structure: Option<Structure>,
    pub animal: [Option<Animal>; AnimalSize::LEN], // Small/Medium/Large 三档，每档至多 1 个物种
    pub height: f32,
    pub biomass: f32,        // kg/m2
    pub fertility: f32,      // %
    pub temp: f32,           // 空气温度 K
    pub sea_temp: f32,       // 海水温度 K
    pub rainfall: f32,       // mm/year
    pub vapor: f32,
    pub buried_carbon: f32,  // Mt
    pub ice: f32,            // m
    pub tile_events: TileEvents, // SmallVec<[TileEvent; 4]>
}
```

`Structure` 是带数据的枚举：6 种玩家设施（`OxygenGenerator/Rainmaker/FertilizationPlant/Heater/CarbonCapturer/GiftTower`）+ `Settlement(Settlement)`（`src/planet/defs.rs:146-154`）。`Settlement` 带 `id: AnimalId`（`ArrayString<20>` 栈内字符串）、`age`、`pop`、`tech_exp`、`str`、`biomass_consumption`、`state`、`kind`、`since_state_changed`（`src/planet/defs.rs:325-336`）。`Animal { id, n: f32 (0..1 占用度), evo_exp }`（`src/planet/defs.rs:287-293`）。`Civilization { name, most_advanced_age, total_pop, total_settlement[6], total_energy_consumption[6], civ_control }` 存在 `Planet.civs: FnvHashMap<AnimalId, Civilization>`（`src/planet/civ.rs:10`、`src/planet/defs.rs:295-304`）。

这种“格子内枚举 + 极少数全局映射”的表示等价于**隐式实体池**：销毁只是 `tile.structure = None` / `tile.animal[i] = None`，无需 ECS 实体管理或 ID 回收；扩张/载具/部队/瘟疫等瞬时对象存于 `TileEvents` 的 `SmallVec<[TileEvent; 4]>`，同类型事件插入时原地替换（`src/planet/tile_event.rs:8-14`），离开定居点的定居点专属事件自动清除（`src/planet/tile_event.rs:52-54`）。代价：同一时刻同一格不能有两个同尺寸物种、不能有两个建筑，也无法表达驻留在格间的独立个体；所有“移动”都是把事件值搬移到相邻格。

### 4.2 动物“AI”：反应-扩散 + 拥挤度场

`sim_animal` 每 5 周期遍历全图（串行），对每格每尺寸调用 `process_each_animal`（`src/planet/animal.rs:19-187`）：

1. **生长**：`cap = calc_cap`；`ratio = n/cap`；`dn = g·ratio·(1-ratio)`，`g=0.01`，clamp ±0.2；`new_n ≤ 1.0`；`< 0.04` 视为灭绝清空（`src/planet/animal.rs:58-74`）。
2. **承载力** `calc_cap`：栖息地不匹配为 0；陆生用 `clamp(biomass/12.5,0,1)`、海生用 `clamp(fertility/30,0,1)`；乘以 `calc_cap_by_atmo_temp`：温度适宜度用梯形隶属函数（核心区间 ±5 °C 斜坡，`range_to_livability_trapezoid`，`src/planet/misc.rs:52-78`）× 按体型区分的 O₂ 适宜区间（0.05–0.50 / 0.14–0.45 / 0.16–0.45 atm）；若在定居点格再乘 `settlement_effect`（如鲨鱼 0.2、鼠 1.0）（`src/planet/animal.rs:189-235`）。
3. **分裂/扩散**：`cr = calc_congestion_rate`，使用 5×5 核（离中心 2 格权重 1、内圈权重 2，`src/planet/misc.rs:81-103`）；同种计 1.0，同栖息地的异种计 `animal_congestion_weight_by_other_animals=0.2`；概率 `clamp(0.7×(0.6·n - cr), 0, 1)`；通过后在 8 邻格中筛出栖息地匹配、可覆盖（若格内已有同尺寸动物，仅当其是自己演化来源时以 0.9 概率覆盖，`can_fisson_to`）且承载力 > 灭绝阈值的格，随机选一个，原格 `n/2`，目标格复制（`src/planet/animal.rs:76-113`）。
4. **进化/文明化**：`evo_exp += n`，累计 ≥100 后清零，按 `base_evolution_prob(0.01) × (planet.state.animal_evolution/100)` 概率从加权演化表 `AnimalEvolutionTable` 抽一个后代，在自身及 Chebyshev 半径 1、2 内找到承载力 >0 的格放置 `n=1.0` 的新物种并 `return`（本周期不抽文明）；否则以 `calc_civ_prob` 尝试文明化（该格 `sim.domain` 为空时）。演化表由动物 RON 的 `evolve_from: [(id, weight)]` 反向构建（`src/planet/sim.rs:198-240`），例如 `rat ← lizard(1.5)`、`ant ← crab(1.0)`。
5. **拥挤致死**：`clamp(0.02×(cr - 0.65), 0, 1)` 概率清空。
6. **随机游走**：以 `animal_move_weight=0.2` 选 8 邻之一，若目标格同尺寸槽为空，接受概率 `clamp(cap_dest/(cap+0.001),0,1)` 把整个 `Animal` 搬过去。

整套“AI”没有寻路、没有个体状态机，完全由局部标量场（温度、O₂、生物量/肥力、拥挤度核）驱动；随机游走相当于每 5 周期最多移动一步的扩散。设计上它是“生态位动力学”而不是“个体行为”。

### 4.3 文明起源概率

`calc_civ_prob`（`src/planet/animal.rs:237-260`）：

```
base_civ_prob(0.0006) × (state.civ_prob/100) × attr.civ_prob × aquatic_factor(0.15)
× size_factor{Small 0.1, Medium 1.0, Large 0.5}
× Π_{已有文明} factor_by_existing_civs[该文明当前最高时代]
  // factor = (0.25, 0.125, 0.0625, 0, 0, 0)
```

即第一个文明出现后第二个概率×0.25、第三个×0.125、第四个×0.0625，而任何已有文明进入工业/原子/早期太空后新文明概率归零——从机制上把文明数量限制在 1–3 个并避免“遍地开花”。`tutorial::CIVILIZEABLE` 原子布尔可在教程中关闭自动文明化。手动文明化消耗 `civilize_cost = 300` 基因点（`src/action.rs:53-75`、`src/planet/action.rs:123-126`）。`civilize_animal` 在 `SpiralIter::new(pos).take(255)` 内找第一个空建筑格放石代定居点（`src/planet/civ.rs:407-444`）。

### 4.4 定居点与文明模拟（`src/planet/civ.rs`）

`sim_civs` 每周期按地图顺序扫描每个 `Structure::Settlement`：

1. 若当前群系不满足该动物的栖息地 → 拆毁定居点（`src/planet/civ.rs:26-30`）。
2. `process_settlement_energy`（见 §5.2）计算 `energy_eff[p]` 与 `biomass_consumption`。
3. 若该文明正处出埃及事件则跳过人口/扩张（只做统计）。
4. 每 8 周期 `update_state`（`src/planet/civ.rs:148-203`）：若生物量消费 > 本格生物量×20（单位换算后）或 `energy_eff < energy_efficiency_required[age]`（随时代 3.5→30）→ `Deserted`；否则仅在“生物量在减少（`diff_biomass < -0.02`）且当前不是 Growing”且距上次变状态 ≥50 周期时，按加权随机表转移状态（Growing/Stable/Declining/Deserted）。
5. 每 5 周期 `tech_exp`（`src/planet/civ.rs:267-312`）：处于 Growing/Stable 且 `pop > init_pop[age]` 时，科技增量 = `0.05 × sqrt(norm_pop) × min(总人口/ tech_exp_total_pop_factor[age], 2)`，受文明滑条 `tech_development` 调节；否则每 5 周期 `-0.4` 倒退。`tech_exp > tech_exp_evolution[age]`（150/200/300/500/800）升代并清零、状态回 Growing、记报告/文明最高时代；`tech_exp < -100` 且 age>0 时降代。
6. **人口**（`src/planet/civ.rs:54-101`）：容量 `cap = settlement_max_pop[age](16→5200) × planet_area_factor × 温度/O₂适宜度(含 civ_temp_bonus[age] 0→7.5 °C 的温度宽容加成)`；Stable 状态在 `min(pop,cap)` 附近 ±5% 波动，Declining/Deserted 乘 `pop_factor(0.94/0.20)`；Logistic：`dn = 0.001 × pop × (1 - pop/cap)`，正增长时受火药事件禁用与 `pop_growth` 滑条控制；`pop < init_pop[age]×0.5` 则定居点消失。
7. **扩张**（每 7 周期，`src/planet/civ.rs:205-265`）：概率 `clamp(0.05 × min(pop/settlement_spread_pop[age],2),0,1)`（受人口滑条调节）；在 Chebyshev 半径 2 内找空建筑格：栖息地匹配、无阻断事件（火/黑尘/战争/核爆/火山/太阳射线/未治愈瘟疫）、且 `settlement_cr[q] < 0.67 × (fertility/100) × 温度适宜度`；对同文明较老时代邻居以 0.2 概率“科技传播”直接升代（`s.age = settlement.age`）。
8. 扫描结束后 `consume_buried_carbon`（化石燃料扣埋碳并释放 CO₂，`src/planet/civ_energy.rs:286-303`），按 `sim.civ_sum` 汇总文明总人口/定居点数/能耗，若某文明既无定居点也无移动单位则从 `civs` 移除并记 `EventCivExtinct` 报告（`src/planet/civ.rs:116-139`）。
9. 若没有出埃及事件，调用 `sim_settlement_str` 与 `cause_random_events`（每 10 周期按 `cycles % 10` 分别触发载具、瘟疫、颓废、战争；每 3 周期偏移 1 生成部队）。

### 4.5 寻路、移动与战斗

- **载具**（`src/planet/civ.rs:326-405`、`src/planet/tile_event.rs:227-337`）：每 10 周期（`%10==1`）沿海/空 8 邻以 `vehicle_spawn_prob=0.01` 从铁器以上定居点生成 Ship（原子时代 40% 概率为 AirPlane）；每周期按 `direction` 前进一格（`vehicle_ns_move_prob=0.25` 决定是否沿海拔方向 y 移动），最多移动 `map.size().0` 步后消失；进入不适宜群系继续航行，进入适宜且为空的格子时按 `1 - pop_growth_control` 与承载力/拥挤度阈值（乘 `vehicle_settlement_penalty=0.8`）可能直接建新定居点；飞机可继续飞。这是“跨海殖民”的抽象。
- **部队**（`src/planet/war.rs:210-241, 350-488`）：每 3 周期偏移 1，定居点以 `spawn_troop_prob=0.005` 且 `str ≥ 0.5×基础强度` 时派出一半兵力为 `Troop{id,age,dest,str}`；每周期向目标格走一格（`direction` 处理横向环绕，`src/planet/war.rs:465-488`），到达或途经敌定居点时合并或 `exec_combat`；无战争目标时按 `update_target_settlements` 评分（附近埋碳、赠礼塔、人口）选目标。
- **战斗模型**：`str = pop × energy_eff × 0.01`（每 3 周期补充 30% 至上限）（`src/planet/war.rs:490-492, 192-208`）；`exec_combat` 每周期双方各扣“对方强度×0.02”，伤亡 `damage×0.3` 转为人口损失（`src/planet/tile_event.rs:139-157`）；`exec_combat_until_finish` 用平方差一次性结算（`str_def² - str_off²` 开方）。
- **战争发起**（`src/planet/war.rs:8-118`）：内战每周期每定居点概率 `1e-4 × aggressiveness`（>1 时平方放大）；物种间战争按文明对 `inter_species_war_prob[age]`（铁器 2e-3、工业/原子 4e-3、早期太空 3e-3）× `sqrt(a0²+a1²)`；核战争按 `nuclear_war_prob[age]`（原子 2e-3，早期太空 8e-5）并在持续 16 周期内每工业以上定居点每周期 1% 概率触发 `NuclearExplosion` 事件（10 周期，燃烧生物量、气溶胶、摧毁定居点与动物）。战争作为 `PlanetEvent::War` 存入 `Events.in_progress` 带持续时间，互斥由 `in_war`/`get_enemies` 查询。
- **瘟疫**（`plague.rs`）：玩家可对定居点投放（花 1 基因点）；每周期感染定居点人口以 1% 速度逼近 `target_pop/2`，低于 `target_pop` 即“治愈”并调用 `change_state_after_bad_event`；每周期 20%×infectivity 传给 8 邻定居点；若仍存在感染，以 20%×distant_infectivity 传给全图最大未感染的工业+定居点；感染者归零则瘟疫结束。随机自动瘟疫入口 `cause_plague_random` 目前为空函数（`src/planet/plague.rs:36`）。
- **颓废（Decadence）**（`decadence.rs`）：铁器以上、人口 >10% 最高容量的成熟定居点每周期 `decadence_prob=1e-6` 触发；持续 2000–4000 周期、间隔 3000–4000；期间强制 Declining 并以 0.2 概率传给同文明同代邻居；若定居点先升代则“治愈”。可视为文明内部瓦解（罗马式衰亡）。
- **出埃及**（`exodus.rs`）：每 4 周期检查；存在早期太空时代定居点的文明，若平均科技 >2750、总人口 >2,000,000、且没有进行中的事件（颓废/出埃及/战争/瘟疫），则按 `0.4 × 科技滑条² × 核能权重²(权重<0.5 则为 0) × 科技比 × 人口比` 概率启动出埃及：每个定居点以 0.02 概率获得 300 周期倒计时后消失，全部消失后文明移除（`EventExodusCompleted`）。这是“文明逃离星球”的胜利/终结条件。

### 4.6 建筑与“上帝工具”

建筑分两类：`Planet.map` 每格的 `Structure`（玩家设施与定居点，占用整格，`placeable` 要求该格无结构，`src/planet/action.rs:14-29`），以及 `Planet.space_buildings: FnvHashMap<SpaceBuildingKind, Building>` 的全局太空建筑（只有数量 `n` 和 `control`，`src/planet/defs.rs:96-116`）。设施效果是 10 种 `BuildingEffect`（`src/planet/defs.rs:480-517`）：

- `SprayToAtmo{kind,mass,limit_atm}`：制氧机每周期向大气加 4000 Mt O₂ 直到分压 0.21（`list.structures.ron`）；氮/碳输入器同理。
- `RemoveAtmo{mass,efficiency_table}`：离子辐照器按大气压查效率 0→0、0.1→1.0，移去气体（`src/planet/buildings.rs:71-79`）。
- `Vapor`：造雨机每周期给自己格水汽 +5000/360（`src/planet/water.rs:85-86`）。
- `Heater{heat}`：加热器每周期向本格输入 1e18 J（`src/planet/heat_transfer.rs:87-93`）。
- `Fertilize{increment,max,range}`：施肥厂在 `CDistRangeIter` 半径 2 内每周期 +0.1 至 40（`src/planet/biome.rs:22-35`）。
- `CaptureCarbonDioxide{mass,limit_atm}`：碳捕获器按 CO₂ 在大气中占比抽走 `mass=2e4` 中的相应 CO₂，碳以埋碳形式放入本格 ±3 随机格，O₂ 低于 0.3 时还回 O₂（`src/planet/buildings.rs:111-131`）。
- `AddWater`、`SupplyEnergy`（赠礼塔）、`ProduceMaterial`（小行星矿站每周期 +20 材料）、`AdjustSolarPower`（轨道镜按 `IncreaseRate(i32)` 控制太阳倍率，`src/planet/buildings.rs:29-60`）。

`buildings::update` 每周期统计所有工作建筑数量（太空建筑 `n` + 地图上各设施计数，定居点不计），据此累加 `res.power/used_power/diff_material/solar_power_multiplier`；`buildings::advance` 处理全球建筑效果与逐格碳捕获。电力不足由 `buildable()` 在建造前检查 `surplus_power() < -building.power`（`src/planet/action.rs:4-12`），建造失败则工具不出手。

上帝工具集中定义在 `CursorMode`（`src/screen.rs:33-45`）：`Normal、Demolition、Civilize、Build(StructureKind)、TileEvent(TileEventKind)、SpawnAnimal(AnimalId)、EditBiome(Biome)、ChangeHeight(f32)、PlaceSettlement(AnimalId, CivilizationAge)、CauseEvent(Decadence/CivilWar/NuclearExplosion)`。`cursor_action`（`src/action.rs:32-146`）把 `CursorAction{p, _drag}` 逐条分发；`CauseEvent` 与 `EditBiome/ChangeHeight/PlaceSettlement` 实为调试/创造工具（`PlanetDebug` trait，`src/planet/debug.rs:109-182`），由 `src/ui/debug_tools.rs`（`Alt+F12` 打开）提供。资源成本检查在 `cursor_mode_lack_and_cost`（`src/action.rs:160-200`），悬停缺资源时 `hover_tile_tooltip` 显示红色“Not enough”图标。

## 5. 宏观系统

### 5.1 文明时代与人口结构

文明时代 6 级（Stone/Bronze/Iron/Industrial/Atomic/EarlySpace，`src/planet/defs.rs:342-354`），各时代的核心参数都由数组查表给出：`settlement_init_pop`（1→40）、`settlement_max_pop`（16→5200）、`civ_temp_bonus`（0→7.5 °C）、`energy_demand_per_pop`（10→420 GJ/人）、`energy_source_limit_by_age`、`energy_efficiency`/`energy_high_efficiency`（6×6 矩阵）、`energy_efficiency_required`（3.5→30）、`tech_exp_total_pop_factor`（600→2e6）、`tech_exp_evolution`（150/200/300/500/800）等，全部在 `assets/planet.params.ron:220-330`。这意味着“时代”不是独立系统，而是所有宏观规则的索引维度——复用价值很高：扩张新维度（如政体、文化）只需加表与索引[归纳]。

### 5.2 能源—资源—生态耦合（最精细的宏观子系统）

`src/planet/civ_energy.rs:8-88` 每周期预计算：

- `settlement_cr[p]`：5×5 核统计周围定居点密度（0..1）。
- `energy_wind_solar`：按行星太阳常数查表（`table_solar_constant_wind_solar`）×`tile_area`。
- `energy_hydro_geothermal[p]`：按本格降雨查表（`table_rainfall_hydro`）×`tile_area` + 若海拔 > `max_depth_undersea_resource=-10000`（几乎总是）则均摊的可用地热 `geothermal_power × 0.015 × 86400 × 1e-9 / n_tiles`。
- 每个文明汇总 `civ_sum`：`fossil_fuel_src_tiles: BTreeMap<NotNan<f32>, Coords>` 保留埋碳超阈值（200 Mt）最多的 36 格，`fossil_fuel_supply = 总可采埋碳 × 1e7 GJ/Mt × 0.005`；`gift_supply` 累加赠礼塔 `8e8`。

`process_settlement_energy`（`src/planet/civ_energy.rs:114-284`）为每个定居点求解能源结构：

1. 需求 `demand = pop × energy_demand_per_pop[age]`；
2. 供给：风/光与水电地热来自本格 + 四周 8 格（非定居点格），按 `(1-cr)` 折减拥挤；化石/赠礼按人口占文明总人口比例分摊；核能 = `demand × a`，`a` 在原子代为 `clamp(0.2 + tech_exp,0,1)`、早期太空为 1；
3. 分配：每类能源按 `(eff, 供给)` 降序贪心满足剩余需求；每类有“高效档”与“普通档”两个效率（如工业煤电 35 vs 60），高效档受 `high_efficiency_limit_by_supply/demand` 与文明滑条 `energy_weight[src]` 限制；
4. `sum_eff += 消耗/eff`，`energy_eff[p] = demand / sum_eff`，即“效率加权平均”；低于 `energy_efficiency_required[age]` 定居点会衰败；
5. 计算废弃能耗（`energy_source_waste_by_age`）；生态冲击 `impact_on_biomass = Σ energy_source_biomass_impact[src]×消耗`（生物质 1.0、风/光 0.02、水/地热 8e-5、化石 4e-5、核 2e-5，高效风/光 6e-5），再除以 `biomass_energy_factor=40000` 得 `settlement.biomass_consumption`——这就是人类取能与毁林的耦合点。

能源分配核心（`src/planet/civ_energy.rs:204-225` 节选）：

```rust
v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); // 按效率降序
let mut remaining = demand;
let mut sum_eff = 0.0;
remaining -= high_eff_biomass_supply;
sum_eff += high_eff_biomass_supply
    / params.sim.energy_high_efficiency[age][EnergySource::Biomass as usize];
consume[EnergySource::Biomass as usize] = high_eff_biomass_supply;
for (src, eff, supply) in v {
    let demand_limit =
        demand * params.sim.energy_source_limit_by_age[age][src] * limit_by_control[src];
    let a = (demand_limit - consume[src]).min(supply).min(remaining);
    consume[src] += a;
    remaining -= a;
    if eff > 0.0 { sum_eff += a / eff; }
}
consume[EnergySource::Biomass as usize] += remaining;
```

`consume_buried_carbon` 把化石能耗折算回埋碳消耗并等量释放 CO₂ 到大气（`src/planet/civ_energy.rs:286-303`）；生物质消耗在 `src/planet/biome.rs:158` 从本格生物量扣除（优先扣定居点附近生物量最大的一格，`src/planet/biome.rs:334-362`）。由此形成完整的**“工业 → 烧化石 → CO₂↑ → 温室↑ → 温度/降水变 → 生物量/承载力变 → 定居点容量变”**闭环，加上 `biomass_to_buried_carbon_ratio` 的负反馈。

### 5.3 微观—宏观耦合点一览

| 微观/格子量 | 流向宏观 | 宏观反馈回格子 |
|---|---|---|
| `temp`、`O₂` 分压 | 文明/动物承载力、温度容许加成 | 工业温室、气溶胶、黑尘、火山 |
| `biomass`、`fertility` | 动物承载力、能源（生物质/水力）、扩张阈值 | 定居点消费、施肥厂、群系转移 |
| `buried_carbon` | 化石燃料供给（每文明 36 格）、战争目标评分 | 化石燃烧释放 CO₂、碳捕获回埋 |
| `tile_events` | 阻断扩张/人口增长、摧毁定居点 | 战争/瘟疫/颓废/出埃及/火山/核爆产生 |
| `sim.domain` | 生物量增长减半、动物文明化禁区 | 定居点与 8 邻自动更新 |

更新频率同步：物理每周期；文明人口/能量每周期；科技/扩张/动物分频；统计与监控每 100 周期。
### 5.4 宏观系统的周边支撑：报告、监控、历史与成就

- **报告（Reports）**：`Reports { count: Reverse<u64>, reports: BTreeMap<Reverse<u64>, Report>, persistent_warns: Vec<Report> }`（`src/planet/report.rs:11-15`）。`append(cycles, content)` 用 `Reverse(wrapping_add(1))` 作键插入，保证迭代顺序为“最新在前”；`iter()` 把持久告警与普通报告按 `cycles` 归并（`src/planet/report.rs:29-34, 76-93`）。`ReportContent` 15 个变体覆盖动物诞生、文明出现/升代/灭绝/颓废、物种战争开停、核战、出埃及完成与 4 种持续告警（`src/planet/report.rs:95-149`）；`remove_by_cycle_progress()` 规定告警类不随时间清除、事件类超过 `report_lifespan`（默认 10000 周期，`assets/default.conf.toml:8`）后由 `monitor` 删除（`src/planet/report.rs:60-68, 152-160`）。
- **监控（Monitoring）**：`Planet::monitor` 由 `manage_planet::update` 在每次 `advance` 后调用（`src/manage_planet.rs:224`），仅在 `cycles % 100 == 1` 时执行（`src/planet/monitoring.rs:5`）。4 条阈值：平均气温 >313.15 K（40 °C）或 <273.15 K（0 °C）、O₂ 分压 <0.15 atm、CO₂ 分压 <150 ppm（`assets/planet.params.ron:471-476`）；命中则 `append_persitent_warn`，恢复则 `remove_persitent_warn`（按判别式匹配）。同一告警 1000 周期内只刷新一次时间戳（`src/planet/report.rs:40-53`），避免每 100 周期刷屏。
- **历史记录（Stat）**：`record_stats` 每 100 周期把 `average_air_temp/average_sea_temp/average_rainfall/biomass/buried_carbon/p_o2/p_n2/p_co2/pop: FnvHashMap<AnimalId,f32>` 推进 `VecDeque<Record>` 头部并截到 101 条（`src/planet/stat.rs:59-87`）。`Record::pop(None)` 返回全文明人口合计，`Stat::record(cycles, params)` 用 `cycles / interval_cycles` 反查历史（`src/planet/stat.rs:49-52, 89-97`）——成就 `DestroyPlanet` 用该接口回看第 3000 周期是否曾“生物量>50 万且人口>1000 而如今归零”（`src/planet/achivement.rs:165-175`）。这是低成本“文明考古”接口的范例。
- **成就（Achievement）**：`Achivement` 以 `#[repr(u16)]` 分组编号（1xx 生态、101 冰期融化…、2xx 文明、3xx 能源/毁灭，`src/planet/achivement.rs:6-35`），`check_achivements` 每 10 周期在 `FixedUpdate` 中运行（`src/achivement_save.rs:23, 32-34`）并遍历未解锁项；部分条件直接读 `sim.biomass_consumption`（砍伐成就依赖上周期 `sim` 缓存，`src/planet/achivement.rs:177-190`）或 `planet.cloud_albedo(params)`（`dark-clouds` 需云反照率 ≥0.79），`ThreeWayDeadlock` 要求恰好 3 个文明人口各 >3,000,000（`:191-198`）。解锁集合通过 `UnlockedAchivements(FnvHashSet<Achivement>)` 资源 → base64+rmp 存到 `saves/achivements`（`src/achivement_save.rs:15-16, 19, 36-60`）。
- **耦合观察**：`biome`、`civ`、`achivement` 都读上一阶段写入 `Sim` 的缓存（`diff_biomass`、`biomass_consumption`、`domain`、`energy_eff`），这要求 `Planet::advance` 的阶段顺序与“不中途清空 `Sim`”这一不变量成立；玩家操作调用 `planet.update` 时只改 `working_buildings/domain/energy_wind_solar/res`，不触碰这些逐周期缓存，故不会破坏“暂停时查看”的语义 [归纳]。


## 6. 关键数据模型与数据结构

### 6.1 `Planet` 与 `Sim` 的分层

`Planet`（`src/planet/mod.rs:118-132`）是**可序列化的完整世界状态**：`cycles: u64`、`basics`（半径/太阳常数/地热总功率）、`state`（太阳倍率、滑条控制值）、`res`、`map: Array2d<Tile>`、`atmo`、`water`、`space_buildings`、`events`、`civs`、`stat`、`reports`。

`Sim`（`src/planet/sim.rs:11-76`）是**不可序列化、可重建的派生工作区**，把逐格临时量拆成独立 SoA 数组，便于 rayon 按索引并行与双缓冲：

```
insolation, atemp/atemp_new, atmo_heat_cap, stemp, sea_heat_cap, albedo,
vapor/vapor_new, humidity, fertility_value_and_effect: (f32,f32), diff_biomass,
working_buildings: FnvHashMap<BuildingKind,u32>, energy_hydro_geothermal,
civ_sum: CivSum, energy_wind_solar, domain: Option<(AnimalId,f32)>, energy_eff,
settlement_cr, biomass_consumption, war_counter, war_target_settlements,
new_achievements, animal_evolution_table
```

之所以这样切分：`Planet.map` 的 `Tile` 是 AoS（一个格子的温度、生物量、群系、事件放一起），串行阶段（生物量应用、碳交换、动物/文明扫描）逐格读取全部字段友好；并行阶段只需单一标量场，拆出 `Sim` 的 SoA 数组才能 `par_iter_mut` 同时读取邻居并写另一缓冲。`Sim` 在加载存档后用 `Sim::new(&planet, &params)` 重建（`src/manage_planet.rs:388`），`atemp/vapor` 从 `Tile.temp/vapor` 回填（`src/planet/sim.rs:88-94`）。

### 6.1.1 核心数据结构字段表

**表 6-1 `Tile`（`src/planet/mod.rs:55-74`，AoS，`Array2d<Tile>` 行主序连续存放）**

| 字段 | 类型 | 语义与单位 | 主要写入者 | 布局/备注 |
|---|---|---|---|---|
| `biome` | `Biome` | 群系；`#[repr(u8)]` + `Serialize_repr`（Rock=1、Ocean=21、Grassland=41、BorealForest=61…，`src/planet/defs.rs:68-88`） | `src/planet/water.rs:44-50`、`src/planet/biome.rs:194-265`、`geological_event.rs`、`src/planet/tile_event.rs:132-135`、`src/planet/debug.rs:122-124` | 1 字节枚举判别值 |
| `structure` | `Option<Structure>` | 玩家设施或 `Settlement`；每格至多 1 个 | `action.rs`/`planet/action.rs`、`civ.rs`、`tile_event.rs`、`geological_event.rs` | 最大变体为 `Settlement`（约 32 B 载荷）+ 判别符，约 36–40 B [推断] |
| `animal` | `[Option<Animal>; 3]` | 按 `AnimalSize`（Small/Medium/Large）三槽，每槽至多 1 个物种存量 | `animal.rs`、`src/planet/tile_event.rs:74,111,173`、`debug.rs` | `Animal{id:ArrayString<20>, n:f32, evo_exp:f32}` 约 28 B/槽 [推断] |
| `height` | `f32` | 海拔 [m]，0 起算 | `map_generator.rs`、`new.rs`、`src/planet/debug.rs:126-130`、`src/planet/geological_event.rs:84`、`src/planet/tile_event.rs:122` | 4 B |
| `biomass` | `f32` | 生物量密度 [kg/m²]；全球合计乘 `tile_area·1e-9` 得 Mt | `src/planet/biome.rs:168-186`、`src/planet/tile_event.rs:56-75,113-114,162-168` | 4 B |
| `fertility` | `f32` | 肥力 [%]，clamp 0..100 | `src/planet/biome.rs:92-106`、`src/planet/water.rs:48` | 4 B |
| `temp` | `f32` | 空气温度 [K]，默认 300.0 | `src/planet/heat_transfer.rs:161-167`、`src/planet/initial_conditions.rs:23` | 4 B |
| `sea_temp` | `f32` | 海水温度 [K]；非海格存 `NaN` 哨兵（`src/planet/heat_transfer.rs:140-141`） | `src/planet/heat_transfer.rs:132,156`、`src/planet/water.rs:46`、`src/planet/initial_conditions.rs:20` | 4 B |
| `rainfall` | `f32` | 年降水量 [mm/year] = `vapor×360` | `src/planet/water.rs:118-120` | 4 B |
| `vapor` | `f32` | 格点水汽（未乘 360 的日尺度量） | `src/planet/water.rs:117-118`、`src/planet/initial_conditions.rs:24` | 4 B |
| `buried_carbon` | `f32` | 埋藏碳 [Mt]（1 Mt = 10¹² g） | `src/planet/new.rs:148-151`、`src/planet/biome.rs:183`、`src/planet/buildings.rs:127`、`src/planet/geological_event.rs:73-74`、`src/planet/civ_energy.rs:298` | 4 B |
| `ice` | `f32` | 冰厚 [m] | `src/planet/water.rs:141-155`、`src/planet/initial_conditions.rs:22` | 4 B |
| `tile_events` | `TileEvents(SmallVec<[TileEvent; 4]>)` | 格上时效事件集合，12 变体；同 `kind()` 原地替换 | `tile_event.rs`、`civ.rs`、`war.rs`、`plague.rs`、`decadence.rs`、`exodus.rs` | 内联 4 槽 + 长度；`TileEvent` 最大变体（含 `Vehicle`/`Troop`/`War`）约 40 B，总体约 180–200 B [推断] |

**表 6-2 `Sim` 工作区（`src/planet/sim.rs:11-76`，不进存档，读档/新建时由 `Sim::new` 重建）**

| 字段 | 类型 | 语义 | 写→读 | 并行 |
|---|---|---|---|---|
| `insolation` | `Array2d<f32>` | 日照 [J/m²]（按纬度表 × `state.solar_power`） | `calc_insolation` → `heat_transfer` | 否（仅太阳常数变时重算） |
| `atemp` / `atemp_new` | `Array2d<f32>` | 大气+地表温度 [K] 双缓冲 | 每轮子迭代读旧写新后 `swap`（`src/planet/heat_transfer.rs:101`） | 是（写 `atemp_new`） |
| `atmo_heat_cap` / `sea_heat_cap` | `Array2d<f32>` | 大气柱与深海层热容 [J/K] | `src/planet/heat_transfer.rs:19-34` → 温度计算/海气交换 | 是（生成）/串行读 |
| `stemp` | `Array2d<f32>` | 深海温度 [K] | 从 `Tile.sea_temp` 拷贝（`src/planet/heat_transfer.rs:105-107`） | 是（海洋扩散） |
| `albedo` | `Array2d<f32>` | 反照率 0..1 | `src/planet/heat_transfer.rs:37-46` → 温度计算 | 是 |
| `vapor` / `vapor_new` | `Array2d<f32>` | 水汽双缓冲 | `src/planet/water.rs:74-112` 子迭代后 `swap` | 是（写 `vapor_new`） |
| `humidity` | `Array2d<f32>` | 温度修正后的有效湿度 [mm] | `src/planet/water.rs:122-125` → `biome.rs` 肥力/生物量 | 是（读） |
| `fertility_value_and_effect` | `Array2d<(f32, f32)>` | 新肥力值 + 建筑/定居点效果 | `src/planet/biome.rs:18-41` 串行写效果，`:47-96` 并行算新值 | 部分 |
| `diff_biomass` | `Array2d<f32>` | 本周期生物量增量 [kg/m²] | `src/planet/biome.rs:136-165` → `src/planet/civ.rs:169` 判断状态 | 是（写） |
| `domain` | `Array2d<Option<(AnimalId, f32)>>` | 定居点及其 8 邻的文明归属（附带定居点人口作权重，用于覆盖） | `src/planet/civ_energy.rs:90-112` → `src/planet/biome.rs:159`、`src/planet/animal.rs:157`、`src/ui/map.rs:288-296` | 否 |
| `settlement_cr` | `Array2d<f32>` | 5×5 核定居点拥挤度 0..1 | `src/planet/civ_energy.rs:12-24` → 能源供给折减、扩张阈值 | 是 |
| `energy_eff` | `Array2d<f32>` | 能源效率 `demand/sum_eff` | `src/planet/civ_energy.rs:239` → 定居点存亡、兵力基础值（`src/planet/war.rs:491`） | 否 |
| `biomass_consumption` | `Array2d<f32>` | 定居点生物质消费 [Mt]，集中于附近生物量最大格 | `src/planet/biome.rs:334-362` → `src/planet/biome.rs:158` | 否 |
| `civ_sum` | `CivSum(HashMap<AnimalId, CivSumValues>)` | 每文明每周期聚合：总人口、各时代定居点数、各能源消耗、Top-36 化石格 `BTreeMap<NotNan<f32>, Coords>`、赠礼供给、移动人口 | `src/planet/civ_energy.rs:8-88`、`src/planet/civ.rs:116-139` | 否 |
| `working_buildings` | `FnvHashMap<BuildingKind, u32>` | 运作中的建筑计数（太空建筑 `n` + 地图非定居点设施） | `src/planet/buildings.rs:134-155` → `:29-99` | 否 |
| `animal_evolution_table` | `AnimalEvolutionTable` | `evolve_from` 反向索引 + `WeightedIndex<f32>` | `src/planet/sim.rs:198-240` → `src/planet/animal.rs:123` | 否 |

**表 6-3 文明/生态核心结构（`src/planet/defs.rs`）**

| 结构 | 字段（类型） | 要点 |
|---|---|---|
| `Animal`（`:288-293`） | `id: AnimalId`、`n: f32`、`evo_exp: f32` | `n` 是 0..1 的占位/存量（非个体数），`n/cap` 进入 Logistic；`evo_exp` 累计到 100 触发演化抽签 |
| `Settlement`（`:326-336`） | `id: AnimalId`、`age: CivilizationAge`、`pop: f32`、`tech_exp: f32`、`str: f32`、`biomass_consumption: f32`、`state: SettlementState`、`kind: SettlementKind`、`since_state_changed: u16` | 每个定居点都复制一份“文明身份 + 本地状态”，无独立实体表；`kind` 含 Normal/Aquatic/Shelter 但源码中未见写入 Shelter 的逻辑 [归纳] |
| `Civilization`（`:296-304`） | `name: Option<String>`、`most_advanced_age`、`total_pop: f32`、`total_settlement: [u32; 6]`、`total_energy_consumption: [f32; 6]`、`civ_control: CivControl` | 以 `AnimalId` 为键存于 `Planet.civs: FnvHashMap`；`current_age()` 由 `total_settlement` 中最大非零下标反推（`src/planet/civ.rs:504-515`） |
| `CivControl`（`:307-323`） | `pop_growth/tech_development/aggressiveness: i16`、`energy_weight: BTreeMap<EnergySource, u8>` | 默认 100；滑条范围 0..=200（`src/ui/control.rs:229,243,257`），能源权重 0..=100（`:274`） |
| `Building`（`src/planet/mod.rs:97-109`） | `n: u32`、`control: BuildingControlValue` | 太空建筑全局计数；`control` 取 `AlwaysEnabled` 或 `IncreaseRate(i32)`（轨道镜太阳倍率） |
| `BuildingAttrs`（`src/planet/defs.rs:424-435`） | `power: f32`、`cost: f32`、`build_max: Option<u32>`、`effect: Option<BuildingEffect>`、`control: BuildingControl` | `power` 正=发电、负=耗电；`buildable` 以 `surplus_power() < -power` 判失败 |

### 6.2 参数与查表：`Params` 体系

`Params`（`src/planet/defs.rs:572-598`）由四层组成：

- `SimParams`（约 110 个字段，`src/planet/defs.rs:630-882`）：物理常数、`Vec<(f32,f32)>` 查表（线性插值）、矩阵 `[[f32; LEN]; LEN]`、数组常量。
- `EventParams`（`src/planet/defs.rs:885-1000`）：事件概率/时长/强度/成本。
- `StartParams`（`src/planet/defs.rs:600-626`）与 `StartPlanet`（`src/planet/defs.rs:1054-1084`）：默认开局的 `size:(128,64)`、大气分压表、水体积、太空建筑、预热周期；星球种子文件用 `(均值, 半径)` 区间经 `SymmetricalLinearDist` 采样再按 `floor(10,...)` 取整（`src/planet/mod.rs:191-247`），保证同一种子每次随机幅值但量级受控。
- 枚举表：`biomes`、`structures`、`space_buildings`、`start_planets`、`animals`（`#[serde(skip)]` 的字段由多文件资产合并填充，`src/assets.rs:276-318`）。

自定义序列化类型（`src/planet/defs.rs:11`、`serde_with_types.rs`）：`Celsius` 在 RON 中以摄氏度书写、反序列化为开尔文并校验有限；`Percent` 把 140 写成 1.4；`DisplayFromStr` 让 `"grassland"` 字符串直接映射 `Biome` 枚举（`strum` 的 `EnumString`/`AsRefStr` 提供 kebab-case 名称）。`Biome` 用 `#[repr(u8)]` + `Serialize_repr` 定值（Rock=1、Ocean=21、Grassland=41、TemperateForest=61…），便于存档紧凑与后续加群系[推断：编号留有空隙]。

`AnimalId = arrayvec::ArrayString<20>`（`src/planet/defs.rs:19`）：零堆分配、可 Copy、键哈希便宜；代价是物种名长度上限 20 且 `HashMap` 遍历顺序不确定（不影响模拟，仅报告顺序）。

### 6.3 容器与内存布局选择

| 场景 | 容器 | 理由/锚点 |
|---|---|---|
| 全图 Tile | `geom::Array2d<Tile>` 行主序 AoS | 逐格串行读取多字段；`Array2d` 来自作者自研 `tile-geom` crate |
| 临时标量场 | `Array2d<f32>` 多组 | 便于 rayon `par_iter_mut().enumerate()` 与 `Coords::from_index_size` 反算坐标（`src/planet/heat_transfer.rs:19-25`） |
| 小集合（气体 4 种、建筑 8 种、文明 0–3 个） | `FnvHashMap` | 无加密需求、哈希快；注意 `Atmosphere::mass` 为 `FnvHashMap<GasKind, f64>`（`src/planet/atmo.rs:32`） |
| 同格多事件 | `smallvec::SmallVec<[TileEvent;4]>` | 多数格 0–1 个事件，避免堆分配（`src/planet/tile_event.rs:5`） |
| 候选邻格 | `arrayvec::ArrayVec<Coords, 8/16>` | 8 邻/半径 2 的 24 邻，栈上收集（`src/planet/animal.rs:99`、`src/planet/civ.rs:225`） |
| 每文明化石格 Top-N | `BTreeMap<NotNan<f32>, Coords>` | 按埋碳升序，超 36 个 `pop_first` 维持 Top-N（`src/planet/civ_energy.rs:60-67`） |
| 历史记录 | `VecDeque<Record>` 容量 `max_record+1=101`，`push_front` | 环形定长（`src/planet/stat.rs:41, 83-86`） |
| 报告列表 | `BTreeMap<Reverse<u64>, Report>` + `Vec<Report>` 持久告警 | 倒序时间遍历、O(log n) 删除过期（`src/planet/report.rs:11-15, 60-68`） |
| 同键合并 | `HashMap` 临时（颓废/出埃及按文明汇总） | `src/planet/decadence.rs:10`、`src/planet/exodus.rs:65` |

估算默认地图常驻内存：`Tile` 含 1 个枚举 + `Option<Structure>`（`Settlement` 约 32 B 载荷）+ 3×`Option<Animal>`（各约 24 B）+ 7×f32 + `TileEvents`（SmallVec 4 槽约 80–100 B），约 250–300 B/格 × 8192 ≈ 2–2.5 MB；`Sim` 约 15 个 f32 场 × 8192 × 4 B ≈ 0.5 MB；整体 <10 MB（不含贴图/音频）[推断，按 Rust 字段布局估算]。因此“地图再大 4 倍”也非内存瓶颈，瓶颈会是每周期 O(N) 的串行段与图形实体数[推断]。

### 6.4 存档时被序列化的枚举

`TileEvent`（`src/planet/defs.rs:174-221`）带 12 种变体，部分携带运行数据（如 `Vehicle{kind,id,age,direction,moved_counter}`、`Troop{id,age,dest,str}`、`War{i,offence_str,offence}`、`Plague{i,cured,target_pop}`）；`PlanetEvent`（`src/planet/defs.rs:524-529`）只有 4 种持续事件（Plague/Decadence/War/Exodus），存放在 `Events.in_progress` 的 `Vec<EventInProgress{event,progress,duration}>`（`src/planet/event.rs:65-70`）；`TileEvents` 的 `insert` 按 `kind()` 去重替换，保证一格同类事件唯一。

### 6.5 关键常量与参数表（节选）

| 常量 / 参数 | 值 | 位置 | 作用 |
|---|---|---|---|
| `TILE_SIZE` / `PIECE_SIZE` | 48.0 / 24.0 px | `src/planet/defs.rs:13-14` | 渲染格尺寸与角块半格 |
| `KELVIN_CELSIUS` | 273.15 | `src/planet/defs.rs:16` | 温度换算；RON 中以 °C 书写、反序列化加该值（`src/planet/serde_with_types.rs:9-33`） |
| `RAINFALL_DURATION` | 360.0 | `src/planet/defs.rs:17` | 年降水 mm 与日水汽互转系数（`src/planet/water.rs:84,119`） |
| `AnimalId` | `ArrayString<20>` | `src/planet/defs.rs:19` | 物种/文明 ID，栈上、可哈希 |
| `STEFAN_BOLTZMANN_CONSTANT` | 5.670e-8 W/(m²·K⁴) | `src/planet/heat_transfer.rs:7` | 辐射出射 |
| `MOLECULAR_WEIGHT_*` | N₂ 28 / O₂ 32 / CO₂ 44 / Ar 40 | `src/planet/atmo.rs:9-12` | 质量↔摩尔↔分压 |
| `AEROSOL_EQUILIBRIUM_TARGET` | 1.0 | `src/planet/atmo.rs:26` | 气溶胶松弛目标（覆盖 RON 同名冗余项） |
| `MATERIAL_MAX` / `GENE_POINT_MAX` | 0.999e6 / 999.0 | `src/planet/resources.rs:4-5` | 资源上限 |
| `FERTILITY_MAX` | 100.0 | `src/planet/biome.rs:9` | 肥力上界 |
| `N_POINTS` | 64 | `src/overlay.rs:29` | 叠加层色阶数 |
| `mol_per_atm` | 1.85e8 | `assets/planet.params.ron:3` | 1 atm 对应摩尔数（10¹² mol 单位） |
| `secs_per_cycle` | 86400 | `assets/planet.params.ron:4` | 1 周期=1 天 |
| `air_heat_cap` | 1000 J/(kg·K) | `assets/planet.params.ron:5` | 空气比热 |
| `land_surface_heat_cap` | 5.0e6 J/(K·m²) | `assets/planet.params.ron:6` | 陆地表层热容 |
| `sea_heat_cap` | 4.0e6 J/(K·m³) | `assets/planet.params.ron:7` | 海水体积热容 |
| `sea_surface_depth` / `sea_heat_transfer_layer_thickness` / `max_deep_sea_layer_thickness` | 10 / 8 / 300 m | `assets/planet.params.ron:8-10` | 海洋混合层与深海层参数 |
| `air_diffusion_factor` / `sea_diffusion_factor` | 0.30 / 0.02 | `assets/planet.params.ron:23-24` | 四邻热扩散强度 |
| `n_loop_atmo_heat_calc` / `n_loop_vapor_calc` | 6 / 4 | `assets/planet.params.ron:25,60` | 每周期子迭代次数 |
| `aerosol_remaining_rate` | 0.9992 | `assets/planet.params.ron:32` | 气溶胶每周期留存率 |
| `green_house_effect_height_decrease` | 8.0e-5 | `assets/planet.params.ron:59` | 海拔对温室效应的削弱系数（×海拔 m ×atm） |
| `vapor_diffusion_factor` / `coeff_vapor_diffusion_adjust_by_h_diff` / `vapor_loss_ratio` | 0.03 / 0.04 / 0.005 | `assets/planet.params.ron:61-63` | 水汽扩散、地形阻滞、水汽损失 |
| `drying_factors` | (24.0, 10.0) | `assets/planet.params.ron:71` | `humidity=rainfall-24×(T°C-10)` |
| 默认地图 `size` / `cycles_before_start` | (128, 64) / 150 | `assets/planet.params.ron:399,413` | 8192 格；开局预热 150 周期 |
| 默认半径/太阳常数/地热功率 | 6.3e6 m / 1400 W/m² / 3.0e13 W | `assets/planet.params.ron:395-397` | `Basics` 默认值 |
| 默认材料/水体积 | 1000.0 / 5.0e17 m³ | `assets/planet.params.ron:401,408` | 开局资源 |
| `history.max_record` / `interval_cycles` | 101 / 100 | `assets/planet.params.ron:418-419` | 历史环形采样 |
| `animal_sim_interval` / `settlement_spread_interval_cycles` / `advance_tech_interval_cycles` | 5 / 7 / 5 | `assets/planet.params.ron:199,247,256` | 分频 |
| `SETTLEMENT_STATE_UPDATE_INTERVAL_CYCLES` / `SETTLEMENT_RANDOM_EVENT_INTERVAL_CYCLES` | 8 / 10 | `src/planet/civ.rs:12-13` | 状态评估与事件轮盘 |
| `SETTLEMENT_STR_SUPPLY_INTERVAL_CYCLES` / `TROOP_STR_THRESHOLD` | 3 / 0.01 | `src/planet/war.rs:5-6` | 兵力补给与部队消亡阈值 |
| `CAUSE_EXODUS_INTERVAL_CYCLES` | 4 | `src/planet/exodus.rs:5` | 出埃及检查间隔 |
| `CHECK_ACHIVEMENT_INTERVAL_CYCLES` | 10 | `src/achivement_save.rs:23` | 成就检查间隔 |
| `autosave_cycle_duration` / `autosave_max_files` / `manual_max_files` | 1000 / 5 / 5 | `assets/default.conf.toml:5-7` | 自动存档周期与保留数 |
| `slow_speed_sim_duration_ms` / `medium_speed_sim_duration_ms` | 250 / 100 ms | `assets/default.conf.toml:13-14` | 慢/中速推进间隔 |
| `screen_refresh_rate` | `"medium"`（→15 FPS） | `assets/default.conf.toml:9`、`src/manage_planet.rs:235-239` | 地图重绘帧率 |
| `settlement_max_pop` | 16, 120, 400, 3200, 4000, 5200 | `assets/planet.params.ron:222` | 六时代人口上限 |
| `energy_demand_per_pop` | 10, 33, 66, 170, 340, 420 GJ | `assets/planet.params.ron:253` | 六时代人均能耗 |
| `tech_exp_evolution` | 150, 200, 300, 500, 800 | `assets/planet.params.ron:261` | 升代科技阈值 |

## 7. 架构范式与解耦机制

### 7.1 范式配比

- **数据驱动/配置驱动**：极高。所有可调数值、群系阈值、建筑效果、动物属性、初始星球都外置 RON；代码只定义结构类型与查表逻辑。新增一个动物 ≈ 放一个 `*.animal.ron` 文件（含图集 PNG）；新增一种初始星球 ≈ 一个 `*.start_planet.ron`；新增一个玩家设施需同时加 RON 与枚举（`Structure` 枚举决定代码分支，见下）。
- **过程式 + 大 Resource**：`Planet` 是单个 `Resource`，模拟由 28 个模块的 `pub fn sim_* / advance` 函数以固定顺序串联；Bevy 的 ECS 只用于插件生命周期、状态、事件、系统排序、渲染组件（`Sprite`、`Mesh2d`、`AnimatedTexture`、`HoverTile`、`Camera2d`）。**没有一个 tile 是 ECS Entity**。
- **事件总线**：Bevy `Event` 用于跨模块命令（`CursorAction` 输入→动作、`ManagePlanet` UI→生命周期、`Centering` 相机、`ConfChange` 配置持久化、`GlobalDataChanged`、`UpdateDraw` 脏标记、`SwitchPlanet`）。
- **OOP 痕迹**：仅少量 `impl Planet`/`impl Tile` 辅助方法与 trait `PlanetDebug`。没有 Actor、没有行为树/GOAP/效用 AI——宏观“决策”是概率查表与控制滑条。
- **插件钩子**：全部是 Bevy 插件 + `SystemSet`；无 Lua/WASM 脚本或运行时 mod API。

### 7.2 如何避免“系统爆炸”

1. **固定流水线 + 模块边界**：`Planet::advance` 作为唯一显式编排点，子模块只读写 `(Planet, Sim, Params)`，新人加功能只需在流水线选位置；
2. **统一频率机制**：分频全部写在模块函数首行的 `planet.cycles % INTERVAL`（动物、科技、扩张、随机事件、地质、出埃及），没有独立调度器；
3. **查表代替规则分支**：气候、群系、肥力、能源效率等用同一 `linear_interpolation(&Vec<(f32,f32)>, x)`（`src/planet/misc.rs:4-27`），改平衡不必改代码；
4. **枚举 + 判别式**：`EnumDiscriminants` 为 `Structure`/`TileEvent`/`PlanetEvent` 生成 `*Kind` 纯标签枚举，用于计数、查表、去重；`kind()` 方法（`src/planet/defs.rs:156-160, 230-234, 531-535`）把带数据值映射到无数据标签；
5. **SystemSet 分层**：`MainPanels → UiWindows → UpdateHoverTile → mouse_event`、`ManagePlanet → Draw`，避免用大量 `.before/.after(specific_system)` 形成网状依赖。

其代价也明显：`Robustness/演进性` 受限——新增行为常需改 `Planet::advance`、多个 `enum` 与数处 `match`（如 `BuildingEffect` 在 `buildings.rs`、`heat_transfer.rs`、`water.rs`、`biome.rs` 各自匹配），没有统一的“效果分发器”。

### 7.3 模拟与 Bevy 资源命名的解耦

`src/manage_planet.rs:58-61` 直接 `impl Resource for SaveState/Planet/Params/Sim`（孤儿规则允许，因为 `Planet` 和 `Resource` 在本 crate/依赖 crate）。这样 `src/planet/` 模块完全不知道 Bevy，UI/系统直接用 `Res<Planet>` 读取、`ResMut<Planet>` 修改。`SaveState` 也只依赖 `planet::Planet` 与 `tutorial::TutorialState`，不依赖 Bevy 系统。
### 7.4 Bevy 侧调度与插件清单（精读补记）

系统按生命周期挂在 3 个状态与 5 个 SystemSet 上，可直接作为“Bevy 做应用壳”的模板：

| 插件/文件 | 关键系统与挂载点 | 说明 |
|---|---|---|
| `AssetsPlugin` `src/assets.rs:27-61` | `LoadingState::new(AssetLoading).continue_to_state(MainMenu)`；`OnExit(AssetLoading)` 跑 `create_assets_list`/`set_text_global`/`set_music_list` | 所有 RON/TOML/贴图/音频一次加载并合并成资源 |
| `ManagePlanetPlugin` `src/manage_planet.rs:63-93` | `OnExit(AssetLoading)` load_global_data；`OnEnter(MainMenu)` reset_save_state；`OnEnter(Running)` start_sim；`FixedUpdate` update（`run_if Running`）；`Update` manage_planet（`.before(GameSystemSet::Draw).in_set(ManagePlanetSystemSet)`）、save_global_data_on_changed、update_tutorial（`.before(UiWindowsSystemSet)`） | 生命周期事件驱动存档/切换星球 |
| `ScreenPlugin` `src/screen.rs:55-88` | Startup 建相机/窗口图标；`OnEnter(Running)` setup_cursor；Update：(centering,on_resize).before(Draw)、update_hover_tile.in_set(UpdateHoverTile).after(UiWindowsSystemSet)、mouse_event.after(UpdateHoverTile)、keyboard_input | 输入依赖顺序显式化 |
| `UiPlugin` `src/ui/mod.rs:108-166` | `OnExit(AssetLoading)` setup_fonts/load_textures/setup_style；Update：toolbar.in_set(MainPanelsSystemSet).before(UiWindowsSystemSet)；17 个面板系统.in_set(UiWindowsSystemSet)；hover_tile_tooltip.after(UiWindowsSystemSet) | egui 面板统一在系统集内按注册顺序执行，后写 `OccupiedScreenSpace` 供 hover 使用 |
| `DrawPlugin` `src/draw.rs:67-93` | Update：(update_layered_tex_map.pipe(spawn_map_textures), spawn_structure_textures, spawn_animal_textures, spawn_tile_animation_textures, spawn_overlay_meshes).in_set(GameSystemSet::Draw).run_if(Running)；reset_update_draw.after(Draw)；update_animation 定时 500 ms | 渲染器整体由一个脏标记门控 |
| `ActionPlugin` `src/action.rs:21-29` | Update：cursor_action.run_if(Running).before(Draw) | 玩家动作先于绘制，保证同帧置脏 |
| `AchivementPlugin` `src/achivement_save.rs:26-36` | `OnExit(AssetLoading)` load_unlocked_achivement；`FixedUpdate` check_periodic（`run_if Running`） | 成就检查与 `update` 同处 FixedUpdate，顺序未显式约束 [归纳] |
| `ConfPlugin` `src/conf.rs:17-28` | `OnExit(AssetLoading)` load_conf；Update on_change 监听 ConfChange 写回 `conf.toml` | 配置写回用事件触发 |

注意 `Update` 与 `FixedUpdate` 的混用边界：模拟推进在 `FixedUpdate`（每帧 64 次调度），UI/输入/渲染/教程在 `Update`。因此同一帧内 `Update` 的系统可能先于或晚于本帧的 `FixedUpdate`（Bevy 默认执行顺序中 FixedUpdate 在主循环靠前，但并非源码显式保证）；`CursorAction` 触发的 `planet.update` 写入的 `ResMut<Planet>` 与 `FixedUpdate` 的 `ResMut<Planet>` 通过 Bevy 系统访问冲突天然互斥，不会并发写坏数据。这是把大 Resource 交给 Bevy 调度的主要收益：不需要自己加锁，但也会把模拟步与渲染帧绑在同一个调度器里（`multi_threaded` feature 允许不同系统并行，二者因独占 `Planet` 而实际串行）[归纳]。


## 8. 性能优化、并发与 GPU

### 8.1 线程池与并行边界

- 启动时 `rayon::ThreadPoolBuilder::new().num_threads(args.num_threads).build_global()`（`src/platform/native.rs:185-190`），默认 4；Bevy 任务池同样设置（`src/main.rs:87-89`）。wasm 下 rayon `init_rayon` 为空（`src/platform/wasm.rs:160`）——**浏览器版是单线程模拟**[推断：rayon 在 wasm32 无多线程支持]。
- 并行段（`rayon` `par_iter`）：
  - `src/planet/heat_transfer.rs:19-34` 热容；`:38-46` 反照率；`:54-100` 大气温度 6 次迭代；`:109-133` 海洋扩散；
  - `src/planet/water.rs:75-112` 水汽扩散 4 次迭代；
  - `src/planet/biome.rs:47-96` 肥力逐格计算（先串行算建筑效果）；`:136-165` 生物量增量逐格计算；`:195-264` 群系转移（含每格新建 RNG）。
- 串行段：`sim_atmosphere`（仅 4 气体）、`update_civ_energy` 大部分（只有 `settlement_cr` 并行）、`tile_event::advance`、`buildings::advance`（逐格碳捕获）、`heat_transfer` 的海气交换、`water::update_sea_level` 二分（10 次全图扫描）、`biome` 应用肥力与碳交换、`animal`、`civ`、`event`、`stat`。
- 并行正确性基础是**双缓冲 + 只读旧场**：如 `atemp_new` 的 `par_iter_mut().enumerate()` 写新值，闭包里只读 `sim.atemp` 与邻居；`std::mem::swap` 交换（`src/planet/heat_transfer.rs:101`、`src/planet/water.rs:111`）。避免锁，也无原子操作。`biome` 的并行闭包里每格 `misc::get_rng()`（从线程 RNG 再构造 `SmallRng`）——保证了并行确定性的“每格独立随机源”但每次构造有开销，且结果依赖线程 RNG 状态，不可复现[推断]。

### 8.2 增量更新与脏标记

- `UpdateDraw { need_update: bool }`：模拟推进达刷新帧率或玩家操作时置位；`update_layered_tex_map` 检查 `update_draw.need_update || planet.is_changed()`（`src/draw.rs:115`）——利用了 Bevy `Res<Planet>` 的变更检测（`ResMut` 每次解引用即标记 changed，实际上模拟每周期都会改变 Planet）[归纳]。
- 渲染只重建**可见范围**：`InScreenTileRange` 在相机 `Centering` 时按相机缩放与窗口大小算出 `from..to`（`src/screen.rs:284-296`），各 draw 系统只遍历该矩形（`src/draw.rs:173, 243, 340, 419, 494`）。屏幕外地图不花渲染时间。
- 地图小图：`map_img` 只有在 `image_update_counter >= 60 || layer 改变 || NeedUpdate` 时重算（`src/ui/map.rs:120-126`）。
- 实体池化思路：每种精灵系统的 `Local<Vec<Entity>>` 缓存本系统创建的实体，重绘前全部 `despawn` 再重建（`src/draw.rs:159-168` 等）。没有跨帧复用精灵，但实现极简、避免了“diff 图谱”；在 8192 格规模下每帧最多几千实体，Bevy 承受得住[推断]。
- 动画：`update_animation` 以 500 ms 定时器推进 `AnimationCounter`，只改 `Sprite.texture_atlas.index`，不重建实体（`src/draw.rs:511-530`）。
- 地形拼块：`LayeredTexMap` 预先对每格求出“应显示哪些群系层”（自身 + 8 邻中 z 更小者），绘制时每层按四角与邻居同层连通性从 3×3 的 5 种角块变体中选图集索引（`corner_idx`，`src/draw.rs:532-544`），每格最多 9 层×4 角块但通常 1–2 层；z 值用于 Transform 排序（`tile_asset.z / 10.0`）。这是“无自动拼贴图集工具时用手写 3×3 角块实现平滑过渡”的实用方案。

### 8.3 其他性能相关的取舍

- 无 GPU 计算、无 SIMD 显式优化；`noise` 只在建图时用；`image` 只是读窗口图标/转 egui 贴图（`image` crate 开启 `rayon` feature 用于 PNG 解码）。
- `Planet.map` 默认固定 128×64，`StartParams.size` 字段存在（`src/planet/defs.rs:603`）但开始星球配置不覆盖它，即实际游戏只有一种地图尺寸[归纳]；这使性能可预测，也意味着没有 LOD/分块调度。
- 存档用 `rmp_serde` 紧凑二进制 + native `zstd` level 3（`src/platform/native.rs:51-57`），wasm 用 gzip(best)+base64 写 localStorage（`src/platform/wasm.rs:27-44`）；一个 8192 格世界存档序列化约 2–4 MB 压缩后更小[推断]。
- 编译器：`[profile.dev] opt-level = 1`（提升 debug 帧率）；`[profile.release] strip = true`；另设 `profiling` profile 保留符号。说明作者确实关注运行时性能调优。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档格式

`src/saveload.rs`：

- 目录布局：`<data_dir>/saves/<sub_dir>/<file>`（`src/platform/native.rs:44-58`）；`data_dir = dirs::data_dir()/gaia-maker`（`src/platform/native.rs:24-26`）；sub_dir 来自净化后的星球名，重名自动追加 ` (n)`（`src/saveload.rs:261-282`）；文件名 `000001.planet`（手动）或 `autosave000001.planet`（自动）（`src/saveload.rs:309-315`），扩展名 `.planet`。
- 文件结构（`SaveFile::to_bytes`，`src/saveload.rs:128-143`）：`u8 version长度 + version`、`u8 time长度 + "YYYY-MM-DD HH:MM:SS"`、`u8 name长度 + 星球名`、`u16 BE metadata长度 + msgpack(named) metadata`、随后是 `rmp_serde::to_vec(planet)` 的全量 `Planet`。native 侧整段再包一层 zstd；wasm 侧 gzip+base64 写入 localStorage 的 `saves/<dir>/<file>` 键（`src/platform/wasm.rs:27-61`）。
- 读档：`SaveFile::from_reader(reader, header_only)` 只读头部用于列表展示（`src/saveload.rs:145-188`、`read_save_sub_dir` `:201-259`）；完整加载 `rmp_serde::from_slice::<Planet>`（`:97`）。加载后 `ManagePlanet::Load` 重建 `Sim::new`（`src/manage_planet.rs:328-398`）。
- 版本迁移：**没有迁移逻辑**；`version` 仅被记录日志（`src/saveload.rs:91-96`）。字段级兼容靠 serde 的 `#[serde(default)]`/`unwrap_or_skip`（如 `State` 的滑条字段、`Civilization.civ_control`、`Animal.evo_exp`、`StartParams.height_map` 等）。若对已有字段改类型或删字段，旧档会解码失败并弹出 `ManagePlanetError::Decode`（`src/manage_planet.rs:333-343`）[归纳]。
- 自动存档：`conf.autosave_enabled` 且 `cycles % autosave_cycle_duration(1000) == 0` 时发 `ManagePlanet::Save{auto:true}`（`src/manage_planet.rs:227-232`）；每次保存后 `check_save_files_limit` 删除最旧的超出 5 个的自动/手动档（`src/saveload.rs:284-307`）；wasm 强制上限 1（`src/platform/wasm.rs:154-158`）。设置保存在 `<data_dir>/conf.toml`（`src/conf.rs:9, 31-41`）；`global.json` 记录最近存档（`src/manage_planet.rs:19-24, 96-138`）；成就解锁列表单独存于 `saves/achivements`（base64+rmp `Vec<u16>`，`src/achivement_save.rs:19-60`）。
- 确定性/回放：无回放、无输入日志。`Planet` 内不含 RNG 状态（`Sim.rng` 不存档，加载后由 `get_rng()` 新建，`src/planet/sim.rs:97`），因此同档读入后随机序列不同；并行段的每格 RNG 也依赖线程本地随机源。结论：**该游戏不保证跨读档/跨机器的确定性**，也不依赖它（单机）。

### 9.2 数据驱动与可扩展性

- 资源清单（`src/assets.rs:132-146`）：`planet.params.ron`、`biomes/list.biomes.ron`、`structures/list.structures.ron`、`start_planets/*.start_planet.ron`、`animals/*.animal.ron`、`tile_animations/*`、`src/ui/*`、`music/list.music.ron`、`list.credits.ron`、`text/{en,ja}/*.toml`。`bevy_common_assets` 的 `RonAssetPlugin` 按后缀注册多类资产（`src/assets.rs:29-39`），`bevy_asset_loader` 的 `AssetCollection` 一次加载并用 `LoadingState` 在加载完才切到 `MainMenu`。
- 动物示例（`assets/animals/rat.animal.ron`）：`size: medium, cost: 20, habitat: land, temp: (4,38), settlement_effect: 1.0, civ_prob: 0.40, color, evolve_from: [("lizard",1.5)]`；`growth_speed` 缺省 1.0（`src/planet/defs.rs:242-246`）。英文名/描述在 `assets/text/en/animals.toml`。
- 建筑/太空建筑（`list.structures.ron`、`planet.params.ron` `space_buildings`）：`power`（正为发电、负为耗电）、`cost`、`build_max`、`effect`（`BuildingEffect` 变体）、`control`（`always_enabled/increase_rate`）。
- 本地化：`t!` 宏 + `TRANSLATION_TEXTS: RwLock<HashMap<Lang, TranslationText>>`（`src/text_assets.rs:42-71, 138-150`），TOML 表按 `/` 拼 key，支持 `{$name}` 占位符（`:152-164`）。
- Mod：没有公开 Mod API/脚本沙箱。唯一可能的外部覆盖是 `asset_tar` feature（deb/itch 打包）时 `bevy_asset_tar` 的 `addon_directories: platform::addon_directory()` 指向 `<data_dir>/addons`（`src/main.rs:167-171`、`src/platform/native.rs:16-22`）——若同名资产可覆盖，则属于“资源替换式 Mod”；但该路径依赖外部 crate 行为，源码内未见文档或加载顺序保证，标为 `[推断，未验证]`。
### 9.3 存档兼容性、确定性与平台差异（精读补记）

- **版本与迁移**：`SaveFile.version = env!("CARGO_PKG_VERSION")`（`src/saveload.rs:14, 120`），读档仅在日志打印版本号（`src/saveload.rs:91-96`），没有按版本分支的迁移代码；格式兼容完全依赖 serde 的 `#[serde(default)]`/`#[serde(default = "...")]`/`unwrap_or_skip`。仓库内可见的默认标注包括 `State.forestation_speed/animal_evolution/civ_prob`（`src/planet/defs.rs:44-50`）、`Animal.evo_exp`（`:291-292`）、`Civilization.civ_control`（`:302-303`）、`StartParams.height_map/initial_buried_carbon`（`:614-617`）、`StartPlanet` 的多数新字段（`:1061-1083`）、`Stat.animals`（`src/planet/stat.rs:15-16`）、`SaveFileMetadata` 的两个字段（`src/saveload.rs:111-115`）。对“增字段”安全，对“改类型/删字段/改枚举判别值”不安全；自研若需长期兼容，应引入显式 schema 版本 + 迁移函数链 [归纳]。
- **存档粒度与重建策略**：`Planet` 除 `map/atmo/water/civs/events/stat/reports` 外还保存 `cycles` 与 `basics/state/res`，所以读档后无需任何重算即可继续（`src/planet/mod.rs:119-132`）；而 `Sim` 中包括 `domain`、`settlement_cr`、`working_buildings`、`civ_sum` 在内的派生状态全部丢弃，在 `src/manage_planet.rs:388` 调用 `Sim::new` 重建，此时 `working_buildings` 等为空、`atemp/vapor` 从 `Tile` 回填（`src/planet/sim.rs:79-130`）。注意 `Sim::new` 的 `working_buildings` 为空，直到下一次 `planet.update`/`advance` 的 `buildings::update` 才补齐；读档后到第一周期之间若立刻绘制“电力/材料”指示器，会显示 0，直到 `SwitchPlanet` 分支先调用 `planet.update`（`src/manage_planet.rs:182-185`）——这正是该分支存在的原因。
- **平台差异**：`platform/native.rs` 用 `zstd::stream::write::Encoder::new(..., 3)` 压缩整份 `SaveFile`（`src/platform/native.rs:51-57`），`platform/wasm.rs` 改为 `base64 → flate2::Compression::best` 后写入 `localStorage` 的 `saves/<dir>/<file>` 键（`src/platform/wasm.rs:27-44`），并强制 `autosave_max_files = manual_max_files = 1`（`src/platform/wasm.rs:154-158`）规避 localStorage 配额；`save_sub_dirs` 在 wasm 无法读目录 mtime，一律返回 `SavedTime::now()`（`src/platform/wasm.rs:117-122`），故存档列表排序在浏览器端不可靠。`SAVE_DIRS_LIMIT` 在 native=false、wasm=true（`src/platform/native.rs:10`、`src/platform/wasm.rs:5`）但源码中未检索到消费点，属于预留常量 [归纳]。
- **确定性清单**：非确定性来源有 4 处——① `Sim.rng` 不存档且由 `thread_rng` 派生（`src/planet/sim.rs:97`、`src/planet/misc.rs:155-158`）；② 并行群系转移闭包内每格重建 RNG（`src/planet/biome.rs:195-197`）；③ 建图噪声用 `rand::random()` 作 Perlin 种子且未保存种子（`src/planet/map_generator.rs:21`）；④ 模拟推进由 `Time<Real>` 墙钟门控（`src/manage_planet.rs:187-217`）。因此存档不能字节级复现同一未来，也没有回放/校验和；单机体验无碍，但做“种子分享/竞速/同步”必须替换这 4 处。


## 10. 表现层与交互

### 10.1 渲染与模拟解耦

- 模拟只输出 `Planet` 数据；渲染不持有自己的状态副本，除 `LayeredTexMap`、`AnimatedTexture` 组件、`Local<Vec<Entity>>` 外。`UpdateDraw` 是唯一同步信号：它由模拟节流（7/15/30 Hz）或用户操作触发；`reset_update_draw` 在每帧 Draw 之后清除。因此**模拟速率与渲染帧率相互独立**，低配机可降刷新率保模拟。
- 相机：`Camera2d` + `OrthographicProjection`，4 档缩放（scale 1.5/1.0/0.75/0.5，对应 `camera_scale_num -1..2`，`src/screen.rs:243-252`）；横向世界坐标按地图宽度环绕（`centering` 对 `cpos.x` 取模，`:260-267`），纵向 clamp；`adjust_camera_pos` 在 scale=1.0 时对奇数/偶数窗口做半像素对齐防糊（`src/screen.rs:569-585`）。鼠标中键居中、滚轮缩放、右键取消工具、方向键/WASD 平移。
- 悬停：`update_hover_tile` 按相机反算格坐标并横向环绕，贴 `tile-cursor.png` 精灵；选中的工具（除 Normal）会在悬停格叠加 `tile-colored.png` 色块（`src/screen.rs:371-394`）。UI 遮挡判定依赖 `OccupiedScreenSpace`（egui 窗口矩形 + 顶/底/左右占位，`src/screen.rs:397-455`），`toolbar` 每帧先 `reset()` 再登记。
- 叠加层（`overlay.rs`）：6 种标量场（Height、AirTemperature、Rainfall、Fertility、Biomass、BuriedCarbon）；`prepare_color_materials` 启动时预生成 3 组 64 级颜色材质句柄（白-黄-红半透明 α=0.4；棕-白高度；蓝-深蓝深度）；`get` 按格值分段映射到索引（如温度 263.15 K 起每 50/64 K 一档；降雨每 40 mm 一档；生物量 12 kg/m² 满档；埋碳以能量阈值为中点做对数式映射，`src/overlay.rs:39-106`）；`spawn_overlay_meshes` 为可见格建 `Mesh2d` 矩形（z=800），叠加层激活时地图精灵切到“单色变体”（图集行偏移，`src/draw.rs:170, 192, 241, 273`）以保证可读性。这套“全图单色 + 半透明热力叠加”比逐格重绘贴图省得多。
- 小地图（`src/ui/map.rs`）：`MapLayer` 10 项（6 叠加层 + Cities/Civilizations/Structures）；`map_img` 以 3 倍采样生成 egui 纹理（NEAREST 放大）；图标按钮切换层、点击/拖动发 `Centering` 跳转；`Legend` 显示色标。

### 10.2 UI 结构（bevy_egui 0.33）

`UiPlugin`（`src/ui/mod.rs:108-166`）注册 `EguiPlugin`，在 `OnExit(AssetLoading)` 时设置字体（M+ 2 SemiBold，经 `GzPlugin` 从 `.otf.gz` 解压，`src/ui/mod.rs:173-199`）、把 Bevy 图像转成 egui 纹理句柄（`:244-332`）、设置深色主题与配色（`:201-242`）。`WindowsOpenState` 集中管理 12 个布尔窗口开合 + `dialogs: Vec<Dialog>` + `error_popup`（`:47-83`），并用前后帧比较播放开关窗音效（`:343-369`）。

主要面板：`toolbar`（菜单：Game[保存/读取/偏好/主菜单/退出]、Build[拆除 + 6 设施]、Action[6 种 TileEvent + 文明化]、Layers[动物/城市/城市图标/建筑显示开关]；速度四键；周期数；右侧电力/材料/基因点指示器与星球名，`src/ui/toolbar.rs:19-424`）；左侧 `indicators`、`tools_expander`；`space_buildings`（太空建筑滑条/数量/控制）、`animals`（物种图鉴与投放）、`control`（Planet/Civilization 两组滑条：森林化速度、动物演化、文明概率；文明的 pop_growth/tech_development/aggressiveness/各能源权重，`src/ui/control.rs`）；`map`、`stat`（Planet/Atmosphere/Civilization/History 四页，历史用 `egui_plot` 画曲线，`src/ui/stat.rs:15-20`）、`reports`、`help`（带悬浮提示的规则说明）、`saveload`（存档/读档列表）、`achivements`、`preferences`、`debug_tools`（仅 `Alt+F12`）。音效通过名称字符串查表播放（`audio.rs` 的 `SoundEffectPlayer`），如 “build”“demolish”“civilize”“fire”“spawn-animal” 等。

### 10.3 交互状态机与输入流

`CursorMode`（`src/screen.rs:33-45`）是唯一“工具选择”状态；`toolbar`/`tools_expander` 只写它，`action.rs` 只读它并在左键按下/拖动时执行。左键在 UI 内不触发地图操作，右键/空白左键复位为 Normal。拖动（`_drag=true`）时每跨一格发一次 `CursorAction`，但 `EditBiome` 专门在左键 `just_pressed` 时不复位工具（`src/screen.rs:167-171`），方便连续刷群系，其余工具单击后仍保持工具模式（除非右键）。`Conflict`：`CursorMode::ChangeHeight(f32)` 的 `f32` 用于地形抬升/下降；`PlaceSettlement` 是调试功能。

### 10.4 其余 UI 面板与细节（补读）

- **新星球/自定义星球**：`new_planet` 窗口列出 `params.start_planets`（跳过 `TUTORIAL_PLANET`，`src/ui/new_planet.rs:79-103`），选中后显示 `habitability` 色标（Ideal 蓝、Adequate 绿、Poor 黄、Hostile 红，`:208-227`）。自定义模式仅暴露 5 个滑条：`solar_constant`（500..2000）、`difference_in_elevation`（1000..15000）、`water/nitrogen/carbon_dioxide` 百分比（`src/ui/new_planet.rs:232-297`，范围来自 `assets/planet.params.ron` `custom_planet`）。提交时 `start()`（`src/ui/new_planet.rs:169-198`）把氮/碳按 `custom_planet.*.max × 百分比/100` 换算成 atm、水按 `water_volume.max × 百分比/100`，其余字段用 `default_start_params`（因此继承 128×64 地图、150 周期预热和初始太空建筑），然后发 `ManagePlanet::New`。玩家手动输入星球名上限 30 字符，并在获得焦点时打开 IME（`:123-131`）。
- **动物图鉴**：`animals_window`（`src/ui/animals.rs:15-72`）按 ID 排序展示每个物种的大小/基因点成本/栖息地/可适温度区间（RON 中为 Kelvin，UI 减 273.15 显示 °C，`:121-127`）/文明概率，底部“spawn”按钮把 `CursorMode` 设为 `SpawnAnimal(id)`（`:136-140`）。文件前部的 `State{ civ_default_name, civ_name }` 字段在 `select_panel` 中被赋值（`:163-166`）却未在渲染中使用，是重构遗留（见 §12）。
- **太空建筑面板**：`space_buildings_window`（`src/ui/space_buildings.rs:16-79`）遍历 `SpaceBuildingKind::iter()`，每项渲染 `BuildingImage`（按背景贴图 + 重复建筑图标画出存量，`:198-274`）。`buildng_row`（`:81-188`）先汇总不可建造原因 `Limit`（`build_max <= n`）或 `Cost`（`planet.buildable(attrs)` 失败），据此禁用 “+1/+5” 并给出悬浮提示；点击后直接 `planet.build_space_building(kind, sim, params)`（`src/planet/action.rs:42-64`，扣材料、`n+=1`、首次建造时把 `IncreaseRate` 控制值初始化为 0、调用 `update`）。减建按钮“-1/-5”只在 `attrs.power < 0.0` 时显示（`:156-171`），因此正发电建筑（聚变堆 +30、戴森群 +1000）在 UI 上无法减少，只能靠存档/调试手段 [归纳]。若 `BuildingControl::IncreaseRate`，底部直接绑定 `planet.space_building_mut(kind).control` 的 `-100..=100` 滑条（`:175-187`）。
- **控制面板**：`control_window`（`src/ui/control.rs:24-88`）分 `Planet`/`Civilization` 两页。Planet 页的四个滑条都带前置门槛：轨道镜滑条仅在 `building.n > 0` 时可调（`:105-119`）；“森林化速度”需已建 ≥1 座施肥厂（`Requirement::StructureBuilt{kind: FertilizationPlant, n: 1}` 检查，`:128-144`）；“动物演化”“文明概率”分别 0..=200（`:152-170`）。Civilization 页用 `ComboBox` 选文明，提供 `pop_growth/tech_development/aggressiveness`（0..=200）与 6 种能源权重（0..=100）（`:190-296`），并复用 `HelpItem::EnergySources` 悬浮说明。所有滑条只做 `changed()` 音效，不调用 `update`（控制值在下一模拟周期生效）。
- **小地图与图例**：`map_img`（`src/ui/map.rs:240-326`）以 `m=3` 对每格采样生成 `w×m × h×m` 的 `egui::ColorImage`（y 轴翻转：`h-1-coords.1/m`），Biome 层用群系颜色，6 个叠加层复用 `ColorMaterials::get_rgb`，Cities 层用 `CITY_COLORS[age]`，Civilizations 层直接读 `sim.domain` 的 `AnimalId` 再查 `params.animals[id].color`，Structures 层用 `STRUCTURE_COLORS`；`map_ui` 用双色描边（黑/白）画当前视口矩形，并支持横向环绕副本以及左侧边栏遮挡修正（`:206-235`）。`Legend`（`:328-380`）把 `ColorMaterials::color_list()` 的两条 64 级渐变烘焙成 8 px 高的 egui 纹理。
- **教程状态机**：`TutorialState { current: TutorialStep, checklist: Vec<(ChecklistItem, bool)> }`（`src/tutorial.rs:14-17`）随存档元数据保存（`SaveFileMetadata.tutorial_state`，`src/saveload.rs:109-115`）。`TutorialStep::ORDER` 定义 17 个线性步骤（`src/tutorial.rs:130-148`）；`update_tutorial` 在 `Running` 状态每帧、于 `UiWindowsSystemSet` 之前运行（`src/manage_planet.rs:87-92`）：先重置 `CIVILIZEABLE=true`，若教程处于 Start/Power/Fertilize/BuildOxygen/WaitOxygen/Carbon/Animal 阶段则置 false 以禁止自动文明化（`src/tutorial.rs:63-90`）；每一步的检查项都通过 `Requirement` 枚举（如建 5 座聚变堆、O₂ 分压 >0.12、50 格森林、30 格有动物、人口滑条 150..=200，`src/tutorial.rs:195-252`）。这使 `Requirement` 同时服务成就、教程与 UI 门槛三处（`src/planet/requirement.rs:5-35`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

1. **“气候=标量场+查表函数”的大型可调参数文件** — 为什么：不需要重建 GCM 就能得到温度/降雨/肥力/生物量的可信联动，数值迭代成本低。落地要点：定 `Tile` 字段量纲（K、mm/yr、kg/m²、%），所有响应函数用 `table: Vec<(f32,f32)>` + 线性插值；把表放进 RON/JSON 支持热调与重载。来源：`src/planet/heat_transfer.rs:48-102, 183-192`；`src/planet/biome.rs:43-110`；`assets/planet.params.ron`。适配代价：中（要先定好量纲与边界，否则物理会飘）。
2. **双缓冲 SoA 工作区做扩散迭代** — 为什么：并行安全、无锁、便于连续 `swap` 迭代 N 次提高显式格式稳定性。落地要点：持久世界 AoS（`Tile`）用于事件/零散逻辑，瞬态场 `Sim` 拆 `Array2d<f32>`；`par_iter_mut` 只写新缓冲、读旧缓冲；`n_loop` 迭代 4–6 次。来源：`src/planet/sim.rs:11-76`、`src/planet/heat_transfer.rs:53-102`、`src/planet/water.rs:74-112`。适配代价：低–中（若不用 Rust/Bevy，可用 job 系统 + 双缓冲数组）。
3. **用查表“阈值+优先级+平均转移时间”实现群系迟滞相变** — 为什么：比硬编码 if-else 可扩展、可调；避免气候抖动导致群系每帧跳变。落地要点：每群系 `requirements{temp,rainfall,fertility,biomass}`、`priority`、`mean_transition_time`；每 tick 满足则 `1/mean_time` 概率迁移；灾害事件可强制瞬时迁移。来源：`src/planet/biome.rs:194-282`、`assets/biomes/list.biomes.ron`。适配代价：低。
4. **单格有限槽位 + 事件 SmallVec 的轻量实体模型** — 为什么：对“ Planetary scale”宏观模拟，成千上万个体逐格对象既贵又无必要；槽位模型天然 O(N) 扫描、存档极小。落地要点：`Tile { structure: Option<..>, animals: [Option<..>; K], events: SmallVec<[..;4]> }`；移动即搬运值；事件按 `kind()` 去重；离开宿主自动清理从属事件。来源：`src/planet/mod.rs:54-74`、`src/planet/tile_event.rs:4-59`。适配代价：低（但若要做“个体可见”的 WorldBox 需另加代理层）。
5. **能源—生态闭环作为文明子系统骨架** — 为什么：用 6 种能源×6 个时代的查表矩阵，就能产生“工业化→化石燃料→CO₂→变暖→生物量下降→饥荒/衰败”的涌现叙事，而无需写剧本。落地要点：`demand = pop × demand_per_pop[age]`；供给按本地/邻格/文明份额/核能比例汇总；按效率降序贪心分配并求加权效率；生态冲击系数→生物量消耗；化石能耗→埋碳消耗+CO₂ 释放。来源：`src/planet/civ_energy.rs:114-303`、`assets/planet.params.ron:240-310`。适配代价：中。
6. **事件/工具全部经统一入口 + 成本检查 + 立即 `update()`** — 为什么：上帝模拟的关键手感是“点了立刻变”，同时防资源穿越。落地要点：`CursorMode` 状态机 + `CursorAction` 事件；`planet.action(...)` 内先校验成本再改世界并调用不推进周期的 `update`（重算派生资源与建筑计数）；结果置脏标记触发重绘。来源：`src/action.rs:32-200`、`src/planet/action.rs:21-103`、`src/manage_planet.rs:160-245`。适配代价：低。

### Should

7. **“预热（spin-up）世界再交给玩家”** — 用 150 周期把噪声地形、海平面、气候、群系跑到自洽，避免初始瞬态；实现：`Planet::new` 内循环 `advance` 后重置 `cycles`/资源/历史。来源：`src/planet/new.rs:81-117`。代价：开局需几秒计算，可显示加载进度或异步。
8. **全局 `Resources{power, used_power, material, gene_point}` + 每周期差分结算** — 统一“电力不是库存而是功率余量”，建造前用 `surplus_power < -power` 校验，避免“电力银行”带来的数值问题。来源：`src/planet/resources.rs:7-66`、`src/planet/action.rs:4-12`。
9. **把“成活条件”编码为梯形隶属函数而非布尔阈值** — 动物/定居点对温度与 O₂ 的适宜度使用 5 °C 斜坡的梯形函数，使分布边缘平滑、无悬崖效应；`range_to_livability_trapezoid` 可直接移植。来源：`src/planet/misc.rs:52-78`、`src/planet/animal.rs:189-210`。
10. **文明“控制滑条”统一经一个公式作用** — `apply_control_value(base, ratio, 0..200)`：`value*(1-ratio)+value*ratio*(control/100)`，让同一变量的一部分是自然过程、一部分可被玩家放大/缩小；玩家 UI 用滑条即可影响森林化、演化、文明概率、人口、科技、侵略性、能源偏好。来源：`src/planet/misc.rs:105-109`、`src/planet/defs.rs:306-323`。代价：低。
11. **有上限的分频调度表** — 把所有“每 N 周期”集中列出并文档化，避免在系统内部层层嵌套 `if cycle % n` 导致顺序耦合不清；Gaia Maker 用散落的 `%` 常量实现，迁移时应做成 `enum Tick {EveryCycle, N(u64), Offset{..}}` 的调度表[归纳]。
12. **3×3 角块拼贴 + 绘制层级 z 的 2D 地形渲染** — 无外部自动拼贴工具时，用每格 4 个角片（按四邻同类连通性取 5 种角型）和群系 z 决定覆盖顺序即可实现平滑地形过渡与“森林覆盖草地”等层级。来源：`src/draw.rs:109-220, 532-544`、`assets/biomes/list.biomes.ron` 的 `z`。代价：美术资产要按 6×8 图集出图。
13. **“模拟刷新率”与“渲染帧率”解耦并暴露为画质选项** — 模拟推进与 `UpdateDraw` 刷新各自按真实时间节流（Low/Med/High → 7/15/30 Hz）；低配可只降渲染不降模拟。来源：`src/manage_planet.rs:235-243`、`src/conf.rs:68`。
14. **内存中的历史环形缓冲 + 持久报告** — `VecDeque<Record>` 每 100 周期采样温度/降水/生物量/埋碳/气体分压/各文明人口，供图表与成就条件回查（如“3000 周期前生物量>50万、人口>1000 而如今灭绝”的成就）。来源：`src/planet/stat.rs:7-97`、`src/planet/achivement.rs:165-175`。

### Nice

15. **格内“最大值”争夺（只看局部最大生物量格供定居点消费）** 与“5×5 拥挤度核” — 用极小成本近似资源分配与邻接压力（`src/planet/biome.rs:334-362`、`src/planet/misc.rs:81-103`），可作为轻量人口密度/挤压模型。
16. **状态切换的 3 张权重表（正常/生物量下降/坏事件后）** — 把“何时变 Stable/Declining/Deserted”做成马尔可夫转移矩阵权重，便于策划调参；注意去除本例中的 `OnceLock` 实现 Bug（见 §12）。
17. **Carbon accounting 三行代码**：`remove_carbon / release_carbon` 的化学计量 + 埋藏比例表，可让“植树造林”既有热力学后果又有地质封存后果，且一行公式就能耦合到玩家操作（施肥、碳捕获器）。
18. **成就条件 DSL 化（`Requirement` 枚举）** — `StructureBuilt/SpaceBuildingBuilt/BiomeTiles/PartialPressureHigherThan/AnimalTiles/Settlements/CivPopGrowthAdjust/OrbitalMirrorAdjust` 直接可复用于任务系统（`src/planet/requirement.rs:5-35`），把“成就/教程检查项”独立成可序列化的数据。
19. **HUD 遮挡区域回传 `OccupiedScreenSpace`** — egui 每个窗口上报矩形，地图输入计算统一 `check()` 判断鼠标是否在 UI 上；同时用于相机居中偏移计算，避免地图中心被侧栏遮挡。来源：`src/screen.rs:397-455`、`src/ui/toolbar.rs:36-68`。

## 12. 避坑、失败教训与未竟之处

1. **Bevy 的 `FixedUpdate` 不保证固定步长**：`update` 注册在 `FixedUpdate` 却用 `Time<Real>` 与 `Duration` 门控；若帧率低或 `FixedUpdate` 补帧一次跑多步，可能在一帧内多次判断同一 `now`（第二、三次条件仍可能成立）导致推进不均匀[归纳]。自研时应明确：模拟步长用 `Time<Fixed>` 累加、渲染节流单列。
2. **`OnceLock` 复用导致状态转移表写错**：`src/planet/civ.rs:176-197` 两个变量 `change_weight` 与 `change_weight_decrease` 都调用同一个 `static CHANGE_WEIGHT.get_or_init(...)`，第二个初始化永不执行；并且 `let table = if biomass_decrease { change_weight } else { change_weight_decrease }` 的选表方向与命名相反（进入该函数本就要求 `biomass_decrease` 为真），因此 `settlement_state_change_weight_table_decrease` 实际成为死配置。**不要照抄**这种同一 static 多处 `get_or_init` 的写法。
3. **`ConstantDist::sample` 范围写错**：`rng.random_range((self.mean - self.d)..=(self.mean - self.d))`（`src/planet/misc.rs:118-121`）上下界相同，本意应为 `mean + d`；当前火灾熄灭阈值恒为 `mean - d`（0.25×生物量），随机性失效。
4. **核爆释放碳的缺失因子**：`src/planet/tile_event.rs:162-167` 先算了 `burned_biomass = biomass * 0.04`，但随后 `let burned_biomass = sim.biomass_density_to_mass();` 覆盖为“每格 1 kg/m² 对应的 Mt 数”，实际 release 与燃烧量无关。`release_carbon` 只接受总量（Mt），应写 `burned_biomass * density_to_mass`。
5. **参数表与结构体漂移**：`assets/planet.params.ron` 中存在 `aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table` 等 `SimParams` 中不存在的字段，serde 默认忽略未知字段所以不报错，但改配置的人会以为它生效；代码里 `aerosol_equilibrium_target` 实际是 `const`（`src/planet/atmo.rs:26`）。应启用 `#[serde(deny_unknown_fields)]` 或做配置校验。
6. **`Cost::Power` 的 `consume` 是 `todo!()`**（`src/planet/resources.rs:48`）：目前所有工具只检查不 `consume(Power)`，一旦未来使用会 panic；`enough_to_consume` 用 `surplus_power() > value`（严格大于）与 `buildable` 的 `<-power` 判断不一致（`src/planet/resources.rs:62` vs `src/planet/action.rs:5`），边界电量可能出现“显示够但建不了”。
7. **随机性不可复现**：`Sim.rng` 不存档、`get_rng()` 每次从 `thread_rng()` 派生（`src/planet/misc.rs:155-158`），并行闭包内每格重建 RNG（`src/planet/biome.rs:196`）；没有种子/回放。若要做确定性多人或回放需从一开始设计单一 `StdRng::seed_from_u64` + 按格确定性哈希/事件归属 RNG。
8. **单一大函数与扫描开销**：`sim_civs`、`tile_event::advance`、`sim_animal` 都是“每周期全图扫描所有格子 × 3 尺寸 / 所有格子查 `tile_events.is_empty()`”，没有活跃格列表或空间分区；在 8192 格下无碍，但实体数/地图尺寸×10 时会成为瓶颈。自研应维护 dirty/active tile 集合（如按 `TileEvents` 非空、定居点索引、动物索引）。
9. **`tech_exp` 中的 `unwrap` 依赖调用顺序**：`src/planet/civ.rs:270` `planet.civs.get_mut(&settlement.id).unwrap()` 假设任何有定居点的文明必在 `civs` 中；`civs` 只在同函数末尾按汇总移除，目前成立但脆弱（如手动删定居点或读档不一致时会 panic）。同样 `src/planet/civ_energy.rs:127` 对 `planet.civs.get(&animal_id)` 用 `Option` 处理更稳健。
10. **`heat_transfer` 用 `NaN` 作海水温度哨兵**：非海格 `sea_temp = NaN`（`src/planet/heat_transfer.rs:141`），但 `Tile` 被 `PartialEq` 比较、UI/调试减法可能传播 NaN；且 `sim.stemp` 在扩散前已拷贝了 NaN，仅靠 `sea_heat_cap == 0.0` 恰好跳过。用 `Option<f32>` 或 `is_sea` 明确判断更安全。
11. **文档/宣传与实现差距**：README 的“Simulation of the entire planet based on real physics and geology”应视为量纲级近似（见 §3.1）；“Plagues and wars”中自动瘟疫入口为空（`src/planet/plague.rs:36`），“Animal breeding and habitat expansion”实为种群扩散；“Civilizations' evolution”仅 6 个时代单一线性阈值。**不要把这些宣传语作为设计依据**。
12. **未公开的调试工具混在正常枚举中**：`CursorMode` 含 `EditBiome/ChangeHeight/PlaceSettlement/CauseEvent`，主工具栏从不暴露，只由 `debug_tools` 窗口触发，但 `action.rs` 对它们无成本检查——这意味着任意 UI 代码若误设这些模式可绕过经济系统直接造神；自研应把“作弊/调试路径”与正式工具路径在类型层分开（如 `DebugAction` 独立事件）。
13. **报告过期清理**：`monitor` 每 100 周期才 `remove_outdated`，`report_lifespan=10000` 周期，报告 BTreeMap 长期增长缓慢；可接受但应知晓。
14. **无测试**：17.5k 行无任何单元/集成测试；CI 的 `cargo test` 只验证可编译。复用时则必须在纯函数层（`linear_interpolation`、碳化学计量、群系判定、能源分配）补单测。

15. **只读资源却无门槛的调试工具模式**：`CursorMode::EditBiome/ChangeHeight/PlaceSettlement/CauseEvent` 在 `src/action.rs:110-143` 直接改世界且不做成本/科技检查，仅靠 `ui/debug_tools.rs`（`Alt+F12`）与主工具栏不暴露来限制；`PlanetDebug` trait 中的 `delete_civilization/delete_animals/height_map_as_string`（`src/planet/debug.rs:116-118,155-181`）更是无 UI 入口。自研时应将作弊接口放在独立类型或 feature 门后。
16. **UI 面板的直接 `ResMut` 写与状态残留**：`src/ui/animals.rs:11-12` 的 `civ_default_name/civ_name` 只在 `select_panel` 赋值、渲染时未用；`src/ui/space_buildings.rs:156-171` 只对耗电建筑给减建按钮；`src/ui/animals.rs:171-173` 直接 `ids[0]`（若未来 `params.animals` 为空会 panic）。这些不影响核心模拟，但说明 UI 层缺少一致性测试。
17. **硬编码与配置化的边界不一致**：`tech_exp` 降代条件把 `-100.0` 写死在代码里（`src/planet/civ.rs:307`），而升代阈值来自 RON；`src/planet/civ.rs:185-192` 的 `OnceLock` 静态缓存还意味着修改 `Params` 中的权重表在首次调用后不会生效（若做运行时改参/Mod 必须规避）。
18. **`exec_combat` 的“是否结束”判定**：`src/planet/war.rs:494-501` 返回 `(d_defence, d_defence <= 0.0 || d_offence <= 0.0)`，而 `d_defence/d_offence` 是扣血前按对方强度算出的伤害，不是扣血后的剩余强度；当伤害恰好小于当前强度时，单位可能先变为负值但仍要到下一周期才判定结束（`src/planet/tile_event.rs:139-157` 每周期结算一次），属于轻微延迟而非致命错误 [归纳]。
19. **`definitions` 与文案的缺口**：`SettlementKind` 的 `Aquatic/Shelter`（`src/planet/defs.rs:372-379`）未在模拟中赋值；`src/planet/plague.rs:36` `cause_plague_random` 为空；`BuildingEffect` 的 `RemoveAtmo` RON 中 `efficiency_table` 以 `(0,0),(0.1,1),(500,1)` 控制高气压效率。若后续要“海洋文明/避难所”，`SettlementKind` 与 `water.rs`/`civ.rs` 的栖息地判定需要同步扩展。
20. **帮助面板的 `todo!()` 分支**：`src/ui/help.rs:217-230` 在渲染 `HelpItem::TileEvents(kind)` 的成本时匹配 `params.event.tile_event_costs[kind]` → `Cost`，仅处理 `Material` 与 `GenePoint`，其他分支 `_ => todo!()`（`src/ui/help.rs:229`）。触发条件：若在 `assets/planet.params.ron` 的 `tile_event_costs` 中给任何 `TileEventKind` 配置 `Power(f32,u32)` 成本（`Cost` 枚举见 `src/planet/defs.rs:1018-1024`），玩家悬停该事件帮助或工具时即 panic。自研应把 `Cost` 展示做成穷尽 `match` 并返回占位文案。
21. **注释/命名与行为的偏差**：`Planet::update` 注释称“after user action without advance the cycle”（`src/planet/mod.rs:153`），但它会调用 `buildings::update`（`src/planet/buildings.rs:29-60`），在每次鼠标拖动 `EditBiome/ChangeHeight` 时都全图扫描统计 `working_buildings`（`src/planet/buildings.rs:134-155`）；小图无感，大地图连续拖动时是 O(N) 每格成本。类似地 `src/planet/war.rs:5` 的 `SETTLEMENT_STR_SUPPLY_INTERVAL_CYCLES=3` 与 `src/planet/exodus.rs:5` 的 4 都是硬编码常量而非参数（对比 `animal_sim_interval` 等却在 RON 中），暴露出分频策略未统一。**不要照抄**这种“一半参数化、一半硬编码”的调度常量。


## 13. 关键源码导读路径

1. `src/main.rs:53-114` — `main()` 插件组装、`AssetPlugin` 的 `asset_tar`/`deb` 分支、命令行 `--num_threads`。
2. `src/main.rs:116-138` — `GameState`、`GameSpeed`、`GameSystemSet` 三个全局状态/调度定义。
3. `src/manage_planet.rs:160-245` — `update()`：模拟节流（Slow/Medium/Fast 自适应 `delay_counter`）、自动存档、刷新帧率与 `UpdateDraw`。
4. `src/manage_planet.rs:253-399` — `manage_planet()`：New/Save/Load/Delete 事件处理、加载后重建 `Sim`（`:388`）。
5. `src/planet/mod.rs:54-74` — `Tile` 结构体（量纲注释齐全），`Planet`（`:118-132`）、`Planet::advance`（`:135-151`）与 `update`（`:154-167`）。
6. `src/planet/sim.rs:11-76` — `Sim` 工作区字段；`:198-240` 演化概率表 `AnimalEvolutionTable`。
7. `src/planet/heat_transfer.rs:48-102` — 大气能量平衡 6 次迭代（辐射+温室+邻格扩散+加热器）；`:183-192` 温室合成；`:209-222` 初始温度。
8. `src/planet/water.rs:38-66` — 海平面二分；`:68-129` 水汽扩散与降雨/湿度；`:131-162` 融雪与冰储量。
9. `src/planet/biome.rs:43-186` — 肥力→生物量→碳埋藏的三段式；`:194-265` 群系迟滞相变。
10. `src/planet/animal.rs:44-187` — 单格动物生命周期（生长/分裂/进化/文明化/拥挤死/游走）；`:212-235` 承载力。
11. `src/planet/civ.rs:15-146` — 文明每周期主循环；`:148-203` 状态迁移（含 §12 的 `OnceLock` Bug）；`:267-312` 科技与时代；`:314-324` 随机事件轮盘。
12. `src/planet/civ_energy.rs:114-284` — 能源需求/供给/高效档/效率汇总/生态冲击；`:286-303` 化石燃料碳释放。
13. `src/planet/tile_event.rs:41-183` — 逐格事件推进（火/黑尘/气溶胶/太阳射线/战争/核爆）；`:227-337` 载具航行与殖民。
14. `src/planet/war.rs:120-241, 350-512` — 战争进度、兵力补给、部队移动与战斗公式。
15. `src/planet/new.rs:6-119` — 新星球生成与 150 周期预热；`src/planet/map_generator.rs:16-38` 球面噪声高度图。
16. `src/planet/defs.rs:630-882` — `SimParams` 全部可调参数及量纲注释（配合 `assets/planet.params.ron` 阅读）。
17. `src/draw.rs:109-220, 317-459, 511-530` — 分层地形拼块、动物/事件动画、2 Hz 动画计数；`:461-509` 叠加层网格。
18. `src/saveload.rs:57-189` — `SaveFile` 头部与 rmp 载荷的读写；`src/platform/native.rs:44-72` zstd 封装。
19. `src/assets.rs:27-61, 182-411` — 资产加载插件、`Params` 运行时拼装与图集布局生成。
20. `src/action.rs:32-200` — `CursorAction` 分发与资源成本检查；`src/screen.rs:33-45` `CursorMode` 定义。
21. `src/ui/map.rs:54-174` — 小地图窗口与 60 帧节流；`src/ui/control.rs:1-120` 文明滑条面板。
22. `src/planet/misc.rs:4-109` — 线性插值、二分、梯形隶属函数、拥挤度核、控制滑条公式（以及 `ConstantDist` 的 Bug 处 `:118-121`）。
23. `src/tutorial.rs:63-90, 130-148, 195-252` — 教程状态机、`CIVILIZEABLE` 开关、`Requirement` 驱动的检查清单。
24. `src/ui/control.rs:90-297` — 星球/文明滑条面板：轨道镜、森林化速度（需施肥厂）、演化/文明概率、文明控制与能源权重。
25. `src/ui/new_planet.rs:169-198, 232-297` — 自定义星球参数换算与 `ManagePlanet::New` 发送。
26. `src/ui/space_buildings.rs:81-188` — 太空建筑构建行：上限/成本禁用、+1/+5/-1/-5、`IncreaseRate` 滑条。
27. `src/ui/map.rs:240-326` — `map_img` 10 种小地图图层的逐像素配色实现。
28. `src/planet/defs.rs:140-154, 480-517, 1018-1024` — `Structure`/`BuildingEffect`/`Cost` 三个可扩展枚举的完整变体。

## 14. 局限与未验证项

- **未读/略读文件**：`src/planet/*` 的 28 个模块、`src/manage_planet.rs`、`src/saveload.rs`、`src/draw.rs`、`src/screen.rs`、`src/overlay.rs`、`src/assets.rs`、`src/action.rs`、`src/conf.rs`、`src/text_assets.rs`、`src/tutorial.rs`、`src/platform/{native,wasm}.rs` 已逐行精读；`src/ui/` 中 `mod.rs`、`toolbar.rs`、`map.rs`、`control.rs`、`new_planet.rs`、`animals.rs`、`space_buildings.rs` 已精读，其余 `main_menu.rs`、`saveload.rs`、`stat.rs` 后半（图表绘制细节）、`help.rs`、`debug_tools.rs`、`reports.rs`、`achivements.rs`、`preferences.rs`、`dialogs.rs`、`indicators.rs`、`tools_expander.rs`、`hover_tile_tooltip.rs`（前 60 行已读）、`ui/tutorial.rs` 仅做符号级浏览；`src/audio.rs`、`src/title_screen.rs`、`src/image_assets.rs`、`src/gz.rs`、`src/ui/misc.rs` 未逐行阅读，不影响核心模拟结论。
- **外部依赖源码不可见**：`tile-geom`（作者自研 git 依赖，未固定 rev）提供的 `Array2d`、`Coords`、`CyclicMode::X`、`RectIter`、`SpiralIter`、`Shape::Circle`、`Direction::EIGHT_DIRS`、`CHEBYSHEV_DISTANCE_1/2_COORDS`、`CDistRangeIter` 的内部实现未读；关于其索引/内存布局、环绕语义的描述基于调用方式推断 [推断]。`bevy_asset_tar` 的 `addon_directories` 覆盖机制同理 [推断，未验证]。
- **精度说明**：报告内所有性能与内存估算（如单周期耗时、常驻内存 2–2.5 MB、存档压缩体积）为基于代码结构的推断，未运行构建/基准验证；未运行游戏，因此 GUI 布局与手感描述来自代码。
- **数值平衡**：文中引用的参数值均来自 `assets/planet.params.ron`、`assets/biomes/list.biomes.ron`、`assets/structures/list.structures.ron`、`assets/animals/*.ron`、`assets/start_planets/*.ron`，未做公式量纲完整性核验（例如部分经验系数与真实物理常数混用，存在“游戏化缩放”）。
- **未验证项**：教程状态机（`tutorial.rs` 的 `TutorialState` 检查清单与 `CIVILIZEABLE` 开关）仅确认了 `CIVILIZEABLE` 在 `OnEnter(Running)` 被设置；`.github/workflows/ci.yml` 声称运行 `cargo test` 但无测试；`assets/text/en|ja` 的文本条数未统计；`Cargo.lock` 中 `tile-geom` 的实际 revision 未核对。
- **仓库历史局限**：仅一个 squash 提交，无法通过 `git log` 分析设计演进、废弃方案或已知问题；仓库无 `docs/`、无 `CHANGELOG`（`Cargo.toml:1-5` 仅有包元数据）。
- **具体未验证锚点**：① `src/ui/stat.rs:15-20` 定义的 `Panel { Planet, Atmosphere, Civilization, History }` 中 `egui_plot` 曲线绘制细节（约 `src/ui/stat.rs:80-400`）只确认了依赖与入口，未逐行核对每张图的取样逻辑；② `src/ui/help.rs:229` 的 `todo!()` 已定位触发条件（`Cost::Power`）但未检查全部 `HelpItem` 变体的 `t!("help", self)` 文本是否齐全（`src/ui/help.rs:235`）；③ `src/ui/main_menu.rs`、`src/ui/reports.rs`、`src/ui/achivements.rs`、`src/ui/preferences.rs`、`src/ui/debug_tools.rs` 的按钮与 `ManagePlanet`/窗口状态交互未逐行确认；④ `.github/workflows/ci.yml:23-25` 的 `cargo test` 与仓库零测试之间的落差仅通过 `rg "#\[test\]"` 为空确认，未排除 `tests/` 目录（仓库根无 `tests/` 目录）；⑤ `Cargo.toml:56` 的 `tile-geom` 未固定 `rev`，因此外部 crate 的 `Array2d`/`CyclicMode` 语义可能随上游变化；⑥ `src/planet/defs.rs:372-379` 的 `SettlementKind::{Aquatic,Shelter}` 与 `src/planet/plague.rs:36` 的空函数 `cause_plague_random` 均未做运行验证。
- **与其他项目比较**：按纪律未访问其他项目目录，无法在本报告内做横向对照。


## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链是什么？**

`src/main.rs:53-62` 解析 CLI → `init_rayon`（`src/platform/native.rs:185-190`）→ 构造 `Window`（`src/main.rs:64-77`）→ `App::new()` 注册 `DefaultPlugins` 与 14 个自定义插件（`src/main.rs:79-112`）→ `init_state::<GameState>()` 默认进入 `AssetLoading`（`src/main.rs:99, 116-122`）→ `AssetsPlugin` 的 `LoadingState` 加载全部集合后 `continue_to_state(MainMenu)`（`src/assets.rs:40-51`），`OnExit(AssetLoading)` 合并 `Params`、设置文本、加载 conf/global data/成就（`src/assets.rs:52-60`、`src/conf.rs:24-27`、`src/manage_planet.rs:70-73`、`src/achivement_save.rs:28`）→ 主菜单新建：`new_planet::start` 发 `ManagePlanet::New(start_params)`（`src/ui/new_planet.rs:155-163, 197`）→ `manage_planet` 分支构造 `Planet::new(start_params, &params)`（`src/planet/new.rs:6-119`，内含高度图生成、水量二分、三阶段 `advance` + 150 周期预热）、`Sim::new(&new_planet, &params)`（`src/planet/sim.rs:79-130`）→ `command.insert_resource(sim)`、替换/插入 `Planet`、`ew_switch_planet.send_default()`、`next_game_state.set(GameState::Running)`（`src/manage_planet.rs:382-398`）→ `OnEnter(Running)` 触发 `start_sim`（把 `UpdateDraw` 置脏，`src/manage_planet.rs:75-78,156-158`）和 `setup_cursor`（`src/screen.rs:63-66`）→ 之后每帧 `Update` 中 `DrawPlugin` 因 `need_update=true` 重建可见范围精灵（`src/draw.rs:150-220`）；与此同时 `FixedUpdate` 的 `update` 在 `advance_planet` 为真时首次调用 `planet.advance(&mut sim, &params)`（`src/manage_planet.rs:219-225`），推进第一周期并更新 `tile` 字段。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**

`Planet::advance`（`src/planet/mod.rs:135-151`）的顺序是硬编码因果链：`self.update`（重置 `res`、`update_civ_domain`、`buildings::update`、`solar_power`、`diff_gene_point`）→ `cycles += 1` → `res.apply_diff` → `atmo::sim_atmosphere`（气体摩尔比/分压/气溶胶/云量）→ `civ_energy::update_civ_energy`（重置 `civ_sum`、重建 `domain`、算 `settlement_cr`、风/光/水/地热/化石/赠礼供给）→ `tile_event::advance`（地质事件、逐格事件、载具、部队）→ `buildings::advance`（全球建筑与逐格碳捕获）→ `heat_transfer::advance`（读 `solar_power`、`albedo`、`atmo.atm`、云量，写 `tile.temp/sea_temp`）→ `water::sim_water`（海平面二分、水汽子迭代、降雨/湿度、融雪）→ `biome::sim_biome`（肥力→生物量→碳交换→群系转移）→ `animal::sim_animal`（每 5 周期）→ `civ::sim_civs`（读 `domain/cr/energy`，写人口、扩张、事件、`civ_sum`）→ `event::advance` → `stat::record_stats`（每 100 周期）。依赖关系：上游阶段把本周期结果写入 `Tile` 字段或 `Sim` 缓存（`domain/cr/energy_eff/diff_biomass/biomass_consumption/war_counter/working_buildings`），下游阶段只读不回头改；唯一的“回头写物理场”发生在下一周期的 `tile_event`/`buildings`（如核爆烧生物量、碳捕获回埋），因此阶段顺序即本周期因果序。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**

- **动物/物种**：只需新增 `assets/animals/<id>.animal.ron`（`size/cost/habitat/temp/settlement_effect/civ_prob/color/evolve_from/growth_speed`）、同名 3×2 帧图集 PNG（`src/assets.rs:320-358` 自动切分）与 `assets/text/en|ja/animals.toml` 文案；`AnimalId` 为字符串（`src/planet/defs.rs:19`），进化关系由 `evolve_from` 自动反向建表（`src/planet/sim.rs:198-240`），无需改模拟代码。
- **玩家设施**：改 3 处代码 + 2 类资产：`Structure` 枚举（`src/planet/defs.rs:146-154`）、`new_structure` 映射（`src/action.rs:148-158`，`StructureKind` 由 `EnumDiscriminants` 自动派生）、`buildable_by_player`（`src/planet/defs.rs:163-166`）；若引入新效果再加 `BuildingEffect` 变体（`src/planet/defs.rs:480-517`）并在消费点 `src/planet/buildings.rs:48-58,70-93,101-132`、`src/planet/heat_transfer.rs:87-93`、`src/planet/water.rs:85-86`、`src/planet/biome.rs:22-35` 补 `match` 分支；资产为 `assets/structures/list.structures.ron` + `assets/structures/<kind>.png` + 文案。
- **太空建筑**：`SpaceBuildingKind`（`src/planet/defs.rs:447-460`）+ `assets/planet.params.ron` 的 `space_buildings` 一节 + `ui/building-<kebab>.png`；控制面板/帮助按枚举自动遍历。
- **生物群系**：`Biome` 枚举（`src/planet/defs.rs:72-88`）+ `assets/biomes/list.biomes.ron` + `assets/biomes/<kebab>.png` + 文案；`z` 值自动用于绘制层级（`src/draw.rs:134-143,213`）。
- **格上事件**：`TileEvent` 枚举（`src/planet/defs.rs:174-221`）、`src/planet/tile_event.rs:185-225` 的 `cause_tile_event` 分支、`src/planet/tile_event.rs:41-183` 的每周期推进、`assets/planet.params.ron` 中 `tile_event_costs` 成本、`src/draw.rs:562-589` 的 `tile_event_order_key` 与 `:591-645` 的动画贴图、`assets/tile_animations/<kind>.png` 与帮助文案（注意 `src/ui/help.rs:220-230` 的 `Cost` 穷尽性坑）。
- **全球事件**：`PlanetEvent` 枚举（`src/planet/defs.rs:524-529`）+ `src/planet/event.rs:85-99` 的分发 `match` + 独立模块（如 `plague.rs`、`war.rs`）+ `src/planet/defs.rs:885-1000` 的 `EventParams` 参数 + RON 值。

**(4) 典型“智能体”从感知到行动/完成任务的完整决策链？**

本项目没有个体智能体与行为树/GOAP；最接近“智能体”的是**定居点（文明代理）**与**动物存量**，其决策链是“每周期读局部标量场 → 按阈值/概率改自身或邻格槽位”：

- 定居点：① 每周期感知 `energy_eff` 与 `biomass_consumption`（由 `civ_energy::process_settlement_energy` 写入，`src/planet/civ_energy.rs:114-284`），先确保栖息地匹配否则自我删除（`src/planet/civ.rs:26-30`）；② 每 8 周期在 `update_state` 读 `biomass_consumption`、`tile.biomass`、`diff_biomass` 判定 `Deserted` 或按权重表迁移 Growing/Stable/Declining（`src/planet/civ.rs:148-203`）；③ 每 5 周期在 `tech_exp` 根据归一化人口与文明总人口累积/回退 `tech_exp`，越过阈值即升代（`src/planet/civ.rs:267-312`）；④ 每 7 周期 `spread_settlement` 读半径 2 格子的 `settlement_cr/fertility/栖息地/阻断事件`，合格则随机落子新定居点；对同文明低时代邻居以 0.2 概率传播科技（`src/planet/civ.rs:205-265`）；⑤ 每 10 周期 `cause_random_events` 轮盘发载具/瘟疫/颓废/战争（`src/planet/civ.rs:314-324`），战争目标由 `update_target_settlements` 评分（`src/planet/war.rs:264-300`），部队每周期朝目标移动一格（`src/planet/war.rs:350-488`）；⑥ “任务完成”=事件倒计时归零或条件达成（瘟疫无感染归零 `src/planet/plague.rs:131-136`；出埃及各城倒计时 300 后删除，`src/planet/exodus.rs:32-49`；颓废倒计时/升代治愈，`src/planet/decadence.rs:116-125`）。
- 动物：每 5 周期读 `calc_cap`（生物量/肥力、温度/O₂ 梯形适宜度、定居点效应）与 5×5 `congestion_rate`，按 Logistic 改 `n`，以 `0.7×(0.6n-cr)` 概率分裂到邻格，以 `0.02×(cr-0.65)` 概率死亡，以 0.2 概率向承载力更高的空 8 邻游走（`src/planet/animal.rs:44-187`）。

**(5) 实体如何存储、索引、查找、销毁？**

存储：没有实体 ID 或 ECS Entity；格子内联槽位 `Tile.structure: Option<Structure>`、`Tile.animal: [Option<Animal>;3]`、`Tile.tile_events: SmallVec<[TileEvent;4]>`（`src/planet/mod.rs:55-74`），外加全局映射 `Planet.civs: FnvHashMap<AnimalId, Civilization>`（`src/planet/civ.rs:10`）、`Planet.space_buildings: FnvHashMap<SpaceBuildingKind, Building>`（`src/planet/mod.rs:127`）、`Planet.events.in_progress: Vec<EventInProgress>`（`src/planet/event.rs:7, 66-70`）。索引：没有空间索引，一律 `planet.map.iter_idx()` 全图线性扫描（`src/planet/mod.rs:169-172`、`src/planet/sim.rs:137-143`），按格邻域查预置 `CHEBYSHEV_DISTANCE_1/2_COORDS` 与 `Direction::*`；`Sim.domain` 是唯一的“每格归属缓存”（`src/planet/civ_energy.rs:90-112`）。查找：动物按 `animal[id]` 哈希，定居点通过扫描 `Structure::Settlement`；战争编号由 `empty_war_id` 遍历 0.. 找第一个未占用（`src/planet/war.rs:534-546`，复杂度 O(战争数²) 但数量极小）。销毁：`tile.structure = None`（`src/planet/civ.rs:28, 97`；`src/planet/tile_event.rs:71-73`；`src/planet/exodus.rs:132-154`）、`animal[i] = None`（`src/planet/animal.rs:69-72, 167-170`）、`tile_events.remove(kind)`/`retain`（`src/planet/tile_event.rs:16-38, 52-54`）、`civs.remove(&id)`（`src/planet/civ.rs:126`）、`in_progress.retain`（`src/planet/event.rs:115-142`）。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**

没有 A*、流场或导航网格：部队每周期用 `direction(p, dest, width)`（处理横向环绕的三个镜像目标取 `cdistance` 最小者，`src/planet/war.rs:465-488`）向目标迈一格；载具按存储的 `direction` 直行，`vehicle_ns_move_prob` 决定是否走 y 轴（`src/planet/tile_event.rs:227-337`）；动物随机选 8 邻并按承载力比接受（`src/planet/animal.rs:172-186`）；定居点扩张在半径 2（24 邻）随机选格（`src/planet/civ.rs:225-264`）；动物演化在半径 1/2 找承载格（`src/planet/animal.rs:125-152`）；施肥厂用 `CDistRangeIter` 半径 2（`src/planet/biome.rs:28-35`）；文明化用 `SpiralIter::take(0xFF)` 找最近空位（`src/planet/civ.rs:438-443`）。空间查询均为“固定偏移数组 + 常数邻域”，复杂度每周期 O(N·k)，k∈{4,8,24}，无跨周期缓存、无优先队列；代价是移动目标只能直线逼近，遇到阻挡只会停在原地等待（例如载具进入非空建筑格会 `continue` 丢弃，`src/planet/tile_event.rs:260-262`）。

**(7) 世界如何生成、随机性/种子如何管理？**

生成：`map_generator::generate`（`src/planet/map_generator.rs:16-38`）优先使用 `StartParams.height_map`，否则 `Perlin::new(rand::random())` + `SphereMapBuilder` 采样球面噪声（纬度 -80..80、经度 -180..180），经 `height_table` 映射后乘 `difference_in_elevation`；随后 `Planet::new` 放埋碳（对数均匀质量、圆形散布，`src/planet/new.rs:122-153`）、水量二分校准海平面（`src/planet/new.rs:48-79`）、三阶段 `advance` + `InitTemp` + `cycles_before_start=150`（`src/planet/new.rs:82-110`、`src/planet/initial_conditions.rs`），最后 `cycles=0`、清零资源/历史（`src/planet/new.rs:112-116`）。种子管理：**没有世界种子概念**——噪声种子直接 `rand::random()` 不保存、不显示、不可输入；只有 6 个预置 `StartPlanet` 的随机参数区间（`src/planet/mod.rs:191-247` 用 `SymmetricalLinearDist` 采样并 `floor(10,...)` 取整）与自定义星球的 5 个参数（`src/ui/new_planet.rs:232-297`）；`Sim.rng` 读档重置（`src/planet/sim.rs:97`）。结果：同配置每次新开星球地形不同且不可复现 [归纳]。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**

覆盖：`Planet` 全量（`cycles/basics/state/res/map: Array2d<Tile>/atmo/water/space_buildings/events/civs/stat/reports`，`src/planet/mod.rs:119-132`）经 `rmp_serde::to_vec` 写入（`src/saveload.rs:58`），外层 `SaveFile` 头含版本/时间/名称/`SaveFileMetadata{debug_mode_enabled,tutorial_state}`（`src/saveload.rs:109-143`）；另存 `global.json`（最近存档）、`conf.toml`、`saves/achivements`（base64+rmp）与存档文件分离（`src/manage_planet.rs:19-24, 114-138`；`src/conf.rs:31-41`；`src/achivement_save.rs:19, 36-60`）。不覆盖：`Sim`（读档 `Sim::new` 重建，`src/manage_planet.rs:388`）、`Params`（始终取当前 RON，旧档行为可能随版本参数改动而变化）、`RNG`、`UnlockedAchivements`（独立文件）、`GameSpeed`（重置 Paused）。一致性：`ManagePlanet::Load` 成功返回 `(planet, metadata)` 后走统一出口：先 `Sim::new`，再替换/插入资源，再 `ew_switch_planet.send_default()` 触发 `planet.update` 重建 `domain/working_buildings/power`，资源 `SaveState` 记录当前目录与文件集合（`src/manage_planet.rs:321-398`、`src/saveload.rs:29-54`）。版本迁移：无迁移函数，仅日志打印版本（`src/saveload.rs:91-96`）；新增字段靠 serde `default`，解码失败弹 `ManagePlanetError::Decode`（`src/manage_planet.rs:335-343`）。

**(9) 最大性能瓶颈在哪、作者用什么手段解决？**

按代码结构判断，瓶颈在每周期 O(N) 的**串行阶段**与**每周期全图扫描**：`biome::sim_biome` 的碳交换循环（`src/planet/biome.rs:168-186`，需串行修改 `atmo`）、`animal::sim_animal`（`src/planet/animal.rs:24-41`）、`civ::sim_civs` 与 `tile_event::advance` 的逐格循环（`src/planet/civ.rs:18-112`、`src/planet/tile_event.rs:46-179`）、`heat_transfer` 的海气交换（`src/planet/heat_transfer.rs:136-159`）、每次玩家操作触发的 `update_working_buildings` 全图统计（`src/planet/buildings.rs:134-155`）。作者的手段：① 把独立标量场的计算 rayon 并行，并配双缓冲（`src/planet/heat_transfer.rs:54-101`、`src/planet/water.rs:75-112`、`src/planet/biome.rs:47-96,136-165,195-264`、`src/planet/civ_energy.rs:12-24`）；② 默认地图仅 128×64（`assets/planet.params.ron:399`），未暴露更大尺寸；③ 模拟推进按真实时间节流、Fast 模式卡顿自动降频（`src/manage_planet.rs:189-217`）；④ 渲染按 `InScreenTileRange` 裁剪 + 7/15/30 FPS 可调（`src/screen.rs:284-296`、`src/manage_planet.rs:235-243`）；⑤ 小地图 60 帧节流（`src/ui/map.rs:120-126`）、叠加层预生成 64 级材质（`src/overlay.rs:149-211`）；⑥ 线程数 CLI 可调（`--num_threads`，`src/main.rs:44-55`）；⑦ `[profile.dev] opt-level=1` 与 `profiling` profile（`Cargo.toml:66-75`）。没有 GPU 计算、SIMD 显式优化、空间哈希或对象池的痕迹；若 N 扩大 10 倍，上述串行段将先成为上限 [推断]。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**

- **加一个立即作用于格子的工具（如“降雨弹/造山”）**：在 `CursorMode` 加变体（`src/screen.rs:33-45`）或在 `TileEvent` 加变体（`src/planet/defs.rs:174-221`）→ 在 `src/action.rs:32-146` 分发、`src/planet/action.rs:87-103` 校验 `Cost` 并调用 `Planet::update`；新工具按钮加到 `src/ui/toolbar.rs:292-351` 的 `action_menu`，成本配置进 `assets/planet.params.ron` 的 `tile_event_costs`，动画贴图与顺序键加到 `src/draw.rs:562-645`。这是最不侵入的路径（不触碰 `Planet::advance` 主体，事件在现有阶段中推进；唯一注意 `src/ui/help.rs:220-230` 的 `Cost::Power` `todo!()` 需补齐）。
- **加一个持续影响全局的建筑/太空工程**：`SpaceBuildingKind` + RON `space_buildings` + 若需要新效果则在 `BuildingEffect` 加变体并在 `src/planet/buildings.rs:48-58,70-93` 加分支；控制滑条复用 `BuildingControlValue::IncreaseRate` 或 `civ_control.energy_weight`。
- **加一个宏观机制（如国家外交/文化）**：在 `Planet` 加字段（同步 `new.rs`、`saveload` 自动覆盖）、在 `Sim` 加临时场（`src/planet/sim.rs`）、在 `Planet::advance` 的合适阶段插一个 `sim_xxx` 函数（`src/planet/mod.rs:140-150`）；若希望玩家可调，把系数加入 `SimParams`/`EventParams` 与 RON（注意开启未知字段校验以避免漂移）。
- **加 UI 面板**：发布局到 `WindowsOpenState`（`src/ui/mod.rs:47-62`），写 `ui/xxx.rs` 函数并在 `UiPlugin` 的 `UiWindowsSystemSet` 元组中注册（`src/ui/mod.rs:132-155`），用 `push_egui_window_rect` 登记遮挡矩形。
- **不要走的路**：直接把逐格逻辑塞进 `Update` 里用 `ResMut<Planet>` 自由读写（会绕过 `advance` 的阶段顺序与 `Sim` 缓存一致性），或把新机制做成独立 ECS 组件系统（与现有“大 Resource”模型冲突，导致双份世界状态）。把调试/作弊入口与正式工具分离在类型层（如独立 `DebugAction`）是新增“上帝权力”时应补的第一件事。
