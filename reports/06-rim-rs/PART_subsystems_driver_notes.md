# 06-rim-rs 子系统补充札记：未逐行精读的 Job driver 与世界系统（头部/接口级证据）

> 说明：本文件补足 `REPORT.md` 正文因篇幅未展开的 `crates/rimworld_sim/src/sim/*.rs` 与部分 giver 模块。内容来自对每个文件头的 doc 注释、`impl`/符号清单与调用入口的核对（**未逐行核对全部公式**，已在 `READING_LOG` 的“未读文件与原因”中标注）。每个条目标注“文件头自述/符号事实”，凡推断标 `[推断]`。路径相对 `repos/06-rim-rs`。

## 1. 建造与生产类 driver

- **`sim/construction.rs`（1,338 行）**：文件头自述负责 “Construction job drivers (docs/research.md §22): `HaulToContainer` deliveries into blueprints and frames, and `FinishFrame`”。`EnrouteManager`（`construct.rs` 顶层同源；45-90 行）记录 `Enroute { container, pawn, def, count }`，`add` 对同一 pawn/容器/def 累加、`get` 可排除自己的在途量、`release_all_claimed_by` 在 job 清理时释放（`sim.rs:1568`）。`place_blueprint_rotated` 位于 `sim/construction.rs:986`；`WorkGiver_ConstructDeliverResourcesToBlueprints/Frames` 与 `WorkGiver_ConstructFinishFrames` 分别在 `think.rs:846-857`、`1000-1008` 绑定。`[归纳]` 这是“蓝图→框架→落成”的物料与工时双阶段模型，和 `construct.rs` 的 `DeliverResources/FinishFrames` 两个 giver 配套。
- **`sim/cooking.rs`（925 行）**与 **`cook.rs`（410 行）、`bills.rs`（495 行）**：`cook.rs` 头自述为 `WorkGiver_DoBill`（工作表检查、bill 顺序、`TryFindBestIngredientsHelper` 原料搜索、失败重检 500–600 tick）；`sim/cooking.rs` 负责 `JobDriver_DoBill` 的 `Toils_Recipe` 进度；`bills.rs` 是 `BillStack`/`Bill_Production` 与配方数据辅助。`JobKind::DoBill { giver, bill, ingredient, count, stage: DoBillStage }` 在 `job.rs:184-192`；`DoBillStage::{Start,GotoIngredient,CarryToTable,GotoTable,Work{work_left,spent}}` 在 `job.rs:367-379`。`start_job` 对 `DoBill` 依次预约工作台、交互格与 `target_queue_b` 原料（`sim.rs:1730-1760`）。`sim.rs:2494-2551` 有食物中毒实现（`ingestion_food_poisoning`/`add_food_poisoning`）。
- **`sim/researching.rs`（744 行）**与 **`research.rs`（125 行）**：`research.rs` 头自述 `WorkGiver_Researcher` 在选定项目时派研究员去最佳 bench；常量 `RESEARCH_TOIL_TICKS=4000`、`RESEARCH_POINTS_PER_SPEED=0.00825`、`RESEARCH_XP_PER_TICK=0.1`（`research.rs:16-22`）；`sim/researching.rs` 管理 `ResearchManager`/bench 速度（`ResearchSpeedFactor` 与房间部件）与 `JobDriver_Research`。`[推断]` 房间部件对研究速度的影响与 `stats.rs` 的 Stat 求值入口相连，但未逐行核对。
- **`sim/mining.rs`（文件头）**：自述 `JobDriver_Mine`：走到可触摸岩石，按 `round(100 / MiningSpeed)` tick 用镐击打（天然岩每次 80 伤害），击碎后可能掉落矿产；`MineStage::{Goto, Mining{ticks_to_hit}}`（`job.rs:304-310`）。
- **`sim/deconstructing.rs`**：自述 `JobDriver_Deconstruct`：走到可触摸建筑，以 `clamp(WorkToBuild, 20, 3000)` 的工时、`ConstructionSpeed × 1.7` 的效率拆除并返还部分材料；`DeconstructStage::{Goto, Work{work_left}}`（`job.rs:295-300`）。
- **`sim/flooring.rs` 与 `floorwork.rs`**：`floorwork.rs` 实现 `WorkGiver_ConstructRemoveFloor`/`ConstructSmoothFloor`/`ConstructSmoothWall`；`sim/flooring.rs` 驱动 `JobDriver_AffectFloor`（移除地板/平滑地板）与平滑岩墙；阶段复用 `RoofStage::{Goto, Work{work_left}}`（`job.rs:324-330`），`start_job` 对 `AffectFloor` 用 `Target::Floor(cell)` 预约、`SmoothWall` 用 `Target::Cell(cell)`（`sim.rs:1695-1709`）。
- **`sim/roofing.rs` 与 `roof.rs`**：`roof.rs` 头自述处理屋顶可跨度、封闭房间自动建屋顶区域（`AutoBuildRoofAreaSetter`）与 `WorkGiver_BuildRoof`；`sim/roofing.rs` 负责自动屋顶队列、`JobDriver_BuildRoof` 及其每 tick 检查；`JobKind::BuildRoof { cell, stage: RoofStage }`（`job.rs:122-125`）与 `Target::Ceiling(cell)` 预约（`sim.rs:1691-1694`）。`RoofStage::Work` 注释称起始工作量 65（`job.rs:326-330`）。坍塌在 `sim/collapse.rs`（`RoofCollapseCellsFinder`/`RoofCollapseBuffer`，`sim.rs:207-210`、`roof_collapse` 字段）。
- **`sim/refueling.rs` 与 `refuel.rs`**：`refuel.rs` 头自述 `WorkGiver_Refuel` 在可燃料建筑降到目标燃料 30% 时派搬运工送燃料；`sim/refueling.rs` 是 `JobDriver_Refuel`：取燃料→搬到建筑→等 240 tick→装入；`RefuelStage::{GotoFuel, GotoBuilding, Wait{ticks_left}}`（`job.rs:313-321`）。

## 2. 医疗、救援与照料类 driver

- **`sim/rescuing.rs` 与 `rescue.rs`**：`rescue.rs` 头自述 `WorkGiver_RescueDowned` 派医生把未在床上的倒地殖民者搬到为其找到的床上；`sim/rescuing.rs` 实现 `JobDriver_TakeToBed`（走到倒地者→背起→搬到可触摸床→放上床）与喂食驱动（`FeedStage::{GotoFood, CarryToPatient, Feeding{ticks_left}}`，`job.rs:333-341`，注释称患者咀嚼 ×1.5 时间）。`start_job` 对 `Rescue` 先预约患者再预约床的 `sleeping_slots`（`sim.rs:1723-1738`），对 `FeedPatient` 先预约患者再预约食物（`sim.rs:1710-1722`）。
- **`sim/tending.rs` 与 `tend.rs`**：`tend.rs` 头自述 `WorkGiver_TendOther` 派医生给床上需要包扎的殖民者处理伤口，另有 `PatientGoToBed*` 患者 giver（`WorkGiver_PatientGoToBedEmergencyTreatment/Treatment/Recuperate`）；`sim/tending.rs` 是 `JobDriver_TendPatient`（无药品）：走到患者交互格→等 `600 / MedicalTendSpeed` tick→对最紧急的 `tendable` 伤口执行 `health::tend`（`health.rs:1086-1130`）。`TendStage::{Goto, Wait{ticks_left}}`（`job.rs:425-431`）。
- **`sim/crawling.rs`**：自述处理倒地殖民者的 `Downed` think 子树：能爬的倒地者爬向床（`JobGiver_PatientGoToBed` 在 `ThinkNode_CrawlInterrupt` 下…）；`tick_interval` 在“倒地、在移动、job 为 LayDown 且 `!can_crawl`”时 `end_job(false)`（`sim.rs:1419-1429`）；`refresh_move_costs` 对倒地者使用 `CrawlSpeed`（`sim.rs:1338-1342`）。

## 3. 战斗、狩猎与动物生态

- **`sim/hunting.rs`（615 行）与 `hunt.rs`**：`hunt.rs` 头自述狩猎与动物反应：站位搜索（`CastPositionFinder`）、动物逃跑目的地（`CellFinderLoose.GetFleeDestAnimal`）与 manhunter 行为；`sim/hunting.rs` 实现 Hunt 指定、`HuntWorkTarget`、`JobDriver_Hunt` 循环（站位→射击→处决倒地目标→搬运/交付）。`JobKind::Hunt { victim, stage: HuntStage, start_tick }` 与 `start_job` 预约 `Target::Pawn(victim)`（`sim.rs:1627-1630`）；`ThinkNode` 侧由 `HunterHunt`（`think.rs:809-822`）提供 `non_scan_job`。
- **`sim/predation.rs`（480 行）**：自述捕食者：无食物时搜索活猎物（`FoodUtility.BestPawnToHuntForPredator`、`IsAcceptablePreyFor`、`GetPreyScoreFor`）、追猎（`JobDriver_PredatorHunt`：跟随并攻击直至死亡，然后吃尸体）。`job.rs:232-239` 的 `PredatorHunt { prey, corpse, stage: PredatorStage, first_hit, start_tick }`；`sim/combat.rs:63-72` 处理 `PredatorStage::Follow` 时复用近战跟随机，首次攻击 `surprise = first_hit && !prey.is_colonist`（`sim/combat.rs:129`、`197-198`）。
- **`sim/wildlife.rs`（965 行）**：自述野生生物生态（`WildAnimalSpawner`、`GenStep_Animals`）与食草动物吃草（`FoodUtility.BestFoodSourceOnMap` for animals）；`Sim::tick` 中有 `wild_animal_spawner_tick`（`sim.rs:871`）；`think.rs:1063-1078` 的 `get_food` 对非 humanlike 使用预搜索的 `animal_food`（饥饿时用 `animal_food_whole_map`）。
- **`sim/corpses.rs` 与 `butchering.rs`**：`sim/corpses.rs` 头自述尸体：死亡 pawn 留下 `Corpse_<race>` 物品放在其格（或附近），可腐烂与风化；`Sim::die`（`sim.rs:1132-1158`）结束 job/清除预留并调用 `spawn_corpse_hunted`（`sim/corpses.rs:25`）；`sim.rs:232` 的 `corpses: BTreeMap<ItemId, PawnId>` 与 `sync_corpses`（`sim.rs:876`）维护映射；`butchering.rs` 处理 `Pawn.ButcherProducts` 与 `Corpse.ButcherProducts`（肉/皮数量）。

## 4. 社交、娱乐、环境杂物与放置

- **`sim/joy.rs` 与 `recreation.rs`（534 行）**：`recreation.rs` 头自述娱乐：殖民者何时寻求 Joy（`ThinkNode_Priority_GetJoy`）、如何按 `JoyGiverDef` 权重抽取活动（`JobGiver_GetJoy`）；`sim/joy.rs` 负责 joy 需求的 interval（含殖民地财富带来的期望）与 joy job（`JobDriver_GoForWalk`/`Skygaze`/`RelaxAlone`）。`JobKind::Joy { activity: JoyActivity, stage: JoyStage }`，`JoyActivity::{Walk{path [Cell; WALK_PATH_LEN], len, next}, Skygaze{cell}, Relax{cell}}`（`job.rs:193`、`382-415`）；`think.rs:524-548` 调用 `crate::recreation::get_joy`；`GAME_START_NO_IDLE_JOY_TICKS` 前不允许 idle joy（`think.rs:526-531`）。
- **`sim/collapse.rs`、`sim/apparel.rs`、`sim/filth.rs`、`sim/placing.rs`、`sim/work_settings.rs`**：`collapse.rs` 处理屋顶支撑失效后的坍塌标记/延迟；`apparel.rs` 是起始服装（`docs/research.md §41`）；`filth.rs` 是污物可落位置（`FilthMaker`）与 Pawn 脚底污物追踪（`Pawn_FilthTracker`：户外沾泥、在室内地板掉落、留下污迹/血迹）；`placing.rs` 复刻 `GenPlace.TryPlaceThing`（Near 模式：按径向 pattern 给每格打“契合度”分，选最好的格掉落，`docs/research.md §52`）；`work_settings.rs`（101 行）是 Work 页读写设置的桥。
- **`sim/zones.rs`、`sim/orders.rs`、`sim/designators.rs`**：已读头部；`zones.rs:1-45` 说明拖拽加格到选中同类型区域、相邻格合并、其余新建区域、区域只保留与首格连通部分、离地图边缘 `NO_ZONE_EDGE_WIDTH=5` 不设区域；`orders.rs` 处理浮菜单“Prioritize”工作命令及不可用原因（`WorkOrderBlock::{MissingCapacity, AlreadyDoing, NotAssigned, Research, Forbidden, NoPath}`）；`designators.rs` 校验/执行蓝图与命令（`NO_BUILD_EDGE_WIDTH=10`，`sim/designators.rs:14`）。

## 5. 应用层其余 UI 模块（头部/调用点级）

- **`ui/architect.rs`（757 行）**：建筑师菜单（建筑、区域、命令、地板）；`ui/mod.rs:686-702` 中 `main_buttons_ui`、`architect_ui` 参与 `UiSet::Widgets` 链；`low_priority_map_clicks` 在 `DesignatorSet` 之后、`SelectSet` 之前（`ui/mod.rs:705-710`）。
- **`ui/work_tab.rs`（698 行）** 与 **`ui/schedule_tab.rs`（390 行）**：分别编辑 `WorkSettings`（0–4 优先级）与 24 小时 `TimeAssignment`；`WorkSettings::effective` 在非 manual 模式下 humanlike 全按 3（`work.rs:96-103`），时间表影响 `work_priority`（`work.rs:177-187`）与 `rest::assignment_for`。
- **`ui/gizmo.rs`（685 行）**、**`ui/inspect.rs`（495 行）**、**`ui/tabs.rs`（899 行）**、**`ui/colonist_bar.rs`（337 行）**、**`ui/lang.rs`（107 行）**：分别是选中对象命令按钮、检视面板、主标签页、殖民者头像条与 Keyed 字符串翻译；`app/ui/mod.rs:716-727` 的 `load_font` 硬编码系统字体路径。
- **`app/designate.rs`（912 行）**：设计器快捷键（Z 仓库、P 种植、B 建造、L 地板、N 采矿、V 拆建、J 移除地板、H 平滑、T 砍、Y 收获等，`designate.rs:1-10`）、区域/建筑/植物绘制与 `BuildChoice`（22 个原型建筑列表，`designate.rs:76-100`）。

## 6. 读后归纳（这些模块的共同模式）

1. **每个 driver 一个 `sim/<verb>.rs`**，在 `tick_job`（`sim.rs:3860-4123`）中按固定顺序用 `if let Some(event) = xxx::tick_xxx(...) { return event; }` 询问；`start_job` 按 `JobKind` 建预留；`tick()` 用 `JobEvent` 分发。新增工作 = giver + JobKind + 阶段枚举 + 预留分支 + driver + 事件处理，模式统一但触点分散（6 处左右 `[归纳]`）。
2. **阶段枚举复用**：`RoofStage` 被 `BuildRoof`/`AffectFloor`/`SmoothWall` 共用（`job.rs:324-330`）；`IngestStage`/`HaulStage`/`CleanStage` 等各自在 `job.rs` 与 `sim.rs` 处理；`[推断]` 这是作者在防止枚举爆炸与保持语义清晰之间的折中。
3. **动物与人类共用同一套 ThinkTree/Job 机制**，通过 `humanlike` 标志与不同的 Def（`thinkTreeMain`、`RaceProperties.intelligence`）区分（`sim.rs:505-509`、`sim.rs:3578-3582`）；动物 `update_rate=15` 固定（`sim.rs:593-596`）。
4. **UI 不直接改状态**：所有建筑/区域/命令都走 `Sim` 的 `can_*`/`place_*`/`zone_add`/`designate_cells`/`apply(Command)`；`ui/*` 通过 `ResMut<SimState>` 调用这些方法（如 `ui/designator.rs:666-712`、`ui/float_menu.rs:157-230`）。
5. **未读部分的验证缺口**：上述 driver 的数值常量（采矿伤害、建造速率、燃料用量、研究速度、外交/动物生态参数等）只从文件头 doc 注释与阶段字段获得，未逐行核对实现；如需移植，请以对应文件的实现为准，而不是以本札记为最终数值。
