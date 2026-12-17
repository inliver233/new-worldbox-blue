# I6 政治模块（`wb_sim::poli`）实现审校报告

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-poli`，分支 `feat/i6-poli`，commit `5fd73ee`（`impl(I6): wb_sim::poli settlement/territory/realm/diplomacy/war/migration minimal modules + benches`），基于 `5362bc0`（`feat/i3-wbsim` sync main）。
> `git diff --stat 5362bc0..5fd73ee`：14 文件 / +7344 −0（`crates/wb_sim/src/poli/{mod,settlement,territory,realm,diplomacy,culture,migration,tests,bench}.rs` 9 文件 7048 行、`crates/wb_sim/results/poli_run{1,2,3}.txt`、`crates/wb_sim/src/lib.rs +7`、`docs/I6_POLI_REPORT.md +211`）。未改 `Cargo.toml`/`Cargo.lock`/`wb_core`/`wb_api`/`wb_data`/`wb_world`/`wb_path`/既有 `wb_sim` 模块。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（§2.2 C-02/SYS-0065/0069/006A/006B/006C/006D/006E/006F/0070/0071/0077、§2.4 HASH-01、§3 C-03/ID-01/02、§4.2/§4.3 C-04/STG-7、BUD-CYC、§6.2 T-07/T-18）、草案 `08-文明经济与政权.md`（§0.2、§1、§4、§5、§6、§8、§9、§10、§12、§13）、`docs/I6_POLI_REPORT.md` 与主进程任务书。
> 审校方式：只读审查全部源码/测试/基准/报告；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（`CARGO_TARGET_DIR=E:\rust\target-review-poli`）；用 `git archive 5fd73ee` 复制到 `E:/rust/review-poli-copy` 复跑 release 基准（基线 profile 与 `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true` 两种）；把 `5fd73ee` 的文件叠加到 `main`（`a7c7d46`）副本 `E:/rust/review-poli-merge` 做「合并后」fmt/clippy/test/基准验证；在 `E:/rust/review-poli-copy2` 追加探针测试复现疑似战争缺陷与 10k tick 覆盖统计。**未修改 game 仓库或 worktree 任何文件、未做 git 写操作、未访问 `repos/`**；复核后 worktree `git status --short` 为空。
> 环境：rustc/cargo 1.100.1（Win11 x86_64，Intel64 Family 6 Model 154 / 20 逻辑核）；未写 C 盘。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）；无 P0；1 条 P1 代码缺陷（合并前建议修复）+ 1 条 P1 合并门禁（合并后按 main profile 复测基准并更新报告）。**

模块本身是克制的最小真实切片：周期/系统编号与 R0 C-02 一致、随机全部走 `wb_core::rng::stream` 固定 salt、领土冲突裁决全序确定、Relation/Treaty/战争/迁徙/文化信仰占位与 08 章主体对齐、偏差多数已在报告 §7/§8 披露；门禁全绿（fmt 0、clippy 0、workspace 测试 0 failed，`wb_sim` 105 passed + 1 ignored，其中 `poli` 40 tests），零外部依赖、`#![forbid(unsafe_code)]`、默认路径无 panic。基准数字可复现，512² 全量重算超 BUD-CYC 如实披露。

**P1-1（逻辑/状态完整性问题）**：`PoliWorld::cycle_war` 在 tick 开始时快照未结算战争列表，循环中某场战争的吞并会经 `on_realm_collapsed` 把同一政权参与的其他战争置为 `Settled`，但循环体不再检查实时阶段，会把已结算战争**复活为 `Active`** 并对其输出幻影 `BorderClash`（已用独立探针复现：`war1=(Settled,1)`、`war2=(Active,1,Some(Tick(0)))` 且 `r2_live=false` 后仍对 `WarId(2)` 输出 `BorderClash`）。确定性不受影响，但会产生错误状态与事件，后续周期还可能对已灭政权重复 `WarAnnexed`/`TruceSigned`。

**P1-2（合并门禁，非代码缺陷）**：分支基于 `5362bc0`，其根 `Cargo.toml` 尚无 main（`a7c7d46`）为 `wb_sim` 启用的 `[profile.release.package.wb_sim] overflow-checks = true`（D-10 要求以该 profile 复测）。本审校已在含 main Cargo.toml 的合并副本上以 release 复测：数字与报告范围一致（0.26–0.36 / 0.83–0.88 / 3.21–5.90 ms；外交 5.71 µs；生命周期 0.800 µs/tick；events=539），风险低，但合入 main 后仍须重跑 `POLI_BENCH_RUN=1..3` 并更新 `docs/I6_POLI_REPORT.md` §4/§6 与 `results/poli_run*.txt`，并在报告注明 profile。

P2×14（见 §6）：`lib.rs +14` 应为 `+7`、run2/3 倍率上限 2.56× 而非 2.2×、`Settlement.realm` 与 08 章 `civil` 命名、建国六条件/并入条件简化未入 open 清单、Colony 无目的仍抽走 10% 人口入 homeless、攻方归零不触发吞并（守方单边可吞并）、附庸可向宗主宣战/`TruceActive` 错误名复用/旧条约残留、编年史把 Alliance 记为 RealmJoin、Vassal 记为 Annexed、`state_hash` 遗漏项与缺跨进程金值、公开可变状态下的溢出/校验绕过（overflow-checks 开启后成 panic）、`convert_faith` 返回旧信仰未注明、`found_settlement` 事件人口未夹取、`recompute` 静默跳过越界种子与 `TerritoryField::new` 死守卫、`arrive_due` 未用参数/`where_of` 粗粒度与 i6-life 命名不一致、大场景性能边界与提交信息等。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 08 章 / R0 v0.3.1 一致性 | 7.5 | 最小切片与周期/系统/裁决/条约/占位一致；T-18 遵守、T-07 未实现但披露；P1-1 战争缺陷；若干简化未列入 open。 |
| 2. 确定性（DetL1） | 9.0 | 全部随机经 `stream(seed, SystemId::*, entity, tick, SALT_*)`；BTreeMap/排序 Vec；无浮点/墙钟；双实例 10,000 tick 全等；跨进程 events=539 复现。 |
| 3. 基准、预算与诚实性 | 8.8 | 数字可复现（含合并 profile）；512² 全量超 BUD-CYC 如实披露 open-5；未注明 profile（P1-2）；两处小数字不实。 |
| 4. 测试 / 安全 / 依赖 / 报告 | 8.3 | 40 条测试扎实；零外部依赖、forbid unsafe；缺多战同周期崩溃用例；overflow-checks 下任意公开输入可溢出；报告基本诚实。 |
| 5. 可合并性 | 9.2 | 唯一文本冲突 `crates/wb_sim/src/lib.rs`；合并副本 fmt/clippy/test/基准全过；列出与在飞分支（econ/ai/life）的语义重叠与顺序建议。 |
| **总评** | **8.5 / 10** | 修复 P1-1（约 3–5 行 + 回归测试）后合入；合并后按 main profile 复测基准并更新报告。 |

| 检查项 | 结论 |
|---|---|
| 1. `poli/**` 与 08 章 / R0 v0.3.1 | **PARTIAL**（最小切片内 PASS；战争 P1-1；T-07 未实现已披露） |
| 2. 确定性 | **PASS**（附 P2） |
| 3. 基准与预算诚实性 | **PASS**（附 P1-2 合并复测门禁 + P2） |
| 4. 40 测试质量 / 安全 / 零依赖 / 无 panic / 报告 open | **PASS**（附 P2） |
| 5. 可合并性 | **PASS**（唯一冲突 `lib.rs`；合并副本已验证可编译过测） |

---

## 1. 检查项 1：`crates/wb_sim/src/poli/**` 与 08 章 / R0 v0.3.1 一致性 — **PARTIAL**

### 1.1 模块、`SystemId` 与周期对照（R0 C-02 §2.2）

`poli/mod.rs:5-12`、`poli/mod.rs:353-455`（`PoliConfig::default`）、`poli/mod.rs:938-989`（`step` 固定顺序）逐一核对：

| R0 行 | `SystemId` | 默认周期 | 实现 | 周期字段 | 结论 |
|---|---|---:|---|---|---|
| `C-02/SYS-0065` | `SETTLEMENT` 0x0065 | 16 | `cycle_settlements`（`mod.rs:1318-1347`） | `settlement_period=16` | ✓ |
| `C-02/SYS-0069` | `REALM` 0x0069 | 40 | `cycle_realm`（`mod.rs:1415-1470`） | `realm_period=40` | ✓ |
| `C-02/SYS-006A` | `DIPLOMACY` 0x006A | 40 | `cycle_diplomacy`（`mod.rs:1527-1608`） | `diplomacy_period=40` | ✓ |
| `C-02/SYS-006B` | `WAR` 0x006B | 40 | `cycle_war`（`mod.rs:1618-1681`） | `war_period=40` | ✓（周期）/ 逻辑缺陷 P1-1 |
| `C-02/SYS-006C` | `TERRITORY` 0x006C | 16 | `recompute_territory_if_dirty`（`mod.rs:1408-1412`） | `territory_period=16` | ✓ |
| `C-02/SYS-006D` | `CULTURE` 0x006D | 40 | `cycle_culture`（`mod.rs:1748-1792`） | `culture_period=40` | ✓ |
| `C-02/SYS-006E` | `FAITH` 0x006E | 40 | **不结算**（owner=21；只读投影 `culture.rs:223-294`） | — | ✓ 遵守 R0-DEC-06 |
| `C-02/SYS-006F` | `TREATY` 0x006F | 40 | `cycle_treaty` → `expire_treaties`（`diplomacy.rs:501-534`） | `treaty_period=40` | ✓ |
| `C-02/SYS-0070` | `REALM_JOIN` 0x0070 | 40 | `cycle_realm_join`（`mod.rs:1473-1517`） | `realm_join_period=40` | ✓ |
| `C-02/SYS-0071` | `TAX` 0x0071 | 40 | **未实现**（`Realm.treasury` 占位，`realm.rs:13-14,57`） | — | PARTIAL（open-3；T-07 见 §1.7） |
| `C-02/SYS-0077` | `MIGRATION` 0x0077 | 100 | `cycle_migration` / `arrive_migrations`（`mod.rs:1795-1908`） | `migration_period=100` | ✓ |
| 子节拍 | 扩张 / 收缩 | 100 / 400 | `expand_influence` / `retract_influence`（`mod.rs:1349-1373`） | `expand_period=100` / `retract_period=400` | ✓ |

`step()` 顺序：聚落 → 扩张 → 收缩 → 领土重算 → 建国 → 并入 → 条约到期 → 外交 → 战争 → 文化 → 迁徙（`mod.rs:952-986`），条约到期先于外交/战争避免过期停战阻塞同日宣战，合理。`config_periods_match_freq_table`（`tests.rs:1472-1504`）对 `FREQ_TABLE` 的 9 个系统逐项断言周期一致。

### 1.2 Settlement / Realm 字段（08 §1.1 / §5.3）

- `Settlement`（`settlement.rs:87-114`）：`id/name_idx/center/population/realm/culture/faith/resource_ref/founded/radius/target_radius/pressure_permille/abandoned_at`。08 §1.1 的 `storehouse/sites/jobs/roles/stock_policy/market/faith_state/famine/derived` 全部未做（归 06/07/econ，报告 §2/§7 已披露）；`SettlementTier` 阈值 60/300/1500（`settlement.rs:41-66`）与 08 §1.2 一致；`target_radius_for_pop = clamp(2 + isqrt(pop)/8, 1, 12)`（`settlement.rs:31-37`）为占位已披露。
- `Realm`（`realm.rs:44-63`）：`id/name_idx/capital/color_idx/culture/faith/treasury/founded/collapsed_at`。08 §5.3 的 `dynasty/rank/government/stability/tax_policy/state_faith/state_culture/language/inheritance/regent/overlord/vassals/war_weariness` 均未做（任务范围外，报告 §2 未逐项列但 open 已概括）。
- **P2-2**：08 §1.1/§5.2 把聚落归属字段叫 `civil: Option<RealmId>`；实现命名为 `Settlement.realm`（`settlement.rs:97`），报告 §7/§8 未提及该改名。后续存档段 16B/面板/09–12 集成前应统一（或登记为有意别名）。
- 独立营地 `realm = None` 可长期存在（`tests.rs:2043-2100` `independent_camp_stays_independent_2000_ticks`），符合 08 不变量 I4。

### 1.3 `TerritoryField` 最简（08 §10 最简版；任务书要求）

- `ProminenceCell { settlement: u16, influence: u16 }`（`territory.rs:31-37`）、行主序粗格数组（`territory.rs:84-108`）、争用哨兵 `CONTESTED_SENTINEL = u16::MAX`（`territory.rs:28`）、聚落原始 ID 上限 `65534`（`settlement.rs:19-20`）。
- 影响力公式 `(r+1−d) × (1000+strength) / (r+1)`（`territory.rs:225-227`），距离曼哈顿；冲突裁决 `(prominence desc, settlement_id asc)` 全序（`territory.rs:228-237`），**与种子遍历顺序无关**，已由 `territory_recompute_deterministic_and_order_independent`（`tests.rs:52-103`）、`territory_conflict_prefers_higher_prominence`（`tests.rs:105-137`）、`territory_conflict_tie_prefers_smaller_id`（`tests.rs:139-188`）验证。
- 扩张/收缩：`radius < target_radius` 每 100 tick +1，`>` 每 400 tick −1（`mod.rs:1349-1373`），初始半径 1（`settlement.rs:202`）；`territory_dirty` 时按 `TERRITORY`(16) 重算（`mod.rs:961-963,1408-1412`）。`tests.rs:213-249` 验证 100 tick 扩张、目标上限、人口下降收缩与周期驱动。
- 报告与 08 §10 差异（181 桶 Dijkstra、暖层 `TerritoryChunk.settlement_owner`、热层 `Chunk.owner`、稀疏 `ProminenceCell` 多政体份额）在 `territory.rs:17-20`、报告 open-5 如实披露。
- **P2-12**：`TerritoryField::recompute` 对 `settlement == 0` 或 `> MAX_CELL_SETTLEMENT_ID` 的种子**静默跳过**（`territory.rs:187-189`），与报告 §2「越界写入返回 `PoliError::IdOutOfRange`，绝不静默截断」的表述只在 `SettlementStore::found/found_with_id` 成立（`settlement.rs:166-168,182-184`），`recompute` 本身无错误返回；建议报告注明「创建期校验、重算期跳过」。另 `TerritoryField::new` 的 `width*height > u32::MAX` 守卫为死代码（两个 `u16` 乘积最大 4,294,836,225 < 4,294,967,295，`territory.rs:98-101`），`65535×65535` 会尝试分配约 17 GB（`Vec` 分配失败 abort）；建议加上限或注明。

### 1.4 外交 / 条约 / 战争（08 §6 / §8 / §9.1）

- `Relation { kind, opinion, since_tick, treaty_until }`（`diplomacy.rs:79-100`）严格 4 字段；`RelationKind::{Peace, War, Alliance, Truce, Vassal}`（`diplomacy.rs:49-62`），`code()` 0..=4（已发布不可改，写法合理）。缺省返回 `Peace/0/since=0/treaty_until=None`（`diplomacy.rs:208-216`）。稀疏键 `(min,max)` 升序 `BTreeMap`（`diplomacy.rs:179-186`）。
- 好感：夹 `[-100,100]`（`diplomacy.rs:172-175`）、向 0 衰减（`:267-287`）、接壤摩擦每对每周期 −10（`mod.rs:1533-1552`）、宣战 −50（`:319-320`）、停战 +10（`:470-471`）、同盟 +30 且需好感 ≥30、禁止在战（`:401-451`）、吞并 −100（`:647-664`）——与 08 §6 表一致。
- 战争最小效果：单轮 `att_roll/def_roll = 80 + below(41)`，胜/败损失 `power/12` 与 `power/6`（`mod.rs:1638-1649`）；`war_max_ticks=2000` 或任一方 `< 3` → `Truce`，`truce_ticks=520`（`mod.rs:1630-1637,1683-1702`）；`new_def == 0 && new_att >= 3` → 吞并（败方全部存活聚落改属胜方、败方 `RealmCollapsed{cause: AnnexedBy}`、清外交，`mod.rs:1704-1745`）。
- Treaty 到期：`expire_treaties` 在 `until <= tick` 时把关系（仍为该 kind 且 `treaty_until` 一致）置 `Peace`、输出 `TreatyExpired`（`diplomacy.rs:501-534`），`TREATY`(40) 周期调用。Vassal 条约 `until=None` 无限期；禁止链式附庸（`diplomacy.rs:553-559`，`tests.rs:1134-1213`）。
- 政权灭亡清理 `on_realm_collapsed`（`diplomacy.rs:669-701`）：未结战争置 `Settled`、限时条约移除并输出 `TreatyExpired`、附庸链移除、活表关系条目删除（`final_opinions` 归档未实现，open-4 已列）。
- **P1-1（战争结算缺实时阶段复核）**：`cycle_war` 先快照未结算 war id（`mod.rs:1620-1625`），循环内 `let Some(war) = self.diplomacy.war(wid).cloned()`（`:1627-1629`）后**不再检查 `war.phase` 或双方政权存活**；若前一场战争在本轮吞并了同一政权的另一场战争的对手，`on_realm_collapsed` 已把后一场战争置 `Settled`（`diplomacy.rs:672-677`），但循环仍会对其计算冲突、把 `war_mut.phase` 写回 `Active`（`mod.rs:1654-1660`）、输出幻影 `BorderClash`（`:1662-1673`），并在满足条件时进入 `finish_war_annex`/`finish_war_truce`（`:1674-1678`；`finish_war_*` 只从克隆的旧 phase 判断，`mod.rs:1687,1708` 无法拦住），可能对已灭政权再次 `collapse`/`sign_truce` 并重复 `WarAnnexed`/`TruceSigned`。
  - 独立复现（`E:/rust/review-poli-copy2` 追加探针 `review_probe_cycle_war_rechecks_settled`；r1/r2/r3 各 100 聚落兵力，W1=r1 vs r2 (100,5)、W2=r3 vs r2 (100,100)，同 tick `cycle_war()`）：
    `PROBE war1=(Settled, 1) war2=(Active, 1, Some(Tick(0))) clashes_w2=1 annexed_w2=0 truces_w2=0 r2_live=false`，事件流在 `WarAnnexed { war: WarId(1) … }` 之后仍出现 `BorderClash { war: WarId(2), attacker: RealmId(3), defender: RealmId(2), … }`（r2 已灭亡）。`war2` 处于 `Active` 且 `settled_at=Some(0)` 的自相矛盾状态。
  - 影响：状态/事件完整性错误（确定性不受影响）；默认 10,000 tick 脚本（16 聚落/4 政权→6 政权、8 场战争）未必触发终态不一致，但多战线吞并可复现。
  - 修法：`cycle_war` 取到 `war` 后立即 `if war.phase == WarPhase::Settled { continue; }`（或在 `war_mut` 更新前再判一次 `w.phase`），并在冲突前确认 `realms.is_live(attacker) && realms.is_live(defender)`（不满足则直接 `finish_war_truce` 或在 `on_realm_collapsed` 已清理的前提下跳过）；补回归测试（同一政权同时两场战争、一场吞并）。
- **P2-6**：外交表边界：`declare_war`（`diplomacy.rs:290-351`）不阻止附庸向宗主/任何一方宣战（08 §6「附庸不能主动宣战」；open-4 仅笼统提「宣战硬过滤未实现」）；同盟的 `treaty_until` 拦截复用了 `PoliError::TruceActive`（`diplomacy.rs:310-315`，文案「truce between … lasts until …」语义不准）；`declare_war`/`sign_alliance`/`make_vassal` 覆盖关系时不移除旧条约条目（例如过期未到 `TREATY` 周期即宣战，或 Truce 期内缔结附庸），会在到期时发出已失效 kind 的 `TreatyExpired`（`diplomacy.rs:317-322,423-440,560-578`），属小型账本残留。
- **P2-5**：吞并只由**守方**归零触发（`mod.rs:1674-1675` `new_def == 0 && new_att >= 3`）；攻方归零只会落入 `new_att < 3` 的停战分支（`:1676`）。08 §8.3「守方大胜同样结算」在最小版缺失且报告 open-6 仅写「`Annex` 仅由兵力归零触发」，未点明单边性。10k 探针中确有 `war id=4 attacker_strength=0/defender_strength=147` 以 Truce 收场的实例。
- **P2-7**：`chronicle_for`（`mod.rs:825-833`）把 `TreatySigned{Alliance}` 映射为 `ChronicleKind::RealmJoin`、`Vassal` 映射为 `Annexed`（`ChronicleKind` 无 Alliance/Vassal 变体），占位会被误读为「并入/吞并」；22 章/08 §9.3 前须补真实 kind 或改映射。

### 1.5 文化 / 信仰 id 归属占位（08 §4；R0-DEC-06）

- `CultureId(pub u16)` 本地新类型 `0=未归属`（`culture.rs:28-48`）；`FaithId` 复用 `wb_api::ids::FaithId(u16)`（`culture.rs:14`、`poli/mod.rs:45`）；`WarId(u64)`/`TreatyId(u64)` 本地新类型（`diplomacy.rs:38-46`）。报告 open-2 准确：`wb_core::ids`/`wb_api::ids` 均未登记 `CultureId/WarId/TreatyId`（已核对 `crates/wb_core/src/ids.rs`：`SettlementId`/`RealmId` 等 13 域；`crates/wb_api/src/ids.rs:13-16,75` 仅 `FaithId` 等补充 ID，且有 `TODO(v0.3)` 注释）。需主进程决定是否登记 C-03/ID-02 并补段 6 高水位。
- `CultureRegistry`/`FaithRegistry` 各上限 64、单调 ID（`culture.rs:80-104,160-184`）；`Faith.fervor` 夹 `[0,1000]`；`cycle_culture` 仅把政权主流文化按 20‰ 抽签扩散给成员聚落（`mod.rs:1748-1792`），不写信仰。
- 信仰只读投影 `FaithProjection`/`FaithProjectionView`（`culture.rs:212-294`）：`settlement_faith`/`faith_majority`/`realm_majority_faith`（按聚落人口加权、并列取 `FaithId` 最小）/`faith_state`（`favor` 只含 majority 0 值、`last_ritual=None`）。**未消费 `SystemId::FAITH` 流、未持有持久 `FaithState`、未在 `step()` 中执行 `FAITH` 结算**，符合「信仰结算 owner=21、08 只读指针」；报告 open-6 已列完整信仰系统待 21 章。
- **P2-10**：`convert_faith` 返回 `Ok(from)`（旧信仰，`mod.rs:1210-1247`，测试 `tests.rs:1577-1578` 亦断言返回旧值），文档注释未说明返回值语义；`convert_faith` 名称易被误读为返回新信仰，建议注明或改返回 `FaithId`（新）并同步测试。
- 文化与信仰字段以聚落/政权指針存（`Settlement.culture/faith`、`Realm.culture/faith`），与 08 §4「个体是唯一事实、聚落取众数」为占位关系，报告 §7/§8 已披露。

### 1.6 迁徙 / 难民占位（08 §1.3；R0 C-02/SYS-0077）

- `MigrationKind::{Colony, Chain, Refugee, Nomad, Exodus}` 五类齐备（`migration.rs:23-50`），本版只触发 `Colony`/`Refugee`；`TransitPhase::{InTransit, Arrived}`；`MigrantWhere::{AtSettlement, InTransit(group), Homeless}`（`migration.rs:61-70`）；`InTransitGroup`（`migration.rs:73-91`）；在途时长默认 50 tick（`PoliConfig`）。
- `cycle_migration`（`mod.rs:1795-1863`）：先 `arrive_migrations`，再逐存活聚落（升序）按 `stream(MIGRATION, sid, tick, SALT_MIGRATION_ROLL)` 一次抽签决定 Refugee（政权在战且 < `war_refugee_permille`）或 Colony（`pressure >= migration_pressure_permille` 且 < `migration_permille`）；人数 `(pop/10).max(1).min(pop-1)`；出发即扣源人口、压力减半、写 `InTransitGroup`、输出 `MigrationStarted` + `LifeEvent::Migrated`；`arrive_due`（`migration.rs:169-211`）对 `arrive_tick <= tick` 的群体（按 ID 升序）把人数计入存活目的聚落并输出 `MigrationArrived`，否则累加 `homeless_total`。`tests.rs:1666-1838` 三条测试覆盖压力殖民→抵达、战争难民→安全聚落、未触发与 homeless。
- **P2-4**：`Colony` 迁徙在 `pick_migration_target` 返回 `None` 时（例如单聚落世界）仍把 10% 人口抽走并最终记入 `homeless_total`（`mod.rs:1832-1841`，测试 `tests.rs:1814-1824` 将其固化为期望行为）。首页蓝图 `Colony` 是「政权拓荒到候选新镇址」，无候选时应不迁或另立难民语义；建议对 `Colony` 在 `dest.is_none()` 时跳过（或报告 open-3 明确该占位语义）。
- **P2-13**：`arrive_due` 接收 `life_events: &mut Vec<LifeEvent>` 却 `let _ = life_events;`（`migration.rs:174,209`），抵达无 `LifeEvent`（仅在出发发）；`where_of`（`migration.rs:241-250`）只要存在任一从该聚落出发的在途群就返回 `InTransit(min id)`，无个体语义。`MigrantWhere` 与在飞分支 `feat/i6-life` 的 `life::roster::Where`+`Presence::{Settled,InTransit,Homeless}`（`life/roster.rs:67,104-106`）形状不一致，集成时需映射。
- **P2-14（性能边界）**：`pick_migration_target` 最坏 O(S²)，且 Refugee 过滤对每个候选聚落调用 `diplomacy.realm_at_war`（全表扫描 O(R²) 关系，`diplomacy.rs:237-242`、`mod.rs:1882-1886`），在 1024 聚落/64 政权时可退化为 O(S²R²)；`territory.borders()` 每外交周期 O(cells)。基准[4] 仅 64 聚落/8 政权/128² 且扩张在 tick 200 后静止，未压这些路径，建议后续补压力场景。

### 1.7 T-18 与 T-07

- **T-18（省份/城邦联盟/党派/政策首版不做）— 遵守**：代码中无 `Province`/`League`/`Faction`/`Policy`；`RelationKind::Alliance` 是 08 §6 的**外交同盟**（非城邦联盟 `League`）；无省界/党派字段，`TerritoryField` 为粗格最小版。报告 §0/§7 与模块文档一致。
- **T-07（T3 税入主线，owner 08 `TAX`/0x0071 周期 40）— PARTIAL（本任务未实现，已披露）**：`poli` 未实现 `TAX`、未消费 `SystemId::TAX` 流、`Realm.treasury` 恒 0 占位（`realm.rs:13-14,57`；报告 §3.1 表、open-3）。这**没有越权**（未在别处伪造税/国库单写者），但 T-07 的「税入主线」在 `poli` 仍未落地。注意在飞分支 `feat/i6-econ`（`c9ecdd7`）已在 `wb_sim::econ` 实现 T3-lite 税/国库/稳定度（`TAX` 0x0071）且用 `econ::Settlement` 自带 `stability/tax_rate/treasury` 类账；合并后必须由主进程裁决 `Realm.treasury`（`poli`）与 `econ` 国库的**单一写者**（08 章 owner），避免两份账。

### 1.8 其他与 08 章的简化/偏差（报告已披露 vs 未披露）

已披露：Relation 离散态（08 §6 显示档应为 opinions+条约派生；报告 §2 行 48）、事件为本地 `PoliEvent`/`PoliEventKind`/`ChronicleEntry`/`LifeEvent` 占位（§7；未写 `wb_api`）、无 `OpinionDelta` 日志（open-4）、无 `CasusBelli`/议案/联姻/同盟参战/附庸朝贡（open-4）、无迁都事件（open-4）、编年史占位（open-7）、未接 `Scheduler`/`TimeWheel`（open-8）、`Declared→Active` 无独立事件（open-9）、ID 宽度（open-1）、ID 登记（open-2）、econ/TAX 集成（open-3）、完整领土（open-5）、完整文化/信仰/战斗/围城/分数（open-6）。

未在 open 清单明确列出：
- **P2-3**：08 §5.1 建国六条件（交流/共同工程/余粮/支持者 ≥12/治理能力/时运）被简化为「独立 + 人口 ≥60 + 年龄 ≥400 + 1/denom 抽签」（`mod.rs:1415-1470`）；08 §5.2 并入条件（贸易或同文化 + 陆路成本 ≤60 + below(2)）被简化为「曼哈顿距离 ≤24 + 500‰」（`mod.rs:1473-1517`）。常量表 §3.1 给出了规则，但 open 清单应登记为待 08 §5 完整实现。
- 08 §5.6 继承法/摄政/危机（未实现）、§5.4/§5.5 忠诚/稳定度（未实现，依赖 TAX）未逐条列 open（可归入 open-3/4 概括）。
- 08 §9.1 灭亡归档 `RealmArchive.final_opinions`（open-4 已提）。

### 1.9 ID 宽度 / 登记（open-1/open-2 准确性）

- `wb_core::ids`：`SettlementId`/`RealmId` 均为 `pub struct … (pub u64)`（`crates/wb_core/src/ids.rs:24-29,193,200`），注释写明值域约定 `<= u32::MAX`；08 §0.2 写 `u32`。报告 open-1 描述准确。领土 `ProminenceCell` 以 `u16` 原始 ID 编码并校验 `<= 65534`，`found_with_id` 拒绝 0/超界/重复，**不静默截断**（创建路径成立；见 P2-12 重算路径）。
- `FaithId` 复用 `wb_api::ids::FaithId` ✓；`CultureId/WarId/TreatyId` 未登记，报告 open-2 准确，建议主进程在合入后同步决定提升到 `wb_core::ids` 并补段 6 高水位（否则存档段 6 的高水位清单缺这 3 域）。

---

## 2. 检查项 2：确定性 — **PASS**（附 P2）

- **随机流**：全模块仅 8 个调用点，全部 `wb_core::rng::stream(seed, SystemId::*, entity, tick, SALT_*)`（`poli/mod.rs:92-107` 固定 salt 常量；`wb_core::rng::stream` 签名 `(WorldSeed, SystemId, u64, Tick, u64)` 已核对 `crates/wb_core/src/rng.rs:295-303`，main 未改动）：

| 调用点 | SystemId | entity | salt | 行 |
|---|---|---|---|---|
| `cycle_settlements` | `SETTLEMENT` | `sid.raw()` | `SALT_SETTLEMENT_GROWTH` | `mod.rs:1333-1340` |
| `recompute_territory` | `TERRITORY` | `s.id.raw()` | `SALT_TERRITORY_STRENGTH` | `mod.rs:1386-1393` |
| `cycle_realm` | `REALM` | `sid.raw()` | `SALT_FOUND_REALM` | `mod.rs:1437-1444` |
| `cycle_realm_join` | `REALM_JOIN` | `sid.raw()` | `SALT_REALM_JOIN_ROLL` | `mod.rs:1501-1508` |
| `cycle_diplomacy` | `DIPLOMACY` | `pair_entity(a,b)`（对称、顺序无关） | `SALT_DIPLOMACY_WAR_ROLL` | `mod.rs:1576-1583` |
| `cycle_war` | `WAR` | `wid`（战争 ID） | `SALT_WAR_BATTLE`（同一流顺序抽 2 次） | `mod.rs:1638-1640` |
| `cycle_culture` | `CULTURE` | `sid.raw()` | `SALT_CULTURE_SPREAD` | `mod.rs:1769-1776` |
| `cycle_migration` | `MIGRATION` | `sid.raw()` | `SALT_MIGRATION_ROLL` | `mod.rs:1814-1821` |

任务要求的 6 个流（SETTLEMENT/REALM/DIPLOMACY/WAR/TERRITORY/MIGRATION）全部接入；`FAITH` 未消耗（合规）；`TREATY`/`ECONOMY` 未使用随机（纯确定）。每次调用只消耗该实体自己的流，salt 为固定标签而非计数器（满足 HASH-01 §2.4「salt 固定标签」「先判条件后取随机」的意图）。
- **遍历顺序**：全部 `BTreeMap`/`BTreeSet` 与升序 `Vec`（`settlements.live()`、`realms.live()`、`wars()`、`relations()`、`borders()` 按 `(lo,hi)` 排序）；无 `HashMap`/`HashSet`；`recompute` 冲突裁决全序；`nearest_realm_capital` 同距取小 `RealmId`（`realm.rs:502-505`）；`succession` 按 `(pop desc, id asc)`（`realm.rs:337-342`）；`cycle_diplomacy` 邻接对升序、政权对按 live_ids 升序嵌套（`mod.rs:1534-1563`）；`cycle_war` 战争 ID 升序；`pick_migration_target` 按 `(distance asc, id asc)`（`mod.rs:1887-1889`）。
- **无浮点 / 墙钟**：`grep f32|f64|Instant|SystemTime|HashMap|HashSet` 于非测试/非 bench 源码 0 命中（`Instant` 只在 `cfg(test)` 的 `poli/bench.rs:10`，用于计时）。`overflow` 语义见 P2-9。
- **双实例 10,000 tick**：`tests.rs:1874-1905` 构造 16 聚落/4 政权（2 文化/2 信仰）脚本世界，分 4×2500 tick 推进，逐段断言 `tick`、`state_hash`、事件全长与逐事件、编年史、`life_events` 全等；并断言 `chronicle.len() > 10` 与异种子哈希分叉。本审校探针统计该 10k 运行实际发生了：16 `SettlementFounded`、6 `RealmFounded`、10 `RealmJoin`、5 `RealmCollapsed`、8 `WarDeclared`、35 `BorderClash`、3 `TruceSigned`、5 `WarAnnexed`、3 `TreatyExpired`、8 `CultureSpread`、47 `MigrationStarted`/38 `MigrationArrived`、→ 末态 16 活聚落/1 活政权/6 总政权，184 事件/138 编年史条——测试非平凡，覆盖建国/并入/灭国/战争/条约/文化/迁徙全链路。
- **跨进程**：`POLI_BENCH_RUN=1..3` 三次提交文件与本审校 3 次独立 release 进程（基线、`CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true`、合并副本）均 `events_per_run=539`、`visited/assigned/contested/border` 计数逐项一致；不同进程同键同值成立。
- **P2-8**：`state_hash`（`mod.rs:1920-2016`）覆盖聚落/政权/领土/关系/战争/条约/附庸/文化/信仰/在途群/迁徙计数/`events.len()`，但未覆盖 `config`、各表 `next_id` 高水位（`SettlementStore/RealmStore/CultureRegistry/FaithRegistry` 私有 `next_id`、`next_war_id/next_treaty_id`）、`territory_dirty`、`territory.stats`、`chronicle`、`life_events`；虽文档注明「仅测试与诊断」，仍建议补 `next_id`/`config` 或改名为 `debug_hash`。另外双实例测试在同进程内互不干扰地运行（无全局态，可信），但若能在 `results/` 落一份跨进程金值哈希（而非仅事件数）会更硬。`events.len()` 进哈希使 `clear_events`/`drain_events` 时点影响哈希值，测试内部自洽但不宜当持久世界哈希。

---

## 3. 检查项 3：基准、预算与诚实性 — **PASS**（附 P1-2 合并复测 + P2）

### 3.1 独立复测（release；`POLI_BENCH_RUN=…cargo test --release -p wb_sim --lib poli::bench -- --ignored --nocapture`；3 次重复取中位）

| 项 | 提交 `poli_run1..3` 范围（报告值） | 本审校基线（无 OC） | 本审校 `OVERFLOW_CHECKS=true`（wb_sim 等全开） | 本审校合并 main Cargo.toml 副本 |
|---|---:|---:|---:|---:|
| 领土 128² / 64·256·1024 聚落 | 0.211–0.243 ms（run2/3 0.319–0.421） | 0.220–0.239 ms | 0.196–0.220 ms | 0.262–0.363 ms |
| 领土 256² | 0.831–0.866 ms（run2/3 1.296–1.613） | 0.889–0.917 ms | 0.752–0.794 ms | 0.825–0.879 ms |
| 领土 512² | 3.349–3.470 ms（run2/3 4.937–7.193） | 3.398–3.786 ms | 3.043–5.411 ms | 3.208–5.898 ms |
| 外交 64 政权 2016 对 decay+scan | 5.311 µs（run2/3 7.986/8.554） | 5.425 µs | 5.155 µs | 5.710 µs |
| 关系查询 | 73.36 ns（run2/3 96.71/96.57） | 73.93 ns | 71.88 ns | 75.39 ns |
| 宣战+停战+到期 | 0.203 µs（run2/3 0.323/0.350） | 0.204 µs | 0.210 µs | 0.202 µs |
| 政权生命周期 op | 1.128 µs（run2/3 2.403/1.955） | 1.157 µs | 1.216 µs | 1.151 µs |
| `nearest_realm_capital` 1024×64 | 662.0 µs（run2/3 1692.7/1095.6） | 2136.0 µs（同机并发编译噪声，三rep 1014–2834） | 666.7 µs | 703.4 µs |
| `PoliWorld` 10k tick（128²/64 聚落/8 政权） | 0.655 µs/tick（run2/3 1.077/1.004），events 539 | 1.443 µs/tick（首 rep 48.6 ms 冷启动，中位 14.4 ms），events 539 | 0.605 µs/tick，events 539 | 0.800 µs/tick，events 539 |
| `visited` 计数 | 33056–36296 / 128155–146856 / 504653–552816 | 逐项一致 | 逐项一致 | 逐项一致 |

结论：**提交数字可复现**（量级与波动范围吻合；本机为高并发编译环境故有噪声，其中 `nearest_realm_capital` 基线被并发拖高，空闲的 OC/合并两次均落在 662–703 µs，与提交 run1 一致）。`measured profile`（是否开 overflow-checks）对数字影响在噪声内（合并副本 wb_sim 开启 OC 后仍 0.26–0.36 / 0.83–0.88 / 3.21–5.90 ms；5.71 µs；0.800 µs/tick），因此 P1-2 属流程门禁而非数值风险。

### 3.2 预算口径与诚实性

- 报告 §4 引用的 `C-04/BUD-CYC`「1024² 常规 0.20 ms / 峰值 0.30 ms」与 `C-04/STG-7`（512² 峰值 0.18、1024² 常规 0.20、1024² 峰值 0.30、2048² 峰值 0.70 ms）一致（`CONTRACTS-R0.md:659,704`）；bench 输出 `% of 200 us regular BUD-CYC` 计算正确（0.655/200=0.33%、1.077→0.54%、1.004→0.50%）。
- **512² 全量重算超预算的诚实性**：报告 §4（`docs/I6_POLI_REPORT.md:149-150`）明确写「512² 若每 16 tick 全量重算约 209–450 µs/tick，会超 `BUD-CYC` 常规 200 µs——因此 512² 及以上正式版需要 08 §10.2 局部重算 + 181 桶 Dijkstra（或降低全量重算频率），已列入 open-5」，open-5 再次列明；**未声称达标**，诚实。按同数据外推，1024² 全量重算约为 512² 的 4 倍（~0.8–1.8 ms/tick @16），同样超预算，方向一致。128²/256² 每 16 tick 全量约 13–26 / 52–101 µs/tick，在 200 µs 内（报告 13–101 µs 正确）。
- 生命周期基准（bench[4]）口径注意：128²、64 聚落、8 政权、默认配置，且 `build_lifecycle_world` 中人口 80–150 → 目标半径 3，tick 200 后半径稳定、`territory_dirty` 基本不再置位，因此 0.655 µs/tick 主要反映**稳态无领土重算**的成本；同时每 tick `clear_events()` 防缓冲增长。报告 §4 末尾已单列领土更新成本（「见 [1] 摊销」），未混为一谈；但建议在报告写明「生命周期基准在 tick 200 后领土重算基本静止；最坏每 16 tick 重算需按 [1]/16 另计」。
- 外交 64 政权 2016 对 5.3–8.6 µs/40 tick 摊销 <0.22 µs/tick，结论正确。
- **P1-2（合并门禁）**：报告 §4 写「release；每项 3 次重复取中位」但未注明 overflow-checks；分支根 `Cargo.toml` 无 `wb_sim` 的 OC 设置（base 早于 `fix-toolchain`），main 已加且 D-10 要求复测。本审校已在合并副本重跑（见上表）并确认结果稳定；合入 main 后仍须重跑并更新 `docs/I6_POLI_REPORT.md` §4/§6 与 `results/poli_run1..3.txt`，补一行「profile: opt-level=3, lto=thin, codegen-units=1, overflow-checks=true（main 口径）」。
- **P2-1（报告小误差）**：
  - 报告 §1 表 `crates/wb_sim/src/lib.rs | +14`，实际 `+7`（`pub mod poli;` 1 行 + `pub use poli::{…}` 6 行；`git diff 5362bc0..5fd73ee -- crates/wb_sim/src/lib.rs`）。
  - 报告 §4 行 125「run2/run3 受同机负载影响约 1.3–2.2×」：`nearest_realm_capital` run2/run1 = 1692.7/662.0 = **2.56×**，`256²/256` run3/run1 = 1.613/0.831 = 1.94×，512²/1024 run2/run1 = 2.15×；建议写「约 1.3–2.6×」或按行注明。
  - 报告 §1 表 `poli/mod.rs | 2017` 等行数与 `wc -l` 一致（2017/371/371/526/702/294/251/2100/416）✓；`40 tests` ✓；`results 3×~3.3 KB` ✓（约 3.2–3.4 KB）。

---

## 4. 检查项 4：40 条测试质量 / 安全 / 依赖 / 无 panic / 报告 open — **PASS**（附 P2）

### 4.1 测试（`crates/wb_sim/src/poli/tests.rs`，2100 行，`grep -c '#[test]'` = 40）

门禁：`cargo test --workspace` 全过；`wb_sim` lib `running 106 tests: 105 passed, 0 failed, 1 ignored`（ignored 为 `poli::bench::run_poli_bench`，`#[ignore]`）；其中 `poli::tests` 40 条。报告 §5 分组计数（8+4+6+6+4+2+3+3+4=40）与测试名逐一核对一致。

质量评估：
- **扎实之处**：领土确定性/顺序无关（反转种子 `cells` 与 stats 全等）；prominence 数值手算断言（`666/900/333` 等）；平局取小 ID（含三同心种子 `owner_counts == [(3,13)]`）；边界裁剪与 0/`u16::MAX` 跳过；扩张/收缩按 100/400 驱动与目标夹取；聚落等级边界 59/60/299/300/1499/1500；1024 上限与显式 ID 拒绝 0/65535/重复；废弃→迁都→末城灭国（恰一条 `RealmCollapsed`）；建国/并入上限 64（含灭亡后可复用名额、ID 单调 65）；并入距离/同距取小 ID/抽签 0 与 1000；`succession_is_stable` 正序 vs 倒序；外交默认稀疏/对称键/夹取/衰减/同政权 no-op；宣战守卫与 ID 单调；停战阻塞与到期边界 519/520 及到期后再宣战 WarId=2；同盟好感门槛 20/30、+30、拒战、到期；附庸禁链式（三种链路逐条拒）、多平级附庸、解除与 `NotAVassal`；接壤摩擦三轮到 −30 自动宣战（兵力同取小 ID 为攻方，好感 −80）；单轮吞并（事件计数、败方关系条目移除、重跑不重复）；2000 tick（测试用 80）停战与 520 到期；低兵力无冲突停战；政权灭亡清理战争/条约/附庸；`config_periods_match_freq_table`；文化扩散事件与重复 no-op、注册表 64 上限、fervor 夹取；改宗事件+LifeEvent+编年史、同信仰 no-op、未注册/缺失/废弃错误；信仰加权众数、平局取小、废弃不计；迁徙殖民在途/抵达/人口守恒（90+10→100+10）、难民只投安全聚落、未触发与 homeless、人口 <2 不迁；双实例 10k tick 全等与异种子分叉；空世界 10k 稳定（`recompute_count==1`）；编年史与 LifeEvent 幂等同步；配置校验与网格 0 错误；独立营地 2000 tick 不建国 + `stream(REALM)` 直接对拍。
- **缺口**：
  - 无「同一政权多战线、一仗吞并、另一场同 tick 已结算」用例 → 正是 P1-1 漏网原因（建议随修复补回归）。
  - 对 `SystemId` 流与 salt 的直接对拍仅覆盖 `SETTLEMENT`（`tests.rs:554-571`）与 `REALM`（`tests.rs:2088-2099`），`DIPLOMACY/WAR/TERRITORY/CULTURE/MIGRATION/REALM_JOIN` 靠行为间接验证（可接受，非必需）。
  - 无属性/随机压力测试（任意合法/非法公共输入、任意 tick 长跑不变量：如 `live_count <= MAX_*`、realm.capital 存活、关系对称、无已灭政权出现在活关系里等），若加可发现 P1-1。
  - 部分测试固化占位语义（Colony→homeless、`convert_faith` 返回旧信仰）；后续语义改动需同步。

### 4.2 安全、依赖、panic 路径

- `#![forbid(unsafe_code)]`：`crates/wb_sim/src/lib.rs:36`；`poli` 内无 `unsafe`。
- 零外部依赖：`crates/wb_sim/Cargo.toml` 未改，仅 `wb_core/wb_api/wb_world/wb_path/wb_data` 内部 path 依赖；提交未动 `Cargo.lock`/根 `Cargo.toml`。
- 非测试/非 bench 代码无 `unwrap()/expect(/panic!/unreachable!/todo!`（grep 0 命中）；索引均有边界守卫（`territory.rs:148-154,199-215,255-275,313-333`；`mod.rs:1000-1009` 事件下标）；`clippy -D warnings` 通过（`missing_docs = warn` 下文档齐全）。
- **P2-9（overflow-checks 开启后的溢出 / 校验绕过；默认路径均不触发）**：main 为 `wb_sim` 启用 `overflow-checks=true` 后，以下由公开 API 的极端输入可 panic：
  - `SettlementStore::add_population`：`(i64::from(s.population) + delta)` 在 `delta = i64::MAX` 时溢出（`settlement.rs:297`），应 `saturating_add`。
  - `PoliWorld::cycle_war`：`war.attacker_strength * att_roll` / `defender_strength * def_roll`（`mod.rs:1641-1642`）；`PoliWorld::declare_war(attacker, defender, attacker_strength, defender_strength)` 未校验/夹取兵力，传入 `u32::MAX` 即溢出（`mod.rs:1251-1271`、`diplomacy.rs:290-341`）；应改 `u64` 中间量或夹取。
  - `RealmStore::found_with_id`：`self.next_id = raw + 1` 在 `raw == u64::MAX` 溢出（`realm.rs:175-177`）。
  - `PoliWorld::config` 为 `pub`（`mod.rs:869`），`PoliConfig::validate` 只在 `PoliWorld::new` 调用（`:905`）；构造后改 `*_period = 0` 会绕过校验（实测 `0u64.is_multiple_of(0) == true`、`5u64.is_multiple_of(0) == false`，故周期 0 的系统只在 tick 0 运行，不 panic 但语义静默退化）。同理 `Settlement.radius/target_radius` 为 `pub` 且 `get_mut()` 公开（`settlement.rs:107-109,229-231`），直接改成 `u16::MAX` 后 `expand_influence` 的 `s.radius += 1`（`mod.rs:1356`）可溢出。建议 `config` 私有化 + setter 校验，或 `step()` 内 `debug_assert!(validate)`；`radius` 用 `saturating_add`。
- 递归/深度：无递归；内存分配：`recompute` 每次分配 `cells` + `claim`（O(n)），`owner_counts/borders` 每次新建 `BTreeMap`，可接受。

### 4.3 报告诚实性与 open 覆盖

- **诚实/准确处**：交付范围、文件行数（除 `lib.rs +14`）、门禁结果、40 条测试清单、基准中位与三文件一致性（本审校逐值核对 `poli_run{1,2,3}.txt` 与 §4 表吻合）、512² 全量超 BUD-CYC 的披露、ID 宽度/CultureId 登记缺失、econ/TAX、完整外交、正式 TerritoryField、完整文化/信仰/战斗、22 章编年史、Scheduler 接入、`Declared→Active` 无独立事件——open-1..9 与代码事实基本一致，无「把占位写成已实现」。
- **需补/更正（P2）**：① `lib.rs +14` → `+7`；run2/3 倍率 1.3–2.2× → 含 2.56×（P2-1）。② 补记「建国六条件/并入条件简化为占位抽签」（P2-3）、「`Settlement.realm` vs 08 `civil` 命名」（P2-2）、「编年史 Alliance/Vassal 映射占位」（P2-7）、「attach 生命周期基准领土在 tick 200 后静止」（§3.2）、「P1-1 战争同 tick 多战线缺陷」（若未修）。③ 提交信息 `impl(I6): …` 无正文「为什么/怎么做/证据」（`docs/DEV_STANDARDS.md §9`；同 worldgen P2-12）。

---

## 5. 检查项 5：可合并性 — **PASS**

### 5.1 基线、合并面与文本冲突

- `5362bc0` 是 `main`（`a7c7d46`）的祖先（`git merge-base --is-ancestor 5362bc0 a7c7d46` = true），merge-base = `5362bc0`。
- `git merge-tree 5362bc0 a7c7d46 5fd73ee`（只读）：**唯一 `changed in both` 文件 = `crates/wb_sim/src/lib.rs`**；其余 13 文件均为分支新增（`crates/wb_sim/src/poli/**`、`crates/wb_sim/results/poli_run{1,2,3}.txt`、`docs/I6_POLI_REPORT.md`），main 未新增同名文件。
- 冲突块（`lib.rs`）：
  - 分支在 `pub mod phase;` 后插入 `pub mod poli;`（干净）。
  - 分支在基线的 `pub use phase::{DT_MS, DT_US, PHASE_COUNT, Phase, TICKS_PER_SECOND};` 后插入 `pub use poli::{…}`；main 把该行扩成两行（新增 `DAY_TICKS, MONTH_TICKS, TICKS_PER_SECOND, TICKS_PER_YEAR`）→ 该 hunk 冲突。
  - 解决：保留 main 的 `pub use phase::{… TICKS_PER_YEAR};` 块，随后追加分支的 `pub use poli::{CollapseCause, …, WarPhase};`；`pub mod poli;` 保留在 `phase` 与 `schedule` 之间。无需改动其他行。

### 5.2 语义合并验证（独立合并副本 `E:/rust/review-poli-merge` = main `a7c7d46` + 分支新文件 + 上述 lib.rs 解决）

- `wb_core`/`wb_api` 在 `5362bc0..a7c7d46` 间**零改动**（`git diff --stat` 仅 `wb_sim/src/freq.rs` 与 `wb_sim/src/lib.rs`），`wb_core::rng::stream`、`wb_core::ids::{SettlementId, RealmId}`、`wb_core::math::isqrt_u64`、`wb_api::ids::FaithId` 签名一致。
- main 的 `wb_sim::freq::FREQ_TABLE = wb_core::sys::DEFAULT_FREQ_SPECS`（`FreqSpec{sym, sys: SystemId, variant, period: u32, stagger, phase_in_step, budget_key, enabled}`），`crate::freq::sys::{SETTLEMENT, TERRITORY, REALM, DIPLOMACY, WAR, TREATY, REALM_JOIN, CULTURE, MIGRATION}` 别名齐备；`poli/tests.rs:6,1472-1504` 的 `config_periods_match_freq_table` 在合并后仍编译且通过（`f.sys == s`、`f.enabled`、`u64::from(f.period)` 均兼容）。
- 合并副本实测：`cargo fmt --all -- --check` = 0；`cargo clippy -p wb_sim --all-targets -- -D warnings` = 0；`cargo test -p wb_sim --lib` = `110 passed; 0 failed; 1 ignored`（main 原有 70 + poli 40）；release 基准（main Cargo.toml 激活 `wb_sim` overflow-checks）通过且数字在报告范围内（§3.1 末列）。
- 唯一语义差异：main 的 `Cargo.toml` 给 `wb_sim` 开 OC（P1-2 基准复测）；main 的 `lib.rs` 删除了分支文档中过时的「待 wb_core v0.2 合并后切换」注释（合并时以 main 的模块文档为准即可，poli 文档不冲突）。

### 5.3 与在飞分支的语义重叠（合并顺序建议）

`game` 仓库当前 main = `a7c7d46`；其他在飞 worktree（只读查看其分支树）：
- `feat/i3-wbai`（`49e7f87`）：新增 `crates/wb_sim/src/ai/**`，lib.rs 加 `pub mod ai` + 导出；与 `poli` 无同名公开类型，但 `ai::claim`（预约）与 `poli` 的迁徙/战争可能后续对接；lib.rs 同位置新增行，合并时按「`pub mod` 追加在 `phase` 后、`pub use` 追加到各自区块」处理即可。
- `feat/i6-econ`（`c9ecdd7`）：新增 `crates/wb_sim/src/econ/**`（`goods/recipe/market/settlement/state`），lib.rs 加 `pub mod econ` + `pub use econ::{EconState, step_economy}`。**语义重叠需主进程裁决**：`econ::Settlement`（`id:u16, pop, market, stability, tax_rate_permille, …`）与 `poli::Settlement`（`SettlementId(u64), center, realm, culture, faith, radius, …`）是两份不同结构，均把「聚落」作核心对象；`econ::state::MAX_SETTLEMENTS` 与 `poli::MAX_SETTLEMENTS` 同名不同域；`econ` 已在 `step_economy` 实现 `TAX` 0x0071 的税/国库/稳定度（T3-lite）而 `poli::Realm.treasury` 为恒 0 占位 → **必须指定单一写者/单一账本**（08 章 owner；建议 `econ` 国库为税/财政事实源，`poli::Realm.treasury` 改为只读镜像或移除，或由 econ 通过 `settlement_id` 映射到 `poli::Settlement`）。
- `feat/i6-life`（`5362bc0` + 提交？）：新增 `crates/wb_sim/src/life/**`，lib.rs 加 `pub mod life` + `pub use life::{LifeConfig, LifeState, tick_life}`；其 `life::roster::Where` + `Presence::{Settled, InTransit, Homeless}`、`LifeEventKind` 与 `poli::migration::MigrantWhere`/`poli::LifeEvent` 是两套占位，集成时需统一（06 为个体/户事实源，poli 只发 `Migrated` 事件或改为 06 `Where` 转换）。
- `feat/i6-wx`/`feat/i6-eco` 等当前指向 `5362bc0`，尚未见提交模块。

**建议顺序**：
1. 在 `feat/i6-poli` 修 P1-1（`cycle_war` 实时 phase 复核 + 回归测试），顺手收 P2-9 的 `add_population`/`war * roll` 溢出与 `config` 保护（可最小化）。
2. `git merge main`（`a7c7d46`）进 `feat/i6-poli`，按 §5.1 解决 `lib.rs`，跑 `fmt/clippy/test --workspace`，在 main profile（`wb_sim` overflow-checks=true）下重跑 `POLI_BENCH_RUN=1..3`，更新 `docs/I6_POLI_REPORT.md` §4/§6 与 `results/poli_run*.txt`（P1-2）。
3. `feat/i6-poli` 合入 `main`（或 rebase 后合），打里程碑 tag。
4. 随后合 `i6-econ`（先合，因其定义 TAX/国库/T3-lite，主进程先裁决与 `poli::Realm` 的单一写者接口）→ `i3-wbai` → `i6-life`（统一 `Where`/`LifeEvent` 形状）；每次合并在 `wb_sim/src/lib.rs` 按下述模板解冲突：`pub mod` 追加在 `phase` 后（任意顺序），`pub use` 各自成块追加（保持字典序）。
5. 若主进程希望并行合 `i6-life`/`i3-wbai`/`i6-econ`：三者之间在 `lib.rs` 的 `pub mod`/`pub use` 行邻近但可逐行合并；真正的语义合并点是 `poli::Settlement` ↔ `econ::Settlement`（ID 宽度 u64 vs u16 也需统一）、`poli::LifeEvent` ↔ `life::LifeEventKind`、`poli::MigrantWhere` ↔ `life::Where`。

---

## 6. 问题清单（P0/P1/P2）

| 编号 | 级别 | 位置 | 问题 | 建议 |
|---|---|---|---|---|
| P1-1 | **P1** | `poli/mod.rs:1620-1678` + `diplomacy.rs:669-677` | `cycle_war` 快照后不复查实时阶段；同 tick 内被 `on_realm_collapsed` 置 `Settled` 的战争被复活为 `Active`、发幻影 `BorderClash`，后续可重复 `WarAnnexed`/`TruceSigned`（已独立复现：`war2=(Active,1,Some(Tick(0)))`、r2 已灭仍受击） | 取到 `war` 后 `if war.phase == Settled { continue; }`；`war_mut` 更新前再判；冲突前确认双方 `realms.is_live`；补「同政权两场战争、一场吞并」回归测试 |
| P1-2 | **P1（合并门禁）** | `docs/I6_POLI_REPORT.md:118-152`；根 `Cargo.toml` | 基准未注明 profile；分支 base 无 main 已加的 `[profile.release.package.wb_sim] overflow-checks=true`，D-10 要求以该 profile 复测 | 合入 main 后重跑 `POLI_BENCH_RUN=1..3`，更新 §4/§6 与 `results/*` 并注明 profile（本审校合并副本 OC 复测：0.26–0.36/0.83–0.88/3.21–5.90 ms、5.71 µs、0.800 µs/tick，结论不变） |
| P2-1 | P2 | 报告 §1 行 26、§4 行 125 | `lib.rs +14` 实为 `+7`；run2/3 倍率上限写 2.2× 实有 2.56×（`nearest_realm_capital`） | 更正报告数字 |
| P2-2 | P2 | `settlement.rs:97`；08 §1.1/§5.2 | 字段命名 `realm` vs 蓝图 `civil`，报告未披露 | 统一命名或报告登记别名；存档/面板前处理 |
| P2-3 | P2 | `mod.rs:1415-1470,1473-1517` | 建国六条件、并入（贸易/同文化/陆路 ≤60）简化为人口/年龄抽签与曼哈顿 24/500‰，未列入 open | open 清单补「08 §5.1/§5.2 完整条件待实现」 |
| P2-4 | P2 | `mod.rs:1832-1841`；`tests.rs:1814-1824` | Colony 无目的聚落时仍抽走 10% 人口进入 homeless | Colony 无目标时跳过（或报告 open-3 明确该占位语义） |
| P2-5 | P2 | `mod.rs:1674-1678` | 仅守方归零触发吞并，攻方归零只得停战（10k 运行中 war id=4 即如此）；open-6 未点明单边性 | 明确为最小版限制或补攻方失败结算 |
| P2-6 | P2 | `diplomacy.rs:290-351,310-315,401-589` | 附庸可向宗主宣战；Alliance 拦截复用 `TruceActive` 错误名；覆盖关系时旧条约条目未清理（到期发残余 `TreatyExpired`） | 宣战前查附庸/同盟/停战硬过滤；拆错误变体；变更关系时移除同对旧条约 |
| P2-7 | P2 | `mod.rs:825-833` | `TreatySigned{Alliance}` 记作 `RealmJoin`、`Vassal` 记作 `Annexed`（占位编年史误标） | 增补 ChronicleKind 或改为 None/显式占位映射并登记 open-7 |
| P2-8 | P2 | `mod.rs:1920-2016` | `state_hash` 缺 `config`、各表 `next_id`、`next_war_id/next_treaty_id`、`territory_dirty`、`chronicle`、`life_events`；无跨进程金值哈希 | 补键或改名 `debug_hash`；可落 `results/poli_hash_gold.txt` 做跨进程对拍 |
| P2-9 | P2 | `settlement.rs:297`、`realm.rs:176`、`mod.rs:1641-1642,1251-1271,869,905,1356` | overflow-checks 开启后极端公开输入可溢出 panic：`add_population(i64::MAX)`、`declare_war(u32::MAX, …)` 的 `strength*roll`、`found_with_id(u64::MAX)` 的 `raw+1`；`config`/`Settlement.radius` 公开可变绕过校验 | `saturating_add`/`u64` 中间量/夹取；`config` 私有化或 setter 校验；`radius.saturating_add(1)` |
| P2-10 | P2 | `mod.rs:1210-1247`；`tests.rs:1577-1578` | `convert_faith` 返回旧信仰且文档未注明 | 文档写明或改为返回新信仰并同步测试 |
| P2-11 | P2 | `mod.rs:1054-1071`；`settlement.rs:207` | `found_settlement` 事件携带未夹取的入参人口，存储值被夹到 `MAX_POPULATION`（>100000 时事件与状态不一致） | 事件与存储用同一夹取值 |
| P2-12 | P2 | `territory.rs:187-189,98-101` | `recompute` 静默跳过 `settlement=0/>65534` 种子（与报告「绝不静默截断」措辞只在创建期成立）；`new` 的 `u32` 乘积守卫对 `u16×u16` 恒假（`65535²` 可致 17 GB 分配） | 报告注明口径；`new` 加上限（如按实际粗格预算） |
| P2-13 | P2 | `migration.rs:174,209,241-250`；`feat/i6-life` `life/roster.rs:67,104-106` | `arrive_due` 未用 `life_events`（抵达无 LifeEvent）；`where_of` 整镇粒度；`MigrantWhere` 与 i6-life `Where`/`Presence` 形状不同 | 集成时统一 06 `Where` 映射；去除死参数 |
| P2-14 | P2 | `mod.rs:1865-1892`、`diplomacy.rs:237-242`；`bench.rs` | 难民目标选择最坏 O(S²R²)（每候选 `realm_at_war` 全表扫描）；基准未覆盖 64 政权/1024 聚落/持续领土重算稳态 | 缓存 in-war 政权集合（按 tick 惰性重建）；补压力基准条目 |

---

## 7. 复核命令与结果（可复现）

在 `E:/新worldbox项目调查/game-worktrees/i6-poli`（`CARGO_TARGET_DIR=E:\rust\target-review-poli`）：
- `cargo fmt --check` → exit 0
- `cargo clippy --workspace --all-targets -- -D warnings` → exit 0（0 warning）
- `cargo test --workspace` → exit 0；`wb_sim` lib `105 passed; 0 failed; 1 ignored`（`running 106 tests`），其余 crate 既有测试全部通过；doctests 通过
- 独立 release 基准（在 `E:/rust/review-poli-copy`，避免写 worktree）：`POLI_BENCH_RUN=1 cargo test --release -p wb_sim --lib poli::bench -- --ignored --nocapture` 与 `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true POLI_BENCH_RUN=2 …` 均 exit 0，结果见 §3.1
- 合并副本（`E:/rust/review-poli-merge` = `a7c7d46` + 分支新文件 + 解决 `lib.rs`）：`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_sim --all-targets -- -D warnings` exit 0；`cargo test -p wb_sim --lib` → `110 passed; 0 failed; 1 ignored`；`POLI_BENCH_RUN=3 cargo test --release -p wb_sim --lib poli::bench -- --ignored --nocapture` exit 0（events=539，数字见 §3.1）
- 探针复现 P1-1（`E:/rust/review-poli-copy2`，仅向副本 `tests.rs` 追加 `review_probe_cycle_war_rechecks_settled` 与 `review_probe_10k_stats`）：
  - `PROBE war1=(Settled, 1) war2=(Active, 1, Some(Tick(0))) clashes_w2=1 annexed_w2=0 truces_w2=0 r2_live=false`
  - `PROBE10K events=184 settlements_live=16 realms_live=1 realms_total=6 migration_started=592 arrived=460 homeless=132 chronicle=138`；事件分布 `{BorderClash:35, CultureSpread:8, MigrationArrived:38, MigrationStarted:47, RealmCollapsed:5, RealmFounded:6, RealmJoin:10, SettlementFounded:16, TreatyExpired:3, TruceSigned:3, WarAnnexed:5, WarDeclared:8}`
- 复核后 worktree `git status --short` 为空；未对 game 仓库做任何 git 写操作，未访问 `repos/`。
