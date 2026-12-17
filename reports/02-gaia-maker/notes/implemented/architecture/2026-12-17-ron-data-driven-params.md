# Agent Note: RON 多文件数据驱动 + serde 适配层是内容扩展的主通道

Status: implemented

## Problem

Gaia Maker 的“内容量”体现在 6 个初始星球、20 种动物、10 个群系、7 类建筑、8 种太空建筑、3 张能源矩阵、上百个物理/文明参数、2 种语言文案；若这些硬编码在 Rust 里，每加一个动物/星球都要改枚举、分支、编译。另一方面，内存中的模拟又需要强类型、无堆分配的枚举与单位统一的浮点数（温度用开尔文、百分比用 0..1）。项目需要一种“作者写人类可读数据、引擎用紧凑类型”的双向映射，以及统一的资产加载流程。

## Decision

- **多文件 RON 资产 + 运行时合并**：`AssetsPlugin` 用 `bevy_common_assets` 的 `RonAssetPlugin` 注册 `params.ron`、`biomes.ron`、`structures.ron`、`start_planet.ron`、`animal.ron` 五类资产（`src/assets.rs:29-39`），再用 `bevy_asset_loader` 的 `AssetCollection` 加载（`:132-146`）。`create_assets_list`（`:182-411`）把 `planet.params.ron` 的主参数、各群系/建筑列表、`start_planets` 目录下所有 `*.start_planet.ron`、`animals` 目录下所有 `*.animal.ron` 合并进一个 `Params` 资源（`src/planet/defs.rs:573-589` 中 `biomes/structures/start_planets/animals` 标了 `#[serde(skip)]`，由代码填充）。动物 ID 直接取自文件名 `animals/<id>.animal.ron`（`src/assets.rs:299-317`），长度 ≤20（`AnimalId = ArrayString<20>`，`src/planet/defs.rs:19`）。
- **类型驱动解析**：枚举用 `strum`（`EnumString`/`AsRefStr`/`EnumIter`/`EnumDiscriminants`）与 `serde(rename_all="kebab-case"/"snake_case")` 及 `Serialize_repr/Deserialize_repr`（`src/planet/defs.rs:68-88,140-234,372-379`）；`Celsius`/`Percent` 自定义 `SerializeAs/DeserializeAs` 在 RON 中允许 `°C` 与百分数写法、反序列化时校验有限（`src/planet/serde_with_types.rs:6-60`）；`#[serde(default)]` 让新增可选字段兼容旧档与旧配置文件（`src/planet/defs.rs:44-50,291-292,1061-1083`）。
- **默认配置与本地化同样资产化**：`assets/default.conf.toml` 由 `ConfPlugin` 作为 TOML 资产加载，用户 `conf.toml` 不存在时回退（`src/conf.rs:43-56`）；文本按 `assets/text/{en,ja}/*.toml` 目录加载，`text_assets.rs` 将嵌套表拍平为 `a/b/c` 键并支持 `{$var}` 模板（`src/text_assets.rs:88-164`），`t!` 宏全局取词；`RandomNameList` 以 `*.random_name_list` 文件加载（`:226-264`）。
- **资源加载与图集布局同源**：`assets.rs` 除了合并参数，还依据 `StructureAttrs{width,height,columns,rows}`（`assets/structures/list.structures.ron`）为每种设施生成 `TextureAtlasLayout`（`src/assets.rs:261-274`），群系固定 3×3 角块布局（`:242-255`），动物 3×2 帧（`:320-358`）。所以新建设施/动物只改 RON + 放 PNG + 加文案即可显示。

## Alternatives considered

- **单一巨型 RON/JSON 配置文件**：实现最简单、无合并步骤、可整体校验。被否原因：内容作者并行编辑易冲突；新增动物需要改大文件；无法按文件名自动派生 `AnimalId`；资产热替换/打包困难。多文件合并让“加内容=加文件”，代价是启动时集中构造 `Params`（`create_assets_list` 在 `OnExit(AssetLoading)` 一次执行）。
- **在代码中定义配置（`const` 结构 / builder）**：类型最安全、无解析失败。被否原因：调参、翻译、加内容都要重编译；winit/wasm 双端都要带上全部数据；与“玩家可自定义星球”的设计冲突（`custom_planet` 参数也在 RON 里，`assets/planet.params.ron:385-392`、`src/ui/new_planet.rs:232-297`）。
- **外部脚本（Lua/JS）定义内容与规则**：最灵活且可做 Mod。未采用：项目只需要“数据 + 少量代码枚举”，用 serde 反序列化到强类型即可；引入脚本运行时对 wasm 体积、性能与调试成本不利；`asset_tar` feature 的 `addon_directories`（`src/main.rs:167-171`、`src/platform/native.rs:16-22`）是唯一预留的外部资产覆盖入口，未形成正式 Mod API。

## Consequences

- **收益**：新增动物=1 个 RON+1 张 PNG+文案；新增初始星球=1 个 RON；新增群系=枚举+R0N+PNG（需改 `Biome` 枚举）；数值平衡全部脱离编译；本地化与随机名同一套加载管线；`bevy_asset_loader` 保证首帧前资源齐备（`LoadingState` 完成后才进 `MainMenu`，`src/assets.rs:40-51`）。
- **代价与已知上限**：**没有 schema 校验**——serde 默认忽略未知字段，`assets/planet.params.ron` 中已存在 `aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table` 等 `SimParams` 无对应字段的项，改它们不会生效且无警告；`create_assets_list` 里对无效 `AnimalId` 只 `log::warn!` 后跳过（`src/assets.rs:305-311,327-333`）；`Params` 的 RON 总体与 `SimParams` 110+ 字段强耦合、无版本号，旧配置文件遇到字段改名/类型变化会直接反序列化失败；`Params` 不随存档保存，读旧档时使用的是当前配置，改参数会改变已存档世界的行为；asset 覆盖式扩展仅依赖 `bevy_asset_tar` 行为，未文档化。**重访信号**：当出现正式 Mod 需求或配置项超过团队可维护规模时，应引入 `#[serde(deny_unknown_fields)]`、JSON Schema/校验器与配置版本号，并提供带作用域的重载。

## Verification

- `rg -n "RonAssetPlugin|load_collection|create_assets_list" src/assets.rs` 可确认加载与合并路径。
- `src/planet/serde_with_types.rs:9-33` 的 `SerializeAs<f32> for Celsius` 与 `src/planet/defs.rs:114-122` 的 `#[serde_as(as = "(Celsius, Celsius)")]` 证明 RON 单位与内存单位解耦。
- `src/assets.rs:299-317` 的 `strip_prefix("animals/")` 与 `AnimalId::from` 实现“文件名即物种 ID”。
