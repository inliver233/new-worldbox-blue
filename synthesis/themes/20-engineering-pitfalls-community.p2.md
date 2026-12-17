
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
- 机制：`17-project-alice:tests/determinism_tests.cpp:95-119` 的 `compare_game_states` 并行跑两个实例、逐 tick 比 `checksum_key`，并有 1826 天存读等价、回放与 PRNG/浮点结合律回归；`13-widelands` 逻辑线程 + 同步流内 200 ms MD5 摘要、`SyncWrapper` 32 段摘要、失配写 `.wse` 并暂停，回放 `.wry` 在头部写 RNG 状态并先“从刚保存的初始存档重载”再重放；`20-powder-toy` 的 `SnapshotDelta.cpp:5-25` 定义快照差分的可逆语义，RNG 状态入快照（`tpt-rand.cpp:10-24`）；反面：`06-rim-rs` 的 `DefId` 存表下标、`23-thrive` 的 Auto-Evo 显式种子仍不保证整体确定（`AutoEvoRun.cs:57-60`、`CalculateSteps/CalculatePopulation.cs:67-69`）、`12-mindustry` 以“同步随机种子”当确定性同步被作者自己否定。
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
- 代价：schema 设计与迁移成本；继承/覆盖语义（列表整体替换而非合并、不能删父组件）需要文档与校验；脚本 VM 有安全与性能代价。
- 适用条件：自有引擎首版 = 强类型 RON + 继承/标签 + 加载期校验 + 少量事件/行为钩子；脚本 VM 仅放低频扩展；不采用反射 API 作为长期契约。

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
- 机制：`14-space-station-14` 的 `Content.Benchmarks` 用 BenchmarkDotNet 在真实地图 `saltern.yml`/`box.yml` 上跑 `PvsBenchmark`（玩家数 1/8/80）、`ComponentQueryBenchmark`、`GasReactionBenchmark` 等；`23-thrive` 有 `MicrobeBenchmark` 与 `test/code_benchmarks`（默认不进测试）；`13-widelands` 的回归脚本可加超时/ASAN；前作 `research-prior-lessons` 指出两套互不一致的三档 bench 表、旧构建成绩被继续引用，并给出 `git_sha/data_hash/seed/map/ticks/step_ms{p50,p95,p99,max}/throughput_sps/speed_requested/speed_achieved/peak_mib/save_bytes/host.renderer/software_renderer` 必填字段（PL-17）；`17-project-alice` 的 `profiling_tests.cpp` 已被注释，说明基准容易腐化。
- 为什么：前作 L-10 证明“FPS 高不代表倍率达标、旧成绩不是当前结果”；`14` 的预算 cvar 与 benchmark 是把“性能是功能”落地的范本。
- 代价：基准机器/环境差异导致噪声；需要固定 runner 或按同机同构建比较；报告存储成本。
- 适用条件：M1 起建基线，M3/M5 起进门禁；每 M 报告至少含步耗时 P95、吞吐、峰值内存、存档字节。

**C14（决策笔记、独立审查与证据台账）** 结论：把“为什么、否了什么、代价是什么、何时重访”与代码一起版本化；审查报告固定 commit 并逐条裁决；数字只有一个带戳的来源。
- 机制：前作 `write-notes-like-deepseek` 制度（Problem/Decision/Alternatives/Consequences + 机械校验）与 K-12/K-13/K-14；`33-zhulu-rebuild` 的源码注释保存了完整的“事故档案”（字符串类型名、反射缓存、双前缀、读档时序等）；`32-worldbox-mcp` 的 `TODOS.md` 把死路记成可验证债务；`00-baseline-review.md` 要求每条吸收写清“改哪一节、依据哪个锚点、被否方案、验收测试”；反面：`17-project-alice` 的 `docs/save_file_formats.md` 写 zlib 实际 Zstd、`35-dfhack` 性能文档与代码不符、`26-worldengine` 宣称雨影未实现。
- 为什么：前作 L-12 与 `research-prior-lessons` §4 的可靠性审计表明，没有台账的数字会跨文档漂移；没有 Alternatives 的决定会被后人重走老路。
- 代价：写笔记与维护台账的时间；需要脚本校验格式与锚点存在性。
- 适用条件：所有非平凡决策；建议每个里程碑结束做一次独立审查（固定 commit、留“未核实项”）。
