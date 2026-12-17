# 专题 R2 后定点小修日志（fix-themes-final-log）

- 日期：2026-12-18（21:00–21:20 +08:00，夜班跨日；原写 2026-12-17 有误，2026-12-18 patrol-f r1 更正）｜任务：`fix-themes-final`（按 `synthesis/qa/themes-final-signoff.md` §5 精确修订 4 篇需小修专题 + 同步 Note）
- 依据：`themes-final-signoff.md` §5.1 TH-01…TH-04（P1）、§5.3 最小机械修清单；`CONTRACTS-R0.md` v0.3.1 `C-01/H-01..H-12`、`C-01/W-01/W-02`、`C-01/STATE/FLAG/INV-07`、`C-02/SYS-0086`、`C-03/TYPE-17`、`C-04/RENDER-05/06`；`SHARED_CONTEXT.md` §9–§14（M-01…M-11；其中 M-13 裁决见 `R2_ISSUES_REGISTRY.md` §4“渲染 LOD 唯一表/截图基线”条）；`evidence-ledger.md` v1.2/`PERF_BUDGET.md` v1.1（EV-P17…P24）；`research-multiplayer-mod-llm.md` §2.10/§2.11。
- 范围：**仅** `synthesis/themes/01-worldgen-terrain.md`、`01-worldgen-terrain.appendix.md`、`03-cellular-automata-grid-physics.md`、`14-multiplayer-networking.md`、`19-rendering-ui-god-tools.md` 及对应 4 篇 Note（`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-{01,03,14,19}-*.md`）；其余 16 篇专题、`EXTRA_INDEX.md`、契约文件均未改。
- 说明：19 主文于 21:08–21:12 被并发进程（R2/M-13 同步）追加了 M-13 裁决注（L86/L192），本任务保留并与之对齐（见 §4）。

---

## §1 TH-01 · 专题 01（TerrainBase 12 字段 / state / flags / flow_dir；P1）

**主文 `synthesis/themes/01-worldgen-terrain.md`**

| 行（修后） | 旧 | 新 | 依据 |
|---|---|---|---|
| L7 一句话结论 | 118 字（含“L1/L2/L3 分级承诺…跨平台一致列为 L2 目标”等） | 57 字（≤80）：“以「阶段管线 + 每阶段冻结子种子 + 256² 粗格气候 + 降序单趟汇流 + 数据表群系」在生成期一次求解，运行期只读；编辑走 flow_dir 有界 rehydro，确定性按 L1 硬门禁、L2 目标分级。”详版保留在执行摘要 | TH-01/TH-21 同类（R1-10） |
| L13 执行摘要 C-01 句 | “16 B 稳态 TerrainBase（`state` 为火/冰唯一权威、`flags` 去火/冰位、`rsv→state`）+ …” | “16 B 稳态 TerrainBase（R0 v0.3.1 C-01 12 字段零填充：`resource` 在热层、`state` 位 0–1 火/位 2–3 冰/位 4–7 stage、`flags` 去火/冰位、`flow_dir` 高 3 向/低 5 级且 level=0 方向清零）+ …” | `C-01/H-02/H-09/H-10/H-11` |
| L71–75 冲突 1 裁决 1–4 | 11 字段 15 B + 1 B 对齐填充；`resource` 移出热层；`state` 位 4–7 保留；`flags` 移除火/冰位后为“其他派生/临时标志” | 12 字段零填充 16 B：`biome@0, resource@1, elev@2-3, water@4, moist@5, temp@6, veg@7, tree@8, flags@9, flow_dir@10, state@11, owner@12-15`；`size_of::<TerrainBase>() == 16`、`align_of == 4`，无 padding、无填充行；`resource` 高 4 位矿种（0=无，1=Ore…10=WildCrop，11–15 预留）/低 4 位丰度 0–15，精确储量走侧表 `resources`；`state` 位 4–7=`stage`（0 稳定/1–7 退化链深度/8–15 恢复阶段）；`flags`=`FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7`（bit4/bit7 未分配前恒 0）；`flow_dir` 高 3 位方向+低 5 位等级且 level=0 方向清零；EcoDynamic 基础 `grazed+recover`（可选第 3 字节 `aux`）按 64×64 块懒分配；`shadow`/`river_flow`/`Field.dist`/`settlement_owner` 派生不入热层（引 `C-01/W-01/W-03/D-01/D-02`）；治理行断言改 `size_of::<TerrainBase>() == 16` + `align_of == 4` | R0 v0.3.1 `C-01/H-01..H-12`、`C-01/H-02A`、`C-01/H-10A`、`C-01/STATE`、`C-01/FLAG`、`C-01/W-01/W-03` |
| L92 冲突 3 裁决 | “……或用 flags bit7 NO_DOWNSTREAM 显式标记，并同步改……” | “……（`flags` bit7 为 `SPARE7` 预留，不用于此；R0 v0.3.1 `C-01/H-10`/`C-01/H-10A`），并同步改……” | `C-01/FLAG-07`（WX-02 位占用被拒/延后） |
| L311–321 注册表（§6） | 11 行（缺 `resource`、有 `（对齐填充）` 行、`state` 位 4–7 保留、`flags` 含 “bit7 NO_DOWNSTREAM 或备用”、`veg / tree` 合并行） | 12 行 `biome @0 / resource @1 / elev @2-3 / water @4 / moist @5 / temp @6 / veg @7 / tree @8 / flags @9 / flow_dir @10 / state @11 / owner @12-15`；`state` 位 4–7 stage；`flags` 8 位名；删除填充行 | `C-01/H-01..H-12` |
| L329 治理规则 | “`const _: () = assert!(size_of::<CellFields>() == 16);` 进 CI……对齐填充恒 0” | “`const _: () = assert!(size_of::<TerrainBase>() == 16);` 与 `align_of == 4` 进 CI……world_hash 范围=TerrainBase 全 12 字段 + 世界配置 + WorldGenSpec；保留位/`SPARE4`/`SPARE7` 恒 0 并断言（布局无填充）” | `C-01/INV-01`、`C-01/K-06`、`C-01/INV-09` |
| L401 M2 行动项 | “`state` 火/冰唯一权威、`flags` 去火/冰位、`rsv→state`；+ 独立 2–3 B EcoDynamic” | “R0 v0.3.1 `C-01` 12 字段零填充：`resource` 在热层、`state` 位 4–7 stage、`flags` 去火/冰位且 bit7=`SPARE7`；+ 独立 2–3 B EcoDynamic 懒分配” | 同上 |

**附录 `synthesis/themes/01-worldgen-terrain.appendix.md`**

| 行（修后） | 旧 | 新 | 依据 |
|---|---|---|---|
| L3 头注 | 无 R0 版本 | 追加“字段布局与位域按 `CONTRACTS-R0.md` v0.3.1 `C-01` 冻结” | 版本标签 |
| L5 附录 A 标题 | “已按 `CONFLICT_ADJUDICATION.md` A-01 / D-01 冻结” | “已按 `CONTRACTS-R0.md` v0.3.1 `C-01` 冻结” | — |
| L11 原则 3 | “D-01 的 11 个字段 15 B + 1 B 对齐填充” | “R0 v0.3.1 `C-01/H-01..H-12` 的 12 字段、零填充、`align_of == 4`，无 1 B 对齐填充行” | TH-01 |
| L12 原则 4 | `size_of::<CellFields>()`；物理顺序以 R1 重排为准 | `size_of::<TerrainBase>() == 16` + `align_of == 4`；静态断言 flags/state 与 `C-01/FLAG`、`C-01/STATE` 一致；偏移以 R0 v0.3.1 `C-01` 为准 | `C-01/INV-01` |
| L14 原则 6 | “1 B 对齐填充恒 0 可跳过” | “覆盖 TerrainBase 全部 12 字段……布局零填充逐字段覆盖，无 padding 可跳过；保留位/`SPARE4`/`SPARE7` 恒 0 并断言” | `C-01/INV-09` |
| L16–32 A.2 表 | 11 字段（无偏移列、无 `resource`、`state` 位 4–7 保留、`flags` 含 NO_DOWNSTREAM、有对齐填充行；`temp` 写“可由气候系统按季节更新”） | 12 字段 + 偏移列（0/1/2–3/4/5/6/7/8/9/10/11/12–15），删填充行、补 `resource@1`（高 4 矿种/低 4 丰度，侧表 `resources`）、`state@11` 位 4–7 `stage`、`flags@9` 8 位名、`flow_dir@10`、`owner@12–15`；`temp@6` 改为“基准温度，运行期有效温度查 `ClimateGrid`，不回写”；合计行改“零填充……`size_of == 16` / `align_of == 4`” | `C-01/H-01..H-12` |
| L34–53 A.3 | 仅 flags 位表（bit2/bit4“释放”，bit7 “NO_DOWNSTREAM 或备用”） | 新增 `state` 位表说明（`C-01/STATE`：fire/ice/stage，保留码 3 断言失败）；flags 位表按 `C-01/FLAG` 重写：bit2=`SNOW`、bit4=`SPARE4`、bit7=`SPARE7`（恒 0、不作无下游标记）；冻结注改引 R0 `C-01` | `C-01/STATE`、`C-01/FLAG` |
| L73 A.5 EcoDynamic 行 | `ext（可选扩展）` | `aux（可选第三字节）`，默认不分配、语义另立子编号、不承载火/冰（`C-01/W-01`） | `C-01/W-01` |
| L215 附录 D D2 处理建议 | “改‘level=0 即无下游，方向位清 0’，或使用 flags bit7” | “改‘level=0 即无下游，方向位清 0’（R0 `C-01/H-10`；flags bit7 为 `SPARE7` 预留，不用于此）” | `C-01/H-10` |

**Note `2026-12-17-theme-01-worldgen-terrain.md` L17**：每格预算段旧“D-01 字段表 11 字段 15 B + 1 B 对齐填充 / `rsv → state` / `resource` 移出热层” → R0 v0.3.1 `C-01` 12 字段零填充（含 `resource`、`state` 位 4–7 `stage`、`flags` 8 位名含 `SPARE7`、`size_of==16`/`align_of==4`）；EcoDynamic `aux` 第三字节。

**残余 grep**：`11 字段|11 个字段|位 4–7 保留|NO_DOWNSTREAM|1 B 对齐填充` 在 01 主文+附录有效命中 **0**（其余命中均为否定句“无 1 B 对齐填充行 / 不作无下游 / 不另加热层 / 12 字段”）。

---

## §2 TH-02 · 专题 03（ElemChunk `kind+aux+temp_cx10` + 瞬态 `moved`；`SystemId::ELEM`；P1）

**主文 `synthesis/themes/03-cellular-automata-grid-physics.md`**

| 行（修后） | 旧 | 新 | 依据 |
|---|---|---|---|
| L158 冲突 4 裁决 | `ElemCell { kind: u8, state: u8, aux: u8, stamp: u8 }`（4 B）；`state_semantics` | 冻结布局 `ElemChunk` 持久 4 B/格 = `kind: u8 + aux: u8 + temp_cx10: i16`（4 KiB/块，`size_of::<ElemChunk>() == 4096`）；`aux_semantics`（寿命/倒计时/朝向/颜色变体/私有标志）；`temp_cx10`=0.1 °C；不设格内状态位或写戳字节，写戳/去重改用每块瞬态 `moved: [u64;16]`（128 B/块，每 tick 重建、不入档、不入每格预算） | `C-01/W-02` |
| L212–233 P2 写戳伪代码 | generation 自增 + `cells[cell].stamp = generation+1`；`c.stamp.wrapping_sub(gen)==1` | 改为“参考模式（21-sandspiel）”注释 + 自研 `mark_moved` / `was_moved` / `moved: [u64;16]` 每 tick 重建、奇偶扫描 `tick & 1`；复杂度注改为“自研改用每 tick 重建的 `moved` 位图，无回绕问题” | `C-01/W-02` |
| L378–379 表 C | 存储行 `[ElemCell; 1024]`；`ElemCell {kind,state,aux,stamp}` 行 | 存储行写 `ElemChunk` 持久（`kind+aux+temp_cx10`）4 B/格 + 128 B/块瞬态 `moved`；新行 `ElemChunk 持久布局`（`kind:[u8;1024]+aux:[u8;1024]+temp_cx10:[i16;1024]`，`size_of == 4096`） | `C-01/W-02`、`C-01/INV-07` |
| L389、L419 | `SystemId::Elem` | `SystemId::ELEM` | R0 `C-02` 全大写常量名（TH-23 同类） |
| L398 内存表 | 仅持久 4 B | 持久 4 B + 瞬态 `moved` 128 B/块（全活跃 128 KiB@1024²、512 KiB@2048²），注明不入档 | `C-01/W-02` |
| L453 避坑 3 | “元素表显式声明 `state/aux` 语义” | “元素表显式声明 `aux` 语义” | — |
| L480 M1 | `kind/state/aux/stamp: u16` 或块级 generation | `kind:[u8;1024]`、`aux:[u8;1024]`、`temp_cx10:[i16;1024]`（4 KiB/块，`size_of == 4096`）+ 瞬态 `moved: [u64;16]`（128 B/块，每 tick 重建、不入档、不入每格预算） | `C-01/W-02` |
| L492 S3 | `Sample{kind,state,aux,temp,water,fire}` | `Sample{kind,aux,temp_cx10,temp,water,fire}` | — |
| L514–530 19 章 MVP 数据结构 | `ElemCell {kind,state,aux,pad}`；`ElemLayer { chunks, generation }` | `ElemChunk { kind:[u8;1024], aux:[u8;1024], temp_cx10:[i16;1024] }`（持久 4096 B，`INV-07`）+ `ElemChunkRt { moved:[u64;16], present:[u64;16], active }`（瞬态，读档/重建清零）+ `ElemLayer { chunks, rt }`；内存行补瞬态说明 | `C-01/W-02`、`C-01/INV-07` |
| L528 04 章边界 | “可选 `aux` 位” | “可选 `aux` 标志” | — |

**Note `2026-12-17-theme-03-cellular-automata-grid-physics.md`**：L14 第 2 条存储改为 `kind+aux+temp_cx10`（`size_of==4096`）+ 瞬态 `moved: [u64;16]` 128 B/块 + `present`；L16 `SystemId::Elem` → `SystemId::ELEM`。

**残余 grep**：`ElemCell|stamp: u16|SystemId::Elem([^A-Z]|$)` 在 03 主文 = **0**（全 20 篇中 `ElemCell` 仅 15:238 出现 1 次，为“不扩 03 的 4 B `ElemCell`”的历史指称，属已冻结篇、未动）。

---

## §3 TH-03 · 专题 14（StateHash@50 + world_hash 低频/命令驱动；锁步；结论≤80；省略号锚点；P1）

**主文 `synthesis/themes/14-multiplayer-networking.md`**

| 行（修后） | 旧 | 新 | 依据 |
|---|---|---|---|
| L7 一句话结论 | 101 字 | 70 字（≤80）：“单机先做固定步长 + 命令日志 + 状态校验和的确定性内核；联机首选主机排序确定性锁步；断线/中途加入用存档快照 + 切换标记 + 缓冲重放 + Epoch 门控；状态同步与预测回滚仅作备选。” | TH-13 |
| L81 C5 代价 | “周期哈希有 CPU 成本（`hash_every_ticks=50` 可调）” | 每 50 tick 只做轻量 `StateHash`/`PartsHash`；全图 `world_hash` 仅在存档/回放检查点/失步诊断低频点（默认每 400 tick 或命令驱动 `HashCadence`）；**禁止每 50 tick 全图 `world_hash`**（save-bench 1024²≈23.2 ms、2048²≈93.7 ms；`C-02/SYS-0086`、`C-03/TYPE-17`、M-08-2） | TH-03 / M-08-2 |
| L178 Q7 标题 | “Q7（Mindustry 是否帧同步）” | “Q7（Mindustry 是否锁步）” | TH-13 / 术语表 K1 |
| L257–262 伪代码 §5 | `if host.tick % H == 0: broadcast(HashReport{… world_hash: world_hash(world), parts: parts_hash(world)})`；`H = net.hash_every_ticks` | 每 50 tick（`state_hash_ticks`）只广播轻量 `StateHash{ tick, world_hash(轻量增量), parts }`；全图 `world_hash` 仅在 `host.tick % W == 0`（`world_hash_ticks=400`）或命令驱动 `HashCadence` 时经 `WorldHashReport` 广播；注释“全图低频；禁止每 50 tick 全图” | `C-02/SYS-0086`、`C-03/TYPE-17` |
| L264 参数与来源 | `H=50` 兼表 world_hash；无禁止句 | `D=2`、`state_hash_ticks=50`（`H=50` 仅承载 `StateHash`/`PartsHash`，不承载全图 `world_hash`）、`world_hash_ticks=400`、`max_peers=8`、`max_lag_ticks=10`；补“禁止每 50 tick 全图 `world_hash`（save-bench 1024² 23.2 ms / 2048² 93.7 ms；`C-02/SYS-0086`、`C-03/TYPE-17`）” | 同上 |
| L296–302 P4 伪代码 | `world_hash = blake3(tick || roster || …)`；`r.world_hash != world_hash(local)` | `StateHash{ tick, world_hash:[u8;32]（TYPE-17 字段名，轻量增量）, parts: PartsHash }`；`parts_hash = blake3(tick||roster||…)`；全图 `world_hash = blake3(全图事实…)` 注释“存档/回放检查点/失步诊断时计算”；比对改 `r.state_hash != state_hash(local)` | `C-03/TYPE-17` |
| L326 P5 `Welcome` | `Welcome{peer, role, epoch, tick, world_hash, D, H}` | `Welcome{peer, role, epoch, tick, state_hash, D, H}` | — |
| L336 参数表 | `hash_every_ticks=50` | `state_hash_ticks=50`、`world_hash_ticks=400` | `C-02/SYS-0086`、M-08-2 |
| L608 推断项 | `D=2`、`H=50`、… | `D=2`、`state_hash_ticks=50`、`world_hash_ticks=400`、… | — |
| 省略号锚点 9 处（原 L21/24/109/111/115/476/495/501 等） | `annotations/.../entity/EntityIO.java:131-231`、`.../ecs.md:313-440`、`.../prediction-guide.md`、`32-worldbox-mcp:.../MainThreadDispatcher.cs:25-40`、`14-space-station-14:.../CVars.cs:287-300` | 回填全路径：`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231`、`15-ss14-docs:src/en/robust-toolbox/ecs.md:313-439`（文件 439 行，截到末行）、`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md`、`32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40`、`14-space-station-14:RobustToolbox/Robust.Shared/CVars.cs:287-300` | R2-13/R2-14；文件行数回读 |

**Note `2026-12-17-theme-14-multiplayer-networking.md` L16**：第 4 条改为每 `state_hash_ticks=50` 只上报轻量 `StateHash`/`PartsHash`；全图 `world_hash` 仅低频（`world_hash_ticks=400` 或命令驱动 `HashCadence`）、禁止每 50 tick 全图（save-bench 23.2/93.7 ms；`C-02/SYS-0086`、`C-03/TYPE-17`、M-08-2）。

**残余 grep**：`hash_every_ticks` = **0**；`H=50.*world_hash` / `world_hash: world_hash(world)` 仅剩 L261/L264 的禁止句/低频句（否定语境，非有效口径）；`\.\.\./` 在 14 = **0**。

---

## §4 TH-04 · 专题 19（去“相机驱动模拟 LOD”；M-03 纹理表；EV-P17…P24；行号；TH-18/TH-04；P1）

> 并发说明：19 主文 L86 与 L192 在 21:08–21:12 由并发进程写入 M-13 裁决注（“以蓝图 10 章 §4.3/§9.3 为渲染 LOD/截图基线/可见实体与阈值唯一来源；D-10-07 旧 2000 实例切自研作废、内置 `Sprite` ≤约 2k–5k、20k 走自研 48 B 实例批；可见实体上限 ≤5,000”）。本任务保留该裁决注，并将自身原先的“待 R0-OPEN-12 裁定”注（L211/L313/L501 与 Note:18）对齐为 M-13 已裁口径（`R2_ISSUES_REGISTRY.md` §4 与 R2I-0094 FIXED；`R2_ISSUES_REGISTRY.md:172`）。

**主文 `synthesis/themes/19-rendering-ui-god-tools.md`**

| 行（修后） | 旧 | 新 | 依据 |
|---|---|---|---|
| L18 证据地图 06-rim-rs 行 | “相机 LOD……视野内 1–5 tick / 视野外 15 tick 逻辑 LOD 由相机驱动” | “相机 LOD（**反例：违背 C-03/D-02，自研不照搬**）……**反例**：视野内 1–5 tick / 视野外 15 tick 逻辑 LOD 由相机驱动（模拟 LOD 须由持久分区 `Loaded/Settled/Periphery/Background` 决定）” | TH-04 / `C-02/HASH-01` 规则⑥ |
| L82 C5 结论尾 | “……despawn/spawn 不同表示；相机驱动模拟 LOD。” | “……渲染 LOD 随缩放/镜头；**模拟 LOD 由持久模拟状态分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定，不得由渲染相机决定**（R0 `C-02/HASH-01` 硬规则⑥、`C-04/RENDER-05/06`）。” | TH-04、`C-04/RENDER-05/06` |
| L83 C5 机制 | 06-rim-rs 相机 `UpdateRate` 作为机制 | 同行句尾加“——**反例（违背 C-03/D-02，自研不照搬）**” | TH-04 |
| L86 C5 适用条件 | “建议运行时 4.0/3.2、16.0/12.8，截图基线 3.5/14/48……见 art-baseline-research.md:20” | 保留并含 M-13 已裁注（并发进程写入）：以蓝图 10 章 §4.3/§9.3 为唯一来源，19/15 改为引用 10 章 | M-13 |
| L150 C16 代价 | “RD-17：high 仅 atlas_entities 4096²=64 MiB……” | 追加 M-03/M-08-7 统一纹理预算表：low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体）；high 主图集 `atlas_entities` 4096²，其余 ≤2048²（旧 3×2048² deprecated） | TH-18 / M-03 / M-08-7 |
| L192 新分歧 3 裁决 | “以原型实测阈值为准……（RD-05）” | 保留并含 M-13 已裁注（并发进程写入）：旧 2000 实例切自研作废、内置 `Sprite` ≤约 2k–5k、20k 自研 48 B 批、可见 ≤5,000；追加实测参考（EV-P23 20k 未达 B4；EV-P17 自研 rt640 20k 串行 P95 0.933 ms，【原型实测·开发机】[原型未迁移]） | TH-18、M-13 |
| L211 新分歧 7 裁决 | “……待主进程按 R0-OPEN-12 裁定” | “主进程 M-13 已裁：以蓝图 10 章 §4.3/§9.3 为渲染 LOD/截图基线/可见实体与阈值唯一来源，19/15 章改为引用 10 章；`C-04/RENDER-05/06` 已冻结……；章节回改归 R2。” | M-13 |
| L217 Q11 回应 | `cb_browser_ui` 与 `cb_simulation/.../ui` | `19-citybound:cb_browser_ui/src/lib.rs:66-90` 与 `19-citybound:cb_simulation/src/land_use/ui/mod.rs` | 最后一个省略号锚点回填（R2-13） |
| L253 P2 注 | 仅 `ext-research §2.1/§9.2` | 追加 EV-P19：rt480×270 串行 P95 1.017 ms < native1280 1.551 ms（【原型实测·开发机】[原型未迁移]）；模式 B 为默认管线依据 | TH-18 / EV-P19 |
| L313 P4 参数 | “截图基线固定 3.5/14/48；聚合块……” | 截图基线注改“M-13 已裁：以蓝图 10 章 §4.3/§9.3 为唯一来源”；追加渲染实测：rt640 20k 串行 P95 0.933 ms、1% low 806 FPS；native1280 1.551 ms；逐精灵 20,004 draw 2.738 ms；Bevy 0.20.1 内置 Sprite 20k 未达 B4（EV-P17…P24，RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy，【原型实测·开发机】[原型未迁移]） | TH-18 / EV-P17…P24 |
| L398–404 P8 预算表 | 3 行仅引 ext-research/RD-17 | 渲染整帧行加 EV-P23（Bevy 内置 20k 未达）；20k 提取行加 EV-P17/P21（基数排序 0.103 ms）；纹理行改三档 low ≤16 / medium ≤64 / high ≤128 MiB（含法线与字体；high 实配 88 MiB；high 主图集 `atlas_entities` 4096²、其余 ≤2048²） | TH-18 / M-03 / M-08-7 / EV-P21/P23 |
| L501 M5 | “先用 Bevy 内置 Sprite；……LOD 三档（4/16 px/格 + 滞回 3.2/12.8）” | 加 EV-P23（20k 未达 B4 → 按实测阈值自研 48 B 批或 LOD 压到 2–5k，带戳）、阈值注改“M-13 已裁：阈值/截图基线以蓝图 10 章 §4.3/§9.3 为唯一来源” | TH-18、M-13 |
| L584 锚点 34 | `performance.ts:8-12,56-64` | `performance.ts:8-12,53-61`（文件 61 行；`applyPerformanceSettings` 在 53–61） | R2-14 / TH-18 |

**Note `2026-12-17-theme-19-rendering-ui-god-tools.md`**：L18 第 6 条删“相机驱动模拟 LOD（06 的 UpdateRate）”，改“渲染 LOD 随缩放/镜头，模拟 LOD 由持久分区 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）决定，不得由渲染相机决定（`C-02/HASH-01` 规则⑥、`C-04/RENDER-05/06`）；06 的 `UpdateRate` 标为反例、不照搬”，LOD 注改 M-13 已裁口径（10 章 §4.3/§9.3 唯一来源、D-10-07、可见 ≤5,000）；L23 第 11 条纹理预算改三档（low ≤16 / medium ≤64 / high ≤128 MiB）并补 EV-P17…P24 带戳引用、过绘分档 low/medium ≤2.5×、high ≤10×。

**残余 grep**：`相机驱动模拟 ?LOD` = **0**；`逻辑 LOD 由相机驱动` 仅 L18 的**反例**标注；`\.\.\./` 在 19 = **0**；`待主进程按 R0-OPEN-12` = **0**。

---

## §5 验证

```text
grep（20 篇主文 + 6 附录）：
- 01 主文+附录：11 字段/11 个字段/位 4–7 保留/1 B 对齐填充/NO_DOWNSTREAM（非否定语境）= 0
- 03 主文：ElemCell / stamp: u16 / SystemId::Elem（非 ELEM）= 0
- 14 主文：hash_every_ticks = 0；H=50 仅存“仅承载 StateHash/PartsHash”注；\.\.\./ = 0
- 19 主文：相机驱动模拟 LOD = 0（“逻辑 LOD 由相机驱动”仅反例行）；\.\.\./ = 0

AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
→ ok: 20 note(s) tree and relative links verified            (exit 0)
AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
→ ok: 20 note(s) verified                                    (exit 0)
```

- 未改动 16 篇已冻结专题、`EXTRA_INDEX.md`、契约文件；`git status` 中他人在飞改动（prototype/*、blueprint/*、qa/* 其他文件）未触碰。
- 结论：**20/20 篇专题（含 6 附录）残余 P1 = 0，可冻结**；残余 P2（TH-05…TH-22 中不属 01/03/14/19 的项）维持 signoff 原判，并入 R2 融合批处理。详见 `synthesis/qa/themes-freeze-readiness.md`。
