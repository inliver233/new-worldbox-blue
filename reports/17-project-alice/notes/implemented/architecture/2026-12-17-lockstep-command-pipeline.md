# Agent Note: 所有外部输入都走命令队列并由 lockstep 校验和守门

Status: implemented

## Problem

Project Alice 同时是单机游戏与多人大战略游戏。玩家点击、AI 决策、事件效果与 Lua 钩子都可能在任意时刻修改 `dcon::data_container world`，而主模拟循环运行在独立线程（`sys::state::game_loop`，`src/gamestate/system_state.cpp:5701`）；若 UI 线程直接写状态，会与 `single_game_tick` 的数据竞争；若联机时各客户端各自执行本地输入，状态会分叉且无法察觉。仓库需要一个统一入口把外部动作变成可排队、可校验长度、可序列化到网络、可确定性执行的数据，并在失配时能定位。

## Decision

仓库把"外部输入写状态"统一为带显式帧头的命令数据，并由 `commands` 子系统按固定顺序出队执行：

- **帧格式**：`command::cmd_header` 包含 `type`、`padding`、`player_id`、`payload_size`（`src/gamestate/commands_containers.hpp:10-27`），并用 `static_assert` 保证无隐式填充；载荷经 `command_data::operator<<` / `push_span` / `push_string_view` 追加，读取有 `operator>>`、`get_payload<T>()` 以及 `check_variable_size_payload` / `check_atleast_variable_size_payload` 做边界校验（`commands_containers.hpp:29-178`）。
- **入队**：`command::add_to_command_queue`（`src/gamestate/commands.cpp:42-98`）按运行模式选择队列：单人走 SPSC 队列，联机走多生产者队列；UI 线程与网络线程是生产者，游戏循环线程是消费者。
- **出队与执行**：`game_loop` 每轮先调用 `command::execute_pending_commands(state)`（`system_state.cpp:5714-5718`，实现 `commands.cpp:8384-8399`）；其对每条命令调用 `try_execute_command`（`commands.cpp:8350` 起），先跑对应的 `can_*` 校验、再做载荷边界检查，通过后才执行 `execute_*` 并写状态。
- **联机推进**：主机用 `advance_tick`、客户端用 `execute_advance_tick`（`commands.cpp:6120-6165`）对齐阶段；主机在固定间隔发送 `host_command_wrapper`（`src/network/network_containers.hpp:37-49,79-105`），其中 `selector_function` 为空表示广播、否则按客户端/玩家筛选，`host_execute` 决定主机是否也执行。联机状态一致性由 `sys::state::get_mp_state_checksum()`（`system_state.cpp:5592` 起，按 schema 的 `mp_checksum_excluded` 标签排除展示性字段）比对；失配时生成 full OOS 报告与状态快照（`tests/determinism_tests.cpp:95-119`、`src/network/network.cpp:1583`）。
- **联机主机保护**：主机设置默认滞后 30 天减速、90 天踢出、掉线后 AI 接管、端口 1984（`network_containers.hpp:53-65`）；`oos_debug_mode` 需客户端上传整份状态，注释明确标为不安全调试开关。

## 顺序与不变量

- 一条命令必须 **先过 `can_*`**，再改状态；`can_*` 失败直接丢弃，不返回错误给调用方（调用方通过 UI 状态观察失败）。
- 命令载荷必须**在发送端与接收端使用同一字节布局**：`get_payload<T>()` 直接按首地址 `reinterpret_cast`（`commands_containers.hpp:122-134`），因此不能在载荷里放带指针的表。
- 主模拟内的周期性更新（人口月更、建设结算等）**不走命令队列**，由 `single_game_tick` 的固定阶段表直接执行（`system_state.cpp:4937-5570`）；命令队列只承载外部输入与网络同步项。

## Alternatives considered

- **UI/AI 直接调用 `execute_*` 函数修改状态** — 零延迟、代码最少。否决原因：跨线程写 `world` 与 `game_loop` 竞争；联机无法把动作序列化给对端；失败校验无处统一。
- **使用通用 RPC/反射框架序列化任意方法调用** — 更通用、加命令不用写分派。否决原因（此条为基于现行代码形态的[推断]）：载荷需高频发送（每个玩家操作、每个联机 tick），通用序列化开销与不确定性（字段顺序/浮点格式）会破坏 lockstep 的逐位一致要求；手写定长头 + 显式 `can_*` 更易审计。
- **只保留联机队列，单机走直接调用** — 可减少单机入队开销。否决原因：单机与联机两条执行路径会产生行为分叉，回放与确定性测试无法覆盖联机路径。

## Consequences

- **收益**：外部输入路径单一；每条命令都有长度校验与前置条件检查；联机失配可自动生成 OOS 报告；确定性测试可复用同一队列驱动（`tests/determinism_tests.cpp:95-119`）。
- **代价与已知上限**：`commands.cpp` 达 8400 行量级的手写分派与 `can_*`/`execute_*` 命中表（`commands.cpp:8350-8399`）；载荷依赖同 ABI/字节序，Mod 自定义命令接入成本不低；并非 100% 的状态写入口（见"顺序与不变量"第三条），想通过命令队列做完整回放需另外录制 tick 内事件。
- **重访信号**：若支持跨平台联机（不同字节序/编译器）或需要把整个模拟改成服务端权威 + 客户端预测，应重新设计命令序列化层；若命令种类膨胀到分派表维护困难，应评估自动生成的命令注册表。

## Verification

- 命令帧结构与长度检查在 `src/gamestate/commands_containers.hpp:10-178`；入队与执行链在 `src/gamestate/commands.cpp:42-98,6120-6165,8350-8399`。
- 确定性回归由 `tests/determinism_tests.cpp:95-119`（双实例逐 tick checksum 对比）与 `tests/network_tests.cpp:8-42`（本地 host+client 两线程 `game_loop`）覆盖。
- 联机文档 `docs/multiplayer_technical.md:23-31` 与主机设置结构 `src/network/network_containers.hpp:53-65` 对应当前协议约束。
