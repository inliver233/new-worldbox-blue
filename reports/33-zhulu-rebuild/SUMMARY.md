# 33-zhulu-rebuild 精炼摘要

- 项目：ZhuluRebuild（逐鹿） | 来源：https://github.com/ottoelysia688-beep/ZhuluRebuild-Public | commit：`c87ee69458bbe8b018eb5c71d50ae138d6a3dd69`（2026-10-24） | 许可证：仓库无 LICENSE，授权不明
- 技术栈：C#（.NET Framework 4.8）+ WorldBox v0.51.2（build 549）+ NeoModLoader 源码模式 + Harmony（BepInEx 0Harmony）+ Newtonsoft.Json；测试工程为 net10.0-windows 零 NuGet 控制台运行器 | 规模：352 文件，175 个 `.cs`，约 6.1 万行 C#（Scripts ≈5.77 万、Tests ≈0.35 万），158 张 PNG，8 份 Configs JSON
- 架构范式：Manager 单例 + 适配器（Harmony 补丁）层 + 统一数值管道 `ModifierPipeline` + 注册表驱动快照 v5 + 原生特质承载状态；非 ECS
- 一句话定位：在不改游戏本体的前提下，用补丁与自有存档把 WorldBox 重构为「东方王朝政治模拟（五等爵、官制、科举、党争、天命、谥法、中文命名）× 游牧双体系（六级草原勋爵 + 长生天眷）」的大型玩法 Mod，并含可选大模型「AI 史官」
- 成熟度：活跃迭代后的公开快照（注释日期 2026-08-15→2026-10-24，内部有「阶段/批次/F/D 批/LlmFix」追踪标号）；可读性与注释密度极高，但设计文档缺失、部分配置未接线

## 五大精华
1. **补丁治理层**：`ZhuluPatchRegistry` 统一登记/安装/隔离/汇总全部 Harmony 补丁，`patch_mask.txt` 支持不改代码二分屏蔽，`ZhuluCompatibilityReport` 启动时用 `Harmony.GetPatchInfo` 回查真挂载；测试强制「每个补丁类都登记」（`Scripts/Core/ZhuluPatchRegistry.cs:56-109, 258-298`；`Scripts/Core/ZhuluCompatibilityReport.cs:29-129`）。
2. **两级分帧年度驱动**：`Kingdom.updateAge` Postfix 只做 O(1) 入队（`Dictionary` 覆盖合并防跨年双重结算）；`Main.Update` 每帧 4ms+8 国双停止处理，全局系统拆 5 阶段×3 秒摊完；`ZhuluYearEvents` 把跨年广播给 UI（`Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149, 211-275`；`Scripts/Core/ZhuluYearEvents.cs:13-47`）。
3. **统一数值修正管道**：`result=(base+ΣAdd)×ΠMult`，通道名集中在 `ModifierChannels`；写时复制 `AggSnapshot` 按 (通道,国家) 预聚合为 O(1)，锁内构建+只读引用发布，解决 `Kingdom.getTaxRateLocal` 非主线程并发读（`Scripts/Gameplay/ModifierPipeline.cs:48-102, 163-217`；`Scripts/Gameplay/ModifierChannels.cs:8-52`）。
4. **快照 v5 + 世界 ID 防串档**：`ISnapshotSection<TState>` 注册表驱动 25 个分区；原子写 `.tmp`+`File.Replace`、3 代备份、gzip 魔数自动识别、v<5 硬切、缺段跳过/损坏隔离；`world_id` 双写宿主 `MapStats.custom_data`（反射 internal 字段）校验防串档（`Scripts/Persistence/ZhuluSaveSchema.cs:25-132`；`ZhuluSaveCore.cs:55-242, 271-369, 407-444`）。
5. **纯函数规则 + 可解释 UI + 确定性骰**：`OfficialRatingManager` 分段评分、`NoHeirResolver` 三结局、`WarScoreRules` 战争分数/白和、`EmperorTrackSampler` 轨迹形态均为可单测纯函数；`DeterministicRandom`（FNV-1a + 年份 + 盐）使关键概率不可 SL 重掷；ViewModel 卡片带 `MainReason/DetailedFormula`（`Scripts/Domain/NoHeirResolver.cs:61-167`；`Scripts/Domain/WarScoreRules.cs:11-71`；`Scripts/Core/DeterministicRandom.cs:16-56`；`Scripts/Presentation/ViewModels/KingdomStateVm.cs:46-177`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **外部补丁登记 + 回查 + 屏蔽清单**：补丁静默失效是 Mod/插件头号风险（锚点 `Scripts/Core/ZhuluPatchRegistry.cs:56-109, 258-298`；`Scripts/Adapters/NoHeirSuccessionPatch.cs:68-79`）。
- [Must] **分帧队列（同 key 合并 + 时间/件数双停止）**：把跨年结算摊进帧预算，不丢结算、不重复（`Scripts/Adapters/ZhuluYearDriverPatch.cs:73-102`）。
- [Must] **单一数值管道（加/乘语义强制化 + 写时复制快照）**：杜绝散落乘算与并发集合异常（`Scripts/Gameplay/ModifierPipeline.cs:19-102`）。
- [Must] **快照分区 + world_id + 原子写/多代备份**：复杂状态单文件权威源、可回退、防串档（`Scripts/Persistence/ZhuluSaveSchema.cs:67-132`；`Scripts/Persistence/ZhuluSaveCore.cs:89-158, 200-209`）。
- [Should] **纯函数规则层 + 零依赖契约测试 + 可回滚开关**：`Tests/TestRunner.cs:38-90`（41 套件）、`FeatureFlagRoundtripTests`、`ModifierPipelineEquivalenceTests`、`PatchRegistryTests`、`InteropContractTests`；配置开关可让新优化一键退回旧路径（`Scripts/Core/ZhuluConfig.cs:41-60`）。

## 避坑与不要照抄 Top 3
- **不要把宿主 `custom_data` 当复杂状态权威源**：读档时序不可靠曾致天命消失/串档，最终改为全量快照 v5（`Scripts/Persistence/ZhuluSnapshot.cs:13-16`；`ZhuluSaveCore.cs:10-14`）；竖线串（`a|b|c`）逐字段拼装也被强类型 POCO 分区取代（`ZhuluSnapshotV5.cs:5-9`）。
- **不要用字符串类型名补丁或只按方法名找签名**：`HarmonyPatch("Docks",...)` 在 NML 动态程序集解析到 0Harmony 导致 5 个守卫全空枪、退化城 NRE 炸断 `CityManager.update`；`AccessTools.Method(Actor,"setName",{string})` 参数个数错使改名补丁潜伏一年（`Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`；`Scripts/Naming/ZhuluChineseNamePatches.cs:22-34`）。一律 `typeof` + 精确签名 + 回查。
- **不要让热路径反射/配置静默失败**：`ActorData/stats` 反射需缓存 `FieldInfo`（`OfficialRatingManager.cs:41-75`）；`JSON 存在即 return` 曾压制内置国策并清空礼治字段（`PolicyManager.cs:98-102, 123-130`）；全库曾约 570 处空 catch（`ZhuluGuard.cs:7`），应改用限频告警与关键路径守护。

## 独特亮点（其他项目没有的）
- **双体制同构设计**：东方与游牧共享国力点/阈值/官席/科举/国策/党争数值，仅切称号、事件文本与少量覆盖；`KingdomCivilizationService` 按主体种族 ≥60% 做迟滞自愈防体制振荡（`Scripts/Domain/KingdomCivilizationService.cs:38-177`；`ZhuluTierService.cs:180-276`；`NomadicTierService.cs:7-157`）。
- **「非确定性 LLM」纳入确定性存档**：AI 史官后台队列 + 主线程落库 + 三协议 + 401/403 熔断不重试 + 候选集约束 + 十种笔法门控 + 轨迹抽稀；评语与断代史必进快照，读档不重算翻变（`Scripts/Interop/LlmEmperorService.cs:70-260`；`LlmPromptBuilder.cs:22-124`；`LlmCommentStore.cs:25-44`）。
- **硬核「事故注释」文化**：每个修复都写「根因/实测/失败信号/`[PLACEHOLDER]` 重访条件」，如 0.51.2 主菜单新世界不触发 `generateNewMap`、`loadWorld` 时 `World.world` 仍是旧世界、`GetRecordsPublic` 返回副本致政绩恒 40（`ZhuluYearDriverPatch.cs:225-235`；`ZhuluSavePatch.cs:20-29`；`OfficeManager.cs:1010-1012`）。
- **中文命名全局接管**：`getName` Priority.First 覆盖 + 玩家改名 `set_name` 捕获 + 独立随机源不污染模拟 + 姓氏索引桶 + 分片同步（`Scripts/Naming/ZhuluChineseNamePatches.cs:13-123`；`ZhuluChineseNameService.cs:143-160, 206-233`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 模拟与 UI 解耦：用「年度事件总线 + 分帧队列」代替每帧轮询；任何长耗时年度系统必须可分片、可补完、幂等。
- 数值体系从一开始就做「单一修正管道 + 通道注册表 + 解释文本 + 确定性骰 + 可回滚开关」，否则长线迭代会被叠乘爆炸与不可复现 bug 拖垮。
- 存档架构优先：快照即权威、分区注册、世界 ID、原子写+多代备份、版本硬切与分区内向前兼容；宿主/引擎自带容器只做辅助。
- 把外部生成式能力（LLM）当异步、可熔断、可限额、结果必落档的「叙事外挂」，永远保留本地模板兜底；提示词只给事实与候选集。
- 生态与可维护性靠「补丁登记 + 竞品/契约测试 + 稳定只读门面」；并警惕超大上帝类（逐鹿多个管理器 1,000–3,000 行）与字符串键遍地。

## 局限与未验证项
- 纯静态源码调研：未编译/未运行游戏/未跑测试；注释中的数字与实测均为 `[自述]`。
- 多个 1,000–3,000 行大文件仅分段精读（OrthodoxMandateManager 读约 1,200/2,951 行、ZhuluWarService 约 800/1,878、PolicyManager 约 600/1,798、FactionPoliticsManager 约 800/1,785、OfficeManager 约 520/1,229 等），UI 约 1.7 万行仅读基类/虚拟列表/视图模型；详见 `READING_LOG.md`。
- 已确认缺陷/疑点：快照注册 25 项但自检期望 23（`ZhuluCompatibilityReport.cs:41-44`）；`SplitEventsEnabled` 注释/代码/`default_config.json` 默认值矛盾（`ZhuluModConfig.cs:14-17`）；`Offices.json`、`UiLayout.json`、`Traits.json`、`Locales/zh.json` 在源码中零引用（疑似未接线/设计表）；注释引用的 `docs/*.md`、`AI_KNOWLEDGE_BASE.md` 不在仓库；无 LICENSE。
- 原版 build 549 的 API 契约（补丁目标签名）无法在仓库外验证；`web/worldbox-like.html` 为无关单文件原型。

## 关键源码路径
- `Scripts/Main.cs:44-184` — 启动装配与每帧/每 3 秒调度
- `Scripts/Core/ZhuluPatchRegistry.cs:56-298` — 补丁登记/屏蔽/隔离安装
- `Scripts/Adapters/ZhuluYearDriverPatch.cs:19-275` — 年度分帧队列与全局 5 阶段
- `Scripts/Gameplay/ModifierPipeline.cs:48-217` — 数值管道与写时复制聚合
- `Scripts/Persistence/ZhuluSaveCore.cs:55-444` + `ZhuluSaveSchema.cs:25-132` — 快照 v5 存读/防串档/分区
- `Scripts/Domain/KingdomCivilizationService.cs:38-177` — 双体制权威与自愈
- `Scripts/Domain/OrthodoxMandateManager.cs:116-346, 379-473, 655-807, 817-893` — 天命主循环/公式/转移/朝代史
- `Scripts/Domain/PolicyManager.cs:1114-1359` — 国策颁布全流程
- `Scripts/Domain/OfficeManager.cs:728-947, 1003-1067` — 官制自动选拔与政绩升迁
- `Scripts/Domain/ZhuluWarService.cs:144-291, 380-560, 958-1129` + `WarGateway.cs:13-156` — 网关/分数/结算
- `Scripts/Domain/NoHeirResolver.cs:61-167` + `Scripts/Adapters/NoHeirSuccessionPatch.cs:29-155` — 纯函数判定 + 原版接入范本
- `Scripts/Interop/LlmEmperorService.cs:70-260` + `LlmPromptBuilder.cs:22-124` — AI 史官架构
- `Tests/PatchRegistryTests.cs` / `Tests/ModifierPipelineEquivalenceTests.cs` / `Tests/SchemaV5Tests.cs` — 契约守护时范本

## 置信度与推荐精读指数
- 置信度：**中高**（核心机制与锚点均来自实际源码精读；扣分项：大文件未全读、无法运行验证、原版 API 契约依赖作者注释、部分设计文档缺失） | 精读指数：★★★★★（对「在商业游戏上做大型玩法重构 / Mod 化架构」与「长线政治模拟数值体系」极高参考价值） | 原文报告：`reports/33-zhulu-rebuild/REPORT.md`（约 22,800 中文字）；附录 `APPENDIX.md`；精华 `ESSENCE.md`；笔记 `notes/`
