# Agent Note: TCODParser 数据驱动 Mod 覆盖与带版本迁移的二进制存档

Status: implemented

## Problem

殖民地游戏内容量大（物品、建筑、生物、阵营、法术、植物、名字），如果内容硬编码在 C++，新增配方/物种/建筑都要重新编译，也无法 Mod。与此同时，存档必须跨版本保留玩家的城镇与正在执行的任务；旧式 C++ 项目常见的“直接把对象内存 dump 出去”或“读档即崩”会毁掉长局体验。

## Decision

### 数据驱动与 Mod 覆盖

- **统一加载管线**：`Mods::Load()` 先以 `required=true` 加载核心 `Paths::Get(GameDir)/lib/gcamp_core`，再遍历用户 mods 目录逐个加载，最后调用 `Item::ResolveContainers()` 与 `Construction::ResolveProducts()` 完成跨引用解析（`repos/09-goblin-camp/Source/Config/Mods.cpp:210-226`）。每个 mod 按固定顺序加载七个 `.dat`：`spells/items/constructions/wildplants/names/creatures/factions`（`Mods.cpp:151-157`）。
- **解析器与预校验**：基于 libtcod `TCODParser` 定义结构/字段/默认值/嵌套（例：`NPC::LoadPresets` `Source/Entity/NPC.cpp:2625-2687`；`Item::LoadPresets` `Source/Entity/Item.cpp:469-522`；`Construction::LoadPresets` `Source/Mechanism/Construction.cpp:707-755`），`TCOD_TYPE_DICE` 支持如 `1d10+5` 的骰子表达式。
- **同名覆写**：各 Listener 用名称到索引的 `unordered_map` 检测重定义：`ConstructionListener::parserNewStruct` 若发现同名则 `Presets[idx] = ConstructionPreset()` 并重置 `AllowedAmount=-1` 后重读（`Construction.cpp:483-502`）；`SpellListener` 同理（`Source/Mechanism/Spell.cpp:163-179`）。这样 Mod 无需修改核心 `.dat`。
- **两遍解析消除顺序依赖**：`ItemListener` 先把 `growth/fruits/decay/projectile/categoryParent` 等字符串引用缓存到 map，读完再 `translateNames()` 解析为索引（`Source/Entity/Item.cpp:233-350`）；`ResolveProducts` 把 `constructedInRaw` 反查建筑并设置 `producer/tags[WORKSHOP]/products`（`Construction.cpp:761-793`）。
- **Mod 元数据与版本协商**：`mod.dat` 读取 `mod/name/author/version/apiVersion`（`Source/Config/Mods.cpp:115-147`）；若 `apiVersion` 与 `Script::version(0)` 不一致记录警告并跳过脚本（`Mods.cpp:167-178`；`Include/Goblin/Scripting/Engine.hpp:22-24`）。注意脚本加载调用当前被注释，脚本库也未参与主程序构建。

### 存档格式与迁移

- **文件头**：`magic 0x47434d50`（'GCMP' 反转）+ 1 字节格式版本 `0x01` + 1 字节压缩标志（0 无压缩 / 1 zlib deflate level 6）+ 保留字段（`Source/Config/Serialization.cpp:64-97, 169-188`）。
- **payload 顺序**：`boost::archive::binary_oarchive` 依次写 `Entity::uids`、`*Game`、`*JobManager`、`*Camp`、`*StockManager`、`*Map`（`Serialization.cpp:148-166`）；写入/读取分别通过 `Game::SavingScreen/LoadingScreen` 在后台线程执行（`Serialization.cpp:197, 255`；`Source/Util/Game.cpp:613-652`）。
- **逐类版本迁移**：所有可序列化类用 `GC_SERIALIZABLE_CLASS` + `BOOST_CLASS_VERSION` 并手写 `save/load`；加载按 `version` 分支兼容旧字段（`Map.cpp:822-853`；`JobManager.cpp:568-589`；`Camp.cpp:266-289`；`Job.cpp:467-469`；`StatusEffect.cpp:473-476`；`NPC.cpp:3629-3633`；`Faction.cpp:486-520`；`Game.cpp:2956-2984`）。注释约定：不改字段顺序、只末尾追加、删除字段保留旧读取分支、魔术字永不改变（`Serialization.cpp:45-62`）。
- **预设引用用名称**：`NPC/Item/Construction/NatureObject/Spell` 保存类型名字符串，读档找不到时兜底（NPC 回退索引 2 且 `health=0`，`NPC.cpp:3568-3573, 3604`；Item 回退 `debris`，`Item.cpp:712-722`；Construction 回退 `"Saw pit"`，`Construction.cpp:1157-1161`；Spell 回退 0，`Spell.cpp:259-262`）。
- **读档后再水化**：`TranslateContainerListeners()` 按 `listenersAsUids` 重建 `ContainerListener*`（`Container.cpp:139-180`；`Game.cpp:2375-2400`）；`ProvideMap()` 为所有实体回填 `Map*`（`Game.cpp:2859-2880`）；`Faction::InitAfterLoad()/TranslateMembers()` 补齐阵营名并把成员 uid 还原为 `weak_ptr<NPC>`（`Faction.cpp:314-345`；`Game.cpp:2956-2984`）；`NPC::load` 末尾 `SetFaction(faction)` 恢复 `factionPtr` 并 `InitializeAIFunctions()`（`NPC.cpp:3632-3633`）。

## Alternatives considered

- **纯 C++ 硬编码内容表** — 最强论据是类型安全、编译期检查；但 Mod 与内容迭代成本高，违背项目明确的 Mod 方向（`Readme.txt` 0.141 说明 Mod 可覆写实体）。项目选择 `TCODParser` 文本 + 同名覆写。
- **Lua/Python 脚本定义规则** — 项目确实预留了 Boost.Python 2.7 桥与事件（`Source/Scripting/Engine.cpp:71-145`），但运行期被注释停用且未纳入构建；数据驱动仅覆盖静态定义，规则仍在 C++。
- **文本/JSON 存档** — 最强论据是调试友好、跨平台；项目选择 Boost 二进制归档 + 可选 zlib，换取 IO 速度与最少样板，代价是对编译器/Boost 版本与类布局敏感。
- **给预设生成稳定整数 ID 并随存档保存映射表** — 项目并未采用：主实体类型以名称字符串存，但建筑 `materials/products/jobList`、`Item::categories`、`StockManager` 的各 `map<int,int>` 等仍按整数下标存，[归纳] 是“只修最痛处”的半解。

## Consequences

- **收益**：核心内容与 Mod 同管线、可同名覆盖、两遍解析消除顺序依赖；存档有明确头校验、可选压缩、逐类版本迁移与读档后重连，长局可跨多个小版本延续（源码注释与 version 分支可证）。
- **代价与已知上限**：二进制 Boost 归档对编译器/Boost 版本/类布局敏感，`Job::save` 需手工拆 `boost::tuple`（`Job.cpp:414-416, 449-455`），`weak_ptr`/裸指针监听者需多个 `Translate*` 后处理；整数索引仍与 `.dat` 顺序半耦合；`mod.dat` 的 `apiVersion` 检查完整但脚本实际不可用；`fs::directory_iterator` 遍历 mods 目录顺序未排序，同名覆盖结果依赖文件系统。**重访信号**：新增/删除物品或调整 `.dat` 顺序会破坏旧档；应尽早迁移到稳定字符串 ID 与自描述存档，并补 golden 存档测试。
