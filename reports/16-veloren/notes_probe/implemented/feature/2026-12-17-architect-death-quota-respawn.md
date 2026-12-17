# Agent Note: Architect 的"死亡队列 + 配额差 + 1 游戏日延迟 + 5 日兜底"补员闭环

Status: implemented

## Problem

世界离屏模拟必须避免"人口被玩家/怪物杀光后世界变空"，还要让 NPC 分布尽量跟站点规模挂钩且不在玩家眼前的已加载区块里凭空刷人。直接定时"缺多少补多少"会导致补员无限立即发生、看不到死亡后的延迟，也没有空间偏好；随机撒点又会让种属/阵营错位。

## Decision

`Architect` 规则（`rtsim/src/rule/architect.rs`）以 `VecDeque<Death>` 为唯一输入、`Population` 配额为输出，每 32 tick 处理一次：

- **配额来源**：`wanted_population(world, index)`（`rtsim/src/generate/mod.rs:26-82`）：Per Settlement 按 `town_pop = site.plots().len()` 得 `Guards=town_pop/4`、`Adventurers=town_pop/5`、`OtherTownNpcs=town_pop-guards-adv`、`Merchants=town_pop/6+1`；海盗 `PirateCaptains=藏身处数`、`Pirates=10×`；鸟 `bird_pop=world_area.div_ceil(2^16)` 每物种 `div_ceil(8)`；`GigasFrost=1, GigasFire=1`；`OtherMonsters=(world_area/2^13).clamp(5,1000)`。分类枚举 `TrackedPopulation` 20 类（`rtsim/src/data/architect.rs:21-88`）。
- **计数口径**：`Migrate` 启动时把现存 NPC 全部 `population.add(pop,1)`，再对 `deaths` 队列逐条 `population.on_spawn`，即 `population` = 活人 + 待重生（`rtsim/src/rule/migrate.rs:190-201`）。
- **每 32 tick**（`ARCHITECT_TICK_SKIP=32`，`architect.rs:27,56`）：①`count_to_spawn = rng.random_range(1..20)`；②对 `current < wanted` 的类别逐个差 `wanted-current` 生成"假死亡" `Death{time: tod - MIN_SPAWN_DELAY, body, role, faction: None}`，`population.on_spawn` 加一、`deaths.push_front`（`:67-221`）；③`while count_to_spawn>0 && let Some(death)=deaths.pop_front()`：若 `population.of_death > wanted.of_death` 则 `on_death` 跳过（`:229-235`）；若 `death.time + MIN_SPAWN_DELAY > tod`（`MIN_SPAWN_DELAY=86400` 游戏秒 = 1 天，`:29`）则 `push_front` 放回并 `break`（FIFO 延迟）；否则 `spawn_npc`，失败者逆序 `push_front`（`:237-251`）。
- **`spawn_npc` 选点**（`:421-615`）：Humanoid 随机物种；有 `faction` 且阵营存在 → 在同阵营的**未加载**站点（`!site.is_loaded()`）中随机，带 home+faction；否则：Civilised → `spawn_profession`（Pirate(true) 不重复地在 `PirateHideout` 的 plot 生成，其余在 `is_house()` plot，`spawn_at_plot` 过滤 `!site.is_loaded()`，`:329-419`）；Wild 大型鸟按物种映射到固定 `SiteKind` 的未加载站点（`:463-516`）；Monster 按物种的 chunk 过滤条件（温度/湿度/海拔/水下）随机最多 `RESPAWN_ATTEMPTS=30` 次尝试（`:517-577`）。全部失败且 `death.time + 5*MIN_SPAWN_DELAY < tod` 时 `spawn_anywhere`（随机非水下 chunk，最多 30 次）兜底（`:586-614`）。
- **死亡入口**：`on_death` 只在 `actor.npc().is_some()` 时记录（`:45-53`），由 `hook_rtsim_actor_death` 的 `OnDeath` 触发。

## Alternatives considered

- **在 `CleanUp` 或 `NpcAi` 中当场重生** — 最强理由是零延迟、逻辑集中。被否：会导致"死了立刻同地刷出"像作弊，也失去"死亡→延迟→在别处补员"的世界流动感；`Architect` 独立规则也符合 `rtsim/src/lib.rs:107-108` 的可插拔哲学。
- **每死亡一次立刻计算配额并在同 faction 站点生成** — 最强理由是无队列、无延迟。被否：会绕过 1 天延迟、也没有 5 天后"随便找地方也要补上"的兜底；队列还能在人口超配额时把队列项"消化"掉（`:229-235`）。
- **用 `ChunkStates` 精确避开所有已加载 chunk** — 源码 TODO 自己写了这是更正确的做法（`:304-305,560-561`），但规则拿不到 `ChunkStates`（那是服务器 `RtSim` 的资源，不是 `Data` 的一部分），所以当前只对站点级生成过滤 `!site.is_loaded()`，Monster/`spawn_anywhere` 仍可能刷在已加载 chunk。

## Consequences

- **收益**：死亡与人口有界（不会灭绝）；重生按阵营/种属/房屋/适生地有空间与身份偏好；玩家不在场的地方才大幅补员；每 32 tick 才 O(死亡数+类别数)。
- **代价与上限**：缺口补员会往 `deaths` 塞"假死亡"记录，若 `wanted_population` 巨大而 `deaths` 在同一个 tick 被 `while` 消费（上限 `count_to_spawn ≈ 1..20 + 缺口`），启动后首轮补员可能瞬间创建大批 Actor；`spawn_anywhere` 可能刷在已加载区块；`role_personality` 的"善恶"生成是硬编码职业分类（`:265-287`）；`Role::Vehicle` 重生是 `unimplemented!()`（`:578-581`）。
- **重访信号**：需要"出生点必须在玩家视野外"或"补员要按玩家资源/事件调整配额"时，把 `ChunkStates`/事件注入 Architect 或改成 `ActorSystemData` 可读。

## Verification

- `rtsim/src/rule/architect.rs:27,29,32,45-53,55-252,254-287,329-419,421-615`
- `rtsim/src/data/architect.rs:13-19,21-88,91-126,135-158`
- `rtsim/src/generate/mod.rs:26-82`；`rtsim/src/rule/migrate.rs:190-201`
- `rtsim/src/data/site.rs:69`（`is_loaded()`）；`server/src/rtsim/mod.rs:190-237`（`count_loaded_chunks` 维护）
