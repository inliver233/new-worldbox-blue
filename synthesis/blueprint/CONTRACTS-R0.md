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

---

## 2. C-02 系统 ID / 阶段 / 分频注册表（Schedule Registry v0.1）

> 编号前缀 `C-02`。权威范围：10 Hz 逻辑刻、8 阶段顺序、`SystemId` 全表、`FreqSpec` 与 `freq.ron`、确定性派生规则。R1 不得另设编号；新增系统只能取未用号并在本表登记。

### 2.1 时间基准与 8 阶段（C-02/STAGE）

- `Tick(pub u64)`，tick 从 0 起单调递增；**1×＝10 tick/s＝100 ms/tick**；倍速＝每帧多跑整数 tick，不改 dt（DR-05、R-SA §1.3）。`1 年＝400 tick`、`1 季＝100 tick`、`DAY_TICKS＝240`。
- 单步（step）的 8 阶段固定顺序，`Phase` 判别值即顺序；阶段 1/5/6/7/8 串行唯一写者，阶段 2/3/4 可在分区内并行但必须“只读输入→分区私有缓冲→固定顺序合并”。

| 编号 | # | 阶段枚举 | 名称 | 并行性 | 允许工作与写入者 | 主要输出 |
|---|---:|---|---|---|---|---|
| `C-02/STAGE-01` | 1 | `Phase::Command` | 命令 | 否（按 `seq` 串行） | 命令去重/epoch 作废、神力/编辑命令、时间轮 `pop_due`、延迟命令入队 | 命令日志、回执队、待应用命令 |
| `C-02/STAGE-02` | 2 | `Phase::Environment` | 环境 | 按空间块（rayon，各写各的脏格）；2b 独立子步 | 2a 火/水/气候/天气/灾害/植被/生态地表；2b 元素与粗格空气/热场；非活跃块积分 | 热层/暖层脏格、元素层、`Burns`、气候场、`dirty` |
| `C-02/STAGE-03` | 3 | `Phase::Perception` | 感知 | 是（按分区，只读→分区缓冲） | 空间桶/视线/听觉/事件线索→`Cue/Observation`；Belief 更新 | 分区 `Cue/Observation` 缓冲 |
| `C-02/STAGE-04` | 4 | `Phase::Planning` | 规划 | 是（按分区，只读→分区缓冲） | 效用/Job 选择、转向、路径请求消费（预算内）、脚本决策边界 | 分区 `Intent` 缓冲、路径请求进度 |
| `C-02/STAGE-05` | 5 | `Phase::Adjudicate` | 裁决 | 否（串行，`OrderKey` 全序） | 可行性/冲突/抢占/目标占用检查；`OrderKey(tick, phase, priority, id)` | 裁决后的 `Intent`/命令队列 |
| `C-02/STAGE-06` | 6 | `Phase::Move` | 移动/保管/战斗 | 否（串行） | 位置提交、`custody::transfer`、工单执行提交、战斗与死亡事务、`DeferredOps` 应用 | 已提交事实、回执、实体表变更 |
| `C-02/STAGE-07` | 7 | `Phase::Cycle` | 周期 | 否（内部可按分区/聚落并行，写者唯一或分区隔离） | 分频系统：生态 4/植被 10/家庭 8/聚落 16/经济与政权 40/季节 100/年 400 等 | 派生量、议案、市场、外交/战争、忠诚、结算事实 |
| `C-02/STAGE-08` | 8 | `Phase::Event` | 事件 | 否 | 事实归档、编年史、统计、哈希、快照差量编码；末尾 I/O 子步 `Publish` | 事件日志、`FrameDelta`、存档触发、发布快照 |
| `C-02/STAGE-IO` | — | `Publish`（I/O 子步） | 发布 | 主线程/视图线程读 | 只发脏 ID/三缓冲差量；可并行于下一 tick 的模拟（只读快照） | 视图快照、`FrameDelta` |

**阶段边界规则**：① 阶段 3/4/6 禁止增删实体，派生/销毁写 `DeferredOps`，阶段 6 末或阶段 8 统一应用；② 阶段 6 的提交在阶段 7 可见，阶段 7 读取“本步已提交事实”，跨阶段传递只能在阶段边界（12 章截止点表）；③ 阶段 2 的并行为块级“只读上一 tick 完整状态→写本块新值”，块间不共享写目标；阶段 3/4 并行按固定分区并集合并；④ 任何阶段不得读渲染镜头决定模拟；⑤ 发布不是第 9 个模拟阶段。

### 2.2 `SystemId` 全表（C-02/SYS-*）

**分配规则**：`SystemId(pub u16)`；`0x0000` 保留非法；核心系统占用 `0x0001..=0x7FFF`；Mod 系统由加载器按 `(topo_layer, mod_id)` 顺序分配 `0x8000..=0xFFFF`，分配表随存档写入段 17 `mods` 并进入 `content_hash` 元数据；核心常量全大写、全项目只在 `wb_core::sys` 定义一次（C-08）。区间仅作**域分区**（便于审计），阶段以“阶段”列与 `FreqSpec.phase_in_step` 为准。预算列引用 C-04 的 `BUD-*` 键；`period` 为默认周期，实际以 `freq.ron` 为准。

| 编号 | 十六进制 | 常量名 | 归属阶段 | 默认周期(tick)/错峰 | 预算键 | 确定性/随机域说明 | owner 章 |
|---|---:|---|---|---|---|---|---|
| `C-02/SYS-0001` | 0x0001 | `WORLDGEN` | 非 tick（生成期） | 一次；按 `StageSeeds[0..31]` | `BUD-GEN` | 生成期 17 步，每步独立子种子（槽 0–15）；`content_hash` 金值 | 03 |
| `C-02/SYS-0002` | 0x0002 | `COMMAND_INPUT` | 1 Command | 1 / — | `BUD-CMD` | 仅命令去重/排序；不取随机；`seq/epoch` 规则 | 12 |
| `C-02/SYS-0003` | 0x0003 | `POWER` | 1 Command | 1 / — | `BUD-CMD` | 神力解析/落点抽样用 `stream(seed, POWER, seq, tick, salt)`；纯 `resolve` | 21 |
| `C-02/SYS-0004` | 0x0004 | `SCRIPT` | 1/4/6 决策边界 | 事件驱动 | `BUD-SCRIPT`（0.1–0.2 ms 起点） | 脚本不持世界；派生 `derive_seed(world_seed, script_id, entity, tick, purpose)`；失败回退 | 23/20 |
| `C-02/SYS-0010` | 0x0010 | `FIRE` | 2 Environment（2a） | 1 / —（仅含 `Burns` 的活跃块） | `BUD-ENV-A` | 整数 `SPREAD_LUT`＋千分比概率；`state.fire` 唯一写入；`Burns` 同步 | 04 |
| `C-02/SYS-0011` | 0x0011 | `WATER` | 2（2a） | 1 / —（活跃块） | `BUD-ENV-A` | 水深/枯水/冰态切换；`p=v/40` 概率门；不得用浮点 | 04 |
| `C-02/SYS-0012` | 0x0012 | `ELEM` | 2（2b） | 1 / 活跃元素块；超限块轮转 | `BUD-ENV-B` | `hash(seed, ELEM, cell, tick, salt)` 独立流；活跃格上限 64k@1024²；欠账 `elem_backlog` | 19 |
| `C-02/SYS-0013` | 0x0013 | `AIR` | 2（2b） | 1（活跃块）/4（全图低频） | `BUD-ENV-B` | 粗格 `CELL=4` 双缓冲；`A-03` 尺度换算；块内固定扫描序 | 19 |
| `C-02/SYS-0014` | 0x0014 | `HEAT` | 2（2b） | 1（活跃块）/4（全图低频） | `BUD-ENV-B` | 热传导/相变；四阈值 LUT；热容加权整数；与 `AirField` 合并存储 | 19 |
| `C-02/SYS-0015` | 0x0015 | `WEATHER` | 2（2a） | 8（平流）/ 40（全球态重抽与格效果） | `BUD-ENV-A`（子帽 ≤0.13 ms【设计】） | 全局 `WeatherState`＋≤24 `WeatherCell`；只改 `moist`/`SNOW`；不改 `shadow` 与 `temp` 基准；`stream(seed, WEATHER, 0, tick, salt)` | 21 |
| `C-02/SYS-0016` | 0x0016 | `HAZARD` | 2（2a） | 1（事件驱动，活跃灾害） | `BUD-ENV-A` | 统一稀疏 `Hazard` FSM；所有地形改动走 `WorldMap::edit`；独立 `HazardId` | 21 |
| `C-02/SYS-0017` | 0x0017 | `CLIMATE` | 2（2a，名义） | 100（季节切换）/ 懒重建 | `BUD-ENV-A`（四季切换峰值另计） | 粗格 `ClimateGrid` 256²/128²；写 `state.ice`/`flags.SNOW`/`moist`；季节边界只在 100 tick | 04 |
| `C-02/SYS-0018` | 0x0018 | `INTEGRATE` | 2（2a） | 8 / 按块坐标错相 | `BUD-ENV-A` | 非活跃块闭合积分；切换回精算前 `catch_up`；等价测试（D12-08） | 04/13 |
| `C-02/SYS-0019` | 0x0019 | `REHYDRO` | 2（2a，事件） | 事件驱动（编辑批次合并） | `BUD-ENV-B` | 局部重算水文/雨影；只在编辑批处理；不得运行期逐 tick 触发 | 03 |
| `C-02/SYS-0020` | 0x0020 | `PERCEPTION` | 3 Perception | 2–4 / Hash（按物种 `think_rate`） | `BUD-PER` | 只读世界→分区 `Cue/Observation`；每 tick 查询上限；`stream(seed, PERCEPTION, entity, tick, salt)` | 05 |
| `C-02/SYS-0021` | 0x0021 | `COMMUNICATION` | 3 Perception | 4 / Hash | `BUD-PER` | 消息/听觉/流言投递；有界；按稳定 ID 排序；不得改世界 | 05/08 |
| `C-02/SYS-0030` | 0x0030 | `PLANNING` | 4 Planning | 1–4（按 LOD）/ Hash | `BUD-PLAN` | 效用/Job 选择/小 FSM；Q12/千分比；不读浮点；按稳定 ID 序 | 05/06 |
| `C-02/SYS-0031` | 0x0031 | `STEER` | 4 Planning | 1–2 / Hash | `BUD-PLAN` | 局部转向；`DIR8` 表＋Q12；影响图只作打分，不进路径代价 | 05/09 |
| `C-02/SYS-0032` | 0x0032 | `PATH` | 4 Planning | 1 / 分帧；每请求单片 64 扩展 | `BUD-PATH`（≤1.0 ms P95 守卫） | A*/流场请求；队列优先级；不依赖 `SystemId` 随机（tie-break 全序） | 09 |
| `C-02/SYS-0033` | 0x0033 | `HTN` | 4 Planning | 1 / 4 ms 后台队列；≤128/tick | `BUD-PLAN` | 仅关键个体；超配额延后，不静默丢 | 05 |
| `C-02/SYS-0034` | 0x0034 | `JOB_CLAIM` | 4 Planning | 4 / IdMod | `BUD-PLAN` | 有界匹配（≤20 匈牙利/代价堆）；先匹配后移除；`(owner, job_id)` 释放 | 07 |
| `C-02/SYS-0040` | 0x0040 | `ADJUDICATE` | 5 Adjudicate | 1 / — | `BUD-ADJ` | `OrderKey` 全序；无随机；可行性/占用/抢占检查 | 12/05/07 |
| `C-02/SYS-0050` | 0x0050 | `MOVE` | 6 Move | 1 / — | `BUD-MOVE` | 位置提交；同层同格唯一占用；只对具名/可见个体逐格 | 05/09 |
| `C-02/SYS-0051` | 0x0051 | `CUSTODY` | 6 Move | 1 / — | `BUD-MOVE` | 物品/容器转移与回执；`custody::transfer`；事务内释放预留 | 07 |
| `C-02/SYS-0052` | 0x0052 | `COMBAT` | 6 Move | 1 / — | `BUD-MOVE` | 战斗结算、伤害、死亡事务；整数 `DamageType`；统一 `DeathCause` | 05/06 |
| `C-02/SYS-0053` | 0x0053 | `JOB_EXEC` | 6 Move | 1 / — | `BUD-MOVE` | 工单步骤进度/完成/失败回执；`execute→record→notify`；不单独取随机（用 `JOB_CLAIM`/内容 salt） | 07 |
| `C-02/SYS-0054` | 0x0054 | `DEFERRED` | 6 末/8 | 1 / — | `BUD-MOVE` | 延迟增删/压实；阶段 8 前落定；不得影响本步已读状态 | 02/12 |
| `C-02/SYS-0060` | 0x0060 | `ECOLOGY` | 7 Cycle | 4 / IdMod(chunk/entity) | `BUD-CYC` | 进食/繁殖/生长/演替；`stage`/`recover` 写入；三层生态规则 | 04 |
| `C-02/SYS-0061` | 0x0061 | `VEGETATION` | 7 Cycle | 10 / IdMod(活跃块) | `BUD-CYC` | 植被再生/枯死；`veg/tree`；远区积分；火后恢复 | 04 |
| `C-02/SYS-0062` | 0x0062 | `GRAZE` | 7 Cycle | 10 / IdMod(活跃块) | `BUD-CYC` | 采食压力衰减；写 `EcoDynamic.grazed`；全零块释放走阶段 8 | 04 |
| `C-02/SYS-0063` | 0x0063 | `NEEDS` | 7 Cycle | 4 / IdMod | `BUD-CYC` | 需求阈值/情绪脉冲；千分比整数；与 05/06 共尺度 | 06 |
| `C-02/SYS-0064` | 0x0064 | `FAMILY` | 7 Cycle | 8 / IdMod(household_id) | `BUD-CYC` | 需求结算、婚配、生育、照护；家庭边表；事件驱动唤醒 | 06 |
| `C-02/SYS-0065` | 0x0065 | `SETTLEMENT` | 7 Cycle | 16 / IdMod(settlement_id) | `BUD-CYC` | 库存/工单/派工/贸易编单；`Job`/`Reservation` 周期维护 | 07/08 |
| `C-02/SYS-0066` | 0x0066 | `JOB_CYCLE` | 7 Cycle | 16 / IdMod(settlement_id) | `BUD-CYC` | 工单超时/重试/预留回收（16 tick 巡检）；`ops` 窗口整理 | 07 |
| `C-02/SYS-0067` | 0x0067 | `TRADE` | 7 Cycle | 16 / IdMod(settlement_id) | `BUD-CYC` | 商队/贸易路线/价差（T2）；跨聚落转移走 `custody` | 08 |
| `C-02/SYS-0068` | 0x0068 | `ECONOMY` | 7 Cycle | 40 / IdMod(settlement_id) | `BUD-CYC` | T0 库存池→T1 `Market`（16 商品 `GoodMap`，Q12 定点价格）；不做一般均衡 | 08 |
| `C-02/SYS-0069` | 0x0069 | `REALM` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 外交/战争评估/科技/忠诚；40 tick 周期 | 08 |
| `C-02/SYS-006A` | 0x006A | `DIPLOMACY` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 条约/使节/关系评估；只产出议案/事实，写入经 `REALM` | 08 |
| `C-02/SYS-006B` | 0x006B | `WAR` | 7 Cycle | 40 / IdMod(realm_id)；战斗每 tick 在 6 | `BUD-CYC` | 战争评估/动员；实际战斗与死亡由阶段 6 提交 | 08 |
| `C-02/SYS-006C` | 0x006C | `TERRITORY` | 7 Cycle | 16 / IdMod(settlement_id) | `BUD-CYC` | `owner`/`TerritoryChunk.settlement_owner` 更新；整数距离场；两层语义 | 08 |
| `C-02/SYS-006D` | 0x006D | `CULTURE` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 文化/习俗/语言扩散；影响稳定度；随机走本域流 | 08/20 |
| `C-02/SYS-006E` | 0x006E | `FAITH` | 7 Cycle | 40 / IdMod(faith_id) | `BUD-CYC` | 信仰/`Favor`/仪式/教派；进段 16 子区；与 21 神话共享接口 | 21 |
| `C-02/SYS-006F` | 0x006F | `TREATY` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 条约提案/批准/到期；不单独查询世界外状态 | 08 |
| `C-02/SYS-0070` | 0x0070 | `REALM_JOIN` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 加入/合并/继承议案；人口与领土变更有事实记录 | 08 |
| `C-02/SYS-0071` | 0x0071 | `TAX` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | T3 税—国库—稳定度；只读已入账库存 | 08 |
| `C-02/SYS-0072` | 0x0072 | `RTSIM` | 7 Cycle | 10 / Hash((seed+tick)%10) | `BUD-CYC` | 离屏聚落/商队/流言；L3 表；稳定 ID 可展开 | 05/08 |
| `C-02/SYS-0073` | 0x0073 | `LIFE_EVENT` | 7 Cycle | 100 / 事件/季节 | `BUD-CYC` | 宏观/离屏人生事件；否决算术平均≥0.5 阈值、冷却/互斥；`parent_event_id` | 06 |
| `C-02/SYS-0074` | 0x0074 | `SEASON` | 7 Cycle | 100 / 全局 phase=0 | `BUD-CYC` | 季节切换、年度排程分发；对应 `CLIMATE` 的季节边界 | 04/13 |
| `C-02/SYS-0075` | 0x0075 | `YEAR_LEDGER` | 7 Cycle | 400 / 全局 phase=0 | `BUD-CYC` | 年度账本结算；`world_hash` 纳入结算事实 | 04/08 |
| `C-02/SYS-0076` | 0x0076 | `EVO` | 7 Cycle | 400（可选，默认关）/ Hash(区域, 代) | `BUD-CYC` | Auto-Evo-lite 仅离屏生态区；默认关闭；开启必须入档 PRNG 子流与 `data_hash` | 04 |
| `C-02/SYS-0077` | 0x0077 | `MIGRATION` | 7 Cycle | 100 / Hash(聚落) | `BUD-CYC` | 迁徙/难民 `InTransit/Homeless` 结算；与 06/08 对接 | 06/08/21 |
| `C-02/SYS-0078` | 0x0078 | `AUTO_SAVE` | 8 Event（时间轮） | 固定游戏时间（默认每 400 tick）/ 无随机 | `BUD-EVT` | 自动存档只排进固定游戏时间时间轮；按墙钟触发禁止 | 12 |
| `C-02/SYS-0080` | 0x0080 | `EVENT` | 8 Event | 1 / — | `BUD-EVT` | 事件归档、事实生成、`OrderKey` 排序；append-only | 12/22 |
| `C-02/SYS-0081` | 0x0081 | `FACT_ARCHIVE` | 8 Event | 1 / — | `BUD-EVT` | 事实分页/校验；`Fact` 进 `world_hash`；`Narrative` 不进 | 12/22 |
| `C-02/SYS-0082` | 0x0082 | `CHRONICLE` | 8 Event | 1（追加）/ 汇总仅视图 | `BUD-EVT` | 编年史索引与投影；`SystemId::CHRONICLE`；只读事件史 | 22 |
| `C-02/SYS-0083` | 0x0083 | `NAMING` | 8 Event | 事件驱动 | `BUD-EVT` | 命名/改名；走 `Command`/事实；随机用本域流 | 22 |
| `C-02/SYS-0084` | 0x0084 | `NARRATIVE` | 8 Event（外部提案） | 事件驱动 | `BUD-EVT` | LLM 提案只经 `Command`/裁决；输出进段 21；不进 `world_hash`；无 LLM 时模板 fallback | 24 |
| `C-02/SYS-0085` | 0x0085 | `STATS` | 仅视图 | 25 帧 / — | `BUD-VIEW` | 面板统计；只读快照，不取模拟随机，不进 `world_hash` | 11/13 |
| `C-02/SYS-0086` | 0x0086 | `HASH` | 8 Event | 50 tick / 批次后立即 | `BUD-EVT` | `world_hash`/`PartsHash`/`StateHash`；纯函数 `blake3`；不消费随机 | 12 |
| `C-02/SYS-0087` | 0x0087 | `SAVE` | 8 Event | 事件驱动 | `BUD-EVT` | 存档/校验/迁移；段 0–22 写读；不取随机；退出时落盘 | 12 |
| `C-02/SYS-0088` | 0x0088 | `PUBLISH` | 8 Event（I/O 子步） | 1 / — | `BUD-PUB` | 只发脏 ID/三缓冲差量；不写世界、不消费模拟随机 | 02/10/12 |
| `C-02/SYS-0089` | 0x0089 | `STORY_SIFT` | 8 Event（只读） | 事件驱动/400 | `BUD-EVT` | 故事筛选/投影；只读事件账本；不写权威状态 | 22 |
| `C-02/SYS-008A` | 0x008A | `DIAGNOSTIC` | 仅视图/调试 | 事件驱动 | `BUD-VIEW` | 调试面板、desync 取证；不进入裁决与 `world_hash` | 11/14 |
| `C-02/SYS-8000` | 0x8000–0xFFFF | `MOD(id)` | 由 Mod 声明（静态登记） | 由 `freq.ron` overlay 登记 | 归属其阶段预算 | 仅加载器分配；Mod 不得使用 0x0001–0x7FFF；未登记不得调用模拟随机 | 23 |

**保留区**：`0x0005–0x000F`、`0x001A–0x001F`、`0x0022–0x002F`、`0x0035–0x003F`、`0x0041–0x004F`、`0x0055–0x005F`、`0x0079–0x007F`、`0x008B–0x008F` 在 v0.1 未分配；只能由主进程按变更流程分配，不得被章节私自占用。

### 2.3 分频注册表（C-02/FREQ）与 `freq.ron` 草案

**`FreqSpec`（`wb_core::sys`）与 `due` 纯函数**：

```rust
// wb_core/src/sys.rs（契约草案；w: 具体存储由 wb_data 解析 freq.ron 后编译为常量表）
pub struct FreqSpec {
    pub sys: SystemId,
    pub variant: u8,          // 同一 SystemId 的多档（如 PERCEPTION 2/3/4 tick）
    pub period: u32,          // tick；1 表示每 tick；0 保留给“事件驱动/不周期”
    pub stagger: Stagger,     // None | IdMod | Hash(u32 salt)
    pub phase_in_step: u8,    // 1..=8，对应 C-02/STAGE-01..08
    pub budget_key: &'static str, // 指向 C-04 BUD-*（仅为遥测/守卫，不参与语义）
}
pub enum Stagger { None, IdMod, Hash(u32) }

#[inline]
pub fn due(spec: &FreqSpec, tick: Tick, entity: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 { return true; }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => entity % p,
        Stagger::Hash(s) => splitmix64(seed ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (s as u64)) % p,
    };
    tick.0 % p == off
}
```

**`freq.ron` 草案（逻辑路径 `wb_data/frequencies.ron`；数值与 C-02/SYS 表一致；完整表由 SYS 表生成，下列为必填核心与示例）**：

```ron
// 版本：R0 v0.1；加载后编译为 FREQ_TABLE；加载期校验 sys 唯一 (sys,variant)、period 属于允许表。
FreqTable(
  version: 1,
  specs: [
    // 阶段 1：命令
    FreqSpec(sym: "COMMAND_INPUT", sys: 0x0002, variant: 0, period: 1, stagger: None, phase: 1, budget: "BUD-CMD"),
    FreqSpec(sym: "POWER",         sys: 0x0003, variant: 0, period: 1, stagger: None, phase: 1, budget: "BUD-CMD"),
    // 阶段 2：环境（2a + 2b）
    FreqSpec(sym: "FIRE",          sys: 0x0010, variant: 0, period: 1, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "WATER",         sys: 0x0011, variant: 0, period: 1, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "ELEM",          sys: 0x0012, variant: 0, period: 1, stagger: None, phase: 2, budget: "BUD-ENV-B"),
    FreqSpec(sym: "AIR",           sys: 0x0013, variant: 0, period: 1, stagger: None, phase: 2, budget: "BUD-ENV-B"),
    FreqSpec(sym: "AIR",           sys: 0x0013, variant: 1, period: 4, stagger: IdMod, phase: 2, budget: "BUD-ENV-B"),
    FreqSpec(sym: "HEAT",          sys: 0x0014, variant: 0, period: 1, stagger: None, phase: 2, budget: "BUD-ENV-B"),
    FreqSpec(sym: "WEATHER",       sys: 0x0015, variant: 0, period: 8, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "CLIMATE",       sys: 0x0017, variant: 0, period: 100, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "INTEGRATE",     sys: 0x0018, variant: 0, period: 8, stagger: Hash(0x494E5445), phase: 2, budget: "BUD-ENV-A"),
    // 阶段 3：感知（2–4 tick 三档，默认 3）
    FreqSpec(sym: "PERCEPTION",    sys: 0x0020, variant: 0, period: 2, stagger: Hash(0x50455243), phase: 3, budget: "BUD-PER"),
    FreqSpec(sym: "PERCEPTION",    sys: 0x0020, variant: 1, period: 3, stagger: Hash(0x50455243), phase: 3, budget: "BUD-PER"),
    FreqSpec(sym: "PERCEPTION",    sys: 0x0020, variant: 2, period: 4, stagger: Hash(0x50455243), phase: 3, budget: "BUD-PER"),
    // 阶段 4：规划与寻路
    FreqSpec(sym: "PLANNING",      sys: 0x0030, variant: 0, period: 1, stagger: None, phase: 4, budget: "BUD-PLAN"),
    FreqSpec(sym: "PATH",          sys: 0x0032, variant: 0, period: 1, stagger: None, phase: 4, budget: "BUD-PATH"),
    // 阶段 5/6：裁决、移动、战斗
    FreqSpec(sym: "ADJUDICATE",    sys: 0x0040, variant: 0, period: 1, stagger: None, phase: 5, budget: "BUD-ADJ"),
    FreqSpec(sym: "MOVE",          sys: 0x0050, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    FreqSpec(sym: "COMBAT",        sys: 0x0052, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    // 阶段 7：周期系统
    FreqSpec(sym: "ECOLOGY",       sys: 0x0060, variant: 0, period: 4, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "VEGETATION",    sys: 0x0061, variant: 0, period: 10, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "FAMILY",        sys: 0x0064, variant: 0, period: 8, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "SETTLEMENT",    sys: 0x0065, variant: 0, period: 16, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "ECONOMY",       sys: 0x0068, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "REALM",         sys: 0x0069, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "RTSIM",         sys: 0x0072, variant: 0, period: 10, stagger: Hash(0x52545349), phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "SEASON",        sys: 0x0074, variant: 0, period: 100, stagger: None, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "YEAR_LEDGER",   sys: 0x0075, variant: 0, period: 400, stagger: None, phase: 7, budget: "BUD-CYC"),
    // 阶段 8：事件/哈希/发布
    FreqSpec(sym: "EVENT",         sys: 0x0080, variant: 0, period: 1, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "HASH",          sys: 0x0086, variant: 0, period: 50, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "PUBLISH",       sys: 0x0088, variant: 0, period: 1, stagger: None, phase: 8, budget: "BUD-PUB"),
  ],
)
```

**必守周期**（任何 R1 章不得写更短或更长而不改本表）：移动/火/水/战斗＝1；感知＝2–4（`PERCEPTION` 三档，默认 3）；生态＝4；家庭＝8；聚落＝16；政权/经济＝40；季节＝100；年＝400。附加已冻结周期：植被/采食＝10，气候＝100，元素/火/水＝1，空气/热＝1（活跃）/4（全图低频），非活跃块积分＝8，rtsim＝10，`WORLDGEN` 非周期，统计面板 25 帧（仅视图）。**禁止**在代码散落 `if tick % 8 == 0`；周期必须来自 `FREQ_TABLE` 或 `due()`。

**错峰规则**：`IdMod` 用于连续发放的稳定 ID（household/settlement/realm/chunk_index）；`Hash` 用于按物种 `think_rate`、感知/规划、非活跃块积分等需要与 ID 奇偶解耦的场景；`Stagger::None` 仅用于每 tick 系统与全局季节/年切换（phase=0）。相位分组存储按 `(period, phase)` 紧凑布局（EV-P15：100 万条 0.103 ms vs 桶索引 3.09 ms，约 30×【实测 EV-P15】）；禁止“原槽位 SoA + 到期桶下标列表”。错峰必须保证累计事件率不因帧率/相位改变；概率门用整数千分比＋累计 dt/discrete_chance（C-03）。

### 2.4 随机与哈希派生规则（C-02/HASH-01）

**唯一派生入口**（`wb_core::rng`；全部整数，禁止 `f32/f64`）：

```rust
pub fn derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64 {
    let z = seed.0 ^ splitmix64(sys.0 as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let z = splitmix64(z ^ tick.0.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    splitmix64(z ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB))
}
pub fn stream(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> Rng {
    Rng { s: derive_seed(seed, sys, entity, tick, salt) }
}
```

- **salt 是固定标签，不是计数器**：每个调用点一个固定 `salt`（常量枚举 `SaltTag as u64`）；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；**删除“各系统 salt 计数器入档”**（C-09）。若同一 `(sys, entity, tick)` 有多个独立调用点，必须使用不同 `SaltTag`，不得依赖调用顺序。
- **`entity` 使用永久稳定 ID**（`PermId`），不用槽位；批次/全局动作用 0（如 `WEATHER` 的实体键 0）；`tick` 必须显式传入当前模拟 tick；`seed` 为存档保存的 `world_seed`。
- **世界生成子种子**：`StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot as u64, Tick(0), GEN_STAGE_SALT)`；槽位 0–15 固定为 `MASK, DETAIL, EROSION, HYDRO_EROSION, FLOOD, FLUX, RIVERS, COAST, CLIMATE, MOIST, BIOME, TRANSITION, RESOURCE, FRESH, SITES, ROADS`；16–31 预留，`GEN_VERSION` 入档；新增步骤只能取未用槽。
- **脚本/Mod 派生**：`derive_seed(world_seed, SCRIPT, script_id, tick, purpose)` 或 `derive_seed(world_seed, MOD(id), entity, tick, purpose)`；`purpose` 为 Mod/脚本声明的固定标签；Mod 必须用分配的 `SystemId`，不得直接用 `world_seed` 裸哈希。
- **硬规则**：① 阶段 2–8 的裁决只许整数/Q12/Q16/查表/千分比概率，`f32` 不得进裁决与 `world_hash`；② 禁止 `HashMap`/`HashSet` 迭代顺序进入结果，`wb_sim` 内排序用 `BTreeMap`/`BTreeSet`/排序 `Vec`；③ 同一 `(sys, entity, tick, salt)` 的随机消耗必须与分支无关，先判条件后取随机；④ 遍历按 `PermId` 升序，平局用全序键（`(priority, kind_rank, target_id, actor_id)` 或 `(key, cell)`）；⑤ `world_hash` 只吃热层、已分配暖层、稳定 ID 与定点化字段，不吃槽位/容器顺序/派生缓存；⑥ LOD 档位由持久模拟状态（L1 `Loaded/Settled/Periphery/Background` 或场景档）决定，不得由渲染相机决定；⑦ 活跃块积分补结必须与逐步精算等价或有独立等价测试（D12-08），否则不得启用；⑧ L2 跨平台一致需查表/自研 sqrt 等夹具；L3 全定点仅在联机锁步/哈希失败时对概率、坐标热点启用，不作默认（D-02）。

---

## 3. C-03 crate / 类型 / 依赖契约（Crate & Type Registry v0.1）

> 编号前缀 `C-03`。权威范围：workspace crate 列表与允许依赖、`wb_api` 纯类型清单、ID/句柄类型、存档段 0–22 编号。依据 D-03（显式 SoA＋世代槽位＋`wb_api` 契约层）、D-09（脚本只依赖 `wb_core+wb_api`）、C-04/D-04（钩子在宿主注入）。

### 3.1 crate 分层与允许依赖（C-03/CRATE-*）

| 编号 | crate | 层 | 职责 | 允许依赖（直接） | 禁止依赖/边界 | owner |
|---|---|---:|---|---|---|---|
| `C-03/CRATE-01` | `wb_core` | L0 | `Tick`、`Handle`、`PermId`、`SystemId`、`splitmix64`/PCG32/xoshiro、`derive_seed`、整数定点、`blake3` 包装、`OrderKey`、固定大小容器 | 仅 `std`/`core`（+哈希/序列化基础库，不含引擎） | 任何领域 crate、引擎、网络、存储、IO | 内核 |
| `C-03/CRATE-02` | `wb_api` | L1 | 稳定纯类型契约：`FrameDelta`、`ViewSource`、`WorldView`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent`、`CommandBatch`、`StateHash`、`SnapshotSource`、`SaveSectionProvider`、`HookHost` | `wb_core` | 一切引擎/网络/存储/模拟实现 crate；不得出现 `bevy_*`、`wb_sim` 类型或可变世界引用 | 02/内核 |
| `C-03/CRATE-03` | `wb_data` | L1 | 内容定义 schema 与注册表（`CreatureDef`、`SpeciesPrototype`、`RuleDef`、`Reaction`、`PowerDef`、`BiomeDef`、`good/recipe` 等）、`validate()`、`data_hash`、`frequencies.ron` 解析、原型库 | `wb_core`、`wb_api` | 不依赖 `wb_world`、`wb_sim`、`wb_render`；不得在加载期持世界 | 内容 |
| `C-03/CRATE-04` | `wb_path` | L2 | A* poll、流场、CSR 空间桶、`PassGrid` 契约、`PathQueue`、路线/连通缓存 | `wb_core`、`wb_api`、`wb_data` | **不依赖 `wb_world`**（以 `PassGrid` 只读适配解耦）；不直接写世界；不依赖渲染/模拟 | 09 |
| `C-03/CRATE-05` | `wb_world` | L2 | 世界地图与字段（`TerrainBase`/`ChunkHot`/`ChunkWarm`/`EcoDynamic`/`ElemChunk`）、生成管线、`WorldMap::edit`、`rehydro`、`ClimateGrid`、`shadow`、`wb_world::elem`（19 元素层） | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim`、`wb_path`、`wb_save`、`wb_render`、`bevy_*`；不读镜头；不得反向依赖实体表 | 03/04/19 |
| `C-03/CRATE-06` | `wb_script` | L2 | 脚本宿主接口实现：只读 `Observation`→白名单 `Intent`、fuel/内存/时间沙箱、`HookHost`、fallback；VM 仅 P3 可选（wasmtime/WIT 等） | `wb_core`、`wb_api`（可选特性引入 VM 运行时） | **不依赖 `wb_sim`、`wb_world`、`wb_data`、`bevy_*`**；不直接改世界、不持实体引用、不进每 tick 核心循环（D-09/C-04） | 23/20 |
| `C-03/CRATE-07` | `wb_mod` | L2 | Mod 清单/依赖图、内容 overlay 五阶段、补丁、`data_hash`/`content_hash`、`mod_data` 编解码、SystemId 分配表、事务式启用 | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim` 内部、`bevy_*`；不改世界 | 23 |
| `C-03/CRATE-08` | `wb_render` | L2 | Bevy 视图层实现：像素相机、分块瓦片、单 pass 光照、精灵/动画、粒子、覆盖层、UI 渲染、调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（允许的引擎库） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；只消费 `WorldView`/`FrameDelta`/`FxEvent`；工作线程不建 GPU 资源 | 10/11/25 |
| `C-03/CRATE-09` | `wb_sim` | L3 | 八阶段模拟内核：命令处理、环境/CA/元素、感知、规划、裁决、移动/保管/战斗、周期系统、事件；显式 SoA 列＋世代槽位＋稳定 ID；实现 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`HookDispatch` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data` | **不依赖 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`**；不直接做磁盘 IO/网络/LLM | 02/内核 |
| `C-03/CRATE-10` | `wb_save` | L3 | 段 0–22 编解码、TOC/校验、压缩、迁移、`world_hash`/`PartsHash`/`StateHash` 的实现（由 `wb_api::SaveSectionProvider` 取段） | `wb_core`、`wb_api`、`wb_world`、`wb_data` | **不依赖 `wb_sim` 实现**；不依赖 `bevy_*`；不调用模拟可变接口 | 12 |
| `C-03/CRATE-11` | `wb_net` | L3 | 传输抽象、会话、`CommandSequencer`、`SnapshotService`、消息编解码、Epoch 门控、重连 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部（快照经 `wb_api` trait）；**不得被 `wb_sim` 依赖**；不依赖 `bevy_*` | 23 |
| `C-03/CRATE-12` | `wb_narrative` | L3 | 叙述层：`TaskSpec` 注册表、`LLMGateway`、录制/回放、解析校验、`NarrativeScheduler`、模板 fallback；默认 feature 关闭 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部、`bevy_*`；只经 `wb_api` 通道与模拟交互；不持世界锁 | 24 |
| `C-03/CRATE-13` | `wb_app` | L4 | Bevy 应用：窗口、输入、UI、渲染装配、音频、线程桥、把可见档位实体映射为 Bevy 实体（`wb_app` 内 ECS 仅视图） | `wb_core`、`wb_api`、`wb_sim`（启动/驱动单模拟线程）、`wb_save`、`wb_render`；按 feature：`wb_mod`、`wb_script`、`wb_net`、`wb_narrative` | 不直接改模拟状态（必须走 `Command`）；不把不可见实体强映射为 Bevy 实体；不把镜头状态送入模拟 | 02/10/11 |
| `C-03/CRATE-14` | `wb_headless` | L4 | 无头 CLI：`bench`/`replay`/`net-loopback`/`serve`/生成与存档校验、`wb_headless bench` 唯一验收入口 | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`；可选 `wb_net`、`wb_narrative`、`wb_script`、`wb_mod` | 不依赖 `bevy_*`/`wb_render`/`wb_app`；不绕过命令直接改世界（测试夹具除外） | 13/14 |

**允许依赖图（箭头＝依赖，向下不可回指；CI `cargo tree` 双向门禁）**：

```text
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api/wb_core（+bevy_*）
  ├─▶ wb_save ─▶ wb_world/wb_data/wb_api/wb_core（实现方 wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data/wb_api/wb_core
  ├─▶ wb_script ─▶ wb_api/wb_core（+可选 VM）
  ├─▶ wb_net ─▶ wb_save/wb_api/wb_core
  └─▶ wb_narrative ─▶ wb_save/wb_api/wb_core
wb_headless ─▶ wb_sim/wb_save/wb_world/wb_path/wb_data/wb_api/wb_core（+可选 net/narrative/script/mod）
```

**关键边说明**：① `wb_sim` 不依赖 `wb_script/wb_mod/wb_net/wb_narrative`；这些扩展由 `wb_app`/`wb_headless` 在启动时以 `wb_api` 的 `HookHost`/`HookDispatch` trait 对象注入（如热路径开销不可接受，可改为编译期 feature + 静态分发）；② `wb_render` 与 `wb_save` 只依赖 `wb_api` 及必要的 `wb_world` 数据定义，**不依赖 `wb_sim` 实现**；③ `wb_script` 仅依赖 `wb_core + wb_api`（D-09）；④ `wb_core` 零领域依赖。CI 规则 `C-03/CRATE-15`：`cargo tree -p wb_sim` 出现 `bevy`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 之一即 FAIL；`cargo tree -p wb_script` 出现 `wb_sim`/`wb_world`/`wb_data` 即 FAIL；`cargo tree -p wb_render` 出现 `wb_sim`/`wb_save` 即 FAIL。

### 3.2 `wb_api` 核心纯类型清单（C-03/TYPE-*）

| 编号 | 类型 | 关键字段/方法（冻结语义；可增私有辅助，不得改公共字段含义） | 说明/owner |
|---|---|---|---|
| `C-03/TYPE-01` | `FrameDelta` | `epoch: u64, seq: u64, prev_seq: u64, from_tick: Tick, to_tick: Tick, dirty_chunks: Vec<ChunkDelta>, entity_changes: Vec<EntityDelta>, fx: Vec<FxEvent>` | 视图增量；`prev_seq != applied` 触发完整快照；三缓冲/差量，只含脏 ID |
| `C-03/TYPE-02` | `ViewSource`（trait） | `fn snapshot(&self, tick: Tick) -> Arc<WorldView>; fn frame_delta(&self, since_seq: u64) -> Option<FrameDelta>; fn epoch(&self) -> u64;` | 模拟→视图的唯一只读入口；不暴露 `&mut World`；可返回当前档位裁剪视图 |
| `C-03/TYPE-03` | `WorldView` | 只读分页查询接口：`tile(cell) -> TerrainView`、`entity(id, kind) -> Option<EntityView>`、`in_rect`/`in_radius`（分页、按稳定 ID 升序）、`settlement_summary`、`visible_chunks` | 给渲染/UI/调试/Mod/LLM 共用；不返回内部容器引用；禁止返回 `&mut`（R-MM §3.6） |
| `C-03/TYPE-04` | `PowerOp` | `power: PowerId, center: Cell, radius: u16, target: Option<TargetRef>, strength: u16, aim: Aim, params: [i32; 4]`；`Aim::{Point, Drag{to: Cell}}` | 神力与地形笔刷走同一命令对象；`radius=0` 用默认；`strength` 0..=1000 千分比；`params` 语义由 `PowerDef.params` 定义（R-WX §4.1） |
| `C-03/TYPE-05` | `PowerHandler`（trait） | `fn preview(&self, view: &WorldView, op: &PowerOp) -> PowerPreview; fn resolve(&self, view: &WorldView, op: &PowerOp, tick: Tick) -> Result<Resolution, RefuseReason>; fn apply(&self, ...) -> Receipt;` | `preview` 与 `apply` 共用纯 `resolve`；预览记录 `(tick, revision)`，执行时不一致回执 `stale: true` |
| `C-03/TYPE-06` | `Receipt` | `Applied { effects: PowerEffects, affected: u32, hazard: Option<HazardId>, weather: Option<WeatherId>, stale: bool }` / `Refused { reason: RefuseReason }` / `Duplicate(u64)` / `Undone(Tick)` | 命令回执；`Duplicate(seq)` 对应 `seq <= last_seq`；`Undone` 对应撤销 |
| `C-03/TYPE-07` | `RefuseReason` | `OutOfBounds, NotOnLand, NotOnWater, TooCloseToExisting, OnCooldown{until: Tick}, TooManyHazards, NoTarget, TargetNotVisible, FaithTooLow, NoCharges, InvalidParams(&'static str), NotAllowedInState` | 封闭枚举；新增失败原因须升 `wb_api` 版本；Mod 助手只可读 |
| `C-03/TYPE-08` | `FxEvent` | `kind: FxKind, cell: Cell, radius: u16, ttl: u16, seed: u32, intensity: u8` | 纯视觉表现事件；不进 `world_hash`、不回写模拟；GPU 只做视觉 |
| `C-03/TYPE-09` | `OverlayLayer` | `id: OverlayId, z: u8, blend: OverlayBlend, data: OverlayData`（枚举：政权/气候/湿度/雨影/资源/路径/影响图/调试） | 覆盖层注册表由 11/10 消费；数据只读派生 |
| `C-03/TYPE-10` | `Tool` | `ToolKind`（Power/Brush/Inspect/Select/Multi…）、`cursor: Cell`、`radius: u16`、`preview: Option<PreviewState>`、`enabled: bool` | UI 工具状态；绝不直接改世界 |
| `C-03/TYPE-11` | `Pickable` | `target: PickTarget`（Cell/Entity/Overlay）、`bounds: Aabb`、`priority: u8` | 拾取结果；UI/调试共用 |
| `C-03/TYPE-12` | `DebugPanel` | `id: DebugPanelId, title: &'static str, rows: SmallVec<[DebugRow; 16]>, visible: bool` | 调试/性能面板数据；只读 |
| `C-03/TYPE-13` | `Observation` | `self_view: EntityView, cues: SmallVec<[Cue; 8]>, settlement: SettlementSummary, events: SmallVec<[EventRef; 4]>, tick: Tick` | 脚本/AI 决策输入；只读快照（D-09）；半径内摘要与订阅事件 |
| `C-03/TYPE-14` | `Intent` | `actor: PermId, kind: IntentKind, target: Option<TargetRef>, priority_class: u8, deadline_tick: Tick`；白名单 `IntentKind::{Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal}` | 脚本只能产出白名单 Intent；与原生 AI 走同一 `can_*` 与 `OrderKey` 裁决；`priority_class/deadline_tick` 供阶段 5 抢占 |
| `C-03/TYPE-15` | `Command` / `Issuer` | `Command { seq: u64, commit_tick: Tick, issuer: Issuer, kind: CommandKind }`；`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}` | 唯一世界写入口；单机 `commit_tick = current tick`；联机 `host_tick + D (D=2)` |
| `C-03/TYPE-16` | `CommandBatch` | `head: BatchHeader, commit_tick: Tick, cmds: Vec<Command>`；`BatchHeader { world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash }` | 主机排序后广播；接收端按 epoch/seq 门控；`CommandBatch` 也是回放日志素材 |
| `C-03/TYPE-17` | `StateHash` | `tick: Tick, world_hash: [u8; 32], parts: PartsHash`；`PartsHash` 为分部件哈希（地形/名册/物品/工单/政权/天气/元素/事件等） | 每 50 tick 或批次后校验；`first_diff` 定位；哈希覆盖范围由字段注册 `#[hashed]` 注解决定 |
| `C-03/TYPE-18` | `SnapshotSource`（trait） | `fn encode_snapshot(&self, tick: Tick) -> Result<Vec<u8>, SaveError>; fn content_hash(&self) -> [u8; 32]; fn rule_hash(&self) -> [u8; 32];` | 由 `wb_sim` 实现；`wb_net`/`wb_save` 只依赖 trait；联机重连/快照 |
| `C-03/TYPE-19` | `HookHost` / `HookId` | `HookHost { fn emit_intent(&mut self, i: Intent); fn emit_command(&mut self, c: Command); fn rng(&mut self, purpose: u32) -> Rng; }`；`HookId` 绑定内建订阅点 H01–H19 | Mod/脚本只能经 `&WorldView` + `CommandOutbox`+`emit_intent`；写世界必须走命令；不持实体引用 |
| `C-03/TYPE-20` | `SaveSectionProvider`（trait） | `fn write_sections(&self, tick: Tick, out: &mut SectionWriter) -> Result<(), SaveError>; fn read_section(&mut self, ...) -> Result<(), SaveError>;` | `wb_save` 只依赖该 trait 取模拟段；实现留在 `wb_sim`，避免 `wb_save → wb_sim` 依赖倒置 |
| `C-03/TYPE-21` | `EntityView` / `Cue` | `EntityView { id: PermId, kind: EntityKind, pos: Cell, hp_q: u16, flags: u32, ... }`；`Cue { kind: CueKind, source: PermId, cell: Cell, strength_q: u16 }` | 视图/感知统一只读形态；字段随版本可加，不暴露 SoA 槽位 |
| `C-03/TYPE-22` | `Aabb` / `Cell` / `TargetRef` | `Cell { x: u16, y: u16, layer: u8 }`；`TargetRef::{Cell, Person, Agent, Item, Job, Build, Settlement, Realm, Hazard, Faith}` | 跨 `wb_api` 的寻址基础类型；禁止在 API 中泄露 `u32` 槽位 |

**版本规则**：`wb_api` 采用 `WB_API_VERSION: u32` 与语义化兼容；公共字段只做加法（新字段须有默认/迁移），删除/改义必须升 major 并在 23 章 Mod 兼容表登记。所有跨 crate 的类型（事件、命令、观测、回执）以 `wb_api` 或 `wb_core` 为准，**禁止**各章另起同名类型。

### 3.3 ID / 句柄类型（C-03/ID-*）

| 编号 | 类型 | 表示 | 规则 |
|---|---|---|---|
| `C-03/ID-01` | `PermId` | `pub struct PermId(pub u64)`；0 保留 | 对外（事件、档案、存档引用、跨档/跨 LOD/跨模式）唯一身份；单调发放、永不复用；各域强类型包装 |
| `C-03/ID-02` | 域 ID 包装 | `PersonId(AgentId)`、`ItemId`、`JobId`、`BuildId`、`EventId`、`SettlementId`、`RealmId`、`MotionId`、`HazardId`、`WeatherId`、`NarrativeId`、`ModId` | 每域独立高水位（段 6 保存）；同一域内严格单调；跨域引用必须用类型化 ID，不得转 `u64` 后裸传 |
| `C-03/ID-03` | `Handle` | `pub struct Handle { pub idx: u32, pub gen: u32 }`（8 B） | **仅内部**热表/槽位访问；世代槽位；删除只清 `alive` 并 `gen+1`；旧句柄失效；`alive` 比例 <50% 时仅在阶段 8 压实并重建映射；**绝不入档、绝不进事件/命令/API/存档** |
| `C-03/ID-04` | 稳定排序键 | `OrderKey { tick: Tick, phase: Phase, priority: u16, id: u64 }`；实体遍历按 `PermId` 升序，格子按行列，平局用全序 `(priority, kind_rank, target_id, actor_id)` | 所有裁决/事件/哈希使用稳定全序；哈希表迭代顺序禁止进入结果 |
| `C-03/ID-05` | `Cell` | `{ x: u16, y: u16, layer: u8 }`（`Layer` 取 Ground/Sky/Cave 等，由 03/09 表定义） | 2048² 坐标 `u16` 足够；不得把槽位写入单元格的持久字段；`Cell` 序列化为固定整数 |
| `C-03/ID-06` | 坐标与定点 | 格坐标整数；子格位置/速度用 Q16.16 或 1/256 格定点；浮点只用于显示插值 | 入 `world_hash` 前必须量化；禁止 `f32` 坐标直接进裁决（D-02） |

**ID 高水位（段 6）**：`person, agent, item, job, build, event, settlement, realm, motion, hazard, weather, narrative, mod_cmd_seq` 共 13 个 `u64`（104 B）。新增域必须在本表登记并把高水位追加到段 6（minor 版本）。

### 3.4 存档段 0–22 编号分配（C-03/SAVE-*）

**相对草案 12 旧表的四处 R0 调整（解决 R1 任务书第 10 条“防止撞号”）**：① 旧段 17“随机状态”只余 `world_seed`（`salt` 计数器已删，C-09），并入段 5，腾出段 17 给 `mods`；② 旧段 10“预留额度表”与段 9“容器/保管”同为物品与预留，合并为段 9，腾出段 10 给 `chunks_state`；③ 旧段 19“全文 blake3”移为**文件尾 footer（不计段号）**，腾出段 19 给 `patches`；④ 新增段 20 `mod_data`、21 `narrative_log`、22 `external_inputs`；元素层作为段 18 的独立子区 `18C`（A-02），天气/灾害/信仰作为段 16 的独立子区（21 章），不另占段号。旧档迁移由段 1 的 `format_major/minor` + TOC 驱动。

| 编号 | 段 | 名称 | 内容/owner | 编码 | 入 `world_hash` | 入整档 `file_hash` |
|---|---:|---|---|---|---|---|
| `C-03/SAVE-00` | 0 | `magic` | `"WBSV"` 4 B；文件标识 | 定长 | 否 | 是 |
| `C-03/SAVE-01` | 1 | `header_toc` | `format_major:u16, format_minor:u16, flags:u32`；`generator_fp:[u8;32]`；可选 meta JSON（供菜单/迁移说明）；段目录 TOC：每段 `id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32]` | 定长头＋变长 TOC | 否 | 是 |
| `C-03/SAVE-02` | 2 | `world_id` | `WorldId(u128)` | 16 B | 否 | 是 |
| `C-03/SAVE-03` | 3 | `rule_hash` | 规则/构建哈希 `[u8;32]`；加载前比对 | 32 B | 否 | 是 |
| `C-03/SAVE-04` | 4 | `data_hash` / `content_hash` | 内容最终态哈希 `[u8;32]`（含影响模拟的字段值、Mod 最终 overlay、`frequencies.ron`、`gen_version` 参数等；不只文件名） | 32 B | 否 | 是 |
| `C-03/SAVE-05` | 5 | `clock_rng_root` | `tick:u64, epoch:u64, seq:u64, world_seed:u64`（原段 17 随机根并入；**无 salt 计数器**） | 32 B | 否（`tick` 进入 `StateHash` 头） | 是 |
| `C-03/SAVE-06` | 6 | `id_highwater` | 13 域高水位见 C-03/ID-02；13×u64＝104 B | 定长 | 否 | 是 |
| `C-03/SAVE-07` | 7 | `roster` | 名册热列 SoA＋冷页指针（`PersonId/AgentId`、位置、需求、动作、意图、Job 引用、flags、冷档案页表）；owner 05/06/20 | 变长，分页 | ✓ | 是 |
| `C-03/SAVE-08` | 8 | `kin_edges` | 亲属/关系边（父母、配偶、子女、关系边表）；owner 06/16 | 变长 | ✓ | 是 |
| `C-03/SAVE-09` | 9 | `custody_reservations` | 容器（`custody` 全量 `Item` 与 `Location`）＋预留额度表（原段 10 并入；`Reservation`、`ops` 按段 11）；owner 07 | 变长 | ✓ | 是 |
| `C-03/SAVE-10` | 10 | `chunks_state` | 每 `Chunk` 的模拟模式（`Loaded/Settled/Periphery/Background` 或 `Active/Integrated`）、`last_tick`、`revision`、暖层分配位图、`elem_active`、`elem_backlog`、`active` 标志；**不存**可重算的 `dirty` 位图；owner 02/03/13 | 变长（稀疏块表） | ✓（模式/`last_tick` 影响积分结果） | 是 |
| `C-03/SAVE-11` | 11 | `jobs_ops` | 工单状态机全字段（`Job`/`JobStep`/`phase`/`pre_reqs`）＋`ops` 窗口（当前在途区间，窗口化入档，C-23）；owner 07 | 变长 | ✓ | 是 |
| `C-03/SAVE-12` | 12 | `beliefs` | `BeliefStore` 分页（个人所知）；owner 05/09 | 变长，冷段 | ✓ | 是 |
| `C-03/SAVE-13` | 13 | `outbox` | 待送消息（`deliver_at` 等）；owner 05/08 | 变长 | ✓ | 是 |
| `C-03/SAVE-14` | 14 | `facts` | `Fact` 分页（按 `EventId` 升序）、事件账本、编年史索引（只存事实/索引；`Narrative` 文本不在此）；owner 12/22 | 变长，冷段 | ✓（`Fact`/事件事实） | 是 |
| `C-03/SAVE-15` | 15 | `transport` | 路线、船只、在途 `Transfer`、商队；owner 08/09 | 变长 | ✓ | 是 |
| `C-03/SAVE-16` | 16 | `world_state` | 子区：16A 政权（`Realm/Treaty/Motion/Army/Battle/归档`）；16B 聚落与经济（`Settlement/Market/GoodMap/库存`）；16C 天气与灾害（`WeatherState/WeatherCell[]/Hazards/Embers/ScheduledOp/PowerState`）；16D 信仰与神话（`FaithState/Modifiers/Relics/Ruins/DoomRun`）；16E 可选世界规则；owner 08/21 | 变长，分区 | ✓ | 是 |
| `C-03/SAVE-17` | 17 | `mods` | 已启用 Mod pin（`ModId/version/content_hash/enabled`）、加载拓扑序、依赖图、SystemId 分配表（0x8000–0xFFFF）；未知/禁用 Mod 的 pin 保留；owner 23 | 变长 | 否（由段 4 `content_hash` 单独门禁；模拟相关状态在段 20 登记槽入哈希） | 是 |
| `C-03/SAVE-18` | 18 | `terrain` | 子区：**18A** 热层 `ChunkHot` 16 KiB/块（分块按字节平面 RLE/压缩）；**18B** 暖层 `EcoDynamic`/`TerritoryChunk`（稀疏）；**18C** 元素层 `ElemChunk` 稀疏（独立分区）；**18D** `gen_version`、`gen_t`、`edit_log`（撤销页/编辑账本）、`warm_alloc`；owner 03/04/19 | 变长，分块压缩 | ✓（18A/18B/18C 已分配部分＋`edit_log` 事实） | 是 |
| `C-03/SAVE-19` | 19 | `patches` | 已应用内容 patch 的来源/顺序/操作摘要/校验（`source_mod, patch_id, target_id, op_kind, content_hash`）；未知 patch 保留；不替代段 4 的最终 `content_hash`；owner 23 | 变长 | 否（最终数据由段 4 覆盖） | 是 |
| `C-03/SAVE-20` | 20 | `mod_data` | `BTreeMap<ModId, ModData { schema_version: u32, state: BTreeMap<String, Vec<u8>> }>`；未知命名空间原样保留；owner 23 | 变长，分页 | 仅登记为“影响模拟”的键经注册槽进哈希；展示类不进 | 是 |
| `C-03/SAVE-21` | 21 | `narrative_log` | `Vec<NarrativeRecord { id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source }>`；owner 24 | 变长，冷段 | **否**（但进整档校验，防读档后评语翻变） | 是 |
| `C-03/SAVE-22` | 22 | `external_inputs` | 回放所需外部输入索引与内容：`{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；大体积可外置，段内保留 key 索引与路径校验；owner 24/14 | 变长，冷段 | 否 | 是 |
| `C-03/SAVE-FOOTER` | 尾 | `file_hash` | `blake3` 覆盖段 0–22（按文件顺序，含 TOC/段头/段体，不含 footer 自身）与文件长度；原段 19 校验迁此 | 固定尾 | 否 | 自身 |

**table 约束**：① 段序即写入序；TOC `offset/raw_len/section_hash` 必须与段体一致；② 读档校验：magic→版本→TOC 范围/重叠→逐段 hash→`file_hash`→`rule_hash`/`content_hash` 比对→段内校验→重建派生；③ 旧档无 20–22 视为空并记 `Assumption::MissingField`；旧档（草案 12 编号）必须经迁移器重编号，不能按新表直接读；④ `mod_data`/`narrative_log`/`external_inputs` 不混入 `world_hash`，但全部进入 `file_hash`（整档校验）；⑤ 元素层必须能从段 18C 独立恢复，天气/灾害/信仰必须能从段 16C/16D 独立恢复；⑥ 段内容 owner 变更不改变段号；新增段只能从预留/新 major 迁移，不得挤占 0–22 语义。

