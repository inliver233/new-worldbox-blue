# w06-modloader-wiki 精炼摘要

- 项目：NeoModLoader Wiki（ModTutorialHome，WorldBox 社区 Mod 加载器教程） | 来源：https://github.com/worldboxopenmods/modloader/wiki/ModTutorialHome | commit：`401cc5f2954473aaa7425f27cc6f9a6e5bf0e6f1`（2023-12-24，浅克隆单提交） | 许可证：仓库内未声明
- 技术栈：Unity/Mono + C# + Harmony（教程示例），文档为 Markdown + JSON + C# 代码片段 | 规模：44 篇 `.md`，全文约 2.7 万字符（中文字符约 5,454）；**仅 20 篇有正文（含 1 篇仅标题、1 篇仅迁移提示），20 篇为 `# 占位，略`、1 篇仅标题、3 篇空文件**
- 架构范式：OOP + 数据驱动资产注册表（Asset/Instance 分离）+ 运行时 Harmony 注入的 Listener/Handler 事件枢纽
- 一句话定位：WorldBox 模组加载器 NeoModLoader（NML）的社区开发入门教程集，覆盖工程模板、清单、UI、本地化、配置、资源、特质、监听器、依赖、热重载与上传；核心模拟主题大半未成文。
- 成熟度：停滞/半成品（依据：单提交停在 2023-12-24；24/44 篇无正文；装备页自述“不想写了, 等等吧”；`Home(简体中文).md:3` 称文档已迁往 GitBook）

## 五大精华

1. **Listener/Handler 事件枢纽**：`NeoModLoader.General.Event` 的 `AbstractListener` 与 `AbstractHandler` 一对多（处理只属一个监听），Listener 用 HarmonyTranspiler 注入“依次调用各处理器”，让 Handler 继承抽象类后经 `RegisterHandler` 注册；动机是解决常用事件上 HarmonyPatch 冲突与 Prefix/Postfix 性能问题（`Mod进阶教程2-监听与处理.md:3-4,8-16`）。内置 7 组：CityCreate、ClanCreate、CultureCreate、KingdomSetup、PlotStart、WarStart、WarEnd（`:22-28`）。
2. **Asset 原型 + 注册表 + data 分离**：内容围绕 `Asset`，生物 = `data`（血量/位置/等级）+ `asset`（种族、山地通行等），asset 引用共享省内存（`类介绍-Asset.md:3-11`）；Mod 扩展内容即 `AssetManager.traits.Add(trait)`（`Mod制作教程6-特质.md:30`）、`AssetManager.powers`（`PowerLibrary`，`类介绍-GodPower.md:5`）。`GodPower` 继承 `Asset`，涵盖放生物、改地形、调时间流速等“人为行为”（`:3-5`）。
3. **清单驱动的模组工程与依赖宏**：`mod.json` 含 `name/author/version/description/RepoUrl/iconPath/Dependencies/OptionalDependencies`（`Mod制作教程主页.md:59-74`；`Mod进阶教程6-模组依赖.md:5-7`）；模组 ID 为 `{作者名}.{模组名}`；必需依赖全部存在且正确编译才加载；可选依赖生成宏 `AUTHOR_MODNAME`（`"Inmny.Example-Mod"` → `INMNY_EXAMPLE_MOD`）配合 `#if`（`:11,47-55`）。
4. **配置/本地化/资源三套约定式框架**：`default_config.json` → `Dictionary<string, List<ModConfigItem>>`（类型 `SWITCH/SLIDER/TEXT`，Min/Max 默认 0/1），新增项自动并入玩家长期数据，窗口关闭后统一应用（`Mod制作教程5-模组配置.md:12-31,59`）；`Locales/<语言>.json` 扁平键，缺键 `LocalizedTextManager` 报错（`Mod制作教程3-语言文件.md:3,11`）；`GameResources` 自动扫描，`.meta` 优先于 `sprites.json`（`NCMSSpritesSettings`，Default/Specific 按目录继承覆盖），`.ab`→AssetBundle、其余→TextAsset（`Mod制作教程6-资源加载.md:3-66`）。
5. **交互栏三级 UI 与有限热重载**：`TabManager.CreateTab` → `SetLayout`（栏目列）→ `AddPowerButton` → `UpdateLayout`（`Mod制作教程2-交互栏.md:9-40`）；`PowerButtonCreator.CreateWindowButton/CreateGodPowerButton/CreateToggleButton`（`Mod制作教程4-按钮.md:12,26,39`）；热重载靠 `IReloadable.Reload()` + `[Hotfixable]`，仅可改函数体、加函数为实验性（`Mod进阶教程8-模组重载.md:7-16,20-23`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **单注入点多处理器事件枢纽**：事件扩展从“Mod 数×事件点”收敛，避免补丁冲突（`Mod进阶教程2-监听与处理.md:3-16,22-28`）。
- [Must] **稳定 ID 的 Asset 注册表 + 实例/原型分离**：`Actor = data + ActorAsset`，内容扩展即注册表 Add（`类介绍-Asset.md:3-11`；`Mod制作教程6-特质.md:30`）。
- [Must] **声明式清单 + 必需/可选依赖 + 编译期宏**：`mod.json` 依赖字段与 `#if AUTHOR_MOD` 模式（`Mod进阶教程6-模组依赖.md:5-11,47-55`）。
- [Should] **默认配置落盘与玩家数据自动合并 + 延迟提交**：升级不破坏旧存档（`Mod制作教程5-模组配置.md:12-19,59`）。
- [Should] **目录约约定式资源加载 + 元数据覆盖链**：`GameResources` + `.meta`/`sprites.json` 继承覆盖（`Mod制作教程6-资源加载.md:3-31`）。

## 避坑与不要照抄 Top 3

- **不要照抄 `ItemAsset` 多库共用**：同一类型被 5 个库复用，“语义不一致和字段冗余”，跨库通用字段仅 `id` 与 `base_stats`（`Mod制作教程7-装备.md:5-8,19`）。
- **不要让实例强引用可热替换原型**：`Actor` 直接引用 `ActorAsset`，`AssetLibrary<T>::Add` 覆写不会更新既有引用，只能改字段或手改引用（`Mod进阶教程8-模组重载.md:21`）。
- **注意单向/量纲/路径/重复添加坑**：`oppositeArr` 单向（`Mod制作教程6-特质.md:12`）；`birth` 为 [0,100]（`:15`）；`Reload` 勿重复 `Dictionary::Add`（`Mod进阶教程8-模组重载.md:20`）；开关按钮 `toggle_action` 勿再加 `PowerLibrary::toggleOption`（`Mod制作教程4-按钮.md:44`）；文档自相矛盾待考：Callback 静态性（`Mod制作教程5-模组配置.md:33` vs `:51`）、`cz`=简体中文（`Mod制作教程3-语言文件.md:11`）。

## 独特亮点（其他项目没有的）

- 用 Listener/Handler + HarmonyTranspiler 把“多 Mod 抢同一事件”的冲突面变成单注入点分发（`Mod进阶教程2-监听与处理.md:3-16`）。
- 可选依赖用编译期宏做条件编译（`Mod进阶教程6-模组依赖.md:47-48`），而非运行时反射探测。
- 游戏内发布链：模组列表点击图标 8 次（间隔≤1 秒）等 3 秒弹上传窗口，填创意工坊 `FileId`，按 Discord Modder role / GitHub `WorldBoxOpenMods` 分级，跳过验证归 `Unverified Mod`（`Mod制作教程N-上传.md:9-25`）。
- 与 NCMS 的兼容策略：NCMS 旧模组可直接被 NML 加载；NCMS 仅加载 `Code` 目录，双兼容时把 NML 代码放外面（`Mod进阶教程9-NCMS与NML通用mod.md:7,13`）。
- 调试工具（断点/监视/表达式求值等效）仍属“构思阶段”（`Mod进阶教程10-Debug.md:3`），无现成能力。

## 对自研 WorldBox-like 的关键启示（≤5 条）

1. 插件系统先立“资产注册表 + 稳定字符串 ID + 事件枢纽”两项基础设施，UI/行为入口（`GodPower` 式对象）挂在资产上。
2. 热更新设计时用 ID/句柄间接引用原型，避免 `Actor`→`ActorAsset` 直引导致的热替换失效；资产字段按库拆分，禁大一统 DTO。
3. 配置/本地化/资源统一走“约定目录 + 默认值合并 + 缺键告警 + 元数据继承覆盖”，降低小 Mod 门槛。
4. 依赖系统区分硬依赖（不满足不加载）与可选依赖（编译期条件分支），并保证编译成功≠运行正确、仍需容错。
5. 自研引擎若非 .NET，HarmonyTranspiler 注入不可复用，应以原生事件钩子/脚本层拦截实现同样的“单注入点多处理器”语义。

## 局限与未验证项

- 一手材料薄：仅 19 篇实质正文、中文字符 5,454；24 篇无正文（含生物/建筑/资源/地形/群系/阵营/种族/科技/成就/Plot/战争/属性/灾难/纪元/特效/法术/状态效果/窗口/城市 AI/国家 AI/生物 AI/特殊生物/Harmony）。
- wiki 无源码，所有类型/签名未经源码或运行验证；按边界未读 `repos/31-neomodloader`，未访问 `Home(简体中文).md:3` 指向的 GitBook、`.xml` 文档（`Mod制作教程主页.md:3`）、`WorldBoxDocument`（`类介绍-GodPower.md:7`）。
- 主循环/tick 钩子、世界生成、AI/寻路、宏观规则与更新频率、存档格式/版本迁移、确定性、并发/GPU、渲染解耦、网络：wiki 均零信息，报告写“不适用（wiki 未覆盖）”。
- 文档内部矛盾：Callback 静态性、`cz` 语言代码、`BasicMod`/`IMod` 继承关系需源码核对；热重载底层机制不明。
- 向非 .NET 引擎迁移时 Listener/Handler 注入手段与 Hotfixable 热更不可直接复用 `[推断]`。

## 关键源码路径

> 本仓库仅含 wiki 文档、无源码；以下为本地 wiki 关键页及 wiki 中链接的上游路径线索（未读取、未验证）。

- `web_refs/w06-modloader-wiki/Mod进阶教程2-监听与处理.md:3-35` — Listener/Handler 机制、7 组内置监听。
- `web_refs/w06-modloader-wiki/Mod制作教程主页.md:29-122` — 工程结构、`mod.json`、日志、推荐阅读顺序。
- `web_refs/w06-modloader-wiki/Mod制作教程2-交互栏.md:9-46` — `TabManager`/`PowersTabExtension`。
- `web_refs/w06-modloader-wiki/Mod制作教程4-按钮.md:9-47` — `PowerButtonCreator` 三种工厂。
- `web_refs/w06-modloader-wiki/Mod制作教程5-模组配置.md:7-61` — 配置系统与 `ModConfigItem`。
- `web_refs/w06-modloader-wiki/Mod制作教程6-资源加载.md:3-82` — `GameResources` 与 Sprite 配置。
- `web_refs/w06-modloader-wiki/Mod制作教程6-特质.md:11-31` — `ActorTrait` 与 `AssetManager.traits`。
- `web_refs/w06-modloader-wiki/Mod制作教程7-装备.md:3-25` — `ItemAsset` 五库复用与属性合成。
- `web_refs/w06-modloader-wiki/Mod进阶教程6-模组依赖.md:5-78` — 依赖声明、宏、`BasicMod<ModClass>`。
- `web_refs/w06-modloader-wiki/Mod进阶教程8-模组重载.md:3-23` — `IReloadable`/`Hotfixable` 与陷阱。
- `web_refs/w06-modloader-wiki/类介绍-Asset.md:3-11`、`类介绍-GodPower.md:3-7` — Asset/GodPower 模型。
- 上游线索：`api/IReloadable.cs`、`api/attributes/HotfixableAttribute.cs`、`general/event/listeners/CityCreateListener.cs`、`general/game/ItemAssetCreator.cs`、`utils/SpriteLoadUtils.cs`（见 `Mod进阶教程8-模组重载.md:12,15`、`Mod进阶教程2-监听与处理.md:14`、`Mod制作教程7-装备.md:12`、`Mod制作教程6-资源加载.md:31`）。

## 置信度与推荐精读指数

- 置信度：对“wiki 写了什么”为高（44 篇逐行读取、锚点脚本校验）；对“WorldBox/NML 实际如何实现”为低-中（无源码、半数页面占位） | 精读指数：★★☆☆☆（仅作为 NML 插件/事件/配置/资源设计的二手线索；核心模拟与 AI 无内容） | 原文报告：`reports/w06-modloader-wiki/REPORT.md`（约 12,400 中文字；另见 `APPENDIX.md` 约 5,250 字、`ESSENCE.md` 12 条精华、`READING_LOG.md` 44 页台账、`notes/` 3 篇 Agent Note，清单见 `EXTRA_INDEX.md`）
