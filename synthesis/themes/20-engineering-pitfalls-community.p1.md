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
