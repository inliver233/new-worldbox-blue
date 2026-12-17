# fix-r0v03-residuals 修订日志（R0 v0.3 跨文件残留回改）

> 日期：2026-12-18｜执行：fix-r0v03-residuals 子进程｜依据：`synthesis/blueprint/r0-v03-changes.md` §4 残留清单、`synthesis/blueprint/CONTRACTS-R0.md` **v0.3**、`synthesis/blueprint/SHARED_CONTEXT.md` §11（M-08-1…8）/§12（M-09 T-01…T-40）。
> 范围（仅本任务独占文件）：`从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md` 及 `.fusion-notes.md`；`synthesis/themes/12-save-determinism-replay.md`；`synthesis/themes/13-data-driven-modding-reverse.md`；各自 Agent Note（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-12-save-determinism-replay.md`、`…theme-13-data-driven-modding-reverse.md`）；`synthesis/blueprint/R1_CHAPTER_BRIEFS.md` 23 章任务卡；`synthesis/blueprint/CHANGES-R1.md` 追加行。**未改** 01–23/25 章节、`volumes/`、`CONTRACTS-R0.md`、`DECISIONS-BASELINE.md`、其他 themes/notes、`SHARED_CONTEXT.md`。
> 行号口径：下文 `R0:Lnnn` 指 `synthesis/blueprint/CONTRACTS-R0.md`（v0.3）当前行号；`SC:Lnnn` 指 `synthesis/blueprint/SHARED_CONTEXT.md`；`r0v03:Lnnn` 指 `synthesis/blueprint/r0-v03-changes.md`。文档正文按 R0 要求写**表行编号**（如〔R0:C-03/SAVE-21〕），不写死行号；本日志才记行号作审计依据。

## 1. 24 章 `24-LLM叙述层可选架构.md`

| 节/位置 | 旧 | 新 | 依据 |
|---|---|---|---|
| 头注（L3） | `CONTRACTS-R0 v0.2`；修订仅 2026-12-17 R1 | `CONTRACTS-R0 v0.3`；补 2026-12-18 回改记录（FreqSpec `sym`/`enabled`、M-08-2 哈希节奏、M-08-4/M-08-5、段 21/22 侧车、按行编号引用） | R0:L15,L317-326,L545；SC:L102-106 |
| §0 第 2 条（L8） | `Fact`（规则产生，进段 14 / 进 `world_hash`） | 进段 14；**改变世界事实的 `Fact` 进 `world_hash`，叙事/诊断类 `Fact` 不进**（M-08-2/M-08-4） | R0:L617-618；SC:L102,L104 |
| §0 第 8 条（L14） | 存档段号按 v0.2；未提 FreqSpec/哈希/effects_enabled/行号引用 | 按 v0.3 现行表（段 0–22）；新增 R0 v0.3 / M-08 同步要点 ①–⑤：`FreqSpec` 增 `sym`/`enabled`（`EVO`/`INTEGRATE` 显式 false，`NARRATIVE` 仍事件驱动例外不生成周期条目）；`StateHash`（每 50 tick）≠ `world_hash`（低频 `HashCadence`，默认 400 tick/命令驱动）+ `C-01/INV-09`；M-08-4；M-08-5 `effects_enabled` 默认关；`CONTRACTS-R0.md:行号` 改表行编号 | R0:L207,L244,L317-326,L342-427,L456,L545；SC:L102,L104,L105；r0v03:L53,L55,L57 |
| §1.1 来源（L26） | `CONTRACTS-R0.md:586-598` | `CONTRACTS-R0.md §3.4 表行〔R0:C-03/SAVE-14/21/22〕` | R0:L911（R0-OPEN-09）；r0v03:L53（Q6 24 章按行编号引用） |
| §1.2 `INV-24-10`（L43） | `hash01(world_seed, SystemId::NARRATIVE, fact.id, ...) < p_permille` | `stream(world_seed, SystemId::NARRATIVE, fact.id.0, fact.tick, SALT_NARRATIVE_TRIGGER).next_u64() % 1000 < p_permille`；注明 `salt` 为固定 `SaltTag` 非计数器 | R0:L440-456 |
| §1.2 `INV-24-12`（L45） | 默认 `effects_enabled=false`（未裁） | 补 M-08-5 裁决：首发默认关闭（仅叙述/记录启用）；重访条件＝回放测试通过且 08 章确认经济/外交无副作用 | SC:L105 |
| §2.1 crate/依赖/SystemId（L71-73） | `CONTRACTS-R0.md:469/495/250`；`NARRATIVE` 仅写 period=0 不生成 FreqSpec | 改 §3.1/§3.2 表行与关键边说明引用；补 R0 v0.3 分频口径：`FreqSpec` 字段 `sym/phase_in_step/budget_key/enabled`（RON 键 `sym/phase/budget`、`version: 3`、`EVO`/`INTEGRATE` 显式 false）；`NARRATIVE` 不因新增字段生成周期条目 | R0:L202,L207,L244,L251,L317-326,L342-427,L481,L517,L298-309 |
| §2.2 图（L87） | `hash01` | `stream`（5 参数派生） | R0:L441-449 |
| §2.2 线程规则 5（L117） | 未引 M-08-4 | 补 M-08-4：`NarrativeCmd` 归 24 定义、主机统一调用并广播 `NarrativeRecord`、H18 只读脱敏 | SC:L104 |
| §2.3 / §3.1 / §5.4（L369, L645） | `hash01` 描述触发 | 改为 `stream` 纯函数；回放按 `ExternalInput` 重放 | R0:L441-456 |
| §3.2 JSON 注（L496） | `briefs`/`meta` 为侧车（O-24-03） | 明确 R0 v0.3 §3.4 `SAVE-21` 现行表仍仅列 `Vec<NarrativeRecord>`、侧车未登记待 R2；`ExternalInput` 双落点/体积口径列 R0 §4 Q10 | R0:L617-618,L57；r0v03:L57 |
| §5.7 快照清单（L664-671） | 侧车行未标 R0 状态；无哈希节奏说明 | 侧车行补 R0 v0.3 状态；`ExternalInput` 行补双落点/体积待 R2；新增 M-08-2 哈希节奏段：`StateHash` 每 50 tick 轻量、`world_hash` 全图仅低频（400 tick/命令驱动 `HashCadence`，1024² 23.2 ms / 2048² 93.7 ms，禁止每 50 tick 全图），本章「不进 `world_hash`」指全图事实哈希；懒层按 `C-01/INV-09` 规范化 | R0:L159,L545,L253,L57；SC:L102 |
| §6.6 配置表（L768） | `narrative.effects_enabled=false` 无裁决说明 | 追加 M-08-5：首发默认关；重访条件 | SC:L105 |
| §8 接口表 12/02/23（L807-812） | 12/02 状态未提 M-08-2；23 行未提 M-08-4 | 12 行补 M-08-2 口径与 `ExternalInput` 待 R2；02 行标 R0 v0.3 无类型变更；23 行补 M-08-4 | SC:L102,L104；R0:L545,L617-618 |
| §11 依据表（L916） | `CONTRACTS-R0.md` v0.2 + 行号清单 | v0.3；按表行编号（`C-02/SYS-0084、C-02/FREQ；C-03/CRATE-12/15、TYPE-15/17、ID-02、SAVE-21/22；C-04/GATE-15`） | R0:L911 |
| §12 决策记录 `D-24-02/13/14` | 未标 M-08-2/M-08-5；侧车“待 R0 登记”；`L1` 旧称 | `D-24-02` 补 M-08-2；`D-24-13` 补 M-08-5；`D-24-14` 侧车标 R0 v0.3 未列待 R2（R0 §4 Q10）；`DetL1` 命名 | SC:L102,L105；R0:L617-618,L57 |
| §13.3 性能/内容门槛（L991） | 体积 `[待实测]` | 补 `ExternalInput` 双落点/体积口径、`--llm-replay strict` CI 预算列 R0 §4 Q10 | r0v03:L57 |
| §14 开放问题 #3/#4/#8 | #3 侧车待裁；#4 无 CI 预算；#8 `[待裁决]` | #3 补 R0 v0.3 §3.4 现状与 §4 Q10；#4 补 `--llm-replay strict` CI 预算列 Q10；#8 改 **[已裁决 2026-12-18（M-08-5）]**（默认关 + 重访条件） | SC:L105；R0:L617-618,L57 |
| §13.2 表（L984） | “按 v0.2 现行表” | “按 v0.3 现行表” | R0:L591-592 |

### 1.1 24 `.fusion-notes.md`
- 头注新增 R0 v0.3 对齐段（FreqSpec `sym`/`enabled`、M-08-2、M-08-4/M-08-5、侧车/双落点待 R2、锚点改表行编号）（依据 R0:L317-326,L545,L617-618；SC:L102-106）。
- §1 锚点台账 #1–#7：`CONTRACTS-R0.md:250/469/495/521/558/594-595/730` 等旧行号 → 按 `§2.2 / §3.1 / §3.2 / §3.3 / §3.4 / §4.6` 表行与〔R0:…〕编号；#1 补 `FreqSpec` `sym`/`enabled`（`EVO`/`INTEGRATE` false）与 `NARRATIVE` 例外；#6 补侧车与双落点待 R2；#7 补 M-08-2（依据 R0:L251,L481,L517,L543,L581,L617-618,L759；R0:L911）。

## 2. 专题 12 `synthesis/themes/12-save-determinism-replay.md`（+ Agent Note）

| 节/位置 | 旧 | 新 | 依据 |
|---|---|---|---|
| 头注新增修订段（L7） | 无 | 新增「R0 v0.3 / M-08 对齐修订」九条：`StateHash`≠`world_hash`（M-08-2）、`DetL1–3`、`INTEGRATE` 默认关 + `DeferredSettlement`、`INV-09` 懒层规范化、`salt` 固定 `SaltTag`（无计数器）、段 0–22 与 16/18 子区、`Ledger`/`corpses`/`meals`/`detritus_pool` 按 T-03 入 16B/18B（`Burns` 稀疏）、18D 增 `resources`/`gen_meta`（T-12）、`BlockPresence` 768 B/chunk（T-02）、`PathQueue` PATH-01、联机门控 `C-03/NET-01` | R0:L15,L118,L159,L207,L244,L298-309,L456,L492-500,L592,L601-619；SC:L102,L113-115,L124；r0v03:L40,L44-62 |
| 一句话结论（L11） | `L1`；档 | `DetL1`；段 0–22 引 R0；`StateHash` 轻量 vs `world_hash` 低频；积分默认关 | 同上 |
| 执行摘要（L17） | `L1`/`L2` 旧称；锁步 P2 再议 | `DetL1/DetL2/DetL3`；锁步 P2 须过 `C-03/NET-01` 门控 | R0:L492-500；SC:L102 |
| C12-02 代价（L76） | 盐计数器要入档（草案 12 段 17） | `salt` 固定标签非计数器；草案段 17 计数器作废，原段 17 只余 `world_seed` 并段 5 | R0:L452-455,L601 |
| D12-03 标题/正文、决策树/矩阵/他处 `L1–L3`（20 处） | `L1`/`L2`/`L3` | `DetL1`/`DetL2`/`DetL3`（确定性分级；模拟档位 `LOD0–LOD3`） | R0:L456 ⑥；r0v03:L24 |
| D12-05 裁决建议（L206） | 仅 P2 锁步原则 | 增写 R0 v0.3 锁步准入门控：同 `build_hash`+同平台/架构或 `DetL2`、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`Authority` 可切换、`D` 1–4 默认 2、按档快照 2/8/32/64 MiB 与超时 30/30/90/180 s | R0:L492-500,L890；r0v03:L13 |
| D12-08 裁决建议（L232） | 积分与逐步精算“误差界内等价”；做不到再改用延迟结算；`SimMode` 存草案 13 | 严格等价（DA-11：同 tick `world_hash` 相等；误差界只作观测）；`INTEGRATE` 默认关（`enabled=false`）、仅通过后启用、fallback=`DeferredSettlement`；存档段 10 `chunks_state`；模拟档位 `LOD0–LOD3` 由持久状态决定不看镜头；`EVO` 仅 `Background/Periphery` 持久分区 | R0:L207,L244,L456 ⑥⑦,L606,L748,L889,L890,L891；SC:L102,L113；r0v03:L12,L14 |
| A1 参数表 流键/多次抽取（L285-286） | salt 可单调计数器；`salt=0,1,2…` 计数器入段 17 | 固定 `SaltTag`；不同调用点不同 tag；无 salt 计数器入档 | R0:L452-455,L601 |
| A3 全节（L330-371） | `state_hash` 全图；采样 CI 每 40 tick/400 tick；估算 1–3 ms；有状态 RNG+salt 计数器；LLM `narrative_hash` | 增口径段：旧 `state_hash`=`world_hash`（全图事实哈希；仅低频，默认 400 tick/命令驱动 `HashCadence`；23.2/93.7 ms 实测；禁止每 50 tick 全图；`GATE-09` P99 不计）；`StateHash` 为每 50 tick 轻量增量（SYS-0086）；覆盖表更新（诊断/叙事 Fact 不进、`INV-09` 规范化、段 21 `narrative_log` 进 `file_hash`、`LOD` 不看镜头）；采样频率重写；失步格式加 `part` | R0:L159,L253,L456,L545,L617；SC:L102；R0:L844 |
| A4 段表（L395-410） | 研究稿旧段 id 1/2/3/…/254（meta/clock/ids/…/checksums）与 salt 计数器 | 增加「段号口径（R0 v0.3）」说明 + 完整 0–22（含尾 `file_hash`）对照表（0 magic … 16A–16E … 18A–18D … 20 mod_data / 21 narrative_log / 22 external_inputs）；增 R0-OPEN-10 与 T-03/T-12 子区归属注 | R0:L591-619；SC:L115,L124；r0v03:L48 |
| A6 回放格式（L487, L519, L524） | `kind=2 StateHash` 每 K tick 建议 400；录制范围录 LLM 命令并记 `narrative_hash` | 轻量 `StateHash` 每 50 tick + 全图 `world_hash` 检查点（默认 400 tick/命令驱动 `HashCadence`）；表行更新；录制范围改 `ExternalInput`（段 22）+ `Narrative` 进段 21 不进 `world_hash` 进 `file_hash` | R0:L253,L456,L617-618；SC:L102；24 章（段 22） |
| A9 错峰表（L605） | 非活跃块积分必须可逆/等价 | `INTEGRATE` 默认关、严格等价（DA-11）通过才启用、fallback `DeferredSettlement` | R0:L207,L748；SC:L113 |
| 行动项 M2/M7/S3/S6/S12/N1/N7（L689-728） | `salt` 计数器入档；StateHash 周期未分口径；`state_hash`/`narrative_hash`；L2 旧称；N1 未引门控；N7 允许“规则误差界内” | M2：固定 `SaltTag`、无计数器、`SystemId` 74 行；M7：轻量 `StateHash` + 低频 `world_hash` + `ExternalInput`；S3/S6/S12：`world_hash`/`StateHash`、`DetL2/DetL3`；N1：补 `C-03/NET-01` 门控与 `D`/快照/超时；N7：严格相等、误差界仅观测、默认关 | R0:L207,L253,L545,L492-500,L748；SC:L102,L113 |
| 覆盖缺口（L909-913） | `state_hash` 1–3 ms 估算；积分能否等价待验；`L1`/`L2` | 更新为 `world_hash` 23.2/93.7 ms 实测 + `StateHash` 需按 50 tick 预算实测；DA-11/默认关/`DeferredSettlement`；`DetL1`/`DetL2`/`DetL3` | SC:L102,L113；R0:L207,L545 |
| Agent Note（theme-12） | salt 计数器入档；旧段划分列表；`state_hash` 1–3 ms；积分“语义等价”；联机 P2 仅状态哈希；`L1`/`L2` | 同步固定 `SaltTag`/`DetL1–3`/`LOD0–LOD3`/`INTEGRATE` 默认关+`DeferredSettlement`/`StateHash`≠`world_hash`（M-08-2）/段 0–22 列表/T-02/T-03/T-12/`C-03/NET-01` 门控/`ExternalInput`/`narrative_log` 不入 `world_hash` | 同上 |

## 3. 专题 13 `synthesis/themes/13-data-driven-modding-reverse.md`（+ Agent Note）

| 节/位置 | 旧 | 新 | 依据 |
|---|---|---|---|
| 头注（L3） | 仅 R2-04/v0.2 对齐 | 追加「R0 v0.3 对齐」①–⑤：M-08-3 last-wins（SS14 首父优先仅对照/superseded）、M-08-6 `PatchOp` 消歧（20 章 `overlay_ops`/`mod_ops`）、`FreqSpec` `sym`/`enabled`（`freq.ron` v3；Mod `SYS-8000` overlay）、`BUD-SCRIPT` 当前 0 / P3 条件预留 ≤0.4 ms、段 0–22 权威（`mod_data` 段 20 / `mods` 17 / `patches` 19） | SC:L103,L105,L106；R0:L268,L317-326,L707,L757,L613-616；r0v03:L26,L34-41 |
| C2 结论/机制/适用条件（L54-58） | 多父“首父优先”（SS14 照搬） | 自研裁 last-wins（按拓扑/声明序，后声明父覆盖前父，同层同字段冲突报诊断，M-08-3）；SS14 首父优先仅作对照；`PatchOp` 仅 `wb_mod` 闭集操作（M-08-6） | SC:L103,L106 |
| F1 裁决建议 ①③④ + 新增⑤（L154） | 未消歧 `PatchOp`/`overlay_ops`；未写 FreqSpec/Mod SystemId；BUD-SCRIPT 未写 | ① 补 M-08-6；③ 保留 deferred 与 M-05；新增⑤：`FreqSpec` `sym`/`enabled`（v3，缺省 true，`EVO`/`INTEGRATE` false）、Mod 系统 `MOD(id)` `0x8000–0xFFFF` 经 `freq.ron` overlay 登记且未声明不得调用模拟随机、`BUD-SCRIPT` 当前 0 | R0:L268,L317-326,L707,L757；SC:L105,L106；r0v03:L26 |
| F3 裁决建议（L168） | `CONTRACTS-R0 v0.2 SAVE 表` | `v0.3 现行 SAVE 表〔R0:C-03/SAVE-20〕`（段 0–22，不写死数字） | R0:L592,L616 |
| P4 表 `inherit`（L309）+ 新增 M-08-6 注（L317） | 多父“后者覆盖前者”或“首父优先”必须二选一 | 明确自研取 last-wins（M-08-3）；新增命名消歧注：`PatchOp` 仅 `wb_mod` 闭集补丁操作，20 章 `CreatureDef` 丁字段 R2 改名 `overlay_ops`/`mod_ops` | SC:L103,L106 |
| P8 说明（L371） | `0.4 ms 子预算仅作 P3 条件性预留、不进 13/23 主线预算` | `BUD-SCRIPT` 当前为 0；若 P3 重访通过按 M-05 条件预留 ≤0.4 ms，不进 13/23 主线预算（引 R0 C-04/BUD-SCRIPT、GATE-13） | R0:L707,L757 |
| 决策矩阵 继承/存档（L449, L453） | 首父优先；`R0 v0.2 SAVE 表行号` | last-wins（M-08-3）+ `PatchOp`（M-08-6）；`R0 v0.3 现行表段 0–22` | SC:L103；R0:L592 |
| 避坑 1（L460） | 规避写死“首父优先、列表替换” | 规范写死自研 last-wins（M-08-3；SS14 首父优先仅对照）+ 列表替换 | SC:L103 |
| 行动项 M2/M6（L489, L492） | M2 首父优先；M6 v0.2 SAVE 表 | M2 last-wins + `PatchOp` 消歧/`overlay_ops`；M6 v0.3 现行 SAVE 表（段 0–22） | SC:L103,L106；R0:L592 |
| 覆盖缺口 deferred 事项（L672） | `0.4 ms 子预算仅作 P3 条件性预留` | `BUD-SCRIPT` 当前 0；P3 重访通过按 M-05 条件预留 ≤0.4 ms；不进 13/23 主线预算（引 R0 行号） | R0:L707,L757 |
| 附录索引（L726） | v0.2〔SAVE-17/19/20〕 | v0.3（SAVE-17/19/20、SYS-8000、FREQ、BUD-SCRIPT/GATE-13、§11 M-08-3/M-08-6）并引本日志 | R0:L268,L707,L757；SC:L103,L106 |
| Agent Note（theme-13） | 多父首父优先；v0.2 SAVE 表；`0.4 ms` 旧措辞 | 第 1 条改 last-wins（M-08-3）+ M-08-6；首段/第 6 条改 v0.3 现行表 + `FreqSpec` `sym`/`enabled`/`SYS-8000`；第 7 条改 `BUD-SCRIPT` 当前 0 + 条件预留 ≤0.4 ms + GATE-13 | 同上 |

## 4. `R1_CHAPTER_BRIEFS.md` 23 章任务卡（§2.24）

| 位置 | 旧 | 新 | 依据 |
|---|---|---|---|
| 联机 ② | `CommandKind{Player,Mod,Narrative,Net}` | 来源由 `Issuer` 承载；`CommandKind` 仅动作类型（**以 R0 v0.3 为准**，〔R0:C-03/TYPE-15〕） | R0:L543,L552；r0v03:L55（Q8） |
| 联机 ③ | 周期 `world_hash` + `PartsHash` | **以 R0 v0.3 为准**：每 50 tick 轻量 `StateHash` + 低频全图 `world_hash`（400 tick/命令驱动 `HashCadence`，M-08-2） | SC:L102；R0:L545；r0v03:L55 |
| Mod ⑥⑦⑨ | 补丁操作未注 last-wins/消歧；P3 可选 WASM（wasmtime + WIT + fuel）；段 20 `mod_data` 单写 | **以 R0 v0.3 为准**：last-wins（M-08-3）、`PatchOp` 消歧（M-08-6）；`wb_script` 保留名不创建、`BUD-SCRIPT` 当前 0、P3 重访通过时 wasmi 默认/wasmtime 仅离线/Rhai ≤~20 次/tick、条件预留 ≤0.4 ms；`FreqSpec` `sym`/`enabled` + `SYS-8000` overlay；段 0–22 现行表（`mods` 17/`patches` 19/`mod_data` 20） | R0:L268,L317-326,L475,L707,L757,L613-616；SC:L103,L105,L106；r0v03:L55 |
| 接口契约 + 新增校准条目 | `wb_api/wb_mod/wb_script/wb_net`；存档段 20；`world_hash` 与 `PartsHash` | `wb_script` 保留名不创建；存档段 17/19/20（按〔R0:C-03/SAVE-*〕）；`StateHash`/`world_hash` + `PartsHash`（M-08-2）；新增「【R0 v0.3 校准】」条目汇总以 R0 v0.3 为准 | R0:L475,L492-500,L613-616,L759；R0:L915（R0-OPEN-13） |

## 5. CHANGES-R1.md 追加行
- 追加 4 行：`24 LLM叙述层可选架构（R0 v0.3 残留回改）`、`专题 12（修订）`、`专题 13（修订）`、`R1_CHAPTER_BRIEFS 23 章任务卡（R0 v0.3 校准）`（仅追加，不改他人行）。

## 6. 验证

- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`
- `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts` → `ok: 20 note(s) verified`
- 24 章残留检查：`CONTRACTS-R0.md:数字` 引用 0 处（全部改表行编号）；`v0.2` 仅历史语境（02 章落盘历史、任务卡旧号说明）。
- theme 12 残留检查：旧 `L1/L2/L3` 独立写法 0 处（统一 `DetL1/DetL2/DetL3`）；`state_hash` 仅保留在历史伪代码标识符/旧称说明；`salt 计数器入档` 已标注作废；段表已替换为 R0 0–22 对照。
- theme 13 残留检查：`首父优先` 仅出现在 SS14 证据/“仅作对照”语境；`v0.2` 仅历史对齐说明；`0.4 ms` 均伴随“当前 0 / 条件预留”。

## 7. 遗留 / 未决（不在本任务权限）
1. R0 `C-04/MEM-05` 96 B/chunk 旧算术错：按 T-02 应为 `BlockPresence` 768 B/chunk（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB）——R0 v0.3 文本当日未同步勘误（仍写 96 B/chunk，见 R0:L723），须主进程回写 R0（本任务不得改 `CONTRACTS-R0.md`）。
2. R0 §3.4 仍将 `corpses`/`meals`/`detritus_pool`/`Ledger` 列为 18D 待裁（R0:L592,L614、R0-OPEN-10），而 M-09 T-03 已裁入 16B/18B；待 12 owner 登记/主进程同步 R0 与 R0-OPEN-10 关闭。T-12（18D `resources`/`gen_meta`）同理待回写。
3. 24 章段 21/22 侧车（`briefs`/`meta`）与 `ExternalInput` 双落点/体积口径、`--llm-replay strict` CI 预算：R0 §4 Q10 列待 R2；本次仅标状态未私裁（`meta`/`briefs` 仍按 O-24-03）。
4. 08 章 `overlay_ops`/`mod_ops` 改名（M-08-6）与 23 章 D-23 系列落地属其他 owner 章，本任务未改。
5. 13 章 R1 稿（planning 0.80/FD-01..FD-74/时间轮 4096）、09 章路径口径、10/15 章“视野内/镜头内”LOD 等 R0-OPEN-09/12 项归 R2/其他 owner，本任务范围外。
6. 本日志与 CHANGES-R1 追加行、以及盘上改动若在工作期间被主进程并发提交，以 HEAD 中最新内容为准；未做任何 git 操作（子进程不碰 git）。
