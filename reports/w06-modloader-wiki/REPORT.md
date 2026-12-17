# w06-modloader-wiki 深度调研报告：NeoModLoader Wiki (ModTutorialHome)

> 说明：本报告的唯一材料来源是本地克隆的 NeoModLoader wiki 仓库 `web_refs/w06-modloader-wiki/`（44 篇 Markdown）。该仓库只含文档、不含任何 C# 源码；按任务边界未读取 `repos/` 下任何源码仓库，也未访问外部 GitBook。因此凡涉及“引擎内部如何实现”的内容一律标注 `[推断]`/`[归纳]`，凡属教程作者单方面陈述的内容标注 `[自述]`。引用格式为 `web_refs/w06-modloader-wiki/<文件名>:<行号>`（行号以本地文件 `cat -n` 为准），并在必要时附小节标题。

## 0. 元信息与仓库速览

- 项目 / 来源：NeoModLoader Wiki，入口页 `ModTutorialHome`，对应 `https://github.com/worldboxopenmods/modloader/wiki/ModTutorialHome`。
- 本地路径：`web_refs/w06-modloader-wiki/`（git wiki 仓库，remote 为 `https://github.com/worldboxopenmods/modloader.wiki.git`）。
- commit：`401cc5f2954473aaa7425f27cc6f9a6e5bf0e6f1`，提交时间 `2023-12-24T17:59:21+08:00`，作者 `Inmny`，提交信息 `Updated Home(简体中文) (markdown)`。仓库为浅克隆（`.git/shallow` 仅此一个提交），无法回溯更早的编辑历史，也没有分支/标签可供对照。
- 规模：Markdown 文件 44 篇（已逐篇全文精读 44 篇，其中 20 篇有效、24 篇无正文）；全文合计约 26,919 个字符，其中中文字符仅约 5,454 个；含 46 处代码围栏（其中 8 段 ```csharp、9 段 ```json）。**有正文的页面 20 篇**，其中 `类介绍-PowerButton.md` 只有一行标题 `# PowerButton`、`Home(简体中文).md` 只有一行迁移提示，实际含正文的教程/说明页 18 篇；**另有 24 篇无正文内容**：20 篇正文为 `# 占位，略`（6 字符），1 篇（`类介绍-PowerButton.md`）仅标题，3 篇为空文件（`Mod制作教程21-纪元.md`、`Mod制作教程24-状态效果.md`、`Mod进阶教程3-城市AI.md`）。
- 许可证：仓库内未声明许可证文件（wiki 仓库只有 `.md`）；上游 ModLoader 的许可证在本 wiki 中未提及，未验证。
- 维护状态：内容停留在 2023-12-24 的单一快照；大量教程页仍是占位，部分页面（如装备页）写明“不想写了, 等等吧”。`Home(简体中文).md:3` 写明“相关文档迁移至 GitBook（`https://worldboxopenmods.gitbook.io/mod-tutorial-zh/`）”，表明 wiki 在当时已被视为旧文档入口 `[自述]`。整体判断：**停滞/半成品**。
- 一句话定位：这是社区模组加载器 NeoModLoader（NML）面向 WorldBox 玩家的 **Mod 开发入门教程集**，覆盖工程模板、`mod.json` 清单、UI 扩展（交互栏/按钮）、本地化、模组配置、资源加载、特质、装备、监听器/处理器、模组依赖、热重载与上传流程；面向高级主题（Harmony、生物/建筑/城市 AI、地形、群系等）的页面绝大部分尚未撰写。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

- 目标读者是“具备最基础 C# 知识”的 WorldBox 玩家，教程以“克隆 `ModTemplate` 模板仓库到 `Mods` 文件夹”为起点（`ModTutorialHome.md:13,21`；`Mod制作教程主页.md:17,25`）。
- NML 同时支持三种模组格式：实现 `IMod` 的 native mod、BepInEx 插件、NCMS 模组（`Home(English).md:9-14`）。教程主要讲 native `IMod` 方式（`Home(English).md:16`），并说明 NCMS 旧模组可被 NML 加载但用不了新特性（`Mod进阶教程9-NCMS与NML通用mod.md:7`）。
- 两个明确的设计动机出现在“监听与处理”页：引入 Listener/Handler 是为了**解决常用事件上 HarmonyPatch 的冲突问题，以及一般 `HarmonyPrefix`/`HarmonyPostfix` 带来的性能问题**（`Mod进阶教程2-监听与处理.md:3-4`）。这是整份 wiki 中对 NML 扩展机制设计意图最直白的自述。

### 1.2 顶层“文档模块图”与目录职责

wiki 本身没有代码目录，但教程与文件结构勾勒出了 NML 的对外分层 `[归纳]`：

```
WorldBox 本体（Unity/Mono）
  └─ NeoModLoader (NML) 加载器 + 编译管线（CompiledMods）
       ├─ api 层：IMod / BasicMod<T> / BasicMod / IConfigurable / IReloadable / Hotfixable / mod.json 清单
       ├─ general 层：
       │    ├─ General.UI.Tab：TabManager / PowersTab / PowersTabExtension
       │    ├─ General：PowerButtonCreator / SpriteTextureLoader
       │    ├─ General.Event：AbstractListener / AbstractHandler + 7 组 Listener/Handler
       │    ├─ general/game：ItemAssetCreator（链接中出现）
       │    └─ utils：SpriteLoadUtils / NCMSSpritesSettings（链接中出现）
       └─ 对 WorldBox 原版对象的封装：AssetManager / AssetLibrary<T> / PowerLibrary /
            ActorTrait / ItemAsset / GodPower / PowerButton / LocalizedTextManager
```

| 文档主题 | 代表页面 | 职责 |
|---|---|---|
| 工程模板与清单 | `ModTutorialHome.md`、`Mod制作教程主页.md` | `ModTemplate` 目录结构、`mod.json`、`ModClass.cs`、`Locales/`、`default_config.json` |
| UI 扩展 | `Mod制作教程2-交互栏.md`、`Mod制作教程4-按钮.md` | `PowersTab`、`TabManager`、`PowerButtonCreator` |
| 本地化 | `Mod制作教程3-语言文件.md` | `Locales/<lang>.json` 与键约定 |
| 配置系统 | `Mod制作教程5-模组配置.md` | `default_config.json`、`ModConfigItem`、`IConfigurable` |
| 资源管线 | `Mod制作教程6-资源加载.md` | `GameResources` 自动扫描、`.meta`/`sprites.json` |
| 数据资产 | `Mod制作教程6-特质.md`、`Mod制作教程7-装备.md`、`类介绍-Asset.md`、`类介绍-GodPower.md` | `ActorTrait`、`ItemAsset`、`Asset`/`data` 分离、`GodPower` |
| 事件机制 | `Mod进阶教程2-监听与处理.md` | Listener/Handler 及替换 Harmony 补丁的理由 |
| 工程化 | `Mod进阶教程6-模组依赖.md`、`Mod进阶教程8-模组重载.md`、`Mod制作教程N-上传.md`、`Mod进阶教程9-NCMS与NML通用mod.md` | 依赖声明、热重载、创意工坊上传、NCMS 兼容 |

模块依赖方向非常简单：Mod 工程通过 `using NeoModLoader.api;`（`Mod进阶教程6-模组依赖.md:56`）引用 `BasicMod<T>` 等基础设施，通过 `using NeoModLoader.General.UI.Tab`（`Mod制作教程2-交互栏.md:22`）引用 UI 扩展，运行时由 NML 加载器扫描 `Mods` 目录并编译（编译产物输出到 `worldbox_Data/StreamingAssets/mods/NML/CompiledMods`，见 `Mod进阶教程6-模组依赖.md:24` `[自述]`）。

### 1.3 一次典型的“加载—运行”控制流

1. 玩家把 `ModTemplate` 克隆到 `Mods` 下，编辑 `mod.json` 的 `name/author/version/description/RepoUrl/iconPath`（`ModTutorialHome.md:55-66`；`Mod制作教程主页.md:74` 补充：`RepoUrl` 可省略，`iconPath` 从模组文件夹起算）。
2. `ModClass.cs` 中的主类实现/继承 `BasicMod`（`Mod制作教程主页.md:53`），命名空间替换为不与他人冲突的值（`Mod制作教程主页.md:91`）。
3. 启动游戏后控制台输出三行日志 `[NML][ModTemplate]: OnLoad` / `[NML][ModTemplate]: Hello World!` / `[NML][ModTemplate]: Loaded`（`Mod制作教程主页.md:93-98`；`ModTutorialHome.md:91-95`），并在 NML 的模组管理界面出现该模组（`Mod制作教程主页.md:99`）。
4. `[推断]` 从三行日志与 `BasicMod<ModClass>` 的 `OnModLoad()` 重写点（`Mod进阶教程6-模组依赖.md:59-63`）以及热重载 `IReloadable::Reload`（`Mod进阶教程8-模组重载.md:12-14`）可归纳生命周期钩子为：**加载前（OnLoad，由基类打日志）→ 用户代码 `OnModLoad()` → 加载完成（Loaded）→（可选）Reload**。`BasicMod` 与 `BasicMod<T>` 的关系（自引用泛型模板）见 `Mod进阶教程6-模组依赖.md:59`。

### 1.4 端到端调用链（基于教程示例代码与 `[推断]` 补全）

**链路 A：资源→交互栏页签→按钮→神力动作（教程 2/4/6 的可拼装示例）**

```
[资源] GameResources/ui/icons/iconKingdomZones.png (自动扫描为 Sprite，Mod制作教程6-资源加载.md:9)
   │  SpriteTextureLoader.getSprite("ui/icons/iconKingdomZones")      (Mod制作教程2-交互栏.md:14)
   ▼
[注册] TabManager.CreateTab("TabId", 显示名键, 描述键, iconSprite)     (:15)
   │  → 返回 PowersTab 实例
   ▼
[布局] tab.SetLayout(new List<string>{ "mod_info", "creatures", "tile_brush" })  (:31-33)
       tab.AddPowerButton("creatures", spawnHumanPowerButton)                  (:34-36)
       tab.UpdateLayout()                                                      (:37)
   ▼
[按钮] PowerButtonCreator.CreateGodPowerButton("GodPowerId", iconSprite, parent, pos)
       （要求：按钮创建前已创建并添加对应 GodPower；需本地化键 "GodPowerId" 与 "GodPowerId Description"）
                                                     (Mod制作教程4-按钮.md:26,31)
   ▼
[点击] 玩家点击按钮 → 触发对应 GodPower（放置生物/修改地形/调整时间流速等）
                                                     (Mod制作教程4-按钮.md:44; 类介绍-GodPower.md:3)
   ▼
[状态] 游戏世界状态改变（神力具体执行函数与存档写入 wiki 未说明，[推断]）
   ▼
[表现] 交互栏/世界渲染由 Unity UI 与游戏本体完成（wiki 未说明，[推断]）
```

说明：链条中“创建 GodPower 本身”的 API 不在 wiki（教程 4 仅说“需要在调用该函数前创建并添加对应的 GodPower”，`Mod制作教程4-按钮.md:31`）；开关按钮额外的约束是 `toggle_action` 不应自行调用 `PowerLibrary::toggleOption`（`:44`）。

**链路 B：事件监听→处理器（Mod 进阶 2）**

```
[Mod 加载期] 自定义类继承抽象 CityCreateHandler（实现抽象方法）
            调用 CityCreateListener.RegisterHandler(...) 完成注册        (Mod进阶教程2-监听与处理.md:16)
   ▼
[游戏运行期] 游戏创建城市 → 命中 CityCreateListener                    (:22; 文件名 CityCreateListener.cs, :14)
   ▼
[HarmonyTranspiler 注入的代码] 依次调用所有已注册处理器              (:12)
   ▼
[处理器] 修改/扩展状态（具体回调签名与上下文参数 wiki 未给出，[推断]）
```

该链路的关键设计点是“**一个注入点、多个处理器**”（一对多，`:10`），因此多个 Mod 同时监听“城市创建”时不会各自向游戏方法打补丁。wiki 没有说明处理器调用顺序如何决定、某个处理器抛异常是否中断后续处理器、处理器在游戏主线程还是后台线程执行——均为未验证项。

**链路 C：资源加载与元数据合并（教程 6-资源加载）**

```
GameResources 目录（含子目录；忽略 '.' 开头项）                   (Mod制作教程6-资源加载.md:3,5)
   ├─ <dir>/sprites.json → 解析为 NCMSSpritesSettings（SpriteLoadUtils.cs, :31）
   │      作用于同目录及子目录的 .png/.jpg/.jpeg，并覆盖上级配置     (:29)
   ├─ *.meta（若存在）优先级高于 sprites.json                        (:21)
   ├─ *.png/.jpg/.jpeg → Sprite（PixelsPerUnit/Pivot/Rect 取自配置）(:9,35-66)
   ├─ *.ab → AssetBundle                                            (:10)
   └─ 其他非 .meta/sprites.json 文件 → TextAsset                    (:11)
   ▼
Mod 代码经 SpriteTextureLoader.getSprite(路径) 取用（Mod制作教程2-交互栏.md:14）
```

**链路 D：模组加载→热重载（进阶 6/8）**

```
Mods 目录下的模组工程（含 mod.json 与 .csproj） 
  → NML 解析 mod.json：Dependencies 全部存在且 Compile 成功才加载（Mod进阶教程6-模组依赖.md:11）
  → 编译产物位于 worldbox_Data/StreamingAssets/mods/NML/CompiledMods（:24，[自述]）
  → 加载主类：BasicMod<ModClass> → OnModLoad()（:59-67）；控制台依次出现 OnLoad / 用户日志 / Loaded
       （Mod制作教程主页.md:93-98）
  → 运行中在模组列表点击“重载”按钮：调用 IReloadable.Reload()（Mod进阶教程8-模组重载.md:12-16）
      → 被标记 [Hotfixable] 的函数体被替换生效（:15,23）
```

## 2. 核心模拟循环与时间调度

**不适用（wiki 未覆盖）**：本 wiki 没有任何页面描述主循环、tick 频率、固定/可变步长、分频更新、暂停/倍速实现、协程或后台模拟。可查证的相关发现仅 3 条：

1. **时间流速是神力的作用对象**：`GodPower` “包含了几乎所有的人为行为，包括放置生物、修改地形、调整时间流速、调整显示内容(较为特殊)等等”（`类介绍-GodPower.md:3`）。`[推断]` 游戏把时间流速当作可由玩家/神力切换的全局状态，而不是各系统各自维护的时钟。
2. **配置修改延迟提交**：模组配置窗口的修改“会在窗口关闭后一并应用，而不是在修改时同步”（`Mod制作教程5-模组配置.md:59`）——这是 UI 层的批提交，与模拟调度无关。
3. **每帧/世界 tick 钩子缺失**：有效页面中不存在任何 `Update`/`Tick` 回调 API 的记载；`Mod进阶教程1-Harmony.md` 仅为 `# 占位，略`（6 字符）。`[推断]` NML 模组若需逐帧逻辑，只能通过 Harmony 补丁到游戏自身方法（教程未给出示例）或借道 Listener 事件，两者在 wiki 中均无正文支撑。

## 3. 世界生成与环境模拟

**不适用（wiki 未覆盖算法）**：没有噪声/板块/侵蚀/水文/气候/群系生成公式、参数或复杂度信息。可查证的相关发现仅 3 条：

1. **地形是神力的可修改对象**：`类介绍-GodPower.md:3` 把“修改地形”列为 `GodPower` 的行为示例。
2. **地形通行性是资产字段**：`ActorAsset` 被举出“能否在山地行走”一类信息（`类介绍-Asset.md:7-9`），说明存在按地形类型判定的移动约束 `[推断]`。
3. **教程计划覆盖但未写**：`Mod制作教程11-地形.md`、`Mod制作教程12-群系.md` 均为 `# 占位，略`（各 6 字符），仅标题证明作者计划讲解地形与群系；`Mod制作教程10-资源.md`、`Mod制作教程9-建筑.md` 同为占位。

## 4. 实体、AI 与任务系统

**不适用（wiki 未给出 AI/任务分配/寻路实现）**，但可查证的对象模型线索有 4 条：

1. **生物 = data + asset**：“一个生物的主要恒久信息由 data 与 asset 两个部分组成。其中 data 中包含了这个生物当前血量、位置、等级等信息，而 asset 中包含了这类生物的种族、能否在山地行走等信息”（`类介绍-Asset.md:7-9`）。`[归纳]` 这是“实例数据 / 原型定义”分离，且 `Actor` 直接持有 `ActorAsset` 引用（`Mod进阶教程8-模组重载.md:21`：“`Actor` 直接引用了 `ActorAsset` 实例”）；`[推断]` asset 为共享引用而非拷贝（`类介绍-Asset.md:11`），因此同类 Actor 只保存差异 data。
2. **特质的字段与规则**：靠 `ActorTrait` 表示，字段有 `id`、`path_icon`、`type`（示例 `TraitType.Positive`）、`birth`（取值 [0,100]）、`group_id`（示例 `TraitGroup.fun`）、`base_stats[S.damage]`、`oppositeArr`（`Mod制作教程6-特质.md:11-30`）。`oppositeArr` 为单向：A 的 `oppositeArr` 含 B 时，添加 A 会移除 B，反之不然（`:12`）。`[推断]` 特质是挂在 Actor 上的可叠加资产，并参与属性计算（`base_stats` 增加 `S.damage` 攻击力，`:28`）。
3. **装备/词条对实体属性的合成**：`Actor` 的有效属性加成为“其各种装备以及词条的 `base_stats` 之和”（`Mod制作教程7-装备.md:23`）；单件完整装备属性 = 装备 `ItemAsset.base_stats` + 材料 `base_stats` + 所有词条 `base_stats`（`:25`）。`[推断]` 属性计算是读取时求和的派生值，而非写回 Actor 的缓存字段（wiki 未明说是否缓存）。
4. **AI 全部缺页**：`Mod进阶教程3-城市AI.md`（0 字节）、`Mod进阶教程4-国家AI.md`（占位）、`Mod进阶教程5-生物AI.md`（占位）、`Mod进阶教程7-特殊生物.md`（占位）表明计划讲解城市/国家/生物三层 AI 与特殊生物，但正文为空。**寻路、空间索引、群体/小队行为、需求/目标/计划/行为树**在 wiki 中零信息。

## 5. 宏观系统

**wiki 未给规则，但事件清单暴露了宏观对象集合**。`Mod进阶教程2-监听与处理.md:22-28` 列出 NML 内置的 7 组监听器/处理器：

| Listener | Handler | 中文说明（原文） | 行号 |
|---|---|---|---|
| `CityCreateListener` | `CityCreateHandler` | 城市创建 | `Mod进阶教程2-监听与处理.md:22` |
| `ClanCreateListener` | `ClanCreateHandler` | 家族创建 | `:23` |
| `CultureCreateListener` | `CultureCreateHandler` | 文化创建 | `:24` |
| `KingdomSetupListener` | `KingdomSetupHandler` | 国家创建 | `:25` |
| `PlotStartListener` | `PlotStartHandler` | 事件开始 | `:26` |
| `WarStartListener` | `WarStartHandler` | 战争开始 | `:27` |
| `WarEndListener` | `WarEndHandler` | 战争结束 | `:28` |

`[归纳]` 由此可确认 WorldBox 宏观层至少有 **City（城市）/Clan（家族）/Culture（文化）/Kingdom（国家）/Plot（事件，中文页面译作“事件”）/War（战争）** 六类对象或流程；教程计划清单还列有“阵营、种族、科技、成就、战争、纪元、灾难”（对应占位页 `Mod制作教程13-阵营.md` 至 `Mod制作教程21-纪元.md`、以及 `Mod制作教程18-战争.md`、`Mod制作教程20-灾难.md`），说明宏观系统还包含阵营、种族、科技、成就、灾难、纪元等模块 `[归纳]`。这些系统之间的耦合规则、更新频率、宏观-微观连接点在本 wiki 中全部缺失。逐条可查证发现：

1. **对象创建/启动事件成对设计**：`WarStartListener` 与 `WarEndListener` 成对（`Mod进阶教程2-监听与处理.md:27-28`），说明“战争”是有明确起止的生命周期对象；`PlotStartListener` 只暴露“开始”（`:26`），未见 `PlotEnd`。
2. **Kingdom 用 `Setup` 而非 `Create`**：`KingdomSetupListener`/`KingdomSetupHandler` 命名为“国家创建”（`Mod进阶教程2-监听与处理.md:25`），`[推断]` 国家初始化过程比 City/Clan/Culture 的一次性 Create 更复杂（有 setup 阶段），但 wiki 未解释差异。
3. **“事件”即 Plot**：`PlotStartListener` 的说明列写作“事件开始”（`Mod进阶教程2-监听与处理.md:26`），`Mod制作教程17-Plot.md` 为占位页（6 字符）；`[归纳]` WorldBox 中 Plot 对应随机/剧情事件系统，教程计划讲解但未成文。
4. **种族/阵营属于宏观可配置资产**：占位页标题 `Mod制作教程13-阵营.md`、`Mod制作教程14-种族.md`（各 6 字符）表明存在阵营、种族两个扩展主题；`类介绍-Asset.md:9` 举例“种族”是 `ActorAsset` 的字段，说明种族更可能是资产字段而非独立可继承类 `[推断]`。

## 6. 关键数据模型与数据结构

wiki 中可确认的数据结构/类型如下（均为 `[自述]`，来自教程示例或说明）：

1. **`Asset` 基类**：“WorldBox 中几乎所有游戏内容均围绕 Asset 展开”，“一个 Asset 包含了一类对象的共同信息”，通常按引用传递而非拷贝，用以省内存、避免重复设置同类实例的相同属性（`类介绍-Asset.md:3-11`）。
2. **`AssetManager` 与 `AssetLibrary<T>`**：`AssetManager.traits.Add(trait)` 用于把特质加入特质表（`Mod制作教程6-特质.md:30`）；`AssetManager.powers` 是 `PowerLibrary` 实例，统筹 `GodPower`（`类介绍-GodPower.md:5`）；`Mod进阶教程8-模组重载.md:21` 提到泛型 `AssetLibrary<T>::Add` 的覆写安全性问题。`[归纳]` 这是一个按类型分库的资产注册表（registry）结构。
3. **`GodPower`**：继承自 `Asset`（`类介绍-GodPower.md:5`）；“包含了几乎所有的人为行为”，例举放置生物、修改地形、调整时间流速、调整显示内容（较特殊）（`类介绍-GodPower.md:3`）；字段含义引向 `WorldBoxDocument`（`类介绍-GodPower.md:7`，该文档不在本仓库）。
4. **`PowerButton`**：仅有标题页（`类介绍-PowerButton.md:1`），无字段信息；从第 2、4 节可知它是交互栏按钮对象，可 `AddPowerButton` 到某个子栏目（`Mod制作教程2-交互栏.md:34-36`）。
5. **`PowerLibrary::toggleOption`**：开关型 GodPower 的 `toggle_action` 不应自己添加 `PowerLibrary::toggleOption`，因为 `CreateToggleButton` 已代管（`Mod制作教程4-按钮.md:44`）。
6. **`ActorTrait`**：字段 `id`、`oppositeArr`、`path_icon`、`type`（枚举 `TraitType`，示例 `TraitType.Positive`）、`birth`（float，[0,100]）、`group_id`（示例 `TraitGroup.fun`）、`base_stats`（可用 `S.damage` 作键，见 `Mod制作教程6-特质.md:20-30`）。`base_stats` 的键是一个静态索引类 `S` `[推断]`。
7. **`ItemAsset`**：“Maxim 写出来的非常神奇(乱且恶心人)的一类”（`Mod制作教程7-装备.md:3`），同时被 `ItemAccessoryMaterialLibrary`、`ItemArmorMaterialLibrary`、`ItemLibrary`、`ItemModifierLibrary`、`ItemWeaponMaterialLibrary` 复用（`Mod制作教程7-装备.md:5-6`）；跨五个库真正普遍有效的字段只有 `id` 与 `base_stats`（`Mod制作教程7-装备.md:19`）。装备属性合成规则：一件完整装备的属性 = 其 `ItemAsset` 的 `base_stats` + 材料的 `base_stats` + 所有词条的 `base_stats`（`Mod制作教程7-装备.md:25`）；`Actor` 的有效属性加成 = 其各种装备与词条的 `base_stats` 之和（`Mod制作教程7-装备.md:23`）。
8. **`ModConfigItem`**：字段 `Id`、`Type`（`SWITCH`/`SLIDER`/`TEXT`）、`IconPath`、`TextVal`、`FloatVal`、`BoolVal`、`MinFloatVal`（默认 0）、`MaxFloatVal`（默认 1）、`Callback`（`Mod制作教程5-模组配置.md:23-31`）；`default_config.json` 被解析为 `Dictionary<string, List<ModConfigItem>>`，键为 `groupId`（`Mod制作教程5-模组配置.md:19`）。
9. **`mod.json` 清单**：字段 `name`、`author`、`version`、`description`、`RepoUrl`、`iconPath`（`Mod制作教程主页.md:59-74`），以及依赖字段 `Dependencies`、`OptionalDependencies`（`string[]`，`Mod进阶教程6-模组依赖.md:5,15-22,34-41`）。模组 ID 约定为 `"{作者名}.{模组名}"`，例 `"Inmny.Example-Mod"`（`Mod进阶教程6-模组依赖.md:7`）。

内存布局（AoS/SoA/句柄池）、容器选型理由、核心枚举全集：wiki 未提供。以下把散见于各教程页的字段整理成三张速查表（“类型/默认值”列若 wiki 未写明则标“未说明”，内存布局列统一注明 wiki 未涉及）。

**表 6-1 `mod.json` 清单字段（`Mod制作教程主页.md:59-74`；`ModTutorialHome.md:55-66`；`Mod进阶教程6-模组依赖.md:5,15-41`）**

| 字段 | 类型 | 必填/默认 | 语义与约束 | 锚点 |
|---|---|---|---|---|
| `name` | string | 必填 | 模组名称；模组 ID 为 `{作者名}.{模组名}` | `Mod制作教程主页.md:74`；`Mod进阶教程6-模组依赖.md:7` |
| `author` | string | 必填 | 作者名，参与模组 ID 与可选依赖宏前缀 | 同上 |
| `version` | string | 必填（示例 `"1.0.0"`） | 模组版本 | `Mod制作教程主页.md:63` |
| `description` | string | 必填 | 描述文本 | `:64` |
| `RepoUrl` | string | 可省略（“如果没有的话, 可以直接去掉这一项”） | 仓库地址 | `:74` |
| `iconPath` | string | 示例 `"icon.png"`；从模组文件夹起算 | 图标路径 | `:74`；`ModTutorialHome.md:62` |
| `Dependencies` | string[] | 选填 | 必需依赖 ID 列表；全部存在且正确编译后才加载本模组 | `Mod进阶教程6-模组依赖.md:5,11,18-20` |
| `OptionalDependencies` | string[] | 选填 | 可选依赖 ID 列表；存在时生成编译宏 `AUTHOR_MODNAME` | `:5,37-39,47-48` |

**表 6-2 `ModConfigItem` 字段（`Mod制作教程5-模组配置.md:19-31`；容器为 `Dictionary<string, List<ModConfigItem>>`，键=`groupId`，列表顺序即界面从上到下顺序）**

| 字段 | 类型 | 默认/适用 | 语义 | 行号 |
|---|---|---|---|---|
| `Id` | string | 适用于全部 | 配置项唯一标识，代码中用 `GetConfig()[groupId][Id].GetValue()` 取值（示例见 `Mod进阶教程6-模组依赖.md:63`） | `:23`；`Mod进阶教程6-模组依赖.md:63` |
| `Type` | string | `SWITCH` / `SLIDER` / `TEXT` | 控件类型 | `:24` |
| `IconPath` | string | 可省略 | 经 `Resources.Load` 按根目录加载 | `:25` |
| `TextVal` | string | 仅 `TEXT` | 文本框默认值 | `:26` |
| `FloatVal` | float | 仅 `SLIDER` | 滑动条默认值 | `:27` |
| `BoolVal` | bool | 仅 `SWITCH` | 开关默认值 | `:28` |
| `MinFloatVal` | float | 默认 `0` | 滑动条最小值 | `:29` |
| `MaxFloatVal` | float | 默认 `1` | 滑动条最大值 | `:30` |
| `Callback` | string | 可选 | 形如 `"ExampleType:ExampleCallbackMethod"`；文本要求静态、示例为非静态（文档矛盾） | `:31,33,40,51` |

**表 6-3 `ActorTrait` 与 `sprites.json` 配置字段**

| 对象.字段 | 类型/取值 | 语义 | 锚点 |
|---|---|---|---|
| `ActorTrait.id` | string | 唯一标识；locale key `trait_{id}` / `trait_{id}_info` | `Mod制作教程6-特质.md:14,21` |
| `ActorTrait.path_icon` | string（根目录起） | 图标路径 | `:13,22` |
| `ActorTrait.type` | 枚举 `TraitType`，示例 `TraitType.Positive` | 特质类型（正/负面等，全集未给出） | `:23` |
| `ActorTrait.birth` | float，[0,100]，示例 `50f` | 出生携带概率（百分比量纲） | `:15,24` |
| `ActorTrait.group_id` | 枚举 `TraitGroup`，示例 `TraitGroup.fun` | 特质分组 | `:25` |
| `ActorTrait.base_stats` | 字典，键如 `S.damage`，值 `10` | 属性加成 | `:28` |
| `ActorTrait.oppositeArr` | 数组 | 单向互斥：添加 A 时移除 A 所列 B | `:12` |
| `sprites.json` `Default` | object | 默认配置，作用于所有图片 | `Mod制作教程6-资源加载.md:37-40,58` |
| `sprites.json` `Specific[].Path` | string，相对 `sprites.json` | 指定命中某个 Sprite 的配置 | `:44,66` |
| `PixelsPerUnit` / `PivotX,PivotY` / `RectX,RectY` | 数值；默认 1 / (0.5,0.5) / (0,0) | 单位像素数 / 中心点相对位置 / 左下角 | `:62-66` |

**表 6-4 关键常量与参数（全部来自 wiki 原文）**

| 常量/参数 | 取值 | 语义 | 锚点 |
|---|---|---|---|
| 搜索与编译根 | `GameResources`（自动加载）；`worldbox_Data/StreamingAssets/mods/NML/CompiledMods`（依赖 dll 目录）；`Mods`（模组安装目录） | 资源/编译产物/模组的位置约定 | `Mod制作教程6-资源加载.md:3`；`Mod进阶教程6-模组依赖.md:24`；`Mod制作教程主页.md:25` |
| 隐藏项规则 | 以 `.` 开头的文件/文件夹不自动加载；`GameResourcesReplace` 不加载 | 资源扫描过滤 | `Mod制作教程6-资源加载.md:5` |
| `.meta` 优先级 | 高于 `sprites.json` | 两种 Sprite 配置冲突时的裁决 | `Mod制作教程6-资源加载.md:21` |
| `birth` 范围 | [0, 100] | 特质出生概率 | `Mod制作教程6-特质.md:15` |
| `MinFloatVal` / `MaxFloatVal` 默认 | 0 / 1 | SLIDER 边界 | `Mod制作教程5-模组配置.md:29-30` |
| 配置生效时机 | 窗口关闭后 | 批提交 | `Mod制作教程5-模组配置.md:59` |
| 语言代码 | `en`=英语、`cz`=简体中文、`ch`=繁体中文（照录，`cz` 可疑） | 语言文件名 `语言代码.json` | `Mod制作教程3-语言文件.md:11` |
| 依赖宏转换 | 大写、非字母数字→`_`；`Inmny.Example-Mod` → `INMNY_EXAMPLE_MOD` | 可选依赖编译期判定 | `Mod进阶教程6-模组依赖.md:47-48` |
| 热重载粒度 | 仅函数体内代码可改；新增函数为实验性 | Hotfix 限制 | `Mod进阶教程8-模组重载.md:7-8` |
| 上传手势 | 图标连续点击 8 次、间隔 ≤1 秒、等待 3 秒 | 打开上传窗口 | `Mod制作教程N-上传.md:9-11` |
| 发布者身份 | Discord Modder role 或 GitHub 组织 `WorldBoxOpenMods`；否则 `Unverified Mod` | 上传验证分级 | `Mod制作教程N-上传.md:21-25` |
| 内置监听器数量 | 7 组（CityCreate/ClanCreate/CultureCreate/KingdomSetup/PlotStart/WarStart/WarEnd） | NML 事件覆盖范围 | `Mod进阶教程2-监听与处理.md:22-28` |
| 模板目录项 | `Locales/`（`en.json`,`cz.json`）、`Properties/AssemblyInfo.cs`、`.gitignore`、`ModClass.cs`、`ModTemplate.csproj`、`ModTemplate.sln`、`default_config.json`、`icon.png`、`mod.json` | 新模组起始结构 | `Mod制作教程主页.md:33-47` |

## 7. 架构范式与解耦机制

- **数据驱动的资产范式**：游戏内容围绕 `Asset` + `AssetManager` 注册表组织（`类介绍-Asset.md:3-11`，`类介绍-GodPower.md:5`，`Mod制作教程6-特质.md:30`）。Mod 添加新内容的主要方式就是“构造 Asset 对象的实例 → 调用对应 `AssetManager.<库>.Add`”。
- **OOP + Unity 表现层**：`Sprite`、`AssetBundle`、`TextAsset`、`Transform`、`Vector2`、`Resources.Load`、`SpriteTextureLoader.getSprite` 等都是 Unity 类型/接口（`Mod制作教程6-资源加载.md:9-11,25`；`Mod制作教程4-按钮.md:19-21`；`Mod制作教程2-交互栏.md:14`）。
- **事件监听/处理器的解耦机制（本 wiki 最有价值的设计）**：`NeoModLoader.General.Event` 提供 `AbstractListener` 与 `AbstractHandler`（`Mod进阶教程2-监听与处理.md:8`）。关系是**一对多**：一个监听可有多个处理，一个处理只能属于一个监听（`:10`）。Listener 通过 **HarmonyTranspiler** 注入“依次调用各个处理器”的代码（`:12`），Handler 是抽象类，需继承实现抽象方法后通过对应监听器的静态 `RegisterHandler` 函数注册（`:16`）。可扩展路径：继承 `AbstractListener` 自建监听器，或向上游提 Issue/PR（`:33-35`）。`[归纳]` 该机制把“多个 Mod 都想在同一事件点插逻辑”收敛为单个 transpiler 注入点 + 处理器列表分发，避免多个 Mod 各自 Prefix/Postfix 同一方法导致的冲突与性能损耗（动机见 `:3-4`）。
- **插件化的扩展接口**：`IMod`（native mod 入口，`Home(English).md:12`）、`BasicMod` / `BasicMod<T>`（`Mod制作教程主页.md:53`，`Mod进阶教程6-模组依赖.md:59`）、`IConfigurable` + `GetConfig` 返回 `ModConfig`（`Mod制作教程5-模组配置.md:7`）、`IReloadable` + `Hotfixable`（`Mod进阶教程8-模组重载.md:12-15`）。`BasicMod` 已内置 `default_config.json` 支持，所以继承 BasicMod 时无需自行实现 `IConfigurable`（`Mod制作教程5-模组配置.md:9` `[归纳]`）。
- **依赖与编译期特性宏**：运行时必需依赖决定是否加载，可选依赖通过编译期宏 `{大写作者名}_{大写模组名}`（非字母数字替换为 `_`，`"Inmny.Example-Mod"` → `"INMNY_EXAMPLE_MOD"`）配合 `#if` 在调用处做条件编译（`Mod进阶教程6-模组依赖.md:47-48,52-70`），IDE 中需手动在 `<DefineConstants>` 添加宏（`:73-78`）。
- **兼容层**：同时兼容 NCMS 模组加载；NCMS 只把 `Code` 文件夹下文件当代码（`Mod进阶教程9-NCMS与NML通用mod.md:13`），想双兼容可把 NML 额外代码放在该范围之外。

## 8. 性能优化、并发与 GPU

**基本不适用（无多线程/SIMD/GPU/实测数字）**。可查证的相关发现仅 3 条，均属“架构级性能取舍”：

1. **用单点 transpiler 注入替代大量 Prefix/Postfix**：原文直言“一般的 HarmonyPrefix、HarmonyPostfix 带来的性能问题”是引入 Listener/Handler 的动机之一（`Mod进阶教程2-监听与处理.md:3-4`）。`[归纳]` 每个 Mod 对同一游戏方法各打一个补丁会放大方法调用开销与冲突面，收敛到 Listener 内部列表循环可摊薄。
2. **Asset 引用共享省内存**：`类介绍-Asset.md:11` 说明 asset 以引用共享可节省内存、避免同类实例重复属性。`[推断]` 这是“原型/实例分离”的内存收益。
3. **资源目录级批量配置代替逐文件配置**：`sprites.json` 的 `Default`/`Specific` 按目录继承覆盖（`Mod制作教程6-资源加载.md:29,58-60`），`[归纳]` 降低配置体积与加载期逐文件解析成本，但不是运行时性能措施。此外 `Mod进阶教程8-模组重载.md:23` 提到匿名函数可热更（需 `Hotfixable`），暗示运行时存在按方法粒度的替换机制，`[推断]` 与 .NET 方法体热替换/Harmony 类技术相关，wiki 未说明实现。

## 9. 存档、序列化、数据驱动与 Mod

- **模组配置持久化**：`default_config.json` 提供默认配置，加载后会被写入“玩家的长期数据”（`Mod制作教程5-模组配置.md:12`）；对其中新增的项，NML 会自动添加到玩家长期数据（`:13`）。`[推断]` 这是一套“默认值合并进玩家存档级字典”的向后兼容策略：老玩家升级模组后新增配置项可自动补默认值。
- **配置回调**：`Callback` 写为 `"ExampleType:ExampleCallbackMethod"` 形式（`Mod制作教程5-模组配置.md:40`），文本称需定义**静态**函数且接受一个该值类型的参数（`:33`），但示例代码写的是无 `static` 修饰的 `void ExampleCallbackMethod(float pUpdatedValue)`（`:49-55`）——**文档自相矛盾**，无法仅凭 wiki 判断运行时实际要求哪种（`[推断]` 更可能是按类型+方法名反射查找，静态与否取决于实现）。
- **UI 提交时机**：配置窗口内的修改在窗口关闭后一并应用（`Mod制作教程5-模组配置.md:59`）。
- **资源数据驱动**：`GameResources` 目录自动加载（类似 NCMS），取消 `GameResourcesReplace` 加载，不自动加载 `.` 开头的隐藏文件/文件夹（`Mod制作教程6-资源加载.md:3-5`）。规则：`.png/.jpg/.jpeg` → `Sprite`，支持 `.meta` 与 `sprites.json` 两种配置，`.meta` 优先（`:9,17-21`）；`.ab` → `AssetBundle`（`:10`）；其余非 `.meta`/`sprites.json` 文件 → `TextAsset`（`:11`）。`sprites.json` 解析为 `NCMSSpritesSettings`（`utils/SpriteLoadUtils.cs`，`:31`），作用于同目录及子目录的图片并覆盖上级配置（`:29`）；`Default` 为默认、`Specific` 按 `Path`（相对 `sprites.json`）覆盖，字段 `PixelsPerUnit`（默认 1）、`PivotX/PivotY`（默认 0.5,0.5）、`RectX/RectY`（默认 0,0）（`:35-66`）。示例：根目录 `sprites.json` 的 `Default` 作用于 `example2.png`、`example3.png` 和 `folderA/` 下两张图，而根目录 `example.png` 命中 `Specific`（`:68-82`）。
- **本地化**：`Locales/` 存放 `BasicMod` 的语言文件，文件名为 `语言代码.json`；wiki 称 `cz.json` 为简体中文、`en.json` 为英语、`ch.json` 为繁体中文（`Mod制作教程3-语言文件.md:5,11`）。`[推断]` 其中 `cz` 作“简体中文”明显违背通行语言代码惯例（`zh`），疑为 wiki 笔误或 NML 历史遗留，使用时应以源码/游戏语言设置核对。缺键时 `LocalizedTextManager` 会抛错、界面直接显示键名（`Mod制作教程3-语言文件.md:3`）。
- **热重载**：需主类实现 `IReloadable` 并在 `Reload` 写重载逻辑；需热更的函数加 `Hotfixable` 特性；在模组列表点击重载按钮触发（`Mod进阶教程8-模组重载.md:12-16`）。限制：只能改函数内部代码、不能改函数定义；添加函数是实验性功能（`:7-8`）。注意事项：Reload 不要重复 `Dictionary::Add`，尽量覆写而非添加；`AssetLibrary<T>::Add` 的覆写不完全安全，尤其 `ActorAsset`——`Actor` 直接引用 `ActorAsset` 实例，覆写不会更新 `Actor` 的引用，必须手动更新或仅修改字段；`Hotfixable` 可在运行时增删，匿名函数也能热更但同样需要该特性（`:20-23`）。
- **发布/上传**：在模组列表连续点击模组图标恰好 8 次（每次间隔 ≤1 秒），等待 3 秒弹出上传窗口；更新已有模组需填创意工坊 URL 中的 `FileId`，更新日志选填；新模组需身份验证：拥有 Discord 的 Modder role 或加入 GitHub 组织 `WorldBoxOpenMods`；跳过验证则归档为 `Unverified Mod`（`Mod制作教程N-上传.md:9-25`）。`[归纳]` 这揭示了 NML 的模组分发与 Steam 创意工坊打通，且包含基于 Discord/GitHub 的发布者信任分级。
- **API 稳定性约定**：wiki 未给出任何版本兼容承诺或弃用策略；“文档见 .xml 文件”（`Mod制作教程主页.md:3`）与“具体字段见 WorldBoxDocument”（`类介绍-GodPower.md:7`）说明接口说明主要靠 XML 文档注释，不在本仓库内。

## 10. 表现层与交互/网络

- **UI 扩展体系**：
  - 游戏交互栏由 `PowersTab` 管理，可向其中添加按钮（`Mod制作教程2-交互栏.md:3`）。`TabManager.CreateTab(tabId, "显示名键", "描述键", iconSprite)` 创建（`:9,14-15`）；`iconSprite` 可由 `SpriteTextureLoader.getSprite("ui/icons/iconKingdomZones")` 取得（`:14`）。`TabId` 需全局唯一（`:18`）。
  - 布局：`PowersTabExtension` 提供扩展方法，`tab.SetLayout(new List<string>{ "mod_info", "creatures", "tile_brush" })` 定义子栏目，`tab.AddPowerButton(栏目名, 按钮)` 添加按钮，最后 `tab.UpdateLayout()` 生效；子栏目名仅作分组用、从左到右排列并带分割线（`Mod制作教程2-交互栏.md:26-40`）。
  - 按钮工厂 `PowerButtonCreator`（`NeoModLoader.General` 下），与 NCMS 创建方法不同、把不同按钮的创建方法分离（`Mod制作教程4-按钮.md:5-7`）：`CreateWindowButton(ButtonId, WindowId, iconSprite, customParent, customPosition)` 打开指定窗口（`:12`）、`CreateGodPowerButton(GodPowerId, ...)` 普通 GodPower 按钮（`:26`）、`CreateToggleButton(GodPowerId, ...)` 开关按钮（`:39`）。`customParent`/`customPosition` 可选，为 null 时需后期自行 `PowersTab::AddPowerButton` 指定（`:20`）。本地化键约定：按钮需要 `"ButtonId"` 与可选 `"ButtonId Description"`，窗口按钮还需 `"WindowId Title"`（`:17-18`）。
- **窗口/特效/法术/状态效果**：对应 `Mod制作教程25-窗口.md`、`22-特效.md`、`23-法术.md`、`24-状态效果.md` 均为占位/空文件，无信息。
- **渲染解耦、批量渲染、调试工具、多人同步/网络**：wiki 无对应内容。仅 `Mod进阶教程10-Debug.md:1-3` 说明调试工具仍在开发，“核心组件（大致是提供断点、监视和表达式求值的等效功能）仍处在构思阶段”。`Mod进阶教程9-NCMS与NML通用mod.md:13` 提到 NCMS 仅把 `Code` 文件夹下文件当代码。

本章可查证发现汇总（均带锚点）：(1) 交互栏采用“页签→栏目列→按钮”三级结构，栏目名只作分组且按钮按添加顺序从左到右排列、栏间有分割线（`Mod制作教程2-交互栏.md:31-40`）；(2) 按钮工厂把“打开窗口”“GodPower 按钮”“开关按钮”三类创建方法分离（`Mod制作教程4-按钮.md:5-7,12,26,39`），按钮/窗口的本地化键命名固定（`:17-18`）；(3) 配置界面由 NML 统一渲染，配置类型仅三种控件 `SWITCH/SLIDER/TEXT`（`Mod制作教程5-模组配置.md:24`），并提供“友好交互界面”（`:3`）；(4) 图标来源以路径字符串为主：`SpriteTextureLoader.getSprite("ui/icons/iconKingdomZones")`（`Mod制作教程2-交互栏.md:14`）、`Resources.Load`（`Mod制作教程5-模组配置.md:25`）、模组 `iconPath`（`Mod制作教程主页.md:74`）。网络/多人：wiki 零信息。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

以下为面向“自研引擎插件系统”的可迁移要点；来源均为 wiki 的 [自述] 事实，落地方式为本人设计建议 `[归纳]`。

### Must

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **Asset/Instance 分离的资产注册表** | 省内存、避免同类实例重复属性；Mod 添加内容即注册资产 | `Actor = data(血量/位置/等级) + asset(种族/山地通行…)`，`Actor` 持 `ActorAsset` 引用；注册表按类型分库如 `AssetManager.traits`、`AssetManager.powers(PowerLibrary)` | `类介绍-Asset.md:3-11`；`Mod制作教程6-特质.md:30`；`类介绍-GodPower.md:5`；`Mod进阶教程8-模组重载.md:21` | 中：需先定义稳定 ID 与各库结构，并决定热重载时引用是否原地更新 |
| **声明式模组清单 + 依赖/可选依赖 + 条件编译宏** | 让加载顺序与“存在才调用”可控，避免硬依赖崩溃 | `mod.json` 含 `name/author/version/description/RepoUrl/iconPath`，ID 用 `作者.模组名`；`Dependencies[]` 全部满足且编译成功才加载；`OptionalDependencies[]` 存在时生成宏 `AUTHOR_MODNAME` 供 `#if` 分支 | `Mod制作教程主页.md:59-74`；`Mod进阶教程6-模组依赖.md:5-11,47-48,52-70` | 低-中：清单 schema + 依赖图 + 编译符号注入 |
| **Listener/Handler 事件枢纽（替代散落的代码补丁）** | 多个插件修改同一事件点时，散落 Prefix/Postfix 易冲突且耗性能；收敛为单一注入点 + 顺序分发 | `AbstractListener` 持有处理器列表（一对多，处理器只属一个监听），通过一次 transpiler/hook 注入“依次调用各处理器”；内置事件最小集可仿照 CityCreate/ClanCreate/CultureCreate/KingdomSetup/PlotStart/WarStart/WarEnd；提供 `RegisterHandler` 静态注册 | `Mod进阶教程2-监听与处理.md:3-4,8-16,22-28` | 中-高：需要引擎内注入点（或中间层 hook）与处理器顺序/异常隔离约定 |
| **本地化键约定 + 缺键告警** | 界面不出现原始键名，且键规则统一便于工具校验 | `Locales/<lang>.json` 扁平键值；约定 `<assetId>`、`<id> Description`、`<windowId> Title`、`trait_{id}`、`trait_{id}_info`；缺失时 `LocalizedTextManager` 报错而非静默 | `Mod制作教程3-语言文件.md:3,11,19-28`；`Mod制作教程4-按钮.md:17-18`；`Mod制作教程6-特质.md:14` | 低 |

### Should

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **资源目录约定式自动加载（含元数据覆盖链）** | 零注册即加载，降低 Mod 制作门槛；支持旧格式兼容 | 扫描 `GameResources`，图片→Sprite（`.meta` 优先于 `sprites.json`），`.ab`→AssetBundle，其余→TextAsset；忽略 `.` 开头文件；`sprites.json` 的 `Default`/`Specific` 按目录继承覆盖，字段 `PixelsPerUnit`/`Pivot`/`Rect` | `Mod制作教程6-资源加载.md:3-11,17-31,35-66` | 中：要写目录扫描、缓存与配置合并 |
| **默认配置落盘 + 玩家数据自动合并** | 升级模组新增配置项不破坏旧存档 | `default_config.json` → `Dictionary<groupId, List<ModConfigItem>>`；类型 `SWITCH/SLIDER/TEXT`；新增项自动并入玩家长期数据；窗口关闭时统一提交；回调以 `Type:Method` 声明 | `Mod制作教程5-模组配置.md:12-13,19,23-31,40,59` | 中：配置合并/迁移 + 回调绑定（注意静态与实例方法争议） |
| **插件接口分层：`IMod` 入口 + `BasicMod<T>` 便利基类** | 简单模组零样板，复杂模组仍可自行实现接口 | 加载器只认 `IMod`；`BasicMod<T>` 自引用泛型提供 `OnModLoad()`、`LogInfo`、`GetConfig()`、自带配置与语言文件支持 | `Home(English).md:12`；`Mod制作教程主页.md:53`；`Mod进阶教程6-模组依赖.md:59-67`；`Mod制作教程5-模组配置.md:9` | 低 |
| **单向 `oppositeArr` 之类的互斥声明** | 允许资产声明冲突，添加时自动移除对方 | 资产字段 `oppositeArr` 仅单向生效：添加 A 时移除 A 列表中的 B；文档需明确方向语义 | `Mod制作教程6-特质.md:12` | 低 |
| **UI 扩展点（页签-栏目-按钮/窗口三级）** | 让插件在既有交互栏加内容而不改原 UI 代码 | Tab（唯一 ID + 图标 + 本地化键）→ 栏目列（`SetLayout`）→ 按钮（窗口按钮/GodPower 按钮/开关按钮），`UpdateLayout` 提交；开关按钮代管 `toggleOption` | `Mod制作教程2-交互栏.md:3-46`；`Mod制作教程4-按钮.md:5-47` | 中-高：依赖引擎 UI 层预留扩展点 |

### Nice

| 机制 | 为什么 | 落地要点 | 来源锚点 | 适配代价 |
|---|---|---|---|---|
| **显式声明 + 特性标注的有限热重载** | 加快 Mod 开发迭代 | 入口 `IReloadable.Reload()`；函数级 `[Hotfixable]`；只允许改函数体，禁止改定义；文档明确“覆写而非追加”“被引用资产需原地改字段”；支持运行时增删特性 | `Mod进阶教程8-模组重载.md:7-23` | 高：需要可替换方法体/程序集热加载能力 |
| **旧格式兼容层** | 迁移期保留既有生态 | 加载器同时识别多种插件格式（native / BepInEx / 旧 NCMS），旧模组可运行但不获得新特性 | `Home(English).md:9-16`；`Mod进阶教程9-NCMS与NML通用mod.md:7,13` | 中 |
| **游戏内发布/校验流** | 一键上传到创意工坊 + 发布者分级（Verified/Unverified） | 模组列表隐藏手势触发上传窗口，填 Workshop FileId 与更新日志，按 Discord/GitHub 身份分级 | `Mod制作教程N-上传.md:9-25` | 中（依赖外部平台） |

## 12. 避坑、失败教训与未竟之处

### 教程作者明确警告的坑（[自述]）

1. **`ItemAsset` 语义过载**：同一类型被 5 个库复用，“看似巧妙，实际上导致了大量的语义不一致和字段冗余”；跨库真正有效的字段只有 `id` 与 `base_stats`（`Mod制作教程7-装备.md:5-8,19`）。这是“一个 DTO 打天下”的反面教材，自研资产系统应按库拆分字段或做类型分派。
2. **`Actor` 直接引用 `ActorAsset` 实例**：热重载时 `AssetLibrary<T>::Add` 覆写不会更新既有 `Actor` 的引用，必须手动更新引用或只改字段（`Mod进阶教程8-模组重载.md:21`）。教训：实例对原型资产是“强引用”，热替换需要间接层（句柄/ID 查表）而非直接对象引用 `[推断]`。
3. **`oppositeArr` 是单向的**（`Mod制作教程6-特质.md:12`）：两个互斥特质如果只配一边，反向移除不生效。
4. **`birth` 取值 [0,100] 不是 [0,1]**（`Mod制作教程6-特质.md:15`）：比率字段的量纲不统一是典型坑。
5. **`path_icon` / `iconPath` 以根目录/模组文件夹为起点**（`Mod制作教程6-特质.md:13`；`Mod制作教程主页.md:74`）；`IconPath` 经 `Resources.Load` 按根目录加载（`Mod制作教程5-模组配置.md:25`）——路径基准不一致容易出错。
6. **开关按钮的 `toggle_action` 不要自行添加 `PowerLibrary::toggleOption`**（`Mod制作教程4-按钮.md:44`）：框架已代管，重复添加会出问题。
7. **`mod.json`/`TabId`/`ButtonId`/`GodPowerId`/命名空间必须唯一**（`Mod制作教程2-交互栏.md:18`；`Mod制作教程4-按钮.md:17,31`；`Mod制作教程主页.md:91`）。
8. **`Reload` 方法不要重复 `Dictionary::Add`**（`Mod进阶教程8-模组重载.md:20`）。
9. **配置修改非即时生效**：关闭窗口后才应用（`Mod制作教程5-模组配置.md:59`）；新建 `PowersTab` 若未配语言文件，`LocalizedTextManager` 报错且显示原始键（`Mod制作教程3-语言文件.md:3`）。
10. **依赖“存在且编译成功”不保证运行正确**（`Mod进阶教程6-模组依赖.md:11`）；可选依赖调用前必须 `#if` 判断（`:45`）。

**避坑速查表（触发条件 → 后果 → 规避 → 证据锚点）**

| # | 触发条件 | 后果 | 规避 | 证据锚点 |
|---|---|---|---|---|
| 1 | 为同一 `ItemAsset` 填入只对另一库有意义的字段 | 字段被静默忽略、语义混乱；跨 5 个库只有 `id` 与 `base_stats` 通用 | 先用 `ItemAssetCreator` 参数学会各库有效字段，不要复用同一结构体 | `Mod制作教程7-装备.md:5-8,12,19` |
| 2 | 热重载时用 `AssetLibrary<T>::Add` 覆写已有 `ActorAsset` | `Actor` 仍引用旧实例，改动不生效 | Reload 中只改原 `ActorAsset` 实例的字段，或手动更新所有引用 | `Mod进阶教程8-模组重载.md:21` |
| 3 | `Reload` 中重复执行 `Dictionary::Add` 同一键 | 抛重复键异常/重载失败 | 覆写赋值而非追加；保持幂等 | `Mod进阶教程8-模组重载.md:20` |
| 4 | 试图用热重载修改函数签名或新增函数 | 不生效或实验性失败 | 热更只用于改函数体；结构改动走重启 | `Mod进阶教程8-模组重载.md:7-8` |
| 5 | 匿名函数想被热更但未加 `[Hotfixable]` | 不热更 | 对匿名函数同样标注该特性（可运行时增删） | `Mod进阶教程8-模组重载.md:22-23` |
| 6 | 只给 A 特质配置 `oppositeArr` 包含 B，期望加 B 时自动移除 A | 反向不生效（列表是单向的） | 需要双向互斥时两边都配置，或显式处理 | `Mod制作教程6-特质.md:12` |
| 7 | `birth` 按 [0,1] 填小数（如 0.5） | 概率被当作 0.5% 而非 50% | 使用 [0,100] 量纲（示例 50f=50%） | `Mod制作教程6-特质.md:15,24` |
| 8 | 为开关按钮对应的 GodPower 在 `toggle_action` 里再加 `PowerLibrary::toggleOption` | 开关逻辑被重复处理 | 使用 `CreateToggleButton` 时不要自行添加 | `Mod制作教程4-按钮.md:44` |
| 9 | 两个 Mod 使用相同 `TabId`/`ButtonId`/`GodPowerId`，或同命名空间/类名 | ID 冲突、本地化或加载问题 | 全部加唯一前缀；命名空间取自己独有的 | `Mod制作教程2-交互栏.md:18`；`Mod制作教程4-按钮.md:17,31`；`Mod制作教程主页.md:91` |
| 10 | 创建页签但未在 `Locales/*.json` 添加显示名/描述键 | `LocalizedTextManager` 抛错、界面显示原始键 | 每个可见 ID 都配 locale：`ButtonId`、`ButtonId Description`、`WindowId Title`、`groupId`、`Id` | `Mod制作教程3-语言文件.md:3`；`Mod制作教程4-按钮.md:17-18`；`Mod制作教程5-模组配置.md:61` |
| 11 | 以为改配置滑块后立刻生效而在同帧读取新值 | 读到旧值，因为关闭窗口才统一应用 | 把依赖逻辑放进配置回调或在关闭后触发 | `Mod制作教程5-模组配置.md:59` |
| 12 | 把 `Callback` 写成非静态/实例方法（或反之） | 取决于运行时实际绑定规则，可能找不到回调 | 先按文本“静态、单参数、值类型”写并核对源码；注意文档示例自相矛盾 | `Mod制作教程5-模组配置.md:33,51` |
| 13 | 图标路径以 `Assets/` 等游戏安装路径为基准 | 加载失败：`path_icon`/`iconPath` 从根目录、模组文件夹起算 | 统一用相对根目录路径字符串（如 `ui/icons/...`） | `Mod制作教程6-特质.md:13`；`Mod制作教程主页.md:74` |
| 14 | 在 `GameResources` 下放置以 `.` 开头的资源或依赖 `GameResourcesReplace` | 不被自动加载 | 改名，或代码自行加载 | `Mod制作教程6-资源加载.md:5` |
| 15 | 认为声明了 `Dependencies` 就保证依赖模组运行正常 | 依赖“编译成功”不等于运行正常 | 运行时仍需容错 | `Mod进阶教程6-模组依赖.md:11` |
| 16 | 直接调用可选依赖的方法而未用 `#if MACRO` 判断 | 可选依赖缺失时编译/加载失败 | `#if AUTHOR_MOD` 包裹调用，IDE 手动加 `DefineConstants` | `Mod进阶教程6-模组依赖.md:45,47-55,73-78` |
| 17 | 修改游戏常用事件时直接给多个 Mod 各写 Prefix/Postfix | 补丁冲突、性能下降 | 改用 Listener/Handler 或通过 PR 将新监听器并入 NML | `Mod进阶教程2-监听与处理.md:3-4,33-35` |

### 文档/仓库自身的未竟之处与“不要照抄的部分”

- **24/44 篇为占位或空文件**，其中包含全部世界模拟核心主题：生物、建筑、资源、地形、群系、阵营、种族、科技、成就、属性、灾难、纪元、特效、法术、状态效果、窗口；进阶篇的 Harmony、城市 AI、国家 AI、生物 AI、特殊生物。不能把教程列表中的标题当作“NML 已提供对应封装 API”的证据——`Mod制作教程主页.md:105-112` 只是计划目录。
- **编号重复与混乱**：存在 `Mod制作教程6-特质.md` 与 `Mod制作教程6-资源加载.md` 同为第 6 节；`Mod制作教程7-装备.md` 正文承诺“逐个解释各个 `Item.*Library`”，实际只写了概览，饰品/防具/武器材料、修饰符、物品三节均为空（`:28-36`，其中 `:32` 写明“不想写了, 等等吧”`[自述]`）。
- **文档自相矛盾处**：配置回调称“静态函数”（`Mod制作教程5-模组配置.md:33`）但示例为非静态（`:51`）；`cz.json` 被称为简体中文（`Mod制作教程3-语言文件.md:11`）。
- **中英文文档不同步**：英文 `ModTutorialHome.md:103-115` 写明 2~N 节与推荐内容“No English version yet”，跳回中文页。
- **对外部文档的强依赖**：教程称“具体的文档见 .xml 文件”（`Mod制作教程主页.md:3`）、“具体各个字段的含义见 WorldBoxDocument”（`类介绍-GodPower.md:7`），而这些内容不在 wiki 仓库中，单靠 wiki 无法完整开发。
- **未完成工具**：Debug 工具、断点/监视/表达式求值仍处“构思阶段”（`Mod进阶教程10-Debug.md:3`）。
- **不要照抄**：`ItemAsset` 式的多库共用结构、`Actor` 直接持有 `ActorAsset` 引用的热更新方式、无 schema 校验的 JSON 清单（字段拼写靠文档）、用 `cz` 表示简体中文的语言代码映射。
- **仓库维护层面**：浅克隆单提交、2023 年后无更新、中文文档转 GitBook；wiki 是二手教程而非规范文档。

## 13. 关键源码导读路径

> 说明：本仓库仅含 wiki Markdown，不含源码。以下先列本地 wiki 的“关键页导读”，再列 wiki 中链接到的上游源码路径（仅路径线索，未读取，未验证，供后续在源码仓库核对）。

本地 wiki（相对 `web_refs/w06-modloader-wiki/`）：

1. `Mod制作教程主页.md:1-122` — 中文总入口：工程结构、`mod.json`、`ModClass.cs`、教程目录与“推荐的内容”阅读顺序。
2. `ModTutorialHome.md:1-116` — 英文总入口：三种模组格式（`IMod`/BepInEx/NCMS，`:9-16`）、`OnLoad/Hello World!/Loaded` 日志（`:91-95`）。
3. `Mod制作教程2-交互栏.md:9-46` — `TabManager.CreateTab`、`SetLayout`/`AddPowerButton`/`UpdateLayout` 的完整示例。
4. `Mod制作教程3-语言文件.md:1-31` — `Locales/<lang>.json` 与键约定、`LocalizedTextManager` 报错现象。
5. `Mod制作教程4-按钮.md:9-47` — `PowerButtonCreator` 三种工厂及参数/本地化键表格、`toggleOption` 注意事项。
6. `Mod制作教程5-模组配置.md:7-61` — `IConfigurable`/`ModConfig`、`default_config.json` schema、`ModConfigItem` 字段、回调与提交时机。
7. `Mod制作教程6-资源加载.md:3-82` — `GameResources` 扫描规则、`.meta` vs `sprites.json`、`NCMSSpritesSettings` 示例与继承覆盖。
8. `Mod制作教程6-特质.md:11-31` — `ActorTrait` 字段、`oppositeArr`、locale key、`birth` 范围、`AssetManager.traits.Add`。
9. `Mod制作教程7-装备.md:3-25` — `ItemAsset` 五库复用、`base_stats` 合成公式、`ItemAssetCreator` 指路。
10. `Mod进阶教程2-监听与处理.md:3-35` — Listener/Handler 动机、一对多、HarmonyTranspiler 注入、7 组内置监听器表。
11. `Mod进阶教程6-模组依赖.md:5-78` — `Dependencies`/`OptionalDependencies`、模组 ID 格式、`CompiledMods`、宏命名规则、`BasicMod<ModClass>` 示例。
12. `Mod进阶教程8-模组重载.md:3-23` — `IReloadable`/`Hotfixable`、重载限制与 `ActorAsset` 引用陷阱。
13. `Mod制作教程N-上传.md:5-25` — 创意工坊上传隐藏手势、`FileId`、身份验证与 `Unverified Mod`。
14. `类介绍-Asset.md:3-11` — Asset 定义、生物 `data + asset` 拆分、引用共享。
15. `类介绍-GodPower.md:3-7` — `GodPower` 继承 `Asset`、`AssetManager.powers`、行为范围。

wiki 中链接的上游源码路径（仅线索，未读取）：`general/event/listeners/CityCreateListener.cs`、`general/event/handlers/CityCreateHandler.cs`（`Mod进阶教程2-监听与处理.md:14,22`）；`api/IReloadable.cs`、`api/attributes/HotfixableAttribute.cs`（`Mod进阶教程8-模组重载.md:12,15`）；`general/game/ItemAssetCreator.cs`（`Mod制作教程7-装备.md:12`）；`utils/SpriteLoadUtils.cs`（`Mod制作教程6-资源加载.md:31`）；其余监听器/处理器按 `Mod进阶教程2-监听与处理.md:22-28` 的表格路径规律命名。

## 14. 局限与未验证项

1. **一手材料体量小且断更**：44 篇中仅 19 篇有实质正文、中文字符约 5,454；单一浅提交（2023-12-24），无法确认 wiki 内容对应哪个 ModLoader 版本，也无法看到之前的修订。
2. **非源码证据**：所有类型名/方法名/命名空间均来自社区教程示例，未经源码或运行验证；可能已过时或与实现有出入。按任务边界未读取源码仓库 `repos/31-neomodloader`。
3. **有意未访问的外部文档**：`Home(简体中文).md:3` 指向的 GitBook（`worldboxopenmods.gitbook.io/mod-tutorial-zh/`）、`Mod制作教程主页.md:3` 所指 `.xml` 文档、`类介绍-GodPower.md:7` 所指 `WorldBoxDocument`、模板仓库 `ModTemplate`、示例仓库 `ModExample` 均不在本地，未抓取/未验证；它们很可能包含占位页缺失的 API 说明。
4. **核心模拟主题缺失**：主循环/tick 钩子、世界生成、AI、寻路、宏观规则更新频率、存档格式、序列化/版本迁移、确定性、性能数据、调试接口、网络均为“不适用（wiki 未覆盖）”，报告中相关段落仅给出对象存在性线索（`[推断]`/`[归纳]`），不能作为实现依据。
5. **文档内部不一致**：`Callback` 静态性（`Mod制作教程5-模组配置.md:33` vs `:51`）、`cz`=简体中文（`Mod制作教程3-语言文件.md:11`）、`BasicMod` 与 `IMod` 关系（`Home(English).md:12` vs `Mod制作教程主页.md:53` vs `Mod进阶教程6-模组依赖.md:59` 的 `BasicMod<ModClass>`）三处需以源码为准。
6. **向自研引擎迁移的取舍**：wiki 展示的是 Unity/Mono 上的“运行时 Harmony 注入 + 资产注册表”式插件方案；其 Listener/Handler、依赖宏、默认配置合并策略与引擎无关、可迁移；而热重载与 `HarmonyTranspiler` 高度依赖 .NET/Mono 运行时，若自研引擎非 .NET，需替换为原生事件钩子或脚本层拦截，成本显著上升 `[推断]`。
7. **置信度**：对 wiki “写了什么”的置信度为高（逐行读取原文）；对 WorldBox/NML “实际如何实现”的置信度为低-中。

## 15. 架构自测：十个必须能回答的问题（Mod 开发视角）

> 说明：本 wiki 是 Mod 开发教程而非引擎源码，问题按“若我是 NML Mod 开发者/自研插件系统设计者，能否据此回答”改写。凡 wiki 无信息的题，如实写“无法回答（wiki 未覆盖）”并给出可查证的相关线索与锚点，不编造。

**Q1. 模组入口到游戏内首次可用（第一帧/首次加载）的完整调用链是什么？**
- **可答部分**：工程放入 `Mods` → NML 读取 `mod.json`（`name/author/version/description/RepoUrl/iconPath`，`Mod制作教程主页.md:59-74`）→ 解析 `Dependencies`，全部存在且正确编译才加载（`Mod进阶教程6-模组依赖.md:11,24`）→ 加载主类 `BasicMod`/`BasicMod<ModClass>`（`Mod制作教程主页.md:53`；`Mod进阶教程6-模组依赖.md:59`）→ 基类打 `OnLoad` 日志后执行 `OnModLoad()`（用户代码，`Mod进阶教程6-模组依赖.md:61-63`）→ 最后打 `Loaded`（`Mod制作教程主页.md:93-98`）→ 模组出现在 NML 模组管理界面（`Mod制作教程主页.md:99`）。
- **不可答部分**：“第一帧模拟”如何启动、`OnLoad` 与游戏主循环/世界加载的先后关系、是否有 `OnUnload`/逐帧回调：wiki 无正文（`Mod进阶教程1-Harmony.md` 为占位）。
- **锚点**：`Mod制作教程主页.md:53,59-74,93-99`；`Mod进阶教程6-模组依赖.md:11,24,59-67`。

**Q2. 一次 tick/step 的状态变化顺序与系统间依赖是什么？**
- **无法回答（wiki 未覆盖）**：没有任何主循环、更新顺序、固定步长或系统依赖描述。可查证的只有两类“游戏内触发点”：一是七组 Listener 所代表的事件（城市创建/家族创建/文化创建/国家创建/Plot 开始/战争开始/战争结束，`Mod进阶教程2-监听与处理.md:22-28`），二是 `GodPower` 代表的玩家行为（放置生物、修改地形、调整时间流速等，`类介绍-GodPower.md:3`）。`[推断]` 事件触发时 Listener 注入代码依次调用已注册 Handler（`Mod进阶教程2-监听与处理.md:12`），但触发时机相对 tick 的位置、处理器顺序 wiki 未写。
- **锚点**：`Mod进阶教程2-监听与处理.md:12,22-28`；`类介绍-GodPower.md:3`；`Mod进阶教程3-城市AI.md`（空文件）。

**Q3. 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **可答**：
  - 通用：在模组工程（`ModClass.cs` + `mod.json` + `Locales/*.json`，`Mod制作教程主页.md:45-53`）的 `OnModLoad()` 中构造资产并 `Add` 到对应 `AssetManager` 库。
  - 特质：`new ActorTrait{ id, path_icon, type, birth, group_id }`，设置 `base_stats[...]`，然后 `AssetManager.traits.Add(trait)`；必须配 `trait_{id}` / `trait_{id}_info` 语言键（`Mod制作教程6-特质.md:14,20-30`）。
  - 物品/装备/材料/词条：统一为 `ItemAsset`，分别注册到 `ItemLibrary`、`ItemArmorMaterialLibrary`、`ItemAccessoryMaterialLibrary`、`ItemWeaponMaterialLibrary`、`ItemModifierLibrary`；有效通用字段仅 `id` 与 `base_stats`；`ItemAssetCreator` 参数即各库有效字段（`Mod制作教程7-装备.md:5-6,12,19`）。具体注册调用未在 wiki 给出。
  - 神力/按钮：先创建并添加对应 `GodPower`（`AssetManager.powers`，`PowerLibrary`），再用 `PowerButtonCreator.CreateGodPowerButton`/`CreateToggleButton` 生成按钮，挂到 `PowersTab` 栏目（`Mod制作教程4-按钮.md:26,31,39`；`Mod制作教程2-交互栏.md:31-37`；`类介绍-GodPower.md:5`）。
  - 事件：继承 `AbstractHandler`（如 `CityCreateHandler`）并用对应监听器的 `RegisterHandler` 注册，或继承 `AbstractListener` 自建监听器（`Mod进阶教程2-监听与处理.md:16,22-28,33`）。
- **缺口（占位页）**：生物、建筑、资源、地形、群系、阵营、种族、科技、成就、属性、灾难、纪元、特效、法术、状态效果、窗口的添加流程均无正文（对应 `Mod制作教程8~25` 为占位或空文件）。
- **锚点**：`Mod制作教程6-特质.md:20-30`；`Mod制作教程7-装备.md:5-19`；`Mod制作教程4-按钮.md:26-44`；`Mod进阶教程2-监听与处理.md:16,33`。

**Q4. 典型智能体（Actor/城市/国家）从感知到行动/完成任务的完整决策链？**
- **无法回答（wiki 未覆盖）**：`Mod进阶教程3-城市AI.md`（0 字节）、`Mod进阶教程4-国家AI.md`（占位）、`Mod进阶教程5-生物AI.md`（占位）、`Mod进阶教程7-特殊生物.md`（占位）全部无正文。仅能确认实体具备的静态线索：`Actor` 的 `data` 含当前血量、位置、等级，`ActorAsset` 含种族与“能否在山地行走”（`类介绍-Asset.md:7-9`）；属性由装备/词条的 `base_stats` 叠加（`Mod制作教程7-装备.md:23,25`）；特质可影响属性（`Mod制作教程6-特质.md:28`）。无需求、目标、计划、行为树、效用、任务队列任何信息。
- **锚点**：`类介绍-Asset.md:7-9`；`Mod制作教程6-特质.md:28`；`Mod制作教程7-装备.md:23-25`。

**Q5. 实体如何存储、索引、查找、销毁？**
- **可答部分**：存储上 `[推断]` 采用“实例 data + 共享 asset 引用”的对象模型：生物 data 存当前血量、位置、等级；asset 存种族、山地通行等类级信息；“一般 asset 都是引用，而不是拷贝”，以省内存并避免重复设置（`类介绍-Asset.md:7-11`）。`Actor` 直接引用 `ActorAsset`（`Mod进阶教程8-模组重载.md:21`）。资产按类型放入 `AssetLibrary<T>`（`AssetManager.traits`、`AssetManager.powers`）（`Mod制作教程6-特质.md:30`；`类介绍-GodPower.md:5`；`Mod进阶教程8-模组重载.md:21`）。
- **不可答部分**：实体 ID 分配、对象池、空间索引、查找 API、销毁/回收机制：wiki 零信息。
- **锚点**：`类介绍-Asset.md:7-11`；`Mod进阶教程8-模组重载.md:21`；`Mod制作教程6-特质.md:30`。

**Q6. 寻路/空间查询怎么做、复杂度与缓存如何？**
- **无法回答（wiki 未覆盖）**：无寻路、网格/分块、空间索引、缓存条目。唯一相关线索是 `ActorAsset` 的“能否在山地行走”属性（`类介绍-Asset.md:9`），`[推断]` 移动需按地形类型判断通行性；`GodPower` 可修改地形（`类介绍-GodPower.md:3`），`[推断]` 地形变化后通行性判定会随之变化，但重算/缓存策略不明。
- **锚点**：`类介绍-Asset.md:9`；`类介绍-GodPower.md:3`；`Mod制作教程11-地形.md`（占位）。

**Q7. 世界如何生成、随机性与种子如何管理？**
- **无法回答（wiki 未覆盖）**：`Mod制作教程11-地形.md`、`Mod制作教程12-群系.md` 均为占位，无生成管线、噪声、种子、RNG 的说明。仅可确认“地形”是神力可编辑对象（`类介绍-GodPower.md:3`），“群系”被列为计划教程主题。训练可确定的唯一概率量纲示例是特质 `birth` 取 [0,100] 表示出生携带概率（`Mod制作教程6-特质.md:15,24`），其 RNG 来源未说明。
- **锚点**：`类介绍-GodPower.md:3`；`Mod制作教程6-特质.md:15,24`；`Mod制作教程12-群系.md`（占位）。

**Q8. 存档/读档/版本迁移覆盖哪些状态、如何一致？**
- **可答部分（只涉及配置）**：`default_config.json` 是模组默认配置，加载后写入玩家长期数据；对新增配置项，NML 会自动加入玩家长期数据（`Mod制作教程5-模组配置.md:12-13`）。`[归纳]` 这是“默认值合并进玩家持久数据”的迁移策略：老存档缺新键时补默认值。配置修改在窗口关闭后统一应用（`:59`）。
- **不可答部分**：世界状态存档格式、实体/资产序列化、版本号与迁移脚本、确定性：wiki 零信息。另：模组清单有 `version` 字段（`Mod制作教程主页.md:63`），但无任何版本迁移规则。
- **锚点**：`Mod制作教程5-模组配置.md:12-13,59`；`Mod制作教程主页.md:63`。

**Q9. 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
- **有证据的两条**：(1) 多 Mod 对常用事件各自打 `HarmonyPrefix`/`HarmonyPostfix` 的冲突与性能开销 → 改为 `AbstractListener` 用一次 HarmonyTranspiler 注入并按列表依次调用 Handler（`Mod进阶教程2-监听与处理.md:3-4,12`）；(2) 同类实体重复设置相同属性浪费内存 → `Asset` 共享引用（`类介绍-Asset.md:11`）。此外资源侧用 `sprites.json` 的 `Default`/`Specific` 按目录继承覆盖，避免逐文件配置（`Mod制作教程6-资源加载.md:29,58-60`）。
- **无证据**：任何量化基准、主循环耗时、渲染/寻路/人口规模瓶颈、多线程/GPU 方案均未提及。
- **锚点**：`Mod进阶教程2-监听与处理.md:3-4,12`；`类介绍-Asset.md:11`；`Mod制作教程6-资源加载.md:29,58-60`。

**Q10. 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **可答（最小侵入路径）**：不改游戏源码，走 NML 的扩展点：① 在 `OnModLoad()` 中用 `AssetLibrary` 注册新资产（特质：`AssetManager.traits.Add`，`Mod制作教程6-特质.md:30`；物品等经 `ItemAsset` 库，`Mod制作教程7-装备.md:5-6`）；② 新“上帝权力”实现为 `GodPower` 资产并加入 `AssetManager.powers`（`PowerLibrary`），`GodPower` 涵盖放置生物、修改地形、调整时间流速等行为（`类介绍-GodPower.md:3-5`）；③ 用 `PowerButtonCreator.CreateGodPowerButton("GodPowerId", icon, parent, pos)` 或 `CreateToggleButton(...)` 生成按钮（开关按钮会代管 `PowerLibrary::toggleOption`，不要自行再加，`Mod制作教程4-按钮.md:39,44`）；④ 用 `TabManager.CreateTab` 建页签、`SetLayout([...])` 分栏、`AddPowerButton` 挂按钮、`UpdateLayout()` 生效（`Mod制作教程2-交互栏.md:9-40`）；⑤ 补全本地化键（`ButtonId`、`ButtonId Description`、`TabDisplayName's Key`、`TabDescription's Key` 等，`Mod制作教程4-按钮.md:17`；`Mod制作教程3-语言文件.md:19-28`）；⑥ 若需响应城市/家族/文化/国家/Plot/战争事件，注册 Handler 到对应 Listener（`Mod进阶教程2-监听与处理.md:16,22-28`）；⑦ 需要跨 Mod 复用时声明 `Dependencies`/`OptionalDependencies`（`Mod进阶教程6-模组依赖.md:5-7`）。
- **锚点**：`类介绍-GodPower.md:3-5`；`Mod制作教程4-按钮.md:26,39,44`；`Mod制作教程2-交互栏.md:9-40`；`Mod进阶教程2-监听与处理.md:16,22-28`。

**自测结论**：10 题中可给出实际答案或部分答案的为 Q1、Q3、Q5、Q8（仅配置）、Q9（仅两条架构动机）、Q10；无法回答的为 Q2、Q4、Q6、Q7。原因一致：wiki 24 篇无正文且无源码；自研引擎迁移时须把这些问题列为需以源码/GitBook 回填的缺口（见第 14 章与 `APPENDIX.md` 的“未验证项清单”）。
