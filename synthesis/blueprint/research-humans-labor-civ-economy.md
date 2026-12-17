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

<!-- APPEND-2 -->
