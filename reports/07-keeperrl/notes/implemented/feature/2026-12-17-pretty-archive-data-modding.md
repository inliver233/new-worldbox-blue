# Agent Note: 文本 DSL 的 `PrettyArchive` 内容管线与 Mod 叠加

Status: implemented

## Problem

KeeperRL 是一款商业发行的 Roguelike/经营混合游戏，内容量很大（`data_free/game_config` 下有 41 个顶层配置，`creatures.txt` 5659 行、`enemies.txt` 2959 行、`furniture.txt` 2682 行、`random_layouts.txt` 1267 行，合计约 3.7 万行文本）。内容需要满足：可写注释、可继承与参数化复用、可被 mod 覆盖、错误能定位到行列、既能被二进制存档序列化又能被文本配置构造。使用 JSON/YAML 无法承载参数化宏与 `inherit/append`，而另写一套运行时脚本会破坏“同一 struct 两种序列化”的一致性。

## Decision

内容管线以自定义的 `PrettyInputArchive` 为核心，与 `cereal` 的 `BinaryInputArchive/OutputArchive` 共用同一批 `serialize(Archive&, unsigned)` 模板，通过 `PrettyPrinting::parseObject<T>` 入口解析（`pretty_printing.cpp:67-77`）。

- **预处理与宏系统**：`removeFormatting()` 在引号外去掉 `#` 注释，把 `{ } , ( ) +` 拆成独立 token，并记录每个字符的 `{filename, line, column}`（`pretty_archive.cpp:228-259`）。`parseDefs()`/`preprocess()` 实现 `Def Name(args) ... End` 的带参宏：按名字+参数个数查表，做参数替换后展开进 token 流（`pretty_archive.cpp:130-226`）。因此 `data_free/game_config/creatures.txt` 能写 `Def AdventurerEquipment(Weapon) { { "FirstAidKit" 2 4 } { Weapon } ... } End` 再用 `AdventurerEquipment("WoodenStaff")` 调用（`data_free/game_config/creatures.txt:49-61`）；`random_layouts.txt` 用同一机制定义 `AnyWall()`、`Connector()`、`Building(WallType, FloorType)` 等布局宏。
- **继承与追加**：`loadInherited()` 置位后，`prettyEpilogue()` 读取 `inherit "BASE"` 与 `append` 键：继承时未写的字段保留基类值，写了 `name = append { ... }` 的集合类字段在基类基础上追加，非继承时重复定义或缺少必填字段都会报错，错误信息形如 `file:line:column:`（`pretty_archive.h:89-105`、`pretty_archive.cpp:366-430`）。
- **键校验**：`KeyVerifier` 记录所有已注册的 `CreatureId/TechId/EnemyId/SpellId` 等键及其位置，解析完成后统一校验未定义/重复的引用（`key_verifier.h:6-30`、`content_factory.cpp` 各 `read*` 中 `keyVerifier->addKey<...>()`）。
- **配置分层**：`GameConfig` 把 39 个 `GameConfigId` 映射到 `<name>.txt`（如 `CREATURE_ATTRIBUTES → creatures`、`RANDOM_LAYOUTS → random_layouts`、`EXTERNAL_ENEMIES → endless_enemies`，`game_config.cpp:6-84`），`readObject()` 会按 `dirs` 顺序收集所有同名文件并交给 `PrettyPrinting::parseObject` 合并（`game_config.h:51-66`）。`MainLoop::getGameConfig(modNames)` 把目录顺序拼成 `{vanillaDir} + modsDir/<mod>...`（`main_loop.cpp:921-924`）；`ContentFactory::readData()` 按依赖顺序读取全部数据并做交叉校验（如每个 keeper 的 `zLevelGroups` 必须覆盖 0..999 层且每层有资源分布，`content_factory.cpp:298-327`）。
- **数据驱动的布局 DSL**：`random_layouts.txt` 被解析成 `map<RandomLayoutId, LayoutGenerator>`，`LayoutGenerator` 是 `gen_variant.h` 生成的变体，包含 `None/Set/SetFront/Reset/Remove/Filter/MarginImpl/Margins/SplitH/SplitV/Position/Place/NoiseMap/Chain/Connect/Choose/Repeat/FloodFill/Fail` 19 种组合子（`layout_generator.h:115-150`），求值实现见 `layout_generator.cpp:56-403`（例如 `Place` 用占用位图 + 最多 10 万次随机尝试，`NoiseMap` 把噪声值排序后按分位数区间派发给子生成器，`Connect` 用 `ShortestPath` 按代价连通用地）。
- **二值化地图布局**：预设建筑布局是 PNG 图片：`readMapLayouts()` 用 `SDL_IMG_Load` 读图，逐像素把颜色映射到 `LayoutPiece`（白=走廊、黑=墙、绿=室内地板、蓝=水、品红=装饰地板、红=门、黄=上楼梯、青=下楼梯等；`content_factory.cpp:215-260`）。

## Alternatives considered

- **JSON/YAML + 外部 schema** — 生态成熟、编辑器多；但缺少注释内宏与 `inherit/append`，且已有大量内容与示例以当前语法书写，改写成本高。项目还专门保留了 `TEXT_SERIALIZATION` 构建开关的思路（`Makefile`），最终落在自研 `PrettyArchive`。
- **Lua/JS 脚本作为内容层** — 表达力最强，可写新行为；但会让内容不可静态校验、难与 C++ 二进制存档共用结构体，也无法在 `readData()` 里做编译期式的依赖检查。项目选择“脚本只能配置既有 struct”：mod 可以改数值、加条目、改布局，但不能引入新逻辑。
- **用 `lodepng` 或 stb 读 PNG** — 仓库里 `lodepng` 只用于 `makeScreenshot()` 的编码（`renderer.cpp:18`、`renderer.cpp:1027`），布局读取直接用 SDL_image，复用已链接的 SDL 依赖。

## Consequences

- **收益**：内容即文本、带行列错误；`Def` 宏让 5659 行 `creatures.txt` 保持 DRY；`inherit` 让种族/变体只写差异；mod 是纯目录叠加，`ContentFactory::merge()` 负责把退休模型携带的工厂并回当前工厂（`content_factory.cpp:475-492`）。
- **代价与已知上限**：`replaceInStream()` 在 vector 上做 `erase/insert` 的宏展开是 O(n²) 级文本操作（`pretty_archive.cpp:127-131`），`preprocess()` 每遇到一个可展开词就重扫参数（`pretty_archive.cpp:178-226`）；配置只在加载时校验，运行期没有热重载。`data_free/game_config/map_layouts` 中预设布局大量是 PNG，仓库只带少量目录（`adoxie_temple/`、`castle1/`、`city/` 等），大量美术与音效位于付费目录 `data/`（`main.cpp:284-290` 的 `paidDataPath` / `freeDataPath` 分离），开源版本只含 `data_free`。`game_config.cpp` 中 `GameConfigId` 与文件名是手写 `switch`，新增类型要改四处，属于可预见的维护成本。
