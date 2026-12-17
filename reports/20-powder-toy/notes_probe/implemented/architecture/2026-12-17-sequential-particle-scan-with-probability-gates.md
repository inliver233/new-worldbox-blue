# Agent Note: 粒子模拟采用单线程顺序扫描 + 概率门与周期全量重数（而不是奇偶扫描或线程分片）

Status: implemented

## Problem

The Powder Toy 每帧要对最多 235,008 个像素粒子（612×384）做碰撞、相变、热传导与移动，同时还要维护 153×96 的粗格空气/环境热/引力场。任务书假设的 `THREADED` 模式、`SimThread`/`simThr` 线程分区、奇数/偶数（棋盘）扫描以及单入口 `Simulate()` 在当前版本（v100.1.402，commit `b3e723a`）中都不存在：`rg "THREADED|SimThread|simThr"` 全仓 0 命中，`UpdateParticles` 的唯一遍历是 `for (auto i = start; i < end && i < parts.active; i++)`（`src/simulation/Simulation.cpp:2292-2409`），`start/end` 参数只被 `GameModel::UpdateUpTo` 的 `debug_nextToUpdate` 分片慢放/调试使用（`src/gui/game/GameModel.cpp:1696-1721`）。问题在于：没有奇偶扫描时，顺序扫描会让后处理粒子看到前面粒子已改过的世界，且相邻粒子互相写 `pmap/parts/rng`，为何不直接并行？

## Decision

项目选择“**单线程顺序扫描 + 以概率门与停滞检测抵消顺序偏置 + 增量计数加周期重数兜底**”的组合：

- 每步固定三段：`BeforeSim`（`src/simulation/Simulation.cpp:3727-3912`）→ `UpdateParticles`（`:2292-2409`）→ `AfterSim`（`:3914-3926`）；粒子循环本体在主线程运行，唯一并发是渲染线程（`src/gui/game/GameView.cpp:2735-2837`）、FFT 引力线程（`src/simulation/gravity/Fft.cpp:186-241`）、`Task` 与 libcurl 工作线程，均不写 `parts/pmap/vx/vy/pv/hv`。
- 每个粒子在 `Update` 回调里直接读写 `pmap`、邻居 `parts` 并可立即移动/转换/杀死，顺序依赖是既定语义（`src/simulation/Simulation.cpp:1280` 注释 "probably particle order dependent"）。
- 偏置用四招抵消：随机左右方向（`:3156`）；`FLAG_STAGNANT` 液体横向搜索半径 `stagnant ? 10 : 30`（`:3186-3197`）；`rng.chance(...)` 概率门（热传导 `rng.chance(HeatConduct, 250)`，`:2446-2447`；叠堆 `1/10`，`:3787-3790`；水位均衡 `1/200`，`:3132`）；`PlanMove` 用 `ISTP=2` 子步插值防穿墙（`:2139-2253`）。
- `elementCount[PT_NUM]` 增量维护（`create_part`、`part_change_type`、`kill_part`），每 180 步 `elementRecount |= !(currentTick%180)` 触发一次全量重数（`:3755-3757`，由 `RecalcFreeParticles` `:3347-3421` 执行），修正直接改 `parts[i].type` 造成的账目漂移（如 BRMT→TUNG 分支 `:2563-2574` 后 `part_change_type(LAVA)` `:2792`）。
- 确定性约束：`Simulation::Save` 写出 `rngState`（`:346-347`），单一 `RNG` 序列决定世界演化；`UpdateParticles` 声明为虚函数仅是 `Simulation.h:221` 的接口预留，当前只有一个 `SimulationImpl` 实现。

## Consequences

- 正面：无锁、无跨线程同步、结果可复现（存档 + `rngState`）、行为简单可调试、单线程即可在普通 CPU 上维持 60 步/秒（靠 CELL=4 粗格、概率门、`elementCount` 门控、缓存与渲染线程）。
- 负面：无法利用多核对粒子步并行；结果依赖 `rng` 消费次数与槽位顺序，改元素更新顺序/槽位回收会改变手感与回放；计数会短暂失真，必须靠 180 帧重数兜底；顺序偏置使“同一规则在不同方向/位置”表现不完全对称。
- 迁移建议：新项目若需要并行，应保持粒子步单线程，只把只读场（空气、环境热、引力、GoL）并行或异步；不要按 `i` 区间切 `UpdateParticles`（相邻粒子跨块写 `pmap/parts/rng`）。

## Alternatives considered

- **按粒子槽位区间分块并行跑 `UpdateParticles(start,end)`**：`start/end` 签名看似为此准备，但相邻粒子共享 `pmap`、`parts` 与全局 `RNG`，并行后结果随调度变化、无法复现；且 `elementCount`/`pmap` 更新需要原子或分区，收益被同步吃掉。未采用。
- **奇偶（棋盘）扫描消除顺序偏置**：需要把粒子行为改造成“读旧写新”的同步元胞规则，或双缓冲 `pmap/parts`；TPT 的 `Update` 回调直接改邻居状态，无法兼容。未采用。
- **每帧全量重数 `elementCount` 代替增量计数**：`RecalcFreeParticles` 本来就遍历 `0..active`，多一次计数开销很小，但元素门控（LOVE/LOLZ/WIRE/LIFE）在帧中读取计数，且 `elementCount` 会被 Lua `sim.elementCount()` 查询；折中为增量维护 + 每 180 帧全量重数。
