# Agent Note: 月度重计算按经度摊入 86,400 个 tick 槽位，并用帧时间预算限制每帧推进

Status: implemented

## Problem

Songs of the Eons 的省份经济/社会/角色决策是“每月一次”的重负载（就业、建筑、生产消费、维护、衰减、基建、科研、招募、人口、王国 AI、角色决策），若在月初一次性处理数百个已定居省份，会瞬间卡顿；同时，运行期必须保证渲染帧率，不能为了追游戏速度而在单帧里跑任意多 tick。另一方面，世界有 100 万格但玩家只关心已定居区域，未定居省份不应参与月度计算。

## Decision

- **时间粒度**：`world.ticks_per_hour = 120`、`world.ticks_per_month = 30 * 24 * 120 = 86,400`（`sote/game/entities/world.lua:772-773`）。
- **经度错峰槽**：`set_settled_province` 把省的经度归一化 `lon_norm = (lon+π)/(2π)`，槽号 `timz = ceil(min(world_sections, max(0.001, lon_norm * 86400)))`，登记到 `WORLD.settled_provinces_by_identifier[timz][province]`（`sote/game/entities/world.lua:137-148`；`unset_settled_province` 对称，`:150-161`）。`world:tick()` 每个 tick 令 `current_tick_in_month += 1`，只在 `settled_provinces_by_identifier[current_tick_in_month]` 非空时处理该槽省份（`:396-399`）。因此每个已定居省的“月结”仍恰好每月一次，但被摊平到整月的 86,400 个 tick 上。
- **月结内部顺序固定**：植被弛豫（`VEGETATION_GROWTH = 0.005`，`sote/main.lua:96`；`world.lua:409-418`）→ 首都省 `realm_economic_update.prerun` → 每省 `employ → buildings-updates → production-and-consumption → upkeep → wealth-decay → province-infrastructure → research → recruitment → pop-growth →` → 每王国（非玩家）`exploration/treasury/military` AI → `construction → court → education → realm_economic_update → ai.events → patrol` → 角色 `decide.run_character`（`world.lua:406-577`）。
- **日/月/年边界**：`sub_hourly_tick == 120` → 小时+1（`:583-586`）；`hour == 24` → 日+1，推进 `deferred_events_queue`/`deferred_actions_queue` 的天倒计时（`:588-657`）；`day == 31` → 月+1、`current_tick_in_month = 0`，12 月后年+1 并 `pop-aging.age`、清税年（`:658-676`），月末若 `OPTIONS.update_map` 则 `refresh_map_mode()`（`:678-681`）。
- **帧预算限流**：`sote/game/scenes/game.lua:442-491`：每帧 `time_since_last_tick += dt`，超过 `1/30` 秒才触发推进；普通速度 `for _ = 1, 4 ^ gam.speed do WORLD:tick() ... if love.timer.getTime() - start > timer_threshold then break end end`，`timer_threshold = 1/120` 秒（`:421`）；`turbo` 模式在 `1/10` 秒内尽量多 tick（`:471-478`）。`handle_map_refresh()`（`:424-439`）优先占用同一帧预算，若地图模式重算协程仍在运行则本帧直接 `return`。
- **玩家挂起**：`world:tick` 在事件队列发现根为玩家角色时置 `pending_player_event_reaction = true` 并提前 return（`sote/game/entities/world.lua:352-357`）；`gam.update` 在 `pending_player_event_reaction` 或选中决策时不再推进 tick（`game.lua:466-469`），事件屏绘制（`game.lua:656-662`）。

## Alternatives considered

- **月初一次性处理所有省份** — 最强理由：实现最简单，“月度”语义严格对齐日历，UI 上所有省份同月数据一致。仓库没有采用（`settled_provinces_by_identifier` 与 `set_settled_province` 的经度计算是明确证据，`world.lua:137-148`、`:399-402`）。该方案在数百省 × 每省完整经济链下会形成明显帧尖峰，与 `timer_threshold` 的 1/120 秒预算直接冲突。
- **每帧固定推进 N 个 tick，不设时间预算** — 最强理由：游戏速度可预测、与帧率解耦。实际实现是 `4^speed` 上限 + 时间预算提前 break（`game.lua:479-485`），即允许慢机自动降速；纯固定步长会在弱机上长时间占满一帧。
- **把月结放进后台线程** — 最强理由：彻底不占主线程。仓库没有多线程（`sote/licensed_libraries_and_assets.txt` 中无线程库，LÖVE 侧只用协程），全部模拟状态在 LuaJIT 单线程内且大量与渲染/UI 共享 `WORLD`，故未采用；只有序列化/地图刷新用协程分帧。

## Consequences

- **收益**：月度重负载被均匀摊到 86,400 个 tick，单 tick 只处理约 `已定居省数 / 86400` 的省（通常 0 或 1 个）；`PROFILER` 的 `PROFILER.data["tick"]` 能反映均值（`sote/main.lua:61-88`、`game.lua:1816-1824`）；未定居省不参与经济/角色计算，只在地图刷新时读静态环境。
- **代价与已知上限**：①一个省的“月结日”由经度决定，UI 上同一天不同省状态“新旧不一”（可能上午看 A 省是上月数据、B 省已更新）；②`current_tick_in_month` 在 `day==31` 时被硬重置为 0（`:658-660`），若某月未跑满 86,400 个 tick（暂停/低帧率/玩家事件挂起），该月槽位未触发的省份会被跳过——事件挂起期间 tick 完全不推进，恢复后从原槽继续，但日志/月历可能与实际不符；③月长为固定 30 天（`day==31` 语义即 31 天）；④`4^speed` 与时间预算意味着慢机上的“速度档”不是严格倍率；⑤地图刷新抢占同一预算，动态模式下 tick 推进会被压缩。
- **重访信号**：若要做“所有省严格月初同步结算”（例如排行榜/对账），应把槽位改为按 `month_start_tick + province_index` 切片或保留双轨状态；若要支持多人/回放，需要把 tick 预算改为固定步长并外置时间控制。
