# 33-zhulu-rebuild 深度调研报告：ZhuluRebuild（逐鹿）

> 阅读约定：本报告全部源码路径均相对仓库根 `repos/33-zhulu-rebuild/`。`Scripts/...:行号` 为写作时按实际文件核对的行号；标注 `[推断]` 的是基于代码结构的合理推断而非作者明言，标注 `[归纳]` 的是跨多处代码归并出的结论，标注 `[自述]` 的是源码注释中作者声称的经验/数字（未经运行验证）。本仓库是**纯源码 Mod**（无预编译 DLL），无法在调研环境中运行 WorldBox，因此运行时行为全部来自代码与注释的静态核对。

## 0. 元信息与仓库速览

- **项目 / 仓库 URL**：ZhuluRebuild（逐鹿）— https://github.com/ottoelysia688-beep/ZhuluRebuild-Public
- **本地路径**：`repos/33-zhulu-rebuild/`
- **commit**：`c87ee69458bbe8b018eb5c71d50ae138d6a3dd69`，提交时间 `2026-10-24T19:35:33+08:00`，仅 1 次提交，提交信息为「逐鹿 ZhuluRebuild v1.3.0 初始公开提交——东方王朝政治模拟×游牧双体系源码（WorldBox v0.51.2 / build 549，NeoModLoader 源码模式；AI 史官为可选功能，不接入亦可完整游玩）」。
- **许可证**：仓库内**没有 LICENSE 文件**，README 与 `mod.json` 也未声明许可证；仅在 README 末尾署名「逐鹿 Team」，`mod.json:4` 写 `"author": "Zhulu Team"`、`GUID: ZHULU_TEAM_ZHULUREBUILD`。**[归纳] 授权状态不明，复用源码前必须征得作者许可。**
- **规模**：352 个文件（不含 `.git`），约 3.3MB。按扩展名：`.cs` 175 个、`.png` 159 个（其中 `GameResources/ui/zhulu/` 下 158 张 + 根目录 `icon.png`）、`.json` 11 个（`Configs/` 8 个 + `Locales/zh.json` + `default_config.json` + `mod.json`）、`.csproj` 3 个、`.txt` 1、`.md` 1、`.html` 1、`.gitignore`。
- **代码行数估算**：`Scripts/**` 约 57,700 行 C#（`wc -l` 分目录统计：Domain 25,865、UI 17,179、Adapters 4,225、Naming 4,109、Interop 2,149、Core 1,647、Presentation 1,108、Persistence 1,053、Gameplay 272、Assets 125）；`Tests/**` 约 3,472 行 C#（22 个测试文件 + `Tests/ilscan/Program.cs`）；合计约 **6.1 万行 C#**。配置 JSON（`Configs/` + `Locales/`）约 3,125 行。
- **目标宿主**：WorldBox v0.51.2（build 549），依赖 NeoModLoader（NML）源码模式编译，Harmony（BepInEx 的 `0Harmony.dll`）。`ZhuluRebuild.csproj:5` 目标框架 `net48`，以 `HintPath` 引用游戏托管 DLL（`Assembly-CSharp.dll`、`UnityEngine*.dll`、`Newtonsoft.Json.dll`、`NeoModLoader.dll`、`0Harmony.dll`，`ZhuluRebuild.csproj:27-70`），`Release` 配置排除 `Scripts\Development\**`（`ZhuluRebuild.csproj:74`），`Tests\**` 归属独立测试工程（`ZhuluRebuild.csproj:80`）。
- **维护状态**：代码注释中密集出现 2026-08-15 至 2026-10-24 的迭代日期，且带大量「阶段2X」「批次N」「F1/F6/F9」「D批」「LlmFix-N」等内部追踪标号（例如 `Scripts/Adapters/ZhuluYearDriverPatch.cs:15`、`Scripts/Core/ZhuluConfig.cs:37-60`、`Scripts/Domain/OrthodoxMandateManager.cs:2246` 附近），说明这是长期内部迭代后的首次公开快照；仓库只有 1 个提交，`.gitignore` 第 1 行级内容屏蔽了 `.runtime`（见 `Scripts/Interop/LlmConfigStore.cs:11` 注释「该目录已被 .gitignore 覆盖」），作者注释多处引用 `docs/修复方案-20261023.md`、`docs/快照SchemaV5设计-20260823.md`、`docs/移出代码存档-称号后缀.md`、`AI_KNOWLEDGE_BASE.md` 等**未随仓库公开的文档**（如 `Scripts/Core/ZhuluPatchRegistry.cs:13`、`Scripts/Persistence/ZhuluSaveSchema.cs:8`、`Scripts/Main.cs:243`），属于「代码与经验注释齐全、设计文档缺失」的半开放状态。
- **一句话定位**：在不改动 WorldBox 本体 DLL 的前提下，用 Harmony 补丁 + NML 窗口/贴图 API + 自有快照存档，把一个原版「文明/国王/战争/城市」的沙盒游戏改造成「东方王朝政治模拟（爵位、官制、科举、党争、天命、谥法、中文命名）× 游牧双体系（六级草原勋爵 + 长生天眷）」的大型玩法重构 Mod，并额外挂接可选的大模型「AI 史官」生成帝王盖棺评语与断代史。

### 仓库根目录清单

| 路径 | 内容 | 性质 |
|---|---|---|
| `Scripts/` | 全部 Mod 源码，175 个 `.cs`（按命名空间分 10 个子目录） | 核心 |
| `Tests/` | 独立 `net10.0-windows` 控制台测试工程（零 NuGet 依赖的迷你测试运行器，41 个测试套件） | 质量保障 |
| `Configs/` | `FeatureFlags.json`、`Policies.json`、`Offices.json`、`Traits.json`、`EraNames.json`、`ChineseNames.json`、`NamingExempt.json`、`UiLayout.json` | 数据与配置 |
| `Locales/zh.json` | 窗口标题/说明本地化表（与代码内 `LM.AddToCurrentLocale` 重复/补充） | 本地化 |
| `GameResources/ui/zhulu/` | 158 张 PNG（actions/brand/candidates/decorations/events/factions/governance/identities/navigation/offices/panels/policies/roles/traits 共 14 个子目录） | 美术资源 |
| `web/worldbox-like.html` | 610 行单文件 HTML/JS「方块上帝 · WorldBox-like 单文件版」小原型（`fbm` 噪声地形、`simTick`、`updateDynasty` 等），**不被 `ZhuluRebuild.csproj` 编译、Mod 代码不引用** | 仓库内嵌的开发原型/无关附送物 [推断] |
| `mod.json` / `README.md` / `逐鹿玩法速览.txt` | NML 清单、面向玩家说明、游戏内手册同源文本 | 发布物 |
| `default_config.json` | NML ModConfig 模式定义（唯一项 `SplitEventsEnabled`，回调指向 `ZhuluModConfig:SetSplitEventsEnabled`） | 配置 UI |
| `ZhuluRebuild.csproj` | Mod 本体工程（`net48`，源码模式由 NML 本地编译） | 构建 |

## 1. 项目定位与架构总览

### 1.1 要解决的问题与设计目标

WorldBox 原生只模拟到「王国—城市—国王—战争—文化/宗教/语言」的粗粒度文明层，没有官僚制、科举、党争、正统性（天命）、谥法、年号、家族谱牒与详细继承法统。`逐鹿玩法速览.txt` 给出产品目标：东方五等爵（邑→子→伯→侯→公→天命国天朝）、游牧六级（部族→大部→部盟→汗国→大汗庭→王庭）、两套彼此独立的天命/天眷、官制/科举/党争/国策在东西两套体制下「数值相同、称谓与风味不同」、附庸朝贡/互不侵犯/和约/宣称战争、叛军临时体制、以及「一般 100 年后才会战争常态化」的长线节奏。`README.md` 与 `mod.json` 的「15 个子系统」是营销口径，实际代码中可数的领域管理器超过 30 个（见 §1.4 全模块覆盖表）。

架构上的核心约束（从代码反推）：
1. **宿主不可改**：所有扩展必须通过 Harmony 补丁、NeoModLoader 扩展点、反射访问 internal 成员与游戏自带 `custom_data` 容器完成；`Scripts/Adapters/*` 与 `Scripts/Naming/*` 共约 8,300 行承担「翻译层」，Domain 层不直接依赖 Harmony（除极少数 `AccessTools` 反射，如 `OfficialRatingManager.GetBaseStat`）。
2. **长寿命存档兼容**：玩家一局可能跑数百年，存档里包含几十个子系统的状态；`Scripts/Persistence/` 用「快照文件为唯一权威源 + 版本化 Schema + 缺段跳过 + 损坏隔离」来保证升级/读档不炸。
3. **主线程预算敏感**：WorldBox 的模拟主循环不可控，Mod 只能在 Update 钩子里抢时间；因此年度系统被拆成「按国队列 + 按帧 4ms 预算 + 全局 5 阶段 x 3 秒轮询」（`Scripts/Adapters/ZhuluYearDriverPatch.cs:10-29`）。
4. **可回滚/可审计**：每个大机制都配一个 `ZhuluConfig` 开关（如 `modifier_cache_enabled`、`snapshot_gzip`、`naming_manual_rename_capture`、`no_heir_resolution`），补丁安装有登记表与运行期屏蔽清单，启动时有只读兼容性报告（`Scripts/Core/ZhuluCompatibilityReport.cs:29-129`）。

### 1.2 顶层模块图

```
                    ┌──────────────────────── NeoModLoader ────────────────────────┐
                    │  BasicMod<Main>.OnModLoad()  →  Main.Update() 每帧          │
                    └───────────────┬──────────────────────────────────────────────┘
                                    │
             ┌──────────────────────▼───────────────────────┐
             │ Scripts/Main.cs（生命周期调度 + 换君观察）     │
             └───┬───────────┬───────────┬───────────┬──────┘
                 │           │           │           │
   ┌─────────────▼──┐ ┌──────▼──────┐ ┌──▼────────┐ ┌▼───────────────┐
   │ Core/          │ │ Adapters/   │ │ Naming/   │ │ Persistence/   │
   │ ZhuluBootstrap │ │ Harmony 补丁 │ │ 中文命名   │ │ 快照 v5 存档   │
   │ ZhuluConfig    │ │ YearDriver  │ │ (getName  │ │ SaveCore/Schema│
   │ ZhuluPatchReg  │ │ SavePatch   │ │  拦截)    │ │ SnapshotCodec  │
   │ ZhuluContext   │ │ Warfare…    │ │           │ │ KingdomDataExt │
   │ Deterministic  │ │ NativeMod…  │ │           │ │ ZhuluPreferences│
   └───────┬────────┘ └──────┬──────┘ └─────┬─────┘ └───────┬────────┘
           │                 │ 调用           │             │ ISnapshotSection 注册
           ▼                 ▼                ▼             ▼
   ┌──────────────────────────────────────────────────────────────────────┐
   │ Scripts/Domain/  ~40 个领域管理器（纯 C#，主要用游戏对象）             │
   │ 正统天命 OrthodoxMandateManager / 游牧天眷 NomadicMandateManager      │
   │ 国策 PolicyManager / 官制 OfficeManager / 科举 KejuManager            │
   │ 党争 FactionManager+FactionPoliticsManager / 继承 SuccessionManager   │
   │ 财政 TreasuryManager / 稳定 StabilityManager / 政体 RegimeManager     │
   │ 战争 ZhuluWarService+WarGateway+WarScoreRules / 宣称 ClaimManager     │
   │ 附庸 VassalManager / 邦交 ZhuluDiplomacyService / 腐败权势 Corruption │
   │ 身份 IdentityClassifier / 家族 FamilyRegistry+RoyalRegistry           │
   │ 史册 ChronicleManager / 个人史册 PersonHistoryManager / 谥法 Shi…     │
   │ 体制 KingdomCivilizationService / 爵位 ZhuluTierService+Nomadic…      │
   │ 礼治 ZhuluLiZhiService / 特质 TraitManager / 命名交互 Naming          │
   └──────────┬──────────────────────┬──────────────────────┬────────────┘
              │ 唯一数值出口           │ 外部联动              │ 只读投影
   ┌──────────▼──────────┐  ┌────────▼─────────┐  ┌─────────▼────────┐
   │ Gameplay/           │  │ Interop/         │  │ Presentation/    │
   │ ModifierPipeline    │  │ LlmClient/Protocol│ │ ViewModels +     │
   │ ModifierChannels    │  │ LlmEmperorService │ │ UiRouter         │
   │ （+Wisdoms? 无）     │  │ ZhuluInterop 门面 │ │                  │
   └──────────┬──────────┘  └────────┬─────────┘  └─────────┬────────┘
              │ 消费者：Adapters/NativeModifierPatches、   │
              │ CombatChannelPatches、StabilityChannelPatch│
   ┌──────────▼─────────────────────────────────────────────▼──────────┐
   │ Scripts/UI/（13 个原生窗口 + 基类 + 虚拟列表 + 样式/拖拽/贴图）      │
   │ Scripts/Assets/（ZhuluAssetLoader、ZhuluSpriteInjector）            │
   └───────────────────────────────────────────────────────────────────┘
```

### 1.3 模块依赖方向与分层边界

- **依赖方向**：`Core ← {Adapters, Domain, Gameplay, Persistence, Naming, Interop, UI}`；`Persistence ← Domain`（但 Domain 只通过 `ISnapshotSection<T>` 接口被 Persistence 发现，实际是「Domain 实现接口、SaveCore 单点注册」，见 `Scripts/Persistence/ZhuluSaveCore.cs:271-304`、`Scripts/Persistence/ZhuluSaveSchema.cs:25-39`）；`Adapters` 可以引用 Domain/Gameplay/Persistence；`Domain` 基本不引用 UI（`UI.ZhuluUIStyle.Hex` 的颜色常量与 `ZhuluWorldTip` 是少数例外，如 `Scripts/Domain/RegimeManager.cs:261`、`Scripts/Domain/StabilityManager.cs` 由 `ZhuluWorldTip` 触发）；`UI` 通过 `Presentation/ViewModels/*Vm.cs` 读取 Domain（如 `Scripts/Presentation/ViewModels/KingdomStateVm.cs:46-177`），不直接改 Domain 状态，写操作走 Domain 的公开 API（如 `PolicyManager.Instance.IssuePolicy`、`OfficeManager.Instance.AppointOfficer`）。
- **入口**：`Scripts/Main.cs:21` `public class Main : BasicMod<Main>`；`OnModLoad`（`Scripts/Main.cs:44-123`）按固定 6 步初始化：Context/Config → NML ModConfig + 分裂开关 → `ZhuluSaveCore.Initialize` → 本地化文本 → 注册 13 个窗口 → 贴图全量注入 + 神力栏 Tab → `ZhuluPatchRegistry.InstallAll` + `ZhuluCompatibilityReport.Run` → 特质/身份/战争类型/谋划/自动运行钩子注册 → `UiRouter` 事件订阅。每帧入口是 `Main.Update`（`Scripts/Main.cs:125-184`）。

### 1.4 全模块覆盖表（强制交付）

| 模块/目录 | 职责 | 关键文件（行数） | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `Scripts/Main.cs` | NML 生命周期、每帧调度、换君观察、国名同步 | `Main.cs`（270） | 全文 | `OnModLoad` 六步启动；`Update` 每帧跑年度队列 4ms 预算、每 3s 跑全局事务、年份回退检测 | 入口只做编排，子系统全走单例/补丁；年份回退=新世界的统一信号 |
| `Scripts/Core/` | 基础设施：配置、日志、补丁登记、确定性随机、基准、兼容报告 | `ZhuluBootstrap.cs`(437)、`ZhuluPatchRegistry.cs`(300)、`ZhuluConfig.cs`(210)、`ZhuluCompatibilityReport.cs`(235)、`ZhuluBenchmark.cs`(105)、`ZhuluContext.cs`(81)、`DeterministicRandom.cs`(67)、`ZhuluModConfig.cs`(56)、`ZhuluYearEvents.cs`(48)、`ZhuluGuard.cs`(44)、`ZhuluTrace.cs`(38)、`ZhuluTime.cs`(26) | 全部全文 | 补丁登记/隔离/屏蔽；手写逐行 JSON 配置；FNV 确定性骰；年度事件总线；限频日志；2MB 截断 trace | 补丁治理表 + 测试强制登记；配置回滚开关；确定性骰不污染全局随机 |
| `Scripts/Adapters/` | 与游戏本体的全部接触面（Harmony 补丁、存档钩子、只读适配器） | `WarfarePatches.cs`(975)、`ZhuluYearDriverPatch.cs`(452)、`UnitWindowPersonHistoryPatch.cs`(334)、`WorldBoxReadOnlyAdapter.cs`(327)、`NoHeirSuccessionPatch.cs`(303)、`NameplateTierPatch.cs`(303)、`KingdomWindowTabsPatch.cs`(270)、`NativeModifierPatches.cs`(250)、`ZhuluSavePatch.cs`(219)、`DegenerateCityGuardPatch.cs`(135)、`CityMakeOwnKingdomPatch.cs`(132)、`ClanWindowFamilyPatch.cs`(136)、`KingTraitPatch.cs`(75)、`CombatChannelPatches.cs`(70)、`KingSapientGatePatch.cs`(65)、`SplitEventsPatch.cs`(63)、`RoyalClanTraitPatch.cs`(47)、`FamilyInheritancePatches.cs`(41)、`TitleSuffixPatches.cs`(28) | 重点全文（Warfare 读约 1/3） | 属性式补丁 + 手写 `Mount`；`type` 强引用避免字符串解析失败；`Finalizer` 吞原生 NRE；`__state` 传跨 Prefix/Postfix 上下文 | 适配层隔离、逐项异常隔离、`Harmony.GetPatchInfo` 回查验证补丁真挂载 |
| `Scripts/Domain/` | 30+ 个玩法系统（详见 §4–§7） | 见 §1.5 清单（25,865 行） | 精读/分段 30+ 文件 | 各管理器均为单例（部分 `ISnapshotSection<T>`）；状态主要存内存字典或 `KingdomDataExt`(custom_data)，年度 Tick 推进 | 「把规则写成纯函数/管理器」便于单测；数值口径集中常量区 |
| `Scripts/Gameplay/` | 数值修正唯一出口 | `ModifierPipeline.cs`(219)、`ModifierChannels.cs`(53) | 全文 | `result=(base+ΣAdd)*ΠMult`；按 (通道,国家) 预聚合的写时复制快照 + 锁；软回滚 `Suspended` | 统一数值管道，避免散落乘算；通道名常量集中、死声明清理 |
| `Scripts/Persistence/` | 快照存档（v5 分区）、编解码、王国 custom_data 助手、UI 偏好 | `ZhuluSaveCore.cs`(446)、`ZhuluSnapshot.cs`(157)、`ZhuluSaveSchema.cs`(141)、`KingdomDataExt.cs`(123)、`ZhuluPreferences.cs`(78)、`ZhuluSnapshotCodec.cs`(62)、`ZhuluSnapshotV5.cs`(46) | 全部全文 | 原子写 `.tmp`+`File.Replace`；3 代备份；gzip 魔数自动识别；world_id 写 `MapStats.custom_data` 防串档；严格存档抛异常阻断 | Schema 注册表 + 依赖倒置 + 防串档 ID |
| `Scripts/Interop/` | 可选大模型史官 + 对外稳定的 `ZhuluInterop` 门面 | `LlmEmperorService.cs`(454)、`LlmProtocol.cs`(397)、`LlmPromptBuilder.cs`(281)、`LlmClient.cs`(270)、`ZhuluInterop.cs`(199)、`LlmConfigStore.cs`(192)、`LlmResponseValidator.cs`(129)、`LlmChronicleStore.cs`(115)、`LlmCommentStore.cs`(112) | 主要文件分段精读 | 三协议适配（OpenAI Chat/Anthropic Messages/Responses）；单工作线程串行队列 + 主线程 `Pump` 写库；401/403 熔断不重试；候选集约束 + 确定性文风；结果存快照 | 外部非确定性内容必须落档；后台线程只做 IO，状态只在主线程写 |
| `Scripts/Naming/` | 全局中文命名（人名/地名/国名/氏族/战争/文化/宗教/物品/书籍等） | `ZhuluChineseNameService*.cs`（11 个 partial，合计 3,500+ 行）、`ZhuluChineseNamePatches.cs`(443)、`ActorAccess.cs`(268)、`FamilyAccess.cs`(216)、`ZhuluChineseNameConfig.cs`(70)、`ActorGetNamePrefixPatch.cs`(57) | 主文件 + 补丁文件精读 | `getName` 的 Prefix 记录「调用前是否为空」+ Postfix 以 `Priority.First` 覆盖；玩家改名走 `set_name` setter 捕获；独立 `System.Random` 不消耗 Unity 全局随机；分片同步 | 命名系统与模拟随机源解耦；热路径 O(1) 字典与索引桶 |
| `Scripts/Presentation/` | 路由与只读 ViewModel | `KingdomStateVm.cs`(352)、`KingdomPoliciesVm.cs`(238)、`WorldOverviewVm.cs`(180)、`KingdomOfficesVm.cs`(173)、`CandidateBoardVm.cs`(101)、`UiRouter.cs`(64) | 精读 `UiRouter` 与 `KingdomStateVm` | 视图模型只读聚合 Domain 数据并生成解释文本（含公式说明） | 数值可解释性：每张卡片带「主因 + 详细公式」字段 |
| `Scripts/UI/` | 13 个窗口与 UI 基础设施 | 窗口 20 个 `.cs`（`WorldOverviewWindow` 系列 3,331 行、`ZhuluFactionWindow` 1,683、`ZhuluFamilyWindow` 1,504、`ZhuluWarsWindow` 1,382、`ZhuluMandateWindow` 系列 2,968、`ZhuluKejuWindow` 852、`ZhuluChronicleWindow` 775、`ZhuluLlmWindow` 628 等）；`ZhuluScrollWindowBase.cs`(280)、`ZhuluWidgets.cs`(364)、`ZhuluUIStyle.cs`(236)、`ZhuluVirtualList.cs`(120)、`ZhuluRawTooltip.cs`(74) | 基类/虚拟列表/路由/视图模型全文；窗口按抽样 | 统一滚动窗骨架；按可见区增删行的虚拟列表；`UiRouter` 路由；`ZhuluYearEvents` 订阅刷新 | 窗口骨架抽象掉 ~1300 行复制粘贴；虚拟列表使长寿档千年后 UI 可扩展 |
| `Scripts/Assets/` | 贴图加载与注入 | `ZhuluAssetLoader.cs`(73)、`ZhuluSpriteInjector.cs`(52) | 全文 | 直接读 PNG 构建 `Sprite`；`SpriteTextureLoader.addSprite` 注入并进程内去重 | 资源注入去重避免重复键异常 |
| `Configs/` | 运行期数据与开关 | `Policies.json`(312 行/31 项)、`ChineseNames.json`(1,917)、`EraNames.json`(623)、`Offices.json`(115)、`Traits.json`(84)、`FeatureFlags.json`(30)、`NamingExempt.json`(12)、`UiLayout.json`(9) | 全部通读/抽样 | 内置定义 + JSON 按 id 覆盖；严格的「JSON 失败回退内置」 | 数据热改通道但保留代码内基线，防「JSON 旧版静默阉割」 |
| `Locales/` | 窗口本地化 | `zh.json`(23) | 全文 | NML `LM` 字典 | 与代码内 `LM.AddToCurrentLocale` 并存（有重复维护风险） |
| `GameResources/` | 158 张古风 PNG | 14 子目录 | 只统计 | 以 `ui/zhulu/{子目录}/{文件名}` 为资源 key | 统一 key 约定便于全量注入 |
| `Tests/` | 零依赖单测运行器 | `TestRunner.cs`(111) + 22 个 `*Tests.cs` + `ilscan` | 精读 `TestRunner`、`DomainTests` 头部、`ModifierPipelineEquivalenceTests`、`PatchRegistryTests`、`SchemaV5Tests` | 控制台断言器，41 个 `RunSuite`；覆盖纯函数、快照往返、契约守护、并发缓存 | 契约测试（补丁登记完整性、外部反射契约、开关回滚契约） |
| `web/` | 单文件 JS 原型 | `worldbox-like.html`(610) | 抽样（标题/噪声/主循环/王朝函数） | 与 Mod 运行无关的独立 HTML 小游戏原型 | 仅作技术储备参考，不应被当作 Mod 功能 |

### 1.5 Domain 层子系统清单（粗体为通过快照持久化的核心系统）

**政体与合法性**：`KingdomCivilizationService`（东/游牧体制权威）、`ZhuluTierService`（东方五等爵）、`NomadicTierService`（游牧六级）、**`OrthodoxMandateManager`**（正统天命 2,951 行）、**`NomadicMandateManager`**（长生天眷 1,090 行）、`ZhuluLiZhiService`（礼治）、`RegimeManager`（中央权力五档）、`EraNameService`（年号池）、`ShiCandidateProvider`+`PosthumousNameGenerator`（谥号/庙号规则，见 `OrthodoxMandateManager.cs:2227-2933` 的 `PosthumousNameGenerator` 与 `PosthumousNameGenerator.ScoreReign` 等，测试引用名见 `Tests/DomainTests.cs:113-126`）、`EmperorTrackSampler`（在位轨迹）。

**统治机器**：**`OfficeManager`**（1,229 行，中央七席/地方三席/官阶/考课升迁）、**`KejuManager`**（1,103 行，三级科举/武举）、**`PolicyManager`**（1,798 行，国策定义与颁废/自动施政）、**`FactionManager`**（699 行，四固定党+自建党骨架）、**`FactionPoliticsManager`**（1,785 行，亲信度/事件/世仇/朝议/政变）、**`CorruptionManager`**（543 行，腐败与权势）、**`TreasuryManager`**（561 行，影子国库）、`IdentityClassifier`（370 行，身份/出身）、`OfficialRatingManager`（270 行，考课纯函数）、`CityLeaderService`（275 行，城主）。

**继承与家族**：**`SuccessionManager`**（763 行，继承人序列/禅让/摄政）、`NoHeirResolver`（169 行，无嗣三结局纯函数）、`DynastyObserver`（341 行，换君分类/改朝换代）、`RoyalRegistry`（246 行）、`KinshipTracker`（256 行）、**`FamilyRegistry`**（1,279 行，谱牒/家声/家风）、`ClanMemberCapEnforcer`（291 行，氏族成员上限）。

**战争与外交**：**`ZhuluWarService`**（1,878 行，厌战/战争分数/结算/赔款/全面战/夺天命战）、`WarGateway`（158 行，开战网关）、`WarScoreRules`（72 行，纯函数）、`WarfareManager`（266 行，自定义战争类型）、**`ClaimManager`**（776 行，宣称）、**`VassalManager`**（1,193 行，附庸/朝贡/独立/问罪）、`ZhuluDiplomacyService`（178 行，停战/互不侵犯/朝贡计算）、`ClaimRules`(199)、`VassalRules`(127)。

**叙事与历史**：**`ChronicleManager`**（354 行，王国史册/世界史册/归档/裁剪）、**`PersonHistoryManager`**（335 行，个人史册六分类）、`TraitManager`（1,129 行，自定义特质注册与年度赋予）、`RoyalClanTraitManager`（261 行）、`DynastyObserver`、`ZhuluWorldTip`（57 行）、`CityCrashWatchdog`（154 行，诊断）、`EmperorTrackSampler`。

**存储与杂项**：`KingdomExt`（366 行，国名/权力/国祚/有效城数）、`ZhuluRebelService`（34 行）、`MandateManager`（96 行，已降级为 UI 适配壳）、`ZhuluWarService` 内嵌 `ReparationsSection`、`WarfarePatches.WarfareSection`。

## 2. 核心模拟循环与时间调度

### 2.1 不拥有主循环：寄生在宿主年度行为上

逐鹿**没有自己的 tick 循环**，也不按帧推进模拟；它把「世界年」当作唯一时钟：
- 时间权威出口是 `ZhuluTime.CurrentYear`（`Scripts/Core/ZhuluTime.cs:10-25`），注释明确「权威年份 API：`Date.getCurrentYear()`（public static，0.51.2 反编译验证）；`MapBox.map_stats` 是 internal，`getCurWorldTime()/365f` 是错误换算，都不要用」。`try/catch` 失败回退 `1`。
- 跨年感知点：`Kingdom.updateAge` 的 Harmony Postfix（`Scripts/Adapters/ZhuluYearDriverPatch.cs:32-45` 用 `AccessTools.Method(typeof(Kingdom), "updateAge")` 手工挂载）。原版每个王国每年调用一次 `updateAge`，所以 Postfix 「每国每年触发一次」。
- **暂停即零开销**：游戏暂停时模拟不调用 `updateAge`，不会跨年，因此年度系统与 `ZhuluYearEvents` 全部不触发（`Scripts/Core/ZhuluYearEvents.cs:8` 注释自述）。但 `Main.Update` 仍每帧运行，只是队列为空。

### 2.2 两级分帧年度驱动

第一级「按国年度队列」（`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-29, 52-102`）：
- `_pending` 是 `Dictionary<long, Kingdom>`，键为王国 id，**而非 `Queue<Kingdom>`**。注释解释了原因：跨年时同一王国再次入队=同 key 覆盖（Coalesced 合并），保证「每年每国恰好结算一次」，修复 Queue 版跨年残留被新年重复入队导致的双重结算（`ZhuluYearDriverPatch.cs:20-22`）。
- Postfix 只做 O(1)：判空/判灭国后写 `_pending[__instance.id] = __instance` 与 `_pendingYear = year`（行 52-65）。
- 处理在 `Main.Update` 每帧调用 `ProcessPendingKingdoms(4f)`（`Scripts/Main.cs:130`）。它先把键拷贝到数组防遍历中修改（行 79-80），在 `Stopwatch` 计时预算 `maxMsPerFrame`（4ms，约 60fps 的 25% 帧预算）**或** `MaxKingdomsPerFrame = 8` 双停止（行 24、99-100）。处理不完的残留跨年继续补完——「每年每国必结算一次，不丢数据」（行 70-71）。
- 单国年度顺序 `ProcessKingdomYear`（行 106-149）：Treasury → Stability → Corruption → Trait → Kinship（归族规则 + 王室氏族兜底）→ RoyalRegistry → FamilyRegistry → Succession → WarExhaust（厌战）→（叛军在此 `return`）→ ZhuluTier → LocalEffects → Promotion → CityLeader → LiZhi → Reparations → Claim → Vassal → Identity → Faction → FactionPolitics → Keju。顺序有依赖意义：注释说明归族/档案在继承选人之前（行 115-127）；厌战必须在叛军 `return` 之前调用，因为旧顺序导致叛军厌战永远为 0、叛乱战争无法进入长期和谈（行 130-133）。
- 每个子系统用 `MeasureKingdom` 包裹（`ZhuluBenchmark.Measure` + 异常隔离，行 195-205），单个系统异常不截断同年后续。

第二级「全局年度 5 阶段」（`ZhuluYearDriverPatch.cs:26-29, 211-275`）：
- `Main.Update` 每 3 秒 tick 一次（`Scripts/Main.cs:137-139`）；`RunGlobalYearIfDue(currentYear)` 在年份变化时重置 `_globalPhase = 0` 并广播 `ZhuluYearEvents.RaiseYearChanged(year)`（行 213-219）。每次调用只执行一个阶段并 `_globalPhase++`，约 15 秒摊完跨年全局尖峰，`GLOBAL_PHASES = 5`。
- 阶段内容：0=`NewWorldFallback`（0.51.2 主菜单新世界不触发 `generateNewMap` 时补初始化，`year<=2` 且 `!WorldInitialized`）+ Benchmark 报告；1=正统天命 `OrthodoxMandateManager.TickAll` + 游牧 `NomadicMandateManager.TickAll`；2=`RegimeManager.TickPowerValues` + `OfficeManager.ProcessAutoSelectionAndAppointment`；3=`PolicyManager.TickAutoEnact` + 叛军转正重命名 `CheckRebelKingdomRename`；4=`PersonHistoryManager.OnGlobalYear`、`TraitManager.OnGlobalYear`、`RoyalClanTraitManager.SyncAllClans`、`ClanMemberCapEnforcer.EnforceAll`、`CityCrashWatchdog.OnYear`、`ModifierPipeline.PruneDeadPlans`、`ZhuluWarService.TickAllWars`、`TickTotalWarAI`、`ZhuluDiplomacyService.TickNonAggressionAI`。
- 每个全局系统由 `MeasureGlobal` 包裹异常隔离。

### 2.3 其余高频/即时钩子

- `Main.Update` 每帧：`LlmEmperorService.Instance.Pump()`（把后台线程结果写回主线程，行 132-134）；`ProcessPendingKingdoms(4f)`。
- 每 3 秒：年份回退检测（`currentYear < _lastSeenYear` → `ModifierPipeline.Resume()`、清空换君缓存、`OrthodoxMandateManager.ResetCache/RehydrateEraNames`、`ZhuluBenchmark.Reset`、`YearDriver.ResetYear`、`KingdomDataExt.InvalidateKingdomCache`）；年份变化时 `OfficeManager.RehydratePipelineAll` + `PolicyManager.RehydratePipelineAll`（幂等重建数值管道，行 161-166）；`ObserveKingChanges`（对每个活国比较 `k.king.getID()`，变更即调 `DynastyObserver.ObserveKingChange`、`OrthodoxMandateManager.OnKingChange`、`SuccessionManager.OnKingChange`、`FactionManager.EnsureKingInFaction`、`PersonHistoryManager.MarkDetailed/RecordEvent`、`IdentityClassifier.RefreshActor`，行 186-237）；`ZhuluChineseNameService.TickAuthority()`（名字权威重申与外部改名检测）；`Adapters.ZhuluYearDriverPatch.CheckRebelKingdomRename()`（叛军命名兜底）；`SyncKingdomStoredNames()`。
- 事件驱动而非轮询的钩子：`YuLuYearEvents` 供 UI 订阅（`ZhuluKejuWindow.OnEnable/OnDisable` 订阅/退订，见 `Scripts/UI/Windows/ZhuluKejuWindow.cs:55-60`；`ZhuluMandateWindow.cs:111-116`）；`Kingdom.setKing` 补丁即时清理特质（`Scripts/Adapters/KingTraitPatch.cs:17-73`）；`Facebook?` 无。所有随机概率事件很多使用 `DeterministicRandom.Roll01(seedA, year, salt)`（`Scripts/Core/DeterministicRandom.cs:16-28`），使读档不可重掷、回放一致、零共享状态；一部分 AI 决策仍用 `UnityEngine.Random`（如 `CityLeaderTick` 撤职 2%、`FactionPoliticsManager` 事件、`ZhuluDiplomacyService.TickNonAggressionAI`），作者显然按「关键结算确定性、风味随机走全局」分治 [归纳]。

### 2.4 关键调度常量

| 参数 | 值 | 锚点 | 语义 |
|---|---|---|---|
| 按国队列帧预算 | 4ms | `Scripts/Adapters/ZhuluYearDriverPatch.cs:73`（参数）、`Scripts/Main.cs:130` | 每帧最多处理时间 |
| 按国队列件数上限 | `MaxKingdomsPerFrame = 8` | `ZhuluYearDriverPatch.cs:24` | 双停止兜底 |
| 全局年度阶段数 | `GLOBAL_PHASES = 5` | `ZhuluYearDriverPatch.cs:27` | 每年 5 次 3s tick ≈ 15s |
| Main 低频检查周期 | 3.0s | `Scripts/Main.cs:138` | 全局事务节拍 |
| 天命值结算间隔 | `MandateTickInterval` 默认 10，范围 5–20 | `Scripts/Core/ZhuluConfig.cs:31,63-64`；`FeatureFlags.json` 实际 5 | 每年检测转移、每 N 年算值 |
| 天命易主预警阈值 | `MandateWarnThreshold = 30`（10–60） | `ZhuluConfig.cs:32,65-66` | UI 预警 |
| 意志/机制时钟 | `ZhuluTime.CurrentYear`（`Date.getCurrentYear`） | `Scripts/Core/ZhuluTime.cs:18` | 唯一权威年份源 |

### 2.5 端到端调用链（示例：跨年 → 按国结算 → 数值管道 → 原生消费）

1. 游戏世界推进年份，原版 `KingdomManager.updateCivKingdoms` → `Kingdom.updateAge(Kingdom)`（`Scripts/Adapters/ZhuluYearDriverPatch.cs:34-38` 挂 Postfix）。
2. `KingdomYearPostfix(Kingdom __instance)`：跳过 `isRekt()`，`_pendingYear = year; _pending[id] = k`（行 52-65）。
3. 下一帧 `Main.Update` → `ZhuluYearDriverPatch.ProcessPendingKingdoms(4f)`（`Scripts/Main.cs:130` → `ZhuluYearDriverPatch.cs:73-102`）→ `ProcessKingdomYear(k, year)`（行 106-149）。
4. 例如 `TreasuryManager.Instance.OnKingdomYear(k, year)`（行 110）更新 `KingdomDataExt` 的 `tre/tre_in/tre_sal/...`；`StabilityManager`（行 111）用惯性更新 `stability` 并向 `ModifierPipeline.Instance.RegisterPlan` 写入 `stability_{kId}` 税收乘算与 `stability_loyalty_{kId}` 忠诚加算计划（`Scripts/Domain/StabilityManager.cs:169-195`）。
5. `Main.Update` 每 3 秒调 `RunGlobalYearIfDue`（`Scripts/Main.cs:169`）；阶段 2 调 `OfficeManager.ProcessAutoSelectionAndAppointment(year)`（`ZhuluYearDriverPatch.cs:245`），选拔官员后 `IssuePolicy`/`RegisterPolicyPlan` 写入更多 `ModifierPlan`（`Scripts/Domain/PolicyManager.cs:1065-1085`）。
6. 原版模拟或 UI 读取数值时，`NativeModifierPatches` 中的补丁在 `LoyaltyCalculator.calculate`、`Kingdom.getTaxRateLocal`、`City.getMaxWarriors`、`City.getPopulationMaximum`、`BaseSimObject.getMaxHealth`、`DiplomacyManager.getOpinion`、`Kingdom.getMaxCities` 的 Postfix 中调 `ModifierPipeline.Instance.EvaluateChannelMultiplier(channel, kingdomId, base)`（`Scripts/Adapters/NativeModifierPatches.cs:37-249`），`Actor.updateStats` 的 Postfix 调四通道（`Scripts/Adapters/CombatChannelPatches.cs:26-52`），结果改写 `__result` 或 `BaseStats` 字典。
7. 结算产生史册/个人史册/派系事件，并通过 `ZhuluYearEvents` 通知已订阅的窗口刷新；玩家存档时 `SaveManager.saveWorldToDirectory` Prefix → `ZhuluSaveCore.Instance.Save(pFolder)`（`Scripts/Adapters/ZhuluSavePatch.cs:102-121` → `Scripts/Persistence/ZhuluSaveCore.cs:55-86`）收集 23 个分区并原子写入。

## 3. 世界生成与环境模拟

**结论：逐鹿 Mod 本身不生成也不模拟地形/环境/元胞自动机，这部分全部由 WorldBox 原生引擎承担；Mod 的「世界层」工作只有世界生命周期（新世界/读档/世界就绪）、世界标识、以及一个名为「大一统」的全局比率判定。** 这是调研对象的重要特征，因此本章按「Mod 实际触及的世界层机制」来写，而非硬套模板。

### 3.1 世界生命周期挂钩

`Scripts/Adapters/ZhuluSavePatch.cs:32-93` 用 `AccessTools.Method` 手写四个钩子（注释说明「必须用 Mount() 手动挂载（attribute 方式对 internal 方法匹配失败会静默跳过）」）：
- 保存：`SaveManager.saveWorldToDirectory(string, bool, bool)` Prefix → `SaveWorld_Prefix`（行 38-44、102-121）。
- 读档：`SaveManager.loadWorld`（internal，先按 `(string,bool)` 找，找不到用 `AccessTools.Method(type, "loadWorld")` 兜底，行 51-62）Postfix → `LoadWorld_Postfix`（行 126-143）。
- 新世界：`MapBox.generateNewMap()` Postfix → `NewMap_Postfix`（行 69-74、163-178）。
- 世界就绪：`MapBox.finishMakingWorld()` Postfix → `FinishMakingWorld_Postfix`（行 82-87、146-158）。

关键时序教训写在注释里：`loadWorld` 触发时 `World.world` 仍是**旧世界**（`.runtime/save_hook_probe.log` 实测，行 20-28），所以读档后的国名同步被推迟到 `finishMakingWorld`；`finishMakingWorld` 在游戏启动时也会触发（kingdoms=0），故用 `_pendingNameSync` 标记区分（行 29、148）。

### 3.2 0.51.2 的「新世界」兼容兜底

两处代码指出：主菜单「新世界」在某些情况下不触发 `MapBox.generateNewMap`（`Scripts/Adapters/ZhuluYearDriverPatch.cs:225-235`；`Scripts/Persistence/ZhuluSaveCore.cs:211-221`）。于是：
- 全局阶段 0 兜底：`!ZhuluSaveCore.Instance.WorldInitialized && year <= 2` 时直接 `NewWorld()`（`ZhuluYearDriverPatch.cs:228-235`）。
- 读档时若快照存在但 `snap.WorldId` 为空（该世界从未初始化），判定初始化漏跑 → 调 `NewWorld()` 并为现存王国建 4 党空壳（`ZhuluSaveCore.cs:214-221`）。

### 3.3 世界标识（防串档根）

- 新世界生成 `WorldId = Guid.NewGuid().ToString("N")`，同时写入快照与宿主地图的 `MapStats.custom_data.custom_data_string["zlr_world_id"]`（`Scripts/Persistence/ZhuluSaveCore.cs:245-263, 419-444`）。
- `MapStats` 类型与 `World.world.map_stats` 为 internal，Mod 用 `AccessTools.Field(typeof(MapBox), "map_stats")` 反射读取，再通过 `ms.custom_data` 公开索引器读写（`ZhuluSaveCore.cs:407-417`；注释「`CustomDataContainer.dict` 是 internal，必须走公开的索引器与 TryGetValue」，`Scripts/Persistence/KingdomDataExt.cs:7-9`）。
- 读档校验：若宿主世界存有 `zlr_world_id` 且与快照 `WorldId` 不一致 → 拒绝恢复并 `ResetAllSystems()`（`ZhuluSaveCore.cs:200-209`）。
- 世界级随机默认：其他智慧种族的默认体制由 `WorldId + "|" + speciesId + "|zlr_civilization"` 的 FNV 类稳定哈希奇偶决定（`Scripts/Domain/KingdomCivilizationService.cs:38-49`），人类固定东方、兽人固定游牧（行 41-42）；玩家可在「种族体制」窗口修改其他种族的未来默认（行 52-58）。

### 3.4 大一统判定

`OrthodoxMandateManager.CalcUnityRatio(Kingdom holder)`（`Scripts/Domain/OrthodoxMandateManager.cs:167-191`）遍历全部存活王国统计城/人口总量，把持有国与其附庸（`VassalManager.GetSuzerain(k)==holder`）计入己方；`IsUnifiedRatio` 判定城市比或人口比任一 ≥ `UNIFIED_RATIO = 0.90f`（行 155-161）。`CheckUnityStatus` 每年检查一次，达成后对在位皇帝记录 `Unified = 1`（终身保留）并写世界史册与 `WorldTip`（行 194-222）。这是 Mod 唯一自定义的「世界宏观地理」判定。

### 3.5 环境模拟的边界（与原版的关系）

- 原版地形/生物群系/水文/气候/生态不在 Mod 里；`DegenerateCityGuardPatch` 只对原版退化城市触发的 NRE 做 `Finalizer` 兜底（`Scripts/Adapters/DegenerateCityGuardPatch.cs:17-115`），原因是 NRE 会炸断 `CityManager.update` 城市队列，导致后续城市单位静止饿死（注释自述人口 3000→300 [自述]，行 9-14）。
- `web/worldbox-like.html` 里有独立的 2D 网格地形生成（`hash2`/`smooth`/`vnoise`/`fbm`/`genWorld`，行 145-187）与 `simTick`（行 279 起），但它是一个 610 行的单文件 JS 原型，不被 C# 工程引用、也不在 `mod.json` 描述中，**与 Mod 运行时无关**。**[归纳] 它可能是作者练手或早期 demo 的遗留物**，对自研项目的地形实现有参考价值（fbm 三层叠加 0.6/0.3/0.1，行 153）但不属于本项目主体架构。
