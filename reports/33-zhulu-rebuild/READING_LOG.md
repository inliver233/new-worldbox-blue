# 33-zhulu-rebuild 逐文件精读台账（READING_LOG）

> 说明：「全文」= 用 Read 分段通读整文件；「分段」= 只读关键区段（并在括号注明行段）；「检索」= 仅用 rg/抽样核对符号、常量或签名。行数取自 `wc -l`。路径相对 `repos/33-zhulu-rebuild/`。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `Scripts/Main.cs` | 270 | 全文 | 生命周期/调度入口 | OnModLoad 六步装配；Update 每帧跑年度队列 4ms、每 3s 跑全局事务；年份回退=新世界重建信号；换君观察联动 6 个系统 | `Main.cs:44-123, 125-184, 186-237` |
| `Scripts/Core/ZhuluBootstrap.cs` | 437 | 全文 | 启动注册/本地化/窗口/贴图/Tab | 14 个窗口 ID 用 WindowCreator 注册并逐项隔离；`SetLayout` 是显式白名单；`InjectAllUiTextures` 全量注入 158 贴图；本地化全硬编码 LM | `ZhuluBootstrap.cs:195-249, 260-299, 302-361, 313` |
| `Scripts/Core/ZhuluPatchRegistry.cs` | 300 | 全文 | 补丁治理 | 用途登记表 + 测试强制；反射扫描属性补丁 + 5 个手工项；`patch_mask.txt` 运行期二分屏蔽；逐项隔离 `InstallReport` | `ZhuluPatchRegistry.cs:56-109, 136-180, 183-207, 258-298` |
| `Scripts/Core/ZhuluConfig.cs` | 210 | 全文 | 配置/回滚开关 | 手写逐行 JSON 解析与重写；29 个开关（含 F6/P1-3/F1/F9 回滚开关）；`keju_interval_years` 5–10 钳制 | `ZhuluConfig.cs:20-66, 100-146, 149-193` |
| `Scripts/Core/ZhuluContext.cs` | 81 | 全文 | 上下文/日志 | `LogRateLimited` 限频；`Emit` 吞日志通道异常绝不外抛（单测进程 Debug.Log 会抛） | `ZhuluContext.cs:17-25, 35-79` |
| `Scripts/Core/ZhuluTime.cs` | 26 | 全文 | 时间权威 | 只用 `Date.getCurrentYear()`；禁止 `getCurWorldTime()/365f` 与 internal `MapStats` | `ZhuluTime.cs:6-24` |
| `Scripts/Core/DeterministicRandom.cs` | 67 | 全文 | 确定性随机 | FNV-1a(种子,年,盐)+黄金比例终混→24 位定点；同输入恒同输出，防 SL、零共享状态；`PerturbPercent` 卷面扰动 | `DeterministicRandom.cs:13-66` |
| `Scripts/Core/ZhuluYearEvents.cs` | 48 | 全文 | 年度事件总线 | 单发点跨年广播，订阅者逐个 try/catch 隔离；Subscribe 幂等；暂停即无事件 | `ZhuluYearEvents.cs:13-47` |
| `Scripts/Core/ZhuluGuard.cs` | 44 | 全文 | 异常治理 | 空 catch 治理：吞异常但 30s 限频告警；自述全库约 570 处空 catch | `ZhuluGuard.cs:6-43` |
| `Scripts/Core/ZhuluTrace.cs` | 38 | 全文 | 插桩 | 追加写 `.runtime/*.csv`，UTF-8 无 BOM，>2MB 停写守卫 | `ZhuluTrace.cs:11-37` |
| `Scripts/Core/ZhuluBenchmark.cs` | 105 | 全文 | 性能计时 | `Measure(name, action)` 热路径零 new；每 10 年输出平均/峰值 Top5 | `ZhuluBenchmark.cs:28-94` |
| `Scripts/Core/ZhuluCompatibilityReport.cs` | 235 | 全文 | 启动自检 | 检查关键 API 存在与补丁真挂载（`Harmony.GetPatchInfo` owner）；缺失升 Error 点名；快照分区期望 23（实际注册 25，已漂移） | `ZhuluCompatibilityReport.cs:29-129, 211-233, 41-44` |
| `Scripts/Core/ZhuluModConfig.cs` | 56 | 全文 | NML ModConfig | 仅 `SplitEventsEnabled` 一项，回调反射同步；注释/字段默认值自相矛盾 | `ZhuluModConfig.cs:14-24, 39-54` |
| `Scripts/Gameplay/ModifierPipeline.cs` | 219 | 全文 | 数值管道 | `(base+ΣAdd)×ΠMult`；写时复制 `AggSnapshot` + 锁 + volatile dirty；`default(Agg).Mult=0` 陷阱；`Suspended` 软回滚；年度修剪死计划 | `ModifierPipeline.cs:19-23, 43-102, 104-149, 163-217` |
| `Scripts/Gameplay/ModifierChannels.cs` | 53 | 全文 | 通道常量 | 15 个通道常量的语义/单位/消费方注释；乘算清单；删除死声明的教训 | `ModifierChannels.cs:5-52` |
| `Scripts/Persistence/ZhuluSaveCore.cs` | 446 | 全文 | 存档核心 | 25 分区注册；strict_save 抛异常阻断宿主保存；原子写 `.tmp`+`File.Replace`；3 代备份；v<5 硬切；world_id 双写反射 internal `map_stats` | `ZhuluSaveCore.cs:55-158, 164-242, 271-369, 407-444` |
| `Scripts/Persistence/ZhuluSaveSchema.cs` | 141 | 全文 | 快照引擎 | `ISnapshotSection<TState>` 两方法；注册表驱动收集/恢复；JToken→强类型显式转换；缺段跳过、单区损坏隔离 | `ZhuluSaveSchema.cs:10-39, 67-132` |
| `Scripts/Persistence/ZhuluSnapshotV5.cs` | 46 | 全文 | 快照容器 | Version=5 硬切；`Sections: Dictionary<string,object>`；旧格式返回 null | `ZhuluSnapshotV5.cs:8-45` |
| `Scripts/Persistence/ZhuluSnapshotCodec.cs` | 62 | 全文 | 存储编码 | gzip 魔数 `1F 8B` 自动识别；543–767KB→约 1/8；关闭开关即回纯 JSON | `ZhuluSnapshotCodec.cs:11-60` |
| `Scripts/Persistence/ZhuluSnapshot.cs` | 157 | 全文 | 旧 v4 容器 | v4 时代大平铺字段；注释说明已降级为内存中转；`custom_data` 读档时序不可靠的证词 | `ZhuluSnapshot.cs:7-18, 18-156` |
| `Scripts/Persistence/KingdomDataExt.cs` | 123 | 全文 | 王国扩展存储 | `zlr_` 前缀统一；按年缓存 `FindKingdomById` 与读档失效；测试辅助 | `KingdomDataExt.cs:7-57, 59-121` |
| `Scripts/Persistence/ZhuluPreferences.cs` | 78 | 全文 | UI 偏好 | `.runtime/ui_prefs.json` 全局偏好不入快照；写穿；IO 失败降级内存态 | `ZhuluPreferences.cs:8-77` |
| `Scripts/Adapters/ZhuluYearDriverPatch.cs` | 452 | 全文 | 年度驱动 | Dictionary 合并队列防重复结算；4ms+8 国双停止；14 系统顺序与依赖注释；全局 5 阶段；叛军命名与转正 | `ZhuluYearDriverPatch.cs:19-149, 211-275, 291-388` |
| `Scripts/Adapters/ZhuluSavePatch.cs` | 219 | 全文 | 存档钩子 | 4 个手工 Mount；strict_save 异常上抛阻断；读档时 World.world 还是旧世界→`_pendingNameSync` 推迟；新世界重置 | `ZhuluSavePatch.cs:32-93, 102-217` |
| `Scripts/Adapters/WorldBoxReadOnlyAdapter.cs` | 327 | 全文 | 只读适配器 | 四维=基础×0.5+最终×0.5 的标定理由；`CaptureWorldSnapshot/CaptureKingdomCitizens`；取不到用 fallback | `WorldBoxReadOnlyAdapter.cs:113-144, 156-237, 269-325` |
| `Scripts/Adapters/NativeModifierPatches.cs` | 250 | 全文 | 原生数值补丁 | 7 个 Postfix：忠诚/税收/兵员/好感/建筑耐久/人口上限/城市上限保底（天命按天命值分档 8→30） | `NativeModifierPatches.cs:37-249` |
| `Scripts/Adapters/CombatChannelPatches.cs` | 70 | 全文 | 战斗通道 | `Actor.updateStats` Postfix 乘算 damage/health/speed、加算 armor；`RefreshKingdom` 反射重算全军 | `CombatChannelPatches.cs:21-69` |
| `Scripts/Adapters/DegenerateCityGuardPatch.cs` | 135 | 全文 | 原生退化守卫 | 9 个 `Finalizer` 吞 NRE；v3 字符串类型名解析失败教训（typeof 强引用）；稳定度通道 Postfix | `DegenerateCityGuardPatch.cs:9-135` |
| `Scripts/Adapters/SplitEventsPatch.cs` | 63 | 全文 | 原版分裂开关 | 包装 3 个分裂谋划的 `check_is_possible` 与 `action`；注释默认值与代码矛盾 | `SplitEventsPatch.cs:13-61` |
| `Scripts/Adapters/CityMakeOwnKingdomPatch.cs` | 132 | 全文 | 分裂来源监控/门控 | 监控城市自立；`checkKingdomChaos/checkShatteredCrownEvent` 前缀门控；天命≥40/稳定≥40 不裂；按年缓存 | `CityMakeOwnKingdomPatch.cs:13-132` |
| `Scripts/Adapters/NoHeirSuccessionPatch.cs` | 303（读 1–200+ 检索） | 分段 | 无嗣继承接入 | 探针实证调用链；Prefix 永远放行；篡位 setKing / 分裂扣稳定 −15；回查 Harmony 补丁表；`.runtime/no_heir.log` | `NoHeirSuccessionPatch.cs:12-155` |
| `Scripts/Adapters/WarfarePatches.cs` | 975（读 1–230 + 签名/常量） | 分段 | 战争补丁组 | newWar/startWar/endWar/War.update 四钩子；禁联盟与原版战争谋划；`BehCheckPlotProgress` 兜底；`WarfareSection` 快照 | `WarfarePatches.cs:25-226, 938-975` |
| `Scripts/Adapters/KingTraitPatch.cs` | 75 | 全文 | 换君即时处理 | `setKing` 前缀用 `__state` 传旧君（替代 static 字段）；新王清官/储特质、亡国→复国；旧君 `ClearReignOnlyTraits` | `KingTraitPatch.cs:17-73` |
| `Scripts/Adapters/KingSapientGatePatch.cs` | 65 | 全文 | 立王拦截 | 船/载具不得为王（`asset.is_boat`/`isSapient`/`civ`），非智慧候选改选本国智慧生物 | `KingSapientGatePatch.cs:13-63` |
| `Scripts/Adapters/KingdomWindowTabsPatch.cs` | 270（读 1–140） | 分段 | 王国窗口侧栏 | `showStatsRows` Postfix 挂 `zl_right_side` 8 个按钮并每次重绑；`SelectedMetas.selected_kingdom` 权威源 | `KingdomWindowTabsPatch.cs:18-150` |
| `Scripts/Adapters/NameplateTierPatch.cs` | 303（读 1–130） | 分段 | 地图铭牌爵位 | 只改显示文本不改存档国名；`_icon_special` 槽位盖章；`ConditionalWeakTable` 处理池化铭牌；年度 tier 缓存 | `NameplateTierPatch.cs:17-130` |
| `Scripts/Assets/ZhuluAssetLoader.cs` | 73 | 全文 | 贴图加载 | 读 PNG→Texture2D→Sprite；缓存；全局子目录兜底 | `ZhuluAssetLoader.cs:12-72` |
| `Scripts/Assets/ZhuluSpriteInjector.cs` | 52 | 全文 | 贴图注入 | 进程内 HashSet 去重；重复键视为幂等；失败移出允许重试 | `ZhuluSpriteInjector.cs:8-50` |
| `Scripts/Domain/KingdomCivilizationService.cs` | 331 | 全文 | 双体制权威 | 人类/兽人固定；其他种按 WorldId 哈希默认；≥60% 主体种族迟滞；自愈与 `RebindByRuler` | `KingdomCivilizationService.cs:38-177, 247-300` |
| `Scripts/Domain/RegimeManager.cs` | 405 | 全文 | 中央权力/称号 | 五档与政策效能 0.85~1.10；权力目标十项公式与 15% 渐进 ±5；称号按特质权威；`power_trace.csv` | `RegimeManager.cs:9-221, 230-403` |
| `Scripts/Domain/ZhuluTierService.cs` | 278 | 全文 | 东方五等爵 | 国力点=城×6+人口÷40；阈值 55/35/20/10；10 年确认、60% 降级缓冲；互斥特质 | `ZhuluTierService.cs:44-65, 180-276` |
| `Scripts/Domain/NomadicTierService.cs` | 159 | 全文 | 游牧六级 | 与东方同构阈值；王庭=天眷；称号表；`EnsureTierTrait` | `NomadicTierService.cs:7-157` |
| `Scripts/Domain/ZhuluLiZhiService.cs` | 157 | 全文 | 礼治 | 政策 LiZhiBonus+祭祀累积分（上限 30）+德行−失道；10 年冷却祭祖/祭天耗金；篡位清零 | `ZhuluLiZhiService.cs:8-155` |
| `Scripts/Domain/ZhuluDiplomacyService.cs` | 178 | 全文 | 邦交 | 停战/NAP 各 5 年，AI 3%/年好感>50；朝贡=min(人口÷2,岁入×25%)×宗主等级；真转账 | `ZhuluDiplomacyService.cs:14-176` |
| `Scripts/Domain/StabilityManager.cs` | 234 | 全文 | 稳定度 | 目标值各项；±50 软饱和；惯性 0.8/0.2；税收=1+(v−50)×0.004、忠诚=(v−50)×0.4 写管道 | `StabilityManager.cs:43-59, 68-199` |
| `Scripts/Domain/MandateManager.cs` | 96 | 全文 | 天命 UI 适配壳 | 已废弃 `TickAll` 空壳；按体制转发东方/游牧数据 | `MandateManager.cs:17-95` |
| `Scripts/Domain/ZhuluRebelService.cs` | 34 | 全文 | 叛军体制 | 判定=`zlr_rebel_named`=="1"；称号「渠帅」「叛军」；转正清标记 | `ZhuluRebelService.cs:7-33` |
| `Scripts/Domain/WarGateway.cs` | 158 | 全文 | 战争网关 | 9 类白名单；同时主动战上限 2；战力比 ≥0.7；停战/NAP 禁宣；厌战 50/30 门槛 | `WarGateway.cs:13-156` |
| `Scripts/Domain/WarScoreRules.cs` | 72 | 全文 | 战争分数纯函数 | 15/20/−1；击杀差÷2；僵持带 0.8–1.25；白和概率公式与 0.45 上限 | `WarScoreRules.cs:11-71` |
| `Scripts/Domain/NoHeirResolver.cs` | 169 | 全文 | 无嗣判定纯函数 | 两套加权分（篡位 0.40/0.20/0.25/0.15，分裂 0.30/0.25/0.20/0.25）；天命抑制；阈值 50/40 | `NoHeirResolver.cs:61-167` |
| `Scripts/Domain/ChronicleManager.cs` | 354 | 全文 | 史册 | 16 类事件；竖线串+去重；25 年维护桶分层裁剪（永久/重要/小事件分桶抽样）；亡国归档 | `ChronicleManager.cs:9-31, 75-129, 159-214` |
| `Scripts/Domain/EraNameService.cs` | 131 | 全文 | 年号 | 排除分类名与单字；池耗尽清空重用；`__global__` 快照 | `EraNameService.cs:23-59, 62-76, 93-108` |
| `Scripts/Domain/DynastyObserver.cs` | 341 | 全文 | 换君/改朝 | 5 类继承分类；`ProcessDynastyChange` 跨体系/天命/清洗/权力重置 60/改国号；前朝宗室标记 | `DynastyObserver.cs:90-201, 207-338` |
| `Scripts/Domain/PersonHistoryManager.cs` | 335 | 全文 | 个人史册 | 六分类；普通人只生死、详记才事件；80 字/50 条上限；年度生/死扫描与旧分类迁移 | `PersonHistoryManager.cs:22-31, 83-220, 274-297` |
| `Scripts/Domain/OfficialRatingManager.cs` | 270 | 全文 | 考课评分 | 4 维混合 0.5/0.5；官职权重表；分段线性 16/30/45/60；年龄修正；两套系数表；反射缓存 | `OfficialRatingManager.cs:27-75, 131-268` |
| `Scripts/Domain/OrthodoxMandateManager.cs` | 2951（读 1–1060、1890–2149 + 方法签名） | 分段 | 正统天命/谥法/朝代史 | TickAll；天命目标公式与 0.9/0.1 惯性；转移/资格/保护期 8；授命/篡位/换帝；忠诚档位；谥法引擎方法与测试锚点 | `OrthodoxMandateManager.cs:19-150, 226-346, 379-473, 530-646, 725-807, 817-893, 1896-2149` |
| `Scripts/Domain/NomadicMandateManager.cs` | 1090（读 1–240 + 签名） | 分段 | 长生天眷 | 与东方同构；`KhanRecord/CourtRecord`；`OpenKhan/CloseKhan` 回溯史册；草原史评九等第 | `NomadicMandateManager.cs:12-240, 510, 935-956` |
| `Scripts/Domain/PolicyManager.cs` | 1798（读 1–220、1000–1465 + 签名） | 分段 | 国策 | 内置+JSON 合并语义；`PolicyDefinition` 全字段；IssuePolicy 全流程/放缩/协同/稳定注入；Revoke 退费；TickAutoEnact | `PolicyManager.cs:12-50, 96-173, 1017-1085, 1088-1465` |
| `Scripts/Domain/OfficeManager.cs` | 1229（读 1–180、728–1067 + 签名） | 分段 | 官制 | 七席/地方三席；`GetExpectedSeats` 1/3/5/7；任期 25/45/保护 3；自动选拔+门第修正；政绩与军功；`ProcessAutoSelection` | `OfficeManager.cs:10-29, 40-186, 728-947, 1003-1067` |
| `Scripts/Domain/KejuManager.cs` | 1103（读 1–590 + 签名） | 分段 | 科举/武举 | 三级 5 年制（round 1/3/0）；功名归一；开科费 7~20 金；录取名额+吏部通道；`fairMode`；武举反射实授队长+45 年任期 | `KejuManager.cs:23-256, 267-476, 540-589` |
| `Scripts/Domain/FactionPoliticsManager.cs` | 1785（读 1–200、300–720、1290–1720 + 签名） | 分段 | 党争/朝议/政变 | `PoliticsState` 字段；事件冷却/世仇；`ShouldTriggerCoup` 纯函数；朝议 12 议题与辩手评分；风味事件；政变与继承选人 | `FactionPoliticsManager.cs:31-143, 357-470, 529-650, 1301-1429, 1549-1667` |
| `Scripts/Domain/FactionManager.cs` | 699（读 1–300） | 分段 | 派系骨架 | 四固定党+自建党；五轴立场默认值；按位阶/游牧显示名；年度建党/聚合/党魁 | `FactionManager.cs:21-300` |
| `Scripts/Domain/CorruptionManager.cs` | 543（读 1–300） | 分段 | 腐败/权势 | 权势增长与软顶；腐败增长/特质/君主/天命/体制修正与自然消退；管道效果；权臣事件阈值 70/60/45 | `CorruptionManager.cs:42-173, 204-300` |
| `Scripts/Domain/SuccessionManager.cs` | 763（读 1–300） | 分段 | 继承 | 常量 30 年/10%/国力 90/摄政 level 5；王室繁衍托底；SelectHeir 优先链与尊长排除；禅让开关 | `SuccessionManager.cs:23-41, 49-276` |
| `Scripts/Domain/TraitManager.cs` | 1129（读 1–330） | 分段 | 特质 | 全部特质 ID 与图标映射；图标注入与 `getSprite` 覆盖补丁；RegisterAll 属性加成 | `TraitManager.cs:26-190, 225-330` |
| `Scripts/Domain/KingdomExt.cs` | 366（读 1–220） | 分段 | 王国扩展 | 国名权威合并/手动名；`GetEffectiveCities`（曾为王≥6/帝≥12）；`GetStoredName` 天命朝/王庭；快照 section 尾部 | `KingdomExt.cs:25-220, 323` |
| `Scripts/Domain/ZhuluWarService.cs` | 1878（读 1–140、140–560、958–1176 + 签名） | 分段 | 战争服务 | 常量全表；厌战；分数评估与档位 75/50/30；全面战五门；TickAllWars 分流；结算/割城/赔款分期/战争类型系数 | `ZhuluWarService.cs:19-140, 144-291, 380-560, 958-1176` |
| `Scripts/Domain/TreasuryManager.cs` | 561（读 1–220） | 分段 | 财政 | 全部参数集中区（0.30、规模 log、俸禄/维护/宫廷/军费/赔款）；`TreasuryReport`；一次性费用与退费台账 | `TreasuryManager.cs:10-24, 36-113, 155-209` |
| `Scripts/Domain/ClaimManager.cs` | 776（读 1–140） | 分段 | 宣称 | `ClaimRecord`；有效期 50/冷却 10/战后 3；PlotAsset 两个谋划注册与本地化 | `ClaimManager.cs:13-135` |
| `Scripts/Domain/VassalManager.cs` | 1193（读 1–120） | 分段 | 附庸 | 防链式附庸；ForceMakeVassal 改色/史册/互入战争；赈济参数 | `VassalManager.cs:22-119` |
| `Scripts/Domain/IdentityClassifier.cs` | 370（读 1–200） | 分段 | 身份 | 六类身份优先级；世家/寒门；图标注入与特例；年度刷新与 `RefreshActor` | `IdentityClassifier.cs:16-200` |
| `Scripts/Domain/ShiCandidateProvider.cs` | 350（读 1–150） | 分段 | 谥法候选集 | 四类谥字核心/扩展池；庙号池；`Classify` 条件链（恶>悯>平>美） | `ShiCandidateProvider.cs:7-150` |
| `Scripts/Domain/EmperorTrackSampler.cs` | 168 | 全文 | 帝王轨迹 | 采样幂等/升序；`Peak`；`Shape` 阈值 1.2/0.7；`Condense` 抽稀保留首尾+峰值 | `EmperorTrackSampler.cs:11-166` |
| `Scripts/Interop/LlmEmperorService.cs` | 454（读 1–260） | 分段 | AI 史官队列 | 串行 worker + 主线程 Pump；幂等键；每局上限 100；熔断拒绝不耗额度；`LlmAiStatus` 四态；`OnCommentApplied` 回写 | `LlmEmperorService.cs:8-260` |
| `Scripts/Interop/LlmClient.cs` | 270（读 1–160） | 分段 | LLM 客户端 | 失败分类与重试策略；401/403 熔断不重试；空 Key 支持本地端点；finish_reason=length 诊断；永不抛异常 | `LlmClient.cs:39-160` |
| `Scripts/Interop/LlmProtocol.cs` | 397（读 1–100） | 分段 | 协议适配 | 三协议枚举/`ILlmProtocol` 纯函数；Chat 路径自动补 `/v1/chat/completions`；不传 max_tokens 规避推理模型 | `LlmProtocol.cs:9-100` |
| `Scripts/Interop/LlmPromptBuilder.cs` | 281（读 1–130） | 分段 | 提示词 | 十种笔法+门控+确定性选择；只给事实/候选集；三体反差示例；禁用术语清单；JSON 输出契约 | `LlmPromptBuilder.cs:14-124` |
| `Scripts/Interop/ZhuluInterop.cs` | 199（读 1–120） | 分段 | 外部门面 | `ApiVersion=1`；契约纪律；反射读私有 `_history`；`EmperorInfo` 只读快照 | `ZhuluInterop.cs:7-120` |
| `Scripts/Naming/ZhuluChineseNameService.cs` | 258（部分 partial 主文件） | 全文 | 命名服务主体 | 游牧词池；多对象字典；独立 `System.Random`；豁免前缀改为遍历自身特质；O(431)→桶索引字段 | `ZhuluChineseNameService.cs:14-233` |
| `Scripts/Naming/ZhuluChineseNamePatches.cs` | 443（读 1–260） | 分段 | 命名补丁 | 15+ 个生成后置全用 `Priority.First`；`set_name` 捕获修复（参数个数错教训）；`ActorNamePostfix` 直赋权威名 | `ZhuluChineseNamePatches.cs:13-260` |
| `Scripts/Naming/ZhuluChineseNameService.Sync.cs` | 201（读 60–160） | 分段 | 名字同步 | `TickAuthority` 分片 1/3×3 轮≈90s；每 10 tick 清理；王国名同步按 3 相位片；外部改名双保险 | `ZhuluChineseNameService.Sync.cs:67-160` |
| `Scripts/Presentation/Routing/UiRouter.cs` | 64 | 全文 | 路由 | 15 个 `RouteDestination`；`RouteState` 含国王/人物/官席/子页/刷新 token；变更事件 | `UiRouter.cs:5-63` |
| `Scripts/Presentation/ViewModels/KingdomStateVm.cs` | 352 | 全文 | 只读 VM | 五张可解释卡（主因+详细公式）；游牧走天眷数据；`CreateMockSample` 兜底 | `KingdomStateVm.cs:10-351` |
| `Scripts/UI/ZhuluScrollWindowBase.cs` | 280（读 1–150） | 分段 | 窗口骨架 | 13 窗口公共骨架；隐藏原版 tabs；RectMask2D（透明 Mask 踩坑）；牌匾拖拽；VLG+CSF | `ZhuluScrollWindowBase.cs:16-150` |
| `Scripts/UI/ZhuluVirtualList.cs` | 120 | 全文 | 虚拟列表 | 固定行高、可见区±1、滚出销毁非池化；任意条数存活≈可见行+2 | `ZhuluVirtualList.cs:15-119` |
| `Scripts/UI/Windows/ZhuluSettingsWindow.cs` | 431（读 1–80） | 分段 | 设置窗 | v3 设置行风格；骨架收敛；`ContentTopBand/WantsScrollbar` 覆盖 | `ZhuluSettingsWindow.cs:15-80` |
| `Configs/FeatureFlags.json` | 30 | 全文 | 开关 | 29 键；与代码默认有差异（abdication=false、mandate_tick=5） | `Configs/FeatureFlags.json:1-30` |
| `Configs/Policies.json` | 312 | 抽样（前 60 + 计数 31 项） | 国策数据 | 字段完整含 upkeepPct；与内置定义合并覆盖 | `Configs/Policies.json:1-60` |
| `Configs/Offices.json` | 115 | 抽样（前 60） | 官制数据 | tiers/seats/titles；**源码无读取点**（疑似设计表） | `Configs/Offices.json:1-60` |
| `Configs/Traits.json` | 84 | 全文 | 特质数据 | 10 特质含 `condition` 字段；**源码无读取点** | `Configs/Traits.json:1-84` |
| `Configs/EraNames.json` | 623 | 抽样（键结构+前 40） | 年号/谥字 | 年号池 + 美/恶谥与庙号；`EraNameService` 解析并排除分类名与单字 | `Configs/EraNames.json:1-40` |
| `Configs/ChineseNames.json` | 1917 | 抽样（键结构+前 30） | 命名词库 | 16 类词池（surnames 433 行、compoundSurnames、given、city/realm/clan/culture 等） | `Configs/ChineseNames.json:2-1222` |
| `Configs/NamingExempt.json` | 12 | 全文 | 命名豁免 | 外部 mod 豁免前缀列表（含 `*` 规则）；消费点当前被注释 | `Configs/NamingExempt.json:1-12` |
| `Configs/UiLayout.json` | 9 | 全文 | UI 版式 | 比例参数；**源码无读取点** | `Configs/UiLayout.json:1-9` |
| `Locales/zh.json` | 23 | 全文 | 本地化 | 窗口键值表；与代码 `LM.AddToCurrentLocale` 重复 | `Locales/zh.json:1-23` |
| `default_config.json` | 10 | 全文 | NML 配置 | `SplitEventsEnabled` SWITCH false + Callback | `default_config.json:1-10` |
| `mod.json` | 12 | 全文 | NML 清单 | GUID、版本 1.3.0、targetGameBuild 549、无依赖/不兼容 | `mod.json:1-12` |
| `README.md` / `逐鹿玩法速览.txt` | 44 / 35 | 全文 | 产品说明 | 双体系规则速览与已知限制（永恒王朝、100 年战争常态）；营销口径不作结论 | `README.md:1-44`；`逐鹿玩法速览.txt:1-35` |
| `ZhuluRebuild.csproj` / `Tests/ZhuluRebuild.Tests.csproj` | 78 / 59 | 全文 | 构建 | net48 引用游戏 DLL/Private=False；Tests 用 net10.0-windows 引用主工程与游戏 DLL | `ZhuluRebuild.csproj:5-78`；`Tests/ZhuluRebuild.Tests.csproj:1-59` |
| `Tests/TestRunner.cs` | 111 | 全文 | 测试运行器 | 零依赖断言器；41 个 `RunSuite` 清单（契约守护/等价性/LLM 等） | `Tests/TestRunner.cs:38-90` |
| `Tests/DomainTests.cs` | 569（读 1–120） | 分段 | 领域测试 | 评分边界/政体档/稳定度文案/天命文案/谥法 `ScoreReign` 用例 | `Tests/DomainTests.cs:12-126` |
| `Tests/PatchRegistryTests.cs` | 110 | 全文 | 补丁治理测试 | 用途登记完整性、Id 唯一、手工项=5、与程序集实际补丁类逐一比对、屏蔽计划（8 条断言） | `Tests/PatchRegistryTests.cs:1-110` |
| `Tests/ModifierPipelineEquivalenceTests.cs` | 196（读 1–90） | 分段 | 管道测试 | 缓存开/关两条路径 200 计划随机对拍 + 失效链 + 并发回归 | `Tests/ModifierPipelineEquivalenceTests.cs:24-90` |
| `Tests/SchemaV5Tests.cs` | 153（读 1–80） | 分段 | 快照测试 | POCO 往返保真（含竖线/引号/中文键/默认值）；字符串载荷；缺段跳过；旧版拒绝；重名注册幂等 | `Tests/SchemaV5Tests.cs:42-80` |
| `web/worldbox-like.html` | 610（抽样 1–80 + 函数索引） | 检索 | 无关 JS 原型 | `hash2/vnoise/fbm` 三层噪声（0.6/0.3/0.1）、`genWorld/simTick/updateDynasty`；不被 C# 工程引用 | `web/worldbox-like.html:145-279, 423` |

## 未读文件与原因

- **超大 Domain 文件的剩余区段**：`OrthodoxMandateManager.cs` 的谥法/史评引擎（约 2,227–2,933 行，仅读注释头与测试引用）、`NomadicMandateManager.cs` 的 `TickAll/授眷/转移` 实现（约 240–935 行）、`PolicyManager.cs` 的 `AutoEnactForKingdom` 细节、`FactionPoliticsManager.cs` 的 `TryEvents/RefreshFavor/KingPromotion/ApplyTopicEffect/TryLinkDebatePolicy`（约 720–1290 行）、`ZhuluWarService.cs` 的 `EvaluateMandateWar/EvaluatePunitiveWar/EvaluateGenericPeace/ApplyAnnualWarPressure/GetPeaceWillingness`（约 560–958 行、1176–1878 行）、`OfficeManager.cs` 的 `AppointOfficer/DismissOfficer`（约 386–728 行）、`KejuManager.cs` 的 `ScoreLevel/FillVacancies`（约 590–1060 行）、`TraitManager.cs` 的 `OnKingdomYear/OnGlobalYear`（约 330–1129 行）、`FamilyRegistry.cs` 全文（只读类头与签名）、`VassalManager.cs` 其余（约 120–1193 行）、`ClaimManager.cs` 其余（约 140–776 行）、`CorruptionManager.cs` 的 `TriggerUsurpation` 等（约 300–543 行）、`SuccessionManager.cs` 的 `CheckAbdication/TickRegency`（约 300–763 行）、`OfficialRatingManager` 之外的小型管理器如 `CityLeaderService/RoyalRegistry/KinshipTracker/RoyalClanTraitManager/ClanMemberCapEnforcer/CityCrashWatchdog/WarfareManager/ZhuluWorldTip` 仅看签名。原因：预算内优先覆盖跨系统主干与设计决策，这些区段多为遵循同一模式的规则/持久化实现，已在报告与附录中标注未验证。
- **`Scripts/Naming/` 其余 9 个 partial**（`Gen/Actor/Family/Naming/Objects/Surname/Util` 等约 3,100 行）：仅读主文件、补丁与 `Sync.cs` 关键段；原因同上，且其行为已由「反编译实锤的补丁挂载 + 独立随机源 + 分片同步」概括。
- **`Scripts/UI/` 约 17,000 行**：除 `ZhuluScrollWindowBase`、`ZhuluVirtualList`、`UiRouter`、`KingdomStateVm`、`ZhuluSettingsWindow` 头部外未读；原因：UI 属表现层，核心架构（骨架/虚拟列表/路由/VM）已提取，具体窗口布局对自研引擎可迁移性低。
- **`Scripts/Interop/` 的 `LlmResponseValidator/LlmConfigStore/LlmChronicleStore/LlmCommentStore` 全文**：仅检索关键行/读片段；`LlmEmperorService`、`LlmClient`、`LlmProtocol`、`LlmPromptBuilder` 已读核心。
- **`Tests/` 其余 18 个测试文件**、`Tests/ilscan/Program.cs`：只读 `TestRunner` 的套件列表与 4 个测试；未运行。
- **美术资源 158 张 PNG、`icon.png`**：未查看像素内容（仅统计数量与目录结构）。
- **`web/worldbox-like.html` 未全读**：与 Mod 架构无关。
- **未读 `repos/<其他id>/`**：按任务边界禁止访问。未修改仓库任何文件、未运行仓库脚本/构建。
