# Agent Note: 版本号驱动的存档兼容与三套并行迁移（MIGRATION/obsoletion/legacy loader）

Status: implemented

## Problem

项目从 2013 年起持续重构数据模型：物品 ID 改名或拆分、载具部件迁移、配方改变、效果与变量前缀调整、保存布局从旧 JSON 结构升级。玩家存档可能跨越多年与几十个版本；存档里既有原始数据 ID，也有旧字段名、旧嵌套结构与旧全局布局。若每次改动都要求玩家重开档，长周期沙盒无法积累玩家；若完全不管旧档，读档时就会因无效 `string_id` 导致崩溃或静默丢数据。需求是：新存档布局单一、读旧档自动迁移、迁移可被测试、且新旧代码在读档路径上有明确的版本闸门。

## Decision

- **显式存档版本**：`savegame_version = 40`（`src/savegame.cpp:84`），文件头写 `# version <n>`；`game::serialize_json`（`src/savegame.cpp:96-160`）写出 turn、debug_mode、calendar_start、dimension_prefix、map 位置、scent RLE、active monsters、player、EOC、全局变量、消息、unique NPC 等，顺序与 `unserialize` 严格对应（`src/savegame.cpp:220`）。读档时 `check_version`/`unserialize` 先读版本并拒绝高于当前版本的存档，再按版本分支迁移。
- **读档版本闸门**：`src/savegame_json.cpp` 中大量读取点以 `savegame_loading_version <= 31 / <= 28 / < 36 / < 40 / <= 38` 选择旧/新解析；例如旧效果与旧变量前缀修正、旧地形记忆、旧制作数据 `load_legacy_craft_data` 与旧物品反序列化分支（`src/savegame_json.cpp:3552` 附近）。即旧结构只保留“读取并转成新结构”的桩，新写入路径只有一套布局。
- **ID 级迁移表**：物品侧 `item_factory.cpp:4674-4835` 读取 `MIGRATION` JSON，维护 `migrate_id` 映射，并以 `migrate_item/apply_migration` 迁移 flags、charges、contents、variant、vars 等；载具侧 `vpart_migration`（`src/veh_type.h:575-597`）把旧 `vpart_id` 映射到新 ID/变体/工具；地形等也有 `migrate_oter_ids` 与 `oter_omt_obsolete` 兜底（`src/savegame.cpp` overmap 读取）。`doc/OBSOLETION_AND_MIGRATION.md` 列出了物品、载具部件、生化插件、特质、怪物、配方、地形、陷阱、字段、overmap 地形/特殊地点、对话变量、动作、弹药、法术、身体部位的迁移规范，迁移条目放在 `data/json/obsoletion_and_migration_0.I/0.J/0.K` 等目录。
- **读档端兜底**：overmap 反序列化遇到无效 `oter_id` 会替换为 `oter_omt_obsolete` 而不是崩溃（`src/savegame.cpp:443-560` 起）；物品工厂未识别 ID 走迁移表。全球唯一 ID（如 mission uid、NPC id）与 mapgen 参数存储以扁平索引序列化（`mapgen_arg_storage`/`pp_decision_storage`），避免指针。
- **保存编排与压缩**：`game::save` 统一调用 `save_factions_missions_npcs`、`save_dimension_data`、`save_maps`（here.save、overmap_buffer.save、MAPBUFFER.save）、`save_player_data` 等（`src/game_io.cpp:571-601`、`:734` 起）；submap 以 quad 文件保存，可选 zzip 压缩（`src/mapbuffer.cpp:233`、`:291-293` 的 uniform 块跳过保存）；overmap 自身也有压缩序列化路径（`src/overmap.cpp:3747-3795`）。

## Alternatives considered

1. **只维护最新格式，破坏性升级**：代码最干净，无版本分支；但 CDDA 的存档是玩家数百小时投入，且 `savegame_version` 已到 40，说明项目明确把存档兼容视为产品契约。项目选择在读取侧保留版本分支，故否定破坏式升级。
2. **把所有旧档一次性离线转换工具化**：能保持运行时代码简洁，适合一次性大迁移；但玩家档可能分布在上百个中间版本，转换工具自身要兼容所有旧结构，且 Mod 数据与自定义世界让离线转换更难。项目把迁移做成读档时惰性执行，故否定离线工具路线。
3. **完全依靠 JSON 数据内嵌 schema/自描述**：可在不写 C++ 分支下扩展字段；但深层结构变化（对象变数组、字段语义变更）无法用简单默认值表达。项目保留 C++ 版本闸门并仅把 ID 改名/字段增删交给 JSON `MIGRATION`，故否定纯 schema 方案。

## Consequences

收益：旧档可跨多年升级；ID 改名不必保留所有旧 C++ 枚举；模块级 `MIGRATION` 可由 Mod 提供；未识别 overmap 地形仍有占位兜底。代价：`savegame_json.cpp` 中版本分支与旧字段读取逻辑长期累积，难删；迁移规则分散在 JSON、C++ 分支与专用迁移函数三处，易漏（新字段必须记得在版本闸门与序列化两侧同步）；`MIGRATION` 只解决 ID 不解决语义。测试需覆盖旧档样本。[推断] 若自研游戏尚无稳定存档，过度提前搭三套迁移系统会拖慢；一旦有玩家存档，至少应立刻具备“文件头版本号 + 只读旧版本分支”这两项。

重访信号：移除某个极旧版本支持时需确认不再有可读旧档；新增存档类数据时，必须同时定义其在 `serialize`/`unserialize` 与迁移测试中的位置。
