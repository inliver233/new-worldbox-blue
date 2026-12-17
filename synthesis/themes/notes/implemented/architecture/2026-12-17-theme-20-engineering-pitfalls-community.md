# Agent Note: 专题 20 推荐技术路线：分层机器门禁 + 确定性/存档/内容三层回归 + 自有引擎稳定扩展契约

Status: implemented

## Problem

《新世界盒》要在 Rust + Bevy 上做 1024² 瓦片、10 tick/s、单步 4 ms 预算、可回放、可 Mod、可长跑的世界模拟；而 43 个参考项目的工程成熟度两极分化：`14-space-station-14`、`13-widelands`、`23-thrive`、`17-project-alice`、`33-zhulu-rebuild`、`01-ashfolk` 把 CI、无头回归、确定性对拍、内容 lint、契约测试做成了日常；`02-gaia-maker`、`05-stella-dei`、`19-citybound`、`29-phos`、`30-worldbox-llm` 则因无测试、无门禁让缺陷长期潜伏。前作两轮（JS 网页版与 Go/Three.js `strata`）停在半路的主因不是技术栈，而是 18 条根因（`research-prior-lessons.md` L-01…L-18）：内容/规则/界面多真源、模拟—视图多内核镜像、身份与显示脱节、广度先于深度、验证与数字口径失守。本专题必须回答：M0–V0 阶段该立哪些工程门禁；测试如何分层且不靠数量自欺；内容/存档/Mod/社区治理从第一天怎么定契约，才能避免重演“测试全绿但体验不对”“能编译但不能加载”“旧档一升级就坏”的三类事故。本项目 `prototype-results.md` 已产出 `sim-core` 与 `script-bench` 实测（2026-12-17）：CA 1024² 串行全量 1.79 ms/tick、2048² 7.74 ms/tick（`EV-P01`/`EV-P02`，`【原型实测·开发机】` `[原型未迁移]`），1024² 全图已占 4 ms 单步预算 44.8%；`PERF_BUDGET.md`（v1.0，EV-P01…P16、GAP-P01…P20）与 `evidence-ledger.md`（v1.1 §7.2）是性能数字唯一来源（D-10），`render-demo` 未出数、`wb_headless bench` 未建，均标 `[待实测]`。

## Decision

**首选路线：M0 起采用“分层机器门禁 + 确定性/存档/内容三层回归 + 声明式 Mod overlay 与稳定 API”，V0 垂直切片通过后再加严；不采用闭源宿主的反射/补丁路线作为长期方案。**

1. **workspace 与依赖方向**：建 `wb_core / wb_data / wb_world / wb_sim / wb_save / wb_headless / wb_render / wb_app / wb_mod / wb_api`；`wb_sim` 零 `bevy_*` 依赖、可无头运行，`cargo tree -p wb_sim` 进 CI。依据：`06-rim-rs:crates/rimworld_sim/Cargo.toml:9-14`（模拟 crate 只依赖 defs/serde）、`23-thrive` 的纯模拟 ECS + 表现投影、`01-ashfolk` 的 Worker 隔离；反例是 `05-stella-dei:src/simulation/planet.zig:466-472` 的模拟内嵌 GL 与并发竞争注释。
2. **一条 `verify` 命令**：`fmt`、`clippy -D warnings`、依赖方向、单测/契约、内容严格校验、确定性双实例 2000 tick 哈希、存档中点往返、notes 校验、`gen-docs --check`、锚点台账检查；夜跑加长跑、基准（数字回链 `PERF_BUDGET.md`/EV-P，D-10；`prototype-results.md` 已产出 sim-core 与 script-bench，render-demo 未出数）、旧档迁移。入口必须与正式 `World::new` 同源（`wb_headless scenario/longrun/bench`）。依据：`13-widelands:regression_test.py:178-181`（`--homedir` + `--fail-on-errors`）、`23-thrive:doc/testing.md:12-21`（xUnit + gdUnit4 双栈）、`17-project-alice:tests/determinism_tests.cpp:95-119`（双实例逐 tick `checksum_key`）、`33-zhulu-rebuild:Tests/TestRunner.cs:38-50`（零依赖控制台运行器）。
3. **分层门禁（回应 G22）**：M0–V0 前只强制五件套：静态检查、纯函数单测、确定性双实例、存档往返、内容加载校验；V0 三剧本（first-minute / first-accident / first-year）通过后再加：长跑四账、基准回归、旧档金样迁移、契约测试、混沌/故障注入。测试以“`01` MUST → 测试映射 + 未覆盖清单为零”验收，不以测试文件数或总数验收（反例：`10-project-porcupine` 17 个 NUnit 文件仍有 `Parameter.ToJson` 丢键，`27-neighborly` 的 `requirements=[]` 使技能门槛全失效）。
4. **内容校验（回应 G21）**：内建 RON 用 `#[serde(deny_unknown_fields)]` + 引用完整性 + 枚举处理器覆盖 + 图标存在性 + 未读字段报告 + 配置键↔调用点双向核对，失败即停并指出 ID/来源；外部 Mod 允许声明 `schema_version` 走迁移，宽松补默认但必须告警、禁用该 Mod，不半加载。依据：`14-space-station-14:Content.YAMLLinter/Program.cs:81-92` 与 `.github/workflows/build-test-debug.yml:53-61`、`18-cataclysm-dda:src/flexbuffer_json.cpp:249-262`（`report_unvisited`）、`36-df-structures` 生成器对非法 XML 直接失败；反例：`02-gaia-maker` RON 冗余项被 serde 静默忽略、`10-project-porcupine` 原型失败仍注册、`28-cultivation-world-sim` 空函数占相位与死配置。
5. **确定性三件套**：固定 10 Hz 逻辑刻；显式 RNG 流 `hash(seed, system_id, entity_id/tick, purpose/salt)` 或入档 PRNG；`state_hash` 只覆盖影响模拟的字段且浮点先量化；双实例逐 tick 对照 + 中点存读续跑。口径为“同构建/同平台/同线程数逐字节一致，跨平台逻辑一致”。依据：`17-project-alice:tests/determinism_tests.cpp:95-119`、`13-widelands` 的 200 ms MD5 与回放、`20-powder-toy:src/simulation/SnapshotDelta.cpp:5-25` 与 `src/common/tpt-rand.cpp:10-24`；反例：`23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69`（仍 `new XoShiRo256starstar()`）、`07-keeperrl:main.cpp:354`（按 `time(nullptr)` 播种）、`12-mindustry` 以同步随机种子当确定性同步。
6. **存档权威与迁移（回应 G12/G20）**：全量分区快照为唯一权威 + 单一版本头 + `migrate_vN_to_vN+1` 纯函数链 + `world_gen_version`/`content_hash` + `.tmp`+replace+3 代备份 + 旧档金样与 8 种损坏变体；地形基础层可单独“种子+差分+指纹”压缩。宿主容器/旁路只放指针与元数据。依据：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-70` 与 `Scripts/Core/ZhuluCompatibilityReport.cs:41-44`、`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-60`、`18-cataclysm-dda` 旧档金样；反例：`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:8-10`（DefId 表下标）、`16-veloren:rtsim/src/data/mod.rs:35-40`（版本不符硬清空）、`33-zhulu` 早期 `custom_data` 权威致串档。
7. **Mod/扩展治理（回应 G09 与社区）**：自有引擎只做 RON overlay（Register→Load 继承/deferred→Patch 拓扑序→Finalize 校验→Hash）+ 受控钩子表（ID/触发点/覆盖测试）+ 启用事务（依赖图、三色 DFS、版本约束、Commit/Rollback、新下载默认禁用、失败原因 UI）；脚本 VM 按 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（§E I-01）为 **deferred**：不建 `wb_script` crate、不公开 ABI，仅保留 `wb_api` 的 `Observation/Intent/Effect` 纯类型与 H01–H19 订阅点及重访触发条件（P1 核心闭环稳定 + 数据 DSL schema v1 冻结 + ≥5 个 DSL 无法表达的真实用例 + `script-bench` 表明 0.2–0.4 ms/4 ms 预算内可验证 + 6–9 人周独立排期）；热点与权威模拟留 Rust；不做运行期卸载（首版边界写明）。依据：`31-neomodloader:api/ModFeatureManager.cs:80-90` 与 `services/InstalledMod.cs:80-84`、`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-70`、`research-multiplayer-mod-llm` 五阶段 overlay；反例：`33-zhulu` 字符串类型名补丁五守卫全空枪（`Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）、`31` publicized 无 ABI、`32-worldbox-mcp:docs/game-api-notes.md:326-336` 依赖升级致 DLL 不加载。
8. **可观测与错误处理**：禁止空 catch；结构化日志 + 限频告警 + panic hook/崩溃报告；读档/内容加载/Mod 启用失败不覆盖原状态；主线程只做游戏调用，阻塞 I/O 留池线程（`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:30-40` 的 deadline 只是排队 deadline）；反例 `08-dwarfcorp:DwarfCorp/World/WorldManager.cs:225-232`、`33-zhulu` 约 570 处空 catch、`24-alien` 静默失败。
9. **仓库与社区治理最小集**：LICENSE（代码/原创素材分开）、README（版本/构建/验证/已知限制）、CONTRIBUTING + PR 模板、分级 AI 政策（拒收整包低投入生成；允许有测试/有锚点/有人审的 AI 辅助）、CHANGELOG、兼容矩阵（标真机未验证项）、决策笔记制度（`write-notes-like-deepseek`）。依据：`14-space-station-14:README.md:35-39` 与 `CONTRIBUTING.md:1-9`、`13-widelands:README.md:169-175`、`32-worldbox-mcp` 兼容矩阵；反例：`36-df-structures`/`22-sands-of-rust`/`33-zhulu-rebuild`/`37-procgen-links` 无 LICENSE（本地核验）。
10. **里程碑门禁与停止规则**：M0 门（workspace + verify + headless + ledger）、V0 门（三剧本 + headless/app 哈希一致）、M3 规模基线门、内容门、存档门、性能门、发布门；连续两个里程碑未过 V0 或规模基线先缩范围/砍内容，不换技术栈；换栈须提交证据笔记（前作 PL-14、L-18）。

**适用边界**：适用于自有引擎、要长期迭代/可回放/可 Mod/要 AI 辅助测试的《新世界盒》主线；不适用于 1 个月内丢弃的纯探索原型（可只保留固定种子复跑与关键公式金值）与“闭源宿主 Mod 移植期”（那类项目必须采用补丁登记 + 启动回查 + 真机矩阵 + 版本锁定，且不得把反射当长期契约）。**关键机制与锚点**：见主文 `synthesis/themes/20-engineering-pitfalls-community.md` 的 C1–C14、P1–P9、48 条红宝书与 92 条锚点表。

## Alternatives considered

**备选 1：重型 CI/门禁从第一天全量上（`14-space-station-14` 模式：20+ CI、310 集成测试、YAML Linter、BenchmarkDotNet、分析器与源码生成）。**
最强论据：`14` 用这套设施支撑了数百系统、上万原型、多人预测与 1,100+ 内容系统；YAML Linter 在真实 server/client 上校验全部原型（`Content.YAMLLinter/Program.cs:81-92`），CI 在 PR 上跑单测、集成测与 lint（`.github/workflows/build-test-debug.yml:53-61`），能把“注册未接线/字段错误/预测回归”挡在合并前；`13-widelands` 的 13 条 CI + 无头回归、`17-project-alice` 的确定性矩阵也证明重设施在大规模下回报极高。否定理由：① 这些项目已有成熟内容与稳定契约，而《新世界盒》M0 时世界规则/存档/内容 schema 尚未冻结，集成测试与基准会随规则重写反复失效；② 前作 L-07/L-18 的教训是“广度先于深度”，把时间花在 CI 上会挤占 V0 垂直切片；③ 重型 CI 需要固定 runner、池化服务器与维护人力，早期投入产出比低。故采用“分层门禁”：M0 只保五件套，V0 后按门加严，最终在 Beta 前收敛到接近 `14` 的强度。

**备选 2：原型优先/先不写测试与门禁（`02-gaia-maker`、`05-stella-dei`、`19-citybound`、`29-phos`、`30-worldbox-llm` 模式）。**
最强论据：这些项目在无测试/无 CI 下仍产出了有研究价值的模拟原型：`02-gaia-maker` 的 EBM 温度/水汽/群系迟滞相变、`05-stella-dei` 的有量纲热传导与水循环、`19-citybound` 的声明式规划与 Actor 运行时、`29/30` 的 LLM 世界模拟谱系；原型期把时间用于探索规则与美术方向，确实比写测试更快看到“能不能玩”。否定理由：调研给出了实锤代价——`02-gaia-maker` 的 RON 冗余项被 serde 静默忽略、`ConstantDist` 上下界相同（`src/planet/misc.rs:118-121`）、OnceLock 误用、核爆碳缺乘数、CI 跑 `cargo test` 但 0 测试（`.github/workflows/ci.yml:20-28`）；`19-citybound` 的 `EvaluationRequester` 空实现与配方笔误、`uuid()` 用 `thread_rng`（`cb_util/src/random.rs:42-44`）；`29-phos` 枚举契约漂移使奖励恒 0、`at_war_with` 无写入入口（`backend/app/services/game_engine.py:852-856`）；`30-worldbox-llm` 无持久化/无超时/无鉴权（`server.js:288-295`）。这些缺陷在项目后期成为结构性债务；前作两轮同样因“测试数量增长快于行为正确性、旧数字继续引用”而停摆（L-11/L-12）。故只在“丢弃型探索原型”中允许，且至少保留固定种子复跑与关键公式金值；一旦进入产品线（M0 起）必须回到首选路线。

**备选 3：闭源宿主式反射/补丁与运行时脚本扩展（`31-neomodloader` + `33-zhulu-rebuild` + `34-worldbox-multiplayer` + `32-worldbox-mcp` 模式）。**
最强论据：`31` 用 Roslyn 运行时编译 + Harmony/MonoMod Detour + 特征 DAG + 事务式启用 + Workshop 治理，把 WorldBox 的 Mod 生态做成可用产品；`33` 在不可改宿主上用 Harmony 做出了 6 万行文明系统（补丁登记、快照 v5、41 套件测试）；`34` 用约 94 处 Harmony patch 实现权威主机镜像；`32` 用反射桥把闭源游戏接成 MCP 工具面；`10/11-porcupine` 用 MoonSharp Lua + Mono.CSharp 让 Mod 能写行为；`35-dfhack` 用 XML IDL + Lua + C++ 插件支撑 DF 社区。这些证明脚本/反射的扩展力是真实需求。否定理由：① 无 ABI，宿主更新即静默失效（`31-neomodloader:services/InstalledMod.cs:80-84` 不可卸载、`ModDeclare.cs:225-230` 注释与实现矛盾）；② 字符串类型名/只按方法名找签名会静默空枪（`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`，人口 3000→300）；③ 依赖升级可在加载期直接破坏插件（`32-worldbox-mcp:docs/game-api-notes.md:326-336`，0.3.0–0.3.3 DLL 根本不加载）；④ 反射/补丁代码热路径无缓存会拖慢（`33` `OfficialRatingManager` 4.8 万次/年反射导致 GC 尖峰）；⑤ 运行时 C# 编译有安全、移动端与兼容代价（`11-porcupine-fork`）。《新世界盒》是自有引擎，正确做法是把扩展点设计成公开、稳定、带版本号的 API/钩子/overlay，而不是复制闭源宿主的反射补丁路线；反射只用于“移植/工具期”。

**备选 4：种子+差分+指纹存档，不做按版本迁移（`01-ashfolk` 模式）。**
最强论据：`01-ashfolk` 用种子 + 稀疏差分 + 32 位生成指纹（`src/generation/generation-fingerprint.ts:45-60`）与 `LandChangedDialog`，存档体积小、天然支持“同种子重建”，并把“不写按版本迁移”明确写为设计选择（`docs/plan.md:685-694`）；`14-space-station-14` 地图只存与原型差异字段，`02-gaia-maker` 只存 `Planet` 读档重建，`34-worldbox-multiplayer` 用字段级 patch。否定理由：`01` 自身在 0.6.4 河流改造后旧档把编辑恢复到新河道上，只能提示不能迁移（`docs/plan.md:85-91`）；`33-zhulu-rebuild` 证明复杂 Mod 状态必须全量权威快照 + 显式迁移；`18-cataclysm-dda` 的旧档金样与 `12-mindustry` 的 revision JSON 迁移说明“迁移链”是可维护的；前作 L-06 也把“存档版本 + 显式迁移 + 指纹 + 原子写”列为硬要求。故采用“全量分区快照为权威 + 迁移链 + 指纹”，地形层可单独用种子+差分压缩，但不把“拒绝旧档”当通用治理。

**备选 5：文档/百科为权威、代码为准只在冲突时（`23-thrive` 式文档同步）。**
最强论据：`23-thrive` 的 `doc/architecture.md`、`doc/testing.md`、`doc/saving_system.md` 与代码高度同步，作者抽检引用行号都能对上；`33-zhulu` 的源码注释保存事故档案，`32` 的 `docs/game-api-notes.md` 是可用 API 手册。否定理由：`17-project-alice`（`docs/save_file_formats.md` 写 zlib 实际 Zstd、`docs/rules.md` 28 处不确定措辞）、`35-dfhack`（性能文档 256 实际 16384，`library/LuaTools.cpp:506-512`）、`26-worldengine`（宣称雨影未实现）、`04-songs-of-foss`（README 与代码不一致）、`34-worldbox-multiplayer`（net8/Mongo vs net10/SQLite）、`w03/w04/w05` 的 Outdated/Placeholder 证明文档漂移是常态。故以“代码 + 测试 + 生成文档”为唯一真源，文档头带 `last_verified_commit`，关键数字进 `evidence-ledger` 带构建戳，引用前回代码。

## Consequences

**收益**
- M0 即可用一条 `verify` 抓住“内核依赖引擎、确定性漂移、存档丢字段、内容死配置、文档/数字漂移”五类最高频事故；V0 门把“能跑”与“能玩”分开，避免重演前作 L-07/L-18。
- 确定性/存档/内容三层回归与 48 条红宝书直接对应调研中的实锤缺陷（`Parameter.ToJson` 丢键、`NeedState` 死分支、`TemperatureDiffusion` 恒真、`DefId` 表下标、`CURRENT_VERSION` 硬清空、`requirements=[]` 等），把“别人踩过的坑”变成可执行测试。
- Mod/扩展走 RON overlay + 受控钩子 + 启用事务 + 登记/回查，既保留扩展力，又避开反射/补丁的无 ABI、不可卸载、静默空枪与依赖事故；社区治理最小集（LICENSE/CONTRIBUTING/分级 AI 政策/兼容矩阵）在公开 Demo 前就位。
- 测试以契约清单驱动，避免“17 个测试文件仍核心缺陷”的自欺；基准与证据台账让性能/数字可追溯。

**代价与已知上限**
- 分层门禁仍需要维护 `wb_headless`、测试夹具、旧档金样、内容校验器与生成器；早期约 10–20 人日的工程投入（MUST-1…MUST-9），可能挤占玩法实现时间。
- 确定性口径限定“同构建/同平台/同线程数逐字节一致”，跨平台只保证逻辑一致；若后续要求跨平台逐字节一致或联机锁步，需全链路定点化/查表（D-02 的 L3 全定点，仅联机锁步/哈希失败时对热点启用）并重跑确定性矩阵。
- 内容严格校验会阻断旧 Mod/旧数据，需要 `schema_version` 迁移窗口与明确报错；外部 Mod 的“宽松 + 告警 + 禁用”仍可能让作者困惑，需要 UI/文档配合。
- 不采用反射/补丁意味着不能直接复用 WorldBox/DF 生态的现成 Mod；自研 Mod 生态需要从零建设（overlay/API/工具/文档/审核），首版只覆盖低频内容扩展。
- 社区治理政策（尤其 AI 政策）会挡掉部分贡献者；单人/小团队阶段收益有限，主要价值在公开 Demo 与 Mod 生态期。
- 基准与长跑在普通 CI 机器上噪声较大，需要固定 runner 或按同机同构建比较；夜跑/发布门耗时较长。

**触发重访的信号**
- `verify` 在 M0 阶段耗时 > 5 分钟或频繁 flaky → 拆分快/慢门，保留五件套在快车道，其余转夜跑。
- 连续两个里程碑未过 V0 或规模基线 → 先缩范围/砍内容，不换技术栈；若确需换栈，提交证据笔记（性能/美术成本/迁移代价）。
- 出现“测试全绿但体验不对” → 补官方入口三剧本与演出诚实性测试（前作 PL-18/PL-20），并把玩家反馈转为场景库用例。
- 存档迁移成本失控（每加字段改格式/旧档金样缺失）→ 冻结核心 schema，把高频变化字段移入版本化分区或稀疏层。
- Mod 生态出现需要运行期卸载/脚本行为 → 评估隔离边界（WASM 沙箱/独立进程）与热重载限制，重开“运行时脚本”备选评估，不直接在核心里加反射。
- 跨平台确定性或联机锁步成为 MUST → 启动全链路定点化/查表评估（D-02 L3 全定点；CONTRACTS-R0 C-03 硬规则⑧），并重跑 `--compare-threads`/跨平台哈希矩阵。
- 社区贡献量上升或 AI 政策引发争议 → 把“分级 AI 政策”细化到 PR 模板与自动检查（证据/测试/许可证声明），参考 `13`/`14` 的政策文本与 `32` 的兼容矩阵。
- 基准报告字段缺失或不同机器混比 → 强制 PL-17 字段校验并把软件渲染单列，必要时引入固定基准机。
