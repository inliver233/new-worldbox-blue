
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
- **适用边界**：反射/补丁是“宿主不可改”时的唯一解，但代价是版本升级即碎、无 ABI、不可卸载（`31:InstalledMod.cs:80-84`）、字符串类型名静默空枪（`33:DegenerateCityGuardPatch.cs:9-16`）；声明式数据适合内容与规则，不适合所有复杂行为（`14` 作者自嘲 YAML slop）。
- **裁决建议**：《新世界盒》是自有引擎，**不采用反射/补丁路线**；Mod 方案按 `research-multiplayer-mod-llm` 的五阶段 overlay（Register→Load→Patch→Finalize→Hash），首版 RON + 继承/变体/标签 + 受控钩子（H01–H19 订阅点）；脚本 VM 只放低频扩展（Phase 2 数据行为 DSL，Phase 3 可选 WASM+WIT+fuel），热点与权威模拟留 Rust；对外 API 稳定、带版本号，并提供“注册表 + 稳定字符串 ID + 事件枢纽”而非私有成员。`31`/`33`/`34`/`32` 的教训写入 23 章：扩展点必须可测试、可卸载或有明确隔离边界、有启动自检。

### 冲突 4（G12/G20）：存档权威——全量快照 + 迁移 vs 种子 + 差分 + 指纹 vs 宿主容器/旁路文件

- **正方 A（全量权威 + 迁移链）**：`33-zhulu-rebuild` 用 v5 分区快照 + `world_id` + 原子写 + 3 代备份 + 旧档迁移测试；`09-goblin-camp` 用魔术字 + 版本 + `BOOST_CLASS_VERSION` + 读档重连；`18-cataclysm-dda` 有旧档金样；`12-mindustry` 构建期自动生成 revision 迁移。复杂 Mod 状态与多子系统状态需要权威快照。
- **正方 B（种子 + 差分 + 指纹）**：`01-ashfolk` 用种子 + 稀疏差分 + 32 位 `generationFingerprint`（`src/generation/generation-fingerprint.ts:45-60`）与 `LandChangedDialog`，体积小；`14-space-station-14` 地图只存与原型差异字段；`02-gaia-maker` 只存 `Planet`、`Sim` 读档重建；`34-worldbox-multiplayer` 用字段级 patch。反面是 `01` 的 0.6.4 河流改造让旧档把编辑恢复到新河道上，只能提示不能迁移（`docs/plan.md:85-91`）。
- **正方 C（宿主容器/旁路）**：`35-dfhack` 在不能改存档格式时写 `save/current/dfhack-*.dat` + 负数伪 ID；`31-neomodloader` 把 Mod 数据嵌进 `BaseSystemData.custom_data_string`；`33-zhulu` 早期把 `custom_data` 当权威导致天命消失/串档，最终改为快照唯一权威、`world_id` 仅作校验。
- **适用边界**：种子+差分适合超大且可由生成器重建的地形层；全量快照适合实体、关系、事件史、Mod 状态等不可重建数据；宿主容器/旁路只适合“不能改宿主”的插件，且必须带版本与迁移。
- **裁决建议**：自研默认 **全量分区快照 + 单一版本头 + 显式迁移链 + 内容/生成指纹 + 原子写多代备份 + 旧档金样**；地形基础层可单独“种子 + 差分 + `gen_version` 指纹”压缩，指纹不符时提供“旧生成器副本”或“拒绝并保留原档”两条路，不做静默修补。宿主/外部容器只放指针与元数据，不放权威状态（`33:ZhuluSnapshot.cs:13-16` 的教训）。回应 Q29：`01-ashfolk` 的“不做按版本迁移”是特定治理选择（`docs/plan.md:685-694` 原文已核验），不能当作通用做法；回应 Q17：`30-worldbox-llm` 前后端 sanitize 漂移未回读源码复现，仍按报告证据标“中”。

### 冲突 5（G14/G16）：单线程确定性优先 vs 多线程/预算/GPU 卸载

- **正方（单线程确定性）**：`20-powder-toy` 单线程固定顺序 + RNG 入快照，换来可撤销/可回放；`17-project-alice` 单线程固定 tick + 块内并行 + 排序后串行提交；`06-rim-rs` 模拟核心单线程；`13-widelands` 逻辑线程 + 同步流 + 全局锁（但 `panel.cc:427-432` 自认锁过宽）。
- **反方（并行/预算/GPU）**：`14-space-station-14` 的每系统时间片预算 + 跨帧状态机 + 活跃集合；`12-mindustry` 后台 12ms 寻路流场预算 + 发布式完成副本；`16-veloren` 错峰 + `par_iter_mut` + `SlowJobPool`；`24-alien` 全 GPU 内核 + CUDA Graph；`02-gaia-maker` rayon 双缓冲；`23-thrive` 后台 Auto-Evo 5–20ms/步。反方同时暴露代价：`05-stella-dei` 并行写竞争、`12` 主线程读/寻路线程写、`24` 每 tick 同步读回阻塞 Graph 与不可复现随机、`23` Auto-Evo 非确定。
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
- **裁决建议**：以“代码 + 测试 + 生成文档”为唯一真源；文档头部标 `last_verified_commit` 或“基于某版本”；关键数字进 `evidence-ledger` 带构建戳；对 API/工具/字段清单用 `gen-docs --check` 防漂移（`32` 的教训）；任何人引用文档前回代码核对，报告与蓝图中凡未回读的锚点标 `[待验证]`。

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
