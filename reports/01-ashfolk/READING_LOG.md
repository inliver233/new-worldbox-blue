# 01-ashfolk 逐文件精读台账（READING_LOG）

> 说明：本台账记录对 `repos/01-ashfolk` 的实际阅读。行数为 `wc -l` 实测值；“阅读方式”中“全文（Read）”指用 Read 工具读取完整文件，“全文（分段）”指用终端 `cat -n/sed` 分段读取到文件末尾，“头部+检索”指只读前 N 行定义/常量并用 `rg` 定位其余符号，“检索”指仅 `rg` 定位。共登记 135 条（源码文件 126 个 + 文档/配置文件 9 个）：全文读取（Read 或分段读到末尾）93 个；头部/分段截取到中段并配合 `rg` 定位 40 个（含 `docs/roadmap.md` 读 1–150 行）；仅检索定位 2 个。另有若干通过 grep/调用点间接核验的文件未单列，见文末“未读文件与原因”。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `src/simulation/simulation.ts` | 969 | 全文（Read + 终端） | 模拟总装 / 时间调度 / 快照 | ① 0.1s tick、墙钟/游戏钟分离、命令时间戳切片、40 tick 上限与积压裁剪；② 系统顺序 nature→life，导航每 50 tick 增量检查；③ snapshot/restore 手列 25+ 字段，pending 编辑时拒绝快照；④ 服务对象 `PowerServices` 统一注入所有神力 | `:45-46, 186-247, 268-278, 340-410, 578-659, 622-638, 854-917` |
| `src/simulation/tick.ts` | 2 | 全文（分段） | 时间常量 | `TICK_SECONDS=0.1`；`SIMULATION_SPEEDS=[1,2,4,8,16]` | `:1-3` |
| `src/simulation/frame.ts` | 184 | 全文（分段） | 帧协议 | `SimulationFrame` 字段全集（typed array + 摘要 + 增量 patch）；`PackedRows/RegionPatch/InitialWorld` 类型 | `:23-44, 136-168, 172-184` |
| `src/simulation/frame-builder.ts` | 155 | 全文（分段） | 帧构建 | `build()` 消费 chronicle/effects/变化追踪，`initialWorld()` 输出全量地形+植被；`#changedSurfaceRows` 与上次发送缓冲比较 | `:28-72, 74-125` |
| `src/simulation/frame-packing.ts` | 420 | 头部（1-160）+ 检索 | 帧打包 | 每格 4 字节地表/地面；`packChangedSurfaceRows` 逐字节 diff 只发变化子行；人物/动物 Float32 stride | `:44-130, 132-160` |
| `src/simulation/commands.ts` | 95 | 全文（分段） | 命令契约 | zod 判别联合 21 种命令；参数上下界（风速 0-90、温度 ±30、日长 60-1800、每季 1-30 天）；非法只 warn | `:18-95` |
| `src/workers/simulation-worker.ts` | 4 | 全文（分段） | Worker 入口 | `expose(createSimulationWorkerApi())` | `:1-4` |
| `src/workers/simulation-worker-api.ts` | 196 | 全文（分段） | Worker 门面/传输/存档 | 四方法 API；`frameBuffers` 集中列举 transferables；`createWorld` 生成+populate；`loadWorld` 先重生成再恢复；`saveWorld` 组装 `SavedWorldState` 并 transfer | `:20-25, 70-129, 144-194` |
| `src/world/world-grid.ts` | 276 | 全文（分段） | 网格 | 默认 640×640、cellSize=10m；8 邻域偏移表；圆枚举；`#walk` 步进穿格遍历 | `:10, 18-31, 89-127, 160-275` |
| `src/world/cell-set.ts` | 87 | 全文（分段） | 活跃集 | Int32Array 紧致存储 + Uint8Array 成员位；`retain` 原地压缩；<10% 容量直接排序否则线性重建 | `:1-87` |
| `src/world/change-tracking.ts` | 133 | 全文（分段） | 变更追踪 | `RowChangeTracker` 位图 + `takeRuns()`；`RegionChangeTracker` 单包围盒合并 | `:54-133` |
| `src/world/terrain-data.ts` | 32 | 全文（分段） | 地形通道 | 12 个 TerrainData 通道；4 字节地表/地面通道索引 | `:1-32` |
| `src/world/vegetation-store.ts` | 673 | 头部（1-140）+ 检索方法索引 | 植被存储 | 9 通道 SoA + 空闲栈 + 每格侵入式链表；`PlantState`；`takeChanges()` 导出变化索引 patch；燃烧队列按天 | `:5-22, 47-63, 86-129, 386-441, 543-560` |
| `src/world/water.ts` | 296 | 头部（1-140）+ 检索 | 水体特征 | `NO_WATER=-10000`；Lake/River/RiverPoint/Spring/Waterfall 结构；河宽公式常量；池塘轮廓哈希特征 | `:3-48, 78-128` |
| `src/world/coast.ts` | 33 | 全文（分段） | 海岸规则 | `isOnIsland` 用 coastDistance>0；植物离岸 6m | `:4-32` |
| `src/world/footing.ts` | 114 | 全文（分段） | 可走/可生长 | 中心差分坡度；`WALKABLE_SLOPE=1.15`；`canStandOn/canGrowWild/admitsWildPlant` 用 `hashToUnit` 控制林下密度 | `:8-114` |
| `src/world/island-size.ts` | 37 | 全文（分段） | 岛屿尺寸 | small/normal/large = 512/640/768 | `:3-11` |
| `src/generation/world-generator.ts` | 330 | 全文（分段） | 生成管线 | 阶段顺序 relief→erosion→water→climate→vegetation；布局/侵蚀/湖盆/河谷/水文/气候/植被/桥/遗迹/矿/指纹；常量 24/72 次松弛、1.25 最大坡度等 | `:40-58, 136-155, 173-330` |
| `src/generation/generation-options.ts` | 43 | 全文（分段） | 生成选项 | 默认 `erosionStrength=1, shape=round, shrubDensity=0.6, slopeRounding=0.82`；`WorldRequest` | `:22-43` |
| `src/generation/generation-fingerprint.ts` | 111 | 全文（分段） | 指纹 | 11 地形层 + 5 植被通道 + 水体/桥/遗迹/矿特征做 `imul` 混合，输出 32 位无符号 | `:10-23, 45-111` |
| `src/generation/erosion.ts` | 381 | 头部（1-150）+ 检索 | 水力侵蚀 | 液滴模型参数 CAPACITY=4/EROSION_SPEED=0.32/GRAVITY=4/INERTIA=0.06/MAXIMUM_STEPS=60；刷子预处理 | `:5-15, 50-147` |
| `src/generation/drainage.ts` | 371 | 头部（1-90） | 汇流/填洼 | 水文阈值（湖 3000m²/汇水 420,000m²，河 200,000m²）；`RESHAPED_LAND_HYDROLOGY` 运行时改河阈值 500m²；随机化流向 | `:7-34, 86-90` |
| `src/generation/hydrology.ts` | 433 | 头部（1-200）+ 检索 | 河湖雕刻 | 河点 depth/flow/surface/width；拟合水面看两岸最低点与跨河坡降；平滑与跌水 | `:21-32, 63-79, 128-200` |
| `src/generation/island-layout.ts` | 645 | 头部（1-140）+ 检索 | 岛屿布局 | 6 原型 rim/spine/twin/crown/lowland/plateau；盆地/山脉/锥/倾斜/气候画像 | `:13-31, 99-137` |
| `src/generation/climate.ts` | 483 | 头部（1-90）+ 检索 | 气候/群系 | 温度直减 0.0095°C/m；冰川 -2.4°C；树线 1.6°C；岩坡阈值；`BIOME_GROUND` 映射 | `:21-64` |
| `src/generation/vegetation.ts` | 210 | 头部（1-140） | 初始植被 | `PLANTING_SLOTS` 按群系；8 格群系混合；`clearing=0.45+0.9*(0.5+0.5*variation)`；每放置 5 抽 | `:23-45, 59-112` |
| `src/simulation/world/world-state.ts` | 693 | 全文（分段） | 世界状态/快照 | 字段全集；稀疏差分（6 地形层 + 5 地表字段 + 占用/作物/树冠）；`setHeight` 同步 `altitudeChill`；槽位占用负常量；`refreshCanopy` | `:35-59, 61-100, 150-331, 450-568` |
| `src/simulation/world/water-recomputation.ts` | 435 | 全文（分段） | 水体重算 | 0.7s 静默去抖；`uncarved = height + carving`；重跑 hydrology/planCrossings/gradeBridge；湖面 5s easeOut 上升；返回 features/levels/settled | `:11-16, 101-193, 206-329, 330-435` |
| `src/simulation/world/terrain-editing.ts` | 353 | 头部（1-200） | 地形编辑原语 | `cellsInArea`、`brushFalloff=0.5+0.5cos`、`raiseTerrain/smoothTerrain/flattenTerrain/levelGround`、`finishHeightEdit`；`firmUpDriedLakebed` | `:9-22, 51-165` |
| `src/simulation/world/obstacles.ts` | 93 | 全文（分段） | 障碍查询 | 建筑 Map + 格链表植物；阻挡半径 = `radiusPerMeter*height`；忽略 <0.15m | `:6-15, 57-92` |
| `src/simulation/nature/fire.ts` | 402 | 全文（分段） | 火系统 | 活跃集；风因子 `exp(strength*1.6*influence*alignment)`；坡度因子 `clamp(exp(1.5*slopeInfluence*rise),0.4,3)`；燃点公式；冠火 55%；余烬概率 | `:9-32, 97-103, 148-251, 304-331, 388-401` |
| `src/simulation/nature/surface.ts` | 381 | 全文（分段） | 地表 | `ROWS_PER_TICK=32` 且时间量 ×20；段稳定跳过；雪/湿/焦规则；火后回燃料 35%/天×温度×再生 | `:8-24, 108-140, 178-235, 277-379` |
| `src/simulation/nature/weather.ts` | 223 | 全文（分段） | 天气 | 季节权重抽天气；`1-exp(-dt*0.12)` 缓动；风暴>0.5 按倒计时出闪电；风向量 | `:45-85, 147-222` |
| `src/simulation/nature/calendar.ts` | 159 | 全文（分段） | 日历 | 默认 240s/天、3 天/季、4 季；昼夜 4.5°C 余弦；夜 21:00–5:30；时间冻结；锚点改期 | `:4-15, 48-90, 133-158` |
| `src/simulation/nature/environment.ts` | 60 | 全文（分段） | 环境聚合 | 气温 = 季节+昼夜+天气；drought 公式；sunlight；风向量 | `:28-60` |
| `src/simulation/nature/succession.ts` | 257 | 全文（分段） | 演替 | `climaxOf` 用 `PLANTING_SLOTS`+`hashToUnit` 确定性算顶极；恢复预算 = 格数×2/天×pace；72 天上限；近树种子 0.25/远 0.05 | `:18-33, 72-124, 147-256` |
| `src/simulation/nature/vegetation-growth.ts` | 195 | 全文（分段） | 植被生长 | 返绿预算 76.3 次/km²/天；Forest/Swamp/Taiga 可野生返绿，Meadow 15%；苗圃 14 天；浆果随季增长 | `:12-19, 33-57, 88-194` |
| `src/simulation/nature/embers.ts` | 120 | 全文（分段） | 余烬 | 阻尼抛射 `reach=speed*(1-exp(-drag*t))/drag`；60% 发光；写 EffectLog | `:5-7, 62-119` |
| `src/simulation/agents/navigation.ts` | 281 | 全文（分段） | 导航门面 | `findPath` 先 `isClear`；`isWithinWalk` 1.5×直线+80；`rebuildIfChanged` 与 `#keepsFooting`；岸边 BFS `#measureShores` | `:52-105, 133-208` |
| `src/simulation/agents/land-areas.ts` | 869 | 全文（分段） | 分层寻路 | 40m area 洪泛；CSR 边表；桥/溪跳边；区域连通分量；area A* + cell A* + 拉直；八方向启发式 | `:13-32, 99-113, 204-234, 341-391, 434-541, 705-842` |
| `src/simulation/agents/movement.ts` | 594 | 全文（分段） | 移动 steering | Mover 字段；`moveAlong`；7 向偏转 `[0,±0.6,±1.2,±1.9]`；上坡减速；障碍缓存 4m；卡 2.5s 重规划 3 次放弃 | `:9-50, 174-247, 277-393, 408-473, 562-594` |
| `src/simulation/society/society.ts` | 633 | 全文（Read） | 部落系统总装 | `update` 顺序；`#updatePerson` 需求→跳跃→落水→思考/执行；`kill/damageArea/nearestPerson` 线性扫描；`#dissolve`；出生/新来者 | `:143-196, 360-464, 482-596, 610-632` |
| `src/simulation/society/decisions.ts` | 357 | 全文（分段） | 个人 AI | 思考节流 5+rand4；打断分类；`decideJob` 优先级链；`shouldInterrupt`；`advanceJob` 认领释放；危险检查 0.5s | `:25-41, 43-133, 135-213, 225-268` |
| `src/simulation/society/needs.ts` | 125 | 全文（分段） | 需求 | 饥饿/精力/保暖/健康公式与常量；站在火上掉血；死因归因 | `:6-20, 22-125` |
| `src/simulation/society/person.ts` | 197 | 全文（分段） | 人实体 | Person 字段；`createPerson`；年龄/步行/奔跑速度；携带物规则 | `:10-19, 47-115, 117-197` |
| `src/simulation/society/tribe.ts` | 175 | 全文（分段） | 部落数据 | Tribe 全部字段；`Field/Plot/PlotSpot`；`BASE_HOUSING=4`；`createTribe`；`learn` | `:9-11, 19-98, 117-155, 173-175` |
| `src/simulation/society/tribe-life.ts` | 293 | 全文（分段） | 部落日循环 | 学习公式；知识截留 cost；发现扣 15%；出生条件与概率；信仰漂移；每日检查（迁徙/分家） | `:17-38, 48-113, 177-292` |
| `src/simulation/society/progress.ts` | 95 | 全文（分段） | 科技/时代 | 材料门槛；发现发装备；时代公告；`tribeGoal` | `:7-90` |
| `src/simulation/society/work-planner.ts` | 250 | 全文（分段） | 工作选择 | 13 类工作 offer 与权重；长者×0.25；加权随机抽样 | `:24-36, 38-185, 216-250` |
| `src/simulation/society/work-needs.ts` | 42 | 全文（分段） | 需求权重 | foodNeed 公式与冬前 7 天；稀缺耐心天数表 | `:7-42` |
| `src/simulation/society/era-work.ts` | 206 | 全文（分段） | 时代工作 | clay/mine/craft/plant/pick；矿目标 14/14/9；配方权重表 | `:21-138, 149-206` |
| `src/simulation/society/jobs/job.ts` | 256 | 全文（分段） | 任务基元 | 27 种 JobKind；Job 接口；`workSpot/dryStandSpot`；`Errand` travel→work 状态机 | `:12-84, 109-196, 198-256` |
| `src/simulation/society/construction.ts` | 395 | 全文（分段） | 建筑规划实现 | 规划周期/搁置 2.5 天/存钱前 3 计划；36 次随机选址；占地坡度/占用/干路检查；一次扣费；完工学习+2；损失处理 | `:17-25, 36-153, 179-201, 236-318, 355-387` |
| `src/simulation/society/camp-plan.ts` | 317 | 全文（分段） | 建筑规划器 | 12 个规划器顺序；住所升级替换；矿点搜寻；围墙 extent 包住营地并限制内部建筑距离 | `:12-22, 36-49, 89-105, 172-317` |
| `src/simulation/society/buildings.ts` | 399 | 全文（分段） | 建筑系统 | Building 字段；占格 occupancy；`#catchWildfire`(0.15 阈值)；燃烧掉血/火星/浇灭；篝火耗柴/雨中熄灭/火星逃逸 | `:11-28, 34-53, 167-241, 287-398` |
| `src/simulation/society/farming.ts` | 315 | 全文（分段） | 农田 | 田数上限 12；肥力≥0.4、坡度≤0.3；生长公式 `(1+tending*0.45)/growSeasons`；任务优先级 harvest3/sow2/tend1 | `:23-39, 47-109, 186-231, 265-315` |
| `src/simulation/society/stock.ts` | 140 | 全文（分段） | 库存 | 进食顺序；仓储/粮仓/陶器腐烂系数（0.35/0.4/0.75）；超容 ×4 | `:10-15, 50-139` |
| `src/simulation/society/housing.ts` | 41 | 全文（分段） | 住所 | 容量 = 4 + 完成住所 capacity；按顺序分床 | `:17-41` |
| `src/simulation/society/workshops.ts` | 144 | 头部（1-140） | 制作 | `CRAFT_ORDER` 固定顺序；目标库存；工具升级需金属 6；金属头武器额外消耗金属 | `:11-19, 29-140` |
| `src/simulation/society/settlement.ts` | 299 | 全文（分段） | 迁徙/分家 | 迁徙原因（水淹/烧毁/断粮）；搬家弃建筑；分家条件 16 人/8 成人/≤10 部落/季≤2.3；带 40% 人、35% 粮、30% 木、40% 矛、50% 知识 | `:16-34, 36-177, 179-299` |
| `src/simulation/society/rivalry/raid-campaigns.ts` | 447 | 全文（分段） | 袭击战役 | 紧迫度公式与概率；`#canRaid` 条件；launch 扣口粮/选战士/发武器/RaidJob；结算与戴孝 | `:30-50, 96-102, 197-299, 331-359, 384-447` |
| `src/simulation/society/rivalry/relations.ts` | 184 | 全文（分段） | 关系 | standing ±100 与滞回阈值；grievance/weariness 指数衰减；亲属判定；RelationBook Map | `:4-19, 25-116, 118-184` |
| `src/simulation/society/rivalry/rivalry-system.ts` | 385 | 头部（1-140） | 世仇总装 | 快照字段（claims/ledger/relations/raiders/raids）；2 秒调查节流；模块拼装 | `:35-77, 106-140` |
| `src/simulation/powers/power-registry.ts` | 77 | 全文（分段） | 神力注册 | 29 个神力 ID → 处理器映射；`applyPower` | `:34-77` |
| `src/simulation/powers/power-handler.ts` | 41 | 全文（分段） | 神力接口 | `PowerTarget/PowerServices/PowerHandler/PowerOutcome` | `:9-41` |
| `src/simulation/powers/element-powers.ts` | 256 | 头部（1-160） | 元素神力 | 火/闪电/雨/雪/爆炸/陨石参数换算；雨雪 `fire.douse`；`weatherFalloff` | `:13-128, 130-160` |
| `src/simulation/powers/lightning.ts` | 114 | 全文（分段） | 闪电 | 种植/点燃/焦痕；伤害半径；雨中自然闪电被浇灭；教火 | `:9-26, 35-59, 89-114` |
| `src/simulation/powers/tornadoes.ts` | 231 | 头部（1-140） | 龙卷风 | 路径随机游走偏向风；rage 伤害/拔树/吹火/惊吓/危险区 | `:11-28, 45-122` |
| `src/simulation/powers/volcanoes.ts` | 586 | 头部（1-120） | 火山 | 隆起 6s、喷发 20+50×strength、冷却 40s；熔岩舌遇水；火山弹 | `:9-45, 88-120` |
| `src/simulation/powers/explosions.ts` | 230 | 头部（1-130） | 爆炸 | 统一 blast：弹坑深度 0.3R、核心 0.85R、点燃概率 0.9→0.12、拔树/焦痕/危险区 | `:8-43, 45-130` |
| `src/simulation/powers/black-holes.ts` | 279 | 头部（1-90） | 黑洞 | 引力拉速 1.3→0.55×radius/s；核心 14% 吞噬；5 阶段地形崩解；`consumeCell` | `:17-50, 52-90` |
| `src/simulation/powers/falling-bombs.ts` | 87 | 全文（分段） | 下落核弹 | tick 计时 44（旧档 28）；暂停冻结；存档字段；落地 `explode(nuclear, power 3)` | `:6-17, 34-80` |
| `src/simulation/powers/land-powers.ts` | 231 | 头部（1-120） | 地形神力 | raise/lower `(14+0.25R)*(strength/0.6)*seconds`；flatten 3/s；smooth 4/s；树种按气候；paint 地面表 | `:20-32, 52-120` |
| `src/simulation/fauna/fauna.ts` | 934 | 头部（1-180）+ 方法索引 | 动物系统 | Animal/Herd 字段；常数（群散 30、换目标 25-65s、恐惧衰减 0.12/s、尸体 30s 等）；系统依赖注入 | `:33-64, 68-108, 154-180, 412` |
| `src/simulation/fauna/beast-instincts.ts` | 761 | 头部（1-120） | 猛兽本能 | 嗅觉 300m、巡猎 3500m、饥饿 0.7/天、群猎同伴 1/3、咬伤 0.12-0.19、冲撞伤害 | `:11-59, 92-120` |
| `src/simulation/saved-world.ts` | 363 | 全文（分段） | 存档 schema/迁移 | `SAVE_VERSION=1`；`snapshotShapeSchema` 宽松形状校验；植物名称表与重映射；`hasLandChanged/needsLegacyFingerprint`；`summarizeWorld` | `:14-23, 60-213, 231-363` |
| `src/simulation/saved-resources.ts` | 92 | 头部（1-80） | 资源迁移 | 旧 `stone` 库存/工具/武器/携带/战利品统一转 `wood` | `:7-80` |
| `src/simulation/chronicle.ts` | 70 | 全文（分段） | 编年史 | 18 类事件；`record/takeEntries`；快照含 nextId | `:1-70` |
| `src/simulation/identifiers.ts` | 19 | 全文（分段） | ID 池 | 单调递增；`upcoming/restore` | `:1-19` |
| `src/game/game-session.ts` | 288 | 全文（分段） | 主线程会话 | 命令时间记录；`#isAdvanceDue`；单在途 RPC；`saveWorld` 等空闲/冲刷；编年史 300 条上限；效果队列 | `:13-16, 111-164, 214-269` |
| `src/game/simulation-connection.ts` | 121 | 全文（分段） | 连接层 | 命令数组 splice 发送；`#request` 失败追踪；`transfer(saved, buffersWithin(saved))`；销毁终止 worker | `:19-121` |
| `src/game/game-engine.ts` | 491 | 全文（分段） | 主引擎 | 启动并行 graphics/session；`#frame` 帧节流/分辨率/相机/输入/渲染；`run()` setAnimationLoop；拾取与神力/手工具 | `:81-214, 216-248, 299-359, 377-479` |
| `src/game/world-mirror.ts` | 284 | 全文（分段） | 渲染镜像 | `MirroredVegetation.apply` 按索引写并扩容；`WorldMirror.apply` 应用 rows/patches/vegetation/water 并增版本；`gameSecondsSinceTick` 外推≤0.1s | `:44-112, 168-205` |
| `src/game/frame-pacer.ts` | 41 | 全文（分段） | 帧率节流 | 失焦 30fps、活动 0 间隔、空闲 60fps、提前 2ms | `:1-40` |
| `src/game/resolution-governor.ts` | 71 | 全文（分段） | 动态分辨率 | 22/18ms 阈值；×0.85 步进；最低 0.5/0.75DPR；1.5s 沉降/6s 恢复；hold 锁定 | `:1-70` |
| `src/game/open-session.ts` | 51 | 全文（分段） | 会话打开 | 新世界/读档统一入口；AbortSignal 取消；失败释放连接 | `:23-51` |
| `src/rendering/world-renderer.ts` | 642 | 全文（分段） | 渲染总装 | 构造顺序与全部子视图；`render()` 流程；`#applyChanges`；`warmUp`；待机/云拖拽/选择环 | `:114-256, 309-396, 398-462` |
| `src/rendering/world-changes.ts` | 80 | 全文（分段） | 渲染变更消费 | `take()` 读 groundRuns/heightRegion/waterVersion/vegetationIndices | `:4-37` |
| `src/rendering/view-input.ts` | 21 | 全文（分段） | LOD 判定 | `levelWithin(distance, limits, detail)`；`assignSphereLevels` 视锥+距离 | `:4-43` |
| `src/rendering/render-quality.ts` | 54 | 全文（分段） | 画质档 | high/medium/low 9 项参数（云 64/46/28、草 288/208/0、阴影 4096/2048/1024 等） | `:5-51` |
| `src/rendering/terrain/patch-grid.ts` | 242 | 全文（分段） | 地形补丁 LOD | 每 patch 多层级 instanced geometry；`origin` 实例属性；视锥裁剪+距离层级；仅变化时 refill origins | `:61-142, 152-203, 224-241` |
| `src/rendering/terrain/terrain-view.ts` | 227 | 头部（1-140） | 地形视图 | 内陆/海岸两个 PatchGrid；共享 `patchLevels`；高度变化只 remeasure 受影响 patch | `:27-119` |
| `src/rendering/vegetation/vegetation-chunks.ts` | 375 | 头部（1-130）+ 检索 | 植被渲染 | 16 格块、物种:变体桶、远变体合并、`SPARSE_SHARE=1/3` 稀疏 | `:25-28, 43-93, 95-111` |
| `src/rendering/water/water-contours.ts` | 878 | 头部（1-80） | 水面轮廓 | 4×子格等高线场；河宽/岸线平滑 12 遍；桥/泉/湖边界常量 | `:21-42, 76-80` |
| `src/rendering/atmosphere/cloud-deck.ts` | 1637 | 检索（文件名/行数） | 云 | 仓库最大源文件（未精读） | — |
| `src/rendering/agents/people-view.ts` | 362 | 头部（1-80） | 人物渲染 | 距离档 70/120/420；调色板 6 色槽；`PartBatches` 合批；程序姿态表 | `:38-76` |
| `src/models/plants/tree-mesher.ts` | 837 | 头部（1-90） | 树木网格 | 按 PlantDetailLevel 的分支层数/分段常量；体积噪声；LOD 简化 | `:24-84` |
| `src/models/people/human-clips.ts` | 611 | 头部（1-80） | 人物动画 | 手工关节角度关键帧（砍树/挖矿/拉弓等）；程序步态参数 | `:13-80` |
| `src/audio/sound-engine.ts` | 515 | 头部（1-120） | 音频引擎 | 24 声部；4 总线；单 AudioContext；panner；默认音量；音乐走 HTMLAudioElement | `:6-16, 81-118` |
| `src/audio/world-sounds.ts` | 283 | 头部（1-110） | 世界声音 | 预加载 8 个交互音；发射器分桶 80m/数量上限；监听高度 clamp；熔岩热格筛选 | `:20-40, 54-110` |
| `src/features/saves/save-database.ts` | 282 | 头部（1-160） | IndexedDB 存档 | DB `ashfolk` v1；worlds 元数据 / states（journal+state）；listing/record schema；transactions 包装与 fallback | `:13-87, 116-160` |
| `src/features/saves/saves-store.ts` | 152 | 头部（1-80）+ 检索 | 存档 store | `AUTOSAVE_MILLISECONDS=60_000`；`saveNow` 捕获结果与 busy/failed；`acceptedLand` | `:7-70` |
| `src/features/saves/world-saver.ts` | 117 | 全文（分段） | 保存状态机 | changes 未变则 unchanged；busy 重试 6×500ms；写元数据+state+journal | `:6-7, 40-116` |
| `src/features/saves/land-changed-dialog.tsx` | 110 | 头部（1-60） | 地形变更提示 | 检测 `useIsLandChangePending` → 暂停 + `markLandChanged`；玩家选择继续/重开 | `:35-60` |
| `src/features/world/world-store.ts` | 207 | 头部（1-207） | HUD store | 125ms 节流；通知最多 4 条/7 秒；`keptRules` 避免无变化重渲染；通知类别集合 | `:9-22, 68-125, 127-199` |
| `src/features/time/time-controls.tsx` | 107 | 全文（分段） | 时间 UI | 暂停 + 5 档倍速；窄屏退化为 select | `:12-107` |
| `src/features/minimap/minimap-painter.ts` | 232 | 头部（1-70） | 小地图 | 176px；地形 1s 刷新/覆盖层 100ms；标记形状 | `:7-12, 36-70` |
| `src/features/guide/guide-card.tsx` | 265 | 头部（1-60） | 新手引导 | 任务卡 action（选神力/聚焦营地）/打开日志 | `:1-60` |
| `src/shared/random.ts` | 103 | 全文（分段） | 随机 | xoroshiro128+；4 次预热；`RandomState`；`derive` 依赖父流 | `:1-103` |
| `src/shared/math.ts` | 83 | 全文（分段） | 数学/哈希 | `hashToUnit` 正弦哈希；clamp/lerp/smoothstep/wrapAngle/distanceToSegment | `:1-83` |
| `src/shared/noise.ts` | 113 | 全文（分段） | 噪声 | simplex 2D/3D；分形与脊状噪声；2.03/2.05 频率比 | `:4-113` |
| `src/content/buildings.ts` | 256 | 全文（分段） | 建筑目录 | 15 种建筑全字段表（burnTime/capacity/cost/footprint/health/role/slope/storage/tech/work） | `:4-42, 44-256` |
| `src/content/technologies.ts` | 197 | 全文（分段） | 科技目录 | 19 项科技、cost 40→880、前置与材料需求；`nextTechnology` 线性顺序 | `:3-197` |
| `src/content/eras.ts` | 85 | 全文（分段） | 时代目录 | 6 个时代与解锁科技 | `:3-85` |
| `src/content/resources.ts` | 71 | 全文（分段） | 资源目录 | 6 食物 + 10 材料 + 3 武器；腐烂率；分组 | `:1-71` |
| `src/content/recipes.ts` | 92 | 全文（分段） | 配方目录 | 8 个配方：输入/输出/秒/站点/科技/金属头 | `:5-92` |
| `src/content/animals.ts` | 170 | 全文（分段） | 动物目录 | 5 种动物全字段（abundance/breeding/flee/health/herd/hitChance/lifespan/speed 等） | `:3-170` |
| `src/content/world-rules.ts` | 79 | 全文（分段） | 世界规则 | 5 组 16 个乘数（fire/life/nature/storms/water）；`multiplier` 元数据；校验回退默认 | `:4-79` |
| `src/content/crops.ts` | 113 | 头部（1-70） | 作物目录 | 6 作物；growSeasons/收获与播种季窗口/产量/科技；围栏偏移 16 | `:4-70` |
| `src/content/deposits.ts` | 64 | 全文（分段） | 矿藏目录 | 铜/锡/铁/黏土：密度、半径、reach 900-1500、资源、科技、地面 | `:5-64` |
| `src/content/powers.ts` | 587 | 头部（1-200）+ 检索 | 神力目录 | 29 神力分 3 类（elements/land/life），brush/point 用法；zod 参数与默认值 | `:13-200` |
| `src/content/grounds.ts` | 398 | 头部（1-130）+ 检索 | 地面目录 | 18 种地面；fertility/flammability/fuel/grass/holdsTrees/regrowth/walkSpeed/四季颜色 | `:4-130` |
| `src/content/plants.ts` | 433 | 头部（1-140）+ 检索 | 植物目录 | 物种枚举 0-27；`TREE_SPACING=5`；功能性状（canopyFuel/form/heightRange/radiusPerMeter/steepestSlope/wood） | `:6-140` |
| `src/content/biomes.ts` | 56 | 全文（分段） | 群系 | 13 个群系索引与名称 | `:1-56` |
| `src/content/seasons.ts` | 35 | 全文（分段） | 季节 | 4 季；±10°C；生长季 0.2–2.6；冬季 ≥3 | `:1-35` |
| `src/content/weather.ts` | 130 | 全文（分段） | 天气目录 | 9 类天气全参数；季节权重；降雪温度 0.5；温度 ±30、风速 90 | `:1-130` |
| `docs/plan.md` | 730 | 分段（1-200）+ 标题检索 | 架构规划 | What works / What hurts / Saves come first / Determinism / 目标结构 / 属性-反应模型 / 迁移清单；作者自述改一处牵 35-41 文件 | `:28-148, 182-224, 385-508` |
| `docs/roadmap.md` | 195 | 分段（1-150） | 路线图 | Now/Next/Later；Deeper tribes/Replays/Localization/Lockstep/Mods；最后审于 v0.10.0 | `:5, 13-150` |
| `DOCS-DELTA.md` | 93 | 全文（分段） | 版本补记 | 0.8–0.12.6 变更；未竟提案清单；实现细节（存档/灾难/渲染/浏览器状态） | `:9-19, 21-86` |
| `AGENTS.md` | 72 | 全文（Read） | 维护规约 | 引擎/模拟边界、确定性、水规则、LOD、TSL 浮点、图标/面板规则、存档命名、agent 工作树 | `:46-72` |
| `README.md` | 117 | 全文（Read） | 项目介绍 | 功能列表、技术栈、架构目录图、音频版权说明 | `:39-100, 114-115` |
| `biome.jsonc` | 105 | 全文（分段） | 边界强制 | `noRestrictedImports` 两档 override：引擎禁 React/UI；模拟禁 three/game/models/rendering | `:44-104` |
| `vite.config.ts` | 121 | 全文（分段） | 构建/测试 | unit/browser 两个 vitest 项目；browser 用 playwright Chromium 串行；PWA 缓存 .webm | `:34-121` |
| `tsconfig.engine.json` | 24 | 全文（分段） | 编译边界 | engine composite；`noUncheckedIndexedAccess=false` | `:1-24` |
| `package.json` | 68 | 全文（分段） | 依赖/脚本 | version 0.15.0；bun 1.4.5；three 0.187、react 19.3、zod 4、comlink、pure-rand、zustand | `:1-68` |

## 未读文件与原因

- **`src/rendering/**` 大部分着色器/视图**：`cloud-deck.ts`（1637）、`water-contours.ts` 后半、`terrain-material.ts`、`water-material.ts`、`grass-field.ts`、`crop-field.ts`、`fire-view.ts`、`effect-view.ts`、`atmosphere/*` 等需要 WebGPU/TSL 背景且与模拟核心关系较弱，仅读入口与接口；未逐行读。
- **`src/models/**`**：`tree-species.ts`、`shapes.ts`、`monuments.ts`、`human-model.ts`、`era-dwellings.ts`、`era-workplaces.ts`、动物模型等程序化建模细节未读，只读 `tree-mesher.ts` 与 `human-clips.ts` 头部；它们不影响模拟/存档结论。
- **`src/audio/**` 其余**：`sound-catalog.ts`、`ambience.ts`、`disaster-sounds.ts`、`story-sounds.ts`、`music-player.ts` 等未读；仅通过 `sound-engine`/`world-sounds` 头部了解架构。
- **`src/features/**` 多数组件**：`powers/*`、`inspector/*`、`journal/*`、`settings/*`、`labels/*`、`filming/*`、`testing/*` 未逐行读；只读 `world-store`、`time-controls`、`saves/*`、`minimap`、`guide` 头部。UI 细节对迁移价值有限。
- **`src/simulation/society/rivalry/` 子模块**：`raid-phases.ts`、`raid-job.ts`、`war-parties.ts`、`peace.ts`、`land-friction.ts`、`strikes.ts`、`engagement.ts`、`defense-jobs.ts`、`foes.ts`、`arrows.ts`、`territory.ts`、`walls.ts`、`provisions.ts`、`stories.ts`、`combat-ledger.ts` 未逐行读；只通过 `rivalry-system.ts` 头部与 `raid-campaigns/relations` 全文了解主干。
- **`src/simulation/society/jobs/*` 具体任务实现**：除 `job.ts` 基元外，`build-job/chop-job/deliver-job/eat-job/farm-job/hunt-job/...` 未逐个读；其模式由 `Errand`/`work-planner` 可推知，但个别任务的特殊逻辑（如 `hunt-job` 的围猎、`build-job` 的远征）未核验细节，报告中相关描述为 `[归纳]`。
- **`src/simulation/fauna/fauna.ts`、`beast-instincts.ts` 后半**：只读头部常量与接口，群迁移/产仔/群猎状态机细节未逐行核验。
- **`src/simulation/society/camp-sites.ts`、`prospecting.ts`、`plots.ts`、`trodden-ground.ts`、`warmth.ts`、`weapons.ts`、`resources.ts`、`tools.ts`、`tribe-places.ts`、`footprints.ts`、`building-pads.ts`**：未读或仅通过调用点推断。
- **`src/simulation/world/monument-damage.ts`、`sparse-values.ts`**：未读（只知接口用途）。
- **`src/simulation/powers/` 其余**：`great-elements.ts`、`life-powers.ts`、`earthquakes.ts`、`tower/tornado-path.ts`、`black-hole-faults.ts`、`black-hole-inflow.ts`、`monument-shock.ts` 未读；`land-powers.ts` 只读前 120 行。
- **`src/generation/` 其余**：`crossings.ts`、`river-carving.ts`、`river-spacing.ts`、`springs.ts`、`monuments.ts`、`wetlands.ts`、`deposits.ts`、`relief.ts`、`terrain-slopes.ts`、`valleys.ts`、`lake-basins.ts`、`ponds.ts`、`woodland.ts`、`legacy-vegetation.ts` 等只通过 `world-generator.ts` 调用关系了解，未读实现。
- **`src/game/` 输入/相机/工具**：`pointer-controls.ts`、`entity-picker.ts`、`god-camera.ts`、`hand-tool.ts`、`power-tool.ts`、`keyboard-controls.ts` 等未读；只读 `game-engine.ts` 调用方式。
- **`tests/`、`scripts/`、`worker/`**：未逐用例读；只知道测试数量、配置和场景脚本用途。
- **原因**：调研以“模拟核心 → 数据/存档 → 渲染耦合点”为主轴，时间与上下文预算优先保证主循环、AI、生态、生成、寻路、存档、渲染 LOD 的事实准确；其余子系统按接口与调用关系覆盖，已在 REPORT §14 标注未验证范围。
