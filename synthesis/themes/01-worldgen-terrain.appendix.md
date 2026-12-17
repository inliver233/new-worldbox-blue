# 专题 01 附录：每格字段注册表草案、WorldGenSpec、参数对照与核验记录

> 配套正文：synthesis/themes/01-worldgen-terrain.md。本附录把正文中的裁决建议落成可直接抄进蓝图的表与 schema；所有项目锚点基于各仓库调研 commit，已在 repos/<id>/ 回读核验（见附录 E）。

## 附录 A：每格字段注册表草案（v0，专题侧建议）

### A.1 设计原则

1. **单一定义方**：00 总纲持有唯一注册表；03-世界生成与地形 是 Chunk/TerrainBase 的唯一定义方；04-气候与生态、08-文明经济与政权 只能引用，不得各自重定义（回应 C-01/C-07）。
2. **稳态最小化**：Chunk 只放“运行期每格频繁随机访问、必须入档”的字段；动态/稀疏/派生数据走独立层或按需重算。
3. **按层计费**：TerrainBase 固定 16 B/格；EcoDynamic 2 B/格按 64×64 块懒分配；ClimateAux/派生层可重算不落档或只入派生缓存。
4. **可机械校验**：Rust 侧用 const _: () = assert!(core::mem::size_of::<TerrainBaseCell>() == 16);，并用静态断言检查 flags 位占用；文档与代码字段顺序一致。
5. **单写入口 + 脏标记**：任何字段写入必须经 WorldMap::edit（地形编辑）或登记过的系统写入入口，写时置块 dirty 位与 chunk.revision；读方通过 EditLog 拉取变更。
6. **哈希范围显式**：world_hash 覆盖 TerrainBase 全部有效字段 + 世界配置 + WorldGenSpec；rsv 恒 0 可跳过；浮点派生字段先量化再哈希（见正文冲突 2）。

### A.2 TerrainBase（Chunk 内，16 B/格，稳态，入档）

| 字段 | 类型 | 字节 | 位宽/编码 | 含义 | 归属文档 | 写入口 | 入 world_hash | 引入版本 |
|---|---|---|---|---|---|---|---|---|
| biome | u8 | 1 | BiomeId 0..255（255 保留给“未判定”） | 群系（Biome）；由 04 的群系表映射 | 03/04 | 生成器 / edit / 群系系统 | 是 | v0 |
| elev | i16 | 2 | 相对海平面，单位分米（±3276.7 m） | 地面床面高程；水面/河湖由 water/flags 判定 | 02/03 | 生成器 / edit | 是 | v0 |
| water | u8 | 1 | 分米，0=无地表水，1..255=水深 | 水深或水面厚度（海/湖/河）；与 flags.FRESH/BRACKISH 合力判咸淡 | 02/03 | 生成器 / edit / 水文 rehydro | 是 | v0 |
| moist | u8 | 1 | 0..255，128 为中性 | 权威湿度；生成时=生境基础湿度 + shadow + 降雨/蒸发动态项 | 04 | 生成器 / 气候系统 | 是 | v0 |
| temp | i8 | 1 | 摄氏整度，-128..127 | 地表温度（可在运行期由气候系统按季节更新） | 04 | 生成器 / 气候系统 | 是 | v0 |
| veg | u8 | 1 | 0..255（0=无，255=满） | 植被覆盖度；演替/采食/火写 | 04 | 演替 / 火 / 采食 | 是 | v0 |
| tree | u8 | 1 | 米，0..255 | 树高/林冠高度 | 04 | 演替 / 火 | 是 | v0 |
| owner | u32 | 4 | RealmId，0=无主 | 实际控制政体；行政边界另见 TerritoryField（派生/稀疏） | 02/08 | 领土系统（周期结算） | 是 | v0 |
| flags | u8 | 1 | 见 A.3 位表 | 布尔状态位（淡水/咸淡水/冰/桥/火/路/湖出口/备用） | 03 | 生成器 / 各系统按位写 | 是 | v0 |
| flow_dir | u8 | 1 | 高 3 位方向 0..7，低 5 位 min(31, ilog2(flux))；**level=0 ⇒ 无下游、方向位=0** | 下游方向与流量等级（唯一真源） | 03 | 生成器 / rehydro | 是 | v0 |
| resource | u8 | 1 | 高 4 位资源种类，低 4 位丰度 | 表层资源（矿/黏土等） | 03 | 生成器 / 开采系统 | 是 | v0 |
| rsv | u8 | 1 | 必须为 0 | 唯一预留槽位；新增字段先挤占 | 03 | — | 否 | v0 |
| **合计** | | **16** | | 1024²=16 MiB；2048²=64 MiB；512²=4 MiB | | | | |

### A.3 flags 位表（u8）

| 位 | 名 | 置位规则 | 消费者 |
|---|---|---|---|
| 0 | FRESH | 内陆水（河/溪/湖/塘/瀑布） | 取水、渔场、渗透、海龟限咸 |
| 1 | BRACKISH | 河口（flow_dir 下游入海且到海≤2格） | 同上（淡/咸之间） |
| 2 | ICE | 水温 ≤ −2 °C 结冰、≥ +3 °C 解冻（04 草稿语义）；流动水阈值可更冷（如 ≤ −4 °C） | 寻路、渲染、水文 |
| 3 | BRIDGE | 建造完工的桥（位于 water>0 格） | 寻路（Ground 层可站） |
| 4 | FIRE | 运行期火场布尔（强度/阶段放 EcoDynamic 或稀疏 Burns） | 寻路避让、消防、演替 |
| 5 | ROAD | 运行期道路 | 寻路代价减半 |
| 6 | LAKE_OUTLET | 湖的溢流点格（rehydro 边界识别） | 湖泊编辑重算、连通测试 |
| 7 | NO_DOWNSTREAM 或备用 | 若不想用“level=0 即无下游”，可显式置位；必须与 flow_dir 文档一致 | 水文/寻路/调试 |

> 建议选“level=0 即无下游”（flow_dir 低 5 位为 0 时方向位无意义），bit7 留作 NO_DOWNSTREAM 冗余或未来 SALT/FLOOD 等；不采用草稿 03 的“方向码 8”写法（3 位装不下，8<<5 溢出 u8 变 0）。
>
> **与专题 03 的跨专题对齐**：专题 03 在 INBOX 建议“state 为火/冰权威、flags 移除火/冰位”。若主进程采纳，则 flags 的 bit2/bit4 可释放为备用（TerrainBase 仍 16 B），EcoDynamic 增 state u8（位 0–1 火 0/1/2、位 2–3 冰 0/1/2、位 4–7 保留），动态层共 3 B/格（state/recover/grazed）；若主进程不采纳，则按上表以 flags 布尔位承担“有无”，强度放稀疏 Burns/Water 结构。两方案均不改变 TerrainBase 16 B 预算与“分层注册表”原则。

### A.4 flow_dir 解码/编码规则

``text
方向码（高 3 位）: 0=E, 1=SE, 2=S, 3=SW, 4=W, 5=NW, 6=N, 7=NE
level（低 5 位） : 0..31 = min(31, floor(log2(flux + 1)))   # 或 min(31, ilog2(flux))（flux≥1）
无下游            : level==0（方向位必须清 0）；海/湖心/平原/冰盖均如此
编码              : flow_dir = (level == 0) ? 0 : ((dir & 7) << 5) | level
显示/玩法等级     : 阈值表（写进 00 常量表，按地图尺度标定），例如
                    level 0 → 无河；1..3 → 溪；4..6 → 支流；7..10 → 主干；>10 → 大河
`

### A.5 EcoDynamic（独立块级数组，懒分配；2 B/格）

| 字段 | 类型 | 含义 | 何时分配 | 入档 |
|---|---|---|---|---|
| recover | u8 | 恢复计数（季度），0=无需恢复/已恢复 | 块内出现焦土/破坏/演替时分配；恢复完成后可整块释放 | 是（块存在时） |
| grazed | u8 | 采食压力 0..255，每 4 逻辑刻衰减 1（或按世界钟） | 块内出现放牧/采食时分配；降为 0 且无其他动态可释放 | 是（块存在时） |
| state（可选，跨专题对齐） | u8 | 位 0–1 火（0/1/2）、位 2–3 冰（0/1/2）、位 4–7 保留；若主进程采纳则 flags 释放 bit2/bit4 | 出现火/冰事件时 | 是（块存在时） |

记忆账：1024² 全部分配也只有 2 MiB（含 state 为 3 MiB）；若仅活跃块分配，典型几百块 <0.1 MiB。

### A.6 派生/稀疏/不入 TerrainBase 的字段

| 数据 | 类型/形态 | 为什么不入 Chunk | 存放/重算 |
|---|---|---|---|
| shadow（雨影对湿度的已叠加差值） | i8/格 | 可由“气候重算/编辑行扫描”重算；只服务差值叠加 | 可选 ClimateAux（1024²=1 MiB）或编辑时临时算；不强制入档 |
| river_flow 稀疏表 | 每块 Box<[u8; 4096]> | 与 flow_dir 低 5 位重复；04 的 flow: 0–4 是显示等级 | 删除；用 flow_dir & 0x1F 派生 |
| Field.dist（到边境/道路距离） | u8 或 u16 | 派生缓存，可由 owner+区域图/寻路重算 | 按块缓存，可失效重建；不进 TerrainBase |
| settlement_owner | SettlementId u32 | 行政边界是二层语义（C-04/C-07），且可稀疏/按块存 | TerritoryField 独立层（按块稀疏），或由聚落表派生 |
| wind 配置 | Wind{dir, base_vapor, refill, rain_k, lee_dry, recover} | 世界级配置，不是每格 | WorldGenSpec/环境配置，入档 |
| 生成期临时数组（rock/spill/out/order/flux/dist_coast/dist_river/tag） | 见草稿 03 §2.2 | 分阶段释放 | 生成结束释放；峰值约 20 B/格 |

### A.7 内存核算

| 世界 | TerrainBase 16 B | EcoDynamic 2 B（全分配） | ClimateAux 1 B（可选） | 生成期峰值（20 B/格） | 合计稳态（16 B） |
|---|---|---|---|---|---|
| 512² | 4 MiB | 0.5 MiB | 0.25 MiB | 10 MiB | 4 MiB |
| 1024² | 16 MiB | 2 MiB | 1 MiB | 20 MiB | 16 MiB |
| 2048² | 64 MiB | 8 MiB | 4 MiB | 80 MiB | 64 MiB |

对照：04 的 1,004,672 格 47 个 FFI 数组共约 231 B/tile ≈ 221 MB（含临时），是“单机生成期内存上限”的现实参考；我们的 16 B/格稳态比其小一个量级，因为把气候粗格化、动态层稀疏化并把派生移出。

### A.8 读写入口与脏传播

`text
WorldMap::edit(edits: &[TerrainEdit], tick) -> EditResult
  ├─ 校验 edits（范围/最大高程/单次面积上限）
  ├─ 写入 TerrainBase（elev/water/biome/flags/flow_dir/resource…）
  ├─ 置 chunk.dirty 位 + chunk.revision += 1
  ├─ 追加 EditLog { revision, events: [ElevChanged, WaterChanged, BiomeChanged, OwnerChanged…] }
  └─ 标记派生失效：当前块气候/雨影/寻路分区/渲染图块
消费者（各系统按 revision 拉取）：
  wb_path RouteCache（路径失效）/ PartitionGrid（连通分量标脏）
  wb_sim realm（owner 变化触发疆域重算）
  wb_world climate（雨影脏行/列）
  wb_world water（去抖后 rehydro，有界 bbox）
  wb_render（脏块重建子块网格）
`

## 附录 B：WorldGenSpec 与阶段子种子表（专题建议 schema）

`rust
#[derive(Clone, Serialize, Deserialize)]
pub struct WorldGenSpec {
    pub format_version: u16,          // 序列化格式版本，如 1
    pub gen_version: u32,             // 生成算法版本；任何会改输出的改动都 +1
    pub seed: u64,                    // 根种子（用户可见）
    pub size: u16,                    // 512/1024/2048
    pub tile_meters: u8,              // 默认 4（00 总纲）
    pub params_hash: [u8; 16],        // 影响输出的参数规范化后哈希
    pub stage_subseeds: Vec<u32>,     // 按 STAGE_ID 索引，长度固定（如 32）；新增阶段只追加
    pub quantile_thresholds: Vec<i32>,// 生成期求得分位阈值（若用分位构图），冻结
    pub wind_dir: u8,                 // 0..3=W/E/N/S（默认 0=W）；驱动雨影扫描
    pub wind: WindParams,             // base_vapor/refill/rain_k/lee_dry/recover
    pub sea_level_dm: i16,
    pub erosion_quality: u8,          // 0..=100，0=跳过
    pub climate_grid: u16,            // 粗格边长（1024²→256）
    pub features: u32,                // 位标志：动态湖泊/季节/雪线/…
    pub fingerprint: u32,             // 对以上字段 + 最终输出层的混合哈希（01 式）
}
`

### B.1 阶段子种子表（建议固定槽位，新增只追加到末尾）

| 槽 | STAGE_ID | 阶段 | 说明 |
|---|---|---|---|
| 0 | STAGE_LAYOUT | 大陆/布局掩码 | 椭圆/低频噪声/板块种子 |
| 1 | STAGE_HEIGHT | 高程细节 | 多 octave 噪声/山脊带/模板 |
| 2 | STAGE_EROSION | 侵蚀 | 液滴/SPL 的随机采样与 tie-break |
| 3 | STAGE_HYDRO | 填洼/汇流/湖 | 平局 tie-break/动态湖泊扩散 |
| 4 | STAGE_RIVERS | 河网/下切 | 河源/分叉抖动 |
| 5 | STAGE_TEMP | 温度 | 噪声扰动 |
| 6 | STAGE_PRECIP | 降水/湿度/风 | 扰动/风向摆动 |
| 7 | STAGE_BIOME | 群系 | 边界抖动 |
| 8 | STAGE_SOIL | 土壤/资源 | 矿脉/质地扰动 |
| 9 | STAGE_VEG | 初始植被 | 撒点/开敞度 |
| 10..31 | 保留 | — | 新阶段只能往后占槽，不能插队 |

生成规则：stage_seed[s] = SplitMix64(seed ^ (s as u64).wrapping_mul(0x9E3779B97F4A7C15)) 的 32 位截断（或直接保存 stage_subseeds 以便版本锁定）；阶段内局部随机用 hash64(stage_seed, x, y, purpose)，不共享可变 RNG 状态。

### B.2 存档头建议

`text
[magic u32 "XWBW"] [save_version u16] [world_id u64]
[world_gen_spec: rmp/json]
[chunk table: chunk_id, revision, dirty/compressed, length, data...]
[dynamic layers: presence bitmap, block data...]
[fingerprint u32] [optional world_hash u64]
`

读档流程：校验 magic/version → 迁移链 → 读 WorldGenSpec → 若 gen_version 或 params_hash 与当前运行不同，弹知情提示（“此存档由旧版生成算法创建，地形可能与你看到的不同”），不静默重算地形；缺失的动态块按空处理。

## 附录 C：气候/水文/侵蚀参数对照（源码核验）

### C.1 气候

| 项目 | 网格/尺度 | 温度 | 降水/湿度 | 风/洋流 | 雨影/地形 | 备注 |
|---|---|---|---|---|---|---|
| 04-songs-of-foss | 256² 粗格（`world.lua:95`） | 按 |lat| 分段基温（:82-115）+ 大陆度季节 + Hadley + 4.3℃/km（`utils.lua:168-171`） | 基础 70 + ITCZ×200（:117-128）；内陆/距海干燥；地中海；雨影²；clamp 0–350（:244-275） | 风速标量（非矢量），无洋流 | 双向扫描 + sigmoid(6lat/90)^6 融合（`calculate-continentality.lua:105-116`）；6 次 5 点平滑 | 月内线性插值（`world.lua:408-410`） |
| 26-worldengine | 512² 默认 | T=(lat*12+n)/13/d²；山线以上 *(1-(e-mtn)/30)，≥mtn+29 取 0.033（`temperature.py:90-95`） | 6 octave simplex × 温度 gamma t^1.25*0.8+0.2 归一化 [-1,1]（`precipitation.py:31-109`） | 无 | **无雨影/无风向/无高程**（README 宣称未实现） | 湿度 (precip - 3*irrigation)/4（`humidity.py:15-24`）；距海核 ln(√(dx²+dy²)+1)+1 r=10（`irrigation.py:21-29`） |
| 25-fantasy-map-generator | grid 点数（默认 10k） | 纬度梯度 + 热带 0.15/度 + 6.5℃/km（`temperature-generator.ts:12-61`） | 6 个 30° 风带扫掠：水面 +5*mod*step，陆地损耗 max(h/(10*mod),1)*step，地形雨 diff*(h/70)^2 | 风带角度配置（getWinds，:126-146） | MAX_PASSABLE_ELEVATION=85 全倾倒（:24,88）；永冻 temp<-5 跳过 | 湿度 4+mean(邻陆降水)+river_bonus；5×26 矩阵（`biomes-generator.ts:150-156,278-280`） |
| 02-gaia-maker | 128×64 | EBM：日照表（赤道 0.315→极 0.131）、反照率 sqrt、CO₂+云温室表、6 次子迭代、4 邻扩散（`heat_transfer.rs:57-99`） | 水汽 4 次迭代；海面蒸发表；陆上 d=0.03/(1+Δh*0.04)；humidity=max(0,rain-24*(T-10))（`water.rs:68-129`） | 无风带/无洋流/无季节 | 水汽“只上坡受阻”近似地形雨 | 预热 150 周期（`new.rs:100-114`、params.ron:413） |
| 05-stella-dei | icosphere n=7（163,842 点） | 热容混合+6 邻传导+Stefan-Boltzmann+温室近似（量纲错 10⁹，`planet.zig:819-822`） | RH>0.95 降水；蒸发到饱和；Tetens LUT（:1249-1282） | 科氏+阻力；气压梯度力 if(false) 关闭 | 无河网/无洋流 | 并行写共享数组；需重写 |
| 03-worlds | 400×200 球面 | sin(latitudeModifier)-altitudeFactor1-altitudeFactor2+0.18（`World.cs:4347-4392`） | 上游 5 偏移格高差近似雨影 + 纬度带；温度下限（`World.cs:3642-3725`） | 无显式风/洋流 | 上风向高差近似 | 群系软混合 |
| 01-ashfolk | 640² 方形 | 0.0095℃/m 递减 + 800–1150m 额外寒 | 轻气候（季节/天气在运行期） | 风向量由天气 | 河岸抬升/海岸 3℃ | 生成期与运行期天气分离 |
| w01-gleba-itch | 闭源 | 地转风近似：ITCZ/STHZ/极锋→高低压→风；洋流参与热量/水汽；12 采样/年（`page-12.txt:72-78`） | 未公开 | 有（自述） | 雨影（v0.3.0，自述） | 气候带由风/洋流格局分类 |

### C.2 水文/侵蚀

| 项目 | 填洼 | 汇流 | 河网/阈值 | 侵蚀 | 湖 |
|---|---|---|---|---|---|
| 04 | DLL 初始；动态湖泊前沿推进 | 高程降序单趟 MFD（高差权重） | >2000 候选，>=6000 源头/干流；10 阶段建拓扑 source/drain | 无（Lua 侧不做侵蚀；土壤/泥沙有搬运营力） | 蓄水/溢流/合并，lake_divisor=20；淡水/咸水/湿地 |
| 26 | 无 priority-flood（河流源/雨滴在洼地成湖） | 沿最陡下降累加（river_sources，最坏 O((WH)²)） | RIVER_TH=0.02；河源需山地；源距 9 | cleanUpFlow 压平河床 + 半径 2 侧壁曲线 0.2/0.05 | 失败点记 lake（lake_map=0.1 TODO） |
| 25 | resolveDepressions | 按高度降序一次 drainWater；flowDown 合并 | MIN_FLUX_TO_FORM_RIVER=30、MIN_NAVIGABLE_FLUX=100 | downcutRivers 按 flux 下切（一次） | 湖按 flux/蒸发判出口；干/盐/熔岩/天坑 |
| 16 | fill_sinks 得 water_alt | get_multi_rec/get_multi_drainage | 体积流量 drainage*chunk_area*mins_per_sec*rainfall_chunk_rate | 100 步 SPL+坡面扩散+泥石流+土壤/基岩双层 | get_lakes/fill_sinks |
| 01 | fillSinks priority | 汇流累积（MinHeap+随机化流向） | 湖最小 3000 m²；河最小汇水 200,000 m² | 多尺度液滴侵蚀（参数见正文） | 湖盆下挖/泉/塘 |
| 13 | — | — | — | — | 无河流/气候（仅地形） |

### C.3 生成质量/规模速查

| 项目 | 世界格数 | 运行载体 | 生成是否并行 | 生成耗时线索 |
|---|---|---|---|---|
| 04 | 1,004,672 | LuaJIT+FFI | 单线程协程分帧（每帧 yield） | 各阶段 run_with_profiling 打印毫秒（未给数值） |
| 26 | 512²=262,144 默认 | Python/numpy | 单线程 | Python 热点（erosion/hydrology） |
| 25 | 10k 默认（最高 100k 实验） | 浏览器主线程（无 Worker） | 无 | 每步 performance.measure |
| 02 | 128×64=8,192 | Rust + rayon | 并行派生（双缓冲） | 预热 150 周期 |
| 16 | 1024×1024 chunk | Rust + rayon | World::generate 传线程池 | 100 步侵蚀可调 |
| 03 | 400×200=80,000 | Unity/C# 主线程 | 无 | 9 步进度回调 |
| 05 | 163,842 点 | Zig 线程池 + SIMD | 分块并行（有竞争） | 未测 |
| 01 | 640²=409,600（768² 可选） | TS Worker | 单 worker | 重算 0.7s 去抖 |

## 附录 D：文档勘误清单（供主进程校正预扫描/前序报告）

| # | 位置 | 原文/常见说法 | 源码事实 | 锚点 | 处理建议 |
|---|---|---|---|---|---|
| D1 | reports/04-songs-of-foss/REPORT.md §3.7 | 群系“第一个匹配者胜出” | recalculate-biomes.lua 循环无 break，每次命中 t.biome = b，实为**后匹配覆盖前者**；rocky-wasteland 排第一=兜底；bog/marsh/swamp 因 has_marsh 恒 false 永不可达 | `04-songs-of-foss:`sote/game/ecology/recalculate-biomes.lua:18-10`9`、`sote/game/raws/biomes-loader.lua:429-472`（DEEP_DIVE 摘要已纠偏） | 以 DEEP_DIVE 为准，主报告待勘误 |
| D2 | 草稿 `03-世界生成与地形.md:98,271,284` | flow_dir “高 3 位方向 0..=7、8=无下游” | flow_dir[c] = 8 写入 u8 可存 8，但按“高 3 位”约定 8<<5=256 溢出 u8 → 0（东向）；方向码 8 在 3 位里装不下 | 同左 | 改“level=0 即无下游，方向位清 0”，或使用 flags bit7 |
| D3 | reports/26-worldengine/REPORT.md/README | README 称有 rain shadow | precipitation.py 不读 elevation/风向/海洋距离，只读 temperature 与噪声 | `26-worldengine:`worldengine/simulations/precipitation.py:31-10`9` | 文档标“未实现”；不要作为雨影证据 |
| D4 | reports/02-gaia-maker/SUMMARY.md 自述 | README “real physics and geology” | 量纲真实+查表近似；无风带/洋流/季节；板块/侵蚀/河流均无；Sim.rng 不入档；thread_rng 派生 | `reports/02-gaia-maker/SUMMARY.md:53`；`02-gaia-maker:`src/planet/sim.rs:12-13,9`7` | 报告中已标注；引用时保留“近似”限定 |
| D5 | reports/05-stella-dei/DEEP_DIVE_climate_grid_simd_SUMMARY.md | 温室近似 | 温室项 (h2o*4+co2*40)*ln(E)*64000 量纲错 10⁹（面密度未换算 kg）；热传导尺度差 10⁶；分块并行写共享 newTemperature[邻居] | `05-stella-dei:`src/simulation/planet.zig:819-822,1354-136`8` | 仅作网格/SoA/数据视图参考，不抄公式 |
| D6 | reports/04-songs-of-foss/REPORT.md §3.3.2 | 气候格平均高程 | calculate-grid-elevation.lua 中 cell.elevation = world.elevation[i] 疑似覆盖而非累加，随后又除 tt → 格平均高程被缩小 | `04-songs-of-foss:`sote/game/climate/calculate-grid-elevation.lua:29,3`8`（静态推断未运行） | 标 [推断]，原型复现前不当定论 |
| D7 | reports/04-songs-of-foss/REPORT.md 运行期随机 | 生成/运行期确定性 | 运行期 spawn-tribes.lua 等用未种子化 love.math.random；world.rng 与 love.math.random 混用 | `04-songs-of-foss:`sote/game/world-gen/spawn-tribes.lua:31-5`9` | 引用为“同 seed 不可复现”反例 |
| D8 | synthesis/CONFLICT_PRESCAN.md Q6/Q14 | 04 多处疑似缺陷 / 26 雨影未实现 | Q14 已核验为真（无雨影）；Q6 群系覆盖语义已核验（无 break）；其余缺陷仍未运行验证 | 表中 | Q6 更新为“部分核验”；Q14 标“已核验” |

## 附录 E：源码锚点回读核验记录（节选，≥30 条）

| 锚点 | 回读所见（摘要） | 核验方式 |
|---|---|---|
| `04-songs-of-foss:`sote/libsote/world.lua:4`6` | obj.tile_count = obj.size * obj.size * 30 + 2 | 读行 |
| `04-songs-of-foss:`sote/libsote/world-generator.lua:171-18`0` | local function gen_phase_02() / gen-rocks / gen-climate | 读段 |
| `04-songs-of-foss:`sote/libsote/world-generator.lua:224-22`6` | recalc_waterflow() / end 结束于约 226 | 读段 |
| `04-songs-of-foss:`sote/game/entities/world.lua:9`5` | w.climate_grid_size = 256 | 读行 |
| `04-songs-of-foss:`sote/game/climate/utils.lua:124-13`2` | get_tile_lerp_factors 计算四格权重 | 读段 |
| `04-songs-of-foss:`sote/game/climate/utils.lua:168-17`1` | TEMP_DELTA_PER_KM = 4.3 与递减返回 | 读段 |
| `04-songs-of-foss:`sote/game/climate/climate-simulation.lua:4-1`2` | 常量组 BASE_TEMPERATURE_DEVIATION、HADLEY_CONTINENTALITY_DIVISOR 等 | 读段 |
| `04-songs-of-foss:`sote/game/climate/climate-simulation.lua:82-9`0` | if latabs > 80.0 then lower = ... 分段基温 | 读段 |
| `04-songs-of-foss:`sote/game/climate/climate-simulation.lua:117-12`8` | jan_rain_base = max(0, BASE_RAINFALL_DEVIATION + 70.0) | 读段 |
| `04-songs-of-foss:`sote/game/climate/climate-simulation.lua:244-27`5` | 湿度公式与 base_wind | 读段 |
| `04-songs-of-foss:`sote/game/climate/calculate-continentality.lua:105-11`6` | scaled_lat = 6*lat/90、pow(sigmoid(scaled),6) 融合 | 读段 |
| `04-songs-of-foss:`sote/libsote/hydrology/calculate-waterflow.lua:51-5`6` | process_tile_waterflow 开头、tmp_bool_1[ti]=false | 读段 |
| `04-songs-of-foss:`sote/libsote/hydrology/calculate-waterflow.lua:290-29`4` | <6000 才蒸发；注释 “Don't evaporate big rivers…” | 读段 |
| `04-songs-of-foss:`sote/libsote/hydrology/gen-dynamic-lakes.lua:171-18`0` | manage_expansion_and_drainage / volume_to_fill = (true_elevation - water_level) * size | 读段 |
| `04-songs-of-foss:`sote/libsote/hydrology/gen-rivers.lua:41-4`4` | construct_start_locations 遍历水体 | 读段 |
| `04-songs-of-foss:`sote/game/ecology/recalculate-biomes.lua:18-24,98-10`9` | 循环无 break；末尾 t.biome = b | 读段 |
| `04-songs-of-foss:`sote/game/raws/biomes-loader.lua:429-43`6` | biomes_load_order 首项 rocky-wasteland | 读段 |
| `04-songs-of-foss:`sote/libsote/world.lua:408-41`0` | get_temperature_for 月内 lerp | 读段 |
| `04-songs-of-foss:`sote/libsote/world.lua:432-43`8` | true_elevation_for_waterflow 陆/水分支 | 读段 |
| `04-songs-of-foss:`sote/libsote/post-tectonic.lua:4-1`2` | fix_elevation 循环遍历邻居 | 读段 |
| `04-songs-of-foss:`sote/game/entities/world.lua:412-41`5` | 四类植被 tile.x*(1-VEGETATION_GROWTH)+ideal*VEGETATION_GROWTH | 读段 |
| `04-songs-of-foss:`sote/game/world-gen/spawn-tribes.lua:31-5`9` | love.math.random() 调用 | 读段 |
| `26-worldengine:`worldengine/generation.py:218-23`3` | sub_seeds = rng.randint(0, iinfo(int32).max, size=100) 与冻结注释 | 读段 |
| `26-worldengine:`worldengine/generation.py:112-11`4` | find_threshold_f(e, 0.10) / 0.03 | 读段 |
| `26-worldengine:`worldengine/simulations/temperature.py:90-9`5` | temp = (latitude_factor*12+n*1)/13.0/distance_to_sun 与山线递减 | 读段 |
| `26-worldengine:`worldengine/simulations/erosion.py:2`1` | RIVER_TH = 0.02 | 读行 |
| `26-worldengine:`worldengine/simulations/erosion.py:125-13`5` | river_sources docstring 与沿流向累加说明 | 读段 |
| `26-worldengine:`worldengine/simulations/hydrology.py:17-3`4` | _watermap/droplet 定义 | 读段 |
| `26-worldengine:`worldengine/simulations/biome.py:24-3`6` | is_temperature_polar 与 is_humidity_superarid 分支 | 读段 |
| `26-worldengine:`worldengine/simulations/irrigation.py:21-2`9` | radius = 10、d = arange(...) | 读段 |
| `26-worldengine:`worldengine/simulations/humidity.py:15-2`4` | precipitationWeight = 1.0 / irrigationWeight = 3 | 读段 |
| `26-worldengine:`worldengine/simulations/icecap.py:36-4`4` | max_freeze_percentage = 0.60 / freeze_chance_window = 0.20 | 读段 |
| `26-worldengine:`worldengine/simulations/precipitation.py:31-4`0` | _calculate 开头只取 gamma_curve/curve_offset/height/width/border（无 elevation） | 读段 + grep |
| `25-fantasy-map-generator:`src/model/generation-pipeline.ts:38-4`8` | grid → heightmap → markupGrid → depressionLakes → nearSeaLakes → … | 读段 |
| `25-fantasy-map-generator:`src/model/graph/grid-generator.ts:3`2` | Math.random = Alea(seed); // reset PRNG | 读行 |
| `25-fantasy-map-generator:`src/model/physical/temperature-generator.ts:12-2`5` | tropics=[16,-20]、tropicalGradient=0.15 | 读段 |
| `25-fantasy-map-generator:`src/model/physical/precipitation-generator.ts:24,44-5`2` | MAX_PASSABLE_ELEVATION=85；diff=max(h[i+n]-h[i],0)、mod=(h[i+n]/70)**2 | 读段 |
| `25-fantasy-map-generator:`src/model/physical/river-generator.ts:17-1`9` | MIN_FLUX_TO_FORM_RIVER=30、MIN_NAVIGABLE_FLUX=100 | 读段 |
| `25-fantasy-map-generator:`src/model/physical/biomes-generator.ts:150-156,278-28`0` | biomesMatrix 5 行、moistureBand/temperatureBand | 读段 |
| `02-gaia-maker:`src/planet/mod.rs:135-15`1` | advance 11 次模块调用 + update/cycles/apply_diff | 读段 |
| `02-gaia-maker:`src/planet/heat_transfer.rs:57-7`2` | old_heat_amount/insolation/greenhouse_effect | 读段 |
| `02-gaia-maker:`src/planet/water.rs:68-8`0` | advance_rainfall_calc 开头 | 读段 |
| `02-gaia-maker:`src/planet/biome.rs:194-20`0` | process_biome_transition + current_priority | 读段 |
| `02-gaia-maker:`src/planet/new.rs:100-11`4` | sim.before_start = true 与 for _ in 0..cycles_before_start | 读段 |
| `02-gaia-maker:`src/planet/sim.rs:12-13,9`7` | pub rng: SmallRng；rng: misc::get_rng() | 读段 |
| `02-gaia-maker:assets/planet.params.ron:413` | cycles_before_start: 150 | 读行 |
| `16-veloren:`world/src/sim/erosion.rs:744-75`0` | let q = 0.2; 后续 q_=1.5、k_da | 读段 |
| `16-veloren:`world/src/sim/mod.rs:889-89`3` | max_erosion_per_delta_t、n_steps = (100.0*erosion_quality) | 读段 |
| `16-veloren:`world/src/config.rs:58-7`4` | sea_level: 140.0、mountain_scale: 2048.0 | 读段 |
| `16-veloren:`world/src/sim/mod.rs:2793-280`4` | get_biome 阈值链（Ocean/Lake/Snowland/Mountain/Desert…） | 读段 |
| `03-worlds:`Assets/Scripts/WorldEngine/World.cs:2551-256`2` | GenerateTerrain 前几步调用 | 读段 |
| `03-worlds:`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-96`8` | GetLocalRandomInt(long date, int queryOffset, int maxValue) | 读段 |
| `05-stella-dei:`src/simulation/planet.zig:702-71`4` | groundCp=700、waterCp=4184/2093、pointMass | 读段 |
| `05-stella-dei:`src/simulation/planet.zig:819-82`2` | greenhouseEffect = min(radiantEmittance*0.9, (h2o*4+co2*40)*log(E)*64000) | 读段 |
| `05-stella-dei:`src/simulation/planet.zig:1354-136`8` | targetTotalHeight、originalTransmitted、newWaterMass[target] += | 读段 |
| `05-stella-dei:`src/utils.zig:28,10`5` | IcosphereMesh、generate(allocator, numSubdivisions, octants) | 读段 |
| `01-ashfolk:`src/generation/world-generator.ts:173-18`2` | generateWorld(seed, options, onProgress, …) | 读段 |
| `01-ashfolk:`src/generation/erosion.ts:7-1`4` | CAPACITY=4 / DEPOSITION_SPEED=0.3 / EROSION_SPEED=0.32 / HEIGHT_SCALE=1600 / MAXIMUM_STEPS=60 | 读段 |
| `01-ashfolk:`src/simulation/world/water-recomputation.ts:11,112-11`6` | QUIET_SECONDS_BEFORE_RECOMPUTE=0.7；去抖后 return this.recompute() | 读段 |
| `08-dwarfcorp:`DwarfCorp/World/Overworld/OverworldGenerator.cs:158-16`6` | public void GenerateWorld() 起点 | 读段 |
| `13-widelands:`src/editor/map_generator.cc:255-26`6` | generate_random_value_map 分配 values 数组 | 读段 |
| `06-rim-rs:`crates/rimworld_sim/src/native_mapgen.rs:247-25`8` | elevation_module 抽 base_freq/detail_freq/detail_strength | 读段 |
| `20-powder-toy:src/SimulationConfig.h:10-14` | CELL=4、CELLS=153×96、RES=CELLS*CELL | 读段 |
| `20-powder-toy:src/simulation/Air.cpp:260-270` | Air::update_air 开头 | 读段 |
| `21-sandspiel:`crate/src/lib.rs:180-19`5` | pub fn tick(&mut self) | 读段 |
| `32-worldbox-mcp:`docs/game-api-notes.md:15-3`0` | MapBox 字段/WorldTile[,]/WorldTile[] | 读段 |
| `w01-gleba-itch:`web_refs/w01-gleba-itch/page-12.txt:72-7`8` | 地转风近似、ITCZ、STHZ、极锋、季节风与洋流、气候带 | 读段 |
| `37-procgen-links:`reports/37-procgen-links/REPORT.md:103-11`0` | davidar 流功率侵蚀/MSLP/温度/科氏风；Azgaar 矩阵 | 读报告段 |

## 附录 F：本专题引用材料清单

- 一手 REPORT（≥20 份）：reports/04-songs-of-foss/REPORT.md、reports/26-worldengine/REPORT.md、reports/25-fantasy-map-generator/REPORT.md、reports/02-gaia-maker/REPORT.md、reports/16-veloren/REPORT.md、reports/03-worlds/REPORT.md、reports/05-stella-dei/REPORT.md、reports/01-ashfolk/REPORT.md、reports/08-dwarfcorp/REPORT.md、reports/13-widelands/REPORT.md、reports/06-rim-rs/REPORT.md、reports/20-powder-toy/REPORT.md、reports/21-sandspiel/REPORT.md、reports/27-neighborly/REPORT.md、reports/32-worldbox-mcp/REPORT.md、reports/37-procgen-links/REPORT.md、reports/w01-gleba-itch/REPORT.md、reports/04-songs-of-foss/DEEP_DIVE_geology_climate_pipeline_SUMMARY.md、reports/02-gaia-maker/DEEP_DIVE_climate_civ_engine_SUMMARY.md、reports/05-stella-dei/DEEP_DIVE_climate_grid_simd_SUMMARY.md、reports/w01-gleba-itch/DEEP_DIVE_01_pipeline.md、reports/26-worldengine/ESSENCE.md、reports/04-songs-of-foss/ESSENCE.md。
- 摘要（全部 43 份中与本专题相关）：04/26/25/02/16/03/05/w01/37/20/21/01/08/13/06/27/32 的 SUMMARY.md；未逐份读但用于全局地图的其余 SUMMARY 不作证据引用。
- 蓝图与预扫描：synthesis/blueprint/00-baseline-review.md、synthesis/blueprint/SHARED_CONTEXT.md、synthesis/CONFLICT_PRESCAN.md、synthesis/TERMINOLOGY_GLOSSARY.md、草稿 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md 与 04-气候与生态.md。
- 源码核验：repos/<id>/` 下逐条回读（附录 E）。
