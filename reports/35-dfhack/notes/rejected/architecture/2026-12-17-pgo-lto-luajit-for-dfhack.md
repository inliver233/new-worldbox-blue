# Agent Note: 用 PGO/LTO 与 LuaJIT/LLVM-JIT 加速 DFHack

Status: rejected — 会改变 vtable 拦截/二进制补丁所依赖的代码生成假设，且 LuaJIT 不兼容现有 Lua 5.3 语义，性能证据显示瓶颈在数据布局而非解释器分派

## Problem

2026-01 的 Intel VTune 采样（`r120ue`，约 2.4 万 `CPU_CLK_UNHALTED.THREAD` 样本）显示 DFHack 侧代码约占采样 CPU 的 21%（`lua53.dll` 3322、`dfhooks_dfhack.dll` 1750、插件约 110），并占约 11% 的 `STALLS_L3_MISS` 与 11% 的 DTLB `WALK_ACTIVE`（`docs/dev/performance-plan.rst:13-18`）。需要在不破坏游戏稳定性的前提下降低 DFHack 每 tick 的 CPU 与缓存缺失开销。

## Proposal

曾拟议的“直接换装/重编译”加速路线：

1. 对 DFHack 与其 Lua 5.3 构建启用 **PGO/LTO**（或等价的全程序优化），以提升热路径代码布局与内联质量。
2. 将内嵌 Lua 5.3 替换为 **LuaJIT**，或采用基于 LLVM 的 **JIT 型 Lua（如 Ravi）**，期望通过更高执行速度抵消 Lua 开销。
3. 通过 **大页**（`VirtualAlloc(MEM_LARGE_PAGES)` / THP）减少 TLB 缺失。

## Alternatives considered

- **PGO/LTO** — 最强论据是零源码改动的编译器级收益；但 DFHack 会对 DF 的虚表与二进制做 vtable interpose/binpatch，全程序优化会改变代码生成假设，需要专门验证才能安全启用，现阶段成本高于收益（`docs/dev/performance-plan.rst:52-57`）。
- **LuaJIT** — 最强论据是其数据布局业界最佳、执行快；但语义为 Lua 5.1，与现有 5.3 脚本语料不兼容，且还需重做线程锁补丁、中断钩子与协程让出等定制（`docs/dev/performance-plan.rst:68-70`）。
- **LLVM-JIT（Ravi 等）** — 最强论据是可保留 Lua 5.3 语义并获得编译提速；但采样显示停顿集中在 `ltable/lgc/ldo` 的数据布局与状态迁移，而非 `lvm` 分派，JIT 保持相同对象布局且必须复刻 `lua_lock` 线程补丁、`LUA_MASKCOUNT` 中断钩子、可让出 pcall 与调试钩子，属于“用错工具”（`docs/dev/performance-plan.rst:63-67`）。
- **大页** — 最强论据是直接降低 TLB 缺失；但 Windows 需要 `SeLockMemoryPrivilege` 且普通用户常失败，Linux 需 THP/hugetlbfs，Steam Deck 用户群重要且无 Linux 剖析，因此只保留为可回退的可选路径（`docs/dev/performance-plan.rst:58-62`）。

## Risks

被否路线的具体风险：PGO/LTO 可能改变虚表调用、内联与函数地址假设，导致 `VTableInterpose`/`binpatch` 失败或静默错位；LuaJIT 会破坏既有 Lua 5.3 脚本的兼容性并迫使重做一组为线程/中断定制的补丁；LLVM-JIT 需长期维护对定制 Lua 运行时内部字段（`lstate.h` 等）的耦合；强依赖大页会在权限不足环境导致启动失败。只有在完成对应验证（尤其是 PGO/LTO 下的 vtable/二进制补丁回归）或性能剖析显示瓶颈已从数据布局转移到解释器分派时，才应重提这些方案。当前采用的替代方向见 `docs/dev/performance-plan.rst:99-170` 的行动项（减少 userdata 分配、字段查找缓存、Lua 堆分区与预取等）。
