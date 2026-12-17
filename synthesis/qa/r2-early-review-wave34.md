# R2 早期一致性审校 · 波次 3/4（14 / 16 / 20 / 23 / 24 / 25 章 · 只读审查）

> 审校范围：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 6 章：`14-测试与验证策略.md`（v0.2）、`16-里程碑路线图.md`（v0.2）、`20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md`（v0.1；**实盘路径为子目录** `20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md`，见 §4 末）、`23-多人联机与Mod架构.md`（v0.1）、`24-LLM叙述层可选架构.md`（v0.1）、`25-美术素材规格与像素动画管线.md`（v0.1）及各自 `.fusion-notes.md`、`synthesis/blueprint/r1-changes/CH-14/16/20/23/24/25.md`。18/19/21/22 在飞不在本轮；22 已于 19:30 落盘，本轮只用于核对 24 对 22 的引用。
>
> 依据（盘上最新）：`CONTRACTS-R0.md` **v0.3（19:36:40 盘上版）**、`SHARED_CONTEXT.md` §9 M-01…M-06 / §10 M-07 / **§11 M-08（19:33 新增，2026-12-18）** / §1–§8、`evidence-ledger.md` **v1.2**（EV-P17…P35 已分配）、`PERF_BUDGET.md` v1.1、`prototype-results.md`、`synthesis/qa/r2-early-review.md`（X-01…X-18 / V-01…V-18 / N-01…N-10 续号）、`decisions-redteam-review-SUMMARY.md`、`volumes-review-round1.md`、`synthesis/qa/r0-v02-verification.md`。任务书依据列到 §10；**盘上 §11 M-08 与 R0 v0.3 晚于部分章节定稿**，本轮按最新口径核对并在 §6 单列"晚到裁决"影响。
>
> 快照：各章行号按 19:32–19:38 实测（**25 章于 19:36:01 更新，Q-25-01 纹理页表冲突已自修**，本报告以更新后版本为准）；`audit_blueprint.mjs --doc NN` 于 19:32 复跑（25 于 19:38 复跑）。本报告只列问题、不改章节稿。

---

## §0 结论统计

- **总体**：6 章结构全部达标（头信息 5 字段、统一骨架 5 节、CJK 19,922 / 23,646 / 20,356 / 26,355 / 16,223 / 23,588 均 ≥ 下限、C/GAP 5/5、8/8、8/8、5/5、3/3、6/6 全覆盖）。**没有 P0**；无章节需要打回重写。**但有 10 条 P1**，集中在：M-08/R0 v0.3 晚到裁决尚未回填（23 的锁步门控/快照上限/哈希节奏、14+16 的 DetL 命名）、16 的旧口径接口字段（`Ledger` 11 项、`Health`、`Receipt`、9 段循环）、20 的 `ArtRef`/`PatchOp`/`sprite·palette` 样例与 25 的 `M0–M6` 美术阶段编号。
- **计数**：跨章接口冲突 **X×17**（X-19…X-35；P1 **7** / P2 **10**）；契约/裁决违反 **V×12**（V-19…V-30；P0 **0** / P1 **9** / P2 **3**，其中 X-19/X-20/X-23/X-24/X-32 与 V-27/V-22/V-23/V-26/V-25 同源，去重后 **P1 唯一 10 条**）；数字与状态戳 **N×15**（N-11…N-25）；audit error **2**（14:662 引 26 在飞=预期；16:596 禁用词误报）、warning **22**（无戳数字 14=203/16=213/20=501/23=199/24=66/25=822；term_review 12 条多为合法语境；not_found_mention 3 条均为对戳本身的合法引用）。
- **最严重 5 条**：① **X-28/V-20** 23 每 50 tick 上报全图 `world_hash`+`PartsHash`，违反 M-08-2（全图 1024²≈23.2 ms，禁 50 tick 全量；50 tick 用 `StateHash`；`world_hash` 默认 400 tick/命令驱动）；② **V-19** 23 的快照上限 512 MiB、50,000 缓冲/120 s、D 范围 0–10、缺准入门控，与 R0 v0.3 `C-03/NET-01`（按档 2/8/32/64 MiB、30/30/90/180 s、D 可配 1–4 默认 2、DetL2 门控）冲突且未引用；③ **V-21** 14 §5.1/§1.1 与 16 §2.1(M7) 用 `L1/L2/L3` 表确定性分级，与 R0 v0.3 `R0-DEC-19` 的 `DetL1–3`／`LOD0–3`／`T0–T9` 统一命名冲突（且 14 同时用 L0–L9 作测试层）；④ **X-24/V-26** 20 `art: ArtRef` + 3 个 RON 样例含结构体缺失的 `sprite/palette`（`deny_unknown_fields` 下样板不可解析）且与 25/02 的 `ArtDef` 名称不一致；⑤ **X-19/V-27** V0–V4 五门语义在 16 §1.4、14/01 §10.2 与 M-08-1 三者不一致（V3/V4 各缺"性能/生态/灾害"或"美术/截图"）。
- **结论**：6 章可进入 R2 全量，但须先做一轮**就地小修**（V-19…V-27 与 X-19/20/23/24/26/28/32）；打回项 **0**；其余留 R2 清单（§5）。25 的纹理页表冲突（Q-25-01）在 19:36 更新中已关闭，不再计为问题，仅保留"补锚点/引 EV-P/改 M0–M6 编号"三项。

---

## §1 跨章接口冲突表（X-19…X-35）

| 编号 | 对象 | 章 A 写法（文件:行） | 章 B 写法（文件:行） | 权威/裁决 | owner 与修法 | 级 |
|---|---|---|---|---|---|---|
| X-19 | V0–V4 五门语义 | 16:60–66 `V1 demo 剧本 / V2 数值平衡长跑 / V3 性能压测 / V4 跨平台·发布前一致性`（16:58 称"门禁别名，本章 owner"） | 14:666–670（V2 故事回归/长跑、V3 生态/天气/灾害、V4 美术/截图/性能/跨平台）= 01 §8.2 L236–240；**M-08-1**：V0 垂直切片、V1 demo、V2 数值/故事长跑、V3 性能/生态/灾害回归、V4 美术/截图/跨平台 | M-08-1（2026-12-18）+ 16 为编号 owner | 16 改 V3/V4 名称（V3 加"生态/灾害"、V4 加"美术/截图"）、"别名"改"唯一编号"；14 §10.2 注 V3 含 16 性能压测、V4 按 M-08-1；01 §8.2 V3 补"性能" | P1 |
| X-20 | `Ledger` 列数 | 16:205 "统一 `Ledger` **11 项**与 06 八类 `DeathCause` 映射（C-15…）" | 04 §6.3 L743–762 13 列；14:192/198/216 13 列；06:1188 D-06-03 "`Ledger` 13 列" | 04 §6.3（BL-C-15 并集 13 列） | 16 改"13 列" | P1 |
| X-21 | 健康组件名/字段 | 16:183 `Health{body_parts, conditions, wounds}`（GAP-10） | 06 §3.3 L572–580 `HealthState{parts:[PartHealth;4], conditions, wounds, pain, …}`；08 同名错见 r2-early X-08 | 06 §3.3 | 16 改引 `HealthState`（`parts/conditions/wounds`） | P2 |
| X-22 | 保管回执字段 | 16:228 `Receipt{accepted, blocked, wake}` | 07:55–66 `Receipt{op, lot, accepted, blocked, wake}`（与 `wb_api::Receipt` TYPE-06 不同名分清） | 07 §1.2 | 16 改引 07 `Receipt` 五字段并注"保管回执 ≠ TYPE-06" | P2 |
| X-23 | `PatchOp` 同名不同义 | 20:113 `patch: [PatchOp]` 六类（`ReplaceNum/ReplaceStr/Relative/Proportional/Append/Delete`，定义内补丁） | 23:558–571 `PatchOp` 8 类（Mod overlay，owner 23；02 登记簿 L298 行 57 owner=23） | **M-08-6**：`PatchOp` 专指 23；20 字段 R2 改名 `overlay_ops`/`mod_ops` | 20 改名 + 02/25 引用同步；23 O-23-17 关 | P1 |
| X-24 | 物种 `art` 字段名/结构 | 20:205 `art: ArtRef`；20:98/131 说 `ArtDef` 与 `sprite`/`palette`；20:234/276/321 三个 RON 样例写 `sprite:`/`palette:`，但 20:162–207 结构体无这两个字段（`#[serde(deny_unknown_fields)]`） | 25:220–232 `art: Art(...)`（=`ArtDef{template,palette_series,parts,scale,anims,hit_body}`）+ `species_art.ron`（`SpeciesArt`）双表；02 L307 行 59 只登记 `ArtDef` | 25 §2.3 + 02 TYPE-59；双源方案待主进程确认（Q-25-04） | 20 统一用 `ArtDef`、补 `sprite/palette` 字段或从样例删去；20/25 会签双向校验 | P1 |
| X-25 | 10↔25 节号引用错位 | 10:578 "25 §2–§3、§8"；10:674 "25 §3.4"；10:844/852 "25 §6.5/§6.6"；10:1019 "25 §10.2"；10:1137 "25 §2.2 表帧数"；10:1160 "25 §9" | 25 实际为 §2+§5、§8.3、§7/§8.6、§10.5、§5.2、§1.3；25 §1.5/§11 L117/1029 已给映射表并登记 INBOX | 25 §11 映射表 | 10 章 R2 逐条改（10 为已完成章，非本轮 owner） | P2 |
| X-26 | `M0–M6` 美术阶段撞 16 的 `M0–M9` | 25:915–929 表头"M0 管线奠基…M6 发布收口"、25:919–925 行；10:1032–1042 同用 M0–M6 | 16:16–31 `M0–M9` 闭环里程碑；16 MUST-16-01 L817 "旧 `M0–M14` 不再作为里程碑 ID 出现（脚本 grep 草案目录）" | 16 唯一编号 owner；美术阶段须换符号 | 25/10 改为 `ART-P0…ART-P6`（或 `A1-P0…`）；16 脚本白名单限定"仅 25/10 的 ART-P*"，勿误报 | P1 |
| X-27 | `EV-DEMO-*` 个数 | 14:666–670 仅映射 `EV-DEMO-01…05`（V0–V4） | 14:68/899、16:58/63、M-08-1 均写 `EV-DEMO-01…06`；第 6 个无落点 | M-08-1：`EV-DEMO-*` 仅作用例 ID 前缀，由 26 登记 | 14 按 26 登记对齐（删 06 或补第 6 行并注明 26） | P2 |
| X-28 | 周期哈希节奏 | 23:220/1069 每 `hash_every_ticks=50` 一次 `HashReport{world_hash, parts: PartsHash}`；23:1122/1131 MP-T01/T10 比 `world_hash` | 14:381 "HASH 每 50 tick 的 `StateHash` 一致"；M-08-2：全图 `world_hash` 只低频（默认 400 tick/命令驱动，1024²≈23.2 ms 禁 50 tick 全图），50 tick 用轻量 `StateHash`；R0 v0.3 `C-03/NET-01` 亦写"周期 `StateHash`（每 50 tick）" | M-08-2 + R0 v0.3 NET-01（R0 `SYS-0086` 行仍写 50 tick world_hash，见 §6） | 23 改：50 tick `HashReport{sync_hash: StateHash}`，`world_hash` 仅在 400 tick/入房/失步取证/存档点算；`HashMismatch` 默认按 StateHash，取证时对 world_hash；12 R2 写 `HashCadence` | P1 |
| X-29 | 新测试族未入 14 命名空间表 | 14:48–70 表只列 `T-ART-xx`/`T-<域>-xx` 通用规则 | 23:1118/1149/1186 `MP-T*`/`MOD-T*`/`HK-T*`；24:824 `LLM-T01…24`；16:813 `T-MILE-01…08`；22:… `T-HS-*` | 14 为命名空间 owner | 14 §1.3 表补 5 族（或在"新域"行举例），26 登记 | P2 |
| X-30 | MUST 编号风格 | 14 §1.3 L70 "13 用 `MUST-13-xx`，其余章 `M-<NN>-xx`"；14 用 `M-14-xx`、24 用 `M-24-xx` | 16:815–824 `MUST-16-xx`；20:1156–1169 `MUST-20-xx`；25:1026/1055–1070 `M25-*` | 14 §1.3 | 统一为 `M-<NN>-xx`（或 14 改表承认 `MUST-<NN>-xx`），25 的 `M25-*` 标明为建议号或改 `M-25-xx` | P2 |
| X-31 | 24 引 23 节号错位 | 24:3/117/284/812/929/983/999 引 "23 §2.5 占位 / §2.8 SharedNarrative / §5.1 H18 / §2.6 排序者独占" | 23 实际：`NarrativeCmd` 注释与"排序者独占"在 **§2.2**（L172/L196）；`SharedNarrative` 在 **§2.7**（L363）；H18 在 **§5.2**（L767） | 23 现行结构 | 24 全章 7 处改节号（2.5→2.2、2.8→2.7、5.1→5.2、2.6→2.2） | P2 |
| X-32 | "九阶段循环"措辞 | 20:76 "05 九阶段循环"；16:181 "05 §3 的 9 段循环（Cue→…→事实）" | 05 §3.1 L177–179 已改"**八阶段循环（+ `Publish` I/O 子步）**"并注明"9 类记录是记录生命周期，不是 9 个模拟阶段"；R0 §2.1 禁写九阶段（V-07 同型） | R0 §2.1 + 05 §3.1 | 20:76 改"05 八阶段循环（+ `Publish` 子步）/记录生命周期"；16:181 改"05 §3 的 8 阶段循环与 9 类记录生命周期" | P1 |
| X-33 | D 编号 | 23:92 "（D10 测试 `content_mismatch_rejected`）" | 12:42/44/672 D-12-10：**D11**=外部输入回放（含 `content_mismatch_rejected`/`replay_llm_recorded`/`net_two_instance_equal` 测试名）；D10=速度/暂停不变性 | 12 D-12-10 | 23:92 改"（D11 测试名 `content_mismatch_rejected`）" | P2 |
| X-34 | 状态表类型名 | 25:551 "来自 05 章 `StateMachineDef`" | 05 §6.2 L584–588 `StateTableDef`；20:158/908、24 同用 `StateTableDef` | 05 §6.2 | 25 改 `StateTableDef` | P2 |
| X-35 | R0 行号锚点失效 | 24:916 `CONTRACTS-R0.md:250/469/495/521/558/594-595/730`；23:1283 `:15-16,190-266,452-601,644-724` | R0 v0.3 行号已移位（SYS-0084 250→251、CRATE-12 469→481、CRATE-15 495→517、TYPE-15 521→543、ID-02 558→581、SAVE-21/22 594–595→617–618、GATE-15 730→759）；R0-OPEN-09 L911 点名"24 章行号引用 `:586-598` 失效，24 章改按行编号" | R0 v0.3 §5.1 强制 `〔R0:行号〕` | 24/23 改按行编号（`〔R0:C-02/SYS-0084〕` 等），删脆弱行号锚点 | P2 |

> 说明：X-23 已由 M-08-6 裁决、X-19 已由 M-08-1 裁决、X-28 已由 M-08-2 裁决——三者的"未对齐"属执行滞后而非未决；X-26/X-31/X-35 为机械修。**无新增需主进程裁决的 X 类**（§6 仅列执行性确认）。

---

## §2 契约/裁决违反清单（V-19…V-30，含 owner、修法、P0/P1/P2）

### P0：无（0 条）

### P1（就地小修，须在 R2 全量前完成）

| 编号 | 章:行 | 违反内容 | 违反的 R0 v0.3 / 裁决 | 修法 | owner |
|---|---|---|---|---|---|
| V-19 | 23:93, 251–254, 275, 1067–1077, 1419 | 与 R0 v0.3 `C-03/NET-01`（D-04r）五处冲突且全章**未引用 NET-01**：① `net.snapshot_max_bytes` 默认 `536,870,912`（512 MiB）而 R0 明定"**不再使用 512 MiB 总上限**"，按档 512²/1024²/2048²/压力 = **2/8/32/64 MiB**；② `snapshot_buffer_max=50000`、`snapshot_timeout_s=120` 被 R0 标 `[参考 34/待实测]` 非冻结，重连超时应为 **30/30/90/180 s**；③ `net.command_delay_ticks` 范围 0–10 而 R0 为 **1–4 默认 2**；④ 缺"P2 锁步准入门控（同 build_hash+同平台或 `DetL2`；data_hash/rule_hash；周期 StateHash；.wbd；Mod 不一致自动回退 `AuthoritativeHost/StateSync`；`Authority` 可切换）"；⑤ 快照必含清单未含 `chunks_state`/暖层元素层稀疏位图/`ScheduledOp`/`mod_data` 与恢复后 `world_hash` 一致（`save_load_hash_equiv`） | R0 v0.3 `C-03/NET-01`、`R0-DEC-16`；D-04 | §2.4/§7.4 顶部加"准入门控"表并引 `〔R0:C-03/NET-01〕`；`snapshot_max_bytes` 改按档表（2/8/32/64 MiB）；超时改 30/30/90/180 s 并把 50,000/120 s 标 `[参考 34/待实测]`；D 改 1–4；快照内容加"必含五项" | 23 |
| V-20 | 23:220, 1069, 1020–1021, 1122 | 每 50 tick 计算并广播全图 `world_hash`+`PartsHash`（MP-T01 L1122 亦按"两端每 50 tick `world_hash` 相同"断言） | **M-08-2**（`StateHash` 每 tick/阶段轻量；`world_hash` 全图仅低频：默认 400 tick 或命令驱动；1024² 实测 23.2 ms、2048² 93.7 ms，"禁止每 50 tick 全图造成帧尖峰"）；R0 v0.3 `C-03/NET-01` ③"周期 `StateHash`（每 50 tick）" | `HashReport` 改 `{epoch, tick, sync_hash: StateHash, ...}`（50 tick），另设低频 `keyframe_hash: Option<world_hash>`（400 tick/入房/失步取证时算）；`hash_every_ticks` 注释改"StateHash 周期"；MP-T01 断言按 StateHash@50 + world_hash@400；与 12 R2 `HashCadence` 一致 | 23 |
| V-21 | 14:381–383（§5.1 L1/L2/L3）、14:28/450；16:276、16:66、16:607、16:613、16:618 | 4 章均以 `L1/L2/L3` 表确定性分级；14 同时用 `L0/L0'/L1…L9` 表测试层 → 同名两义 | R0 v0.3 `R0-DEC-19` / `C-04/GATE-03/15`：确定性分级统一 **`DetL1–3`**、模拟档位 `LOD0–LOD3`、测试 `T0–T9`（并见 R0-OPEN-09/12 章将改 `SYS-0001..0094`） | 14 §5.1/§1.1/§10.5 的确定性 L1/L2/L3 → `DetL1/DetL2/DetL3`（测试层 L0–L9 保留）；16:276 "L1/L2/L3 分级口径"→`DetL1–3`，16:66/607/613/618 "L2 跨平台"→`DetL2` | 14、16 |
| V-22 | 16:205 | `Ledger` **11 项**与 06 八类 `DeathCause` 映射 | 04 §6.3 13 列（BL-C-15 / C-15）；14 §3.1 已改 13 列 | 改"统一 `Ledger` 13 列（`opening/births/released/immigrated/closing/harvested/predated/starved/aged/environment/culled/accident/emigrated`）与 06 八类映射" | 16 |
| V-23 | 20:113, 166, 258–261, 365, 979, 1141 | `CreatureDef.patch: Vec<PatchOp>`（定义内补丁六类）与 23 `PatchOp`（overlay 八类）同名不同义 | **M-08-6**：`PatchOp` 专指 23 `wb_mod`；20 字段 R2 改名 `overlay_ops`/`mod_ops`（02 行 57 已归 23） | 20 字段/类型改 `overlay_ops: Vec<OverlayOp>`（或 `ModOp`），§2.1/§2.5/§9.3 样例同步；23 O-23-17 关闭；02 登记簿加"20 定义内补丁不再叫 PatchOp" | 20 |
| V-24 | 16:183、16:228 | 两处接口名/字段与 owner 章不一致：`Health{body_parts, conditions, wounds}`（06 为 `HealthState`）；`Receipt{accepted, blocked, wake}`（07 为 `Receipt{op, lot, accepted, blocked, wake}`） | 06 §3.3；07 §1.2（与 r2-early X-08/X-05 同型） | 按 X-21/X-22 改 | 16 |
| V-25 | 20:76；16:181 | "05 九阶段循环" / "05 §3 的 9 段循环" | R0 §2.1（8 阶段 + `Publish` 子步，不写九阶段）；05 §3.1 已自纠为"八阶段循环 + 9 类记录生命周期"（r2-early V-07 同型） | 20:76 改"05 八阶段循环（+ `Publish` 子步）"；16:181 改"05 §3 的 8 阶段循环/9 类记录" | 20、16 |
| V-26 | 20:205, 234–235, 276–277, 321–322, 162–207 | ① 结构体写 `art: ArtRef`，与 25/02 的 `ArtDef` 名称不一致；② 三个 RON 全字段样板写 `sprite:`/`palette:`，但 §2.4 结构体（`#[serde(deny_unknown_fields)]`）**无这两个字段** → 按草案反序列化即报 unknown field；③ 20:98 称"`CreatureDef.art` 引用 `ArtDef`（25 §2/§5）"而 25:232 称正式 Schema 为 `Art` + `species_art.ron` 双表（Q-25-04 未决） | C-07（跨章类型不得另起同名）；R0 `C-03/TYPE-59`（`ArtDef`）；25 §2.3 | 20 改 `art: ArtDef`（或 `Art`）+ 样例 `sprite/palette` 增补到结构体（或删去，保留 `loc`/`recolor`/`art` 唯一来源）；与 25 会签 Q-25-04 结论并引 `〔R0:C-03/TYPE-59〕` | 20 |
| V-27 | 16:58–66；14:674–688；01 §8.2 L232–240 | V0–V4 门定义未按 **M-08-1** 对齐（见 X-19）；16 仍称"门禁别名" | M-08-1（19:33，2026-12-18） | 见 X-19 修法；16 §1.4 注"唯一编号（M-08-1），不再称别名" | 16、14 |
| V-28 | 20:256, 301（`butcher: … tool_req: Some("knife")`）；20:300 wolf `rare: [("pelt_white", 0.02)]` | ① M-07-1 明确"`butcher.tool_req="knife"` 映射到 `flint_knife` 工具 id"——20 三个样板仍写 `"knife"`；② `pelt_white` 在 `CONTENT_BUILDINGS_ITEMS_TECH.md:375` 归 `good: Luxury`，与 M-07-3"27 条战利品默认不进 `Luxury` 槽"冲突（20 自身未分配槽位，仅 `drops.rare` 引用，但跨表对账需 07/08 修） | **M-07-1 / M-07-3** | 20 样板改 `Some("flint_knife")`（或注"别名 `knife`→`flint_knife` 由加载器归一"）；`pelt_white` 的 Luxury 归属交 07/08 内容表按 M-07-3 修订（20 不改） | 20（+内容资产/07） |

### P2（留 R2 / 机械修）

| 编号 | 章:行 | 问题 | 依据 | 修法 |
|---|---|---|---|---|
| V-29 | 14:77、914；23:1411；25:1009、1116–1117 | 仍按"EV-P 未分配"口径写：14 称"render-demo/script-bench 尚未分配 EV-P（预留给 P17…P24 / P25…P28）"并据此禁止写入阈值；23 O-23-16 写"EV-P25…P28 待分配"；25 §10.3/§13.4 称 render-demo 数字"未入 `prototype-results.md`/EV-P" | `evidence-ledger.md` **v1.2** 已分配 EV-P17…P24（render-demo）、EV-P25…P28（script-bench）、EV-P29…P32（content-schema）、EV-P33…P35（pixelfx），且 `prototype-results.md` 已含 5 个原型节 | 14 改"已登记 EV-P17…P35，引用须带 `[原型未迁移]` 与 fixture+test"；23 §4.5 标 EV-P25…P28、关 O-23-16；25 标 EV-P17…P24 并改"未入…EV-P"句；20 §8.3/§10.2 标 EV-P29…P32；联动 §3 N-11 |
| V-30 | 14:906（O-14-01）、907（O-14-02）、914（O-14-09）、916（O-14-11）、920（O-14-15）；24:998（O-24-01）、1005（O-24-08）；23:1403（O-23-08）、1406（O-23-11）、1411（O-23-16）、1412（O-23-17） | 11 项 open 已被后续裁决/落盘关闭但仍标 `[待裁决]/[待确认]/[待验证]`：O-14-01→M-08-1；O-14-02→M-01（13 §1.4 已有 M-01 口径注 L72）；O-14-09/O-23-16→ledger v1.2；O-14-11→M-08-2；O-14-15→13（FD-01…73、4096、常规/峰值）与 02（74 行、v0.2）均已同步；O-24-01→22 已落盘改 D11（22:1032）；O-24-08→M-08-5 默认关闭；O-23-08→M-08-3 last-wins；O-23-11→M-08-4 诊断 Fact 不进 world_hash；O-23-17→M-08-6 | 各裁决/落盘事实 | 逐项改 `[已裁决·M-xx]`/`[已关闭]` 并保留追踪行；无一项需再裁 |

---

## §3 数字与状态戳问题（N-11…N-25）

- **N-11（P1，并入 V-29）**：EV-P17…P35 已入 ledger v1.2：render-demo P17–P24、script-bench P25–P28、content-schema P29–P32、pixelfx P33–P35。6 章中仅 14 引 EV-P16/P17/P25（后两者仅在"预留"句中）、20 引 EV-P08/P15、23 引 EV-P25（同前）、25 仅引 EV-15、16 仅引 EV-05、24 无 EV 引用。**没有悬空 EV 号**（全部存在于 ledger）；问题只在"未分配"状态句与 25 对 render-demo 的引用未标 EV-P17…P24（13 章已标 P17/P23，口径不齐）。
- **N-12（P2）**：16:26 与 16:212 把"三种子 20,000 tick 长跑"标 `【代码事实】`，并在 16:26 引 `[依据: 14 §6.2]`——`20,000 tick ×3` 在 **14 §6.1**（§6.2 是 80 年家谱 32,000 tick）。建议改"长跑口径 `[依据: 14 §6.1]`（非代码事实/非阈值）"，`【代码事实】` 仅留 16:138（spin-up 150）、16:253（presim 730）等转引源码项并保留"转引"字样。
- **N-13（P2）**：16:161 "分频注册表只引 13 §5（`FD-01…FD-63`）" → 13 §5.1 现已 `FD-01…FD-73`（含 FD-64 WIND…FD-73 REPRO；WORLDGEN 不占 FD 行）。改引"13 §5（`FD-01…FD-73`）"或不写上限号（R0-OPEN-09 写"FD-01..FD-74"与 13 实际 73 行口径差 1，建议主进程统一：74 SystemId 行 − 1 非周期 WORLDGEN = 73 条 FreqSpec）。
- **N-14（P2）**：14:25 `CellFields` 尺寸/偏移 → 03 §2.1 与 R0 C-01 已统一为 `TerrainBase`（`C-01/H-01…H-12`、`INV-01`）；改词。
- **N-15（P2）**：20:1129 `../20-....fusion-notes.md` 为占位路径；应为 `20-内容数据大全-生物图鉴与交互规则.fusion-notes.md`（或直接写章节内相对文件名）。
- **N-16（P2）**：20 内部三处自洽缺口：① L133 `reproduce.mode: Sexual/None` vs L222 `None | Sexual | Asexual | Spawn`；② L328 red_dragon 样例 `reproduce:(gestation: 0, litter: (0, 0), density_cap: 0, mode: None)` 与 L872 lint 硬范围"gestation ≥1、1≤litter.0≤litter.1≤20、density_cap ≥1"冲突——须在 lint 写明"`mode: None` 豁免"；③ L120 合并语义第 4 条"`extends` 不得指向具体物种作为可实例化父（只允许 abstract 模板或具体定义被继承——校验器给 warning）"句内自相矛盾，改写为"允许继承具体定义但给 warning；abstract 不可实例化"。
- **N-17（P2）**：23:1105 "`BUD-CMD` 0.05 ms@1024²" 未分常规/峰值（R0 `C-04/BUD-CMD`：常规 0.02 / 峰值 0.05）；23:1345 MM-23-12 "段号仅 3/4/5/6/17/19/20/21/22" 与 §2.1 表所引段（5/7/8–11/12/13–16/18/20/22）自相矛盾，应写"本章主张/新增的段号仅…"。
- **N-18（P2）**：14 §4.4/§10.2 只给 `EV-DEMO-01…05`，而 14:68/899、16:58 与 M-08-1 写 `EV-DEMO-01…06`；按 M-08-1 由 26 登记，14 补映射或统一 05。
- **N-19（P2）**：14 D-14-07/§7.2 容差标 `[EV-R 待分配: 截图跨机容差]`、D-14-13 阈值 `[设计初值]`、§1.4 状态标签五值、§1.1 `[设计估算]` 与 §14"现状说明"`[实现后待跑]` 均诚实合规；16 全部工作量 `[本稿估算，±50%，待验证]` 合规；20 的 0.35–0.7 ms/tick、15–35 ms、P99 1.5 ms 全标 `[设计估算]` 并 §10.5 明说"未实测"，原型 44.6 µs/22–32 ms `[推断]` 标 `[原型实测·开发机]`+`[原型未迁移]` 合规；24 全 `[未运行]`/`[设计估算]` 合规；25 全 `[估算]±50%`/`[待验证]`/`[未运行]` 与 render-demo 7/7 `【代码事实】[原型未迁移]` 合规。
- **N-20（P2）**：R0 行号锚点随 v0.3 移位（见 X-35）：24:916 的 7 个行号中 7 个全部失效（如 `:594-595` 现为 617–618）；23:1283 的范围锚点同样偏移。按 R0-OPEN-09 改按行编号。
- **N-21（P2）**：引用语法：20:154 出现嵌套/缺分号的 `〔R0:C-02/SYS-0004；R0:C-03/CRATE-06；R0:C-04/BUD-SCRIPT/GATE-13〕`（首个 `R0:` 重复、`/GATE-13` 连写）→ 拆成 3 个 `〔R0:…〕`；节级伪行号 6 处：14:381/916 `C-02/FREQ`、16:172/525 `C-04/§4.7`、23:537 `C-02/SYNC` 与 `C-02/§2.2.2`、20:509 `C-03/CRATE-03 §3.1.1`、20:1035 `C-04/§4.2` → 改引最近行号（`SYS-0086`/`DEG-0x`/`TYPE-*`/`STG-*`）。
- **N-22（P2）**：25 锚点数 = **0**（audit：`anchors 0/0`；对比 14=14、16=7、20=72、23=72、24=95），21 万字正文证据仅到 `ART-B §x`/`X-AT §x`/`AP-xx`/`PF-xx` 与文件级 `prototype/render-demo/results/selftest.txt`。建议补 ≥10 条 `路径:行号`（selftest.txt/summary_table.md、`prototype-results.md` render-demo 节、`prototype/content-schema/results/validate.txt`、`prototype/script-bench/results/summary.txt`、`ext-research-pixelfx.md §…` 行号）。
- **N-23（P2）**：23:92 "D10 测试"（见 X-33）；另 23:251 "SnapshotChannel=1、SnapshotChunkSize=48*1024" 的 "Channel/ChunkSize" 为 34 术语，建议统一为 `net.snapshot_chunk_bytes=49152`（§7.4 已列）避免两名。
- **N-24（P2）**：16 §4.1 L699–703"验收五问"为释义改写，14 §10.6 L707–711 为 00 §6 口径的紧凑版，两者文字差异较大且都称引 00 §6 → 16 注明"释义版"或照引；16:1/§0 "门禁别名"与 M-08-1 "唯一编号"措辞统一（见 X-19）。
- **N-25（复核通过项，留档）**：算术抽查全对：20 `_lineage.ron` 66 边/78 节点（脚本复算 66/78 ✓）、201 = LOD 19/42/111/29 ✓、189 类目 50+9+22+25+8+9+8+15+10+9+12+12 = 189 ✓、40 = 25+3+12 ✓；25 过渡帧 416+141+24 = 581 ✓、64 色唯一/P60 `#ff3b30` ✓、high 108/128 MiB（更新后）✓、T0/T1/T2 300 种 ≈4,060 帧算式 ✓；14 截图 4×3×6=72 ✓；24 `economy_delta [-0.02,0.03]×4096 = [-82,123]` ✓；16 18 种神话 = 12 新 + 原 6 ✓。

---

## §4 逐章 audit 结果（`node workspace/scripts/audit_blueprint.mjs --doc NN`，19:32 复跑；25 于 19:38 复跑）

| 章 | CJK/下限 | audit E | audit W | 错误归类 | 警告归类 | 备注 |
|---|---|---:|---:|---|---|---|
| 14 | 19,922/5,000 | 1 | 6 | `broken_cross_ref`×1：L662 "见 26 章" → `target_planned_chapter_missing`（26 在飞，**预期**） | 无戳数字 203（112 行）；`not_found_mention` L271（合法：说明 EV-23/24 已改判）；term_review 4（camera-lod ×3 合法、`9600 万` L891 合法——已按 EV-23 改写为代码事实） | 锚点 14/0 失效；〔R0〕20 处；V-21/V-29/V-30/N-12…14/18 落此 |
| 16 | 23,646/5,000 | 1 | 7 | `forbidden_term`×1：L596 "用相机决定 LOD（C-03）" 属**禁止句语境误报**（原文"禁止提前做：…用相机决定 LOD"） | 无戳数字 213（129 行）；`not_found_mention` L844（合法：自检句"无【未找到依据】当事实"）；term_review：old-16b-manual ×4（L23/82/135/649 `TerrainBase` 16 B 语境合法）、camera-lod-mention L596 | 锚点 7/0；〔R0〕49 处；**改 L596 为"不得让相机决定 LOD"即可消 error**；V-21/22/24/25/27、X-19/20/21/22/26/32、N-12/13/24 落此 |
| 20 | 20,356/8,000 | 0 | 4 | — | 无戳数字 501（203 行）；term_review old-16b-manual ×3（L75/583/1037 合法：`≤16 B` 群代理/`RelRow` 语境） | 锚点 72（25 projectId + 47 external；25/25 校验通过）；〔R0〕19 处；X-23/24/32、V-23/25/26/28、N-15/16/21 落此；详见下"文件路径" |
| 23 | 26,355/5,500 | 0 | 2 | — | 无戳数字 199（83 行）；term_review old-16b L220（合法） | 锚点 72（4 synthesis 校验通过 + 68 external）；〔R0〕66 处；crossRefs 5/5 有效；V-19/20/29/30、X-28/31/33/35、N-17/20/23 落此 |
| 24 | 16,223/4,500 | 0 | 1 | — | 无戳数字 66（49 行） | 锚点 95（52 校验通过 + 43 external）；〔R0〕28 处；crossRefs 3/3 有效；X-31/35、V-29/30、N-20 落此 |
| 25 | 23,588/6,000 | 0 | 2 | — | 无戳数字 **822**（312 行，六章最高）；`not_found_mention` L52（合法：星之海分辨率"社区说法"） | **锚点 0**（N-22）；〔R0〕16 处；crossRefs 0（未用"见 NN 章"式）；**19:36 已更新：§9.3 L908 high 行改 `atlas_entities 4096²`、L911 关闭 Q-25-01、D-25-08 L1043 改口径** → V-14 型冲突已自修 |
| **合计** | — | **2** | **22** | 1 在飞章引用（预期）+ 1 禁用句误报 | 无戳数字 2,004 处（1,008 行；工具启发式，多为表格设计初值）；term_review 12；not_found 合法 3 | 逐章均 0 结构性错误（header/sections/word/C-GAP 全过） |

**20 章文件路径问题（实测）**：`blueprint.json` L128 `planned_new_chapters` 写 `20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md`，含 `/` 在 Windows/Linux 均被当作路径分隔符，实际落盘为**子目录** `20-内容数据大全-生物图鉴与交互规则(数百种生物/` + 文件 `几万条规则).md`（`ls` 确认 1,428→1,230 行文件在其中；19 章同病：`19-元素与网格物理(CA/气压/热/化学).md` → 多层子目录）。影响：`audit_blueprint.mjs --doc 20` 因按 `blueprint.json` 字符串 `resolve()` 仍可读（19:32 实测 0E/4W），但**全书模式**的 `unauthorized` 扫描（`readdirSync(DRAFT_DIR)` 顶层项 vs `presentFiles` 集合）会把顶层目录 `20-内容数据大全-生物图鉴与交互规则(数百种生物`（及 `19-元素与网格物理(CA`）判为未授权项；README/索引/跨工具按文件名匹配亦会失配。
**建议（二选一，推荐 A）**：A. 改名去 `/`：`20-内容数据大全-生物图鉴与交互规则_数百种生物与几万条规则.md`（19 落盘后同理 `19-元素与网格物理_CA-气压-热-化学.md`），同步改 `workspace/state/blueprint.json` L126/128 与任何索引/链接；B. 保留路径，在 `audit_blueprint.mjs` 的 `unauthorized` 判定加白名单：`presentFiles.some(f => f.startsWith(entry + '/'))` 即视为已授权目录（同时建议 `GATE` 脚本检查文件名不含 `/`）。

---

## §5 建议处置

### 打回重写：无（P0 = 0）——6 章均可留在 R2 全量

### 就地小修（P1，与 R2 全量并行，由各 owner 一次提交；建议顺序 23 → 16 → 20 → 14 → 24 → 25）
1. **23**（V-19、V-20；+X-28/X-33/X-35、N-17/N-20/N-23）：引 `C-03/NET-01` 并改快照按档 2/8/32/64 MiB、超时 30/30/90/180 s、D 1–4、补准入门控与快照必含五项；`HashReport` 改 50 tick `StateHash` + 低频 `world_hash`；L92 改 D11/测试名；关 O-23-08/11/16/17；删/替换 R0 行号锚点。
2. **16**（V-21、V-22、V-24、V-25、V-27；+X-19/21/22/26/32、N-12/13/24）：L205 13 列；L183 `HealthState`；L228 五字段 `Receipt`；L181/L25 九段→八阶段+9 类记录；确定性分级 `DetL1–3`；V3/V4 按 M-08-1 补名并改"唯一编号"；L161 `FD-01…FD-73`；L26/212 引 14 §6.1 并去 `【代码事实】`；L596 改写消 error。
3. **20**（V-23、V-25、V-26、V-28；+X-23/24/32、N-15/16/21）：`patch`→`overlay_ops`（M-08-6）；`ArtRef`→`ArtDef` 并处理 `sprite/palette` 与 3 个样例（Q-25-04 会签）；L76 去"九阶段"；`tool_req` 改 `flint_knife`/注别名；red_dragon `mode: None` lint 豁免 + `Reproduce.mode` 取值统一；L1129 占位链接；L154 引用块拆分；补 EV-P29…P32 标注。
4. **14**（V-21、V-27、V-29、V-30；+X-19/25/27/29/30、N-14/18）：§5.1 确定性 L1/L2/L3→`DetL1–3`；§1.4/O-14-09 按 ledger v1.2 改引 EV-P17…P35；O-14-01/02/11/15 关闭（M-08-1/M-01/M-08-2/13+02 已同步）；§10.2 V3/V4 注 M-08-1；L25 `CellFields`→`TerrainBase`；EV-DEMO-06 对齐 26；§1.3 表补 `MP-T*/MOD-T*/HK-T*/LLM-T*/T-MILE-*/T-HS-*`；`M-<NN>-xx` 命名表与 16/20/24/25 统一。
5. **24**（V-29、V-30；+X-31/35、N-20）：7 处 23 节号改 §2.2/§2.7/§5.2；R0 行号锚点改 `〔R0:…〕`；O-24-01、O-24-08 关闭；O-24-03（新类型入 02 登记簿 + 段 21 侧车 `briefs/meta` 需 R0 owner 确认）保留；`NarrativeMeta.test_mode` 入段 21 侧车仍待 R0 登记。
6. **25**（+X-25/26/34、N-22、V-29）：§9.4（及 10 §10.2 同步）`M0–M6` 美术阶段改名 `ART-P0…ART-P6` 免撞 16 的 `M0–M9`；L551 `StateMachineDef`→`StateTableDef`；§10.3/§13.4 引 EV-P17…P24 并改"未入 prototype-results/EV-P"句；补 ≥10 条 `路径:行号` 锚点；其余沿用 19:36 更新（纹理已对齐 M-03/M-08-7）。

### 留 R2 清单（P2 / 机械修 / 跨章收口）
- **X-25** 10 章对 25 的节号引用按 25 §11 映射表更新（10 为已完成章）；**X-29/X-30** 测试族与 MUST 命名收口（14 §1.3 + 26 登记）；**X-27** EV-DEMO 个数；**X-35/N-20** R0 行号锚点；**N-13** FD 计数口径（73 vs R0-OPEN-09 的"74"）交 13/主进程；**N-17/N-23/N-24** 文字级；**N-21** 伪行号。
- 20 章文件名去 `/` 或 audit 白名单（§4 末，主进程决定）；**25 的 822 条无戳数字**与其余 1,182 条汇总 warning 不逐格补戳，R2 由 25/20 owner 在表题统一标 `【设计】/[设计估算]`；26 落盘后核对 `events.jsonl` vs `events.log`（14 O-14-03）、检查点 200 vs 400（14 O-14-11→按 M-08-2 400）、`V1–V6` 旧映射（M-08-1）。
- 02 登记簿补 24 新类型（`LlmTaskKind/NarrativeLog/AdjudicationResult/NarrativeCmd/Budget/ReplayPolicy/SanitizeWarning/NarrativeNotice/ChronicleBrief`）与 25 新类型（`SpeciesArt/AnimDef/AtlasMeta/FrameMeta/FxDef/FxAct/PartDef/IconDef/BiomeArt/ArtGenJobSpec/ArtAssetRecord` 等，现仅 ArtDef 行 59）；20 的 `CreatureDef.patch` 改名后同步登记。

---

## §6 待主进程裁决 / 确认

**A. 晚到裁决（M-08 / R0 v0.3）执行性确认（均已可由裁决直接落地，非新争议）**
1. **M-08-1 V 门定义**：确认五门最终措辞 = "V0 垂直切片门、V1 demo 剧本、V2 数值/故事长跑、V3 性能/生态/灾害回归、V4 美术/截图/跨平台"；在此前提下 16 §1.4 与 14 §10.2 各按 §5 小改（或 16 仍主张 V3=性能压测、V4=跨平台/发布前，请主进程明示以谁为准）。
2. **M-08-2 与 R0 v0.3 的残留差**：R0 v0.3 `C-02/SYS-0086` 仍写"50 tick / 批次后立即：world_hash/PartsHash/StateHash"、`GATE-03` 仍写"每 50 tick world_hash/StateHash 逐字节一致"、`NET-01` 写"周期 StateHash（每 50 tick）"；M-08-2 则要求"world_hash 全图仅低频（400 tick/命令驱动），禁止每 50 tick 全图"。请裁决：由 12 章 R2 以 `HashCadence` 细化、R0 出 v0.4 把 SYS-0086/GATE-03 的"world_hash@50 tick"改为"StateHash@50 tick + world_hash@400 tick/命令驱动"（否则 14 §5.1、16、23 无法同时满足两者）。
3. **M-08-6 改名**：20 的 `CreatureDef.patch`→`overlay_ops`/`mod_ops` 与 02/25/20 样例同步由谁先动（建议 20 owner 一次提交 + 02 登记行同步；23 O-23-17 关）。
4. **M-08-5 `effects_enabled`**：默认关已裁 → 关 24 O-24-08；24 O-24-03 的段 21 侧车（`briefs/meta` 入段 21）与新增类型登记仍需 R0 owner 确认。
5. **M-08-4 D-23 系列**：已裁采纳 → 关 23 O-23-08/O-23-11；`#mp_checksum_excluded` 诊断 Fact 的 12 §8 清单由 12 owner R2 确认（与 M-08-2"叙事/诊断类 Fact 不进 world_hash"一致）。
6. **M-08-7 纹理预算**：25 已在 19:36 自修至 `high atlas_entities 4096² + 其余 ≤2048²（≤108 MiB）`，Q-25-01 关闭；仅需 10 §9.5 与 13 §7 复核措辞一致（无需裁决）。

**B. 仍需裁决/会签（延续或新增）**
7. **20 `art` 字段双源**：25 的 `CreatureDef.art`（`ArtDef`）+ `species_art.ron`（`SpeciesArt`）双表双向校验 vs 20 单表 `ArtRef`（Q-25-04）——请主进程定 schema 归属（建议 20 以 `ArtDef` 引用 25 的 `species_art.ron`，20 不另立 Ref）。
8. **25/10 美术阶段 `M0–M6`** 改名（建议 `ART-P0…ART-P6`）及 16 MUST-16-01 grep 白名单范围——请主进程确认改名方案，避免 16 门禁误报。
9. **20 `drops.rare` / `tool_req` 对账**：M-07-1 `knife→flint_knife` 是否由加载器做别名归一（若是，20 样例可不改只加注，但 `items_buildings_tech.sample.ron:377` 仍写 `knife`）；M-07-3 `pelt_white` 在内容表 `good: Luxury`（CONTENT_BUILDINGS_ITEMS_TECH:375）与"战利品默认不进 Luxury 槽"冲突——请 07/08/内容资产 owner 按 M-07-3 修内容表。
10. **跨章收口（在飞/已完成章）**：26 落盘后统一 `events.jsonl` vs `events.log`（14 O-14-03）、检查点 400 vs 200（14 O-14-11；M-08-2 已倾向 400）、`V1–V6 → V0–V4` 映射（M-08-1）；10 章按 25 §11 映射表改 25 节号（X-25）；`10 §6.3 AnimEventKind` 缺 `Death`（25 Q-25-03 / 10 §6.3 L566 已用 `(0,"death")`）由 10 owner 补；`02` 登记 24/25 新类型；`13` FD 计数口径（73 行 vs R0-OPEN-09 的"FD-01..FD-74"）。
11. **20 章文件路径**：改名去 `/`（推荐）或在 audit 加白名单——主进程定（§4 末）。
12. **20 内容归属/跨章**（延续 O-20）：O-20-01 K 类智慧种族归 06 `Person` 的边界（D-20-09 已自定，需 06/主进程确认）；O-20-04 规则求值 0.35–0.7 ms vs `STG-4U` 0.30 ms / `DEG-05` 20k/tick（13 O-13-10 已登记，待 M13 实测）；O-20-11 `diet` 写法 04/05/20 统一（`Plant(veg)` vs `Plant(lichen/Seaweed/Algae/Detritus)`、`Berries`/`Roots`）。
13. **23/24 可选边界**（延续）：23 O-23-02 专用服/中继是否 P2、O-23-03 主机迁移默认关、O-23-10 `display_only` 判定与记录位置；24 O-24-05 `narrative-dry-run`、O-24-07 参数规范串、O-24-09 合规、O-24-10 预算窗口口径（每 400 tick 滚动 vs UTC 日）与 `NarrativeMeta.budget` 是否入档。
14. **16 范围**（延续）：O-16-03 `I0–I6`↔`M/C/A/V` 映射与状态回写、O-16-05/06 `presim_ticks`/`spin_up_cycles` 换算、O-16-08 V0 需 `dragon` 示范神话与 V0 神力集作 M9 交付是否接受、O-16-10 2048² 基线在 M1 建立的张力、O-16-12 C-27 并行上限以 00 §6 为准。
15. **14 范围**（延续）：O-14-05 1000 年长跑（400,000 tick）是否采用宏观倍速替代口径、O-14-06 压力档 200,000 抽象人口去留、O-14-10 故障注入提交级子集、O-14-13 人工评审是否阻断合并、O-14-14 scenario/`wb_app` 截图目录布局、O-14-16 EV-R 编号分配。
16. **25 范围**（延续）：Q-25-06 首批神话/神祇 6+4 vs 14+8、Q-25-07 148 图标全画/T3 派生、Q-25-08 神力 41/51 图标、Q-25-10 `human_edit_ratio`、Q-25-11 中国《标识办法》离线资产适用性（法务）、Q-25-12 pixelfx MIT 占位、Q-25-14 11 章路径 `assets/atlas/atlas_ui.png` vs 25 `assets/art/atlas/*`。
17. **24 的 23 节号**（X-31）：已可由 23 现行结构单方面改，不需裁决，仅登记。

---

*审校：r2-early-review-wave34 子进程（只读）；报告落盘 2026-12-17 19:4x；未修改任何章节稿、CONTRACTS-R0、SHARED_CONTEXT 或其他文件（仅追加 INBOX 1 条与本报告 + SUMMARY）。*
