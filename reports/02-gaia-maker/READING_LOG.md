# 02-gaia-maker 逐文件精读台账（READING_LOG）

- 项目：Gaia Maker（`repos/02-gaia-maker`，commit `246ba31bf7f7e5341b865bf18e9fea175d04c0fb`）
- 统计口径：“全文”= 用 Read 从第 1 行读至文件末尾；“分段”= Read 指定区间（标明覆盖行段）；“检索”= 仅 rg/片段浏览，不声称通读。
- 精读（全文）文件数：**53 个 `.rs` 文件**（含 `war.rs` 分两段拼接覆盖全文），另有 `src/ui/map.rs` 覆盖 1–380 行、`src/ui/stat.rs` 覆盖 1–80 行、`src/ui/help.rs` 覆盖 200–240 行、4 个 RON/TOML 配置文件全文。
- 行数合计：`src/` 下 74 个 `.rs` 共 17,543 行（`find src -name '*.rs' | xargs cat | wc -l`）。

## 一、入口、驱动与平台基础设施

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/main.rs` | 176 | 全文 | 应用入口 / 插件组装 / 全局状态 | 14 个插件按“资产→UI→渲染→模拟→存档”顺序装配；`GameState` 三态与 `GameSpeed` 四档全局定义；CLI 线程数同时驱动 rayon 与 Bevy 任务池；`asset_tar` feature 用归档包 + addon 目录 | `src/main.rs:40-61,79-113,116-138,142-176` |
| `src/manage_planet.rs` | 399 | 全文 | 模拟驱动 / 速度节流 / 存档事件 | 注册在 `FixedUpdate` 却用 `Time<Real>` 自主门控，Fast 档用 `delay_counter` 自适应降频；自动存档按 `cycles%1000`；加载后统一 `Sim::new` 重建；`impl Resource for Planet/Sim/Params/SaveState` | `src/manage_planet.rs:58-61,63-93,156-245,253-399` |
| `src/saveload.rs` | 341 | 全文 | 存档格式 / 元数据 / 文件命名 | 自描述头（版本/时间/名称/长度前缀元数据）+ rmp_serde `Planet` 载荷；无版本迁移；自动/手动各保留 5 份；`SaveState` 维护目录与文件集合 | `src/saveload.rs:57-99,101-189,261-315` |
| `src/platform/mod.rs` | 23 | 全文 | 平台条件编译 | `cfg(target_arch="wasm32")` 在 native/wasm 实现间切换，对上层暴露统一函数集 | `src/platform/mod.rs:1-23` |
| `src/platform/native.rs` | 294 | 全文 | 原生文件/窗口/日志/线程池 | 数据目录 `dirs::data_dir()/gaia-maker`；存档 zstd level 3；rayon 全局池 `num_threads`；自定义 tracing 日志层写文件 | `src/platform/native.rs:24-26,44-72,185-190,242-294` |
| `src/platform/wasm.rs` | 248 | 全文 | 浏览器存储/窗口 | localStorage 键 `saves/<dir>/<file>`，gzip(best)+base64；强制存档上限 1；用 `window.inner_width` 同步画布；`init_rayon` 空实现（单线程） | `src/platform/wasm.rs:27-61,117-122,154-160` |
| `src/platform/client.rs` | 92 | 检索 | launcher 本地客户端 | `--launcher_port` 时启动线程连接本地 launcher（细节未逐行读）[推断] | `src/main.rs:59-61`、`src/platform/client.rs:39` |
| `src/conf.rs` | 110 | 全文 | 配置持久化 | `conf.toml` 优先、失败回退 RON 默认值；`ConfChange` 事件触发写回；`HighLow3` 画质枚举映射 7/15/30 FPS | `src/conf.rs:9,17-28,31-56,58-101` |
| `src/assets.rs` | 411 | 全文 | 资产加载 / Params 合并 / 图集 | `bevy_asset_loader` 一次加载全部集合；`create_assets_list` 将多文件 RON 合并进 `Params`；生物群系 3×3 角块图集布局、动物 3×2、建筑按 `columns×rows`、事件动画按 `TILE_SIZE` 切分 | `src/assets.rs:27-61,132-146,182-411` |
| `src/text_assets.rs` | 264 | 全文 | 多语言 / 随机名 / `t!` | TOML 嵌套表拍平为 `a/b/c` 键；`{$name}` 正则模板替换；`AtomicCell<Lang>` + `RwLock<HashMap>` 全局；`RandomNameList` 资产 | `src/text_assets.rs:25-31,42-71,138-164,166-224` |
| `src/action.rs` | 200 | 全文 | 玩家动作分发 | `CursorAction` 按 `CursorMode` 分发到 `Planet` API；`cancel` 成本检查生成给悬停提示；`new_structure` 需与 `Structure` 枚举同步 | `src/action.rs:21-29,32-146,148-158,160-200` |
| `src/achivement_save.rs` | 142 | 全文 | 成就持久化与检查 | `FixedUpdate` 每 10 周期检查；解锁列表 base64+rmp 存 `saves/achivements`；`AchivementNotification` 5 秒提示 | `src/achivement_save.rs:15-36,36-60` |
| `src/audio.rs` | 376 | 检索 | 音频 | `SoundEffectPlayer` 按名称查 `SoundEffectSources` 播放，带 `play_if_stopped` 防叠音；BGM 列表资产 | `src/ui/mod.rs:360-366` 等调用点 |
| `src/gz.rs` | 43 | 检索 | `.gz` 资产加载 | `GunzipBin` 解压 OTF 字体供 egui 使用 | `src/assets.rs:66-69`、`src/ui/mod.rs:183-198` |
| `src/image_assets.rs` | 74 | 检索 | 图像资产 | 注册图像加载集合 | `src/main.rs:98` |
| `src/title_screen.rs` | 144 | 检索 | 标题画面 | 启动期间与 `MainMenu`/`AssetLoading` 的过渡 | `src/main.rs:106` |
| `src/tools.rs` | 56 | 检索 | 辅助宏/函数 | 文本/格式辅助 | `src/main.rs:6` |

## 二、行星模拟核心（`src/planet/`）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/planet/mod.rs` | 251 | 全文 | 世界模型与主循环 | `Tile` 13 字段全部内联；`Planet` 可序列化全量状态；`Planet::advance` 12 阶段固定流水线；`update` 不推进周期的“操作后重算”；经纬度/面积换算 | `src/planet/mod.rs:54-74,96-132,135-167,174-188,191-247` |
| `src/planet/defs.rs` | 1109 | 全文 | 领域类型 / 参数结构 / 序列化 | 全部枚举与数据结构；`Params` 四层（Sim/Event/Start/表）；`SimParams` 110+ 参数含单位注释；`EnumDiscriminants` 自动派生 Kind；`Celsius/Percent` 自定义 serde；`AnimalId=ArrayString<20>` | `src/planet/defs.rs:13-19,72-98,146-234,287-379,416-517,573-1000,1018-1024` |
| `src/planet/sim.rs` | 240 | 全文 | 模拟工作区 / 演化表 | `Sim` 16 组 SoA 双缓冲/缓存；`tile_area=4πR²/(w·h)`；`CoordsConverter` 横向环绕；`AnimalEvolutionTable` 由 `evolve_from` 反向建加权表；`CivSum` 每文明聚合 | `src/planet/sim.rs:11-76,79-144,146-157,159-196,198-240` |
| `src/planet/misc.rs` | 172 | 全文 | 数学工具 | 线性插值（越界取端点）；二分；梯形隶属函数（±5 °C 斜坡）；5×5 拥挤核权重表；`apply_control_value` 滑条混合公式；`ConstantDist` 区间写错；`SymmetricalLinearDist` | `src/planet/misc.rs:4-27,29-50,52-78,81-103,105-109,118-121,155-172` |
| `src/planet/atmo.rs` | 141 | 全文 | 大气 | 4 气体质量(Mt)/摩尔/分压；气溶胶松弛与云量查表；CO₂↔O₂ 化学计量 `remove_carbon/release_carbon`；`remove_atmo` 等比削减 | `src/planet/atmo.rs:9-26,29-116,118-141` |
| `src/planet/heat_transfer.rs` | 228 | 全文 | 能量平衡气候 | 日照按纬度表缓存；热容计算；反照率 `sqrt(α_b²+α_c²)`；CO₂+云温室查表、海拔衰减；6 次双缓冲温度迭代；海洋深水层扩散与海气交换；`init_temp` 辐射平衡初值 | `src/planet/heat_transfer.rs:7-9,19-46,48-102,104-174,177-222,224-228` |
| `src/planet/water.rs` | 162 | 全文 | 水文 | 海平面二分（10 次/10 m）；海洋/陆地切换与肥力衰减；水汽 4 次子迭代（海洋蒸发/建筑增湿/四邻扩散/损失）；`rainfall=vapor×360`、`humidity` 干燥因子；融雪/积雪与 `ice_volume` | `src/planet/water.rs:8-30,32-66,68-129,131-162` |
| `src/planet/biome.rs` | 362 | 全文 | 肥力 / 生物量 / 碳循环 / 群系 | 肥力上限三因子查表与邻接增长；氮守恒折算大气；生物量上限取肥力/湿度/人口/O₂ 最小值；增长受玩家滑条与定居点抑制；碳埋藏比例表；10 群系阈值+优先级+平均转移时间 | `src/planet/biome.rs:12-110,112-192,194-282,284-362` |
| `src/planet/animal.rs` | 292 | 全文 | 动物种群 | 三槽存量 `n`；Logistic 生长与承载力；5×5 拥挤度分裂/致死；进化加权表与人口化概率；随机游走；梯形温度/O₂ 适宜度 | `src/planet/animal.rs:19-42,44-187,189-235,237-260,262-292` |
| `src/planet/civ.rs` | 515 | 全文 | 文明人口/状态/科技/扩张/事件 | `Civs=FnvHashMap<AnimalId,Civilization>`；8 周期状态机（含 `OnceLock` 复用缺陷）、5 周期科技升代、7 周期扩散与科技传播；随机事件按 `cycles%10` 轮盘；载具生成；`civilize_animal` | `src/planet/civ.rs:10-13,15-146,148-203,205-265,267-312,314-405,407-457,459-515` |
| `src/planet/civ_energy.rs` | 303 | 全文 | 文明能源与领域 | `update_civ_domain` 覆盖 8 邻；`settlement_cr` 5×5 拥挤；太阳/水力/地热表，化石 Top-36 `BTreeMap`；6 能源按效率降序贪心分配、高效档、加权效率；生态冲击→生物量消费；化石耗碳释放 CO₂ | `src/planet/civ_energy.rs:8-88,90-112,114-284,286-303` |
| `src/planet/tile_event.rs` | 346 | 全文 | 格上时效事件 / 载具 | `TileEvents(SmallVec<[TileEvent;4]>)` 按 kind 替换；火/黑尘/气溶胶/太阳射线/战争/核爆逐格推进；非定居点清理；`advance_vehicle` 逐格移动并可殖民 | `src/planet/tile_event.rs:4-39,41-183,185-225,227-337,339-346` |
| `src/planet/event.rs` | 145 | 全文 | 全局进行中事件 | `Events.in_progress` Vec；按事件类型去重后分发到 `sim_plague/sim_decadence/sim_war/sim_exodus`；按持续时间/条件结束；`in_war`/`in_exodus_civ` 查询 | `src/planet/event.rs:5-63,65-70,72-145` |
| `src/planet/war.rs` | 558 | 分段（1-260 + 260-558，全文覆盖） | 战争 / 兵力 / 部队 | 内战/物种战争/核战概率按年龄与侵略度；满 3 周期兵力补给；每周期朝目标走一格；`exec_combat` 以对方强度×0.02 扣减；`empty_war_id` 最小空闲编号；文明对组合枚举 | `src/planet/war.rs:8-118,120-190,192-241,264-348,350-488,490-558` |
| `src/planet/plague.rs` | 155 | 全文 | 瘟疫 | 玩家投放/自动入口为空；目标人口 `pop×(1-lethality)`、逼近 target/2、低于 target 治愈；8 邻传播 0.2×infectivity、远距传播至最大工业城；无感染者结束 | `src/planet/plague.rs:7-34,36,39-155` |
| `src/planet/decadence.rs` | 160 | 全文 | 颓废 | 铁器以上大城市 1e-6 触发；持续 2000–4000+间隔；强制 Declining、8 邻同文明传播 0.2；升代治愈；到期清除 | `src/planet/decadence.rs:9-46,48-81,83-160` |
| `src/planet/exodus.rs` | 154 | 全文 | 出埃及 | 每 4 周期检查；早期太空+科技>2750+人口>2e6 且无其它事件；概率含科技/核能滑条；每城 300 周期后移除；全灭删文明；`delete_civ` 清结构/载具/部队 | `src/planet/exodus.rs:5-50,52-130,132-154` |
| `src/planet/geological_event.rs` | 115 | 全文 | 火山 | 概率由地热功率对数缩放；3×3 范围抬升/烧生物量/CO₂/气溶胶；人为喷发强度更高 | `src/planet/geological_event.rs:3-39,41-92,94-115` |
| `src/planet/buildings.rs` | 155 | 全文 | 建筑效果 | 每周期 `update_working_buildings` 重统计；`update` 处理供电/材料/太阳倍率；`advance` 处理移除/喷气/加水与逐格碳捕获（碳回埋到 ±3 随机格） | `src/planet/buildings.rs:4-60,62-99,101-132,134-155` |
| `src/planet/action.rs` | 136 | 全文 | 玩家操作 API | `buildable/placeable/place/demolition`；太空建筑增删与初始控制值；`cause_tile_event` 扣成本；动物投放与文明化 | `src/planet/action.rs:4-40,42-85,87-136` |
| `src/planet/resources.rs` | 67 | 全文 | 玩家资源 | `power/used_power` 功率余量；`material/gene_point` 差分结算与上限；`consume` 的 `Cost::Power` 为 `todo!()` | `src/planet/resources.rs:4-66` |
| `src/planet/requirement.rs` | 108 | 全文 | 条件枚举 | 8 种可序列化条件，被成就/教程/UI 门槛共用 | `src/planet/requirement.rs:3-35,37-108` |
| `src/planet/new.rs` | 153 | 全文 | 世界构造与预热 | 高度→埋碳（对数均匀）→水量二分→三阶段 advance+init_temp→150 周期 `before_start`→重置；雪球期强制反照率 0.8 | `src/planet/new.rs:6-119,122-153` |
| `src/planet/map_generator.rs` | 53 | 全文 | 高度图 | 预置 height_map 或 Perlin+SphereMapBuilder，`height_table` 重映射；种子随机构造未保存 | `src/planet/map_generator.rs:16-38,40-53` |
| `src/planet/initial_conditions.rs` | 28 | 全文 | 初始条件 | 仅 Snowball：全图 IceSheet/SeaIce、250 K、去水汽、冰厚对称线性分布 | `src/planet/initial_conditions.rs:5-28` |
| `src/planet/stat.rs` | 97 | 全文 | 统计与历史 | 每 100 周期采样 9 项指标，`VecDeque` 101 条；`record(cycles)` 反查；`Record::pop` 聚合 | `src/planet/stat.rs:7-57,59-97` |
| `src/planet/monitoring.rs` | 46 | 全文 | 告警 | 每 100 周期 4 条阈值告警，持续告警增删 | `src/planet/monitoring.rs:3-46` |
| `src/planet/report.rs` | 172 | 全文 | 事件报告 | `BTreeMap<Reverse<u64>>` 最新在前；15 种 ReportContent；持久告警 1000 周期刷新、事件类按 lifespan 清理 | `src/planet/report.rs:10-93,95-172` |
| `src/planet/achivement.rs` | 202 | 全文 | 成就 | 25 个成就按 100/200/300 分组编号；多数复用 `Requirement`；部分读 `sim` 缓存；`DestroyPlanet` 用历史记录 | `src/planet/achivement.rs:6-59,61-202` |
| `src/planet/serde_with_types.rs` | 60 | 全文 | 序列化适配 | `Celsius` 在 RON 用 °C、内存为 K；`Percent` 转换与有限性校验 | `src/planet/serde_with_types.rs:6-60` |
| `src/planet/debug.rs` | 182 | 全文 | 调试工具 | `PlanetDebug` 9 个方法（改群系/高度/定居点/事件/删文明/删动物/导出高度图）；`tile_debug_info` 13 项格信息 | `src/planet/debug.rs:9-119,121-182` |

## 三、渲染、输入与 UI（`src/ui/` 与根级表现层）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/draw.rs` | 656 | 全文 | 地图渲染 | `UpdateDraw` 脏标记；`LayeredTexMap` 预计算每格叠放层；仅 `InScreenTileRange` 重建精灵；角块 5 变体连通；叠加层 `Mesh2d` + 预生成材质；2 Hz 动画；事件动画索引表 | `src/draw.rs:49-93,109-220,222-315,317-459,461-548,550-656` |
| `src/screen.rs` | 599 | 全文 | 相机/输入/悬停 | `CursorMode` 十态；4 档缩放；横向世界环绕；`InScreenTileRange` 计算；`OccupiedScreenSpace` 遮挡与像素对齐；中键/滚轮/键盘快捷键 | `src/screen.rs:33-53,139-224,226-298,300-395,397-455,457-599` |
| `src/overlay.rs` | 345 | 全文 | 叠加层 | 6 层标量场→64 级色阶；温度/降雨/高度/肥力/生物量/埋碳映射公式；3 组渐变色表 | `src/overlay.rs:18-147,149-211,213-345` |
| `src/ui/mod.rs` | 388 | 全文 | UI 基础设施 | `WindowsOpenState` 12 布尔+对话框+错误；`UiPlugin` 系统挂载；字体/样式/纹理转换；开关窗音效比较前后帧 | `src/ui/mod.rs:47-106,108-166,173-369` |
| `src/ui/toolbar.rs` | 424 | 全文 | 顶部工具栏 | 游戏/建造/动作/图层菜单；速度四键与周期显示；资源指示器；帮助提示 | `src/ui/toolbar.rs:19-424` |
| `src/ui/control.rs` | 297 | 全文 | 控制面板 | Planet 页（轨道镜/森林化需施肥厂/演化/文明概率）与 Civilization 页（人口/科技/侵略/能源权重）滑条 | `src/ui/control.rs:24-88,90-171,173-297` |
| `src/ui/new_planet.rs` | 297 | 全文 | 新星球/自定义 | 星球选择与描述；自定义 5 参数换算；名称 30 字符与 IME；发 `ManagePlanet::New` | `src/ui/new_planet.rs:47-167,169-198,200-297` |
| `src/ui/animals.rs` | 181 | 全文 | 动物图鉴 | 列表+属性表+投放按钮；遗留未用 `civ_default_name/civ_name`；`ids[0]` 假设 | `src/ui/animals.rs:7-72,74-141,143-181` |
| `src/ui/space_buildings.rs` | 303 | 全文 | 太空建筑面板 | `BuildingImage` 自绘控件；上限/成本禁用原因；+1/+5/-1/-5；仅耗电建筑可减；`IncreaseRate` 滑条 | `src/ui/space_buildings.rs:16-79,81-188,190-303` |
| `src/ui/hover_tile_tooltip.rs` | 58 | 全文 | 悬停缺资源提示 | 读 `cursor_mode_lack_and_cost` 结果显示红字图标 | `src/ui/hover_tile_tooltip.rs:10-58` |
| `src/ui/map.rs` | 547 | 分段（1-200、200-380；381-547 未读） | 小地图/图例 | 10 种 `MapLayer`；60 帧或脏标记重绘；`map_img` 逐像素配色（横向 y 翻转）；视口双色框与环绕副本；图例烘焙 | `src/ui/map.rs:18-52,54-174,180-238,240-326,328-380` |
| `src/ui/stat.rs` | 465 | 分段（1-80） | 统计/历史图表 | 4 个 Panel 枚举；窗口锚点左下；`egui_plot` 历史图（后半未逐行读） | `src/ui/stat.rs:15-30,32-80` |
| `src/ui/help.rs` | 278 | 分段（200-240）+ 检索 | 帮助 | `HelpItem::ui` 动态插入建筑属性与事件成本；`Cost::Power` 分支 `todo!()`（229 行） | `src/ui/help.rs:208-237,229` |
| `src/ui/saveload.rs` | 364 | 检索 | 存读档 UI | 存档列表/上限提示，与 `ManagePlanet` 事件交互 | `src/ui/saveload.rs`、`src/ui/new_planet.rs:58-65` |
| `src/ui/tutorial.rs` | 251 | 检索 | 教程 UI | 渲染 `TutorialState` 清单、前后/完成按钮 | `src/ui/tutorial.rs:19-86` |
| `src/ui/debug_tools.rs` | 245 | 检索 | 调试工具窗口 | `Alt+F12` 打开，调用 `PlanetDebug` | `src/screen.rs:532-536`、`src/ui/mod.rs:150` |
| `src/ui/main_menu.rs` | 293 | 检索 | 主菜单 | `MainMenuMode` 状态与新建/读档入口 | `src/ui/mod.rs:118-124` |
| `src/ui/reports.rs` | 113 | 检索 | 报告面板 | 读 `Planet.reports` 构建列表 | `src/ui/mod.rs:143` |
| `src/ui/achivements.rs` | 64 | 检索 | 成就面板 | 读 `UnlockedAchivements` | `src/ui/mod.rs:146` |
| `src/ui/preferences.rs` | 88 | 检索 | 偏好设置 | 写 `Conf` 并 `ConfChange` | `src/ui/mod.rs:149` |
| `src/ui/dialogs.rs` | 93 | 检索 | 对话框/错误弹窗 | `Dialog::Civilize` 与 `ManagePlanetError` | `src/ui/mod.rs:147-148` |
| `src/ui/indicators.rs` | 389 | 检索 | 资源指示器 | 电力/材料/基因点数值与图标 | `src/ui/toolbar.rs:229-245` |
| `src/ui/tools_expander.rs` | 60 | 检索 | 工具展开按钮 | 写 `WindowsOpenState` | `src/ui/mod.rs:136` |
| `src/ui/misc.rs` | 95 | 检索 | UI 公共工具 | `small_window_frame`、`label_with_icon` | `src/ui/animals.rs:1` |

## 四、教程、配置与数据资产

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/tutorial.rs` | 282 | 全文 | 教程状态机 | 17 步线性 `ORDER`；`CIVILIZEABLE` 每帧先重置再按步骤关闭；`Requirement` 驱动 14 项检查；步骤切换重建 checklist | `src/tutorial.rs:9-52,63-90,92-127,129-193,195-282` |
| `assets/planet.params.ron` | 477 | 全文 | 全部模拟/事件/自定义/默认开局/太空建筑/监控参数 | 物理-生态-文明参数与查表集中地；存在 2 个无对应结构字段的冗余项（`aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table`） | `assets/planet.params.ron:1-477`（关键：`:3-10,23-32,59-71,199,247,256,395-419,471-476`） |
| `assets/biomes/list.biomes.ron` | 142 | 全文 | 10 群系属性 | `z/albedo/revaporization_ratio/priority/mean_transition_time/requirements/color`；优先级 1→25、转移时间 80–200 周期 | `assets/biomes/list.biomes.ron:1-142` |
| `assets/structures/list.structures.ron` | 75 | 全文 | 7 种固定设施 | 6 玩家设施（power/cost/effect）+ settlement 占位；贴图 48×48、行列数 | `assets/structures/list.structures.ron:1-75` |
| `assets/animals/rat.animal.ron`、`shark.animal.ron`、`ant.animal.ron` | 10–11 | 全文（抽样 3/20） | 动物属性 | 字段与 `AnimalAttr` 一一对应；`evolve_from` 加权、`growth_speed` 可省略（默认 1） | 三个文件全文；`src/planet/defs.rs:238-258` |
| `assets/start_planets/continental/ice/barren/tutorial.start_planet.ron` | 19–22 | 全文（4/6） | 初始星球 | 半径/太阳常数/气体范围/高度表/目标海平面/埋碳分布/雪球条件；教程用 `target_sea_area:0.52`；其余 archipelago/desert 仅检索 | 四个文件全文；`assets/start_planets/tutorial.start_planet.ron:15-18` |
| `assets/default.conf.toml` | 20 | 全文 | 默认配置 | 自动存档 1000 周期、5+5 份、刷新 medium、慢/中速 250/100 ms | `assets/default.conf.toml:1-20` |
| `assets/text/en|ja/*.toml` | — | 检索 | 本地化 | 7 类文案表（base/planets/animals/help/report/tutorial/achivements） | `src/text_assets.rs:88-94` |
| `Cargo.toml` | 100 | 全文 | 依赖/feature/profile | Bevy 0.15 精简 feature、rayon/rmp-serde/zstd/flate2、`asset_tar`/`deb` feature、`tile-geom` git 未钉 rev、dev opt-level 1、profiling profile | `Cargo.toml:1-5,18-24,54-56,66-75,77-100` |
| `.github/workflows/ci.yml` | 33 | 全文 | CI | ubuntu 下 `check/test/fmt --check/clippy -D warnings`，无测试文件也跑 test | `.github/workflows/ci.yml:1-33` |
| `README.md` | 40 | 全文 | 项目自述 | 宣称“真实物理与地质”“瘟疫与战争”“文明演化”“多星球类型”；与实际实现对照见 REPORT §3.1/§12 | `README.md:1-40` |

## 五、未读文件与原因

- **未逐行读的 `.rs` 文件（共 20 个，均非核心模拟路径）**：`src/ui/{main_menu,saveload,stat(后半),help(前半),reports,tutorial,debug_tools,achivements,preferences,dialogs,indicators,tools_expander,misc}.rs`、`src/audio.rs`、`src/title_screen.rs`、`src/image_assets.rs`、`src/gz.rs`、`src/text.rs`、`src/tools.rs`、`src/platform/client.rs`、`src/ui/map.rs`（381–547 行，图例色块表）。原因：这些文件仅涉及窗口布局、音频播放、launcher 通信或静态色表，不影响模拟模型、存档格式与扩展点结论；其调用入口与关键行已通过 rg 与调用点确认。
- **未逐行读的资产文件**：`assets/animals/*.animal.ron` 其余 17 个（与 3 个样本同构，仅数值不同）；`assets/start_planets/{archipelago,desert}.start_planet.ron`（与已读 4 个同构）；`assets/text/*` 全部文案；`assets/music/list.music.ron`、`assets/list.credits.ron`；160 个 PNG/17 个 OGG 二进制素材。原因：二进制或纯数据，按类型抽样即可确认结构与加载路径（`src/assets.rs:132-180,242-402`、`src/text_assets.rs:166-264`）。
- **仓库外依赖**：`tile-geom`（git，未钉 rev）与可选 `bevy_asset_tar`（rev `f0b7266`）源码不在本仓库，未读取；相关结论标 `[推断]`（REPORT §14 已列明）。
- **未读取其他 `repos/<id>` 目录**：遵守任务边界，未做跨项目对照。
