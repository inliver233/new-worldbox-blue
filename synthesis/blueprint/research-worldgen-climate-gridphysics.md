# 世界生成、气候生态与网格物理融合研究（03 / 04 / 19 章 R1 预备）

> **文档性质**：面向 R1 逐章融合的研究稿，不修改任何蓝图正文；供 `03-世界生成与地形.md`、`04-气候与生态.md` 与新增 `19-元素与网格物理(CA/气压/热/化学).md` 的改写者直接取用。
> **日期**：2026-12-17。**作者**：世界生成/地形/水文/气候/生态/网格物理蓝图研究子进程。
> **输入**：`synthesis/blueprint/SHARED_CONTEXT.md`、`00-baseline-review.md`、`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_PRESCAN.md`、草案 `02/03/04/09/12/13`（只读）、重点 `reports/*/SUMMARY.md`、`ESSENCE.md`、`DEEP_DIVE_*.md`（04-songs-of-foss、26-worldengine、25-fantasy-map-generator、02-gaia-maker、05-stella-dei、16-veloren、03-worlds、20-powder-toy、21-sandspiel、22-sands-of-rust、24-alien、01-ashfolk、23-thrive、w01-gleba-itch、37-procgen-links）。
> **证据等级**：【源码】= 调研报告回读到的源码/行号；【摘要】= 来自 `reports/<id>/SUMMARY.md` 或 `ESSENCE.md`；【前作】= 来自 `E:/worldbox` 的可核材料（经基线审查转述）；【推断】/【归纳】= 本研究判断；[待验证] = 需原型实测。
> **锚点格式**：`[依据: 项目 §节 | 路径:行号]`；草案锚点写 `[草案 03 §x Lnn]`。

---

## 0. 一页结论（执行摘要）

1. **每格 16 B 可以守住，但必须"换血"而不是"叠加"**：把 02/03/04/08 四份文档各自声明的字段合成一张**唯一注册表**——热层固定 16 B（`biome/elev/water/moist/temp/veg/tree/owner/flags/flow_dir/resource/state`），删掉 `rsv`，把 `grazed/recover/shadow` 迁入**暖层稀疏数组**或**派生缓存**，把 08 的 `settlement_owner/dist` 迁入**领土稀疏层/派生缓存**，删除 `river_flow` 稀疏表（`flow_dir` 低 5 位已经承载流量等级）。见 §1.1。
2. **确定性口径二选一，建议选 A 为基线、B 为可选升级**：A = 正式限定"逐字节一致 = 同构建、同平台、同线程数"，同时立**裁决白名单**（裁决只许整数/定点/查表；`f32` 不得进入裁决与 `world_hash`；生成期只许 `+ − × ÷ floor round sqrt`）；B = 全链路定点化，列为 M13 可选项。04 的 `powf(1.5)`、05 的 `cos/sin`、06 的 `f32` 需求按白名单替换（查表 / Q12 方向表 / `u16` 定点）。见 §1.2。
3. **水文与气候统一到 03 的 `flow_dir` + `rehydro` + 单一 `sweep`**：04 §3.2 的"切断下游每 400 tick 水位 −1"与 `flow 0–4` 等级删除，改为消费 `flow_dir` 低 5 位与派生 `RiverClass`（None/Creek/Trunk/Great，阈值 `T/3T/9T`）；风场统一由 `climate.ron` 的 `wind.dir` 驱动，生成期与运行期共用同一个 `sweep_line`；09 的 `flow_dir & 0x1F >= 12` 硬编码改为 `RiverClass` 判定。见 §1.3。
4. **另有 6 条基线未列的衍生冲突**：03 的 `lapse = 0.35 °C/m` 与 04 的 `6.5 °C/100 m` 差 5.4 倍；04 的 `recover = years_to_mature × 4` 最大 20 季度塞不进 4 bit；03 §4.9 与 04 §2.3 是两套雨影算法；03 的湿度公式与 04 的 `biome.base_moist` 双重计湿；生境 26 条规则实际是 16 陆地 + 10 水体/冰（不是 23 种，也不是"20+6"）；`FIRE`/`ICE` 在 `flags` 与 `state` 两处重复表达。见 §1.4。
5. **世界生成管线**建议做成**冻结槽位的 17 步步骤表**（每步独立子种子 + 独立单测 + 独立耗时记录）：宏观掩码 → 细节 → 热侵蚀 →（可选水力侵蚀）→ Priority-Flood → 流量累积 → 河床下切/河网/湖泊 → 海岸 → 温度 → 湿度（统一 sweep）→ 生境判定 → 过渡混合 → 资源 → 淡咸标记 → 写 SoA/统计/哈希 →（可选）站点预评分/道路。1024² 串行 ≤ 300 ms、8 线程 ≤ 100 ms 维持草案目标；每步预算见 §2.1。**不做**完整板块构造（PyPlatec 级），用"低分掩码 + 域扭曲 + 造山带 + 可选 Voronoi 地壳省"替代。见 §2。
6. **气候与生态**：温度 = 纬向基温 + 统一 `lapse_c_per_m`（默认 0.35，文档写明"压缩高程等效"）+ 海面缓和 + 季节表；风场 v1 用世界单一盛行风（默认西风），P1 可选 3 风带；雨影用**唯一的 `sweep_line`**（04 的水汽模型）并在生成期与编辑期复用；引入**粗格气候网格 `ClimateGrid`（128²/256²）+ 双线性 + 海拔递减**，服务 2048² 扩展、季节更新与 NPP 粗格场；群系仍用有序规则表（26 条：16 陆 + 10 水/冰），Köppen/Holdridge 只做**派生**（展示/生态用）；植被功能型不新增每格字节，由 `biome + veg + tree` 派生；演替用 `state` 高 4 位 `stage` + 暖层 `recover`（u8 季度）。见 §3。
7. **新增 19 章（网格物理）**：**双层权威**——tile 层（16 B 热层）管地形尺度的水/冰/火/植被/流，元素层（稀疏 `ElemChunk`）管瞬态局部物质（烟/蒸汽/熔岩/酸/落沙/灰/火花/法力）；元素落到 tile 上走显式桥接（水→加 `water`，火→置 `state.fire`，冰→置 `state.ice`）。v1 建议 **24 个元素**（目标 64，`u8` 上限 255），数据驱动（属性表 + 4 阈值相变 + 反应表）。更新顺序：场（粗格空气/热，双缓冲）→ 相变/反应 → 元素 `update` → 移动；伪随机一律 `hash(seed, Elem, cell, tick, salt)`；活跃集 + 每块上限。**CPU CA 权威、GPU 只做可选视觉层**（证据：20 的确定性与快照、21 的 `Math.random` 破确定性、22 的 WebGL1 ~255 规则上限与 CPU/GPU 漂移、24 的非可复现 RNG 与 GC 同步停顿）。见 §4。
8. **预算**：1024² 默认档在 13 §1.4 的 4 ms 单步里给网格物理 **0.5–0.6 ms**（512² 0.25 ms、2048² 1.5 ms），靠活跃集封顶（1024² ≤ 64k 元素格 + ≤ 16k 粗格场单元/tick）[推断，待实测]；2048² 热层 64 MiB + 粗格场约 3 MiB（双缓冲）+ 稀疏元素层典型 < 1 MiB。见 §4.10。
9. **验证**：新增字段注册表尺寸静态断言、生成 `content_hash` 金值、雨影/拆山回归、堵河成湖/修桥湖消、`flow_dir` 无环、粗格气候与全分辨率容差、CA 确定性（线程数无关）、元素反应守恒账本、空气场零源稳态、存档往返、以及 512²/1024²/2048² 生成与单步基准。回归种子：`3271`（1024² Watershed）、`135`（512² 生态）、`0/111/3271`（四 style）、新增 `4096/8191/12345`。见 §6。
10. **修改建议**共 35 条 `WG-01…WG-35`，按 03 章、04 章、19 章（新）、跨章（00/02/09/12/13）分组；开放问题 14 条列于 §8，建议由主进程写入 INBOX。见 §7、§8。

---

## 1. 冲突裁决建议（CONFLICT-01 / 02 / 03 及衍生项）

### 1.1 CONFLICT-01：每格字节预算 → 统一字段注册表

#### 1.1.1 现状与裁决总则

基线指出：02 §3.4 的 `Chunk` 已 13 B/格（含 `flags`），03 §2.1 再加 `flow_dir/resource/rsv` 到 16 B 并称"正好触顶"，04 §1.2 再加 `state/recover/grazed/shadow` 到 20 B 却也写"合计 16 B 正好触顶"，08 §10 再添 `dist` + `settlement_owner` 到 25 B（`[00-baseline-review C-01]`；草案 02 L119–139、03 L59–70、04 L35–49）。另外 03 §6 的 `Chunk` 结构（L456–463）与 04 的 4 个字段没有同步（C-07）。

**裁决建议**（三条硬规则）：

- **R-F01 唯一 owner**：`Chunk` 的每格字段只在 03 章（或 00 的字段注册表附录）定义一次；02 只引用；04/08/09/10 不得再向 `Chunk` 加字段。
- **R-F02 热层 16 B 封顶 + 三层扩展**：每格常驻且入裁决的"热层"固定 16 B；其余一律进**暖层**（按块可选分配的稀疏数组）、**冷层**（全局粗格/稀疏表）或**派生缓存**（不存档、可重算）。
- **R-F03 先登记后引用 + CI 静态断言**：`FieldDef` 注册表（§5.5）与 `const _: () = assert!(size_of::<CellFields>() == 16)` 进 CI；任何新增字段必须先改注册表并给出"挤掉谁/进哪层"。

#### 1.1.2 热层字段注册表（16 B/格，常驻、入裁决、入档、入 `world_hash`）

| 偏移 | 字段 | 类型 | 位宽 | 字节 | 语义 | 裁决 | 渲染 | 存档 | 哈希 | 来源/变更 |
|---:|---|---|---:|---:|---|---|---|---|---|---|
| 0 | `biome` | `u8` | 8 | 1 | `BiomeId`（0–25） | ✓ | ✓ | ✓ | ✓ | 02/03，不变 |
| 1–2 | `elev` | `i16` | 16 | 2 | 床面高程（分米，海平面 0） | ✓ | ✓（岸线/法线） | ✓ | ✓ | 02/03，不变 |
| 3 | `water` | `u8` | 8 | 1 | 基准水深（分米，0 为陆） | ✓ | ✓ | ✓ | ✓ | 02/03，不变 |
| 4 | `moist` | `u8` | 8 | 1 | 权威湿度 0–255 | ✓ | ✓（图层） | ✓ | ✓ | 02/03，语义见 §1.3 |
| 5 | `temp` | `i8` | 8 | 1 | **基准温度**（°C，不含季节/局部热源） | ✓ | ✓（图层） | ✓ | ✓ | 02/03/04，统一"基准"语义 |
| 6 | `veg` | `u8` | 8 | 1 | 植被量 0–255 | ✓ | ✓ | ✓ | ✓ | 02/03/04，不变 |
| 7 | `tree` | `u8` | 8 | 1 | 树高（米） | ✓ | ✓ | ✓ | ✓ | 02/03/04，不变 |
| 8–11 | `owner` | `u32` | 32 | 4 | 领土 `RealmId`（0 无主，实际控制） | ✓ | ✓（疆域图层） | ✓ | ✓ | 02/03/08，语义按 C-04 裁决 |
| 12 | `flags` | `u8` | 8 | 1 | 位标志，见 §1.1.6 | ✓ | ✓ | ✓ | ✓ | 02/03，位重定义 |
| 13 | `flow_dir` | `u8` | 8 | 1 | 高 3 位下游方向（0–7，8=无下游），低 5 位 `min(31, ilog2(flux))` | ✓ | ✓（调试图层） | ✓ | ✓ | 03 新增，不变 |
| 14 | `resource` | `u8` | 8 | 1 | 高 4 位矿种，低 4 位丰度 | ✓ | — | ✓ | ✓ | 03 新增，不变 |
| 15 | `state` | `u8` | 8 | 1 | 火 2 bit + 冰 2 bit + 演替阶段 4 bit，见 §1.1.6 | ✓ | ✓ | ✓ | ✓ | **替换 04 的 `state` 并吸收 `rsv`** |
| | **合计** | | **128** | **16** | | | | | | |

**为什么 `state` 能替换 `rsv`**：03 的 `rsv` 本来就是"预留，必须为 0"（草案 03 L67）；把它转正为 `state`，04 的 `state`（火/冰）并入，恰好仍为 16 B。`flags` 里原有的 `ICE`（bit 2）与 `FIRE`（bit 4）改为由 `state` 单一写入，见 §1.4 的 D-06。

#### 1.1.3 暖层（按块可选、稀疏、可存档）

| 层 | 类型 | B/格（分配后） | 语义 | 分配条件 | 存档 | 归属 |
|---|---|---:|---|---|---|---|
| `grazed` | `u8` | 1 | 采食压力 0–255，每 10 tick 衰减 1 | 块内任一格 > 0 | ✓ 稀疏/RLE | 04 |
| `recover` | `u8` | 1 | 恢复剩余季度 0–255（最大 5 年=20，见 §1.4） | 块内任一格 > 0 | ✓ 稀疏/RLE | 04 |
| `elem` | `ElemChunk` | 4 | 元素层：`kind u8 + aux u8 + temp i16`（§4） | 块内任一非空元素 | ✓ 稀疏 | 19 |
| `territory` | `u32 + u8` | 5 | `settlement_owner`（SettlementId）+ `dist`（传播距离缓存） | 有聚落的块 | 仅 `settlement_owner`；`dist` 重算 | 08 |

- 暖层用 `ChunkWarm { grazed: Option<Box<[u8; 1024]>>, recover: Option<Box<[u8; 1024]>>, elem: Option<Box<ElemChunk>>, territory: Option<Box<TerritoryChunk>> }` 表示；每个 `Option` 在 `Chunk` 里只占 8 B 指针（每块摊 0.008 B/格）。
- **`shadow` 不存**：它是雨影派生量，放进 `Vec<i8>`（1 B/格，不存档，读档时由全图 `sweep` 一次重建，1024² 约 2–4 ms [推断]）。04 编辑时要用 `new − old` 差值，只需在 `flush` 时对受影响线保留旧值即可（§3.2）。
- **`heat` 不存每格**：局部热源放稀疏 `HeatSources: BTreeMap<Cell, i16>`（熔岩/火/神力），与 04 的 `Burns` 同构；火焰自身温度在 `ElemChunk.temp`。
- **`river_flow` 稀疏表删除**：`flow_dir` 低 5 位已是流量等级，04 L46 的 `WorldMap.river_flow` 不再需要（基线 C-01 也建议如此）。

#### 1.1.4 冷层 / 派生缓存（不占每格热预算）

| 名称 | 形态 | 大小 | 是否存档 | 说明 |
|---|---|---|---|---|
| `ClimateGrid` | `C×C` 粗格，`C = clamp(size/4, 128, 256)` | 256² × 9 B ≈ 590 KiB | 否（由世界参数重建） | 海平面温度/降水/湿度/风向/风速/季节振幅/NPP，见 §3.4 |
| `AirField` / `HeatField` | 粗格 `CELL=4`（512²→128²、1024²→256²、2048²→512²） | 1024²：256²×12 B×2 ≈ 1.5 MiB | 否（可由元素层重建） | 见 §4.5、§4.6 |
| `shadow` | `Vec<i8>`，n 格 | 1024² = 1 MiB | 否 | 雨影派生 |
| `corner_elev` / `corner_mix` | 渲染派生查询，不落数组 | 0 | 否 | 03 §4.11 已如此 |
| `NPP` | `u16` 每粗格或每 4×4 格 | 256² × 2 B = 128 KiB | 可重算 | 生态承载力用，见 §3.7 |
| `territory.dist` | `u8` 每格，仅领土块 | 稀疏 | 否 | 08 的传播距离缓存 |

#### 1.1.5 内存核算（热层 + 最坏暖层 + 冷层）

| 尺寸 | 格数 n | 热层 | 块元数据（156 B/块） | 暖层最坏（grazed+recover=2 B/格） | 元素层最坏（4 B/格） | 粗格场（Air+Heat 双缓冲，CELL=4） | 典型稳态合计 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 512² | 262,144 | 4 MiB | 39 KiB | 0.5 MiB | 1 MiB | 128²×12×2×2 ≈ 0.75 MiB | ≈ 5–6 MiB |
| 1024² | 1,048,576 | 16 MiB | 156 KiB | 2 MiB | 4 MiB | 256²×12×2×2 ≈ 3 MiB | ≈ 18–22 MiB |
| 2048² | 4,194,304 | 64 MiB | 625 KiB | 8 MiB | 16 MiB | 512²×12×2×2 ≈ 12 MiB | ≈ 72–90 MiB |

> 说明：粗格场 `CELL=4` 时 2048² 为 512²=262k 格，按 12 B/格（`vx i16, vy i16, p i16, T i16, hum u8, smoke u8`）双缓冲 ×2 场计约 12 MiB；若实测吃紧，可按 §4.5 改为 `CELL=8`（2048²→256²）或半精度/`i8` 打包 [推断]。元素层最坏值假设全图都铺满元素（实际不会），典型 < 5%。

#### 1.1.6 `flags` 与 `state` 位布局（裁决）

`flags: u8`：

| 位 | 名 | 含义 | 写入者 |
|---:|---|---|---|
| 0 | `FRESH` | 内陆淡水（河/溪/湖/塘/瀑布） | 生成/编辑/rehydro |
| 1 | `BRACKISH` | 河口半咸 | 生成/rehydro |
| 2 | `SNOW` | 冬季积雪（运行期，原 `ICE` 迁出） | climate |
| 3 | `BRIDGE` | 桥（Ground 层可站） | 建造 |
| 4 | `SPARE4` | 预留（建议给"码头/栈桥"或"农田"） | — |
| 5 | `ROAD` | 道路 | 建造 |
| 6 | `LAKE_OUTLET` | 湖溢流点 | 生成/rehydro |
| 7 | `SPARE7` | 预留（建议给"盐碱/污染"标记） | — |

`state: u8`：

| 位 | 名 | 值 | 含义 |
|---:|---|---|---|
| 1:0 | `fire` | 0 无 / 1 燃烧 / 2 焦土 / 3 保留 | 燃烧中格同步存在 `Burns` 条目；焦土 = 熄后未恢复 |
| 3:2 | `ice` | 0 无 / 1 薄冰 / 2 厚冰 / 3 保留 | 唯一冰厚来源；`flags.SNOW` 是雪盖，不是冰 |
| 7:4 | `stage` | 0 稳定；1–7 退化链深度；8–15 恢复阶段 | 生境演替状态机（§3.6） |

访问器：`is_frozen()`、`ice_thickness()`、`fire_state()`、`succ_stage()`；09/10/05 不再读 `flags.ICE/FIRE`。**单一写入者**：`climate` 写冰/雪，`fire` 写 `state.fire` 与 `Burns`，`ecology` 写 `state.stage` 与 `recover`。

#### 1.1.7 扩展方案与"降级顺序"

若未来必须再加热层字段，按以下顺序降级（先做不破坏语义的）：

1. **删派生**：确认该字段能否由 `elev/water/biome/seed` 现算（如 `shadow`、`dist`）。
2. **入暖层稀疏**：只在一小部分格非零的（`tree` 只在有树格非零；`resource` 只在有矿/渔格非零）——把 `tree` 或 `resource` 降为暖层可腾出 1 B。
3. **拆冷热**：把"慢变且整块一致"的量（季节、气候）放粗格，不进每格。
4. **最后才扩热层到 20 B**：必须由 00 注册表 + 基准报告（内存与单步耗时）共同批准；草案 03 L70 的"超出即在笔记说明"升级为"超出即走注册表评审"。

**被否方案**：(a) 保持 03 的 16 B 不动、04/08 字段各自另开旁路数组——被否，因 04 的 `state/recover/grazed/shadow` 都是逐格热数据，旁路数组同样占内存且破坏"Chunk 是唯一地形真相"；(b) 把 `owner` 缩成 `u16` 省 2 B——被否，`RealmId` 是 `u32` 且历史王朝可能超过 65,535 个（[推断]，按 400 tick/年、长跑百年计），且对齐差；(c) 把 `temp` 与 `moist` 压成 12 bit 各——被否，收益 0.5 B 不足抵消解码成本与调试难度。

### 1.2 CONFLICT-02：确定性 vs 浮点

#### 1.2.1 两案对照

| 维度 | 案 A（基线，推荐） | 案 B（全定点） |
|---|---|---|
| 承诺 | 同构建 + 同平台 + 同线程数 → `world_hash` 逐字节一致；跨平台只保证"逻辑一致"（同种子生成结果在容差内） | 任意平台/编译器/线程数 → 逐字节一致 |
| 裁决代码 | 只许整数/定点/查表；`f32` 不得进裁决、不得进 `world_hash` | 同左，且全链路无浮点 |
| 生成期 | 允许 `f64`，只许 `+ − × ÷ floor round sqrt`（IEEE 754 精确/正确舍入） | 定点/整数噪声 |
| 显示/插值 | 自由 `f32` | 自由 `f32`（不进裁决） |
| 代价 | 跨平台不同构建的存档/回放不可逐字节对拍（需同构建） | 开发成本高：噪声、三角、指数全要查表；美术/物理调参困难 |
| 证据 | 02 §5/12 D1 已写"逐字节一致"；草案 03 §3.1 已限制生成期超越函数；`sqrt` 在 IEEE 754 中正确舍入 | 04 §4.3 `powf(1.5)`（L220）、05 §5.5 `cos/sin/normalized`、06 `f32` 需求（基线 C-02） |

**裁决建议**：**A 为基线**，把 02 §5、12 D1 的措辞改为"同构建同平台同线程数逐字节一致；跨平台逻辑一致（生成 `content_hash` 除外，见下）"；**B 列为 M13 可选项**（当需要跨平台联机/云存档逐字节校验时再评估）。同时建立**裁决白名单**（下表）与**浮点替换表**。

**生成期跨平台为何仍可承诺**：03 §3.1 的 `lattice/noise/fbm` 只用 `+ − × ÷ floor` 与 `f64` 乘法，`sqrt` 在 IEEE 754 下要求正确舍入，因此 `content_hash` 可跨平台一致（Windows MSVC 与 Linux glibc 的 `f64` 基本运算一致）【推断，需 CI 在 Linux + Windows 双跑验证】。但 `pow/exp/log/sin/cos` 不在生成期允许列表内。

#### 1.2.2 裁决白名单（必须写进 02 §5 / 12 §2）

1. 裁决阶段（阶段 2–8 的 `adjudicate/commit/cycles`）只允许：`u8/u16/u32/u64/i16/i32`、Q12/Q16 定点、`u32` 千分比概率（`chance(n, 1000)`）、查表（LUT，`&'static [u16]` 或 RON 表）。
2. `wb_core::rng` 只提供整数接口（草案 12 L111 已有）；禁止 `f32/f64` 进 `stream()` 结果的门限。
3. `world_hash` 只吃：热层字段、暖层稀疏数组、实体表的稳定 ID 与**定点化**字段；不吃槽位、容器顺序、派生缓存（草案 12 L443 已有）；`f32` 坐标/需求必须先量化（如 Q16.16 或 1/256 格）再入哈希。
4. 唯一浮点白名单（生成期）：`+ − × ÷ floor round sqrt`；禁止 `sin cos tan pow exp log`。显示/渲染/音频不受限。

#### 1.2.3 浮点替换表（逐项）

| 位置 | 现状 | 替换 | 说明 |
|---|---|---|---|
| 04 §4.3 火蔓延 L220 | `0.08 * (f/255).powf(1.5) * wind_f * ...`，`p: f32` 与 `rng::u01` 比较 | 预计算 `SPREAD_LUT[256]: u16`（`round(1000 * 0.08 * (f/255)^1.5)`，上限 80），`wind_f` 用整数权重 `[3,1,0.3→3/10]` 即 `×30/×10/×3` 再除 10；最终 `chance_permille(p_permille)` | 表进 `climate.ron` 或 `fire.ron`；`moist/grazed` 项用 `(255 − moist)` 线性整数 |
| 05 §5.5 转向 | `cos/sin/normalized` | `DIR8` 8 方向 `(i8,i8)` 表 + Q12 权重；转向 = 方向插值查表 | 与 09 的 `DIR8` 同表 |
| 06 `Roster` 需求/健康/坐标 | `f32` | `hunger/energy/health: u16`（0–1000 或 0–100）；坐标 `cell: u32 + sub: u8` | 基线 C-10 已建议统一 0–100 `u16` |
| 04 §7.2 承载量 L381–389 | `f32` 五因子乘积 + `ceil` | `Q8`/`u16`（0–1024）整数乘积 + 查表 `range_fit` | 见 §3.7 |
| 04 §3.1 水深 L146 | `(base as f32 * flow).round()` | `(base as u16 * flow_permille + 500) / 1000` | 季节系数用千分比 `1200/800/1000/600` |
| 03 §4.8 温度 | `f64`（生成期，允许） | 保持；但 `temperature()` 的 `round` 用 `f64::round`（确定性） | 生成期白名单内 |
| 12 `world_hash` | 示例未列 fauna/items | 补全清单；`f32` 一律量化 | 见 §5.5 |

### 1.3 CONFLICT-03：水文/风场/雨影双语义

#### 1.3.1 流量等级统一

**裁决**：以 03 的 `flow_dir`（高 3 位方向、低 5 位 `min(31, ilog2(flux))`）为唯一存储；新增派生函数 `RiverClass`（不落盘）：

```rust
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiverClass { None = 0, Creek = 1, Trunk = 2, Great = 3, Mega = 4 }

pub fn river_class(flux_est: u32, t: u32) -> RiverClass {
    if flux_est < t { RiverClass::None }
    else if flux_est < 3 * t { RiverClass::Creek }     // 03: 深 3 dm、宽 1
    else if flux_est < 9 * t { RiverClass::Trunk }     // 03: 深 8 dm、宽 2
    else if flux_est < 27 * t { RiverClass::Great }    // 03: 深 15 dm、宽 3
    else { RiverClass::Mega }
}
pub fn flux_est(flow_dir: u8) -> u32 { 1u32 << (flow_dir & 0x1F) }   // 仅用于分级；精确 flux 只在生成/重算期存在
```

- 03 §4.6 的 `T = (land / 300).clamp(64, 4096)` 写入 `WorldMap.gen_t`；`flow_level` 仍是 `ilog2(flux)`，`RiverClass` 由 `1 << level` 与 `gen_t` 比较得到（对 1024²、land≈55 万，T≈1833，`ilog2(T)=10`，`3T→12`、`9T→14`、`27T→15`）。
- **04 §3.2 改写**：删除"切断河道不按旧排水路径恢复、下游每 400 tick 水位减 1"；改为"编辑触发 `rehydro`（§2.5）；未触发 `rehydro` 的纯视觉改动不改流量；运行时只读 `RiverClass` 做游泳/航行速度修正（`None 0 / Creek −1 / Trunk −2 / Great −3` 或百分比）与结冰阈值修正（`flow_level ≥ 1` 时 `river_freeze_c = −4`）"。
- **09 L183/L210 改写**：`v.flow_dir & 0x1F >= 12` 改为 `river_class(flux_est(v.flow_dir), map.gen_t) >= RiverClass::Trunk`（或新增 `fn is_inland_river(cell) -> bool`）；同时保留"内河（FRESH 且 ≥ Trunk）不可帆船"的原意。
- 04 的 `flow: 0–4` 枚举语义映射：0 无河 = None；1 溪 = Creek；2 支流/主干 = Trunk；3 大河 = Great；4 = Mega（新增，用于 09 航行/04 冰封/08 水运的扩展）。

#### 1.3.2 风场统一

- `climate.ron` 的 `wind.dir`（默认 `West`）是唯一来源；写入 `WorldMap` 的存档头（`WorldHeader.wind_dir: u8`）与 `GenParams`。生成期 §4.9 的雨影扫描与运行期 04 §2.3 的 `sweep_line` 都读它。
- 04 §2.4 的"由 `hash(world_seed, \"wind\")` 四选一"改为：**默认由 `worldgen.ron`/`climate.ron` 指定为西风**；若做"随机风向"风格，则从 `GenParams.wind_dir`（0–7，8 向）读取并**记录在存档头**，禁止运行时再 `hash` 现算。
- 每 64×64 块的 ±30° 摆动（04 §2.4）保留，但只影响火蔓延/气味偏置，不改变雨影扫描方向（否则雨影不再是"一条线"）。
- **P1 可选 3 风带**：按 y 分 3 带（0–30° 东风、30–60° 西风、60–90° 东风），参考 FMG 的 6 个 30° 风带角（`precipitation-generator.ts:126-146`）与 SoE 的 `sigmoid(±6lat/90)^6` 双向融合（`calculate-continentality.lua:4-118`）；实现为 `wind_belts.ron` + `sweep_line` 按行选方向。v1 不做，写入开放问题。

#### 1.3.3 雨影算法统一（单一实现）

03 §4.9 的"亏缺累加 `rise*12/10 − 8`、`shadow = deficit/2`"与 04 §2.3 的"水汽 `vapor/refill/rain_k/lee_dry/recover` + 收敛"是同一物理量的两套算法。**裁决**：以 04 §2.3 的 `sweep_line` 为唯一实现，放在 `wb_world::climate::sweep`：

- **生成期**：对每行（西风时 y 行）调用一次 `sweep_line`，输出 `shadow[y][x]`（`i8`，−128..127）；然后对 `shadow` 做 3 行 (1,2,1)/4 平滑（03 §4.9 的做法，仅生成期）；`moist = clamp(moist_base + coast_bonus + river_bonus − shadow_s, 0, 255)`。
- **编辑期**：只对 `dirty_lines`（`BTreeSet<u32>`）从 `max(0, x0−1)` 扫到收敛（`CONVERGE_RUNS = 8`）；`moist += new_shadow − old_shadow`（差值叠加，04 §2.3 已验证"拆山后沙地回草原"）；运行时不做 3 行平滑（04 §2.3 的预留说明保留）。
- 03 §4.9 的 `n_m` 噪声并入 `moist_base`（`110 + 90*n_m`），不再单独有"雨影"算法。

#### 1.3.4 湿度公式统一

04 §2.2 写 `moist = clamp(biome.base_moist + shadow + rain_offset − dry_offset)`，而 03 §4.9 写 `moist = clamp(110 + 90*n_m + 60*coast + 50*river − shadow_s)`——`biome.base_moist` 与生成公式双重计湿，且 `shadow` 符号相反（04 把 `shadow` 当加项、03 当减项）。**裁决**：

- `moist` 是权威值（0–255），语义 = "当前土壤/空气可用湿度"。
- 生成：`moist = clamp(moist_base + coast_bonus + river_bonus − shadow_s, 0, 255)`，其中 `moist_base = 110 + 90*n_m`（可放 `worldgen.ron`）。
- 运行时：`rain_offset`/`dry_offset` 由天气/火直接加减到 `moist`（不另存）；`biome.base_moist` 删除或只作生态查询参考（不参与 `moist` 计算）。
- 编辑：`moist += (new_shadow − old_shadow)`（仅受影响行）。

### 1.4 新发现的衍生冲突（基线未列，需在 R1 一并裁决）

| 编号 | 冲突 | 证据 | 裁决建议 |
|---|---|---|---|
| D-01 | 温度直减率：03 `lapse = 0.35 °C/m`（L324，注释"游戏夸张值，真实 0.0065"）；04 "每 100 m 降 6.5 °C"（L56，即 0.065 °C/m） | 草案 03 L323–330、04 L56 | 统一为 `worldgen.ron: lapse_c_per_m = 0.35`（单源），文档写明"地图高程压缩（最高约 145 m）等效于真实约 7.8 km 山峰的垂直气候"；04 L56 改为引用该参数，删"6.5 °C/100 m"；验收"雪线在最高峰 60–80%"按 0.35 校准 |
| D-02 | `recover` 溢出：04 `recover = years_to_mature × 4`，`years_to_mature` 最大 5（沙漠）→ 20 季度，但若压进 4 bit（0–15）装不下 | 草案 04 L44、L248、L181–191 | 热层 `state[7:4]` 只放 `stage`（4 bit 阶段码）；`recover` 进暖层 `u8`（0–255 季度），见 §1.1.3 |
| D-03 | 03 §4.9 与 04 §2.3 两套雨影算法并存 | 草案 03 L337–351、04 L81–102 | 统一为 04 的 `sweep_line`（§1.3.3） |
| D-04 | 湿度双重计湿 + `shadow` 符号相反 | 草案 03 L350、04 L69 | 统一为 `moist_base + bonuses − shadow`（§1.3.4） |
| D-05 | 生境计数：宣称"23 种"（03 L13、L592）vs 规则表 26 条（L359–386）；基线 C-21 建议"20 陆 + 6 水" | 草案 03 L359–386 | 以表为准：**26 条规则 = 16 条陆地 + 10 条水体/冰**（其中 `estuary` 归入浅海、保留 `BRACKISH`）；01 W2 的 18 项与之做映射表；`GenStats.biome_cells` 按 26 个 id 统计 |
| D-06 | `FIRE`/`ICE` 在 `flags`（03 bit2/bit4）与 `state`（04）两处表达 | 草案 03 L92–94、04 L41 | `state` 为唯一来源；`flags` bit2 改 `SNOW`、bit4 预留；09/10/05 改读访问器 |
| D-07 | 09 用 `flow_dir & 0x1F >= 12` 硬编码判"内河"，与 `T` 随陆地面积变化不一致 | 草案 09 L183、L210 | 改 `RiverClass`（§1.3.1） |
| D-08 | 03 §4.8 的 `sea_dist <= 8` 海面缓和与 04 §2.1 的"水格 `t×0.6 + sea_c×0.4`"是两套海洋保温 | 草案 03 L328、04 L56 | 统一为 `temperature()` 一个函数：陆地用 `lapse`，水格用 `water_moderation`；`sea_dist` 仅影响陆地近海缓冲（默认 8 格，可配） |
