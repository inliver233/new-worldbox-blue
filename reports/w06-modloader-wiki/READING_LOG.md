# w06-modloader-wiki 逐文件精读台账（READING_LOG）

> 仓库：`web_refs/w06-modloader-wiki/`（NeoModLoader wiki；44 个 `.md`，commit `401cc5f2954473aaa7425f27cc6f9a6e5bf0e6f1`，2023-12-24，浅克隆单提交）。
> 阅读方式说明：全部 44 个文件均已**全文**读取（`cat -n` 逐行输出，非摘录、非仅 rg 片段）；因仓库只有文档，行数为 `splitlines()` 结果。标记 `[占位]`/`[空文件]`/`[仅标题]` 的页面无正文可提取，仅登记其存在意义（多为计划章节标题）。

| # | 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|---|
| 1 | `Home.md` | 4 | 全文 | 首页 | 仅中英文语言徽章链接，无正文 | `Home.md:3-4` |
| 2 | `Home(English).md` | 20 | 全文 | 首页/格式总览 | NML 支持 native `IMod`、BepInEx 插件、NCMS 模组三种格式；教程主推 `IMod`；NCMS 文档外链 | `Home(English).md:9-19` |
| 3 | `Home(简体中文).md` | 3 | 全文 | 首页/迁移提示 | 中文文档已迁移至 GitBook（外部链接，未访问） | `Home(简体中文).md:3` |
| 4 | `ModTutorialHome.md` | 117 | 全文 | 英文总教程 | 模板仓库克隆到 `Mods`；工程文件树；`mod.json` 六字段示例；启动日志三行；2~N 节无英文版；示例集中于 `ModExample` | `ModTutorialHome.md:21,29-43,55-66,91-101,103-115` |
| 5 | `Mod制作教程主页.md` | 122 | 全文 | 中文总教程 | 以 `ModTemplate` 为模板；文件结构（Locales/Properties/ModClass.cs/csproj/sln/default_config.json/icon.png/mod.json）；`mod.json` 字段语义（`RepoUrl` 可省、`iconPath` 从模组文件夹起算）；命名空间须唯一；日志 `OnLoad`/`Hello World!`/`Loaded`；教程目录 2~7 节与“推荐的内容”顺序 | `Mod制作教程主页.md:3,25,33-53,59-74,91-99,105-122` |
| 6 | `Mod制作教程2-交互栏.md` | 50 | 全文 | UI/交互栏 | 交互栏由 `PowersTab` 管理；`TabManager.CreateTab(id, nameKey, descKey, icon)`；`SpriteTextureLoader.getSprite`；`PowersTabExtension.SetLayout/AddPowerButton/UpdateLayout`；栏目从左到右带分割线；TabId 须唯一；需 `using NeoModLoader.General.UI.Tab` | `:9-46` |
| 7 | `Mod制作教程3-语言文件.md` | 33 | 全文 | 本地化 | `Locales/语言代码.json`；缺键时 `LocalizedTextManager` 报错并显示键名；`cz`=简体中文、`en`=英语、`ch`=繁体中文（`cz` 可疑）；键值对示例 | `:3,5,11,19-28` |
| 8 | `Mod制作教程4-按钮.md` | 53 | 全文 | UI/按钮 | `PowerButtonCreator` 在 `NeoModLoader.General`，与 NCMS 创建方法不同、按按钮类型分离；`CreateWindowButton(nameKey,winKey,icon,parent,pos)`、`CreateGodPowerButton`、`CreateToggleButton` 参数表；locale 键 `ButtonId`/`ButtonId Description`/`WindowId Title`；开关按钮勿自行加 `PowerLibrary::toggleOption` | `:5-7,12-21,26-34,39-47` |
| 9 | `Mod制作教程5-模组配置.md` | 65 | 全文 | 配置系统 | 非 BasicMod 需实现 `IConfigurable`+`GetConfig` 返回 `ModConfig`；BasicMod 用 `default_config.json`；默认值写入玩家长期数据、新增项自动并入；解析为 `Dictionary<string, List<ModConfigItem>>`；字段 `Id/Type(SWITCH,SLIDER,TEXT)/IconPath/TextVal/FloatVal/BoolVal/MinFloatVal(0)/MaxFloatVal(1)/Callback`；回调 `Type:Method` 文本称静态但示例非静态；窗口关闭后统一应用；groupId 与 Id 需 locale | `:7-13,19,23-31,33-51,59,61` |
| 10 | `Mod制作教程6-特质.md` | 37 | 全文 | 内容资产/特质 | 特质=`ActorTrait`；`oppositeArr` 单向互斥；`path_icon` 根目录起；locale `trait_{id}`/`trait_{id}_info`；`birth`∈[0,100]；示例字段 `id/path_icon/type/birth/group_id` 与 `base_stats[S.damage]=10`；`AssetManager.traits.Add(trait)` 注册 | `:11-15,20-30` |
| 11 | `Mod制作教程6-资源加载.md` | 88 | 全文 | 资源管线 | 自动加载 `GameResources`；不加载 `GameResourcesReplace` 与 `.` 开头项；图片→Sprite（`.meta` 优先于 `sprites.json`）、`.ab`→AssetBundle、其余→TextAsset；`sprites.json` 解析为 `NCMSSpritesSettings`、按目录继承覆盖；`Default/Specific/Path/PixelsPerUnit/PivotX,Y/RectX,Y` 及默认值；目录示例 | `:3-11,17-31,35-66,68-82` |
| 12 | `Mod制作教程7-装备.md` | 36 | 全文 | 内容资产/物品 | `ItemAsset` 被 `ItemAccessoryMaterialLibrary`/`ItemArmorMaterialLibrary`/`ItemLibrary`/`ItemModifierLibrary`/`ItemWeaponMaterialLibrary` 五库共用；作者评“语义不一致和字段冗余”；通用字段仅 `id`、`base_stats`；装备属性=装备+材料+词条 `base_stats` 之和；Actor 有效属性=装备与词条 `base_stats` 之和；`ItemAssetCreator` 参数即有效字段；后三节未写 | `:3-13,19-36` |
| 13 | `Mod制作教程8-生物.md` | 1 | 全文（占位） | 生物 | `# 占位，略`，无正文 | `:1` |
| 14 | `Mod制作教程9-建筑.md` | 1 | 全文（占位） | 建筑 | `# 占位，略`，无正文 | `:1` |
| 15 | `Mod制作教程10-资源.md` | 1 | 全文（占位） | 资源 | `# 占位，略`，无正文 | `:1` |
| 16 | `Mod制作教程11-地形.md` | 1 | 全文（占位） | 地形 | `# 占位，略`，仅标题说明曾计划覆盖地形 | `:1` |
| 17 | `Mod制作教程12-群系.md` | 1 | 全文（占位） | 群系 | `# 占位，略`，仅标题说明曾计划覆盖群系 | `:1` |
| 18 | `Mod制作教程13-阵营.md` | 1 | 全文（占位） | 阵营 | `# 占位，略`，无正文 | `:1` |
| 19 | `Mod制作教程14-种族.md` | 1 | 全文（占位） | 种族 | `# 占位，略`，无正文 | `:1` |
| 20 | `Mod制作教程15-科技.md` | 1 | 全文（占位） | 科技 | `# 占位，略`，无正文 | `:1` |
| 21 | `Mod制作教程16-成就.md` | 1 | 全文（占位） | 成就 | `# 占位，略`，无正文 | `:1` |
| 22 | `Mod制作教程17-Plot.md` | 1 | 全文（占位） | Plot 事件 | `# 占位，略`，仅标题；与 `PlotStartListener` 的“事件开始”呼应 | `:1` |
| 23 | `Mod制作教程18-战争.md` | 1 | 全文（占位） | 战争 | `# 占位，略`，无正文 | `:1` |
| 24 | `Mod制作教程19-属性.md` | 1 | 全文（占位） | 属性 | `# 占位，略`，无正文 | `:1` |
| 25 | `Mod制作教程20-灾难.md` | 1 | 全文（占位） | 灾难 | `# 占位，略`，无正文 | `:1` |
| 26 | `Mod制作教程21-纪元.md` | 0 | 全文（空文件） | 纪元 | 0 字节，无正文 | — |
| 27 | `Mod制作教程22-特效.md` | 1 | 全文（占位） | 特效 | `# 占位，略`，无正文 | `:1` |
| 28 | `Mod制作教程23-法术.md` | 1 | 全文（占位） | 法术 | `# 占位，略`，无正文 | `:1` |
| 29 | `Mod制作教程24-状态效果.md` | 0 | 全文（空文件） | 状态效果 | 0 字节，无正文 | — |
| 30 | `Mod制作教程25-窗口.md` | 1 | 全文（占位） | 窗口 | `# 占位，略`，仅标题 | `:1` |
| 31 | `Mod制作教程N-上传.md` | 25 | 全文 | 发布/上传 | 运行正常后在模组列表连续点击图标 8 次（间隔≤1 秒）、等 3 秒弹上传窗口；新模组留空上栏、更新填创意工坊 URL 中 `FileId`、更新日志选填；新模组验证：Discord Modder role 或 GitHub 组织 `WorldBoxOpenMods`；跳过验证归 `Unverified Mod` | `:5-25` |
| 32 | `Mod进阶教程1-Harmony.md` | 1 | 全文（占位） | Harmony | `# 占位，略`，无正文；“每帧/tick 钩子”因此无权威说明 | `:1` |
| 33 | `Mod进阶教程2-监听与处理.md` | 35 | 全文 | 事件机制 | 引入 Listener/Handler 解决常用事件 HarmonyPatch 冲突与 Prefix/Postfix 性能问题；`AbstractListener`/`AbstractHandler` 一对多；Listener 经 HarmonyTranspiler 注入依次调用处理器；处理器为抽象类、经监听器静态 `RegisterHandler` 注册；7 组内置：CityCreate/ClanCreate/CultureCreate/KingdomSetup/PlotStart/WarStart/WarEnd；可继承 `AbstractListener`/Issue/PR | `:3-4,8-16,20-28,33-35` |
| 34 | `Mod进阶教程3-城市AI.md` | 0 | 全文（空文件） | 城市 AI | 0 字节，无正文 | — |
| 35 | `Mod进阶教程4-国家AI.md` | 1 | 全文（占位） | 国家 AI | `# 占位，略`，无正文 | `:1` |
| 36 | `Mod进阶教程5-生物AI.md` | 1 | 全文（占位） | 生物 AI | `# 占位，略`，无正文 | `:1` |
| 37 | `Mod进阶教程6-模组依赖.md` | 79 | 全文 | 依赖/工程 | `Dependencies`/`OptionalDependencies`（`string[]`）；ID `{作者名}.{模组名}`；必需依赖全部存在且正确编译才加载（不保证运行正确）；dll 来自 `worldbox_Data/StreamingAssets/mods/NML/CompiledMods`；可选依赖宏大写作者_模组（非字母数字→`_`，`Inmny.Example-Mod`→`INMNY_EXAMPLE_MOD`）配 `#if`；示例 `BasicMod<ModClass>`、`OnModLoad()`、`LogInfo`、`GetConfig()["Default"]["WhatToSay"].GetValue() as string`；IDE 需 `<DefineConstants>` | `:5-11,24-26,45-55,59-78` |
| 38 | `Mod进阶教程7-特殊生物.md` | 1 | 全文（占位） | 特殊生物 | `# 占位，略`，无正文 | `:1` |
| 39 | `Mod进阶教程8-模组重载.md` | 23 | 全文 | 热重载 | 实现 `IReloadable`、在 `Reload` 写重载逻辑、函数加 `Hotfixable`、模组列表点重载按钮；限制：仅改函数体、不可改定义、加函数实验性；Reload 勿重复 `Dictionary::Add`；`AssetLibrary<T>::Add` 覆写不安全尤其 `ActorAsset`（`Actor` 直引旧实例，需手改引用或仅改字段）；`Hotfixable` 可运行时增删、匿名函数亦可 | `:7-8,12-16,20-23` |
| 40 | `Mod进阶教程9-NCMS与NML通用mod.md` | 17 | 全文 | 兼容性 | NML 可加载 NCMS 写法但用不了新特性；NCMS 仅加载 `Code` 文件夹为代码，双兼容可把 NML 额外代码放其外；或直接放弃 NCMS | `:7,13,16` |
| 41 | `Mod进阶教程10-Debug.md` | 3 | 全文（占位） | 调试 | 占位；调试工具仍在开发，断点/监视/表达式求值等效组件仍处构思阶段 | `:1-3` |
| 42 | `类介绍-Asset.md` | 11 | 全文 | 数据模型 | 游戏内容围绕 `Asset`；生物由 `data`（当前血量/位置/等级）与 `asset`（种族、能否山地行走）组成；asset 一般按引用而非拷贝以省内存、避免重复设置 | `:3-11` |
| 43 | `类介绍-GodPower.md` | 7 | 全文 | 神力/行为 | `GodPower` 含几乎所有人性行为：放置生物、修改地形、调整时间流速、调整显示内容（较特殊）；继承 `Asset`，归 `AssetManager.powers`（`PowerLibrary`）；字段含义见 `WorldBoxDocument` | `:3-7` |
| 44 | `类介绍-PowerButton.md` | 2 | 全文（仅标题） | 按钮对象 | 仅 `# PowerButton`，无字段信息 | `:1` |

## 统计与未读文件说明

- 已读文件：44 / 44（全部 `.md`）；有效正文 20 篇（其中 `Home(简体中文).md` 仅一行迁移提示、`类介绍-PowerButton.md` 仅标题）；占位 20 篇（正文 `# 占位，略`，6 字符）；空文件 3 篇；`Mod进阶教程10-Debug.md` 为 2 行说明性占位；`Home.md` 仅徽章。
- 未读文件与原因：**无**（本仓库全部文件已逐篇全文读取）。未读取的外部材料：`repos/` 下任何源码仓库（任务边界禁止）；GitBook `https://worldboxopenmods.gitbook.io/mod-tutorial-zh/`（`Home(简体中文).md:3`）、`.xml` 文档（`Mod制作教程主页.md:3`）、`WorldBoxDocument`（`类介绍-GodPower.md:7`）、模板仓库 `ModTemplate`、示例仓库 `ModExample`（`ModTutorialHome.md:101`）、wiki 内链接的上游 `.cs` 源码路径（见 `APPENDIX.md` A.1）——均为未抓取的未验证线索。
