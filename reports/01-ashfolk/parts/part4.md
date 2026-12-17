
## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 原则：以下只列“机制 + 为什么 + 落地要点 + 来源锚点 + 适配代价”，不写通用教科书内容。适配代价按“小/中/大”估计，指从零实现或改造成本与风险。

### Must（没有它，中后期必然返工）

1. **Worker 边界 + 带时间戳命令批 + 可转移增量帧 + 单在途背压**
   - 为什么：模拟与渲染帧率解耦；命令落在正确的模拟时刻；typed array 零拷贝；慢机器不堆 RPC。
   - 落地要点：`SimulationWorkerApi = { advance(realSeconds, commands[], commandTimes?), createWorld, loadWorld, saveWorld }`；命令用判别联合 + schema 校验；帧对象只含 typed array/纯数据；`transfer(frame, buffers)`；主线程只允许一个在途 Promise（`#request`）。
   - 锚点：`workers/simulation-worker-api.ts:20-25, 70-105, 144-159`、`game/game-session.ts:147-164, 214-241`、`simulation/simulation.ts:578-614`、`simulation/commands.ts:49-95`。
   - 代价：中。需要设计好帧格式、buffer 生命周期（transfer 后 worker 侧失效）与错误/重连路径。

2. **固定 tick（10Hz）+ 倍速/暂停 + 墙钟/游戏钟分离 + 积压上限**
   - 为什么：可复现的模拟步长；暂停时仍可塑形/降雨/延迟任务；高倍速不放大笔刷；卡顿不追帧雪崩。
   - 落地要点：`TICK_SECONDS`、`SIMULATION_SPEEDS`、`MAXIMUM_REAL_SECONDS`、`MAXIMUM_TICKS_PER_ADVANCE`、`#tickBacklog` clamp；`#advanceClocks(wallSeconds, playingSeconds*speed)`；`hasRealTimeWork` 标记触发主线程发 RPC。
   - 锚点：`simulation/tick.ts:1-3`、`simulation/simulation.ts:45-46, 268-278, 578-659`。
   - 代价：小–中；关键是明确哪些系统用墙钟、哪些用游戏钟，并把它写进契约。

3. **SoA typed-array 世界网格 + 变更追踪（行位图 + 区域包围盒 + 实体索引增量）**
   - 为什么：640² 格世界用对象数组内存与 GC 都不可接受；增量同步让常态帧只有 KB 级。
   - 落地要点：`TerrainData`/`SurfaceFields` 通道表；`RowChangeTracker(markRow/markRows/takeRuns)`；`RegionChangeTracker`；`WorldChangeReader`；渲染端 `Mirror` 只处理变化。
   - 锚点：`world/terrain-data.ts:19-32`、`world/change-tracking.ts:54-133`、`game/world-mirror.ts:168-193`、`rendering/world-changes.ts:22-37`。
   - 代价：中。注意分散编辑会让包围盒退化，可加 quadtree/多矩形列表改进。

4. **种子确定性生成管线 + 生成指纹守卫存档**
   - 为什么：世界无需全量保存，只需“种子 + 稀疏差分”；生成器改动会悄悄破坏旧档，指纹把“静默错位”变成“显式提示”。
   - 落地要点：`generateWorld(seed, options)` 固定阶段与随机流；所有撒布用整数哈希或固定抽取顺序；`generationFingerprint` 覆盖基础层与关键特征；存档带 `generationFingerprint`，加载先重生成再比对；不一致则 `hasLandChanged` 弹窗由玩家决定。
   - 锚点：`generation/world-generator.ts:173-330`、`generation/generation-fingerprint.ts:45-111`、`simulation/saved-world.ts:335-344`、`features/saves/land-changed-dialog.tsx:35-55`。
   - 代价：中。长期应从“指纹拒绝”升级为“存档内置压缩基础层”（`docs/plan.md:95-98` 的建议）。

5. **地表字段闭环（燃料/湿度/雪/焦）+ 活跃集火系统 + 演替/苗圃**
   - 为什么：天气、火、植被、农业共享同一组格子字段；活跃集避免每 tick 扫全图；顶极群落按格哈希确定，恢复过程不存状态。
   - 落地要点：每格 `fire, heat, fuel, wetness, snow, scorch, canopyFuel, initialCanopyFuel, disturbedDay`；`CellSet`；风因子预计算、坡度因子、着火阈值公式；`recovering: CellSet` + `visitBudget` 随机访问；`climaxOf` 用同一种子哈希。
   - 锚点：`simulation/nature/fire.ts:148-194, 238-251, 304-331, 388-401`、`world/cell-set.ts`、`simulation/nature/succession.ts:72-124, 147-211`、`simulation/nature/surface.ts:178-194`。
   - 代价：中。参数多且敏感，宜提供可视化世界规则乘数以便调参。

6. **部落：效用加权随机的工作选择 + 可组合 Job 状态机 + 中断优先级**
   - 为什么：几十到上百人、十余种工作的调度，用 GOAP/行为树成本高且难调；权重模型用很少代码得到合理的“忙时全员采集、冬天打猎、缺木砍树”的涌现行为。
   - 落地要点：`WorkOption{kind, offer(tick, construction): {weight, start}|null}`；`chooseWork` 加权抽样；`Job{kind, update(tick): Job|null, claimedPlant?, isExpedition?}`；每 5–9 秒 `rethink`；`UNWAVERING/STEADFACT/NIGHT_JOBS` 分类；`claimedPlants` 认领去重。
   - 锚点：`simulation/society/work-planner.ts:38-185, 216-250`、`simulation/society/decisions.ts:43-113, 185-268`、`simulation/society/jobs/job.ts:77-84, 198-256`。
   - 代价：中。需要为每个新工作定义触发条件与权重，并防止同质化选择。

7. **层次化寻路：粗区域图 A\* + 细格 A\* + 直线 LOS 快速路径 + 岸边 BFS**
   - 为什么：全图 A\* 在 40 万格上每次寻路都太贵；大部分移动可直线到达；区域图把搜索压缩两个数量级；桥/溪跳作为显式边。
   - 落地要点：40m 块内洪泛成 area；area 图 CSR 打包边（含 `crossing` 标记）；`route` 先 `isClear`，否则 area A\* → 每段在允许的 area 集合内 cell A\* → 拉直（lookahead 32）；`nearestWalkableSpot` 吸附；`shoreSteps` 多源 BFS。
   - 锚点：`simulation/agents/land-areas.ts:44-54, 99-113, 204-234, 341-391, 434-541, 705-842`、`simulation/agents/navigation.ts:52-73, 133-208`。
   - 代价：大。建议直接移植结构（约 1100 行），并配“导航重建耗时”指标。

8. **存档：稀疏差分 + 名称表 + 资源迁移 + IndexedDB 元数据/状态分离 + 等空闲/忙重试**
   - 为什么：小体积、可兼容旧档、可避免把“半结算”状态写盘；元数据列表可快速渲染存档界面。
   - 落地要点：`sparseDifference(current, generated)`；`PLANT_SPECIES_NAMES`；`migrateSavedResources`；`snapshot()` 在 `hasPendingEdits` 时返回 null；`GameSession.saveWorld` 先 `whenIdle`，必要时 `update(0)` 冲刷命令；`WorldSaver` `unchanged/busy/failed/saved` 四态 + 重试。
   - 锚点：`simulation/world/world-state.ts:232-272`、`simulation/saved-world.ts:14, 87-213, 284-344`、`simulation/saved-resources.ts:7-80`、`game/game-session.ts:132-145`、`features/saves/world-saver.ts:40-116`、`features/saves/save-database.ts:13-16, 116-124`。
   - 代价：中。

### Should（强烈建议）

9. **数据目录 + zod 参数元数据驱动的规则面板**
   - 为什么：新增建筑/科技/作物/神力只需加一条记录；参数范围与默认值集中在一处，UI 自动生成，避免前后端两套校验。
   - 落地要点：`Record<Kind, Definition>`；`rangeParameter/choiceParameter/toggleParameter`；`POWERS[id].parameters` 直接用于 `power-settings`；`worldRulesSchema` 分组与乘数。
   - 锚点：`content/buildings.ts:4-20, 30-42`、`content/powers.ts:27-200`、`content/parameters.ts`、`content/world-rules.ts:4-67`、`features/world/world-store.ts:24-26`。
   - 代价：小–中。

10. **建筑规划器顺序 + “存钱目标 + 停滞搁置” + 36 次随机选址 + 整平 pad**
    - 为什么：固定优先级链让营地按“火→棚屋→仓库→窑→粮仓→矿→…”有序发展；搁置机制防止缺一种材料卡死所有建设；随机采样避开复杂地形约束求解。
    - 落地要点：`PLANNERS[]`；`savingGoals` 前 3 个计划；`stalled/postponed` 计时；`isBuildable` 检查占地每格坡度/占用/离岸/干燥路径；`planPad/levelPad` 在坡度敏感建筑下整平。
    - 锚点：`simulation/society/camp-plan.ts:36-49, 89-105, 172-317`、`simulation/society/construction.ts:36-153, 179-201, 236-264`。
    - 代价：小–中。

11. **“发现”双门槛：知识进度 + 材料需求，外加 15% 知识折损与事件教学**
    - 为什么：防止知识囤积跳过资源阶段；闪电/野火教会“火”的规则让世界事件有可感知后果。
    - 落地要点：`nextTechnology` 线性顺序；`isReadyToDiscover` 检查 `needs`；不足时 `knowledge = cost`；扣除 15%；`equipDiscovery` 发初始装备；`teachFire`。
    - 锚点：`content/technologies.ts:188-197`、`simulation/society/progress.ts:18-50`、`simulation/society/tribe-life.ts:84-113`、`simulation/powers/lightning.ts:51-59`。
    - 代价：小。

12. **危险区 `HazardMap` + 反射式撤离 + 群集分离**
    - 为什么：所有灾害只需写一个有时间衰减的圆，就能让所有人/动物统一“先跑再说”，无需灾难逐个通知 AI。
    - 落地要点：`DangerZone{radius, remainingSeconds, x, z}`；`dangerNear` 查询；`reactToDanger` 每 0.5 秒；`keepApart` 每 2 tick。
    - 锚点：`simulation/agents/hazards.ts`、`simulation/society/decisions.ts:135-175`、`simulation/simulation.ts:919-935`、`simulation/powers/tornadoes.ts:121`。
    - 代价：小。

13. **渲染 LOD 与增量更新：地形/水面共享 patch 层级、植被块桶与稀疏、角色距离档、动态分辨率**
    - 为什么：浮岛场景近看要细节、远看要帧率；共享水陆层级避免接缝；自适应分辨率兜底慢设备。
    - 落地要点：`PatchGrid`（instanced geometry + 每帧按距离选档 + 视锥裁剪）；`VegetationChunks`（16 格块 + 物种变体桶 + 远变体合并 + 1/3 稀疏）；`levelWithin`；`ResolutionGovernor`；`FramePacer` 空闲/后台降频。
    - 锚点：`rendering/terrain/patch-grid.ts:79-203`、`rendering/terrain/terrain-view.ts:27-119`、`rendering/vegetation/vegetation-chunks.ts:25-28, 70-93, 109-111`、`game/resolution-governor.ts:1-70`、`game/frame-pacer.ts:1-40`。
    - 代价：大（与渲染管线强绑定）。

14. **程序化模型 + 调色板实例化 + 关键帧程序动画**
    - 为什么：没有任何 glb/fbx 资产却能有“画风统一”的树、人、建筑、动物、云；零资产体积；LOD 可程序生成；换部落颜色只需改色槽。
    - 落地要点：网格构建器（`MeshBuilder/shapes/tubes`）、`tree-species/tree-mesher` 按 `PlantDetailLevel` 生成；`PartBatches` + `PaletteLayout`（骨骼色槽）；`human-clips` 关节角度关键帧 + `rig/curves`。
    - 锚点：`models/plants/tree-mesher.ts:33-84`、`models/people/human-clips.ts:20-80`、`rendering/agents/people-view.ts:38-76`、`models/rig/`。
    - 代价：大；适合小团队长期打磨，或改用现成低模。

### Nice（有余力再做）

15. **地形修改后的水文重算与湖面缓升**（去抖 0.7s、重跑汇流、5 秒 easeOut 抬升、重规划桥、淹没建筑/遗迹）
    - 锚点：`simulation/world/water-recomputation.ts:11-16, 101-193, 241-329`；代价：大，且大岛全图重算有卡顿风险。
16. **多级声景：发射器桶分组 + 24 声部抢占 + 4 总线 + 昼夜/天气环境采样**
    - 锚点：`audio/sound-engine.ts:6-16, 81-118`、`audio/world-sounds.ts:20-40, 54-97`；代价：中。
17. **编年史事件流 + HUD 通知节流**（18 类事件、300 条历史、4 条通知 7 秒过期、125ms 刷新节流）
    - 锚点：`simulation/chronicle.ts:1-69`、`game/game-session.ts:13, 260-269`、`features/world/world-store.ts:9-22, 108-199`；代价：小。
18. **视觉金场景 + 三尺寸截图回归 + 种子指纹测试**（`tests/scenes.ts`、`bun run shots`、`generation-fingerprint.test.ts`）
    - 锚点：`AGENTS.md:24-35`、`tests/scenes.ts`、`generation/generation-fingerprint.test.ts`；代价：小–中，但对长期稳定极有价值。
19. **状态机化的持久灾害**（火山/龙卷/黑洞/下落核弹以 tick 计时，可暂停、可中途存档；旧档字段按默认值兼容）
    - 锚点：`simulation/powers/falling-bombs.ts:6-17, 68-80`、`simulation/powers/tornadoes.ts:38-75`、`simulation/saved-world.ts:87-198`；代价：中。

## 12. 避坑、失败教训与未竟之处

（先说明：`rg "TODO|FIXME|HACK|XXX|workaround|deprecated|obsolete"` 在 `src/tests/scripts/worker/docs` 的非测试源码中**零命中**——项目纪律较好，问题主要写在 `docs/plan.md`、`docs/roadmap.md`、`DOCS-DELTA.md` 与 AGENTS 规则中，而不是注释里。）

1. **存档依赖生成器，且已真实出过事故**
   - 证据：`docs/plan.md:85-91` 自述“Loading a save does not read the world from the save… regenerates the island… then applies sparse differences”，并记录“The river work merged after 0.6.4 changes the islands, so a 0.6.4 save now restores its edits onto new rivers.”；`generation-fingerprint.ts` 与 `saved-world.ts:335-344` 是事后补的守卫，只能提示“land changed”，不能迁移。
   - 触发条件：任何改动 `generateWorld` 的层/特征/抽取顺序（包括改参数默认值 `shrubDensity/slopeRounding`）。后果：旧档地形错位，玩家可能看到建筑悬空、桥不对位。
   - 教训：要么把“生成器版本”纳入存档并允许加载旧生成器副本，要么像文档说的把基础层压缩进档；至少要做指纹并在发布说明声明。

2. **确定性只是“V8 内、当前抽取顺序下”的确定性**
   - 证据：`docs/plan.md:126-148`（`RandomSource.derive` 依赖父流抽取次数；`hashToUnit` 是 `Math.sin` 哈希“has lattice collisions and depends on the engine's Math.sin”；“One engine. Determinism means within V8.”）；`shared/math.ts:52-56` 的实现；`AGENTS.md:54-55` 要求“keep the order of draws stable”。
   - 触发条件：调整生成/模拟中任何一次随机抽取顺序（哪怕只是新增一个 `random.next()` 在循环里）、换浏览器引擎、做联机回放。后果：同一个 seed 生成不同世界，金种子测试失败或联机分叉。
   - 教训：若目标是联机/回放，从第一天就用整数哈希（`Math.imul` + `fmix32`）、每系统独立流并保存状态、自实现跨引擎一致的数学函数；不要等到“Later”。

3. **“每新增一种元素/神力都要手工牵线”的扩展瓶颈**
   - 证据：`docs/plan.md:50-79`：火山合并改 35 个文件，手工具 41 个，手抛光 23 个；神力注册 4 处；元素交互按对硬编码（`element-powers.ts` 的 `rainPower/snowPower` 调 `fire.douse`，龙卷风 `tornadoes.ts:107` 的 `blowOut` 与 `BuildingSystem.blowOut`，燃烧建筑 `#burn` 直接 `fire.addHeat`）。
   - 触发条件：新增第 30 个神力或一种新元素（如风、毒、油）。后果：容易漏改某处（比如新元素忘了被雨浇灭、忘了被龙卷风吹灭），且无法被类型系统发现。
   - 教训：WorldBox-like 要长期加元素，应早做“属性/标签 + 反应表”（元素-元素、元素-材料分离），并只在活跃格上跑反应；`plan.md:385-508` 的目标设计可直接借鉴。

4. **`Simulation` 上帝对象与“帧三处同步”**
   - 证据：`simulation/simulation.ts` 969 行（构造 20+ 系统、`snapshot()/restore()` 手列 25+ 字段、命令表、笔刷、抓取、任务、通知全在一类）；`frame.ts:136-168`、`frame-builder.ts:28-72`、`simulation-worker-api.ts:70-105` 三处必须同步，漏一个 buffer 就会在 transfer 后丢数据或报 detached。
   - 触发条件：新增系统或帧字段。后果：编译能过但运行时行为诡异（字段留在 worker 未被转移、或忘记加入 `frameBuffers` 导致 transfer 后 worker 侧数组被 detach）。
   - 教训：自研时用 schema/声明表生成 `frameBuffers`，或统一“帧字段 → 是否 transfer”的单一清单。

5. **随机流耦合、硬编码种子常数**
   - 证据：`simulation.ts:226`（`seed*5+17`）、`fauna.ts:171`（`seed*43+11`）、`succession.ts:135`（`seed*19+11`）、`world-generator.ts:203,213`（`seed*7+3`、`seed*11+5`）、`rivalry-system.ts:120`（`seed*13+101`）；`fauna.ts:173`（`seed*59+23`）。`docs/plan.md:130-136` 建议改为 `mix32(worldSeed, fnv1a32(system.id))` 与保存 `randomStreams`，尚未实现。
   - 触发条件：系统数量变多、需要回放/读档后从不同点继续。后果：很难保证流独立；新增系统可能复用相似常数造成相关性；存档只保存个别 `random` 状态（`SimulationSnapshot.random`、`fauna.smallGameRandom`、`rivalry.random`、`succession.random` 等分散保存），漏一个就失去确定性。
   - 教训：系统随机流应在 `Simulation` 层统一注册并随快照保存。

6. **性能陷阱（代码推断，未实测）**
   - **实体线性扫描**：`SocietySystem.membersOf`、`nearestPerson`、`countNear`、`livingWithin`、`damageArea` 全量遍历 `#people`（`society.ts:221-246, 398-464`）；`FaunaSystem.nearestAnimal/livingWithin/damageArea` 同理（`fauna.ts:270-330`）；`#keepAgentsApart` 每 2 tick 重建 `movers` 数组（`simulation.ts:919-935`）；`#recordSplashes` 每 tick 遍历全部人与动物（`:937-945`）；`tribe-life` 的 `membersOf` 每次过滤。人物数百、动物上千时这些 O(n) 调用每 tick 数十次将成为主成本。
   - **导航全量重建**：任何水位特征变化或坡度跨越阈值都会 `rebuild()` 全图（`land-areas.ts:99-113` 洪泛 + 边扫描 + 区域 BFS），而玩家抬高/挖低地形往往连续发生。代码用 0.7 秒静默去抖合并水位重算（`water-recomputation.ts:11`），但 `navigation.rebuildIfChanged` 只在每 50 tick 或水位 features 时触发，静默后第一次重建是 O(格数)。
   - **区域包围盒退化**：`RegionChangeTracker` 只保留一个最小外接矩形（`change-tracking.ts:108-133`），对角两处编辑会传整张地形的包围盒给主线程。
   - **地表 2 秒延迟**：`ROWS_PER_TICK=32` 使雪/湿/燃料恢复按 2 秒一圈推进（`surface.ts:8, 178-194`），在 16× 下仍是 2 秒游戏时间（约 0.125 秒真实时间），可接受但不是即时反馈。
   - **每 tick 分配**：`succession.update` 每次创建 `new Set<number>()`（`succession.ts:156`）、`#keepAgentsApart` 与 `#recordSplashes` 重建数组、`Vehicle` 帧打包每帧新建 typed array（`frame-packing.ts:44-56`）——GC 压力在低端设备上会放大帧时抖动。
   - 教训：自研若目标实体数上千，应尽早引入网格空间索引（每 10–20m 桶）；导航重建做增量或分块异步；变更追踪用多矩形/分块位图。

7. **测试体量 ≈ 源码 45%，但缺少性能测试与跨引擎确定性测试**
   - 证据：测试 45,218 行 vs 非测试 99,589 行；370 个测试文件、2089 个 `it`；`tests/` 下 Playwright 仅桌面/手机启动与岛屿截图（`tests/desktop.spec.ts`、`island.spec.ts`、`phone.spec.ts`、`start.spec.ts`），没有帧时间基准；确定性仅 V8。
   - 教训：金种子/指纹/视觉场景回归值得抄；同时应补性能预算测试（每 tick ms、帧预算）与“同种子跨浏览器哈希”。

8. **大文件与手工 UI 耦合**
   - 证据：`rendering/atmosphere/cloud-deck.ts` 1637 行、`simulation/fauna/fauna.ts` 934 行、`simulation/agents/land-areas.ts` 869 行、`generation/crossings.ts` 851 行、`models/plants/tree-mesher.ts` 837 行；`features/powers/power-dock.tsx` 374 行；`docs/plan.md:73-75` 记录当时 43 个源文件超 400 行、最大 `hydrology.ts` 1304 行（当前快照 hydrology.ts 已拆到 433 行，说明团队在拆）。
   - `features` 互导约 60 处、`rendering` 导入 `game/world-mirror` 33 处（`docs/plan.md:45-48` 自述）——边界靠 `biome.jsonc` 只能挡住“引擎→UI/渲染→模拟”的大方向，同层互导仍是意大利面风险。

9. **音频版权与资源体积**
   - 证据：`README.md:114-115` 声音/音乐不随 MIT；129 个 `.webm` + 104 个 `.webp` 使仓库 ~96MB，`src/` 99MB 主要是资产。
   - 教训：不可直接复用其音频；若做浏览器游戏，WebP/WebM 资产要分目录、按需缓存（其 PWA 对 `.webm` 用 `CacheFirst` 且排除 Range 请求，`vite.config.ts:69-85`）。

10. **未竟路线（README/路线图与代码不一致处）**
    - `docs/roadmap.md` “Now: Restructure”“Next: Deeper tribes / Replays / Localization / Bridges”“Later: Online lockstep / Mobile / Cloud saves / Mods”都未落地；`DOCS-DELTA.md:84-86` 明确列出“module/reaction registry、per-system saved random streams、replay format、localization、scenarios and cloud saves remain roadmap items”。
    - README 宣传的 “First island guide” 是实装功能（`features/guide/`），但仅英文；README 中的 “Tribes raid each other over land and later make peace” 对应 `rivalry` 的 `land-friction/peace/envoy`，注意其“和平”是 `standing` 回归与停战计时，不是正式外交系统。
    - `docs/plan.md:3` 写的是 “main after #243”，其中大量行号/文件数（469 文件、81k 行、249 测试文件）已过时于当前快照（1000+ 源文件、~100k 非测试行、370 测试文件），阅读文档时不要把这些数字当现状。

**“不要照抄的部分”清单**：① 把生成器结果当存档基线而不存基础层（除非你接受“指纹拒绝”的产品语义）；② 用 `Math.sin` 哈希和顺序敏感随机流做联机基础；③ 把全部系统塞进一个 `Simulation` 类；④ 元素两两硬编码交互；⑤ 在每 tick 里对全实体数组做多次 O(n) 扫描；⑥ 依赖单一最小外接矩形做任意编辑的增量同步；⑦ 照搬 96MB 的音频资产与“引擎层反向导入 mirror”的依赖。

## 13. 关键源码导读路径

1. `src/simulation/simulation.ts:578-659` — `advance` / `#advanceClocks`：命令时间戳切片、墙钟/游戏钟、0.1s tick 积压与 40 次上限；配合 `:622-638` `step()` 看系统顺序。
2. `src/simulation/tick.ts:1-3` 与 `src/simulation/commands.ts:49-95` — 步长/倍速常量与全部玩家命令的 zod 契约。
3. `src/simulation/frame.ts:136-168`、`src/simulation/frame-builder.ts:28-72`、`src/workers/simulation-worker-api.ts:70-105` — 帧接口、增量打包与 transferables 清单三件套。
4. `src/game/game-session.ts:147-241` — 主线程何时发 RPC、命令批与单在途背压、存档前等空闲。
5. `src/game/game-engine.ts:299-359` — 主线程动画循环：帧率节流、分辨率调节、`session.update`、`world.render`。
6. `src/simulation/world/world-state.ts:150-331, 510-521` — `WorldState` 字段总表、稀疏差分快照/恢复、`setHeight` 温度联动。
7. `src/world/cell-set.ts:1-87` 与 `src/world/change-tracking.ts:54-133` — 活跃集与行/区域变更追踪。
8. `src/generation/world-generator.ts:173-330` — 完整生成管线；配合 `erosion.ts:5-15`、`drainage.ts:25-34`、`climate.ts:21-64`、`hydrology.ts:128-171`。
9. `src/generation/generation-fingerprint.ts:45-111` 与 `src/simulation/saved-world.ts:284-344` — 指纹、读档重建与 land-changed 判定。
10. `src/simulation/nature/fire.ts:148-251, 304-331, 388-401` — 火强度/燃料/传热/燃点公式；配合 `embers.ts:62-86`。
11. `src/simulation/nature/surface.ts:178-235, 277-379` — 行切片地表、稳定段跳过、雪/湿/火后恢复。
12. `src/simulation/nature/succession.ts:72-124, 147-211` — 顶极群落哈希与恢复预算；配合 `vegetation-growth.ts:107-166`。
13. `src/simulation/society/decisions.ts:43-69, 185-268` — 人的思考节流、打断优先级、`decideJob` 链；配合 `needs.ts:22-41`。
14. `src/simulation/society/work-planner.ts:38-185, 216-250` 与 `era-work.ts:21-123` — 全部工作选项、权重与加权抽样。
15. `src/simulation/society/tribe-life.ts:48-113, 177-232, 275-292` — 每日学习/发现/出生/分家检查。
16. `src/simulation/society/construction.ts:36-153` 与 `camp-plan.ts:36-49, 302-317` — 规划器顺序、存钱目标、选址/搁置。
17. `src/simulation/agents/land-areas.ts:99-113, 204-234, 341-391, 434-541, 705-842` 与 `movement.ts:174-247, 352-393, 562-594` — 分层寻路与移动 steering。
18. `src/simulation/agents/land-areas.ts:154-166` + `navigation.ts:52-73, 107-208` — 直线可走判定、增量重建判定、岸边 BFS。
19. `src/simulation/world/water-recomputation.ts:101-193, 241-329` — 地形编辑后的水文重算与湖面缓升。
20. `src/simulation/society/rivalry/relations.ts:4-116, 118-184` 与 `raid-campaigns.ts:96-102, 197-299, 331-359, 384-447` — 关系衰减、袭击紧迫度与条件、劫掠结算。
21. `src/game/world-mirror.ts:44-112, 168-205` 与 `src/rendering/world-renderer.ts:320-462` — 镜像应用增量帧、渲染消费变更。
22. `src/rendering/terrain/patch-grid.ts:79-203` 与 `src/rendering/vegetation/vegetation-chunks.ts:25-111` — 地形/植被 LOD 与实例化。
23. `src/features/saves/world-saver.ts:40-116` 与 `src/features/saves/save-database.ts:13-124` — 自动保存状态机与 IndexedDB 双仓库。

## 14. 局限与未验证项

- **未运行、未构建、未做性能测量**：全部结论来自静态阅读；仓库要求在带 WebGPU 的浏览器 + Bun 1.4 下运行，本调研不执行项目脚本，因此“帧时间/内存/生成耗时”均无实测数字，§8、§12 中相关判断标注为 `[推断]`。
- **未逐行读完的大文件**：`simulation/fauna/fauna.ts` 的 934 行中读了前 180 行与全部方法索引；`fauna/beast-instincts.ts` 只读前 120 行；`powers/volcanoes.ts`（586）只读前 120 行;`powers/tornadoes.ts` 只读前 140 行；`powers/explosions.ts` 只读前 130 行；`powers/black-holes.ts` 只读前 90 行；`rendering/atmosphere/cloud-deck.ts`、`rendering/water/water-contours.ts`、`models/*` 只读头部与接口；`audio/*` 只读 sound-engine/world-sounds 头部；`features/*` 只读代表性的 saves/world-store/time-controls/minimap/guide 头部；`simulation/society/rivalry/` 的 `raid-phases/raid-job/war-parties/peace/land-friction` 未逐行读。上述子系统的精确公式可能与我基于接口的概括有出入。
- **文档与代码时点差异**：`docs/plan.md` 写于 #243 之后（约 0.10 前），其中“源 469 文件/81k 行/249 测试文件/Simulation 919 行/hydrology.ts 1304 行”等数字已过时；`docs/roadmap.md` 自称最后审于 v0.10.0；`DOCS-DELTA.md` 更新到 0.12.6；`package.json` 为 0.15.0。因此如“43 个文件超 400 行”“33 处 mirror 导入”等只能当作作者当时的自述，当前数字可能变化。
- **“World rules”与 UI 的对应关系未逐项核验**：`content/world-rules.ts` 的每个乘数在哪些系统里被读取，我只核验了 `fire`、`life`、`nature`、`storms`、`water` 的主要调用点（`fire.ts`、`tribe-life.ts`、`tornadoes.ts`、`surface.ts` 等），未穷举全部 16 个字段的引用。
- **测试内容未读**：370 个测试文件只确认了数量、项目配置（`vite.config.ts:89-117` 分 unit/browser 两个项目）与部分文件名用途，未逐条核验其断言与金种子值。
- **存档兼容性只基于 schema 阅读**：未验证真实旧档能否在 0.15.0 加载，也未找到文档中提到的 v0.6.4 fixture 是否存在。
- **未核实 `docs/plan.md` 的“实测”说法**：其引用 GDC 2017 塞尔达演讲、Noita/Powder Toy 的设计均为二手研究，不影响本项目代码事实。
- **版本控制信息缺失**：检出仅 1 个压缩提交，无法从 git 历史验证文档中提到的 PR 号、提交哈希（如 `24c94d3`、`ea1a434`）与路线图完成度。

## 15. 架构自测：十个必须能回答的问题

**Q1：从启动到第一帧模拟的完整调用链是什么？**
`main.tsx:13-17` 挂载 `App` → `app/app.tsx:36-54` 选 `StartScreen/GameScreen` → `engine-launcher.ts:119-180` 创建 canvas、`worldSourceFor`（新世界 `WorldRequest` 或读 IndexedDB，`:74-96`）→ `open-session.ts:35-50` `new WorkerSimulationConnection()` → Comlink `createWorld` → worker `simulation-worker.ts:4` `expose(createSimulationWorkerApi())` → `simulation-worker-api.ts:155-159` `generateIsland`（`Simulation.generate` → `generateWorld` → `new Simulation(generated)`，`simulation.ts:249-256`）→ `simulation.populate()`（`simulation.ts:314-338`）→ `Simulation.initialWorld()` → `FrameBuilder.initialWorld()`（`frame-builder.ts:74-113`）→ `transfer` 初始地形数组 → 主线程 `WorldMirror` 构造（`world-mirror.ts:138-155`）→ `GameEngine.start`（`game-engine.ts:216-248`）构建 `WorldRenderer` 并 `warmUp()` → `run()`（`:299-301`）`setAnimationLoop` → 第一帧 `#frame(time)`（`:321-359`）：`pacer` 判到点 → `session.update(realSeconds)`（`game-session.ts:147-164`）因静默满 1 秒/有命令发首次 `advance` → worker `Simulation.advance`（`simulation.ts:578-614`）→ `step()` 若干次 → `FrameBuilder.build()` → 帧经 transfer 回到 `#receive` → `mirror.apply` → `world.render(view)`（`rendering/world-renderer.ts:320`）。

**Q2：一次 tick/step 的状态变化顺序与系统依赖是什么？**
`step()`（`simulation.ts:622-638`）：日历推进（得 `days`）→ 天气更新（可能产生闪电立即结算 `strikeLightning`）→ 构造 `Environment`（`nature/environment.ts:35-60`）→ `#updateNature`（`:854-874`）：风传给火 → 火更新（产生余烬发射）→ 余烬落地（点燃/加热）→ 黑洞 → 下落核弹 → 龙卷风 → 火山 → 地表（雪/湿/焦/火后恢复）→ 植被生长（返绿/演替/浆果）→ `#updateLife`（`:888-917`）：建筑（野火蔓延/燃烧/篝火消耗/火星逃逸）→ 部落（学习/发现/腐烂/田/规划/生育/信仰/每日迁徙分家；内置人个更新）→ 世仇（关系、袭击、箭头、战斗）→ 动物（群、本能、繁殖）→ 危险区衰减 → 每 2 tick 群集分离 → 收集建筑事故/水花 → `tick++` → 每 50 tick `navigation.rebuildIfChanged()`。依赖方向：天气/日历 → 环境 → 火/地表/植被 → 建筑/人/部落/动物（读取火与危险区）→ 危险区与导航；反向依赖通过“下一 tick 生效”解耦（本 tick 新产生的火/危险区/建筑不影响本 tick 早先系统）。

**Q3：新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- 新**建筑**：`content/buildings.ts` 的 `BUILDING_KINDS` + `BUILDINGS[新kind]`（`technology/cost/footprint/role/...`）；若要被规划，在 `society/camp-plan.ts:36-49` 的 `PLANNERS` 加规划器（或加入 `singleBuilding` 列表）；`construction.ts` 的 `assignSlot`（`:271-291`）若涉及新槽位需扩展 `TribeBuildings`（`tribe.ts:46-53`）；模型在 `models/structures/building-models.ts` 分发（`DOCS-DELTA.md:49-50`）；若可被烧/被袭击，`burnTime/health` 自动生效。
- 新**科技/时代**：`content/technologies.ts` 的 `TECHNOLOGY_IDS` 与 `TECHNOLOGIES`（`requires/needs/cost`）；`content/eras.ts` 若要加时代；解锁逻辑通过 `knows(tribe, id)` 在 `work-planner/era-work/camp-plan` 等消费；发现流程 `progress.ts` 通用。
- 新**物品/资源**：`content/resources.ts` 的 `FOOD_KINDS/MATERIAL_KINDS/ARM_KINDS` 与 `RESOURCES`（组、腐烂、是否入粮仓），`society/stock.ts` 的 `emptyStock` 与 `EATING_ORDER`；若参与制作，加 `content/recipes.ts` 并在 `workshops.ts` 的 `CRAFT_ORDER/isWanted` 处理；存档 `migrateSavedResources` 需考虑旧档。
- 新**物种（植物/动物）**：植物在 `content/plants.ts` 的 `PlantSpecies`/`PLANT_SPECIES`（`form/canopyFuel/heightRange/radiusPerMeter/wood/steepestSlope`）、`PLANTING_RULES`（按生物群系）、`generation/vegetation.ts` 的 `plantingChance`；模型在 `models/plants/plant-models.ts` 与 `tree-species.ts`；动物在 `content/animals.ts` 的 `ANIMAL_KINDS/ANIMALS`，行为通过 `fauna.ts` 的 `AnimalKind` 分支与 `beast-instincts.ts`。
- 新**神力/事件**：`content/powers.ts` 的 `POWERS`（zod 参数）→ `simulation/powers/power-registry.ts:36-66` 的 `POWER_HANDLERS`（与 `element-powers/great-elements/land-powers/life-powers`）→ UI 图标 `features/powers/power-icons.ts:4`、`design/game-icon-sources.ts`。若需要跨 tick 状态，在 `Simulation` 增加系统并接入 `snapshot()/restore()`、`frame.ts/frame-builder/frameBuffers`。`docs/plan.md:48-79, 658-682` 正是把“当前需手工 4 处/多文件”列为要消除的痛点。
- 新**元素-元素反应**：目前没有注册表；要么在两个系统里互相调用（现状），要么按 `docs/plan.md:385-508` 的提案新建 `elements/` 属性与 `reactions` 表（未实现）。

**Q4：典型智能体从感知到行动/完成任务的完整决策链？**
以“冬天缺木的伐木工”为例：每 tick `SocietySystem.update` → `updateTribe`（宏观：学习、腐烂、田、每 3 秒规划建筑）→ 遍历 `#people` 调 `#updatePerson`（`society.ts:553-596`）：`updateNeeds`（饥饿/保暖/健康/年龄，可能死亡）→ 若跳跃则 `keepHopping` → 若落水 `isStranded` 则 `dropJob + walk` 归岸 → 否则 `updateMind`（`decisions.ts:43-69`）：`reactToDanger`（火/危险区→`FleeJob`）；无任务 → `decideJob`：非夜、不饿、未拿东西 → 成人 `chooseWork`：`WORK_OPTIONS` 里 `chop` 因 `isWorthIt("wood")` 且 `woodNeed` 高（冬前 12 柴）提供 `3.4×woodNeed` 权重，加权抽中 → `findTree(tick)`（`jobs/chop-job.ts`，找一个未认领活树，`plantTarget` 算半径 + reach）→ `ChopJob` 经 `Errand` 式逻辑：`headToWork` 调 `setDestination`（`navigation.findPath` → `LandAreas.route`：area A* + cell A*）→ 每 tick `advanceJob` → `job.update(tick)` → `walk` 调 `moveAlong`（`movement.ts:174-247`：地形速度、绕障、山坡减速）→ 到达 `workSpot` 后 `Errand` 播放 `workPose` 累计 `workSeconds` → 完成 `world.fellPlant`、`pickUp(wood)` → 返回新 `DeliverJob` → 走回营地 `deliver` 把木头加进 `tribe.stock`、发 `learn` 知识 → 若 `rethinkSeconds` 到点且 `shouldInterrupt` 为真（饿/夜/冻/远征季结束）则中途切换；若路径被新建筑挡住，`moveAlong` 卡住 2.5 秒后 `replan`，3 次无进展 `giveUp` 结束路径，任务逻辑再处理失败/换目标。

**Q5：实体如何存储、索引、查找、销毁？**
- 人：`SocietySystem.#people: Person[]` + `#peopleById: Map<id, Person>` + `#heldId`（`society.ts:143-151`）；`Tribe` 存于 `#tribes` 与 `#tribesById`。动物：`FaunaSystem.#animals` + `#animalsById` + `#herds/#herdsById`（`fauna.ts:154-165`）。建筑：`BuildingSystem.#buildings` + `#buildingsById`（`buildings.ts:125-131`）。植物：`VegetationStore` 的 SoA 槽位 + 空闲栈 + 每格侵入式链表（§6.2），索引即整数槽号。世界格子：typed array 下标 `row*cellsPerSide+col`（`world/grid`）。
- ID 来自 `IdentifierSource.next()` 单调递增，跨实体共用；`findPerson/findTribe/findAnimal/find` 均 O(1)；按条件查找（`nearestPerson/livingWithin/membersOf/nearestTribe/nearestDeposit/plantsNear`）为线性或格链表扫描。
- 销毁：人死亡后 `isAlive=false`，尸体保留 40 秒（`CORPSE_SECONDS`）或落入黑洞不保留，`#removeRemains` 过滤数组并 `#peopleById.delete`（`society.ts:610-632`）；动物 `CORPSE_SECONDS=30`（`fauna.ts:51, 905`）；建筑 `remove(building, reason)` 从数组 `splice`、Map 删除、清障碍与 `occupancy` 格、记录 loss（`buildings.ts:229-241`）；植物 `remove` 标记 Removed 并放回 `#freeSlots`、解除格链表、加入 `#changed`（`vegetation-store.ts:163-180, 543-560`）；部落灭绝时 `#dissolve` 放弃建筑/田/地块并从数组和 Map 删除（`society.ts:524-541`）。

**Q6：寻路/空间查询怎么做、复杂度与缓存？**
见 §4.7。要点：`NavigationGrid` 持有 `LandAreas`（40m 块内洪泛的 area、CSR 边表、区域连通分量、锚点）+ `#shoreSteps`；`findPath` 先直线可走（`isClear`，O(路径格数)），否则 area A*（节点≈area 数，典型数百–数千）→ 每段 cell A*（只允许该段 area，空间局部）→ `#straighten` 拉直。缓存：`Mover.path`（路径点数组，通常 1–5 个点）、`Mover.nearbyObstacles`（移动 4m 才重扫）、`ObstacleMap.#buildings` Map + 植物链表按圆包围盒查询、`CrossingIndex` 空间网格（`world/crossings.ts`）、`VegetationChunks` 16 格块查附近植物（`rendering/vegetation/vegetation-chunks.ts`）。复杂度：`rebuild()` 为 O(格数)（洪泛 + 邻接扫描 + BFS）；单次 `route` 粗估 area A* O(E log V)，cell 段受块大小限制；`walkLength` 仅 area A*。缓存失效：`heightVersion/waterVersion` 变化 + `footingChanges` 区域检查（每 50 tick 一次，`navigation.ts:52-73`）。

**Q7：世界如何生成、随机性/种子如何管理？**
见 §3.2、§7.2。生成入口 `generateWorld(seed, options, onProgress, shouldCheckLegacyFingerprint)`（`world-generator.ts:173`）；`planIslandLayout(seed)` 使用 `createRandom` 派生；各阶段随机源是显式常数派生（`seed*7+3` 侵蚀、`seed*11+5` 河湖、植被 `seed*3+3` 等）；逐格撒布用 `hashToUnit(col,row,salt)` 保证无状态可重算；模拟期各系统以 `world.seed` 常数派生独立的 `RandomSource`（`simulation.ts:226`、`fauna.ts:171-173`、`succession.ts:135`、`rivalry-system.ts:120`），这些流状态有的进快照（`SimulationSnapshot.random`、`fauna.smallGameRandom`、`rivalry.random`、`succession.random`、`nursery` 等），有的（如 `Simulation.#tickBacklog` 之外）不保存；可复现性只在 V8 且抽取顺序不变的前提下成立（`docs/plan.md:126-148`、`AGENTS.md:53-55`）。`generationFingerprint`（`generation-fingerprint.ts:45-111`）是生成结果的 32 位哈希，用于存档守卫和测试。

**Q8：存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：生成参数与种子（用于重生成基础世界）、地形 6 层稀疏差分、地表 8 字段（6 稀疏 + snow/wetness 稠密）、占用/作物码/树冠燃料/初始树冠/扰动日、`recovering` 格集、植被全量（§6.2）、水体特征与桥、矿藏/遗迹状态、建筑与损失、全部人/部落/田/地块/知识/科技/库存、动物/群/本能、世仇（关系 Map、袭击、战利品、阵亡、战士状态）、火山/龙卷/黑洞/下落核弹、火与受热活跃集、余烬、危险区、天气/日历/随机状态、ID 计数、规则、暂停/倍速/tick/积压/视图焦点、水源重算的 settledHeights、植被生长的苗圃/演替/浆果计时。一致性手段：①`snapshot()` 在 `#hasPendingEdits` 时拒绝（`simulation.ts:340-343`）；②`saveWorld` 先等空闲并可能 `update(0)` 冲刷命令（`game-session.ts:132-145`）；③`restore` 有固定顺序先世界/水/导航再各系统（`simulation.ts:375-410`）；④生成指纹与 `land-changed-dialog` 处理“生成器变了”；⑤植物按名称重映射、旧资源 `stone→wood` 迁移、旧炸弹 `durationTicks` 默认（`saved-world.ts:280-332`、`saved-resources.ts:7-80`、`falling-bombs.ts:20`）；⑥损坏存档拒绝加载（`workers/simulation-worker-api.ts:54-62`、`save-database.ts:52-56` schema）。**没有**的是 `SAVE_VERSION` 升级路径（schema 要求 version 字面量 1）、压缩基础层、回放日志。

**Q9：最大性能瓶颈在哪、作者用什么手段解决（证据）？**
最大风险点（按代码推断）在 **worker 单线程的每 tick 工作量**：①全实体线性扫描（`society.ts:221-246, 398-464, 492-498`；`fauna.ts:270-330`）——作者靠“实体规模小（≤10 部落）”规避，未做空间索引；②地表全图扫描——作者用 `ROWS_PER_TICK=32` 切片 + 32 格段稳定跳过（`surface.ts:8-10, 178-235, 277-316`）；③火/受热遍历——`CellSet` 活跃集（`cell-set.ts`、`fire.ts:148-175`）；④导航全图重建——每 50 tick + `#keepsFooting` 增量判定 + 水位去抖 0.7s（`navigation.ts:52-73, 141-157`；`water-recomputation.ts:11, 101-117`）；⑤帧传输——增量行/区域/索引 + `transfer`（`frame-packing.ts:58-86`；`simulation-worker-api.ts:70-105`）；⑥主线程渲染——`FramePacer`、`ResolutionGovernor`、三档画质、地形 patch LOD、植被块桶+稀疏+远变体、角色距离档（`frame-pacer.ts`、`resolution-governor.ts`、`render-quality.ts:17-51`、`patch-grid.ts:123-185`、`vegetation-chunks.ts:70-111`、`people-view.ts:57-61`）；⑦启动——岛屿生成与引擎加载并行、场景预热与管线 settle（`engine-launcher.ts:171-180`、`world-renderer.ts:309-319`）；⑧主线程 UI 更新——`world-store` 125ms 节流（`world-store.ts:9, 181-199`）。仓库无性能基准可证实际瓶颈排序；若扩到 WorldBox 规模，第①与第④最先需要重构。

**Q10：若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **纯参数化神力（点按 + 笔刷）**：最小侵入是 4 处——`content/powers.ts` 加定义（zod 参数自动出 UI）、`simulation/powers/power-registry.ts:36-66` 映射处理器（实现放进 `element-powers/great-elements/land-powers/life-powers` 之一）、`features/powers/power-icons.ts:4` 与 `design/game-icon-sources.ts` 加图标映射（`docs/plan.md:50-56` 明确列出这四处）。处理器只拿到 `PowerTarget` 与 `PowerServices`（world/fire/fauna/people/buildings/hazards/effects/schedule/random...，`power-handler.ts:16-23`），不改帧协议即可通过 `effects.add(...)` 让渲染层已知的 Effect 呈现；若要新视觉特效，则需在 `effects.ts` 加联合成员 + `rendering/effects/effect-view.ts` 加视图。
- **持续型灾害/世界实体**：需在 `Simulation` 构造系统、`step()` 的 `#updateNature/#updateLife` 接入、`snapshot()/restore()` 增加字段（旧档缺省用 `?` + `[]`/`null` 兼容，参考 `volcanoes/tornadoes/fallingBombs`）、`frame.ts` 增加视图字段并在 `frame-builder.ts` 与 `frameBuffers` 同步——侵入较大但模式固定（`tornadoes.ts/volcanoes.ts/black-holes.ts` 是模板）。
- **新玩法规则**：若只是数值/节奏，优先加到 `content/world-rules.ts`（自动出现在设置面板、无需新代码路径）；若是新工作/新建筑，用 `WORK_OPTIONS` 追加项或 `PLANNERS` 追加规划器，数据目录扩展即可；若是“新元素反应”，当前没有干净扩展点，需按 `docs/plan.md:385-508` 新建模块/反应注册表或接受在现有系统间增加回调。
- **世界事件脚本（剧本/场景）**：无现成机制；`Chronicle`/`Effects`/`schedule` 可支撑简单定时事件（`PowerServices.schedule`，`simulation.ts:683-685`），但路线图把 scenarios 列为未做。
