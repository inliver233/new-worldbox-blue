# 专题 20：工程化、测试、社区治理与避坑总览

> 专题定位：从 43 个开源/闭源逆向项目与前作两轮复盘中，提炼《新世界盒》可直接落地的工程规范、测试策略、社区与 Mod 治理，以及一份带源码锚点的跨项目“避坑红宝书”。 | 核心相关项目：13-widelands、18-cataclysm-dda、23-thrive、14-space-station-14、07-keeperrl、19-citybound、08-dwarfcorp、10-project-porcupine、11-porcupine-fork、29-phos、30-worldbox-llm、31-neomodloader、33-zhulu-rebuild、34-worldbox-multiplayer、32-worldbox-mcp、36-df-structures、01-ashfolk、20-powder-toy、24-alien、27-neighborly、02-gaia-maker、04-songs-of-foss、06-rim-rs、12-mindustry、17-project-alice、28-cultivation-world-sim 等（通读 43 份 SUMMARY，回查 22 份 REPORT） | 置信度：高（50 余条源码锚点回读 `repos/` 核验；社区/治理结论依据仓库 README、CONTRIBUTING、LICENSE 与报告自述，部分为归纳）

## 一句话结论

工程化首选路线是“Rust workspace 分 crate（模拟内核零引擎依赖）+ 一条 `verify` 机器门禁 + 确定性/存档/内容三层回归 + 声明式 Mod overlay 与稳定 API”；社区治理从第一天按自有引擎的公开契约设计，不复制闭源宿主的反射补丁路线。

## 执行摘要（≤600 字）

43 个项目的工程成熟度呈明显两极：`14-space-station-14`、`13-widelands`、`23-thrive`、`17-project-alice`、`33-zhulu-rebuild`、`01-ashfolk` 把 CI、无头回归、确定性对拍、内容 lint、契约测试做成了日常；`02-gaia-maker`、`05-stella-dei`、`19-citybound`、`29-phos`、`30-worldbox-llm` 则用实锤证明“无测试、无门禁”如何让缺陷长期潜伏。前作两轮停在半路的主因不是技术栈，而是 18 条根因（L-01…L-18）：双真源与多内核镜像、身份/显示/账本脱节、广度先于深度、验证与数字口径失守。

可复用的最佳实践收敛为：单一真源与生成式契约；`wb_headless` 与正式入口同源；双实例逐 tick 校验和 + 存档往返 + 长跑守恒；内容加载期严格校验与未读字段审计；版本化存档与显式迁移链；补丁/Mod 登记表与启动回查；限频告警而非空 catch；贡献指南 + AI 政策 + 许可证 + 兼容矩阵。

最大分歧：重型门禁 vs 原型优先（G22）、严格校验 vs 宽松容错（G21）、声明式数据 vs 运行时脚本/反射（G09）、全量快照 vs 种子+差分（G12/G20）、单线程确定性 vs 多线程预算（G14/G16）。裁决均为“分阶段”：M0 即立轻量骨架与确定性三件套，V0 垂直切片后再加严；内建内容严格失败、外部 Mod 宽松但告警；反射只限移植期。

对《新世界盒》的首要行动：M0 建 workspace 与 `verify`、`wb_headless`、`evidence-ledger`；V0 前只保确定性、存档、内容 lint 三条红线；把本专题 48 条红宝书与 14 条风险清单写入 15 章与 16 章门禁。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 13-widelands | 13 条 CI、无头回归脚本、确定性同步流、AI 内容政策 | 强 | `13-widelands:regression_test.py:178-181`、`13-widelands:README.md:169-175` | `--homedir` + `--fail-on-errors` 跑场景地图与存读循环；README 明文拒收纯 AI 生成提交 |
| 18-cataclysm-dda | Catch2、未读字段审计、旧档迁移、数据一致性检查 | 强 | `18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`、`18-cataclysm-dda:src/player_activity.h:54-73` | 未读字段报告 + 旧档金样；反例是公共动作结构堆废弃字段与双轨处理器 |
| 23-thrive | xUnit/gdUnit4 双测试栈、开发 CLI、内建 benchmark、ECS 生命周期守卫 | 强 | `23-thrive:doc/testing.md:12-21`、`23-thrive:src/general/base_stage/WorldSimulation.cs:358-367` | 快测与引擎内测分离；更新期禁止创建实体；Auto-Evo 显式种子仍不保证确定 |
| 14-space-station-14 | 20+ CI、YAML Linter、310 集成测试、BenchmarkDotNet、分析器与源码生成 | 强 | `14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`14-space-station-14:.github/workflows/build-test-debug.yml:53-61` | 起真实 server/client 校验全部原型；PR 上跑单测、集成测、lint；README 拒收低投入/整包 AI 贡献 |
| 07-keeperrl | `check_serial.sh`、PrettyArchive、KeyVerifier、注释掉的测试 | 中 | `07-keeperrl:check_serial.sh:1-20`、`07-keeperrl:test.cpp:59-82` | 只比字段名集合的序列化门禁防不了顺序/分支漂移；单测被整段注释 |
| 19-citybound | 单线程 Actor 运行时、夜间工具链、`static mut`、空壳决策链 | 中 | `19-citybound:cb_server/main.rs:36-50`、`19-citybound:cb_util/src/random.rs:42-44` | 无测试、UUID 用 `thread_rng` 破坏跨会话稳定 ID；以“作者自承忽视技术债”为反面教材 |
| 08-dwarfcorp | 空 catch、静态全局、后台线程建 GPU 资源、`TypeNameHandling.Auto` | 中 | `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232`、`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71` | 更新循环静默吞异常；时间用 `ElapsedGameTime.Milliseconds`；静态 `Library` 难多实例/难测试 |
| 10-project-porcupine | 无加载期校验、参数树序列化缺陷、需求死分支、每瓦片 GameObject | 中 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`、`10-project-porcupine:Assets/Scripts/State/NeedState.cs:19-35` | `ToJson` 只写首键；`needPercent` 从不赋值；17 个测试文件仍掩盖核心缺陷 |
| 11-porcupine-fork | 同源缺陷延续 + 新缺陷（温度扩散恒真重建、原型不刷新） | 中 | `11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208`、`11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160` | 分叉未清旧债又添新债；67 TODO/22 FIXME/3 HACK；原型初始化守卫阻止重进世界刷新 |
| 29-phos | 无测试无 CI、枚举契约漂移、只展示不生效、场景数据质量 | 中 | `29-phos:backend/app/services/ai_service.py:866-870`、`29-phos:backend/app/services/game_engine.py:852-856` | 提示词与引擎枚举两套名；`at_war_with` 无写入入口；1544 条关系 714 不对称 |
| 30-worldbox-llm | 纯 LLM 写状态、无持久化/超时/鉴权、双份 sanitize | 中 | `30-worldbox-llm:server.js:288-295`、`30-worldbox-llm:server.js:333-344` | 公共部署成共享 Key 消耗器；人格与格式契约分两条 system 消息是正面亮点 |
| 31-neomodloader | 事务式启用计划、依赖图、Roslyn 编译、特征 DAG、Workshop 治理 | 强 | `31-neomodloader:services/InstalledMod.cs:80-84`、`31-neomodloader/api/ModFeatureManager.cs:80-90` | 不能卸载是结构性限制；依赖只有 UID 无版本约束；新下载默认禁用值得抄 |
| 33-zhulu-rebuild | 补丁登记表 + 启动回查、零依赖 41 套件测试、快照 v5、契约测试、事故档案注释 | 强 | `33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`、`33-zhulu-rebuild:Tests/TestRunner.cs:38-50` | 字符串类型名补丁曾致 5 守卫全空枪、人口 3000→300；补丁登记与回查制度化 |
| 34-worldbox-multiplayer | 权威主机镜像、周期快照禁用、分档差分、逐写入口 Prefix、无测试工程 | 强 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-159`、`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:618-625` | 快照是整世界重载而非保险；Follower 必须逐写入口切断；服务端不校验载荷 |
| 32-worldbox-mcp | 反射桥、主线程调度器、真机兼容矩阵、依赖事故记录 | 强 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40`、`32-worldbox-mcp:docs/game-api-notes.md:326-336` | 排队 deadline 不是看门狗；依赖升级在加载期即破坏插件；真机矩阵显式标未验证版本 |
| 36-df-structures | XML 结构 IDL、CI 尺寸 diff、早失败校验 | 强 | `36-df-structures:.github/workflows/check-type-sizes.yml:1-15`、`36-df-structures:tools/generate-type-size-comment.py:18-26` | 生成器对非法 XML 直接 die 值得学；尺寸 CI 仅 PR 触发且忽略全新增类型 |
| 01-ashfolk | Vitest+Playwright、zod 边界、biome 分层 lint、生成指纹、作者自述痛点 | 强 | `01-ashfolk:docs/plan.md:67-68`、`01-ashfolk:docs/plan.md:685-694` | 帧字段三处手工同步；明确“不做按版本存档迁移”，靠指纹拒绝而非修补 |
| 20-powder-toy | 快照差分、RNG 入快照、固定顺序、legacy 双轨、跨元素硬编码 | 强 | `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-25`、`20-powder-toy:src/common/tpt-rand.cpp:10-24` | 可撤销/可回放的样板；反例是 legacy 双轨与热路径整图分配 |
| 24-alien | CUDA Graph、静默失败、不可复现随机、每 tick 同步读回 | 中 | `24-alien:source/Engine/Impl/GarbageCollectorKernelsService.cu:25-32`、`24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:112-130` | 条件分支做主机读回导致 GC 不能入图；随机来自主机 `rand()` |
| 27-neighborly | 定义编译器、Pydantic 校验、声明字段不接线、可逆规则漏洞 | 强 | `27-neighborly:src/neighborly/defs/defaults.py:758-762`、`27-neighborly:src/neighborly/helpers/relationship.py:204-208` | 岗位 `requirements=[]` 硬编码；`remove_social_rule` 误调 `add_rule` |
| 02-gaia-maker | CI 跑 `cargo test` 但 0 测试、serde 静默忽略、OnceLock 误用 | 中 | `02-gaia-maker:.github/workflows/ci.yml:20-28`、`02-gaia-maker:src/planet/misc.rs:118-121` | “有 CI 配置”不等于“有测试”；`ConstantDist` 上下界相同 |
| 04-songs-of-foss | 无 CI、隐式暂存区、固定地址 DLL、README 与代码不一致 | 中 | `04-songs-of-foss:sote/libsote/libsote.lua:125-140` | `VirtualAlloc` 固定地址不可移植；全局暂存变量复用易污染 |
| 05-stella-dei | 107 处 TODO、模拟内嵌 GL、并行写竞争被注释合理化 | 中 | `05-stella-dei:src/simulation/planet.zig:466-472` | “几乎看不出”不是正确性论证；模拟内嵌渲染导致无法无头 |
| 06-rim-rs | 4 crate workspace、模拟 crate 零 Bevy 依赖、`unsafe_code=forbid`、DefId 下标 | 强 | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10` | 依赖方向与无头设计是正面样板；存档存表下标 + `serde(default)` 是反例 |
| 09-goblin-camp | 上帝类、厚实体、Python 桥未接入构建、无测试 | 中 | `09-goblin-camp:Source/Entity/NPC.cpp:655-662` | `Game.cpp` 3,004 行、`NPC.cpp` 3,634 行；唯一单测只测 `Coordinate` |
| 12-mindustry | 注解代码生成、revision JSON 迁移、后台预算寻路、legacy 版本 if | 强 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60`、`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131` | 字段级迁移构建期自动维护；跨线程无锁访问与 `catch(Exception ignored)` 是实锤坑 |
| 16-veloren | rtsim 独立表、`SlowJobPool`、版本不符硬清空 | 中 | `16-veloren:rtsim/src/data/mod.rs:35-40`、`16-veloren:common/src/slowjob.rs:44-52` | 离屏表 + 提升/降级；`CURRENT_VERSION` 升级即硬清 rtsim 数据 |
| 17-project-alice | 单一 schema 生成、确定性矩阵、双实例逐 tick 校验、无头 CSV | 强 | `17-project-alice:tests/determinism_tests.cpp:95-119` | 确定性回归与存档往返等价可直接借鉴；文档与代码代差需以代码为准 |
| 25-fantasy-map-generator | 245 测试文件、Playwright、步骤管线、`Math.random` 全局替换 | 中 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:30-34` | 测试面宽；全局替换 `Math.random` 使任何新增随机调用都改结果 |
| 26-worldengine | 离线生成管线、文档宣称雨影未实现、`is_applicable()` 未调用 | 中 | `26-worldengine:worldengine/simulations/precipitation.py:31-45` | 文档/README 与实现不一致；引用前回代码 |
| 35-dfhack | XML IDL + Lua + C++ 插件、文档漂移、轮询事件 | 中 | `35-dfhack:library/LuaTools.cpp:506-512`、`35-dfhack:library/modules/EventManager.cpp:1304-1308` | 性能文档写 256 实际 16384；`find("severed part")` 未比 `npos` |
| 28-cultivation-world-sim | LLM 网关与测试模式、契约边界、空壳相位、死配置 | 强 | `28-cultivation-world-sim:src/utils/llm/client.py:281-292`、`28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-14` | 任务名即路由、失败封闭、不触网值得抄；空函数占相位与 mock 制造“仍在运行”假象 |
| 03-worlds | 事件驱动、表达式 DSL、无持久历史 | 中 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2280` | 事件消息 10 秒淡出且不入档，是“历史必须持久化”的反例 |
| 21-sandspiel / 22-sands-of-rust | 写戳/奇偶扫描；CPU 参考实现与 GPU 漂移；测试占位 | 中 | 见 `reports/21-sandspiel/REPORT.md`、`reports/22-sands-of-rust/REPORT.md` | 两份实现不共享规则定义必然漂移；测试仅 `1+1=2` 占位 |
| 37-procgen-links / w01 / w02 / w03 / w04 / w05 / w06 | 资料清单与百科/文档站 | 弱（旁证） | `37-procgen-links:SUMMARY.md`、`w06-modloader-wiki:SUMMARY.md` | 文档站大量 Outdated/Placeholder；w06 揭示实例直引可热替换原型的坑 |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。编号 C1–C14 与预扫描的 C 编号无关，仅为本专题内部编号。

**C1（单一真源与生成式契约）** 结论：凡是“多处必须一致”的东西（帧字段、存档段、枚举、协议、工具清单、补丁表）只允许有一份定义，其余由生成或启动期断言产生。
- 机制：`01-ashfolk` 在 `docs/plan.md:67-68` 自述帧字段要在 `frame.ts`、`FrameBuilder`、`frameBuffers` 三处同步，漏一处即 detached buffer；`17-project-alice` 用单一 `dcon_generated.txt` 生成存储、序列化、校验与 checksum 标签；`12-mindustry` 用注解三轮生成实体、Groups 与 IO，并自动维护 revision JSON；`36-df-structures` 用 XML 结构 IDL 同时生成 C++/Lua 反射与 `find(id)`；`33-zhulu-rebuild` 把补丁登记集中到 `ZhuluPatchRegistry.cs:56-70`，并在启动期用 `Harmony.GetPatchInfo` 回查是否真挂载；`32-worldbox-mcp` 因工具数手写在 6 个文件漂移 3 次，最终引入 `scripts/gen-docs.py --check`。
- 为什么：前作 L-14 的“加一个模块改四处、加一个字段改六处”与 `01-ashfolk` 的帧三处同步是同一根因；手工同步的错误在编译期不可见、只在运行时以诡异方式爆发。
- 代价：前期要写 schema、宏或生成器，调试生成器比手写慢；生成物需要入库策略（生成物与源同 PR 更新、CI 检查无脏 diff）。
- 适用条件：字段数 > 20、跨进程/跨线程边界、存档格式、Mod/工具对外契约。若只是一个 5 字段的局部结构体，不必上生成器。

**C2（workspace 与依赖方向：模拟内核零引擎依赖）** 结论：模拟核心必须是独立 crate、零渲染/引擎依赖，可无头运行、可单测、可回放。
- 机制：`06-rim-rs` 的 `crates/rimworld_sim/Cargo.toml:9-14` 只依赖 `rimworld_defs/thiserror/serde/serde_json`，Bevy 只在前端 crate；`23-thrive` 的 `WorldSimulation` 纯模拟 ECS + Godot 节点只做投影，且明确被否方案 `godot-scene-tree-as-gameplay-simulation`；`02-gaia-maker` Bevy 只做壳；`01-ashfolk` 模拟在 Worker、主线程只持镜像；`05-stella-dei` 模拟内嵌 GL 调用导致无法无头运行（`src/simulation/planet.zig:466-472` 甚至用注释合理化并发竞争）。
- 为什么：无头是确定性回归、长跑、基准、回放、联机与本专题全部门禁的前提；引擎节点承载玩法状态会把帧率、场景树生命周期与模拟语义绑死。
- 代价：跨边界要设计帧契约/快照协议，调试需要 headless 工具链；早期看起来“多一层”。
- 适用条件：所有要长期迭代、要 Mod、要回放/联机、要 AI 辅助测试的项目；纯 48 小时原型可后补，但第一周内应把 `sim` 拆出去。

**C3（无头入口与可复现命令）** 结论：`wb_headless` 的 `scenario / longrun / bench` 必须与正式 `World::new` 共用同一入口，一条命令可复跑并输出结构化 JSON。
- 机制：`17-project-alice` 的 `headless_run` 与真实对局共用主循环并输出月度 CSV；`13-widelands` 的 `regression_test.py:178-181` 用 `--homedir=<随机目录>`、`--fail-on-errors` 跑 `test/maps` 场景并做存档-重启读档循环；`23-thrive` 用 `dotnet run --project Scripts -- test/check` 统一开发入口；`33-zhulu-rebuild` 的 `Tests/TestRunner.cs:38-50` 是零依赖控制台运行器，41 个套件；`32-worldbox-mcp` 强调改依赖后必须做一次真实 `/capabilities` 冒烟；`14-space-station-14` 的 `Content.MapRenderer` 可在不启动服务器时把地图渲染成 PNG 做差异检查。
- 为什么：前作 L-11/L-13 证明“测试入口绕过正式入口”“冒烟通过被当成完成”是反复出现的失败模式；只有 headless 与正式入口同源，测试才证明玩家真正跑的东西。
- 代价：headless 模式要维护“不渲染但跑规则”的分支与输出格式；长跑与基准耗时，需要按需/夜跑而非每次提交。
- 适用条件：从 M0 起必须；小原型至少要有 `--headless --ticks N --seed S --dump DIR`。

**C4（测试金字塔与双栈）** 结论：测试按“纯函数单测 → 契约测试 → 集成/无头场景 → 长跑/基准 → 发布冒烟”分层，工具可以两套，但入口与阈值只有一套。
- 机制：`23-thrive:doc/testing.md:12-21` 把测试分为无需 Godot 的 xUnit 快测与 headless Godot 内 gdUnit4 测试，另有 benchmark 不进默认测试；`14-space-station-14` 有 `Content.Tests`（NUnit 31 文件）、`Content.IntegrationTests`（310 文件、池化真实起服起客）、`Content.Benchmarks`（BenchmarkDotNet）、`Content.YAMLLinter` 四类，CI 在 `build-test-debug.yml:53-61` 分别运行；`13-widelands` 用游戏内 Lua `lunit` 测试地图 + Python 回归；`18-cataclysm-dda` 用 Catch2 + 数据一致性检查；`01-ashfolk` 用 Vitest 370 文件/2089 个 `it` + Playwright 启动截图。
- 为什么：分层让快测在秒级反馈、集成测抓跨系统、长跑抓时间累积问题；`10-project-porcupine` 17 个 NUnit 文件、`11-porcupine-fork` 22 个单测文件仍有 `Parameter.ToJson` 丢键、需求死分支等核心缺陷，证明“测试文件数”不是质量指标，测试必须盯契约。
- 代价：集成测试启动慢、易 flaky（SS14 用池化与 30 秒超时管理）；需要维护测试夹具与测试替身（`TestWorldSimulation`）。
- 适用条件：快测全项目必做；引擎内/集成测试在 V0 之后；长跑与基准进夜跑或手动门。

**C5（确定性回归：双实例逐 tick + 校验和 + 存档往返 + 回放）** 结论：确定性不是口头承诺，而是每次提交都跑的对照实验。
- 机制：`17-project-alice:tests/determinism_tests.cpp:95-119` 的 `compare_game_states` 并行跑两个实例、逐 tick 比 `checksum_key`，并有 1826 天存读等价、回放与 PRNG/浮点结合律回归；`13-widelands` 逻辑线程 + 同步流内 200 ms MD5 摘要、`SyncWrapper` 32 段摘要、失配写 `.wse` 并暂停，回放 `.wry` 在头部写 RNG 状态并先“从刚保存的初始存档重载”再重放；`20-powder-toy` 的 `SnapshotDelta.cpp:5-25` 定义快照差分的可逆语义，RNG 状态入快照（`tpt-rand.cpp:10-24`）；反面：`06-rim-rs` 的 `DefId` 存表下标、`23-thrive` 的 Auto-Evo 显式种子仍不保证整体确定（`AutoEvoRun.cs:57-60`、`CalculatePopulation.cs:67-69`）、`12-mindustry` 以“同步随机种子”当确定性同步被作者自己否定。
- 为什么：确定性回归能抓“并行顺序、遍历顺序、随机抽签次数、存档字段丢失、重入”等最隐蔽的缺陷；前作 K-02/K-04 与 `17-project-alice` 都证明双实例 + 存读往返是性价比最高的两件套。
- 代价：需要固定步长、显式 RNG 流、禁止 `thread_rng`/`Math.random`；长跑与双实例消耗 CI 时间；跨平台逐字节一致需额外数学函数白名单。
- 适用条件：P0 必须；联机/回放/Mod 越重越必须。若明确放弃确定性（纯表现层/独立小游戏），需在文档中写明边界。

**C6（内容加载期校验与构建期 lint）** 结论：内容错误在加载期/CI 失败并指出 ID 与来源；对“未读字段”必须审计，不能静默忽略。
- 机制：`14-space-station-14` 的 `Content.YAMLLinter/Program.cs:81-92` 起真实服务端与客户端实例调用 `ValidateDirectory` 校验全部原型与静态字段引用，CI 在 PR 上运行；`18-cataclysm-dda` 的 `flexbuffer_json.cpp:249-262` 用 `report_unvisited()` 报告未读字段，配合 `init.cpp` 的一致性检查；`27-neighborly` 用 Pydantic 校验并附原始 JSON；`33-zhulu-rebuild` 有 `ModifierPipelineEquivalenceTests`、`SchemaV5Tests`、`PatchRegistryTests` 等契约测试；`36-df-structures` 的生成器对非法 XML、重名、位域不一致直接 `die`；反面：`02-gaia-maker` 的 RON 冗余项被 serde 静默忽略、`10-project-porcupine` 原型失败仍注册、`27-neighborly` 的 `DefaultJobRoleDef` 把 `requirements=[]` 硬编码使技能门槛全失效（`defs/defaults.py:758-762`）、`33-zhulu` 的 `Offices.json`/`UiLayout.json`/`Traits.json` 在源码零引用。
- 为什么：数据驱动把“编译期错误”变成“运行期静默错误”；未读字段与死配置会让作者以为改了有效、让玩家看到不一致。
- 代价：严格校验会让旧 Mod/旧数据立刻失败，需要迁移窗口；加载期起真实 server/client 较重（SS14 用 PoolManager 缓解）。
- 适用条件：内容 > 100 条或允许 Mod 时必做；自研内建内容用 `#[serde(deny_unknown_fields)]` + 引用完整性 + 处理器覆盖 + 图标唯一性 + 未读字段报告。

**C7（失败可观测与错误处理）** 结论：不允许空 catch；错误要带系统名、实体/内容 ID、限频告警与可检索 trace；主线程只做游戏调用，阻塞 I/O 留池线程。
- 机制：`08-dwarfcorp` 的 `WorldManager.cs:225-232` 用 `catch (Exception) { }` 静默吞掉整个更新系统的异常；`33-zhulu` 自述全库约 570 处空 catch；`24-alien` 的 `scheduleAddConnectionPair` 不检查返回值、`getConnectionIndex` 找不到返回 0；`32-worldbox-mcp` 的 `MainThreadDispatcher.cs:30-40` 注释明确“deadline 是排队 deadline，无法中断已开始的动作”，曾因主线程 `File.ReadAllBytes` 读 FIFO/大文件把游戏冻死；`14-space-station-14` 用 Prometheus 指标与剖析、`13-widelands` 有 `.wse` 失步报告、`33-zhulu` 有 `ZhuluGuard` 关键路径守护与 `ZhuluTrace` 2MB 截断 trace。
- 为什么：静默失败会把一次可定位的 bug 变成数小时的“系统悄悄停摆”；错误处理策略是工程文化的试金石。
- 代价：日志量与性能；需要分级（error/warn/info）、限频、采样与脱敏。
- 适用条件：所有项目；对 Mod/脚本边界尤其要隔离并限频告警，不能拖垮模拟。

**C8（数据驱动内容 + 声明式 Mod overlay）** 结论：内容用数据声明、支持继承/变体/标签与加载期校验；Mod 以 overlay 叠加并显式声明冲突，热点逻辑留在原生代码。
- 机制：`14-space-station-14` 的 YAML 多父继承 + partial `!Remove/!Clear/!Index`；`06-rim-rs` 的 XML Def 继承 + `DefId<T>`；`27-neighborly` 的 `definition_compiler.py` 处理 `extends/variants/tags`；`33-zhulu` 采用“代码内基线 + JSON 按 id 覆盖合并”，防止旧 JSON 静默阉割内置定义；`09-goblin-camp` 同名定义重置覆盖；`10/11-porcupine` JSON 组件 + Lua；`31-neomodloader` 的 `IModFeature` 特征 DAG 与 `ModFeatureManager.cs:80-90`；`01-ashfolk` 用 zod 判别联合在 Worker 边界校验命令；`13-widelands` 坚持“内容 Lua / 行为 C++ / 任务栈分离，热点不进脚本 VM”。
- 为什么：数据驱动是“300+ 物种、万级规则”可量产的前提（GAP-02/04/15）；但“数据驱动”不等于“所有逻辑塞 YAML”，`14` 作者自嘲事件表是“massive amount of YAML slop”，复杂选择逻辑仍应留代码。
- 代价：schema 设计与迁移成本；继承/覆盖语义（列表整体替换而非合并、不能删父组件）需要文档与校验；脚本 VM（若未来重访）有安全与性能代价。
- 适用条件：自有引擎首版 = 强类型 RON + 继承/标签 + 加载期校验 + 少量事件/行为钩子；脚本 VM 按 I-01 §E 为 deferred（不建 `wb_script`、不公开 ABI，仅保留类型/文档级端口预留与重访触发条件）；不采用反射 API 作为长期契约。

**C9（版本化存档与迁移链）** 结论：存档是权威数据，必须带版本号、显式 `migrate_vN_to_vN+1` 链、内容/生成指纹、原子写与多代备份，并用旧档金样测试。
- 机制：`33-zhulu-rebuild` 的 `ZhuluSaveCore.cs:55-70` 起以 v5 分区快照为唯一权威，`.tmp` + `File.Replace`、3 代备份、gzip 魔数识别、`world_id` 防串档，`ZhuluCompatibilityReport.cs:41-44` 启动自检分区数（期望 23）；`12-mindustry` 的 `EntityIO.java:47-60` 在构建期读取 revision JSON 做字段级迁移；`18-cataclysm-dda` 有版本号、有限旧版分支、编号迁移表与旧档金样；`09-goblin-camp` 有魔术字 `0x47434d50` + 版本 `0x01`；`16-veloren` 的 `rtsim/src/data/mod.rs:35-40` 版本不符即硬清空；`06-rim-rs` 的 `sim/save.rs:8-10` 明言存档不能跨 Def 数据迁移；`01-ashfolk` 的 `docs/plan.md:685-694` 明列“No per-version save migrations”，靠生成指纹拒绝而非修补。
- 为什么：前作 L-06 与调研反复证明“存档结构/内容变化”是玩家最不可接受的破坏；`33-zhulu` 的“宿主 `custom_data` 当权威曾致天命消失/串档”是反面教材。
- 代价：每个字段变更都要写迁移与测试；旧档金样占仓库空间；生成器变更要指纹守卫 + 玩家知情 UI。
- 适用条件：从第一天有可保存沙盒起就必须；地形层可单独用“种子 + 差分 + 指纹”压缩，其余用全量分区快照。

**C10（Mod 启用事务、依赖与失败回滚）** 结论：启用是一份可计算、可回滚的计划；依赖求解、冲突检查、失败回滚与“新下载默认禁用”是加载器的一部分。
- 机制：`31-neomodloader` 的 `ModEnablePlan`、`ModDepenSolveService` 三色 DFS 检查环/冲突/缺失依赖、`Commit/Rollback`、`ModCompileLoadService` 拓扑阶段并行编译；`ModDownloadService` 对新下载一律禁用并要求首次安全确认；反面/局限：`InstalledMod.cs:80-84` 明确 NML 无法卸载已加载 mod、禁用仅下次启动生效；`ModDeclare.cs:225-230` 注释说 `IncompatibleWith` 未实现但实际已生效；依赖只有 UID 无版本约束、`TargetGameBuild` 未校验。
- 为什么：Mod 生态一旦有 20+ 项，加载顺序、缺失依赖与半加载状态会成为最大支持负担；事务式计划把“启用到一半失败”变成可恢复状态。
- 代价：要维护依赖图、版本约束与冲突矩阵；运行期热重载/卸载需要隔离边界（脚本运行时或独立进程），成本高。
- 适用条件：支持 Mod 的项目；首版至少做“禁用/启用下次启动生效 + 依赖拓扑 + 失败回滚 + 新下载默认禁用”，并明确“不支持运行期卸载”的边界。

**C11（补丁/扩展登记与启动回查）** 结论：任何补丁/钩子都必须登记用途、目标与签名，并在启动期回查真挂载；禁止字符串类型名与“按方法名找签名”。
- 机制：`33-zhulu-rebuild` 的 `ZhuluPatchRegistry.cs:56-70` 维护补丁用途表、隔离与 `patch_mask.txt` 二分屏蔽，`ZhuluCompatibilityReport` 启动回查；`DegenerateCityGuardPatch.cs:9-16` 记录 v3 教训：`[HarmonyPatch("Docks", ...)]` 字符串类型名在 NML 动态程序集下被解析到 `0Harmony`，五个守卫全空枪，城市每帧 NRE、人口 3000→300；`31-neomodloader` 用 Harmony + MonoMod Detour + Mono.Cecil；`34-worldbox-multiplayer` 约 94 处 Harmony patch；`35-dfhack` 用 `VTableInterpose` 优先级链；`14-space-station-14` 用分析器与源码生成替代手工补丁。
- 为什么：补丁静默失败是闭源宿主 Mod 的头号事故源；登记 + 回查把“静默空枪”变成“启动即报错”。
- 代价：登记表本身要维护；版本升级要更新签名；回查增加启动时间。
- 适用条件：闭源宿主 Mod 必须；自有引擎应把扩展点做成公开稳定 API/钩子表，并同样保留“钩子覆盖测试”。

**C12（社区治理：贡献指南、AI 政策、许可证、兼容矩阵）** 结论：社区不是代码仓库的附属品，而是需要制度设计的产品面：贡献流程、AI 政策、许可证、版本兼容矩阵与真机验证状态要显式。
- 机制：`14-space-station-14` 的 `README.md:35-39` 拒收低投入或整包 AI 生成贡献（含代码、美术、文档），`CONTRIBUTING.md:1-9` 要求先读 codebase conventions 与 PR guidelines（最后大改 2025-12-06），翻译放 fork；`13-widelands` 的 `README.md:169-175` 明文拒收纯/大量 AI 生成内容并说明理由，13 条 GitHub Actions 分 job 跑构建/代码检查/clang-tidy/测试；`32-worldbox-mcp` 用 `docs/compatibility.md` 记录真机验证矩阵，诚实标注 0.3.0–0.3.3 “shipped DLLs that never loaded”，0.5.0/0.6.0 仅静态证据；反面：`36-df-structures`、`22-sands-of-rust`、`33-zhulu-rebuild`、`37-procgen-links` 仓库根均无 LICENSE（本地目录核验）；`11-porcupine-fork` 的 CONTRIBUTING 写 Unity 5.6.2 而 README 要 2017.4.22；`34-worldbox-multiplayer` 文档写 net8/Mongo 实际 net10/SQLite、README 端口与 csproj 不一致。
- 为什么：没有许可证=别人不能合法复用/贡献；没有 AI 政策=维护者被低质量 PR 淹没；没有兼容矩阵=用户以为“能编译就能加载”（`32` 的依赖事故证明能编译能测试≠能加载）。
- 代价：政策会挡掉部分贡献者（尤其小团队依赖 AI 辅助时）；兼容矩阵需要真机测试资源。
- 适用条件：开源/接受外部贡献的项目必须；单人项目至少要有 LICENSE、CHANGELOG 与“AI 辅助需自证测试/锚点”的规则；自研《新世界盒》建议采用“分级政策”：允许有测试与人工审查的 AI 辅助，拒收整包低投入生成。

**C13（性能基准进 CI 与完整口径）** 结论：性能是功能；基准报告必须带构建/数据/种子/硬件/口径，区分步耗时、帧率、实测倍速与吞吐，禁止把“请求 100×”写成“达到 100×”。
- 机制：`14-space-station-14` 的 `Content.Benchmarks` 用 BenchmarkDotNet 在真实地图 `saltern.yml`/`box.yml` 上跑 `PvsBenchmark`（玩家数 1/8/80）、`ComponentQueryBenchmark`、`GasReactionBenchmark` 等；`23-thrive` 有 `MicrobeBenchmark` 与 `test/code_benchmarks`（默认不进测试）；`13-widelands` 的回归脚本可加超时/ASAN；前作 `research-prior-lessons` 指出两套互不一致的三档 bench 表、旧构建成绩被继续引用，并给出 `git_sha/data_hash/seed/map/ticks/step_ms{p50,p95,p99,max}/throughput_sps/speed_requested/speed_achieved/peak_mib/save_bytes/host.renderer/software_renderer` 必填字段（PL-17）；`17-project-alice` 的 `profiling_tests.cpp` 已被注释，说明基准容易腐化。**自研数字口径（D-10，2026-12-18 回填）**：性能数字唯一来源是 `synthesis/blueprint/evidence-ledger.md`（v1.3 §7.2/§7.2.6 正式登记 EV-P01…P87，预留 EV-P88+）与 `synthesis/blueprint/PERF_BUDGET.md`（v1.2；§8 新原型实测对照）；预算数字唯一权威是 `CONTRACTS-R0.md` v0.3.2 §C-04；底稿为 `synthesis/blueprint/prototype-results.md` 及独立分卷（已产出 sim-core、script-bench、render-demo、content-schema、pixelfx 与 13 个 v1.3 原型；`wb_headless bench` 骨架已合 ToyDriver 占位、非生产指标，整机基线待产 EV-P88+）。引用原型数字必须带 `【原型实测·开发机】`（i7-12700H/20T、Win11、rustc 1.100.1 release、3 次中位、约 50% 后台负载，`[波动]` 仅按量级）与 `[原型未迁移]`（DR-06；不得当验收阈值）。
- 为什么：前作 L-10 证明“FPS 高不代表倍率达标、旧成绩不是当前结果”；`14` 的预算 cvar 与 benchmark 是把“性能是功能”落地的范本。原型实测进一步给出自研量级：EV-P01 CA 1024² 串行全量 1.79 ms/tick（占 1024² 默认档 4 ms 单步预算 44.8%）、EV-P02 2048² 7.74 ms/tick（占 8 ms 整步预算 96.8%，`[波动]`）；EV-P03 1024² 脏块跳过动态 0.408 ms、静止 2.1 µs、顶部降雨 0.773 ms、笔刷 0.080 ms（与全量逐字节一致）；EV-P14 存档 10 万实体 5.34 MiB 纯编码/解码 1.22/1.38 ms（FNV-1a 另 5.52 ms，应改 CRC32/blake3）；EV-P15 百万条调度全量 0.705 ms vs 相位分组 0.103 ms；EV-P10/P11 A* 短距 8.6 µs、长距 381 µs（384 预算只适短距）；EV-P12 流场 256² 建场 1.96 ms；EV-P05 并行 8T 4.65–5.25× 且与串行逐字节一致（EV-P16）。这说明 4 ms 单步预算下 1024² 全图 CA 已占 44.8%，必须活跃块 + 脏块 + 分频；2048² 全图串行不可行。
- 代价：基准机器/环境差异导致噪声；需要固定 runner 或按同机同构建比较；报告存储成本；原型数字带 `[波动]` 与开发机限定，不能当作目标机保证或验收阈值。
- 适用条件：M1 起建基线，M3/M5 起进门禁；每 M 报告至少含步耗时 P95、吞吐、峰值内存、存档字节。

**C14（决策笔记、独立审查与证据台账）** 结论：把“为什么、否了什么、代价是什么、何时重访”与代码一起版本化；审查报告固定 commit 并逐条裁决；数字只有一个带戳的来源。
- 机制：前作 `write-notes-like-deepseek` 制度（Problem/Decision/Alternatives/Consequences + 机械校验）与 K-12/K-13/K-14；`33-zhulu-rebuild` 的源码注释保存了完整的“事故档案”（字符串类型名、反射缓存、双前缀、读档时序等）；`32-worldbox-mcp` 的 `TODOS.md` 把死路记成可验证债务；`00-baseline-review.md` 要求每条吸收写清“改哪一节、依据哪个锚点、被否方案、验收测试”；反面：`17-project-alice` 的 `docs/save_file_formats.md` 写 zlib 实际 Zstd、`35-dfhack` 性能文档与代码不符、`26-worldengine` 宣称雨影未实现。
- 为什么：前作 L-12 与 `research-prior-lessons` §4 的可靠性审计表明，没有台账的数字会跨文档漂移；没有 Alternatives 的决定会被后人重走老路。
- 代价：写笔记与维护台账的时间；需要脚本校验格式与锚点存在性。
- 适用条件：所有非平凡决策；建议每个里程碑结束做一次独立审查（固定 commit、留“未核实项”）。

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 中与本专题相关的议题（G22、G21、G09、G12/G20、G14/G16、G03、G19 的工程面）并补充 4 组新冲突；每组给出正方最强论据、反方最强论据、适用边界与裁决建议。

### 冲突 1（G22）：重型 CI/机器门禁 vs 原型优先/手测

- **正方最强论据**：`14-space-station-14` 用 20+ CI、YAML Linter、310 个集成测试、BenchmarkDotNet 与分析器支撑了“数百系统、上万原型、多人预测”的复杂度；`13-widelands` 的 13 条 CI + 无头回归脚本抓出了自动保存依赖帧率等问题；`17-project-alice` 的确定性矩阵（双实例逐 tick、1826 天存读等价）是它敢于做 LLM JIT 对照的底气；`33-zhulu-rebuild` 的 41 套件契约测试（补丁登记、SchemaV5、ModifierPipeline 等价）在闭源宿主上守住了底线。
- **反方最强论据**：`02-gaia-maker`、`05-stella-dei`、`04-songs-of-foss` 在无测试/无 CI 下仍产出了有研究价值的模拟原型；`02` 甚至有 `cargo test` 的 CI 但 0 测试（`.github/workflows/ci.yml:20-28`），说明“形式上的门禁”收益有限；原型期把时间花在 CI 上可能挤占玩法验证；`10-project-porcupine`、`11-porcupine-fork` 有 17/22 个测试文件却仍存在核心缺陷，证明测试数量与工程质量不是线性关系。
- **适用边界**：探索性研究原型（不打算长期维护、不承诺存档兼容）可以只保留“固定种子复跑 + 关键公式金值”；一旦进入产品线（《新世界盒》M0 起），门禁收益随玩家可 Mod、要联机、要长跑呈指数上升。
- **裁决建议**：采用**分层门禁**而非“全有或全无”。M0–V0 前只强制五件事：`cargo fmt --check` + `clippy -D warnings`、纯函数单测、确定性双实例 2000 tick 哈希一致、存档往返、内容加载校验；V0 垂直切片通过后再加：无头场景三剧本、长跑守恒、样例档迁移、基准回归、契约测试。测试指标用“`01` MUST → 测试映射覆盖率 + 未覆盖清单为零”，不用测试总数。参考 `00-baseline-review.md` 的 PL-16/17/18/22 与 `research-prior-lessons` 的 K-02/K-03/K-04。

### 冲突 2（G21）：严格加载校验 vs 宽松默认容错

- **正方最强论据**：`14-space-station-14` 的 `Content.YAMLLinter` 在真实 server/client 上校验全部原型（`Content.YAMLLinter/Program.cs:81-92`），CI 在 PR 上运行（`build-test-debug.yml:53-61`）；`18-cataclysm-dda` 用 `report_unvisited()` 抓未读字段（`flexbuffer_json.cpp:249-262`）；`27-neighborly` 用 Pydantic 校验并附原始 JSON；`36-df-structures` 生成器对非法 XML 直接 `die`。这些项目的经验是：数据驱动把编译期错误变成运行期静默错误，必须在加载期拦截。
- **反方最强论据**：`w01-gleba-itch` 的 `define` 世界定义文件对旧版缺失字段用默认值补全，适合玩家手写 Mod 的渐进升级；`18-cataclysm-dda` 自己也有 `allow_omitted_members()` 放行与 `copy-from` 延迟队列，严格校验并非无代价；`02-gaia-maker` 的 RON 冗余项被 serde 忽略，作者以为配置生效——这恰是宽松的实锤危害；`10-project-porcupine` 的“原型失败仍注册”让半成品进入运行期。
- **适用边界**：内建内容/引擎级 schema 必须严格失败并指出 ID/字段/文件；玩家手写 Mod 或旧版存档导入可以“补默认 + 告警 + 报告”，但绝不能静默。
- **裁决建议**：三档校验：① 内建 RON 用 `#[serde(deny_unknown_fields)]`，未知字段/缺必填/引用缺失/枚举无处理器/图标缺失一律启动失败；② Mod overlay 允许声明 `schema_version`，旧版走迁移器，失败进“禁用并显示原因”而非半加载；③ 所有加载器输出未读字段报告与“死配置”报告，CI 对“配置键无调用点 / 任务名无调用点”双向核对（`28-cultivation-world-sim` 的 `history_influence` 死配置与 `RelationResolver` 零调用是反例）。

### 冲突 3（G09 + 社区）：声明式数据 + 编译校验 vs 运行时脚本/反射补丁

- **正方最强论据**：`14-space-station-14` 的 YAML 继承 + 效果/条件 DSL、`06-rim-rs` 的 XML Def + 类型化视图、`18-cataclysm-dda` 的 `generic_factory` + 未读字段审计、`27-neighborly` 的 `extends/variants/tags` 编译器，证明“声明式 + 加载期校验”能支撑 1,100+ 系统与上万原型；`13-widelands` 明确把内容 Lua、行为 C++、任务栈分离，热点不进脚本 VM。
- **反方最强论据**：`31-neomodloader` 用 Roslyn 运行时编译 + Harmony + MonoMod Detour 实现了 WorldBox 的 Mod 生态（特征 DAG、事务式启用、Workshop 治理），`33-zhulu-rebuild` 在闭源宿主上用 Harmony 做出了 6 万行文明系统，`10/11-porcupine` 用 MoonSharp Lua + Mono.CSharp 让 Mod 能写行为；`35-dfhack` 用 XML IDL + Lua + C++ 插件支撑了 DF 社区几十年。这些项目证明脚本/反射的扩展力是真实需求。
- **适用边界**：反射/补丁是“宿主不可改”时的唯一解，但代价是版本升级即碎、无 ABI、不可卸载（`31-neomodloader:services/InstalledMod.cs:80-84`）、字符串类型名静默空枪（`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）；声明式数据适合内容与规则，不适合所有复杂行为（`14` 作者自嘲 YAML slop）。
- **裁决建议**：《新世界盒》是自有引擎，**不采用反射/补丁路线**；Mod 方案按 `research-multiplayer-mod-llm` 的五阶段 overlay（Register→Load→Patch→Finalize→Hash），首版 RON + 继承/变体/标签 + 受控钩子（H01–H19 订阅点）；脚本 VM 只放低频扩展（Phase 2 数据行为 DSL，Phase 3 可选 WASM+WIT+fuel），热点与权威模拟留 Rust；对外 API 稳定、带版本号，并提供“注册表 + 稳定字符串 ID + 事件枢纽”而非私有成员。`31`/`33`/`34`/`32` 的教训写入 23 章：扩展点必须可测试、可卸载或有明确隔离边界、有启动自检。

### 冲突 4（G12/G20）：存档权威——全量快照 + 迁移 vs 种子 + 差分 + 指纹 vs 宿主容器/旁路文件

- **正方 A（全量权威 + 迁移链）**：`33-zhulu-rebuild` 用 v5 分区快照 + `world_id` + 原子写 + 3 代备份 + 旧档迁移测试；`09-goblin-camp` 用魔术字 + 版本 + `BOOST_CLASS_VERSION` + 读档重连；`18-cataclysm-dda` 有旧档金样；`12-mindustry` 构建期自动生成 revision 迁移。复杂 Mod 状态与多子系统状态需要权威快照。
- **正方 B（种子 + 差分 + 指纹）**：`01-ashfolk` 用种子 + 稀疏差分 + 32 位 `generationFingerprint`（`src/generation/generation-fingerprint.ts:45-60`）与 `LandChangedDialog`，体积小；`14-space-station-14` 地图只存与原型差异字段；`02-gaia-maker` 只存 `Planet`、`Sim` 读档重建；`34-worldbox-multiplayer` 用字段级 patch。反面是 `01` 的 0.6.4 河流改造让旧档把编辑恢复到新河道上，只能提示不能迁移（`docs/plan.md:85-91`）。
- **正方 C（宿主容器/旁路）**：`35-dfhack` 在不能改存档格式时写 `save/current/dfhack-*.dat` + 负数伪 ID；`31-neomodloader` 把 Mod 数据嵌进 `BaseSystemData.custom_data_string`；`33-zhulu` 早期把 `custom_data` 当权威导致天命消失/串档，最终改为快照唯一权威、`world_id` 仅作校验。
- **适用边界**：种子+差分适合超大且可由生成器重建的地形层；全量快照适合实体、关系、事件史、Mod 状态等不可重建数据；宿主容器/旁路只适合“不能改宿主”的插件，且必须带版本与迁移。
- **裁决建议**：自研默认 **全量分区快照 + 单一版本头 + 显式迁移链 + 内容/生成指纹 + 原子写多代备份 + 旧档金样**；地形基础层可单独“种子 + 差分 + `gen_version` 指纹”压缩，指纹不符时提供“旧生成器副本”或“拒绝并保留原档”两条路，不做静默修补。宿主/外部容器只放指针与元数据，不放权威状态（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSnapshot.cs:13-16` 的教训）。回应 Q29：`01-ashfolk` 的“不做按版本迁移”是特定治理选择（`docs/plan.md:685-694` 原文已核验），不能当作通用做法；回应 Q17：`30-worldbox-llm` 前后端 sanitize 漂移未回读源码复现，仍按报告证据标“中”。

### 冲突 5（G14/G16）：单线程确定性优先 vs 多线程/预算/GPU 卸载

- **正方（单线程确定性）**：`20-powder-toy` 单线程固定顺序 + RNG 入快照，换来可撤销/可回放；`17-project-alice` 单线程固定 tick + 块内并行 + 排序后串行提交；`06-rim-rs` 模拟核心单线程；`13-widelands` 逻辑线程 + 同步流 + 全局锁（但 `panel.cc:427-432` 自认锁过宽）。
- **反方（并行/预算/GPU）**：`14-space-station-14` 的每系统时间片预算 + 跨帧状态机 + 活跃集合；`12-mindustry` 后台寻路流场预算 `maxUpdate = 8 ms`、`updateFPS = 60`（`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26-28` 源码核验；旧报告写 12 ms/30 FPS 已按 D-06 纠偏）+ 发布式完成副本；`16-veloren` 错峰 + `par_iter_mut` + `SlowJobPool`；`24-alien` 全 GPU 内核 + CUDA Graph；`02-gaia-maker` rayon 双缓冲；`23-thrive` 后台 Auto-Evo 5–20ms/步。反方同时暴露代价：`05-stella-dei` 并行写竞争、`12` 主线程读/寻路线程写、`24` 每 tick 同步读回阻塞 Graph 与不可复现随机、`23` Auto-Evo 非确定。
- **适用边界**：需要逐字节回放/锁步/Mod 确定性的核心模拟层保持单线程或“只读并行→私有缓冲→串行提交”；渲染、寻路、流场、音频、资源加载、Auto-Evo 等可后台/预算化；GPU 只做视觉层，权威状态留 CPU。
- **裁决建议**：先串行确定性基线 + 双实例/黄金回放测试（`17`），再做块内并行与后台预算线程（`12` 的发布式只读副本）；重系统用同线程跨 tick 预算状态机（`14`）；临时暂停用引用计数/作用域令牌而非全局 bool（`14` `NodeGroupSystem.PauseUpdating` 反例）；每 tick 每瓦片 `new` 对象禁止进生产（`14` LINDA Archive 占 1/5 耗时、`20` `flood_water` 235KB 每次分配）。

### 冲突 6（新）：测试文件数量 vs 契约覆盖——"有测试"不等于"测试对了"

- **正方最强论据**：`01-ashfolk` 370 测试文件/2089 个 `it` + Playwright、`25-fantasy-map-generator` 245 测试文件 + Playwright、`10-project-porcupine` 17 个 NUnit 文件、`11-porcupine-fork` 22 个单测文件，说明项目在测试投入上是认真的。
- **反方最强论据**：`10-project-porcupine` 仍有 `Parameter.ToJson` 只写首键、`JobQueue` 先删后判、`NeedState` 死分支；`11-porcupine-fork` 仍有 `TemperatureDiffusion` 恒真重建、`PrototypeManager` 守卫；`30-worldbox-llm` 有 52 个后端单测却没有双端一致性；`22-sands-of-rust` 测试仅 `1+1=2` 占位且 CPU/GPU 参考实现已漂移；`07-keeperrl` 的 `testTimeQueue` 被整段注释、`check_serial.sh` 只比字段名集合。`research-prior-lessons` L-11 的结论是“测试数量 ≠ 行为正确”。
- **适用边界**：测试应覆盖“契约与不变量”，而不是只测纯函数或私有构造；对序列化、存档、工作队列、事件派发、规则表这些跨模块契约必须有往返/属性/端到端测试。
- **裁决建议**：采用“契约清单驱动测试”：每个模块在 `contracts.md` 或 schema 中列不变量（如 `Parameter` 往返等价、`JobQueue` 不丢任务、`NeedState` 可达、存档字段全覆盖、`remove_trait` 后新关系不套旧规则），CI 用“契约 → 测试名”映射表检查缺测；新增 bug 必须附“先失败后通过”的反例测试。测试评审只看“是否打到契约”，不看文件数。

### 冲突 7（新）：社区 AI 政策——拒收 vs 分级允许

- **正方（拒收）**：`14-space-station-14` README 明确不接受低投入或整包 AI 生成贡献（代码、美术、文档、issue、PR 描述）；`13-widelands` README 更严格，称纯/大量 AI 生成内容违反版权与质量目标，AI 生成 PR 可立即关闭。两项目都是大型多人维护社区，维护者评审时间是最稀缺资源。
- **反方（分级允许）**：`research-prior-lessons` 与《新世界盒》自身流程大量使用 AI 子进程做调研、写作、原型与测试（含本专题），完全禁止既不现实也会损失效率；`32-worldbox-mcp` 的 `TODOS.md`、`33-zhulu` 的事故档案注释说明 AI 辅助在“有锚点、有测试、有人审查”时能提高质量。
- **适用边界**：对外部贡献者的 PR，拒收“整包生成、无测试、无复现、无人工理解”的低投入内容；对项目内部/受信任协作者，允许 AI 辅助但必须提供：问题复现、测试、锚点/来源、人工审查记录与许可证合规声明。
- **裁决建议**：在 `CONTRIBUTING.md` 写“分级 AI 政策”：① 禁止提交未声明的整包生成内容与 AI 生成的受版权保护素材；② 允许 AI 辅助代码/文档，但 PR 模板要求勾选“已运行 `verify`、已读改动、已附测试/证据”；③ 生成物（图标/音频/文本）必须注明来源与许可证；④ 维护者保留无理由关闭低质量 PR 的权利（对齐 `13`/`14`）；⑤ 翻译/衍生 Mod 放 fork 或独立仓库（对齐 `14`）。

### 冲突 8（新）：文档权威——以代码为准 vs 以文档为准

- **正方（文档为准）**：`23-thrive` 的 `doc/architecture.md`、`doc/testing.md`、`doc/saving_system.md` 与代码高度同步，作者抽检引用行号都能对上；`33-zhulu` 的源码注释保存事故档案；`32-worldbox-mcp` 的 `docs/game-api-notes.md` 是外部可用的游戏 API 手册。
- **反方（代码为准）**：`17-project-alice` 的 `docs/save_file_formats.md` 写 zlib 实际 Zstd、`docs/economy_design.md` 与现行经济脱节、`docs/rules.md` 含 28 处“I think/maybe”；`35-dfhack` 性能计划写 `LUA_MASKCOUNT, 256` 实际 16384；`26-worldengine` README 宣称雨影未实现、`draw_precipitation` 彩色模式画湿度；`04-songs-of-foss` README 称无世界生成器实际有 DLL 与完整 Lua 管线；`34-worldbox-multiplayer` 文档写 net8/Mongo 实际 net10/SQLite；`w03/w04/w05` 文档站大量 Outdated/Placeholder。
- **适用边界**：规格/契约类文档必须与代码同步（最好由代码生成或测试锁定）；设计说明/复盘文档允许带日期与“过时”标记；外部资料与百科只能作线索。
- **裁决建议**：以“代码 + 测试 + 生成文档”为唯一真源；文档头部标 `last_verified_commit` 或“基于某版本”；关键性能数字进 `PERF_BUDGET.md`/EV-P（D-10）与 `evidence-ledger` 并带状态戳；对 API/工具/字段清单用 `gen-docs --check` 防漂移（`32` 的教训）；任何人引用文档前回代码核对，报告与蓝图中凡未回读的锚点标 `[待验证]`。

### 冲突 9（新）：单体巨兽 vs 模块化拆分

- **正方（大文件/集中式可接受）**：`20-powder-toy` 的 `Simulation.cpp` 3,988 行、`GameSave.cpp` 2,914 行、`STKM.cpp` 2,002 行在十年演化中保持了物理语义集中与高性能；`06-rim-rs` 的 `Sim` 60+ 字段、`sim.rs` 4,258 行换来与原游戏逐位对拍的可控性；`18-cataclysm-dda` 的 `activity_actor.cpp` 16,074 行是历史沉淀；`07-keeperrl` 的 248 个 `.cpp` 全在根目录但作者单人维护效率高。
- **反方（拆分与边界）**：`14-space-station-14` 用 ECS + 定向事件 + 内容系统分层支撑数百系统；`23-thrive` 按阶段/系统/数据层分目录并配 `doc/architecture.md`；`13-widelands` 按 `src/logic / economy / ai / ui / scripting` 分目录；`06-rim-rs` 自己也是 4 crate workspace。`07` 的 `gui_builder.cpp` 5,392 行、`player_control.cpp` 4,033 行、`Collective` 1,861 行同时管 13 种职责；`09-goblin-camp` 的 `Game.cpp` 3,004 行、`NPC.cpp` 3,634 行、`NPC::Think()` 约 1,000 行；`33-zhulu` 的 `OrthodoxMandateManager` 2,951 行同时管数值/历史/LLM/UI。这些直接导致并行协作冲突、单测困难与改动半径失控。
- **适用边界**：性能关键的热循环（粒子步进、存档编解码）可以保留较大的函数/文件，但应按“场/元素引擎/存档/渲染”分文件（`20` 的教训）；业务规则、UI、持久化、叙事不应混在一个类。
- **裁决建议**：Rust workspace 按 crate 分（`wb_core/wb_data/wb_world/wb_sim/wb_save/wb_headless/wb_render/wb_app/wb_mod/wb_api`），crate 内按领域模块拆；CI 加 `cargo tree` 依赖方向检查与“文件行数预警（如 >800 行需说明）”；禁止 god class 同时管规则/持久化/叙事/视图（`33` 反例）；但不要为拆而拆，`13` 的 248 文件平铺与 `07` 的 3000 行 god file 都要避免。

### 预扫描疑点回应（工程相关）

| 疑点 | 本专题核验结论 | 证据/锚点 |
|---|---|---|
| Q19 `07-keeperrl` `check_serial.sh` 只比字段名集合能否防顺序/分支漂移 | **已核验：不能**。脚本只抽取 `SERIAL(...)` 与 `SERIALIZE_ALL` 的字段名做集合比较；作者也承认只比字段名 | `07-keeperrl:check_serial.sh:1-20`、`reports/07-keeperrl/REPORT.md` §12.1 第 8 条 |
| Q29 `01-ashfolk` “No per-version save migrations”是否为治理政策 | **已核验：是**。`docs/plan.md:685-694` 明确列为设计选择（靠指纹拒绝而非迁移） | `01-ashfolk:docs/plan.md:685-694` |
| Q22 `33-zhulu-rebuild` 快照注册 25 项 vs 自检期望 23 | **已核验：自检期望 23**，不一致会打 error 日志；零引用配置存在 | `33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:41-44` |
| Q15 `28-cultivation-world-sim` `phase_handle_interactions` 空函数占相位 | **已核验**：`phases/social.py:7-14` 为空函数定义；`RelationResolver` 零调用来自报告检索 | `28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-14` |
| Q17 `30-worldbox-llm` 前后端 sanitize 不一致 | **未回读源码逐行复现**；报告有行号对比（`server.js:257` vs `public/index.html:576`），本专题按报告证据标“中” | `reports/30-worldbox-llm/REPORT.md` §12 |
| Q26 `31-neomodloader` 遗留/注释陷阱 | **未回读全部源码**；`IncompatibleWith` 注释与实现矛盾已回读核验 | `31-neomodloader/api/ModDeclare.cs:225-230` |
| Q23 `34-worldbox-multiplayer` 房主继承 epoch 推断 | **仍为推断**；报告标 `[推断]`，本专题不作裁决依据 | `reports/34-worldbox-multiplayer/REPORT.md` §12.2 |
| Q11 `19-citybound` `EvaluationRequester` 空实现 | **未回读该文件**；报告有逐文件行号，本专题作为“半成品”旁证 | `reports/19-citybound/REPORT.md` §12.1 |
| Q5 `02-gaia-maker` OnceLock/ConstantDist/核爆碳 | **`ConstantDist` 已回读核验**（上下界同为 `mean-d`）；OnceLock 与核爆碳未回读，按报告证据标“中” | `02-gaia-maker:src/planet/misc.rs:118-121` |
| Q2 `05-stella-dei` 并行写-写竞争 | **已回读注释核验**：作者用“几乎看不出”合理化；未运行复现 | `05-stella-dei:src/simulation/planet.zig:466-472` |

## 算法与数据结构速查

> 以下伪代码与结构可直接转为 Rust 实现或 CI 脚本；涉及公式处标注来源与稳定性注意点。

### P1 `verify` 门禁流水线（一条命令，从干净 checkout 到证据包）

```text
fn verify(mode = "ci" | "nightly"):
    step("fmt")        : cargo fmt --all -- --check
    step("clippy")     : cargo clippy --workspace --all-targets -- -D warnings
    step("deps")       : cargo tree -p wb_sim | grep -E "bevy|wgpu|winit" == empty   # 内核零引擎依赖
    step("unit")       : cargo test -p wb_core -p wb_data -p wb_world -p wb_save    # 纯函数/契约
    step("content")    : cargo run -p wb_headless -- validate-content --strict --report out/content.json
    step("determinism"): wb_headless scenario --seed 135 --ticks 2000 --compare-threads 1,8 --hash out/det.json
    step("save")       : wb_headless scenario --seed 135 --ticks 1000 --save mid --load mid --ticks 1000 --compare out/save.json
    step("golden")     : wb_headless scenario --script first-minute,first-accident,first-year --json out/demo.json
    step("notes")      : verify-agent-note-tree && verify-agent-note-format
    step("docs")       : gen-docs --check && check-anchors --ledger evidence-ledger.md
    if mode == "nightly":
        step("longrun")   : wb_headless longrun --seed 135,136,3271 --ticks 20000 --audit-vars 400 --json out/long.json
        step("bench")     : wb_headless bench --seed 3271 --map 1024x1024 --speed 100 --wallclock 60 --json out/bench.json
        step("migrate")   : wb_headless migrate-samples --dir samples/saves --json out/migrate.json
    assert all steps passed; write evidence bundle {git_sha, data_hash, rustc, host, results}
```

来源：`17-project-alice` 的 `headless_run`/`determinism_tests`、`13-widelands` 的 `regression_test.py:178-181`、`23-thrive` 的 `Scripts -- test/check`、`33-zhulu-rebuild` 的 `TestRunner`、`14-space-station-14` 的 CI（`build-test-debug.yml:53-61`）与前作 `verify` 实践。要点：`wb_headless` 与正式入口同源；任何一步失败即阻断；报告落盘带构建戳。

### P2 确定性双实例对拍与状态哈希

```text
fn determinism_check(seed, ticks, threads):
    a = World::new(seed, data_hash, threads=1)
    b = World::new(seed, data_hash, threads=8)      # 或 threads=1 两次独立进程
    for t in 1..=ticks:
        cmd = script.commands_at(t)                  # 同一命令日志/脚本
        a.apply(cmd); b.apply(cmd)
        a.tick();     b.tick()
        if t % 60 == 0 or t == ticks:
            ha = a.state_hash(); hb = b.state_hash()
            if ha != hb: return FirstDivergence(t, ha, hb, diff(a, b))
    # 存档往返：中点保存再读，续跑至终点，逐字段比较
    return Ok

# 状态哈希：只覆盖影响模拟的字段；浮点先量化
state_hash = blake3(
    world_seed || tick || data_hash ||
    hash(terrain_chunks) || hash(entities_sorted_by_perm_id) ||
    hash(event_log_tail) || hash(rng_streams) || hash(per_system_state)
)
```

来源：`17-project-alice:tests/determinism_tests.cpp:95-119`（双实例逐 tick `checksum_key`）、`13-widelands` 的 `game.h` 32 段 MD5 与 `replay.cc`、`20-powder-toy` 的 `SnapshotDelta.cpp:5-25`、`06-rim-rs` 的 `save.rs:92-100`（反面：指纹只含 defName）。稳定性注意：哈希输入要排序（按稳定 ID）且浮点量化；排除“表现/缓存/临时”字段时必须在清单中显式声明。

### P3 测试金字塔 T0–T9 矩阵（T=测试层；确定性分级另用 D-02 的 L1/L2/L3，避免命名冲突）

| 层 | 职责 | 工具/入口 | 是否进 `verify` | 预算 | 参考 |
|---|---|---|---|---|---|
| T0 单元/属性 | 纯函数、公式、边界值、不变量 | `cargo test`、proptest | 是 | 秒级 | `17` PRNG/数学函数、`23` xUnit |
| T1 契约 | 序列化往返、队列不丢任务、规则撤销、schema 等价 | `cargo test` + 契约清单 | 是 | 秒级 | `33` ModifierPipelineEquivalence、`27` 可逆规则 |
| T2 内容校验 | 字段/引用/枚举处理器/图标/未读字段/死配置 | `wb_headless validate-content` | 是 | 秒级 | `14` YAML Linter、`18` report_unvisited、`36` 早失败 |
| T3 确定性 | 双实例逐 tick、线程数/批大小无关；相机/镜头/UI 不改变模型状态（LOD 档位由持久模拟状态分区决定，C-03 硬规则⑥；禁止渲染相机决定 LOD） | `wb_headless scenario --compare-threads` | 是 | 分钟级 | `17` determinism_tests、前作 K-01 |
| T4 存档往返/迁移 | 中点存读续跑、旧档金样、8 种损坏变体 | `wb_headless scenario --save/--load`、`migrate-samples` | 是（样例）/夜跑 | 分钟级 | 前作 K-04、`33` SchemaV5、`18` 旧档金样 |
| T5 长跑守恒 | 人口/物料/物种/营养四账、工单龄、幽灵人口 | `wb_headless longrun --audit-vars 400` | 夜跑 | 分钟–小时 | 前作 K-03、`research-prior-lessons` PL-22 |
| T6 官方入口剧本 | first-minute / first-accident / first-year | `wb_headless scenario --script` | 是（V0 后） | 分钟级 | 前作 K-15、PL-18 |
| T7 基准回归 | 步耗时 P50/P95/P99、吞吐、峰值内存、存档字节 | `wb_headless bench` + 阈值 | 夜跑/门禁 | 分钟级 | `14` Benchmarks、`23` MicrobeBenchmark、PL-17 |
| T8 混沌/故障注入 | 磁盘满/损坏档/断点/超时/并发命令 | 测试夹具 + fault injection | 夜跑 | 分钟级 | 前作 L-07、`32` 依赖事故 |
| T9 发布/真机冒烟 | 干净机器、无网启动、真实 GPU、版本矩阵 | `cargo build --release` + 冒烟脚本 | 发布门 | 分钟级 | `13` 无头回归、`32` `/capabilities`、`14` MapRenderer |

### P4 内容加载期校验（严格内建 + 宽松 Mod + 告警）

```text
fn load_content(dir, kind) -> Result<ContentDB, Vec<LoadError>>:
    raw = parse_ron_or_toml(dir)                       # deny_unknown_fields
    defs = resolve_inheritance(raw)                    # 单父/多父显式顺序；列表整体替换
    db   = build_database(defs)
    errors = []
    for d in db.all():
        if d.required_fields_missing(): errors.push(E(d.id, "missing field", d.source))
        if not db.has_handler(d.kind):  errors.push(E(d.id, "no handler", d.source))
        if not db.refs_exist(d):        errors.push(E(d.id, "dangling ref", d.source))
        if not asset_exists(d.icon):    errors.push(E(d.id, "missing icon", d.source))
    unread = audit_unread_fields(raw, db)              # 类似 report_unvisited
    dead   = cross_check_config_keys_with_call_sites() # 配置键↔调用点双向
    if kind == Builtin and (errors or unread): return Err(errors + unread)
    if kind == Mod:    return Ok(db.with_warnings(errors, unread))  # 禁用该 Mod 并显示原因
    return Ok(db)
```

来源：`14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`、`27-neighborly` 的 `definition_compiler`、`36-df-structures` 的 `die` 条件、`28-cultivation-world-sim` 的死配置（`config.yml:18` `history_influence` 无调用点）、`02-gaia-maker` 的 serde 静默忽略。注意：多父继承语义、列表替换 vs 合并、`!Remove/!Clear` 的边界要写进 schema 文档。

### P5 Mod 启用事务（依赖求解 + 提交/回滚）

```text
fn plan_enable(mods, installed, enabled) -> EnablePlan:
    graph = build_dependency_graph(mods, installed)
    check: missing deps -> error; version constraint violated -> error
    cycle = dfs_three_color(graph)                     # 三色 DFS 检环
    order = topo_sort(graph)                           # 依赖先于被依赖；同层按稳定 UID 排序
    plan  = []
    for m in order:
        if m.conflicts_with(enabled + plan): plan.record(Conflict(m, ...)); continue
        plan.append(Enable(m, required_by = ...))
    return EnablePlan(steps=plan, rollback=reverse(plan))

fn apply(plan):
    journal = []
    for step in plan.steps:
        match step.enable():
            Ok => journal.push(step)
            Err(e) => rollback(journal); return Err(EnableFailed(step, e))
    commit: write state atomically (tmp + replace)
```

来源：`31-neomodloader` 的 `ModEnablePlan`、`ModDepenSolveService`（三色 DFS + Commit/Rollback）、`ModDownloadService` 新下载默认禁用、`InstalledMod.cs:80-84` 不可卸载。自研补充：版本约束（SemVer 范围 + 宿主 `api_version`）、运行期卸载需隔离边界、失败回滚必须原子写状态。

### P6 补丁/钩子登记与启动回查

```text
struct HookEntry { id, purpose, target_type, target_method, signature, owner, mask_bit }

fn register(h): assert unique(h.id); hooks.push(h)
fn startup_verify():
    for h in hooks:
        info = inspect_installed_patch(h.target_type, h.target_method, h.signature)
        if not info.installed: report(ERROR, "hook not mounted", h.id)
        if info.signature_mismatch: report(ERROR, "signature changed", h.id)
    write compatibility_report(hooks)            # 供 UI/日志/CI 读取
fn mask_disable(bitmask):                         # 二分屏蔽定位问题
    for h in hooks: if bitmask & h.mask_bit: disable(h)
```

来源：`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`、`ZhuluCompatibilityReport.cs:41-44`、`DegenerateCityGuardPatch.cs:9-16`、`31-neomodloader` Harmony/MonoMod。自研（自有引擎）把“补丁”替换为“注册的钩子/订阅点”，但仍需登记 + 覆盖测试（每个钩子至少一个触发测试）。

### P7 存档头与迁移链

```rust
#[derive(Serialize, Deserialize)]
struct SaveHeader {
    magic: [u8; 4],            // b"WBOX"
    format_version: u16,       // 当前 1
    world_gen_version: u32,    // 地形生成器版本
    content_hash: [u8; 32],    // 内容定义集合哈希
    data_schema_version: u16,  // 规则/原型 schema
    tick: u64,
    world_seed: u64,
    sections: Vec<SectionEntry>, // {id, offset, len, crc32}
}
fn migrate(doc: SaveDoc) -> Result<SaveDoc> {
    let mut v = doc.header.format_version;
    while v < CURRENT_FORMAT {
        doc = migrate_v_to_v_plus_1(v, doc)?;   // 纯函数、可单测、失败不覆盖原档
        v += 1;
    }
    Ok(doc)
}
fn save_atomic(path, doc) {
    write(path.tmp, encode(doc))?; fsync?;
    if exists(path) { rename(path, path.bak.1); rotate(bak.1..bak.3) }
    rename(path.tmp, path)?;
}
```

来源：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70`（v5 分区、tmp+Replace、3 代备份、`world_id` 防串档）、`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60`（revision JSON 迁移）、`18-cataclysm-dda` 旧档金样、`09-goblin-camp` 魔术字+版本。注意：`serde(default)` 不是迁移；`DefId` 存表下标会让旧档在新数据下错位（`06-rim-rs:sim/save.rs:8-10`）。

### P8 性能报告 schema 与倍率公式

```json
{
  "git_sha": "…", "data_hash": "…", "seed": 3271, "map": "1024x1024", "ticks": 2000,
  "step_ms": {"p50": 1.2, "p95": 2.4, "p99": 3.1, "max": 4.0},
  "throughput_sps": 850.0, "speed_requested": 100, "speed_achieved": 17.3,
  "peak_mib": 64.0, "save_bytes": 1048576,
  "host": {"renderer": "…", "software_renderer": false, "threads": 1},
  "warmup": 60, "batch": 1
}
```

公式（前作 `committed-speed` 与 PL-17 口径）：

- 实测倍速 `speed_achieved = committed_ticks / (wallclock_seconds × tick_rate)`；`committed_ticks` 只计已提交步，欠账可见。
- 吞吐 `throughput_sps = committed_ticks / wallclock_seconds`。
- 100× 目标在 10 tick/s 下等价于每真实秒 1,000 逻辑刻，即平均每步（含传输/提交）`≤ 1 ms`。
- 报告校验：缺任一必填字段视为无效；同机同构建比较；软件渲染单列，不与硬件混报。

### P9 长跑不变量与守恒检查

```text
fn audit(world, tick):
    assert roster.alive_ids() == rendered_ids() == ledger.population_ids()     # 无幽灵人口
    assert pop_ledger: 出生 - 死亡 + 迁入 - 迁出 == Δ人口
    assert material_ledger: 库存 + 在途 + 已消耗 + 损耗 == 初始 + 产出
    assert species_ledger: 捕获 == 生态移除（逐物种）
    assert pending_jobs.where(age > 800 ticks).count() == 0
    assert deaths.all(reason in allowed) or report_distribution()
    assert save_load_roundtrip(world).diff() == empty
```

来源：前作 K-03/K-04、`research-prior-lessons` PL-22、`33-zhulu` 的 `SchemaV5Tests`/`ModifierPipelineEquivalenceTests`。注意：长跑要每 400 步审计一次而非只查期末；死亡原因分布、食物/材料账口径必须与规则同源。

## 选型决策树 / 决策矩阵

```text
Q1 是否自有引擎/自有模拟层？
  ├─ 否（闭源宿主 Mod/工具）→ 反射/补丁路线：必须补丁登记 + 启动回查 + 真机矩阵 + 版本锁定 + 许可证检查
  └─ 是 → Q2 是否接受外部 Mod/内容扩展？
        ├─ 否 → RON/TOML 内建内容 + 严格校验 + 单元/确定性测试
        └─ 是 → Q3 是否需要玩家脚本行为？
              ├─ 否 → RON overlay + 继承/变体/标签 + 受控钩子（推荐首版）
              └─ 是 → 数据 DSL + Mod overlay + 类型/文档级端口预留（I-01 §E：B adopted；脚本 VM 为 C-lite deferred，不建 `wb_script`、不公开 ABI）；热点不进脚本
Q4 是否多人/回放？
  ├─ 否 → 单机确定性仍建议保留（P0 固定步长 + 命令日志 + 状态哈希）
  └─ 是 → 先锁步/权威主机二选一；锁步要求确定性三件套，权威主机要求逐写入口拦截 + epoch + 载荷校验
```

| 场景 | CI/门禁 | 测试重点 | 内容校验 | Mod/扩展 | 存档 | 日志/诊断 | 社区治理 |
|---|---|---|---|---|---|---|---|
| 小规模原型（<1 月） | fmt/clippy + 单测 + 固定种子复跑 | 纯函数/关键公式金值 | 轻量 schema | 无 | 版本头 + 原子写 | 分级日志 | LICENSE + README |
| 中等单机（《新世界盒》首版） | `verify` 全量 + 夜跑长跑/基准 | T0–T6 + 确定性（L1 硬门禁）+ 存档往返 | 严格 + 未读字段 + 死配置 | RON overlay + 钩子 + 登记表 | 全量分区快照 + 迁移链 + 指纹 | 限频告警 + trace + 崩溃上报 | CONTRIBUTING + AI 政策 + 兼容矩阵 |
| 大型/多人 | 以上 + 集成/压测/网络契约 + 混沌 | 锁步校验和/权威端校验/重连 | 同上 + 协议版本 | 同上 + 服务端权威校验 | 同上 + 快照 cut-over | 指标 + 审计日志 | 发布流程 + 安全披露 |
| Mod 生态 | 以上 + Mod 合约测试 + 兼容矩阵 | 依赖求解/失败回滚/热重载 | 严格 + 迁移窗口 | overlay 五阶段 + 版本约束 + 新下载默认禁用 | Mod 数据分区 + DataVersion | Mod 状态机可解释 | 贡献分级 + 审核 + 签名 |
| 闭源宿主移植 | 真机冒烟 + 依赖锁定 + 补丁登记 | 补丁回查 + 关键路径守护 | 数据表校验 | 反射/补丁（仅移植期） | 宿主容器仅元数据 | 启动自检 + 兼容报告 | 版本矩阵 + 许可证合规 |

## 避坑清单

> 跨项目“避坑红宝书”共 48 条，按 8 类分组（性能、正确性、架构、数据、多人、LLM、工程/流程、美术/表现）。每条给“坑 — 现象/后果 — 代表项目与锚点 — 规避做法”；标 `[报告]` 的锚点来自 REPORT 引用的源码行，未在本轮逐行回读。

### A. 性能（1–8）

1. **每 tick 全量扫描/每系统全图遍历** — 10 Hz 下扫 40 万格不可行；`01-ashfolk` 作者自述 `Simulation` 969 行、新增火山改 35 文件（`01-ashfolk:docs/plan.md:48-79`）；`14-space-station-14` 每 tick 全量查询所有电力组件 TODO（`14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:290-294`）；`09-goblin-camp` 每 tick 线性遍历堆积区。**规避**：活跃集/脏列表/时间轮/分桶 + 分频错峰（前作 K-06、`research-sim-ai-pathfinding-perf` SA 分频注册表）。
2. **热路径分配大缓冲或每瓦片 `new` 对象** — `20-powder-toy` 的 `flood_water` 每次 `new char[235008]`（`20-powder-toy:src/simulation/Simulation.cpp:3132-3136,700-702`，默认关）；`14-space-station-14` LINDA `Archive` 每瓦片 `new GasMixture` 占 1/5 耗时（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117-124`）。**规避**：池化/复用缓冲/值类型/InlineArray + 分帧。
3. **后台线程创建/销毁 GPU 资源** — `08-dwarfcorp` 后台线程 `new GeometricPrimitive()` 仅靠 `PrimitiveMutex`（`08-dwarfcorp:DwarfCorp/World/Voxels/ChunkManager.cs:178`、`VoxelChunk.cs:105-127` `[报告]`）。**规避**：工作线程只产 CPU 顶点/索引，主线程上传；GPU 资源绝不跨线程。
4. **线性表/无索引的 `id→实体` 与预留表** — `06-rim-rs` `pawn(id)`/`pawn_at`/预留表线性扫描（`06-rim-rs:crates/rimworld_sim/src/sim.rs:469-485` `[报告]`）；`19-citybound` `SwitchLane` O(n²)、`add_car` 线性插入 `[报告]`。**规避**：`id→idx` 映射 + 网格桶/四叉树/位图 + 交换删除。
5. **每帧整份模拟拷贝给渲染线程** — `20-powder-toy` `*rendererThreadSim = *sim` 每帧拷贝数 MB（`GameView.cpp:2821` `[报告]`）。**规避**：双缓冲/区块增量/只读快照或三缓冲交换。
6. **未度量先并行、并行后主线程裸读** — `12-mindustry` `ControlPathfinder.fields` 主线程读、寻路线程写（`12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131`）；`14-space-station-14` 作者自述寻路队列改多线程失败（`JobQueue.cs:49-51` `[报告]`）。**规避**：先串行基线，再只读→私有缓冲→串行提交；发布式不可变副本。
7. **写死的上限/魔法常数/静态数组长度** — `12-mindustry` `Team.all = new Team[256]`、`Flowfield[256][][]` `[报告]`；`17-project-alice` 省 17000/POP 300000 等写死在 schema `[报告]`；`09-goblin-camp` `WAIT` 用 `Coordinate.x/5` 秒 `[报告]`。**规避**：上限进数据表 + 启动断言 + 显式报错，不静默截断。
8. **自动保存/计时依赖帧率与机器速度** — `13-widelands:src/logic/game.cc:883-886` TODO 自认自动保存取决于电脑速度与 fps；回归测试只能轮询 `last_save_gametime`。**规避**：保存/自动保存排成固定 gametime 的命令；世界钟与墙钟分离。

### B. 正确性（9–17）

9. **随机/条件/边界写错：`rand_int(1)==0` 恒真、条件写反、优先级、u8 回绕、`Time.Milliseconds` 取余** — `21-sandspiel` `species.rs:136,762`、`1179-1183` `[报告]`；`08-dwarfcorp` `CreatureAI.Chat:787`、`WorldTime.cs:63-71`；`09-goblin-camp` `NPC::Damage:2409` `[报告]`；`11-porcupine-fork` `Random.Range(0, Count-1)` `[报告]`。**规避**：属性测试/边界值测试 + 编译警告 + 代码审查清单。
10. **声明了字段/配置但不接线（死字段、死配置、空壳函数）** — `27-neighborly` `requirements=[]`（`27-neighborly:src/neighborly/defs/defaults.py:758-762`）；`10-project-porcupine` `needPercent=0` 从不赋值（`10-project-porcupine:Assets/Scripts/State/NeedState.cs:19-35`）；`28-cultivation-world-sim` 空相位（`28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-14`）；`02-gaia-maker` `cause_plague_random` 空函数 `[报告]`。**规避**：字段唯一写入口 + 端到端测试 + 加载期“配置键↔调用点”双向核对。
11. **用帧间隔/实际耗时驱动规则** — `08-dwarfcorp` `WorldTime.Update` 用 `ElapsedGameTime.Milliseconds`（`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71`）；`02-gaia-maker` 在 `FixedUpdate` 里用 `Time<Real>` 自门控；`w02-stella-dei-itch` `gameTime += updateTime*timeScale` `[报告]`。**规避**：固定步长 + 世界钟；倍速=每帧多跑 tick。
12. **预留/共享资源无协议：先删后判、双重占用、丢任务、无超时** — `10-project-porcupine` `JobQueue.GetJob` 先 `RemoveAt(i)` 再判断（`JobQueue.cs:114-153` `[报告]`）；`19-citybound` `AsyncCounter` 无超时 `[报告]`。**规避**：先匹配后移除 + 显式预留状态机 + TTL（`11-porcupine-fork` `Inventory.Claim` 120 秒 TTL 可参考）。
13. **存档/读档丢字段或不恢复** — `10-project-porcupine` `Parameter.ToJson` 首键即返回（`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`）、`Character.ToJSon` 把 stats 写进 needs（`Character.cs:371-408` `[报告]`）；`11-porcupine-fork` 同源（`11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208`）；`11` 的 `PrototypeManager` 守卫阻止重进世界刷新（`PrototypeManager.cs:135-143`）。**规避**：单一序列化通道 + 全字段往返测试 + 读档重建派生缓存。
14. **双份逻辑/双份枚举漂移** — `30-worldbox-llm` 服务端/客户端 `sanitizeState` 不一致 `[报告]`；`29-phos` 裁判输出 `trade/military/diplomatic` vs 引擎 `commercial/diplomatique/militaire`（`29-phos:backend/app/services/ai_service.py:866-870`）；`07-keeperrl` 两套视野 `sightRange=100` 与 `FOV=30` `[报告]`。**规避**：共享模块/单一常量表/代码生成 prompt；双端契约测试。
15. **可逆规则/生命周期漏洞** — `27-neighborly` `remove_social_rule` 误调 `add_rule`（`27-neighborly:src/neighborly/helpers/relationship.py:204-208`）；业主死亡不派发 `BusinessClosedEvent` 形成僵尸企业；死者只 `deactivate` 不销毁导致长跑内存/关系图线性增长 `[报告]`。**规避**：按 `source` 撤销 + 可逆性测试 + 历史冷存储/归档表。
16. **恒真条件/无效保护/短路写反** — `11-porcupine-fork` `TemperatureDiffusion` 重建条件 `Count != diffusion.Length` 恒真（`11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160`）；`Furniture.HasComponents` 用 `||` 恒真 `[报告]`；`35-dfhack` `reportStr.find("severed part")` 未与 `npos` 比较（`35-dfhack:library/modules/EventManager.cpp:1304-1308`）。**规避**：热路径守卫必须单测；启用 `-Wunused`/clippy 级 lint。
17. **非确定随机混入核心** — `19-citybound` `uuid()` 用 `thread_rng`（`19-citybound:cb_util/src/random.rs:42-44`）；`02-gaia-maker` `Sim.rng` 不存档（`02-gaia-maker:src/planet/sim.rs:95-99`）；`07-keeperrl` `Random.init(int(time(nullptr)))`（`07-keeperrl:main.cpp:354`、`util.h:888`）；`23-thrive` Auto-Evo 显式种子仍不确定（`AutoEvoRun.cs:57-60`、`CalculatePopulation.cs:67-69`）；`24-alien` 主机 `rand()` 随机表（`CudaNumberGenerator.cuh:112-130`）。**规避**：显式种子 PRNG 或 `hash(seed, key)`；入档；禁止 `thread_rng`/`Math.random`。

### C. 架构（18–24）

18. **上帝类/巨型文件/扁平根目录** — `09-goblin-camp` `Game.cpp` 3,004 行、`NPC.cpp` 3,634 行（`09-goblin-camp:Source/Entity/NPC.cpp:655-662`）；`07-keeperrl` 248 个 `.cpp` 全在根目录、`gui_builder.cpp` 5,392 行；`33-zhulu` `OrthodoxMandateManager` 2,951 行；`20-powder-toy` `Simulation.cpp` 3,988 行 `[报告]`。**规避**：按领域分 crate/模块；文件行数预警；god class 按规则/持久化/叙事/视图拆分。
19. **全局单例 + 静态暂存表** — `07-keeperrl` 全局 `Random`、文件级静态表（`shortest_path.cpp:56-57` `[报告]`）；`08-dwarfcorp` `Library`/`GameSettings.Current`/`EntityFactory.World` 静态（`EntityFactory.cs:31-32` `[报告]`）；`09-goblin-camp` 全局 `Game` 单例。**规避**：显式 `World` 上下文注入；静态仅保留常量；测试不得依赖进程全局。
20. **多入口手工同步（加模块改四处、加字段改六处）** — `01-ashfolk` 帧字段三处同步（`01-ashfolk:docs/plan.md:67-68`）；`12-mindustry` 注解生成前的手工同步已被代码生成替代。**规避**：schema/宏/代码生成 + CI 脏 diff 检查。
21. **双轨规则/legacy 分支长期留在主路径** — `20-powder-toy` `legacy_enable` 整套旧物理（`Element.cpp:111-228`、`FIRE.cpp:326-403` `[报告]`）；`12-mindustry` `BuildingComp.writeBase/readBase` 自认 legacy mess（`12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:184-188`）；`18-cataclysm-dda` 公共动作结构 + 旧处理器双轨；`08-dwarfcorp` 新旧网格器并存。**规避**：一个构建一套规则语义；旧规则只经存档迁移；feature flag 设到期日。
22. **把宿主容器/反射当长期契约** — `33-zhulu` 早期把 `custom_data` 当权威导致串档；字符串类型名补丁曾致 5 守卫全空枪（`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）；`31-neomodloader` publicized 程序集无 ABI、不可卸载（`31-neomodloader:services/InstalledMod.cs:80-84`）。**规避**：自有引擎用公开稳定 API + 版本号 + 登记/回查；反射只限移植期。
23. **把系统—系统依赖当解耦** — `14-space-station-14` Content.Server 有 2,233 个 `[Dependency] ...System` 字段 `[报告]`。**规避**：跨系统调用收敛到少量门面（世界、指令、事件），其余只依赖组件存储与事件总线。
24. **每瓦片一个 GameObject / 每格重容器** — `10-project-porcupine` `TileSpriteController` 每瓦片 GameObject `[报告]`；`09-goblin-camp` 每格两个 `std::set` `[报告]`。**规避**：分块 + 稀疏层 + 批处理网格/实例化渲染。

### D. 数据（25–30）

25. **数据驱动缺加载期校验：原型失败仍注册、字符串函数名契约、文件名拼写错** — `10-project-porcupine` 原型失败仍注册、`ModsManager.cs:127` 拼错文件名 `[报告]`；`27-neighborly` 定义字段不接线。**规避**：严格 schema + 引用完整性 + 处理器覆盖 + 加载失败即停并指出 ID。
26. **字符串弱类型参数树当长期数据层** — `10/11-porcupine` `Parameter` 全字符串字典 + `ToJson` 丢键 + `ToFloat` 每次 `TryParse` `[报告]`。**规避**：强类型 RON/结构体 + schema 版本 + 往返测试。
27. **用数组下标/表下标当稳定 ID** — `06-rim-rs` `DefId` 序列化为表下标（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`）；`10-project-porcupine` `Room.ID` 为列表下标 `[报告]`；`08-dwarfcorp` 任务以 `Name` 当 ID `[报告]`。**规避**：稳定字符串/单调 ID + 读档重映射（按名）。
28. **`serde(default)`/缺字段静默忽略当迁移；未读字段不审计** — `06-rim-rs` `sim/save.rs:92-100` 指纹只含 defName；`02-gaia-maker` RON 冗余项被忽略；`18-cataclysm-dda` 用 `report_unvisited` 是正面。**规避**：版本号 + 显式迁移 + 未读字段报告。
29. **表格/模型/文档漂移（数据与加载器不一致）** — `11-porcupine-fork` `default.json` 资源字段与 `AsteroidInfo.Resource` 不匹配 `[报告]`；`17-project-alice` 文档写 zlib 实际 Zstd；`35-dfhack` 文档写 256 实际 16384（`35-dfhack:library/LuaTools.cpp:506-512`）。**规避**：数据与模型同源生成 + 文档带版本 + 引用前回代码。
30. **零引用配置/设计表与“看起来存在”的死代码** — `33-zhulu` `Offices.json`/`UiLayout.json`/`Traits.json` 零引用、快照分区 25 vs 自检 23（`33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:41-44`）；`28-cultivation-world-sim` `history_influence` 死配置、`RelationResolver` 零调用但测试仍 mock；`26-worldengine` 8 个 `is_applicable()` 未调用。**规避**：CI 做“配置键↔调用点/测试引用”双向核对；死代码要么接入要么删除。

### E. 多人（31–35）

31. **Follower/被动端只关 AI 不封全部写入口** — `34-worldbox-multiplayer` 本地溺水/饿死/爆炸/火/地形会让世界分叉，必须逐入口 Prefix（`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:618-625,687-702`）。**规避**：写权限表 + 逐写入口拦截 + 启动自检。
32. **周期性全量快照当兜底** — `34-worldbox-multiplayer` 快照是整世界重载，`PeriodicSnapshotSeconds=0`（`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-159`）；每秒全量 Actor JSON 打满通道（`MirrorManager.cs:2310-2320`）。**规避**：增量事件 + 分档差分 + 快照仅入房/手动/换世界 + epoch 门控。
33. **服务端不校验载荷/无限流/无持久化** — `34-worldbox-multiplayer` `OnMirror` 不解析 Payload、只查是否 King（`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-340`）；世界不持久化、房间空即删、无登录限流。**规避**：命令权限/频率/范围校验 + 世界落盘 + 限流。
34. **用字符串哈希/进程内哈希当跨端稳定指纹** — `34-worldbox-multiplayer` `string.GetHashCode()` 只适合同进程基线 `[报告]`。**规避**：稳定哈希（FNV-1a/SHA-256/blake3）+ 版本化协议字段。
35. **同步随机种子当锁步（Lockstep）** — `12-mindustry` 作者注释“far from a guarantee”（状态同步，非锁步）；`34` 明确不是确定性锁步（主机权威状态同步）。**规避**：要么锁步（Lockstep）+ 确定性三件套，要么服务端权威状态同步；不混用。

### F. LLM（36–40）

36. **LLM 直接写状态/全量替换** — `30-worldbox-llm` 以 LLM 输出作为下一状态，`sanitizeState` 只遍历新键导致漏写键消失、键改名丢失 `[报告]`；`29-phos` 部分状态由 LLM 裁定但双 clamp。**规避**：LLM 只提案（从合法候选集选）+ 规则裁决 + 双层钳制 + fallback。
37. **无超时/无持久化/无鉴权/无 `max_tokens`** — `30-worldbox-llm` 无 `AbortController`、挂起请求锁死循环、刷新归零、`DEFAULT_API_KEY` 被任意调用者借用（`30-worldbox-llm:server.js:288-295`）。**规避**：统一 LLM 网关（超时/重试/并发信号量/预算/审计/鉴权）+ 世界状态持久化。
38. **提示词/引擎枚举与阈值各写一份** — `29-phos` 裁判与引擎枚举不一致（`29-phos:backend/app/services/ai_service.py:866-870`）；关系阈值前后端两套。**规避**：代码常量生成 prompt；共享枚举模块；契约测试。
39. **双端 sanitize/逻辑漂移与死参数** — `30-worldbox-llm` 服务端/客户端规范化不一致、`fallbackKeys` 从未被传；`28-cultivation-world-sim` 模板路径在 import 时绑定。**规避**：单一规范化实现 + 双端契约测试 + 运行时解析模板路径。
40. **忽略世界状态/无记忆/无回放** — `29-phos` 事件生成忽略传入 `world_state`、行动裁定只看前 12 国；`30` 无历史仅最后一条响应。**规避**：记忆前缀（静态 brief + 动态摘要）+ 事实/叙事/提案三层分离 + 录制键可回放。

### G. 工程/流程（41–45）

41. **用意志力/文档约定代替机器门禁** — `07-keeperrl` `check_serial.sh` 只比字段名集合（`07-keeperrl:check_serial.sh:1-20`）、`testTimeQueue` 被注释（`07-keeperrl:test.cpp:59-82`）；`02-gaia-maker` CI 跑 `cargo test` 但 0 测试（`02-gaia-maker:.github/workflows/ci.yml:20-28`）。**规避**：真实集成/契约测试 + 数据 lint + 序列化往返 + 门禁二值化。
42. **空 catch/静默失败吞异常** — `08-dwarfcorp` `catch (Exception) { }`（`08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232`）；`33-zhulu` 约 570 处空 catch；`24-alien` 静默失败/未检查返回；`12-mindustry` `catch(Exception ignored)`。**规避**：命名+耗时 try、限频告警、关键路径守护、错误码可观测。
43. **依赖升级/宿主 API 误用导致 DLL 不加载** — `32-worldbox-mcp` HarmonyX 传递依赖 `MonoMod.Backports` 与 Newtonsoft 重载冲突致 0.3.0–0.3.3 根本不加载，`LogOutput.log` 正常只在 `Player.log` 报错（`32-worldbox-mcp:docs/game-api-notes.md:326-336`）。**规避**：钉死宿主版本 + lockfile + 真实 `/capabilities` 冒烟 + 兼容矩阵。
44. **无许可证/贡献流程/版本策略** — `36-df-structures`、`22-sands-of-rust`、`33-zhulu-rebuild`、`37-procgen-links` 仓库根无 LICENSE（本地核验）；`11-porcupine-fork` 文档版本冲突；`31-neomodloader` 依赖只有 UID 无版本约束。**规避**：LICENSE + CONTRIBUTING + PR 模板 + AI 政策 + SemVer + CHANGELOG。
45. **单提交压缩快照/浅克隆/注释掉的测试/“Temporarily disabled”** — `01-ashfolk`、`02-gaia-maker`、`04-songs-of-foss`、`07-keeperrl`、`19-citybound`、`20-powder-toy`、`24-alien`、`27-neighborly` 等仅 1 条提交，无法评估演化；`07-keeperrl` `// Temporarily disabled`（`task.cpp:807` `[报告]`）；`24-alien` `applyCataclysm` 内核体全注释但 API 仍暴露。**规避**：每阶段提交并记录基线；功能要么接入要么删除；禁用代码写 issue/断言。

### H. 美术/表现（46–48）

46. **呈现“看起来像”而非“就是”（密度图/槽位相位/表里不一，以及把 LOD 交给渲染镜头）** — 前作 L-17：比例 <2 用 4×4 密度图、相位由槽位奇偶决定、龙走过自身画宽约 21.4 秒（`research-prior-lessons.md` L-17）；`w02-stella-dei-itch` 把愿景写进商店页；`10/15` 曾以“视野内/镜头内”定 LOD，违背 C-03（R2-08 修订后口径见下）。**规避**：近景 1:1、LOD 可展开成员 ID、动画相位来自语义/距离、演出诚实性测试；**LOD 档位由持久模拟状态分区（`Loaded/Settled/Periphery/Background`，C-03/SAVE-10 与场景档）固定或随存档保存，不得由渲染相机临时决定（C-03 硬规则⑥、D-02）**。
47. **实例强引用可热替换原型 / 静态原型被原地改写** — `w06-modloader-wiki` `AssetLibrary<T>::Add` 覆写不更新既有引用；`28-cultivation-world-sim` `world_lore_rewrite/apply.py` 原地改全局原型 `[报告]`。**规避**：句柄/稳定 ID 间接引用；原型只读；热重载后重建引用。
48. **图标/素材清单手写与资产许可不清** — 前作 71 支画笔只有 55 种像素结果；`01-ashfolk` README 称音频不随 MIT（`research-prior-lessons` §5）；`36-df-structures` 无 LICENSE。**规避**：图标/资产清单由注册表自动生成并做 RGBA/轮廓唯一性检查；素材来源与许可证逐项登记。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 每条：动作 — 技术方案 — 参考项目与锚点 — 预估工作量/风险。与蓝图章节的落点见括注。

### Must（M0–V0 必须完成）

- **MUST-1 workspace 与依赖方向** — 建 `wb_core / wb_data / wb_world / wb_sim / wb_save / wb_headless / wb_render / wb_app / wb_mod / wb_api` 空壳；`wb_sim` 零 `bevy_*` 依赖，CI `cargo tree` 断言；`unsafe_code = "forbid"` 或白名单。参考 `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`、`23-thrive` 的模拟/表现分离、`02-gaia-maker` 单 Resource 边界。工作量 1–2 人日；风险：早期过度拆 crate 增加样板，按依赖方向最小集起步。
- **MUST-2 一条 `verify` 命令** — 集成 fmt/clippy/单测/内容校验/确定性/存档往返/notes 校验/docs 生成检查；从干净 checkout 可跑通；输出证据包。参考 `23-thrive` 的 `Scripts`、`13-widelands:regression_test.py:178-181`、`33-zhulu-rebuild:Tests/TestRunner.cs:38-50`、前作 PL-11/PL-17。工作量 2–3 人日；风险：CI 环境差异导致 flaky，固定 runner 与软件渲染单列。
- **MUST-3 `wb_headless` 三个入口** — `scenario / longrun / bench` 与正式 `World::new` 同源，支持 `--seed/--ticks/--save/--load/--compare-threads/--json/--dump`。参考 `17-project-alice` 的 `headless_run` 与 `determinism_tests.cpp:95-119`、前作 K-05。工作量 2–4 人日；风险：headless 分支与正式入口分叉，用“同种子 2000 tick 哈希一致”测试锁死。
- **MUST-4 确定性三件套** — 固定 10 Hz 逻辑刻；显式 RNG 流 `hash(seed, system_id, entity_id/tick, purpose/salt)` 或入档 PRNG；`state_hash` 清单（字段排序、浮点量化）；双实例逐 tick 对照 + 中点存读续跑。参考 `17-project-alice:tests/determinism_tests.cpp:95-119`、`13-widelands` 的 200ms MD5/回放、`20-powder-toy:src/simulation/SnapshotDelta.cpp:5-25`、`03-worlds` 位置哈希；`prototype-results.md` / `EV-P16` 已证跳过==全量、并行 1/2/4/8/20 线程==串行、调度 B==C==D 逐字节一致（`【原型实测·开发机】` `[原型未迁移]`）。工作量 3–5 人日；风险：跨平台浮点差异，采用 D-02 口径“L1 同构建×同平台×同种子×同线程数逐字节一致（硬门禁）+ L2 跨平台一致（目标，需查表/自研 sqrt 夹具）+ L3 全定点（仅联机锁步/哈希失败时对热点启用）”（见 `CONTRACTS-R0.md` C-03 硬规则⑧与 C-04/GATE-03）。
- **MUST-5 内容 schema 与加载期校验** — RON + 继承/标签/变体；`deny_unknown_fields`、引用完整性、枚举处理器覆盖、图标存在性、未读字段报告、死配置双向核对；`validate-content --strict` 进 `verify`。参考 `14-space-station-14:Content.YAMLLinter/Program.cs:81-92`、`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`、`36-df-structures` 的早失败、`27-neighborly` 定义编译器。工作量 3–5 人日；风险：严格校验阻断旧数据，准备迁移器与明确报错。
- **MUST-6 存档版本 + 迁移链 + 原子写 + 多代备份** — `SaveHeader{magic, format_version, world_gen_version, content_hash, data_schema_version, tick, world_seed}`；`migrate_vN_to_vN+1` 纯函数；tmp+replace+3 代备份；旧档金样目录 + 8 种损坏变体测试。参考 `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70`、`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60`、`18-cataclysm-dda` 旧档金样。工作量 3–5 人日；风险：每加字段都要迁移，尽早冻结核心 schema。
- **MUST-7 错误处理与可观测性基线** — 禁止空 catch；`tracing` 结构化日志 + 限频告警 + panic hook/崩溃报告（本地落盘、用户可选上传）；读档/内容加载失败不覆盖当前世界与原档；Mod/脚本边界隔离。参考 `08-dwarfcorp` 空 catch 反例、`33-zhulu` `ZhuluGuard`、`14-space-station-14` Prometheus、`32-worldbox-mcp:MainThreadDispatcher.cs:30-40`。工作量 1–2 人日；风险：日志噪声与隐私，默认脱敏、分级。
- **MUST-8 Mod/扩展契约与登记表** — 首版只做 RON overlay（Register→Load 继承/deferred→Patch 拓扑序→Finalize 校验→Hash）+ 受控钩子表（每个钩子有 ID/触发点/覆盖测试）；登记表 + 启动自检；明确不支持运行期卸载的边界。参考 `31-neomodloader:api/ModFeatureManager.cs:80-90`、`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`、`research-multiplayer-mod-llm` 五阶段。工作量 5–8 人日；风险：范围膨胀，首版不做脚本 VM。
- **MUST-9 仓库治理最小集** — LICENSE（原创素材与代码分开声明）、README（版本/构建/验证/已知限制）、CONTRIBUTING（PR 模板、AI 分级政策、测试要求）、CHANGELOG、决策笔记制度（`write-notes-like-deepseek`）。参考 `14-space-station-14:README.md:35-39`、`13-widelands:README.md:169-175`、前作 K-13。工作量 0.5–1 人日；风险：政策过严影响贡献，采用分级政策。

### Should（V0 之后、Beta 之前）

- **SHOULD-1 契约测试清单** — 每个模块列不变量并映射测试名（序列化往返、队列不丢任务、规则可逆、存档字段全覆盖、补丁登记完整、配置键有调用点）；CI 检查“契约→测试”缺测。参考 `33-zhulu-rebuild` 的 `ModifierPipelineEquivalenceTests`/`PatchRegistryTests`/`SchemaV5Tests`、`27-neighborly` 的可逆规则漏洞。工作量 3–5 人日。
- **SHOULD-2 内容量产质量门** — 新增物种/建筑/神力必须提交内容卡片 + RON + 三组测试骨架 + 数值期望 + 性能预算 + 美术/图标；自动检查图标 RGBA/轮廓唯一、每个工具/神力有处理器与图标、关系对称/有向。参考前作 PL-19、`14` YAML 原型、`01-ashfolk` zod/图标教训。工作量 3–5 人日。
- **SHOULD-3 基准回归与性能报告** — `wb_headless bench` 输出 PL-17 全字段；同机同构建比较；`speed_achieved` 与差距说明；软件渲染单列；数字回链 `PERF_BUDGET.md`（v1.2）/`evidence-ledger.md`（v1.3 §7.2/§7.2.6 EV-P01…P87、GAP-P01…P21）并带 `【原型实测·开发机】`/`[原型未迁移]` 状态戳（D-10、DR-06）；`prototype-results.md` 及分卷已产出 sim-core（EV-P01…P16）、script-bench（EV-P25…P28）、render-demo（EV-P17…P24）与 13 个 v1.3 原型（EV-P36…P87）；`wb_headless bench` 骨架已合 ToyDriver 占位（非生产指标，整机基线待产 EV-P88+）。参考 `14-space-station-14` Content.Benchmarks、`23-thrive` MicrobeBenchmark、前作 PL-17。工作量 2–3 人日。
- **SHOULD-4 长跑守恒与幽灵人口守卫** — 每 400 步审计四账、工单龄、死亡原因、存读一致；人为注入一次“旧代码写 town.pop”应被抓住。参考前作 K-03/K-04、PL-22、`33-zhulu` 快照分区自检。工作量 3–5 人日。
- **SHOULD-5 官方入口三剧本进 `verify`** — first-minute / first-accident / first-year；固定种子、期望观察、指标 JSON、截图路径。参考前作 PL-18、K-15、`13-widelands` 场景回归。工作量 3–5 人日。
- **SHOULD-6 Mod 启用事务与下载治理** — 依赖图 + 三色 DFS + 版本约束 + Commit/Rollback + 新下载默认禁用 + 失败原因 UI；Workshop/目录分页与下载队列超时。参考 `31-neomodloader` 的 `ModEnablePlan`/`ModDepenSolveService`/`ModDownloadService`/`WorkshopDownloadQueue`。工作量 5–8 人日。
- **SHOULD-7 兼容矩阵与真机冒烟** — 记录宿主/引擎/OS/渲染后端/数据版本；未验证版本显式标注；依赖升级后真实冒烟。参考 `32-worldbox-mcp` 的 `docs/compatibility.md` 与 `/capabilities` 冒烟、`13` 的平台 CI。工作量 1–2 人日。
- **SHOULD-8 本地化与文档生成检查** — 扁平键 + 缺键告警；`gen-docs --check` 防工具/字段清单漂移；文档头带 `last_verified_commit`。参考 `31-neomodloader` 的 `LM.cs`、`32` 的 `gen-docs.py --check`、`w06` 的缺键报错。工作量 1–3 人日。

### Nice（有余力再做）

- **NICE-1 独立审查轮次** — 每里程碑一次固定 commit 的审查报告，逐条裁决、留“未核实项”。参考前作 K-14、`00-baseline-review` 的 R2/R3。
- **NICE-2 故障注入与混沌测试** — 磁盘满、损坏档、超时、并发命令、Mod 半加载；参考前作 `14` 的 8 种故障注入。
- **NICE-3 外部调试/MCP 桥** — 只读快照 + 有界命令 + 权限/回合门 + 主线程调度器（阻塞 I/O 离帧）；参考 `32-worldbox-mcp`、`35-dfhack` 的协作式暂停点、`14` Toolshed/ViewVariables。注意其风险：deadline 不是看门狗、权限/回合门要在取槽前。
- **NICE-4 脚本沙箱（deferred，不在蓝图阶段动工）** — 按 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 与 §E I-01 裁决：B（数据 DSL + Mod overlay + 类型/文档级端口预留）**adopted**；C-lite（可选沙箱脚本层，Rhai/Luau/WASM 等）**deferred**——蓝图阶段**不创建 `wb_script` crate、不公开 ABI、不承诺兼容**，只保留 `wb_api` 的 `Observation/Intent/Effect` 纯类型与订阅点 H01–H19 及重访触发条件（P1 核心闭环稳定 + 数据 DSL schema v1 冻结 + 出现 ≥5 个 DSL 无法表达的真实用例 + `script-bench` 表明可控制在 0.2–0.4 ms/4 ms 预算内且确定/回放可验证 + 6–9 人周独立排期）；若重访须遵守 C-04 五条硬约束；参考 `prototype-results.md` 的 `script-bench` 量级（Rhai ≈16–18 µs/调用、wasmi 0.42 µs、wasmtime 0.13–0.15 µs；1000 单位/刻 Rhai 16.8 ms 不可行而 wasmi 0.445 ms——`【原型实测·开发机】` `[原型未迁移]`），并避免 `11-porcupine-fork` 的运行时 C# 编译安全风险。
- **NICE-5 性能看板与历史趋势** — 基准结果入库、按 commit 画趋势；参考 `14` BenchmarkDotNet 与 `23` 内建 benchmark。

### 工程规范（建议写入 02/15 章与 `CONTRIBUTING.md`）

1. **代码格式与静态检查**：`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`；`unsafe` 默认禁止，白名单逐项审查；禁止 `unwrap()/expect()` 出现在可恢复路径（用 `Result` + 上下文错误）；`#[serde(deny_unknown_fields)]` 用于所有内容与存档结构（迁移期显式 `#[serde(default)]` 并配迁移函数）。
2. **依赖与构建**：锁定 `Cargo.lock`；依赖升级单独 PR + 冒烟；`dev` profile 给重依赖开 `opt-level`（参考 `06-rim-rs` 的 `Cargo.toml:34-39` 经验，避免 debug 运行 Bevy 极慢）；`release` 开 LTO 需基准验证；工具链版本写进 `rust-toolchain.toml`。
3. **模块边界与命名**：crate 依赖方向单向（`wb_core ← wb_data ← wb_world ← wb_sim ← wb_save/wb_headless`；`wb_render/wb_app` 只依赖只读视图/帧契约）；禁止 `wb_sim` 依赖 `wb_render/wb_app`；每个 crate 有 `README` 说明职责与不变量；`SystemId`/`EventKind`/`Chunk` 字段只在 00 登记簿定义一次。
4. **错误与日志**：`thiserror` 定义错误类型；跨边界错误附 ID/路径；日志分级 + 限频；关键路径（读档、内容加载、Mod 启用、补丁回查）失败必须可观测并拒绝半状态。
5. **文档与决策**：每个非平凡决定写 Agent Note（Problem/Decision/Alternatives considered/Consequences）并通过 `verify-agent-note-*`；文档头写版本/适用构建；性能数字唯一来源 `PERF_BUDGET.md`/EV-P（D-10），全部数字以 `evidence-ledger.md` 为准并带状态戳；引用外部项目锚点必须回读源码并标“已核验/仅报告”。
6. **代码审查清单**：是否新增全局可变状态；是否引入未登记随机；是否改了遍历顺序/阶段顺序；是否新增字段但未进 schema/存档/迁移；是否新增配置键但无调用点；是否有空 catch/静默降级；是否有性能预算评估；是否有测试覆盖新契约。
7. **提交与发布**：小步提交、每阶段打 tag/记录构建哈希；CHANGELOG 按“破坏性变更/迁移/修复”分类；发布产物带哈希与 `--version`；禁止把“能编译”当“能加载”（参考 `32` 的 0.3.0–0.3.3 事故）。

### 测试策略（建议写入 14 章）

1. **测试分层**：按 P3 的 T0–T9 矩阵执行；`verify` 跑 T0–T4 + T6（V0 后）；夜跑跑 T5/T7/T8；发布门跑 T9。确定性分级统一用 D-02 的 L1（硬门禁）/L2（跨平台）/L3（全定点），不把测试层与确定性分级混名（R2-16）。
2. **入口纪律**：除最小夹具外，测试不得绕过 `World::new`；`wb_headless` 与 `wb_app` 同种子 2000 tick 哈希一致；测试夹具集中 `wb_testkit`，禁止私有世界构造器（前作 PL-18）。
3. **确定性测试**：双实例逐 tick（1 线程 vs 8 线程、批大小 1/2/5）、镜头移动/渲染开关/UI 查询不改变哈希、LOD 切换不改变模型状态；存档中点往返 + 1826 天等价（参考 `17-project-alice`）。LOD 档位由持久模拟状态分区（`Loaded/Settled/Periphery/Background`）固定或随存档保存并带迟滞，不得由渲染相机临时决定（C-03 硬规则⑥、D-02/SAVE-10）。
4. **内容测试**：加载期校验 + 未读字段 + 死配置 + 图标唯一 + 关系对称/有向 + 每个枚举有处理器；新增内容自动生成三组测试骨架（前作 PL-19）。
5. **契约测试**：序列化往返、队列不丢任务、规则可逆、存档字段全覆盖、补丁/钩子登记完整、配置键有调用点；契约清单与测试名映射检查。
6. **长跑与守恒**：每 400 步审计四账、工单龄、死亡原因、幽灵人口；长跑输出 `audit_violations=0`（前作 K-03/PL-22）。
7. **性能与基准**：`bench` 报告必填字段；同机同构建比较；阈值来自需求而非旧脚本；软件渲染单列；`speed_requested != speed_achieved` 时报告差距。
8. **发布与真机**：干净机器/无网启动、真实 GPU 冒烟、存档迁移样本、Mod 合约测试；兼容矩阵显式标未验证项（参考 `32`、`13`、`14`）。

### 里程碑门禁（建议写入 16 章）

| 门 | 条件（二值，未过不得进入下一步） | 证据 | 参考 |
|---|---|---|---|
| M0 门 | workspace 空壳 + `verify` 从干净 checkout 通过 + `wb_headless` 三入口 + `evidence-ledger` 样例 + 样例 Agent Note 通过校验 | CI 日志、证据包、note verify ok | 前作 PL-11、K-13 |
| V0 垂直切片门 | `first-minute`/`first-accident`/`first-year` 三剧本通过；同种子 headless 与 app 哈希一致；核心循环无占位 | `wb_headless scenario --json`、截图、差异报告 | 前作 PL-12、K-15 |
| M3 规模基线门 | 1024² 默认档生成/步耗时 P95/内存/存档字节基线入账；2048² 压力档不崩 | bench 报告（PL-17 字段） | 前作 PL-13 |
| 内容门 | 内容卡片 + RON + 三组测试 + 图标唯一 + 加载校验通过；无死配置 | `validate-content --strict` 报告 | 前作 PL-19、GAP-15 |
| 存档门 | 中点存读等价、旧档金样迁移、8 种损坏变体拒绝且原档不变 | `migrate-samples` 报告 | 前作 K-04、PL-22 |
| 性能门 | 同机同构建 P95 不回退超过阈值；活跃集/分频预算达标；无每 tick 全量扫描告警 | bench 对比报告 | 前作 L-10、`research-sim-ai-pathfinding-perf` |
| 发布门 | 干净机器/无网启动、真机冒烟、依赖锁定、许可证与 CHANGELOG 完整 | 发布清单、兼容矩阵 | `32`、`13`、`14` |
| 停止/回退规则 | 连续两个里程碑未过 V0 或规模基线：先缩范围/砍内容，不换技术栈；换栈须提交证据笔记（性能/美术成本/迁移代价） | 决策笔记、审查报告 | 前作 PL-14、L-18 |

### 风险清单（建议写入 00/15/16 章）

| ID | 风险 | 可能性/影响 | 触发信号 | 缓解 |
|---|---|---|---|---|
| R-01 | 把 SUMMARY/报告二手结论当一手证据写进蓝图 | 高/高 | 锚点只到 SUMMARY 标题；与 REPORT 原意偏离 | 具体机制/参数必须回读源码或 REPORT；R2 抽检；标“已核验/仅报告” |
| R-02 | 上下文耗尽/并行协作漂移 | 中/高 | 子进程读 20+ 大报告、多人改同一契约 | 任务卡写只读清单/写作用域/产物上限；R0 冻结登记簿；每轮 commit |
| R-03 | 范围膨胀（300+ 物种、万级规则）成为纸面目标 | 中/高 | 13 预算/04 物种表未按规模缩放 | 内容档 C0/C1/C2 + 缩放表 + 3 个量产样例；V0 前禁扩内容 |
| R-04 | 确定性口径被“允许浮点”悄悄放松 | 中/中 | 裁决与测试表述冲突 | 冻结 D-02 确定性分级承诺（L1 硬门禁 / L2 跨平台 / L3 全定点）与浮点白名单；`--compare-threads` 门；LOD 档位由持久状态分区决定（C-03 硬规则⑥），不得由渲染相机决定 |
| R-05 | 多入口手工同步复发（帧/存档/枚举/工具清单） | 高/高 | 加字段改 >3 处；生成物与源不一致 | schema/代码生成 + CI 脏 diff 检查；`gen-docs --check` |
| R-06 | 测试数量繁荣但契约未覆盖 | 高/高 | 有测试文件却核心缺陷仍在 | 契约清单→测试映射；bug 必附反例测试；评审看契约 |
| R-07 | 文档/数字漂移（旧构建、旧规则、旧口径） | 高/中 | 蓝图引用无构建戳数字；文档与代码不符 | `evidence-ledger` 唯一来源；文档带 `last_verified_commit`；引用前回代码 |
| R-08 | 存档/内容迁移债务累积 | 中/高 | 每加字段都改格式；旧档金样缺失 | 冻结核心 schema；迁移函数表；旧档金样进 CI；内容/生成指纹 |
| R-09 | Mod/脚本边界失控（安全、性能、半加载） | 中/高 | Mod 直接改模拟对象；加载失败仍注册；热重载引用失效 | overlay 五阶段 + 事务启用 + 失败回滚 + 新下载默认禁用 + 沙箱限时 |
| R-10 | 闭源宿主反射/补丁路线被误当长期方案 | 中/中 | 补丁静默空枪；依赖升级 DLL 不加载 | 仅移植期使用；登记 + 启动回查 + 真机矩阵 + 版本锁定 |
| R-11 | 性能回归/基准噪声被当成“优化成功” | 中/中 | 不同机器/不同构建比较；FPS 高但倍率不达标 | PL-17 报告字段；同机同构建；四口径分开；软件渲染单列 |
| R-12 | 长跑内存/关系图增长（死者不销毁、历史不归档） | 中/高 | 内存随 tick 线性上升；事件表无限增长 | 历史冷存储/归档；死亡清理；长跑内存与实体数审计 |
| R-13 | 社区治理缺位（无许可证、无贡献流程、AI 政策冲突） | 中/中 | 外部复用/贡献受阻；低质量 PR 淹没 | LICENSE + CONTRIBUTING + PR 模板 + 分级 AI 政策 + 兼容矩阵 |
| R-14 | 反馈回路滞后：验收由实现者自评 | 中/高 | 连续里程碑无真实试玩；玩家反馈只在后期 | 每里程碑 demo 剧本 + 每两 M 真实试玩；反馈进场景库；停止规则 |

## 证据锚点汇总

> 以下 92 条均已回读 `repos/<id>/` 对应文件核验（行号基于本仓库快照；第 91–92 条为仓库根目录/LICENSE 的目录级核验；其余 90 条通过 `sed`/`grep` 读取源码行确认）。锚点格式 `project_id:path:line`。

| # | 锚点 | 符号/机制 | 核验要点 |
|---:|---|---|---|
| 1 | `13-widelands:src/commands/cmd_queue.h:28-46` | `kCommandQueueBucketSize` | 65536 桶；注释记录旧 `priority_queue` 在大对局成瓶颈 |
| 2 | `13-widelands:src/logic/game.cc:883-886` | `Game::think` | TODO：自动保存时机取决于电脑速度与 fps，对回归测试很糟 |
| 3 | `13-widelands:src/ui/basic/panel.cc:427-432` | `Panel::do_run` | TODO：锁过宽；Lua 入口锁序约束 |
| 4 | `13-widelands:regression_test.py:178-181` | 回归脚本参数 | `--homedir=<run_dir>`、`--fail-on-errors` |
| 5 | `13-widelands:README.md:169-175` | AI 内容政策 | 拒收纯/大量 AI 生成内容；AI PR 可立即关闭 |
| 6 | `14-space-station-14:Content.YAMLLinter/Program.cs:81-92` | `ValidateInstance` | 起真实实例解析 `IPrototypeManager` 校验原型 |
| 7 | `14-space-station-14:.github/workflows/build-test-debug.yml:53-61` | CI | 运行 `Content.Tests` 与 `Content.IntegrationTests` |
| 8 | `14-space-station-14:README.md:35-39` | AI 贡献声明 | 不接受低投入/整包 AI 生成代码、美术、文档 |
| 9 | `14-space-station-14:CONTRIBUTING.md:1-9` | 贡献指南 | 要求先读 codebase conventions 与 PR guidelines（2025-12-06 更新） |
| 10 | `14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:162-222` | 固定步长累加器 | `MaxQueuedTicks=5`、accumulator 限幅、while 扣 tickPeriod |
| 11 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityManager.Components.cs:2698-2705` | `EntityQueryEnumerator` | 基于组件字典枚举器，非按原型过滤 |
| 12 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:117-124` | `Archive` | TODO：`new GasMixture` 占 LINDA 约 1/5 耗时 |
| 13 | `14-space-station-14:Content.Server/Power/EntitySystems/PowerNetSystem.cs:290-294` | `UpdateApcPowerReceiver` | TODO：每 tick 查询全部电力组件再比较，应改为变更列表 |
| 14 | `23-thrive:doc/testing.md:12-21` | 双测试栈 | xUnit 纯 C# 快测 + gdUnit4 Godot 内测；benchmark 不进默认测试 |
| 15 | `23-thrive:src/general/base_stage/WorldSimulation.cs:358-367` | `CreateEmptyEntity` | `Processing` 时抛 `InvalidOperationException`，须走延迟创建 |
| 16 | `23-thrive:src/auto-evo/AutoEvoRun.cs:57-60` | 种子注释 | 显式种子只覆盖突变/迁移流，不使整个 Auto-Evo 确定 |
| 17 | `23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69` | `MichePopulation.Simulate` | TODO：仍 `new XoShiRo256starstar()` |
| 18 | `18-cataclysm-dda:src/flexbuffer_json.cpp:249-262` | `JsonObject::report_unvisited` | 报告未读字段的机制 |
| 19 | `18-cataclysm-dda:src/player_activity.h:54-73` | `player_activity` | 大段 deprecated 成员块，建议新建 activity_actor |
| 20 | `07-keeperrl:check_serial.sh:1-20` | 序列化检查脚本 | 只抽取 `SERIAL(...)`/`SERIALIZE_ALL` 字段名做集合比较 |
| 21 | `07-keeperrl:test.cpp:59-82` | `testTimeQueue` | 整段断言被 `/* ... */` 注释 |
| 22 | `07-keeperrl:util.h:888` | `RandomGen Random` | 全局 `extern RandomGen Random` |
| 23 | `07-keeperrl:main.cpp:354` | `Random.init` | 按 `time(nullptr)` 播种 |
| 24 | `19-citybound:cb_server/main.rs:36-50` | 主循环 | 单线程回调式启动；存档版本不匹配仅提示 |
| 25 | `19-citybound:cb_util/src/random.rs:42-44` | `uuid()` | `Uuid::from_random_bytes(thread_rng().gen())` |
| 26 | `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232` | `UpdateSystems` | `try { updateSystem.Update } catch (Exception) { }` 空 catch |
| 27 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:63-71` | `WorldTime.Update` | 用 `ElapsedGameTime`（报告指出为 `.Milliseconds` 分量） |
| 28 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255` | `Parameter.ToJson` | 循环内首次迭代即 `return`，多键只写首键 |
| 29 | `10-project-porcupine:Assets/Scripts/State/NeedState.cs:19-35` | `NeedState.Update` | `needPercent=0`、`biggestNeed=null` 局部变量，从不赋值 |
| 30 | `11-porcupine-fork:Assets/Scripts/Models/Functions/Parameter.cs:195-208` | `Parameter.ToJson` | 同源缺陷延续到分叉 |
| 31 | `11-porcupine-fork:Assets/Scripts/Models/Area/TemperatureDiffusion.cs:152-160` | `UpdateTemperature` | `world.RoomManager.Count != diffusion.Length` 几乎恒真 |
| 32 | `11-porcupine-fork:Assets/Scripts/Models/Prototypes/PrototypeManager.cs:135-143` | `PrototypeManager.Initialize` | `isInitialized` 守卫导致重进世界不刷新原型 |
| 33 | `29-phos:backend/app/services/ai_service.py:866-870` | 裁判提示词枚举 | `agreement_type`: `trade|military|diplomatic|cultural|humanitarian` |
| 34 | `29-phos:backend/app/services/game_engine.py:852-856` | `at_war_with` | 仅在同盟防御分支追加，无玩家宣战写入入口 |
| 35 | `29-phos:backend/app/routers/game.py:54-60` | `/action` | 旧端点把 dict 传 `consequences: str` 路径 |
| 36 | `30-worldbox-llm:server.js:288-295` | 请求解析 | 省略 `apiKey` 时回退 `DEFAULT_API_KEY`；无鉴权 |
| 37 | `30-worldbox-llm:server.js:333-344` | `messages` | 人格与共享格式约束分两条 system 消息，自定义世界提示词不并入格式契约 |
| 38 | `31-neomodloader:services/InstalledMod.cs:80-84` | 状态机 | 注释：NML 无法卸载 mod，禁用下次启动生效 |
| 39 | `31-neomodloader/api/ModDeclare.cs:225-230` | `IncompatibleWith` | 注释称“Not implemented yet” |
| 40 | `31-neomodloader/services/ModCompileLoadService.cs:1051-1060` | Roslyn 编译 | `CSharpCompilation.Create` + `deterministic: true` |
| 41 | `31-neomodloader/api/ModFeatureManager.cs:80-90` | `FeatureTreeNode` | 特征依赖树节点 |
| 42 | `33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70` | `Purposes` | 补丁用途登记表（税收/忠诚/好感/兵员上限等） |
| 43 | `33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16` | 补丁事故注释 | 字符串类型名被解析到 0Harmony → 五守卫全空枪 → 人口 3000→300 |
| 44 | `33-zhulu-rebuild:Tests/TestRunner.cs:38-50` | 控制台测试运行器 | 零 NuGet 依赖，Domain 层单测入口 |
| 45 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70` | `Save` | v5 分区注册（幂等）；原子写与备份链路起点 |
| 46 | `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:48-60` | `Agg`/`AggSnapshot` | 数值修正聚合与只读快照 |
| 47 | `33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:41-44` | 分区自检 | 期望 23 个快照分区，不符打 error |
| 48 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:155-159` | `PeriodicSnapshotSeconds` | 周期全量快照禁用（0），快照=整世界重载 |
| 49 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2320` | 差分预算注释 | 每秒全量 Actor JSON 打满通道，改为预算轮转 |
| 50 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:618-625` | `Terraform_Prefix` | Follower 拦截地形写入 |
| 51 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:687-702` | `SuppressFollowerDie_Prefix` | Follower 拦截本地死亡 |
| 52 | `34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-340` | `OnMirror` | 仅检查会话/房间/King，不解析 Payload |
| 53 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40` | 调度器注释 | deadline 是排队 deadline，无法中断已开始动作；阻塞 I/O 禁入队 |
| 54 | `32-worldbox-mcp:docs/game-api-notes.md:326-336` | 依赖事故 | HarmonyX 拉入 `MonoMod.Backports`、Newtonsoft 重载冲突致 DLL 不加载 |
| 55 | `36-df-structures:.github/workflows/check-type-sizes.yml:1-15` | 尺寸 CI | 仅在 `pull_request` 触发 |
| 56 | `36-df-structures:tools/generate-type-size-comment.py:18-26` | 尺寸过滤 | 特例：全部为新增类型时清空报告 |
| 57 | `27-neighborly:src/neighborly/defs/defaults.py:758-762` | `DefaultJobRoleDef` | `requirements=[]` 硬编码 |
| 58 | `27-neighborly:src/neighborly/helpers/relationship.py:204-208` | `remove_social_rule` | 误调 `add_rule(rule)` |
| 59 | `28-cultivation-world-sim:src/classes/core/avatar/action_mixin.py:74-90` | `commit_next_plan` | 计划提交与 `can_start` 校验入口 |
| 60 | `28-cultivation-world-sim:src/utils/llm/client.py:281-292` | `_get_semaphore` | 全局并发信号量 |
| 61 | `28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-14` | `phase_handle_interactions` | 空函数占相位 |
| 62 | `01-ashfolk:docs/plan.md:67-68` | 帧契约 | 每个帧字段需改三处：`frame.ts`、`FrameBuilder`、`frameBuffers` |
| 63 | `01-ashfolk:docs/plan.md:685-694` | 治理选择 | 无 ECS、无 worker 内事件总线、无按版本存档迁移（靠指纹拒绝） |
| 64 | `01-ashfolk:biome.jsonc:44-60` | lint 分层 | 按路径 overrides 配置 linter（强制分层导入） |
| 65 | `01-ashfolk:src/generation/generation-fingerprint.ts:45-60` | `generationFingerprint` | 32 位生成指纹 |
| 66 | `02-gaia-maker:.github/workflows/ci.yml:20-28` | CI | 只跑 `cargo check` 与 `cargo test`（源码 0 测试） |
| 67 | `02-gaia-maker:src/planet/sim.rs:95-99` | `Sim` 初始化 | `rng: misc::get_rng()`，随机不入档 |
| 68 | `02-gaia-maker:src/planet/misc.rs:118-121` | `ConstantDist::sample` | 上下界同为 `mean - d`，随机性失效 |
| 69 | `04-songs-of-foss:sote/libsote/libsote.lua:125-140` | `init_mem_reserve` | `VirtualAlloc(0x8000000000, 0x5000002000, ...)` 固定地址 |
| 70 | `05-stella-dei:src/simulation/planet.zig:466-472` | 并行上传注释 | 用“几乎看不出”合理化数据竞争 |
| 71 | `06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14` | 模拟 crate 依赖 | 仅 `rimworld_defs/thiserror/serde/serde_json`，无 Bevy |
| 72 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10` | 存档兼容注释 | 存档不能跨 Def 数据移动（下标未按 defName 重映射） |
| 73 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-100` | `fingerprint` | 对 Def 表名字做 FNV-1a，不含字段值 |
| 74 | `09-goblin-camp:Source/Entity/NPC.cpp:655-662` | `NPC::Think` | 约 1,000 行状态机入口；文件 3,634 行（`wc -l` 核验） |
| 75 | `09-goblin-camp:Source/Util/Game.cpp:1-3` | 主游戏文件 | 文件 3,004 行（`wc -l` 核验） |
| 76 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60` | revision 加载 | 读取 `revisions/<Entity>/<n>.json` 并按 version 排序 |
| 77 | `12-mindustry:core/src/mindustry/entities/comp/BuildingComp.java:184-188` | `writeBase` | 注释自认 legacy mess，建议 1-integer bitmask + byte version |
| 78 | `12-mindustry:core/src/mindustry/ai/ControlPathfinder.java:124-131` | `fields` 注释 | 主线程读、寻路线程写的 “very dangerous usage” |
| 79 | `16-veloren:rtsim/src/data/mod.rs:35-40` | `CURRENT_VERSION` | `= 11`，仅当想硬清 rtsim 数据时递增 |
| 80 | `16-veloren:common/src/slowjob.rs:44-52` | `SlowJobPool` | 按作业类型限流的慢作业池 |
| 81 | `17-project-alice:tests/determinism_tests.cpp:95-119` | `compare_game_states` | 并行双实例、逐 tick 比较 `checksum_key` |
| 82 | `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-25` | `SnapshotDelta` | 快照双向差分语义；定长/变长字段分类 |
| 83 | `20-powder-toy:src/common/tpt-rand.cpp:10-24` | `RNG::next` | 显式状态 PRNG，状态可入快照 |
| 84 | `24-alien:source/Engine/Impl/GarbageCollectorKernelsService.cu:25-32` | GC 判定 | `cudaDeviceSynchronize()` + D2H 每 tick 读回 bool |
| 85 | `24-alien:source/Engine/Impl/Kernels/CudaNumberGenerator.cuh:112-130` | 随机表 | 主机侧 `getRandomNumbers_host` 生成随机表 |
| 86 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:30-34` | `generate` | 首行 `Math.random = Alea(seed)` 全局替换 |
| 87 | `26-worldengine:worldengine/simulations/precipitation.py:31-45` | `_calculate` | 降水只读温度与自身噪声（无雨影/风/海距） |
| 88 | `35-dfhack:library/LuaTools.cpp:506-512` | `interrupt_init` | `lua_sethook(..., LUA_MASKCOUNT, 16384)`（文档写 256） |
| 89 | `35-dfhack:library/modules/EventManager.cpp:1304-1308` | `EventManager` | `reportStr.find("severed part")` 未与 `npos` 比较 |
| 90 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2280` | `AddEventMessage` | 事件消息入队（10 秒淡出、不入档） |
| 91 | `36-df-structures:README.md` / 仓库根 | 许可证 | 无 LICENSE 文件（本地目录核验） |
| 92 | `33-zhulu-rebuild` / `22-sands-of-rust` / `37-procgen-links` 仓库根 | 许可证 | 均无 LICENSE 文件（本地目录核验） |

> 核验统计：上表 92 条中除第 91–92 条为目录级核验外，其余均通过 `sed -n` 读取 `repos/` 对应行确认；标 `[报告]` 的锚点未列入本表（文中单独标注）。

## 覆盖缺口与置信度

- **已覆盖**：43 份 SUMMARY 的“避坑/局限/成熟度”小节全部通读；22 份 REPORT.md 的 §12 避坑章节与测试/治理章节（13、14、18、23、07、19、08、10、11、29、30、31、32、33、34、36、27、28、01、02、06、12、17、20）精读；`research-prior-lessons.md` 的 L-01…L-18、K-01…K-16、§4 数字审计、§5 交叉印证、§6 PL-01…PL-25 全文；`00-baseline-review.md` 的冲突/缺口/风险清单；`research-worldgen-climate-gridphysics`、`research-multiplayer-mod-llm`、`research-sim-ai-pathfinding-perf` 摘要；`repos/` 回读核验 70+ 源码锚点（含 `13-widelands`、`14-space-station-14`、`23-thrive`、`18-cataclysm-dda`、`07-keeperrl`、`19-citybound`、`08-dwarfcorp`、`10/11-porcupine`、`29-phos`、`30-worldbox-llm`、`31-neomodloader`、`33-zhulu-rebuild`、`34-worldbox-multiplayer`、`32-worldbox-mcp`、`36-df-structures`、`27-neighborly`、`28-cultivation-world-sim`、`01-ashfolk`、`02-gaia-maker`、`04-songs-of-foss`、`05-stella-dei`、`06-rim-rs`、`09-goblin-camp`、`12-mindustry`、`16-veloren`、`17-project-alice`、`20-powder-toy`、`24-alien`、`25-fantasy-map-generator`、`26-worldengine`、`35-dfhack`、`03-worlds`）。R2 修订另读：`synthesis/blueprint/prototype-results.md` 及独立分卷（已产出 sim-core、script-bench、render-demo、content-schema、pixelfx 与 13 个 v1.3 原型）、`synthesis/blueprint/PERF_BUDGET.md`（v1.2，EV-P01…P87、GAP-P01…P21）、`synthesis/blueprint/evidence-ledger.md`（v1.3，§7.2/§7.2.6 EV-P01…P87）、`synthesis/blueprint/CONTRACTS-R0.md`（C-03 硬规则⑥ LOD、C-04/GATE-03 L1 门禁）、`synthesis/blueprint/SHARED_CONTEXT.md`（D-02/D-06/D-10）、`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（B adopted、C-lite/D deferred）。
- **原型实测与数字口径（R2-05 修订）**：此前本专题仅引 `evidence-ledger` 的历史 EV 行、未回链原型实测，属过时缺口；现统一按 D-10 口径：性能数字唯一来源 `PERF_BUDGET.md`/EV-P，原型底稿 `prototype-results.md` 及分卷已产出（EV-P01…P87 已登记；`wb_headless bench` 骨架已合 ToyDriver 占位、非生产指标，整机基线标 `[待实测]` EV-P88+）。本专题引用处全部带 `【原型实测·开发机】`（i7-12700H/20T、Win11、rustc 1.100.1 release、3 次中位、约 50% 后台负载、`[波动]` 仅按量级）与 `[原型未迁移]`（DR-06）；原型数字只回答“量级是否可信”，不是目标机保证、不是验收阈值。关键数字：EV-P01 CA 1024² 1.79 ms/tick、EV-P02 2048² 7.74 ms/tick、EV-P03 脏块跳过 0.408/0.080/0.773 ms（动态/笔刷/降雨）、EV-P14 存档 10 万实体 5.34 MiB 编/解 1.22/1.38 ms、EV-P15 相位分组调度 0.103 ms vs 全量 0.705 ms、EV-P10/P11 A* 8.6 µs/381 µs、EV-P12 流场 256² 1.96 ms、EV-P05 8T 4.65–5.25×、EV-P16 正确性汇总；script-bench 已登记 EV-P25…P28。
- **仅从 SUMMARY/REPORT 引用、未回读源码的锚点**：`10-project-porcupine` 的 `JobQueue.cs:114-153` 与 `Character.cs:371-408`、`11-porcupine-fork` 的 `Job.cs:156` 与 `WorldGenerator.cs:107`、`08-dwarfcorp` 的 `ChunkManager.cs:178`/`VoxelChunk.cs:105-127`、`19-citybound` 的 `EvaluationRequester` 空实现、`12-mindustry` 的 `Team.java:49-59`/`JobQueue.cs:49-51`、`14-space-station-14` 的 `NodeGroupSystem.cs:56`、`34-worldbox-multiplayer` 的 epoch 推断、`31-neomodloader` 的 `DebugService.cs:69` 等；文中已标 `[报告]` 或不作为裁决依据。
- **未运行任何被调研的参考项目**：全部结论为静态阅读 + 源码锚点核验；参考项目的性能数字（如 LINDA 1/5 耗时、TestRunner 41 套件）来自源码注释/报告，不是本专题实测。本项目原型数字（EV-Pxx/script-bench）来自 `prototype-results.md` 的已有实测，非本专题新跑；本专题未运行 `wb_headless`/`cargo test`。
- **R2 修订后仍存的核验边界**：`PERF_BUDGET.md` 的 GAP-P01…P20 多为“生产实现待实测”；`render-demo` 已实测登记 EV-P17…P24（`[原型未迁移]`）；`script-bench` 已登记 EV-P25…P28；EV-P01/P02 为简化 CA（3 B/格 + 双缓冲）原型，非生产 16 B 热层，引用须带 `[原型未迁移]`。
- **社区治理结论的边界**：`README`/`CONTRIBUTING`/LICENSE 为仓库原文核验；但“社区活跃度/维护者响应/PR 通过率”未做外部统计，`13-widelands`/`14-space-station-14` 的 AI 政策仅代表其项目立场，不能推断所有开源社区。
- **`w04-widelands-site`**：仅有百科抓取物，本专题只作旁证；`11-porcupine-fork` 的“分叉新增 vs 原版”无法仅凭本地单提交划分，文中按“同源缺陷延续”表述，不归因具体作者。
- **需后续核验**：① 《新世界盒》实际 `verify` 耗时与 CI 成本；② 长跑 20,000 tick 的内存增长与事件表归档策略；③ Mod overlay 五阶段在 Rust 中的实现复杂度与热重载边界；④ 贡献分级 AI 政策在真实外部贡献中的效果；⑤ 跨平台确定性（L2）在引入浮点/并行后的实测差异（L1 同平台同论坛已由 EV-P16 的简化 CA 局部验证，但“生产 16 B 热层”未测）；⑥ `render-demo` 渲染数字与 `wb_headless bench` 整机基线（EV-P17…P29+ 待实测）。
- **置信度**：高（工程实践与避坑结论均有 2 个以上项目源码级锚点或前作实测支撑；社区/治理与测试策略部分为归纳，已标边界）。

## 详实附录索引

- 本专题 Agent Note：[`notes/implemented/architecture/2026-12-17-theme-20-engineering-pitfalls-community.md`](notes/implemented/architecture/2026-12-17-theme-20-engineering-pitfalls-community.md)（Status: implemented；首选路线、5 组备选对手、后果与重访信号）。
- 本专题附录：[`20-engineering-pitfalls-community.appendix.md`](20-engineering-pitfalls-community.appendix.md)（43 项目避坑/局限逐项摘录、锚点回读记录、红宝书补充条目、CI/测试模板与门禁检查表）。
- 证据深读（均已回读片段并引用）：
  - `reports/13-widelands/REPORT.md`（§8 性能/并发、§9 存档/Mod、§12 避坑、§13 导读）
  - `reports/14-space-station-14/REPORT.md`（§2 循环/预算、§7 解耦、§8 性能、§9 存档/Mod、§12 避坑）
  - `reports/23-thrive/REPORT.md`（§7 解耦、§8 性能、§9 存档、§12 避坑、§14 成熟度）
  - `reports/18-cataclysm-dda/REPORT.md`（§2 循环、§7 解耦、§9 存档、§12 避坑）
  - `reports/07-keeperrl/REPORT.md`（§2 循环、§7 解耦、§9 存档、§12 避坑）
  - `reports/19-citybound/REPORT.md`（§8 并发、§9 存档、§12 避坑）
  - `reports/08-dwarfcorp/REPORT.md`（§8 性能、§9 存档、§12 避坑）
  - `reports/10-project-porcupine/REPORT.md`、`reports/11-porcupine-fork/REPORT.md`（§12 避坑）
  - `reports/29-phos/REPORT.md`、`reports/30-worldbox-llm/REPORT.md`、`reports/31-neomodloader/REPORT.md`（§12 避坑）
  - `reports/33-zhulu-rebuild/REPORT.md`、`reports/34-worldbox-multiplayer/REPORT.md`、`reports/32-worldbox-mcp/REPORT.md`（§12 避坑与工程流程）
  - `reports/36-df-structures/REPORT.md`、`reports/27-neighborly/REPORT.md`、`reports/28-cultivation-world-sim/REPORT.md`（§12 避坑）
  - `reports/01-ashfolk/REPORT.md`、`reports/02-gaia-maker/REPORT.md`、`reports/04-songs-of-foss/REPORT.md`、`reports/05-stella-dei/REPORT.md`（§12 避坑）
  - `reports/06-rim-rs/REPORT.md`、`reports/09-goblin-camp/REPORT.md`、`reports/12-mindustry/REPORT.md`、`reports/16-veloren/REPORT.md`、`reports/17-project-alice/REPORT.md`、`reports/20-powder-toy/REPORT.md`、`reports/24-alien/REPORT.md`（§12 避坑）
  - `reports/*/SUMMARY.md`（全部 43 份的避坑/局限/成熟度小节）
  - `reports/*/ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`（按需引用；未逐份通读）
- 蓝图研究：
  - `synthesis/blueprint/research-prior-lessons.md`（L-01…L-18、K-01…K-16、§4 数字审计、§5 交叉印证、§6 PL-01…PL-25）
  - `synthesis/blueprint/research-prior-lessons-SUMMARY.md`
  - `synthesis/blueprint/00-baseline-review.md`（§3.2 冲突、§4 GAP、§7 风险清单与开放问题）
  - `synthesis/blueprint/research-worldgen-climate-gridphysics-SUMMARY.md`、`research-multiplayer-mod-llm-SUMMARY.md`、`research-sim-ai-pathfinding-perf-SUMMARY.md`
  - `synthesis/blueprint/prototype-results.md`（十八节 + 独立分卷；EV-P01…P87 已登记）与 `prototype-results-SUMMARY.md`
  - `synthesis/blueprint/PERF_BUDGET.md`（v1.2，EV-P01…P87/GAP-P01…P21）与 `PERF_BUDGET-SUMMARY.md`
  - `synthesis/blueprint/evidence-ledger.md`（v1.3，§7.2/§7.2.6 EV-P01…P87 与 `【原型实测·开发机】` 戳）
  - `synthesis/blueprint/CONTRACTS-R0.md`（C-03 硬规则⑥ LOD 由持久状态分区、⑧ L1/L2/L3；C-04/GATE-03；C-03/SAVE-10 `chunks_state`）、`CONTRACTS-R0-SUMMARY.md`
  - `synthesis/blueprint/SHARED_CONTEXT.md`（A-01、C-03/D-02、D-06、D-10）、`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（B adopted、C-lite/D deferred）
  - `synthesis/CONFLICT_PRESCAN.md`、`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_ADJUDICATION.md`
