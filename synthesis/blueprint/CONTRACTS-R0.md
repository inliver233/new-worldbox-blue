# R0 冻结契约：跨章四表（CONTRACTS-R0）

> **版本**：v0.1（冻结候选，2026-12-17）｜**主责**：R0 契约专家（主进程裁决后生效）｜**适用**：R1 全部 28 章与 19 个专题的写作、R2 审校、CI 门禁。
> **上游依据**：`synthesis/CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、C-01…C-04、D-01…D-10）、`synthesis/blueprint/SHARED_CONTEXT.md` §5–§8、`synthesis/blueprint/research-worldgen-climate-gridphysics.md`（下称 R-WG）、`synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（下称 R-SA）、`synthesis/blueprint/research-humans-labor-civ-economy.md`（下称 R-HL）、`synthesis/blueprint/research-content-creature-rules.md`（下称 R-CR）、`synthesis/blueprint/research-multiplayer-mod-llm.md`（下称 R-MM）、`synthesis/blueprint/research-weather-disaster-powers.md`（下称 R-WX）、`synthesis/blueprint/PERF_BUDGET.md`（下称 PB，v1.0）与 `synthesis/blueprint/prototype-results.md`（下称 PR）。
> **性质**：本文件**不是**新调研，也不替代各章正文；它把已裁决事项固化为四张可编号引用的契约表。凡本文件与该四表旧稿不一致处，**以本文件 v0.1 为准**，并在第 6 节变更记录留痕。

## 0. 使用总则（R1 开工必读）

1. **四表是唯一接口真源**：R1 各章只能通过行编号引用本表，例如 `〔R0:C-01/H-03〕`、`〔R0:C-02/SYS-0010〕`、`〔R0:C-03/SAVE-18〕`、`〔R0:C-04/STG-2〕`。**不得**在自己章内重新定义字段偏移、位域、`SystemId` 数值、crate 依赖方向、存档段号、阶段预算数字；需要引用时写“见本表编号”，正文只在必要处复述语义。
2. **编号稳定性**：编号一经发布不改语义，只做“废弃（deprecated）+ 新编号”或新版本递增。删除行必须保留空号并注明 `deprecated in vX.Y`，防止旧引用悬空。
3. **数字状态戳**：本表所有数量、内存、耗时数字均带口径与状态：`【实测 EV-Pxx】`、`【推算】`、`【引用 R-WG/PB】`、`【设计冻结】`、`[待实测 GAP-Pxx]`。**设计冻结**表示“R1 必须照此写、不得改数”，不等于已达标；CI 是否已激活见 C-04 硬门禁表。
4. **冲突优先级**：主进程裁决（`CONFLICT_ADJUDICATION.md`）＞ 本 R0 表 ＞ R-WG / R-SA / PB 等研究稿 ＞ 旧草案。发现本表与裁决冲突，停止写作并写 INBOX，不自行调和。
5. **本表覆盖的已裁决要点**：A-01/D-01（16 B 热层、三层扩展）、A-02（稀疏元素层）、A-03（尺度→概率门）、D-02（L1/L2/L3 确定性）、D-03（分层 crate + `wb_api`）、D-04（P2 主机排序锁步）、D-05（T0–T3 经济）、D-06（寻路与空间索引）、D-07（生态三层）、D-09（脚本边界）、D-10（PB 为性能数字唯一来源）。

---

## 1. C-01 每格字段注册表（Cell Registry v0.1）

> 编号前缀 `C-01`。权威范围：`wb_world::chunk` 的每格字段、位域、暖层/元素层/派生层、不变量与 `size_of` 断言。与 **D-01 完全一致**；任何新增每格字段必须先改本节并递增版本。

### 1.1 常量与唯一 owner

| 编号 | 常量/规则 | 值或说明 | 依据 |
|---|---|---|---|
| `C-01/K-01` | 块边长 `CHUNK` | 32（每块 32×32＝1024 格；热层块 `ChunkHot`＝16 KiB） | R-WG §5.5；PB §3.1 |
| `C-01/K-02` | 生态动态块 `ECO_BLOCK` | 64×64＝4096 格（2×2 个 `CHUNK`），按块懒分配 | 本表冻结（任务书/D-01；细化 R-WG 的 32×32 表示） |
| `C-01/K-03` | 元素块 `ELEM_BLOCK` | 32×32＝1024 格，仅活跃块分配；4 B/格（持久）＋128 B 瞬态移动位图（不入每格预算） | A-02；R-WG §4.10 |
| `C-01/K-04` | 热层字节预算 | 固定 **16 B/格**，不接受运行时漂移；1024²＝16 MiB，2048²＝64 MiB | A-01/D-01；PB §3.1 |
| `C-01/K-05` | 唯一 owner | 热层字段只在 `wb_world::chunk` 定义一次；02/03/04/08/12/13/19 只许引用本表行号 | R-WG R-F01；裁决 A-01 |
| `C-01/K-06` | 编译期断言 | `const _: () = assert!(core::mem::size_of::<TerrainBase>() == 16);` 及 `offset_of!` 表见 C-01/INV-01；CI 编译即门禁 | 裁决 A-01；R-WG R-F03 |
| `C-01/K-07` | 坐标/单位 | 1 格＝4 m；`elev`/`water` 单位分米（dm）；`temp` 单位 °C；`moist`/`veg` 为 0–255 刻度；`tree` 单位米 | DR-05；R-WG §1.1.2 |

### 1.2 热层 `TerrainBase`（16 B/格，常驻、入裁决、入档、入 `world_hash`）

> **布局权威声明**：R-WG §5.5 的 `CellFields` 草案把 `owner: u32` 放在 8 个 u8 之后（偏移 9），`#[repr(C)]` 会插入 3 B 填充而变成 20 B；R-WG §1.1.2 表格把 `elev` 写在偏移 1–2，同样不符合自然对齐。本节按“**零填充、无隐式 padding、自然对齐**”重排，是 v0.1 唯一权威偏移。逻辑字段与 D-01 完全一致，仅物理偏移重排。

```rust
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TerrainBase {
    pub biome: u8,      // offset 0
    pub resource: u8,   // offset 1
    pub elev: i16,      // offset 2..3  (little-endian)
    pub water: u8,      // offset 4
    pub moist: u8,      // offset 5
    pub temp: i8,       // offset 6
    pub veg: u8,        // offset 7
    pub tree: u8,       // offset 8
    pub flags: u8,      // offset 9
    pub flow_dir: u8,   // offset 10
    pub state: u8,      // offset 11
    pub owner: u32,     // offset 12..15 (little-endian)
}
const _: () = assert!(core::mem::size_of::<TerrainBase>() == 16);
const _: () = assert!(core::mem::align_of::<TerrainBase>() == 4);
```

| 编号 | 偏移 | 字段 | 类型 | 字节 | 语义（权威口径） | 唯一权威写入者 | 主要读取者 | 入档 | 入 `world_hash` |
|---|---:|---|---|---:|---|---|---|---|---|
| `C-01/H-01` | 0 | `biome` | `u8` | 1 | `BiomeId`（0–25；生成/编辑后必须有效） | worldgen/rehydro；`WorldMap::edit` | 渲染、生态、寻路代价、AI、统计 | ✓ | ✓ |
| `C-01/H-02` | 1 | `resource` | `u8` | 1 | 高 4 位矿种/资源类型（0＝无），低 4 位丰度 0–15（资源码见 C-01/H-02A） | worldgen；`edit`（开采/消耗） | AI/Job、结算、渲染调试图层 | ✓ | ✓ |
| `C-01/H-03` | 2–3 | `elev` | `i16` | 2 | 床面高程，分米，海平面＝0；范围 −32768..32767 dm | worldgen/rehydro；`edit`（地形笔刷/火山/地震等） | 渲染（岸线/法线）、水文、气候、寻路通行、建站 | ✓ | ✓ |
| `C-01/H-04` | 4 | `water` | `u8` | 1 | 基准水深，分米；0＝陆；>0 为水体（海/湖/河/塘，淡水靠 `flags.FRESH`） | worldgen/rehydro；`edit`（漫水/抽水/填海） | 渲染、寻路/游泳、农业、火、生态、元素桥接 | ✓ | ✓ |
| `C-01/H-05` | 5 | `moist` | `u8` | 1 | 权威湿度 0–255；不存“季节瞬态” | worldgen；`climate`（季节/天气仅改此字段） | 群系演替、火险、农业、渲染图层、AI | ✓ | ✓ |
| `C-01/H-06` | 6 | `temp` | `i8` | 1 | **基准温度** °C（不含季节摆动/局部热源）；运行时有效温度＝查 `ClimateGrid` 季节项＋`lapse`＋局部项，不写回此字段 | worldgen（唯一基准）；运行期只读 | 群系/雪线、生态、火、AI、渲染图层 | ✓ | ✓ |
| `C-01/H-07` | 7 | `veg` | `u8` | 1 | 植被量/草被 0–255（非树植被） | worldgen；`ecology`（再生/采食/火后演替） | 生态、火燃料、放牧、渲染 | ✓ | ✓ |
| `C-01/H-08` | 8 | `tree` | `u8` | 1 | 树高（米，0＝无树，上限 255）；林木蓄积由 `tree` 与 `biome` 派生 | worldgen；`ecology`（生长/砍伐/火烧） | 渲染、Job（伐木）、火、生态 | ✓ | ✓ |
| `C-01/H-09` | 9 | `flags` | `u8` | 1 | 位域，见 C-01/FLAG；**不再含火/冰位** | 按位分属：worldgen/rehydro、`climate`、建造、编辑 | 渲染、寻路、水文、AI | ✓ | ✓ |
| `C-01/H-10` | 10 | `flow_dir` | `u8` | 1 | 高 3 位＝下游方向（0–7，`D8` 索引）；低 5 位＝河流等级 `flow_level`（0＝无下游，1–31）；禁止 `8<<5` 编码 | worldgen/rehydro（唯一） | 04 河网/湿地、09 通行、19 桥接、渲染调试图层 | ✓ | ✓ |
| `C-01/H-11` | 11 | `state` | `u8` | 1 | 火 2 bit＋冰 2 bit＋演替阶段 4 bit，见 C-01/STATE；**火/冰唯一权威** | 按位分属：`fire`、`climate`、`ecology` | 渲染、生态、AI、火/水/元素桥接、寻路 | ✓ | ✓ |
| `C-01/H-12` | 12–15 | `owner` | `u32` | 4 | 领土实际控制者 `RealmId`（0＝无主；不等于 `settlement_owner`） | `territory`（聚落/政权周期）；`edit`（册封/割让/无主化） | 渲染疆域图层、外交、战争、寻路、统计 | ✓ | ✓ |

**`C-01/H-02A` 资源码（v0.1）**：高 4 位 `0=None, 1=Ore, 2=Coal, 3=Gem, 4=Oil, 5=Fish, 6=Clay, 7=Stone, 8=Gravel, 9=Peat, 10=WildCrop, 11–15=预留`。低 4 位丰度 `0..=15` 为等级而非精确储量；精确储量/矿脉边界由 03 章生成数据表或区块侧表承载，**不得**另加热层字段。

**`C-01/H-10A` `flow_dir` 编码与 `RiverClass` 派生**：
- 位 4..0：`flow_level = flow_dir & 0x1F`（0 表示无下游；1–31 为 `min(31, ilog2(flux))` 的等级）。
- 位 7..5：`dir = flow_dir >> 5`（0–7，仅当 `flow_level > 0` 时有效，对应 8 邻域方向，方向表由 03/04 单一定义）。
- 不变量：`flow_level == 0` 时 `dir` 必须为 0；禁止 `8 << 5`（会溢出到 bit 8 丢位）。`river_class(flow_dir, gen_t)`：`level==0 → None`，否则 `f = 1u32 << level`，按 `f < gen_t → None`、`<3·gen_t → Creek`、`<9·gen_t → Trunk`、`<27·gen_t → Great`、否则 `Mega`。旧 `river_flow` 稀疏表删除。

### 1.3 `state` 与 `flags` 位分配表（C-01/STATE、C-01/FLAG）

**`state: u8`（C-01/H-11，唯一权威）**

| 编号 | 位 | 名称 | 取值 | 含义与写入者 |
|---|---|---|---:|---|
| `C-01/STATE-01` | 1:0 | `fire` | 0 无 / 1 燃烧 / 2 焦土 / 3 保留 | 0＝未燃；1＝燃烧中且必须在 `Burns` 稀疏表有同格条目；2＝熄灭后未恢复的焦土；3 禁用。写入者：`FIRE` 系统（阶段 2）；读：生态、AI、渲染 |
| `C-01/STATE-02` | 3:2 | `ice` | 0 无 / 1 薄冰 / 2 厚冰 / 3 保留 | 唯一冰厚来源；`flags.SNOW` 是雪盖不是冰。写入者：`CLIMATE`（季节/寒潮/冰态切换）；读：寻路、渲染、元素桥接 |
| `C-01/STATE-03` | 7:4 | `stage` | 0 稳定；1–7 退化链深度；8–15 恢复阶段 | 生境演替状态机；写入者：`ECOLOGY`（含火后/采食后恢复）；读：生态、渲染、承载力 |

**`flags: u8`（C-01/H-09；火/冰位已移除，留给派生/临时标志）**

| 编号 | 位 | 名称 | 含义 | 写入者 |
|---|---|---|---:|---|
| `C-01/FLAG-00` | 0 | `FRESH` | 内陆淡水（河/溪/湖/塘/瀑布；`water>0` 时有效） | worldgen/rehydro、编辑 |
| `C-01/FLAG-01` | 1 | `BRACKISH` | 河口半咸（与 `FRESH` 互斥） | worldgen/rehydro |
| `C-01/FLAG-02` | 2 | `SNOW` | 冬季积雪/雪盖（运行期；不是冰） | `CLIMATE`（季节/天气） |
| `C-01/FLAG-03` | 3 | `BRIDGE` | 桥（Ground 层可站；寻路代价由 09 读） | 建造提交（阶段 6） |
| `C-01/FLAG-04` | 4 | `SPARE4` | 预留：码头/栈桥/农田（未分配前必须为 0） | —（未启用） |
| `C-01/FLAG-05` | 5 | `ROAD` | 道路（寻路/物流修正） | 建造提交（阶段 6） |
| `C-01/FLAG-06` | 6 | `LAKE_OUTLET` | 湖溢流点（生成/改河道后重算） | worldgen/rehydro |
| `C-01/FLAG-07` | 7 | `SPARE7` | 预留：盐碱/污染（未分配前必须为 0） | —（未启用） |

**位域不变量**：`state` 的 2 bit 保留值不得写入（写入即断言失败）；`flags.FRESH` 与 `flags.BRACKISH` 不得同时为 1；`flags.SNOW` 可在 `water>0` 的结冰面或陆面积雪上置位，但不得用它推断冰厚；`state.fire==1` ⇔ `Burns` 含该格条目（读写事务内检查）；任何系统不得在 `flags` 里再复制火/冰位。

### 1.4 暖层与动态层（按块懒分配、可存档）

| 编号 | 层/结构 | 形态与每格成本 | 分配条件 | 字段与语义 | owner | 入档 |
|---|---|---|---|---|---|---|
| `C-01/W-01` | `EcoDynamic`（64×64 懒分配） | 基础 **2 B/格**：`grazed [u8;4096]`＋`recover [u8;4096]`；可选第 3 字节 `aux [u8;4096]`（默认不分配，分配后 3 B/格） | 块内任一格 `grazed>0` 或 `recover>0` 或 `aux` 非空；全零且无恢复需求时可释放（必须走唯一写入口并清 dirty） | `grazed`：采食压力 0–255，每 10 tick 衰减 1；`recover`：恢复剩余季度 0–255（最大 5 年＝20 季，按 100 tick/季换算）；`aux`（可选）：如土壤扰动/肥力，语义须另立子编号后方可启用 | 04 生态（R-WG §1.1.3 的 `ChunkWarm` 表示被升级为 64×64 统一块；逻辑等价） | ✓ 稀疏/RLE，进 `world_hash`（已分配部分） |
| `C-01/W-02` | `ElemChunk`（32×32 懒分配） | **4 B/格**持久：`kind [u8;1024]`＋`aux [u8;1024]`＋`temp_cx10 [i16;1024]`＝4 KiB/块；另有瞬态 `moved [u64;16]`＝128 B/块（0.125 B/格），每 tick 重建、**不入档、不入每格预算** | 块内任一格 `kind != 0`（Empty）；消空后可回收（按 19 章生命周期规则） | `kind`：`ElemKind`（0＝Empty，v1 24 种，u8 上限 255）；`aux`：生命/朝向/颜色变体/元素私有标志；`temp_cx10`：0.1 °C 元素温度 | 19 元素物理（`wb_world::elem`），不占热层 | ✓ 独立子区（18C），进 `world_hash` |
| `C-01/W-03` | `TerritoryChunk`（可选暖层） | **5 B/格**（`settlement_owner u32`＋`dist u8`），仅聚落块分配 | 有聚落的块 | `settlement_owner`：`SettlementId`（0＝无）；`dist`：传播距离缓存，派生可重算 | 08 聚落/疆域 | 仅 `settlement_owner` 入档；`dist` 不入档、不入哈希 |
| `C-01/W-04` | `Burns` 稀疏表 | `BTreeMap<Cell, BurnState>`（与坐标键全序；不按格摊销常驻） | 仅燃烧中格 | 火寿命/燃料/风向量等；与 `state.fire==1` 一一对应 | 04 火/阶段 2 | ✓（稀疏） |
| `C-01/W-05` | `HeatSources` 稀疏表 | `BTreeMap<Cell, i16>`（局部热源：熔岩/火/神力） | 有局部热源格 | 不存每格热层；与 `ElemChunk.temp_cx10` 协同；经 19 桥接口读写 | 19/21 | ✓（稀疏） |

**`C-01/W-06` 懒分配地址与确定性**：`EcoDynamic` 索引由 `(y>>6, x>>6)` 得到，`ElemChunk` 由 `(y>>5, x>>5)` 得到；世界持 `Vec<Option<Box<...>>>`（按固定行主序分配）或等价的确定性映射，**禁止**把 `HashMap` 迭代顺序带入裁决。分块回收只发生在阶段 8 的 `DeferredOps` 中，且必须在存档前落定。

### 1.5 派生层（不入热层、不入档、不入 `world_hash`）

| 编号 | 派生量 | 形态/体积 | 重建方式 | 约束 |
|---|---|---|---|---|
| `C-01/D-01` | `shadow`（雨影） | `Vec<i8>`，1 B/格（1024²＝1 MiB） | 读档/编辑后由全图 `sweep` 一次重建（1024² 约 2–4 ms【推算】） | 不存档、不入哈希；04 编辑时用 `new−old` 差值，受影响线保留旧值至 `flush`；不得把雨影写进 `moist` 之外的每格字段 |
| `C-01/D-02` | `river_flow` | **删除** | 由 `flow_dir` 等级＋`RiverClass`＋`gen_t` 现场计算/查表 | 04 不得再建 `WorldMap.river_flow`；需要时用派生查询接口 |
| `C-01/D-03` | 有效温度/季节项 | 粗格 `ClimateGrid`＋`lapse` 查询 | 由 `ClimateGrid`、`elev` 与局部热源合成 | 不回写 `temp`（`temp` 只是基准温度） |
| `C-01/D-04` | `corner_elev`/`corner_mix` | 0（渲染查询派生） | 角点高程/混色现场计算 | 不落数组；10 章渲染层消费 |
| `C-01/D-05` | `NPP`/承载力 | 粗格 `u16` 或每 4×4 格（256²×2 B≈128 KiB【引用 R-WG】） | 可由气候/土壤/植被重算 | 冷层/派生缓存；季节切换刷新 |
| `C-01/D-06` | `territory.dist` | 每格 `u8`（仅领土块） | 由聚落位置 BFS/距离场重算 | 不入档；读档或聚落变化后重算 |

### 1.6 写入者/读取者矩阵（按字段 summarised；完整行号见 C-01/H）

| 字段 | 写入者（唯一） | 读取者（不写） | 禁止 |
|---|---|---|---|
| `biome` | worldgen/rehydro、`edit` | 渲染、生态、寻路、AI | 气候/天气系统运行期直接改 `biome` |
| `elev` | worldgen/rehydro、`edit` | 渲染、水文、气候、寻路 | 元素层直接写；必须经 `WorldMap::edit` |
| `water` | worldgen/rehydro、`edit`（洪水/海啸/抽水） | 渲染、寻路、农业、火、生态、元素桥 | 19 元素层另立一套水；元素层只经桥接接口 |
| `moist` | worldgen、`climate`（天气只改这个） | 生态、火险、农业、AI | 天气改 `shadow` 或 `temp` 基准 |
| `temp` | worldgen（仅基准） | 群系/雪线、生态、火、AI | 运行期气候写回 `temp`；有效温度需派生 |
| `veg`/`tree` | worldgen、`ecology`、`edit` | 渲染、火、Job、生态 | 火系统直接写；由生态/编辑统一提交 |
| `flags` | 按位分属（见 C-01/FLAG） | 渲染、寻路、水文、AI | 任意系统整字节覆盖（必须位掩码写） |
| `flow_dir` | worldgen/rehydro | 04/09/19、渲染调试 | 运行期水文逐 tick 覆盖；改河道走 `rehydro` |
| `resource` | worldgen、`edit` | Job/AI、结算 | 采集系统自行清零（应通过 Job 回执/编辑） |
| `state` | 按位分属（火：`FIRE`；冰：`CLIMATE`；stage：`ECOLOGY`） | 渲染、生态、AI、火/水/元素桥、寻路 | 直接用 `flags.ICE/FIRE`；其他系统整字节覆盖 |
| `owner` | `territory`、`edit` | 渲染、外交、战争、寻路、统计 | 聚落系统把 `settlement_owner` 写进 `owner` |

### 1.7 不变量、断言与 `size_of` 要求

| 编号 | 不变量/断言 | 验证方式 |
|---|---|---|
| `C-01/INV-01` | `size_of::<TerrainBase>() == 16`；`align_of == 4`；偏移依次为 `0,1,2,4,5,6,7,8,9,10,11,12` | 编译期 `const assert!`＋`offset_of!` 断言；CI `cargo test -p wb_world` |
| `C-01/INV-02` | `ChunkHot` 为 12 个 SoA 数组：每块恰好 16 KiB（`1024×16 B`）；SoA 列顺序与 `TerrainBase` 行序一致 | `assert!(size_of::<ChunkHot>() == 16 * 1024)`（或按列总和断言） |
| `C-01/INV-03` | `biome < BIOME_COUNT`（v0.1 为 26）；`elev/water` 在各自物理范围；`flow_level==0 → dir==0`；`flags & 0b11 != 0b11` | 调试断言＋属性测试；生成后全图校验 |
| `C-01/INV-04` | `state.fire==1` ⇔ `Burns` 有同格条目；`state` 保留码 3 永不出现；`flags.FRESH` 仅当 `water>0`（生成器/编辑校验例外按 03 规则） | 不变量测试 `cell_state_burn_equiv`、编辑事务回滚测试 |
| `C-01/INV-05` | 任意写热层字段必须经 `set_*` 唯一入口并 bump `Chunk.revision`、置 `dirty`；`revision` 是完整 `u64`（缓存失效键） | 代码审查＋`#![deny(clippy::...)]` 封装；CI 搜索旁路写（禁止 `pub` 字段直写） |
| `C-01/INV-06` | 暖层仅 allocated 块入档/入哈希；未分配等价于全零；allocated 块内数据与“稠密全零”结果逐字节等价（稀疏不改变仲裁） | 往返测试 `warm_sparse_roundtrip`、全零等价测试 |
| `C-01/INV-07` | 元素层不占热层预算：`size_of::<ElemChunk>() == 4096`（持久部分；`moved` 为瞬态）；每块 32×32；仅活跃块计入内存预算 | 结构大小断言＋基准脚本 `active_elem_chunks` 统计 |
| `C-01/INV-08` | 热层 1024²＝16 MiB、2048²＝64 MiB；暖层最坏 2 B/格（`grazed+recover`），若启用 `aux` 第三字节则另计 1 B/格；元素层 4 B/格（仅分配块）；`shadow`/`NPP` 不计入热层 | `wb_headless bench` 内存分项；PB §3.1 对照检查 |

**存档口径**：热层按 `Chunk` 分块、按字段字节平面 RLE/压缩后写入段 18（见 C-03/SAVE-18）；未压缩 1024² 热层 16 MiB 已超默认档 8 MiB 存档上限，因此地形压缩是**必选前提**（GAP-P13 `[待实测]`）。`world_hash` 覆盖：12 个热层字段＋已分配暖层数组＋`ElemChunk` 持久部分；不含 `shadow`、`dist`、`corner_*`、NPP 等派生缓存，不含未分配暖层零值占位，亦不含 `TerrainBase` 的填充字节（本布局无填充）。

