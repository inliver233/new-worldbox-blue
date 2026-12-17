# Agent Note: 单一 generic_factory 契约 + 广度优先目录加载 + copy-from 延迟解析的数据驱动管线

Status: implemented

## Problem

游戏有 6,783 个数据 JSON（`data/json` 3,380 个 + `data/mods` 3,355 个，2026-12-17 快照），`data/json` 中 `"type"` 出现约 6.8 万次。数据对象之间有大量继承（`copy-from`、`abstract`）、跨类型引用（string_id）、模组覆盖与删除（extend/delete）、加载顺序依赖与循环引用。项目需要一套统一机制，让几百个 C++ 类型共享加载、覆盖、继承、延迟解析、最终化与一致性校验，且能在数据错误时精确定位并阻断启动，而不是每个类型各写一套 JSON 解析器。

## Decision

- **统一加载契约**：`generic_factory<T>`（`src/generic_factory.h:139-584`）要求 `T` 具备默认构造、`load(JsonObject&)`、`id`（`string_id<T>`）、`was_loaded`，可选 `finalize()/check()`。工厂内部以 `std::vector<T> list` 存对象、`unordered_map<string_id<T>, int_id<T>> map` 做 ID 到整数下标的索引、`unordered_map<std::string, T> abstracts` 暂存抽象原型（`src/generic_factory.h:159-165`）。`string_id` 首次查表后把 `_cid` 与工厂 `version` 缓存进自身；任何 `insert/finalize/reset` 都递增 `version` 使旧缓存失效（`src/generic_factory.h:151-182`、`:392-415`），避免热路径上重复哈希。
- **继承与延迟**：`handle_inheritance`（`src/generic_factory.h:245-286`）遇到 `copy-from` 时先查 `map`，再查 `abstracts`；都没有则把 JSON 放进 `deferred` 并标记 `allow_omitted_members()` 后返回 false。既声明 `abstract` 又声明 `id` 直接抛错。`finalize()` 调用 `DynamicDataLoader::load_deferred` 反复重试直到所有延迟项解决，再清空 abstracts、递增版本并逐对象 `finalize`（`src/generic_factory.h:418-429`）。
- **字段级 extend/delete/relative/proportional**：`mandatory`/`optional` 与 `generic_typed_reader` 基于类型特征自动支持 `extend`（容器插入）、`delete`（精确删除）、`relative`（同类型相加）、`proportional`（乘标量），并针对 `bool`、`string`、`string_id` 等显式禁用不合法操作（`src/generic_factory.h:712-791`、`:948-1019`、`:1466-1726`）。`vpart_info` 则自定义 `handle_inheritance` 处理更复杂的载具部件继承（`src/generic_factory.h:201-225`、`src/veh_type.h:283-284`）。
- **加载顺序即目录深度**：`find_file_if_bfs` 用队列按广度优先遍历目录，每层目录项与文件各自按字典序排序（`src/filesystem.cpp:321-365`；`data/json/LOADING_ORDER.md` 明确说明根文件总在子目录前、依赖靠目录深度编码）。`DynamicDataLoader::load_data_from_path` 对路径调用该 BFS（`src/init.cpp:523`），`load_object` 按 `"type"` 分派到注册的加载函数（`src/init.cpp:151`），`load_all_from_json` 兼容对象或数组（`src/init.cpp:625`）。
- **模组与交互文件两阶段**：`game::load_world_modfiles` 去重 `active_mod_order`、要求 core 模组、先加载所有模组主数据，再对已加载模组加载 `mod_interactions` 目录，最后调用 `finalize_loaded_data`（`src/game_io.cpp:507-545`；`src/init.cpp:553-624`）。`mod_manager` 在刷新阶段就检查重复 ID、非法 `#`、依赖/冲突/core/obsolete（`src/mod_manager.cpp:183-263`）。`finalize_loaded_data` 是按类型手工排序的一长串 finalize 调用（`src/init.cpp:806` 起），因为有跨类型依赖。
- **严格校验**：加载完成后 `check_consistency()` 遍历所有已加载类型的一致性检查（`src/init.cpp:955`）；`flexbuffer_json.cpp:249-285` 的 `report_unvisited` 用访问位图报告未被读取的 JSON 成员（`//` 与 `//~` 注释除外），把拼写错误与废弃字段提升为错误或警告；测试套件（`tests/` 278 个 `.cpp`）与 `tools/json_tools`、`tools/format`、`src/chkjson` 提供额外校验。

## Alternatives considered

1. **每个类型手写 JSON 解析 + 自定义注册表**：最快起步，也能对特殊语义精确控制；但上百种类型会复制大量“ID 查找 + 覆盖 + 延迟 + 报错”代码，且错误信息与覆盖规则不一致。项目通过模板工厂 + traits（如 `T_has_finalize`、`supports_proportional`、`load_is_bool`）把共性收拢，个别特殊类型（如 `vpart_info`）用 `handle_inheritance` 钩子逃生，故否定手写方案。
2. **两遍解析：第一遍收集所有 ID，第二遍直接按任意顺序解析引用**：可以消除 `deferred` 重试与目录深度约定，加载顺序不再敏感；但需要把所有对象先以无类型/通用结构保留，全部 `load()` 重跑一次，内存峰值与解析时间翻倍，且大量类型一旦开始 `load` 就会在构造时读取其他工厂的 `finalize` 结果。项目选择“BFS 顺序 + 延迟队列 + 显式 finalize 顺序”，对作者施加目录顺序约束，但保持单遍加载内存。故否定两遍方案。
3. **把所有数据编译成二进制或代码生成**：运行时快、类型安全，但 6,783 个 JSON 与模组/用户覆盖需要重新编译，失去 Mod 生态的核心能力。项目保留动态 JSON 与 `mod_interactions`，用 flexbuffer 缓存缓解解析开销（`src/flexbuffer_cache.h` 与 `src/json_loader.cpp`），故否定预编译。

## Consequences

收益：几乎全部玩法数据由 JSON 驱动；`copy-from` 让 10,476 个物品、7,193 个 mapgen、5,607 个配方能多层复用与覆盖；模组可在不重编译下替换、扩展或删除字段；未访问字段报告与启动期 `check_consistency` 把大量数据错误前移到开发阶段。

代价：加载期需要所有类型按隐藏的目录深度与 finalize 顺序排列，违背时出现“循环依赖”或读到未 finalize 的缓存；`generic_factory` 的模板技巧使编译期错误与代码阅读成本上升；`deferred` 重试在最坏情况下可能多次重新解析同一对象；`report_unvisited` 要求所有读取路径正确调用 `allow_omitted_members`，否则误报（`src/generic_factory.h:264`、`:802` 等多处显式放行）。[推断] 对小型游戏，直接两遍解析或单遍注册可能更简单；随着数据类型与 Mod 数量增长，此套契约的收益才超过复杂度。

重访信号：若 mod_interactions 目录之外也出现跨模组后置加载需求，当前两阶段不足；若 `finalize_loaded_data` 的手工顺序继续膨胀，可考虑声明式依赖图，但必须保留循环检测（`load_deferred` 已有进度检测与 Circular dependency 报错）。
