# I-03 完备的内容 API 体系：成熟实践、工程原则与《新世界盒》设计依据（探索报告）

> 日期：2026-12-17｜角色：I-03 探索子进程｜外部资料快照：`web_refs/idea-03/`（2026-12-17 经代理 `curl` 抓取，正文文本 `.txt` 与原始 `.html` 同目录）
> 本地只读依据：`reports/07,13,14,18,31,32,33,35,36-*`、`repos/*`（只读抽检锚点）、`synthesis/blueprint/research-content-creature-rules.md`、`research-multiplayer-mod-llm.md`、`CONFLICT_ADJUDICATION.md`（C-04）、草案 `02-技术栈与架构.md`
> 说明：`synthesis/themes/13-data-driven-modding-reverse.md` 当前**不存在**（`synthesis/themes/` 仅有 01–07、09、10、12、14、19 等），本文以原始 `reports/`、`repos/` 与外部一手文档补齐数据驱动/Mod 的 API 与工程层。
> 证据口径：外部网页以 `[W-xx]` 编号（§9 给出 URL、抓取日期、版本与快照文件）；源码锚点为 `project_id:路径:行号`（相对 `repos/<project_id>/`）；推断处标 `[推断]`，设计估算标 `[设计估算]`，未实测处标 `[待验证]`。本文不重复 `research-content-creature-rules.md` 已给出的生物字段表、规则 DSL 语法、148 物种清单与交互矩阵，只在其上补“API/工程”层。

---

## 0. 结论速览（先给判断，后文给证据）

1. **成熟体系没有一家把“schema 文件”当唯一事实源；它们的事实源是“宿主代码里的类型/组件定义 + 内容文件按它解析”。** SS14 的 YAML 原型由 C# `EntityPrototype`/组件类定义字段、启动/CI 期用 `IPrototypeManager.ValidateDirectory` 与 `Content.YAMLLinter` 起真实 server/client 校验；Minecraft 用 Java `Codec`/`RecordCodecBuilder` 定义每个数据对象的编解码与校验；Bevy/Godot/Unity 直接用 `Asset`/`Resource`/`ScriptableObject` 类型。DF 的 XML IDL 与 LDtk 的 `JSON_SCHEMA.json` 是“外部 schema 优先”的少数派，代价是必须自建生成器与 XSD/CI 守护（W-16/W-17/W-19/W-24/W-27/W-28/W-31；`36-df-structures:SYNTAX.rst`、`data-definition.xsd`）。**对《新世界盒》：Rust 类型即 schema，RON 是它的序列化形态；JSON Schema、Markdown 参考、ID 常量与 CSV 字段表都从 Rust 类型生成，而不是反过来。**
2. **“继承/补丁”是规模化内容的第一杠杆，但语义必须写死且可追溯。** 四家先例给出四种写法：SS14 多父继承 + `partial`（`!Partial`/`!Clear`/`!CombineIndex`/`!PartialOnly`，组件按字典增删改）；CDDA `copy-from` + `extend/delete/relative/proportional` + `deferred` 延迟解析 + `finalize`；RimWorld `Name/ParentName/Abstract` + XPath `PatchOperation*`；Factorio 的抽象原型类型树 + `data/-updates/-final-fixes` 三轮 + “记录哪个 Mod 改了哪个原型”的历史（W-01/W-06/W-11/W-15；`18-cataclysm-dda:src/generic_factory.h:246-263,418-429`）。**共同教训：字段最终来源必须可查询（`--explain`），补丁目标缺失要报错而非静默，列表默认“整体替换”而非隐式合并。**
3. **版本化不是一个数字，而是四条独立轴：内容 schema、Mod 面向 API、Mod 自身存档、游戏/协议版本。** Minecraft 把 `data_pack_version` 与 `resource_pack_version` 分开递增（从 1.14 的 4 到 26.4 的 129/104，共 125/98 个不同值，478 条版本记录，W-23）；Factorio 用 `factorio_version` 只允许匹配一个主版本；RimWorld 有 `loadAfterByVersion`/`modDependenciesByVersion`；SS14 用 `migration.yml`（1,184 行）做旧 ID→新 ID/删除映射；Factorio 用 `migrations/` 目录处理跨版本数据；Bevy/Godot 的资产热重载只解决“重读”，不解决“迁移”。**必须显式迁移链，禁止 `#[serde(default)]` 式静默兼容（术语表 T47）。**
4. **热重载要分档而不是全有或全无。** SS14 有 `PrototypesReloaded` 事件并要求缓存订阅；Minecraft 的 `PreparableReloadListener` 在 `/reload` 时整体重读；Bevy 靠 `file_watcher` + `AssetEvent`；Factorio 的原型阶段只在启动时跑、运行期不可改（W-06/W-17/W-24）；Widelands 的 `modify_unit` 事后不重算依赖缓存是反例；CDDA `finalize` 后只读。**推荐三档：`NewWorldOnly`（默认）→ `SafeFields`（只允许改白名单字段/展示资源，`ArcSwap` 换包 + `DataRevision` 失效全部派生缓存）→ `RestartRequired`；回放/联机中热重载视为外部输入或禁用。**
5. **Mod 叠加顺序必须确定且可解释。** Factorio 按“依赖链深度优先、同深度按内部名自然序”排序并记录改动历史；RimWorld 用 `loadAfter/loadBefore/forceLoad*` + `incompatibleWith`；Widelands Add-on 用 `preload.lua`/`postload.lua` 两个钩子点 + `__skip_if_exists`/`__replace_if_exists`；CDDA 把“对他人内容的交互补丁”放到 `mod_interactions` 最后加载（W-06/W-07/W-12；`13-widelands:src/logic/map_objects/description_manager.cc:132-180`、`18-cataclysm-dda:src/init.cpp:567`）。**建议：`base → 官方 overrides → mods（依赖深度 + mod_id 自然序）→ interactions → 用户本地覆盖`，每层排序键写死并进 `data_hash`。**
6. **校验要分层、全量收集、带位置与修复建议。** RimWorld 的 `ConfigErrors()` 证明“把范围/必填校验写在内容类里”能把错误在启动期抛给作者，但它的“所有 Def 合并成一个大 XML 文档”会让一处缺标签级联成满屏红错（W-10/W-13）；CDDA 的 `report_unvisited` 把“写了但代码没读的字段”变成启动期告警（`18-cataclysm-dda:src/flexbuffer_json.cpp:14,249`）；SS14 的 `Content.YAMLLinter` 直接起 server/client 实例校验（`Content.YAMLLinter/Program.cs:81-110`）；worldbox-mcp 给未知资产 ID 附 Levenshtein `did_you_mean`（`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:23,146-147`）。**建议 V0–V6 七级门禁 + `E0xxx` 错误码 + `file:line:col` + `path` + `suggestion` + JSON 输出。**
7. **代码生成要克制：只生成“稳定且值得编译期约束”的东西。** DF-structures 一份 XML 生成 C++ 布局/反射/Lua 元数据/`find(id)` 二分（`36-df-structures:StructType.pm:72-100`、`StructFields.pm`）；NeoForge 用 Codec/Registry 在注册期绑定类型；LDtk 直接发布 `JSON_SCHEMA.json` + QuickType 文件（W-31）；但 CDDA 模板魔法使编译错误难读、SS14 继承链过长难查“字段哪来的”（`reports/18-cataclysm-dda/SUMMARY.md`、`research-multiplayer-mod-llm.md` §3.2.1）。**建议生成：ID 常量/newtype、JSON Schema、Markdown/CSV 字段参考、本地化键清单；不生成整份 Rust 数据模型，也不把运行时数据编进二进制（Mod 必须可动态加载）。**
8. **“数百种生物 × 数万条规则”靠的是编译期展开 + 稠密索引 + 稀疏交互，而不是运行时字符串匹配。** `research-content-creature-rules.md` §3.5 已给出“约 1,000 条手写规则 → 1.6 万–3.3 万条编译后可求值规则”的估算；本文补上承载结构：`ContentDb`（不可变 `Arc`）+ 按稳定 ID 排序后分配的 `u16/u32` 稠密索引 + 标签倒排位集 + 按 trigger 排序的扁平 `CompiledRule` 数组 + `DataRevision` 键控的派生缓存。**稳定 ID 决定排序，排序决定索引，索引决定内容哈希的跨平台确定性。**
9. **沙箱的最强形态是“数据里没有代码”。** SS14 下载服务器内容时用“IL 可验证性 + 成员白名单”做程序集级沙箱（W-02）；CDDA/Factorio/RimWorld 的 Mod 数据本身不可执行，行为只能组合宿主预定义 Effect/条件；Widelands 的 Lua 只做定义与少数脚本且标准库被裁剪；NeoModLoader 的运行时 Roslyn 编译 + publicized 私有成员访问是“闭源宿主不得已”的反面教材（`31-neomodloader:NeoModLoader.csproj:73-75`、`services/ModCompileLoadService.cs:1051-1071`）。**与 C-04 一致：数据 Mod 零代码；脚本只在 I-01 的受控钩子面里跑，且脚本能注册的“新工作/事件/节点类型”也必须在 RON 元数据里声明并由内容校验器校验。**
10. **工具链的优先级：校验器/CLI/文档生成 > 表格式导入导出 > 游戏内检查器 > 可视化编辑器。** Godot 的 Inspector 能直接编辑 `Resource`、Unity 的 `ScriptableObject`+`CreateAssetMenu` 是引擎内编辑器的标杆（W-27/W-28），但都建立在“类型稳定 + 引擎内建序列化”之上；LDtk/Tiled/Aseprite 的外部工具路线（JSON Schema、JSON Map Format、CLI 导出）更适合本项目的美术/地图侧（W-31/W-32/W-33）。**建议 P0 做文本 + CLI + JSON Schema；P1 做 CSV 单向导入、本地化检查、调试检查器；P2 再谈独立可视化编辑器。**

---

## 1. 问题界定：I-03 要补的到底是什么

### 1.1 内容 API 的八个能力面

“完备的内容 API 体系”在工程上可拆成八个相互约束的能力面，本文按此逐一取证：

| # | 能力面 | 关键问题 | 失败症状 |
|---|---|---|---|
| A | Schema 定义 | 字段/类型/默认值/单位/范围写在哪？谁是单一事实源？ | 文档与代码两套、字段写了没人读 |
| B | 继承/覆盖/补丁 | 多父？列表是替换还是追加？补丁目标不存在怎么办？ | Mod 互相覆盖、顺序敏感、字段来源不明 |
| C | 校验与报错 | 语法/类型/引用/语义/平衡各在哪一层？报错能否定位到行列并给建议？ | 启动崩溃、运行时空指针、作者靠猜 |
| D | 版本化与迁移 | schema/API/存档/游戏版本如何独立演进？旧档与旧 Mod 怎么办？ | 静默兼容、旧档坏掉、Mod 一更新全废 |
| E | 热重载与确定性 | 什么能热改？缓存如何失效？如何不破坏回放/联机？ | 改了不生效、旧引用悬空、回放分叉 |
| F | 代码与文档生成 | 生成什么、从什么生成、如何防止生成物过期？ | 手写常量漂移、文档过时 |
| G | 工具链 | 编辑器、lint、导入导出、本地化、资源清单、内容测试 | 策划改 CSV 程序员手抄、缺图缺键到运行期才炸 |
| H | Mod 内容扩展 API | 清单/依赖/加载顺序/冲突/命名空间/沙箱/信任 | Mod 冲突无解、恶意或失控 Mod 拖垮宿主 |

### 1.2 既有研究覆盖矩阵与本文增量

| 能力面 | `research-content-creature-rules.md`（已覆盖） | `research-multiplayer-mod-llm.md` §3（已覆盖） | 本文补足（API/工程层） |
|---|---|---|---|
| A Schema | `CreatureDef` 定义头 + 12 组字段表（§2.1–2.2）、RON 主格式论证（§2.3） | 未展开（只给目录与 `validate()` 清单） | “Rust 类型即 SSOT”的证据链；字段消费审计；单位/范围 newtype；schema 生成（schemars）；各体系 schema 定义方式横向对比 |
| B 继承/补丁 | `extends/patch/tags/variants` 合并语义 5 条（§2.1） | 操作语义表（Replace/Merge/Append/Prepend/Remove/Relative/When/New，§3.2.3） | 四家先例的精确语义差异（SS14 partial 的 `!Clear`/`!CombineIndex`/组件字典；CDDA deferred/finalize；RimWorld XPath；Factorio 三轮与改动历史）；补丁代数与 provenance |
| C 校验/报错 | L1/L2/L3 三层门禁（§6.6） | 校验清单 8 项 + `--mods.lax` | V0–V6 七级分层；错误结构体/错误码/`did_you_mean`；全量收集与级联错误反例；未读字段审计的实现路径；平衡 lint 与覆盖报告 |
| D 版本化/迁移 | `content_hash`、`migration.ron` 一笔带过（CR-20） | 四层版本兼容表（§3.5.1） | 四条版本轴的正交设计；Minecraft 125/98 个 pack 版本实证；Factorio migrations/`factorio_version`；SS14 `migration.yml`；迁移在 AST 层做还是类型层做；迁移链测试 |
| E 热重载 | “仅新世界生效”（OQ-04） | 三档表（NewWorldOnly/SafeFields/RestartRequired） | 热重载机制细节（watcher/防抖/`ArcSwap`/`DataRevision`/缓存失效/`HotDiff` 判定）；SS14/Minecraft/Bevy/Factorio/Widelands 对照；回放与联机处理 |
| F 生成 | 未覆盖 | 未覆盖 | DF IDL、LDtk JSON Schema+QuickType、NeoForge Codec/Registry、schemars/typify 的取舍；生成物清单与 `--check` 门禁 |
| G 工具链 | 制作管线 8 步（§6.7）、三组测试与 smoke（§6.6） | 调试桥/UI 扩展点（§3.6） | CLI 子命令面；CSV/TOML/JSON 单向导出导入；Fluent/JSON/cfg 本地化对比；atlas/音频/图标清单；`insta`/`proptest`/fuzz/迁移夹具；LDtk/Tiled/Aseprite |
| H Mod API | 未覆盖 | 清单、依赖闭包、事务启用、补丁、热重载、存档 `mod_data`、沙箱、信任分级（§3.2–3.5） | 叠加顺序的排序键与冲突检测算法；namespace/ID 不可变规则；`mod.ron` 与 I-01 脚本清单合一；跨项目“冲突可解释性”证据 |

### 1.3 与 I-01、MM 研究及已裁决约束的边界

- **C-04（已冻结）**：脚本只扩展四类（条件纯函数 / 权重数据 / 事务 Effect 回调 / 元数据注册）；每 tick 核心循环不调脚本；不得直接改世界或持实体引用；宿主提供只读快照、派生 RNG、限时/限调用沙箱、错误告警与降级；脚本 VM 只做离线评估。**I-03 不得越过这条线定义“脚本能做什么”；I-03 负责的是“内容数据是什么、如何加载/校验/版本化/生成/工具化”，以及给 I-01 提供只读的 `ContentDb` 视图与“元数据注册”的 schema 校验。**
- **I-01 的接口草案**（`synthesis/ideas/I-01-scriptable-creature-api/exploration.md` §4.4）：`BehaviorHost`、`WorldView`、`ScriptDef`（含 `content_hash`/`abi`/`hooks`/`apply_to`/`budget`/`capabilities`）与 `wb_script` 独立 crate。**边界划分见本文 §7**：`mod.ron` 是同一个清单，`scripts:` 段由 I-01 解释，`content/patches:` 段由 I-03 解释；`apply_to` 选择器引用的物种/标签 ID 由 I-03 的选择器校验器验证。
- **MM-06/MM-09**：`research-multiplayer-mod-llm.md` 建议在 02 章 Workspace 增加 `wb_api/wb_mod/wb_script/wb_net/wb_narrative`，并把 `wb_data::validate()` 定位为加载管线 stage 4。**本文建议把 `wb_data` 升级为 `wb_content`（类型/schema/编译/校验/索引/哈希），`wb_mod` 作为其上的目录/清单/依赖/热重载/诊断层；若主进程希望少改名，可保留 `wb_data` 为 `wb_content` 的 re-export 别名。**
- **草案 02 §7 现状**：`wb_data` 只写了 `Species(...)` 一个 RON 片段、`validate()` 四条与“热重载只影响新世界”；§8 工具链表只有 `fmt/clippy/test/replay/bench/map-preview`。**本文 §5 给出可施工的 crate 结构、API 边界、目录分层、命令面与规模组织。**

### 1.4 术语口径（与 `TERMINOLOGY_GLOSSARY.md` 对齐，不另造同义词）

| 术语 | 本文用法 | 不混用 |
|---|---|---|
| 内容（content） | 一切由数据定义的静态定义：生物/群系/物品/建筑/科技/规则/事件/UI/本地化/资源清单 | 不把运行期世界状态叫内容 |
| 定义（definition / def） | 一个带稳定 ID 的内容对象（如 `CreatureDef`） | 不叫“资产”（asset 专指美术/音频文件） |
| 覆盖（override） | 同 ID 整条替换（需显式声明） | 与“补丁（patch）”区分 |
| 补丁（patch） | 按路径/字段对既有定义做局部修改的操作列表 | 不叫“Mod” |
| 内容包 / 数据包（data pack） | 一次加载的目录集合（官方 base、DLC、Mod） | — |
| `ContentId` / 稳定 ID | 源文件里的 `namespace:local_id` 字符串，跨存档/事件/Mod 不变 | 不是数组下标，不是指针 |
| 稠密索引（dense index） | 加载期按稳定 ID 排序后分配的 `u16/u32` 运行期下标 | 不入存档、不进网络协议 |
| `data_hash` | 解析+合并+展开+规范化后的内容哈希（决定模拟语义） | 与 `source_hash`（原始文件字节）区分 |
| `rule_hash` | `data_hash` + 模拟内核版本 + 核心常量 + 脚本字节码哈希 | 用于回放/联机握手 |
| `schema_version` | 内容文件格式版本（整数，破坏性变更 +1） | 不是 Mod 版本，不是 API semver |
| `api_version` | 面向 Mod/脚本作者的稳定 API 版本（semver 范围） | 不是游戏版本 |
| `DataRevision` | 运行期每次成功换包递增的单调整数，用于缓存失效 | 不是 `data_hash` |

---

## 2. 成熟数据驱动内容体系对比（14 个内容/Mod 体系 + 3 个工具链样本）

### 2.0 总表

| 项目 | schema 定义方式 | 继承/覆盖/补丁 | 校验/报错体验 | 热重载 | 版本迁移 | 文档/编辑器工具 |
|---|---|---|---|---|---|---|
| **SS14** | C# 原型类/组件字段 + YAML 数据；`IPrototypeManager` 注册表 | 多父 `Parents`、`abstract`、`partial`（`!Partial`/`!Clear`/`!CombineIndex`/`!PartialOnly`，组件字典增删改）[W-01] | `ValidateDirectory`（返回 `ErrorNode` 集合）、`ValidateStaticFields`、`Content.YAMLLinter` 起真实 server/client [W-01]；沙箱 IL 白名单 [W-02] | `PrototypesReloaded` 事件 + `ReloadPrototypes`，缓存需订阅失效（`PrototypeManager.cs:341-369`） | `migration.yml` 旧 ID→新 ID/`null` 删除（1,184 行）；`MapFormatVersion` | `Docs.xml` 原型文档；Fluent `.ftl` 1,250 文件 [W-05]；content manifests [W-03]；`[DataDefinition]` 序列化 [W-04] |
| **CDDA** | C++ 类 + `generic_factory<T>`（`vector<T>` + `id→idx` + `abstracts`）；JSON 数据 | `copy-from`（可 `abstract`）+ `extend/delete/relative/proportional`；父缺失进 `deferred` 重试；`finalize()` | 启动期未读字段审计 `report_unvisited`；`finalize` 交叉校验；`doc/JSON/` 44 份文档 | 无运行期热重载（`finalize` 后只读） | 存档版本号 + 有限旧版读取分支 + 数据编号迁移 | `doc/JSON/*.md`（MONSTERS、EFFECT_ON_CONDITION 等）；`MODDING.md` |
| **Widelands** | Lua 两阶段：`register.lua` 登记名/属性，`init.lua` 首次用时懒加载；`DescriptionManager` | Add-on `preload.lua`/`postload.lua` + `modify_unit`；`__skip_if_exists`/`__replace_if_exists`（仅 add-on）；后加载者胜 | `GameDataError` 带对象名；`regression_test.py` 无头场景回归；Lua 标准库裁剪 | 无（`modify_unit` 后不重算依赖缓存是反例） | 无 schema 版本（Add-on `sync_safe` 控制联机） | 生产程序 DSL（`consume=/produce=/callworker=`）；Sphinx 文档（有漂移） |
| **Minecraft**（含 NeoForge） | Java `Codec`/`RecordCodecBuilder` + `DataResult` 错误；`Registry` 注册表；资源/数据包 JSON [W-19/W-22] | 数据包按顺序叠加；`filter`/`overlays` 子包；标签、DataMap 对既有注册表项挂数据 [W-16/W-18] | `DataResult` 带部分结果与错误；`/reload` 重读；无统一跨引用静态校验（靠 loader 与测试） | `PreparableReloadListener` 在换包/`/reload` 时整体重读 [W-17]；资源包 `F3+T` | `pack_format`：`data_pack_version` 与 `resource_pack_version` 独立递增（1.14 的 4 → 26.4 的 129/104）[W-23]；DataFixer 体系 | 数据生成器（runData）产出 JSON；`assets/<ns>/lang/*.json` [W-20]；模型 datagen [W-21]；LDtk 式外部 schema（见工具链） |
| **Factorio** | Lua 原型表：`type` + `name` + 属性；抽象原型与类型继承树 [W-08] | `data.lua` → `data-updates.lua` → `data-final-fixes.lua` 三轮；按依赖链深度 + 内部名自然序；记录“哪个 Mod 改了哪个原型” [W-06] | 缺属性给默认或报错并指明缺什么；多余属性忽略；启动阶段 Lua 错误带日志 | 原型阶段仅启动时跑；运行期 `data` 不可访问 [W-06] | `migrations/` 目录；`on_init`/`on_load`/`on_configuration_changed`；`factorio_version` 只匹配一个主版本 [W-06/W-07] | `info.json` 依赖前缀 `! ? + (?) ~` 与版本比较符 [W-07]；Mod Portal API [W-09]；`locale/*.cfg` |
| **RimWorld** | C# `Def` 子类字段 + XML；`defName` | `Name`/`ParentName`/`Abstract`（`Inherit="False"` 阻断）；XPath `PatchOperation*`（Add/Insert/Remove/Replace/Attribute*/AddModExtension/SetName/Sequence/FindMod/Conditional/Test）[W-10/W-11] | `ConfigErrors()` 虚拟方法逐项 yield 错误 [W-13]；所有 Def 合并成一个大 XML 文档，缺标签会级联报错 [W-10] | 无（重启加载） | `*ByVersion` 字段；`MayRequire`/`MayRequireAnyOf` 条件加载 [W-12/W-14] | 社区 Wiki 教程；无官方 schema；同 `defName` 后加载者胜 [W-15] |
| **Godot** | `Resource` 脚本类（`class_name` + `@export`）；属性即 schema [W-27] | 脚本继承（`extends Resource`）；子资源递归序列化 | 编辑器 Inspector 即时显示/校验类型；运行时 `ResourceLoader` 错误 | 编辑器内保存即生效；导出后二进制 `.res` | 无内建迁移（脚本 `_init` 默认值需谨慎） | Inspector 即编辑器；`.tres` 文本（可 diff）/`.res` 二进制 [W-27] |
| **Unity** | `ScriptableObject` 子类 + `[CreateAssetMenu]`；`[SerializeField]` [W-28] | 资产引用/嵌套；Prefab 变体（非本文重点） | Inspector 校验；无统一内容 lint | 编辑器内可改；构建后只读 | 无内建（Addressables 管打包/寻址） | Inspector；Addressables 地址/依赖/内存管理/Profiler [W-29] |
| **Bevy** | Rust 类型 `#[derive(Asset, Reflect)]` + `AssetLoader`/`RonLoader` [W-24/W-26] | 无内建继承；靠 `AssetServer` 加载与 `Handle` 共享；processed asset 管线（saver/transformer） | `AssetLoader` 返回错误；`AssetEvent` 通知加载/变更 | `file_watcher` feature + `AssetServer::watch_for_changes_override`；改文件即重载并触发 `AssetEvent` [W-24/W-25] | 无内建（靠 serde 默认值/自定义迁移） | Rustdoc；无内建编辑器（可配 `bevy_common_assets`/`leafwing_manifest`，W-34） |
| **DF / df-structures / DFHack** | XML IDL（129 文件 6.5 万行）→ XSLT → Perl 代码生成 C++ 布局/反射/`find(id)`/Lua 元数据；`data-definition.xsd` [W 无，源码] | 字段顺序即布局；`since` 标注版本；无内容继承（raws 由 DF 自身加载） | XSD + CI 尺寸 diff（`compare-sizes.py`）；Lua 钩子计数 16384；DFHack 轮询式事件有启发式误报 | 无（DF 闭源内存态） | `symbols.xml` 按版本/平台；`save_version`/`loadversion` | `SYNTAX.rst`、XML 注释即知识库；生成器零错门禁 |
| **KeeperRL** | C++ `serialize()` 同时服务文本 `PrettyInputArchive` 与 cereal 二进制；`Def…End` 宏 | `inherit`/`append`；按目录叠加 Mod；80+ `Effect` 组合子 | `KeyVerifier` 键校验 + 交叉引用检查；文本 archive 记行/列（`pretty_archive.cpp:8-12,255-258`） | 无 | `save_version=8104`（`appconfig.txt`） | 文本配置即文档；无 schema 生成 |
| **NeoModLoader**（Mod 宿主） | C# 程序集 + `ModDeclare` 清单；运行时 Roslyn 编译 | 依赖图三色 DFS + 事务式启用计划；资源树覆盖 `Resources.Load/LoadAll`；`AssetLinker` 反射链接 | 编译缓存环境签名；补丁回查 `Harmony.GetPatchInfo`（逐鹿） | `[Hotfixable]` 方法级 IL 重载（Mono.Cecil + DynamicMethod + Detour） | `SerializedCustomData{ModId,DataVersion,Data}` 入宿主存档；`ModConfig` schema/state 合并 | Mod Hub/工坊；新下载默认禁用 |
| **worldbox-mcp**（外部调试桥） | 反射 `AssetLibrary<T>` 模板库 + `CoreSystemManager` 活体两层 | 无（只读发现 + 三原语动作） | `UNKNOWN_ASSET` + Levenshtein `did_you_mean`；`capabilities` 自省 | 无 | 依赖钉死宿主版本；兼容矩阵区分真机验证 | 29 工具/6 类；`docs/game-api-notes.md` 逐字段反编译笔记 |
| **ZhuluRebuild**（大型 Mod） | 强类型 POCO 快照分区（25 个 `ISnapshotSection`）；JSON 配置 | Harmony 补丁登记/屏蔽/回查；`ModifierPipeline` `(base+ΣAdd)×ΠMult` | 补丁登记测试强制“每个补丁类都登记”；快照自检；约 570 处空 catch 是反例 | 无（重开生效） | 快照 v5 + `world_id` 防串档 + 原子写/三代备份 + v<5 硬切 | 纯函数规则 + `MainReason/DetailedFormula` 可解释 UI |
| **LDtk / Tiled / Aseprite**（工具链） | LDtk 发布 `JSON_SCHEMA.json`/`MINIMAL_JSON_SCHEMA.json` + QuickType；Tiled JSON Map Format 1.12.2；Aseprite CLI `--data` JSON [W-31/W-32/W-33] | 无（编辑器导出） | JSON Schema 可接 IDE 校验；LDtk 列“planned deprecations” | LDtk 编辑器内改、游戏侧重载 | LDtk JSON 版本 1.5.3（有弃用计划） | 外部可视化编辑器 + 脚本（Aseprite `--script`、Tiled 脚本） |

### 2.1 SS14：多父继承 + partial + 校验器 + 热重载事件 + 程序集沙箱

- **schema 与继承**：`EntityPrototype` 的 `ID`、`Parents`（`EntityPrototype.cs:46,145`）、`Abstract`（`:150`）构成多根继承图；组件字段由 C# 组件类定义，YAML 只写值。加载时预编译 `EntitySpawnPlan`，地图存档只写与原型不同的字段（`reports/14-space-station-14/SUMMARY.md`）。
- **partial 原型**（W-01）：`Resources/PartialPrototypes/partialPrototypes.yml` 列出 partial 目录；YAML 节点按类型处理（mapping/sequence/value），`!Clear` 清空、`!CombineIndex:0` 按索引合并、`!PartialOnly` 在原定义不存在时不生成新原型、`!Partial:0` 强制 partial；**组件列表在内部按字典处理**，因此可 `- type: X` 删除、追加或改字段（`int: 1` 会“改值，不存在则添加组件”）。`IPrototypeManager.PartialFile/PartialDirectory(path, index)` 用索引决定多个 fork 的 partial 应用顺序（小索引先）；`ValidateDirectory(path, partialNoOriginalError)` 可把“孤儿 partial”升级为错误，默认 `false`（W-01；`IPrototypeManager.cs:424,592,784`）。**启发：补丁是“内容包的一等公民”，且多来源叠加需要显式索引/顺序。**
- **校验**：`Content.YAMLLinter` 启动真实 server 与 client 两个实例，分别 `ValidateDirectory("/EnginePrototypes")`、`ValidateDirectory("/Prototypes")`，再 `ValidateStaticFields(prototypes)` 检查静态字段引用（`Content.YAMLLinter/Program.cs:81-110`）。`ValidateDirectory` 返回 `Dictionary<string, HashSet<ErrorNode>>`，即**收集全部错误而非遇一即停**（`IPrototypeManager.cs:419-439`）。
- **热重载**：`PrototypeManager.ReloadPrototypes(modified, removed, throwOnError)` 支持按文件集合重载（`PrototypeManager.cs:341-369`），并触发 `PrototypesReloaded`；`_hasEverBeenReloaded` 记录首次重载（`:53`）。先例的代价是“所有依赖原型的缓存都必须订阅失效”，漏一个就出现旧引用。
- **迁移**：`Resources/migration.yml` 是旧实体 ID→新 ID 的字典，`null` 表示删除，用于让旧地图无需手改即可加载（1,184 行，`Resources/migration.yml:1-12`）。这是**“ID 重命名/删除 = 迁移表”**的最简成熟形态。
- **文档与本地化**：`Docs.xml` 用 XML 注释写明“Prototypes should never be mutated at runtime”（`RobustToolbox/Robust.Shared/Prototypes/Docs.xml`）；Fluent `.ftl` 1,250 个文件，`name: reagent-name-*` 键约定（W-05；`research-content-creature-rules.md` §2.6）。
- **沙箱与清单**：`manifest.yml` 在引擎加载代码前声明 modules/assemblyPrefix/clientAssemblies 等（W-03）；沙箱在程序集加载前检查可验证 IL 并对照成员白名单，禁止 `System.Activator` 等（W-02）。**这是“宿主允许下载内容代码”时的最强工程答案；本项目数据 Mod 不需要走到这一步，脚本走 I-01 的 WASM/Rhai 路线。**

### 2.2 CDDA：generic_factory + deferred/finalize + 未读字段审计

- **统一工厂**：`generic_factory<T>` 维护 `vector<T> list`、`id→idx` 映射与 `abstracts`；`string_id` 内联缓存整数下标并带版本号失效（`18-cataclysm-dda:src/generic_factory.h:139-584`；`reports/18-cataclysm-dda/SUMMARY.md`）。**运行期用稠密下标、源文件用字符串 ID** 的做法与本文 §5 建议一致。
- **继承与延迟**：`copy-from` 找不到 abstract 时把对象压入 `deferred`（`generic_factory.h:246-263`），`finalize()` 再 `load_deferred` 并调用对象 `finalize()`（`:418-429`）。这让文件声明顺序不敏感，但最坏会反复解析（`research-multiplayer-mod-llm.md` §3.2.1 的代价评估）。
- **补丁指令**：`extend/delete/relative/proportional` 及对未读字段的告警（`generic_factory.h:658-671`）；“mandatory 字段禁用 relative/proportional”这类细则也写在代码里。
- **审计**：`JsonObject::report_unvisited()` 在字段未被读取时告警（`flexbuffer_json.cpp:14,249`），把“拼写错误/废弃字段”变成启动期可见问题；`doc/JSON/` 有 44 份按主题拆分的文档（MONSTERS、EFFECT_ON_CONDITION、ITEM 等），说明**文档可以按内容域拆文件并与校验器同源**。
- **Mod 交互补丁**：`init.cpp:567` 把 `mod_interactions` 作为最后加载的独立目录处理（两阶段：主数据 → 交互补丁），解决“Mod A 想改 Mod B 的内容”的时序问题。
- **热重载**：无；`finalize` 后只读。**代价**：改内容必须重启，但换来极低的运行期复杂度。

### 2.3 Widelands：两阶段注册表 + 懒加载 + Add-on 两个钩子点 + 受限 Lua

- **注册与加载分离**：`register.lua` 只登记名字/属性，`init.lua` 首次需要时才加载（`13-widelands:src/logic/map_objects/description_manager.cc:102,132,246,268`；`reports/13-widelands/DEEP_DIVE_economy_lua_network_SUMMARY.md` 发现 5）。`DescriptionManager` 有循环依赖检测与“注册时检查属性”的逻辑（`:132-180`）。
- **Add-on 钩子**：`preload.lua` 在所有描述注册前改环境/常量（`descriptions.cc:84`），`postload.lua` 在全部加载后调 `modify_unit`（`editor_game_base.cc:324`；`lua_root.cc:943-960`）；`__skip_if_exists` 与 `__replace_if_exists` 互斥且只允许 add-on 使用（`description_manager.cc:137-158`）；`sync_safe` 决定联机/回放是否接受该 add-on（`addons.cc:502`）。
- **教训**：`modify_unit` 之后不重算依赖缓存（`reports/13-widelands/DEEP_DIVE_economy_lua_network_SUMMARY.md`）；后加载者胜、无冲突解决；Lua 只做定义与少量脚本，热点在 C++ 的 `ProductionProgram`（`production_program.cc:1163-1225` 的 `consume=/produce=` 语法解析）。
- **工具链**：`regression_test.py` 用随机 homedir 无头跑场景 Lua 并支持存档-重启读档循环（`reports/13-widelands/SUMMARY.md`）。**这是“内容/场景测试 = 无头运行 + 隔离目录 + 失败升级”的范本。**

### 2.4 Minecraft（数据包/资源包 + NeoForge 文档）：版本化 pack_format、Codec、ReloadListener、DataMap

> 说明：`minecraft.wiki` 对本次抓取返回 403（Cloudflare），因此以 NeoForge 官方文档（W-16–W-22）、`misode/mcmeta` 的版本汇总 JSON（W-23）与官方示例为证据；Minecraft 原版概念与 NeoForge 文档交叉一致。

- **Schema/编解码**：Minecraft 用 `Codec`（`RecordCodecBuilder`）定义数据对象的序列化/反序列化，`DataResult` 同时携带结果或错误（含 `PartialResult`），`RegistryOps` 提供注册表查找（W-19）。**schema 在 Java 类型里，数据在 JSON 里，错误是值而不是异常**——这与 Rust `serde` + `Result` 同构。
- **资源/数据包元数据**：`pack.mcmeta` 的 section 由 `MetadataSectionType` 定义：`pack`（pack 信息）、`features`（实验性特性）、`filter`（过滤后续包的文件）、`overlays`（按条件叠加子包）、`language`（额外语言，仅资源包）（W-16）。`overlays`/`filter` 是**“包内再分层”**的官方机制。
- **重载**：`PreparableReloadListener` 在资源/数据包重载时被调用，读入新内容并持有到下次重载；客户端触发点包括换资源包、加入服务器、`F3+T`、`/reload`，服务端为启动与 `/reload`（W-17）。**注意其提醒：离开世界后旧数据会过期，可能内存泄漏**——热重载/重载必须有生命周期边界。
- **DataMap**：`DataMapType` 允许在不修改注册表对象类的情况下，为 `Item` 等注册表项挂载额外 JSON 数据（`data_maps/item/example_data.json`），并用 `Codec` 校验条目（W-18）。**这是“给既有内容附加数据”的扩展点，等价于本项目的 `overrides`/`patches` 之外的一种“旁挂表”。**
- **本地化**：`assets/<modid>/lang/<language>.json` 是“翻译键→文本”的扁平 JSON（W-20），简单但缺复数/选择/占位符能力（对比 SS14 的 Fluent，见 §4.4）。
- **数据生成**：NeoForge 的 datagen 在构建期生成模型 JSON 等（W-21），`runData` 产物可进版本库/CI 检查。**“生成物入库 + CI 校验过期”是防漂移的通用手法。**
- **版本化**（W-23）：`mcmeta` 汇总的 478 条版本记录中，`data_pack_version` 与 `resource_pack_version` 从 1.14 的 4 起步，分别演化出 125 与 98 个不同值；最新稳定版 26.4（2026-12-08）为 129/104，同时有 `data_pack_version_minor`/`resource_pack_version_minor`；`data_version`（存档数据版本）独立递增（26.4 = 5136）。**三种版本各自独立**：内容包格式、资源包格式、存档数据格式。这对本项目的直接映射是：`CONTENT_SCHEMA_VERSION`、`PRESENTATION_SCHEMA_VERSION`（可选）、`SAVE_FORMAT_VERSION` 分开。

### 2.5 Factorio：原型类型树 + 三阶段数据轮 + 依赖排序 + migrations

- **原型与继承**（W-08）：每个原型有 `type` 与 `name`；抽象原型（`abstract`）不能直接创建，只作为可继承的基类；“Prototypes rely on multiple levels of inheritance, which can be visualized as a tree.” 属性由类型树决定；游戏不认识的属性直接忽略，缺失属性回退默认值或报错说明缺什么。**注意：Factorio 的继承是“类型级”的，不是每个实例写 `extends`；实例级复用靠 `data.raw` 拷贝/修改。**
- **数据阶段**（W-06）：启动时先 settings 阶段（`settings.lua`/`-updates`/`-final-fixes`），再 prototype 阶段（`data.lua`/`data-updates.lua`/`data-final-fixes.lua`）。每个阶段建一个共享 Lua state，按“所有 Mod 跑 `stage.lua` → 所有 Mod 跑 `stage-updates.lua` → 所有 Mod 跑 `stage-final-fixes.lua`”三轮执行；**每一轮都让每个 Mod 有机会改其他 Mod 的原型，而不必靠依赖声明**。游戏跟踪并记录“哪个 Mod 改了哪个原型”的历史。阶段结束丢弃共享 state，未识别的属性被丢弃。运行期（control 阶段）原型不可改、`data` 全局不可访问。
- **排序**（W-06/W-07）：先按依赖链深度（浅者在前），同深度按内部名自然序；`info.json` 的 `dependencies` 支持前缀：无前缀=硬依赖、`?`=可选、`+`=推荐、`(?)`=隐藏可选、`~`=不影响加载顺序的依赖、`!`=不兼容，并支持 `< <= = >= >` 版本比较（不兼容项忽略版本）。`factorio_version` 只允许匹配一个主版本（如 `2.1`）。
- **迁移**（W-06/W-07）：`migrations/` 目录放迁移文件，处理 Mod 版本/游戏版本间的原型与数据结构变化；control 阶段按“是否新 Mod→`on_init` 后迁移”“是否配置变化（游戏/Mod 版本、增删 Mod、启动设置、原型增删、应用过迁移）→`on_configuration_changed`”分支；多人加入者跳过迁移，只跑 `control.lua` 与 `on_load()` 以保证状态一致。**“迁移只在特定时机跑一次 + 配置变化检测”是存档迁移的完整状态机样本。**
- **Mod 门户**：Mod Portal API（W-09）承担发布/检索/版本分发；文档与运行时 API 分“Prototype / Runtime / Auxiliary”三册。

### 2.6 RimWorld：XML 继承 + XPath 补丁 + ConfigErrors + About.xml 顺序声明

- **XML 继承**（W-10）：`<ThingDef Abstract="True" Name="BaseWeapon">` 定义抽象父；`<ThingDef ParentName="BaseWeapon">` 继承；`Inherit="False"` 阻断某字段继承；子元素按名递归合并、`<li>` 追加（`06-rim-rs` 的独立实现也复刻了这套语义，`research-content-creature-rules.md` §2.1 引用 `06-rim-rs:crates/rimworld_defs/src/inherit.rs:39-131`）。`Name` 全局命名空间——重定义核心抽象是常见兼容事故（W-10）。
- **补丁**（W-11）：`Patches/*.xml` 的 `<Patch>` 根下是 `PatchOperation*`，用 XPath 定位 `Defs/ThingDef[defName="Wall"]/statBases`；支持 `Add/Insert/Remove/Replace/AttributeAdd/AttributeSet/AttributeRemove/AddModExtension/SetName/Sequence/FindMod/Conditional/Test`，以及 `MayRequire`；`<success>Always</success>` 会吞掉合法错误、让 Sequence 难调试（W-11 明确标注为过时用法）。**教训：补丁的“失败策略”必须可配且默认报错。**
- **校验**（W-13）：`Def.ConfigErrors()` 返回 `IEnumerable<string>`，基类检查 `defName` 等，子类 yield 自己的范围/必填错误；启动时汇总为红色错误。**问题**：所有 Def 被合并成一个巨大 XML 文档解析，一处标签未闭合会让全部内容不可读（W-10）。**启发：按文件解析、错误隔离、带文件/行号，绝不合并成单文档。**
- **加载顺序**（W-12）：`About.xml` 的 `modDependencies`、`loadBefore`/`loadAfter`（只警告）、`forceLoadBefore`/`forceLoadAfter`（强制）、`incompatibleWith`，且都有 `*ByVersion` 变体；同 `defName` 冲突时后加载者胜（W-15）。**启发：把“建议顺序”和“强制顺序”分开，并允许按游戏版本声明。**
- **条件加载**（W-14）：`MayRequire="Ludeon.RimWorld.Royalty,Ludeon.RimWorld.Ideology"`、`MayRequireAnyOf` 可写在节点/列表项/Def 引用上——**在数据文件内声明“仅当某 Mod 存在时生效”**，与 MM 研究的 `When(HasMod(...))` 补丁条件同构。

### 2.7 Godot 与 Unity：引擎内建对象/资源模型

- **Godot `Resource`**（W-27）：自定义资源 = `extends Resource` 的脚本 + `@export` 属性 + `class_name`；Inspector 自动渲染并编辑；`.tres` 文本可进版本控制，导出时转 `.res` 二进制；支持子资源递归序列化；可定义常量、方法（getter/setter 封装）、信号；文档明确建议“每个参数给默认值，否则 Inspector 创建/编辑会出问题”。**这是“类型即 schema + 引擎即编辑器”的极限形态；代价是数据与引擎运行时强绑定，不适合无头模拟内核与跨语言 Mod 工具。**
- **Unity `ScriptableObject`**（W-28）：`[CreateAssetMenu]` 子类作为数据容器，编辑期/运行期可存为 Asset；部署构建中不能用它保存数据，只能用编辑期产出的资产；Addressables（W-29）负责地址寻址、依赖管理、内存引用计数、本地/远程打包与 Profiler。**启发：内容的“定义”与“打包/分发/寻址”是两层；本项目对应 `ContentDb`（定义）与 `assets/manifest`+`content_hash`（分发）。**

### 2.8 Bevy：Asset trait + RonLoader + 热重载 + processed asset

- **类型与加载**（W-24）：`Asset` trait + `#[derive(Asset, Reflect)]`；`AssetServer` 把加载结果存入 `Assets<T>`，`Handle<T>` 是 ID 式引用；`AssetLoader` 把字节转为内存类型，`AssetReader` 负责来源；内置 `RonLoader` 可加载任意 reflected 类型（W-26）。文档明确“`Handle` 不是强引用，资产可被卸载”。
- **热重载**（W-24/W-25）：开启 `file_watcher` feature（或运行时 `AssetPlugin.watch_for_changes_override`）后，文件变化被 `AssetServer` 检测并重载，修改对所有持有该 `Handle` 的实体生效，并发出 `AssetEvent`（W-26 示例用 `run_if(on_message::<AssetEvent<MyDataAsset>>)` 只在事件时更新）。**注意**：重载“修改资产数据”会同时影响所有句柄——对内容定义是优点，对实例状态是风险（本项目实例只存 `ContentId`，不存 `Handle` 到可变定义）。
- **processed asset**：`saver`/`transformer` 模块把作者资产转换为运行期格式并保存（W-24）。**对应本项目的“源 RON → 规范化/编译后的 `ContentDb` 或二进制缓存”。**
- **生态**：`bevy_common_assets`（0.18.0，JSON/YAML 等加载器）、`leafwing_manifest`（0.8.0，面向共享结构的游戏资产/清单管理）见 W-34。**本项目模拟内核不依赖 Bevy（草案 02 铁律），所以只能借鉴其“Handle/事件/热重载”设计，不能直接依赖 `bevy_asset` 做内容加载；`wb_app` 可把 `ContentDb` 镜像成 Bevy 资产。**

### 2.9 DF / df-structures / DFHack：XML IDL 代码生成 + CI 尺寸守护

- **单一 IDL → 多目标生成**：129 个 `df.*.xml`（65,398 行）描述 1,139 struct、960 class、672 enum、551 bitfield、14,435 enum-item、2,671 flag-bit、855 vmethod；`codegen.pl` 经 XSLT 两遍 lowering 生成 C++ 结构/虚表包装/反射字段表/按 ID 查找/Lua 元数据；`instance-vector`/`key-field` 自动生成 `find(id)` 二分（`36-df-structures:StructType.pm:72-100`、`StructFields.pm`、`codegen.pl:43-54`；`reports/36-df-structures/SUMMARY.md`）。
- **守护**：仓库自带 `data-definition.xsd`（对 IDL 本身做 schema 校验）；CI 做 schema、codegen、类型尺寸 PR diff（`compare-sizes.py`）；`symbols.xml` 按游戏版本/渠道/OS 给地址。**这是“schema 是一等公民、生成物零错、结构变更可见”的最完整样本。**
- **DFHack**：Lua 沙箱用 `lua_sethook(L, interrupt_hook, LUA_MASKCOUNT, 16384)` 做指令计数中断（`35-dfhack:library/LuaTools.cpp:509`）；文档写 256 而代码是 16384（`reports/35-dfhack/SUMMARY.md` 避坑 2）——**文档漂移的实证**。`EventManager` 对无回调的闭源循环用高水位 ID + 快照差分 + `freq` 节流推导事件，有启发式误报（`EventManager.cpp:557`）。**本项目应直接出版结构化 `Fact`，不要把轮询当主路径。**

### 2.10 KeeperRL：文本 DSL 与二进制存档同构 + KeyVerifier + 目录叠加

- **同一 `serialize()` 服务文本与二进制**：`PrettyInputArchive` 支持 `#` 注释、`Def…End` 宏、`inherit/append`；读入时记录 token 的 `line`/`column`，错误输出 `file:line: column`（`07-keeperrl:pretty_archive.cpp:8-12,255-258,378-436`）。**这证明“人类可读文本 + 行列级错误 + 与存档同构”在 C++ 里可行，Rust 更可行。**
- **校验**：`ContentFactory` 各 `read*` 函数都接收 `KeyVerifier*` 做键校验（`content_factory.cpp:62-307`），另有交叉引用检查；`check_serial.sh` 只比字段名集合，不能防顺序/条件漂移（`reports/07-keeperrl/SUMMARY.md`）。
- **Mod**：按目录叠加；无热重载；`save_version=8104`。**教训**：文本 DSL 的表达力适合“组合子（80+ Effect）”，但缺少 schema 生成与独立编辑器。

### 2.11 Mod 宿主与大型 Mod 的工程经验（NML / worldbox-mcp / Zhulu）

- **事务式启用计划**：`ModEnablePlan` 保存请求根/自动启用/计划启用/加载顺序/快照（`31-neomodloader:services/ModEnablePlan.cs:5-20`）；三色 DFS 检查环/互斥/缺失并拉起依赖，`CommitEnablePlan`/`RollbackEnablePlan`（`services/ModDepenSolveService.cs:84-109`）。**“先算计划、再提交/回滚”应成为 `wb_mod` 的标准接口。**
- **资源虚拟文件系统**：`ResourcesPatch` 用 `ResourceTree` + 对 `Resources.Load/LoadAll` 的 Harmony 补丁让 `GameResources` 覆盖宿主资源（`utils/ResourcesPatch.cs:15,158-247`）；`AssetLinker` 反射链接资产（`utils/AssetLinker.cs`）。**自研宿主应从第一天提供 `load(path)` 与资源清单，而不是让 Mod 补丁私有方法。**
- **配置 schema/state 合并**：`ModConfig` 以默认配置为 schema、用户配置只存值，类型变化宽松转换、越界夹取、原子保存（`api/ModConfig.cs:345-432`；`reports/31-neomodloader/SUMMARY.md`）。**与“定义层 vs 用户覆盖层”同构。**
- **外部调试桥的教训**（worldbox-mcp）：`AssetCatalog` 过滤 `$`/`_` 模板并给未知 ID 附 `did_you_mean`（`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:23,146-147`）；`capabilities` 自省；`docs/game-api-notes.md` 是逐字段反编译笔记；把“用户意图暂停”与“阻塞源”分开（`PauseSources`）；主线程调度器每帧 32 动作上限与排队 deadline（`Threading/MainThreadDispatcher.cs:94-116`）。**对本项目的调试 API：只读发现先行、错误带建议、能力自省、有界调用。**
- **大型 Mod 的治理**（Zhulu）：`ZhuluPatchRegistry` 统一登记/安装/隔离/汇总补丁，`patch_mask.txt` 支持不改代码二分屏蔽，`ZhuluCompatibilityReport` 用 `Harmony.GetPatchInfo` 回查真挂载（`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:25-27`、`Scripts/Core/ZhuluCompatibilityReport.cs:217`）；`ModifierPipeline` 用 `(base+ΣAdd)×ΠMult` 与写时复制 `AggSnapshot` 做 O(1) 预聚合（`Scripts/Gameplay/ModifierPipeline.cs:24-99`）；快照 v5 用 `ISnapshotSection` 注册 25 个分区、`world_id` 防串档、`File.Replace` 原子写（`Scripts/Persistence/ZhuluSaveSchema.cs:25-67`、`ZhuluSaveCore.cs:21,109-113`）。**对内容 API 的直接映射：补丁登记可回查、数值修正管道语义固定（与 Relative 补丁 `(base+add)*mul` 同构）、内容版本与存档 `world_id`/`data_hash` 绑定。**
