# Agent Note: 工具持久化数据写到存档旁的 JSON 侧车文件，并以 (entity_id, key) 索引

Status: implemented

## Problem

DFHack 插件与脚本需要把配置、开启状态与自定义数据随存档保存，但 DF 的存档格式闭源、会随版本变化，直接解析/改写 `world.sav` 风险极高；同时需要按“全局世界 / 当前站点 / 任意历史实体”三种粒度隔离数据，并支持按前缀批量查询、删除与 TileMask（每瓦片位图）存储。

## Decision

`DFHack::Persistence` 在 DF 存档目录下的 `current` 位置写旁路文件（`library/modules/Persistence.cpp:188-201`）：

- 保存触发在 `Core::doUpdate` 检测到手动保存、`plotinfo->main.autosave_request` 或进入保存界面时调用 `plug_mgr->doSaveData` 与 `Persistence::Internal::save`（`library/Core.cpp:1552-1565`）；
- 文件命名 `save/current/dfhack-<name>.dat`：`dfhack-status.dat` 写 DF/DFHack 版本、世界生成/保存/加载版本、世界名；按实体分文件 `dfhack-world.dat`（`WORLD_ENTITY_ID = -30000`）与 `dfhack-entity-<id>.dat`，内容为 JSON 数组，每条目包含 key、7 个整数槽、一个字符串与 `fake_df_id`；另写 `dfhack-perf-counters.dat`（`Persistence.cpp:202-254`、`library/include/modules/Persistence.h:44-87`、`165-171`）。文件名经 `filterSaveFileName` 过滤非字母数字字符（`Persistence.cpp:180-186`）。
- 内存索引是 `unordered_map<int, multimap<string, shared_ptr<DataEntry>>> store`（`Persistence.cpp:51`），因此同一 key 可有多条并可按 `lower_bound/upper_bound` 前缀扫描（`Persistence.cpp:400-432`）；`entry_cache` 支持 `isReferencedBy` 删除（`deleteItem`，`Persistence.cpp:365-380`）。
- 读档在世界加载时进行：`SC_WORLD_LOADED` 分支依次调用 `Persistence::Internal::load`、`plug_mgr->doLoadWorldData`、`loadModScriptPaths`、`script-manager.reload(true)`（`library/Core.cpp:1853-1865`）；`SC_WORLD_UNLOADED` 调用 `clear`（`Core.cpp:1927-1934`）。`load_file` 解析 JSON 数组并重建条目（`Persistence.cpp:271-294`）。
- 例外：`World::getPersistentTilemask` 把每瓦片位图存到地图块的 `block_square_event_world_constructionst` 中，用 `PersistentDataItem::fake_df_id()` 分配的负 ID（从 -101 递减，`Persistence.cpp:57`）作为 `construction_id` 对应（`library/modules/World.cpp:306-336`）。
- 旧的二进制打包接口（`pdata<N>`、`get_int7/int28` 等，为规避 DF 序列化不能含 NUL 而对每字节最低位置 1）已在 `Persistence.h:91-160` 标注 deprecated。

## Alternatives considered

- **直接把数据写进 DF 的保存对象（如给实体追加自定义字段）** — 最强论据是随 DF 存档天然原子保存与迁移；但 DF 结构布局固定且闭源，没有可扩展字段，伪造未用字段会破坏 DF 自身逻辑与存档校验；因此只在 TileMask 这种“借用未使用事件类型”的局部场景采用（`World.cpp:306-336`）。
- **写进单一全局配置文件（如 `dfhack-config/*.json`）** — 实现最简单；但配置无法按存档隔离，切换不同世界/站点会串状态，且与“随存档迁移”的直觉不符。
- **继续使用字符串内嵌二进制（int7/int28 编码）** — 无需新增文件，单条目可存任意字节；但需保证每字节非零、编解码易错且不透明，项目已将其标为 deprecated 等待替代方案（`Persistence.h:88-160`）。

## Consequences

- **收益**：不触碰 DF 存档格式，DF 版本升级不会破坏旁路文件解析；按 `(entity_id, key)` 命名空间天然支持世界/站点/实体三种粒度；JSON 可读、便于调试；`dfhack-status.dat` 保存双方版本信息便于排障。
- **代价与已知上限**：旁路文件与 DF 存档分离，玩家备份/迁移存档必须一并带上 `save/<world>/dfhack-*.dat`；保存依赖 `doUpdate` 检测保存事件，非正常退出可能丢未保存改动；没有 schema 版本字段与迁移代码，键语义变化需插件自兼容 [观察]；`fake_df_id` 负 ID 在 DF 存档往返后的稳定性依赖 DF 保留地图块事件，未在仓库中看到验证代码；`std::memcpy` 类二进制接口被弃用后尚无正式替代。重访信号：若自研存档为单文件/数据库，应把命名空间与 schema 版本内置到主存档中。
