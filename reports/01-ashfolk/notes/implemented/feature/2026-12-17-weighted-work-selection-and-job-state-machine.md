# Agent Note: 权重随机的工作选择、Job 状态机与可打断性分类

Status: implemented

## Problem

一个部落最多约百人，每人每 tick 都要决定“现在干什么”：吃、睡、取暖、逃命、送东西、采集、狩猎、捕鱼、农耕、砍树、祈祷、采黏土、挖矿、制作、种植、采摘、远行建建筑……若写成硬优先级链，会出现全体同时从采集切到砍树再切回采集的震荡，且每个新职业都要重排整条链；若用行为树/GOAP，状态空间与调试成本对一个独立小项目过重。另一方面，任务必须能被打断（快饿死、入夜、起火、将要冻僵），但正在进行的战斗/逃跑/迁徙不能被随意打断；再一方面，任务对象里若有闭包或引用，存档会成问题。

## Decision

- **工作 = `{kind, offer(tick, construction): {weight, start(): Job|null} | null}` 列表 + 按权重随机抽样**：`WORK_OPTIONS` 有 13 项（build/tend/gather/hunt/fish/farm/chop/pray + 时代工作 clay/mine/craft/plant/pick），每项根据条件返回权重，如 `gather = 4×foodNeed`、`hunt = 3.2×foodNeed + 冬?1.5:0`、`tend = 9`、`build = 6`、`chop = 3.4×woodNeed`（`src/simulation/society/work-planner.ts:24-36, 38-185`）。`chooseWork` 汇总权重后 `random.next()*total` 加权抽样（`:216-250`）。`foodNeed = max(0.15, 1 - totalFood/(memberCount×daysOfFood+6))`，冬前 `daysOfFood=7`（`src/simulation/society/work-needs.ts:7-38`）；长者对 `chop/hunt/mine` 权重 ×0.25（`work-planner.ts:26-27, 229`）。每资源的“稀缺冷却”`isWorthIt` 避免反复去搜空的地方（`work-needs.ts:12-18, 40-42`、`src/simulation/society/tribe.ts:165-171`）。
- **`Job` 是只有 `update(tick): Job|null` 的小对象**：`{kind, update, cancel?, claimedPlant?, isExpedition?}`（`src/simulation/society/jobs/job.ts:77-84`）；`advanceJob` 用返回值替换当前任务，并在任务变化时释放 `claimedPlants` 认领（`src/simulation/society/decisions.ts:91-133`）。通用两步式任务（走到 → 原地做 N 秒）由 `Errand` 封装：`travel → work → finished/abandoned`，工作点由 `workSpot` 选在“目标半径+reach”外的干燥可站位置（`job.ts:109-140, 198-256`）。同一个目标植物用 `tribe.claimedPlants` 去重（`job.ts:142-144`）。
- **重新思考节流 + 分类打断**：`updateMind` 每 `RETHINK_SECONDS=5` + `random*4` 秒才评估是否打断（`src/simulation/society/decisions.ts:25-26, 54-68`）。`UNWAVERING_JOBS={flee,raid}` 永不打断；`STEADFACT_JOBS={defend,envoy,fight,hide,migrate}` 仅在快饿死时打断；其他任务会被快饿死、夜晚（非 `NIGHT_JOBS={clay,deliver,eat,mine,sleep,warm}` 且非远征）、远征季结束、即将冻僵打断（`:39-41, 185-223`）。危险反射每 `DANGER_CHECK_SECONDS=0.5` 独立于思考节流检查火与 `HazardMap`（`:27, 135-175`）。`decideJob` 是固定理性链：迁徙→快饿死→手持非食物→远离营地归营→夜晚取暖/睡觉→饿→送东西→取暖→儿童→成人工作（`:225-268`）。
- **需求每 tick 更新**：`updateNeeds` 用 `NEED_SECONDS=240` 归一化饥饿、保暖、精力、健康与火伤（`src/simulation/society/needs.ts:6-20, 22-101`），死亡按最弱需求归因（`:103-125`）。
- **存档清洗任务**：快照时 `savedPerson` 把 `job` 置空、非跳跃者置 `idle`，`savedTribe` 清空 `claimedPlants` 并对当前任务调 `cancel`（`src/simulation/society/society.ts:72-93`）；读档后由 `decideJob` 重新起步。

## Alternatives considered

- **硬优先级链（if hunger > x 采食，else if wood < y 砍树…）** — 最易读、可预测。但所有满足同一条件的人会在同一 tick 选择同一类工作，导致“全族同时砍树→木满→全族同时狩猎”的振荡；新增职业要插入长链并反复调阈值。权重抽样用概率天然错峰，且每项工作自包含在自己的 `offer` 里。
- **行为树 / GOAP 计划器** — 表达力强、能做多步计划（先去拿工具再去砍树）。但对本项目的工作类型（大多一步或“走到-做 N 秒-带回”）是过度设计：需要定义世界状态符号、动作前后置、重计划开销；且难以解释/调参。项目在 `docs/plan.md` 也未引入任何 BT/GOAP 依赖。
- **全局任务板/集中调度（先到先得队列）** — 便于统计与抢占。但当前每个工作都是“自己找最近目标”（`findTree/findBerries/findGame` 等），集中调度需要为每个资源维护可预留队列与跨部落优先级，复杂度和存档字段都会膨胀；项目只用 `claimedPlants: Set<number>` 做最小去重（`src/simulation/society/tribe.ts:75`）。

## Consequences

- **收益**：用约 500 行核心代码（`work-planner/decisions/needs/job`）支撑了采集、狩猎、捕鱼、农耕、建造、采矿、制作、迁徙、袭击等全部劳动；权重把“粮食紧张/入冬/缺木”等宏观压力直接转成个体行为；新职业只需在 `.ts` 追加一个 `offer` 并对 `JobKind` 加联合成员（`job.ts:18-45`）。
- **代价与已知上限**：① 没有个体技能/性格/职业记忆，也没有多步计划；② 同质化仍可能发生（例如 10 个闲置成人抽中同一类工作），靠认领与 0.3–1 天的稀缺冷却缓解；③ 任务不保存中途进度，读档后需重做，且 `orders` 类信息丢失；④ 新工作的权重与现有常量（如 build=6）需要人工调平衡；⑤ `RETHINK` 期间被新危险以外的事件改变（如目标被烧掉）要等任务自身 `update` 失败再换。
- **重访信号**：若玩家反馈“某人一直不做 X”或“某个职业永远没人干”，优先检查该 `offer` 的触发条件、权重与 `isWorthIt` 冷却；若需要“先拿工具再干活”或职业分工，再考虑引入轻量 GOAP 或给 `Job` 增加 `steps` 数组。

## Verification

- 权重与抽样：`src/simulation/society/work-planner.ts:38-185, 216-250`；时代工作：`src/simulation/society/era-work.ts:21-123`。
- 打断与决策链：`src/simulation/society/decisions.ts:39-41, 43-69, 185-268`；`Job`/`Errand`：`src/simulation/society/jobs/job.ts:77-84, 198-256`。
- 需求公式：`src/simulation/society/needs.ts:6-20, 22-125`；存档清洗：`src/simulation/society/society.ts:72-93`。
- 测试存在性：`src/simulation/society/work-planner.test.ts`、`src/simulation/society/decisions.test.ts`、`src/simulation/society/jobs/job.test.ts`（存在，未执行）。
