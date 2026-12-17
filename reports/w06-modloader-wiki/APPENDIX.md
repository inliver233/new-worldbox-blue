# w06-modloader-wiki 附录：速查索引

> 来源限定：`web_refs/w06-modloader-wiki/`（commit `401cc5f2954473aaa7425f27cc6f9a6e5bf0e6f1`，2023-12-24）。所有行号以本地 `cat -n` 为准。标 `[推断]`/`[归纳]`/`[自述]` 的条目含义见 REPORT.md。

## A. API / 对象模型速查表

### A.1 NeoModLoader 侧（命名空间与类型，均出自教程示例）

| 符号 | 所在命名空间/基类 | 用途 | 关键成员/签名（照录 wiki） | 锚点 |
|---|---|---|---|---|
| `IMod` | — | native mod 入口接口（三种模组格式之一） | — | `Home(English).md:12` |
| `BasicMod` | — | 模板 `ModClass.cs` 继承的便利基类 | — | `Mod制作教程主页.md:53` |
| `BasicMod<ModClass>` | `NeoModLoader.api` | 自引用泛型基类，重写 `OnModLoad()` | `LogInfo(...)`、`GetConfig()["Default"]["WhatToSay"].GetValue() as string` | `Mod进阶教程6-模组依赖.md:56,59-63` |
| `LogInfo` | `BasicMod` 成员（[推断]） | 输出带 `[NML][模组名]` 前缀日志 | — | `Mod进阶教程6-模组依赖.md:63`；`Mod制作教程主页.md:93-98` |
| `IConfigurable` | — | 非 BasicMod 模组接配置系统需实现 | `GetConfig` 提供 `ModConfig` 实例 | `Mod制作教程5-模组配置.md:7` |
| `ModConfig` | — | 配置容器（BasicMod 内置支持） | — | `Mod制作教程5-模组配置.md:7,9` |
| `ModConfigItem` | — | 配置项（见 REPORT 表 6-2） | `Id`,`Type`,`IconPath`,`TextVal`,`FloatVal`,`BoolVal`,`MinFloatVal`,`MaxFloatVal`,`Callback` | `Mod制作教程5-模组配置.md:23-31` |
| `IReloadable` | — | 热重载入口接口 | `Reload()` | `Mod进阶教程8-模组重载.md:12,14` |
| `Hotfixable` | — | 特性，标注可热更函数（含匿名函数） | 可运行时增删 | `Mod进阶教程8-模组重载.md:15,22-23` |
| `TabManager` | `NeoModLoader.General.UI.Tab` | 创建 `PowersTab` | `CreateTab(tabId, nameKey, descKey, iconSprite)` | `Mod制作教程2-交互栏.md:9,15` |
| `PowersTab` | — | 交互栏页签实例 | `AddPowerButton(栏目名, 按钮)`、`UpdateLayout()` | `Mod制作教程2-交互栏.md:34-37` |
| `PowersTabExtension` | `NeoModLoader.General.UI.Tab` | 页签布局扩展方法 | `SetLayout(new List<string>{...})`、`AddPowerButton`、`UpdateLayout` | `Mod制作教程2-交互栏.md:26-37` |
| `PowerButtonCreator` | `NeoModLoader.General` | 按钮工厂 | `CreateWindowButton` / `CreateGodPowerButton` / `CreateToggleButton` | `Mod制作教程4-按钮.md:5-7,12,26,39` |
| `SpriteTextureLoader` | — | 取 Sprite | `getSprite("ui/icons/iconKingdomZones")` | `Mod制作教程2-交互栏.md:14` |
| `LocalizedTextManager` | — | 本地化文本管理 | 缺键时抛错 | `Mod制作教程3-语言文件.md:3` |
| `AbstractListener` | `NeoModLoader.General.Event` | 监听器基类 | 可继承自建监听器 | `Mod进阶教程2-监听与处理.md:8,33` |
| `AbstractHandler` | `NeoModLoader.General.Event` | 处理器抽象基类 | 继承实现抽象方法，经监听器 `RegisterHandler` 静态函数注册 | `Mod进阶教程2-监听与处理.md:8,16` |
| `CityCreateListener` / `ClanCreateListener` / `CultureCreateListener` / `KingdomSetupListener` / `PlotStartListener` / `WarStartListener` / `WarEndListener` | `NeoModLoader.General.Event` | 七组内置监听器 | 对应 Handler 见 REPORT 第 5 章表 | `Mod进阶教程2-监听与处理.md:22-28` |
| `NCMSSpritesSettings` | — | `sprites.json` 解析对象（`utils/SpriteLoadUtils.cs`） | `Default`/`Specific[]` | `Mod制作教程6-资源加载.md:31` |
| `ItemAssetCreator` | `general/game/ItemAssetCreator.cs` | 创建 `ItemAsset` 的辅助入口（wiki 仅链接未展开） | 参数即各库有效字段 | `Mod制作教程7-装备.md:12` |

### A.2 WorldBox 本体对象（教程中出现的）

| 符号 | 关系 | 要点 | 锚点 |
|---|---|---|---|
| `Asset` | 基类 | 一类对象的共同信息；按引用共享省内存 | `类介绍-Asset.md:3-11` |
| `data`（生物实例态） | 与 asset 配对 | 当前血量、位置、等级等 | `类介绍-Asset.md:7-9` |
| `Actor` | 实体 | 直接引用 `ActorAsset` 实例；有效属性 = 各装备/词条 `base_stats` 之和 | `Mod进阶教程8-模组重载.md:21`；`Mod制作教程7-装备.md:23` |
| `ActorAsset` | 继承 `Asset` | 种族、能否在山地行走等 | `类介绍-Asset.md:9`；`Mod进阶教程8-模组重载.md:21` |
| `ActorTrait` | 资产 | 字段见 REPORT 表 6-3；`AssetManager.traits.Add(trait)` 注册 | `Mod制作教程6-特质.md:11-30` |
| `TraitType` / `TraitGroup` / `S` | 枚举/静态索引 | 示例 `TraitType.Positive`、`TraitGroup.fun`、`S.damage` | `Mod制作教程6-特质.md:23,25,28` |
| `ItemAsset` | 资产 | 被 `ItemAccessoryMaterialLibrary`、`ItemArmorMaterialLibrary`、`ItemLibrary`、`ItemModifierLibrary`、`ItemWeaponMaterialLibrary` 共用；通用字段仅 `id`、`base_stats` | `Mod制作教程7-装备.md:5-6,19` |
| `GodPower` | 继承 `Asset` | 人为行为：放置生物、修改地形、调整时间流速、调整显示内容；`toggle_action` | `类介绍-GodPower.md:3-5`；`Mod制作教程4-按钮.md:44` |
| `PowerLibrary` | `AssetManager.powers` | 管理 GodPower；含 `toggleOption` | `类介绍-GodPower.md:5`；`Mod制作教程4-按钮.md:44` |
| `PowerButton` | 按钮对象 | 教程仅标题页，无字段 | `类介绍-PowerButton.md:1` |
| `AssetManager` | 资产总管 | `.traits`（特质表）、`.powers`（`PowerLibrary`） | `Mod制作教程6-特质.md:30`；`类介绍-GodPower.md:5` |
| `AssetLibrary<T>` | 泛型资产库 | `Add` 覆写不完全安全 | `Mod进阶教程8-模组重载.md:21` |
| `WorldBoxDocument` | 外部文档 | `GodPower` 字段含义所在，不在本仓库 | `类介绍-GodPower.md:7` |

### A.3 `mod.json` 与工程文件速查

| 文件 | 作用 | 锚点 |
|---|---|---|
| `mod.json` | 清单：`name`/`author`/`version`/`description`/`RepoUrl`/`iconPath`/`Dependencies`/`OptionalDependencies` | `Mod制作教程主页.md:59-74`；`Mod进阶教程6-模组依赖.md:5` |
| `ModClass.cs` | 模组主类，含 `BasicMod`/`BasicMod<T>` 继承与 `OnModLoad` | `Mod制作教程主页.md:53`；`Mod进阶教程6-模组依赖.md:59` |
| `default_config.json` | 解析为 `Dictionary<string, List<ModConfigItem>>`，默认值写入玩家长期数据 | `Mod制作教程5-模组配置.md:12-19` |
| `Locales/en.json`、`cz.json`、`ch.json` | 本地化键值；语言代码照录（`cz`=简体中文可疑） | `Mod制作教程3-语言文件.md:5,11` |
| `icon.png` | 模组图标 | `Mod制作教程主页.md:49` |
| `Properties/AssemblyInfo.cs`、`.csproj`、`.sln`、`.gitignore` | 工程骨架 | `Mod制作教程主页.md:33-47` |
| `GameResources/`（及 `sprites.json`、`.meta`、`.ab`） | 资源自动加载目录与配置 | `Mod制作教程6-资源加载.md:3-31` |

## B. 教程页面索引（44 篇逐篇要点）

### B.1 首页与入口（5 篇）

1. `Home.md` — 仅中英文语言徽章链接（`:3-4`）。
2. `Home(English).md` — 模组格式总览：native `IMod` / BepInEx / NCMS，引导到 `ModTutorialHome`（`:9-16`）。
3. `Home(简体中文).md` — 一行迁移提示，指向 GitBook（`:3`）。
4. `ModTutorialHome.md` — 英文总教程（1. 前置；2. 工程创建/文件结构/`mod.json`/`ModClass.cs`；2~N 节无英文版）。
5. `Mod制作教程主页.md` — 中文总教程：前置、模板、文件结构、`mod.json`、日志示例、章节目录与“推荐的内容”顺序（`:114-122`）。

### B.2 基础教程（`Mod制作教程*`，27 篇）

6. `Mod制作教程2-交互栏.md` — **有正文**：`TabManager.CreateTab` + `SetLayout`/`AddPowerButton`/`UpdateLayout`。
7. `Mod制作教程3-语言文件.md` — **有正文**：`Locales/语言代码.json` 键值、缺键 `LocalizedTextManager` 报错。
8. `Mod制作教程4-按钮.md` — **有正文**：`CreateWindowButton`/`CreateGodPowerButton`/`CreateToggleButton` 参数表与本地化键。
9. `Mod制作教程5-模组配置.md` — **有正文**：`IConfigurable`/`ModConfig`、`default_config.json` schema、`ModConfigItem` 字段、回调、关闭窗口后生效。
10. `Mod制作教程6-特质.md` — **有正文**：`ActorTrait` 字段示例、`oppositeArr` 单向、`birth` [0,100]、locale key、`AssetManager.traits.Add`。
11. `Mod制作教程6-资源加载.md` — **有正文**：`GameResources` 自动加载、`.meta`/`sprites.json`/`NCMSSpritesSettings`、`.ab`/TextAsset。
12. `Mod制作教程7-装备.md` — **部分正文**：`ItemAsset` 五库复用、`id`+`base_stats`、装备属性合成公式；后续三节空白（`:28-36`）。
13. `Mod制作教程8-生物.md` — 占位（6 字符）。
14. `Mod制作教程9-建筑.md` — 占位。
15. `Mod制作教程10-资源.md` — 占位。
16. `Mod制作教程11-地形.md` — 占位。
17. `Mod制作教程12-群系.md` — 占位。
18. `Mod制作教程13-阵营.md` — 占位。
19. `Mod制作教程14-种族.md` — 占位。
20. `Mod制作教程15-科技.md` — 占位。
21. `Mod制作教程16-成就.md` — 占位。
22. `Mod制作教程17-Plot.md` — 占位。
23. `Mod制作教程18-战争.md` — 占位。
24. `Mod制作教程19-属性.md` — 占位。
25. `Mod制作教程20-灾难.md` — 占位。
26. `Mod制作教程21-纪元.md` — 空文件（0 字节）。
27. `Mod制作教程22-特效.md` — 占位。
28. `Mod制作教程23-法术.md` — 占位。
29. `Mod制作教程24-状态效果.md` — 空文件。
30. `Mod制作教程25-窗口.md` — 占位。
31. `Mod制作教程N-上传.md` — **有正文**：点击图标 8 次/间隔≤1 秒/等 3 秒弹出上传窗口；`FileId`；Discord/GitHub 身份验证；`Unverified Mod`。

### B.3 进阶教程（`Mod进阶教程*`，10 篇）

32. `Mod进阶教程1-Harmony.md` — 占位。
33. `Mod进阶教程2-监听与处理.md` — **有正文**：Listener/Handler 动机、一对多、HarmonyTranspiler、7 组内置监听表、扩展途径。
34. `Mod进阶教程3-城市AI.md` — 空文件。
35. `Mod进阶教程4-国家AI.md` — 占位。
36. `Mod进阶教程5-生物AI.md` — 占位。
37. `Mod进阶教程6-模组依赖.md` — **有正文**：`Dependencies`/`OptionalDependencies`、ID `作者.模组名`、`CompiledMods`、编译宏 `INMNY_EXAMPLE_MOD`、`BasicMod<ModClass>` 示例。
38. `Mod进阶教程7-特殊生物.md` — 占位。
39. `Mod进阶教程8-模组重载.md` — **有正文**：`IReloadable`/`Hotfixable`、重载限制、`ActorAsset` 引用陷阱、`Dictionary::Add` 陷阱。
40. `Mod进阶教程9-NCMS与NML通用mod.md` — **有正文**：NCMS 旧式写法仍可被 NML 加载；NCMS 只加载 `Code` 文件夹；双兼容把 NML 代码放外面。
41. `Mod进阶教程10-Debug.md` — 两行占位：调试工具仍在开发，断点/监视/表达式求值在构思阶段。

### B.4 类介绍（3 篇）

42. `类介绍-Asset.md` — **有正文**：Asset 定义、生物 `data+asset` 拆分、引用共享。
43. `类介绍-GodPower.md` — **有正文**：继承 `Asset`、`AssetManager.powers`、行为范围、指向 `WorldBoxDocument`。
44. `类介绍-PowerButton.md` — 仅标题 `# PowerButton`。

**统计**：44 篇中 20 篇有正文（含仅标题 1 篇、仅迁移提示 1 篇），3 篇 0 字节，21 篇 `# 占位，略`/仅标题。

## C. 证据锚点索引（41 条）

| # | 锚点 | 证据内容 |
|---|---|---|
| 1 | `Home(English).md:9-14` | NML 支持三种模组格式：`IMod` native、BepInEx 插件、NCMS 模组 |
| 2 | `Home(简体中文).md:3` | 文档迁移至 GitBook（链接，未访问） |
| 3 | `ModTutorialHome.md:21` | 以 `ModTemplate` 仓库为模板克隆到 Mods 文件夹 |
| 4 | `ModTutorialHome.md:29-43` | 模板目录树（Locales、Properties、ModClass.cs、csproj、sln、default_config.json、icon.png、mod.json） |
| 5 | `ModTutorialHome.md:55-63` | `mod.json` 基础字段示例 |
| 6 | `Mod制作教程主页.md:3` | “具体的文档见 .xml 文件” |
| 7 | `Mod制作教程主页.md:74` | 字段释义；`RepoUrl` 可省；`iconPath` 从模组文件夹起算 |
| 8 | `Mod制作教程主页.md:91` | 命名空间 `CHANGEME` 需替换以保证不重复 |
| 9 | `Mod制作教程主页.md:93-98` | 启动日志 `OnLoad` / `Hello World!` / `Loaded` |
| 10 | `Mod制作教程主页.md:105-112` | 教程目录（2~7 节链接） |
| 11 | `Mod制作教程主页.md:114-122` | “推荐的内容”阅读顺序（交互栏、语言文件、模组配置、资源、依赖、重载、NCMS、上传） |
| 12 | `Mod制作教程2-交互栏.md:9,14-15` | `TabManager.CreateTab` 与 `SpriteTextureLoader.getSprite` 示例 |
| 13 | `Mod制作教程2-交互栏.md:18` | `TabId` 必须与其他模组不同 |
| 14 | `Mod制作教程2-交互栏.md:26-40` | `PowersTabExtension` 的 `SetLayout`/`AddPowerButton`/`UpdateLayout`；栏目从左到右带分割线 |
| 15 | `Mod制作教程3-语言文件.md:3` | 缺 locale 时 `LocalizedTextManager` 抛错、显示键名 |
| 16 | `Mod制作教程3-语言文件.md:11` | 语言文件命名 `语言代码.json`；`cz`=简体中文、`en`=英语、`ch`=繁体中文 |
| 17 | `Mod制作教程4-按钮.md:5-7` | `PowerButtonCreator` 在 `NeoModLoader.General`；与 NCMS 不同、方法分离 |
| 18 | `Mod制作教程4-按钮.md:12,17-21` | `CreateWindowButton` 签名、参数表、locale 键 `ButtonId`/`ButtonId Description`/`WindowId Title` |
| 19 | `Mod制作教程4-按钮.md:26,31` | `CreateGodPowerButton`；需先创建并添加 GodPower |
| 20 | `Mod制作教程4-按钮.md:39,44` | `CreateToggleButton`；`toggle_action` 不应自行添加 `PowerLibrary::toggleOption` |
| 21 | `Mod制作教程5-模组配置.md:7-13` | `IConfigurable`/`GetConfig`/`ModConfig`；BasicMod 用 `default_config.json`；默认值写入玩家长期数据并自动补新增项 |
| 22 | `Mod制作教程5-模组配置.md:19,23-31` | `Dictionary<string, List<ModConfigItem>>`；9 个字段；SLIDER 默认范围 0–1 |
| 23 | `Mod制作教程5-模组配置.md:33,40,51` | 回调 `"ExampleType:ExampleCallbackMethod"`；文本称静态、示例为实例方法（矛盾） |
| 24 | `Mod制作教程5-模组配置.md:59,61` | 窗口关闭后一并应用；需为 `groupId` 与 `Id` 提供语言文本 |
| 25 | `Mod制作教程6-特质.md:11-15` | `ActorTrait`；`oppositeArr` 单向；`path_icon` 根目录起；locale `trait_{id}`/`trait_{id}_info`；`birth` [0,100] |
| 26 | `Mod制作教程6-特质.md:20-30` | `ActorTrait` 初始化示例与 `AssetManager.traits.Add(trait)` |
| 27 | `Mod制作教程6-资源加载.md:3-11` | `GameResources` 自动加载；不加载 `GameResourcesReplace` 与 `.` 开头项；图片/`.ab`/TextAsset 映射 |
| 28 | `Mod制作教程6-资源加载.md:21,27-31` | `.meta` 优先于 `sprites.json`；`sprites.json` 同目录及子目录覆盖；解析为 `NCMSSpritesSettings` |
| 29 | `Mod制作教程6-资源加载.md:37-66` | `Default`/`Specific`/`Path`/`PixelsPerUnit`/`PivotX,Y`/`RectX,Y` 及默认值 |
| 30 | `Mod制作教程7-装备.md:3-25` | `ItemAsset` 被 5 个库复用；“语义不一致和字段冗余”；通用字段 `id`/`base_stats`；装备属性合成公式 |
| 31 | `Mod制作教程N-上传.md:9-25` | 8 次点击/≤1 秒/3 秒；`FileId`；Discord Modder role 或 GitHub `WorldBoxOpenMods`；跳过验证归 `Unverified Mod` |
| 32 | `Mod进阶教程2-监听与处理.md:3-4,8-16` | Listener/Handler 动机（补丁冲突与性能）；一对多；HarmonyTranspiler 注入；抽象类 + `RegisterHandler` |
| 33 | `Mod进阶教程2-监听与处理.md:22-28,33-35` | 7 组内置 Listener/Handler 表；继承 `AbstractListener`/Issue/PR 扩展 |
| 34 | `Mod进阶教程6-模组依赖.md:5-7,11,24,47-48` | 必需/可选依赖；ID `{作者名}.{模组名}`；全部存在且正确编译才加载；`CompiledMods` 目录；宏规则 |
| 35 | `Mod进阶教程6-模组依赖.md:59-78` | `BasicMod<ModClass>`、`OnModLoad`、`LogInfo`、`GetConfig()["Default"]["WhatToSay"].GetValue()`、`#if` 与 `DefineConstants` |
| 36 | `Mod进阶教程8-模组重载.md:7-8,12-16` | 重载限制（仅函数体、加函数实验性）；`IReloadable`/`Reload`/`Hotfixable`/重载按钮 |
| 37 | `Mod进阶教程8-模组重载.md:20-23` | 不重复 `Dictionary::Add`；`AssetLibrary<T>::Add` 与 `ActorAsset` 引用陷阱；匿名函数热更 |
| 38 | `Mod进阶教程9-NCMS与NML通用mod.md:7,13,16` | NCMS 写法被 NML 加载但无新特性；NCMS 仅加载 `Code` 目录；或放弃兼容 |
| 39 | `Mod进阶教程10-Debug.md:1-3` | 调试工具占位，断点/监视/表达式求值仍处构思阶段 |
| 40 | `类介绍-Asset.md:3-11` | Asset 定义；生物 data+asset 组成；引用共享省内存 |
| 41 | `类介绍-GodPower.md:3-7` | GodPower 涵盖的人为行为；继承 Asset、归 `AssetManager.powers`；字段见 `WorldBoxDocument` |

（注：表中“锚点”列为简写，实际路径均在 `web_refs/w06-modloader-wiki/` 下；第 1 行起共 41 条，覆盖全部有正文页面。）

## D. 术语速查

| 术语 | 含义（据 wiki） | 锚点 |
|---|---|---|
| NML (NeoModLoader) | WorldBox 的社区模组加载器，支持 `IMod`/BepInEx/NCMS 三种模组 | `Home(English).md:9-16` |
| NCMS | NML 之前的旧模组系统，仅加载 `Code` 目录内文件为代码 | `Mod进阶教程9-NCMS与NML通用mod.md:13` |
| BepInEx | 通用 Unity 插件框架，NML 兼容其插件 | `Home(English).md:13,18` |
| BasicMod / BasicMod<T> | NML 提供的模组基类，自带配置、日志、语言文件支持 | `Mod制作教程主页.md:53`；`Mod制作教程5-模组配置.md:9`；`Mod进阶教程6-模组依赖.md:59` |
| PowersTab | 交互栏页签，含若干按钮子栏目 | `Mod制作教程2-交互栏.md:3,40` |
| PowerButton | 交互栏按钮（窗口按钮/GodPower 按钮/开关按钮） | `Mod制作教程4-按钮.md` |
| GodPower | 神力，代表几乎所有人为行为（放生物、改地形、调速等） | `类介绍-GodPower.md:3-5` |
| Asset / AssetManager / AssetLibrary<T> | 共享原型资产 / 资产总管 / 泛型资产库 | `类介绍-Asset.md:3-11`；`类介绍-GodPower.md:5`；`Mod进阶教程8-模组重载.md:21` |
| ActorTrait / TraitType / TraitGroup | 特质资产及其类型、分组 | `Mod制作教程6-特质.md:11-25` |
| ItemAsset | 同时充当材料、装备、词条、物品的资产类型 | `Mod制作教程7-装备.md:3-25` |
| Listener / Handler | 事件监听器（注入点）与处理器（多实例，订阅监听） | `Mod进阶教程2-监听与处理.md:8-16` |
| HarmonyTranspiler | Harmony 的方法体改写补丁类型，被 Listener 用来注入调用处理器的代码 | `Mod进阶教程2-监听与处理.md:12` |
| Plot | 游戏事件（macro 对象，`PlotStartListener` 说明“事件开始”） | `Mod进阶教程2-监听与处理.md:26` |
| Hotfixable / IReloadable | 可热更函数特性 / 可重载模组接口 | `Mod进阶教程8-模组重载.md:12-15` |
| CompiledMods | `worldbox_Data/StreamingAssets/mods/NML/CompiledMods`，可供其他模组引用 dll | `Mod进阶教程6-模组依赖.md:24` |
| `Unverified Mod` | 未通过 Discord/GitHub 身份验证上传模组的分类 | `Mod制作教程N-上传.md:25` |
| `GameResources` / `GameResourcesReplace` | 自动资源扫描目录（后者不再加载） | `Mod制作教程6-资源加载.md:3-5` |
| `sprites.json` / `.meta` | 两种 Sprite 元数据配置，后者优先 | `Mod制作教程6-资源加载.md:17-31` |
| `default_config.json` | 模组默认配置，落盘到玩家长期数据 | `Mod制作教程5-模组配置.md:9-13` |

## E. 未验证项清单

1. 所有 C# 类型/方法/命名空间的真实签名与版本归属（wiki 无源码；未读 `repos/31-neomodloader`）。
2. `cz.json` 是否真为简体中文、`ch.json` 是否真为繁体中文（`Mod制作教程3-语言文件.md:11` 照录，疑似笔误）。
3. 配置 `Callback` 究竟要求静态还是实例方法（`Mod制作教程5-模组配置.md:33` vs `:51` 矛盾）。
4. `BasicMod`、`BasicMod<T>`、`IMod` 三者的准确继承/实现关系（`Home(English).md:12`、`Mod制作教程主页.md:53`、`Mod进阶教程6-模组依赖.md:59` 拼合推断）。
5. 每帧/世界 tick 钩子、主循环、固定步长、时间流速实现（wiki 无正文；`Mod进阶教程1-Harmony.md` 占位）。
6. 监听器 Handler 的方法签名、调用顺序、异常隔离、线程模型（`Mod进阶教程2-监听与处理.md` 未写）。
7. 生物/建筑/资源/地形/群系/阵营/种族/科技/成就/Plot/战争/属性/灾难/纪元/特效/法术/状态效果/窗口/城市 AI/国家 AI/生物 AI/特殊生物 的 API（对应页面为占位或空文件）。
8. `ItemAsset` 在各 `Item.*Library` 的有效字段全集、`ItemAssetCreator` 参数（`Mod制作教程7-装备.md:28-36` 未完成）。
9. `PowerButton` 字段、窗口系统、`CreateWindowButton` 所指窗口的创建方式（`类介绍-PowerButton.md` 仅标题，`Mod制作教程25-窗口.md` 占位）。
10. 热重载底层机制（是否使用 .NET 方法体替换/Detour）、`AssetLibrary<T>::Add` 覆写的完整安全边界（`Mod进阶教程8-模组重载.md:21` 仅举 `ActorAsset`）。
11. GitBook 中文文档、`.xml` 文档注释、`WorldBoxDocument`、`ModTemplate`/`ModExample` 仓库内容（未抓取/未读取）。
12. 模组上传到 Steam 创意工坊的服务端流程、审核与 `FileId` 语义（`Mod制作教程N-上传.md` 仅客户端步骤）。
13. `GameResources` 扫描顺序、重名资源覆盖规则、`.ab` 加载后的绑定方式（`Mod制作教程6-资源加载.md` 未写）。
14. 实际性能数据（Listener 相比 Harmony Prefix/Postfix 的开销量化）、存档格式、多人/网络（wiki 零信息）。

## F. 关键常量与参数表（阈值 / 默认值 / 上限 / 规则，全部出自 wiki 原文）

| 类别 | 常量/参数 | 取值 | 说明与触发条件 | 锚点 |
|---|---|---|---|---|
| 配置 | `MinFloatVal` 默认 | `0` | `SLIDER` 最小值缺省 | `Mod制作教程5-模组配置.md:29` |
| 配置 | `MaxFloatVal` 默认 | `1` | `SLIDER` 最大值缺省 | `Mod制作教程5-模组配置.md:30` |
| 配置 | 控件类型 | `SWITCH` / `SLIDER` / `TEXT` | 其他 `Type` 值未定义为有效 | `Mod制作教程5-模组配置.md:24` |
| 配置 | 生效时机 | 窗口关闭后统一应用 | 修改期间不同步 | `Mod制作教程5-模组配置.md:59` |
| 配置 | 回调格式 | `"ExampleType:ExampleCallbackMethod"` | 示例值类型为 `float` | `Mod制作教程5-模组配置.md:40,51` |
| 特质 | `birth` 范围 | `[0, 100]`，示例 `50f`=50% | 不是 [0, 1] | `Mod制作教程6-特质.md:15,24` |
| 特质 | 示例属性加成 | `trait.base_stats[S.damage] = 10` | 10 点攻击力加成 | `Mod制作教程6-特质.md:28` |
| 特质 | locale 键 | `trait_{id}`、`trait_{id}_info` | 名称与描述 | `Mod制作教程6-特质.md:14` |
| 特质 | `oppositeArr` | 单向 | 添加 A 时移除 A 所列 B；反之不保证 | `Mod制作教程6-特质.md:12` |
| 资源 | 隐藏项规则 | `.` 开头的文件/文件夹不自动加载 | 如 `.git`、`.DS_Store`；`GameResourcesReplace` 不加载 | `Mod制作教程6-资源加载.md:5` |
| 资源 | 类型映射 | `.png/.jpg/.jpeg`→`Sprite`；`.ab`→`AssetBundle`；其余→`TextAsset` | `.meta`/`sprites.json` 本身不是资源 | `Mod制作教程6-资源加载.md:9-11` |
| 资源 | 元数据优先级 | `.meta` > `sprites.json`；子目录配置 > 上级目录配置 | `Specific` > `Default` | `Mod制作教程6-资源加载.md:21,29,58-60` |
| 资源 | `PixelsPerUnit` 默认 | `1` | Sprite 单位像素数 | `Mod制作教程6-资源加载.md:63` |
| 资源 | `PivotX`/`PivotY` 默认 | `0.5` / `0.5` | 中心点相对位置 | `Mod制作教程6-资源加载.md:64` |
| 资源 | `RectX`/`RectY` 默认 | `0` / `0` | 左下角 | `Mod制作教程6-资源加载.md:65` |
| 依赖 | 模组 ID 格式 | `{作者名}.{模组名}`，例 `Inmny.Example-Mod` | 依赖数组元素 | `Mod进阶教程6-模组依赖.md:7` |
| 依赖 | 可选依赖宏 | 大写、非字母数字→`_`；`INMNY_EXAMPLE_MOD` | 可选依赖存在且正确编译时定义 | `Mod进阶教程6-模组依赖.md:47-48` |
| 依赖 | dll 目录 | `worldbox_Data/StreamingAssets/mods/NML/CompiledMods` | 编译产物/引用来源 | `Mod进阶教程6-模组依赖.md:24` |
| 热重载 | 可改范围 | 仅函数体；新增函数为实验性 | 不可改函数定义 | `Mod进阶教程8-模组重载.md:7-8` |
| 上传 | 点击次数/间隔 | 连续 8 次、每次间隔 ≤ 1 秒 | 少一次或多于 1 秒不触发 | `Mod制作教程N-上传.md:9` |
| 上传 | 等待时间 | 3 秒 | 弹出上传窗口 | `Mod制作教程N-上传.md:11` |
| 上传 | 身份要求 | Discord Modder role 或 GitHub 组织 `WorldBoxOpenMods` | 否则跳过验证归 `Unverified Mod` | `Mod制作教程N-上传.md:21-25` |
| 事件 | 内置 Listener 数 | 7 组 | CityCreate/ClanCreate/CultureCreate/KingdomSetup/PlotStart/WarStart/WarEnd | `Mod进阶教程2-监听与处理.md:22-28` |
| 本地化 | 语言代码 | `en`=英语、`cz`=简体中文、`ch`=繁体中文 | 照录原文；`cz` 作简体中文不合惯例，待核 | `Mod制作教程3-语言文件.md:11` |
| 日志 | 加载日志行 | `[NML][<模组名>]: OnLoad` / 用户日志 / `Loaded` | 模板默认输出示例 | `Mod制作教程主页.md:93-98` |
| 模板 | 目录项 | `Locales/{en,cz}.json`、`Properties/AssemblyInfo.cs`、`.gitignore`、`ModClass.cs`、`ModTemplate.csproj`、`ModTemplate.sln`、`default_config.json`、`icon.png`、`mod.json` | 共 9 项（2 个目录 + 7 文件） | `Mod制作教程主页.md:33-47` |

## G. 核心流程伪代码 / 公式（≥3 段，按 wiki 原文与示例整理）

**G.1 模组加载与依赖判定（伪代码，`[归纳]` 自 `Mod进阶教程6-模组依赖.md:5-11,24,47-48,59-67` 与 `Mod制作教程主页.md:59-99`）**

```
on WorldBoxStartup():
    for dir in scan(Mods/):                          # 模组安装目录（主页:25）
        manifest = parseJson(dir/"mod.json")         # 字段见 表 6-1
        if not all(compileOk(d) and exists(d) for d in manifest.Dependencies):
            log("skip " + manifest.name + ": required dependency missing"); continue
        symbols = {}
        for d in manifest.OptionalDependencies:
            if exists(d) and compileOk(d):
                symbols[macroName(d)] = true         # "Inmny.Example-Mod" -> "INMNY_EXAMPLE_MOD"
        # macroName: toUpper，所有非字母数字替换为 '_'（进阶6:47-48）
        compiled = compile(dir, defineSymbols=symbols)   # 产物 -> worldbox_Data/StreamingAssets/mods/NML/CompiledMods
        loadAssembly(compiled)                       # BasicMod<T> 构造/初始化
        log("[NML][" + manifest.name + "]: OnLoad")  # 基类日志（主页:93-96）
        mod.OnModLoad()                              # 用户代码入口（进阶6:61）
        log("[NML][" + manifest.name + "]: Loaded")  # （主页:97）
        registerInModManagerUI(mod, manifest)        # 主页:99
```

**G.2 配置加载与合并（伪代码，`[归纳]` 自 `Mod制作教程5-模组配置.md:7-19,23-31,59`；取值示例 `Mod进阶教程6-模组依赖.md:63`）**

```
loadModConfig(mod):
    defaults = parseJson(mod.dir/"default_config.json")     # -> Map<groupId, List<ModConfigItem>>
    saved    = playerLongTermData[mod.id]                   # 玩家长期数据
    for groupId, items in defaults:
        for item in items:
            if item.Id not in saved[groupId]:
                saved[groupId][item.Id] = defaultValue(item) # 新增项自动并入（:13）
            # defaultValue: TEXT->TextVal, SLIDER->FloatVal, SWITCH->BoolVal
    mod.config = saved
    # 运行时取值（进阶6:63）:
    #   value = mod.GetConfig()["Default"]["WhatToSay"].GetValue() as string

onConfigWindowClosed(mod, draft):                           # 修改在窗口关闭后一并应用（:59）
    changed = diff(mod.config, draft)
    mod.config = draft
    for (groupId, itemId) in changed:
        invokeCallback(mod, defaults[groupId][itemId].Callback, draft.get(groupId, itemId))
        # Callback 形如 "ExampleType:ExampleCallbackMethod"（:40），参数为值类型
```

**G.3 Listener 注册与事件分发（伪代码，`[归纳]` 自 `Mod进阶教程2-监听与处理.md:8-16,22-28`）**

```
class CityCreateListener : AbstractListener:
    static handlers: List<CityCreateHandler> = []
    static RegisterHandler(h): handlers.add(h)       # 静态注册函数（:16）；一个处理只属一个监听
    # 注入代码（由 HarmonyTranspiler 写入游戏“创建城市”方法，:12）:
    onCityCreated(city):
        for h in handlers:                           # 依次调用（顺序规则 wiki 未述）
            h.Handle(city)

class MyCityHandler : CityCreateHandler:             # 继承抽象处理器，实现抽象方法
    override Handle(city): ...                       # 在模组 OnModLoad 中 RegisterHandler

# 七组内置监听（:22-28）：
#   CityCreate / ClanCreate / CultureCreate / KingdomSetup（国家创建）
#   PlotStart（事件开始）/ WarStart / WarEnd
```

**G.4 属性合成公式（原文直译，`Mod制作教程7-装备.md:23-25`）**

```
item_total_stats   = item.ItemAsset.base_stats
                   + item.material.base_stats
                   + Σ_{m in item.modifiers} m.base_stats          # 装备自身 + 材料 + 全部词条

actor_effective_stats = Σ_{equip in actor.equipments} equip.stats
                      + Σ_{mod in actor.itemModifiers} mod.base_stats   # 装备与词条 base_stats 之和

# 例：trait.base_stats[S.damage] = 10 表示该特质提供 10 点攻击力加成（Mod制作教程6-特质.md:28）
# 概率：ActorTrait.birth ∈ [0, 100]，50f 表示 50% 出生携带概率（Mod制作教程6-特质.md:15,24）
```

**G.5 Sprite 元数据继承解析（伪代码，`[归纳]` 自 `Mod制作教程6-资源加载.md:9,21,27-31,35-66,68-82`）**

```
resolveSpriteMeta(texPath):                          # texPath 如 "folderA/example.png"
    if exists(texPath + ".meta"): return parseUnityMeta(texPath + ".meta")   # 优先（:21）
    cfg = null
    for dir in ancestors("GameResources") downto texPath.parent:  # 上级 -> 下级，下级覆盖上级
        if exists(dir/"sprites.json"):
            s = parse(dir/"sprites.json")            # NCMSSpritesSettings
            cfg = s.Default                          # 本目录默认覆盖上级
            if s.Specific 命中 relPath(dir, texPath): # Path 从 sprites.json 所在目录起算
                cfg = s.Specific[...]                # 特定配置覆盖默认
    return cfg or { PixelsPerUnit:1, Pivot:(0.5,0.5), Rect:(0,0) }
# 原文目录例（:68-82）：根 sprites.json 的 Default 作用于 example2.png、example3.png 与 folderA/ 的两张图；
# 根目录 example.png 命中 Specific。
```

## H. 端到端调用链（补充，带锚点）

**H.1 新增可点击“神力”的完整链路（Mod 开发者视角，`[推断]` 仅补全未写明步骤）**

```
1. ModClass.OnModLoad() 开始                                  (Mod进阶教程6-模组依赖.md:61)
2. 加载图标: SpriteTextureLoader.getSprite("ui/icons/xxx")     (Mod制作教程2-交互栏.md:14)
3. 创建 GodPower 并加入 AssetManager.powers（PowerLibrary）    (类介绍-GodPower.md:5; Mod制作教程4-按钮.md:31 要求调用前完成)
4. 创建按钮: PowerButtonCreator.CreateGodPowerButton("GodPowerId", icon, null, null)
   （或 CreateToggleButton("GodPowerId", icon, null, null)）   (Mod制作教程4-按钮.md:26,39)
5. 创建页签: TabManager.CreateTab("TabId", 名称键, 描述键, icon) (Mod制作教程2-交互栏.md:15)
6. tab.SetLayout(new List<string>{ "...", "creatures" });     (:31-33)
   tab.AddPowerButton("creatures", button); tab.UpdateLayout(); (:34-37)  ← 按钮在此挂入页签
7. 本地化: Locales/<lang>.json 写入 "TabDisplayName's Key"、"TabDescription's Key"、
   "GodPowerId"、"GodPowerId Description"（若按钮用 WindowId 另有 "WindowId Title"）
                                                   (Mod制作教程3-语言文件.md:19-28; Mod制作教程4-按钮.md:17-18)
8. 玩家点击按钮 → 执行 GodPower（放置生物/改地形/调时间流速等） (Mod制作教程4-按钮.md:44; 类介绍-GodPower.md:3)
9. 世界状态随之改变；是否/如何写入存档 wiki 未述，[推断]
```

**H.2 监听“战争开始”并在 Mod 中扩展行为（`[推断]` 补全签名）**

```
1. 写 class MyWarHandler : WarStartHandler { override Handle(...) { ... } }   (Mod进阶教程2-监听与处理.md:28)
2. OnModLoad() 中调用 WarStartListener.RegisterHandler(new MyWarHandler())     (:16)
3. 游戏内某场战争开始 → WarStartListener 的 HarmonyTranspiler 注入代码触发    (:12,27)
4. 依次调用注册到该 Listener 的所有 Handler；处理结果影响游戏状态（细节 wiki 未述）
```

**H.3 热重载调用链**

```
游戏运行中 → 模组列表点击“重载”按钮 (Mod进阶教程8-模组重载.md:16)
  → 调用主类 IReloadable.Reload()（主类实现该接口，:12-14）
  → 标记 [Hotfixable] 的函数体被替换生效（:15; 匿名函数同样可热更, :23）
  → Reload 内部必须幂等：改字段/覆写而非 Dictionary::Add（:20）；不可换 ActorAsset 对象（:21）
```

**H.4 上传链路（`[自述]`）**

```
模组在游戏中运行正常 → 打开模组列表 → 连续点击模组图标 8 次（每次间隔 ≤1 秒）→ 等 3 秒
  → 上传窗口：新模组上栏留空；更新填创意工坊 URL 的 FileId；下栏写更新日志（选填）
  → 新模组身份验证：Discord Modder role 或 GitHub 组织 WorldBoxOpenMods；跳过验证 → 归入 Unverified Mod
                                                              (Mod制作教程N-上传.md:5-25)
```

## I. 全模块覆盖表（wiki 章节/主题 → 是否有正文 → 可借鉴点）

| 主题/模块 | 对应页面 | 是否有正文 | 核心机制 | 是否精读 | 可借鉴点 |
|---|---|---|---|---|---|
| 首页/格式总览 | `Home.md`、`Home(English).md`、`Home(简体中文).md` | 是（简短） | 三格式兼容、GitBook 迁移 | 全文 | 兼容层策略 |
| 工程模板与清单 | `Mod制作教程主页.md`、`ModTutorialHome.md` | 是 | 模板目录、`mod.json` 六字段、加载日志 | 全文 | 清单驱动工程 |
| 交互栏 UI | `Mod制作教程2-交互栏.md` | 是 | `TabManager`/`PowersTab`/`SetLayout`/`UpdateLayout` | 全文 | 三级布局扩展点 |
| 按钮 | `Mod制作教程4-按钮.md` | 是 | `PowerButtonCreator` 三工厂与 locale 键 | 全文 | 行为-按钮绑定 |
| 本地化 | `Mod制作教程3-语言文件.md` | 是 | `Locales/<lang>.json`、缺键报错 | 全文 | 键派生约定 |
| 配置 | `Mod制作教程5-模组配置.md` | 是 | `IConfigurable`、`default_config.json`、延迟提交 | 全文 | 默认值合并迁移 |
| 资源加载 | `Mod制作教程6-资源加载.md` | 是 | `GameResources` 扫描、`.meta`/`sprites.json` | 全文 | 约定式资源与继承覆盖 |
| 特质 | `Mod制作教程6-特质.md` | 是 | `ActorTrait` 字段、单向 `oppositeArr`、`AssetManager.traits` | 全文 | 属性增量+互斥声明 |
| 装备/物品 | `Mod制作教程7-装备.md` | 部分（后半空白） | `ItemAsset` 五库复用、属性求和公式 | 全文 | 反面教材 + 合成公式 |
| 世界对象类介绍 | `类介绍-Asset.md`、`类介绍-GodPower.md`、`类介绍-PowerButton.md` | 前两篇是，第三篇仅标题 | Asset/Instance 分离、GodPower 行为资产 | 全文 | 资产注册表 + 行为资产化 |
| 事件系统 | `Mod进阶教程2-监听与处理.md` | 是 | Listener/Handler、HarmonyTranspiler、7 内置事件 | 全文 | 单注入点多处理器 |
| 依赖系统 | `Mod进阶教程6-模组依赖.md` | 是 | 必选/可选依赖、编译宏、`CompiledMods` | 全文 | 编译期存在性判定 |
| 热重载 | `Mod进阶教程8-模组重载.md` | 是 | `IReloadable`/`Hotfixable`、引用陷阱 | 全文 | 有限热更与幂等约定 |
| NCMS 兼容 | `Mod进阶教程9-NCMS与NML通用mod.md` | 是 | 旧格式加载、`Code` 目录约定 | 全文 | 过渡期兼容层 |
| 发布上传 | `Mod制作教程N-上传.md` | 是 | 8 次点击手势、`FileId`、身份分级 | 全文 | 创意工坊内置上传 |
| 调试工具 | `Mod进阶教程10-Debug.md` | 占位（2 行） | 断点/监视/表达式求值仍处构思 | 全文 | 无（TODO 级） |
| Harmony 补丁 | `Mod进阶教程1-Harmony.md` | **占位** | 无正文 | 全文 | 无；仅知 Listener 内部用 HarmonyTranspiler |
| 世界模拟核心（生物/建筑/资源/地形/群系/阵营/种族/科技/成就/Plot/战争/属性/灾难/纪元/特效/法术/状态效果/窗口） | `Mod制作教程8~25-*.md`（18 篇） | **占位/空文件** | 无正文 | 全文 | 仅标题表计划主题 |
| AI（城市/国家/生物/特殊生物） | `Mod进阶教程3~5,7-*.md`（4 篇） | **占位/空文件** | 无正文 | 全文 | 无 |
