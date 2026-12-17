# 专题 13：数据驱动、Mod 架构与逆向 API

> 专题定位：为《新世界盒》确定“内容如何用数据声明、模组如何无侵入扩展、脚本与钩子放在哪一层、闭源宿主逆向经验如何取舍”的路线与契约边界。 | 核心相关项目：31-neomodloader、w06-modloader-wiki、32-worldbox-mcp、33-zhulu-rebuild、34-worldbox-multiplayer、35-dfhack、36-df-structures、18-cataclysm-dda、14-space-station-14、13-widelands、12-mindustry、10-project-porcupine、11-porcupine-fork、07-keeperrl、27-neighborly、03-worlds、04-songs-of-foss、06-rim-rs、09-goblin-camp、08-dwarfcorp、16-veloren、23-thrive、17-project-alice、28-cultivation-world-sim | 置信度：高（回查 24 份 REPORT/DEEP_DIVE；在 `repos/` 逐行核验 76 条源码锚点、32 条 REPORT 锚点；行为性结论未实测） | 修订（R2-04，2026-12-17；v0.2 对齐）：WASM/脚本化 mod 运行时按 I-01 裁决标 **deferred**（不建 `wb_script`、不在蓝图书范围，见 §F1、§P8）；存档段号一律引 `CONTRACTS-R0` SAVE 表行号〔R0:C-03/SAVE-17/19/20〕、不写死数字；并采纳 `SHARED_CONTEXT.md` §9 M-04（规则原子以 `wb_data::dsl::atoms` 为单一真源）与 M-05（WASM 若启用 wasmi 为确定性默认后端） | **R0 v0.3 对齐（2026-12-18，fix-r0v03-residuals）**：① 多父继承按 M-08-3 取 **last-wins**（按拓扑/声明顺序，后声明父覆盖前父；同层同字段冲突报诊断；SS14「首父优先」仅作对照、标 superseded）；② **M-08-6 命名消歧**：`PatchOp` 专指 `wb_mod` 闭集补丁操作（23 章）；20 章 `CreatureDef` 内补丁字段在 R2 改名 `overlay_ops`/`mod_ops`，不得同名混用；③ `FreqSpec` v0.3 增 `sym: &'static str` 与 `enabled: bool`（`freq.ron` `version: 3`；缺省 `true`，仅 `EVO`/`INTEGRATE` 显式 `false`）；Mod 系统经 `MOD(id)` `0x8000–0xFFFF` 在 `freq.ron` overlay 登记（未声明不得调用模拟随机，〔R0:C-02/SYS-8000、C-02/FREQ〕）；④ 脚本预算对齐〔R0:C-04/BUD-SCRIPT〕/〔R0:C-04/GATE-13〕：**当前为 0**；若 P3 重访通过按 M-05 条件预留 ≤0.4 ms（wasmi 默认/wasmtime 仅离线加速/Rhai ≤~20 次/tick），不进 13/23 主线预算；⑤ 存档段 0–22 以〔R0:C-03/SAVE-00..22、SAVE-FOOTER〕为唯一权威，`mod_data` 段 20、`mods` 段 17、`patches` 段 19 仍为对应行。 |

## 一句话结论

首版以 RON 强类型原型库为核心，配加载期强校验、显式补丁与内建钩子/命令扩展点；脚本运行时 deferred，热重载分级开放，不依赖运行时反射或字节码补丁。

## 执行摘要（≤600 字）

共识大于分歧：18/14/13/12/10/07/27/06/03/04 等均收敛到“外部数据声明内容、代码只做解释”，差别在格式与校验强度。最强实践是 18 的 `generic_factory`（统一工厂 + 延迟继承 + 未读字段审计）、14 的多父继承 + partial 覆盖 + YAML Linter、36/35 的“结构 IDL 单一事实源”、31 的“依赖图 + 事务式启用 + 资源覆盖 + 插件数据命名空间”。脚本共识是“数据定义与行为解释分离、热点不进 VM”（13/12/16）；31/32/33/34 的补丁/反射是闭源宿主无扩展点时的被迫路线。三大分歧：校验严格 vs 宽松（G21）、Mod 状态快照 vs 宿主容器（G20）、脚本载体（G09）。裁决：自研默认严格校验、存档 `mod_data` 段（带 schema 版本，〔R0:C-03/SAVE-20〕）；P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集规则 DSL（I-01 B），WASM/脚本化 mod 运行时标 deferred（不建 `wb_script`、不在蓝图书范围），不把 Lua/反射/热补丁作首选。首要行动：M0–M1 落地 `wb_data` 原型库、`wb_api` 四件套（命令/只读视图/事实流/钩子）、`wb_mod` 清单与事务式启用计划。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 31-neomodloader | 清单、依赖图、事务启用、特征 DAG、资源覆盖、热重载、Workshop | 强 | `31-neomodloader:services/ModEnablePlan.cs:5-20` | 闭源 Unity 商业游戏 Mod 宿主设施最全样本：计划-提交-回滚、两段栅栏、`[Hotfixable]` IL 热更；无法卸载、无版本约束 |
| w06-modloader-wiki | `mod.json` 依赖、配置、本地化、资源、Listener/Handler、热重载约定 | 中 | `w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16` | 一手文档仅 19 篇有正文；最有价值是“单注入点多处理器事件枢纽”与配置/资源约定 |
| 32-worldbox-mcp | 反射桥、PlayerLoop 调度、资产发现、GodPower 五委托、11 条 gotcha | 强（桥）/中（宿主） | `32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72` | 三原语 + 运行时发现 + `capabilities`；对 WorldBox 内部的逐字段笔记是“无扩展点被迫反射”的实证 |
| 33-zhulu-rebuild | 补丁登记/回查/屏蔽、分帧年度驱动、修正管道、快照 v5、配置未接线 | 强 | `33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-80` | 补丁登记 + `Harmony.GetPatchInfo` 回查 + `patch_mask.txt` 二分；字符串类型名补丁曾致 5 守卫空枪、人口 3000→300 |
| 34-worldbox-multiplayer | 写入口 Prefix 拦截、事件 + 分档差分、epoch/快照四件套、`WbmpApi` | 强 | `34-worldbox-multiplayer:src/Client/Api/WbmpApi.cs:23-41` | 不改闭源游戏做联机：约 51–94 处 Harmony 拦截 + 字段级 patch 轮转 + 30 s 对账；SDK 按 King/Follower 路由 |
| 35-dfhack | XML 结构 IDL 生成反射、协作式核心锁、VTableInterpose、轮询事件、Lua 沙箱 | 强 | `35-dfhack:library/xml/StructType.pm:72-100` | 用结构 IDL 把闭源内存变成可编程表面；轮询差分仅兜底、会误报；Lua 禁 `io.popen`/`os.execute` |
| 36-df-structures | 129 个 `df.*.xml`、`since`/`original-name`、`find(id)`、符号表、CI 尺寸 diff | 强 | `36-df-structures:StructFields.pm:667-690` | “元数据编译”单一事实源：同一份 XML 生成结构/构造/反射字段表/按 ID 查找与符号绑定 |
| 18-cataclysm-dda | `generic_factory`、`copy-from` 延迟、BFS 加载序、`mod_interactions`、未读字段审计、迁移表 | 强 | `18-cataclysm-dda:src/generic_factory.h:245-286` | 工厂 + 继承 + 延迟 + 启动校验的数据驱动教科书；模组冲突只靠后加载覆盖，来源链不完整 |
| 14-space-station-14 | YAML 多父继承、partial 覆盖、`EntitySpawnPlan`、YAMLLinter、热重载事件 | 强 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157` | 1.1 万实体原型靠多父 + `!Remove/!Clear/!Index`；热重载要求所有派生缓存订阅 `PrototypesReloadedEventArgs` |
| 13-widelands | Lua 两阶段懒加载、生产程序 DSL、Add-on `preload/postload`、`modify_unit`、Lua 协程持久化 | 强 | `13-widelands:src/logic/map_objects/description_manager.cc:74-100` | 数据定义在 Lua、行为解释在 C++ `ProductionProgram`；Add-on 两个钩子点 + `__replace_if_exists`；`sync_safe` 决定联机 |
| 12-mindustry | revision JSON 字段迁移、`@SyncField` 代码生成、DataPatch、内容哈希资产、逻辑块 VM | 强 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-80` | 字段表即版本、构建期自动写 revision；内置内容仍硬编码、`ContentType` 顺序即 ID 空间不可重排 |
| 10-project-porcupine | XML 原型 + 组件参数袋 + Lua/C# 双脚本 + Mod 目录追加 | 强（反例多） | `10-project-porcupine:Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190` | XML 覆盖 / Lua 不可覆盖 / C# 同名抛异常三种语义不一致；`Parameter.ToJson` 只写首键 |
| 11-porcupine-fork | JSON 原型 + `BuildableComponent` 反射发现 + 零 C# 家具 + 设置模板 | 中强 | `11-porcupine-fork:Assets/StreamingAssets/Data/Prototypes/Furniture.json:267-300` | 组件组合让 `oxygen_generator` 等零 C#；但无加载校验、`isInitialized` 守卫致场景往返原型不刷新 |
| 07-keeperrl | `PrettyArchive` 文本 DSL 与二进制存档同构、`inherit/append`、`KeyVerifier`、目录叠加 mod、80+ Effect | 强 | `07-keeperrl:pretty_archive.cpp:130-160` | 同一 `serialize()` 服务文本配置与二进制存档；`Def…End` 宏 + 键校验；Mod = 同名文件按目录顺序拼接 |
| 27-neighborly | Pydantic `ContentDefinition`、定义编译器 `extends/variants/tags`、插件 `load_plugin` | 中强 | `27-neighborly:src/neighborly/defs/definition_compiler.py:26-49` | 编译期展开继承/变体，加载错误附原始 JSON；数据不能定义新事件/新系统，插件是无沙箱 Python |
| 03-worlds | JSON 决策/事件 + 自研表达式 DSL 编译成表达式树？AI 与玩家共用、双栈 Mod 债务 | 中强 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/DecisionLoader.cs:64-89` | 决策 `properties/conditions/weight/effects` 加载期编译，错误带文件+条目；内置活动/知识仍硬编码 |
| 04-songs-of-foss | RAWS 注册表、加载顺序即语义、构造函数缺省即不限制、源码级数据 Mod | 中 | `04-songs-of-foss:sote/game/raws/raws.lua:5-28` | 18 张表 + `biomes_load_order` 即匹配优先级；无 Mod 包机制，新增内容直接写 Lua；热重载 F9/F12 |
| 06-rim-rs | XML Def 继承 `Inherit="False"`/列表追加、`DefDatabase`、`DefId<T>`、ThinkTree 数据挂点 | 中强 | `06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-70` | 精确复刻 RimWorld 继承语义；但 `DefId` 序列化为表下标、`serde(default)` 不是迁移、无 Mod/DLC 加载 |
| 09-goblin-camp | `.dat` 预设 7 类顺序加载、同名定义覆盖、Boost 二进制版本纪律 | 中 | `09-goblin-camp:Source/Config/Mods.cpp:135-181` | `LoadMod` 先核心后 mod、同名覆盖；存档魔术字 + 格式版本 + 类版本 + 读档重连；Mod 无法卸载、apiVersion 仅告警 |
| 08-dwarfcorp | 424 个 JSON 内容库、mod 优先覆盖、`AssetManager` 名称主键、C# 运行时编译 mod | 中 | `08-dwarfcorp:DwarfCorp/AssetManagement/AssetManager.cs:54-62` | 已启用 mod 目录在前、BaseContent 最后，同名 mod 优先；`$type` 绑定 mod 程序集，禁用该 mod 后读档类型解析退化 |
| 16-veloren | WASM component（WIT）插件、RON 资产、`Actor.seed` 确定性随机 | 中强 | `16-veloren:common/state/src/plugin/module.rs:33-41` | 插件 = `plugin.toml` + wasm32-wasip2；通过收窄的 `EcsWorld` 借出少量组件；作者称等核心 API 稳定后再上 |
| 23-thrive | JSON 注册表、`IMod` + `IModInterface` 事件委托、ECS 组件 Mod 缺口 | 中 | `23-thrive:REPORT.md:528-538` | C# DLL/PCK 两种 Mod，无脚本层无沙箱；`TODO: extend this to mod components` 是扩展新玩法硬限制 |
| 17-project-alice | DataContainer schema 生成 SoA、FIF + LLVM JIT 对照解释器、字段 tag 控制存档/校验 | 中 | `17-project-alice:REPORT.md:246-260` | 一个 schema 生成存储/序列化/校验和/并行遍历；JIT 可选且保留解释器对拍；Lua 是刻意保留的 Mod 逃生舱 |
| 28-cultivation-world-sim | CSV/config 数据表、`CustomContentRegistry` 白名单校验、无正式 Mod 加载器 | 中 | `28-cultivation-world-sim:REPORT.md:503-514` | 玩家自定义内容走严格白名单（禁 `avatar.`/`eval(`、禁 list），ID 段固定；是“可校验数据 Mod”的最小形态 |
| 12-mindustry（深挖） | `DataPatcher` 自述“awful/POC”、资产协商按哈希、内嵌地图补丁 | 中 | `12-mindustry:core/src/mindustry/mod/DataPatcher.java:31-41` | 反射字段路径补丁只适合应急；内容资产 SHA-256 按需下发可借鉴其协议不可抄其实现 |
| 15-ss14-docs（规范） | YAML 继承语义、partial 标签、时间循环、预测陷阱、Toolshed | 强（规范） | `15-ss14-docs:src/en/ss14-by-example/yaml-inheritance-guide.md:116-293` | 官方规范明确：首父优先、列表整体替换、不能删父组件；partial 未 `!Clear` 的 `parent` 可致加载卡死 |

## 共识与最佳实践

> 每条按“结论 — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件”写全。

**C1（统一原型数据库 + 延迟继承 + 最终校验）** 结论：所有内容类型共用一个“注册表 + 字符串 ID 索引 + 延迟队列 + finalize 校验”的加载器，而不是每类内容各写一套解析。
- 机制：`18-cataclysm-dda` 的 `generic_factory<T>` 持有 `vector<T> list`（`int_id` 即下标）、`unordered_map<string_id<T>, int_id<T>> map`、`abstracts`、`deferred` 与单调 `version`；`handle_inheritance` 查不到 `copy-from` 来源时把对象放进 `deferred` 并返回 false（`18-cataclysm-dda:src/generic_factory.h:245-286`），`finalize` 统一重放延迟队列、清空 abstracts 并递增版本；`DynamicDataLoader` 按 JSON `"type"` 分派（`18-cataclysm-dda:src/init.cpp:955-960` 一致性检查）。`14-space-station-14` 以 `PrototypeManager.LoadDirectory` 反序列化 `[Prototype]` 类型。`07-keeperrl` 的 `ContentFactory::readData` 按固定依赖序读取约 40 类对象并用 `KeyVerifier` 记录跨表引用（`07-keeperrl:content_factory.cpp:329-360`）。`27-neighborly` 用定义编译器递归处理 `extends` 并展开 `variants`（`27-neighborly:src/neighborly/defs/definition_compiler.py:26-49`）。
- 为什么：内容量一大，逐类型手写“先读 A 再读 B”的隐式顺序必出环依赖；延迟队列把“父定义可能后出现”变成显式重试，`finalize` 把“交叉引用校验”集中到唯一出口。
- 代价：延迟期最坏反复解析；`string_id` 的缓存版本在每次 `insert` 时整体失效，加载期最坏近似 O(n²)（`18-cataclysm-dda:REPORT.md:525-536` 的深挖记录）；模板魔法让报错难读，需强错误定位。
- 适用条件：内容类型 ≥10 或允许第三方扩展（模组/资料片）时必用；原型总数 <50 的原型验证期可简化，但 ID 与延迟语义要预留。

**C2（多父继承与 partial 覆盖语义显式化）** 结论：原型的继承合并规则必须写成规范并机器校验；下游修改上游用显式 partial/补丁，而不是“再写一份完整定义”。**自研裁决（M-08-3）**：多父继承按拓扑/声明顺序 **last-wins**（后声明父覆盖前父；同层同字段冲突报诊断）；SS14 的“首父优先”仅作对照证据（superseded）。
- 机制：`14-space-station-14` 的 `EntityPrototype` 以 `Parents` 数组实现多根继承、`Abstract` 禁止实例化、`Components` 带 `[AlwaysPushInheritance]`（`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`）；其继承语义为“首父优先、字段整体替换、列表不合并、不能删父组件”，下游用 `!Remove/!Clear/!Index/!PartialOnly` 做 partial 覆盖（`15-ss14-docs:src/en/ss14-by-example/yaml-inheritance-guide.md:116-293`）。`06-rim-rs` 的 `merge_into` 规定 `Inherit="False"` 替换同名子元素、`<li>` 追加、纯文本替换、同名节点递归合并（`06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-70`）。
- 为什么：列表“整体替换”与“追加”混用是模组合并事故的头号来源；不能删父组件意味着 partial 是唯一干净的上游修改方式，否则只能 fork 整份原型。
- 代价：继承链过长难查“字段最终来自哪”；partial 标签要学习成本，漏 `!Clear` 的 `parent` 可致加载卡死（`15-ss14-docs` 避坑）；`Inherit` 语义需自建测试矩阵。
- 适用条件：允许 Mod 继承官方或彼此内容、且游戏会持续更新基础数据时；自研首版采用“单父默认 + 多父显式顺序（**last-wins**，按拓扑/声明序；同层同字段冲突报诊断，M-08-3）+ 闭集 Patch 操作（Replace/Merge/Append/Remove/Relative/When；`PatchOp` 仅指 `wb_mod` 闭集操作，M-08-6）”。

**C3（加载期严格校验 + 未读字段审计 + 构建期门禁）** 结论：数据错误在加载期失败并给出 `(mod_id, file, path, 期望/实际)`；未知/拼错字段必须报告，不能静默忽略。
- 机制：`18-cataclysm-dda` 的 `JsonObject::report_unvisited` 用访问位图在析构时报未读成员（`18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`），并设 `check_consistency()` 总检查（`18-cataclysm-dda:src/init.cpp:955-960`）；`14-space-station-14` 的 `Content.YAMLLinter` 起真实 server/client 调 `ValidateDirectory` 校验 `/Prototypes` 与 `/EnginePrototypes`（`14-space-station-14:Content.YAMLLinter/Program.cs:81-108`）；`36-df-structures` 用 CI 做类型尺寸 PR diff；`07-keeperrl` 的 `KeyVerifier` 在解析后统一核对引用的主键存在；`27-neighborly` 用 Pydantic 校验且错误附完整 JSON（`27-neighborly:src/neighborly/libraries.py:95-117`）；`33-zhulu-rebuild` 用 41 套件加 `PatchRegistryTests`、`ModifierPipelineEquivalenceTests` 守契约。
- 为什么：数据驱动把编译期错误挪到了运行期；若不审计未读字段，拼错一个键就变成“字段声明了却不接线”（`27-neighborly` 的 JobRole 技能门槛失效即此），且极难发现。
- 代价：严格模式把“旧字段/动态字段”变成负担（需显式放行）；YAML Linter 需起真实实例、CI 成本高；未读审计要求每种读取路径都可追踪。
- 适用条件：默认严格；仅对“玩家手写 define/配置”提供宽松降级（补默认 + 告警）且禁止进入多人严格房（见 F2）。

**C4（单一 schema → 代码生成：存储/序列化/反射/校验/并行同源）** 结论：结构定义只写一处，由生成器产出数据布局、序列化、字段元数据、按 ID 查找、调试/编辑器/脚本绑定；不要手写 offset 与平行索引。
- 机制：`36-df-structures` 的 `Codegen.pl` 遍历 `df.*.xml` 经 XSLT lowering 后交给 `StructFields.pm::emit_struct_fields` 生成结构、构造、`type_identity_for<T>` 与 `struct_field_info[]`（`36-df-structures:StructFields.pm:667-690`、`codegen.pl:43-54`）；`StructType.pm::emit_find_instance` 由 `instance-vector`/`key-field` 自动生成 `find(id)` 二分（`36-df-structures:StructType.pm:43-60`）；`35-dfhack` 用同一 XML 生成 C++ 头与 Lua 元数据。`12-mindustry` 的 `EntityIO` 由字段表自动写 `revisions/<Entity>/<n>.json` 并生成 `@SyncField` 的 `_TARGET_/_LAST_` 与 `interpolate()`（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-80`）。`17-project-alice` 的 `dcon_generated.txt` 是 54 对象/78 关系的 DDL，字段 tag 直接控制存档与校验范围。
- 为什么：结构变更时“忘改一处”是数据驱动系统最常见的漂移；代码生成把同一事实源扩到存档、校验和工具链，CI 再以尺寸 diff 兜底。
- 代价：生成器本身是长期维护资产（Perl/XSLT 或宏/过程宏）；调试生成代码更难；错一个字段顺序会改变全部偏移（`36` 明确“字段顺序即布局”，并要求 version 迁移）。
- 适用条件：自研用 Rust 时不必抄 Perl/XSLT，可从 `serde` + 过程宏/`build.rs` + schema 导出开始：一个 `#[derive(Def)]` 同时产出加载校验、字段元数据、编辑器 schema 与 LLM/工具描述。

**C5（数据定义与行为执行分离；蓝图阶段不设脚本层）** 结论：内容用声明式数据写；规则用闭集动作/条件的数据 DSL 表达并在加载期编译为强类型动作，规则原子以 `wb_data::dsl::atoms` 为单一真源（`SHARED_CONTEXT.md` §9 M-04）；蓝图阶段（P0–P2）不引入脚本运行时——WASM/Rhai/Luau 等沙箱脚本为 **deferred**（I-01 裁决 C-lite/D，不建 `wb_script` crate、不公开 ABI、不在蓝图书范围；重访触发条件：P2 完成后有明确性能/安全需求实测且满足 I-01 verdict 四项条件）。
- 机制：`13-widelands` 的部落/建筑由 `register.lua` 只登记名字、`init.lua` 按需执行（`13-widelands:src/logic/map_objects/description_manager.cc:74-100`），生产程序用 `consume=/produce=/callworker=/return=` 声明并由 C++ `ProductionProgram::ActConsume::execute` 等解释（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1255`）；`12-mindustry` 的 `LogicBlock` 默认 `instructionsPerTick=1`、特权上限 40、`maxInstructionScale=5`，单步 VM 按方块计费（`12-mindustry:core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48`）；`16-veloren` 用 `wasmtime::component::bindgen!` 绑定 WIT 插件（`16-veloren:common/state/src/plugin/module.rs:33-41`）。
- 为什么：解释器在热路径上会把“每实体每 tick 回调”放大为毫秒级开销（`10-project-porcupine` 作者自警大量家具下 Lua 回调成本）；把规则解析成强类型 `Action` 向量后，可与 LLM 的“合法动作清单”同源，且天然确定。
- 代价：闭集 DSL 表达力有限，新增动作类型要改引擎；若未来重访脚本层，则有 WASM 工具链与确定性（libm 浮点、fuel 计量、状态序列化）成本、Lua 沙箱与确定性最弱的问题（`prototype/script-bench` 实测：wasmi ≈0.42 µs/调用、wasmtime ≈0.13 µs/调用、Rhai ≈16–18 µs/调用，0.4 ms 子预算下容量分别 ≈800/≈3,000/≈22–25 次/tick，见 `synthesis/blueprint/prototype-results.md` §script-bench）。
- 适用条件：P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集行为 DSL；WASM/脚本化 mod 运行时 deferred（远期可选，不在蓝图书范围；重访触发条件：P2 完成后有明确性能/安全需求实测，见 F1）。

**C6（单注入点 + 有序处理器的钩子/事件枢纽）** 结论：每个扩展点只允许引擎注入一次，Mod 通过注册处理器参与；处理器按确定顺序与预算调用，互不“抢补丁”。
- 机制：`w06-modloader-wiki` 记录 NML 用 `AbstractListener`/`AbstractHandler` 一对多，Listener 以 HarmonyTranspiler 注入“依次调用各处理器”，动机是解决多 Mod 对同一方法各自 Prefix/Postfix 的冲突与性能问题（`w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`）；`35-dfhack` 的 `Core::onStateChange` 把世界加载/卸载等状态事件按固定顺序扇出到插件/EventManager/建筑缓存/Lua；`14-space-station-14` 用定向事件总线按“组件类型 × 事件类型”缓存处理器数组（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533-570`）。
- 为什么：补丁式扩展的成本随 Mod 数 × 事件点增长，且顺序隐式；单注入点 + 排序让冲突可预测、可关闭、可测试。
- 代价：钩子点表本身成为 API 契约，新增/变更要版本化；处理器抛出异常或超预算需隔离（限频记事实）。
- 适用条件：任何允许第三方模组的引擎；首版先建少量（内容注册、刻/阶段、地形变更、事实发布、存读档）即可。

**C7（依赖图 + 事务式启用计划 + 特征 DAG + 分阶段栅栏）** 结论：模组的启用/禁用先做纯图计算形成计划，成功才提交、失败整体回滚；初始化用“全部 Init 先于全部 PostInit”的分阶段栅栏，模组内部功能块用特征 DAG 排序。
- 机制：`31-neomodloader` 的 `ModEnablePlan` 保存 `RequestedRoots/AutoEnabledNodes/PlannedEnabledNodes/LoadOrder/DesiredEnabledSnapshot`（`31-neomodloader:services/ModEnablePlan.cs:5-20`）；`buildEnablePlan` 做三色 DFS 并按 UID 排序遍历根（`31-neomodloader:services/ModDepenSolveService.cs:144-172`），`CommitEnablePlan` 落盘、`RollbackEnablePlan` 按快照回滚（`:84-109`）；`ModFeatureManager` 以 `RequiredModFeatures` 建树（`31-neomodloader:api/ModFeatureManager.cs:80-109`）；`IMod` 生命周期 `OnLoad→Awake→OnEnable→Start→Update`（`31-neomodloader:api/IMod.cs:10-13`）。`w06` 的 `mod.json` 用 `Dependencies` 硬依赖阻断加载、`OptionalDependencies` 生成编译宏做条件编译（`w06-modloader-wiki:Mod进阶教程6-模组依赖.md:5-11,47-55`）。
- 为什么：可预先校验环/缺失/互斥、可回滚、可确定性排序；初始化阶段用依赖图、运行阶段用事件/钩子——`31` 自己的结论正是“不要把运行期也塞进补丁推断”。
- 代价：无法表达运行期才发现的动态依赖；依赖只有 UID 无版本范围（`31` 的 `ParseVersion` 全仓无调用者、`targetGameBuild` 未校验），自研必须补 semver 范围；`31` 无法卸载已加载 mod，禁用仅下次启动生效（`31-neomodloader:services/InstalledMod.cs:76-85`）。
- 适用条件：模组数 >5 或允许模组相互依赖时；自研的“停用/卸载”也做成计划（下次启动生效），运行期只做 SafeFields 级重载。

**C8（资源覆盖 VFS + 统一 `load(path)` 入口）** 结论：模组不改游戏包也能覆盖/追加资源，但资源必须经唯一加载入口进入，且覆盖优先级明确、可记录来源。
- 机制：`31-neomodloader` 的 `ResourcesPatch` 用 Harmony 前缀补 `Resources.LoadAll` 等统一入口（`31-neomodloader:utils/ResourcesPatch.cs:157-180`），`ResourceTree` 管路径覆盖；`10-project-porcupine` 的 `LoadTextFile` 先基础目录再逐个 Mod 同名文件（`10-project-porcupine:Assets/Scripts/Models/InputOutput/ModsManager.cs:204-221`）；`08-dwarfcorp` 的 `DirectorySearchList` 是“启用 mod（逆序）+ BaseContent 最后”，同名由 mod 优先（`08-dwarfcorp:DwarfCorp/AssetManagement/AssetManager.cs:54-62`）；`09-goblin-camp` 同 tag 定义后加载重置覆盖；`13-widelands` 用 `__skip_if_exists`/`__replace_if_exists` 显式声明覆盖策略。
- 为什么：不走统一入口就必然到处打补丁（WorldBox 的 `Resources.Load`/预制体路径硬编码即反例）；优先级与“同名=整份替换”若不显式，Mod 只改一个字段会被迫复制整份文件（`11-porcupine-fork` 实录）。
- 代价：整份替换对“只微调”不友好；热替换时实例若直引原型会读到旧对象；覆盖来源需可查询，否则排错困难。
- 适用条件：所有可热替换的资源/内容；自研“完整定义优先 + 显式 Patch 合并”双轨，而非只靠覆盖。

**C9（配置 schema/state 合并、默认值即 schema、延迟提交与原子写）** 结论：默认配置只当 schema，玩家配置只存值；类型变化宽松转换、越界夹取；界面关闭统一触发回调并原子保存。
- 机制：`31-neomodloader` 的 `ModConfig.MergeWith` 抽 `ExtractSchema(default)` 与 `ExtractState(this)` 后 `ComposeConfig` 逐项归一化/宽松转换/回退默认（`31-neomodloader:api/ModConfig.cs:423-440`；`REPORT.md:411-433`），保存走 `.tmp` + `File.Replace`；`w06` 的 `default_config.json` 被解析为 `Dictionary<string, List<ModConfigItem>>`，新增项自动并入玩家长期数据、窗口关闭后统一应用；`11-porcupine-fork` 用 `SettingsTemplate.json` + `SettingsKeyHolder` 强类型包装。
- 为什么：模组升级后配置结构变了，旧玩家文件不能直接读；schema/state 分离让“加字段用默认值、删字段忽略、改类型可转换”，升级不破坏旧配置。
- 代价：三方真相（代码默认值、默认 JSON、文档）容易漂移——`33-zhulu-rebuild` 的 `SplitEventsEnabled` 注释/代码/`default_config.json` 三方不一致、`PolicyManager` “JSON 存在即 return” 曾压制内置定义并清空礼治字段；`w06` 的 Callback 静态性文档自相矛盾。
- 适用条件：所有面向玩家的模组配置；自研要求默认值只在一个源（从 Rust 默认值代码生成 schema），并在加载期校验配置版本。

**C10（稳定 ID 与内容哈希；实例只存 ID、不存原型引用）** 结论：实体/存档引用内容用命名空间化稳定字符串 ID 或内容哈希；任何实例、UI、缓存只保存 `AssetId`，热替换靠 ID 重新查表。
- 机制：`w06` 明确 `Actor = data + asset`，`AssetLibrary<T>::Add` 覆写不会更新既有引用，只能改字段或手改引用（`w06-modloader-wiki:Mod进阶教程8-模组重载.md:21`）；`12-mindustry` 的 `ContentType` 顺序注释 “Do not rearrange, ever!” 作为 ID 空间，`ContentParser.locate` 支持按名字做补丁式覆盖；内容资产以 32 字节 SHA-256 哈希随地图/存档/联机按需下发（`12-mindustry:core/src/mindustry/net/NetworkIO.java:120-133`）；`18` 用 `mod_tracker::assign_src` 记录对象来源但不易查覆盖链。
- 为什么：内容会变、实例长存，直引原型在热更新后指向旧对象；数组下标 ID 跨 Mod/版本即失效（`06-rim-rs` 把 `DefId` 序列化为表下标、`09`/`08` 的经验都指向稳定名）。
- 代价：字符串比较/哈希查表有成本（可缓存成代际索引，类似 `18` 的 `string_id._cid/_version`）；ID 命名空间规则必须强制 `mod_id:local` 防冲突。
- 适用条件：存在模组/热重载/跨版本存档时必用；自研给每个资产 `AssetId = (mod_id, local_id)` 并派生 `content_hash` 进握手。

**C11（热重载分级与“派生缓存订阅失效”契约）** 结论：热重载默认只对新世界生效；允许的“安全字段”走白名单并由统一修订号失效派生缓存；数据扩展与代码扩展分离，不承诺运行期卸载代码模组。
- 机制：`14-space-station-14` 的 `PrototypeManager.ReloadPrototypes` 广播 `PrototypesReloadedEventArgs`，伤害/大气/HTN 等系统各自订阅重建缓存（`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.cs:341-350`、`REPORT.md:493`），漏订即读旧数据；`31` 的 `[Hotfixable]` 只对方法体做指纹并 `Detour` 替换，泛型/async/闭包降级且仅开发者模式，`InstalledMod.cs:82` 明言不能卸载（`31-neomodloader:utils/ModReloadUtils.cs:1070-1089`）；`03-worlds`/`04-songs-of-foss` 有 F9/F12 级代码热重载，但都伴随双栈/全局缓存问题；`11-porcupine-fork` 的 `isInitialized` 守卫让场景往返后原型不刷新。
- 为什么：热重载是双刃剑——派生缓存（AI 观察、图标、寻路、UI 文本）不失效就产生“半新半旧”世界；而代码级热替换无法安全处理类型布局与闭包状态。
- 代价：白名单字段需人工标注并测试；`ArcSwap<DataPack>` 换包要求所有读者持 `Arc`；多人下必须 `content_hash` 一致，否则拒绝或重连。
- 适用条件：数据 Mod 的 SafeFields 重载可作为 P1–P2 特性；代码热更对自研不做（`31` 那种 IL 重写是闭源宿主的最后手段）。

**C12（版本兼容四层：协议 / 宿主 API / 内容 schema / 插件存档数据）** 结论：把“游戏版本、API 版本、内容 schema 版本、模组自身存档版本”分开协商，不匹配时给可读原因并回滚。
- 机制：`31` 的 `ModCompileLoadService` 用 `deterministic: true` 编译并生成环境签名（平台+宿主版本宏）触发缓存失效，但依赖无版本范围；`w06` 只有 `version` 展示；`35-dfhack` 加载插件时强制校验 `plugin_name/plugin_version/plugin_abi_version/plugin_self/plugin_init/plugin_globals`，ABI 不一致直接拒绝（`35-dfhack:library/PluginManager.cpp:283-300`）；`12-mindustry` 用 revision 表做字段级存档迁移；`13-widelands` 的 `AddOnInfo` 带 `requirements/min_wl_version/max_wl_version/sync_safe/verified/quality`（`13-widelands:src/logic/addons.h:110-125`）。
- 为什么：只有一个 `version` 字段时，无法区分“游戏改了所以我旧模组行为变了”与“我的数据格式需要迁移”；四层分开后每层有独立失败语义与迁移职责。
- 代价：清单字段更多，作者要写对；迁移链需要测试与旧档金样；多人严格模式必须拒绝任何不匹配。
- 适用条件：自研 `mod.ron` 从第一天带 `api_version`（SemVer 范围）、`data_schema`、`save_schema`、`game_version`，并定义四层不匹配的后果（见算法章表）。

**C13（Mod 数据进入快照分区并命名空间化，未知保留、写经钩子）** 结论：模组复杂状态写进自有存档的独立 `mod_data` 段，`ModId → {schema_version, state}`；未知模组命名空间原样保留；禁止把宿主 `custom_data` 当权威源。
- 机制：`31` 的 `SerializedCustomData{ModId,DataVersion,Data}` 存进 `BaseSystemData.custom_data_string`，`TryGet` 解析回对象（`31-neomodloader:general/game/extensions/DataExtension.cs:18-40`），但其版本字段不参与模组版本升级；`33-zhulu-rebuild` 的旧版用宿主 `custom_data` 致天命消失/串档，最终改为快照 v5 + 25 分区 + `world_id` 双写 `MapStats.custom_data` 仅作校验，原子写 `.tmp`+`File.Replace`、3 代备份（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:89-110`）；`35` 旁路 `dfhack-*.dat` 无版本字段；`08` 用 `TypeNameHandling.Auto` 把模组类型写进存档，禁用该模组后读档类型解析退化。
- 为什么：宿主容器（custom_data、旁路文件、运行时类型名）读档时序不可靠、无迁移、跨存档易污染；分段快照可独立校验、可回退、可存档迁移。
- 代价：段内数据的向前兼容要模组自己写；未知命名空间保留会增加少量体积；`mod_data` 写坏只应丢该模组而非整档（分区隔离）。
- 适用条件：任何模组持有模拟状态的引擎；自研在存档段表中固定预留 `mod_data` 段（〔R0:C-03/SAVE-20〕；不直接混入 `world_hash`、全部进入 `file_hash`，仅登记为“影响模拟”的键经注册槽进哈希）。

**C14（逆向工程：结构 IDL 单一事实源 + 版本标注 + 符号表 + CI 尺寸 diff；显式事件优先于轮询差分）** 结论：需要对接闭源/遗留二进制时，用带语义标注的 XML/IDL 生成结构、反射字段表、按 ID 查找与 Lua 元数据；版本差异用 `since`/`original-name` 与按版本/渠道/OS 的符号表；事件优先从模拟侧显式派发，轮询差分仅兜底。
- 机制：`36-df-structures` 的 129 个 `df.*.xml`（65,398 行）承载 1,139 struct/960 class/672 enum/551 bitfield，`original-name` 17,784 处、`since` 787 处；`find(id)` 由 `instance-vector`/`key-field` 生成二分（`36-df-structures:StructType.pm:43-60`），`symbols.xml` 按版本/渠道/OS 匹配 EXE 时间戳或 MD5；`35-dfhack` 游标事件 `EventManager` 用高水位 ID + 快照差分 + `freq` 节流推导 15 类事件（`35-dfhack:library/modules/EventManager.cpp:557-562` 的工作完成判定检查 `completion_timer` 与动作计时器），并有 `reportStr.find("severed part")` 未与 `npos` 比较的疑似恒真缺陷。
- 为什么：字段顺序即布局、手写 offset 必漂移；同一份 IDL 同时喂给 C++ 布局、Lua 元表、调试/编辑器与工具链，修改一处即可全链更新；而无回调宿主的轮询事件是启发式，天生误报。
- 代价：IDL 与生成器维护成本高（XSLT/Perl 难读）；字段顺序变更迫使所有偏移重算、需 `write_file/read_file(loadversion)` 迁移；轮询事件要处理快照清理与任务数收缩。
- 适用条件：只在必须兼容闭源二进制或迁移遗留数据时使用（如未来导入社区内容）；自研主路径用显式 `Fact` 事件流，不依赖轮询（见 C15）。

**C15（内建扩展面：命令 + 只读视图 + 事实流 + 能力自省，而非反射/补丁）** 结论：从 M0 就把外部/模组/LLM/网络都视为不同 `Issuer` 的“命令”，提供只读 `WorldView` 与结构化 `Fact` 事件流；对外暴露 `capabilities` 自省与固定三原语，避免固定工具面随内容增长。
- 机制：`32-worldbox-mcp` 的工具面固定 29 个（3 原语 `invoke_power`/`spawn`/`paint_tile` + 4 个 `list_*` + `capabilities`），内容由运行时反射 `AssetManager` 的 `AssetLibrary<T>` 发现并过滤 `$`/`_` 模板（`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72`）；`InvokePowerCommand` 按 5 种委托选择路径并注入笔刷半径（`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:157-185`）；`34` 的 `WbmpApi` 只暴露 `IsAuthority/IsKing/IsFollower/ApplyingRemote` 与命名通道，单机也返回 `IsAuthority=true`（`34-worldbox-multiplayer:src/Client/Api/WbmpApi.cs:23-41`）；`34` 的 Follower 用逐写入口 Prefix 拦截（`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702`）说明“只关 AI 不够”。
- 为什么：反射/补丁驱动的根因是宿主没有稳定扩展点；NML 的 283 文件/31 MB 与 MCP 的 11 条 gotcha（`HttpListener` 静默不绑定、`GetMethod(name,flags)` 遇重载抛异常、`MonoMod.Backports` 致发布 DLL 无法加载）都是代价。
- 代价：需要提前定义稳定 API 契约与版本化；`WorldView` 要分页/裁剪防止全量拷贝；只读视图与命令出箱的类型设计增加样板。
- 适用条件：所有自研引擎；闭源宿主逆向路线（见 F5 对照表）只作“若必须寄生”的参考，不作自研架构。

**C16（Mod 生态治理：新下载默认禁用、串行队列、信任分级、版本范围约束）** 结论：下载治理是加载器的一部分：新下载保存为禁用并首次安全确认、下载队列主线程串行带超时与失败退订、发布者分级（人工验证/未验证）并显式披露 AI 内容；依赖须带版本范围。
- 机制：`31` 的 `ModDownloadService.Install` 对新电脑上的 mod 一律 `setModDisabled(uid, true)`（`31-neomodloader:services/ModDownloadService.cs:204-226`）；`WorkshopCatalog` 一次会话最多拉 `MaxPages=40` 页后在本地过滤排序（`31-neomodloader:services/WorkshopCatalog.cs:27-48`、`ModListingQuery.cs:3-30`）；下载队列串行 subscribe/poll/install、90 s/15 s 超时、失败退订；上传按 Discord Modder role/GitHub 组织判 `Unverified Mod`（`w06`）；`13` 用 `sync_safe` 决定联机/回放安全，非 `sync_safe` 的 Add-on 启用时 `set_write_replay(false)`。
- 为什么：把“下载即执行”换成“下载→显式确认→启用”是唯一可接受的安全基线；未验证模组 + 任意代码 = 任意代码执行（`31` 甚至会下载并自动提权解压 BepInEx，`10/11/08` 的运行时 C# 编译也无沙箱）。
- 代价：串行队列慢但可控；信任分级需要发布者身份体系；AI 披露需要正则更新描述/缩略图徽章/商店标签闭环，维护面大。
- 适用条件：有公开模组分发时才需要（P3）；首版本地模组目录也必须“默认不启用 + 显式确认 + 加载失败回滚”。

## 分歧、冲突与裁决建议

> 逐条回应 `CONFLICT_PRESCAN.md` 中分给本专题的议题（G09、G20、G21，以及 C18/C28/C29 与 Q22/Q25/Q26/Q27 相关点），并补充 3 组新冲突。每条给出双方最强论据、适用边界、裁决与核验状态。

### F1（对应 G09）数据/Mod 载体：声明式数据 + 编译校验 vs 运行时脚本/反射

- **正方 A（声明式数据 + 加载期编译/校验）**：`14-space-station-14` 用 YAML 多父继承 + partial 覆盖支撑 11,537 个实体原型并由 `Content.YAMLLinter` 起真实实例全量校验（`14-space-station-14:Content.YAMLLinter/Program.cs:81-108`）；`18` 用 `generic_factory` 统一加载 + `copy-from` 延迟 + 未读字段审计；`12-mindustry` 的 revision JSON 让字段表即版本，构建期自动写迁移；`36` 的 XML IDL 一份定义生成 C++/Lua 反射；`13-widelands` 让内容用 Lua 描述、生产程序解析为 C++ `Action` 执行，热点不进 VM（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1255`）。
- **反方 B（运行时脚本/反射）**：`13` 的 Add-on 用 `preload.lua`/`postload.lua` 与 `modify_unit` 在加载期改任意描述（`13-widelands:src/scripting/lua_root.cc:942-960`），无需改引擎；`10-project-porcupine`/`11-porcupine-fork` 用 MoonSharp Lua + Mono.CSharp 运行时编译做到家具事件与热脚本；`12-mindustry` 用 Rhino JS 沙箱 + `LExecutor` 单步 VM 给玩家可编程逻辑；`31-neomodloader` 用 Roslyn 运行时编译 + Harmony + 公共化程序集 + `Resources.Load` 重定向，在闭源 WorldBox 上几乎做出完整扩展面；`32`/`34` 纯反射/补丁驱动闭源宿主。
- **中间派**：`07-keeperrl` 用同一 `serialize()` 服务文本配置与二进制存档（`07-keeperrl:pretty_archive.cpp:130-160`），配置即结构体、零漂移；`17-project-alice` 用 DataContainer schema + FIF 中间语言 + 可选 LLVM JIT，并保留解释器对拍；`31` 自身结论是“初始化用依赖图、运行期用一等事件，不要靠补丁猜”。
- **适用边界**：数据 Mod（纯内容、可哈希）与行为脚本（任意逻辑）必须分层；闭源宿主只能走反射/补丁，但那是移植期手段，不应成为自研架构；Lua 适合低频/启动期描述，不适合逐实体逐刻回调；WASM 适合需任意逻辑且要求沙箱/确定性的场景，但要以核心 API 稳定为前提。**蓝图阶段（P0–P2）不设脚本层**：按 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`，C-lite（可选沙箱脚本 `wb_script`）与 D（编程竞技场）均为 deferred（不建 crate、不公开 ABI、不承诺兼容）。
- **裁决建议**：① 数据 Mod = 强类型 RON 原型 + 显式 Patch，不含代码、可完整校验与哈希（**M-08-6**：`PatchOp` 专指 `wb_mod` 闭集补丁操作 Replace/Merge/Append/Prepend/Remove/Relative/When；20 章 `CreatureDef` 内补丁字段在 R2 改名 `overlay_ops`/`mod_ops`，不与此同名）；② 行为 = 闭集 `ActionSpec` 规则 DSL（加载期编译为强类型 `Action` 向量；与 I-01 采纳的 B 方案一致：数据 DSL + Mod 数据 overlay + 类型/文档级端口预留；规则原子以 `wb_data::dsl::atoms` 为单一真源，M-04），覆盖建筑配方、神力回应、事件链、外交条件等 80% 需求；③ 脚本 = **deferred（远期可选，不在蓝图书范围）**：蓝图阶段不建 `wb_script` crate、不公开 ABI、不引入 WASM 脚本运行时，仅在 `wb_api` 预留 `AgentFacts/Observation/Intent/Effect` 纯类型与 H01–H19 订阅端口；重访触发条件 = P2 完成后有明确性能/安全需求实测，且全部满足 I-01 verdict 四项条件（核心玩法闭环 P1 稳定、数据 DSL schema v1 冻结；内容/Mod 作者出现 DSL 无法表达的 ≥5 个具体用例；`prototype/script-bench` 显示脚本调用可控制在 0.2–0.4 ms/4 ms 预算内且确定性/回放可验证；具备 6–9 人周独立排期）。若重访，须遵守 C-04 五条硬约束（脚本只扩展四类——考虑项/条件纯函数、权重/效用曲线、Effect/任务完成回调、自定义工作/事件/节点元数据；不进每 tick 核心循环；不改世界/不持实体引用；只读快照 + 派生 RNG + 限时沙箱 + 错误降级；VM 选型蓝图阶段只做离线评估）。WASM 方案（WIT host imports、fuel、内存上限、禁 WASI fs/net/env）仅作为 deferred 设计草案保留在 §P8；`synthesis/blueprint/prototype-results.md` §script-bench 已给 wasmi/wasmtime/Rhai 的单机实测（约 0.42/0.13/16–18 µs 每调用），但跨平台逐位一致与 host import 成本仍 `[待验证]`。不把 Lua 作为首选；④ 自研禁止运行时代码补丁/私有成员反射；**⑤ 分频/系统注册（R0 v0.3）**：`FreqSpec` 增 `sym: &'static str` 与 `enabled: bool`（`freq.ron` `version: 3`；缺省 `true`，仅 `EVO`/`INTEGRATE` 显式 `false`）；Mod 系统由加载器按 `(topo_layer, mod_id)` 分配 `SystemId` `0x8000..=0xFFFF`（核心占 `0x0001..=0x7FFF`，Mod 不得占用）并在 `freq.ron` overlay 登记，未声明不得调用模拟随机（〔R0:C-02/SYS-8000、C-02/FREQ〕）；`BUD-SCRIPT` 当前＝0，若 P3 重访通过按 M-05 条件预留 ≤0.4 ms（〔R0:C-04/BUD-SCRIPT、GATE-13〕）。**核验**：五家锚点均已在 `repos/` 或 REPORT 回查；S14 “API 不承诺稳定”仅在 REPORT §9.4 引述，未独立核对 `[Obsolete]` 清单；I-01 verdict 与 `prototype-results.md` §script-bench 已读。**修订（R2-04）**：本条原“脚本 = P3 可选 WASM”按主进程审校裁决改为 deferred（远期可选，不在蓝图书范围）；**修订（R0 v0.3）**：多父继承 last-wins（M-08-3）、`PatchOp` 消歧（M-08-6）、`FreqSpec` `sym`/`enabled`（§2.3/`SYS-8000`）、`BUD-SCRIPT`/`GATE-13` 措辞。

### F2（对应 G21）数据校验哲学：严格门禁 + 未读字段审计 vs 宽松默认 + 容错

- **正方 A（严格）**：`14` 的 YAML Linter 起真实 server/client 校验全部原型并接入 CI；`18` 启动期 `report_unvisited` 报未读字段、`check_consistency` 汇总检查（`18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`、`src/init.cpp:955-960`）；`36` CI 做类型尺寸 PR diff；`07` 的 `KeyVerifier` 校验跨表键；`27` 用 Pydantic 校验且错误附原始 JSON（`27-neighborly:src/neighborly/libraries.py:95-117`）；`33` 41 套测试含 `PatchRegistryTests`/`ModifierPipelineEquivalenceTests`/`SchemaV5Tests`；`25-fantasy-map-generator` 245 个 Vitest 文件 + 自动版本分诊。
- **反方 B（宽松）**：`02-gaia-maker` 的 RON 对 `SimParams` 无对应字段的冗余项被 serde 静默忽略且 CI 跑 `cargo test` 但源码 0 测试；`10-project-porcupine` 的 `PrototypeMap.LoadPrototype` 捕获异常后仍 `Set(prototype)`（`10-project-porcupine:Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190`），失败原型仍注册；`06-rim-rs` 用 `#[serde(default)]` 兜底却没有迁移代码；`w01-gleba-itch` 的 define 世界定义对旧版缺失字段以默认值补全并容错。
- **适用边界**：自研/官方内容与 CI 必须严格；面向玩家手写的小型 define（存档分享、地图脚本）可宽松补默认，但必须给 warning 且不得进入联机严格房；任何“宽松”都必须可观测（错误计数/告警通道），不能以 `catch(Exception){}` 吞掉。
- **裁决建议**：默认严格启动失败，列 `(mod_id, file, path, 期望/实际)`；提供 `--mods.lax` 降级为警告；未读字段审计做成默认开启（RON 侧用 `#[serde(deny_unknown_fields)]` 或自定义访问位图报告）；校验清单合并 02 §7 的 `wb_data::validate()`（ID 唯一/继承环/引用可达/范围单位/科技 DAG 无环/关系对称/未读字段/schema 版本）。**核验**：严格方锚点已回查；`02` 静默忽略只在 SUMMARY 与 `sim.rs:97` 等 REPORT 锚点出现，未在 `repos/02-gaia-maker` 逐行复核（本次未读该仓）。

### F3（对应 G20）存档中的 Mod 状态：自有快照分区 vs 宿主 custom_data / 旁路文件

- **正方 A（自有快照为权威）**：`33-zhulu-rebuild` 明确“快照文件为唯一权威源，零 custom_data 依赖”，全量快照 v5 + 25 分区 + `world_id` 双写 `MapStats.custom_data` 校验防串档 + 原子写/3 代备份（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:89-110`）；`12-mindustry` 用 `SaveVersion.addCustomChunk(name, chunk, writeNet)` 让 Mod 向 `.msav` 加自定义块、长度校验、未知块 `skipChunk`；`03-worlds` 用 `Synchronize/FinalizeLoad` 契约让瞬态事件读档重建；`31` 的 `SerializedCustomData` 至少带 `ModId` 与 `DataVersion`（`31-neomodloader:general/game/extensions/DataExtension.cs:18-40`）。
- **反方 B（宿主容器/旁路/只读）**：`31` 把 Mod 数据直接塞进宿主 `BaseSystemData.custom_data_string`，简单省事；`35-dfhack` 不改原生存档，旁路写 `save/current/dfhack-*.dat` JSON 并用负数伪 ID 扩展（`35-dfhack:library/modules/Persistence.cpp:202` 起）；`08-dwarfcorp` 用 `TypeNameHandling.Auto` 让 mod 自定义类型随存档序列化；`27-neighborly` 只导出不读档。
- **适用边界**：不能改存档格式时旁路文件是唯一选择，但必须自带 schema 版本与迁移；宿主 `custom_data` 只适合“少量指针/元数据”（如 `world_id`），读档时序与覆盖语义不可靠（`33` 曾因此天命消失/串档）；存档中含模组类型名时，禁用该模组即读档退化（`08`）。
- **裁决建议**：自研在存档段表中固定 **`mod_data` 段**，对齐 `CONTRACTS-R0` v0.3 现行 SAVE 表〔R0:C-03/SAVE-20〕（段 0–22；段号以 R0 `C-03/SAVE-*` 表行为准，不写死数字）：`BTreeMap<ModId, ModData{schema_version: u32, state: BTreeMap<String, Vec<u8>>}>`，未知命名空间原样保留、写只经 `save.before/load.after` 钩子；按 R0 表约束④ `mod_data` 不直接混入 `world_hash`、全部进入 `file_hash`（整档校验），仅登记为“影响模拟”的键经注册槽进哈希、展示类不进；Mod pin/拓扑序/SystemId 分配表归 `mods` 行〔R0:C-03/SAVE-17〕、补丁来源与摘要归 `patches` 行〔R0:C-03/SAVE-19〕；借用 `33` 的原子写/多代备份、`12` 的自定义块与长度校验；`ModData` 自带 `migrate` 钩子，缺失字段记假定。**核验**：`33`/`31` 源码锚点已回读；`35` 旁路文件无版本字段、`12` `addCustomChunk` 细节来自 REPORT（`12-mindustry:REPORT.md:465`），未在 `repos/` 找到 `LExecutor.java`（路径不存在，见覆盖缺口）。

### F4（新增）热重载与卸载：IL/代码热更 vs 数据热重载 vs 不承诺卸载

- **正方 A（尽量热）**：`31` 的 `[Hotfixable]` 方法级 IL 热重载用 Mono.Cecil 对方法体做指纹、重发射 `DynamicMethod` 并解析回旧运行期成员保持静态状态，最后 `Detour` 替换（`31-neomodloader:utils/ModReloadUtils.cs:1070-1089`）；`03-worlds` 与 `04-songs-of-foss` 在运行时按 F9/F12 热换模块/脚本；`19-citybound` 的 YAML 规则树热重载后广播全客户端重生成建筑几何；`13` 持久化 Lua 全局环境与协程，重构后仍可读档。
- **反方 B（保守/不卸载）**：`31` 自己承认无法卸载已加载 mod，禁用只能下次启动生效（`31-neomodloader:services/InstalledMod.cs:76-85`），且泛型/async/迭代器/闭包类热修降级或必须重启；`14` 要求所有派生缓存订阅 `PrototypesReloadedEventArgs`，漏订即读旧数据（`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.cs:341-350`、`REPORT.md:493`）；`13` 的 `modify_unit` 修改描述后不重算依赖缓存；`10-project-porcupine`/`11-porcupine-fork` 的原型 `isInitialized` 守卫让场景往返后原型不刷新、`AssetLibrary<T>::Add` 覆写不更新既有实例引用（`w06`）。
- **适用边界**：数据内容（字段值/调参/图标/文本）热重载风险可控；改变字段布局、增删定义、脚本字节码变化、替换代码逻辑都应要求重启或新世界；多人房间必须所有端 `content_hash` 一致，不允许“半新半旧”。
- **裁决建议**：三档：`Off` / `NewWorldOnly`（默认）/ `SafeFields`（显式 `#[hot]` 白名单）；实现用 `ArcSwap<DataPack>` + `DataRevision += 1` 失效所有派生缓存 + `Fact::DataHotReloaded{hash}`；不承诺运行期卸载/替换代码模组；回放中热重载视为外部输入或禁用。**核验**：`31` 的 `InstalledMod.cs:80-84` 已回读；`14` 热重载广播已回读 `PrototypeManager.cs:341-350`；`03`/`04` 热重载来自 SUMMARY/REPORT，未逐行读。

### F5（新增）扩展方式：补丁/钩子（Harmony 等）vs 内建扩展点

- **正方 A（补丁/钩子）**：`31` 以 283 文件、约 31 MB 的加载器 + publicized 程序集 + Harmony + Roslyn 让闭源 WorldBox 获得清单、依赖、资源覆盖、UI、本地化、配置、Workshop 全套能力；`34` 约 51–94 处 Harmony patch 覆盖生成/生育/移动/战斗/地形/建筑/王国/城市/文化/宗教/家庭/军队/法律/天气/时代/日志/弹道；`33` 用 36 项补丁登记 + 启动 `Harmony.GetPatchInfo` 回查 + `patch_mask.txt` 二分；`32` 用纯反射 + `PlayerLoop` 注入实现 29 工具的 AI 控制面。
- **反方 B（内建）**：`31` 自评“给插件提供版本化公开 API 与稳定 ABI；publicized 私有成员只适合不可改宿主的移植期，不能作为长期契约”；`33` 用字符串类型名 `HarmonyPatch("Docks",...)` 在 NML 动态程序集下解析到 0Harmony，五个守卫全部空枪，船坞/扩区 NRE 炸断 `CityManager.update`，作者自述人口 3000→300（`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）；`32` 汇总 11 条坑（`HttpListener` 静默不绑定、`GetMethod(name,flags)` 遇重载抛 `AmbiguousMatchException`、`System.ValueTuple` 不可靠、依赖升级导致发布 DLL 根本无法加载，`32-worldbox-mcp:REPORT.md:622-636`）；`14` 用拓扑排序在启动期对顺序冲突抛错而非依赖“碰巧顺序”（`14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:243-255`）；`w06` 的动机原话也是为了消除多 Mod 各自 Prefix/Postfix 的冲突。
- **适用边界**：闭源且无官方 API 的宿主只能靠补丁/反射；一旦可以自研/改源码，扩展点应做成一等公民。补丁对“观察/临时桥接”有效，对“写入语义/规则重写”不可靠（顺序、静态字段、旧程序集引用都会坏）。
- **裁决建议**：自研从 M0 内建 `wb_api`：命令与来源（`Issuer::Mod`）、只读 `WorldView`、结构化 `Fact`、`HookDispatch` 注册表、`AssetRegistry` + `capabilities`、写入口单一 setter；明确禁止私有字段访问、运行时字节码补丁、跨线程直接调用 `World`、无界反射桥、模拟线程阻塞 I/O。WorldBox 四条注入路线对比如下表。

| 维度 | 31 NML | 32 MCP | 33 逐鹿 | 34 MP |
|---|---|---|---|---|
| 注入方式 | 加载器 + Harmony + Roslyn + 公共化程序集 + Mono.Cecil 热更 | BepInEx 插件 + Unity `PlayerLoop` 调度 + 纯反射 | NML 编译 mod + Harmony 补丁（登记表）+ 年事件 | NML 编译 mod + Harmony 写入口 Prefix + 事件/差分 |
| 是否改宿主程序集 | 是（publicized、热更 IL） | 否 | 否 | 否 |
| 扩展面 | 资产库/资源/本地化/UI/配置 | 29 工具命令面（读写/动作/控制/发现） | 玩法系统 + 快照 v5 | 网络镜像 + 写入口拦截 |
| 时间策略 | 生命周期事件 | 命令即时；调用方轮询 | 年边界 O(1) 入队 + 自建 Update 泵 4 ms/8 国 | 事件 + 100 ms/500 ms/1 s/4 s/30 s 轮询 |
| 一致性/事务 | `ModEnablePlan` Commit/Rollback | 并发闸 + 排队 deadline | 快照原子写 + 3 代备份 | 快照标记 + 缓冲重放 + epoch + 30 s 基线 |
| 主要代价 | 无事件目录、不能卸载、热更受限 | 11 条 gotcha、重载只能靠 `typeof` 精确签名 | 字符串补丁静默失败、配置文件未接线 | 文档漂移、只关 AI 不够须逐写入口拦截 |

**核验**：四仓库对照表来自 `32` 深挖手册 §3.5（`reports/32-worldbox-mcp/DEEP_DIVE_worldbox_internals_handbook.md:523-533` 已读）并与 31/32/33/34 源码锚点交叉；`34` 的 Harmony 数量在 SUMMARY 写“约 94 处”、手册写“约 51 处写入口”，以“约 51–94 处（口径不同）”标注，不影响结论。

### F6（新增）逆向方法论：元数据驱动 IDL codegen vs 手工反编译笔记 / 运行时反射

- **正方 A（结构 IDL）**：`36` 的 129 个 XML、65,398 行把 14k 枚举项、2.6k 位标志、2.5k 引用语义形式化；字段顺序即布局、普通字段禁止手写 offset（`36-df-structures:Common.pm:70-77` 据 REPORT）、`StructFields.pm` 同时生成结构与 `struct_field_info[]`、`StructType.pm` 生成 `find(id)` 二分、`symbols.xml` 按 v0.53.17/v0.50.01 各渠道/OS 分表、CI 做类型尺寸 diff；`35` 用同一 XML 生成 C++ 头与 Lua 元数据，并用 `VTableInterpose` 优先级链拦截虚表、`CoreWakeup` 协作式暂停让外部工具批量进入（`35-dfhack:library/Core.cpp:1662-1664`）。
- **正方 B（手工笔记/反射）**：`32` 的 `docs/game-api-notes.md` 361 行第三方反编译笔记在 0.51.2 上实测出 `MapBox.instance`、`WorldTile{main_type,top_type,Height,x,y,_units}`、Kingdom/City 字段、GodPower 五委托、笔刷半径 1–50 等关键事实，成本远低于维护 IDL；`32` 的 `AssetCatalog` 运行时发现资产即可覆盖约 20 tiles/322 actors/339 powers。
- **适用边界**：IDL 是“要长期跨版本维护、被多个工具共用”的资产；手写笔记是“探针/版本快照”，必须标版本/置信度/回码验证；纯反射桥对“读/调用现有方法”足够，对“写入与内部规则”不可见（`32` 明列模拟 tick、AI、世界生成、经济、文化、战斗规则不可见）。
- **裁决建议**：自研不逆向自身；若未来导入社区内容或兼容某闭源格式，按 36 方法论：IDL 单一事实源 + `since`/`original-name`/`ref-target` 语义标注 + 版本化符号表 + CI 尺寸/摘要 diff；**轮询差分事件只作兜底**（`35` 的 `EventManager` 工作完成判定依赖 `completion_timer` 与工人动作计时器双来源，且存在 `reportStr.find("severed part")` 未比 `npos` 的疑似恒真），核心玩法事件必须由模拟侧显式 `Fact` 派发；文档与代码冲突以代码为准（`35` 文档写 `LUA_MASKCOUNT, 256`，代码实际 `16384`，`35-dfhack:library/LuaTools.cpp:507-509`）。**核验**：`36` 生成器锚点与 `35` 的 `LuaTools.cpp:509`、`Core.cpp:1663`、`VTableInterpose.cpp:418` 均已回读；`35` 的 `EventManager.cpp:1306` 恒真疑点与 `36` 的 `unit_health_flags` 高位垃圾/某事件 `season` 枚举尺寸（Q25）来自 REPORT，未逐行复核。

## 算法与数据结构速查

> 下述伪代码可直接转为 `wb_data`/`wb_mod` 的实现骨架；参数区间与代价标注来自锚点项目常量或 `[设计]` 推断。

### P1 原型加载管线（阶段 0–5，参考 18/14/31 的综合）

```text
fn load_content(base_dir, mods_enabled /* 已按拓扑序 */, lax: bool) -> Result<DataPack, Vec<LoadError>>:
    # stage 0 Register：只登记 id/类型/源路径，不解析交叉引用
    for src in [base_dir] + mods_enabled:
        for file in walk_bfs(src):                     # 18: BFS，同层字典序；根先于子目录
            doc = parse(file)                          # RON；错误带 file:line:col
            for def in doc.defs:
                key = (def.kind, def.id)               # id 形如 "mod_id:local" 或 "base:local"
                if key in registry: error(DuplicateId, key, registry[key].src, file)
                registry[key] = Def{src, file, raw_attrs, abstract: def.abstract}

    # stage 1 Load：解析 inherit；未知基进 deferred（最多 N 轮）
    deferred = queue(registry where raw has inherit && parent not resolved)
    for round in 0..MAX_DEFER_ROUNDS:                  # 18: load_deferred 以“整轮无进展”判环
        progressed = false
        for item in deferred.copy():
            match resolve_parents(item, registry):
                Ok(parents) => { item.resolved = merge_inherit(item, parents); deferred.remove(item); progressed = true }
                Err(Cycle)  => return error(InheritCycle, item.chain)       # 06/27: DFS 带环检测
                Err(Missing) => continue                                     # 留待下一轮
        if !progressed: for item in deferred: error(CircularOrMissing, item.id); break

    # stage 2 Patch：按 mod 拓扑序（Kahn，同层按 mod_id 字典序）应用 patches/*.ron
    for mod in topo_sorted(mods_enabled):
        for patch in sort_by_path(mod.patches):
            apply_patch(registry, patch, provenance_log)   # 见 P4 与覆盖语义表

    # stage 3 Interactions：最后应用对“他人内容”的交互补丁（18 的 mod_interactions 思想）
    for mod in topo_sorted(mods_enabled):
        for patch in sort_by_path(mod.interactions): apply_patch(registry, patch, provenance_log)

    # stage 4 Finalize：校验 + 未读字段审计
    errors += validate(registry)   # 见 C3 清单：ID 唯一/继承环/引用可达/范围单位/DAG 无环/对称/未读字段/schema 版本
    if !lax && errors.non_empty(): return Err(errors)

    # stage 5 Hash/Publish：按稳定键排序求和
    data_hash = hash_files(sorted_by((mod_id, rel_path, blake3(bytes))))   # 见 P6
    return Ok(DataPack::freeze(registry, data_hash))                        # 不可变 Arc
```

- 复杂度：登记 O(文件数 + 定义数)；继承解析最坏 O(轮数 × 延迟数)，`MAX_DEFER_ROUNDS` 建议 ≥8 或“无进展即停”；补丁 O(补丁数 × 字段数)；哈希 O(总字节)。`18` 的 `string_id` 缓存版本在每次 `insert` 递增使加载期最坏 O(n²)（`18-cataclysm-dda:REPORT.md:529`），自研应把 `find` 缓存放到 `freeze` 之后再建。

### P2 依赖求解与事务式启用计划（参考 31 `ModDepenSolveService`）

```text
fn build_enable_plan(graph, roots: Set<ModId>) -> ModEnablePlan:
    snapshot = { n.mod_id: n.desired_enabled for n in graph.nodes }     # 31: DesiredEnabledSnapshot
    plan = Plan{requested: roots, auto: {}, enabled: {}, load_order: [], snapshot}
    color = {}                                                          # 0=白 1=灰 2=黑
    fn visit(node):
        if color[node] == 1: plan.fail(Cycle, node); return false
        if color[node] == 2: plan.enabled.add(node); return true
        color[node] = 1
        if node.incompatible_with.any(|m| m in plan.enabled): plan.fail(Conflict, node); return false
        for dep in node.dependencies_sorted_by_uid:                     # 31: OrderBy(uid) 保证确定性
            if !visit(graph[dep]): return false
            if dep !in plan.requested: plan.auto.add(dep)
        color[node] = 2; plan.enabled.add(node); plan.load_order.push(node); return true
    for r in roots.sorted(): if !visit(graph[r]): return plan          # 有任一失败 → plan.HasFailure
    plan.load_order = topological_layers(plan.enabled)                  # Kahn 分层；同层按 UID
    return plan

fn try_enable(roots) -> Result<(), Reason>:
    plan = build_enable_plan(roots)
    if plan.has_failure: return Err(plan.failure_reason)               # 计划阶段不写盘（31）
    for node in plan.load_order:                                       # 阶段化：全部 Init 先于全部 PostInit
        compile(node) or load(node) or { rollback(plan); return Err(...) }
    commit(plan)                                                       # 写 enabled 标记；失败按 snapshot 回滚
```

- 关键不变量：`DesiredEnabledSnapshot` 必须在任何修改前抓取；`Rollback` 按快照逐项写回 `DesiredEnabled = snapshot[uid]`（`31-neomodloader:services/ModDepenSolveService.cs:98-109`）。`31` 只按 UID 匹配依赖、`ParseVersion` 无调用者（`REPORT.md:440-444`），自研把 `depends` 改为 `{id, range}` 并在 `build_enable_plan` 的 `visit` 中校验 SemVer 范围。
- 复杂度：节点数 V、边数 E，O(V+E)；排序 O(V log V)。

### P3 钩子分发循环（单注入点 + 排序 + 预算 + 异常隔离）

```text
struct HookDispatch { hooks: Map<HookId, Vec<Handler>> /* 启动/加载期 freeze() 后不可变 */ }
struct Handler { mod_id: ModId, rank: (u8,u8,u16), handler_id: u32, budget: Fuel, fn: Fn(&WorldView, &mut CommandOutbox) }

fn emit(hook: HookId, world: &World, tick: Tick) {
    let Some(list) = hooks.get(hook) else { return };
    let view = WorldView::new(world);                 // 只读、分页、按稳定 ID 排序；从不给 &mut
    for h in list {                                   // 已按 (phase_rank, priority, mod_load_rank, handler_id) 排序
        let mut fuel = Fuel::new(h.budget);           // 默认 2 ms 等效（脚本层 deferred；重访时用 WASM fuel）
        let mut outbox = CommandOutbox::new();
        match catch_unwind(AssertUnwindSafe(|| (h.fn)(&view, tick, &mut outbox, &mut fuel))) {
            Ok(Continue) => world.defer_commands(outbox.take()),        // 写意图经裁决，不直接改 World
            Ok(SkipRest) => break,
            Ok(Error) | Err(_) => world.push_fact(Fact::ModFault{mod_id: h.mod_id, hook, ..}),  // 每 Mod 每 tick 限 1 条
        }
        if fuel.exhausted() { world.push_fact(Fact::ModBudgetExceeded{..}); break; }
    }
}
```

- 顺序键设计：`phase_rank` 对应八阶段（串行阶段才允许可写出箱；Perception/Planning 等并行阶段只派发只读钩子）；`handler_id` 由加载器按注册顺序分配并随 Mod 哈希固定。注册在加载期完成，热重载时重建整张 `HookDispatch` 后以 `ArcSwap` 替换，避免运行时锁。

### P4 补丁操作语义与相对修正公式

| 操作 | 语义 | 示例（RON 伪代码） | 备注 |
|---|---|---|---|
| `inherit` | 复制基原型字段；多父按声明/拓扑序 **last-wins**（后声明父覆盖前父；同层同字段冲突报诊断，M-08-3；SS14 为首父优先仅作对照） | `Species(id:"snow_wolf", inherit:["base:wolf","archetype:warrior"])` | 解析失败进 deferred；环检测；`abstract: true` 不可实例化 |
| `Replace` | 整字段替换（含数组整体替换） | `Patch(target:"species:wolf", op:Replace, path:"diet", value:[...])` | 默认禁止跨类型（整数→数组报错） |
| `Merge` | 结构字段递归合并（同名字段后者胜） | `Patch(..., op:Merge, fields:{moves:{walk:1.6}})` | 字段必须已存在于目标 schema |
| `Append`/`Prepend` | 数组尾/头追加（按 `id` 或全等去重） | `Patch(..., op:Append, path:"diet", value:[Prey("boar")])` | 避免“JSON merge 误把列表翻倍”（34 的 PatchSettings 陷阱） |
| `Remove` | 删除数组元素 / 清空字段 | `Patch(..., op:Remove, path:"relations", match:{kind:"FearIfArmed"})` | 删除不存在项 warning 不报错 |
| `Relative` | 数值相对修改，固定顺序 `(base + Σadd) × Πmul` | `Patch(..., op:Relative, fields:{moves:{walk:(mul:1.2)}})` | 与 `33` 的 `ModifierPipeline` 同构；缺省 `Mult` 必须为 1（`33` 曾因 `default(Agg).Mult==0` 整通道恒 0） |
| `When` | 条件补丁（仅当某 Mod 存在/标签成立） | `Patch(..., when: HasMod("bob.seasons"), op:Merge, ...)` | 条件在加载期求值并进 `data_hash` |

> **命名消歧（M-08-6）**：上表与 `wb_mod`/23 章的 `PatchOp` **专指**闭集补丁操作（Replace/Merge/Append/Prepend/Remove/Relative/When）；20 章 `CreatureDef` 内的补丁字段在 R2 改名 `overlay_ops`/`mod_ops`，不得与 `PatchOp` 同名混用。
- 来源追踪：每个字段记录 `final_source = (mod_id, patch_file, patch_index)`，供 UI/日志回答“这个值是谁改的”（`18` 的 `mod_tracker` 只记录对象级来源，追覆盖冲突费劲，见 `18-cataclysm-dda:REPORT.md:375-377`）。
- 数据驱动修正公式（读侧聚合）：`result = (base + Σ_k add_k) × Π_k mul_k`，按 `(channel, entity)` 预聚合为 `Agg{Add, Mult}`，写时复制快照发布（`33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:48-70`）；数值用定点/`i32` 千分比以保确定性与可回放。

### P5 结构 IDL 代码生成流水线（参考 35/36）

```text
df.*.xml (含 since / original-name / ref-target / instance-vector / key-field / vmethod)
   │  parse + XSLT lowering（两遍：结构规范化 → 生成 IR）
   ▼
lowered XML ──► StructType.pm / StructFields.pm / Enum.pm / Bitfield.pm
   ├─ 生成 C++ 头：struct/class（字段顺序=布局，编译器算对齐；普通字段禁手写 offset）
   ├─ 生成构造器：按 init-value / 默认值
   ├─ 生成反射表：struct_field_info[] + type_identity_for<T> + bitfield_item_info[]
   ├─ 生成 find(id)：若 instance-vector 有 key-field → binsearch_in_vector；否则下标
   ├─ 生成虚表包装：vmethod 序号 / 继承链
   └─ 生成 Lua 元数据（dfhack 侧）与符号绑定（symbols.xml：按版本/渠道/OS 匹配 EXE 时间戳或 MD5）
CI：schema 校验 + codegen 零错 + 类型尺寸快照 diff（新增类型也要覆盖）
```

- 关键参数：`instance-vector`/`key-field` 94/77 处（`36` 统计），`ref-target` 2,553 处、`since` 787 处、`original-name` 17,784 处；`find(id)` 用二分查找，复杂度 O(log N)（`36-df-structures:StructType.pm:43-60`）。字段容器频次：`stl-vector` 3,427、`static-array` 1,569、`compound` 1,230、`pointer` 1,198。
- 风险：`36` 多处“不是 compound，注意对齐”与“不是 union，只是复用的位段”；自研若做数据 schema 生成，位布局应集中在 schema，不把 `memcpy` 字段顺序直接当存档。

### P6 内容指纹与规则哈希

```text
file_hash(p)      = blake3(bytes(p) normalized_line_endings)          # 31: 编译 deterministic:true 亦可作规则哈希一部分
data_hash         = blake3( concat( for (mod_id, rel_path) in sorted(mods × files):
                                     mod_id || 0x00 || rel_path || 0x00 || file_hash(p) ) )
rule_hash         = blake3( data_hash || sim_version || core_constants_hash )   # 脚本层 deferred：仅重访时追加 script_module_hashes_sorted
world_hash(state) = blake3( serialize(canonical(state_fields_with_tag_world)) )   # 17: mp_checksum_excluded 标签的反向
```

- 语义：`data_hash` 变 = 新内容版本（握手/存档比较）；`rule_hash` 变 = 行为可能改变（回放必须同 rule_hash）；`06-rim-rs` 的 `defs_fingerprint` 只哈希 defName 不含字段值（`06-rim-rs:REPORT.md:561-585`），是反例——字段值改变不会触发拒绝。`31` 以 `compile_environment`（平台+宿主版本宏）失效编译缓存，是另一维度的“环境指纹”。

### P7 轮询差分事件推导（仅在无回调宿主时的兜底，参考 35 `EventManager`）

```text
# 状态：last_id[kind] 高水位；last_tick[kind]；freq[kind] 最小间隔；snap[kind] 上次快照
fn poll_events(now_tick):
    for kind in 15_kinds:
        if now_tick - last_tick[kind] < freq[kind]: continue
        last_tick[kind] = now_tick
        cur = snapshot(kind)                              # 例：jobs 由 completion_timer 与工人 unit_action 计时器双来源判定
        changed = diff(snap[kind], cur, key = id > last_id[kind] or field_changed)
        if len(cur) < len(snap[kind]): rebuild_index()    # 35: 任务数收缩时重建 seenJobs，防漏/误报
        snap[kind] = cur
        for e in changed.sorted_by(id): raise_event(kind, e)
```

- 代价：每类事件最少间隔 `freq`、启发式误报、依赖字段可观测性（`35` 的 `reportStr.find("severed part")` 未与 `npos` 比较，条件大概率恒真）。自研核心事件一律显式派发。

### P8【deferred，不在蓝图书范围】脚本契约草案（若重访时适用）：确定性随机与预算

> 蓝图阶段（P0–P2）不实现脚本 VM、不建 `wb_script` crate。以下仅为 deferred 设计草案保留；重访触发条件见 F1（P2 完成后有明确性能/安全需求实测且满足 I-01 verdict 四项条件）。`prototype/script-bench` 已实测（`synthesis/blueprint/prototype-results.md` §script-bench）：wasmi 整数模块 + `consume_fuel(true)` + `floats(false)` 每调用 ≈0.42 µs、wasmtime ≈0.13 µs、Rhai ≈16–18 µs；fuel 计量开销 +6–10%，wasmi 首调惰性翻译会额外消耗 2905 fuel（须 Eager 或预热一次）；单机同进程/跨进程输出逐位一致，跨平台逐位一致 `[待验证]`。若重访启用 WASM 运行时，按 `SHARED_CONTEXT.md` §9 M-05：**wasmi 为确定性默认后端，wasmtime 仅离线/竞技场加速，Rhai 仅点缀（≤~20 次/tick）**；**`BUD-SCRIPT` 当前为 0；若 P3 重访通过按 M-05 条件预留 ≤0.4 ms，不进 13/23 主线预算**（〔R0:C-04/BUD-SCRIPT〕、〔R0:C-04/GATE-13〕）。

```text
host imports（WIT 草案；deferred，仅重访时适用）:
  rng_stream(sys: u16, entity: u64, tick: u64, salt: u64) -> u64   # 唯一随机来源；禁墙钟/系统随机
  emit_intent(op: u16, payload: bytes)                            # 唯一写入口；Adjudicate 再校验
  view_*（只读、分页、按稳定 ID 排序）; log(level, msg)
约束：每模块每 tick fuel 默认 100_000；单实例内存上限 16 MiB；epoch_interruption 硬超时；
     禁 WASI fs/net/env；模块字节码哈希进 rule_hash；guest 输出当“意图集合”，宿主按 OrderKey 排序裁决。
Lua 若启用受限子集：禁 io/os/package/debug/loadstring；math.random 重定向到逻辑 RNG（13 的 L_math_random 做法）；
      禁 os.clock/ticks 等真实时间进入规则；pairs 顺序不保证 → 禁止依赖遍历顺序。
```

### 数据格式与脚本方案对比表（脚本方案为 deferred/调研参考，不进入蓝图实施范围；数字来自 `synthesis/blueprint/prototype-results.md` §script-bench）

| 方案 | 确定性 | 沙箱/安全 | 性能 | 热重载 | 联机/回放 | Rust 集成 | 代表先例 | 结论 |
|---|---|---|---|---|---|---|---|---|
| RON 原型 + 闭集规则 DSL | 高（无代码执行、整数参数） | 最高 | 最高（编译为强类型 `Action` 向量） | 易（重解析） | 完美 | 原生 serde | 13 生产程序、18 JSON、14 YAML、28 ActionSpec | **首版主路线** |
| WASM（WIT component） | 可保证（定点/禁 libm、fuel） | 高（白名单 host imports） | 中（wasmi ≈0.42 µs、wasmtime ≈0.13 µs/调用） | 中（重实例化，状态需导出/导入） | 好 | 好（wasmtime） | 16 Veloren | **deferred**（不在蓝图书范围；重访触发条件见 F1） |
| Lua（受限子集） | 低–中（浮点、GC、`pairs` 顺序） | 低–中（逃逸面大） | 低–中（解释执行） | 易 | 差 | 好（mlua） | 13（仅描述）、10/11 MoonSharp、31 不用 Lua | 不推荐；deferred 范畴（仅重访时评估受限子集） |
| 运行时 C# 编译 + Harmony | 不可靠（静态状态/版本） | 无（进程内全权限） | 中（JIT 后） | 仅方法体级且降级 | 差 | 不适用 | 31 NML、10/11 Mono.CSharp、08 CodeDom | **禁止用于自研** |
| 纯反射/补丁桥 | 不适用 | 无 | 反射调用慢（需缓存） | 受限 | 不适用 | 不适用 | 32 MCP、34 MP、35 DFHack（IDL 辅助） | 仅用于闭源宿主移植/观测 |

> 说明：上表“结论”列的 WASM/Lua 两行为调研证据与 deferred 设计草案，不表示蓝图实施范围；P0–P2 仅数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集规则 DSL。

### 热重载三档与版本兼容四层表

| 档 | 触发 | 允许变化 | 进行中世界 | 多人 |
|---|---|---|---|---|
| `Off` | — | — | — | — |
| `NewWorldOnly`（默认） | 手动“应用”或重启 | 任意内容（新增/删除/改字段） | 环境记录 `data_hash`，不一致提示“仅新世界生效” | 只影响新房间 |
| `SafeFields`（可选） | 显式 `#[hot]` 白名单字段 | 名称/描述/图标/音效/纯调参（不改规则拓扑） | `ArcSwap<DataPack>` 原子换包 + `DataRevision += 1` 失效派生缓存 + `Fact::DataHotReloaded` | 广播新 `content_hash`，不一致端刷新或踢出 |

| 层 | 清单字段 | 协商时机 | 不匹配后果 |
|---|---|---|---|
| 协议版本 | `proto`（`wb_net`） | Hello/Welcome | 拒绝连接并告知双方版本 |
| 宿主 API | `api_version`（SemVer 范围） | Mod 加载 | 拒绝加载或降级禁用，给出可读原因（35 ABI 校验思想） |
| 内容 schema | `data_schema` | 加载期迁移链 `migrate_vN_to_vN+1` | 可迁移则迁移，否则拒绝；产物另存 |
| Mod 存档数据 | `save_schema`（每 Mod） | 读档 | 调 Mod 的 `migrate` 钩子；缺失字段记假定；未知命名空间保留 |
| 游戏版本 | `game_version` | 加载 | 警告（`--allow-mismatch`）；多人严格模式拒绝 |

## 选型决策树 / 决策矩阵

**决策树（模组作者想加东西时该走哪条路）**

```text
想新增/修改什么？
├─ 只是数值/文本/图标/配方/物种/建筑/事件文案
│    └─► 纯数据 Mod：content/*.ron + patches/*.ron（Replace/Merge/Append/Remove/Relative/When）
│         └─ 需要改官方已有定义？→ 优先 Patch；需要删元素/清列表？→ Remove/RemoveList（partial）
├─ 需要“条件 → 效果”组合（好感度够才结盟、着火才产烟、某科技解锁某事件）
│    └─► 闭集规则 DSL：rules/*.ron 的 when/do（ActionSpec 枚举，加载期编译为强类型 Action 向量）
│         └─ 缺某个动作类型？→ 提需求到引擎内建动作表（与 LLM 合法动作清单同源）
├─ 需要任意逻辑（自定义寻路启发式、复杂 GUI 面板、迭代算法）
│    └─► 蓝图阶段不支持脚本：先提需求到引擎内建动作/条件表（闭集 ActionSpec），
│         或登记为 deferred 重访记录（不建 wb_script、不公开 ABI、不引入 WASM 运行时；
│         重访触发条件：P2 完成后有明确性能/安全需求实测）
└─ 想改的是引擎内部实现（私有字段、模拟主循环）
     └─► 自研：拒绝——改引擎或把扩展点加入 wb_api；闭源宿主：只能补丁/反射（移植期，不可长期契约）
```

**决策矩阵（按场景 × 方案；✓ 推荐 / ⚠️ 可用但有限制 / ✗ 不推荐）**

| 场景 | RON + Patch | 闭集规则 DSL | 受限 Lua（deferred） | WASM（deferred） | 运行时 C#/Harmony | 纯反射桥 |
|---|---|---|---|---|---|---|
| 小规模原型（单人、内容 <300 定义） | ✓ 必做 | ⚠️ 可后置 | ✗ | ✗ | ✗ | ✗ |
| 中等规模单机（万级定义、模组生态起步） | ✓ 主路线 | ✓ 推荐（P2） | ⏸ deferred | ⏸ deferred | ✗ | ⚠️ 仅本地调试桥 |
| 大规模 / 多人（严格一致、回放） | ✓（`data_hash` 进握手） | ✓（确定性天然） | ⏸ deferred | ⏸ deferred（若重访：模块哈希+fuel） | ✗ | ✗ |
| Web / GPU 内容工具（图鉴/编辑器/分享） | ✓（JSON 导出） | ⚠️（导出到工具侧） | ⏸ deferred | ⏸ deferred | ✗ | ✗ |
| 闭源宿主移植/兼容（WorldBox、DF 等） | ⚠️（仅数据） | ✗ | ⚠️ | ⏸ deferred | ⚠️（唯一可行但脆弱） | ✓（首选观测/控制面） |

> 注：`⏸ deferred` = 远期可选、不在蓝图书范围（重访触发条件：P2 完成后有明确性能/安全需求实测，且满足 I-01 verdict 四项条件；本表 WASM/Lua 两列为调研证据保留）。

**按维度的推荐（自研默认）**

| 维度 | 首选 | 备选 | 明确不做 |
|---|---|---|---|
| 内容格式 | RON（`serde` 一对一、枚举变体、注释、`deny_unknown_fields`） | TOML/JSON 作导出（图鉴/Web/LLM 工具） | YAML（解析歧义、无 schema 直连）；但保留“多父继承+partial”思想 |
| 继承 | 单父默认 + 多父显式顺序（**last-wins**，按拓扑/声明序；同层同字段冲突报诊断，M-08-3；列表整体替换）+ 闭集 Patch（`PatchOp`，M-08-6） | copy-from 式延迟重试 | 列表自动合并；删父组件 |
| 校验 | 加载期强校验 + 未读字段审计 + CI lint | `--mods.lax` 降级告警 | 失败仍注册、静默忽略未知字段 |
| 脚本 | 蓝图阶段无脚本：P0–P2 数据驱动（RON 覆盖 + H01–H19 钩子）+ 闭集 `ActionSpec` 规则 DSL（I-01 B） | WASM/Rhai/Luau 沙箱脚本（deferred；重访触发条件见 F1） | 运行时 C# 编译、Harmony、无界反射；蓝图阶段不建 `wb_script` crate、不公开 ABI |
| 钩子 | 单注入点 `HookDispatch` + 排序 + 预算 + 异常隔离 | 引擎内建回调（无第三方扩展需求时） | 多 Mod 抢补丁（Prefix/Postfix） |
| 热重载 | `NewWorldOnly` 默认 + `SafeFields` 白名单 | 重启生效 | 运行期卸载/替换代码模组 |
| 存档内 Mod 状态 | `mod_data` 段（ModId→schema_version+state；〔R0:C-03/SAVE-20〕；R0 v0.3 现行表段 0–22） | 旁路文件（必须带版本） | 宿主 `custom_data` 当权威；无版本旁路 |
| 版本 | 四层：`proto/api_version/data_schema/save_schema/game_version` | 环境签名触发重编 | 只有单个 `version` 展示字段 |
| 分发 | 本地目录默认禁用 + 显式启用；Workshop 串行下载 + 信任分级 | 内容哈希资产按需下发 | 下载即执行；自动提权解压 |

## 避坑清单

1. **坑：YAML/JSON 列表继承是“整体替换”不是合并，且不能删父组件。** 现象/后果：子定义漏写列表字段就清空父列表；想删一个父组件只能 fork。代表证据：`14`/`15` 规范（`yaml-inheritance-guide.md:116-293`、`partial-prototypes.md:59-316`）。规避：规范写死继承合并规则（**自研取多父 last-wins，M-08-3**，按拓扑/声明序、同层同字段冲突报诊断；SS14 原为“首父优先”仅作对照）、列表替换，用显式 `!Clear/!Remove/!Index` 或自研 `Remove/RemoveList` 补丁；测试矩阵覆盖列表字段。
2. **坑：声明了字段却不接线 / 数据文件成“设计表”无人读取。** 现象/后果：技能门槛、条件、版式配置永远不生效。代表证据：`27-neighborly` 的 `DefaultJobRoleDef.requirements=[]` 硬编码；`33` 的 `Offices.json`、`UiLayout.json`、`Traits.json.condition` 零引用；`33` 的 `PolicyManager` “JSON 存在即 return” 压制内置定义并清空礼治字段。规避：未读字段审计 + 每个字段至少一个消费点测试 + 启动期报告“未接线文件/字段”。
3. **坑：原型加载失败仍注册、未知字段静默忽略。** 现象/后果：坏定义变成空对象或默认值，运行期才炸。代表证据：`10-project-porcupine` 的 `PrototypeMap.LoadPrototype` catch 后仍 `Set`（`PrototypeMap.cs:176-190`）；`02-gaia-maker` RON 冗余项被 serde 静默忽略且 0 测试。规避：解析失败不注册；`deny_unknown_fields` + 未读字段告警；CI 跑 `--validate-mods`。
4. **坑：同名覆盖语义在三类资源上不一致。** 现象/后果：XML 后加载覆盖、Lua 基准先命中不可覆盖、C# 同名静态方法 `methods.Add` 抛异常。代表证据：`10-project-porcupine` 深挖 §5.1（`reports/10-project-porcupine/DEEP_DIVE_gas_temp_power_lua_part2.md:166-171`）；`11-porcupine-fork` 的 Mod 只认完整 JSON 文件、不能合并字段。规避：所有资源统一为“显式 Patch 合并”或“整份替换但可追踪来源”，并在文档写明。
5. **坑：实例直引原型/资产对象。** 现象/后果：热替换原型后既有实体仍指向旧对象；`AssetLibrary<T>::Add` 覆写不更新引用。代表证据：`w06` 热重载陷阱（`Mod进阶教程8-模组重载.md:21`）；`31` 的 `AssetLinker` 反射直引；`11` 的 `Quest` 状态写在原型上。规避：实例只存 `AssetId`，热替换后重新查表 + `DataRevision` 失效缓存。
6. **坑：配置/默认值/文档三方不一致。** 现象/后果：默认值按运行期读取源不同而变，开关“看起来开了实际没开”。代表证据：`33` 的 `SplitEventsEnabled` 注释/代码/`default_config.json` 三方矛盾（`ZhuluModConfig.cs:14-17`、`default_config.json`）；`w06` 的 Callback 静态性文档自相矛盾。规避：默认值单一来源（代码默认值生成 schema）；加载期断言配置与代码默认值一致。
7. **坑：把宿主 `custom_data` / 旁路文件 / 运行时 `$type` 当作 Mod 复杂状态权威。** 现象/后果：读档时序不可靠导致数据消失/串档；禁用模组后类型解析退化。代表证据：`33` 旧版天命消失/串档；`35` 旁路 `dfhack-*.dat` 无版本字段；`08` `TypeNameHandling.Auto` + `$type` 绑定 mod 程序集。规避：存档 `mod_data` 分区 + schema 版本 + 未知保留 + 迁移钩子（见 F3）。
8. **坑：Harmony 用字符串类型名/只按方法名找签名。** 现象/后果：补丁解析到错误程序集或恒 null，静默空枪，甚至每帧 NRE 炸断主循环。代表证据：`33` 的 `DegenerateCityGuardPatch.cs:9-16`（人口 3000→300）；`zhulu` 改名补丁潜伏一年；`32` 的 `GetMethod(name,flags)` 遇重载抛 `AmbiguousMatchException`。规避：`typeof` 强引用 + 精确参数签名 + 启动期 `Harmony.GetPatchInfo` 回查 + 补丁登记表/测试。
9. **坑：反射/补丁热路径不缓存。** 现象/后果：年度全量采集 4.8 万次反射/年，GC 尖峰；每次 `GetMethod` 失败。代表证据：`33` 的 `OfficialRatingManager.cs:41-46`；`32` 的 `GameRefs.cs:84-113`。规避：启动期把 `FieldInfo/MethodInfo` 缓存为委托或索引表；热路径禁止反射。
10. **坑：依赖只有 UID 无版本范围、`targetGameBuild` 不校验。** 现象/后果：宿主更新后旧模组静默失效或 ABI 崩溃；依赖冲突无法求解。代表证据：`31` 的 `ParseVersion` 全仓无调用者、`targetGameBuild` 未校验（`REPORT.md:438-444`）；`31` 连不上 `installedMods` 时 `IncompatibleWith` 注释与实现矛盾。规避：`depends:[{id, range}]` + `api_version` + 计划期校验。
11. **坑：运行时 C# 编译 + 公共化私有成员无沙箱。** 现象/后果：任意代码执行；宿主一更新私有成员改名即碎；不能卸载。代表证据：`31` 的 publicized 程序集 + Roslyn 运行时编译（`ModCompileLoadService.cs:1051-1057`）；`10/11` 的 Mono.CSharp 无沙箱；`08` 的 CodeDom 内存编译。规避：自研不做；闭源移植期也仅限开发者模式、显式信任与签名。
12. **坑：下载即执行 / 自动提权。** 现象/后果：Workshop 任意包在玩家点开前已编译/加载；`31` 自动从 GitHub 下载并 `mklink` 需 `runas` 提权解压 BepInEx。代表证据：`31` 的 `WorkshopDownloadQueue`、`ModDownloadService` 仅对新下载做禁用（`ModDownloadService.cs:222-224`），安装器会解压并链接。规避：新下载保存禁用 + 首次安全确认 + 白名单签名/信任分级 + 联机房间 `mod_policy`。
13. **坑：热重载后派生缓存未失效。** 现象/后果：AI 观察、图标/文本、寻路、UI 仍读旧数据；`modify_unit` 后依赖缓存不重算。代表证据：`14` 要求每个系统订阅 `PrototypesReloadedEventArgs`（`PrototypeManager.cs:341-350`）；`13` `modify_unit` 不重算依赖；`11` 的 `PrototypeManager.isInitialized` 守卫致场景往返不刷新。规避：`DataRevision` 集中失效 + `Fact::DataHotReloaded` + 加载期强制登记缓存所有者。
14. **坑：脚本用墙钟/真实时间/未重定向的随机进入规则。** 现象/后果：暂停/加速/联机不一致；气闸冷却不随游戏时间缩放；随机不可复现。代表证据：`10/11` 的 `RoomBehavior.lua` 用 `os.clock()` 存冷却（`DEEP_DIVE_gas_temp_power_lua_part2.md:216-218`）；`13` 的 `ticks()` 返回真实毫秒并被注释提醒“会破坏同步”；`04` 运行期用未种子化 `love.math.random`、存档不含 RNG 状态。规避（脚本层已 deferred，若重访适用）：脚本只允许逻辑时间 `tick` 与 `rng_stream`；Lua 重定向 `math.random` 到逻辑 RNG；CI 静态扫描禁用 API。
15. **坑：把“运行时数据补丁（反射字段路径）”当主扩展机制。** 现象/后果：路径写错静默无效、补丁顺序依赖、无法验证。代表证据：`12-mindustry` 的 `DataPatcher` 自述“The current implementation is awful. Consider it a proof of concept.”（`DataPatcher.java:31-41`）；`33` 的竖线串逐字段拼装被 v5 分区取代。规避：CLI/加载期校验的显式 Patch 操作（P4），字段不存在即报错。
16. **坑：手写 offset / 假 compound / 位段跨语义复用 / 字段顺序直接 `memcpy` 进存档。** 现象/后果：结构调整即全部偏移错位；存档不兼容。代表证据：`36` 多处“not a compound, beware of alignment”，`unit_health_flags` 高位含垃圾、某事件 `season` 枚举尺寸不符（Q25）。规避：字段顺序由 schema 生成、位域集中定义、存档走显式版本化读写而非裸 `memcpy`。
17. **坑：文档/注释与实现漂移，引用前不回码。** 现象/后果：按文档写 Mod 或调参必错。代表证据：`35` 文档 `LUA_MASKCOUNT,256` 实为 16384（`LuaTools.cpp:507-509`）；`32` 的 `GetTileCommand` 描述含 `kingdom_id/city_id` 但未返回、`docs/architecture.md` 写 `HttpListener` 实为 `TcpListener`；`17` `save_file_formats.md` 写 zlib 实为 Zstd；`10/11` `Data/Mods/README.md` 仍教 XML 而代码只读 JSON。规避：文档标版本/审计状态；关键契约由测试锁定或从代码生成文档。
18. **坑：Mod 状态散落宿主实体字段 / 全局静态单例 / 字符串键。** 现象/后果：多实例与单测困难；读档后状态不一致；键名重构无编译保护。代表证据：`33` 的 `KingdomDataExt` 字符串键散落、`GetStr/GetLong` 失败静默回默认；`31` 大量静态状态；`30/28` 的静态全局对象修改。规避：强类型 POCO 分区 + 显式 `World` 上下文注入 + 键常量集中。
19. **坑：一次性把“热重载/卸载/多人同房”做满。** 现象/后果：资源/插件生命周期问题拖垮主线；`31` 不可卸载、`14` 版本 API 不承诺稳定、`34` 晋升自愈复杂度高。规避：先 `NewWorldOnly` + 重启生效，再逐步加 `SafeFields`；卸载只做“下次启动”。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 技术栈已锁定 Rust 内核 + Bevy 视图 + 数据驱动内容。下列工作量为 `[设计估算]`，以“1 名熟悉 Rust 的开发者日”为单位；风险指返工/兼容风险。

### Must（M0–M1 必须落地，不做就会在 3 个月内重构）

| 编号 | 动作 | 技术方案 | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| M1 | **`wb_data` 原型库与阶段 0–5 加载管线** | `wb_data` crate：`DefId = (mod_id, local_id)`；RON 主格式 + `deny_unknown_fields`；阶段 Register→Load（deferred 环检测）→Patch（拓扑序）→Interactions→Finalize（校验+未读字段报告）→Hash；错误带 `file:line:col` 与 `mod_id/path` | `18:src/generic_factory.h:245-286`、`14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`、`27:src/neighborly/defs/definition_compiler.py:26-49` | 5–8 人日；风险：继承语义/补丁顺序定义不清会反复改 |
| M2 | **继承与补丁语义规范 + 测试矩阵** | 单父默认、多父显式顺序（**last-wins**，按拓扑/声明序；同层同字段冲突报诊断，M-08-3）、列表整体替换、`abstract` 不可实例化；闭集 `PatchOp`：Replace/Merge/Append/Prepend/Remove/Relative/When（`PatchOp` 仅指 `wb_mod` 闭集操作，M-08-6；20 章 `CreatureDef` 补丁字段改名 `overlay_ops`/`mod_ops`）；每个字段记最终来源 | `15:src/en/ss14-by-example/yaml-inheritance-guide.md:116-293`、`06:crates/rimworld_defs/src/inherit.rs:39-70` | 3–5 人日；风险：规范与实现漂移，需规范即测试 |
| M3 | **稳定 ID 与内容哈希契约** | 实例/存档/UI/缓存只存 `AssetId`；`content_hash = blake3(sorted(mod_id,path,bytes))`、`rule_hash` 含模拟版本/核心常量（脚本层 deferred，重访时再加模块字节码哈希）；数据修订 `DataRevision` 失效派生缓存 | `12:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-80`、`12:core/src/mindustry/net/NetworkIO.java:120-133`、`w06:Mod进阶教程8-模组重载.md:21` | 2–3 人日；风险：哈希粒度漏字段（06 指纹反例） |
| M4 | **`wb_api` 四件套：命令/只读视图/事实流/能力自省** | `Command{seq, tick, issuer, kind}` + `WorldView`（只读、分页、按稳定 ID 排序）+ `Fact{id,tick,kind,subjects,place,source,caused_by}` + `capabilities`；Mod/LLM/网络均为不同 `Issuer` | `32:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72`、`34:src/Client/Api/WbmpApi.cs:23-41`、`13:src/logic/map_objects/tribes/production_program.cc:1231-1255` | 4–6 人日；风险：`WorldView` 暴露过多→性能/耦合 |
| M5 | **`wb_mod` 清单、依赖求解与事务式启用计划** | `mod.ron` 含 `id/version/api_version/data_schema/save_schema/game_version/depends[{id,range}]/optional_depends/load_after`；三色 DFS + Kahn 分层 + Commit/Rollback；全部 Init 先于全部 PostInit；`NewWorldOnly` 热重载默认 | `31:services/ModEnablePlan.cs:5-20`、`31:services/ModDepenSolveService.cs:84-109,144-172`、`31:api/IMod.cs:10-13`、`w06:Mod进阶教程6-模组依赖.md:5-11` | 4–6 人日；风险：版本范围求解别过度设计（先按区间校验） |
| M6 | **`mod_data` 存档段 + 未知保留**（对齐 `CONTRACTS-R0` v0.3 现行 SAVE 表〔R0:C-03/SAVE-20〕，段 0–22，段号以行号为准） | `BTreeMap<ModId, ModData{schema_version: u32, state: BTreeMap<String, Vec<u8>>}>`；未知命名空间原样保留；写只经 `save.before/load.after`；`mod_data` 独立版本、不进 `wb_save` 主迁移链；不直接混入 `world_hash`、全部进 `file_hash`，仅登记为“影响模拟”的键经注册槽进哈希；原子写 + 多代备份 | `33:Scripts/Persistence/ZhuluSaveCore.cs:89-110`、`31:general/game/extensions/DataExtension.cs:18-40` | 3–4 人日；风险：与专题 12 的段表/校验和协作 |
| M7 | **校验门禁与 CI** | `wb_headless --validate-mods`；lint 表（ID 唯一/继承环/引用可达/范围单位/DAG 无环/关系对称/未读字段/schema 版本/Locale 缺键）；关键测试：MOD-T01/T02/T03/T05/T07/T08/T09/T10/T11/T12/T16（见蓝图 23 章） | `14:Content.YAMLLinter/Program.cs:81-108`、`18:src/flexbuffer_json.cpp:249-288`、`36:StructFields.pm:667-690` | 3–5 人日；风险：CI 时间膨胀，按 PR/夜跑分级 |

### Should（P1–P2，显著提升可维护性与生态）

| 编号 | 动作 | 技术方案 | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| S1 | **闭集规则 DSL（ActionSpec）** | `rules/*.ron` 的 `when/do`，加载期解析为强类型 `Action` 向量；条件为表达式树（整数/枚举比较、标签、计数）；与 LLM 合法动作清单同源 | `13:production_program.cc:1231-1255`、`03:DecisionLoader.cs:64-89`、`07:pretty_archive.cpp:130-160` | 6–10 人日；风险：DSL 表达力膨胀成第二语言 |
| S2 | **`HookDispatch` 钩子注册表** | 枚举 `HookId`（内容注册/刻开始/阶段边界/命令/地形变更/实体生灭/事实发布/存读档/能力查询等）；排序 `(phase_rank, priority, mod_load_rank, handler_id)`；fuel 预算、panic 隔离、注册冻结；v0 只建 10–12 个点 | `w06:Mod进阶教程2-监听与处理.md:3-16`、`14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533-570`、`35:library/Core.cpp:1662-1664` | 5–8 人日；风险：钩子点表成为永久 API，宁少勿滥 |
| S3 | **热重载三档 + 修订号失效** | `Off/NewWorldOnly/SafeFields`；`ArcSwap<DataPack>` + `DataRevision`；`Fact::DataHotReloaded`；多人握手 `content_hash`；回放中禁用热重载 | `14:RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.cs:341-350`、`19-citybound` YAML 热重载广播（REPORT） | 4–6 人日；风险：缓存所有者登记不全会“半新半旧” |
| S4 | **资源覆盖 VFS + 配置 schema/state 合并** | 资源统一 `load(path)`（base→依赖→mod 优先级，记录来源）；本地化扁平键 + 缺键告警；配置默认值即 schema、类型宽松转换、越界夹取、窗口关闭批量提交、`.tmp`+原子替换 | `31:utils/ResourcesPatch.cs:157-180`、`31:api/ModConfig.cs:423-440`、`10:ModsManager.cs:204-221`、`08:AssetManager.cs:54-62` | 4–6 人日；风险：默认值多源漂移（用代码生成 schema） |
| S5 | **调试/工具面（有界、debug 构建）** | 固定三原语（`apply_power/spawn/paint_tile`）+ `list_*` + `capabilities`；主线程帧边界调度（队列、每帧上限、deadline 只做排队检查）；阻塞 I/O 离帧；路径规范化 + stat-before-open + 大小上限 + 撕裂读检测 | `32:Threading/MainThreadDispatcher.cs:94-116`、`32:Commands/Action/InvokePowerCommand.cs:157-185`、`32:REPORT.md:622-636` | 5–8 人日；风险：安全边界（仅 loopback、token、并发槽） |
| S6 | **schema→代码生成（轻量起步）** | 过程宏 `#[derive(Def)]` 生成 `serde`、校验、字段元数据（`DefSchema`）、编辑器/LLM 工具 JSON Schema；可选 `build.rs` 导出 `content.schema.json`；借鉴 36 的 `since/original-name` 做迁移注释 | `36:StructFields.pm:667-690`、`36:StructType.pm:43-60`、`17:REPORT.md:179-215`、`12:EntityIO.java:47-80` | 4–8 人日；风险：宏维护成本；先覆盖 2–3 类核心 Def 再推广 |

### Nice（P3+，有余力再做；其中脚本项为 deferred，不进入蓝图实施范围）

| 编号 | 动作 | 技术方案 | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| N1 | **【deferred】WASM 脚本沙箱（远期可选，不在蓝图书范围；不建 `wb_script` crate、不公开 ABI）** | 重访设计草案：WIT component，host imports 仅整定点/只读分页/rng_stream/emit_intent/log；fuel 默认 100k/tick、内存 16 MiB、禁 WASI fs/net/env；模块哈希进 `rule_hash`；状态导出/导入进 `mod_data`。`prototype/script-bench` 已实测 wasmi ≈0.42 µs、wasmtime ≈0.13 µs、Rhai ≈16–18 µs/调用（`synthesis/blueprint/prototype-results.md` §script-bench）；wasmi 首调惰性翻译额外 2905 fuel 须预热 | `16:common/state/src/plugin/module.rs:33-41`、`35:library/PluginManager.cpp:283-300`、`35:library/LuaTools.cpp:1934-1945`、`synthesis/blueprint/prototype-results.md` §script-bench | **deferred**：不在蓝图实施范围；重访触发条件 = P2 完成后有明确性能/安全需求实测且满足 I-01 verdict 四项条件；若重访 10–15 人日，风险：确定性/浮点/状态序列化 |
| N2 | **【deferred 参考】受限 Lua 子集（不推荐；仅重访时评估）** | 只用于本地展示/低频；禁 `io/os/package/debug/loadstring`；`math.random` 重定向逻辑 RNG；禁 `os.clock/ticks`；指令预算；联机默认禁用 | `13:src/scripting/lua_root.cc:942-960`、`10/11` MoonSharp 反例（`DEEP_DIVE_gas_temp_power_lua_part2.md:166-171`） | deferred：不在蓝图实施范围；若重访 8–12 人日；风险：沙箱逃逸与确定性破口 |
| N3 | **Mod 浏览器 / 工坊治理** | 目录分页拉取（上限页）、本地过滤排序、主线程串行下载队列（超时/失败退订/取消）、新下载默认禁用 + 首次安全确认、信任分级（Verified/Unverified）、AI 内容披露 | `31:services/ModDownloadService.cs:204-226`、`31:services/WorkshopCatalog.cs:27-48`、`w06:Mod上传教程引` | 8–12 人日；风险：平台依赖/审核治理，非核心玩法 |
| N4 | **内容/资产按哈希分发** | 资产哈希列表 → 客户端 `has(hash)` → 请求缺失 → 增量流；本地缓存按哈希命名、去重、容量上限与淘汰 | `12:core/src/mindustry/net/NetworkIO.java:120-133`、`12:REPORT.md:494-505` | 5–8 人日；风险：淘汰策略与版权/审核 |
| N5 | **逆向/迁移工具链（仅观测或导入社区内容时）** | 若需兼容某闭源/遗留格式：IDL（JSON Schema + `since`/`original-name`/`ref-target`）→ 生成读取/校验/反射元数据；版本化符号表；CI 尺寸/摘要 diff；轮询差分只作兜底 | `36:StructFields.pm:667-690`、`36:codegen.pl:43-54`、`35:library/modules/EventManager.cpp:557-562` | 视范围；风险：长期维护成本高，不进主路径 |

## 证据锚点汇总

> 共 76 条源码锚点（A26 + B18 + C19 + D13，全部在 `repos/<id>/` 逐行回读核验：文件存在、行号在范围内且内容匹配）+ 32 条 REPORT/DEEP_DIVE 锚点（E1–E32，已分段 Read）。格式：`project_id:path:line` + 符号/要点 + 核验方式。

### A. 原型、继承与加载校验

| # | 锚点 `project_id:path:line` | 符号/要点 | 核验 |
|---|---|---|---|
| A1 | `18-cataclysm-dda:src/generic_factory.h:245-286` | `handle_inheritance`：`copy-from` 未命中进 `deferred`，`abstract` 入 abstracts | repos 回读 |
| A2 | `18-cataclysm-dda:src/flexbuffer_json.cpp:249-288` | `report_unvisited`：访问位图报告未读成员 | repos 回读 |
| A3 | `18-cataclysm-dda:src/init.cpp:955-960` | `check_consistency` 一致性检查入口 | repos 回读 |
| A4 | `18-cataclysm-dda:src/mod_manager.cpp:185-210` | `mod_dependency_map` + `tree->init` 依赖树 | repos 回读 |
| A5 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157` | `Parents` 多父、`Abstract`、`Components` `[AlwaysPushInheritance]` | repos 回读 |
| A6 | `14-space-station-14:Content.YAMLLinter/Program.cs:81-108` | `ValidateInstance` 起真实实例校验 `/Prototypes` | repos 回读 |
| A7 | `14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/PrototypeManager.cs:341-350` | `ReloadPrototypes` 重载入口 | repos 回读 |
| A8 | `13-widelands:src/logic/map_objects/description_manager.cc:74-100` | `register_directory`：`register.lua` 只登记、`init.lua` 懒加载 | repos 回读 |
| A9 | `13-widelands:src/scripting/lua_root.cc:942-960` | `modify_unit` 仅限 tribes/world add-on 的 postload.lua | repos 回读 |
| A10 | `13-widelands:src/logic/addons.h:110-125` | `AddOnInfo`：`requirements/sync_safe/min_wl_version/verified` | repos 回读 |
| A11 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-80` | revision JSON：字段表变则自动加版本并写盘 | repos 回读 |
| A12 | `12-mindustry:core/src/mindustry/net/NetworkIO.java:120-133` | `writeRequiredAssets` 以 32 字节哈希下发资产 | repos 回读 |
| A13 | `10-project-porcupine:Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190` | `LoadPrototype` 捕获异常后仍 `Set(prototype)` | repos 回读 |
| A14 | `10-project-porcupine:Assets/Scripts/Models/InputOutput/ModsManager.cs:204-221` | `LoadTextFile` 先基础目录再各 Mod 同名文件 | repos 回读 |
| A15 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255` | `ToJson` 循环内首键即 `return` | repos 回读 |
| A16 | `10-project-porcupine:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:304-325` | `FindComponentsInAssembly` 特性反射发现组件 | repos 回读 |
| A17 | `11-porcupine-fork:Assets/StreamingAssets/Data/Prototypes/Furniture.json:267-300` | `oxygen_generator` 由组件 JSON 组合、零 C# | repos 回读 |
| A18 | `11-porcupine-fork:Assets/Scripts/Models/Buildable/Components/BuildableComponent.cs:306-327` | 分叉版同款反射发现 | repos 回读 |
| A19 | `07-keeperrl:content_factory.cpp:329-360` | `readData` 用 `KeyVerifier` 按固定序读约 40 类对象 | repos 回读 |
| A20 | `07-keeperrl:pretty_archive.cpp:130-160` | `parseDefs`：`Def…End` 宏、参数、禁止嵌套/重复 | repos 回读 |
| A21 | `27-neighborly:src/neighborly/defs/definition_compiler.py:26-49` | `compile_definitions` 展开继承/变体 | repos 回读 |
| A22 | `27-neighborly:src/neighborly/libraries.py:95-117` | Pydantic 校验失败附完整 JSON | repos 回读 |
| A23 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/DecisionLoader.cs:64-89` | 决策加载失败带文件+条目索引 | repos 回读 |
| A24 | `04-songs-of-foss:sote/game/raws/raws.lua:5-28` | 固定序 `require` 各 loader 重建 `RAWS_MANAGER` | repos 回读 |
| A25 | `06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-70` | `merge_into`：`Inherit="False"` 替换、列表追加、递归合并 | repos 回读 |
| A26 | `06-rim-rs:crates/rimworld_defs/src/typed.rs:3362-3380` | `GameDefs` 类型化 Def 表 | repos 回读 |

### B. Mod 加载、配置、资源与分发

| # | 锚点 `project_id:path:line` | 符号/要点 | 核验 |
|---|---|---|---|
| B1 | `31-neomodloader:services/ModEnablePlan.cs:5-20` | `RequestedRoots/AutoEnabledNodes/PlannedEnabledNodes/LoadOrder/DesiredEnabledSnapshot` | repos 回读 |
| B2 | `31-neomodloader:services/ModDepenSolveService.cs:84-109` | `CommitEnablePlan`/`RollbackEnablePlan` 按快照回滚 | repos 回读 |
| B3 | `31-neomodloader:services/ModDepenSolveService.cs:144-172` | `buildEnablePlan`：抓快照、按 UID 排序、三色 DFS | repos 回读 |
| B4 | `31-neomodloader:services/ModCompileLoadService.cs:1051-1057` | Roslyn `deterministic: true` 编译选项 | repos 回读 |
| B5 | `31-neomodloader:api/ModFeatureManager.cs:80-109` | `FeatureTreeNode` 按 `RequiredModFeatures` 建特征树 | repos 回读 |
| B6 | `31-neomodloader:api/IMod.cs:10-13` | 生命周期 `OnLoad→Awake→OnEnable→Start→Update` | repos 回读 |
| B7 | `31-neomodloader:general/game/extensions/DataExtension.cs:18-40` | `SerializedCustomData` 读取嵌入宿主数据的 Mod 数据 | repos 回读 |
| B8 | `31-neomodloader:api/ModConfig.cs:423-440` | `MergeWith` 抽 schema/state 后合并 | repos 回读 |
| B9 | `31-neomodloader:utils/ResourcesPatch.cs:157-180` | Harmony 前缀补 `Resources.LoadAll` 统一入口 | repos 回读 |
| B10 | `31-neomodloader:utils/AssetLinker.cs:20-31` | `AddToLibrary` 按泛型字段 `t` 类型反射调用 `add` | repos 回读 |
| B11 | `31-neomodloader:services/InstalledMod.cs:76-85` | 注释“NML cannot unload a mod” | repos 回读 |
| B12 | `31-neomodloader:services/ModDownloadService.cs:204-226` | 新下载 `setModDisabled(uid, true)` | repos 回读 |
| B13 | `31-neomodloader:services/WorkshopCatalog.cs:27-48` | `MaxPages=40` 后本地过滤排序 | repos 回读 |
| B14 | `09-goblin-camp:Source/Config/Mods.cpp:135-181` | `LoadMod` 7 类 `.dat` 顺序加载；Mod 不可卸载；apiVersion 仅告警 | repos 回读 |
| B15 | `09-goblin-camp:Source/Config/Serialization.cpp:45-60` | 版本纪律注释：字段只追加、删字段保留旧读、魔术字不变 | repos 回读 |
| B16 | `08-dwarfcorp:DwarfCorp/AssetManagement/AssetManager.cs:54-62` | `DirectorySearchList`：mod 在前、BaseContent 最后 | repos 回读 |
| B17 | `08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-33` | 区块存 5 个字节数组 + 3 张 ID→名映射表 | repos 回读 |
| B18 | `31-neomodloader:services/ModListingQuery.cs:3-30` | 排序/更新时间/安装状态过滤枚举（本地过滤排序基础） | repos 回读 |

### C. 钩子、脚本、热重载、存档内 Mod 状态与反射

| # | 锚点 `project_id:path:line` | 符号/要点 | 核验 |
|---|---|---|---|
| C1 | `31-neomodloader:utils/ModReloadUtils.cs:1070-1089` | `PatchHotfixMethodsNT` 读旧/新程序集做 IL 热替换 | repos 回读 |
| C2 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533-570` | `BuildArchetypeEntries` 按原型缓存有序处理器；`EntDispatch` 表不可变 | repos 回读 |
| C3 | `14-space-station-14:RobustToolbox/Robust.Shared/GameObjects/EntitySystemManager.cs:243-255` | `CalculateUpdateOrder` 拓扑排序计算系统顺序 | repos 回读 |
| C4 | `12-mindustry:core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48` | `instructionsPerTick=1` / `maxInstructionsPerTick=40` / `maxInstructionScale=5` | repos 回读 |
| C5 | `12-mindustry:core/src/mindustry/mod/DataPatcher.java:31-41` | 注释 “current implementation is awful…proof of concept” + `patchFormatVersion=2` | repos 回读 |
| C6 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72` | `ListAssets` 过滤 `$`/`_` 模板，运行时发现资产 | repos 回读 |
| C7 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:94-116` | `PlayerLoop` 注入 Update 阶段，绕开 MonoBehaviour 生命周期 | repos 回读 |
| C8 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Action/InvokePowerCommand.cs:157-185` | `ExecuteAsync` 权限校验 + 参数校验 + 半径选择 | repos 回读 |
| C9 | `32-worldbox-mcp:docs/game-api-notes.md:15-36` | `MapBox.instance` 单例、`WorldTile[,]`、字段布局 | repos 回读 |
| C10 | `33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-80` | 补丁用途登记表（Ordinal 字典） | repos 回读 |
| C11 | `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:48-70` | `Agg{Add,Mult}` / `AggSnapshot` 写时复制发布 | repos 回读 |
| C12 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:89-110` | `AtomicWrite`：`.tmp` + gzip 魔数 + `File.Replace` 原子替换 | repos 回读 |
| C13 | `33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16` | 事故注释：字符串类型名解析到 0Harmony → 五守卫空枪 → 人口 3000→300 | repos 回读 |
| C14 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702` | Follower 拦截 AI/`die`/`getHit` 写入口 | repos 回读 |
| C15 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2331` | 轮转 Patch 预算：旧版每秒全量 JSON 打满通道 | repos 回读 |
| C16 | `34-worldbox-multiplayer:src/Client/Api/WbmpApi.cs:23-41` | `IsAuthority`（单机也为 true）/`IsKing`/`ApplyingRemote` | repos 回读 |
| C17 | `07-keeperrl:effect_type.h:435-452` | `EFFECT_TYPES_LIST` X-macro，80+ Effect 变体 | repos 回读 |
| C18 | `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191-223` | `AutoEvaluate` 按权重与 `AllowedGuide` 选选项 | repos 回读 |
| C19 | `16-veloren:common/state/src/plugin/module.rs:33-41` | `wasmtime::component::bindgen!` 绑定 `veloren.wit` | repos 回读 |

### D. 逆向工程：结构 IDL、符号、锁、沙箱

| # | 锚点 `project_id:path:line` | 符号/要点 | 核验 |
|---|---|---|---|
| D1 | `35-dfhack:library/xml/StructType.pm:72-100` | 由 `instance-vector`/`key-field` 生成 `find(id)` 二分 | repos 回读 |
| D2 | `35-dfhack:library/VTableInterpose.cpp:418-424` | `VMethodInterposeLinkBase::apply` 启用/解除拦截链 | repos 回读 |
| D3 | `35-dfhack:library/Core.cpp:1662-1664` | `CoreWakeup.wait(suspend(), toolCount==0)` 每帧末让路点 | repos 回读 |
| D4 | `35-dfhack:library/modules/EventManager.cpp:557-562` | `manageJobCompletedEvent` 轮询式工作完成判定 | repos 回读 |
| D5 | `35-dfhack:library/LuaTools.cpp:507-509` | `lua_sethook(..., LUA_MASKCOUNT, 16384)` 实际值（文档写 256） | repos 回读 |
| D6 | `35-dfhack:library/PluginManager.cpp:283-300` | 插件必需符号检查（name/version/abi/self/init/globals） | repos 回读 |
| D7 | `35-dfhack:library/LuaTools.cpp:1934-1945` | 置空 `io.popen` 与 `os.execute` 的沙箱硬化 | repos 回读 |
| D8 | `36-df-structures:StructFields.pm:667-690` | `emit_struct_fields` 生成结构/构造/`struct_field_info[]` | repos 回读 |
| D9 | `36-df-structures:StructType.pm:43-60` | `emit_find_instance` 生成 `binsearch_index(vec, key)` | repos 回读 |
| D10 | `36-df-structures:codegen.pl:43-54` | 排序遍历 `df.*.xml` → XSLT transforms → 类型/全局表 | repos 回读 |
| D11 | `36-df-structures:df.world.xml:2-46` | `mod_headerst`（id/version/dependencies/conflicts/steam_*） + `mod_header_required_id_flag` | repos 回读 |
| D12 | `36-df-structures:df.world.xml:640-665` | `world.raws` 各 `*_handlerst` 向量（creature/itemdef/entity/language/reaction/building/interaction 等） | repos 回读 |
| D13 | `13-widelands:src/logic/addons.h:37-50` | `AddOnCategory` 11 类（World/Tribes/Script/Maps/Campaign/UI…） | repos 回读 |

### E. REPORT / DEEP_DIVE 锚点（已分段回查）

| # | 锚点 `project_id:path:line` | 要点 | 核验 |
|---|---|---|---|
| E1 | `18-cataclysm-dda:REPORT.md:356-364` | 加载入口、BFS 目录序、`mod_interactions` 两阶段、未读字段审计 | REPORT 已读 |
| E2 | `18-cataclysm-dda:DEEP_DIVE_map_perf_data.md:513-560` | `generic_factory` 契约、模组加载链、flexbuffer 缓存与版本头 | DEEP_DIVE 已读 |
| E3 | `14-space-station-14:REPORT.md:489-493` | YAML 加载/继承/校验/热重载；`PrototypesReloadedEventArgs` 隐性契约 | REPORT 已读 |
| E4 | `14-space-station-14:REPORT.md:509-513` | `ModLoader` 按 `ModUpdateLevel` 回调；引擎/内容 API 不承诺稳定 | REPORT 已读 |
| E5 | `13-widelands:REPORT.md:513-522` | 数据驱动部落；Add-on 7 步生命周期；`sync_safe` 影响回放写入 | REPORT 已读 |
| E6 | `13-widelands:DEEP_DIVE_economy_lua_network.md:250-311` | `DescriptionManager` 懒加载、Lua 协程持久化、启动序全景 | DEEP_DIVE 已读 |
| E7 | `12-mindustry:REPORT.md:467-473` | 内置内容仍硬编码；`ContentType` 顺序即 ID；`ContentParser.locate` 补丁式覆盖；DataPatcher 自述 | REPORT 已读 |
| E8 | `10-project-porcupine:DEEP_DIVE_gas_temp_power_lua_part2.md:166-171` | 三种资源覆盖语义不一致；Lua 基准先命中；C# 同名抛异常 | DEEP_DIVE 已读 |
| E9 | `31-neomodloader:REPORT.md:411-444` | 配置 schema/state 合并算法；版本检查空白（ParseVersion 无调用者） | REPORT 已读 |
| E10 | `31-neomodloader:REPORT.md:446-457` | 启用/禁用语义分裂；`[Hotfixable]` 限制与降级 | REPORT 已读 |
| E11 | `32-worldbox-mcp:REPORT.md:622-636` | 11 条 gotcha（HttpListener/ValueTuple/GetMethod 重载/依赖升级） | REPORT 已读 |
| E12 | `32-worldbox-mcp:DEEP_DIVE_worldbox_internals_handbook.md:523-533` | 31/32/33/34 四种扩展路线横向对比表 | DEEP_DIVE 已读 |
| E13 | `33-zhulu-rebuild:REPORT.md:540-550` | `FeatureFlags.json`/`Policies.json`/`Offices.json` 等接线状况；Mod 方式 | REPORT 已读 |
| E14 | `33-zhulu-rebuild:REPORT.md:660-685` | 被否路线：custom_data 权威、竖线串、字符串 HarmonyPatch、反射热路径 | REPORT 已读 |
| E15 | `35-dfhack:REPORT.md:527-537` | 插件契约/加载 8 步/命令调用默认 `CoreSuspender` | REPORT 已读 |
| E16 | `35-dfhack:REPORT.md:544-555` | Lua 脚本环境隔离、`--@` 元数据、mtime 重载、四级命令分发 | REPORT 已读 |
| E17 | `36-df-structures:REPORT.md:458-463` | 存档 `read_file(loadversion)` 迁移钩子；`symbols.xml` 按版本/渠道/OS | REPORT 已读 |
| E18 | `36-df-structures:REPORT.md:288-314` | XML 元语言总表与统计（1139 struct/960 class/672 enum/551 bitfield） | REPORT 已读 |
| E19 | `06-rim-rs:REPORT.md:561-585` | Def 继承语义、`DefId` 表下标、`defs_fingerprint` 只哈希 defName | REPORT 已读 |
| E20 | `08-dwarfcorp:REPORT.md:392-412` | 424 个 JSON 内容库、mod 优先覆盖、`TypeNameHandling.Auto` 与 `$type` 绑定 | REPORT 已读 |
| E21 | `11-porcupine-fork:REPORT.md:425-455` | 原型加载流水线、整份 JSON 覆盖、`isInitialized` 场景往返不刷新 | REPORT 已读 |
| E22 | `16-veloren:REPORT.md:390-403` | WASM 插件包结构、`EcsWorld` 借出、README 称依赖排序/RON 扩展仍 WIP | REPORT 已读 |
| E23 | `17-project-alice:REPORT.md:179-215` | DataContainer schema（54 对象/78 关系/存储策略/字段 tag） | REPORT 已读 |
| E24 | `17-project-alice:REPORT.md:246-260` | 存档手写段 + DataContainer；`blake2b` 校验和；Lua 逃生舱；超级控制台 | REPORT 已读 |
| E25 | `23-thrive:REPORT.md:528-538` | `IMod`/`IModInterface` 事件委托、无沙箱、ECS 组件 Mod 缺口 | REPORT 已读 |
| E26 | `28-cultivation-world-sim:REPORT.md:503-514` | CSV/config 数据表；自定义内容白名单；无正式 Mod 加载器 | REPORT 已读 |
| E27 | `w06-modloader-wiki:REPORT.md:177-260` | `Asset`/`AssetManager`/`GodPower`、`mod.json`、`ModConfigItem`、Listener/Handler | REPORT 已读 |
| E28 | `07-keeperrl:REPORT.md:392-398` | PrettyArchive 文本管线、目录叠加、按目录顺序加载与回退 vanilla | REPORT 已读 |
| E29 | `27-neighborly:REPORT.md:605-635` | 只导出不读档；定义编译；插件无沙箱无版本；数据驱动边界 | REPORT 已读 |
| E30 | `03-worlds:REPORT.md:637-664` | XML 存档 `Synchronize/FinalizeLoad`；Mod 加载顺序与内置硬编码边界 | REPORT 已读 |
| E31 | `04-songs-of-foss:REPORT.md:546-564` | RAWS 注册表与加载顺序；源码级数据 Mod；F9/F12 热重载 | REPORT 已读 |
| E32 | `12-mindustry:REPORT.md:494-505` | 连接握手、资产协商按需哈希、WorldStream 字段布局 | REPORT 已读 |

## 覆盖缺口与置信度

**置信度分级**

- **高**（源码锚点已回读 + 机制清晰）：`18` 工厂/延迟/未读审计/加载链；`14` 多父继承/partial/YAMLLinter/热重载事件；`31` 事务启用/特征 DAG/资源覆盖/配置合并/热更限制；`33` 补丁登记/事故注释/快照原子写/修饰器管道；`32` 资产发现/PlayerLoop/11 gotcha；`35`/`36` 结构 IDL 生成器/符号表/锁/沙箱；`12` revision 迁移/`ContentType` 顺序/资产哈希；`13` 两阶段懒加载/生产 DSL/Add-on 生命周期；`07` PrettyArchive/KeyVerifier/目录叠加；`10`/`11` 三种覆盖语义不一致与 `Parameter.ToJson` 缺陷。
- **中**（REPORT/SUMMARY 一致但未运行，或部分为归纳）：`27` 定义编译器/插件边界；`03` 表达式 DSL 与 Mod 双栈债务；`04` RAWS 注册表与源码级 Mod；`06` Def 继承语义（继承规则已回读，`DefId` 下标/指纹仅 REPORT）；`08` `$type` 存档与 mod 优先级；`09` `.dat` 覆盖与版本纪律；`16` WASM 插件；`23`/`28` 的 Mod/自定义内容边界；`17` DataContainer schema 与 Lua 逃生舱（未读 `repos/17-project-alice`）；`w06` wiki 文档（对 NML 实际实现为二手线索）。
- **低/反例**：`02` RON 静默忽略（仅 SUMMARY/REPORT 片段，未回 `repos/`）；`w06` 的 Callback 静态性、`cz` 语言码等文档矛盾；`32` 的 WorldBox 内部模型（第三方反编译 0.51.2，0.4.0 后真机验证停滞）；`35`/`36` 的闭源 DF 调度与算法（不可见，属归纳）。

**预扫描疑点回填（Q22/Q25/Q26/Q27 与 C16/C18/C28/C29）**

- **Q22（`33` 快照注册 25 项 vs 自检期望 23）**：`33:REPORT.md:520-533` 已确认注册 25 分区、其中 3 个分区仍保留旧竖线协议作内部载荷；`ResetAllSystems` 清单与注册清单不完全同步；本专题未逐条核对 `ZhuluSaveSchema.cs:67-132`（仅阅 REPORT），置信度中。
- **Q25（`36` 高位垃圾/`season` 枚举尺寸/`viewport_*` TODO）**：`36:REPORT.md:552-579` 已引述 XML 注释属实；本专题未在 `repos/36-df-structures` 逐行回读这三处，保留中置信。
- **Q26（`31` `DebugService` 构造把 `Transpiler` 误赋 `Postfix`、`ReconstructedVanillaTab.Init` 提前 return、`IUnloadable` 废弃）**：`31:REPORT.md:557` 已确认均属未验证遗留；不影响本专题路线结论，置信度中。
- **Q27（`32` 真机验证只到 0.4.0，0.5.0/0.6.0 仅静态证据）**：`32:REPORT.md:664-670` 已确认；本专题对 `32` 的“能力/行为”结论均按静态代码证据表述，置信度中。
- **C28（Mod/插件治理）**：`31` 的串行下载、新下载禁用、信任分级、AI 披露已在 `repos/31` 回读（`ModDownloadService.cs:204-226`、`WorkshopCatalog.cs:27-48`）；“依赖应带版本范围”为本专题补充建议，基于 `31` 版本检查空白，标 `[建议]`。
- **C29（数据+脚本钩子优于纯硬编码）**：`10`/`11` 的 `oxygen_generator` 零 C# 组合（`repos/11` 回读 Furniture.json:267-300）与 `13` 生产 DSL、`14` YAML 均可证；但“零 C# 覆盖全内容”仅在 Porcupine 家具维度成立，不能外推为全引擎无需代码。
- **C18（内容数据驱动 + 继承/校验门禁）**：共识成立但校验强度差异大（F2）；“加载期门禁”以 14/18/36/07/27/33 为证，`02`/`10` 反例。

**deferred 事项**：WASM/脚本化 mod 运行时（I-01 C-lite/D）不在蓝图书范围；本报告 §P8、N1、N2 与对比表/决策矩阵中的 WASM/Lua 行仅作调研证据与重访草案保留（`prototype/script-bench` 结果作为重访证据归档，不改变裁决）。`SHARED_CONTEXT.md` §9 M-05：若 P3 可选 WASM mod 运行时启用，wasmi 为确定性默认后端、wasmtime 仅离线/竞技场加速、Rhai 仅点缀（≤~20 次/tick）；**`BUD-SCRIPT` 当前为 0；若 P3 重访通过按 M-05 条件预留 ≤0.4 ms，不进 13/23 主线预算**（〔R0:C-04/BUD-SCRIPT〕、〔R0:C-04/GATE-13〕）。重访触发条件统一为：P2 完成后有明确性能/安全需求实测，且全部满足 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 的四项条件（P1 稳定且数据 DSL schema v1 冻结；DSL 无法表达的 ≥5 个真实用例；script-bench 显示 0.2–0.4 ms/4 ms 内且确定/回放可验证；6–9 人周独立排期）。

**未覆盖/待后续核验**

1. `w06` 仅 19 篇有正文，生物/建筑/AI/战争/存档等 24 篇占位；NML 真实行为以 `31` 源码为准。
2. `14` 官方明言引擎/内容 API 不承诺稳定（`REPORT.md:513`），frok 生态的版本兼容实践无材料；未核对 `Content.*` 的 `[Obsolete]` 清单。
3. `12-mindustry` 的 `DataPatcher` 完整字段映射、`ContentParser.locate` 的覆盖冲突细节、逻辑块 `LExecutor` 指令计费实现未逐行读；`repos/12-mindustry` 中未找到 `LExecutor.java`（路径可能为 `world/blocks/logic/LExecutor.java` 外的生成目录），仅引 REPORT。
4. `16-veloren` 插件 README 自述依赖排序/RON 扩展仍 WIP。自研 `prototype/script-bench`（`synthesis/blueprint/prototype-results.md` §script-bench，2026-12-17）已实测 wasmi/wasmtime/Rhai 的调用延迟、fuel/ops 限额与单机同进程/跨进程逐位一致（wasmi ≈0.42 µs、wasmtime ≈0.13 µs、Rhai ≈16–18 µs/调用；wasmi 首调惰性翻译额外 2905 fuel）；但 wasmtime JIT 跨 CPU/跨平台逐位一致、WASI 沙箱边界与真实 `WorldView` 编码成本仍 `[待验证]`。`prototype/sim-core` 微基准亦已产出（CA 1024² 1.79 ms/tick、空间哈希 ≈1 µs/查询、存档编解码 6.7/6.9 ms per 10 万实体），性能预算以 `synthesis/blueprint/PERF_BUDGET.md` 与 `prototype-results.md` 为准。
5. `17-project-alice` 的 DataContainer/FIF/JIT 仅读 REPORT（本次未回 `repos/17-project-alice`）；`docs/save_file_formats.md` 与实现漂移（zlib vs Zstd）已由 REPORT 指出。
6. `35`/`36` 的 DF 闭源规则、`symbols.xml` 渠道覆盖（v0.53.17 各渠道/v0.50.01 osx64 已见锚点，未穷举）、`EventManager` 误报率与 `VTableInterpose` 成功率未实测。
7. 被调研项目均未编译/运行；其性能与“运行后果”结论来自源码常量、注释与 REPORT，不构成实测；自研仅 `prototype/sim-core` 与 `prototype/script-bench` 有实测（`synthesis/blueprint/prototype-results.md`，2026-12-17）。
8. 未回查 `02-gaia-maker`/`01-ashfolk`/`05-stella-dei`/`19-citybound`/`20-powder-toy` 等与本专题弱相关项目的 `repos/`；仅用其 SUMMARY/REPORT 片段作反例（`02` 静默忽略、`19` YAML 热重载、`01` 不写迁移）。
9. `32` 的 `docs/game-api-notes.md` 自述“非权威”，基于 0.51.2 对 v0.1.1 验证；引用其对象模型应标注版本。

## 详实附录索引

> 指向本专题引用的一手材料与内部小节；所有路径相对 `E:/新worldbox项目调查/参考项目/`。

**本专题内部小节**
- 伪代码与公式：`§算法与数据结构速查` 的 P1（原型加载管线）、P2（事务式启用计划）、P3（钩子分发）、P4（补丁语义与相对修正公式）、P5（结构 IDL codegen）、P6（内容/规则哈希）、P7（轮询差分事件）、P8【deferred】（脚本契约草案/确定性随机）。
- 证据锚点：`§证据锚点汇总` 的 A1–A26、B1–B18、C1–C19、D1–D13（`repos/` 回读）与 E1–E32（REPORT/DEEP_DIVE 回查）。
- 冲突裁决：`§分歧、冲突与裁决建议` 的 F1（G09）、F2（G21）、F3（G20）、F4（热重载/卸载）、F5（补丁 vs 内建）、F6（IDL vs 反编译笔记）。

**项目报告与深挖（按项目）**
- `reports/31-neomodloader/{REPORT.md,SUMMARY.md,ESSENCE.md,APPENDIX.md,READING_LOG.md,EXTRA_INDEX.md,notes/}` — NML 架构与 §9 数据/Mod 全节。
- `reports/w06-modloader-wiki/{REPORT.md,SUMMARY.md,APPENDIX.md,READING_LOG.md,notes/}` — 教程约定与 Listener/Handler。
- `reports/32-worldbox-mcp/{REPORT.md,SUMMARY.md,APPENDIX.md,READING_LOG.md,DEEP_DIVE_worldbox_internals_handbook.md,DEEP_DIVE_worldbox_internals_handbook_SUMMARY.md,notes/}` — 反射桥与 WorldBox 内部手册。
- `reports/33-zhulu-rebuild/{REPORT.md,SUMMARY.md,ESSENCE.md,APPENDIX.md,READING_LOG.md,notes/}` — 补丁治理、事故注释、快照 v5。
- `reports/34-worldbox-multiplayer/{REPORT.md,SUMMARY.md,APPENDIX.md,READING_LOG.md,notes/}` — 写入口拦截、`WbmpApi`。
- `reports/35-dfhack/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — 结构 IDL 生成、插件契约、Lua 沙箱、轮询事件。
- `reports/36-df-structures/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_df_object_model_handbook.md,notes/}` — XML 元语言、生成器、`symbols.xml`。
- `reports/18-cataclysm-dda/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_map_perf_data.md,DEEP_DIVE_map_perf_data_SUMMARY.md,notes/}` — `generic_factory`/延迟继承/审计/迁移。
- `reports/14-space-station-14/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_content_subsystems.md,DEEP_DIVE_content_subsystems_part2.md,notes/}` — 原型继承/partial/Linter/热重载/事件总线。
- `reports/13-widelands/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_economy_lua_network.md,DEEP_DIVE_economy_lua_network_part2.md,notes/}` — Lua 描述/生产程序/Add-on/Lua 协程持久化。
- `reports/12-mindustry/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_netcode_entityc.md,notes/}` — revision 迁移/`EntityIO`/DataPatch/资产哈希/逻辑块。
- `reports/10-project-porcupine/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,BUG_CATALOG.md,DEEP_DIVE_gas_temp_power_lua.md,DEEP_DIVE_gas_temp_power_lua_part2.md,notes/}` — 三脚本语义、参数树、`ModsManager`。
- `reports/11-porcupine-fork/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — JSON 原型/组件反射/`isInitialized`。
- `reports/07-keeperrl/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_ai_ecology_squads.md,notes/}` — PrettyArchive/目录叠加/Effect。
- `reports/27-neighborly/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_code_review.md,DEEP_DIVE_transfer_playbook.md,notes/}` — 定义编译器/插件边界。
- `reports/03-worlds/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — 表达式 DSL/Mod 双栈。
- `reports/04-songs-of-foss/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_geology_climate_pipeline.md,notes/}` — RAWS/热重载。
- `reports/06-rim-rs/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,DEEP_DIVE_thinktrees_jobs_bevy.md,notes/}` — XML Def 继承/`DefId`/指纹。
- `reports/08-dwarfcorp/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — JSON 内容库/`$type` 存档。
- `reports/09-goblin-camp/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — `.dat` 覆盖/版本纪律。
- `reports/16-veloren/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — WASM/WIT 插件。
- `reports/17-project-alice/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — DataContainer schema/FIF/JIT。
- `reports/23-thrive/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — JSON 注册表/`IMod`。
- `reports/28-cultivation-world-sim/{REPORT.md,SUMMARY.md,APPENDIX.md,ESSENCE.md,READING_LOG.md,notes/}` — CSV/config/自定义内容白名单。

**蓝图与共享上下文**
- `synthesis/blueprint/research-multiplayer-mod-llm.md` §3（Mod 架构：分层、补丁语义、脚本取舍、钩子清单、版本兼容、内建扩展点、测试用例 MOD-T01…T16）与 §4.5（离线可复现/录制回放）——本专题在其基础上补充“补丁登记与回查”“逆向 IDL 方法论”“热重载限制实证”“WorldBox 四路线对照”。
- `synthesis/blueprint/research-content-creature-rules.md` §2.3–2.6（RON 主格式、继承与变体、加载管线 8 步与本地化）与 §3.6（规则装载/校验/确定性）。
- `synthesis/TERMINOLOGY_GLOSSARY.md` H 节 T121–T134（模组/加载器、钩子/补丁、脚本绑定、规则 DSL、特征 DAG、反射 API/资产链接、资源覆盖、本地化、配置 schema、插件数据、模组商店、结构 IDL、协作式暂停锁、观察者传播）。
- `synthesis/CONFLICT_PRESCAN.md` G09/G20/G21、C15/C16/C18/C28/C29、Top30 第 1/2/8/15/16/17/18/26/27/28 条与 Q22/Q25/Q26/Q27。
- `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（B adopted；C-lite/D deferred 及四项重访触发条件）、`synthesis/CONFLICT_ADJUDICATION.md` §C-04/D-09、`synthesis/blueprint/CONTRACTS-R0.md` v0.3〔R0:C-03/SAVE-17/19/20、C-02/SYS-8000、C-02/FREQ、C-04/BUD-SCRIPT/GATE-13〕（§3.4 SAVE 表 0–22）、`synthesis/blueprint/SHARED_CONTEXT.md` §9 M-04/M-05、§11 M-08-3/M-08-6、`synthesis/blueprint/prototype-results.md` §sim-core / §script-bench、`synthesis/qa/theme-review-round2.md` R2-04、`synthesis/qa/theme-13-fix-log.md`、`synthesis/qa/fix-r0v03-residuals-log.md`。
- `synthesis/themes/13-data-driven-modding-reverse.md` 对应 Agent Note：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-13-data-driven-modding-reverse.md`（决策、备选与后果）。

