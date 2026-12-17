# 专题 13：数据驱动、Mod 架构与逆向 API

> 专题定位：为《新世界盒》确定“内容如何用数据声明、模组如何无侵入扩展、脚本与钩子放在哪一层、闭源宿主逆向经验如何取舍”的路线与契约边界。 | 核心相关项目：31-neomodloader、w06-modloader-wiki、32-worldbox-mcp、33-zhulu-rebuild、34-worldbox-multiplayer、35-dfhack、36-df-structures、18-cataclysm-dda、14-space-station-14、13-widelands、12-mindustry、10-project-porcupine、11-porcupine-fork、07-keeperrl、27-neighborly、03-worlds、04-songs-of-foss、06-rim-rs、09-goblin-camp、08-dwarfcorp、16-veloren、23-thrive、17-project-alice、28-cultivation-world-sim | 置信度：高（回查 24 份 REPORT/DEEP_DIVE；在 `repos/` 逐行核验 45+ 条源码锚点；行为性结论未实测）

## 一句话结论

首版以 RON 强类型原型库为核心，配加载期强校验、显式补丁语义与内建钩子/命令扩展点；脚本与热重载分级开放，不依赖运行时反射或字节码补丁。

## 执行摘要（≤600 字）

项目群在“数据驱动”上的共识远大于分歧：18/14/13/12/10/07/27/06/03/04 等均收敛到“外部数据声明内容、代码只做解释与执行”，差别只在格式与校验强度。最强实践是 18 的 `generic_factory`（统一注册、`copy-from` 延迟继承、`finalize` 校验、未读字段审计）、14 的多父继承 + partial 覆盖 + YAML Linter、36/35 的“单一 XML 结构 IDL 生成 C++/Lua 反射与查找”、以及 31 的“依赖图 + 事务式启用计划 + 分阶段栅栏 + 资源覆盖 + 插件数据命名空间”。脚本层共识是“数据定义与行为执行分离、热点不进 VM”（13 的 Lua 描述 + C++ 生产程序、12 的逻辑块计费 VM、16 的 WASM/WIT 插件）；反射与 Harmony 补丁（31/32/33/34）被证明是闭源宿主无扩展点时的被迫路线，代价是无 ABI、不可卸载、宿主一更新即碎。最大分歧有三：校验“严格失败 vs 宽松补默认”（G21）、存档中 Mod 状态“自有快照 vs 宿主 custom_data/旁路文件”（G20）、脚本载体“数据 DSL vs WASM vs Lua vs 运行时 C#/反射”（G09）。裁决：自研默认严格校验、存档内独立 `mod_data` 分区并带 schema 版本、RON 主格式 + 闭集数据行为 DSL 优先、WASM 列 P3、不把 Lua/反射/字节码热补丁作为首选。对《新世界盒》的首要行动：M0–M1 即落地 `wb_data` 原型库（阶段 0–5 加载管线）、`wb_api` 命令/只读视图/事实流/钩子注册表四件套、以及 `wb_mod` 清单与事务式启用计划，从根上避免 WorldBox 被迫反射的五个教训。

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

**C2（多父继承与 partial 覆盖语义显式化）** 结论：原型的继承合并规则必须写成规范并机器校验；下游修改上游用显式 partial/补丁，而不是“再写一份完整定义”。
- 机制：`14-space-station-14` 的 `EntityPrototype` 以 `Parents` 数组实现多根继承、`Abstract` 禁止实例化、`Components` 带 `[AlwaysPushInheritance]`（`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`）；继承语义为“首父优先、字段整体替换、列表不合并、不能删父组件”，下游用 `!Remove/!Clear/!Index/!PartialOnly` 做 partial 覆盖（`15-ss14-docs:src/en/ss14-by-example/yaml-inheritance-guide.md:116-293`）。`06-rim-rs` 的 `merge_into` 规定 `Inherit="False"` 替换同名子元素、`<li>` 追加、纯文本替换、同名节点递归合并（`06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-70`）。
- 为什么：列表“整体替换”与“追加”混用是模组合并事故的头号来源；不能删父组件意味着 partial 是唯一干净的上游修改方式，否则只能 fork 整份原型。
- 代价：继承链过长难查“字段最终来自哪”；partial 标签要学习成本，漏 `!Clear` 的 `parent` 可致加载卡死（`15-ss14-docs` 避坑）；`Inherit` 语义需自建测试矩阵。
- 适用条件：允许 Mod 继承官方或彼此内容、且游戏会持续更新基础数据时；自研首版采用“单父默认 + 多父显式顺序 + 闭集 Patch 操作（Replace/Merge/Append/Remove/Relative/When）”。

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

**C5（数据定义与行为执行分离，热点不进脚本 VM）** 结论：内容用声明式数据写；规则用闭集动作/条件的数据 DSL 表达并在加载期编译为强类型动作；只有低频、需任意逻辑的扩展才进沙箱脚本，且必须计费。
- 机制：`13-widelands` 的部落/建筑由 `register.lua` 只登记名字、`init.lua` 按需执行（`13-widelands:src/logic/map_objects/description_manager.cc:74-100`），生产程序用 `consume=/produce=/callworker=/return=` 声明并由 C++ `ProductionProgram::ActConsume::execute` 等解释（`13-widelands:src/logic/map_objects/tribes/production_program.cc:1231-1255`）；`12-mindustry` 的 `LogicBlock` 默认 `instructionsPerTick=1`、特权上限 40、`maxInstructionScale=5`，单步 VM 按方块计费（`12-mindustry:core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48`）；`16-veloren` 用 `wasmtime::component::bindgen!` 绑定 WIT 插件（`16-veloren:common/state/src/plugin/module.rs:33-41`）。
- 为什么：解释器在热路径上会把“每实体每 tick 回调”放大为毫秒级开销（`10-project-porcupine` 作者自警大量家具下 Lua 回调成本）；把规则解析成强类型 `Action` 向量后，可与 LLM 的“合法动作清单”同源，且天然确定。
- 代价：闭集 DSL 表达力有限，新增动作类型要改引擎；WASM 工具链与确定性（libm 浮点、fuel 计量、状态序列化）成本高；Lua 沙箱与确定性最弱。
- 适用条件：P0–P1 只做数据 + 引擎内建钩子；P2 上闭集行为 DSL；P3 在核心 API 稳定后再上 WASM（见 F1）。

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
- 适用条件：任何模组持有模拟状态的引擎；自研在存档段表中固定预留 `mod_data` 段并进 `world_hash`（仅影响模拟的部分）。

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
- **适用边界**：数据 Mod（纯内容、可哈希）与行为脚本（任意逻辑）必须分层；闭源宿主只能走反射/补丁，但那是移植期手段，不应成为自研架构；Lua 适合低频/启动期描述，不适合逐实体逐刻回调；WASM 适合需任意逻辑且要求沙箱/确定性的场景，但要以核心 API 稳定为前提。
- **裁决建议**：① 数据 Mod = 强类型 RON 原型 + 显式 Patch，不含代码、可完整校验与哈希；② 行为 = 闭集 `ActionSpec` 规则 DSL（加载期编译为强类型 `Action` 向量），覆盖建筑配方、神力回应、事件链、外交条件等 80% 需求；③ 脚本 = P3 可选 WASM（WIT host imports、fuel、内存上限、禁 WASI fs/net/env）；不把 Lua 作为首选，若做只开受限子集且联机默认禁用；④ 自研禁止运行时代码补丁/私有成员反射。**核验**：五家锚点均已在 `repos/` 或 REPORT 回查；S14 “API 不承诺稳定”仅在 REPORT §9.4 引述，未独立核对 `[Obsolete]` 清单。

### F2（对应 G21）数据校验哲学：严格门禁 + 未读字段审计 vs 宽松默认 + 容错

- **正方 A（严格）**：`14` 的 YAML Linter 起真实 server/client 校验全部原型并接入 CI；`18` 启动期 `report_unvisited` 报未读字段、`check_consistency` 汇总检查（`18-cataclysm-dda:src/flexbuffer_json.cpp:249-288`、`src/init.cpp:955-960`）；`36` CI 做类型尺寸 PR diff；`07` 的 `KeyVerifier` 校验跨表键；`27` 用 Pydantic 校验且错误附原始 JSON（`27-neighborly:src/neighborly/libraries.py:95-117`）；`33` 41 套测试含 `PatchRegistryTests`/`ModifierPipelineEquivalenceTests`/`SchemaV5Tests`；`25-fantasy-map-generator` 245 个 Vitest 文件 + 自动版本分诊。
- **反方 B（宽松）**：`02-gaia-maker` 的 RON 对 `SimParams` 无对应字段的冗余项被 serde 静默忽略且 CI 跑 `cargo test` 但源码 0 测试；`10-project-porcupine` 的 `PrototypeMap.LoadPrototype` 捕获异常后仍 `Set(prototype)`（`10-project-porcupine:Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190`），失败原型仍注册；`06-rim-rs` 用 `#[serde(default)]` 兜底却没有迁移代码；`w01-gleba-itch` 的 define 世界定义对旧版缺失字段以默认值补全并容错。
- **适用边界**：自研/官方内容与 CI 必须严格；面向玩家手写的小型 define（存档分享、地图脚本）可宽松补默认，但必须给 warning 且不得进入联机严格房；任何“宽松”都必须可观测（错误计数/告警通道），不能以 `catch(Exception){}` 吞掉。
- **裁决建议**：默认严格启动失败，列 `(mod_id, file, path, 期望/实际)`；提供 `--mods.lax` 降级为警告；未读字段审计做成默认开启（RON 侧用 `#[serde(deny_unknown_fields)]` 或自定义访问位图报告）；校验清单合并 02 §7 的 `wb_data::validate()`（ID 唯一/继承环/引用可达/范围单位/科技 DAG 无环/关系对称/未读字段/schema 版本）。**核验**：严格方锚点已回查；`02` 静默忽略只在 SUMMARY 与 `sim.rs:97` 等 REPORT 锚点出现，未在 `repos/02-gaia-maker` 逐行复核（本次未读该仓）。

### F3（对应 G20）存档中的 Mod 状态：自有快照分区 vs 宿主 custom_data / 旁路文件

- **正方 A（自有快照为权威）**：`33-zhulu-rebuild` 明确“快照文件为唯一权威源，零 custom_data 依赖”，全量快照 v5 + 25 分区 + `world_id` 双写 `MapStats.custom_data` 校验防串档 + 原子写/3 代备份（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:89-110`）；`12-mindustry` 用 `SaveVersion.addCustomChunk(name, chunk, writeNet)` 让 Mod 向 `.msav` 加自定义块、长度校验、未知块 `skipChunk`；`03-worlds` 用 `Synchronize/FinalizeLoad` 契约让瞬态事件读档重建；`31` 的 `SerializedCustomData` 至少带 `ModId` 与 `DataVersion`（`31-neomodloader:general/game/extensions/DataExtension.cs:18-40`）。
- **反方 B（宿主容器/旁路/只读）**：`31` 把 Mod 数据直接塞进宿主 `BaseSystemData.custom_data_string`，简单省事；`35-dfhack` 不改原生存档，旁路写 `save/current/dfhack-*.dat` JSON 并用负数伪 ID 扩展（`35-dfhack:library/modules/Persistence.cpp:202` 起）；`08-dwarfcorp` 用 `TypeNameHandling.Auto` 让 mod 自定义类型随存档序列化；`27-neighborly` 只导出不读档。
- **适用边界**：不能改存档格式时旁路文件是唯一选择，但必须自带 schema 版本与迁移；宿主 `custom_data` 只适合“少量指针/元数据”（如 `world_id`），读档时序与覆盖语义不可靠（`33` 曾因此天命消失/串档）；存档中含模组类型名时，禁用该模组即读档退化（`08`）。
- **裁决建议**：自研在存档段表中固定 **段 20 `mod_data`**：`BTreeMap<ModId, ModData{schema_version, state}>`，未知命名空间原样保留、写只经 `save.before/load.after` 钩子；影响模拟的 Mod 状态进 `world_hash`，纯展示不进；借用 `33` 的原子写/多代备份、`12` 的自定义块与长度校验；`ModData` 自带 `migrate` 钩子，缺失字段记假定。**核验**：`33`/`31` 源码锚点已回读；`35` 旁路文件无版本字段、`12` `addCustomChunk` 细节来自 REPORT（`12-mindustry:REPORT.md:465`），未在 `repos/` 找到 `LExecutor.java`（路径不存在，见覆盖缺口）。

