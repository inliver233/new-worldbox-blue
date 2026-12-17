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
