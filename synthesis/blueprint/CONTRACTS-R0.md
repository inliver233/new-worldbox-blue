# R0 冻结契约：跨章四表（CONTRACTS-R0）

> **版本**：v0.3.2（2026-12-18；v0.1 → v0.2 R1 对齐 → v0.3 核验残留闭合 P0×4＋P1×10 → v0.3.1 M-09 批量裁决勘误 → v0.3.2 M-13 最小勘误：X-04 / R2I-0059/0060 / R2I-0143 / R2I-0175）｜**主责**：R0 契约专家（主进程裁决后生效）｜**适用**：R1 全部 28 章与 20 个专题的写作、R2 审校、CI 门禁。
> **权威优先级（v0.2 主进程裁决）**：本文件是**字段 / `SystemId` / 阶段 / 分频 / crate / 存档段号 / 预算的唯一权威**。`DECISIONS-BASELINE.md` §4 仅为索引并已改为“见 CONTRACTS-R0 v0.2 §C-0x”；两者冲突时以本文件为准，不得再并列另一套编号/偏移/段号/预算。BL-C 的语义裁决仍有效，但涉及编号/数值一律回引本表行号。
> **上游依据**：`synthesis/CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、C-01…C-04、D-01…D-10、§E I-01…I-03、§F v0.2 裁决）、`synthesis/blueprint/SHARED_CONTEXT.md` §5–§8、`synthesis/blueprint/research-worldgen-climate-gridphysics.md`（下称 R-WG）、`synthesis/blueprint/research-sim-ai-pathfinding-perf.md`（下称 R-SA）、`synthesis/blueprint/research-humans-labor-civ-economy.md`（下称 R-HL）、`synthesis/blueprint/research-content-creature-rules.md`（下称 R-CR）、`synthesis/blueprint/research-multiplayer-mod-llm.md`（下称 R-MM）、`synthesis/blueprint/research-weather-disaster-powers.md`（下称 R-WX）、`synthesis/blueprint/PERF_BUDGET.md`（下称 PB，v1.0）与 `synthesis/blueprint/prototype-results.md`（下称 PR）；v0.2 另吸收 R1 变更记录 `r1-changes/CH-01/02/07/08/12.md`、`synthesis/ideas/I-01..I-03/verdict.md`、`synthesis/qa/decisions-redteam-review.md` 与分册 01/05/06 的 open items。
> **性质**：本文件**不是**新调研，也不替代各章正文；它把已裁决事项固化为四张可编号引用的契约表。凡本文件与该四表旧稿、`DECISIONS-BASELINE.md` §4 旧索引不一致处，**以本文件 v0.2 为准**，并在第 6 节变更记录与 `r0-v02-changes.md` 留痕。

## 0. 使用总则（R1 开工必读）

1. **四表是唯一接口真源与唯一权威（v0.3.2）**：R1 各章只能通过行编号引用本表，例如 `〔R0:C-01/H-03〕`、`〔R0:C-02/SYS-0010〕`、`〔R0:C-03/SAVE-18〕`、`〔R0:C-04/STG-2〕`。**不得**在自己章内重新定义字段偏移、位域、`SystemId` 数值、crate 依赖方向、存档段号、阶段预算数字；需要引用时写“见本表编号”，正文只在必要处复述语义。字段/`SystemId`/阶段/分频/crate/存档段号/预算以本文件为**唯一权威**；`DECISIONS-BASELINE.md` §4 已改为指向本文件 `§C-0x` 的索引。
2. **编号稳定性**：编号一经发布不改语义，只做“废弃（deprecated）+ 新编号”或新版本递增。删除行必须保留空号并注明 `deprecated in vX.Y`，防止旧引用悬空。v0.2 保留 v0.1 全部已发布编号（`C-01/H-*`、`C-02/SYS-0001..008A`、`C-03/CRATE-01..14`、`C-03/TYPE-01..22`、`C-03/SAVE-00..22`、`C-04/STG-*` 等），只做追加（`SYS-008B..0094`、`TYPE-23..34`、`BEVY-01/ENV-01`）与数值口径修订（C-04 预算见 §4.2.1）。
3. **数字状态戳**：本表所有数量、内存、耗时数字均带口径与状态：`【实测 EV-Pxx】`、`【推算】`、`【引用 R-WG/PB】`、`【设计冻结】`、`[待实测 GAP-Pxx]`。**设计冻结**表示“R1 必须照此写、不得改数”，不等于已达标；CI 是否已激活见 C-04 硬门禁表。
4. **冲突优先级**：主进程裁决（`CONFLICT_ADJUDICATION.md`，含 §F v0.2 裁决）＞ 本 R0 表（唯一权威）＞ PB / R-WG / R-SA 等研究稿 ＞ `DECISIONS-BASELINE.md` §4 旧索引（仅历史）＞ 旧草案。发现本表与裁决冲突，停止写作并写 INBOX，不自行调和。
5. **本表覆盖的已裁决要点**：A-01/D-01（16 B 热层、三层扩展；D-01r/A-01r 修订见 §F-13）、A-02（稀疏元素层；`wb_world::elem` 为 `wb_world` 模块，非独立 crate）、A-03（尺度→概率门）、D-02（DetL1/DetL2/DetL3 确定性；D-02r 积分默认关见 §F-14）、D-03（分层 crate + `wb_api`；Bevy 0.20.1）、D-04（P2 主机排序锁步；D-04r 门控见 §F-15）、D-05（T0–T3 经济）、D-06（寻路与空间索引；固定工作量配额见 `C-04/PATH-01`）、D-07（生态三层；D-07r 见 §F-16）、D-08（D-08r 边界见 §F-19）、D-09（脚本边界；`wb_script` 保留不创建）、D-10（PB 为性能数字唯一来源）；I-01（B adopted，C-lite/D deferred）、I-02（B0 adopted：数据权重表机制，无新 crate）、I-03（B 分阶段；`wb_data` 不改名）。
6. **v0.2/v0.3 关键口径速查**：`wb_script` = 保留名、不创建（active crate 13 + reserved 1）；`wb_data` 名称不变；`SystemId` 补登 `WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM`（`SYS-008B..0091`）与 `RELATION/MOOD/REPRO`（`SYS-0092..0094`，来源 r1-ch06），`BATTLE` 拆为 `COMBAT`（阶段 6）+ `WAR`（阶段 7）；阶段统一为 **8 阶段 + `Publish` I/O 子步**（不写 9 阶段）；存档段统一 **0–22**（`jobs_ops` 段 11；BL-C-26 的 23–28 作废）；时间轮 **4096 桶**；C-04 预算给出“常规负载/峰值负载”两列（1024² 常规 2.32 ms / 峰值 4.00 ms；PathQueue 1.0 ms 为峰值上限，常规 0.2–0.4 ms 摊销；规划峰值 0.80 ms＝4u 0.30＋4p 0.50）。**v0.3 闭合**：`INTEGRATE` 默认关＋`DeferredSettlement` 回退；P2 锁步门控（`C-03/NET-01`）；`EVO` 改为 `Background/Periphery` 持久分区；`world_hash` 懒层规范化（`C-01/INV-09`）；确定性等级统一 `DetL1–3`／模拟档位 `LOD0–LOD3`；路径固定工作量配额 `C-04/PATH-01`；脚本预算按 M-05（P3 条件预留 ≤0.4 ms）；`Price(i64)`。

---

## 1. C-01 每格字段注册表（Cell Registry v0.3.2）

> 编号前缀 `C-01`。权威范围：`wb_world::chunk` 的每格字段、位域、暖层/元素层/派生层、不变量与 `size_of` 断言。**语义与 D-01 一致；字段/位域/偏移以本节为唯一权威**（D-01r/A-01r 修订见 `CONFLICT_ADJUDICATION.md` §F-13）；任何新增每格字段必须先改本节并递增版本。
> **v0.2/v0.3 冻结说明**：本节字段布局、偏移、位域与 v0.1 **逐字节一致、编号全部稳定**（v0.2/v0.3 未改字段）；`TerrainBase` 12 字段（含 `resource`）、零填充 16 B、`state[7:4]=stage`、`flags.SNOW`、`TerritoryChunk`（`C-01/W-03`）为**唯一口径**。A-01 早期 10 字段清单、D-01 11 字段清单、theme-01/02 的 `flags.FIRE/ICE/rsv` 写法均作废；**WX-02 对 `state` 位 4–7 与 `flags` bit7（`FLOOD`）的占用申请被拒绝/延后**（`state[7:4]` 已冻结为 `stage`，`flags` bit7 为 `SPARE7` 预留，不得编码）。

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
| `C-01/W-01` | `EcoDynamic`（64×64 懒分配） | 基础 **2 B/格**：`grazed [u8;4096]`＋`recover [u8;4096]`；可选第 3 字节 `aux [u8;4096]`（默认不分配，分配后 3 B/格） | 块内任一格 `grazed>0` 或 `recover>0` 或 `aux` 非空；全零且无恢复需求时可释放（必须走唯一写入口并清 dirty） | `grazed`：采食压力 0–255，**每 10 tick 衰减 1（统一口径；theme-02 的 4 tick 作废）**；`recover`：恢复剩余季度 0–255（最大 5 年＝20 季，按 100 tick/季换算）；`aux`（可选）：如土壤扰动/肥力，语义须另立子编号后方可启用 | 04 生态（R-WG §1.1.3 的 `ChunkWarm` 表示被升级为 64×64 统一块；逻辑等价） | ✓ 稀疏/RLE，进 `world_hash`（已分配部分，按 INV-09 规范化） |
| `C-01/W-02` | `ElemChunk`（32×32 懒分配） | **4 B/格**持久：`kind [u8;1024]`＋`aux [u8;1024]`＋`temp_cx10 [i16;1024]`＝4 KiB/块；另有瞬态 `moved [u64;16]`＝128 B/块（0.125 B/格），每 tick 重建、**不入档、不入每格预算** | 块内任一格 `kind != 0`（Empty）；消空后可回收（按 19 章生命周期规则） | `kind`：`ElemKind`（0＝Empty，v1 24 种，u8 上限 255）；`aux`：生命/朝向/颜色变体/元素私有标志；`temp_cx10`：0.1 °C 元素温度 | 19 元素物理（`wb_world::elem`），不占热层 | ✓ 独立子区（18C），进 `world_hash` |
| `C-01/W-03` | `TerritoryChunk`（可选暖层） | **5 B/格**（`settlement_owner u32`＋`dist u8`），仅聚落块分配 | 有聚落的块 | `settlement_owner`：`SettlementId`（0＝无）；`dist`：传播距离缓存，派生可重算 | 08 聚落/疆域 | 仅 `settlement_owner` 入档；`dist` 不入档、不入哈希 |
| `C-01/W-04` | `Burns` 稀疏表 | `BTreeMap<Cell, BurnState>`（与坐标键全序；不按格摊销常驻） | 仅燃烧中格 | 火寿命/燃料/风向量等；与 `state.fire==1` 一一对应 | 04 火/阶段 2 | ✓（稀疏） |
| `C-01/W-05` | `HeatSources` 稀疏表 | `BTreeMap<Cell, i16>`（局部热源：熔岩/火/神力） | 有局部热源格 | 不存每格热层；与 `ElemChunk.temp_cx10` 协同；经 19 桥接口读写 | 19/21 | ✓（稀疏） |

**`C-01/W-06` 懒分配地址与确定性**：`EcoDynamic` 索引由 `(y>>6, x>>6)` 得到，`ElemChunk` 由 `(y>>5, x>>5)` 得到；世界持 `Vec<Option<Box<...>>>`（按固定行主序分配）或等价的确定性映射，**禁止**把 `HashMap` 迭代顺序带入裁决。分块回收只发生在阶段 8 的 `DeferredOps` 中，且必须在存档前落定。**v0.3 哈希规范化**：全零的已分配暖层/元素层块在 `world_hash` 前按未分配处理（或阶段 8 确定性压实），保证同一语义状态不因分配历史不同而哈希不同（`C-01/INV-09`）；暖层分配位图入段 10 `chunks_state`，不入 `world_hash`；保留位/`SPARE4`/`SPARE7` 恒 0 并断言。

### 1.5 派生层（不入热层、不入档、不入 `world_hash`）

| 编号 | 派生量 | 形态/体积 | 重建方式 | 约束 |
|---|---|---|---|---|
| `C-01/D-01` | `shadow`（雨影） | `Vec<i8>`，1 B/格（1024²＝1 MiB） | 读档/编辑后由全图 `sweep` 一次重建（1024² 约 2–4 ms【推算】） | 不存档、不入哈希；04 编辑时用 `new−old` 差值，受影响线保留旧值至 `flush`；不得把雨影写进 `moist` 之外的每格字段 |
| `C-01/D-02` | `river_flow` | **删除** | 由 `flow_dir` 等级＋`RiverClass`＋`gen_t` 现场计算/查表 | 04 不得再建 `WorldMap.river_flow`；需要时用派生查询接口 |
| `C-01/D-03` | 有效温度/季节项 | 粗格 `ClimateGrid`＋`lapse` 查询 | 由 `ClimateGrid`、`elev` 与局部热源合成 | 不回写 `temp`（`temp` 只是基准温度）；**`lapse_c_per_m = 0.35` 保持 `climate.ron` 可配（v0.3.1 T-11 校正；`[设计]`）；轻物理+数据表群系为我方设计模型，非物理复现；高程量程以 03 的 `i16`/`elev_range_dm` 为准** |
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
| `C-01/INV-03` | `biome < BIOME_COUNT`（v1 为 26）；`elev/water` 在各自物理范围；`flow_level==0 → dir==0`；`flags & 0b11 != 0b11` | 调试断言＋属性测试；生成后全图校验 |
| `C-01/INV-04` | `state.fire==1` ⇔ `Burns` 有同格条目；`state` 保留码 3 永不出现；`flags.FRESH` 仅当 `water>0`（生成器/编辑校验例外按 03 规则） | 不变量测试 `cell_state_burn_equiv`、编辑事务回滚测试 |
| `C-01/INV-05` | 任意写热层字段必须经 `set_*` 唯一入口并 bump `Chunk.revision`、置 `dirty`；`revision` 是完整 `u64`（缓存失效键） | 代码审查＋`#![deny(clippy::...)]` 封装；CI 搜索旁路写（禁止 `pub` 字段直写） |
| `C-01/INV-06` | 暖层仅 allocated 块入档/入哈希；未分配等价于全零；allocated 块内数据与“稠密全零”结果逐字节等价（稀疏不改变仲裁） | 往返测试 `warm_sparse_roundtrip`、全零等价测试 |
| `C-01/INV-07` | 元素层不占热层预算：`size_of::<ElemChunk>() == 4096`（持久部分；`moved` 为瞬态）；每块 32×32；仅活跃块计入内存预算 | 结构大小断言＋基准脚本 `active_elem_chunks` 统计 |
| `C-01/INV-08` | 热层 1024²＝16 MiB、2048²＝64 MiB；暖层最坏 2 B/格（`grazed+recover`），若启用 `aux` 第三字节则另计 1 B/格；元素层 4 B/格（仅分配块）；`shadow`/`NPP` 不计入热层 | `wb_headless bench` 内存分项；PB §3.1 对照检查 |
| `C-01/INV-09` | **懒分配层哈希规范化（v0.3）**：`world_hash` 计算/存档前，已分配但全零的暖层/元素层块**按未分配处理**（或在阶段 8 确定性压实后再哈希）；`flags.SPARE4/SPARE7`、`state` 保留码、元素 `kind=Empty` 块与未分配块语义等价；所有保留位/填充位恒 0（写入即断言失败）；暖层分配位图入段 10 `chunks_state`，但**不直接入 `world_hash`**（只哈希规范化后的语义内容） | 测试 `warm_sparse_hash_equiv`（allocated-zero vs unallocated 哈希相等）、`elem_empty_hash_equiv`、`save_load_hash_equiv`；CI 属性测试 |

**存档口径**：热层按 `Chunk` 分块、按字段字节平面 RLE/压缩后写入段 18（见 C-03/SAVE-18）；未压缩 1024² 热层 16 MiB 已超默认档 8 MiB 存档上限，因此地形压缩是**必选前提**（GAP-P13 `[待实测]`）。`world_hash` 覆盖：12 个热层字段＋已分配暖层数组＋`ElemChunk` 持久部分；不含 `shadow`、`dist`、`corner_*`、NPP 等派生缓存，不含未分配暖层零值占位，亦不含 `TerrainBase` 的填充字节（本布局无填充）。**v0.3 规范化**：已分配但全零的暖层/元素层块按未分配处理（或阶段 8 确定性压实后再哈希，`C-01/INV-09`），保证“allocated-zero ≡ unallocated”与存读档哈希相等；保留位/`SPARE4`/`SPARE7` 恒 0。

---

## 2. C-02 系统 ID / 阶段 / 分频注册表（Schedule Registry v0.3.2）

> 编号前缀 `C-02`。权威范围：10 Hz 逻辑刻、8 阶段顺序、`SystemId` 全表、`FreqSpec` 与 `freq.ron`、时间轮、确定性派生规则。R1 不得另设编号；新增系统只能取未用号并在本表登记。

### 2.1 时间基准与 8 阶段（C-02/STAGE）

- `Tick(pub u64)`，tick 从 0 起单调递增；**1×＝10 tick/s＝100 ms/tick**；倍速＝每帧多跑整数 tick，不改 dt（DR-05、R-SA §1.3）。`1 年＝400 tick`、`1 季＝100 tick`、`DAY_TICKS＝240`。
- **生成期 / Genesis 子种子槽**：`StageSeeds[0..31]` 属于 `WORLDGEN`（`SYS-0001`，非 tick、一次）；槽 0–15＝世界生成 17 步固定步骤，**槽 16=`GEN_HISTORY`**（Genesis 宏观历史生成，v0.3.2 登记，R2I-0175），槽 17–31 预留；槽值派生式与 attempt 子种子见 §2.4。
- 单步（step）的 8 阶段固定顺序，`Phase` 判别值即顺序；阶段 1/5/6/7/8 串行唯一写者，阶段 2/3/4 可在分区内并行但必须“只读输入→分区私有缓冲→固定顺序合并”。
- **8 阶段 vs 9 步统一（v0.2）**：本表固定 **8 个模拟阶段**（`Phase` 判别值 1..=8）+ **1 个 `Publish` I/O 子步**（`C-02/STAGE-IO`，不是第 9 个模拟阶段）。PB §3.3、旧 02 §4 与 13 §1.4 的 9 行（含 `publish` 行）是**子步映射/预算行**，不得写成“9 阶段/9 步”；`FreqSpec.phase_in_step` 只取 `1..=8`。任何章引用阶段数一律写“8 阶段（+ `Publish` I/O 子步）”。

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
| `C-02/SYS-0001` | 0x0001 | `WORLDGEN` | 非 tick（生成期） | 一次；按 `StageSeeds[0..31]` | `BUD-GEN` | 生成期 17 步，每步独立子种子（槽 0–15）；`content_hash` 金值；旧名 `WORLD_GEN`/`WorldGen` 为别名（见 §2.2.1）；**v0.3.1（T-14）：水力侵蚀默认 `erosion=none`（保留参数/预算；开启须升 `GEN_VERSION` 并重录生成金值）**；**v0.3.2：槽 16 登记 `GEN_HISTORY`（Genesis，派生式见 §2.4）** | 03 |
| `C-02/SYS-0002` | 0x0002 | `COMMAND_INPUT` | 1 Command | 1 / — | `BUD-CMD` | 仅命令去重/排序；不取随机；`seq/epoch` 规则 | 12 |
| `C-02/SYS-0003` | 0x0003 | `POWER` | 1 Command | 1 / — | `BUD-CMD` | 神力解析/落点抽样用 `stream(seed, POWER, seq, tick, salt)`；纯 `resolve` | 21 |
| `C-02/SYS-0004` | 0x0004 | `SCRIPT` | 1/4/6 决策边界（**保留未启用**） | 事件驱动 | `BUD-SCRIPT`（保留键） | **v0.2：`wb_script` 保留名、不创建（I-01 裁决 B adopted，C-lite/D deferred）**；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/H01–H19）；重访通过前不得调用；若启用：脚本不持世界、`derive_seed(world_seed, script_id, entity, tick, purpose)`、失败回退 | 23/20 |
| `C-02/SYS-0010` | 0x0010 | `FIRE` | 2 Environment（2a） | 1 / —（仅含 `Burns` 的活跃块） | `BUD-ENV-A` | 整数 `SPREAD_LUT`＋千分比概率；`state.fire` 唯一写入；`Burns` 同步 | 04 |
| `C-02/SYS-0011` | 0x0011 | `WATER` | 2（2a） | 1 / —（活跃块） | `BUD-ENV-A` | 水深/枯水/冰态切换；`p=v/40` 概率门；不得用浮点 | 04 |
| `C-02/SYS-0012` | 0x0012 | `ELEM` | 2（2b） | 1 / 活跃元素块；超限块轮转 | `BUD-ENV-B` | `hash(seed, ELEM, cell, tick, salt)` 独立流；活跃格上限 64k@1024²；欠账 `elem_backlog` | 19 |
| `C-02/SYS-0013` | 0x0013 | `AIR` | 2（2b） | 1（活跃块）/4（全图低频） | `BUD-ENV-B` | 粗格 **`CELL=4` 双缓冲（v0.3 冻结：首版/默认采用 `CELL=4`，1024²→256²；16×16 瓦片粗格列为 Phase 2 重访候选，若启用须走变更流程同步 C-01/W-02、C-04/MEM 与 ENV-02 上限）**；`A-03` 尺度换算；块内固定扫描序 | 19 |
| `C-02/SYS-0014` | 0x0014 | `HEAT` | 2（2b） | 1（活跃块）/4（全图低频） | `BUD-ENV-B` | 热传导/相变；四阈值 LUT；热容加权整数；与 `AirField` 合并存储 | 19 |
| `C-02/SYS-0015` | 0x0015 | `WEATHER` | 2（2a） | 8（平流）/ 40（全球态重抽与格效果） | `BUD-ENV-A`（子帽 ≤0.13 ms【设计】） | 全局 `WeatherState`＋≤24 `WeatherCell`；只改 `moist`/`SNOW`；不改 `shadow` 与 `temp` 基准；`stream(seed, WEATHER, 0, tick, salt)` | 21 |
| `C-02/SYS-0016` | 0x0016 | `HAZARD` | 2（2a） | 1（事件驱动，活跃灾害） | `BUD-ENV-A` | 统一稀疏 `Hazard` FSM；所有地形改动走 `WorldMap::edit`；独立 `HazardId` | 21 |
| `C-02/SYS-0017` | 0x0017 | `CLIMATE` | 2（2a，名义） | 100（季节切换）/ 懒重建 | `BUD-ENV-A`（四季切换峰值另计） | 粗格 `ClimateGrid` 256²/128²；写 `state.ice`/`flags.SNOW`/`moist`；季节边界只在 100 tick | 04 |
| `C-02/SYS-0018` | 0x0018 | `INTEGRATE` | 2（2a） | 8 / 按块坐标错相；**默认关闭（`enabled=false`）** | `BUD-ENV-A` | 非活跃块闭合积分；切换回精算前 `catch_up`；**v0.3（D-02r/T-01）：默认关闭；默认档 P1 只启用“脏块跳过＋分频”；仅 `integrate_equals_stepwise`（DA-11/D9 严格逐字节相等，同 tick `world_hash` 相等）通过后启用；未通过/未实测时 fallback=`DeferredSettlement`（每 tick 同函数、固定工作量分帧，只推迟完成不改语义）；误差界只作观测，不得替代 D9 哈希相等** | 04/13 |
| `C-02/SYS-0019` | 0x0019 | `REHYDRO` | 2（2a，事件） | 事件驱动（编辑批次合并） | `BUD-ENV-B` | 局部重算水文/雨影；只在编辑批处理；不得运行期逐 tick 触发 | 03 |
| `C-02/SYS-0020` | 0x0020 | `PERCEPTION` | 3 Perception | 2–4 / Hash（按物种 `think_rate`） | `BUD-PER` | 只读世界→分区 `Cue/Observation`；每 tick 查询上限；`stream(seed, PERCEPTION, entity, tick, salt)` | 05 |
| `C-02/SYS-0021` | 0x0021 | `COMMUNICATION` | 3 Perception | 4 / Hash | `BUD-PER` | 消息/听觉/流言投递；有界；按稳定 ID 排序；不得改世界 | 05/08 |
| `C-02/SYS-0030` | 0x0030 | `PLANNING` | 4 Planning | 1–4（按 LOD）/ Hash | `BUD-PLAN` | 效用/Job 选择/小 FSM；Q12/千分比；不读浮点；按稳定 ID 序 | 05/06 |
| `C-02/SYS-0031` | 0x0031 | `STEER` | 4 Planning | 1–2 / Hash | `BUD-PLAN` | 局部转向；`DIR8` 表＋Q12；影响图只作打分，不进路径代价 | 05/09 |
| `C-02/SYS-0032` | 0x0032 | `PATH` | 4 Planning | 1 / 分帧；每请求单片 64 扩展 | `BUD-PATH`（≤1.0 ms P95 峰值上限/守卫；固定工作量配额见 `C-04/PATH-01`） | A*/流场请求；队列优先级；不依赖 `SystemId` 随机（tie-break 全序）；长距走流场或 32×32 Portal 粗图，`Unknown≠No` | 09 |
| `C-02/SYS-0033` | 0x0033 | `HTN` | 4 Planning | 1 / 4 ms 后台队列；≤128/tick | `BUD-PLAN` | 仅关键个体；超配额延后，不静默丢 | 05 |
| `C-02/SYS-0034` | 0x0034 | `JOB_CLAIM` | 4 Planning | 4 / IdMod | `BUD-PLAN` | 有界匹配（≤20 匈牙利/代价堆）；先匹配后移除；`(owner, job_id)` 释放 | 07 |
| `C-02/SYS-0040` | 0x0040 | `ADJUDICATE` | 5 Adjudicate | 1 / — | `BUD-ADJ` | `OrderKey` 全序；无随机；可行性/占用/抢占检查 | 12/05/07 |
| `C-02/SYS-0050` | 0x0050 | `MOVE` | 6 Move | 1 / — | `BUD-MOVE` | 位置提交；同层同格唯一占用；只对具名/可见个体逐格 | 05/09 |
| `C-02/SYS-0051` | 0x0051 | `CUSTODY` | 6 Move | 1 / — | `BUD-MOVE` | 物品/容器转移与回执；`custody::transfer`；事务内释放预留 | 07 |
| `C-02/SYS-0052` | 0x0052 | `COMBAT` | 6 Move | 1 / — | `BUD-MOVE` | 战斗结算、伤害、死亡事务；整数 `DamageType`；统一 `DeathCause`；**旧 `BATTLE` 的阶段 6 部分（见 §2.2.1）** | 05/06 |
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
| `C-02/SYS-0068` | 0x0068 | `ECONOMY` | 7 Cycle | 40 / IdMod(settlement_id) | `BUD-CYC` | T0 库存池→T1 `Market`（**16 商品 `GoodMap` 为 v1 冻结，扩展槽上限 24**；Q12 定点价格，v0.3：`Price(i64)`，范围 [1, 2^24] 不溢出）；不做一般均衡；09/15 共享 `RecipeDef`/`Stock`/账本（不另起同名类型） | 08 |
| `C-02/SYS-0069` | 0x0069 | `REALM` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 外交/战争评估/科技/忠诚；40 tick 周期 | 08 |
| `C-02/SYS-006A` | 0x006A | `DIPLOMACY` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 条约/使节/关系评估；只产出议案/事实，写入经 `REALM` | 08 |
| `C-02/SYS-006B` | 0x006B | `WAR` | 7 Cycle | 40 / IdMod(realm_id)；战斗每 tick 在 6 | `BUD-CYC` | 战争评估/动员；实际战斗与死亡由阶段 6 `COMBAT` 提交；**旧 `BATTLE` 的阶段 7 部分（见 §2.2.1）** | 08 |
| `C-02/SYS-006C` | 0x006C | `TERRITORY` | 7 Cycle | 16 / IdMod(settlement_id) | `BUD-CYC` | `owner`/`TerritoryChunk.settlement_owner` 更新；整数距离场；两层语义 | 08 |
| `C-02/SYS-006D` | 0x006D | `CULTURE` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 文化/习俗/语言扩散；影响稳定度；随机走本域流 | 08/20 |
| `C-02/SYS-006E` | 0x006E | `FAITH` | 7 Cycle | 40 / IdMod(faith_id) | `BUD-CYC` | 信仰/`Favor`/仪式/教派；**信仰结算 owner＝21 章 `FAITH` 系统（v0.2 裁决；08 章 §4 只引用/读结算事实）**；进段 16D 子区；与 21 神话共享接口 | 21 |
| `C-02/SYS-006F` | 0x006F | `TREATY` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 条约提案/批准/到期；不单独查询世界外状态 | 08 |
| `C-02/SYS-0070` | 0x0070 | `REALM_JOIN` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | 加入/合并/继承议案；人口与领土变更有事实记录 | 08 |
| `C-02/SYS-0071` | 0x0071 | `TAX` | 7 Cycle | 40 / IdMod(realm_id) | `BUD-CYC` | T3 税—国库—稳定度；只读已入账库存；**v0.3：T3 稳定度/税公式由 08 章唯一实现，09 章只消费接口（单写者）** | 08 |
| `C-02/SYS-0072` | 0x0072 | `RTSIM` | 7 Cycle | 10 / Hash((seed+tick)%10) | `BUD-CYC` | 离屏聚落/商队/流言；L3 表；稳定 ID 可展开 | 05/08 |
| `C-02/SYS-0073` | 0x0073 | `LIFE_EVENT` | 7 Cycle | 100 / 事件/季节 | `BUD-CYC` | 宏观/离屏人生事件；否决算术平均≥0.5 阈值、冷却/互斥；`parent_event_id` | 06 |
| `C-02/SYS-0074` | 0x0074 | `SEASON` | 7 Cycle | 100 / 全局 phase=0 | `BUD-CYC` | 季节切换、年度排程分发；对应 `CLIMATE` 的季节边界 | 04/13 |
| `C-02/SYS-0075` | 0x0075 | `YEAR_LEDGER` | 7 Cycle | 400 / 全局 phase=0 | `BUD-CYC` | 年度账本结算；`world_hash` 纳入结算事实 | 04/08 |
| `C-02/SYS-0076` | 0x0076 | `EVO` | 7 Cycle | 400（可选，**默认关 `enabled=false`**）/ Hash(区域, 代, step) | `BUD-CYC` | **v0.3（D-07r）**：Auto-Evo-lite **默认关闭**；可选开启时仅在 `Background/Periphery` **持久分区**（非“离屏”相机语义）每 400 tick 固定工作量批处理；随机 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step, salt)`＋按 `(speciesId, variantId)` 稳定排序归约＋每区域独立子种子；有状态子流仅用于顺序抽样且入档；开启须 `data_hash`/规则版本入档、固定种子 100 代金样 | 04/10 |
| `C-02/SYS-0077` | 0x0077 | `MIGRATION` | 7 Cycle | 100 / Hash(聚落) | `BUD-CYC` | 迁徙/难民 `InTransit/Homeless` 结算；与 06/08 对接 | 06/08/21 |
| `C-02/SYS-0078` | 0x0078 | `AUTO_SAVE` | 8 Event（时间轮） | 固定游戏时间（默认每 400 tick）/ 无随机 | `BUD-EVT` | 自动存档只排进固定游戏时间时间轮；按墙钟触发禁止 | 12 |
| `C-02/SYS-0080` | 0x0080 | `EVENT` | 8 Event | 1 / — | `BUD-EVT` | 事件归档、事实生成、`OrderKey` 排序；append-only | 12/22 |
| `C-02/SYS-0081` | 0x0081 | `FACT_ARCHIVE` | 8 Event | 1 / — | `BUD-EVT` | 事实分页/校验；`Fact` 进 `world_hash`；`Narrative` 不进 | 12/22 |
| `C-02/SYS-0082` | 0x0082 | `CHRONICLE` | 8 Event | 1（追加）/ 汇总仅视图 | `BUD-EVT` | 编年史索引与投影；`SystemId::CHRONICLE`；只读事件史 | 22 |
| `C-02/SYS-0083` | 0x0083 | `NAMING` | 8 Event | 事件驱动 | `BUD-EVT` | 命名/改名；走 `Command`/事实；随机用本域流 | 22 |
| `C-02/SYS-0084` | 0x0084 | `NARRATIVE` | 8 Event（外部提案） | 事件驱动 | `BUD-EVT` | LLM 提案只经 `Command`/裁决；输出进段 21；不进 `world_hash`；无 LLM 时模板 fallback | 24 |
| `C-02/SYS-0085` | 0x0085 | `STATS` | 仅视图 | 25 帧 / — | `BUD-VIEW` | 面板统计；只读快照，不取模拟随机，不进 `world_hash` | 11/13 |
| `C-02/SYS-0086` | 0x0086 | `HASH` | 8 Event | **`StateHash` 轻量：50 tick / 批次后立即；全图 `world_hash`：低频（默认 400 tick 或命令驱动 `HashCadence`）** | `BUD-EVT` | `StateHash`（轻量增量）≠ `world_hash`（全图事实哈希）；**v0.3.1（M-08-2）：禁止每 50 tick 全图 `world_hash`（实测 1024²≈23.2 ms、2048²≈93.7 ms，会致帧尖峰；不计入 `GATE-09` P99）**；`PartsHash` 分部件；纯函数 `blake3`（禁全图 FNV）；不消费随机；改变世界事实的 `Fact` 才进 `world_hash`，叙事/诊断类不进 | 12 |
| `C-02/SYS-0087` | 0x0087 | `SAVE` | 8 Event | 事件驱动 | `BUD-EVT` | 存档/校验/迁移；段 0–22 写读；不取随机；退出时落盘 | 12 |
| `C-02/SYS-0088` | 0x0088 | `PUBLISH` | 8 Event（I/O 子步） | 1 / — | `BUD-PUB` | 只发脏 ID/三缓冲差量；不写世界、不消费模拟随机 | 02/10/12 |
| `C-02/SYS-0089` | 0x0089 | `STORY_SIFT` | 8 Event（只读） | 事件驱动/400 | `BUD-EVT` | 故事筛选/投影；只读事件账本；不写权威状态 | 22 |
| `C-02/SYS-008A` | 0x008A | `DIAGNOSTIC` | 仅视图/调试 | 事件驱动 | `BUD-VIEW` | 调试面板、desync 取证；不进入裁决与 `world_hash` | 11/14 |
| `C-02/SYS-008B` | 0x008B | `WIND` | 2 Environment（2a） | 8 / Hash（与 `WEATHER` 平流同频） | `BUD-ENV-A` | **v0.2 补登**：风场方向/强度抽样；取代 `hash(world_seed,"wind")`/`Wind`（BL-C-08）；`stream(seed, WIND, 0, tick, wind_dir_tag)` 与按块 `stream(seed, WIND, bx, by, tick>>7, salt)`；驱动 `sweep_line` 与湿度/火蔓延；只写天气/风场，不写 `temp` 基准；**v0.3.1（T-10）：v1 单一 `wind.dir`（默认 West）；3 风带（`wind_belt_mode=1`）列 P1 重访，不阻塞 `WIND` 周期 8 落地** | 04/21 |
| `C-02/SYS-008C` | 0x008C | `IGNITE` | 7 Cycle（事件/季节） | 40 / IdMod(household_id)，事件驱动 | `BUD-CYC` | **v0.2 补登**：06 §4.4 火种户抽样（保留现名 `Ignite`→`IGNITE`）；`stream(seed, IGNITE, household_id, tick, salt)`；只产出点火命令，火状态写入仍归 `FIRE` | 06 |
| `C-02/SYS-008D` | 0x008D | `SPAWN` | 6 Move（经 `DeferredOps`） | 事件驱动 / — | `BUD-MOVE` | **v0.2 补登**：R-SA SA-04 生成/投放；新增实体写 `DeferredOps`，阶段 6 末/阶段 8 统一应用；不得在阶段 3/4 增删实体；随机用 `stream(seed, SPAWN, batch_or_entity, tick, salt)` | 05/07/21 |
| `C-02/SYS-008E` | 0x008E | `PATH_TIE` | 4 Planning | 1 / — | `BUD-PATH` | **v0.2 补登**：R-SA SA-04 A* 平局 tie-break 专用流；优先稳定全序 `(f_cost, h_cost, cell_rowmajor, perm_id)`，仅在仍需哈希平局时用 `stream(seed, PATH_TIE, entity, tick, salt)`；不改变路径合法性 | 09 |
| `C-02/SYS-008F` | 0x008F | `RUMOR` | 7 Cycle | 10 / Hash | `BUD-CYC` | **v0.2 补登**：R-SA SA-04 流言内容/扩散抽样；与 `COMMUNICATION`（投递）和 `RTSIM`（离屏表）分工；有界、按稳定 ID 排序；不写权威世界状态 | 05/08 |
| `C-02/SYS-0090` | 0x0090 | `CONTENT_GEN` | 非 tick（内容/变体生成期） | 一次/事件驱动；不占模拟 tick | `BUD-GEN` | **v0.2 补登**：R-SA SA-04 内容生成/变体（物种变体、名字库、图标/素材派生等）；生成期/加载期执行，结果固化入 `wb_data` 数据表并进 `content_hash`；运行期不得调用 | 20/03 |
| `C-02/SYS-0091` | 0x0091 | `DOOM` | 7 Cycle | 40 / IdMod(faith_id 或 realm_id) | `BUD-CYC` | **v0.2 补登**：R-WX 末日脚本评估（原 DECISIONS-BASELINE §4.2 #16 `DOOM`）；只产出议案/事实，世界写入走 `Command`/`WorldMap::edit`；随机用 `stream(seed, DOOM, faith_id, tick, salt)` | 21 |
| `C-02/SYS-0092` | 0x0092 | `RELATION` | 7 Cycle | 40 / IdMod(person_id 或 household_id) | `BUD-CYC` | **v0.2 补登（来源 r1-ch06）**：关系边漂移/衰减/印象更新（父母/配偶/子女/关系边表，段 8 `kin_edges`）；有界、按稳定 ID 排序；随机用 `stream(seed, RELATION, person_id, tick, salt)`；不改名/不另立；owner 06/22（v0.3 校正：原 06/16 的 16 系主题编号，改为章号 22 宏观历史与叙事） | 06/22 |
| `C-02/SYS-0093` | 0x0093 | `MOOD` | 7 Cycle | 8 / IdMod(person_id) | `BUD-CYC` | **v0.2 补登（来源 r1-ch06）**：情绪/心情脉冲与衰减（`MoodState`/`MemorySlots` 维护）；与 `NEEDS`（4 tick）分工，不写 `NEEDS` 需求列；千分比整数；随机用 `stream(seed, MOOD, person_id, tick, salt)` | 06 |
| `C-02/SYS-0094` | 0x0094 | `REPRO` | 7 Cycle | 40 / IdMod(household_id) | `BUD-CYC` | **v0.2 补登（来源 r1-ch06）**：生育/受孕抽样与出生事件（40 tick 基准，与 BL-C-11 生育周期一致）；产出 `SPAWN` 命令/`DeferredOps`；随机用 `stream(seed, REPRO, household_id, tick, salt)`；`NAMING` 仍为 `SYS-0083` | 06 |
| `C-02/SYS-8000` | 0x8000–0xFFFF | `MOD(id)` | 由 Mod 声明（静态登记） | 由 `freq.ron` overlay 登记 | 归属其阶段预算 | 仅加载器分配；Mod 不得使用 0x0001–0x7FFF；未登记不得调用模拟随机 | 23 |

**保留区**：`0x0005–0x000F`、`0x001A–0x001F`、`0x0022–0x002F`、`0x0035–0x003F`、`0x0041–0x004F`、`0x0055–0x005F`、`0x0079–0x007F`、`0x0095–0x009F` 在 v0.2 未分配（v0.2 已将 `0x008B–0x0091` 分配给 `WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM`，`0x0092–0x0094` 分配给 `RELATION/MOOD/REPRO`）；只能由主进程按变更流程分配，不得被章节私自占用。**总计 74 行**（核心 73 + Mod 区间 1），其中 v0.2 新增 10 行（`SYS-008B..0094`）。

#### 2.2.1 别名映射与已废弃旧编号（C-02/ALIAS，v0.2）

| 旧名/旧编号（来源） | 规范 `SystemId` | 说明 |
|---|---|---|
| `BATTLE`（12 §2 旧 #7；08 L394） | `COMBAT` `0x0052`（阶段 6）＋ `WAR` `0x006B`（阶段 7） | v0.1 已拆分；**不再存在 `BATTLE` 单号**；战斗结算/死亡在 `COMBAT`，战争评估/动员在 `WAR` |
| `WORLD_GEN` / `WorldGen`（DECISIONS-BASELINE §4.2 #17；03 L134） | `WORLDGEN` `0x0001` | 别名，不另立编号 |
| `Fire`（04 L222） | `FIRE` `0x0010` | 大小写统一全大写 |
| `Wind`（04 L120 `hash(world_seed,"wind")`） | `WIND` `0x008B` | 改走 `stream(seed, WIND, …)`（BL-C-08） |
| `Steer`（05 L292） | `STEER` `0x0031` | 大小写统一 |
| `Ignite`（06 L540） | `IGNITE` `0x008C` | 保留现名转大写 |
| `Spawn`（R-SA SA-04） | `SPAWN` `0x008D` | 新增 |
| `PathTie`（R-SA SA-04） | `PATH_TIE` `0x008E` | 新增 |
| `Rumor`（R-SA SA-04） | `RUMOR` `0x008F` | 新增 |
| `ContentGen`（R-SA SA-04） | `CONTENT_GEN` `0x0090` | 新增 |
| `Doom`（R-WX） | `DOOM` `0x0091` | 新增 |
| `Relation`（r1-ch06） | `RELATION` `0x0092` | 新增（v0.2 补登） |
| `Mood`（r1-ch06） | `MOOD` `0x0093` | 新增（v0.2 补登） |
| `Repro`（r1-ch06） | `REPRO` `0x0094` | 新增（v0.2 补登）；`NAMING` 仍为 `0x0083` |
| `DECISIONS-BASELINE §4.2` 的十进制 1–30 编号 | 全部作废（历史索引） | 一律以本表十六进制 `C-02/SYS-*` 为唯一编号；§4.2 已改为指向本表 |

#### 2.2.2 `SystemId` 总表 ↔ 分频注册表 `freq.ron` 一致性检查（C-02/SYNC，v0.2）

**校验规则（加载期与 CI 双重）**：① `freq.ron` 每条 `FreqSpec.sys` 必须存在于 §2.2 总表，且 `phase` 等于该行“归属阶段”编号（1..=8）；② 每个**周期系统**至少 1 条 `FreqSpec`（同 `SystemId` 多档用 `variant` 区分）；③ `period` 取冻结允许表（1/2/3/4/8/10/16/40/50/100/400；事件驱动用 `period=0` 且不生成周期条目）；④ `budget` 必须指向 §4.3 的 `BUD-*` 键；⑤ `sys` 唯一 `(sys, variant)`；⑥ CI 脚本 `check_contracts.py` 断言：SystemId 数值无重复、核心区间单调、别名目标存在、阶段只取 1..=8、上述映射双向完整；⑦ 非周期/事件驱动/仅视图/非 tick 系统列入下表“例外”，**不得**被误判为缺失。

| 阶段 | 周期系统（默认 `period`/错峰，以 §2.2 与 `freq.ron` 为准） | 必须生成 `FreqSpec` | 例外（不生成周期条目，原因） |
|---:|---|---|---|
| 1 Command | `COMMAND_INPUT`(1)、`POWER`(1) | 2 | `SCRIPT`（保留未建，I-01） |
| 2 Environment | `FIRE`(1)、`WATER`(1)、`ELEM`(1)、`AIR`(1 + variant 4)、`HEAT`(1 + variant 4)、`WEATHER`(8 + variant 40)、`CLIMATE`(100)、`INTEGRATE`(8/Hash)、`WIND`(8/Hash) | 9 个系统（含多档） | `HAZARD`、`REHYDRO`（事件驱动，`period=0`） |
| 3 Perception | `PERCEPTION`(2/3/4 三档/Hash)、`COMMUNICATION`(4/Hash) | 2 个系统（PERCEPTION 3 条） | — |
| 4 Planning | `PLANNING`(1–4/Hash)、`STEER`(1–2/Hash)、`PATH`(1/分帧)、`HTN`(1/≤128 配额)、`JOB_CLAIM`(4/IdMod)、`PATH_TIE`(1) | 6 | — |
| 5 Adjudicate | `ADJUDICATE`(1) | 1 | — |
| 6 Move | `MOVE`(1)、`CUSTODY`(1)、`COMBAT`(1)、`JOB_EXEC`(1)、`DEFERRED`(1) | 5 | `SPAWN`（事件驱动/`DeferredOps`，`period=0`） |
| 7 Cycle | `ECOLOGY`(4)、`VEGETATION`(10)、`GRAZE`(10)、`NEEDS`(4)、`FAMILY`(8)、`SETTLEMENT`(16)、`JOB_CYCLE`(16)、`TRADE`(16)、`ECONOMY`(40)、`REALM`(40)、`DIPLOMACY`(40)、`WAR`(40)、`TERRITORY`(16)、`CULTURE`(40)、`FAITH`(40)、`TREATY`(40)、`REALM_JOIN`(40)、`TAX`(40)、`RTSIM`(10/Hash)、`LIFE_EVENT`(100)、`SEASON`(100)、`YEAR_LEDGER`(400)、`EVO`(400，默认关)、`MIGRATION`(100)、`IGNITE`(40/事件)、`RUMOR`(10/Hash)、`DOOM`(40)、`RELATION`(40)、`MOOD`(8)、`REPRO`(40) | 30 | —（`EVO` 关闭时仍保留条目并置 `enabled=false`） |
| 8 Event | `AUTO_SAVE`(400 固定游戏时间/时间轮)、`EVENT`(1)、`FACT_ARCHIVE`(1)、`CHRONICLE`(1)、`HASH`(50)、`PUBLISH`(1，I/O 子步)、`STORY_SIFT`(事件 + variant 400) | 7 | `SAVE`、`NAMING`、`NARRATIVE`、`DIAGNOSTIC`（事件驱动/仅视图，`period=0`） |
| 非 tick | `WORLDGEN`(生成期一次)、`CONTENT_GEN`(内容/变体生成期)、`STATS`(仅视图 25 帧) | 0 | 全部不生成 `FreqSpec`（非模拟阶段） |
| Mod | `MOD(id)` `0x8000–0xFFFF` | 由 Mod overlay 声明 | 未声明不得调用模拟随机 |

**合计核对**：总表 74 行 = 周期系统 2+9+2+6+1+5+30+7 = **62 个系统**（含多档 variant 条目）+ 事件/保留/仅视图/非 tick 例外 11（`SCRIPT/HAZARD/REHYDRO/SPAWN/SAVE/NAMING/NARRATIVE/DIAGNOSTIC/WORLDGEN/CONTENT_GEN/STATS`）+ Mod 区间 1。`freq.ron` 草案（§2.3）必须覆盖上表“必须生成”列；缺失或阶段不一致即加载失败（`FreqTableError`）。

### 2.3 分频注册表（C-02/FREQ）与 `freq.ron` 草案

**`FreqSpec`（`wb_core::sys`）与 `due` 纯函数**：

```rust
// wb_core/src/sys.rs（契约草案；具体存储由 wb_data 解析 freq.ron 后编译为常量表）
pub struct FreqSpec {
    pub sym: &'static str,    // 符号名（与 freq.ron `sym` 键一致；仅校验/遥测）
    pub sys: SystemId,
    pub variant: u8,          // 同一 SystemId 的多档（如 PERCEPTION 2/3/4 tick）
    pub period: u32,          // tick；1 表示每 tick；0 保留给“事件驱动/不周期”
    pub stagger: Stagger,     // None | IdMod | Hash(u32 salt)
    pub phase_in_step: u8,    // 1..=8，对应 C-02/STAGE-01..08（RON 键 `phase`）
    pub budget_key: &'static str, // 指向 C-04 BUD-*（仅为遥测/守卫，不参与语义；RON 键 `budget`）
    pub enabled: bool,        // 缺省 true；`EVO`（0x0076）与 `INTEGRATE`（0x0018）显式 false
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

**`freq.ron` 草案（逻辑路径 `wb_data/freq.ron`；数值与 C-02/SYS 表一致；完整表由 SYS 表生成，下列为必填核心与示例；v0.3：RON 键 `sym/phase/budget` 对应 `FreqSpec.sym/phase_in_step/budget_key`，`enabled` 缺省 `true`，`EVO`/`INTEGRATE` 显式 `enabled=false`）**：

```ron
// 版本：R0 v0.3；加载后编译为 FREQ_TABLE；加载期校验 sys 唯一 (sys,variant)、period 属于允许表、
// phase ∈ 1..=8 且与 C-02/SYS 归属阶段一致、budget 指向 C-04/BUD-*（见 §2.2.2）。
FreqTable(
  version: 3,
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
    FreqSpec(sym: "HEAT",          sys: 0x0014, variant: 1, period: 4, stagger: IdMod, phase: 2, budget: "BUD-ENV-B"),
    FreqSpec(sym: "WEATHER",       sys: 0x0015, variant: 0, period: 8, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "WEATHER",       sys: 0x0015, variant: 1, period: 40, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "CLIMATE",       sys: 0x0017, variant: 0, period: 100, stagger: None, phase: 2, budget: "BUD-ENV-A"),
    FreqSpec(sym: "INTEGRATE",     sys: 0x0018, variant: 0, period: 8, stagger: Hash(0x494E5445), phase: 2, budget: "BUD-ENV-A", enabled: false), // 默认关；仅 DA-11 严格等价通过后启用；fallback=DeferredSettlement
    FreqSpec(sym: "WIND",          sys: 0x008B, variant: 0, period: 8, stagger: Hash(0x57494E44), phase: 2, budget: "BUD-ENV-A"),
    // 阶段 3：感知（2–4 tick 三档，默认 3）
    FreqSpec(sym: "PERCEPTION",    sys: 0x0020, variant: 0, period: 2, stagger: Hash(0x50455243), phase: 3, budget: "BUD-PER"),
    FreqSpec(sym: "PERCEPTION",    sys: 0x0020, variant: 1, period: 3, stagger: Hash(0x50455243), phase: 3, budget: "BUD-PER"),
    FreqSpec(sym: "PERCEPTION",    sys: 0x0020, variant: 2, period: 4, stagger: Hash(0x50455243), phase: 3, budget: "BUD-PER"),
    FreqSpec(sym: "COMMUNICATION", sys: 0x0021, variant: 0, period: 4, stagger: Hash(0x434F4D4D), phase: 3, budget: "BUD-PER"),
    // 阶段 4：规划与寻路
    FreqSpec(sym: "PLANNING",      sys: 0x0030, variant: 0, period: 1, stagger: None, phase: 4, budget: "BUD-PLAN"),
    FreqSpec(sym: "STEER",         sys: 0x0031, variant: 0, period: 1, stagger: Hash(0x53544545), phase: 4, budget: "BUD-PLAN"),
    FreqSpec(sym: "STEER",         sys: 0x0031, variant: 1, period: 2, stagger: Hash(0x53544545), phase: 4, budget: "BUD-PLAN"),
    FreqSpec(sym: "PATH",          sys: 0x0032, variant: 0, period: 1, stagger: None, phase: 4, budget: "BUD-PATH"),
    FreqSpec(sym: "HTN",           sys: 0x0033, variant: 0, period: 1, stagger: Hash(0x48544E00), phase: 4, budget: "BUD-PLAN"),
    FreqSpec(sym: "JOB_CLAIM",     sys: 0x0034, variant: 0, period: 4, stagger: IdMod, phase: 4, budget: "BUD-PLAN"),
    FreqSpec(sym: "PATH_TIE",      sys: 0x008E, variant: 0, period: 1, stagger: None, phase: 4, budget: "BUD-PATH"),
    // 阶段 5/6：裁决、移动、战斗
    FreqSpec(sym: "ADJUDICATE",    sys: 0x0040, variant: 0, period: 1, stagger: None, phase: 5, budget: "BUD-ADJ"),
    FreqSpec(sym: "MOVE",          sys: 0x0050, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    FreqSpec(sym: "CUSTODY",       sys: 0x0051, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    FreqSpec(sym: "COMBAT",        sys: 0x0052, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    FreqSpec(sym: "JOB_EXEC",      sys: 0x0053, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    FreqSpec(sym: "DEFERRED",      sys: 0x0054, variant: 0, period: 1, stagger: None, phase: 6, budget: "BUD-MOVE"),
    // 阶段 7：周期系统
    FreqSpec(sym: "ECOLOGY",       sys: 0x0060, variant: 0, period: 4, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "VEGETATION",    sys: 0x0061, variant: 0, period: 10, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "GRAZE",         sys: 0x0062, variant: 0, period: 10, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "NEEDS",         sys: 0x0063, variant: 0, period: 4, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "FAMILY",        sys: 0x0064, variant: 0, period: 8, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "SETTLEMENT",    sys: 0x0065, variant: 0, period: 16, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "JOB_CYCLE",     sys: 0x0066, variant: 0, period: 16, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "TRADE",         sys: 0x0067, variant: 0, period: 16, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "ECONOMY",       sys: 0x0068, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "REALM",         sys: 0x0069, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "DIPLOMACY",     sys: 0x006A, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "WAR",           sys: 0x006B, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "TERRITORY",     sys: 0x006C, variant: 0, period: 16, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "CULTURE",       sys: 0x006D, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "FAITH",         sys: 0x006E, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "TREATY",        sys: 0x006F, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "REALM_JOIN",    sys: 0x0070, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "TAX",           sys: 0x0071, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "RTSIM",         sys: 0x0072, variant: 0, period: 10, stagger: Hash(0x52545349), phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "LIFE_EVENT",    sys: 0x0073, variant: 0, period: 100, stagger: None, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "SEASON",        sys: 0x0074, variant: 0, period: 100, stagger: None, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "YEAR_LEDGER",   sys: 0x0075, variant: 0, period: 400, stagger: None, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "EVO",           sys: 0x0076, variant: 0, period: 400, stagger: Hash(0x45564F00), phase: 7, budget: "BUD-CYC", enabled: false), // 默认关；Background/Periphery 持久分区
    FreqSpec(sym: "MIGRATION",     sys: 0x0077, variant: 0, period: 100, stagger: Hash(0x4D494752), phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "IGNITE",        sys: 0x008C, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "RUMOR",         sys: 0x008F, variant: 0, period: 10, stagger: Hash(0x52554D52), phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "DOOM",          sys: 0x0091, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "RELATION",      sys: 0x0092, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "MOOD",          sys: 0x0093, variant: 0, period: 8, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    FreqSpec(sym: "REPRO",         sys: 0x0094, variant: 0, period: 40, stagger: IdMod, phase: 7, budget: "BUD-CYC"),
    // 阶段 8：事件/哈希/发布
    FreqSpec(sym: "AUTO_SAVE",     sys: 0x0078, variant: 0, period: 400, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "EVENT",         sys: 0x0080, variant: 0, period: 1, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "FACT_ARCHIVE",  sys: 0x0081, variant: 0, period: 1, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "CHRONICLE",     sys: 0x0082, variant: 0, period: 1, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "HASH",          sys: 0x0086, variant: 0, period: 50, stagger: None, phase: 8, budget: "BUD-EVT"),
    FreqSpec(sym: "PUBLISH",       sys: 0x0088, variant: 0, period: 1, stagger: None, phase: 8, budget: "BUD-PUB"),
    FreqSpec(sym: "STORY_SIFT",    sys: 0x0089, variant: 0, period: 0, stagger: None, phase: 8, budget: "BUD-EVT"), // 事件驱动
    FreqSpec(sym: "STORY_SIFT",    sys: 0x0089, variant: 1, period: 400, stagger: None, phase: 8, budget: "BUD-EVT"),
  ],
)
```

**时间轮（C-02/WHEEL-01，v0.2 冻结）**：固定 **`WHEEL_BUCKETS = 4096`**（2 的幂；1 桶＝1 tick，覆盖 4096 tick＝10.24 游戏年）。延迟/到期工作（工单超时、冷却、消息过期、重试、生长事件、自动存档 `AUTO_SAVE`）统一入“按到期 tick 分桶的时间轮”，在阶段 1 `Command` 的 `pop_due` 取出（`C-02/STAGE-01`）。桶内按 `(due_tick, category, serial)` 全序；超出窗口的进溢出表 `BTreeMap<u64, Vec<ScheduledOp>>`（或最小堆），随 `now` 推进迁回；`serial` 单调并入档。时间轮桶数组不单独存档：读档后由段 16C 的 `ScheduledOp` 列表按 `due_tick % 4096` 重建（`C-03/SAVE-16`）；`WHEEL_BUCKETS` 变更须走契约变更并升 `data_hash`。**v0.2 以 4096 为准；13 章原 1024 桶 + 溢出表口径作废，R2 统一改引本条。**

**必守周期**（任何 R1 章不得写更短或更长而不改本表）：移动/火/水/战斗＝1；感知＝2–4（`PERCEPTION` 三档，默认 3）；生态＝4；家庭＝8；聚落＝16；政权/经济＝40；季节＝100；年＝400。附加已冻结周期：植被/采食＝10，气候＝100，元素/火/水＝1，空气/热＝1（活跃）/4（全图低频），非活跃块积分＝8，rtsim＝10，风场 `WIND`＝8，流言 `RUMOR`＝10，火种 `IGNITE`＝40（事件/季节），末日 `DOOM`＝40，关系 `RELATION`＝40，情绪 `MOOD`＝8，生育 `REPRO`＝40，`WORLDGEN`/`CONTENT_GEN` 非周期，统计面板 25 帧（仅视图），自动存档＝400 固定游戏时间（时间轮）。**禁止**在代码散落 `if tick % 8 == 0`；周期必须来自 `FREQ_TABLE` 或 `due()`。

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
- **世界生成子种子**：`StageSeeds[slot] = derive_seed(world_seed, WORLDGEN, slot as u64, Tick(0), GEN_STAGE_SALT)`；槽位 0–15 固定为 `MASK, DETAIL, EROSION, HYDRO_EROSION, FLOOD, FLUX, RIVERS, COAST, CLIMATE, MOIST, BIOME, TRANSITION, RESOURCE, FRESH, SITES, ROADS`；**槽 16 固定登记为 `GEN_HISTORY`（Genesis 宏观历史生成，v0.3.2 补登，R2I-0175）**，17–31 预留，`GEN_VERSION` 入档；新增步骤只能取未用槽（`GEN_HISTORY` 槽值即 `StageSeeds[16] = derive_seed(world_seed, WORLDGEN, 16, Tick(0), GEN_STAGE_SALT)`；Genesis 尝试子种子 `attempt_seed(attempt) = derive_seed(StageSeeds[16], WORLDGEN, attempt as u64, Tick(0), GEN_HISTORY_ATTEMPT_SALT)`，`attempt = 0..MAX_ATTEMPTS`（默认 8），`GEN_HISTORY_ATTEMPT_SALT` 为固定标签、非计数器；不新增 `SystemId`，仍用 `WORLDGEN` 域）。
- **脚本/Mod 派生**：`derive_seed(world_seed, SCRIPT, script_id, tick, purpose)` 或 `derive_seed(world_seed, MOD(id), entity, tick, purpose)`；`purpose` 为 Mod/脚本声明的固定标签；Mod 必须用分配的 `SystemId`，不得直接用 `world_seed` 裸哈希。
- **硬规则**：① 阶段 2–8 的裁决只许整数/Q12/Q16/查表/千分比概率，`f32` 不得进裁决与 `world_hash`；② 禁止 `HashMap`/`HashSet` 迭代顺序进入结果，`wb_sim` 内排序用 `BTreeMap`/`BTreeSet`/排序 `Vec`；③ 同一 `(sys, entity, tick, salt)` 的随机消耗必须与分支无关，先判条件后取随机；④ 遍历按 `PermId` 升序，平局用全序键（`(priority, kind_rank, target_id, actor_id)` 或 `(key, cell)`）；⑤ `world_hash` 只吃热层、已分配暖层、稳定 ID 与定点化字段，不吃槽位/容器顺序/派生缓存（懒分配层按 `C-01/INV-09` 规范化：全零已分配块≡未分配）；⑥ **模拟档位 `Loaded/Settled/Periphery/Background`（LOD0–LOD3）由持久模拟状态决定，不得由渲染相机决定；确定性分级统一写 `DetL1/DetL2/DetL3`（不用 `L1` 指 LOD；测试层写 `T0–T9`）**；⑦ **活跃块积分补结（`INTEGRATE`）默认关闭；仅当 DA-11 严格等价（补结与逐步精算同 tick `world_hash` 相等）通过后才可启用；未通过/未实测时 fallback=`DeferredSettlement`（每 tick 同函数、固定工作量分帧，不改变语义只推迟完成）；误差界只可用于非哈希统计/观测，不得替代 D9 哈希相等（D-02r，见 §F-14）**；⑧ **`DetL2` 跨平台一致需查表/自研 sqrt 等夹具；`DetL3` 全定点仅在联机锁步/哈希失败时对概率、坐标热点启用，不作默认（D-02）**。

---

## 3. C-03 crate / 类型 / 依赖契约（Crate & Type Registry v0.3.2）

> 编号前缀 `C-03`。权威范围：workspace crate 列表与允许依赖、`wb_api` 纯类型清单、ID/句柄类型、新增类型登记、存档段 0–22 编号、Bevy/工具链版本。依据 D-03（显式 SoA＋世代槽位＋`wb_api` 契约层）、D-09（脚本边界；I-01 裁决 C-lite deferred）、I-01/I-02/I-03 裁决、C-04/D-04（钩子在宿主注入）。

### 3.1 crate 分层与允许依赖（C-03/CRATE-*）

**crate 计数口径（v0.2）**：**13 个 active crate**（`CRATE-01..05`、`CRATE-07..14`）＋**1 个保留名**（`CRATE-06` `wb_script`，不创建）＝14 个编号。`wb_ui` **不是**独立 crate（UI 在 `wb_render::ui`/`wb_app` 插件，owner 11）；`wb_data` 名称冻结（**不采用 `wb_content`**，I-03 裁决）；无 `wb_engine` 独立 crate（装配在 `wb_app`）。

| 编号 | crate | 层 | 职责 | 允许依赖（直接） | 禁止依赖/边界 | owner |
|---|---|---:|---|---|---|---|
| `C-03/CRATE-01` | `wb_core` | L0 | `Tick`、`Handle`、`PermId`、`SystemId`、`splitmix64`/PCG32/xoshiro、`derive_seed`、整数定点、`blake3` 包装、`OrderKey`、固定大小容器 | 仅 `std`/`core`（+哈希/序列化基础库，不含引擎） | 任何领域 crate、引擎、网络、存储、IO | 内核 |
| `C-03/CRATE-02` | `wb_api` | L1 | 稳定纯类型契约：`FrameDelta`、`ViewSource`、`WorldView`、`PowerOp`、`PowerHandler`、`Receipt`、`RefuseReason`、`FxEvent`、`OverlayLayer`、`Tool`、`Pickable`、`DebugPanel`、`Observation`、`Intent`、`CommandBatch`、`StateHash`、`SnapshotSource`、`SaveSectionProvider`、`HookHost` | `wb_core` | 一切引擎/网络/存储/模拟实现 crate；不得出现 `bevy_*`、`wb_sim` 类型或可变世界引用 | 02/内核 |
| `C-03/CRATE-03` | `wb_data` | L1 | 内容定义 schema 与注册表（`CreatureDef`、`SpeciesPrototype`、`RuleDef`、`Reaction`、`PowerDef`、`BiomeDef`、`good/recipe` 等）、`validate()`、`data_hash`、`freq.ron` 解析、原型库；**I-02 B0 权重/效用/参数数据表**（`weights.ron` 等，可解释理由映射）；**I-03 P0/P1**：Rust 类型 SSOT＋RON＋`ContentDiagnostic`＋未读字段审计＋稳定内容 ID＋`schema_version`＋`content_hash` 分层（source/data/rule）＋闭集 Patch（append/override/remove）＋加载阶段 0–5；P2（lint/单向 CSV/AST 迁移链/`SafeFields` 离线原型）后置；**不用 `bevy_asset` 作内容主加载器；不实现脚本层** | `wb_core`、`wb_api` | 不依赖 `wb_world`、`wb_sim`、`wb_render`；不得在加载期持世界；**名称冻结 `wb_data`（不改名 `wb_content`）** | 内容 |
| `C-03/CRATE-04` | `wb_path` | L2 | A* poll、流场、CSR 空间桶、`PassGrid` 契约、`PathQueue`、路线/连通缓存 | `wb_core`、`wb_api`、`wb_data` | **不依赖 `wb_world`**（以 `PassGrid` 只读适配解耦）；不直接写世界；不依赖渲染/模拟 | 09 |
| `C-03/CRATE-05` | `wb_world` | L2 | 世界地图与字段（`TerrainBase`/`ChunkHot`/`ChunkWarm`/`EcoDynamic`/`ElemChunk`）、生成管线、`WorldMap::edit`、`rehydro`、`ClimateGrid`、`shadow`、`wb_world::elem`（19 元素层） | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim`、`wb_path`、`wb_save`、`wb_render`、`bevy_*`；不读镜头；不得反向依赖实体表 | 03/04/19 |
| `C-03/CRATE-06` | `wb_script`（**保留名，不创建**） | —（保留） | **保留名，不创建**；仅 `wb_api` 端口预留（`Observation`/`Intent`/`HookHost`/事件订阅点 H01–H19）；I-01 裁决 **B adopted，C-lite/D deferred**；不公开 ABI、不承诺兼容；重访条件见 I-01 verdict | 若未来重访通过：仅 `wb_core`、`wb_api`（+可选 VM 运行时） | **当前不存在该 crate**；不得出现在 `wb_sim`/`wb_app`/`wb_headless` 依赖；不直接改世界、不持实体引用、不进每 tick 核心循环（D-09/C-04） | 23/20（保留） |
| `C-03/CRATE-07` | `wb_mod` | L2 | Mod 清单/依赖图、内容 overlay 五阶段、补丁、`data_hash`/`content_hash`、`mod_data` 编解码、SystemId 分配表、事务式启用 | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim` 内部、`bevy_*`；不改世界 | 23 |
| `C-03/CRATE-08` | `wb_render` | L2 | Bevy 视图层实现：像素相机、分块瓦片、单 pass 光照、精灵/动画、粒子、覆盖层、UI 渲染（`wb_render::ui`）、调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（允许的引擎库；Bevy 版本见 `C-03/BEVY-01`） | **不依赖 `wb_sim`、`wb_world`、`wb_save`**；只消费 `WorldView`/`FrameDelta`/`FxEvent`；工作线程不建 GPU 资源 | 10/11/25 |
| `C-03/CRATE-09` | `wb_sim` | L3 | 八阶段模拟内核：命令处理、环境/CA/元素、感知、规划、裁决、移动/保管/战斗、周期系统、事件；显式 SoA 列＋世代槽位＋稳定 ID；实现 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`HookDispatch` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data` | **不依赖 `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`**；不直接做磁盘 IO/网络/LLM | 02/内核 |
| `C-03/CRATE-10` | `wb_save` | L3 | 段 0–22 编解码、TOC/校验、压缩、迁移、`world_hash`/`PartsHash`/`StateHash` 的实现（由 `wb_api::SaveSectionProvider` 取段） | `wb_core`、`wb_api`、`wb_world`、`wb_data` | **不依赖 `wb_sim` 实现**；不依赖 `bevy_*`；不调用模拟可变接口 | 12 |
| `C-03/CRATE-11` | `wb_net` | L3 | 传输抽象、会话、`CommandSequencer`、`SnapshotService`、消息编解码、Epoch 门控、重连 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部（快照经 `wb_api` trait）；**不得被 `wb_sim` 依赖**；不依赖 `bevy_*` | 23 |
| `C-03/CRATE-12` | `wb_narrative` | L3 | 叙述层：`TaskSpec` 注册表、`LLMGateway`、录制/回放、解析校验、`NarrativeScheduler`、模板 fallback；默认 feature 关闭 | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部、`bevy_*`；只经 `wb_api` 通道与模拟交互；不持世界锁 | 24 |
| `C-03/CRATE-13` | `wb_app` | L4 | Bevy 应用：窗口、输入、UI、渲染装配、音频、线程桥、把可见档位实体映射为 Bevy 实体（`wb_app` 内 ECS 仅视图） | `wb_core`、`wb_api`、`wb_sim`（启动/驱动单模拟线程）、`wb_save`、`wb_render`；按 feature：`wb_mod`、`wb_net`、`wb_narrative`（**不含 `wb_script`**） | 不直接改模拟状态（必须走 `Command`）；不把不可见实体强映射为 Bevy 实体；不把镜头状态送入模拟；**v0.4 候选（D44）：见 §8.5 `V04-CRATE-01`，依赖列拟增 `wb_world/wb_data/wb_path/wb_headless`（v0.3.2 冻结行不改）** | 02/10/11 |
| `C-03/CRATE-14` | `wb_headless` | L4 | 无头 CLI：`bench`/`replay`/`net-loopback`/`serve`/生成与存档校验、`wb_headless bench` 唯一验收入口 | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`；可选 `wb_net`、`wb_narrative`、`wb_mod`（**不含 `wb_script`**） | 不依赖 `bevy_*`/`wb_render`/`wb_app`；不绕过命令直接改世界（测试夹具除外） | 13/14 |

**版本与环境契约（v0.2 新增，C-03/BEVY-01、C-03/ENV-01）**

| 编号 | 项 | 冻结口径 | 依据/状态 |
|---|---|---|---|
| `C-03/BEVY-01` | Bevy 版本 | **Bevy 0.20.1**（精确锁 `=0.20.1`，提交 `Cargo.lock`；升级走独立 PR 并重跑截图回归 ART-24）。**新仓库尚未动工；视觉层 crate `wb_render`/`wb_app` 目前为占位**。**触发条件（必须锁旧版时）**：仅当已有按 0.18 动工的代码、或 0.20.1 API/生态出现阻塞（如 `bevy_ui`/子 crate 拆分实测失败）时，精确锁 **`=0.18.1`**，并在 02/10/11/17/25 章标注锁定版本；`bevy_ui` 以锁定版本实读 API 为准，`egui` 仅 debug（D-03/BL-C-24） | 主进程裁决；D-03；BL-C-24；CH-02 §1.2 |
| `C-03/ENV-01` | 工具链与构建环境 | Rust **1.100.1**、edition **2024**、`rust-version = "1.100"`、`resolver = "3"`；release：`lto=thin`、`codegen-units=1`、`panic=unwind`、核心 crate `overflow-checks=true`；`#![forbid(unsafe_code)]`（计数分配器仅 dev harness）；`-C target-cpu=native` 禁用；`bincode`、`rand` 不进内核；第三方 crate 未核对项保持 17 章标记 | CH-02 §1.3/§9；SF-20/21；BL-C-24 |

**联机锁步门控与重连契约（C-03/NET-01，D-04r，v0.3）**

> 依据 D-04（P2 主机排序确定性合作锁步）＋ QA 红队 RT-06；`Authority` 角色与协议细节归 23 章，本节冻结准入门控与快照/超时口径。

1. **P2 锁步准入门控（全部满足才可启用 Lockstep）**：① 各端同 `build_hash` + 同平台/架构，或确定性 `DetL2` 已通过（跨平台/跨构建必须 `DetL2`/`DetL3` 夹具通过，否则不得锁步）；② `data_hash`/`rule_hash` 一致（内容/Mod 锁定；不一致房间拒绝加入）；③ 周期 `StateHash`（每 50 tick，`C-04/GATE-03`）一致；④ 失步时输出 `.wbd` 取证包（含 tick/StateHash/首差异部位）；⑤ Mod 不一致/非确定性房间**自动回退权威主机状态同步**。`Authority` 可切换：`Lockstep ↔ AuthoritativeHost/StateSync`；状态同步/权威主机镜像是跨平台、非确定、Mod 房与观战的**合法回退路线**（不再只是“备选”）。
2. **`D`（`commit_tick = host_tick + D`）可配 1–4，默认 2**（10 Hz 下默认 200 ms 输入前瞻）；由主机在会话参数中声明并随 `CommandBatch` 校验。
3. **按档 `max_snapshot_bytes` 与重连超时**（与 `C-04/MEM-06` 存档上限对齐；分块 48 KiB、每 tick ≤2 块＝960 KiB/s@10 Hz）：小档 512² **2 MiB / 30 s**；默认 1024² **8 MiB / 30 s**（≈8.5 s 传输）；大档 2048² **32 MiB / 90 s**（≈34 s）；压力档 2048² **64 MiB / 180 s**（≈68 s@2 块/tick；若每 tick 1 块≈136 s 仍 <180 s）。`total_bytes ≤ max_snapshot_bytes`（**不再使用 512 MiB 总上限**）。原 `50,000 缓冲 / 120 s` 来自 34-worldbox-multiplayer，标 `[参考 34/待实测]`，按 10 Hz、2–8 人、命令率在 23 章重算，不作为冻结常数。
4. **快照必含**：RNG 根/子流（段 5 `clock_rng_root`）、`chunks_state`（段 10，含 `SimMode/last_tick/active/elem_active`）、暖层/元素层稀疏位图（段 18B/18C）、`ScheduledOp`（段 16C）、`mod_data`（段 20）；恢复后 `world_hash` 与主机一致（`save_load_hash_equiv`）。
5. **门禁**：`C-04/GATE-15` 增加“锁步门控检查”（build/平台或 DetL2、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`max_snapshot_bytes`/超时）；未过门控不得默认锁步。

**允许依赖图（箭头＝依赖，向下不可回指；CI `cargo tree` 双向门禁）**：

```text
wb_app ──▶ wb_sim ──▶ wb_world ──▶ wb_data ──▶ wb_api ──▶ wb_core
  │          ├──────▶ wb_path ────┘        │
  │          └──────▶ wb_data              └─▶ wb_core
  ├─▶ wb_render ─▶ wb_api/wb_core（+bevy_* =0.20.1）
  ├─▶ wb_save ─▶ wb_world/wb_data/wb_api/wb_core（实现方 wb_sim 实现 wb_api trait）
  ├─▶ wb_mod ─▶ wb_data/wb_api/wb_core
  ├─▶ wb_net ─▶ wb_save/wb_api/wb_core
  └─▶ wb_narrative ─▶ wb_save/wb_api/wb_core
wb_headless ─▶ wb_sim/wb_save/wb_world/wb_path/wb_data/wb_api/wb_core（+可选 net/narrative/mod）
（保留名 wb_script：不创建、不在依赖图内；若未来重访通过，仅 wb_core+wb_api，由 wb_app/wb_headless 以 feature 注入）
```

**关键边说明**：① `wb_sim` 不依赖 `wb_script/wb_mod/wb_net/wb_narrative`；这些扩展由 `wb_app`/`wb_headless` 在启动时以 `wb_api` 的 `HookHost`/`HookDispatch` trait 对象注入（如热路径开销不可接受，可改为编译期 feature + 静态分发）；② `wb_render` 与 `wb_save` 只依赖 `wb_api` 及必要的 `wb_world` 数据定义，**不依赖 `wb_sim` 实现**；③ `wb_script` **保留名、不创建**（I-01 B adopted，C-lite/D deferred）；仅保留 `wb_api` 端口与依赖约束——若未来重访通过，仍只依赖 `wb_core + wb_api`（D-09）；④ `wb_core` 零领域依赖。CI 规则 `C-03/CRATE-15`：`cargo tree -p wb_sim` 出现 `bevy`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 之一即 FAIL；`cargo tree -p wb_render` 出现 `wb_sim`/`wb_save` 即 FAIL；`wb_script` 当前不得出现在任何 crate 的依赖（保留名门禁）；若未来创建，`cargo tree -p wb_script` 出现 `wb_sim`/`wb_world`/`wb_data` 即 FAIL。

### 3.1.1 数据与调参约定（I-01 / I-02 / I-03 裁决落实，v0.2）

- **I-01（B adopted；C-lite/D deferred）**：生物/规则行为以**数据 DSL**（RON `RuleDef`：`trigger → when → then`，条件/权重/效果/元数据 schema 化）＋ **Mod 数据 overlay**（追加/覆盖/继承，校验＋版本化）承载；`wb_api` 预留 `AgentFacts/Observation/Intent/Effect` 与事件订阅点 H01–H19；**不建 `wb_script`、不公开 ABI、不实现脚本 VM**；脚本重访触发条件见 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（核心闭环稳定、DSL v1 冻结、≥5 真实用例、**script-bench 已实测（EV-P25–P28）并满足 M-05 条件（P3 条件预留 ≤0.4 ms；wasmi 确定性默认/wasmtime 离线加速/Rhai ≤~20 次/tick）且确定性/回放可验证**、6–9 人周独立排期）。**v0.3：`OnThink/OnEvent/OnSpawn/OnDeath` 决策边界超出 C-04 四类扩展，重访需新裁决**。
- **I-02（B0 adopted，无新 crate）**：行为权重/效用曲线/参数系数可由**离线工具**（数据表/脚本/可选回归或进化调参）优化后固化为**可读 RON 数据表**（5–32 维线性权重/参数向量，归 `wb_data` 的 `weights.ron`/`RuleDef` 扩展）；运行时由**纯 Rust 确定性函数**求值（整数/Q12 或受控浮点＋派生种子），不引入任何推理框架/神经网络运行时；每条权重对应命名考虑项并可输出“理由”（可解释）；失败/缺省回退规则 AI；与 I-01 数据 DSL 共用加载/校验/`content_hash`。**AI 主路径仍为规则/效用**（C-01 裁决）；B1（小 MLP）/C（tract/ONNX）deferred，D（GPU 推理）rejected；不建 `wb_intuition` crate，仅保留可选“直觉层”端口与重访触发条件。
- **I-03（B 分阶段 adopted）**：`wb_data` 不改名、不新建 `wb_content`；P0＝Rust 类型 SSOT＋RON＋`ContentDiagnostic`＋未读字段审计＋稳定内容 ID＋`schema_version`＋`content_hash` 分层＋闭集 Patch＋加载阶段 0–5；P1＝生成派生物/JSON Schema/文档/Mod overlay 校验＋`mod_data`（段 20）＋H01–H19；P2＝lint/单向 CSV/AST 迁移链/`SafeFields` 离线原型；P3＝可视化编辑器后置；C rejected；D 仅吸收 LDtk/Tiled/Aseprite/JSON Schema 编辑体验；不实现脚本层。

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
| `C-03/TYPE-17` | `StateHash` | `tick: Tick, world_hash: [u8; 32], parts: PartsHash`；`PartsHash` 为分部件哈希（地形/名册/物品/工单/政权/天气/元素/事件等） | **v0.3.1（M-08-2）：`StateHash` 轻量增量每 50 tick 或批次后校验；全图 `world_hash` 低频（默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图）**；`first_diff` 定位；哈希覆盖范围由字段注册 `#[hashed]` 注解决定 |
| `C-03/TYPE-18` | `SnapshotSource`（trait） | `fn encode_snapshot(&self, tick: Tick) -> Result<Vec<u8>, SaveError>; fn content_hash(&self) -> [u8; 32]; fn rule_hash(&self) -> [u8; 32];` | 由 `wb_sim` 实现；`wb_net`/`wb_save` 只依赖 trait；联机重连/快照 |
| `C-03/TYPE-19` | `HookHost` / `HookId` | `HookHost { fn emit_intent(&mut self, i: Intent); fn emit_command(&mut self, c: Command); fn rng(&mut self, purpose: u32) -> Rng; }`；`HookId` 绑定内建订阅点 H01–H19 | Mod/脚本只能经 `&WorldView` + `CommandOutbox`+`emit_intent`；写世界必须走命令；不持实体引用 |
| `C-03/TYPE-20` | `SaveSectionProvider`（trait） | `fn write_sections(&self, tick: Tick, out: &mut SectionWriter) -> Result<(), SaveError>; fn read_section(&mut self, ...) -> Result<(), SaveError>;` | `wb_save` 只依赖该 trait 取模拟段；实现留在 `wb_sim`，避免 `wb_save → wb_sim` 依赖倒置 |
| `C-03/TYPE-21` | `EntityView` / `Cue` | `EntityView { id: PermId, kind: EntityKind, pos: Cell, hp_q: u16, flags: u32, ... }`；`Cue { kind: CueKind, source: PermId, cell: Cell, strength_q: u16 }` | 视图/感知统一只读形态；字段随版本可加，不暴露 SoA 槽位 |
| `C-03/TYPE-22` | `Aabb` / `Cell` / `TargetRef` | `Cell { x: u16, y: u16, layer: u8 }`；`TargetRef::{Cell, Person, Agent, Item, Job, Build, Settlement, Realm, Hazard, Faith}` | 跨 `wb_api` 的寻址基础类型；禁止在 API 中泄露 `u32` 槽位 |

**版本规则**：`wb_api` 采用 `WB_API_VERSION: u32` 与语义化兼容；公共字段只做加法（新字段须有默认/迁移），删除/改义必须升 major 并在 23 章 Mod 兼容表登记。所有跨 crate 的类型（事件、命令、观测、回执）以 `wb_api` 或 `wb_core` 为准，**禁止**各章另起同名类型。**v0.2 注**：`wb_script` 保留不创建；`Observation`/`Intent`/`HookHost`/H01–H19 仍为端口预留（I-01 B adopted；C-lite/D deferred）。`Command` 的来源由 `Issuer` 承载（`TYPE-15`），`CommandKind` 仅表示动作类型，不得用 `CommandKind{Player,Mod,Narrative,Net}` 复制来源（CH-02 上报；12 章扩展的动作类 `CommandKind` 归 12 章，R2 复核）。

### 3.2.1 R1 补登记类型（C-03/TYPE-23…TYPE-34，v0.2）

> 依据 CH-02/CH-07/CH-08/CH-12 上报（BL-C-07：类型只在 owner 章定义一次；02 附录 A 类型登记簿为唯一真源）。本表只登记跨章引用所需的 C-03 行；新增类型须先改本表与 02 登记簿。

| 编号 | 类型 | owner | 契约位置/形态 | 说明 | 入档段 |
|---|---|---|---|---|---|
| `C-03/TYPE-23` | `Location::Container(ItemId)` | 07 | `Location` 枚举新变体（与 `Location::Consumed` 并列） | 物品在容器内；容器 ≤2 层（`MAX_CONTAINER_DEPTH=2`），禁止循环引用；`custody::transfer` 唯一写入口 | 9 |
| `C-03/TYPE-24` | `ItemTrack` | 07 | `{Bulk, Entity}` | 物品双轨：资源批（Bulk）与实体物品（Entity）；互转走 `custody::transfer` | 9 |
| `C-03/TYPE-25` | `ToolItem`（别名） | 07 | `Item` 的类型别名/标签 | 带工具属性（`EquipSlot`、`WEAR_PER_USE`）的物品；不另立存储、不新增列 | 9 |
| `C-03/TYPE-26` | `EquipSlot` | 07 | 枚举（手/身/工具等，07 §6 定义） | 装备槽；与 `ToolItem` 配套；内容定义入 `wb_data` | 7/9 |
| `C-03/TYPE-27` | `BlueprintDef` | 07 | 内容定义（`wb_data`）；实例 `BuildSite` 在模拟 | 建造蓝图（footprint/rotatable/stages/deps/salvage/repair_cost/upgrade_to/priority_class） | 定义不入档；实例 7/11 |
| `C-03/TYPE-28` | `Stockpile` / `AcceptFilter` | 07 | 模拟状态结构（`wb_sim`） | 仓储区、接受过滤、`earmarked`/`disposable`；`spoil_at` 40 tick 结算 | 9/16B |
| `C-03/TYPE-29` | `RecipeDef` | 07 | 内容定义（`wb_data`） | 配方（`Consume` 组合、两级效率取最小、整数进度、副产物、`spoil_ticks`）；**v0.3：09/15 共享 `RecipeDef`/`Stock`/账本接口，唯一内容定义在 `wb_data`，不得另起同名类型** | 定义不入档 |
| `C-03/TYPE-30` | `WorkOrderDef` | 07 | 内容定义（`wb_data`） | 数据化工单（触发条件→Job 模板） | 定义不入档 |
| `C-03/TYPE-31` | `JobStep` / `Reservation` | 07 | `Job` 内嵌＋预留表 | `JobStep` 8 变体；`Reservation`（Item/Cell/Slot/Tool/Pile/Destination），`RESERVE_TTL=400`，16 tick 巡检，`(owner, job_id)` 对称释放 | 11 / 9 |
| `C-03/TYPE-32` | `Change` | 10/12 | 视图差量语义标签 | `{Upsert, Remove, Terrain, Owner, …}`；属 `FrameDelta` 负载（TYPE-01），只含脏 ID；不进 `world_hash` | — |
| `C-03/TYPE-33` | `ChunkDelta` / `EntityDelta` | 10/12 | `FrameDelta` 负载类型（TYPE-01 引用） | 差量编码单元；只含脏 ID；不进 `world_hash` | — |
| `C-03/TYPE-34` | `TerritoryField` / `ProminenceCell` | 08 | 派生/可选结构 | `TerritoryField` 疆域查询派生（对应 C-01/W-03）；`ProminenceCell` 稀疏可选（M12+）；不写热层 | 派生不落盘；可选段待 R2 |
| `C-03/TYPE-35` | `Price(i64)` / `GoodMap` | 08 | 经济价格与商品表 | **v0.3（RT-14）：价格统一 `i64 Q12`**（`Price(i64)`，范围 [1, 2^24]，不溢出；取代 DECISIONS-BASELINE P0-3 的 `Price(i32)`）；`GoodMap` 16 商品为 v1 冻结（扩展槽上限 24）；09/15 共享 `Stock`/`RecipeDef`/账本接口；T3 稳定度/税单写者 08 | 16B（Market/库存） |

**归属说明**：`Location`（含 `Consumed`/`Container`）、`Item`、`Transfer`、`Receipt`、`Reservation`、`Job/JobStep`、`BlueprintDef`、`RecipeDef`、`Stockpile`、`Vessel`、`ToolItem` 均 owner=07（02 §3.5 登记）；`Wake` owner=**07**（`enum Wake` 定义于 07 §1.2；09 仅约定 `Wake::Path(Cell)` 触发语义、不重定义第二份；X-04 裁决，v0.3.2 勘误）；`Location::Consumed` 保持 BL-C-14 统一口径。`wb_ui` 不单列 crate（UI 归 `wb_render::ui`/`wb_app` 插件，owner 11）。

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
**v0.2 段号统一口径（主进程裁决）**：**段 0–22 为唯一权威**，其余章一律按本表引用。`jobs_ops` 归 **段 11**（含 `ops` 窗口：在途 `op` 区间＋最近 `W=4096` 条已结算 `Receipt`，硬顶 65536，按 `op` 升序）；`edit_history` 归 **18D `edit_log`**；`weather_hazard`→**16C**、`faith_myth`→**16D**、`elem_layer`→**18C**；**BL-C-26 的段 23–28（`weather_hazard/faith_myth/elem_layer/ops_receipts/ecology/edit_history`）与 BL-C-23 的“独立段 26 `ops_receipts`”作废，按本表执行**。`ScheduledOp`（时间轮到期项）随 **16C** 入档。**v0.3.1（M-09 T-03/T-12）**：`Ledger`/`corpses`/`meals`/`detritus_pool` 归 **16B 子区 `ecology_state`**（稀疏，入 `world_hash`；`Burns` 按 `C-01/W-04` 稀疏入档不变）；18D 增子区 **`resources`**（`OreVein` 侧表，入 `world_hash`）与 **`gen_meta`**（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` 不入档；owner 12 登记、04 引用。**v0.3.2（M-13，R2I-0059/0060）**：`HeatSources` 归 **18C**（入 `world_hash`）；18C 增三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`；段 10 `chunks_state` 增 `elem_backlog_cursor`/`coarse_backlog`；02 旧写 `HeatSources` 的 18B/16C 以本条为准。

| 编号 | 段 | 名称 | 内容/owner | 编码 | 入 `world_hash` | 入整档 `file_hash` |
|---|---:|---|---|---|---|---|
| `C-03/SAVE-00` | 0 | `magic` | `"WBSV"` 4 B；文件标识 | 定长 | 否 | 是 |
| `C-03/SAVE-01` | 1 | `header_toc` | `format_major:u16, format_minor:u16, flags:u32`；`generator_fp:[u8;32]`；可选 meta JSON（供菜单/迁移说明）；段目录 TOC：每段 `id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32]` | 定长头＋变长 TOC | 否 | 是 |
| `C-03/SAVE-02` | 2 | `world_id` | `WorldId(u128)` | 16 B | 否 | 是 |
| `C-03/SAVE-03` | 3 | `rule_hash` | 规则/构建哈希 `[u8;32]`；加载前比对 | 32 B | 否 | 是 |
| `C-03/SAVE-04` | 4 | `data_hash` / `content_hash` | 内容最终态哈希 `[u8;32]`（含影响模拟的字段值、Mod 最终 overlay、`freq.ron`、`gen_version` 参数等；不只文件名） | 32 B | 否 | 是 |
| `C-03/SAVE-05` | 5 | `clock_rng_root` | `tick:u64, epoch:u64, seq:u64, world_seed:u64`（原段 17 随机根并入；**无 salt 计数器**） | 32 B | 否（`tick` 进入 `StateHash` 头） | 是 |
| `C-03/SAVE-06` | 6 | `id_highwater` | 13 域高水位见 C-03/ID-02；13×u64＝104 B | 定长 | 否 | 是 |
| `C-03/SAVE-07` | 7 | `roster` | 名册热列 SoA＋冷页指针（`PersonId/AgentId`、位置、需求、动作、意图、Job 引用、flags、冷档案页表）；owner 05/06/20 | 变长，分页 | ✓ | 是 |
| `C-03/SAVE-08` | 8 | `kin_edges` | 亲属/关系边（父母、配偶、子女、关系边表）；owner 06/22（v0.3 校正：原 06/16 的 16 系主题编号） | 变长 | ✓ | 是 |
| `C-03/SAVE-09` | 9 | `custody_reservations` | 容器（`custody` 全量 `Item` 与 `Location`）＋预留额度表（原段 10 并入；`Reservation`、`ops` 按段 11）；owner 07 | 变长 | ✓ | 是 |
| `C-03/SAVE-10` | 10 | `chunks_state` | 每 `Chunk` 的模拟模式（`Loaded/Settled/Periphery/Background` 或 `Active/Integrated`）、`last_tick`、`revision`、暖层分配位图、`elem_active`、`elem_backlog`、**`elem_backlog_cursor`**（元素活跃块欠账游标）、**`coarse_backlog`**（粗格欠账；v0.3.2 补登，R2I-0060）、`active` 标志；**不存**可重算的 `dirty` 位图；owner 02/03/13 | 变长（稀疏块表） | ✓（模式/`last_tick` 影响积分结果） | 是 |
| `C-03/SAVE-11` | 11 | `jobs_ops` | 工单状态机全字段（`Job`/`JobStep`/`phase`/`pre_reqs`）＋`ops` 窗口（`custody.ops`：在途 `op` 区间＋最近 `W=4096` 条已结算 `Receipt`，硬顶 65536，按 `op` 升序，窗口化入档，C-23）；owner 07；**v0.2：BL-C-23 段 26 `ops_receipts` 作废，`ops` 归本段** | 变长 | ✓ | 是 |
| `C-03/SAVE-12` | 12 | `beliefs` | `BeliefStore` 分页（个人所知）；owner 05/09 | 变长，冷段 | ✓ | 是 |
| `C-03/SAVE-13` | 13 | `outbox` | 待送消息（`deliver_at` 等）；owner 05/08 | 变长 | ✓ | 是 |
| `C-03/SAVE-14` | 14 | `facts` | `Fact` 分页（按 `EventId` 升序）、事件账本、编年史索引（只存事实/索引；`Narrative` 文本不在此）；owner 12/22 | 变长，冷段 | ✓（`Fact`/事件事实） | 是 |
| `C-03/SAVE-15` | 15 | `transport` | 路线、船只、在途 `Transfer`、商队；owner 08/09 | 变长 | ✓ | 是 |
| `C-03/SAVE-16` | 16 | `world_state` | 子区：16A 政权（`Realm/Treaty/Motion/Army/Battle/归档`）；16B 聚落与经济（`Settlement/Market/GoodMap/库存`）＋**16B `ecology_state`（v0.3.1 T-03：`Ledger`/`corpses`/`meals`/`detritus_pool`，稀疏，入 `world_hash`；owner 12 登记、04 引用）**；16C 天气与灾害（`WeatherState/WeatherCell[]/Hazards/Embers/ScheduledOp/PowerState`）；16D 信仰与神话（`FaithState/Modifiers/Relics/Ruins/DoomRun`）；16E 可选世界规则；owner 08/21/12 | 变长，分区 | ✓ | 是 |
| `C-03/SAVE-17` | 17 | `mods` | 已启用 Mod pin（`ModId/version/content_hash/enabled`）、加载拓扑序、依赖图、SystemId 分配表（0x8000–0xFFFF）；未知/禁用 Mod 的 pin 保留；owner 23 | 变长 | 否（由段 4 `content_hash` 单独门禁；模拟相关状态在段 20 登记槽入哈希） | 是 |
| `C-03/SAVE-18` | 18 | `terrain` | 子区：**18A** 热层 `ChunkHot` 16 KiB/块（分块按字节平面 RLE/压缩）；**18B** 暖层 `EcoDynamic`/`TerritoryChunk`（稀疏）＋**生态稀疏态（T-03：`Burns` 按 `C-01/W-04` 稀疏入档；`Ledger`/`corpses`/`meals`/`detritus_pool` 已归 16B `ecology_state`）**；**18C** 元素层稀疏子区（独立分区，v0.3.2 补登 R2I-0059/0060）：`ElemChunkRec`（`ElemChunk` 持久字段 `kind`/`aux`/`temp_cx10`，按 `chunk_idx` 升序）、`FieldBlockRec`（粗格持久扰动块，8×8 粗格 × 24 B `CoarsePersist`）、`BridgeRec`（未 flush 的 `PendingBridge`，可空）＋`HeatSources`（`BTreeMap<Cell,i16>`，owner 19/21，归 **18C**、入 `world_hash`；02 旧写 18B/16C 作废）；**18D** `gen_version`、`gen_t`、`edit_log`（撤销页/编辑账本）、`warm_alloc`、**`resources`（v0.3.1 T-12：`OreVein` 侧表，入 `world_hash`）**、**`gen_meta`（v0.3.1 T-12：`WorldHeader` 生成参数，入 `data_hash`）**；`pending_hydro` 不入档（读档由 `edit_log` 重建 `rehydro`，固定工作量分帧）；owner 03/04/12/19 | 变长，分块压缩 | ✓（18A/18B/18C 已分配部分（含 `FieldBlockRec`/`BridgeRec`/`HeatSources`）＋`edit_log` 事实＋`resources`） | 是 |
| `C-03/SAVE-19` | 19 | `patches` | 已应用内容 patch 的来源/顺序/操作摘要/校验（`source_mod, patch_id, target_id, op_kind, content_hash`）；未知 patch 保留；不替代段 4 的最终 `content_hash`；owner 23 | 变长 | 否（最终数据由段 4 覆盖） | 是 |
| `C-03/SAVE-20` | 20 | `mod_data` | `BTreeMap<ModId, ModData { schema_version: u32, state: BTreeMap<String, Vec<u8>> }>`；未知命名空间原样保留；owner 23 | 变长，分页 | 仅登记为“影响模拟”的键经注册槽进哈希；展示类不进 | 是 |
| `C-03/SAVE-21` | 21 | `narrative_log` | `Vec<NarrativeRecord { id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source }>`；owner 24 | 变长，冷段 | **否**（但进整档校验，防读档后评语翻变） | 是 |
| `C-03/SAVE-22` | 22 | `external_inputs` | 回放所需外部输入索引与内容：`{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；大体积可外置，段内保留 key 索引与路径校验；owner 24/14 | 变长，冷段 | 否 | 是 |
| `C-03/SAVE-FOOTER` | 尾 | `file_hash` | `blake3` 覆盖段 0–22（按文件顺序，含 TOC/段头/段体，不含 footer 自身）与文件长度；原段 19 校验迁此 | 固定尾 | 否 | 自身 |

**table 约束**：① 段序即写入序；TOC `offset/raw_len/section_hash` 必须与段体一致；② 读档校验：magic→版本→TOC 范围/重叠→逐段 hash→`file_hash`→`rule_hash`/`content_hash` 比对→段内校验→重建派生；③ 旧档无 20–22 视为空并记 `Assumption::MissingField`；旧档（草案 12 编号）必须经迁移器重编号，不能按新表直接读；④ `mod_data`/`narrative_log`/`external_inputs` 不混入 `world_hash`，但全部进入 `file_hash`（整档校验）；⑤ 元素层必须能从段 18C 独立恢复，天气/灾害/信仰必须能从段 16C/16D 独立恢复；⑥ 段内容 owner 变更不改变段号；新增段只能从预留/新 major 迁移，不得挤占 0–22 语义。

---

## 4. C-04 预算总表（Budget Registry v0.3.2）

> 编号前缀 `C-04`。权威范围：时间口径、各档单步/阶段/子系统预算、内存预算、渲染独立帧预算、硬门禁清单、降级触发条件。**数字来源分工（v0.3 统一，RT-23）**：**预算数字与分配**的唯一权威是本表 `C-04`；**实测数字与口径**的唯一来源是 `PERF_BUDGET.md`（EV-P01…P35 / GAP-P01…P23）与 `prototype-results.md`；13 章是基准执行与引用 owner，只引 `〔R0:C-04/…〕`＋EV-P 号，不再自称“预算总表唯一来源”。本表只做“8 阶段口径合并 + 未定项冻结”。状态戳不可省略；**设计冻结不等于已达标**，CI 是否生效见 §4.6 硬门禁。**预算口径（v0.2 重申，v0.3 落实）**：墙钟毫秒是**验收目标/降级触发阈值/遥测**，不是逻辑调度单位；逻辑调度一律用**固定工作量**（活跃块数、元素格数、A* 扩展节点、评估次数、请求条数；路径配额见 `C-04/PATH-01`），墙钟只作遥测/守卫（PB §0.3 规则 5；QA 红队 P0）。

### 4.1 时间口径与规模档（C-04/TIME、C-04/TIER）

| 编号 | 项 | 值 | 状态/来源 |
|---|---|---|---|
| `C-04/TIME-01` | 逻辑刻频率 | 1×＝10 tick/s；每 tick 墙钟 100 ms | 裁决 DR-05；引用 PB §3.2 |
| `C-04/TIME-02` | 倍速换算 | 1×＝100 ms/步；10×＝10 ms；25×＝4 ms；50×＝2 ms；100×＝1 ms（尽力） | 引用 PB §3.2【设计上限】 |
| `C-04/TIME-03` | 概念区分 | 100 ms/tick ＝1× 墙钟预算；4/8/12 ms ＝能在 10×/25×/50× 稳定跑的单步设计目标；**两者不得混写** | 引用 PB §3.2 |
| `C-04/TIER-01` | 小档 512² | 具名个体 ≤500；统计群体 5,000 单位；单步 P95 ≤2 ms、P99 ≤4 ms；内容档 C0 | 引用 PB §3.7；`[待实测 GAP-P18]` |
| `C-04/TIER-02` | 默认档 1024² | 具名个体 ≤2,000；统计群体 20,000；单步 P95 ≤4 ms、P99 ≤8 ms；内容档 C1 | 引用 PB §3.7；`[待实测 GAP-P18]` |
| `C-04/TIER-03` | 大档 2048² | 具名个体 ≤8,000；统计 80,000；单步 P95 ≤8 ms、P99 ≤16 ms；内容档 C2 | 引用 PB §3.7；`[待实测 GAP-P18]` |
| `C-04/TIER-04` | 压力档 2048² | 具名 ≤20,000；抽象人口 200,000（仅本档显式标注）；单步 P95 ≤12 ms、P99 ≤24 ms（尽力）；内存上限 ≤2 GiB | 引用 PB §3.7；`[待实测 GAP-P18]` |
| `C-04/TIER-05` | 1× 帧率 | 1× 下渲染 ≥60 FPS（16.6 ms/帧）；集显 ≥30 FPS（33.3 ms）即可玩 | 引用 PB §3.4；`[待实测 GAP-P02]` |

### 4.2 8 阶段单步预算（1024² 默认档主表；512²/2048² 为同口径分配）C-04/STG-*

> 口径（v0.2）：**1024² 默认档单步上限 4.00 ms（P95 目标，P99≤8 ms）**。**“常规负载”**＝稳态典型分配（各阶段典型之和 **2.32 ms**，留约 1.68 ms 给同 tick 峰值/抖动）；**“峰值负载”**＝单 tick 设计上限（之和 **4.00 ms**，与单步上限对齐）。512²/2048² 列保持 v0.1 峰值分配（2.00/8.00 ms，均 `【推算/设计冻结】`，最终以 `wb_headless bench` 复核）。预算数字是墙钟验收目标与降级触发阈值，逻辑调度用固定工作量（见 §4 引言）。
> **关键实测锚点（PB §3.3/§3.4，【原型实测·开发机】）**：CA 全图扫描最坏 1024² 1.79 ms（EV-P01）/2048² 7.74 ms（EV-P02），**禁止作为常态**；脏块动态 1024² 0.408 ms（EV-P03）、局部笔刷 0.080 ms、8T 全图 0.404 ms（EV-P05）；空间查询 1.03–1.11 µs/次（EV-P08）；A* 短距 median 8.6 µs/p95 27.8 µs（EV-P10）、长距 381 µs（EV-P11）、流场 256² 建场 1.96 ms（EV-P12）；动态操作 46.6 ns/op（EV-P09）；调度 0.103 ms/百万到期（EV-P15）。

| 编号 | 阶段/子项 | 512² 峰值（总 2.00 ms） | 1024² 常规负载 | 1024² 峰值（总 4.00 ms） | 2048² 峰值（总 8.00 ms） | 状态/依据 |
|---|---|---:|---:|---:|---:|---|
| `C-04/STG-1` | 1 Command（含时间轮 `pop_due`/命令） | 0.02 ms | 0.02 ms | 0.05 ms | 0.10 ms | 引用 PB §3.3（0.05）＋比例外推 512/2048【推算】 |
| `C-04/STG-2A` | 其中 2a Environment：火/水/天气/灾害/气候/积分/风场 | 0.15 ms | 0.30 ms | 0.60 ms | 0.60 ms | 常规活跃块 ~0.3–0.6 ms（EV-P03 动态 0.408、EV-P05 8T 全图 0.404、笔刷 0.080）；**全图扫描最坏 1.79 ms（EV-P01）禁止常态**；>0.60 ms 触发降级（§4.2.3） |
| `C-04/STG-2B` | 其中 2b Environment：元素层＋粗格空气/热场（`grid_physics`） | 0.25 ms | 0.25 ms | 0.50 ms | 1.50 ms | 引用 R-WG §4.10 初始值（512 0.25 / 1024 0.5–0.6 / 2048 1.5）；`[推算，待实测 GAP-P15]` |
| `C-04/STG-2` | 2 Environment 合计（2a+2b） | 0.40 ms | 0.55 ms | 1.10 ms | 2.10 ms | 本表加总（2A 0.60 + 2B 0.50 = 1.10）；通过重分配保持 4.00 |
| `C-04/STG-3` | 3 Perception | 0.35 ms | 0.40 ms | 0.70 ms | 1.50 ms | PB §3.3 原 1.00@1024² → 峰值 0.70（须感知分频 2–4、每 tick 查询 ≤1,500 次、CSR 桶）；`[推算]`（EV-P08 1.03–1.11 µs/次） |
| `C-04/STG-4` | 4 Planning（AI/规则/路径共享预算） | 0.50 ms | 0.50 ms | 0.80 ms | 1.80 ms | `STG-4 = 4u + 4p`；峰值 0.80＝规则/效用 ≤0.30＋路径峰值 0.50；常规 0.50＝0.20＋0.30；见 §4.2.1（GAP-P17 关闭口径） |
| `C-04/STG-4U` | 其中 4u 效用/规则/Job 选择 | 0.15 ms | 0.20 ms | 0.30 ms | 0.40 ms | 引用 PB §3.3（效用/规则 ≤0.30 目标）；512/2048 为【推算】；`[待实测 GAP-P09]` |
| `C-04/STG-4P` | 其中 4p 路径（`PATH`/`PATH_TIE`；子预算） | 0.35 ms | 0.30 ms（摊销 0.20–0.40） | 0.50 ms（峰值上限/硬守卫 ≤1.00 ms P95） | 1.40 ms | 常规按 0.20–0.40 ms 摊销取 0.30；规划内峰值子预算 0.50；**PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫**（R-SA §4.9/09 §10）；超出即节流/分帧（§4.2.1/§4.2.3） |
| `C-04/STG-5` | 5 Adjudicate | 0.10 ms | 0.15 ms | 0.25 ms | 0.40 ms | 引用 PB §3.3（0.25）；512/2048【推算】；`[待实测 GAP-P18]` |
| `C-04/STG-6` | 6 Move（移动/保管/战斗/Deferred） | 0.20 ms | 0.25 ms | 0.40 ms | 0.70 ms | PB §3.3 原 commit 0.60 下调至 0.40；EV-P09 46.6 ns/op → 2,000 具名移动≈0.093 ms、10,000≈0.47 ms【实测 EV-P09，外推标注】；**v0.3：峰值 0.40 ms 覆盖 ≤~8,500 具名移动/tick；10,000/tick≈0.47 ms 仅压力档极限，按具名/可见上限与分帧处理（抽象人口不逐人移动），不上调 0.40 以保 4.00 合计** |
| `C-04/STG-7` | 7 Cycle（家庭/聚落/生态/政权/经济/文化/宗教/战争） | 0.18 ms | 0.20 ms | 0.30 ms | 0.70 ms | PB §3.3 原 cycles 0.40 下调至 0.30；EV-P15 调度 0.103 ms/百万到期；实体工作量未测 `[待实测 GAP-P09]` |
| `C-04/STG-8` | 8 Event（归档/哈希/存档编解码，不含磁盘） | 0.10 ms | 0.10 ms | 0.15 ms | 0.30 ms | PB §3.3 原 events 0.20 下调至 0.15；`[待实测 GAP-P18]` |
| `C-04/STG-PUB` | 发布 I/O 子步（差量编码/快照同步准备；非第 9 阶段） | 0.15 ms | 0.15 ms | 0.25 ms | 0.40 ms | PB §3.3 原 publish 0.40 下调至 0.25；主线程快照同步 ≤1.5 ms 另计；`[待实测]` |
| `C-04/STG-SUM` | **单步合计** | **2.00 ms** | **2.32 ms** | **4.00 ms** | **8.00 ms** | 本表加总＝各档峰值 P95 目标；常规 2.32 ms 留余量；`[设计冻结]`，验收见 `C-04/GATE-09` |

**§4.2.1 GAP-P17 关闭口径（v0.2，替代 v0.1；主进程裁决）**：
- **CA/2a**：1024² 单步 4.00 ms 上限中，**CA 全图扫描最坏 1.79 ms（EV-P01；2048² 7.74 ms EV-P02）禁止作为常态**；常规活跃块 ~0.3–0.6 ms（EV-P03 动态 0.408 ms、笔刷 0.080 ms、EV-P05 8T 全图 0.404 ms），2a 常规预算 0.30 ms、峰值 0.60 ms；超过 0.60 ms 触发降级（脏块跳过→并行→分帧，§4.2.3）。
- **AI/规则/规划共享预算**：阶段 3 感知＋阶段 4 规划共享 AI 预算池（常规 0.40+0.50=0.90 ms，峰值 0.70+0.80=1.50 ms）；其中**规则/效用 ≤0.30 ms 目标**（`4U`）、**规划 0.80 ms**（含规则与路径；`4U 0.30 + 4P 0.50`）含在 AI 阶段内。若同 tick 规则求值与路径（或感知/规划）同时达到峰值，超出 0.80 ms 的部分必须**降级分帧**（低优先级延后/分频、`deferred_evals` 可见），不得静默丢步。
- **PathQueue**：**1.0 ms/tick P95 为峰值上限/硬守卫**（不是常态分配）；路径典型按 **0.20–0.40 ms 摊销**（§4.2 常规取 0.30 ms，规划内峰值子预算 0.50 ms）；超出即**节流/分帧**：每请求单片 64 扩展、`MAX_PENDING_REQUESTS=4096` 拒绝低优先级、闲逛降级直线/丢弃、记 `path_backlog`；>1.0 ms 熔断本 tick 新请求并记事件，不产生非法步。
- **与 PB 对齐**：引用 `PERF_BUDGET.md` §3.3（阶段表，planning 0.80＝路径 ≤0.50＋效用 ≤0.30）、§3.4（PathQueue 1.0 ms/tick P95 与参数）、§3.6（降级顺序）及 EV-P01/P03/P05/P08/P10/P11/P12；**v0.3：`PERF_BUDGET.md` §3.3 的 v1.0 旧九步数字（2a 0.30 / 2b 0.5–0.6 / 合计 4.5–4.6；planning 0.80/0.50/0.30 旧表述）已被本表取代（PB v1.1 已自标 `deprecated (R0 v0.2)`），R0 只引 EV-P 编号与 v1.1 口径**；GAP-P17 关闭条件＝本口径在 09/13 章一致并由 M13 `wb_headless bench` 实测复核（`path_ms_p95`、阶段 4 P95）。**R1 的 13 章 v0.2 曾按 v0.1 写 planning 1.00＝0.30+0.70，R2 须回改为本口径（0.80/0.50；PathQueue 1.0 峰值上限）。**
- 整步 **P95≤4.00 ms、P99≤8 ms** 仍是更高层门禁（`C-04/GATE-09`）；不同 tick 达峰允许阶段之和短时超过 4.0 ms，但同 tick 同时达峰须按 §4.2.3/§4.7 降级分帧。

**§4.2.2 环境子步的内部上限（1024²，C-04/ENV-*）**：`C-04/ENV-01` 天气子帽 ≤0.13 ms【设计，21 章】计入 2a；`C-04/ENV-02` 2b 活跃元素格 ≤64,000/tick、活跃粗格单元 ≤16,000/tick（512²：32k/8k；2048²：128k/32k；压力档 256k/64k）【引用 R-WG §4.10，待实测 GAP-P15】；`C-04/ENV-03` 元素超限走按块轮转欠账 `elem_backlog`，不静默丢；`C-04/ENV-04` 2b 内部分配建议 `ELEM` 0.40–0.50 ms、`AIR+HEAT` ≤0.10 ms@1024²【推算，待实测】；`C-04/ENV-05` 气候粗格每 100 tick 重建 <2 ms【推断 R-WG §3.4，待实测】。**`C-04/ENV-06`** 若 1024² 全图 CA 串行（1.79 ms，EV-P01）或 2048² 全图（7.74 ms，EV-P02）超出，禁止作为常态；必须启用脏块跳过（动态 0.408/0.982 ms、笔刷 0.080/0.124 ms、静止 2.1/8.1 µs；EV-P03/P04）或 8 线程并行（0.404/1.38 ms；EV-P05，逐字节一致 EV-P16）。

**§4.2.3 降级触发条件（C-04/DEG-*，1024² 默认档；与 PB §3.6 顺序一致）**：

| 编号 | 触发条件（判据） | 动作 | 指标/遥测 |
|---|---|---|---|
| `C-04/DEG-01` | 2a：`active_chunks` >10%（1024² ≈100/1024；512² ≈25/256）或 2a 墙钟 >0.60 ms（验收/降级触发阈值） | 脏块跳过（默认）→ 8T 并行（仅阶段 ≥0.3 ms，EV-P05/P06）→ 分帧/限制活跃块；全图 1.79 ms 禁止常态；**活跃块占比是常规负载假设/触发阈值，不是正确性门禁（超出只降级，不判失败）** | `active_chunks`、阶段 2 P95 |
| `C-04/DEG-02` | 2b：活跃元素格 >64k 或 2b 墙钟 >0.50 ms | 按块轮转欠账 `elem_backlog`；粗格活跃单元 ≤16k/tick；不得静默丢 | `elem_active_cells`、`elem_backlog` |
| `C-04/DEG-03` | 路径：固定工作量配额耗尽（见 `C-04/PATH-01`）或墙钟 `path_ms` >0.40 ms（常规）/ >0.50 ms（规划峰值子预算）作为验收/降级触发阈值 | 闲逛降级直线/丢弃、64 扩展分片、`MAX_PENDING_REQUESTS=4096` 拒低优先级、记 `path_backlog`；**逻辑调度按固定工作量配额，不以墙钟判失败** | `path_ms_p95`、`path_requests_*`、`path_backlog` |
| `C-04/DEG-04` | 路径：墙钟 `path_ms_p95` >1.00 ms（峰值上限/验收守卫阈值）或固定工作量持续欠账超 N tick | 熔断本 tick 新请求、只续在途、按优先级抢占；不产生非法步 | `path_ms_p95`、`path_backlog` |
| `C-04/DEG-05` | 规则/规划：4U >0.30 ms 或 4U+4P >0.80 ms（墙钟触发阈值），或 `ai_evals`/`rules_evaluated` >20k/tick | 低优先级评估 deferred（可见）、感知分频 2–4 错峰、HTN ≤128/tick；保紧急/可见个体 | `rules_evaluated_per_tick`、`ai_evals_per_tick`、`deferred_evals` |
| `C-04/DEG-06` | 感知：查询 >1,500 次/tick 或阶段 3 墙钟 >0.70 ms | 超限 deferred、Hash 错峰、CSR 桶 | `ai_evals_per_tick` |
| `C-04/DEG-07` | 整步：滚动 120 帧 P95 >4.00×1.25 持续 3 s | 按 §4.7 质量档位降一档/分帧；恢复需 <预算×0.6 持续 30 s 且距上次降档 >60 s | P95/P99、`backlog_ticks` |
| 铁律 | 任何降级 | 不得静默丢步；未完成写 `deferred/backlog` 计数；墙钟不决定单步结果 | PB §3.6；D-02 |

**§4.2.4 路径固定工作量配额（C-04/PATH-01，v0.3；D-06r/RT-05）**：
- **逻辑调度一律用固定工作量配额**（墙钟 `0.40/0.50/1.00/4.00 ms` 仅作验收目标、降级触发与遥测，不作完成条件/失败判据）：`PATH_REQUESTS_PER_TICK = 256`（每 tick 新受理上限）；`SLICE_EXPANSIONS = 64`（每请求单片扩展数）；`ASTAR_EXPANSIONS = 384（局部/短途）/ 512（一般）/ 硬上限 2048`；`MAX_PENDING_REQUESTS = 4096`；`FLOW_NODES_PER_TICK = 4096`（流场建场分帧）；`FLOW_CACHE_MAX = 8`；每实体在途 ≤1；`RETRY_MIN/MAX = 5/60 tick`；`BLACKLIST_TICKS = 180`。
- **适用域**：`ASTAR 384/2048` 仅局部/短途（原型长距 944/1000 超 384、598/1000 超 2048）；长距必须走**共享目标流场**或 **32×32 分区 Portal 粗图**；`Unknown ≠ No`（未知不是不可达，失败也进冷却）。
- **超限处理**：配额耗尽即节流/分帧（闲逛降级直线或丢弃、低优先级延后、记 `path_backlog` 与 `deferred` 计数，下一 tick 续跑），**不得静默丢步或产生非法步**；不因墙钟超阈值判逻辑失败。
- 实测依据：EV-P10（短 A* median 8.6 µs / p95 27.8 µs）、EV-P11（长 A* 381 µs）、EV-P12（流场 256² 建场 1.96 ms、回溯 0.5–0.8 µs）、EV-P08（空间查询 1.03–1.11 µs/次）。

### 4.3 各子系统预算与实测对照（C-04/BUD-*）

| 编号 | 子系统/预算键 | 512²（峰值） | 1024²（常规 / 峰值） | 2048²（峰值） | 实测/推算依据（状态戳） |
|---|---|---:|---|---:|---|
| `C-04/BUD-CMD` | 命令/神力/时间轮 | 0.02 | 0.02 / 0.05 | 0.10 | `[推算 <0.01 ms/纯命令]`；PB §3.3；`[待实测 GAP-P18]` |
| `C-04/BUD-ENV-A` | 2a 环境（CA/火水/天气/气候/积分/风场） | 0.15 | 0.30 / 0.60 | 0.60 | 引用 PB §3.3/§3.4；EV-P01–P06；全图 1.79 ms（EV-P01）禁止常态；EV-P03 动态 0.408 ms 在常规 0.30–0.60 范围；>0.60 触发 DEG-01 |
| `C-04/BUD-ENV-B` | 2b 元素+空气+热 | 0.25 | 0.25 / 0.50 | 1.50 | R-WG §4.10；`[推算，待实测 GAP-P15]` |
| `C-04/BUD-PER` | 感知 | 0.35 | 0.40 / 0.70 | 1.50 | EV-P08 1.03–1.11 µs/次；2,000 人每 tick 全查 2.1–2.2 ms，分频 2–4 + 相位错开后 ≈0.5–1.1 ms【推算】；>0.70 触发 DEG-06 |
| `C-04/BUD-PLAN` | 规划合计（AI/规则/路径共享） | 0.50 | 0.50 / 0.80 | 1.80 | PB §3.3（0.80＝路径 ≤0.50＋效用 ≤0.30）；`[待实测 GAP-P09]`；见 §4.2.1 |
| `C-04/BUD-PATH` | 路径子预算/峰值上限 | 0.35 | 0.30（摊销 0.20–0.40） / 0.50（峰值上限 1.00） | 1.40 | EV-P10 短 A* median 8.6 µs、p95 27.8 µs；EV-P11 长 A* median 381 µs；EV-P12 流场 256² 建场 1.96 ms（p95 2.40），1 ms/tick 分片需 2–3 帧；**固定工作量配额见 `C-04/PATH-01`**（`PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE=8`；长距走流场/Portal，`Unknown≠No`）；>0.40/0.50 节流，>1.00 熔断（DEG-03/04，墙钟仅验收/降级触发阈值） |
| `C-04/BUD-ADJ` | 裁决 | 0.10 | 0.15 / 0.25 | 0.40 | PB §3.3；2,000 意图稳定排序 <0.05 ms【推算】 |
| `C-04/BUD-MOVE` | 移动/保管/战斗 | 0.20 | 0.25 / 0.40 | 0.70 | EV-P09 动态 46.6 ns/op；2,000 移动≈0.093 ms、10,000 移动≈0.47 ms【实测外推】；**v0.3：峰值 0.40 ms 覆盖 ≤~8,500 具名移动/tick；10,000/tick≈0.47 ms 超 0.40 仅压力档极限，按具名/可见上限（≤2,000–5,000）与分帧处理（抽象人口不逐人移动）；不上调 0.40 以保 4.00 合计（GAP-P21 关闭口径）** |
| `C-04/BUD-CYC` | 周期（家庭/聚落/经济/政权/文化/宗教/战争） | 0.18 | 0.20 / 0.30 | 0.70 | EV-P15 调度 D 0.103 ms/百万到期；真实每实体工作量 `[待实测 GAP-P09]` |
| `C-04/BUD-EVT` | 事件/归档/哈希/存档编码 | 0.10 | 0.10 / 0.15 | 0.30 | PB §3.3；EV-P14 5.34 MiB 纯编 1.22 ms/解 1.38 ms（不含磁盘/压缩）【实测】；`[待实测 GAP-P13/P18]` |
| `C-04/BUD-PUB` | 发布 I/O（模拟侧） | 0.15 | 0.15 / 0.25 | 0.40 | PB §3.3；主线程快照同步 ≤1.5 ms、UI ≤1 ms 另计；`[待实测]` |
| `C-04/BUD-SCRIPT` | 脚本决策扩展总预算（**保留键**） | — | 0（当前未启用；若 P3 重访通过：**按 M-05 条件预留 ≤0.4 ms**，wasmi 确定性默认/wasmtime 仅离线加速/Rhai ≤~20 次/tick；**不进 13/23 主线预算**） | — | **v0.3：`wb_script` 保留名、不创建（I-01 B adopted，C-lite deferred）**；当前恒为 0；不进每 tick 核心循环；script-bench 已实测（EV-P25–P28）；0.4 ms 非当前契约值 |
| `C-04/BUD-VIEW` | 视图统计/调试（非模拟） | — | 25 帧更新；UI ≤1 ms | — | PB §3.3/§3.4；不进模拟步与 `world_hash` |
| `C-04/BUD-GEN` | 世界生成（一次性，不占 tick） | ≤60 ms（8T ≤25） | ≤300 ms（8T ≤100） | ≤1200 ms（8T ≤450） | 引用 R-WG §2.1/§2.2【推断，待实测 GAP-P16】；4 倍频 fBm 1024² 40.5 ms（EV-P13，仅生成期） |

### 4.4 内存预算（C-04/MEM-*）

**分层口径（A-01/A-02/D-01）**：16 B/格只是**热层**；暖层（`EcoDynamic` 2 B/格最坏、`ElemChunk` 4 B/格仅分配块、领土 5 B/格仅聚落块）与冷层/粗格场另计；`shadow` 1 B/格派生不存档；`NPP` 冷层。以下“全暖层最坏”不含启用 `aux` 第三字节（若启用再按 1 B/格加：512² +0.25 MiB、1024² +1 MiB、2048² +4 MiB）。

| 编号 | 尺寸 | 热层 16 B/格 | 块元数据（156 B/块（名义）→ **168 B/块**（D45 已裁，v0.4 生效）） | 暖层 `grazed+recover` 2 B/格 | 元素层 4 B/格（仅分配块最坏） | 冷层/粗格场（Air+Heat 双缓冲 CELL=4） | 粗格气候 `ClimateGrid`（9 B/粗格） | 典型稳态合计（R-WG） | 全暖层最坏合计 | 档位内存上限（稳态） |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `C-04/MEM-01` | 512² | 4 MiB | 39 KiB（名义）→ 42 KiB（v0.4） | 0.50 MiB | 1 MiB | 0.75 MiB | ≈144 KiB | ≈5–6 MiB | ≈6.4 MiB | ≤192 MiB |
| `C-04/MEM-02` | 1024² | 16 MiB | 156 KiB（名义）→ 168 KiB（v0.4） | 2 MiB | 4 MiB | 3 MiB | ≈576 KiB | ≈18–22 MiB | ≈25.8 MiB | ≤512 MiB |
| `C-04/MEM-03` | 2048² | 64 MiB | 625 KiB（名义）→ 672 KiB（v0.4） | 8 MiB | 16 MiB | 12 MiB | ≈576 KiB | ≈72–90 MiB | ≈101 MiB | ≤1 GiB |
| `C-04/MEM-04` | 压力档 2048² | 64 MiB | 625 KiB（名义）→ 672 KiB（v0.4） | 8 MiB | 16 MiB | 12 MiB | ≈576 KiB | 72–90 MiB | ≈101 MiB | ≤2 GiB |

- 状态：上表逐项引自 PB §3.1（来源 R-WG §1.1.2–1.1.5、§2.2、§4.10；热层/元数据/暖层/元素层/粗格场为 `【设计/推算】`，典型合计 `【引用 R-WG】`；全暖层最坏为本表加总 `【推算】`）；**内存不是三档瓶颈**，真正压力是单步算力、存档压缩峰值与渲染纹理/过绘（PB §3.1 结论）。
- **实体与索引（C-04/MEM-05）**：具名个体 160–240 B/人 → 2,000 人≈0.3–0.5 MiB；8,000 人≈1.3–1.9 MiB；20,000 人≈3.2–4.8 MiB；动物 64–96 B/只；规则≈64 B/条（C2 档 10,000 条≈0.6 MiB）；8×8 CSR 桶 offsets u32≈64 KiB@1024²＋members 4 B/实体；**`BlockPresence` 6 层×1024 bit＝768 B/chunk（v0.3.1 勘误 T-02：原 96 B/chunk 算术错；1024²＝768 KiB、2048²＝3 MiB）；CSR 6 层 `starts`＝384 KiB@1024²**；流场缓存 ≤8 场×≈320 KB≤2.6 MB；路线缓存 2,048 条/路点 524,288 上限【均为 PB §3.1/SA-38 推算；T-02 为 M-09 裁决】。
- **存档体积（C-04/MEM-06）**：目标 512² ≤2 MiB、1024² ≤8 MiB、2048² ≤32 MiB、压力档 ≤64 MiB（PB §3.7）；**前提**是地形热层分块 RLE/压缩；1024² 热层未压缩 16 MiB 已超 8 MiB 上限，压缩体积/耗时 `[待实测 GAP-P13]`。EV-P14 只测内存内 10 万实体/5.34 MiB 编解码 1.22/1.38 ms【实测】；禁止 FNV-1a（另占 5.52 ms ≈80%），改用 CRC32/xxhash/blake3 类校验（PB §2.3 结论 9；EV-P14）。
- **生成期临时内存（C-04/MEM-07）**：峰值 20 B/格（512²≈5 MiB、1024²≈20 MiB、2048²≈80 MiB），分阶段释放，不入稳态【引用 R-WG §2.2】。
- **渲染内存（C-04/MEM-08，独立于 RSS）**：纹理目标 ≤128 MiB（B12 退出标准；`[待实测 GAP-P02]`）；20k×16×24 px ≈3.7× 1080p 屏幕像素与过绘分档冲突（ER-RA RD-23；v0.3.1 T-04：low/medium ≤2.5×、high（仅桌面独显）≤10×）→ 起步可见实体上限 **≤5,000**，20k 仅作 B4/B5 压测，并联动过绘/精灵 LOD/480×270 RT 模式【引用 PB §3.4；M-09 T-04】；GPU 纹理由 wgpu 诊断单独报告，不计入 CPU RSS。

### 4.5 渲染预算（独立帧预算，C-04/RENDER-*）

| 编号 | 项 | 预算/目标 | 状态/来源 |
|---|---|---|---|
| `C-04/RENDER-01` | 帧预算 | 16.6 ms/帧 @60 FPS（1080p 独显）；集显 ≥30 FPS（33.3 ms）可玩 | 引用 PB §3.4；`[待实测 GAP-P02]` |
| `C-04/RENDER-02` | 模拟→渲染快照同步 | 主线程 ≤1.5 ms；UI ≤1 ms | 引用 PB §3.3/§3.4；`[待实测]` |
| `C-04/RENDER-03` | 20k 精灵整帧 | 帧 P95 ≤8.8 ms、1% low ≥55 FPS（B4 退出标准；否则进 B5 自研批次） | 引用 ER-RA B4/PB §5 GAP-P02；`[待实测]` |
| `C-04/RENDER-04` | 可见上限/过绘 | 起步可见实体 **≤5,000** 保留（20k 仅作 B4/B5 压测）；**过绘分档（v0.3.1 T-04）：low/medium ≤2.5×、high（仅桌面独显）≤10×**；可走 480×270 RT 模式 B8 对照 | 引用 PB §3.4/§6.3；M-09 T-04；`[待实测]` |
| `C-04/RENDER-05` | 渲染 LOD 阈值 | 远<4、中 4–16、近 ≥16 px/格；滞回 4.0/3.2、16.0/12.8（仅 10 章定义；13 只引用，不另写）；**v0.3：仅渲染 LOD 可随镜头；模拟 LOD 由持久模拟状态决定（`C-02/HASH-01` 规则⑥），10/15 章不得以“视野内/镜头内”决定模拟 LOD** | 引用 C-17/PB §4 修订 10；`[设计]`；R2 回改 10/15 |
| `C-04/RENDER-06` | 渲染降级边界 | 只能降视觉项（光照/点光/阴影/精灵 LOD/RT），**绝不改模拟精度、活跃块、分频与 LOD 成员语义**；可见实体上限/过绘分档（起步 ≤5,000；20k 实测过绘冲突见 PB/ER-RA）由 10 §9.4/25 定义，R2 对齐 | 引用 PB §3.6；铁律 |

### 4.6 硬门禁清单（CI 基准，C-04/GATE-*）

**状态说明**：`已激活`＝当前仓库/CI 可判定；`待激活`＝对应原型/`wb_headless bench` 产出后必须写入 CI 阻断（先登记为 warning，不得谎称已通过）。所有门禁数字若进入验收，按 DR-06 附 fixture+test+差异说明或标 `[原型未迁移]`。

| 编号 | 门禁 | 阈值/判据 | 现状 | 依赖/证据 |
|---|---|---|---|---|
| `C-04/GATE-01` | 热层尺寸与偏移 | `size_of::<TerrainBase>() == 16`、`align==4`、偏移断言与 C-01/INV-01 全过 | **已激活**（编译期） | 本表 C-01；裁决 A-01 |
| `C-04/GATE-02` | crate 依赖方向 | `cargo tree` 禁止边（3.1 说明）零出现；`wb_api` 无引擎依赖；**13 active + 1 reserved（`wb_script` 不出现于任何依赖）** | **已激活**（M0 起） | 本表 C-03；D-03/D-09；I-01 |
| `C-04/GATE-03` | 确定性 `DetL1` | 同构建×同平台×同种子×同命令×同线程数：每 50 tick 轻量 `StateHash` 逐字节一致；全图 `world_hash` 在 `HashCadence` 到期点（默认 400 tick/命令驱动/存档/检查点）逐字节一致（v0.4 候选 V04-R7① 回写；以 `C-02/SYS-0086`/`C-03/TYPE-17`/M-08-2 为准，禁止每 50 tick 全图）；1T vs 8T 亦一致（GAP-P04）；跨平台/跨构建走 `DetL2`/`DetL3`（不承诺 `DetL1`） | **待激活**（原型仅证明局部 CA/跳过/并行一致：EV-P16） | D-02；R-SA §1.4；GAP-P04 |
| `C-04/GATE-04` | 局部/并行等价 | 脏块跳过结果==全量；按块并行结果==串行；**积分补结==逐步精算（DA-11/D12-08，同 tick `world_hash` 相等）——未通过则 `INTEGRATE` 默认禁用，fallback=`DeferredSettlement`（同函数固定工作量分帧）；误差界只作观测，不得替代 D9 哈希相等** | **部分已激活**（sim-core 11 单测全过；生产规则待迁移；积分等价未实测 → 默认关） | EV-P16；PR 结论 3；D-02r（§F-14） |
| `C-04/GATE-05` | 存档往返 | 写→读→续跑 100 tick 的 `world_hash` 与原实例一致；TOC/`file_hash` 校验通过；无数据丢失 | **待激活** | 12 章；EV-P14 原型往返 |
| `C-04/GATE-06` | `world_hash` 范围 | 覆盖 C-01 热层/已分配暖层/元素层/实体/事件事实；**不含** `narrative_log`、`shadow`、UI、槽位/容器顺序 | **待激活**（随实现） | C-03/TYPE-17；12 §10 |
| `C-04/GATE-07` | 热路径零分配 | `alloc_per_step.p95 == 0`（debug `Counting` 分配器断言） | **待激活**（GAP-P11，未测） | PB §4 修订 9；ER-SF B-08 |
| `C-04/GATE-08` | PathQueue 守卫 | **固定工作量配额（`C-04/PATH-01`）为逻辑调度判据**（`PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`）；墙钟 `path_ms_p95 ≤ 1.0 ms` 为**峰值上限/验收与降级触发阈值**（常规摊销 0.20–0.40 ms、规划内峰值子预算 0.50 ms@1024²），**不作逻辑完成/失败判据**；超限走节流/分帧/欠账且不产生非法步 | **待激活**（GAP-P18） | 本表 §4.2.1/§4.2.3/§4.2.4；R-SA §4.9；09 §10 |
| `C-04/GATE-09` | 单步性能档 | 512² P95≤2/P99≤4 ms；1024² P95≤4/P99≤8 ms；2048² P95≤8/P99≤16 ms；压力档 P95≤12/P99≤24 ms；3 次取 P95 中位数并报波动 | **待激活**（`wb_headless bench` 骨架已合：ToyDriver 占位、非生产指标；真实 driver/整机基线待产，GAP-P18 / EV-P88+） | PB §3.7；PM 结论 4 口径 |
| `C-04/GATE-10` | 内存上限 | 稳态 RSS：512²≤192 MiB、1024²≤512 MiB、2048²≤1 GiB、压力档≤2 GiB；分项 `mem_mib`（热/暖/冷/实体/索引）与 GPU 纹理分开 | **待激活**（`wb_headless bench` 骨架已合、非生产指标；整机基线与空闲机复测待产，GAP-P18 / GAP-P01） | PB §3.1/§3.7 |
| `C-04/GATE-11` | 存档体积 | 512²≤2 MiB、1024²≤8 MiB、2048²≤32 MiB、压力档≤64 MiB（地形压缩后）；含 mod/narrative 样例往返 | **待激活**（GAP-P13，压缩未实测；`wb_headless bench` 骨架已合、非生产指标） | PB §3.7；GAP-P13 |
| `C-04/GATE-12` | 渲染退出基准 | B1–B12：60 FPS 帧预算、B4 20k 精灵帧 P95≤8.8 ms 且 1% low≥55 FPS、B10 截图逐像素一致、B11 像素吸附、B12 纹理≤128 MiB | **部分已出数**：render-demo 已实测（EV-P17–P24，RTX 3060 Laptop·Vulkan·wgpu·离屏无呈现·非 Bevy，`[原型未迁移]`；B4 内置 Sprite 20k 未达、自研实例批次达；过绘/可见上限联动见 PB）；**B10 截图逐像素/B11 像素吸附/集显/端到端呈现/UI 中文/真实阴影仍 `[待实测 GAP-P02]`**；正式门禁待 `wb_app` | PB §5；ER-RA §9.4；perf-sync 遗留 |
| `C-04/GATE-13` | 脚本隔离（**保留门禁**） | 当前：`wb_script` 保留未创建（I-01 B adopted，C-lite deferred）→ 校验 `wb_sim`/`wb_app`/`wb_headless` 无脚本依赖、核心每 tick 循环脚本调用计数==0、`wb_api` 仅保留端口；script-bench 已实测（EV-P25–P28），**0.4 ms 为 M-05 的 P3 条件预留、非当前契约值**；**若 C-lite 重访通过再激活完整门禁**（`OnThink/OnEvent/OnSpawn/OnDeath` 决策边界**超出 C-04 四类扩展，重访需新裁决**；每 tick 脚本总预算熔断；失败回退原生 AI） | **已激活（保留门禁部分）**；完整门禁待 C-lite 重访（M-05；GAP-P03 已有 EV-P25–P28） | C-04 裁决；D-09；I-01；M-05；perf-sync 遗留 |
| `C-04/GATE-14` | 裁决无浮点/无哈希序 | 模拟裁决路径 `f32/f64` 静态扫描零命中（显示/生成白名单除外）；`HashMap::iter` 不进结果；`#![deny(clippy::disallowed_methods)]` | **已激活**（代码规则可起） | D-02；12 §2；R-WG §1.2 |
| `C-04/GATE-15` | 确定性回放与联机门控 | `wb_headless replay` 同 seed+rule_hash+data_hash+命令日志+外部输入 → `world_hash` 与 `NarrativeLog` 哈希一致（D11）；content/rule 不一致拒载（R-MM D10→测试名 `content_mismatch_rejected`）；双实例 loopback 每 50 tick `StateHash` 一致、`world_hash` 按 `HashCadence` 到期点一致（测试名 `net_two_instance_equal`；M-08-2 / V04-R7①）；**v0.3 增 `C-03/NET-01` 锁步门控检查**（build/平台或 DetL2、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`max_snapshot_bytes`/重连超时、`D∈1..4`） | **待激活**（CLI/网络未实现） | R-MM §5.1.4；12 章 D9–D11；D-04r（§F-15） |

### 4.7 超预算降级顺序（与 PB §3.6 一致，R1 不得另创优先级）

1. **脏块跳过**：活跃块（含 8 邻）按块重算；静态/笔刷 24–57×；静止 2–8 µs；注意含 tick 奇偶规则时须 2-tick 保留＋3×3 邻块唤醒（≈18× 放大），建议静态方向偏好（GAP-P08 `[待验证]`）。
2. **非活跃块积分**：每 8 tick 按块坐标错相闭合积分；激活前 `catch_up` 补结；只看模拟状态，不看镜头。
3. **LOD 四档**：L0 完整个体（活跃块/具名，上限 ≤2,000–5,000）/L1 简化代理（4–10 tick 错峰）/L2 统计群体（8–16 tick，成员 ID 可展开）/L3 rtsim 表（10 tick 错峰/季节事件）；档位由逻辑规则固定或存档保存，切换带迟滞（进 2 次热、退 4 次冷），**不得由渲染相机决定**。
4. **同线程跨 tick 分帧**：流场建场 1 ms/tick 分片（1.96 ms → 2–3 帧）；PathQueue 常规 0.20–0.40 ms 摊销、每请求单片 64 扩展，超出 0.40/0.50 ms 即节流、>1.0 ms 峰值上限熔断（§4.2.1/§4.2.3）；元素超 64k 活跃格按块轮转欠账 `elem_backlog`；HTN ≤128/tick；未完成项必须写 `deferred/backlog` 计数，不静默丢。
5. **并行**：仅阶段 2/3/4（及阶段 7 分区隔离内部）；rayon 按 32×32 块/分区只读→私有缓冲；8 线程是拐点（4.65–5.25×，EV-P05）；<0.3 ms 阶段不并行（EV-P06）；阶段 5–8 串行唯一写入；不得后台线程写世界。
6. **感知/规划分频与上限**：感知 2–4、生态 4、家庭 8、聚落 16、政权/经济 40；每 tick 评估次数上限（如 20k 次/tick，超限 visible deferred）；路径挂起上限 4096；低优先级闲逛可降级直线。
7. **渲染侧独立降级**：只改 `wb_render` 视觉项；绝不改模拟精度/活跃块/分频/LOD 成员语义。
8. **质量档位自动降档**：滚动 120 帧 P95 > 预算×1.25 持续 3 s 降一档；恢复需 <预算×0.6 持续 30 s 且距上次降档 >60 s（PB §3.6）。

**可观测指标（写入 `wb_headless bench` JSON）**：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier{L0,L1,L2,L3}`、`active_chunks`、`elem_active_cells`、`elem_backlog`、`spatial_rebuilds`、`deferred_evals`、`alloc_per_step`、`speed_achieved`、`backlog_ticks`、分项 `mem_mib`（PB §3.7）。

---

## 5. R1 各章引用方式与变更流程

### 5.1 引用语法（强制）

1. **引用格式**：行内写 `〔R0:C-01/H-03〕`（表号/行号），需要解释时补“见该行”而不复制数值。可读性需要出现字段名/枚举名时，名称必须与本表逐字一致。例：
   - “热层 `elev` 为 `i16`、分米，位于偏移 2–3（见 `C-01/H-03`）；总热层恰好 16 B（`C-01/K-04`）。”
   - “火/冰只由 `state` 表示（`C-01/STATE-01`、`C-01/STATE-02`），`flags` 不再承载火/冰（`C-01/FLAG-*`）。”
   - “火蔓延归阶段 2、周期 1、预算键 `BUD-ENV-A`（`C-02/SYS-0010`、`C-04/STG-2A`）。”
   - “存档地形写入段 18，元素层为子区 18C（`C-03/SAVE-18`）。”
   - “默认档 1024² 单步 P95≤4 ms / P99≤8 ms（`C-04/TIER-02`、`C-04/GATE-09`）。”
2. **禁止事项**：不得另起字段偏移/位定义；不得另起 `SystemId` 名称或数值；不得自定 crate 依赖；不得重编存档段号；不得复制并改写预算数字（尤其不要把 PB §3.3 旧 0.30/0.80/0.50 与 2b 0.5 相加成 4.5 ms，或把 100 ms/tick 写成 4 ms）；不得把“设计冻结”写成“已实测达标”；不得把 `[待实测 GAP-Pxx]` 去掉戳。**v0.2 额外禁止带回的旧口径**：planning 1.00 ms＝0.30+0.70（应 0.80＝0.30+0.50，PathQueue 1.0 为峰值上限）；时间轮 1024 桶（应 4096）；存档段 23–28/段 26 `ops_receipts`（应 0–22、`ops` 入段 11）；“9 阶段/9 步”（应 8 阶段＋`Publish` I/O 子步）；`wb_script` 作为 active crate（应保留不建）；`BATTLE` 单号（应 `COMBAT`+`WAR`）；`DECISIONS-BASELINE §4` 旧编号/偏移（应引本表）。
3. **R1 章节允许做的事**：展开本表语义、给伪代码/数据结构/示例、给 RON schema（若需要新增字段须走变更流程）、声明 owner 章内的领域类型（如 `Job`/`Reservation`/`CreatureDef`/`WeatherCell`）——但其跨章字段与约束必须回引本表行。若发现本表缺项，先写 INBOX 变更请求，不在章内“临时定义”。
4. **R1 自检三问**：① 我的数字/字段/ID/段号/预算是否都有 `〔R0:...〕` 或本表未覆盖时的 owner 章引用？② 是否与 D-01/A-01/A-02/D-02/D-03/D-04/D-05/D-06/D-09/D-10 一致？③ 是否存在旧稿冲突（尤其 `CellFields` repr(C) padding、`flow_dir` 8<<5、旧 9 步阶段、旧 0.50 路径预算、旧段 17/19、20–22 撞号）被我无意带回？三项任一否，回改。

### 5.2 各章引用映射（R1 必读；不改变各章 owner）

| 章 | 必引表/行（最少） | 说明 |
|---|---|---|
| 00 总纲要 | C-01~C-04 总览；C-03/SAVE-00..22；C-04/GATE；第 6 节变更记录 | 只汇总与索引，不重复定义 |
| 01 需求与约束 | C-04/TIER、GATE；C-02 确定性；C-03/CRATE | 非功能指标引用本表，不另造口径 |
| 02 技术栈与架构 | C-03 全表；C-02/STAGE；C-01/K；C-04/STG | 8 阶段、线程模型、crate 分层 |
| 03 世界生成与地形 | C-01/H、C-01/D、C-01/INV；C-03/SAVE-18；C-02/SYS-0001/0019；C-04/BUD-GEN | 17 步管线、字段 owner、rehydro |
| 04 气候与生态 | C-01/STATE、FLAG、W-01、W-04、D-01；C-02/SYS-0010/11/15/17/18/60-62/8B（WIND）；C-04/ENV | 气候/生态/火水/植被分频与状态位；风场走 `WIND` |
| 05 生物与神话 AI | C-02/SYS-0020/21/30/31/33/50/52；C-03/TYPE-13/14/21；C-04/BUD-PER/PLAN | LOD、感知、Intent、HTB 配额 |
| 06 人类个体与家庭 | C-02/SYS-0063/64/73/77/8C（IGNITE）；C-03/ID、SAVE-07/08；C-04 | 家庭 8 tick、人生事件、火种抽样 `IGNITE`、稳定 ID |
| 07 劳动建造与物流 | C-02/SYS-0034/51/53/65/66；C-03/SAVE-09/11；C-04/MOVE | Job/Reservation/ops；不自造调度频率 |
| 08 文明经济与政权 | C-02/SYS-0065-71/8F（RUMOR）；C-03/SAVE-16、TYPE-34；C-04/CYC；C-03/ID | 聚落 16、经济/政权 40、T0–T3；信仰结算 owner=21（08 引用 `FAITH`）；置信度 +410 Q12/周期（R0-DEC-05） |
| 09 寻路与空间索引 | C-02/SYS-0032/8E（PATH_TIE）；C-03/CRATE-04；C-04/STG-4P、BUD-PATH、GATE-08 | 路径常规 0.20–0.40 ms 摊销、峰值子预算 0.50、PathQueue 1.0 ms 峰值上限/守卫；`wb_path` 解耦 |
| 10 渲染与像素美术 | C-03/CRATE-08、TYPE-01/02/08/09；C-04/RENDER；C-01/D | 只消费视图；渲预算独立；LOD 只由模拟给 |
| 11 UI 与图标设计 | C-03/TYPE-09/10/11/12；C-04/BUD-VIEW/RENDER-02 | 工具/覆盖层/调试面板；UI≤1 ms |
| 12 确定性存档与重放 | C-02/HASH-01；C-03/SAVE-00..22（`ops` 入 11）、TYPE-15/16/17/18/32/33；C-04/GATE-03..06/15 | 段表 0–22、`world_hash`（懒层规范化 `C-01/INV-09`）、`DetL1/2/3`；D9 镜头/热块、D10 速度/暂停、D11 外部输入回放（见 `r0-v02-changes.md` 编号映射） |
| 13 性能工程与基准 | C-04 全部（§4.2 常规/峰值两列、§4.2.1/§4.2.3）；C-02/FREQ、WHEEL-01（4096 桶）；C-04/GATE | 预算唯一来源；`wb_headless bench`；13 章须按 v0.2 回改 planning 0.80/时间轮 4096 |
| 14 测试与验证 | C-04/GATE；C-02 确定性；C-01/INV | 测试门禁与回归种子 |
| 16 里程碑路线图 | C-04/TIER、GATE；C-03/SAVE | 里程碑验收引用 |
| 19 元素与网格物理 | C-01/W-02、C-01/INV-07；C-02/SYS-0012-14；C-03/CRATE-05；C-04/BUD-ENV-B | 4B/格稀疏层、活跃上限、桥接 |
| 20 内容数据大全 | C-02/SYS-0004/53/90（CONTENT_GEN）；C-03/CRATE-03；C-04/BUD-SCRIPT | `CreatureDef`/规则 DSL/权重表归本章；`wb_script` 保留不建；跨章 ID 引用本表 |
| 21 天气灾害与神力 | C-02/SYS-0003/15/16/69/6E（FAITH）/8B（WIND）/91（DOOM）；C-03/TYPE-04..07、SAVE-16C/16D；C-04/ENV-01 | `PowerOp`/`WeatherCell`/`Hazard`；信仰结算 owner=21 |
| 22 宏观历史与叙事 | C-02/SYS-0080-84/89；C-03/SAVE-14/21、TYPE-17 | Fact vs Narrative；编年史 |
| 23 多人联机与 Mod | C-03/CRATE-06（保留）/07/11、SAVE-17/19/20、TYPE-15/16/18/19；C-02/SYS-8000；C-04/GATE-15 | 命令模型、mod/patches/mod_data、SystemId 分配；`wb_script` 保留不建（I-01） |
| 24 LLM 叙述层 | C-03/CRATE-12、SAVE-21/22；C-02/SYS-0084；C-04/GATE-13 | 外部输入录制、离线回放、默认关闭 |
| 25 美术素材规格 | C-04/RENDER/MEM-08；C-03/TYPE-08/09；C-01/D-04 | 纹理/动画/粒子只做视觉 |
| 26 Demo 与验证用例 | C-04/GATE；C-02 确定性；C-01/INV | 用例编号映射门禁 |
| 27 术语与决策索引 | C-01~C-04；第 6 节变更记录 | 术语表映射行号与裁决号 |

### 5.3 变更流程（提出 → 主进程裁决 → 版本号＋变更记录）

1. **提出**：任何子进程/章节作者用追加方式在 `synthesis/blueprint/INBOX.md` 写 `[CONTRACT-CHANGE]` 条目，模板：
   ```text
   [CONTRACT-CHANGE][C-0x][目标行号]
   提议者/日期：
   问题与证据（路径:行号或 EV/EV-P/GAP）：
   建议新增/修改（字段/编号/数值/依赖/段号）：
   影响章与迁移方式：
   是否有替代方案/被否理由：
   ```
2. **受理与裁决**：由主进程（R0 契约 owner）裁决；涉及字段语义/架构边界须对照 `CONFLICT_ADJUDICATION.md` 或写入新裁决；涉及性能数字须先有 EV-P 实测或明确标 `[推算]`/`[待实测]`，不得以章节需要为由编造；涉及 Mod/联机/存档需 12/23/24 owner 会签。裁决结论只能是：接受（生成新版本）、拒绝（记明理由）、延后（标 `[待裁决]` 并记 owner/验证方式）。
3. **版本号与留痕**：接受后递增版本：v0.1→v0.2（增量/语义澄清）或 v1.0（首次正式冻结）；**任何已发布行号不改语义**，变更行保留旧号并标 `deprecated in vX.Y` / 新行给新号；更新第 6 节变更记录（版本、日期、表、行号、旧→新、依据、影响章），并同步更新 `CONTRACTS-R0-SUMMARY.md`。重要变更须同时写 `INBOX.md` 通告或由主进程广播。
4. **冻结窗口与例外**：R1 波 1 开工后默认锁表；仅允许“阻塞性缺陷/裁决冲突/新原型实测推翻假设”三类触发变更。R1 各章不得自行改本表；R2 以“引用行号可解析 + 四表一致”审校，发现章内私改即 FAIL 并回退。
5. **兼容性**：`SystemId` 数值、存档段号、热层字段偏移、`wb_api` 公共字段属于**破坏性契约**，修改需 major 版本（或 `format_major`/`WB_API_VERSION` 同步升 + 迁移器）；文档/预算的澄清性修改可 minor。新增字段只能进入暖/冷层，除非走 A-01 的重访流程并给出内存/耗时实测。

---

## 6. 变更记录

| 版本 | 日期 | 变更 | 依据/说明 |
|---|---|---|---|
| v0.1 | 2026-12-17 | 首版 R0 冻结：① C-01 给出 `TerrainBase` 16 B 零填充重排与位域/暖层/元素层/不变量；② C-02 冻结 8 阶段、64 行 `SystemId`、`FreqSpec`/`freq.ron` 草案与 `derive_seed`；③ C-03 冻结 14 个 crate 依赖、`wb_api` 22 类纯类型、ID/句柄与段 0–22（含 `chunks_state/mods/patches/mod_data/narrative_log/external_inputs`）；④ C-04 冻结三档阶段分配（1024² 4.00 ms）、内存/渲染预算、15 项 CI 门禁；⑤ 建立引用语法与变更流程 | A-01/A-02/A-03、D-01…D-10、C-01…C-04、DR-01…DR-08、PB v1.0、R-WG/R-SA/R-MM/R-WX/R-HL/R-CR；相对 R-WG §1.1.2/§5.5 修正对齐填充；相对草案 12 旧表重排 10/17/19 段并新增 20–22 |
| v0.2 | 2026-12-17 | R1 对齐修订（主进程裁决落实）：① 权威优先级（本文件唯一权威；`DECISIONS-BASELINE §4` 改索引）；② `SystemId` 补登 `WIND/IGNITE/SPAWN/PATH_TIE/RUMOR/CONTENT_GEN/DOOM`（`SYS-008B..0091`）与 `RELATION/MOOD/REPRO`（`SYS-0092..0094`，来源 r1-ch06，总表 74 行）＋别名映射＋`BATTLE→COMBAT+WAR`＋`freq.ron` 一致性检查；③ 8 阶段＋`Publish` 子步统一（不写 9 阶段）；④ 时间轮 4096 桶（`C-02/WHEEL-01`）；⑤ `wb_script` 移出 active（13 active＋1 reserved）；Bevy 0.20.1/工具链（`BEVY-01`/`ENV-01`）；`wb_data` 名称冻结；I-01/I-02/I-03 约定；⑥ 补登记类型 `TYPE-23..34`（`Location::Container`/`ToolItem` 等）；⑦ 存档段 0–22 统一（`jobs_ops` 段 11；BL-C-26 23–28 作废）；⑧ C-04 GAP-P17 新口径：常规/峰值两列（1024² 常规 2.32/峰值 4.00 ms）、CA 全图 1.79 禁常态、PathQueue 1.0 峰值上限/常规 0.2–0.4 摊销、规划峰值 0.80（0.30+0.50）、降级触发 `DEG-01..07`；⑨ 置信度 +410 Q12/周期、信仰结算 owner=21 `FAITH`、`R0-DEC-01..13` 登记；⑩ 门禁 GATE-02/08/13 更新 | 主进程 R0 v0.2 裁决（见 `CONFLICT_ADJUDICATION.md` §F）；CH-01/02/07/08/12；I-01/I-02/I-03 verdict；PB v1.0 §3.3/§3.4/§3.6；QA 红队 P0；`r0-v02-changes.md` |
| v0.3 | 2026-12-17 | 核验残留闭合（独立核验 `r0-v02-verification` P0×4＋P1×10）：① **D-01r/A-01r**：§1 改“语义与 D-01 一致、字段/位域/偏移以本节为唯一权威”，补 `TerritoryChunk`/拒延 WX-02 位占用（§F-13）；② **D-02r（RT-04）**：`INTEGRATE` 默认关（`enabled=false`）、DA-11 严格等价通过才启用、fallback=`DeferredSettlement`、误差界仅观测（`SYS-0018`/`freq.ron`/§2.4⑦/`GATE-04`；§F-14）；③ **D-04r（RT-06）**：新增 `C-03/NET-01` 锁步门控（同 build_hash/平台或 DetL2、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`Authority` 可切换、按档 `max_snapshot_bytes` 2/8/32/64 MiB 与超时 30/30/90/180 s、`D` 可配 1–4 默认 2；§F-15）；④ **D-07r（RT-07）**：`EVO` 改 `Background/Periphery` 持久分区、随机含 generation/regionId/speciesId/step/salt＋排序归约＋区域子种子（`SYS-0076`；§F-16）；⑤ **P1**：`C-04/PATH-01` 固定工作量配额（256/64/384/512/2048/4096/8）＋`GATE-08`/`DEG-03/04` 墙钟仅验收/降级触发；`C-01/INV-09`/`W-06` 懒层哈希规范化＋`SPARE` 恒 0；`DetL1–3`/`LOD0–LOD3`/`T0–T9` 命名；`Price(i64)`/16 商品 v1/24 上限/09-15 共享账本/T3 单写者（`TYPE-35`、`SYS-0068/0071`）；`CELL=4` 冻结（16×16 列 Phase 2 重访）；D-08r 边界（§F-19）；`BUD-SCRIPT` 对齐 M-05（当前 0；P3 条件预留 ≤0.4 ms）；`GATE-13` 注 `OnThink…` 超 C-04 四类；`GATE-12` 渲染实测措辞；Move 0.40 vs 0.47 ms 口径（GAP-P21 关闭）；数字来源三层分工措辞；`FreqSpec` 补 `sym/enabled`；owner 06/16→06/22；`INV-03` v1；`STG-2` 依据措辞；`R0-DEC-14..21` | 独立核验 `synthesis/qa/r0-v02-verification.md`（P0×4、P1×10）；主进程 v0.3 要求；QA 红队 RT-04/05/06/07/12/14/15/16/19/23；perf-sync v02 遗留；SHARED_CONTEXT §9 M-01…M-06；`r0-v03-changes.md` |
| v0.3.1 | 2026-12-18 | **M-09 批量裁决勘误（不改已冻结数字/编号）**：① T-02：`C-04/MEM-05` `BlockPresence` 96 B/chunk 算术错 → **768 B/chunk**（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB），CSR 6 层 `starts` 384 KiB@1024²；② T-03：`Ledger`/`corpses`/`meals`/`detritus_pool` 归 **16B 子区 `ecology_state`**（稀疏、入 `world_hash`；`Burns` 按 `C-01/W-04` 稀疏入档；owner 12 登记、04 引用；关闭 R0-OPEN-10 该项）；③ T-12：`C-03/SAVE-18` 18D 增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` 不入档；④ T-04：`C-04/RENDER-04`/`MEM-08` 过绘分档 low/medium ≤2.5×、high（仅桌面独显）≤10×；可见实体 ≤5,000 保留、20k 仅 B4/B5 压测；⑤ T-10：`SYS-008B WIND` v1 单一 `wind.dir`（默认 West）、3 风带 P1 重访；T-14：`SYS-0001` 水力侵蚀默认 `erosion=none`（开启须升 `GEN_VERSION` 重录金值）；T-01：`SYS-0018` 补“默认档 P1 仅启用脏块跳过+分频”；T-11：`lapse_c_per_m=0.35` 校正为 `climate.ron` 可配（v0.3 误写 `worldgen.ron`）；⑥ M-08-2 附带勘误：`SYS-0086 HASH`/`TYPE-17` 区分轻量 `StateHash`（50 tick）与低频全图 `world_hash`（默认 400 tick/命令驱动 `HashCadence`，禁每 50 tick 全图）；⑦ T-22/T-23/T-24 等索引性说明入 §6.2；`R0-DEC-22/23`；R0-OPEN-10/12/13 更新、新增 R0-OPEN-15/16（4096² 大档评估、M-11 多尺度方向性提案） | `SHARED_CONTEXT.md` §12（M-09 T-01…T-32）、§11（M-08-2）；`synthesis/qa/r1-open-items-triage.md` §2；`fix-r0v03-residuals-log.md` §7；`impl-review-i1-wbapi.md`（FreqSpec 已实现 sym/enabled，无需改）；`r0-v031-changes.md` |
| v0.3.2 | 2026-12-18 | **M-13 最小勘误（不改已冻结数字/编号）**：① X-04/R2I-0141：§3.2.1 归属说明 `Wake` owner 改 **07**（09 仅约定 `Wake::Path` 触发）；② R2I-0059/0060：SAVE-18C 补登 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec` 子块与 `HeatSources`（归 **18C**，入 `world_hash`；02 旧写 18B/16C 作废）；SAVE-10 `chunks_state` 增 `elem_backlog_cursor`/`coarse_backlog`；③ R2I-0175：§2.1/§2.4 登记 `StageSeeds[16]=GEN_HISTORY` 槽及派生式（`GEN_STAGE_SALT` → `GEN_HISTORY_ATTEMPT_SALT` 两步；槽 17–31 仍预留）；④ R2I-0143：§7 `R0-OPEN-09` FD 计数口径改 `FD-01…FD-73`（74 SystemId − 1 非周期 `WORLDGEN`，以 13 章为准） | `synthesis/qa/R2_ISSUES_REGISTRY.md`（R2I-0141/0059/0060/0175/0143）；`r2-early-review-wave34b.md` X-20/X-21/X-34；`r2-early-review-wave34.md` N-13；`synthesis/qa/master-rulings-m13-log.md`；`r0-v032-changes.md` |

**v0.1 相对上游稿的关键修正（供 R2 对照）**：
- **对齐修正**：R-WG §5.5 `CellFields` 草案在 `repr(C)` 下因 `owner` 对齐产生 3 B 填充（20 B）；本表重排为零填充 16 B（`C-01/H-*` 偏移为唯一权威）。
- **`flow_dir` 语义**：按 D-01 改为“低 5 位等级、high 3 位方向；等级 0 方向清零；禁止 `8<<5`”，覆盖 R-WG §1.1.2 的“高 3 位方向 8=无下游”旧写法。
- **EcoDynamic 粒度**：按任务书/D-01 采用 64×64 懒分配块（2–3 B/格），并明确第三字节 `aux` 默认不分配；R-WG 的 32×32 `ChunkWarm` 等价语义保留。
- **阶段与预算**：PB §3.3 的 9 子步按 8 阶段合并；2b `grid_physics` 0.50 ms 纳入 2a+2b；v0.1 的“规划 1.00 ms＝0.30+0.70”已被 **v0.2 §4.2.1 取代**（规划峰值 0.80＝0.30+0.50；PathQueue 1.0 为峰值上限/硬守卫；常规/峰值两列）。
- **存档段**：解决各专题 20–22 撞号（R-MM 的 mod_data/narrative_log/external_inputs、R-WX 的天气/信仰等）：统一 20 `mod_data`、21 `narrative_log`、22 `external_inputs`；`chunks_state` 置 10、`mods` 置 17、`patches` 置 19；旧随机根并入段 5、旧预留并入段 9、旧校验和迁至 footer；元素层/天气分区作为段 18/16 子区。
- **`wb_api` 边界**：采纳 D-03/D-09，`wb_render` 只依赖 `wb_core+wb_api`；`wb_save` 不依赖 `wb_sim` 实现（经 `SaveSectionProvider`）；`wb_script` 在 v0.2 改为**保留名不创建**；新增 `wb_mod`/`wb_net`/`wb_narrative` 为可选 L3/L2 crate。

**v0.2 相对 v0.1 的关键修正（供 R2 对照）**：
- **权威**：本文件为字段/SystemId/阶段/分频/crate/存档段号/预算唯一权威；`DECISIONS-BASELINE.md` §4 已改为指向本表；旧 1–30 十进制 SystemId、段 23–28、9 阶段表述全部作废。
- **SystemId**：新增 `0x008B WIND`、`0x008C IGNITE`、`0x008D SPAWN`、`0x008E PATH_TIE`、`0x008F RUMOR`、`0x0090 CONTENT_GEN`、`0x0091 DOOM`、`0x0092 RELATION`、`0x0093 MOOD`、`0x0094 REPRO`（后三个来源 r1-ch06）；`BATTLE` 拆为 `COMBAT`（0x0052，阶段 6）+ `WAR`（0x006B，阶段 7）；别名表 §2.2.1；`freq.ron` 一致性检查 §2.2.2；总表 74 行。
- **crate**：active 13（CRATE-01..05、07..14）＋reserved 1（CRATE-06 `wb_script`）；`wb_data` 不改名；Bevy 0.20.1（`=0.20.1`，触发条件 `=0.18.1`）；I-02 B0 权重表数据机制、无新 crate。
- **类型**：`TYPE-23..34` 补登记（`Location::Container`、`ItemTrack`、`ToolItem`、`EquipSlot`、`BlueprintDef`、`Stockpile/AcceptFilter`、`RecipeDef`、`WorkOrderDef`、`JobStep/Reservation`、`Change`、`ChunkDelta/EntityDelta`、`TerritoryField/ProminenceCell`）。
- **存档**：段 0–22 唯一；`jobs_ops` 归段 11（含 `ops` 窗口 W=4096/硬顶 65536）；`ScheduledOp` 随 16C；BL-C-26 23–28 与 BL-C-23 段 26 作废。
- **预算**：§4.2 改“常规负载/峰值负载”两列（1024² 常规 2.32 ms / 峰值 4.00 ms）；CA 全图 1.79 ms 禁常态（常规活跃块 0.3–0.6 ms，2a 峰值 0.60）；PathQueue 1.0 ms 为峰值上限/硬守卫、常规 0.2–0.4 ms 摊销、规划峰值 0.80（0.30+0.50）；新增 §4.2.3 `DEG-01..07` 降级触发；GATE-08/13 更新。
- **调度**：时间轮 4096 桶（覆盖 10.24 年）＋溢出表＋16C 重建；8 阶段＋`Publish` 子步统一；`FAITH` 信仰结算 owner=21；经济置信度 +410 Q12/周期。
- **裁决登记**：§6.1 `R0-DEC-01..13`；其余 R1 open 项见 `synthesis/blueprint/r0-v02-changes.md` “待 R2 裁决”清单。

**v0.3 相对 v0.2 的关键修正（供 R2 对照）**：
- **D-01r/A-01r（P0-01）**：C-01 措辞改为“语义与 D-01 一致、字段/位域/偏移以本节为唯一权威”；明确 `TerritoryChunk`（`W-03`）；WX-02 对 `state[7:4]`/`flags` bit7（`FLOOD`）的占用申请拒绝/延后；`INV-03` 改“v1 为 26”；`CONFLICT_ADJUDICATION.md` §F-13 落裁决文本。
- **D-02r（P0-02，RT-04）**：`INTEGRATE` 默认关（`freq.ron` `enabled: false`）；仅 DA-11 严格等价（同 tick `world_hash` 相等）通过后启用；fallback=`DeferredSettlement`；误差界只作观测、不得替代 D9 哈希相等；`GATE-04` 同步。
- **D-04r（P0-03，RT-06）**：新增 `C-03/NET-01`（P2 锁步门控、`Authority` 可切换、按档 `max_snapshot_bytes` 2/8/32/64 MiB、重连超时 30/30/90/180 s、`D` 可配 1–4 默认 2、快照必含清单、`GATE-15` 增锁步门控检查）。
- **D-07r（P0-04，RT-07）**：`EVO` 改为 `Background/Periphery` 持久分区、400 tick 固定工作量、随机含 generation/regionId/speciesId/step/salt＋`(speciesId,variantId)` 稳定排序归约＋区域独立子种子；`grazed` 统一 10 tick。
- **P1 闭合**：`C-04/PATH-01`（固定工作量配额 `PATH_REQUESTS_PER_TICK=256`、`SLICE=64`、`ASTAR 384/512/2048`、`MAX_PENDING=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`；长距流场/Portal，`Unknown≠No`）＋`GATE-08`/`DEG-03/04` 墙钟仅验收/降级触发；`C-01/INV-09`＋`W-06` 懒层哈希规范化（全零已分配≡未分配、`SPARE` 恒 0、`warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`）；确定性 `DetL1–3`／模拟档位 `LOD0–LOD3`／测试 `T0–T9`；`Price(i64)`（`TYPE-35`）、16 商品 v1/24 上限、09/15 共享 `RecipeDef`/`Stock`/账本、T3 单写者 08；`CELL=4` 冻结（16×16 列 Phase 2 重访）；D-08r（`lapse_c_per_m=0.35` 保持 `climate.ron` 可配［v0.3.1 T-11 校正］、轻物理边界）；`BUD-SCRIPT`/§3.1.1 对齐 M-05（当前 0；P3 条件预留 ≤0.4 ms）；`GATE-13` 注 `OnThink…` 超 C-04 四类；`GATE-12` 更新 render-demo 实测措辞；Move 0.40 ms 峰值覆盖 ≤~8,500 具名移动/tick、10k≈0.47 ms 仅压力档极限（GAP-P21 关闭）；数字来源三层分工（预算数字权威 R0 C-04／实测唯一来源 PB／13 章执行引用）；`FreqSpec` 补 `sym`/`enabled`；`SYS-0092`/`SAVE-08` owner 06/22；`STG-2` 依据措辞修正；`R0-DEC-14..21`。

### 6.1 v0.2/v0.3 补充裁决登记（R0-DEC-*）

| 编号 | 裁决 | 落点 | 依据 |
|---|---|---|---|
| `R0-DEC-01` | 权威优先级：本文件为字段/SystemId/阶段/分频/crate/存档段号/预算唯一权威；`DECISIONS-BASELINE §4` 仅作索引并指向本表 | 文件头、§0.1/0.4 | 主进程裁决 #1 |
| `R0-DEC-02` | Bevy **0.20.1**（`=0.20.1`；新仓库未动工、视觉层 crate 占位；触发条件：已有 0.18 动工代码/0.20.1 阻塞→精确锁 `=0.18.1`） | `C-03/BEVY-01`、`C-03/ENV-01` | 主进程裁决 #2；D-03/BL-C-24 |
| `R0-DEC-03` | `wb_script` 移出 active crate 列表：**保留名，不创建**；仅 `wb_api` 端口预留；I-01 B adopted，C-lite/D deferred；active 13 + reserved 1 | `C-03/CRATE-06`、`C-02/SYS-0004`、`C-04/BUD-SCRIPT/GATE-13` | 主进程裁决 #3；I-01 verdict |
| `R0-DEC-04` | 内容 crate 保持 **`wb_data`**（不采用 `wb_content`）；I-03 B 分阶段（P0/P1/P2，P3 后置） | `C-03/CRATE-03`、§3.1.1 | 主进程裁决 #4；I-03 verdict |
| `R0-DEC-05` | 经济置信度：D-05“+1/365 每日”按周期折算为 **+410 Q12/经济周期**（40 tick/周期，10 周期/年回满 4096）；08 §2B owner，参数入 `wb_data` 并计入 `data_hash` | `C-02/SYS-0068`、§5.2/08 | 主进程裁决 #9；CH-08 Q-08-01 |
| `R0-DEC-06` | 信仰结算 owner＝**21 章 `FAITH` 系统**（`SYS-006E`，阶段 7，周期 40，IdMod(faith_id)，`BUD-CYC`）；08 章 §4 引用/读结算事实；`FaithState` 入段 16D | `C-02/SYS-006E`、`C-03/SAVE-16` | 主进程裁决 #9；CH-08 Q-08-02 |
| `R0-DEC-07` | SystemId 补登 10 个（`SYS-008B..0091` 七个＋`SYS-0092..0094` 的 `RELATION/MOOD/REPRO`，来源 r1-ch06）＋别名映射＋`BATTLE→COMBAT+WAR`；总表 74 行；`freq.ron` 一致性检查；阶段统一 8 阶段＋`Publish` 子步 | §2.1、§2.2.1、§2.2.2、§2.3 | 主进程裁决 #6；r1-ch06 补充 |
| `R0-DEC-08` | 存档段统一 **0–22**；`jobs_ops` 归段 11；BL-C-26 23–28 与 BL-C-23 段 26 作废；R-MM D9–D11 统一编号（映射见 `r0-v02-changes.md`） | `C-03/SAVE-11`、§3.4 引言 | 主进程裁决 #7 |
| `R0-DEC-09` | 预算 GAP-P17 新口径：1024² 4.00 ms 上限；CA 1.79 ms 全图最坏禁常态（常规活跃块 0.3–0.6 ms）；PathQueue 1.0 ms 峰值上限、常规 0.2–0.4 ms 摊销（超出节流/分帧）；规则 ≤0.30 ms、规划峰值 0.80 ms 共享；常规/峰值两列＋降级触发 `DEG-01..07` | §4.2、§4.2.1、§4.2.3、§4.3、`GATE-08` | 主进程裁决 #8；PB §3.3/§3.4/§3.6 |
| `R0-DEC-10` | 新类型登记：`Location::Container`、`ToolItem` 等 `TYPE-23..34` 入 C-03；`Location::Consumed` 不变；`wb_ui` 非独立 crate | §3.2.1 | 主进程裁决 #9；CH-02/07/08/12 |
| `R0-DEC-11` | 时间轮固定 **4096 桶**（覆盖 4096 tick＝10.24 年）＋溢出表；到期在阶段 1 `pop_due`；`ScheduledOp` 随 16C 入档/重建；13 章原 1024 桶作废 | §2.3 `C-02/WHEEL-01` | 主进程裁决 #9；vol-01/05；CH-02 |
| `R0-DEC-12` | I-02 B0：权重/效用/参数表作为**数据机制**（离线调参→可读 RON 表→纯 Rust 确定性求值＋可解释理由），无新 crate；AI 主路径仍为规则/效用；B1/C deferred、D rejected | §3.1.1、`C-03/CRATE-03` | 主进程裁决 #5；I-02 verdict |
| `R0-DEC-13` | 预算语义：墙钟毫秒仅作验收目标/降级触发/遥测；逻辑调度一律用固定工作量（活跃块、元素格、A* 扩展、评估次数、请求条数），墙钟不决定单步结果 | §4 引言、§4.2.3 铁律、`C-04/PATH-01` | PB §0.3 规则 5；QA 红队 P0 |
| `R0-DEC-14` | **D-01r/A-01r**：12 字段含 `resource`、`state[7:4]=stage`、`flags.SNOW`、零填充 16 B、`TerritoryChunk`；拒绝/延后 WX-02 对 `state[7:4]`/`flags` bit7（`FLOOD`）的占用；`wb_world::elem` 为模块非独立 crate | §1 引言/冻结说明、`C-01/W-03`、`C-03/CRATE-05` | 核验 P0-01/RT-02/RT-17；§F-13 |
| `R0-DEC-15` | **D-02r**：`INTEGRATE` 默认关；仅 DA-11 严格等价（同 tick `world_hash` 相等）通过后启用；fallback=`DeferredSettlement`；误差界仅观测、不替代 D9 哈希相等 | `C-02/SYS-0018`、`freq.ron`、§2.4⑦、`C-04/GATE-04` | 核验 P0-02/RT-04；§F-14 |
| `R0-DEC-16` | **D-04r**：P2 锁步门控（同 `build_hash`+同平台/架构或 DetL2；`data_hash`/`rule_hash`；周期 `StateHash`；`.wbd` dump；Mod 回退；`Authority` 可切换）；按档 `max_snapshot_bytes` 2/8/32/64 MiB、重连超时 30/30/90/180 s；`D` 可配 1–4 默认 2；快照必含清单 | `C-03/NET-01`、`C-04/GATE-15` | 核验 P0-03/RT-06；§F-15 |
| `R0-DEC-17` | **D-07r**：Auto-Evo 默认关；开启仅在 `Background/Periphery` 持久分区每 400 tick 固定工作量；随机含 generation/regionId/speciesId/step/salt＋`(speciesId,variantId)` 排序归约＋区域独立子种子；有状态子流入档；`grazed` 统一 10 tick | `C-02/SYS-0076`、`C-01/W-01` | 核验 P0-04/RT-07；§F-16 |
| `R0-DEC-18` | 路径固定工作量配额 `C-04/PATH-01`（256/64/384/512/2048/4096/8；长距流场/32×32 Portal；`Unknown≠No`）；墙钟仅验收/降级触发阈值；Move 0.40 ms 覆盖 ≤~8,500 具名移动/tick（GAP-P21 关闭） | §4.2.4、`GATE-08`、`DEG-03/04`、`STG-6`/`BUD-MOVE` | 核验 P1-01/RT-05；perf-sync 遗留 |
| `R0-DEC-19` | 懒分配层哈希规范化（`C-01/INV-09`/`W-06`）；保留位/`SPARE` 恒 0；确定性分级 `DetL1–3`／模拟档位 `LOD0–LOD3`／测试 `T0–T9`；`FreqSpec` 补 `sym/enabled` | §1、§2.3、§2.4⑥、`GATE-03` | 核验 P1-03/P1-05/P2 |
| `R0-DEC-20` | 经济/内容：`Price(i64)`、16 商品 v1/上限 24、09/15 共享 `RecipeDef`/`Stock`/账本、T3 单写者 08；`CELL=4` 冻结（16×16 Phase 2 重访）；D-08r 边界（`lapse=0.35` 单源） | `TYPE-35`、`SYS-0068/0071`、`SYS-0013`、`C-01/D-03` | 核验 P1-02/P1-04/P1-06/RT-14/16；§F-19 |
| `R0-DEC-21` | 脚本预算对齐 M-05（当前 0；P3 条件预留 ≤0.4 ms；wasmi 默认/wasmtime 离线/Rhai ≤~20 次/tick）；`OnThink…` 超 C-04 四类需新裁决；数字来源三层分工；`GATE-12` 实测措辞；Move/GAP-P21 口径 | §3.1.1、`BUD-SCRIPT`、`GATE-12/13`、§4 引言 | 核验 P1-07/08/09；perf-sync 遗留 |
| `R0-DEC-22` | **v0.3.1 M-09 勘误**：T-02 `BlockPresence` 768 B/chunk（1024² 768 KiB、2048² 3 MiB；CSR 6 层 `starts` 384 KiB@1024²）；T-03 `Ledger`/`corpses`/`meals`/`detritus_pool`→16B `ecology_state`（`Burns` 按 `W-04` 稀疏）；T-12 18D `resources`（`OreVein`，入 `world_hash`）＋`gen_meta`（`WorldHeader`，入 `data_hash`）；T-04 过绘 low/medium ≤2.5×、high ≤10×；T-10 单 `wind.dir`（默认 West）；T-14 `erosion=none`；T-01 积分默认关（P1 仅脏块跳过+分频）；T-11 `lapse` 在 `climate.ron`；M-08-2 `StateHash` 50 tick vs 全图 `world_hash` 低频 400 tick/命令驱动 | `C-04/MEM-05/MEM-08/RENDER-04`、`C-03/SAVE-16/18`、`C-02/SYS-0001/0018/0086/008B`、`C-01/D-03`、`TYPE-17` | SHARED_CONTEXT §12 M-09 T-01…T-32；§11 M-08-2；`r1-open-items-triage` §2 |
| `R0-DEC-23` | **索引性说明**（不改 R0 表）：T-22 DetL3 热点定点化按 M13 压测后走 R0 变更，首版验收只写 DetL1 硬门禁＋DetL2 生成金值双平台，联机按 DetL2 内容哈希门控；T-23 教训编号 L37–L40 按 DR-03/任务卡；T-24 I0–I6 ↔ M/C/A/V 以 16 §1.6 为权威、I 轴不合并编号；T-05/T-06/T-07/T-08/T-09/T-13/T-15…T-32 见 §6.2 | §6.2 | SHARED_CONTEXT §12 M-09 |
| `R0-DEC-24` | **v0.3.2 M-13 最小勘误**：① `Wake` owner=07（X-04）；② `HeatSources` 归 18C 并入 `world_hash`，18C 三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec` 入档，段 10 `chunks_state` 增 `elem_backlog_cursor`/`coarse_backlog`；③ `StageSeeds[16]=GEN_HISTORY`（槽 17–31 预留）+ attempt 派生式；④ FD 计数唯一口径 `FD-01…FD-73` | §2.1、§2.4、§3.2.1、§3.4 `SAVE-10/18`、§7 `R0-OPEN-09` | R2 台账 R2I-0141/0059/0060/0175/0143；主进程 M-13 |

### 6.2 v0.3.1 M-09 批量采纳索引（T-01…T-32；来源 `SHARED_CONTEXT.md` §12 / `r1-open-items-triage.md` §2）

> 主进程 M-09 整体采纳 T-01…T-32 的“建议裁决”列；下表只标 R0 落点（非 R0 表项归 owner 章/R2，不重复裁决文本）。

| T | R0 处置 | 落点 |
|---|---|---|
| T-01 | 已落：`INTEGRATE` 默认关、DA-11 严格等价、fallback=`DeferredSettlement`、不引入误差界；v0.3.1 补“默认档 P1 仅启用脏块跳过+分频” | `C-02/SYS-0018`、§2.4⑦、`GATE-04` |
| T-02 | **已勘误**：`BlockPresence` 768 B/chunk（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB）；CSR 6 层 `starts` 384 KiB@1024² | `C-04/MEM-05` |
| T-03 | **已登记**：`Ledger`/`corpses`/`meals`/`detritus_pool`→16B `ecology_state`（稀疏、入 `world_hash`）；`Burns` 按 `W-04` 稀疏；owner 12 | `C-03/SAVE-16/18`、§3.4 引言 |
| T-04 | **已加注**：过绘 low/medium ≤2.5×、high（仅桌面独显）≤10×；可见 ≤5,000 保留、20k 仅 B4/B5 压测 | `C-04/RENDER-04`、`C-04/MEM-08` |
| T-05 | 非 R0 表（`GroupAgent`/`expand()` owner=06；02 附录 A 登记；08/12/13 只读） | 02/06/08/12/13 |
| T-06 | 与 `SAVE-07 roster`/`SAVE-08 kin_edges` 一致；`NameRecord` 落段由 12 择一并登记 | `C-03/SAVE-07/08`；12 |
| T-07 | 与 `SYS-0071 TAX`（owner 08，周期 40）/`SYS-0068 ECONOMY`（`Coin` 为 T2 普通商品）一致 | `C-02/SYS-0068/0071` |
| T-08 | 非 R0（16 章 M0–M9/C1–C6/A1–A3/V0–V4 唯一；26 给映射） | 16/26 |
| T-09 | 非 R0 表（A-03 `p=v/40` 仅环境扩散；具名实体位移按 `MOVE` 三档步速） | 04/05/09 |
| T-10 | **已加注**：v1 单一 `wind.dir`（默认 West）；3 风带 P1 重访 | `C-02/SYS-008B` |
| T-11 | **已校正**：`lapse_c_per_m=0.35` 保持 `climate.ron` 可配（`[设计]`）；高程量程以 03 `i16`/`elev_range_dm` 为准 | `C-01/D-03` |
| T-12 | **已登记**：18D `resources`（`OreVein` 侧表，入 `world_hash`）＋`gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）；`pending_hydro` 不入档 | `C-03/SAVE-18` |
| T-13 | 与 `SAVE-12 beliefs` 冷页一致；R0 不改 | `C-03/SAVE-12` |
| T-14 | **已加注**：水力侵蚀首版 `erosion=none`；开启须升 `GEN_VERSION` 重录金值 | `C-02/SYS-0001` |
| T-15–T-21 | 非 R0 表（编辑器/内容/智慧种族/LifeEvent/省份/神力图标/调试面/`LayerId` 不进 `wb_api`）；T-21 与 `C-03` 一致 | 相应 owner 章 |
| T-22 | 索引说明：首版验收只写 DetL1 硬门禁＋DetL2 生成金值双平台；DetL3 热点定点化按 M13 压测后走 R0 变更；联机按 DetL2 内容哈希门控 | `R0-DEC-23`；§2.4⑧、`C-03/NET-01` |
| T-23 | 索引说明：L37 确定性三件套 / L38 显式迁移与内容生成指纹 / L39 事件史持久化与事实叙事分离 / L40 内容加载期校验门禁；R-PL 原四条保留 L41–L44 | 15/27（非 R0） |
| T-24 | 索引说明：I0–I6 ↔ M/C/A/V 以 16 §1.6 为权威；I 轴不合并编号；R2 对齐 `impl_tasks.csv` | 16（非 R0） |
| T-25 | 索引说明：`presim_ticks=800`（20 经济周期）、`spin_up_ticks=6000`（150 周期）入 `gen_params`；独立随机流 | `C-03/SAVE-18 gen_meta`；03/04/08/12/13 |
| T-26–T-32 | 非 R0 表（里程碑/许可/证据等级/X8 层级/R-* 族/软件渲染不纳入发布矩阵）；T-32 与 `RENDER-04` 可见上限一致 | 相应 owner 章 |

---

## 7. 开放问题与照会主进程

| 编号 | 事项 | 当前处置 | owner/验证 |
|---|---|---|---|
| `R0-OPEN-01` | v0.3 已按主进程裁决与独立核验闭合 P0×4＋P1×10（见 §6.1 `R0-DEC-01..21`）；v0.3.1 纳入 M-09 批量裁决勘误（`R0-DEC-22/23`、§6.2）；v0.3.2 纳入 M-13 最小勘误（`R0-DEC-24`）；R2 以本文件为唯一权威审校，`DECISIONS-BASELINE §4` 仅索引 | 已生效；R2 复核各章引用可解析 | 主进程/R2 |
| `R0-OPEN-02` | 2b 元素层 0.50 ms、粗格气候重建 <2 ms、2048² 2b 1.50 ms 均为 `[推算/待实测]`（GAP-P15）；粗格 `CELL=4` 已冻结（16×16 列 Phase 2 重访） | 已冻结为设计目标，CI 待激活；实测后按变更流程调数（不改行号） | 19/04/13；GAP-P15 |
| `R0-OPEN-03` | `EcoDynamic` 第三字节 `aux` 语义尚未分配（默认不分配）；若启用须登记新子编号与 1 B/格内存 | 预留在 C-01/W-01；不启用不入预算 | 04/13；变更流程 |
| `R0-OPEN-04` | 压力档 2048² 未给逐阶段分配，仅总 P95≤12 ms 与 2b 上限（R-WG 2.5 ms/活跃 256k） | 仅冻结总门禁；逐阶段分配待 GAP-P18 整机基准后补 | 13/16；GAP-P18 |
| `R0-OPEN-05` | 渲染数字：render-demo 已出开发机实测（EV-P17–P24，`[原型未迁移]`）；**B10 截图逐像素/B11 像素吸附/集显/端到端呈现/UI 中文/真实阴影仍 `[待实测 GAP-P02]`**；脚本 0.4 ms 为 M-05 的 P3 条件预留（`wb_script` 保留不建） | 已按实测更新 `GATE-12` 措辞；未测项不写成已达标 | 10/25/23/20；GAP-P02 |
| `R0-OPEN-06` | 段号相对草案 12 旧表的迁移细节（旧档 → 新段号）需 12 章给出迁移器与旧档金样 | 本表只冻结新段号；迁移失败必须报 `LoadError`，不得静默读错 | 12/23；GAP-P19 |
| `R0-OPEN-07` | 17 步生成管线与 `WORLDGEN` 子种子槽是否还需扩展、`content_hash` 金值矩阵 | 保留 R-WG 17 步与槽 0–15 冻结，16–31 预留；实测后按 GAP-P16 补 | 03；GAP-P16 |
| `R0-OPEN-08` | `SystemId` 0x8000–0xFFFF 的 Mod 分配表必须随存档段 17 和 `content_hash` 保存；Mod 冲突/重排规则需 23 章细化 | 本表冻结区间与保存位置；具体算法归 23 | 23；变更流程 |
| `R0-OPEN-09` | 13 章 R1 稿仍按 v0.1 写 planning 1.00（0.30+0.70）与时间轮 1024 桶；13 章 `FD-01..FD-63` 缺 `0x008B–0x0094` 共 10 个 SYS；12 章引 `SYS-0001…008A`；24 章行号引用 `CONTRACTS-R0.md:586-598` 失效；09 章需同步路径口径 | **已关闭（2026-12-18 复核，patrol-f r1）**：13 章已 planning 0.80/路径 0.50、`FD-01…FD-73`（74 `SystemId` − 1 非周期 `WORLDGEN` = 73，R2I-0143）、时间轮 4096；12 章已引 `SYS-0001…0094`；09 章已按 `C-04/PATH-01`（384/512/2048/64）；24 章未见 `CONTRACTS-R0.md:586-598` 旧行号引用 | 09/12/13/24；R2（已关闭） |
| `R0-OPEN-10` | 未在本版裁决的 R1 open 项：`JOB_CLAIM` 周期 4 vs 1、`Change`/`CommandKind` 边界、`ProminenceCell` 阈值、`ExternalInput` 双落点/体积口径、`mod_data` 严格边界、迁移框架时点、`--llm-replay strict` CI 预算等（**`corpses/meals/detritus_pool`/`Ledger` 段归属已由 M-09 T-03 闭合；多父继承已由 M-08-3 裁 last-wins；T-07/T-18 等见 §6.2**） | 列入 `r0-v031-changes.md` §3“待 R2 裁决”；R2/主进程处理 | 主进程/R2 |
| `R0-OPEN-11` | **mini-sim-demo 合同冲突（未登记原型）**：全图 FNV 哈希 17.44 ms（>> `STG-8` 0.15 ms）、512² 活跃块 44%、CHUNK 32×32 vs 64×64、任务书阶段序、2b/PUB 归属、EcoDynamic 全零哈希不等价、计数预算缺轮转/欠载、`resource` 只写不读、季节占位 | v0.3 已裁可裁部分：① 禁止全图逐字节 FNV 作 `HASH` 实现（用 blake3 增量/分块；超预算走分帧/backlog，不改哈希覆盖）；② 活跃块占比为常规负载假设/触发阈值，非正确性门禁（超出走 DEG-01）；③ `CHUNK=32×32`、`ECO_BLOCK=64×64` 分层不混用；④ 阶段序以 `C-02/STAGE-01..08` 为准；⑤ 2b 归阶段 2、PUB 为 I/O 子步；⑥ 全零≡未分配由 `INV-09` 规范；⑦ 固定工作量预算须带轮转/欠载计数（`deficit`/`backlog` 入 bench JSON）；⑧ `resource` 读路径归 07/08/20；季节以 `STATE-03`/`SYS-0017` 为准。**mini-sim-demo 未登记 EV-P（预留 EV-P36+），登记前不得引用其数字** | 13/02/04；EV-P36+；GAP-P18 |
| `R0-OPEN-12` | 10/15 章渲染 LOD 措辞、截图基线 3.5/14/48、2000 实例阈值需 R2 按 `RENDER-05/06` 与 M-03 回改（**过绘分档已由 M-09 T-04 裁入 `RENDER-04`**；可见 ≤5,000、20k 仅 B4/B5 压测） | `RENDER-04/05/06` 已更新；章节回改归 R2 | 10/15/19/25；R2 |
| `R0-OPEN-13` | 跨文件旧文：`SHARED_CONTEXT.md` §5/§8 摘要、`PERF_BUDGET.md` 头部“13 章唯一来源”、BL-C-16 旧措辞等（**24 章/theme-12/theme-13/23 章任务卡已由 `fix-r0v03-residuals-log` 回改；`CONFLICT_ADJUDICATION` §F/A-01/02/D-01/02/04/07/08/09 已加同步注**） | 剩余跨文件项归主进程/R2；以 R0 v0.3.1 为准 | 主进程/02/12/13/23；R2 |
| `R0-OPEN-14` | I-01 verdict 文件未更新（重访条件 owner/里程碑/阈值上调说明/script-bench 状态）；`PERF_BUDGET.md` GAP-P21（Move 0.40 vs 0.47）已由 R0 v0.3 关闭、待 PB 标关闭 | R0 侧已闭合；文件更新归主进程/PB owner | I-01/PB；主进程 |
| `R0-OPEN-15` | **4096² 大档评估（M-10-2）**：16 B 热层≈256 MiB＋暖层；生成/CA/渲染预算需实测；列入 R0 待评估/后续大档，未实测前不得承诺；现行冻结档仍 512²/1024²/2048²/压力档 | 仅登记待评估；实测后走 R0 变更 | 13/03/10；M-10-2 |
| `R0-OPEN-16` | **多尺度世界/连续缩放方向性提案（M-11）**：像素→块→区域→大陆→宏观层级、无损丝滑放大、流式加载与不可见点宏观积分；性质为思想/方向性提案，不推翻现行 R0 冻结档；待 R3 扩展调研结论后裁决 | 不进入本版契约；以 R0 冻结档为准 | 10/11/13/25/03/04；R3 |

---

## 8. v0.4 候选增量（主进程已裁 D45·待 v0.4 发布；现行权威仍为 v0.3.2，未生效）

> 来源：IDEAS LAB 裁决 `synthesis/ideas/I-07-world-seed-dsl/verdict.md`（2026-12-17，P1 需 R0 v0.4 小幅增量）与 `synthesis/ideas/I-08-evolution-lab/verdict.md`（2026-12-17，P1 需 R0 v0.4 小幅增量）；由 `apply-ideas-verdicts-i07-i08` 回填（2026-12-17）。**性质**：待办/候选清单，**不改变本文件版本号、不修改 §1–§7 任何已冻结行/编号/数值**；未获主进程批准并走 §5.3 变更流程前，各章只能按「R0 v0.4 候选（未冻结）」引用，不得写入权威字段/段号/类型表。批准时升 v0.4、逐项分配行号、同步 `CONTRACTS-R0-SUMMARY.md` 与 §6 变更记录。I-07/I-08 的 P0 项（SeedShare v2 参数卡、只读演化观察台）**零 R0 改动**，不依赖本节。

> **D45 回写注（2026-12-18，fix-patrol-f-r2）**：主进程已裁 `master-rulings-r0-v04.md`（C-01…C-24/Q-01…Q-20 全部采纳）；v0.4 由 `doc-r0-v04-publish` 在 V0 切片稳定后一次性发布。**编号双轨**：本节 §8–§8.5 仍用族编号（`V04-01…10`、`V04-CE-01…08`、`V04-R1…R9`、`V04-11…16`、`V04-ONB-01`、`V04-CRATE-01` 共 35 个），草案/裁决用统一号 `V04-01…65`（`V04-CRATE-01` 未入 65 条 → 发布合并计数 66；映射见草案 §2.7）。

| 候选编号 | 候选增量 | 来源 | 建议落点（未冻结） | 门控 / 备注 |
|---|---|---|---|---|
| `V04-01` | `gen_meta` 可选字段 `rule_pack_id` / `genesis_spec_hash` / `seed_schema`（入 `data_hash`；缺省 0/空，旧档兼容） | I-07 P1（WorldSeedDoc / RulePack / Genesis） | `C-03/SAVE-18` 18D `gen_meta`（v0.3.1 T-12 子区） | 候选·未冻结；RulePack 开关进 `data_hash`、效果进 `world_hash`、运行中不可切换 |
| `V04-02` | 槽 16 `GEN_HISTORY`（与 `StageSeeds[16]` 对齐） | I-07 P1（Genesis） | `C-02/STAGE` / §2.4 子种子槽 | **已在 v0.3.2 登记（R0-DEC-24 / R2I-0175，`StageSeeds[16]=GEN_HISTORY`）**；v0.4 仅确认语义并补 `genesis_spec_hash` 关联，不重复登记 |
| `V04-03` | `TYPE-38`：`WorldSeedDoc` 类型登记（`.wbseed`；纯类型归属待定：`wb_api` 或 `wb_data`）；D45 C-01/Q-01 已裁 `TYPE-36=ArtDef/SpeciesArt`、`TYPE-37=OverlayOp+PatchOp`、`WorldSeedDoc=TYPE-38` | I-07 P1 | `C-03/TYPE-*` 追加（现行至 `TYPE-35`） | 候选·随 I-07 P1 延后；编号已改 `TYPE-38`（原拟 `TYPE-36` 让位给 `ArtDef`）；不改既有 TYPE 编号、不新增 crate |
| `V04-04` | 段 1 `header_toc` 可选 meta 增 `passport`（世界护照/名片：世界名/seed/`gen_version`/`data_hash`/`gen_content_hash`/`rule_pack_id`/创建纪元/父世界，只读派生，不新增权威状态） | I-07 P1（世界护照；与 I-06 P1 `parent_*` 谱系协同） | `C-03/SAVE-01` 可选 meta JSON | 候选·未冻结；派生自段 1/2/3/4/5/18D，不入 `world_hash`，不占段号 |
| `V04-05` | 术语 `gen_content_hash`：03 章 `WorldHeader.content_hash`（生成输出指纹）改名或加注，与段 4 `content_hash`（内容最终态哈希）消歧（Q-07-01） | I-07（Q-07-01） | §0 / `C-03/SAVE-04` / 03 §1.2/§4.14 | 候选·待 R2/主进程裁；现行保留字段名并在 03 §1.2 加注；`Hasher256` 草案期不做硬拒绝（Q-07-02：blake3 接入后另行裁决） |
| `V04-06` | `wb_headless seed` 职责注记：输出/解析 SeedShare v2 参数卡 JSON 与 `WorldSeedDoc`；解析耗时纳入 perf-regress 观测 | I-07 P0/P1 | §5.2 引用映射（注记类，不改四表） | 候选·注记类；P0 即可落地，不依赖 v0.4 |
| `V04-07` | `gen_meta` 可选字段 `lab_profile_id`（实验档标识，闭集 `LabProfile` 参数：隔离岛/气候带/资源丰度/捕食压力档等） | I-08 P1（条件实验档） | `C-03/SAVE-18` 18D `gen_meta` + `wb_data` 内容表（闭集，非脚本） | 候选·未冻结；EVO 默认关不动；不得破坏主线确定性 |
| `V04-08` | 实验档独立命名空间/存档槽约定（独立 `seq`/`epoch`；不复用主线 `world_hash`；候选方案：`saves/labs/<profile_id>/<lab_run_id>.wbsv` 或复用 I-06 P1 `saves/branches/` 命名空间，二选一待批） | I-08 P1（复用 I-06 P1 分支能力） | 12 章 §10.5 提案 + `C-03/SAVE-*`（不占 0–22 段号） | 候选·未冻结；不合并跨命名空间锁步；与 `BranchId`/`BranchMeta` 提案协同登记 |
| `V04-09` | `lab_run` 存档类型待定：是否需独立 `lab_run` 存档类型/段（承载实验档参数、对照结果引用、种子与导出），或仅 `gen_meta` 标注 + 普通存档 | I-08 P1（Q-08-02） | `C-03/SAVE-*`（待定，二选一） | 待定·未冻结；随 v0.4 由主进程裁定 |
| `V04-10` | 内容版本化字段（`lab_profile_version`/`content_schema_version`，随 `WorldSeedDoc`/`LabProfile` 与内容包校验） | I-08 P1；I-07 P1 | `wb_data` schema（注记类，非四表） | 候选·注记类；与 I-03 `schema_version` 对齐 |

**v0.4 候选增量计数**：10 条（`V04-01…V04-10`），其中新增候选 8 条（`V04-01/03/04/05/07/08/09/10`）、确认类 1 条（`V04-02` 已在 v0.3.2 登记）、注记类 1 条（`V04-06`）。**本节不修改 v0.3.2 任何已冻结行号/数值**；I-07/I-08 的 P0 项零 R0 改动，不需要 v0.4。

### 8.1 ext-research-civ-evolution-sim 回填候选（CE-01…CE-36；主进程已裁·待 v0.4 发布（D45 采纳全部建议）；不改 v0.3.2）

> 来源：`synthesis/blueprint/ext-research-civ-evolution-sim.md` §6.2（CE-01…CE-36）、§7.6（最小改动清单，2026-12-18）；由 `backfill-ext-civ-evolution` 回填。以下 8 条为**候选增量**，**待主进程裁决**，不改本节 `V04-01…V04-10` 编号与计数、不改 v0.3.2 版本号与四表；裁决通过后随 v0.4 正式发布。

| 候选编号 | 关联 CE | 候选增量（待主进程裁决） | 建议落点（未冻结） | 门控 / 备注 |
|---|---|---|---|---|
| `V04-CE-01` | CE-26 | 守恒账本不变量门禁：人口/粮食/商品/国库/领土/贸易配对按 40/400 tick 开闭快照整数对账，所有 delta 带原因码；作为 L1 确定性门禁之外的**守恒门禁候选**（不改 `GATE-01…15` 既有编号，新增门禁编号待主进程分配） | 14 §5.7 / 26 §2.2 / 08 §0.1 I2/I14 / 12 | 候选·未冻结；测试族 `CONSERVATION_*` 名待 26 登记 |
| `V04-CE-02` | CE-27 | 进程隔离确定性评测 + 中途存档→读档续跑等价（`split_turn`）+ 每 50/400 tick 摘要比对：补入确定性测试族（与 `GATE-03`、`StateHash@50`/`world_hash@400` 对齐，不替代既有 D1–D11） | 14 §5.2/§5.7、16 V 组、26 | 候选·未冻结 |
| `V04-CE-03` | CE-01 | 周期折叠计数等价：`beats(tick,period,phase)` 语义（区间折叠计数 == 逐 tick 触发总和，不漏不重）用于 catch-up / 40 tick 折叠夹具；并登记“大步幅 ≠ 精确逐步”已知偏差（不得把 LOD 快进当精确回放） | 08 §13.3、13 §4.3/§5.2、14 §5.7、26 | 候选·未冻结；不改 `FREQ_TABLE`/`SystemId` |
| `V04-CE-04` | CE-08 | 展示型编年史缓冲边界：展示/UI 缓冲（如每族 40 条/64 族）纯派生、不入档、不入 `world_hash`、读档可由权威账本重建（对 `C-03/SAVE-14/21` 与 `world_hash` 清单的边界注记） | 08 §9.3、22 §3、`C-03/SAVE-14/21` 注 | 候选·注记类；不新增段 |
| `V04-CE-05` | CE-16 | 科技表/内容表“声明顺序 = RNG 抽取顺序”：重排即 value-breaking，需重录金样（与 `C-02/HASH-01`、12 §2 一致） | 08 §3、12 §2 | 候选·注记类 |
| `V04-CE-06` | CE-02/03 | 政体/法律开关若首版纳入：`GovernmentKind`（`era_unlock/leader_count/default_tax_rate`）+ `LawKind` 政策位图存政权层（不新增热层每格字段）；政体转换保留法律/国库/税制（制度继承不变量）；需在 16A 字段表确认（Q-CE-01） | `C-03/SAVE-16` 16A、08 §5.3 | 候选·未冻结；建议不阻塞 T3（待主进程裁决） |
| `V04-CE-07` | CE-15/CE-07 | 轻量数据对象候选：统治者特质派生（由个体 traits）/ `Claim` 声索 / `RoyalMarriage`；`TreatyKind` 五类 + `expires_tick` 与态度加成（与 08 §6 现有 `until` 语义对齐） | 段 16A（`Realm`/`Treaty` 字段表）、08 §5.3/§5.6/§6 | 候选·未冻结；类型/字段编号待主进程分配 |
| `V04-CE-08` | CE-34 | 精度档位 `PRECISION_PROFILE`：仅允许降展示/局部事件生成密度，**不得降事实账本**（22 事实层永不丢）；作为无头验收“口径档”可选 | 13 §4、16 验收档、22 | 候选·未冻结；P2 |

**CE 候选计数**：8 条（`V04-CE-01…V04-CE-08`），均标注“待主进程裁决”；与 §8 `V04-01…V04-10` 独立编号、不改变其计数。来源均为扩展调研（6 仓只读、未运行）；Clashvergence 无 LICENSE 仅读思路、不复制代码/常量/文本。


### 8.2 R2 C 组性能/确定性/内存裁决增量（R-1…R-9；主进程已裁决通过·待 v0.4 发布；`fix-r2-c` 回填）

> 来源：`synthesis/qa/master-rulings-r2-perf.md`（2026-12-18，主进程已裁决 R-1…R-9；对应 `synthesis/qa/r2-group-c-perf.md` §5 / C-01…C-24）。**性质**：R0 v0.4 候选增量，**不修改 §1–§7 已冻结行号/编号**、不改变本文件版本号（仍 v0.3.2）；获准并走 §5.3 后随 v0.4 正式发布。原型数字（开发机、32 并发负载）只作量级对照，不得写成验收达标。

| 候选编号 | 裁决增量（R0 v0.4 候选） | 来源 | 落点（未冻结） | 门控 / 备注 |
|---|---|---|---|---|
| `V04-R1` | `ENV-02`：1024² 活跃元素上限 64k→**8k–12k/tick**，超出走 `elem_backlog` 确定性轮转（0.5–1.0 ms 量级；轮转顺序确定、可回放、有测试）；粗格 16k→**~6k**，或 `ENV-04` 放宽到 **0.25–0.30 ms**（二选一由 19/21 owner 取舍，取 ~6k 时给 backlog 轮转语义）；`STG-2B` 峰值保持 0.25/0.50 ms 不上调；`DEG-02` 同步 | R-1；EV-P41–P42 | `C-04/ENV-02`、`C-04/ENV-04`、`C-04/DEG-02`；13/19/21 | 采纳 A；差额以 `elem_backlog` 轮转 + gap 记账；与 `i6-eco-fix` 对齐 |
| `V04-R2` | `BUD-GEN`：1024² **1T ≤550 ms / 8T ≤250 ms**；512² ≤130/≤65 ms、2048² ≤2300/≤1000 ms（按实测 2.15–2.42× 同调，表见 03 §3.1）；`rehydro` 全图 ≤60→**≤250 ms**；8T 串行段优化（flood 桶队列、并行 erosion、sites 可选、write/hash 并行）列后续任务，完成前以 gap 记账 | R-2；EV-P61–P64（实测 526.6/234.3 ms，1.76×/2.34×） | `C-04/BUD-GEN`；03 §3.1、R-WG、PERF_BUDGET、evidence-ledger | 预算上调 + 优化；旧 ≤300/≤100 不达标；G1–G12 见 03 §3.1.1 |
| `V04-R3` | 生态独立子预算（不塞 `STG-7` 0.30）：1024²/32 种 **ECOLOGY ≤0.35、VEG(+GRAZE) ≤0.25、CLIMATE/NPP ≤0.30 ms，合计 0.9–1.0 ms**；月度慢层（气候+NPP+PFT+汇总）按 tick 切片（40 tick 分 8 片，~0.6 ms/片）或后台 Job 提交，不得留 18–19 ms 尖峰；NPP **2.5–3 ms/季**；保留 LOD 降频 `ECOLOGY` 4→10/20 tick 作为超限降级（确定性、可回放） | R-3；EV-P82–P84（1024² 外推 1.8–2.5 ms/tick 超 STG-7 6–8×） | `C-04/STG-7` 生态子项注 + `C-04/BUD-*` 生态行；13 §2.6 / 04 §12.4 | 与 `i6-eco-fix` 对齐；`INTEGRATE` 默认关不动 |
| `V04-R4` | 4u 子项配额：**效用 ≤0.06 + 规则 ≤0.08 + JobClaim ≤0.16 ms**（合计 ≤0.30 ms 对齐 4u 原预算），或按 `DEG-05` 对 JobClaim 门控（仅开放工单提交 + 聚落 16 tick 周期）；`rules_evaluated_per_tick` 守卫按规则表规模：**4096 条规则 ≤~1600 查询/tick** | R-4；EV-P50–P55（规则 4096 条 367 µs 超 1.22×；JobClaim 156.9 µs） | `C-04/STG-4U`、`C-04/DEG-05`；13 §2.2/§2.7、05/06/07 | 05/06/07 已落地实测段；未测整机不写达标 |
| `V04-R5` | `ASTAR_SHORT_BUDGET` 384→**512**（512–768 取 512，以实测复核）；正式登记 **`PATH_EXPANSIONS_PER_TICK=2048`**、**`PATH_SLICES_PER_TICK=32`**；`FLOW_NODES_PER_TICK=4096` 保持 = 默认 **1 片/tick**；长距分流（>48 格）与 Portal 粗图保留；固定工作量 4096 扩展/tick 实测 1.522/1.900 ms 为超预算 gap，下一步以 2048/tick 实测为准 | R-5；EV-P36–P40 | `C-04/PATH-01`、`C-04/STG-4P`、`C-04/GATE-08`；09/13 | 13 §2.5/§6.3 已同步“1 片/tick”；长距兜底不改 |
| `V04-R6` | 确认 `evidence-ledger.md` v1.3 + `PERF_BUDGET.md` v1.2 为 R2 现行引用源；**EV-P36–P87 映射**（path P36–40 / weather-elem P41–45 / save P46–49 / ai P50–55 / economy P56–60 / worldgen P61–64 / lod P65–67 / net P68–70 / artqa P71–73 / render-ext P74–78 / mini-sim P79–81 / ecosystem P82–84 / multiscale P85–87）；**`EV-P88+` 预留给 `wb_headless bench`/空闲机复测（GAP-P01/P18）**；13 §3.3 全原型索引表；27/17/00 索引补齐 | R-6 | §7.2（证据源指针）；`EV-P88+` 号段说明 | 各章 `[EV-P 待分配]` 占位已按映射替换；multiscale-pyramid 报告已落盘 `prototype-results-multiscale.md` |
| `V04-R7` | ① `C-04/GATE-03` 改为“每 50 tick **`StateHash`**；每 400 tick 或命令驱动 **`world_hash`**”（M-14 `HashCadence`，与 12/13 一致，禁止 50 tick 全图）；② **B 编号冻结**：B1–B12 按 X-RA §9.4（B10 截图逐像素/跨 GPU 容差、B11 像素吸附、B12 纹理 ≤128 MiB、B9 UI 文本），render-ext 新 pass：**B13 光照、B14 天气/粒子/水面 FX、B15 全场景合成（含多后端 B8 场景）**，render-ext 位图字体 UI（原称 B9）因 B9 已占 → **B16**；③ 02/12/13 统一 `DetL1/DetL2/DetL3`（旧称 L1/L2/L3 仅别名）；④ T-03/T-12 已进 12；⑤ **`stream_ctr(seed, sys, entity, tick, salt, ctr: u16)`** 登记（ctr 为循环下标、不入档；`C-02/HASH-01` 增补）；⑥ 96 B/chunk→**768 B/chunk**（R0 T-02；768 KiB@1024²；CSR starts 384 KiB）；⑦ 13 §2.5 流场 4 片/tick→**1 片/tick**；⑧ 13 §7 过绘分档：low/medium ≤2.5×、high（仅桌面独显）≤10×、20k 仅压测、起步可见实体 ≤5,000；⑨ 18B/18D 子区划分以 12 权威为准 | R-7 | `C-04/GATE-03`、`C-04/GATE-12`、`C-04/RENDER-04`、`C-02/HASH-01`、`C-04/MEM-05`、`C-04/PATH-01`；02/12/13/10/14/26/25/PB/ledger | 不覆盖 B1–B12 原定义；B 映射表见 13 §7 / 10 §9.4；GATE-03/12 修改行号不变 |
| `V04-R8` | 接受 14 容差三档 + **`(GPU, 后端, 驱动)` 三维基线目录**；`RENDER-04` 过绘分档写入 13 §7；**集显 ≥30 FPS 在 Intel/AMD 集显机实测（GAP-P02）前保持 `[未能验证]`**；10/11 采纳 EV-P74–P78；跨后端 FX 1.21% > 0.5% 按分阶段容差记录 | R-8；EV-P74–P78 | `C-04/RENDER-04`、`C-04/RENDER-05`（过绘条目）；13/14/10/11/25 | 不写集显达标；WARP 单列 |
| `V04-R9` | 12/13 明确“8 MiB 上限以 **RLE+zstd（或 lz4）** 为前提”并排期实测（GAP-P13；RLE-only 实测 1024²/20k 全档 13.13 MiB=1.64×，EV-P48）；23 快照 lane 改按**字节预算/帧**（`net.snapshot_bytes_per_tick`）或独立流控，`net.snapshot_chunks_per_tick=2`（960 KiB/s）与 8 MiB 上限不相容须修正；复用 `wb_save` 字节省编码（RLE+zstd/lz4）；**NET-01 重连总时长：一阶段 20–30 s、优化目标 <10 s，实测前不写达标** | R-9；EV-P47–P49、EV-P68–P70 | `C-04/MEM-06`/`C-04/GATE-11`、`C-03/NET-01`、`C-03/SAVE-18`；12/13/23 | 快速重连 <10 s 为优化目标；net-loopback 快照 8.3–13.7 s 冲突已披露 |

**R 候选计数**：9 条（`V04-R1…V04-R9`），均“主进程已裁决通过 · 待 v0.4 发布”；与 §8 `V04-01…V04-10`、§8.1 `V04-CE-01…V04-CE-08` 独立编号、不改变其计数；**不修改 v0.3.2 四表已冻结行号/数值**。

### 8.3 I-09 竞技场裁决回填候选（V04-11…V04-16；**V2 候选·门控未过不启动**；`apply-ideas-verdicts-i09` 回填）

> 来源：`synthesis/ideas/I-09-arena-programming/verdict.md`（2026-12-17，主进程裁决：可编程竞技场**不进 V1 主线**；采纳 P0 离线 spike（A-lite+B，共享 Arena IR）；P1 五道门控通过后才进入 V2 候选实现（独立 `wb_arena` crate、8 条硬约束、确定性计数裁决、3 个新哈希角色）；C（wasm 脚本）延后；D 仅离线解说 P2；在线/赛季/云排行驳回）；由 `apply-ideas-verdicts-i09` 回填（2026-12-17）。**性质**：R0 v0.4 候选增量，**不修改 §1–§7 已冻结行号/编号/数值、不改变版本号（仍 v0.3.2 权威）**；全部条目标注 **V2 候选·门控未过不启动**；未获主进程批准并走 §5.3 前不得写入权威字段/段号/类型表；与 §8 `V04-01…V04-10`、§8.1 CE、§8.2 R 独立编号、不改变其计数。五道门控（任一不满足即不启动实现）：① V0/V1 可玩闭环已达成且稳定；② R0 v0.4 已发布且明确竞技场类型/命名空间/哈希角色；③ 闭集规则语言与内容沙箱通过审校（不复活 `wb_script`；若需 wasm 则另行裁决）；④ 性能配额/确定性回放/共享包内容哈希（3 个新哈希角色）通过测试；⑤ 主进程批准新裁决 + 架构巡检无 P0。

| 候选编号 | 裁决增量（R0 v0.4 候选） | 来源 | 落点（未冻结） | 门控 / 备注 |
|---|---|---|---|---|
| `V04-11` | 独立 crate `wb_arena`（可选扩展 crate，保留/可选，**非 `wb_script`**）：依赖方向仅 `wb_core` + `wb_api` + `wb_data`（纯数据定义）+ optional `wasmi`（feature 默认关）；`wb_sim`/`wb_world` 不依赖；`wb_app`/`wb_headless` 以 feature `arena` 注入（默认关）；门禁：`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL，`wb_arena` 出现 `wb_sim`/`wb_render`/`wb_save`/`wb_net` 即 FAIL；`#![forbid(unsafe_code)]` | I-09 verdict（独立 crate `wb_arena`） | `C-03/CRATE-06` 旁新增可选扩展 crate 条目；`C-03/CRATE-15` 依赖门禁；02 §2.1/§9.3 | **V2 候选·门控未过不启动**；不建 `wb_script`、不启用 `SCRIPT`（`0x0004` 保持保留未启用）；`wb_sim`/`wb_world` 主路径零污染 |
| `V04-12` | 竞技场类型/命名空间：领域类型 `ArenaPack`/`ArenaScenario`/`RulesetDef`/`LevelDef` 与 `Arena IR`（`Program`/`Rule`/`Cond`/`Selector`/`ArenaOp`）留 `wb_arena::ir`/`wb_arena::types`（若需进 `wb_api` 如 `ArenaObservation`/`ArenaReplayHeader`，按“只做加法”登记 `TYPE-xx`）；独立容器 `.wbarena`/`replay.json`/`trace.jsonl` 与独立存档命名空间，**不占主线 0–22 段号、不入主线 `world_hash`、不写主线存档**；竞技场动作枚举在 `wb_arena` 内定义并映射 `IntentKind` 9 白名单子集（不改 `wb_api` 白名单；如需扩展 `IntentKind`/`Issuer` 须新裁决） | I-09 verdict（竞技场类型/命名空间） | `C-03/TYPE-*` 追加（现行至 `TYPE-35`）；`C-03/SAVE-*`（不占段号）；23 §4.7 | **V2 候选·门控未过不启动**；独立命名空间/容器 |
| `V04-13` | 新增 3 个哈希角色：**竞技场规则包**（`arena_ruleset`）、**竞技场脚本包**（`arena_pack`，数据 IR 包，非 wasm）、**竞技场回放**（`arena_replay`）——扩展 `content_hash` 角色表，复用 `wb_core::blake3`（M-14 单源）；回放 = `seed + ruleset + packs(content_hash) + 输入/动作日志 + 预算策略`（`ReplayHeader` 记录）；**不新增主线哈希源**，不进主线 `data_hash`/`world_hash` | I-09 verdict（3 个新哈希角色） | `C-03/HASH-*` / `content_hash` 角色表；12 章 | **V2 候选·门控未过不启动**；仅 V2 候选层登记；共享包走闭集校验 + `content_hash` + 沙箱 |
| `V04-14` | 竞技场确定性语义：固定 tick、纯函数 + **计数式裁决**（非浮点博弈）；派生 RNG `derive_seed(arena_seed, ARENA, …)` 复用 `wb_core` rng/`derive_seed` 语义，不引入新随机源；双实例逐 tick 哈希一致、金样回放字节一致 | I-09 verdict（确定性计数裁决） | `C-02/HASH-01` 注；12 章 | **V2 候选·门控未过不启动**；P1 门控要求 |
| `V04-15` | 独立预算键 `BUD-ARENA`（提议，只在 `wb_arena` 内生效，不进 13/23 主线预算表；`BUD-SCRIPT` 保持 0，`0.4 ms` 仅 P3 条件预留、不作竞技场预算）；候选门禁 `GATE-ARENA`（主线 crate 不依赖 `wb_arena`；主线每 tick 调用计数 == 0；不触碰主线存档文件） | I-09 verdict（8 条硬约束/性能配额） | `C-04/BUD-*`/`C-04/GATE-*` 追加（不改既有编号）；13/14/26 | **V2 候选·门控未过不启动**；不改 `BUD-SCRIPT=0`、不改 `GATE-13` |
| `V04-16` | 竞技场内容包默认禁用/共享包治理：社区规则包/脚本包走闭集校验 + `content_hash` + 沙箱，新下载默认禁用、试跑后允许；P2 本地 ELO/关卡（8–10 关）/观战与离线解说（D-lite）为本地派生文件（不入档、不入 `world_hash`）；在线赛季/云排行/在线代理玩家**驳回** | I-09 verdict（社区数据包/P2 本地/驳回项） | `wb_data` schema（注记类，非四表）；23 §4.7；`GAME_DEV_REQUIREMENTS.md` F-192…F-196 | **V2 候选·门控未过不启动**（注记类；P2） |

**V04-ARENA 候选计数**：6 条（`V04-11…V04-16`），均“**V2 候选·门控未过不启动**”；与 §8 `V04-01…V04-10`、§8.1 `V04-CE-01…V04-CE-08`、§8.2 `V04-R1…V04-R9` 独立编号、不改变其计数；**不修改 v0.3.2 版本号与四表已冻结行号/数值**。

### 8.4 ONB/FHE 首小时验收条目（验收条目类候选；`apply-fhe-backfill` 回填，不改契约类型，不改变版本号）

> 来源：`synthesis/blueprint/FHE_ONBOARDING_SPEC.md` v1.0（§0.0 主进程口径 4 项已裁，MVP 优先；§4 验收）与 `CONTENT_ONBOARDING_TUTORIAL.md` v1.0（§9）。**性质**：验收条目登记候选，**只登记已有验收族落点与 V0 子集，不新增字段/类型/存档段/预算行/SystemId，不修改 §1–§7 已冻结内容与 v0.3.2 版本号**；待主进程批准后随 v0.4 索引入册。

| 候选编号 | 验收条目增量（R0 v0.4 候选） | 来源 | 落点（未冻结） | 门控 / 备注 |
|---|---|---|---|---|
| `V04-ONB-01` | 登记首小时验收族 `FHE-T01…FHE-T20`（`FHE_ONBOARDING_SPEC.md` §4 定义）与 `ONB-T01…ONB-T22`（`CONTENT_ONBOARDING_TUTORIAL.md` §9 定义）为 14 §1.3 / 26 §2.2 并行登记族，不重号、不互相替代；V0/M9 验收子集以 `V0_PLAYABLE_SLICE.md` §6.2 #8 为第一权威 = `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`（`FHE-T04`=`ONB-T01`、`FHE-T05`=`ONB-T22`、`FHE-T16`=`ONB-T18`）；`FHE-T06/T13/T14/T17/T18/T19/T20` 与完整 12 步 `ONB-01…12`、50 条帮助、无障碍全套标 `[V1]`；全部 `[未运行]` | `FHE_ONBOARDING_SPEC.md` §0.0/§4/§6；`apply-fhe-backfill` | 14 §1.3、26 §1.4/§2.1/§2.2/§3.4/§9、16 M9/V0b、01 §8.2/§11.3、27 §1.3.10 | 候选·注记类（验收条目）；不改 `GATE-01…15` 编号；V0 口径另见主进程 4 项裁决（toast 同屏 3 条、首条编年史 600 tick 游戏时间、「3 次点击」单一口径 A、V0 最少提示与键位） |

**V04-ONB 候选计数**：1 条（`V04-ONB-01`，验收条目类候选）；与 §8 `V04-01…V04-10`、§8.1 `V04-CE-01…V04-CE-08`、§8.2 `V04-R1…V04-R9`、§8.3 `V04-11…V04-16` 独立编号、不改变其计数；**不修改 v0.3.2 版本号与四表已冻结行号/数值**。
### 8.5 D44 主进程裁决：`wb_app` 依赖白名单 / 分层方向（V04-CRATE-01；v0.4 候选）

> 来源：主进程裁决（2026-12-18，D44）+ `i5-first-screen` 真实会话/生成/存档接线需求 + `arch-layering-u38` 分层审计与 V0 文档分层方向。**性质**：v0.4 候选增量，待 v0.4 发布转正；现行权威仍 v0.3.2（§1–§7 冻结口径不变）。

| 候选编号 | 裁决增量（R0 v0.4 候选） | 来源 | 落点（未冻结） | 门控 / 备注 |
|---|---|---|---|---|
| `V04-CRATE-01` | **批准 `wb_app`（L4 表现层）依赖下层 crates**：`wb_world`、`wb_sim`、`wb_save`、`wb_data`、`wb_path`、`wb_api`、`wb_core`、`wb_render`、`wb_headless`（L0–L3）——用于 `i5-first-screen` 的真实会话/生成/存档接线。**规则**：L4 可依赖下层；**下层不得反向依赖 L4**；`wb_headless→wb_app` 仍禁止；`wb_render`/`wb_audio`（`wb_render::audio`）等表现层内部依赖规则保持（`wb_render` 仍不依赖 `wb_sim`/`wb_world`/`wb_save`）。**CRATE-13 依赖列更新为**：`wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_render`、`wb_world`、`wb_data`、`wb_path`、`wb_headless`；按 feature：`wb_mod`、`wb_net`、`wb_narrative`（**不含 `wb_script`**）。**允许边**：`wb_app→wb_world`（以及上列 L0–L3 依赖）合法；**旧 R0 CRATE-13/CI 白名单的禁止边**（含 `wb_app→wb_world` 类禁止）应更新；`C-03/CRATE-15`/依赖门禁按此白名单同步。 | `i5-first-screen` + `arch-layering-u38` + 主进程裁决（D44） | §2.3 `C-03/CRATE-13` 依赖列（v0.4 生效）；`C-03/CRATE-15`/CI 白名单（v0.4 生效）；`GAME_DEV_REQUIREMENTS.md` NFR-05/06 注 | 候选·已裁决待 v0.4 发布；发布前以本条为方向、CI 门禁按 D44 调整并在合入后复跑；不改 `wb_sim`/`wb_world`/`wb_save` 等下层依赖列（编号注：`V04-CRATE-01` 未纳入草案统一 65 条，v0.4 发布合并计数 66） |

**V04-CRATE 候选计数**：1 条（`V04-CRATE-01`）；与 §8 `V04-01…V04-10`、§8.1 `V04-CE-01…V04-CE-08`、§8.2 `V04-R1…V04-R9`、§8.3 `V04-11…V04-16`、§8.4 `V04-ONB-01` 独立编号、不改变其计数；**不修改 v0.3.2 版本号与四表冻结口径**。

### 8.6 D45 裁决回写注记（v0.4 候选·发布前；fix-patrol-f-r2 2026-12-18）

> 仅注记/核对，不改变 v0.3.2 版本号与四表冻结口径；待 `doc-r0-v04-publish` 发布时正式回写。

| 项 | 裁决/候选 | game main `9a12f0e` 核对（2026-12-18 深夜） | 状态 |
|---|---|---|---|
| `C-15/Q-13`（草案 `V04-55`） | **D45 已裁**：`C-04/MEM-05` 块元数据改 **168 B/块**（v0.4 生效；注「旧 156 B 为名义值」，旧实测 152 B 同为名义值），02/03/13/PB 同步；不压紧 | `wb_world/src/chunk.rs` 旧快照：`CHUNK_META_BUDGET_BYTES=156`；`ChunkMeta` 编译期断言 `size_of::<ChunkMeta>()==152`；`Chunk`=16 KiB+152 B=16,536 B（全仓无 168 B 结构，属旧名义快照；v0.4 发布后由实现侧对齐 168 B/块） | **已裁（D45 C-15/Q-13）·文档已同步（docs-chunk168-sync）**：168 B/块为权威口径（v0.4 生效），旧 156/152 B 仅名义值；R0 v0.3.2 表头/行加注「156 名义 → 168（v0.4 生效）」，不改版本号 |
| `C-03/Q-03` | 规范 `wb_core::hash::HashCadence`；`wb_api` 重导出；删除 `wb_net` 本地副本 | `wb_api` 已 `pub use wb_core::hash::HashCadence`；`wb_net/src/hash.rs` 仍有同名 `pub struct HashCadence`（未删）；`fix/patrol-c-r2` `9c0a2bb` 改名 `NetHashCadence` 未合 | 修复中（H-55/F2-P0-03）：另一子进程正修 `wb_net` 代码（改名 `NetHashCadence` 并合入）；文档已注「修复中」 |
| `C-01/Q-01`（TYPE-36/37/38） | `TYPE-36 = ArtDef/SpeciesArt`（关闭 20/22/25 共 9 处 `TYPE-59` 伪引用）、`TYPE-37 = OverlayOp+PatchOp`、`WorldSeedDoc = TYPE-38`（随 I-07 P1 延后） | R0 v0.3.2 TYPE 表仍止于 `TYPE-35`（冻结表不改；v0.4 发布时按 `V04-52/53` 追加登记）；`V04-03` 已改号 `TYPE-38`；02 登记簿行 59/57 与 25 §2.3 为发布前引用落点 | 已裁（D45 C-01/Q-01）·文档引用已修正，v0.4 发布登记 |
| `C-22`（DetL/LOD 旧称） | 统一 `DetL1/DetL2/DetL3`、`LOD0–LOD3`；旧称 `L1/L2/L3` 仅作别名 | 12 章已统一 `DetL1–3` 与 `LOD0–LOD3`（注明旧称仅别名）；27 章 T189/T205 过期表述已清除 | 已裁（D45 C-22）·文档已同步 |
| `C-09/Q-06`（`wb_net` `TimeCtrl` 偏差） | `CommandKind` 15 变体进 v0.4；`wb_net` 的 `TimeCtrl` 允许作为已登记偏差保留在 23 章 §2.2/§2.5（迁移 `CommandKind::{Pause,Step,Speed}` 为后续优化，不阻塞） | 23 章 §2.2/§2.5 已加「已登记偏差」注；`wb_net` `TimeCtrl` 现状保留 | 已裁（D45 C-09/Q-06）·文档已登记 |
| `V04-CRATE-01`（D44） | 批准 `wb_app` 依赖 L0–L3 下层（含 `wb_world/wb_data/wb_path/wb_headless`） | 未入草案 65 条 → 合并计数 66；门禁脚本（`workspace/scripts/check_layering.mjs`、`game/scripts/check_deps_gate.sh`）同步交 e-r2/CI owner | 候选·已裁待发布 |
| `C-08/C-09` | `PowerHandler` preview/resolve/apply + `CommandKind` 15 变体 | 已随 `96a9a4a`/`b0eeaf6` 合入 main | 已落地 |

---

> **完**。本文件 **v0.3.2（2026-12-18）** 为字段/`SystemId`/阶段/分频/crate/存档段号/预算的唯一权威；修订清单见 `synthesis/blueprint/r0-v02-changes.md`、`r0-v03-changes.md`、`r0-v031-changes.md` 与 `r0-v032-changes.md`，裁决记录见 `synthesis/CONFLICT_ADJUDICATION.md` §F（F-01…F-19）与 `SHARED_CONTEXT.md` §11（M-08）/§12（M-09）。不修改任何其他蓝图正文或专题稿；一切跨章偏差请走 `INBOX.md` 的 `[CONTRACT-CHANGE]` 流程。
