# 专题 04 附录 A：架构范式锚点核验台账与 43 项目范式索引

> 配套正文：`synthesis/themes/04-architecture-paradigms.md`。本附录只放“可复查的台账”，不重复正文论证。核验方法：`repos/<id>/` 只读定位真实文件、读取指定 1-based 行并比对行内容；未命中的路径已在核验时修正为仓库实际路径（如 `13-widelands` 的 `src/commands/cmd_queue.h`、`12-mindustry` 的 `annotations/.../EntityProcess.java`、`19-citybound` 的 `cb_server/main.rs`、`03-worlds` 的 `Assets/Scripts/WorldEngine/...`）。commit 以各项目 `REPORT.md` 元信息为准（`14-space-station-14` `e283f8c`、`19-citybound` `817de55`、`12-mindustry` `19a0f40`、`18-cataclysm-dda` `45f787b`）。

## A1. 源码锚点核验记录（行内容为核实值，非转述）

### 14-space-station-14（commit e283f8c）

| 锚点 | 行内容（核验） |
|---|---|
| `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533` | `private ArchetypeEventEntry[] BuildArchetypeEntries(EventData data, int archetype, int index)` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:562` | `private void EntDispatch(EntityUid euid, EventData data, ref Unit args)` |
| `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:9` | `internal sealed class Archetype` |
| `RobustToolbox/Robust.Shared/GameObjects/Archetype.cs:11` | `// Will use Arch at some point; this is just a lightweight one so we can nuke EntityEventTable without a larger query migration.` |
| `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:244` | `CalculateUpdateOrder(` |
| `RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:326` | `public void TickUpdate(float frameTime, bool noPredictions)` |
| `RobustToolbox/Robust.Shared/GameObjects/EntitySystem.cs:156` | `protected void QueueLocalEvent(EntityEventArgs message)` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:272` | `public virtual void TickUpdate(float frameTime, bool noPredictions, Histogram? histogram)` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.cs:441` | `internal void DirtyInternal(` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698` | `public struct EntityQueryEnumerator<TComp1> : IDisposable` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityManager.LifeCycle.cs:16` | `internal void LifeAddToEntity<T>(EntityUid uid, T component, CompIdx idx) where T : IComponent` |
| `RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Ordering.cs:14` | `private void UpdateOrderSeq(Type eventType, EventData sub)` |
| `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:145` | `public string[]? Parents { get; private set; }` |
| `RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:255` | `internal EntitySpawnPlan GetLoadPlan(IComponentFactory factory)` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620` | `private void UpdateProcessing(float frameTime)` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:682` | `private AtmosphereProcessingCompletionState ProcessAtmosphere(Entity<GridAtmosphereComponent, GasTileOverlayComponent, MapGridComponent, TransformComponent> ...)` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:700` | `case AtmosphereProcessingState.Revalidate:` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11` | `private void ProcessCell(` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117` | `private void Archive(TileAtmosphere tile, int fireCount)` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:121` | `// TODO ATMOS: This is an extremely large hotspot in LINDA, accounting for 1/5th of its time.` |
| `Content.Server/NPC/HTN/HTNSystem.cs:26` | `private readonly JobQueue _planQueue = new(0.004);` |
| `Content.Server/NPC/HTN/HTNSystem.cs:178` | `public void UpdateNPC(ref int count, int maxUpdates, float frameTime)` |
| `Content.Server/NPC/HTN/HTNSystem.cs:342` | `private void Update(HTNComponent component, float frameTime)` |
| `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637` | `public void PredictTicks(GameTick predictionTarget)` |
| `RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:704` | `public void ResetPredictedEntities()` |
| `Content.Server/NodeContainer/EntitySystems/NodeGroupSystem.cs:56` | `public bool PauseUpdating = false;` |
| `Content.Server/Power/EntitySystems/PowerNetSystem.cs:292` | `// TODO: Instead of querying ALL power components every tick, and then checking if an event needs to be` |
| `Content.Server/Body/Systems/RespiratorSystem.cs:35` | `[Dependency] private AlertsSystem _alertsSystem = default!;` |
| `Content.Server/Atmos/EntitySystems/AtmosphereSystem.cs:36` | `[Dependency] private SharedPhysicsSystem _physics = default!;` |
| `Content.Shared/Atmos/TileAtmosphere.cs:154` | `public GasMixture? AirArchived;` |
| `Content.YAMLLinter/Program.cs:81` | `private static async Task<(Dictionary<string, HashSet<ErrorNode>>, List<string>)> ValidateInstance(` |

### 06-rim-rs（Bevy 0.19 仅前端；模拟 crate 零引擎）

| 锚点 | 行内容（核验） |
|---|---|
| `crates/rimworld_sim/Cargo.toml:9-14` | `[dependencies] rimworld_defs / thiserror / serde / serde_json`（无 bevy/rayon） |
| `crates/rimworld_sim/src/sim.rs:654` | `pub fn apply(&mut self, command: Command) -> Result<Cell, CommandError> {` |
| `crates/rimworld_sim/src/sim.rs:729` | `pub fn tick(&mut self) {` |
| `crates/rimworld_sim/src/sim.rs:1356` | `fn interval_part(&mut self, i: usize) {` |
| `crates/rimworld_app/src/main.rs:116` | `.insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND as f64))` |
| `crates/rimworld_app/src/main.rs:152` | `.add_systems(FixedUpdate, tick_sim)` |
| `crates/rimworld_app/src/main.rs:235` | `fn tick_sim(mut sim: ResMut<SimState>, speed: Res<SimSpeed>) {` |
| `crates/rimworld_sim/src/think.rs:222` | `pub fn think(tree: &ThinkTreeDef, ctx: &mut ThinkContext<'_>) -> Option<ThinkResult> {` |
| `crates/rimworld_sim/src/think.rs:288` | `"ThinkNode_PrioritySorter" => {` |
| `crates/rimworld_sim/src/think.rs:327` | `"ThinkNode_SubtreesByTag" => {` |
| `crates/rimworld_sim/src/think.rs:820` | `struct GiverEnv<'a, 'c> {`（WorkGiver 按类名字符串分发区起点） |
| `crates/rimworld_sim/src/work.rs:129` | `pub fn giver_lists(` |
| `crates/rimworld_sim/src/work.rs:486` | `fn closest_thing_reachable(` |
| `crates/rimworld_sim/src/reservation.rs:84` | `stack_count: i32,`（预留结构字段） |
| `crates/rimworld_app/src/camera.rs:30` | `scale_for_root_size(SIZE_RANGE_MIN, window_height),` |
| `crates/rimworld_sim/src/path.rs:218` | `struct Frontier {`（4 叉堆 A*） |

### 02-gaia-maker（Bevy 0.15 外壳 + 单 Planet Resource）

| 锚点 | 行内容（核验） |
|---|---|
| `src/planet/mod.rs:135` | `pub fn advance(&mut self, sim: &mut Sim, params: &Params) {` |
| `src/planet/mod.rs:154` | `pub fn update(&mut self, sim: &mut Sim, params: &Params) {` |
| `src/manage_planet.rs:79` | `.add_systems(FixedUpdate, update.run_if(in_state(GameState::Running)))` |
| `src/manage_planet.rs:160` | `fn update(` |
| `src/planet/heat_transfer.rs:54` | `let par_iter = sim.atemp_new.par_iter_mut().enumerate();` |
| `src/planet/sim.rs:11` | `pub struct Sim {` |
| `src/planet/misc.rs:4` | `pub fn linear_interpolation(table: &[(f32, f32)], x: f32) -> f32 {` |
| `src/planet/civ.rs:176` | `static CHANGE_WEIGHT: OnceLock<Vec<WeightedIndex<u32>>> = OnceLock::new();` |
| `src/saveload.rs:57` | `pub fn save_to(planet: &Planet, save_state: &mut SaveState, auto: bool) -> Result<(String, u32)> {` |
| `src/planet/animal.rs:44` | `fn process_each_animal(` |
| `src/planet/biome.rs:196` | `let mut rng = misc::get_rng();`（并行闭包内新建 RNG） |

### 19-citybound（kay Actor 运行时；单线程；车辆为值数组）

| 锚点 | 行内容（核验） |
|---|---|
| `cb_time/src/actors/mod.rs:9` | `pub trait Temporal {` |
| `cb_time/src/actors/mod.rs:37` | `TemporalID::global_broadcast(world).tick(` |
| `cb_simulation/src/transport/microtraffic/mod.rs:19` | `#[derive(Compact, Clone)]`（`Microtraffic` 结构起始） |
| `cb_simulation/src/transport/microtraffic/mod.rs:248` | `impl Temporal for Lane {` |
| `cb_simulation/src/transport/microtraffic/mod.rs:254` | `let do_traffic = current_instant.ticks() % TRAFFIC_LOGIC_THROTTLING` |
| `cb_simulation/src/transport/lane/mod.rs:11` | `#[derive(Compact, Clone)]`（`Lane` 结构定义区） |
| `cb_server/main.rs:79` | `system.process_all_messages();` |
| `cb_server/main.rs:100` | `let maybe_should_skip = system.networking_finish_turn();` |
| `cb_planning/src/lib.rs:152` | `pub fn update_for(&self, known_state: &KnownHistoryState) -> PlanHistoryUpdate<GI> {` |
| `cb_planning/src/lib.rs:489` | `pub fn actions_to(&self, other: &PlanResult<PK>) -> (ActionGroups, CVec<Prototype<PK>>) {` |
| `cb_planning/src/lib.rs:753` | `pub trait PlanningLogic: Compact + 'static {` |
| `cb_browser_ui/src/lib.rs:37` | `// TODO: not thread safe for now` |
| `cb_browser_ui/src/lib.rs:66` | `let mut system = kay::ActorSystem::new(kay::Networking::new(` |

### 16-veloren（specs ECS 在场 + rtsim 离屏表）

| 锚点 | 行内容（核验） |
|---|---|
| `rtsim/src/lib.rs:56` | `//! Rtsim is deliberately designed with an almost aggressively simplistic data` |
| `rtsim/src/lib.rs:162` | `pub struct RtState {` |
| `rtsim/src/lib.rs:236` | `pub fn bind<R: Rule, E: Event>(` |
| `rtsim/src/lib.rs:314` | `pub fn tick(` |
| `rtsim/src/rule/mod.rs:28` | `pub trait Rule: Sized + Send + Sync + 'static {` |
| `rtsim/src/ai/mod.rs:150` | `pub trait Action<S = (), R = ()>: Any + Send + Sync {` |
| `rtsim/src/data/nature.rs:7` | `/// Represents the state of 'natural' elements of the world such as` |
| `common/src/rtsim.rs:235` | `pub enum NpcActivity {` |
| `rtsim/src/data/mod.rs:37` | `pub const CURRENT_VERSION: u32 = 11;` |
| `rtsim/src/rule/npc_ai/mod.rs:97` | `const SIMULATED_TICK_SKIP: u64 = 10;` |

### 12-mindustry（编译期组件拼装 + 注解生成）

| 锚点 | 行内容（核验） |
|---|---|
| `annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60` | `public void process(RoundEnvironment env) throws Exception{` |
| `annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:346` | `if(!usedFields.add(f.name())){`（同名字段冲突报错） |
| `annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:792` | `.addStatement("nameMap.put(name, constructor)")` |
| `annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47` | `//load old revisions` |
| `annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131` | `void writeSync(MethodSpec.Builder method, boolean write, Seq<Svar> allFields) throws Exception{` |
| `core/src/mindustry/entities/comp/BuildingComp.java:655` | `public void sleep(){` |
| `core/src/mindustry/entities/comp/BuildingComp.java:869` | `public boolean acceptItem(Building source, Item item){` |
| `core/src/mindustry/entities/comp/BuildingComp.java:1950` | `public void updateConsumption(){` |
| `core/src/mindustry/world/Tile.java:240` | `public void setBlock(Block type, Team team, int rotation, Prov<Building> entityprov){` |
| `core/src/mindustry/world/Tile.java:609` | `protected void preChanged(){` |
| `core/src/mindustry/entities/EntityGroup.java:46` | `public EntityGroup(Class<T> type, boolean spatial, boolean mapping){` |
| `core/src/mindustry/entities/EntityGroup.java:258` | `public void add(T type){` |

### 13-widelands（时间轮 + 命令队列 + 懒加载 + 生产 DSL）

| 锚点 | 行内容（核验） |
|---|---|
| `src/commands/cmd_queue.h:28` | `constexpr uint32_t kCommandQueueBucketSize = 65536;  // Make this a power of two, so that % is fast` |
| `src/commands/cmd_queue.h:30` | `// This is the command queue. It is fully widelands specific,`（下文记录全局 priority_queue 瓶颈历史） |
| `src/logic/game.cc:850` | `void Game::do_send_player_command(PlayerCommand* pc) {` |
| `src/logic/game.cc:1039` | `void Game::send_player_command(PlayerCommand* pc) {` |
| `src/logic/game.cc:1056` | `void Game::enqueue_command(Command* const cmd) {` |
| `src/logic/game.cc:1086` | `void Game::send_player_build_road(int32_t pid, Path& path) {` |
| `src/logic/game_controller.h:41` | `class GameController {` |
| `src/logic/map_objects/description_manager.cc:74` | `void DescriptionManager::register_directory(const std::string& dirname,` |
| `src/logic/map_objects/description_manager.cc:132` | `void DescriptionManager::register_description(const std::string& description_name,` |
| `src/logic/map_objects/tribes/production_program.cc:1231` | `void ProductionProgram::ActConsume::execute(Game& game, ProductionSite& ps) const {` |
| `src/logic/game.h:67` | `// The entry types that are written to the syncstream` |
| `src/network/gamehost.cc:2105` | `void GameHost::request_sync_reports() {` |

### 18-cataclysm-dda（OOP + 数据工厂 + 三层空间切片）

| 锚点 | 行内容（核验） |
|---|---|
| `src/generic_factory.h:139` | `template<typename T>`（generic_factory 契约起点） |
| `src/generic_factory.h:245` | `bool handle_inheritance( T &def, const JsonObject &jo, const std::string &src ) {` |
| `src/generic_factory.h:584` | `};`（工厂模板结束） |
| `src/activity_actor.h:18` | `class activity_actor` |
| `src/behavior_oracle.cpp:40` | `predicate_map = {{` |
| `src/level_cache.h:135` | `uint64_t sight_revision = 0;` |
| `src/map_scale_constants.h:11` | `constexpr int MAPSIZE = 11;` |
| `src/submap.h:62` | `struct maptile_soa {` |
| `src/lightmap.cpp:166` | `static void mark_changed_submaps_dirty( level_cache &map_cache,` |

### 23-thrive（纯模拟 ECS + 生成时间表）

| 锚点 | 行内容（核验） |
|---|---|
| `src/general/base_stage/WorldSimulation.cs:36` | `protected float minimumTimeBetweenLogicUpdates = 1 / 60.0f;` |
| `src/general/base_stage/WorldSimulation.cs:183` | `public virtual bool ProcessLogic(float delta)` |
| `src/general/base_stage/WorldSimulation.cs:358` | `public Entity CreateEmptyEntity(ComponentType[] types)` |
| `src/general/base_stage/WorldSimulation.cs:374` | `public bool DestroyEntity(Entity entity)` |
| `src/general/base_stage/WorldSimulation.cs:447` | `public CommandBuffer StartRecordingEntityCommands()` |
| `src/general/base_stage/WorldSimulation.cs:822` | `private void ProcessDestroyQueue()` |
| `src/microbe_stage/MicrobeVisualOnlySimulation.cs:12` | `///   Handles displaying just microbe visuals (as alternative to the full <see cref="MicrobeWorldSimulation"/>)` |
| `src/tools/SystemToSchedule.cs:75` | `public static void ParseSystemAttributes(SystemToSchedule systemToSchedule)` |

### 27-neighborly / 01-ashfolk / 03-worlds / 07-keeperrl / 08-dwarfcorp / 17-project-alice / 10-project-porcupine / 24-alien / 28-cultivation-world-sim / 31-neomodloader / 33-zhulu-rebuild / 36-df-structures

| 锚点 | 行内容（核验） |
|---|---|
| `27-neighborly:src/neighborly/ecs.py:902` | `def add_system(` |
| `27-neighborly:src/neighborly/ecs.py:1102` | `class EventManager:` |
| `27-neighborly:src/neighborly/systems.py:782` | `class LifeEventSystem(System):` |
| `27-neighborly:src/neighborly/life_event.py:223` | `class LifeEvent(Event, metaclass=LifeEventMeta):` |
| `27-neighborly:src/neighborly/components/traits.py:87` | `def apply(self, target: GameObject) -> None:` |
| `01-ashfolk:src/simulation/simulation.ts:186` | `export class Simulation {` |
| `01-ashfolk:docs/plan.md:48` | `### What hurts` |
| `01-ashfolk:docs/plan.md:685` | `- **No ECS library and no full rewrite.** The grid is already structure-of-arrays.` |
| `01-ashfolk:src/workers/simulation-worker-api.ts:131` | `export function createSimulationWorkerApi(` |
| `01-ashfolk:src/game/world-mirror.ts:114` | `export class WorldMirror {` |
| `03-worlds:Assets/Scripts/WorldEngine/World.cs:290` | `private BinaryTree<long, WorldEvent> _eventsToHappen = new BinaryTree<long, WorldEvent>();` |
| `03-worlds:Assets/Scripts/WorldEngine/World.cs:618` | `public void Synchronize()` |
| `03-worlds:Assets/Scripts/WorldEngine/World.cs:1347` | `public void EvaluateEventsToHappen()` |
| `03-worlds:Assets/Scripts/WorldEngine/World.cs:1701` | `public void InsertEventToHappen(WorldEvent eventToHappen)` |
| `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:35` | `public static List<IWorldEventGenerator> OnSpawnEventGenerators;` |
| `03-worlds:Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2265` | `public long CalculateNextUpdateDate()` |
| `03-worlds:Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:12` | `public const float MaxAdminCost =` |
| `07-keeperrl:monster_ai.cpp:1224` | `void MonsterAI::makeMove() {` |
| `07-keeperrl:task_map.cpp:64` | `Task* TaskMap::getClosestTask(const Creature* creature, MinionActivity activity, bool priorityOnly,` |
| `07-keeperrl:time_queue.h:35` | `void makeExtraMove(Creature*);` |
| `07-keeperrl:time_queue.h:70` | `bool SERIAL(extraTurn) = false;` |
| `07-keeperrl:content_factory.cpp:329` | `optional<string> ContentFactory::readData(const GameConfig* config, const vector<string>& modNames) {` |
| `08-dwarfcorp:DwarfCorp/TaskManagement/Act.cs:14` | `public class Act`（注释：An act is another Name for a "Behavior"…） |
| `08-dwarfcorp:DwarfCorp/World/Voxels/ChunkUpdate.cs:32` | `for (var y = 0; y < VoxelConstants.ChunkSizeY; ++y)` |
| `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` | `CurrentDate = CurrentDate.Add(new TimeSpan(0, 0, 0, 0, (int)(t.ElapsedGameTime.Milliseconds * Speed)));` |
| `17-project-alice:src/gamestate/system_state.cpp:4352` | `// compile functions using llvm when available` |
| `17-project-alice:src/gamestate/system_state.cpp:4937` | `void state::single_game_tick() {` |
| `17-project-alice:src/gamestate/system_state.cpp:5135` | `concurrency::parallel_invoke([&]() {` |
| `17-project-alice:src/gamestate/commands_containers.hpp:11` | `command_type type;` |
| `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306` | `componentTypes = new Dictionary<string, System.Type>();` |
| `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:393` | `[XmlAttribute("capacity")]` |
| `10-project-porcupine:Assets/Scripts/Models/Job/JobQueue.cs:114` | `public Job GetJob(Character character)` |
| `24-alien:source/Engine/Impl/SimulationKernelsService.cu:83` | `void SimulationKernelsService::launchTimestepKernels(` |
| `28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135` | `SIMULATION_PHASES: tuple[SimulationPhase, ...] = (` |
| `28-cultivation-world-sim:src/sim/simulator_engine/simulator.py:10` | `class Simulator:` |
| `31-neomodloader:services/ModEnablePlan.cs:5` | `internal sealed class ModEnablePlan` |
| `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:19` | `/// <summary>`（单一数值管道说明；`:48` 为 `private struct Agg { public float Add; public float Mult; }`） |
| `36-df-structures:StructFields.pm:667` | `sub emit_struct_fields($$;%) {` |

> 说明：`02-gaia-maker` 的 `assets/planet.params.ron` 冗余字段、`12-mindustry` 的 `EntityGroup.fixedUpdate` 未调用、`26-worldengine` 的 `is_applicable()` 未调用等结论来自对应 `REPORT.md`/`DEEP_DIVE` 的静态阅读，本附录未逐条重跑全仓调用检索，按 `[仍为报告静态结论]` 使用。

## A2. 43 项目“架构范式一句话 + 关键骨架”索引（来自各 `SUMMARY.md` 范式行并对照 REPORT §7）

| 项目 | 范式一句话 | 对架构专题的价值 |
|---|---|---|
| 01-ashfolk | Worker 内 SoA typed-array 网格 + 对象实体 + 固定顺序系统；无 ECS/事件总线；主线程镜像 | 反面痛点“注册点分散/新增改 35 文件” + 被否 ECS 提案范本 |
| 02-gaia-maker | 单 Resource + 过程式阶段管线 + SoA 双缓冲；ECS 只做壳 | 同构网格最优形态；被否逐格 ECS；并行内 RNG 坑 |
| 03-worlds | OOP 继承 + 事件驱动 BinaryTree + JSON 表达式 DSL + 静态事件生成器按需挂接 | 宏观事件驱动/跳日期；内容爆炸不拖慢的挂接法 |
| 04-songs-of-foss | 生成期 FFI SoA 阶段；运行期 Lua 表 OOP + RAWS 注册表 + 决策链 + 协程 | 数据注册表、加载顺序即优先级；无运行时 mod 扫描 |
| 05-stella-dei | 过程式/数据导向 + Zig 编译期反射；模拟内嵌 GL | 反例：模拟不可无头；并行竞争 |
| 06-rim-rs | 大 Sim + 固定 tick + XML Def/ThinkTree；Bevy ECS 仅前端 | 与自研最同构的可行性证据；被否 ECS 核心/中央队列 |
| 07-keeperrl | OOP ~70% + 数据表 20% + 变体 10%；TimeQueue 分桶 | 无 ECS 的长寿样本；解耦口与巨类代价 |
| 08-dwarfcorp | OOP + 组件树 + Act 协程行为树 + Task/PlanService | 组件树查找与序列化代价；时间坑 |
| 09-goblin-camp | OOP ~90% + 7 全局单例 + .dat 预设；Python 桥全注释 | 单例/巨类/空桥反例 |
| 10-project-porcupine | OOP 管理器 + XML 原型 + 家具迷你组件 + Lua/C# 字符串钩子 | “ECS-lite”局部化；字符串函数名运行时失败 |
| 11-porcupine-fork | 同上分叉：JSON 原型 + 反射注册 + 同名覆盖 | JSON 组件零 C# 组合的正面点 |
| 12-mindustry | 编译期 @Component 拼装 + 注解生成 IO/迁移/协议 + OOP 内容对象 + 事件总线 | 编译期组件 vs 运行时 ECS；代码生成样板 |
| 13-widelands | OOP 对象图 + 时间轮命令队列 + GameController + Lua 懒加载 + 生产 DSL | 命令流/时间轮/DSL 编译到本地动作；双线程粗锁教训 |
| 14-space-station-14 | ECS + 定向/广播事件 + YAML 原型 + DI + 预测回滚 | ECS 派最强样本；分发表/预算/代码生成/门禁 |
| 15-ss14-docs | SS14 官方规范文档 | ECS 红线、Method Event 被否、沙箱 |
| 16-veloren | specs ECS 在场 + rtsim 离屏表 + 规则/事件绑定 | 双模式分层；被否“未加载 NPC 常驻 ECS” |
| 17-project-alice | 数据导向 SoA（schema 生成）+ 固定 tick + 命令总线 + FIF/LLVM | 列式数据+单线固定顺序的极致 |
| 18-cataclysm-dda | OOP + 全局单例 + generic_factory + 多态长动作 + 行为 oracle | 数据工厂/延迟继承/三层空间切片/版本缓存 |
| 19-citybound | 纯 Actor（kay）+ 纯函数规划差分行 + 车道值数组 | Actor 派唯一全量样本及其边界 |
| 20-powder-toy | 单线程确定性顺序 CA + 粗格场 + 数据驱动元素表 | 网格派不用 ECS；数据表+钩子 |
| 21-sandspiel | 枚举分派 CPU CA + GPU 流体，WASM 线性内存三数组零拷贝 | 最小内存契约 |
| 22-sands-of-rust | 函数式 map + 规则表 + wasm 壳；块 CA | 极小架构；CPU/GPU 漂移教训 |
| 23-thrive | 纯模拟 ECS + 属性生成时间表 + OOP 领域对象 + Godot 投影 | 生成调度/CommandBuffer/三态模拟；被否节点即对象 |
| 24-alien | GPU 标签联合 + Processor 内核 + Facade 分层 | 无 ECS 的数据并行；扩展为源码级 |
| 25-fantasy-map-generator | 环境全局 + 过程式生成器 + 声明式 45 步管线 + 图层注册表 | 管线数据化；环境全局耦合 |
| 26-worldengine | 离线顺序管线 + World.layers numpy 字典 + 元类 | 接口在而调度不在的反例 |
| 27-neighborly | Python 自研 ECS + 13 系统 + LifeEvent/Trait/Effect 数据 | “把行为变成数据”压系统数；字符串契约坑 |
| 28-cultivation-world-sim | 数据驱动 OOP + 注册表 + 月度相位管线 + run_mutation | 相位管线 + 单一 mutation 入口；LLM 只提案 |
| 29-phos | 过程式规则引擎 + LLM 提示服务 + FastAPI | 与本专题关系弱（无实时内核）；边界对照 |
| 30-worldbox-llm | 无状态 BFF + 单端点 + 规范管道 | 双端契约漂移反例 |
| 31-neomodloader | 插件宿主 + 特征 DAG + 资源覆盖 + Harmony/Roslyn | 扩展层治理；反射无 ABI 教训 |
| 32-worldbox-mcp | 外部控制面：命令注册表 + 纯函数策略 + 会话 | “三原语 + 发现”与可离线测的策略层 |
| 33-zhulu-rebuild | Manager 单例 + Harmony 适配层 + ModifierPipeline + 补丁登记 | 单一数值出口/补丁登记/跨 Mod 契约 |
| 34-worldbox-multiplayer | 闭源 OOP + Harmony AOP + MirrorManager + 信封协议 | 镜像/回环标志/Epoch；不是 ECS/锁步 |
| 35-dfhack | 进程内钩子 + 结构 IDL 反射 + 协作式暂停 + 轮询差分事件 | 外部扩展/暂停点边界 |
| 36-df-structures | XML→XSLT→Perl 元数据编译生成 C++/反射 | 元数据驱动代码生成 |
| 37-procgen-links | 外部资料分类（无代码） | 仅作生成/PCG 参考，不涉架构 |
| w01-gleba-itch | 一次性管线 + 拓扑无关 tile + define + Lua mod | define 宽容补默认的折中 |
| w02-stella-dei-itch | SoA 场 + 双缓冲 + 状态机；无 ECS | 与 05 同源的双钟/量纲教训 |
| w03-keeperrl-wiki | 数据驱动设计文档：文本 DSL + Effect 链 | 数据驱动设计层文档 |
| w04-widelands-site | 确定性并行模拟 + Lua 内容 + Add-on | 13 的百科补充 |
| w05-ss14-docs-site | ECS + 事件 + IoC + 原型（文档站） | 15 的同源站 |
| w06-modloader-wiki | OOP + Asset/Instance 分离 + Listener/Handler 单注入点 | 迷你事件总线与资产-实例分离 |

## A3. 被否/实现决策摘录与重访触发条件速查

| 决策 | 立场 | 最强理由（摘） | 重访触发（摘） |
|---|---|---|---|
| 01-ashfolk 引入 ECS 库重写内核 | 被否 | 重数据是百万格 typed array 而非实体；全量重写破坏种子金值与存档；worker 内事件总线引入顺序不确定 | 模块/反应注册表路线图未完成；若“注册点分散”仍痛则改注册表而非 ECS |
| 02-gaia-maker 逐格 ECS + 个体智能体 | 被否 | 8,192 格同构网格、全量存档、O(N) 宏观模型不匹配；序列化/借用/双写/帧率/存档五风险 | 产品明确要求“单位可选可令且 ≤ 数百”时用“混合方案：物理场 + 可见个体代理池” |
| 06-rim-rs 模拟搬进 Bevy ECS + 中央工作队列 | 被否 | 查询迭代/并行执行器破坏逐 tick 顺序与抽签；中央派工改变“谁先看到目标/被预留挡住”时序；测试须启引擎 | 不再要求逐 tick 对齐，或提供显式排序/固定遍历/分片随机流 + 独立测试层 |
| 16-veloren 未加载 NPC 常驻休眠 ECS 实体 | 被否 | 全图常驻内存/过滤成本不可控；组件无统一序列化路径；卸载即删是地形系统假设 | ECS 有统一组件序列化且离屏 NPC 需精确物理/碰撞；仍优先评估“表+提升” |
| 19-citybound 每车道/每出行 Actor 多线程分片 | 被否 | 单线程、`static mut`、Actor 数随几何细分爆炸、错峰与跨分片时序耦合、`thread_rng` 未收口 | 先移除 `static mut`、显式分片调度、车辆/家庭降级为分块数组、统一 RNG |
| 23-thrive Godot 场景树节点承载玩法模拟 | 被否 | 固定步长、规模（数百到 2,500 实体）、预览/无头复用、更新期结构修改、并行与确定性五处失守 | 若重提须同时满足：固定步可复现、60 FPS 数百实体、预览复用、结构修改安全、存档不依赖节点树 |
| 15-ss14-docs 组件内逻辑 + Method Event | 被否 | 绕过 dirty/预测、input/output 多订阅者语义难保证、事件不可静态检查 | 框架能自动变更通知（源生成属性拦截）且不破坏预测/序列化 |
| 14-space-station-14 定向事件 + 构件型分发表 | 采纳 | 事件按 (CompIdx,EventIdx) 注册、首次对构件型构建并缓存、分发安全迭代 | —（已实现） |
| 12-mindustry 编译期组件拼装 + 版本化 IO | 采纳 | 四类漂移（同步/兼容/分组/遍历）由生成器在构建期暴露 | —（已实现；运行时不可动态增删组件是其边界） |
| 13-widelands 双线程粗锁借用 | 采纳（承认过宽） | 逻辑/渲染并行但世界修改顺序唯一；`kObjects` 过宽自认 | 需重构 UI 遍历世界对象为消息投递时再细化锁 |

## A4. 字数与版本

- 本附录约 2,200 中文字（含锚点表格与代码共约 23,500 字符）；正文 `synthesis/themes/04-architecture-paradigms.md` 约 27,000 中文字（总字符约 12.6 万，节选自检 2026-12-17）。
- 版本：2026-12-17；配套 Agent Note：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-04-architecture-paradigms.md`。
