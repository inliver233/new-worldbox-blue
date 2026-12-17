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
| 生物 | `Cue::Weather(kind)`：雨→`weatherwise` 避雨；雪/寒潮→趋 shelter/camp（新增意图，WX-26）；雾/暴风雪→`sight_cells × sight_mult`；雷暴→听觉范围 ×0.7（雨声掩盖）；风→空中层漂移 | 05 §2.1（`:86` 夜视）、§3.2（`:174` 避雨）；04 §2.4 风场"三件事"之一就是听觉偏置 |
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
   Erupting (200 + 500×s tick，s=strength/1000∈[0,1]；2–6 条熔岩舌推进 + 火山弹 + 落灰) ──┘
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
| Swell / 喷发 / 冷却 | 60 / 200+500×s tick（s=strength/1000）/ 400 tick | Ashfolk `SWELL_SECONDS=6, 20+50×s, COOLING_SECONDS=40` 秒 ×10（`volcanoes.ts:9-17`） |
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
| 火山 | 半径 60–260 m；膨胀 6 s；喷发 20+50×s s（s 为 0..1 强度）；冷却 40 s；舌 2–6 | 15–65 格；膨胀 60 t；喷发 200+500×s tick；冷却 400 t；舌 2–6 | 神力/自然 0.004/年（Gaia 参照）/末日 | 熔岩 ≤4096；舌 ≤2048 格/t | 沃土/玄武岩 |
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

---

## 4. 上帝神力与工具

### 4.1 接口设计：命令对象、解析函数与回执

```rust
// wb_sim::power（wb_data::powers.ron 驱动）
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PowerOp {
    pub power: PowerId,           // 注册表索引（RON id 字符串在加载期固定映射）
    pub center: Cell,             // 目标格（点/笔刷中心）
    pub radius: u16,              // 0 = 用 powers.ron 默认；否则 1..=max_radius
    pub target: Option<TargetRef>,// 可选实体：Person/Agent/Settlement/Realm/Hazard/Faith
    pub strength: u16,            // 0..=1000 千分比；0 = 默认
    pub aim: Aim,                 // Point | Drag { to: Cell }（拖动/多段）
    pub params: [i32; 4],         // 每类最多 4 个整型附加参数（语义由 def.params 定义）
}
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Aim { Point, Drag { to: Cell } }

pub enum Receipt {
    Applied { effects: PowerEffect, affected: u32, hazard: Option<HazardId>, weather: Option<WeatherId> },
    Refused { reason: RefuseReason },     // 01 §2.6 的"失败原因"
    Duplicate(u64),                       // seq <= last_seq（草案 12 §5）
    Undone(Tick),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefuseReason {
    OutOfBounds, NotOnLand, NotOnWater, TooCloseToExisting, OnCooldown { until: Tick },
    TooManyHazards, NoTarget, TargetNotVisible, FaithTooLow, NoCharges,
    InvalidParams(&'static str), NotAllowedInState,
}
```

**端到端调用链（写清每一跳，便于测试与定位）**：

```text
wb_app PowerTool 鼠标按下/拖动（radius 光标，命中预览用当前快照 + 只读 resolve）
  → GameSession.send(Command{ seq: last+1, kind: CommandKind::Power(op) })     // 草案 12 §5
  → mpsc → 模拟线程 apply_commands（阶段 1，按 seq 排序、seq<=last_seq 丢弃）
  → PowerSystem::resolve(&World, &op, tick) -> Resolution（纯函数，不改世界）
        ├─ 校验边界/地形/冷却/上限/参数/信仰/目标 → 失败则 Receipt::Refused(reason) + Fact::PowerRefused
        └─ 成功则得到「立刻项」(TerrainEdit 批 / Hazard 模板 / WeatherCell 模板 / 对实体与聚落的动作)
  → PowerSystem::apply(world, resolution)（唯一写入：edit 批 / hazards.spawn / weather.spawn / custody / faith）
  → 记录 History 快照根（tick 边界）、写 Fact::PowerUsed{ seq, power, at, affected }
  → 跨 tick 的（落体/火山/龙卷风/延迟段）已作为 Hazard/ScheduledOp 进入世界状态，随世界存档
  → 阶段 2 起按 tick 推进；阶段 8 归档；阶段 9 差量发布给视图（fx 队列）
```

**预览 = 执行同源**：`resolve` 被 `preview`（视图线程只读调用，用一份只读 `&World` 快照）与 `apply` 共用；这直接借鉴 worldbox-mcp 让 `list_powers` 与 `invoke_power` 共用 `PowerDelegateSelector` 防止"发现与执行漂移"（`reports/32-worldbox-mcp/ESSENCE.md` 精华 6）。因为模拟在跑，预览时记录 `(tick, world.revision)`，命令真正执行时若二者变了则回执带 `stale: true`（视图显示"世界已变化，实际结果以回执为准"），但不阻断执行。预览输出必须包含 01 §2.6 要求的四项：**命中预览（bbox/圆/路径）、合法范围（是否越界/地形不符）、实际影响数量（`affected` 预估）、失败原因（`RefuseReason`）**。

**为什么不把神力写成"改世界函数集合"而要走命令对象**：草案 12 已经把 `CommandKind::Power(PowerOp)` 放进 `CommandKind`（`:218`），撤销/回放/去重/多端同步全部只需一种机制；WorldBox 的 `GodPower` 是五个委托函数指针（无法序列化、无法预览、无强度），Ashfolk 的 `PowerHandler(target, parameters, services)` 直接闭包改世界（无命令记录、无法撤销）——两者都只在"单人本机"下成立，不能直接用到确定性/回放/多人蓝图里。

### 4.2 能力清单（含参数、粒度、冷却建议、撤销支持）

> 参数值大多换算自 Ashfolk `content/powers.ts`（米→格）或基线草案 01/11；带 `[设计]` 的为本文建议默认。冷却默认 0 或标出（`[设计]`，可在 `world-rules` 由玩家调整，与 Ashfolk `content/world-rules.ts:5-55` 的"世界规则可调"同一思路）。

**A. 地形画笔（经 `WorldMap::edit`，撤销 = 回滚到命令前快照）**

| id | 参数（默认/范围） | 粒度 | 效果与锚点 |
|---|---|---|---|
| `raise` | `radius 18–75 格 (默认 30)`, `strength 0–1000 (600)` | 拖动笔刷，余弦衰减 `0.5+0.5cos(d/R)` | 每 tick 抬升 `(14+0.25×radius_m)×(strength/0.6)×dt`（Ashfolk `land-powers.ts:20-24` 的公式，换算 dm）；触发 `rehydro` 分帧（WX-05） |
| `lower` | 同上 | 同上 | 下挖；不得低于 `sea_level_dm − 255`（`water` 的 u8 容量）；旱湖床沙→土（Ashfolk `firmUpDriedLakebed`） |
| `flatten` | `radius/strength` | 拖动 | 向落笔点高度插值并衰减 `carving`（Ashfolk `flattenTerrain`） |
| `smooth` | `radius/strength` | 拖动 | 8 邻平均按 cosine 衰减（`smoothTerrain`） |
| `paint_ground` | `material ∈ {meadow, dry_grass, forest_floor, sand, rock, snow, swamp, dirt}`, `radius` | 拖动 | 写 `biome`/`state.snow`/`ground_mod`（Ashfolk `paint` 的 8 种材质） |
| `forest` | `density`, `radius`, `species ∈ {climate, 8 树种, bush}` | 拖动 | 按 `planting` 规则撒树（04 §5）；不得违反 `TREE_SPACING`；消耗 `released` 账本（非 `births`） |

**B. 天气与水气（生成/修改 `WeatherCell`，或改 `WeatherState.manual`）**

| id | 参数（默认/范围） | 粒度 | 冷却 `[设计]` | 效果 |
|---|---|---|---|---|
| `rain` | `intensity 0–1000 (700)`, `radius 28–100 格 (默认 45)` | 点/拖动；生成 `WeatherCell(Rain)` | 8 tick | `wetness`/`moist` 上升、火被浇灭；Ashfolk：`RAIN_PER_SECOND=1.2, RAIN_DOUSING=2, falloff=1−(d/R)²`（`element-powers.ts:15-17,82-102`）。本作换算为每 40 tick `moist += 18×w` |
| `snow` | `intensity (600)`, `radius (45)` | 点/拖动 | 8 tick | 雪位上升（土地格）；水格跳过（Ashfolk `isWater` 跳过，`:104-128`） |
| `fog` | `intensity`, `radius 40–120` | 点 | 20 tick | `WeatherCell(Fog)`：`sight_mult 0.45`、火/移动无影响 |
| `lightning` | `ignition 0–1000 (900)`, `scatter 0–100 格 (8)`, `strikes 1–8 (1)` | 点 | 4 tick | 多道雷击，`scatter` 内随机偏移（`element-powers.ts:57-80`）；每道：半径 5 格点燃（概率）、半径 4 格个体伤、半径 5 格建筑点燃、半径 50 格动物受惊（Ashfolk 20/14/18/200 m ÷4）、半径 75 格内有部落则习得 `fire`（Ashfolk `TEACHING_DISTANCE=300 m`，`lightning.ts:9-17,51-59,89-114`） |
| `lightning_storm` | `count 1–8 (5)`, `radius 35–100 格 (55)` | 点 | 40 tick | 环形间隔 4.2 tick 连续落雷（Ashfolk `BOLT_INTERVAL=0.42 s`，`great-elements.ts:8,62-70`） |
| `heatwave` / `coldwave` | `intensity`, `radius (设计 32 格)` | 点 | 40 tick | 生成 `WeatherCell(HeatWave/ColdWave)`；`air_temp_c` 偏移；`moist` 变化 |
| `drought` | `intensity`, `radius 24–48 格`，`ttl 1200–2400` | 点 | 80 tick | 生成 `WeatherCell(Drought)` + `Hazard(Drought)`；与 08 饥荒链衔接 |
| `sandstorm` | `intensity`, `radius 24–64` | 点 | 40 tick | 能见度 0.35、`moist −10/40t`、`fire_mult 1.2` |
| `set_weather` | `kind`（13 选 1）或 `automatic` | 全局（`target=None`，`center` 忽略） | 0 | 写 `WeatherState.manual`（对应 Ashfolk 的 `setWeather`）；`automatic` 恢复抽签 |

**C. 灾变（生成 `Hazard` / 触发环境事件；撤销 = 回到命令前快照并清掉其衍生 `Hazard`/`ScheduledOp`）**

| id | 参数（默认/范围） | 粒度 | 冷却 `[设计]` | 效果 |
|---|---|---|---|---|
| `fire` | `intensity (600)`, `radius 6–38 格 (默认 10)` | 拖动笔刷 | 0 | 区内 `ignite(strength×(1−d/R×0.6))`（Ashfolk `FIRE_BRUSH_STRENGTH=0.75, FIRE_EDGE_FADE=0.6`，`element-powers.ts:13-14,43-55`） |
| `quake` | `magnitude 0–1000 (700)`, `radius 70–225 格 (默认 100)` | 点 | 60 tick | 3.5 节；地表抖动 + 倒树 + 建筑伤 + 个体伤 + `Cue::Hazard` |
| `volcano` | `radius 15–65 格 (默认 30)`, `strength 0–1000 (600)` | 点，需旱地且不拥挤 | 120 tick | 3.4 节；`Refused`：非旱地/与现有火山半径和重叠 |
| `tsunami` | `strength 0–1000`, 选海域/海岸 | 点 | 120 tick | 3.3 节 |
| `flood` | `depth 1–32 dm (默认 12)`, `radius 8–40 格`, `ttl 40–400` | 点/拖动 | 40 tick | 3.3 节；可覆盖已有洪水（取 max） |
| `meteor` | `crater_radius 10–80 格 (默认 35)`, `fall_ticks 5–60 (10)`, `ignites true/false` | 点 | 60 tick | 3.7 节 |
| `meteor_shower` | `count 1–8 (5)`, `radius 55–120 格 (55)` | 点 | 120 tick | 每 55 tick 一枚（小弹坑 13 格），同 Ashfolk `meteor-shower` |
| `tornado` | `lifetime 50–600 tick (200)`, `radius 11–35 格 (默认 16)`, `strength (700)` | 点，需岛上 | 60 tick | 3.6 节 |
| `tornado_swarm` | `count 1–5 (3)`, `duration 50–400 tick`, `radius 40–90 格` | 点 | 120 tick | 多漏斗同时生成（Ashfolk `SWARM_FUNNEL_RADIUS=36 m → 9 格`，`great-elements.ts:13,86-97`） |
| `hurricane` | `strength`, 选海面 | 点 | 200 tick | 3.6 节组合灾害 |
| `plague` | `strain`（`plagues.ron` 条目，默认 1 条：lethality 0.5, infectivity 0.4）、`target = Settlement` | 点/目标聚落 | 200 tick | 3.9 节；`cured=false` 起步 |
| `locust` | `radius 12–40 格`, `ttl 600–1200` | 点 | 120 tick | 3.9 节 |
| `avalanche` | `strength`, 选雪山格 | 点 | 80 tick | 3.10 节；非雪山 `Refused` |
| `nuclear`(可选彩蛋) | `radius 40–75 格 (40)` | 点 | 300 tick | 复用陨石 + 焦土 + 长期 `ground_mod=2`；不属于 01 §2.6 必备，默认在 `powers.ron` 标 `enabled=false` |

**D. 生物/文明投放与干预**

| id | 参数（默认/范围） | 粒度 | 效果与锚点 |
|---|---|---|---|
| `spawn_person` | `count 1–16 (1)`, `age ∈ {child, adult, elder}` | 点 | 投放计入 04 账本 `released`（04 §6.1 `CommandKind::Spawn`）；初始 `hunger=0.25`（05 §3.2 前作证据） |
| `spawn_tribe` | `people 3–16 (7)` | 点，需平坦旱地 | Ashfolk `tribePower`；`Refused`："People need flat, dry land away from fire to settle here." |
| `spawn_herd` | `species ∈ 04 动物`，`herdSize 2–12 (5)` | 点 | Ashfolk `herdPower` 模板；地形检查按物种（鹿/狼平地、岩羊岩地） |
| `spawn_tree` | `species`（9 种） | 点/拖动 | 降级版 `forest` |
| `spawn_building` | `kind`（07 建筑表） | 点，需合法地基 | 走 07 的放置校验；不绕过 `custody` 材料 |
| `summon_myth` | `species ∈ {dragon, kraken, cyclops, vulture, jiao, roc}`，`count 1–2` | 点 | 见 5.4；`hunger=0.45`；每图同类上限见 `species.ron` |
| `inspire` | `strength 0–1000 (500)` | 最近聚落 | `knowledge += upcoming.cost × strength`（Ashfolk `INSPIRATION_REACH=600 m → 150 格`，`INSPIRATION_FAITH=5`，`life-powers.ts:20-21,116-151`） |
| `abundance` | `radius 30–100 格 (60)`, `strength (600)` | 点 | 灌木结果、最近聚落 `stock.berries += 15×s`、`faith +8`（Ashfolk `life-powers.ts:16-19,85-114`）——可作"救济"退出 08 饥荒 |
| `heal` | `radius 15–50 格` | 点 | 区内人 `health=1, hunger=min(hunger,0.2), warmth=1`（Ashfolk `healingPower`）；对瘟疫聚落 = 治愈 |
| `harm` | `radius 15–50`, `damage 1–100` | 点 | 对区内个体扣血（`DeathCause::Accident`）；用于 01 §2.6「伤害」 |
| `fund` | `target ∈ Settlement/Realm`, `amount` | 目标 | 向 08 的库存/国库注入一批资源（记 `released` 外部注入）；对应 01 §2.6「资助」 |
| `mediate` | `target ∈ Realm / Realm 对` | 目标 | 08 外交：临时降低 `grievance`/停战 N tick；对应 01 §2.6「调停」 |

**E. 信仰/神话/时间/组合**

| id | 参数 | 粒度 | 效果 |
|---|---|---|---|
| `bless` / `curse` | `blessing_id`（`blessings.ron`），`target` 或 `radius` | 点/目标 | 5.6 节；祝福/诅咒 Modifier |
| `consecrate` | `faith_id`（或按地域自动），`radius 12–40` | 点 | 生成/升级圣地（07 建筑）；改变该聚落 `Favor` 与传教权重 |
| `relic_grant` / `ruin_relic` | `relic_id`, `target` | 目标/点 | 5.5 节 |
| `doom_start` | `doom_id`, `target None` | 全局 | 5.7 节；开始后不可撤销（`Refused(NotAllowedInState)`） |
| `pause` / `step(n)` / `speed(v)` | `n 1..=1000`；`v ∈ {1,2,5,10,25,50,100}` | 全局 | 草案 12 §5 `CommandKind::{Pause, Step, Speed}`；控制面，不进世界哈希与回放随机 |
| `undo(n)` | `n 1..=64` | 全局 | 草案 12 §9；见 4.6 |
| `combo` | `combo_id`（`combos.ron`：如 `wrath` = quake→tsunami→storm；`plague_war` = plague+locust；`ragnarok` = doom） | 全局/点 | 按顺序调度多个 `PowerOp` 的糖，不新增模拟语义 |

### 4.3 冷却、消耗与限额模型

```ron
// assets/powers.ron 片段（每个能力一条）
PowerDef(
  id: "volcano", category: "cataclysm", handler: "spawn_hazard:volcano",
  radius: Range(default: 30, min: 15, max: 65, unit: "cells"),
  strength: Range(default: 600, min: 0, max: 1000, unit: "permille"),
  cooldown_ticks: 120,            // [设计]；0 = 无冷却
  charges: None,                  // None | Charges { max: 3, recharge_ticks: 400 }
  faith_cost: None,               // None | Faith { deity: "any", favor: 20 }
  max_active_per_kind: 4,         // 同 kind Hazard 同时数
  require: [DryLand, NotCrowded(radius)],
  preview: PreviewKind::Circle { show: [RefuseReasons, Radius, AffectedEstimate] },
  undoable: true,
  icon: "icon_power_volcano",     // 11 §4.4；注册表 → 图标清单测试（14 §2）
)
```

- **冷却**在 `apply_commands` 中校验：`PowerState.last_used: BTreeMap<PowerId, Tick>`（随存档、进 `world_hash`）；`on_cooldown` 返回 `Refused(OnCooldown{until})`；冷却不因暂停/读档"走掉"（按 tick）。
- **消耗**默认 `None`：保持 WorldBox 式"无成本自由创造"（`docs/command-reference.md:39,48` 里 `invoke_power` 没有成本参数）。可选开启 `charges` 或 `faith_cost` 作为"世界规则"（在 `world-rules` 中可开关，开关属于 `data_hash`）。
- **限额**：`max_active_per_kind` + `MAX_HAZARDS` + `MAX_WEATHER_CELLS` 三层；超限 `Refused(TooManyHazards)`，不静默丢弃（对应 13 §"失败也进冷却"与 12 的全序语义）。
- **持续时间不由"按住鼠标"驱动**：WorldBox 的持续神力靠每帧重触发（`docs/game-api-notes.md:237-244`），没有强度参数——草案 15 M10 的教训明确说"神力按帧触发在高倍速下次数与模拟步脱钩，要改为按模拟步触发"（草案 17 `:64`）。本设计用 `ttl`/`duration` 与 `strength` 参数一次成灾；`pulses` 仅作为外部 AI 接口（如 worldbox-mcp）的兼容糖，映射为对 `Aim::Drag` 的多段采样，不进入模拟语义。

### 4.4 WorldBox 内部 `GodPower` 模型与映射

`repos/32-worldbox-mcp/docs/game-api-notes.md` 是第三方对 WorldBox 0.51.2 的反编译笔记（非官方、非源码，证据等级为"中"）。要点：

- `GodPower` 资产有 5 个可驱动委托：`click_action`/`click_brush_action`（`bool(WorldTile, string)`）、`click_power_action`/`click_power_brush_action`（`bool(WorldTile, GodPower)`）、`toggle_action`（`void(string)`），另有未驱动的 `click_special_action`（`:193,308-316`）。drops/bombs 家族（rain, fire, bomb, volcano, plague, acid）用 `click_power_action`；**游戏没有强度参数**，持续效果是输入层每帧重触发（`:237-244`）。
- 笔刷在委托内部展开：委托读 `Config.current_brush_data` 并调 `MapBox.loopWithBrush`，遍历 `BrushData.pos`（`:207-212`）。半径通过克隆 `circ_<N>` 笔刷注入（`:216-229`）；桥支持 `radius 1–50`（`PowerDelegateSelector.cs:25-28`）。
- 开关类神力是全局 on/off（`is_toggle`，x/y 忽略）；`list_powers` 的 `supports_radius`/`is_toggle` 由与执行同一个选择器探针推导（`reports/32-worldbox-mcp/ESSENCE.md` 精华 6）。
- 脉冲/拖动 = 每帧一次委托 + 线性插值 + 25 s 软预算 + 四类停止（`turn_ended|world_changed|deadline|error`）并返回部分聚合（`ESSENCE.md` 精华 8；`docs/command-reference.md:48`）。
- 库存 339 个神力（`docs/command-reference.md:39`）；`AssetManager` 还有 `spells`/`disasters`/`terraform` 等未接库（`docs/game-api-notes.md:45-66`）。

| WorldBox 概念 | 本设计对应 | 取舍 |
|---|---|---|
| 5 种委托 | 一个 `handler` 枚举 + `PowerDef.require/preview` 数据 | 委托函数指针不可序列化、不可预览；我们用"数据描述 + 单一分发" |
| `Config.current_brush` 全局隐式半径 | `PowerOp.radius` 显式字段 | 避免全局可变状态并发干扰（WorldBox 靠全部主线程串行规避） |
| 无强度参数 | `PowerOp.strength`（0–1000） | 没有强度就无法做"小雨/暴雨"与平衡；但默认值保持简单 |
| `pulses`/拖动 | `Aim::Drag{to}` + 天气体沿路径生成/移动 | 跨 tick 语义显式、可存档 |
| toggle（全局开/关） | `set_weather(manual/automatic)`、`world-rules` 开关 | 全局规则与神力分离，规则改 `data_hash` |
| 每帧重触发 | 显式 `ttl` + tick | 修复高倍速脱钩（草案 15 M10） |
| `isTemplateAsset` 过滤 `$`/`_` | `wb_data` 校验器拒绝未知字段、模板 id 以 `_` 开头且不进注册表 | 防内容漂移 |

### 4.5 Ashfolk 与 Stella Dei 的改场工具

**Ashfolk**（`repos/01-ashfolk/src/simulation/powers/`，29 个神力）：
- 统一签名 `PowerHandler<Id>(target: PowerTarget{seconds, strokeStartHeight, x, z}, parameters, services) -> PowerOutcome`（`power-handler.ts:9-41`）；参数由 zod schema 定义并带默认值/范围/标签供参数面板自动生成 UI（`content/powers.ts:27-587`；`reports/01-ashfolk/REPORT.md:330`）。
- `seconds` 是本次调用覆盖的真实时长（点按 0、笔刷为帧 dt），所以 `raise/lower` 抬升量 `= (14 + 0.25×radius) × (strength/0.6) × seconds`（`land-powers.ts:20-24,63-78`）；`beginStroke` 在起点先施加 `FIRST_STROKE_SECONDS = 1/30` 秒。**问题**：用墙钟秒推进，暂停时拖笔刷仍会塑形（`simulation.ts:732-742`、`reports/01-ashfolk/REPORT.md:331`）。本设计改为命令内的固定 tick 量或 `Aim::Drag` 每 tick 采样。
- 地形原语：`brushFalloff(d,R)=0.5+0.5cos(d/R·π)`、`raiseTerrain`（连带 `firmUpDriedLakebed`）、`flattenTerrain`、`smoothTerrain`、`carveCrater`、`swellCone`、`shakeTerrain`（`terrain-editing.ts:74-76,91-142,144-164,185-220,275-332`）；每次改高度调 `world.finishHeightEdit` 使 `heightVersion += 1` 并标脏。本设计把"改高度"收敛为 `TerrainEdit` 批 + `edit` 一次 revision，由 `EditLog` 通知（草案 03 §7.3）。
- 注册分散代价：作者自述新增一个神力要改 4 处（`content/powers.ts`、`power-registry.ts`、`power-icons.ts`、图标资产映射），元素交互按"对"硬编码（`docs/plan.md:48-79`，`reports/01-ashfolk/REPORT.md:418`）。本设计：**单一** `powers.ron` + `handler` 枚举；图标名写在条目里、测试清单由注册表生成（草案 14 §2 已有此要求）。

**Stella Dei**（7 个编辑器式工具，`reports/05-stella-dei/REPORT.md:293-305`）：`EmitWater`/`DrainWater`/`PlaceVegetation`/`PlaceLife`/`RaiseTerrain`/`LowerTerrain`/`None`；`RaiseTerrain` 对选中点 `elevation += 0.4`、6 邻居 `+=0.2`，上限 `radius+20`（`play.zig:633-642`）；`Deluge` 面板把 `waterVaporMass` 全量注入 5,000,000。特点：**作用的是连续场（温度/水/水汽/植被）而非格对象**，立即触发全量重算（`play.zig:684-692`）。可取的点：工具只改场、物理自己传播（天气体也是"改天气场，让模拟自己降水/起火"）；不取的点：无命令记录/无预览/无撤销、GL 耦合无法无头（`reports/05-stella-dei/SUMMARY.md` 避坑）。

### 4.6 撤销与回放

- 草案 12 §9：`History` 以 8 KiB 不可变页内容寻址，`snaps: BTreeMap<Tick, SnapshotRef>`，`cap_pages = 4096`（32 MiB），`undo(n)` 取倒数第 n 个根、`split_off` 丢弃分叉、`on_undo` 清理 `facts.tick > target`、`motions`、`pending` 并 `epoch+1` 作废在途（`:383-418`）。草案 11 `:515` 规定"只撤销玩家命令（投放、神力、拆除），不撤销模拟自身演化"。
- 本设计的落实：每条成功 `PowerOp` 在 `apply` 完成后向 `History` 压一个根（`history.snap(tick, world)`）；`Undo(n)` 回滚到目标根，**天然**清掉该命令产生的 `Hazard`/`WeatherCell`/`ScheduledOp`/`TerrainEdit`（因为它们在世界状态与 `History` 快照里）。`HazardId`/`WeatherId` 的高水位随快照回滚（否则回放无法逐字节一致）；`History` 之外不得有随机状态残留（RNG 是 `(seed, sys, entity, tick, salt)` 纯函数，无需保存）。
- 禁止：撤销"自然产生"的灾害（没有对应命令，`History` 里没有根）；只能通过神力"解除/取消"（`CancelHazard`），或撤销到包含该自然灾害之前的根（会连带撤掉之后的玩家命令——UI 应提示）。
- 回放：`PowerOp` 作为 `Command` 入回放日志（草案 12 §5），`replay --seed --ticks --commands script.jsonl` 重放；预期新增测试 `replay_hazards_threads_1_vs_8`、`replay_undo_after_meteor`、`replay_storm_batch_1_2_5`。`world_hash` 必须覆盖 `Hazards`、`WeatherState`、`WeatherCell`（按 id 排序）、`PowerState.last_used`（若冷却影响行为）；不进哈希：渲染缓存、派生的 `Cue`（当 tick 清空）、`fx` 队列。

### 4.7 神力命令状态机与预览/执行

```text
 视图：PowerTool 选中 → radius 光标 → 悬停：只读 resolve()（返回 bbox + affected 估算 + Refuse 原因）→ 显示命中预览/红圈
        │ 按下 / 拖动（每 tick 采样） / 松手
        ▼
 Command{seq} ──▶ 阶段1 apply_commands ──▶ 去重(seq<=last_seq → Duplicate)
        │
        ├─ resolve() 失败 ──▶ Refused(reason) ──▶ Fact::PowerRefused ──▶ HUD 提示原因（01 §2.6）
        │
        └─ resolve() 成功 ──▶ 检查冷却/限额/信仰成本 ──▶ 成功：apply()
                                   │                        ├─ 立刻类：edit 批 / 改 field / spawn
                                   │                        ├─ 持续类：Hazards.spawn(Pending→…)/WeatherCell
                                   │                        ├─ 延迟类：ScheduledOp{at_tick}
                                   │                        └─ 记录 History 根 + Fact::PowerUsed
                                   └─ 超限/冷却中 ──▶ Refused(TooManyHazards/OnCooldown{until})
```

```rust
// wb_sim::power
pub fn apply_commands(w: &mut World, cmds: &[Command]) {
    for c in cmds { // 已按 seq 升序；去重
        if c.seq <= w.last_seq { w.receipts.push(Receipt::Duplicate(c.seq)); continue; }
        w.last_seq = c.seq;
        match &c.kind {
            CommandKind::Power(op) => {
                let r = powers::resolve_and_apply(w, op, c.seq);
                w.receipts.push(r);
                w.history.snap(w.tick, w);   // 只对 Applied 压根（草案 12 §9）
            }
            // Pause/Step/Speed/Undo/Load/SwitchWorld/Export 同草案 12 §5
            _ => { /* 草案 12 既有分派 */ }
        }
    }
}

// 纯函数：预览与执行共用（返回"做什么"而非"已经做了"）
pub fn resolve(w: &World, op: &PowerOp, tick: Tick) -> Result<Resolution, RefuseReason> {
    let def = &w.data.powers[op.power];
    if !in_bounds(op.center, w.map.size()) { return Err(RefuseReason::OutOfBounds); }
    if let Some(until) = w.power_state.cooldown_until(op.power) { if tick < until { return Err(RefuseReason::OnCooldown { until }); } }
    if w.hazards.count_kind(def.hazard_kind()) >= def.max_active_per_kind as usize { return Err(RefuseReason::TooManyHazards); }
    for req in &def.require {
        if !check_require(w, op, req) { return Err(req.refuse_reason()); }
    }
    Ok(build_resolution(w, op, def))   // 纯计算，不写 world
}
```

### 4.8 验收测试（神力）

| 编号 | 组 | 构造 | 断言 |
|---|---|---|---|
| T-PW-01 | 触发 | `PowerOp::Volcano` 于旱地、`strength=600` | 回执 `Applied{affected>0, hazard:Some}`；`History` 根数 +1；`Fact::PowerUsed` 恰一条 |
| T-PW-02 | 阻止 | 同命令但落水格 | `Refused(NotOnLand)`，无 `Hazard`、无 History 根、`Fact::PowerRefused{reason: NotOnLand}` |
| T-PW-03 | 预览一致 | 同一世界同一 tick，先 `preview()` 再 `apply()` | `preview.affected == apply.receipt.affected`、`preview.bbox` 与实际 `EditLog` bbox 一致 |
| T-PW-04 | 冷却 | 连续两次 `volcano` 同 tick | 第二次 `Refused(OnCooldown{until})`；到 `until` 后成功 |
| T-PW-05 | 上限 | 连续生成 33 个 `Hazard`（不同 kind/半径） | 第 33 个 `Refused(TooManyHazards)`；`Hazards.list.len() == 32` |
| T-PW-06 | 撤销 | 施放 `meteor` 待其落地后再 `Undo(1)` | `world_hash` 等于"未施放 meteor"的分支（同 tick 重放对照）；无残留弹坑/火/`Hazard` |
| T-PW-07 | 撤销边界 | 自然灾害（自然雷击）发生后 `Undo(1)` 到命令前 | 事件被回滚到目标 tick 之前（按 `facts.retain(tick<=target)`）；之后事实重新演化一致 |
| T-PW-08 | 回放 | 含 10 种神力（含落雷/陨石/龙卷风/火山/海啸/瘟疫/末日）脚本，threads 1 vs 8、batch 1/2/5 | `world_hash` 相同；首个分歧定位格式 `diverge tick=… phase=… entity=Hazard(id) …`（草案 12 §10） |
| T-PW-09 | 输入校验 | `radius=0`（用默认）、`strength=0`、越界 center、未知 `PowerId`（加载期拒绝）、`params` 超范围 | 越界 `OutOfBounds`；超范围 `InvalidParams` 或 clamp（由 `Range` 的 `clamp` 标志决定并写进 `validate()`；默认 `InvalidParams` 以防静默） |
| T-PW-10 | 参数面板 | 从 `wb_data` 读 `PowerDef` 生成 UI 控件 | 每个 `Range` 都有 default/min/max/unit；注册表测试断言每个 power 有图标、三组测试（14 §2） |

### 4.9 证据锚点

- 草案：`12-确定性存档与重放.md:215-238`（`CommandKind::Power(PowerOp)`、去重）；`:383-418`（撤销）；`11-UI与图标设计规范.md:314-331`（14 项必备神力图标）、`:515`（只撤销玩家命令）；`01-需求与约束.md:66-68`（神力清单与四项必填）；`17-参考资料与学习清单.md:64`（按模拟步触发）。
- worldbox-mcp：`repos/32-worldbox-mcp/docs/game-api-notes.md:187-244,308-320`；`repos/32-worldbox-mcp/docs/command-reference.md:39,48`；`reports/32-worldbox-mcp/ESSENCE.md:45-66`；`reports/32-worldbox-mcp/REPORT.md:737`（"新增 GodPower 资产即可被发现/执行"的最小侵入点）。
- Ashfolk：`repos/01-ashfolk/src/simulation/powers/power-handler.ts:9-41`；`power-registry.ts:36-77`；`content/powers.ts:27-587`；`world/terrain-editing.ts:74-164,275-332`；`simulation.ts:644-648`（墙钟）；`reports/01-ashfolk/REPORT.md:327-339,418`。
- Stella Dei：`reports/05-stella-dei/REPORT.md:293-305`；`repos/05-stella-dei/src/states/play.zig:87-99,616-653,633-642`。

---

## 5. 神话与超自然系统

### 5.1 边界与与 08/05 的接口

- 08 已定义：每个人有 `culture: CultureId`、`faith: Option<FaithId>`、`skills`，聚落文化是成员众数（`08 §4`，`:170`）；信仰/技艺传播有四条路径（随成员、共同活动、贸易、传授）。本章**不推翻**：`FaithId` 指向 `wb_data::faiths.ron` 的条目；新增的只是"神祇—信仰—神力"的反馈层（`Favor`、祝福/诅咒、神话生物、遗迹、末日）。
- 05 已定义神话生物 6 种（`dragon/kraken/cyclops/vulture/jiao/roc`）、`altitude`、伤口 3→Rest/6→死（`05 §6.1`，`:318`）、投放初始 `hunger=0.45`（`05 §3.2`）。本章只定义"谁召唤/何条件/上限/离去冷却"，不改其状态机。
- 铁律 7：`deities.ron`、`faiths.ron`、`blessings.ron`、`relics.ron`、`dooms.ron`、`ruins.ron`、`myths.ron` 全在 `wb_data` 启动校验；模拟代码不得出现 `if faith == "storm_cult"`。可借鉴 FMG：宗教类型 `Folk/Organized/Cult/Heresy`、神名由文化+神名基（`Names.getCultureDeity`）生成、起源树 `origins` 可多父（`reports/25-fantasy-map-generator/REPORT.md:230,250,359`）。
- 偶像与叙事：所有神话事件写 `Fact`（`FaithFounded`、`Miracle`、`Curse`、`RelicFound`、`DoomStage`、`DoomEnded`），供编年史/LLM 叙事层只读引用（与 04 册的 LLM 边界一致）。

### 5.2 数据驱动 Schema（RON 片段）

```ron
// assets/deities.ron
Deity(
  id: "tempest", name: "霆父", domains: [Storm, Sea], temperament: -20, // -100 暴戾 .. +100 仁慈
  favored_powers: ["lightning", "rain", "tsunami", "tornado"],
  hated_powers: ["drought", "fire"],
  blessing_pool: ["storm_mark", "sailors_luck"], curse_pool: ["drowned_harvest", "black_sky"],
  origin: "sky",
)
// assets/faiths.ron
Faith(
  id: "storm_cult", name: "雷祀", kind: Folk, parent: None, deity: "tempest",
  shrine: "altar_storm",            // 建筑 id（07 表）
  conversion: Conversion(contact_permille: 12, miracle_permille: 35, trade_permille: 4, witness_radius: 24),
  decline: Decline(no_shrine_seasons: 6, favor_decay_per_season: 6, heretic_permille: 2),
  ritual: Ritual(period_seasons: 1, at: Shrine, needs: None, favor_gain: 3, piety_gain: 1),
  miracle_threshold: [(60, "rain"), (85, "heal_city")],
  neglect_curse: [(40, "drought", 400), (70, "lightning", 1)],
  icon: "icon_faith_storm", color: "#6fa8ff",
)
// assets/blessings.ron
Blessing(
  id: "storm_mark", name: "雷纹", kind: Bless, scope: Person, duration_ticks: 1200, max_stack: 1,
  modifiers: [FireResist(300), SightMult(1150), SailSpeed(1100)],
  spread: Contact { permille: 2, hops: 2 }, cures: ["black_sky"], icon: "icon_bless_storm",
)
// assets/relics.ron
Relic(id: "tide_pearl", name: "潮珠", slot: Held, passive: ["sailors_luck"], curse_if_unfaithful: "drowned_harvest",
      durability: 600, origin: Ruin, icon: "icon_relic_pearl")
// assets/dooms.ron
Doom(id: "ragnarok", name: "诸神黄昏", requires: [YearAtLeast(40), FaithCountAtMost(2), DisasterCountAtLeast(6, 12000)],
     stages: [
       Stage(after_ticks: 0,    ops: [PowerOpSpec("coldwave", at: Global, strength: 900)]),
       Stage(after_ticks: 600,  ops: [PowerOpSpec("volcano", at: RandomLand, strength: 900)]),
       Stage(after_ticks: 600,  ops: [PowerOpSpec("meteor_shower", at: LargestSettlement, strength: 800)]),
       Stage(after_ticks: 1200, ops: [PowerOpSpec("set_sea_level", delta_dm: 60)]),
     ],
     end_after_last: true, chronicle: "doom_ragnarok")
```

**`validate()` 新增规则**（启动即失败）：
1. `faith.deity`、`shrine`、`favored_powers`/`hated_powers`、`miracle_threshold[].power`、`neglect_curse[].power` 均存在；`temperament ∈ [-100,100]`；`threshold` 组按 favor 升序且 ≤ 100。
2. `parent` 无环；`kind == Heresy` 必须有 `parent`；`Folk` 不允许 `parent`；`Cult` 允许。
3. `blessing.cures` 引用的 curse 存在且 `kind == Curse`（反向对称校验，借鉴 05 §4.2 关系表对称性）。
4. `relic.passive`/`curse_if_unfaithful` 在 `blessings.ron`；`doom.stages[].ops` 里的 power 存在且**不是** `undo`/`pause`/`step`/`speed`/`doom_start`（防递归末日）；`doom.requires` 的枚举合法。
5. 文本/图标 id 唯一，图标在 11 §4.4 图标表中（与 14 §2 注册表测试联动）。

### 5.3 神祇、信仰与 Favor（神力/神恩）

**`Favor`（神恩/神怒）模型**：每个 `FaithId` 维护 `favor: i16`（-100..=100，默认 0）与 `last_ritual_season`，存于 `FaithState`（`BTreeMap<FaithId, Faith>`）。变化来源：

| 事件 | 变化 | 说明 |
|---|---|---|
| 神迹（信徒目睹神力） | `+2..+10`，按 `power` 是否在 `deity.favored_powers`；`hated_powers` 则 −同值 | 神力 `resolve` 时查询 `radius` 内有该信仰信徒的聚落（成员在 `radius` 内计数），写 `Fact::MiracleWitnessed`；参考 Ashfolk 闪电教火（`lightning.ts:51-59`）与"信仰影响学习/出生"（`report:300-307`） |
| 灾难降临于信徒 | 依 `deity.temperament`：暴戾神 `favor+`（敬畏）、仁慈神 `favor−`；`domains` 匹配（风暴神见雷暴）+ | 世界事件驱动，不消耗随机 |
| 祭祀 `ritual` | 每季在 `shrine` 有 ≥1 信徒在场：`+favor_gain`，信徒 `piety+1` | 每季结算，遍历聚落 |
| 忽视 | 连续 `no_shrine_seasons` 季无 shrine/无仪式：每季 −`favor_decay_per_season`，并累计 `neglect` 计数 | 归零后开始检查 `neglect_curse` 阈值 |
| 异端/背教 | 见 5.3 传播规则 | 改信至异端记 `Fact::HeresyEmbraced` |

**主动奇迹/天谴**：季末按 `favor` 达到 `miracle_threshold` 自动发出一次免费 `PowerOp`（`origin = Faith{faith}`，在最近圣地中心，`seed = stream(seed, FAITH, faith_id, season_tick, 0)`），并 `favor −= 该奇迹阈值/2`（避免无限刷）；`favor` 低于 `neglect_curse` 阈值（如 40/70）时，以同样方式发出惩罚 `PowerOp`。**这保证了信仰系统对世界的所有作用都走 4.1 的同一命令通道**——可回放、可预览（面板显示"下季可能天谴"）、可被玩家用神力对抗。

**信仰生命周期 FSM（对照 FMG 的 Folk/Organized/Cult/Heresy）**：

```text
   ┌──────────┐  有圣地 + 信徒≥12 + 神迹≥1  ┌───────────┐  favor≥60 且与文化同化      ┌────────┐
   │  Folk    │ ─────────────────────────▶ │ Organized │ ──────────────────────────▶ │  Cult  │
   │ (草根)   │                            │ (建制)     │ ◀────────────────────────── │ (秘教) │
   └────┬─────┘                            └─────┬─────┘     排斥/孤立 (favor 低)        └───┬────┘
        │ 无信徒 2 年 / 圣地全毁                  │ 母教分裂 (parent 保留, origin 树)        │
        ▼                                        ▼                                          ▼
   ┌──────────┐                            ┌───────────┐   接触+教义冲突   ┌──────────┐
   │ Extinct  │◀─── 信徒=0 ─────────────── │  Heresy   │ ◀─────────────── │ 母教传播  │
   └──────────┘                            │ (异端)     │                  └──────────┘
                                           └───────────┘
```

**传播与预算（借 FMG 的统一扩张框架思想，但不做 Voronoi Dijkstra）**：
- 个人 `faith` 仅在四类事件上改变（与 08 §4 既有路径一致）：① 随成员（迁居/婚配/拓荒带走自身 faith）；② 共同活动（同工单/同住房/同设施在场，每周期以 `contact_permille` 判定改信：`stream(seed, FAITH, min(pid), tick, salt)`）；③ 贸易交付回执（`trade_permille`）；④ 神迹目睹（`miracle_permille`，带 `witness_radius`）。改信时若新信仰是异端且原信仰是母教，记 `Fact::HeresyEmbraced`（供 08 的 `grievance`/`motions` 使用）。
- `favor` 高时 `conversion` 权重 ×`(1 + favor/200)`；有圣地（`consecrate` 或建造）使 `contact_permille×1.5`。参考 FMG 的成本思想（异文化/异国各 +10、异端跨教 +2000 的成本差，`reports/25-fantasy-map-generator/REPORT.md:218-219`）——在本作中对应"跨 `CultureId` 改信成本 ×2、异端改信成本 ×4"。
- **性能**：抽象乡民（20 万）不逐人跑信仰传播；做**聚落粒度**的 `faith_share: SmallVec<(FaithId, u16)>`，仅在具名个体上跑逐人改信。WX 给 08 加派生字段 `derived.faith_share`。见 §7.1 分频表。

**Favor 的存储与存档**：`FaithState { favor: BTreeMap<FaithId, i16>, last_ritual: BTreeMap<FaithId, u16>, faiths_alive: BTreeSet<FaithId> }` 进存档段 21（WX-33）与 `world_hash`。

### 5.4 神话生物召唤

- 召唤神力：`PowerOp::SummonMyth { species, count }`（`power.id = "summon_dragon"` 等，或统一 `summon_myth` + `params[0]=species 索引`）。位置准入复用 05 §6 的栖息/休息地要求：龙（悬崖/废墟）、海怪（深海 `depth ≥ 20`）、独眼巨人（荒野）、峰巅鹫（alpine 巢）、蛟龙（`depth ≥ 4` 连通水）、鹏（高峰）；不满足 `Refused`。
- 初始状态：`hunger = 0.45`（05 §3.2 前作证据：投放时龙饥饿从 0 起需 42 秒才觅食）；`altitude` 初始由地形决定（龙 60、鹏 200）。
- 上限与节奏：每图同类 `species.ron.myth.max_active`（建议龙 1、海怪 1、独眼巨人 2、鹏 1、蛟龙 2、鹫 2）；召唤后 200 tick 内不得再召唤同类（冷却）；`Leave` 后 400 tick 才可再召唤。数量**只由投放与剧情事件改变**（不繁殖，05 §6.1）。
- 信仰加成：若召唤点 `radius` 内有该生物所属 `domain` 的圣地，召唤冷却 ×0.5、初始 `hunger = 0.35`（`[设计]`，让信仰影响玩法但不强制）。
- 神话生物与灾害互动：`volcano`/`tornado`/`flood` 等 `Cue::Hazard` 同样进入 05 的抢占表（优先级 3）：龙 `altitude > 5` 遇火山灰不强制退，但 `LowFly` 不进入 `Hazard` 危险区；海怪遇海啸 `Submerge` 提前；这些是 05 状态机的边条件，本章只给 `Cue::Hazard` 的 `kind/radius/ttl` 字段（WX-28）。
- 事件：`Fact::MythSummoned { id, species, by }`；`Leave` 类事件归入 05，本章不重复。

### 5.5 遗迹与神器

- **遗迹（Ruins）**：`ruins.ron` 定义 `Ruins(id, name, biome, min_elev, footprint, relic_slot, relic_id, icon)`；创世时由 03 的可选步骤（`plan_ruins`，参考 Ashfolk `planMonuments` 的 160 候选/间距 520 m/离岸余量 60 m，`generation/monuments.ts:20-30`）放置，或由 `PowerOp::ruin_relic`/末日生成。遗迹不占每格新字段：用稀疏表 `Ruins: BTreeMap<RuinsId, Ruin{kind, cell, state: Standing|Damaged|Rubble, relic: Option<RelicId>}>`，占格用既有 `flags` 新位 `RUIN`（建议 `flags` bit 7 之外的位或 `rsv`，见 WX-02）。
- **灾难破坏矩阵**：借 Ashfolk 的"纪念碑 × 灾难类型 × 强度 → 三档损坏（Leaning/Fallen/Rubble）概率表"（`monument-damage.ts:3-80`、`content/monuments.ts`：`RUINATIONS` 对每种 `MonumentPiece` 给 3×n 概率表；`ruinMonuments` 写 warning，`monument-shock.ts`）。本作：`ruins.ron` 的每个遗迹给 `damage_odds[catastrophe][strength_tier]`；`earthquake/explosion/meteor/nuclear` 触发，`volcano/flood/tsunami` 增加 `kind`；损坏改变 `state`，`Rubble` 时释放 `relic` 到地面（`Location::Ground(PileId)`），可被个体拾取（走 `custody::transfer`）。
- **神器（Relic）**：`RelicId` 指向 `relics.ron`；运行时实例 `RelicInstance { relic, holder: Location, durability, curse_active: bool }`，`Location` 复用 02 §3.5 的枚举（手、仓库、地面、船、已消耗）。效果：
  - 持有者/所在聚落获得 `passive` 祝福（见 5.6）；
  - `curse_if_unfaithful`：持有者 `faith` 与 `relic.faith` 不同时生效（每季检查，改信后触发）；
  - 耐久：灾难对遗迹/持有物的 `durability` 扣减；归零 → `Rubble`/`Consumed`，写 `Fact::RelicLost`。
- 获取：遗迹 `Rubble` 释放；`PowerOp::relic_grant`；末日/神话事件奖励（可后置）。

### 5.6 祝福/诅咒的传播

**Modifier 模型**：

```rust
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Modifier {
    pub blessing: BlessingId,      // blessings.ron 条目（kind = Bless | Curse）
    pub scope: Scope,              // Person(PersonId) | Household(HouseholdId) | Settlement(SettlementId) | Cell(Cell) | Realm(RealmId)
    pub expires: Tick,             // duration_ticks
    pub stacks: u8,                // 0..=max_stack
    pub source: ModifierSource,    // Power{seq} | Faith{faith, deity} | Relic{id} | Spread{from}
    pub hops_left: u8,             // spread.hops
}
```

- **生效方式**：在读取点乘/加（不写回实体字段）：`effective_stat = base × Π(1 + mod.multiplier) + Σ mod.add`。可修改的数值：`FireResist`、`DiseaseResist`、`GrowthMult`、`FertilityMult`、`DefenseMult`、`SailSpeed`、`SightMult`、`LuckPermille`、`BirthPermille`、`LearningPermille`（参考 Ashfolk 的 `faith` 影响学习/出生，`report:300-307`）。
- **传播（接触/地面/水）**：
  - `spread: Contact { permille, hops }`：宿主与目标在"同一格/同户/同工单/贸易交付"事件上，每季以 `permille` 概率传递给未感染者；`hops_left -= 1`，到 0 停止（层次上限防止全图感染；参考 05 `Message.hops` 的去重/`expires` 思路）。
  - `spread: Ground { radius, permille }`：诅咒之地点 `Cell` scope；个体进入该格 `permille` 概率获得；每季 `radius` 内衰减。
  - `spread: Water { speed }`：沿 04 §3.4 的水体连通分量传播（复用并查集，只有同分量格能被污染）。
  - 传递判定用 `stream(seed, FAITH, min(src_id, dst_id), tick, salt)`（与 08 §4 `CULTURE` 的"取较小 ID 保证一次接触只消耗一个随机数"同一手法）。
- **解除**：`heal`/`bless` 的 `cures` 列表；`Faith` 的 `ritual`；时间到期；改信（`curse_if_unfaithful` 反向：离开信仰触发诅咒而不是解除）。
- **可逆与一致性**：Modifier 是独立表（不散写在 `Person` 字段里）；`Roster` 不新增列，读取处通过 `Modifiers::for_person(pid)` 查询（可为空）；避免 Neighborly 那种"删除特质后残余社会规则"的可逆漏洞（`reports/27-neighborly/SUMMARY.md:28`）——`expires` 到期/移除时只从表删除本条并记 `Fact::ModifierEnded`，不做"反向 apply"。
- **概率倾向的借鉴**：Neighborly 的 `LifeEvent.get_probability()` 用"带否决的算术平均"（>0 累加，==0 否决，<0 忽略，基率计 1 项；`life_event.py:288-318`）。本设计只在"是否触发诅咒传播/天谴"这类软事件上采用同构的**否决式打分**（如 `cures`、`faith` 相同直接否决），但**必须**加冷却/互斥（`last_fired`、每季一次、`max_active`）——Neighborly 的坑正是"纯概率阈值缺少冷却与互斥"导致高频离婚（`reports/27-neighborly/SUMMARY.md:29`）。

### 5.7 末日事件

- **定义**：`dooms.ron` 的 `Doom` 由 `requires`（纯谓词）与 `stages: [Stage{after_ticks, ops: [PowerOpSpec]}]` 组成；`PowerOpSpec` 是 `PowerOp` 的模板（`at: Global | RandomLand | LargestSettlement | Capital | RandomSea | NearestShrine` 等由 `stream(seed, DOOM, doom_id, stage_index, 0)` 解析成具体坐标）。
- **启动**：`PowerOp::doom_start(doom_id)`（玩家）或 `DoomSystem` 每 40 tick 检查 `requires` 自动触发（自然末日，默认 `auto = false` 由世界规则开启）。同一世界同时至多 1 个 `DoomRun`；启动写 `Fact::DoomStarted`，`DoomRun { doom, stage: 0, next_tick, cancelled: false }` 进存档与 `world_hash`。
- **推进**：每 40 tick 检查 `tick >= next_tick` 且该阶段条件满足 → 把该阶段 `ops` 解析为若干 `Command` 塞进 `ScheduledOp` 队列（`at_tick = tick`），`stage += 1`，`next_tick = tick + after_ticks`。所有效果仍然走 4.1 的同一通道（所以能预览、能落存档、能回放）。
- **不可撤销**：`DoomRun` 活跃期间，`Undo` 目标早于 `DoomStarted` 的根时被 `Refused(NotAllowedInState)`（或要求额外确认并回滚 doom 状态与所有派生灾害）；末日进行中 `doom_start` 二次调用 `Refused`。
- **结束**：最后一阶段后 `end_after_last` → 写 `Fact::DoomEnded{survivors, dead, hazards}`；`DoomRun` 清空；后续若玩家想恢复，只能开新世界/读档。
- **海平面**：阶段 `set_sea_level(delta_dm)` 依赖 03 行 29 的 `sea_level_dm`（现为固定 0，"保留给海平面神力"），需要新增 `EditKind::SetSeaLevel`（WX-04）与全图重算（03 §4.7 海岸/§4.10 生境/04 §3.1 水深）；首版可**不实现**海平面，改用 `tsunami` + `flood` 的多次组合近似（开放问题 Q2/Q7）。
- **FSM**：

```text
   ┌─────────┐  PowerOp::doom_start / 自然 requires 满足   ┌─────────┐
   │ Dormant │ ──────────────────────────────────────────▶ │ Running │
   └─────────┘                                              │ stage=k │
                                                            └────┬────┘
                                 每 40 tick：stage 阈值到 → 推进 ops / stage+1
                                                                 │
                          ┌──────────────────────────────────────┼────────────────────────────┐
                          ▼                                      ▼                            ▼
                   ┌────────────┐                     ┌─────────────────┐          ┌──────────────┐
                   │ Running    │                     │  End (Done)     │          │ Cancelled    │
                   │ (继续/等待) │                     │ Fact::DoomEnded │          │ 仅调试/测试    │
                   └────────────┘                     └─────────────────┘          │ (不回滚世界)   │
                                                                                    └──────────────┘
```

### 5.8 验收测试（神话/信仰）

| 编号 | 组 | 构造 | 断言 |
|---|---|---|---|
| T-MY-01 | 触发 | 信仰 A 聚落 1 季内被自然雷击（`lightning` 神力在附近） | `Favor[A]` 按 `favored_powers` 上升；`Fact::MiracleWitnessed` 记 1 条 |
| T-MY-02 | 阻止 | 同样神力作用于无人/无 shrine 聚落 | 无 Favor 变化；不产生 `Miracle`；神力本身仍成功 |
| T-MY-03 | 奇迹自动触发 | `Favor[A] ≥ 60` 且季切 | 下季在最近圣地发出一次免费 `PowerOp`（`origin=Faith{A}`），`Favor` 减半；同一季不重复 |
| T-MY-04 | 天谴 | 连续 6 季无 shrine 无仪式 | `Favor` 降到 40 以下后按 `neglect_curse` 发出惩罚 `PowerOp`；`Favor` 下限 −100 |
| T-MY-05 | 改信传播 | 两聚落接触 10 年同工单 | `faith_share` 随 `contact_permille` 变化且仅来自接触事件；`stream` 键取 `min(pid)`（08 §4 风格） |
| T-MY-06 | 符号对称 | `blessings.ron` 中 `cures` 引用的 curse 反向存在；`faith` 的 `parent` 无环 | `validate()` 通过；破坏一条时启动 `panic!`（测试） |
| T-MY-07 | 神话召唤 | `summon_myth(dragon)` 于悬崖；两次连点 | 第一次 `Applied`，龙初始 `hunger=0.45`；第二次 200 tick 内 `Refused(OnCooldown)`；同图第 2 条龙被 per-kind 上限拒绝 |
| T-MY-08 | 遗迹/神器 | 地震 `M=8` 震塌遗迹 | 依 `damage_odds` 掷出 `Rubble`；`relic` 落地面；被个体拾取后 `Location::Person`；`Fact::RelicFound` 一次 |
| T-MY-09 | 祝福传播 | 祝福 `Contact{permille=200, hops=2}` 给 A（家庭 4 人 + 邻居 3 人） | 传播不超过 2 跳；每跳每季一次判定；同一次接触仅消耗一个随机数；`expires` 后全部移除且无残留（对 Neighborly 坑的回归测试） |
| T-MY-10 | 诅咒不可逆 | 祝福 `cures` 命中诅咒 | 诅咒 Modifier 移除；`Fact::ModifierEnded` 一次；移除后 `effective_stat` 恢复 `base` |
| T-MY-11 | 末日 | `doom_start("ragnarok")`，跑完 4 阶段 3000 tick | 每阶段 `PowerOp` 均产生对应 `Hazard`/`Weather`；`Fact::DoomEnded` 恰一次；`world_hash` 与同脚本重放一致 |
| T-MY-12 | 末日撤销 | 末日进行中 `Undo` 到启动前 | `Refused(NotAllowedInState)`；`DoomRun` 仍在；世界未回滚 |
| T-MY-13 | 回放 | 含 `Favor` 自动奇迹的 4000 tick 世界 threads 1 vs 8 | `world_hash` 相同 |

### 5.9 证据锚点

- 草案：`08-文明经济与政权.md:168-198`（文化/信仰/技艺、传播四路径、贸易是疫病通道）；`05-生物与神话生物AI.md:310-420`（神话生物状态机、伤口 3/6、`hunger=0.45`）。
- FMG 宗教（类型/异端/起源树/扩张成本/神名）：`reports/25-fantasy-map-generator/REPORT.md:218-219,230,250,359`；`repos/25-fantasy-map-generator/src/model/society/religions-generator.ts`（`generateFolkReligions`/`generateOrganizedReligions`/`specifyReligions`/`expandReligions`/`generateHeresies`）。
- Ashfolk 信仰与神迹：`reports/01-ashfolk/REPORT.md:301,304-307`（`faith` 初值 30 上限 100、每日向 30 漂移；`learning` 含 `faith×0.05`；生育含 `faith×0.004`；闪电 `teachFire`）；`repos/01-ashfolk/src/simulation/powers/lightning.ts:51-59`。
- 遗迹破坏：`repos/01-ashfolk/src/simulation/world/monument-damage.ts:3-80`（`CATASTROPHE_NAMES`、`RUINATIONS` 概率表、`Catastrophe`）；`simulation/powers/monument-shock.ts`；`generation/monuments.ts:20-30`。
- 否决式概率与可逆漏洞：`repos/27-neighborly/src/neighborly/life_event.py:288-318`；`reports/27-neighborly/SUMMARY.md:28-29`。
- Gaia Maker 的"空瘟疫入口"反例：`repos/02-gaia-maker/src/planet/plague.rs:36`（`cause_plague_random` 空函数）。

---

## 6. 生态/文明反馈

### 6.1 灾后生态演替

- **统一扰动入口**：`wb_world::disturb(cell, cause: DisturbCause, tick)`（新 API，WX-15），`DisturbCause ∈ {Fire, Flood, Lava, Crater, Landslide, Snow, Blight, Harvest}`。它只做三件事：写 `recover`（季度数，04 语义）、按 cause 设置 `ground_mod`（0 普通 / 1 火山灰沃土 / 2 玄武岩·裸岩 / 3 淤积沃土）与 `moist` 初值、把格加入 `Chunk.dirty`。所有灾害与神力（砍伐、爆破）都调它。
- **恢复曲线**（沿用 04 §4.5 并扩展）：`recover = years_to_mature × 4`（季度）；恢复期间每季 `recover−1`，`veg` 按比例生长，`tree` 在后 2 季长成；`ground_mod=1` 时 `veg` 再生 ×1.5，`ground_mod=2` 时 `veg` 再生 ×0.25 且需 `recover` 结束后才可成林，`ground_mod=3` 时 `moist` +40 且 1 季内 `veg` ×1.25；`ground_mod` 回 0 的条件：肥沃/淤积类在 `veg ≥ 80` 的下一季；玄武岩在 `veg ≥ 40` 的下一季（缓慢）。
- **与 Ashfolk 的取舍**：Ashfolk 用"每格哈希顶极群落 `climaxOf` + `recovering` CellSet + 访问预算 `days × size × 2 × pace` + 72 天上限"（`succession.ts:21,31,72-173`），几乎零内存；草案 04 用"`seed_bank` 概率 + `recover` 季度计数 + 6 格风媒"，语义更贴合"针叶林留种 60%、烧光就降级"。本设计**保留 04 的模型**（因为玩家需要"这一片今年能不能长回来"的确定性预期），只借 Ashfolk 的"按访问预算摊销"做性能手段：恢复中的格进入稀疏集合，每季只处理预算内（`active_recovering ≤ 2048/季`）。
- **灾后食物链**：植被减少 → 食草动物 `habitat_score` 下降 → 繁殖概率 `max(0, 1 − (N/K)²)` 下降（04 §7.3）→ 捕食者 04 §8.2 "离开空猎场"（112 步搜索、`(tick+id)%170` 节流）自动生效，不需要新增规则。
- **肥沃度**：`ground_mod=1/3` 的格在 `habitat_score` 的 `veg` 项增长更快；`Fertility` 作为可选 `Modifier`（祝福 `fertility`）也作用在同一处。

### 6.2 文明韧性

定义聚落级派生量（08 的 `Derived` 增加字段，或 wb_sim::hazard 计算缓存；不落盘，读档重算）：

```text
preparedness = clamp( 0.15×has_fire_brigade + 0.20×has_granary + 0.20×has_seawall + 0.15×has_irrigation
                    + 0.15×has_healer + 0.15×has_tech("stone_architecture") , 0, 1 )   // [设计]
resilience   = 1 − preparedness×0.5 − faith_bonus×0.2 − luck_mod      // faith_bonus = 聚落主信仰 favor/100
damage_scale = clamp(resilience, 0.3, 1.0)
```

- **作用于**：灾害对建筑/作物/人口的伤害 × `damage_scale`（对"未准备"的聚落更痛）；重建工单（07）优先级 ×`1/preparedness`；神谴（curse）不受 `preparedness` 减免，只受 `faith` 影响。
- **科技/建筑钩子**：`fire_brigade`（减少火灾蔓延/更快扑灭，参考 04 §4.4"人工扑打"与 06/07 工单）、`granary`（08 §3 仓储腐烂系数，参考 Ashfolk `granary` 0.4 腐烂系数，`reports/01-ashfolk/REPORT.md:346`）、`seawall`（海啸/洪水深度 −4 dm）、`irrigation`（干旱时 `moist` 少降 30%）、`healer`（瘟疫 `base_lethality_speed×0.5` 且治愈更快）。这些科技/建筑由 08/07 表定义，本章只引用 `derived.preparedness` 的权重表（`hazards.ron` 的 `resilience_weights`）。
- **文明韧性不改变灾害的物理传播**（火/洪/熔岩的 CA 不查 `preparedness`），只在"伤害换算"与"响应工单"两处生效——保证物理与文明解耦，便于调参与测试。

### 6.3 难民迁徙

- **触发**：聚落 `habitability < 0.3` 或 建筑毁损 > 60% 或 `Famine ≥ 2` 或 `plague` 感染且死亡 > 20% → 该聚落每季最多将 `10%` 家庭标为 `Displaced`。`Displaced` 家庭走 06 的迁居事务；个体 `presence` 置 `InTransit`（02 §3.5.2 已有 `Presence { Settled, InTransit, Homeless }` 枚举），到达后若目的地容量不足则 `Homeless`（营地；不新建字段）。
- **目的地评分**（对 `wb_path` 可达的其它聚落，按 `SettlementId` 升序取前 8 个候选，用 08 的 `score` 风格）：
  ```text
  dest_score = 2×food_surplus_norm + 1.5×same_faith + 1.0×same_culture + 1.0×capacity_free
             − 1.5×dist_norm − 2×at_war − 2×famine(Watch/Famine) − 1×plague_active
  ```
  前作证据：08 `:198` 记录商队把病带到别的聚落——难民/商队都作为 `Carrier`：若出发聚落在 `plague` 感染中，到达时有 `distant_infectivity × base_spread_prob` 概率把瘟疫带到目的地（3.9 节）。这与"贸易是疫病通道"同一钩子。
- **政治后果**：大量难民（单季 ≥ 12 户）抵达 → 目的地 `loyalty` 波动（−5）、08 §5.2 的议案/独立风险 `+`（`cross_culture_penalty`）；若目的地拒绝（`at_war` 或 `famine`），难民 `Homeless` 营地成为可被 08 收编/劫掠/建国的种子。战争/掠夺的 `raiders` 迁移本身也可复用同一路径。
- **测试**：`T-CV-01` 火山毁掉聚落 60% 建筑后 1 季内出现 `InTransit` 家庭、到达聚落库存与人口变化守恒（总人口不变，除死亡）；`T-CV-02` 无可用目的地时 `Homeless` 营地被创建且不出现在"已定居"统计；`T-CV-03` 难民带瘟疫到目的地（与 3.9 联动）。

### 6.4 饥荒与战争触发

- **饥荒**：完全沿用 08 `:115` 的 `FamineState`（`None → Watch(1) → Famine(n)`；`Famine` 只能由救济送达退出为 `Watch(0)`）；本章提供上游输入：
  - 减产：`short += crop_loss`（干旱/蝗灾/寒潮/洪水/热浪——每类给 08 的作物表乘数，参数在 `hazards.ron.crop_mult`）；
  - 神力 `abundance`/粮食 `fund` 充当"救济送达"退出 `Famine`。
- **战争触发（08 §5/§6 的 `score` 与 `motions` 的上游）**：新增/调整四个输入（在 08 的评分里作为项，不新状态机）：
  1. `Famine` 持续 ≥ 4 季：该聚落对外 `aggression +15`（"饥饿的邻居更可能开战"）；`raiders` 生成概率 ×1.5。
  2. 灾难伤亡/毁损大：`grievance` 若邻国拒绝援助（`refuse_aid` 可由 08 使节/条约定义），`grievance +10`。
  3. 难民涌入：目的地的 `unrest` 与 `independence` 风险 +（见 6.3）。
  4. 信仰：`Heresy` 在敌国传播 + `favor` 差异 → 08 的 `grievance`/`motions` 的 `evidence` 项（08 §5 的 `origin.evidence` 可以引用 `Fact::HeresyEmbraced`）。
- **测试**：`T-CV-04` 饥荒持续 4 季后宣战/袭击计数显著高于对照（种子组对照，类似 08 既有的 `three_realms_ten_settlements` 风格）；`T-CV-05` `abundance` 送达当步 `Famine → Watch(0)`（与 08 既有断言一致）；`T-CV-06` 灾后无救济的聚落 3 年内出现战争或迁徙（"灾害→历史事件"的闭环演示用例）。

---

## 7. 性能与确定性

### 7.1 更新频率、分块活跃集与预算

| 系统 | 周期（tick） | 相位 | 对象 | 预算 P95（`[设计]`，在 13 §2 的 0.30 ms environment 与 0.40 ms cycles 中切分） |
|---|---:|---|---|---:|
| `WeatherState` 推进/缓动/雷击倒计时 | 8 | Environment 首（串行） | 全局 O(1) | 0.01 ms |
| `WeatherCell` 平流/生成/老化 | 8 | Environment | ≤24 | 0.02 ms |
| 天气格级效果 | 活跃块 10；半活跃 40 | Environment（并行按块） | 覆盖块 × 格 | 0.08 ms |
| 野火/熔岩/洪水/龙卷风/雪崩 | 1（龙卷风 8 步进；雪崩 2） | Environment | 活跃格/稀疏表 | 0.08 ms |
| 火山舌/落灰 | 1（落灰一次性） | Environment | 舌 ≤2048 格/t | 含在上项 |
| 地震 | 命令 tick 一次 | Command→Environment | 一次性 edit 批 | 0.05 ms（可分批到 4 tick） |
| 瘟疫 | 100 | Cycle | O(#聚落) | 0.02 ms |
| 信仰 Favor/传播 | 100（季） | Cycle | O(#聚落 + #Modifier) | 0.03 ms |
| 末日阶段检查 | 40 | Cycle | O(1) | 0.005 ms |
| 天气/灾害快照差量 | 每 tick | Publish | O(24+32) | 0.01 ms |
| **合计（新增）** | | | | **≤ 0.30 ms → 需把 environment 的旧 0.30 ms 中的火/水/气候预算重新分配给天气/灾害；见 WX-34** |

**分块活跃集（与 13 §4.1 对齐、只看模拟状态）**：
1. 块内有活跃 `Hazard` 的效果格（龙卷风路径、熔岩、洪水、火山范围、雪崩路径、落灰范围）→ 活跃并 `wake()`。
2. 块被 `WeatherCell` 覆盖且 `intensity×falloff > 阈值（建议 64）` → 活跃；覆盖但强度低 → 半活跃（40 tick 一次）。
3. 块内有 `Pending/Warning` 的 `Hazard` → 活跃（用于预警/`Cue`）。
4. 其余维持草案 13 的既有判定（`13 §4.1` 已把"火、洪水、熔岩等正在扩散的灾害"列入活跃条件）。
5. 休眠块：天气**不**做闭式积分（因为天气体覆盖会把块变活跃）；只有季节偏移与 `moist` 的自然蒸发用 13 §4.2 的既有积分（每 8 tick 一个积分点）。这样避免"休眠块上的天气语义"（简化、可测）。`WeatherCell` 半径上限 64 格 → 最坏覆盖 ~13 个块；24 个天气体最坏 ~300 块/10 tick 的格效果（每块 1024 格）——在 0.08 ms 内不可行时加**每 tick 覆盖块上限 128**（超过的块降为 40 tick 一次，语义与半活跃一致；`weather.ron.cover_chunk_cap`），并在基准里报 `weather_cover_blocked == 0` 才算达标（与 04 §7.3 的 `bucket_overflow=0` 同一做法）。

**为什么不做逐格天气场**：逐格再加 2–4 B 破除 16 B 预算、每 tick 逐格平流 1024² = 1M 格（不可接受）；天气体只需 ≤24 条状态、每 8 tick 一次，成本与覆盖面积成正比。`[归纳]` Powder Toy 的粗格场（`CELL=4`，格数 1/16）与 SoL 的 256² 气候格都证明"粗格 + 采样"是这个尺度的正解；我们的不同只是把粗格换成"解析的圆形 blob"，因为天气的视觉与玩法是"云团/雨带"而不是逐格气压。

### 7.2 确定性随机

- 新增系统 ID：`WEATHER(12)`、`HAZARD(13)`、`POWER(14)`、`FAITH(15)`、`DOOM(16)`（接草案 12 `:87-100` 的 1–11）。
- 键的约定（沿用 `stream(seed, sys, entity, tick, salt)`，实体用稳定 ID，不使用槽位）：

| 调用点 | `sys` | `entity` | `salt` |
|---|---|---|---|
| 全球天气重抽 | WEATHER | 0 | 重抽 tick 常量盐 |
| 自然天气体生成 | WEATHER | 0 | tick + 常量 |
| 雷暴雷击倒计时/落点 | WEATHER | weather/storm id（0=global） | tick + 常量 |
| 火蔓延/余烬（04 已有） | FIRE(9) | `hash3(x,y,k)` / burn cell | tick |
| 地震抖动/倒树/伤害 | HAZARD | hazard id | tick（子步用 `seq`） |
| 火山抖动/弹道/落灰 | HAZARD | hazard id | `seq` / cell hash 常量盐 |
| 龙卷风路径 | HAZARD | hazard id | spawn tick + `PATH_SALT` |
| 瘟疫/蝗灾/雪崩 | HAZARD | hazard id | tick + `PHASE_SALT` |
| 神力 resolve 中的抽样（雷击 scatter 等） | POWER | `(seq, power_id)` | tick |
| 奇迹/天谴自动 PowerOp 选择 | FAITH | faith id | season tick |
| 末日阶段随机位置 | DOOM | doom id | stage index |

- **五条硬规则照搬草案 12 §2**：禁浮点随机、禁 `HashMap` 迭代序、每调用点固定 salt、entity 用稳定 ID、随机消耗与分支无关的顺序一致。灾害/天气额外两条：
  1. 所有 `BTreeMap`/`Vec` 遍历按 `Cell`/`HazardId` 升序；并行块合并按 `chunk_index` 升序（同草案 12 §3）。
  2. 预览用 `resolve` 只读抽样：`preview` 与 `apply` 必须在**同一 `tick`、同一 `seq`** 下取同一组随机数；若预览与实际之间世界变了，`apply` 重新用实际的 `resolve` 结果（回执 `stale`），预览值只作估计。随机流是无状态的，预览不消耗任何全局计数器，因此 `T-PW-03` 可断言一致。

### 7.3 存档/回放一致性

- **存档段扩展**（草案 12 §6 的段 0–19；新增 20/21/22 或复用预留段，需升 `minor` 版本并给迁移）：
  - 段 20「天气与灾害」：`WeatherState` + `WeatherCell[]` + `Hazards`（含 `list`、`flood`、`lava`、`zone_seq`）+ `Embers` + `ScheduledOp` 队列 + `PowerState`（`last_used`、`charges`）+ `HazardId/WeatherId` 高水位；
  - 段 21「信仰与神话」：`FaithState`（favor/last_ritual/alive）、`Modifiers`、`Relics` 实例、`Ruins` 状态、`DoomRun`；
  - 段 22（可选）「世界规则」：`world-rules` 的可调项；不放则进规则哈希。
- **`data_hash`**：`weather.ron`/`powers.ron`/`hazards.ron`/`faiths.ron`/… 全部参与规则哈希；读档 `data_hash` 不一致 → 按草案 12 的"提示 + 不覆盖原档"处理。`pressure_field` 等开关也在哈希内。
- **`world_hash`**：新增覆盖——`WeatherState`（全字段）、`WeatherCell`（按 id 排序）、`Hazards.list`（按 id）、`flood`/`lava`（BTreeMap 有序）、`ScheduledOp`（按 `(at_tick, seq)` 排序）、`PowerState.last_used`（若冷却影响行为）、`FaithState`、`Modifiers`（按 scope+id 排序）、`Relics`、`DoomRun`。**不**进哈希：`Cue`、`fx`、派生的 `preparedness/faith_share` 缓存、渲染天气快照。与草案 12 §10 的规则一致："只吃稳定 ID 与事实列"。
- **读档顺序**：先恢复地图/地段（既有管线）→ 恢复 `Hazards`（按 id 升序）→ 重建 `WeatherCell` 的覆盖块索引 → 重建 `pending_lightning` 等派生队列（由 `WeatherState`+时刻推导）→ 校验不变量（`flood` 格必有 `flags.FLOOD`；`Hazards.len ≤ 32`；`WeatherCell ≤ 24`；`Modifiers` 引用的 `BlessingId` 存在）。任何校验失败 → `LoadError` 且不覆盖当前世界（铁律 9 的例外）。
- **回放**：`replay` 同种子 + `commands.jsonl`（含 `PowerOp`）+ `--threads 1,8` + `--batch 1,2,5`；预期新增 D 系列测试：`replay_weather_threads`、`replay_hazard_threads`、`replay_undo_meteor`、`replay_doom`。首个分歧输出 `diverge tick=… phase=… entity=Hazard(id)/Weather(id)/Person(id) …`（草案 12 §10 的格式）。
- **暂停/撤销**：`Pause`/`Undo`/`Load`/`SwitchWorld` 作废在途并重置插值（草案 12 §5 `invalidate`）；它们都不进 `world_hash` 也不进回放。

### 7.4 常见坑（证据化）

| 坑 | 证据 | 本设计的防线 |
|---|---|---|
| 自然天气锚定镜头焦点（视图改变模拟） | Ashfolk `simulation.ts:842-844` `naturalStrikeSite(this.#viewFocus, …)` | 自然雷击从活动 `WeatherCell` 中心抽样；T-WX-07 专门回归 |
| 墙钟秒与模拟 tick 混用（暂停仍改世界） | Ashfolk `simulation.ts:644-648` 里跑 `#applyStroke`/`#runTasks`；`reports/01-ashfolk/REPORT.md:331` | 神力/延迟/落体全按 tick；`ScheduledOp.at_tick`；暂停即冻结 |
| 神力按帧触发导致高倍速脱钩 | 草案 `17:64`、`15` M10 | `PowerOp` 一次性 `ttl/strength`；`pulses` 只是外部兼容糖 |
| 无强度参数 | WorldBox `docs/game-api-notes.md:237-244` | `PowerOp.strength` |
| 全局笔刷/可变静态状态 | worldbox-mcp `docs/game-api-notes.md:216-229`；`ESSENCE.md` 精华 7 | `PowerOp.radius` 显式；无全局 `current_brush` |
| 注册点分散（加一个神力改 4–5 处） | Ashfolk `reports/01-ashfolk/REPORT.md:418`；`docs/plan.md:48-79` | 单一 `powers.ron` + `handler` 枚举；图标/测试由注册表生成 |
| 概率事件无冷却/互斥 | Neighborly `reports/27-neighborly/SUMMARY.md:29` | 每个自动奇迹/传播事件有 `last_fired` 与每季一次上限 |
| 可逆效果残留 | Neighborly `SUMMARY.md:28`（`remove_social_rule` 误调 `add_rule`） | `Modifier` 独立表、过期即删、不做反向 apply |
| 空函数入口 + 配置漂移 | Gaia Maker `plague.rs:36`（`cause_plague_random` 空）；`SUMMARY.md` 避坑 3 | `validate()` 校验所有引用；测试覆盖每个 `PowerId` 的三组用例 |
| 每格全图重算的水文（编辑去抖 0.7 s 全量重跑） | Ashfolk `water-recomputation.ts`（`reports/01-ashfolk/REPORT.md:186-190`） | 沿用草案 03 §7.4 的 `rehydro` 有界重算，并把大地震/陨石拆批（WX-05） |
| 临时缓冲复用不清零 | SoL `tmp_bool_1/tmp_float_*` 复用（`reports/04-songs-of-foss/SUMMARY.md:29`） | 灾害临时 `Vec<i16>` 用 `clear()`+容量复用，`debug_assert` 长度/初值 |
| 并行写竞争 | Stella Dei `planet.zig` 并行写 `newTemperature[邻居]`（`reports/05-stella-dei/SUMMARY.md` 避坑 1） | 环境阶段按块并行只在"读共享 + 写本块"；全局态/`flood/lava` 串行按 id |
| GPU 状态无法存档/查询 | Sands of Rust `reports/22-sands-of-rust/SUMMARY.md` 启示 | 核心灾害 CPU 权威；GPU 仅渲染层 |

### 7.5 性能与确定性验收

| 编号 | 构造 | 断言 |
|---|---|---|
| T-PF-01 | 1024²、2000 具名 + 20000 抽象乡民、24 天气体、8 活跃灾害、100×，20000 tick | 环境阶段 P95 ≤ 0.30 ms（含天气/灾害）；总步 P95 ≤ 4 ms（13 §1.3 默认档）；`weather_cover_blocked == 0`、`hazard_budget_exceeded == 0` |
| T-PF-02 | 同上 `--threads 1 vs 8` | `world_hash` 相同；`WeatherCell`/`Hazard` 顺序相同 |
| T-PF-03 | `--batch 1,2,5` 同命令脚本 | 三者 `world_hash` 相同（草案 12 D2） |
| T-PF-04 | 相机移动/缩放/暂停 100 次 | `world_hash` 不变（视图不改模拟；铁律 1） |
| T-PF-05 | 改渲染缓存、清 `fx` 队列 | `world_hash` 不变（派生缓存不进哈希） |
| T-PF-06 | 读档→再跑 1000 tick vs 不读档连续跑 | `world_hash` 相同；`Hazards`/`Weather` 索引重建正确（`flood` 格数一致） |
| T-PF-07 | 超过上限（33 个灾害 / 25 个天气体） | `Refused` 原因正确、无静默截断、`Fact::PowerRefused` 有记录 |

---

## 8. 对蓝图 03/04/05 章的修改建议清单（WX-01…，含相邻章联动）

> 优先级：P0 = 不解决就无法通过 `validate()`/回放/预算（阻塞实现）；P1 = 影响语义正确与可测性；P2 = 完善与延伸。每条给"现状（带锚点）→ 建议"。相邻章的联动条目用同一编号序列，便于主进程统一吸收。

### 8.1 对草案 03《世界生成与地形》

| 编号 | 优先级 | 现状（锚点） | 建议 |
|---|---|---|---|
| WX-01 | P0 | 03 §2.1 稳态字段：8 个 02 字段 12 B + `flags`/`flow_dir`/`resource`/`rsv` = **16 B**（`:63-67`）；04 §1.2 又"已有 12 B，本文新增恰好 4 B（state/recover/grazed/shadow），总计 16 B 正好触顶"（04 `:37-48`）——两章相加实为 **20 B/格**，预算冲突 | 二选一并写入两章：**A（推荐）** 每格预算上调到 20 B（1024² = 20 MiB、2048² = 80 MiB，仍远小于 13 §1.3 的 512 MiB/1 GiB 稳态内存），`debug_assert!(size_of::<CellFields>() <= 20)` 进 CI；**B** 坚持 16 B：`owner` 改 `u16`（RealmId 上限 65535）、`grazed` 压到 4 bit 并入 `state`、砍 `rsv`——需实测确认。无论 A/B，04 的 `state`/`recover`/`grazed`/`shadow` 必须在 03 §2.1 的字段表登记 |
| WX-02 | P0 | 03 §2.3 `flags` 位 0–6（`:88-96`）：bit2 `ICE`、bit4 `FIRE` 与 04 `state` 位 0–1 火、位 2–3 冰**双真相**；03 `rsv` "预留，必须为 0"（`:67`）未利用 | 定单一真相：`state` 为权威（bits0–1 火 0 无/1 燃烧/2 焦土；bits2–3 冰 0/1 薄/2 厚；bits4–5 **雪位** 0–3；bits6–7 **ground_mod** 0 普通/1 火山灰/2 玄武岩/3 淤积）；`flags` 的 `ICE`/`FIRE` 改为 `edit` 同步的派生镜像（寻路/渲染 O(1) 读）；`flags` bit7 新定义 `FLOOD`（地表临时洪水，09 拦截）；`rsv` 保持 0 或填入 `RUIN` 位 |
| WX-03 | P0 | 雨影有两套实现：03 §4.9 用 deficit 单扫描（`shadow` 生成期临时数组、§4.9 后释放，`03:79-80,335-353`）；04 §2.3 要 `shadow: i8` 常驻并做 `sweep_line` 增量及 `flush`（`04:44,76-110`） | 以 04 §2.3 的 `sweep_line` + `Wind` 结构为准（它带 `base_vapor/refill/rain_k/lee_dry/recover` 且可增量）；在 03 §2.1 把 `shadow` 列为稳态字段（计入 WX-01 的预算），03 §4.9 改为调用同一函数；两章参数统一到 `climate.ron` |
| WX-04 | P0 | 03 §7.1 `EditKind` 只有 `RaiseBy/SetWater/SetBiome/SetFlag/SetFlowDir/SetTree/SetResource/SetOwner`（`:477-478`）；`sea_level_dm` 注释"保留给海平面神力，生成期禁止改动"（`:29`）但无对应 EditKind；无 `SetState/SetGroundMod` | 增补：`SetState(u8)`（雪位/火/冰/地表改性，或拆成语义化 `SetSnow(u8)`/`SetGroundMod(u8)`）、`SetFlag(FLOOD)` 已有 `SetFlag(u8,bool)` 可复用、`SetSeaLevel(i16)`（仅运行期神力/末日，生成期 `debug_assert` 禁止，触发全图 03 §4.7/§4.10 与 04 §3 重算，必须分帧）；`EditLog`/消费者表同步 |
| WX-05 | P0 | 03 §7.4 `rehydro` 半径默认 24 格（可调 12–64）、单次预算 ≤2 ms、超预算"按编辑格为中心分帧，每帧推进 ≥256 格"（`:539-548`）；但 §7.2 `edit()` 是同步返回 `EditReceipt{hydro}`（`:489-509`），且 `RaiseBy` 一律置 `hydro=true`（`:502`）——地震（半径可达 225 格）/陨石（2R）一次 `edit` 会触发超大 bbox 重算 | 在 `WorldMap::edit` 引入 `pending_hydro: Option<HydroJob>`：当 bbox 展开 24 格后面积超阈值（如 > 4096 格）时只登记任务、按帧推进（每帧 ≥256 格，≤2 ms），`EditReceipt.hydro = true` 但 `hydro_done = false`，后续 tick 补完；读档时 `pending_hydro` 不落盘（重算）或落盘均可，但需 `world_hash` 只覆盖地表格（不含中间态） |
| WX-06 | P1 | 03 §7.3 派生量重算表（`:515-521`）与消费者表（`:525-531`）只列 `elev/water/biome/flags/tree/resource/owner` 与 `wb_path/wb_sim::realm/wb_world::climate/wb_app`；没有 `weather`/`hazard`/`faith`，也没有"坡度"作为派生量 | 表内新增：`wb_world::weather`（雪位/湿度依赖）、`wb_world::hazard`（火/熔岩/洪水/遗迹占用）、`wb_sim::faith`（圣地/遗迹格）；`elev` 改动重算项加"坡度"（雪崩/熔岩/火/寻路共用，缓存到块级或现算） |
| WX-07 | P1 | 03 §4.10 规则 70：`volcano` = "全图最高峰 && `elev ≥ 1000`"（`:372`），§4.14 说 Atoll 允许没有火山（`:390`） | 神力 `volcano` 可在任意旱地生成、末日/自然可在山地生成：规则 70 改为"创世初判 + 运行期可被 `SetBiome(Volcano)` 追加"；Atoll 仍允许无火山（检查条件改为"最高陆格 elev ≥ 1000 才标"）；并写明新火山不重排其他生境优先级 |
| WX-08 | P1 | 03 §4.8 `temperature()` 是生成期函数（`:323-330`），04 §2.1 `temp_at` 再叠 `season_offset + heat` | 在 03 加注：`Chunk.temp` 只在创世与 `edit` 时写；运行期天气/火山灰不改 `temp` 字段，通过 04 的 `temp_at` 叠加 `air_temp_c`；避免有代码误以为 `temp` 是"当前气温"而每 tick 写（破预算） |
| WX-09 | P1 | 03 §6 `Chunk` 已有 `revision/dirty/active/last_tick`（`:456-463`），但没有块级天气索引 | **不要**在 `Chunk` 再加天气字段（预算）；在 `wb_world::weather` 维护 `cover_index: BTreeMap<u32 /*chunk_idx*/, SmallVec<[WeatherId; 4]>>`，`WeatherCell` 生成/移动/消亡时增量更新（8 tick 一次），随存档段 20 重建（读档时由 cells 重建，不必存） |

### 8.2 对草案 04《气候与生态》

| 编号 | 优先级 | 现状（锚点） | 建议 |
|---|---|---|---|
| WX-10 | P0 | 04 §1.1：年 400 tick、季 100 tick（`:27-33`）；00 §2：`DAY_TICKS=240`、`YEAR_TICKS=400` "不要求整除" | 在 04 §1.1 表加两行：**日相** `(tick % 240)` 只驱动 05 夜视/10 光照；**天气切换** 只用 tick（`duration_ticks`），不以"天"为单位；明确天气/日相与季节解耦，禁止写 `tick / 240` 去推季节 |
| WX-11 | P0 | 04 §2.4：`Wind.dir` 只取四正方向；"每 **64×64** 块有一个……±30° 缓慢摆动"（`:120`）而 `CHUNK=32`（03 §6） | 保留四正方向 `Wind.dir` 只给雨影扫描（O(W) 一行/列）；新增 `WeatherState.wind_dir_deg`/`wind_mps` 与 `wind_sample(cell, tick) -> (angle, speed)` 给火/余烬/烟雾/天气体/飞行/Air 层；把"64×64 块"改为"32×32 块（CHUNK）"或"2×2 块"，并写清偏移幅度与周期（`tick >> 7`） |
| WX-12 | P0 | 04 §2.1 `temp_at = (base_temp + season_offset + heat).clamp(-60,60)`（`:60-62`）；`heat(c)` 稀疏表 `HeatSources` "熔岩、火、神力的局部增量"（`:65`）没有写入方列表；`Wind` 结构无风速 | `temp_at` 增加 `+ air_temp_c`（全局 `i16`，来自天气 + 火山灰）；定义 `HeatSources` 的写入方：熔岩（`+LAVA_HEAT`）、火（04 §4.3 `heat += 4`）、闪电落点、神力 `heatwave`、陨石核心；给出衰减率（按指数/每 tick 定点）；`Wind` 增加 `speed_mps`/`angle_deg` 或引 `WeatherState` 的采样 |
| WX-13 | P0 | 04 §4.1 燃料公式 `fuel = biome.fuel × veg/255 × (1 − moist×0.7/255)`（`:178`）；§4.3 `p = 0.08 × (f/255)^1.5 × wind_f × (1 − moist/255) × (1 − grazed/512)`（`:220-221`）——无坡度、无雪、无干旱、无风向量、无余烬 | 按 3.2 节增量改：`slope_f`（`slope_k` 默认 0.6，钳 [0.4,3.0]）、`snow_block`（雪位 ≥1 阻断）、`fire_mult(kind)`（天气乘子）、`wind_f` 由风向量相对方向给出、余烬抛射（`0.0005×intensity×wind_mps`）；幂 1.5 用 256 项预查表；参数写进 `climate.ron` 的 `fire` 段（新增 `slope_k, snow_block, ember_rate, ember_ignite`）；默认值须使原验收（04 §11.4 火烧针叶林）仍通过 |
| WX-14 | P0 | 04 §4.2 点火来源表（`:195-201`）只有"神力点火/闪电(神力/雷暴事件)/熔岩/恶龙/人类意外"——"雷暴事件"没有系统定义；缺自然闪电、陨石碎屑、火山弹、龙卷风（吹灭非点火）、干旱自燃 | 表中新增/补齐：**自然雷暴闪电**（21 章 §2.3 `lightning_per_min` 倒计时、从活动 `WeatherCell(Thunderstorm)` 中心采样、落点须旱地且高程/冠层燃料条件，参考 Ashfolk `isStrikeSite`/`naturalStrikeSite`，`lightning.ts:61-87`）；**陨石碎屑**（3.7）；**火山弹**（3.4）；**干旱自燃**（默认 0，可由 `fire_mult` 开启）；龙卷风 `blowOut`（每 tick 吹灭） |
| WX-15 | P1 | 04 §4.5 留种/恢复只服务火（`recover` = 季度数，6 格风媒）；`recover` 在其他章未定义 | 新增 `disturb(cell, cause)` 统一入口；`cause ∈ {Fire, Flood, Lava, Crater, Landslide, Snow, Blight, Harvest}`；`ground_mod` 语义见 6.1；`years_to_mature/seed_bank` 仍按 `biome.ron`（可按 cause 加乘子表）；`Lava/Crater` 的 `recover=0` 且无种子库（走 6 格风媒），`Flood` 的恢复更快（`moist` 已 +40、`years×0.5`） |
| WX-16 | P1 | 04 §2.5 活跃块三档（活跃每 tick 火/热、每 10 tick 植被/水；半活跃 40 tick；休眠只季节）与 13 §4.1 活跃条件（`:137-160`）需对齐 | 两边同步：活跃新增"被 `WeatherCell` 覆盖且强度 > 64"与"含 Pending/Warning 灾害"；半活跃新增"被低强度天气覆盖"；休眠块不做天气（见 7.1）；13 §4.2 的积分点补 `moist` 蒸发与雪融的闭式（仅在无天气覆盖时） |
| WX-17 | P1 | 04 §3.1 水深按季节系数换算（春 1.2/夏 0.8/秋 1.0/冬 0.6，`:143-146`）；§3.2 流量等级（`:155`） | 洪水不改 `Chunk.water`（基准）；新增 `Hazards.flood` 稀疏表与 `flags.FLOOD`；定义河溢流阈值（`rain_acc ≥ 2400` 且相邻河 `flow ≥ 3`）与干旱时当季 `flow ×0.85`（`drought.ron` 可调）；洪水/海啸的退水与 `moist+40` 回写走 04 的 `moist` 语义 |
| WX-18 | P1 | 04 §6.1 `DeathCause` 只有 `Predated/Harvested/Starved/Aged/Environment/Culled/Accident`（`:298`）；`Ledger` 与 §11.2 CSV 列已固定 | 保持 `Ledger` 等式和 CSV 列**不变**（减少迁移/测试破坏），在 `Event::Died`/`Fact` 增 `disaster: Option<DisasterKind>` 与 `hazard_id`；若未来要单独统计"灾害死亡"，加派生列（`disaster` 计数）而非改等式；`kill()` 签名加 `by_hazard: Option<HazardId>`（默认 None） |
| WX-19 | P1 | 04 §10.1 `climate.ron` 已有 `Wind/Season/Ice/Fire/Veg`；§10.4 `validate()` 规则（`:529-534`） | 新增 `weather.ron`/`hazards.ron`/`powers.ron`/`faiths.ron`/`deities.ron`/`blessings.ron`/`relics.ron`/`dooms.ron`/`plagues.ron`/`ruins.ron`（或并入 `climate.ron` 的 `weather/hazard` 段）；`validate()` 增：季节权重非负且总和 > 0、`temp_c ∈ [-30,30]`、`snow/moist_per_40t` 范围、`ground_mod` 引用合法、`crop_mult ∈ [0,2]` |
| WX-20 | P2 | 04 §5.1 再生 `veg += biome.regen × tf × mf × gf`（`:259`）无云量/雪；§9 物种无温度/寒冷需求 | 在 `mf` 旁乘 `sun = 1 − cloud/512`（晴=1、阴≈0.54）；雪位≥2 时 `veg` 增长 0；`species.ron` 可选 `cold_tolerance` 供 05 的寒潮避让（不强制）；火山灰 `ground_mod=1` 进 `gf`（×1.5） |
| WX-21 | P2 | 04 §11.4 场景表（`:563-572`）只有"火烧针叶林/拆山雨影/冬季枯水/过度捕猎/火烧后投狼" | 新增：`T-HZ-01` 风+坡火、`T-HZ-04/09/11/13` 火山/海啸/龙卷风/陨石、`T-HZ-14/16` 瘟疫/蝗灾、`T-HZ-17` 雪崩、`T-WX-06` 闭式积分、`T-HZ-19` 不变量；全部进 `eco-run`/`hazard-run` CLI 长跑 |
| WX-22 | P2 | 04 §2.6 季节说"季节是查表"（`:132-134`）；`season_offset` 分段表 0/+7/−3/−12 °C（`:59`） | 加注：季节同时喂给 `weather.ron` 的 `season_odds`；外部天气体的 `intensity` 不受季节直接缩放；雪只在 `temp ≤ 0` 累积 |

### 8.3 对草案 05《生物与神话生物 AI》

| 编号 | 优先级 | 现状（锚点） | 建议 |
|---|---|---|---|
| WX-23 | P0 | 05 §1.2 `Cue::Weather { kind: WeatherKind }`（`:46`）；`WeatherKind` 在全套草案中**没有定义**；§2.5 环境线索也没写 `Cue::Weather` 的产生规则（`:139-141`） | 在 04/21 定义 `WeatherKind` 13 种枚举（2.2 节）与产生规则：环境阶段对每个被 `WeatherCell` 覆盖的活跃块广播给块内具名个体的感知源；**不**每 tick 每人对全图天气发 Cue（只在"kind 变化"或"个体首次进入覆盖/离开覆盖"时发，避免 Cue 表爆炸）；`manual` 切换立即广播 |
| WX-24 | P0 | 05 §3.3 抢占表第 3 行"收到 `Cue::Weather(Tsunami/Volcano)`，向高处/远处撤离"（`:187`）——与 §1.2 的 Cue 枚举不符（没有 Tsunami/Volcano 变体；它们不是天气） | 新增 `Cue::Hazard { id: HazardId, kind: HazardKind, cell: Cell, radius: u16, ttl: u16, strength: u8 }`（环境阶段由 `Hazards` 写入）；抢占表改为 `Cue::Hazard(Tsunami, Volcano, Flood, Tornado, Wildfire, Avalanche, Hurricane, Locust)`；感知半径给默认 `DANGER_AWARENESS = 18 格`（Ashfolk `70 m`，`flee-job.ts:10`），由 `species.ron.perception.danger_awareness` 按物种可调；`Pending/Warning` 阶段就发 Cue 以便提前撤离（`ttl` 预告） |
| WX-25 | P0 | 05 §2.1 视线（`:86` 只乘夜视 `night_sight`）与 §2.2 听觉（`:89-113` 未提天气） | `sight_cells_eff = max(1, round(sight_cells × night_factor × weather.sight_mult))`（雾 0.45、暴风雪 0.4、雷暴 0.65）；雷暴/暴风雪时听觉范围 ×0.7（雨声掩盖）；`night_factor` 只在 `isNight` 时取 `night_sight`。测试：雾中隔 8 格看不见、晴天可见 |
| WX-26 | P1 | 05 §3.2 意图表"避雨：`Cue::Weather(Rain)` 且 `weatherwise` → 雨停"（`:174`）；`weatherwise` 特质在草案中无定义 | 定义 `weatherwise` 来源：`species.ron.traits`（动物）或 06 个体特质/08 技艺（人类），默认 `false`；新增"避寒潮/热浪：去营地/阴凉（shelter）"与"避洪水：去高处（`elev` 高于水位 8 dm）"两条意图及迟滞阈值；行内写清"进入/退出"条件 |
| WX-27 | P1 | 05 §5 移动（boids/分层）未提风与地表摩擦；§5.4 层规则 | 空中/Air/Sky 层加风漂移项（`WindSample` 位移，固定点）；地面雪位 2/3 与 `flags.FLOOD` 的速度/通行修正（与 09 通行代价一致，不在 05 重复写代价表，引用 09 的 `TerrainCost`）；`Cue::Hazard` 危险区参与路径代价，绕行或撤离 |
| WX-28 | P1 | 05 §6 神话生物：状态机、`altitude`、`wound 3/6`（`:310-420`）；投放初始 `hunger=0.45`（§3.2） | 增加"来源"字段：`Event::Myth { id, from, to, cell, altitude, reason, source }`（`source` 取 `Natural`、`Summoned{power_seq}`、`Doom` 之一）；`summon_myth` 的 `max_active`/冷却/离去再召唤由 `species.ron` 的 `myth` 段给出（5.4）；与 `Cue::Hazard` 的交互作为状态机边条件（`LowFly` 不进入危险区、海怪遇海啸提前 `Submerge`、陆生巨兽绕开熔岩/洪水格） |
| WX-29 | P2 | 05 §2.5 `Trail` "每 tick 随降雨衰减"（`:141`）；§4 关系表；§8.3 三组测试模板 | `Trail` 衰减与 04 的 `precip` 挂钩（雨时衰减 ×2）；§4 关系表加 `Fear → HazardKind` 的对称校验（"A 怕火"对应"火 `threatens` A"由系统生成，不需人类手写）；§8.3 模板补灾害/天气列（触发/阻止/迟到） |
| WX-30 | P2 | 05 §2.2 听觉"有界成本场、到达步"（`:89-113`）未考虑环境噪声 | 可选：雷暴/瀑布格作为 `SoundKind::Weather` 噪声源，听觉有效半径乘 `(1 − 0.3×storm)`；默认关闭（`weather.ron.audio_masking=false`），免得影响已有因果测试 |

### 8.4 相邻章联动（同编号序列）

| 编号 | 优先级 | 目标章/节 | 建议 |
|---|---|---|---|
| WX-31 | P0 | 01 §2.6 / §2.4 H7 | §2.6 神力清单（现 13 项 + 撤销）扩展为：现有 13 项 + `meteor, meteor_shower, tornado, tornado_swarm, hurricane, plague, locust, avalanche, snow, fog, heatwave, coldwave, sandstorm, bless, curse, consecrate, summon_myth, doom_start` 等；**每项仍须** 命中预览、合法范围、实际影响数量、失败原因；H7 避险清单加干旱/饥荒/瘟疫/雪崩/龙卷风；E4 已有"避雨/避灾" |
| WX-32 | P0 | 11 §4.4 神力图标（`:314-331`）与 U1 | 新增神力必须有独立、24px 可辨的图标（如 `icon_power_meteor`、`icon_power_tornado`、`icon_power_plague`、`icon_power_locust`、`icon_power_bless`、`icon_power_curse`、`icon_power_summon`、`icon_power_doom`），且清单由 `powers.ron` 注册表生成（14 §2/§3 要求），禁止手写漏项 |
| WX-33 | P0 | 12 §2、§5、§6、§7、§10 | ① §2 `SystemId` 增 12–16（`WEATHER/HAZARD/POWER/FAITH/DOOM`）；② §5 `CommandKind::Power(PowerOp)` 给出 `PowerOp/PowerTarget/Aim/Receipt/RefuseReason` 结构与去重时序；③ §6 存档增段 20/21/22（或复用预留段+`minor` 版本迁移）；④ §7 迁移须处理"旧档无天气/灾害/信仰段 → 默认空表"；⑤ §10 回放增 `replay_weather_threads`/`replay_hazard_threads`/`replay_undo_meteor`/`replay_doom`；`world_hash` 覆盖 7.3 列表 |
| WX-34 | P0 | 13 §4.1、§4.2、§5、§2 | ① §4.1 活跃条件加"活跃/预警灾害格、被天气体覆盖（强度>64）、最近 8 tick 被神力编辑"；② §4.2 积分点补 `moist` 蒸发/雪融闭式（仅无天气覆盖的休眠块）；③ §5 分频表加行：天气体平流 8、全球天气态 8、格级天气 10/40、龙卷风 8、雪崩 2、瘟疫 100、信仰 100、末日 40；④ §2 把 environment 0.30 ms 重新分配（天气 0.13 + 火/水/气候/灾害 0.17）并在预算表标注 |
| WX-35 | P1 | 14 §2、§4 | ① 三组测试由注册表生成的门禁扩展到 `powers.ron`/`hazards.ron`（每个 `PowerId`/`HazardKind` 缺三组直接 `cargo test` 失败，`:261-271` 已有此精神）；② 长跑/压力场景加 `hazard-run`（灾害 10 次/年）；③ 不变量加 `moist∈[0,255]`、`snow∈[0,3]`、`flood`/`lava` 格无越界、`world_hash` 含 Hazard 后 threads 1 vs 8 一致 |
| WX-36 | P1 | 08 §3、§4、§5 | ① §4 个人 `faith: Option<FaithId>` 需用 `faiths.ron` 校验；聚落派生 `derived.faith_share`；② 接入 `Favor` 与 `Modifier` 查询点（学习/出生/产量/防御）；③ §3 粮食：作物表接收 `crop_mult`（灾害）；`abundance/fund` 作为"救济送达"退出 `Famine`；④ 贸易 `Transfer` 回执处调用 `plague_on_delivery`（08 `:198` 的前作证据：商队传病）；⑤ §5/§6 战争评分加 `Famine≥4 季`、`refuse_aid`、难民 `unrest`、`HeresyEmbraced` 证据项 |
| WX-37 | P1 | 10 §1 L7、§5.2 | 快照增加 `weather_snapshot`（只读：`kind/cloud/fog/storm/wind_dir/wind_mps/air_temp_c` 与 ≤24 个 `WeatherCell` 的投影）；云量调光 `sun_mult = 1 − cloud×k`；闪电闪光用 `hash(cell, floor(display_time×8))`，**不得**耗模拟随机（10 §5.3 已规定火光闪烁同法）；雪覆盖材质由 `state` 雪位驱动；粒子层仍 L7 GPU 绝对时间直算 |
| WX-38 | P2 | 09 通行/寻路 | `flags.FLOOD` 使 Ground 层不可通行（洪水深度可在格级/块级近似），`flags.RUIN` 占格不可建；熔岩格（`lava` 稀疏表）代价 ∞ 且 `Air` 层可过；`Cue::Hazard` 危险区加入路径代价（撤离时走向高处/逆风）；雪位 2/3 增加地面代价（与 WX-27 同表） |
| WX-39 | P2 | 15 经验教训清单 | 新增条目：① 自然事件不得以镜头为锚（Ashfolk `viewFocus`）；② 神力/延迟不得用墙钟秒（Ashfolk `#advanceClocks`）；③ 神力必须有显式强度与显式时长（WorldBox 无强度+按帧）；④ 自动事件必须有冷却/互斥（Neighborly 高频离婚）；⑤ 可逆效果用独立表删除而非反向 apply（Neighborly 残留） |
| WX-40 | P2 | 16 M10 | 建议 M10 拆为 M10a（天气 + 基础灾害：火增量/地震/洪水/火山/闪电）、M10b（神力注册表 + 预览 + 撤销 + 上限）、M10c（信仰/神话/末日）；并写清 M10b 依赖 M10a、M10c 依赖 M10b 与 08 的 `faith` 字段 |
| WX-41 | P2 | 17 参考资料 | 补：The Powder Toy（`FIRE.cpp:304-317`、`SimulationConfig.h:10-41`）、Sandspiel（`lib.rs:352-439`、`species.rs:591-930`）、Ashfolk（`powers/*`、`nature/{weather,fire,surface,succession}.ts`）、Stella Dei（`planet.zig:702-1184`）、Songs of FOSS 气候、WorldEngine 温度/降水、worldbox-mcp `game-api-notes`、Gaia Maker `tile_event.rs/plague.rs/geological_event.rs` |
| WX-42 | P2 | 00 §2 常量表 | 注明：1 格 = 4 m 与 Ashfolk 10 m 的换算；`DAY_TICKS=240`/`YEAR_TICKS=400` 不整除时，天气/日相/季节三者各自按 tick 计算；`SystemId` 预留 12–16 |

---

## 9. 开放问题（Q1–Q14）

| 编号 | 问题 | 备选与倾向 |
|---|---|---|
| Q1 | 天气/灾害状态是否进入 `world_hash` 与回放日志？ | 倾向：进入（否则 D1/D2 失效）；代价是旧档/旧回放不兼容，需版本号与迁移。若坚持"旧回放兼容"，可在 `world_hash` 版本里加 `schema_rev` 并保留旧算法分支（不推荐，草案 15 L13） |
| Q2 | 陨石堵河/海啸改岸是否永久改变 `water` 基准/`flow_dir`？ | 倾向：一律走 `EditKind::RaiseBy/SetWater/SetFlowDir` + `rehydro` 局部重算（03 §7.4）；**不**允许灾害直接改 `Chunk.water` 基准；海平面只由 `SetSeaLevel` 改（需全图重算，首版延后） |
| Q3 | 每格预算 16 B 还是 20 B（WX-01 的 A/B）？ | 倾向 A（20 B）：内存 1024²=20 MiB、2048²=80 MiB，对 13 的 512 MiB/1 GiB 预算可接受；B（16 B）需要 `owner` u16 与 `grazed` 4-bit 压缩，省 4 MiB 但增加语义约束。应让主进程按 13 §1.3 的"压力档 2048²/20 万具名 + 20 万抽象"实测后拍板 |
| Q4 | 信仰逐人还是逐聚落？ | 倾向：逐人仅具名个体（2000 级），抽象乡民按聚落 `faith_share`；20 万乡民逐人改信会破坏 4 ms 预算。需要 08 的 `Derived` 加 `faith_share` 与 06 的迁居事务同步 |
| Q5 | 延迟类神力（陨石落体、火山预警）在暂停/高倍速下的语义？ | 倾向：全部按 tick（不做 Ashfolk 的 wall-clock fall）；暂停即冻结、100× 下按模拟步。若希望"暂停时也能看见陨石下落动画"，只让视图层做表现补间，不改模拟 |
| Q6 | 是否引入"神力资源/信仰成本"？ | 倾向：默认无成本（WorldBox 风格），`charges/faith_cost` 作为可选世界规则；若做成"信仰经济"，需与 08 的忠诚/国库耦合，单独评审 |
| Q7 | 末日事件的撤销与海平面？ | 倾向：末日不可撤销（`Refused`），海平面首版不做（用 tsunami/flood 组合近似）；若做 `SetSeaLevel`，需定义"全图重算在多少帧内完成"与存档一致性（重算中的世界不能存档？） |
| Q8 | 天气/灾害如何喂给 LLM 叙事层（04 册）？ | 倾向：只喂 `Fact`（含 `EventId`、`HazardId`、`tick`、`affected`、`deaths`）与 `Chronicle` 文本模板；LLM 不得写回世界（沿用 04 册的确定性规则裁决边界） |
| Q9 | 多人大图下天气/灾害如何同步？ | 倾向：客户端只发 `PowerOp` 命令（带 seq），天气/灾害是确定性的派生物，不需每 tick 同步（同 Mindustry/Widelands 的回放/帧同步思路）；`set_weather` 是命令，走同一路径；UI 预览用本地快照可能 stale，以回执为准 |
| Q10 | 瘟疫是否要个体级传播？ | 倾向：默认聚落级（SIR + 目标人口）；个体级仅具名个体做"患病"状态用于表现与 `Cue`。若做个体级，必须用空间桶 + 分频（每 100 tick 轮询），并评估 20 万乡民的预算 |
| Q11 | 火山灰/全球变冷是否写入 03 的 `temp` 字段？ | 倾向：不写字段；在 04 的 `temp_at` 叠加 `air_temp_c`（全局）；`aerosol` 衰减进 `WeatherState`，随存档；避免全图写 `temp` 破坏休眠块积分 |
| Q12 | 雪崩/滑坡是否真的改地形（成本/存档）？ | 首版可"只做伤害+植被清除+少量沉积"（一次 edit ≤ 864 格）；若改地形导致 `rehydro`（WX-05）超预算，可退化为 `RaiseBy` 小幅度（±3 dm）而不触发 `rehydro`（只在 `water` 变化时触发） |
| Q13 | 天气的 `pressure_field` 是否值得实现？ | 倾向：首版关闭；等"锋面/雨带演出"确实需要再做，打开后必须单独基准与 `data_hash` 隔离；目前的 blob 模型已覆盖 13 种天气 |
| Q14 | `powers.ron` 与 08 的 `world-rules` 的可调参数如何分工？ | 倾向：`powers.ron` 是内容（参数范围/默认/冷却/图标），`world-rules.ron` 是玩家可调的全局倍率（如 `burnDuration/lightningFrequency`，Ashfolk `world-rules.ts:5-55` 的做法）；两者都进 `data_hash`，改后只影响新世界或显式"应用"（02 §7） |

---

## 10. 附录：证据锚点索引

> 下列锚点均已在本次调研中打开核对（草案行号以 `从零开始的全新worldbox文档大全（也是最初的草案）\` 为根；仓库行号以 `repos\` 为根；报告行号以 `reports\` 为根）。验证方式：`Read` 整段或 `rg -n`。

| # | 锚点 | 内容 |
|---:|---|---|
| 1 | `03-世界生成与地形.md:477-509` | `EditKind`、`TerrainEdit`、`edit()` 提交流程与 `revision`/`EditLog` |
| 2 | `03-世界生成与地形.md:515-533` | 派生量重算表、`EditLog` 消费者表 |
| 3 | `03-世界生成与地形.md:539-550` | `rehydro` 局部水系重算（半径 24、预算 2 ms、分帧 256 格） |
| 4 | `03-世界生成与地形.md:335-353` | 雨影生成期扫描（deficit + 三行平滑） |
| 5 | `03-世界生成与地形.md:372`、`:390` | 火山生境规则（最高峰 && elev≥1000）、Atoll 可无火山 |
| 6 | `03-世界生成与地形.md:88-96` | `flags` 位定义（ICE/FIRE/BRIDGE/ROAD/LAKE_OUTLET 等） |
| 7 | `04-气候与生态.md:37-48` | 每格 4 B 的新增字段（state/recover/grazed/shadow）与 16 B 声明 |
| 8 | `04-气候与生态.md:58-65` | `season_offset`、`temp_at` 与 `HeatSources` |
| 9 | `04-气候与生态.md:76-110` | `Wind`、`sweep_line` 与 `CONVERGE_RUNS=8` |
| 10 | `04-气候与生态.md:180-191`、`:195-201`、`:208-228` | 燃料表、点火来源表、`spread_tick` 公式与代码 |
| 11 | `04-气候与生态.md:237-253` | 熄灭、留种恢复（`seed_bank`、`recover`、6 格风媒） |
| 12 | `04-气候与生态.md:486-501` | `climate.ron`（Wind/Season/Ice/Fire/Veg 参数） |
| 13 | `05-生物与神话生物AI.md:44-55`、`:139-141` | `Cue`/`Observation`/`Message` 结构；环境线索 `Trail` |
| 14 | `05-生物与神话生物AI.md:166-190` | 意图迟滞表（避雨/归巢）、硬约束抢占表 |
| 15 | `05-生物与神话生物AI.md:310-420` | 神话生物状态机（dragon/kraken/cyclops/vulture/jiao/roc） |
| 16 | `08-文明经济与政权.md:113-115`、`:168-198` | 饥荒状态机；文化/信仰/技艺四路径；贸易是疫病通道 |
| 17 | `10-渲染与像素美术.md:270-347` | 2D 光照、四时段色表、点光、季节色调（L7 粒子见 §1） |
| 18 | `11-UI与图标设计规范.md:314-331`、`:515` | 14 项神力图标；只撤销玩家命令 |
| 19 | `12-确定性存档与重放.md:87-106`、`:215-238`、`:383-418` | `SystemId` 1–11、`CommandKind::Power(PowerOp)`、撤销 History |
| 20 | `13-性能工程与基准.md:137-201` | 活跃块条件、`SimMode/INTEGRATE_EVERY=8`、分频表、阶段预算 |
| 21 | `01-需求与约束.md:40-41`、`:66-68` | H7 避险；§2.6 神力与干预清单 |
| 22 | `repos/01-ashfolk/src/simulation/nature/weather.ts:7-9,45-67,147-222` | 天气缓动/季节权重/雷暴倒计时（`ease 0.12`、`storm>0.5`） |
| 23 | `repos/01-ashfolk/src/content/weather.ts:31-122` | 9 种天气参数表（cloud/precip/temp/odds/windFactor） |
| 24 | `repos/01-ashfolk/src/simulation/nature/environment.ts:28-33` | `droughtLevel` 公式 |
| 25 | `repos/01-ashfolk/src/simulation/nature/fire.ts:9-35,177-401` | 火常数（`HEAT_RETENTION 0.99` 等）、`#refreshWind`/`#nextIntensity`/`#spreadHeat`/`#heatCell` |
| 26 | `repos/01-ashfolk/src/simulation/nature/surface.ts:8-13,178-194,277` | `ROWS_PER_TICK=32`、`ICE_TEMPERATURE=-2`、`SNOW_CAPACITY`、`#isSettled` |
| 27 | `repos/01-ashfolk/src/simulation/nature/succession.ts:21,31,72-173` | `VISITS_PER_CELL_PER_DAY=2`、`LONGEST_RECOVERY_DAYS=72`、`climaxOf`、访问预算 |
| 28 | `repos/01-ashfolk/src/simulation/simulation.ts:622-648,820-874` | `step()` 顺序、`#updateWeather`、`#strikeNaturalLightning`（镜头焦点）与 `#updateNature` 顺序 |
| 29 | `repos/01-ashfolk/src/simulation/powers/lightning.ts:9-26,35-59,61-114` | 雷击常量、`isRainedOn`、`teachFire`、`naturalStrikeSite`、`strikeLightning` |
| 30 | `repos/01-ashfolk/src/simulation/powers/earthquakes.ts:7-15,36-72` | 地震常量与 `shakeLand` |
| 31 | `repos/01-ashfolk/src/simulation/powers/tornadoes.ts:11-28,45-75,99-122,167-185,187-231` | 龙卷风常量、`chartPath`、`rage`、`whirl`、`TornadoSystem` |
| 32 | `repos/01-ashfolk/src/simulation/powers/tornado-path.ts:4-20` | `TORNADO_STEP_SECONDS=0.5`、`tornadoPositionAt` 整数 lerp |
| 33 | `repos/01-ashfolk/src/simulation/powers/volcanoes.ts:9-45,114-167,169-195,227-256,258-274,326-354,377-388,470-482` | 火山常量、`swell`、`beginEruption`、`fallAsh`、`nextLavaCell`、`erupt`、`cover`、`cool`、`createVolcano` |
| 34 | `repos/01-ashfolk/src/simulation/powers/explosions.ts:8-35,172-230` | 爆炸/陨石常量与 `explode`（reachScale、craterDepth、碎屑、伤害） |
| 35 | `repos/01-ashfolk/src/simulation/powers/element-powers.ts:13-27,82-102,150-186` | `rainPower`/`snowPower`/`meteorPower`/`earthquakePower` 等参数与公式 |
| 36 | `repos/01-ashfolk/src/simulation/powers/great-elements.ts:8-13,20-60,62-133` | 雷暴/流星雨/龙卷风群/核弹/黑洞神力（`castCluster`） |
| 37 | `repos/01-ashfolk/src/simulation/powers/life-powers.ts:16-24,85-179` | `abundance`/`inspiration`/`healing` 的数值与信仰加成 |
| 38 | `repos/01-ashfolk/src/simulation/powers/power-handler.ts:9-41`、`power-registry.ts:36-77` | 神力统一签名、`PowerServices`、`PowerOutcome`、注册表 |
| 39 | `repos/01-ashfolk/src/content/powers.ts:27-587` | 29 个神力的 zod 参数定义（默认/范围/单位） |
| 40 | `repos/01-ashfolk/src/content/world-rules.ts:5-55` | 玩家可调世界规则（fire/life/nature/storms/water） |
| 41 | `repos/01-ashfolk/src/simulation/world/terrain-editing.ts:74-134,275-332` | `brushFalloff`、`coneProfile`、`swellCone`、`carveCrater`、`shakeTerrain` |
| 42 | `repos/01-ashfolk/src/simulation/world/monument-damage.ts:3-80` | `Catastrophe` 与 `RUINATIONS` 概率表 |
| 43 | `repos/01-ashfolk/src/simulation/agents/hazards.ts:26-48`、`society/decisions.ts:27-28,135-155` | `HazardMap`/`DangerZone`、`DANGER_CHECK_SECONDS=0.5`、`FIRE_ESCAPE_RADIUS=40` |
| 44 | `repos/02-gaia-maker/src/planet/tile_event.rs:41-183,185-222` | 格事件推进（火/黑尘/气溶胶/太阳射线/战争/核爆）与 `cause_tile_event` |
| 45 | `repos/02-gaia-maker/src/planet/plague.rs:7-140` | `cause_plague`/`sim_plague`（目标人口、传播、免疫；`cause_plague_random` 为空） |
| 46 | `repos/02-gaia-maker/src/planet/geological_event.rs:3-110` | 火山事件概率/推进/抬升/气溶胶 |
| 47 | `repos/02-gaia-maker/src/planet/biome.rs:194-265` | 群系迟滞相变（Fire/Nuclear 强制迁移） |
| 48 | `repos/02-gaia-maker/assets/planet.params.ron:314-380` | 事件参数（成本、瘟疫、火山、核爆、太阳射线） |
| 49 | `repos/02-gaia-maker/src/action.rs:44-140`、`src/screen.rs:33-53` | `CursorMode`/`CauseEventKind` 上帝工具分发 |
| 50 | `repos/20-powder-toy/src/SimulationConfig.h:10-41` | `CELL=4`、153×96 粗格、空气常数 |
| 51 | `repos/20-powder-toy/src/simulation/elements/FIRE.cpp:304-317` | 点燃概率 `chance(Flammable + pv×10, 1000)`、`FIRE` 寿命 180–259 |
| 52 | `repos/20-powder-toy/src/simulation/simtools/WIND.cpp`、`HEAT.cpp` | `SimTool` 函数指针工具（风/热） |
| 53 | `repos/21-sandspiel/crate/src/lib.rs:180-231,352-432` | 两遍 tick、clock 写戳、奇偶扫描；`blow_wind` 物种阈值表 |
| 54 | `repos/21-sandspiel/crate/src/species.rs:591-630,680-800,802-928` | `update_fire`/`update_wood`/`update_plant`（`ra/rb` 倒计时与引燃） |
| 55 | `repos/22-sands-of-rust/shaders/compute.frag:46-226`、`src/rules.rs:14-118` | 2×2 块 CA + 四相位步进网格 + 规则纹理表 |
| 56 | `repos/04-songs-of-foss/sote/game/climate/utils.lua:168-171`、`sote/libsote/world.lua:408-422` | 4.3 °C/km 递减；1 月/7 月线性插值到月 |
| 57 | `repos/26-worldengine/worldengine/simulations/temperature.py:57-95`、`precipitation.py:31-109` | 温度/降水生成公式（无雨影/风向/高程降水） |
| 58 | `repos/05-stella-dei/src/states/play.zig:87-99,616-653,633-642` | 7 个 `GameTool` 与 `RaiseTerrain` 的 `+0.4/+0.2` 邻域抬升 |
| 59 | `repos/32-worldbox-mcp/docs/game-api-notes.md:187-244,308-320` | `GodPower` 五委托、笔刷/`circ_N`、`pulses`、无强度参数 |
| 60 | `repos/32-worldbox-mcp/docs/command-reference.md:39,48` | 339 个神力、`invoke_power` 参数与停止原因 |
| 61 | `repos/27-neighborly/src/neighborly/life_event.py:288-318` | `get_probability` 带否决算术平均 |
| 62 | `repos/25-fantasy-map-generator/src/model/society/religions-generator.ts`（`reports/25-fantasy-map-generator/REPORT.md:218-219,230,250,359`） | 宗教类型/异端/扩张成本/起源树 |
| 63 | `reports/16-veloren/SUMMARY.md`、`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md` | 离屏世界演化（表 + 规则 + 事件）的 LOD 对照 |
| 64 | `reports/23-thrive/SUMMARY.md`、`reports/24-alien/SUMMARY.md` | Auto-Evo 生态位/选择压力；GPU 开放演化（背景对照） |
| 65 | `reports/01-ashfolk/REPORT.md:159-190,327-339,418` | 天气/火/演替/神力/注册分散的汇总（含行号） |
| 66 | `reports/02-gaia-maker/SUMMARY.md`、`reports/05-stella-dei/SUMMARY.md`、`reports/20-powder-toy/SUMMARY.md`、`reports/21-sandspiel/SUMMARY.md`、`reports/22-sands-of-rust/SUMMARY.md` | 五个核心项目的精华与避坑清单 |

**本文档对任务书 §5/§7/§8 的落实自查**：
- 精读与核验的参考源码：Ashfolk（`simulation/nature/{weather,environment,fire,surface,succession}.ts`、`simulation/powers/{earthquakes,tornadoes,tornado-path,lightning,volcanoes,explosions,element-powers,great-elements,life-powers,power-handler,power-registry,monument-shock}.ts`、`world/terrain-editing.ts`、`world/monument-damage.ts`、`agents/hazards.ts`、`content/{powers,weather,world-rules,seasons}.ts`、`generation/monuments.ts`、`simulation.ts` 关键段）；Gaia Maker（`tile_event.rs`、`plague.rs`、`geological_event.rs`、`biome.rs`、`action.rs`、`screen.rs`、`planet.params.ron`、`defs.rs`）；Powder Toy（`FIRE.cpp`、`Simulation.cpp` 片段、`SimulationConfig.h`、`WIND.cpp`、`HEAT.cpp`、`SimTool.h`、`Air.cpp` 头部）；Sandspiel（`lib.rs`、`species.rs`）；Sands of Rust（报告与关键摘要）；Stella Dei（报告与 `play.zig` 段）；Songs of FOSS（`utils.lua`、`world.lua`、`continentality`）；WorldEngine（`temperature.py`、`precipitation.py`）；worldbox-mcp（`game-api-notes.md`、`command-reference.md`）；Neighborly（`life_event.py`）；FMG（报告与 `religions-generator.ts` 引用）。
- 端到端调用链：4.1（PowerOp → resolve → apply → History → Fact → 快照）与 4.7（状态机）。
- ≥2 个核心数据结构字段表：`WeatherState`/`WeatherCell`（2.2/2.3）、`Hazard`/`Hazards`（3.1）、`PowerOp`/`Receipt`（4.1）、`Modifier`（5.6）。
- 参数/常量表：2.2（13 种天气）、3.12（灾害总表与换算）、4.2（41 个神力能力）、4.3（冷却/限额）、7.1（预算）。
- 状态机图（ASCII）：2.7（天气）、3.1（灾害生命周期）、3.4（火山）、5.3（信仰）、5.7（末日）、4.7（神力命令）。
- 取舍对照（该做什么/不该照抄什么）：2.1、3.11、3.15、4.4、4.5、6.1、7.4。
- 避坑证据化：7.4 共 13 条，全部带锚点。
- 验收测试：2.9、3.14、4.8、5.8、6.3/6.4、7.5 合计 60+ 条，含触发/阻止/迟到三组与第一处分歧约定（沿用草案 14 §2.1）。
- 对 03/04/05 与相邻章的修改建议：第 8 节 WX-01…WX-42；开放问题第 9 节 Q1–Q14。
