# Agent Note: 用双实例逐 tick checksum + 存读回放矩阵把确定性变成回归门

Status: implemented

## Problem

Project Alice 的模拟同时依赖多线程并行（`parallel_invoke` / `execute_parallel_over_*` / 32 块 AI 与事件扫描）、按日号交错执行的月更（`single_game_tick` 中 `(day+offset)%days_in_month` 的调度）、无状态 PRNG 键、手写存档段与 schema 标签校验和。任何一次重构（改遍历顺序、改数学函数、改存档字段标签、加一个随机调用）都可能让单人、联机客户端或"存档后重载"的状态与另一实例产生不可见的分叉。手动对局无法发现这类漂移；项目需要一套能在开发期每天运行、失败时能自动定位到 tick 与字段差异的测试基础设施。

## Decision

仓库把"确定性"实现为可自动验证的测试矩阵与在线守卫，而不是口头约定：

- **状态指纹**：`sys::state::get_save_checksum()`、`get_mp_state_checksum()`、`get_state_checksum()`（`src/gamestate/system_state.cpp:5592-5627` 一带）按 DataContainer 字段标签（`mp_checksum_excluded` 等）计算 64 位校验和；`tests/determinism_tests.cpp:95-119` 的 `compare_game_states` 并行计算两个 `sys::state` 的联机校验和，不相等即调用 `network::generate_full_oos_report`，把 OOS 报告写入 `OOS_TEST.log` 并为双方各落一份状态 bin。
- **双实例逐 tick 对照**：测试用两个独立 `sys::state` 与同一份场景/种子运行（`determinism_tests.cpp:360-405` 的长期回放框架及 `sim_game_*` 系列），每个 tick 比较校验和，任何差异立即停在该 tick 并出报告。
- **存读等价**：`test_load_save`（`determinism_tests.cpp:128-142`）走 `clear_unsaved_data` → `read_save_section` → `network::set_no_ai_nations_after_reload` → `fill_unsaved_data` 的完整读档路径；`do_fill_unsaved_values_test`（`:240-276`）每 tick 断言调用 `fill_unsaved_data()` 前后 `get_save_checksum()` 不变（派生值重建必须幂等）；`do_save_game_with_saveload`（`:278-344`）跑 1826 天后写出存档段、两个实例重载再跑 1826 天逐 tick 对比。
- **长期历史数据集**：`populate_test_saves`（`determinism_tests.cpp:360-405`）用固定种子（`test_game_seed = 808080`）连跑 36530 天（100 年），在 1846/1856/…/1926 的每年 1 月 1 日各写一份测试存档；后续 `sim_game_solo_*`（无对照实例、查内部断言）、`sim_game_*`（双实例对照）、`fill_unsaved_values_determinism_*`、`sim_game_with_saveload_*` 按 10 年段回放这些存档。这样任何改动若在任意十年段引入分叉都会被捕获。
- **底层原语单测**：`determinism_tests.cpp:12-28` 验证无状态 PRNG `rng::get_random(state, key)` 同种子同 key 可复现且低熵输入有区分度；`:36-75` 验证浮点乘加/分配律近似（用 `launder` 防优化）；`:77-91` 对项目自研的 `math::sqrt/acos/sin/cos` 与 libm 做误差界对照。
- **联机与容器回归**：`tests/network_tests.cpp:8-42` 在两个线程中分别跑 host 与 client 的 `game_loop` 做本地联机烟雾测试；`tests/dcon_tests.cpp:7-74` 测 DataContainer 的关系赋值、清空与删除路径；`tests/profiling_tests.cpp:1-31` 的微基准被整段注释（注释说明对应逻辑已拆分）。
- **确定性在线守卫**：联机主机按 `host_settings_s.alice_oos_check_interval`（默认月度，`src/network/network_containers.hpp:8-13,53-65`）比对客户端 checksum，失配写 OOS dump（`src/network/network.cpp:1583`）；`oos_debug_mode` 是明确标为不安全的调试开关。

## 测试矩阵（按成本分层）

| 层 | 测试 | 成本 | 捕获的问题 |
|---|---|---|---|
| 单元 | PRNG / FP / math（`determinism_tests.cpp:12-91`） | 秒级 | 随机与数学函数的平台差异 |
| 短程状态 | `compare_game_states` 双实例（`:95-119`） | 分钟级 | 同一 tick 内并行/遍历顺序导致的分叉 |
| 存读 | `test_load_save` / fill_unsaved / 1826 天存读（`:128-344`） | 十分钟级 | 派生值重建不幂等、存档字段遗漏 |
| 长程回放 | 10 年段 × 4 类 × 10 组（`:360-405` 及同文件后续） | 小时级（宜夜间） | 十年尺度的漂移、跨阶段耦合 |

## Alternatives considered

- **只在手动联机时发现 OOS 再排查** — 零前期成本，但问题出现时往往已是几十年存档之后，无法复现。否决原因：大规模模拟的漂移是渐进的，必须有逐 tick 对照与历史存档数据库。
- **用单元测试逐个覆盖模拟子系统** — 扎实但覆盖面小于"整机双实例对照"。否决原因：确定性问题的来源常常是跨子系统的隐式顺序与随机键，单元隔离测试看不到；现行方案选"整机双实例逐 tick"作为主门，单元测试只兜底层原语。
- **用日志/回放 diff 而非校验和** — 信息更丰富，能直接看到哪个字段变了。否决原因：逐 tick 日志在 36530 天 × 2000 国规模下体积不可行；校验和先做 O(1) 守门，失败时才付 OOS 详细报告的成本。

## Consequences

- **收益**：并行化、交错月更、存档改动都必须先通过同一门；OOS 报告自动落盘；测试自带十年历史存档可重复使用；`fill_unsaved_data` 幂等成为可机检不变量。
- **代价与已知上限**：长程回放耗时高，需要分层安排（短程在提交前、长程夜间）；双实例对照会放大内存（每实例含 30 万 POP 与全部 schema 表）；`profiling_tests.cpp` 被注释说明性能回归暂无自动门禁；`docs/rules.md` 式的研究文档与测试断言之间仍可能漂移。
- **重访信号**：若测试运行时长使开发迭代不可接受，应拆分"快速子集"（PRNG + 3 年双实例 + 1 个十年档）与"全量夜间档"；若增加新的并行阶段，必须同步增加覆盖该阶段的确定性用例。

## Verification

- `tests/determinism_tests.cpp` 全文 592 行，含 `compare_game_states`（`:95-119`）、`test_load_save`（`:128-142`）、`do_fill_unsaved_values_test`（`:240-276`）、`do_save_game_with_saveload`（`:278-344`）、`populate_test_saves`（`:360-405`）。
- 相关守卫代码：`src/gamestate/system_state.cpp:5592-5627`（校验和）、`src/network/network.cpp:1583`（OOS dump）、`src/network/network_containers.hpp:53-65`（主机设置）。
