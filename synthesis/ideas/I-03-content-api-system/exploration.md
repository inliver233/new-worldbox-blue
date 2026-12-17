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
| **DF / df-structures / DFHack** | XML IDL（129 文件 6.5 万行）→ XSLT → Perl 代码生成 C++ 布局/反射/`find(id)`/Lua 元数据；`data-definition.xsd` | 字段顺序即布局；`since` 标注版本；无内容继承（raws 由 DF 自身加载） | XSD + CI 尺寸 diff（`compare-sizes.py`）；Lua 钩子计数 16384；DFHack 轮询式事件有启发式误报 | 无（DF 闭源内存态） | `symbols.xml` 按版本/平台；`save_version`/`loadversion` | `SYNTAX.rst`、XML 注释即知识库；生成器零错门禁 |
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

> 说明：`minecraft.wiki` 对本次抓取返回 403（Cloudflare），因此以 NeoForge 官方文档（W-16–W-22）、`misode/mcmeta` 的版本汇总 JSON（W-23）与官方示例为证据；NeoForge 文档与 Minecraft 原版机制一致的部分按文档表述，原版专属细节（如 DataFixer 内部）未直接抓取，相关句标 `[推断]`。

- **Schema/编解码**：Minecraft 用 `Codec`（`RecordCodecBuilder`）定义数据对象的序列化/反序列化，`DataResult` 同时携带结果或错误（含 `PartialResult`），`RegistryOps` 提供注册表查找（W-19）。**schema 在 Java 类型里，数据在 JSON 里，错误是值而不是异常**——这与 Rust `serde` + `Result` 同构。
- **资源/数据包元数据**：`pack.mcmeta` 的 section 由 `MetadataSectionType` 定义：`pack`（pack 信息）、`features`（实验性特性）、`filter`（过滤后续包的文件）、`overlays`（按条件叠加子包）、`language`（额外语言，仅资源包）（W-16）。`overlays`/`filter` 是**“包内再分层”**的官方机制。
- **重载**：`PreparableReloadListener` 在资源/数据包重载时被调用，读入新内容并持有到下次重载；客户端触发点包括换资源包、加入服务器、`F3+T`、`/reload`，服务端为启动与 `/reload`（W-17）。**注意其提醒：离开世界后旧数据会过期，可能内存泄漏**——热重载/重载必须有生命周期边界。
- **DataMap**：`DataMapType` 允许在不修改注册表对象类的情况下，为 `Item` 等注册表项挂载额外 JSON 数据（`data_maps/item/example_data.json`），并用 `Codec` 校验条目（W-18）。**这是“给既有内容附加数据”的扩展点，等价于本项目的 `overrides`/`patches` 之外的一种“旁挂表”。**
- **本地化**：`assets/<modid>/lang/<language>.json` 是“翻译键→文本”的扁平 JSON（W-20），简单但缺复数/选择/占位符能力（对比 SS14 的 Fluent，见 §4.4）。
- **数据生成**：NeoForge 的 datagen 在构建期生成模型 JSON 等（W-21），`runData` 产物可进版本库/CI 检查。**“生成物入库 + CI 校验过期”是防漂移的通用手法。**
- **版本化**（W-23）：`mcmeta` 汇总的 478 条版本记录中，`data_pack_version` 与 `resource_pack_version` 从 1.14 的 4 起步，分别演化出 125 与 98 个不同值；最新稳定版 26.4（2026-12-08）为 129/104，同时有 `data_pack_version_minor`/`resource_pack_version_minor`；`data_version`（存档数据版本）独立递增（26.4 = 5136）。**三种版本各自独立**：内容包格式、资源包格式、存档数据格式。`[推断]` 数据包/资源包版本只在格式破坏性变化时递增（从 1.21 到 1.21.5 数据包版本从 48 跳到 71，说明小版本也会递增，具体触发规则以原版文档为准）。这对本项目的直接映射是：`CONTENT_SCHEMA_VERSION`、`PRESENTATION_SCHEMA_VERSION`（可选）、`SAVE_FORMAT_VERSION` 分开。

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

---

## 3. 内容 API 设计原则（跨案例归纳，附证据与代价）

> 以下十条是对 §2 案例的 `[归纳]`：每条给出先例证据、代价分析，以及对《新世界盒》的可执行落点；其中涉及本项目未实测的工程量与性能数字均另标 `[设计估算]`/`[待验证]`。

### 3.1 单一事实源：类型是 schema，数据是实例，文档/校验/代码都是派生物

**证据**：SS14 的 YAML 字段由 C# 原型类/组件类定义，`ValidateDirectory`/`ValidateStaticFields` 直接反射这些类型（`IPrototypeManager.cs:424`、`PrototypeManager.ValidateFields.cs:20-40`）；Minecraft 用 `Codec`/`RecordCodecBuilder` 在 Java 类型上声明编解码（W-19）；Bevy 用 `#[derive(Asset, Reflect)]` + `AssetLoader`（W-24/W-26）；Godot 用 `Resource` 脚本的 `@export` 属性（W-27）。反例是“schema 文件与宿主代码两份各自维护”：DF 用 XML IDL 生成 C++ 且配 XSD/CI 尺寸 diff 才守住一致性（`36-df-structures:SYNTAX.rst`、`data-definition.xsd`），LDtk 用 `JSON_SCHEMA.json` + QuickType 生成消费端类型并列出弃用计划（W-31）——两者都把“生成器 + 守护”当作 schema-first 的必要成本。

**对本项目的落地**：
- `wb_content::schema` 下的 Rust 结构体是唯一事实源；每个字段用 `///` 写文档注释、用 newtype 表达单位与范围（如 `Q12(i32)`、`Ticks(u32)`、`Cells(u16)`）、用 `#[serde(deny_unknown_fields)]` 拒绝拼写错误。
- 生成物（进版本库 + CI `--check`）：`content_ids.rs`（官方 ID 常量/newtype）、`schema/*.schema.json`（`schemars` 1.2.3 的 `#[derive(JsonSchema)]`，W-34/W-36）、`docs/content-reference.md`（字段表 + 文档注释）、`docs/content-fields.csv`（给策划）、`loc_keys.txt`。
- **代价**：Rust 类型变更即 schema 变更，必须配合 `schema_version` 与迁移链（§3.3）；字段注释与行为不一致仍可能发生，需要“字段消费审计”（§3.4 V4）。

### 3.2 稳定 ID、命名空间与“字符串→稠密索引”的两段式

**证据**：CDDA `string_id` 在加载期缓存整数下标并带版本号失效（`18-cataclysm-dda:src/generic_factory.h:167-182`）；SS14 `EntityPrototype.ID` 是字符串，`ProtoId<T>` 在代码里做类型化引用；Factorio 原型以 `type`+`name` 定位；RimWorld 以 `defName` 定位并“后加载同名者胜”（W-15）；worldbox-mcp 过滤 `$`/`_` 前缀模板资产（`AssetCatalog.cs:46-153`）；NeoModLoader 用 UID 与稳定排序保证编译/加载确定（`utils/ModDependencyUtils.cs:247-304`）。

**规则建议**：
1. 源文件 ID 语法：`[a-z][a-z0-9_]*(\.[a-z0-9_]+)*:[a-z][a-z0-9_]*`；官方用保留命名空间 `base:`（可省略前缀，规范化为 `base:wolf_grey`）；Mod 只能用 `mod_id:`（`mod_id` 由 `mod.ron` 的 `id` 决定，如 `alice.more_beasts:snow_wolf`）。**Mod 不能写 `base:` 或别人的命名空间**（RimWorld 核心抽象被重定义的教训，W-10）。
2. 模板/抽象定义使用 `abstract: true`，ID 建议 `template:*` 前缀；实例化只允许非抽象；变体编译为 `父ID.变体名`（与 `research-content-creature-rules.md` §2.1 一致），成长阶段为 `父ID@stage_id` 或运行时状态，不占独立定义 ID。
3. 运行期：加载完成后把每个 Kind 的定义按稳定 ID 字节序排序，分配 `u16`/`u32` 稠密索引（`CreatureIdx(u16)` 等 newtype，`#[repr(transparent)]`）。**排序决定索引 → 索引确定 → 内容哈希与回放稳定**。索引不写入存档/网络/事件；这些边界一律用稳定 ID（或存档内的字符串表）。
4. ID 发布后不可变语义；重命名/删除只能通过 `migration.ron`（`old_id → new_id`，`null` 删除，SS14 `migration.yml` 同构），并在校验器里禁止“复用旧 ID 表示不同语义”（可用 `retired_ids` 清单检查）。

### 3.3 版本化：四条正交轴 + 迁移链

| 轴 | 建议标识 | 变更触发 | 协商时机 | 不匹配处理 |
|---|---|---|---|---|
| 内容文件 schema | `CONTENT_SCHEMA_VERSION: u32`（文件可选 `schema: 1`） | 字段删除/改名/类型/语义破坏性变化 | 加载每个内容包前 | 走 `migrate_vN_to_vN+1` 链；无迁移则拒绝并报文件/字段 |
| Mod 面向 API | `CONTENT_API_VERSION`/`SCRIPT_API_VERSION`（semver） | 公开类型/钩子名/Effect 变体/脚本宿主函数破坏性变化 | Mod 加载时 | 拒绝或禁用该 Mod，给可读原因（`api_version: "^1.0"`） |
| Mod 自身存档 | `save_schema: u32`（每个 Mod） | Mod 自己持久化状态结构变化 | 读档时 | 调 Mod 的迁移钩子；缺失字段记 `Assumption`；未知命名空间原样保留（MM §3.5） |
| 游戏/存档/协议 | `GAME_VERSION`、`SAVE_FORMAT_VERSION`、`data_hash` | 内核/存档格式/内容变化 | 读档/联机握手 | 旧档迁移；联机 `content_hash` 不一致拒绝 |

**证据与要点**：
- Minecraft 把数据包与资源包版本分开递增（125/98 个值，W-23）——**格式版本与展示版本可以独立**；本项目若把 UI 布局/图标也纳入内容，建议保留 `PRESENTATION_SCHEMA_VERSION` 作为可选轴，避免改图标布局就迫使模拟内容迁移。
- Factorio `migrations/` + `on_configuration_changed` 把迁移与“配置变化检测”绑定（W-06）；本项目对应：读档时比较 `(data_hash, content_schema, mod_set)`，仅当变化时跑迁移并写 `Fact::ContentMigrated`。
- SS14 `migration.yml` 说明**“ID 映射迁移”与“结构迁移”是两种不同工具**：前者是表，后者是代码链。
- 迁移实现建议：在**未类型化 AST 层**（`ron::Value` 或自建 `ContentValue`）做 `vN→vN+1`，再按最新类型解析；迁移函数只读旧值、返回新值，不原地改源文件；默认把迁移结果写到 `migrated/<vN>/...` 供作者核对（与 MM 研究“迁移只读原文件、产物另存”一致）。禁止 `#[serde(default)]` 掩盖必填字段缺失（术语表 T47）。
- 版本策略：`0.x` 阶段可“硬切 + 明确报错”；一旦公开 Mod API，`api_version` 走 semver，内容 schema 破坏性变更每年不超过少数几次并在 `CHANGELOG` 列出迁移步骤。

### 3.4 校验与诊断：V0–V6 分层、全量收集、带位置与建议

| 层 | 检查内容 | 实现 | 先例/证据 |
|---|---|---|---|
| **V0 语法/类型** | RON 可解析；字段类型；未知字段拒绝；单位/范围 newtype 反序列化 | `ron` 0.12.3 的 `SpannedError{code, span}` + `Position{line,col}`（`ron/src/error.rs:22,296-298`）；`serde_path_to_error` 0.1.20 给 `path`（W-34/W-35） | KeeperRL 行列（`pretty_archive.cpp:8-12`）；RimWorld XML 级联反例（W-10） |
| **V1 定义结构** | ID 语法/唯一/命名空间；`abstract` 不可实例化；`extends` 无环；`patch` 目标存在且类型匹配；变体/阶段名唯一；枚举合法；数值区间 | 加载期显式检查；按文件并行解析、**收集全部错误** | SS14 `ValidateDirectory` 返回错误集合（`IPrototypeManager.cs:424`）；CDDA `finalize`（`generic_factory.h:418-429`） |
| **V2 引用完整性** | 所有 ID 引用可达（物种/群系/物品/建筑/科技/状态表/事件/Effect/Condition/本地化键/精灵/音频）；报告“谁引用了不存在的谁” | 加载时建 `RefIndex`（正向 + 反向）；对每条引用记来源 span | KeeperRL `KeyVerifier`（`content_factory.cpp:62-307`）；SS14 `ValidateStaticFields`（`Content.YAMLLinter/Program.cs:110`） |
| **V3 语义不变量** | 关系对称（`Hunt` ⇔ `diet.Prey`）；`Pack`/`Symbiosis` 双向；科技/营养级 DAG 无环；`habitat ⊆ biomes`；`spawn` 权重 > 0；规则 `on` 事件已注册；`when/then` 引用的 id 存在；`weight/priority/cooldown` 范围；无恒真/恒假；规则模板存在 | 图算法（DFS 找环、最长路径）；`research-content-creature-rules.md` §6.6 L2 已列条目 | CDDA `finalize` 交叉校验；SS14 原型校验 |
| **V4 审计/警告** | 未读字段（声明了但编译器/模拟不消费）；废弃字段仍被使用；不可达规则；未被任何规则/生成表引用的定义；重复本地化文本；过期模板 | 字段消费清单 + 测试比对；反向引用计数；“dead rule”静态近似 | CDDA `report_unvisited`（`flexbuffer_json.cpp:14,249`）；Neighborly“字段未接线”教训（`research-content-creature-rules.md` §2.6） |
| **V5 平衡/内容 lint** | DPS/TTK/体速；`litter/gestation` 爆炸；移动速度与 1 格=4 m 尺度换算（A-03）；栖息权重区间；变体权重和 ≤1；文本长度；缺图标/缺音频；规则覆盖 | `wb_headless content lint` 输出 warning 表；CI 可把指定 code 升为 error | `research-content-creature-rules.md` §6.5/§6.6；Ashfolk zod 参数范围（`01-ashfolk:src/content/powers.ts`） |
| **V6 运行前 smoke** | 同种子 1 vs 8 线程哈希一致；`eco-run` 账本守恒；P99 tick；无 panic；规则命中覆盖；旧档迁移金样 | `wb_headless content test` / `replay` / `eco-run` / `migrate-test` | Widelands `regression_test.py`；SS14 310 个集成测试；`research-content-creature-rules.md` §6.6 L3 |

**诊断数据结构（建议）**：

```rust
pub struct ContentDiagnostic {
    pub code: &'static str,          // "E1003" 等，稳定可检索
    pub severity: Severity,          // Error | Warning | Info
    pub file: Option<PathBuf>,       // 相对 assets/ 或 mods/<id>/
    pub line: Option<u32>,           // 1-based；来自 ron::Span / 自建 AST
    pub col: Option<u32>,
    pub path: Option<String>,        // serde_path_to_error 或补丁路径 "species[3].diet[0]"
    pub def_id: Option<ContentId>,   // 出错定义
    pub message: String,             // 人话：期望/实际/约束
    pub suggestion: Option<String>,  // did_you_mean / 修复建议
    pub related: Vec<RelatedSpan>,   // 定义处/引用处/首次定义处
    pub provenance: Vec<Origin>,     // 该值经过哪些层/补丁（可选，--explain 时填充）
}
```

- **渲染**：终端用 `miette` 7.6 或 `ariadne` 0.6 画源码片段 + 下划线 + 标签（W-34）；CI/编辑器用 `--format json`。`codespan-reporting` 0.13 亦可。
- **`did_you_mean`**：对未知 ID/字段/标签，在对应 Kind 的 ID 集合上做 Levenshtein（worldbox-mcp `AssetCatalog.cs:146-147` 的成熟做法），阈值按 ID 长度自适应，最多给 3 个候选。
- **全量收集**：每个文件独立解析，V1–V3 的错误累积后一次报告（上限如 200 条 + 汇总，防刷屏）；**绝不把多文件拼成一个大文档**（RimWorld 级联红错反例）。
- **补丁可解释性**：每次 `Replace/Merge/Relative` 都记录 `Origin { layer, mod_id, file, line, op }`（debug 构建或 `--explain` 时保留）；`wb_headless content explain base:wolf_grey hp` 打印“base:template/canid_base 给 40 → alice.mod 的 Merge 改 48 → bob.mod 的 Relative ×1.2 = 58”。Factorio 的“记录哪个 Mod 改了哪个原型”证明这是大规模 Mod 生态的刚需（W-06）。
- **strict / lax**：默认 `strict_validation=true`，任何 Error 使加载失败；`--lax` 仅对 Mod 作者开发期把“补丁目标不存在/删除不存在项/缺本地化键”降级为 Warning，且**禁止进入多人严格房间**（MM §3.2.4 已定）。

### 3.5 代码生成 vs 动态加载：生成“稳定契约”，动态加载“实例数据”

| 方案 | 代表 | 优点 | 代价 | 适用 |
|---|---|---|---|---|
| 纯动态（运行时读数据，无生成） | CDDA、Factorio、RimWorld、SS14 内容侧 | Mod 即改即生效；无需重编译 | 拼写错误/ID 引用只能靠校验器；热路径用字符串或运行时映射 | 数据层本身 |
| 外部 schema/IDL 生成类型与反射 | DF-structures、LDtk、NeoForge Codec/Registry | 一份定义多语言/多目标；文档/编辑器同源 | 生成器维护成本；生成代码可读性差；调试映射复杂 | 需要跨语言/跨工具时 |
| 编译期类型即 schema | Godot `Resource`、Unity `ScriptableObject`、Bevy `Asset` | 类型安全、编辑器内建 | 与引擎/语言绑定；Mod 不能新增类型 | 宿主内建内容 |
| **混合（推荐）** | Rust 类型 SSOT + 加载期动态数据 + 生成 ID 常量/JSON Schema/文档 | 热路径零字符串；Mod 仍可动态加实例；工具链共享 schema | 需要 `--check` 门禁防生成物过期；官方 ID 常量在内容增删时需重生成 | 《新世界盒》 |

**生成边界**：
- **生成**：`content_ids.rs`（每个官方 Kind 的 `pub const WOLF_GREY: CreatureId`；仅 ID，不含字段值，因此内容调参不触发重编译）；`schema/*.schema.json`（给编辑器、Web 图鉴、LLM 结构化输出约束）；`docs/content-reference.md` / `.csv`；`loc_keys.txt`；`assets/manifest.json`（由资源打包器生成）。
- **不生成**：完整 Rust 数据模型（会与 RON 实例脱节）；把内容值编译进二进制（破坏 Mod 与热重载）；枚举变体的“大 switch”手写代码（用 `match` + 编译器穷尽检查即可）。
- **门禁**：`cargo xtask content-gen --check`（或 `wb_headless content gen --check`）在 CI 比对生成物与重新生成结果，不一致即失败——对应 DF 的 codegen 零错与 NeoForge datagen 入库检查。

### 3.6 文档生成：从类型注释到参考手册，再到“为什么这个值”

- **层级**：① 字段级参考（类型注释 → Markdown/CSV/JSON Schema）；② 概念指南（手写，如“如何新增一个生物/规则/群系”）；③ 运行期解释（`--explain` 的补丁来源、规则命中原因、`Fact.rule_id`）。
- **证据**：SS14 `Docs.xml` 直接把“原型不可运行期修改”写进类型文档（`Prototypes/Docs.xml`）；CDDA `doc/JSON/` 44 份主题文档；LDtk 发布 `JSON_SCHEMA.json` 并公开“计划弃用”（W-31）；DFHack 文档与代码不一致（256 vs 16384）说明**手写文档必然漂移**（`reports/35-dfhack/SUMMARY.md`）；worldbox-mcp 文档与实现不一致（`GetTileCommand` 描述含未返回字段，`reports/32-worldbox-mcp/SUMMARY.md`）。
- **建议**：字段参考、JSON Schema、本地化键表、ID 清单全部生成；概念指南与迁移说明手写但用 CI 检查其中引用的 ID/命令存在（如 `wb_headless content doc-check` 扫描 Markdown 中的反引号 ID 与命令）。**不要为“文档”单独维护第二份字段表**——`research-content-creature-rules.md` §2.2 的 12 组字段表应成为 `CreatureDef` 的 Rust 文档注释的镜像，而非独立真源。

### 3.7 错误诊断体验：把“作者体验”当 API 的一部分

- **位置**：KeeperRL 证明文本 archive 可给 `line/column`（`pretty_archive.cpp:8-12`）；RON 的 `SpannedError` 原生带 `span`（`ron/src/error.rs:22,296-298`）。若用 `serde` 直接反序列化，首个错误即停止；要“全量收集”，可先 `ron::Value` 解析（语法错误带 span），再逐字段/逐定义用 `serde_path_to_error` 转类型，按定义收集错误。
- **路径**：`serde_path_to_error` 给 `species[3].diet[0]` 这类路径；补丁错误给 `Patch(target="base:wolf_grey", path="moves.walk")` 的补丁路径 + 原文件行列。
- **建议**：`E1xxx` 语法/类型、`E2xxx` 结构/继承、`E3xxx` 引用、`E4xxx` 语义/不变量、`E5xxx` 补丁/Mod、`E6xxx` 迁移/版本、`W7xxx` 审计/平衡警告。每条错误消息模板：“`{def_id}` 的 `{field}` 期望 `{expected}`，实际 `{actual}`；你是否想写 `{suggestion}`？定义于 `{file}:{line}:{col}`；引用自 `{file2}:{line2}`”。**这是 SS14/RimWorld 都没有完全做到、但 worldbox-mcp 的 `did_you_mean` 与 KeeperRL 行列给出的组合答案。**
- **错误隔离**：一个 Mod 的错误不应阻止官方 base 加载（在 `--lax` 或 Mod 禁用流程下），但严格模式应整体失败并列出所有错误；与 NML“失败整体回滚”一致（`services/ModDepenSolveService.cs:84-109`）。

### 3.8 热重载与确定性：三档 + `ArcSwap` + `DataRevision` + `HotDiff`

- **先例**：SS14 `ReloadPrototypes` 按变更文件重载并广播事件（`PrototypeManager.cs:341-369`）；Minecraft `PreparableReloadListener` 整包重读、`/reload` 触发、离开世界后旧数据可能泄漏（W-17）；Bevy `file_watcher` 重载并触发 `AssetEvent`（W-24/W-25）；Factorio 运行期原型不可改（W-06）；Widelands `modify_unit` 不重算缓存（反例）；CDDA 无热重载。
- **三档定义**（与 MM §3.2.5 对齐，并补可执行判定）：
  1. `NewWorldOnly`（默认）：文件变更只提示“下次新世界生效”；进行中世界记录 `data_hash` 并在存档/联机握手时比对。
  2. `SafeFields`（可选，默认仅 debug/单机）：重新加载并编译新 `ContentDb`，计算 **`HotDiff`**：仅当“没有新增/删除定义、没有规则拓扑变化、没有继承/补丁结构变化，且所有变化的字段都带 `#[hot]` 标记（名称/描述/图标/音效/纯调参数值）”时才允许热替换；否则拒绝并列出违规变更。
  3. `RestartRequired`：schema 变更、增删定义、脚本字节码变化、规则变化——禁止热替换。
- **机制**：
  - `notify` 9.0 监听文件（防抖 200–300 ms，合并同批事件）→ 后台线程增量重解析受影响文件（`source_hash` 比对）→ 重编译受影响定义与反向引用依赖 → 校验 → 新 `ContentDb`。
  - 发布：`ArcSwap<ContentDb>` 原子替换 + `DataRevision: u64 += 1`；发出 `ContentEvent::Reloaded { revision, data_hash, changed_ids }`；所有派生缓存（UI 文本/图标、AI 感知缓存、`pair_cache`、规则索引）以 `DataRevision` 为键或在事件中失效。**实例只存 `ContentId`（或稠密索引 + revision 校验），绝不存 `&Def`/`Arc<Def>`。**
  - 回放：回放固定 `data_hash`；热重载在回放中禁用，或记录为 `ExternalInput::HotReload { revision, data_hash }`（MM §3.2.5）；联机：任何热重载不得静默生效，权威端变更 `content_hash` 需重握手或要求重启。
- **确定性**：`data_hash` 计算必须与文件顺序、`HashMap` 迭代序无关（见 §3.9）；热重载后 `data_hash` 变化必然改变 `rule_hash`，因此“同一回放 + 热重载”必须显式记录，不能假装没发生。

### 3.9 确定性内容哈希：`source_hash` 与 `data_hash` 分离

- **`source_hash`**：对每个源文件原始字节（或规范化换行后）做 `blake3`，用于“哪些文件变了”的增量重载判定；注释/空白变化会改变 `source_hash` 但不应改变 `data_hash`。
- **`data_hash`**：对解析→继承/补丁→展开后的**规范化内容**做哈希：所有 Kind 按稳定 ID 排序；结构体字段按声明顺序（或规范序）；映射用 `BTreeMap` 或排序后的 `Vec<(K,V)>`；排除纯展示字段（名称/描述/图标/音频）到 `presentation_hash`（可选）；数值只用整数/定点（`Q12`），禁止 `f32/f64` 进入模拟语义（草案 02 §5 定点铁律；A-01/A-03）。
- **`rule_hash`** = `data_hash` ⊕ 模拟内核版本/核心常量 ⊕ 脚本模块哈希（I-01）⊕ 规则编译版本。
- **`content_hash`（每个 Mod/包）**：该包所有文件按相对路径排序后的 `blake3`，用于分发与握手；`data_hash` 用于模拟语义一致性。两者都进 `ContentDb` 元数据。
- **跨平台**：字符串按 UTF-8 字节序；哈希算法固定版本；禁止把 `usize`、指针、`HashMap` 默认随机种子哈希进 `data_hash`；CI 至少在 Windows + Linux 两个 runner 上比对 `data_hash`（`[待验证]` 是否需要在 macOS 也跑）。

### 3.10 Mod 叠加顺序、冲突检测与沙箱

- **层与排序键**（写死）：
  1. `base`（官方基础内容，只读）；
  2. `official_overrides`（官方资料片/平衡覆盖，固定文件序）；
  3. `mods`：按依赖图拓扑分层（Kahn），同层按 `mod_id` 自然序；`load_after`/`load_before` 作为额外约束（RimWorld 风格），`force_load_*` 可作硬约束；依赖环/版本不满足 → 加载前报错；
  4. `interactions`（各 Mod 的 `interactions/*.ron`，在所有 `content/` 与 `patches/` 之后应用；CDDA `mod_interactions` 思想）；
  5. `user`（用户本地覆盖，不进哈希/联机，仅单机）。
  每层内文件按相对路径字节序，文件内按声明序。**最终排序写入 `DataPack` 元数据并参与 `data_hash`。**
- **补丁代数**（统一语义，写进文档与测试）：
  - `Replace`：整字段/整元素替换（数组也是整体替换）；类型不兼容报错。
  - `Merge`：仅结构体字段递归合并（同名字段后者胜）；字段必须已存在于 schema。
  - `Append`/`Prepend`：数组追加/前插；可按 `id` 去重；对非数组报错。
  - `Remove`：删数组元素（按 `match`）或清空字段；删除不存在项 → warning（lax）/error（strict）。
  - `Relative`：数值相对修改，固定顺序 `(base + add) * mul`（与 Zhulu `ModifierPipeline` 的 `(base+ΣAdd)×ΠMult` 同构，`ModifierPipeline.cs:24-99`）；仅数值字段。
  - `When(HasMod(id))` / `When(ContentExists(id))`：加载期求值，结果进 `data_hash`（RimWorld `MayRequire`、Factorio `mods` 表同构）。
  - `New`：顶级定义（必须带命名空间）。
- **冲突检测**：
  - 同 ID 重复定义且未标 `override: true` → Error，列出两处 `file:line`；`override: true` 仅允许替换“非 abstract 的完整定义”，且记录 provenance。
  - 两个 Mod 修改同一字段 → 允许（按顺序），但 `wb_headless content conflicts` 列出“被多个层修改的字段”及最终来源（供 Mod 作者排查）；多人严格房间可配置“禁止多 Mod 改同一字段”。
  - 补丁目标不存在/路径不存在 → Error + `did_you_mean`（目标 ID/字段）。
  - `incompatible_with` 命中 → Error；`optional_depends` 缺失 → 跳过相关 `When` 补丁并记录。
- **沙箱**：数据 Mod 无代码（最强）；补丁引擎只支持闭集操作（无脚本、无路径表达式求值）；脚本只走 I-01；文件读取限制在 Mod 目录内（路径规范化 + 禁止 `..`/符号链接逃逸，参考 worldbox-mcp `SavePathResolver` 思路，`reports/32-worldbox-mcp/SUMMARY.md`）；单 Mod 体积/文件数上限（MM `mods.max_data_bytes=64 MiB`）；未验证 Mod 默认禁用（NML 新下载默认禁用，`services/ModDownloadService.cs:204-227`）。

---

## 4. 工具链：编辑器、lint、导入导出、本地化、资源清单、内容测试、调试

### 4.1 编辑器：文本优先，表格/可视化后置

| 形态 | 成熟样本 | 优点 | 代价 | 本项目节奏 |
|---|---|---|---|---|
| 文本 + IDE | RON/RimWorld XML/Factorio Lua/CDDA JSON | diff 友好、可 review、与代码同仓 | 作者门槛；缺字段补全/跳转 | **P0 主力**：RON + JSON Schema（导出）+ `wb_headless content fmt/validate` |
| 引擎内 Inspector | Godot `Resource` Inspector（W-27）、Unity Inspector（W-28） | 即改即见、类型安全 | 与引擎强绑定；大表格编辑弱 | P1：游戏内调试检查器（只读 + SafeFields 编辑），不替代文本 |
| 表格（CSV/TOML） | 策划表 → 导出 | 策划友好、批量平衡 | 双向同步易冲突、丢注释/结构 | P1：**单向** `import --csv` + `export --toml/--csv`；`generated_from` 哈希；冲突拒绝覆盖 |
| 外部可视化编辑器 | LDtk（JSON Schema+QuickType，W-31）、Tiled（JSON Map Format，W-32）、Aseprite（CLI `--data` JSON，W-33） | 专业、成熟、可脚本化 | 引入外部格式/版本依赖 | P1–P2：地图/美术侧直接用 LDtk/Tiled/Aseprite 导出，`wb_content` 只做导入校验 |
| 自研 Web/桌面编辑器 | 无成熟开源直接样本 | 最贴合策划 | 工期与维护成本高 | P2+，且必须由生成的 JSON Schema 驱动，避免第二套 schema |

**建议**：先把 `wb_headless content schema --out schema/` 产出 JSON Schema 与 `content export --json` 导出当前内容，让任何 JSON Schema 编辑器（VS Code 等）可用；RON 自身编辑器支持弱，因此**文本编辑的“补全/校验”体验通过“JSON Schema + JSON 视图”或 `content validate --watch` 终端实时诊断补足**，而不是等自研 LSP。

### 4.2 内容 lint（`wb_headless content lint`）

- **必须覆盖**：ID/命名空间/重复；`extends`/依赖/科技/营养级环；引用可达（含本地化键、精灵/音频/图标、Effect/Condition、事件、状态表）；关系对称与双向；数值范围/单位（Q12 0..=4096、速度与 1 格=4 m 的换算、冷却 ≤ 65535、`litter/gestation` 爆炸）；变体权重和；群系分布权重；模板被引用但无实例（可警告）；规则不可达/恒真/恒假（静态近似）；未被任何规则/生成表引用的孤立定义；未读字段；重复文本；图标尺寸/帧数与 `art` 声明一致；本地化缺失/多余/占位符不匹配。
- **输出**：默认人读（`miette`），`--format json` 给 CI/编辑器；`--severity-map W1201=error` 可按项目调整；退出码：0 无 error，1 有 error，2 工具/IO 错误。
- **证据**：CDDA `report_unvisited`（`flexbuffer_json.cpp:14,249`）；SS14 `Content.YAMLLinter`（`Content.YAMLLinter/Program.cs:81-110`）；RimWorld `ConfigErrors`（W-13）；KeeperRL `KeyVerifier`（`content_factory.cpp:62-307`）；`research-content-creature-rules.md` §6.6 的 L1/L2 表。

### 4.3 批量导入/导出（CSV / JSON / TOML / RON）

- **主格式**：RON（`.ron`），与 Rust `serde` 一对一，支持枚举变体/注释/无引号键（`research-content-creature-rules.md` §2.3）。
- **导出**：
  - `export --format json --out build/content.json`：给 Web 图鉴、Mod 编辑器、LLM 工具、自动化测试；JSON 也是 JSON Schema 的实例格式。
  - `export --format toml --kind species --out design/species.toml`：只导出“可调参子集”（如 `hp/attack/diet/habitat/moves/reproduce/relations` 的数值列），给策划/平衡表；`research-content-creature-rules.md` §2.5 已建议 TOML 作为设计师入口。
  - `export --format csv --kind species --out design/species.csv`：一行一个定义，列=字段路径（`attack.0.dmg` 之类可扁平化或只导出标量列），用于 Excel/表格审阅与批量对比。
- **导入**：`import --format csv --kind species --in design/species.csv --out assets/content/species/`：
  - 必须带 `id` 列与稳定列名；按 `id` 匹配已有定义；只覆盖 CSV 中出现的列；生成独立 `.ron` 或 `patches/generated/*.ron`（推荐后者：**生成物进 patch 层，不覆盖手写定义**，并记录 `generated_from: <csv 路径+sha256>`）；
  - 默认 `--dry-run` 输出 diff；`--force` 才写；`--check` 在 CI 校验“CSV 与生成 patch 一致”。
  - **禁止双向同步**（CSV 改完再手改 RON 再导回会互相覆盖）；只允许“源 CSV → 生成 patch → 人工精修另存为手写定义（移除 `generated_from`）”。
- **证据**：NeoForge datagen（构建期生成 JSON 入库，W-21）；LDtk 导出 JSON 并带 schema/QuickType（W-31）；Tiled JSON（W-32）；Aseprite CLI `--data <json>` / `--format json-hash|json-array`（W-33）；`research-content-creature-rules.md` §2.5 的“TOML/JSON 导出形态”。

### 4.4 本地化

| 方案 | 样本 | 表达力 | 工具链 | 建议 |
|---|---|---|---|---|
| Fluent `.ftl` | SS14（1,250 文件，W-05） | 复数/选择/占位符/引用/注释，强 | `fluent-bundle` 0.16（W-34）、Fluent CLI | **推荐**：主本地化格式 |
| 扁平 JSON | Minecraft `lang/*.json`（W-20） | 仅键→串 | 极简、Web 工具多 | 可作导出/回退 |
| `key = "text"` cfg | Factorio `locale/*.cfg`（W-07） | 简单 | 社区熟悉 | 不采用 |
| 文本表 | KeeperRL `translations/english.txt` | 简单 | 无 | 不采用 |

- **键规范**：`<kind>.<id>.<field>`（如 `creature.wolf_grey.name`、`creature.wolf_grey.desc`、`buff.bleeding.name`、`ui.power.fire.name`）；与 `research-content-creature-rules.md` §2.6 一致；`loc` 前缀可由定义头覆盖。
- **校验**：每个键在 `zh-CN` 与 `en` 各存在；未使用键（无定义引用）警告；占位符变量集一致；`--strict-loc` 下缺键为 error；支持伪本地化（`zh-CN-x-pseudo`）做 UI 溢出测试；导出 `loc.csv`（key, zh-CN, en, 备注）给翻译，导入时只写 `.ftl` 并检查占位符。
- **回退链**：`zh-CN` → `en` → key 本身；严格模式缺 `en` 直接报错（w06 精华 5 的“缺 locale 键在加载期报错”）。
- **与 Mod**：Mod 可在 `lang/` 提供任意语言；同键覆盖按层顺序；Mod 缺键回退到 base 同键（需在 `mod.ron` 声明 `lang_fallback: true`）；文本长度上限与清洗（进 LLM 的文本单独通道，MM §4.7）。

### 4.5 资源清单（atlas / 音频 / 图标）

- **内容侧只写 AssetId**（如 `sprite: "wolf"`、`palette: "grey"`、`icon: "icon_wolf"`、`sfx: "wolf_howl"`），不写文件路径/句柄；资源侧由 `assets/manifest` 把 AssetId 映射到文件/atlas 区域/帧数据。
- **清单生成**：`wb_headless assets pack` 扫描 `assets/art/sprites/*.png` + `*.json`（Aseprite 导出：frame tags、slices、durations；W-33）与 `assets/audio/`，生成 `assets/manifest.ron`（或 `.json`）：`AssetId → { path, frame_w, frame_h, frames, tags, hash }`，并把精灵打进 atlas（`atlas.json` 记录矩形）。
- **校验**：V2 检查每个内容引用的 AssetId 存在；检查帧尺寸与 `art` 声明一致、动画 tag 存在、调色板槽名在调色板中存在（变体只换色，Ashfolk 调色板槽思想）、音频格式/时长上限、图标尺寸集合；缺失资源是 error（strict）或 warning（lax）。
- **热重载**：美术/音频变化走 `SafeFields`（只影响展示，不改变 `data_hash`，只改 `presentation_hash`）；`ContentEvent::AssetReloaded` 让渲染/UI 失效对应缓存。
- **证据**：Bevy `AssetServer`/`Handle`/`AssetEvent`（W-24）；Godot `.tres`/`.res` 与子资源（W-27）；Unity Addressables 的地址/依赖/打包/内存（W-29）；worldbox-mcp 的模板资产过滤与 `list_*` 发现（`AssetCatalog.cs:46-153`）；DF `tiletype` 的 `variant/palette` 属性（`research-content-creature-rules.md` §2.2）。

### 4.6 内容测试与 CI 门禁

| 层 | 测试 | 工具/命令 | 通过标准 |
|---|---|---|---|
| 单元 | schema 反序列化/序列化往返；newtype 范围；补丁代数（Replace/Merge/Append/Remove/Relative 语义）；继承合并顺序 | `cargo test -p wb_content` + `proptest` 1.12（W-34） | 全绿；属性测试覆盖补丁交换/结合边界 |
| 快照 | 固定 fixture 内容包（base + 2 个 Mod）解析后的 `ContentDb` 摘要、诊断列表、`data_hash` | `insta` 1.49（W-34） | 快照变更需人工确认 |
| 校验门禁 | `validate --strict`、`lint`、`schema --check`、`docs --check`、`ids --check`、`loc-check` | `wb_headless content ...` | 无 error；生成物无过期 |
| 迁移 | 每个 `CONTENT_SCHEMA_VERSION` 的旧档/旧内容 fixture → `migrate` → 新格式；ID 改名/删除；Mod 移除后的未知 ID | `wb_headless content migrate-test --fixtures tests/content_migrations/` | 全部迁移成功；无静默丢字段 |
| 模拟 smoke | `eco-run --seed 135 --size 512 --ticks 10000 --no-towns`：账本 `balance_ok`、桶溢出 0、`closing==census`、无 panic、P99 达标 | `wb_headless`（草案 04 §11；`research-content-creature-rules.md` §6.6） | 全绿；回归对比上一基线 |
| 规则覆盖 | 沙盒地图“每群系一个动物园 + 元素场”，统计 `rule_hits[rule_id]`；未触发规则白名单 `runtime_only` | `wb_headless content coverage --scenario zoo` | 手写规则 100% 命中或有豁免说明 |
| 平衡 lint | DPS/TTK/体速/繁殖/权重区间；与基线对比偏差阈值 | `wb_headless content balance` | 无 error；warning 可审阅 |
| 确定性 | 同种子 1 vs 8 线程 `world_hash` 一致；`data_hash` 在 Windows/Linux 一致；golden replay | `replay --compare-threads 1,8`、CI 双平台 | 哈希一致 |
| 模糊测试（可选） | RON 解析器、补丁引擎、迁移链 | `cargo-fuzz` | 无 panic/无超时 |
| 基准 | 加载 300–600 物种 + 2–5 万规则耗时/内存；热重载耗时 | `criterion` 0.8（W-34） | 达到 §5.6 预算 `[待验证]` |

- **内容测试夹具**：`tests/content/fixtures/` 下放最小内容包（1 物种/1 群系/1 物品/1 规则）与“错误样例”（每个错误码至少 1 个，断言诊断 code/位置/建议），**错误样例本身是测试**（golden diagnostics）。
- **CI 顺序**：`fmt → clippy → cargo test → content-gen --check → content validate --strict → content lint → loc-check → replay determinism → eco-run smoke → bench(冒烟)`；与草案 02 §8 的 CI 链兼容，只需插入内容门禁。

### 4.7 调试工具与调试 API

- **CLI（P0，`wb_headless content ...`）**：`validate`、`lint`、`fmt`、`schema`、`docs`、`ids`、`export`、`import`、`hash`、`diff <a> <b>`（比较两个内容包/版本的解析结果与哈希）、`explain <id>.<field>`（补丁来源链）、`conflicts`（多 Mod 改同一字段报告）、`watch`（保存即校验/热重载）、`new species|rule|biome`（脚手架）、`loc-check`、`coverage`。
- **游戏内检查器（P1，debug 构建）**：内容浏览器（按 Kind 搜索/过滤/标签）、定义详情（字段值 + 来源 + 反向引用“谁引用了我”）、规则面板（按 trigger/标签列出、命中统计、最近触发 `Fact` 追溯）、实时校验错误列表、`SafeFields` 热编辑预览、导出当前 `ContentDb` 摘要。
- **调试桥（P1–P2，`feature = "debug_bridge"`）**：仅本地回环 + token + 准入闸 + 有界队列（直接复用 MM §3.6 的 worldbox-mcp 四件套结论）；提供只读内容查询与 `content.reload`（仅单机 SafeFields）命令；**不暴露任意写世界**。
- **`Fact` 与可解释性**：规则命中/内容迁移/热重载/Mod 故障都进结构化 `Fact`（`rule_id`、`content_id`、`data_revision`、`data_hash` 前缀），供叙事、回放、测试断言共用（CR-16；MM §3.4 H13）。

---

## 5. 对《新世界盒》的推荐设计（可施工草案）

### 5.1 内容分层与目录

```text
assets/
  content/                        # 官方 definitions（只读基准，层 0 "base"）
    templates/                    # abstract: true 的模板（creature/biome/rule 模板）
      creatures/*.ron  rules/*.ron
    species/<group>/*.ron         # 一物种一文件（40–120 行），按群系/类目分组
    biomes/*.ron  items/*.ron  buildings/*.ron  tech/*.ron
    powers/*.ron  events/*.ron  state_tables/*.ron  ui/*.ron
    rules/{predation,combat,elements,social,myth}.ron + rules/derived/*.ron
    spawn/biome_fauna.ron         # 群系→物种权重（CR-13）
    migrations/migration.ron      # ID 改名/删除映射（old→new|null）
  overrides/                      # 官方资料片/平衡覆盖（层 1，可选，按文件序）
  localizations/
    zh-CN/*.ftl  en/*.ftl         # Fluent；键 creature.<id>.name 等
  art/  audio/  atlas/            # 源资源；pack 后生成 manifest
  manifest.ron                    # 资源清单（生成物，入库）
mods/<mod_id>/
  mod.ron                         # 清单（含 content/scripts 声明）
  content/*.ron                   # 新定义（必须 mod_id: 命名空间）
  patches/*.ron                   # 对既有定义的补丁
  interactions/*.ron              # 最后加载：对他人内容的交互补丁
  lang/*.ftl  ui/*.ron  art/      # 可选表现层
  scripts/*.{wasm,rhai}           # 可选（I-01，P3）
  migrations/*.ron                # 本 Mod 的 ID 迁移
  generated/*.ron                 # 由 CSV/表格生成（带 generated_from）
saves/<world_id>/mod_data/        # 存档内 Mod 命名空间（MM §3.5.2）
```

**分层规则**：`base` 不可被 Mod 直接覆盖同 ID（必须 `patch` 或 `override: true`）；`overrides` 仅官方使用；`mods` 按依赖深度 + `mod_id` 自然序；`interactions` 永远最后；`user` 本地覆盖不进哈希/联机。

### 5.2 文件格式选择

| 用途 | 格式 | 理由 |
|---|---|---|
| 定义/补丁/模板/规则（主） | **RON**（`.ron`） | 与 Rust `serde` 一对一；枚举变体（`Effect::Heal{..}`）、注释、无引号键；`deny_unknown_fields` 抓拼写；`ron::SpannedError` 给行列（`ron/src/error.rs:22,296-298`）；与 `research-content-creature-rules.md` §2.3 结论一致 |
| 工具/Web/LLM/图鉴 | **JSON**（导出） | 工具链最广；与 JSON Schema（schemars 生成）配套；`content export --json` 产物 |
| 策划调参表 | **TOML/CSV**（导出/单向导入） | 人类可读、表格软件友好；只承载“可调参子集”；导入生成 `generated/*.ron` patch |
| 本地化 | **Fluent `.ftl`** | 复数/选择/占位符；SS14 1,250 文件验证；`fluent-bundle` 0.16 |
| 资源清单 | **RON/JSON**（生成） | 与内容同源；`blake3` 哈希；atlas 区域 |
| 不采用 | YAML（解析歧义、无类型直连；SS14 是 C# 生态特例）；自定义文本 DSL（KeeperRL 式可行但工具链全自建）；二进制内容（不可 diff/审阅） | — |

**RON 的已知弱点与缓解**：① 编辑器支持弱 → 导出 JSON Schema + JSON 视图给编辑器，`validate --watch` 做实时诊断；② 不支持“同路径多次补丁” → `patches/*.ron` 用有序数组 `PatchList([...])`（MM §3.2.3）；③ 无原生 `$ref`/跨文件引用 → 用 `extends: ["base:wolf"]` 字符串引用 + 加载期解析（`deferred`）；④ 数值浮点 → schema 层禁止 `f32/f64`，用 `Q12` newtype。

### 5.3 crate 结构（`wb_content`）与依赖方向

```text
crates/
  wb_core/                 # 不变：Id/Tick/Pos/Rng/哈希/错误（仅 std）
  wb_content/              # ★ 取代/升级草案 wb_data：
    schema/                #   CreatureDef/BiomeDef/ItemDef/RuleDef/StateTableDef/...（serde + JsonSchema derive）
    ids.rs                 #   ContentId、Kind、newtype 索引（u16/u32）、稳定 ID 解析
    parse.rs               #   RON→AST（带 span）、serde_path_to_error 包装
    inherit.rs / patch.rs  #   extends 合并、PatchOp 代数、deferred 队列、provenance
    expand.rs              #   variants/stages/Derived 规则展开 → CompiledRule
    validate/              #   V1–V4（结构/引用/语义/审计）；返回 Vec<ContentDiagnostic>
    index.rs               #   KindTable、TagIndex（位集/倒排）、RuleTable、RefIndex、pair_cache 接口
    hash.rs                #   source_hash/data_hash/rule_hash（blake3，规范序）
    db.rs                  #   ContentDb（Arc 不可变快照）、ContentEvent、DataRevision、ArcSwap 封装
    api.rs                 #   对外只读查询 trait（供 wb_sim/wb_app/wb_script）
    tests/                 #   fixture 内容包 + 错误样例
  wb_content_gen/          # 生成器（bin 或 xtask）：ids / schema / docs / csv / loc_keys / --check
  wb_mod/                  # ★ MM-06 已有：mod.ron 清单、依赖图、事务式启用计划、层叠加、
                           #   文件监听（notify）与热重载编排、诊断渲染（miette）、信任分级
  wb_headless/             # CLI 宿主：content validate/lint/...、replay、bench、eco-run
  wb_sim/                  # 只依赖 wb_content::api（只读 ContentDb）+ 自己的 ContentIdx 别名
  wb_app/                  # 唯一依赖 Bevy；把 ContentDb 镜像为展示层资源
  wb_script/               # I-01：只依赖 wb_content::api（只读视图）+ wb_core；不反向依赖
```

- **依赖方向**：`wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_content → wb_core`；`wb_mod → wb_content`（被 `wb_app`/`wb_headless` 装配，不被 `wb_sim` 依赖）；`wb_script → wb_content`（通过 `api`）。**`wb_content` 不依赖 Bevy、不依赖 `wb_sim`、不依赖 `wb_mod`**；`wb_sim` 只拿 `Arc<ContentDb>`/`&ContentDb`。
- **feature 划分**：`wb_content` 默认 `std + serde + ron + blake3 + thiserror + serde_path_to_error`；`json-schema`（schemars）、`diagnostics-fancy`（miette/ariadne）为可选 feature，避免把渲染库拖进内核/无头构建；`watch`（notify）在 `wb_mod` 或 `wb_headless` 中，不进 `wb_sim`。
- **命名兼容**：草案 02 与 `research-content-creature-rules.md` 多处写 `wb_data`；若主进程不想改全部文档，可令 `wb_data` 成为 `pub use wb_content::*` 的薄壳 crate，或把 `wb_content` 作为 `wb_data` 内的模块 `wb_data::content`；**推荐直接改名并在 02 章登记一次**，避免两个名字长期并存（前作“双真源”教训，`research-prior-lessons.md` L 系列）。

### 5.4 API 边界：数据 API / 加载与补丁 API / 脚本钩子 API / 调试 API

| 边界 | 形态 | 允许 | 禁止 | 归属 |
|---|---|---|---|---|
| **数据 API（只读）** | `ContentDb`（`Arc` 不可变）+ `ContentApi` trait：`get_creature(CreatureId) -> Option<&CreatureDef>`、`iter_kind()`、`by_tag(TagId)`、`rules_for(Trigger)`、`resolve_ref(Ref) -> Option<ContentRef>`、`hash()/revision()` | 任意线程只读；克隆 `Arc`；按 ID/索引/标签查询 | 返回 `&mut`；暴露内部 `HashMap`/可变容器；把 `ContentId` 当索引 | `wb_content::api` |
| **加载/补丁 API** | `ContentBuilder`（仅在 `wb_content`/`wb_mod` 内部）：`load_dir`、`apply_patch`、`finalize() -> Result<ContentDb, Vec<ContentDiagnostic>>` | 解析、继承、补丁、展开、校验、哈希 | 运行期调用；`wb_sim` 持有 | `wb_content`/`wb_mod` |
| **脚本钩子 API** | I-01 的 `BehaviorHost`/`WorldView`/`Intent` + 本项目的 `ContentApi` 只读视图 + RON 元数据注册（自定义 work/event/node 类型 schema） | 纯函数条件/权重、Effect 回调（宿主事务内）、注册元数据（经 V1–V3 校验）、读取 `ContentId`/标签/定义 | 直写世界；持实体引用；tick 热路径调用；绕过内容校验注册类型 | `wb_script` + `wb_content::api`（受 C-04 约束） |
| **调试 API** | `feature = "debug_bridge"`：`content.list/get/explain/validate/reload`（仅单机 SafeFields）、`capabilities`、`did_you_mean`；本地回环 + token + 准入闸 + 有界队列 | 只读发现、诊断、受控热重载 | 任意写世界；无界反射；阻塞模拟线程 | `wb_app`/`wb_headless`（debug feature） |
| **工具 API** | `wb_headless content ...` CLI 与 `wb_content_gen` | 读/写内容文件、生成物、报告 | 绕过校验直接写 `ContentDb` | 工具 crate |

**关键约束**：
- `ContentDb` 一经 `finalize` 不可变（SS14 `Docs.xml`：“Prototypes should never be mutated at runtime”）；热重载通过换整个 `Arc` 实现，而不是内部加锁。
- 实例/组件/存档/事件只存 `ContentId`（或存档内字符串表），不存 `&Def`/`Arc<Def>`/稠密索引跨版本（Porcupine 资产引用不更新、Widelands `modify_unit` 不重算缓存的反例）。
- `wb_sim` 里可把 `ContentId` 缓存为 `CreatureIdx(u16)` 以加速热路径，但必须带 `DataRevision` 或在重载时重建；**索引由排序后的稳定 ID 决定，因此同一 `data_hash` 下索引一致**。

### 5.5 版本化与迁移策略（落地清单）

1. 常量：`CONTENT_SCHEMA_VERSION: u32 = 1`、`CONTENT_API_VERSION: &str = "1.0.0"`、`PRESENTATION_SCHEMA_VERSION: u32 = 1`（可选）。
2. 每个内容包根 `pack.ron`（或 `mod.ron`）声明 `schema: 1`；缺省视为当前版本（仅官方 base 允许缺省，Mod 必须显式）。
3. 迁移链：`migrations/content/v1_to_v2.rs`（纯函数 `fn migrate(value: ContentValue) -> ContentValue`），`wb_content::migrate::migrate_to_latest(value, from) -> Result<ContentValue, MigrationError>`；**在 AST 层迁移后再类型解析**；迁移函数有单元测试 + 旧 fixture。
4. ID 迁移：`migrations/migration.ron`（`Vec<(old_id, Option<new_id>)>`）；读档时把存档/事件里的旧 ID 映射为新 ID；映射不到且定义已删除 → 按 `MissingContentPolicy`（`Placeholder`/`Drop`/`Fail`）处理，默认 `Fail` 并给出清单（单机可 `--allow-missing` 降级）。
5. 存档头记录：`data_hash`、`CONTENT_SCHEMA_VERSION`、`migration_table_hash`、`mod_set_hash`、`rule_hash`；读档时：
   - `data_hash` 相同 → 直接加载；
   - 不同但可迁移（ID 表覆盖所有差异 + 无新增必填语义）→ 迁移并写 `Fact::ContentMigrated`；
   - 否则 → 拒绝并提示缺失内容/版本（不静默 `serde(default)`）。
6. 联机：握手校验 `content_hash` + `rule_hash`；不一致拒绝（MM §3.5）；Mod 集合必须完全一致。
7. 发布规则：ID 不复用；废弃先标 `deprecated: true` 并给 `replaced_by`，至少保留一个大版本；`migration.ron` 只增不减；`CHANGELOG-content.md` 记录每个 `CONTENT_SCHEMA_VERSION` 的迁移步骤。

### 5.6 “数百种生物 × 数万条规则”的组织、索引、校验与测试

**数量与预算（沿用 `research-content-creature-rules.md` 的口径，不另造数字）**：
- 生物：148 个候选清单 → 目标 300–600 个图鉴可见物种；每物种 40–120 行 RON（模板继承后）；约 6 个 `template:*` 大类模板 + 若干抽象模板。
- 规则：约 800–1,200 条手写 `RuleDef`（分 5 个文件）→ 编译展开后 1.6 万–3.3 万条（含子句约 4 万–6 万）；`[设计估算]`。
- 文件规模估算：600 物种 × ~80 行 ≈ 4.8 万行 RON；加上群系/物品/建筑/规则/事件/状态表，总量约 8 万–12 万行 `[设计估算]`；按 50 KB/千行约 4–6 MB 源文本，解析/编译应在数百毫秒量级 `[待验证]`。

**组织**：
- 一物种一文件，按 `species/<类目或群系>/<id>.ron` 分组；模板集中在 `templates/`；规则按域分文件；派生规则用 `rules/derived/*.ron` 模板 + 标签选择器，不在运行时展开。
- 禁止“一个大 RON 文件装 600 物种”（并行解析与 diff 都差）；禁止“每个物种复制 5 份 JSON”（继承/变体解决）。

**编译管线（`ContentBuilder::finalize`）**：
```text
0 scan      : 按层/排序键枚举文件；计算 source_hash；识别 pack.ron/mod.ron
1 parse     : rayon 并行解析每文件为 ContentValue（带 span）；收集 V0 错误
2 inherit   : 建 ID→定义索引；拓扑解析 extends（deferred 队列，环检测）；应用 patch（层序）
3 expand    : variants（父ID.变体名）、stages、Derived 规则模板 × 标签展开 → CompiledRule
4 index     : 每 Kind 按稳定 ID 字节序排序 → 稠密索引；建 TagIndex（位集）、RuleTable（按 trigger
              排序的扁平数组）、RefIndex（正/反向）、loc 表、asset 引用表
5 validate  : V1–V4（结构/引用/语义/审计）；V5 平衡 lint 可选在 CLI 层
6 hash      : data_hash（规范化内容）/ rule_hash / content_hash（每包）；冻结 ContentDb(Arc)
```

**索引结构（建议）**：

| 结构 | 形态 | 用途 | 复杂度/备注 |
|---|---|---|---|
| `KindTable<T>` | `defs: Vec<T>` + 构建期 `BTreeMap<StableId, u32>`；运行期可选 `HashMap<u32>`/完美哈希 | 按 ID 查定义（命令/调试/脚本元数据）；热路径用索引 | 查找 O(1)/O(log N)；索引=排序后位置 |
| `TagIndex` | `TagId → BitSet(N)`（或 `SmallVec<u16>`）+ 反向 `def → tags` | 规则模板展开、栖息/食性/关系匹配、`pair_cache` 预筛 | N=600 时每 tag 75 B 位集；交集/并集 O(N/64)≈10 机器字 |
| `RuleTable` | `by_trigger: [Range<u32>; TRIGGERS]` + `rules: Vec<CompiledRule>`（按 trigger 分组、组内按 `priority DESC, rule_id` 排序） | 事件触发时二分/直接区间扫描；同事件多规则裁决序固定 | 30k 规则 × 约 40–64 B ≈ 1.2–1.9 MB `[设计估算]`；模板来源 `RuleTemplateId` 保留用于 `rule_id` 追溯 |
| `RefIndex` | 正向 `def → Vec<Ref>`、反向 `target → Vec<(from, field, span)>` | V2 引用校验；`explain`/“谁引用了我”；热重载增量重校验 | O(N+E)；删除/改名时快速找受影响者 |
| `pair_cache` | `(CreatureIdx, CreatureIdx) → PairInfo`（稀疏，按 `DataRevision` 失效） | 物种对交互（捕食/恐惧/共生/驯化）查询 | 不建 N×N 稠密矩阵（`research-content-creature-rules.md` §4.2 已论证） |
| `loc` | `LocKey → (zh-CN, en)`（Fluent 编译后的消息资源） | 运行期取文本；V2 校验键存在 | 缺键回退链；伪本地化 |
| `provenance` | `(def_id, field_path) → Vec<Origin>`（仅 debug/`--explain` 构建） | 补丁来源解释 | 可编译期 feature 关闭，零运行期成本 |

**校验与测试的规模策略**：
- **并行解析**（rayon，按文件），**串行合并/校验**（保证诊断顺序确定：按 `(layer, mod_id, path, line)` 排序）。
- V2/V3 用 `TagIndex`/`RefIndex` 避免 O(N²) 物种两两检查；关系对称用稀疏边表；科技/营养级环用 DFS（O(V+E)）；标签模板展开用位集交并。
- 热重载增量：只重解析 `source_hash` 变化的文件；用 `RefIndex` 找反向依赖闭包；重新校验受影响子集；重新哈希（可按文件 Merkle 增量，`[设计估算]` 收益需实测）。
- **内容覆盖报告**：`wb_headless content coverage` 输出每类定义的引用数/规则数/命中数，未覆盖项列表；与 §4.6 的 L3 门禁联动。
- **内容预算门禁**：物种数、规则数、每物种行数、单文件大小、加载耗时、内存、`data_hash` 稳定性——进 CI 报告，防止“内容膨胀悄悄拖垮启动”。

### 5.7 内容制作流程（在 `research-content-creature-rules.md` §6.7 之上补 CLI 面）

```text
① wb_headless content new species --id base:snow_wolf --extends template:canid_base
   （生成骨架 .ron + loc 占位 + 测试夹具占位）
② 编辑 species/.../snow_wolf.ron；wb_headless content fmt
③ wb_headless content validate --strict --watch   # 保存即校验，行列级诊断
④ wb_headless content lint --kind species         # 平衡/引用/本地化/资源
⑤ wb_headless content explain base:snow_wolf.hp   # 字段来源链（可选）
⑥ wb_headless content coverage --scenario zoo     # 新规则是否命中
⑦ wb_headless content test --smoke --seed 135     # eco-run/确定性/回归
⑧ wb_headless content gen --check && cargo test   # 生成物与测试门禁
⑨ 提交：RON + loc + 测试夹具 + （可选）图鉴截图；CI 全绿
```

**新增一个生物的最小改动面**（与 §6.7 一致并量化）：1 个 `.ron`（40–120 行）+ 本地化条目 + 可选 1 个精灵/调色板；**0 行 Rust**（若复用既有 Effect/Condition）；新增 Effect/Condition 才需改 `wb_content` 枚举 + `wb_sim` 执行器 + 测试；新增状态机 = 1 个 `StateTableDef` + 三组测试。目标：常见物种 ≤0.5 人日、神话生物 ≤2 人日 `[设计估算]`（沿用既有估算，未重新实测）。

### 5.8 与 I-01 脚本 API 的边界划分（详见 §7）

- 统一清单 `mod.ron`：`content/patches/interactions` 由 I-03 的 `wb_mod` 处理；`scripts` 段（runtime/abi/hooks/apply_to/budget/capabilities/content_hash）由 I-01 的 `wb_script` 处理；两者在 stage 0 一起做清单校验与依赖求解。
- I-03 给 I-01 的接口：`ContentDb` 只读视图（`get_*`、`by_tag`、`rules_for`、`loc`、`hash`、`revision`）+ 选择器校验（`apply_to: Tags(["species:dragon"])` 中的标签/ID 必须存在）+ 元数据注册 schema（脚本 Mod 想新增 `work`/`event`/`node` 类型，必须在 `content/meta/*.ron` 声明并由 V1–V3 校验，脚本只能按已注册的类型名产出意图）。
- I-01 给 I-03 的接口：脚本字节码/源码哈希进 `rule_hash`；脚本清单/ABI 版本进 Mod 依赖求解；脚本故障 `Fact` 与内容诊断统一进调试面板；脚本不参与 `data_hash`（数据哈希只覆盖内容），但参与 `rule_hash`。

---

## 6. 候选方案与权衡（供 debate.md 使用）

### 6.1 三个（加一个混合）候选

| 维度 | 方案 A：类型即 Schema + 加载期校验 + 生成派生物（保守） | 方案 B：外部 Schema/IDL 优先（DF/LDtk 式） | 方案 C：全动态内容包 + 脚本化扩展（Factorio/Widelands 式） | 方案 D：A + 受控热重载 + I-01 脚本钩子（混合，推荐） |
|---|---|---|---|---|
| 单一事实源 | Rust 类型（最佳） | 外部 schema 文件（需生成器+XSD/CI 守护） | 数据 + 脚本（事实源分散） | Rust 类型 |
| Mod 能力 | 数据定义/补丁；脚本另走 I-01 | 同 A，但跨语言工具强 | 数据 + 运行时脚本改行为，表达力最高 | 数据 + 补丁 + 受限脚本（C-04） |
| 热重载 | 仅新世界 | 可做 SafeFields（需生成物更新） | 全量热重载（最难保确定性） | 三档（默认 NewWorldOnly） |
| 校验/诊断 | 强（类型 + V0–V6） | 最强（schema 可静态校验） | 弱（脚本错误运行期才现） | 强 |
| 工具链成本 | 低–中（schemars/docs/ids） | 高（生成器、双向映射、IDE 插件） | 高（VM/沙箱/预算/ABI） | 中 |
| 确定性风险 | 低 | 低 | 高（脚本/浮点/顺序） | 低–中（脚本受 I-01 约束） |
| 适合阶段 | P0–P1 必做 | P2 可选（若做 Web 编辑器/多语言 Mod 工具） | P3 可选（仅脚本层，且受 C-04） | **P0–P1 核心；P2 热重载；P3 脚本** |

**推荐：方案 D（= A 的全部 + 三档热重载 + I-01 的受控脚本钩子后置）。** 理由：① A 的证据最充分（SS14/CDDA/RimWorld/Factorio 的内容侧都是“宿主类型定义字段 + 数据解析”）；② B 的收益（编辑器/跨语言）可在需要时由“Rust 类型 → JSON Schema”低成本获得，不必把 schema 外置；③ C 的表达力由 I-01 单独承接，避免内容层背 VM/沙箱复杂度；④ 三档热重载吸收 SS14/Minecraft/Bevy 的经验且不牺牲回放/联机确定性。

### 6.2 子决策的权衡表

| 子决策 | 选项 | 建议 | 最强反方论据 | 回应 |
|---|---|---|---|---|
| 主格式 | RON / TOML / JSON / YAML / 自定义文本 DSL | RON | “非 Rust 作者多，JSON/YAML 工具多，RON 编辑器支持差”（SS14 用 YAML 支撑 1.1 万原型） | RON 只用于官方与核心 Mod；JSON 导出 + JSON Schema 覆盖工具链；编辑器支持弱用 `validate --watch` + JSON 视图补；不引入 YAML 解析歧义 |
| Schema 来源 | Rust 类型 / 外部 schema / 双份 | Rust 类型 | “外部 schema 才能让非 Rust 工具生成客户端/编辑器”（LDtk、DF） | 从 Rust 类型生成 JSON Schema/QuickType 式类型给外部工具；避免双份维护 |
| 校验时机 | 仅编译期 / 仅加载期 / 编译期+加载期+CI | 三层 | “加载期校验拖慢启动，应全在 CI 做” | 热重载与 Mod 组合爆炸（N 个 Mod 的补丁结果）无法在 CI 穷举；加载期校验必须存在，但可增量/并行；CI 做全量严格门禁 |
| 热重载默认档 | NewWorldOnly / SafeFields / 全量 | NewWorldOnly（SafeFields 可选） | “Mod 作者改一个数值就要重开世界，体验差” | 单机 debug 默认 SafeFields 白名单；联机/回放严格；`HotDiff` 自动判定，不靠人猜 |
| 继承 | 单父 / 多父 / 无继承 | 单父为主、多父可选 | “多父导致字段来源难查”（SS14 继承链过长） | 默认单父 + 显式 `patch`；多父仅模板组合时允许，`--explain` 给来源链；禁止隐式深合并 |
| 列表语义 | 整体替换 / 递归合并 / 默认追加 | 整体替换，显式 `Append/Prepend` | “Mod 只想加一条饮食项却要复制整个列表”（RimWorld `<li>` 追加更友好） | 提供 `Append` 补丁操作；默认替换避免“列表翻倍”陷阱（MM §3.2.3 已指出） |
| 代码生成 | 无 / 仅 ID+Schema+文档 / 生成全量 Rust 类型 | 仅 ID+Schema+文档 | “生成类型才能类型安全地读内容”（Godot/Bevy 路线） | 本项目 RON 反序列化到 Rust 类型本身就是类型安全；生成全量类型会与 Mod 动态数据冲突 |
| 本地化 | Fluent / JSON / cfg | Fluent | “Fluent 语法有学习成本，JSON 最简单”（Minecraft） | 只对文案作者暴露 `.ftl` 的简单子集；工具导出 CSV；缺键校验在加载期 |

---

## 7. 与 I-01（脚本 API）的边界划分

| 关注点 | I-03 内容 API（本文） | I-01 脚本 API | 共享契约 |
|---|---|---|---|
| 数据 schema | `CreatureDef`/`BiomeDef`/`ItemDef`/`RuleDef`/`StateTableDef`/`UiDef`… | 不定义内容字段；只读 `ContentApi` | `ContentId`/`Kind`/标签/本地化键 |
| 行为扩展 | 闭合变体 DSL（`RuleDef` 的 `when/then`、`Effect`/`Condition` 枚举） | 脚本钩子（条件纯函数/权重数据/Effect 回调/元数据注册），受 C-04 | `Effect`/`Condition` 的枚举是 I-03 的；脚本只能“注册新元数据/返回纯函数结果”，不能新增宿主不认识的写入 |
| 元数据注册 | 校验 `content/meta/*.ron`（新 work/event/node 类型 schema） | 脚本通过已注册类型名产出 `Intent`/`Proposal` | 注册表版本进 `CONTENT_API_VERSION` |
| 清单 | `mod.ron` 的 `content/patches/interactions/lang/ui` 段 | `mod.ron` 的 `scripts` 段（runtime/abi/hooks/apply_to/budget/capabilities/content_hash） | 同一 `mod.ron`、同一次依赖求解与事务启用 |
| 加载管线 | stage 0–6（scan/parse/inherit/expand/index/validate/hash） | 脚本在 stage 0 登记、stage 6 后装配；不在内容编译管线内执行 | `content_hash`（数据）与 `rule_hash`（数据+脚本）分开 |
| 确定性 | `data_hash`（规范内容）、`DataRevision`、热重载三档 | `rule_hash` 含脚本字节码哈希；脚本 RNG/预算/顺序按 I-01 十条 | 回放固定 `rule_hash`；热重载/脚本变化作为外部输入或禁用 |
| 调试 | 内容检查器/`--explain`/`did_you_mean`/诊断 | 脚本观察器/燃料/调用计数/回退记录 | 统一 `Fact` 流与调试面板；`Fact::ModFault` 共用 |
| 沙箱 | 数据 Mod 无代码；补丁闭集；路径限制；体积上限 | Rhai/Luau/WASM 沙箱、燃料、内存、只读快照（I-01） | 未验证 Mod 默认禁用；信任分级；`api_version`/`abi` 协商 |
| 归属/阶段 | P0–P1 必做 | P2（数据 DSL 已够）→ P3（WASM） | I-03 先冻结 schema/ID/哈希/清单，I-01 复用 |

**边界铁律**：I-03 不实现任何脚本 VM；I-01 不定义任何内容字段。两者只通过 `ContentApi`（只读）+ `mod.ron`（清单）+ `rule_hash`（哈希）+ `Fact`（事件）耦合。

---

## 8. 关键待验证问题（供 experiment.md / debate.md）

| # | 问题 | 验证方式 | 判定/影响 |
|---|---|---|---|
| Q1 | RON 的 `SpannedError` 行列 + `serde_path_to_error` 能否覆盖“字段级”诊断？多错误收集是否必须自建 AST 遍历？ | 用 600 物种/30k 规则 fixture 注入 50 类错误，测诊断位置/路径/耗时 | 决定 V0/V1 实现路线与错误码设计 |
| Q2 | `schemars` 1.2.3 对 RON 枚举变体/`Q12` newtype/`deny_unknown_fields` 的 JSON Schema 表达是否满足编辑器与 LLM 工具需要？ | 生成 schema 并用 `jsonschema` 0.66 校验导出 JSON | 决定是否保留 JSON Schema 生成物 |
| Q3 | 加载 600 物种 + 1,000 手写规则（展开 2–5 万）+ 26 群系 + 物品/建筑/科技的实际耗时与内存？并行解析/位集索引收益？ | `criterion` 基准 + 合成内容包；目标 < 300 ms debug / < 100 ms release `[设计估算]`，待测 | 决定是否需要二进制缓存/增量编译 |
| Q4 | `ArcSwap<ContentDb>` + `DataRevision` 热重载的缓存失效成本；`HotDiff` 字段级 diff 在 600 物种/30k 规则上的耗时？ | 基准：改 1 个物种名称/数值，测重编译+diff+换包 | 决定 SafeFields 是否默认开启 |
| Q5 | `data_hash` 的规范化方案（结构体字段序、BTreeMap、整数/定点）在 Windows/Linux 是否稳定？RON 源文件换行/注释是否影响？ | 双平台 CI 计算 + 单测 golden hash | 决定回放/联机握手口径 |
| Q6 | 补丁 provenance 的内存/CPU 成本；是否只在 debug/`--explain` 构建保留？ | 10 个 Mod × 50 补丁 fixture 对比开/关 | 决定默认构建是否带 provenance |
| Q7 | 多 Mod 冲突检测（同 ID、同字段多补丁、补丁目标缺失、`When` 条件）在 50 个 Mod 下的误报/漏报；`interactions` 最后加载是否足够？ | 构造 20 个“互相打补丁”的合成 Mod 集；测加载与报告 | 决定 `wb_mod` 冲突报告策略 |
| Q8 | Fluent 在 Bevy/无头环境的集成：`fluent-bundle` 0.16 加载/回退/伪本地化/占位符校验；是否需要自写导出 CSV 工具？ | 原型：100 条 `creature.*` 键，zh-CN/en/pseudo；测缺键/占位符错误 | 决定本地化格式与工具链 |
| Q9 | 600 物种的“一物种一文件”在 Windows 文件系统/杀毒/CI 上的解析耗时与文件句柄成本；是否需要合并分片（如每群系一文件）？ | 对比 600 文件 vs 30 文件（每文件 20 定义）的加载耗时 | 决定目录组织与打包格式 |
| Q10 | 规则展开（模板 × 标签）在 30k 规则下的编译耗时与规则索引大小；位集 vs `SmallVec` 的 `pair_cache` 命中率？ | 合成内容 + `eco-run` 采样 | 决定 `TagIndex`/`RuleTable` 实现 |
| Q11 | 内容迁移链在 AST 层（`ron::Value`/自建 `ContentValue`）实现的可行性与错误定位质量；旧 fixture 覆盖多少版本？ | 原型：v1→v2 字段改名/枚举增删；golden 迁移测试 | 决定迁移框架 API |
| Q12 | 表格式导入导出（CSV→生成 patch）在 300 行物种表上的 diff 噪声/列稳定性；是否值得做双向编辑？ | 用 148 候选清单导出一版 CSV 再导入 | 决定是否 P1 投入表格管线 |
| Q13 | 是否需要给官方 ID 生成编译期常量（内容增删需重编译）？还是全部运行期字符串查表？ | 对比热路径查询成本与重编译频率 | 决定 `content_ids.rs` 的范围（仅 ID 常量 vs 更多） |
| Q14 | 内容覆盖/平衡 lint 的误报率与作者接受度；哪些 lint 应默认 error/warning？ | 对 148 候选清单跑 lint，人工审阅 | 决定 V5 默认阈值 |
| Q15 | 与 I-01 的清单/哈希耦合：`mod.ron` 同时含 `content` 与 `scripts` 时，依赖求解、启用计划、`content_hash`/`rule_hash` 的边界是否清晰？ | 与 I-01 原型联调一个“数据+脚本”Mod | 决定 §7 契约是否需修订 |

---

## 9. 证据锚点索引

### 9.1 外部网页（均 2026-12-17 抓取；快照在 `web_refs/idea-03/`）

| 编号 | 来源/版本 | URL | 快照文件 | 本文引用要点 |
|---|---|---|---|---|
| W-01 | SS14 Docs《Partial Prototypes》（2026-12-17） | https://docs.spacestation14.com/en/robust-toolbox/partial-prototypes.html | `ss14-partial-prototypes.html/.txt` | `!Partial`/`!Clear`/`!CombineIndex`/`!PartialOnly`；组件字典增删改；`PartialFile/PartialDirectory(path,index)`；`ValidateDirectory(partialNoOriginalError)` |
| W-02 | SS14 Docs《Sandboxing》 | https://docs.spacestation14.com/en/robust-toolbox/sandboxing.html | `ss14-sandboxing.html/.txt` | IL 可验证性 + 成员白名单；`Activator.CreateInstance` 被禁 |
| W-03 | SS14 Docs《Content Manifests》 | https://docs.spacestation14.com/en/robust-toolbox/content-manifests.html | `ss14-content-manifests.html/.txt` | `manifest.yml`：modules/assemblyPrefix/clientAssemblies 等在加载代码前读取 |
| W-04 | SS14 Docs《Serialization》 | https://docs.spacestation14.com/en/robust-toolbox/serialization.html | `ss14-serialization.html/.txt` | `[DataDefinition]`/`[DataField]`、`Validate`、`Copy`、`Composition`；YAML 与数据定义同源 |
| W-05 | SS14 Docs《Fluent and Localization》 | https://docs.spacestation14.com/en/ss14-by-example/fluent-and-localization.html | `ss14-fluent.html/.txt` | Fluent `.ftl` 本地化与键约定 |
| W-06 | Factorio《Data lifecycle》（2.1.28） | https://lua-api.factorio.com/latest/auxiliary/data-lifecycle.html | `factorio-data-lifecycle.html/.txt` | settings/prototype 两阶段；`data`/`-updates`/`-final-fixes` 三轮；依赖链深度+内部名自然序；记录 Mod 改动历史；运行期原型不可改；`on_init/on_load/on_configuration_changed`；migrations |
| W-07 | Factorio《Mod structure》（2.1.28） | https://lua-api.factorio.com/latest/auxiliary/mod-structure.html | `factorio-mod-structure.html/.txt` | `info.json` 字段；依赖前缀 `! ? + (?) ~` 与版本比较符；`factorio_version` 单主版本；`migrations/`、`locale/` |
| W-08 | Factorio《Prototypes》索引（2.1.28） | https://lua-api.factorio.com/latest/prototypes.html | `factorio-prototypes.html/.txt` | 抽象原型；多级继承树；未知属性忽略；缺失属性默认/报错 |
| W-09 | Factorio《Mod portal API》 | https://wiki.factorio.com/Mod_portal_API | `factorio-mod-portal-api.html/.txt` | Mod 发布/检索 API 的存在与版本分发 |
| W-10 | RimWorld Wiki《XML file structure》 | https://rimworldwiki.com/wiki/Modding_Tutorials/XML_file_structure | `rimworld-xml-structure.html/.txt` | `Abstract/Name/ParentName` 继承；核心抽象被重定义的兼容问题；所有 Def 合并为大 XML 导致级联错误 |
| W-11 | RimWorld Wiki《PatchOperations》 | https://rimworldwiki.com/wiki/Modding_Tutorials/PatchOperations | `rimworld-patchoperations.html/.txt` | XPath 补丁；`PatchOperation*` 全表；`<success>Always</success>` 吞错反例；`MayRequire` 可作用于子操作 |
| W-12 | RimWorld Wiki《About.xml》 | https://rimworldwiki.com/wiki/Modding_Tutorials/About.xml | `rimworld-about.html/.txt` | `modDependencies`、`loadBefore/After`、`forceLoadBefore/After`、`incompatibleWith` 及 `*ByVersion` |
| W-13 | RimWorld Wiki《ConfigErrors》 | https://rimworldwiki.com/wiki/Modding_Tutorials/ConfigErrors | `rimworld-configerrors.html/.txt` | `ConfigErrors()` 逐项 yield；启动期红色错误 |
| W-14 | RimWorld Wiki《MayRequire》 | https://rimworldwiki.com/wiki/Modding_Tutorials/MayRequire | `rimworld-mayrequire.html/.txt` | `MayRequire`/`MayRequireAnyOf` 条件加载；packageId 列表 |
| W-15 | RimWorld Wiki《Modifying defs》 | https://rimworldwiki.com/wiki/Modding_Tutorials/Modifying_defs | `rimworld-modifying-defs.html/.txt` | 覆盖/XPath/Comp/DefModExtension/子类化的取舍；同 `defName` 后加载者胜 |
| W-16 | NeoForge Docs《Resource Metadata》（26.1） | https://docs.neoforged.net/docs/resources/metadata | `neoforge-metadata.html/.txt` | `pack.mcmeta` 的 `pack/features/filter/overlays/language` section 与 `MetadataSectionType` |
| W-17 | NeoForge Docs《Reload Listeners》 | https://docs.neoforged.net/docs/resources/reloadlisteners | `neoforge-reloadlisteners.html/.txt` | `PreparableReloadListener`；客户端/服务端重载触发点；离开世界后的数据过期/内存泄漏提醒 |
| W-18 | NeoForge Docs《Data Maps》 | https://docs.neoforged.net/docs/resources/server/datamaps/ | `neoforge-datamaps.html/.txt` | `DataMapType` 为注册表项挂 JSON 数据；路径 `data_maps/<registry>/<id>.json`；Codec 校验 |
| W-19 | NeoForge Docs《Codecs》 | https://docs.neoforged.net/docs/datastorage/codecs | `neoforge-codecs.html/.txt` | `Codec`/`RecordCodecBuilder`/`DataResult`（含 `PartialResult`）/`RegistryOps` |
| W-20 | NeoForge Docs《i18n》 | https://docs.neoforged.net/docs/resources/client/i18n | `neoforge-i18n.html/.txt` | `assets/<modid>/lang/<language>.json` 翻译键→文本；翻译在客户端解析 |
| W-21 | NeoForge Docs《Model Datagen》 | https://docs.neoforged.net/docs/resources/client/models/datagen | `neoforge-models-datagen.html/.txt` | datagen 生成模型 JSON；复杂模型仍用建模软件 |
| W-22 | NeoForge Docs《Registries》 | https://docs.neoforged.net/docs/concepts/registries/ | `neoforge-registries.html/.txt` | 注册表/资源键/命名空间概念 |
| W-23 | misode/mcmeta `versions/data.json`（2026-12-17） | https://raw.githubusercontent.com/misode/mcmeta/summary/versions/data.json | `mcmeta-versions.json` | 478 条版本记录；49 个 release；1.14→26.4 的 `data_pack_version` 4→129（125 个不同值）、`resource_pack_version` 4→104（98 个不同值）；26.4 `data_version=5136` |
| W-24 | Bevy `bevy_asset` 文档（0.20.1） | https://docs.rs/bevy/latest/bevy/asset/index.html | `bevy-asset-index.html/.txt` | `Asset`/`Handle`/`AssetServer`/`Assets<T>`/`AssetLoader`；热重载需 `file_watcher` 或 `watch_for_changes_override`；`AssetEvent`；processed asset（saver/transformer） |
| W-25 | Bevy 示例 `hot_asset_reloading.rs`（main） | https://raw.githubusercontent.com/bevyengine/bevy/main/examples/asset/hot_asset_reloading.rs | `bevy-hot-reload-example.rs` | 修改文件自动重载并立即生效；需 `AssetWatcher`/`file_watcher` |
| W-26 | Bevy 示例 `custom_asset.rs`（main） | https://raw.githubusercontent.com/bevyengine/bevy/main/examples/asset/custom_asset.rs | `bevy-custom-asset-example.rs` | `RonLoader` 加载 `MyDataAsset`；`AssetEvent` 驱动更新；`data/simple_data.ron` 热改 |
| W-27 | Godot Docs《Resources》（stable） | https://docs.godotengine.org/en/stable/tutorials/scripting/resources.html | `godot-resources.html/.txt` | 自定义 `Resource`；`class_name`/`@export`；`.tres` 文本/`.res` 二进制；Inspector 编辑；子资源递归；默认值要求 |
| W-28 | Unity Manual《ScriptableObject》（2022.3） | https://docs.unity3d.com/2022.3/Documentation/Manual/class-ScriptableObject.html | `unity-scriptableobject.html/.txt` | `[CreateAssetMenu]`；编辑期存为 Asset；构建中不能用于保存数据 |
| W-29 | Unity Addressables 2.3.16 文档 | https://docs.unity3d.com/Packages/com.unity.addressables@2.3/manual/index.html | `unity-addressables.html/.txt` | 地址寻址、依赖管理、引用计数/卸载、打包与 Profiler |
| W-30 | JSON Schema《Understanding JSON Schema》 | https://json-schema.org/understanding-json-schema/ | `json-schema-guide.html/.txt` | JSON Schema 作为跨语言数据描述标准（工具链基础） |
| W-31 | LDtk《JSON documentation》1.5.3 | https://ldtk.io/json/ | `ldtk-json.html/.txt` | 纯 JSON 格式；发布 `JSON_SCHEMA.json`/`MINIMAL_JSON_SCHEMA.json` + QuickType；planned deprecations |
| W-32 | Tiled《JSON Map Format》1.12.2 | https://doc.mapeditor.org/en/stable/reference/json-map-format/ | `tiled-json-format.html/.txt` | 地图/图层/图块集/对象/模板的 JSON 表示；无限地图分块 |
| W-33 | Aseprite《Command Line Interface》 | https://www.aseprite.org/docs/cli/ | `aseprite-cli.html/.txt` | `--data <json>`、`--format json-hash|json-array`、`--script`、`--list-tags` 等导出选项 |
| W-34 | crates.io API（2026-12-17 查询） | https://crates.io/api/v1/crates/<name> | `crate-*.json` | schemars 1.2.3、ron 0.12.3、serde_path_to_error 0.1.20、miette 7.6.0、codespan-reporting 0.13.1、ariadne 0.6.0、notify 9.0.0、insta 1.49.0、proptest 1.12.0、criterion 0.8.2、bevy_common_assets 0.18.0、leafwing_manifest 0.8.0、fluent-bundle 0.16.0、jsonschema 0.66.1、typify 0.11.0、hot-lib-reloader 0.8.2 |
| W-35 | ron 源码 `src/error.rs`（master） | https://raw.githubusercontent.com/ron-rs/ron/master/src/error.rs | `ron-error.rs`、`ron-README.md` | `SpannedError { code, span }`；`Position { line, col }`（`ron-error.rs:22,296-298`） |
| W-36 | schemars README（master） | https://raw.githubusercontent.com/GREsau/schemars/master/README.md | `schemars-README.md` | `#[derive(JsonSchema)]` + `schema_for!` 生成 JSON Schema |

> 抓取失败记录：`minecraft.wiki`/`minecraft.fandom.com` 返回 403（Cloudflare），未使用；`docs.rs` 对 ron/schemars 页面在 2026-12-17 晚间超时，改用 GitHub 源码/README（W-35/W-36）与 crates.io 元数据（W-34）。`synthesis/themes/13-data-driven-modding-reverse.md` 不存在。

### 9.2 本地源码/报告锚点（只读抽检，行号以 2026-12-17 工作树为准）

- **SS14**：`14-space-station-14:RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:46,145,150`（ID/Parents/Abstract）；`.../IPrototypeManager.cs:424,592,784`（ValidateDirectory/PartialFile/PartialDirectory）；`.../PrototypeManager.cs:53,341-369`（ReloadPrototypes/`_hasEverBeenReloaded`）；`.../PrototypeManager.ValidateFields.cs:20-40`（ValidateStaticFields）；`.../Docs.xml`（原型不可运行期修改）；`14-space-station-14:Content.YAMLLinter/Program.cs:81-110`（双端校验）；`14-space-station-14:Resources/migration.yml:1-12`（1,184 行）；`reports/14-space-station-14/SUMMARY.md`（11,537 实体原型、2,218 yml、310 集成测试文件）。
- **CDDA**：`18-cataclysm-dda:src/generic_factory.h:146-263,418-429,658-671`；`src/flexbuffer_json.cpp:14,249`；`src/init.cpp:567`（mod_interactions）；`doc/JSON/`（44 份文档）；`reports/18-cataclysm-dda/SUMMARY.md`（1,213 MONSTER/827 copy-from）。
- **Widelands**：`13-widelands:src/logic/map_objects/description_manager.cc:102,132-180,246,268`；`src/logic/map_objects/descriptions.cc:84`（preload.lua）；`src/logic/editor_game_base.cc:324`（postload.lua）；`src/logic/addons.cc:502`（sync_safe）；`src/logic/map_objects/tribes/production_program.cc:1163-1225`；`reports/13-widelands/DEEP_DIVE_economy_lua_network_SUMMARY.md`。
- **KeeperRL**：`07-keeperrl:pretty_archive.cpp:8-12,255-258,378-436`；`content_factory.cpp:62-307`；`reports/07-keeperrl/SUMMARY.md`。
- **df-structures / DFHack**：`36-df-structures:StructType.pm:46,72-100`；`StructFields.pm`；`codegen.pl`；`data-definition.xsd`；`35-dfhack:library/LuaTools.cpp:509`；`library/modules/EventManager.cpp:557`；`reports/36-df-structures/SUMMARY.md`、`reports/35-dfhack/SUMMARY.md`。
- **NeoModLoader**：`31-neomodloader:services/ModEnablePlan.cs:5-20`；`services/ModDepenSolveService.cs:84-109`；`utils/ResourcesPatch.cs:15,158-247`；`api/ModConfig.cs:345-432`；`NeoModLoader.csproj:73-75`；`reports/31-neomodloader/SUMMARY.md`。
- **worldbox-mcp**：`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:23,46-153,146-147`；`docs/game-api-notes.md`；`Threading/MainThreadDispatcher.cs:94-116`；`reports/32-worldbox-mcp/SUMMARY.md`。
- **ZhuluRebuild**：`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:25-27`；`Scripts/Core/ZhuluCompatibilityReport.cs:217`；`Scripts/Gameplay/ModifierPipeline.cs:24-99`；`Scripts/Persistence/ZhuluSaveSchema.cs:25-67`；`Scripts/Persistence/ZhuluSaveCore.cs:21,109-113`；`reports/33-zhulu-rebuild/SUMMARY.md`。
- **蓝图/研究**：`synthesis/blueprint/research-content-creature-rules.md` §2.1–2.6、§3.5–3.6、§6.5–6.7、§8.1–8.2；`synthesis/blueprint/research-multiplayer-mod-llm.md` §3.1–3.7、§5.4（MM-06/MM-09）；`synthesis/CONFLICT_ADJUDICATION.md` A-01–A-03、C-04；`synthesis/blueprint/SHARED_CONTEXT.md` §4 Q3、§5；草案 `02-技术栈与架构.md:27-60,214-252`；`synthesis/ideas/I-01-scriptable-creature-api/exploration.md` §4.3–4.6。

---

## 10. 置信度、局限与未验证项

- **高置信**：外部文档原文要点（SS14 partial/sandboxing/serialization、Factorio data lifecycle/mod structure、RimWorld patches/About.xml/ConfigErrors、NeoForge metadata/reload/codecs/datamaps、Godot/Unity 资源模型、Bevy asset 文档、LDtk JSON Schema、Tiled/Aseprite 导出、crates.io 版本）；本地源码锚点均经 grep/Read 抽检存在（行号附近含所述符号）。
- **中置信**：`mcmeta` 版本统计（由 JSON 直接计算：478 条记录、49 release、125/98 个不同 pack 版本值、26.4 = 129/104/5136）；NeoForge 文档对应 Minecraft 原版行为的部分（DataMap/ReloadListener 为 NeoForge 扩展，原版概念以其文档交叉表述为准）；Factorio 原型继承为“类型树 + 抽象原型”，**未发现实例级 `extends` 字段**（`factorio-prototypes.txt` 检索 `extends` 0 命中），本文按类型级继承表述。
- **未验证/局限**：① 未运行任何基准/原型（只读纪律），§5.6 的耗时/内存/规则展开成本均为 `[设计估算]/[待验证]`；② `minecraft.wiki` 403，未直接读到原版 `pack_format`/DataFixer 文档，相关结论依赖 NeoForge 文档与 `mcmeta` 数据；③ DF raws 本身（`raws/*.txt`）未直接读取，DF 部分以 `df-structures`/`DFHack` 的 IDL/沙箱/事件证据为主；④ `synthesis/themes/13-data-driven-modding-reverse.md` 不存在，未纳入专题层交叉证据；⑤ 方案 D 的“SafeFields `HotDiff` + `ArcSwap`”与“AST 层迁移链”尚未做 Rust 原型，需在 `experiment.md` 验证；⑥ 与 I-01 的 `mod.ron` 合并清单、`rule_hash` 边界需与 I-01 探索/实验对齐（Q15）；⑦ 外部文档版本随时间漂移（Factorio 2.1.28、Bevy 0.20.1、NeoForge 26.1 文档、Unity 2022.3 手册），引用时以快照为准。

