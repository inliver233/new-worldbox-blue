# 人类个体、劳动建造物流与文明经济政权——融合设计研究（R1 逐章融合输入稿）

> 范围：为蓝图 `05-生物与神话生物AI.md`（社会部分）、`06-人类个体与家庭.md`、`07-劳动建造与物流.md`、`08-文明经济与政权.md` 的 R1 融合提供"证据 → 主张 → 结构/公式 → 测试 → 逐节改法"的施工级输入。**本稿不修改蓝图正文**；正文改法以编号 `HC-01…` 集中列在第 6 节，供 R1 逐条采纳或否决。
> 输入：草案 00/05/06/07/08、`synthesis/blueprint/00-baseline-review.md`、`synthesis/CONFLICT_PRESCAN.md`、`synthesis/TERMINOLOGY_GLOSSARY.md`、18 个重点项目的 `SUMMARY.md`/`ESSENCE.md`/`REPORT.md`/`DEEP_DIVE_*.md`。最后整理：2026-12-17。

## 0. 阅读说明：证据口径与三条总判断

### 0.1 证据口径

| 等级 | 含义 | 本稿写法 |
|---|---|---|
| A | 调研报告已核验的源码锚点（原锚点形如 `repos/<id>/<path>:行号`） | 直接写 `[项目id: 路径:行号]`，并注明"转引 reports/<id>/ESSENCE.md 或 REPORT.md" |
| B | 报告作者的归纳/结论（非逐行锚点） | 标 `[归纳]` |
| C | 本稿为《新世界盒》做的推断、取舍或参数建议 | 标 `[推断]` 或 `[建议]` |

关于"二次深挖探针"：本仓库中 Veloren rtsim、rim-rs ThinkTree、Porcupine 气体温度、SS14 内容子系统、CDDA 地图性能、Neighborly 社会/事件有独立 `DEEP_DIVE_*.md`；而 FMG 政治文化命名、Worlds 宏观、Alice POP 经济、Widelands 经济、GoblinCamp 匹配、KeeperRL AI、DwarfCorp 体素规划、Citybound 交通的深挖结论落在各自 `ESSENCE.md` 的对应精华条目与 `REPORT.md` 专节中。本稿按"探针问题"从这些 ESSENCE/REPORT 取锚点，不虚构不存在的 `DEEP_DIVE` 文件。

### 0.2 三条总判断

1. **06/07 的骨架是对的，缺的不是重写而是"厚度"**：06 缺社会深层（人格/情绪/记忆/有向关系/文化信仰语言/阶层/继承）与 LOD；07 缺 Job/Task 两级与前置链、格位/工具预留、批量匹配、配方与旗路网、调度预算。两者现有不变量（唯一位置、守恒、可解释四元组、双阈值迟滞）应原样保留。
2. **08 必须"需大改"**：现有 08 是"库存补货 + 文化四路径 + 政权六条件 + 抽象战争"，缺 GAP-06/07 指出的市场/价格/财政、文化/宗教/语言、王朝/附庸/阶层、编年史与宏观 LOD。补法不是推倒，而是按"T0 库存 → T1 价格 → T2 贸易路线 → T3 货币/税收/国库"分层叠加，并把文化/宗教/语言做成数据驱动的向量与生成器。
3. **先统一四件横向约定，否则三章会各自长歪**：① 整数定点与尺度统一（C-02/C-10：需求 0–100 f32 与 05 的 Q12 0–1 冲突）；② 类型登记簿（C-07：`BuildSite/MaterialLedger/Treaty/Motion/Army/Dynasty/Chronicle` 只在 02 登记一次）；③ 全项目分频与预算注册表（C-11，以 13 §5 为唯一来源并扩表）；④ 每格预算（C-01/C-04：`Chunk.owner` 入 Chunk，`TerritoryField.dist` 与 prominence 稀疏层不占全图每格预算）。

---

## 1. 总骨架：五级实体、三条链与统一约定

### 1.1 实体层级与 ID 总表

| 层级 | 实体 | ID | 归属/派生 | 草案现状 | 本稿建议 |
|---|---|---|---|---|---|
| L1 个体 | Person | `PersonId(u64)` | 名册槽位 + `gen` | 已有（06 §1） | 保留；增加扩展组件（§2.2） |
| L1.5 关系 | RelEdge | 无独立 ID（以 `(from,to,kind)` 或槽位索引） | 邻接表 | 只有 `partner/mother/father` | 新增有向关系边（§2.4） |
| L2 家庭 | Household / Lineage / Clan | `HouseholdId(u32)`、`LineageId(u32)`、`ClanId(u32)` | 成员列表 + 反向索引 | Household/lineage 已有，无 clan | 增 `Lineage` 与可选 `Clan`（多户联宗） |
| L3 聚落 | Settlement / Market | `SettlementId(u32)`、`MarketId(u32)` | 由名册与库存派生 | 已有（08 §1） | Market 与 Settlement 1:1（Alice 同构）[推断] |
| L4 政权 | Realm / Dynasty / Treaty / Army | `RealmId(u32)`、`DynastyId(u32)`、`TreatyId(u64)`、`ArmyId(u64)` | 聚落 `civil` + 派生 | Realm 已有，无 Dynasty | 增王朝、附庸关系、等级（部落/酋邦/王国/帝国） |
| L4.5 文化 | Culture / Faith / Language | `CultureId(u16)`、`FaithId(u16)`、`LanguageId(u16)` | 人格/聚落/政权聚合 | 仅 CultureId/FaithId | 增 `LanguageId`、`Religion` 实体、`HolySite` |
| L5 历史 | Event / Chronicle / LifeArchive | `EventId(u64)`、`ChronicleId(u32)` | 追加式 | Event/LifeArchive 已有 | 增编年史分层、因果链、重要性 |

**ID 规则沿用 00 §2**：单调发放、0 保留、对外引用永远用 ID；一切平局按 ID 升序。`Chunk.owner` 继续用 `RealmId(u32)`（与 08 §0 一致）。

### 1.2 三条链

```text
个体链：需求/情绪 → 意图(可解释四元组) → 行动(移动/工单/人生事件) → 事实(Event) → 个人史/编年史
实物链：产出 → 保管(Location) → 工单/预留 → 搬运/施工/加工/消费 → 守恒对账
权力链：家庭 → 聚落(派生) → 议案 → 政权(王朝/领袖) → 外交/战争 → 灭亡归档 → 编年史
```

三条链只在三个接口相交：`Event`（事实总线）、`Location`/`Transfer`（实物总线）、`PersonId`/`SettlementId`/`RealmId`（身份总线）。任何新系统若不能说明自己挂在哪条链、写哪条总线，就不应进入主线 [建议]。

### 1.3 横向统一约定（R1 必须先钉死）

| 约定 | 现状问题 | 本稿建议 | 依据 |
|---|---|---|---|
| 数值尺度 | 06 `hunger` 0–100 f32；05 需求 0–1 Q12；裁决声明禁浮点（C-02/C-10） | 统一 **Q12 `i32`（4096 = 1.0）或 `u16` 0–4096**；显示层再换算 0–100；查表替代 `powf`；坐标保持格 + 子格定点 | 05 §3.1 已用 Q12；06 §3.2 的 `curve` 查表思路可直接改成 Q12 表 |
| 双阈值迟滞 | 06 需求、07 补货、08 议案各自实现了同构的双阈值 | 抽成 `Hysteresis{enter, exit, hold}` 公共类型；所有"开/关"型决策必须用 | 06 §8.1 引 DFHack `goalGap`；08 §2 `floor/ceiling`；08 §7 议案 |
| 事件与因果 | 06 `Event.cause_ids` 复数已有，但无父事件/重要性/标签 | `Event` 增 `parent_event_id: Option<EventId>`、`importance: u8`、`tags: SmallVec<TagId,4>`、`visibility: Fact\|Rumor` | Neighborly 缺因果链（其 ESSENCE 精华 12 自承）；逐鹿个人史分级 |
| 确定性 | `stream(seed, sys, entity, tick, salt)` 已有；salt 计数器语义不清（C-09） | 所有随机调用走 `stream`，键包含稳定 ID 与语义标签；禁止全局 RNG；**所有遍历顺序与容器选择必须确定**（`BTreeMap`/排序 `Vec`，禁 `HashMap` 迭代） | 03/17/33 共识 C06/C14 |
| LOD | 13 已有"活跃块 + 分频"，但 06/08 未说明自身如何分档 | 采用四档 **L0 在场精算 / L1 离屏具名 / L2 户-聚落聚合 / L3 格级人口群**；切档由模拟状态（危险、工单、事件、玩家关注）决定，**不由镜头决定** | 铁律 1；13 §4.2/§5；Veloren `Actor.mode`、CDDA 气泡 [归纳] |
| 预算 | 13 §1.3 给 1024² 默认档 P95 ≤4 ms、2000 具名 + 2 万抽象乡民 | 06/07/08 每节给出"阶段 + 预算 + 降级"三元组；超预算先降频再降档，禁止静默丢步 | 13 §1.4 阶段分解 |

### 1.4 全项目时间尺度与分频（本稿建议扩 13 §5）

| 周期（tick） | 语义 | 典型系统 | 相位 |
|---:|---|---|---|
| 1 | 步 | 移动、火/水、战斗结算、搬运交付、硬抢占 | 无 |
| 2–4 | 感知/微决策 | 感知（按物种 2–4）、在场个体需求微调 | `person_id % period` 或 `chunk % period` |
| 8 | 家庭步 | 家庭需求结算、照护、在场个体需求/情绪、LOD 切换检查 | `household_id % 8` |
| 16 | 聚落步 | 库存汇总、工单生成、派工匹配、市场报价采样、住房检查 | `settlement_id % 16` |
| 40 | 经济周期（0.1 年） | 口粮分配、补货规划、价格更新、饥荒判定、市场出清、议案复核、军队补给 | `tick % 40 == 0`（结算在阶段 7） |
| 100 | 季 | 季归并 `SeasonLabor`、婚配/生育判定、忠诚趋势、文化扩散批次 | `tick % 100 == 0` |
| 120 | 政治步 | 议案生成节流、远征评估、外交冷却 | `tick % 120 == 0` |
| 400 | 年（1 年） | 税收/国库年报、继承/成年、科技结算、编年史年度条目、LOD 重评、王朝纪年 | `tick % 400 == 0`（生日按 `birth % 400` 错相） |
| 4000 | 十年 | 编年史裁剪、家系断代巡检、王朝/文化聚合快照、存档体检 | 低峰帧或分帧队列 |

> [推断] 上表把 08 的经济周期（40）、06 的生育（草案 `h%4`/40 tick）与 13 §5 的聚落 16/政权 40 统一为"40 tick 经济周期 + 100 tick 季 + 400 tick 年"三层，避免同一系统出现 40/100/400 之外的第四套节拍。任何新增周期必须先登记到该表。

---

## 2. 个体模型（06 章）

### 2.1 与基线草案的差异与修订建议总表

| 编号 | 草案现状 | 缺口/风险 | 修订建议 | 优先级 |
|---|---|---|---|---|
| D-06-01 | 五需求 + 派生 safety；`f32` 0–100 | 与 05 Q12 尺度冲突（C-10）；浮点进裁决（C-02） | 改 Q12 `u16` 0..4096；`urgency` 查表；显示换算 0–100 | P0 |
| D-06-02 | 只有 `mother/father/partner` + `Belief` | 无有向关系网、人格、情绪、记忆（GAP-06） | 增 `Personality`、`Mood/Thought`、`Memory`、`RelGraph` 组件 | P0 |
| D-06-03 | `EventKind` 闭合枚举 + `cause_ids` | 无概率式人生事件引擎、无冷却/互斥、无因果父事件、无重要性 | 增 `LifeEventDef`（RON）+ 考虑项公式 + 冷却/互斥 + `parent_event_id/importance` | P0 |
| D-06-04 | 婚配/生育/分家/断代有；无继承、无成长阶段、无师徒 | 财产/头衔/技能不传递，家族无积累 | 增 `LifeStage`、学徒/教育、`InheritanceRule`、家系/宗族 | P1 |
| D-06-05 | 迁居仅家庭探路者链 | 无链式迁移、无难民、无与 08 宏观迁徙/殖民的接口 | 增 `Caravan` 容量/风险、链式迁移、`Refugee` 流、与 08 殖民共用 | P1 |
| D-06-06 | 死亡五段顺序 + `DeathCause` 8 项 | 与 04/08 死因枚举三套（C-15）；死亡入口两套 | 统一 `DeathCause` 总枚举与 `kill` 唯一入口；保留五段顺序 | P0 |
| D-06-07 | 冷档案分页三档；`LifeArchive` 固定字段 | 无"一生摘要/里程碑/经历统计/头衔史" | 扩 `LifeArchive`：`milestones`、`top_title`、`cause_chain`、`importance` | P1 |
| D-06-08 | 决策只有需求评分 + 工单候选 + 硬抢占 | 无长期目标/人格/关系对决策的影响；无 ThinkTree/效用/事件选型对照 | 采用"硬抢占 → 效用选目标（Top-K）→ Job 状态机执行 → 可解释四元组"；长期走 LifeEvent | P1 |
| D-06-09 | 无个体 LOD 定义 | 大世界成本不可控 | 定义 L0–L3 四档与切换协议（§2.7） | P0 |
| D-06-10 | 未给 06 系统在 9 阶段中的落位与预算 | 实现者会各写各的 | 增"阶段—周期—预算"表（§2.8） | P1 |
| D-06-11 | 耦合只提"感知层威胁评分" | 未写与 04 温度/气候、03 食物产出、07 保管、05 高度的接口 | 增耦合接口表（§2.9） | P1 |
| D-06-12 | 火种开局 3 处 × 3–6 户 | 无"火种携带的文化/技艺/信仰/工具" | 火种户带 1–2 个初始 `Trait`/`Skill`/`Faith`，由种子决定 | P2 |

### 2.2 个体字段 Schema（Rust 草案）

保留草案 `Roster` SoA 的"热字段"部分（身份、位置、需求、当前动作、工单、携带、Belief），新增"扩展组件"用**稀疏槽位表**挂接（默认只有具名/在场个体分配，L2/L3 不分配）[建议]。这样 1024²/2000 具名个体的热数据仍 ≤ 8 MB 预算，而社会深度只在需要的个体上付出内存。

```rust
// —— 热字段（保留 06 §1.2，尺度改 Q12）——
pub struct Roster { /* ids, gen, alive, birth, death, where_, x, y, layer, home, settlement, presence,
                       mother, father, partner, sex, action, intent, job, carrying, belief, wake ... */
    pub hunger: Vec<u16>,   // Q12 0..4096，4096 = 饿极
    pub energy: Vec<u16>,   // Q12
    pub health: Vec<u16>,   // Q12
    pub social: Vec<u16>,   // Q12
    pub mood:   Vec<i16>,   // 0..1000，基线 500
}

// —— 扩展组件（SparseMap<PersonId, T>，仅具名个体）——
pub struct Persona {
    pub personality: [i8; 8],          // 开放/尽责/外向/宜人/神经质/野心/虔诚/攻击（-100..100）
    pub traits: SmallVec<TraitId, 6>,  // 可逆效果束（Neighborly 风格，见下）
    pub goals: SmallVec<Goal, 2>,      // 长期目标：Family/Wealth/Status/Faith/Revenge/Wander/Thrive
    pub culture: CultureId,
    pub faith: Option<FaithId>,
    pub language: LanguageId,
    pub class: SocialClass,            // 底层/平民/匠人/士/贵族/祭司（数据表可扩）
    pub occupation: Option<Occupation>,
}
pub struct Occupation { pub role: JobRoleId, pub workplace: Option<BuildId>, pub level: u8, pub since: Tick }
pub struct SkillSet { pub v: SmallVec<(SkillId, Skill), 8> }   // Skill { level: u8, xp: u16 }
pub struct RelGraph { pub edges: SmallVec<RelEdge, 16> }       // 上限 16–32，超出按 |trust|+|affection| 剪枝
pub struct RelEdge {
    pub other: PersonId,
    pub kind: RelKind,                 // Kin/Parent/Child/Sibling/Spouse/Friend/Rival/Enemy/Mentor/Student/Colleague/Liege/Vassal
    pub trust: i16, pub affection: i16, pub fear: i16, pub respect: i16,  // -100..100
    pub interactions: u16, pub last_tick: Tick,
}
pub struct Thought { pub def: ThoughtDefId, pub stage: u8, pub age: u16, pub duration: u16, pub stack: u8 }
pub struct MoodState { pub base: i16, pub thoughts: SmallVec<Thought, 8>, pub level: i16, pub last_break: Tick }
pub struct MemorySlots { pub short: SmallVec<Memory, 8>, pub long: SmallVec<Memory, 8> } // [推断] 借鉴 DF 短期/长期槽位
pub struct Memory { pub kind: MemKind, pub subject: u64, pub tick: Tick, pub valence: i8, pub strength: u8, pub expires: Option<Tick> }
```

**可逆特质效果束**（直接迁移 Neighborly 思路并修其 bug）[27-neighborly: `src/neighborly/components/traits.py:87-107,148-202`、`src/neighborly/effects/effects.py:27-249`]：

```rust
pub enum Effect {
    StatBuff { stat: StatId, source: EffectSource, add: i16, mul_permille: i16 },
    SkillBonus { skill: SkillId, add: i8 },
    LocationPref { rule: PrefRule },
    SocialRule { rule: SocialRuleId },     // 例：亲属禁婚、轻信、排外
}
pub struct TraitDef { pub id: TraitId, pub effects: Vec<Effect>, pub conflicts: Vec<TraitId>,
                      pub inherit_permille: u16, pub tags: Vec<TagId> }
// 规则：add_trait 先查重与双向冲突 → 应用 effects；remove_trait 按 source 精确撤销（Neighborly 的 remove_social_rule 误调 add_rule 的缺陷必须写回归测试）
```

> [推断] 人格 8 维、`SocialClass`、`Goal` 的具体枚举建议作为 RON 数据表而非硬编码，方便后续扩到 300+ 生物/文化；但 `RelKind`/`Effect` 作为强类型枚举，避免 Neighborly 的字符串特质 id 查询约定问题（其 ESSENCE 精华 3 自承）。

### 2.3 人生事件引擎：LifeEvent 与可追溯的"一生"

**问题**：草案的个人史是"事后记录"（`EventKind` 闭合枚举），能回答"发生了什么"，但回答不了"为什么发生/为什么没发生"，也没有概率式的人生阶段事件（求学、拜师、升迁、皈依、远行、继承、背叛）。Neighborly 的"事件即行为"给出了可迁移的答案，但带有已证实的缺陷（纯概率阈值无冷却/互斥、事件先记录后执行、`_data` 不导出、无因果链）。

**Neighborly 的考虑项公式（带否决的算术平均）**[27-neighborly: `src/neighborly/life_event.py:288-318`、`src/neighborly/systems.py:782-835`；转引 ESSENCE 精华 2]：

```text
p = (base + Σ_{c: c>0} c) / (1 + #{c: c>0})      # base 也计一项
c == 0  → p = 0（硬否决，立即 break）
c < 0   → 不适用，忽略
命中阈值 p >= 0.5 后，在候选中按 p 加权抽 1 个
```

**本稿建议的 `LifeEventDef`（RON）与执行器**：

```rust
// assets/data/life_events.ron
LifeEventDef(
  id: "marry", cadence: Season, roles: ["subject", "spouse"], base: 0.15,
  hard: HardGuards(age: (16, 60), cooldown: 1600, mutex: ["courting", "betrothed"], requires: [MaritalStatus(Single)]),
  considerations: [
    C("not_kin",          |e| if kin_depth(e.subject, e.spouse) <= 3 { 0.0 } else { -1.0 }), // -1 不适用/通过
    C("social",           |e| social_norm(e.subject)),
    C("wealth",           |e| wealth_fit(e.subject, e.spouse)),
    C("personality",      |e| agree_fit(e.subject, e.spouse)),
    C("family_approval",  |e| approval(e)),
  ],
  effects: [JoinHousehold, ShareBelief, SetPartner, FireEvent("wedding")],
  importance: 60, tags: ["family", "life"],
)
```

执行规则（修补 Neighborly 的缺陷）[建议]：

1. **每角色每季至多 1 个 LifeEvent**（月度 cadence 的事件走月度轮转，按 `person_id % 4` 错相到 4 个季度内的某一季），并写 `last_event_tick`；同一 `(subject, def)` 受 `cooldown` 约束；`mutex` 组内互斥。
2. **硬资格先行**：`instantiate(subject)` 只做 O(1) 硬检查（年龄、性别、状态、组件存在）；候选对象（配偶、师父、雇主、目的地）从**每月刷新的索引**取（可婚配池、空岗池、可收徒池），禁止每次全量扫描（Neighborly `StartANewJob` 每次全扫企业是其反例，ESSENCE 精华 14）。
3. **执行顺序改为 `execute → record → notify`**（Neighborly 是先 record 再 execute，监听器读到变更前状态，其迁移手册阶段 0 已建议修正）。
4. **因果与重要性**：事件写 `parent_event_id`（例：饥荒 → 迁徙 → 死亡）、`importance`（0–100）与 `tags`；只有 `importance >= 40` 或 `log_event` 才进个人史主线，低重要性归并进 `SeasonLabor` 或月度摘要。
5. **失败也留痕**：`LifeEventBlocked { event, reason, evidence }`（如 `KinTooClose`、`InsufficientFood`、`NoVacancy`），观察器可回答"这户为什么没搬成/为什么没结成婚"——与 06 §5.4 的 `DepartBlock` 同构。

**一生可追溯的最小集合**（`LifeArchive` 扩展）：

```rust
pub struct LifeArchive {
    /* 草案字段：id, sex, born, died, cause, name, household, settlement, mother, father, partner, children, lifespan_years */
    pub milestones: SmallVec<Milestone, 12>,   // (tick, kind, importance, event_id)：出生/成婚/首子/拜师/立业/迁居/任官/建国/战死…
    pub top_title: Option<Title>,              // 曾任最高称谓（称谓史保留在 NameRecord.titles）
    pub cause_chain: SmallVec<EventId, 4>,     // 死因因果链（例：歉收→粮仓被劫→饥荒→饿死）
    pub citizenship: SmallVec<(RealmId, Tick), 4>, // 08 §9 已要求
    pub skills_at_death: SmallVec<(SkillId, u8), 4>,
    pub importance: u8,                        // 人物在编年史中的分量（用于编年史抽样）
}
```

**候选人生事件清单（首批 24 个）**[建议]：`court`、`marry`、`divorce`、`have_child`、`apprentice`、`graduate`、`start_job`、`promote`、`quit_job`、`retire`、`inherit`、`move_out`（分家）、`migrate`、`scout`、`found_settlement`、`convert_faith`、`pilgrimage`、`join_army`、`wound`、`be_routed`、`feud`（结仇/复仇）、`befriend`、`guild_join`、`office_appoint`（任官/升爵）。其中 `migrate/found_settlement/join_army` 必须调用 06 §5 与 08 §8 的既有流程，LifeEvent 只负责"触发与资格"，不绕过守恒与工单。

### 2.4 生命周期：婚配、生育、继承、迁徙、成长、衰老、死亡

**婚配**：保留草案的约束顺序（`NotMet → KinTooClose → AgeTooYoung(<16) → AgeGapTooLarge(>20) → AlreadyPartnered → Unwilling → Forbidden`）与意愿公式（`0.35*social + 0.25*health + 0.20*age_fit + 0.10*(1-children/4) + 0.10*economic`，阈值 0.45）。修订：
- `kin_depth` 改为预计算的 3 代祖先集合交集（O(1) 位集或小数组），不再每次双向 BFS [推断]；
- 婚配池按 `(settlement, sex, age_band, marital_status)` 建索引，每月/季刷新一次；同聚落优先，跨聚落只在贸易/迁徙/联姻时开放；
- 增 `MarriageType`（Monogamy 默认；文化可开 Polygyny）、`Residence`（Neolocal/Patrilocal/Matrilocal，草案已有 `marriage_residence`）、`Dowry`/`BridePrice`（与 08 市场/家庭存粮耦合，走 `transfer` 守恒）；
- 跨聚落/跨政权联姻写 `RoyalMarriage` 事件，为 08 外交提供 `+opinion` 与 `CasusBelli`（继承宣称）[推断]。

**生育**：保留生育力窗口与 `base_rate`（0.045/40 tick）。修订为 Q12 整数概率；加孕期（约 9 个月 = 300 tick，Neighborly `Pregnant.due_date` 9 个月同理 [27-neighborly: `plugins/default_events.py` 怀孕事件]）与哺乳期；前置条件（伴侣在、`health > 60`、家庭存粮 ≥ 6）保留；`spawn_infant` 后写 `Birth` 事件并扣 2 粮到 `Location::Consumed`（修正 C-14 命名）。

**成长与教育**：`LifeStage::{Infant(0-3), Child(4-11), Adolescent(12-15), Adult(16-59), Elder(60+)}`；草案 `child_age_years=12`、`adult_age_years=16` 与 `can_claim`（<12 不能接工单）对齐：12–15 岁可接"学徒/轻活"工单（系数 0.5），16 岁成人。技能学习：在岗 `xp += 1`（按工单难度），师徒同设施按 08 §4 的 `stream(seed, CULTURE, learner, tick, salt)` 每月判定 +1；技能等级 0–10，影响 07 的 `skill_match` 与产出速度 [建议]。

**继承**：草案只写"分家"不写继承。建议：
```rust
pub enum InheritanceRule { Primogeniture, Ultimogeniture, Equal, Matrilineal, Elective }
pub struct Inheritance { pub rule: InheritanceRule, // 由文化/政权决定
    pub house: Option<BuildId>, pub goods: u32, pub tools: SmallVec<ItemId,4>,
    pub title: Option<Title>, pub debts: u32 }
```
死亡五段中在 ④ 与 ⑤ 之间插"遗产分配"：配偶/子女/宗族按规则继承房屋、工具、存粮、头衔（`Title::Chief` 等）；无人继承则收归家庭/聚落（写 `Escheat` 事实），**不得凭空消失**（走 `transfer` 到聚落仓或 `Location::Consumed` 并记账）。家系（`lineage`）断代判定保留 06 §4.6；新增 `Clan`（多户共享祖籍/姓氏/祭祀，可跨聚落）作为 08 宗族/氏族的接口 [推断]。

**迁徙**：保留草案 §5 家庭探路者→携粮出发→途中消费→抵达建镇全链与 `DepartBlock/ArriveBlock`。修订：
- 增 `Caravan { id, members, goods, capacity, speed, route, risk, state }`，与 07 §7 载具（陆车/船）共用 `VesselId`/`CartId` 或统一 `TransportId`；
- **链式迁移**：先遣户抵达并建立存粮后，原聚落亲属户可发起 `FollowKin`（概率由关系 `trust` 与目的地供需比决定）；
- **难民流**：战争/饥荒/灾害由 08 产生 `RefugeePulse { from, to_hint, count, tick }`，06 负责逐户落地（写 `Refugee` 事件，`SurvivorFate` 与 08 §9 对齐）；
- 与 08 的"殖民/拓荒"共用 `found_settlement` 流程（08 §4.2 选址评分 + 06 `depart/arrive`）。

**衰老与死亡**：保留五段顺序（① 释放工单 ② 落货 ③ 移出索引 ④ 死亡/家属事件 ⑤ 归档并允许复用）与 `lifespan_years`（60–89）。修订：死因统一（见 C-15）；死亡时清理 `RelGraph` 反向边、释放 `Occupation` 岗位、触发继承与岗位补员（07）、写入编年史候选（08）；`DeathCause` 总枚举建议：
```rust
pub enum DeathCause { Starvation, OldAge, Disease, Violence, Battle(BattleId), Disaster, Drowning, Exposure, Accident, Execution, Unknown }
// 与 04 的动物 DeathCause（Predated/Harvested/Starved/Aged/Environment/Culled/Accident）做映射表：Starved↔Starvation, Aged↔OldAge, …
```

### 2.5 情绪、心情与记忆

草案只有 `social` 一个标量。建议组合三套已有证据的最小实现：

1. **想法→心情**（rim-rs）[06-rim-rs: `crates/rimworld_sim/src/mood.rs:319-349,351-373,380-395,554-653`；转引 ESSENCE 精华 14]：`total_mood_offset` 按组求均值后乘堆叠幂；`instant_level = clamp(base + offset/100, 0, 1)`；`seek()` 每 150 tick 向即时值靠近 `rise×0.06`/`fall×0.06`；崩溃用阈值计数（`>=2000`）+ MTB（0.5/0.8/4 天）+ `Reservoir` 权重抽取；恢复每 30 tick 判定。映射到本作：`Thought` 来自事件（丧亲、饥荒、成婚、升迁、战败、节庆），`mood` 0–1000，阈值触发 `MentalBreak::{Wander, Riot, RefuseWork, Despair}`，并把 `mood` 作为 LifeEvent 的考虑项与 08 稳定度的个体侧输入。
2. **流言/报告与情绪**（Veloren）[16-veloren: `rtsim/src/data/report.rs:25-63`、`rtsim/src/data/sentiment.rs:109-156`；转引 ESSENCE 精华 9]：`Report { kind: Death|Theft|Battle|Famine, at }` 带过期（谋杀 15 天、普通死亡 5 天、偷窃 1.5 天）；`Sentiment { positivity: i8 }` 带饱和、概率衰减（`DECAY_TIME_FACTOR=2500`）、容量上限（NPC 128/阵营 1024，超限保留绝对值最大者）；传播靠"回家/回站"合流，而非全局广播。映射：`Belief` 增加 `Rumor` 类型与过期；聚落/政权作为"公告板"聚合 `known_reports`。
3. **短期/长期记忆槽**（DF 思路，报告未直接给锚点，标 `[推断]`）：`MemorySlots{short: 8, long: 8}`，强情绪事件（|valence| 高）从短期晋升长期，长期记忆参与人格漂移与 LifeEvent 考虑项；L1 离屏个体只保留长期槽与计数。

### 2.6 行动循环：行为栈 / 效用 / ThinkTree 的取舍

| 范式 | 代表项目与锚点 | 优点 | 代价/边界 | 本作用法 |
|---|---|---|---|---|
| 效用行为栈 + 权重降序剪枝 | KeeperRL `monster_ai.cpp:1224-1262`、`task_map.cpp:64-123`（转引 ESSENCE 精华 3/4） | 每回合重评 3–6 个行为、配置少、可序列化 | 权重须降序；行为内部自管缓存；无多步规划 | **在场个体（L0）主循环**：硬抢占 → 5–8 个候选行为打分 |
| 数据化 ThinkTree + WorkGiver + 声明式预留 | rim-rs `think.rs:222-575`、`work.rs:129-173,534-656`、`reservation.rs:84-320`（转引 ESSENCE 精华 4–8） | 可解释、可安全降级、Mod 挂点、无中央队列互斥 | 线性预留/逐候选 A* 在大规模是热点 | 借鉴其 **WorkGiver 契约** 与 **Reservation 语义**；不照抄集中巨 Sim 与线性扫描 |
| Task（全局比较）+ Act（协程行为树） | DwarfCorp `Task.cs:9-55`、`TaskManager.cs:63-99,186-313,320-430`、`CreatureAI.cs:185-236`（转引 ESSENCE 精华 1/9） | 分配与执行解耦；贪心/匈牙利可切换；4 秒抢占冷却 | 无空间索引 O(N×M)；以 Name 为 ID | 用于 **07 批量匹配**与抢占冷却 |
| 权重表 + 可序列化 Job 状态机 | ashfolk `work-planner.ts:38`、`era-work.ts:21`、`jobs/job.ts`（转引 ESSENCE 精华 4） | 无需行为树/GOAP 即可分工；易存档调试 | 打断分类需显式 | 借鉴"13 项 WORK_OPTIONS + 时代工作"的**权重表**做法 |
| 事件即行为（概率考虑式人生事件） | Neighborly `life_event.py:223-348`、`systems.py:782-835` | 月步进即可产生数代叙事；外部可追加考虑项 | 缺冷却/互斥；无空间 | **L1/L2 的月度/季度人生事件**（§2.3） |
| Action 组合子 | Veloren `rtsim/src/ai/mod.rs:150,177-408`（转引 SUMMARY 精华 4） | `then/choose/repeat/stop_if/interrupt_with` 可组合、复用片段 | 需自建组合子求值器 | 可选：给少量"英雄/将领"用组合子写剧本化行为 [推断] |
| HTN 异步规划 | SS14 `HTNSystem.cs:26,178,342`、`HTNPlanJob.cs:39`（转引 SUMMARY 精华） | 少量 NPC 多步任务、可挂起（4 ms 队列/128 NPC 配额） | 内容与调试成本高；42 份材料无 GOAP 案例 | **不进入主线**；只对英雄/使节/将领预留 |

**推荐执行循环（L0，每 tick 或每 2 tick）**：

```text
1) 硬触发检查（火/兽/溺水/饿极/睡眠债/被袭）→ 命中即抢占（保留 work_done、carrying、abandon 原因）
2) 若当前 Job 仍有效且未到重评间隔：推进 Job 状态机（07）
3) 否则用效用打分选目标：
   score(a) = w_need·urgency(need) + w_job·job_utility(a) + w_role·role_fit(a)
            + w_social·social_pull(a) + w_goal·goal_fit(a) + commit_bias(当前)
   全部 Q12 整数；候选取 Top-K（K=6）；同分按 (score desc, target_id asc)
4) 写 IntentState{action, reason, target, abandon, score, decided_at, wake}（草案 §8.3 四元组保留）
5) 裁决阶段串行提交；动作结果写 Event（必要时 LifeEvent）
```

**L1/L2**：不逐 tick 跑步骤 1–5，改为每 8 tick 更新需求闭式/查表、每季跑 LifeEvent、工作按"聚落岗位需求 + 成员技能"做聚合产出，个人层面只保留 `PersonId` 与关键事件（铁律 2：聚合体必须能展开为真实 `PersonId` 列表，聚合体不持有属性、不参与裁决——草案 §0 已写，本稿沿用）。

### 2.7 LOD 档位（06 新增小节）

| 档 | 名称 | 触发（模拟状态） | 更新 | 保留 | 关闭/降级 |
|---|---|---|---|---|---|
| L0 | 在场精算 | 位于活跃块/有工单/战斗/被玩家选中/事件主角 | 每 tick/2 tick 决策；完整需求、情绪、路径、Job | 全部组件 | 离开活跃块且无挂起事件 → L1 |
| L1 | 离屏具名 | 非活跃块中的具名个体 | 每 8 tick 需求；每季 LifeEvent；岗位聚合产出 | 身份、生卒、需求、技能、关系（剪枝后）、长期记忆 | 连续 N 季无事件且非关键人物 → L2 |
| L2 | 户/聚落聚合 | 离屏且低重要性的整户 | 每 40 tick 户级库存/人口/生育期望；事件按期望落地为具名 | `Household` + 成员 `PersonId`（可展开）；生/死/婚/迁逐条落地 | 仅压力档且显式开启 → L3 |
| L3 | 格级人口群 | 压力档（13 §1.3 "抽象乡民"） | 每 40 tick 闭式人口 + 迁移份额（Worlds 公式） | 格级统计 + 可展开近似名单（标注"抽象"） | 玩家关注/灾害 → 激活补结并升 L0/L1 |

> [推断] 切换只看模拟状态（危险、工单、事件、活跃块、玩家标记的"关注"），不看镜头；镜头只影响渲染细节（铁律 1）。升档必须走 13 §4.2 的 `catch_up` 补结语义，否则"一直观察 vs 从未观察"会不一致。

### 2.8 每 tick 更新顺序与预算（06）

| 阶段（13 §1.4） | 06 的工作 | 周期 | 预算（1024²/2000 具名） |
|---|---|---|---:|
| 2 environment | 温度/天气写入个体体感缓存（供 cold/heatstroke） | 1 / 8 | 含在环境 0.30 ms |
| 3 perception | 威胁/食物/同伴线索 → Belief（safety 派生） | 2–4 | 含在感知 1.00 ms |
| 4 planning | 效用打分、LifeEvent 资格检查（错相）、路径请求 | 1–8；LifeEvent 季/月 | 0.30 ms（占规划 0.80 的约 1/3） |
| 5 adjudicate | 硬抢占、婚配/工单竞争、资源裁决 | 1；婚配季 | 含在裁决 0.25 ms |
| 6 commit | 移动、吃/睡/照护、transfer、出生/死亡/继承 | 1 | 0.15 ms（含在提交 0.60） |
| 7 cycles | 家庭 8 tick、生育/婚配 40/100、聚落派生 16、季归并 100、年继承/成年 400 | 8/16/40/100/400 | 0.10 ms |
| 8 events | 写 Event/LifeArchive 摘要/情绪 Thought | 1 | 含在事件 0.20 ms |

**降级顺序**：感知周期 2→4 → 决策冷却拉长 → L1 比例提高 → 暂停非关键 LifeEvent 的"未命中记录" → 降 L2/L3（仅压力档）。任何降级必须记 `PerfDegrade` 事件并在 HUD 显示，禁止静默 [建议]。

### 2.9 与气候/地形/网格物理的耦合接口（06）

| 来源系统 | 接口（只读/写入） | 06 消费方式 | 依据/备注 |
|---|---|---|---|
| 03/04 食物产出（采集/渔/农/牧） | `food_yield(cell, season) -> u16` | 家庭/聚落存粮、饥荒、`hunger` 来源；06 不直接改地形 | 草案 06 §3.2 口粮 5–6 单位/成人/年与 08 税收同单位（00 §2.1） |
| 04 温度/天气/季节 | `ambient_temp(cell) -> i16`（Q8 ℃）、`weather(cell)` | `cold/heatstroke` 标志；室内用房间温度（Porcupine 房间级 `AtmosphereComponent`：气体质量 + 内能守恒，`temperature = energy/mass`）[10-porcupine: `AtmosphereComponent.cs:21-32,92-176,202-211`] | 建筑 `EnclosesRooms` 泛洪成房间；无房间模型时用"建筑等级 + 季节"近似 [推断] |
| 03/09 地形与寻路 | `path.cost(a,b)`、`passable(cell, layer)`、`column(cell)` | 取水成本、迁徙路径、`Where::Ground/Inside/Aboard`；05 的 `altitude` 归入 `Where::Air{cell, altitude}`（C-05） | 草案 06 §9.1 `water_trip_cost` |
| 04 火/灾害/巨兽 | 事件 `Cue::Fire/Beast/Flood` | 硬抢占 `FireAdjacent/BeastWithin/Drowning`；健康伤害 | 草案 §8.2 |
| 07 保管/工单/建造 | `Location`/`Transfer`、`BuildId`（住所/仓库） | 家庭 `store`、食物容器、工具/装备、死亡落货 | 草案 §4.2；`Location::Consumed` 统一（C-14） |
| 05 动物/神话生物 | 威胁 `severity`、`canSense` | `safety_score`；巨兽袭击触发迁徙/难民 | 草案 §3.4 |
| 08 聚落/政权/市场 | `SettlementId`、`RealmId`、价格/税收/救济 | 税负、口粮、工资、救济忠诚、征兵 | 见 §4 |

<!-- APPEND-1 -->
