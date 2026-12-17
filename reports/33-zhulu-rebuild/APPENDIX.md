# 33-zhulu-rebuild 详实附录（APPENDIX）

> 路径相对 `repos/33-zhulu-rebuild/`。行号为写作时核对；`[自述]` 表示来自源码注释、未运行复现。

## A. 核心数据结构字段表

### A.1 `ModifierPlan`（数值修正计划，`Scripts/Gameplay/ModifierPipeline.cs:7-17`）

| 字段 | 类型 | 语义 | 布局/容器 | 备注 |
|---|---|---|---|---|
| `SourceId` | string | 来源唯一键（`policy_{kId}_{cat}`、`stability_{kId}`、`corruption_{kId}_{office}`、`office_local_tax_{kId}`、`total_war_notoriety_{id}_{year}` 等） | `List<ModifierPlan> _activePlans`（AoS） | 同一 `SourceId+TargetKingdomId` 重复注册覆盖旧项（幂等） |
| `TargetKingdomId` | string | 目标王国 ID；空串/null=全局计划 | 同上 | 年度 `PruneDeadPlans` 移除目标已灭亡的非全局计划 |
| `Channel` | string | 通道名（取 `ModifierChannels` 常量） | 聚合键：`channel` 或 `channel + "|" + kingdomId` | 严禁手写字符串（`ModifierChannels.cs:5-7`） |
| `Additive` | float | 加算修正；乘算通道填 0 | `AggSnapshot.Global/Kingdom[ch].Add` | 求和 |
| `Multiplicative` | float | 乘算倍率；加算通道填 1；`≤0` 当作 1 | `AggSnapshot...Mult` | 求积；首次插入必须初始化 1（`default(Agg).Mult==0` 陷阱） |
| `Priority` | int | 默认 100 | 未参与当前聚合 [归纳] | 预留 |
| `IsReversible` | bool | 默认 true | 未见消费点 [归纳] | 预留 |
| `Reason` | string | 可解释文本（UI/日志） | — | 例：`稳定度 65 (税收 +6%)` |

求值语义：`result = (baseValue + ΣAdditive) × ΠMultiplicative`（`ModifierPipeline.cs:19-23`）。线程模型：写操作全部在 `_aggGate` 锁内并 `_aggDirty=true`；读时若 dirty 则 `RebuildAgg()`（锁内双检），读取 `volatile AggSnapshot _aggSnapshot` 引用（`ModifierPipeline.cs:57-102, 185-196`）。`Suspended=true` 时 `RegisterPlan` 直接 return、`EvaluateChannelMultiplier` 返回 `baseValue`（`ModifierPipeline.cs:104-108, 165, 199-217`）。

### A.2 `ZhuluSnapshotV5` 与分区载荷（`Scripts/Persistence/ZhuluSnapshotV5.cs:11-45`；`ZhuluSaveSchema.cs:25-48`）

| 字段/成员 | 类型 | 语义 |
|---|---|---|
| `Version` | int | 固定 5；`<5` 时 `Deserialize` 返回 null、`Load` 拒绝恢复 |
| `WorldId` | string | 新世界 GUID（`Guid.NewGuid().ToString("N")`）；与宿主 `MapStats.custom_data["zlr_world_id"]` 比对防串档 |
| `SavedAtYear` | int | `ZhuluTime.CurrentYear` |
| `Sections` | `Dictionary<string, object>` | 分区名 → 强类型字典；JSON 读回后是 `JToken`，由 `ZhuluSaveSchema.RestoreAll` 按登记 `StateType` 显式转回 `Dictionary<string, TState>` |
| `ISnapshotSection.SectionName` | string | 分区键（小写下划线，如 `treasury`、`orthodox_mandate`） |
| `ISnapshotSection<TState>.CaptureStates()` | `Dictionary<string, TState>` | 内存→状态；键=王国 ID 或 `"__global__"`；World 未就绪须返回空字典 |
| `ISnapshotSection<TState>.ApplyStates(dict)` | void | 状态→内存；字典中缺键=不动内存；实现须先清理旧运行时态 |

25 个已注册分区（`ZhuluSaveCore.cs:275-302`）：`treasury, stability, succession, vassal, claims, corruption, civilization, kingdom_ext, reparations, keju, families, royal_families, factions, faction_politics, person_histories, identities, policies, offices, orthodox_mandate, nomadic_mandate, chronicle, era_names, warfare, llm_comments, llm_chronicles`（最后两个 `SectionName` 见 `LlmCommentStore.cs:44`、`LlmChronicleStore.cs:37`）。

### A.3 `OfficeAppointmentRecord`（`Scripts/Domain/OfficeManager.cs:10-29`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `KingdomId` | string | 所属王国 ID（精确键，禁止按名模糊匹配） |
| `OfficeId` | string | 官席 ID：`prime_minister/personnel/revenue/rites/military/justice/works` + `local_xiancheng/local_junshou/local_cishi`（`OfficeManager.cs:43, 46-51`） |
| `PersonId` | string | 官员 Actor ID 字符串 |
| `PersonName` | string | 姓名快照 |
| `AppointmentYear` | int | 任命年（用于任期） |
| `ProtectionUntilYear` | int | 玩家保护期截止年（含），AI 该年前不可替换 |
| `IsPlayerIntervention` | bool | 是否玩家干预（默认 true） |
| `BuffDescription` | string | 展示文本 |
| `OfficeType` | string | `central`/`local`；旧记录空=central |
| `PerformanceScore` | int | 0–100；地方官 +2/年、中央官 +1/年，腐败与战功修正 |
| `JurisdictionCities` | string | 地方官辖城 ID 逗号串（除首都外全部城市；目前仅存储展示，未按城精确生效 [归纳]） |

容器：`GetRecordsPublic` 读取为 `List<OfficeAppointmentRecord>`（解析副本，修改须显式落盘，见 `OfficeManager.cs:1010-1012` 注释）；快照 `OfficesBlobState`。

### A.4 `PoliticsState` / `FactionRecord` / `KingdomFactions`（`Scripts/Domain/FactionPoliticsManager.cs:31-43`；`FactionManager.cs:104-121`）

| 结构.字段 | 类型 | 语义 |
|---|---|---|
| `PoliticsState.Favor` | `Dictionary<long,int>` | 官员 ActorId → 亲信度 0–100（默认 50，`DefaultFavor`） |
| `PoliticsState.EventCool` | `Dictionary<string,int>` | 事件 key → 上次触发年（−999=从未） |
| `PoliticsState.Feuds` | `Dictionary<string,int>` | `FeudKey(a,b)`（按 `StringComparer.Ordinal` 小者在前）→ 世仇值 |
| `PoliticsState.FeudCool` | `Dictionary<string,int>` | 党对 → 上次雪恨年 |
| `PoliticsState.LastCoupYear` / `CoupCount` | int / int | 最近政变年（−999）/ 次数 |
| `PoliticsState.Placed` | `Dictionary<long,string>` | 官员 ActorId → 党名（政治安置，年度重建党籍保留依据） |
| `PoliticsState.Recent` | `List<string>` | 近事滚动日志，≤8 条，最新在前，格式「建元N年 文本」 |
| `FactionRecord.Name` | string | 存储名恒为固定名（「皇权党/文官派/武官派/太子党」或 `姓+党`）；显示名按位阶/文明另行计算 |
| `FactionRecord.Type` | enum `FactionType` | `HuangQuan, WenGuan, WuGuan, TaiZi, Custom` |
| `FactionRecord.LeaderId` / `MemberIds` | long / `List<long>` | 党魁 ActorId / 成员 ActorId 列表 |
| `FactionRecord.FoundedYear` / `IsCustom` | int / bool | 建党年 / 是否自建 |
| `FactionRecord.Stance` | `float[5]` | 五轴立场：`ST_LOYAL(0) 忠君, ST_LINEAGE(1) 门第, ST_LIVELIHOOD(2) 民生, ST_WAR(3) 战争, ST_REFORM(4) 变法`，各 0–1 |
| `FactionRecord.TraditionBonus` | float | 账面党势传统分量：执政 +2/年（封顶 `TRADITION_CAP=40`），在野 −1/年（下限 0） |
| `FactionRecord.RulingSince` | int | 本届执政起始年（0=在野） |
| `KingdomFactions.Factions` | `List<FactionRecord>` | 每国党派列表（四固定党 + 自建） |

默认立场（`FactionManager.cs:36-46`）：皇权 `{1.0,0.6,0.5,0.4,0.3}`、太子 `{0.8,0.9,0.5,0.3,0.4}`、文官 `{0.4,0.3,0.8,0.3,0.7}`、武官 `{0.5,0.3,0.3,0.9,0.5}`、自党 `{0.1,0.2,0.5,0.5,0.8}`（党魁特质可再微调，行 57-68）。

### A.5 `PolicyDefinition` 与 `ActivePolicyRecord`（`Scripts/Domain/PolicyManager.cs:12-61`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `PolicyId` | string | 唯一 ID（如 `zi_clan_aid`、`gov_central`、`mand_fengshan`、`zlr_zongmiao`） |
| `Category` / `CategoryTitle` | string | 分类键（`governance/military/economy/social/…`）/ 中文显示（族政、朝政、礼制…）；同分类只保留一项在颁政策 |
| `OfficeId` / `OfficeTitle` | string | 主持官席 ID / 静态官名（动态显示走 `GetOfficeTitleForKingdom`） |
| `Title` / `SummaryDesc` / `BuffDesc` / `TradeoffDesc` | string | 政策名、简介、增益描述、代价描述 |
| `Channel` / `BaseValue` | string / float | 主效果通道 / 基准值（加算=点数，乘算=倍率） |
| `TradeoffChannel` / `TradeoffValue` | string / float | 代价通道 / 数值（加算填负数，乘算填 <1 倍率） |
| `RequiresMandate` / `MandateThreshold` | bool / int | 是否天命专属 / 天命门槛（特殊 `-1`=仅天命 <40，罪己诏） |
| `MinTier` | string | 最低等级门（`zi/bo/hou/gong`） |
| `Synergies` / `Conflicts` | `string[]` | 协同（双方各 +5%）/ 互斥（禁止同颁） |
| `UpkeepPct` | float | 持续开销（岁入比例，0=用固定维护费） |
| `LiZhiBonus` | int | 礼治加成（`ZhuluLiZhiService.GetLiZhiScore` 按此求和） |
| `CivilizationFilter` | string | 体制标注（`east`/`nomad`/null），权威在 `PolicyManager.CivFilterMap` |
| `ActivePolicyRecord` | class | `KingdomId, PolicyId, Category, HostPersonName, HostGrade, ScaledValue, IssueYear` — 持久化于 `custom_data["policies"]`，读档按 `ScaledValue` 重放管道 |

### A.6 `KhanRecord`/`CourtRecord`（游牧，`Scripts/Domain/NomadicMandateManager.cs:56-84`）

字段见 REPORT.md §6.2。容器：`_courts: List<CourtRecord>`（内存 + `NomadicState.HolderData` 序列化），每个 `CourtRecord` 含 `Court, KingdomId, StartYear, EndYear, EndReason, Khans: List<KhanRecord>`；每国状态 `State{Value=60, BelowSixSince, ProtectUntil, Trend0..2, LastPopulation, Detail}`。

### A.7 `ClaimRecord`（`Scripts/Domain/ClaimManager.cs:13-21`）

`ClaimantKingdomId(string)`, `CityId(string)`, `OriginalKingdomId(string)`, `StartYear(int)`, `ExpireYear(int)`；`[Serializable]`；有效期 50 年。

### A.8 `ReparationPlan`（`Scripts/Domain/ZhuluWarService.cs:1139-1148`）

`PayerId, ReceiverId, PayerName, ReceiverName (string)`, `AnnualAmount, Remaining (long)`, `NextDueYear (int)`；静态字典 `_reparations[payerId]`；快照 `ReparationsSection`（键=付款国 ID）。

### A.9 `TreasuryReport`（`Scripts/Domain/TreasuryManager.cs:10-24`）

`KingdomId(string)`, `Treasury(long, 可为负)`, `Income, Salaries, PolicyUpkeep, WarCost, ExamCost, WarDebt (long)`, `DeficitYears(int)`, `RevenueEfficiency(float=1)`, `CourtCost(long)`；计算属性 `Balance = Income - Salaries - PolicyUpkeep - WarCost - CourtCost`（不含 ExamCost 一次性与 WarDebt）。

### A.10 事件与史册记录

- `ChronicleEntry`（`ChronicleManager.cs:33-44`）：`Year, Type(ChronicleEventType), KingdomId, KingdomName, PrimaryPersonName, ContentText, IsWorldLevelMajor(bool), YearEnd(int 仅显示层)`；持久化为 `年|类型|国名|人名|文本|是否世界级`。
- `PersonRecord`（`PersonHistoryManager.cs:42-49`）：`ActorId(long), BirthYear, DeathYear(-1), IsDetailed(bool), Entries: List<HistoryEntry{Year, Category, Text}>`；每人 ≤50 条、单条 ≤80 字。
- `KingChangeFact`（`DynastyObserver.cs:16-27`）：`KingdomId, KingdomName, OldKingName, NewKingName, Year, Category(SuccessionType), IsAbdication, IsUsurpation`。
- `NoHeirInput/NoHeirDecision`（`NoHeirResolver.cs:17-44`）：见 REPORT.md §4.3。

## B. 关键常量与参数表

### B.1 调度与配置（`Scripts/Main.cs`、`ZhuluYearDriverPatch.cs`、`ZhuluConfig.cs`、`FeatureFlags.json`）

| 名称 | 值 | 来源锚点 |
|---|---|---|
| 按国队列帧预算 | `4f` ms | `Scripts/Main.cs:130`；`ZhuluYearDriverPatch.cs:73` |
| `MaxKingdomsPerFrame` | 8 | `ZhuluYearDriverPatch.cs:24` |
| `GLOBAL_PHASES` | 5 | `ZhuluYearDriverPatch.cs:27` |
| Main 低频 tick | 3.0s | `Main.cs:138` |
| 天命值结算 `MandateTickInterval` | 默认 10（范围 5–20）；JSON=5 | `ZhuluConfig.cs:31, 63-64, 133`；`FeatureFlags.json` |
| `MandateWarnThreshold` | 默认 30（范围 10–60） | `ZhuluConfig.cs:32, 65-66, 134` |
| `KejuIntervalYears` | 默认 5（范围 5–10） | `ZhuluConfig.cs:29, 124` |
| `EmperorSampleInterval` | 默认 3（0=关，2–50） | `ZhuluConfig.cs:57, 131` |
| `ChronicleDigestInterval` | 默认 100（0–500，0=关） | `ZhuluConfig.cs:60, 132` |
| `SnapshotGzip` / `StrictSave` / `ModifierCacheEnabled` / `NoHeirResolution` / `NamingManualRenameCapture` / `AbdicationEnabled` | 代码默认 true；`abdication_enabled` JSON=false | `ZhuluConfig.cs:33-53`；`FeatureFlags.json` |
| `ZhuluConfig.StepSampleInterval` | 0→2、2 再减→0、封顶 50 | `ZhuluConfig.cs:69-81` |
| `SplitEventsEnabled` | 代码字段 true / default_config false | `ZhuluModConfig.cs:17`；`default_config.json` |

### B.2 天命/天眷/礼治/爵位/稳定/权力/财政/官职/科举/科举/党争/战争/附庸（按文件）

| 名称 | 值 | 来源锚点 |
|---|---|---|
| 爵位国力点公式 | `cities*6 + pop/40` | `ZhuluTierService.cs:44-50` |
| 爵位阈值（公/侯/伯/子/邑） | `55 / 35 / 20 / 10 / 0` | `ZhuluTierService.cs:58-65`；游牧 `NomadicTierService.cs:21-28` |
| 升爵确认期 / 降爵缓冲 | 10 年 / 当前阈值 ×60% | `ZhuluTierService.cs:220-239`；`NomadicTierService.cs:126-136` |
| 爵位升降稳定度 | +3 / −5 | `ZhuluTierService.cs:268` |
| 天命初始值 / 惯性 / 目标基准 | 60 / `old*0.90 + target*0.10` / 40 | `OrthodoxMandateManager.cs:330, 589, 245` |
| 受命资格 | 独立、非叛军、国力点 ≥40、国祚 ≥15、净礼治 ≥8 | `OrthodoxMandateManager.cs:817-850, 853-859` |
| 受命保护期 / 低于 6 城失命年限 | 8 年 / 50 年 | `OrthodoxMandateManager.cs:28, 30` |
| 大一统比例 | 城市比或人口比 ≥0.90 | `OrthodoxMandateManager.cs:155-161` |
| 天命档位（忠诚加成） | ≥90/70/50/30/10/<10 → 稳定 +15/+10/+5/−5/−10/−20 | `OrthodoxMandateManager.cs:104-112` |
| 天命忠诚管道档位 | ≥100:+100、95:+70、90:+60、85:+50、80:+40、75:+30、65:+20、55:+10、45:0、35:−10、25:−20、15:−30、else −40 | `OrthodoxMandateManager.cs:765-780` |
| 国祚修正 | <30 年 +0.2/年；30–80 +0.3/年；80–150 +0.1/年；150–240 持平；240–320 −0.1/年；320 起停 | `OrthodoxMandateManager.cs:250-264` |
| 礼治分项 | 政策 LiZhiBonus + 祭祀累积（≤30）+ 仁君+3/开国+2/奇才+1/暴君−5/昏君−3；失道：在战−1、连亏−1 | `ZhuluLiZhiService.cs:8-89` |
| 祭祀冷却/耗金/收益 | 10 年；祭天 国力≥40 且库≥150 → +8；祭祖 国力≥10 且库≥50 → +3；净礼治≥8 不祭 | `ZhuluLiZhiService.cs:18-21, 93-134` |
| 稳定度惯性 / 软饱和 / 管道 | old×0.8+target×0.2；±50 外减半；税 `1+(v−50)*0.004`、忠诚 `(v−50)*0.4` | `StabilityManager.cs:157-195` |
| 政体五档 | ≤20 Collapse、≤40 Shared、≤60 Centered、≤80 Centralized、>80 Absolute；政策效能 0.85/0.95/1.00/1.05/1.10 | `RegimeManager.cs:9-16, 24-31, 51-62` |
| 权力渐进 | 目标钳 5–95；`step=clamp((target−power)*0.15, −5, 5)` | `RegimeManager.cs:366-371` |
| 财政核心参数 | 人均 0.30；规模 Lerp(0.35,1.0,log10(pop)/4)；俸禄 5%/3%/1%（封顶 15/10/5，下限 1）；战争税 −10%/场（上限 −30%）；宫廷 10%（天命 15%）；积财超阈新增岁入 ×0.5；初始库 100；亏空下限 −200；充盈阈值 max(500, 5×岁入)；军饷 0.05/兵/年 + 0.03/兵/场（≤3 场，下限 1）；赔款欠款 10%/年；颁布费=2 年维护费×类别（军事 1.5/经济 1.25/社会 0.85/天命 2.0，下限 2） | `TreasuryManager.cs:37-90, 94-113` |
| 官席 | 公/天命 7、侯 5、伯 3、子/邑 1；地方：公/天命 刺史×4、侯 郡守×3、伯 郡守×2、子 县丞×1、邑 0 | `OfficeManager.cs:43, 73-94, 152-186` |
| 任期/保护 | 中央致仕 25 年；地方与队长 45 年；玩家保护 3 年；队长上限 20 条 | `OfficeManager.cs:40, 57, 787-792, 866-872`；`KejuManager.cs:30, 284` |
| 政绩 | 地方 +2/年、中央 +1/年；腐败 ≥60 −3、≥40 −1；武官击杀差÷8 封顶 5 + 占城×2 封顶 10；升迁 ≥60 且任期 ≥5 年；罢黜 <20 持续 3 年 | `OfficeManager.cs:999-1001, 1031-1067` |
| 考课评分 | 4 维混合 0.5/0.5；权重表；分段 16→46.4、30→63.2、45→82、60→97；年龄 <40 ×1.0 / 40–59 ×0.98 / 60+ ×0.92；评级系数 S1.35/A1.2/B1.0/C0.8/D0.5；执行系数 1.3/1.15/1.0/0.8/0.5 | `OfficialRatingManager.cs:163-268`；`WorldBoxReadOnlyAdapter.cs:124-144` |
| 科举 | 伯国起；级 1/2/3 在 `year % interval` 的 round 1/3/0；费用 = 10 + 档（伯 7/侯 10/公 15/天命 20），兴学政策 ×0.7；名额默认 4（2–6）+ 吏部通道；`fairMode = power>=60`；功名归一（状元/进士/武进士=3、举人=2、秀才=1）；成年 16 | `KejuManager.cs:26-31, 106-129, 212-240, 437-476, 540-589` |
| 党争 | 亲信度默认 50； yearly +2；提拔 +15；构陷 −20；拉拢 +15；倾轧 −5；自动入皇权党 ≥60；事件冷却 构陷10/拉拢5/清洗15/政变20/世仇10/风味12；世仇 ≥20 可雪恨（30%）；政变：党魁权势 ≥65、皇权党占全体党势 <25%、在位 ≥10 年、冷却 20 年、概率 0.30 | `FactionPoliticsManager.cs:50-80, 131-143` |
| 腐败/权势 | 权势增长 `1.0 + tenure*0.10`（+0.3 丞相；分 ≥70 +0.2；腐 ≥50 +0.2），tenure>30 取 1.0，≥90 ×0.5，皇权 ≥80 ×0.5，天命≥70 ×0.6；腐败增长 `1.5 + tenure*0.12 + power*0.02`，tenure<5 ×0.5；特质 blessed 0/immortal 0.2/psychopath 2.0；评分 ≥85 ×0.5、<35 ×1.5；君主 0.4/0.7/1.5；天命 0.3/0.5；侯国满席 ×0.8；自然消退 0.5/0.5/0.5；篡位事件 权势 ≥70 且皇权 <30、年%10==0、30%；架空 ≥60 且皇权<40；尾大不掉 ≥45 且皇权<50 | `CorruptionManager.cs:74-158, 264-300` |
| 继承/无嗣 | 禅让：在位 ≥30 年、国力 <90、10%/年；摄政 level 5；无嗣篡位线 `usurp≥50 且 TopOfficialPower≥55 且 CentralPower<45`；分裂线 `collapse≥40`；权重 0.40/0.20/0.25/0.15 与 0.30/0.25/0.20/0.25；天命抑制 0.35/0.50×max(0,Mandate−50) | `SuccessionManager.cs:23-26`；`NoHeirResolver.cs:64-86, 146-162` |
| 战争 | 厌战 宣战禁 50 / 需理由 30；交战+3、亏空+2、和平−3、稳定>70−2；分数 75/50/30；年惩罚 −1；城 15、都 20；全面战 国力比 ≥150%、宣称 ≥2、厌战 <30、近 50 年交战 ≥2、冷却 20 年、AI 10%（×战争食欲 1.3/0.7）；宣战同时上限 2、战力比 ≥0.7；求和意愿 攻 70 / 守 60；白和年限硬上限 15；夺天命战 人口/军队≥80%、礼治≥10、爵位≥侯、据都 3 年、最长 12 年、失败冷却 20 年 | `ZhuluWarService.cs:36-54, 144-171, 880-882, 1285-1295`；`WarGateway.cs:60-76, 93-145`；`WarScoreRules.cs:11-71` |
| 结算赔款 | 基数比例 重 0.5/中轻 0.3（≤1 城 0.5）；powerFactor 1.5/1.0/0.8/0.6；attrition 1+战损比×0.6；armyFactor 1.25/0.85/1.0/1.15；typeFactor 宣称 0.85/全面 1.15/问罪 1.10/平叛 0.5；上限 库×0.7+4 年岁入；重级保底 50；分期 1–10 年，年偿 ≤ 岁入 50% | `ZhuluWarService.cs:996-1105` |
| 邦交/附庸 | 停战 5 年、NAP 5 年、AI 3%/年（好感 >50）；朝贡 `max(1, min(人口÷2, 岁入×25%))`，宗主 天命×1.5/公×1.2；赈济 门槛 库≥100、≥20 金 | `ZhuluDiplomacyService.cs:16-21, 136-166`；`VassalManager.cs:24-25` |
| 史册裁剪 | 单国软上限 600；维护桶 25 年；小事件 >100 年分桶（≤250 年 5 年桶、更老 20 年桶）；个人史册 50 条/80 字 | `ChronicleManager.cs:58-65, 176-214`；`PersonHistoryManager.cs:30-31` |
| 备份/压缩 | `BackupDepth=3`；gzip 魔数 `1F 8B`；LLM 每局上限 100 请求、超时默认 30s、MaxChars 200 | `ZhuluSaveCore.cs:128`；`ZhuluSnapshotCodec.cs:25-28`；`LlmEmperorService.cs:14-18` |

## C. 核心算法伪代码/公式（≥3 段）

### C.1 按国年度分帧调度（`ZhuluYearDriverPatch.cs:52-102, 106-149, 211-275`）

```
# 原版 Kingdom.updateAge 每年每国调用
postfix Kingdom.updateAge(k):
    if k == null or k.isRekt(): return
    year = Date.getCurrentYear()
    _pendingYear = year
    _pending[k.id] = k                      # 同 key 覆盖 = 合并

# 每帧 Main.Update
ProcessPendingKingdoms(maxMs = 4.0):
    if _pending.Count == 0: return
    ids = snapshot(_pending.Keys)           # 防遍历中入队
    start = Stopwatch.GetTimestamp(); processed = 0
    for id in ids:
        if not _pending.TryGetValue(id, out k): continue
        _pending.Remove(id)
        if k == null or k.isRekt(): continue
        try: ProcessKingdomYear(k, _pendingYear) catch: log
        processed += 1
        elapsed = (now - start) * 1000 / freq
        if elapsed >= maxMs or processed >= 8: break

ProcessKingdomYear(k, year):
    isRebel = (k.custom_data["zlr_rebel_named"] == "1")
    for sys in [Treasury, Stability, Corruption, Trait, Kinship(+Naming归族), RoyalRegistry,
                FamilyRegistry, Succession, WarExhaust]:
        Measure(sys, () => sys.OnKingdomYear(k, year))
    if isRebel: return                     # 叛军无官制
    for sys in [ZhuluTier?, Office.LocalEffects, Office.Promotion, CityLeader?,
                LiZhi?, Reparations, Claim, Vassal, Identity, Faction, FactionPolitics, Keju]:
        if sys.enabled: Measure(sys, ...)

# 每 3 秒 Main.Update
RunGlobalYearIfDue(year):
    if year != _lastGlobalYear:
        _lastGlobalYear = year; _globalPhase = 0
        RaiseYearChanged(year)              # ZhuluYearEvents 广播
    if _globalPhase >= 5: return
    run phase[_globalPhase]                 # 0 新世界兜底/Benchmark; 1 天命x2; 2 政体+官制;
    _globalPhase += 1                       # 3 国策+叛军转正; 4 史册/战争/邦交等
```

### C.2 数值管道求值与写时复制聚合（`ModifierPipeline.cs:65-101, 163-197`）

```
class Agg { float Add = 0; float Mult = 1; }
AggSnapshot { Global: map<channel,Agg>; Kingdom: map<channel+"|"+kid,Agg> }

RebuildAgg():                               # lock(_aggGate) 内
    if !_aggDirty && snapshot != null: return
    plans = _activePlans.ToArray()
    for p in plans:
        if p.TargetKingdomId == "": key = p.Channel; target = global
        else: key = p.Channel + "|" + p.TargetKingdomId; target = kingdom
        agg = target.get(key) or {Add=0, Mult=1}   # 关键：首次必须 Mult=1
        agg.Add += p.Additive
        agg.Mult *= (p.Multiplicative > 0 ? p.Multiplicative : 1)
        target[key] = agg
    _aggSnapshot = new AggSnapshot(global, kingdom)   # 原子引用发布
    _aggDirty = false

EvaluateChannelMultiplier(channel, kid, base):
    if Suspended or plans empty: return base
    if !ModifierCacheEnabled:                # 回滚路径：快照后线性扫描
        plans = lock copy; a=0; m=1
        for p in plans where match: a+=p.Additive; m*=p.Multiplicative
        return (base + a) * m
    if _aggDirty: RebuildAgg()
    snap = _aggSnapshot
    a = 0; m = 1
    if snap.Global[channel]: a += g.Add; m *= g.Mult
    if kid and snap.Kingdom[channel+"|"+kid]: a += k.Add; m *= k.Mult
    return (base + a) * m
```

### C.3 正统天命值结算与转移（`OrthodoxMandateManager.cs:116-150, 226-346, 379-473`）

```
TickAll(year):
    if year != _lastTransferCheckYear:
        _lastTransferCheckYear = year
        CheckTransferConditions(year)
        CheckUnityStatus(year)                      # 城/人口占比 ≥0.90 → Unified=1
    if _lastMandateCalcYear < 0 or year - _lastMandateCalcYear >= MandateTickInterval:
        _lastMandateCalcYear = year; CalcMandateValue(year)
    ApplyMandateEffects(year)                        # 写忠诚档位计划
    SampleActiveEmperors(year); TryDigestChronicle(year)

CalcMandateValue(year):                              # 只对天命持有国
    target = 40 + min(20, cityCount*2)
    target += DynastyAgeCurve(dynastyAge)            # 0-30:+0.2/y(累计+6); 30-80:+0.3/y(→21);
                                                     # 80-150:+0.1/y(→28); 150-240:28;
                                                     # 240-320:-0.1/y(→18); ≥320: 0
    target += stability > 70 ? +10 : (stability < 30 ? -10 : 0)
    target += power > 70 ? +3 : (power < 30 ? -3 : 0)
    target += atWar ? -5 : 0
    target += DeficitYears >= 3 ? -5 : 0
    target += NetLiZhi < 0 ? -2 : 0
    target += FactionIntensity >= 0.7 ? -2 : 0
    target += popGrowth >= 2% ? +2 : (popGrowth < 0 ? -2 : 0)
    val = clamp(old*0.90 + target*0.10, 0, 100)
    if year < protectUntil: val = max(val, 50)
    save mandate_value, trend0..2, mandate_detail

CheckTransferConditions(year):
    holder = ScanMandateHolderId()                   # 实时扫描 has_mandate
    if holder != null:
        if dead: TransferMandate(null, year, "亡国失命")
        elif cities < 6 and year >= protectUntil:
            if below6_since == 0: below6_since = year
            elif year - below6_since >= 50: TransferMandate(holder, year, "衰微失命")
        else: below6_since = 0
    else:
        close stale active dynasty
        cand = best(Eastern, independent, non-rebel, pp>=40, age>=15, netLiZhi>=8) by pp
        if cand == null and history empty: cand = initial(pp 条件不要求, effCities>=3 or pop>=300, age>=15, netLiZhi>=8) by pop
        if cand != null: GrantMandate(cand, year)    # 若已有 active 记录则复用（防历史分裂）
```

### C.4 战争年度评估与结算（`ZhuluWarService.cs:189-255, 380-560, 958-1129`；`WarScoreRules.cs:11-71`）

```
EvaluateWarScore(war):                               # 每年调用一次
    atkStart, defStart = war data snapshots
    score = (defStart - defNow)+ * 15 + -(atkStart - atkNow)+ * 15
          + (deadDefenders - deadAttackers) / 2
          + (atkHoldsDefCapital ? +20 : 0) + (defHoldsAtkCapital ? -20 : 0)
    # 增量分：每城 15、击杀差÷2、首都 ±20；另 framing：全量重算 vs 累计存档：
    score_total = oldSavedScore + score - 1           # 时间厌战每年 -1 仅此处施加
    save score_total & detail "cityGain|cityLoss|kill|capital|-1"

TickAllWars(year):
    for war in World.world.wars:                     # 只处理双方 isCiv()
        EnsureWarTrackingData(war, atk, def, year)   # 补开战基线（只补空）
        ApplyAnnualWarPressure(...)
        switch type:
          zlr_mandate_war -> EvaluateMandateWar
          zlr_punitive_war -> EvaluatePunitiveWar (未终结继续走分数)
          rebellion/inspire -> EvaluateRebellionPeace; continue
          zlr_* 四类 -> score = EvaluateWarScore
              if dead side: endWar
              if score <= -75: endWar(Defenders)
              if score >= 75: 全面战 endWar(Attackers); 附庸战 MakeVassal 后 endWar
              if score >= 50 and claim_war and target city left def: endWar
              if GetPeaceWillingness(atk, def, -score) >= 70: settlement(def→atk) ; endWar(Defenders)
              if GetPeaceWillingness(def, atk, score) >= 60: 按 goal(vassalize/independent/claim) 结算 ; endWar(Attackers)
          else -> EvaluateGenericPeace

ApplyWarSettlement(war, winner, loser, score, preferredCity):
    mark WAR_SETTLED=1                               # 防 EndWarPostfix 二次赔款
    if winner had old debt to loser: cancel old reparations
    heavy = score>=75; mid = score>=50; typeFactor = claim 0.85|total 1.15|punitive 1.10|平叛 0.5
    if (mid or heavy) and loserCities>=2 and not 平叛:
        cede = preferredCity (仍属败方且非首都) or nearest non-capital
        cede.joinAnotherKingdom(winner)
    pct = heavy ? 0.50 : 0.30; if loserCities<=1: pct = 0.50
    demand = round(treasury * pct * powerFactor * (1+lossRatio*0.6) * armyFactor * typeFactor)
    demand = min(demand, treasury*0.7 + income*4)
    if heavy and treasury>40: demand = max(demand, 50)
    years = clamp(ceil(demand / (income*0.5)), 1, 10) if income>0 else 1
    if years <= 1: TransferIndemnity(loser, winner, demand)
    else: pay first installment; ScheduleReparations(remaining, annual, year+1)
    return 条款文本(与实际执行一致)
```

### C.5 国策颁布（`PolicyManager.cs:1114-1359`）

```
IssuePolicy(kId, kName, policyId, year, isPlayer):
    def = GetDefinition(policyId) or return false
    if def.RequiresMandate: 需天命持有；MandateThreshold==-1 → 仅 Mandate<40；否则 Mandate>=threshold
    if def.MinTier: !MeetsTierGate(...) → false
    if def.Conflicts: 任一在颁 → false (玩家提示)
    if !MeetsCivGate(def, k): false (玩家提示 农耕/草原不可颁行)
    app = OfficeManager.GetAppointment(kId, def.OfficeId); if 空 → false (去重告警)
    if IsPolicyActive(kId, policyId): return true
    cost = CalcIssueCost(kId, policyId)  # 2 年维护费 × 类别系数, 下限 2
    if !TryPayOneTime(k, cost): false
    old = GetActivePolicyInCategory(kId, def.Category); if old: RevokePolicy(old)
    gradeFactor = GetGradeFactorFromScore(CalcOfficialScore(host))
    scaled = CalculateScaledEffect(def, gradeFactor)
    scaled *= TraitManager.GetPolicyMultiplier(host)          # 贤相 1.15 / 庸才 0.7
    if 伯国三席满员: scaled *= 1.1
    scaled *= RegimeManager.GetPolicyEfficiencyFactor(power)  # 0.85..1.10
    if 游牧: scaled *= GetNomadicValueMult(id) * GetNomadicCategoryValueMult(cat)
    record = {KingdomId, PolicyId, Category, Host..., ScaledValue=scaled, IssueYear}
    list.Add(record); SaveActivePolicies(...)
    RegisterPolicyPlan(kId, record)                           # 主效果 + 代价 两个通道
    ApplySynergyBoost(...)                                    # 协同对方 ×1.05
    if RequiresMandate: fengshan → Stability +15; zuiji → Stability +20 & Mandate −5
    Chronicle.AddEntry(PolicyEnacted); CombatChannelPatches.RefreshKingdom(k)
```

### C.6 白和概率（`WarScoreRules.cs:58-67`）

```
WhitePeaceProbability(elapsedYears, myArmyOverEnemyArmy, avgWarAxis):
    if elapsedYears < 5: return 0
    p = min(0.20, max(0, elapsedYears - 10) * 0.01)
    if 0.8 <= ratio <= 1.25: p += 0.10            # 僵持带
    axis = clamp01(avgWarAxis)
    p += (1 - axis) * 0.25                        # 和平倾向
    if axis >= 0.7: p -= 0.10                     # 主战惩罚
    return clamp(p, 0, 0.45)
```

### C.7 无嗣判定（`NoHeirResolver.cs:96-167`）

```
Decide(p):
    weakCenter = clamp100(50 - p.CentralPower)
    lowStab    = clamp100(60 - p.Stability)
    mandateGap = clamp100(40 - p.Mandate)
    usurp    = 0.40*clamp100(p.TopOfficialPower) + 0.20*clamp100(p.TopOfficialCorruption)
             + 0.25*weakCenter + 0.15*lowStab
    collapse = 0.30*weakCenter + 0.25*lowStab + 0.20*mandateGap
             + 0.25*clamp100(p.CityCount * 5)
    if p.IsMandateHolder:
        sup = clamp100(p.Mandate - 50)
        usurp -= 0.35*sup; collapse -= 0.50*sup
    if !p.HasTopOfficial:
        return collapse >= 40 ? Collapse : DistantKin
    if usurp >= 50 and p.TopOfficialPower >= 55 and p.CentralPower < 45 and usurp > collapse:
        return Usurpation
    if collapse >= 40 and collapse > usurp: return Collapse
    return DistantKin
```

## D. 端到端调用链（带锚点）

### D.1 读取存档 → 世界就绪 → 国名同步与系统恢复

1. 玩家在游戏内载入存档，原版 `SaveManager.loadWorld(string, bool)` 被执行（internal）。
2. `ZhuluSavePatch.Mount` 注册的 Postfix `LoadWorld_Postfix(pPath)`（`Scripts/Adapters/ZhuluSavePatch.cs:51-61, 126-143`）：
   - `ZhuluSaveCore.Instance.Load(pPath)`（`ZhuluSaveCore.cs:164-242`）
     - `TryReadRawSnapshot(source)` 依次尝试 `zhulu_snapshot.json`、`.bak.1`、`.bak.2`、`.bak`，`ZhuluSnapshotCodec.Decode` 按 `1F 8B` 魔数解 gzip/纯文本（`ZhuluSaveCodec.cs:25-60`；`ZhuluSaveCore.cs:326-351`）
     - `SnapshotVersionOf(raw) < 5` → Error + `ResetAllSystems()` + 写 world_id → 返回（行 174-184）
     - `ZhuluSnapshotV5.Deserialize(raw)` → null 则按新世界初始化（行 186-198）
     - `ReadWorldIdFromCustomData()`（反射 `MapBox.map_stats` → `custom_data.custom_data_string["zlr_world_id"]`，行 407-430）与 `snap.WorldId` 比对：不一致 → 拒绝恢复并 reset（行 200-209）
     - `snap.WorldId` 为空 → `NewWorld()` + `FactionManager.EnsureFreshFactionsForExistingWorld()`（行 211-221）
     - `EnsureSchemaRegistered()` → `ZhuluSaveSchema.RestoreAll(snap)`：遍历 25 个注册分区，缺失则跳过，JToken→强类型 `Dictionary<string,TState>`→`ApplyStates`，单区异常仅 Error（`ZhuluSaveSchema.cs:112-132`）
     - `WorldId = snap.WorldId; WorldInitialized = true;` `LlmEmperorService.ResetForNewWorld()`；`AtomicWrite(_runtimePath, snap.Serialize())`（行 223-236）
   - `ZhuluYearDriverPatch.ResetYear()`、`ZhuluChineseNameService.ResetPersonNameSeed()`、`TraitManager.ResetFallenBaseline()`、`_pendingNameSync = true`（`ZhuluSavePatch.cs:131-137`）。
3. 游戏完成世界加载，调用 `MapBox.finishMakingWorld()`；其 Postfix `FinishMakingWorld_Postfix()` 检查 `_pendingNameSync` → `SyncKingdomStoredNamesNow()` 遍历活国：若 `k.data.name` 与 `KingdomExt.GetStoredName(kId, k.name)` 不一致且无手动名，则固化玩家手动名，否则回写权威名（`ZhuluSavePatch.cs:146-158, 185-217`）。
4. 下一帧 `Main.Update` 观察到 `currentYear < _lastSeenYear`（若新档年份更早）→ `ModifierPipeline.Resume()`、清换君缓存、`OrthodoxMandateManager.ResetCache/RehydrateEraNames`、`ZhuluBenchmark.Reset`、`ZhuluYearDriverPatch.ResetYear()`、`KingdomDataExt.InvalidateKingdomCache()`（`Main.cs:143-157`）；年份变化时 `OfficeManager/PolicyManager.RehydratePipelineAll()` 把持久化的官/策效果重新注入管道（`Main.cs:161-166`）。

### D.2 玩家在国策窗口点击「颁行」

1. `WorldOverviewWindow`/`KingdomPoliciesVm` 调用 `PolicyManager.Instance.IssuePolicy(kingdomId, kingdomName, policyId, currentYear, isPlayer: true)`（`PolicyManager.cs:1114-1359`）。
2. 依次检查：定义存在 → 天命专属/门槛 → 等级门 → 互斥 → 体制门 → 主持官席在任 → 已颁则返回 true → `TreasuryManager.CalcIssueCost` + `TryPayOneTime` 扣款 → 同类别旧政策 `RevokePolicy`（退维护费、移除旧管道、记史册）→ 主持官考课评分 → `scaledValue` 多级放缩 → 生成 `ActivePolicyRecord` 落 `custom_data["policies"]` → `RegisterPolicyPlan` 写主效果与代价两个 `ModifierPlan` → 协同强化 → 天命政策稳定度注入 → 写 `PolicyEnacted` 史册 → `CombatChannelPatches.RefreshKingdom` 反射重算全军 `updateStats` → 记录主持官/君主个人史册（行 1176-1356）。
3. 之后：原版/UI 任何 `Kingdom.getTaxRateLocal`/`LoyaltyCalculator.calculate`/`City.getMaxWarriors`/`City.getPopulationMaximum`/`BaseSimObject.getMaxHealth`/`DiplomacyManager.getOpinion`/`Actor.updateStats`/`Kingdom.getMaxCities` 调用都会经 Postfix 读取 `ModifierPipeline.EvaluateChannelMultiplier` 拿到新倍率（`NativeModifierPatches.cs:37-249`；`CombatChannelPatches.cs:26-52`）；UI 的 `KingdomStateVm` 重新构造卡片读取 `PolicyManager.GetActivePolicies` 展示。

### D.3 玩家使用「上帝权力」式的新增入口（推演，用于 §15-(10)）

1. 在 `ZhuluBootstrap.RegisterPowerBarTab` 增加 `PowerButtonCreator.CreateSimpleButton("zl_god_xxx", callback, icon)` + `tab.AddPowerButton("god_xxx", btn)` + 把 `"god_xxx"` 加入 `SetLayout` 白名单（`ZhuluBootstrap.cs:313, 325-354`）。
2. 回调里 `UiRouter.Instance.NavigateTo(RouteDestination.NewRoute)` + `ScrollWindow.showWindow(新窗口ID)`；窗口用 `WindowCreator.CreateEmptyWindow` 在 `ZhuluBootstrap.RegisterWindows` 注册并继承 `ZhuluScrollWindowBase`（`ZhuluBootstrap.cs:195-216`；`ZhuluScrollWindowBase.cs:16-66`）。
3. 操作执行 `ModifierPipeline.Instance.RegisterPlan(new ModifierPlan{SourceId="god_xxx_{kId}", TargetKingdomId=kId, Channel=ModifierChannels.GoldIncomeMultiplier, Additive=0, Multiplicative=1.2f, Reason="天降横财"})`（`ModifierPipeline.cs:7-17, 104-118`）；若需持续年度效果，新建 `XxxManager : ISnapshotSection<XxxState>` 并在 `ZhuluSaveCore.EnsureSchemaRegistered` 注册一行、在 `ZhuluYearDriverPatch.RunGlobalYearIfDue` 的某阶段加入 `MeasureGlobal("Xxx", () => ...)`（`ZhuluSaveCore.cs:275-302`；`ZhuluYearDriverPatch.cs:222-273`）。

## E. 证据锚点索引（符号 + 路径:行号）

1. `Main : BasicMod<Main>` — `Scripts/Main.cs:21`
2. `Main.OnModLoad` — `Scripts/Main.cs:44-123`
3. `Main.Update`（每帧队列/每 3s 全局）— `Scripts/Main.cs:125-184`
4. `Main.ObserveKingChanges` — `Scripts/Main.cs:186-237`
5. `Main.SyncKingdomStoredNames` — `Scripts/Main.cs:239-258`
6. `ZhuluBootstrap.RegisterWindows` — `Scripts/Core/ZhuluBootstrap.cs:195-216`
7. `ZhuluBootstrap.InjectAllUiTextures` — `Scripts/Core/ZhuluBootstrap.cs:260-299`
8. `ZhuluBootstrap.RegisterPowerBarTab`（`SetLayout` 白名单）— `Scripts/Core/ZhuluBootstrap.cs:302-361`（313）
9. `ZhuluPatchRegistry.Purposes` — `Scripts/Core/ZhuluPatchRegistry.cs:56-109`
10. `ZhuluPatchRegistry.BuildEntries`（反射扫描+5 手工项）— `Scripts/Core/ZhuluPatchRegistry.cs:136-180`
11. `ZhuluPatchRegistry.InstallAll`（隔离/汇总）— `Scripts/Core/ZhuluPatchRegistry.cs:258-298`
12. `ZhuluCompatibilityReport.Run`（`Harmony.GetPatchInfo` 回查）— `Scripts/Core/ZhuluCompatibilityReport.cs:29-129`
13. `ZhuluTime.CurrentYear`（`Date.getCurrentYear`）— `Scripts/Core/ZhuluTime.cs:10-24`
14. `DeterministicRandom.Roll01` — `Scripts/Core/DeterministicRandom.cs:16-28`
15. `ZhuluYearEvents.RaiseYearChanged/Subscribe` — `Scripts/Core/ZhuluYearEvents.cs:19-46`
16. `ZhuluConfig.Load/Save`（逐行 JSON）— `Scripts/Core/ZhuluConfig.cs:100-193`
17. `ZhuluContext.Emit`（日志不外抛）— `Scripts/Core/ZhuluContext.cs:69-79`
18. `ZhuluGuard.Run`（空 catch 治理）— `Scripts/Core/ZhuluGuard.cs:19-43`
19. `ZhuluTrace.Write`（2MB 上限）— `Scripts/Core/ZhuluTrace.cs:16-35`
20. `ZhuluBenchmark.Measure` — `Scripts/Core/ZhuluBenchmark.cs:28-56`
21. `ModifierPipeline.RebuildAgg/EvaluateChannelMultiplier` — `Scripts/Gameplay/ModifierPipeline.cs:65-101, 163-197`
22. `ModifierPipeline.ClearAll/Resume` — `Scripts/Gameplay/ModifierPipeline.cs:199-217`
23. `ModifierChannels.MultiplierChannels` — `Scripts/Gameplay/ModifierChannels.cs:46-51`
24. `ZhuluYearDriverPatch.KingdomYearPostfix/ProcessPendingKingdoms` — `Scripts/Adapters/ZhuluYearDriverPatch.cs:52-102`
25. `ZhuluYearDriverPatch.ProcessKingdomYear` — `Scripts/Adapters/ZhuluYearDriverPatch.cs:106-149`
26. `ZhuluYearDriverPatch.RunGlobalYearIfDue` — `Scripts/Adapters/ZhuluYearDriverPatch.cs:211-275`
27. `ZhuluYearDriverPatch.CheckRebelKingdomRename` — `Scripts/Adapters/ZhuluYearDriverPatch.cs:291-388`
28. `ZhuluSavePatch.Mount`（4 个手工钩子）— `Scripts/Adapters/ZhuluSavePatch.cs:32-93`
29. `ZhuluSavePatch.LoadWorld_Postfix` — `Scripts/Adapters/ZhuluSavePatch.cs:126-143`
30. `ZhuluSaveCore.Save/AtomicWrite/RotateBackups` — `Scripts/Persistence/ZhuluSaveCore.cs:55-158`
31. `ZhuluSaveCore.Load/NewWorld` — `Scripts/Persistence/ZhuluSaveCore.cs:164-263`
32. `ZhuluSaveCore.EnsureSchemaRegistered`（25 注册）— `Scripts/Persistence/ZhuluSaveCore.cs:271-304`
33. `ZhuluSaveCore.GetMapStats/WriteWorldIdToCustomData` — `Scripts/Persistence/ZhuluSaveCore.cs:407-444`
34. `ZhuluSaveSchema.Register/CollectAll/RestoreAll` — `Scripts/Persistence/ZhuluSaveSchema.cs:67-132`
35. `ZhuluSnapshotV5.Serialize/Deserialize` — `Scripts/Persistence/ZhuluSnapshotV5.cs:26-44`
36. `ZhuluSnapshotCodec.LooksGzip/Encode/Decode` — `Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60`
37. `KingdomDataExt.FindKingdomById`（按年缓存）— `Scripts/Persistence/KingdomDataExt.cs:72-114`
38. `WorldBoxReadOnlyAdapter.CaptureWorldSnapshot/CaptureKingdomCitizens` — `Scripts/Adapters/WorldBoxReadOnlyAdapter.cs:156-237, 269-325`
39. `LoyaltyModifierPatch/LoyaltyCalculator.calculate` — `Scripts/Adapters/NativeModifierPatches.cs:37-58`
40. `TaxModifierPatch/Kingdom.getTaxRateLocal` — `Scripts/Adapters/NativeModifierPatches.cs:61-81`
41. `MandateCityCapPatch/Kingdom.getMaxCities` — `Scripts/Adapters/NativeModifierPatches.cs:198-249`
42. `CombatChannelPatches.ActorUpdateStatsPatch` — `Scripts/Adapters/CombatChannelPatches.cs:26-52`
43. `DegenerateCityGuardPatch`（9 个 Finalizer + `typeof` 教训注释）— `Scripts/Adapters/DegenerateCityGuardPatch.cs:9-115`
44. `SplitEventsPatch.Apply` — `Scripts/Adapters/SplitEventsPatch.cs:19-61`
45. `KingdomChaosGatePatch/ShatteredCrownGatePatch/VanillaSplitGate` — `Scripts/Adapters/CityMakeOwnKingdomPatch.cs:58-131`
46. `NoHeirSuccessionPatch.Mount/Prefix/TryResolve` — `Scripts/Adapters/NoHeirSuccessionPatch.cs:39-155`
47. `KingTraitPatch.CapturePrevKing/Postfix`（`__state`）— `Scripts/Adapters/KingTraitPatch.cs:23-73`
48. `KingSapientGatePatch.Prefix` — `Scripts/Adapters/KingSapientGatePatch.cs:16-51`
49. `NameplateTierPatch.ShowTextKingdom_Postfix/UpdateTierIcon` — `Scripts/Adapters/NameplateTierPatch.cs:72-130`
50. `KingdomWindowTabsPatch.TryAddRightSideButtons` — `Scripts/Adapters/KingdomWindowTabsPatch.cs:52-106`
51. `WarfarePatches.Mount/NewWarPrefix/DisableWarPlots/DisableAlliancePlots` — `Scripts/Adapters/WarfarePatches.cs:25-226`
52. `KingdomCivilizationService.Get/RebindByRuler` — `Scripts/Domain/KingdomCivilizationService.cs:60-96, 163-177`
53. `ZhuluTierService.GetPowerPoints/GetTierId/EnsureTierTrait` — `Scripts/Domain/ZhuluTierService.cs:44-65, 180-276`
54. `NomadicTierService.GetTierId/EnsureTierTrait` — `Scripts/Domain/NomadicTierService.cs:21-28, 104-157`
55. `OrthodoxMandateManager.TickAll/CalcMandateValue/CheckTransferConditions` — `Scripts/Domain/OrthodoxMandateManager.cs:116-150, 226-346, 379-473`
56. `OrthodoxMandateManager.GrantMandate/HandleUsurpation/OnKingChange` — `Scripts/Domain/OrthodoxMandateManager.cs:530-646, 655-696, 725-753`
57. `OrthodoxMandateManager.ApplyMandateEffects` — `Scripts/Domain/OrthodoxMandateManager.cs:757-807`
58. `OrthodoxMandateManager.FindBestCandidate/IsQualifiedCandidate` — `Scripts/Domain/OrthodoxMandateManager.cs:817-859`
59. `NomadicMandateManager.OpenKhan/CloseKhan/BuildSteppeVerdict` — `Scripts/Domain/NomadicMandateManager.cs:91-170, 230-241`
60. `ZhuluLiZhiService.GetLiZhiScore/GetNetLiZhi/TickSacrifice` — `Scripts/Domain/ZhuluLiZhiService.cs:31-134`
61. `PolicyManager.InitDefinitions/IssuePolicy/RevokePolicyInner/TickAutoEnact` — `Scripts/Domain/PolicyManager.cs:96-173, 1114-1359, 1368-1404, 1432-1464`
62. `PolicyManager.RegisterPolicyPlan/GetGradeFactorFromScore` — `Scripts/Domain/PolicyManager.cs:1002-1013, 1058-1085`
63. `OfficeManager.ProcessAutoSelectionAndAppointment` — `Scripts/Domain/OfficeManager.cs:728-947`
64. `OfficeManager.TickPerformanceAndPromotion` — `Scripts/Domain/OfficeManager.cs:1003-1067`
65. `KejuManager.OnKingdomYear/RunLevelKeju/TryPayExamFee/MarkCaptain` — `Scripts/Domain/KejuManager.cs:202-256, 267-359, 452-476, 540-589`
66. `FactionManager.DefaultStanceByType/OnKingdomYear` — `Scripts/Domain/FactionManager.cs:36-46, 239-280`
67. `FactionPoliticsManager.PoliticsState/ShouldTriggerCoup/OnKingdomYear/TryCourtDebate/TryCoup` — `Scripts/Domain/FactionPoliticsManager.cs:31-43, 131-143, 357-470, 529-629, 1549-1635`
68. `CorruptionManager.TickKingdom/ApplyCorruptionEffect/CheckPowerfulOfficialEvents` — `Scripts/Domain/CorruptionManager.cs:42-173, 204-247, 264-300`
69. `SuccessionManager.OnKingdomYear/EnsureRoyalFertility/SelectHeir` — `Scripts/Domain/SuccessionManager.cs:33-41, 49-62, 100-276`
70. `DynastyObserver.ProcessDynastyChange/ObserveKingChange` — `Scripts/Domain/DynastyObserver.cs:90-201, 207-293`
71. `ChronicleManager.AddEntry/CompactRawChronicle` — `Scripts/Domain/ChronicleManager.cs:75-129, 176-214`
72. `PersonHistoryManager.RecordEvent/OnGlobalYear` — `Scripts/Domain/PersonHistoryManager.cs:84-115, 132-220`
73. `OfficialRatingManager.CalcOfficialScore/GetGradeFactor/GetExecutionFactor` — `Scripts/Domain/OfficialRatingManager.cs:163-268`
74. `StabilityManager.TickKingdom` — `Scripts/Domain/StabilityManager.cs:68-199`
75. `RegimeManager.TickPowerValues` — `Scripts/Domain/RegimeManager.cs:230-403`
76. `TreasuryManager.CalcIssueCost/TryPayOneTime/TransferIndemnity/GetReport` — `Scripts/Domain/TreasuryManager.cs:94-172`
77. `ZhuluWarService.TickWarExhaustion/EvaluateWarScore/CanTotalWar/TickAllWars` — `Scripts/Domain/ZhuluWarService.cs:144-171, 189-255, 260-291, 380-560`
78. `ZhuluWarService.ApplyWarSettlement/ScheduleReparations/TickReparations` — `Scripts/Domain/ZhuluWarService.cs:958-1176`
79. `WarGateway.ShouldBlockWar/DeclareWar` — `Scripts/Domain/WarGateway.cs:30-46, 78-156`
80. `WarScoreRules.WhitePeaceProbability` — `Scripts/Domain/WarScoreRules.cs:58-67`
81. `ClaimManager.RegisterPlot`（`PlotAsset` 注册）— `Scripts/Domain/ClaimManager.cs:41-135`
82. `VassalManager.MakeVassal/ForceMakeVassal` — `Scripts/Domain/VassalManager.cs:34-119`
83. `ZhuluDiplomacyService.TickNonAggressionAI/ComputeTribute/CollectTribute` — `Scripts/Domain/ZhuluDiplomacyService.cs:80-176`
84. `NoHeirResolver.Decide` — `Scripts/Domain/NoHeirResolver.cs:96-167`
85. `TraitManager.RegisterAll/TraitIconOverridePatch/GetOfficeTraitId` — `Scripts/Domain/TraitManager.cs:52-87, 272-330`
86. `IdentityClassifier.OnKingdomYear/RefreshActor/InjectIdentityIcons` — `Scripts/Domain/IdentityClassifier.cs:95-200`
87. `KingdomExt.GetPowerPoints?（否）→ KingdomExt.GetStoredName/GetFormattedName/GetEffectiveCities` — `Scripts/Domain/KingdomExt.cs:110-220`
88. `EraNameService.EnsureLoaded/GetRandomEraName` — `Scripts/Domain/EraNameService.cs:23-76`
89. `ShiCandidateProvider.Classify` — `Scripts/Domain/ShiCandidateProvider.cs:130-150`
90. `EmperorTrackSampler.Shape/Condense` — `Scripts/Domain/EmperorTrackSampler.cs:88-166`
91. `LlmEmperorService.EnqueueCore/Pump` — `Scripts/Interop/LlmEmperorService.cs:75-260`
92. `LlmClient.Call`（重试/熔断/不抛）— `Scripts/Interop/LlmClient.cs:96-160`
93. `LlmPromptBuilder.SystemPromptFor/PickStyleOf` — `Scripts/Interop/LlmPromptBuilder.cs:22-124`
94. `ZhuluInterop.GetEmperorRecords`（外部门面）— `Scripts/Interop/ZhuluInterop.cs:24-102`
95. `ZhuluChineseNameService.IsExternallyGoverned/IsEligibleActor` — `Scripts/Naming/ZhuluChineseNameService.cs:186-233`
96. `ZhuluChineseNamePatches.Mount/ActorNamePrefix/ActorNamePostfix/ActorSetNamePostfix` — `Scripts/Naming/ZhuluChineseNamePatches.cs:13-123, 183-238`
97. `ZhuluChineseNameService.TickAuthority`（分片同步）— `Scripts/Naming/ZhuluChineseNameService.Sync.cs:67-160`
98. `KingdomStateVm.CreateFromAdapterOrMock` — `Scripts/Presentation/ViewModels/KingdomStateVm.cs:46-177`
99. `UiRouter.NavigateTo` — `Scripts/Presentation/Routing/UiRouter.cs:45-56`
100. `ZhuluScrollWindowBase.RebuildUI` — `Scripts/UI/ZhuluScrollWindowBase.cs:70-150`
101. `ZhuluVirtualList<T>.SetItems/Refresh` — `Scripts/UI/ZhuluVirtualList.cs:41-96`
102. `ZhuluSpriteInjector.TryInject` — `Scripts/Assets/ZhuluSpriteInjector.cs:27-50`
103. `ZhuluAssetLoader.GetSprite` — `Scripts/Assets/ZhuluAssetLoader.cs:19-70`
104. `TestRunner.Main`（41 套件清单）— `Tests/TestRunner.cs:38-90`
105. `DomainTests.TestMandateGrades/ScoreReign 断言` — `Tests/DomainTests.cs:99-126`
106. `PatchRegistryTests.RunCore`（契约断言）— `Tests/PatchRegistryTests.cs:43-110`
107. `ModifierPipelineEquivalenceTests.Run` — `Tests/ModifierPipelineEquivalenceTests.cs:38-90`
108. `SchemaV5Tests.Run` — `Tests/SchemaV5Tests.cs:42-80`

> 说明：第 87 条仅为避免与 `ZhuluTierService.GetPowerPoints` 混淆的更正行，正确符号是 `KingdomExt.GetStoredName/GetFormattedName/GetEffectiveCities`（`Scripts/Domain/KingdomExt.cs:110-220`）。

## F. 项目专有术语/枚举速查

| 术语/枚举 | 含义 | 锚点 |
|---|---|---|
| 逐鹿 / ZhuluRebuild | 本 Mod 名称；「逐鹿」取群雄角逐天下之意 | `README.md:1`；`mod.json:2` |
| 东方 / 游牧（Eastern / Nomadic） | 两套并行文明体制：东方=农耕王朝（邑子伯侯公→天朝/皇帝），游牧=草原（部族大部部盟汗国大汗庭→王庭/天可汗） | `KingdomCivilizationService.cs:8-12`；`逐鹿玩法速览.txt` |
| 天命（正统天命） | 东方唯一正统身份 + 0–100 天命值 + 年号/朝代/皇帝史；受命条件国力≥40、净礼治≥8、独立、国祚≥15 | `OrthodoxMandateManager.cs:116-150, 817-850` |
| 长生天眷 / 王庭 | 游牧对应天命体系；持有国称王庭、君主称天可汗 | `NomadicMandateManager.cs:12-15` |
| 国力点（PowerPoints） | `城数×6 + 人口÷40`，爵位/朝贡/资格核心标量 | `ZhuluTierService.cs:44-50` |
| 礼治 / 净礼治 | 礼制政策+祭祀累积分+君主德行−失道（在战/连亏） | `ZhuluLiZhiService.cs:31-90` |
| 五等爵 / 六级草原勋爵 | 东方：邑/子/伯/侯/公；游牧：部族/大部/部盟/汗国/大汗庭；天命/王庭为第六档 | `ZhuluTierService.cs:18-26`；`NomadicTierService.cs:10-18` |
| 净汗威 | 游牧版「净礼治」（`逐鹿玩法速览.txt`「净汗威≥8」；代码中游牧与东方同构 [归纳]） | `逐鹿玩法速览.txt`；`NomadicMandateManager.cs:12-15` |
| 官席 / 七席 / 三席 | 中央官：丞相+六部（7）；地方官：县丞/郡守/刺史 | `OfficeManager.cs:43-51, 152-186` |
| 科举三级 | 县试（伯国起，round 1）→乡试（侯国起，round 3）→殿试（公国/天命，round 0） | `KejuManager.cs:219-241` |
| 功名特质 | 秀才/举人/进士/状元及武举对应、游牧同构选拔特质 | `TraitManager.cs:96-135` |
| 党争 / 四党 / 自建党 | 皇权党/文官派/武官派/太子党（固定不灭）+ 权臣自建 `姓+党`；五轴立场；亲信度/世仇/朝议/政变 | `FactionManager.cs:25-46`；`FactionPoliticsManager.cs:9-21` |
| 朝议 / 库里尔台 | 东方/游牧的年度两党辩论（12 议题、胜方落地效果与政令） | `FactionPoliticsManager.cs:523-629` |
| 政变（废立制） | 太子党/自建党党魁发动，废帝另立；不改国号；政变者成权臣 | `FactionPoliticsManager.cs:1548-1635` |
| 禅让 | 君主国力<90 且在位≥30 年，每年 10% 概率主动禅位 | `ZhuluConfig.cs:37-40`；`SuccessionManager.cs:23-26` |
| 无嗣三结局 | DistantKin（远亲继承）/ Usurpation（权臣篡位）/ Collapse（分崩离析） | `NoHeirResolver.cs:6-14` |
| 改朝换代 / 前朝宗室 | 异姓篡位或异宗入继→旧王室打 `zlr_former_royal` 特质，开新朝 | `DynastyObserver.cs:299-338` |
| 叛军体制 | 标记 `zlr_rebel_named=="1"` 的国家无爵位/官制/科举/党争/礼治/天命；转正后自动恢复；首领称「渠帅」 | `ZhuluRebelService.cs:7-33` |
| 谥法 / 庙号 / 年号 / 庙号 | 盖棺定谥（恶/悯/平/美四类谥字）、庙号（太祖…武宗）、年号（EraNames.json 池） | `ShiCandidateProvider.cs:77-150`；`EraNameService.cs:23-76` |
| 汗号 / 九等第 | 游牧可汗盖棺史评（天可汗之业…丧乱之汗）与汗号 | `NomadicMandateManager.cs:227-241` |
| 大一统 | 天命国（含附庸）城或人口占天下 ≥90%，皇帝 `Unified=1` | `OrthodoxMandateManager.cs:155-222` |
| 国策 / 通道（Channel） | 政策定义；数值修正通道（15 个常量，加算/乘算） | `PolicyManager.cs:12-50`；`ModifierChannels.cs:8-52` |
| 厌战（WarExhaustion） | 0–100，交战+3/年、亏空+2、和平−3、高稳定−2；≥50 禁宣、≥30 需理由 | `ZhuluWarService.cs:36-37, 144-171` |
| 宣称（Claim） | 对某城的领土主张，持续 50 年；谋取需谋划，宣称战后冷却 3 年 | `ClaimManager.cs:13-35` |
| 附庸 / 宗主 / 朝贡 | 防链式附庸；朝贡=min(人口÷2, 岁入×25%)×宗主等级；独立冷却/赈济 | `VassalManager.cs:34-55`；`ZhuluDiplomacyService.cs:131-176` |
| 全面战争 | 五重门槛（国力1.5×、宣称≥2、厌战<30、近50年交战≥2、冷却20年） | `ZhuluWarService.cs:260-291` |
| 夺天命之战（问鼎） | 同体系挑战者人口/军队≥80%、礼治≥10、爵位≥侯；据都 3 年胜；最长 12 年 | `ZhuluWarService.cs:1285-1295, 1357` |
| 问罪之师（Punitive） | 宗主惩罚久废朝贡的附庸的战争类型 `zlr_punitive_war` | `WarGateway.cs:20`；`ZhuluWarService.cs:413` |
| 天命政策 / 罪己诏 | 仅天命国可颁；`mand_fengshan` 封禅（稳定+15）、`mand_zuiji` 罪己诏（仅天命<40，稳定+20、天命−5） | `PolicyManager.cs:1120-1128, 1314-1326` |
| 焚香/祭天/祭祖 | 礼治祭祀行为（10 年冷却；天命国祭天+8，非天命祭祖+3） | `ZhuluLiZhiService.cs:93-134` |
| 讳 / 谥 / 庙 | 见上 | — |
| 天命崩绝 / 衰微失命 / 亡国失命 / 篡位失国 | 朝代 `EndReason` 枚举值（字符串） | `OrthodoxMandateManager.cs:480, 677, 508` 等 |
| 天朝 / 王庭 | 天命/天眷持有国的位阶显示名 | `RegimeManager.cs:87-94` |
| 神眷/天眷 | 游牧长生天眷的别称 | `MandateManager.cs:43-48` |
| 流民/饥民 | 未在本 Mod 中定义（原版概念） | — |
| E2E / 阶段 / 批次 / F1/F6/F9 / D 批 / LlmFix | 作者内部迭代编号：F1 改名捕获、F6 管道缓存、F9 无嗣、P1-3 gzip、D 批数据回收调参、LlmFix/LlmV2 AI 史官迭代 | `ZhuluConfig.cs:41-60`；`ZhuluPatchRegistry.cs:107-108`；`RegimeManager.cs:373-374` |

## G. 未验证项与待核验清单

1. **原版 API 契约**（全部 Harmony 目标）：`Kingdom.updateAge`、`Kingdom.setKing(Actor,bool)`、`Kingdom.clearKingData`、`Kingdom.getTaxRateLocal`、`Kingdom.getMaxCities`、`Kingdom.getElementIcon/getElementBackground`、`Kingdom.trySetRoyalClan`、`Kingdom.newCivKingdom`、`Kingdom.getMotto`、`City.getMaxWarriors`、`City.getPopulationMaximum`、`City.makeOwnKingdom`、`City.generateName`、`CityBanner.setupBanner`、`KingdomBanner.setupBanner`、`Docks.buildBoatFromHere`、`BuildingAsset.getRandomBoatAssetToBuild`、`GenericBannerLibrary.loadSpriteFromAsset`、`BaseSimObject.getMaxHealth`、`Actor.updateStats`、`Actor.setParent1/2(Actor,bool)`、`Actor.getName`、`Actor.name` setter（`set_name`）、`ActorData.Item/kills`、`LoyaltyCalculator.calculate`、`DiplomacyManager.getOpinion`、`DiplomacyManager.startWar`、`WarManager.newWar/endWar`、`War.update()`、`WarManager`/`World.wars` 迭代、`SaveManager.saveWorldToDirectory(string,bool,bool)`、`SaveManager.loadWorld`、`MapBox.generateNewMap/finishMakingWorld`、`MapBox.map_stats`、`NameplateText.showTextKingdom/setText/_text_name/_icon_special`、`Family.newFamily`、`Clan.newClan`、`Culture.createCulture`、`Language/Religion/Subspecies.generateName`、`Book.newBook`、`ItemManager.generateItem`、`Item.reforge`、`ai.behaviours.KingdomBehCheckKing.execute/checkKingdomChaos/checkShatteredCrownEvent`、`ai.behaviours.BehCheckPlotProgress.execute`、`ai.behaviours.CityBehBuild.calcPossibleBuildings`、`TileZone.checkCanSettleInThisBiomes`、`AllianceManager.forceAlliance`、`PlotsLibrary.new_war/alliance_create`、`AssetManager.plots_library`、`PlotAsset` 委托、`Army.setCaptain/captainLeft/hasCaptain/getCaptain`、`ArmyManager.list`、`SelectedMetas.selected_kingdom`、`WorldLawLibrary.world_law_diplomacy`、`SpriteTextureLoader.addSprite/getSprite`、`BaseUnlockableAsset.getSprite`、`NeoModLoader` 的 `WindowCreator/PowerButtonCreator/TabManager/ScrollWindow/LM`、`World.world.wars.newWar/endWar`、`ceed.joinAnotherKingdom`、`StabilityManager.GetStability`（原生类同名！补丁目标是原版 `StabilityManager` 而非 Mod 的？注意：Mod 也定义了 `ZhuluRebuild.Domain.StabilityManager`，`DegenerateCityGuardPatch.StabilityChannelPatch` 里 `[HarmonyPatch(typeof(StabilityManager), "GetStability")]` 的 `StabilityManager` 解析为全局/原版类型，需实机确认命名冲突是否导致误指向 [待核验]）。以上均来自作者注释，未实机核验。
2. **数字与性能自述**：600 万次字符串比较（`ModifierPipeline.cs:39-42`）、4.8 万次/年反射（`OfficialRatingManager.cs:42`）、单档 543–767KB 与压到 1/8（`ZhuluSnapshotCodec.cs:11-14`）、人口 3000→300（`DegenerateCityGuardPatch.cs:12-14`）、53 年 570+ 条告警（`PolicyManager.cs:1202-1203`）、「150→600 容量」等均为注释数字，未运行复现。
3. **未读到实现的函数**：`OrthodoxMandateManager.ScanMandateHolderId/CalcMandateValue` 中 `GetStabilityOf/MandateValueNow/CountVassalsOf/RecordNewEmperor/CloseEmperor/PosthumousNameGenerator.*`、`NomadicMandateManager.TickAll/TryGrantVacantTo/ForceTransferMandate/RevokeForRegimeChange`、`PolicyManager.AutoEnactForKingdom/ValidateAndRevokeInvalidPolicies/CalculateScaledEffect/GetNomadic*`、`FactionPoliticsManager.RefreshFavor/KingPromotion/TryEvents/ApplyTopicEffect/TryLinkDebatePolicy`、`ZhuluWarService.GetPeaceWillingness/ApplyAnnualWarPressure/EvaluateMandateWar/EvaluatePunitiveWar/EvaluateGenericPeace/EvaluateRebellionPeace/TickReparations/RegisterMandateWarPlot/CanMandateWar/GetMandateWarChance`、`OfficeManager.AppointOfficer/DismissOfficer/RehydratePipelineAll/GetOfficeIndex`、`KejuManager.ScoreLevel/FillVacancies/Cleanup`、`TraitManager.OnKingdomYear/OnGlobalYear/GetStabilityBonus/GetPolicyMultiplier`、`FamilyRegistry.*`（除头部与签名）、`VassalManager.OnKingdomYear/StartIndependenceWarFromUI/RegisterPlot/CanStartVassalWar`、`ClaimManager.OnKingdomYear/AddClaim/GetClaims/FindCityById/GetWarCustomStr/SetWarCustomStr/GetCityKingdom`、`CorruptionManager.TriggerUsurpation/GetTopPowerfulOfficial/GetPower/GetOfficialScore`、`SuccessionManager.CheckAbdication/TickRegency/OnKingChange/GetHeirTitle`、`RoyalRegistry/KinshipTracker/RoyalClanTraitManager/ClanMemberCapEnforcer/CityCrashWatchdog/CityLeaderService/WarfareManager/ZhuluWorldTip`、`LlmResponseValidator/LlmConfigStore/LlmChronicleStore` 全文、`ShiCandidateProvider` 之后的候选筛选、`PosthumousNameGenerator`、`ZhuluChineseNameService` 的生成/同步/姓氏算法大部分。报告对它们的行为描述主要来自调用点、字段与注释 [推断/归纳]。
4. **配置消费者缺口**：`Configs/Offices.json`、`Configs/UiLayout.json`、`Configs/Traits.json`、`Locales/zh.json` 经全库 `rg` 在 `Scripts/`、`Tests/` 中无文件名引用（零消费点）；`Traits.json.condition` 无读取代码。是否有通过反射/运行时路径读取（如 NML `ModConfig` 自动扫描）未验证 [推断为零消费]。
5. **默认值/计数漂移**：注册分区 25 vs 自检期望 23（已确认）；`SplitEventsEnabled` 三层不一致（已确认）；`abdication_enabled` 代码 true vs JSON false；`mandate_tick_interval` 代码 10 vs JSON 5；`ZhuluBootstrap` 日志「13 个窗口」vs 实际 14 个注册；`ZhuluCompatibilityReport` 注释「24 条正常结论」vs 实际检查条目数；`TraitManager.TraitIconOverridePatch` 注释「只覆盖 10 特质」vs `TraitIcons` 40+ 键。
6. **`StabilityManager` 同名类冲突疑点（待实机核验）**：`Scripts/Adapters/DegenerateCityGuardPatch.cs:118-134` 的 `[HarmonyPatch(typeof(StabilityManager), "GetStability")]` 位于 `ZhuluRebuild.Adapters` 命名空间且 `using ZhuluRebuild.Domain;`。`typeof(StabilityManager)` 会解析到 `ZhuluRebuild.Domain.StabilityManager`（它有 `GetStability(string)`！）还是全局 `StabilityManager`（原版 Unity 类）取决于文件顶部 using 与类型查找顺序；若绑定到 Mod 自己的类，此补丁等于「给自身 GetStability 再加一次通道」——可能递归/重复加算；若是原版类则正常。**必须实机/反编译确认**（本报告未把它写成结论，只列为高风险疑点）。
7. **行为未验证**：`ModifierPipeline` 线程安全修复后的真实并发表现；`File.Replace` 在不同文件系统上的行为及回退路径；`StrictSave=true` 抛异常是否真的能让 `SaveManager.saveWorldToDirectory` 中止并给玩家可见提示（Harmony Prefix 异常是否被游戏捕获）；`loadWorld` 重载匹配（`(string,bool)` 不存在时回退无参）是否命中正确方法；`GetMandateHolderId` 每次全王国扫描在大图下的每帧/每系统多次调用的 CPU 成本。
8. **文档缺失**：所有 `docs/*.md` 引用（`修复方案-20261023.md`、`快照SchemaV5设计-20260823.md`、`移出代码存档-称号后缀.md`、`落地改动方案-20261001.md`、`大模型接入新手教程.md`、`AI_KNOWLEDGE_BASE.md`）均不在仓库，无法核对其中的设计细节与「设计稿 §2.5」等条款。
9. **仓库外事实**：WorldBox v0.51.2 build 549 是否与注释一致；NeoModLoader API（`WindowCreator.CreateEmptyWindow`、`TabManager.CreateTab`、`PowerButtonCreator.CreateSimpleButton`、`ScrollWindow.showWindow`、`LM.AddToCurrentLocale`）在所用 NML 版本中的可用性；`mod.json` 的 `targetGameBuild=549` 是否被 NML 校验。
10. **许可与合规**：无 LICENSE；README 称代码与美术均为人工编写，但 AI 披露仅涉及生成文本；无法从仓库本身验证版权归属。
11. **`web/worldbox-like.html` 归属**：未在 `mod.json`/README 说明，推测为作者自留原型 [推断]，不应视为 Mod 功能。

## H. 补充：让报告可复核的检索命令（只读）

```bash
# 统计
find . -type f -not -path './.git/*' | wc -l
find Scripts -name '*.cs' | xargs wc -l | tail -1
find Tests -name '*.cs' | xargs wc -l | tail -1
rg -c '"id":' Configs/Policies.json
# 补丁与快照注册
rg -n "ZhuluSaveSchema.Register\(" Scripts/Persistence/ZhuluSaveCore.cs
rg -n "SectionName =>|SectionName \\{" Scripts
rg -n "\\[HarmonyPatch" Scripts | wc -l
# 配置消费点（零命中 = 未接线）
rg -n "Offices\\.json|UiLayout|Traits\\.json|Locales|zh\\.json" Scripts Tests
# 空 catch 统计
rg -n "catch\\s*\\{\\s*\\}" Scripts | wc -l
```
