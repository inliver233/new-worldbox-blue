# Agent Note: 第 02 册决策：稀疏元素覆盖层、p=v/40 尺度换算与 CPU 权威网格物理

Status: implemented

## Problem

主世界已锁定 1024² 瓦片、1 格 = 4 m、10 tick/s、单步 4 ms、16 B/格热层，且火/水/冰/植被/温度/湿度已在 04 章与热层里有权威字段。如果照搬 Powder Toy/Sandspiel 做全图落沙 CA、瓦片级气压或逐格热扩散，会同时与三件事冲突：① 16 B/格热层已满（A-01），元素/气压/温度场无法再进热层；② 瓦片级 CA 直接“每 tick 移动一格”等于 40 m/s（1 格 = 4 m、10 tick/s），会出现 40 m/s 的洪水/火线；③ 全图每 tick 精算的成本已被原型实测否决——1024² 全图简单 CA 1.79 ms（占 4 ms 的 44.8%，PERF_BUDGET EV-P01）、2048² 7.74 ms（占 8 ms 的 96.8%，EV-P02），戳 `【原型实测·开发机】`。同时需要回答 CPU 顺序 CA 与 GPU 块 CA/全 GPU 粒子的取舍、写戳回绕、热传导守恒、反应表组织与存档/哈希边界。

## Decision

本决策由分册 `synthesis/volumes/02-world-grid-physics-climate.md` §7 承载（新增第 19 章《元素网格物理》的蓝图依据），契约以 `CONTRACTS-R0.md` v0.3.1 为唯一权威（引用写 `〔R0:…〕`），事实如下：

### 1) 稀疏元素覆盖层（A-02 落地，不占 16 B 热层；〔R0:C-01/W-02、C-03/SAVE-18〕）

- 新增 `wb_world::elem` 稀疏覆盖层（`wb_world` 内模块，crate 归属 `C-03/CRATE-05`；`wb_world` 仅依赖 `wb_core`/`wb_api`/`wb_data`），只承载“可流动/可扩散/可反应”的瞬态物质：熔岩、油、酸、毒气、烟、蒸汽、沙/泥、灰、冰、魔力/腐化等。**火/水/冰的最终值仍以热层 `state.fire`/`water`/`state.ice` 与 `Burns` 为唯一权威**；元素层通过三个受控接口 `HeatSources`、`water`、`Burns` 与主世界交互，并在 CA 提交阶段末尾批量 `bridge_flush`。
- 存储（`C-01/W-02`、`C-01/INV-07`）：仅活跃 32×32 区块分配 `ElemChunk`，持久 4 B/格 = `kind [u8;1024]` + `aux [u8;1024]` + `temp_cx10 [i16;1024]`（4 KiB/块，`size_of::<ElemChunk>() == 4096`）；另有瞬态 `moved [u64;16]` = 128 B/块（0.125 B/格），每 tick 重建、不入档、不入每格预算——合计 **4.125 B/格**。**无 `present` 位图**（以 `kind==0` 跳过）。`BTreeMap<ChunkIdx, ElemChunk>` 稀疏分配，1024² 全活跃最坏持久 4 MiB、典型 <0.2 MiB，2048² 最坏 16 MiB。`kind=0` 为 Empty；`temp_cx10` 是 0.1℃ 元素温度 `i16`（覆盖熔岩 1200℃ 等），**不是 LUT 索引**；`aux` 为生命/朝向/颜色变体/元素私有标志，语义由元素表 `aux_semantics` 显式声明。
- 元素表：MVP 10 元素（Lava/Oil/Acid/PoisonGas/Smoke/Steam/Sand-Mud/Ash/Ice/Mana-Corruption，专题 03 裁决）；v1 数据表 24 元素（Empty/Stone/Wall/Ice/Snow/Wood/Leaves/Ash/Sand/Soil/Gravel/Salt/Seed/Water/Lava/Oil/Acid/Mud/Steam/Smoke/Gas/Ember/Spark/Magic，蓝图研究 §4.2），目标 64、`u8` 上限 255。`Ember` 只是短命火苗/热源，不替代 `Burns`。
- 桥接规则：元素 `Water` 落格 → `water = min(water+amount, 255)`（陆上小水洼先把 `water` 加到 ≤3，不触发 `rehydro`），累计超 `merge_threshold=32` 并入 tile 并移除元素；`Lava` 遇水/冰 → `Steam` + 水清零/减半 + 可选 `elev += 2 dm`；`Ice/Snow` → `state.ice`/`flags.SNOW`；`Acid` 溶解 `tree/veg` 必须走 `WorldMap::edit`；元素层**禁止**直接改 `biome/elev/water` 或另起水/火 CA；tile 层不每 tick 扫元素层。

### 2) 固定更新顺序与确定性（〔R0:C-02/SYS-0012…0014、HASH-01〕）

- `grid_physics_tick` 属阶段 2 `Phase::Environment` 的 **2b 子步**；`ELEM` 0x0012、`AIR` 0x0013、`HEAT` 0x0014，预算键 `BUD-ENV-B`（`C-02/SYS-0012…0014`、`C-04/STG-2B`）。每 tick 对到期活跃块（`ChunkIdx` 升序，半活跃块每 4 tick）执行固定阶段：`coarse field（Phase 2）→ transition（整数热传导 + 阈值相变）→ react（反应表）→ move（粉末/液体/气体/能量）→ bridge_flush`；相变后本 tick 不再 `update/move`；x 方向随 `tick & 1` 奇偶翻转。
- 防重入用块级 `moved` 位图（每 tick 清零，无回绕），不用 8 位 `clock`（`21-sandspiel` 约每 128 tick 回绕误跳）。
- 随机只用无状态 `derive_seed(world_seed, SystemId::ELEM, cell_key, tick, salt)`（或 `stream(...)`），`salt` 是固定 `SaltTag` 标签枚举（`DIAGONAL/REACTION/SPREAD/LIFE/MOVE/HEAT` 各一常量，非计数器；`C-02/HASH-01`）；禁止用遍历序号或全局 `rand()`/`Math.random()`/`thread_rng()`；同一 `(sys, entity, tick, salt)` 随机消耗与分支无关；同一 `(x,y,tick,salt)` 与活跃集遍历顺序/线程数无关。冲突按 `OrderKey(tick, phase, priority, 稳定ID)` 裁决（`C-03/ID-04`），先写者成功，后写者重读失败即放弃。

### 3) 尺度换算（A-03 落地）

- 所有瓦片级移动/扩散规则用概率门把速度换算为 `p = v(m/s) / 40`（1 格 = 4 m、1 tick = 0.1 s）：水 2 m/s→1/20、油 1→1/40、酸 1.5→3/80、熔岩 0.5→1/80、烟 3→1/13、蒸汽 2.5→1/16、毒气 2→1/20、泥 0.2→1/200。任何“每 tick 扩散一格”的写法必须附换算依据；液体水平铺展半径上限 4 格（16 m）。
- tile 级火蔓延（`p = 0.08·fuel^1.5·wind_f·slope·(1−moist/255)·(1−grazed/512)`，顺风上限约 0.24/tick ≈ 9.6 m/s）作为概率门范本，用 `SPREAD_LUT[256]` 整数化；判定用 `derive_seed(seed, FIRE, cell_key, tick, SaltTag::SPREAD)`（`FIRE` 0x0010）。
- 全图级事件（全图着火/大洪水）不用元素层硬跑，优先走 04 章 `Burns`/`water` 的解析式/稀疏表与 21 章 `HAZARD`（0x0016）系统（`Flood` 不改 `Chunk.water` 基准）。

### 4) 反应表、相变与热传导

- 通用相变用四阈值 + 目标（`temp_cx10` 单位 0.1℃：Water 0/100℃、Ice 0℃、Lava 700℃、Steam 100℃、Oil 250℃、Wood 300℃）；反应表 `Reaction{a,b,result_a,result_b,prob_permille,temp_delta_cx10,consume_a,consume_b,needs_heat_cx10,tag}` 按 `a` 建索引，加载期 `validate()`：ID 合法、`prob_permille≤1000`、禁止无限自催化环、产物质量 ≤ 反应物（或显式 ExternalPool 记账）。禁止 `20-powder-toy` 式跨元素硬编码反应网。
- 热传导用“热容加权成对通量”`q = (diff·kb/(ka+kb))/4`、`a.temp -= q, b.temp += q`（守恒）；触发可用 `chance(ca, 250)` 概率门；**不采用 TPT 的 8 邻域等温化**（非守恒）。MVP 不做逐格热扩散（只用稀疏 `HeatSources`）；Phase 2 如需扩散只在活跃块做每 4 tick 一次的 4 邻双缓冲整数扩散（系数 ≤0.25）。
- 粗格空气/压力场（TPT 五段式：散度→压力→梯度→速度 + 远平流 + 涡量，常量 `TSTEPP=0.3, TSTEPV=0.4, VADV=0.3, VLOSS=0.999, PLOSS=0.9999, vorticity=0.1, adv=0.7, ambient=22℃`）列为 Phase 2 可选，MVP 不做；**分辨率由 R0 冻结为 `CELL=4`**（4×4 世界格 = 1 粗格；1024²→256²、512²→128²、2048²→512²；Air+Heat 双缓冲 1024² ≈3 MiB、2048² ≈12 MiB，`C-02/SYS-0013/0014`、`C-04/MEM-02/03`），周期 1 tick（活跃块）+ `variant=1` 4 tick（全图低频，`IdMod`）；背景风来自 `WIND`（0x008B）/`ClimateGrid`，粗格场只算局部扰动。

### 5) CPU 权威、GPU 视觉与预算（〔R0:C-04/STG-2B、BUD-ENV-B、ENV-02…06、DEG-02〕）

- **CPU 顺序 CA 为权威**（v1）；GPU 只做视觉层（烟/光/热浪/表面水波/流体），必须满足：权威状态在 CPU、GPU 表示可从 CPU 重建、规则/相位/元素定义与 CPU 共用同一份 RON/生成代码、任何影响玩法/存档的量不在 GPU、“关掉 GPU 仍正确存档/回放”。GPU BCA（`22-sands-of-rust`）仅可做纯视觉叠加；全 GPU 粒子（`24-alien`）不采用。
- 活跃块 + 固定工作量预算：活跃元素格 ≤64,000/tick、活跃粗格单元 ≤16,000/tick@1024²（512² 32k/8k；2048² 128k/32k；压力档 256k/64k；`C-04/ENV-02`），超限按块轮转、`elem_backlog` 可见（`C-04/ENV-03`、`DEG-02`）；预算游标入档；墙钟毫秒只作验收目标/降级触发/遥测（`R0-DEC-13`）。
- 2b 预算（并入 2 Environment，不再单列追加）：512² 0.25 ms（峰值）/ 1024² **常规 0.25 / 峰值 0.50 ms** / 2048² 1.50 ms / 压力档 2.5 ms（`C-04/STG-2B`、`C-04/BUD-ENV-B`，`[推算，待实测 GAP-P15]`）；2b 内部建议 `ELEM 0.40–0.50 ms`、`AIR+HEAT ≤0.10 ms`（`C-04/ENV-04`）。内存 1024² 最坏元素持久 4 MiB + 瞬态 0.125 MiB；存档写段 18 子区 **18C**（块级存在位图 + 稀疏持久块，只存非空块；`C-03/SAVE-18`），段 10 `chunks_state` 存 `elem_active`/`elem_backlog`/块模式（`C-03/SAVE-10`）；`AirField/HeatField` 不入档可重建；`world_hash` 含元素层持久部分（`kind/aux/temp_cx10`，不含瞬态 `moved`）。

## Alternatives considered

- **像素落沙/瓦片级气压作为主世界核心物理（Powder Toy/Sandspiel 式）** — 最强论据：`20-powder-toy` 单线程固定顺序即可跑通 195 元素、可撤销/回放/RNG 入快照；`21-sandspiel` 不到 1,800 行 Rust 即实现 19 元素 + GPU 流体，创作循环强。被否：1024²、1 格 = 4 m、10 tick/s、400 tick/年的上帝沙盒中，像素级运动在 4 m 瓦片上无意义；全图 CA 每 tick 1.79–7.74 ms 吃掉整步预算的 45–96%；并与热层 16 B 预算及 04 章水/火权威冲突。降维为“瓦片级稀疏元素覆盖层”；若市场需要落沙小游戏，作为独立子模式/独立 crate 切换，不污染主世界。
- **GPU 块 CA 或全 GPU 粒子做权威** — 最强论据：`22-sands-of-rust` 的 2×2 块四相位步进天然无写冲突、WebGL1 即可并行；`24-alien` 用 CUDA Graph + 指针数组把规模推到百万粒子/软体。被否：`22` 的 WebGL1 规则上限约 255、浮点相等匹配不可靠、无回读/无存档，CPU 参考实现已与 GPU 漂移（`field.rs:40-61` 两相位 vs GPU 四相位）；`24` 的随机来自主机 `rand()` 不可复现、每 tick 主机同步、状态难存档/难查询。故 GPU 仅视觉层。
- **瓦片级大气（SS14 式 `GasMixture`/LINDA）或房间级大气（Porcupine 式）** — 最强论据：SS14 有真实分压、气密、火焰热点与 YAML 反应原型；Porcupine 成本与房间数相关、适合基地/室内玩法。被否进主循环：SS14 是 9,000 行系统 + 15 TPS + 3 ms 墙钟预算的独立子玩法；Porcupine 有房间拆分分气错误、`DestroyGas` 用变化中 `TotalGas` 造气、对角下标错位与能量不守恒等实锤缺陷。主世界用“全局主风向 + 局部热源/压力源”，蒸汽/爆炸/毒气才考虑 Phase 2 粗格场。
- **把热传导做成等温化或每 tick 全图热扩散** — 最强论据：TPT 的 8 邻域按热容加权一次写回零额外内存、与元素表天然绑定。被否：不同热容一起设成同温会凭空增减内能（TPT 自认非严格守恒）；全图扩散成本高；改用成对通量守恒式 + 活跃块 4 邻双缓冲（Phase 2，每 4 tick）。
- **`ElemChunk` 用 4 B 负载（`{kind,life,aux,temp_idx}` 温度 LUT）+ `present` 位图（专题 03 早期方案）** — 最强论据：单字节 `temp_idx` 查 256 项 LUT 可覆盖 −50…1500℃，`present` 位图在非空率 <20% 时把扫描成本压到约 200 格/块，1024² 全活跃 4 MiB。被否：〔R0:C-01/W-02〕v0.3.1 冻结为 `kind u8 + aux u8 + temp_cx10 i16`（4 B/格持久，0.1℃ 线性精度、无 LUT 刻度损失）+ 128 B 瞬态 `moved`（0.125 B/格，不入档/不入每格预算），合计 4.125 B/格且无 `present`；`kind==0` 扫描 1024 格/块的固定成本可接受。按 R0 唯一权威执行，不再双轨。

## Consequences

- **收益**：主世界不做全图落沙与瓦片级气压，热层 16 B/格预算不被触碰；元素层成本只与“活跃元素块数 × 非空率”成正比，可由固定工作量预算与 `elem_backlog` 精确控制；`p=v/40` 让所有瓦片级扩散有统一物理量纲，避免 40 m/s 洪水/火线；反应/相变/元素表全部数据化且加载期可校验，方便 Mod 扩展；CPU 权威 + GPU 视觉让确定性、存档、回放不受 GPU 驱动差异影响。
- **代价与已知上限**：`temp_cx10` 为 `i16` 0.1℃（覆盖 −3276.8…3276.7℃，足够熔岩 1200℃ 与全部阈值），但不做潜热；无 `present` 位图，块内需扫描 `kind==0`（每块 1024 格，典型非空率 <20%）；元素层与 tile 层的桥接（水量合并阈值 32、熔岩成岩、酸溶解走 `WorldMap::edit`）是耦合热区，必须靠黄金测试守护；2b 预算 1024² 常规 0.25 / 峰值 0.50 ms 为 `[推算]`（`C-04/STG-2B`、GAP-P15），超 0.50 ms 或 >64k 活跃元素格触发 `C-04/DEG-02` 按块轮转欠账；生产级元素层的实测尚未进行（仅有原型简单 CA 的 1.79/7.74 ms/tick 与脏块 0.080–0.982 ms 参照，EV-P01…P04，`【原型实测·开发机】`，约 50% 背景负载）。
- **重访触发信号**：① 玩法要求“真正的沙盒物理玩具/可淹没建筑” → 评估独立落沙子模式（元素层仍不接管 `Flood`）；② `bench-elem` 实测 2b 峰值超 0.50 ms 或 `elem_backlog` 长稳 >0 → 降活跃上限/加 16×16 子块掩码/收紧 10 元素 MVP，并按 R0 §5.3 CONTRACT-CHANGE 调整预算；③ 联机锁步需要跨平台逐字节一致 → 元素层改 L3 定点；④ 元素表超 64 或反应表超 200 条 → 改为按 `(a,b)` 稀疏索引 + 数据表热重载评估；⑤ 桥接导致水/火双份或账本不一致 → 重新审查 `merge_threshold` 与 `bridge_flush` 唯一入口。

## Verification

- `cargo test -p wb_sim` / `wb_save` 覆盖 T-WG-18（活跃集打乱顺序/线程数 `world_hash` 与 `ElemChunk` 持久部分逐字节一致、`moved` 不入哈希）、T-WG-19（水+熔岩、酸+石、火+木反应守恒）、T-WG-20（火不穿角）、T-WG-22（热传导温差单调收敛、`i16` 不溢出）、T-WG-23（相变后本 tick 不再 update/move）、T-WG-24（酸溶解树只经 `WorldMap::edit`，`revision`/`dirty`/`EditLog` 一致）、T-WG-25（含元素/暖层/气候网格的存档往返 `world_hash` 相同，段 18C/10 恢复一致）。
- 黄金场景：`wb_headless` 的 `elem-fire`、`elem-water-lava`、`acid-wood`、`gas-spread` 四个脚本（种子 + 命令序列 + 期望 JSON）；同种子 2000 tick 两次状态哈希一致；单线程 vs 8 线程状态哈希一致。
- 数据 lint：`elements.ron`/`reactions.ron`/`gridphysics.ron` 的 `validate()`（ID 合法、目标存在、`prob_permille ≤ 1000`、无永动环、`speed_mps ≤ 40`、`dispersion ≤ 4`）；CI 静态检查禁止 `rand()/Math.random()/thread_rng()` 进入 `wb_world`/`wb_sim`。
- 性能：`wb_headless bench-elem`（1024² 活跃 64k + 粗格场 16k，P95 ≤0.50 ms（2b 峰值）、`elem_backlog == 0`）、`bench-elem-2048`（≤1.5 ms）、`bench-elem-mem`（10% 块分配增量 ≤0.5 MiB）；结果按 PERF_BUDGET.md §2.4 登记为 EV-P 新号段（当前对应 §5 GAP-P15，预留 EV-P29…P39 整机基线、EV-P40+ 复测）。
- 关联决策：热层注册表、生成/气候/水文/群系见同目录 [2026-12-17-vol-02-terrain-climate-water.md](2026-12-17-vol-02-terrain-climate-water.md)；完整参数表、元素表、桥接规则与遗留项见 `synthesis/volumes/02-world-grid-physics-climate.md` §7、§11。
