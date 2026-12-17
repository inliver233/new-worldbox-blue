# Agent Note: 时间倍率与渲染时钟分离，但 gameTime 误用实际耗时推进

Status: implemented

## Problem

`Stella Dei` 需要同时满足三种节奏：玩家调工具时要实时看到行星变化（帧级平滑）；正常游玩时以“几小时/秒”的速度推进昼夜与天气（默认 6 游戏小时/真实秒）；还希望支持极高倍率以观察长时间演化。渲染太阳位置不能等待耗时的模拟 tick，否则画面会卡住；反过来，如果模拟时间完全由帧率决定，机器快慢又会让演化速度不一致。

## Decision

1. **双时钟**：`PlayState` 同时维护 `gameTime`（模拟用，单位游戏秒）与 `renderGameTime`（渲染太阳位置用，帧级推进；未暂停时 `+= timeScale / fps`），每次模拟 tick 结束时把 `renderGameTime` 重新同步为 `gameTime`。
2. **更新循环节流**：`updateLoop` 作为独立 Job 运行，目标周期约 33.3 ms（约 30 Hz），`dt` 用 `dt = dt*0.9 + fullLoopTime*0.1` 平滑帧间隔；渲染主循环独立 `swapBuffers` 并开启 vsync。
3. **时间倍率**：`timeScale` 默认 21600（6 小时/秒），HUD 加减按钮步进 `3600*3` 秒/秒，范围 1..200,000,000；空格暂停（`paused=true` 保留倍率）；小键盘 +/- 微调。
4. **分级降级**：`dt = options.dt * options.timeScale` 超过 `planetRotationTime/4` 时温度走近似分支；`dt ≥ 15000` 时跳过水模拟；`timeScale ≥ 100000` 时跳过生命 AI；源码注释称“倍率大于 40000 可能产生大量 bug”，HUD 注释写 TODO“只暴露 normal/fast/super fast 三档”。
5. **已知缺陷**：推进游戏时钟时写的是 `self.gameTime += updateTime * self.timeScale`，其中 `updateTime` 是 `planet.simulate` 本次实际消耗的墙钟秒数，而物理步长用的是主循环传入的 `dt * timeScale`。两者来源不同，会导致游戏日历与物理时间漂移。

## Alternatives considered

- **用实际耗时做固定步长累加器**：能保证真实时间与游戏时间一致，但需要处理追帧与子步上限；当前代码没有采用，而是直接把实际耗时乘倍率加到 `gameTime`。
- **只用单一 `gameTime` 驱动太阳渲染**：实现最简单，但模拟 tick 卡顿会让太阳位置跳变；因此增加 `renderGameTime` 并在 tick 结束后重同步。
- **只允许 3 档预设倍率**：作者在 HUD 注释里明确考虑过，认为“像大多数游戏那样”更好，但当前仍是线性 ±10800 步进，尚未改为预设档位。
- **把模拟放到独立固定步长线程并允许丢帧**：能解耦渲染与模拟，但会给 Zigg 原型增加同步复杂度；当前只用 `EventLoop` 的任务队列做阶段并行，没有独立模拟线程。

## Consequences

- **收益**：渲染太阳位置平滑，不受慢 tick 影响；暂停与倍率调整对玩家是即时的；分级降级让高倍率下游戏不至于立刻卡死。
- **代价与已知上限**：`gameTime` 依赖实际计算耗时，机器卡顿时“年”会变慢且物理与日历脱节；高倍率下各系统降级条件不一致（水跳过、生命跳过、温度近似），玩家看到的不是同一套物理的加速；没有子步累加器，`numIterations` 恒为 1。
- **迁移建议**：自研项目应使用 `gameTime += dt * timeScale` 或统一的真实时间源；把降级档位与倍率范围显式绑定并告知玩家；若保留渲染时钟，重同步逻辑要与暂停/读档一致。
- **重访信号**：加入存档/读档后必须保证 `gameTime`、`renderGameTime`、`averageUpdateTime` 与 `timeScale` 一并恢复；做宏观时间尺度时需改为预设档位与聚合更新。
