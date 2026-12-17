# 01-ashfolk 精华提炼卡（ESSENCE）

> 每条包含：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。共 16 条。锚点均为 `repos/01-ashfolk` 下真实路径与行号。

### 精华 1：Worker 边界上的“带时间戳命令批 + 可转移增量帧 + 单在途背压”

- **机制**：模拟装在 Web Worker（`workers/simulation-worker.ts:1-4`），主线程通过 Comlink 只调 4 个方法（`workers/simulation-worker-api.ts:20-25`）。命令不是逐条 RPC：`GameSession.send` 记录命令相对 `#pendingSeconds` 的时间戳（`game/game-session.ts:111-130`），`advance(realSeconds, commands, commandTimes)` 把命令和整帧时间一起送进 worker，worker 按时间戳切片先推进到命令时刻再执行（`simulation/simulation.ts:578-614`）。帧只回传变化量（行/区域/植被索引），并把 typed array buffer `transfer` 而不是复制（`simulation-worker-api.ts:70-105, 151-153`）。主线程同时只允许一个在途 `advance`（`game/game-session.ts:154, 231-241`）。
- **洞察**：① 命令带时间戳解决了“16× 下点暂停/放神力到底发生在哪一 tick”的语义问题，也让主线程渲染帧率与模拟 tick 完全无关；② 单在途天然形成背压：慢设备上渲染帧变少，worker 不会被请求淹没；③ 增量帧让常态同步量从“整张 640² 地图”降到 KB 级（`frame-packing.ts:58-86`）。
- **可迁移模式**：
  ```
  // main
  onFrame(dt): pending += clamp(dt,0,0.1)
    if !inflight && due(frame, pending): inflight = rpc.advance(pending, cmds.splice(0), times.splice(0))
  // worker
  advance(dt, cmds, times): for each cmd at t: stepClocks(t); exec(cmd); then stepClocks(rest)
  ```
- **边界与代价**：transfer 会 detach worker 侧 buffer，worker 必须每次新建帧数组；帧协议字段清单三处同步（`frame.ts`/`FrameBuilder`/`frameBuffers`）；命令时间戳依赖主线程采集时刻，网络/卡顿下的精确度只到一帧（≤0.1s）。
- **对自研落点**：直接采用“command batch with times + single in-flight + transferable diff frames”，从第一条代码就定契约；用代码生成/单一清单管理帧字段以避免 transfer 遗漏。

### 精华 2：固定 10Hz 模拟 tick + 墙钟/游戏钟双时间轴

- **机制**：`TICK_SECONDS=0.1`、倍速 `[1,2,4,8,16]`（`simulation/tick.ts:1-3`）。`advance` 用两套预算：`wallTimeLeft`（仅当 `hasRealTimeWork` 时消耗）与 `playingTimeLeft`（暂停时为 0，乘以 speed 得游戏秒）（`simulation.ts:45, 578-614`）。`#advanceClocks` 先用墙钟秒跑水位重算/笔刷/延迟任务，再把游戏秒累加进 `#tickBacklog`，循环最多 40 个 step，余量 clamp 到 0.1s（`simulation.ts:644-659`）。
- **洞察**：把“玩家实时交互”（拖笔刷、降雨累积、5 秒后火山喷发）和“世界演化”（火、生态、AI）解耦成两种时间，使暂停时仍可塑形、高倍速不会把一笔刷成 16 倍、卡顿不会追帧雪崩。`hasRealTimeWork` 标志让暂停且无事可做时主线程完全不发 RPC（`simulation.ts:268-278`、`game-session.ts:220-228`）。
- **可迁移模式**：系统注册时声明 `clock: "wall" | "game"`；主循环统一 `advanceClocks(wallSec, gameSec)`。
- **边界与代价**：两套时间的系统若互相读写状态（如笔刷改地形触发水位重算再影响游戏 tick），顺序必须固定为“墙钟任务先于本帧 tick”；`#tickBacklog` 裁剪会丢失超长卡顿的游戏时间（有意的取舍）。
- **对自研落点**：必抄。很多同类项目把“刷地形”和“世界 tick”混在一个步长里，导致暂停不能建造或 16× 时笔刷失控。

### 精华 3：SoA 世界网格 + 稀疏差分快照 + 生成指纹守卫

- **机制**：世界是 12 通道 `TerrainData` + 8 通道 `SurfaceFields` 等 typed array（`world/terrain-data.ts:19-32`、`world-state.ts:61-70`），每格 10m；`WorldState` 保留一份 `#generatedTerrain` 副本（`world-state.ts:195`），`snapshot()` 对 6 个地形层与 5 个地表字段存 `sparseDifference(current, generated)`（`:232-272`），加载时先 `generateWorld` 再 `applySparse`（`:274-331`）。为了防“生成器更新导致旧档错位”，对 11 个地形层 + 5 个植被通道 + 水体/桥/遗迹/矿特征做 32 位 `imul` 混合哈希，存入 `generationFingerprint`，加载不一致则 `hasLandChanged` 并弹窗（`generation-fingerprint.ts:45-111`、`saved-world.ts:335-344`、`features/saves/land-changed-dialog.tsx:35-55`）。
- **洞察**：小存档与“无需迁移生成器”是同一枚硬币的两面；指纹把“静默数据损坏”变成“显式产品提示”，是一次诚实且低成本的工程妥协。作者在 `docs/plan.md:80-100` 已写明其上限（0.6.4 因河流改动真实损坏旧档）和长期方案（把压缩基础层写进档）。
- **可迁移模式**：`snapshot = {seed, options, fingerprint, sparseDiff}`；`load = regenerate(seed, options); verify(fingerprint); applySparse`。
- **边界与代价**：任何生成改动都会让所有旧档需要“重开或接受错位”；稀疏差分的写入成本是每次保存全图扫描（O(cells)）；分散编辑使区域补丁退化。
- **对自研落点**：早期采用同方案 + 指纹；若产品要求长寿命存档，第二版就改成“基础层压缩存储（zstd/自定义 RLE）+ 指纹只作校验”。

### 精华 4：活跃集驱动的火系统（风、坡度、湿度、树冠与余烬）

- **机制**：火只维护两个 `CellSet`：`#burning` 与 `#heated`（`nature/fire.ts:55-74`），`fire.update` 无活跃格时 O(1) 返回（`:148-151`）。每个燃烧格按燃料/湿度/雪/地面可燃性算目标强度（`:238-251`），消耗地面与冠层燃料，冠层跌破初始 55% 时烧树（`:253-273`）；向 8 邻域加热量，乘上预计算的风因子 `exp(strength*1.6*influence*alignment)` 与坡度因子 `clamp(exp(1.5*slopeInfluence*rise),0.4,3)`，并额外加热下风 2 格（`:304-331`）；受热格以 0.99/tick 衰减，超过阈值（与可燃性、湿度 `(1+3w)(1+10snow)`、低温 1.6 倍相关）点燃（`:355-401`）。高冠火格按概率抛出余烬，按阻尼弹道飞行并在落点点燃或加热（`embers.ts:62-86`、`simulation.ts:876-886`）。
- **洞察**：只用 1 个活跃集 + 8 邻域 + 几个标量因子，就涌现出顺风蔓延、上坡加速、雪地阻燃、林冠火与飞火越障等读起来很自然的行为；全部参数通过 `WorldRules.fire` 暴露为乘数（`content/world-rules.ts:5-15`），便于调参和 mod 化。
- **可迁移模式**：
  ```
  for cell in burning.retain(burnCell):
    consume fuel; scatter heat to neighbors * wind[idx] * slopeFactor
    if crownFuel < initial*0.55: fellTrees(cell)
    if random < 0.04*I*(0.3+wind)*dt*embersRule: emit ember
  for cell in heated.retain(heatCell): if heat > threshold(cell): ignite
  ```
- **边界与代价**：参数敏感、无“烟/风/雨单向耦合”（雨只调用 `fire.douse`，是硬编码）；同一格最多一个火强度值，无法表达“树冠火/地表火分离”；火系统没有通用元素反应表（雨雪各自调 `douse`，龙卷风自己 `blowOut`，`docs/plan.md:56-60` 自述此痛点）。
- **对自研落点**：先抄这套“活跃集 + 因子”做最小可行火；若计划多种元素（水/油/毒/风），第二步就上“属性 + 标签反应表”，把雨/雪对火的调用改成规则。

### 精华 5：行切片地表 + 稳定段跳过 + 火后慢恢复

- **机制**：`SurfaceSystem` 每 tick 只处理 32 行（`nature/surface.ts:8, 178-194`），但传给每格的时间量乘以 `rowsPerPass=20`，所以一圈 20 tick（2 秒游戏时间）等价于全图更新；每行分 32 格段，段内若“无雪无焦、湿度为 0 或水中恒为 1、燃料回满、不是雪地/水面”则缓存为已稳定直接跳过（`:277-316`）；降水时整行更新。规则包括雪/冰融、增湿、蒸发、永久雪线、火后燃料按 `groundFuel*0.35*days*growthRate` 回补与 `scorch*0.22*days` 淡化（`:85-140, 318-379`）。
- **洞察**：把“每格每 tick 都要算”的元胞规则平摊到 20 个 tick，配段级稳定缓存，使大面积静止地形几乎零成本；代价只是变化反馈最多延迟 2 秒——对一个上帝游戏完全可接受。
- **可迁移模式**：`update(){ rows = nextRow..nextRow+32; step.seconds *= cellsPerSide/32; ... nextRow=(last+1)%N }`；稳定判定用“字段全部等于稳态且版本未变”。
- **边界与代价**：需要维护 `heightVersion/waterVersion` 缓存失效；行级传输（640 格一行）粒度较粗；`snow/wetness` 在存档里是稠密全量（`world-state.ts:50-51`）。
- **对自研落点**：用于雪/湿/温度/施肥/踩踏等弱交互慢变量；强交互（火、水）仍需活跃集，不要混用。

### 精华 6：顶极群落哈希重算 + 恢复预算演替

- **机制**：被火/爆炸/清除扰动的格子进入 `WorldState.recovering: CellSet`（`world-state.ts:451-454`）；`Succession.update` 每帧把 `days*recovering.size*2*pace` 加到 `#visitBudget`，随机访问格子（`nature/succession.ts:147-173`）；`climaxOf(world, cell)` 用与生成时相同的 `PLANTING_SLOTS[biome]` 和 `hashToUnit(col,row,salt)` 确定性地算出该格应有的灌木与树列表（`:72-124`），再按扰动年龄 `(day-disturbedDay)*groundRegrowth` 先长灌木、再长树，长树概率取决于 4 格内是否有成熟种子树（0.25 vs 0.05），超过 72 天直接算恢复完成（`:175-211`）。树/灌木先进入 `Nursery` 培育 14/3 天后才真正落位（`vegetation-growth.ts`、`nursery.ts`）。
- **洞察**：顶极状态不需要存储——只要种子 + 格哈希就能重算；恢复只是“按概率向顶极逼近”的进度游标，因此存档只多一个 `recovering` 集合和 `disturbedDay`。这比“记录每格演替阶段”省一个完整的每格数组，并且天然和生成器的植被分布一致。
- **可迁移模式**：`climax(cell) = hash(seed, col, row, biome) → species list`；`recovering` 集合 + 每帧预算随机访问；生长分阶段（苗圃 → 成株）。
- **边界与代价**：顶极只由种子与静态地形/群系决定，不考虑邻格竞争、土壤肥力变化（除 `ground.regrowth`）或玩家后续改造；如果玩法需要“动态演替路径”，需扩展为邻接传播模型。随机访问恢复集合是惰性的，远离玩家的焦土恢复会按同一速率慢慢推进（仍正确）。
- **对自研落点**：非常值得抄的“无状态生态顶极”思路；可用于森林、草地、矿脉再生、生物群落恢复。

### 精华 7：加权随机的工作选择（效用 AI 的极简形态）

- **机制**：`WORK_OPTIONS` 是 `{kind, offer(tick, construction): {weight, start}|null}` 列表（`society/work-planner.ts:38-185`）；每个 `offer` 检查触发条件并返回权重（如 `gather: 4×foodNeed`、`hunt: 3.2×foodNeed + 冬?1.5:0`、`tend: 9`、`build: 6`），`chooseWork` 对所有可提供项做一次加权随机抽样（`:216-250`）。`foodNeed = max(0.15, 1 - food/(members×daysOfFood + 6))`，冬前 `daysOfFood=7`（`work-needs.ts:7-38`）；长者重体力权重 ×0.25（`work-planner.ts:26-27, 229`）；`isWorthIt` 用每资源最后稀缺日做冷却（`work-needs.ts:12-18`）。
- **洞察**：无需行为树/GOAP 就能产生“缺粮时采集权重压过砍树、冬前多打猎、缺木时伐木上升、老人少干重活”的合理分工；权重是显式可调的“欲望强度”，比硬优先级更能避免全体同时切换任务造成的震荡（概率化错峰）。
- **可迁移模式**：`offer()` 返回 `{weight, start}`；`weightedPick(random, offers)`；任何新工作只需追加一项而不改调度器。
- **边界与代价**：没有个体技能/性格/职业记忆；权重间可能相互淹没（如食物权重 4×need 与 build 常量 6 的相对关系需要调参）；多个人可能同时被同一目标吸引（靠 `claimedPlants` 与冷却缓解，非全局任务板）。
- **对自研落点**：在中小规模（<500 人）可长期使用；要加“优先级/紧急任务”只需把紧急项权重设为 `Infinity`-like 或先做优先级队列；要防止同质化可加“最近做过的任务权重衰减”。

### 精华 8：Job 状态机 + 可打断性分类 + 理性优先级链

- **机制**：`Job{kind, update(tick): Job|null, cancel?, claimedPlant?, isExpedition?}`（`jobs/job.ts:77-84`），`advanceJob` 用返回值替换当前任务并释放不再认领的植物（`decisions.ts:91-133`）；`Errand` 封装 travel→work→finished/abandoned，工作位置 `workSpot` 取“目标半径+reach”外的干燥站立点（`job.ts:128-140, 198-256`）。`updateMind` 每 5–9 秒重新考虑是否打断（`decisions.ts:54-68`）；打断规则按 `UNWAVERING={flee,raid}`、`STEADFACT={defend,envoy,fight,hide,migrate}`、`NIGHT_JOBS` 分类，叠加饥饿/夜晚/远征季/将冻僵四种条件（`:39-41, 185-213`）；`reactToDanger` 每 0.5 秒独立于思考节流检查火与危险区（`:135-175`）。`decideJob` 是固定的理性优先级链：迁徙 > 饿死 > 送东西 > 归营 > 夜晚 > 吃 > 送 > 取暖 > 儿童 > 成人工作（`:225-268`）。
- **洞察**：把“长期任务”与“何时重新评估”解耦：平时不打断，避免朝令夕改；危险/生存例外走快速通道。Job 是数据对象，天然可序列化（快照时清空任务、读档后重新决策，`society.ts:72-81`），避免了保存闭包。
- **可迁移模式**：`enum Urgency { Ignore, OnlyIfStarving, Always }` 绑定到 job kind；`tickJob()` 返回下一个 job；重新规划间隔带随机抖动（`5+rand*4`）。
- **边界与代价**：任务无法保存“进行到一半”的中间进度（读档后重做）；打断与认领释放有边界情况（`decisions.ts:108-113` 专门处理 `next.claimedPlant === current.claimedPlant`）；`STEADFACT` 任务的成员在夜晚/远征外仍可能被饿死打断，需要按玩法调整。
- **对自研落点**：这套“Job 对象 + 优先级链 + 节流打断”是 RimWorld/WorldBox-like 最实用的工人 AI 骨架，建议直接仿写。

### 精华 9：建筑“规划器顺序 + 存钱目标 + 停滞搁置 + 36 次随机选址 + 整平”

- **机制**：`PLANNERS` 12 个函数按固定顺序给出可选计划（`society/camp-plan.ts:36-49`），`buildingPlans` 还让围墙把其他建筑限制在墙内（`keptInside`，`:292-317`），住所通过 `upgradePlan` 替换旧建筑（`:198-216`）；`constructionNeeds` 取前 3 个未搁置计划成本作为“存钱目标”（`construction.ts:104-112`），使伐木/采黏土权重提前为未来建筑储备。付不起时若同一目标卡住超 2.5 天则 `stalled[kind]=day+1.5` 跳过（`:74-96`）。选址在环带内随机试 36 次，检查中心与整圈占地可走/非水池/坡度/占用/建筑间距/干燥路径；需要整平的建筑还要求 `unevenness ≤ DEEPEST_LEVELING`（`:114-153, 179-201`）。落成时一次扣资源、清植物、整平、登记槽位（`:236-264`）。
- **洞察**：用“有序愿望清单 + 财务预存 + 超时跳过”代替复杂的经济规划求解；随机采样 + 硬约束过滤简单且对地形不敏感；把“营地美化/防御圈”编码为 `extent` 并把其它建筑限制在圈内，是极低成本的聚落形态控制。
- **可迁移模式**：`plans = PLANNERS.map(p => p(tribe, ctx, owned)).filter(Boolean).sort(byPriority)`；`affordable = plans.find(canAfford)`；`needs = sum(plans.slice(0,3).cost)`；`place(): for 36: sample ring; if valid return`。
- **边界与代价**：规划器顺序硬编码，不能按地形/局势动态权衡；`isClearOfOthers` 对所有建筑线性扫描；随机选址失败会推迟 1.5 天，极端地形下可能长期不建。
- **对自研落点**：直接可用；规模大时把选址改成基于“适宜度图”的候选格采样（预先每 N 秒算一次），并把规划器做成可配置优先级表。

### 精华 10：科技双门槛 + 知识截留 + 世界事件教学

- **机制**：科技是 19 项的线性有向图（`content/technologies.ts:3-174`）；`upcomingTechnology` 取数组中第一个未掌握且前置全满足的项（`:188-197`）；每日知识 = `24 + 4.5×成人 + 5×长者 + 0.05×faith + 4×作坊 + 2×图腾` 乘规则（`tribe-life.ts:17-21, 84-90`）；知识 ≥ cost 但材料不足时把 `knowledge` 截留在 `cost`（`:101-109`），满足后扣 15% 并发现（`progress.ts:41-50`）。闪电劈中 300m 内或营地旁出现野火会直接教会 `fire`（`lightning.ts:51-59`、`tribe-life.ts:93-95`）；发现 `spear/archery` 立即发放初始装备（`progress.ts:30-39`）。
- **洞察**：材料门槛把“知识积累”与“资源生产”绑成一个循环（没有矿就没有铜器时代），知识截留防止玩家挂机囤满科技一路秒跳；事件教学让神力/天气产生可被部落“观察学习”的叙事。
- **可迁移模式**：`Tech{id, cost, requires[], needs?: {resource, amount}}`；`discover()` 统一副作用（装备、编年史、时代公告）。
- **边界与代价**：线性 `nextTechnology` 意味着科技顺序被数组顺序锁死，玩家无法选择分支（如先发展渔业还是畜牧业）；材料门槛若地图缺矿会永久卡住（`settlement.ts` 的探矿迁徙部分缓解）；知识源（作坊/图腾/信仰）较少，深度有限（路线图把“Deeper tribes”列为 Next）。
- **对自研落点**：做成带前置图的 DAG 并允许“可并行研究”会更好；知识截留与事件教学可直接抄。

### 精华 11：双层寻路（40m 区域图 + 格内 A*）与直线 LOS 快速路径

- **机制**：`LandAreas` 以 40m 块洪泛出可走 area、扫边建 CSR 邻接表（含溪跳与桥边）、BFS 求连通区域（`agents/land-areas.ts:434-541, 641-700`）；`route()` 先 `isClear` 直线判定（`navigation.ts:133-139`、`land-areas.ts:154-166`），否则 area A*（锚点启发）→ 逐段在允许的 area 集合内做 cell A*（octile 启发）→ `#straighten` 拉到 LOS 极限（`land-areas.ts:204-234, 341-391, 705-842`）。桥面用 0.5m 采样确认全程在桥上（`:392-406`）。导航只在 `heightVersion/waterVersion/footingChanges` 变化时重建，且每 50 tick 才检查（`navigation.ts:52-73`、`simulation.ts:635-637`）。
- **洞察**：把“寻路”变成“粗图找方向 + 局部细搜 + 直线拉直”，既保留地形坡度代价，又把单次开销压到可接受；显式桥边让两岸不连通但可过桥的判定干净；`walkLength`/`isWithinWalk` 用粗图长度给“值不值得走”提供廉价判据（`navigation.ts:87-95`）。
- **可迁移模式**：`areaOfCell`、`edgeStart/edgeTarget/edgeCost/edgeCrossing`、`searchAreas → refineLeg → straighten`；重建只需 area 洪泛 + 边扫描。
- **边界与代价**：重建全图成本 O(cells + edges)；区域内被新障碍堵死时可能退化直连；单格 10m 分辨率下细粒度绕障依赖移动层 steering（`movement.ts:352-393` 七向偏转 + 4m 障碍缓存 + 卡住 2.5s 重规划 3 次放弃）。
- **对自研落点**：直接复用；若地图更大/动态障碍多，把 area 图做增量更新或改为 HPA* 预计算。

### 精华 12：环境-火-人-建筑共享的“危险区”抽象与反射式撤离

- **机制**：所有灾害（龙卷风、爆炸、地震、核弹、火山等）在造成伤害的同时向 `HazardMap` 写入 `{x, z, radius, remainingSeconds}`（如 `tornadoes.ts:121`）；`SocietySystem` 的个人 AI 每 0.5 秒查 `hazards.dangerNear(x,z,DANGER_AWARENESS)`，命中直接切换 `FleeJob`（`decisions.ts:135-175`）；动物也读同一 `FaunaThreats.dangerNear`（`simulation.ts:692-696`）；`#keepAgentsApart` 每 2 tick 对未被抓的人与动物做简单分离（`simulation.ts:919-935`）。
- **洞察**：把“危险”抽成时空圆，灾害实现无需知道 AI 细节，AI 无需知道灾害种类；既统一了逃跑、害怕（动物 `scare`）与 UI 危险可视化的数据源，也让“灾难中的人群反应”自动成立。
- **可迁移模式**：`DangerZone{radius, timeLeft, x, z}` 列表 + 空间查询 + AI 反射层。
- **边界与代价**：只表达圆形瞬时危险，无法表达“河流被污染”“上游火线逼近”等方向性/持续性危险；0.5 秒检查间隔下可能会有人短时站进新危险区；`HazardMap` 具体衰减实现未细读（`agents/hazards.ts` 只知接口）。
- **对自研落点**：必抄，作为“事件→AI”的唯一通道，避免每个灾害直接操作每个实体。

### 精华 13：渲染 LOD 的三板斧：PatchGrid 实例化、植被块桶+稀疏、动态分辨率

- **机制**：① 地形/水按 patch 切块，每档细节一份 `InstancedBufferGeometry`，实例属性 `origin` 指向 patch 坐标；每帧视锥裁剪 + 距离层级，仅层级变化时重填实例（`rendering/terrain/patch-grid.ts:79-203`），地形与水面共享同一 `patchLevels`（`terrain-view.ts:100-119`、`world-renderer.ts:384-388`）。② 植被按 16 格块分桶（物种:变体），远档把所有变体合并为远变体且只保留 1/3 植物，只有变化索引写回（`rendering/vegetation/vegetation-chunks.ts:25-28, 70-111`）。③ 角色按 70/120/420 距离档降级（`people-view.ts:57-61`）；画质预设控制草实例数、云数、阴影贴图、DPR（`render-quality.ts:17-51`）；`ResolutionGovernor` 根据平滑帧时动态缩/放像素比（`game/resolution-governor.ts:1-70`）；`FramePacer` 失焦 30fps、空闲 60fps（`game/frame-pacer.ts:1-40`）。
- **洞察**：所有 LOD 都是“按块/按实例/按距离”的显式 integer level，而不是引擎内置 LOD，因而能与增量数据（高度 patch、植物索引）精确对接；共享水陆层级避免水边裂缝，这是很多自研项目常忽略的细节。
- **可迁移模式**：`level = levelWithin(dist, LEVEL_DISTANCES, detail)`；每 level 一个 mesh/geometry，`instanceCount` + `origin` 实例属性；`sparseKeep = hash(plant) < 1/3`。
- **边界与代价**：CPU 侧每帧仍要遍历全部 patch 计算距离与视锥；`mesh.frustumCulled = false` 靠手动裁剪；换材质/加新视图需要理解这套实例化；与 three.js WebGPU/TSL 强绑定（`docs/plan.md:58-61` 提到着色器需自行处理 patch step，否则远景出错）。
- **对自研落点**：若不用 WebGPU，也可在 Unity/Godot 里用同等“块 + 层级 + 实例化”思路；共享层级与稀疏保留策略可直接照搬。

### 精华 14：无资产程序化模型 + 调色板实例化

- **机制**：树按 `PlantDetailLevel`（far/low/medium/high）用不同分支深度、锥体分段、树冠裙边齿数程序生成（`models/plants/tree-mesher.ts:33-84`）；人由骨架 + 关节关键帧（`human-clips.ts:20-80`，如砍树/挖矿/拉弓各关节角度序列）+ 调色板色槽（`people-view.ts:38-48`）合批渲染；动物、建筑、云、地形材质同样程序化。角色数据只从帧的 Float32 缓冲取位置/朝向/姿态码/携带物/武器/配色 seed（`world/agent-buffers.ts`）。
- **洞察**：完全无二进制模型资产，却有统一画风与可生成 LOD；调色板让“部落颜色/时代材质”成为实例数据而非新网格；关键帧用手工角度表表达动作，内存极小且便于程序混合。
- **可迁移模式**：`buildTree(species, detailLevel) → MeshData`；`skeleton + poseClip(name, phase) → bone rotations`；渲染按“部件 + 色槽”合批。
- **边界与代价**：开发成本高、美术上限受程序生成限制；模型/动画与渲染强耦合；本调研只读了两个头部文件，具体网格质量未逐行核验。
- **对自研落点**：小团队可先做“几何体 + 色槽 + 程序摆动”的简化版，把 LOD 与合批一开始就纳入；若买得起资产，可保留“数据驱动外观”的接口设计。

### 精华 15：关系-怨恨-厌倦模型与“紧迫度 → 概率”的袭击触发

- **机制**：每对部落有 `Relation{standing(-100..100), stance, isKin, first/second{grievance, weariness, deaths}, truceUntilDay, envyId}`（`rivalry/relations.ts:25-42`）；stance 用带滞回的阈值（-50/-35、-15/-8、30/22，`:59-73`）；`aggrieve` 同时加 grievance 扣 standing 并记 `lastGrudge`（`:91-95`）；每日 `settle` 用指数衰减让 standing 回归基线（亲属 25、陌生人 -5、停战 20）并衰减 grievance/weariness（`:105-116`）。袭击判定 `urgency = clamp((grievance-18)/40,0,1) + clamp((-60-standing)/80,0,0.5)` 再乘 `(1-weariness/70)`，概率 `1-exp(-2.2*urgency*rivalryRule*days)`（`raid-campaigns.ts:96-102, 273-299`）；可袭击还需人口、粮食、季节、距离、休整/哀悼期等 8 项检查（`:331-359`）。袭击结束按战利品/烧毁/阵亡给双方加 grievance/weariness（`:77-94, 384-447`）。
- **洞察**：用 2 个标量（grievance 指向“委屈”，weariness 指向“打累了”）+ 1 个 standing 位置，就能产生“摩擦→怨恨累积→袭击→两败俱伤→厌倦/停战→缓慢修复→再冲突”的历史循环；滞回阈值避免 stance 在边界抖动；指数衰减让所有心情自然回落。
- **可迁移模式**：`pair relation = {standing, grievance, weariness}`；`daily: standing += (rest - standing)*(1-e^{-0.06d}); grievance *= e^{-0.12d}`；`chance = 1 - exp(-rate*urgency*days)`。
- **边界与代价**：没有同盟、贸易、婚姻、宗教等正向互动（路线图列为 Next）；grievance 只增不减（除非停战/衰减）；“和平”靠 envoy 与停战计时，不是结构性外交。
- **对自研落点**：这是宏观历史“有记忆但不复杂”的优秀最小模型，可直接移植为 WorldBox-like 的国家/部落关系层，再按需加正向互动。

### 精华 16：时序上的“先移到命令时刻再执行”与快照一致性守卫

- **机制**：`Simulation.advance` 不是“先跑完 dt 再处理所有命令”，而是按 `commandTimes` 把区间切分，命令在对应时刻插入（`simulation.ts:588-611`）；`snapshot()` 在 `#hasPendingEdits`（笔刷、抓取、定时任务、水位待结算）时返回 `null`（`:272-278, 340-343`），`GameSession.saveWorld` 先 `whenIdle()` 再 `update(0)` 冲刷未发命令再等空闲（`game-session.ts:132-145`），`WorldSaver` 对 `null` 重试 6 次×500ms（`world-saver.ts:6-7, 62-76`）。加载时 `restore` 固定顺序并让依赖方在之后重建（如 `navigation.rebuild()` 在 `world.restore` 后，`rivalry.restore` 在 `society.restore` 后，`simulation.ts:375-410`），正在跨桥的动物会重寻路（`faunaToRestore`，`:132-165`），袭击者任务由 `raiders` 重建（`raid-campaigns.ts:130-138`）。
- **洞察**：把“时间点精确性”和“快照边界一致性”当成与玩法同等重要的不变量；用一个返回 `null` 的 snapshot 把“状态暂时不可存”显式化，比在 worker 里阻塞等待更简单；读档不是把对象 `Object.assign` 回去，而是分阶段恢复 + 派生索引重建。
- **可迁移模式**：`SaveOutcome = "saved"|"unchanged"|"busy"|"failed"`；`whenIdle → flush → idle → snapshot`；`restore(): world → derived(nav/water) → sections → rules → derived(obstacles/homes)`。
- **边界与代价**：读档后人的当前任务丢失（需重新决策），水面/火等有 `pending` 时无法即时存档，自动存档若恰逢玩家连续拖笔刷可能反复 busy；恢复顺序需要人工维护（新增系统易漏）。
- **对自研落点**：必抄“snapshot 拒绝半结算 + 读档后重建派生索引”两条纪律；可以进一步做“确定性命令日志”消除对空闲等待的依赖（`docs/plan.md:617-637` 的下一步正是命令化模拟）。

---

**精炼对照表（精华 ↔ 源码位置）**

| 精华 | 核心锚点 |
|---|---|
| 1 Worker/命令批/背压 | `workers/simulation-worker-api.ts:70-105, 144-194`；`game/game-session.ts:111-164, 214-241`；`simulation/simulation.ts:578-614` |
| 2 双时间轴 | `simulation/tick.ts:1-3`；`simulation/simulation.ts:45-46, 268-278, 644-659` |
| 3 稀疏快照+指纹 | `simulation/world/world-state.ts:232-331`；`generation/generation-fingerprint.ts:45-111`；`simulation/saved-world.ts:335-344` |
| 4 活跃集火 | `simulation/nature/fire.ts:148-251, 304-331, 388-401`；`world/cell-set.ts` |
| 5 行切片地表 | `simulation/nature/surface.ts:8-24, 178-235, 277-379` |
| 6 顶极演替 | `simulation/nature/succession.ts:72-124, 147-211`；`simulation/nature/vegetation-growth.ts:107-166` |
| 7 加权工作 | `simulation/society/work-planner.ts:38-185, 216-250`；`work-needs.ts:7-38` |
| 8 Job 状态机 | `simulation/society/decisions.ts:43-133, 185-268`；`jobs/job.ts:77-84, 198-256` |
| 9 建筑规划 | `simulation/society/camp-plan.ts:36-49, 198-216, 292-317`；`construction.ts:36-153, 179-264` |
| 10 科技双门槛 | `content/technologies.ts:188-197`；`society/tribe-life.ts:84-113`；`society/progress.ts:18-50`；`powers/lightning.ts:51-59` |
| 11 分层寻路 | `simulation/agents/land-areas.ts:204-234, 341-391, 434-541, 705-842`；`navigation.ts:52-73, 133-208` |
| 12 危险区 | `simulation/society/decisions.ts:135-175`；`simulation/powers/tornadoes.ts:121`；`simulation/simulation.ts:919-935` |
| 13 渲染 LOD | `rendering/terrain/patch-grid.ts:79-203`；`rendering/vegetation/vegetation-chunks.ts:25-111`；`game/resolution-governor.ts:1-70` |
| 14 程序化模型 | `models/plants/tree-mesher.ts:33-84`；`models/people/human-clips.ts:20-80`；`rendering/agents/people-view.ts:38-76` |
| 15 关系-袭击 | `simulation/society/rivalry/relations.ts:4-116`；`rivalry/raid-campaigns.ts:96-102, 197-299, 331-359, 384-447` |
| 16 时间点精确+快照守卫 | `simulation/simulation.ts:272-278, 340-410, 578-614`；`game/game-session.ts:132-145`；`features/saves/world-saver.ts:40-116` |
