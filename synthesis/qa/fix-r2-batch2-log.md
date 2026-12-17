# fix-r2-batch2 修订日志（R2 早期小修 · 批次 2）

> 范围：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 01、03、04、11、12、15、17 七章（就地 P1/P2 小修）+ 各自 `r1-changes/CH-NN.md` 追加「R2 早期小修」节 + `synthesis/blueprint/INBOX.md` 追加 1 条。
> 依据：`synthesis/qa/r2-early-review.md`（§1 X 表、§2 V-01…V-18、§3 N、§5）、`synthesis/blueprint/CONTRACTS-R0.md`（任务指定 v0.2 19:11 终稿；**盘上已升 v0.3（920 行，19:36），保留 v0.2 全部行号与口径**，本批引用与 v0.3 兼容）、`SHARED_CONTEXT.md` §9–§11（M-01…M-08）。未改 02/05–10/13/25，未改 R0/SHARED_CONTEXT，未访问 `repos/`。
> 时间：2026-12-17 / 2026-12-18 初。

## 0. audit 前后（`node workspace/scripts/audit_blueprint.mjs --doc NN`）

| 章 | 修前 E/W | 修后 E/W | 字数 | `〔R0:…〕` 处数 | 说明 |
|---|---|---|---|---|---|
| 01 | 0E / 3W | 0E / 3W | 11,653 | 14 | 无戳数字 18→34（新增 R0 数字行，非 error） |
| 03 | 3E / 15W | **0E** / 14W | 16,907 | 139 | 3 个失效锚点修复 |
| 04 | 0E / 16W | 0E / 16W | 19,037 | 68 | — |
| 11 | 4E / 2W | **0E** / 2W | 15,680 | 9 | 4 个失效锚点修复 |
| 12 | 0E / 20W | 0E / **7W** | 14,449 | 65 | broken_link 13→0（共修 15 处） |
| 15 | 5E / 34W | **0E** / 34W | 31,804 | 8 | 5 个失效锚点修复 |
| 17 | 0E / 9W | 0E / 10W | 13,891 | 5 | — |
| 合计 | 12E / 99W | **0E** / 86W | — | 308 | — |

## 1. 01-需求与约束.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 | `最近修订: 2026-12-17 R1` → `… R1 / R2 早期小修` | 修订记录 |
| §3 引言 L115 后 | 补 R0 v0.2 冻结口径段：C-04/TIER-01..04、GATE-09、STG-SUM（1024² 常规 2.32/峰值 4.00 ms）、C-02/HASH-01、STAGE-01..08、WHEEL-01=4096、C-03/CRATE-01..14（13 active+1 reserved） | V-12；§5.2 01 必引 |
| §3.1 表下注 L126 | “13 R1 稿 C0=40/C1=150/C2=300+ … 差异列 OQ-01-03” → M-01 裁决注：C0/C1/C2=**容量**（40/150/300+；≈1k/5k/10k 规则），X1 里程碑门槛 40→≥120→300–500，X2 规则 20k–50k（C2 基准 ≥10k、最终 20k 达标线） | V-13；N-02；M-01 |
| §3.2 确定性行 L137 | 补〔R0:C-02/HASH-01〕 | V-12 |
| §3.2 新增“历法口径”行 | 10 tick/s=1×；年 400/季 100/月=40 账期月（不嵌套）/`DAY_TICKS=240` 仅昼夜相位/刻=10 仅显示细分（〔R0:C-02/TIME-01、SYS-0074/0075〕） | 任务历法口径；DR-05 |
| §4 L143 | “2D 法线光照（手绘高度→法线）” → “自动法线为默认，仅崖/山/建筑/巨兽等关键资产手绘高度→法线（M-03）” | V-15；M-03① |
| §7.1 X1/X2 行 L173–174 | X1 标注 C0/C1/C2 容量 vs 里程碑门槛；X2 补“C2 基准 ≥10k、最终 20k 达标线（M-01）” | V-13；M-01 |
| §7.1 X8 行 L180 | 标“OQ-01-08 未升主线” | 报告 §5 未决 |
| §9 证据表 L264 | 补 CONTRACTS-R0 v0.2 C-04/TIER/GATE、SHARED_CONTEXT M-01/M-03/M-08；常量补季=100/账期月=40/日 240 仅相位 | V-12 |
| §10 D-01-02 / D-01-04 | 补 M-03 自动法线默认；D-01-04 改 M-01 容量/门槛/规则达标线表述 | M-01/M-03 |
| §12 OQ-01-01/02/03/06 | 关闭（16 R1 + M-08-1 / M-01 / M-01 / R0 v0.2 预算分列） | 报告 §5 关闭清单 + M-01/M-08-1 |
| §12 OQ-01-08 | 注明“仍未升主线（R2 早期审校确认）”，保持 [待裁决] | 报告 §5 |
| §12 OQ-01-12 | 改“25 §1.3 已给 M-01…M-28 全表（25 侧关闭）；余 10/13 实测回填” | 25 章落盘；INBOX |

## 2. 03-世界生成与地形.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 | 加 `/ R2 早期小修` | — |
| §1.1 L21 | `〔R0 §4.9〕` → 〔R0:C-01/H-01、INV-03〕；标 `BIOME_COUNT = 26`、`biome < BIOME_COUNT` | R0 §1.1/INV-03；任务 |
| §1.2 L87 | “`WIND` 尚未单列（0x001A–0x001F 保留区）…” → `WIND 0x008B` 阶段 2a/周期 8/Hash/`BUD-ENV-A`（〔R0:C-02/SYS-008B〕），旧保留区表述作废 | V-10；R0-DEC-07 |
| §1.4 L130–135 | `R0 §4.7/§4.9` → `C-03/SAVE-18/SAVE-04/SAVE-10`、`C-01/H-01、INV-03`；`OreVein` 入档改“见 R0 §3.4/12 章登记，待 v0.3” | 任务 03 第 3 项；V-12 |
| §4.12 L782 | 18D `resources` 子区改为 R0 现行表未单列 → “见 R0 §3.4/12 章登记，待 v0.3”；删 `rsv` 字样 | 任务；term_review |
| §4.10 L701 | 04 §10.2 示例同步为 rocky_wasteland priority 0 / meadow priority 10；组成差异标“已采纳，Q-03-01 关闭” | M-02；任务 |
| §4.10 L753、§11 T-WG-07、§10 D-03-04/D-03-13 | `R0 §4.9/§4.7` → C-01/H-01、INV-03、C-03/SAVE-04 | V-12 |
| §6 L896 | 18D 列 R0 现行表；`WorldHeader`/`OreVein` 子区标“见 R0 §3.4/12 章登记，待 v0.3” | 任务 03 第 3 项 |
| §7.3 L975 / §7.5 L1043 | `pending_hydro` 入档改“R0 现行 18D 未列 → 见 R0 §3.4/12 章登记，待 v0.3；默认不写盘、读档重建” | 任务；R0-OPEN-10 |
| L824 / L861 / L973 / L1044 | 失效锚点补全路径：`25-fantasy-map-generator:src/model/society/population-generator.ts:29-71`、`04-songs-of-foss:sote/game/climate/calculate-grid-elevation.lua:35`、`01-ashfolk:src/simulation/world/water-recomputation.ts:11`、`:101-193` | audit 3E→0E |
| §12 Q-03-01 | 关闭（采纳 26 组成；04 示例已同步） | 任务；M-02 |
| §12 Q-03-12 | 关闭（R0 v0.2 SYS-008B） | V-10 |
| §12 Q-03-16/17 | 改“R0 §3.4 现行 18D 未单列 → 见 R0 §3.4/12 章登记，待 v0.3” | 任务 03 第 3 项 |

## 3. 04-气候与生态.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 | 加 `/ R2 早期小修` | — |
| §0 L7 | 阶段 2a 列表补 `WIND` | V-10 |
| §1.1 L20 | 补 1 季=100、月=40 仅账期月、`DAY_TICKS=240` 仅昼夜相位、刻=10 仅显示细分 | 任务 04 第 3 项 |
| §1.1 L22 | 补时间轮 4096（〔R0:C-02/WHEEL-01〕） | 任务 |
| §1.1 表 | 新增 `WIND 0x008B` 行（8/Hash/2a/`BUD-ENV-A`，〔R0:C-02/SYS-008B〕） | V-10/X-16 |
| §1.2 L58 | `EcoDynamic` 写“可选第 3 字节 `aux`，默认不分配，分配后 3 B/格，语义须另立子编号（R0-OPEN-03）” | 任务 04 第 4 项；R0 §1.4 |
| §2.2 L172 | `wobble(hash(seed, sys::FIRE/WIND, …))` → `wobble(stream(seed, WIND, bx, by, tick >> 7, SALT_WIND_WOBBLE))` | V-16；X-16 |
| §2.6 L275 / 对照表 L302 | 明确 M-02 终局口径：`priority=0` 兜底 v1 为 `rocky_wasteland`（fallback 可配 meadow）、命中继续、后匹配覆盖、可达性/唯一 priority/遮蔽报告、03 §4.10 已同步 | M-02；任务 |
| §2.8 L331、§12.3 L1202、§13 L1215/1234/1275/1302 | `14 变体`→`15 变体`（共 6 处） | X-02 |
| §10.2 示例 | 新增 `rocky_wasteland` priority 0（兜底），`meadow` 改 priority 10 | M-02；03 §4.10 |
| §11.4 L1125 | 补 `INTEGRATE` 默认关（`enabled=false`）+ `DeferredSettlement` fallback（R0 v0.3） | R0 v0.3 SYS-0018 |
| §12 表 L1319 / §13 证据 L1256 | `BUD-ENV-A` 0.30 → “常规 0.30 / 峰值 0.60 ms@1024²”；脏块 0.408 超常规 0.30、峰值 0.60 内触发 DEG-01 | N-09；R0 §4.2.1 |
| §13 M-04-28 L1312 | `Burns/Ledger/corpses/meals/detritus_pool` 改“入 16E/18B 子区，由 12 owner 登记（R0-OPEN-10）” | 任务 04 第 2 项 |
| §13 开放 #1 | 关闭（M-02） | 报告 §5 |
| §13 开放 #8/#9 | #8 按 R0 §1.4 写 3 B/格；#9 改“R0-OPEN-10 未定 → 入 16E/18B 子区，由 12 owner 登记” | 任务 04 第 2 项 |

## 4. 11-UI与图标设计规范.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 / 落点 L4 | 加 `/ R2 早期小修`；上游补 CONTRACTS-R0 v0.2 C-03/TYPE-09..12、C-04/BUD-VIEW/RENDER-02、25 章；落点改 `assets/art/atlas/` | V-12；任务 |
| 修订摘要 L12、§3.6 L292/293/294、§3.8 L324、§9.7 L1070、§11 D-11-02 L1130、§13-1 L1188、§13 末 L1202 | 08 `§2C` → `§2D`（7+ 处） | X-14 |
| §3.6 L294 / §11 D-11-02 / §13-1 | 信仰结算 owner=21 `FAITH`（R0-DEC-06），08 §4 只做传播/统计，11 只读 `FaithState`；§13-1 关闭（字段名待 08 合稿） | V-17；R0-DEC-06 |
| §5.5 L540/543/547、§5.7 L588、§8.6 L895 | `assets/atlas/atlas_ui.*` → `assets/art/atlas/atlas_ui.*`；`assets/ui/icons.lock.json` → `assets/art/atlas/art.lock.json`；补 25 §6.8 路径口径 | 任务 11 第 3 项；25 §6.8/Q-25-14 |
| §9.10 L1082–1083 / §12.3 L1180 | 纹理预算改三档表 **low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体；high 主图集 `atlas_entities` 4096²、其余 ≤2048²）**；注 10 §9.5/25 §9.3 同表；图标图集 `atlas_ui` 1024² 不变 | V-14；M-03/M-08-7 |
| L739 | `R0 v0.1` → `R0 v0.2`（〔R0:C-03/CRATE-08、R0-DEC-10〕） | 版本 |
| L1113/1115/1119 | 失效锚点修复（4 处） | audit 4E→0E |
| §12.2 只读/命令行 | 补〔R0:C-03/TYPE-09/10/11/12、TYPE-01/02〕 | V-12 |
| §12.3 L1180 | 补〔R0:C-04/BUD-VIEW/RENDER-02〕；注 `render-demo` B9 已出数（原型未迁移） | V-12；M-08-2 背景 |

## 5. 12-确定性存档与重放.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 | 加 `/ R2 早期小修` | — |
| §1 L18 | 补季=100/月=40 账期月/日 240 仅昼夜相位/刻=10 仅显示细分（〔R0:C-04/TIME-01〕） | 任务 12 第 3 项 |
| §2 阶段表 L66/L68 | 随机流补 `WIND`、`PATH_TIE`；`SCRIPT` 标保留未启用 | V-09 连带 |
| §2.2 L98 | 时间轮改“`WHEEL_BUCKETS=4096`（〔R0:C-02/WHEEL-01〕、R0-DEC-11；到期阶段 1 `pop_due`；读档由 16C `ScheduledOp` 按 `due_tick % 4096` 重建）” | V-12；R0 WHEEL-01 |
| §3 L142 | 真源范围 `SYS-0001…008A` → `SYS-0001…0094、8000`；补新系统示例（WIND…REPRO） | V-09；R0-DEC-07 |
| §3 L143 | 删“v0.1 总表不存在/改名”旧段 → “R0 v0.2 已补登 `SYS-008B..0094`；WIND 独立 0x008B；BATTLE 拆 COMBAT+WAR；旧 `SystemId::Fire`/`hash(world_seed,"wind")`/十进制 1–30 作废；保留区 `0x0095–0x009F`” | V-09 |
| §6.2 L326 | `frequencies.ron` → `freq.ron` | X-15 |
| §6.2 表后 L347 | 新增“12 owner 登记（R0-OPEN-10）”：04 `Burns/Ledger/corpses/meals/detritus_pool` → 16E/18B 子区；03 `OreVein`/`WorldHeader`/`pending_hydro` 见 R0 §3.4/12 章登记待 v0.3；16A–E/18A–D 严格按 R0 现行表、BL-C-26 23–28 deprecated | 任务 12 第 2 项；任务 04 第 2 项 |
| §8 L501 前后 | 写入 `StateHash`≠`world_hash` 与 `HashCadence`（默认 400 tick/命令驱动；1024² 23.2 ms、2048² 93.7 ms、`PartsHash` 23.6 ms；禁止每 50 tick 全图、禁止全图逐字节 FNV）；P99 不计全图哈希 tick；mini-sim-demo 17.44 ms 诚实说明（未登记 EV-P36+，不得引用为验收数字）；`C-01/INV-09` 懒层哈希规范化 | M-08-2；R0-OPEN-11；D-23-15 |
| §8 覆盖表 facts 行 | 注明诊断类 `Fact`（`ModFault`/`ModBudgetExceeded`/`ModChannelRejected`/`DataHotReloaded`）标 `#[mp_checksum_excluded]` 不进 `world_hash` 进 `file_hash`（D-23-15） | 任务 12 第 4 项；M-08-4 |
| §11 证据表 L624 | CONTRACTS-R0 行号范围更新为 v0.3 现行（`19-163,165-458,460-623,625-774`）；新增 M-08-2/D-23-15/原型行 | V-12 |
| 旧相对链接 15 处 | `[current-architecture.md]（旧路径 ../research/current-architecture.md）` 等 → 行内代码前作路径（`docs/research/current-architecture.md`（前作）等），不再断链 | 任务 12 第 2 项；audit broken_link 13→0 |
| §13.3 L709 | 旧估“1–3 ms/次” → save-bench 实测 23.2/93.7 ms + M-08-2 频率口径 | M-08-2；`prototype-results-save.md` |
| §12 D-12-02 | BL-C-26 23–28 标 `deprecated in R0 v0.2，作废` | 任务 12 第 2 项 |
| §14 开放 #1/#2/#5 | #1 关闭（R0 v0.2）；#2 关闭（段号统一；子区命名待 v0.3）；#5 关闭（M-08-2） | V-09；任务 |

## 6. 15-经验教训清单.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 | 加 `/ R2 早期小修` | — |
| §1.3 开头 L38 | 命名口径注：与 PL-04 差异见 D-15-02；旧文按 PL-04 引用 L37–L40 的一律改引 L41–L44 | 任务 15 第 3 项 |
| L37/L38/L39/L40/L41/L43 新项目规则 | 补〔R0:…〕引用（C-02/TIME/STAGE/HASH-01、C-03/SAVE、TYPE-17、SYS-0080/81/82、CRATE-03、C-04/GATE-03/15/09、TIER-04；D-23-15/M-08-2） | V-12；任务 |
| §1.1 表 C1 行 L803 | “物种 40→120→300+” → “物种 40→≥120→300–500（C0/C1/C2 容量 40/150/300+）；规则 20k–50k（C2 基准 ≥10k、最终 20k 达标线）” | V-13；M-01 |
| §1.1 表后 | 新增“内容规模教训（M-01）”段（容量 vs 里程碑门槛 vs 规则达标线；数量与质量门禁同时通过） | 任务 15 第 1 项 |
| §4 证据表 | 新增 CONTRACTS-R0 v0.2/M-01/M-02/M-08 行 | V-12 |
| §7 OQ-15-01 | 标“已加口径注，待主进程裁决” | 任务 |
| §7 OQ-15-05 | 关闭（16 R1 + M-08-1） | 任务“已关闭项标注” |
| L298/300/309/312/324 | 失效锚点修复 5 处（GameView.cpp、Team.java、species.rs、JobQueue.cs 路径 `Models/Job/`、EntityFactory.cs） | audit 5E→0E |

## 7. 17-参考资料与学习清单.md

| 节/行 | 旧 → 新 | 依据 |
|---|---|---|
| 头信息 L3 | 加 `/ R2 早期小修` | — |
| §0 L9/L12 | 三层索引 A 组补内容种子/音频方案；跨章契约引〔R0:C-0x/ROW〕；本轮状态更新（Round 2 完成、7 分册 revised-r0v02、EV-P01…P35 已登记、未登记原型清单、I-01/02/03 均裁决） | V-12/V-18；任务 17 |
| §1.1 L22 | 数字口径行补具体〔R0:C-01/H-01、C-02/SYS-0010、C-03/SAVE-18、C-04/STG-SUM〕 | V-12 |
| §1.2 L33–39 | 扩展调研库补 `E-AI/E-AS/E-DT/E-OSM/E-PX`；台账补 `〔R0:…〕`/`M-xx`；IDEAS/原型补 P-save-bench 等 | 任务 17 第 1 项 |
| §2.3 | 新增 E-AI/E-AS/E-DT/E-OSM/E-PX 五行 | 任务 17 第 1 项 |
| §2.4 L192–204 | 分册全部 revised-r0v02；blueprint 补 AUDIO_PLAN/CONTENT_* ×3/COLLAB_WORKFLOW/r0-v02-changes/prototype-results-*.md；原型各节状态更新；新增未登记原型行（save-bench/path-bench/weather-elem-bench/ai-bench/worldgen-bench/economy-bench/mini-sim-demo） | 任务 17 第 1/3 项 |
| §3.2 L234–250 | 状态来源改 01–07 全部 revised-r0v02；V01–V07 状态列同步 | 任务 17 第 3 项 |
| §3.3 L263–274 | 补 AUDIO_PLAN、CONTENT_BESTIARY_EXPANDED、CONTENT_WORLD_LORE、CONTENT_BUILDINGS_ITEMS_TECH、prototype-results 系列、COLLAB_WORKFLOW；CONTRACTS-R0 标 v0.2 终稿（880 行）/v0.3 现行；PERF_BUDGET v1.1；evidence-ledger v1.2 | 任务 17 第 1 项 |
| §3.4 L282 | I-03 改“已裁决 B 分阶段 adopted（R0-DEC-04；`verdict.md` 已落盘）”；新增 QA Round 2、分册/R0/R2 审校行 | V-18；任务 |
| §6.2 L596 | `ops` 段 26 → 段 11（`jobs_ops`，R0 §3.4/SAVE-11；BL-C-23 段 26 作废） | V-11 |
| §6.1 L531/L618/L631 | “I-03 待裁决/探索”→“裁决 B 分阶段/verdict” | V-18 |
| §8 证据表 L692–704 | 分册行、I-03 行、原型行、审校行更新；新增 CONTRACTS-R0/M 裁决行与新增文档行 | V-12；任务 |
| §10 T-REF-02/03 | 扩展调研 4→10；未落盘项改为“未登记 EV-P36+ 的原型结果” | 任务 |
| §11 Q-17-07/08/09 | 关闭（volumes 已 revised-r0v02；I-03 verdict 已落盘；EV-P01…P35 已登记） | 任务 17 第 3 项 |

## 8. 跨章照会 / 遗留

1. **25/10 纹理页表**：11 已按 M-03/M-08-7 写“high 主图集 `atlas_entities` 4096²、其余 ≤2048²”；25 §9.3 仍写“3×2048²”，请 25/10 owner 按 M-08-7 同步（Q-25-01）。
2. **R0-OPEN-10 子区命名**：12 已以 owner 身份登记 04 生态表→16E/18B、03 三结构→待 v0.3；请主进程在 R0 v0.4 确认正式子区名与 `OreVein`/`WorldHeader` 是否入 `world_hash`。
3. **`IDEAS_REGISTRY.md`**：I-01/I-02/I-03 行仍 `open`，请主进程同步为已裁决（17 已按 verdict 写）。
4. **13/09 仍待回改**：13 章预算/时间轮/内容档与 09 章路径预算不在本批，按报告由 13/09 owner 处理。
5. **R0 版本**：任务指定 v0.2（19:11）为权威；盘上 `CONTRACTS-R0.md` 已升 v0.3（19:36，920 行，新增 `C-01/INV-09`、`C-03/NET-01`、`C-04/PATH-01`、`R0-OPEN-11`、`FreqSpec.sym/enabled` 等，v0.2 行号与口径全部保留）。本批所有引用与 v0.3 兼容，12 已吸收 `INV-09` 与 `R0-OPEN-11`；建议主进程在下一波把各章“R0 v0.2”字样统一为“R0 v0.3（现行）”。
6. **未改文件**：02/05/06/07/08/09/10/13/25 章节文件、R0、SHARED_CONTEXT 均未改；未访问 `repos/`；仅在 `INBOX.md` 追加 1 条 finding。
