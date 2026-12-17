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
   │ （无其他子目录）      │  │ ZhuluInterop 门面 │ │                  │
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
- 事件驱动而非轮询的钩子：`ZhuluYearEvents` 供 UI 订阅（`ZhuluKejuWindow.OnEnable/OnDisable` 订阅/退订，见 `Scripts/UI/Windows/ZhuluKejuWindow.cs:55-60`；`ZhuluMandateWindow.cs:111-116`）；`Kingdom.setKing` 补丁即时清理特质（`Scripts/Adapters/KingTraitPatch.cs:17-73`）。所有随机概率事件很多使用 `DeterministicRandom.Roll01(seedA, year, salt)`（`Scripts/Core/DeterministicRandom.cs:16-28`），使读档不可重掷、回放一致、零共享状态；一部分 AI 决策仍用 `UnityEngine.Random`（如 `CityLeaderTick` 撤职 2%、`FactionPoliticsManager` 事件、`ZhuluDiplomacyService.TickNonAggressionAI`），作者显然按「关键结算确定性、风味随机走全局」分治 [归纳]。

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
## 4. 实体、AI 与任务系统

### 4.1 实体表示：宿主对象 + 侧面表 + 特质载体

逐鹿**不新建游戏实体**，所有「实体」都是 WorldBox 的 `Actor`（人物）、`Kingdom`（国家）、`City`（城市）、`War`、`Clan`、`Army`、`Culture`/`Religion`/`Language` 等；Mod 的领域数据按三种方式挂载：

1. **宿主原生扩展容器**：`Kingdom.data.custom_data_string/long/float`，统一由 `KingdomDataExt` 加 `zlr_` 前缀读写（`Scripts/Persistence/KingdomDataExt.cs:10-57`）。这是很多数值的落点：`power`、`basename`、`cn_base_name`、`manual_name`、`tre/tre_in/...`、`stability`、`war_exhaustion`、`li_zhi_points`、`reign_start`、`heir_id`、`regency`、`claim`、`suzerain/vassals`、`chronicle`、`era_name`、`mandate_value`、`has_mandate` 等。注释坦言自定义数据曾是主要权威源，后来因「其读档时序不可靠——曾致天命消失/串档」而降级（`Scripts/Persistence/ZhuluSnapshot.cs:13-16`）；如今快照 v5 是权威源，`custom_data` 仍承担运行期读写与少量标记（如 `zlr_rebel_named`、`zlr_noheir_year`）。
2. **Mod 单例内存字典 + 快照分区**：各管理器用 `Dictionary<string, ...>`（键=王国 ID）或 `Dictionary<long, ...>`（键=Actor ID）持有复杂状态；保存时实现 `ISnapshotSection<TState>` 由 `ZhuluSaveSchema` 收集。例：`FactionPoliticsManager._states`（`Scripts/Domain/FactionPoliticsManager.cs:82`）、`KejuManager._settings/_talentPool/_captainMarks/_cityCool`（`KejuManager.cs:61-64`）、`PersonHistoryManager._records`（`PersonHistoryManager.cs:51`）。
3. **原生特质作为状态与显示载体**：爵位（`zlr_tier_gong/hou/bo/zi/nan/tianzi`、游牧 `zlr_nomad_tier_*`）、功名（`zlr_xiucai/juren/jinshi/zhuangyuan` 与武举/游牧对应项）、官职（`zlr_office_*` / `zlr_nomad_office_*`）、身份/风评（仁君、贤相、暴君、昏君、明君、守成之主、太子、世子、城主、亡国之君、复国之君、前朝宗室）全部注册到游戏原生 `ActorTrait` 系统（`Scripts/Domain/TraitManager.cs:26-190, 302-330`）。作者利用原版「`traits_to_remove` 互斥链」让新爵位 `addTrait` 自动移除旧爵位（`Scripts/Domain/ZhuluTierService.cs:254-256` 注释），并用 `TraitManager.ClearReignOnlyTraits` 清理离位君主的王权特质（`TraitManager.cs:613-660`；`Scripts/Adapters/KingTraitPatch.cs:35-38`）。
4. **不新建人物/城市**：人口、兵员、城市增长、AI 行为全部沿用原版模拟；Mod 只通过补丁拦截/修正原版行为（`KingSapientGatePatch` 防止船当国王，`Scripts/Adapters/KingSapientGatePatch.cs:13-63`；`SplitEventsPatch` 关闭原版分裂谋划，`SplitEventsPatch.cs:13-61`；`WarfarePatches` 禁用原版联盟与原版战争谋划，`WarfarePatches.cs:79-105, 164-226`）。

### 4.2 人物属性与考课评分（人物层 AI 的「能力输入」）

`WorldBoxReadOnlyAdapter`（`Scripts/Adapters/WorldBoxReadOnlyAdapter.cs`）是 Mod 对原生世界事实的只读入口，`CaptureWorldSnapshot`/`CaptureKingdomSnapshot`/`CaptureKingdomCitizens` 构造 `ActorFactSnapshot`（`ActorId/Name/IsAlive/Age/Level/Military/Stewardship/Diplomacy/Intelligence/Renown`，行 17-30）。四维读法：`GetActorStat` 用**基础值×0.5 + 最终值×0.5** 的混合（行 124-144）。注释给出理由：纯最终值（原版 stats 合并含遗传/亚种随机）跨地图波动 2.5 倍导致官评通胀；基础值跨图稳定（存档实测 mean 2.2）。`OfficialRatingManager.GetBaseStat` 通过缓存的 `FieldInfo`（`Actor.data`）+ `ActorData` 的 `Item[string]` 索引器读基础四维（`Scripts/Domain/OfficialRatingManager.cs:41-75`），注释称原反射每年 4.8 万次调用构成 GC 尖峰，缓存后快 1–2 个数量级 [自述]。

考课纯函数 `OfficialRatingManager.CalcOfficialScore(intel, stew, war, dip, level, officeIdx, age)`（`OfficialRatingManager.cs:163-232`）：
- 按官职权重表加权（吏部 `0.2/0.8/0.6/0.1`、户部 `0.1/0.6/0.9/0.1`、礼部 `0.9/0.5/0.2/0.1`、兵部 `0.1/0.5/0.3/0.9`、刑部 `0.2/0.7/0.7/0.1`、工部 `0.1/0.3/0.9/0.5`、丞相 `0.3/0.7/0.7/0.1`、太子 `0.6/0.4/0.7/0.3`，行 167-185）。
- 分段线性映射 `16→46.4 / 30→63.2 / 45→82 / 60→97`（行 199-218），年龄修正 `<40 ×1.0 / 40–59 ×0.98 / 60+ ×0.92`（行 223-227）。
- 评级与系数：`GetGradeFactor`（S≥85→1.35、A≥70→1.2、B≥50→1.0、C≥35→0.8、D→0.5，行 261-268）；`GetExecutionFactor`（1.3/1.15/1.0/0.8/0.5，行 248-255）；六档文案 `GetGradeText`（行 234-242）。
- 战功访问：`GetActorKills`（反射 `ActorData.kills` 属性）与 `GetActorDamage`（反射 `Actor.stats` 字段 + `BaseStats.get("damage")`，行 77-128）；`GetWarMeritBonus` = min(25, kills/8) + min(10, round(dmg/5))（行 131-136）。

注释里保留了大量「标定迭代」的来龙去脉：v3 去年龄/等级、v6 按大图实测分布（国民 base 均值≈16→35、P90≈30→55、P99≈45→75、max≈60→90）重标定，目标是「B+ 以上 ≈6%、A≈0.2%」（行 27-38、187-197）。这是「数值设计可复现调参」的范例。

### 4.3 无嗣继承：纯函数判定 + 补丁接入原版立王汇聚点

`NoHeirResolver`（`Scripts/Domain/NoHeirResolver.cs:61-167`）是完全无状态、不读世界的纯函数：
- 输入 `NoHeirInput`：`CentralPower`（`KingdomExt.GetPowerValue`）、`TopOfficialPower`/`TopOfficialCorruption`（`CorruptionManager` 权势最高官）、`Mandate`、`Stability`、`CityCount`、`IsMandateHolder`、`HasTopOfficial`（行 17-35）。
- 公式：`weakCenter = clamp100(50 - CentralPower)`、`lowStability = clamp100(60 - Stability)`、`mandateGap = clamp100(40 - Mandate)`；`usurp = 0.40*TopOfficialPower + 0.20*TopOfficialCorruption + 0.25*weakCenter + 0.15*lowStability`；`collapse = 0.30*weakCenter + 0.25*lowStability + 0.20*mandateGap + 0.25*clamp100(CityCount*5)`（行 64-112）。天命/天眷持有国在 `Mandate>50` 时按 `0.35/0.50 * (Mandate-50)` 扣减篡位/分裂分（行 74-76、114-123）。
- 判定：无人可篡时看分裂阈值 40；否则若 `usurp >= 50 && TopOfficialPower >= 55 && CentralPower < 45 && usurp > collapse` → 篡位；若 `collapse >= 40 && collapse > usurp` → 分裂；否则远亲继承（行 82-85、130-166）。返回 `NoHeirDecision{Outcome, UsurpScore, CollapseScore, Reason}`，理由可直接写史册/日志（行 38-44）。

接入点 `NoHeirSuccessionPatch`（`Scripts/Adapters/NoHeirSuccessionPatch.cs:29-155`）的注释记录了探针实证的原版调用链：`KingdomManager.updateCivKingdoms → Kingdom.updateCiv → AiSystem.run → KingdomBehCheckKing.execute`，`execute` 第 28 行 `clearKingData()`、第 42 行 `setKing(...)`（行 12-19）。实现：
- 反射挂 `ai.behaviours.KingdomBehCheckKing.execute` Prefix + `Kingdom.clearKingData` Postfix（行 44-67）。
- **Prefix 永远 `return true`**（行 101-106）：远亲→不介入；篡位→自己 `setKing(权臣)`，原版随后检测到已有君自然早退；分裂→不阻断选王（避免永久无君），改为 `StabilityManager.AddExternalBonus(kId, -15f)` + 史册 + `ZhuluWorldTip.Show`（行 137-154）。注释明确：「即使判定有误，最坏结果也只是多一次换君/多扣稳定度，不会卡死继位」（行 98-99）。
- 同一年只判定一次（`KingdomDataExt.GetLong(k, "zlr_noheir_year") == year`，行 125-126），因为 `execute` 每帧都会跑。
- 挂载后**回查 Harmony 补丁表**（`Harmony.GetPatchInfo(execute)` 的 `Prefixes` 中找 `owner == harmony.Id`，行 68-79），不通过则报错——这是对「补丁静默失败」教训的工程化补救。
- 判定写入 `.runtime/no_heir.log`（≤128KB，行 31-35）。

另一条人物层 AI 决策链是**继承人选顺序**，见 `SuccessionManager.SelectHeir`（`Scripts/Domain/SuccessionManager.cs:100-276`）：子（长幼序，≥12 岁优先）→ 孙 → 全球反查漏网子嗣（须仍属本国且非他国国王）→ 兄弟（兄终弟及）→ 侄 → 同族评分最高（排除尊长：候选的子女含今上则排除，且年龄不得大于今上 +2）→ 全国评分最高 → 放宽「曾任君主/高龄」限制的兜底同族/全国。每一步失败继续下一级，并写日志说明命中路径（行 147、161、183、215、238、248、258、267、272）。同文件 `EnsureRoyalFertility`（行 49-62）每年为国王移除 `infertile`、补 `fertile`，注释说明用户实测「国王常无子嗣→绝嗣改朝频繁」的托底理由。

### 4.4 官僚任命与考绩：年度扫描式「任务分配」

逐鹿没有通用任务队列/工作队列，人物行为是**每年一次的集中撮合**：
- `OfficeManager.ProcessAutoSelectionAndAppointment(currentYear)`（`Scripts/Domain/OfficeManager.cs:728-947`）：每年一次（`_lastScanYear` 去重）。对每个活国：先 `CaptureKingdomCitizens(kingdomId)` 取得全体国民；对每个应设中央官席：若现官已死→`DismissOfficer("薨")`，任期 ≥25 且保护期已过→`DismissOfficer("致仕")`（行 787-792；`PlayerProtectionYears = 3`，行 40）；空缺时在未兼任的非国王公民中用 `CalcOfficialScore(..., officeIdx)` 取最高分，叠加门第提名修正（家族声望 ≥80 +2、≥60 +1、<20 -2，行 812-823；`BuildPedigreeMap` 每国每年一次构建），`AppointOfficer` 写入 `custom_data` 并生成任命史册。地方官（按爵位设 `刺史×4 / 郡守×3 / 郡守×2 / 县丞×1`，`GetLocalSeats` 行 73-94）另用「管理+智力 + 功名加成（状元+20/进士+15/举人+10/秀才+5）」选人（行 902-912），并给记录写 `JurisdictionCities`（除首都外全部城市，行 919-932）。
- `OfficeManager.RegisterLocalEffects`：每个在任地方官向 `ModifierPipeline` 注册全国税收 +1%、城市忠诚 +1（源 ID 固定，重复注册幂等，行 957-996）。
- `OfficeManager.TickPerformanceAndPromotion`（行 1003-1180）：地方官每年 +2 政绩、中央官 +1；腐败 ≥60 减 3、≥40 减 1；武官/军事席按击杀差 `÷8` 封顶 5 + 占城 `×2` 封顶 10 加功（行 1031-1065）；随后升迁/罢黜（注释行 999-1001：「升迁：政绩≥60 且任期≥5 年；罢黜：政绩<20 持续 3 年；升迁链：县丞→郡守→刺史→尚书→丞相」，行 1010-1011 又记录一处根因：`GetRecordsPublic` 返回解析副本，旧实现从不保存导致政绩恒 40、升迁体系整体失效）。
- 科举 `KejuManager.RunLevelKeju`（`Scripts/Domain/KejuManager.cs:540-...`）：按三级筛选候选（级 1 无功名、级 2 有秀才/武秀才、级 3 有举人/武举人；排除未成年、国王、储君、城主；行 548-572），`ScoreLevel` 文/武分科；录取名额 = `s.Count`（默认 4，2–6）+ 吏部 `CivilExamEfficiency` 通道加成（行 582-588）；`fairMode = power >= 60`（皇权强则只看评分，否则世家加成，行 544-545）；武举首名经反射 `Army.setCaptain` 实授队长，失败降级为「虚衔」，并每年统一检查 45 年队长任期（行 267-435）。
- **政治事件任务**：`FactionPoliticsManager.TryEvents`（`FactionPoliticsManager.cs:357-470` 调用链）按冷却与条件触发构陷/拉拢/倾轧/清洗/政变，以及八种东西方风味事件（清流议政/外戚干政/门生故吏/宦官近幸；库里尔台夺嫡/萨满谶言/部落叛离/汗位争立，行 1301-1429）。`ShouldTriggerCoup` 是纯布尔（行 131-143）：党魁权势 ≥65、皇权党占全体党势 <25%、在位 ≥10 年、距上次政变 ≥20 年、30% 概率。

### 4.5 数据表：人物/官僚核心记录

**`OfficeAppointmentRecord`**（`Scripts/Domain/OfficeManager.cs:10-29`，按王国 ID 以 `zlr_offices` 串/快照保存，容器 `List<OfficeAppointmentRecord>` 序列化为 `OfficesBlobState`）：

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `KingdomId` | string | 所属王国 ID | 匹配铁律：一律用王国 ID 精确键，禁止按名字模糊搜（类注释行 33） |
| `OfficeId` | string | 官席 ID（`prime_minister/personnel/revenue/rites/military/justice/works/local_xiancheng/local_junshou/local_cishi`） | 永不变更保证存档兼容 |
| `PersonId` | string | 担任者 Actor ID 的十进制字符串 | 解析为 `long` 再 `World.world.units.get` |
| `PersonName` | string | 姓名快照（显示用，防死亡后查不到） | 冗余字段 |
| `AppointmentYear` | int | 任命年 | 任期计算 `currentYear - AppointmentYear` |
| `ProtectionUntilYear` | int | 玩家任命保护期截止年（含） | AI 在该年前不可替换（默认 `AppointmentYear + 3`） |
| `IsPlayerIntervention` | bool | 是否玩家干预 | 默认 `true` |
| `BuffDescription` | string | 效果描述 | 展示 |
| `OfficeType` | string | `central` / `local` | 旧快照缺失默认 central（行 22-24） |
| `PerformanceScore` | int | 政绩 0–100 | 年度累积，升迁/罢黜依据 |
| `JurisdictionCities` | string | 辖城 ID 逗号串 | 地方官辖区（当前全国税率/忠诚为王国级聚合，辖区精确效果留待后续，见 `RegisterLocalEffects` 注释行 953-955） |

## 5. 宏观系统

本章按「合法性—统治机器—财政—冲突—叙事」梳理每个宏观系统的规则、参数与更新频率。除特别说明外，所有系统均为**年度**推进（由 `ProcessKingdomYear` 或全局 5 阶段调用），部分系统有自定义周期（如天命值每 N 年、科举轮次）。

### 5.1 体制与爵位

- **双体制权威 `KingdomCivilizationService`**（`Scripts/Domain/KingdomCivilizationService.cs`）：`CivilizationType{Eastern=0, Nomadic=1}`。人类国固定东方、兽人国固定游牧（行 41-42）；其他智慧种族默认由 `StableHash(WorldId|species|zlr_civilization) & 1` 决定（行 45-48），可被玩家改写仅影响未来新建国家（行 52-58）。国家体制首次判定后锁定（`LockNewKingdom`，行 146-158）；`Get()` 中若缓存与「主体种族固定绑定」矛盾会即时自愈（行 66-84）；固定绑定只在主体种占样本 ≥60% 且样本 ≥4 时生效，避免 50:50 混编国随战死来回翻转导致体制振荡与两国国名互换（行 98-128，阶段 3H-22c 迟滞修复）。普通继承不改体制，只有 `RebindByRuler`（叛乱成功转正、明确篡位入口）按**国民主体种族多数决**重绑（行 160-177）。
- **东方五等爵 `ZhuluTierService`**（`Scripts/Domain/ZhuluTierService.cs`）：国力点 `GetPowerPoints = cities*6 + pop/40`（行 44-50）；阈值公 55 / 侯 35 / 伯 20 / 子 10 / 邑 0（行 58-65）。年度 `EnsureTierTrait(k, year)`（行 180-276）：天命国直接授 `TIER_TIANZI`；升等须达标持续 10 年（`tier_since` 记录首次达标年，行 220-232）；降等须跌破当前档阈值 ×60%（例如公 55×0.6=33）才降（行 235-239）；变化时 `addTrait` 互斥替换 + `ZhuluWorldTip`（邑国不弹世界窗）+ 史册 `TierChange` + 个人史册 + 稳定度（升 +3 / 降 -5，行 254-268）。称号：公→大公、侯→侯、伯→伯君、子→子君、邑→邑君，天子→皇帝（行 93-104）。旧档清理带 `trait_` 前缀的孤儿特质（行 247-252）。
- **游牧六级 `NomadicTierService`**（`Scripts/Domain/NomadicTierService.cs`）：部族→大部(10)→部盟(20)→汗国(35)→大汗庭(55)→王庭（天眷）。数值阈值、10 年确认、60% 降级缓冲与东方完全同构（行 7, 21-28, 104-157）；称号：首领/大首领/盟主/可汗/大汗/天可汗（行 43-54）。

### 5.2 正统天命（东方）与长生天眷（游牧）

**`OrthodoxMandateManager`**（2,951 行，`Scripts/Domain/OrthodoxMandateManager.cs`）是最大、最复杂的单文件：
- 状态：天命标记 `has_mandate`、天命值 `mandate_value`（0–100）、`below6_since`、年号/皇帝/朝代名、保护期 `zlr_mandate_protect_until`、趋势 `mandate_trend0..2`、`mandate_detail`（人间感应明细，UI 可解释，行 19-30、339-340）；内存 `_history: List<DynastyRecord>`，每朝 `Emperors: List<EmperorRecord>`（行 35-36、1030-1033）。`GetMandateHolderId()` **实时扫描**不缓存（行 42-43 注释：缓存可能在世界加载早期被初始化为 null 永久失效）。扫描实现 `ScanMandateHolderId` 未直接读，但由 `CloseAnyOtherMandateHolder` 等用法可知是遍历王国读 `has_mandate` [归纳]。
- `TickAll(year)`（行 116-150）：每年 `CheckTransferConditions` + `CheckUnityStatus`；每 `MandateTickInterval`（默认 10、配置实测 5）年 `CalcMandateValue`；每年 `ApplyMandateEffects`、`SampleActiveEmperors`（轨迹采样）、`TryDigestChronicle`（断代史）。
- **转移/失效**（`CheckTransferConditions` 行 379-473）：① 天命国灭亡 → `TransferMandate(null)`；② 连续 `BELOW6_YEARS_LIMIT = 50` 年城数 <6 → 衰微失命（保护期内重置计数，行 403-433）；③ 空悬时找合格候选（`FindBestCandidate` 行 817-850：东方体制、非附庸、非叛军、**国力点 ≥40**、国祚 ≥15、**净礼治 ≥8**，按国力点排序）；若历史从未有天命且无 6 城国，则走开局受命 `FindInitialMandateCandidate`（有效城 ≥3 或人口 ≥300，且仍须国祚 ≥15、净礼治 ≥8，取人口最多者，行 870-893）；自愈关闭残留 active 朝代（行 436-443）。
- **天命值公式**（`CalcMandateValue` 行 226-346）：`target = 40 + min(20, cityCount*2)`；国祚修正（受命起累计：<30 年 +0.2/年累计 +6；30–80 +0.3/年累计至 +21；80–150 +0.1/年累计至 +28；150–240 持平 +28；240–320 −0.1/年累计回落至 +18；320 后终止，行 250-264）；稳定 >70 +10 / <30 −10；权力 >70 +3 / <30 −3；交战 −5；连亏 ≥3 年 −5；净礼治 <0 −2；党争烈度 ≥0.7 −2；人口年增长 ≥2% +2 / 负增长 −2（行 266-327）。**惯性**：`val = old*0.90 + target*0.10`（行 330）；保护期内下限 50（行 333-335）；新受命起始值 60（行 589）。
- 档位与效果：`GetMandateGrade` 六档（≥90 隆盛、≥70 昌隆、≥50 安定、≥30 式微、≥10 将倾、<10 欲坠，行 82-91）；`GetStabilityBonus` +15/+10/+5/−5/−10/−20（行 104-112）；`ApplyMandateEffects` 向管道写入忠诚档位：100→+100、95→+70、90→+60、85→+50、80→+40、75→+30、65→+20、55→+10、45→0、35→−10、25→−20、15→−30、其余 −40（行 757-807）；`val<10` 时 5% 概率世界播报。
- **朝代与皇帝史**：`GrantMandate` 生成朝代名（国名首字在经典朝代字池则用，否则按国名 FNV 稳定映射到 38 个经典字，避免消耗 Unity 全局随机；`ExtractDynastyName` 行 907-945）、同字朝代加方位前缀（东/西/后/前/蜀/南/北…，`DisambiguateDynastyName` 行 955-992）、年号从 `EraNames.json` 池不重复抽取（`Scripts/Domain/EraNameService.cs:62-76`）、皇帝记录 `EmperorRecord` 含即位/退位时的城/库/附庸/天命/稳定/人口快照，行 566-579；篡位改朝 `HandleUsurpation` 以篡位者姓氏开新朝并关闭旧朝（行 655-696）；换帝 `OnKingChange` 改元并 `RecordNewEmperor`（行 725-753）；`EnsureHistoryLoaded`、`ParseHistoryString` 对旧版竖线串做字段兼容（行 2081-2149）；`HealResidualActive` 清理幽灵记录/残留 active/空悬封口/期号自愈（行 2006-2078）。**谥法/庙号**：`PosthumousNameGenerator`（同文件 2227-2933）按 `EmperorRecord` 的功过（Deeds 位、城/库/人口/天命/稳定差、大一统、禅让、篡位、暴君/昏君/仁君特质等）生成谥字/庙号与史评；`ShiCandidateProvider`（`Scripts/Domain/ShiCandidateProvider.cs:77-150`）给出「核心档/扩展档」谥字池（恶/悯/平/美四类）与庙号池（太祖/高祖/世祖/圣祖/成祖 + 太宗…武宗 25 个），并按 `EmperorFacts` 分类（恶＞悯＞平＞美，先升后降由美降平）。`EmperorTrackSampler`（`Scripts/Domain/EmperorTrackSampler.cs:43-166`）按配置间隔（默认 3 年）采样 {城, 人口, 国库, 天命, 稳定, 附庸, 世界排名} 轨迹，`Shape` 识别 Rising/Falling/RiseThenFall/Flat（峰值在中段且末年 ≤ 峰值×0.7 为先升后降），并可在给 LLM 时抽稀到 8 点（保留首尾+峰值）。
- 注释中记录了两个「长线 bug」：`ResetRuntime` 必须重置 `_lastMandateCalcYear/_lastTransferCheckYear`，否则读更早年份的档后 `year - _lastMandateCalcYear` 恒负，天命结算永不触发（`OrthodoxMandateManager.cs:1982-1985`）；`GrantMandate` 若已有 active 朝代则复用记录而非新建，否则「点进存档现任变第一任」（行 538-583）。

**`NomadicMandateManager`**（`Scripts/Domain/NomadicMandateManager.cs`）是东方天命的镜像轨道：「初始值、结算公式、等级效果、8 年保护、连续 50 年不足 6 城失眷、国力 40/国祚 15/威望 8 的资格，均与东方天命现行数值一一对应」（行 12-15）；自身状态存 `_states`（每国 Value/BelowSixSince/ProtectUntil/Trend/LastPopulation/Detail）与 `_history`、`_holderId`（行 22-38），并额外用 `CourtRecord/KhanRecord` 记录王庭与可汗（行 56-84）。`OpenKhan/CloseKhan` 采即位/退位快照，`CloseKhan` 回溯王国史册统计在位 `WarCount/PolicyCount` 并判定「在位期间灭掉东方天命国（`SlewHolder`）」（行 91-225）。草原史评 `BuildSteppeVerdict` 九等第（天可汗之业→丧乱之汗，行 230-241）。

**礼治 `ZhuluLiZhiService`**（`Scripts/Domain/ZhuluLiZhiService.cs`）：`GetLiZhiScore = Σ(在颁政策的 LiZhiBonus) + 祭祀累积分（上限 MAX_ACCUM=30） + 君主德行（仁君+3/开国之主+2/天纵奇才+1/暴君-5/昏君-3）`（行 8-70）；`GetNetLiZhi = 总 −（在战 1）−（连亏 ≥1 年 1）`（行 73-90）；`TickSacrifice` 冷却 10 年，净礼治 ≥8 则不再祭祀；天命国需国力 ≥40 且国库 ≥150 祭天 +8，否则需国力 ≥10 且国库 ≥50 祭祖 +3（行 93-134）；篡位时 `ResetOnUsurpation` 清零礼治（行 143-155）。

### 5.3 国策、官制、党争

**国策 `PolicyManager`**（1,798 行，`Scripts/Domain/PolicyManager.cs`）：
- 定义 `PolicyDefinition`：`PolicyId/Category/CategoryTitle/OfficeId/OfficeTitle/Title/SummaryDesc/BuffDesc/TradeoffDesc/Channel/BaseValue/TradeoffChannel/TradeoffValue/RequiresMandate/MandateThreshold/MinTier/Synergies/Conflicts/UpkeepPct/LiZhiBonus/CivilizationFilter`（行 12-50）。内置定义先注册（`InitDefinitionsFallback`），再用 `Configs/Policies.json`（31 条）按 `id` 覆盖（`InitDefinitions` 行 96-173）——注释说明旧实现「JSON 存在即 return」压制内置定义，且旧 JSON 缺 `liZhiBonus/upkeepPct` 会把礼治加成清零；现在合并语义并保留内置 `LiZhiBonus`（行 98-102、123-130）。
- 颁布 `IssuePolicy`（行 1114-1359）：门槛检查（天命专属与天命阈值，特殊 `-1` 表示仅天命 <40 的罪己诏；`MinTier` 等级门；互斥 `Conflicts`；体制专属门 `MeetsCivGate`）→ **主持官席必须在任**（`def.OfficeId` 对应 `OfficeManager.GetAppointment` 非空，行 1176-1192；缺官告警按 `国:政策` 去重，行 1188-1191）→ 一次性颁布费（`TreasuryManager.CalcIssueCost` = 2 年维护费 × 类别系数 军事 1.5/经济 1.25/社会 0.85/天命 2.0，下限 2 金，`Scripts/Domain/TreasuryManager.cs:94-113`）→ 同类别政策自动替换（行 1214-1220）→ 数值放缩：主持官考课评级系数（`OfficialRatingManager.GetGradeFactor`）× 逐鹿特质（贤相 ×1.15 / 庸才 ×0.7，经 `TraitManager.GetPolicyMultiplier`）× 伯国三席满员 ×1.1 × 政体效能（`RegimeManager.GetPolicyEfficiencyFactor`：衰微 0.85/共治 0.95/主导 1.0/集权 1.05/极权 1.10）× 游牧覆盖层（`GetNomadicValueMult*GetNomadicCategoryValueMult`）（行 1222-1289）。`ScaledValue` 随 `ActivePolicyRecord` 持久化，读档重放用存储值，避免漂移（行 1270-1271）。协同政策双方 +5%（行 1017-1042）；天命政策 `mand_fengshan` 稳定 +15、`mand_zuiji` 稳定 +20 且天命 −5（行 1314-1326）。
- 废止 `RevokePolicy` 移除主/代价两个 `ModifierPlan`、退还未到期维护费（`ConsumePaidUpkeep/RefundUpkeep`，行 1368-1404），并刷新战斗通道（`CombatChannelPatches.RefreshKingdom`）。主持官缺位时 `OnOfficerVacated` 自动废止该官主持的政策（行 1406-1422）。年度 AI 施政 `TickAutoEnact`（行 1432-1464）：先 `ValidateAndRevokeInvalidPolicies`，再 `AutoEnactForKingdom` 按等级挑政策；可被配置 `ai_auto_policy` 关闭。
- 官制（见 §4.4）与党争（`FactionManager` 四固定党 `HuangQuan/WenGuan/WuGuan/TaiZi` + 自建党，五轴立场 `忠君/门第/民生/战争/变法`，`DefaultStanceByType` 行 36-46；`FactionPoliticsManager` 的亲信度/事件/世仇/朝议/政变）。朝议（`TryCourtDebate`，行 529-629）每年一场：议题池 12 题按国情加权抽取（亏空→节流开源；交战→战和之议、厌战≥40→息兵之议；烈度≥0.6→整肃朝纲；稳定<40→赈济；净礼治<10→祭天；有太子→储位；常驻：休养生息/论功行赏/取士/税赋/军备），避上年同题；按「考课×0.5 + 权势×0.3 + 党势份额×0.2」算辩手分（`DebateScore`，见行 598 注释），差 >25 力排众议（胜方党势 +8）、>10 略占上风（+4）、其余相持（各 +1）；胜方效果与政令联动（`ApplyTopicEffect` + `TryLinkDebatePolicy` 走真实 `IssuePolicy`/`RevokePolicy` 流程，一场最多一政令，行 714-719 注释）。游牧议题显示名经 `NomadTopicToKey` 归一化后再进逻辑层，修复「游牧朝议效果全部静默失效」（行 589-592、632-650）。风味事件与东方/游牧差异见行 1301-1429。政变 `TryCoup`（行 1549-1635）与 `PickSuccessor`（储君→同族宗藩→政变者本人，行 1638-1667），`setKing` 前先捕获旧君 ID（注释：曾把「被废」写给新君，行 1591）。

### 5.4 财政与稳定度

**`TreasuryManager`**（`Scripts/Domain/TreasuryManager.cs`）是「影子账本」：只读原版城市产出/税率，不碰游戏金币库存，所有数值落在 `KingdomDataExt` 的 `tre*` 键（行 26-31、72-79）。
- 关键参数集中在文件头（行 37-90）：`IncomePerPop = 0.30`（人均岁入系数）、规模系数 `Lerp(0.35, 1.0, log10(pop)/4)`、俸禄 丞相 5%（封顶 15）/尚书 3%（封顶 10）/地方官 1%（封顶 5）/下限 1、战争岁入衰减 每场 10% 上限 30%、政策维护 子 5/伯 7/侯 10/公 15/天命 20（天命半价 10）、初始国库 100、亏空下限 −200、充盈阈值 `max(500, 5 年岁入)`、宫廷用度 岁入×10%（天命 15%）、积财超阈后新增岁入减半（`HoardingIncomeCut=0.5`）、战争赔款基数 20 + (国王智+外)×2 + 敌死亡×2、常备军饷 0.05 金/兵/年 + 战时 0.03/兵/场（最多计 3 场，下限 1）、赔款欠款年追缴 10%、破产强征岁入 5%。
- `TreasuryReport`（行 10-24）字段：`Treasury, Income, Salaries, PolicyUpkeep, WarCost, ExamCost, WarDebt, DeficitYears, RevenueEfficiency, CourtCost`，`Balance = Income - Salaries - PolicyUpkeep - WarCost - CourtCost`。
- 一次性支出 `TryPayOneTime`（行 116-125）、赔款真转账 `TransferIndemnity`（行 131-147）、当年已付维护费台账（内存，不入快照，行 177-209）。

**`StabilityManager`**（`Scripts/Domain/StabilityManager.cs:68-199`）：每年算目标值 `target=50` + 开心城市比×20 + 财政（`Balance>=0` +5 / 否则 −10）+ 官席（无缺 +5，每缺 −3）+ 天命/天眷稳定加成 + 战争 −8 − 党争烈度×10 −（有负面忠诚代价政策则 −5）− 丞相腐败×0.15（若 >1）+ 君主特质（`TraitManager.GetStabilityBonus`）+ 小国（有效城 ≤2）+5 + 外部一次性加成（`AddExternalBonus`，由封禅/罪己诏/逼宫/升爵/篡位/无嗣等注入，用后即清，行 150-155）。软饱和：超出 ±50 的贡献减半（行 157-161）。惯性 `val = old*0.80 + target*0.20`，钳制 0–100（行 163-165）。**连续化管道效果**（替代旧 70/30/15 阶梯）：税收乘算 `1 + (val-50)*0.004`（0 稳 −20%、100 稳 +20%），忠诚加算 `(val-50)*0.4`（行 167-195）。等级文案（≥80 四海升平 / ≥60 政局安稳 / ≥40 暗流涌动 / ≥20 风雨飘摇 / 否则岌岌可危，行 43-59）。

**`RegimeManager.TickPowerValues`**（`Scripts/Domain/RegimeManager.cs:230-403`）：中央权力值 0–100，五档 `Collapse(≤20)/Shared(≤40)/Centered(≤60)/Centralized(≤80)/Absolute(≤100)`（行 9-16、24-31）。目标值基准 50，十项修正：稳定 `(val-50)*0.16` 钳 ±8；府库（≥5 年岁入 +6 / 亏空 −6）；国祚（新朝 <50 年 +5 / 承平 >150 年 −4）；交战 −5；君主等级（≥8 +4 / ≤3 −4 / 其余 (level-5)*0.8）；天命（≥70 +5 / <30 −5）；权臣（权势 ≥90 −12 / ≥70 −6 / <40 +4）；党争烈度 ≥0.6 −4；九项集权政策（如 `gov_central` +10、`mand_qiangan` +12、`gov_feudal` −4 等）；公国七席满员「三公制衡」+2；官僚规模补偿（应设官席 ≥6 +6 / ≥4 +3）。目标钳 5–95；现值以 15% 速率渐进、年幅 ±5 钳制（`step = clamp((target-power)*0.15, -5, 5)`），年度写 `power_trace.csv` 插桩（2MB 上限，行 373-395）。注释记录重构原因：原每 10 年跳变 ±4 且微扰负偏使长命王朝权力趋 0（行 224-227）。

### 5.5 战争、宣称、附庸与邦交

- **战争网关 `WarGateway`**（`Scripts/Domain/WarGateway.cs`）：白名单 `AllowedWarTypes = {zlr_claim_war, zlr_vassal_war, zlr_independence_war, zlr_total_war, zlr_mandate_war, zlr_punitive_war, rebellion, spite, inspire}`（行 13-24）；`ShouldBlockWar` 只拦截文明王国之间的原版 `normal` 战争，野蛮人/中立/动物不拦（行 30-46）。统一入口 `DeclareWar`（行 78-156）依次做：跨体系夺天命战拒绝（行 80-90）→ 主动战争同时上限 2 场（`ExceedsWarLimit`，被动独立/叛乱/复仇/煽动豁免，行 53-72、93-98）→ 宣战战力比下限 `WAR_DECLARE_MIN_STRENGTH_RATIO = 0.7`（宣称/全面/附庸等主动战若攻方兵力 < 守方×0.7 拒绝；夺天命与问罪豁免，行 74-76、100-114）→ 停战/互不侵犯禁止（仅原版 rebellion/spite/inspire 豁免，行 116-127）→ 厌战门槛（≥50 禁宣，≥30 需正当理由，正义战争类型豁免，行 129-145）→ `World.world.wars.newWar` + `InitializeWarData`。
- **战争分数 `WarScoreRules`**（`Scripts/Domain/WarScoreRules.cs:11-71`，纯函数）：`CityWeight=15`、`CapitalSwing=20`、`AnnualTimePenalty=-1`；`CitiesGained`/`CitiesLost`/`KillComponent=(deadDefenders-deadAttackers)/2`/`CapitalComponent`。白和概率 `WhitePeaceProbability(elapsedYears, myArmyOverEnemyArmy, avgWarAxis)`：<5 年 0；基础坡道 `min(0.20, max(0, years-10)*0.01)`；僵持（兵力比 0.8–1.25）+0.10；和平倾向 `(1-轴均值)*0.25`；主战轴 ≥0.7 −0.10；钳 0–0.45（行 58-67）。`ZhuluWarService.TickAllWars`（`Scripts/Domain/ZhuluWarService.cs:380-...`）年度遍历所有战争：逐鹿自定义战走分数结算（`SCORE_ANNEX=75` 大胜、`SCORE_WIN=50` 胜、`SCORE_MINOR=30` 小胜；守方大胜 ≤−75 也结算，修复「攻方被反推 5 城永不结束」，行 466-473）；`rebellion/inspire` 走 `EvaluateRebellionPeace`；`zlr_mandate_war` 走 `EvaluateMandateWar`；`zlr_punitive_war` 走 `EvaluatePunitiveWar`；其他原版/Mod 战争走 `EvaluateGenericPeace`。求和意愿阈值：攻方 ≥`PEACE_WILLINGNESS_ATTACKER=70`、守方 ≥`PEACE_WILLINGNESS_DEFENDER=60`（行 880-882）。`PEACE_YEARS_HARD=15` 硬上限。
- **厌战**：`TickWarExhaustion`（行 144-171）：交战 +3/年、亏空 ≥1 年再 +2、和平 −3、稳定 >70 再 −2；`AddWarExhaustion` 叠加 `WarExhaustionRate` 通道（正增乘 rate，负消退除 rate，行 124-140）。
- **全面战争**：`CanTotalWar` 五重门槛：国力点 ≥ 守方×1.5、对守方宣称 ≥2、厌战 <30、近 50 年交战 ≥2 次（经史册 `WarDeclared` 统计，行 299-320）、20 年冷却（`last_total_war`）（行 260-291）。AI 年度尝试概率 `TOTAL_WAR_AI_CHANCE=0.10 × FactionPoliticsManager.GetWarAppetiteFactor(atk)`（主战党 1.3 / 主和党 0.7，`Scripts/Domain/FactionPoliticsManager.cs:310-320`）；开战后给攻方注册外交好感 −15 的 `total_war_notoriety_{id}_{year}` 计划（行 323-372）。`WarfareManager.RegisterWarTypes` 注册 5+ 个自定义战争类型。
- **结算 `ApplyWarSettlement`**（行 958-1129）：先写 `WAR_SETTLED=1` 防 `EndWarPostfix` 二次赔款；割城（中/重级且败方 ≥2 城、非独立战平叛；优先宣称目标城，否则离胜方最近的非首都城）走原版 `cede.joinAnotherKingdom(winner)`（行 1002-1031）；赔款 = 败方国库 × (重级 0.5 / 否则 0.3) × `powerFactor`（国力比 ≥2→1.5、≥1→1.0、≥0.5→0.8、否则 0.6）× `attritionFactor`（1 + 战损比×0.6）× `armyFactor`（胜方兵力 ≥败方 3 倍→1.25、≤败方→0.85、败方无兵→1.15）× 战争类型系数（宣称 0.85 / 全面 1.15 / 问罪 1.10 / 平叛 0.5），上限 `treasury*0.7 + income*4`，重级且国库 >40 时保底 50；分期最多 10 年、每年不超过岁入一半，余款登记 `_reparations`（`ReparationPlan{PayerId, ReceiverId, PayerName, ReceiverName, AnnualAmount, Remaining, NextDueYear}`，行 1139-1173），逐年偿付 `TickReparations`（行 1176 起）。
- **夺天命之战**（行 1285-1295 常量 + `RegisterMandateWarPlot` 行 1357）：挑战者人口/军队 ≥天命国 80%、礼治 ≥10、爵位 ≥侯（rank 2）；须占据天命国首都 3 年即胜；最长 12 年，超时或失败冷却 20 年。
- **宣称 `ClaimManager`**（`Scripts/Domain/ClaimManager.cs`）：`ClaimRecord{ClaimantKingdomId, CityId, OriginalKingdomId, StartYear, ExpireYear}`（行 14-21）；有效期 `CLAIM_DURATION=50`、谋取冷却 10 年、宣称战后冷却 3 年（行 33-35）；向原版 `PlotAsset` 注册两个谋划 `zlr_fake_claim`（谋取宣称，progress 80，min_level 5，钱 20）与 `zlr_claim_war_plot`（宣称战争，progress 30，钱 15，要求有宣称且兵力不弱于目标）（行 41-135），本地化文本用 `LM.AddToCurrentLocale` 注册（行 97-99）。
- **附庸 `VassalManager`**（`Scripts/Domain/VassalManager.cs`）：`MakeVassal` 防链式附庸（宗主自身是附庸或附庸本身有附庸都拒绝，行 34-55）；`ForceMakeVassal` 写 `suzerain/vassal_since/vassals`、`vassal.updateColor(suzerainColor)`、写史册、并让附庸与宗主互相加入现存战争（行 58-119）；独立战争/宗主被灭自动独立/独立冷却/朝贡（`CollectTribute` 按宗主等级 1.5/1.2 加成）；宗主对穷附庸有赈济机制（国库 ≥100 时赈济 ≥20 金，受赈年数减免独立判定，行 22-25）。
- **邦交 `ZhuluDiplomacyService`**（`Scripts/Domain/ZhuluDiplomacyService.cs`）：停战 5 年（`truce_until_<对方id>`）、互不侵犯 5 年（`nap_until_<对方id>`），AI 每年 3% 概率与好感 >50 的最高好感国缔结 NAP（行 16-21、80-127）；朝贡 `ComputeTribute = max(1, min(人口÷2, 附庸去年岁入×25%))`，首年无岁入时回退 `人口÷4`（行 131-149）；宗主等级加成后 `CollectTribute` 真转账（行 153-176）。

### 5.6 继承、改朝与家族

- `SuccessionManager`（`Scripts/Domain/SuccessionManager.cs`）：`OnKingdomYear` 依次 `EnsureRoyalFertility → EnsureHeir → CheckAbdication → TickRegency`（行 33-41）。常量：`ABDICATION_TENURE=30`、`ABDICATION_CHANCE=0.10f`、`ABDICATION_POWER_THRESHOLD=90`、`REGENCY_LEVEL_THRESHOLD=5`（行 23-26；`abdication_enabled` 默认代码 true 但 `FeatureFlags.json` 为 false）。注释自述：开启时君主国力 <90 且在位 ≥30 年后每年 10% 概率禅位给继承人（`Scripts/Core/ZhuluConfig.cs:37-40`）。新国王若仍任官职则清除（行 489、517 的 Bug 修复注释）。
- `DynastyObserver`（`Scripts/Domain/DynastyObserver.cs`）：`ObserveKingChange` 按禅让/篡位标记、亲子（`KinshipTracker.IsParent`）、同 clan 分类为 `DirectInheritance/CollateralBranch/UnexpectedElevation/ForeignClanCandidate`（行 207-293）；异宗更迭标记旧王室存活成员为「前朝宗室」、写 `DynasticChange` 史册与世界播报（行 299-338）。`ProcessDynastyChange`（行 90-201）是异姓篡位的全面善后：跨体系先失旧天命/天眷并 `RebindByRuler`、若原为持有国且目标体系空悬则 `TryGrantVacantTo`、同帧强制刷新等级特质、同体系走 `HandleUsurpation` 改朝、预埋换君事实、旧王族归前朝望族并 `FamilyRegistry.ResetOnDynastyChange`、清洗全部中央七席、中央权力重置为 60、非天命国改国号为新姓。
- `FamilyRegistry`（1,279 行）保存每国「主家 + 分支 + 名门 + 成员（含父母链）」，`NotifyExamPass` 在科举及第时提升家声/家风（书香门第/簪缨世家等，行 122-166），年度 `OnKingdomYear` 重建谱牒，`ResetOnDynastyChange` 在改朝时隔离旧王族（行 253 起，注释「防新君血脉与旧朝已故成员混册」）；`ClanMemberCapEnforcer`（291 行）执行氏族成员软上限。家族谱牒只是「编年与展示 + 提名微调」，不取代原版 clan 关系 [归纳]。

### 5.7 叙事系统（史册 / 个人史册 / 特质）

- `ChronicleManager`（`Scripts/Domain/ChronicleManager.cs`）：16 种 `ChronicleEventType`（开国、换君、任免、颁政、废政、宣战、天命崩绝/受命、王国覆灭、改朝换代、爵位升降、和约、互不侵犯、附庸变动、朝议、家族里程碑、殿试策论，行 9-31）。每国史册序列化为 `年|类型|国名|人名|文本|是否世界级` 的竖线串存 `chronicle`（`Sanitize` 把 `|` 换 `¦`、换行换空格，行 69-129）；同年同类型同文本去重；**25 年维护桶**触发 `CompactRawChronicle`（行 176-214）：永久类型（开国/换君/改朝/受命/天命崩绝/王国覆灭/世界级）与重要类型全保留，只对 `OfficeAppointed/CourtDebate` 小事件做分桶抽样（>100 年：≤250 年按 5 年桶、更老按 20 年桶各留最晚一条），超软上限 600 再从最旧小事件删；亡国后 `_archive` 保留最后版本使世界史册可查旧事（行 60-61、223-272）。
- `PersonHistoryManager`（`Scripts/Domain/PersonHistoryManager.cs`）：六类叙事 `功名/仕途/朝争/君临/恩遇/家族`（行 23-28）；普通人只记出生/死亡，`IsDetailed`（官员/皇帝/城主）才记详细条目；同人同年同分类同文本去重，单条截断 80 字，每人最多 50 条（行 30-31、84-115）；`OnGlobalYear` 用 `World.world.units.getSimpleList()` 做年度生/死扫描，预先构建国君 `HashSet` 避免每个新单位遍历全部王国（注释称原为万级 unit × 60 国比较，行 145-163）。
- `TraitManager`（`Scripts/Domain/TraitManager.cs`）：`RegisterAll` 把 10 个基础风评特质、身份特质、7×2 官职特质（东/游牧）、7 功名特质+7 游牧选拔特质、6 爵位+6 游牧等级、前朝宗室等写入原版特质表，并按 `TraitStats` 写属性加成（行 302-330）；并通过 `TraitManager.TraitIconOverridePatch` 覆盖 `BaseUnlockableAsset.getSprite`（行 272-297）；年度 `OnKingdomYear` 维护君主风评/官风/贪官/野心家等，`OnGlobalYear` 检测亡国之君（行 662、911），`ClearReignOnlyTraits` 在退位时即时清王权特质（行 613-660）。

### 5.8 宏观—微观耦合点

| 宏观系统 | 写入的数值通道/原生结果 | 原生读取点（补丁） | 锚点 |
|---|---|---|---|
| 稳定度 | 税收乘算 `gold_income_multiplier`、忠诚加算 `city_loyalty_bonus` | `TaxModifierPatch`、`LoyaltyModifierPatch`、`StabilityChannelPatch` | `StabilityManager.cs:169-195`；`NativeModifierPatches.cs:37-81`；`DegenerateCityGuardPatch.cs:118-134` |
| 国策/官制/腐败 | 15 个通道（忠诚、税收、兵员上限、外交好感、建筑耐久、人口上限、科举效率、攻/防/速/血、稳定、厌战率、腐败率、朝贡） | 上述 + `CombatChannelPatches.ActorUpdateStatsPatch`（`damage/health/speed/armor`） | `ModifierChannels.cs:10-39`；`CombatChannelPatches.cs:26-52` |
| 天命 | 忠诚大档位 | `LoyaltyModifierPatch` | `OrthodoxMandateManager.cs:757-807` |
| 爵位/天命 | 城市上限保底（天命按天命值分档 8→30；公 10/侯 8/伯 6） | `MandateCityCapPatch`（`Kingdom.getMaxCities`） | `NativeModifierPatches.cs:198-249` |
| 爵位 | 地图铭牌显示爵位文字与贴图（不改存档国名） | `NameplateTierPatch`（`NameplateText.showTextKingdom`） | `Scripts/Adapters/NameplateTierPatch.cs:17-130` |
| 战争结算 | 原生 `cede.joinAnotherKingdom`、`World.world.wars.endWar`、`MakeVassal/ReleaseVassal` | 直接调原生 API | `ZhuluWarService.cs:958-1129`、`380-560` |
| 继承/无嗣 | `Kingdom.setKing`、原版选王行为 | `NoHeirSuccessionPatch`、`KingTraitPatch`、`KingSapientGatePatch` | `NoHeirSuccessionPatch.cs:39-113`、`KingTraitPatch.cs:17-73`、`KingSapientGatePatch.cs:13-63` |

## 6. 关键数据模型与数据结构

### 6.1 三层持久化世界观（作者的设计主线）

1. **唯一权威：存档目录内 `zhulu_snapshot.json`（gzip 可选）**——由 `ZhuluSnapshotV5`（`Version=5`, `WorldId`, `SavedAtYear`, `Sections: Dictionary<string, object>`，`Scripts/Persistence/ZhuluSnapshotV5.cs:11-29`）承载；`Sections` 的每个键对应一个已注册分区，值是 `Dictionary<王国ID 或 "__global__", TState>`（`Scripts/Persistence/ZhuluSaveSchema.cs:10-22`）。`ZhuluSaveCore.EnsureSchemaRegistered` 实际调用 `ZhuluSaveSchema.Register` **25 次**（`Scripts/Persistence/ZhuluSaveCore.cs:275-302`，含 `reparations`、`warfare` 分区与两个 LLM 分区 `llm_comments`/`llm_chronicles`，后两者 `SectionName` 见 `Scripts/Interop/LlmCommentStore.cs:44`、`LlmChronicleStore.cs:37`）；而 `ZhuluCompatibilityReport` 启动自检硬编码期望 **23**（`Scripts/Core/ZhuluCompatibilityReport.cs:41-44`），**二者已经漂移**——按当前代码启动会打一条「期望23 实际25」的 Error 日志，但收集/恢复按注册表照常遍历 25 项，不影响功能（见 §14 未验证项第 4 条）。
2. **运行期工作副本**：`<mod>/.runtime/zhulu_snapshot.json`（每次保存同步写、读档后写回，`ZhuluSaveCore.cs:65, 234`；新世界删除，行 256）。
3. **辅助容器**：`Kingdom.data.custom_data_*`（随游戏原生存档自动序列化）用于频繁读写的小值（数值、标记、年号、`chronicle` 文本、`heir_id` 等）；`.runtime/ui_prefs.json`（全局 UI 折叠偏好，不入存档快照，`Scripts/Persistence/ZhuluPreferences.cs:8-14`）；`.runtime/llm.json`（API Key 等，`Scripts/Interop/LlmConfigStore.cs:11-28`）；`.runtime/*_trace.csv` 与 `no_heir.log` 为诊断插桩。
4. **旧容器 `ZhuluSnapshot`（v4）**仅作三个委托适配器（Orthodox/Nomadic/Chronicle）在内存中调用遗留竖线协议的中转载体，不再落盘（`Scripts/Persistence/ZhuluSnapshot.cs:7-18`）。

### 6.2 核心状态记录字段表

**`KhanRecord`**（游牧王庭可汗档案，`Scripts/Domain/NomadicMandateManager.cs:56-76`；容器 `CourtRecord.Khans: List<KhanRecord>`，随 `NomadicState` 快照序列化）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `Name`, `Era` | string | 可汗名、年号 |
| `StartYear`, `EndYear` | int | 在位起止（−1 表示在位） |
| `StartCities/StartArmy`, `EndCities/EndArmy` | int | 城数与军力快照 |
| `StartPop/EndPop` | int | 人口（−1 未采集） |
| `StartTreasury/EndTreasury` | long | 国库 |
| `StartVassals/EndVassals` | int | 附庸数 |
| `StartMandate/EndMandate` | float | 天眷值 |
| `StartStability/EndStability` | float | 稳定度 |
| `WarCount`, `PolicyCount` | int | 在位期间宣战/颁政次数（由史册回溯统计，−1 未采集） |
| `RankLabel`, `KhanTitle`, `VerdictText` | string | 盖棺时的九等第、汗号、史评句 |
| `SlewHolder`, `SlewHolderNames` | int/string | 是否在位期间灭掉东方天命国及其名 |

**`ModifierPlan`**（数值管道计划，`Scripts/Gameplay/ModifierPipeline.cs:7-17`；容器 `List<ModifierPlan> _activePlans`，按 `SourceId + TargetKingdomId` 去重替换，行 112）：

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `SourceId` | string | 来源唯一键（如 `policy_{kId}_{category}`、`stability_{kId}`、`office_local_tax_{kId}`） | 非空；重复注册幂等覆盖 |
| `TargetKingdomId` | string | 目标王国；空=全局计划 | 年度 `PruneDeadPlans` 清理死国计划 |
| `Channel` | string | 通道名，必须取 `ModifierChannels` 常量 | 加算 vs 乘算由通道语义决定 |
| `Additive` | float | 加算点（乘算通道填 0） | `result=(base+ΣAdd)×ΠMult` |
| `Multiplicative` | float | 乘算倍率（加算通道填 1） | `>0` 否则按 1 处理 |
| `Priority` | int | 默认 100 | 当前聚合未用优先级排序 [归纳] |
| `IsReversible` | bool | 默认 true | 标记可逆（当前未见消费）[归纳] |
| `Reason` | string | 可解释文本 | UI 展示/日志 |

**`PoliticsState`**（每国党争状态，`Scripts/Domain/FactionPoliticsManager.cs:31-43`；`Dictionary<王国ID, PoliticsState>` 随 `PoliticsSectionState` 快照）：

| 字段 | 类型 | 语义 |
|---|---|---|
| `Favor` | `Dictionary<long,int>` | 官员 ActorId → 亲信度 0–100（默认 50，行 223） |
| `EventCool` | `Dictionary<string,int>` | 事件 key → 上次触发年（−999=未触发） |
| `Feuds` | `Dictionary<string,int>` | `"党A|党B"`（按 Ordinal 排序）→ 世仇值 |
| `FeudCool` | `Dictionary<string,int>` | 党对 → 上次雪恨年 |
| `LastCoupYear` | int | 上次政变年（默认 −999） |
| `CoupCount` | int | 政变次数 |
| `Placed` | `Dictionary<long,string>` | 官员 → 党名（政治安置；年度重建党籍据此保留，防「提拔次年蒸发」） |
| `Recent` | `List<string>` | 近事滚动日志，上限 8 条，最新在前 |

**`FactionRecord`**（`Scripts/Domain/FactionManager.cs:104-116`；`List<FactionRecord>` 每国四党+自建）：`Name`, `Type(FactionType)`, `LeaderId(long)`, `MemberIds(List<long>)`, `FoundedYear(int)`, `IsCustom(bool)`, `Stance(float[5])`, `TraditionBonus(float, 执政+2/年封顶 40、在野−1/年)`, `RulingSince(int)`。

**`PolicyDefinition`** 字段见 §5.3（行 12-50），关键容器：`Dictionary<string, PolicyDefinition> _definitions`；`ActivePolicyRecord{KingdomId, PolicyId, Category, HostPersonName, HostGrade, ScaledValue, IssueYear}`（行 52-61）存在王国 `custom_data` 的 `policies` 键（`SaveActivePolicies/GetActivePolicies`），快照 `PoliciesBlobState` 原样搬运。

**`ClaimRecord`**（`Scripts/Domain/ClaimManager.cs:13-21`，`[Serializable]`）：`ClaimantKingdomId`, `CityId`, `OriginalKingdomId`, `StartYear`, `ExpireYear`。

**`ReparationPlan`**（`Scripts/Domain/ZhuluWarService.cs:1139-1148`）：`PayerId, ReceiverId, PayerName, ReceiverName(long AnnualAmount, long Remaining, int NextDueYear)`，静态字典 `_reparations` 以付款国 ID 为键（同对覆盖）并落入 `reparations` 快照分区。

### 6.3 容器选型与内存布局

- **AoS + 按 ID 的 Dictionary**：`Favor`、`Members`、`OfficeAppointmentRecord` 列表都是对象数组（AoS），以 `string`（王国 ID）或 `long`（Actor ID）为键。选择理由：世界规模在数百 Actor/数十王国量级，年度遍历 `Kingdom.units` 是主要成本，查表需要 O(1)（如 `KingdomExt.FindKingdomById` 的按年缓存，`Scripts/Persistence/KingdomDataExt.cs:72-114`；名字服务 `_actorNames: Dictionary<Actor,string>` 热路径 O(1)，`Scripts/Naming/ZhuluChineseNameService.cs:115-125`）。
- **写时复制只读快照**：`ModifierPipeline` 的 `AggSnapshot{Global, Kingdom}` 用「锁内构建私有字典 → 整体替换引用」，读者只读引用无锁；`_aggDirty` 用 `volatile`。原因：`Kingdom.getTaxRateLocal` 会被非主线程调用，旧实现并发写 Dictionary 抛「A concurrent update was performed on this collection」（`Scripts/Gameplay/ModifierPipeline.cs:43-47, 50-101`）。并特别注明 `default(Agg).Mult == 0` 的陷阱——首次插入必须初始化为乘法单位元 1，否则整条通道恒为 0（行 83-84）。
- **合并字典代替队列**：`ZhuluYearDriverPatch._pending`（见 §2.2）；`_reparations` 同对覆盖。
- **条件弱表**：`NameplateTierPatch._stampedByUs` 用 `ConditionalWeakTable<NameplateText, object>` 记录「我们盖过章的铭牌」，因为铭牌 GameObject 是对象池复用的，只有盖过章的才在失去爵位时回收，绝不碰原版用途（`Scripts/Adapters/NameplateTierPatch.cs:65-87`）。
- **索引桶**：姓氏解析把 O(431) 全池扫描降为 `_compoundByFirst/_compoundByLast/_singleByFirst/_singleByLast` 桶（`Scripts/Naming/ZhuluChineseNameService.cs:145-157`）。
- **不跨调用共享可变状态**：`KingTraitPatch` 用 Harmony `__state` 替代 static `_prevKing` 字段（`Scripts/Adapters/KingTraitPatch.cs:20-27`）；`DeterministicRandom` 零共享状态（`Scripts/Core/DeterministicRandom.cs:8-11`）。

精炼代码片段（`ISnapshotSection` 契约，`Scripts/Persistence/ZhuluSaveSchema.cs:25-39`）：

```csharp
public interface ISnapshotSection { string SectionName { get; } }
public interface ISnapshotSection<TState> : ISnapshotSection where TState : class
{
    Dictionary<string, TState> CaptureStates();      // 内存 → 状态记录；防御判空
    void ApplyStates(Dictionary<string, TState> data); // 状态 → 内存；缺键=不动内存
}
```

## 7. 架构范式与解耦机制

### 7.1 范式占比

- **Manager 单例 + OOP**：Domain 层 40 余个单例/静态类（`XxxManager.Instance`，私有构造函数），状态在单例字段，规则写在方法里。无 ECS、无依赖注入容器、无事件总线（除 `ZhuluYearEvents` 与 UI 回调）。
- **适配器层（Ports & Adapters 的手工版）**：`Scripts/Adapters/` 负责全部 Harmony 补丁与 NML UI 注入；`WorldBoxReadOnlyAdapter` 是只读端口，把原生对象转为 `ActorFactSnapshot/KingdomFactSnapshot/WorldFactSnapshot`，供 DOMAIN/LLM 使用而不直接触碰游戏 API（`Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:156-325`）。
- **数据驱动（定义表 + JSON 覆盖）**：国策定义（内置 + `Policies.json`）、特质表（代码内 `RegisterTrait` + `Traits.json` 仅数据副本）、职官（`Offices.json` 含爵位/席位/官名/系统名，但 `OfficeManager` 中还有硬编码的 `GetExpectedSeats/GetOfficeTitle`，属于双重来源——见 §12 避坑）、年号/谥字/名字池（`EraNames.json`、`ChineseNames.json`）、UI 版式（`UiLayout.json`）、命名豁免（`NamingExempt.json`）。JSON 多用 `JsonUtility`（Unity）或逐行解析（`ZhuluConfig`），容错策略是「读失败保留内置」。
- **统一数值管道**：`ModifierPipeline` 是全部数值修正的唯一出口；`ModifierChannels` 是通道名的唯一权威定义（注释：「严禁在业务代码里手写通道字符串——历史上兵部 Buff 因 channel 名对不上而整场失效」，`Scripts/Gameplay/ModifierChannels.cs:5-7`）。加算/乘算语义强制：`result=(base+ΣAdditive)×ΠMultiplicative`（`ModifierPipeline.cs:19-23`）。并清理掉「零引用的规划通道声明」，防止死声明误导（`ModifierChannels.cs:41-43`）。
- **补丁治理层**：`ZhuluPatchRegistry` 是全工程补丁的唯一清单与唯一安装入口（`Scripts/Core/ZhuluPatchRegistry.cs:10-24`）：
  - 属性式补丁（带 `[HarmonyPatch]` 的类或方法）通过反射扫描程序集，按 `FullName` 排序（确定性安装顺序），Id 取「外层+内层」防重名（行 115-119、136-157）；
  - 5 个手工挂载项：`warfare`、`year_driver`、`save_sync`、`chinese_name`、`no_heir`（行 161-176）；
  - `Purposes` 表登记每项用途，**测试强制**每个补丁类都登记（行 56-109；`Tests/PatchRegistryTests.cs` 第 1、3、4 条断言）；
  - `patch_mask.txt` 屏蔽清单：每行一个补丁 Id（`#` 注释），命中则不安装，用于「线上二分定位，无需改代码重编译」（行 22-23、183-207）；未知 Id 告警（行 248-250）；
  - 安装逐项 `try/catch` 隔离并汇总 `InstallReport{Total, Installed, Failed, Skipped, Failures}`（行 258-298）；
  - 启动后 `ZhuluCompatibilityReport.Run` 只读核对关键原生 API 是否存在、必需补丁是否真挂上（`Harmony.GetPatchInfo(method).Owners` 含 `"zhulu.rebuild.kingdom_tabs"`），缺失升 Error 并逐项点名（`Scripts/Core/ZhuluCompatibilityReport.cs:29-129, 211-233`）。
- **事件总线（轻量）**：`ZhuluYearEvents` 只发「跨年」一种事件，订阅者逐个 `try/catch` 隔离；`Subscribe` 幂等（先减后加），UI 窗在 `OnEnable/OnDisable` 严格配对（`Scripts/Core/ZhuluYearEvents.cs:13-47`；`Scripts/UI/Windows/ZhuluMandateWindow.cs:111-116`）。
- **跨 Mod 契约门面**：`ZhuluInterop`（`ApiVersion = 1`）把「天下名人传记」等下游 mod 通过反射依赖的私有字段（`PersonHistoryManager._records`、`OrthodoxMandateManager._history`）收敛为稳定只读 API；契约纪律「一经发布只能新增，不得改名/移除/改语义」，并由 `Tests/InteropContractTests.cs` 按下游反射方式逐项守护（`Scripts/Interop/ZhuluInterop.cs:7-31`）。
- **可回滚开关**：`ZhuluConfig` 每个有风险的优化都配开关，且旧路径代码逐字保留：`naming_manual_rename_capture`（F1，关闭则不挂载 `set_name` 补丁，`ZhuluConfig.cs:41-44`）、`modifier_cache_enabled`（F6，关闭走线性扫描旧路径，`ModifierPipeline.cs:167-183`）、`snapshot_gzip`（P1-3，关闭写纯 JSON，`ZhuluSnapshotCodec.cs:20`）、`no_heir_resolution`（F9，关闭回原版，`NoHeirSuccessionPatch.cs:117`）、`abdication_enabled`（`ZhuluConfig.cs:37-40`）、`strict_save`、`ai_auto_policy`、`groundwork_enabled`、`keju_enabled` 等。`Tests/FeatureFlagRoundtripTests.cs` 专门守护「回滚开关契约（FeatureFlags 解析/写回）」。

### 7.2 如何避免「系统爆炸」

- **统一时钟与统一队列**：所有年度系统都挂在 `ProcessKingdomYear` / `RunGlobalYearIfDue` 的固定表里，新增系统只需加一行（`ZhuluYearDriverPatch.cs:110-148, 222-273`），没有各自的 `Update` 轮询。UI 不再每帧比年份，而是订阅 `ZhuluYearEvents`。
- **统一数值出口**：任何新 Buff 都注册 `ModifierPlan`，不直接改原生字段；原生侧只需在目标方法 Postfix 里调 `EvaluateChannelMultiplier`。
- **统一存储注册**：新增持久化系统 = 写一个 `ISnapshotSection<TState>` + 在 `EnsureSchemaRegistered` 加一行（`ZhuluSaveCore.cs:271-304`），`SaveCore` 的收集/恢复主循环零改动；缺段跳过、单分区损坏隔离（`ZhuluSaveSchema.cs:112-132`）。
- **统一性格载体**：状态标记（爵位/功名/官职/身份）尽量做成原生特质，自动获得角色面板显示、图标注入与互斥链能力。
- **统一 UI 骨架**：`ZhuluScrollWindowBase` 把 13 个窗口各约百行的初始化收敛为「标题/尺寸/`BuildContent` 三件事」（`Scripts/UI/ZhuluScrollWindowBase.cs:8-15`；注释称原复制粘贴税约 1300 行）；`ZhuluVirtualList<T>` 统一战争/史册等长列表；`UiRouter` 枚举 15 个路由目的地（`Scripts/Presentation/Routing/UiRouter.cs:5-23`）。
- **统一人格化支撑**：`ZhuluContext` 统一日志（`LogInfo/LogWarning/LogError/LogRateLimited` 与永不外抛的 `Emit`，`Scripts/Core/ZhuluContext.cs:27-79`）；`ZhuluGuard.Run/Get` 给空 catch 加限频告警（`Scripts/Core/ZhuluGuard.cs:16-43`）；`ZhuluTrace` 统一插桩写盘（2MB 上限，`Scripts/Core/ZhuluTrace.cs:11-37`）；`ZhuluBenchmark` 零分配热路径计时（`Scripts/Core/ZhuluBenchmark.cs:28-94`）。
## 8. 性能优化、并发与 GPU

逐鹿运行在 Unity/Mono（net48）上，全部模拟逻辑在主线程；**没有使用 GPU、Compute Shader、SIMD 或 Job System**，性能工作集中在「把跨年尖峰摊平、把高频查询缓存、把后台 IO 移出主线程、把无限增长的 UI 对象变成虚拟列表」。

### 8.1 时间片与预算（主线程尖峰治理）

- **按国年度队列 4ms + 8 国双停止**（`Scripts/Adapters/ZhuluYearDriverPatch.cs:73-102`）：注释给出依据「60fps 下约占 25% 帧预算，无感」；跨年帧只做 O(1) 入队。这是「把年度结算摊到后续帧」而不是跨帧协程的做法：状态仍按 `_pendingYear` 的年份结算，跨年残留继续补完。
- **全局年度 5 阶段 × 3s**（`ZhuluYearDriverPatch.cs:211-275`）：跨年后约 15 秒摊完，消除单帧全局系统尖峰；阶段 0 的 `NewWorldFallback` 与 Benchmark 也被摊入。
- **分片名字同步**：`ZhuluChineseNameService.TickAuthority`（`Scripts/Naming/ZhuluChineseNameService.Sync.cs:67-160`）每 10 次 tick（约 30 秒）做清理/同步；全量人名同步分 1/3 单位、3 轮≈90 秒覆盖全部（`shard = count/3+1`，`phase = (_tickCounter/10)%3`）；王国名同步在跟踪条目 >12 时每 tick 只处理 `idx%3` 相位片，全量周期从 3 秒放宽到约 9 秒（注释行 134-136）。
- **保存前先 `TickAuthority`**：玩家改名后立刻保存的窗口期，`SaveWorld_Prefix` 先捕获外部改名再收集快照（`Scripts/Adapters/ZhuluSavePatch.cs:106-109`）。

### 8.2 缓存与数据结构优化（带作者自述的量化）

| 优化 | 机制 | 锚点 | 作者自述数字 |
|---|---|---|---|
| 数值管道 O(1) 求值 | 写时复制 `AggSnapshot` 按 (通道,国家) 预聚合；`_aggDirty` 双检重建；`Suspended` 时直接返回基准 | `Scripts/Gameplay/ModifierPipeline.cs:48-102, 163-197` | 原 O(计划数) 线性扫描：3000 单位 × 500 计划 × 4 通道 ≈ 600 万次字符串比较（行 39-42） |
| 并发安全修复 | 构建期锁内私有字典 + 整体替换只读快照；读者无锁 | `ModifierPipeline.cs:43-47, 57-59` | 实机回归：`Kingdom.getTaxRateLocal` 非主线程调用导致 Dictionary 并发写异常（Player.log 实测） |
| 年度清理死计划 | `PruneDeadPlans(year)` 每年最多一次移除死国/亡城计划 | `ModifierPipeline.cs:120-149` | 灭国不触发 RemovePlan，计划按世纪累积拖慢遍历（行 122-123） |
| 反射元数据缓存 | `OfficialRatingManager` 缓存 `Actor.data` 的 `FieldInfo` 与 `ActorData.Item` 的 `PropertyInfo`；`GetActorKills/GetActorDamage` 同 | `Scripts/Domain/OfficialRatingManager.cs:41-75, 77-128` | 原每年 4.8 万次反射调用 GC 尖峰，缓存后快 1–2 个数量级（行 42） |
| 王国查找按年缓存 | `KingdomExt` 的 `_kingdomCache` 按 `CurrentYear` 刷新；读档/新世界 `InvalidateKingdomCache`；缓存未命中回退遍历 | `Scripts/Persistence/KingdomDataExt.cs:59-121`；`Scripts/Main.cs:155` | 曾因读档瞬间年份未恢复导致缓存过期不重建，误判「郑朝对应王国已灭亡」（行 63-64） |
| 铭牌爵位年度缓存 | `NameplateTierPatch._tierNameCache` 按年缓存 tier 名；贴图 Sprite 缓存含失败占位 | `Scripts/Adapters/NameplateTierPatch.cs:27-31, 61-103` | 避免每次铭牌刷新三重服务查询（行 27）；防每帧重试 IO（行 99） |
| 分裂门控年度缓存 | `VanillaSplitGate` 按国按年缓存「是否放行分裂」，AI 行为每 tick 调也不做 O(国²) | `Scripts/Adapters/SplitEventsPatch.cs` 同文件 `CityMakeOwnKingdomPatch.cs:78-131` | 注释：`IsMandateHolder` 是全王国实时扫描，不缓存=每帧 O(国²)（行 79-80） |
| 入口检查年度缓存 | `OfficeManager._lastScanYear`、`KejuManager._lastKejuYear`、`PersonHistoryManager._lastScanYear`、`RegimeManager._lastCheckYear`、`FactionPoliticsManager` 去重 | 各文件 | 防年度系统被多次调用重复执行 |
| 国君集合预构建 | `PersonHistoryManager.OnGlobalYear` 先建 `HashSet<Actor> kings` 再扫 unit | `Scripts/Domain/PersonHistoryManager.cs:143-163` | 原每新 unit 遍历全部王国，万级 unit × 60 国（行 145-146） |
| 门第速查表 | `OfficeManager.BuildPedigreeMap` 每国每年一次构建，避免每候选遍历家族成员链 | `Scripts/Domain/OfficeManager.cs:751-753, 812-823` | — |
| 名单/热路径去重 | `Purposes` 字典、`_warnedPolicyFailures` 去重告警、`LogRateLimited` 限频、`_stats` 等 | `PolicyManager.cs:1188-1191, 1201-1206` | 实测单局 53 年 570+ 条同义告警淹没真故障（行 1202-1203） |
| 插桩 2MB 上限 | `ZhuluTrace.Write`、`RegimeManager` power_trace 超 2MB 停写 | `Scripts/Core/ZhuluTrace.cs:13-35`；`RegimeManager.cs:375-395` | 防无限膨胀 |
| 虚拟列表 | `ZhuluVirtualList<T>` 行高固定，只实例化可见区±1 行，滚出即 `Destroy`（非池化） | `Scripts/UI/ZhuluVirtualList.cs:8-96` | 「任意条数下同时存活对象 ≈ 可见行数+2」（行 13） |
| 文字/贴图注入去重 | `ZhuluSpriteInjector.TryInject` 进程内 `HashSet` 去重，避免重复 `addSprite` 抛键冲突 | `Scripts/Assets/ZhuluSpriteInjector.cs:8-50` | 审计：全量注入后又被特质/身份/王族各注入一遍，单局 ~44 次重复键异常（行 11-17） |

### 8.3 并发与外部 IO

- 唯一真正的后台线程来自 LLM 服务：`LlmEmperorService` 注释写明「线程模型：Enqueue 在主线程；后台线程只做 HTTP 与解析；写 Store 只在 Pump（主线程）」（`Scripts/Interop/LlmEmperorService.cs:70-74`）。串行执行（同时只允许 1 个在途请求，避免撞 RPM），用 `_lock` 保护 `_queue/_completed/_inflightOrQueued`，`Interlocked.CompareExchange` 判定 worker 是否在跑，`Main.Update` 每帧 `Pump()`（`Scripts/Main.cs:133`）。
- `ModifierPipeline` 的跨线程读取（见上表）是唯一需要兼容「游戏内部多线程调用」的组件；其余单例的状态假设只在主线程读写。
- 存档 IO：gzip 压缩（默认开）把单档 543–767KB JSON 压到约 1/8（`Scripts/Persistence/ZhuluSnapshotCodec.cs:11-13`）；原子写 `.tmp` + `File.Replace`（失败回退删除+移动）；三代备份（`.bak.1/.bak.2/.bak` 轮转，`Scripts/Persistence/ZhuluSaveCore.cs:89-158`）。

### 8.4 已知性能债与风险点 [归纳]

1. **全量年度遍历单位**：`IdentityClassifier.OnKingdomYear`、`KejuManager.RunLevelKeju`、`PersonHistoryManager.OnGlobalYear`、`OfficialRatingManager` 评分等每年会对全图所有 `Actor` 做多次线性扫描与字符串比较；在万人级大图上可能成为年度尖峰主要来源（`IdentityClassifier.cs:151-157`、`KejuManager.cs:554-578`）——虽有 4ms 按国分帧，但单国若单位极多仍可能超过 8 国上限的时间预算（单国处理不可抢占，`ZhuluYearDriverPatch.cs:84-101` 只在国与国之间检查预算）。
2. **O(国²) / 重复扫描**：`ZhuluWarService.TickTotalWarAI` 对每个未交战王国嵌套遍历所有王国检查 `CanTotalWar`，其中 `CountPastWars` 每次遍历世界史册（`ZhuluWarService.cs:323-372, 299-320`）；`GetMandateHolderId()` 每次实时扫描全王国（作者有意为之，`OrthodoxMandateManager.cs:42-43`），而多个 `IsMandateHolderForKingdom` 调用点分散在各系统。
3. **零分配承诺不完整**：`ZhuluBenchmark.Measure` 不分配，但大量 `foreach` + LINQ（`FactionPoliticsManager`、`KejuManager`）与每帧 `CaptureWorldSnapshot` 类方法会分配[推断]。
4. **`ModifierPipeline.Priority` 未被使用**：注释写了 Priority 默认 100，但聚合只按加/乘求和，没有消费优先级；若未来需要「高优先级覆盖低优先级」需重新设计 [归纳]。
5. **无 GPU/并行模拟**：所有模拟逻辑仍是单线程，瓶颈在宿主主线程；作者选择「少做、分摊、缓存」而非并行化，这对 Mod 场景是合理的（无法改宿主引擎）。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 快照 v5 存档流程

- **保存**（`Scripts/Adapters/ZhuluSavePatch.cs:102-121` → `Scripts/Persistence/ZhuluSaveCore.cs:55-86`）：`SaveManager.saveWorldToDirectory` 的 Prefix 先 `TickAuthority()` 捕获改名，再 `ZhuluSaveCore.Save(pFolder)`：
  1. `EnsureSchemaRegistered()` 幂等注册 25 个分区（见 §14 关于自检期望 23 的漂移）；
  2. `CollectAllV5()` 遍历注册表调用 `CaptureStates()`；任一分区异常：`StrictSave`（默认 true）→ 抛 `ZhuluSaveBlockedException` 从 Harmony Prefix 上抛，**阻止本次游戏存档**（注释：「快照与游戏档不一致的残缺档比存不了更糟」，行 50-54、306-324）；关闭则记日志继续；
  3. `ZhuluSnapshotV5.Serialize()`（Newtonsoft，`Formatting.Indented`，`Scripts/Persistence/ZhuluSnapshotV5.cs:26-29`）；
  4. 原子写 `.runtime/zhulu_snapshot.json`，再轮转存档目录的三代备份后原子写 `<saveFolder>/zhulu_snapshot.json`（`ZhuluSaveCore.cs:64-73, 89-158`）；
  5. 编码：`SnapshotGzip` 默认开 → `GZipStream(CompressionLevel.Optimal)`；读取端按魔数 `1F 8B` 自动识别 gzip/纯文本，不依赖扩展名或配置（`Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60, 14-20`）。
- **读档**（`loadWorld` Postfix → `LoadWorld_Postfix`，`ZhuluSavePatch.cs:126-143` → `ZhuluSaveCore.cs:164-242`）：
  1. `TryReadRawSnapshot` 回退链：主文件 → `.bak.1` → `.bak.2` → 旧版 `.bak`，逐个尝试解码（行 326-351）；
  2. 版本检查：`Version < 5` → 记 Error、`ResetAllSystems()`、按新世界初始化（本版本不再支持旧格式读取，`ZhuluSnapshotV5.cs:8-9`；`ZhuluSaveCore.cs:174-184`）；
  3. 无有效快照 → 干净初始化（行 188-198）；
  4. `world_id` 校验防串档（宿主 `MapStats.custom_data` vs 快照），不一致 → 拒绝恢复（行 200-209）；
  5. 快照 `WorldId` 为空 → 判新世界初始化漏跑 → `NewWorld()` + 补建 4 党空壳（行 211-221）；
  6. `ZhuluSaveSchema.RestoreAll(snap)`：跳过缺失分区；用 `JToken.FromObject(raw)` + `MakeGenericType(Dictionary<string,TState>)` + `token.ToObject(...)` 显式转回强类型（不依赖 `$type` 内嵌类型名）；单分区失败仅 Error 并跳过（`Scripts/Persistence/ZhuluSaveSchema.cs:112-132`）；
  7. 写回运行时工作副本、`LlmEmperorService.ResetForNewWorld()`、`ZhuluYearDriverPatch.ResetYear()`、`ZhuluChineseNameService.ResetPersonNameSeed()`、`TraitManager.ResetFallenBaseline()`、标记 `_pendingNameSync=true` 等世界就绪后同步国名（`ZhuluSaveCore.cs:223-236`；`ZhuluSavePatch.cs:131-137`）。
- **新世界**：`NewWorld()` 生成新 GUID、写宿主 `zlr_world_id`、`ResetAllSystems()`（24 个系统逐一重置，`ZhuluSaveCore.cs:373-403`）、`FactionManager.ResetForNewWorld/ResetNewWorld` 标志、删除 `.runtime` 残留快照（行 245-263）。
- **重置时序 bug 的痕迹**：注释记录「ResetRuntime 不重置 `_lastMandateCalcYear` 导致读更早年份档后天命永不结算」（`OrthodoxMandateManager.cs:1982-1985`）；`FactionPolitics` 的 `_freshWorld` 硬门曾把旧档党争整链静默，后改为「有党派即运行」（`FactionPoliticsManager.cs:359-360`）。
- **读档时序**：`loadWorld` 触发时 `World.world` 仍是旧世界；`finishMakingWorld` 启动时也触发；因此「读档后国名同步」用 `_pendingNameSync` 推迟（`ZhuluSavePatch.cs:20-29, 146-158, 185-217`）。

### 9.2 数据驱动与 Mod 配置

- **玩家开关 `Configs/FeatureFlags.json`**：30 行、29 个键（`FeatureFlags.json`），由 `ZhuluConfig.Load()` 逐行解析（不依赖 JSON 库：找 `:` 切 key/value，`bool.TryParse`、`int.TryParse` 加范围 `Mathf.Clamp`），未知键忽略、缺失保默认（`Scripts/Core/ZhuluConfig.cs:100-146`）；`Save()` 整体重写并保留全部字段（行 149-193）。代码默认与 JSON 存在差异：`abdication_enabled` 代码默认 `true`（`ZhuluConfig.cs:40`）而 `FeatureFlags.json` 为 `false`；`mandate_tick_interval` 代码默认 10 而 JSON 为 5；`keju_interval_years` 代码默认 5（JSON 5）。
- **NML ModConfig**：`default_config.json` 定义 `SplitEventsEnabled` SWITCH（默认 `false`），回调 `ZhuluRebuild.Core.ZhuluModConfig:SetSplitEventsEnabled`；`ZhuluModConfig.Initialize(GetConfig())` 在 `OnModLoad` 同步（`Scripts/Main.cs:53-58`；`Scripts/Core/ZhuluModConfig.cs:20-48`）。但代码字段注释写「阶段2L：默认开启（用户要求全开）」且初始值 `= true`（`ZhuluModConfig.cs:17`），而类注释写「默认 false（禁用）」——**同一文件内默认值口径自相矛盾**，实际以 `default_config.json` 的 `false` 覆盖为准 [归纳]。
- **JSON 数据文件**：
  - `Configs/Policies.json`（31 条）—— `PolicyManager` 用 `JsonUtility.FromJson<PolicyJsonWrapper>("{\"items\":" + json + "}")` 解析，按 id 覆盖内置定义（见 §5.3）。字段：id/category/categoryTitle/officeId/officeTitle/title/summary/buff/tradeoff/channel/baseValue/tradeoffChannel/tradeoffValue/upkeepPct/requiresMandate/mandateThreshold/minTier（`PolicyManager.cs:175-205`）。
  - `Configs/Traits.json`（10 个特质：id/name/description/positive/stats/condition）——注意 `TraitManager.RegisterAll` 代码里硬编码注册并写 `TraitStats`（`TraitManager.cs:315-330`），JSON 里的 `condition` 字段（如 `king_stability_high`）在 `TraitManager` 中未见读取 [归纳]——属于「数据副本/设计表」，真正生效的是代码。
  - `Configs/Offices.json`（`tiers`：zi/bo/hou/gong… 的 name/minCities/maxCities/kingTitle/systemName/seats/titles/titlesShort）——`OfficeManager` 内有同名硬编码逻辑（`GetExpectedSeats`、`GetOfficeTitle`、`GetLocalSeats`，`OfficeManager.cs:73-186`），未检索到 `Offices.json` 读取点→**疑似未接线或仅文档用** [归纳]（见 §14）。
  - `Configs/EraNames.json`（623 行）：`年号池` + `年号1/2/3` + 年号场1/2 + `美谥/恶谥/美庙号/恶庙号`。`EraNameService.EnsureLoaded` 用简单引号行解析，并**排除分类名与单字**（少于 2 字的谥字不入年号池，行 37-51）。
  - `Configs/ChineseNames.json`（1,917 行）：`surnames`（433 行）、`compoundSurnames`、`maleGiven/femaleGiven/neutralGiven`、`maleNameFirst/Second`、`cityPrefixes/Stems/Suffixes`、`ancientCityNames`、`realmNames`、`clanSuffixes/clanJunwang`、`allianceSuffixes`、`cultureRoots/Suffixes/Names` 等；由 `ZhuluChineseNameConfig` 的 `JsonUtility.FromJson` 加载（`Scripts/Naming/ZhuluChineseNameService.cs:165-182`）。
  - `Configs/NamingExempt.json`：外部 mod 命名豁免前缀列表（`enabled` + `exempt_traits`，含 `*` 前缀匹配支持）；加载用 Newtonsoft JObject；注意 `IsEligibleActor` 中调用该豁免的分支已被注释掉（`ZhuluChineseNameService.cs:189-193`），`IsExternallyGoverned` 保留备用；且旧实现因在 `Actor.getName` 热路径做 23 前缀 × ~62 次编号枚举的 `hasTrait`（≈1400 次/调用）导致卡顿，现改为遍历单位自身少量特质逐条 `StartsWith`（行 206-233）。
  - `Configs/UiLayout.json`：版式比例参数（窗口安全宽高 0.8、总览左右 0.55/0.45、官制卡 3 列 2 行等）——未检索到消费点，疑似 UI 常量表 [归纳]。
  - `Locales/zh.json`：窗口标题/说明，与 `ZhuluBootstrap.RegisterLocaleTooltips` 中的 `LM.AddToCurrentLocale` 硬编码并存（`Scripts/Core/ZhuluBootstrap.cs:52-192`）。
- **Mod 加载方式**：`mod.json` 声明 `Dependencies: []`、`OptionalDependencies: []`、`IncompatibleWith: []`、`targetGameBuild: 549`，源码模式由 NML 本地编译；`Tests/` 被 `ZhuluRebuild.csproj:80` 排除，不会被 NML 编译进 Mod（`Tests/ZhuluRebuild.Tests.csproj` 注释）。
- **配置/密钥脱敏**：`.runtime/llm.json` 存 AI 配置；`LlmConfigStore.MaskKey` 只显示前 4 位（`Scripts/Interop/LlmConfigStore.cs:170-171`）；README 称「API Key 只保存在你自己电脑的 `.runtime/llm.json`，Mod 不上传任何数据」——代码中确认只向用户配置的 `Endpoint` 发请求（`HTTP` 客户端），无其他出站逻辑 [归纳]。

### 9.3 数据迁移与版本策略

- v4→v5 采用**硬切**：`Version < 5` 不再支持读取，按新世界初始化（`ZhuluSaveCore.cs:174-184`）。作者在 `ZhuluSnapshotV5.cs:8-9` 明言「本版本不承担旧档迁移——设计稿 §2.5」。
- 分区内部字段向前兼容：新字段在旧数据缺失时给默认值（如 `OfficeAppointmentRecord.OfficeType` 空→central；`EmperorRecord` 的 `ef.Length > N` 逐段解析，`OrthodoxMandateManager.cs:2114-2145`；`PersonHistoryManager.MigrateCategory` 按关键词把旧六类迁到逐鹿六类，行 274-297）。
- 旧版竖线协议仍作为 Orthodox/Nomadic/Chronicle 三个分区的内部载荷：`OrthodoxState{History: string, Data: Dictionary<string,string>}`（`OrthodoxMandateManager.cs:1896-1920`），注释写明「B5 Orthodox 拆分时将随卷轴协议一并退役」。
- `ResetAllSystems` 清单与注册清单并非完全同步（例如新增的 LLM Store 有 `Clear()`，在 `ResetAllSystems` 行 400-401 有；但 `ClanMemberCapEnforcer`、`KinshipTracker`、`OfficialRatingManager` 无状态无需重置）[归纳]。

## 10. 表现层与交互/网络

### 10.1 窗口注册与入口

- `Main.OnModLoad` 调 `ZhuluBootstrap.RegisterWindows()`（`Scripts/Core/ZhuluBootstrap.cs:195-216`）：用 NML `WindowCreator.CreateEmptyWindow(windowId, windowId)` 创建 13 个空窗，再 `AddComponent<XxxWindow>()` + `Initialize()`；每个窗口独立 `try/catch`「已隔离」（行 233-249）。13 个窗口 ID 常量在 `Scripts/Main.cs:23-36`：`zl_world_overview_window`、`zl_world_wars_window`、`zl_world_chronicle_window`、`zl_settings_window`、`zl_mandate_window`、`zl_person_history_window`、`zl_keju_window`、`zl_faction_window`、`zl_family_window`、`zl_lineage_window`、`zl_llm_window`、`zl_clan_events_window`、`zl_manual_window`、`zl_civilization_window`（实为 14 个 ID，注释称 13 个；`person_history` 与 `clan_events` 等由补丁/侧栏另行打开 [归纳]）。
- 神力栏入口：`TabManager.CreateTab("ZhuluRebuild", "逐鹿", "架空古代政治朝政模拟", tabIcon)`，随后 `tab.SetLayout(new List<string>{ "overview","war","history","mandate","civilization","manual","settings","llm" })`（`ZhuluBootstrap.cs:310-313`）。**注释警告：`SetLayout` 是显式白名单，`AddPowerButton` 加的按钮若不在列表就不显示；新增「llm」时漏加会表现为「代码没错但按钮不出现」**（行 311-312）。按钮点击 → `UiRouter.NavigateTo(...)` + `ScrollWindow.showWindow(id)`（如 `OnLlmClick` 注释：「`Show()` 只负责重建内容，真正把窗口显示出来的是 `showWindow`」，行 401-411）。
- 王国窗口侧栏：`KingdomWindowTabsPatch` 在 `KingdomWindow.showStatsRows` Postfix 里向窗口挂 `zl_right_side`（VerticalLayoutGroup），创建 8 个按钮（国势/官制/国策/邦交/史册/科举或选贤/党争/谱牒），每次刷新 `RebindButtonEvents` 重绑 onClick（`Scripts/Adapters/KingdomWindowTabsPatch.cs:18-150`）。单位窗口的「个人史册」入口由 `UnitWindowPersonHistoryPatch` 注入；氏族窗口的家族入口由 `ClanWindowFamilyPatch` 注入。
- 地图铭牌：`NameplateTierPatch` 只改 `NameplateText.showTextKingdom` 的最终显示文本并复用 `_icon_special` 槽位盖章爵位贴图，不改 `Kingdom.data.name`（`Scripts/Adapters/NameplateTierPatch.cs:11-16, 127+`），且用 `ConditionalWeakTable` 处理池化铭牌的回收。
- 原生 tooltip/图标：`ZhuluRawTooltip.Init()` 注册动态文本；特质/身份图标通过 `SpriteTextureLoader.addSprite` 注入到游戏贴图缓存，使原生角色面板也能显示自绘图标（`TraitManager.cs:225-260`；`IdentityClassifier.cs:95-137`）；另用 Harmony 覆盖 `BaseUnlockableAsset.getSprite` 作为决定性兜底（`TraitManager.cs:266-297`）。

### 10.2 UI 架构与模式

- **骨架基类 `ZhuluScrollWindowBase`**（`Scripts/UI/ZhuluScrollWindowBase.cs:16-150`）：子类只提供 `WindowTitle/WindowWidth/WindowHeight/TitleColor/PlaqueWidth/ContentTopBand/WantsScrollbar/ContentBottomBand` 与 `BuildContent()`；基类统一完成：隐藏原版 tabs 与标题（旧 ScrollView 不能 Destroy——`resetScroll` 会崩，只停用）、背景定尺寸、停用原生 Scroll View、关钮回调位置、返回钮、9-slice 牌匾 + 拖拽双击复位、`RectMask2D` 滚动区（注释：透明 Mask 会裁光内容是历史踩坑）、`VerticalLayoutGroup + ContentSizeFitter` 内容流、可选滚动条。`ZhuluSettingsWindow/ZhuluManualWindow/ZhuluKejuWindow/...` 均继承它。
- **懒构建**：多个窗口注释「`Initialize` 不构建（Canvas 未就绪会偏左）；首次 `OnEnable` 构建，之后只刷内容」（`Scripts/UI/Windows/ZhuluChronicleWindow.cs:14-16`；`ZhuluSettingsWindow.cs:15-17, 41-46`）。
- **虚拟列表**：`ZhuluVirtualList<T>`（见 §8.2）用于长列表（战争/史册等），按滚动位置 `first/last = floor/ceil(scrollY/rowH) ± 1` 增删行。
- **ViewModel 只读投影 + 可解释文案**：`KingdomStateVm.CreateFromAdapterOrMock`（`Scripts/Presentation/ViewModels/KingdomStateVm.cs:46-177`）从 `WorldBoxReadOnlyAdapter` 取事实，聚合爵位/权力/天命/稳定/财政五张 `StateCardVm`（`Title/GradeLabel/NumericDisplay/Trend/MainReason/DetailedFormula`，行 10-18），每张卡带「详细公式」文本（如国库卡 `岁入 = 人口 × 税率 × 户部官效 (x{...}) · 军费 = 常备兵饷 + 战时加成（每场战争，至多3场）`，行 87-88）。游牧国明确走 `NomadicMandateManager` 数据（修复「游牧国恒显 50 分」误用东方天命，行 189-193）。取不到数据时返回 `CreateMockSample` 占位，不抛异常（行 51-54、231-292）。
- **样式与工具**：`ZhuluUIStyle` 提供色板（`Hex.Imperial/Warn/Azure/Muted/Vermilion/Negative…`）、字号、9-slice 辅助、`ReplaceCloseButton`、W13 兜底底色（注释：无 sprite 的 Image 会渲染纯白矩形，是顶部白横条根因，行 179）；`ZhuluWidgets` 提供卡片/按钮/分隔线等；`ZhuluWindowDrag`、`ZhuluTreePanZoom`（谱牒平移缩放）、`ZhuluAvatar`、`ZhuluRawTooltip`。
- **本地化**：窗口标题/描述与全部自定义特质名称通过 `LM.AddToCurrentLocale` 在启动时写入当前语言（`ZhuluBootstrap.cs:52-192`），另有 `Locales/zh.json` 与其重叠；从代码注释看曾出现「缺注册会显示英文 id——爵位教训」（行 119、133）。

### 10.3 交互中的「即点即算」与错误可见性

- 政策/官制窗口操作直接调用 `PolicyManager.Instance.IssuePolicy(..., isPlayer: true)` 等 Domain API；失败原因通过 `WorldTip.showNow(..., "#f73939")` 给玩家可见提示（如体制专属门提示「乃草原体制之政，农耕国家不可颁行」，`PolicyManager.cs:1157-1174`），缺失主持官与国用不足则按 `国:政策` 去重告警并在 UI 上走提示（玩家模式的国用不足「不弹窗，史册已记」，行 1207-1210）。
- 名人/君主窗口使用 `ShiCandidateProvider`、`EmperorTrackSampler`、`LlmCommentStore` 展示谥号/庙号/轨迹/AI 评语状态（`LlmAiStatus{None, Queued, Done, Failed}` 四态，`Scripts/Interop/LlmEmperorService.cs:22-28`、`AiStatusOf` 行 158-170），`LastRejectReason/LastError` 让「点了没反应」变成可见原因（行 172-176）。
- **网络**：无多人同步、无联网玩法；唯一网络是可选 LLM HTTP（见下）。

### 10.4 AI 史官（Interop）——可选的生成式叙事层

- **三协议**：`LlmProtocolKind{ChatCompletions, AnthropicMessages, Responses}`（`Scripts/Interop/LlmProtocol.cs:9-14`）；`ILlmProtocol` 纯函数接口 `BuildPath/BuildHeaders/BuildBody/ExtractText/ExtractError/ExtractFinishReason`（行 32-48）；`ChatCompletionsProtocol` 自动补 `/v1/chat/completions`、空密钥不发 `Authorization`（支持本地 vLLM/Ollama）、不传 `max_tokens` 规避推理模型把额度烧在 reasoning 上（行 66-100 注释）；`LlmResponseValidator` 校验模型输出（只能从候选集选字，`shift` ∈ {−1,0,+1}）。
- **调用策略**：`LlmClient.Call`（`Scripts/Interop/LlmClient.cs:96-...`）对 `LlmFailureKind` 分类：429/超时/5xx 可重试（退避由 `LlmRetryPolicy.MaxAttempts` 控制），401/403 立即熔断且不重试（「无脑重试只会加速封号」，行 59-64；`LlmCircuitBreaker` 行 39-55），400/解析失败不重试；永不向调用方抛异常，全部转为 `LlmCallResult{Success, Text, Failure, Error, Attempts}`。
- **服务队列**：`LlmEmperorService` 幂等键去重、每局请求上限 `MaxRequestsPerGame=100`（`LlmConfig.MaxRequestsPerGame`，`LlmEmperorService.cs:18`）、熔断中直接拒绝且不消耗额度（行 231-237）、`force` 手动重写、`AutoStartWorker=false` 时同步执行便于单测；结果在主线程 `Pump()` 写 `LlmCommentStore`（快照分区 `llm_comments`）并触发 `OnCommentApplied`，由 `OrthodoxMandateManager.HandleAiCommentApplied` 回写谥字/庙号到帝王记录（`ZhuluBootstrap.cs:218-231`；`OrthodoxMandateManager.cs:1043-1058`）。
- **提示词工程原则**：`LlmPromptBuilder` 注释两条原则「只给事实不给结论」「候选集由我们给，模型只能在其中选」（`Scripts/Interop/LlmPromptBuilder.cs:8-13`）；`CommentStyles` 十种笔法（颂体/贬体/白描/问答/咏叹/直陈留白/白话夹古/对照/悲悯/曲笔）+ 门控（颂体仅美谥、贬体仅恶/悯），按皇帝键 `StableHash32` 确定性选取；三体反差示例避免模型仿「褒—然—贬—叹」八股；系统提示明令「只用给定事实，不得新增任何事实性事件或数字」「不得复述谥号庙号本身」（行 95-124）。`PickStyleOf` 见行 73-89。
- **轨迹与断代史**：`EmperorTrackSampler` 采在位轨迹并抽稀到 ≤8 点喂给模型；`ChronicleDigestInterval`（默认 100 年）触发 `TryDigestChronicle`，结果存 `LlmChronicleStore`（快照分区 `llm_chronicles`）；「极盛 N 年」由 `RefreshPeakYear` 计算（`OrthodoxMandateManager.cs:1098`）。注释承认「模型输出非确定，必须落快照，否则读档重请求会让历史评语翻变」（`ZhuluSaveCore.cs:298-302`）——**这是把非确定性 LLM 输出纳入确定性存档体系的正确做法**。
- **隐私与降级**：开关未启用时不入队；无 Key 走本地模板（README 称「不接入也能玩」，代码中 `OrthodoxMandateManager` 的谥法/史评逻辑确实内置本地模板 `PosthumousNameGenerator`/`BuildFallbackDigest`，LLM 是异步增强 [归纳]）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

以下按 Must / Should / Nice 分组；每条给出机制、理由、落地要点、来源锚点与适配代价。

### Must（不做就会在「长线模拟 + 可维护性」上翻车）

1. **统一补丁/扩展登记表 + 运行期屏蔽 + 启动自检**
   - 为什么：外部宿主（或引擎内部热路径）的补丁失败往往静默；逐鹿的 F1 改名补丁因参数个数写错潜伏一年（`ZhuluPatchRegistry.cs:13-23`），补丁登记与 `Harmony.GetPatchInfo` 回查是两次纠偏。
   - 落地要点：`Registry{BuildEntries() → BuildPlan(maskFile) → InstallAll(隔离 try/catch → InstallReport)}`；每个条目有稳定 `Id` 与 `Purpose`；`tests` 断言「每个补丁类都已登记、Id 唯一、手工项数量固定」；启动时对关键方法做 `EXISTS/PATCHED/UNPATCHED` 报告。
   - 锚点：`Scripts/Core/ZhuluPatchRegistry.cs:56-109, 136-180, 236-298`；`Scripts/Core/ZhuluCompatibilityReport.cs:29-129, 211-233`；`Tests/PatchRegistryTests.cs`。
   - 代价：约 400 行治理代码与一份要同步维护的用途表；好处是线上二分定位不改代码。

2. **「跨年事件」统一时钟 + 分帧双停止队列（同 key 合并）**
   - 为什么：年度系统若直接挂在跨年帧会形成尖峰；用 Queue 会因跨年残留重复结算。
   - 落地要点：`Dictionary<id, Entity>` 作待办队列（覆盖即合并）；每帧 `Stopwatch` 预算 + 件数上限双停止；全局系统拆 5 阶段在低频定时器上分批；`YearChanged` 事件广播给 UI；年份回退=世界切换信号。
   - 锚点：`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-29, 73-102, 106-149, 211-275`；`Scripts/Core/ZhuluYearEvents.cs:13-47`；`Scripts/Main.cs:125-184`。
   - 代价：系统必须写成「幂等、可跨帧补完」；需要 `_pendingYear` 语义避免跨年混算。

3. **单一数值修正管道（加算/乘算语义 + 通道常量 + 并发安全读快照）**
   - 为什么：散落各处的 `result *= 1.1f` 会叠乘爆炸、排查困难；热路径高频求值需要 O(1)。
   - 落地要点：`ModifierPlan{SourceId, Target, Channel, Additive, Multiplicative}`；`result=(base+ΣAdd)×ΠMult`；按 (通道,目标) 聚合的写时复制快照（锁内构建 + `volatile dirty` + 引用原子发布）；加算/乘算通道清单；`Suspended` 作软回滚；年度清理已死目标。
   - 锚点：`Scripts/Gameplay/ModifierPipeline.cs:7-17, 48-102, 163-217`；`Scripts/Gameplay/ModifierChannels.cs:8-52`；`Tests/ModifierPipelineEquivalenceTests.cs`（等价性 + 并发守护）。
   - 代价：需要「缓存失效点」纪律（每次写列表都 `InvalidateAgg`），否则读到旧值且难复现——因此必须配等价性测试。

4. **全量快照存档 + 注册表分区 + 世界 ID 防串档 + 原子写与多代备份**
   - 为什么：复杂 Mod 状态分散，宿主 `custom_data` 的读档时序不可靠；单文件损坏/断电需可回退。
   - 落地要点：`ISnapshotSection<TState>{SectionName, CaptureStates(), ApplyStates(dict)}`；`SaveCore` 注册表驱动；`Version` 字段硬切旧版；缺失分区跳过、损坏隔离；`world_id` 双写（快照+宿主 `custom_data`）；`.tmp` + `File.Replace` + 3 代 `.bak`；按魔数识别 gzip；`StrictSave` 失败即抛阻断保存。
   - 锚点：`Scripts/Persistence/ZhuluSaveSchema.cs:25-39, 67-132`；`Scripts/Persistence/ZhuluSaveCore.cs:55-158, 164-242, 271-369, 407-444`；`Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60`；`Scripts/Adapters/ZhuluSavePatch.cs:32-93`。
   - 代价：不可无损兼容旧档（v4→v5 硬切）；每次保存要收集全部分区（作者用 gzip 与 `.runtime` 副本缓解）。

5. **数值/规则可解释、纯函数化、可单测**
   - 为什么：长线模拟的平衡靠迭代，纯函数 + 常量集中 + 解释文本使调参可追踪。
   - 落地要点：把公式抽成 `static` 纯函数并返回 `(score, grade)` 或带 `Reason` 的结构（`NoHeirDecision`、`WarScoreRules`、`OfficialRatingManager`、`EmperorTrackSampler`、`ShiCandidateProvider`）；界面每张卡带 `MainReason/DetailedFormula`；把 `[自述]` 的标定数据与目标分布写进注释；用零依赖控制台测试运行器守护。
   - 锚点：`Scripts/Domain/NoHeirResolver.cs:46-167`；`Scripts/Domain/WarScoreRules.cs:11-71`；`Scripts/Domain/OfficialRatingManager.cs:163-268`；`Scripts/Domain/EmperorTrackSampler.cs:35-166`；`Tests/TestRunner.cs:38-90`；`Tests/DomainTests.cs`。
   - 代价：纯函数需要输入结构（`NoHeirInput/EmperorFacts`）与适配采样，代码量增加；测试工程需要引用宿主 DLL 或抽象掉 Unity 类型（逐鹿用 net10 测试工程吃 net48 主工程，`Tests/ZhuluRebuild.Tests.csproj:19-20`）。

### Should（显著提升质量/可维护性）

6. **确定性哈希骰替代全局随机（关键结算用）**：`DeterministicRandom.Roll01(seedA, year, salt)` 用 FNV-1a 32 位 + 黄金比例终混，返回 24 位定点 `[0,1)`；同输入恒同输出，防 SL、回放一致、零共享状态（`Scripts/Core/DeterministicRandom.cs:13-66`）。自研中把「读档重掷可刷结果」的概率点（考试、战争白和、政变判定）改用确定性骰；风味事件可保留全局随机。代价：种子必须稳定（不能用易变对象哈希）。
7. **可回滚开关（Rollback Flag）**：每个高风险优化都保留旧路径并配开关（`modifier_cache_enabled`、`snapshot_gzip`、`naming_manual_rename_capture`、`no_heir_resolution`、`abdication_enabled`），并写「回滚开关契约」测试（`Tests/FeatureFlagRoundtripTests.cs`）。适合自研也适合 Mod 线上排障；代价是旧代码要保留一段时间。
8. **双体制「数值同构、称谓风味分流」**：东方/游牧用同一套国力点、爵位阈值、官席数量、科举数值、国策效果与党争机制，只替换 `tierId` 表、称号、事件文本与少量数值覆盖；由 `KingdomCivilizationService` 单一权威决定走哪条表（`KingdomCivilizationService.cs:60-96`；`ZhuluTierService.cs:180-190`；`FactionManager.DefaultStanceByType`）。优点：两套文化共享平衡；代价：需要「体制切换」的清晰边界（仅叛乱转正/篡位可重绑）。
9. **年度事件总线 + 分片/虚拟列表的 UI 解耦**：UI 不在 Update 里比年份，而是 `OnEnable` 订阅 `YearChanged`、`OnDisable` 退订；长列表用 `ZhuluVirtualList<T>`（`Scripts/Core/ZhuluYearEvents.cs`；`Scripts/UI/ZhuluVirtualList.cs`）。自研引擎里同样应把 UI 刷新与模拟时间解耦。
10. **把非确定性外部服务（LLM）隔离为后台任务 + 主线程落库 + 快照持久化**：队列/串行/熔断/额度/去重键；结果必须入档，否则读档翻变；提示词限制候选集 + 事实约束 + 确定性文风（`LlmEmperorService.cs:70-260`；`LlmClient.cs:39-160`；`LlmPromptBuilder.cs:22-124`；`LlmCommentStore.cs`）。自研若接生成式文本，照此模式可避免存档不确定与 API 费用失控。
11. **对外稳定门面（Interop Facade）与契约测试**：把下游依赖的私有字段收敛为版本化只读 API（`ZhuluInterop.ApiVersion`），并用测试按下游反射方式守护（`Scripts/Interop/ZhuluInterop.cs:7-31`；`Tests/InteropContractTests.cs`）。自研引擎做 Mod API 时值得照搬。

### Nice（锦上添花）

12. **「运行日志分级 + 限频 + 永不外抛」基础设施**：`LogRateLimited(key, msg, interval)`、`ZhuluGuard.Run/Get`、`ZhuluContext.Emit` 吞掉日志通道自身异常（`Scripts/Core/ZhuluContext.cs:35-79`；`Scripts/Core/ZhuluGuard.cs:16-43`）。
13. **插桩 CSV（`.runtime/*_trace.csv`，2MB 停写）用于平衡数据回收**：`RegimeManager` 的 `power_trace.csv` 记录 `year,kingdom,power,target,newpower,why`（`RegimeManager.cs:373-395`）；`ZhuluTrace` 供 `war_trace/faction_trace`。
14. **资源注入去重器 + 懒加载贴图缓存**：`ZhuluSpriteInjector.TryInject`、`ZhuluAssetLoader.GetSprite` 缓存失败占位（`Scripts/Assets/*.cs`）。
15. **史册「永久/重要/小事件」分层裁剪**：25 年维护桶 + 分桶抽样 + 亡国归档，保证长局史册不爆且主干不丢（`Scripts/Domain/ChronicleManager.cs:159-214`）。
16. **图表化/可解释的政体与财政卡片**：`KingdomStateVm` 的 `DetailedFormula`、`TreasuryReport.Balance` 分解式展示（`KingdomStateVm.cs:77-108`）。

### 不建议照抄（详见 §12）

- 用宿主 `custom_data` 作为复杂状态的权威源并把整段历史序列化成竖线串；
- 一个 2,951 行的「上帝类」管理器（`OrthodoxMandateManager`）与大量字符串 key 拼接的状态（`zlr_*` 键散落）；
- 全库大面积 `catch {}` 静默（作者自己统计约 570 处，`Scripts/Core/ZhuluGuard.cs:7`）；
- 依赖 `AccessTools.Method(Type, "name")` 不校验签名、不校验返回类型的补丁写法（若不配回查机制）；
- 把设计文档/数据表（如 `Traits.json` 的 `condition`、`Offices.json`、`UiLayout.json`）留在仓库却未接线，容易造成「以为改了生效」的错觉 [归纳]。

## 12. 避坑、失败教训与未竟之处

以下每条都来自仓库内的真实注释或代码行为，带锚点；作者在注释里保留了相当完整的「事故档案」，这是本项目除架构外最有价值的资产。

### 12.1 被否/踩坑的架构路线（带证据）

1. **「custom_data 是权威存储、快照只是缓存」→ 被否**：旧 v2 注释「不再依赖王国 custom_data（其读档时序不可靠——曾致天命消失/串档）」（`Scripts/Persistence/ZhuluSnapshot.cs:13-16`）；`ZhuluSaveCore.cs:10-14` 称「快照文件为唯一权威源，读档同步恢复（零等待、零 custom_data 依赖）」。玩家派系状态甚至曾错误落盘到 mods 共享根目录（`PlayerFactionConfig.json`），造成跨存档污染，现改为只读检测+告警不删除（`Scripts/Core/ZhuluBootstrap.cs:22-49`）。
2. **竖线串（`a|b|c`）逐字段拼装作为主存档格式 → 被 v5 分区模型取代**：`ZhuluSnapshotV5.cs:5-9` 与 `ZhuluSaveSchema.cs:10-22` 明确「状态即类型——每系统声明强类型 State POCO（属性名即 JSON 键），竖线位置协议物理消失」；但 Orthodox/Nomadic/Chronicle 三区仍在内部保留旧协议（`OrthodoxState.History` 注释「scroll protocol kept verbatim (B5 will revisit)」），作者承认是阶段性妥协。
3. **`Queue<Kingdom>` 做年度队列 → 改为 `Dictionary` 覆盖合并**：旧 Queue 版「跨年残留被新年重复入队导致双重结算」（`Scripts/Adapters/ZhuluYearDriverPatch.cs:20-22`）。
4. **字符串类型名的 `[HarmonyPatch("Docks", ...)]` → 改用 `typeof` 强引用**：`DegenerateCityGuardPatch.cs:9-16` 记录 v3 教训——字符串类型名在 NML 动态程序集环境下被 Harmony 解析到 `0Harmony` 程序集 → `TypeLoadException` → 五个守卫全部挂载失败成空枪，导致船坞/扩区 NRE 每帧炸断 `CityManager.update` 城市队列，后续城市单位静止饿死（作者自述人口 3000→300）。
5. **`AccessTools.Method(typeof(Actor), "setName", new[]{typeof(string)})` 参数个数写错 → 补丁恒 null、静默未挂载**：实际签名是 `setName(String, Boolean)` / 属性 `name` 的 setter `set_name(String)`；「玩家改名被 ActorNamePostfix 覆盖回权威名（v1.13.1 声称已修的『一改就恢复』实际未修）」潜伏一年（`Scripts/Naming/ZhuluChineseNamePatches.cs:22-34`；`Scripts/Core/ZhuluCompatibilityReport.cs:70-74`）。由此催生「补丁登记表 + 回查」制度。
6. **`[HarmonyPatch(typeof(Kingdom), "setKing")]` 的 Previous King 用 static 字段传递 → 改用 Harmony `__state`**：static `_prevKing` 若 Postfix 中 `ClearReignOnlyTraits` 抛异常导致置空执行不到，下次 `setKing` 会清错人的王权特质（`Scripts/Adapters/KingTraitPatch.cs:20-27`）。
7. **NoHeir 补丁把 `execute` 的返回类型当 `ref bool __result` → IL 编译失败、挂载静默失败**：实际返回 `ai.behaviours.BehResult` 枚举；改为不触碰返回值（永远放行原版）并回查 `Harmony.GetPatchInfo`（`Scripts/Adapters/NoHeirSuccessionPatch.cs:68-79, 91-106`）。
8. **`ActorData`/`stats` 用 `Traverse.Create` 每次反射 → 缓存 `FieldInfo/PropertyInfo`**：注释称年度全量采集 4.8 万次/年反射调用造成 GC 尖峰（`Scripts/Domain/OfficialRatingManager.cs:41-46`）；另有历史教训「对 `stats` 对象做 Property/Field 反射永远命中失败，会静默退化成哈希伪随机分」（`Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:108-111`）。
9. **`ModifierPipeline` 缓存被非主线程同时重建 → Dictionary 并发更新异常**：`Kingdom.getTaxRateLocal` 会在非主线程被调用；改为锁内构建 + 只读快照发布（`Scripts/Gameplay/ModifierPipeline.cs:43-47, 65-102`）。
10. **`default(Agg).Mult == 0` 陷阱**：首次插入若不显式初始化为 `Mult=1`，整条通道恒为 0（`ModifierPipeline.cs:83-84`）。
11. **`Policies.json`「存在即 return」压制内置定义 → 改为按 id 覆盖合并**：旧实现让 25 条旧版政策替代内置全量定义，且覆盖时丢弃 `LiZhiBonus` 致礼治体系静默失效（`Scripts/Domain/PolicyManager.cs:98-102, 123-130`）。
12. **「JSON 政策 DTO 缺字段」**：`upkeepPct/liZhiBonus` 没进 `PolicyJsonItem` 时，JSON 政策维护费恒 0；注释保留（`PolicyManager.cs:202-203`）。
13. **读档时序：`loadWorld` 时 `World.world` 仍为旧世界**：探针日志 `.runtime/save_hook_probe.log` 实证；若此时同步国名会用旧世界判断「玩家是否手改国名」必然误判；且 `finishMakingWorld` 启动时也触发 → 用 `_pendingNameSync` 区分（`Scripts/Adapters/ZhuluSavePatch.cs:20-29`）。
14. **0.51.2 主菜单「新世界」不触发 `generateNewMap`**：导致 `NewWorld()` 从未执行、`_freshWorld=false`，派系永不生成、新档被当旧档；两处兜底（`ZhuluYearDriverPatch.cs:228-235`；`ZhuluSaveCore.cs:211-221`）。
15. **`MapStats.map_stats` 是 internal 字段**、`CustomDataContainer.dict` 是 internal：必须 `AccessTools.Field` + 公开索引器（`ZhuluSaveCore.cs:407-417`；`KingdomDataExt.cs:7-9`）。
16. **重复 `SpriteTextureLoader.addSprite` 抛重复键异常**：全量注入后各系统又重复注入，单局约 44 次异常 + 冗余读盘；`ZhuluSpriteInjector` 统一去重（`Scripts/Assets/ZhuluSpriteInjector.cs:11-50`）。
17. **命名豁免热路径 1400 次 `hasTrait`/调用**：挂在 `Actor.getName` Postfix 上，是卡顿主因；改为遍历单位自身特质列表（`Scripts/Naming/ZhuluChineseNameService.cs:206-233`）。
18. **`SplitEventsPatch` 默认值自相矛盾**：类注释写「配置 SplitEventsEnabled=false（默认）」（`SplitEventsPatch.cs:9-11`），`ZhuluModConfig.cs:14-17` 的类注释也写「默认 false（禁用）」，但字段初始化却是 `= true; // 阶段2L：默认开启（拦截原版分裂——用户要求全开）`；`default_config.json` 又写 `"BoolVal": false`。**这是代码/配置/注释三方不一致的真实遗留**，实际启动时 NML 配置值为 false 会覆盖为禁用 [归纳]。
19. **科技/开发过程中的「双前缀」**：`KingdomDataExt` 自带 `zlr_` 前缀，调用方又传 `zlr_...` 键导致读出 0；`ZhuluLiZhiService.cs:17`、`ZhuluWarService.cs:34` 均标注「2026-08-15 双前缀 bug 修复」。
20. **「总览/界面误显示」类 bug 的经验化**：游牧国误用东方天命数值恒显 50（`KingdomStateVm.cs:189-193`）；政策/称号口径分裂（[公国国王称伯君] 根因是特质权威与城数阈值表不一致，`RegimeManager.cs:66-69`）；`GetPolicyMultiplier` 0.3~1.6 死代码若乘入会与贤相 1.15/评级 1.35 叠乘爆炸，已删除（`RegimeManager.cs:46-50`）。
21. **`ResetRuntime` 漏重置年度标记导致读更早年份档后系统停摆**：`OrthodoxMandateManager.cs:1982-1985`。`KingdomDataExt` 缓存按年份刷新也会在读档时过期不重建，曾误判「郑朝对应王国已灭亡」（`KingdomDataExt.cs:63-64`）。
22. **`GetRecordsPublic` 返回解析副本，改字段不落盘 → 政绩恒 40、升迁体系整体失效**（`OfficeManager.cs:1010-1012`）。
23. **游牧朝议显示名直接进逻辑层 → 所有游牧朝议效果静默失效**：`FactionPoliticsManager.cs:589-592`。
24. **旧版 `Queue` 同名问题外，还有「动辄全量重算」问题**：`PolicyManager.RehydratePipelineAll` 每 3 秒被调一次导致天命政策稳定度外部加成反复累加爆表（`PolicyManager.cs:1082-1087`）；`ModifierPipeline.RegisterPlan` 每条打日志导致 300+ 条日志卡顿（`ModifierPipeline.cs:117`）。

### 12.2 未竟之处与「不要照抄」清单

- **超大上帝类**：`OrthodoxMandateManager`（2,951 行）同时承担天命数值、朝代史、皇帝史、谥法、LLM 回写、断代史、轨迹、UI 数据源；`PolicyManager`（1,798）、`FactionPoliticsManager`（1,785）、`ZhuluWarService`（1,878）、`OfficeManager`（1,229）、`FamilyRegistry`（1,279）同样大。自研应把「规则/持久化/叙事/视图投影」拆开。
- **字符串键 + 魔法值遍地**：`KingdomDataExt` 的 key 以字符串字面量散落各文件（`"tre"`, `"stability"`, `"heir_id"`, `"zlr_rebel_named"` 等），重构改名无编译期保护；`GetStr/GetLong` 失败静默回默认值，bug 隐蔽。
- **空 catch 覆盖率极高**：`ZhuluGuard.cs:7` 自述「全库约 570 处 catch{} 空吞」；`ZhuluGuard` 只治理了关键路径，大量业务逻辑里仍有 `catch {}`（例如 `ZhuluYearDriverPatch.CityLeaderTick` 行 153-193 整段吞）。
- **`OnModLoad` 的 13 个窗口与 `RegisterLocaleTooltips` 的硬编码中文**：本地化字符串既写在 `LM.AddToCurrentLocale` 又写在 `Locales/zh.json`，没有单一来源。
- **设计文档缺失**：注释中引用的 `docs/` 文件（`修复方案-20261023.md`、`快照SchemaV5设计-20260823.md`、`移出代码存档-称号后缀.md`、`落地改动方案-20261001.md`、`大模型接入新手教程.md`、`AI_KNOWLEDGE_BASE.md`）均不在仓库中，外部读者无法复核设计过程。
- **配置文件有多种「未接线/部分接线」**：`Offices.json`、`UiLayout.json`、`Traits.json.condition` 在代码中未找到显著消费点（见 §9.2、§14），自研不要照搬「双份真相」。
- **README/玩法速览与代码不完全一致**：README 称「15 个子系统」而实际 30+；`逐鹿玩法速览.txt` 称东方受命「净礼治≥8」，与代码一致；但「版本1.3.0」`mod.json` 与 `README` 未提 LICENSE；`FeatureFlags.json` 里 `abdication_enabled:false` 与代码注释「默认 true」不一致；`SplitEventsEnabled` 注释矛盾。
- **数值表遗留 `[PLACEHOLDER]` 标记**：多处常量带 `[PLACEHOLDER] playtest 验证（失败信号：…）`（如 `WarGateway.cs:75`、`CorruptionManager.cs:79`、`FactionPoliticsManager.cs:76`、`TreasuryManager.cs:60`），说明平衡尚未最终定稿。
- **「永恒王朝/战争慢热」是已知结构限制**：`逐鹿玩法速览.txt` 文末明言「注意：城市太少可能出现永恒王朝；一般 100 年后才会战争常态化」；这一来自世界规模与原版扩张/战争网关的相互作用，自研需在早期就设计「低城数国家如何被淘汰/兼并」的兜底。
- **`web/worldbox-like.html` 属于噪声**：与 Mod 无关的 610 行 JS 原型，不应被当作项目的技术栈或架构样本。
- **大文件测试覆盖不均衡**：41 个测试套件集中在纯函数、存档编解码、LLM 客户端/服务、命名/规则；**对 Harmony 补丁本身、Domain 与 `World.world` 的联动、UI 没有任何自动化测试**（`TestRunner.cs` 的 41 个 suite 列表无 Patch 行为测试）；作者靠运行期日志与探针取证。自研若做 Mod 化/热路径扩展，应补充可注入的宿主适配接口用于行为测试。
## 13. 关键源码导读路径

建议按下列顺序阅读（路径相对仓库根）：

1. `Scripts/Main.cs:44-123` — `OnModLoad` 六步启动，理解整个 Mod 的装配顺序（Context→SaveCore→窗口→贴图→Tab→补丁→特质/战争/谋划→事件订阅）。
2. `Scripts/Main.cs:125-184` — `Update` 每帧/每 3 秒调度；年份回退即世界切换的统一信号（行 143-157）。
3. `Scripts/Core/ZhuluPatchRegistry.cs:56-109, 136-180, 258-298` — 补丁用途登记表、属性扫描+手工项、安装隔离与汇总；`Mix` 屏蔽清单。
4. `Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149, 211-275` — 年度驱动全部秘密：Dictionary 合并队列、4ms+8 国预算、按国 14 系统顺序、全局 5 阶段。
5. `Scripts/Core/ZhuluYearEvents.cs:13-47` — 仅一个 `YearChanged` 事件的极简总线与幂等订阅。
6. `Scripts/Core/DeterministicRandom.cs:13-66` — FNV-1a 确定性骰（不污染 Unity 随机）。
7. `Scripts/Gameplay/ModifierPipeline.cs:19-102, 163-217` — 数值管道语义、`AggSnapshot` 写时复制、并发安全、软回滚。
8. `Scripts/Gameplay/ModifierChannels.cs:8-52` — 全部通道常量与加/乘语义、死声明教训。
9. `Scripts/Adapters/NativeModifierPatches.cs:37-249` — 原生消费端 7 个 Postfix（忠诚/税收/兵员/好感/建筑耐久/人口上限/城市上限），理解「配方如何落到游戏」。
10. `Scripts/Adapters/CombatChannelPatches.cs:21-69` — `Actor.updateStats` 四通道与反射重算；`Scripts/Adapters/DegenerateCityGuardPatch.cs:17-135` — 退化城 `Finalizer` 守卫与 `typeof` 教训。
11. `Scripts/Persistence/ZhuluSaveCore.cs:55-158, 164-242, 271-304, 326-351, 407-444` — 快照保存/读档/新世界/备份/版本/world_id；`Scripts/Persistence/ZhuluSaveSchema.cs:25-132` — 分区接口与序列化引擎。
12. `Scripts/Adapters/ZhuluSavePatch.cs:32-217` — 四个存档钩子与读档时序 `_pendingNameSync`；`Scripts/Persistence/ZhuluSnapshotV5.cs:11-45`、`ZhuluSnapshotCodec.cs:22-61`。
13. `Scripts/Domain/KingdomCivilizationService.cs:38-177` — 东/游牧双体制权威与自愈；`Scripts/Domain/ZhuluTierService.cs:44-65, 180-276`、`NomadicTierService.cs:7-157` — 两套爵位同构规则。
14. `Scripts/Domain/OrthodoxMandateManager.cs:116-150, 226-346, 379-473, 530-646, 725-807, 817-893` — 正统天命主循环、公式、转移、朝代史、管道效果、资格。
15. `Scripts/Domain/NomadicMandateManager.cs:12-240` — 游牧镜像与王庭/可汗记录、草原史评。
16. `Scripts/Domain/PolicyManager.cs:12-50, 96-173, 1114-1359, 1432-1464` — 国策定义合并、颁布全流程、AI 施政。
17. `Scripts/Domain/OfficeManager.cs:73-186, 728-947, 1003-1067` — 官席/官名、自动选拔、政绩升迁；`KejuManager.cs:202-256, 540-589` — 科举与武举。
18. `Scripts/Domain/FactionPoliticsManager.cs:31-143, 357-470, 529-629, 1549-1635` — 党争状态、年度流程、朝议、政变；`FactionManager.cs:36-46, 104-116, 239-280`。
19. `Scripts/Domain/ZhuluWarService.cs:19-56, 144-291, 380-560, 958-1129` + `WarGateway.cs:13-156` + `WarScoreRules.cs:11-71` — 战争网关、厌战、分数、总战、结算、赔款。
20. `Scripts/Domain/NoHeirResolver.cs:17-167` + `Scripts/Adapters/NoHeirSuccessionPatch.cs:29-155` — 纯函数判定 + 原版立王汇聚点接入 + 回查验证的典范。
21. `Scripts/Domain/ChronicleManager.cs:75-129, 176-214` + `PersonHistoryManager.cs:83-220` — 史册分层裁剪与个人史册；`DynastyObserver.cs:90-201, 207-293` — 改朝换代与换君分类。
22. `Scripts/Naming/ZhuluChineseNameService.cs:115-233` + `ZhuluChineseNamePatches.cs:13-123, 183-260` — 命名权威与 `Priority.First` 补丁；`ZhuluChineseNameService.Sync.cs:67-160` — 分片同步。
23. `Scripts/Interop/LlmEmperorService.cs:75-260` + `LlmClient.cs:39-160` + `LlmPromptBuilder.cs:22-124` + `ShiCandidateProvider.cs:77-150` + `EmperorTrackSampler.cs:43-166` — 可选 AI 史官的队列/熔断/提示词/谥法候选/轨迹。
24. `Scripts/Presentation/ViewModels/KingdomStateVm.cs:46-177` + `Scripts/UI/ZhuluScrollWindowBase.cs:16-150` + `Scripts/UI/ZhuluVirtualList.cs:15-119` — 只读投影、可解释卡片、窗口骨架与虚拟列表。
25. `Tests/TestRunner.cs:38-90` + `Tests/PatchRegistryTests.cs` + `Tests/ModifierPipelineEquivalenceTests.cs` + `Tests/SchemaV5Tests.cs` — 契约守护/等价性/往返测试，了解「哪些不变量被测试钉死」。

## 14. 局限与未验证项

1. **未运行验证**：调研环境没有 WorldBox v0.51.2（build 549）、NML、BepInEx 与对应 DLL，**没有编译或运行 Mod**，也未执行 `Tests/`（测试工程目标 `net10.0-windows` 且引用 `..\..\..\worldbox_Data\Managed\Assembly-CSharp.dll`）。所有运行时行为、性能数字（如 4.8 万次反射、600 万次比较、人口 3000→300、压缩到 1/8）均为源码注释中的 `[自述]`，未经复现。
2. **未通读的大文件**（详见 `READING_LOG.md`）：`OrthodoxMandateManager.cs`（2,951 行，精读约 1,200 行，含主循环/公式/转移/授命/头像史册/部分 `PosthumousNameGenerator` 未读）；`NomadicMandateManager.cs`（1,090 行，读约 370 行）；`PolicyManager.cs`（1,798 行，读约 600 行，`AutoEnactForKingdom`/`ValidateAndRevokeInvalidPolicies` 未细读）；`FactionPoliticsManager.cs`（1,785 行，读约 800 行，`TryEvents/RefreshFavor/KingPromotion/ApplyTopicEffect/TryLinkDebatePolicy` 未细读）；`ZhuluWarService.cs`（1,878 行，读约 800 行，`EvaluateMandateWar/EvaluatePunitiveWar/EvaluateGenericPeace/ApplyAnnualWarPressure/GetPeaceWillingness` 实现未细读）；`OfficeManager.cs`（1,229 行，读约 520 行，`AppointOfficer/DismissOfficer/RehydratePipelineAll` 未细读）；`KejuManager.cs`（1,103 行，读约 590 行，`ScoreLevel/FillVacancies` 未细读）；`TraitManager.cs`（1,129 行，读约 330 行）；`FamilyRegistry.cs`（1,279 行，仅看方法签名与部分注释）；`VassalManager.cs`（1,193 行，读约 120 行）；`ClaimManager.cs`（776 行，读约 140 行）；`CorruptionManager.cs`（543 行，读约 300 行）；`SuccessionManager.cs`（763 行，读约 300 行）；`KingdomExt.cs`（366 行，读约 220 行）；`Scripts/Naming/` 只读主文件、补丁与 `Sync.cs`，其余 9 个 partial（`Gen/Naming/Actor/Family/Objects/Surname/Util` 等）未读；`Scripts/UI/` 约 17,179 行仅读 `ZhuluScrollWindowBase`、`ZhuluVirtualList`、`ZhuluSettingsWindow` 头部及若干签名；`Scripts/Interop/` 的 `LlmResponseValidator`、`LlmConfigStore` 仅检索了关键行；`Tests/` 仅精读 4 个文件与 `TestRunner`，其余 18 个测试文件只读方法名；`Tests/ilscan/Program.cs`、`web/worldbox-like.html` 其余部分、158 张 PNG 未查看。
3. **疑似未接线/死配置（已用全库检索确认零引用）**：`Configs/Offices.json`、`Configs/UiLayout.json`、`Configs/Traits.json`、`Locales/zh.json` 在 `Scripts/` 与 `Tests/` 中均无文件名引用；`Traits.json` 的 `condition` 未在 `TraitManager` 读取。它们可能是给作者看的「设计数据表」或旧版本残留，**不能当作运行时生效的数据驱动**（对照 `Policies.json` 被 `PolicyManager.cs:112` 读取、`EraNames.json` 被 `EraNameService.cs:29` 读取、`ChineseNames.json` 被 `ZhuluChineseNameService.cs:171` 读取、`NamingExempt.json` 被 `ZhuluChineseNameService.cs:241` 读取）。
4. **快照分区数漂移（已确认）**：`ZhuluSaveCore.EnsureSchemaRegistered` 现注册 25 个分区（23 个 Domain/Adapter + 2 个 LLM Store，`Scripts/Persistence/ZhuluSaveCore.cs:275-302`），但 `ZhuluCompatibilityReport.Run` 硬编码期望 `23` 并在不符时打 Error（`Scripts/Core/ZhuluCompatibilityReport.cs:41-44`）。启动日志会报「期望23 实际25」；这是公开前新增 LLM 分区后未同步自检数字的真实缺陷，不影响保存/恢复功能本身。
5. **`SplitEventsEnabled` 默认值三方矛盾**：`ZhuluModConfig.cs:14-17`（类注释默认 false vs 字段 `= true`）与 `default_config.json`（`"BoolVal": false`）冲突；按 `Main.OnModLoad` 先 `Initialize(GetConfig())` 后 `SplitEventsPatch.Apply()`，实际运行取 NML 配置的 false 覆盖 `true` [推断，未运行验证]。
6. **`mandate_tick_interval`、`abdication_enabled` 等代码默认与 `FeatureFlags.json` 不一致**（§9.2），运行时以 JSON 文件为准（`ZhuluConfig.Initialize` 先 `Load()`），但新建/缺失文件时用代码默认。
7. **未验证的原生 API 契约**：所有 `HarmonyPatch` 目标（如 `Kingdom.updateAge`、`LoyaltyCalculator.calculate`、`Kingdom.getTaxRateLocal`、`DiplomacyManager.getOpinion` 返回 `KingdomOpinion`、`BaseSimObject.getMaxHealth`、`NameplateText.showTextKingdom/setText/_text_name/_icon_special`、`ai.behaviours.KingdomBehCheckKing.execute/checkKingdomChaos/checkShatteredCrownEvent`、`Kingdom.setKing(Actor,bool)`、`Actor.setParent1/2(Actor,bool)`、`Family.newFamily` 等）均来自作者对 build 549 的反编译笔记，无法在仓库外验证；若游戏更新，兼容性报告会检测出部分缺失（`ZhuluCompatibilityReport.cs:50-82`）。
8. **注释与代码的已知出入**：`ZhuluBootstrap.RegisterWindows` 日志写「13 个原生窗口」而实际调用 `RegisterWindow` 14 次（`Scripts/Core/ZhuluBootstrap.cs:197-215`，`Main.cs:23-36` 定义 14 个 ID）；`ZhuluCompatibilityReport.cs:98` 注释提到「24 条正常结论」；`TraitManager` 中官职特质等注册数量与 `TraitIcons` 注释「只覆盖逐鹿 10 特质」不一致（`TraitManager.cs:281` 注释写 10 个，地图实际覆盖 40+ 个键）。
9. **无法从代码确认的语义**：`Priority`/`IsReversible` 字段是否被外部/未来使用；`_reparations` 的 `AnnualAmount` 与 `TreasuryManager.WarDebtPayPct` 哪个真正生效（`TickReparations` 只读方法签名，未读实现）；`OfficialRatingManager.GetExecutionFactor` 与 `GetGradeFactor` 的消费点差异；`WorldBoxReadOnlyAdapter.CaptureKingdomSnapshot` 是否真的覆盖所有调用方。
10. **缺失的设计文档**：注释反复引用 `docs/` 下多份设计/修复文档（见 §12.2），仓库没有 `docs/` 目录；README 提到的《大模型接入新手教程.md》也不在仓库。因此本报告无法引用这些一手设计文档，只能引用代码注释。
11. **许可证缺失**：无 LICENSE 文件；代码可读不可复用，除非作者另行授权。
12. **`web/worldbox-like.html` 与本项目关系未验证**：未被 csproj 引用、未在 `mod.json` 提及，推测为作者附带的早期原型 [推断]；本报告未将其计入 Mod 架构分析。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
- NeoModLoader 加载源码模式 Mod 并调用 `Main.OnModLoad()`（`Scripts/Main.cs:44`）：`ZhuluContext.Instance.Initialize(modDirectory)`（行 47）→ `DetectLegacyRootFiles`（行 50）→ `ZhuluModConfig.Initialize(GetConfig())` + `SplitEventsPatch.Apply()`（行 53-58）→ `ZhuluSaveCore.Instance.Initialize`（行 69）→ `ZhuluBootstrap.RegisterLocaleTooltips/RegisterWindows/InjectAllUiTextures/RegisterPowerBarTab`（行 72-81）→ `ZhuluPatchRegistry.InstallAll(harmony, runtimeDir)`（行 89）→ `ZhuluCompatibilityReport.Run()`（行 92）→ `TraitManager.RegisterAll`（行 101）→ `IdentityClassifier.InjectIdentityIcons`（行 104）→ `WarfareManager.RegisterWarTypes`（行 107）→ `ClaimManager/VassalManager.RegisterPlot` + `ZhuluWarService.RegisterMandateWarPlot`（行 110-113）→ `RoyalClanTraitManager.Init`（行 116）→ `ZhuluRawTooltip.Init`（行 119）→ `UiRouter.OnRouteChanged += ...`（行 122）。
- 第一帧：宿主每帧调用 `Main.Update()`（行 125）→ `if (World.world == null) return;` → `ZhuluYearDriverPatch.ProcessPendingKingdoms(4f)`（行 130，首次为空）→ `LlmEmperorService.Pump()`（行 133）→ 每 3 秒执行一次：年份回退检查、`RehydratePipelineAll`、`RunGlobalYearIfDue`（首次进入 phase 0：`NewWorldFallback` 可能补 `NewWorld()`、Benchmark 报告，行 222-237）、`ObserveKingChanges`、`TickAuthority`、`CheckRebelKingdomRename`、`SyncKingdomStoredNames`。
- 真正的模拟结算第一拍要等宿主调用 `Kingdom.updateAge` → Postfix 入队（`Scripts/Adapters/ZhuluYearDriverPatch.cs:52-65`）→ 下一帧 `ProcessPendingKingdoms`（行 73-102）→ `ProcessKingdomYear`（行 106-149）；全局年度则从跨年第一次 3 秒 tick 起分 5 阶段约 15 秒走完（行 211-275）。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
- 宿主单年「按国结算」顺序：`Treasury → Stability → Corruption → Trait → Kinship（归族+王室氏族兜底）→ RoyalRegistry → FamilyRegistry → Succession → WarExhaust → [isRebel return] → ZhuluTier → LocalEffects → Promotion → CityLeader → LiZhi → Reparations → Claim → Vassal → Identity → Faction → FactionPolitics → Keju`（`Scripts/Adapters/ZhuluYearDriverPatch.cs:106-149`）。
- 依赖理由：`Kinship` 在 `Succession` 之前（子女先归族，继承选人才能看到王室子女）；`RoyalRegistry/FamilyRegistry` 在归族之后重建三代关系；`WarExhaust` 必须在叛军 return 之前（否则叛军厌战恒 0）；`Stability` 读 `Treasury` 报告与 `OfficeManager` 官席，`Corruption` 读 `OfficeManager` 记录与 `KingdomExt.GetPowerValue`，`FactionPolitics` 读 `Office/CentralPower/Stability` 等（所以先 Treasury/Stability/Corruption 再 Faction）；`Keju` 在年度最后不影响同年其他系统。
- 全局 5 阶段顺序：0 新世界兜底/Benchmark → 1 东方天命 → 2 政体权力 + 官制自动任免 → 3 国策自动施政 + 叛军转正重命名 → 4 个人史册/亡国之君/王室氏族/氏族上限/城市 watchdog/管道修剪/战争评估/全面战争 AI/互不侵犯 AI（`ZhuluYearDriverPatch.cs:222-273`）。每年跨年后先重置阶段、广播 `ZhuluYearEvents.YearChanged`（行 213-219）；UI 窗订阅后在事件里刷新。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新增特质**：`TraitManager` 加常量、图标映射与 `RegisterTrait` 调用（`Scripts/Domain/TraitManager.cs:26-36, 139-191, 302-330`），在 `ZhuluBootstrap.RegisterLocaleTooltips` 补 `trait_<id>`/`trait_<id>_info`（`ZhuluBootstrap.cs:94-186`）；如需持久化状态则新写 `ISnapshotSection<T>` 并加入 `ZhuluSaveCore.EnsureSchemaRegistered`；如来自数据文件 `Traits.json` 目前**无读取代码**（未接线）。
- **新增国策/新数值通道**：在 `ModifierChannels` 增加常量并声明加/乘语义（`Scripts/Gameplay/ModifierChannels.cs:8-52`）；在 `PolicyManager.InitDefinitionsFallback` 用 `RegisterDef` 加定义（可同时更新 `Policies.json` 覆盖）；在原生消费点加 Harmony Postfix（`NativeModifierPatches.cs` 模式）或新 `Actor.updateStats` 通道；若需在政策窗口展示，在 `KingdomPoliciesVm` 自动从 `GetDefinitionsByCategory` 读取（`PolicyManager.cs:743`）。新通道若为乘算，需加入 `PolicyManager.MultiplierChannels` 与 `ModifierChannels.MultiplierChannels`（`PolicyManager.cs:76-89`）。
- **新增战争类型**：`WarfareManager.RegisterWarTypes` 注册 `WarTypeAsset`；`WarGateway.AllowedWarTypes` 加入白名单（`WarGateway.cs:13-24`）；`ZhuluWarService.InitializeWarData` 映射 goal（`ZhuluWarService.cs:61-77`）；`TickAllWars` 中决定走哪条评估线（分数/专用）；若为主动战需检查同时上限/战力比/厌战等默认门槛（`WarGateway.cs:93-145`）。
- **新增官席/官名**：`OfficeManager.OfficesList`/`GetExpectedSeats`/`GetOfficeTitle`/`GetLocalSeats`（`OfficeManager.cs:43, 73-94, 152-186`），`TraitManager.OfficeTraitIds` 与 `GetOfficeTraitId`（`TraitManager.cs:52-87`），本地化文本；`Offices.json` **当前无读取代码**，不要以为改 JSON 就生效。
- **新增事件/史册类型**：`ChronicleEventType` 枚举**只能追加**（注释「追加值——存档兼容」，`ChronicleManager.cs:22-30`），调用 `ChronicleManager.Instance.AddEntry(year, type, kingdomId, kingdomName, person, text, isMajor)`（行 75-129）；个人史册用六类常量 `CAT_*` + `PersonHistoryManager.RecordEvent(actorId, cat, text, year)`（`PersonHistoryManager.cs:23-28, 84-115`）。
- **新增物种/建筑/物品**：Mod **不创建**这些；物种默认体制在 `KingdomCivilizationService.GetSpeciesDefault` 对非 human/orc 自动按世界 ID 哈希生成，可在「种族体制」窗口改写（`KingdomCivilizationService.cs:38-58`）；若要针对某物种加规则，在对应系统加分支。建筑/物品的中文名由 `ZhuluChineseNamePatches` 对 `Book.newBook`、`ItemManager.generateItem`、`Item.reforge` 等做 Postfix 覆盖（`ZhuluChineseNamePatches.cs:92-105`）；若需在 Mod 中新建宿主对象，需要写新的 Adapter 补丁并在 `ZhuluPatchRegistry` 登记用途，否则 `PatchRegistryTests` 失败。
- **新增 Harmony 补丁的强制流程**：写属性式补丁类（用 `typeof` 强引用，不用字符串类型名）或手工项 → 在 `ZhuluPatchRegistry.Purposes` 加登记（否则测试失败，`ZhuluPatchRegistry.cs:56-109`、`PatchRegistryTests.cs`）→ 在 `ZhuluCompatibilityReport` 增加关键方法检查（可选）。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
- 以「官员出仕—任官—政绩升迁」为例：年度 `KejuManager.OnKingdomYear`（`Scripts/Domain/KejuManager.cs:202-256`）感知国家等级（`GetTierWithMandate`，伯国起）、年（`year % interval`，round 1/3/0 对应县试/乡试/殿试）、开科费（`TryPayExamFee`，国库不足则停科一届并记史册，行 452-476）→ `RunLevelKeju` 遍历 `k.units` 过滤（成年 16、非国王、非储君、非城主、按功名门槛）→ `ScoreLevel` 计算文/武分科成绩（`fairMode = power>=60` 决定是否只看评分）→ 录取授予功名特质（最高功名覆盖低级，`ReplaceGongmingTraits` 行 116-129）→ 进入 `_talentPool`。下一年 `OfficeManager.ProcessAutoSelectionAndAppointment`（`OfficeManager.cs:728-947`）感知官席空缺/官员死亡/任职 ≥25 年 → 对国民计算 `OfficialRatingManager.CalcOfficialScore` + 门第修正 → 选最高分 `AppointOfficer` 写 `OfficeAppointmentRecord` 与特质 → 填 `_talentPool` 补位 → 年度 `TickPerformanceAndPromotion`（行 1003-1067）读腐败权势与战功/占城，改 `PerformanceScore` 并升迁/罢黜 → 结束。每一步都写 `ChronicleManager`/`PersonHistoryManager` 以便 UI 展示与叙事。
- 以「无嗣继承」为例：原版 `ai.behaviours.KingdomBehCheckKing.execute` 每帧运行 → 我们的 Prefix `TryResolve`（同一年去重）→ `CollectInput` 从既有系统读取中央权力/稳定/城数/天命/权臣权势腐败（`NoHeirSuccessionPatch.cs:159-206`）→ `NoHeirResolver.Decide` 纯函数给出 `Usurpation/Collapse/DistantKin` 与分数理由（`NoHeirResolver.cs:96-167`）→ 篡位则 `setKing(权臣)`（原版检测到已有君早退）；分裂则稳定度 −15 并写史册与播报；远亲则放行原版 → 换君被 `Main.Update` 的 `ObserveKingChanges` 观察到 → `DynastyObserver.ObserveKingChange` 分类、`OrthodoxMandateManager.OnKingChange` 改元/盖棺、`SuccessionManager.OnKingChange`、派系与个人史册联动（`Main.cs:186-237`）。

**(5) 实体如何存储、索引、查找、销毁？**
- 存储：宿主对象（`Actor/Kingdom/City/War/Clan/Army/...`）由 WorldBox 管理；Mod 状态在「管理器内存字典 + `Kingdom.data.custom_data_*` + 快照分区 + 原生特质」四层（§4.1、§6.1）。
- 索引：王国 ID→对象 `KingdomDataExt.FindKingdomById` 按年缓存（`Scripts/Persistence/KingdomDataExt.cs:72-114`）；人物 ID→对象用 `World.world.units.get(long)`（如 `KejuManager.cs:323-346`、`FactionPoliticsManager.cs:1677-1680`）；名字用 `Dictionary<Actor,string>`（`ZhuluChineseNameService.cs:115`）；玩家国家关系用 `KingdomDataExt` 字符串键。
- 查找：`World.world.kingdoms.list` 线性遍历是常态（各 `TickAll`）；年度缓存/分片减少重复遍历。
- 销毁：宿主负责 Actor/Kingdom/City 的销毁；Mod 侧通过「死国/亡国检测」做清理：`ModifierPipeline.PruneDeadPlans(year)`（`ModifierPipeline.cs:124-149`）、`KingdomDataExt.cache` 未命中时回退遍历（`KingdomDataExt.cs:91-100`）、`ZhuluChineseNameService.CleanupDeadEntries` 每 10 tick（`Sync.cs:101-103`）、`ChronicleManager._archive` 保留亡国史册（`ChronicleManager.cs:223-272`）、`PersonHistoryManager` 记录死亡年并保留档案（`PersonHistoryManager.cs:191-212`）、UI 行对象由 `ZhuluVirtualList.ClearAll/Destroy` 与 `NameplateTierPatch` 回收盖章。注意：`_reparations`、`FactionPoliticsManager._states`、`KejuManager._settings` 等字典在王国灭亡后不主动删除，只靠 `ResetAllSystems` 或世界切换清理——属于可选清理缺口 [归纳]。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
- **Mod 不做寻路、不做空间索引、不做网格元胞模拟**；这些全部由 WorldBox 原生处理。Mod 的「空间」查询只有：遍历 `kingdom.cities`/`kingdom.units`/`kingdom.countUnits()`/`kingdom.countUnhappyCities()`/`kingdom.countTotalWarriors()`、`World.world.wars` 迭代、`War.getAttackers()/getDefenders()`（如 `ZhuluYearDriverPatch.cs:351-357`）；复杂度 O(对象数)，年度缓存见 §8.2。战争结算中「最近城市」等选择由 `PickCedeCity` 等线性遍历实现（未细读）[推断]。城市查找 `ClaimManager.FindCityById` 用法见 `ZhuluWarService.cs:500, 551`，实现未读 [推断为遍历/缓存]。自研引擎必须自己实现空间索引（网格/四叉树）与寻路（A*/流场）——本项目无此经验可抄。

**(7) 世界如何生成、随机性/种子如何管理？**
- 地图生成完全由原版（`MapBox.generateNewMap` 等）完成，Mod 只在 `generateNewMap` Postfix 重置自己的世界状态（`ZhuluSavePatch.cs:69-74, 163-178`），并在主菜单新世界不触发该函数时于 1–2 年内兜底 `NewWorld()`（`ZhuluYearDriverPatch.cs:225-235`）。
- 种子/随机性分三类：① 世界身份 `WorldId` 为新生成 GUID（`ZhuluSaveCore.cs:249`），并决定非人类/兽人物种的默认体制稳定哈希（`KingdomCivilizationService.cs:45-47`）；② 关键机制用确定性骰 `DeterministicRandom.Roll01(seedA, year, salt)`（FNV-1a + 黄金比例，种子为 Actor/War/文本 id + 年 + 盐，`Scripts/Core/DeterministicRandom.cs:16-64`），如白和判定注释建议用 `Roll01(warId, year, "whitepeace")`（`WarScoreRules.cs:55`）；③ 风味/部分 AI 事件仍用 `UnityEngine.Random`（如 `ZhuluDiplomacyService.TickNonAggressionAI`、`CityLeaderTick`、`FactionPoliticsManager` 事件、`EraNameService.GetRandomEraName`、`OrthodoxMandateManager.DisambiguateDynastyName`），所以**读档后并非完全确定**。命名系统特意用独立 `System.Random`（`ZhuluChineseNameService.cs:158-160`），避免起名消耗 Unity 全局随机改变模拟结果。Mod 不控制、也不依赖宿主地图的种子。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
- 覆盖：`ZhuluSnapshotV5`（`WorldId, SavedAtYear, Sections`）由 `ZhuluSaveCore.EnsureSchemaRegistered` 注册的 25 个分区收集（`ZhuluSaveCore.cs:271-304`）：经济/稳定/继承/附庸/宣称/腐败/体制/王国扩展/赔款/科举/家族/王室/派系/党争/个人史册/身份/国策/官制/天命/天眷/史册/年号/战争附加数据/LLM 评语/断代史；分区内载荷为 `Dictionary<王国ID 或 "__global__", TState>`。`KingdomDataExt` 的 `custom_data` 仍随宿主存档保存一部分辅助值（如 `power`, `tre`, `stability`, `heir_id`, `chronicle`, `era_name`），**同名数据在快照中有对应分区时以快照为权威**（如 `StabilityManager.ApplyStates` 会写回 `custom_data`，`StabilityManager.cs:216-225`；`KingdomExt.KingdomExtSection` 也回写，`KingdomExt.cs:323+`）。
- 一致性机制：`world_id` 双写校验防串档；`StrictSave=true` 时任一收集/写入失败抛 `ZhuluSaveBlockedException` 阻断宿主保存；读档回退链 `.bak.1/.bak.2/.bak`；原子 `File.Replace`；gzip 魔数兼容纯文本；缺失分区跳过、单分区损坏隔离并记 Error；`ApplyStates` 内部重置运行时状态（如 `PersonHistoryManager.ApplyStates` 清 `_seenAlive`、`_lastScanYear=-1`，行 248-266）；读档后 `ZhuluYearDriverPatch.ResetYear()`、`KingdomDataExt.InvalidateKingdomCache()`、`ZhuluChineseNameService.ResetPersonNameSeed()`、`TraitManager.ResetFallenBaseline()`、`_pendingNameSync=true`（`ZhuluSavePatch.cs:126-143`）；`LlmEmperorService.ResetForNewWorld()`。
- 版本迁移：只有 v5 可读，v<5 直接拒绝并按新世界初始化（`ZhuluSaveCore.cs:174-184`）；分区内部向前兼容（新字段缺失给默认；旧皇帝串按字段数兼容解析，`OrthodoxMandateManager.cs:2114-2145`；个人史册旧分类按关键词迁移，`PersonHistoryManager.cs:274-297`）；`ZhuluPrefs`/`llm.json` 为世界无关全局文件，不参与存档迁移。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
- 证据驱动的瓶颈与手段：① **跨年帧尖峰**（一年内所有王国与全局系统同时跑）→ 按国队列分帧 4ms + 8 国上限、全局 5 阶段 × 3s（`ZhuluYearDriverPatch.cs:10-29, 73-102, 211-275`）；② **数值管道线性求值 + 并发读** → 写时复制聚合快照 + 锁 + volatile dirty（`ModifierPipeline.cs:38-102`），并有等价性/并发测试；③ **反射调用高频** → 静态缓存 FieldInfo/PropertyInfo（`OfficialRatingManager.cs:41-75`）；④ **命名热路径** → O(1) 字典、索引桶、分片同步、豁免判定从 1400 次 hasTrait 改为遍历自身特质（`ZhuluChineseNameService.cs:143-157, 206-233`；`Sync.cs:67-160`）；⑤ **史册/UI 无限增长** → 史册分层裁剪（25 年桶+小事件抽样，`ChronicleManager.cs:176-214`）、虚拟列表（`ZhuluVirtualList.cs:8-96`）、铭牌年度缓存（`NameplateTierPatch.cs:27-31`）；⑥ **存档体积与 IO** → 快照 gzip（543–767KB→约 1/8，`ZhuluSnapshotCodec.cs:11-13`）、日志/告警限频与去重（`PolicyManager.cs:1188-1206`）、插桩 2MB 截断（`ZhuluTrace.cs:13-35`）；⑦ **计划泄漏** → 年度 `PruneDeadPlans`（`ModifierPipeline.cs:120-149`）。
- 仍未解决的瓶颈（推断）：年度全量 Actor 扫描与字符串比较（`IdentityClassifier.cs:151-157`、`KejuManager.cs:554-578`）；`TickTotalWarAI` 的 O(国²) 与史册计数（`ZhuluWarService.cs:323-372`）；`GetMandateHolderId` 每次实时扫描（`OrthodoxMandateManager.cs:42-43`）；大量 `World.world.units.get` 反射/LINQ 调用；全部在主线程，大图/千年档的年度总耗时未给出实测数据（作者有 `ZhuluBenchmark` 每 10 年输出 Top5，但仓库无运行日志样本）。

**(10) 若要在该项目加「上帝权力/新玩法」，最小侵入扩展点在哪？**
- **纯数值型 Buff（如新上帝力量给某国加成）**：新增/复用 `ModifierChannels` 通道 → 在 `modifier` 消费者 Postfix 读取（或直接 `ModifierPipeline.Instance.RegisterPlan` 一个 `SourceId = "god_power_xxx"` 的计划，`ModifierPipeline.cs:104-118`）；若是持续性全局效果，可设 `TargetKingdomId = null`（全局计划）；交互按钮放 `ZhuluBootstrap.RegisterPowerBarTab` 的 Tab 与 `SetLayout` 白名单（`ZhuluBootstrap.cs:302-361`），窗口按 `WindowCreator` + `ZhuluScrollWindowBase` 新建并在 `Main` 加窗口 ID 常量。
- **新年度玩法系统（如“灾害/祭祀/变法”）**：新建 `Domain/XxxManager : ISnapshotSection<XxxManager.XxxState>`（注册到 `EnsureSchemaRegistered`），在 `ZhuluYearDriverPatch.ProcessKingdomYear` 或 `RunGlobalYearIfDue` 的阶段表加一行（`ZhuluYearDriverPatch.cs:106-149, 222-273`）；若有时序依赖，插入到合适位置；所有概率用 `DeterministicRandom.Roll01`；对外数值走 `ModifierPipeline`；写史册用 `ChronicleManager.AddEntry`；UI 通过 `ZhuluYearEvents` 订阅刷新。
- **新原生交互（改造原版行为）**：新建 `Scripts/Adapters/XxxPatch.cs`，优先用 `[HarmonyPatch(typeof(...))]` 的 `typeof` 形式；涉及 internal 或非 public 方法用 `AccessTools.Method` 手工 `Mount`；补丁类**必须**在 `ZhuluPatchRegistry.Purposes` 登记；内部方法手工项加入 `BuildEntries` 的手工列表；若改了关键 API，在 `ZhuluCompatibilityReport.Run` 加 `CheckMethod`；用 `ZhuluGuard` 或 `LogRateLimited` 保留异常可见性。
- **新 UI 入口**：窗口注册（`Main.cs` 常量 + `ZhuluBootstrap.RegisterWindows`）、神力栏按钮（`RegisterPowerBarTab` 的 `CreateSimpleButton` + `AddPowerButton` + `SetLayout` 白名单 + `ScrollWindow.showWindow`）、王国窗口侧栏（`KingdomWindowTabsPatch` 的 8 按钮列表与 `RouteDestination` 枚举）、或 `UiRouter` 新路由 + `ViewModels` 只读投影。
- **新数据/配置**：给 `ZhuluConfig` 加开关字段、`Load/Save` 各加一行、`FeatureFlags.json` 加默认键（并加 `FeatureFlagRoundtripTests` 断言）；新增 JSON 数据要注意目前只有 `Policies/EraNames/ChineseNames/NamingExempt` 真正被读，其他 JSON 未接线（§14）。
- **最小侵入点总结**：`ModifierPipeline.RegisterPlan` ＋ 一个新 `ISnapshotSection` ＋ `ZhuluYearDriverPatch` 年度表一行 ＋ 可选一个 Harmony 补丁（经 `ZhuluPatchRegistry`）＋ UI 窗口；通常不需要改 `SaveCore`、`WarfarePatches` 或既有管理器。
