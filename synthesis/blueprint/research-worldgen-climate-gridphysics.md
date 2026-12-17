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
4. **另有 8 条基线未列的衍生冲突**：03 的 `lapse = 0.35 °C/m` 与 04 的 `6.5 °C/100 m` 差 5.4 倍；04 的 `recover = years_to_mature × 4` 最大 20 季度塞不进 4 bit；03 §4.9 与 04 §2.3 是两套雨影算法；03 的湿度公式与 04 的 `biome.base_moist` 双重计湿；生境 26 条规则实际是 16 陆地 + 10 水体/冰（不是 23 种，也不是"20+6"）；`FIRE`/`ICE` 在 `flags` 与 `state` 两处重复表达；09 用 `flow_dir & 0x1F >= 12` 硬编码判内河；03/04 各有一套海洋保温（`sea_dist` 混合 vs 水格 `t×0.6+sea×0.4`）。见 §1.4。
5. **世界生成管线**建议做成**冻结槽位的 17 步步骤表**（每步独立子种子 + 独立单测 + 独立耗时记录）：宏观掩码 → 细节 → 热侵蚀 →（可选水力侵蚀）→ Priority-Flood → 流量累积 → 河床下切/河网/湖泊 → 海岸 → 温度 → 湿度（统一 sweep）→ 生境判定 → 过渡混合 → 资源 → 淡咸标记 → 写 SoA/统计/哈希 →（可选）站点预评分/道路。1024² 串行 ≤ 300 ms、8 线程 ≤ 100 ms 维持草案目标；每步预算见 §2.1。**不做**完整板块构造（PyPlatec 级），用"低分掩码 + 域扭曲 + 造山带 + 可选 Voronoi 地壳省"替代。见 §2。
6. **气候与生态**：温度 = 纬向基温 + 统一 `lapse_c_per_m`（默认 0.35，文档写明"压缩高程等效"）+ 海面缓和 + 季节表；风场 v1 用世界单一盛行风（默认西风），P1 可选 3 风带；雨影用**唯一的 `sweep_line`**（04 的水汽模型）并在生成期与编辑期复用；引入**粗格气候网格 `ClimateGrid`（128²/256²）+ 双线性 + 海拔递减**，服务 2048² 扩展、季节更新与 NPP 粗格场；群系仍用有序规则表（26 条：16 陆 + 10 水/冰），Köppen/Holdridge 只做**派生**（展示/生态用）；植被功能型不新增每格字节，由 `biome + veg + tree` 派生；演替用 `state` 高 4 位 `stage` + 暖层 `recover`（u8 季度）。见 §3。
7. **新增 19 章（网格物理）**：**双层权威**——tile 层（16 B 热层）管地形尺度的水/冰/火/植被/流，元素层（稀疏 `ElemChunk`）管瞬态局部物质（烟/蒸汽/熔岩/酸/落沙/灰/火花/法力）；元素落到 tile 上走显式桥接（水→加 `water`，火→置 `state.fire`，冰→置 `state.ice`）。v1 建议 **24 个元素**（目标 64，`u8` 上限 255），数据驱动（属性表 + 4 阈值相变 + 反应表）。更新顺序：场（粗格空气/热，双缓冲）→ 相变/反应 → 元素 `update` → 移动；伪随机一律 `hash(seed, Elem, cell, tick, salt)`；活跃集 + 每块上限。**CPU CA 权威、GPU 只做可选视觉层**（证据：20 的确定性与快照、21 的 `Math.random` 破确定性、22 的 WebGL1 ~255 规则上限与 CPU/GPU 漂移、24 的非可复现 RNG 与 GC 同步停顿）。见 §4。
8. **预算**：1024² 默认档在 13 §1.4 的 4 ms 单步里给网格物理 **0.5–0.6 ms**（512² 0.25 ms、2048² 1.5 ms），靠活跃集封顶（1024² ≤ 64k 元素格 + ≤ 16k 粗格场单元/tick）[推断，待实测]；2048² 热层 64 MiB + 粗格场约 3 MiB（双缓冲）+ 稀疏元素层典型 < 1 MiB。见 §4.10。
9. **验证**：新增字段注册表尺寸静态断言、生成 `content_hash` 金值、雨影/拆山回归、堵河成湖/修桥湖消、`flow_dir` 无环、粗格气候与全分辨率容差、CA 确定性（线程数无关）、元素反应守恒账本、空气场零源稳态、存档往返、以及 512²/1024²/2048² 生成与单步基准。回归种子：`3271`（1024² Watershed）、`135`（512² 生态）、`0/111/3271`（四 style）、新增 `4096/8191/12345`。见 §6。
10. **修改建议**共 54 条（03 章 `WG-01…WG-16`、04 章 `WG-17…WG-34`、19 章 `WG-35a…WG-35j`、跨章 `WG-36…WG-45`），开放问题 14 条列于 §8，建议由主进程写入 INBOX。见 §7、§8。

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

---

## 2. 世界生成管线（03 章重写方案）

### 2.1 管线步骤表（17 步，每步独立子种子、可单测、可单独重跑）

设计原则取自四家共识：**步骤表/固定顺序 + 每阶段冻结子种子 + 每步计时与热图**（C05/C06；`[依据: 26-worldengine §精华1 | worldengine/generation.py:208-270]`、`[依据: 25-fantasy-map-generator §精华2 | src/model/generation-pipeline.ts:38-85]`、`[依据: 04-songs-of-foss §2.2 | sote/libsote/world-generator.lua:171-225]`）。`StageId` 用固定枚举槽位（0–31），新增阶段只能取新槽，避免旧世界随机流漂移。

| # | 步骤 | 输入 | 输出（写入） | 复杂度（n=size², L=size/8） | 1024² 串行预算 [推断] | 可并行 | 子种子槽 |
|---:|---|---|---|---|---:|---|---|
| 0 | `validate` + 派生 `StageSeeds` | `GenParams` | `GenCtx`（种子/参数/阈值） | O(1) | <0.1 ms | 否 | — |
| 1 | 宏观掩码（低分 fBm + 域扭曲 + 穹丘 + 造山带） | `style_mounds/style_belts`、`land_target` | `elev_lo: Vec<i16>`（L×L） | O(L²·9 oct) | 1 ms | 行并行 | `MASK` |
| 2 | 抬升 + 细节（抖动双线性 + 高频 + 坡向细节） | `elev_lo` | `rock: Vec<i16>`（n） | O(n·5 oct) | 25 ms | 行并行 | `DETAIL` |
| 3 | 热侵蚀（6–12 次，休止角 24–28 dm） | `rock` | `rock`（原地） | O(n·iters) | 30 ms | 仅按块（可选） | `EROSION` |
| 4 | （可选）水力侵蚀：液滴 20k×30 步 或 stream-power | `rock` | `rock`（原地） | O(drops·steps) / O(n·steps) | 0（M1 关）/ 40 ms（M6 开） | 分块 | `HYDRO_EROSION` |
| 5 | Priority-Flood 填洼 | `rock` | `out: Vec<u32>`、`spill: Vec<i16>`、`order: Vec<u32>` | O(n log n) 或 O(n+65536) | 45 ms / 20 ms（桶队列） | 否（串行） | `FLOOD` |
| 6 | 流量累积（逆拓扑序 + 基础降水） | `order/out` | `flux: Vec<u32>` | O(n) | 5 ms | 否 | `FLUX` |
| 7 | 河床下切 + 河网 + 湖泊/塘 + 瀑布 | `flux/spill/rock/order`、`gen_t` | `elev/water/flow_dir/tag` | O(n) + 连通块 | 12 ms | 行并行（提取）/串行（展宽） | `RIVERS` |
| 8 | 海岸/浅海/深海/礁/沙滩候选 | `spill/water/temp`（温度后置） | `tag`（bit3/bit4） | O(n) | 3 ms | 行并行 | `COAST` |
| 9 | 温度（纬向 + 海拔 + 海面 + 噪声） | `rock/water`、`worldgen.ron` | `temp: i8`、`ClimateGrid.temp_sea` | O(n) + O(C²) | 4 ms | 行并行 | `CLIMATE` |
| 10 | 湿度（距离场 + 统一 `sweep_line` 雨影 + 合成） | `water/rock/flags`、`wind` | `shadow: i8`、`moist: u8` | O(n) | 8 ms | 行并行（距离场）/按行（sweep） | `MOIST` |
| 11 | 生境判定（有序规则表，早退） | `temp/moist/elev/water/tag` | `biome: u8` | O(n·R) 最坏，平均 O(n) | 6 ms | 行并行 | `BIOME` |
| 12 | 过渡混合（温湿抖动 + 边缘借用） | `biome/temp/moist` | `biome`（原地） | O(n) | 6 ms | 行并行 | `TRANSITION` |
| 13 | 资源（树/矿脉/渔场/草籽） | `biome/rock/flux/moist` | `tree/resource/veg` | O(n) | 5 ms | 行并行 | `RESOURCE` |
| 14 | 淡咸标记（FRESH/BRACKISH/LAKE_OUTLET） | `water/flow_dir/out` | `flags` | O(n) | 2 ms | 行并行 | `FRESH` |
| 15 | 写入 Chunk SoA + 统计 + `content_hash` | 全部 | `WorldMap`、`GenStats` | O(n) | 8 ms | 按块 | — |
| 16 | （可选）站点预评分 / 道路骨架 | `biome/water/flux` | `SiteCandidate`（不入地形） | O(n) + O(E log V) | 0（默认关）/ 20 ms | 是 | `SITES/ROADS` |
| | **合计（M1：无步骤 4/16）** | | | | **≈ 160 ms + 余量 → ≤300 ms** | | |

> 1024² 目标维持 03 §5：串行 ≤ 300 ms、8 线程 ≤ 100 ms；512² ≤ 60/25 ms；2048² ≤ 1200/450 ms。上表预算之和约 160 ms，留 ~140 ms 给缓存未命中、分配与调试统计；**这些数字是初始预算，M1 实测后以 `GenStats.ms_by_step` 修订并写笔记** [推断，待实测]。2048² 按 n log n 约 4.4–4.8× 1024²（n=4×，log 项略增），与 1200 ms 目标一致。

### 2.2 512² / 1024² / 2048² 预算与内存

| 尺寸 | n | 热层 | 生成期临时峰值（03 §2.2 的 20 B/格） | 粗格气候 `C` | 生成预算（串行 / 8 线程） |
|---|---:|---:|---:|---:|---|
| 512² | 262,144 | 4 MiB | ≈ 5 MiB | 128²（16,384 格，1/16） | ≤ 60 / ≤ 25 ms |
| 1024² | 1,048,576 | 16 MiB | ≈ 20 MiB | 256²（65,536 格，1/16） | ≤ 300 / ≤ 100 ms |
| 2048² | 4,194,304 | 64 MiB | ≈ 80 MiB | 256²（1/64） | ≤ 1200 / ≤ 450 ms |

- 临时数组沿用 03 §2.2：`rock/spill i16×2`、`out/order u32×2`、`flux u32`、`dist_coast/dist_river u8×2`、`shadow i8`、`tag u8` = 20 B/格；`order` 在步骤 6 后释放、`flux` 在步骤 7 后释放。
- **粗格气候** `C = clamp(size/4, 128, 256)`：512→128、1024→256、2048→256（即 2048² 每粗格覆盖 8×8 世界格）。`ClimateGrid` 只存海平面温度、降水、湿度、风向、风速、季节振幅、NPP（§3.4），共约 590 KiB（256²）；逐格温度 = 粗格双线性海平面温度 + `lapse_c_per_m × elev_m` + 细节噪声，逐格湿度 = 粗格湿度 + 距离/河流修正 − 雨影（§3）。
- **为什么 2048² 用粗格而不是全分辨率**：SoE 用 256×256 粗格对 1,004,672 tile（约 1/15）做气候标量场再双线性 + 4.3 °C/km（`[依据: 04-songs-of-foss §3.4 | sote/game/climate/utils.lua:124-196]`），计算量降约 15×且保留山地垂直带；Gaia Maker 用 128×64 全球格（`[依据: 02-gaia-maker §精华2 | src/planet/heat_transfer.rs:48-102]`）；Powder Toy 用 1/16 粗格跑连续场（`[依据: 20-powder-toy §精华1 | src/SimulationConfig.h:10-41]`）。**注意**：SoE 的 `calculate-grid-elevation.lua:35` 把每粗格高程写成"最后一个 tile 的高程 ÷ 格内 tile 数"而不是平均（`[依据: 04-songs-of-foss §3.2]`），是实锤缺陷——我们必须用**累加后除以陆地格数**，否则雨影与风速项被压小约 15 倍。

### 2.3 算法选型（推荐 / 备选 / 被否 + 依据）

| 子问题 | 推荐（v1） | 备选 | 被否（原因） | 依据 |
|---|---|---|---|---|
| 大陆/山脉形状 | 低分 fBm + 域扭曲 + 穹丘 + 造山带（03 现有），可加 1 层"脊状噪声 `1−|fbm|`"做山脊 | 规则点阵抖动 + Voronoi 板块（FMG 两级网格） | 完整板块构造 PyPlatec（无源码、跨平台不一致、成本高）；SVG-as-database | `[26 §精华3 | temperature.py:57-95]`、`[25 §精华1 | grid-generator.ts:31-48]`、`[37 §精华6]`、`[26 §避坑]` |
| 板块/地壳省 | **不做**；可选 `crust_provinces`：在 L 网格上用 8–16 个 Voronoi 种子划"地壳省"，每省给岩性/矿种偏置（服务资源步骤） | 地壳图导入（Gleba `crustmap+platemap`） | PyPlatec 板块运动/俯冲 | `[w01 §精华3 | thread-15.body.txt:5-17]`、`[37 §精华6]` |
| 放大细节 | 双线性 + 位置抖动（±0.3 低分格）+ 高频细节（03 §4.2） | 模板笔刷 DSL（FMG Hill/Range/Trough） | 直接放大不抖动（梯田）；每格强对象 | `[25 §精华8 | heightmap-generator.ts:27-122]`、`[草案 03 L442]` |
| 侵蚀 | 热侵蚀 6–12 次（M1）；M6 可选液滴 20k×30 步或 stream-power 30–100 步 | Veloren 100 步 stream-power + hillslope + 泥石流；`elevation -= 0.05·water^0.8·slope^2` | 全物理侵蚀（成本、参数与 scale 耦合，Veloren 自标 `FIXME: hack`） | `[16 §5 | world/src/sim/mod.rs:1367-1422]`、`[37 §精华9 | external/_extracted/50.md:96-130]` |
| 填洼/汇流 | Priority-Flood（03 §4.4）+ 逆拓扑流量累积；堆超 20% 总耗时换 65,536 桶 FIFO（结果逐位相同） | 按高程降序单趟 MFD（SoE）；D8 排序汇流（FMG） | 迭代抬升洼地（FMG 失败回滚）；递归雨滴（WorldEngine 最坏 O((WH)²)） | `[04 §4.3–4.5 | hydrology/calculate-waterflow.lua:51-367]`、`[25 §精华9 | river-generator.ts:228-476]`、`[26 §精华6 | hydrology.py:17-80]` |
| 湖泊 | 洼地连通块 ≥ `max(8, n/700)` 为湖，否则塘；出口 = 溢流点（03 §4.6.1） | 动态湖泊"蓄水—溢流—合并"状态机（SoE，前沿推进，`lake_divisor=20`） | 湖泊无面积/水位（WorldEngine 仅 0.1 标记）；"堵河不恢复"（前作） | `[04 §4.4 | gen-dynamic-lakes.lua:171-254]`、`[草案 03 L297–307]` |
| 河网 | 流量阈值 `T = clamp(land/300, 64, 4096)`；三档深/宽 3/8/15 dm、1/2/3 格；落差 ≥20 dm 为瀑布（03 §4.6） | SoE 10 阶段（河口 6000 / 支流 2000 阈值 + 分叉计数 + 湿地）；FMG 河宽 `(offset/1.5)^1.8` | 河源仅山地（WorldEngine）；河宽 km 级（FMG 面向多边形） | `[04 §4.5 | gen-rivers.lua:41-109]`、`[25 §精华9]` |
| 海岸/海深 | `water` 分档（深海 ≥40、浅海 1–39）+ 礁/沙滩候选（03 §4.7） | 距陆海深 DP + 可分离卷积 anti-alias（WorldEngine） | 仅海冰概率模型 | `[26 §精华8 | icecap.py:36-93]` |
| 温度 | 纬向分段 + 统一 `lapse_c_per_m` + 海面缓和 + 噪声（§3.1）；可选粗格 | SoE 分段基温表 + 大陆度季节；WorldEngine `(lat·12+n)/13/d²` | 纯纬度条带；`sin/cos` 进生成 | `[04 §3.3 | climate-simulation.lua:35-275]`、`[26 §精华3 | temperature.py:57-95]` |
| 降水/雨影 | 单一 `sweep_line`（04 §2.3）+ 距海/距河 BFS + 3 行平滑（仅生成期） | FMG 风带逐格湿度守恒扫描（6 个 30° 风带）；SoE 双向扫描 + sigmoid 纬度融合 | 噪声 × 温度 gamma 且无雨影（WorldEngine README 超卖）；纯纬度过滤（Gleba 教训） | `[25 §精华10 | precipitation-generator.ts:126-146]`、`[04 §3.2 | calculate-continentality.lua:4-118]`、`[26 §精华4 | precipitation.py:31-109]` |
| 生境分类 | 有序规则表 + 显式 `priority`（03 §4.10），规则在 RON | Holdridge 7×8 查表（WorldEngine）；温度×降水矩阵（FMG） | "最后匹配者胜出"隐式覆盖（SoE 坑）；纯矩阵缺高程/水文维度 | `[26 §精华7 | simulations/biome.py:10-116]`、`[04 §7.2 | recalculate-biomes.lua:3-118]`、`[25 §精华11 | biomes-generator.ts:23-147]` |
| 过渡混合 | 判定前温湿抖动 + 判定后边缘借用 + 渲染角点混色（03 §4.11） | 群系软混合（Worlds）；3×3 角块拼贴（Gaia） | 按格单色（前作色块） | `[03 §精华11]`、`[02 §精华14 | src/draw.rs:109-220]` |
| 资源 | 林木 `roll < density(biome)`；矿脉 `ridge > 0.80 && elev ≥ 300` 分带；渔场丰度；草籽 `veg`（03 §4.12） | 每 chunk 资源修正因子 `Nature.res`（Veloren，只存变化量）；岩性→矿种（SoE） | 独立资源对象每格 | `[16 §精华8 | rtsim/src/data/nature.rs:42-66]`、`[04 §6.1 | rock-qualities.lua:28-134]` |
| 道路 | **不在 `wb_world` 生成**；由 08/09 在需要时用 `Track` 图 A* 生成（Veloren 模式），或 FMG 的统一 Dijkstra + 成本表 | 生成期预铺骨架路（可选步骤 16） | 在生成期写 `ROAD` 位（污染地形真相、编辑难回滚） | `[16 §5 | world/src/civ/mod.rs]`、`[25 §精华3 | flat-queue.ts:2]` |
| 站点预评分 | 可选步骤 16：`habitability = biome.habitability + 河流对数 + 海岸 + 矿`（只输出候选，不写地形） | 生成期跑 500 年经济史（Veloren，过重） | 生成期直接建国（与 08 耦合） | `[25 §精华11 | population-generator.ts:29-71]`、`[16 §5]` |

### 2.4 种子与子种子、可复现性

- **`WorldSeed(u64)`** → 用 `SplitMix64` 或 `stream(seed, SystemId::WorldGen, 0, 0, slot)` 派生 **32 个子种子**（`StageSeeds([u64; 32])`），槽位表**冻结并带版本号**（`GEN_VERSION: u32`）；新增步骤只能取未用槽。参考 WorldEngine 冻结 100 个子种子槽并注释"0.19.0 后不要改映射"（`[依据: 26-worldengine §精华1 | generation.py:218-233]`）。
- **子种子冻结表**（建议槽位）：

| 槽 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16–31 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 名 | MASK | DETAIL | EROSION | HYDRO_EROSION | FLOOD | FLUX | RIVERS | COAST | CLIMATE | MOIST | BIOME | TRANSITION | RESOURCE | FRESH | SITES | ROADS | 预留 |

- **参数全入档**：`WorldHeader { gen_version, seed, size, style, sea_level_dm, land_permille, wind_dir, wind_belt_mode, data_hash, content_hash }`；`worldgen.ron` 的关键阈值（T 公式参数、阈值、lapse、雨影参数、生境规则版本）入 `data_hash`。**反面教材**：WorldEngine 的 `GenerationData` 只存 seed/n_plates/ocean_level/step，不存 temps/humids/gamma/offset（`[依据: 26 §避坑]`）；Ashfolk 的"种子 + 稀疏差分"在生成器改动后旧档错位，只能靠指纹弹窗补救（`[依据: 01-ashfolk §避坑 | src/generation/generation-fingerprint.ts:45-111]`）——我们存全量 Chunk + `gen_version`，从根上避免。
- **可复现性规则**：(1) 每步只读前序输出 + 自己的子种子；(2) 并行阶段只读共享输入、不共享随机状态（03 §3 已有）；(3) 禁止全局 `Math.random/thread_rng`（Sandspiel/Gaia/WorldEngine 的反面，`[21 §精华14 | crate/src/lib.rs:42]`、`[02 §避坑 | src/planet/sim.rs:97]`）；(4) 所有平局用 `(key, cell)` 全序（03 §4.4 的 `Q { spill, cell }` 已有）。
- **`content_hash`**：只哈希热层 11 个数组（03 §4.14 已有）+ `gen_version`；CI 用种子 × style × 尺寸矩阵做金值。

### 2.5 局部重算（`rehydro`）策略

草案 03 §7.4 的 `rehydro`（L540–550）方向正确，但"固定扩 24 格"对"堵大河/造大坝"可能不够，且需处理边界溢出。建议增强为**自适应半径 + 分帧 + 溢出升级**：

```rust
fn rehydro(&mut self, edits: &[TerrainEdit], tick: Tick) {
    let mut radius: u32 = 24;                         // 默认 24，可配 12–64
    loop {
        let bbox = bbox_of(edits).expanded_by(radius).clamp_to_map();
        let ok = self.rehydro_region(bbox, edits, tick);   // 返回：区域内新水面/新流向是否触碰 bbox 边界
        if ok || radius >= 128 { break; }
        radius *= 2;                                   // 24 → 48 → 96 → 128
    }
    if radius >= 128 && !ok { self.rehydro_full(tick); }   // 极端情况（大湖/改海）整图重算：1024² ≤ 60 ms，标记 hydro_full=true
}
```

- **区域算法**（沿用 03 §7.4）：清除区域内 `out/spill/flux` 临时态；以边界格中有水的格为种子（按原 `spill` 入堆）做 Priority-Flood；逆序累加 `flux`（基础降水沿用生成期公式）；按 `gen_t` 重提取河/湖/塘/瀑布/淡水；写回 `elev/water/flow_dir/flags`；新湖面积 = 区域内 `spill > rock` 且连通到编辑格的水格数；发 `LakeFormed{cells}` / `RiverChanged{cells}`。
- **溢出检测**：若新水面/新流向到达 `bbox` 边界且边界外格不在原 `spill` 语义内（例如边界外原来是陆地却出现 `spill > rock`），视为未收敛，扩大半径。
- **预算与分帧**：单次 `edit` 批次内只跑一次 `rehydro`（批内合并，天然去抖）；单次预算 ≤ 2 ms，超预算以编辑格为中心分帧（每帧 ≥ 256 格），分帧状态存 `HydroJob { bbox, cursor, seeds }`（可存档、可重放）；完成后置 `hydro_revision += 1`。
- **与编辑通知的衔接**：`EditReceipt { hydro: bool, hydro_full: bool, revision }`；`wb_path` 仍按 `chunk_revision` 失效；`climate` 收到 `hydro` 事件后只重算受影响行的 `shadow` 与 `dist_river`（≤ 6 格局部修正，03 §7.3 已有）。
- **前作/同类对照**：前作"填洼与汇流只在创世时运行，堵河无法推算新湖"（`[草案 03 L307、L550]`）；Ashfolk 运行时改地形后 0.7 s 静默去抖重跑 hydrology + 5 s 湖面缓升（`[依据: 01-ashfolk §亮点 | src/simulation/world/water-recomputation.ts:101-193]`）；03 的"≤3 tick 更新"是渲染/寻路可见性目标，与"重算完成"分开计。建议验收改为：**小编辑（≤ 24 格半径）≤ 2 ms 同步完成；大编辑分帧 ≤ 3 tick 内可见新湖轮廓、≤ 20 tick 完成全部重算**（[推断]，按 1024² 实测修订）。

---

## 3. 气候与生态（04 章重写方案）

### 3.1 温度（统一函数，单参数）

```rust
// wb_world::climate::temperature —— 生成期与运行时共用
pub struct TempParams { pub north_c: f64, pub south_c: f64, pub lapse_c_per_m: f64,
                        pub sea_blend_dist: u8, pub sea_blend: f64, pub noise_amp: f64 }
// 默认：north -12, south 34, lapse 0.35, sea_blend_dist 8, sea_blend 0.5, noise_amp 2.0（worldgen.ron）
pub fn base_temp(y: u32, h: u32, elev_dm: i16, x: u32, w: u32, seed: u64, sea_dist: u8, sea_temp: i8, p: &TempParams) -> i8 {
    let lat = p.north_c + (p.south_c - p.north_c) * (y as f64 + 0.5) / h as f64;
    let n = p.noise_amp * noise(x as f64 * 7.0 / w as f64, y as f64 * 7.0 / h as f64, seed ^ 54);
    let mut t = lat - p.lapse_c_per_m * (elev_dm as f64 / 10.0) + n;       // elev_dm/10 = 米
    if sea_dist <= p.sea_blend_dist { t = t * (1.0 - p.sea_blend) + sea_temp as f64 * p.sea_blend; }
    t.round().clamp(-60.0, 60.0) as i8
}
pub fn season_offset(tick: Tick, amp_permille: u16) -> i8 { /* 春 0 / 夏 +7 / 秋 −3 / 冬 −12，乘 amp_permille/1000 */ }
pub fn temp_at(base: i8, tick: Tick, amp_permille: u16, heat: i16) -> i8 { (base as i16 + season_offset(tick, amp_permille) as i16 + heat).clamp(-60, 60) as i8 }
```

- **纬度项**：沿用 03 的"北冷南热"（`north=-12, south=34`），不引入球面赤道对称（本作是 2D 矩形世界，南北梯度服务玩法）；可参数化改为"赤道在中、两极冷"（P1）。
- **海拔项**：统一 `lapse_c_per_m`（默认 0.35，见 D-01）；`elev_dm/10` 为米。**不要**在 04 再写 6.5 °C/100 m。
- **季节项**：`YEAR_TICKS=400`，四季偏移 `[0,+7,−3,−12]`；`amp_permille` 可按纬度 `0.4 + 0.6*|lat_norm|` 放大极地季节差（P1）。季节不写回 `temp`，只做查询（`temp_at`），季节切换时按块轮询置 `flags.SNOW`/冰态（04 §2.6 已有）。
- **洋流**：v1 不做；保留 03 的"近海 8 格与海面温度 50% 混合"作为海面缓和。P1 可选：在 `ClimateGrid` 上加一条"沿岸暖流/寒流"标量（Gleba/SoE 均无完整洋流；`[依据: w01 §精华1 | page-12.txt:62-78]` 提到洋流但无源码）。
- **局部热源**：`heat` 来自 `HeatSources` 稀疏表 + 元素层（§4），不写 `temp`。

### 3.2 风带 / 降水 / 雨影（唯一 `sweep_line`）

```rust
// wb_world::climate::sweep —— 生成期与编辑期唯一实现（来自 04 §2.3，补齐边界）
pub enum WindDir { W = 0, E = 1, N = 2, S = 3 }
pub struct Wind { pub dir: WindDir, pub base_vapor: u8, pub refill: u8, pub rain_k: u8, pub lee_dry: u8, pub recover: u8 }
pub const CONVERGE_RUNS: u32 = 8;
/// 对一条线（西/东风为行，南/北风为列）扫描；返回实际扫描到的位置。
/// old_shadow: Some(&[i8]) 时用于编辑期收敛判定；None 时生成期全扫。
pub fn sweep_line(map: &WorldMap, w: &Wind, line: u32, from: u32, old_shadow: Option<&[i8]>, out: &mut [i8]) -> u32 { /* 04 §2.3 的 vapor 模型 */ }
```

- **默认参数**（`climate.ron`）：`base_vapor 200, refill 40, rain_k 12, lee_dry 18, recover 3`（草案 04 L487）。
- **生成期**：每行 `sweep_line(from=0, old=None)` → `shadow[y][x]`（`i8`，−128..127）；3 行 (1,2,1)/4 平滑得 `shadow_s`；`moist_base = 110 + 90*n_m`；`coast_bonus = max(0, 1 − dist_coast/24)`；`river_bonus = max(0, 1 − dist_river/6)`；`moist = clamp(moist_base + 60*coast_bonus + 50*river_bonus − shadow_s, 0, 255)`。
- **编辑期**：`dirty_lines`（`BTreeSet`，去重有序）；对每条线从 `max(0, x0−1)` 扫到收敛（连续 8 格与旧 `shadow` 相同即停，最坏 O(W)）；`moist += new − old`；`shadow` 写回；不重做 3 行平滑（04 §2.3 的预留说明）。
- **风场**：`Wind.dir` 来自世界参数（§1.3.2）；每 64×64 块的 ±30° 摆动只用于火/气味，不改雨影。
- **降水（P1 天气）**：用 `ClimateGrid` 的 `precip` + 季节系数生成"降雨事件格"（不落每格），雨滴落到 tile 时 `moist += rain_gain`、对火按 04 §4.4 熄灭；不在 v1 做逐格降水场。

### 3.3 湿度（权威值）

- `moist`（u8）是唯一权威；`moist_base` 只是生成期中间量，不落盘。
- 动态项：降雨 `+rain_offset`、蒸发/火烘 `−dry_offset`、河岸/湖岸补水（可并入 `river_bonus` 或运行时每 10 tick 微调）。
- 植被再生用 `moist`（04 §5.1 的 `mf = moist/255`）；生境退化用 `moist` 阈值 + 两季迟滞（04 §5.2 已有）。
- 编辑后：只对受影响行做 `new_shadow − old_shadow` 差值（§3.2）。

### 3.4 粗格气候与 LOD（`ClimateGrid` 128²/256²）

```rust
pub struct ClimateGrid {
    pub c: u32,                 // 128 | 256
    pub cell_shift: u32,        // 世界格/粗格 = size / c（4 或 8）
    pub temp_sea: Vec<i8>,      // 海平面基准温度 °C
    pub precip: Vec<u8>,        // 0–255（年降水强度，相对值）
    pub humidity: Vec<u8>,      // 0–255（粗格湿度底值）
    pub wind_dir: Vec<u8>,      // 0–7（v1 全图同值；P1 风带时按 y 变）
    pub wind_speed: Vec<u8>,    // 0–255
    pub season_amp: Vec<u8>,    // 季节振幅千分比
    pub npp: Vec<u16>,          // 净初级生产力（生态承载力用，季节重算）
}
```

- **采样**：`sample_climate(cell) -> (sea_temp, precip, humidity, wind, amp)` 双线性（与 SoE `utils.lua:124-196` 同法）；逐格 `temp = sea_temp + lapse × elev_m + noise`（若已按全分辨率算过，则 `ClimateGrid` 只做 LOD/展示/季节 NPP）。
- **更新频率**：
  - `temp_sea/precip/humidity/wind/season_amp`：生成时一次；编辑后只把受影响的粗格标脏，赛季切换（每 100 tick）懒重建（256² 全量重建 < 2 ms [推断]）。
  - `npp`：每季（100 tick）重算一次（256²，O(C²)），或当 `veg/biome` 大改时标脏。
  - 逐格 `temp/moist`：赛季切换按块轮询更新（04 §1.1 已有：32/64 tick 轮完）；`temp` 存基准值，季节偏移用 `temp_at` 查询，故实际上**不必每季写回**（省一次全图写）——建议 04 §2.6 改为"仅写 `flags.SNOW` 与冰态；`temp` 保持基准"。
- **LOD 用途**：(a) 2048² 的气候计算与 NPP；(b) 远区积分（13 §4.2）的闭合形式系数；(c) 气候/降水/风图层（10/11 的叠加层直接采样粗格）；(d) 天气事件（P1）在粗格上跑。
- **与 03 全分辨率公式的关系**：v1 可继续用 03 的全分辨率 O(n) 公式（简单、精确）；**当 size=2048² 或开启天气/NPP/季节振幅时切到 `ClimateGrid`**；两者在 1024² 上的 `temp/moist` 差异应 ≤ 2 °C / ≤ 8（0–255 尺度），作为 CI 容差测试（§6）。

### 3.5 Köppen / Holdridge / 群系分类表

**权威分类器 = 有序规则表**（26 条，`assets/biomes.ron`，显式 `priority` 升序，第一条命中即停；与 03 §4.10 一致，但计数与语义按 D-05 修正）：

| 组 | 条数 | 规则 id | 备注 |
|---|---:|---|---|
| 水体 | 6 | deep_sea, shallow_sea, reef, lake, pond, falls, river, stream, estuary(→shallow_sea) | 其中 estuary 保留 `BRACKISH` 标记；`ice` 单列 |
| 冰 | 1 | ice（`state.ice != 0` 或 `flags.SNOW` + 水温） | 冰面 |
| 陆地自然 | 15 | swamp, volcano, alpine, mountain, plateau, beach, tundra, pine, rainforest, forest, grove, desert, badlands, savanna, grassland, meadow | 合计 16 条陆地（含 swamp） |
| 合计 | 26 条规则 | | 16 陆地 + 10 水体/冰；`GenStats.biome_cells` 按实际 `BiomeId` 统计 |

- **派生 Köppen（展示/UI 用，不入模拟）**：参考 SoE `koppen.lua:57-175`（30 类，两月均温/降水近似年值，干燥线 `T*20` + 季节修正），实现 `fn koppen(temp_jan, temp_jul, rain_jan, rain_jul, is_land) -> Koppen`；只在图层/检查器调用，不存每格。`[依据: 04-songs-of-foss §3.5 | sote/game/climate/koppen.lua:57-175]`
- **派生 Holdridge（生态用）**：参考 WorldEngine 7 温度带 × 8 湿度级 → 39 个陆地生命带（`[26 §精华7 | simulations/biome.py:10-116]`），以及 SoE 的"生物温度 `Te=(18*warmest−10*coldest)/(warmest−coldest+8)`"（`[04 §7.3 | diet-breadth-model.lua:79-113]`）；用 `holdridge_band(biome, temp, moist) -> u8` 供承载力/NPP/物种栖息查询，**不新增每格字节**。
- **规则表校验**：`validate()` 要求 priority 唯一、每条规则有兜底、所有 `BiomeId` 在 RON 中存在、每个群系至少一条规则可达（防 SoE 的 `bog/marsh/swamp` 永不可达，`[04 §纠偏]`）。

### 3.6 植被功能型与演替

- **不新增 4 个 PFT 每格字节**（预算已满）：用派生函数 `pft_mix(biome, veg, tree) -> [u8; 4]`（灌木/草/针叶/阔叶权重，0–255 归一），供生态（食草动物食物、NPP）与渲染（色板）查询；参数表在 `biomes.ron`（每群系给 4 个基础权重 + 由 `tree` 调整针叶/阔叶比）。参考 SoE 四功能型乘子模型（`[04 §7.1 | plant-simulation.lua:38-575]`）与 SoE 月度弛豫 `v += (ideal − v) * 0.005`（e 折 ≈ 16.7 年，`[04 §精华10]`）——我们的 `veg` 再生仍按 04 §5.1 的每 10 tick 增量（更快、适合游戏节奏），PFT 只做派生。
- **演替状态机**（把 04 的 `recover` 规则 + Gaia 的迟滞相变 + Ashfolk 的顶极哈希合为一套）：

```rust
// state[7:4] = stage: 0 稳定; 1..=7 退化链深度; 8..=15 恢复阶段
// 暖层 recover: u8 = 剩余季度（0..=255）
pub fn succession_tick(cell: &mut CellFields, warm: &mut ChunkWarm, biome_def: &BiomeDef, tick: Tick) {
    if tick.0 % 100 != 0 { return; }                 // 每季一次（与 04 §4.5 的"每季度减 1"一致）
    if let Some(r) = warm.recover.as_mut().map(|a| &mut a[cell.idx]) {
        if *r > 0 { *r -= 1; if *r == 0 { /* 恢复完成：stage 回到 0，biome 回原类型或按规则升级 */ } }
    }
    // 退化：moist 连续 2 季低于 degrade_moist → stage += 1（最多 7），biome 走 degrade_to
    // 恢复：焦土/退化格若 seed_bank 命中或 6 格内有成熟同类林 → stage = 8 + (years_to_mature*4)/?；recover = years_to_mature * 4
}
```

- **火后恢复**（04 §4.5 规则保留并参数化）：熄灭时 `seeded = chance(biome.seed_bank)`；成功 → `recover = years_to_mature × 4`（最大 20，存暖层 `u8`），`stage = 8`；失败 → `stage = 1`（退化到 `degrade_to`）。中途再着火 → `recover = 0`，按失败处理。`years_to_mature` 最大 5 → 20 季度 ≤ 255，不溢出。
- **迟滞**：退化需 `moist < degrade_moist` 连续 2 季；恢复需 `moist ≥ degrade_moist + 20` 连续 2 季（04 §5.2 已有）；焦土恢复期（`recover > 0`）不参与退化判定。
- **风媒补种**：未留种焦土若 6 格内有成熟同类林，每季 10% 概率（整数千分比 `chance(100, 1000)`）补种，`recover = years_to_mature × 2`，`stage = 12`（04 §4.5 第 4 条已有）。

### 3.7 承载力与生态事件

- **整数化承载力**（替换 04 §7.2 的 `f32`）：

```rust
// 0..=1024 定点；范围拟合查表（u16 LUT，64 项，线性插值用整数）
pub fn range_fit_q10(x: u16, lo: u16, hi: u16) -> u16 { /* x<lo 线性降到 0；x>hi 线性降到 0；区间内 1024 */ }
pub fn habitat_score_q10(sp: &SpeciesDef, v: &CellView) -> u16 {
    if !sp.habitat.contains(&v.biome) { return 0; }
    let a = range_fit_q10(v.moist as u16, sp.habitat_weights.moist.0, sp.habitat_weights.moist.1);
    let b = range_fit_q10(v.temp as u16 + 60, sp.habitat_weights.temp.0 + 60, sp.habitat_weights.temp.1 + 60);
    let c = range_fit_q10(v.veg as u16, sp.habitat_weights.veg.0, sp.habitat_weights.veg.1);
    let d = range_fit_q10(v.depth as u16, sp.habitat_weights.depth.0, sp.habitat_weights.depth.1);
    (((a * b) >> 10) * ((c * d) >> 10)) >> 10          // 四因子乘积，Q10
}
pub fn carrying_capacity(sp: &SpeciesDef, region: &Region, cache: &mut CapacityCache) -> u32 {
    // sum(habitat_score_q10 * sp.capacity.per_cell_q10) >> 10，向上取整，再 min(global_cap)
}
```

- **NPP 粗格场**：`ClimateGrid.npp`（`u16`，0–65535）每季重算：`npp = f(Te, precip, pft_mix)`，参考 SoE `total_production` 的生物温度加权（`effective_temperature = (18*warmest − 10*coldest)/(warmest − coldest + 8)`、`temperature_weighting = 1/(1+exp(−0.2(Te−10)))`，用查表替代 `exp`）与 `primary_production = w*(0.5*grass + 0.4*shrub + 0.3*broadleaf + 0.2*conifer)`（`[04 §7.3 | diet-breadth-model.lua:79-113]`）。NPP 同时驱动：植被再生上限、食草动物承载力、渔场/采集（08 的采集经济可读）。
- **缓存失效**：`CapacityCache` 键 `(SpeciesId, RegionId)`，值含 `env_version`（= `season_index` 混入 `edit_revision` 与 `fire_revision` 的哈希）；任一变化整体失效（04 §7.2 已有）。**建议**：Region 用 32×32 或 64×64 块（与 Chunk 对齐），每季只重算"环境有变的块"。
- **生态事件**（P1，数据驱动 `eco_events.ron`，在 `cycles` 阶段每年/每季检查）：

| 事件 | 触发（整数阈值） | 效果 | 依据 |
|---|---|---|---|
| 干旱 | 连续 2 季 `moist < drought_moist` 且 `precip` 分位低 | `veg` 再生 ×0.5、`recover` 暂停、火险 +50% | 04 退化链；SoE 植被乘子 |
| 野火季 | `fire_danger = LUT(veg, moist, temp, wind) ≥ 阈值` | 火蔓延概率 ×2；雷电点火概率 + | 04 §4；Gaia 火事件 |
| 种群爆发 | 食草种 `N > 0.8K` 且天敌 < 阈值 | 繁殖率 ×1.2、`grazed` 加速 | Thrive/SoE 承载量；04 §7.3 |
| 迁徙 | 连续 2 季 `habitat_score < 0.3K` | 整群沿连通区迁徙（04 §8.2 已有） | 04 |
| 灭绝 | 分区 `closing == 0` 且连续 2 年无迁入 | 分区再引入概率 1%/年（04 §8.2） | 04 |
| 演化（可选） | 每 N 年（P2） | Thrive 式生态位能量分配 + 小候选突变（20 个/代） | `[23 §精华3 | MichePopulation.cs:289-447]`、`[23 §精华4 | AutoEvoRun.cs:72-89]` |

### 3.8 与 04 草案的差异修订表（摘要）

| 04 草案位置 | 现状 | 建议修订 | 原因 |
|---|---|---|---|
| §1.2 L35–49 每格预算 | 再加 4 B 称"合计 16 B" | 改为引用注册表：`state` 并入热层，`grazed/recover` 入暖层，`shadow` 入派生 | C-01 |
| §2.1 L56 温度 | "每 100 m 降 6.5 °C"、`t×0.6+sea×0.4` | 引用 `lapse_c_per_m=0.35`、统一 `temperature()` 函数 | D-01、D-08 |
| §2.2 L69 湿度 | `biome.base_moist + shadow + ...` | `moist = moist_base + bonuses − shadow`；`base_moist` 删除 | D-04 |
| §2.3 L81–102 雨影 | 自带 `sweep_line` | 保留为**唯一实现**，03 §4.9 改为调用它；补 `old_shadow` 参数 | D-03 |
| §2.4 L120 风场 | `hash(seed,"wind")` 四选一 | 改为 `worldgen.ron` 的 `wind.dir`（默认 West），入存档头 | C-03 |
| §3.1 L146 水深 | `f32` 乘 `flow` | `u16` 千分比整数 | C-02 |
| §3.2 L153–155 河流流量 | `flow 0–4`；切断下游每 400 tick −1 | 消费 `flow_dir` + `RiverClass`；删"400 tick −1" | C-03、D-07 |
| §3.3 L157–168 冰封 | `state` 位 2–3 | 保留，但 `state` 位布局按 §1.1.6；`flags.ICE` 删除 | D-06 |
| §4.3 L208–229 火蔓延 | `powf(1.5)`、`f32` | 整数 `SPREAD_LUT` + 千分比 `chance` | C-02 |
| §4.5 L248 留种 | `recover = years_to_mature×4`（最大 20） | 存暖层 `u8`；`state[7:4]` 放阶段码 | D-02 |
| §6.2 L298 `DeathCause` | 7 类（无 Disease/Violence/Drowning/Exposure/Unknown） | 与 06 合并为总枚举（基线 C-15 建议并集） | C-15 |
| §7.2 L381–389 承载量 | `f32` 乘积 + `ceil` | Q10 整数 + 查表 | C-02 |
| §9 物种清单 | 40 种 | 保留首批 40，标注"目标 300–500，分三批"（GAP-02） | GAP-02 |
| §10.2 `biome.ron` | `base_moist` | 删除或标"仅展示参考" | D-04 |
| §12 L596–600 教训表 | 无"生境计数/雨影单一实现" | 追加 D-03/D-05 两条 | — |

### 3.9 更新频率与分频注册表（气候/生态/网格物理）

| 系统 | 周期（tick） | 相位/错峰 | 范围 | 来源/修订 |
|---|---:|---|---|---|
| 火（Burns 蔓延/熄灭） | 1 | 活跃块 | 仅含 `Burns` 的块 | 04 §2.5 |
| 元素层 CA（19 章） | 1 | 活跃块/活跃集 | 仅活跃元素格 + 邻格 | 新增 |
| 空气/热粗格场（19 章） | 1（活跃块）/ 4（全图低频） | 按块错相 | 活跃粗格块 | 新增 |
| 植被再生 | 10 | 活跃块 | 活跃块；远区积分 | 04 §1.1、13 §4.2 |
| 采食压力衰减 | 10 | 活跃块 | 有 `grazed` 的块 | 04 §1.2 |
| 水深/枯水/冰态 | 10 + 季节切换 | 活跃块/块轮询 | 活跃块 + 季节边界 | 04 §2.5 |
| 温度/季节 | 100（季节切换） | 块轮询 32/64 tick | 全图（按块） | 04 §1.1/§2.6 |
| 粗格 `ClimateGrid`（含 NPP） | 100（每季） | 懒重建 + 脏块 | 256² | 新增 §3.4 |
| 雨影/湿度编辑传播 | 事件驱动 | `dirty_lines` | 受影响行 | 04 §2.3、03 §7.3 |
| `rehydro` | 事件驱动 | 编辑批次合并 | 自适应 bbox | 03 §7.4、§2.5 |
| 承载力缓存 | 季节切换 / 区域脏 | 按块 | 脏区域 | 04 §7.2 |
| 生态事件检查 | 100（季）/ 400（年） | 按区域 | 全图粗查 | 新增 §3.7 |
| 账本结算 | 400（年） | 年切换 | 全图 | 04 §1.1 |
| 天气（P1） | 20–40 | 粗格 | 256² | 新增（GAP-12） |
| 远区积分 | 8（按块错相） | 非活跃块 | 全图非活跃块 | 13 §4.2 |

> 与 13 §5 的关系：本表是 13 §5"全项目分频注册表"的气候/生态/物理切片，R1 合并时应由 13 统一收口（C-11）。

---

## 4. 网格物理（新增 19 章：元素与网格物理 CA / 气压 / 热 / 化学）

### 4.1 定位与边界：tile 层 vs 元素层"双层权威"

**问题**：04 已经把水（`water`）、冰（`state.ice`）、火（`state.fire` + `Burns`）、植被（`veg`）、树（`tree`）放进 tile 热层；如果 19 章再做一套水/火/冰 CA，就会与 03/04 形成两套真相（类似基线 C-03 的水文双语义）。**裁决**：按"时间尺度 + 空间范围 + 是否可落盘进 16 B"划分两层，并规定**单向桥接**：

| 维度 | tile 层（03/04，热层 16 B） | 元素层（19，稀疏 `ElemChunk`） |
|---|---|---|
| 管什么 | 地形尺度的**慢变量/大范围**：水深、冰厚、火态、植被、树、流量、湿度、温度 | **瞬态/局部/移动**：烟、蒸汽、熔岩、酸、落沙/砾石、灰、火花、法力/孢子、局部小火粒子 |
| 时间尺度 | tick–年（分频 1/10/100/400） | tick（每 tick 或每 2 tick，活跃集） |
| 存储 | `Chunk` 热层 + 暖层 `grazed/recover` | `ChunkWarm.elem: Option<Box<ElemChunk>>` |
| 权威 | `water/ice/fire/veg/tree` 的最终值 | 元素格自身；对 tile 的影响经桥接函数 |
| 渲染 | 瓦片/角点混色/树精灵 | 叠加在瓦片之上、精灵之下（烟/火/熔岩可半透明） |
| 存档 | 必存（热层） | 只存非空 `ElemChunk`（稀疏） |

**桥接规则（必须写进 19 章"与 03/04 的契约"）**：

1. **元素→tile**（唯一写入入口 `bridge_to_tile(world, cell, elem_kind, amount)`，在 CA 提交阶段末尾批量调用，避免写-写竞争）：
   - 元素 `Water` 落到格上：若 `water == 0` 且为陆 → `water = min(water + amount, 3)`（小水洼，不触发 `rehydro`）；若 `water > 0` → `water += amount`（上限 255）；若该格是火 → 熄灭（`state.fire = 0`、`Burns.remove`）；若元素层水量超过阈值（如 32）→ 合并进 tile 并移除元素（避免双份水）。
   - 元素 `Lava` 接触 tile `water > 0` 或 `state.ice != 0` → 生成 `Steam` 元素 + 将接触格 `water = 0`（或减半）、`elev += 2`（冷却成岩 [可选]）；对相邻可燃格置 `state.fire = 1` 并建 `Burns` 条目。
   - 元素 `Fire` 生命周期结束或点燃邻格 → 与 04 的 `Burns` 合并：tile 级火仍由 04 §4 管（燃料/留种/恢复），元素 `Fire` 只做"视觉火苗 + 局部热源"（可选：v1 直接用 04 的 `Burns`，元素层不单独做 `Fire`，只做 `Smoke/Steam/Ember`）。
   - 元素 `Ice`/低温 → 置 `state.ice = 1/2`（薄/厚由 `aux` 或温度决定）；元素 `Snow` → `flags.SNOW`。
   - 元素 `Acid` 溶解 `tree/veg` 或 `biome` 可腐蚀格 → 经 `WorldMap::edit(EditKind::SetTree/SetVeg...)`（**必须走唯一编辑入口**，保证 `EditLog`/`revision`/`dirty` 一致，03 §7.1 铁律）。
2. **tile→元素**（生成器 `spawn_from_tile`，事件驱动，不扫描全图）：
   - 04 火熄灭/点燃时按需生成 `Smoke`（少量）；
   - 河/湖水面在高温热源附近（`heat > 60`）蒸发 → 生成 `Steam`；
   - 神力笔刷：`Lava`/`Acid`/`Sand`/`Water` 等直接写元素格（`Water` 神力写 tile `water`，保持 04 语义）；`Fire` 神力写 `Burns`。
3. **禁止**：元素层直接改 `chunk.biome/elev/water` 而不经桥接；tile 层每 tick 扫描元素层；两套水/火各算各的。

> 为什么不让元素层接管全部水？(a) 512²–2048² 下全图水 CA 每 tick 成本过高（Powder Toy 仅 612×384 且 60 FPS 单线程已吃满，`[20 §精华1]`）；(b) 水的 `flow_dir`/`rehydro`/寻路（09 的游泳/帆船）依赖 tile `water` 与 `flow_dir`；(c) 存档与 `world_hash` 已把 `water` 纳入热层。元素层的水只做"小股/瞬时"（雨滴、蒸汽凝结、破冰溢水），超过阈值即并入 tile。

### 4.2 元素表（v1 24 个，目标 64，`u8` 上限 255）

**属性字段（`ElementDef`，RON 数据驱动）**：

| 字段 | 类型 | 说明 |
|---|---|---|
| `id` | `u8` | 0 = Empty/Air；1..=255 元素 id（稳定，不进档的只是 id；改名/改序禁止） |
| `name` | String | 显示名 |
| `category` | enum | `Empty / Solid / Powder / Liquid / Gas / Energy` |
| `density` | `u16` | 相对密度（空=0，空气=1，水=1000，沙=1600，熔岩=2500，铁=7800…） |
| `heat_conduct` | `u8` | 0–255（0 = 绝热；参考 TPT 的 0–251，默认 128） |
| `heat_capacity` | `u16` | 相对热容（水=4184，岩=800，空气=1000 归一化到 u16 或查表） |
| `default_temp_cx10` | `i16` | 初始温度（0.1 °C） |
| `high_temp` / `low_temp` | `i16` | 高温/低温相变阈值（0.1 °C）；`high_target` / `low_target` 目标元素 |
| `high_pressure` / `low_pressure` | `i16` | 压力相变阈值（可选；v1 只用温度） |
| `flammable` | `u8` | 0–255 易燃度（点燃概率/持续） |
| `burn_target` | `u8` | 燃尽产物（如 Wood→Ash + Smoke） |
| `melt_target` / `boil_target` / `freeze_target` | `u8` | 相变产物（可复用 `high_target/low_target`） |
| `dispersion` | `u8` | 液体横向扩散距离/速度（1–8） |
| `viscosity` | `u8` | 0–255（越大越慢；粉末可忽略） |
| `movable` | `bool` | 是否参与移动阶段 |
| `blocks_air` | `bool` | 是否阻断空气场（墙/固体） |
| `corrosive` | `u8` | 腐蚀强度（0 无） |
| `life_ticks` | `u16` | 寿命（0 = 永久；烟/火/蒸汽有寿命） |
| `color_ramp` | `[u8; 4]` | 渲染色（或调色板索引），不入模拟 |
| `flags` | bitflags | `EMITS_LIGHT / BUOYANT / EXPLOSIVE / ACID / STATIC / SEED / MAGIC` 等 |

**v1 元素清单（24 个）**：

| 组 | 元素（id 建议） | 关键行为 |
|---|---|---|
| 空/静态 | `Empty(0)`、`Stone(1)`、`Wall(2)`、`Ice(3)`、`Snow(4)`、`Wood(5)`、`Leaves(6)`、`Ash(7)` | 静止；`Ice` 在 `temp ≥ 0 °C` 融为 `Water`；`Snow` 同；`Wood/Leaves` 可燃 |
| 粉末 | `Sand(8)`、`Soil(9)`、`Gravel(10)`、`Salt(11)`、`Seed(12)` | 下落 + 堆角；`Seed` 落在 `Soil` 上且湿度足够时长成 `Leaves/Wood`（P1 简化） |
| 液体 | `Water(13)`、`Lava(14)`、`Oil(15)`、`Acid(16)`、`Mud(17)` | 下落 + 扩散；`Water` 灭火/融冰；`Lava` 高温（~1200 °C）冷却成 `Stone`；`Oil` 浮于水、可燃；`Acid` 腐蚀 `Stone/Wood/Soil` 并消耗自身；`Mud` 高黏度 |
| 气体 | `Steam(18)`、`Smoke(19)`、`Gas(20)` | 上升/扩散/寿命；`Steam` 冷到 <100 °C 凝为 `Water`；`Smoke` 寿命短、随风飘 |
| 能量/特殊 | `Ember(21)`、`Spark(22)`、`Magic(23)` | `Ember` 短命火粒（点燃可燃、放热）；`Spark` 短命电火花（可点燃 `Gas`/`Oil`，P1）；`Magic` 占位（神力/魔法生态，行为由 `flags` 驱动） |

> 说明：04 的 tile 级 `Fire` 仍由 `Burns` 管；元素层的 `Ember` 只是"火苗粒子/热源"，不替代 `Burns`。若 R1 决定元素层不做 `Fire`，24 个元素可减为 23，不影响其余设计。目标 64 时按"岩石/金属/矿/熔融/酸/气体/植物/魔法"扩表，全部走 RON + 注册表校验。

**元素状态机（单格）**：

```text
每 tick（活跃格）:
  1) 读粗格场：wind=(vx,vy)、p=pressure、T_amb=heat_field
  2) 温度：T_cell = elem.temp（ElemChunk.temp，0.1 °C）；与邻格/粗格做热传导（概率/整数）
  3) 相变：T_cell >= high_temp → 变 high_target；T_cell <= low_temp → 变 low_target
  4) 反应：查 ReactionTable[elem.kind]（与 4 邻），命中则按 prob_permille 变换 + temp_delta
  5) 元素 update（按 category 分派）：粉末/液体/气体/能量各自规则
  6) 移动：按密度与场（风/压力）尝试交换/移动；写入 clock/active 位
  7) 寿命：life_ticks>0 则减 1，到 0 变 Empty 或 target
```

### 4.3 CA 更新顺序与伪随机

**裁决**：CPU 单线程、固定阶段顺序、**活跃集**驱动（与 Powder Toy 的 `UpdateParticles` 七阶段、Sandspiel 的两遍 tick + 写戳、Ashfolk 的 `CellSet` 一致）。

```rust
pub struct ElemTickOrder; // 伪代码
pub fn grid_physics_tick(w: &mut World, tick: Tick) {
    // 0) 活跃块集合：有元素 / 上 tick 变化 / 邻近场脏 / 被神力编辑的 32×32 块
    let active_blocks = w.elem_active_blocks();            // 位图/紧凑 Vec<ChunkIdx>
    // 1) 粗格场（只算活跃块覆盖的场单元 + 边界 1 圈）
    w.air.update_active(&active_blocks, tick);             // 双缓冲：读旧写新后 swap
    w.heat.update_active(&active_blocks, tick);
    // 2) 过渡阶段（相变 + 热传导 + 反应），按 cell 升序
    for c in w.elem_active_cells_sorted() { w.transition_phase(c, tick); }
    // 3) 元素 update（按 category 分派），只读 ±2 邻域
    for c in w.elem_active_cells_sorted() { if w.elem[c] != Empty { w.elem_update(c, tick); } }
    // 4) 移动阶段（粉末/液体/气体），按 y 从下到上、x 方向奇偶交替
    w.move_phase(&active_blocks, tick);
    // 5) 桥接 tile（批量、去重、按 cell 升序）
    w.bridge_flush(tick);
}
```

- **为什么用"活跃集 + 排序"**：遍历顺序决定结果（顺序型 CA 的确定性来源）；活跃集使成本与"元素数量"而非"地图面积"成正比（Powder Toy 每帧只扫 `parts[0..active)`，`[20 §精华2]`；Ashfolk 用 `CellSet` 紧凑索引 + `retain` 原地压缩，`[01 §精华2 | src/world/cell-set.ts:1-87]`）。
- **写戳防重入**：参考 Sandspiel 的 `clock`（`Cell::new` 置 `clock = gen + 1`，入口 `clock.wrapping_sub(gen) == 1` 跳过本 pass 已写入格，`[21 §精华2 | crate/src/lib.rs:104-107,433-439]`）。注意 Sandspiel 的 8 位回绕约每 128 tick 误跳一次（`[21 §避坑]`）——我们用 `u32` 或"每 tick 清零的 1 bit `moved` 位图"（更省、无回绕）。
- **奇偶交替扫描**：x 方向随 `tick & 1` 翻转（Sandspiel `gen % 2`，`[21 §精华3 | lib.rs:203-207]`），避免液体总是向左/向右偏。
- **伪随机**：一律无状态 `hash(seed, SystemId::Elem, cell_hash(x,y), tick, salt)`；`salt` 按用途枚举（`DIAGONAL=1, REACTION=2, SPREAD=3, LIFE=4`）。**禁止**用遍历序号做随机（基线 G15/03-worlds 教训：位置哈希而非序号，`[03 §精华2 | TerrainCell.cs:960-991]`）。同一 `(x,y,tick,salt)` 在任意线程数/任意活跃集遍历顺序下结果相同——这是"活跃集剪枝不改变结果"的前提（[推断，需测试]：若活跃集只包含"可能变化"的格，跳过静止格不应改变随机流）。
- **字段双缓冲**：空气/热场用"读旧写新 + swap"（Gaia `heat_transfer.rs:53-102`、`water.rs:74-112`；SS14 LINDA 归档，`[CONFLICT_PRESCAN G15]`），使场更新与块处理顺序无关，便于按块并行（若未来做 rayon，仅限场阶段）。
- **与 12 章 `SystemId` 的衔接**：新增 `SystemId::Elem = 12`、`SystemId::Air = 13`、`SystemId::Heat = 14`（或合并为 `Elem` 一个，salt 区分）；`SystemId::WorldGen` 也需登记（基线 C-08）。

### 4.4 粉末 / 液体 / 气体 / 火（移动规则）

| 类别 | 规则（按序尝试） | 参数（v1 默认） | 依据 |
|---|---|---|---|
| 粉末 Powder | ① 下方可入（Empty/密度更小/可置换）→ 下落；② 否则随机先左后右的对角下；③ 都不可 → 静止（不加入活跃集，直到邻格变化） | 堆角 45°（仅对角）；每次 1 格/tick；`dispersion=0` | `[21 §精华4 | species.rs:193-234]`、`[20 §MovementPhase]` |
| 液体 Liquid | ① 下方可入 → 下落；② 否则按 `dispersion` 向左右各尝试 1..=dispersion 格（先近后远）；③ 密度置换：重液体（Lava）可把轻液体（Water/Oil）向上置换；④ 静止时保留"水位"倾向 | `Water dispersion=5`、`Oil=4`、`Lava=2`、`Acid=4`、`Mud=1`；黏度影响移动概率（`viscosity/255`） | `[20 §MovementPhase]`、`[21 §精华12]` |
| 气体 Gas | ① 若 `BUOYANT` 且上方可入 → 上升；② 否则随机横向/斜向扩散 1 格；③ 受粗格风速 `(vx,vy)` 平流（每 N tick 一次）；④ `life_ticks` 递减 | `Steam life=600`（60 s）、`Smoke life=200`、`Gas life=1200`；平流权重 1/4 | `[20 §Air.cpp:260-497]`、`[21 §精华6]` |
| 火/能量 | `Ember`：寿命 10–30 tick；每 tick 以 `flammable/255 × LUT(moist)` 概率点燃 4 邻可燃物；对邻格 `heat += 4`；遇水/冰/蒸汽熄灭；`Spark`：寿命 2–5 tick，点燃 `Gas/Oil` | `ember_life 20`、`spread_permille` 查表、`heat_nb 4`（与 04 一致） | `[04 §4.3]`、`[20 §FIRE.cpp]` |
| 风/压力对粒子 | 粒子每 tick 读所在粗格 `vx/vy`：`vx_particle = vx_particle * AirLoss + AirDrag * vx_field`；位置 += `Advection * vx_field`（整数化） | `AirLoss=0.92`、`AirDrag=0.04`、`Advection=0.25`（参考 TPT 的 `Simulation.cpp:2341-2367`，换算为 Q8） | `[20 §精华1]` |

> 关键点：**粉末/液体不依赖粗格场**（只做重力+密度交换），气体/烟/蒸汽/火花才读风场；这样 19 章的气压场成本只在有气体的活跃块上发生。

### 4.5 气压 / 空气速度场（粗格 `CELL=4`）

**裁决**：采用 Powder Toy 式**粗格可压缩欧拉近似**（3×3 高斯核 + 散度→压力→梯度→速度 + 远距平流 + 涡量约束），`CELL=4`（4×4 世界格 = 1 粗格单元）。512²→128²、1024²→256²、2048²→512²；只更新活跃块 + 1 圈边界。

```text
每 tick（活跃粗格块）:
  1) 3×3 高斯平滑 vx, vy（kernel[i+3j]=exp(-2(i²+j²)) 归一化；整数权重 [1,2,1;2,4,2;1,2,1]/16 可替代 [推断]）
  2) 散度 → 压力:  dp = vx[x-1]-vx[x+1] + vy[y-1]-vy[y+1]
                  p  = mix(edge_p, p, AIR_PLOSS) + dp * AIR_TSTEPP * 0.5
  3) 压力梯度 → 速度: dx = p[x-1]-p[x+1]; dy = p[y-1]-p[y+1]
                  v  = mix(edge_v, v, AIR_VLOSS); v += d * AIR_TSTEPV * 0.5
                  邻格 blocks_air → 对应分量清零
  4) 远距平流（advDistanceMult=0.7, AIR_VADV=0.3）: 把远处动量混入，遇 blocks_air 截断
  5) 涡量约束（vorticityCoeff=0.1）: 重建小尺度旋涡
  6) 双缓冲 swap
```

- **常量（来自 Powder Toy `SimulationConfig.h` / `Air.cpp`，`[20 §3.3]`）**：`AIR_TSTEPP=0.3`、`AIR_TSTEPV=0.4`、`AIR_VADV=0.3`、`AIR_VLOSS=0.999`、`AIR_PLOSS=0.9999`、`vorticityCoeff=0.1`、`advDistanceMult=0.7`、`ambientAirTemp=295.15 K`（≈22 °C）。落地时全部换算为整数/定点（Q12/Q8）并存 `gridphysics.ron`。
- **边界**：地图外为"开放边界"（`edge_p=0`、`edge_v=0`）；或按 03 的"外缘强制海"视为开放大气。不做环面（除非 style 明确要求；Powder Toy 有 `EDGE_LOOP` 环面，`[20 §亮点]`）。
- **与气候风场的耦合**：`AirField` 的初始/背景速度来自 `ClimateGrid.wind`（世界盛行风 × 风速），粗格场只算**局部扰动**（爆炸、蒸汽、龙卷风、风扇墙等）；无扰动时场在 ~20 tick 内衰减到背景值。这样"每 tick 全图解空气"被避免——背景风是解析值，不参与迭代。
- **预算**：活跃粗格单元上限 1024² ≤ 16k/tick、2048² ≤ 32k/tick（每单元约 30–50 整数运算 × 4 邻，约 0.2–0.4 ms）[推断，待实测]。

### 4.6 热传导与相变

- **每格温度**：`ElemChunk.temp: [i16; 1024]`（0.1 °C，范围 −3276.8..3276.7 °C，覆盖熔岩 1200 °C）；无元素格用粗格 `HeatField` 的环境温度。tile 的 `temp: i8`（°C）只在桥接时读写。
- **热传导**（参考 Powder Toy `TransitionPhase`：`HeatConduct/250` 概率触发 + 热容加权等温化，`[20 §3.4 | Simulation.cpp:2448-2506]`）：

```rust
// 每活跃元素格，对 4 邻（或 8 邻）：
fn conduct(a: &mut Cell, b: &mut Cell, defs: &[ElementDef], rng: &Rng) {
    let ca = defs[a.kind].heat_conduct as u32;
    if ca == 0 { return; }
    // 每 tick 以 ca/250 概率传导（低导热材料如石头/木头自然变慢）；或改为确定性整数：每 tick 传 ca 份之一
    if !rng.chance(ca, 250) { return; }
    let (ka, kb) = (defs[a.kind].heat_capacity as i32, defs[b.kind].heat_capacity as i32);
    let diff = (a.temp as i32) - (b.temp as i32);
    if diff == 0 { return; }
    // 热容加权：a 给 b 的热量 = diff * kb / (ka + kb) * rate（rate 默认 1/4）
    let q = diff * kb / (ka + kb) / 4;
    a.temp -= q as i16; b.temp += q as i16;
}
```

- **相变（4 阈值通用，参考 TPT `ElementDef` 的 `HighTemperature/LowTemperature/HighPressure/LowPressure`）**：每元素定义 `high_temp/high_target`、`low_temp/low_target`（可选压力阈值）；`transition_phase` 先比较温度再变类型（**变类型后本 tick 不再 update/移动**，与 TPT 语义一致，`[20 §2.3]`）。默认阈值表见 §5.4。
- **显热/潜热**：v1 不做潜热（简化）；相变时把 `temp` 设为目标元素的 `default_temp` 或保留原值（推荐保留，避免"融冰瞬间升温"的跳变）；爆炸/反应的热量用 `temp_delta`（0.1 °C 单位）加到邻格。
- **tile 级热源**：04 的 `Burns` 每 tick 对四邻 `heat += 4`（°C，稀疏表）与元素层的 `temp` 是两套单位——桥接时 `HeatSources` 的 °C 转 0.1 °C 加到相邻 `ElemChunk.temp`（只对存在元素的格）。

### 4.7 化学反应 / 相变表（数据化，禁止跨元素硬编码）

**被否**：Powder Toy 的 `FIRE.cpp/SPRK.cpp/Simulation.cpp` 内置大量跨元素特判，新增元素常需改多个文件（`[20 §避坑]`）。**采用**：`reactions.ron` 表 + 按 `(a, b)` 索引的稀疏表（`a<=b`，`HashMap<(u8,u8), SmallVec<Reaction>>` 或 64×64 定长表 4096 项 × 4 B = 16 KiB）：

```rust
pub struct Reaction {
    pub a: u8, pub b: u8,            // 元素 id（b 可为 0=任意邻格/自身）
    pub result_a: u8, pub result_b: u8,
    pub prob_permille: u16,          // 每 tick 触发概率
    pub temp_delta_cx10: i16,        // 反应放热/吸热（0.1 °C）
    pub consume_a: bool, pub consume_b: bool,
    pub needs_heat_c: i16,           // 低于此温度不反应（0.1 °C）
    pub tag: u8,                     // 用于账本/统计（如 ACID、BURN、EXPLODE）
}
```

**v1 反应表（示例 12 条）**：

| A | B | 结果 | 概率‰ | ΔT(0.1°C) | 说明 |
|---|---|---|---:|---:|---|
| Water | Lava | Stone + Steam | 1000 | −200 | 接触即凝固；水格变 Steam，Lava 变 Stone |
| Water | Ember | Steam + Empty | 800 | −50 | 灭火；Ember 消失 |
| Water | Ice | Ice（合并） | 200 | 0 | 结冰（低温时） |
| Steam | Ice/Snow | Water | 300 | +20 | 冷凝 |
| Acid | Stone | Empty + Acid | 100 | 0 | 腐蚀（Acid 有概率消耗） |
| Acid | Wood/Leaves | Ash + Acid | 150 | 0 | 腐蚀有机物 |
| Lava | Wood/Leaves/Oil | Ember + Smoke | 600 | +80 | 点燃 |
| Ember | Wood/Leaves/Oil | Ember + Smoke | 查表 | +40 | 蔓延（按 flammable） |
| Ember | Gas | Ember + Smoke | 500 | +100 | 点燃气体（爆炸可选） |
| Spark | Gas/Oil | Ember | 900 | +60 | 电火花点燃 |
| Salt | Water | Saltwater(可选) | 100 | 0 | v1 可省略（→ 04 的 BRACKISH） |
| Seed | Soil+Water | Wood/Leaves | 10 | 0 | 植物生长（P1） |

> 表必须通过 `validate()`：id 合法、`result_*` 合法、`prob_permille ≤ 1000`、`a/b` 不形成无限自催化（如 `a==result_a && b==result_b && temp_delta==0` 且概率 1000 的永动环 → 拒绝）。

### 4.8 CPU CA vs GPU BCA 取舍（证据表）

| 方案 | 代表项目与证据 | 优点 | 代价/边界 | 对自研的裁决 |
|---|---|---|---|---|
| **CPU 顺序 CA（单线程）** | 20-powder-toy：612×384、235k 粒子、195 元素；固定顺序 + RNG 入快照 + 差分撤销（`Simulation.cpp:2292-2409`、`SnapshotDelta.cpp:5-75`、`tpt-rand.cpp:10-24`）；21-sandspiel：300×300 CPU CA + 写戳 + 奇偶扫描（`crate/src/lib.rs:180-231`） | 确定性、可存档/撤销/回放、规则表达力强（顺序依赖可表达）、调试直观 | 全图每 tick 成本 O(n)；需要活跃集/分频；2048² 不能全图跑 | **采用为权威层**（v1）；活跃集 + 粗格场 + 预算封顶 |
| **CPU CA + GPU 流体（混合）** | 21-sandspiel：CPU CA + GPU 稳定流体，仅交换每格 4 B `Wind`（`fluid.js:544-868`、`velocityOut.glsl:8-15`）；GPU→CPU 回读用 PBO+fence（`fluid.js:801-814`） | 视觉流体质感好；CPU 逻辑不被拖慢 | 回读延迟/格式回退链；两套语义（CPU 风 vs GPU 风）；确定性仍被 `Math.random` 破坏（`crate/src/lib.rs:42`） | **可选视觉层**：仅当做"风/烟/水"高清视觉时，按 4 B/格接口接入，不参与裁决 |
| **GPU 块 CA（BCA）** | 22-sands-of-rust：2×2 块 + 4 相位步进网格 + 规则纹理（`rules.rs:14-61`、`compute.frag:46-122,124-226`） | 无写冲突、天然并行、WebGL1 可跑 | WebGL1 规则上限 ~255 条；浮点相等匹配不可靠；无回读/存档/实体耦合；CPU 参考实现已与 GPU 漂移（`field.rs:40-61`） | **不做权威**；仅可做"纯视觉落沙/熔岩"叠加层 |
| **全 GPU 粒子（CUDA/Compute）** | 24-alien：~50 内核固定顺序 + CUDA Graph 缓存；指针数组 + 堆 GC；`tick%3/%6/%100` 分频（`SimulationKernelsService.cu:83-233`、`GarbageCollectorKernels.cu:15-57`）；随机来自主机 `rand()` + 原子游标，两次运行不同（`CudaNumberGenerator.cuh:114-130`） | 百万级粒子、软体、神经网络演化 | 非可复现；GC 每 tick 主机同步（`cudaCheckIfCleanupIsNecessary`）；状态难存档/难查询；硬件门槛 | **不采用**（目标规模与玩法不匹配；反例价值大于借鉴） |

**裁决**：v1 **CPU 权威 CA**；GPU 只在 P2 以后作为"视觉增强"（可选 BCA 叠加或流体后处理），且必须：(a) 状态可从 CPU 重建（GPU 不持有唯一真相）；(b) 规则/相位/元素定义与 CPU 共用同一份 RON/生成代码（避免 22 的漂移）；(c) 任何影响玩法/存档的量不在 GPU。参考 `[22 §启示1]`："GPU BCA 只适合做视觉物理层，核心瓦片/生物/国家/历史留在 CPU 权威层"。

### 4.9 与气候 / 文明 / 渲染的耦合

- **气候**：`ClimateGrid` → `AirField` 背景风；`temp/moist` → 元素初始温度与蒸发/结冰阈值；季节 → 降雪（`Snow` 元素/tile `flags.SNOW`）、河面结冰（tile `state.ice`）；P1 天气 → 雨滴（`Water` 元素小股）/闪电（`Spark`）。
- **文明（05/06/07/08）**：
  - 火 → 05 的 `Cue::Fire`（已有）；06/07 的消防/扑打工单（04 §4.4 已有）；元素 `Smoke` 可给 05 的嗅觉/视觉 cue（P1）。
  - 熔岩/洪水（元素）→ 经 `WorldMap::edit` 改 tile（`SetWater/SetBiome/SetTree`），08 的聚落/农田受损走 `edit` 的 `EditLog`（不新增旁路）。
  - 神力：`Lava`/`Acid`/`Sand`/`Water` 笔刷写元素/ tile（统一 `CommandKind::SpawnElem` 或 `EditKind`）；成本/冷却由 11 的工具栏管。
  - 文明不直接读元素层；只读 tile 热层与事件（`FireStarted/FireOut/LakeFormed`）。
- **渲染（10）**：
  - 元素层渲染在 tile 层之上、精灵之下；`ElemChunk` 变化通过 `dirty` 位图/版本号通知（复用 03 §6 的 `dirty` 与 10 的脏块重建）；
  - 烟/蒸汽用半透明色 + 生命周期淡出；熔岩用自发光色（10 的 2D 光照可读 `EMITS_LIGHT` 标志）；
  - 不在渲染线程写元素；渲染只读快照（10 §1 原则）。
- **寻路（09）**：元素层**不直接**改 `PassGrid`；只有桥接改了 tile（`water/flags/state`）才触发 `chunk_revision` 失效；烟/蒸汽/酸不阻挡寻路（P1 可加 `Profile` 的 `hazard` 代价）。

### 4.10 每格字段与性能预算（19 章）

**字段**：

| 层 | 字段 | 类型 | 字节 | 说明 |
|---|---|---|---:|---|
| `ElemChunk`（暖层，稀疏） | `kind` | `[u8; 1024]` | 1 | 0 = Empty |
| | `aux` | `[u8; 1024]` | 1 | 生命/朝向/颜色变体/标志（按元素解释） |
| | `temp` | `[i16; 1024]` | 2 | 0.1 °C |
| | `moved` | `[u64; 16]` | 0.125 | 本 tick 已移动/已写位图（或 `u32` generation） |
| | 合计 | | **4.125 B/格**（仅分配块） | 32×32 块 = 4.125 KiB |
| `AirField`（冷层，粗格 `CELL=4`） | `vx, vy, p, temp` | `i16 × 4` | 8 | Q8 速度/压力/温度（0.1 °C） |
| | `hum, smoke` | `u8 × 2` | 2 | 湿度/烟浓度（可选） |
| | 合计 | | **10–12 B/粗格**（双缓冲 ×2） | 1024²：256²×12×2 ≈ 1.5 MiB |
| `HeatField`（可与 Air 合并） | 环境温度 | `i16` | 2 | 粗格环境热；与 `AirField.temp` 合并则省 2 B |

**性能预算（P95，初始值，M13 实测修订）**：

| 档位 | 单步总预算（13 §1.4） | 网格物理子预算 [推断] | 活跃元素格上限/tick | 活跃粗格单元上限/tick | 备注 |
|---|---:|---:|---:|---:|---|
| 512² | 2 ms | 0.25 ms | 32k（12%） | 8k | 全图 262k 格，典型元素 < 5% |
| 1024² | 4 ms | 0.5–0.6 ms | 64k（6%） | 16k | 与 13 §1.4 的 environment 0.30 ms 分开计或合并到 0.8–0.9 ms（见下） |
| 2048² | 8 ms | 1.5 ms | 128k（3%） | 32k | 超出上限的元素格延迟到下一 tick（按块轮转，保持确定性的"欠账队列"） |
| 压力档 2048² | 12 ms | 2.5 ms | 256k | 64k | 尽力档，允许降级 |

- **与 13 §1.4 的关系**：草案 13 的阶段分解（L44–57）没有"网格物理"阶段。**建议**：在阶段 2 `environment` 内拆出 `2a climate/fire/veg`（0.30 ms 不变）与 `2b grid_physics`（新增 0.5 ms），总单步 4 ms 改为 4.5 ms 或从 `planning`/`perception` 各借 0.25 ms；或把网格物理作为阶段 2.5（在 `environment` 后、`perception` 前，因元素会改变 tile 可见性）。R1 由 13 章 owner 裁决。
- **成本估算依据**：Powder Toy 235k 粒子在单线程 C++ 60 FPS（约 16 ms/帧）内完成全部更新（含渲染外逻辑），折算约 60–100 ns/粒子·步 [推断]；Rust SoA + 活跃集 + 无堆分配目标 10–20 ns/格·步 → 64k 格 ≈ 0.6–1.3 ms；因此 0.5–0.6 ms 需要"元素格只做必要阶段（静止格跳过）"与"场只算活跃块"两条同时成立 [推断，待实测]。
- **降级策略**：超过活跃上限时，按块轮转（`tick % n_blocks`）把剩余块推到下一 tick，记录 `elem_backlog`（类似 13 的"欠账可见"），不静默丢更新；确定性保持（轮转顺序固定）。

### 4.11 19 章建议目录（供 R1 起草）

```text
19 元素与网格物理（CA / 气压 / 热 / 化学）
  0 范围、铁律映射、与 03/04/09/10 的边界（双层权威 + 桥接规则）
  1 常量与每格预算（ElemChunk 4.125 B/格稀疏、AirField 粗格、活跃上限）
  2 元素注册表与 ElementDef 字段（v1 24 元素、目标 64、u8 上限 255）
  3 更新顺序（场→过渡→update→移动→桥接）、写戳/奇偶扫描/活跃集
  4 伪随机与确定性（hash(seed, Elem, cell, tick, salt)；salt 枚举；不依赖遍历序）
  5 粉末 / 液体 / 气体 / 火 的移动规则与参数
  6 气压与空气速度场（CELL=4，3×3 核，散度/梯度/平流/涡量，双缓冲，活跃块）
  7 热传导与相变（4 阈值、热容加权、相变后不再 update）
  8 化学反应表（Reaction、validate、禁止跨元素硬编码）
  9 CPU CA vs GPU BCA（证据、裁决、GPU 视觉层的接口与约束）
  10 与气候/文明/渲染/寻路的耦合（桥接、事件、dirty、寻路不读元素）
  11 性能预算与降级（512/1024/2048/压力档；活跃上限；欠账可见）
  12 存档与哈希（ElemChunk 稀疏段、AirField 是否入档、world_hash 清单）
  13 测试与验收（确定性、守恒、边界、基准、回归种子）
  14 前作/调研教训与"不照抄"清单
  15 读完必须能回答
```

---

## 5. 数据表与参数（可施工）

> 下列数值除标注来源外，均为草案默认值或按调研换算的**初始值**，应写入 `assets/worldgen.ron`、`assets/climate.ron`、`assets/biomes.ron`、`assets/gridphysics.ron`，由 M1/M6 实测调参；代码中不得出现魔法数（铁律 7）。

### 5.1 世界生成参数（`worldgen.ron`）

| 参数 | 默认 | 范围 | 说明/来源 |
|---|---|---|---|
| `land_permille` | Continent 520 / Watershed 580 / Archipelago 300 / Atoll 150 | 0–900 | 03 §1.2 |
| `north_c` / `south_c` | −12 / 34 °C | [−25,−5] / [28,40] | 03 §4.8 |
| `lapse_c_per_m` | 0.35 °C/m | 0.25–0.5 | 03 §4.8；D-01 |
| `sea_blend_dist` / `sea_blend` | 8 格 / 0.5 | 0–16 / 0–1 | 03 §4.8；D-08 |
| `temp_noise_amp` | 2.0 °C | 0–4 | 03 §4.8 |
| `talus_dm` | 24–28 dm | 16–40 | 03 §4.3（休止角） |
| `thermal_iters` | 8（6–12） | 4–16 | 03 §4.3 |
| `river_T_div` | 300（`T=(land/300).clamp(64,4096)`） | 200–600 | 03 §4.6；`gen_t` |
| `river_depth_dm` | [3, 8, 15]（Creek/Trunk/Great） | — | 03 §4.6 |
| `river_width` | [1, 2, 3] 格 | — | 03 §4.6 |
| `falls_drop_dm` | 20 dm（2 m） | 10–40 | 03 §4.6 |
| `pond_min_drop_dm` | 5 dm | 3–10 | 03 §4.6.1 |
| `lake_min_area` | `max(8, n/700)` | — | 03 §4.6.1 |
| `deep_sea_dm` | 40 dm | 20–60 | 03 §4.7 |
| `reef_max_water_dm` / `reef_min_temp_c` | 12 dm / 22 °C | — | 03 §4.7 |
| `beach_max_elev_dm` / `beach_min_temp_c` | 8 dm / 4 °C | — | 03 §4.7 |
| `wind` | `(dir: West, base_vapor: 200, refill: 40, rain_k: 12, lee_dry: 18, recover: 3)` | — | 04 §10.1；`sweep_line` |
| `converge_runs` | 8 | 4–16 | 04 §2.3 |
| `moist_base` / `n_m_amp` / `coast_bonus` / `river_bonus` | 110 / 90 / 60 / 50 | — | 03 §4.9 |
| `coast_dist_scale` / `river_dist_scale` | 24 / 6 格 | — | 03 §4.9 |
| `shadow_smooth` | [1,2,1]/4（仅生成期） | — | 03 §4.9 |
| `transition_jitter_t` / `_m` | 3.0 °C / 30 | — | 03 §4.11 |
| `transition_borrow_permille` | 300（0.3） | 0–1000 | 03 §4.11 |
| `ore_ridge_th` / `ore_min_elev_dm` / `ore_band` | 0.80 / 300 / 0.15 | — | 03 §4.12 |
| `tree_density` | 雨林 .45 / 针叶 .36 / 阔叶 .32 / 疏林 .22 / 高原 .09 / 稀树 .07 / 草原 .05 / 苔原 .03 | 0–1 | 03 §4.12 |
| `rehydro_radius` / `rehydro_max_radius` | 24 / 128 格 | 12–64 / 64–256 | 03 §7.4；§2.5 |
| `rehydro_budget_ms` / `rehydro_frame_cells` | 2 ms / 256 格 | — | 03 §7.4 |
| `gen_version` | 1 | u32 | 新增 |

### 5.2 气候参数（`climate.ron`）

| 参数 | 默认 | 说明 |
|---|---|---|
| `seasons` | 春 start 0 / +0 °C / flow 1.2；夏 100 / +7 / 0.8；秋 200 / −3 / 1.0；冬 300 / −12 / 0.6（`flow` 存千分比 1200/800/1000/600） | 04 §10.1、§1.1 |
| `season_amp_permille` | 1000（v1 全图） | 可 P1 按纬度 `0.4+0.6|lat|` |
| `ice.freeze_c / thaw_c / river_freeze_c` | −2 / +3 / −4 °C | 04 §3.3 |
| `ice.thin_seasons / thick_seasons / thin_break_permille` | 1 / 2 / 50 | 04 §3.3 |
| `ice.deep_warmth / shallow_warmth` | 6 / 3 °C | 04 §3.3 |
| `climate_cell` | `clamp(size/4, 128, 256)` | §3.4 |
| `npp_period_ticks` | 100（每季） | §3.7 |
| `drought_seasons` / `drought_moist` | 2 / 60 | §3.7（初始值） |
| `fire_danger_threshold` | 600（0–1000） | §3.7（初始值） |

### 5.3 生态与火参数（`biomes.ron` / `eco.ron`）

| 参数 | 默认 | 来源 |
|---|---|---|
| `fire.base_spread_permille` | 80（0.08） | 04 §10.1 |
| `fire.wind_down / side / up` | 3.0 / 1.0 / 0.3（整数 30/10/3 除 10） | 04 §10.1 |
| `fire.diag` | 0.7（7/10） | 04 §10.1 |
| `fire.heat_nb / dry_nb` | 4 / 6 | 04 §10.1 |
| `fire.burn_rate` | 10 | 04 §10.1 |
| `fire.rain_extinguish_permille` | 500 | 04 §10.1 |
| `veg.tick_period / grazed_decay / degrade_seasons / hysteresis` | 10 / 1 / 2 / 20 | 04 §10.1 |
| `veg.regen`（示例） | 针叶 6、草甸 12 | 04 §10.2 |
| `seed_bank` | 雨林 .35 / 阔叶 .45 / 针叶 .60 / 疏林 .70 / 草甸 1.0 / 草原 .95 / 苔原 .80 / 沙漠 .50 / 湿地 .90 | 04 §4.1 |
| `years_to_mature` | 雨林 3 / 阔叶 4 / 针叶 5 / 疏林 3 / 草甸 1 / 草原 1 / 苔原 2 / 沙漠 5 / 湿地 1 | 04 §4.1 |
| `grazed_add` | 96 | 04 §5.2 |
| `density_score` 权重 | 0–2 格 3；3–5 格 2；其余 1；阈值 24 | 04 §7.3 |
| `capacity.per_cell`（示例） | 狼 0.004 | 04 §10.3 |
| `species.habitat_weights` | 示例 `moist (40,180), temp (−30,30), veg (0,120), depth (0,0)` | 04 §10.3 |
| `pft_base`（每群系 4 权重） | 例如 阔叶林 [灌木 10, 草 30, 针叶 10, 阔叶 50] | 新增（派生，§3.6） |

### 5.4 网格物理参数（`gridphysics.ron`）

| 参数 | 默认 | 来源/说明 |
|---|---|---|
| `field_cell` | 4（世界格/粗格） | TPT `CELL=4`；2048² 可改 8 |
| `air.tstepp / tstepv / vadv` | 0.3 / 0.4 / 0.3 | TPT `AIR_TSTEPP/TSTEPV/VADV` |
| `air.vloss / ploss` | 0.999 / 0.9999 | TPT `AIR_VLOSS/PLOSS` |
| `air.vorticity` | 0.1 | TPT `vorticityCoeff` |
| `air.adv_distance` | 0.7 | TPT `advDistanceMult` |
| `air.ambient_c` | 22 °C（295.15 K） | TPT `ambientAirTemp` |
| `air.gauss_kernel` | `[1,2,1;2,4,2;1,2,1]/16` | 替代 `exp(-2(i²+j²))`（整数化）[推断] |
| `heat.conduct_den` | 250 | TPT `HeatConduct/250` |
| `heat.default_conduct` | 128 | TPT 默认 |
| `heat.rate_div` | 4 | 热容加权后的传导率（初始） |
| `phase.water_freeze / boil` | 0 / 100 °C | 物理值；`Water`→`Ice`/`Steam` |
| `phase.ice_melt` | 0 °C | `Ice`→`Water` |
| `phase.lava_solidify` | 700 °C | `Lava`→`Stone` |
| `phase.steam_condense` | 100 °C | `Steam`→`Water` |
| `phase.oil_ignite` | 250 °C | `Oil`→`Ember` |
| `phase.wood_ignite` | 300 °C | `Wood`→`Ember`/`Ash` |
| `elem_max_life` | Steam 600 / Smoke 200 / Gas 1200 / Ember 20 / Spark 4 tick | 初始值 |
| `water.merge_threshold` | 32（元素层水量→并入 tile） | 桥接阈值（初始） |
| `active_cap` | 512² 32k / 1024² 64k / 2048² 128k 元素格/tick | §4.10 [推断] |
| `field_active_cap` | 512² 8k / 1024² 16k / 2048² 32k 粗格单元/tick | §4.10 [推断] |
| `elem_count` | v1 24 / 目标 64 / 上限 255 | §4.2 |

### 5.5 数据结构定义（Rust 草案）

```rust
// ---------- wb_world::chunk（03/04 共用，唯一 owner） ----------
pub const CHUNK: usize = 32;
pub const CHUNK_CELLS: usize = CHUNK * CHUNK; // 1024

#[repr(C)]
pub struct CellFields {                    // 16 B/格（SoA 的"行"视图，真正存储按字段分数组）
    pub biome: u8, pub elev: i16, pub water: u8, pub moist: u8, pub temp: i8,
    pub veg: u8, pub tree: u8, pub owner: u32, pub flags: u8, pub flow_dir: u8,
    pub resource: u8, pub state: u8,
}
const _: () = assert!(core::mem::size_of::<CellFields>() == 16);

pub struct ChunkHot {                      // 16 KiB/块
    pub biome: [u8; CHUNK_CELLS], pub elev: [i16; CHUNK_CELLS], pub water: [u8; CHUNK_CELLS],
    pub moist: [u8; CHUNK_CELLS], pub temp: [i8; CHUNK_CELLS], pub veg: [u8; CHUNK_CELLS],
    pub tree: [u8; CHUNK_CELLS], pub owner: [u32; CHUNK_CELLS], pub flags: [u8; CHUNK_CELLS],
    pub flow_dir: [u8; CHUNK_CELLS], pub resource: [u8; CHUNK_CELLS], pub state: [u8; CHUNK_CELLS],
}
pub struct ChunkWarm {                     // 暖层：按需分配（稀疏）
    pub grazed: Option<Box<[u8; CHUNK_CELLS]>>,
    pub recover: Option<Box<[u8; CHUNK_CELLS]>>,
    pub elem: Option<Box<ElemChunk>>,
    pub territory: Option<Box<TerritoryChunk>>,   // settlement_owner u32 + dist u8（dist 派生）
}
pub struct Chunk {
    pub hot: ChunkHot, pub warm: ChunkWarm,
    pub revision: u64, pub dirty: [u64; 16], pub active: bool, pub last_tick: u64,
}

// ---------- 字段注册表（00/03 维护；编译期/测试校验） ----------
pub struct FieldDef {
    pub name: &'static str, pub ty: &'static str, pub bits: u16, pub bytes: u16,
    pub layer: Layer,            // Hot | Warm | Cold | Derived
    pub adjudicates: bool, pub renders: bool, pub saved: bool, pub hashed: bool,
    pub owner: &'static str,     // "03" | "04" | "08" | "19" | "00"
}
pub const FIELDS: &[FieldDef] = &[ /* §1.1.2 的 12 行 + §1.1.3 的暖层 */ ];

// ---------- 水文/气候 ----------
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiverClass { None = 0, Creek = 1, Trunk = 2, Great = 3, Mega = 4 }
pub fn river_class(flow_dir: u8, gen_t: u32) -> RiverClass {
    let f = 1u32 << (flow_dir & 0x1F);
    if f < gen_t { RiverClass::None } else if f < 3 * gen_t { RiverClass::Creek }
    else if f < 9 * gen_t { RiverClass::Trunk } else if f < 27 * gen_t { RiverClass::Great }
    else { RiverClass::Mega }
}
pub struct ClimateGrid { pub c: u32, pub cell_shift: u32, pub temp_sea: Vec<i8>, pub precip: Vec<u8>,
    pub humidity: Vec<u8>, pub wind_dir: Vec<u8>, pub wind_speed: Vec<u8>, pub season_amp: Vec<u8>, pub npp: Vec<u16> }
pub struct WorldHeader { pub gen_version: u32, pub seed: u64, pub size: u32, pub style: u8,
    pub sea_level_dm: i16, pub land_permille: u16, pub wind_dir: u8, pub data_hash: u64, pub content_hash: u64 }

// ---------- 世界生成子种子 ----------
#[repr(u8)]
pub enum StageSeed { Mask = 0, Detail = 1, Erosion = 2, HydroErosion = 3, Flood = 4, Flux = 5, Rivers = 6,
    Coast = 7, Climate = 8, Moist = 9, Biome = 10, Transition = 11, Resource = 12, Fresh = 13, Sites = 14, Roads = 15 }
pub struct StageSeeds([u64; 32]);

// ---------- 网格物理（19） ----------
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ElemKind { Empty = 0, Stone, Wall, Ice, Snow, Wood, Leaves, Ash, Sand, Soil, Gravel, Salt, Seed,
    Water, Lava, Oil, Acid, Mud, Steam, Smoke, Gas, Ember, Spark, Magic /* ... 255 */ }
pub struct ElemChunk {
    pub kind: [u8; CHUNK_CELLS], pub aux: [u8; CHUNK_CELLS], pub temp_cx10: [i16; CHUNK_CELLS],
    pub moved: [u64; 16],
}
pub struct AirField { pub w: u32, pub h: u32, pub vx: Vec<i16>, pub vy: Vec<i16>, pub p: Vec<i16>,
    pub temp_cx10: Vec<i16>, pub smoke: Vec<u8>, pub scratch: Vec<i16> /* 双缓冲 swap */ }
pub struct Reaction { pub a: u8, pub b: u8, pub result_a: u8, pub result_b: u8, pub prob_permille: u16,
    pub temp_delta_cx10: i16, pub consume_a: bool, pub consume_b: bool, pub needs_heat_cx10: i16, pub tag: u8 }
```

### 5.6 伪代码与公式

**(1) 生成期 `StageSeeds` 派生**

```rust
fn derive_stage_seeds(seed: u64) -> StageSeeds {
    let mut s = StageSeeds([0; 32]);
    for i in 0..32 { s.0[i] = stream(seed, SystemId::WorldGen, 0, 0, i as u64).next_u64(); }
    s
}
```

**(2) 统一雨影扫描（04 §2.3 的整数/定点版）**

```rust
pub fn sweep_line(vapor0: i32, elev: &[i16], is_sea: &[bool], old: Option<&[i8]>, out: &mut [i8], p: &Wind) -> u32 {
    let (mut vapor, mut prev, mut conv) = (p.base_vapor as i32, 0i32, 0u32);
    for i in 0..elev.len() {
        let e = elev[i] as i32;
        if is_sea[i] { vapor = (vapor + p.refill as i32).min(255); }
        let rise = e - prev;
        let raw = if rise > 0 {
            let rain = ((vapor * rise * p.rain_k as i32) / 1000).min(vapor);
            vapor -= rain; rain.min(127)
        } else if rise < 0 { -((-rise * p.lee_dry as i32) / 100).min(127) } else { 0 };
        if !is_sea[i] { vapor = (vapor + p.recover as i32).min(255); }
        let new = raw.clamp(-128, 127) as i8;
        out[i] = new;
        conv = if old.map_or(false, |o| o[i] == new) { conv + 1 } else { 0 };
        if old.is_some() && conv >= CONVERGE_RUNS { return i as u32; }
        prev = e;
    }
    elev.len() as u32
}
```

**(3) 粗格气候采样 + 温度**

```rust
fn sample_bilinear(grid: &ClimateGrid, size: u32, x: u32, y: u32) -> (i8, u8, u8, u8, u8) {
    let fx = (x as f32 + 0.5) / grid.cell_shift as f32 - 0.5;
    let fy = (y as f32 + 0.5) / grid.cell_shift as f32 - 0.5;
    // 4 邻双线性；越界 clamp；返回 (temp_sea, precip, humidity, wind_dir, season_amp)
}
fn cell_temp(grid: &ClimateGrid, p: &TempParams, x: u32, y: u32, elev_dm: i16, noise: f64) -> i8 {
    let (sea, ..) = sample_bilinear(grid, grid.c, x, y);
    (sea as f64 + noise - p.lapse_c_per_m * (elev_dm as f64 / 10.0)).round().clamp(-60.0, 60.0) as i8
}
```

**(4) CA tick 顺序**（见 §4.3；关键不变量：`transition_phase` 变类型后本 tick 跳过 `update`/`move`；`moved` 位图每 tick 清零；随机只来自 `(x,y,tick,salt)`）。

**(5) 热传导（热容加权整数）**

```rust
fn conduct_pair(ta: i16, ca: u16, tb: i16, cb: u16) -> (i16, i16) {
    let diff = ta as i32 - tb as i32;
    if diff == 0 { return (ta, tb); }
    let (ka, kb) = (ca as i32, cb as i32);
    let q = (diff * kb / (ka + kb)) / 4;           // /4 = 每 tick 传导率
    ((ta as i32 - q) as i16, (tb as i32 + q) as i16)
}
```

**(6) 火蔓延概率（04 §4.3 的整数化）**

```rust
// SPREAD_LUT[f] = round(1000 * 0.08 * (f/255)^1.5)，f=0..255，上限 80
fn spread_permille(fuel: u8, moist: u8, grazed: u8, wind_f_x10: u16, diag_x10: u16, lut: &[u16; 256]) -> u32 {
    let base = lut[fuel as usize] as u32;                  // 0..80
    let p = base * wind_f_x10 as u32 / 10 * diag_x10 as u32 / 10;
    let p = p * (255 - moist as u32) / 255;
    let p = p * (512 - grazed as u32) / 512;
    p
}
// 调用：if chance(seed, SystemId::Fire, hash3(x, y, k), tick, SPREAD_SALT, p) { pending.push(nb); }
```

**(7) 承载力 Q10（见 §3.7）与 NPP 查表（`npp_lut`：温度 64 档 × 降水 32 档 → u16，由 `eco.ron` 生成）。**

---

## 6. 验证与测试

### 6.1 逻辑/不变量测试用例

| 编号 | 测试 | 构造 | 断言 |
|---|---|---|---|
| T-WG-01 | 注册表尺寸 | 编译期/单测 | `size_of::<CellFields>() == 16`；`FIELDS` 的 Hot 字节和 = 16；无重复字段名；每个 Hot 字段 `owner` 合法 |
| T-WG-02 | 同种子跨线程哈希 | 1024² × 4 style × 种子 {0,111,3271}，`--threads 1` vs 8 | `content_hash` 相同；`GenStats` 逐字段相同 |
| T-WG-03 | 生成金值 | 1024² Watershed seed 3271 | `content_hash`、`land_cells`、`river_cells`、`biome_cells` 入仓对比（`gen_golden.json`） |
| T-WG-04 | 河流连通/无环 | 每 style × 3 种子 | 每个 RIVER 沿 `flow_dir` 高 3 位 ≤ n 步到海或 `LAKE_OUTLET`；无环 |
| T-WG-05 | 无孤立积水 | 同上 | 每个 `water > 0` 格要么连通海、要么属湖/塘且有 `LAKE_OUTLET` |
| T-WG-06 | `flow_dir` 等级与 `RiverClass` | 构造 flux 序列 | `T=1833` 时 `flux=1832→None, 1833→Creek, 5499→Trunk, 16497→Great, 49491→Mega`；`flux_est` 与 `1<<level` 一致 |
| T-WG-07 | 生境计数 | 统计 `biomes.ron` 规则 | 26 条规则 = 16 陆地 + 10 水体/冰；每个 `BiomeId` 至少 1 条可达；`GenStats.biome_cells` 求和 = n |
| T-WG-08 | 陆地占比 | 4 style × 5 种子 | 与 `land_target` 偏差 ≤ 3% |
| T-WG-09 | 雨影形成/拆山 | 平地西侧抬 20 格山脊 | 东坡 `moist ≤ 西坡 − 40`；拆后 ±1 回到原值；`shadow` 归 0 |
| T-WG-10 | 雨影编辑局部性 | 山脊中段拆 3 格缺口 | 只有缺口及下风带变湿；扫描行数 ≤ 3；收敛步数 ≤ W |
| T-WG-11 | 堵河成湖 | 1024² seed 3271 堵一条 Trunk 河 | 堵点上方形成 `LAKE`；面积随上游 `flux` 单调增；`hydro=true`；≤ 2 ms（小编辑） |
| T-WG-12 | 修桥湖消 | 移除堵点 | 湖消失、`water/flow_dir/flags` 回到原值（±1） |
| T-WG-13 | `rehydro` 溢出升级 | 在边界附近堵大河 | 半径自动 24→48→96；结果与全图重算逐格一致（同种子） |
| T-WG-14 | 粗格气候 vs 全分辨率 | 1024² seed 3271 | `temp` 差 ≤ 2 °C、`moist` 差 ≤ 8（0–255）占 99% 格；`NPP` 非负且季节变化 |
| T-WG-15 | 温度直减率 | 同一 (x,y) 抬升 100 m | `base_temp` 降 35 °C（±1）；`lapse_c_per_m` 唯一来源（改 RON 即生效） |
| T-WG-16 | 确定性（裁决） | 构造火蔓延/承载量/需求用例 | 所有裁决路径无 `f32`（代码审查 + 断言）；`world_hash` 不含派生缓存 |
| T-WG-17 | `DeathCause`/账本 | 与 06 统一枚举 | 人类/动物死亡都走唯一 `kill`；`Ledger` 11 项与 06 八类映射表完整 |
| T-WG-18 | 元素层确定性 | 同种子、不同活跃集遍历顺序（打乱块顺序）/线程 | `world_hash` 相同；`ElemChunk` 逐字节相同 |
| T-WG-19 | 元素反应守恒 | 水+熔岩、酸+石、火+木 | 元素计数/质量账本（`kind` 计数 + `aux` 生命）守恒；`Steam`/`Stone` 数量符合反应表 |
| T-WG-20 | 火不穿角 | 两块山岩夹住的对角 | 斜角传播被 `corner_passable` 阻止（04 §4.3） |
| T-WG-21 | 空气场零源稳态 | 无元素/无扰动 | 活跃块 0 时 `AirField` 保持背景风；压力/速度残差 < 1（Q8） |
| T-WG-22 | 热传导收敛 | 100 °C 与 0 °C 两格相邻 | 差值单调减小并趋于 0；无越界（i16 不溢出） |
| T-WG-23 | 相变不重复处理 | 水→冰→水单 tick | 变类型后本 tick 不再 update/move；下一 tick 正常 |
| T-WG-24 | 桥接唯一入口 | 元素酸溶解树 | 只经 `WorldMap::edit`；`revision` 增加、`dirty` 置位、`EditLog` 有记录 |
| T-WG-25 | 存档往返 | 含元素/暖层/气候网格 | 读档后 `world_hash` 相同；`AirField` 由元素重建一致（容差 0） |
| T-WG-26 | 分频注册表 | 读取 13 §5 表 | 周期与 §3.9 一致；改周期入 `data_hash` |

### 6.2 基准项（`wb_headless bench-*`）

| 基准 | 配置 | 目标（初始） |
|---|---|---|
| `bench-gen` | 512/1024/2048 × 1/8 线程 × 5 次 | 1024² 串行 ≤ 300 ms、8 线程 ≤ 100 ms；输出 `GenStats.ms_by_step` |
| `bench-gen-steps` | 1024² 每步耗时 | 与 §2.1 表偏差 ≤ 50%（记录，不硬卡） |
| `bench-step` | 1024² 2000 具名 + 2 万抽象，10×/25× | 单步 P95 ≤ 4 ms；其中 grid physics ≤ 0.6 ms |
| `bench-elem` | 1024² 活跃元素 64k + 粗格场 16k | P95 ≤ 0.6 ms；`elem_backlog == 0` |
| `bench-elem-2048` | 2048² 128k + 32k | P95 ≤ 1.5 ms |
| `bench-rehydro` | 堵 Trunk 河（1024²） | 同步 ≤ 2 ms（半径 24）；分帧 ≤ 20 tick 完成 |
| `bench-sweep` | 1024² 全图 sweep | ≤ 8 ms；编辑单行 ≤ 0.05 ms |
| `bench-climate-grid` | 256² 重建 + NPP | ≤ 2 ms |
| `bench-elem-mem` | 1024² 10% 块分配 ElemChunk | 内存增量 ≤ 0.5 MiB |

### 6.3 回归种子

| 种子 | 尺寸/style | 用途 |
|---|---|---|
| 3271 | 1024² Watershed | 主验收（03 §9.3、04 §11） |
| 135 | 512² Continent | 生态长跑（25 年无城镇） |
| 0 / 111 / 3271 | 4 style | 生成矩阵 |
| 4096 | 1024² Archipelago | 岛链/礁/浅海 |
| 8191 | 2048² Continent | 大图性能与粗格气候 |
| 12345 | 512² Atoll | 无火山/高山/高原的退化路径 |
| 7 | 512² Watershed | 小图边界/环面测试 |

### 6.4 CI 门禁

1. `cargo test -p wb_world`（T-WG-01…17）+ `wb_sim`（18–24）+ `wb_save`（25）。
2. `bench-gen --size 1024 --threads 1,8` 超预算即失败（与 13 的达标规则一致）。
3. `content_hash` 金值（T-WG-03）与 `gen_golden.json` 对比；改生成算法必须同时改 `gen_version` 并在 PR 说明。
4. `world_hash` 跨线程/跨块序一致性（T-WG-18）。
5. 数据 lint：`biomes.ron`/`gridphysics.ron`/`reactions.ron` 的 `validate()`（ID 合法、概率 ≤ 1000、无永动环、优先级唯一、兜底存在）。
6. 无头场景回归：`gen`、`rehydro`、`elem-fire`、`elem-water-lava`、`climate-season` 五个脚本（每个含种子/命令序列/期望 JSON）。

---

## 7. 对 03 / 04 / 19 章的逐节修改建议（WG-01…WG-45）

### 7.1 `03-世界生成与地形.md`

| 编号 | 章节/位置 | 现状 | 建议 | 依据 |
|---|---|---|---|---|
| WG-01 | §2.1 每格预算（L59–70） | 12 字段 + `flags/flow_dir/resource/rsv` = 16 B | 改为 §1.1.2 的 12 字段 + `state` 替换 `rsv`；附字段注册表引用；删"任何新增字段挤掉 rsv"改为"先改注册表" | C-01、C-07 |
| WG-02 | §2.1 / §6 `Chunk`（L456–463） | 无 `state`；含 `rsv` | 同步为 `ChunkHot/ChunkWarm` 结构；`rsv` 删除；`state` 加入 | C-01 |
| WG-03 | §2.3 `flags`（L86–96） | bit2 ICE、bit4 FIRE | 改 bit2 SNOW、bit4 预留；ICE/FIRE 迁 `state`；09/10 改访问器 | D-06 |
| WG-04 | §2.3 `flow_dir`（L98） | 低 5 位 `ilog2(flux)` | 保留；新增 `RiverClass` 派生与阈值表（§1.3.1） | C-03 |
| WG-05 | §3 管线总览（L102–108） | 15 步、无子种子表 | 改为 §2.1 的 17 步步骤表（含子种子槽、预算、可并行性、单测点）；`GenStats.ms_by_step: [u32; 17]` | C05/C06 |
| WG-06 | §3.1 确定性噪声（L110–134） | 允许 `f64` 四则 + `sqrt` | 保留；补"`StageSeeds` 冻结表 + `gen_version`"；把 `salt` 派生改为 `stream(seed, WorldGen, 0, 0, slot)` | §2.4 |
| WG-07 | §4.8 温度（L320–333） | `lapse=0.35` 但 04 写 6.5 °C/100 m | 参数改名 `lapse_c_per_m` 并在 `worldgen.ron` 单源；文档注明"压缩高程等效"；删 `sea_dist` 与 04 重复表述 | D-01、D-08 |
| WG-08 | §4.9 湿度/雨影（L335–353） | 自带亏缺算法 | 改为调用 `wb_world::climate::sweep_line`（04 的模型）；只保留 `moist_base + bonuses − shadow_s` 合成与 3 行平滑；补 `old_shadow` 编辑接口 | D-03、D-04 |
| WG-09 | §4.10 生境表（L355–388） | 26 条规则、标题"23 种" | 计数改为"26 条规则 = 16 陆地 + 10 水体/冰"；`estuary` 注明归浅海；与 01 W2 的 18 项做映射表 | C-21、D-05 |
| WG-10 | §4.14 哈希（L430–437） | 不含 `state`/`gen_version` | 加入 `state` 与 `gen_version`；列出不参与哈希的派生项 | §2.4 |
| WG-11 | §5 大图策略（L440–450） | 仅全分辨率 | 增加 `ClimateGrid`（128/256²）与 2048² 的切换条件；预算表加"粗格气候"一行 | §3.4 |
| WG-12 | §6 分块存储（L452–468） | `Chunk` 含 `rsv`、`dirty` | 改为 `ChunkHot/ChunkWarm`；暖层 `grazed/recover/elem/territory` 说明；`dirty` 语义保留 | §1.1 |
| WG-13 | §7.3 派生量重算（L513–533） | 无 `state`/`grazed` | 补 `state` 变更（火/冰/演替）的消费者：09 通行、10 渲染、04 生态 | §1.1 |
| WG-14 | §7.4 `rehydro`（L535–550） | 固定半径 24、单次预算 2 ms | 改自适应半径（24→48→96→128→全图）+ 溢出检测 + 分帧 `HydroJob` + 验收（§2.5） | §2.5 |
| WG-15 | §8 前作教训表（L552–562） | 无"生境计数/雨影单一实现" | 追加 D-03/D-05 两行 | — |
| WG-16 | §9 测试（L566–592） | 23 种占比、堵河/修桥 | 改为 26 规则统计；新增 T-WG-06/07/13/14/15；命令加 `bench-gen-steps` | §6 |

### 7.2 `04-气候与生态.md`

| 编号 | 章节/位置 | 现状 | 建议 | 依据 |
|---|---|---|---|---|
| WG-17 | §1.2 每格预算（L35–49） | 再加 4 B 称"合计 16 B" | 改为"引用 03 注册表"：`state` 并入热层，`grazed/recover` 暖层，`shadow` 派生；删除 `river_flow` 表 | C-01 |
| WG-18 | §1.1 时间与季节（L25–33） | 四季偏移、100 tick 切换 | 保留；补 `season_amp_permille`；`temp` 不写回、用 `temp_at` 查询（§3.4） | §3.1 |
| WG-19 | §2.1 温度（L54–65） | "每 100 m 降 6.5 °C"、`t×0.6+sea×0.4` | 改引用 `temperature()` 与 `lapse_c_per_m`；`sea` 缓和统一；`heat(c)` 改读 `HeatSources` + 元素层 | D-01、D-08 |
| WG-20 | §2.2 湿度（L67–69） | `biome.base_moist + shadow + ...` | 改 `moist_base + bonuses − shadow`；删 `biome.base_moist` | D-04 |
| WG-21 | §2.3 雨影（L71–116） | 自带 `sweep_line` | 保留为唯一实现并移入 `wb_world::climate::sweep`；03 §4.9 调用它；补 `old_shadow` 参数与收敛测试 | D-03 |
| WG-22 | §2.4 风场（L118–120） | `hash(seed,"wind")` 四选一 | 改 `worldgen.ron`/`climate.ron` 的 `wind.dir`（默认 West），入 `WorldHeader`；块摆动只影响火/气味 | C-03 |
| WG-23 | §2.5 活跃块与分频（L122–130） | 活跃/半活跃/休眠 | 补 `§3.9` 的分频注册表行（网格物理、粗格气候、NPP、生态事件） | C-11 |
| WG-24 | §2.6 季节（L132–134） | 查表写 `temp` | 改为只写 `flags.SNOW`/冰态；`temp` 用 `temp_at` 查询；发 `SeasonChanged` 给 05/10 | §3.4 |
| WG-25 | §3.1 水深（L138–151） | `f32` 乘 `flow` | 改 `u16` 千分比整数（`(base*flow_permille+500)/1000`） | C-02 |
| WG-26 | §3.2 河流流量（L153–155） | `flow 0–4`、400 tick −1 | 删旧规则；消费 `flow_dir` + `RiverClass`；运行时只做游泳/航行/结冰修正；编辑走 `rehydro` | C-03、D-07 |
| WG-27 | §3.3 冰封（L157–168） | `state` 位 2–3、`flags.ICE` | 按 §1.1.6 位布局；`flags.ICE` 删除；`depth` 用整数 | D-06 |
| WG-28 | §4.3 火蔓延（L203–231） | `powf(1.5)`、`f32`、`u01` | 改 `SPREAD_LUT` + 千分比 `chance`（§5.6(6)）；斜角规则保留 | C-02 |
| WG-29 | §4.5 留种恢复（L244–253） | `recover = years_to_mature×4`（最大 20） | `recover` 入暖层 `u8`；`state[7:4]` 放 `stage`；补 `stage` 状态机（§3.6） | D-02 |
| WG-30 | §6.2 `DeathCause`/`Ledger`（L296–368） | 7 类死因 | 与 06 合并为总枚举（建议并集 + `Person/Agent` 兼容层）；`Ledger` 11 项映射 06 八类；`kill` 唯一入口 | C-15 |
| WG-31 | §7.2 承载力（L378–392） | `f32` 乘积 + `ceil` | 改 Q10 整数 + `range_fit` 查表；`CapacityCache` 键加 `env_version` | C-02、§3.7 |
| WG-32 | §9 物种清单（L432–478） | 40 种 | 保留首批 40；标注"目标 300–500（三批）"；补 `pft`/`holdridge_band` 派生字段说明 | GAP-02 |
| WG-33 | §10 数据表（L481–534） | `climate.ron`/`biome.ron` | 删 `base_moist`；`flow` 改千分比；`fire` 加 `spread_lut`；新增 `eco_events.ron`（§3.7）；`biomes.ron` 加 `pft_base` | §5.2–5.3 |
| WG-34 | §11 长跑测试（L536–573） | 每年列 | 加 `elem_backlog`、`hydro_full_count`、`coarse_climate_diff` 列；新增 §6.1 用例 | §6 |

### 7.3 `19-元素与网格物理(CA/气压/热/化学).md`（新增）

| 编号 | 建议 | 内容 |
|---|---|---|
| WG-35a | 章节定位与边界 | 按 §4.1 写"双层权威 + 桥接规则"；明确元素层不替代 04 的水/火/冰 |
| WG-35b | 元素表 | v1 24 元素 + `ElementDef` 字段表 + 状态机（§4.2）；目标 64、上限 255；RON 校验 |
| WG-35c | 更新顺序与确定性 | §4.3 的 5 阶段 + 活跃集 + `moved` 位图 + 奇偶扫描 + 位置哈希随机；新增 `SystemId::Elem/Air/Heat` |
| WG-35d | 粉末/液体/气体/火 | §4.4 规则表 + 参数；与 04 的 `Burns` 分工（`Ember` 只做火苗/热源） |
| WG-35e | 空气场/热场 | §4.5–4.6：`CELL=4` 粗格、3×3 核、散度/梯度/平流/涡量、双缓冲、活跃块、背景风来自 `ClimateGrid` |
| WG-35f | 反应/相变 | §4.7 `Reaction` 表 + `validate()`；禁止跨元素硬编码（TPT 反面） |
| WG-35g | CPU vs GPU | §4.8 证据表 + 裁决；GPU 仅可选视觉层，规则/相位与 CPU 同源 |
| WG-35h | 耦合 | §4.9：气候/文明/渲染/寻路；元素不直接改 tile，必须走 `WorldMap::edit` 或桥接 |
| WG-35i | 预算/降级 | §4.10：`ElemChunk` 4.125 B/格稀疏、`AirField` 粗格、活跃上限、`elem_backlog` 可见；13 §1.4 增 `2b grid_physics` |
| WG-35j | 存档/哈希/测试 | `ElemChunk` 稀疏段入档；`AirField` 不入档（重建）；`world_hash` 含元素层；§6 的 T-WG-18…25 |

### 7.4 跨章（00 / 02 / 09 / 12 / 13）

| 编号 | 章节 | 建议 |
|---|---|---|
| WG-36 | 00 §2.1 字段注册表 | 收录 §1.1.2–1.1.4 的表；新增"每格 16 B 热层 + 暖/冷/派生三层"规则；常量表补 `lapse_c_per_m`、`gen_version`、`field_cell` |
| WG-37 | 02 §3.4 `Chunk`（L119–139） | 改为引用 03 的 `ChunkHot/ChunkWarm`；删 `rsv`；`Chunk` 13 B 的描述更新为 16 B 热层 + 暖层指针 |
| WG-38 | 02 §5 / 12 D1 确定性 | 措辞改为"同构建同平台同线程数逐字节一致；跨平台逻辑一致"；加裁决白名单与浮点替换表（§1.2） |
| WG-39 | 09 §3.3 帆船（L183、L210） | `flow_dir & 0x1F >= 12` → `river_class(flow_dir, map.gen_t) >= Trunk`；新增 `is_inland_river()` |
| WG-40 | 12 §2 `SystemId`（L87–99） | 新增 `WorldGen=12, Elem=13, Air=14, Heat=15`（或合并 Elem）；`stream` 签名加 `salt_tag`（C-09） |
| WG-41 | 12 §6 存档段 | 新增 `ElemChunk` 稀疏段、暖层段、`WorldHeader`；明确 `ClimateGrid/AirField/shadow` 不入档（重建） |
| WG-42 | 12 §2 `world_hash` | 补全清单：热层 12 数组 + 暖层（grazed/recover/elem）+ 实体表定点字段；不含派生/槽位/顺序 |
| WG-43 | 13 §1.4 阶段预算（L44–57） | 在 `environment` 内拆 `2a climate/fire/veg 0.30 ms` + `2b grid_physics 0.5 ms`；总单步 4 → 4.5 ms 或从 `planning/perception` 各借 0.25 ms（由 13 owner 裁决） |
| WG-44 | 13 §5 分频表 | 收录 §3.9 的 15 行（气候/生态/物理）；周期入 `data_hash`（C-11） |
| WG-45 | 13 §4.2 远区积分 | 补充"网格物理不积分（元素只在活跃块）"与"粗格气候/NPP 可积分"的清单 |

---

## 8. 开放问题（建议主进程写入 INBOX）

1. **Q-WG-1 跨平台 `content_hash`**：是否要求 Windows/Linux 双平台逐字节一致？若要求，需 CI 双平台跑生成金值；若不要求，则生成期可放宽到 `f32` 以省内存 [待验证]。
2. **Q-WG-2 确定性口径**：案 A（同构建同平台）是否被接受？若用户/主进程坚持"任意平台逐字节一致"，需把案 B 提前到 M6，并评估查表噪声对美术观感的影响。
3. **Q-WG-3 风场**：v1 单一盛行风（默认西风）是否满足玩法？3 风带（FMG/SoE 式）是否列入 P1？
4. **Q-WG-4 温度直减率**：`lapse_c_per_m = 0.35` 的"压缩高程"表述是否可接受？是否改为真实 0.065 并把地图高程范围放大 5 倍（影响 `elev i16` 量程与渲染）？
5. **Q-WG-5 粗格气候分辨率**：1024² 用 256²（1/16）是否够？2048² 用 256²（1/64）还是 512²（1/16）？
6. **Q-WG-6 生境计数**：26 条规则（16 陆 + 10 水/冰）是否作为最终口径？01 W2 的 18 项如何映射（合并/新增）？
7. **Q-WG-7 `state` 高 4 位 `stage`**：演替阶段 1–7 / 8–15 的具体语义是否够用？是否需要更多阶段（如火烧后 3 阶段 + 退化 5 阶段）？
8. **Q-WG-8 元素层范围**：v1 是否包含 `Fire` 元素（`Ember`）？若 04 的 `Burns` 已足够，元素层可只做烟/蒸汽/熔岩/酸/落沙（23 个）。
9. **Q-WG-9 元素层水量并入阈值**：`water.merge_threshold = 32` 是否合理？是否需要"元素水可淹没建筑"的玩法（会扩大元素层职责）？
10. **Q-WG-10 网格物理预算**：0.5–0.6 ms（1024²）是否现实？是否接受总单步 4 → 4.5 ms，或从 `planning/perception` 借预算？
11. **Q-WG-11 GPU 路线**：是否在 P2 做"GPU 视觉落沙/流体叠加层"？若做，是否接受"GPU 不持有唯一真相、规则与 CPU 同源"的约束？
12. **Q-WG-12 天气系统**（GAP-12）：是否在 04 内新增"逐格天气"或仅粗格事件（降雨/雷暴/干旱）？影响 §3.4/§3.9 的周期与预算。
13. **Q-WG-13 物种演化（Auto-Evo）**：是否进入主线（P2）？若进入，需在 04 §3.7 增加"每代批量评估 + 定向突变 20 候选"的离线任务（Thrive 模式，非确定需改造）。
14. **Q-WG-14 `river_flow` 删除的兼容性**：04 的 `WorldMap.river_flow` 删除后，旧存档（若已有）如何迁移？建议 `gen_version` 升级 + 读档重建 `flow_dir` 低 5 位。

---

## 9. 证据索引（本研究直接引用）

| 主题 | 锚点 |
|---|---|
| 粗格气候 + 双线性 + 4.3 °C/km | `04-songs-of-foss` `sote/game/climate/utils.lua:124-196`；`DEEP_DIVE_geology_climate_pipeline.md §3.4` |
| 气候合成（Hadley/ITCZ/大陆度/雨影） | `04-songs-of-foss` `sote/game/climate/climate-simulation.lua:35-275`、`calculate-continentality.lua:4-118` |
| 柯本分类（仅展示） | `04-songs-of-foss` `sote/game/climate/koppen.lua:57-175` |
| 单趟 MFD 汇流 + 大河不蒸发 | `04-songs-of-foss` `sote/libsote/hydrology/calculate-waterflow.lua:51-367` |
| 动态湖泊蓄水/溢流/合并 | `04-songs-of-foss` `sote/libsote/hydrology/gen-dynamic-lakes.lua:171-254` |
| 河网 10 阶段 + source/drain | `04-songs-of-foss` `sote/libsote/hydrology/gen-rivers.lua:41-109,353-515` |
| 植被功能型 + 月度弛豫 0.005 | `04-songs-of-foss` `sote/game/ecology/plant-simulation.lua:38-575`；`sote/game/entities/world.lua:412-415` |
| 群系有序表（注意"最后匹配者胜出"纠偏） | `04-songs-of-foss` `sote/game/ecology/recalculate-biomes.lua:3-118`、`biomes-loader.lua:429-472` |
| 生物温度 NPP / 饮食广度 | `04-songs-of-foss` `sote/game/economy/diet-breadth-model.lua:79-148,261-392` |
| 岩性→土壤质地表 | `04-songs-of-foss` `sote/game/raws/rock-qualities.lua:28-134` |
| 冻结 100 子种子 + 9 阶段 | `26-worldengine` `worldengine/generation.py:208-270` |
| 分位阈值 | `26-worldengine` `worldengine/simulations/basic.py:47-85` |
| Holdridge 7×8 群系 | `26-worldengine` `worldengine/simulations/biome.py:10-116` |
| 温度公式（无雨影的降水） | `26-worldengine` `worldengine/simulations/temperature.py:57-95`、`precipitation.py:31-109` |
| 河流侵蚀/雨滴水文 | `26-worldengine` `worldengine/simulations/erosion.py:37-73`、`hydrology.py:17-80` |
| 两级 Voronoi + 46 步管线 | `25-fantasy-map-generator` `src/model/graph/grid-generator.ts:31-48`、`pack-generator.ts:17-65`、`src/model/generation-pipeline.ts:38-85` |
| 河流排序汇流 + 下切 | `25-fantasy-map-generator` `src/model/river-generator.ts:228-476` |
| 风带扫掠降水 | `25-fantasy-map-generator` `src/model/precipitation-generator.ts:126-146` |
| 群系矩阵 + 可居性 | `25-fantasy-map-generator` `src/model/biomes-generator.ts:23-147` |
| EBM 查表气候 + 6 次子迭代 | `02-gaia-maker` `src/planet/heat_transfer.rs:48-102,183-222`；`water.rs:74-112` |
| 群系迟滞相变 | `02-gaia-maker` `src/planet/biome.rs:194-265`；`assets/biomes/list.biomes.ron` |
| 开局预热 150 周期 | `02-gaia-maker` `src/planet/new.rs:81-117` |
| 查表一维响应 | `02-gaia-maker` `src/planet/misc.rs:4-27` |
| 最小气候链（热容/传导/Tetens LUT） | `05-stella-dei` `src/simulation/planet.zig:702-1184,1249-1282,1402-1452` |
| 100 步侵蚀 + 多接收者汇流 | `16-veloren` `world/src/sim/mod.rs:1367-1422`；`erosion.rs:699-811` |
| 离屏错峰 `(seed+tick)%10` | `16-veloren` `rtsim/src/rule/npc_ai/mod.rs:97-212` |
| 9 步程序化生成 + 上风高差雨影 | `03-worlds` `World.cs:2551-2646` |
| 位置+日期哈希 RNG | `03-worlds` `TerrainCell.cs:960-991`、`RngOffsets.cs:1-48` |
| 双网格 CELL=4 + 粒子池 + 快照 | `20-powder-toy` `src/SimulationConfig.h:10-41`、`src/simulation/Simulation.h:38-84`、`SnapshotDelta.cpp:5-75` |
| 空气场五段式 | `20-powder-toy` `src/simulation/Air.cpp:260-497` |
| 七阶段主循环 / 相变 / 移动 | `20-powder-toy` `src/simulation/Simulation.cpp:2292-2409,2411-2862,2864-3345` |
| 热传导 `HeatConduct/250` | `20-powder-toy` `Simulation.cpp:2448-2506`；`Element.h:43` |
| 4 字节 Cell + 写戳 + 奇偶扫描 | `21-sandspiel` `crate/src/lib.rs:28-36,104-107,180-231,433-439` |
| CPU CA ↔ GPU 流体 4 B Wind | `21-sandspiel` `js/fluid.js:544-868`、`velocityOut.glsl:8-15` |
| BCA 2×2 + 4 相位 + 规则纹理 | `22-sands-of-rust` `src/rules.rs:14-61,87-118`、`shaders/compute.frag:46-122,124-226` |
| CUDA Graph + GC + 非可复现 RNG | `24-alien` `SimulationKernelsService.cu:83-233`、`GarbageCollectorKernels.cu:15-57`、`CudaNumberGenerator.cuh:114-130` |
| 活跃集 CellSet + 行分片 | `01-ashfolk` `src/world/cell-set.ts:1-87`、`src/simulation/nature/surface.ts:8-24` |
| 0.7 s 静默重算水文 + 指纹 | `01-ashfolk` `src/simulation/world/water-recomputation.ts:101-193`、`src/generation/generation-fingerprint.ts:45-111` |
| Miche 生态位 + 能量人口 + Auto-Evo | `23-thrive` `src/auto-evo/Miche.cs:213-309`、`simulation/MichePopulation.cs:289-447`、`AutoEvoRun.cs:72-89` |
| 地转风 + 12 采样/年（无源码） | `w01-gleba-itch` `page-12.txt:62-78`、`thread-13.body.txt:26-27` |
| 地形降水/群系矩阵 | `37-procgen-links` `external/_extracted/91.md:41-83`、`_extracted/17.md:5-7` |
| 基线冲突/缺口 | `synthesis/blueprint/00-baseline-review.md` C-01/C-02/C-03/C-07/C-15、GAP-02/11/12/13 |
| 跨项目共识/分歧 | `synthesis/CONFLICT_PRESCAN.md` G05/G06/G14/G15/G16/G18、C05/C06/C07/C08/C09/C11/C12 |

---

> **收尾说明**：本稿所有建议均为 R1 融合输入，不构成对蓝图正文的修改；与 `00-baseline-review.md` 的冲突编号对应关系为：C-01 → §1.1，C-02 → §1.2，C-03 → §1.3，C-07 → §1.1/§5.5，C-11 → §3.9，C-15 → WG-30，C-21 → D-05；新增衍生冲突 D-01…D-08 列于 §1.4。所有标 `[推断]`/`[待验证]` 的数字需在 M1/M6 原型实测后回填。
