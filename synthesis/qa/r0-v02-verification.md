# R0 契约 v0.2 独立核验报告（r0-v02-verification）

> 核验对象：`synthesis/blueprint/CONTRACTS-R0.md` **v0.2**（2026-12-17 19:07 落地，核验快照为盘上 19:14:44 终稿；核验期间 R0 子进程/主进程在 19:10–19:20 持续并发更新，已等待 3 分钟稳定后取快照）。
> 快照指纹（MD5 / 大小 / mtime）：`CONTRACTS-R0.md` a3ea21561bc1513c373df5dcfeba96fe / 143,752 B / 19:14:44（880 行）；`r0-v02-changes.md` 3d60974ffb3932c252b016e63e1a370f / 19:15:04；`DECISIONS-BASELINE.md` 00bbfb3466deec9251801981153971a8 / 19:15:05；`CONFLICT_ADJUDICATION.md` b693a2160080bcbdaf42efe0ec66be53 / 19:15:07（含新增 §F）；`SHARED_CONTEXT.md` 7d18a31d337f0c55d06c81a26281ad6a / 19:18:15；`PERF_BUDGET.md` 19:23:15（v1.1）；`evidence-ledger.md` 19:19:16（v1.2）。
> 核验方式：只读审查 + 脚本化核对（SystemId 连续性/唯一性、`freq.ron`↔SYS 表逐条比对、预算表加总、存档段连续性、TYPE/SAVE/CRATE/H 行数）；未修改 CONTRACTS-R0 与其他契约文件；仅写本报告、SUMMARY 并追加 INBOX 1 条。
> 上游输入：`synthesis/qa/decisions-redteam-review.md`（RT-01…RT-26，P0 8/P1 12）、`synthesis/qa/theme-review-round2.md`（R2-01…R2-22）、`synthesis/blueprint/INBOX.md` 2026-12-17 条目（r1-ch01/ch04、ext-aiart、content-bestiary、r1-ch06、proto-script-bench、volume-04/05/06 等）、`SHARED_CONTEXT.md` §9（M-01…M-06，另 19:18 版新增 §10 M-07）、`DECISIONS-BASELINE.md` §4（已改索引）、`CONFLICT_ADJUDICATION.md` §F（F-01…F-12）。

---

## 0. 总体结论

**判定：PARTIAL（方向正确、表体自洽，但红队 4 项 P0 与 2 项 P1 未闭合，且“主进程裁决落痕”与口径残留需在 R1 波 1/R2 前收口）。**

- CONTRACTS-R0 v0.2 **表体质量明显提升**：C-01 16 B 注册表、C-02 74 行 SystemId（与 `freq.ron` 69 条/62 个周期系统机器核对 0 失配）、C-03 crate 依赖无环且表↔图一致、C-03 存档段 0–22 连续、C-04 四列预算机器加总精确（512²=2.00 / 1024² 常规=2.32、峰值=4.00 / 2048²=8.00 ms；2A+2B、4U+4P 子项均合得上）、§6 变更记录 + §6.1 `R0-DEC-01..13` + §7 `R0-OPEN-01..10` 齐全；`CONFLICT_ADJUDICATION.md` §F、`r0-v02-changes.md`、`DECISIONS-BASELINE.md` §4 索引化、`PERF_BUDGET.md` v1.1（§3.3 旧数已自标 `deprecated (R0 v0.2)`）、`evidence-ledger.md` v1.2（EV-P01…P35 + 第七类原型戳）、`theme-02/07/10/11/13/17/20` 修复均已落盘。
- **但仍有 4 项红队 P0 未闭合**（与 v0.2 生效与否直接相关）：
  1. **D-01r/A-01r 未落裁决文本**：12 字段（含 `resource`）、`state[7:4]=stage`、`flags.SNOW`、`TerritoryChunk` 仅由 CONTRACTS-R0 自行宣布（`CONTRACTS-R0.md:22,64,73,89-91,99,114`），`CONFLICT_ADJUDICATION.md` 的 A-01/D-01 原文仍为 10/11 字段（`:8,59`）、`SHARED_CONTEXT.md` §5/§8 摘要未同步（`:48,71`）、§F（F-01…F-12）无此项；且 `CONTRACTS-R0.md:21` 写“与 D-01 完全一致”与 `:22`“D-01 11 字段清单作废”自相矛盾。
  2. **RT-04（D-02 积分）未闭合**：`SYS-0018 INTEGRATE` 仍每 8 tick 活跃（`:206`），`freq.ron` 无默认关（`:361`），§2.4 规则⑦ 无“默认关/DA-11 严格等价/fallback=DeferredSettlement”（`:453`），`GATE-04` 未写“未通过则禁用”（`:728`）；`r0-v02-changes.md:133` 自列 P6 待 R2。
  3. **RT-06（D-04 锁步门控）未闭合**：R0 v0.2 与 §F 均未涉及，`CONFLICT_ADJUDICATION.md:62` 仍是 48KiB/50,000/120s 旧数；`r0-v02-changes.md:134` 自列 P7。
  4. **RT-07（D-07 Auto-Evo）未闭合**：`SYS-0076` 仍写“离屏生态区”、随机缺 `step`/排序归约/区域子种子（`:243`），`CONFLICT_ADJUDICATION.md:65` 与 `SHARED_CONTEXT.md:77` 仍“离屏 Auto-Evo-lite”；`r0-v02-changes.md:135` 自列 P8。
- **M-01/M-02/M-03 已由 SHARED_CONTEXT §9 覆盖**（`:84-89`），R0 v0.2 与其不冲突（R0 仅用 C0/C1/C2 档名 `:622-624`；MEM-08 ≤128 MiB 与 high≤128 一致 `:706`）；但 `r0-v02-changes.md:135,137` 仍把群系语义与内容规模列为“待 R2 裁决”，属状态过时。

| 核验清单 | 判定 | 一句话 |
|---|---|---|
| 1. TerrainBase 16 B 注册表 | **PARTIAL** | 表体 12 字段/偏移/位域/flow_dir/resource/无 rsv 全部正确且自洽；但 12 字段/stage/SNOW 缺上游 D-01r/A-01r 落痕，`:21` 与 `:22` 自相矛盾；v0.1→v0.2 差异已记录（C-01 未改字段，`:22`、§6） |
| 2. SystemId 全表 | **PASS** | 74 行（核心 73+Mod 1）、无重复、区间连续、8 阶段归属与 `freq.ron` 69 条/62 系统 0 失配；`BATTLE→COMBAT+WAR`；新增 10 个（7+`RELATION/MOOD/REPRO`）；`wb_script` 保留不建；crate 表无环且与依赖图一致（P2：FreqSpec 结构字段名与 RON 键不一致） |
| 3. 存档段 0–22 与 12/23/24 任务书 | **PARTIAL** | R0 段表 0–22 连续、段 11 `jobs_ops`/18C/18D/16C/16D/20/21/22 明确；ch12/23/24 正文（19:19 稿）已对齐；但 23 章任务卡、theme-12 旧段表、ch13 FD 表（缺 10 个 SYS）、ch12/ch24 行号引用仍冲突（见 §4 清单） |
| 4. 预算表 | **PARTIAL** | 四列合计与子项机器核对全对，2b 0.50 纳入 2a+2b，GAP-P17 关闭口径（规划峰值 0.80=0.30+0.50、常规 0.50=0.20+0.30，PathQueue 1.0 峰值上限、常规 0.20–0.40 摊销）写入 §4.2.1/§4.3/GATE-08/DEG；但 BUD-SCRIPT 0.10–0.20 vs M-05 0.4 ms vs §3.1.1 0.2–0.4 ms 三处不一致；GATE-08/DEG 仍以墙钟为硬判据与 R0-DEC-13 张力；PB §3.3 旧值的废弃只在 PB v1.1 自标、R0 未直标 |
| 5. 红队 P0 8 / P1 12 | **PARTIAL** | P0：3 PASS（RT-01/03/08）、3 PARTIAL（RT-02/05/07）、2 FAIL（RT-04/06）；P1：4 PASS（RT-09/13/18/20）、5 PARTIAL（RT-10/11/14/17/19）、3 FAIL（RT-12/15/16） |
| 6. 内部矛盾扫描 | **PARTIAL** | 表内数字/编号 0 处合计错误；发现 1 处自相矛盾（`:21` vs `:22`）、5 处口径/命名不一致、3 处跨文件/行号失效（详见 §5） |

**残留 P0：4 项；残留 P1：10 项**（编号 `R0V-P0-xx` / `R0V-P1-xx`，见 §6）。

---

## 1. 逐项核验

### 1.1 TerrainBase 16 B 注册表（清单 1）——PARTIAL

证据（`CONTRACTS-R0.md` 快照行号）：
- `:41-58` `#[repr(C)] TerrainBase` 12 字段：`biome@0`、`resource@1`、`elev@2..3 (i16)`、`water@4`、`moist@5`、`temp@6 (i8)`、`veg@7`、`tree@8`、`flags@9`、`flow_dir@10`、`state@11`、`owner@12..15 (u32)`；`size_of == 16`、`align == 4` 编译期断言。
- `:61-74` `C-01/H-01..H-12` 12 行，偏移与字节数逐项与结构体一致；`INV-01`（`:151`）断言偏移序列 `0,1,2,4,5,6,7,8,9,10,11,12`。
- `state` 位：`:73` 与 `:87-91` —— `C-01/STATE-01` 位 1:0 `fire`（0/1/2 焦土/3 保留）；`C-01/STATE-02` 位 3:2 `ice`（0/1 薄/2 厚/3 保留）；`C-01/STATE-03` 位 7:4 `stage`（0 稳定/1–7 退化/8–15 恢复）✓
- `flags`：`:95-104` `FLAG-00..07` = `FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7`，`:71`、`:93` 明示“不再含火/冰位”；`SNOW` 是雪盖不是冰（`:99,106`）✓
- `flow_dir`：`:72` 高 3 位方向 0–7、低 5 位 `flow_level`（0=无下游 1–31），禁止 `8<<5`；`:78-81` `H-10A` 给出 `&0x1F`、`>>5`、`level==0→dir==0`、`RiverClass` 阈值（Creek/Trunk/Great/Mega）✓；`river_flow` 删除/派生（`:125`）✓
- `resource`：在热层偏移 1（`:64`，`H-02`；资源码 `H-02A` `:76`）✓；`rsv`：全表不存在，仅 `:22` 以“作废写法”出现 ✓
- 暖层：`W-01 EcoDynamic` 64×64 2 B/格（可选 3 B）、`grazed` 每 10 tick 衰减 1（`:112`）；`W-02 ElemChunk` 4 B/格持久+`moved` 128 B 瞬态、v1 24 种（`:113`）；`W-03 TerritoryChunk` 5 B/格（`:114`）；`W-04 Burns`/`W-05 HeatSources` 稀疏（`:115-116`）；`W-06` 禁止 HashMap 迭代序（`:118`）✓
- v0.1→v0.2：C-01 字段/偏移/位域逐字节不变、编号稳定（`:22`）；`r0-v02-changes.md:12` 列为改动 #2；§6 v0.2 行（`:823`）未把 C-01 列为数值变更 ✓

与 A-01/D-01/M 裁决一致性：
- 语义方向与 A-01/D-01 一致（`state` 火/冰唯一权威、`flags` 去火/冰、`grazed/recover` 入暖层、`shadow` 派生、删 `river_flow`、`flow_dir` 低 5 位等级、16 B/格）；`grazed` 10 tick 与红队 RT-07 建议一致。
- **不一致/未落痕处**：`CONFLICT_ADJUDICATION.md:8`（A-01 10 字段）、`:59`（D-01 11 字段、无 `resource`、`state` 位 4–7 未定义）与 `SHARED_CONTEXT.md:48`（A-01 摘要仍写 `rsv→state`，无 resource/SNOW/stage）、`:71`（D-01 摘要无 resource/stage）**未按 v0.2 修订**；`CONFLICT_ADJUDICATION.md` §F（`:82+`，F-01…F-12）没有 12 字段/stage/SNOW 的裁决条目；`SHARED_CONTEXT.md` §9 M-01…M-07 亦未涉及字段表。`CONTRACTS-R0.md:21`“与 **D-01 完全一致**”与 `:22`“D-01 11 字段清单……作废”矛盾。
- R-WX WX-02 对 `state` 位 4–7 与 `flags` bit7 FLOOD 的争用：被 `C-01/STATE-03`（stage）与 `FLAG-07 SPARE7` 覆盖，结论方向正确（红队 RT-02 期望），但未在裁决文本中写“拒绝/延后”一句。

### 1.2 SystemId 全表（清单 2）——PASS

脚本核对（对 880 行快照）：
- 表行 **74**（核心 73 + `SYS-8000 MOD` 1）；十六进制无重复、单调；核心区间集合 = `{0x0001–0x0004, 0x0010–0x0019, 0x0020–0x0021, 0x0030–0x0034, 0x0040, 0x0050–0x0054, 0x0060–0x0078, 0x0080–0x008A, 0x008B–0x0094}`，**连续无缺号**；保留区 `:269` 列到 `0x0095–0x009F` 并注明 v0.2 新分配 10 行。
- v0.2 新增：`0x008B WIND`（`:257`）、`0x008C IGNITE`（`:258`）、`0x008D SPAWN`（`:259`）、`0x008E PATH_TIE`（`:260`）、`0x008F RUMOR`（`:261`）、`0x0090 CONTENT_GEN`（`:262`）、`0x0091 DOOM`（`:263`），另 `0x0092 RELATION`（`:264`）、`0x0093 MOOD`（`:265`）、`0x0094 REPRO`（`:266`，来源 r1-ch06）。
- `BATTLE` 拆分：`SYS-0052 COMBAT` 阶段 6（`:218`）＋`SYS-006B WAR` 阶段 7（`:232`），别名表 `:275`“不再存在 BATTLE 单号”✓
- 8 阶段归属：`STAGE-01..08` + `STAGE-IO`（`:174-184`）；`:172` 明确“8 阶段（+ Publish I/O 子步），不得写成 9 阶段/9 步”；表内每行“归属阶段”与 §2.2.2 各阶段清单逐项一致（脚本核对 0 失配）。
- §2.2.2（`:291-308`）：周期系统 2+9+2+6+1+5+30+7 = **62**，例外 11（`SCRIPT/HAZARD/REHYDRO/SPAWN/SAVE/NAMING/NARRATIVE/DIAGNOSTIC/WORLDGEN/CONTENT_GEN/STATS`）+ Mod 1 = **74** ✓（脚本核对一致）。
- `freq.ron` 草案（`:341-425`）：**69 条 `FreqSpec`、62 个不同 sym**，与 §2.2.2 周期系统集合完全相等（无缺无多）；每条 `sys` 十六进制、`phase`、`budget` 与 §2.2 表/§4.3 `BUD-*` 逐条一致；周期均属允许表 `{0,1,2,3,4,8,10,16,40,50,100,400}`；0 失配。
- `wb_script` 保留不创建：`CRATE-06` 标“保留名，不创建；仅 `wb_api` 端口预留；I-01 B adopted，C-lite/D deferred”（`:472`）；`SYS-0004 SCRIPT`“保留未启用”（`:197`）；`BUD-SCRIPT` 当前 0（`:687`）；`GATE-13` 改保留门禁（`:737`）；`wb_app`/`wb_headless` 依赖列注明“不含 `wb_script`”（`:479-480`）；依赖图注（`:501`）；`CRATE-15` CI 规则（`:504`）。
- 时间轮：`C-02/WHEEL-01` 4096 桶（`:427`），13 章 1024 桶口径标作废；`SYS-0078 AUTO_SAVE` 固定游戏时间（`:245`）。
- crate 表（`:465-480`）与依赖图（`:491-502`）一致性逐项核对：`wb_sim→{wb_core,wb_api,wb_world,wb_path,wb_data}`、`wb_path→{wb_core,wb_api,wb_data}` 不依赖 `wb_world`、`wb_world→{wb_core,wb_api,wb_data}`、`wb_data→{wb_core,wb_api}`、`wb_api→wb_core`、`wb_save→{wb_core,wb_api,wb_world,wb_data}`、`wb_net/wb_narrative→{wb_core,wb_api,wb_save}`、`wb_mod→{wb_core,wb_api,wb_data}`、`wb_render→{wb_core,wb_api,bevy_*/wgpu}`、`wb_app→{wb_core,wb_api,wb_sim,wb_save,wb_render}`(+feature mod/net/narrative)、`wb_headless→{wb_core,wb_api,wb_sim,wb_save,wb_world,wb_path,wb_data}`(+可选)；**无环**（拓扑：wb_core < wb_api < wb_data < {wb_world, wb_path} < {wb_sim,wb_save} < {wb_net,wb_narrative} < {wb_app,wb_headless}；wb_render 仅挂 wb_core/wb_api）✓
- 版本/环境：`BEVY-01`=Bevy 0.20.1（`=0.20.1`，触发 `=0.18.1` 条件，`:486`）、`ENV-01` Rust 1.100.1/edition 2024 等（`:487`）✓ 与 §F-02 一致。
- 类型/存档计数：TYPE-01..34 共 34 行；SAVE-00..22 + FOOTER；H 12 行；CRATE 14 行。
- **P2 瑕疵**：`FreqSpec` 结构（`:316-323`）字段为 `sys/variant/period/stagger/phase_in_step/budget_key`（无 `sym`、无 `enabled`），而 `freq.ron`（`:348+`）用 `sym`、`phase`、`budget`，且 `:406` 注释 `enabled=false 默认`、`:303` 写“置 `enabled=false`”——结构体与 RON 键名/字段不一致。

### 1.3 存档段 0–22 与 12/23/24 任务书（清单 3）——PARTIAL

R0 表体（`CONTRACTS-R0.md:575-609`）：
- 段 0–22 连续 23 段（脚本核对 `SAVE-00..22` 编号=段号），`SAVE-FOOTER` 不计段号；`SAVE-10 chunks_state`、`SAVE-11 jobs_ops`（含 `ops` 窗口 W=4096/硬顶 65536，`:593`）、`SAVE-14 facts`（`:596`）、`SAVE-16 world_state`（16A–16E：含 16C `ScheduledOp/PowerState`、16D `FaithState/DoomRun`，`:598`）、`SAVE-17 mods`、`SAVE-18 terrain`（18A 热层/18B 暖层/18C 元素/18D `gen_version/gen_t/edit_log/warm_alloc`，`:600`）、`SAVE-19 patches`、`SAVE-20 mod_data`（`:602`）、`SAVE-21 narrative_log`（`:603`）、`SAVE-22 external_inputs`（`:604`）。
- v0.2 统一声明 `:578`：`jobs_ops` 归 11、`edit_history→18D edit_log`、`weather_hazard→16C`、`faith_myth→16D`、`elem_layer→18C`、BL-C-26 的 23–28 与 BL-C-23 段 26 作废 ✓。
- `world_hash`/`file_hash` 列：`narrative_log`/`external_inputs` 不入 `world_hash`、入 `file_hash`（`:603-604,607`）✓ 与 24 章一致。

与 12/23/24 章正文/任务书/专题对照结果见 §4 冲突清单（结论：正文 ch12/23/24 已对齐，任务书 ch23、theme-12、ch13 FD 表、若干行号引用未对齐）。

### 1.4 预算表（清单 4）——PARTIAL

脚本解析 `C-04/STG-*`（`:635-648`）逐列加总：

| 档位 | 表内 STG-SUM | 脚本加总（8 阶段+PUB） | 子项核对 |
|---|---:|---:|---|
| 512² 峰值 | 2.00 ms | 2.00 ms | 2A 0.15+2B 0.25=0.40 ✓；4U 0.15+4P 0.35=0.50 ✓ |
| 1024² 常规 | 2.32 ms | 2.32 ms | 2A 0.30+2B 0.25=0.55 ✓；4U 0.20+4P 0.30=0.50 ✓ |
| 1024² 峰值 | 4.00 ms | 4.00 ms | 2A 0.60+2B 0.50=1.10 ✓；4U 0.30+4P 0.50=0.80 ✓ |
| 2048² 峰值 | 8.00 ms | 8.00 ms | 2A 0.60+2B 1.50=2.10 ✓；4U 0.40+4P 1.40=1.80 ✓ |

- 2b 0.50 ms 已纳入 2a+2b（`STG-2B` `:637` 0.50、`STG-2` `:638` 1.10；`BUD-ENV-B` `:679` 0.25/0.50）✓
- planning：v0.1 的“1.00=0.30+0.70”已按 v0.2 §4.2.1 改为 **0.80=4U 0.30+4P 0.50**（`:640,642,650-655,680-681`），与 PB §3.3 的 0.80/0.50/0.30 一致；13 章旧值 1.00/0.70 标为 R2 必改（`:654,875`，`r0-v02-changes.md:120`）✓
- PathQueue 守卫：`GATE-08`（`:732`）`path_ms_p95 ≤ 1.0 ms` 标“峰值上限/硬守卫；常规摊销 0.20–0.40、规划内峰值子预算 0.50”；`DEG-03/04`（`:665-666`）>0.40/0.50 节流、>1.00 熔断；`§4.2.1` `:653` 给出 `MAX_PENDING_REQUESTS=4096`、单片 64 扩展、`>1.0 ms` 熔断 ✓（与 PB/09 §10/SA 参数一致）
- 降级触发 `DEG-01..07` 新增（`:659-670`）；预算语义“墙钟仅验收目标/降级触发/遥测、逻辑调度用固定工作量”入 §4 引言（`:613`）与 `R0-DEC-13`（`:859`）
- BUD 表（`:672-689`）1024² 列改“常规/峰值”，逐行与 STG 对应：CMD 0.02/0.05、ENV-A 0.30/0.60、ENV-B 0.25/0.50、PER 0.40/0.70、PLAN 0.50/0.80、PATH 0.30/0.50（峰值上限 1.00）、ADJ 0.15/0.25、MOVE 0.25/0.40、CYC 0.20/0.30、EVT 0.10/0.15、PUB 0.15/0.25 —— 全对上 ✓
- 内存表 `MEM-01..04`（`:697-700`）与 PB §3.1 数字一致（16 B 热层：4/16/64 MiB；全暖层最坏 6.4/25.8/101 MiB）；`MEM-08` 纹理 ≤128 MiB 与 M-03 high≤128 一致。

未闭合/不一致：
1. **M-05 脚本预算**：`BUD-SCRIPT`（`:687`）写“0（当前未启用；若 I-01 重访通过：**0.10–0.20 ms 起点**，全脚本合计）”，`§3.1.1`（`:508`）写“script-bench 证明 **0.2–0.4 ms/4 ms** 内”，而 `SHARED_CONTEXT.md:88`（M-05）定“**脚本子预算 0.4 ms** 仅作 P3 条件性预留，不进 13/23 主线预算”（`INBOX.md:579` proto-script-bench 也按 0.4 ms 核算容量）——三处数字不一致。
2. **墙钟硬门禁与 R0-DEC-13 张力**：`§4` 引言 `:613` 与 `R0-DEC-13` `:859` 称墙钟毫秒只作验收目标/降级触发/遥测、逻辑调度一律固定工作量；但 `GATE-08` 判据仍是 `path_ms_p95 ≤ 1.0 ms`（`:732`），`DEG-03/04` 以 `path_ms` 墙钟触发（`:665-666`）。且契约**未冻结**路径固定工作量配额（`PATH_REQUESTS_PER_TICK`、`FLOW_NODES_PER_TICK`、`ASTAR 384/512/2048 仅局部/长途流场/Portal` 等，红队 RT-05 建议项；仅 `MAX_PENDING=4096`、`SLICE=64`、`A* 384/2048`、`FLOW_CACHE=8` 出现在 `BUD-PATH` 依据列 `:681`）。
3. **PB §3.3 旧值标注**：`CONTRACTS-R0.md:766`（§5.1 禁止事项）侧面提到“PB §3.3 旧 0.30/0.80/0.50 与 2b 0.5 相加成 4.5 ms”属旧口径，但 `§4.2.1` `:654` 又写“**与 PB 对齐**：引用 `PERF_BUDGET.md` §3.3（阶段表，planning 0.80＝路径 ≤0.50＋效用 ≤0.30）”——CONTRACTS 本身**未显式标 PB §3.3 旧九步值已废弃**，系由 `PERF_BUDGET.md` v1.1 `:26` 自行标注“§3.3 旧 v1.0 九步数字全部 `deprecated (R0 v0.2)`”补位（PB `:155-164` 仍保留旧 0.30/0.5–0.6/4.5–4.6 行作为历史）。
4. `STG-2` 依据文字 `:638` 仍写“1024² 峰值比 PB §3.3 原 0.30 新增 2b 0.50”（现 2a 峰值已 0.60），属 stale 措辞。
5. `STG-6` Move 峰值 0.40 ms 与 EV-P09 外推“10,000 移动≈0.47 ms”并存（`:635,674,683`）：默认档 2,000 具名为 0.093 ms 可接受，但 10k 在压力档会超 0.40；REDTEAM/evidence-ledger 曾要求裁决（P1 边缘，留 R2）。

### 1.5 红队 P0 8 项 / P1 12 项逐条状态（清单 5）

#### P0（RT-01…RT-08）

| 编号 | 项 | 状态 | 证据/说明 |
|---|---|---|---|
| RT-01 | 合并两份 R0 契约为唯一权威 | **PASS** | `CONTRACTS-R0.md:4,10` 声明唯一权威；`DECISIONS-BASELINE.md:731-790` §4 已整节替换为 R0 行号索引（旧偏移表/1–30 SystemId/旧 crate 表/0–28 段表/9 阶段表均删），`:241,310,583,647,717-722` 加同步注；`CONFLICT_ADJUDICATION.md` §F-01 `:86` 留痕。残余：版本号仍 v0.2（非 v1.0），BL-C 正文个别摘要（如 `DECISIONS-BASELINE.md:50` “段 20–28 分配表”）仍带旧词但已有 `:647` 作废注 |
| RT-02 | D-01r/A-01r：12 字段含 resource、state[7:4]=stage、flags.SNOW、零填充、TerritoryChunk；拒/延 WX-02 | **PARTIAL** | 表体全齐（`:41-58,64,89-114`）；但 `CONFLICT_ADJUDICATION.md:8,59` 与 `SHARED_CONTEXT.md:48,71` 未修订、§F 无 D-01r/F-13、`:21` 与 `:22` 自相矛盾（见 §6 R0V-P0-01） |
| RT-03 | wb_script 与 I-01 统一、OnThink→Intent 标注超 C-04 | **PASS**（残留 P2/P1） | `CRATE-06` `:472`、`SYS-0004` `:197`、`BUD-SCRIPT` `:687`、`GATE-13` `:737`、依赖排除 `:479-480,501,504`、`R0-DEC-03` `:849`、`§F-03` `:88` 全部落位；I-01 B adopted 引用 `:508`。残留：`GATE-13` 仍列 `OnThink/OnEvent/OnSpawn/OnDeath` 未注“超出 C-04 四类、重访需新裁决”；`CONFLICT_ADJUDICATION.md:67` D-09 原文未改；`R1_CHAPTER_BRIEFS.md:411-413` 仍列 `wb_script` crate 与“P3 可选 WASM（wasmtime+WIT+fuel）”（23 章正文 19:19 稿已对齐，`:397,421`） |
| RT-04 | D-02：INTEGRATE 默认关/DA-11 严格等价/fallback=DeferredSettlement/删误差界哈希替代 | **FAIL** | 未落：`SYS-0018` `:206`、`freq.ron` `:361`（INTEGRATE period 8 无 enabled=false）、`§2.4` 规则⑦ `:453`、`GATE-04` `:728`；CONFLICT_ADJUDICATION D-02 `:60` 未改；`r0-v02-changes.md:133` P6 自列待 R2（见 §6 R0V-P0-02） |
| RT-05 | GAP-P17/P15、固定工作量配额、墙钟仅遥测、A* 384/2048 仅局部、预算重分配确认 | **PARTIAL** | GAP-P17 已按 §F-08/R0-DEC-09 关闭并自洽（`:650-655`；`§F` `:93`）；但墙钟硬门禁与固定工作量配额未冻结、A* 384/2048 适用域未写、GAP-P15 仍开（`R0-OPEN-02` `:868`、`r0-v02-changes.md:131` P4）；见 §6 R0V-P1-01 |
| RT-06 | D-04 锁步门控（同 build_hash/平台或 L2、data_hash/rule_hash、StateHash、dump、Mod 回退）、max_snapshot_bytes/超时、D 可配 | **FAIL** | R0 v0.2 与 §F 未涉及；`CONFLICT_ADJUDICATION.md:62` 仍 48KiB/50,000/120s/D=2；`r0-v02-changes.md:134` P7 自列待 R2（见 §6 R0V-P0-03） |
| RT-07 | D-07 改写：默认关、Background/Periphery、随机含 step/排序归约/区域子种子、400 tick 固定工作量、grazed 10 tick | **PARTIAL** | 已落：`EVO` 默认关（`:243`）、`grazed` 每 10 tick（`:112`）；未落：`:243` 仍“离屏生态区”、随机仅 `Hash(区域, 代)` 无 step/排序/子种子表述、`CONFLICT_ADJUDICATION.md:65` 与 `SHARED_CONTEXT.md:77` 未改写；`r0-v02-changes.md:135` P8 自列待 R2（见 §6 R0V-P0-04） |
| RT-08 | 群系语义二选一并同步 | **PASS**（经 M-02，非 R0） | `SHARED_CONTEXT.md:85` M-02 已裁“后者覆盖、priority 升序、meadow/rocky-wasteland 置首 priority=0、命中继续”；r1-ch03 上报（`INBOX.md:628-632`）与 04 写法一致；R0 四表不涉及群系，无冲突。残留：`r0-v02-changes.md:135` 仍把群系语义列为待 R2（stale） |

#### P1（RT-09…RT-20）

| 编号 | 项 | 状态 | 证据/说明 |
|---|---|---|---|
| RT-09 | EV-P 入台账、第七类原型戳、prototype-results 摘要 | **PASS**（非 R0 范围） | `evidence-ledger.md` v1.2 `:4,17,43-48`（§7.2 EV-P01…P35、§1.2.1 第七类戳 `【原型实测·开发机】`、EV-R 辅助戳）；`PERF_BUDGET.md` v1.1 `:3-5` 同步 |
| RT-10 | 专题旧口径回填（theme-01/02/18/03、R-WG/R-WX） | **PARTIAL** | theme-02 已改（grep 无 `flags.FIRE/ICE/rsv`，`:313` 为正确 state.ice 注；`theme-02-fix-log.md` 在）；theme-07/10/11/13/17/20 修复日志在；**theme-12 未回填**（`synthesis/themes/12-save-determinism-replay.md:284,399-406` 仍旧段表 + salt 计数器段 17）；theme-18 未抽检（未复核） |
| RT-11 | ElemChunk 冻结/24 元素；CELL=4 vs 16×16 | **PARTIAL** | `W-02` `:113` 冻结 `kind+aux+temp_cx10` 4 B + 瞬态 `moved` 128 B、v1 24 种；`SYS-0013 AIR` `:201` 仍 `CELL=4` 双缓冲；粗格分辨率与 2b 预算仍列 `r0-v02-changes.md:132` P5、P4 待 R2；`SHARED_CONTEXT.md:49` / `CONFLICT_ADJUDICATION.md:15` 仍称 `wb_world::elem` 为“独立 crate”与 `CRATE-05` `:471`（模块）不一致 |
| RT-12 | world_hash 懒分配层规范化 + 保留位恒 0 + 测试 | **FAIL** | 未改：`W-06` `:118` 只讲地址/回收，`:160` 存档口径仍“不含未分配暖层零值占位”；无 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv` 要求；`r0-v02-changes.md:136` P9 自列待 R2 |
| RT-13 | crate 表合一；Bevy 规则；I-03 旧单链；wb_data/wb_content | **PASS** | `§3.1` `:463-504` 单表 + `BEVY-01` 触发规则 `:486`；`DECISIONS-BASELINE.md` §4.3 已改索引；`wb_data` 冻结 `:463,469`；`§F-02/F-04` `:87,89`；I-03 verdict B 分阶段 `:510` |
| RT-14 | D-05 Q12 溢出、置信度 40 tick、T3 稳定度归 08、09/15 共享账本、16 商品 v1 | **PARTIAL** | 已落：`R0-DEC-05`/`F-09` 置信度 +410 Q12/周期（`:851`）；`FAITH` owner=21（`:235,852`）；`SYS-0071 TAX` owner 08（`:238`）；`16 商品 GoodMap` `:229`。未落：Q12 `i32` vs `i64` 位宽（`DECISIONS-BASELINE.md:812-815` 仍 `Price(i32)`）、T3 稳定度单写者、09/15 共享账本（`r0-v02-changes.md:136` P9 待 R2） |
| RT-15 | 确定性 DetL1–3 vs LOD LOD0–3 vs 测试 T0–T9 命名 | **FAIL** | `§2.4` 规则⑥ `:453` 仍写“LOD 档位由持久模拟状态（**L1** `Loaded/Settled/Periphery/Background` 或场景档）决定”，与规则⑧及 `GATE-03` 的确定性 L1/L2/L3 重名；`r0-v02-changes.md:136` P9 待 R2 |
| RT-16 | D-08 边界补全（12 功能类型、02 无季节、轻物理边界、EBM 条件、lapse 单源） | **FAIL** | R0 v0.2 与 §F 均无；`CONFLICT_ADJUDICATION.md:66` D-08 原文未改 |
| RT-17 | D-01/A-02 暖层/元素层引用、模块措辞、桥接字段 | **PARTIAL** | R0 侧 `W-01/W-02/W-03` `:112-114`、写者矩阵 `:137,144`、`CRATE-05` `:471`（模块）已覆盖；但 `CONFLICT_ADJUDICATION.md:15` 与 `SHARED_CONTEXT.md:49` 仍写“独立 crate `wb_world::elem`” |
| RT-18 | I-02/I-03 状态与边界 | **PASS** | `CONFLICT_ADJUDICATION.md:76-80` §E 已更新为 I-02 B0 adopted / I-03 B 分阶段 adopted；`CONTRACTS-R0.md` §3.1.1 `:509-510`、`R0-DEC-04/12` `:850,858`、`§F-04/F-05` `:89-90`；`SHARED_CONTEXT.md` M-05 |
| RT-19 | I-01 重访条件可验收化、阈值上调说明、script-bench 状态 | **PARTIAL** | script-bench 已实测（`INBOX.md:579`，EV-P25…P28 入 `evidence-ledger.md`）；但 `I-01 verdict.md` 仍为 18:36 版未补 owner/里程碑/阈值上调说明；`CONTRACTS-R0.md:508` 仍写“0.2–0.4 ms/4 ms”与 M-05 0.4 ms/BUD-SCRIPT 0.10–0.20 三方不一致（见 R0V-P1-07） |
| RT-20 | 阶段数 8 vs 9 与 Publish 归属统一 | **PASS** | `§2.1` `:172` + `STAGE-IO` `:184`；`DECISIONS-BASELINE.md:783` 已写“8 阶段+Publish 子步，不写 9 阶段”；`PERF_BUDGET.md` v1.1 `:26` 标旧九步 deprecated；`§F-06` `:91` |

#### 专题审校 Round 2（P0/P1 与本契约相关项，速览）

| 编号 | 状态 | 说明 |
|---|---|---|
| R2-01（theme-02 P0） | **PASS** | theme-02 已修改（无 `flags.FIRE/ICE/rsv`；`:313` 正确写 `state.ice` 2–3 位、`flags.SNOW`）；`theme-02-fix-log.md` 在 |
| R2-02（GAP-P17） | **PASS** | R0 §4.2.1/§4.3/GATE-08/§F-08 已裁（planning 0.80/0.50、PathQueue 1.0 峰值上限）；theme-11 修复 `INBOX.md:740`、`theme-07/11-fix-log.md` 在 |
| R2-03（Mod 段号） | **PASS** | R0 `SAVE-17 mods`/`SAVE-20 mod_data`；theme-13 `:124,168,453,492` 已改引 `〔R0:C-03/SAVE-20〕` 且“段号以 R0 为准” |
| R2-04（P3 WASM deferred） | **PASS** | theme-13 N1 `:510`、theme-20 fix log、23 章正文 `:397,421`；任务卡 ch23 仍旧（见 §4） |
| R2-05/R2-06（过时陈述） | **PARTIAL** | theme-07/11/17 fix log 在，`PERF_BUDGET.md` v1.1 产出；theme-12 仍有旧段表（不属 R2-05 范围但同源，见 §4） |
| R2-07/R2-08（渲染 LOD 唯一表/相机 LOD） | **PARTIAL/未闭合** | 不在 R0 四表范围；`RENDER-05` `:716` 仅冻结渲染 LOD 阈值（远<4/中4–16/近≥16、滞回 4.0/3.2、16.0/12.8）；截图基线 3.5/14/48、2000 实例阈值、10/15 章去“镜头内”分档未见主进程新裁（M-03 只裁美术法线/P60/纹理预算） |

---

## 2. M-01 / M-02 / M-03 与 M-04/M-05/M-06 覆盖核对

| 裁决 | 是否被 R0 v0.2 或 SHARED_CONTEXT §9 覆盖 | 核验 |
|---|---|---|
| M-01 内容规模口径 | **SHARED_CONTEXT.md:84**（§9 M-01）已覆盖；R0 不冲突 | R0 `TIER-01..03` `:622-624` 仅写“内容档 C0/C1/C2”，未写容量/规则条数，不与 M-01 冲突；但 `r0-v02-changes.md:137` P10 仍把内容档口径列为“待 R2 裁决”（19:15 落盘晚于 M-01 19:05，属 stale）。13 章 v0.4 `§1.4` 需按 M-01 加注（R2 跟进） |
| M-02 群系语义 | **SHARED_CONTEXT.md:85** 已覆盖；R0 不涉及 | 后者覆盖与 03/04 一致；`r0-v02-changes.md:135` P8 仍把它列为待裁（stale）；建议 R2 复核 03 §4.10 未残留“命中即 break” |
| M-03 美术三裁决（自动法线/P60=#ff3b30/纹理 low16-medium64-high128） | **SHARED_CONTEXT.md:86** 已覆盖；R0 不冲突 | R0 `MEM-08` `:706` 纹理目标 ≤128 MiB 与 high≤128 一致；R0 未出现 P60/法线内容（不属四表）；10/13/25 正文待 R2 按 M-03 对齐（10 章 19:xx 仍在飞） |
| M-04 bestiary | SHARED_CONTEXT.md:87；R0 不涉及 | 规则原子/`evolve_from` 属 20 章内容，不冲突 |
| M-05 脚本/WASM | SHARED_CONTEXT.md:88；**与 R0 的 `BUD-SCRIPT`/§3.1.1 数字不一致** | 见 R0V-P1-07 |
| M-06 AI 素材/工具/pixelfx | SHARED_CONTEXT.md:89；R0 不涉及 | 不冲突 |

---

## 3. 内部矛盾扫描（清单 6）

### 3.1 表格合计/编号（机器核对，全部通过）
- SystemId：74 行、无重复、核心 73 连续 9 段区间；`§2.2.2` 62+11+1=74；`freq.ron` 69 条/62 sym 与 62 个周期系统集合相等，phase/budget/hex 0 失配。
- 预算：512² 2.00 / 1024² 常规 2.32、峰值 4.00 / 2048² 8.00；STG-2=2A+2B、STG-4=4U+4P 四列全对。
- 存档段：SAVE-00..22 连续，段号=行号；FOOTER 不计段。
- 计数：H 12 行；TYPE 34 行；CRATE 14 行（13 active + 1 reserved）。
- **未发现合计不符或表格算错**。

### 3.2 同一数字/编号/名称不一致或自相矛盾

| # | 位置 | 问题 | 建议 |
|---|---|---|---|
| C-1 | `CONTRACTS-R0.md:21` vs `:22` | `:21` 写 C-01“与 **D-01 完全一致**”，`:22` 又写“D-01 11 字段清单……作废”；且裁决文件 D-01 原文确为 11 字段（`CONFLICT_ADJUDICATION.md:59`） | 改 `:21` 为“语义与 D-01 一致；字段/位域以本节为唯一权威”，并在 §F 增补 D-01r（R0V-P0-01） |
| C-2 | `:316-323` vs `:348-425` | `FreqSpec` 结构字段 `phase_in_step`/`budget_key`、无 `sym`/`enabled`；`freq.ron` 键为 `sym`/`phase`/`budget`，`:406` 注释 `enabled=false 默认`，`:303` 写“置 enabled=false” | 统一字段名：struct 加 `sym: &'static str`、`enabled: bool` 或 RON 改用 `phase_in_step`/`budget_key`（二选一） |
| C-3 | `:687` vs `:508` vs `SHARED_CONTEXT.md:88`（M-05） | 脚本预算三套：BUD-SCRIPT “0.10–0.20 ms 起点”；§3.1.1 “0.2–0.4 ms/4 ms”；M-05 “0.4 ms 仅 P3 条件预留” | BUD-SCRIPT 改“当前 0；若重访通过按 M-05 0.4 ms 条件预留（wasmi 默认/wasmtime 离线/Rhai ≤~20 次/tick）”，§3.1.1 同步 |
| C-4 | `:654` vs `:766` vs `PERF_BUDGET.md:26` | R0 §4.2.1 称“与 PB 对齐：引用 PB §3.3（0.80/0.50/0.30）”，§5.1 却把 PB §3.3 的 0.30/0.80/0.50 归旧口径；PB v1.1 `:26` 自标 §3.3 旧九步数 deprecated | §4.2.1 加一句：“PB §3.3 旧 v1.0 九步数（2a 0.30/2b 0.5–0.6/合计 4.5–4.6、planning 0.80/0.50/0.30）已被本表取代，仅保留 EV-P 引用” |
| C-5 | `:453`（§2.4 规则⑥） | LOD 档位仍用 `L1 Loaded/Settled/Periphery/Background` 表述，与同条规则⑧/`GATE-03` 的确定性 L1/L2/L3 重名 | 写“模拟档位 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）；确定性分级写 DetL1–3” |
| C-6 | `r0-v02-changes.md:135,137` | P8（群系语义）/P10（内容规模）仍列“待 R2 裁决”，但 `SHARED_CONTEXT.md:84-85` M-01/M-02 已裁（19:05） | 标“已由 M-01/M-02 裁决，仅余落地核对” |
| C-7 | `:264`、`:590` | `SYS-0092 RELATION` 与 `SAVE-08 kin_edges` 的 owner 写“06/16”；蓝图 16 章是《里程碑路线图》，疑为 06/22（宏观历史与叙事）或指主题 16 | owner 确认并统一（若为 22 则同步改 12 章 `12-确定性存档与重放.md` 对应行） |
| C-8 | `:153` | `INV-03` 写“`biome < BIOME_COUNT`（v0.1 为 26）”，v0.2 仍为 26，措辞易误读为已变更 | 改“（v1 为 26）”，与 `:63` `BiomeId 0–25` 对齐 |
| C-9 | `:638` | `STG-2` 依据文字“1024² 峰值比 PB §3.3 原 0.30 新增 2b 0.50”系 v0.1 措辞，现 2a 峰值 0.60 | 改为“2A 0.60 + 2B 0.50 = 1.10，通过重分配保持 4.00” |
| C-10 | 跨文件行号引用 | 草案 `24-LLM叙述层可选架构.md:26` 引 `CONTRACTS-R0.md:586-598`（SAVE-14/21/22），现实际在 `:596/:603/:604`；草案 `12-确定性存档与重放.md:142` 写 `SYS-0001…008A、8000`（实为 `0001..0094`，74 行）；草案 `13-性能工程与基准.md:299,369,784` 的 `FD-01..FD-63` 表缺 `0x008B–0x0094` 共 10 个 SYS | R2 统一改为按行编号引用（`〔R0:C-03/SAVE-*〕`）并重生成 13 章 FD 表 |

### 3.3 引用可解析性
- R0 内部章节引用 `§4.2.2/§4.2.3/§4.7/§6.1/§0.1` 等均可解析；`r0-v02-changes.md`、`CONFLICT_ADJUDICATION.md §F` 在核验快照时均已存在（19:13–19:15 落盘），核验初期（19:07–19:12）曾短暂悬空，属并发写入过程。
- `DECISIONS-BASELINE.md:737` 引 `CONFLICT_ADJUDICATION.md §F` 可解析；`CONTRACTS-R0.md:847` 的“§0.1/0.4”实指 §0 第 1/4 条（建议写“§0 第 1、4 条”）。
- `C-03/CRATE-15` 仅以散文存在于 `:504`，无表行（编号前缀复用可接受，建议在 §3.1 末尾加注）。

---

## 4. 存档段 0–22 与 12/23 章、24 章任务书/专题引用冲突清单（供 R2 用）

| # | 来源（文件:行） | 现写 | R0 v0.2 权威（`CONTRACTS-R0.md`） | 建议处置 |
|---|---|---|---|---|
| S-01 | `synthesis/blueprint/R1_CHAPTER_BRIEFS.md:411-413`（23 章任务卡） | 接口契约列 `wb_api/wb_mod/wb_script/wb_net` crate；Mod ⑦ “P3 可选 WASM（wasmtime + WIT + fuel）”；命令模型 `CommandKind{Player,Mod,Narrative,Net}` | `CRATE-06` 保留不建（`:472`）；I-01 deferred、M-05；`TYPE-15` 来源由 `Issuer` 承载、`CommandKind` 仅动作（`:530`） | 任务卡过时；23 章正文 19:19 稿已对齐（`23-多人联机与Mod架构.md:397,421`），R2 以正文为准并勘误任务卡 |
| S-02 | `R1_CHAPTER_BRIEFS.md:543`（§5 #10） | “R-MM/R-WG 存档段 20/21/22 需与 12 现有段表合并后统一重编” | 已统一：`§3.4` `:578` 段 0–22 唯一权威 | 标“已被 R0 v0.2 §3.4 取代” |
| S-03 | `R1_CHAPTER_BRIEFS.md:313`（12 章任务卡） | 补 `corpses/meals/detritus_pool/ops(窗口)/edit_log/gen_t` | `ops`→11、`edit_log`/`gen_t`→18D 已定；`corpses/meals/detritus_pool` 未列（`R0-OPEN-10` `:876`，`r0-v02-changes.md:128` P1） | 主进程/04/12 裁 18D 或 16B 子区并回写 R0 |
| S-04 | `R1_CHAPTER_BRIEFS.md:422`（24 章任务卡） | 存档段 21/22；`Narrative` 进 21 不进 `world_hash` | `SAVE-21 narrative_log`、`SAVE-22 external_inputs`（`:603-604`） | 一致 ✓ |
| S-05 | `R1_CHAPTER_BRIEFS.md:320`（13 章任务卡） | “性能预算总表唯一来源（本章 §1.3）” | R0 为预算唯一权威（`:4,613`），PB 为数字唯一来源（`:613`），13 章只能引用 | R2 要求 13 章改为“引用 `〔R0:C-04/…〕` + EV-P 号，不复制数值”（同时消除 RT-23 三头声明） |
| S-06 | 草案 `12-确定性存档与重放.md:142` | `SystemId` 唯一真源 `〔R0:C-02/SYS-0001…008A、8000〕` | `SYS-0001..0094` + 8000（74 行，`：194-267`） | 更新范围（正文段 0–22 表 `:318-343` 与 R0 一致 ✓） |
| S-07 | 草案 `24-LLM叙述层可选架构.md:26` | `CONTRACTS-R0.md:586-598`（SAVE-14/21/22） | 现位于 `:596/:603/:604` | 改按行编号引用；行号引用不稳定，R2 全局查“CONTRACTS-R0.md:NNN”引用 |
| S-08 | 草案 `13-性能工程与基准.md:106,108,118,783,856,880` | planning 1.00=0.30+0.70；路径子预算 0.70、硬守卫 1.00 | 规划峰值 0.80=0.30+0.50、常规 0.50=0.20+0.30；PathQueue 1.0 峰值上限、常规 0.20–0.40（`:640-655`） | R2 必改（`R0-OPEN-09` `:875` 已记） |
| S-09 | 草案 `13-性能工程与基准.md:299,369,784` | §5 FD-01..FD-63（`FD-62=0x008A DIAGNOSTIC`、`FD-63=0x8000+ MOD`，**缺 `0x008B–0x0094` 共 10 个 SYS**）；时间轮 1024 桶（`:784`） | 74 行含 `0x008B..0x0094`（`:257-266`）；`WHEEL-01` 4096 桶（`:427`） | R2 以 R0 §2.2 重生成 FD 表并改 4096 桶；`R0-OPEN-09` 只提桶与 planning，未提缺 10 行，需补记 |
| S-10 | `synthesis/themes/12-save-determinism-replay.md:284,399-406` | 旧段表：`7 macro / 8 events / 9 rng / 10 terrain / 11 chunks_state / 254 checksums`；`:284` “salt 计数器写入存档段 17” | 5 `clock_rng_root`（无 salt 计数器）、10 `chunks_state`、14 `facts`、16 `world_state`、18 `terrain`、17 `mods`、footer 校验 | theme-12 未按 R0 v0.2 回填（R2-03 未覆盖到它），R2 要求同步 |

---

## 5. 残留 P0 / P1 清单（编号、问题、建议 owner）

### 5.1 残留 P0（4）

| 编号 | 问题 | 证据 | 建议 owner |
|---|---|---|---|
| R0V-P0-01 | **D-01r/A-01r 未落裁决文本**：12 字段/`resource`/`state[7:4]=stage`/`flags.SNOW`/`TerritoryChunk` 仅在 R0 单方面宣布，A-01/D-01 原文与 SHARED_CONTEXT §5/§8 未同步，§F 无此项；`CONTRACTS-R0.md:21` 与 `:22` 矛盾；WX-02 占用未写“拒绝/延后” | `CONTRACTS-R0.md:21-22,64,73,89-91,99,114`；`CONFLICT_ADJUDICATION.md:8,59,82-97`；`SHARED_CONTEXT.md:48,71` | 主进程（§F 追加 D-01r/A-01r 条目；同步 SHARED_CONTEXT §5/§8；改 R0 `:21` 措辞）；R0 契约 owner |
| R0V-P0-02 | **RT-04 未闭合**：`INTEGRATE` 未默认关、无 DA-11 严格等价门控、无 fallback=DeferredSettlement、未删“误差界”哈希替代 | `CONTRACTS-R0.md:206,361,453,728`；`CONFLICT_ADJUDICATION.md:60`；`r0-v02-changes.md:133` | 主进程 + 04/12/13 |
| R0V-P0-03 | **RT-06 未闭合**：P2 锁步门控（同 build_hash/平台或 L2、data_hash/rule_hash、周期 StateHash、dump、Mod 回退）与按档 `max_snapshot_bytes`/重连超时/D 可配未裁未记 | `CONFLICT_ADJUDICATION.md:62`；`r0-v02-changes.md:134`；R0 无对应条目 | 主进程 + 23/12/14 |
| R0V-P0-04 | **RT-07 未闭合**：D-07 未改写；“离屏生态区”措辞、随机缺 step/排序归约/区域子种子；D-07 原文仍句③与末句冲突（grazed 10 tick 与 EVO 默认关已落） | `CONTRACTS-R0.md:112,243`；`CONFLICT_ADJUDICATION.md:65`；`SHARED_CONTEXT.md:77`；`r0-v02-changes.md:135` | 主进程 + 04/10 |

### 5.2 残留 P1（10）

| 编号 | 问题 | 证据 | 建议 owner |
|---|---|---|---|
| R0V-P1-01 | **RT-05 残留**：GATE-08/DEG-03/04 仍以 `path_ms` 墙钟为硬判据，与 R0-DEC-13“墙钟仅遥测/验收目标”张力；路径固定工作量配额（请求数/流场节点/`ASTAR 384/512/2048` 仅局部、长距流场/Portal、`Unknown≠No`）未入契约；GAP-P15 仍开；STG-6 0.40 vs EV-P09 10k≈0.47 ms 未裁 | `CONTRACTS-R0.md:613,665-666,681,732,859`；`r0-v02-changes.md:131,143` | 主进程 + R0/09/13/19 |
| R0V-P1-02 | **RT-11/RT-17 残留**：粗格场 `CELL=4` vs 16×16 未裁（AIR 仍 `CELL=4`）；A-02 仍把 `wb_world::elem` 称独立 crate（与 CRATE-05 模块表述冲突） | `CONTRACTS-R0.md:201,471`；`CONFLICT_ADJUDICATION.md:15`；`SHARED_CONTEXT.md:49`；`r0-v02-changes.md:132` | 19/04 + 主进程（同步 A-02 措辞） |
| R0V-P1-03 | **RT-12 未闭合**：world_hash 懒分配层规范化（空已分配块=未分配/阶段 8 压实；SPARE/保留位恒 0 断言；`warm_sparse_hash_equiv` 等测试）缺失 | `CONTRACTS-R0.md:118,160`；`r0-v02-changes.md:136` | 12/13 + R0 契约 owner |
| R0V-P1-04 | **RT-14 残留**：Q12 价格位宽（`Price(i32)` + `[1,2^24]` 溢出）、T3 稳定度单写者、09/15 共享 `RecipeDef/Stock`/账本、16 商品 v1 未裁（置信度/FAITH owner 已落） | `CONTRACTS-R0.md:229,235,238,851-852`；`DECISIONS-BASELINE.md:812-815`；`r0-v02-changes.md:136` | 08/09/15 + 主进程 |
| R0V-P1-05 | **RT-15 未闭合**：LOD 档位仍写 `L1 Loaded/Settled/Periphery/Background` 与确定性 L1 重名；未统一 DetL1–3 / LOD0–3 / T0–T9 | `CONTRACTS-R0.md:453`（规则⑥）与 `:728` GATE-03 | 00/02/12/27 |
| R0V-P1-06 | **RT-16 未闭合**：D-08 边界（24-alien 12 功能类型/枚举 14、02 无风带洋流季节、轻物理为我方模型非物理复现、二阶段 EBM 条件、lapse=0.35 单源）未写入裁决 | `CONFLICT_ADJUDICATION.md:66`（未改） | 主进程 + 04/02 |
| R0V-P1-07 | **RT-19/脚本预算**：I-01 verdict 未更新（重访条件 owner/里程碑/阈值上调说明、script-bench 状态）；R0 §3.1.1 0.2–0.4 ms vs M-05 0.4 ms vs BUD-SCRIPT 0.10–0.20 ms 三不一致 | `CONTRACTS-R0.md:508,687`；`SHARED_CONTEXT.md:88`；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（18:36 未改） | 主进程 + I-01/20/23 + R0 |
| R0V-P1-08 | **RT-03/RT-10 残留**：GATE-13 仍列 `OnThink/…` 未注“超 C-04 四类需新裁决”；CONFLICT_ADJUDICATION D-09 原文未改；23 章任务卡仍旧（`wb_script`/P3 WASM/`CommandKind{…}`）；theme-12 仍旧段表与“salt 计数器入段 17” | `CONTRACTS-R0.md:737`；`CONFLICT_ADJUDICATION.md:67`；`R1_CHAPTER_BRIEFS.md:411-413`；`synthesis/themes/12-save-determinism-replay.md:284,399-406` | 02/12/23 + theme-12 owner |
| R0V-P1-09 | **RT-23 三层数字来源措辞未统一**：R0 分别写“预算唯一权威/数字唯一来源为 PERF_BUDGET”（`:4,613`），PB v1.1 头仍称“13 章仍是性能预算总表唯一来源（C-16），本文件是实测依据与修订底稿”，BL-C-16 仍“13 §1.3 唯一预算来源” | `CONTRACTS-R0.md:4,613,766`；`PERF_BUDGET.md:3,26`；`DECISIONS-BASELINE.md:40` | 主进程 + 13/PB/R0 |
| R0V-P1-10 | **R2-07/R2-08 残留**：渲染 LOD 唯一表/截图基线 3.5/14/48/2000 实例阈值、10/15 章“视野内/镜头内”定 LOD 未获主进程新裁与回改（M-03 只裁法线/P60/纹理预算） | `theme-review-round2.md:260-261`；`CONTRACTS-R0.md:716`（RENDER-05 仅阈值） | 主进程 + 10/15/19 |

---

## 6. 给 R0 v0.3（最小修订）的建议（≤10 条）

1. 改 `CONTRACTS-R0.md:21` 为“语义与 D-01 一致；字段/位域以本节为唯一权威”；请主进程在 `CONFLICT_ADJUDICATION.md` §F 追加 D-01r/A-01r 条目（12 字段含 `resource`、`state[7:4]=stage`、`flags.SNOW`、`TerritoryChunk`、拒绝/延后 WX-02 位占用）并同步 `SHARED_CONTEXT.md` §5/§8。
2. §2.3 统一 `FreqSpec` 字段名：struct 补 `sym: &'static str` 与 `enabled: bool`（EVO 用），或把 RON 的 `sym/phase/budget` 改为 `phase_in_step/budget_key`（二选一，写死一处）。
3. `BUD-SCRIPT` 与 §3.1.1 对齐 M-05：当前 0；P3 重访通过后按 0.4 ms 条件预留（wasmi 默认/wasmtime 离线/Rhai ≤~20 次/tick），删除“0.10–0.20 ms 起点”与“0.2–0.4 ms/4 ms”。
4. `SYS-0018`/`GATE-04`/`§2.4 规则⑦` 加注：`INTEGRATE` 默认关；仅 DA-11 严格等价（同 tick `world_hash` 相等）通过后启用；fallback=`DeferredSettlement`（同函数固定工作量分帧）；误差界只可作观测、不得替代 D9 哈希相等。
5. `§2.4 规则⑥` 改写为“模拟档位 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）由持久模拟状态决定，不得由相机决定；确定性分级统一写 DetL1/DetL2/DetL3”。
6. `C-01/W-06`（或世界哈希节）补“懒分配层哈希规范化”：空已分配块按未分配（或阶段 8 确定性压实）；保留位/`SPARE4`/`SPARE7` 恒 0 并断言；列 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv` 测试。
7. `GATE-08`/`DEG-03/04` 对齐 R0-DEC-13：墙钟为验收/降级触发阈值；同时冻结固定工作量常量 `PATH_REQUESTS_PER_TICK=256`、`SLICE_EXPANSIONS=64`、`ASTAR_EXPANSIONS=384（局部）/512/硬上限 2048`（长距走流场/32×32 Portal，`Unknown≠No`）、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`；超限只触发节流/分帧，不以墙钟判失败。
8. §4.2.1 “与 PB 对齐”句与 §5.1 对齐：明确 `PERF_BUDGET.md §3.3` 的 v1.0 旧九步数（2a 0.30/2b 0.5–0.6/合计 4.5–4.6；planning 0.80/0.50/0.30）已被本表取代（PB v1.1 已自标 deprecated），R0 只引 EV-P 编号；修正 `STG-2` 依据列“原 0.30 新增 2b 0.50”的 stale 措辞。
9. 清理 `r0-v02-changes.md §6`：P8（群系）/P10（内容规模）标“已由 SHARED_CONTEXT §9 M-02/M-01 裁决”；保留 P6/P7/P9（D-02/D-04/D-07/Q12/world_hash/LOD 命名等）为待裁项；确认 `SYS-0092`/`SAVE-08` 的 owner“06/16”（疑 06/22），改 `INV-03` “（v0.1 为 26）”为“（v1 为 26）”，`R0-DEC-01` 的“§0.1/0.4”改为“§0 第 1、4 条”。
10. §3.4 补一句“18D 待裁子区：`corpses/meals/detritus_pool`/`Ledger`（R0-OPEN-10）”；并通知 R2 按 v0.2 重生成 13 章 `FD-01..FD-74`（现缺 `0x008B–0x0094`、planning 1.00、1024 桶）、改 12 章 `SYS-0001…008A` 范围引用与 24 章 `CONTRACTS-R0.md:586-598` 行号引用（见 §4）。

---

## 7. 审校局限

1. 核验对象在 19:07–19:20 被并发更新（19:07 初稿 821 行 → 19:10 修订 → 19:14:44 终稿 880 行；`DECISIONS-BASELINE.md` 19:12、`INBOX.md` 19:13、`SHARED_CONTEXT.md` 19:18、`PERF_BUDGET.md` 19:23 均有更新）。本报告以 §0 所列指纹为准；若之后再有版本，请以新指纹复核本报告条目。
2. 未运行任何原型或检查脚本 `check_contracts.py`（尚未存在，`§2.2.2` 仅声明）；所有“机器核对”为本子进程独立写的只读解析脚本结果。
3. 未逐章复核 R1 全部 28 章正文；仅抽检 12/13/23/24 章与主题 02/12/13 的段号/预算/SystemId 引用。
4. `SHARED_CONTEXT.md` §10（M-07）刚追加（19:18），时间晚于本次核验主线，不影响 M-01…M-06 结论。

*报告完。核验者：独立审校子进程；日期：2026-12-17 19:25（快照 19:14:44–19:23）。*
