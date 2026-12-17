# Agent Note: 构建期序列化/哈希自检与命令行测试入口

Status: implemented

## Problem

KeeperRL 大量使用宏 `SERIAL(field)` 把成员标成“参与存档”，由 `serialize()` 里手写的 `ar(field1, field2, ...)` 决定实际顺序；同时还有 `HASH(field)` 用于哈希。成员清单与 `ar(...)`/`SERIALIZE_ALL(...)` 列表是两处独立维护的副本，任何一次加字段忘了加进 `ar`、或删字段忘了删 `SERIAL`，编译都能通过，但会在运行期静默丢数据或读档错位。对一个靠 cereal 二进制格式存续、每个 Alpha 都变动几十个结构体的长期 C++ 项目，这类漂移必须被机械拦截。

## Decision

项目把“成员声明 ↔ 序列化列表”的一致性做成脚本门禁，并接入构建与命令行。

- `check_serial.sh` 用 `grep -o "SERIAL(.*)"` 提取所有 `SERIAL(...)` 成员声明（去掉宏定义行），再分别从 `SERIALIZE_ALL(...)`、`SERIALIZE_ALL_NO_VERSION(...)`、`COMPARE_ALL(...)`、`ar(...)`、`SERIALIZE_DEF(...)`/`SERIALIZE_TMPL(...)` 中提取实际参与序列化的字段名，规范化 `NAMED/SKIP/OPTION/withRoundBrackets/serializeAsValue/SUBCLASS` 等包装后排序 `diff`；不一致则打印 `Serialization check failed` 并返回 1。随后用同样方法对 `HASH(...)` 与 `HASH_ALL/HASH_DEF` 做第二轮 diff（`repos/07-keeperrl/check_serial.sh:1-40`）。
- 构建接入：`CMakeLists.txt` 用 `add_custom_command` 在每次构建执行 `bash check_serial.sh` 并生成 `check_serial.stamp` 作为 `add_executable` 依赖（`CMakeLists.txt:57-67`），脚本失败即构建失败。
- 测试入口：`main.cpp` 提供 `--run_tests` 参数，直接调用 `testAll()` 后退出（`main.cpp:130`、`main.cpp:276-281`）；`testAll()` 是手写清单（`test.cpp:1298` 起），覆盖 `TimeQueue`、`ShortestPath`/`AStar`、`Sectors`（含传送门）、`MinionEquipment`、`PrettyInput` 1–11、`ContainerRange`、`DungeonLevel` 等约 80 个 `test*` 方法。发布构建用 `#else void testAll() {}` 把测试代码整体裁掉（`test.cpp:1379-1383`）。
- 诊断工具：`--worldgen_test <N>` + `--worldgen_maps` 反复跑世界生成统计失败率（`main.cpp:369-379`）；`--battle_level/--battle_enemy/--battle_rounds` 无界面批量跑战斗并输出文本（`main.cpp:381-410`）；`--gen_z_levels` 导出 Z 层配置校验（`main.cpp:362-368`）。这些开关让平衡性与地图生成回归不依赖 GUI。
- 版本注入：`gen_version.sh` 从 `git describe --abbrev=4 --dirty` 与最后一次提交时间生成 `version.h` 的 `BUILD_VERSION`/`BUILD_DATE`（`gen_version.sh:1-12`），再被 `Game::tick` 的埋点上报（`game.cpp:466-471`）。

## Alternatives considered

- **把 `SERIAL` 做成反射/宏自动生成 `serialize()`** — 能根治两处副本不一致；但项目已有大量手写 `serialize()` 做版本分支（`if (version == 0)`）与兼容处理（`level.cpp:53-90`、`game.cpp:52-68`），改造面覆盖数百个类。先以 40 行 shell 脚本做“机械一致性门禁”，成本最低。
- **用运行时断言或单元测试扫描** — 需要先能编译并启动；脚本门禁在构建前就能拦截，且不依赖平台。代价是脚本依赖 GNU grep/sed 行为与 Unix shell（`bash check_serial.sh`），Windows 构建链路需要额外处理。

## Consequences

- **收益**：任何遗漏字段在编译期暴露；字段增删成为“改两处”的确定性动作；命令行测试与批量模拟让无 GUI 回归成为可能。
- **代价与已知上限**：脚本只做**字段名集合**比对，不检查 `ar(...)` 内的顺序、重复或类型变化；重命名字段需同时改 `SERIAL` 与 `ar`，而脚本无法识别 `#ifdef` 分支里的条件序列化字段（如 `enemyAggressionLevel` 的版本分支 `game.cpp:56-60` 依赖人工维护）。测试本身也存在腐化：`testTimeQueue()` 的主体断言被整段注释（`test.cpp:59-82`），实际没在测 `TimeQueue`；`testAll()` 是手写清单而非自动发现，新增测试忘记登记就永远不会跑。
