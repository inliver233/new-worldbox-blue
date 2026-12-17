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

---

## 3. 劳动、建造与物流（07 章）

### 3.1 与基线草案的差异与修订建议总表

| 编号 | 草案现状 | 缺口/风险 | 修订建议 | 优先级 |
|---|---|---|---|---|
| D-07-01 | §3.1 标题写"八段"，`JobPhase` 枚举实际 11 个变体（Open…Cancelled） | 文档自相矛盾，实现者不知以哪个为准 | 统一为"工单生命周期（11 态）"，并画合法迁移表；`Done/Cancelled` 为终态 | P0 |
| D-07-02 | 单一扁平 `Job`，无子任务/前置/父作业 | 生产/建造的"取料→搬运→施工→验收"只能靠阶段硬编码，新增配方要改状态机 | 增 `JobStep` + `pre_reqs` + `parent` + `attempts`（GoblinCamp Job/Task 两级） | P0 |
| D-07-03 | 只有物品 `reserved` 额度 | 无格位/工位/工具/容器槽预留，两人可抢同一施工位或同一把斧 | 增统一 `Reservation`（Item/Cell/Slot/Tool/Pile），带 `max_claims/expires`，释放对称 | P0 |
| D-07-04 | 六因子打分 + `waited`；逐工单逐人 | 缺少批量匹配与工具/职业硬过滤；大聚落 O(J×W) | 候选桶 + Top-K + 每 tick 每 (priority,kind) ≤20×20 匈牙利（可退化为贪心）；加 `tool_match` 因子 | P1 |
| D-07-05 | 四阶段建造，`BuildSite` 单格 | 无多格蓝图/朝向/变体/升级/维修；无施工优先级 | 增 `BlueprintDef`（footprint/stages/deps/cost/workers）；保留四阶段与"预留替代预付" | P1 |
| D-07-06 | 容器 + floor/ceiling 补货；无堆区/仓储过滤 | 无 Stockpile（堆区）、无"需求再平衡/按需扩容" | 借鉴 GoblinCamp `Stockpile` demand 与 DF 堆区；容器加 `accepts` 过滤 | P2 |
| D-07-07 | 搬运靠逐人工单；无旗路网 | 城市规模大时搬运工单爆炸、路径拥堵 | 两档方案：A 任务式搬运（默认，≤~200 工人/聚落）；B 旗-路-搬运工网络（Widelands：合并即时/分裂延迟/200 ms balance/Request-Supply-Transfer） | P1 |
| D-07-08 | 工具只有 `Tool` + 耐久；无配方/生产链/副产物/腐败 | 加工与生产链缺数据 schema；食物不腐败会破坏经济压力 | 增 `RecipeDef`（Consume 组合、两级效率、副产物、设施、技能、科技）；食物加 `spoil_ticks` | P1 |
| D-07-09 | 无显式调度预算/分频（只有"每步"） | 大世界工单生成与匹配会成尖峰 | 工单生成 16 tick 错相、匹配每 tick 预算、经济 40 tick；活跃集 + hash 错峰 | P0 |
| D-07-10 | `ops` 去重表上限 65536、淘汰最旧（C-23） | 长跑/读档回放时同 `op` 可能返回不同回执 | 改为"窗口 = 当前在途 op 区间 + 最近 K 条已结算"，窗口外按 `op` 只保留摘要；入档独立段 | P0 |
| D-07-11 | 载具 3 级船 + 陆车到岸；无航线/船队调度 | 多船多港会互相抢货/空驶 | 借鉴 Widelands 船队/航线与 `shipping_schedule`（报告已提及未逐行读，标 `[待验证]`）：航线 + 周期 + 容量 + 优先级 | P2 |
| D-07-12 | 守恒账本 8 项（产出/进口/加工/建造/食用/损毁/外运） | 缺"腐败/磨损/工具报废"归类；`BuildSite` 等类型未登记（C-07） | 增 `spoiled`/`wear` 两栏（或归 `lost` 并注明）；类型登记到 02 附录 | P1 |

### 3.2 Job/Task 模型（Rust 草案）

**证据**：GoblinCamp 的 `Job` 携带有序 `tasks`、`preReqs`、`parent`、`reservedEntities/reservedSpot/reservedContainer/tool/attempts`，复合流程把搬运拆成 Pickup 子作业挂到父作业 `PreReqs()`，前置全部完成才解冻；失败/取消在析构中释放并由 `Fail()` 级联父作业 [09-goblin-camp: `Include/Goblin/Task/Job.hpp:45-160`、`Source/Task/Job.cpp:64-79,186-225`、`Source/Task/JobManager.cpp:172-214`；转引 ESSENCE 精华 1]。Widelands 用 `Request/Supply/Transfer` 三件套把需求、供给、在途变成可序列化对象 [13-widelands: `src/economy/request.cc:282-350`、`economy.h:57-110`]。rim-rs 用 `Reservation` + `Destination` 做无中央队列互斥与站位 [06-rim-rs: `reservation.rs:84-320`]。本稿综合为下列结构：

```rust
pub struct Job {
    pub id: JobId,
    pub kind: JobKind,                 // Fell, Mine, Haul, Build, Craft, Repair, Demolish, Retrieve, Farm, Fish, Hunt, Care, Fight, Scout, Trade, BuildShip...
    pub priority: u8,                  // 0..255，类型基础优先级 × 玩家/议案加权
    pub phase: JobPhase,               // 保留草案 11 态
    pub worker: Option<PersonId>,
    pub site: TargetRef,               // Cell / BuildId / ItemId / PileId / PersonId / VesselId
    pub steps: SmallVec<JobStep, 4>,   // 有序执行步骤（Job/Task 两级）
    pub step_idx: u8,
    pub work_done: u32, pub work_need: u32,   // 实际累计 tick，只在 Working 段 +1
    pub pre_reqs: SmallVec<JobId, 2>,  // 前置子作业（全部 Done 才解冻）
    pub parent: Option<JobId>,         // 失败/取消时向上级联
    pub attempts: u8,                  // 失败次数；超限则放弃并写 JobFailed
    pub waited: u32,                   // 等待年龄（草案已有）
    pub reserved: SmallVec<Reservation, 4>,
    pub created_at: Tick, pub interrupted: Option<InterruptReason>,
    pub settlement: SettlementId, pub origin: JobOrigin,  // 规划/玩家/议案/人生事件
}

pub enum JobStep {
    GoTo(TargetRef),
    PickUp { lot: ItemId, from: Location, qty: u32 },
    Haul { to: Location, qty: u32 },
    HandOver { to: Location, qty: u32 },
    Work { ticks: u32, tool: Option<ToolKind>, skill: Option<(SkillId, u8)> },
    Craft { recipe: RecipeId, count: u16 },
    WaitFor { cond: WakeCond, timeout: u32 },
    Release(TargetRef),
}

pub enum JobPhase { Open, Claimed, ToSource, PickUp, Hauling, HandOver, ToPost, Working, Acceptance, Done, Cancelled }

pub enum JobEvent { Progress, Blocked(Blocked), Done, Failed(FailReason), Preempted(InterruptReason), ChildFailed(JobId) }
```

**链式任务（建造/生产/修复）**：以"建一座屋"为例：

```text
BuildJob(id=B1, kind=Build, steps=[GoTo(site), Work(...)×4 阶段], pre_reqs=[HaulJob(wood 6), HaulJob(stone 4)])
  └─ 每个 HaulJob 由 commission 时按阶段材料生成，自带 steps=[GoTo(src), PickUp, Haul, HandOver, GoTo(site)]
       └─ 若某 HaulJob 失败（源空/路断/超 attempts）→ 父 BuildJob 记 ChildFailed → 不删，写 Blocked 并等 wake 条件
```

**预留协议**：

```rust
pub struct Reservation { pub target: ReserveTarget, pub claimant: PersonId, pub job: JobId,
                         pub qty: u32, pub max_claims: u8, pub expires: Tick }
pub enum ReserveTarget { Item(ItemId), Cell(Cell), Slot { build: BuildId, idx: u8 }, Tool(ItemId), Pile(PileId) }
```

规则（综合 GoblinCamp/rim-rs/草案）：
- `can_reserve(claimant, target, need, max_claims) -> bool` 为纯函数查询（同 claimant 去重、`max_claims` 一致、数量不超堆）[06-rim-rs: `reservation.rs:84-164`]；
- `reserve` 幂等追加；`release_by_job(job)` 对称释放；`expires` 到期由 16 tick 巡检回收（防死锁）；
- `Destination`（站位）与 `Item` 预留分开：工位/床位/门口站位在 job 结束后保留到被新目标替代，避免"刚离开就被抢位"的抖动（rim-rs 的 `Destination` 语义）[06-rim-rs: `reservation.rs:251-266`]；
- 玩家/神力命令可走"忽略他人占用"的只读视图（rim-rs `think_for` 强制命令做法）[06-rim-rs: `sim.rs:3476-3483`]。

**取消与抢占**：
- `cancel_job(job, reason)`：释放全部预留 → 若手上有货，按 07 §3.4 规则"带回/落地并派 `retrieve`" → 若已送达材料留在 `Site` → 父作业收到 `ChildFailed` → 写 `JobCancelled` 事件；
- 抢占（06 §8.2 硬触发）时当前 job 进 `Interrupted`，保留 `work_done`、`carrying`、`reserved`（工具类预留保留，物品类按规则落地/带走），写 `Abandon` 原因；**同一工单 60 tick 内不得被同一人重复抢占**（防抖）[推断]；
- 冷却：参考 DwarfCorp 每 4 真实秒检查抢占 [08-dwarfcorp: `CreatureAI.cs:185-236`]，本作对应 40 tick。

### 3.3 分配与批量匹配

**草案六因子**（skill 30 / travel 20 / danger 15 / hunger 10 / urgency 15 / wait 10）保留，建议扩为八因子并整数化：

```rust
pub fn assign_score(w: &World, p: PersonId, j: JobId) -> u16 {
    // Q0..100 整数，权重和 100
    let skill   = w.skill_match(p, j.kind);                  // 0..100，含学徒系数
    let travel  = (100 - (w.path.est_cost(p, j.site) * 100 / D.max_cost).min(100)) as u16;
    let danger  = 100 - w.danger_of(j.site) as u16;
    let hunger  = (w.roster.hunger[slot(p)] * 100 / 4096) as u16;  // Q12 → 0..100
    let urgency = j.urgency as u16;
    let wait    = (j.waited * 100 / D.wait_full).min(100) as u16;  // wait_full = 400
    let tool    = if w.has_tool(p, j.kind) { 100 } else if j.kind.requires_tool() { 0 } else { 60 };
    let role    = w.role_fit(p, j.kind);                     // 职业/专长匹配 0..100
    (D.w_skill*skill + D.w_travel*travel + D.w_danger*danger + D.w_hunger*hunger
     + D.w_urgency*urgency + D.w_wait*wait + D.w_tool*tool + D.w_role*role) / 100
}
```

**批量匹配（性能关键）**：

1. **候选桶**：工单按 `(kind, settlement, chunk)` 入桶；工人按 `(settlement, role, free)` 入桶；每 16 tick 由聚落错相刷新。
2. **每 tick 每 (priority, kind) 至多 20 个作业**，取空闲工人（同聚落优先）构造 `n×m`（≤20×20）矩阵，权重 `10000 - dist*scale`，工具/技能不符减 `2000`；调用匈牙利算法求最大权匹配 [09-goblin-camp: `Source/Task/JobManager.cpp:376-518`、`KuhnMunkres.cpp:19-147`；转引 ESSENCE 精华 1]。O(n³)=8000 次基本运算/组，20 组/ tick 约 16 万次，在 0.25 ms 级预算内 [推断，需基准验证]。
3. **小规模/紧急**：≤8 个候选时直接贪心取最大（DwarfCorp `GetBestTask` 思路）；紧急工单（火、救人）走硬抢占不经匹配。
4. **可替换 Matcher 接口**：`trait Matcher { fn match(&self, jobs: &[JobId], workers: &[PersonId], w: &World) -> SmallVec<(JobId, PersonId), 20>; }`，先实现 Greedy，再 Hungarian（GoblinCamp 证明"有界局部最优已足够"）。
5. **公平性**：`waited` 每步 +1，接单/取消清零；`wait_full=400` 后 wait 因子饱和为 100（草案已有，保留）；饥饿因子使"越饿越优先找粮"（草案已有）。
6. **平局**：`(score desc, JobId asc, PersonId asc)`；禁止 `HashMap` 迭代顺序（02 §5）。

### 3.4 建造：蓝图、施工阶段与材料运输

**蓝图数据化**（新增 `BlueprintDef`，RON）：

```rust
pub struct BlueprintDef {
    pub id: BuildingKind,
    pub footprint: (u8, u8),             // 多格占地（如 2×2）
    pub rotatable: bool,
    pub stages: Vec<StageDef>,           // 默认四阶段：Foundation/Frame/Envelope/Roof
    pub deps: Vec<BuildingKind>,         // 科技/建筑依赖
    pub tech: Option<TechId>,
    pub work_site: u8,                   // 每阶段需要同时在场的工人数
    pub salvage: [u16; 4],               // 拆除残料千分比（0.3/0.4/0.5/0.6 → 300/400/500/600）
    pub capacity: u16, pub indoor: bool, // 住房容量；是否封闭成房间（供 Porcupine 式温度/室温）
    pub upgrade_to: Option<BuildingKind>,
}
pub struct StageDef { pub name: StageName, pub materials: SmallVec<(ItemKind, u16), 3>, pub min_workers: u8, pub progress_per_worker_tick: u8 }
```

- 保留草案四阶段表（Foundation 石 4；Frame 木 6；Envelope 木 4 石 2；Roof 木 4）与"三条件推进"（材料送达 `Site`、工人到位、依赖完成）；
- 保留"预留替代预付"：`commission` 只加 `reserved`、`amount/loc` 不动；取消只释放额度；已送达材料落地成堆并派 `retrieve`（草案 §5.3–5.4，结构正确，**不改**）；
- 增：**多格蓝图的每个格子**都要预留/占用（防重叠）；`rotatable` 朝向影响门口与通行；**维修**（`Repair` 工单：材料按缺失 hp 折算）与**升级**（`upgrade_to`，沿用施工阶段）；**施工优先级**（住房 > 仓库 > 工坊 > 装饰；可由议案/玩家覆盖）；
- 部件失效（Foundation/Wall/Door/Roof）保留；建议把 `PartState` 挂到建筑格而非整栋，以便 09 的寻路缓存按格失效。

### 3.5 库存、仓储、搬运与旗路网

**现有草案**：`Location` 唯一位置、`transfer` 七步事务、`Receipt{accepted, blocked, wake}`、`reserved` 额度、可信在途 `inbound`、容量表、floor/ceiling 规划——这些是 07 最扎实的部分，**保留**。补齐三块：

**(a) 堆区与仓储过滤（GoblinCamp/DF 证据）**：GoblinCamp 的 `Stockpile` 维护"容器需求 demand"，自动再平衡并动态扩容 [09-goblin-camp: `Source/Mechanism/Stockpile.cpp:456-529,596-645`]。建议：

```rust
pub struct Stockpile { pub id: PileId, pub cells: SmallVec<Cell, 8>, pub accepts: AcceptFilter, pub demand: u16, pub reserved_space: u16 }
pub struct AcceptFilter { pub kinds: SmallVec<ItemKind, 8>, pub min_qty: u16, pub max_qty: u16, pub quality_min: u8 }
```

容器容量表增加"过滤/保留"两列：仓库可按 `ItemKind` 设上限与保留（如"留 40 粮作种子"），`plan` 与 `distribute_food` 都读 `free = held - reserved - earmarked`（08 §2 已有 `disposable = held - reserved` 的思路，扩展为 `earmarked`）[推断]。

**(b) 运输两档方案**：
- **A 任务式搬运（默认，草案现状）**：每次搬运是一个 `HaulJob`，适合单聚落 ≤ ~200 工人、短距（≤ 40 格）。优点是无需新数据结构、与 Job 状态机一致；缺点是长距/多聚落时工单数量 O(搬运次数) 且搬运工空驶多。
- **B 旗-路-搬运工网络（Widelands）**：节点（旗/建筑门口）构成图，边（道路）有拥堵代价；每节点挂 `ware`/`worker` 两套经济；修路立即合并经济，拆路登记 `split_checks_` 并在 200 ms 后的 `balance` 用 A*/Dijkstra 懒判定分裂；`balance` 五阶段由逻辑命令驱动，无独立线程；`Request/Supply/Transfer` 三件套；优先级 `weighting(priority) × max(1, wait) × max(1, 30000 - cost)`，被逐出的工人记 18 s 黑名单 [13-widelands: `economy.h:57-110`、`economy.cc:127-220,723-736,1370-1390`、`request.cc:282-350`、`flag.cc:282-320,443-479`、`routeastar.h:102-169`；转引 ESSENCE 04/06]。
- **切换判据 [建议]**：当聚落 `workforce > 200` 或跨聚落常规运输路线 ≥ 3 条时，启用"简化旗网"：只对**仓库—工地/工坊**之间的主干路建旗（不逐格建旗），`balance` 每 40 tick 跑一次；否则保持 A 档。两档共用同一 `Transfer` 事务与守恒账本，因此可渐进迁移。
- **搬运工容量/速度**：沿用草案人手 255 单货种、陆车 1024、船 3 级；负重影响移动速度（草案 §3.4 带走减速 0.5×，保留）。

**(c) 可信在途与补货**：草案 §2.2 与 08 §2 的 `trusted_inbound` 四条过滤（承运者存活、未取消、已接受、终点匹配）保留并抽为公共函数，避免 07/08 各写一份。

### 3.6 工具、装备与生产配方

**工具**：草案 `Tool{id, kind, durability, max, owner}` 保留。增：
- 磨损率表 `wear_per_use: [u8; ToolKind]`（斧/镐/锤/锯/网/矛/车）；耐久归零 `broken`，可 `Repair`（耗木/矿）或替换；
- 装备槽 `EquipSlot::{Weapon, Armor, Tool, Accessory}`，供 08 战斗与 06 护甲/保暖使用；
- 工具预留走 `ReserveTarget::Tool(ItemId)`，领用 `transfer(site→person)` 同时 `owner = Some(p)`（草案已有），归还反向并清 `owner`。

**配方（RecipeDef）**：综合 Mindustry 的 `Consume` 组合消耗与两级效率取最小 [12-mindustry: `BuildingComp.java:1950-2011`、`Consume.java:8-62`；转引 SUMMARY 精华]，Porcupine 的 `Workshop` 输入/输出槽 [10-porcupine: `Workshop.cs:177-288`]，Widelands 的生产程序 DSL（`consume/produce/callworker/return` 指令，由 C++ Action 执行，热点不进 VM）[13-widelands: `production_program.cc:1231-1410`；转引 SUMMARY 精华 4]：

```rust
pub struct RecipeDef {
    pub id: RecipeId,
    pub facility: BuildingKind, pub tech: Option<TechId>,
    pub inputs: SmallVec<Consume, 3>,       // 每种原料：kind, qty, optional(是否可替代)
    pub outputs: SmallVec<(ItemKind, u16), 2>,
    pub byproducts: SmallVec<(ItemKind, u16, u16), 2>, // (kind, qty, permille 概率)
    pub work_ticks: u32, pub skill: Option<(SkillId, u8)>,
    pub spoil_ticks: Option<u32>,           // 食物/原料腐败
    pub quality_from_skill: bool,
}
pub struct Consume { pub kind: ItemKind, pub qty: u16, pub optional: bool }
// 效率 = min over 必需原料 (可用量/需求量)；一次 tick 推进 work_ticks * efficiency * tool_bonus * tech_mult / 1000
```

生产链示例（首批 8 条）[建议]：`gather→food`、`hunt→meat/hide`、`fish→food`、`farm→grain`、`mill: grain→flour`、`bake: flour+fuel→bread`、`saw: log→plank`（省木 20%）、`smelt: ore+fuel→ingot`、`craft: ingot+wood→tools/weapons`。每条配方必须登记到 `recipes.ron` 并由 `wb_data::validate()` 检查 `facility`/`tech`/`kind` 存在；食物腐败按 `spoil_ticks` 在 40 tick 经济周期结算，损耗记 `lost.spoiled`（守恒账本新增栏）。

### 3.7 工作队列与调度预算

| 工作 | 周期 | 相位 | 预算（1024²/2000 具名） | 手段 |
|---|---:|---|---:|---|
| 硬抢占/移动/交付 | 1 | 无 | 含阶段 5/6 | 单一写入点、零分配 |
| 工单匹配（匈牙利/贪心） | 1 | `tick % 1` | ≤0.10 ms | 候选桶 + ≤20×20 组 + 每组预算 |
| 工单生成（补货/建造/维修） | 16 | `settlement_id % 16` | ≤0.05 ms/聚落 | 只读派生库存 + 可信在途 |
| 预留超时巡检 | 16 | `tick % 16` | ≤0.02 ms | 环形队列，不扫全表 |
| 经济周期（补货规划/价格/分配） | 40 | `tick % 40 == 0` | ≤0.15 ms | 08 §2 的 `plan_restock/distribute_food` |
| 仓储再平衡/堆区整理 | 40 | `tick % 40 == 0` | ≤0.03 ms | 仅变动堆区（脏标记） |
| 旗网 `balance`（若启用） | 40 | `tick % 40 == 20` | ≤0.10 ms | 合并即时、分裂延迟、五阶段 |
| 季归并/统计 | 100 | `tick % 100 == 0` | ≤0.05 ms | 按人聚合 |

**降级**：先停用非紧急的 `plan_restock` 新单 → 提高匹配间隔 1→2 tick → 关闭旗网 `balance`（退化为任务式搬运）→ 降 LOD。必须写 `PerfDegrade` 事件。

### 3.8 性能与数据结构

- **SoA**：`jobs` 用 `Vec<Job>` + `free` 列表（`JobId` 含 generation），热字段（phase/worker/site/priority/waited/work_done）放平行数组；`reservations` 用 `BTreeMap<(ReserveTargetKey), SmallVec<Reservation,2>>` 或分桶哈希（按 target 类型分 5 张表）。
- **索引**：`open_jobs_by_kind: [Vec<JobId>; K]`、`open_jobs_by_settlement`、`workers_free_by_settlement_role`；每次状态迁移维护，禁止每 tick 全表过滤（rim-rs 的 `try_issue_job` 每次全量过滤是其反例，SUMMARY 避坑 1）。
- **路径**：用 09 的分层/流场估计距离；`assign_score` 的 `travel` 用缓存或流场估计而非逐候选 A*（rim-rs `can_reach` 逐候选 A* 是其热点，SUMMARY 避坑 1）。
- **`ops` 去重**：改为 `ops: BTreeMap<u64, Receipt>` + `ops_floor: u64`（已归档下限）；只保留 `[min_inflight_op - slack, next_op)` 窗口，窗口外只保留回执哈希；`ops` 入档独立段（C-23）。**窗口外重复提交视为非法并 `debug_assert`**，避免"淘汰最旧"后语义漂移。
- **内存预算**（[推断]）：10 万工单 × ~96 B ≈ 10 MB；预留 4 条/单 × 32 B ≈ 13 MB；`Receipt` 窗口 8k 条 ≈ 0.5 MB；均在 512 MiB 总预算内。

### 3.9 每 tick 更新顺序与预算（07）

```text
阶段 5 adjudicate：工单竞争/预留冲突裁决（稳定排序）；玩家/议案命令优先级
阶段 6 commit    ：PickUp/HandOver 的 transfer 原子提交；搬运移动；施工 work_done += 1；完成验收
阶段 7 cycles    ：16 tick 工单生成/预留巡检；40 tick 补货规划/价格/分配/仓储再平衡/旗网 balance
阶段 8 events    ：写 JobPosted/JobDone/JobFailed/BuildStageDone/TransferReceipt 摘要
```

预算见 §3.7；07 自身在默认档合计 ≤0.45 ms/tick（[推断]，需在原型基准中校准）。

### 3.10 与气候/地形/网格物理的耦合接口（07）

| 来源 | 接口 | 07 用法 |
|---|---|---|
| 03/09 地形/寻路 | `passable(cell, layer)`、`path.cost`、`column(cell)` | 搬运/施工可达性；蓝图合法性（坡度/水面/净空）；道路拥堵代价 |
| 04 气候/季节 | `season`、`weather`、`river_flow/flow_dir` | 农时（播种/收获窗口）、渔场、航行速度与风险、施工效率（雨/冬减速） |
| 04 火/灾害 | `Cue::Fire`、`Flood` | 工单打断、携货避险、建筑部件损伤与维修 |
| 04/03 资源再生 | `resource_at(cell)`、再生速率 | 采集工单的产量与枯竭；`retrieve` 落货点 |
| 10/元素物理（可选） | 房间/温度（Porcupine 房间泛洪 + 内能/质量） | 室内施工舒适度、仓库腐败（温度高 → 食物腐败加速）[推断] |
| 06 个体 | `hunger/energy/health`、`skill`、`carrying`、`Where` | 派工评分、工伤、照护工单、死亡落货 |
| 08 聚落/市场/科技 | `stock_policy`、`derived.tech`、`TechLocked` | 补货目标、配方/工具解锁、价格与工资 |

---

## 4. 文明、经济与政权（08 章）

### 4.1 与基线草案的差异与修订建议总表

| 编号 | 草案现状 | 缺口/风险 | 修订建议 | 优先级 |
|---|---|---|---|---|
| D-08-01 | §2 经济 = 补货 + 分口粮 + 救济；无价格/市场/货币/工资/税收/国库 | GAP-07、C-12：面板要"税率/国库/年收支"而模型没有 | 拆成 §2A 库存与补货（保留）→ §2B 市场与价格 → §2C 财政与税收；按 T0→T3 分层实现 | P0 |
| D-08-02 | §4 文化四路径 + 众数；无宗教实体、无语言、命名缺失 | GAP-06：文化/宗教/语言过薄 | 增 `CultureTrait` 向量（双缓冲）、`Faith` 实体（Folk/Organized/Cult/Heresy）、`Language` 生成器、语义命名管线 | P0 |
| D-08-03 | 政权 = 聚落 `civil` + 六条件 + 忠诚/密谋/继承 | 无王朝/合法性/等级/附庸/朝贡/联邦/摄政/继承法 | 增 `Dynasty`、`RealmRank`、`Government`、`Vassalage`、`Stability`、继承法与继承危机 | P0 |
| D-08-04 | §10 疆域 = 181 桶 Dijkstra + `Chunk.owner` + `Field.settlement_owner` | 每格 +5 B 超预算（C-01）；两层语义与 11 图层不一致（C-04）；无多政体并存/边疆/文化影响 | 保留硬归属；新增**稀疏 prominence 向量**（仅多政体/边疆格）；Voronoi 仅作快速初值/备选 | P0 |
| D-08-05 | 选址评分只在 06 §9（火种）；08 无"政权拓荒/殖民/建城" | 国家不会自然扩张、不会建新城 | 增 §1A 聚落选址与扩张：`colony_score` + 拓荒队/家庭迁出 + 门槛 + 间距 | P1 |
| D-08-06 | 人口只由名册派生；无出生/死亡/迁入/迁出统计与年龄结构 | L2/L3 聚合与政策（征兵、税基）无数据 | 增 `Demography`（出生/死亡/迁入/迁出/年龄组/拥挤度）；与 06 双向同步 | P1 |
| D-08-07 | 只有 40 tick 经济周期 | 缺多尺度节奏与离屏自适应跨度；长跑后期卡顿 | 增"40/100/120/400/4000"周期表 + 远区自适应跨度（Worlds）+ 时间片预算 + 交错 | P0 |
| D-08-08 | `Fact` 列表 + `Event`；无编年史分层/裁剪/亡国归档/因果链 | 历史数据无界增长；无"世界史"可读输出 | 增 `Chronicle`（Permanent/Important/Minor 分层 + 时间桶抽样 + 软上限）；`parent_event_id` 因果链；Story Sifting 预留 | P1 |
| D-08-09 | 外交只有 opinions + 5 类条约；无附庸/朝贡/联姻/贸易协定/宣战理由 | 外交博弈浅 | 增 `RelationKind`、`TreatyKind::{Alliance, NAP, Trade, Vassal, Tributary, RoyalMarriage, Peace, Truce}`、`CasusBelli`；宣战前检查证据 | P1 |
| D-08-10 | 战争：接触战每轮每方至多 2 人受伤（15–30） | 无战争目标/战争分数/围城/占领/赔款/厌战；动员即离岗 | 增 `WarGoal`、`WarScore`、围城/占领、战利品/赔款、厌战、和谈条款（逐鹿战争网关与分数规则） | P1 |
| D-08-11 | 科技 DAG 只有 `tech.ron` 学习/解锁 | 无时代推进、无发现/知识分层、无技术扩散（贸易/征服） | 保留 DAG；增 `Era`、知识（整数 0..上限）+ 发现（事件解锁）、贸易/征服扩散 | P2 |
| D-08-12 | 议案池有迟滞/宽限/证据 | 无党派/朝议/政策/官职/阶层诉求 | 增可选 `Faction/Party`（影响力）+ `Policy`（数据表）+ 官职任免；与稳定度联动 | P2 |
| D-08-13 | 面板/图层 6 套 | 缺价格/税率/国库/稳定度/信仰/王朝树/编年史 | 面板扩 4 组；图层增"市场/信仰/稳定度"（只读派生） | P2 |

### 4.2 聚落选址、扩张与层级

**草案已有**：06 §9.1 `site_score`（食物 40 / 安全 25 / 海运 15 / 木 10 − 取水 5 − 风险 30，季节修正）；08 建国六条件。**缺口**：08 没有"已有政权如何建新聚落/拓荒/殖民"，也没有聚落等级与职能分工。

**统一扩张范式（FMG/Worlds 证据）**：
- FMG 用同一个 `FlatQueue` 最小堆 + 每格边际成本 + 总预算，驱动文化/国家/省份/宗教/市场的区域生长：文化 `(biomeCost + biomeChange(20) + heightCost + riverCost + typeCost)/expansionism`；国家 `10 + max(cultureCost + populationCost + biomeCost + heightCost + riverCost + typeCost, 0)/expansionism`（异文化 +100、无人口 5000、海 1000、山 2200），预算 `cells/2 × sqrt(10000/points) × growthRate` [25-fantasy-map-generator: `src/model/society/cultures-generator.ts:1870-1947`、`src/model/political/states-generator.ts:456-522,424-441`、`src/utils/flat-queue.ts:1-69`；转引 ESSENCE 精华 3 与 REPORT §4.2]。
- Worlds 0.3.4 起把政体扩张从"影响力扩张"改为"核心区域 + 迁徙"：先占核心区，再靠人口迁出建立新聚落/份额 [03-worlds: `TerrainCell.cs:638-682`、`changelog.md:14-18`；转引 ESSENCE 精华 16]。

**本稿建议**：08 的"扩张"采用**两段式**（与 06 迁居衔接）：
1. **声索/核心区**：每 400 tick（年）用 FMG 式边际成本波前为每个聚落计算"可扩张腹地"（只到有水源、食物、可达、非他国核心的格），得到候选新镇址 `colony_sites`（按分数降序，间距 ≥ 24 格）。
2. **实际建镇**：满足门槛（母城人口 ≥ 96、存粮 ≥ 1 年余粮、科技 ≥ 2、住房容量富余、至少 3 户愿意迁出）→ 由 06 §5 的 `depart/arrive` 真实搬人、搬粮、建镇；新镇 `civil` 继承母城政权，文化/信仰/语言按 08 §4 继承（低一级或同源）。**禁止"凭空刷出新城"**（铁律 2）。

**选址评分（08 版 `colony_score`）**：

```text
colony_score(c, realm) = 40*food_hinterland(c) + 25*safety(c) + 15*port_or_river(c) + 10*wood(c)
                       - 5*water_trip(c) - 30*risk(c)            // 06 §9.1 的同一评分
                       + 20*resource_diversity(c) + 15*(1 - dist_to_capital/max_dist)
                       - 25*overlap_with_existing_settlements(c) // 与最近聚落 < 24 格重罚
                       + 10*same_culture_bonus(c) - 10*hostile_border(c)
```

**聚落层级**：`Hamlet`（< 60 人）→ `Village`（60–300）→ `Town`（300–1500）→ `City`（> 1500），由人口与设施派生，只影响面板称谓、可建建筑与官职数量，**不改变成员列表**（铁律 2）[推断]。

### 4.3 领土与边界：硬归属 + 稀疏 prominence 的混合

**草案现状**：多源 Dijkstra（181 个整数距离桶，起始距离 `180 - 10×radius`，普通步 10–19，斜步 1.4×，同距较小 `SettlementId` 优先）；`Chunk.owner: u32`（`RealmId`，实际控制）；`Field.settlement_owner`（`SettlementId`，行政边界）；局部重算 + `TerritoryStats` [08 §10；前作 `simulation.md`]。**问题**：C-01（每格再 +5 B 超 16 B 预算）、C-04（两层语义与 11 图层不一致）、以及"被征服地仍有旧国忠臣/文化/语言"无法表达。

**三个候选方案对照**：

| 方案 | 代表 | 机制 | 优点 | 代价 | 适用 |
|---|---|---|---|---|---|
| A 硬归属 + Dijkstra | 草案/前作 | 每格一个 owner | 简单、便宜、可增量重算 | 无多政体并存、无边疆渐变 | 默认玩法层（保留） |
| B Voronoi / 多边形 | FMG | 两级 Voronoi，按中心/首都分配多边形 | 生成快、边界自然 | 不随人口/地形动态变化；不规则网格与 2D 方格地图不直接兼容 | 仅作初始边界/地图工具 [推断] |
| C 归一化 prominence 向量 | Worlds `PolityProminence` | 每格每政体 `Value∈[0,1]`，Σ≤1，余量为未组织；delta 累加后统一归一化；领土=最高 prominence；语言/文化按 prominence 混合 | 支持多层统治、边疆、同化、迁徙份额 | 每格多值、内存与更新成本高；Worlds 自承偏移归一"not a proper solution"（`CellGroup.cs:2936-2956`） | 仅用于**多政体/边疆/被占领格** |

**推荐（混合）**[建议]：
- 全局每格仍只存 `Chunk.owner: u32`（RealmId，0 无主）——这是**实际控制**，由 Dijkstra 聚合，入 Chunk 预算（C-04 已裁决）；
- `TerritoryField { dist: Vec<u8>, settlement_owner: Vec<u32> }` 是**派生缓存**，按块/稀疏存，不落盘、不占每格预算（00 §2.1 已写 `dist` 不落盘）；
- 新增**稀疏** `ProminenceCell`：仅当一格存在 ≥2 个有意义政体份额（如被占领、边疆、混居、附庸）时分配一条记录：`SmallVec<(RealmId, u16), 4>`（u16 千分比，Σ≤1000）。预计 < 5% 的格需要，平均内存 < 0.1 B/格 [推断]；
- 归一化与更新：只允许"成对/守恒 delta"（征服：胜者 +x，败者 −x；迁徙：源 −p，目标 +p；同化：按 `dt/(dt+C)` 渐变），每 400 tick 或事件触发结算，避免 Worlds 的"统一负偏移"漂移；
- 派生规则：`actual_control = argmax prominence` 且 `≥ 500‰` 才改写 `Chunk.owner`；`language/culture` 按 prominence 加权混合（不是整格替换）；
- 边界长度：国际接边每条只计一次（草案已有）；`TerritoryStats` 保留并增加 `prominence_cells`、`border_len`。

### 4.4 国家、王朝、领袖、继承、外交、战争、联盟与附庸

**保留草案**：建国六条件（交流/共同工程/余粮/支持者 ≥12/治理能力/时运抽签 1/4 + 存在 ≥400 tick）、独立营地可永久无国、忠诚因素表、密谋（有证据的长期不满）、继承键 `(是否亲属, 支持数, PersonId)`、外交 `opinion_log` + `OpinionDelta`、宣战四过滤、停战 2000 tick/双方战士 <3 → `Truce` 520、吞并、四种 `SurvivorFate`、灭亡归档。这些结构正确，**保留**并做以下增补：

**(a) 王朝与合法性**（逐鹿证据）[33-zhulu-rebuild: `Scripts/Domain/OrthodoxMandateManager.cs:116-346,379-473`、`NoHeirResolver.cs:61-167`、`KingdomCivilizationService.cs:38-177`；转引 ESSENCE 精华 5/7/11/12]：

```rust
pub struct Dynasty {
    pub id: DynastyId, pub name: StringId, pub founder: PersonId, pub founded: Tick,
    pub members: BTreeSet<PersonId>, pub prestige: i16, pub legitimacy: i16, // -100..100
    pub realm: RealmId, pub ended: Option<Tick>,
}
pub struct Realm {
    /* 草案字段：id, name, color, capital, leader, settlements... */
    pub dynasty: Option<DynastyId>,
    pub rank: RealmRank,               // Band, Chiefdom, Kingdom, Empire, League
    pub government: Government,        // Monarchy, Elective, Council, Theocracy, Tribal
    pub stability: i16,                // 0..100，目标值 + 惯性 0.8/0.2 + 软饱和
    pub treasury: i64, pub tax_rate: u16, // 千分比
    pub state_faith: Option<FaithId>, pub state_culture: CultureId, pub language: LanguageId,
    pub succession: InheritanceRule,
    pub overloard: Option<RealmId>, pub vassals: BTreeSet<RealmId>,
}
```

- **稳定度**（逐鹿做法）：每 40 tick 计算目标值 = 基准 + 财政盈亏 + 战争 + 饥荒 + 继承危机 + 信仰/文化分歧 + 领袖特质；`stability = round(0.8*old + 0.2*target)`；软饱和（偏离 50 越远权重越低）；输出到管道：税收乘 `1 + (stability-50)*0.004`、忠诚加 `(stability-50)*0.4` [33-zhulu: `StabilityManager.cs:68-199`；转引 ESSENCE 精华 12]。低于阈值触发 `Unrest` 议案/叛乱密谋（草案已有叛乱密谋）。
- **继承法**：`Primogeniture`（默认君主制）、`Ultimogeniture`、`Elective`（支持数）、`Matrilineal`、`Equal`（分裂风险）。继承危机：无继承人 → 尝试旁系/养子/权臣 → 仍无则 `SuccessionCrisis`（忠诚下降、分裂密谋概率上升、`Interregnum`）；幼主（<16）→ `Regent`（摄政：母亲/叔父/宰相，按支持数）。逐鹿 `NoHeirResolver` 的"三结局"（过继/权臣/分裂）可作模板 [33-zhulu: `NoHeirResolver.cs:61-167`]。
- **等级**：`rank` 由聚落数、人口、都城等级、科技、声望派生；升级写 `RankUp` 事件（编年史永久条目）。

**(b) 外交**：

```rust
pub enum TreatyKind { Peace, Truce, Alliance, NAP, Trade, RoyalMarriage, Vassal, Tributary, Annexation }
pub struct Treaty { pub id: TreatyId, pub a: RealmId, pub b: RealmId, pub kind: TreatyKind,
                    pub since: Tick, pub until: Option<Tick>, pub terms: TreatyTerms }
pub struct TreatyTerms { pub tribute: Option<(ItemKind, u32, u16)>, /* 每年量、年数 */ pub military_access: bool,
                         pub war_join: bool, pub tariff_permille: u16 }
pub enum CasusBelli { BorderFriction, TradeBroken, TreatyBroken, Insult, ClaimThrone, HolyWar, ProtectVassal, Rebellion }
```

- `RelationKind` 由条约集合派生（War > Alliance > NAP > Trade > Neutral > Hostile），`opinions` 仍是底层数值；
- **附庸/朝贡**：`Vassal` 条约 → 附庸国每年缴贡（走 07 `transfer` 真实运粮/运钱，**禁止直接改数字**），宗主国提供军事保护（`war_join`）、附庸外交受限、附庸忠诚/独立倾向随时间变化；`Independence` 议案可脱离（草案已有独立事件，需挂到附庸逻辑）；
- **联姻**：06 的 `RoyalMarriage` 事件 → 外交 `+opinion` 与 `ClaimThrone` 宣称（继承战争理由）；
- **联盟/联邦**：`Alliance`（一方被攻击另一方自动参战，草案已有）；`League`（城邦联盟：共享贸易与防御，无单一君主，由议案池协调）；
- 外交变动必须带证据（`OpinionDelta.cause` 已有，扩展 `CasusBelli`）；宣战硬过滤保留四条并追加"必须至少有一条 `CasusBelli` 证据或为吞并/附庸保护"（防止随机开战）[建议]。

**(c) 战争**：保留 `mobilize`（每聚落 16–50 岁健康 >50 抽 60%、至少 3 人）、补给（`SupplyState`，断粮减员走 `roster::kill`）、接触战（每轮每方至多 2 人、15–30 伤害、`world.kill` 唯一入口）、撤退/占领/迁都/分裂。增补：
- **战争目标 `WarGoal`**：`TakeSettlement`、`Raze`、`Vassalize`、`Tribute`、`ClaimThrone`、`DefendAlly`、`Independence`；开战时记录目标与基线（城市/兵力/粮），供战争分数计算；
- **战争分数**（逐鹿 `WarScoreRules`：胜仗 +15/大胜 +20、败 −1 之类 [33-zhulu: `WarScoreRules.cs:11-71`；转引 ESSENCE 精华 13]）：`score = Σ battle_points + occupied_settlement_value + blockade/tribute - own_losses`；和谈门槛：分数 ≥ 70 可强加条件、对方 ≥ 60 愿和、双方都低 → 白和；`Treaty` 结算后打 `WAR_SETTLED` 标记防二次赔款（逐鹿教训）。
- **围城/占领**：军队抵达聚落格 → `SiegeState{ticks, supply_cut, breach}`；守军清空或粮食耗尽 → 占领（草案 `on_city_fallen` 已有，接入围城结果）；占领期间 `ProminenceCell` 渐变（§4.3）。
- **厌战与创伤**：长期战争降低聚落忠诚/稳定；参战老兵获得 `Veteran` 特质与创伤 `Thought`（06）；伤亡写入个人史与编年史。
- **战利品/赔款**：走 07 `transfer` 与 `Consumed`/`treasury`，分期赔款 ≤ 10 年（逐鹿做法）[33-zhulu: `ZhuluWarService.cs:380-560`]。

### 4.5 文化、宗教、语言与命名

**草案现状**：每人携带 `culture/faith/skills`；聚落文化 = 成员众数；四条扩散路径（随成员/共同活动/贸易/传授）与随机流键；非常薄（GAP-06）。

**(a) 文化**：改为"向量 + 双缓冲"（Worlds）[03-worlds: `CellCulture.cs:273-404`、`CellCulturalPreference.cs:78-130`、`CellCulturalActivity.cs:86-135`、`CellCulturalKnowledge.cs:139-200`；转引 ESSENCE 精华 5]：

```rust
pub struct Culture {
    pub id: CultureId, pub name: StringId, pub parent: Option<CultureId>,
    pub prefs: [i16; 8],        // 偏好（集体/个人、尚武/崇文、开放/排外…）Q8
    pub activities: [u16; 6],   // 采集/农耕/畜牧/渔猎/手工业/贸易 占比
    pub knowledge: [u16; 8],    // 0..1000 整数上限，随发现提升
    pub discoveries: BitSet,    // 已解锁发现
    pub language: LanguageId, pub faith_bias: [i16; 4], pub color: u32, pub emblem: u32,
}
// 时间效应：trait.Update(dt): _new = lerp(Value, target, dt/(dt+C)); commit 时 clamp；C 按属性类型（Worlds 中偏好/活动约 10,000 年，农业知识约 40,000 年——本作按 1 年=400 tick 缩放并允许数据表调参）
```

- 聚合层级简化为 Person → Settlement → Realm（Worlds 四层中保留核心格 Lerp 与影响力加权思想，去掉 FactionCulture 以省成本）[推断]；
- 扩散：保留草案四路径；追加"征服同化"（占领后按 prominence 与时间渐变）、"宗教传播"（传教士/圣地）、"语言替换"（最高 prominence 政体语言整格/整镇扩散，借鉴 Worlds `CellCulture.cs:493-509`）；
- **禁止直接改 `_newValue` 的不守恒合并**（Worlds 的 TODO 教训）：文化合并必须带人口权重加权平均。

**(b) 宗教**（FMG 证据）[25-fantasy-map-generator: `src/model/society/religions-generator.ts:634-655,952-1014,1486-1523`；转引 REPORT §5.1]：

```rust
pub enum FaithType { Folk, Organized, Cult, Heresy }
pub struct Faith {
    pub id: FaithId, pub name: StringId, pub type_: FaithType, pub origin: Option<FaithId>,
    pub culture: CultureId, pub deity: StringId, pub forms: SmallVec<Form, 3>, // 一神/多神/泛灵/祖先
    pub tenets: SmallVec<TenetId, 4>, pub holy_sites: SmallVec<Cell, 4>,
    pub scope: FaithScope,             // Local / Culture / State / Global
    pub fervor: u16, pub founded: Tick, pub parent_faith: Option<FaithId>,
}
```

- 生成流程（FMG 简化）：每个文化或血统组一个 `Folk` 宗教 → 按阈值生成 `Organized`（10–40% 划为 `Cult`）→ 指定神名/形态/扩张范围/扩张力 → 按文化/国家扩张 → 异端（`Heresy`，从母教分裂，带冲突）→ 中心脱离领地则迁移或消亡；
- 宗教影响：忠诚/稳定（国教一致 +、异教 −）、宣战理由 `HolyWar`、节庆（06 `social` +2.0）、圣地朝圣（06 LifeEvent）、祭祀消耗（07 实物/08 财政）；
- 玩家/事件可触发"宗教改革/分裂"，写编年史永久条目。

**(c) 语言与命名**（Worlds + FMG + 逐鹿证据）：
- **语言生成**：Worlds 用"音节集 + 语法位标志 + 词素表 + 派生词概率"生成 `Language`，再按模板翻译地名/人名 [03-worlds: `PolityCulture.cs:42-84`、`Language.cs:265-340`；转引 ESSENCE 精华 14]。本作取轻量版：`Language { syllable_sets: [Vec<String>; 4], grammar_bits: u16, morphemes: BTreeMap<MeaningTag, WordId>, parent, divergence_tick }`；每政权一个语言，随分裂/迁徙产生方言（`divergence_tick` + 轻量音变规则：r→l、元音偏移等）[推断，Worlds 本身无演化算法]。
- **语义命名两步法**（FMG）：`Meaning { pattern, tokens, origin, salt }` × `NameBase`（词库/音变规则）→ `Meanings.Composition` 纯函数渲染；随机流由 `base|pattern|tokens|salt` 播种，保证同名稳定；人名/水名/族名用 `Corpora` 一阶马尔可夫链 + 3-gram 陌生度重抽；跨文化改名用编辑代价找最像本土词的重拼 [25-fantasy-map-generator: `src/model/society/names/meanings.ts:163-196`、`toponyms-generator.ts:289-362`、`corpora.ts:43-72,108-166`；转引 ESSENCE 精华 4]。
- **本作落点**：首批 2 个 `NameBase`（中文风格 + 拉丁/通用风格）即可；地名按"地形/资源/历史事件"标签选 `Meaning`（如"河口镇""铁山""渡口"），人名用姓氏表 + 字辈/音节；**命名随机流独立**（不扰动模拟）；改名级联（政权改名→城市/头衔显示更新）用"权威名 + 显示层铭牌"（逐鹿教训：不要把爵位后缀写进存档名）[33-zhulu: `ZhuluChineseNamePatches.cs:13-123`、`ZhuluChineseNameService.cs:143-160`；转引 ESSENCE 精华 14]。
- **语言/文化/宗教对 06 的接口**：`Persona.culture/faith/language`；婚配偏好、移民意愿、忠诚、LifeEvent 考虑项都读它们。

### 4.6 人口统计与迁徙

- **人口统计**（新增 `Demography`，每 40 tick 由 `recompute` 更新）：

```rust
pub struct Demography {
    pub pop: u32, pub households: u32, pub births: u32, pub deaths: u32,
    pub immigrants: u32, pub emigrants: u32, pub age_cohorts: [u32; 5], // 幼/童/少/壮/老
    pub workforce: u32, pub dependents: u32, pub crowding_permille: u16,
    pub food_surplus_days: i32, pub growth_rate_permille: i16,
}
```

- **闭式人口**（Worlds）用于 L2/L3 与远区：`capacity(cell, culture) = (forage + farm + fish) × survFactor × accessFactor`；`popStep(P, Popt, dt)` 几何收敛/指数衰减（`r=0.075, G=7300 天`）[03-worlds: `TerrainCell.cs:390-451`、`CellGroup.cs:2393-2476`；转引 ESSENCE 精华 3]；本作只用于 L3 抽象乡民与开局 500 年历史预演（§4.7 预模拟），具名个体一律走 06。
- **迁徙三合一**（Worlds）：迁徙 = 人口份额 + 文化切片 + prominence 份额；推力/拉力 `targetValue = (srcOcc - tgtOcc) × coreFactor × optimality × altFactor`；到达时间 `ceil(0.01*365*Cell.Width/(TravelWidthFactor*travelFactor))` [03-worlds: `TerrainCell.cs:632-698`、`CellGroup.cs:1329-1340,1390-1405,1543-1565`；转引 ESSENCE 精华 9]。本作：陆路用 09 的多步成本路径（Worlds 只有单步邻格是其局限），到达时由 06 家庭迁居落地为具名个体；海上用 07 船只。
- **迁徙类型**：`Colony`（政权拓荒）、`Chain`（亲属链式）、`Refugee`（战争/饥荒/灾害）、`Nomad`（游牧文化随季节/草场）、`Exodus`（亡国遗民，接 08 §9 `SurvivorFate`）；每种都写 `Migrate` 事件与编年史（重要级）。
- **Alice POP 两阶段 + 交错**：若压力档人口达 10 万级，采用"只读计算 → buffer → 写回"两阶段与 `(day+offset)%days_in_month` 交错摊日、字段量化（`u8/u16`）[17-project-alice: `src/economy/demographics.hpp:15-59`、`src/economy/demographics.cpp:2113-2137`、`src/gamestate/system_state.cpp:4957-5118,5274-5413`；转引 ESSENCE 精华 5]；默认档不需要 [推断]。

### 4.7 市场、价格、供需、贸易、货币、生产链

这是 08 最大的缺口（GAP-07），建议按 T0→T3 分层，**不要一步做成 Alice 的 6913 行经济**：

| 层 | 内容 | 实现要点 | 何时启用 |
|---|---|---|---|
| T0 | 库存与补货（草案 §2 保留） | floor/target/ceiling、可信在途、分口粮、饥荒、救济 | M9 即有 |
| T1 | 区域市场与价格 | 每聚落一个 `Market`（1:1，Alice 同构）；少量商品（首批 8 种）；供需比 → 小幅价格调整 + 置信度 + 中位参考价 | 有剩余产品与跨聚落贸易时 |
| T2 | 贸易路线与商队 | 路线成本（地形/距离/风险/关税）、容量、价格差驱动、商队/船真实运输（07） | 两聚落有稳定价差时 |
| T3 | 货币、工资、税收、国库 | `Coin` 作为商品之一；工资（粮/钱）；税（人头/土地/贸易/关税）；国库支出（军费/工程/救济/祭祀）；稳定度 | 政权建立后 |

**(a) 价格反馈公式（Alice 简化）**[17-project-alice: `src/economy/price.hpp:13-51`、`src/economy/economy.cpp:5776-5787`；转引 ESSENCE 精华 4]：

```text
p_sell = min(demand/supply, 1);  p_buy = min(supply/demand, 1);  x = p_sell - p_buy
delta  = (1 + (0.5 + x/6)*x) * x
price  = clamp(price * delta * speed_multiplier, 1e-12, 1e12)     // 商品 speed=0.02、smoothing=0.0075
confidence = clamp(confidence * min(r, 1/r) + 1/365, 1e-4, 1)
```

- 每 40 tick 对每个 `Market × Good` 更新一次；`supply = 期初库存 + 本周期产出 + 可信在途`；`demand = 本周期消费 + 预留 + 外销订单`；用 Q16 定点（避免 `f32` 进裁决）；
- 参考价 `ema_price = 0.8*old + 0.2*price`（与 Veloren 的 0.8 阻尼同构）；`confidence` 低时价格波动放大；
- **预模拟**：开局用 730 天（≈ 8 个经济周期？按本作 400 tick/年，730 天≈2 年→ 800 tick）或 500 年站点历史（Veloren 2000 步）离线预演一次，把初始价格/工资带到稳态 [17-alice: `economy.cpp:1051-1070`、`defines.hpp:773`；16-veloren: `world/src/sim2.rs:4`、`site/economy/context.rs:37-38`]。

**(b) Lange-Lerner 站点经济（Veloren，用于开局历史/离屏聚合）**[16-veloren: `world/src/site/economy/mod.rs:899-909,922-954,980-999,1125-1141`；转引 ESSENCE 精华 10]：

```text
surplus[g] = supply[g] - demand[g]
value[g]   = ema(value[g], 2^(1 - surplus[g]/demand[g]), 0.8)
job_share[l] = ema(job_share[l], norm(value[out(l)] * productivity[l]), 0.8)
productivity[l] = min_g(stocks[g]/demand[g])
每年出生 0.05、死亡 0.005，仅食物有余时增长；24 种商品用定长数组 GoodMap（无哈希无堆分配）
```

Veloren 的教训：在线路径不 tick、所有城市同价（FIXME）→ 本作若要在线的价格随玩家交易变化，必须把 `tick(dt)` 接到事件/周期上（§4.7a），不能照抄"冻结经济"。

**(c) FMG 一日冻结经济（备选）**：确定性、无随机、按轮转结算订单、按市场腹地梯度定价、订单簿 [25-fantasy-map-generator: `src/model/economy/markets-generator.ts`、`docs/domain/economy.md`；转引 ESSENCE 精华 12]。适合"世界生成期的历史价格"或"无商人微观模拟"的轻量档。

**(d) Widelands Request/Supply/Transfer（物流侧）**：见 §3.5(b)；经济层只声明"需求"（如工地要 6 木、市场要 40 粮），由搬运网络匹配供给；优先级公式见 §3.5。

**(e) 贸易路线与货币**：

```rust
pub struct TradeRoute { pub id: RouteId, pub a: SettlementId, pub b: SettlementId,
    pub path: SmallVec<Cell, 16>, pub cost: u32, pub risk: u16, pub capacity: u32,
    pub goods: SmallVec<(ItemKind, i16), 8>, // 正=从a到b，负=反向
    pub tariff_permille: u16, pub active: bool, pub last_run: Tick }
```

- 路线由商人/商队（07 载具）实际走，货物 `transfer` 守恒；价格差 `price_b - price_a > cost + tariff` 才发货（利润阈值）；每周期最多 1 支商队/路线（可调）；
- 贸易同时传播：技术（草案已有）、文化/信仰（草案已有）、疾病（草案已有）、消息（06 `Report`）；
- **货币**：`Coin` 是 `ItemKind` 之一，可被携带/储存/运输/征税；铸币：政权可用 `Mint` 议案将金属转为 Coin（消耗 ingot，收铸币税）[推断]；无金属时可用"粮本位"（粮即一般等价物，草案当前实际如此）；价格以 Coin 计，但允许以物易物（`barter_ratio`）；
- **工资**：雇工（学徒/工匠/士兵/官员）按周期从雇主/国库领工资（粮或钱），欠薪产生 `Thought` 与离职（DwarfCorp 欠薪→罢工→4 小时离职 [08-dwarfcorp: `DwarfAI.cs:458-528`、`WorldManager-Employees.cs:97-120`；转引 SUMMARY 精华 4]）；
- **税收**：`TaxLedger`（草案 §9 已提及 `TaxLedger`）：人头税（按成年成员）、土地/产出税（按聚落产出）、贸易税（按路线流量）、关税（按过境货值）；税率由政权设定（0–30%），每 400 tick 征收，走 `transfer` 到国库（或直接记账但必须可对账）；税负过高 → 忠诚/稳定下降、迁徙/逃亡增加；
- **国库支出**：军费（`Army.supply`）、公共工程（`commission` 由国库出资）、救济（`Relief` 加忠诚，草案已有）、祭祀/节庆（06 `social`）、官员俸禄；`treasury < 0` 触发 `Debt`/`Bankruptcy`（减稳定、裁军、加税）[推断]。

**(f) 生产链**：`Good` 定长枚举（首批 16 种：Grain/Flour/Bread/Meat/Fish/Hide/Wood/Plank/Stone/Ore/Ingot/Tool/Weapon/Cloth/Coin/Luxury）；`GoodMap<T>([T; N])` 定长数组（Veloren 做法）[16-veloren: `world/src/site/economy/map_types.rs:25-120`]；配方见 §3.6；聚落岗位（`JobRole`）由"缺口 × 价格 × 技能"驱动（GoblinCamp 最低库存自动派单 + Alice 劳动力梯度）[09-goblin-camp: `StockManager.cpp:130-322`；17-alice: `economy_production.cpp:2059+`]。

### 4.8 历史事件日志与"编年史"

**证据**：Neighborly 的 `GlobalEventHistory` + `PersonalEventHistory` + `roles` 绑定 + 可读 `__str__`，但无因果链、无 Story Sifting [27-neighborly: `life_event.py:320-331,351-473`、`data_analysis.py:128-170`；转引 ESSENCE 精华 12/16]。FMG `pack.events` 五类事件（war/battle/alliance/vassalage/custom）二分插入、按日期排序、支持 byType/byState/byParent/ongoing [25-fmg: `src/model/story/events.ts:248-427`；转引 ESSENCE 精华 14]。逐鹿 `ChronicleManager` 分层裁剪：永久类型（开国/换君/改朝/受命/天命崩绝/王国覆灭/世界级）与重要类型（宣战/和约/附庸/政策/爵位）全留；仅对小事件（任官/朝议）按年龄分桶抽样（>100 年：≤250 年用 5 年桶、更老用 20 年桶，各留最晚一条），软上限 600 再从最旧小事件删；亡国保留最后史册 [33-zhulu: `ChronicleManager.cs:75-129,159-214,223-272`；转引 ESSENCE 精华 11]。Worlds 的反面教训：事件消息 10 秒淡出且不入档 → 历史必须持久化 [03-worlds: `World.cs:2272-2285`；转引 SUMMARY 避坑 3]。

**本稿 `Chronicle` 设计**：

```rust
pub struct ChronicleEntry {
    pub id: ChronicleId, pub tick: Tick, pub year: i32,
    pub kind: ChronKind,          // Founding, RealmFounded, LeaderChanged, DynastyChanged, WarDeclared, PeaceSigned,
                                  // Battle, CityFallen, Vassalized, Independence, TechDiscovered, FaithFounded, Heresy,
                                  // GreatFamine, Plague, Disaster, WonderBuilt, Migration, HeroDeed, Extinction, Custom
    pub tier: ChronTier,          // Permanent / Important / Minor
    pub realm: Option<RealmId>, pub place: Option<Cell>, pub settlement: Option<SettlementId>,
    pub actors: SmallVec<(PersonId, ActorRole), 4>, pub event_id: EventId, pub parent_id: Option<ChronicleId>,
    pub text_key: StringId, pub args: SmallVec<u32, 4>, // 模板化文本：本地化/LLM 叙述都从 key+args 生成
    pub auto: bool,               // 自动生成 vs 玩家/事件书写（FMG 用 auto 决定清理策略）
}
```

- **写入**：只由事件提交阶段（阶段 8）追加，append-only；`events` 表保留全量（按 06 §7.6 分页/降级），`chronicle` 只存"值得读"的条目；
- **裁剪**：每 4000 tick（十年）跑一次 `compact_chronicle`：Permanent/Important 全留；Minor 按逐鹿桶抽样；总条数软上限 600/政权（全局 2000）；超限只删最旧 Minor；亡国把该政权史册移入 `RealmArchive.chronicle`；
- **因果链**：`parent_id` 指向触发事件（例：`GreatFamine` ← `HarvestFailed` ← `Drought`；`CityFallen` ← `Battle` ← `WarDeclared`）；观察器可展开因果树；
- **Story Sifting 预留（不实现，仅留接口）**：`trait StoryPattern { fn matches(&self, c: &Chronicle) -> SmallVec<SiftMatch, 4>; }`；重要性评分 = 稀有度 + 中心度（涉及领袖/都城）+ 后果（波及人数/格数）+ 是否永久；模板/LLM 叙述只读 `text_key + args + event_id`，结果必落档（逐鹿 AI 史官"异步 + 熔断 + 必落档"教训）[33-zhulu: `LlmEmperorService.cs:70-260`、`LlmCommentStore.cs:25-44`]；
- **面板**：编年史时间线（按年/政权/类型筛选）、人物页（个人史 + 里程碑）、因果链跳转、"世界事实 vs 个人所知"双栏（草案已有）。

### 4.9 宏观 LOD 与更新频率

**证据**：Worlds 的自适应更新跨度把"是否值得关注"量化为四乘子：迁徙压力、技能/知识适应度、人口偏离承载量、prominence；`span = clamp(QuarterGenSpan + ceil(SlowConst * randomFactor * circumstancesFactor * populationFactor * prominenceFactor), QuarterGenSpan, MaxUpdateSpan)`（`QuarterGenSpan=1825` 天、`MaxUpdateSpan=GenerationSpan*8000≈58.4M` 天、`randomFactor=1-rand^4`）[03-worlds: `CellGroup.cs:2265-2391,13-18`；转引 ESSENCE 精华 10]。Veloren 错峰跳帧：`(seed+tick)%10` 分十批、累计 10 tick 的 dt、`discrete_chance(dt,p)` 保证 dt 无关；补员 32 tick、清理 30/100 tick [16-veloren: `rtsim/src/rule/npc_ai/mod.rs:93-190`、`architect.rs:27`、`cleanup.rs:5-9`；转引 ESSENCE 精华 3]。SS14 按领域时间片预算（大气 15 TPS、3 ms/帧、游标续跑）[14-ss14: `AtmosphereSystem.Processing.cs:620,682,700`、`CCVars.Atmos.cs:123,129`]。Alice 交错月更 + 两阶段 buffer + 按 30 万 POP 分块 [17-alice: `system_state.cpp:4957-5118,5274-5413`、`demographics.cpp:2113-2137`]。Mindustry 宏观回合 2 分钟结算扇区 [12-mindustry: `Universe.java:151-267`]。逐鹿年度分帧（4 ms 或 8 国双停止 + 5 阶段×3 秒）[33-zhulu: `ZhuluYearDriverPatch.cs:19-102,211-275`]。

**本作三层宏观 LOD**：

| 档 | 对象 | 更新方式 | 频率 | 参考 |
|---|---|---|---|---|
| M0 在场/活跃 | 玩家附近/活跃块的聚落与政权 | 精确周期：16/40/100/120/400 tick | 见 §1.4 | 草案 13 §5 |
| M1 离屏具名 | 非活跃块但有具名聚落的政权 | 错峰 + 年度分帧：每 400 tick 一次年结算，按 `realm_id % 16` 错相到 16 个 tick 内；预算 0.2 ms/tick | 400 tick（年） | 逐鹿年度分帧；Veloren 错峰 |
| M2 远区/抽象 | 极远或压力档的聚落/格 | 事件排程 + 日期跳跃：用 Worlds 自适应跨度（按本作 1 年=400 tick 缩放，下限 1 年、上限 50 年）；到期才结算 | 自适应（1–50 年） | Worlds `CalculateNextUpdateDate` |
| M3 世界历史预演 | 开局前的"过去 500 年"（可选） | 离线跑 2000 步 × 3 个月（Veloren）或 FMG 管线，生成初始文化/宗教/国家/价格 | 仅开局一次 | Veloren `sim2`；FMG 管线 |

**时间片预算（跨帧状态机）**：对重系统（外交关系矩阵、领土重算、编年史裁剪、宏观人口），采用 SS14 模式：`Budget { max_ms: 0.5, cursor }`，超时保存游标、下 tick 续跑；禁止在主线程做无界循环（铁律 8/13 §3）。每帧总预算 8 ms（13 §3 已有），模拟步欠账显式显示。

**全项目分频注册表**（扩 13 §5，新增/修改项加粗）：

| 系统 | 周期（tick） | 相位 | 预算/说明 |
|---|---:|---|---|
| 移动/火/水/战斗/交付 | 1 | 无 | 每 tick |
| 感知 | 2–4 | `person_id % p` | 缓存线索 |
| 家庭需求/情绪/LOD 切换 | 8 | `household_id % 8` | 06 |
| 聚落库存/工单生成/派工/市场采样 | 16 | `settlement_id % 16` | 07/08 |
| **经济周期：口粮/补货/价格/饥荒/救济/军队补给** | **40** | `tick % 40 == 0` | 阶段 7；08 §2 |
| **季：婚配/生育/季归并/文化扩散/忠诚趋势** | **100** | `tick % 100 == 0` | 06/08 |
| **政治：议案生成/外交评估/密谋推进/远征** | **120** | `tick % 120 == 0` | 08 §7；草案 120 tick 节流保留 |
| **年：税收/国库/继承/成年/科技结算/编年史年条/LOD 重评** | **400** | `realm_id % 16` 错相（M1） | 08 |
| **十年：编年史裁剪/家系断代巡检/文化聚合快照/存档体检** | **4000** | 分帧队列 | 低峰执行 |
| 远区聚落/格（M2） | 1–50 年（自适应） | 事件排程 | Worlds 公式 |

### 4.10 每 tick 更新顺序与预算（08）

映射到 13 §1.4 的 9 阶段（阶段 7 `cycles` 预算 0.40 ms，是 08 的主要落点）：

```text
阶段 2 environment：无直接（气候只读给农业/饥荒）
阶段 4 planning   ：议案候选打分（120 tick）、殖民选址（400 tick）只读预计算
阶段 5 adjudicate ：议案投票、外交条约签署、宣战/停战裁决（120/40 tick）
阶段 6 commit     ：外交关系/条约/忠诚变更提交；占领改写 civil；灭亡归档
阶段 7 cycles（40 tick 经济周期）：
   7.1 聚落 recompute（成员/库存/劳动力/住房）
   7.2 市场采样与价格更新（每聚落 1 次，8 商品）
   7.3 补货规划 plan_restock、口粮分配 distribute_food、饥荒状态机
   7.4 军队补给、工资/欠薪
   7.5 议案复核（review）、密谋推进
   7.6 每 400 tick：税收/国库年报、继承/成年、科技结算、编年史年条、LOD 重评
   7.7 每 4000 tick：编年史裁剪、断代巡检、文化快照
阶段 8 events     ：写 ChronicleEntry（只追加）、Fact、面板差量
```

**预算（1024² 默认档，2000 具名/20,000 抽象，阶段 7 共 0.40 ms）**[推断，需基准校准]：`recompute` 0.05、价格 0.05、补货/分配 0.08、议案/密谋 0.05、外交/战争评估 0.07、文化/宗教扩散 0.05、编年史 0.03、余量 0.02 ms。超预算降级：价格更新 40→80 tick、文化扩散 100→200 tick、M2 跨度拉长、暂停 Minor 编年史。

### 4.11 与气候/地形/网格物理的耦合接口（08）

| 来源 | 接口 | 08 用法 |
|---|---|---|
| 03 地形/水文/生境 | `food_yield(cell, season)`、`flow_dir`、`passable`、`resource_at` | `site_score`/`colony_score`、农业产出、渔场、贸易路线成本、疆域 Dijkstra 步耗（普通 10–19、斜 1.4×） |
| 04 气候/季节/灾害 | `season`、`weather`、`drought/flood/plague` 事件 | 收成乘子、饥荒状态机、灾害编年史、难民流、稳定度冲击 |
| 04 火/生态 | 火灾、兽群、植被 | 聚落风险、迁徙推力、救济需求 |
| 07 保管/工单/建造/载具 | `Location`/`Transfer`、`BuildSite`、`Vessel`、`Recipe` | 税收/贡赋/救济/贸易/军粮全部走 `transfer`；建筑容量、港口、航线 |
| 06 个体/家庭 | `PersonId`、`Household`、`Persona`、`LifeEvent`、`Migration` | 聚落成员派生、人口统计、婚配/联姻、征兵、迁出/难民、领袖/继承人、文化/信仰携带 |
| 05 动物/神话生物 | 威胁 `severity`、巨兽位置、袭击事件 | `safety`、防御工事需求、神话生物讨伐/祭祀（信仰） |
| 09 寻路/空间索引 | `path.cost`、空间桶、流场 | 领土重算、商路、行军、迁徙、市场腹地（FlatQueue 扩张） |
| 10/11 UI | 只读派生面板/图层 | 面板/图层只读 `derived`，禁止 UI 自行求和（08 §0 I9 保留） |

---

## 5. 验证与测试

### 5.1 逻辑测试用例（新增编号 H-xx，与草案 T/L 编号并存）

**个体（06）**

| 编号 | 用例 | 正例 | 反例/边界 | 断言 |
|---|---|---|---|---|
| H-01 | 需求尺度 | hunger Q12 0→4096 单调；`urgency` 查表单调非降 | 越界 clamp | 无浮点进入裁决；同输入同输出 |
| H-02 | 迟滞 | hunger 在 25–55 摆动 1000 tick 只切 Eat 一次 | 恰好等于阈值 | 沿用 T12 |
| H-03 | 人生事件概率 | 考虑项 >0 累加、=0 否决、<0 忽略；p≥0.5 命中 | 全否决 p=0；无候选 | 公式与手算一致；加权抽签可复现 |
| H-04 | 冷却/互斥 | `marry` 冷却 1600 tick 内不再触发；`mutex` 互斥 | 冷却恰好到期 | 每角色每季 ≤1 事件 |
| H-05 | 事件顺序 | `execute → record → notify`；监听器读到变更后状态 | execute 失败不落史 | 与 Neighborly 原顺序的差异有测试钉住 |
| H-06 | 婚配约束 | 7 条约束顺序；`kin_depth` 预计算与 BFS 结果一致 | 表亲/年龄差 20/已有伴侣 | 返回枚举与顺序一致 |
| H-07 | 继承 | 三子女按 `Primogeniture/Equal` 分配，总量守恒；无人继承归公 | 无子女、配偶死亡、债务 > 资产 | 守恒对账通过；无物品凭空消失 |
| H-08 | 成长 | 12 岁可接学徒单、16 岁成人；技能随在岗/师徒增长 | 童年不接重工单 | `can_claim` 与 `LifeStage` 一致 |
| H-09 | 死亡级联 | 五段顺序；关系反向边清理；岗位释放；继承触发；家系断代 | 复用槽位后旧句柄失效 | 沿用 T08/T09/T10 |
| H-10 | 情绪 | 想法分组均值×堆叠幂；`seek` 每 150 tick 靠近；崩溃阈值 + MTB | 无想法、想法过期 | 与手算一致；崩溃不立即触发 |
| H-11 | 记忆/流言 | Report 过期；Sentiment 衰减与上限淘汰 | 超 128 条保留绝对值最大 | 内存有界 |
| H-12 | LOD 切换 | L0→L1→L2→L3 往返后人口/物品/事件守恒；聚合展开为真实 PersonId | 升档 `catch_up` 补结 | 一直观察 vs 从未观察摘要一致（误差界内） |
| H-13 | 火种开局 | 3 处 × 3–6 户；推定年龄负 born；初始食物 2 年 | 选址重叠/无食物 | 人口守恒；每户可查 |

**劳动/建造/物流（07）**

| 编号 | 用例 | 正例 | 反例/边界 | 断言 |
|---|---|---|---|---|
| H-14 | Job 生命周期 | 11 态合法迁移；`Done/Cancelled` 终态 | 非法迁移 panic | 状态表覆盖 |
| H-15 | 前置链 | 父 BuildJob 等全部 Haul 子作业；子失败级联 | 子作业超 attempts | 不卡死；`ChildFailed` 记录 |
| H-16 | 预留互斥 | 两人抢同一施工位/同一把斧：恰一人成功 | 预留超时自动回收 | 无死锁；释放对称 |
| H-17 | 20×20 匹配 | 20 job × 20 worker 匈牙利 = 暴力最优（随机 100 组） | 不可行/工具不符 −2000 | 结果确定、同分按 ID |
| H-18 | 抢占冷却 | 硬抢占保留 work_done/carrying；60 tick 内不重复抢占同一单 | 火/兽/溺水 | 与 06 硬触发表一致 |
| H-19 | 蓝图多格 | 2×2 房屋占格预留；旋转；依赖未完成不推进 | 重叠/不可建地形 | 材料送达才推进 |
| H-20 | 配方/效率 | `Consume` 两级效率取最小；副产物概率可复现 | 缺料停工、腐败 | 守恒含 spoiled 栏 |
| H-21 | 运输两档 | A 档任务搬运；B 档旗网合并即时/拆路 200 ms 后分裂 | 拆路不误分裂 | 两档总量守恒一致 |
| H-22 | 补货/在途 | floor/ceiling 双阈值；四条在途过滤 | 承运者死亡/取消/排队 | 沿用 08 三条 inbound 测试 |
| H-23 | ops 窗口 | 窗口内重复 op 返回同回执；窗口外非法 | 读档后窗口恢复 | 回放一致 |
| H-24 | 调度预算 | 单 tick 匹配组数超预算时延后而非丢单 | 全空闲/全忙 | 工单不丢失 |

**文明/经济/政权（08）**

| 编号 | 用例 | 正例 | 反例/边界 | 断言 |
|---|---|---|---|---|
| H-25 | 价格反馈 | 供 < 求价格升；供 > 求价格降；EMA 平滑 | 零供给/零需求 | 价格有界、无 NaN；Q16 定点 |
| H-26 | 市场守恒 | 市场库存 + 在途 + 消费 = 期初 + 产出；与 07 守恒对账 | 跨市场贸易 | 无凭空 |
| H-27 | 税收/国库 | 人头/土地/贸易/关税按率征收；欠税/欠薪 | 国库为负 | 账本可逐笔追溯 |
| H-28 | 附庸朝贡 | 附庸每年 `transfer` 贡品；独立后停止 | 宗主灭亡 | 贡品守恒；条约清理 |
| H-29 | 王朝/继承 | 继承法五选一；幼主摄政；无继承人危机 | 三候选同分 | 继承稳定（正倒序同结果） |
| H-30 | 稳定度 | 目标 + 惯性 0.8/0.2 + 软饱和；低稳定触发密谋 | 极端值不振荡 | 与税收/忠诚管道一致 |
| H-31 | 战争分数 | 开战记录基线；胜/占城加分；和谈门槛；`WAR_SETTLED` 防二次赔款 | 双方低分白和 | 分数可分解显示 |
| H-32 | 围城/占领 | 守军清空或断粮 → 占领；prominence 渐变 | 援军解围 | 只触发一次 |
| H-33 | 文化扩散 | 四路径 + 征服/传教；合并带人口权重 | 不守恒合并（应禁止） | 总文化权重守恒 |
| H-34 | 宗教 | Folk→Organized→Cult→Heresy；圣地脱离则迁移/消亡 | 异端冲突 | 信仰人口一致 |
| H-35 | 命名 | 同 `base/pattern/tokens/salt` 四元组永远同名；改名不扰动模拟 | 重名 salt 重掷 | 随机流隔离 |
| H-36 | 疆域 | 181 桶 Dijkstra；稀疏 prominence 归一化；`Chunk.owner` 改写阈值 ≥500‰ | 边疆/被占领 | 重算统计（`TerritoryStats`）记录 |
| H-37 | 编年史 | 分层写入；十年裁剪只删 Minor；亡国归档 | 软上限 600 | 永久条目永不丢；因果链可展开 |
| H-38 | 宏观 LOD | M1 错相、M2 自适应跨度到期结算 | 激活 `catch_up` | 与全程精算误差在界内 |
| H-39 | 聚落派生 | 人口 = 成员去重；面板 = 派生（沿用 `panel_matches_derived`） | 第二居所假设 | I1–I10 全过 |

### 5.2 故事型回归："火种 → 村落 → 国家"

**目的**：用一个可复现的种子与无头脚本，把 05/06/07/08 的耦合一次性跑通；每个阶段输出指标 JSON + 事件摘要 + 不变量审计；任何 R1 改动后必须重跑。

**脚本**：`wb_headless scenario --seed <fixed> --map 512² --ticks 40000 --scenario ignite_to_realm --dump metrics.json --asserts scenario_asserts.ron`（[建议] 命令形状，与草案 `wb_headless replay` 一致）。

| 阶段 | 时间窗（tick / 年） | 必须发生 | 关键断言（MUST） | 参考指标 |
|---|---|---|---|---|
| S0 火种 | 0（第 0 年） | 3 处 × 3–6 户；约 24 成人；每户 2 年口粮 | 人口守恒；每个 PersonId 可查；`FoundHousehold` 事件 = 户数；无 `Birth` | 户数 9–18；食物 ≥ 2×年耗 |
| S1 立足 | 1–800（1–2 年） | 首次采集/狩猎/取水；首座房屋开工→完工（四阶段）；首个仓 | 材料守恒（含建造消耗）；每座房 `work_done` 只增；无负库存；无饿死（若选址合格） | 完工房 ≥ 户数×0.6；人均粮 ≥ 3 |
| S2 村落 | 800–4000（2–10 年） | 首婚、首生、首死；首批分工（≥3 种 JobKind）；首个工坊/配方；技能等级出现 | 每起死亡有 `LifeArchive`；每起出生有 `Birth` + 母亲；婚配约束通过；`SeasonLabor` 归并生效 | 人口 +20%~+80%；技能 ≥1 者 ≥30%；饥荒周期 = 0 或 ≤1 |
| S3 集镇 | 4000–16000（10–40 年） | 第二聚落（迁居/拓荒）；首条贸易路线；首批科技；首个 `Faith`；首个 `Motion`；首份编年史年条 | 迁居出发瞬间母城 −n、在途 +n、总数不变；贸易守恒；价格随供需变动；议案有证据 | 2–4 聚落；贸易量 > 0；价格波动 < ±50%/周期；科技 ≥2 |
| S4 国家 | 16000–40000（40–100 年） | 首个 `Realm` 成立（六条件）；领袖/继承人；疆域 `Chunk.owner` 非零；与邻国建交/宣战/停战至少其一；至少一次灭亡或合并 | I1–I10 全过；`RealmFell` 恰一条；幸存者 `SurvivorFate` 数 = 灭亡前成员数；编年史含 Permanent 条目 | 1–3 政权；领土 > 0 格；战争 ≤ 2 次；人口 200–2000 |

**故事回归的"三组测试"**（铁律 6）：每个新机制（如附庸、价格、继承法）必须同时提供：① 正例（触发并产生预期事件）；② 反例（条件不足时不触发）；③ 边界（阈值/同分/读档后/跨越 LOD 边界）。本表 H-01…H-39 与草案 T01–T14、L01–L12 共同构成验收清单。

**存档/回放回归**：在 S1/S2/S3/S4 各存一次档，读档后再跑 400 tick，与不读档连续跑的 `world_hash` 逐字节一致（沿用 12 的确定性要求）；`ops` 窗口、预留表、Chronicle、prominence 稀疏层、市场状态都必须入档或可重建。

### 5.3 性能预算

沿用 13 §1.3 四档（唯一来源），本稿补充 06/07/08 的分配与降级：

| 档 | 地图 | 具名个体 | 抽象乡民 | 单步 P95 | 06 分配 | 07 分配 | 08 分配 | 降级触发 |
|---|---|---|---:|---:|---:|---:|---:|---|
| 小 | 512² | 500 | 5,000 | ≤ 2 ms | 0.20 ms | 0.15 ms | 0.15 ms | 单步 > 2 ms 连续 30 步 |
| 默认 | 1024² | 2,000 | 20,000 | ≤ 4 ms | 0.55 ms | 0.45 ms | 0.40 ms | 单步 > 4 ms 连续 30 步 |
| 大 | 2048² | 8,000 | 80,000 | ≤ 8 ms | 1.10 ms | 0.90 ms | 0.80 ms | 单步 > 8 ms 连续 30 步 |
| 压力 | 2048² | 20,000 | 200,000 | ≤ 12 ms（尽力） | 1.80 ms | 1.40 ms | 1.20 ms | 允许 100× 降级并如实显示 |

> [推断] 上表为初值，须由 M13 基准与 `prototype/sim-core` 校准后写入 13；任何一档不达标应在差距记录中写原因，不得改预算（13 §1.3 纪律）。

**关键基准**（新增）：
- `bench_life_event_10k`：10,000 个 L1 角色每月/季 LifeEvent 评估耗时（目标 < 0.3 ms/tick 摊薄）；
- `bench_match_20x20`：20×20 匈牙利 × 20 组耗时（目标 < 0.15 ms）；
- `bench_price_200x8`：200 市场 × 8 商品价格更新（目标 < 0.08 ms）；
- `bench_chronicle_compact`：10 万条编年史裁剪（目标 < 2 ms，十年一次）；
- `bench_lod_roundtrip`：1,000 户 L0↔L2 往返的守恒与误差（目标：人口/物品误差 0，事件误差 ≤ 1‰）。

### 5.4 确定性、可观测与失败诊断

- 所有新增系统走 `stream(seed, sys, entity, tick, salt)`；新增 `SystemId::{LIFE, MARKET, CULTURE, FAITH, NAMING, CHRONICLE, DIPLOMACY, PROMINENCE}` 并在 12 §2 的 SystemId 总表登记（C-08）。
- 所有"排序/匹配/遍历"必须有稳定 tie-break（ID 升序）；禁止 `HashMap` 迭代顺序参与裁决（02 §5）。
- 观察器/调试：每个 LifeEvent 可展开考虑项分值与否决原因；每笔 `OpinionDelta`/`TaxLedger`/`PriceUpdate` 可跳到证据事件；每个 ChronicleEntry 可展开因果树；每个聚落面板显示 `held/reserved/free/earmarked`。
- 失败诊断：`wb_headless` 打印种子、首个分歧 tick、分歧字段；`AuditError` 覆盖人口/在途/负重/物料/价格/文化权重/编年史引用。

---

## 6. 逐节修改建议（HC-01 … HC-52）

> 用法：R1 逐章融合时按编号采纳/否决/改写；每条给"位置 | 建议 | 依据 | 优先级"。P0 = 不改会导致返工或矛盾；P1 = 显著影响深度/性能；P2 = 可后置。

### 6.1 第 05 章（社会部分与共享约定）

| 编号 | 位置 | 修改建议 | 依据 | 优先级 |
|---|---|---|---|---|
| HC-01 | 05 §4 有向关系表 | 与 06 人际关系统一为共享 `RelationRule{from,to,kind,when,range,weight}` 与 `RelKind`；物种级表（静态）与个人级边（动态）共用 `when` 求值器与校验器 | 05 §4 已有 RON 示例与对称性校验；06 需要同构关系网 | P1 |
| HC-02 | 05 §3.1 评分公式 | 与 06 需求统一 Q12；`sat` 用查表；在 06 中引用 05 公式，不另写一套 `urgency` | C-02/C-10；05 §3.1 已是 Q12 | P0 |
| HC-03 | 05 §1.2/§5.4 | `altitude` 归入 `Where::Air{cell, altitude}`；`layer` 与 06 `Where` 统一（C-05） | 00 §2.1 已约定 `Where/Presence` 由 06 定义 | P0 |
| HC-04 | 05 §5（移动/群居） | 新增"社会性群体"（pack/herd/colony）与 06 `Household` 共用 `Group` 抽象：共享食物/护幼/警报/领头者；群体可被 08 视为"非人聚落"（巢穴/兽群领地） | 05 有 Pack 关系；DF/Worlds 群居动物；[推断] | P2 |
| HC-05 | 05 §2 感知/§4 | 增加"观察学习/文化影响"钩子：动物与神话生物可被 08 的文化/信仰影响（圣兽、图腾、讨伐对象）；不改变生态铁律 | GAP-06；05 已有 `canSense` | P2 |
| HC-06 | 05 §6 神话生物状态机 | 状态转换表进 RON（铁律 7）；与 08 信仰耦合：守护兽/讨伐任务/祭品；巨兽袭击写编年史 | 00 铁律 7；GAP-05/06 | P2 |

### 6.2 第 06 章

| 编号 | 位置 | 修改建议 | 依据 | 优先级 |
|---|---|---|---|---|
| HC-07 | 06 §3 需求 | 五需求改 Q12 `u16`（0..4096），显示层换算 0–100；`urgency`/`curve` 查表；`safety` 保持派生不入 SoA | C-02/C-10；05 §3.1 | P0 |
| HC-08 | 06 §1.2 `Roster` | 增 `mood: Vec<i16>`；新增稀疏扩展组件 `Persona/SkillSet/RelGraph/MoodState/MemorySlots`（仅具名个体），在 02 类型登记簿登记 | GAP-06；Neighborly 组件；rim-rs mood | P0 |
| HC-09 | 06 §7.1 `Event` | 增 `parent_event_id: Option<EventId>`、`importance: u8`、`tags`、`visibility: Fact\|Rumor`；`EventKind` 扩 `Apprentice/Promote/Inherit/Convert/Pilgrimage/Court/MentalBreak/Veteran`；与 08 `Chronicle` 对接 | Neighborly 缺因果链；逐鹿个人史分级；FMG events | P0 |
| HC-10 | 06 新增 §7A | 新增"人生事件引擎"：`LifeEventDef`（RON）、带否决算术平均、冷却/互斥、每角色每季 ≤1、候选索引、`execute→record→notify`、`LifeEventBlocked` 留痕；首批 24 事件清单 | Neighborly `life_event.py:223-348`、`systems.py:782-835` 及其缺陷；迁移手册阶段 0/3 | P0 |
| HC-11 | 06 §4.3 婚配 | 婚配池索引；`kin_depth` 预计算；`MarriageType/Residence/Dowry`；跨聚落联姻写 `RoyalMarriage` 供 08 外交 | 草案已有约束顺序；逐鹿联姻/继承；[推断] | P1 |
| HC-12 | 06 §4.4 生育 | 改 Q12 整数概率；增孕期（约 300 tick）与哺乳期；扣粮改 `Location::Consumed`（C-14） | 草案公式；Neighborly 9 个月孕期；C-14 | P1 |
| HC-13 | 06 §4 新增 §4.7–4.9 | 新增：成长阶段与学徒/教育（§4.7）、继承规则与遗产分配（§4.8）、宗族 `Clan`（§4.9）；无人继承归公并记账 | 草案无继承/成长；逐鹿宗族；DF 家系 | P1 |
| HC-14 | 06 §5 迁居 | 增 `Caravan` 容量/风险；链式迁移 `FollowKin`；难民 `Refugee`；与 08 殖民共用 `found_settlement`；`DepartBlock/ArriveBlock` 保留 | 草案 §5；08 §9 `SurvivorFate`；Worlds 迁移 | P1 |
| HC-15 | 06 §1.5 死亡 | 统一 `DeathCause` 总枚举与 `kill` 唯一入口（C-15）；死亡时清关系反向边、释放岗位、触发继承、写编年史候选；五段顺序保留 | C-15；04/08 冲突 | P0 |
| HC-16 | 06 新增 §8A | 新增"情绪、心情与记忆"：`Thought/MoodState`（rim-rs 分组均值×堆叠幂、seek、阈值+MTB）、`Sentiment/Report`（Veloren）、短期/长期记忆槽；接入决策与 LifeEvent | rim-rs `mood.rs`；Veloren `report.rs/sentiment.rs`；GAP-06 | P1 |
| HC-17 | 06 §8 决策 | 明确执行循环：硬抢占 → 效用 Top-K → Job 状态机 → 可解释四元组；增选型对照表（ThinkTree/效用/Task-Act/事件/HTN）；人格/关系/长期目标进效用 | KeeperRL/rim-rs/DwarfCorp/Neighborly 对照；GAP-08 | P1 |
| HC-18 | 06 新增 §2A | 新增 LOD 四档（L0–L3）与切换协议；重申铁律 2（聚合可展开、不参与裁决）；切换只看模拟状态 | 13 §4.2/§5；Veloren/CDDA；铁律 1/2 | P0 |
| HC-19 | 06 新增 §10A | 每 tick 阶段—周期—预算表（§2.8）与降级顺序；与 13 §1.4 对齐 | 13 §1.4；C-11 | P1 |
| HC-20 | 06 §3.4/§9 | 增"与气候/地形/网格物理耦合接口"表（食物/温度/房间/火/07/08/05） | 草案只提感知层；Porcupine 房间温度 | P1 |
| HC-21 | 06 §2 冷档案 | `LifeArchive` 扩 `milestones/top_title/cause_chain/skills_at_death/importance`；压缩档保留 id/生卒/死因/重要度 | 草案 §2；逐鹿个人史分级 | P1 |
| HC-22 | 06 §4.1 `Household` | 增 `lineage/clan`、`wealth`、`debt`、`storage`、`tenure`（租佃/自有）；与 08 税收/财产单位对齐 | 草案 Household；08 财政 | P2 |
| HC-23 | 06 §10 测试 | 增 H-01…H-13 用例与故事回归 S0–S2；测试落位建议 `wb_sim/tests/life_events.rs`、`mood.rs`、`relations.rs`、`lod.rs` | 本稿 §5 | P1 |

### 6.3 第 07 章

| 编号 | 位置 | 修改建议 | 依据 | 优先级 |
|---|---|---|---|---|
| HC-24 | 07 §3.1 | 标题"八段"改"11 态生命周期"；补合法迁移表；`Done/Cancelled` 为终态 | 草案自相矛盾（D-07-01） | P0 |
| HC-25 | 07 §3 | `Job` 增 `steps: SmallVec<JobStep,4>`、`pre_reqs`、`parent`、`attempts`、`step_idx`、`origin`；增 `JobEvent`；建造/生产的搬运拆为子作业 | GoblinCamp `Job.hpp:45-160`、`Job.cpp:64-79,186-225` | P0 |
| HC-26 | 07 新增 §3.5 | 新增统一 `Reservation`（Item/Cell/Slot/Tool/Pile）与 `Destination`；`can_reserve/reserve/release_by_job`；`expires` 16 tick 巡检；玩家命令忽略占用视图 | rim-rs `reservation.rs:84-320`；GoblinCamp 预留 | P0 |
| HC-27 | 07 §4 分配 | 六因子扩八因子（+tool/role），全部整数；候选桶 + Top-K + 每 tick 每 (priority,kind) ≤20×20 匈牙利（贪心回退）；`Matcher` trait；抢占冷却 40 tick | GoblinCamp `JobManager.cpp:376-518`、`KuhnMunkres.cpp:19-147`；DwarfCorp `TaskManager.cs:186-430`；rim-rs `work.rs:129-173` | P0 |
| HC-28 | 07 §5 建造 | 新增 `BlueprintDef`（footprint/朝向/stages/deps/salvage/upgrade_to）；多格预留；维修/升级/施工优先级；部件状态按格；四阶段与"预留替代预付"保留 | 草案 §5；FMG/DF 蓝图思想 [推断] | P1 |
| HC-29 | 07 §2 仓储 | 新增 `Stockpile` 与 `AcceptFilter`；`earmarked` 保留量；仓储再平衡（脏堆区）；`disposable = held - reserved - earmarked` | GoblinCamp `Stockpile.cpp:456-529,596-645`；08 §2 | P2 |
| HC-30 | 07 新增 §7A | 新增"运输两档"：A 任务式（默认）/ B 旗-路-搬运工网（Widelands：双经济、合并即时/分裂延迟 200 ms、`balance` 五阶段、Request/Supply/Transfer、优先级公式、18 s 黑名单、拥堵代价）；切换判据（workforce>200 或 ≥3 条常规路线） | Widelands `economy.h:57-110`、`economy.cc:127-220,723-736,1370-1390`、`request.cc:282-350`、`flag.cc:282-320,443-479` | P1 |
| HC-31 | 07 §6 工具与装备 | 增 `EquipSlot`、磨损率表、`RecipeDef`（`Consume` 组合、两级效率取最小、副产物、设施、技能、科技、腐败）；首批 8–10 条配方；食物腐败记 `lost.spoiled` | Mindustry `BuildingComp.java:1950-2011`、`Consume.java:8-62`；Porcupine `Workshop.cs:177-288`；Widelands `production_program.cc:1231-1410` | P1 |
| HC-32 | 07 §1.5 `ops` | 改窗口化（在途 op 区间 + 最近 K 条）；窗口外重复提交 `debug_assert`；入档独立段（C-23）；与 12 §6 段表对齐 | C-23；[推断] | P0 |
| HC-33 | 07 §7 载具 | 保留三级船/陆车到岸/撤港/沉没；增航线与船队调度（可选，P2）、装卸预算、港口容量；与 08 `TradeRoute` 共用 `RouteId` | 草案 §7；Widelands 船队/航线（报告标未逐行读，`[待验证]`） | P2 |
| HC-34 | 07 §8 守恒 | 账本增 `spoiled`/`wear` 两栏（或归 `lost` 并注明）；`BuildSite/MaterialLedger/BlueprintDef/RecipeDef/Reservation` 在 02 类型登记簿登记（C-07） | C-07；草案 §8 | P1 |
| HC-35 | 07 新增 §4A | 调度预算/分频表（§3.7）与降级顺序；`bench_match_20x20` 基准 | 13 §1.4；Veloren 错峰；SS14 时间片 | P0 |
| HC-36 | 07 §10 测试 | 增 H-14…H-24 与故事回归 S1–S3；落位 `wb_sim/tests/jobs_chain.rs`、`reservation.rs`、`matching.rs`、`recipes.rs`、`transport.rs` | 本稿 §5 | P1 |

### 6.4 第 08 章

| 编号 | 位置 | 修改建议 | 依据 | 优先级 |
|---|---|---|---|---|
| HC-37 | 08 §2 经济 | 拆为 §2A 库存与补货（保留）、§2B 市场与价格（T1：每聚落 1 市场、首批 8 商品、Alice 价格反馈简化 + EMA + 置信度）、§2C 财政与税收（T3：税种/国库/工资/预算/稳定度）；补 C-12 面板字段 | GAP-07/C-12；Alice `price.hpp:13-51`；逐鹿 `StabilityManager.cs:68-199` | P0 |
| HC-38 | 08 新增 §2D | 贸易路线与货币（T2）：`TradeRoute`（成本/风险/容量/关税）、价格差驱动、商队真实运输；`Coin` 商品、铸币、以物易物、工资与欠薪 | 草案贸易=交付回执过薄；Veloren `trade_at_site`；Alice `trade_route.volume`；DwarfCorp 欠薪 | P1 |
| HC-39 | 08 §4 文化 | 改为 `Culture` 向量（偏好/活动/知识/发现）+ 双缓冲 + 时间效应 `dt/(dt+C)`；扩散保留四路径，追加征服同化/传教/语言替换；合并带人口权重 | Worlds `CellCulture.cs:273-404`、`CellCulturalPreference.cs:78-130`；草案 §4 | P0 |
| HC-40 | 08 新增 §4A/§4B | 宗教：`Faith` 实体与 FMG 生成流程（Folk→Organized→Cult→Heresy）、圣地/国教/影响；语言与命名：轻量 `Language`（Worlds 音节+词素）+ FMG 两步命名 + 独立随机流 + 权威名/铭牌 | FMG `religions-generator.ts`、`meanings.ts:163-196`；Worlds `Language.cs:265-340`；逐鹿命名接管 | P0 |
| HC-41 | 08 §5 政权 | 增 `Dynasty`、`RealmRank`、`Government`、`Stability`（目标+惯性+软饱和）、继承法五选一、摄政、继承危机、等级升级；保留六条件/抽签/忠诚/密谋/继承键 | 逐鹿天命/继承/稳定度；草案 §5 | P0 |
| HC-42 | 08 §6 外交 | `TreatyKind` 扩（Alliance/NAP/Trade/RoyalMarriage/Vassal/Tributary/Peace/Truce）；附庸朝贡（实物 `transfer`）、联姻、联盟/城邦联盟；宣战须 `CasusBelli` 证据；`OpinionDelta` 保留 | 草案 §6；逐鹿附庸/战争网关；FMG 外交矩阵 | P1 |
| HC-43 | 08 §8 战争 | 增 `WarGoal`、开战基线、`WarScore`、围城/占领、赔款/战利品（分期 ≤10 年）、厌战、老兵/创伤、和谈条款、`WAR_SETTLED` 幂等标记；保留动员/补给/接触战/撤退/迁都/分裂 | 逐鹿 `WarScoreRules.cs:11-71`、`ZhuluWarService.cs:380-560,958-1176`；草案 §8 | P1 |
| HC-44 | 08 新增 §1A | 聚落选址与扩张：`colony_score`（06 选址 + 资源多样 + 距都城 + 重叠惩罚 + 文化/边界）；两段式（声索/核心区 → 真实迁居建镇）；门槛（母城 ≥96、余粮、科技 ≥2、3 户）；间距 ≥24 格；聚落等级 | FMG `states-generator.ts:456-522`、`cultures-generator.ts:1870-1947`；Worlds 核心区+迁徙；草案 06 §9.1 | P1 |
| HC-45 | 08 §10 疆域 | 保留硬归属 Dijkstra；新增稀疏 `ProminenceCell`（仅多政体/边疆格，`SmallVec<(RealmId,u16),4>`，Σ≤1000，成对 delta，400 tick 结算，≥500‰ 改写 `Chunk.owner`）；`dist/settlement_owner` 为派生缓存不落盘；修正 C-01/C-04；Voronoi 仅作初值/备选 | Worlds `CellGroup.cs:2856-2901,3094-3124`、`Polity.cs:1347-1396`；C-01/C-04；草案 §10 | P0 |
| HC-46 | 08 新增 §1B | 人口统计 `Demography`（出生/死亡/迁入/迁出/年龄组/拥挤/余粮）与迁徙类型（Colony/Chain/Refugee/Nomad/Exodus）；闭式人口只用于 L2/L3 与预演；Alice 两阶段/交错仅压力档 | Worlds `CellGroup.cs:2393-2476`、`TerrainCell.cs:390-451`；Alice `demographics.cpp:2113-2137`；草案 §1 | P1 |
| HC-47 | 08 新增 §9A | 编年史：`ChronicleEntry` 分层（Permanent/Important/Minor）+ 十年裁剪（5/20 年桶）+ 软上限 600/政权 + 亡国归档 + 因果 `parent_id` + `text_key/args` + Story Sifting 预留接口 + 面板时间线 | 逐鹿 `ChronicleManager.cs:75-129,159-214`；FMG `events.ts:248-427`；Neighborly 事件史；Worlds 反面教训 | P1 |
| HC-48 | 08 新增 §2E/§13 | 宏观 LOD M0–M3（在场/离屏具名/远区自适应/开局预演）与时间片预算；扩 13 §5 分频注册表（40/100/120/400/4000）；M1 年度错相、M2 Worlds 自适应跨度、时间片状态机 | Worlds `CellGroup.cs:2265-2391`；Veloren 错峰；SS14 时间片；逐鹿年度分帧；Alice 交错 | P0 |
| HC-49 | 08 §3 科技 | 增 `Era`、知识（整数 0..上限）+ 发现（事件解锁）、贸易/征服扩散；保留 DAG 与 Kahn 校验 | Worlds 发现/知识链；FMG development；ashfolk 6 时代/19 科技 | P2 |
| HC-50 | 08 §7 议案/§11 面板 | 可选 `Faction/Party`（影响力）、`Policy`（数据表）、官职任免、朝议；面板扩"市场/税率/国库/稳定度/信仰/王朝树/编年史"；图层增"市场/信仰/稳定度"（只读派生） | 逐鹿党争/国策/官制；C-12/C-13 | P2 |
| HC-51 | 08 §12 测试 | 增 H-25…H-39 与故事回归 S3–S4；落位 `wb_sim/tests/market.rs`、`tax.rs`、`dynasty.rs`、`diplomacy.rs`、`war_score.rs`、`religion.rs`、`naming.rs`、`chronicle.rs`、`macro_lod.rs` | 本稿 §5 | P1 |
| HC-52 | 00/02/13 横向 | 00 §2.1 增"类型登记簿入口 + 分频注册表入口 + 每格字段注册表入口"；02 附录登记新类型（Dynasty/Faith/Language/Chronicle/TradeRoute/Market/Stockpile/RecipeDef/BlueprintDef/Reservation/ProminenceCell）；13 §5 采用本稿 §4.9 注册表；12 §2 登记新 `SystemId`；12 §6 增 `ops/ops_floor/chronicle/prominence/market` 段 | C-01/C-04/C-07/C-08/C-11/C-23；00 §2.1 | P0 |

---

## 7. 开放问题（供主进程裁决；建议由主进程写入 INBOX）

| 编号 | 问题 | 选项 | 本稿倾向 | 影响 |
|---|---|---|---|---|
| Q-HC-01 | 货币是否进主线（T3）？ | A 粮本位（Coin 仅计数单位）；B 完整 Coin + 铸币 + 工资 | **A 起步，B 作为 M12 后可选项**：先做"粮/物工资 + 实物税"，价格以粮计；再引入 Coin | 08 复杂度、UI、存档 |
| Q-HC-02 | 是否启用旗路网 B 档？ | A 永远任务式；B 大规模切换；C 仅主干路 | **C**：>200 工人或 ≥3 条主干线时启用简化旗网（仅仓库—工地/工坊主干） | 07 性能与实现量 |
| Q-HC-03 | 稀疏 prominence 是否值得？ | A 不做；B 做稀疏；C 全格向量 | **B**：仅多政体/边疆格，预计 <5% 格；若原型显示收益低则退 A | 08 领土/同化/文化 |
| Q-HC-04 | L3 抽象乡民是否允许？铁律 2 如何表述例外？ | A 完全禁止；B 仅压力档显式标注；C 默认档也可 | **B**：默认档 100% 具名；L3 只在"压力"档且 HUD 明示"抽象乡民（可展开近似名单）" | 铁律 2、性能 |
| Q-HC-05 | 语言是否演化（方言分裂）？ | A 仅生成+传播；B 轻量音变+方言树 | **B 轻量版**（每 2000 tick 按分裂/迁徙概率产生方言），若成本高退 A | 08 文化/命名 |
| Q-HC-06 | 人格/情绪做多重？ | A 仅 mood 标量；B 8 维人格 + Thought + 记忆槽；C 完整 DF 式 | **B**，并允许 `personality` 为 0 时退化为纯需求个体 | 06 调试与可玩性 |
| Q-HC-07 | 婚姻/继承是否随文化/政权分化？ | A 全局一套；B 数据表按文化/政权选 | **B**（数据表 + 默认值），首批只做 2–3 种继承法 | 内容量与平衡 |
| Q-HC-08 | 宗教是否与 05 神话生物绑定？ | A 否；B 是（圣兽/神迹/讨伐） | **B 作为内容扩展**：先留 `Faith.forms` 与 `HolySite`，神话生物作为可选 `form` 来源 | 05/08 耦合 |
| Q-HC-09 | 价格数值类型？ | A Q16 定点；B i32 千分比；C f32 | **A/B**（跨平台一致优先，禁 f32 进裁决，C-02） | 确定性 |
| Q-HC-10 | 编年史是否允许 LLM 叙述？ | A 纯模板；B 可选 LLM 外挂（异步、熔断、必落档） | **B 仅作为可选模块**（对应 Q5），核心永远模板可离线复现 | 12/24 章 |
| Q-HC-11 | 40 tick 经济周期是否足以稳定价格？ | A 40；B 80；C 按商品分频 | **先 A，原型实验后定**（`bench_price` + 波动指标） | 08 平衡 |
| Q-HC-12 | 远区 M2 自适应跨度是否造成"历史跳跃"观感？ | A 不提示；B HUD/编年史标注"远区按跨度结算" | **B**：所有 M2 结算写编年史时标注跨度；玩家关注即激活 `catch_up` | 体验/可解释性 |
| Q-HC-13 | 04 动物 `kill` 与 06 `kill` 统一后，动物是否也建 `LifeArchive`？ | A 仅具名动物；B 全部 | **A**：动物用轻量 `CreatureArchive`（id/种/生卒/死因），与 06 共 `DeathCause` 枚举 | C-15 |
| Q-HC-14 | 05 关系表是否迁入 `wb_data` 共享 schema 还是保持独立？ | A 共享 `RelationRule`；B 各自 | **A**（HC-01），但允许 05 增加物种专用 `when` 变体 | 05/06 一致性 |

---

## 8. 附录

### 8.1 参数总表（本稿建议初值；标注来源）

| 参数 | 值 | 来源/说明 |
|---|---|---|
| 年/季/日 | 400 / 100 / 240 tick | 00 §2（草案） |
| 经济周期 | 40 tick（0.1 年） | 08 §2（草案） |
| 口粮 | 成人 5–6 单位/年，儿童约 3 | 06 §3.2（草案推导） |
| 婚配年龄/年龄差 | ≥16 / ≤20 年 | 06 §4.3 |
| 生育窗口/基准率 | 16–40 年 / 0.045 每 40 tick | 06 §4.4 |
| 孕期 | ≈300 tick（9 个月） | Neighborly 9 个月 [推断换算] |
| 寿命 | 60–89 年 | 06 §3.5 |
| 成人/童工年龄 | 16 / 12 年 | 06 §3.5/§8.2 |
| 技能等级 | 0–10（XP 0–1000） | [推断] |
| 关系边上限 | 16–32/人 | [推断]；Neighborly 无上限是反例 |
| LifeEvent 冷却 | 婚配 1600 tick、生育 1200 tick、升迁 400 tick | [推断] |
| 工单等待饱和 `wait_full` | 400 tick | 07 §4.1（草案） |
| 派工权重 | skill 30 / travel 20 / danger 15 / hunger 10 / urgency 15 / wait 10；新增 tool 5 / role 5（重归一 100） | 草案 + [推断] |
| 匹配批次 | 每 (priority, kind) ≤ 20×20；每 tick ≤ 20 组 | GoblinCamp 20 上限；[推断] |
| 抢占冷却 | 40 tick | DwarfCorp 4 s ≈ 40 tick |
| 预留超时 | 400 tick（巡检 16 tick） | [推断] |
| 建造四阶段 | 石 4；木 6；木 4+石 2；木 4；残料 0.3/0.4/0.5/0.6 | 07 §5.1/§5.4（草案） |
| 仓库容量 | 粮 100000，木/矿 999；人手 255；地堆 255；工地 255 | 07 §2.1（草案） |
| 旗网 `balance` 延迟 | 200 ms（本作换算 2 tick） | Widelands；[推断换算] |
| 旗网工人黑名单 | 18 s（≈ 180 tick） | Widelands `request.cc:282-350`；[推断换算] |
| 价格速度/平滑 | 商品 speed 0.02 / smoothing 0.0075；EMA 0.8 | Alice；Veloren |
| 市场商品数 | 首批 8（上限 16–24） | [推断]；Veloren 24 |
| 税率 | 0–30%（千分比 0–300） | [推断] |
| 稳定度惯性 | 0.8/0.2；软饱和 ±50 | 逐鹿 `StabilityManager.cs:68-199` |
| 稳定度→税收/忠诚 | 税收乘 `1+(stab-50)*0.004`；忠诚加 `(stab-50)*0.4` | 逐鹿 |
| 建国门槛 | 六条件 + 存在 ≥400 tick + 抽签 1/4 | 08 §5（草案） |
| 停战 | 战争 ≥2000 tick 或双方战士 <3；`Truce` 520 tick | 08 §6/§8（草案） |
| 疆域 | 181 桶；起始 `180-10×radius`；止于 180；步 10–19；斜 1.4× | 08 §10（草案） |
| prominence 阈值 | ≥2 政体且 ≥50‰；改写 owner ≥500‰；400 tick 结算 | [推断] |
| 编年史裁剪 | >100 年：≤250 年 5 年桶、更老 20 年桶；软上限 600/政权 | 逐鹿 `ChronicleManager.cs` |
| 编年史十年巡检 | 4000 tick | [推断] |
| LOD | L1 8 tick；L2 40 tick；L3 40 tick；M1 400 tick；M2 1–50 年 | [推断] |
| 远区自适应 | `span = clamp(1 年 + ceil(100×G×randFactor×circum×pop×prom), 1 年, 50 年)`（缩放版） | Worlds 公式缩放 [推断] |
| 时间片预算 | 单系统 ≤0.5 ms/帧；每帧总 8 ms | SS14；13 §3 |
| 单步预算 | 512² ≤2 ms；1024² ≤4 ms；2048² ≤8 ms；压力 ≤12 ms | 13 §1.3（草案） |

### 8.2 术语对齐（本稿 → 蓝图/调研）

| 本稿术语 | 蓝图/调研对应 | 备注 |
|---|---|---|
| L0–L3 | 13 活跃块/分频；Veloren Loaded/Simulated；CDDA 气泡 | 06/08 新增定义 |
| M0–M3 | 同上（宏观侧）；Worlds 自适应更新 | 08 新增定义 |
| T0–T3 | GAP-07 分层 | 08 新增定义 |
| Job / JobStep / Task | GoblinCamp `Job`+`tasks`；DwarfCorp `Task`；rim-rs `Job` | 本稿 `Job` 是执行单元，`JobStep` 是其内部步骤 |
| Reservation | rim-rs `Reservation`；GoblinCamp `reserved*`；草案 `reserved` 额度 | 草案额度是"物品量"，本稿扩为多目标 |
| Prominence | Worlds `PolityProminence` | 本稿仅稀疏用于边疆 |
| LifeEvent | Neighborly `LifeEvent`；06 `Event` | 本稿 LifeEvent 是"触发规则"，落盘仍是 `Event` |
| Chronicle | 逐鹿 `ChronicleManager`；FMG `pack.events` | 08 新增 |
| Faith / Language / Dynasty | FMG / Worlds / 逐鹿 | 08 新增 |

### 8.3 证据锚点索引（转引 reports；原锚点路径相对各自 `repos/<id>/`）

| # | 项目 | 锚点 | 要点 | 本稿落点 |
|---:|---|---|---|---|
| 1 | 27-neighborly | `src/neighborly/life_event.py:223-348` | LifeEvent 三件套与概率 | §2.3 |
| 2 | 27-neighborly | `src/neighborly/life_event.py:288-318` | 带否决算术平均 | §2.3 |
| 3 | 27-neighborly | `src/neighborly/systems.py:782-835` | LifeEventSystem 每月枚举/阈值 0.5/加权抽 1 | §2.3 |
| 4 | 27-neighborly | `src/neighborly/components/relationship.py:20-328` | 有向关系实体/属性/特质/社会规则 | §2.2/§2.4 |
| 5 | 27-neighborly | `src/neighborly/components/traits.py:87-107,148-202` | 可逆特质效果束 | §2.2 |
| 6 | 27-neighborly | `src/neighborly/plugins/default_events.py:465-605` | 结婚事件与约束 | §2.4 |
| 7 | 27-neighborly | `src/neighborly/plugins/default_events.py:829-931` | 退休/继承/关店闭环 | §2.4 |
| 8 | 27-neighborly | `src/neighborly/events/defaults.py:37-105` | 死亡级联 | §2.4 |
| 9 | 27-neighborly | `src/neighborly/life_event.py:320-331,351-473` | dispatch 顺序与事件史 | §2.3/§4.8 |
| 10 | 27-neighborly | `src/neighborly/data_analysis.py:128-170,558-634` | 事件表/SQL 导出 | §4.8/§5 |
| 11 | 03-worlds | `CellGroup.cs:2393-2476`、`TerrainCell.cs:390-451` | 闭式人口/承载量 | §2.7/§4.6 |
| 12 | 03-worlds | `CellGroup.cs:2265-2391,13-18` | 自适应更新跨度 | §4.9 |
| 13 | 03-worlds | `CellGroup.cs:2856-2901,3094-3124`、`Polity.cs:1347-1396` | prominence delta/归一化 | §4.3 |
| 14 | 03-worlds | `CellCulture.cs:273-404,493-509` | 文化四层/双缓冲/语言传播 | §4.5 |
| 15 | 03-worlds | `PolityCulture.cs:42-84`、`Language.cs:265-340` | 程序化语言/词素 | §4.5 |
| 16 | 03-worlds | `TerrainCell.cs:632-698`、`CellGroup.cs:1329-1340,1390-1405,1543-1565` | 迁移价值/到达/份额 | §4.6 |
| 17 | 03-worlds | `World.cs:1347-1694`、`RngOffsets.cs:1-48` | 事件排程/局部确定性 RNG | §4.9 |
| 18 | 17-project-alice | `src/economy/price.hpp:13-51` | 价格反馈环 | §4.7 |
| 19 | 17-project-alice | `src/economy/economy.cpp:1051-1070,5776-5787` | 730 天预模拟/价格平滑 | §4.7 |
| 20 | 17-project-alice | `src/economy/demographics.hpp:15-59`、`demographics.cpp:2113-2137` | POP 量化/两阶段/交错 | §4.6 |
| 21 | 17-project-alice | `src/gamestate/system_state.cpp:4937-5570,5274-5413` | 单线程固定 tick 表/交错月更 | §4.9 |
| 22 | 13-widelands | `src/economy/economy.h:57-110`、`economy.cc:127-220,723-736,1370-1390` | 双经济/合并即时/分裂延迟/balance | §3.5 |
| 23 | 13-widelands | `src/economy/request.cc:282-350`、`flag.cc:282-320,443-479` | 优先级公式/18s 黑名单/拥堵 | §3.5 |
| 24 | 13-widelands | `src/logic/map_objects/tribes/production_program.cc:1231-1410` | 生产程序 DSL | §3.6 |
| 25 | 13-widelands | `src/logic/map_objects/bob.h:77-211` | 任务栈 | §2.6 |
| 26 | 16-veloren | `rtsim/src/rule/npc_ai/mod.rs:93-190` | 错峰跳帧 + 累计 dt | §4.9 |
| 27 | 16-veloren | `rtsim/src/data/report.rs:25-63`、`sentiment.rs:109-156` | Report/Sentiment 轻量社会记忆 | §2.5 |
| 28 | 16-veloren | `world/src/site/economy/mod.rs:899-909,922-954,980-999,1125-1141` | Lange-Lerner 经济公式 | §4.7 |
| 29 | 16-veloren | `world/src/site/economy/map_types.rs:25-120` | GoodMap 定长数组 | §4.7 |
| 30 | 16-veloren | `common/src/astar.rs:101,158` | 分帧可中断 A* | §3.8/§4.11 |
| 31 | 06-rim-rs | `crates/rimworld_sim/src/think.rs:222-575` | ThinkTree 解释器 | §2.6 |
| 32 | 06-rim-rs | `work.rs:129-173,534-656` | giver 排序/区域优先 | §2.6/§3.3 |
| 33 | 06-rim-rs | `reservation.rs:84-320` | 声明式 Reservation/Destination | §3.2 |
| 34 | 06-rim-rs | `mood.rs:319-349,351-373,380-395,554-653` | 想法分组/seek/崩溃阈值+MTB | §2.5 |
| 35 | 06-rim-rs | `sim.rs:1356-1460`、`hash.rs:8-39` | 哈希错峰 | §4.9 |
| 36 | 07-keeperrl | `monster_ai.cpp:1224-1262,1081-1096`、`task_map.cpp:64-123` | 效用行为栈/首命链/任务池 | §2.6 |
| 37 | 08-dwarfcorp | `TaskManagement/Task.cs:9-55`、`TaskManager.cs:63-99,186-313,320-430` | Task/Act/贪心+匈牙利 | §2.6/§3.3 |
| 38 | 08-dwarfcorp | `CreatureAI.cs:185-236`、`DwarfThoughts.cs:58-66`、`DwarfAI.cs:458-528` | 4s 抢占/想法/欠薪罢工 | §3.2/§2.5/§4.7 |
| 39 | 09-goblin-camp | `Include/Goblin/Task/Job.hpp:45-160`、`Source/Task/Job.cpp:64-79,186-225` | Job 前置链/预留/级联 | §3.2 |
| 40 | 09-goblin-camp | `Source/Task/JobManager.cpp:172-249,376-518`、`KuhnMunkres.cpp:19-147` | 20×20 匈牙利匹配 | §3.3 |
| 41 | 09-goblin-camp | `Source/Mechanism/StockManager.cpp:62-128,130-322` | 最低库存自动派单 | §4.7 |
| 42 | 09-goblin-camp | `Source/Mechanism/Stockpile.cpp:456-529,596-645` | 堆区 demand/再平衡 | §3.5 |
| 43 | 10-porcupine | `AtmosphereComponent.cs:21-32,92-176,202-211`、`TemperatureDiffusion.cs:145-271` | 房间气体/内能/温度 | §2.9/§3.10 |
| 44 | 10-porcupine | `Workshop.cs:177-288`、`JobQueue.cs:47-94` | 工坊输入输出槽/三路 JobQueue | §3.6 |
| 45 | 12-mindustry | `BuildingComp.java:1950-2011`、`Consume.java:8-62` | Consume 组合/两级效率 | §3.6 |
| 46 | 12-mindustry | `Universe.java:151-267` | 宏观回合结算 | §4.9 |
| 47 | 14-space-station-14 | `HTNSystem.cs:26,178,342`、`HTNPlanJob.cs:39` | HTN 配额/可挂起 | §2.6 |
| 48 | 14-space-station-14 | `AtmosphereSystem.Processing.cs:620,682,700`、`CCVars.Atmos.cs:123,129` | 时间片预算跨帧状态机 | §4.9 |
| 49 | 18-cataclysm-dda | `horde_entity.h:18-45`、`horde_map.h:39-51`、`overmap.cpp:1559-1658` | 离屏代理/进入气泡物化 | §2.7 |
| 50 | 25-fantasy-map-generator | `src/model/society/names/meanings.ts:163-196`、`toponyms-generator.ts:289-362` | 语义命名两步法 | §4.5 |
| 51 | 25-fantasy-map-generator | `src/model/political/states-generator.ts:456-522,663-842`、`cultures-generator.ts:1870-1947` | 统一 Dijkstra 扩张/外交 | §4.2/§4.4 |
| 52 | 25-fantasy-map-generator | `src/model/society/religions-generator.ts:634-655,952-1014,1486-1523` | 宗教生成/异端/命名 | §4.5 |
| 53 | 25-fantasy-map-generator | `src/model/story/events.ts:248-427` | 事件二分插入/引用维护 | §4.8 |
| 54 | 01-ashfolk | `src/simulation/society/work-planner.ts:38`、`era-work.ts:21`、`jobs/job.ts` | 权重工作/时代/Job 小对象 | §2.6 |
| 55 | 33-zhulu-rebuild | `Scripts/Domain/ChronicleManager.cs:75-129,159-214,223-272` | 编年史分层裁剪 | §4.8 |
| 56 | 33-zhulu-rebuild | `Scripts/Domain/StabilityManager.cs:68-199` | 稳定度目标+惯性+管道 | §4.4 |
| 57 | 33-zhulu-rebuild | `Scripts/Domain/NoHeirResolver.cs:61-167` | 无继承人三结局 | §4.4 |
| 58 | 33-zhulu-rebuild | `Scripts/Domain/WarScoreRules.cs:11-71`、`WarGateway.cs:13-156`、`ZhuluWarService.cs:380-560,958-1176` | 战争网关/分数/结算幂等 | §4.4 |
| 59 | 33-zhulu-rebuild | `Scripts/Domain/KingdomCivilizationService.cs:38-177` | 双体制迟滞自愈 | §4.5 |
| 60 | 33-zhulu-rebuild | `Scripts/Naming/ZhuluChineseNamePatches.cs:13-123` | 权威名/玩家改名捕获 | §4.5 |
| 61 | 32-worldbox-mcp | `docs/game-api-notes.md:15-183` | WorldBox 对象模型（Kingdom/City/Actor 字段） | §1.1/§4.1 |
| 62 | 19-citybound | `cb_simulation/src/economy/households/mod.rs:219-752`、`market/mod.rs:10-233` | 家庭市场搜索/deal_usefulness | §4.7 |

> 说明：上表锚点均转引自 `reports/<id>/ESSENCE.md`、`SUMMARY.md` 或 `REPORT.md` 中已核验的源码位置；本稿未直接打开 `repos/` 复核行号。R1 融合时若需写入蓝图正文，建议由主进程按"符号名 + 路径"再核一次（行号可能随 commit 漂移）。

---

### 结语（给 R1 融合者的一句话）

先做 HC-07/08/09/10/15/18（06 的尺度、组件、事件引擎、死因、LOD），再做 HC-24/25/26/27/32/35（07 的 11 态、JobStep、Reservation、匹配、ops、预算），最后做 HC-37/39/40/41/45/48（08 的价格财政、文化宗教命名、王朝、疆域、宏观 LOD）与 HC-52（横向登记）。每完成一组，跑一次 `ignite_to_realm` 故事回归与 §5.3 基准；任何"为了深度牺牲守恒/确定性"的改动一律否决。

