# Agent Note: 启动期全量一致性检查 + 未读字段报告 + Catch2 数据回归的测试策略

Status: implemented

## Problem

项目的数据规模远超代码测试能逐一覆盖的数量（6,783 个 JSON、10,476 个物品、7,193 个 mapgen、5,607 个配方、46 个模组目录）；大量行为差异只在特定数据组合或模组叠加时出现。若只靠单元测试与人工试玩，拼写错误、悬空 `string_id`、重复 ID、非法继承、未读取字段会一直潜伏到运行时。项目需要把“数据本身”作为测试对象，并保证错误在启动/CI 阶段被发现。

## Decision

- **加载后统一 `check_consistency`**：`DynamicDataLoader::check_consistency`（`src/init.cpp:955` 起）逐一调用已注册类型的 `check`，检查 ID 有效性、交叉引用与规则约束；`generic_factory::check` 遍历所有已加载对象（`src/generic_factory.h:434-438`），`finalize` 后才执行。对每个模组，`game::check_mod_data`（`src/game_io.cpp:129-216`）在加载测试中单独加载并 finalize，用于检查非默认模组自身是否一致、是否与核心数据冲突。
- **JSON 未访问字段审计**：`flexbuffer_json.cpp:249-285` 的 `report_unvisited` 为每个对象记录已读成员位图，解析结束时把未被读取且未放行（`allow_omitted_members`）的成员报告为错误/警告；`//` 与 `//~` 注释字段豁免。这使得“字段名拼错”或“加载器忘读字段”在启动时立刻暴露，而不是静默忽略。
- **自动格式与 schema 工具链**：`tools/format` 提供 JSON 格式化/排序，`tools/json_tools`（keys.py、values.py、lister.py）做字段统计与校验，`tools/dialogue_validator.py` 校验对话，`src/chkjson` 独立检查器，`tools/clang-tidy-plugin` 提供 C++ 静态检查；`doc/JSON_STYLE.md` 与 `doc/JSON_TOOLS.md` 规定风格与使用方式。
- **Catch2 测试套件**：`tests/` 下 278 个 `.cpp`、约 14.9 万行，使用 Catch2；`doc/c++/TESTING.md` 记录运行方法。测试覆盖数据可加载性、地图生成、序列化往返、物品/制作/战斗/载具/怪物行为、正则/字符串、国际化等；由于游戏主体为单线程且系统全局，测试通常构造最小世界或直接调用工厂与纯函数。
- **模组兼容检查**：`mod_manager.cpp:183-263` 在刷新模组列表时即检查重复 ID、非法 `#`、依赖缺失、冲突、core/obsolete/路径问题；`load_world_modfiles` 会去重并强制 core 模组（`src/game_io.cpp:507-545`）。

## Alternatives considered

1. **仅靠单元测试与手动测试**：单元测试能覆盖算法，却无法穷举 6,783 个数据文件与所有模组组合；数据错误通常在几十小时后才被玩家发现。项目增加启动期一致性检查和字段访问审计，故否定仅靠测试。
2. **写一个外部 JSON Schema 校验器覆盖全部类型**：静态校验快、可并行；但 CDDA 的 JSON 支持 `copy-from`、`abstract`、`extend/delete/relative/proportional`、模组覆盖与运行时解析语义，完整重建这些规则等于重写加载器。项目选择在真实加载器内用访问位图与 `check()` 做动态校验，故否定独立 schema。
3. **把检查放到调试构建中，发布版跳过**：可减少发布版启动耗时；但 Mod 作者与玩家主要使用发布版，错误会在运行时爆炸。项目将一致性检查作为加载流程的一部分，让最终化后立即报错，故否定仅调试版开启。

## Consequences

收益：数据与模组错误在启动时被定位；未读字段报告有效防止“字段废弃后无人清理”与拼写错误；check_mod_data 支持 CI 对全部模组做回归；测试套件为重构（如 activity_actor、存档格式）提供保护。

代价：启动期完整加载、finalize、check 与未读字段审计增加启动时间（与 flexbuffer 缓存相互权衡）；`check_consistency` 与各类型 `check` 是手工维护清单，新增类型易忘；`report_unvisited` 需要开发者显式 `allow_omitted_members()` 放行有意忽略的字段，滥用会让审计失效（`src/generic_factory.h:264`、`:802` 等多处）。测试套件庞大，编译与运行成本高，且对全局状态耦合较强。

重访信号：若启动时间成为用户体验问题，可延迟非关键类型的 `check` 或缓存检查结果；若未访问字段报告出现大量放行，应审查是否有人用放行掩盖错误。[推断] 这种“校验放在加载器里而不是外部工具”的策略特别适合带继承/模组的 JSON 数据。
