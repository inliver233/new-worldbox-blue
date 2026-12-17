# DEEP DIVE：Gaia Maker 模拟内核、气候—碳循环与文明引擎（二次深挖·下）

> 本册接 `DEEP_DIVE_climate_civ_engine_part2.md`，覆盖 §5 数据驱动与存档、§6 渲染/UI/上帝交互、§7 字段表/迁移模式/避坑清单/锚点核对。全部锚点相对 `repos/02-gaia-maker`。

---

## 5. 数据驱动与存档

### 5.1 RON / TOML 资产清单与加载管线

资产目录 `assets/` 共 31 个 `.ron` 文件：`planet.params.ron`（1）、`biomes/list.biomes.ron`（1）、`structures/list.structures.ron`（1）、`start_planets/*.start_planet.ron`（6）、`animals/*.animal.ron`（20，每物种一个 + 同名 PNG）、`list.credits.ron`、`music/list.music.ron`；另有 `default.conf.toml`、`text/{en,ja}/*.toml`（每语言 7 个：achivements/animals/base/help/planets/report/tutorial）、`tile_animations/*.png`（12 种事件动画）、`se/*.ogg`（17）、`ui/*.png`（104）。

**注册与合并**（`src/assets.rs`）：
1. 7 个 `RonAssetPlugin::<T>::new(&["后缀"])` 注册后缀：`params.ron`、`biomes.ron`、`structures.ron`、`start_planet.ron`、`animal.ron`、`music.ron`、`credits.ron`（`src/assets.rs:29-39`）；
2. `bevy_asset_loader` 的 `LoadingState::new(AssetLoading).continue_to_state(MainMenu)` 加载 8 个 `AssetCollection`（`src/assets.rs:40-51`）：翻译文本、`PlanetAssetCollection`、`UiAssets`、群系/建筑贴图（`define_asset_list_from_enum!` 按枚举名找 `biomes/<biome>.png`）、音效、音乐、致谢；
3. `OnExit(AssetLoading)` 中 `create_assets_list`（`src/assets.rs:182-411`）把分散资产合并成一个 `Params` Resource：
   - `params.biomes = biome_asset_list.0.clone()`；`params.structures = structure_asset_list.0.clone()`（`:281-282`）；
   - 遍历 `start_planet_handles`，把每个 `StartPlanetAsset` 塞进 `params.start_planets` 并按 `(habitability, id)` 排序（`:285-296`）——**`StartPlanet` 的 id 来自 RON 内 `id` 字段，文件名不参与**；
   - 遍历 `animal_handles`，**id 来自文件路径**：`path.strip_prefix("animals/")` → `split_once('.')` → `AnimalId`（`ArrayString<20>`，超长/非法字符则 warn 跳过）（`:299-318`）；因此新增动物 = 放 `assets/animals/<id>.animal.ron` + `<id>.png`，`AnimalId` 上限 20 字节；
   - 动物 PNG 切成 3×2 图集（`width/3 × height/2`，6 帧，`:339-357`）；群系贴图按 `for j in 0..4 { for i in 0..3 }` 切成 3 列×4 行大格、每格 2×2 拼块共 48 个图集格（`:198-255`），图集逻辑尺寸 `(48+2)×3=150` 宽、`(48+2)×4=200` 高，但仓库内群系 PNG 实测为 150×100——二者尺寸不一致，单色版行偏移 `+4`（`draw.rs:192`）对应图集第 4–7 行（y=200 起），快照仓库的贴图可能被裁剪过或单色半区缺失[推断，需在完整发行包核对]；建筑图集按 `StructureAttrs{width,height,columns,rows}` 从 RON 生成网格（`:261-274`；`settlement` 为 12 列×2 行：6 个时代 + 海洋偏移 6 + 单色偏移 12 列，见 `draw.rs:265-277`）；动画贴图每帧 `TILE_SIZE=48` 切图（`:361-402`）。

**文本管线**（`src/text_assets.rs`）：TOML 被展平为 `a/b/c` 键的 `HashMap`（`process_map`，`:194-224`）；`t!("key")` / `t!("prefix", id)` / `t!("key"; name = value)` 宏查表并做 `{$var}` 正则替换（`:42-71,138-164`）；找不到键时原样返回键名。语言是 `AtomicCell<Lang>` 全局，`conf.lang` 切换（`src/conf.rs:54`）。`RandomNameList` 资产（`.random_name_list`）按行读入，用于新星球随机名（`src/ui/new_planet.rs:133-144`）。

**配置**：`Conf`（`src/conf.rs:58-75`）序列化为 TOML 存 `conf.toml`，缺省用资产 `default.conf.toml` 回退（`src/conf.rs:43-56`）；`ConfChange` 事件触发写回（`:31-41`）。`default.conf.toml` 关键默认值：`autosave_cycle_duration=1000`、`autosave_max_files=5`、`manual_max_files=5`、`report_lifespan=10000`、`screen_refresh_rate=medium`、`slow_speed_sim_duration_ms=250`、`medium_speed_sim_duration_ms=100`（`assets/default.conf.toml:1-20`）。

**数据驱动程度评估**：

| 内容 | 外置位置 | 新增是否需要改代码 |
|---|---|---|
| 群系属性与阈值 | `list.biomes.ron` | 需加 `Biome` 枚举变体 + 贴图 PNG + 文案（枚举是 `#[repr(u8)]` 定值，存档按整数） |
| 建筑效果 | `list.structures.ron` | 需加 `Structure` 变体；效果复用 `BuildingEffect` 枚举（9 种） |
| 太空建筑 | `planet.params.ron:421-469` | 需加 `SpaceBuildingKind` 变体 + UI 图标 |
| 动物/物种 | `animals/*.animal.ron` + PNG | **只需加文件**（id 从文件名取），可选加 `text/*/animals.toml` |
| 初始星球 | `start_planets/*.start_planet.ron` + PNG | **只需加文件** |
| 全部数值/查表/事件参数 | `planet.params.ron` | 无需改代码，但拼写错键会被静默忽略（§5.3） |
| 文案/翻译 | `text/<lang>/*.toml` | 加文件即可，缺键回退键名 |
| 事件类型/效果种类 | Rust 枚举 | 必须改代码（`TileEvent`/`PlanetEvent`/`BuildingEffect` 分支） |

### 5.2 `planet.params.ron` 的结构与“键—字段”对照

`Params`（`src/planet/defs.rs:572-589`）由 5 个内嵌 RON 段 + 3 个运行时合并段 + 太空建筑/监控组成：

```
Params
├─ sim: SimParams                 // 126 个 RON 键 ↔ 124 个结构体字段（见 §5.3 漂移）
├─ event: EventParams             // 成本表、火/黑尘/气溶胶/瘟疫/颓废/载具/内战/跨物种战/核战/出埃及/火山/太阳射线等参数（`defs.rs:884-1000`）
├─ custom_planet: CustomPlanetParams // 5 个滑条范围
├─ default_start_params: StartParams // 默认星球模板（半径 6.3e6、太阳常数 1400、地热 3e13、128×64、预热 150 周期）
├─ history: HistoryParams         // max_record=101, interval_cycles=100
├─ space_buildings: FnvHashMap<SpaceBuildingKind, BuildingAttrs>  // 8 种
├─ monitoring: MonitoringParams   // 4 个阈值
├─ biomes（#[serde(skip)]，来自 list.biomes.ron）
├─ structures（#[serde(skip)]，来自 list.structures.ron）
├─ start_planets（#[serde(skip)]，来自 start_planets/*.ron）
└─ animals（#[serde(skip)]，来自 animals/*.ron）
```

**serde 单位适配**（`src/planet/serde_with_types.rs:6-60`）：`Celsius` 把 RON 里的 °C 序列化为内部 K（+273.15），`Percent` 把 RON 里的百分数（如 `growth_speed: 140`）除以 100 存入 `f32`（`AnimalAttr.growth_speed`，`src/planet/defs.rs:242-244`）——注意 `AnimalAttr.growth_speed` 实际在模拟中**未被读取**（`animal.rs:59` 用的是全局 `params.sim.animal_growth_speed`），这是又一处“数据存在但逻辑不用”的死字段（蚂蚁/黄蜂/水母/章鱼/海星 5 个物种写了 `growth_speed: 100..150`）。`AnimalHabitat` 支持 `land` / `sea` / `biomes(["ocean","tropical-rainforest"])` 三态（`src/planet/defs.rs:278-285`）；`AnimalId` 是 `ArrayString<20>`，`evolve_from: Vec<(AnimalId, f32)>` 以权重表反向索引成 `AnimalEvolutionTable`（`src/planet/sim.rs:197-240`）。

### 5.3 配置漂移：脚本核对的实锤清单

用 Python 对 `planet.params.ron` 的 `sim` 段与 `SimParams` 字段逐键比对：**RON 126 键 vs 结构体 124 字段**，差异如下：

| 差异项 | RON 位置 | 结构体 | 后果 |
|---|---|---|---|
| `aerosol_equilibrium_target: 1.0` | `assets/planet.params.ron:33` | 无此字段 | 被 serde 忽略；代码用常量 `AEROSOL_EQUILIBRIUM_TARGET: f32 = 1.0` 写死（`src/planet/atmo.rs:26`）。改 RON 无效 |
| `fertility_increase_factor_from_nitrogen_table: [...]` | `assets/planet.params.ron:117-121` | 无此字段 | 完全未使用；氮对肥力的作用已由 `nitrogen_fertility_table` 承担 |

另外存在“有字段但无人读”的死配置：`SimParams::resource_availability_factor`（`src/planet/defs.rs:825`，全局搜索仅定义处出现）、`Settlement.kind: SettlementKind`（`src/planet/defs.rs:334`，`Aquatic`/`Shelter` 两个变体从未被赋值或读取）、`SettlementState::Deserted` 的 `pop_factor_by_settlement_state[3]=0.20` 在 `update_state` 中先被 `Deserted` 强制分支短路但 Deserted 定居点仍参与人口计算（`src/planet/civ.rs:67-70`，实际 `cap = pop × 0.20` 使 `dn = 0.001·pop·(1−5) < 0`，人口线性衰减到灭绝，行为合理但靠 `pop_factor` 间接实现）。**根因**：`SimParams`/`EventParams`/`BuildingAttrs`/`AnimalAttr` 均未加 `#[serde(deny_unknown_fields)]`，RON 多键静默通过；建议迁移时对全部规则结构加该属性并写“RON 反序列化测试”。

### 5.4 存档格式：自描述头 + rmp + zstd/gzip

**文件命名与目录**（`src/saveload.rs:12,309-315`）：扩展名 `planet`；每个存档目录（默认 `<data_dir>/saves/<星球名>`，`data_dir = dirs::data_dir()/gaia-maker`，`src/platform/native.rs:24-26,44-58`）下：手动 `000001.planet`、自动 `autosave000001.planet`，编号取 `BTreeSet` 最大值 +1（`saveload.rs:67-72`）。同名目录去重追加 ` (n)`（`:261-282`）。`check_save_files_limit` 按 `conf.autosave_max_files/manual_max_files`（默认 5/5）删除最小编号文件（`:284-307`）；`SAVE_DIRS_LIMIT` 在 native 为 false（不限存档目录数）、wasm 为 true（`src/platform/native.rs:10`、`wasm.rs:5`，新存档前弹窗让玩家删旧目录，`src/ui/saveload.rs:326-356`）。

**二进制布局**（`SaveFile::to_bytes`，`src/saveload.rs:128-143`）：

```
[u8 version_len][version utf8]            // CARGO_PKG_VERSION，如 "1.0.1"
[u8 time_len][time utf8]                  // "YYYY-MM-DD hh:mm:ss" 本地时间
[u8 name_len][name utf8]                  // 星球名（<=255 字节）
[u16 BE metadata_len][metadata rmp_named] // SaveFileMetadata{debug_mode_enabled, tutorial_state}，serde default 容错
[planet_data rmp_serde::to_vec(Planet)]   // 命名结构体紧凑 MessagePack
```

整段字节再经平台层压缩：native `zstd` level 3（`src/platform/native.rs:51-57`）；wasm `gzip`（best）+ `base64` 存 `localStorage` 键 `saves/<dir>/<file>`（`src/platform/wasm.rs:27-61`）。读档 `from_reader(reader, header_only)`（`src/saveload.rs:145-188`）：`header_only=true` 时只读头与元数据（列表/载入界面用），不读 `planet_data`；元数据反序列化失败则 warn 并回退 `Default`（`:173-179`）。

**读档一致性**：`manage_planet::Load` 读档成功后把 `metadata` 放回 `save_state.save_file_metadata`（`src/manage_planet.rs:328-332`），随后统一出口（`:382-398`）构造 `Sim::new(&new_planet, &params)`、`command.insert_resource(sim)`、替换/插入 `Planet` Resource、发 `SwitchPlanet`、切 `GameState::Running`。**未存档的状态**：`Sim` 全部字段（含 `rng`、`before_start`、`animal_evolution_table` 可由 `params` 重建）、`GameSpeed`、`CursorMode`、`WindowsOpenState`、`DisplayOpts`、`OverlayLayerKind`、`SaveState`、`UnlockedAchivements`（单独存 `saves/achivements`）、`TutorialState`（在存档元数据里，不在 `Planet` 里）。`Planet` 内的 `#[serde(default)]` 字段（`State.forestation_speed/animal_evolution/civ_prob`、`Animal.evo_exp`、`Civilization.civ_control`、`Stat.animals`、`StartPlanet.height_map/initial_buried_carbon` 等）提供**向前兼容的缺省回退**，但新增必填字段仍会让旧档 `Decode` 失败。

**版本迁移缺失的证据**：`SaveFile.version` 字段写入于 `SaveFile::new`（`src/saveload.rs:118-126`），读档时仅 `log::info!` 打印（`:91-96`），代码中无任何按版本号分支或迁移函数；`load_from` 直接 `rmp_serde::from_slice::<Planet>(&data.planet_data)`（`:97`），错误映射为 `ManagePlanetError::Decode` 弹窗（`src/manage_planet.rs:333-343`）。此外存档记录的是 `Planet`（含 `basics.origin` 等），**不记录 `Params` 版本或哈希**，旧档用新版本参数继续模拟（如作者调整 `planet.params.ron` 数值后旧档行为漂移）。这是迁移时必须补的“规则版本号 + 迁移函数链”。

**全局数据与最近存档**：`global.json` 仅存 `latest_save_dir_file: Option<(String, bool, u32)>`（`src/manage_planet.rs:19-24,96-138`），主菜单据此提供“继续游戏”；`GlobalDataChanged{app_exit_after_saved}` 用于“存档后退出”。`SaveState`（`src/saveload.rs:20-55`）持有当前子目录、`dirs: VecDeque<(SavedTime, String)>`、`manual_save_files/auto_save_files: BTreeSet<u32>`，`change_current` 时清空并从目录扫描重建两个集合。

### 5.5 平台抽象与运行环境差异

`src/platform/mod.rs` 用 `#[cfg(target_arch = "wasm32")]` 切换 `native.rs`/`wasm.rs`，统一导出 `read_data_file/write_data_file/write_savefile/read_savefile/delete_savefile/delete_save_sub_dir/save_sub_dirs/save_sub_dir_files/init_rayon/window_open/window_close/window_resize/PreferredWindowResolution/SAVE_DIRS_LIMIT`。差异点：native 用文件系统 + zstd + `rayon::ThreadPoolBuilder::build_global`（`native.rs:185-190`）；wasm 用 `localStorage` + gzip/base64、`init_rayon` 为空函数（`wasm.rs:160`，即 wasm 下 rayon 并行退化为串行或依赖单线程构建）。`--num_threads`（默认 4）同时配置 rayon 与 Bevy `TaskPoolOptions`（`src/main.rs:43-45,55,87-89`）。`asset_tar` 可选 feature 通过 `bevy_asset_tar` 从 `assets.tar.gz` 与 `addons/` 目录加载（`src/main.rs:140-176`、`src/platform/native.rs:16-22`），即**发布版通过 tar 打包资产、并通过 `addons` 目录提供 Mod 扩展**；`bevy_asset_tar` 固定在 rev `f0b7266`（`Cargo.toml:55`），`tile-geom` 未钉 rev（`Cargo.lock:4928-4930` 解析为 `ed1a575`）。

---

## 6. 渲染 / UI / 上帝交互

### 6.1 Bevy 使用边界

| 层 | 用的 Bevy 能力 | 锚点 | 不用什么 |
|---|---|---|---|
| 应用壳 | `App`、`Plugin`、`State`（`GameState{AssetLoading,MainMenu,Running}`）、`SystemSet`（`Draw/StartSim/UpdateHoverTile` 及 UI 各 set）、`Event`、`FixedUpdate`、`OnEnter/OnExit/run_if` | `src/main.rs:79-138`、`src/ui/mod.rs:108-166` | 没有物理/音频引擎之外的游戏逻辑插件 |
| 资产 | `AssetPlugin`、`bevy_common_assets`（RON/TOML loader）、`bevy_asset_loader` 集合加载、`TextureAtlasLayout`、`Assets<Mesh>/<ColorMaterial>` | `src/assets.rs:27-61,182-411` | 没有自定义 AssetLoader（文本除外：`TextLoader`、`RandomNameListLoader`） |
| 渲染 | `Camera2d` + `OrthographicProjection`、`Sprite::from_atlas_image`、`Mesh2d + MeshMaterial2d`、`AnimatedTexture` 组件 + 每 500 ms 的 `update_animation` | `src/screen.rs:111-113,226-298`、`src/draw.rs:49-55,511-530` | 没有 ECS 实体承载模拟单位；没有自定义 shader（单色靠图集下半区） |
| UI | `bevy_egui 0.33` 全部用 `egui::Window/TopBottomPanel/Slider/ComboBox/Plot/Modal`；`bevy_kira_audio 0.22` | `src/ui/*.rs`、`src/audio.rs` | 没有 Bevy UI 节点树 |
| 模拟 | **完全不用 Bevy**：`Planet`/`Sim`/`Params` 只是 `impl Resource for Planet {}`（`src/manage_planet.rs:58-61`） | `src/planet/*.rs` 不 import bevy | 没有 Schedule 内系统驱动单格逻辑 |
| 调度 | `FixedUpdate` 里挂 `manage_planet::update`（实为真实时间门控，`src/manage_planet.rs:79,160-245`）与 `achivement_save::check_periodic` | 同左 | 没有真正的固定时间步 |

### 6.2 渲染管线与“可见范围重建”

1. **相机与可见范围**：`centering` 系统处理 `Centering(pos, Option<scale>)` 事件，缩放档 `-1..2` → `1.5/1.0/0.75/0.5`，限制 Y 在 `[-TILE_SIZE, (h+1)×TILE_SIZE]`，X 环形取模；计算 `InScreenTileRange{from, to, y_to_from_not_clamped}`（屏幕四角反推格坐标并外扩 1 格，Y clamp 到地图，`src/screen.rs:226-298`）。相机位置按 UI 占用空间做偏移，并 `adjust_camera_pos` 取整防像素模糊（`:569-585`）。
2. **地表层叠**：`update_layered_tex_map`（`src/draw.rs:109-148`）对每个格计算 `ArrayVec<Biome, 9>`：本格群系 + 8 邻中 `z` 值更小（视觉上应被本格覆盖）的群系；只在 `UpdateDraw.need_update || planet.is_changed()` 时重建。`spawn_map_textures`（`:150-220`）为每个可见格、每个层叠群系、4 个角块各生成一个 `Sprite`：角块索引由 3 个邻格是否同属该群系层决定（`corner_idx`，`:532-544`：8 种布尔组合映射到 5 个拼块格编号 `0..4`），选 3×4 贴图大格中对应的 2×2 子块，非 None 叠加层时行号 +4 取单色版（`:190-194`）；`z = biome.z / 10.0`（0.3–9.5 等）。
3. **结构/城市**：`spawn_structure_textures`（`:222-315`）按 `structure` 类型选图集帧：定居点帧 = `age + (海洋 ? 6 : 0)`，非定居点固定 0，叠加层单色偏移 `+columns`；`z = 300 − y/256`（越靠南越靠前）；城市图标可选（`DisplayOpts.city_icons`）叠动物头像。
4. **动物/事件动画**：`spawn_animal_textures` 只显示 `largest_animal()`（`:317-397`）；`spawn_tile_animation_textures` 从格事件里按 `tile_event_order_key` 取最大者（Fire/核爆/出埃及/火山=90、SolarRay=95、Troop=41、Vehicle=40、War=32、Plague=31、Decadence=30、Aerosol=20、BlackDust=10，`:562-589`）播放对应 2–3 帧动画（`tile_event_texture`，`:591-645`）。每 500 ms `update_animation` 推进帧计数（Fast 每 tick 一帧，Slow 每两 tick 一帧，`:511-530`）。
5. **数据叠加层**：`OverlayLayerKind`（None/Height/AirTemperature/Rainfall/Fertility/Biomass/BuriedCarbon，`src/overlay.rs:16-27`）非 None 时，`spawn_overlay_meshes` 对每个可见格生成一个 `Mesh2d` 矩形 + 预生成的 64 级半透明 `ColorMaterial`（`alpha=0.4`，`z=800`，`src/draw.rs:461-509`、`src/overlay.rs:149-211`）；颜色映射：气温 263.15 K 起每 `50/64` K 一档（白→黄→红）、降水每 40 mm 一档、高度 ±3000 m 分别用棕白/蓝蓝渐变、肥力/100、生物量/12、埋藏碳按阈值分段非线性（`src/overlay.rs:38-106`）。
6. **重建策略**：每个 `spawn_*` 系统在 `UpdateDraw.need_update` 为真时 `despawn` 自己 `Local<Vec<Entity>>` 里的全部实体并重建（仅遍历可见范围）；`reset_update_draw` 在 `GameSystemSet::Draw` 之后清标志（`src/draw.rs:86,546-548`）。没有对象池、没有增量 patch，但可见格数通常 <1000、精灵数几千，可接受。
7. **小地图**：`ui/map.rs` 在 egui 内生成整图纹理（`map_img`，每格 3 px，10 种图层：Biome/Height/AirTemperature/Rainfall/Fertility/Biomass/BuriedCarbon/Cities/Civilizations/Structures），每 60 帧或 `NeedUpdate` 重绘；点击/拖动发 `Centering` 事件（`src/ui/map.rs:54-178`）。

### 6.3 上帝交互：`CursorMode` → `CursorAction` → `Planet` API

**输入链**：`mouse_event`（`src/screen.rs:139-224`）读取鼠标位置与 `OccupiedScreenSpace`（UI 面板占用区，`check()` 判断是否被 UI 遮挡），右键清空 `CursorMode`，中键平移发 `Centering`，滚轮缩放发 `Centering(..).scale(±1)`，左键按下/拖动发 `CursorAction{p, _drag}`。`update_hover_tile` 在 `UiWindowsSystemSet` 之后运行，计算 `HoverTile(Option<Coords>)` 并放置光标精灵（`:300-395`）。

**`CursorMode`** 10 态（`src/screen.rs:32-45`）：`Normal / Demolition / Civilize / Build(StructureKind) / TileEvent(TileEventKind) / SpawnAnimal(AnimalId) / EditBiome(Biome) / ChangeHeight(f32) / PlaceSettlement(AnimalId, CivilizationAge) / CauseEvent(CauseEventKind{Decadence, CivilWar, NuclearExplsion})`。后 4 态是调试工具专用（`Alt+F12` 打开 debug 面板，`src/ui/debug_tools.rs:127-222`），无成本校验；前 6 态是正式玩法。

**`cursor_action` 系统**（`src/action.rs:32-146`，排在 `GameSystemSet::Draw` 之前）逐条匹配：

| CursorMode | 校验 | 动作 | 成本 | 是否置脏 |
|---|---|---|---|---|
| Demolition | `structure.is_some() && !Settlement` | 清除结构 + `planet.update` | 免费 | 成功时 |
| Civilize | `gene_point ≥ 300` 且有可取动物（最大体型优先） | 已有该文明 → 直接放石器定居点；否则弹 `Dialog::Civilize` 确认 → `planet.civilize_animal` | `GenePoint(300)` | 是 |
| Build(kind) | `planet.buildable(attrs)`（剩余电力 ≥ `-power` 且材料 ≥ cost） | `placeable(p)`（格空）→ `planet.place` | `Material(cost)` + 占用电力 | 是 |
| TileEvent(kind) | `res.enough_to_consume(tile_event_costs[kind])` | `planet.cause_tile_event` | 见 §4.2 | 成功时 |
| SpawnAnimal(id) | 该体型槽为空且 `gene_point ≥ cost` | `spawn_animal`：扣基因点，放 `Animal{n:0.1}` | `GenePoint(cost)` | 是 |
| EditBiome / ChangeHeight / PlaceSettlement / CauseEvent | 无 | 直接改世界/触发事件 | 免费（调试） | 是 |

**成本与提示**：`cursor_mode_lack_and_cost`（`src/action.rs:160-200`）统一返回 `Vec<(bool 是否不足, Cost)>`，被 `ui/indicators.rs` 的“当前工具指示器”（红字标不足）与 `ui/hover_tile_tooltip.rs` 的“not enough”悬浮提示共用——**校验逻辑与 UI 展示同源**。`Cost` 枚举三态 `Power(f32,u32) / Material(f32) / GenePoint(f32)`（`src/planet/defs.rs:1018-1024`），但 `Resources::consume(Cost::Power)` 是 `todo!()`（`src/planet/resources.rs:48`），`ui/help.rs:229` 对 `Cost::Power` 也是 `todo!()`——因为当前所有 `tile_event_costs` 都只用 Material/GenePoint，`Cost::Power` 是半成品（建筑/太空建筑的电力是“占用”而非“消耗”，走 `buildable` 检查）。

**“不推进周期的刷新”**：`place/demolition/build_space_building/demolish_space_building/cause_tile_event/change_height` 都会在改完世界后调用 `planet.update(sim, params)`（`src/planet/action.rs:21-103`、`src/planet/debug.rs:126-130`），立刻重算 `domain`、`working_buildings`、`power/used_power/solar_power` 和基因点收入；但温度/降水/生物量等要到下一周期 `advance` 才变。因此暂停态下玩家能看到电力余量与建筑图标立刻变化，但气候/生物量不变。

**新星球与教程**：`NewPlanetState`（`src/ui/new_planet.rs:16-44`）支持 6 种预设（从 `params.start_planets` 读）+ Custom（5 个滑条：太阳常数 500..2000、高差 1000..15000、水量 0..100%、氮 0..100%、CO₂ 0..100%，`assets/planet.params.ron:386-392`）；`start()` 组装 `StartParams` 发 `ManagePlanet::New`（`new_planet.rs:169-198`）。教程星球 `origin=="tutorial"` 时 `ManagePlanet::New` 额外给 `material=8e5` 并初始化 `TutorialState`（`src/manage_planet.rs:293-296`）；教程 17 步 `TutorialStep::ORDER`（Start→Power→Fertilize→BuildOxygen→WaitOxygen→Carbon→Animal→Civilize→ControlCiv→OrbitalMirror→Complete，`src/tutorial.rs:130-148`）的清单项全部复用 `Requirement::check`（`:195-252`）；教程前 7 类步骤把全局 `CIVILIZEABLE` 置 false 禁止自然文明化（`:74-85`）。

### 6.4 设置与音频（简要）

`Preferences` 修改 `Conf` 并发 `ConfChange` 写回 `conf.toml`（`src/conf.rs:31-41`）；`audio.rs` 用 `bevy_kira_audio` 双通道（SE/BGM），`SoundEffectPlayer` 带优先级与“若正在播则不打断”（`play_if_stopped`，滑条拖动音效防抖），BGM 按 `MusicItem` 列表在主菜单/星球间切换（`src/audio.rs:44-92,194-221`）。`Conf.slow_speed_sim_duration_ms=250`、`medium=100` 决定慢/中速的推进间隔；`Fast` 速度用 `delay_counter` 在帧率 >50 时累计延迟、>100 时退化为 `medium/2` 间隔（`src/manage_planet.rs:197-211`）。

---

## 7. 关键数据结构字段表、可迁移模式与避坑清单

### 7.1 核心数据结构字段表（补充主报告 APPENDIX 未展开的字段语义）

**`Tile`（`src/planet/mod.rs:54-74`，存档，13 字段）**

| 字段 | 类型 | 单位/范围 | 语义 | 写入方 |
|---|---|---|---|---|
| `biome` | `Biome` (u8) | 10 枚举 | 群系 | 初始化、`water`（海平面）、`biome`（相变）、`tile_event`/`geological`（灾后置 Rock） |
| `structure` | `Option<Structure>` | 7 变体 | 建筑或定居点（互斥：一格只能有一个结构） | 玩家、`civilize_animal`、`spread_settlement`、事件清除 |
| `animal` | `[Option<Animal>; 3]` | 按体型 | 每体型一个槽，`n∈[0,1]` | `sim_animal`、事件清空 |
| `height` | `f32` | m | 海拔（相对基准面） | 地形生成、火山抬升、太阳射线挖低、调试改高度 |
| `biomass` | `f32` | kg/m² | 植被密度 | `sim_biome`、火/核爆/太阳射线/火山 |
| `fertility` | `f32` | % | 土壤肥力 | `sim_biome`、海平面切换 ×0.2 |
| `temp` | `f32` | K | 气温 | `heat_transfer`、`Snowball` 初始条件 |
| `sea_temp` | `f32` | K | 海水温度（非海格 NaN 哨兵） | `heat_transfer` |
| `rainfall` | `f32` | mm/周期 | 降水 | `water` |
| `vapor` | `f32` | mm | 水汽 | `water`（即 `sim.vapor`） |
| `buried_carbon` | `f32` | Mt | 埋藏碳（化石燃料储量） | 初始化、`sim_biome` 埋藏、碳捕获器、火山、太阳射线、`consume_buried_carbon` |
| `ice` | `f32` | m | 冰厚 | `snow_calc` |
| `tile_events` | `TileEvents` | SmallVec 4 | 格事件槽 | 事件系统、玩家 |

**`Settlement`（`src/planet/defs.rs:325-336`，`Copy`，9 字段）**

| 字段 | 类型 | 语义 | 谁改 |
|---|---|---|---|
| `id` | `AnimalId` | 所属文明（物种 id，一个物种最多一个文明） | 创建时 |
| `age` | `CivilizationAge` | 时代 | `tech_exp` 升降代、`spread_settlement` 科技传播、载具殖民 |
| `pop` | `f32` | 人口 | Logistic、瘟疫、战斗、`Settlement::default` |
| `tech_exp` | `f32` | 科技经验（可负） | `tech_exp` 函数 |
| `str` | `f32` | 军力 | `sim_settlement_str`、`spawn_troops`、战斗 |
| `biomass_consumption` | `f32` | Mt/周期 生物量消耗 | `process_settlement_energy` |
| `state` | `SettlementState` | 4 态 | `update_state`、`change_state_after_bad_event`、`sim_decadence` |
| `kind` | `SettlementKind` | Normal/Aquatic/Shelter（**未使用**） | — |
| `since_state_changed` | `u16` | 距上次状态变化周期数（饱和加） | `change_state` 清零、每周期 +1 |

**`Sim` 场字段语义表**（补充 §1.1，`src/planet/sim.rs:11-76`）：

| 字段 | 布局 | 单位 | 消费方 | 产出方 |
|---|---|---|---|---|
| `insolation` | `Array2d<f32>` | W/m² | `heat_transfer` | `calc_insolation`（缓存） |
| `atemp` / `atemp_new` | `Array2d<f32>`×2 | K | `heat_transfer`、`water`（蒸发） | 6 次子迭代 swap |
| `stemp` | `Array2d<f32>` | K | 海温扩散 | 从 `tile.sea_temp` 拷贝 |
| `atmo_heat_cap` / `sea_heat_cap` | `Array2d<f32>` | J/K | 热迭代、海气交换 | `heat_transfer` 每周期重算 |
| `albedo` | `Array2d<f32>` | 0..1 | 热迭代 | `heat_transfer` |
| `vapor` / `vapor_new` | `Array2d<f32>`×2 | mm | `water` | 4 次子迭代 swap |
| `humidity` | `Array2d<f32>` | mm | `biome`（肥力/生物量上限） | `water` |
| `fertility_value_and_effect` | `Array2d<(f32,f32)>` | % / 增量 | `biome` | `biome` 内部两段 |
| `diff_biomass` | `Array2d<f32>` | kg/m² | `biome`、`civ`（`update_state` 判定生物量下降） | `biome` |
| `domain` | `Array2d<Option<(AnimalId,f32)>>` | 文明势力 + 权重（邻格为该定居点 pop） | `biome`（增长 ×0.24）、`civ_energy`（化石源归属）、`animal`（文明化禁止） | `update_civ_domain`（周期初 + 玩家操作后） |
| `energy_eff` | `Array2d<f32>` | 效率 | `civ`（废弃判定）、`war`（军力基数） | `process_settlement_energy` |
| `settlement_cr` | `Array2d<f32>` | 0..1 | `civ_energy`、`spread_settlement`、`advance_vehicle` | `update_civ_energy` |
| `biomass_consumption` | `Array2d<f32>` | Mt | `biome`（扣生物量）、成就 `Deforestation` | `calc_biomass_consumption_dist_by_settlements` |
| `energy_hydro_geothermal` | `Array2d<f32>` | GJ/格 | `process_settlement_energy` | `update_civ_energy` |
| `energy_wind_solar` | `f32` | GJ/格 | 同上 | `update_civ_energy` |
| `civ_sum` | `CivSum(HashMap)` | 见 `CivSumValues` | `civ_energy`、`civ`、`tile_event`（载具）、`war` | 每周期 `reset` 后累加 |
| `war_counter` | `FnvHashMap<u32,u32>` | 交战中格数 | `event::advance`（内战结束） | `tile_event::advance` |
| `war_target_settlements` | `HashMap<AnimalId,(f32,Coords)>` | 目标评分与坐标 | `war::choose_target` | `war::update_target_settlements` |
| `working_buildings` | `FnvHashMap<BuildingKind,u32>` | 数量 | `buildings::advance`、`update` | `buildings::update_working_buildings` |
| `animal_evolution_table` | `HashMap<AnimalId,(Vec,WeightedIndex)>` | 反向进化索引 | `sim_animal` | `Sim::new` |
| `rng` | `SmallRng` | — | 动物、文明、事件、火山、载具 | `misc::get_rng()`（**不存档、不可复现**） |
| `before_start` | `bool` | — | `biome`（预热期 0.5 转移概率） | `Planet::new` 置 true（`src/planet/new.rs:100` 之后未复位；正式运行靠 `ManagePlanet` 统一出口重新 `Sim::new` 才回到 false，`src/manage_planet.rs:388`） |

### 7.2 端到端调用链（新增 3 条，主报告 §1.5 之外）

**链 A：玩家建造“造雨机”→ 降水 → 生物量**

```
toolbar::build_menu 点击 → *cursor_mode = CursorMode::Build(Rainmaker)          [src/ui/toolbar.rs:269-275]
→ mouse_event 左键 → EventWriter<CursorAction> 发 {p}                          [src/screen.rs:206-214]
→ cursor_action: buildable(params.structures[Rainmaker]) 检查电力/材料           [src/action.rs:77-85]
   → planet.placeable(p) → planet.place(p, Rainmaker, sim, params)             [src/planet/action.rs:21-29]
      → map[p].structure = Some(Rainmaker); res.material -= 100
      → planet.update(sim, params)                                             [src/planet/mod.rs:154-167]
         → buildings::update: working_buildings[Structure(Rainmaker)] += 1; used_power += 10
   → update_draw.update(); se_player.play("build")
→ [下一周期] Planet::advance                                                   [src/planet/mod.rs:135-151]
   → water::advance_rainfall_calc: 该格 vapor_new = Vapor{5000}/360 ≈ 13.9 mm/天 [src/planet/water.rs:85-86]
   → 4 次子迭代向四邻扩散 → rainfall = vapor × 360 → humidity                  [src/planet/water.rs:74-126]
   → biome::sim_biome: max_biomass_humidity_table(humidity) ↑ → diff_biomass > 0 [src/planet/biome.rs:296,136-165]
   → atmo.remove_carbon(Δ×density_to_mass) 成功 → biomass ↑、O₂ ↑              [src/planet/biome.rs:172-176]
   → manage_planet::update 按 refresh_frame 置 UpdateDraw → spawn_map_textures 重建 [src/manage_planet.rs:235-243]
```

**链 B：核战 → 核爆 → 碳/气溶胶 → 气候与文明**

```
sim_civs → cause_random_events (cycles%10==4) → war::cause_war_random           [src/planet/civ.rs:314-321]
→ 某文明 most_advanced_age ≥ Atomic 且 random_bool(nuclear_war_prob[age] × agg) 
   → events.start_event(War{NuclearWar}, duration=10000)                       [src/planet/war.rs:90-117]
→ [后续每周期] event::advance → war::sim_war                                   [src/planet/event.rs:93-95, src/planet/war.rs:120-149]
   → 对每个 age≥Industrial 的定居点 random_bool(0.01) → insert NuclearExplosion{10} [src/planet/war.rs:136-148]
→ [下一周期] tile_event::advance: 每周期 biomass -= biomass×0.04; atmo.aerosol += 0.0004; 清定居点/动物 [src/planet/tile_event.rs:159-178]
→ heat_transfer::advance: cloud_amount = aerosol_cloud_table(aerosol) → cloud_albedo/cloud_green_house [src/planet/heat_transfer.rs:37-48]
→ biome: Fire/核爆格群系转移概率 1.0 → Rock                                   [src/planet/biome.rs:249-263]
→ war.rs: progress > 16 后 ceased=true；10 周期后 tile_events 移除核爆         [src/planet/war.rs:132-134, src/planet/tile_event.rs:174-177]
```

**链 C：存档 → 读档 → 恢复运行**

```
toolbar::game_menu "save" → ManagePlanet::Save{auto:false}                      [src/ui/toolbar.rs:361-367]
→ manage_planet 系统（Update, before Draw）                                    [src/manage_planet.rs:80-85,307-320]
   → saveload::save_to(planet, save_state, auto)                               [src/saveload.rs:57-85]
      → rmp_serde::to_vec(planet) → SaveFile::new(...).to_bytes()              [src/saveload.rs:58-65,128-143]
      → platform::write_savefile → zstd level 3 写 saves/<dir>/000001.planet   [src/platform/native.rs:44-58]
      → global_data.latest_save_dir_file = Some(...); check_save_files_limit   [src/manage_planet.rs:309-312]
读档：ManagePlanet::Load{sub_dir,auto,n} → saveload::load_from                 [src/manage_planet.rs:321-345]
   → SaveFile::from_reader(false) → rmp_serde::from_slice::<Planet>(planet_data) [src/saveload.rs:87-99,145-188]
   → 统一出口：Centering(地图中心) → Sim::new(&new_planet,&params) → insert_resource(sim) [src/manage_planet.rs:382-398]
   → 替换 Planet → SwitchPlanet 事件 → NextState(Running) → start_sim 置 UpdateDraw [src/manage_planet.rs:156-158]
```

### 7.3 可迁移到自研 WorldBox-like 的气候/文明引擎模式

**模式 A：查表一维响应函数库（`linear_interpolation`）**
- 机制：所有环境/生态响应都写成 `Vec<(f32,f32)>` 折线，`linear_interpolation(table, x)` 越界钳制到首尾（`src/planet/misc.rs:4-27`）；RON 里以人类单位（°C、%、ppm）书写，经 `serde_with` 类型适配。
- 为什么有效：策划可调、可读、无需重编译；在 8192 格 × 6 子步 × 数十张表的规模下，线性插值比任何物理公式都快且行为单调可控。
- 迁移骨架：

```rust
fn interp(table: &[(f32, f32)], x: f32) -> f32 {
    if x <= table[0].0 { return table[0].1; }
    let last = table[table.len() - 1];
    if x >= last.0 { return last.1; }
    let i = table.partition_point(|&(t, _)| t < x) - 1;
    let (x0, y0) = table[i]; let (x1, y1) = table[i + 1];
    y0 + (y1 - y0) * (x - x0) / (x1 - x0)
}
```

- 代价：查表是分段线性，曲线拐点处导数不连续；表越长插值越慢（线性扫描 O(n)，表 >32 项应改二分或预烘 256 格采样数组）。原实现 `for i in 0..len-1` 线性扫描（`misc.rs:14-24`），最多 10 项时无所谓，若表变大需改二分。

**模式 B：能量平衡气候 + 温室/反照率双通道**
- 机制：`T_new = T + [(1−α)S·A + G_geo − σT⁴·A·(1−G)]·Δt/C + 扩散 + 热源`；`α` 来自群系表与云（平方和开方），`G` 来自 CO₂ 分压与云量查表再按海拔衰减；6 次子步；海洋独立慢层与海气交换（`src/planet/heat_transfer.rs:53-159`）。
- 为什么有效：单一标量场 `temp` 就能驱动蒸发→降水→肥力→生物量→文明，且玩家工具（轨道镜改 `S`、气溶胶改云量、黑尘改 `α`、CO₂ 改 `G`、加热器加 `Q`）全部落到同一公式的不同项，叙事一致。
- 迁移要点：保留“太阳常数倍率 + 反照率表 + 温室表 + 海拔衰减 + 4 邻扩散 + 热容”；若要加风带/洋流，把 4 邻扩散替换为“按纬度方向权重”的 8 邻模板；子步数按 `max(显式扩散稳定条件)` 推导（显式扩散 4 邻稳定要求 `k ≤ 0.25`；原实现 `0.5×0.30=0.15` 安全，但子步 6 次只是为辐射步长而非扩散[推断]）。
- 代价：`T⁴` 辐射项在低温时几乎不散热、高温时极敏感，需要 `Δt` 足够小否则振荡；原实现把 `Δt=14400 s` 固定，靠 6 子步与热容保证稳定。

**模式 C：碳—生物量—氧四账本**
- 机制：`Atmosphere.mass[GasKind]`（Mt）为唯一真实账本；`biomass` 增长从大气扣碳（`remove_carbon` 需成功才长）、衰减按 `ratio(O₂,CO₂)` 决定释放/埋藏；`buried_carbon` 供化石能源燃烧释放回大气；土壤肥力变化与大气氮挂钩（`src/planet/atmo.rs:89-105`、`src/planet/biome.rs:167-186`、`src/planet/civ_energy.rs:286-303`）。
- 为什么有效：只有 4 个量（CO₂、O₂、N₂、埋藏碳）加一个生物量场，却形成“光合固碳—呼吸/燃烧释放—地质埋藏—化石燃料”的完整循环，玩家能制造“工业革命 → 全球变暖”“核冬天 → 光合停止”“植树固碳”等剧本。
- 迁移要点：所有碳交换走带化学计量比的函数（44/12、44/32），禁止散落的 `mass += x`；给每笔交换加可选账本日志便于调试守恒。

**模式 D：6×6 能源矩阵 + 双效率档贪心分配 + 生态冲击系数**
- 机制：见 §3.2；`demand = pop × energy_demand_per_pop[age]`，供给按 `min(限供×供给, 限需×需求×控制权重)` 拆高效/普通两档，按效率降序贪心填满，Biomass 兜底，`energy_eff = demand/Σ(eff_i/效率_i)` 决定定居点存亡，`biomass_consumption = Σ impact_i·consume_i / factor` 回写生态。
- 为什么有效：用一个 O(6 log 6) 的排序贪心替代了真实电网/产业链模拟，同时保留“时代解锁能源、控制滑条让玩家当政策工具、生态冲击反噬”三件事。
- 迁移骨架：`struct EnergyMatrix { limit: [[f32;6];6], waste: [[f32;6];6], eff: [[f32;6];6], high_eff: [[f32;6];6], impact: [f32;6], required: [f32;6] }` + `fn allocate(supply: [f32;6], demand: f32, age: usize, control: [f32;6]) -> (consume, eff)`；迁移到 WorldBox-like 时把 `age` 换成“聚落等级”，把 6 能源换成粮食/木材/石料/矿石/煤炭/魔法等即可。
- 代价：没有存量约束（化石供给每周期按剩余碳重算，核能凭空给），文明一旦进入 Atomic 很难衰落；若要更硬核需给能源加“开采速率/储量/运输距离”。

**模式 E：格子槽位 + 全局事件表的轻量实体**
- 机制：`Tile{structure: Option<_>, animal: [Option<_>;3], tile_events: SmallVec<[_;4]>}` + `Events(Vec<EventInProgress>)`；格事件按 `kind()` 去重，全球事件按 kind 每周期分派一次。
- 迁移：WorldBox-like 里“国家/军队/灾害”都可以用“格槽 + 事件槽”起步，不必一开始就 ECS 逐单位；等需要可见个体寻路/战斗时再把 `Troop`/`Vehicle` 升级为轻量代理池（带 id、位置、目标、速度），见主报告 `notes/rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md`。

**模式 F：确定性与时间步（迁移时必改）**
- 原实现用 `Time<Real>` 自门控（`src/manage_planet.rs:160-245`）、`get_rng()` 用 `thread_rng` 派生（`src/planet/misc.rs:155-158`）、并行群系转移每格 `get_rng()`（`src/planet/biome.rs:196`）、`Sim.rng` 不存档（`src/planet/sim.rs:97`），因此**不可复现、不可回放、不可联机同步**。
- 迁移方案：`WorldSeed: u64` 入档；每周期每阶段的随机流用 `hash(seed, cycle, stage_id, tile_index)` 的确定性 PRNG（如 `SplitMix64`/`ChaCha8Rng::seed_from_u64`）；固定 `dt` 累加器（`Time<Fixed>` 或自维护 `accumulator: Duration`），渲染节流独立于模拟步长；并行闭包内只允许“格索引 → 确定性子流”的随机数。

**模式 G：存档 = 世界快照 + 自描述头 + 规则版本**
- 机制：`SaveFile{version,time,name,metadata,planet_data}`，`metadata` 存会话级状态（调试开关、教程进度），`Planet` 存世界；`Sim` 不存。迁移时把 `GAME_VERSION` 换成 `schema_version: u32` + `params_hash: u64`，读档时走 `migrate(v_old → v_new)` 链（逐版本 serde 中间结构），并拒绝 `params_hash` 不匹配的存档或提示“规则已更新，存档以新参数运行”。

### 7.4 避坑清单（全部带实锤锚点与触发条件）

| # | 坑 | 锚点 | 触发条件/后果 | 正确做法 |
|---|---|---|---|---|
| 1 | `FixedUpdate` 中用 `Time<Real>` 门控，步长不固定 | `src/manage_planet.rs:79,160-245` | 帧率波动→周期推进频率波动；Fast 档 `delay_counter` 逻辑使速度随帧率漂移 | `Time<Fixed>` 或固定 `dt` 累加器；渲染节流独立 |
| 2 | `Sim.rng` 不存档 + `get_rng()` 用 `thread_rng` 派生 | `src/planet/sim.rs:97`、`src/planet/misc.rs:155-158` | 读档后随机序列不同，回放/复现不可能 | 世界种子 + 按 `(cycle, stage, tile)` 哈希的确定性 RNG |
| 3 | 并行闭包内每格 `get_rng()` | `src/planet/biome.rs:196` | 每格建 RNG（`thread_rng` 系统调用级开销）+ 线程调度影响结果 | 并行闭包用格索引哈希出的确定性 RNG |
| 4 | 同一 `OnceLock` 两次 `get_or_init` + 选表反向 | `src/planet/civ.rs:176-197` | `settlement_state_change_weight_table_decrease` 永远不生效，生物量下降不改变状态转移概率 | 每表独立缓存或预构建进 `Sim`；写分支单测 |
| 5 | `ConstantDist` 区间写成 `mean-d..=mean-d` | `src/planet/misc.rs:118-121` | 火灾灭绝阈值恒 0.15（应为 0.15..0.35）、太阳射线挖深恒 25 m（应为 25..35 m） | 改为 `mean-d..=mean+d` 并加分布单测 |
| 6 | 核爆释放碳漏乘 `burned_biomass` | `src/planet/tile_event.rs:162-167` | 每周期释放碳恒为 `tile_area×1e-9`，与烧掉的生物量无关（约小 1–2 个数量级） | `let burned_mass = density_to_mass * burned_biomass;` |
| 7 | 碳捕获器重复补氧 | `src/planet/buildings.rs:111-122` + `src/planet/atmo.rs:89-100` | `remove_carbon` 已补 1.375×碳质量氧，`buildings.rs` 又补 2.667×碳质量，总氧超化学计量 1.5 倍 | 只调用 `remove_carbon`，删除二次补氧 |
| 8 | `Cost::Power` 两处 `todo!()` | `src/planet/resources.rs:48`、`src/ui/help.rs:229` | 一旦给事件配置 `Power` 成本，运行即 panic | 用 `Result`/穷尽 match 或在 `consume` 中实现功率扣除 |
| 9 | 配置未知键被静默忽略 | `assets/planet.params.ron:33,117-121` vs `src/planet/defs.rs:630-882` | `aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table` 改了无效；拼错键不报错 | `#[serde(deny_unknown_fields)]` + RON 解析测试 |
| 10 | 死配置/死字段堆积 | `resource_availability_factor`（`defs.rs:825`）、`Settlement.kind`（`defs.rs:334`）、`AnimalAttr.growth_speed`（`defs.rs:244`）、`SettlementState::Deserted` 特判、`completed_events`（`event.rs:73,120`） | 策划以为在调参，实际无效；读代码误判机制 | 定期 grep 引用计数；CI 加 `dead_code` 告警或配置 schema 校验 |
| 11 | 存档无版本迁移 | `src/saveload.rs:90-98`、`manage_planet.rs:333-343` | 任何 `Planet` 字段变更使旧档 `Decode` 失败；`params` 变更使旧档行为漂移 | `schema_version` + 迁移链 + `params_hash` |
| 12 | `save_state.save_file_metadata` 存于 `SaveState` 而非 `Planet` | `src/saveload.rs:20-27,109-115`、`manage_planet.rs:328-332` | 新建存档时元数据默认，调试模式/教程进度与存档绑定但不在世界对象内；切换存档时由 `change_current` 重置 | 明确“世界状态 / 会话状态”边界，读档时整体替换会话状态 |
| 13 | `NaN` 哨兵 | `src/planet/heat_transfer.rs:141,150` | 非海格 `sea_temp=NaN`，任何未先判 `is_nan` 的算术传播 NaN；序列化 NaN 依赖 rmp 支持 | 用 `Option<f32>` 或 `0.0` + `sea_heat_cap>0` 判断 |
| 14 | 半周期滞后的隐式契约 | `src/planet/mod.rs:141,148`、`src/planet/civ_energy.rs:8-88,226-236` | 文明能源/拥挤度用上周期环境，生物量效率用本周期；改阶段顺序会悄悄改变行为 | 显式拆分 `Sim` 的“上周期快照”字段或写明阶段依赖文档 |
| 15 | 预热 `before_start` 未复位 | `src/planet/new.rs:100-117` | 若未来直接复用 `Planet::new` 里的 `Sim` 而不重建，群系转移概率永远是 0.5 | 预热结束 `sim.before_start = false` |
| 16 | `Planet::new` 预热序列中的无操作三行 | `src/planet/new.rs:95-97` | `water_volume` 读出→置 0→写回，无效果；疑似遗留调试代码 | 删除或注明意图 |
| 17 | 火山气体释放写在 9 格循环之后、中心格抬升翻倍、海拔 >10000 m 只抬 1% | `src/planet/geological_event.rs:48-91` | 当前顺序正确（aerosol/CO₂ 各加一次）；但抬升规则是经验硬编码，人工火山 `power=20..40` 时中心格一次可抬 4–16 m/周期，参数调大易造成地形尖峰 | 给抬升加上限曲线并写单测 |
| 18 | 随机事件轮盘硬编码相位 | `src/planet/civ.rs:314-324`、`src/planet/war.rs:5,211`、`src/planet/exodus.rs:5` | 频率与相位散落各文件，改一个周期要全局搜 `cycles %`；多事件同周期触发时顺序依赖 | 集中 `TickSchedule` 表 `(name, interval, offset)` |
| 19 | `spread_settlement` 复制母城全部字段 | `src/planet/civ.rs:260-263` | 新定居点继承 `str`/`biomass_consumption`，开局即带满军力；`biomass_consumption` 当周期会被覆盖，`str` 不会 | 显式列出新定居点字段，军力按 `pop×energy_eff×0.01` 重置 |
| 20 | 自动化测试缺失 + CI 只跑 `cargo test`（0 测试） | `.github/workflows/ci.yml`（主报告已引） | 上述 1–19 类缺陷均无回归保护 | 为每个查表/公式/状态机/存档写小单测，用黄金样本快照测试 150 周期预热结果 |
| 21 | 教程全局 `CIVILIZEABLE` 原子布尔 | `src/tutorial.rs:11,63-90`、`src/planet/animal.rs:238-240` | 非教程存档时每帧被 `update_tutorial` 置 true，但若教程进行中切到别的存档会污染全局模拟 | 把教程开关放进 `Planet.state` 或每存档 `Sim` |
| 22 | `UpdateDraw` 既是 Resource 又 `add_event` 但无发送者 | `src/draw.rs:12-15,69-70` | 注册的事件从未被 `EventWriter` 发送，属死代码；脏标记实际靠 `ResMut<UpdateDraw>` | 删除事件注册或统一成事件驱动 |
| 23 | 渲染全量重建无对象池 | `src/draw.rs:150-220,222-315` | 每次置脏 despawn 全部可见精灵再 spawn（几千实体），高刷新率下产生 Bevy 实体 churn | 对象池/复用 Entity + 仅更新变化格的 Sprite；或改成网格 tilemap 材质 |
| 24 | 并行结果与串行一致性依赖“每格独立写” | `src/planet/heat_transfer.rs:53-102` 等 | 并行闭包若误用全局账本会数据竞争（Rust 借用检查已挡），但 `tile_events` 的插入顺序在并行段不存在（事件阶段串行）——目前安全[推断] | 明确约定：跨格/全局状态只在串行段修改 |

### 7.5 二次深挖新增锚点核对表（摘要）

- 模拟内核：`src/planet/mod.rs:54-74`（Tile）、`:118-151`（Planet/advance）、`:153-167`（update）、`:174-188`（经纬度/海拔）；`src/planet/sim.rs:10-76`（Sim 32 字段）、`:78-144`（new/换算/坐标）、`:159-240`（CivSum/AnimalEvolutionTable）；`src/planet/new.rs:6-119,122-153`；`src/planet/map_generator.rs:16-53`；`src/planet/misc.rs:4-172`。
- 气候碳循环：`src/planet/heat_transfer.rs:7-228`；`src/planet/water.rs:7-162`；`src/planet/atmo.rs:9-141`；`src/planet/biome.rs:9-362`；`src/planet/initial_conditions.rs:5-28`；`assets/planet.params.ron:1-198`；`assets/biomes/list.biomes.ron:1-142`。
- 文明引擎：`src/planet/civ.rs:10-515`；`src/planet/civ_energy.rs:7-303`；`src/planet/animal.rs:8-292`；`src/planet/exodus.rs:5-154`；`assets/planet.params.ron:199-311`。
- 事件灾害：`src/planet/tile_event.rs:4-346`；`src/planet/event.rs:5-145`；`src/planet/war.rs:5-558`；`src/planet/plague.rs:7-155`；`src/planet/decadence.rs:9-160`；`src/planet/geological_event.rs:3-115`；`src/planet/report.rs:10-172`；`src/planet/stat.rs:7-97`；`src/planet/monitoring.rs:3-46`；`src/planet/achivement.rs:6-202`；`src/planet/defs.rs:168-221,519-570,884-1000`；`assets/planet.params.ron:313-385`。
- 数据/存档：`src/assets.rs:27-411`；`src/text_assets.rs:42-264`；`src/conf.rs:31-110`；`src/saveload.rs:12-341`；`src/manage_planet.rs:19-399`；`src/platform/native.rs:10-190`；`src/platform/wasm.rs:5-160`；`src/platform/client.rs:9-90`；`src/achivement_save.rs:24-142`；`assets/structures/list.structures.ron:1-75`；`assets/start_planets/*.start_planet.ron`；`assets/animals/*.animal.ron`；`assets/default.conf.toml:1-20`。
- 渲染/UI/交互：`src/main.rs:40-176`；`src/screen.rs:32-599`；`src/action.rs:12-200`；`src/draw.rs:9-656`；`src/overlay.rs:16-211`；`src/ui/mod.rs:46-388`；`src/ui/toolbar.rs:19-424`；`src/ui/control.rs:18-297`；`src/ui/new_planet.rs:16-297`；`src/ui/indicators.rs:17-389`；`src/ui/hover_tile_tooltip.rs:12-58`；`src/ui/debug_tools.rs:11-245`；`src/ui/map.rs:16-180`；`src/ui/stat.rs:327-464`；`src/ui/space_buildings.rs:14-140`；`src/tutorial.rs:9-282`；`src/text.rs:5-108`。

---

**（全文完：上册 §0–§2 见 `DEEP_DIVE_climate_civ_engine.md`，中册 §3–§4 见 `DEEP_DIVE_climate_civ_engine_part2.md`，摘要见 `DEEP_DIVE_climate_civ_engine_SUMMARY.md`）**
