# 第 03 册：时间、实体、AI 与寻路

## 本册导读

本册回应《新世界盒》最核心的一条工程主线：**世界怎样随时间推进、千级具名个体怎样被表示与决策、移动与查询怎样在 4 ms 单步预算内既确定又可扩展**。它融合专题 05（模拟循环、系统调度与时间抽象）、专题 06（智能体 AI 与工作调度）、专题 07（寻路、空间索引与影响图），并吸收专题 04（架构范式）、10（演化与 LOD）、12（存档与确定性）中与时间/实体/寻路相关的裁决。

阅读顺序建议：先读 §1（时间与调度骨架，所有系统都挂在它上面）与 §2（LOD 分区，决定谁在什么时候被算）；§3–§4 是实体和个体心智的数据模型；§5–§7 是 AI 与工作/小队；§8 是寻路与空间索引；§9 是预算与验收；最后看“自研落地清单”与“本册决策记录建议”。全册与 `CONFLICT_ADJUDICATION.md` 的 C-01…C-04、D-02/D-03/D-06/D-09/D-10、A-03 保持一致；凡未达成裁决或仅有单例证据的设计均显式标 `[设计]`/`[低置信]`。

统一用词遵循 `TERMINOLOGY_GLOSSARY.md`：逻辑刻（tick）与渲染帧分离；帧预算、时间轮、分频更新、错峰、LOD（模拟 LOD/渲染 LOD 必须加限定词）、工作（Job）/任务（Task）/预留（Reservation）、思考树（只读选择器）/行为树（局部动作序列）、流场（寻路方向场）与影响图（AI 打分场）不得混用。

---

## 执行摘要（≤800 字）

1. **时间**：内核采用单线程固定 10 Hz（100 ms/刻）、400 刻/年、240 刻/日的确定性推进；“双时钟”把墙钟（表现、输入、笔刷）与世界钟（逻辑刻）分开，倍速=每帧多跑整数个逻辑刻，绝不放大 dt；8 阶段固定管线（命令→环境→感知→规划→裁决→移动→周期→事件，发布为 I/O 子步）；一切慢系统进**分频注册表**（周期+哈希/取模相位+阶段），一切延迟工作进**4096 桶时间轮**（到期 tick，同刻 `(category, serial)` 稳定序，可取消/合并），重系统用**毫秒预算 + 游标续跑**（固定工作量切片，保证跨机器结果一致）。自动存档、哈希采样、冷却都按 tick 计时。

2. **LOD 与离屏**：模拟 LOD 只由**持久模拟状态分区**（`Loaded/Settled/Periphery/Background` 或 L0–L3）决定，镜头只影响渲染 LOD，不得改变规则档位；L0 完整个体、L1 简化代理、L2 统计群体（GroupAgent，保留成员永久 ID 可展开）、L3 rtsim 表；切换带迟滞、身份跨档不变（持久 ID），提升/降级走“流入/流出/补算”三闸门；跳帧必须累计 dt 并用与 dt 无关的离散概率；积分补结必须与逐步精算等价否则不得启用。

3. **实体**：显式 SoA 列 + 世代槽位 `Handle{idx,gen}` + 永久 `PermId(u64)` 双轨；热列 + 稀有旁表；增删只经 `spawn_deferred / kill_entity` 唯一入口，迭代中不改结构；活跃集 + 脏标记驱动遍历。

4. **AI 分层**（C-01）：可见个体（≤约 2,000）= 效用/权重选择（Q12 定点）+ 纯数据 Job（阶段枚举）+ 按 JobKind 分桶 driver + 声明式预留三件套；宏观/离屏 = 注册式人生事件（否决算术平均、≥0.5 阈值、加权抽 1，补冷却/互斥/候选索引/`parent_event_id`）；仅英雄/将领等关键个体可选 HTN（4 ms 队列、≤128/tick）；行为树只作局部动作序列壳；思考树是只读选择器；**GOAP 零实现**。工作供给与领取解耦，先匹配后移除，有界匹配 ≤20 匈牙利/代价堆，预留按 `(owner, job_id)` 释放。

5. **寻路**（D-06）：8×8 空间桶 CSR + 覆盖层 + 32×32 块存在位图 + 每格占用表；32×32 分区连通分量 + Portal 粗图；局部 A* `poll`（每片 64 扩展，预算 384、硬上限 2048，`Found/No/Unknown` 三态严格分离）；共享目标反向流场（`Arc` 发布式只读、`FLOW_CACHE_MAX=8`）；`PathQueue` 4 优先级桶、1 ms/tick 预算、每实体在途 ≤1、失败降级梯；三类失效源（`Chunk.rev`、`Blockers.hash`、`RouteKnowledge.v`）分离；影响图只做打分与 12 方向 steering，不进寻路代价；脚本层只接收只读 `Observation`、只产出白名单 `Intent`（D-09/C-04），不进每 tick 热路径。

**首要行动**：先立 `wb_core`（Tick/Handle/PermId/stream/FreqSpec）与 `wb_path`（PassGrid/空间桶/AStar/poll/FlowField/PathQueue）契约，再落 `AgentFacts → Selector → Job → Driver → Reservation` 五件套与调试面（think_trail、任务账目守恒、BlockedReason、path_bench）。

---

## 1. 时间模型：单线程固定 10 Hz 确定性内核

### 1.1 总原则与冻结常量

**结论**：时间模型只有一个世界时间货币——逻辑刻 `Tick(u64)`；墙钟只属于表现层。内核单线程独占 `World`，阶段顺序写死并启动期校验；倍速只增加每帧执行的逻辑刻数；并行只允许在阶段 2/3/4 内部做“只读输入 → 分区/分块私有缓冲 → 固定序合并”。

冻结常量（来源：草案 00/13、裁决 DR-05、专题 05 关键参数表）：

| 常量 | 值 | 说明 |
|---|---:|---|
| `TICK_HZ` | 10 | 1× 时 10 刻/秒，`dt = 100 ms` |
| `DAY_TICKS` | 240 | 仅光照/HUD 日（1 游戏日 = 24 s） |
| `YEAR_TICKS` | 400 | 季节/生日/收成/年度结算（1 年 = 40 s） |
| `MONTH_TICKS` | 40（建议） | 月结相位槽用 `[综合推断]`，由分频注册表固定 |
| `SPEEDS` | `[1,2,4,8,16]` | 倍速档；100× 仅“尽力”并如实显示实测倍率 |
| `MAX_TICKS_PER_ADVANCE` | 40 | 单次 advance 批上限（防雪崩） |
| `MAX_WALL_MS_PER_ADVANCE` | 250 | 单次推进墙钟切片上限 |
| `BACKLOG_CLAMP` | 1 tick | 余量最多留 1 刻，丢弃多余欠账并计入 `achieved_speed` |
| 格尺度换算 | 1 格 = 4 m | 10 tick/s 下“每刻 1 格”= 40 m/s；一切速度/扩散门用 `p = v(m/s)/40`（A-03） |

锚点：`01-ashfolk:src/simulation/tick.ts:1-3`、`01-ashfolk:src/simulation/simulation.ts:45-46,578-659`（`TICK_SECONDS=0.1`、`SIMULATION_SPEEDS`、`MAXIMUM_REAL_SECONDS=0.25`、`MAXIMUM_TICKS_PER_ADVANCE=40`）；`06-rim-rs:crates/rimworld_app/src/main.rs:147-152,235-241`（固定步内多跑 tick）；`06-rim-rs:crates/rimworld_sim/src/sim.rs:82-88`（`TICKS_PER_SECOND=60` 对照）；`14-space-station-14:RobustToolbox/Robust.Shared/Timing/GameLoop.cs:91,140,213`（`MaxQueuedTicks=5`、固定累加器）。

### 1.2 双时钟与倍速推进（P1 伪代码）

```rust
pub const TICK_MS: u32 = 100;
pub const MAX_TICKS_PER_ADVANCE: u32 = 40;
pub const MAX_WALL_MS_PER_ADVANCE: u32 = 250;

pub fn advance(sim: &mut Sim, wall_ms: u32, cmds: &[TimedCmd]) -> AdvanceReport {
    let mut wall_left = wall_ms.min(MAX_WALL_MS_PER_ADVANCE);
    let mut ran = 0u32;
    for seg in split_by_command_times(cmds, sim.wall_clock_ms, wall_left) {
        for c in seg.cmds { sim.apply_command(c); }      // 校验失败仅告警入日志
        if sim.paused { continue; }                        // 暂停只停世界钟
        sim.wall_tasks.run(seg.ms);                        // 墙钟：笔刷/水位/延时 UI 任务
        sim.tick_backlog_ns += seg.ms as u64 * TICK_MS as u64 * 1_000_000 * sim.speed as u64;
        while sim.tick_backlog_ns >= TICK_MS as u64 * 1_000_000
            && ran < MAX_TICKS_PER_ADVANCE
            && sim.wall_spent_ms() < MAX_WALL_MS_PER_ADVANCE {
            sim.step(); ran += 1;
            sim.tick_backlog_ns -= TICK_MS as u64 * 1_000_000;
        }
    }
    let cap = TICK_MS as u64 * 1_000_000 * BACKLOG_CLAMP as u64;
    if sim.tick_backlog_ns > cap { sim.tick_backlog_ns = cap; sim.dropped_backlog += 1; }
    AdvanceReport { ticks: ran, achieved_speed: ran as f32 / (wall_ms as f32 / 1000.0) }
}
```

要点：`speed` 只乘进 `tick_backlog`；`dt` 永远等于 100 ms；`achieved_speed` 如实上报（HUD 显示“实际倍率/已降档”）。倍速切换、暂停、单步本身也是带时间戳的命令，进命令日志与回放，但不改变 `(tick, 命令)` 流。命令队列按 `seq` 去重、按 `epoch` 作废，非法命令不崩溃、只告警。锚点：`01-ashfolk:src/simulation/simulation.ts:578-659`；`13-widelands:src/commands/cmd_queue.h:53-73`（同类命令定序）；`06-rim-rs:crates/rimworld_sim/src/sim.rs:654-682`（`Sim::apply(Command)` 先校验）。

**版本 A/B/C 权衡**：A=多跑 tick（采纳，`06-rim-rs`/`01-ashfolk`/`14-space-station-14`）；B=放大 dt（`23-thrive` 的 `WorldTimeScale`、`16-veloren` 的 `TimeScale`、`12-mindustry` 的可变 delta）——只允许纯表现，规则层会改变概率门、寻路阈值、计时器速率；C=跳时间（`03-worlds`、`35-dfhack` `timestream`）——仅宏观层可选且须补偿所有倒计时，微层绝不跳期。`12-mindustry` 定义了 `EntityGroup.fixedUpdate` 却全仓未调用（`EntityGroup.java:101-145`），说明“可变 delta + 事后补固定步”不如第一天就固定步。

### 1.3 八阶段固定管线与阶段预算

对齐专题 12 的 8 阶段（替换旧稿 9 步；发布作为阶段 8 末尾的 I/O 子步，不算模拟阶段）。每阶段声明 `reads/writes/budget_ms/due()`，DEBUG 构建断言越权写列；并列按 `(phase, OrderKey, SystemId, EntityId)` 全序稳定。

| # | 阶段 | 并行 | 写法 | 阶段 P95 预算（1024² 默认档 4 ms 内） | 允许的延迟工作 |
|---:|---|---|---|---:|---|
| 1 | Command | 否（按 seq） | 命令去重/日志、时间轮 pop_due | 0.05 ms | 神力、读档校验、脚本指令、暂停/变速 |
| 2 | Environment | 按 32×32 块（rayon） | 各写脏格/双缓冲 | 0.30 ms | 火/水/气候切片、流场构建切片（可选）、分区重算 |
| 3 | Perception | 按分区（默认 16） | 只读世界+空间桶 → 分区 `Cue/Observation` 缓冲 | 1.00 ms | 线索生成、消息投递、听觉有界 Dijkstra |
| 4 | Planning | 按分区 | 只读 → 分区 `Intent` 缓冲；路径请求只入队 | 0.80 ms（效用于规则 ≤0.30 + 路径 ≤0.50） | 效用打分、`PathQueue` 预算消费、AI 规划队列 |
| 5 | Adjudicate | 否（全序串行） | 裁决队列 | 0.25 ms | 可行性/can_* 校验、冲突消解、抢占 |
| 6 | Move | 否（串行） | 位置、容器、回执、战斗/死亡事务、DeferredOps | 0.60 ms | 移动提交、`custody::transfer`、`kill_entity` |
| 7 | Cycle | 否（内部可按分区/聚落并行） | 分频系统、rtsim 层 | 0.40 ms | 生态 4 / 家庭 8 / 聚落 16 / 政权 40 / rtsim 10 |
| 8 | Event + Publish | 否 | 归档、账本、Delta、StateHash | 0.20 ms + I/O 0.40 ms | 事件归档、差量编码、快照三缓冲 |

（阶段预算取自草案 13 §1.4 与专题 05/06 的预算拆分，属初始值，M13 按实测修订。）

### 1.4 分频注册表（解决周期散落）

**结论**：任何 `tick % N == 0` 不得散落在代码里；全部集中在 `wb_data/frequencies.ron`，由 `FreqSpec` 描述，相位是 `(seed, system, stable_id)` 的纯函数，进 `data_hash`；`due()` 与逐 tick 串行结果一致。

```rust
// wb_core/src/sys.rs
pub struct SystemId(pub u16);
pub struct FreqSpec { pub sys: SystemId, pub period: u32, pub stagger: Stagger, pub phase_in_step: u8 }
pub enum Stagger { None, IdMod, Hash }
#[inline] pub fn due(spec: &FreqSpec, tick: Tick, id: u64, seed: u64) -> bool {
    let p = spec.period as u64;
    if p <= 1 { return true; }
    let off = match spec.stagger {
        Stagger::None => 0,
        Stagger::IdMod => id % p,
        Stagger::Hash => splitmix64(seed ^ id.wrapping_mul(0x9E37_79B9_7F4A_7C15)) % p,
    };
    tick.0 % p == off
}
```

初始注册表（集中在 `frequencies.ron`；与 04/06/08/13 章对齐后冻结）：

| 系统 | 周期（tick） | 错峰 | 阶段 | 依据/锚点 |
|---|---:|---|---|---|
| 移动、火、水、战斗结算 | 1 | — | 2/6 | `13-性能工程与基准.md` §5 |
| 感知（按物种 `think_rate`） | 2–4 | Hash | 3 | `06-rim-rs:sim.rs:1356-1460`；`hash.rs:8-39` |
| 生态（进食/繁殖/生长） | 4 | IdMod(chunk) | 7 | `16-veloren:server/src/sys/terrain.rs:329-352`（`(x%4+y%4*4)==tick%16`） |
| 家庭（需求/婚配/生育/照护） | 8 | IdMod(household) | 7 | 草案 13 §5 |
| 聚落（库存/工单/派工/贸易） | 16 | IdMod(settlement) | 7 | `17-project-alice` 交错月更（`system_state.cpp:5274-5413`） |
| 政权（外交/战争评估/科技/忠诚） | 40 | IdMod(realm) | 7 | 月 40 tick；`04-songs-of-foss` 经度槽（`world.lua:137-148`） |
| rtsim 层（离屏聚落/商队/流言） | 10 | Hash | 7 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97,111-190` |
| 环境积分点（非活跃块） | 8 | IdMod(chunk 坐标) | 2 | 草案 13 §4.2；`35-dfhack:plugins/timestream.cpp:100-135` |
| 统计面板/编年史汇总 | 25 帧（仅视图） | — | 仅视图 | 草案 13 §5 |

**哈希 vs 取模**：`IdMod` 对顺序发放的人口/家庭/聚落 ID 均匀且更便宜；`Hash` 用于需与 ID 无关、防同奇偶同拍、跨读档稳定的场景。两者都要在 `freq.ron` 写明，并在 `data_hash` 计入。原型实测（`prototype-results.md` §8）：100 万轻量实体下“按周期+相位分组存储的紧凑 SoA 顺序遍历”0.103 ms/tick，比“原槽位 SoA + 到期桶下标列表”快约 30 倍——**分频实体应按相位桶连续存放或周期性重排，不要把到期桶做成原始 SoA 的离散下标列表**。

### 1.5 4096 桶时间轮

**结论**：所有延迟工作（工单超时、冷却结束、消息过期、路径重试、生长事件、自动存档、剧情定时）统一为可序列化数据，按到期 tick 排入时间轮；桶数 4096（2¹²；400 tick/年 → 覆盖 10.24 年），窗外的进 `BTreeMap<u64, Vec<TimedCmd>>` 溢出表；同刻按 `(category, serial)` 稳定排序；取消/合并用 `CmdId`；桶宽、溢出表、`next_serial` 全部入档并参与 `data_hash`。

```rust
const WHEEL_BUCKETS: usize = 4096;
pub struct TimeWheel { buckets: Vec<Vec<TimedCmd>>, overflow: BTreeMap<u64, Vec<TimedCmd>>, next_serial: u64 }
pub struct TimedCmd { pub due: Tick, pub category: u8, pub seq: u64, pub kind: TimedKind }
impl TimeWheel {
    pub fn schedule(&mut self, due: Tick, category: u8, kind: TimedKind) -> CmdId { /* due < now+BUCKETS 入桶，否则 overflow；seq 单调 */ }
    pub fn cancel(&mut self, id: CmdId) { /* 置墓碑 (id → cancelled)，到期跳过 */ }
    pub fn pop_due(&mut self, now: Tick, out: &mut Vec<TimedCmd>) {
        // 1) 每 tick 把 overflow 中 due < now+BUCKETS 的项移入对应桶
        // 2) 取 buckets[now % BUCKETS]，按 (due, category, seq) 排序后弹出 due <= now 的项
    }
}
```

设计要点：① 桶内项按到期排序，避免同槽“未来项”被提前弹出；② 取消用 `(due, seq)` 代号的墓碑集合，等待自然过期，不做 O(n) 删除；③ 同键合并（如经济请求重排只认最新 `timerid`，`13-widelands:src/economy/economy.cc:1370-1375`）用“取消旧 + 排新”；④ 自动存档必须是排进时间轮的固定世界刻命令，不能按墙钟或帧触发。锚点：`13-widelands:src/commands/cmd_queue.h:28-73`（65536 桶 + 旧全局堆瓶颈注释）、`cmd_queue.cc:73-129`；`07-keeperrl:time_queue.h:49-74`（按行动时刻分桶，玩家优先）；`19-citybound:cb_time/src/actors/mod.rs:58-67`（`sleepers` 二分插入）；反例 `13-widelands:src/logic/game.cc:883-886`（自动保存时机依赖 fps）。

### 1.6 毫秒预算跨帧续跑

**结论**：重且不可拆的工作只能是**同一模拟线程内的跨 tick 可续状态机**：保存游标，每 tick 取时间预算切片，下 tick 续跑；**规则相关的切片必须按固定工作量（节点数/瓦片数/实体数）而非墙钟决定**，墙钟预算只用于“何时暂停”，不得改变“在哪个 tick 完成”（否则不同机器结果分叉）。

```rust
pub struct Budgeted { pub cursor: u32, pub state: u8, pub started_tick: Tick }
pub struct BudgetCfg { pub slice_units: u32, pub slice_us: u32 }   // 例：slice_units=4096 节点 或 1 个 32×32 分区
pub trait Resumable { fn step_slice(&mut self, w: &mut World, b: &mut Budgeted, cfg: &BudgetCfg) -> SliceResult; }
pub enum SliceResult { Pending, Done, Cancelled }
```

范式来自 `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620,682,700`（15 TPS、`atmos.max_process_time=3ms`、每 30 瓦片查一次耗时、游标续跑）；`33-zhulu-rebuild:Scripts/Adapters/ZhuluYearDriverPatch.cs:19-149`（每帧 4 ms + 8 国双停止）；`12-mindustry:core/src/mindustry/ai/Pathfinder.java:26,28,341`（流场 8 ms/60 Hz 分片）；`16-veloren:common/src/slowjob.rs:48`（`SlowJobPool`）。本项目：流场构建按“每 tick 固定 4096 节点（或 1 ms 墙钟上限，取先到者）”，但**完成条件以节点/展示的固定分片数为准**并在 `bench` 报告；分区重建按“整分区”为固定单位（1024 格 BFS 微秒级）；长路径按 `AStar::poll(block=64)` 扩展数分片。

### 1.7 暂停、倍速、单步、自动存档

| 语义 | 规则 | 锚点/反例 |
|---|---|---|
| 暂停 | 不推进 tick；墙钟任务是否暂停按任务类白名单（笔刷/相机/UI 继续；`world_tasks` 停）；暂停期间不改模拟 RNG、不触发模拟查询 | `15-ss14-docs:prediction-guide.md:433-505`（`NextUpdate += Interval`、`AutoPausedField`） |
| 倍速 | 每帧多跑整数 tick，批上限 40、墙钟上限 250 ms、余量钳到 1 刻；如实显示 `achieved_speed` | `01-ashfolk`、`04-songs-of-foss:game.lua:421-491`（`4^speed` 尝试 + 1/120 s 中止） |
| 单步 | 作为命令入队，执行 1 个 tick | — |
| 自动存档 | 时间轮定时事件；原子写 + 3 代备份（见专题 12） | 反例 `13-widelands:game.cc:883-886` |
| 周期计时 | 用绝对到期 tick（`NextTick = last + period`），不累加帧时间；暂停通过时间轴平移（暂停时长不计入世界钟） | `15-ss14-docs:prediction-guide.md:433-505`；反例 `08-dwarfcorp:WorldTime.cs:71` |

### 1.8 确定性契约（与第 12 册衔接）

- L1 硬门禁（D-02）：同构建×同平台×同种子×同命令序列×同线程数×同 `data_hash` → 逐字节一致；跨平台只承诺“逻辑一致（同 tick 同裁决序列）”；L2 查表/自研数学为渐进方向；L3 全定点仅在锁步或跨平台哈希失败时对概率/坐标/弹道热点启用。
- 随机：统一无状态派生 `stream(seed, SystemId, entity_id, tick, salt)`（SplitMix64 派生）；同一 `(system, entity, tick)` 多次取数用单调计数器作 salt 并随实体/系统状态入档；新增 `SystemId` 只追加不复用。查询/预览不得推进模拟流（需要时用独立派生流）。
- 排序：禁止 `HashMap`/`HashSet` 迭代序进入裁决；`FxHashMap` 仅按 key 查；输出排序后再裁决。并行归约不用浮点求和；数值用整数或 Q12 定点（4096=1.0）。
- 时间相关确定性：每块 `SimMode/last_tick` 入档；LOD 顺序无关测试（同种子“全图精算”与“热块+正常镜头移动”在同检查点哈希一致）见专题 12 D12-08；`world_hash` 只哈希整数/定点列与事实列。
- StateHash：每 40 tick（0.1 年）或每 400 tick 哈希一次；失配须定位“首分歧 tick + 阶段 + 实体 + 双份状态/最近同步流”（`17-project-alice:system_state.cpp:5592-5627`；`13-widelands:game.h:67-107`、`gamehost.cc:2105-2180`）。

### 1.9 代表项目、决策与落地

- **代表项目**：`01-ashfolk`（10 Hz、5 档倍速、批 40、墙钟预算、活跃集 `cell-set.ts:1-87`）、`06-rim-rs`（固定步 + 多跑刻 + 哈希错峰）、`14-space-station-14`（固定累加器、帧预算状态机）、`13-widelands`（时间轮 + 同步流）、`16-veloren`（离屏 10 tick 错峰 + 累计 dt）、`04-songs-of-foss`（经度槽均摊）、`17-project-alice`（月更摊日）、`33-zhulu-rebuild`（双停止帧预算）。
- **版本 A/B/C 权衡**：见 §1.2、§1.8；裁决以 A（L1 确定性）为基线，L2/L3 渐进，决策/事件驱动仅用于 L3/rtsim 与可选宏层跳期（须做“跳过 vs 逐刻”等价测试，`35-dfhack:plugins/timestream.cpp:731-755`）。
- **落地清单**：① 冻结 `TimeConfig/frequencies.ron`；② 实现 P1 `advance` + 命令队列；③ `FreqSpec/due` + `freq.ron` 加载校验；④ `TimeWheel(4096)` + `TimedKind` 枚举 + 存档；⑤ `Budgeted/Resumable` 基础设施；⑥ 周期 StateHash + 无头回放（`wb_headless replay --threads 1,8`）；⑦ 暂停/倍速/单步语义表与 HUD `achieved_speed`。
- **验收**：同种子 2,000 刻两次哈希一致；`--threads 1` 与 `--threads 8` 哈希一致；分批 1/2/5 发布哈希一致；`achieved_speed` 在高倍速如实下降；时间轮跨 10 年以上到期顺序正确；暂停/恢复后定时器不齐发。
