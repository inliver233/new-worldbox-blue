# Agent Note: timestream 以“时间跳跃 + 计数器补偿”替代提高模拟帧率

Status: implemented

## Problem

DF 的模拟速度受“每秒可跑的 tick 数”（FPS）限制；成熟要塞对象多、每 tick 变慢时，游戏内时间推进随之变慢，玩家体感是矮人行动迟缓。单纯调高 FPS 上限在 CPU 受限时无效；而 DF 的调度并非集中事件队列，而是每 tick 让各实体/任务计数器递减、并按 `cur_year_tick` 取模做分片扫描——任何“跳过 tick”的做法都必须补偿这些计数器并避开有全局副作用的特定 tick，否则会漏事件或让状态错位。

## Decision

`plugins/timestream.cpp` 在 `plugin_onupdate` 每 tick 运行（`CYCLE_TICKS = 1`，`249-253`）。当 `perf_counters.getUnpausedFps()` 低于目标 fps 时计算 `desired_timeskip = target/real - 1 + deficit`（`286-289`），限幅后得到 `timeskip`，并保留最多 100 的 `timeskip_deficit`（`731-745`）。随后：

1. **不跳过触发点**：静态表 `TICK_TRIGGERS` 列出必须落脚的 `cur_year_tick` 余数条件（`100-116`）：`mod 10 == 0`（季节 tick；注释还标出 `0 mod 100` 作物生长/怪诞情绪/小地图/腐烂、`20 mod 100` 建筑更新、`40 mod 100` 墓穴分配、`80 mod 100` 监禁更新、`40 mod 1000` 清理多余种子）、`mod 50 ∈ {25,35,45}`（库存/背包/工作拍卖）、`mod 100 == 99`（新工作创建）。`get_next_trigger_year_tick` 用于提前收缩跳跃步长（`291-303`）。
2. **不跳过生日**：`birthday_triggers` 是覆盖 0..最大 `unit->birth_time` 的密集数组，记录每个 tick 到下一个生日的最近值；新单位通过 `UNIT_NEW_ACTIVE` 事件登记，`cur_year_tick == 0` 时重算（`118-158`、`728-729`）。
3. **保证分片覆盖**：DF 每 tick 按 `cur_year_tick % 50` 扫描 1/50 的物品等集合；`tick_coverage[50]` 记录已覆盖槽位，`clamp_timeskip/clamp_coverage` 限制跳跃，避免连续跳步漏掉某些分片（`124-137`、`326-340`）。
4. **补偿计数器**：真正跳跃时执行 `*cur_year_tick += timeskip; *cur_year_tick_advmode += timeskip * 144;`，并调用 `adjust_units`、`adjust_activities`、`adjust_buildings`、`adjust_items` 把单位/活动/建筑（陷阱冷却、年龄）/蛋孵化等倒计时按 `timeskip` 批量递减或递增（`749-755`；`adjust_units` 自 `490` 起，`adjust_buildings` 在 `708-722`）。`docs/plugins/timestream.rst` 的 “Technical details” 解释了“每次走多级台阶并同步拨快墙钟”的类比与计数器模型。

## Alternatives considered

- **仅提高 FPS 上限或强制 `enabler.flag.bits.maxfps`** — 最强论据是不改游戏状态、无副作用；但 CPU 受限时实际 FPS 上不去，无法解决慢速要塞；该标志仅用于 `fastsaveload` 等特殊界面（`library/Core.cpp:1697-1702`），不适合作为通用加速。
- **直接修改 DF 的二进制/模拟循环跳过帧** — 可能更彻底；但依赖具体版本指令，且会绕过 DF 自身的多线程帧预算协议与 UI 更新，维护风险高；项目整体也不推荐 `binpatch`（`docs/dev/Binpatches.rst:12-16`）。
- **不提供加速，让玩家手动调低画面设置** — 无代码风险；但无法改变“游戏内时间随 FPS 变慢”的语义，也没有覆盖“计时器按 tick 递减”的核心问题。

## Consequences

- **收益**：在不改 DF 代码的前提下让慢速要塞的“每秒游戏进度”接近目标；用 `TICK_TRIGGERS`、生日表与覆盖槽位显式保护已知有副作用的时间点；同时通过 `dfhack.internal.recordRepeatRuntime` 与调试日志可观测跳过量（`timestream.cpp` DEBUG 行）。
- **代价与已知上限**：补偿逻辑必须枚举所有受 `cur_year_tick` 影响的计数器与分片扫描；DF 新版本新增计数器/触发点或改变取模调度时，`TICK_TRIGGERS` 与 `adjust_*` 会漏项，造成进度错位（源码中的触发表注释是逆向所得，非 DF 契约）；`timeskip_deficit` 限幅意味着长期低 FPS 下逐步追赶而非瞬时；冒险模式另有 `cur_year_tick_advmode` 比例 144 的换算，未在此插件主场景覆盖。重访信号：若自研引擎以固定步长 + 真实时间映射驱动模拟，应直接支持“时间倍率”而非事后补偿计数器。
