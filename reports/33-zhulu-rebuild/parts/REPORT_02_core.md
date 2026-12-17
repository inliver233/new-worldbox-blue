## 4. 实体、AI 与任务系统

### 4.1 实体表示：宿主对象 + 侧面表 + 特质载体

逐鹿**不新建游戏实体**，所有「实体」都是 WorldBox 的 `Actor`（人物）、`Kingdom`（国家）、`City`（城市）、`War`、`Clan`、`Army`、`Culture`/`Religion`/`Language` 等；Mod 的领域数据按三种方式挂载：

1. **宿主原生扩展容器**：`Kingdom.data.custom_data_string/long/float`，统一由 `KingdomDataExt` 加 `zlr_` 前缀读写（`Scripts/Persistence/KingdomDataExt.cs:10-57`）。这是很多数值的落点：`power`、`basename`、`cn_base_name`、`manual_name`、`tre/tre_in/...`、`stability`、`war_exhaustion`、`li_zhi_points`、`reign_start`、`heir_id`、`regency`、`claim`、`suzerain/vassals`、`chronicle`、`era_name`、`mandate_value`、`has_mandate` 等。注释坦言自定义数据曾是主要权威源，后来因「其读档时序不可靠——曾致天命消失/串档」而降级（`Scripts/Persistence/ZhuluSnapshot.cs:13-16`）；如今快照 v5 是权威源，`custom_data` 仍承担运行期读写与少量标记（如 `zlr_rebel_named`、`zlr_noheir_year`）。
2. **Mod 单例内存字典 + 快照分区**：各管理器用 `Dictionary<string, ...>`（键=王国 ID）或 `Dictionary<long, ...>`（键=Actor ID）持有复杂状态；保存时实现 `ISnapshotSection<TState>` 由 `ZhuluSaveSchema` 收集。例：`FactionPoliticsManager._states`（`Scripts/Domain/FactionPoliticsManager.cs:82`）、`KejuManager._settings/_talentPool/_captainMarks/_cityCool`（`KejuManager.cs:61-64`）、`PersonHistoryManager._records`（`PersonHistoryManager.cs:51`）。
3. **原生特质作为状态与显示载体**：爵位（`zlr_tier_gong/hou/bo/zi/nan/tianzi`、游牧 `zlr_nomad_tier_*`）、功名（`zlr_xiucai/juren/jinshi/zhuangyuan` 与武举/游牧对应项）、官职（`zlr_office_*` / `zlr_nomad_office_*`）、身份/风评（仁君、贤相、暴君、昏君、明君、守成之主、太子、世子、城主、亡国之君、复国之君、前朝宗室）全部注册到游戏原生 `ActorTrait` 系统（`Scripts/Domain/TraitManager.cs:26-190, 302-330`）。作者利用原版「`traits_to_remove` 互斥链」让新爵位 `addTrait` 自动移除旧爵位（`Scripts/Domain/ZhuluTierService.cs:254-256` 注释），并用 `TraitManager.ClearReignOnlyTraits` / `ClearReignOnlyTraits` 清理离位君主的王权特质（`TraitManager.cs:613-660`；`Scripts/Adapters/KingTraitPatch.cs:35-38`）。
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
- `TraitManager`（`Scripts/Domain/TraitManager.cs`）：`RegisterAll` 把 10 个基础风评特质、身份特质、7×2 官职特质（东/游牧）、7 功名特质+7 游牧选拔特质、6 爵位+6 游牧等级、前朝宗室等写入原版特质表，并按 `TraitStats` 写属性加成（行 302-330）；通过 `TraitManager.ForTraitIconOverridePatch` 覆盖 `BaseUnlockableAsset.getSprite`（行 272-297）；年度 `OnKingdomYear` 维护君主风评/官风/贪官/野心家等，`OnGlobalYear` 检测亡国之君（行 662、911），`ClearReignOnlyTraits` 在退位时即时清王权特质（行 613-660）。

### 5.8 宏观—微观耦合点

| 宏观系统 | 写入的数值通道/原生结果 | 原生读取点（补丁） | 锚点 |
|---|---|---|---|
| 稳定度 | 税收乘算 `gold_income_multiplier`、忠诚加算 `city_loyalty_bonus` | `TaxModifierPatch`、`LoyaltyModifierPatch`、`StabilityChannelPatch` | `StabilityManager.cs:169-195`；`NativeModifierPatches.cs:37-81`；`DegenerateCityGuardPatch.cs:118-134` |
| 国策/官制/腐败 | 12 个通道（忠诚、税收、兵员上限、外交好感、建筑耐久、人口上限、科举效率、攻/防/速/血、稳定、厌战率、腐败率、朝贡） | 上述 + `CombatChannelPatches.ActorUpdateStatsPatch`（`damage/health/speed/armor`） | `ModifierChannels.cs:10-39`；`CombatChannelPatches.cs:26-52` |
| 天命 | 忠诚大档位 | `LoyaltyModifierPatch` | `OrthodoxMandateManager.cs:757-807` |
| 爵位/天命 | 城市上限保底（天命按天命值分档 8→30；公 10/侯 8/伯 6） | `MandateCityCapPatch`（`Kingdom.getMaxCities`） | `NativeModifierPatches.cs:198-249` |
| 爵位 | 地图铭牌显示爵位文字与贴图（不改存档国名） | `NameplateTierPatch`（`NameplateText.showTextKingdom`） | `Scripts/Adapters/NameplateTierPatch.cs:17-130` |
| 战争结算 | 原生 `cede.joinAnotherKingdom`、`World.world.wars.endWar`、`MakeVassal/ReleaseVassal` | 直接调原生 API | `ZhuluWarService.cs:958-1129`、`380-560` |
| 继承/无嗣 | `Kingdom.setKing`、原版选王行为 | `NoHeirSuccessionPatch`、`KingTraitPatch`、`KingSapientGatePatch` | `NoHeirSuccessionPatch.cs:39-113`、`KingTraitPatch.cs:17-73`、`KingSapientGatePatch.cs:13-63` |

## 6. 关键数据模型与数据结构

### 6.1 三层持久化世界观（作者的设计主线）

1. **唯一权威：存档目录内 `zhulu_snapshot.json`（gzip 可选）**——由 `ZhuluSnapshotV5`（`Version=5`, `WorldId`, `SavedAtYear`, `Sections: Dictionary<string, object>`，`Scripts/Persistence/ZhuluSnapshotV5.cs:11-29`）承载；`Sections` 的每个键对应一个已注册分区，值是 `Dictionary<王国ID 或 "__global__", TState>`（`Scripts/Persistence/ZhuluSaveSchema.cs:10-22`）。共 **23 个分区**（`ZhuluSaveCore.EnsureSchemaRegistered` 行 275-302；启动自检要求恰好 23，`ZhuluCompatibilityReport.cs:41-44`）：`treasury, stability, succession, vassal, claims, corruption, civilization, kingdom_ext, reparations, keju, families, royal_families, factions, faction_politics, person_histories, identities, policies, offices, orthodox_mandate, nomadic_mandate, chronicle, era_names, warfare`，其中 `warfare` 保存静态的 `ClaimWarTargets/ClaimWarStartYears/IndependenceWarStartYears`；LLM 相关的 `LlmCommentStore`、`LlmChronicleStore` 也被注册（行 298-302），但按 `SectionName` 统计，23 个分区数对应的是它在自检中的注册总数（注释与自检以「23/23」为准，`Scripts/Persistence/ZhuluSaveCore.cs:297`；`ZhuluCompatibilityReport.cs:43` 期望 23）——**[归纳] 实际 `SectionName` 列表在 `Scripts/` 全量检索有 23 个（含 reparations/warfare），LLM 两个 Store 额外注册，说明自检数字与注释存在轻微漂移，需要以运行时注册表为准**（见 §14）。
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
