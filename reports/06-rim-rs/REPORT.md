# 06-rim-rs 深度调研报告：rim-rs

> 说明：本报告只基于只读访问 `repos/06-rim-rs` 的源码与文档。凡带 `[推断]`、`[归纳]`、`[自述]` 的句子为分析判断或项目自述，其余为源码/文档可核对的事实。中文正文，代码、标识符与路径保持原文。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：`rim-rs` — https://github.com/BulletTrain222/rim-rs — `repos/06-rim-rs`
- commit：`b61b88f353b386bc8b4e58e0ab08f15f106a6273`（2026-10-08T17:57:32-07:00，提交信息 “Initial public rim-rs source release”；`git log` 仅 1 个提交，即这是公开初始快照）
- 规模：总计 194 个非 `.git` 文件，其中 173 个 `.rs` 文件、约 77,281 行 Rust（`find . -name '*.rs' | xargs cat | wc -l`）；另有 4 个 crate 的 `Cargo.toml`、根 `Cargo.toml`、4 篇 `docs/*.md`、`README.md`、`config.example.toml`、`Cargo.lock`（约 152 KB）与 `tools/` 下 3 个脚本（`tools/asset-guard/guard.sh`、`tools/git-hooks/pre-commit`、`pre-push`）。
- 按 crate 的代码量：`rimworld_assets` 13 个 `.rs`、2,074 行；`rimworld_defs` 11 个 `.rs`、6,232 行（其中 `typed.rs` 单文件 4,141 行）；`rimworld_sim` 126 个 `.rs`、55,980 行（其中 `sim.rs` 4,258 行、`think.rs` 1,532 行、`health.rs` 1,344 行、`map.rs` 1,354 行、`differential_*`/`real_*` 集成测试 13,940 行）；`rimworld_app` 23 个 `.rs`、12,995 行（`ui/` 下 12 个文件、6,800 余行）。
- 语言与栈：Rust edition 2024，工作区 `resolver = "3"`；依赖 `bevy = "0.19"`（仅 `rimworld_app`）、`roxmltree 0.21`、`serde`/`serde_json`、`thiserror 2`、`toml 1`、`tempfile 3`（见 `Cargo.toml:1-27`）。工作区 lint 禁用 `unsafe_code = "forbid"`（`Cargo.toml:28-32`）；`[profile.dev] opt-level = 1` 且依赖包 `opt-level = 3`，注释说明 “Bevy is slow in pure debug builds”（`Cargo.toml:34-39`）。
- 许可证：MIT OR Apache-2.0（根 `Cargo.toml:13`，`LICENSE-MIT`、`LICENSE-APACHE`），第三方声明见 `THIRD_PARTY_NOTICES.md` 与 `docs/provenance.md`。
- 维护状态与成熟度：`docs/status.md` 与 README 自述为“experimental and incomplete”，能跑一个小型殖民地循环（建造、种植、烹饪、研究、搬运、采矿、狩猎、战斗、存读档），但缺 storyteller、袭击、世界地图、任务、贸易、大多数心情与精神崩溃、大量建筑/物品、DLC/Mod（`README.md:27-55`、`docs/status.md:60-73`）。代码中 `COMPATIBILITY TODO: currently approximate` 标注共 308 处，`DIFFERENTIAL VERIFIED` 仅 6 处，`STATIC VERIFIED` 1 处；`#[test]` 共 414 个。参考版本 RimWorld 1.6.4871 rev591，仅基础游戏（`docs/compatibility.md:5-17`）。整体 `[归纳]` 为“单提交开源、高完成度原型/行为兼容实验”，不是可上线框架。
- 一句话定位：用 Rust 与 Bevy 从零复刻 RimWorld 殖民地模拟逻辑，运行时读取用户自己安装的 RimWorld XML Defs 与纹理，以“行为等价”为目标，模拟层完全脱离引擎且单线程确定性推进。

### 0.1 仓库结构读数（补充核实）

- 工作区只有 4 个成员 crate，且只有 `rimworld_app` 依赖 Bevy：`Cargo.toml:1-8` 列出 `members`；`crates/rimworld_sim/Cargo.toml:9-14` 仅依赖 `rimworld_defs, thiserror, serde, serde_json`，`crates/rimworld_defs/Cargo.toml:9-13` 仅依赖 `roxmltree, thiserror, serde`，`crates/rimworld_app/Cargo.toml:9-14` 才是 `bevy.workspace = true`。`[归纳]` “模拟无引擎依赖”不是口号，而由 Cargo 依赖图强制。
- 模拟 crate 顶层有 51 个 `pub mod`（`crates/rimworld_sim/src/lib.rs:6-57`），含 `path, region, think, job, work, needs, mood, health, combat, ranged, map, native_mapgen, climate, light, reservation, cell_finder, rand, hash, netsort, camera` 等；`lib.rs:59-66` 对外重导出 `Cell/Grid/Map/Pawn/PathGrid/find_path/Sim/Command/TICKS_PER_SECOND` 等核心类型，使前端无需进入内部模块。`sim` 根模块下另以 `mod` 拆分约 40 个 `impl Sim` 子系统（`crates/rimworld_sim/src/sim.rs:37-80`），`sim.rs:85-114` 集中定义时间与行为常量，`sim.rs:138-249` 定义 `Sim`。
- 工程纪律可量化：工作区设 `unsafe_code = "forbid"`、clippy `all = warn`（`Cargo.toml:28-32`）；README 要求提交前 `cargo fmt --all --check` 与 `cargo clippy --workspace --all-targets -- -D warnings`（`README.md:213-219`）；`[profile.dev]` 对依赖包开 `opt-level = 3`（`Cargo.toml:34-39`），说明作者明确遇到“Bevy 调试构型过慢”的问题。
- 验证标注体系（`docs/status.md:9-15`）：`STATIC VERIFIED`（仅按数据/行为描述核对）、`DIFFERENTIAL VERIFIED`（对照原游戏录制逐 tick 对比）、`COMPATIBILITY TODO: currently approximate`（已知近似）。全仓 grep 统计分别为 1、6、308 处；`crates/*/tests/*.rs` 集成测试 24 个文件、13,940 行，`#[test]` 共 414 个（其中大量是 `rimworld_sim` 内置单测与 `ranged`/`mood`/`rand` 的位级固定用例）。
- 维护状态：仓库仅 1 个提交 `b61b88f`（“Initial public rim-rs source release”，2026-10-08），无历史演进；白名单 `.gitignore:1-30` 与 `docs/provenance.md:13-31` 表明这是刻意避免分发任何 RimWorld 资产的研究型仓库；`docs/research.md` 在 README 中被引用（`README.md:269-270`）但未随仓库发布，导致很多 `§N` 结论不可复核。
- 阅读覆盖说明：本报告在初读基础上又逐段精读了 `sim.rs`（tick/思考入口/健康/移动/沾食/预留）、`think.rs`、`work.rs`、`reservation.rs`、`path.rs`、`region.rs`、`map.rs`、`native_mapgen.rs`、`health.rs`、`mood.rs`、`ranged.rs`、`sim/ranged.rs`、`sim/temperature.rs`、`sim/power.rs`、`sim/lighting.rs`、`sim/steady.rs`、`sim/farming.rs`、`sim/save.rs`、`sim/mood.rs`、`plant.rs`、`netsort.rs`、`rand.rs`、`hash.rs`、`main.rs`、`view.rs`、`camera.rs`、`graphics.rs`、`ui/mod.rs`、`ui/designator.rs`、`ui/float_menu.rs` 等 20 余个核心文件；未逐行精读的清单见第 14 章。

## 1. 项目定位与架构总览

- 解决的问题：RimWorld 的模拟规则（工作优先级、思考树、寻路、房间温度、电网、健康等）强耦合在 Unity/C# 中。rim-rs 希望在不复制游戏代码/数据的前提下，用 Rust 独立实现相同规则与 timing，并把数据格式（XML Def）与行为规则分开：XML 是数据规格，行为是手写 Rust。README 声明“not a decompiled copy / not an automated C#→Rust conversion”（`README.md:12-20`），仓库有 `provenance.md` 与白名单 `.gitignore` 防游戏资产入库（`docs/provenance.md:13-31`、`.gitignore:1-30`）。
- 设计目标（`docs/architecture.md:41-61` 的“Key decisions”）：1）XML 优先通用、类型化在后；2）数据驱动行为（walkability、移动成本、pawn 速度来自 Def 的 `passability/pathCost/statBases/MoveSpeed`）；3）模拟内用 `DefId<T>` 紧凑类型索引而非字符串；4）模拟拥有真值，渲染只做插值（权威位置是网格 `Cell`，`visual_position()` 由步进进度推导）；5）UI 发 `Command`，`Sim::tick()` 推进；6）输入设备无关（`CameraIntent`）；7）绝不重分发游戏数据。
- 顶层模块图（依据 `docs/architecture.md:3-30` 与各 crate 源码头部）：

```
RimWorld 安装（用户提供，只读：Version.txt、Data/Core/Defs/**/*.xml、Unity 资源）
   │
   ▼
rimworld_assets ── 定位/校验安装、config.toml、版本、ContentPack、读取 Unity 纹理（内存中解码）
   │  PackSource{package_id, defs_dir}
   ▼
rimworld_defs ─── XML→MayRequire 过滤→Name/ParentName/Abstract/Inherit 继承→DefDatabase
   │            → 类型化 GameDefs（TerrainDef/ThingDef/PawnKindDef/ThinkTreeDef/WorkType/Health…）
   │  Arc<GameDefs>
   ▼
rimworld_sim ─── Map(terrain/buildings/items/structures/plants/zones…)、PathGrid、Regions、Pawns、
   │            ThinkTree 解释器、Job+JobDriver、WorkSettings/WorkGiver、Needs、Health、Combat、
   │            Temperature、Light、Power、Save；纯 Rust、无 Bevy
   │  Sim（对外只读；通过 Command + tick() 变更）
   ▼
rimworld_app ─── Bevy：渲染、相机、输入、选择、界面、脚本化回放（--play）、存档快捷键
```

- 目录职责（依据各 crate `src/` 文件清单）：

| 目录 | 职责 |
|---|---|
| `crates/rimworld_assets/src/{config,install,version,unity/*}.rs` | 安装路径解析（CLI > `RIMWORLD_PATH` > `config.toml` > 默认 Steam 路径）、`Version.txt` 解析、`ContentPack` 发现；`unity/` 下自写 Unity SerializedFile/Texture2D/BCn 解码（`library.rs`、`reader.rs`、`resources.rs`、`serialized.rs`、`texture.rs`、`bcn.rs`） |
| `crates/rimworld_defs/src/{xml,inherit,loader,database,typed,think,health,values,keyed}.rs` | XML 解析与 `MayRequire`；Def 继承合并；加载管线；通用 `DefDatabase`；`GameDefs` 及类型化表；`ThinkTreeDef` 解析；健康相关 Def；数值解析；Keyed UI 字符串 |
| `crates/rimworld_sim/src/*.rs`（顶层 50 个模块）与 `src/sim/*.rs`（约 50 个 `Sim` 子模块） | `sim.rs` 为根：tick 循环、每条 `JobKind` 驱动、思考入口、存档；顶层模块承载各算法/工作系统（`path`、`region`、`think`、`work`、`job`、`needs`、`mood`、`health`、`combat`、`ranged`、`map`、`native_mapgen`、`food`、`rest`、`reservation`、`haul`、`construct`、`cook`、`farm`、`mine`、`research`、`storage`、`reservation`、`cell_finder`、`hash`、`rand`、`light`、`climate`、`camera`、`stats`、`plant`、`roof`、`reservation` 等） |
| `crates/rimworld_app/src/{main,boot,view,graphics,camera,interact,designate,script,autotest,showcase,thing_graphics}.rs` 与 `ui/*.rs` | `main.rs` 装配 Bevy App 与 Schedule；`boot.rs` 在开窗前加载安装/Defs/建图/生成殖民者；`view.rs`/`graphics.rs` 为地图与物种渲染；`ui/` 为自绘即时式 UI（`UiFrame`+`Painter`）、选择、命令、建筑师、工作/日程页 |

- 依赖方向：`rimworld_app → rimworld_sim → rimworld_defs → (无)`；`rimworld_app → rimworld_assets`；`rimworld_sim` dev 依赖 `rimworld_assets`（真实安装测试用）。`rimworld_sim` 的 `Cargo.toml` 只依赖 `rimworld_defs, thiserror, serde, serde_json`，没有 Bevy（`crates/rimworld_sim/Cargo.toml:9-14`）。`rimworld_defs` 依赖 `roxmltree, thiserror, serde`（`crates/rimworld_defs/Cargo.toml:9-13`）。边界清晰，`[推断]` 这是全项目最值得借鉴的工程决策。
- 边界的三条实证（源码核对）：
  1. `rimworld_sim` 的公开接口面向“状态+命令”，而非暴露全部内部结构：`Sim::apply(Command)`（`sim.rs:654`）、`Sim::tick/advance`（`sim.rs:729`、`3725`）、`Sim::save/load`（`sim/save.rs:154`、`199`）、`Sim::plan_path`（`sim.rs:602`）；前端不直接 new `Pawn` 或改 `Job`，而是通过 `designate_*`/`zone_add`/`place_blueprint_rotated` 等显式 `Sim` 方法（如 `ui/designator.rs:666-712`）。
  2. `rimworld_defs` 与 `rimworld_sim` 之间只传 `Arc<GameDefs>`：`Sim { defs: Arc<GameDefs>, ... }`（`sim.rs:139`），`boot.rs` 在开窗前完成加载并把 `Sim` 交给 Bevy（`main.rs:106-125`）；`Sim::load` 同样接收 `Arc<GameDefs>` 并校验 `defs_fingerprint`（`sim/save.rs:199-206`）。
  3. 数据加载顺序被刻意固定：`loader.rs:45-80` 对每个 pack 递归收集 XML 后 `files.sort()`，再按序 `add_document`；`DefTable` 按插入序保存 `defs: Vec<Def>`、`index: HashMap<String, usize>`（`database.rs:19-38`），因为后续 `GameDefs` 的类型化表下标（`DefId`）与 `work_types`/`givers_by_priority` 的顺序都依赖它。
- 前端装配与启动细节：`boot.rs:189` 起 `boot(args)` 依次 `AppConfig::load`、`resolve_install`、读取 `install.content_packs()` 构造 `PackSource`、`load_packs`、建图与 `Sim::with_seed`、生成殖民者并 `spawn_starting_food`/`spawn_starting_weapons`、`--colony`/`--showcase` 预置场景；`main.rs:106-152` 把 `SimState(boot.sim)`、`Time::<Fixed>`、`GameTextures`、选区、`SimSpeed` 等插入 Bevy App 并注册 8 个插件。`readme` 的 `--check` 路径在 `main.rs:47-49` 直接 return，不打开窗口，是 CI/环境自检入口。
- 顶层模块图（再补一处）：`rimworld_assets` 的 `unity/` 子模块（`lib.rs`、`reader.rs`、`serialized.rs`、`texture.rs`、`bcn.rs`、`resources.rs`）在内存中解析用户安装的 Unity 资源并返回 `TextureLibrary`（`boot.rs:183` 把它放入 `graphics::GameTextures` 资源），不落盘，符合 `docs/provenance.md:13-31`。
- `[归纳]` 这个架构的“代价”是：`Sim` 承担了绝大多数状态，`rimworld_sim` 内部模块之间靠 `Sim` 方法互相调用而非清晰接口；好处是单线程确定性、可直接 headless 测试、可把前端替换成任意框架。对于自研项目，关键借鉴是“边界”和“数据流方向”，而不是照抄 `Sim` 的体量。
- 入口文件与一次典型运行的数据流：`rimworld_app/src/main.rs:32-41` 解析 `Args`→`boot::boot(&args)`（`boot.rs:189-` 解析配置、`resolve_install`、`load_packs`、`generate_test_map`/`native_mapgen`、`Sim::with_seed`、生成殖民者与起始食物/武器）→ 若 `--check` 则直接退出（`main.rs:47-49`）→ 否则建立 Bevy `App`，插入 `SimState(boot.sim)` 等资源，注册 `ViewPlugin/GraphicsPlugin/CameraPlugin/InteractPlugin/DesignatePlugin/UiPlugin/AutoTestPlugin/ScriptPlugin`，在 `FixedUpdate` 注册 `tick_sim`（`main.rs:106-152`）。每帧 `Update` 中相机输入→UI→设计器→选择→交互顺序运行；`FixedUpdate` 以 60 Hz 每次按 `SimSpeed.ticks_per_step` 调 `sim.0.tick()` 若干次（`rimworld_app/src/main.rs:235-241`）。

### 1.1 全模块覆盖表（每个顶层模块一行）

> “精读”列：全文=用 Read/分段读过全部主体代码；头部=读过文件头与符号/关键函数；检索=按需 grep 定位。未逐行精读的模块在 §14 说明原因。

**Crate 级**

| 模块/crate | 职责 | 精读 | 核心机制（锚点） | 可借鉴点 |
|---|---|---|---|---|
| `rimworld_assets` | 定位/校验安装、版本、ContentPack、Unity 资源/纹理内存解码 | 头部 | `resolve_install`（lib.rs:14-22）、`GameVersion`/`SUPPORTED_VERSIONS`、`unity/` 的 `TextureLibrary`（boot.rs:183） | 内容资产“只读自用户安装、不落盘”的 provenance 边界 |
| `rimworld_defs` | XML 加载、MayRequire、继承、DefDatabase、类型化 GameDefs | 全文/头部 | 见 §9；`xml.rs:100-171`、`inherit.rs:39-87`、`loader.rs:45-80`、`typed.rs:3362-3391` | 通用 XML 树先继承再类型化视图；`DefId<T>` 索引句柄 |
| `rimworld_sim` | 无引擎确定性模拟（地图/实体/AI/环境/战斗/存档） | 全文（核心 20+ 文件） | `Sim::tick`（sim.rs:729-882）、`think`（think.rs:222）、`find_path`（path.rs:332）、`Regions`（region.rs:152） | 单线程确定性核心 + 命令/只读边界 |
| `rimworld_app` | Bevy 渲染、相机、输入、UI、脚本化回放 | 全文（main/view/camera/ui.mod/ui.designator/ui.float_menu 等） | `Time::<Fixed>::from_hz(60)`（main.rs:113）、`UiSet`（ui/mod.rs:633-711）、`CameraIntent`（camera.rs:38-62） | 引擎层只读模拟、SystemSet 管线、设备无关输入、脚本化 UI 测试 |

**rimworld_defs 顶层模块**

| 模块 | 职责 | 精读 | 核心机制/锚点 | 可借鉴点 |
|---|---|---|---|---|
| `xml.rs` | 自有 XML 树、`MayRequire`/`MayRequireAnyOf` 过滤 | 头部 | `ActivePackages::allows`（98-139）、`parse_document`（141-171） | 内容包条件加载 |
| `inherit.rs` | `Name/ParentName/Abstract/Inherit` 继承合并 | 全文 | `merge_into`（33-73）、`resolve_all`（76-100+）、同包优先查找 | 类 RimWorld 的 XML 继承算法 |
| `loader.rs` | 收集/排序/解析 XML → 建库 | 全文 | `load_packs`（36-80）、`collect_xml_files`（92-115） | 加载顺序稳定即模拟稳定 |
| `database.rs` | `Def`、`DefTable`、`DefDatabase`（按类型+defName） | 全文 | `insert` 覆盖同名（36-52）、`iter` 保序 | 保序 + 名称索引双结构 |
| `typed.rs` | 4,141 行类型化 Def 视图与引用校验 | 头部/检索 | `DefId<T>`（18-60）、`GameDefs`（3362-3391）、`from_database`（3396+） | 类型化视图容忍缺失字段 |
| `think.rs` | `ThinkTreeDef`/`ThinkNodeSpec` 解析与 save_key | 全文 | `from_xml`（27-43）、`assign_keys`（44-50）、`insert_tag/priority` | 行为树数据化 |
| `health.rs` | BodyDef/BodyPartDef/HediffDef/DamageDef/PawnCapacityDef | 检索/头部 | 部件树的 `parent/coverage/depth/groups` 等字段供 `health.rs` 使用 | 数据驱动健康模型 |
| `values.rs` / `keyed.rs` | 数值/范围解析、Keyed UI 字符串 | 头部 | `parse_float_range`（values.rs）、`KeyedStrings::load`（main.rs:74-82） | 数据解析与本地化分离 |

**rimworld_sim 顶层模块（算法/系统库）**

| 模块 | 职责 | 精读 | 核心机制/锚点 | 可借鉴点 |
|---|---|---|---|---|
| `lib.rs` | crate 门面与重导出 | 全文 | 51 个 `pub mod`（6-57）、重导出（59-66） | 清晰模块边界 |
| `sim.rs` | 根 `Sim`、tick、各 Job driver 分派、思考入口、健康/移动/进食/搬运驱动 | 分段（主体全读） | `tick`（729-882）、`think_for`（3475-3723）、`tick_job`（3860-4123）、`tick_movement`（4124-4258） | 固定顺序 tick 管线 |
| `think.rs` | ThinkTree 解释器、条件、优先级、giver、食物/休息/安全温度/工作 | 全文 | `eval_inner`（279-575）、`condition`（667-701）、`work_giver_for`（832-1014） | 行为树 + 数据 giver 分发 |
| `work.rs` | 工作优先级、giver 列表、扫描器契约、`try_issue_job` | 全文 | `WorkSettings`（40-115）、`giver_lists`（129-173）、`try_issue_job`（534-656） | 优先级排序 + 预留式调度 |
| `job.rs` | `Job`、`JobKind`、阶段枚举、`JobDefs`、`think_idle` | 全文 | JobKind（57-282）、各 Stage（284-470+） | 每 driver 一状态机 |
| `reservation.rs` | `ReservationManager`、`DestinationManager` | 全文 | `can_reserve`（84-124）、`reserve`（170-203）、`DestinationManager`（264-330） | 声明式互斥/站位 |
| `path.rs` | `PathGrid`、`MoveCosts`、4 叉堆 A*、Touch 搜索 | 全文 | `search`（332-420+）、`Frontier`（214-266） | 可复刻的确定性 A* |
| `region.rs` | 12×12 region、link、room、connected component、BFS | 全文 | `build`（152-179）、`assign_rooms`（181-199）、`generate`（243-310）、`traverse`（442-475） | 粗粒度空间索引/房间推导 |
| `map.rs` | `Map` 状态容器、地形/建筑/物品/建筑/植物/屋顶/设计ation | 全文 | `Map`（334-430）、`build_path_grid`（1278-1341） | 保序 Vec + 稠密 Grid |
| `pawn.rs` | `Pawn`、`Carried`、`Step`、`visual_position` | 全文 | 字段（56-165）、插值（171-184） | 权威格坐标 + 渲染插值 |
| `grid.rs` | `Cell`、`GridSize`、`Grid<T>` | 全文 | 行主序索引（76-120）、`Index` | SoA 网格存储 |
| `hash.rs` | `hash_combine_int`/`hash_offset`/hash interval | 全文 | 8-40 | 实体错峰分频 |
| `rand.rs` | MurmurHash 计数器 RNG、`Reservoir` | 全文 | 11-25、30-186、197-232 | 确定性、抽签次数敏感 RNG |
| `netsort.rs` | .NET 内省排序复刻 | 全文 | `sort`（14-27）、partition/heapsort | 平局顺序可复现 |
| `camera.rs` | 相机缩放分档与 `update_rate` | 全文 | `CameraView`（52-108） | 视野 LOD 分频 |
| `climate.rs` | 季节/日照/时区室外温度 | 全文 | `chapter` 公式（16-78） | 宏观气候解析式 |
| `light.rs` | 灯光 Dijkstra 泛洪与 GlowGrid | 全文 | `flood`（52-137）、`light_grid`（139+） | 事件驱动脏重算 |
| `native_mapgen.rs` | 原游戏地图生成切片（海拔/岩/矿/地形/屋顶） | 全文 | `generate`（344-441）、`elevation_module`（247-274）、`terrain_step`（675-749） | 种子子流 + 噪声管线 |
| `mapgen.rs` | 早期测试地图（value noise） | 全文 | `generate_test_map`（76-116） | 最小可玩启动图 |
| `plant.rs` | 植物结构、长 tick、生长因子、太阳光 `sun_glow` | 全文 | `tick_long`（180-208）、`sun_glow`（294+） | 数据驱动生长模型 |
| `needs.rs` | 食物/休息/娱乐需求与分类 | 全文 | `Needs`（160+）、阈值（11-30） | 需求驱动的 AI 权重 |
| `mood.rs` | 想法、记忆、情境想法、精神崩溃 | 全文 | `MoodState`（121-156）、`total_mood_offset`（319-349）、`MentalBreaker`（554-653） | 加权分组/衰减/MTB |
| `health.rs` | Hediff、部位效率、能力、伤害、温度伤、包扎、护甲 | 全文 | `apply_damage`（773-922）、`capacity`（571-593）、`health_interval`（1189-1344） | 部位树 + 能力聚合 + 状态键 |
| `combat.rs` | 近战动词、伤害/冷却/闪避公式 | 全文 | `melee_verbs`（26-50）、`dodge_chance`（167+） | 数据驱动武器动词 |
| `ranged.rs` | 射击报告、掩体、射界、弹道公式 | 全文 | `hit_report`（409-444）、`decide_shot`（531-565） | 可单测的纯公式模块 |
| `stats.rs` | Stat 求值顺序、技能/经验/热情 | 头部 | `Skills`（16-160）、`pawn_stat` | 数据/技能/装备合成属性 |
| `storage.rs` | 储藏区优先级与过滤 | 头部 | `Storage`/`StoragePriority`/zone cells | 库存规则集中 |
| `food.rs` | 食物选择、进食规则、曲线求值 | 头部/检索 | `best_food_source`、`unit_nutrition`、`evaluate_curve` | 营养/偏好模型 |
| `rest.rs` | 时间表、床选择、地面睡点 | 头部/检索 | `find_bed_for`、`assignment_for`、`rest_effectiveness` | 日程驱动决策 |
| `recreation.rs` | 娱乐需求与 Joy giver | 检索/头部 | `get_joy_priority`、`JoyFacts`、`get_joy` | 需求-活动匹配 |
| `cell_finder.rs` | 随机近邻格/游荡/进食站位 | 头部 | `random_wander_dest_for`、`IngestionSpotOrder` | 区域随机采样 |
| `geom.rs` | Footprint、床位槽、邻接 | 头部 | `Footprint`、`sleeping_slots/adjacent_8_way` | 多格建筑几何 |
| `reservation.rs` 已列 | — | — | — | — |
| `construct.rs` | 蓝图/框架成本、在途资源、建造 giver | 头部 | `EnrouteManager`（45-90）、`DeliverResources/FinishFrames` | 交付协调 |
| `haul.rs` | 储物查询、搬运 job、`HaulGeneral` | 头部 | `Storable`、`max_carry`、`MIN_HAUL_TICKS` | 容量/堆叠约束 |
| `clean.rs` | `CleanFilth` giver、径向模式 | 头部 | `radial_pattern`、600 tick 污物 | 复用径向模式 |
| `cook.rs` / `bills.rs` | 账单 giver 与配方需求 | 头部 | `BillStacks`、`RECHECK_FAILED_BILL_TICKS` | 配方/库存协同 |
| `farm.rs` | 收获/播种/砍伐 giver | 头部 | `HARVEST_QUEUE_CELLS=40`、`HARVEST_QUEUE_WORK=2400` | 批量化工作目标 |
| `mine.rs` / `deconstruct.rs` / `floorwork.rs` / `roof.rs` / `flick.rs` / `refuel.rs` / `repair.rs` / `research.rs` / `rescue.rs` / `tend.rs` | 各工作 giver + 部分驱动辅助 | 头部/检索 | 各自 `impl WorkGiver`，见 §4.4 列表 | 新工作按同一 trait 扩展 |
| `hunt.rs` | 狩猎站位/逃跑/猎手反应 | 头部 | `CastPositionFinder`、`GetFleeDestAnimal` | 行为与战斗衔接 |
| `scenario.rs` | ScenarioDef 起始物品/武器摆放 | 全文 | `starting_things`、`spawn_starting_food`（11-150） | 剧本数据化 |
| `sha256.rs` | 测试用 SHA-256 指纹 | 头部 | 与 `research` 指纹对比 | 生成网格可复现校验 |
| `noise.rs` / `noise_vectors.rs` | Perlin 等相干噪声与 256 梯度向量 | 头部 | `Perlin/Displace/ScaleBias/RotateY/StretchX/Times` | 与原游戏同源噪声 |
| `bills.rs` 等已列 | — | — | — | — |

**rimworld_sim/src/sim/* 子系统模块**

| 模块 | 职责 | 精读 | 核心机制/锚点 | 可借鉴点 |
|---|---|---|---|---|
| `sim/temperature.rs` | 房间温度均衡、门/热源推热 | 全文 | `tick_room_temperatures`（294-330）、`push_heat`（106-133）、`wall_equalization`（333-350） | 房间级热模型 |
| `sim/lighting.rs` | 燃料消耗、光照刷新、热源 | 全文 | `tick_fuel`（19-46）、`refresh_light`（88-115）、`tick_heat_pushers`（121-158） | 脏标记重算 |
| `sim/power.rs` | 电网、电池、开关、温控、故障、修复 | 分段 | `power_net_tick`（577-636）、`change_stored_energy`（638-734）、`tick_temp_control`（759+） | 网络级能量结算 |
| `sim/steady.rs` | 风化/腐蚀/污物消失抽检 | 全文 | `tick_steady_effects`（35-55）、`deterioration_rate`（122-158） | 抽样遍历降低每 tick 成本 |
| `sim/rot.rs` | 腐坏与腐烂日伤害 | 全文 | `rot_rate_at_temperature`（11-20）、`tick_rot`（29-80） | 温度→速率分段 |
| `sim/save.rs` | 存档/读档/指纹 | 全文 | `SAVE_VERSION`（28）、`fingerprint`（93-124）、`save/load`（154-253） | 权威状态+派生重建 |
| `sim/mood.rs` | 情境想法、心情间隔、记忆事件、精神崩溃执行 | 分段 | `mood_need_interval`（280-335）、`mind_state_interval`（336-400） | 用 `with_mood` 暂取结构解借用 |
| `sim/combat.rs` | 近战 job 驱动、挥砍/闪避/冷却 | 全文 | `melee_interval`（59-140）、`melee_swing_with`（148-239） | 影响抽签次数的细节 |
| `sim/ranged.rs` | 征召/射击 job、姿态、弹道、命中 | 分段 | `stance_tick`（505-548）、`try_cast_shot`（630-759）、`impact`（1013+） | 状态机 + 弹道 |
| `sim/farming.rs` | 播种/收获驱动、植物长 tick、野生再生 | 分段 | `tick_plants`（389-460）、`tick_wild_plants`（494-560）、`outdoor_glow`（62-70） | 日照/温度/肥力耦合 |
| `sim/designators.rs` | 命令设计器与蓝图放置规则 | 头部/检索 | `OrderDesignator`（28-39）、`can_designate_cell`（45+）、`designate_cells`（292+） | 校验与执行分离 |
| `sim/zones.rs` / `sim/orders.rs` | 区域创建/删除；浮菜单工作命令 | 头部 | `zone_add/zone_delete_cells`、`take_work_order` | UI 意图→模拟命令 |
| `sim/work_settings.rs` | Work 页读写设置 | 头部 | `WorkSettings` 桥接 | 数据→UI |
| `sim/construction.rs` / `sim/cooking.rs` / `sim/deconstructing.rs` / `sim/flooring.rs` / `sim/mining.rs` / `sim/roofing.rs` / `sim/refueling.rs` / `sim/rescuing.rs` / `sim/researching.rs` / `sim/tending.rs` / `sim/farming.rs` | 各 `JobDriver_*` 的具体 tick 与到达处理 | 头部/函数清单 | `tick_construct/tick_do_bill/tick_mine/tick_research…` 在 `tick_job` 中被依次询问（sim.rs:3864-3889） | 一个 driver 一文件 |
| `sim/hunting.rs` / `sim/predation.rs` / `sim/wildlife.rs` / `sim/corpses.rs` / `sim/butchering.rs` / `sim/crawling.rs` / `sim/collapse.rs` / `sim/apparel.rs` / `sim/filth.rs` / `sim/joy.rs` / `sim/placing.rs` | 狩猎/捕食/野生动物/尸体/屠宰/爬行/坍塌/服装/污物/娱乐/放置 | 头部/检索 | 各自挂在 `tick` 或 `tick_job` 分支（sim.rs:860-881、3911-3920） | 生态与尸体生命周期 |

**rimworld_app 顶层模块**

| 模块 | 职责 | 精读 | 核心机制/锚点 | 可借鉴点 |
|---|---|---|---|---|
| `main.rs` | 启动、App 装配、固定步 tick、倍速、快速存读档 | 全文 | `main`（27-153）、`SimSpeed`（155-171）、`tick_sim`（224-230） | 最薄的引擎外壳 |
| `boot.rs` | 开窗前加载/建图/生成殖民者/场景参数 | 全文 | `boot`（220+）、`Args`（19-97） | 环境自检 `--check` |
| `view.rs` | 地图图块、坐标换算、pawn 同步、相机→update_rate | 全文 | `sync_pawns`（158-165）、`update_rates_from_camera`（167-195） | 只读前端 + 插值 |
| `camera.rs` | 相机意图/点击资源与系统 | 全文 | `CameraIntent`（39-48）、`CameraInputSet`（82-100） | 输入意图解耦 |
| `graphics.rs` | 纹理精灵、地形网格、pawn/物品精灵同步 | 分段 | `sync_item_sprites`（316）、`spawn_textured_terrain`（499）、`sync_pawn_views`（806）、`update_pawn_sprites`（941） | 版本号驱动重建 |
| `designate.rs` | 设计器快捷键与区域/建筑/植物绘制 | 头部 | 调 `sim.zone_add/place_blueprint_rotated` 等 | 原型级 UI 状态 |
| `ui/mod.rs` | 自绘 UI 框架（UiFrame/Painter/UiSet） | 分段 | `UiSet`（632-636）、`UiPlugin`（664-711） | 即时式 UI 批绘制 |
| `ui/designator.rs` / `ui/float_menu.rs` / `ui/select.rs` | 设计器输入、浮菜单、框选 | 分段 | `designator_input`（736+）、`perform`（163+）、`SelectSet`（496-520） | UI→Sim 调用链 |
| `ui/architect.rs` / `gizmo.rs` / `inspect.rs` / `work_tab.rs` / `schedule_tab.rs` / `tabs.rs` / `colonist_bar.rs` | 建造菜单、命令按钮、检视、工作/日程页、主标签、殖民者条 | 头部/检索 | 各自注册到 `UiSet::Widgets` 的 `.chain()`（ui/mod.rs:686-702） | 同帧点击优先级 |
| `interact.rs` / `script.rs` / `autotest.rs` / `showcase.rs` / `thing_graphics.rs` / `ui/lang.rs` | 调试快捷键、脚本回放、合成输入、展示场景、图形查找、语言 | 头部/检索 | `InteractSet`（32-62）、`play` 解析（script.rs:1-60）、`AutoTestPlugin`（autotest.rs:38-48） | 无人值守验收 |

## 2. 核心模拟循环与时间调度

- 时间常量（`crates/rimworld_sim/src/sim.rs:88-113`）：`TICKS_PER_SECOND = 60`、`TICKS_PER_HOUR = 2_500`、`TICKS_PER_DAY = 60_000`、`START_HOUR = 6`（注释 `COMPATIBILITY TODO: currently approximate`：开局时刻取决于剧本，这里假定 06:00）；`BODY_HEAT_INTERVAL = 250`、`PATH_START_LATENCY_TICKS = 2`、`PATH_RECHECK_INTERVAL_TICKS = 30`、`JOB_OVERRIDE_CHECK_TICKS = 211`、`MAX_FOOD_RESERVERS = 10` 等。
- 固定步长与倍速：模拟以 60 ticks/模拟秒运行（`docs/architecture.md:57-60`、`sim.rs:3-6`）。Bevy 侧用 `Time::<Fixed>::from_hz(TICKS_PER_SECOND)`（`rimworld_app/src/main.rs:116`），`tick_sim` 依据 `SimSpeed { paused, ticks_per_step }` 在一个固定步内调用 `tick()` 1、3、6 或 15 次（`main.rs:155-172`、`224-230`）；快捷键 Space 暂停、1-4 设速度（`main.rs:173-189`）。`[归纳]` 超频倍速是“同一逻辑步长内多跑 tick”，不改变单 tick 语义，从而保持确定性；`advance(ticks)` 只是循环调用 `tick()`（`sim.rs:3725-3729`）。
- 命令入口：UI 不直接改模拟状态，只发 `Command::MoveTo { pawn, target }`（`sim.rs:115-118`）；`Sim::apply` 校验 pawn、用 `order_destination` 找一个未被他人占用且可走的落点（集合移动时分散站位），再 `plan_path` 校验可达，丢弃手持物、以 `forced: true` 强制开始 `JobKind::Goto`（`sim.rs:654-682`）。这是本项目唯一的外部命令枚举，`[推断]` 若自研需要扩展设计器/建造/发配命令，应沿用“命令→校验→计划→强制工作”的路径。
- `Sim::tick()` 的完整顺序（`sim.rs:729-882`）：
  1. `tick += 1`；按 `sky_glow_override` 或 `outdoor_glow()` 更新 `map.sky_glow`；`refresh_outdoor_temperature()`（有气候时每 60 tick 重算一次，`sim.rs:687-702`）。
  2. `resolve_queued_roofs()`、`collapse_marked_roofs()`、`tick_room_temperatures()`（每 120 tick 的 `(T-1)%120==7`，`sim/temperature.rs:294-330`）。
  3. 逐 pawn 循环（`for i in 0..self.pawns.len()`）：
     - 死亡跳过；若 `is_hash_interval_tick(t, id_number, 250)` 执行 `push_body_heat`（`sim.rs:744-746`、`1016-1030`）；
     - 被搬运的 pawn 只走 `interval_part`；
     - `refresh_move_costs(i)`：按 `MoveSpeed × 移动能力因子 × 光照曲线 × 0.6(背人)` 或爬行速度更新 `MoveCosts`（`sim.rs:1333-1353`）；
     - 近战 `melee_tick`、捕食 `predator_tick`、姿态 `stance_tick`（预热/冷却）；若 `stance.is_some()` 处于忙碌则不驱动 job；
     - 否则调用 `tick_job(...)` 返回 `JobEvent`（无 job/移动/到达/失败等）；`path_failed` 转为 `Failed`；`entered_cell` 触发 `pawn_entered_cell`；
     - 按 `JobEvent` 分发到约 40 个处理函数（到达食物、到达咀嚼点、开始建造、播种、救援、喂食、护理、采矿、拆建、研究、账单取料/交付/工作、狩猎、研究、Joy、Flick、Fix、Refuel、Harvest 等，`sim.rs:787-841`）；
     - `handle_door_contact`（开门/关门请求）、`sync_carried_pawn`、`verb_tick`（武器连发）；
     - 若 pawn 躺着但醒着、不在移动且当前 job 非强制，并且 `is_hash_interval_tick(t, id_number, 211)` 则 `check_for_job_override(i)`（`sim.rs:846-856`）；
     - `interval_part(i)`（见下）。
  4. 循环后的地图级系统（`sim.rs:860-881`，顺序固定）：`tick_projectiles`→`tick_doors`→`tick_fuel`→`tick_power_comps`→`tick_heat_pushers`→`tick_temp_control`→`tick_door_temperatures`→`tick_rot`→`tick_plants`→`tick_wild_plants`→`process_exits`→`wild_animal_spawner_tick`→`tick_power_nets`→`tick_resource_counter`→`tick_breakdowns`→`tick_steady_effects`→`sync_corpses`→`update_power_nets`→`refresh_light`。注释指明电网与光照网格在 tick 之后更新，对应原游戏 `MapUpdate` 中的 `UpdatePowerNetsAndConnections_First` 与 `GlowGridUpdate_First`（`sim.rs:877-881`）。
- 每条 pawn 的“间隔逻辑”与相机分频（`sim.rs:1356-1460`、`rimworld_sim/src/camera.rs:16-108`）：`interval_part` 令 `tick_delta += 1`，当 `tick_delta >= rate` 或 `is_tick_interval(t, hash_offset(id_number), rate)` 时执行 `tick_interval(i, delta)`。`rate` 取自 `pawn.update_rate`，范围 1–15，由前端相机决定：视野内 `ZoomRange + 1`（Closest=0→1、Close→2、Middle→3、Far→4、Furthest→5），视野外 15；动物固定 15（`rimworld_sim/src/camera.rs:94-107`、`sim.rs:593-596`）。`tick_interval` 的顺序（`sim.rs:1370-1460`）：技能（200 tick hash 间隔）→ `clean_interval→haul_interval→goto_build_interval/build_interval→sow→roof→mine→deconstruct→affect_floor→smooth_wall→harvest→research→joy→do_bill→attack_static→melee` → Wait job 到期检查 → `health_interval`（死亡则返回）→ `mind_state_interval` → 若 `job.is_none()` 且未被搬运则 `find_and_start_job(i)` → 倒地爬行失效检查 → 需求（`NEED_INTERVAL_TICKS = 150`，hash 对齐；`mood_need_interval`→`needs.interval`→`joy_need_interval`→`malnutrition_interval`；体力耗尽且醒着则 `start_involuntary_sleep`）。
- “无 job 就思考”的主入口 `find_and_start_job`（`sim.rs:1516-1546`）：倒地者走 `downed_job`；否则 `think_for(i, hour)` 得 `Thought`（job、debug trail、target queue、bill queue），做食物预留 `reserve_food`，写入 `think_trail/target_queue/target_queue_b/count_queue`，再 `start_job`；失败则清空 job。`end_job`（`sim.rs:1488-1513`）在成功结束非姿态/非玩家 Goto 且静止时，会先起一个 1 tick 的 `Wait` 以“保持姿态到下一个间隔”，否则立刻重新思考。
- 事件/延迟机制：没有中央事件总线；使用 `JobEvent` 枚举作为 job driver 与 `Sim` 的返回值（`sim.rs:3743-3801`）、`pending_exits: Vec<PawnId>`、`roof_collapse: Vec<Cell>`、`queued_roof_rooms: Vec<u64>`、`PowerGrid.pending: Vec<PowerAction>` 这类“队列+下一 tick 处理”结构，以及 `think_data: BTreeMap<i32,i64>` 保存每 pawn 的 ChancePerHour 上次触发 tick（`sim.rs:205-215`、`think.rs:358-392`）。
- 随机数（`rand.rs`）：`Rand` 是计数器式 MurmurHash3 风格 32 位混合（`murmur_hash`，`rand.rs:11-25`），状态 `(seed: u32, iterations: u32)` 加 `stack` 支持 `push_state/pop_state/push_state_seeded`（`rand.rs:29-83`）；测试固定了 6 组种子与位级输出（`rand.rs:233-262`）。方法 `value/int/range/range_inclusive/range_f32/chance/shuffle/mtb_event_occurs` 均复刻“不抽签的分支也不消耗随机数”的抽签次数（`rand.rs:85-186`）；`Reservoir<T>` 实现按权重懒序列选择（`rand.rs:197-232`）。`[归纳]` 这是为“逐 tick 行为对齐”而不是一般游戏随机性服务的：所有可能影响顺序与抽签次数的代码都刻意按原游戏方式写。另有 `netsort.rs:1-14` 完整复刻 .NET `List<T>.Sort` 的内省排序（三数取中快排、≤16 插入排序、深度耗尽转堆排序），只为让“相等元素的任意但固定顺序”与游戏一致；`rand.rs` 的 `shuffle` 是降序 Fisher-Yates（`rand.rs:145-153`），抽签次数 `n-1`。

### 2.1 关键时间与调度常量表（源码核对）

| 常量/参数 | 值 | 含义 | 锚点 |
|---|---|---|---|
| `TICKS_PER_SECOND` | 60 | 模拟基准频率（1×） | `sim.rs:88` |
| `TICKS_PER_HOUR` / `TICKS_PER_DAY` | 2,500 / 60,000 | 游戏时制换算 | `sim.rs:89-90` |
| `START_HOUR` | 6 | tick 0 对应 06:00（approx） | `sim.rs:91-95` |
| `OFFSCREEN_UPDATE_RATE` | 15 | 视野外/动物逻辑步长（ticks） | `rimworld_sim/src/camera.rs:16` |
| 相机缩放 `SIZE_RANGE_MIN/MAX` | 11 / 60 | `root_size` 半可见高度，起始 24 | `rimworld_sim/src/camera.rs:13-14` |
| `NEED_INTERVAL_TICKS` | 150 | 需求/心情/营养不良间隔（hash 对齐） | `needs.rs:12` |
| `BODY_HEAT_INTERVAL` | 250 | 身体散热 hash 间隔 | `sim.rs:96` |
| `PATH_START_LATENCY_TICKS` | 2 | 起步寻路延迟 | `sim.rs:99` |
| `PATH_RECHECK_INTERVAL_TICKS` | 30 | 路径未就绪重查间隔 | `sim.rs:101` |
| `JOB_OVERRIDE_CHECK_TICKS` | 211 | 躺卧清醒时重想 job 的 hash 间隔 | `sim.rs:103` |
| `MAX_FOOD_RESERVERS` | 10 | 同一食物堆最多预留人数 | `sim.rs:109` |
| 技能 hash 间隔 | 200 | `SkillsTickInterval` | `sim.rs:1372` |
| 健康出血/愈合/comp | 60 / 600 / 200 | 各自 hash 间隔 | `sim.rs:1036-1037`、`1106` |
| 需求间隔 | 150 | 见上 | `needs.rs:12`、`sim.rs:1445` |
| 植物长 tick | 2,000 | `LONG_TICK`，按 `id_number % 2000` 分桶 | `plant.rs:17`、`sim/farming.rs:410-416` |
| 物品罕见 tick / 腐坏 | 250 | `id_number % 250` 分桶 | `sim/rot.rs:8`、`29-40` |
| 房间温度均衡 | 120（偏移 7） | `tick % 120 == 7` | `sim/temperature.rs:10-11`、`294-297` |
| 门温度均衡 | 375 关 / 34 开 | 门的 hash 间隔 | `sim/temperature.rs:20-22` |
| 热源推送 | 60 正常 / 250 罕见×4.1667 | `CompHeatPusher` | `sim/lighting.rs:9-12`、`121-140` |
| 稳态环境每 tick 抽检 | `ceil(area × 0.0006)` | 约每天每格 36 次 | `sim/steady.rs:13-15`、`39-55` |
| 野生植物再生每 tick 抽检 | `ceil(area × 0.0001)` | `WildPlantSpawnerTick` | `sim/farming.rs:520-527` |
| 世界生成矿脉密度 | 4/8/11/15/16 每万格 | Flat→Impassable | `native_mapgen.rs:78-88` |
| 矿脉最小中心间距 | 平方距离 > 25（5 格） | `TryFindRandomNotEdgeCellWith(5)` | `native_mapgen.rs:541-547` |
| 天然屋顶最小连通组 | 20 格 | 小于则移除屋顶 | `native_mapgen.rs:26`、`443-477` |

### 2.2 端到端调用链（输入/事件 → 状态变更 → 渲染 → 存档）

以“玩家右键命令殖民者移动”为例，完整链路都能落到真实源码：

1. **输入采集**：`camera.rs:93-100` 在 `Update` 的 `CameraInputSet` 中按 `mouse_input → keyboard_input → apply_camera_intent` 链式运行；鼠标点击被写入 `PointerClicks` 资源（`camera.rs:50-62`）。
2. **UI 命中与浮菜单**：`ui/mod.rs:678-704` 让 `UiSet::{Begin,Widgets,End}` 在 `CameraInputSet` 之后运行；`map_float_menu` 系统生成“Go here”选项，点击后 `ui/float_menu.rs:157-185` 的 `perform(MenuAction::GoHere)` 对每个选中 pawn 调用 `sim.apply(Command::MoveTo { pawn, target })`（`ui/float_menu.rs:171-185`）。
3. **模拟校验与状态变更**：`Sim::apply`（`sim.rs:654-682`）先 `pawn()` 查 id，再用 `order_destination` 找未被他人占据的可走落点（`sim.rs:630-651`），`plan_path` 校验存在路径（`sim.rs:602-611`），随后 `drop_carried`、`start_job(..., forced: true, urgency: Jog)` 写入 `JobKind::Goto { target }` 并设置 `pawn.destination` 与 `path`（`sim.rs:1576-1629`、`2207` 的 `on_start_path`）。
4. **固定步推进**：Bevy `FixedUpdate` 调 `tick_sim`（`main.rs:152`、`224-230`），按 `SimSpeed.ticks_per_step` 连续 `sim.0.tick()`（1/3/6/15）。`Sim::tick`（`sim.rs:729-882`）在该 pawn 的循环里调 `tick_movement`（`sim.rs:4124-4187`）：每 tick 从 `Step.cost_left` 扣除 `cost_paid_per_tick(total)=max(1,total/450)`（`path.rs:162-164`），扣完则把 `position` 更新到 `step.to`，`entered_cell=true`，`setup_next_step` 取下一个格（`sim.rs:4192-4258`）；遇到关闭的门设 `door_request` 并等待下一 tick 的 `handle_door_contact`（`sim.rs:1264-1284`）。移动完成后 `path.is_empty()` 将 `destination` 置空，`tick_job` 在下一 tick 返回 `Ended(true)`，`end_job` 进入 `Wait` 姿态或重新思考（`sim.rs:1488-1513`）。
5. **渲染同步（读模型）**：`rimworld_app/src/view.rs:48-52` 在 `Update` 注册 `sync_pawns` 与 `update_rates_from_camera`。`sync_pawns`（`view.rs:141-152`）每帧调用 `pawns().find(pawn(id))` 取权威 `Pawn`，以 `Pawn::visual_position()`（`pawn.rs:171-184`）按 `step.cost_left/cost_total` 插值算出连续坐标，写入 Bevy `Transform`（`sim_to_world`，`view.rs:31-34`）；纹理精灵的生成与姿态更新由 `graphics.rs:806`（`sync_pawn_views`）和 `graphics.rs:941`（`update_pawn_sprites`）负责，后者根据 `is_lying_down/downed/dead/rotation` 旋转与换图（`graphics.rs:949-971`）。`update_rates_from_camera`（`view.rs:154-182`）把正交相机换算为 `CameraView`，再 `sim.set_update_rate(id, rate)`（`sim.rs:3375`）写回每个 pawn 的分频。
6. **存档**：`Update` 中 `quick_save_load`（`main.rs:196-233`）在 Ctrl+F5 时调用 `sim.0.save()`（`sim/save.rs:154-195`），生成 `SaveGame` 的 `serde_json::to_string` 并写 `saves/quicksave.json`（`main.rs:191`）；`SaveGame` 保存 `pawns: Vec<Pawn>`、`map: Map`、`rng: Rand`、`reservations`、`destinations`、`tick` 等（`sim/save.rs:40-90`）；Ctrl+F9 时 `Sim::load` 重建 `path_grid/regions/job_defs` 并恢复状态（`save.rs:199-253`），并清空选区/设计器/标签页状态（`main.rs:215-226`）。

另一条同样值得迁移的链路是“框选拖拽放置仓库区”：`ui/designator.rs:736-812` 的 `designator_input` 从 `PointerClicks.primary_drag_end` 取得起止格 → `drag_cells` 生成格集 → `designate`（`ui/designator.rs:663-700`）调用 `sim.can_zone_cell`/`sim.zone_add` → 写入 `Map.storage`/`growing` 与 `zone_colors` 状态 → 同帧 `designator_preview` 读取 `sim.zone_cells(z)` 绘制边缘框（`ui/designator.rs:814-845`）→ 下一 tick `HaulGeneral` 等 work giver 在 `think_for` 中读到新区域并生成搬运 job。

## 3. 世界生成与环境模拟

### 3.1 地图生成

- `mapgen.rs` 是早期测试地图（`generate_test_map`，`mapgen.rs:76-116`）：用 3 层 value noise（海拔尺度 14、湿度 18、细节 5）加中心开阔偏置，按阈值铺 Soil/Gravel/Marsh/WaterDeep/WaterShallow/Sand/SoilRich 与 Granite 岩；文件头自述 “This is NOT RimWorld's map generator”（`mapgen.rs:1-6`）。命令行默认仍走这条路径（`boot.rs` 用 `generate_test_map` 与 `TestMapPalette`），而 `native_mapgen.rs` 提供与游戏一致的生成步骤并在集成测试中被对比（`tests/differential_mapgen.rs`）。
- `native_mapgen.rs` 复刻 `GenStep_ElevationFertility`、`GenStep_RocksFromGrid`（含内联 `GenStep_ScatterLumpsMineable`）与 `GenStep_Terrain`，范围限定为无河流/海岸/洞穴/变异/污染的表层 tile（`native_mapgen.rs:1-10`）。输入 `TileInput { world_seed, tile, size, hilliness, biome, starting_map, forced_rocks, ore_blotches_override }`（`native_mapgen.rs:97-114`）。
- 种子：`stable_string_hash(world_seed)`（23→×31+UTF-16 码元），`map_seed = hash_combine(hash, tile*397)`（`native_mapgen.rs:140-156`）；三个步骤各自的子流种子为 `hash_combine(seed, SEED_PART_*)`，常量 `826_504_671`、`1_182_952_823`、`262_606_459`（`native_mapgen.rs:18-24`）。每步用 `rng.push_state_seeded(...)`/`pop_state()` 隔离，并记录 `step_streams` 以便与游戏逐位对比（`native_mapgen.rs:344-441`）。
- 岩种选择 `natural_rock_types`（`native_mapgen.rs:184-245`）：优先 `BiomeDef.forceRockTypes`；否则在该 tile 的流 `tile*397` 上 `range_inclusive(2,3)` 选 2–3 种非资源天然岩，过滤 `biomeSpecific`；`TakeRandomDistinct` 用“在未选中池中取随机下标并与末尾交换”。`RockNoises`：每岩种一个 `Perlin::new(0.004_999_999_888_241_291, 2.0, 0.5, 6, seed, Medium)`，`rock_at` 取最高分（严格大于，平局先者胜，兜底 Sandstone）（`native_mapgen.rs:276-300`）。
- 海拔/肥力（`elevation_module`，`native_mapgen.rs:247-274`）：按原游戏顺序抽 14 个参数——`base_freq 0.015..0.0225`、Perlin 基础（2 octaves, 0.5, 3 octaves, High）→ `Displace` 细节（`freq 0.03..0.06`、`strength 5..10`、`octaves 4..5`）→ `StretchX 1.0..1.15` → `RotateY 0..180°` → 第二次 `Displace` warp（`freq 0.01..0.02`、`strength 0..15`、`octaves 3..4`）→ `StretchX` → `RotateY` → `ScaleBias(0.5,0.5)` → `Times(hilliness.elevation_factor)`（Flat 0.8/SmallHills 0.9/LargeHills 1.0/Mountainous 1.1/Impassable 1.2，`native_mapgen.rs:58-82`）。肥力为单个固定 `Perlin(0.020_999_999_716_877_937, 2, 0.5, 6, seed, High)` 经 `ScaleBias(0.5,0.5)`。
- 岩石与天然屋顶（`native_mapgen.rs:384-407`）：`elevation > ROCK_ELEVATION(0.7)` 时按 `rock_at` 放天然岩；`e > 0.7*1.14` 为 Thick 屋顶，`e > 0.7*1.04` 为 Thin 屋顶；随后 `remove_small_roof_groups` 用四邻域洪泛移除小于 `MIN_ROOFED_CELLS_PER_GROUP = 20` 的屋顶组（岩保留）（`native_mapgen.rs:443-477`）。
- 矿脉散布 `scatter_ores`（`native_mapgen.rs:479-578`）：`per_10k` 由 hilliness 决定（Flat 4/SmallHills 8/LargeHills 11/Mountainous 15/Impassable 16），`denom = round(10000/per_10k)`，`count = round(width² / denom)`；每次在非边缘 5 格内尝试至多 1000 次找天然岩中心且与此前中心 `distance_squared > 25`；按 `mineableScatterCommonality` 权重列表选矿种，`mineableScatterLumpSizeRange`（默认 20–40）决定块大小；`irregular_lump` 用 `GenRadial.RadialPattern` 取前 `2n` 格，循环删除当前四邻接邻居最少的随机一格直到剩 `n`（`native_mapgen.rs:302-332`）。
- 地形 `terrain_step`（`native_mapgen.rs:675-749`）：读 `BiomeDef.terrainPatchMakers`（每项有 `perlinFrequency/Lacunarity/Persistence/Octaves`、`minFertility/maxFertility`、`thresholds[{terrain,min,max}]`，`native_mapgen.rs:614-673`），按顺序对每个 cell 用首次命中的 patch maker 的 Perlin 值套阈值；若无命中：`0.55 < e < 0.61 && !noGravel` → gravel，`e >= 0.61` → 岩石的 `naturalTerrain`；否则按 `biome.terrainsByFertility` 阈值，兜底 `Sand`；若 cell 有岩且地形 `supportsRock` 且该岩有 `naturalTerrain` 则地形取 `naturalTerrain`；若地形不支持岩石则移除岩与屋顶。`minSize`（洪泛最小斑块）未建模、批量坍塌只删屋顶，标为 approx（`native_mapgen.rs:670-672`）。
- 复杂度：主要步骤均为 O(cells) 噪声采样；`scatter_ores` 每次最多 1000 次尝试、块体删除 O(n²) 但 n≤40 左右；`remove_small_roof_groups` 与 `rock_components` 为 O(cells)。这与 RimWorld 地图 250×250 时数十万次 Perlin 采样相符 `[推断]`。
- 其余未生成部分：植物、废墟、间歇泉、玩家起始、迷雾不在 `native_mapgen.rs` 范围（`native_mapgen.rs:8-9`）；游戏通关 `scenario.rs` 的 `ScenarioDef` 解析 `ScenPart_StartingThing_Defined`/`ScenPart_ScatterThingsNearPlayerStart`，在殖民者周围环形找空可走格生成食物与武器（`scenario.rs:11-150`）。

### 3.2 气候与温度

- 室外温度 `climate.rs`：`Climate { tile_temperature }`；`seasonal_variation` 用 3 点折线 (0→3、0.1→4、1→28) 随 `|sin(latitude)|` 插值，南半球取负（`climate.rs:16-39`）；`season_offset(abs_tick, amp)` 全年周期 `year_pct = (abs_tick/60000 % 60)/60`，以第 11 个十二分之一为最冷（`cos(2π(year_pct - 10/12)) * -amp`，`climate.rs:41-47`）；`local_day_percent` 由经度时区 `round(longitude/15)` 调整（`climate.rs:55-61`）；`sun_offset` 为 `cos(2π(p+0.32))*7`，即约 16:19 最热（`climate.rs:63-66`）；总和见 `outdoor_temperature`（`climate.rs:68-78`）；日随机变化（3 octaves Perlin ×7°C）未建模（`climate.rs:70-72`）。缓存每 `CACHE_TICKS=60` 重算（`sim.rs:687-702`）。
- 房间温度 `sim/temperature.rs`：房间由 `Regions` 的 `room_of` 给出（见 4.5）。每 120 tick（`tick % 120 == 7`，`EQUILIZE_INTERVAL=120, OFFSET=7`）对每个房间均衡一次（`sim/temperature.rs:294-330`）：`uses_outdoor`（触碰地图边缘或 ≥25% 格子无顶）直接取室外温度；`doorway`（含 Portal 门的房间）只随门均衡跳过；否则 `t += thin + open + wall`，其中 `thin = diff_adjusted(outdoor,t)*thin_roof*5e-5*120`、`open = diff_adjusted(...)*no_roof*0.0007*120`，`diff_adjusted` 在温差 >100°C 时把超出部分乘 5（`sim/temperature.rs:48-56`）；`wall_equalization` 每间按 `WALL_EQUALIZE_FACTOR=0.00017`、抽 `FRACTION_WALL_EQUALIZE_CELLS=0.2` 的墙外两格采样（`equalize_cells` 与 `regenerate_room_data`，`sim/temperature.rs:214-292`）。房间重建后温度按旧房间各格平均值重映射，否则室外温度（`sim/temperature.rs:180-212`）。`push_heat(c, energy)` 把 `energy/房间格数` 加到 `room_temps.temps[room]`，无房间的格分给八邻房间（`sim/temperature.rs:106-133`）。
- 热源：`CompHeatPusher`（正常 60 tick 或罕见 250 tick ×4.1667 倍率）在 `min_temperature < 当前 < max_temperature` 且（有电源或燃料时）通电时向房间推热（`sim/lighting.rs:121-158`）；`tick_temp_control` 对加热器/制冷器在 250 tick 罕见 tick 上按朝向目标温度、受限 `energy×250/60/格数` 并耗电（`sim/power.rs:759-`）。`push_body_heat`：非机械体、环境温度 <40°C 时向所在格推 `0.3 × base_body_size × 4.1667 × (humanlike?1:0.6)` 的热量（`sim.rs:1016-1030`）。门自身按 375 tick（关）/34 tick（开）间隔以速率 1.0 均衡两侧（`sim/temperature.rs:20-23`）。
- 物品腐坏 `sim/rot.rs`：`rot_rate_at_temperature` 在 <0°C 为 0、≥10°C 为 1、中间线性（`sim/rot.rs:11-20`）；每 250 tick 罕见 tick 按 `id_number % 250` 分桶，腐坏物品按 `rot_rate×250` 加 `rot`，到 `ticks_to_rot_start` 若 `rot_destroys` 则消失，否则每跨过一个腐烂日造成 `rotDamagePerDay` 或 `dessicatedDamagePerDay`（`sim/rot.rs:29-80`）。

### 3.3 光照

- `light.rs` 的 `light_grid`：对每个亮着的 glower（`should be lit now`：开关开、非故障、有燃料、有电时通电，`sim/lighting.rs:97-110`），在半径内用 Dijkstra（`BinaryHeap<Reverse<(dist,x,z)>>`）沿 8 邻域泛洪求受阻距离（直走 100、斜走 141，单位 0.01 格），墙/挡光建筑阻挡，两个相邻挡光时禁止斜穿角（`light.rs:52-137`）。亮度 `f = Lerp(1 - d/r, 1/d², 0.4)`，颜色相加后 `project` 投影为 RGB（任一通道 >255 时同比例缩到 255），距离整数作为 alpha；最终取最亮通道为 `ground_glow`（`light.rs:30-50`、`88-124`）。`refresh_light` 以 `map.structure_revision()` 为 key 缓存，只有建筑/灯变化或灯油耗尽 `light_key=None` 时才重算（`sim/lighting.rs:88-115`）。

### 3.4 电网

- `sim/power.rs` 复刻 `PowerNet`/`PowerNetManager`：`PowerGrid { nets, pending: Vec<PowerAction>, children }`（`sim/power.rs:56-66`）；建筑出现/消失时 `power_spawned`/`power_despawned` 压入 `RegisterTransmitter/DeregisterTransmitter/RegisterConnector/DeregisterConnector` 延迟动作（`sim/power.rs:73-137`）；`update_power_nets` 在 tick 末尾统一三遍处理（`sim/power.rs:186-`）；连接距离 `CONNECT_MAX_DIST = 6`（`sim/power.rs:19`）；`PowerNet` 记录 `transmitters/traders/batteries/cells`（`sim/power.rs:34-46`）。
- 每 tick 的 `power_net_tick`（`sim/power.rs:577-636`）：汇总开着的 trader 的 `gain` 与电池 `stored`；若 `stored+gain >= -1e-7`，以 `MIN_STORED_ENERGY_TO_TURN_ON = 5.0` 计算 `reserve`，若够则当有想开机者时每 `max(200/wanting.len(), 30)` tick 随机开 `max(round(len*0.05),1)` 台（逐台检查 `gain+stored >= -(e+1e-7)`）；然后 `change_stored_energy`。若能量不足则每 20 tick 随机关掉 `max(round(len*0.05),1)` 台正在耗电者。功率换算常量 `WATTS_TO_WATT_DAYS_PER_TICK = 1.666_666_7e-5`（`sim/power.rs:16`）。电池充电：`shuffle` 后按最小可用容量均摊、效率损耗 `efficiency`，多余再循环；放电按需均摊（`sim/power.rs:638-734`）。`SELF_DISCHARGE_WATTS = 5.0`。门通电后开门/关门更快（`update_door_power`，`sim/power.rs:514-576`）。

### 3.5 稳态环境与污物

- `sim/steady.rs` 每 tick 按固定随机序取 `ceil(area*0.0006)` 个 cell 做稳态效果（`MAP_FRACTION_PER_TICK = 0.0006`，约每 27.8 分钟全图巡一遍；每天每格约 36 次，所以日速率除以 `VISITS_PER_DAY=36` 做概率）——检查长期存在的污物消失、物品/树桩按 `DeteriorationRate × (unroofed 0.5 + outdoor 0.5 + terrain extra)` 概率掉 1 点 HP（`sim/steady.rs:13-160`）。随机序是 `steady_seed` 洗牌后的行主序 cell 列表（`sim/steady.rs:18-29`）。
- 污物 `sim/filth.rs`（`tick_...` 与 `Clean` job）、`home` 区域 `Grid<bool>` 与 `filth_in_home: Vec<ItemId>` 列表在 `map.rs:341-346`。

## 4. 实体、AI 与任务系统

### 4.1 实体表示与 ID

- 模拟层不是 Bevy ECS，而是“单一大 `Sim` 结构 + `Vec<Pawn>` + `Map` 内若干并行容器”的 AoS 风格（`sim.rs:138-249`、`map.rs:334-430`）。`PawnId(u32)`、`ItemId(u32)`、`JobId = u64`、`RegionId = usize`、`DefId<T> { index: u32, _marker: PhantomData<fn()->T> }`（`pawn.rs:16-18`、`map.rs:18-20`、`reservation.rs:22`、`typed.rs:18-39`）。`PawnId` 单调递增 `next_pawn_id`（`sim.rs:526-527`），`ItemId` 由 `Map` 单调分配（`map.rs:340`），均无回收池。
- `Map` 用密集网格 `Grid<T>`（`Vec<T>` + `GridSize`，行主序 `z*width+x`）存地形/建筑/材质/屋顶/植物索引，并用 `Vec<Item>`、`Vec<Constructible>`、`Vec<Door>`、`Vec<Structure>`、`Vec<Plant>` 保持“生成顺序=同类处理顺序”与游戏一致（`map.rs:334-430`、`grid.rs:107-160`）。`Map` 还带 `structure_revision / terrain_revision / plant_revision / roof_revision` 版本号供前端增量重绘（`map.rs:358-400`）。
- `Pawn` 是 100 余字段的大结构（`pawn.rs:56-165`）：身份（`id,name,kind,race,position,rotation`）、移动（`move_costs,base_move_speed,move_glow_curve,step,path:VecDeque<Cell>,destination,move_ready_tick,stance_until,door_request,left_door`）、工作（`job:Option<Job>,job_id,job_defs,next_idle_is_wait,think_tree,think_trail,target_queue,target_queue_b,count_queue,placed_things`）、社交/需求（`timetable,needs,mood:Option<MoodState>,mind:MoodMindState`）、战斗（`drafted,equipment,stance`）、健康物品（`health,apparel,carried,carried_pawn,carried_by`）、工作设定（`work:Option<WorkSettings>`）。`visual_position()` 由 `step` 的 `cost_left/cost_total` 线性插值（`pawn.rs:171-184`）。
- 性格/属性来自 Def：`speed = defs.things[race].stat("MoveSpeed").unwrap_or(4.6)`、`carrying_capacity` 取 `CarryingCapacity`、`eating_speed` 取 `EatingSpeed`、`think_tree` 取 `race/thinkTreeMain`（`sim.rs:505-589`）。

### 4.2 Think Trees 思考树：数据格式与求值

- 数据格式（`rimworld_defs/src/think.rs:1-134`）：`ThinkTreeDef { def_name, root: Option<ThinkNodeSpec>, insert_tag, insert_priority }`；`ThinkNodeSpec { class, sub_nodes, params: XmlNode（去掉 subNodes 的原 XML）, save_key }`。`from_xml` 递归读 `<subNodes>/<li Class="...">`，`params` 保留其余任意参数供解释器读取；`from_def` 读 `<thinkRoot>`、`<insertTag>`、`<insertPriority>`，并给每个节点 `assign_keys`：`save_key = hash_combine(stable_string_hash(treeDefName), preorder_index)`（注释自述为近似原游戏 UniqueSaveKey，`rimworld_defs/src/think.rs:22-25`）。
- 求值语义（`rimworld_sim/src/think.rs:1-17`、`222-575`）：`think(tree, ctx)` 从根求值，收集 `trail`（节点短标签，如 `Subtree(XXX)`、`Tagger(Idle)`、`ConditionalColonist`）用于调试；`eval` 深度限制 `MAX_DEPTH=64`，失败分支 `trail.pop()`；`eval_children` 用 `find_map` 顺序尝试子节点，第一个产出 `Job` 的获胜。
- 节点类型（`eval_inner`，`think.rs:279-575`）：
  - `ThinkNode_Priority`：按序尝试子节点；
  - `ThinkNode_PrioritySorter`：先“逐个插入随机位置”打乱子节点（`rng.range(0, len-1)`），然后循环：在 `priority(child, pawn) > 0 && >= minPriority` 中选最高（严格大于，平局取先）者求值，失败则从工作集移除再选，直到成功或无候选（`think.rs:288-314`）。`priority()` 对 `JobGiver_GetRest`、`JobGiver_Work`、`JobGiver_GetFood`、`ThinkNode_Priority_GetJoy` 给出权重（`think.rs:645-662`、`work.rs:177-187`：Work 的权重按当前时间表 Anything 5.5 / Work 9.0 / Sleep 3.0 / Joy 2.0）；
  - `ThinkNode_Tagger`：同 Priority，并给结果的 `tag` 或 `tagToGive`；
  - `ThinkNode_Subtree`：按 `treeDef` 参数取另一棵树根求值；
  - `ThinkNode_SubtreesByTag`：收集所有 `insert_tag == insertTag` 的树，按 `insert_priority` 降序求值——这是 Mod/DLC 插入思考树的挂点（`think.rs:327-340`）；
  - `ThinkNode_Conditional*`：`condition()` 返回 `Option<bool>`（`None` 视为未实现并记录到 `ctx.unsupported`）；`invert` 参数取反；成立则作为 Priority 尝试子节点（`think.rs:341-354`、`667-701`）；
  - `ThinkNode_ChancePerHour_Constant`：同一节点每 2500 tick 最多试一次（`think_data[save_key]`），取 `mtbDays*24` 或 `mtbHours`，构造 `seed = hash(hash(hash_offset(id), abs_tick/2500), hash(save_key, 26_504_059))`，用 `push_state_seeded(seed)` 在独立流里 `mtb_event_occurs(mtb, 2500, 2500)` 后 `pop_state()`，成功才求值子节点（`think.rs:358-392`）；
  - 叶子 `JobGiver_*`：已实现 `ExitMapRandom`、`WanderColony/WanderAnywhere/WanderCurrentRoom`、`Manhunter`、`Orders`（已征召→`WaitCombat`）、`GetRest`（优先找床，否则 `find_ground_sleep_spot`，受 `maxLevelPercentage` 限制）、`GetFood`、`GetJoy/IdleJoy`、`SeekSafeTemperature`（重伤失温/中暑时用 `regions.traverse` BFS 找室温舒适房间随机格或原地等待 500 tick，`think.rs:577-640`）、`Work`（普通/emergency 列表）、`IdleError`（Wait 100 tick，标 approx）。
- 条件分支目录（`condition`，`think.rs:667-701`）：`ConditionalColonist/OfPlayerFaction/PlayerControlledColonist/HasFaction`（目前统一 `is_colonist`，`COMPATIBILITY TODO` 阵营未建模）、`ConditionalPawnKind`、`ConditionalStarving`、`ConditionalAnimalWrongSeason`、`ConditionalDangerousTemperature`、`ConditionalOutdoorTemperature`、`ConditionalCanReachMapEdge`、`ConditionalExitTimedOut`（恒 false）、`ConditionalMentalState`、`ConditionalMentalStateClass`、`ConditionalMentalStates`、`ConditionalNeedPercentageAbove`（仅 Joy）。
- 未实现的节点：落入 `_ => ctx.unsupported.insert(class); None`，等价于“该 giver 没找到工作”，求值自然落到后续兄弟节点（文件头注释明确说明，`think.rs:14-16`、`570-573`）。未实现 `JobGiver_GetJoyInBed`（返回 None，approx）。`think_for` 还支持“无思考树”的兜底 `think_idle`（在 `job.rs`，提供原地 Wait/Wander 交替），供动物或测试使用（`sim.rs:3547-3577`）。
- 叶子 giver 的实现细节（精读 `think.rs:832-1197`）：
  - `work_giver_for`（`think.rs:832-1014`）以 Def 的 `giver_class` 字符串分发到约 20 个结构体：`WorkGiver_ConstructDeliverResourcesToBlueprints/Frames`→`DeliverResources`、`GrowerHarvest/GrowerSow`、`HunterHunt`、`FixBrokenDownBuilding`、`DoBill`、`Researcher`、`Flick`、`Deconstruct`、`Miner`、`Refuel`、`ConstructRemoveFloor/ConstructSmoothFloor`、`FeedPatient`、`TendOther_Humanlike/TendOtherUrgent`、`PatientGoToBedEmergencyTreatment/Treatment/Recuperate`、`RescueDowned`、`ConstructSmoothWall`、`BuildRoof`、`PlantsCut`、`ConstructFinishFrames`、`HaulGeneral`、`CleanFilth`；未知类返回 `None`（`_ => None`，等同无工作）。
  - `get_food`（`think.rs:1041-1112`）：按节点参数 `minCategory`（默认 Fed）与 `maxLevelPercentage`（默认 1.0）判断是否触发；人类用 `best_food_source` 找食物并先验证 `spot_to_chew_standing_near`（没有进食站位就不给 job），`will_ingest_stack_count(food.max-food.level, unit_nutrition, maxNumToIngestAtOnce)` 算份数；动物直接使用预搜索的 `animal_food`（饥饿时用 `forceScanWholeMap` 版本的 `animal_food_whole_map`）。
  - `exit_map_random`（`think.rs:1128-1155`）与 `random_exit_spot`（`1157-1177`）：下地者不触发；最多 40 次尝试随机 x/z 后推到四条边之一，要求 `MapView::standable` 且与当前位置同连通分量；`defaultLocomotion` 可设 Walk/Amble/Sprint。
  - `JobGiver_GetRest` 的 `rest_max_level` 与 `wander_params`（`think.rs:1180-1197`）从节点 XML 读 `maxLevelPercentage`、`ticksBetweenWandersRange`、`wanderRadius`，表明参数全部来自数据而非硬编码。
  - `ThinkNode_ChancePerHour_Constant` 的 `save_key` 由 `ThinkNodeSpec::assign_keys`（`rimworld_defs/src/think.rs:44-50`）以“树名稳定 hash + 先序下标”生成，避免依赖原游戏的类名 hash 冲突重排（注释自述 approx，`rimworld_defs/src/think.rs:22-25`）。

### 4.3 Jobs、JobDriver 与状态机

- `Job` = `JobDef`（来自 Def 的 UI 文案/标识）+ `JobKind` 数据 + `forced`（玩家强制）+ `urgency: LocomotionUrgency` + `start_tick`（`job.rs` 顶部与 `sim.rs:664-674`）。`JobKind` 是一个大枚举（`job.rs:57-220+`），每个变体携带目标与阶段枚举，如 `Goto{target}`、`Wait{expiry_interval}`、`LayDown{spot,bed}`、`Ingest{food,count,reserved,stage}`、`Clean{target,stage}`、`Haul{source,dest,count,stage,start_tick,aside}`、`HaulToContainer{source,container,primary,count,stage}`、`FinishFrame{frame,stage}`、`Sow{cell,plant,stage}`、`BuildRoof{cell,stage}`、`Deconstruct{building,stage}`、`Mine{cell,stage}`、`AffectFloor{cell,smooth,stage}`、`SmoothWall{cell,stage}`、`Rescue{patient,bed,carrying}`、`FeedPatient{food,patient,count,stage}`、`TendPatient{patient,stage}`、`FixBrokenDown{building,component,stage}`、`Research{bench,cell,stage}`、`DoBill{giver,bill,ingredient,count,stage}`、`Joy{activity,stage}`、`Flick{target,stage}`、`Refuel{building,fuel,count,stage}`、`WaitCombat`、`Hunt{victim,stage,start_tick}`、`Flee`、`AttackMelee{target}`、`AttackStatic{target}`、`PredatorHunt{...}`、`Equip{item}`、`PlaceNoCostFrame{blueprint}`、`IngestInPlace{...}`、`ExitMap` 等。这是“每个 JobDriver 一个带阶段的状态机”的显式建模，`[归纳]` 比 RimWorld 的 Toil 列表更扁平：阶段枚举 + `tick_*` 函数按阶段推进。
- `JobEvent`（`sim.rs:3743-3801`）是 driver 输出：`None`、`Ended(bool)`、`ArrivedAtFood`、`DoneChewing`、`ArrivedAtFrame`、`ArrivedToSow`、`ArrivedAtPatient`、`ArrivedToTend`、`ArrivedToMine`、`ArrivedToResearch`、`ArrivedToWorkBill`、`HuntTick`、`Failed`、`PatherError` 等约 50 种，`tick()` 的大 `match` 把它们转成 `Sim` 级效果。`tick_job`（`sim.rs:3860-4123`）先依次询问各子系统 `tick_construct / tick_farm / tick_roof / tick_refuel / tick_mine / tick_fix / tick_do_bill / tick_joy / tick_research`，再处理通用 `Hunt/Flee`、`IngestInPlace/Predator/ExitMap`、`PlaceNoCostFrame/Equip`、`flick/deconstruct/floor/smooth/rescue/feed/tend`，最后由 `tick_movement` 推进移动（`sim.rs:4124-4258`）。
- 移动细节：`Step { to, cost_left, cost_total }`，每 tick 支付 `cost_paid_per_tick(total) = max(1, total/450)`；若目标格是需等待的门，设 `door_request` 并停；进入新格后处理“离开门”会先置 `left_door` 并让本步剩余 overshoot 延续到下一 tick；`setup_next_step` 在路径被新建筑阻断时立即重寻路，失败则 `path_failed=true`（注释说原游戏是异步 `NeedNewPath`，这里即时，approx，`sim.rs:4192-4258`）。路径请求延迟 `PATH_START_LATENCY_TICKS = 2`，`move_ready_tick` 之前 follower 在 30 tick hash 点重查（`sim.rs:4130-4139`）。

### 4.4 工作优先级、WorkGiver 与调度/抢占

- `WorkSettings { priorities: Vec<i32> }`，索引为 `defs.work_types` 下标，值 0=关闭、1 最高 … 4 最低（`work.rs:24-42`）。`initialize_with_skills`（`work.rs:57-87`）：全 0，取所有非 `always_start_active` 且未禁用的工作类型，按“相关技能平均值降序（稳定排序；无相关技能取 3.0）”前 `INITIAL_ACTIVE_WORKS=6` 个设为 `DEFAULT_PRIORITY=3`，再给所有 `always_start_active` 类型设 3。`effective(t, manual, humanlike)`：非手动时 humanlike 的任何已启用类型一律按 3 处理但保存原值（`work.rs:96-103`）。`set` 拒绝给禁用类型设非 0 值（`work.rs:108-114`）。
- `giver_lists(defs, settings, manual, humanlike)`（`work.rs:129-173`）：对已启用类型计算分数 `naturalPriority + (4 - priority) * 100_000`（f32），稳定降序；同一遍历里先找有非 emergency giver 的最紧急优先级作为 `threshold`；`emergency` giver 仅当 `prio(t) <= threshold` 进紧急列表，其余进普通列表；每个类型内按 Def 的 `giversByPriority` 展开。结果 `GiverLists { normal, emergency }`，由 `JobGiver_Work`（`emergency` 参数）选择使用哪张表（`think.rs:550-557`、`705-737`）。
- `WorkGiver` trait（`work.rs:257-342`）就是原游戏 `WorkGiver_Scanner` 契约的 Rust 化：`should_skip`、`non_scan_job`、`potential_things`（返回 `None` 则用 `thing_request` 过滤全图 items）、`thing_request`、`region_request`（物品登记在区域内、按区域 BFS 找）、`prioritized`、`allow_unreachable`、`has_job_on_thing/job_on_thing/thing_priority`、`potential_cells/has_job_on_cell/job_on_cell/cell_priority`，以及浮菜单用的 `job_on_target`。已实现 20 个左右（`impl WorkGiver` 分布于 `clean.rs`、`construct.rs`、`cook.rs`、`deconstruct.rs`、`farm.rs`、`flick.rs`、`floorwork.rs`、`haul.rs`、`mine.rs`、`refuel.rs`、`repair.rs`、`rescue.rs`、`research.rs`、`tend.rs`、`think.rs(HunterHunt)`）。未实现的 giver 以 `NoWork` 占位（`work.rs:345-346`、`549`），保证“优先级顺序与列表长度”不变。
- 调度 `try_issue_job`（`work.rs:534-656`）：按有序 giver 列表遍历；每个 giver 先 `pawn_can_use`（检查 `non_colonists_can_do`、`required_capacities` 是否在 `incapable` 中、`should_skip`），再 `non_scan_job`，然后扫描物品/格子；找到候选就记住 `(target, giver)` 并调用 `job_on_thing/job_on_cell` 真正生成 job；若已记住目标而当前 giver 产不出 job，则当 `priorityInType` 变化时终止（对应原游戏此处会报错，`work.rs:528-545`、`637-653`）。物品搜索 `closest_thing_global`（`work.rs:383-421`）：支持组合 `priority` 与距离（优先值不小于最佳则近似相等时取更近；无 priority 时严格更近才替换）；`closest_thing_reachable`（`work.rs:486-526`）：按物品可“触及”的区域做 BFS，遍历到第一个有候选的区域就停，超过 `MAX_REGIONS_BEFORE_GLOBAL=30` 个区域才回退全局且需 `can_reach`（每个候选都做 A* `find_path`，`work.rs:211-233`）。格子搜索同理支持 `prioritized/allow_unreachable`（`work.rs:604-635`）。
- 预留（Reservation）与目标管理（`reservation.rs`）：
  - `ReservationManager { rows: Vec<Reservation> }`，`Reservation { claimant: Claimant{pawn, has_faction}, job: JobId, target: Target, max_pawns, stack_count }`，`Target ∈ {Item, Cell, Ceiling(Cell), Floor(Cell), Pawn}`（`reservation.rs:27-67`）。`STACK_ALL = -1` 表示整堆。`can_reserve`（`reservation.rs:84-124`）按原游戏规则：同目标他人行按 pawn 去重统计，任一其他 pawn 的 `max_pawns` 不一致即拒绝，`pawns >= max_pawns` 或 `wanted + held > target_stack` 拒绝；`can_reserve_stack` 则在 `can_reserve` 之外累计所有他人行（含同一 pawn 多行）。
  - `DestinationManager { rows: Vec<Destination> }`（`reservation.rs:264-320`）：记录 “pawn 打算站的格子”，按 faction 生效；`reserve` 会把该 pawn 旧行标为 obsolete，`release_claimed_by` 在 job 清理时只解除 job 绑定而保留目标（“rows survive their job”），`can_reserve` 拒绝任何他人占用行。它让群体移动到不同格、工作目标站位不重叠。
  - 生命周期：`start_job` 开头 `cleanup_job(i)` 释放旧 job 的普通预留、目标预留与 `enroute` 在途资源（`sim.rs:1562-1576`）；新 job 按类型建立预留（如 `LayDown` 预约床的 `sleeping_slots` 或地面格；`Ingest` 对食物堆最多 `MAX_FOOD_RESERVERS=10` 个预留者；`Hunt` 预留目标 pawn），失败则返回 false 等下个间隔再想（`sim.rs:1576-1629`）。
- 抢占（Preemption）：
  - 玩家强制：`Command::MoveTo` 直接 `start_job(forced:true)`，并在 `think_for` 中以 `reservations.clone()` 预释放他人占用（`sim.rs:3476-3483`）；`work_query`（浮菜单 “Prioritize”）同样走 `prioritized_work`（`think.rs:743-790`）与 `forced_reservations`。
  - 自发性：`check_for_job_override` 仅在“躺着但醒着、未移动、job 非 forced”且每 211 tick hash 命中时重新思考（`sim.rs:846-856`、`2275-2317`），避免睡眠被打断。
  - 状态变化：健康转 downed 时 `drop_carried`、`cleanup_job`、清空 job/path/step、卸下武器（`sim.rs:1189-1207`）；`die()` 释放 job、目标与预留、抛下被搬运者（`sim.rs:1132-1158`）；精神崩溃由 `mind_state_interval` 在需求前处理（`sim.rs:1413-1414`、`mood.rs:554-730`）。
  - `[归纳]` 调度层没有中央工作队列/优先队列：每个空闲 pawn 各自在 `interval_part` 时独立思考、按自身优先级表扫描、用预留避免冲突。也就没有全局“最多 N 个搬运工”上限，只有看门狗式的预留与记忆目标。
- 精读补充（`sim.rs:1576-1780`、`2275-2317`）：
  - `start_job` 的预留是“按 JobKind 分派”的大 `match`：`Goto/ExitMap` 只预约 `destinations`；`LayDown(bed)` 预约床的 `sleeping_slots`；`Ingest` 对食物堆按 `MAX_FOOD_RESERVERS=10` 预约 `count` 份；`IngestInPlace` 对地图食物或植物（可生食）预约；`Haul` 先预约目标格再预约整堆源物；`HaulToContainer` 走 `reserve_container_haul`；`BuildRoof` 用 `Target::Ceiling(cell)`、`AffectFloor` 用 `Target::Floor(cell)`，与普通站位预留分层；`FeedPatient/Rescue` 先预约 `Target::Pawn(patient)` 再预约食物/床；`DoBill` 依次预约工作台、交互格、`target_queue_b` 中的每种原料（`ReserveAsManyAsPossible`）。
  - `check_for_job_override` 只有在“新 job 与当前不同，或同 job 但 `think_trail` 变化”时才 `start_job`；对 `LayDown` 特判床或地面格相同视为 continuing（`sim.rs:2288-2308`），避免每 211 tick 无谓重启睡眠 job。
  - `end_job` 中若结果是 `success`、不是 `Wait`（保持姿态）且不是玩家 `Goto`、并且 pawn 未在移动，会立刻起一个 `Wait{expiry_interval:1}` 的 job 把姿态维持到下一个间隔；否则尽快重新 `find_and_start_job`（`sim.rs:1488-1513`）。这解释了为什么任务尝试失败不会在同一 tick 无限重试：失败路径会落到下一次 `interval_part`。
  - JOB 选择后 `find_and_start_job` 把思考结果写入 pawn 的三个队列：`target_queue`（`targetQueueA`，物品 id）、`target_queue_b/count_queue`（`targetQueueB/countQueue`，如账单原料与数量）+ `think_trail`（`sim.rs:1530-1539`），这些字段随 `Pawn` 一起进存档（`pawn.rs:96-104`），所以读档后当前 job 的原料队列不会丢失。

### 4.5 寻路、区域与空间索引

- `PathGrid { costs: Grid<u32>, full_buildings: Grid<bool> }`，`IMPASSABLE = 10_000`（`path.rs:13-81`）。`can_step`：目标可走；对角步要求两个正交侧格都可走且不是 full-fill 建筑（防止穿墙角，`path.rs:67-81`）。`MoveCosts::from_move_speed`：`cardinal = clamp(60/MoveSpeed, 1, 450)`，`diagonal = cardinal * 1.41421`（刻意用游戏常量而非 sqrt2），半偶舍入为整数搜索代价（`path.rs:107-136`）；`step_cost(dir, cell_cost, urgency) = min(base + cell_cost, 450)` 再按 urgency：Amble ×3 下限 60、Walk ×2 下限 50、Jog ×1、Sprint ×0.75 半偶舍入，下限 1（`path.rs:139-158`）。
- `find_path` 使用 A*（`search`，`path.rs:332-420+`）：开放集是 4 叉最小堆 `Frontier`，按原游戏 `NativePriorityQueue` 的 sift 规则实现（新元素严格小于父才上浮，下沉取第一个最小子节点严格大于才交换，`path.rs:214-266`）；邻接顺序固定 N,S,E,W,NE,SE,SW,NW（`path.rs:266-277`）；启发式 `((dx+dz) - 0.58579004*min(dx,dz)) * 13.0 * heuristic_strength`，殖民者 strength=1.0（`path.rs:349-354`、`22-23`）；对已关闭节点仅当 `g + ceil(card*0.8) < 旧g` 才重开（`path.rs:346-349`）；`find_path_touch` 把终点条件改为 `chebyshev(target) <= 1 && allowed(c)`（触摸模式，`path.rs:304-330`）。`Path { cells, cost }`。内部一次分配 `Vec<Node>` 长度=面积（每次搜索 O(area) 初始化），`[推断]` 对 250×250 地图、高频搜索会偏慢，但代码保持单线程与确定性。
- 区域（Regions，`region.rs`）：`REGION_SIZE = 12` 的 12×12 块为界，块内同 `RegionType`（Normal / Portal 门格 / ImpassableFreeAir）的 4 连通分量构成 region；生成从地图顺序根点开始 BFS，填充顺序南、西、北、东，链接按填充顺序四向扫描生成（`region.rs:1-16`、`152-226`）。`Regions { grid: Grid<Option<RegionId>>, regions: Vec<Region>, links: Vec<Link>, room_of: Vec<Option<usize>>, component_of }`（`region.rs:119-131`）。门是单格 Portal region。
- 房间：`room_of` 将可通行 region 经不穿门的链接归为同一房间，每个门自成一室；`room_at(c)` 查格→region→room（`region.rs:237-`）；`rooms()` 返回 `Vec<Vec<RegionId>>` 供温度系统逐间处理（`region.rs:411-421`）；`connected(a,b)` 判断同连通分量（`region.rs:227-231`）。`traverse(root, entry, processor, max_regions)` 是带访问上限的分层 BFS，可剪枝、可在 processor 返回 true 时提前终止（`region.rs:442-475`），被 `closest_thing_reachable`、`seek_safe_temperature` 与工作扫描复用。`cells()` 按格列表遍历、`random_cell` 随机取、`random_element_by_weight` 加权抽取（`region.rs:478-545`）。
- 空间索引：没有四叉树/网格哈希；用的是“稠密网格 + 固定长度 `Vec` 线性扫描 + region 列表”。例如 `pawn_at(cell)` 是对 `pawns` 线性查找（`sim.rs:483-485`），`items_at(c)` 等由 `Map` 按 cell 过滤（`map.rs`）；工作搜索靠 `ItemId` 集合先过滤 `thing_request` 再算 `dist_sq`。`[推断]` 在实体的规模（几十到几百）下足够，但上千殖民者/上万物品时需要替换。

## 5. 宏观系统

- 本项目没有世界地图、派系外交、贸易、商队、任务、storyteller、袭击、远程军队等宏观模拟；`docs/status.md:60-66` 明确列为缺失，代码中 `latitude/longitude/start_day_of_year` 只是场景常量（`sim.rs:186-230` 的 `COMPATIBILITY TODO`）。`[归纳]` 所谓“宏观系统”只到殖民地尺度，包括：
  - 研究（`research.rs`）：`ResearchGiver` 在选了项目时按 `ResearchSpeedFactor` 给工作，`RESEARCH_TOIL_TICKS = 4000`、`RESEARCH_POINTS_PER_SPEED = 0.00825`、`RESEARCH_XP_PER_TICK = 0.1`（`research.rs:15-24`）；`cost_factor(project_tech, researcher_tech)` 对高于研究者科技等级的项目每级加半；`ResearchState` 保存于 `Sim` 并进存档（`sim.rs:236`、`save.rs:85`）。
  - 账单与烹饪（`bills.rs`、`cook.rs`、`sim/cooking.rs`）：按工作表 `BillStack` 顺序、失败重检冷却 `RECHECK_FAILED_BILL_TICKS = (500,600)`、原料过滤与库存/在途计数、食物中毒（`sim.rs:2494-2551`）。
  - 心情与精神崩溃（`mood.rs`）：`MoodState` 保存 memories、situational、`thought_lines`；`current_state` 按 Thoughts 的阶段与权重算总偏移，`instant_level/seek` 以每小时上升/下降速率趋近即时心情，`MentalBreaker` 用阈值判定轻微/中/重度崩溃并 `select_break`（用 `Reservoir` 按权重选），`MindState` 记录 `mental_state` 与 `think_data`（`mood.rs:24-30`、`121-157`、`351-396`、`554-654`）；`mental_state_interval` 与 `mood_need_interval` 挂在 150 tick 需求间隔上（`sim.rs:1445-1452`）。`docs/status.md:62` 称“Mood, thoughts and mental breaks are only partly implemented”。
  - 健康/身体部位见 4.6 与第 6 节；战斗见 4.7。
  - 野生动物与生态：`wild_animal_spawner_tick`、`tick_wild_plants`、`plants` 生长（`plant.rs` `LONG_TICK = 2000`，生长随光照/温度/肥力因子，`sim/farming.rs:389-`、`494-`）；捕食、狩猎、动物离图（`sim/predation.rs`、`hunting.rs`、`wildlife.rs`）。
  - 环境：温度/光照/电网/腐坏/稳态（第 3 节）。
- 精读补充（宏观系统的挂接细节）：
  - **心情与精神崩溃的调用链**（`sim/mood.rs:280-400`、`mood.rs:319-654`）：`tick_interval` 在 150 tick 需求窗口里先调 `mood_need_interval(i)`（`sim.rs:1447`、`sim/mood.rs:280-335`）：`mood_params()` 读 `Need_Mood`；睡着且 `freezeWhileSleeping` 时冻结；否则 `instant_level = clamp(base + total_mood_offset/100 + colonistOffset, 0, 1)`（`mood.rs:351-373`），再 `seek(target, rise, fall)` 每次按 `rise*0.06`/`fall*0.06` 向即时值靠近（`mood.rs:380-395`）；根据 `ground_glow <= 0.3` 更新 `last_light_tick`、根据房间“心理上室外”更新 `last_outdoor_tick`；`update_situational` 重建情境想法缓存；`memory_interval` 以 `MEMORY_AGE_STEP=150` 老化记忆并移除过期项（`mood.rs:469-493`、`mood.rs:20`）。`mind_state_interval`（`sim/mood.rs:336-400`）里 `mental_state_interval` 每 30 tick hash 调 `MentalState::tick_should_recover`（`mood.rs:678-704`：年龄 ≥max、≥min 后按 `recovery_mtb_days` 掷 MTB、强制截止、或 `recover_from_sleep` 且睡着）；`mental_breaker_interval` 递减 `cooldown`（`BREAK_COOLDOWN_TICKS = 15_000`，`mood.rs:570`），用 `break_thresholds(threshold) = (t/7, t×0.5714286, t)`（`mood.rs:563-566`）和 `update_counters` 累计“低于阈值 150 tick 计数”，`desired_intensity` 要求 `>= MIN_TICKS_BELOW_TO_BREAK(2000)`（`mood.rs:568`、`589-601`），`test_mood_break` 按 extreme/major/minor 用 MTB 0.5/0.8/4 天掷一次（`mood.rs:603-621`），`select_break` 用 `Reservoir` 按 `commonality` 从目标强度（若无可选则降级）里选（`mood.rs:623-653`）。
  - **需求与饥饿分类**（`needs.rs:11-20`、`74-103`、`114-170`）：`Food` 每 tick 减少 `BASE_FOOD_FELL_PER_TICK = 2.6666667e-5`（约 1/37500）；`Rest` 每 tick 减少 `1.5833333e-5`，休息每 150 tick 增 `REST_GAIN_PER_INTERVAL = 0.005714286`（约 10.5 小时恢复满）；`HungerCategory::of(percent, want_eat)`：`<=0` Starving、`<0.4*want_eat` UrgentlyHungry、`<0.8*want_eat` Hungry、否则 Fed，对应食欲乘子 1.0/0.5/0.25/0；`RestCategory` 阈值 0.01/0.14/0.28（`needs.rs:20-24`、`84-90`），`fall_factor` 分别 1.0/0.7/0.3/0.6。
  - **植物生长**（`plant.rs:117-208`、`sim/farming.rs:389-460`、`plant.rs:294-330`）：`tick_plants` 只处理 `(tick % 2000) == (id_number mod 2000)` 的植物；每株植物取 `terrain.fertility`、`roofed`（有顶则天空光=0）、所在房间 `cell_temperature`、`day_percent`；`tick_long` 先 `check_make_leafless`（温度低于 `leafless_temperature(props, id_number)` 时：若 `die_if_leafless` 死亡，否则记录 `made_leafless_tick`，`plant.rs:53-59`、`211-225`）；生长季内且处于 Growing 阶段且不在休息时段（`resting(day_percent)`：夜间/清晨 `!(0.25..=0.8).contains(day_percent)` 停止生长，`plant.rs:160-162`）时 `growth += 1/(60000×grow_days) × fertility_factor × temperature_factor × light_factor × 2000`，四因子分别为 `fertility×sensitivity+(1-sensitivity)`、分段 `inverse_lerp`、`inverse_lerp(growMinGlow,growOptimalGlow,glow)`（`plant.rs:117-153`）；随后 `age += 2000`，超过寿命则每长 tick 掉 `ceil(0.005×2000)=10` HP（`plant.rs:10`、`180-208`）。太阳光由 `plant.rs:294-330` 的 `sun_glow(latitude, day_of_year, day_percent)` 计算（旋转太阳向量 + 季节倾角曲线），`sim/farming.rs:47-70` 的 `day_percent/day_of_year/outdoor_glow` 封装给 `tick`、植物、心情与光照使用；`Sim::tick` 每 tick 写入 `map.sky_glow`（`sim.rs:732-734`）。
  - **野生植物再生**（`sim/farming.rs:494-560`）：每 tick 取 `ceil(area × 0.0001)` 个按 `order_seed` 洗牌的行主序格；动态维护 `chance_from_density = Σ min(1, fertility×plant_density×fertility) / 肥沃格数`（每巡完一遍重算）；对每格先 `rng.chance(chance_from_density)`，再 `mtb_event_occurs(wildPlantRegrowDays, 60000, 10000)`，可走时调 `mapgen::spawn_wild_plant`；成功则 `refresh_path_grid()`。作者标注这仍是简化版（`sim/farming.rs:490-493`）。
  - **研究**（`research.rs:15-24`、`45-110`）：`ResearchGiver` 对每个 `ResearchBench` 检查 `usable`、是否可预约工作台与 `InteractionCell`、`should_skip`（无项目则 benches 为空）；`prioritized() = true`，`thing_priority = ResearchSpeedFactor`；工作阶段每 4000 tick 结算 `RESEARCH_POINTS_PER_SPEED = 0.00825` 点并给 `Intellectual` 经验 `0.1/tick`；`cost_factor(project_tech, researcher_tech)` 对高于研究者科技等级（上限 Industrial）的项目每级加半。

## 6. 关键数据模型与数据结构

- 数据模型（`health.rs:1-60`）：没有单一血条；`Health { hediffs: Vec<Hediff>, downed, dead }`；`Hediff { def, part: Option<usize>, severity, age_ticks, comps: HediffComps{initialized, severity_per_day, disappears_after, tend_ticks_left, tend_quality} }`。`BodyDef`/`BodyPartDef`/`HediffDef`/`DamageDef`/`PawnCapacityDef` 来自 `rimworld_defs/src/health.rs` 的 XML 类型化视图；身体部位有 `parent`、`coverage_abs`、`depth`、`groups`、`skin_covered/solid`、`hit_points`（可缩放 `health_scale`）。
- 部位与覆盖率：`coverage_of_not_missing_natural_parts` 从核心部位（`parent==None`）深度优先累加仍存在部位（含子树）的 `coverage_abs`（`health.rs:97-134`）；`summary_health_percent` 对每条 injury `v *= 1 - min(severity/(75*health_scale), 0.95)` 并 clamp 0.05..1（`health.rs:136-147`）；`not_missing_parts`、`part_health`、`part_efficiency`、`tag_efficiency`、`limb_efficiency` 构建四肢/器官效率（读 `sim.rs` 中 `health_interval` 与 `think` 的 temperature giver 时使用）。
- 能力（Capacity）：`HealthView::capacity(cap)` 取 `worker_level(cap)`，叠加每条 hediff 当前 stage 的 `cap_mods`（offset 累加、post_factor 连乘、set_max 取最小），`zero_if_cannot_be_awake` 在 `!can_be_awake()` 时归零，最后 clamp 到 Def 的 `min_value` 并四舍五入到百分位（`health.rs:571-593`）；`capable_of` 比较 `min_for_capable`；`can_be_awake` 要求 `Consciousness >= 0.3`（`health.rs:605-609`）；`should_be_downed` = 疼痛 ≥ 阈值 或 不能醒 或 不能移动（`health.rs:611-618`）；`should_be_dead` = 存在 severity ≥ `lethal_severity` 的 hediff、任一 `lethal_flesh` 能力丧失、核心部位效率 ≤ 0.0001、或总 injury severity ≥ `LETHAL_DAMAGE_PER_HEALTH_SCALE(150) * health_scale`（`health.rs:620-646`、`17`）。
- 伤害流程：`apply_damage`（`health.rs:773-922`）对应 `DamageWorker_AddInjury`：选部位（给定或按 `coverage_abs` 加权随机，`random_not_missing_part`，`health.rs:648-676`）、对非核心外部位做过杀随机防止一击必毁、按部位 `skin_covered/solid` 选择 hediff 定义（`hediff_for`，`health.rs:755-770`）、`can_merge` 的同类同部位伤合并 severity、部位 HP≤0 则 `destroy_part`（写入 `MissingBodyPart` 并删除子树 hediffs）、对伤及所有层的伤害再伤及外层父部位（文件头注明 armor/传播/特殊效果/stun/即时击杀保护/永久伤未建模，`health.rs:766-772`）。
- 周期逻辑：`health_interval`（`sim.rs:1033-1080`）在 60 tick hash 间隔做出血和温度伤（`temperature_givers`，`health.rs:1008-1085`：按环境温度与 `ComfyTemperatureMin/Max` 给冻伤/中暑等），600 tick hash 间隔做愈合；`hediff_interval`（`sim.rs:1084-1127`）调用 `health::health_interval`（`health.rs:1189-`）按 `delta` 推进出血、heal、comp 等，出血时在地面产生血迹 filth（`try_make_filth`）。`state_key`（`health.rs:924-952`）对 hediff 列表做结构化摘要，只有变化时才 `check_health_state`（`sim.rs:1164-1213`），后者更新 `move_capacity_factor`、downed/dead、downed 时掉东西/中断 job、恢复时切换爬行/行走成本。`die()` 生成尸体/掉落（`sim.rs:1132-1158`，`corpses: BTreeMap<ItemId, PawnId>`）。`health.rs:954-1006` 实现 `malnutrition_per_interval` 与 `adjust_severity`。
- 护甲：`health.rs:1132-1188` 定义 `Armor`/`ArmorLayer`；`sim.rs:974-1015` 的 `armor_of` 与 `damage_pawn_full`（`sim.rs:934-973`）在伤害入口按护甲做减伤/偏转（`DamageResult.deflected`）。
- 精读补充（`health.rs:193-590`、`773-922`、`954-1344`）：
  - 部位健康与效率：`part_health` 以 `max_health(part) - Σ injury.severity`（不低于 0；不可被摧毁部件至少 1），半偶舍入（`health.rs:193-211`）；`part_efficiency` 若父部件缺失则 0，否则 `frac = 1 - hp/max`，对“外层且有父”部件再做 `inverse_lerp(0.1, 1.0, frac)` 放大损失（`health.rs:213-229`）；`limb_efficiency(core, segment, digit, weight)` 对每个肢体核心乘上相连 segment 的效率、对 digit 按 `weight` 与均值混合，返回（平均效率，可用肢体比例）（`health.rs:281-333`）；`tag_efficiency_with` 支持“最佳部件权重”与 lerp 区间（`health.rs:238-279`）。
  - 能力计算（`worker_level`，`health.rs:492-569`）：`Consciousness` 由 `ConsciousnessSource` 效率减去疼痛惩罚（`lerp_double(0.1,1.0,0.0,0.4,pain)`，≥0.01 才扣），再以 0.2/0.2/0.1 的权重向 `BloodPumping/Breathing/BloodFiltration` 效率 lerp；`Moving` 若可用肢体比例 < 0.4999 直接 0，否则 `limb_efficiency × Pelvis × Spine × Breathing(0.2) × BloodPumping(0.2) × min(Consciousness,1)`；`Manipulation`/`Eating`/`Talking`/`Breathing`/`Sight`/`Hearing`/`Metabolism` 等同理（具体系数见源码）。`capacity(cap)`（`health.rs:571-593`）再叠加 hediff 当前 stage 的 `capMods`（`offset` 相加、`postFactor` 连乘、`setMax` 取最小），`zero_if_cannot_be_awake` 时归零，四舍五入到 0.01。
  - 疼痛与出血：`pain_total`（`health.rs:335-373`）= `Σ(stage.pain_offset + injury.severity*pain_per_severity/health_scale)` + 新鲜缺失肢体的 `max_health(part)*pain_per_severity/health_scale`，再连乘各 stage 的 `pain_factor`，clamp 0..1；`fresh_missing` 定义“缺失 ≤90,000 tick(1.5 天)、未包扎、非 Inside/非实心、父未缺失”（`health.rs:361-373`、`19`）。`bleed_rate(h)`（`health.rs:394-420`）：未包扎且未到停止时间（`BLEED_STOP_BASE_TICKS=90,000` + 按 severity 1..30 插值到 90,000）的软组织伤 `severity × bleed_rate × 部位 bleedRate × bleed_rate_factor`；新鲜缺失肢体类似。`bleed_rate_total` 再除以 `health_scale`（`health.rs:387-392`）。`tick_until_death_by_blood_loss` 用 `(1 - bloodLoss)/bleedRate*60000`（`health.rs:476-489`）。
  - 包扎（`tend`，`health.rs:1086-1130`）：在所有 `tendable_now` 的 hediff 中按 `tend_priority`（危及生命 stage 优先=1.0，否则 `max(bleed*1.5, 0.025)`）再按 severity 降序，用 `netsort::sort`（复刻 .NET 不稳定排序！）选第一个；`quality + rng.range_f32(-0.25,0.25)` 夹到 `[0, max_quality]`；`tend_ticks_left` 增加 `tend_ticks_full`（永久 tend 置 1）。`tendable_now`（`health.rs:430-445`）判定“可包扎且未处于重叠保护期”。
  - 温度伤（`temperature_givers`，`health.rs:1008-1085`）：安全区间 `comfy ± 10`；低于安全下限每 60 tick 增 `max(|ambient-safeMin|×6.45e-5, 0.00075)` 的 Hypothermia severity；高于上限用 7 点折线 `OVERAGE_CURVE=(0→0,25→25,50→40,100→60,200→80,400→100,4000→1000)` 算超量后 `×6.45e-5` 下限 `0.000375` 增 Heatstroke；恢复条件为进入 comfy 区间后 `severity -= clamp(severity×0.027, 0.0015, 0.015)`；低温下 Hypothermia severity >0.37 且气温 <0°C 时以 `0.025×severity` 概率给某 `frostbite_vulnerability>0` 部件冻伤（按该值加权随机），随后 `sim.rs:1066-1074` 给该部位造成 `ceil(hp×0.5)` 的 Frostbite 伤害。
  - 健康周期（`health::health_interval`，`health.rs:1189-1344`）：Hediff `age_ticks += delta`；首次 tick 时掷 `disappears_after`（`range_inclusive`）与 `severity_per_day`（base + `range_f32` 并可被 `reverse` 取反）；200-tick comp 间隔推进 `severity_per_day × 0.0033333`；600-tick heal 间隔对随机一条 injury 减 `per_day(卧躺 12+床加成，否则 8) × health_scale × 0.01`，已包扎者另减 `8×lerp(0.5,1.5,tendQuality)×health_scale×0.01`；出血 ≥0.1 时按 `bleed×body_size×(躺 0.0004/站 0.004)×delta` 掷是否滴血；60-tick bleed 间隔对 `BloodLoss` 做 `change = bleed≥0.1 ? bleed×0.001 : -0.0003333` 的 severity 调整；最后移除 severity≤0 的 hediff（保留 `MissingPart`）。`malnutrition_per_interval(id_number)`（`health.rs:954-960`）用 `Rand::value_seeded(id ^ 0x0026_EF7A)` 得 `0.0011325×(0.8+0.4t)`（注释：0.453/天，按 id 在 0.8–1.2 缩放）。
  - 护甲结算（`apply_armor`，`health.rs:1161-1180`）：`r = max(rating - penetration, 0)`，掷 `roll = rng.value()`；`roll < r×0.5` 则伤害清零；`roll < r` 则伤害减半（`round_random`）且若类别为 Sharp 变钝器；否则不变；`apply_damage` 从外向内遍历护甲层，每层先掷掉 `dmg×0.25`（服装耐久不建模），再调 `apply_armor`；随后算自然护甲；若变钝器则替换 DamageDef 为 `Blunt`（`health.rs:824-853`）。
  - 过杀保护（`health.rs:857-868`）：外层非核心部位若 `dmg >= hp`，按 `(dmg-hp)/maxHealth` 在 DamageDef 的 `overkill_pct_to_destroy_part` 区间内插值掷概率，未命中则把伤害压到 `hp-1`，避免轻伤一击断肢；`harm_all_layers_until_outside` 的 DamageDef 会从 Inside 层向上对父部位也加伤（`health.rs:889-921`）。

### 4.7 近战与远程战斗

- 近战（`combat.rs`）：`melee_verbs(defs, race)` 展开种族 `tools` × `capacities` × `maneuvers`，得到 `MeleeVerb { tool, damage, power, cooldown_seconds, chance_factor, armor_penetration, linked_group, ensure_usable }`（`combat.rs:13-50`）。`Attacker` 以 `pawn_stat_with_capacities` 计算 `MeleeDamageFactor`、`MeleeCooldownFactor`；`group_efficiency` 取工具关联身体部位组中未缺失部位的平均效率（`ensure_usable` 下限 0.4）（`combat.rs:52-100`）；`initial_weight` 用 DPS × 额外选择因子选动词（`combat.rs:102-165`）；`dodge_chance`（`combat.rs:167-`）计算闪避。`sim/combat.rs` 的 `melee_tick`、`melee_interval`、`melee_swing_with` 推进挥砍冷却、命中判定、产生 `Swing { attacker, target, damage, part, ... }` 供 `Sim::damage_pawn_*` 使用；`Sim::take_swings()` 取出供前端播放动画（`sim.rs:223-224`）。
- 远程（`ranged.rs` / `sim/ranged.rs`）：`ranged.rs` 是纯公式与几何库：`weapon_hit_factor`（按距离 3/12/25/40 四段 `accuracy` 插值，clamp 0.01..1，`ranged.rs:105-120`）、`shooter_hit_factor`、`shot_distance`、`line_of_sight`（`ShotMap` trait 抽象遮挡，沿格步进，`ranged.rs:139-187`）、`lean_sources` 与 `find_shoot_line`（允许从掩体探身射击，`ranged.rs:209-282`）、`covers`（求射手与目标之间掩体覆盖率与 `CoverInfo`，`ranged.rs:284-355`）、`ShotReport`/`hit_report`（综合武器精度、射手精度、目标体型/掩护/黑暗/天气等因子，`ranged.rs:357-444`）、`decide_shot`（`ShotAim`，成功/偏射/误伤友军/毁坏目标，`ranged.rs:518-565`）、`miss_wild`（`ShootLine.ChangeDestToMissWild`，`ranged.rs:494-516`）、`launch_destination`、`starting_ticks`、`intercept_distance_factor`、`seconds_to_ticks`（`ranged.rs:567-600`），以及 `Stance`/`StanceKind`（预热、冷却、连发）、`Projectile { origin, destination, ticks_to_impact, ... }`（`ranged.rs:602-740`）。
- 运行时（`sim/ranged.rs`）：`try_start_cast` 在目标通过射界/射程/冷却检查后开始 warmup（`sim/ranged.rs:457-504`）；`stance_tick` 推进 stance，`warmup_complete` 后 `try_cast_next_burst_shot`（`sim/ranged.rs:505-614`）；`try_cast_shot` 调用 `hit_report`、`decide_shot` 生成投射物（`sim/ranged.rs:630-759`）；`tick_projectiles` 每 tick 推进并按 `projectile_interval` 用哈希分桶做碰撞检查（`sim/ranged.rs:760-819`）；`check_free_intercept_between`/`check_free_intercept` 检查飞行路径上的自由拦截（误伤其他 pawn 或墙），`impact_something`/`impact` 结算伤害（`sim/ranged.rs:820-1050+`）。敌对判定 `hostile(a,b)` 目前较简化（`sim/ranged.rs:125-140`）。`docs/status.md:57` 列 “melee, drafting, ranged attacks with warmup, cover, projectiles and cooldown”。
- 说明：`ranged.rs` 测试包含位级固定用例（`distance_factors_match_recorded_bits`、`seeded_hit_matches_recorded_bits`、`seeded_wild_miss_matches_recorded_bits`、`seeded_cover_miss_matches_recorded_result` 等，`ranged.rs:742-880`），`[归纳]` 说明这些公式是按原游戏浮点行为录制的，并非通用近似。
- 精读补充（`sim/combat.rs:1-258`、`combat.rs:102-180`、`sim/ranged.rs:505-760`、`960-1050`）：
  - 近战 job 是“跟随+攻击”两段：`melee_tick` 仅推进移动（`sim/combat.rs:46-49`）；`melee_interval` 在 pawn 的 interval 上决定是否重寻路（目标移动则 `!heading`）或是否挥砍（`touching && t >= stance_until`）（`sim/combat.rs:59-140`）。`touching` 用 `melee_touch`（相邻且对角时至少一侧可走，`sim/combat.rs:249-258`）。
  - 挥砍 `melee_swing_with`（`sim/combat.rs:148-239`）：先算所有动词的 `final_weights`、伤害、冷却、`hit_chance`；**先掷一次 `rng.chance(0.04)` 的“地形工具”判定（结果不直接用）**，再 `random_element_by_weight(&weights)` 选动词——这是为对齐原游戏抽签次数（`sim/combat.rs:177-180`）；目标不可移动或偷袭时命中率视为 1.0；命中后计算 `dodge_chance` 再判闪避；伤害调用 `damage_pawn_full(..., None, Some(PartDepth::Outside))`（只打外层部位，`sim/combat.rs:219-226`）；冷却写 `stance_until = tick + cooldown`（`sim/combat.rs:236`）；每次挥砍 `last_swings.push` 供前端 `Sim::take_swings()` 取走（`sim/combat.rs:237-244`）。
  - 远程射击的爆发姿态（`sim/ranged.rs:505-613`）：`stance_tick` 每 tick 递减 `ticks_left`；`Warmup` 期间若目标丢失/死亡/无射界则取消；warmup 完成 `warmup_complete` 给 `Shooting` 经验（按 `warmup_time + cooldown*RangedCooldownFactor + (burst_shot_count-1)*ticks_between_burst_shots/60` 的周期 × 敌对/非敌对倍率）并设 `burst_shots_left`；`try_cast_next_burst_shot` 若还有弹则设 `ticks_between_burst_shots + 1` 的 `Cooldown` 姿态，否则设 `seconds_to_ticks(cooldown * factor)` 的冷却；`verb_tick` 在 job 之后（`sim.rs:845`）递减 `ticks_to_next_burst_shot` 并触发下一发。
  - `try_cast_shot`（`sim/ranged.rs:630-759`）：再次求 `shoot_line`（`stop_burst_without_los` 时无射界即停火）；用 `pawn_draw_pos` 得带 id 抖动的高度；`TargetFacts { cell, body_size, standing }`；`hit_report` 得 `ShotReport`，`decide_shot` 返回 `ShotAim::Hit/Wild(cell)/Cover(c)` 与 `HitFlags`（是否允许误伤非目标 `can_hit_non_target_pawns`）；`launch_destination(used_cell)` 给落点加随机偏移；`starting_ticks(origin,destination,speed)` 向上取整至少 1 tick；生成的 `Projectile` 用 `map.allocate_item_id().0` 作为 `id_number`（让弹道相位与物品 id 共用计数，`sim/ranged.rs:713-730`）。
  - 命中结算（`impact_something`，`sim/ranged.rs:960-1006`）：若 `used` 是目标 pawn 且 `can_hit_pawn` 通过，进一步对“目标倒地/躺下且水平距离平方 ≥20.25（4.5 格）”有 50% 概率判定未命中；否则对落点格上的 pawn 用 `rng.shuffle` 后逐个按 `0.5×clamp(bodySize,0.1,2.0)`（倒地/躺下且远距离再 ×0.5；非敌对射手再乘 `intercept_distance_factor(origin,pos)`）的概率拦截，首个通过者吃伤害，否则 `impact(None)`；`impact`（`sim/ranged.rs:1013-1060+`）先 `impact_clamor`，再对 `damageAmountBase × RangedWeapon_DamageMultiplier`（半偶舍入）和 `armorPenetrationBase × RangedWeapon_ArmorPenetrationMultiplier` 调 `damage_pawn_full(..., None, None)`，最后 `notify_damage_taken`。
  - `combat.rs` 的 `Attacker::damage_amount` = `power × group_efficiency × MeleeDamageFactor`、`cooldown_seconds` = `cooldown × MeleeCooldownFactor`（`combat.rs:90-100`），`initial_weight` 的 DPS 使用 `damage/cycle` 并在 `armor_penetration<0` 时以 `damage×0.015` 代替（`combat.rs:102-165`）；`dodge_chance`（`combat.rs:167-180`）以目标 `MeleeDodgeChance` 为基础、体型/移动限制调节。

### 4.8 其它 AI：Wander、Manhunter、动物

- `cell_finder.rs` 提供 `MapView`、`Wanderer`、`random_wander_dest_for`、`colony_wander_root`、`try_find_random_reachable_nearby_cell`、`try_random_closewalk_cell_near`、`spot_to_stand_during_job`、`IngestionSpotOrder`（“持久化”的进食站位洗牌顺序，保存在 `Sim.ingest_order` 并进存档）等（`cell_finder.rs:15-351`、`save.rs:52`），被 `think_idle` 与 `JobGiver_Wander*` 使用。
- `WanderColony/WanderAnywhere/WanderCurrentRoom` 的差别在 `WanderRoot::Colony` 与 `Own`（`think.rs:394-427`）；`GetRest` 走 `rest.rs` 的 `find_bed_for` / `find_ground_sleep_spot` / `rest_effectiveness` / `assignment_for`（时间表 24 小时间隔，`sim.rs:3475` 附近读取）；`GetFood` 在 `food.rs`：`best_food_source`、`get_food_priority`、`spot_to_chew_standing_near`、`will_ingest_stack_count`（`think.rs:25-28`）；进食 job `Ingest{stage}` 是 `Goto→PickUp→Chew→Finalize` 的阶段机，咀嚼时长由 `EatingSpeed` 缩放（`sim.rs:2318-2576`）。
- 动物：`default_update_rate=15`；`wild_animal_spawner_tick`、`predation.rs`、`hunting.rs`、`wildlife.rs` 负责游荡/吃草/捕食/离图；`JobKind::PredatorHunt`、`ExitMap`、`IngestInPlace` 等。

## 6. 关键数据模型与数据结构

- 核心类型与字段（精选）：
  - `Sim`（`sim.rs:138-249`）：`defs: Arc<GameDefs>`、`map: Map`、`path_grid`（派生）、`pawns: Vec<Pawn>`、`next_pawn_id`、`tick: u64`、`job_defs`（派生）、`wander`、`colonist_mood_offset`、`rng: Rand`、`projectiles: Vec<Projectile>`、`reservations`、`destinations`、`next_job_id`、`regions`（派生）、`ingest_order`、`use_work_priorities`、`enroute`、`latitude/longitude/start_day_of_year`、`outdoor_temperature`、`climate`、`room_temps`、`steady_*`、`room_signatures`、`queued_roof_rooms`、`roof_collapse`、`light_key`、`last_swings`、`wild`、`corpses: BTreeMap<ItemId,PawnId>`、`power: PowerGrid`、`research: ResearchState`、`joy_cache`、`bill_stacks: Mutex<BillStacks>`、`recipe_filters`、`stored_counts: BTreeMap<DefId<ThingDef>, i32>`、`forced_chew_spots`、`work_query/work_query_out`。`bill_stacks` 用 `Mutex` 是历史遗留：`WorkGiver` 的 `JobEnv` 拿到 `&self` 的不可变上下文同时要改账单冷却（`sim.rs:239-242`、`cook.rs:42-53`），`[归纳]` 是单一所有权下的内部可变性权宜。
  - `Map`（`map.rs:334-430`）：`terrain: Grid<DefId<TerrainDef>>`、`buildings: Grid<Option<DefId<ThingDef>>>`、`building_stuff: Grid<Option<...>>`、`items: Vec<Item>`+`next_item_id`、`structures: Vec<Structure>`、`constructibles: Vec<Constructible>`、`doors: Vec<Door>`、`plants: Vec<Plant>`+`plant_grid`、`storage: Storage`、`growing: Vec<GrowingZone>`、`home: Grid<bool>`、`filth_in_home`、`roofs/natural_roofs/build_roof`、`mine/remove_floor/smooth_floor/smooth_wall_designations: Vec<Cell>`、`cut_designations/harvest_designations`、`hunt_designations`、`mined: Vec<(Cell,i32,f32)>`、`item_meta`、`sky_glow`、`light: Option<Grid<LightCell>>`（`#[serde(skip)]`）、`structure_revision/terrain_revision/plant_revision/roof_revision`。
  - `Item`（`map.rs:26-60`）：`id, def, position, stack_count, thickness, grow_tick, rot, id_number, hit_points, disappear_after, forbidden`；相关纯函数 `blend_hit_points`（合并堆 HP 的按数量加权上取整）与 `blend_rot`（按数量比例线性插值）用于堆叠合并。
  - `Structure`（`map.rs:222-250`）：`id, def, stuff, footprint: Footprint, owners, fuel, id_number, edifice, power: StructurePower`。
  - `Door`（`map.rs:151-215`）：`cell, open, ticks_since_open, ticks_until_close, last_friendly_touch, ticks_to_open, close_delay, id_number, powered`，方法 `slows_pawns/must_wait/open_door/will_close_soon` 忠实实现门行为。
  - `Constructible`（`map.rs:96-145`）：`id, stage(Blueprint|Frame), building: Buildable(Thing|Floor), stuff, position, rotation, size, resources: Vec<(DefId<ThingDef>,u32)>, work_done`。
  - `GameDefs`（`rimworld_defs/src/typed.rs:3362-3391`）：`terrain, things, pawn_kinds, jobs, think_trees, needs, work_types, work_givers, stats, bodies, body_parts, hediffs, damages, capacities, maneuvers, biomes, thing_categories, research, joy_givers, recipes, special_filters, joy_kinds, thoughts, mental_breaks, mental_states, expectations, raw: DefDatabase`。`DefTable<T>` 是 `Vec<Def>` + `HashMap<String, usize>`（`database.rs:19-38`），保持 XML 加载顺序以复刻“遍历顺序影响抽签/排序”的行为。
  - `DefId<T>`（`typed.rs:18-60`）：类型化索引句柄，serde 存 table 下标（`serialize_u32`）；`from_index` 注明仅供测试/工具。另有 `DefTable::id(def_name) -> Option<DefId<T>>` / `id(...).expect(...)`。
- 容器选型：顺序敏感处用 `Vec`（items/structures/pawns/plants/doors）；有序映射用 `BTreeMap`（`stored_counts`、`item_meta`、`corpses`、`skills.levels`、bill stacks、`think_data`）；查找用 `HashMap`（Def table、plant_index、region 临时表）；随机索引列表用 `Vec`+`rng.range`；`VecDeque` 用于 path 与 region BFS。`[归纳]` 全部避开 hash 迭代顺序影响模拟结果的用法（BTreeMap 迭代有序，HashMap 只做按 key 查找），是确定性的重要一环。
- 枚举：`JobKind`、`JobEvent`、`Target`、`RegionType`、`Rot4`、`ConstructStage`、`Buildable`、`LocomotionUrgency`、`TimeAssignment`、`NeedKind`、`HungerCategory`、`RestCategory`、`JoyCategory`、`ZoneKind`、`OrderDesignator`、`ThingRef`、`PowerAction`、`StanceKind`、`ShotAim`、`MentalBreakIntensity` 等。
- 内存布局：AoS 结构体（`Vec<Pawn>`、`Vec<Item>`），热路径按 cell 访问的数据才是 SoA 的 `Grid<T>`（地形、寻路代价、屋顶、房间索引、光照）。`[归纳]` 这样既保留“列表顺序即原游戏处理顺序”的可读性，又避免 Full ECS 的复杂性；代价是大 `Pawn` 结构在缓存上不友好、增加字段需同步 serde `default`。

### 6.1 核心数据结构字段表（精读后核对）

**表 A：`Pawn`（`crates/rimworld_sim/src/pawn.rs:56-165`，AoS，`Vec<Pawn>`，按 id 线性查找）**

| 字段 | 类型 | 语义 | 布局/容器要点 |
|---|---|---|---|
| `id` | `PawnId(u32)` | 实体 id，单调分配（`next_pawn_id`） | 与 `id_number` 分离：`id` 是本模拟身份，`id_number` 是原游戏 `thingIDNumber`，用于 hash 错峰 |
| `name` / `kind` / `race` | `String` / `DefId<PawnKindDef>` / `DefId<ThingDef>` | 名称、pawn 类型、种族 Def | Def 用索引句柄，节省字符串 |
| `position` | `Cell { x: i32, z: i32 }` | 权威格坐标（站立/离开中） | 渲染不持有权威位置；`step.to` 表示正在去的格 |
| `move_costs` / `base_move_speed` / `move_glow_curve` | `MoveCosts{f32,f32}` / `f32` / `Vec<(f32,f32)>` | 当前每格移动 tick、基础速度、光照曲线（`StatPart_Glow`） | 每 tick `refresh_move_costs` 重算，曲线来自 Def 数据 |
| `step` | `Option<Step{to, cost_left, cost_total}>` | 当前正在走的格与剩余代价 | `visual_position` 插值来源；`serde` 保存 |
| `path` | `VecDeque<Cell>` | 剩余路径格（不含当前步） | `pop_front` 取下一格；重寻路时整体替换 |
| `destination` | `Option<Cell>` | 最终目的格（保留至到达后清空） | 用于“路径阻断时重寻路”与 `claimed_cell` |
| `job` | `Option<Job>` | 当前 job（`JobDef` + `JobKind` + `forced` + `urgency` + `start_tick`） | 无 job 时下一 interval 会思考 |
| `job_id` | `u64` | 每次 `start_job` 递增，预留按它清理 | 与 `Sim.next_job_id` 对应 |
| `target_queue` / `target_queue_b` / `count_queue` | `Vec<ItemId>` / `Vec<ItemId>` / `Vec<u32>` | job 的目标队列/原料队列/数量（原 `targetQueueA/B/countQueue`） | 随 Pawn 进存档；账单原料靠它跨 tick 保持 |
| `think_tree` / `think_trail` | `Option<DefId<ThinkTreeDef>>` / `Vec<String>` | 种族主思考树、上次成功的节点路径（调试/override 比较） | 每次思考 write-back |
| `needs` | `Needs { list: Vec<Need>, rates, joy }` | 食物/休息/娱乐需求（按 `NeedDef.listPriority` 排序） | 150 tick hash 间隔更新 |
| `skills` | `Skills { levels: BTreeMap<String,i32>, xp, xp_today, passions, last_midnight_reset }` | 技能与经验 | BTreeMap 保证确定性遍历 |
| `health` | `Health { hediffs: Vec<Hediff>, downed: bool, dead: bool }` | 伤病/部位状态 | 无血条；部位索引到 `BodyDef.parts` |
| `mood` / `mind` | `Option<MoodState>` / `MindState` | 心情（仅 humanlike 有 `Some`）、精神崩溃与 `think_data` | `MoodState` 带多个 `#[serde(skip)]` 派生缓存 |
| `timetable` | `Option<Vec<TimeAssignment>>` | 24 小时时间表（None=默认 22–05 睡眠） | 决策权重与排程依据 |
| `carried` / `carried_pawn` / `carried_by` | `Option<Carried>` / `Option<PawnId>` / `Option<PawnId>` | 手持物品、背着的倒地 pawn、被谁背着 | 涉及搬运/救援/载重 |
| `work` | `Option<WorkSettings>` | 工作优先级（非殖民者为 None） | `Vec<i32>` 按 WorkType 下标 |
| `equipment` / `stance` / `stance_until` | `Option<Equipped>` / `Option<Stance>` / `u64` | 武器与射击姿态；门等待等冷却截止 tick | 忙碌（stance 存在）时 `tick()` 不驱动 job |
| `update_rate` / `tick_delta` | `u32` / `u32` | 相机分频 1–15 与已累积 tick | `interval_part` 用 |
| `apparel` / `id_number` / `drafted` / `filth` / `owned_bed` / `stat_overrides` | 混合 | 服装、哈希号、征召、脚底污物、床位、调试属性覆盖 | 服装护甲参与 `armor_of` |

**表 B：`Map`（`crates/rimworld_sim/src/map.rs:334-430`，AoS 列表 + 稠密 SoA 网格）**

| 字段 | 类型 | 语义 | 容器/布局要点 |
|---|---|---|---|
| `terrain` | `Grid<DefId<TerrainDef>>` | 每格地形 | 行主序 `z*width+x`，`Grid<T>` 单 `Vec<T>` |
| `buildings` / `building_stuff` | `Grid<Option<DefId<ThingDef>>>` | 每格建筑及材质（天然岩也走这里） | 一格最多一个 `isEdifice` 建筑 |
| `items` / `next_item_id` | `Vec<Item>` / `u32` | 地面物品（含污物、蓝图掉落物、尸体） | 保持生成顺序；id 单调 |
| `structures` | `Vec<Structure>` | 已建成建筑（墙/门/家具/工作台/电网元件） | 生成顺序 = 绘制/遍历顺序 |
| `constructibles` | `Vec<Constructible>` | 蓝图与框架 | `stage: Blueprint/Frame`、`resources`、`work_done` |
| `doors` | `Vec<Door>` | 门（独立于 `structures` 以按顺序 tick） | 生成顺序即 `tick_doors` 顺序 |
| `plants` / `plant_grid` / `plant_index` | `Vec<Plant>` / `Grid<Option<ItemId>>` / `HashMap<ItemId,usize>` | 植物列表、格→植物、id→下标（`#[serde(skip)]` 读档重建） | 行 `plant_index` |
| `storage` / `growing` / `growing_at` | `Storage` / `Vec<GrowingZone>` / `Grid<Option<usize>>` | 仓库区与种植区 | 区域删除后留空条目保持下标稳定 |
| `home` / `filth_in_home` | `Grid<bool>` / `Vec<ItemId>` | 居住区标记与区内污物列表 | `ListerFilthInHomeArea` |
| `roofs` / `natural_roofs` / `build_roof` | `Option<Grid<...>>` | 已建屋顶、天然屋顶(1薄/2厚)、待建屋顶区 | `Option` 延迟分配，省空图内存 |
| `*_designations` | 多个 `Vec<Cell>`/`Vec<ItemId>`/`Vec<PawnId>` | 采矿/拆建/平滑/移除地板/砍/收/狩猎/开关等命令标记 | 保持命令顺序；读档时 `mine_designations.reverse()`（save.rs:209-213） |
| `item_meta` | `BTreeMap<ItemId, ItemMeta>` | 熟食原料、食物中毒概率/原因 | 有序 map 便于确定性 |
| `under_terrain` | `Option<Grid<Option<DefId<TerrainDef>>>>` | 地板下方原地形 | 铺/拆地板可还原 |
| `mined` | `Vec<(Cell,i32,f32)>` | 受损岩石 HP 与产出累计 | 稀疏列表 |
| `sky_glow` / `light` | `f32` / `Option<Grid<LightCell>>`（`serde(skip)`） | 本 tick 天空亮度、灯光网格（派生） | 读档后由 `refresh_light` 重建 |
| `*_revision` | `u64` | `structure_revision/terrain_revision/plant_revision/roof_revision` | 前端据此判断是否重建网格/精灵 |

**表 C：`Health`/`Hediff`、`MoodState`、`Reservation`、`Destination`（跨 crate 核心记录）**

| 结构 | 字段（类型） | 语义与要点 | 锚点 |
|---|---|---|---|
| `Hediff` | `def: DefId<HediffDef>`, `part: Option<usize>`, `severity: f32`, `age_ticks: i64`, `comps: HediffComps` | 一条状态/伤病可挂在具体部位；`HediffComps { initialized, severity_per_day, disappears_after, tend_ticks_left, tend_quality }` 在首次 tick 时掷定 | `health.rs:30-55` |
| `Health` | `hediffs: Vec<Hediff>`, `downed: bool`, `dead: bool` | 派生状态（downed/dead）缓存，由 `check_health_state` 在 `state_key` 变化后重算 | `health.rs:57-61`、`sim.rs:1164-1213` |
| `MoodState` | `level: f32`, `memories: Vec<Memory>`, `situational: Vec<Situational>`(skip), `situational_dirty`(skip), `instant_cache`(skip), `last_light_tick`, `last_outdoor_tick`, `observe_in`(skip) | 记忆按获得顺序；情境缓存/瞬时缓存是派生状态不存档，读档后惰性重建（`save.rs:133-152` 清空） | `mood.rs:121-139` |
| `Memory` | `def`, `stage: usize`, `age: i32`, `mood_power_factor`, `mood_offset`, `permanent`, `duration_override` | 记忆按 `def.duration_ticks()` 过期；合并/堆叠由 `gain_memory` 处理 | `mood.rs:34-60` |
| `Reservation` | `claimant: Claimant{pawn, has_faction}`, `job: JobId`, `target: Target`, `max_pawns: i32`, `stack_count: i32` | 普通预留行；`Target` 枚举 5 种（Item/Cell/Ceiling/Floor/Pawn）；`stack_count=-1` 表整堆 | `reservation.rs:27-67` |
| `Destination` | `cell: Cell`, `pawn: PawnId`, `job: Option<JobId>`, `obsolete: bool` | job 结束后 `job=None` 但行保留，被新目标替换才淘汰 | `reservation.rs:251-266` |
| `Region` / `Link` | `Region{ id, kind, extents: Rect, cell_count, links: Vec<usize> }`；`Link{ regions: [Option<RegionId>;2] }` | 区域只存包围盒/计数/链接；cell 列表由 `cells()` 经 `grid` 过滤或保存列表（见 `region.rs:478-485`） | `region.rs:93-117` |
| `RoomTemps` | `temps: Vec<f32>`, `cycle: Vec<usize>`, `data: Vec<RoomData>`, `roof_revision: Option<u64>` | 按房间索引；`RoomData` 存格数/是否门房/是否室外/无顶比例/薄顶比例/`equalize` 墙外采样格（洗牌后） | `sim/temperature.rs:26-46` |
| `PowerNet` | `transmitters: Vec<ItemId>`, `traders: Vec<ItemId>`, `batteries: Vec<ItemId>`, `cells: Vec<Cell>` | 每个电网列出输电/耗电/电池建筑与占用格；`PowerGrid { nets, pending: Vec<PowerAction>, children: BTreeMap<ItemId, Vec<ItemId>> }` | `sim/power.rs:34-66` |
| `SaveGame` | 30+ 字段（见 §9） | 只存权威状态；派生（path_grid/regions/job_defs/recipe_filters/stored_counts/light）不存或重建 | `sim/save.rs:40-90` |

**表 D：容器选型与理由（归纳自源码）**

| 场景 | 选用结构 | 理由 | 反例/代价 |
|---|---|---|---|
| 地形/建筑/屋顶/光照等按格查询 | `Grid<T>`（`Vec<T>` 行主序，`grid.rs:107-160`） | O(1) 索引、缓存连续、可直接 serde | 整图重建成本；`Option<Grid<...>>` 才按需分配 |
| 顺序敏感实体（物品、建筑、植物、pawn、门） | `Vec<T>`，保序遍历/处理 | 原游戏同类列表顺序影响抽签、门 tick、装备覆盖等 | 删除需 `retain`/`remove`，O(n)；查找 O(n) |
| Def 表与 id 索引 | `Vec<Def>` + `HashMap<String, usize>`（`database.rs:19-38`） | 下标稳定（`DefId`）、按名查询 O(1) | 加载顺序必须固定（`files.sort()`） |
| 需要确定性遍历的映射 | `BTreeMap`（`stored_counts/item_meta/corpses/skills/think_data/bills`） | 键有序，遍历可复现 | 比 HashMap 慢、键需 `Ord` |
| 路径/区域队列 | `VecDeque<Cell>`、`VecDeque<RegionId>` | FIFO BFS 顺序即结果顺序 | — |
| 预留/目标/电网/房间等小表 | `Vec<Row>` 线性扫描 | 规模小、规则直白、顺序可对拍 | 大量单位时 O(n²) 风险（§8、§12） |
| 优先级搜索前沿 | 自建 4 叉最小堆 `Frontier`（`path.rs:214-266`） | 与游戏堆 sift 规则一致，平局顺序一致 | 非 std `BinaryHeap` 的堆序会不同 |

## 7. 架构范式与解耦机制

- 范式占比 `[归纳]`：
  - 数据驱动（XML Def 解释 + 类型化视图）约 25%：`rimworld_defs` 把 `ThingDef/TerrainDef/ThinkTreeDef/WorkGiverDef/...` 从 XML 读出来，`rimworld_sim` 里地形可走性、移动成本、工作类型与 giver 顺序、思考树结构、健康定义、配方等都由数据决定。
  - 面向对象“实体-系统”的混合（非 ECS）：`Sim` 是协调者，`sim/*.rs` 是 `impl Sim` 上的过程式系统模块（约 50 个 `sim/xxx.rs`），`JobKind` + stage 枚举是状态机。
  - ECS 仅存在于 `rimworld_app`：Bevy 的 `Resource`（`SimState/SimSpeed/Selection/DesignatorManager/FloatMenuState/MainTabs/UiFrame/UiInput/PointerClicks/CameraIntent` 等）、`Component`（`PawnView/ItemView/CarriedView/HeadSprite` 等）与 Schedule/SystemSet。
  - 事件总线：无。用命令（`Command`）、事件枚举（`JobEvent`）、延迟动作队列（`PowerAction`）与共享可变状态。
  - 插件钩子：无通用 Mod 插件；但 `ThinkNode_SubtreesByTag` + `insertTag/insertPriority` 是原游戏的数据级“树插入”挂点（`think.rs:327-340`、`rimworld_defs/src/think.rs:82-100`）；`WorkGiver` trait 的 `work_giver_for` 工厂按 `giver_class` 字符串匹配（`think.rs:820-1070+`），是“用类名做数据驱动分发”的扩展点，新 giver 只需实现 trait 并加一条 `match`。
- 解耦机制：
  - 模拟与表现：`rimworld_sim` 编译期不依赖 Bevy（`crates/rimworld_sim/Cargo.toml`）；前端只读 `&Sim` 并调用 `Sim::apply`、`Sim::set_update_rate`、`Sim::debug_*`、`Sim::save/load` 等白名单接口；渲染用 `Pawn::visual_position()`、`Map` 的 revision 号决定是否重建贴图（`view.rs:1-6`、`view.rs:158-195`）。
  - 输入设备无关：`CameraIntent { pan_screen, zoom, zoom_anchor }` + `PointerClicks` 资源由 `mouse_input/keyboard_input` 生产，`apply_camera_intent` 单点应用（`camera.rs:38-100`）；脚本回放经 `ScriptPlugin` 在 `PreUpdate` 注入同样资源（`script.rs:242-260`），未来触屏只需加一个生产者。
  - UI 自绘层：不依赖 Bevy UI 节点树，而是 `UiFrame` 收集绘制矩形与命中区域，`UiSet::{Begin,Widgets,End}` 三阶段；`begin_frame` 清帧→所有 widget 系统按 `.chain()` 顺序（float menu→architect→work tab→schedule tab→gizmo→inspect→colonist bar→designator mouse→map float menu）处理输入与绘制→`end_frame/render_frame`（`ui/mod.rs:633-711`）。`Painter` 支持按 layer 排序的纹理/文字批绘制（`ui/mod.rs:242-260`）。
  - 系统分层顺序（`Update`）：`CameraInputSet`（`mouse_input→keyboard_input→apply_camera_intent` `.chain()`，`camera.rs:93-100`）→ `UiSet::{Begin→Widgets→End}` `.after(CameraInputSet)`（`ui/mod.rs:678-683`）→ `DesignatorSet.after(UiSet::End)`（`ui/designator.rs:722-733`）→ `SelectSet.after(DesignatorSet)`（`ui/select.rs:497-513`）→ `InteractSet.after(DesignatorSet).after(SelectSet)`（`interact.rs:33-62`）→ `architect::low_priority_map_clicks.after(DesignatorSet).before(SelectSet)`（`ui/mod.rs:705-710`）；`AutoTest` 注入点击 `.after(CameraInputSet).before(UiSet::Begin)`（`autotest.rs:40-47`）；`ScriptPlugin` 在 `PreUpdate` `.after(InputSystems)`（`script.rs:245-250`）；模拟本身只在 `FixedUpdate` 的 `tick_sim` 中推进（`main.rs:152`），与渲染帧率解耦。
  - 为什么这样分：`[归纳]` 这样使同帧内“相机先吃掉鼠标 → UI 先命中（最上层优先）→ 地图设计器/选择器 → 快捷键调试” 的 `Update` 管线天然按 RimWorld 的输入优先级工作，同时模拟只在固定步长推进，便于 1x/3x/6x 与暂停。

### 7.1 应用层 SystemSet 依赖表（源码核对）

| 阶段/集合 | 注册位置 | 顺序约束 | 包含系统（节选） |
|---|---|---|---|
| `PreUpdate` 脚本注入 | `script.rs:245-250` | `.after(bevy::input::InputSystems)` | `apply_keys` 等把脚本帧转成键鼠状态 |
| `CameraInputSet` | `camera.rs:83-100` | `(mouse_input, keyboard_input, apply_camera_intent).chain()` | 写 `CameraIntent`/`PointerClicks`，更新相机 |
| `UiSet::Begin` | `ui/mod.rs:678-685` | 在 `CameraInputSet` 之后 | `begin_frame` 清空 `UiFrame` |
| `UiSet::Widgets` | `ui/mod.rs:686-702` | `.chain()`（同帧固定顺序，顶层优先） | `messages_ui → float_menu_ui → main_buttons_ui → architect_ui → work_tab_ui → schedule_tab_ui → gizmos_ui → inspect_ui → colonist_bar_ui → designator_mouse_ui → map_float_menu` |
| `UiSet::End` | `ui/mod.rs:704` | `(end_frame, render_frame).chain()` | 批绘制 UI 帧并结算命中 |
| `DesignatorSet` | `ui/designator.rs:722-733` | `after(UiSet::End)`；内部 `(designator_input, designator_preview).chain()` | 处理当前设计器点击/拖拽与预览 |
| 低优先级地图点击 | `ui/mod.rs:705-710` | `after(DesignatorSet).before(SelectSet)` | `architect::low_priority_map_clicks` |
| `SelectSet` | `ui/select.rs:497-520` | `after(UiSet::End)` 且 `.after(DesignatorSet)`；内部 `map_selection → draw_designations → draw_brackets → render_world` 链 | 框选/点选与选中标记 |
| `InteractSet` | `interact.rs:33-62` | `after(DesignatorSet).after(SelectSet)`；内部 `.chain()` | 悬停、攻击命令、快捷键、调试绘制、HUD |
| `AutoTest` 注入 | `autotest.rs:40-47` | `after(CameraInputSet).before(UiSet::Begin)` | 合成点击/截图 |
| `FixedUpdate` 模拟 | `main.rs:152` | `tick_sim`，与 `Update` 独立 | 按 `SimSpeed` 连续 `sim.tick()` |

`[归纳]` 该表可直接作为自研项目的帧管线模板：输入→UI→世界工具→选择→快捷键，模拟另走固定步；每层只消费上一层的产物（资源），通过 SystemSet 表达先后而不是在系统内部写 if 判断。

### 7.2 确定性约束清单（从源码反推）

- 单一逻辑线程：`rimworld_sim` 无 `rayon`/`std::thread`/`unsafe`（`Cargo.toml:28-32`），所有 tick 顺序即数组顺序。
- 不使用 `HashMap` 迭代顺序影响结果：`stored_counts/item_meta/corpses/skills.levels/think_data/bill_stacks` 均为 `BTreeMap`（如 `sim.rs:232-248`、`stats.rs:16-25`、`mood.rs:660-663`）；`HashMap` 仅用于按 key 查找（`database.rs:11`、`map.rs:372-375`）。
- 随机源唯一：`Sim.rng: Rand`（`sim.rs:155`）贯穿世界/工作/战斗/健康/天气读取；需要“独立流”时一律 `push_state_seeded(hash(...))` 后 `pop_state`（`rand.rs:71-84`、`think.rs:378-386`、`combat.rs:167-180`），主流计数器不受影响。
- 平局顺序显式复刻：A* 4 叉堆（`path.rs:214-266`）、`Frontier`、渔夫洗牌（`rand.rs:145-153`）、.NET 内省排序（`netsort.rs:1-27`，被 `health.rs:1086-1130` 的 `tend` 等使用）、`stable sort`（`work.rs:77`、`156` 的 `sort_by`）。
- 迭代/刷新顺序与游戏对齐的注释到处可见，例如 `tick_doors` 注释“doors tick after the pawns, which were spawned first”（`sim.rs:1291-1293`）、`tick()` 后置 `update_power_nets` 与 `refresh_light`（`sim.rs:877-881`）。
- 浮点行为用 `f64` 宽算再收窄（`rand.rs:98-100`、`mood.rs:360-372`）、`round_ties_even` 半偶舍入（`path.rs:160-162`、`health.rs:87-89`）对齐原运行时。

## 8. 性能优化、并发与 GPU

- 并发：全部单线程；工作区 `unsafe_code = "forbid"`（`Cargo.toml:28-32`），仓库无 `rayon`/线程池/`std::thread`（`grep` 无）。`[推断]` 这是为了确定性（随机数顺序、列表顺序）而做的明确取舍，与 RimWorld 单线程模拟一致。
- 分频与错峰：
  - 相机分频：视野内按缩放 1–5 tick 间隔更新逻辑、视野外 15 tick（`rimworld_sim/src/camera.rs:47-89`）；动物固定 15 tick（`sim.rs:593-596`）。这是典型的 LOD 调度，`[归纳]` 可直接迁移。
  - 哈希错峰：每个实体有 `id_number`（原游戏 `thingIDNumber`），周期任务用 `is_hash_interval_tick(tick, id, interval)`/`is_hash_interval_tick_delta(tick, id, interval, delta)` 把不同实体的 60/150/200/250/600 tick 工作摊到不同 tick（`hash.rs:14-39`、`sim.rs:1370-1460`）；`is_tick_interval` 处理 update_rate 分频（`hash.rs:38-40`）。
  - 长 tick 列表：物品罕见 tick（250）按 `id_number % 250` 分桶（`sim/rot.rs:29-40`），植物长 tick（2000）按 `id_number % 2000` 分桶（`plant.rs:17-33`），加热器 rare tick 同理（`sim/lighting.rs:128-136`）。
- 记忆化/脏标记与增量：
  - `light_key: Option<u64>` 以 `Map::structure_revision()` 缓存光照网格，仅建筑变、灯灭、电网通断改变时重算（`sim/lighting.rs:88-115`、`sim/power.rs:502-511`）；
  - 房间温度 `RoomData` 仅在 `roof_revision` 或房间数变化时 `regenerate_room_data`（`sim/temperature.rs:214-252`）；
  - `health::state_key` 在每次 health interval 比较，仅变化才 `check_health_state`（`sim.rs:1047-1079`、`health.rs:924-952`）；
  - `PathGrid` 仅在 `refresh_path_grid`（地形/建筑变化）重建；`Regions` 在建图与房间变化时重建；`stored_counts` 是派生计数由 `tick_resource_counter` 更新（`sim.rs:873`、`3226`）；
  - `Map` 多个 revision 供前端增量同步（`map.rs:358-400`）。
- 空间剪枝：region BFS 超过 30 区域才回退全局（`work.rs:425`、`520-524`）；`closest_thing_global` 先按 `max_sq` 与当前最近距离剪枝（`work.rs:395-419`）；`Plan_path` 等寻路用固定 4 叉堆与预分配节点表（`path.rs:218-266`、`357-368`）。
- 内存与分配：`Grid<T>` 单块 `Vec<T>` 行主序（缓存友好）；`PathGrid::raw_cost` 直接索引；`think_for` 每次思考构造大量小 `Vec`（`colonists`、`pawn_cells`、`reservation clone` 等），`[推断]` 是当前明显的分配热点；`work.rs` 的 `closest_thing_global` 接收 `set: &[ItemId]`，但 `try_issue_job` 每次 `potential_things` 若返回 `None` 会重建 `items().filter(thing_request)` 的 `Vec`（`work.rs:562-569`），大规模物品时会重复分配。
- 渲染：Bevy 2D 精灵 + 运行时生成的 RGBA 地图图片（`view.rs:94-139`）；纹理从安装的 Unity 资源内存解码（`rimworld_assets/src/unity/*`）；未使用 GPU 计算；无性能数据或基准测试数字在仓库中（README 仅建议 `--release`，`README.md:235`）。
- 编译期优化：dev 下依赖 `opt-level = 3`、自身 `opt-level = 1`（`Cargo.toml:34-39`）。
- 可改进方向 `[推断]`：多线程化可按区域/独立实体分片（但需为 `Rand` 分片种子、保证汇总顺序）；PathGrid/A* 可改 jump-point 或流场以支持大量单位；`Pawn` 大结构可拆热字段 SoA；`think_for` 可复用缓冲。
- 性能证据补充（读源码后的具体位置与触发条件）：
  - **每 tick 固定成本**：`tick()` 每 tick 会执行约 17 个地图级系统（`sim.rs:860-881`），其中 `refresh_light` 因 `light_key` 缓存通常 O(1) 返回（`sim/lighting.rs:88-95`）；`tick_steady_effects` 只处理 `ceil(area×0.0006)` 格（`sim/steady.rs:39-55`）；`tick_wild_plants` 只处理 `ceil(area×0.0001)` 格（`sim/farming.rs:521-527`）。也就是说作者把“逐格扫描”改成了“抽样 + 错峰”，地图 100×100 时每 tick 仅约 6 个稳态格、1 个再生检查格。
  - **像素/网格级热点**：`tick_room_temperatures` 每 120 tick 才跑一次（`sim/temperature.rs:294-297`），但 `regenerate_room_data`（`214-252`）会遍历所有房间全部格并 `rng.shuffle` 等价格；它被 `roof_revision` 缓存门控，并非每 120 tick 重算（除非屋顶变化）。植物/温度读取每 tick 在 `tick_plants` 中为所有植物收集 `terrain/roofed/temps` 三个 `Vec`（`sim/farming.rs:396-408`），即便 `due` 为空也在 `due.is_empty()` 前完成了这些分配（`sim/farming.rs:409-425`）——这是可优化点，但 100×100 小图不构成问题。
  - **思考分配**：`think_for` 每次调用要收集 `colonists` Vec（遍历全部 pawn）、`pawn_cells`、`bed_occupancy`、`bill_tables`、`research_benches`、`rescue/feed/tend` 候选等（`sim.rs:3484-3686`），并可能 `self.reservations.clone()`（仅在 `work_query` 强制查询时，`sim.rs:3479-3483`）。以 N 个 pawn、每 pawn 间隔 `rate` tick 思考一次估算，每次思考成本 O(N + items + structures) `[推断]`，在数百 pawn/数千物品前可接受，上万时需缓存。
  - **线性查找**：`Sim::pawn(id)` 与 `pawn_mut` 都是 `pawns.iter().find(|p| p.id == id)`（`sim.rs:469-480`），`pawn_at(cell)` 线性扫（`sim.rs:483-485`）；`Map::item(id)`、`Structure` 查找、`DestinationManager::can_reserve`、`ReservationManager` 的每行循环（`reservation.rs:84-124`）均为 O(行数)。作者显然以正确性优先；若自研单位上千应改 `BTreeMap<PawnId, usize>`/网格桶。
  - **工作扫描**：`try_issue_job` 对每个 giver 若 `potential_things` 返回 None 就重新 `map.items().iter().filter(thing_request).collect()`（`work.rs:562-569`）；`closest_thing_global` 遍历整个集合且在 `reachable=true` 时每个候选调用 `ctx.can_reach`，而 `can_reach` 内部会做 A* `find_path`（`work.rs:211-233`、`403-405`）——这是最明显的算法热点（“物品数×寻路”）；作者的对策是 `region_request()` 的 region BFS（`work.rs:486-526`）与 `allow_unreachable`（`work.rs:279-284`），例如 `GrowerHarvest` 直接 `allow_unreachable=true`（`farm.rs:52-54`）。
  - **渲染层增量**：`spawn_textured_terrain` 用 `Local<Option<u64>>` 与 `map.terrain_revision()` 比较，未变化直接 return（`graphics.rs:507-515`）；`sync_item_sprites` 每帧为每个 item 调 `sprites.lookup` 并 `seen` 去重（`graphics.rs:316-360`），`sync_pawn_views` 用 `HashSet<PawnId>` 对比存活视图（`graphics.rs:806-826`）。`PlantRevision` 注释说明“growth alone redraws at most every 250 ticks”（`designate.rs:69-72`）。
  - **无性能数据**：仓库没有基准、profiling 报告或 FPS 实测；README 仅给出“debug 构建很慢、用 `--release`”的经验（`README.md:143-152`、`235`）。上述复杂度为源码阅读推断 `[推断]`，不是作者给出的数字。

## 9. 存档、序列化、数据驱动与 Mod

- 存档格式：自有 JSON（`serde_json`），`SaveGame` 结构（`sim/save.rs:40-90`），`SAVE_VERSION = 1`（`save.rs:27-28`），`LoadError::{Format, Version, Defs}`（`save.rs:30-38`）。只保存权威状态：`version, defs_fingerprint, tick, map, pawns, next_pawn_id, rng: Rand, reservations, destinations, next_job_id, ingest_order, use_work_priorities, enroute, wander, default_update_rate, latitude, outdoor_temperature, wild, start_day_of_year, climate, longitude, next_temperature_refresh, room_signatures(Vec), queued_roof_rooms, roof_collapse, steady_cycle, steady_seed, room_temps, corpses(Vec), power, research, projectiles, bills`；派生状态（`path_grid`、`regions`、`JobDefs`、`giver lists`、`recipe_filters`、`stored_counts` 通过 `update_resource_counts`）在 `Sim::load` 中重建（`save.rs:1-11`、`199-253`）。
- 版本与兼容：`version != SAVE_VERSION` 直接拒绝（无迁移代码，`save.rs:201-203`）；`defs_fingerprint` 是 FNV-1a 遍历 16 张 Def 表 defName（含 0 分隔）得到的 `u64`，不一致返回 `LoadError::Defs`（`save.rs:92-124`、`204-206`）。`DefId` 序列化为表下标，不按 defName 重映射，因此存档不能跨不同 Def 数据迁移（`save.rs:8-10`、`typed.rs:41-47`）。
- 未保存状态：`forget_unsaved_state`（`save.rs:125-152`）在保存时重置不保存的缓存（账单 `next_search_tick`、心情 memories 清空、joy `last_gain_tick=None`），让“运行中的游戏从此刻继续”与“加载后继续”等价；`[归纳]` 这是为确定性回放/差分测试服务的设计，值得借鉴。
- 确定性：存档保存 `rng`（seed,counter,stack）与 `steady_seed/steady_cycle`、`room_temps`（含 `cycle`、`data` 的随机结果）、`ingest_order`；加载后 `Sim::with_seed(defs, map, 0)` 再覆盖状态（`save.rs:214-252`）；`Sim::with_seed` 用 `Rand::new(seed as u32)`（`sim.rs:257-275`）。`[推断]` 单线程 + 有序容器 + 保存随机状态使“存读档后继续”可复现，但 `PathGrid/Regions` 重建顺序与 `map.reindex_plants` 注释表明仍有少量加载近似。
- 数据驱动加载（`rimworld_defs`）：
  - `load_packs`：对每个 `PackSource` 递归收集 `*.xml` 并排序（`files.sort()`），逐文件 `parse_document`（roxmltree→自有 `XmlNode`，丢弃不满足 `MayRequire`/`MayRequireAnyOf` 的子树并把属性移除，`xml.rs:100-171`），收集顶层 Def 到 `Vec<RawDef>`，最后 `build_database`（`loader.rs:45-80`）。
  - 继承（`inherit.rs:1-318`）：`resolve_all` 用 `Name→indices` 索引，`find_parent` 优先同 `package_id`，DFS 带环检测；`merge_into` 规则：子从父的完全解析树开始；`Name/ParentName/Abstract` 永不继承；`Inherit="False"` 替换该子元素；列表元素（`<li>`）追加；纯文本替换；有子元素的同名节点递归合并；`Inherit` 属性在结果中剔除（`inherit.rs:39-87`）。这精确复刻 RimWorld 的 XML 继承语义，是整仓最可复用的“内容数据层”之一。
  - `DefDatabase` 以 `(type, defName)` 建索引，后加载同 defName 覆盖前者（`database.rs:36-77`）；`GameDefs::from_database` 构建类型化表并做引用校验，缺失引用/坏字段进入 warnings（`typed.rs:3396-`）。`value` 解析工具 `values.rs`（`parse_float_range` 等）。
- Mod/DLC：当前不加载 Mod/DLC，DLC 的 `MayRequire` 节点被过滤（`docs/compatibility.md:9-13`）；多版本设计为 `GameVersion`/`SUPPORTED_VERSIONS` + `GameVersion` 开关隔离版本差异（`docs/compatibility.md:19-27`），但尚无 Mod 程序集或可执行脚本钩子；`ThinkNode_SubtreesByTag` 的 `insertTag/insertPriority` 与 Def 合并是天然的 Mod 挂点 `[推断]`。
- 存档/回放测试：`rimworld_app` 的 `--play` 脚本可驱动真实 UI（`script.rs:1-60`），`--screenshot/--capture-tick/--click-test/--box-test` 支持无人值守验证（`autotest.rs:1-110`）；集成测试有 `colony_loop.rs`、`playable_loop.rs`、`real_*.rs`（真实安装才能跑）与 `differential_*.rs`（依赖本地录制的原游戏 trace，缺失则 skip，`crates/rimworld_sim/tests/differential.rs:1-11`）。`[归纳]` “录制原游戏 trace → 在模拟里同 seed/同 tick 回放 → 逐 tick 对拍”是本项目质量方法的精华，也解释了为何 `hash.rs`、`rand.rs` 要按 32 位整除与浮点求值顺序精确复刻。

### 9.1 存档/读档一致性细节（`sim/save.rs` 精读）

- **序列化边界清晰**：`SaveGame` 只放权威状态（`sim/save.rs:40-90`）；`Map.light`、`Map.plant_index` 用 `#[serde(skip)]`（`map.rs:372-375`、`407-408`），`room_temps.data` 的 `roof_revision` 保存而派生值由加载时判断重建；`MoodState` 的 `situational/instant_cache/observe_in` 用 `#[serde(skip)]`（`mood.rs:125-135`），`save.rs:133-152` 的 `forget_unsaved_state` 会把 `memories` 清空、`last_light_tick`/`last_outdoor_tick` 复位、账单 `next_search_tick=0`、joy `last_gain_tick=None`，以保证“运行中继续”等于“读档继续”（注释：A running game after this continues exactly like one loaded …）。
- **加载顺序**：`Sim::load`（`save.rs:199-253`）顺序为：`serde_json::from_str` → 检查 `version == SAVE_VERSION` → 检查 `defs_fingerprint` → `map.reindex_plants()` → `map.mine_designations.reverse()` → `Sim::with_seed(defs, map, 0)` → 重建 `path_grid`、`regions`、`job_defs` → 逐字段覆盖 `tick/pawns/next_pawn_id/rng/reservations/destinations/next_job_id/ingest_order/...` → `update_resource_counts()`；其中 `with_seed` 本身还会建一次 `path_grid/regions`（`sim.rs:257-259`），所以加载实际重建了两次派生结构（一次在 `with_seed`，一次紧接着覆盖），`[归纳]` 是轻微浪费但无害，说明作者把“构造器”与“反序列化赋值”当两条路径。
- **版本与指纹**：`SAVE_VERSION: u32 = 1`（`save.rs:28`），`LoadError::Version` 给出期望值（`30-38`）；`defs_fingerprint` 是 FNV-1a：初值 `0xcbf29ce484222325`、每字节 `h ^= b; h = h.wrapping_mul(0x0100_0000_01b3)`，对 16 张表的 `def_name`（含 0 分隔）依序哈希（`save.rs:92-124`）。`[归纳]` 该指纹只校验“同版本 Def 名称序列一致”，不含字段值；同 defName 改字段不会被拒。
- **默认值兼容**：`SaveGame` 中后加字段全部带 `#[serde(default)]`（`save.rs:60-90`），`HashMap` 无；`Pawn`/`Map`/`Item` 的多数新字段亦带 `#[serde(default)]`（`pawn.rs:57-66`、`map.rs:37-57`），使旧 JSON 可被新代码读取（但 `version` 不变，不构成正式迁移链）。
- **反序列化后不变量**：`Map::reindex_plants`（`map.rs` 中，`#[serde(skip)]` 的 `plant_index` 必须重建）；`room_signatures` 保存为排序后的 `Vec<u64>`（`save.rs:178-182`）再转 `HashSet`；`corpses` BTreeMap 存为 `Vec<(ItemId,PawnId)>`（`save.rs:81`、`188`、`247`）；`bill_stacks` 用 `Mutex<BillStacks>` 包裹恢复（`save.rs:251`）。这些细节对“存档后继续跑不出差异”很关键。
- **设计取舍**：以 Def 下标保存 `DefId` 而不是 defName，换来了紧凑文件与快速加载，但代价是“存档只能配同一份 Def 数据”；如果自研项目有 Mod 或热更数据，必须换成稳定字符串/内容 ID + 迁移表 `[推断]`。

## 10. 表现层与交互/网络

- 渲染解耦：`view.rs` 读取 `Sim` 从不写入（`view.rs:1-6`），`CELL_SIZE = 32.0`（一格 32 世界单位，`view.rs:18`）；`spawn_map` 在地图生成时创建一张 `width×height` 的 RGBA 图覆盖地图（`view.rs:94-139`），`graphics.rs` 启动时生成纹理化地表/岩石精灵与 pawn 精灵（`graphics.rs:129-152`）；`sync_pawns` 每帧用 `visual_position()` 插值设置 `Transform`（`view.rs:141-152`）；`update_rates_from_camera` 把 Bevy 相机换算成游戏语义的 `CameraView`（中心、`root_size=半可见高度/格`、宽高比）并调用 `sim.set_update_rate`（`view.rs:154-182`）。相机缩放范围 `SIZE_RANGE_MIN=11`、`MAX=60`，起始 `24`（`camera.rs:18-24`、`rimworld_sim/src/camera.rs:13-14`），移动/缩放走 `CameraIntent`（`camera.rs:38-100`）。
- UI：自绘即时模式（非 Bevy UI 树）：`ui/mod.rs` 的 `UiFrame`、`UiInput`、`UiHits`、`UiPool`、`Painter`、`UiSet::{Begin, Widgets, End}`；各页：`architect.rs`（建造菜单/材料选择/区域/命令设计器）、`designator.rs`（拖拽框选与区域绘制状态机，1,218 行）、`work_tab.rs`（工作优先级表）、`schedule_tab.rs`（24 小时时间表）、`gizmo.rs`（选择对象的命令按钮）、`inspect.rs`（检视面板）、`colonist_bar.rs`、`float_menu.rs`（右键浮菜单）、`select.rs`（框选/点选）、`tabs.rs`（主标签）、`lang.rs`（Keyed UI 字符串）。地图交互由 `designate.rs`（912 行）把 UI 意图转成 `Sim` 的 `designate_*`/`OrderDesignator` 调用；`interact.rs` 保留调试快捷键、路径/战斗调试绘制与 HUD。
- 设计与输入：`DesignatorManager` 在 `Update` 的 `DesignatorSet` 里处理当前工具与鼠标拖拽，`SelectSet` 处理选择；`UiInput` 记录鼠标是否被 UI 命中以避免穿透（`ui/mod.rs` 与 `interact.rs` 的注释）。
- 脚本化与自动测试：`--play FILE` 支持 `key/hover/click/rclick/drag/sdrag/focus/select/uiclick/uirclick/uihold/tick/frames/shot/log/quit` 等命令（`script.rs:1-60`）；`AutoTest` 在 `Update` 注入合成点击与截图（`autotest.rs:40-110`）。
- 网络/多人：无。没有网络同步、预测回滚或多人代码；存档 JSON 是唯一外部持久化；`docs/status.md:1-73` 未提多人。`[推断]` 单线程确定性模拟本身具备“回放/确定性锁步”基础，但尚未做快照/校验和/输入延迟。
- 性能提示：README 说明 debug 构建很慢，需 `--release`（`README.md:151-152`、`235`）；`rimworld_assets` 的 Unity 纹理解码只在启动时做一次并常驻内存（`boot.rs:183` 的 `TextureLibrary`）。
- `rimworld_app` 渲染与交互核对（`graphics.rs`、`view.rs`、`ui/designator.rs`、`ui/float_menu.rs`、`camera.rs`）：
  - `graphics.rs` 的 `GraphicsPlugin::build`（`graphics.rs:129-152`）在 `Startup` 生成 pawn 精灵与视图纹理，在 `Update` 运行 `spawn_textured_terrain → spawn_rock → sync_pawn_views → update_pawn_sprites → sync_item_sprites`；纹理全部来自 `GameTextures`（`TextureLibrary`），未找到时退回 `view.rs` 的调色板/Hash 颜色（`view.rs:62-90`）。`ThingTextures`/`stack_graphic_index` 决定堆叠物品用哪张图（`graphics.rs:151-180`）。
  - `update_pawn_sprites`（`graphics.rs:941-980`）根据 `pawn.rotation` 选 `facing_suffix`、West 时 `flip`、躺下/倒地/死亡旋转 90°（`graphics.rs:953-962`），死亡者按尸体 `RotStage` 着色（`graphics.rs:964-971`）；这些是纯表现规则，不写回模拟。
  - `ui/designator.rs` 的 `designator_input`（`ui/designator.rs:736-812`）只有存在 `mgr.selected` 才工作；`style` 为空（点击即放）与有拖拽样式（`drag_cells`）两条分支；校验 `can_designate`（`ui/designator.rs:639-663`）与执行 `designate`（`663-710`）分离；`designator_preview`（`802-870`）只读 `sim` 绘制框。`ui/float_menu.rs:157-230` 的 `perform` 把 `MenuAction::{GoHere, Equip, WorkOrder, ...}` 翻译成 `sim.apply(Command::MoveTo)`、`sim.order_equip`、`sim.take_work_order` 等，体现“UI 只发意图”。
  - `camera.rs` 的 `CameraIntent`（`39-48`）与 `PointerClicks`（`51-66`）是设备无关输入模型：`mouse_input`/`keyboard_input` 只写意图，`apply_camera_intent` 读意图并改 `Transform`，拖拽阈值 `DRAG_THRESHOLD=6.0`、键盘平移 `KEY_PAN_SPEED=700.0`（`camera.rs:17-34`）。`ScriptPlugin` 在 `PreUpdate` 注入 `ScriptCursor` 与键鼠状态（`script.rs:245-250`），因此 `--play` 能走完整 UI 路径而不移动真实鼠标。
  - 无网络/多人/回滚；`docs/status.md` 未提多人。`[推断]` 确定性核心 + 存档 JSON 已具备做“输入录制回放/锁步多人”的雏形，但需补校验和、命令序列化与版本协商。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 说明：以下“世界模拟游戏”视角是 `[归纳]`，每条给出机制、理由、落地要点、来源与适配代价。WorldBox 是逐格/像素风世界模拟，与 RimWorld 的“殖民地+pawn”差异很大；可迁移的是底层调度与数据模式，而不是殖民地业务规则。

### Must（高性价比，建议直接采纳）

1. **固定 60 tick/s 的纯 Rust 模拟核心 + 前端只读、命令写入**
   - 为什么：把确定性、可测试性、倍速与渲染帧率解耦；模拟可 headless 跑测试与回放。
   - 落地：`Sim` 持全部状态；对外 `apply(Command)` 做校验/计划；`tick()` 推进；前端 `FixedUpdate` 调用 `tick()` N 次（`ticks_per_step ∈ {1,3,6,15}`）；渲染读 `visual_position()` 插值。
   - 来源：`sim.rs:115-118`、`654-682`、`729-882`；`main.rs:106-152`、`224-230`；`docs/architecture.md:52-60`。
   - 代价：需要尽早定义稳定命令集与不变量；UI 不能“直接改世界”。

2. **用哈希错峰 + 实体 update_rate 替代全局逐 tick 遍历**
   - 为什么：世界规模上万实体时，周期逻辑不能集中在同一 tick；还能按相机距离做 LOD。
   - 落地：每个实体一个 `id_number`；`hash_offset(id)` 后 `(tick+off) % interval == 0` 触发；`interval_part` 中 `tick_delta >= rate` 或按 offset 对齐；周期表（60/150/200/250/600/2000/2500 tick）；视野外降频。
   - 来源：`hash.rs:8-40`、`sim.rs:1356-1467`、`rimworld_sim/src/camera.rs:47-89`、`plant.rs:17-33`、`sim/rot.rs:29-40`。
   - 代价：所有周期逻辑需设计成“可在任意 tick 调用且带 delta”，并处理 `delta` 累计；单测需固定 tick 调度。

3. **XML/JSON 定义 + 继承合并 + 类型化视图的“数据驱动优先”内容层**
   - 为什么：WorldBox-like 的生物群系、地形、生物、物品、事件规则会持续增长；数据与代码分离便于 Mod、热更和测试。
   - 落地：保留通用 `XmlNode` 树先解析继承（`Name/ParentName/Abstract/Inherit` 语义），再按需构建类型化视图；用 `DefId<T>` 索引句柄；数值走 `value` 解析器；`MayRequire`/条件属性做内容包过滤。
   - 来源：`rimworld_defs/src/{xml,inherit,loader,database,typed}.rs`、`docs/architecture.md:42-46`。
   - 代价：需要自定义或选用 JSON/TOML 等价继承语义；类型化视图的字段维护成本；索引句柄要求加载顺序稳定。

4. **“优先级排序的行为树 + 叶子评分/工作列表”的 AI 调度**
   - 为什么：WorldBox-like 的文明/单位 AI 常需要“先安全、再吃饭、再工作、最后闲逛”的分层决策，又可按条件频繁切换。
   - 落地：树节点只用少数语义（Priority、Tagger、Subtree、SubtreesByTag、Conditional+invert、PrioritySorter、ChancePerHour）；叶子 giver 接收只读上下文并返回 `Job` 或 `None`；PrioritySorter 用权重（时间表/需求）选下一个；未实现节点安全返回 None；保留 `trail` 便于调试。
   - 来源：`rimworld_sim/src/think.rs:1-17`、`222-575`、`645-701`；`work.rs:177-187`。
   - 代价：需定义统一的 `Job`/上下文结构；如果任务种类多，`JobKind` 枚举会膨胀，可换为组件化/脚本化 driver。

5. **预留（Reservation）+ 目标格（Destination）避免重复劳动与站位冲突**
   - 为什么：多个 agent 并发选同一目标/同一格是世界模拟最常见的 bug 源；无需中央调度器也能通过“查表式预留”保证互斥。
   - 落地：`Reservation { claimant, job, target, max_pawns, stack_count }`（支持整堆 `-1` 与数量分摊）；`DestinationManager` 记录站位意图并在 job 结束时保留目标格直到被新目标替代；job 开始时清理旧预留；玩家强制命令克隆预留表并移除他人占用。
   - 来源：`reservation.rs:1-320`、`sim.rs:1562-1700`、`3476-3483`。
   - 代价：每个 job 生命周期都要正确配对 make/cleanup，否则泄漏；查找是线性表，规模大时需按 target 建索引。

### Should（值得按需采纳）

6. **A* + 网格代价 + 区域图（Region Graph）两级寻路/空间查询**
   - 为什么：大地图单位多时全图 A* 太贵；粗粒度 region 可做可达性、随机点、工作搜索的前 30 区域剪枝。
   - 落地：稠密 `Grid<u32>` 代价 + `IMPASSABLE`；`MoveCosts` 由属性换算，`step_cost(dir, cell_cost, urgency)`；A* 用固定小根堆；`find_path_touch` 支持“触摸”终点；`Regions` 12×12 块 + Portal 门 + link + room/connected-component；`traverse` 带 `max_regions`。
   - 来源：`path.rs:27-158`、`280-420`；`region.rs:1-16`、`119-131`、`442-475`；`work.rs:486-526`。
   - 代价：WorldBox-like 若地形可变（挖/填/洪水），需维护 PathGrid/Regions 的重建或增量更新（参考 `refresh_path_grid` 与 `roof_revision` 思路）；单位数量极大时应考虑流场/分层寻路。

7. **房间/区域级环境模拟（温度、光照、电力）而非逐格热扩散**
   - 为什么：逐格流体/热模拟在小地图可行但全局耦合昂贵；按“房间”聚合（每 120 tick 均衡、每 250 tick 热源）足够产生涌现行为。
   - 落地：房间来自 region 连通性（门单独成室、可开门连通分量）；温度按 `uses_outdoor`、无顶比例、薄顶比例、墙体采样系数更新；`push_heat` 按房间格数平摊；光照在建筑变化时用 Dijkstra 泛洪重算并缓存；电网用“网络-交易者-电池”每 tick 能源平衡。
   - 来源：`sim/temperature.rs:1-35`、`106-133`、`294-330`；`light.rs:52-137`；`sim/power.rs:502-740`；`region.rs:237-421`。
   - 代价：房间重建时温度如何迁移（`remap_room_temps` 的近似）要设计；WorldBox-like 若有流体/熔岩，需要更底层的元胞更新通道（本项目没有，只有温度/光/电）。

8. **“多部件生物 + 状态效果（Hediff）+ 能力”而不是单一血条**
   - 为什么：能自然产生断肢、失血、昏迷、失温、中毒、效率下降等涌现效果，且避免“大怪物只有 HP”。
   - 落地：`BodyDef` 部件树 + `coverage` 权重选部位；`Hediff { def, part, severity, age, comps }` 可合并且可带 `cap_mods`；`capacity` 从部件/状态聚合；downed/dead 由疼痛、意识、移动能力与重伤阈值推导；周期出血/愈合/温度伤/营养不良。
   - 来源：`health.rs:1-60`、`97-180`、`571-676`、`773-922`、`1008-1085`、`1189-`；`sim.rs:1033-1213`。
   - 代价：需要数据定义（部件树、状态、能力）与平衡；WorldBox 的像素单位若数量巨大，这种结构可能过重，可只对“英雄/关键单位”启用。

9. **把“存档=权威状态 + 重建派生状态 + Def 指纹”作为最小可用存档方案**
   - 为什么：实现简单、可读（JSON）、天然校验数据版本；重建寻路/区域避免大文件。
   - 落地：`SAVE_VERSION` + 拒绝不匹配；`defs_fingerprint`（FNV-1a of 表名序列）；随机数状态/周期计数器一并保存；加载后重建 grid/region/job_defs；若做 Mod 兼容需把 `DefId` 序列化从下标改为稳定 ID 映射。
   - 来源：`sim/save.rs:1-124`、`154-253`、`typed.rs:18-60`。
   - 代价：JSON 体积与加载速度；无迁移机制；跨版本 Def 变化需自己加迁移层。

10. **确定性随机：计数器式 RNG + “抽签次数即语义”**
    - 落地：`Rand { seed, iterations, stack }` 的 hash 计数器；`int/value/range/range_inclusive/range_f32/chance/shuffle/mtb_event_occurs` 的边界分支不抽签；`Reservoir` 加权流式选择；独立子流用 `push_state_seeded(hash(…))`，不污染主流。
    - 来源：`rand.rs:1-232`。
    - 代价：需要坚持“所有影响模拟的随机都走同一流且顺序稳定”；`HashMap` 迭代顺序等非确定性源必须禁用（本项目用 `BTreeMap`）。

### Nice（可选/进阶）

11. **差分回放测试方法**：录制原游戏/参考实现的逐 tick trace（位置、move_speed、job、状态），在受控场景中同 seed 回放并逐 tick 对拍（`crates/rimworld_sim/tests/differential.rs:1-60`、`ranged.rs:742-880` 的位级测试）。对自研项目可录制“黄金回放”防止回归。
12. **脚本化 UI 回放（`--play`）+ 合成指针事件 + 截图对比**：可在无人工下驱动整局并断言 UI 行为（`script.rs:1-60`、`autotest.rs`）。
13. **资源指纹与白名单 `.gitignore` + Git hooks 防资产泄漏**：若自研需要读取外部付费/版权数据，参考 `docs/provenance.md` 与 `tools/asset-guard/guard.sh` 的防泄漏流程。
14. **设备无关输入意图**：`CameraIntent`/`PointerClicks` 让 PC/触屏/脚本共用一套工具代码（`camera.rs:38-100`）。
15. **工作优先级“每类型自然优先级 + 玩家优先级×大常数”的稳定排序**：`naturalPriority + (4-priority)*100_000` 并把 emergency giver 阈值化（`work.rs:129-173`），简单且与玩家预期一致。

## 12. 避坑、失败教训与未竟之处

- 代码中 308 处 `COMPATIBILITY TODO: currently approximate`，集中在：健康与护甲（`health.rs:133-135`、`766-772`）、心情与精神崩溃（`sim.rs:1160-1163`、`mood.rs:554+`）、工作 giver 未实现（`work.rs:546-548`）、`JobGiver` 优先级只对 4 类有值（`think.rs:643-644`）、派系/敌对简化（`reservation.rs:1-15`、`work.rs:350-351`、`sim/ranged.rs:125-140`）、开局时间与气候（`sim.rs:92-95`、`climate.rs:70-72`）、`gap` 在寻路（`path.rs:100-108`、`sim.rs:4206-4208`）、种植物 `minSize`（`native_mapgen.rs:670-672`）、世界生成缺河流/海岸/洞穴等（`native_mapgen.rs:8-9`）、场景起始用环形摆放而非空投（`scenario.rs:37-39`）。这说明**当前是“能跑通小循环且部分公式位级对齐”的原型，不是完整复刻**。
- 避坑证据表（全部来自源码/文档原文；触发条件=何时会踩到）：

| # | 证据（锚点） | 原文/事实 | 触发条件 | 影响与建议 |
|---|---|---|---|---|
| 1 | `sim/save.rs:8-10` | “saves cannot be moved between different Def data (indices are not remapped by defName)” | 换 RimWorld 版本、加 DLC/Mod、改 Def 字段 | 旧档读不进新数据；自研应存稳定 defName/内容 ID + 迁移 |
| 2 | `sim.rs:92-95` | `START_HOUR = 6` “the game's start time depends on the scenario/world; 06:00 is assumed” | 依赖开局时间/日程/季节 | 开局行为与真游戏不同；需世界观开局时间 |
| 3 | `sim.rs:228-230`、`climate.rs:70-72` | 无世界日历；日随机温度变化未建模 | 长时间运行气候变化/生存难度 | 温度曲线偏确定；自研可保留解析式并补随机项 |
| 4 | `path.rs:112-115` | 天气移动速度乘子假定 1.0（晴天）；爬行/束缚未全应用 | 雨雪/沙地/沼泽移动 | 移速系统性偏差；如做 WorldBox 地貌应从 terrain def 取速度因子 |
| 5 | `sim.rs:4205-4208` | “the game requests a new path asynchronously … we repath at once” | 路径被新墙/门阻断 | 阻塞响应比原游戏快几 tick；对拍时出现差异 |
| 6 | `work.rs:562-569` + `work.rs:383-421` + `work.rs:211-233` | 无 `potential_things` 时每次全量过滤物品；`can_reach` 对每个候选做 A* | 物品/蓝图多、pawn 多、非 region 请求的 giver | O(物品×寻路)，是首要性能坑；自研改用索引 + 可达性缓存 |
| 7 | `sim.rs:469-485`、`reservation.rs:84-124`、`map.rs` 的 `items.iter().find` | `pawn(id)`/`pawn_at(cell)`/预留/物品都线性扫描 | 单位或物品到数百/数千 | O(n²)；应建 `id→idx` 映射与网格桶 |
| 8 | `sim.rs:3475-3686` | 每次思考重建 `colonists/pawn_cells/bed_occupancy/bill_tables/...` 多个 Vec | 每 pawn 每个 interval 一次思考 | 分配压力；可按 tick 缓存或增量维护 |
| 9 | `sim.rs:239-242`、`cook.rs:42-53` | `bill_stacks: Mutex<BillStacks>` 为在 `&Sim` 上下文里改账单冷却 | 工作选择需读取/更新共享账单 | 单线程下用 Mutex 是权宜；多线程会成锁点 |
| 10 | `think.rs:643-644` 注释 | `COMPATIBILITY TODO`：`PrioritySorter` 的 priority 只有 GetRest/Work/GetFood/GetJoy 四个有值，其余为 0 | 思考树使用 `ThinkNode_PrioritySorter` 且依赖未实现 giver 的权重 | 决策顺序可能与原游戏不同；扩展 giver 时需补权重 |
| 11 | `think.rs:570-573`、`think.rs:14-16` | 未知节点/未实现类返回 None 并记录 `unsupported` | 加载到含新 ThinkNode 类的 Def（Mod/新版本） | 静默降级为“没工作”，不报错；排查需看 `ctx.unsupported` |
| 12 | `reservation.rs:11-15`、`work.rs:350-351` | 未建模：reservation layers、物理交互占用、敌对阵营、强迫抢占（注释自述） | 多人争用同一建筑交互点/敌对抢目标/强制命令 | 抢占语义简化；自研若有多阵营须补“强迫优先” |
| 13 | `health.rs:766-772`、`health.rs:133-135`、`health.rs:1083-1085` | 盔甲/多部位传播/特殊伤/休克/永久伤/感染/疤痕等未建模 | 复杂战斗/长期医疗 | 健康结果偏差；可只借结构不借数值 |
| 14 | `mood.rs:563-570`、`sim/mood.rs:311-313` | 观察附近尸体/pawn 的想法仅“reschedule 抽签”；life stage 不参与崩溃 | 殖民者长期社交/尸体暴露 | 心情来源不完整；需补 Observer 与社交网络 |
| 15 | `sim.rs:3547-3577`、`sim.rs:1160-1163` | 无思考树时退化 `think_idle`；`check_health_state` 注释“no corpse is spawned”但实际 `die()` 会 `spawn_corpse_hunted`（注释滞后） | 阅读旧注释误判行为 | 注释与实现可能不同步，需以代码为准 |
| 16 | `native_mapgen.rs:8-9`、`native_mapgen.rs:672-673`、`native_mapgen.rs:489-490` | 地图生成仅表层简单 tile；`minSize` 未建模；矿脉不建模 nomadic resource factor | 河流/海岸/洞穴/DLC 生物群系或非起始图 | 生成不完整；要重放原图需补 GenStep |
| 17 | `sim/steady.rs:32-34`、`sim/farming.rs:490-493` | 无天气（雨洗污物/雪）；野生植物生成检查简化；格子随机序非游戏原序 | 长期户外风化/生态平衡 | 稳态漂移；对拍只能比“规则”不保证“结果” |
| 18 | `sim/combat.rs:55-58`、`sim/ranged.rs:671-673` | 近战缺目标预约/偷袭反应/250 tick 可达检查；枪械有 forced-miss-radius 武器缺失等 | 多近战/特殊武器（迫击炮/发射器） | 特殊武器不可用；多单位近战目标可能重复 |
| 19 | `ui/mod.rs:716-727` 的 `load_font` | 字体硬编码 `C:/Windows/Fonts/calibri.ttf`、`arial.ttf`、`/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf` | 无这些字体的机器/非 Linux-Windows 环境 | UI 文本可能缺字体；企业项目需资源内嵌或系统字体回退 |
| 20 | `README.md:269-270`、`docs/status.md:11-16` | 大量结论引用未发布的 `docs/research.md`；差分测试录制件不在仓库（`crates/rimworld_sim/tests/differential.rs:1-11`） | 想复核“DIFFERENTIAL VERIFIED”结论或跑差分测试 | 公开 CI 无法复现；审计时需 Playwright/录制物或降级为静态核查 |
| 21 | `Cargo.toml:34-39`、`README.md:143-152` | 纯 debug 运行 Bevy 极慢（需 `--release`，dev 依赖 opt-level=3） | 开发时只看 dev 构建 | 迭代体验差；自研若用大型引擎可仿照依赖优化配置 |
| 22 | `docs/provenance.md:13-31`、`tools/asset-guard/guard.sh` | 白名单 `.gitignore`；pre-commit/pre-push 审计 blob；禁止提交任何游戏数据 | 向仓库误加游戏 XML/纹理/截图 | 直接阻断提交；自研若读版权数据，应设同样闸门 |
| 23 | `docs/status.md:60-66`、`README.md:51-53` | 无 storyteller/袭击/世界地图/商队/贸易/派系/DLC/Mod；多数主标签页未实现 | 期待宏观玩法或 Mod 兼容 | 项目定位是模拟核心实验，不是完整游戏 |
| 24 | `sim.rs:1530-1539` | job 的 `target_queue*` 与 `count_queue` 挂在 Pawn 上而非 Job 内（可随存档） | 多类 job 共用队列字段 | 逻辑耦合；但简化序列化；自研宜把队列放进 Job 或统一 Task 结构 |

- 不要照抄的部分：
  1. **不要照抄 `Sim` 巨型结构体 + 50 个 `impl Sim` 的集中式设计**，除非你有同样强的确定性/对拍约束；它导致 `Sim` 有 60+ 字段、`sim.rs` 4,258 行、`bill_stacks: Mutex` 这类权宜。WorldBox-like 更适合把系统状态按领域拆成子组件并保持有序容器。
  2. **不要照抄“每次 `think_for` 克隆/重建大量上下文”**：`sim.rs:3475-3686` 每次思考构造 `colonists/pawn_cells/reservation clone/bill env…`，且 `potential_things` 缺省重建 `Vec`；在单位数上量后是热点。应缓存/复用查询结果或分帧。
  3. **不要照抄“线性预留表/线性 `pawn_at`/线性 `find`”**：`reservation.rs`、`sim.rs:483-485` 在几十单位没问题，上量必须建索引。
  4. **不要照抄“存档用 DefId 表下标 + 无迁移”**：`save.rs:8-10` 已自认不能跨 Def 数据迁移；自研若要 Mod/版本演进，应存稳定 defName/内容 ID + 迁移函数。
  5. **不要照抄“把原游戏所有魔数原样嵌进常量”**：如 `hash.rs` 的 `169_495_093`、`rand.rs` 的 `0xA8F3_B65A`、`ranged.rs` 的 `ALT_STEP` 等——它们只对特定参考实现有意义，且代码注释多处引用的 `docs/research.md` 未随仓库发布（`README.md:269-270`），无法复核来源。
  6. **不要把 `README` 的“working today”当作全部已稳定**：`docs/status.md` 明确列出大量缺口；测试中需要真实安装的 `real_*`、需要录制 trace 的 `differential_*` 在仓库里默认跳过（`README.md:202-211`、`crates/rimworld_sim/tests/differential.rs:1-11`），公开 CI 并不验证这些差分结论。
  7. **不要照抄 Bevy 0.19 这一具体版本绑定**：`rimworld_app` 已踩到 API 变动风险（仓库只锁 `Cargo.lock`，无 MiB 级兼容说明）；自研若选引擎应把应用层限制在很薄的一层（参考本项目的 `view.rs/graphics.rs` 与 `SimState` 隔离）。
  8. **UI 自绘层（`ui/mod.rs` 1,031 行 + 各 tab）与字体硬编码路径**：`ui/mod.rs` 字体路径是 `C:/Windows/Fonts/calibri.ttf`、`arial.ttf`、`/usr/share/fonts/...`（`ui/mod.rs` 的 `load_font`），不是跨平台产品方案；这是原型取舍。
- 其他未竟/缺口：无世界地图、storyteller、袭击、任务、贸易、派系（`docs/status.md:60-66`）；无 DLC/Mod；无多线程；无性能基准；无 GPU 计算；`room_temps` 对不可通行建筑内格取室外温、天气移动速度乘子为 1、天气/雨未模拟（`sim/temperature.rs:74-76`、`path.rs:112-115`、`sim/steady.rs:32-34`）；“大型地图”测试与真实安装测试才能跑的路径多。
- 工程规矩上的教训（正面）：`unsafe_code = "forbid"`、禁用浮点近似处明确 `round_ties_even`、所有 serde 新字段带 `#[serde(default)]` 向后兼容、`COMPATIBILITY TODO` 统一前缀便于检索、`GameDefs` 引用校验产出 warnings 而非 panic（`typed.rs:3394-3396`）——这些值得学。

## 13. 关键源码导读路径

1. `crates/rimworld_sim/src/sim.rs:729-882` — `Sim::tick`：一条 tick 内 pawn 循环与地图级系统的完整执行顺序（读这一处就能建立全局时序图）。
2. `crates/rimworld_sim/src/sim.rs:1356-1460` — `interval_part` / `tick_interval`：相机分频、hash 对齐、需求/健康/找工作的调用顺序。
3. `crates/rimworld_sim/src/sim.rs:3475-3723` — `think_for`：从 `Sim` 聚合环境事实构造 `ThinkContext`、执行思考树（或 `think_idle`）、写回 `think_data`。
4. `crates/rimworld_sim/src/think.rs:222-575` — `think`/`eval`/`eval_inner`：思考树所有节点语义（Priority/Tagger/Subtree/SubtreesByTag/PrioritySorter/Conditional/ChancePerHour/JobGiver）。
5. `crates/rimworld_sim/src/think.rs:645-701` — `priority` 与 `condition`：哪些 giver 有权重、哪些条件可求值。
6. `crates/rimworld_sim/src/work.rs:40-173` — `WorkSettings` 初始化/优先级/giver 列表排序（含 emergency 阈值）。
7. `crates/rimworld_sim/src/work.rs:257-342` — `WorkGiver` trait：工作扫描器契约（thing/cell/region/priority/unreachable）。
8. `crates/rimworld_sim/src/work.rs:383-656` — `closest_thing_global`、`closest_thing_reachable`、`try_issue_job`：工作选择与 region 剪枝。
9. `crates/rimworld_sim/src/reservation.rs:84-160, 263-320` — `ReservationManager::can_reserve/can_reserve_stack`、`DestinationManager`。
10. `crates/rimworld_sim/src/path.rs:27-158, 214-420` — `PathGrid`、`MoveCosts::from_move_speed/step_cost`、4 叉堆 `Frontier` 与 A* `search`。
11. `crates/rimworld_sim/src/region.rs:22-131, 152-226, 442-475` — region 构建（12×12、Portal、link、room/component）与 `traverse`。
12. `crates/rimworld_sim/src/native_mapgen.rs:184-274, 344-441, 479-749` — 与游戏一致的地图生成：种子、岩种/噪声、海拔模块、岩石/矿脉/地形步骤。
13. `crates/rimworld_sim/src/sim/temperature.rs:1-35, 106-133, 214-330` — 房间均衡模型、`push_heat`、`tick_room_temperatures`。
14. `crates/rimworld_sim/src/sim/power.rs:34-70, 502-740` — `PowerGrid`、`tick_power_nets`/`power_net_tick`/电池充放电。
15. `crates/rimworld_sim/src/light.rs:52-137` — 灯的 Dijkstra 泛洪与 `light_grid` 投影。
16. `crates/rimworld_sim/src/health.rs:97-180, 571-676, 773-922` — 部位覆盖率、能力计算、`should_be_downed/dead`、`apply_damage`。
17. `crates/rimworld_sim/src/ranged.rs:105-120, 284-444, 518-600` — 命中率、掩体、`ShotReport`/`hit_report`、`decide_shot` 与弹道公式。
18. `crates/rimworld_sim/src/sim/save.rs:27-124, 154-253` — `SAVE_VERSION`、`SaveGame`、`fingerprint`、`save`/`load` 与 `forget_unsaved_state`。
19. `crates/rimworld_sim/src/rand.rs:1-232` 与 `hash.rs:1-40` — 确定性 RNG 与 hash 错峰。
20. `crates/rimworld_defs/src/{xml.rs:100-171, inherit.rs:39-87, loader.rs:45-147}` — `MayRequire`、XML 继承合并、加载管线。
21. `crates/rimworld_app/src/main.rs:106-241` 与 `ui/mod.rs:633-711`、`camera.rs:38-100` — Bevy Schedule 装配、UI SystemSet 顺序、设备无关输入。
22. `crates/rimworld_sim/src/mood.rs:319-397, 469-493, 554-653` — 心情偏移分组、`seek` 升降、记忆老化、`MentalBreaker` 阈值/计数与 `select_break`。
23. `crates/rimworld_sim/src/sim/mood.rs:280-400` — 心情/精神崩溃如何挂到 150 tick 需求间隔与 30 tick hash 间隔上。
24. `crates/rimworld_sim/src/plant.rs:117-208, 294-330` — 植物生长四因子、`tick_long`、`sun_glow` 太阳高度模型。
25. `crates/rimworld_sim/src/sim/farming.rs:389-460, 494-560` — 植物长 tick 分桶、野生植物再生的密度/MTB 双抽签。
26. `crates/rimworld_sim/src/netsort.rs:1-27` — .NET 内省排序复刻（平局顺序可复现）。
27. `crates/rimworld_sim/src/sim/combat.rs:59-140, 148-239` — 近战跟随/挥砍、`rng.chance(0.04)` 的抽签预留、闪避、冷却。
28. `crates/rimworld_sim/src/sim/ranged.rs:505-613, 630-759, 960-1050` — 射击姿态/爆发、投射物生成、落点拦截与 `impact` 护甲穿透结算。
29. `crates/rimworld_sim/src/health.rs:193-229, 281-333, 492-593, 1086-1130, 1161-1180, 1189-1344` — 部位效率/肢体聚合/能力、包扎、`apply_armor`、`health_interval` 完整流程。
30. `crates/rimworld_sim/src/map.rs:1278-1341` — `build_path_grid`：地形/建筑/植物/物品/框架路径代价与 full-fill 对角阻挡。
31. `crates/rimworld_sim/src/sim.rs:3202-3230` — `refresh_path_grid` 检测可走性变化后 `rebuild_regions`，并 `remap_room_temps`。
32. `crates/rimworld_app/src/ui/designator.rs:637-710, 736-800`、`ui/float_menu.rs:157-200`、`designate.rs:1-30` — 地图点击/拖拽→设计器校验→`Sim` 方法；右键浮菜单→`Command::MoveTo`。
33. `crates/rimworld_sim/src/region.rs:181-199, 243-377` — `assign_rooms`（Normal+ImpassableFreeAir 同室、门独立成室）与 `generate/sweep_link` 的 BFS 填充和边界扫描。

## 14. 局限与未验证项

- 未读子系统（本轮已比初读扩大；仍未逐行精读的清单）：`rimworld_app/src/ui/{architect,gizmo,inspect,tabs,work_tab,schedule_tab,colonist_bar}.rs` 与 `designate.rs` 只读了头部/函数清单/调用点；`crates/rimworld_assets/src/unity/*`（Unity SerializedFile/Texture2D/BCn 解析）未逐行读，仅依据 `lib.rs`、`boot.rs` 调用与 `docs/architecture.md` 描述；`crates/rimworld_defs/src/typed.rs`（4,141 行）只读了 `DefId`/`GameDefs`/若干视图与字段结构，未逐个 Def 视图核对；`crates/rimworld_defs/src/{keyed,values,health}.rs` 与 `noise.rs`/`noise_vectors.rs` 只读头部；`rimworld_sim/src/sim/*.rs` 中 `cooking/construction/deconstructing/flooring/roofing/refueling/rescuing/researching/tending/mining/placing/joy/filth/crawling/collapse/apparel/corpses/butchering/hunting/predation/wildlife/work_settings/researching` 等约 25 个 driver 只读了文件头、符号清单与入口调用，未逐行核对全部公式与常量（例如 `sim/cooking.rs` 的烹饪进度、`sim/mining.rs` 的镐击周期、`sim/researching.rs` 的 bench 速度、`sim/hunting.rs` 的站位搜索、`sim/wildlife.rs` 的动物生态）；`crates/rimworld_sim/tests/*.rs` 的 24 个测试文件只读了 `differential.rs` 头部 60 行与文件列表，未逐个审阅断言。
- 无法在本环境验证的事项：无 RimWorld 安装，无法运行 `cargo test`（也不允许运行仓库脚本/构建）；`real_*` 测试与 `differential_*` 测试（需要本地 trace）的通过情况未知；所有“原游戏一致”的结论来自代码注释（`DIFFERENTIAL VERIFIED` 仅 6 处）而非本次独立验证。
- 文档与代码可能不一致处：README 称“Working today”列工作系统较全，但 `docs/status.md` 与代码 `COMPATIBILITY TODO` 显示多项为近似（如工作 giver 的 missing priorities、被搬运/派系简化、`health.rs` 护甲等入口）；`docs/architecture.md` 的模块列表比实际目录旧（未列 `mood`、`combat`、`ranged`、`power`、`regions` 等，属于早期文档）；`README` 称 `--check` 会 `no load warnings`，但加载警告取决于安装 Def。
- 推断项：各模块性能开销、线程化可行性、“WorldBox-like 迁移代价”均为 `[归纳]`/`[推断]`；`rimworld_assets` 纹理解码的格式支持范围未逐一核实；`Cargo.lock` 中 Bevy 0.19 的具体特性未展开。
- 数据一致性：报告中行号基于 commit `b61b88f` 的当前文件；提交后若有变更行号可能偏移，但符号名可供检索。

## 15. 架构自测：十个必须能回答的问题

> 说明：以下十问按“读完源码后能否直接改代码/照抄”的标准作答，每题给出调用链或数据流与真实锚点；推断处标 `[推断]`。

### (1) 入口到第一帧模拟的完整调用链？

`rimworld_app/src/main.rs:32` 的 `main()` → `Args::parse`（`boot.rs:65-146`）→ `boot::boot(&args)`（`boot.rs:189` 起）：`AppConfig::load`、`resolve_install`（CLI/环境变量/config.toml/默认路径）、`install.content_packs()` → `load_packs`（`rimworld_defs/src/loader.rs:45-80`，递归收集+排序 XML → `parse_document` → `resolve_all` 继承 → `build_database`）→ `GameDefs::from_database`（`typed.rs:3396`）→ 建图（`generate_test_map` 或 `native_mapgen::generate`+`to_map`）→ `Sim::with_seed(defs, map, seed)`（`sim.rs:257-317`：构建 `PathGrid`、`Regions`、`JobDefs`，初始化 `Rand` 等）→ `spawn_pawn`（`sim.rs:487-598`）→ `scenario` 起始物 → 若 `args.check` 直接 return（`main.rs:47-49`）→ 否则 `App::new()` 插入 `SimState(boot.sim)`、`Time::<Fixed>::from_hz(60)`、插件与资源（`main.rs:106-152`）→ Bevy 首个 `FixedUpdate` 运行 `tick_sim`（`main.rs:235-241`）→ `sim.0.tick()` 进入第一 tick（`sim.rs:729`）；渲染第一帧由 `Startup` 的 `spawn_camera`（`rimworld_app/src/camera.rs:111-140`）、`spawn_map`（`view.rs:125`）、`spawn_pawn_sprites`/`spawn_view_texture`（`graphics.rs:132`）与 `Update` 的 `sync_pawns`（`view.rs:158`）完成。

### (2) 一次 tick/step 的状态变化顺序与系统依赖？

固定顺序即确定性来源（`sim.rs:729-882`）：(a) `tick += 1`，`sky_glow ← outdoor_glow()`（读 `latitude/longitude/day_of_year`，`sim/farming.rs:62-70`）、`refresh_outdoor_temperature()`（60 tick 缓存，`sim.rs:687-702`）、`resolve_queued_roofs`、`collapse_marked_roofs`、`tick_room_temperatures()`（120 tick 对齐，`sim/temperature.rs:294`）；(b) 逐 pawn：死亡跳过 → 250 hash 间隔 `push_body_heat` → 被搬运者只 `interval_part` → `refresh_move_costs`（光照/Downed/负重）→ 近战/捕食/姿态 tick → 非忙碌者 `tick_job`（移动/各 driver，返回 `JobEvent`）→ 事件分发（`sim.rs:787-841`）→ 门接触、携带同步、`verb_tick` → 躺卧清醒 211 间隔 `check_for_job_override` → `interval_part`（分频 `tick_interval`：技能 200、driver interval、Wait 到期、健康、mind、无 job 则 `find_and_start_job`、爬行失效、150 需求间隔）；(c) 地图系统：投射物→门→燃料→电力元件→热源→温控→门温→腐坏→植物→野生植物→离图→动物生成→电网→库存计数→故障→稳态→尸体同步→`update_power_nets`→`refresh_light`。依赖关系：pawn 循环依赖本 tick 已更新的 `sky_glow` 与被移动前状态；`update_power_nets`/`refresh_light` 放在所有建筑变更之后，保证下一 tick 的 pawn 读到最新电源/光照；房间温度/区域重建由 `RoofFix`/`rebuild_regions` 触发（`sim.rs:3216-3223`）。

### (3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

- **纯数据内容**（新地形/物品/建筑/种族/配方/需求/想法/工作类型/工作 giver/思考树/精神状态）：放到某个 `PackSource` 的 `Defs/**.xml`，经 `MayRequire` 过滤（`xml.rs:100-139`）与继承（`inherit.rs:39-87`）进入 `DefDatabase`；`GameDefs::from_database` 依次构建类型化表（`typed.rs:3396-...`）。若新 Def 字段是模拟需要的，需在 `typed.rs` 对应结构加字段并用 `node.child_text/path_text` 读取（示例：`ThinkTreeDef::from_def`，`rimworld_defs/src/think.rs:104-134`）。模拟中对未识别的 `WorkGiver` 类用 `NoWork` 占位（`work.rs:345-349`），未识别的 ThinkNode 类在 `think.rs:570-573` 记录 `unsupported` 并返回 None，所以“只加数据不加代码”不会崩，但不会产生新行为。
- **新工作 giver**：实现 `WorkGiver` trait（`work.rs:257-342`）→ 在 `work_giver_for` 的 `match def.giver_class` 加分支（`think.rs:832-1014`）→ 在 `JobKind` 加变体与阶段枚举（`job.rs:57-282`）→ 在 `start_job` 的预留 `match` 加分支（`sim.rs:1585-1780`）→ 在 `tick_job` 加 driver 分派（`sim.rs:3860-4123`）或在 `sim/xxx.rs` 加 `tick_xxx` → 视需要加 `JobKind` 对应 `JobEvent` 处理（`sim.rs:787-841`）并加存档向后兼容（新字段 `#[serde(default)]`）。
- **新物种/生物**：Def 数据（`ThingDef` race、`PawnKindDef`、`BodyDef`/部位、`ThinkTreeDef`）为主；若需新的条件/行为，在 `condition()`（`think.rs:667-701`）或 `eval_inner` 新 `JobGiver_*` 分支加代码；新 `Pawn` 状态字段要同时处理 `spawn_pawn`（`sim.rs:528-590`）与 `serde(default)`。
- **新事件/精神崩溃/想法**：想法数据（`ThoughtDef` + `ThoughtWorker_*` 类名）→ 在 `sim/mood.rs` 的 `PawnThoughts::worker_state`（`sim/mood.rs:1-235` 中）加 worker 实现与 `can_get/nullified` 判断；精神崩溃数据（`MentalBreakDef`/`MentalStateDef`）→ `mood.rs:623-653` 的 `select_break` 与 `sim/mood.rs` 的 mental state 执行分支；新思考树插入点用 `insertTag/insertPriority`（`think.rs:327-340`）。
- **新玩家命令/设计器**：数据级 `OrderDesignator` 枚举（`sim/designators.rs:28-39`）→ `can_designate_cell`/`can_designate_thing` 校验 + `designate_cells` 执行（`sim/designators.rs:45-120`、`292-360`）→ 前端在 `ui/designator.rs` 的 `Des` 与 `designate`（`ui/designator.rs:666-712`）接通；更复杂的命令可给 `Command` 枚举加变体（`sim.rs:115-118`）并在 `Sim::apply`（`sim.rs:654-682`）处理。

### (4) 典型智能体从感知到行动/完成任务的完整决策链？

以“空闲殖民者去搬运”为例：
1. `tick()` 的 `interval_part`（`sim.rs:1356-1367`）在 `update_rate` 到期时进入 `tick_interval`；若 `job.is_none()` 调 `find_and_start_job`（`sim.rs:1415-1417`、`1516-1546`）。
2. `think_for(i, hour)`（`sim.rs:3475-3723`）采集环境事实（`needs`、`rest_level/starving`、`FoodFacts`、`TemperatureFacts`、`joy`、`payload`、`owned_bed`、`bed_occupancy`、`stored_counts`、`research`、`bill_env`、`hunt` 等）构造 `ThinkContext`（`think.rs:162-199`）；`pawn.think_tree` 存在则 `think(&defs.think_trees[tree], &mut ctx)`（`think.rs:222-233`），否则走 `think_idle` 兜底（`sim.rs:3547-3577`）。
3. 树从根 `eval`（`think.rs:251-266`）递归：`ThinkNode_Priority` 顺序试子节点；`Conditional*` 用 `condition()`（`667-701`）与 `invert` 决定是否进入；`PrioritySorter` 计算 `priority()`（`645-662`）排序；遇到 `JobGiver_Work`（`550-557`）时 `try_work` 取 `pawn.work` 经 `giver_lists` 预排序的 `normal`/`emergency` 列表（`work.rs:129-173`）。
4. `try_issue_job`（`work.rs:534-656`）按 giver 顺序：`pawn_can_use` 检查 `non_colonists_can_do`、`required_capacities` 与 `should_skip`；先 `non_scan_job`，再按 `scan_things/scan_cells` 扫描；`closest_thing_global`/`closest_thing_reachable`（`383-526`）做“距离/优先级/可达”选目标；`job_on_thing/job_on_cell` 产出 `Job` 与 `target_queue`（`WorkJob`）。
5. `find_and_start_job` 调 `reserve_food`（若需要）并 `start_job`（`sim.rs:1576`）：`cleanup_job` 释放旧预留 → 分配新 `job_id` → 按 `JobKind` 建立预留（如 `Haul` 先预约目标格再预约源堆，`sim.rs:1660-1673`）→ 写入 `pawn.job` 并 `on_start_path`（`sim.rs:2207`）开始寻路。
6. 后续 tick 的 `tick_job`（`sim.rs:3860-4123`）→ `tick_movement`（`4124-4187`）推进 `Step`；到达源点返回 `ArrivedAtHaulSource` → `haul_pick_up`（`sim.rs:2874`）把物品放入 `pawn.carried`；到达目标格返回 `ArrivedAtHaulCell` → `set_haul` 进入 `HaulStage::Delay` → 计时后放货（`haul_start_carry`/`haul_interval`，`3041`、`3078`）；完成返回 `Ended(true)` → `end_job`（`1488`）清预留、起 1-tick `Wait` 姿态或重新思考。期间门、阻挡重寻路、被抢占（`check_for_job_override`、玩家 `MoveTo`、`die`/`downed`）均会打断并回到 `end_job`/`find_and_start_job`。

### (5) 实体如何存储、索引、查找、销毁？

- **存储**：`Sim.pawns: Vec<Pawn>` 是全部 pawn；`Map` 中 `items: Vec<Item>`、`structures: Vec<Structure>`、`constructibles: Vec<Constructible>`、`doors: Vec<Door>`、`plants: Vec<Plant>` 均为保序 `Vec`；按格数据（地形/建筑/材质/屋顶/植物索引/仓库/种植区）是 `Grid<T>`；ID 单调分配（`Sim.next_pawn_id`，`sim.rs:526-527`；`Map.next_item_id`，`map.rs:504`）。
- **索引**：默认没有 id→下标的常驻索引；`Sim::pawn(id)`/`pawn_mut(id)` 与 `pawn_at(cell)` 线性扫描（`sim.rs:469-485`）；`Map::item(id)` 等也线性/旁路索引；`Map.plant_index: HashMap<ItemId, usize>` 是唯一显式 id 索引且 `#[serde(skip)]`（`map.rs:372-375`），读档 `reindex_plants()`；`DefId` 是表下标（`typed.rs:18-60`）；`Regions.grid: Grid<Option<RegionId>>` 是格→区域的稠密索引（`region.rs:119-131`）。
- **查找**：工作搜索通过 `Map::items()` 过滤（`work.rs:562-569`），区域/房间查询 `region_at/room_at/connected`（`region.rs:227-241`、`422`）；`ReservationManager.rows`/`DestinationManager.rows` 线性匹配（`reservation.rs:84-124`、`276-300`）。
- **销毁/移除**：Pawn 不物理从 `Vec` 删除，而是 `health.dead = true`（`die()`，`sim.rs:1132-1158`），`tick()` 跳过死亡者，尸体由 `corpses: BTreeMap<ItemId, PawnId>` 关联，`sync_corpses` 生成/移除尸体物品；物品通过 `take_from_item`（`map.rs:1260`）减堆或销毁；植物 `remove_plant`（`map.rs:953`）；建筑拆除时 `power_despawned` 计划注销电网（`sim/power.rs:107-137`）；`Map` 的 `retain`/`remove` 调用后往往要 `refresh_path_grid`（`sim.rs:3202-3212`）并 `rebuild_regions`（`3216-3223`）维护派生一致。

### (6) 寻路/空间查询怎么做、复杂度与缓存？

- **寻路**：`PathGrid { costs: Grid<u32>, full_buildings: Grid<bool> }`（`path.rs:27-32`），代价由 `Map::build_path_grid` 从地形 `pathCost`、建筑、植物、物品、框架与 `fillPercent > 0.99` 生成（`map.rs:1278-1341`）。A* `search`（`path.rs:332-420+`）使用面积大小的 `Vec<Node>` 每次搜索初始化（O(area) 内存与清零），4 叉堆 `Frontier`，邻接固定 N/S/E/W/NE/SE/SW/NW，octile 启发式 ×13×strength，重开阈值 `ceil(card*0.8)`；最坏 O(area log area) 扩展；`find_path_touch` 改变终点条件（`304-330`）。移动代价 `MoveCosts::from_move_speed`（`107-136`）与 `step_cost`（`139-158`）。
- **缓存/重建**：`PathGrid` 不增量更新，任何建筑/植物/物品变化触发 `refresh_path_grid()`（`sim.rs:3202-3212`）重建整张图；只有当任意格可走性变化时才 `rebuild_regions()`（全图 `Regions::build`，`region.rs:152-179`），并把旧房间温度 `remap_room_temps`、把变化房间入队自动屋顶（`sim.rs:3216-3223`）。
- **空间查询**：粗粒度 `Regions`（12×12 块内同类型 4 连通分量、Portal 门、link 边界段）用于 BFS 随机格/随机可达格（`region.rs:442-475`、`cell_finder.rs`）、工作目标的区域优先搜索（`work.rs:486-526`，前 30 区域）、安全温度房间查找（`think.rs:604-632`）；网格级精确查询靠 `Grid` 直接索引；没有四叉树/哈希桶。复杂度：region BFS O(regions+links)，`closest_thing_global` O(候选数 × (can_reach 的 A* 成本))。
- **其他缓存**：`light_key` 以 `structure_revision` 缓存 `Map.light`（`sim/lighting.rs:88-115`）；`room_temps.data` 以 `roof_revision` 缓存（`sim/temperature.rs:214-252`）；`health::state_key` 缓存派生 downed/dead 判断（`health.rs:924-952`）；`steady_order`/`wild.order` 缓存洗牌后的格子序（`sim/steady.rs:18-29`、`sim/farming.rs:497-503`）。

### (7) 世界如何生成、随机性/种子如何管理？

- **世界种子**：`TileInput { world_seed: String, tile: i32, size, hilliness, biome, starting_map, forced_rocks, ore_blotches_override }`（`native_mapgen.rs:97-114`）；`map_seed = hash_combine(stable_string_hash(world_seed), tile*397)`（`native_mapgen.rs:140-156`）；三个 GenStep 子流由 `hash_combine(seed, SEED_PART_*)`（`826_504_671`、`1_182_952_823`、`262_606_459`，`native_mapgen.rs:18-24`）分别 `push_state_seeded`/`pop_state` 隔离，并记录 `step_streams`。
- **生成管线**：自然岩类型 `natural_rock_types`（`native_mapgen.rs:184-245`）→ `RockNoises` Perlin（`276-300`）→ 海拔/肥力（`elevation_module`，`247-274`；14 个顺序抽签构造 Displace/StretchX/RotateY/ScaleBias/Times）→ 岩石与薄/厚天然屋顶（e>0.7、>0.7×1.04/1.14），去掉 <20 格的屋顶组（`384-407`、`443-477`）→ 矿脉 `scatter_ores`（`479-578`）→ 地形 `terrain_step`（patch makers + 肥沃度阈值 + 岩石 `naturalTerrain`，`675-749`）→ `to_map` 写网格（`38-53`）。测试地图走 `mapgen.rs:76-116`；`scenario.rs` 负责起始物品。
- **运行时随机**：`Rand { seed, iterations, stack }` 计数器式 MurmurHash（`rand.rs:30-84`），`Sim::with_seed(defs,map,seed)` 初始化（`sim.rs:274`）；世界地图生成使用独立 `Rand::new(0)`+`push_state_seeded`（`native_mapgen.rs:346-352`）；`steady_seed`、`ingest_order`、`room_temps` 等随存档保存（`save.rs:51-79`）；所有周期抽签都走 `rng` 且刻意为保持抽签次数一致而写（`sim/combat.rs:178`、`think.rs:358-392`）。
- **确定性的边界**：`docs/status.md:72-73` 自述“Random draws generally differ from the game's, so behaviour that depends on them matches in rules, not in exact outcomes”；即 RNG 算法与原游戏同构，但种子/调用顺序并非处处已对齐（未实现行为导致抽签次数不同）。

### (8) 存档/读档/版本迁移覆盖哪些状态、如何一致？

见 §9.1：`SaveGame { version, defs_fingerprint, tick, map, pawns, next_pawn_id, rng, reservations, destinations, next_job_id, ingest_order, use_work_priorities, enroute, wander, default_update_rate, latitude, outdoor_temperature, wild, start_day_of_year, climate, longitude, next_temperature_refresh, room_signatures, queued_roof_rooms, roof_collapse, steady_cycle, steady_seed, room_temps, corpses, power, research, projectiles, bills }`（`sim/save.rs:40-90`）。不存并与重建的派生：`path_grid`、`regions`、`job_defs`、`recipe_filters`、`stored_counts`、`map.light`、`plant_index`、`mood` 缓存/`joy.last_gain_tick`/bill `next_search_tick`（`save.rs:1-10`、`133-152`、`214-252`）。版本：`SAVE_VERSION = 1`，`version != 1` 直接 `LoadError::Version`；一致性：`defs_fingerprint`（FNV-1a 于 16 张表 defName 序列，`93-124`）不一致则 `LoadError::Defs`；迁移：无，`serde(default)` 只提供字段级向后读取，不提供版本迁移。`[推断]` 一致性目标是“同一 Def 数据、同一代码版本下存读档等价”，已通过 `forget_unsaved_state` 与重建派生保障到当前覆盖范围；跨版本/跨 Def 不保证。

### (9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？

- **作者已用的手段（都有源码证据）**：hash 错峰 `hash.rs:8-40` + `sim.rs:1356-1460`；相机分频 `rimworld_sim/src/camera.rs:47-89` + `view.rs:154-182`；region 剪枝 `work.rs:486-526`；抽样扫图 `sim/steady.rs:39-55`、`sim/farming.rs:521-527`；派生缓存（光照 `sim/lighting.rs:88-115`、房间数据 `sim/temperature.rs:214-252`、健康状态键 `health.rs:924-952`）；地图 revision 驱动渲染重建（`graphics.rs:507-515`、`map.rs:358-400`）；加载时只排序一次 XML（`loader.rs:59-61`）；dev 依赖 `opt-level=3`（`Cargo.toml:34-39`）。
- **仍存在/未解决的瓶颈**（`[推断]`，触发条件见 §12 表）：`can_reach` 每候选跑一次 A*（`work.rs:211-233`、`403-405`）；空物品列表重建在每次 `try_issue_job` 的 giver 上（`work.rs:562-569`）；`Sim::pawn/pawn_at` 与预留表线性（`sim.rs:469-485`、`reservation.rs:84-124`）；A* 每搜索分配 `area` 个 `Node`（`path.rs:357-368`），且路径被阻挡时立即重寻路（`sim.rs:4205-4208`）；每次思考重建一批 Vec（`sim.rs:3484-3686`）；`tick_plants` 先为所有植物建三个 Vec 再判断 `due`（`sim/farming.rs:396-425`）；`tick_projectiles` 每弹每 tick 推进并按分频做碰撞（`sim/ranged.rs:760-819`）。这些都与“先保证确定性/可读性、规模目标只有几十到几百”的设计定位一致（`README.md:151-152` 建议 `--release`，无基准数据）。

### (10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？

按侵入从小到大：
1. **数据级新内容**：新 `ThingDef`/`TerrainDef`/`RecipeDef`/`ThoughtDef`/`WorkGiverDef`/`ThinkTreeDef`/`ScenarioDef`——只改/加 XML 与 `PackSource`（`rimworld_defs/src/loader.rs:45-80`）；其中需要被模拟读取的字段在 `typed.rs` 加类型化视图（`typed.rs:3396`），否则只对 UI/数据可见。
2. **新玩家命令（如“生成物品/移动地形/召唤生物”）**：在 `Command` 枚举（`sim.rs:115-118`）加变体，在 `Sim::apply`（`sim.rs:654-682`）里做校验+调用既有内部 API：`Sim::spawn_item`（`sim.rs:3226-3230`，自带 `refresh_path_grid`）、`damage_pawn_full`（`sim.rs:934`）、`map.set_terrain`/`set_terrain_layered`（`map.rs:1023`、`1031`）后调用 `refresh_path_grid`（`sim.rs:3202`）；确保 `Pawn`/`Map` 新字段有 `#[serde(default)]` 以兼容存档（`sim/save.rs:60-90`）。前端在 `ui/gizmo.rs` 或 `interact.rs` 挂按钮/快捷键即可。
3. **新行为/新 AI 能力**：优先用 `ThinkNode_SubtreesByTag` 的 `insertTag/insertPriority` 注入新思考树（`think.rs:327-340`、`rimworld_defs/src/think.rs:82-100`，无须改现有树）；新增一个 `JobGiver_*` 分支在 `eval_inner`（`think.rs:393-569`、`_ =>` 兜底在 `570-573`）和新 `JobKind` 变体 + `start_job` 预留分支 + `tick_job` 分派；新条件在 `condition()`（`think.rs:667-701`）。对于“上帝权力”，也可直接加一个 `JobGiver_`/Job 而不经过 Work 系统。
4. **新工作类型**：实现 `WorkGiver`（`work.rs:257-342`）+ 注册到 `work_giver_for`（`think.rs:832-1014`）+ 若需要新的前置条件则 `pawn_can_use`（`work.rs:352-364`）；工作类型顺序由 Def 的 `naturalPriority` 与玩家优先级公式决定（`work.rs:129-173`），无需改调度器。
5. **新设计器/区域工具**：加 `OrderDesignator`（`sim/designators.rs:28-39`）+ 校验/执行（`45-120`、`292-360`）+ 前端 `ui/designator.rs` 的 `Des` 与 `designate`（`663-710`）与 `ui/mod.rs` 工具枚举。
6. **新宏观系统（如简单事件/灾害）**：最干净的是作为 `Sim` 的新子系统 `impl Sim` + `tick()` 中固定位置调用（`sim.rs:860-881` 末尾、`update_power_nets` 之前或 `refresh_light` 之后），并在 `SaveGame` 加 `#[serde(default)]` 字段（`sim/save.rs:60-90`）；若要由“场景/剧本”触发，可扩展 `scenario.rs`（`scenario.rs:11-150`）。
7. **避坑**：不要改 `HashMap` 为迭代参与结果的容器；不要让新逻辑改变既有 `rng` 抽签次数（否则所有下游随机序列偏移）；新增周期任务用 `is_hash_interval_tick` + `id_number` 错峰（`hash.rs:28-39`）；不要在 `Update` 里直接改 `Sim`（应走 `Command`/`Sim` 方法）；新增并行前先解决 `PathGrid`/`Regions` 的重建与 RNG 分片 `[推断]`。

---

*本报告配套文件：`READING_LOG.md`（逐文件台账）、`ESSENCE.md`（精华提炼卡）、`APPENDIX.md`（字段表/常量表/伪代码/锚点索引）、`notes/`（Agent Notes，经 `write-notes-like-deepseek` 校验）、`EXTRA_INDEX.md`（额外文档索引）。*
