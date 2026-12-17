# Agent Note: 双体制同构：东方农耕与游牧草原共用一套数值，只换称谓与过滤表

Status: implemented

## Problem

`逐鹿玩法速览.txt` 给出产品目标：东方（邑→子→伯→侯→公→天命国天朝）与游牧（部族→大部→部盟→汗国→大汗庭→王庭）两套彼此独立的天命/天眷，官制、科举、国策、党争在东西两套体制下「沿用相同效果、开销和等级门槛，只替换体系称谓」（`逐鹿玩法速览.txt:21-27`）。

若把两套体制写成两套独立系统，就要维护两份几乎相同的爵位判定、官席配额、国策定义与天命结算；任何数值调整都要改两遍，且两份实现会漂移。反过来，若只做一套系统、把称谓硬编码为东方，游牧国家就会显示「丞相/科举/皇帝」。

还有一类真实的线上事故驱动了「体制唯一权威源」的设计：国家体制按国王种族判定时，50:50 混编国（战争吞并/联姻）的主体种族随战斗死亡来回翻转，导致体制缓存 Eastern↔Nomadic 每帧振荡（日志 8 连翻转），体制振荡又触发改名链，结果两国国名互换（`Scripts/Domain/KingdomCivilizationService.cs:99-102` 注释）。另一次是「人类国变游牧」：按篡位者个人种族转制，兽人窃据人类国君位把整个人类国拖入游牧体制（`KingdomCivilizationService.cs:160-163` 注释）。

## Decision

### 1. 体制唯一权威源（`Scripts/Domain/KingdomCivilizationService.cs:8-177`）

- 枚举 `CivilizationType{Eastern=0, Nomadic=1}`。`Get(Kingdom)` 是唯一读取口；`_kingdomTypes[kingdomId]` 是缓存，`_foundingSpecies[kingdomId]` 记建国/判定时主体种，`_speciesDefaults[speciesId]` 记其他智慧种族的全图默认（按 `StableHash(WorldId + "|" + speciesId + "|zlr_civilization") & 1` 确定性生成，人类固定 Eastern、兽人固定 Nomadic，`KingdomCivilizationService.cs:38-56`）。
- **固定种硬绑定 + 迟滞**：`GetFixedSpeciesPin` 要求统计样本 ≥4 且主体种占比 ≥60% 才给出 human→Eastern / orc→Nomadic 的绑定；不足 4 只或未过 60% 返回 null 不干预（`KingdomCivilizationService.cs:102-129`）。`Get()` 命中缓存时若发现缓存与固定种绑定矛盾，即时自愈并重写国名（`KingdomCivilizationService.cs:60-86`）。
- **锁定与重绑**：`LockNewKingdom(kingdom, founder)` 在建国时锁定（`KingdomCivilizationService.cs:146-157`，调用点 `Scripts/Naming/ZhuluChineseNamePatches.cs:241`），重复调用不覆盖；普通继承不改体制。只有两个入口可重绑：叛乱成功转正（`Scripts/Adapters/ZhuluYearDriverPatch.cs:323`）与篡位改朝换代（`Scripts/Domain/DynastyObserver.cs:126`）。`RebindByRuler` 按国民主体种族多数决而非篡位者个人种族（`KingdomCivilizationService.cs:163-177`）。
- **读档自愈**：`ApplyStates` 后 `MigrateLegacyExistingWorld()`（空数据时按存量王国补判）+ `HealFixedSpeciesConflicts()`（缓存与主体种固定绑定矛盾时修正，`KingdomCivilizationService.cs:201-219, 274-300`）。
- 持久化：`CivilizationState{KingdomTypes, FoundingSpecies, SpeciesDefaults}`，分区名 `civilization`，单键 `"__global__"`（`KingdomCivilizationService.cs:182-199`）。

### 2. 同构等级：共用国力点公式与阈值（`Scripts/Domain/ZhuluTierService.cs`、`NomadicTierService.cs`）

- 国力点 `GetPowerPoints(k) = cities*6 + units/40`（`ZhuluTierService.cs:44-50`）；东方阈值 55/35/20/10 → 公/侯/伯/子/邑（`ZhuluTierService.cs:31-41, 58-65`）；游牧同阈值 55/35/20/10 → 大汗庭/汗国/部盟/大部/部族（`NomadicTierService.cs:21-28`）。天命国/王庭为第六档（`zlr_tier_tianzi` / `zlr_nomad_tier_wangting`），不入非天命档数组。
- 升降规则同构：升等需达标持续 10 年（`KEY_TIER_SINCE`），降等跌破当前档阈值 ×60% 才降（`ZhuluTierService.cs:209-239`）。爵位以原生特质承载（`zlr_tier_*` / `zlr_nomad_tier_*`），互为 `traits_to_remove` 自动替换（`ZhuluTierService.cs:8-19`）。
- 入口分流：`EnsureTierTrait` 里 `if (KingdomCivilizationService.Instance.IsNomadic(k)) { NomadicTierService.EnsureTierTrait(k, year); return; }`（`ZhuluTierService.cs:180-190`）。

### 3. 同构称谓：数值同源、名称按体制查表

- 官席配额与官名：`OfficeManager.GetOfficeTitleForKingdom` 按体制分派，游牧走 `GetNomadicOfficeTitle`（`Scripts/Domain/OfficeManager.cs:255-300`：百户长/千户长/万户长、盟府断事官、大断事官、大司牧、祭天官……），注释写明「官席数量与对应东方等级完全相同，只替换称谓」。
- 国策：`PolicyManager.CivFilterMap` 只登记少数体制专属政策（东方 6 条 `east`、草原 4 条 `nomad`），其余共用；游牧差异走 `NomadicPolicyTitles` + `NomadicCategoryValueMult`（军事 1.10、社会 1.05、经济 0.92、朝政 0.95）与 `NomadicCategoryUpkeepMult`（`Scripts/Domain/PolicyManager.cs:805-858`），`MeetsCivGate` 三处同口径过滤（AI 施政池、玩家颁布口、政策页）。
- 科举/选贤、党争/部族争斗、礼治/汗威、天命/天眷：同一套管理器与数值，仅称谓、特质 id 与说明文本按 `KingdomCivilizationService.Instance.IsNomadic(k)` 分流（`逐鹿玩法速览.txt:17-27`）。

## Alternatives considered

- **两套完全独立的领域系统（东方一套、游牧一套）** — 最强论据：各自演进互不干扰，游牧可以走完全不同的规则（如部落联盟而非官僚制）。被否：产品目标是「沿用相同效果、开销和等级门槛，只替换体系称谓」；两套实现意味着所有数值标定要维护两份且会漂移，UI 也要做两套。
- **只做一套系统，游牧仅换文本/特质名，不设体制状态** — 最强论据：改动最小，无需 `KingdomCivilizationService` 与体制持久化。被否：国策有体制专属条目与游牧倍率表、官名与爵位特质必须按体制分派、天命与天眷彼此独立且不能同国持有；没有权威体制状态就无法做这些分流，也无法做读档自愈。
- **按国王种族实时判定体制（不缓存、不锁定）** — 最强论据：不需要建国锁定与重绑入口，简单。被否：普通继承时国王种族变化会把整个国家拖入另一体制（用户实锤「人类国变游牧」），混编国主体种翻转导致每帧振荡与国名互换；因此改为建国锁定 + 仅叛乱转正/篡位重绑 + 主体种多数决（≥60% 且样本 ≥4）+ 读档自愈。

## Consequences

- **收益**：一套数值、两套称谓；国力点/阈值/升降规则只写一份；体制有唯一读取口与持久化分区，读档后能自愈历史污染；游牧专属政策与倍率用两张小表表达，不复制国策定义。
- **代价与已知上限**：`IsNomadic(k)` 的分支散落在爵位、官名、国策、科举、天命等多个管理器里（`rg IsNomadic` 有十余处），新增系统若忘记分流会默认走东方称谓；`NomadicTierService` 是独立静态类，与 `ZhuluTierService` 通过一处 `if` 分流，未抽成共同接口，数值同步靠注释约定（`NomadicTierService.cs:7`「与东方体系完全相同」）；`GetFixedSpeciesPin` 遍历 `kingdom.units` 统计种族，每次 `Get()` 未命中缓存或自愈检查时都有 O(单位数) 成本 [归纳]；游牧国策倍率（军事 1.10 / 经济 0.92）意味着并非严格「数值相同」。
- **何时重访**：第三种体制（如海权/部落）出现时应把「等级表 + 称谓表 + 过滤表」抽成数据驱动配置，而不是再加一个 `if`；`IsNomadic` 分支点应收敛到一个 `CivilizationProfile` 服务。

## Verification

- 静态锚点：`Scripts/Domain/KingdomCivilizationService.cs:60-129, 146-177, 182-219`；`Scripts/Domain/ZhuluTierService.cs:31-65, 180-190`；`Scripts/Domain/NomadicTierService.cs:21-28`；`Scripts/Domain/OfficeManager.cs:255-300`；`Scripts/Domain/PolicyManager.cs:805-858`。
- 测试：`Tests/InteropContractTests.cs:53-59` 仅钉住 `ZhuluTierService.GetKingdomTierId`/`GetTierName` 的公开签名（对外联动契约）；`Tests/DomainTests.cs` 只有 `FactionManager.GetFactionDisplayNameByTier` 的按位阶显示名用例（`DomainTests.cs:453-460`），没有 `ZhuluTierService.GetPowerPoints/GetTierId` 阈值或 `KingdomCivilizationService` 迟滞与自愈逻辑的独立单测（`rg ZhuluTier Tests/` 仅命中契约签名），属于需实机或补测的缺口。
- 相关存档机制见 [快照即权威：Schema v5 分区注册表](../../implemented/architecture/2026-12-17-snapshot-v5-single-source-of-truth.md)。
