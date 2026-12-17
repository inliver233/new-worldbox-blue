# 《21-天气灾害与神话神力》设计研究文档

> 任务性质：蓝图新章节的研究与设计稿（不改蓝图正文）。基线是 `从零开始的全新worldbox文档大全（也是最初的草案）` 的 00/01/02/03/04/05/08/10/11/12/13/14 章；证据来自 `reports/` 与 `repos/` 的只读核验。第 8 节的 WX 清单给出对基线 03/04/05 章及相邻章的逐条修改建议。
>
> 证据标记：`【源】` = 直接摘自源码/草案并附 `路径:行号`；`[归纳]` = 跨项目归纳；`[推断]` = 未运行验证的推断；`[设计]` = 本文提出的新设计或建议默认值（需基准与调参验证，不是现有项目的事实）。草案中「前作证据」是基线文档自带的二轮项目证据，本文直接沿用其结论。
>
> 单位沿用基线：1 格 = 4 米；1 tick = 0.1 秒（1× 下 10 tick/秒）；`YEAR_TICKS = 400`；`DAY_TICKS = 240`；季节各 100 tick；`temp` 为 `i8` 摄氏、`elev`/`water` 为分米、`moist`/`veg` 为 0–255。基线 05 引用的 Ashfolk 常量为 10 米/格、0.1 秒/tick；换算到本设计时：秒→tick ×10，米→格 ÷4（第 3.12 节给换算表）。

---

## 0. 一句话结论与决策摘要

**一句话结论**：天气与灾害不应另造一套"物理引擎"，而应是基线已有的「气候场（04）+ 分块 Edit（03）+ 环境阶段（12/13）+ 命令对象（12）」之上的**稀疏、数据驱动、可回放的三层增量**：全局天气态（O(1)）+ 至多 24 个局部天气体（覆盖块级效果）+ 稀有灾害实例表（`Hazard`，受预算约束）；所有神力统一为 `CommandKind::Power(PowerOp)`，预览与执行共用同一纯函数；神话/信仰以 RON 定义、以 `FaithId` 挂在 08 的个人 `faith` 字段上，末日事件只是脚本化的 `PowerOp` 序列。

### 0.1 与十条铁律和姊妹章的硬约束

| 铁律/约束 | 本章的落法 | 锚点 |
|---|---|---|
| 1 模拟与渲染分离 | 天气/灾害只写世界事实与 `Event`/`Cue`；不允许像 Ashfolk 那样用镜头焦点 `viewFocus` 决定自然闪电落点 | 草案 00 §1；反例 `repos/01-ashfolk/src/simulation/simulation.ts:842-844`、`powers/lightning.ts:69-87` |
| 4 世界只认事实 | 生物只能经 `Cue::Weather` / 新增 `Cue::Hazard` 得知灾害，不直接读 `Hazards` 表 | 草案 05 §1.2、§2.5、§3.3 |
| 5 确定性 | 新增随机流 `WEATHER/HAZARD/POWER/FAITH/DOOM`；所有平局按稳定 ID；禁止浮点随机进裁决 | 草案 12 §2、§3 |
| 7 数据驱动 | 天气、神力、灾害、神祇、祝福、神器、末日全部 RON + 启动 `validate()` | 草案 00 §1；02 §7 |
| 9 不防御性编程 | `PowerOp` 非法参数 `debug_assert!`；读档校验是唯一例外 | 草案 00 §1 |
| 第 04 章预算 | 不新增每格字段：雪与地表改性塞进 `state` 的保留位（第 8 节 WX-01/02 解决 03/04 的 16 B 预算冲突） | 草案 03 §2.1；04 §1.2 |
| 第 03 章编辑 | 地震/陨石/火山/海啸/滑坡对地形的改动全部走 `WorldMap::edit` 分批 `TerrainEdit` | 草案 03 §7.1（`:474`、`:477-478`） |
| 第 12 章命令 | 神力只用 `CommandKind::Power(PowerOp)`，去重用 `seq`，撤销只回滚命令快照 | 草案 12 §5（`:215-238`）、§9（`:383-418`） |

### 0.2 关键设计决策

| # | 决策 | 理由（最强反方在括号内） |
|---|---|---|
| D1 | 天气 = **全局态 + 局部天气体**，不做逐格流体；粗格压力场只在配置开启时作为 L2 可选层 | 04 的环境预算只有 0.30 ms P95（草案 13 §2 表）；Powder Toy 的粗格 `CELL=4` 空气场（153×96）证明"粗格场 + 细格采样"够用，但那是像素沙盒的 60 帧循环，不是 10 万乡民的世界（反方：Stella Dei 的连续气候公式约 600 行就能让行星"活"——但它是每点每步、16 万点、多线程且存在写竞争，见 `reports/05-stella-dei/SUMMARY.md` 避坑） |
| D2 | 灾害统一为稀疏 `Hazard` 表 + 每类一个小状态机，数据结构固定、可序列化；火保持 04 的 `Burns` 表不迁入 `Hazard` | 火每 tick 都在活跃块跑，另加一层调度是浪费（反方：统一进 `Hazard` 便于"灾害管理面板"——用只读派生视图而不是改存储解决） |
| D3 | 神力接口 = `PowerOp { power, center, radius, target, strength, params }`，**预览与执行同源**（一个纯函数 `resolve`） | 直接沿用 worldbox-mcp 用同一个 `PowerDelegateSelector` 推导能力位与执行路径的做法（`reports/32-worldbox-mcp/ESSENCE.md` 精华 6）；WorldBox 本身**没有强度参数**（`repos/32-worldbox-mcp/docs/game-api-notes.md:237-244`），持续效果靠按住/每帧重触发，本设计改为显式 `strength` 与 `pulses` 二选一，避免"按帧触发与模拟步脱钩"（草案 15 M10 教训） |
| D4 | 冷却/消耗默认 **0**（保持"玩家是上帝"的沙盒手感），但预留 `cooldown_ticks`、`charges`、可选 `faith_cost` 三个数据字段 | WorldBox 的 339 个神力无成本（`docs/command-reference.md:39`、`:48`）；Gaia Maker 用材料/基因点计费（`assets/planet.params.ron:315-322`）——两种都要可表达，默认选前者 |
| D5 | 信仰以 **个人 `faith: Option<FaithId>`**（08 已有）+ `FaithId→Favor` 聚合 为主，不引入逐格宗教场 | 08 已规定"聚落不持有文化值，聚落文化是成员众数"（草案 08 `:170`），信仰同理；FMG 的 Dijkstra 宗教扩张是离线地图工具的另一种划算做法（`reports/25-fantasy-map-generator/REPORT.md:218-219`），可借其预算概念但不搬其 Voronoi 实现 |
| D6 | 神话/末日事件是 **数据脚本**：`doom.ron` 的每个阶段只是一串 `PowerOp` + 条件，不写专用代码 | 复用 D3 的单一通道，回放/存档/权限检查自动成立（反方：脚本化难以表达剧情分支——阶段 `requires` 是纯谓词枚举，足够表达"前置事件计数/信仰占比/年份"） |
| D7 | 所有"按秒"的 Ashfolk 公式换算为 tick 整数（×10）且裁决用千分比整数 | 草案 12 §2 硬规则 1"禁止浮点随机进入裁决"；shader/显示层的缓动仍可用浮点，但不进 `world_hash` |

---

## 1. 系统定位、分层与全局约定

### 1.1 五层数据流

```text
  L0 气候背景（03/04，创世期写入 + 编辑期增量）
        base_temp / moist / shadow / flow_dir / 季候偏移
             │  (只读采样；运行期不改 base)
             ▼
  L1 天气层 wb_world::weather
        WeatherState（全局态：kind, wind, cloud, air_temp_off, aerosol）
        WeatherCell[]（≤24 个局部体：雨/雪/雷暴/雾/热浪/寒潮/干旱/沙尘暴）
             │  每 8 tick 平流；按块写 moist / snow / 发 Cue::Weather
             ▼
  L2 灾害层 wb_world::hazard
        Hazard[]（地震/火山/龙卷风/海啸/洪水/陨石/瘟疫/蝗灾/雪崩…）
        稀疏侧表：flood: BTreeMap<Cell,u8>、lava: BTreeMap<Cell,u8>、embers: Vec<Ember>
             │  只经 WorldMap::edit / 05 的 kill·feed / 08 的库存接口落世界
             ▼
  L3 神力命令层 wb_sim::power（wb_data::powers.ron）
        CommandKind::Power(PowerOp) → resolve(纯函数) → apply(唯一写入)
             可产生：TerrainEdit 批、Hazard、WeatherCell、ScheduledOp、Faith 改动
             ▼
  L4 神话与信仰层 wb_sim::faith / wb_sim::doom（wb_data::{deities,faiths,blessings,relics,dooms}.ron）
        Favor(FaithId, DeityId)、Modifier（祝福/诅咒）、Relic、DoomRun
             只通过 D3 的同一 PowerOp 通道与世界交互（奇迹/天谴/末日阶段）
```

### 1.2 归属 crate、运行阶段与写入边界

| 模块 | 归属 | 阶段（草案 12 `Phase`） | 读什么 | 写什么（唯一写入点） |
|---|---|---|---|---|
| `wb_data::{weather,powers,hazards,faiths,deities,blessings,relics,dooms}` | `wb_data` | 启动期 `validate()` | — | 只读定义 |
| `wb_world::weather` | `wb_world` | 2 `Environment`（并行按块只读输入→写块内格；全局态在阶段首串行推进） | `Chunk`、`WeatherState`、`EditLog` | `moist`/`state.snow`、`WeatherCell` 表、`WeatherChanged` 事实 |
| `wb_world::hazard` | `wb_world` | 2 `Environment`（按稳定 `HazardId` 排序串行，内部按块并行） | `Chunk`、`WeatherState`、`Roster` 位置快照 | `Hazards` 表、`flood`/`lava` 稀疏表、`TerrainEdit` 批、`Event::Hazard*` |
| `wb_sim::power` | `wb_sim` | 1 `Command`；跨 tick 的 `ScheduledOp` 也在阶段 1 结算（按 `at_tick`） | `World` 只读 + `PowerOp` | 同上四类 + `Faith`/`Roster`/`Settlement`（经既有事务 API） |
| `wb_sim::faith` | `wb_sim` | 7 `Cycle`（每季一次，按 `FaithId` 升序） | `EventLog` 增量、`Settlement`、`Roster.faith` | `Favor` 表、`Modifier` 表、`BlessingSpread` 队列 |
| `wb_sim::doom` | `wb_sim` | 7 `Cycle`（每 40 tick 检查） | `DoomRun`、`EventLog` 计数、`Faith` | 向阶段 1 的 `ScheduledOp` 队列追加 `PowerOp` |
| 渲染/音频 | `wb_app`/`wb_render` | 视图线程 | 快照 `weather_snapshot`、`hazard_snapshot`、`fx` 差量 | 不写模拟 |

**写入边界的三条纪律**：
1. 地形改动（震后起伏、弹坑、火山锥、滑坡搬运、海啸改岸线）一律构造 `TerrainEdit` 交 `WorldMap::edit`，得到新 revision 与 `EditLog`（草案 03 `:474`）；任何模块不得直接碰 `Chunk` 数组。
2. 杀伤/物品转移走 04/05 的 `kill`、`feed`、02 的 `custody::transfer`；灾害只贡献 `DeathCause` 与原因字段，不另记账（草案 04 §6.2；15 · L25）。
3. 对生物的影响只写 `Cue`（`Cue::Weather`、新增 `Cue::Hazard`），不修改生物的 `Intent`/`Belief`（铁律 4）。

### 1.3 时间尺度总表

| 量 | 周期 | 说明 / 锚点 |
|---|---|---|
| tick | 0.1 s | 草案 00 §2；固定步 |
| 日相 `DAY_TICKS` | 240 tick（1× 下 24 s） | 只驱动光照、夜视、`isNight`；草案 00 §2、10 §5.2 |
| 季 | 100 tick | 草案 04 §1.1（春 0–99 / 夏 100–199 / 秋 200–299 / 冬 300–399） |
| 年 `YEAR_TICKS` | 400 tick | 04 §1.1；与 `DAY_TICKS` 不整除（草案 00 明确"不要求整除"） |
| 全球天气态切换 | 到期（`duration_ticks`，默认 120–600） | 新设计；按 tick 计，不按"天"，避开 240/400 不整除 |
| 局部天气体平流 | 每 8 tick（复用 `INTEGRATE_EVERY`） | 草案 13 §4.2（`:167`） |
| 格级天气效果 | 活跃块每 10 tick；半活跃 40 tick | 与 04 §2.5 的植被/水同频 |
| 火灾 | 每 tick | 04 §4.3 |
| 洪水/熔岩/龙卷风/雪崩 | 每 tick（龙卷风按 8 tick 步进） | 新设计；预算受限 |
| 地震 | 单 tick 批处理 + 余震调度 | 新设计 |
| 瘟疫 | 每 100 tick（季） | 新设计 |
| 信仰 Favor | 每季 + 事件驱动 | 新设计 |
| 末日阶段检查 | 每 40 tick | 新设计 |

### 1.4 新增 ID、上限与常量（建议默认值 `[设计]`）

```rust
// wb_core::rng::sys —— 接在草案 12 §2 的 ECOLOGY = 11 之后
pub const WEATHER: SystemId = SystemId(12);
pub const HAZARD:  SystemId = SystemId(13);
pub const POWER:   SystemId = SystemId(14);
pub const FAITH:   SystemId = SystemId(15);
pub const DOOM:    SystemId = SystemId(16);

pub struct HazardId(pub u64);    // 单调，0 保留
pub struct WeatherId(pub u32);   // 单调，0 保留
pub struct PowerId(pub u16);     // wb_data 注册表索引（同 FaithId/DeityId/RelicId/DoomId）

pub const MAX_WEATHER_CELLS: usize = 24;   // 自然 ≤16 + 神力 ≤8
pub const MAX_HAZARDS: usize = 32;         // 同时活跃（含 pending）
pub const MAX_SCHEDULED_OPS: usize = 256;  // 延迟神力/余震/末日阶段
pub const MAX_BLESSED: usize = 4096;       // 同图祝福/诅咒 Modifier 上限
pub const WEATHER_TICK: u32 = 8;           // 天气体平流周期
pub const HAZARD_BUDGET_CELLS_PER_TICK: u32 = 4096; // 单 tick 灾害格处理上限 [设计]
```

**上限的溢出语义**：超过 `MAX_HAZARDS` 时新灾害请求被拒并回执 `Refused(TooManyHazards)`（不静默丢弃）；超过 `MAX_WEATHER_CELLS` 时自然天气体不再生成、神力天气体拒绝。二者都写入 `Fact::PowerRefused{seq, reason}`，与 01 §2.6 的"失败原因"要求一致。

---

## 2. 天气系统

### 2.1 约束、备选与裁决

天气必须同时满足：不新增每格字节（04 预算触顶）、不破坏 04 的雨影算法与季节表、能在 1024²/100× 下留足预算、可无头回放、对 05 只暴露 `Cue`。

| 方案 | 代表证据 | 强项 | 代价 | 裁决 |
|---|---|---|---|---|
| A 全局 9 态天气（按"天"抽权重） | Ashfolk `simulation/nature/weather.ts:45-67,147-222`；`content/weather.ts:31-122`（9 种，每 0.25+rand×0.6 天切换，数值向目标缓动） | 实现小、参数表直观、存档 O(1) | 无空间结构：全图同时下雨（Ashfolk 正是全图天气，`#updateWeather` 只用 `days`）——做不出"一侧暴雨一侧晴"与地形雨 | 保留其"权重表 + 缓动 + 雷暴倒计时"的思想，升级为 B+C |
| B 逐格/连续气候场 | Stella Dei `planet.zig:951-1184`（水汽、风、科里奥利、湿度、降水，每点每步）；Songs of FOSS 256×256 气候格 + 双线性采样（`reports/04-songs-of-foss/REPORT.md:227-270`）；Powder Toy `CELL=4` 粗格空气场（`src/SimulationConfig.h:10-41`） | 能出地形雨/背风雨影/风场 | 每步成本高；Stella Dei 并行读写有竞争（`reports/05-stella-dei/SUMMARY.md` 避坑）；对 10 万乡民世界是杀鸡用牛刀 | 降级为**可选 L2 粗格场**（1/4 分辨率，仅 `pressure_field=true` 时每 40 tick 跑一次） |
| C 局部天气体（blob）+ 全局态 | 无直接先例；借 Ashfolk 参数表、WorldEngine 的"生成期算好"思路（`reports/26-worldengine/SUMMARY.md:12`）与 04 的 `HeatSources` 稀疏表 | 有空间、成本 ∝ 覆盖块、可存档（≤24 条）、与块级效果天然对齐 | 需要设计生成/平流/消亡规则 | **选定为 L1** |
| D 每格 × 每 tick 随机 | — | 简单 | 不可确定回放（违反铁律 5），无空间结构 | 否决 |

**不照抄清单**：
- 不照抄 Ashfolk 的"世界天气用镜头焦点做雷击锚点"（`simulation.ts:842-844`）；自然闪电必须从活动 `WeatherCell` 中心按 `stream(seed, WEATHER, weather_id, tick, salt)` 采样。
- 不照抄"按墙钟秒驱动的天气/水体重算"（Ashfolk `simulation.ts:644-648` 在暂停时仍按真实秒推进笔刷与任务）；本设计所有神力与天气只按 tick 推进，暂停即冻结。
- 不照抄 Powder Toy 的粒子级空气场规模到全图；它 612×384 像素 + 153×96 格并且 60 帧循环（`src/SimulationConfig.h:10-22`），而我们的环境预算是 0.30 ms。

### 2.2 `WeatherState` 与 13 种 `WeatherKind`

```rust
// wb_world::weather
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum WeatherKind { Clear, Cloudy, Overcast, Fog, Rain, Snow, Blizzard, Thunderstorm,
                       Gale, Drought, ColdWave, HeatWave, Sandstorm }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct WeatherState {
    pub kind: WeatherKind,      // 当前全球态
    pub left: u32,              // 距离下次重抽的 tick
    pub cloud: u8,              // 0..=255  目标值（缓动后的当前值）
    pub precip: u8,             // 0..=255
    pub storm: u8,              // 0..=255  雷暴强度
    pub fog: u8,                // 0..=255
    pub air_temp_c: i16,        // 相对季节基准的气温偏移（-30..=30 °C）
    pub wind_dir_deg: u16,      // 0..=359，风的去向
    pub wind_mps: u16,          // 0..=60 m/s
    pub aerosol: u16,           // 火山灰/黑尘（0..=255，每季衰减）
    pub manual: bool,           // 神力锁定（set_weather）
    pub seed_salt: u32,         // 本次天气的盐，供格级效果抽样
}
```

**天气定义表（`weather.ron` 默认值，均为 `[设计]`，量纲对齐 Ashfolk `content/weather.ts:31-122` 后按本作 4 m 格与 13 态扩展）**：

| kind | 中文 | cloud | precip | temp_c | wind_mult | sight_mult | moist/40t | snow/40t | fire_mult | 季节权重 春/夏/秋/冬 | 默认时长 tick |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| Clear | 晴 | 30 | 0 | +1 | 0.8 | 1.0 | −1 | 0 | 1.0 | 3/4/2.6/2.4 | 360 |
| Cloudy | 多云 | 128 | 0 | 0 | 1.0 | 0.95 | 0 | 0 | 0.9 | 2.4/2/2.4/2 | 300 |
| Overcast | 阴 | 235 | 0 | −1 | 1.1 | 0.9 | 0 | 0 | 0.85 | 1.2/0.6/1.6/1.8 | 240 |
| Fog | 雾 | 153 | 0 | −1 | 0.2 | 0.45 | +1 | 0 | 1.0 | 0.8/0.2/1.4/0.8 | 160 |
| Rain | 雨 | 242 | 190 | −2 | 1.3 | 0.8 | +14 | 0 | 0 | 2/1.1/2.2/0.4 | 300 |
| Snow | 雪 | 242 | 180 | −6 | 1.1 | 0.7 | +4 | +10 | 0 | 0.3/0/0.5/2.6 | 300 |
| Blizzard | 暴风雪 | 255 | 255 | −8 | 2.4 | 0.4 | +4 | +18 | 0 | 0/0/0.1/0.9 | 200 |
| Thunderstorm | 雷暴 | 255 | 255 | −3 | 2.0 | 0.65 | +18 | 0 | 0 | 0.6/1.2/0.5/0 | 240 |
| Gale | 大风 | 160 | 0 | −2 | 2.6 | 0.9 | −2 | 0 | 1.5 | 1.0/0.6/1.2/1.2 | 200 |
| HeatWave | 热浪 | 10 | 0 | +9 | 0.6 | 1.0 | −12 | 0 | 1.8 | 0.2/1.6/0.4/0 | 360 |
| ColdWave | 寒潮 | 153 | 0 | −12 | 1.4 | 0.9 | −6 | +4 | 0.6 | 0.6/0/0.8/1.6 | 360 |
| Drought | 干旱 | 25 | 0 | +4 | 0.7 | 1.0 | −18 | 0 | 2.2 | 0.5/1.8/0.6/0 | 1200 |
| Sandstorm | 沙尘暴 | 180 | 0 | +3 | 2.2 | 0.35 | −10 | 0 | 1.2 | 0.4/0.8/0.4/0 | 200 |

说明：`sight_mult` 为能见度乘数；`fire_mult` 只改火险（不影响 `base_spread` 常量）；`moist/40t` 为活跃块每 40 tick 的 `moist` 增减（0–255 刻度，参考 04 的 `moist` 量纲与 Ashfolk `drought` 公式）；`snow/40t` 为雪位增量（见 2.5）。季节权重只决定全局态抽取的概率，不对地形做空间差异化；空间差异由 `WeatherCell` 负责。

```ron
// assets/weather.ron 片段
Weather(
  id: "thunderstorm", name: "雷暴",
  cloud: 255, precip: 255, temp_c: -3, wind_mult: 2.0, sight_mult: 0.65,
  moist_per_40t: 18, snow_per_40t: 0, fire_mult: 0,
  lightning_per_min: 90,           // 期望雷击次数/1000 tick，按 storm 线性缩放
  season_odds: [0.6, 1.2, 0.5, 0.0],
  duration_ticks: (120, 360),
  ease: 12,                        // 每 8 tick 向目标靠拢的千分比步长
)
```

### 2.3 天气生成模型

#### A. 全球态：季节权重 + 一阶马尔可夫 + 整数缓动

- 初始态：`stream(seed, WEATHER, 0, 0, 0)` 按第 0 季权重抽 `kind`；`left = lerp(duration_ticks)`。
- 到期重抽：候选中排除当前 `kind`（除非只有一种非零权重）；权重 `w_j = season_odds[kind_j][season]`（千分比整数）；用 `stream(seed, WEATHER, 0, tick, 1)` 抽 0..Σw 的整数。
- 缓动：每 8 tick 一步（与天气体同频），`x += clamp(target − x, −k, k)`，`k = max(1, |target − x| × ease / 1000)`（整数，无浮点）；升快降慢可对 `precip` 单独取 `ease_up = 2× ease_down`，对应 Ashfolk 的 0.6/1.2 因子（`weather.ts:79-85`）。缓动保证"雨停不是瞬间"。
- 雷暴雷击：当 `storm > 128`，维护 `lightning_cd: u32`（tick），每 tick 减 1；归零时 `lightning_cd += (25 + stream()%70) × 1000 / (storm × frequency_permille)`，发一次 `strike_natural_lightning()`（换算自 Ashfolk 的 `(2.5 + rand*7/storm)/frequency` 秒公式，`weather.ts:203-222`）。
- 风：`wind_dir_deg` 由 `hash(world_seed, "wind")` 初始化（沿用 04 §2.4 的固定主风向），每季在 ±30° 内游走（`stream(seed, WEATHER, 0, season_tick, 2)`）；`wind_mps = clamp(base(8) × wind_mult × gust, 0, 60)`，`gust = 850 + 300×sin_scaled(tick)`（千分比，参考 Ashfolk `gust = windFactor*(0.85+0.3*sin(day*40))`）。

为什么不用二阶马尔可夫/压力场：全局态只回答"现在大致什么天"，空间与锋面交给 `WeatherCell`。一阶 + 季节权重足以产生"春雨、夏雷暴、冬雪"的节律，且参数全在 RON。

#### B. 局部天气体 `WeatherCell`

```rust
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct WeatherCell {
    pub id: WeatherId, pub kind: WeatherKind,
    pub cx: i32, pub cy: i32,      // 中心（格，可停在格中心）
    pub r: u16,                    // 半径（格），4..=96
    pub intensity: u8,             // 0..=255
    pub age: u32, pub ttl: u32,
    pub vx: i16, pub vy: i16,      // 每 8 tick 位移的 1/16 格定点
    pub source: WeatherSource,     // Natural | Power { power: PowerId, seq: u64 }
    pub salt: u32,                 // 生成时从 stream 取，格级效果抽样用
}
```

- 自然生成（每 40 tick 一次判定）：概率由全局态给出——雨/雪/雷暴/暴风雪/雾/沙尘暴 20%，晴/多云/阴 5%，热浪/寒潮/干旱 2%。候选中心用 `stream(seed, WEATHER, 0, tick, 3)` 采样，约束：降水类要求 `water > 0 || moist ≥ 110`（海面或湿润陆地，保证"云从水汽来"），干旱/热浪/寒潮要求内陆且 `dist_coast ≥ 8`；校验失败重试 ≤ 4 次（参考 Ashfolk 自然雷击 6 次重试，`powers/lightning.ts:20-26,69-87`）。`r` 由 `kind` 在范围内按流抽取：降水类 16–64 格，雾 12–32，干旱 96–192，热浪/寒潮 48–128，沙尘暴 24–64。`ttl` 取 300–1200 tick（干旱可到 2400）。
- 平流（每 8 tick）：`move = round(wind_vec(cell)/4)` → 16 分之一格；`cx += (fx + vx) >> 4` 类定点累加；若越界或进入 `water==0 && moist<20` 的旱地，降水类 `intensity` 每次 −4，降到 ≤ 24 则提前消亡；反向，覆盖海面的 `Drought/HeatWave` 减半强度。风大致沿 04 的主风向，因此天气体在 1024² 上 1 季（100 tick = 12.5 次平流）能走约 5–30 格（`[设计]` 偏慢，便于玩家看见和干预；可在 `weather.ron` 调 `advect_scale`）。
- 神力生成：`PowerOp` 的 rain/snow/heatwave/coldwave/fog/drought/sandstorm 各自生成一个 `source=Power` 的 `WeatherCell`，半径来自 `powers.ron`（默认 16–64 格），`ttl` 来自参数。`intensity` 直接来自 `strength`。
- 与全局态的关系：格级效果取"全局态强度 × 0.35 + 覆盖天气体强度"的较大者决定（`[设计]`）；全局雨时全图有弱雨，天气体处是暴雨。

#### C. 可选 L2 粗格压力场（默认关闭）

当 `weather.ron` 里 `pressure_field = true` 时，启用 1/4 分辨率粗格（1024² → 256×256 = 65,536 格；与 SoL 的 256² 气候格同量级）：每粗格 4 字节 `{ cloud:u8, precip:u8, wind:u8, temp_off:i8 }`，共 256 KiB；每 40 tick 做一次平流 + 扩散（Julia/半拉格朗日可在固定整数近似下确定性实现），再双线性采样到格。**默认关闭**，只在"锋面/雨带演出"需要时打开；开与关必须进 `data_hash`，同种子不同开关不得互读存档。

### 2.4 影响范围与持续时间参数（汇总）

| 参数 | 晴/多云/阴 | 雾 | 雨/雪 | 雷暴/暴风雪 | 风/沙尘暴 | 热浪/寒潮 | 干旱 |
|---|---|---|---|---|---|---|---|
| 全球态持续 tick | 240–360 | 160 | 300 | 200–240 | 200 | 360 | 1200 |
| 局部体半径（格） | — | 12–32 | 16–64 | 24–64 | 24–64 | 48–128 | 96–192 |
| 局部体 ttl（tick） | — | 160–480 | 300–900 | 240–600 | 160–480 | 480–1200 | 1200–2400 |
| 覆盖块效果频率 | 40 tick | 10 tick | 10 tick | 10 tick | 10 tick | 40 tick | 40 tick |
| 衰减 | — | 无 | 降水类离开湿地下调 | 同左 | 同左 | 近海减半 | 下雨即降 |

**单块效果公式**（块内每格，活跃块每 10 tick、半活跃 40 tick）：

```text
d = chebyshev(cell, weather_cell.center)             // 或欧氏距离（取整）
falloff = max(0, 256 − 256·d² / r²) / 256             // 1 − (d/r)²，参考 Ashfolk weatherFalloff
w = intensity × falloff / 256
moist' = clamp(moist + (Δmoist × w × ticks/40), 0, 255)
snow'  = clamp(snow  + (Δsnow  × w × ticks/40), 0, 3)   // 仅当 temp ≤ 0；否则按融化率
```

### 2.5 对地形/植被/生物/文明/火/移动的影响规则

| 对象 | 规则 | 锚点/备注 |
|---|---|---|
| 地形·湿度 | 降水按 `moist/40t` 加；干旱/热浪按负值减；蒸发在晴/热浪时 −1~−12 | 只改 `moist` 动态值，不改 03 的 `shadow` 与 `base_moist`（04 §2.2 语义） |
| 地形·积雪 | `state` 位 4–5：0 无 / 1 薄(≤1 cm) / 2 压实 / 3 深；`temp > 0` 每 40 tick 融 1 级（升温再快 1 级） | 雪率参考 Ashfolk `SNOW_CAPACITY=1.2`、`ETERNAL_SNOW_COVER=0.45`（`surface.ts:12-13`） |
| 植被 | 生长乘子 `sun = 1 − cloud/512`（阴天减光合）；雪位 ≥2 时 `veg` 不增；干旱连续 2 季触发 04 §5.2 退化链 | 04 §5.1 的 `tf` 只看 `temp`；这里把 `sun` 并入 `mf` 旁乘子（WX-20） |
| 生物 | `Cue::Weather(kind)`：雨→`weatherwise` 避雨；雪/寒潮→趋 shelter/camp（新增意图，WX-25）；雾/暴风雪→`sight_cells × sight_mult`；雷暴→听觉范围 ×0.7（雨声掩盖）；风→空中层漂移 | 05 §2.1（`:86` 夜视）、§3.2（`:174` 避雨）；04 §2.4 风场"三件事"之一就是听觉偏置 |
| 文明 | 农田：雨/适宜温度→生长 ×1.1；干旱/寒潮/热浪→减产（进 08 粮食分配 `short`）；风暴/暴风雪：海上船只每 40 tick 有 `intensity/2000` 概率受损；雾：商路到达延迟 +20% | 08 §3 `short > 0` 只推饥荒计数（`:113`）；08 §6 商路 |
| 火 | `precip ≥ 96` 时燃烧格每 tick 按 `rain_extinguish(0.5) × precip/255` 扑灭且 `moist += 40`（04 §4.4）；`fire_mult` 乘以点火与蔓延概率；雪位 ≥1 阻断引燃 | 04 §4.2–4.4；Ashfolk `SNOW_BLOCKING_IGNITION=0.3`（`fire.ts:26,108`） |
| 移动 | 雪位 2→陆行速度 ×0.85，雪位 3→×0.7；`Gale`/`Sandstorm` 对 `Air`/`Sky` 层施加 `wind` 漂移；洪水（灾害）由 `flags.FLOOD` 拦截地面通行 | 09 通行代价；草案 02 `Layer{Air,Sky}` |
| 渲染/观测 | `weather_snapshot` 只读：云量调光、季节色、粒子（L7，GPU 粒子，绝对时间直算） | 草案 10 §1（L7）、§5.2、§5.5；不消耗模拟随机 |

### 2.6 与气候模拟的耦合频率与 LOD

| 耦合边 | 方向 | 频率 | 说明 |
|---|---|---|---|
| 季节 → 天气权重 | 04→weather | 每 100 tick（季切） | 只读 `season(tick)` 查表；不改 04 的 `season_offset(tick)` |
| 天气 → 温度 | weather→04 | 每 8 tick 缓存一个全局 `air_temp_c` | 04 §2.1 `temp_at` 叠加项之一（`base_temp + season_offset + heat + air_temp_c`，WX-12） |
| 天气 → 湿度 | weather→04 | 活跃块 10 tick / 半活跃 40 tick / 休眠块不写 | 休眠块在激活时用闭式积分（下式）补算，或由 `WeatherCell` 覆盖将其唤醒 |
| 天气 → 火蔓延 | weather→04 | 每 tick 读 `wind_sample(cell)` 缓存 | 风样本按块缓存，每 8 tick 刷新 |
| 火山灰 → 全球气温 | hazard→weather | 事件驱动 + 每季衰减 | `WeatherState.aerosol += n`；`air_temp_c` 减 `aerosol/64`；参考 Gaia Maker `aerosol`（`tile_event.rs:85-101`）与 `volcanic_eruption_aerosol=0.0005`（`assets/planet.params.ron:376-378`） |
| 干旱 → 群系退化 | weather→04 §5.2 | 连续 2 季 | 沿用 04 迟滞链，不另写阈值 |

**休眠块闭式积分（半活跃 40 tick 也适用）**：对某格在 `[t0, t1]` 内只考虑当前天气体强度恒定段（天气体每 8 tick 变化，积分点取整到 8 的倍数）：
```text
k = ticks / 40
moist(t1) = clamp(moist(t0) + round(Δmoist × w̄ × k), 0, 255)       // w̄ 为该格在区间中点的 falloff×intensity/256
snow(t1)  = clamp(snow(t0) + round(Δsnow × w̄ × k), 0, 3)            // 饱和用 clamp，保证与步进在端点一致（可测）
```
说明：`clamp(线性)` 与逐 tick `clamp(累加)` 在单调段完全一致；只在跨 0/255 饱和时因取整产生 ≤1 的误差——这与草案 13 §4.2"只允许可解释离散化误差"一致，验收用 ±1 容差（T-WX-06）。

**预算**（在 13 §2 的 0.30 ms environment 内切分，`[设计]`，需 bench 验证）：

| 子项 | P95 预算 | 做法 |
|---|---:|---|
| 全局天气态推进 + 缓动 | 0.01 ms | O(1) 整数 |
| 天气体平流（≤24） | 0.02 ms | 定点加减 |
| 活跃块格级效果（天气） | 0.08 ms | 仅遍历被覆盖块 + 10/40 tick 分频；每格取覆盖天气体中强度最大者 |
| 天气快照/差量 | 0.02 ms | 只在快照里带 `WeatherState` + ≤24 条 |
| 合计 | ≤ 0.13 ms | 超过则先降 `MAX_WEATHER_CELLS` 或增大效果周期，不改语义 |

### 2.7 天气状态机

```text
                     ┌──────────────────────── 全球天气态（WeatherState）────────────────────────┐
                     │                                                                           │
        ┌────────┐   │  season_odds 抽样（到期时）                                                │
        │ Clear  │◀──┼── Clear ◀── Cloudy ◀── Overcast ──▶ Rain ──▶ Thunderstorm               │
        └───┬────┘   │      ▲                   │               │        │                        │
            │        │      └── Fog ◀───────────┘               ▼        ▼                        │
            ▼        │  Snow ◀── Blizzard   Gale ◀── Sandstorm  HeatWave / ColdWave / Drought    │
        ┌────────┐   │      ▲                                               │                    │
        │ Clear  │   │      └────────── 下一季重新加权 ◀────────────────────┘                    │
        └────────┘   └───────────────────────────────────────────────────────────────────────────┘
                                     │ 每 40 tick 按全局态概率生成/维护
                                     ▼
   ┌──────────────┐  每8tick平流   ┌──────────────┐  ttl=0/强度耗尽   ┌──────────────┐
   │ SpawnPending │ ─────────────▶ │   Active     │ ───────────────▶ │   Expired    │
   │ (候选重试≤4) │                │ (覆盖块生效)  │                  │ (移除并计数)  │
   └──────┬───────┘                └──────┬───────┘                  └──────────────┘
          │ 重试失败/上限满                  │ 神力锁定 manual=true
          ▼                                ▼
     ┌─────────┐                    ┌─────────────────┐   set_weather(automatic)
     │ Dropped │                    │ ManualHold      │ ───────────────────────▶ Clear/重抽
     └─────────┘                    └─────────────────┘
```

### 2.8 关键伪代码

```rust
// wb_world::weather —— 阶段首串行（同 Tick 内确定性）
pub fn weather_step(w: &mut World) {
    let tick = w.tick;
    let dt = 8u32;
    // 1) 到期重抽（整数权重抽样，禁浮点随机）
    if w.weather.left <= dt && !w.weather.manual {
        let rng = stream(w.seed, sys::WEATHER, 0, tick, 1);
        let (kind, dur) = pick_seasonal(w.weather.kind, w.season(tick), rng, &w.data.weather);
        w.weather.kind = kind;
        w.weather.left = dur;
        w.facts.push(Fact::WeatherChanged { kind, tick });
    } else if !w.weather.manual { w.weather.left = w.weather.left.saturating_sub(dt); }

    // 2) 整数缓动（无浮点）
    let def = &w.data.weather[w.weather.kind];
    ease_u8(&mut w.weather.cloud,  def.cloud,  def.ease);
    ease_u8(&mut w.weather.precip, def.precip, if def.precip > w.weather.precip { def.ease / 2 } else { def.ease });
    ease_u8(&mut w.weather.storm,  def.storm,  def.ease);
    ease_u8(&mut w.weather.fog,    def.fog,    def.ease);
    ease_i16(&mut w.weather.air_temp_c, def.temp_c + (-(w.weather.aerosol as i16) / 64), def.ease);

    // 3) 雷暴雷击（倒计时→发事件，不锚镜头）
    if w.weather.storm > 128 {
        w.weather.lightning_cd = w.weather.lightning_cd.saturating_sub(dt);
        while w.weather.lightning_cd == 0 {
            let r = stream(w.seed, sys::WEATHER, 0, tick, 4);
            w.weather.lightning_cd += (25 + r.below(70)) * 1000 / (w.weather.storm as u32 * w.data.storm_freq_permille);
            w.pending_lightning.push(NaturalBolt::sample_from_active_storm(w, tick)); // 选 storm 覆盖块内的旱地
        }
    }

    // 4) 自然天气体生成（每 40 tick）
    if tick.0 % 40 == 0 && w.weather_cells.len() < MAX_WEATHER_CELLS / 2 + 4 {
        try_spawn_natural_cell(w, tick);
    }
    // 5) 平流（8 tick）
    advect_weather_cells(w, dt);
    // 6) 老化/消亡
    w.weather_cells.retain(|c| { c.age += dt; c.age < c.ttl && c.intensity > 24 });
}
```

```rust
// 块级应用（活跃块 10 tick；半活跃 40 tick；由 chunk 活动表调度，遍历顺序 = chunk_index 升序）
pub fn apply_weather_chunk(w: &mut World, ci: u32, ticks: u32) {
    let Some(cells) = w.weather_cells_overlapping(ci) else { return; }; // 预先按块索引，O(#cells)
    let def_g = &w.data.weather[w.weather.kind];
    for li in 0..1024 {
        let cell = chunk_cell(ci, li);
        // 取覆盖天气体中 w 最大者（平局取 id 小者）
        let (kind, wgt) = strongest_cover(cells, cell);
        let dmoist = (def_g.moist_per_40t * 90 + def(kind).moist_per_40t * 410) * wgt / 1000; // 全局:局部 = 0.35:1（示意权重）
        if dmoist != 0 {
            let m = w.chunk_mut(ci).moist[li] as i32;
            w.chunk_mut(ci).moist[li] = (m + dmoist * ticks as i32 / 40).clamp(0, 255) as u8;
        }
        apply_snow(w, ci, li, kind, wgt, ticks); // 写 state 位 4–5；temp>0 走融化
        if kind == WeatherKind::Thunderstorm && wgt > 96 { queue_bolts(w, cell, wgt); }
    }
}
```

### 2.9 验收测试（天气）

| 编号 | 组 | 构造 | 断言 |
|---|---|---|---|
| T-WX-01 | 触发 | 种子 3271，1024²，各季各跑 1 年 | 每季主天气分布符合 `season_odds`（冬雪占比 > 春雪；夏热浪/雷暴 > 冬）；同种子两次运行 `world_hash` 相同 |
| T-WX-02 | 阻止 | 雷暴 `storm=200` 时把 `weather.manual=true` 且 `kind=Clear` | 无自然雷击、无天气体生成；`WeatherChanged` 不出现 |
| T-WX-03 | 迟到 | 雨 `precip=190` 覆盖燃烧格 | 燃烧格扑灭概率统计 ≈ `0.5×precip/255`（±20%），`moist` 立即 +40 再按 40t 继续增加 |
| T-WX-04 | 触发 | 晴 Vs 热浪对同一草地 1 年 | 热浪下 `moist` 低 ≥30、火蔓延概率高 ≥1.5×、植被 `veg` 净减少 |
| T-WX-05 | 阻止 | 雪位=2 的针叶林点火 | 引燃被阻断（4.4 节 `snow_block`）；雪位融到 0 后恢复可点燃 |
| T-WX-06 | 一致性 | 同一世界一半块活跃、一半休眠 400 tick 后对照全精算 | `moist` 差 ≤1、`snow` 相等；`world_hash` 与"全程精算"一致（或记录容差并说明） |
| T-WX-07 | 去镜头依赖 | 同种子同命令，两次运行分别把相机放在地图两端 | 自然雷击落点、天气体坐标、`world_hash` 完全相同（专抓 Ashfolk `viewFocus` 坑） |
| T-WX-08 | 预算 | 1024²、24 个天气体、2000 人、100× | 天气子项 P95 ≤ 0.13 ms；环境阶段 P95 ≤ 0.30 ms（13 §2） |

### 2.10 证据锚点与反例

- 全局 9 态天气、季节权重、缓动、雷暴倒计时：`repos/01-ashfolk/src/simulation/nature/weather.ts:45-67,147-222`；`src/content/weather.ts:31-122`；`reports/01-ashfolk/REPORT.md:162`。
- 干旱公式 `drought = clamp(0.42 + 0.35×summer − 0.7×precip + heat×0.35, 0, 1)`：`repos/01-ashfolk/src/simulation/nature/environment.ts:28-33`（本设计采用其"季节 + 降水 + 热浪"三因子思想，量纲改到 `moist/40t`）。
- 粗格空气场（1/4 分辨率）：`repos/20-powder-toy/src/SimulationConfig.h:10-41`；`src/simulation/Air.cpp`（3×3 高斯核、散度/梯度/涡量）；`reports/20-powder-toy/SUMMARY.md` 五大精华 1。
- 连续气候的代价/反例：`reports/05-stella-dei/SUMMARY.md`（分块并行写竞争、O(N) 最近点、107 处 TODO）；`repos/05-stella-dei/src/simulation/planet.zig:716-1184`。
- 256² 气候格 + 双线性 + 4.3 °C/km：`repos/04-songs-of-foss/sote/game/climate/utils.lua:168-171`；`reports/04-songs-of-foss/REPORT.md:227-233`。
- 雷击/镜头耦合反例：`repos/01-ashfolk/src/simulation/simulation.ts:820-852`；`src/simulation/powers/lightning.ts:69-87`。

---

## 3. 自然灾害系统

### 3.1 统一灾害实例模型

```rust
// wb_world::hazard
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum HazardKind { Earthquake, Tsunami, Flood, Volcano, Tornado, Hurricane, Meteor,
                      Plague, Locust, Avalanche, Landslide, Drought, Blight /* 预留 */ }

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HazardPhase { Pending, Warning, Active, Waning, Recover, Done, Cancelled }

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Hazard {
    pub id: HazardId,
    pub kind: HazardKind,
    pub phase: HazardPhase,
    pub cell: Cell,          // 中心/震中/落点
    pub radius: u16,         // 格
    pub age: u32,            // 自 spawn 起的 tick
    pub ttl: u32,            // 总数（0 = 由状态机决定）
    pub seq: u32,            // 阶段内步数
    pub strength: u16,       // 0..=1000（震级/强度/威力 归一）
    pub origin: HazardOrigin,// Natural | Power{power, seq} | Chain{parent}
    pub salt: u32,           // 生成时取样，供格级随机
    pub data: HazardData,    // 变体：Quake{m,..}/Volcano{..}/Tornado{path: SmallVec<[i16;64]>,..}/...
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Hazards {
    pub list: Vec<Hazard>,                 // 按 HazardId 升序；活跃数 ≤ MAX_HAZARDS
    pub flood: BTreeMap<Cell, FloodCell>,  // { depth_dm: u8, ttl: u16, source: HazardId }
    pub lava:  BTreeMap<Cell, LavaCell>,   // { heat: u8 (0..=255), owner: HazardId }
    pub zone_seq: u32,                     // 危险区变更序号（供 Cue 差量）
}
```

| 字段 | 类型 | 语义/约束 |
|---|---|---|
| `id` | `HazardId(u64)` | 单调、稳定、进 `world_hash` 与存档；永不因填洞变化 |
| `phase` | `HazardPhase` | 只有 `Active` 才施加持续效果；`Warning` 只发 `Cue::Hazard`（可提前撤离） |
| `cell`/`radius` | `Cell`/`u16` | 预警/撤离半径与效果半径分离：`cue_r = radius × cue_scale`（见各灾害） |
| `strength` | `u16` 千分比 | 统一强度刻度，避免每类各写一套 `magnitude` 单位 |
| `data` | `HazardData` | 枚举变体，`serde` 标签序列化；只存必要运行态（如龙卷风预生成路径、火山舌进度） |
| `flood`/`lava` | 稀疏 `BTreeMap<Cell, _>` | 每格 2–4 字节，仅在受灾格分配；`BTreeMap` 保证遍历顺序确定（草案 12 §2 硬规则 2） |
| `zone_seq` | `u32` | 变化即触发环境阶段重发 `Cue::Hazard` |

**生命周期状态机（所有灾害通用）**：

```text
                spawn
                  │
                  ▼
   ┌───────────┐  前置条件失败/被神力消除   ┌───────────┐
   │  Pending  │ ─────────────────────────▶ │ Cancelled │
   │ (延迟/落体)│                            └───────────┘
   └─────┬─────┘
         │ 抵达 at_tick（进入 Warning）
         ▼
   ┌───────────┐  警告期结束/瞬时生效   ┌───────────┐  效果耗尽/条件满足   ┌───────────┐
   │  Warning  │ ─────────────────────▶ │  Active   │ ─────────────────▶ │  Waning   │
   │ 发Cue::Hazard│                       │ 每tick结算 │                      │ 停止生成新格 │
   └─────┬─────┘                        └─────┬─────┘                      └─────┬─────┘
         │ 被撤销/取消                         │ 被神力/天气提前终止                │ 残留清完
         ▼                                    ▼                                  ▼
   ┌───────────┐                        ┌───────────┐  恢复计时（recover_ticks）  ┌───────────┐
   │ Cancelled │                        │  Recover  │ ──────────────────────────▶│   Done    │
   └───────────┘                        │ 后处理(肥沃/ │                            │ 从 list 移除│
                                        │ 盐碱/清残火) │                            └───────────┘
                                        └───────────┘
```

**瞬时灾害**（地震、陨石撞击、闪电）退化为：`Warning(1 tick) → Active(1 tick) → Recover → Done`；`Active` 的副作用在同一个 tick 内以一次 `WorldMap::edit` 批 + 一次伤害/事件提交完成。

**谁触发**：`HazardOrigin::Natural`（天气/季节/概率；每 400 tick 的一次自然检定用 `stream(seed, HAZARD, 0, year_tick, salt)`）、`Power`（神力）、`Chain`（前一个灾害的下游，如地震→海啸/滑坡、陨石→火、干旱→蝗灾、海啸→洪水）。

**进入与退出的纪律**：
- 进入 `Active` 时：`wake()` 覆盖到的所有块（置 `active=true`、`last_tick=tick`），确保它们立刻精算（草案 13 §4.1 "接触危险"规则）。
- `Recover`：只做后处理（土地肥力、残留火/水清理、`Fact::HazardEnded`）；不做新伤害。
- 每个 `Hazard` 结束写 `Fact::HazardEnded { id, kind, affected_cells, deaths }`（`affected_cells` 用于 01 §2.6 的"实际影响数量"与 14 的验收）。

### 3.2 野火（04 火模型的天气/坡度/余烬增量）

04 已有完整火模型：燃料 `fuel = biome.fuel × veg/255 × (1 − moist×0.7/255)`、`BTreeMap<Cell, Burn>` 稀疏表、8 邻传播、斜角规则、留种恢复（`04 §4.1–4.5`）。本章**不重写**，只加四个增量，且每项默认值为 0/1 时精确退化为现行公式：

| 增量 | 公式/参数 | 依据 |
|---|---|---|
| 风向量 | `relative_dir(cell, nb, wind_sample(cell))` 取 `Downwind 3.0 / Crosswind 1.0 / Upwind 0.3`，乘在概率上（04 §4.3 已有）；新增 `Gale`/`Sandstorm` 时 `wind_f` 再 ×1.3 | 04 §4.3 `:218-220`；Ashfolk 风因子 `exp(strength×1.6×influence×alignment)`（`fire.ts:177-194`） |
| 坡度 | `slope_f = clamp(1 + slope_k × (elev(nb) − elev(cell)) / 10, 400, 3000) / 1000`，`slope_k` 默认 0.6（上坡加速、下坡减速） | Ashfolk `slopeFactor = clamp(exp(1.5×slopeInfluence×rise), 0.4, 3)`（`reports/01-ashfolk/REPORT.md:178`） |
| 积雪/干旱 | `snow ≥ 1 → 不引燃`；`fire_mult(kind)` 与 `drought` 乘在 `p` 上；`rain_extinguish` 改由 `precip` 缩放 | 04 §4.4；`surface.ts:12-13`；`fire.ts:26,108` |
| 余烬抛射（spotting） | 燃烧格满足 `veg ≥ 128 && intensity ≥ 0.55 && wind_mps ≥ 6` 时每 tick 以 `0.0005 × intensity × wind_mps` 概率抛一枚 `Ember`；落点由 `stream(seed, HAZARD, burn_cell, tick, 7)` 在顺风 ±25°、4–24 格环带内采样；落地 35% 概率 `ignite(0.35)`，否则 `add_heat` | Ashfolk `EMBER_DRAG=0.35, speed 14–40×(0.4+wind), 60% glowing → ignite(0.35)`（`reports/01-ashfolk/REPORT.md:179`） |

**火蔓延概率（增量版，千分比整数）**：
```text
p_permille = base_spread(80) × (f/255)^1.5 × wind_f × slope_f × (1 − moist/255) × (1 − grazed/512) × fire_mult_drought × snow_block
```
`base_spread` 仍读 `climate.ron`（04 §10.1 `base_spread: 0.08`）。`f/255` 的 1.5 次幂用查表（256 项 `u16` 预表，启动时计算，禁运行期浮点）。

**与参考项目的对照（CA 规则表）**：Powder Toy 的点燃是 `rng.chance(Flammable + pv×10, 1000)`（`FIRE.cpp:304-317`，压力加速；着火 `FIRE` 寿命 180–259）、热传导按 `HeatConduct/250`；Sandspiel 用 4 字节单元的 `ra`（年龄/能量）＋`rb`（倒计时）表驱动：`Wood rb=90`、`Plant rb=20`、`Fire ra` 每步 −(2+rand)（`species.rs:591-630,680-800`），风由 GPU 流体场按物种阈值吹动（`lib.rs:352-432`，按物种阈值表：火 5 / 尘 10 / 沙 30 / 水 40 / 木石 70）。本作**不引入逐格热场**（04 用直接概率门）；若未来实测火锋过圆，再升级为 Ashfolk 式受热格（`HEAT_RETENTION=0.99`、阈值 `0.3×ignitionMultiplier×moistureResistance/flammability`，`fire.ts:355-401`）——列为可选优化而非默认。

**恢复**：沿用 04 §4.5（留种率 `seed_bank`，失败降级 `degrade_to`，6 格内成熟林每季 10% 风媒补种）；新增 `disturb(cell, DisturbCause::Fire | Flood | Lava | Crater | Landslide | Ash)` 统一入口（WX-15）。

### 3.3 洪水与海啸

**洪水（Flood）**——可逆的临时地表积水，**不改 `Chunk.water` 基准**（04 §3.1 的丰水基准与季节系数保持权威）：

- 触发：① 河溢流：活跃块的累计降水 `rain_acc += precip`（每 40 tick 衰减 25%），当 `rain_acc ≥ 阈值(默认 2400)` 且邻接 `flow_dir` 流量等级 ≥ 3 的河格，在其下游低洼格生成 `Flood` 灾害；② 神力 `PowerOp::Flood`；③ 海啸 or 飓风的风暴潮；④ 陨石堵河后 `rehydro` 形成新湖（03 §7.4）→ 溢出（可选链）。
- 传播（元胞自动机，每 tick；只在 `flags bit7 FLOOD` 或新淹没格上）：对 `flood` 表每格（`BTreeMap` 升序），取 4 邻，若 `h_self = elev + water + depth > h_nb = elev_nb + water_nb + depth_nb`，则 `flow = min(depth_self − 1, (h_self − h_nb + 1) / 2)` 转移；单格每 tick 上限 8 dm；总格数上限 4096，超过则增大 `ttl` 不再扩张。
- 淹没等级与影响：`depth 1–3 dm` 可涉水（陆行速度 ×0.5）；`≥ 4 dm` 地面层不可通行（`flags.FLOOD` 拦截 09）；`≥ 8 dm` 每 40 tick 对格内个体 `health − 4` 并记录 `DeathCause::Environment(Disaster::Flood)`；建筑 `durability − depth×2 / 40t`；作物 `veg=0`；在 `depth ≥ 4` 格的货物走 `custody`（漂移/损毁，进 `Consumed` 与记录）。
- 退水与恢复：无新源时每 8 tick `depth −= 1`；归零清 `flags.FLOOD`、`moist += 40`（上限）、`state.ground_mod = 3`（淤积沃土，1 季后回 0）；被淹地块 `recover` 重算。

**海啸（Tsunami）**——波前 BFS 扩张 + 岸线上溯：

- 触发：地震 `M ≥ 7` 且震中 8 邻内有 `water ≥ 8 dm` 的海格；或神力 `PowerOp::Tsunami`（须选海域或海岸）。
- 参数：`H0 = 8 × (M − 6) dm`（震级 7 → 8 dm，9 → 24 dm；神力按 `strength` 给 8–48 dm）；深水衰减 `H(r) = H0 × 8/dm × min(1, 8/depth) × exp_approx(−r/80)`（整数定点查表）；波前每 tick 在 **水格** 四邻 BFS 扩张 1 格（速度 1 格/tick = 40 m/s，游戏化压缩）；`ttl = 2 × 最大传播距离`（上限 600 tick）。
- 上岸：每个到达的岸（陆）格，若 `elev ≤ H`，对陆侧 `run_up = H / 8` 格范围做 BFS（仅 `elev ≤ H` 的格）写入 `Flood{ depth = H × (1 − 距岸比例) }`，并立刻对沿海建筑 `durability − 4×H`、个体击倒/冲走（`Location::Cell → Ground` 货物流失 + `Health` 扣减）；事件 `Fact::TsunamiReached { cell, height }`。
- 退潮：波前后写入的 `Flood` 依 3.3 的退水规则自动排干。
- 恢复：沿海建筑重建工单（07）；`ground_mod = 3` 淤积；`resource` 盐碱化（可选：农田减产一季）。

| 参数 | 洪水 | 海啸 |
|---|---|---|
| 触发 | 河溢/神力/海啸/风暴潮 | 震级≥7 近海 / 神力 |
| 初始范围 | 河岸低洼 ≤ 64 格 | 震中 `r=2` 起，水格 BFS 至岸线 |
| 速度 | 1 格/tick（扩散） | 1 格/tick（水格）/ 上岸 1 格/2 tick |
| 深度范围 | 1–32 dm | 4–48 dm |
| 持续 | 40–400 tick（源停后每 8tick −1dm） | 波前 ≤600 tick；退水同洪水 |
| 预算 | 每 tick ≤ 2048 格 | 每 tick ≤ 2048 格 + 上岸批 |
| 恢复 | 排干、`moist+40`、淤积沃土 1 季 | 同左 + 建筑重建 + 盐碱一季 |

### 3.4 火山与熔岩

- **状态机（以 tick 计，换算自 Ashfolk 秒制 ×10）**：
```text
   Dormant ──Power/Doom/自然喷发──▶ Swell (60t, smoothstep 抬锥 + 落石伤建筑)
        ▲                                 │
        │                                 ▼
   Spent ◀── lava 清空且 age≥喷发结束 ── Cooling (400t，热按格哈希错相冷却)
                                           ▲
                                           │ 喷发期结束
   Erupting (200 + 500×strength(t)  ; 2–6 条熔岩舌推进 + 火山弹 + 落灰) ──┘
```
- **抬锥**：`WorldMap::edit` 批 `RaiseBy`，落差 `= r × PEAK_SHARE(0.55) × Δsmoothstep(0,60,age)`，剖面 `coneProfile`（火山口 `CRATER_SHARE 0.2`、`CRATER_LAVA_SHARE 0.85`、`RIM_SHARE 1.15`；参考 `terrain-editing.ts:115-134`、`volcanoes.ts:9-45`）。
- **熔岩舌**：喷发起始 `plan_tongues` 选 2–6 条（`lerp(2,6,strength)`），起点在 `crater_r × 1.15` 环上、角度均分±抖动（`TONGUE_JITTER 0.35`）；每条沿 **8 邻最陡下降** `nextLavaCell`：`slope = (elev_n − elev_c)/dist`，若最小 `slope > POOLING_RISE(15 dm)` 则停；遇水即停并记录 `quenched`（冷却成岩，释放蒸汽）；`tongueReach = radius × lerp(1.4, 3.4, strength)`；舌推进速度 `= reach / (erupt_ticks × 0.75)`；每推进一格以 `WIDENING_CHANCE 0.6` 向两侧等高邻格加宽。
- **覆盖**：进熔岩格的格 `lava[cell] = 255`、`veg=0`、`tree=0`、`state.snow=0`、`ground_mod=2`（玄武岩，冷却后保留一段）；灼伤半径 `cell_size×1.5` 内建筑受损、`cell_size` 内个体死亡（`DeathCause::Environment(Disaster::Lava)`）；四邻 `heat += LAVA_HEAT`。
- **冷却**：喷发结束后每 tick 对每条熔岩：`rate = (1 − 0.3 + 0.6×hash01(cell, COOLING_SALT)) / 400`，`heat −= rate×255`；≤0 则移除（格保留 `ground_mod=2`）。
- **落灰**：喷发起始半径 `1.45×r` 内陆地按 `depth = 1 − smoothstep(0.8r, 1.45r, d)`，`hash01(col,row,ASH_SALT) < depth` 的格 `ground_mod = 1`（火山灰沃土）、`veg=0`、`tree=0`、`moist=0`；火山灰在 2 季后回 0（随植被再生检查），期间 `veg` 再生 ×1.5（对照 Ashfolk "cools into fertile ash"，`content/powers.ts:425-441`；Gaia Maker 火山使 `biome=Rock` 且加 `aerosol/CO2`，`geological_event.rs:41-92`）。
- **火山弹**：每 tick `budget += 0.16 × (0.5 + strength)`（Ashfolk 1.6/s × 0.1），取整发射，落点环带 `0.5r–2.2r`，落点 `ignite(0.6)+add_heat`。
- **自然喷发**：每 400 tick 检定一次 `p = 4/1000`（参考 Gaia `volcanic_eruption_prob: 0.004`，`assets/planet.params.ron:372`），只在 `biome == Volcano` 的格；`strength` 0.2–1.0。
- **全球耦合**：喷发期每季 `WeatherState.aerosol += 12`（上限 255），每季 −8；`air_temp_c −= aerosol/64`（火山冬天；`[设计]`，可关闭）。
- **预算**：活跃熔岩格 ≤ 4096；每 tick 熔岩/舌推进 ≤ 2048 格；落灰是一次性 O(r²)（`r ≤ 65 格`，预算 0.05 ms，超则分 4 tick）。
- **恢复**：`ground_mod=1` 沃土 2 季；`ground_mod=2` 玄武岩在 `recover` 完成后参与 04 的退化链，直到 `veg ≥ 80` 才可再成林；火山地形永存（`biome=Volcano`）。

| 参数 | 值（tick/格） | 来源 |
|---|---|---|
| Swell / 喷发 / 冷却 | 60 / 200+500×s / 400 tick | Ashfolk `SWELL_SECONDS=6, 20+50×s, COOLING_SECONDS=40` ×10（`volcanoes.ts:9-17`） |
| 半径 | 15–65 格（60–260 m） | `content/powers.ts:430-438` |
| 熔岩舌数 / 最远 | 2–6 / 1.4–3.4×r | `volcanoes.ts:18-22,197-200` |
| 加宽概率 / 聚池阈值 | 0.6 / 15 dm | `volcanoes.ts:24-25`（1.5 m） |
| 火山弹速率 | 1.6/s ×(0.5+s) → tick ×0.1 | `volcanoes.ts:34,356-374` |
| 落灰范围 | 1.45×r | `volcanoes.ts:30` |

### 3.5 地震

- **触发**：神力 `PowerOp::Quake{magnitude, radius}`（默认 magnitude 0.7，radius 70–225 格，换算自 Ashfolk 280–900 m，`content/powers.ts:77-86`）；自然地震每 400 tick 以 `p = 1/2000 × tectonic_risk(biome)` 检定（`biome==Volcano` 与山地 `tectonic_risk=2`，其余 1）；余震（≤3 次，延后 40/120/240 tick，`0.5×M, 0.3×M, 0.15×M`）。
- **地形**：对半径内每格用 `stream(seed, HAZARD, id, tick, 0)` 生成 `jolt = round((u01 − 0.45) × 2 × M_norm × 10) / 10` dm，5×5 盒式模糊后作为 `RaiseBy` 批量 `TerrainEdit` 一次提交（一个 revision）；`M_norm = magnitude/0.7`（Ashfolk `shakeTerrain`：`closeness×(rand−0.45)×5×M`、2 格模糊、×3 振幅，`terrain-editing.ts:17-18,307-332`）。幅值上限 ±12 dm（避免把路网/河道全打乱）；改动格若落入 `water>0` 且 `rehydro` 触发（03 §7.3），按 WX-05 分帧。
- **后果**：倒树 `p = 0.08 × (1 − d/R) × M_norm`（Ashfolk `QUAKE_TOPPLING 0.08`）；建筑 `durability −= 45 × M_norm × (1 − d/R)`（Ashfolk 45；失败则倒塌、工人进重建工单）；个体在 `0.6R` 内 `health −= 0.35 × M_norm`（Ashfolk `QUAKE_PEOPLE_REACH 0.6, DAMAGE 0.35`）；动物在 `1.5R` 内受惊（`fauna.scare`）；危险区 `radius=R, ttl=50 tick`（Ashfolk 5 s）→ 05 抢占优先级 3 逃离；纪念碑/遗迹按 `Catastrophe::Earthquake` 的毁损矩阵掷（`monument-damage.ts`、`monuments.ts`）。
- **链式**：`M ≥ 7` 且震中靠海 → `Chain` 海啸（3.3）；`slope > 0.6` 的山地格 → `Chain` 滑坡/雪崩（3.10）。
- **恢复**：无单独恢复；地表微起伏保留（地震疤痕），倒木进 04 演替；倒塌建筑走 07 重建；`Fact::HazardEnded{kind: Earthquake, deaths, buildings_lost}`。
- **预算**：一次性 O(πR²)（R≤225 → 159k 格最坏；实际神力半径默认 70 格 → 15k 格），`edit` 批 ≤ 0.15 ms；模糊/抖动用临时 `Vec<i16>` 复用缓冲，不分配每格对象。

### 3.6 龙卷风与飓风

**龙卷风（Tornado）**——预生成折线路径，逐 tick 推固定位置：

- 路径生成（spawn 时一次）：`steps = ttl / 8`（8 tick = 0.8 s；Ashfolk 0.5 s 步长，`tornado-path.ts:4`）；`stride = round((9 + 0.45 × wind_mps) × 0.8 / 4)` 格；`heading` 初始为风向，每步 `heading += (wind_heading − heading) × 0.25 + signed_rand × 0.35`（`WIND_PULL 0.25, WANDER 0.35`）；`next = prev + (sin, cos) × stride`；若 `next` 不在岛上（`world.is_on_island`）立即停止（参考 `tornadoes.ts:45-75,93-97`）。路径存 `SmallVec<[i16; 64]>` 子午线坐标、`step` 定位用整数 lerp。
- 逐 tick `rage`（`dt = 0.1 s`；换算自 `tornadoes.ts:99-122`）：核心 `0.55R` 拔树概率每 8 tick `2.4 × 0.8 × (1 − d/core)`，灌木直接移除；半径 `R` 内 `blowOut`（火 `douse 20 × 0.8 × (1−d/R)`）；半径内个体/动物 `whirl`：向外/切向位移 `swirl=14×grip, pull = grip>0.55 ? 26×grip : −4×grip`（米/秒 ×0.1 s × 格/4 m）；核心伤害 人 0.45/s、动物 0.9/s、建筑 60/s（×0.1 s/tick）；半径 `4R` 内 `scare`；`Cue::Hazard` 半径 `2.5R`、ttl 实时刷新。
- 参数：半径 12–35 格（48–140 m），ttl 50–600 tick（5–60 s），strength 0–1000。
- **不照抄**：Ashfolk 用 `services.random` + 实时 `seconds` 推进龙卷风，并把 `DangerZone` 写进 `HazardMap` 的 `remainingSeconds`；本作全部 tick 与 `stream(seed, HAZARD, id, tick, salt)`，`DangerZone` 改为 `Cue::Hazard` 的派生。

**飓风（Hurricane）**——组合灾害，不新增模拟原语：

```text
Hurricane = Active Hazard (radius 60–120 格, ttl 1200–2400 tick)
   ├─ 每 16 tick 向 wind_dir 移动 1 格（海面速度）
   ├─ 覆盖内挂 1 个 WeatherCell(Thunderstorm, r=radius)  → 暴雨/雷击
   ├─ 每 120 tick 在半径 0.6R 内生成 1 个 Tornado 子灾害（Chain, ttl 200）
   ├─ 登陆（中心 8 邻有陆）：沿岸 8R 内生成 Flood（风暴潮，depth = strength×12 dm）并 Waning
   └─ 建筑/船只持续风损：每 40 tick damage = strength×30/1000
```
- 触发：神力 `PowerOp::Hurricane`（选海域）；或自然（夏秋海面，`p=1/4000`/年，最多 1 个）。
- 恢复：雨后转晴；沿海洪水排干；建筑/船只走 07 重建。
- 测试要点：子 `Tornado` 的 `origin = Chain{parent}`，父被 `Cancelled` 时子随之 `Cancelled`；同一 `stream` 盐下两次回放路径一致。

### 3.7 陨石

- 触发：神力 `PowerOp::Meteor{crater_radius, fall_ticks, ignites}`；`PowerOp::MeteorShower{count 1–8, radius}`（间隔 55 tick，`METEOR_INTERVAL 0.55 s`×10，单发 crater 52 m → 13 格，`great-elements.ts:10-12,72-84`）；末日脚本。
- 阶段：`Pending`（`fall_ticks`，默认 10 tick = 1 s；Ashfolk `fallTime` 0.5–6 s，`powers.ts:281-289`，期间 `Cue::Hazard` 预警、块激活）→ `Active`（单 tick 撞击）。
- 撞击解算（换算自 `element-powers.ts:150-186`、`explosions.ts:8-35,172-230`）：
  - 参照 Ashfolk：`power = 2.4 × (crater_m / 140)`；`reach_scale = 0.85 + 0.15×power`；`crater_depth = radius×0.3`（`power>1.5` 时 `×1.25`）；核心 `0.85R` 汽化（`veg/tree/fuel/wet/snow=0`，`ground_mod=2`）；倒树环 `1.45R × reach_scale`（概率 `1 − smoothstep`）；引燃环 `2R × reach_scale`（点燃概率 `lerp(0.9, 0.12, remoteness)`，`ignite(lerp(0.8,0.45,remoteness))`）；燃烧碎屑 `clamp(radius×power×0.35, 6, 120)` 枚；伤害：建筑 `120×power`、人 `1.6×power`、动物 `3×power`（半径 `1.8R×reach_scale`）；`scare 8R`；危险区 `4R, 60 tick`；若核心 `85%` 面积是水（`WATERY_CORE 0.5` 判定反推：水格 > 50%）则水上爆炸、无燃烧碎屑。
  - 本作（4 m 格，crater 默认 35 格 = 140 m）：弹坑用一次 `TerrainEdit` 批（碗形 `−depth×(1−(d/R)²)` + 火山口缘 `depth×0.28×exp(−((d/R−1)/0.24)²)`，参考 `carveCrater`，`terrain-editing.ts:275-297`）；`ground_mod` 与 `recover` 设置；火与碎屑走 04 火系统（Ember 队列）。
- 预算：一次性 O((2R)²)，R≤80 格；分帧（每 tick ≤ 2048 格编辑，≤ 4 tick 完成）以免单 tick 超时——分帧期间 `phase=Active` 且后续格用 `stream(seed, HAZARD, id, chunk, step)` 保持确定。
- 恢复：`ground_mod=2` + `recover=0`（无种子库）；6 格内若有成熟林每季 10% 补种（04 §4.5 规则 4）。

### 3.8 干旱与饥荒

- **干旱（Drought）**：既是 `WeatherKind::Drought`（全局态）也是 `HazardKind::Drought`（区域，`WeatherCell` 同构的持续天气体，或由 `PowerOp::Drought` 生成），影响：`moist/40t = −18×falloff`；河/湖水位已由 04 季节系数 `flow` 表达（`depth()`，04 §3.1），干旱额外把当季 `flow ×0.85`（`[设计]`）；`fire_mult = 2.2`。
- **旱灾判定**：格 `moist < 40` 连续 6 个 40 tick 窗口 → 记 `Fact::DroughtAt{cell}`（每格只记一次，直到 `moist ≥ 80`）；作物 `veg` 不再增长且每季 −20%；`crop` 减产送 08 的粮食结算（`short` 累积）。
- **饥荒**：不新建状态机，直接复用 08 的 `FamineState`：`None →(short>0) Watch(1) →(再两次 short) Famine(n)`；`Famine` 只能由 **救济送达** 退出为 `Watch(0)`（08 `:115`）。本章只提供上游：减产→`short`；并给 08 增加触发例：
  - `Famine` 持续 ≥ 4 季 → 08 每次经济周期对该聚落 `short` 额外 +5%、忠诚 −2、迁出意愿 +30%（见 §6.4）。
  - 神力 `abundance`（祝福）直接补 `stock.berries` 与 `faith`（Ashfolk `ABUNDANCE_FOOD=15, FAITH=8`，`life-powers.ts:16-19,85-114`）→ 相当于"救济送达"退出饥荒。
- **恢复**：降雨/停止干旱后 04 退化链按迟滞回升（连续 2 季）；`moist` 回到 ≥ 80 后 `DroughtAt` 清除。
- **测试**：`T-HZ-D1` 热浪/干旱 2 季后草地 `biome` 退化、`veg` 下限；`T-HZ-D2` 救灾粮送达当步退出 Famine（与 08 的既有测试对齐）。

### 3.9 瘟疫与蝗灾

**瘟疫（Plague）**——聚落级"目标人口 + 传播概率"，借鉴 Gaia Maker（`plague.rs:7-140`、`planet.params.ron:331-341`）：

- 状态：`PlagueRun { hazard_id, strain, start_tick, phase: Warn/Infecting/Contained/Over, lethality, infectivity, distant_infectivity, limit_ticks }`；每个感染聚落保存 `target_pop = pop×(1 − lethality)` 与 `cured: bool`。
- 节奏：每 100 tick（1 季）一步（`dt=1`）：
  - 未愈聚落：`pop -= (pop − target_pop/2) × base_lethality_speed`（默认 0.08/季；对照 Gaia `0.01`/cycle，因周期尺度不同取 0.08）；`pop < target_pop` → `cured=true`，写 `Fact::PlagueEndedAt` 并给该聚落 2 年免疫（`immunity_until`）。
  - 传播：若 `age ≤ limit_ticks`：① 邻接聚落（Chebyshev 距离 ≤ 8 格或同一贸易路线端点）以 `base_spread_prob(0.2) × infectivity(0.4) = 0.08`/季 被感染（同一聚落不重复）；② 经 **贸易交付回执**（08 §4 前作证据：商队把病带到雨郡/雾湾）以 `base_spread_prob × distant_infectivity(0.2)=0.04`/到达 传播给路线另一端——挂在 `Transfer` 回执上，而不是"路线存在"上（08 `:198` 原文）；③ 神力/商队/迁徙携带：难民与商队作为 `Carrier` 把瘟疫带到目的地（§6.3）。
  - 治愈：神力 `heal`/`Harm?`（heal）、药物科技（`medicine` 解锁后 `base_lethality_speed×0.5`）、或 `limit_ticks` 到期；`Contained` 写事件。
- 个体级：默认**不**做逐人感染（20 万乡民性能与账本复杂度）；仅"具名个体"（个体 AI 层）在疫区以 `p = infectivity/1000`/季 被标记 `sick`（视觉与 `Cue`），死亡仍走 `kill(DeathCause::Environment(Disaster::Plague))` 计入 04 账本。是否要个体级见 Q10。
- `validate()`：`lethality ∈ [0,1]`、`infectivity ∈ [0,1]`、`limit_ticks > 0`。
- 测试：`T-HZ-P1` 商路两端 1 年后各出现瘟疫；`T-HZ-P2` 关闭商路/封锁（08 可加"封锁"动作）后不相邻聚落不感染；`T-HZ-P3` 治愈神力后 `cured=true` 且不再传播；`T-HZ-P4` 人口不低于 `target_pop/2`（不出现负人口）。

**蝗灾（Locust）**——移动的"吃植被天气体"：

- 触发：`Drought` 区域内有 `grassland/savanna/meadow` 且 `veg ≥ 120` 的格；每 400 tick 检定 `p = 0.002 × drought_intensity`；或神力 `PowerOp::Locust`。
- 行为：`Locust` 是 `HazardKind::Locust`（每 4 tick 跑），中心沿风漂移 1 格/4 tick，半径 12–40 格；每 4 tick 对覆盖格 `veg −= 40`、`grazed += 96`、`tree` 不动但 `veg==0` 时下一季 `biome` 退化按 04 §5.2；作物田 `crop=0`；`ttl` 600–1200 tick 或覆盖区平均 `veg < 40` → `Waning`；不伤害个体（可被鸟/农药? 取消）。
- 恢复：04 再生与补种；`Fact::LocustEnded{cells}`。
- 测试：`T-HZ-L1` 蝗群过草地后 `veg` 归零、`biome` 2 季后退化；`T-HZ-L2` 蝗群进入纯沙漠 `Waning`。

### 3.10 雪崩与滑坡

- **雪崩**：触发条件（每 40 tick 对活跃块的 `mountain/alpine/pine` 格检定）：`state.snow ≥ 2` 且 `slope = (elev_max_nb − elev)/4 ≥ 0.6`（约 31°），基础概率 `0.02 × (snow−1)/2 × slope`；或 `Chain` 自地震；或暴风雪结束。**滑坡**：`moist ≥ 200` 且 `slope ≥ 0.75` 且近 1 季有暴雨/地震，或 `Chain` 自地震。共用 `HazardKind::{Avalanche, Landslide}`。
- 演化（顺坡流，每 2 tick）：起点为其顶格；维护 `front: Vec<Cell>` 与 `mass: u16`；每步对前沿格的 4/8 邻取 `slope_nb > 0.35` 的最低邻格推进（同 `nextLavaCell` 思路），最多 96 步；路径格：`tree → 倒伏`、`veg → 0`、`moist`/`snow` 被搬走（`snow=0`、`ground_mod=0`），掩埋个体 `health −= 20`、建筑 `durability −= 60`；终点（`slope < 0.2` 或入水）沉积：`WorldMap::edit` 批 `RaiseBy(+mass dm 摊到 3×3)`，并置 `recover`、`ground_mod=2`（滑坡裸岩）或雪位 3（雪崩）。
- 地形改动**必须**经 `edit`；单次 ≤ 96 格 × 3×3 = 864 格，一次批提交（一个 revision）。
- 恢复：雪崩沉积 1 季后融雪；滑坡裸岩走 `disturb` 演替（04 §4.5 规则 4 风媒补种）。
- 测试：`T-HZ-A1` 陡坡暴雪后触发、平坡不触发；`T-HZ-A2` 雪崩后 `elev` 守恒（源−沉积 = 0，`∑elev` 不变）；`T-HZ-A3` 同种子同 `stream` 回放一致。

### 3.11 元胞/元素规则对照与借鉴

| 机制 | 参考项目与锚点 | 可迁移点 | 不照抄点 |
|---|---|---|---|
| 元素属性表 + 概率门（`Flammable + pv×10 / 1000`） | Powder Toy `FIRE.cpp:304-317`；`SimulationConfig.h:10-41` | 火/熔岩/相变都查 RON 属性表（`hazards.ron`） | 不引入粒子级压力场；不写跨元素硬编码反应网（`reports/20-powder-toy/SUMMARY.md` 避坑 3） |
| 4 字节单元 + `ra/rb` 寄存器 + clock 写戳 + 奇偶扫描 | Sandspiel `lib.rs:28-36,180-231,352-439`；`species.rs:591-930` | "状态、倒计时、颜色"压进定长字段；规则局部化 ±2 邻域 | 不照抄 8 位 `clock` 回绕（约 128 tick 一次误跳）；不依赖 `Math.random` 破坏确定性（`SUMMARY.md` 避坑 2） |
| 风场阈值表按物种不同 | Sandspiel `lib.rs:362-397` | 天气体对格效果按 `weather.ron` 查表而非 `match` | 不搬 GPU 流体；风的权威在 `WeatherState`（整数） |
| 块元胞自动机 + 四相位步进网格（GPU） | Sands of Rust `shaders/compute.frag:46-226`；`rules.rs:14-118` | 仅作将来"GPU 视觉火焰/熔岩"层的候选；规则数据化、类型=调色板坐标 | 不把核心灾害放 GPU：纹理难存档/难查询/不确定（`reports/22-sands-of-rust/SUMMARY.md` 启示） |
| 受热场 + 着火阈值 + 风/坡度乘子 + 余烬 + 恢复预算 | Ashfolk `fire.ts:154-401`；`surface.ts:8-24,178-194`；`succession.ts:21,31,72-173` | 火锋物理观感、余烬跨防火带、以"访问预算 × 天数"做演替摊销 | 不照抄每帧全图扫描 40 万格；不照抄"墙钟秒驱动"（暂停仍改世界） |
| 活跃集（`CellSet`）+ 分片行更新 | Ashfolk `world/cell-set.ts`；`surface.ts:8-10` | 火/熔岩/洪水/天气覆盖都用稀疏活跃集合 | 不照抄对象的每格强表示（作者自述新增神力改 35 个文件，`docs/plan.md:48-79`） |

### 3.12 参数总表与 Ashfolk 米制 → 本作格换算

**换算**：Ashfolk `cell = 10 m`、`TICK = 0.1 s`；本作 `cell = 4 m`、`TICK = 0.1 s`。所以 **米 → 格：÷4；秒 → tick：×10**。

| 灾害 | Ashfolk 原值（米 / 秒） | 本作建议（格 / tick） | 触发 | 预算上限 | 恢复 |
|---|---|---|---|---|---|
| 野火 | 概率门 0.08 基准；余烬 drag 0.35 | 沿用 04 + 增量 | 04 §4.2（神力/闪电 0.9/熔岩 0.4/龙 0.8）+ 雷暴/干旱/陨石 | 活跃块每 tick，`Burns` 稀疏 | `seed_bank`+`recover`（04 §4.5） |
| 地震 | 半径 280–900 m；伤害 45；倒树 0.08；恐惧 1.5R；zone 5 s | 70–225 格；45；0.08；1.5R；50 tick | 神力；自然 1/2000 每年 | 一次 edit 批 + 余震 3 | 地形疤痕保留；建筑重建 |
| 海啸 | （Ashfolk 无；草案 11 有图标） | H0=8×(M−6) dm；波速 1 格/t；上溯 H/8 格 | 地震 M≥7 近海；神力 | 2048 格/t | 排干、淤积、重建 |
| 洪水 | （Ashfolk 无） | depth 1–32 dm；≤4096 格 | 河溢/海啸/风暴潮/神力 | 2048 格/t | 每 8t −1dm |
| 火山 | 半径 60–260 m；膨胀 6 s；喷发 20+50s s；冷却 40 s；舌 2–6 | 15–65 格；60+50t；200+500s t；400 t；2–6 | 神力/自然 0.004/年（Gaia 参照）/末日 | 熔岩 ≤4096；舌 ≤2048 格/t | 沃土/玄武岩 |
| 龙卷风 | 半径 45–140 m；寿命 5–60 s；路径步 0.5 s | 11–35 格；50–600 t；步 8 t | 神力/雷暴？/飓风子体 | 每 8t 一次 rage，O(πR²) | 自限（路径走完/离岛） |
| 飓风 | — | 半径 60–120 格；ttl 1200–2400 | 神力；夏秋海面自然 | 60 格 Child ≤1 | 登陆衰减 |
| 陨石 | 弹坑 40–320 m；落时 0.5–6 s；reach 1.8R；深 0.3R | 10–80 格；5–60 t；1.8R；0.3R | 神力/陨石雨/末日 | 每 tick ≤2048 格编辑 | 无种子；风媒补种 |
| 干旱 | — | 96–192 格；ttl 1200–2400 | 天气/神力 | 块级 moist 更新 | 降雨回升 |
| 瘟疫 | —（Gaia 参数换算） | 聚落；每 100 tick 一步；limit ≤12 季 | 神力/商路/迁徙/末日 | 每步 O(#聚落) | 治愈/免疫 2 年 |
| 蝗灾 | — | 半径 12–40 格；ttl 600–1200 | 干旱区检定/神力 | 每 4t O(πR²) | 04 再生 |
| 雪崩/滑坡 | — | 路径 ≤96 格；步 2 t | 雪位≥2 & 坡度/地震；moist≥200 & 坡度 | 一次 edit ≤864 格 | 融雪/演替 |

### 3.13 通用灾害伪代码

```rust
// wb_world::hazard —— 环境阶段调用（单线程按 id 升序；块内可并行但写入用稳定顺序）
pub fn hazards_tick(w: &mut World) {
    // 0) 自然检定（每 400 tick）与延迟到期的 ScheduledOp 已在阶段 1 入队
    natural_hazard_roll(w);
    // 1) 阶段推进
    let ids: Vec<HazardId> = w.hazards.list.iter().map(|h| h.id).collect(); // 已升序
    for id in ids {
        let phase = w.hazard(id).phase;
        match phase {
            HazardPhase::Pending => if w.hazard(id).age >= warning_delay(w.hazard(id)) { set_phase(w, id, Warning); },
            HazardPhase::Warning => { emit_cue_hazard(w, id); if warning_done(w, id) { set_phase(w, id, Active); } }
            HazardPhase::Active  => { step_hazard(w, id); }   // 按 kind 分发到地震/熔岩/龙卷风/洪水/海啸/…
            HazardPhase::Waning  => { step_waning(w, id); }
            HazardPhase::Recover => { if recover_done(w, id) { set_phase(w, id, Done); } }
            _ => {}
        }
        w.hazard_mut(id).age += 1;
    }
    // 2) 统一清理 Done/Cancelled，写 Fact::HazardEnded，释放 id
    w.hazards.list.retain(|h| !matches!(h.phase, HazardPhase::Done | HazardPhase::Cancelled));
    w.hazards.gc_sparse(); // flood/lava 中 ttl 归零的格
}

fn step_hazard(w: &mut World, id: HazardId) {
    match w.hazard(id).kind {
        HazardKind::Volcano  => volcano_step(w, id),     // Swell/Erupt/Cool 子状态在 data.age 内
        HazardKind::Tornado  => tornado_step(w, id),     // 8-tick 步进位置 + rage
        HazardKind::Meteor   => meteor_impact(w, id),    // 单 tick：edit 批 + 伤害 + 火
        HazardKind::Tsunami  => tsunami_step(w, id),     // 波前 BFS + 上岸洪水
        HazardKind::Flood    => flood_ca_step(w, id),    // 4 邻水位差分
        HazardKind::Locust   => locust_step(w, id),      // 每 4 tick 吃 veg
        HazardKind::Avalanche | HazardKind::Landslide => slide_step(w, id),
        HazardKind::Earthquake => quake_aftershock(w, id),
        HazardKind::Plague   => plague_step(w, id),      // 每 100 tick
        HazardKind::Hurricane => hurricane_step(w, id),
        HazardKind::Drought  => drought_step(w, id),
        HazardKind::Blight   => {}
    }
}
```

### 3.14 验收测试（灾害三组测试摘录）

| 编号 | 组 | 构造 | 断言（第一处分歧可定位） |
|---|---|---|---|
| T-HZ-01 | 触发 | 1024² 种子 3271；草原 `drought=1`、风 12 m/s，点火 | 火蔓延在顺风/侧风/逆风三方向到达时间比 ≈ 1:2.5:6；上坡比平地快；`Burns` 按 `Cell` 升序 |
| T-HZ-02 | 阻止 | 同 T-HZ-01 但先下一场 `Rain` 或雪位=2 | 不产生新 `Burns`；已有 `Burns` 在 40 tick 内熄灭；`FireOut{reason: Rain}` |
| T-HZ-03 | 迟到 | 火场熄灭后才落雨 | 只产生 `moist+40`，无 `FireOut` 重复、无账本重复死亡（15·L25） |
| T-HZ-04 | 触发 | 神力火山在旱地（`dry land`），强度 0.6 | 60 tick 后喷发；舌 2–6；遇水停；400 tick 冷却后 `lava` 空；`ground_mod=1` 格 2 季后 `veg` 再生 ×1.5 |
| T-HZ-05 | 阻止 | 火山选在水格/与现有火山过近 | 立即 `Refused`（对应 Ashfolk `refused("A volcano needs dry land.")`、`isCrowding`），无副作用 |
| T-HZ-06 | 迟到 | 火山喷发中途 `PowerOp::Cancel` 或读档 | 中断后 `Cooling` 正常完成；`Fact::HazardEnded` 恰一次 |
| T-HZ-07 | 触发 | 地震 M=8，半径 70，附近有山与海 | `edit` 批只产生 1 个 revision；tan 坡>0.6 处生成 `Landslide/Avalanche` 链；近海生成 `Tsunami` 链；`Cue::Hazard` 在下一 tick 被 05 感知 |
| T-HZ-08 | 阻止 | 地震选在平地、无海、无陡坡 | 只产生抖动与倒树/建筑伤，无链式灾害；`rehydro` 不触发（或 ≤1 次且 ≤2 ms） |
| T-HZ-09 | 触发 | 神力海啸，震中距岸 60 格 | 60 tick 波前到岸；岸格 `flags.FLOOD`、depth=H；`elev>H` 的岸上格不受淹；退水后 `flags.FLOOD` 清零 |
| T-HZ-10 | 阻止 | 海啸在湖/封闭水体内（无岸线到海） | 只在湖内传播，不产生岸上洪水；上溯格数 0 |
| T-HZ-11 | 触发 | 神力龙卷风，半径 20，寿命 20 s，风 12 m/s | 路径预生成且偏向下风；核心 `0.55R` 拔树概率匹配公式（±20%）；离岛停止；回放路径逐点相同 |
| T-HZ-12 | 阻止 | 龙卷风选在海面（岛外） | `Refused`（对应 Ashfolk `touchDown` 的岛检查）；无 `Hazard` |
| T-HZ-13 | 触发/差异 | 陨石落草地 vs 落深海（>50% 水） | 陆地：弹坑深=0.3R、倒树 1.45R、碎屑 >0、燃烧碎屑；水上：无燃烧碎屑、无 `Fire` |
| T-HZ-14 | 触发/阻止 | 瘟疫神力落在聚落 A，A–B 有商路，C 孤立 | A 每季 `pop` 下降；B 在若干季后感染（经交付回执）；C 不感染；封锁商路后 B 不再被传 |
| T-HZ-15 | 迟到 | 瘟疫到达前神力治愈 A | `cured=true` 当步；A 不再向 B 传播；`Fact::PlagueEndedAt` 有一次 |
| T-HZ-16 | 触发 | 蝗灾神力落在干旱草原 | 每 4 tick `veg−40`；4 季后 `biome` 退化；进入沙漠 `Waning` |
| T-HZ-17 | 触发 | 陡坡（slope≥0.6）积雪 2、暴风雪结束 | 触发雪崩；`∑elev` 守恒；掩埋个体扣血；沉积雪位=3 |
| T-HZ-18 | 迟到 | 雪崩前把雪融化（`HeatWave`/神力） | 不触发；无 `Hazard` |
| T-HZ-19 | 不变量 | 任意灾害序列 2000 tick | `moist∈[0,255]`、`water` 基准不变、`flood/lava` 格无越界、`Hazards.list.len() ≤ 32`、账本等式成立（04 §11.3） |
| T-HZ-20 | 回放 | 同种子 + 同神力脚本（含落雷/陨石/龙卷风/火山/瘟疫）`--threads 1 vs 8` | `world_hash` 相同；`HazardId`/`WeatherId` 序列相同 |

### 3.15 证据锚点与不照抄清单

- 地震/火山/龙卷风/陨石/爆炸/闪电的常量与公式：`repos/01-ashfolk/src/simulation/powers/{earthquakes,tornadoes,tornado-path,volcanoes,explosions,lightning,element-powers,great-elements}.ts`；汇总见 `reports/01-ashfolk/REPORT.md:333-339`。
- 地形原语（`brushFalloff`、`coneProfile`、`swellCone`、`carveCrater`、`shakeTerrain`）：`repos/01-ashfolk/src/simulation/world/terrain-editing.ts:74-134,275-332`。
- 危险区与恐惧阈值：`repos/01-ashfolk/src/simulation/agents/hazards.ts:26-48`；`society/decisions.ts:27-28,135-155`；`society/jobs/flee-job.ts:10`（`DANGER_AWARENESS=70 m` → 本作 18 格）。
- 火/地表/演替：`repos/01-ashfolk/src/simulation/nature/{fire,surface,succession}.ts`；`reports/01-ashfolk/REPORT.md:165-190`。
- Gaia Maker 灾害：`repos/02-gaia-maker/src/planet/tile_event.rs:41-183,185-222`；`plague.rs:7-140`；`geological_event.rs:3-110`；`biome.rs:194-265`；参数 `assets/planet.params.ron:314-380`；`reports/02-gaia-maker/SUMMARY.md` 精华 2/3。
- Powder Toy / Sandspiel / Sands of Rust 规则与反例：`repos/20-powder-toy/src/simulation/elements/FIRE.cpp:304-317`、`src/SimulationConfig.h:10-41`；`repos/21-sandspiel/crate/src/{lib.rs:180-231,352-432;species.rs:591-930}`；`repos/22-sands-of-rust/shaders/compute.frag:46-226`；三份 `SUMMARY.md` 的"避坑与不要照抄"。
- **不照抄**：① Ashfolk 用镜头焦点选雷击点；② Ashfolk 墙钟秒推进笔刷/任务（暂停仍改世界）；③ Sandspiel 的 `Math.random` 与 8 位 `clock` 回绕；④ Neighborly 式"纯概率事件无冷却/互斥"（`reports/27-neighborly/SUMMARY.md:29`）——能用冷却与 `limit` 限住的灾害绝不无限叠加；⑤ Gaia Maker 的 `cause_plague_random` 空函数与配置漂移（`SUMMARY.md` 避坑 3）——所有参数进 RON 并 `validate()`。
