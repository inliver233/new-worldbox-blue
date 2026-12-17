# Agent Note: 最值得抄的架构决策：带时间戳命令的 Worker 模拟边界与双时间轴

Status: implemented

## Problem

浏览器上帝模拟器同时面对三件事：渲染要跑满 60fps；模拟需要稳定的固定步长才能谈确定性与存档一致；玩家输入（放神力、拖笔刷、暂停、改倍速）在任意真实时刻到达。若模拟在主线程逐帧 `dt` 推进，高倍速或卡顿会改变步长；若把输入当成“下一帧统一处理”，16× 下点暂停/放神力会落到错误的游戏时刻；若每帧整张地图拷给渲染，40 万格的传输与 GC 会压垮主线程。项目还需要“暂停时仍能塑形、降雨、等待延时爆炸”，这与“暂停即世界静止”冲突。

## Decision

模拟整体运行在独立 Web Worker，主线程只通过 Comlink 风格的四个方法交互（`src/workers/simulation-worker-api.ts:20-25`、`src/workers/simulation-worker.ts:1-4`）。

- **命令带上帧内时间戳批量发送**：`GameSession.send` 把命令连同 `#pendingSeconds` 记入 `#commandTimes`（`src/game/game-session.ts:111-130`），`WorkerSimulationConnection.advance` 把命令队列整批 `splice` 后作为 RPC 参数（`src/game/simulation-connection.ts:44-48`）；worker 的 `Simulation.advance(realSeconds, commands, commandTimes)` 按命令时刻把时间轴切片，先推进到该时刻再执行命令（`src/simulation/simulation.ts:578-614`）。因此命令在“它被点击时所对应的游戏时间”生效。
- **双时间轴**：每个区间同时维护 `wallSeconds`（受 `MAXIMUM_REAL_SECONDS=0.25` 限制）与 `playingSeconds`（暂停时为 0，乘 `speed`）；`#advanceClocks(wallSeconds, playingSeconds*speed)` 先用墙钟秒跑水体重算、笔刷、延迟任务，再按游戏秒累加 `#tickBacklog` 并循环 `step()`，每次最多 `MAXIMUM_TICKS_PER_ADVANCE=40` 个 tick，末尾把积压 clamp 到 `TICK_SECONDS`（`src/simulation/simulation.ts:45-46, 644-659`）。`hasRealTimeWork` 标志（笔刷/定时任务/待结算水位）让主线程在暂停时仍按需发 RPC（`src/simulation/simulation.ts:268-278`、`src/game/game-session.ts:214-229`）。
- **固定步长与倍速**：`TICK_SECONDS=0.1`，倍速 `[1,2,4,8,16]`（`src/simulation/tick.ts:1-3`）；主线程帧间隔先 clamp 到 `≤0.1s`（`src/game/game-engine.ts:27, 337`），再把 pending 时间交给 worker。
- **增量帧 + 可转移缓冲**：worker 每帧只打包变化行、变化区域、变化植被索引与异常列表（`src/simulation/frame-builder.ts:28-72`、`src/simulation/frame-packing.ts:58-86`）；`frameBuffers(frame)`集中列出要 `transfer` 的 `ArrayBuffer`（`src/workers/simulation-worker-api.ts:70-105, 151-153`），避免结构化拷贝。
- **单在途背压**：`GameSession` 同一时刻只允许一个 `#request`（`src/game/game-session.ts:154, 231-241`），慢设备上不会堆积 RPC。

## Alternatives considered

- **主线程直接跑固定步长，输入在帧首统一处理** — 最省事，也没有跨线程拷贝。但它把模拟耗时直接加进渲染帧预算，40 万格的火/演替/寻路会让画面掉帧；而且无法在不阻塞渲染的情况下完成数秒级的水文重算（`src/simulation/world/water-recomputation.ts:119-193`）。命令也拿不到帧内精确时刻，16× 下暂停/改速/放神力会出现“晚一帧=晚 1.6 秒”的错位。
- **每条命令一次 RPC（无批处理、无时间戳）** — 语义直观、实现简单。但高频拖动笔刷/相机时会产生大量异步消息与竞态；命令顺序与模拟推进的对应关系也难以确定。项目在 `DOCS-DELTA.md:16` 专门记录过 0.12.2 的修复「worker 先推进到命令时刻再应用变速/暂停」，说明时间戳批处理是解决这类 bug 的正解。
- **用 SharedArrayBuffer 共享整张地图，渲染直接读** — 可消除拷贝与镜像。但需要跨源隔离响应头、复杂同步协议与锁，且渲染端仍需要“每帧一致的帧”；项目在 `AGENTS.md:50-52` 选择“frames in, commands out”的单向消息模型，保持边界清晰、可回放（`docs/roadmap.md:80-88` 的路线图“Replays and a command-only simulation”正朝命令化模拟演进）。

## Consequences

- **收益**：渲染与模拟解耦；主线程只处理增量帧；命令落在正确游戏时刻；暂停可塑形、高倍速不放大笔刷、卡顿不追帧雪崩；确定性测试可以用固定 tick 驱动 `Simulation`（`src/simulation/simulation.ts:616-620` 的 `runTicks`）。
- **代价与已知上限**：每次 `advance` 都会 `transfer` 列出的 buffer，worker 侧数组被分离，因此 `FrameBuilder` 每次必须新建帧数组（`src/simulation/frame-builder.ts:32-70`）——会带来持续的小对象分配。帧字段需在 `frame.ts`、`FrameBuilder`、`frameBuffers` 三处同步（`docs/plan.md:67-68` 自述痛点），新增字段漏加入 transfer 清单会触发 detached buffer 错误。时间戳只精确到主线程采集时刻与一次 RPC 往返，网络式多人仍需改成“每 tick 命令日志”（`docs/roadmap.md:80-88`）。
- **重访信号**：若单帧 `advance` 的 RPC 延迟成为高倍速下的瓶颈，应改为“worker 自己按固定频率推进、主线程只收帧+发命令”；若引入联机/回放，应把笔刷/水体重算全部改为 tick 内命令。

## Verification

- 步长与倍速：`src/simulation/tick.ts:1-3`；双时钟与积压：`src/simulation/simulation.ts:644-659`；命令时间切片：`src/simulation/simulation.ts:588-611`。
- 主线程到点判定与单在途：`src/game/game-session.ts:147-164, 214-241`；worker 门面与转移：`src/workers/simulation-worker-api.ts:70-105, 144-154`。
- 行为回归由 `src/simulation/simulation.test.ts` 与 `src/game/game-session.test.ts` 覆盖（存在性由文件清单确认，本调研未逐条执行）。
