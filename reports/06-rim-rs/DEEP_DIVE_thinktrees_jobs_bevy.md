# 06-rim-rs 专项深挖：Think Trees、Jobs 与 Bevy ECS 组织

> 本文是对 `reports/06-rim-rs/REPORT.md` 的**子系统级追加深挖**（独立专项文档，不改动主报告），聚焦四个问题：(1) ThinkTree 解释器与 Job 调度的完整机制；(2) Jobs / 工作优先级 / WorkGiver / 预留系统的代码结构；(3) Bevy 0.19 前端如何用 Schedule / SystemSet / Resource 组织并与“引擎无关模拟核心”解耦；(4) 地图/房间/温度/光照/电网/健康/战斗/寻路/存档/随机数的落点索引。
>
> - 所有 `路径:行号` 均以 `repos/06-rim-rs/` 为根，已逐条对照源码核实；推断处标 `[推断]`、归纳处标 `[归纳]`。
> - **本专项精读范围**（均以 Read 全文或分段通读）：`crates/rimworld_sim/src/` 下 `think.rs`(1532 行)、`job.rs`(844)、`work.rs`(677)、`reservation.rs`(448)、`sim.rs`(分段通读关键区段约 1700 行)、`rand.rs`(403)、`path.rs`(前 460 行)、`region.rs`(前 560 行)、`pawn.rs`(232)、`map.rs`(前 560 行)、`grid.rs`(194)、`hash.rs`(86)、`camera.rs`(134)、`health.rs`(前 960 行)、`combat.rs`(180)、`light.rs`(178)、`needs.rs`(前 500 行)、`mood.rs`(前 420 行 + 650–720)、`bills.rs`(前 370 行)、`food.rs`(前 300 行)、`haul.rs`(375)、`storage.rs`(前 120 行)、`roof.rs`(前 330 行)、`rest.rs`(前 130 行)、`stats.rs`(前 130 行)、`geom.rs`(前 100 行)、`netsort.rs`(前 60 行)、`climate.rs`(122)、`native_mapgen.rs`(前 260 行)、`scenario.rs`(前 80 行)；`sim/` 下 `save.rs`(255)、`temperature.rs`(433)、`power.rs`(前 800 行)、`lighting.rs`(159)、`combat.rs`(258)、`mood.rs`(前 140 行)、`cooking.rs`(前 260 行)、`construction.rs`(前 140 + 540–700 + 975–1090 + 1252 起)、`orders.rs`(前 260 行)、`work_settings.rs`(101)、`tending.rs`(前 70 行)、`rescuing.rs`(前 60 行)、`wildlife.rs`(前 70 行)、`ranged.rs`(前 110 行)；`crates/rimworld_defs/src/` 下 `think.rs`(204)、`database.rs`(133)、`typed.rs`(前 80 行)、`lib.rs`；`crates/rimworld_app/src/` 下 `main.rs`(242)、`boot.rs`(564)、`view.rs`(195)、`camera.rs`(266)、`interact.rs`(前 130 行)、`graphics.rs`(130–260 + 490–570 + 806–1015)、`script.rs`(1–120 + 230–300)、`autotest.rs`(前 70 行)、`designate.rs`(200–260)、`ui/mod.rs`(1–120 + 150–300 + 600–830 + 896–960)、`ui/float_menu.rs`(125–275)、`ui/select.rs`(485–560)、`ui/designator.rs`(715–760)；以及 `README.md`、`docs/architecture.md`、`docs/status.md`、`docs/compatibility.md` 与 6 个测试文件头。
> - **规模读数**（`wc -l` / `grep -c` 实测）：工作区 4 个 crate，`crates/` 下 173 个 `.rs` 共 77,281 行；`rimworld_sim/src/sim/` 有 35 个 driver 模块；`sim.rs` 单文件 4,258 行、`impl Sim` 方法 107 个；`JobKind` 34 个变体、`JobEvent` 51 个变体、`impl WorkGiver` 24 处；`COMPATIBILITY TODO` 全仓 308 处（`rimworld_sim/src` 274、`rimworld_app/src` 29、`rimworld_defs/src` 5）；`DIFFERENTIAL VERIFIED` 6 处；`#[test]` 在 `rimworld_sim/{src,tests}`、`rimworld_defs/src`、`rimworld_app/src` 三处合计 382 个（其中 `tests/differential*.rs` 95、`tests/real_*.rs` 83、`src` 内单测 149）。

---

## 0. 一页速览：这套 AI/调度子系统长什么样

用一句话概括：**rim-rs 的 AI 不是 ECS 组件驱动的“系统”，而是一个单线程的、按原游戏规则逐 tick 推进的“大状态机（`Sim`）”：每个 Pawn 在哈希错开的 interval tick 上运行 XML 数据驱动的行为树（ThinkTree），产出“数据型 Job + 阶段枚举”；`Sim::tick` 在每 tick 中按固定顺序调用 50 多个 driver 分支，driver 通过 `JobEvent` 回报到达/完成/失败；多 Pawn 竞争用声明式 `ReservationManager`/`DestinationManager` 互斥，而不是中央工作队列。** Bevy 只出现在 `rimworld_app` crate，负责渲染、输入、自绘 UI 与用 `FixedUpdate` 驱动 `Sim::tick()`。

```text
                   ┌──────────────── rimworld_defs (引擎无关) ────────────────┐
                   │ DefDatabase(XmlNode) → GameDefs ── ThinkTreeDef(ThinkNodeSpec) │
                   └───────────────────────────────┬─────────────────────────────┘
                                                   ▼
 ┌────────── rimworld_sim (无 Bevy 依赖，确定性单线程，60 tick/s) ───────────┐
 │ Sim::tick():                                                             │
 │   1) 环境前段: sky_glow / outdoor temp / roofs / room temps               │
 │   2) for pawn i: [dead? skip] body_heat(250) → carried? → move_costs     │
 │        → melee_tick/predator_tick/stance_tick → tick_job()  ─┐           │
 │        → JobEvent 大 match 调 Sim 方法                       │           │
 │        → handle_door_contact/sync_carried_pawn/verb_tick     │           │
 │        → 躺醒时每 211 tick check_for_job_override()          │           │
 │        → interval_part(i): 到点则 tick_interval():           │           │
 │             driver interval work → Wait 到期 → health →      │           │
 │             mind_state → [job==None] find_and_start_job()    │           │
 │             → needs(150 hash)                                │           │
 │        where find_and_start_job → think_for(i) → think(tree) │           │
 │              → ThinkResult{job,tag,trail,queue} → start_job()│           │
 │   3) 环境后段: projectiles/doors/fuel/power/heat/rot/plants/  │           │
 │        power nets/light refresh 等 20 余步                    │           │
 └───────────────────────────────┬──────────────────────────────────────────┘
                                 │ Command(apply) / tick() / save() / load() / 只读查询
                                 ▼
 ┌────────── rimworld_app (Bevy 0.19，前端) ────────────────────────────────┐
 │ Resources: SimState, SimSpeed, ...  Schedule: FixedUpdate(tick_sim)     │
 │ Update 链: CameraInputSet → UiSet::Begin → UiSet::Widgets(chain) →      │
 │            UiSet::End → DesignatePlugin → DesignatorSet → SelectSet →   │
 │            InteractSet → (graphics/view sync 无显式顺序，读 SimState)     │
 └─────────────────────────────────────────────────────────────────────────┘
```

**ThinkTree → Job → Driver 的三层契约**（本专项的主线）：

| 层 | 数据/接口 | 谁生产 | 谁消费 | 持久化 |
|---|---|---|---|---|
| 决策层 | `ThinkTreeDef`/`ThinkNodeSpec`（XML）+ `PawnFacts`/`ThinkContext` | `rimworld_defs/src/think.rs`、`sim.rs:3475` `think_for` | `think.rs:222` `think()` | 只有 `mind.think_data`（节点冷却）与 `think_trail` 进存档 |
| 任务层 | `Job { def, kind: JobKind, forced, urgency, start_tick }` + `target_queue/b/count_queue` | `JobGiver_*`、`WorkGiver::job_on_*`、玩家命令 | `Sim::start_job`（预留+寻路）、`tick_job` | `Pawn.job` 随 `Pawn` 进存档 |
| 执行层 | `JobEvent`（51 变体）→ `Sim` 上的 `*_interval` / `*_arrived` 方法 | `tick_job` 与各 `sim/*.rs` driver | `Sim::tick` 的大 `match` | 进度在 `JobKind` 的阶段枚举里（如 `ticks_left`、`work_left`、`stage`） |

---

## 1. Think Trees 深挖

### 1.1 Def 层：数据格式与 `save_key`

`crates/rimworld_defs/src/think.rs` 只有 204 行，把一棵思考树当作**带参数的通用节点树**保存，不理解任何具体节点语义（“The simulation decides which classes it understands”，`rimworld_defs/src/think.rs:6-8`）：

- `ThinkNodeSpec`（`rimworld_defs/src/think.rs:14-27`）字段：`class: String`（C# 类名，如 `ThinkNode_Priority`、`JobGiver_WanderColony`）、`sub_nodes: Vec<ThinkNodeSpec>`、`params: XmlNode`（原节点的克隆但去掉 `<subNodes>` 子节点，`from_xml` 中 `params.children.retain(|c| c.name != "subNodes")`，`rimworld_defs/src/think.rs:41-42`）、`save_key: i32`。
- `from_xml`（`30-49`）：只读 `<subNodes>` 下的 `<li>`，节点的 `class` 取 `Class` 属性，其余元素全部留给 `param(name)` 查询（`child_text`, `59-61`）。
- `from_def`（`98-123`）：读 `<thinkRoot>`、`<insertTag>`、`<insertPriority>`（缺省 0.0，解析失败 push warning）；对根调用 `assign_keys(stable_string_hash(def_name), &mut 0)`。
- `assign_keys`（`51-57`）先序编号：`save_key = hash_combine(tree_hash, preorder_index)`，`tree_hash = stable_string_hash(defName)`。`stable_string_hash` 是原游戏 `GenText.StableStringHash`（初值 23，UTF-16 逐码元 `h*31 + u`，`142-145`），`hash_combine` 是 `Gen.HashCombineInt`（`148-153`）。注释自述为近似（`23-25`）：原游戏用“类名 hash 并在所有树中按加载序重掷冲突”生成 `UniqueSaveKey`，这里改为“树名 hash + 先序下标”，好处是稳定且无碰撞重排，代价是**与原游戏 per-pawn `thinkData` 的键不一一对应**（只影响读原游戏存档，而本项目不读原存档）。
- `ThinkTreeDef`（`82-89`）：`def_name`、`root: Option<ThinkNodeSpec>`、`insert_tag: Option<String>`、`insert_priority: f32`。`subtree_refs()`（`126-138`）遍历 `ThinkNode_Subtree` 的 `treeDef` 引用，供 Def 校验闭包。
- 关键点：`ThinkNodeSpec` 是树的**唯一真值**，运行时按 `class` 字符串 `match` 分派（`rimworld_sim/src/think.rs:285-286`）；新增节点类型 = 在 `eval_inner` 加一个 match 分支 + 在 `is_supported` 加字符串（`think.rs:1199-1234`），无需改 Def 层、无需改数据结构。这是“**XML 是程序、解释器是 Rust match**”的设计，也是 `ThinkNode_SubtreesByTag` 能成为数据级 Mod 挂点的原因（`rimworld_defs/src/think.rs:85-87`）。

### 1.2 求值算法：`think` / `eval` / `eval_children` / `eval_inner`

入口与递归骨架（`rimworld_sim/src/think.rs:42-45, 207-277`）：

```rust
const MAX_DEPTH: usize = 64;
const IDLE_ERROR_WAIT_TICKS: u32 = 100; // 近似值, COMPATIBILITY TODO

pub struct ThinkResult {
    pub job: Job,
    pub tag: Option<String>,              // 最近一层 ThinkNode_Tagger 的 tagToGive
    pub trail: Vec<String>,               // 根→giver 的短标签路径(调试/覆盖判定)
    pub next_idle_is_wait: Option<bool>,  // 闲逛 giver 翻转的轮换标志
    pub queue: Vec<ItemId>,               // JobGiver_Work 输出的 targetQueueA
}

pub fn think(tree: &ThinkTreeDef, ctx: &mut ThinkContext<'_>) -> Option<ThinkResult> {
    let root = tree.root.as_ref()?;
    let mut trail = vec![tree.def_name.clone()];
    let (job, tag) = eval(root, ctx, 0, &mut trail)?;
    Some(ThinkResult { job, tag, trail,
        next_idle_is_wait: ctx.next_idle_is_wait_out,
        queue: std::mem::take(&mut ctx.job_queue_out) })
}

fn eval(node, ctx, depth, trail) -> Option<(Job, Option<String>)> {
    if depth > MAX_DEPTH { return None; }          // 防环/防深树
    trail.push(label(node));                        // "Subtree(Core)" / "Tagger(Idle)" / "Priority"
    let result = eval_inner(node, ctx, depth, trail);
    if result.is_none() { trail.pop(); }            // 只保留成功路径（失败分支回溯）
    result
}

fn eval_children(node, ctx, depth, trail) -> Option<(Job, Option<String>)> {
    node.sub_nodes.iter().find_map(|c| eval(c, ctx, depth + 1, trail)) // 顺序尝试, 首个 Some 胜出
}
```

语义要点（与行为树标准语义的对照）：

1. **“Priority/Selector”即 `find_map`**：顺序尝试，第一个产出 Job 的子节点获胜；子节点若能求值但返回 `None`（条件不成立/giver 无工作），落到下一个兄弟。`think.rs:4` 注释与 `think.rs:14-16` 明确：“Anything we do not implement yet yields no job, so evaluation falls through to later siblings”。
2. **无 Success/Failure 自动续跑，无 Action 节点**：所有“动作”都收敛成叶子 `JobGiver_*` 返回一个 `Job`；复合节点只有选择器（Priority、Tagger、Subtree、SubtreesByTag、Conditional、PrioritySorter）。`[归纳]` 这是一棵“决策选择树”而非传统行为树（没有 running/success 状态，也不跨 tick 保存节点状态；每 tick 的新决策从根重新求值）。
3. **单次调用即短路**：`think()` 返回第一个 Job；一次未能产出 Job 则返回 `None`，调用方（`find_and_start_job`）要么给 downed 的特殊 job，要么清空 job 等下一次 interval tick（`sim.rs:1516-1546`）。
4. **`label()` 清洗 trail**（`think.rs:235-249`）：去掉 `ThinkNode_` 前缀；对 Subtree/Tagger/SubtreesByTag 追加参数，故 `trail` 形如 `["Humanlike","Priority","ConditionalColonist","Tagger(Idle)","JobGiver_WanderColony"]`（测试 `think.rs:1404-1413` 断言）。`trail` 有两个用途：(a) 调试展示到 `Pawn.think_trail`；(b) `check_for_job_override` 判定“同 job 且同 trail”是否视为延续（`sim.rs:2301`）。
5. **深度上限 64**：超限静默 `None`，不报错（`think.rs:257-259`）。
6. **副作用受控**：`ThinkContext` 持有 `&mut Rand`、`&mut IngestionSpotOrder`、`job_queue_out`、`next_idle_is_wait_out`、`think_data: BTreeMap<i32,i64>`、`unsupported: BTreeSet<String>`；只有 White-list 的叶子与分支会写它们。`think_for` 在调用前 `clone` 了 `think_data` 并在调用后写回（`sim.rs:3685, 3698, 3721`）。

### 1.3 节点类型全集（`eval_inner`，`think.rs:279-575`）

下表把 `eval_inner` 的每个 `match` 分支、语义、参数、副作用与锚点一次列全（`未实现` 分支是 `_ => ctx.unsupported.insert(class); None`，`think.rs:570-573`）：

| 节点类名（XML `Class`） | 类别 | 语义 | 读取参数 | 锚点 |
|---|---|---|---|---|
| `ThinkNode_Priority` | 选择器 | 顺序尝试子节点，首个返回 Job 者胜 | — | `think.rs:287` |
| `ThinkNode_PrioritySorter` | 选择器(优先级) | 打乱子节点 → 循环挑 `priority>0 && >=minPriority` 最高者求值，失败则移出工作集再挑 | `minPriority`（默认 0.0） | `think.rs:288-314` |
| `ThinkNode_Tagger` | 装饰器 | 同 Priority；若子节点未给 tag 则赋 `tagToGive` | `tagToGive` | `think.rs:315-321` |
| `ThinkNode_Subtree` | 引用 | 取 `treeDef` 指向的树根以 `depth+1` 求值 | `treeDef`（必填，缺失→`?` 返回 None） | `think.rs:322-326` |
| `ThinkNode_SubtreesByTag` | Mod 挂点 | 收集所有 `insert_tag == insertTag` 的树，按 `insert_priority` 降序求值 | `insertTag` | `think.rs:327-340` |
| `ThinkNode_Conditional*`（前缀匹配） | 条件/装饰器 | 调 `condition()`：`Some(holds)` 与 `invert`（`eq_ignore_ascii_case("true")`）比较，相等则当 Priority 求值子节点；`None`（未实现）记入 `unsupported` 并返回 None | 节点自定义（`invert`,`pawnKind`,`state`,`stateClass`,`states`,`need`,`threshold`） | `think.rs:341-354` |
| `ThinkNode_ChancePerHour_Constant` | 概率门 | 每 2500 tick（每节点）至多试一次；独立种子流 MTB 抽签；成功才求值子节点 | `mtbDays`/`mtbHours` | `think.rs:358-392` |
| `JobGiver_ExitMapRandom` | 叶子 giver | 下地者不触发；随机出口点（≤40 次尝试）→ `ExitMap` | `defaultLocomotion` | `think.rs:393`、`1128-1172` |
| `JobGiver_WanderColony` / `WanderAnywhere` / `WanderCurrentRoom` | 叶子 giver | 调 `think_idle`：等待/闲逛交替（翻转 `next_idle_is_wait`），选可达且可预留目的地 | `ticksBetweenWandersRange`（`"lo~hi"`）、`wanderRadius` | `think.rs:394-427`、`1181-1196`；`job.rs:655-700` |
| `JobGiver_Manhunter` | 叶子 giver | 有 `manhunter_target` 时给 `AttackMelee` | — | `think.rs:429-440` |
| `JobGiver_Orders` | 叶子 giver | 已征召 → `WaitCombat`（原地待命） | — | `think.rs:442-453` |
| `JobGiver_GetRest` | 叶子 giver | `rest_level > maxLevelPercentage` 则不给；有可用床→`LayDown{bed}`，否则 `find_ground_sleep_spot`→`LayDown{spot, bed:None}` | `maxLevelPercentage`（默认 1.0） | `think.rs:454-516`、`1175-1179` |
| `JobGiver_GetFood` | 叶子 giver | 人类：`best_food_source` + `spot_to_chew_standing_near` + `will_ingest_stack_count` → `Ingest{GotoFood{dest}}`；动物：直接取预搜索的 `animal_food(_whole_map)` | `minCategory`（默认 Fed）、`maxLevelPercentage`、`forceScanWholeMap` | `think.rs:517`、`1024-1118` |
| `ThinkNode_Priority_GetJoy` | 选择器 | 直接 `eval_children`（名字里带 Priority 但实现同 Priority） | — | `think.rs:518` |
| `JobGiver_GetJoyInBed` | 叶子 giver | 恒 `None`（COMPATIBILITY TODO：躺着醒着时的娱乐未实现） | — | `think.rs:519-523` |
| `JobGiver_GetJoy` / `JobGiver_IdleJoy` | 叶子 giver | 取 `recreation::get_joy`；`IdleJoy` 还要求 `tick >= GAME_START_NO_IDLE_JOY_TICKS(60000)` 且 `allows_joy(assignment)` | — | `think.rs:524-548` |
| `JobGiver_SeekSafeTemperature` | 叶子 giver | 仅当严重失温/中暑（Hypothermia/Heatstroke stage≥3）：室温舒适→`Wait_SafeTemperature`(500 tick)，否则 BFS 找第一个室温舒适房间的随机格→`Goto`；无则返回 None | — | `think.rs:549`、`577-640` |
| `JobGiver_Work` | 叶子 giver | 调 `try_issue_job`（普通/emergency 列表）；把 `work.queue` 写入 `job_queue_out` | `emergency`（`"true"`） | `think.rs:550-557`、`705-737` |
| `JobGiver_IdleError` | 叶子 giver | 兜底：`Wait{expiry_interval: 100}` | — | `think.rs:558-569` |
| 其他 | 未实现 | 记 `unsupported`，返回 None | — | `think.rs:570-573` |

`is_supported(class)`（`think.rs:1199-1234`）列了 31 个支持类名（含 4 个别名条件），供 `boot.rs:229-234` 与测试 `real_think.rs` 用 `support_stats()`（`think.rs:1237-1248`，遍历根、**不跟 Subtree**）打印覆盖统计——这是一个很好的“数据驱动系统上线体检”实践：用真实游戏 XML 统计解释器覆盖率，未覆盖节点自动退化为“没找到工作”。

### 1.4 `PrioritySorter`：确定性“带权随机排序”算法

`ThinkNode_PrioritySorter`（`think.rs:288-314`）是唯一带“决策权”的选择器，算法分两步：

伪代码（逐行对应源码）：

```text
min_priority = param("minPriority").parse_or(0.0)
# 1) 随机插入式洗牌（注意不是 Fisher-Yates！）——等价于均匀随机排列
working = []
for child in node.sub_nodes:
    at = rng.range(0, len(working) - 1)        # rng.range(max<=min) 不抽签, 见 rand.rs:106-112
    working.insert(min(at, len(working)), child)
# 2) 反复取当前 priority 最大的子节点求值；失败就从工作集移除
loop:
    best = None
    for i, c in working:
        p = priority(c, ctx.pawn)
        if p > 0.0 and p >= min_priority and (best is None or p > best.p):   # 严格 >, 平局保留靠前的
            best = (i, p)
    (i, _) = best or return None               # 没有候选即返回
    if let Some(result) = eval(working[i]):
        return Some(result)
    working.remove(i)                          # 该子节点这次无工作, 排除后重新挑
```

三点设计洞察：

- **洗牌只为打平局**：`priority()` 只给 4 类节点返回值，其余（`JobGiver_Wander*`、`Conditional*`、`Tagger` 等）一律 0.0（`think.rs:660`）；但 `Conditional<JobGiver_Work>` 这类包装节点自身 priority 为 0，意味着它在 `PrioritySorter` 下**永远不会被选中**——`[推断]` 真实游戏里的 Humanlike 主树 `PrioritySorter` 子节点要么是直接 giver 要么是带 priority 的 `ThinkNode_Priority_GetJoy`，条件包装一般出现在 `Priority` 之下；`think.rs:1299-1301` 的测试树即 `<ThinkNode_PrioritySorter><li Class="JobGiver_Work"/></ThinkNode_PrioritySorter>`。
- **洗牌消耗 RNG**：子节点数为 n 时，第 1 个插入 `range(0,-1)` 不抽签，之后 n-1 次 `range(0, len-1)` 均抽签（长度≥1）；`rand.rs:106-112` 的 `range(min,max)` 当 `max<=min` 返回 min 且不抽签，当 `max>min` 用 `|hash % width|`（有符号余数取绝对值）。抽签次数与原游戏对齐的意图很明显（`rand.rs:1-8`），**`PrioritySorter` 每被求值一次就消耗 n-1 个随机数**，这会改变全局流位置——因此 `think_for` 必须按原游戏完全相同的顺序、相同的候选集合来求值，否则后续所有随机结果偏移（`[推断]` 这也是作者坚持复刻 `.NET` 排序、4 叉堆与 `Reservoir` 抽签次数的根本原因）。
- **priority 取值表**（`think.rs:645-662`、`work.rs:177-187`、`food.rs:79-93`、`recreation.rs:52-65`、`rest.rs:94-124`）：

| 节点 | 条件 | 值 | 锚点 |
|---|---|---|---|
| `JobGiver_GetRest` | `rest_level <= max` 且 `can_fall_asleep`（不饥饿且 `< 0.75.min(1.0-0.01)`）；Sleep 时段恒 8.0；Anything/Joy 时段 `rest<0.3` 时 8.0；Meditate 时段 `rest<0.16` 时 8.0；否则 0 | **8.0** | `think.rs:647-653`；`rest.rs:16-19, 84-124` |
| `JobGiver_GetFood` | `hunger >= minCategory` 且 `percent <= maxLevelPercentage` 且 `percent < want_eat(0.3)` → 9.5，否则 0 | **9.5** | `think.rs:655-658`；`food.rs:20, 79-93` |
| `JobGiver_Work` | 有 work 设置；Anything=5.5、Work=9.0、Sleep=3.0、Joy/Meditate=2.0 | **2.0–9.0** | `think.rs:654`；`work.rs:177-187` |
| `ThinkNode_Priority_GetJoy` | 无 joy→0；`tick < 5000`→0；Anything 且 `joy<0.35`→6.0；Joy 且 `<0.95`→7.0；Sleep 且 `<0.95`→2.0 | **6.0/7.0/2.0** | `think.rs:659`；`recreation.rs:52-65` |
| 其它（含 `Conditional*`、`Tagger`、`Subtree*`、`Wander*`、`IdleError`） | — | **0.0** | `think.rs:660` |

`[归纳]` 从数值上看，一个“Work 时段且饿了”的殖民者：Food=9.5 > Work=9.0，**先吃饭再工作**；Sleep 时段 Rest=8.0 > Food 9.5? 否——Rest 8.0 < Food 9.5，所以**饿着肚子睡觉时会先吃完再睡**；Joy 时段 Work 2.0、Joy 7.0、Food 9.5 → 先吃、再玩、再干活、最后才睡（若任何分 >0 的候选都失败，才落到 `PrioritySorter` 之外的兄弟）。`get_rest_priority` 对 Sleep 时段给 8.0、对 Work 时段给 0.0 的设计使“工作时间绝不想睡”（除非被 sleep 时段或经历了 30 tick 的 involuntary sleep：`needs.rs:389-460` 在休息值为 0 持续超阈值后用 MTB 抽签触发 `start_involuntary_sleep`，`sim.rs:2220-2236` `force_sleep=true` 的 LayDown 不预留地面格）。

### 1.5 条件节点全集（`condition()`，`think.rs:667-701`）

| 条件类名 | 返回值（`Some(bool)`） | 备注 |
|---|---|---|
| `ConditionalColonist` / `ConditionalOfPlayerFaction` / `ConditionalPlayerControlledColonist` / `ConditionalHasFaction` | `pawn.is_colonist` | 四个全映射到同一布尔；COMPATIBILITY TODO：阵营未建模（`think.rs:665-666`） |
| `ConditionalPawnKind` | `param("pawnKind") == Some(pawn.kind_def_name)` | 字符串比较 Def 名 |
| `ConditionalStarving` | `pawn.starving` | |
| `ConditionalAnimalWrongSeason` | `pawn.wrong_season` | 由 `sim.rs:3491` `leave_facts` 计算 |
| `ConditionalDangerousTemperature` | `pawn.dangerous_temperature` | “comfortable ± 10, inclusive”（`PawnFacts` 注释 `think.rs:87-89`） |
| `ConditionalOutdoorTemperature` | `pawn.outdoor` | |
| `ConditionalCanReachMapEdge` | `pawn.can_reach_map_edge` | |
| `ConditionalExitTimedOut` | 恒 `false` | 注释：`exitMapAfterTick −99999` 从不设截止（`think.rs:679-680`） |
| `ConditionalMentalState` | `mental_state.is_some() && == param("state")` | |
| `ConditionalMentalStateClass` | `mental_state_class == param("stateClass")` | 取 `MentalStateDef.stateClass` |
| `ConditionalMentalStates` | `params.child_list_texts("states")` 任一相等 | 列表条件 |
| `ConditionalNeedPercentageAbove`（仅当 `need=="Joy"`） | `joy.level > threshold`（f32 解析失败→`None`） | 其它 need 落入 `_ => None` 记入 `unsupported` |
| 其它 | `None`（视为未实现） | 计入 `ctx.unsupported` |

**设计要点**：条件函数是**纯读 `PawnFacts`** 的 `fn(class, node, &PawnFacts) -> Option<bool>`，`PawnFacts` 在 `think_for`（`sim.rs:3594-3645`）里一次性从 `Sim` 与 `Pawn` 快照出 26 个字段（`kind_def_name, is_colonist, at, next_idle_is_wait, move_costs, rest_level, starving, humanlike, hour, assignment, food: Option<FoodFacts>, race, ever_work, carrying_capacity, incapable, temperature: Option<TemperatureFacts>, joy: Option<JoyFacts>, mental_state, drafted, mental_state_class, manhunter_target, wrong_season, dangerous_temperature, outdoor, can_reach_map_edge, id_number, downed`，`think.rs:48-97`）。这把“感知”与“决策”分开，条件分支测试时无需构造完整 `Pawn`——`think.rs:1250-1532` 的 4 个单测直接构造 `ThinkContext`+`PawnFacts` 用手写 XML 跑完整解释器（如 `colonist_falls_through_to_tagged_wander` 断言 trail 精确等于 5 段、`unsupported` 含 `ThinkNode_ConditionalPrisoner`）。

### 1.6 `ThinkNode_ChancePerHour_Constant`：冷却、种子与独立随机流

这是全系统最精细的节点（`think.rs:355-392`），完整转述：

```text
key  = node.save_key                     # 树名 hash + 先序下标, per-node 唯一
now  = ctx.tick
last = ctx.think_data.get(key).unwrap_or(-99_999)
if now < last + 2500: return None        # 冷却：每节点 2500 tick(=1 小时)内至多尝试一次
ctx.think_data.insert(key, now)          # 先记账再抽签（无论成败）
days  = param("mtbDays").parse_or(-1.0)
hours = param("mtbHours").parse_or(-1.0)
mtb = if days > 0 { days*24 } else { hours }
if mtb <= 0: return None
salt   = hash_combine(key, 26_504_059)
offset = hash_combine(pawn.id_number, 169_495_093)         # 与 hash_offset 同源
seed   = hash_combine(hash_combine(offset, (abs_tick/2500) as i32), salt)
ctx.rng.push_state_seeded(seed)                            # 保存主状态, 切到独立流(seed,0)
happens = ctx.rng.mtb_event_occurs(mtb, 2500.0, 2500.0)    # unit=1h, check=1h
ctx.rng.pop_state()                                        # 恢复主状态（主随机流未被推进）
if happens { eval_children(...) } else { None }
```

- **为何是“小时种子流”**：每小时（`abs_tick/2500`）同一节点同一 Pawn 的种子相同，且 `push_state_seeded` 把主 `Rand` 的 `(seed, iterations)` 压栈、切到 `(seed, 0)`、抽完再弹回（`rand.rs:64-83`），因此**主流的抽签次数不受影响**。`[推断]` 这一做法让“稀有随机事件”（如心情崩溃/闲逛触发）不会因为某 pawn 的思考顺序变化而扰动其它系统的随机序列，同时保留了逐小时的确定性（`abs_tick` 含 `start_day_of_year*60000 + START_HOUR(6)*2500`，`sim.rs:705-711`）。
- **`mtb_event_occurs` 的小概率保护**（`rand.rs:158-186`）：`chance = check_ticks / (mtb*unit)`；若 `chance < 1e-4`，反复 `×8` 并 `gate /= 8`，先抽一次 `value() > gate` 则直接 false（省下第二次抽签），否则再抽 `value() < chance`。守卫顺序（`mtb==INFINITY`→false、`==0`→true、`<0`→true、`unit<=0||check<=0`→false）也与原游戏一致，而且**守卫路径不抽签**（`rand.rs:325-346` 测试验证）。
- **状态持久化**：`think_data` 存在 `Pawn.mind.think_data: BTreeMap<i32, i64>`（`mood.rs:655-663` `MindState`），随 `Pawn` 进存档（serde）。`think_for` 把 `pawn.mind.think_data.clone()` 交给 `ThinkContext`，求值结束后 `std::mem::take` 写回（`sim.rs:3685, 3698, 3721`），所以读档后冷却不丢。
- **与“每 tick 重算”的对比**：无此节点时，概率门必须依靠外部的 hash interval（如每 2500 tick 抽一次）实现，而数据里的 `mtbDays/mtbHours` 本身就编码了“按小时”语义；把它做成节点让所有 XML 配置的概率门自动获得冷却+独立流语义。**可迁移点**：任何“低频随机检查”都用 `(entity_id, node_key, hour_bucket)` 派生种子，就能同时获得确定性、零串扰与无状态持久化（仅存 last_try_tick）。

### 1.7 几个叶子的实现细节与近似点

1. **`JobGiver_Work`**（`think.rs:550-557`，`try_work` `705-737`）：读 `emergency` 参数选 `lists.emergency` 或 `lists.normal`；构造 `WorkContext`（含 `rng: RefCell<&mut Rand>` 以允许扫描阶段的 `RefCell` 内部可变借用，`work.rs:196`）和 `GiverEnv`，把 `work_giver_for` 作为 `providers` 闭包传给 `try_issue_job`；结果 `WorkJob{job, queue, giver}` 的 `queue` 写入 `ctx.job_queue_out`，由 `think()` 搬进 `ThinkResult.queue`，再由 `find_and_start_job` 写入 `Pawn.target_queue`（`sim.rs:1533`）。**这是 ThinkTree 与 Work 扫描器的唯一连接点。** `prioritized_work`（`think.rs:743-800`）是浮菜单“Prioritize …”用的变体：按 Def 数据库序枚举每个 work type 的 `givers_by_priority`，过滤 `drafted && !can_be_done_while_drafted` 与 `!direct_orderable`，逐个 `work_giver_for`→`should_skip`→`job_on_target`。
2. **`JobGiver_GetFood`**（`think.rs:1041-1118`）：人类分支先校验 `hunger >= minCategory && percent <= max_level`，构造 `Eater{race, humanlike, at, move_costs, hunger, temperature: outdoor_temperature}`，用 `reservations.can_reserve(claimant, Target::Item(id), stack, 10, 1)`（最多 10 人共享 Reserve，`MAX_FOOD_RESERVERS=10`）作为谓词调 `food::best_food_source`；拿到 item 后**必须**验证 `spot_to_chew_standing_near`（没有进食站位就不给 job，原游戏行为），再 `will_ingest_stack_count`（四舍五入 ties-to-even、至少 1、封顶 `maxNumToIngestAtOnce`）算份数，`touch_destination` 决定站位格，产出 `Ingest{food, count, reserved: 0, stage: GotoFood{dest}}`。动物分支不扫描，直接用 `ConstructionEnv` 里预计算的 `animal_food`/`animal_food_whole_map`（`sim.rs:3485-3490`）。`best_food_source`（`food.rs:216-261`）：对全图 items 线性扫，跳过 `forbidden` 与人类看到的 `corpse_of`，`food_optimality = 300 - manhattan_dist + 心情曲线修正 + 将腐+12 + humanlike optimality_offset`，`min_preferability` 按饥饿等级放宽（Starving→`DesperateOnly`、UrgentlyHungry→`RawBad`、否则 `MealAwful`，非人类→`NeverForNutrition`），同分后出现者胜（`score < best_score` 才跳过）。
3. **`JobGiver_GetRest`**（`think.rs:454-516`）：先判 `ctx.pawn.rest_level? > rest_max_level(node)`（`?` 使没有 rest need 者直接 None）；再 `beds` 环境下调用 `rest::find_bed_for(defs, map, regions.connected, reservations, claimant, at, owned_bed, occupancy)`，找到则 `LayDown{spot: sleeping_slot(0), bed: Some(id)}`；否则 `find_ground_sleep_spot`（原地合法则原地，否则 radius 4 再 12 的 `try_random_closewalk_cell_near`，`rest.rs:127-160`）；`valid = !terrain.avoid_wander && can_reserve(Cell)`。
4. **`seek_safe_temperature`**（`think.rs:577-640`）：`serious_injury` 要求 `Hypothermia|Heatstroke` 的 stage 索引 ≥3（`sim.rs:3454-3472` `temperature_facts` 用 `d.stages.iter().rposition(|st| h.severity >= st.min_severity) >= Some(3)`）；`comfy` 区间来自 `pawn_stat_of(i, "ComfyTemperatureMin/Max")`；`regions.traverse(root, ..., max_regions=9999)` 跳过 Portal，对每个 region 取 `cells` 列表随机一格判其 `room_of_region` 室温是否在 `comfy` 内，命中则 `Goto` 到该格；否则原地 `Wait_SafeTemperature` 500 tick 或 `found?` 返回 None。
5. **`think_idle`**（`job.rs:655-700`）：`next_is_wait` 为真→`Wait_Wander` 等待 `range_inclusive(wait_ticks.0, wait_ticks.1)`（默认 125–200 tick，`WanderParams::default` `job.rs:629-636`）；否则 `colony_wander_root` 选目标（Colony 根 = 随机可到达的闲散殖民者位置，`cell_finder.rs:201`）→`random_wander_dest_for`（≤35 次尝试，每次最多取 5 个候选格，逐步放宽，`cell_finder.rs:112-166`）；目标等于原地也转为等待。返回 `(job, flag)` 且 flag 必翻转——即使无 job，调用方也写回 `next_idle_is_wait`，保证交替节奏不卡死。
6. **`JobGiver_IdleError`**：兜底 `Wait{expiry_interval: 100}`，常量注明是“assumption / currently approximate”（`think.rs:43-45`）。
7. **`JobGiver_ExitMapRandom` / `random_exit_spot`**（`think.rs:1128-1172`）：下地者不触发；≤40 次尝试随机 x/z 后推到四边之一（`rng.range_inclusive(0,3)`），要求 `standable && (c==at || regions.connected(at,c))`；返回 `ExitMap{dest}`，`urgency` 取 `defaultLocomotion`（Walk/Amble/Sprint，未知→Jog）。近似点：未做 15 次后的危险放宽、危险地形、门、飞行出口。
8. **`JobGiver_GetJoy` / `IdleJoy`**（`think.rs:524-548`）：依赖 `recreation::get_joy` 返回 `JobKind::Joy{activity, stage}`；`recreation::JoyFacts` 在 `sim.rs:3616-3626` 用 `joy::joy_facts(...)` 现场组装（含 `owned_room` 与 `outdoor_rooms`）。`JoyActivity` 三种：`Walk{path:[Cell; WALK_PATH_LEN], len, next}`、`Skygaze{cell}`、`Relax{cell}`（`job.rs:382-405`）。

### 1.8 `work_giver_for`：用 Def 的 `giverClass` 字符串做“运行时类分发”

`think.rs:832-1020` 是一个 ~190 行的 `match def.giver_class.as_deref()?`，把真实游戏 XML 的 `WorkGiverDef.giverClass` 映射到本仓库的 `WorkGiver` 实现。已接线的 24 个类（`grep "impl.*WorkGiver for"` = 24 处实现，`work_giver_for` 分支略多，多个类共用同一结构体）：

| `giverClass`（XML） | 对应实现结构体 | 所在文件 | 关键依赖注入 |
|---|---|---|---|
| `ConstructDeliverResourcesToBlueprints` / `…ToFrames` | `construct::DeliverResources{frames, construction_work}` | `construct.rs:511-755` | `BuildView, Builder, enroute`；`frames` 由类名结尾决定，`construction_work` 由 `work_type=="Construction"` 决定（`think.rs:866-867`） |
| `GrowerHarvest` / `GrowerSow` / `PlantsCut` | `farm::GrowerHarvest` / `GrowerSow` / `PlantsCut` | `farm.rs:43-260` | `regions`, `job` ids, `temperature`, `room_temperatures` |
| `HunterHunt` | `HunterHunt{job: Option<Job>}` | `think.rs:805-817` | 目标由 `sim.rs:3484` `hunt_work_target` 预先选好（最近可达的可猎动物 + 射击位） |
| `FixBrokenDownBuilding` | `repair::FixGiver` | `repair.rs` | `component: ComponentIndustrial` |
| `DoBill` | `cook::DoBillGiver` | `cook.rs:57-330` | `BillEnv`（tables, stacks, filters, skill, rot_stage…） |
| `Researcher` | `research::ResearchGiver` | `research.rs` | `benches: &[ResearchBench]`（无项目时为空） |
| `Flick` / `Deconstruct` / `Refuel` | `flick::FlickGiver` / `deconstruct::DeconstructGiver` / `refuel::RefuelGiver` | 同名文件 | `job` 定义 |
| `Miner` | `mine::MineGiver` | `mine.rs:19-133` | `BuildView`, `job`, `haul_job`（挖出的碎块 HaulToCell 搬走） |
| `ConstructRemoveFloor` / `SmoothFloor` | `floorwork::AffectFloorGiver{smooth}` | `floorwork.rs` | `regions`, `smooth` 由类名后缀决定 |
| `SmoothWall` | `floorwork::SmoothWallGiver` | `floorwork.rs` | |
| `FeedPatient` / `RescueDowned` | `rescue::FeedGiver` / `RescueGiver` | `rescue.rs:27-140` | 候选列表由 `sim.rs:3500-3502` 预计算 |
| `TendOther_Humanlike` / `TendOtherUrgent` | `tend::TendGiver{urgent_only}` | `tend.rs:30-80` | 候选列表 + `urgent_only` 由类名后缀决定 |
| `PatientGoToBedEmergencyTreatment` / `…Treatment` / `…Recuperate` | `tend::PatientGiver{kind: EmergencyTreatment\|Treatment\|Recuperate}` | `tend.rs:103-180` | `PatientFacts` |
| `BuildRoof` | `roof::BuildRoofGiver` | `roof.rs:244-321` | `regions`, `job`, `cut_job`（被树挡住的先砍树） |
| `ConstructFinishFrames` | `construct::FinishFrames` | `construct.rs:757-800` | `BuildView, Builder` |
| `HaulGeneral` | `haul::HaulGeneral{carrying_capacity}` | `haul.rs:290-368` | `regions` |
| `CleanFilth` | `clean::CleanFilth` | `clean.rs` | `regions`, `clean_job` |
| 未知类 | `None` → `try_issue_job` 用 `NoWork` 占位（`work.rs:345-346, 549`） | — | 保持 giver 列表长度/顺序与原游戏一致（注释 `work.rs:546-548`） |

**可迁移经验**：这是“**数据里的类名 → 代码里的实现**”映射，而非反射/插件注册表。优点是零宏、零动态库、编译期检查；代价是每新增一种内容必须在 `work_giver_for` 加一个 `match` 分支，且 Def 里新增未实现类会静默降级为 `NoWork`（不会崩溃）。替代方案是用 `inventory`/`linkme` 之类的分布式注册表或 `build.rs` 代码生成；在 RimWorld 这种 Def 数量上百、giver 类几十的产品里，集中 `match` 反而便于审阅“哪些已实现”。`[归纳]` 自研系统若走“数据驱动 AI”，可以保留“中心 `match` + `NoWork` 降级 + `support_stats()` 启动覆盖率报告”这三件套。

### 1.9 Think Trees 与 Job 的关联：一次完整的“感知→决策→Job 落地”链路

```text
Sim::tick() [sim.rs:729]
 └─ for i in 0..pawns.len():
      tick_job(...) → event → match 分发         [sim.rs:770-841]
      interval_part(i)                           [sim.rs:1356-1367]
        └─ tick_delta >= rate 或 is_tick_interval(hash_offset(id), rate) →
             tick_interval(i, delta)             [sim.rs:1370-1460]
               ├─ skills.interval(200 hash)
               ├─ driver interval work(clean/haul/goto_build/build/sow/roof/mine/deconstruct/floor/smooth/harvest/research/joy/do_bill/attack_static/melee)
               ├─ Wait 到期(自己的 hash 间隔) → end_job(i, true)
               ├─ health_interval / mind_state_interval
               ├─ job.is_none() && carried_by.is_none() → find_and_start_job(i)   [sim.rs:1415-1417, 1516-1546]
               │     ├─ downed → downed_job(i) → start_job
               │     ├─ thought = think_for(i, hour)        [sim.rs:3475-3723]
               │     │     ├─ 预取 facts: hunt/animal_food/leave/temperature/rescue/feed/tend/research/bills/owned_room/...
               │     │     ├─ 无 think_tree → think_idle (built-in 兜底)
               │     │     ├─ lists = giver_lists(defs, work_settings, manual, humanlike)
               │     │     ├─ think(tree, &mut ThinkContext) → Option<ThinkResult>
               │     │     │     └─ 叶子 JobGiver_Work → try_work → try_issue_job → WorkGiver::job_on_* → Job
               │     │     └─ 写回 mind.think_data
               │     ├─ reserve_food(i, &mut thought)   # Ingest 的份数封顶 ReserveFood
               │     ├─ 成功: 写 think_trail / target_queue / target_queue_b+count_queue → start_job(i, job, false)
               │     └─ 失败: cleanup_job(i); job = None
               └─ needs(150 hash): mood_need → needs.interval → joy_need → malnutrition → involuntary sleep
```

`start_job(i, job, force_sleep)`（`sim.rs:1576-2000+`）是 Job 真正“落地”的地方，按 `JobKind` 做三件事：**(1) `cleanup_job(i)` 释放旧 job 的普通预留、目标预留与在途资源（`sim.rs:1562-1570`：`reservations.release_claimed_by`、`destinations.release_claimed_by`、`enroute.release_all_claimed_by`）；(2) 给新 job 分配 `job_id = next_job_id++` 并按 `JobKind` 做 `TryMakePreToilReservations`（`sim.rs:1585-1870` 的大 `match`，详见 §2.4）；(3) 计算首段路径**仅对** `Goto / HaulToContainer / FinishFrame / Haul / LayDown / Ingest{GotoFood}` 六类 job 取 `find_path`（`sim.rs:1886-1915`），路径失败或预留失败则回滚（`job=None; return false`，`sim.rs:1920-1926`），否则设 `move_ready_tick = t + PATH_START_LATENCY_TICKS`（=2）、`job.start_tick = t`、`asleep = force_sleep`、写 `destination`；若“已站在目标处”则当场跑首个瞬时 toil（`haul_pick_up` / `container_pick_up` / `start_building` / `claim_bed` / `clean_extract`，`sim.rs:1951-1968`）；最后对少数 job 做无路径也能开始的初始化（`begin_sow` / `begin_roof` / `begin_affect_floor` / `begin_smooth_wall`，失败同样回滚，`sim.rs:1969-1990`）。**

**注意**：`start_job` 返回 `false` 时调用方并不重试，而是等下一次 `interval_part`（`sim.rs:1573-1575` 注释：“Returns false (no job) if a reservation or the path fails; the pawn thinks again on its next interval tick”）。这是“per-pawn interval 思考”天然提供的退避，无需显式冷却。

**`Job` 的四要素与 JobKind 形态**（`job.rs:521-532`）：

```rust
pub struct Job {
    pub def: Option<DefId<JobDef>>,      // 仅当 Def 数据缺该 defName 才 None
    pub kind: JobKind,                   // 34 个变体, 每变体自带目标与阶段枚举
    pub forced: bool,                    // 玩家强制（不受 211-tick 覆盖检查影响）
    pub urgency: LocomotionUrgency,      // Amble / Walk / Jog(默认) / Sprint
    pub start_tick: u64,                 // 启动 tick（Wait 到期与 Haul Delay 用）
}
```

`JobDefs`（`job.rs:536-618`）在 `Sim::with_seed` 里 `JobDefs::resolve(defs)` 一次性把 36 个原游戏 JobDef 的 `defName` 解析成 `Option<DefId<JobDef>>` 表（`goto, goto_wander, wait_wander, lay_down, wait_maintain_posture, ingest, clean, haul_to_cell, wait, haul_to_container, finish_frame, sow, harvest, cut_plant, build_roof, refuel, mine, deconstruct, cut_plant_designated, harvest_designated, remove_floor, smooth_floor, smooth_wall, rescue, feed_patient, tend_patient, wait_downed, flick, fix_broken_down, research, do_bill, wait_combat, attack_static, equip, place_no_cost_frame, hunt, flee`）。`Job.def` 只用于 UI `reportString` 与 `IsContinuation` 比较；执行逻辑完全由 `kind` 决定——这是“**Def 定身份、Rust 枚举定行为**”的折中：不依赖 Def 的 `jobClass` 字符串，但缺 Def 时仍可降级运行（`def: None`）。

**`JobKind` 全量速查（按驱动分类）**：

| 分类 | `JobKind` 变体（字段要点） | 阶段枚举 / 关键常量 | 驱动函数 |
|---|---|---|---|
| 通用移动/等待 | `Goto{target}`、`Wait{expiry_interval}`、`ExitMap{dest}`、`Flee{dest, threat}`、`WaitCombat` | — | `sim.rs:3966-4098`；`wildlife::tick_exit_map` |
| 睡眠 | `LayDown{spot, bed: Option<ItemId>}` | — | `sim.rs:4070-4090`（到达后 `can_fall_asleep`/`should_wake_up`） |
| 进食 | `Ingest{food, count, reserved, stage}`、`IngestInPlace{food, count, stage}` | `IngestStage::{GotoFood{dest}, CarryToChewSpot{spot}, Chew{ticks_left}}` | `sim.rs:4051-4069`；`sim.rs:2318` `ingest_pick_up` / `:2447` `ingest_start_chewing` / `:2473` `ingest_finalize`；`wildlife::tick_ingest_in_place`(`sim/wildlife.rs:928`) |
| 搬运 | `Haul{source, dest, count, stage, start_tick, aside}`、`HaulToContainer{source, container, primary, count, stage}` | `HaulStage::{GotoSource, CarryToCell, Delay}`、`ContainerStage::{GotoSource, CarryToContainer}` | `sim.rs:4003-4050`；`sim/construction.rs:1252-` |
| 建造/拆除 | `FinishFrame{frame, stage}`、`PlaceNoCostFrame{blueprint, moving_off}`、`Deconstruct{building, stage}`、`BuildRoof{cell, stage}`、`AffectFloor{cell, smooth, stage}`、`SmoothWall{cell, stage}` | `BuildStage::{Goto, Build{ticks_left}}`、`DeconstructStage::{Goto, Work{work_left}}`、`RoofStage::{Goto, Work{work_left}}` | `sim/construction.rs`（`build_interval` `:544-604`）、`sim/roofing.rs`、`sim/flooring.rs`、`sim/deconstructing.rs` |
| 采集 | `Mine{cell, stage}`、`Harvest{target: Option<ItemId>, stage, cut}`、`Sow{cell, plant, stage}` | `MineStage::{Goto, Mining{ticks_to_hit}}`、`PlantWorkStage::{Extract, Goto, Cutting{work_done}}`、`SowStage::{Goto, Sowing{plant, work_done}}` | `sim/mining.rs`、`sim/farming.rs:649-694`；常量 `MINING_JOB_TICKS=20_000`（`mine.rs:16`）、`HARVEST_QUEUE_CELLS=40`/`HARVEST_QUEUE_WORK=2400.0`（`farm.rs:17-19`） |
| 制作 | `DoBill{giver, bill, ingredient: Option<ItemId>, count, stage}` | `DoBillStage::{Start, GotoIngredient, CarryToTable, GotoTable, Work{work_left, spent}}` | `sim/cooking.rs:894` `tick_do_bill` |
| 研究/娱乐/清洁 | `Research{bench, cell, stage}`、`Joy{activity, stage}`、`Clean{target: Option<ItemId>, stage}` | `ResearchStage::{Goto, Work{ticks_left}, Wait{ticks_left}}`、`JoyStage::{Goto, Active{ticks_left}}`、`CleanStage::{Extract, Goto, Cleaning{work_done}}` | `sim/researching.rs:700`、`sim/joy.rs:501`、`sim.rs:2153` `clean_interval` |
| 医疗/救援 | `Rescue{patient, bed, carrying}`、`FeedPatient{food, patient, count, stage}`、`TendPatient{patient, stage}` | `FeedStage::{GotoFood, CarryToPatient, Feeding{ticks_left}}`、`TendStage::{Goto, Wait{ticks_left}}` | `sim/rescuing.rs:520/554`、`sim/tending.rs:276` |
| 设备 | `Flick{target, stage}`、`Refuel{building, fuel, count, stage}`、`FixBrokenDown{building, component, stage}`、`Equip{item}` | `FlickStage::{Goto, Wait{ticks_left}}`、`RefuelStage::{GotoFuel, GotoBuilding, Wait{ticks_left}}`、`FixStage::{GotoComponent, GotoBuilding, Work{ticks_left}}` | `sim/power.rs:1165/1210`、`sim/refueling.rs`、`sim.rs:3931-3941` |
| 战斗/狩猎 | `Hunt{victim, stage, start_tick}`、`AttackMelee{target}`、`AttackStatic{target, started_downed, attacks}`、`PredatorHunt{prey, corpse, stage, first_hit, start_tick}` | `HuntStage::{Start, GotoCast{cell}, Cast, GotoVictim, ExecuteWait{ticks_left}}`、`PredatorStage::{Follow, GotoCorpse, Chew{ticks_left}}` | `sim/hunting.rs`（`HUNT_TIMEOUT_TICKS=5000`, `EXECUTION_TICKS=180`）、`sim/combat.rs`、`sim/predation.rs` |
| 通用兜底 | `Wait` 兼任 `Wait_Wander`/`Wait_MaintainPosture`/`Wait_SafeTemperature`/`Wait_Downed`（靠 `def` 区分语义） | — | `sim.rs:1400-1407` |

**设计洞察**：`[归纳]` (1) 所有 job 进度都放在 `JobKind` 携带的阶段枚举里，而**不是**驱动器对象或堆上的 Toil 列表——`Job` 是 `Clone + PartialEq + Serialize` 的纯数据，可以直接进存档、可以直接 `debug_start_job` 注入、可以按 `JobKind` 模式匹配做“目标丢失检测”。(2) 每个 driver 用 `(stage, 当前目标是否仍有效)` 自己判定 `Failed / TargetLost / PatherError`，不需要统一的“作业总线”。(3) 每 tick 的执行入口 `tick_job`（`sim.rs:3860-4114`）是“**顺序询问**”式的：依次调用每个子系统的 `tick_xxx(pawn, map, grid, t) -> Option<JobEvent>`，返回 `Some` 即短路返回（`sim.rs:3864-3890` 连续 9 个子系统 + `3911-3961` 另外 10 个）。`[推断]` 这种写法让 35 个 `sim/*.rs` 模块之间零耦合（都只依赖 `Pawn/Map/PathGrid/Defs` 只读引用和一个 `&mut Pawn`），代价是每个 pawn 每 tick 要顺序做约 20 次 `Option` 检查&&`match pawn.job.kind`（对上百分之一万 pawn 规模是可接受的；千级 pawn 时是 `[推断]` 常数级浪费，可改为按 `JobKind` 分桶调度）。

**契约不变量**（从源码可读出，迁移时值得保留）：

- **一 pawn 一 job**：`Pawn.job: Option<Job>`；新 job 启动前必 `cleanup_job`（`sim.rs:1577`）；`end_job`（`sim.rs:1488-1513`）在成功结束时若“不是 posture Wait、不是玩家 Goto 且未在移动”，先起一个 `Wait{expiry_interval: 1}`（`wait_maintain_posture`）把姿态撑到下一次 interval tick，否则立即 `find_and_start_job`；这套“成功→撑姿态→到点再想”的机制保证成功任务结束的 tick 不会立刻又选同一任务（若还想干，下一 interval 再看）。
- **失败不立即重试**：`end_job(i, false)` 走 `find_and_start_job`（会重新思考），但若思考再次产出会失败的 job（如目标已抢光），`start_job` 失败则 `job=None` 等下一 interval tick。
- **失败后错峰等待的特殊路径**：路径目标消失（`JobEvent::PatherError`）→ `end_job_pather_error`（`sim.rs:3170-3188`）丢弃搬运物、清理、给 `Wait{expiry_interval: 250}`（`PATHER_ERROR_WAIT_TICKS=250`）。
- **Wait 到期靠 hash**：`tick_interval` 中仅当 `t != job.start_tick && job.start_tick + expiry <= t && is_hash_interval_tick_delta(t, id, expiry.max(1), delta)` 才 `end_job(i, true)`（`sim.rs:1400-1407`）——即到期也要等自己的错峰相位，不会所有 pawn 同一 tick 醒来。
- **`Pawn.job_id` 每次 `start_job` 自增**（`next_job_id: JobId = u64`，从 1 起，`sim.rs:281, 1580-1581`），所有预留行以 `(pawn, job_id)` 为键，`cleanup_job` 精确按此释放。

### 1.10 状态持久化：ThinkTree 相关字段的存档覆盖

| 状态 | 所在字段 | 是否存档 | 读档后的重建/重置 | 锚点 |
|---|---|---|---|---|
| 节点的 last-try tick（`ChancePerHour` 冷却） | `Pawn.mind.think_data: BTreeMap<i32,i64>`（键=`save_key`） | 是（`MindState` 随 `Pawn`） | 无 | `mood.rs:655-663`；`think.rs:361-365`；`sim.rs:3685, 3721` |
| 最近一次思考的 trail | `Pawn.think_trail: Vec<String>` | 是 | 无（用于覆盖判定） | `pawn.rs:90`；`sim.rs:1532, 2304` |
| 闲逛/等待交替位 | `Pawn.next_idle_is_wait: bool` | 是 | 无（新 pawn 初始 `true`，`sim.rs:544`） | `pawn.rs:80` |
| 当前 job 及阶段 | `Pawn.job: Option<Job>`（`JobKind` 内嵌阶段枚举） | 是 | 无 | `pawn.rs:78`；`job.rs:521-532` |
| job 的队列目标 | `target_queue / target_queue_b / count_queue / placed_things / job_id` | 是（后两者带 `serde(default)`） | 无 | `pawn.rs:107-118` |
| 预留 | `Sim.reservations: ReservationManager`、`Sim.destinations: DestinationManager`、`Sim.enroute: EnrouteManager` | 是 | 无 | `sim/save.rs:49-51, 54` |
| 未保存的缓存 | `situational`, `situational_dirty`, `instant_cache`, `observe_in`（`MoodState` 上 `#[serde(skip)]`）；`JoyState.last_gain_tick` | 否 | `forget_unsaved_state()` 把运行态也清成与读档一致（`sim/save.rs:133-152`） | `mood.rs:125-137`；`needs.rs:230-231`；`sim/save.rs:133-152` |

**`forget_unsaved_state()` 的巧思**（`sim/save.rs:133-152`）：不仅存档时不存易失缓存，**存盘时也立刻把内存中的运行态清成“刚读档”的样子**（`bill.next_search_tick = 0`、重建 `MoodState` 只保留 `level/memories/last_light_tick/last_outdoor_tick`、`joy.last_gain_tick = None`），保证“存盘后继续跑”的轨迹与“读档后继续跑”的轨迹逐 tick 一致（`save.rs:128-132` 注释）。这是“**存读一致**”测试能做的关键；迁移到自研系统时非常值得照搬：任何 `#[serde(skip)]` 的派生/缓存状态，必须在 `save()`/`forget_unsaved_state()` 时同步清零。

**未持久化的 Think 相关行为**：`think_for` 里每次临时计算的 `ConstructionEnv`（床占用、救援/喂食/照护候选、研究台、账单过滤、捕猎目标、动物食物）不存；`Ingest` 的 `reserved` 份数在 `start_job` 时由 `reserve_food` 重新计算（`sim.rs:2242-2265`）——读档后 job 已带 `reserved` 字段所以不重算。`load` 后 job 不会立刻重想（`job` 已在 `Pawn` 里），只有那些重想时才产生的临时预留（如 `enroute`）靠 `SaveGame.enroute` 持久化保留。

---

## 2. Jobs 与工作优先级深挖

### 2.1 工作优先级表：`WorkSettings` 与初始化算法

`WorkSettings`（`work.rs:37-115`）就是一个 `priorities: Vec<i32>`，下标 = `defs.work_types` 的表下标（`WorkTypeDef` 在 Def 数据库中的顺序），值 `0=off, 1=最高 … 4=最低`（`MAX_PRIORITY=4`, `DEFAULT_PRIORITY=3`，`work.rs:23-28`）。核心方法：

1. **`initialize_with_skills(defs, disabled, skill)`**（`work.rs:57-87`）——复刻 `Pawn_WorkSettings.EnableAndInitialize`：
   - 全部 0；
   - `average(t) = relevant_skills 非空 ? 各技能等级均值 : 3.0`；
   - 候选 = 非 `always_start_active` 且未被禁用 的 work type，按 `average` **降序**稳定排序（`total_cmp`），取前 `INITIAL_ACTIVE_WORKS = 6` 个设为 `DEFAULT_PRIORITY(3)`；
   - 所有 `always_start_active` 类型也设为 3；
   - 其余保持 0（包括被禁用类型）。
   - `COMPATIBILITY TODO`：passions 与 incapable skills 未参与（`work.rs:55-56`）。`initialize`（无技能）是 `initialize_with_skills(..., &|_| 0)` 的简写，用于 `spawn_pawn`（`sim.rs:589`）；启动测试在 `boot.rs:386-392` 里把技能手工设为 6 后调 `sim.initialize_work(id)`（`sim/construction.rs:1078-1091`）重算。
2. **`effective(t, manual, humanlike)`**（`work.rs:96-103`）：非手动模式且 humanlike 且 `p>0` 时一律返回 `DEFAULT_PRIORITY(3)`（存储值保留）；人形以外（动物）或 manual=true 时返回原值。
3. **`set(t, priority, disabled)`**（`work.rs:108-114`）：给被禁用类型设非 0 拒绝（返回 false）；其余原样写入（不 clamp）。
4. **界面层调用**：`sim/work_settings.rs` 提供 `ever_works`、`work_priority`（读 effective）、`set_work_type_priority`、`work_type_disabled`（目前恒 false）、`average_relevant_skill`、`max_relevant_passion`、`incapable_of_work_type`（看该 type 下是否有任一 giver 的 `required_capacities` 全满足，`work_settings.rs:84-96`）、`set_use_work_priorities`（即 `Sim.use_work_priorities`，默认 false，`sim.rs:170, 284`，随存档保存 `sim/save.rs:53`）；`sim/construction.rs:1093-1110` `set_work_priority` 转调。UI 侧 `ui/work_tab.rs` 是 Work 页签，`F1` 打开。

**“非手动模式 = 全部 3”的机制**：`effective` 在 humanlike 且 `manual=false` 时把任何 `>0` 的类型压成 3，从而**优先级相等 → 只剩 `naturalPriority` 排序**。`[归纳]` 这复刻了原游戏“非手动优先级时所有启用的工作类型同一档，按自然优先级（`WorkTypeDef.naturalPriority`）排序”的设定；玩家在 Work 页签里点“Manual priorities”才切换 `use_work_priorities=true`。

### 2.2 有序 Giver 列表：`giver_lists` 的分数公式与 emergency 分流

`giver_lists(defs, settings, manual, humanlike) -> GiverLists { normal, emergency }`（`work.rs:117-173`）：

```text
prio(t) = settings.effective(t, manual, humanlike)
threshold = 999
types = []
for t in defs.work_types (数据库顺序):
    p = prio(t)
    if p > 0:
        if p < threshold and t.givers_by_priority 中存在 !giver.emergency:
            threshold = p
        types.push(t)
score(t) = naturalPriority + (MAX_PRIORITY(4) - prio(t)) * 100_000     # f32
sort types by score desc (stable, 相等保数据库序)
# 第一遍→ emergency 列表；第二遍→ normal 列表
for t in types:
    for g in t.givers_by_priority:
        if g.emergency and prio(t) <= threshold:   emergency.push(g)
for t in types:
    for g in t.givers_by_priority:
        if !g.emergency or prio(t) > threshold:    normal.push(g)
```

要点与代价：

- **分数公式把“同一优先级内按 naturalPriority，跨优先级按 100000 倍权重”编码进一个 f32**：`naturalPriority` 是 `WorkTypeDef` 的自然优先级（通常 0–100 左右），`(4-p)*100_000` 确保优先级差 1 就压过任何 naturalPriority；`[推断]` 源码未写明 100000 的来源，但注释说复制原游戏 `CacheWorkGiversInOrder`（`work.rs:124-128`）。
- **emergency 分流**：先算 `threshold` = “所有已启用且至少含一个非 emergency giver 的类型中，最紧急（最小数值）的那个优先级”（若无此类类型则 999）。然后 **emergency giver 只有在 `prio(t) <= threshold`（即该类型优先级至少与最紧急的非紧急工作一样高）时才进 `emergency` 列表**，否则降级进 `normal` 列表。效果：新殖民者默认只有 6 个启用的类型（全部 3 级），`threshold=3`，于是所有 3 级类型的 emergency giver 都进紧急列表；如果某个类型被设到 1 级，它的非紧急工作就压过其它 3 级类型的紧急工作。`JobGiver_Work` 有两个实例：普通（`emergency` 参数缺省/非 true）走 `lists.normal`，`<emergency>true</emergency>` 的走 `lists.emergency`（`think.rs:550-557`、`705-711`）。
- **列表内顺序** = `t.givers_by_priority`（Def 里每个 `WorkGiverDef` 在同 work type 下的优先级序），同一类型下按 giver 优先级。**列表外顺序** = 按 score 降序的 types。这个 `Vec<DefId<WorkGiverDef>>` 每次 `think_for` 都**重新计算**（`sim.rs:3583-3586`：`giver_lists(defs, w, self.use_work_priorities, humanlike)` 放在 `pawn.work.as_ref().map(...)`，仅当 pawn 每次思考时重建，不缓存）。`[推断]` 代价是每次思考 O(work_types × givers) 的排序，但 `work_types` 通常几十个、`givers` 更少，可接受。
- **`WorkGiver` 契约**（trait，`work.rs:257-342`）：

| 方法 | 默认 | 语义（对应原游戏 `WorkGiver_Scanner`） |
|---|---|---|
| `should_skip(&self, ctx)` | false | 快速否定（例：`HaulGeneral` 检查 `haulables().is_empty()`，`haul.rs:309-313`；`DoBillGiver` 检查有无待做账单，`cook.rs:120-126`；`BuildRoofGiver` 检查 `build_roof_cells().is_empty()`，`roof.rs:264-266`） |
| `non_scan_job(&self, ctx)` | None | 非扫描型 giver 直接给 job（`HunterHunt` 用它返回预选目标，`think.rs:814-816`） |
| `potential_things(&self, ctx)` | None → 用 `ctx.map.items()` 过滤 `thing_request` | 候选物品集合（例：`HaulGeneral` 返回 `haulables()`；`DoBillGiver` 返回固定工作台列表） |
| `thing_request(&self, ctx, item)` | false | 全图物品过滤谓词 |
| `region_request(&self)` | false | true：候选物按 `thing_regions` 登记到区域，用 region BFS 做可达搜索（`DeliverResources`/`FinishFrames` 设为 true，`construct.rs:690, 767`） |
| `prioritized(&self)` | false | true：候选按 `thing_priority`/`cell_priority` 而非距离选 |
| `allow_unreachable(&self)` | false | true：不做 `can_reach`（A*）检查（`GrowerHarvest`/`GrowerSow`/`BuildRoofGiver` 为 true） |
| `has_job_on_thing` / `job_on_thing` / `thing_priority` | false / None / 0.0 | 对单个物品判有活 & 产出 job（返回 `(Job, Vec<ItemId> queue)`） |
| `potential_cells` / `has_job_on_cell` / `job_on_cell` / `cell_priority` | empty / false / None / 0.0 | 格子型（种植/铺地板/挖矿） |
| `job_on_target(ctx, WorkTarget)` | 默认实现 | 浮菜单用：先看 candidate 是否属于本 giver，再看 `has_job_on_thing` 再 `job_on_thing`（或 cell 版）；`WorkTarget::Rock` 返回 None（`work.rs:310-341`） |

- **`pawn_can_use`**（`work.rs:352-364`）：`!def.non_colonists_can_do && !claimant.has_faction` → 拒绝；`def.required_capacities` 任一在 `ctx.incapable` 中 → 拒绝；`giver.should_skip(ctx)` → 拒绝。`incapable` 由 `sim.rs:3512` `incapable_capacities(i)` 从 `health_view.capable_of(cap)` 算出（`health.rs:594-602`：`capacity(cap) > min_for_capable`）。
- **未实现 giver 的占位**：`NoWork`（`work.rs:345-346`）保证 `try_issue_job` 中 giver 列表长度/顺序不变（例如某 giver 在原游戏里 `should_skip` 会消耗随机数或影响 `priorityInType` 断点，若直接过滤掉列表，后续的 `priorityInType` 变化判定就会错位——注释 `work.rs:546-548`）。

### 2.3 `try_issue_job`：调度器核心（`work.rs:528-656`）

逐行语义（伪代码直接改写成可迁移形态）：

```text
fn try_issue_job(ctx, list: &[DefId<WorkGiverDef>], providers) -> Option<WorkJob>:
    last_priority = -999
    remembered: Option<(Target, giver_def, giver_box)> = None
    for g in list:
        def = defs.work_givers[g]
        # (a) 断点规则：上一轮记住了目标但当前 giver 的 priorityInType 变了 → 放弃
        if def.priority_in_type != last_priority and remembered.is_some():
            break
        giver = providers(g).unwrap_or(NoWork)
        if !pawn_can_use(def, giver, ctx): continue
        # (b) 非扫描型
        if let Some((job, queue)) = giver.non_scan_job(ctx): return WorkJob{job,queue,g}
        found: Option<Target> = None
        # (c) 扫描物品
        if def.scan_things:
            set = giver.potential_things(ctx) or (map.items() filtered by giver.thing_request)
            validator = |t| giver.has_job_on_thing(ctx, t)
            thing = if giver.prioritized():
                        prio = |t| giver.thing_priority(ctx, t)
                        if giver.allow_unreachable():
                            closest_thing_global(ctx, set, UNREACHABLE_RADIUS(99999), reachable=false, validator, Some(prio))
                        else:
                            closest_thing_global(ctx, set, REACHABLE_RADIUS(9999), reachable=true, validator, Some(prio))
                    else if giver.allow_unreachable():
                        closest_thing_global(ctx, set, UNREACHABLE_RADIUS, false, validator, None)
                    else if giver.region_request():
                        closest_thing_reachable(ctx, set, validator)
                    else:
                        closest_thing_global(ctx, set, REACHABLE_RADIUS, true, validator, None)
            if thing: found = Some(Target::Thing(thing))
        # (d) 扫描格子
        if def.scan_cells:
            prioritized = giver.prioritized()
            closest = CELL_INITIAL_DIST_SQ(99999); best = f32::MIN
            for c in giver.potential_cells(ctx):
                d = dist_sq(c, ctx.position)
                if prioritized:
                    if !giver.has_job_on_cell(ctx, c): continue
                    if !giver.allow_unreachable() and !ctx.can_reach(c): continue
                    p = giver.cell_priority(ctx, c)
                    better = p > best or (p == best and d < closest)
                    if better: best = p
                else:
                    if d >= closest or !giver.has_job_on_cell(ctx, c): continue
                    if !giver.allow_unreachable() and !ctx.can_reach(c): continue
                    better = true
                if better: found = Some(Target::Cell(c)); closest = d
        if let Some(target) = found:
            remembered = Some((target, g, giver))
        # (e) 对记住的目标真正产出 job（注意：即使本轮 found==None，也会对上一轮 remembered 再试一次）
        if let Some((target, rg, rgiver)) = &remembered:
            made = match target {
                Thing(t) => rgiver.job_on_thing(ctx, t),
                Cell(c)  => rgiver.job_on_cell(ctx, c),
            }
            if let Some((job, queue)) = made: return WorkJob{job, queue, giver: rg}
        last_priority = def.priority_in_type
    return None
```

关键细节：

- **两阶段 `has_job_on_thing` → `job_on_thing`**：扫描阶段只调用轻量的 `has_job_on_thing`（默认实现仍调 `job_on_thing`，但实现者可以重写更便宜的判定，`work.rs:285-290`），选定候选后再调 `job_on_thing` 真正造 Job 与队列。`HaulGeneral` 的注释（`haul.rs:319-322`）指出“`HasJobOnThing` 也调用 `JobOnThing`，所以成功选择会搜索两次 storage”——这是原游戏的行为。
- **`remembered` 的断点**：这是对原游戏 `TryIssueJobPackage` 中 “`lastGiver` 记住目标、`priorityInType` 变化时若还没拿到 job 就报错/停止”的复刻（`work.rs:530-533, 539-545, 653`）。`priorityInType` 是 `WorkGiverDef` 的同类型内优先级；当一个更紧急的 giver 选中了目标但 `job_on_thing` 返回 None（目标已失效）时，调度器会记住它并继续尝试；但当进入下一个 `priorityInType` 不同的 giver 时立刻停止（不会跳级到更次要的 giver 去接一个“本该由高优先级 giver 处理但失败”的目标）。这避免了“高优先级 giver 的失败目标被低优先级 giver 误领”。
- **`closest_thing_global`**（`work.rs:383-421`）：线性扫候选集；`max_distance` 平方剪枝；无 priority 时严格 `d < closest` 才替换（同距保留先出现的）；有 priority 时 `p < best_prio || (approximately(p,best_prio) && d >= closest)` 跳过（即**priority 优先，近似相等时比距离**，同距同 priority 保留先出现的）；`reachable` 时对每个候选调 `ctx.can_reach(position)`（**这是 A*！每次候选可达性检查都是一次 `find_path`**，`work.rs:211-233`：先试目标格本身，失败再试 8 邻格任一可达——`Touch` 模式语义）。
- **`closest_thing_reachable`**（`work.rs:486-526`，region BFS 快路径）：先把每个候选物映射到 `thing_regions(ctx, t)`（候选所占 footprint 的格子 + 8 邻格中能“触摸”到它的可通行 region，`work.rs:429-457`；`touches` 简化了对角规则：非对角必可，对角要求至少一侧可走，`work.rs:463-474`），建立 `HashMap<region, Vec<ItemId>>` 倒排；从 pawn 所在 region 做 `regions.traverse`（BFS，按 link 顺序），每个 region 里检查候选，保留最近者，**某个 region 一旦找到候选就停**（`chosen.is_some()` 作为 processor 返回 true 表示终止）；`traverse` 内部统计 `seen_regions`（Portal 不计），若 30 个普通 region 内仍没找到（`MAX_REGIONS_BEFORE_GLOBAL = 30`，`work.rs:425`），**回退到 `closest_thing_global(..., REACHABLE_RADIUS, true, ...)`** 做全图 A* 可达检查。注意 `traverse` 本身的 `max_regions` 参数传的是 `MAX_REGIONS_BEFORE_GLOBAL`，所以 BFS 本身也最多走 30 个 region。
- **近似点**：`closest_thing_reachable` 注释（`work.rs:482-485`）承认：region 内物品按 `set` 顺序（原游戏按 region lister 注册顺序）；假设 region 内互相可达；门按普通 region 处理。
- **格子扫描**同样有“未按 `prioritized` 时 `d >= closest` 先剪枝再验证”的顺序（`work.rs:605-635`），`can_reach` 对每个通过距离检查的格子调 A*。
- **随机性**：`WorkContext.rng: RefCell<&mut Rand>`（`work.rs:196`）让 `should_skip` / `potential_things` / `job_on_thing` 能消耗全局流（例如 `StoreView::best_better_store_cell` 在 accurate 模式下 `range_f32(0.005, 0.018)` 抽 `k = floor(cells * U)` 作为提前终止阈值，`haul.rs:188-193`）。这是“共享随机流顺序敏感”的源头：`try_issue_job` 的 giver 遍历顺序、每个 giver 的调用次数、`HaulGeneral.should_skip` 里的 `haulables()` 二次调用……都会消耗随机数。

### 2.4 预留与占位：`ReservationManager` / `DestinationManager` / `EnrouteManager`

这是“无中央调度器”的互斥方案（`reservation.rs` 全文 448 行 + `construct.rs:35-104` `EnrouteManager`）。

#### (1) `ReservationManager`（`reservation.rs:48-249`）

- 行结构：`Reservation { claimant: Claimant{pawn: PawnId, has_faction: bool}, job: JobId, target: Target, max_pawns: i32, stack_count: i32 }`；`Target ∈ {Item(ItemId), Cell(Cell), Ceiling(Cell), Floor(Cell), Pawn(PawnId)}`（`reservation.rs:27-38`）；`STACK_ALL = -1` 表示整堆（`reservation.rs:25`）。
- `can_reserve(claimant, target, target_stack, max_pawns, stack_count)`（`78-122`）：
  1. `wanted = stack_count == STACK_ALL ? target_stack : stack_count`；`wanted > target_stack` → false；
  2. `is_already_reserved(claimant, target, wanted)`：自己在同一 target 已有行且（`STACK_ALL` 或 `r.stack_count >= wanted`）→ true（幂等）；
  3. 遍历所有行：跳过 `target` 不同、自己、**已见过的 pawn**（同一 pawn 只计一次，用其第一行的 `stack_count`）、`!respects(claimant, r.claimant)` 的行；其中若 `r.max_pawns != max_pawns` 直接 false（**所有他人行的 `max_pawns` 必须与请求一致**）；累计 `pawns += 1`，`held += (STACK_ALL ? target_stack : r.stack_count)`；任一时刻 `pawns >= max_pawns || wanted + held > target_stack` → false；
  4. 全部通过 → true。
- `respects(new, old)`（`61-63`）：`new.pawn == old.pawn || (new.has_faction && old.has_faction)`——同派系互相尊重，无派系（野生动物）无视他人预留。
- `can_reserve_stack(claimant, target, target_stack, max_pawns)`（`135-164`）：与 `can_reserve` 不同，**不按 pawn 去重**（同一 pawn 的多行都累计 `rows += 1` 与 `held`），用于 `reserve_food` 算“还能拿多少份”（`sim.rs:2259` 调它）；`max_pawns` 不一致或 `rows>=max_pawns || held>=target_stack` 返回 0。
- `reserve(...)`（`170-203`）：已有同 `(target, pawn, job)` 且数量足够（`STACK_ALL` 或 `>=wanted`）的行 → true 幂等；否则 `can_reserve` 通过则 push 一行；否则 false。
- 释放族：`release(target, pawn, job)` 移除**第一行**匹配；`release_claimed_by(pawn, job)` 清某 pawn 某 job 全部行；`release_all_claimed_by(pawn)`；`release_all_for_target(target)`（目标销毁时）；`release_others_on(target, pawn)`（玩家强制时清掉他人的行）；`reservers_of(target, pawn)`（按先到先得返回其他占位 pawn 列表，用于浮菜单显示“被谁预留”）。
- **数值/共享语义**：`MAX_FOOD_RESERVERS = 10`（`sim.rs:111`）让最多 10 个 pawn 共享一份食物堆的预留（各自 `stack_count=count` 份）；`Haul` 的源物品用 `max_pawns=1, STACK_ALL` 整堆独占；`Sow/BuildRoof/AffectFloor/SmoothWall` 用 `Target::Cell/Ceiling/Floor` 做单格独占；`SmoothWall` 复用 `Cell`，与站位预留共享同一命名空间（[推断] 因此墙格能被站在其上的 pawn 的目的地预留冲突吗？不会：DestinationManager 是独立表，互不检查）；`LayDown(bed)` 用 `Target::Item(bed)` 且 `stack_count=0, max_pawns=slots`（床的 `sleeping_slots()`，`sim.rs:1592-1603`）——`stack_count=0` 的行允许存在，只占一个 pawn 名额（测试 `reservation.rs:368-370`）。
- **与 Job 的绑定**：每行带 `job: JobId`；`cleanup_job`（`sim.rs:1562-1570`）调 `release_claimed_by(pawn, job_id)`；`die()`（`sim.rs:1132-1158`）还额外 `release_all_for_target(Target::Pawn(id))` 清理别人对死者的预留。

#### (2) `DestinationManager`（`reservation.rs:251-348`）

- 行：`Destination { cell, pawn, job: Option<JobId>, obsolete: bool }`。**“行比 job 活得久”**：`release_claimed_by(pawn, job)` 把 `job=Some(job)` 的行置 `job=None`，若该行已 `obsolete` 则 `swap_remove`；`obsolete_all_claimed_by(pawn)` 把某 pawn 所有行标 obsolete（无 job 的直接删）；`reserve(claimant, job, cell)` 先 `obsolete_all_claimed_by(claimant.pawn)` 再 push 新行（**不检查可用性**；调用方先用 `can_reserve` 检查）。
- `can_reserve(cell, searcher, drafted_only)`（`276-284`）：`!searcher.has_faction || drafted_only` → true；否则只要**任何其他人的行**（含 obsolete）在 `cell` 上就 false。
- **为何“行比 job 活得久”**：pawn 的 job 可能结束（如被抢占），但它仍站在那个格子上，不应让别人把该格当成“新目的地”挤进来；直到该 pawn 下次 `reserve` 新目的地才把旧行 obsolete 掉。`on_start_path`（`sim.rs:2207-2216`）在 job 开始寻路时判断“最旧行与目标不同且（是 thing 目的地 或 旧行属于别的 job）”→ 立刻 `obsolete_all_claimed_by`，避免旧站位行阻塞新移动。
- 调用点：`start_job` 对 `Goto`/`ExitMap` 调 `destinations.reserve`（`sim.rs:1587, 1633`）；`ingest_start_chewing`/`haul` 到达 chew/站位时调 `destinations.reserve(claimant, job_id, spot)`（`sim.rs:2428` 附近）；`wander`/`GetFood`/`GetRest` 选目的地时用 `destinations.can_reserve` 作为谓词（`think.rs:422, 1094`）。
- `most_recent_for(pawn)` 倒序找最新行；`rows()` 暴露给 UI/测试。

#### (3) `EnrouteManager`（`construct.rs:35-104`）

- `Enroute { container: ItemId, pawn: PawnId, def: DefId<ThingDef>, count: u32 }`：记录“哪些材料正在路上送往某个蓝图/框架/容器”，用于 `space_remaining_with_enroute`（`construct.rs:135-145`）避免多个 pawn 超量送货；`add/get/release_for/release_all_claimed_by/transfer/remove_container`。生命周期挂在 `cleanup_job`（`sim.rs:1568` `release_all_claimed_by(p.id)`）与 `cancel_constructible`（`remove_container`，`sim/construction.rs:1064-1076`）。它随存档保存（`sim/save.rs:54`）——虽然可在读档后从 job 重建，作者选择存下来保证一致性。

### 2.5 抢占、中断与优先级覆盖

rim-rs 的“抢占”有三种来源，机制各不相同：

| 来源 | 触发 | 机制 | 锚点 |
|---|---|---|---|
| **玩家直接命令** | `Command::MoveTo`（右键“Go here”） | `Sim::apply` 直接 `drop_carried` + `start_job(Goto{forced:true})`，**不经过 think**；`order_destination` 先算“未被占用且可走的最近格”避免叠人（替代原游戏 `RCellFinder.BestOrderedGotoDestNear` 的近似，`sim.rs:614-651`） | `sim.rs:654-706` |
| **玩家强制工作** | 右键 “Prioritize …”（浮菜单 `MenuAction::WorkOrder` → `Sim::take_work_order`） | `work_order_options` 用 `sim.rng.clone()` 保存/恢复随机流做一次“查询式 `think_for`”（`work_query` 缓存目标 → `prioritized_work`），得到候选 giver 与 job；`take_work_order`（`sim/orders.rs:174-200`）取 `reservers_of` → `release_others_on` → 中断当前 → `start_job(forced:true)` → 对被抢者的 job 调 `end_job(other, false)`（让其重新思考） | `sim/orders.rs:94-200`；`sim.rs:3476-3483, 3687-3696`；`think.rs:743-800` |
| **玩家战斗/装备命令** | `order_melee_attack` / `order_ranged_attack` / `order_equip` | 直接 `start_job` 或设置 stance，不经过 think | `sim/combat.rs:22-42`；`sim/ranged.rs:191, 357` |
| **自发覆盖（躺醒时重想）** | 正 `LayDown`、未睡着、未移动、非 forced，且 `is_hash_interval_tick(t, id, 211)`（`JOB_OVERRIDE_CHECK_TICKS=211`） | `check_for_job_override`：再跑 `think_for`；若“同 def 且 LayDown 同床/同格 且 trail 相同”视为 continuing 不换；否则写队列并 `start_job` 打断 | `sim.rs:846-856, 2271-2312` |
| **健康/需求强制中断** | 变 downed / 死亡 / 精神崩溃 / 饥饿耗尽 involuntary sleep | downed：`drop_carried + cleanup_job + drop_equipment + job=None + path/step/destination/asleep 清空`（`check_health_state`，`sim.rs:1164-1212`）；die：清理 + 释放预留 + `spawn_corpse_hunted`（`sim.rs:1132-1158`）；mental state：`try_start_mental_state` 调 `stop_all` 结束当前 job、释放预留、丢下携带（`sim/mood.rs:475-553`）；exhausted：`start_involuntary_sleep`（`sim.rs:2220-2236`，`force_sleep=true` 跳过地面预留） | 各锚点 |
| **job 自失败** | 路径阻断 / 目标消失 / 前置条件破坏 | driver 返回 `Failed` / `PatherError` / `*TargetLost` → `end_job(false)` / `end_job_pather_error` | `sim.rs:3860-4114`；`sim.rs:3170-3188` |

**浮菜单 “Prioritize” 的 `WorkOrderBlock` 六种拒绝原因**（`sim/orders.rs:26-40, 123-165`）：`MissingCapacity(String)` → `AlreadyDoing` → `NotAssigned`（work type 优先级为 0）→ `Research`（游戏规则不允许对研究台下 Prioritize）→ `Forbidden`（物品 forbidden）→ `NoPath`（`can_reach_work_target` 不通过），若均无阻塞但有他人预留，则填 `reserved_by: Some(pawn)` 并在 UI 提示“从他人手中夺取”。`work_order_options` 返回的 `WorkOrderOption` 还带 `gerund_key`（`PlantsCut` 时为 `CutGerund`/`HarvestGerund`，`sim/orders.rs:147-153`）。

**`work_query` 的巧妙用法**：为了复用完整的 WorkGiver 逻辑给浮菜单列出“能对这个目标下什么活”，作者没有写第二套查询代码，而是给 `Sim` 加一个 `work_query: Option<WorkTarget>` 字段，在下一次 `think_for` 时若 `query.is_some()` 就**只跑 `prioritized_work`、不跑树**（`sim.rs:3687-3696`），并把结果放在 `work_query_out`。同时 `think_for` 开头用 `forced_reservations = reservations.clone() + release_others_on(reservation_target(t), pawn)` 覆盖（`sim.rs:3479-3483`）让“已被他人预留”的目标也能被查询出 job——这样浮菜单才能展示“从 X 手中夺走”的选项。`work_order_options` 还显式 `let saved_rng = self.rng.clone(); ...; self.rng = saved_rng;`（`sim/orders.rs:102-107`）保证查询不扰动随机流（近似点：注释承认原游戏的菜单查询可能消耗随机数）。`[归纳]` 这是“**用查询标志位复用主决策管线**”的经典技巧，避免了 ThinkTree 逻辑与 UI 菜单逻辑两份实现漂移；代价是 `Sim::think_for` 里多一个分支与 `work_query_out` 临时字段，且需要小心随机流/预留的副作用快照。

**没有中央优先队列**：`[归纳]` 整个调度是“每个空闲 pawn 在各自 interval 上独立思考 + 声明式预留冲突检测”，因此**没有全局工作优先级**（两个 pawn 的优先级只决定各自选什么；同一目标被先到者预留后，后来者直接跳过）。好处是天然并行友好（若未来把 pawn 分片）、无队列饥饿；代价是(a) 高优先级工作无法“抢走”已被低优先级工作占住的目标（除非玩家手动 Prioritize），(b) 同一时刻 N 个闲置 pawn 会各自做 O(全图扫描) 的工作搜索（性能上需注意，见 §3.6/§6）。

### 2.6 具体 Job 的设计模式逐类拆解

`[归纳]` 35 个 `sim/*.rs` 驱动器遵循 4 种可复用的设计模式，下面按具体 job 说明它们各自落在哪种模式里，并给出“数据结构 + 阶段机 + 失败条件”三件套。

#### 模式 A：`Goto → Work → Arrived`（到达后按 interval tick 累积工作量）

代表：`FinishFrame`（建造）、`Mine`、`Deconstruct`、`BuildRoof`、`AffectFloor`、`SmoothWall`、`Research`、`Joy`、`Clean`、`TendPatient`、`FixBrokenDown`、`Refuel`、`Sow`、`Harvest`。

- **`FinishFrame`**（`sim/construction.rs:544-604` `build_interval`）：到达后 `start_building` 把 stage 置 `Build{ticks_left}`；每 `interval` 的 `delta`（= `update_rate`，1–15）中：`work = ConstructionSpeed * WORK_PER_SPEED_TICK(1.7) * delta`，乘材料 `ConstructionSpeedFactor`；`work_to_build` 取 `WorkToBuild` stat（地板取 `terrain_stat`）；**成功概率门**：`if rng.value() < 1.0 - ConstructSuccessChance.powf(work / work_to_build) { fail_construction(); end_job(true) }`（一次 `value()` 抽签每 interval——原游戏的 ConstructSuccessChance 失败模型）；`work_done += work`，`>= work_to_build` 时 `complete_construction`（移除 frame、释放预留、`spawn_building` 或 `lay_floor`，并 `notify_colony_building` 触发自动屋顶/区域更新）。**注意任务本身不因 `BUILD_TOIL_TICKS=5000` 到期而结束？** 实际 `BUILD_TOIL_TICKS` 是注释写的 toil 时长（`sim/construction.rs:20-21`）但 `build_interval` 并不检查它——`[推断]` 原游戏 `JobDriver_ConstructFinishFrame` 的 `Toil` 在 5000 tick 后结束 job 让 pawn 重新想（再续），rim-rs 选了“持续做完为止”的简化；技能 XP `learn(i, "Construction", 0.25 * delta)`（仅当 frame 有材料时，`sim/construction.rs:568-570`）。
- **`Mine`**（`mine.rs` + `sim/mining.rs`）：阶段 `MineStage::{Goto, Mining{ticks_to_hit}}`，`MINING_JOB_TICKS = 20_000` 是 job 的 expiry（`mine.rs:15-16`）；`ticks_to_hit` 用 `-1000` 表示第一次未开始（`job.rs:307-309` 注释）。**设计模式为“工作到固定 tick 数即让 job 过期，由下一次思考续接”**——即 `JobDef` 的 `joyDuration`/`jobEndInterval` 由数据给（如 research 的 `RESEARCH_TOIL_TICKS=4000`，`research.rs:14`）。
- **`Research`**（`sim/researching.rs:700`）：`ResearchStage::{Goto, Work{ticks_left}, Wait{ticks_left}}`，`JobEndInterval` 4000 tick 到点后转 `Wait{ticks_left: 2}` 结束（`job.rs:352-363` 注释）；`RESEARCH_POINTS_PER_SPEED = 0.00825`、`RESEARCH_XP_PER_TICK = 0.1`（`research.rs:16-18`）。
- **`Clean`**（`sim.rs:2153` `clean_interval` + `CleanStage::{Extract, Goto, Cleaning{work_done}}`）：`Extract` 从 `Pawn.target_queue` 取第一个可清的污物；工作按 `cleaningWorkToReduceThickness` 扣减厚度并逐层移除（`job.rs:495`）。
- **`TendPatient`**（`sim/tending.rs`）：`TendStage::Wait{ticks_left}`，`600 / MedicalTendSpeed`，无药 `NO_MEDICINE_POTENCY = 0.3`、`NO_MEDICINE_QUALITY_MAX = 0.7`（`sim/tending.rs:14-17`）；紧迫判定 `URGENT_BLEED_OUT_TICKS = 45_000`（`tending.rs:19`）。

#### 模式 B：`Pickup → Carry → Deliver/Consume`（先预留源，再携带物 id，分堆语义）

代表：`Haul`、`HaulToContainer`、`Ingest`、`FeedPatient`、`Refuel`、`Rescue`。

- **`Haul`**（`sim.rs:4003-4050`；`haul_pick_up` `sim.rs:2874`；`haul_interval` `sim.rs:3078`）：`HaulStage::{GotoSource, CarryToCell, Delay}`。源物品被 `map.take_from_item(source, count)` 取走：**整堆取走保留原 `ItemId`；部分取走时 `allocate_item_id + copy_meta` 新建一个 id**（与 `ingest_pick_up` 同模式，`sim.rs:2335-2343`）。到目标格后进入 `Delay`，`haul_interval` 里要求“距 `start_tick` ≥ `MIN_HAUL_TICKS=30`（`PossiblyDelay`）且 `carried` 仍存在”才放下；`storage_valid()`（`sim.rs:3844-3858`）在 `GotoSource`/`CarryToCell` 阶段每 tick 复检目标格仍是合法存储（否则 `Failed`）；源被销毁时返回 `PatherError`（`sim.rs:4015-4017`）。**`HaulJob` 的 `count` 由 `haul_count` 计算**：目标格已有同 def 堆则要补到 `stack_limit`，否则 `UNLIMITED_COUNT=99999`；再扫 zone 内好格子累计 `stack_space_left` 直到达到 `wanted` 或 `carrying_capacity`（`haul.rs:252-278`）。搬运上限 `max_carry = round_ties_even(carrying_capacity / volume_per_unit).min(stack_limit)`（`haul.rs:282-287`）。**`MIN_HAUL_TICKS=30` 的“delay”**:`HaulStage::Delay` 只是占位等待，`haul_interval` 判到期后调用 `put_down`；`haul_pick_up` 后立刻 `refresh_path_grid()`（拿走后格子可走性/成本可能变）。
- **`HaulToContainer`**（`sim/construction.rs:1252-1338` 的 `tick_construct` 分支 + `:90-160` `reserve_container_haul`）：源物品 → 容器（蓝图/框架）做多料配送；**队列语义**：`Pawn.target_queue`（`targetQueueA`）与 `target_queue_b/count_queue`（`targetQueueB/countQueue`）一起存原料与数量（`sim.rs:1534-1538`）；`reserve_container_haul` 把“混在 target_queue 里的容器 id”拆分到 `target_queue_b`（注释 `sim/construction.rs:103-106`：“Queue B (destinations) arrived mixed into the target queue”），逐个容器按 `space_remaining_with_enroute` 预留；容器不占 `ReservationManager`（`FRAME_DELIVERY_RESERVERS = 5` 是同一 frame 可被几人同时配送的上限，`sim/construction.rs:24-25`）。
- **`Ingest`**：`IngestStage::{GotoFood{dest}, CarryToChewSpot{spot}, Chew{ticks_left}}`；`ingest_pick_up`（`sim.rs:2318`）取 `count` 份并决定“整堆身份保留 vs 拆分新 id”；`ingest_pick_up` 之后的赶路阶段预约站位 `Target::Cell(spot)` 并 `destinations.reserve(claimant, job_id, spot)`（`sim.rs:2424-2428`），`ingest_start_chewing`（`sim.rs:2447-2469`）只算 `chew_ticks` 并置 `IngestStage::Chew{ticks_left}`；`Chew` 每 tick 减 1，`chew_ticks = baseIngestTicks / EatingSpeed`（四舍五入 ties-to-even，`food.rs:293-300`）；`ingest_finalize`（`:2473`）按 `ingested_count`（**向上取整**，`food.rs:282-289`）计算实际吃掉的份数、加营养、生成进食心情（`sim/mood.rs:581` `ingestion_thoughts`、`table_thoughts` `:560`）。`job_report`（`sim.rs:355-455`）对 `Ingest` 使用食物的 `ingestReportString` / `ingestReportStringEat`（非工具使用者=动物用 eat 版）。
- **`Rescue`**（`sim/rescuing.rs:554` `tick_rescue`）：`Rescue{patient, bed, carrying}` 无 stage 枚举——状态靠 `carrying: bool` 与 job 阶段由事件推进：到达患者格→`rescue_pick_up`（把 `patient` 设为 `carried_pawn`、`carried_by = rescuer.id`、`carrying=true`）→ 到达床→`rescue_tuck`（`LayDown{spot, bed}` 给患者，`end_job(true)`）。

#### 模式 C：单次动作 + 特殊时序（到达即做/进入 stance）

- **`Flick`**（`sim/power.rs:1165`）：`FlickStage::{Goto, Wait{ticks_left}}`；`toggle_switch`（`sim/power.rs:1088`）。
- **`Equip` / `PlaceNoCostFrame`**（`sim.rs:3920-3941`）：到达后直接 `equip_arrived`/`place_frame_arrived`。
- **`BuildRoof` / `AffectFloor` / `SmoothWall`**（`roof.rs`、`flooring.rs`）：到达后 `begin_roof` 把目标格与周围格入队，按 `RoofStage::Work{work_left}` 累加（`RoofStage` 的注释 “roof work left (65 at the start)”，`job.rs:324-330`）。
- **`Hunt`**（`sim/hunting.rs`）：`HuntStage::{Start, GotoCast{cell}, Cast, GotoVictim, ExecuteWait{ticks_left}}`；`GotoCast` 到射击位 → `Cast` 等 `stance` 结束 → 猎物倒地 → `GotoVictim` → `ExecuteWait`（`EXECUTION_TICKS=180`，`sim/hunting.rs:23`）；总超时 `HUNT_TIMEOUT_TICKS=5000`（`:20`，`return self.tick > start_tick + HUNT_TIMEOUT_TICKS` 时失败）；每次射击经 `ranged.rs` 的 `HitReport`/`decide_shot`/`Projectile`；命中后动物可能被 `flee_dest_animal` 驱离、被激怒 `manhunter_on_damage_chance`。
- **`AttackMelee` / `PredatorHunt`**（`sim/combat.rs:59-140` `melee_interval`）：**不是每 tick 挥砍**——在 `interval` tick 上：`touching = step.is_none() && melee_touch(grid, at, tpos)`；未接触则 `find_path(Touch)` 截断到 `chebyshev(tpos) <= 1` 的第一格并设 `move_ready_tick = t+2`；接触且 `t >= stance_until` 时 `melee_swing_with`；`surprise = first_hit && !target.is_colonist`（掠食者对非殖民者首次偷袭必中且不可闪避，`sim/combat.rs:129, 188-207`）。近战动词选择在 `combat.rs:129-159` `final_weights`：按 DPS 分 Best(≥95% 最高权，均分 0.75)/Mid(≥25%，均分 0.25)/Worst(0) 三档加权—注意 `choose_verb`（`:122-126`）先抽一次 `rng.chance(0.04)`（地形工具，恒 false 但消耗抽签），再 `random_element_by_weight`；`sim/combat.rs:177-180` 又内联重复了一遍这枚 0.04 抽签（`let _terrain = self.rng.chance(0.04);`）再调 `random_element_by_weight`——两处 `choose_verb` 与 `melee_swing_with` 行为等价，`[推断]` 是为了对齐原游戏抽签数。**冷却**：`stance_until = tick + cooldown`（`cooldown = cooldown_seconds * 60`，`sim/combat.rs:168, 236`），`tick()` 中 `stance_tick` 递减（`sim.rs:763-764`）。
- **`AttackStatic`（远程）**（`sim/ranged.rs` + `ranged.rs:602-740`）：`Stance { kind: Warmup|Cooldown, ticks_left, target, target_started_downed }`（`ranged.rs:640-653`）驱动“举枪预热→发射→冷却”；`VerbState { bursting, burst_shots_left, ticks_to_next_burst_shot, target, last_shot_tick, can_hit_non_target_pawns }`（`ranged.rs:609-622`）；`Projectile { origin: Vec3, destination: Vec3, ticks_to_impact, lifetime, used: UsedTarget, intended, flags: HIT_INTENDED|HIT_NON_TARGET_PAWNS|HIT_NON_TARGET_WORLD, launcher, equipment_def, prevent_friendly_fire, position, tick_delta, spawned_tick }`（`ranged.rs:665-686`）；`Sim.projectiles: Vec<Projectile>` 在 `tick()` 末尾 `tick_projectiles()`；`ShotReport`/`hit_report`/`cover_at`/`line_of_sight`/`covers`/`find_shoot_line` 分别是命中率、掩体、视线、射击位搜索（`ranged.rs:139-445`）；`FRIENDLY_FIRE_FACTOR = 0.4`、`SHOOT_XP_HOSTILE=170.0 / SHOOT_XP_OTHER=20.0`（`sim/ranged.rs:18-22`）。

#### 模式 D：队列型工作（`Extract → Goto → Work` 循环处理 `target_queue`）

- **`Clean`**（`CleanStage::{Extract, Goto, Cleaning}`）、**`Harvest`**（`PlantWorkStage::{Extract, Goto, Cutting{work_done}}`，`cut: bool` 区分砍树 vs 收割，`job.rs:275-281`）、**`DoBill`**（`DoBillStage::{Start, GotoIngredient, CarryToTable, GotoTable, Work{work_left, spent}}`，队列在 `target_queue_b/count_queue`，`sim/cooking.rs:894`）。这些 job 在 `start_job` 里用 `ReserveAsManyAsPossible` 对队列里能预约的目标逐一 `reserve`（`sim.rs:1838-1869` 的 `Harvest`/`Clean`），提取到最后一个就从队列持续取下。

#### 生产账单（Bills）的设计模式（`cook.rs` + `bills.rs` + `sim/cooking.rs`）

- 数据：`BillStacks = BTreeMap<ItemId, Vec<Bill>>`（`cook.rs:35`），`Bill { id, recipe, suspended, search_radius(999), allowed_skill_range((0,20)), ingredient_filter: ThingFilter, next_search_tick(# [serde(skip)]), repeat_mode: RepeatMode{RepeatCount,Forever,TargetCount}, repeat_count(1), target_count(10), store_mode: StoreMode{BestStockpile,DropOnFloor}, pause_when_satisfied, unpause_when_you_have(5), paused }`（`bills.rs:34-58`）。
- `Bill::should_do_now(products)`（`bills.rs:90-111`）：非 TargetCount 模式清 `paused`；`suspended`→false；`Forever`→true；`RepeatCount`→`repeat_count > 0`；`TargetCount`→ 若 `pause_when_satisfied && n >= target_count` 置 paused=true，若 `n <= unpause_when_you_have || !pause_when_satisfied` 置 paused=false，返回 `!paused && n < target_count`。`iteration_completed()` 对 RepeatCount 减 1。
- `ResourceCounter`：`update_resource_counts`（`sim/cooking.rs:145-159`）在 `tick % 204 == 0`（`RESOURCE_COUNT_INTERVAL=204`，`:24`）统计“在存储区内且未腐坏”的堆栈数到 `Sim.stored_counts: BTreeMap<DefId<ThingDef>, i32>`；`product_counts`（`:163-173`）再加殖民者手里携带的。`Bill::should_do_now` 用 `product_counts` 闭包判断 TargetCount。
- 原料分配两种算法（`bills.rs:247-370`）：`allocate_mixing`（允许混用：候选按 `value_per_unit` 升序、同值按到工作台距离平方升序，人工复刻 .NET 排序 `netsort::sort`；每行原料从允许的候选依次取 `min(ceil(remaining / v), stack)`，直到 `remaining <= 0.0001`；已被前面行拿走的物品不扣减后面行的 `stack_count`——原游戏行为）；`allocate_no_mix`（不混用：候选按距离平方排序、按 def 汇总 `counts`，每行原料找一个 `total >= ceil(count/v)` 的 def，再从其物品按需 `floor` 取直到 `need < 0.001`；`ignore_ingredient_count_take_entire_stacks` 时整堆取）。`RecipeFilters { fixed, rows: Vec<(ThingFilter, Option<DefId<ThingDef>>)> }`（`bills.rs:131-152`）在 `bill_recipe_filters`（`sim/cooking.rs:120-136`）按需缓存到 `Sim.recipe_filters`。
- 工作台速度 `work_table_speed_factor`（`sim/cooking.rs:185-209`）：`WorkTableWorkSpeedFactor` base，室内非心理户外且房间角色不符 → ×`work_table_not_in_room_role_factor`，室温不在 `[9,35]` → ×0.7，心理户外 → ×0.8，下限 0.1。`subtract_work(work_left, rate, delta) = (work_left as f64 - rate as f64 * delta as f64) as f32`（`bills.rs:206-208`，注释保留原游戏批量餐记录的 −1.788e-7 残差）。`roll_food_poison(rng, room_chance, cook_chance)`（`bills.rs:213-226`）：先房检 `chance(room_chance)` → 成功 `(1.0, FilthyKitchen)` 且不再抽厨检；否则 `chance(cook_chance)` → `(1.0, IncompetentCook)`；否则 `(0.0, Unknown)`。
- `DoBillGiver`（`cook.rs:57-330, 118-330`）：`should_skip` 看是否有固定工作台有非空账单栈；`potential_things` 返回固定工作台列表；`job_on_thing` 对工作台查 bills、`should_do_now`、`pawn_allowed(skill)`、原料搜索（`find_ingredients` 在候选过滤后调 `allocate_mixing`/`allocate_no_mix`）、失败则记 `next_search_tick = tick + rng.range_inclusive(500, 600)`（`RECHECK_FAILED_BILL_TICKS=(500,600)`，`cook.rs:19`）；成功则产出 `DoBill{giver, bill, ingredient: Some(first), count, stage: Start}` + queue（其余原料）。`tick_do_bill`（`sim/cooking.rs:894`）按阶段推进“取第一味→送桌上→回桌→工作（`DoRecipeWork`，每 interval 扣 `workLeft`，带 `spent` 计 XP）”，每 tick 调 `table_used_this_tick`（烧燃料、每 30 tick hash 推 `heatPerTickWhileWorking * 30` 热量，`sim/cooking.rs:214-236`），完成时 `subtract_work`、扣除原料、生成产物（`store_mode` 决定放到最佳存储或地上）、`roll_food_poison`、`iteration_completed`。**注意 `sim.rs:360-372` `job_report` 对 DoBill 用 `recipes[bill.recipe].job_string` 作为 UI 文案。**

#### 存储/区域/寻路相关的 job 设计模式

- **存储**：`Storage { stockpiles: Vec<Option<Stockpile>>? }`——实际 `Sim.storage.storage.zone_at(c) -> Option<ZoneId>`、`in_priority_order() -> &[ZoneId]`（`storage.rs:268-396`）；`StoragePriority` 枚举 `Unstored < Low < Normal < Preferred < Important < Critical`（`storage.rs:21-65`），`raised()/lowered()` 饱和；`ThingFilter { allowed: Vec<bool>(每 ThingDef 一位), disallowed_special: Vec<String> }`（`storage.rs:82-90`），`preset(DefaultStockpile)= Food/Manufactured/ResourcesRaw/Items/Buildings/Weapons/Apparel/BodyParts`、`DumpingStockpile=Corpses+Chunks`、`CorpseStockpile=Corpses`（`storage.rs:92-115`）；`ZoneId = usize`，`stockpile.zone_at(cell)` 由 `grid: Grid<Option<ZoneId>>` 提供；`HaulGeneral::job_on_thing`（`haul.rs:323-367`）用 `StoreView::best_better_store_cell(thing, Some(claimant), current, accurate=true, rng)`：按 `in_priority_order()` 降序遍历 zone，跳过 `priority <= current` 或更低；每个接受的 zone 用一次 `rng.range_f32(SAMPLE_FRACTION.0, SAMPLE_FRACTION.1)` 抽 `k = floor(cells * U(0.005..0.018))`，在 zone.cells 列表顺序中找 `is_good_store_cell` 且不更远的格，`i >= k` 时成功即停（**原游戏的随机提前终止优化**，让 haul 不总是扫全表）。
- **区域/建造**：`Constructible`（`map.rs:115-131`）`{id: ItemId, stage: ConstructStage{Blueprint, Frame}, building: Buildable{Thing|Floor}, stuff, position, rotation, size, resources: Vec<(DefId<ThingDef>, u32)>, work_done: f32 }`——**蓝图/框架与物品共用 `ItemId` 命名空间**（`ItemId(u32)`、`map.next_item_id` 单调分配）；`place_blueprint_rotated`（`sim/construction.rs:986-1029`）：`accepts_stuff` 校验 + `Footprint` 全格在界内/可走/无建筑/无构造物；`WorkToBuild == 0` 的建筑（如 spots）直接 `debug_spawn_building_rotated` 成品；否则 `map.place_blueprint` 生成 `Constructible{stage: Blueprint}`。`DeliverResources`（`construct.rs:511-755`）区分 `frames=false`（蓝图→送 `HaulToContainer` 到蓝图）/`frames=true`（框架→送到 frame），`BuildView::blocked/handle_blocking/haul_place_free` 处理“被树/石挡住的先砍/先搬”。
- **挖矿**：`MineGiver`（`mine.rs:19-133`）：`potential_mineables` = `map.mine_designations` 顺序中“界内、有可走邻格、有 `mineable` 建筑”的格；`job_on_thing`/`job_on_cell` 找一个能触碰的 `standable` 邻格给 `Mine{cell, stage: Goto}`；无可站邻格但可走格上有阻挡物（碎块）时给 `haul_job` 先搬开（`mine.rs:64-67` 注释）。`mine_designations` 在 `save.rs:209-213` 读档时 `reverse()`（原游戏 DesignationManager 列表逆序加载，仅挖矿被验证）。
- **种植/收割**：`GrowerHarvest`（`farm.rs:43-140`）：`allow_unreachable=true`，`potential_cells` 扫 `map.plants()` 里可达且可收的；`harvest_interval`/`sow_interval`（`sim/farming.rs:159, 263`）；`HARVEST_QUEUE_CELLS=40`（最多把 40 株成熟植物放进 `target_queue` 一次性收割）、`HARVEST_QUEUE_WORK=2400.0`（`farm.rs:17-19`）；`GrowerSow` 仅当室外温度在生长季（`temperature_factor`）且房间/格适合时给 `Sow`。植物生长在 `tick_plants`（`sim/farming.rs:389`，每 2000 tick `LONG_TICK` 的 `tick_long`，`plant.rs:180`），`plant_growth` 受 `fertility_factor/light_factor/temperature_factor/growth_season_now/resting(day_percent)` 影响（`plant.rs:117-211`）。
- **清洁/污物**：`CleanFilth`（`clean.rs`），`filth_in_home: Vec<ItemId>` 在 `Map` 里按 `ListerFilthInHomeArea` 顺序维护；`Clean.job_on_thing` 只对 `is_filth()` 且 `home[position]` 的 item 给 job。
- **医疗/救援**：`TendGiver`/`PatientGiver`/`RescueGiver`/`FeedGiver` 都是“预计算候选列表（`sim.rs:3500-3502` `rescue_candidates/feed_candidates/tend_candidates`）→ 在 giver 里按直线距离选最近且可预留的候选”模式（`tend.rs:45-46` 注释“nearest patient (straight-line order, as ClosestThingReachable over the global list)”）。
- **狩猎**：giver 本身不扫描（`non_scan_job`），目标由 `sim.rs:3484` `hunt_work_target(i)` 预选（最近的已标记可猎动物 + 存在射击位），`HunterHunt` 只是把预选 `Job` 返回；这样 `GetHunt` 的筛选与 `WorkGiver` 管线分离。

### 2.7 800 行 `sim.rs` 的初始段笔记（房间重建、寻路网格刷新与“变更检测”）

- **`refresh_path_grid`**（`sim.rs:3202-3214`）：每次地形/建筑/物品变化（如 `spawn_item`、`lay_floor`、`haul_pick_up`、`place_blueprint`）会重新 `map.build_path_grid(&defs)` 并逐格比较 `walkable` 是否变化；只有变化才 `rebuild_regions()`。`[推断]` `build_path_grid` 是 O(area) 重建整张 `Grid<u32>`（250×250=62,500 格），在每次 `spawn_item` 都调用——对频繁掉物品的场景（挖矿、建筑完成、物品分堆）可能成为性能热点；源码注释（`sim.rs:3192-3194`）承认原游戏是“只重生脏区域（RegionDirtyer）”，这里是全量重建。
- **`rebuild_regions`**（`sim.rs:3216-3224`）：`std::mem::replace` 旧 `Regions`，`Regions::build(map, defs, &path_grid)`，`remap_room_temps(&old)` 把旧房间温度按新房间所含格子的平均继承（`sim/temperature.rs:186-211`），`queue_changed_rooms()`（`sim/roofing.rs:23-38`）对比 `room_signature`（`roof.rs:230-241` FNV 哈希房间所有格）找出形状变化的房间排入 `queued_roof_rooms`，下一 tick `resolve_queued_roofs` 做自动屋顶（`auto_roof_area`，`roof.rs:165-227`）。
- **`Map` 的 revision 字段**（`map.rs:361-364, 380, 400`）：`structure_revision`（蓝图/框/建筑增删）、`terrain_revision`（挖矿/铺地板）、`plant_revision`（植物与生长区变化）、`roof_revision`（屋顶与 build_roof 区域）；前端 `graphics.rs:507-516` 用 `Local<Option<u64>>` 记住上次 `terrain_revision` 决定是否重建地形 mesh，`designate.rs:203-209` 用 `StructureRevision`/`OverlayRevision` Resource 只在 revision 变化时同步结构/区域 overlay；`Sim.light_key: Option<u64>`（`sim.rs:222`）以 `structure_revision` 为 key 缓存灯光网格（`sim/lighting.rs:88-114`）。
- **`spawn_pawn`**（`sim.rs:487-598`）：校验 `race_of(kind)` 可生成且 `is_pawn()`；`path_grid.walkable(at)`；`claimed_cells(None)` 不含 `at`（O(pawn) 线性）；读 `think_tree_main`、`is_colonist = kind_def.default_faction == Some("PlayerColony")`、`MoveSpeed` stat（缺省 `FALLBACK_MOVE_SPEED=4.6`）、`Needs::for_race(...)`（含 `rng.range_f32` 抽初始 rest/joy 等级——**生成顺序影响随机流**）、`EatingSpeed`、`CarryingCapacity`（缺省 75.0）、`WorkSettings::initialize`（仅殖民者）；`id_number = id.0 as i32`（注释承认原游戏是全局计数器）；动物 `update_rate = 15`（`sim.rs:594-596`）。`Pawn` 字段共 70+ 个（`pawn.rs:44-176`），是典型的 AoS 大结构体。

---

## 3. Bevy ECS 组织深挖（`crates/rimworld_app`）

### 3.1 总体定位：Bevy 只是“壳”，模拟核心不在 ECS 里

`docs/architecture.md` 与 `crates/rimworld_sim/src/lib.rs:1-5` 都明确：`rimworld_sim` 编译期不依赖 Bevy（`crates/rimworld_sim/Cargo.toml` 依赖仅 `rimworld_defs` + serde/thiserror），“Only `rimworld_app` knows about Bevy”。因此 **ECS 在 rim-rs 里的角色**不是“把世界拆成实体/组件/系统”，而是：

1. **把 `Sim` 整个塞进一个 `Resource`**：`#[derive(Resource)] pub struct SimState(pub Sim);`（`main.rs:23-24`），所有系统用 `Res<SimState>` 只读或 `ResMut<SimState>` 调白名单方法；
2. **用 `FixedUpdate` + `Time::<Fixed>::from_hz(60)` 驱动 `Sim::tick()`**（`main.rs:116, 152, 235-242`），帧率与模拟速率解耦；`SimSpeed { paused: bool, ticks_per_step: u32 }`（`main.rs:158-171`）支持暂停与 1×/3×/6×/15×（按键 1–4，`speed_controls` `main.rs:173-188`，注释说对应原游戏的 pause/1x/3x/6x/15x developer speed）；
3. **渲染实体与模拟实体之间是“影子视图”**：模拟层真理是 `Pawn.position: Cell` 与 `Step{cost_left, cost_total}`；显示层用 `PawnView(PawnId)` 组件把 Bevy `Transform` 挂到模拟实体上，每帧读 `pawn.visual_position()` 插值（`view.rs:141-148`、`pawn.rs:185-197`），**从不回写**；
4. **UI 是“自绘的立即模式层”**：`UiFrame`（Resource，`Vec<(u16, Draw)>`）收集本帧的矩形/图片/文字绘制命令，widget 系统每帧重新布局、压入命令并取走点击；`render_frame` 把命令映射到**对象池**的 Bevy UI 节点（`PoolBox`/`PoolText`）上，用 `set_if_neq` 最小化变更（`ui/mod.rs:98-100, 795-800, 896-960`）。不是 Bevy UI 树/`bevy_ui` 布局体系（仅用 `Node`/`Text`/`ImageNode` 作为渲染载体）。

### 3.2 启动顺序与插件清单（`main.rs:106-154`）

```text
main():
  boot::Args::parse(argv) → boot::boot(&args)   # 无窗口: 解析安装→load Defs→GameDefs→mapgen→Sim::with_seed→spawn 殖民者/动物/食物/武器/存储区→纹理库
  --play <file> → script::parse → Vec<Cmd>
  App::new()
    .add_plugins(DefaultPlugins.set(WindowPlugin{ title:"rim-rs", resolution:(1400,900) }))
    .insert_resource(ClearColor)
    .insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND=60))
    .insert_resource(GameTextures(boot.textures))     # 可选: 运行时解码自用户安装的 Unity 纹理库
    .insert_resource(ViewTexture(args.view_texture))
    .insert_resource(InitialZoom(args.zoom)) / InitialFocus(args.focus)
    .insert_resource(SimState(boot.sim))
    .insert_resource(GameInfo{summary})
    .insert_resource(ui::Lang(KeyedStrings::load(Data/Core/Languages/English/Keyed)))
    .insert_resource(Selection(默认选中第一个殖民者, 除非 click_test/box_test/play))
    .insert_resource(AutoTest{...})
    .add_plugins((ViewPlugin, GraphicsPlugin, CameraPlugin, InteractPlugin, DesignatePlugin, UiPlugin, AutoTestPlugin, ScriptPlugin))
    .insert_resource(PlayScript{cmds: play})
    .insert_resource(SimSpeed{paused:false, ticks_per_step: args.speed.max(1)})
    .add_systems(Update, (speed_controls, quick_save_load))
    .add_systems(FixedUpdate, tick_sim)
    .run()
```

插件职责表：

| 插件 | 文件 | 注册的系统（Schedule + SystemSet） | 主要 Resource / Component |
|---|---|---|---|
| `ViewPlugin` | `view.rs:46-53` | `Startup: spawn_map`（把地形/建筑渲成一张 `Image` Sprite，颜色来自 `TerrainDef.color` 或调试色表）；`Update: (sync_pawns, update_rates_from_camera)` | Component `PawnView(PawnId)`；无自有 Resource |
| `GraphicsPlugin` | `graphics.rs:129-146` | `Startup: (spawn_pawn_sprites, spawn_view_texture)`；`Update: (spawn_textured_terrain, spawn_rock, sync_pawn_views, update_pawn_sprites, sync_item_sprites)`（**无显式顺序**，彼此不写同一状态，只写各自实体/资源） | `GameTextures`, `ViewTexture`, `PawnGraphics`, `PlaceholderPawn`, `ItemSprites`, `AnimalGraphics`；Component `BodySprite/HeadSprite/AnimalBody/ItemView/CarriedView/TerrainMesh` |
| `CameraPlugin` | `rimworld_app/src/camera.rs:85-101` | `Startup: spawn_camera`；`Update: (mouse_input, keyboard_input, apply_camera_intent).chain().in_set(CameraInputSet)` | `CameraIntent`, `PointerClicks`, `ScriptCursor`, `DragState`, `InitialZoom`, `InitialFocus`；SystemSet `CameraInputSet` |
| `InteractPlugin` | `interact.rs:35-65` | `Startup: spawn_hud`；`configure_sets(Update, InteractSet.after(DesignatorSet).after(SelectSet))`；`Update: (update_hover, attack_order, combat_keys, work_toggle, draw_debug, update_hud, forward_status).chain().in_set(InteractSet)` | `Hover`, `StatusMessage`, `WorkCursor`, `HelpShown`；Component `HudText`；SystemSet `InteractSet` |
| `DesignatePlugin` | `designate.rs:211-229` | `Startup: init_build_choice`；`Update: (legacy_keys, sync_zone_overlay, sync_structures, sync_plants).chain().after(UiSet::End).before(DesignatorSet)` | `StructureRevision`, `OverlayRevision`, `FloorChoice`, `PlantRevision`, `BuildChoice`, `FilterPreset`, `ThingTextures`；Component `StructureSprite` |
| `UiPlugin` | `ui/mod.rs:662-712` | `configure_sets(Update, (UiSet::Begin, UiSet::Widgets, UiSet::End).chain().after(CameraInputSet))`；`Startup: (load_font, spawn_pool)`；`Update: begin_frame.in_set(Begin)`；11 个 widget 系统 `.chain().in_set(Widgets)`；`(end_frame, render_frame).chain().in_set(End)`；`architect::low_priority_map_clicks.after(DesignatorSet).before(SelectSet)`；并调用 `select::build(app)`、`designator::build(app)` 注册 `SelectSet`/`DesignatorSet` | `UiFrame`, `UiInput`, `UiHits`, `UiFont`, `Messages`, `UiPool`, `Selection`, `DesignatorManager`, `FloatMenuState`, `ArchitectState`, `MainTabs`, `Clipboards`, `GizmoState`, `ColonistBarState`, `Lang`；Component `PoolBox`, `PoolText` |
| `AutoTestPlugin` | `autotest.rs:36-48` | `Startup: issue_order`（`--order x,z` 直接 `sim.apply(Command::MoveTo)`）；`Update: inject_clicks.after(CameraInputSet).before(UiSet::Begin)`；`Update: capture`（`--screenshot`/`--capture-tick` 截图退出） | `AutoTest`（含 `clicks: Vec<(frame, Gesture)>`） |
| `ScriptPlugin` | `script.rs:242-250` | `PreUpdate: apply_keys.after(bevy::input::InputSystems)`；`Update: run_script.in_set(CameraInputSet).after(mouse_input)` | `PlayScript { cmds, next, wait_frames, held, pending, sweep, ui_wait }` |
| （根 `main.rs`） | `main.rs:151-152` | `Update: (speed_controls, quick_save_load)`（无顺序约束，与其它 Update 系统并行）；`FixedUpdate: tick_sim` | `SimSpeed`, `SimState`, `GameInfo` |

**调度结构的关键事实**：

- **没有 `Event`/`Message`/`States`/`Observer`**：在 `rimworld_app/src` 全量检索 `EventWriter|EventReader|MessageWriter|Observer|States|OnEnter|OnExit|State<` 零命中。Bevy 0.19 的 `Event` 体系完全未使用——系统间通信靠 **Resource + Component + 链式顺序（`.chain()`）**。`[归纳]` 对一个“单窗口单模拟”的原型这是最省心智的模型：状态流是“输入资源 → UI 框架资源 → 命令直达 `SimState` → 下一帧渲染读 `SimState`”。
- **`Update` 的固定拓扑**（按源码 `configure_sets` 推导）：

```text
PreUpdate:  InputSystems → ScriptPlugin::apply_keys (造按键输入)

Update:
  CameraInputSet:  mouse_input → keyboard_input → run_script(after mouse_input) [同 set 内]
                   → apply_camera_intent            (三者 chain)
  AutoTest::inject_clicks (after CameraInputSet, before UiSet::Begin)
  UiSet::Begin:    begin_frame                     (清 UiFrame, 从 PointerClicks 抄 UiInput, 轮换 UiHits)
  UiSet::Widgets:  messages_ui → float_menu_ui → main_buttons_ui → architect_ui → work_tab_ui
                   → schedule_tab_ui → gizmos_ui → inspect_ui → colonist_bar_ui
                   → designator_mouse_ui → map_float_menu      (11 个 .chain()，顺序=由顶层到地图)
  UiSet::End:      end_frame → render_frame        (把落在 UI 上的点击从 PointerClicks 抹掉; 按 layer 排序 → 对象池)
  DesignatePlugin: legacy_keys → sync_zone_overlay → sync_structures → sync_plants  (after UiSet::End, before DesignatorSet)
  DesignatorSet:   designator_input → designator_preview   (after UiSet::End)
  architect::low_priority_map_clicks (after DesignatorSet, before SelectSet)
  SelectSet:       map_selection → draw_designations → draw_brackets → render_world   (after UiSet::End & after DesignatorSet)
  InteractSet:     update_hover → attack_order → combat_keys → work_toggle → draw_debug → update_hud → forward_status   (after DesignatorSet & SelectSet)
  （无约束）: speed_controls, quick_save_load, 以及 ViewPlugin/GraphicsPlugin 的 Update 系统（读 SimState，靠自动并行/顺序不确定但只读）
```

这个拓扑的直接目的：**输入优先级层层递减**——UI 模态（浮菜单/窗口/页签）优先吃掉点击（`UiInput::take_click` 设 `click_taken`，`end_frame` 再抹掉）；设计器（Architect 放置预览、设计工具）其次；地图选择再次；最后是悬浮提示/快捷键/HUD。原游戏里 IMGUI 的 `Event.current.Use()` 语义在这里被替换为“**显式 SystemSet 顺序 + 点击被取走标志**”：`UiInput::take_click/take_right_click` 一帧只能成功一次（`ui/mod.rs:157-168`），`end_frame` 里若 `input.click_taken || clicks.primary.is_some_and(on_ui)` 则 `clicks.primary = None`（`ui/mod.rs:751-764`），于是排在其后的地图系统看到的就是 `None`。

- **`FixedUpdate` 与 `Update` 的关系**：Bevy 的 `FixedUpdate` 在每帧按 `Time::<Fixed>` 累加器运行 0 次或多次；`tick_sim` 每次执行 `speed.ticks_per_step` 次 `sim.0.tick()`。这意味着“1 倍速 = 每 1/60 秒 1 tick = 每秒 60 tick”（`TICKS_PER_SECOND=60`）；`3×` 每固定步 3 tick、`6×` 6 tick、`15×` 15 tick。**渲染帧率与模拟速率完全解耦**；`SimSpeed.paused` 只跳过 `tick()` 而 UI/相机仍运行。`quick_save_load` 在 `Update` 里 Ctrl+F5 调 `sim.0.save()` 写 `saves/quicksave.json`、Ctrl+F9 调 `Sim::load(sim.0.defs.clone(), &data)` 替换 `SimState` 并清空 `Selection`/`DesignatorManager`/`MainTabs`/`FloatMenuState`（`main.rs:196-233`）。

### 3.3 Resource / Component / 通信模式清单

**Resource（约 40+ 个）按角色分类**：

| 角色 | Resource | 定义位置 | 说明 |
|---|---|---|---|
| 模拟本体 | `SimState(Sim)` | `main.rs:23-24` | 唯一可变模拟状态入口 |
| 时间/速度 | `SimSpeed`、`Time::<Fixed>`（Bevy 内置） | `main.rs:116, 158-171` | 暂停与倍速 |
| 启动配置 | `GameInfo`、`InitialZoom`、`InitialFocus`、`GameTextures`、`ViewTexture`、`Lang` | `main.rs:28-29, 105-123`、`rimworld_app/src/camera.rs:104-109`、`graphics.rs:55-72`、`ui/mod.rs:211` | 只读元数据/资产 |
| 输入意图 | `CameraIntent`、`PointerClicks`、`ScriptCursor`、`DragState`、`AutoTest`、`PlayScript` | `rimworld_app/src/camera.rs:37-80`、`autotest.rs:16-34`、`script.rs:80-95` | 设备无关输入（见 §3.4） |
| UI 框架 | `UiFrame`、`UiInput`、`UiHits`、`UiFont`、`Messages`、`UiPool` | `ui/mod.rs:98-240, 791-795` | 立即模式，每帧重建 |
| UI 状态（跨帧持久） | `Selection`、`DesignatorManager`、`FloatMenuState`、`ArchitectState`、`MainTabs`、`Clipboards`、`GizmoState`、`ColonistBarState`、`BuildChoice`、`FilterPreset`、`FloorChoice`、`WorkCursor`、`HelpShown`、`Hover`、`StatusMessage` | `ui/select.rs`、`ui/designator.rs:411`、`ui/float_menu.rs:135`、`ui/architect.rs:60`、`ui/tabs.rs:49-80`、`ui/gizmo.rs:107`、`ui/colonist_bar.rs:29`、`designate.rs:37-110`、`interact.rs:19-26, 166-170` | 界面层“模型” |
| 渲染缓存/增量键 | `StructureRevision`、`OverlayRevision`、`PlantRevision`、`ThingTextures`、`ItemSprites`、`AnimalGraphics`、`PawnGraphics`、`PlaceholderPawn`、`ViewTexture` | `designate.rs:200-209`、`thing_graphics.rs:26`、`graphics.rs:78-90, 190` | 按 `Map.*_revision` 判断是否重建 |
| 编辑器绘制 | `WorldFrame`、`WorldPool` | `ui/select.rs:392, 490-493` | 盒子选择框/预约括号的自绘 |

**Component（约 10 类）**：`PawnView(PawnId)`（`view.rs:43-44`）、`ItemView`、`CarriedView`（`graphics.rs:183-186`）、`BodySprite`、`HeadSprite`、`AnimalBody`、`TerrainMesh`（`graphics.rs:491`）、`HudText`（`interact.rs:28-29`）、`StructureSprite`（`designate.rs:196-197`）、`PoolBox`/`PoolText`（`ui/mod.rs:797-800`）、`WorldPoolSprite`（`ui/select.rs:492-493`）。**没有任何“玩法组件”**（没有 Health/Job/Position 组件）——ECS 实体只是“渲染/交互影子”。

**系统间通信的四种手段**（全量归纳）：

1. **直接调 `Sim` 方法写状态**：UI/命令系统拿 `ResMut<SimState>` 调 `sim.apply(Command)`、`sim.order_melee_attack(...)`、`sim.take_work_order(...)`、`sim.set_work_type_priority(...)`、`sim.place_blueprint(...)`、`sim.set_time_assignment(...)`、`sim.zone_add(...)`、`sim.toggle_switch(...)`、`sim.set_drafted(...)` 等；`Sim` 暴露的命令式 API 有几十个（`sim.rs` 中 `pub fn` 约 60 个 + `sim/*.rs` 里更多），但**全部是“验证 + 计划 + 改状态”，不直接读 UI**。
2. **Resource 作为“一帧的输入/输出”**：`CameraIntent`/`PointerClicks` 由输入系统写 → 相机/UI/设计器/选择读；`UiFrame` 由 widget 写 → `render_frame` 读并清空（`frame.items.clear()` 在 `begin_frame`）；`Hover`/`StatusMessage`/`Messages` 由交互/UI 写 → HUD/消息条读。
3. **Bevy `Query`/`Commands` 操作渲染实体**：`sync_pawn_views` 比对 `PawnView` 集合与 `sim.pawns()` 增删实体（`graphics.rs:806-820`）；`render_frame` 用 `BoxQuery`/`TextQuery` 复用池中实体；`sync_item_sprites` 用 `HashMap<ItemId,(Entity,String)>` 跟踪。
4. **一次性事件语义用“标志/命令”而非 Event**：例如 `MenuAction`（`float_menu.rs:157-215` `perform`）把浮菜单点击翻译成 `sim.apply(...)` 等调用；`DesignatorManager.selected` 决定下一帧 `designator_input` 是否工作。

### 3.4 设备无关输入意图（`camera.rs`）

`CameraIntent { pan_screen: Vec2, zoom: f32, zoom_anchor: Option<Vec2> }`（`rimworld_app/src/camera.rs:37-46`）与 `PointerClicks { primary, secondary, primary_drag, primary_drag_end, primary_held }`（`rimworld_app/src/camera.rs:49-60`）：生产者只有 `mouse_input` 与 `keyboard_input`（`rimworld_app/src/camera.rs:144-230`），消费者是 `apply_camera_intent`（`rimworld_app/src/camera.rs:232-266`）：

- 中键拖拽 → `pan_screen += cur - last`；WASD/方向键 → `pan_screen += (-dir.x, dir.y) * 700 * delta_secs`（`KEY_PAN_SPEED=700.0`）；
- 滚轮 → `intent.zoom = 0.85f32.powf(lines)`，`zoom_anchor = cursor`；`apply_camera_intent` 计算 anchor 下的世界点并在新 scale 下保持不动（`rimworld_app/src/camera.rs:250-259`）；`clamp_scale` 夹在 `SIZE_RANGE_MIN=11.0`–`SIZE_RANGE_MAX=60.0` 的 orthographic 区间（`rimworld_sim/src/camera.rs:13-14`、`rimworld_app/src/camera.rs:22-33`）；相机位置限制在地图边界外扩 `CELL_SIZE*10` 的矩形内（`rimworld_app/src/camera.rs:261-265`）；
- 左键：`DRAG_THRESHOLD=6.0` px 内松开为 click（`primary`），拖动超过阈值记为 `primary_dragging`（`primary_drag` 每帧更新，松开给 `primary_drag_end`）；右键 → `secondary`；
- `mouse_input` 每帧开头 `*intent = default(); *clicks = default();`（`rimworld_app/src/camera.rs:152-153`）清空——因此 `run_script` 必须在 `mouse_input` 之后运行（`script.rs:248-249` 的 `.after(mouse_input)`），而 `keyboard_input` 在 `chain()` 里排在 `mouse_input` 之后叠加 `pan_screen`。

**可迁移性**：这是“输入设备 → 意图资源 → 单一应用器”的标准解耦。自研若用多种输入（触屏/手柄/回放脚本/AI 托管），只需新增生产者，`apply_camera_intent`、`designator_input`、`map_selection`、`float_menu` 都不用改。回放脚本 `ScriptPlugin` 本质上就是“第四个生产者”：`PreUpdate` 里 `apply_keys` 直接把 `PlayScript.pending` 键码按进 `ButtonInput<KeyCode>` 并记到 `held` 下帧释放（`script.rs:253-262`），`run_script` 在 `CameraInputSet` 里写 `PointerClicks`/`ScriptCursor`/`Selection`——**走的是与真人输入相同的下游系统**（`script.rs:1-11` 注释：“drives the app through the same inputs a player uses”）。

**确定性注意点**：`view::update_rates_from_camera`（`view.rs:154-182`）每帧由相机缩放/视野计算每个 pawn 的 `update_rate` 并写回 `Sim`（`sim.0.set_update_rate(id, rate)`）。因此 **应用内（带渲染）的模拟结果依赖相机状态**：视野内 zoom Closest→update_rate 1、Close→2、Middle→3、Far→4、Furthest→5，视野外恒 15（`rimworld_sim/src/camera.rs:30-42, 84-90`；阈值 `root_size`：`<12 → Closest`、`<13.8 → Close`、`<42 → Middle`、`<57 → Far`、否则 `Furthest`）。测试里无人调用 `set_update_rate`，`default_update_rate = OFFSCREEN_UPDATE_RATE = 15`（`sim.rs:156, 277`；`rimworld_sim/src/camera.rs:16`），所以 headless 测试以 15 tick 间隔运行全部 pawn（`interval_part` 的 `tick_delta >= rate` 分支，`sim.rs:1360-1365`）。`[推断]` 这是“逐 tick 对拍测试”与“真实游戏运行”之间最大的行为差异来源之一：原游戏本身也是相机分频（`GenTicks.GetCameraUpdateRate`），所以对拍时测试也必须用和录制时相同的 update_rate——`sim.set_default_update_rate`/`debug_set_tick_delta` 等 debug 接口（`sim.rs:3375-3398`）就是为此而设。

### 3.5 自绘 UI 与点击路由（`UiFrame`/`UiInput` 机制）

- **数据**：`UiFrame { items: Vec<(u16, Draw)> }`，`Draw ∈ {Rect{r,color}, Image{r,image,color,uv,slice,flip_x,flip_y}, Text{r,text,size,color,align,wrap}}`（`ui/mod.rs:78-100`）；层号常量 `layer::{COLONIST_BAR:10, INSPECT:20, GIZMOS:30, MAIN_BUTTONS:40, ARCHITECT:50, MAIN_TAB:50, MOUSE_ATTACHMENT:60, MESSAGES:70, FLOAT_MENU:90, TOOLTIP:100}`（`ui/mod.rs:39-51`）。
- **`begin_frame`**（`ui/mod.rs:730-749`）：把 `PointerClicks` 与 `ScriptCursor` 抄进 `UiInput`；`frame.items.clear()`；`hits.last = take(hits.current)`（上一帧注册的可命中名，本帧重新注册）。
- **widget 系统**（11 个，按链式顺序）：`messages_ui`（左上消息 13s 淡出，最多 8 条，`UiPlugin` 链首；`Messages::add` 去重并截断到 8，`ui/mod.rs:225-240`）、`float_menu_ui`（浮菜单）、`main_buttons_ui`、`architect_ui`、`work_tab_ui`、`schedule_tab_ui`、`gizmos_ui`、`inspect_ui`、`colonist_bar_ui`、`designator_mouse_ui`、`map_float_menu`。每个 widget 系统通过 `Paint`（`SystemParam`，`ui/mod.rs:640-660`）拿 `Painter { layer, ... }` 调 `rect/outline/texture/image/image_flipped/text/label_*` 等方法（`ui/mod.rs:244-500+`）。**先画的系统在前**，但渲染按 `layer` 排序，故层号才是视觉次序；系统顺序主要用于**点击归属**：链上靠前的先调用 `ui_input.take_click()`/`take_right_click()`，拿到返回 `Some(pos)` 就处理并吃掉点击。
- **`end_frame`**（`ui/mod.rs:751-764`）：凡是落在 `input.blockers`（widget 用 `block(r)` 注册的遮挡矩形）或已被 `click_taken` 的 `PointerClicks` 字段一律清 `None`（含 drag/drag_end），于是 `DesignatePlugin`→`DesignatorSet`→`SelectSet`→`InteractSet` 看到的地图点击只包含“真正落在空地图上”的点击。
- **`render_frame`**（`ui/mod.rs:896-985+`）：`frame.items.sort_by_key(|(l,_)| *l)`，顺序遍历，每项按层算 `GlobalZIndex(z = idx+1000)`，从 `UiPool.boxes/texts` 复用一个实体（不够则 `commands.spawn(box_bundle())`）；`place(node, r)` 只在位置变化时写 `Node`；`BackgroundColor`/`ImageNode`/`Text` 等均用 `set_if_neq` 减少变更检测传播；未用到的池实体在结尾会被 `Visibility::Hidden`。`UiPool` 避免了每帧 spawn/despawn 大量 UI 节点——这是 Bevy 下实现“即时模式 UI”的务实做法。`[推断]` 代价是每个 widget 都要手写布局像素（`text_width` 是按字符估算：`0.52*size` 一类近似，见 `ui/mod.rs:578-595`），没有自动换行/约束布局。
- **`UiHits`**：widget 每次绘制时 `hits.name("gizmo:Draft", rect)` 之类注册命名区域（如 `gizmo:`, `arch:`, `menu:`, `bar:`, `main:`, `rotate:` 前缀），脚本 `uiclick ID`/`uilog` 通过 `UiHits.find(prefix)` 在上一帧的矩形容器里查找并点击（`ui/mod.rs:184-203`；`script.rs:1-60` 文件头列出所有命令）。这使得**无人值守 UI 回放**成为可能。

### 3.6 性能注意点（Bevy/ECS 与本仓库的折中）

1. **每帧全量只读 `Sim`**：`sync_pawns`、`update_pawn_sprites`、`sync_item_sprites`、`render_frame` 每帧遍历全部 pawn/item/UI 命令。`[推断]` 在数百实体规模下无碍；上万物品时需要按 `Map` revision/变更集增量同步（现有 `sync_item_sprites` 已用 `HashMap<ItemId,(Entity,String)>` 做增量，但每帧仍全扫）。
2. **`transform` 同步无 change detection 短路**：`sync_pawns` 每帧给每个 `Transform.translation` 赋值（`view.rs:141-148`），Bevy 的 `Mut<Transform>` 解引用即标脏——1000 pawn 时每帧都触发变更检测。改为“位置不同才写”的 `set_if_neq` 风格可省。
3. **UI 对象池**：已用 `set_if_neq` 与池复用，这是本项目对 Bevy 性能最认真的一点。
4. **`Local<Option<u64>>` 增量键**：`spawn_textured_terrain`（`graphics.rs:507-516`）用 `Local` 存上次 `terrain_revision`；`spawn_rock`（`graphics.rs:623-640`）用 `structure_revision`；`designate.rs` 用 Resource 存 `StructureRevision`/`OverlayRevision`/`PlantRevision`。`Local` 是 Bevy 的“每系统私有状态”，比全局 Resource 更不污染。
5. **排序与并行**：`ViewPlugin`/`GraphicsPlugin` 的 Update 系统没有 `.chain()`/`.after()`，Bevy 会尝试并行（但它们都只读 `SimState`，访问 `ResMut<Assets<Image>>`/`Commands` 等会由调度器自动串行化，不会数据竞争）。`UiPlugin` 的 11 个 widget 系统是 `.chain()` 的，无法并行——但 UI 规模小。
6. **`SimEnv::tick()` 与渲染的线程模型**：`Sim` 不是 `Sync` 共享给后台线程的；`FixedUpdate` 的 `tick_sim` 拿 `ResMut<SimState>`，与任何读 `SimState` 的 `Update` 系统不会并发（`ResMut` 访问冲突由 Bevy 调度器保证，FixedUpdate 与 Update 之间也不并发）。因此**没有任何模拟并行**；与 `docs/architecture.md` 所说“deterministic、headless”一致。

### 3.7 可测试性与确定性：四层测试设施

rim-rs 把“可测试”当作一等公民，共有 4 层设施（这是比其他 RimWorld 复刻项目更独特的地方）：

1. **无引擎 headless 单测（`#[test]` 149 个在 `src/` 内）**：每个模块自带测试，用最小 XML 字符串（如 `TREES`、`DEFS`）`load_documents("core", ...)` 构造 `GameDefs`，再构造 `Sim`/`Map`/`PathGrid`/`Regions` 跑纯 Rust 逻辑。`think.rs:1250-1532` 4 个测试用自制树直接验证解释器；`work.rs`/`work_tests.rs` 用“probe giver”测 `try_issue_job`/`giver_lists` 的全部 fixture A–Q；`reservation.rs:350-448` 用 4 个测试复刻外部报告的 case A/E/Q；`rand.rs:231-403` 把原游戏记录的种子前若干输出硬编码断言（如 seed 0 首四个 `int()`：`467335754, 1393367368, 1973359712, -1058127798`，`rand.rs:242-258`；`value()` 的 f32 位模式 `0x3F1B_DAFA`，`rand.rs:261-273`）；`hash.rs:42-86` 断言 id=1046 的 150 tick 命中落在 `[119,269,419,569]`（原游戏观察值）——**这些是“行为规格”的可执行形式**。
2. **`tests/real_*.rs`（83 个测试，12 个文件）**：需要用户安装 RimWorld（`real_defs()` 用 `rimworld_assets::resolve_install` + `load_packs` 加载真实 Defs；没有安装则 `eprintln!("skipping")` + `return` 静默跳过）。例：`real_think.rs` 用真实 `Humanlike` 树跑 `support_stats` 并打印覆盖率；`real_construct.rs` 端到端把蓝图变墙；`colony_loop.rs` 给殖民地建房间/农场并断言“自主吃饭、睡床、收割、种地”事件集；`real_health.rs`、`real_cooking.rs`、`real_lifecycle.rs` 等。
3. **`tests/differential*.rs`（95 个测试，17 个文件）**：重放**原游戏录制 trace** 逐 tick 对比我们的模拟。trace 来自作者本地的诊断 mod（`local/research/traces/` 或 `FERROCOLONY_TRACES` 环境变量），不在仓库中，缺文件则跳过（`differential.rs:1-11`）。例：`differential.rs` 有移动/门/光/床/近战/植物生长/清洁/收割搬运/砍树等 10 多个 `#[test]`；`differential_farm_door.rs` 的测试名直接说明了覆盖：`sowing_and_harvesting_match_original_game_traces`、`walking_through_a_door_matches_the_original_game`、`sun_glow_matches_the_original_game`、`sleeping_in_a_bed_and_on_the_ground_match_the_original_game`、`melee_approach_and_swing_timing_match_the_original_game`、`plant_growth_matches_the_original_game`、`cleaning_matches_the_original_game`、`harvesting_then_hauling_to_a_stockpile_matches_the_original_game`、`cutting_designated_plants_matches_the_original_game`、`leafless_temperatures_match_the_original_game`、`chopping_designated_trees_matches_the_original_game`（`differential_farm_door.rs:209-982`）。trace 是 CSV-like 文本：`Row { tick, x, z, next_x, next_z, cost_left, cost_total, job, move_speed }`（`differential.rs:17-29`）。
4. **应用层脚本回放（`--play`）与合成点击/截图（`autotest`）**：`script.rs` 的 `Cmd` 枚举覆盖 `Key/Hover/Click/RightClick/Drag/Focus/Select/Ui/UiHold/UiLog/LogMap/Tick/Frames/Shot/Log/Quit`（`script.rs:64-78`）；单元格可用 `%DefName`（最近可采自然岩）、`^DefName`（最近植物）、`@Name+dx,dz`（相对 pawn）、`#DefName`（最近物品）定位（`script.rs:44-58`）；`autotest` 注入合成 `Gesture::Click/Box` 在真实输入入口（`PointerClicks`）并 `Screenshot::save_to_disk`（`autotest.rs:16-34, 52-100`）。这让“输入→UI→设计器→命令→模拟→渲染”整条链可以无人值守演练。

**确定性清单（从源码反推的约束）**：`[归纳]`
- 模拟层所有随机性来自 `Sim.rng: Rand`（一个 `(seed, iterations)` 计数式生成器），无 `HashMap` 迭代序参与决策（`Region` 构建用 `HashMap<Span, usize>` 仅作去重索引，遍历按显式 `Vec` 顺序；`bills` 用 `BTreeMap`；`storage` 用 `Vec`；`defs` 表用 `Vec` 保序）；`[推断]` 唯一可能引入非确定的是 `HashMap` 的 `iter()` 被用于输出（我在精读的 `work.rs`/`think.rs`/`region.rs` 中未发现；`Region` 的 `link_index: HashMap<Span, usize>` 只做 `entry` 查找，`links: Vec` 保持插入序）。
- 遍历顺序：pawn 按 `Vec<Pawn>` 的 spawn 顺序；`Map.items/structures/doors/plants/constructibles` 均按 spawn 顺序 `Vec`；region 按 `z→x` 根点、块内 BFS 顺序 `south→west→north→east`，link 按 `north→south→east→west` 扫（`region.rs:1-10, 163-172, 296-307`）；`defs` 表按加载顺序（`BTreeMap<String, DefTable>` 按类型名字典序 + 每表 `Vec` 加载序）。
- 时间：`Sim.tick` 从 0 单调递增；哈希错峰用 `hash_offset(id_number)` 与 32 位 wrapping（`hash.rs:21-40`）；`abs_tick = start_day_of_year*60000 + tick + 6*2500`（`sim.rs:705-711`）。
- 浮点：大量“宽精度中间量→存 f32”的显式写法（`(a as f64 + b as f64) as f32`，如 `mood.rs:368`、`bills.rs:207`、`needs.rs:335-340`、`rand.rs:129-130`），复刻 .NET 运行时 `float` 表达式在 x87/SSE 下的求值精度；`round_ties_even` 复刻 Unity `Mathf.RoundToInt`。
- 但**应用内相机 LOD**（§3.4 末）让“带渲染运行”依赖相机；要完全确定，需固定 `update_rate`（测试即如此）。`docs/status.md:72` 也坦承“Random draws generally differ from the game's, so behaviour that depends on them matches in rules, not in exact outcomes”——即随机流在真实运行中因未建模系统（音效/特效/其它 thing）而偏离原游戏，但对拍测试在受控 fixture 下是逐位对齐的。

---

## 4. 地图 / 房间 / 温度 / 光照 / 电网 / 健康 / 战斗 / 寻路：文件分布与实现要点

本节是索引式深挖：每个子系统给出“文件 → 核心数据结构 → 算法/常量 → 锚点”，与前文不重复的细节尽量补全。

### 4.1 地图与网格（`grid.rs`、`map.rs`、`geom.rs`、`mapgen.rs`、`native_mapgen.rs`、`noise.rs`）

- `grid.rs`：`Cell{x: i32, z: i32}`（`NEIGHBORS_8` 四正交后四对角、`NEIGHBORS_4` N/E/S/W、`is_diagonal_step`、`chebyshev`、`distance_squared`）；`GridSize{width, height}`（`index(c)=z*width+x`、`cell(i)`、`area()`、`contains`）；`Grid<T>{size, data: Vec<T>}`（`new/from_fn/get/iter/Index<Cell>/IndexMut<Cell>`，`grid.rs:105-156`）。`x` 向东、`z` 向北，与 RimWorld 一致。
- `map.rs` 的 `Map`（`map.rs:333-437`）：所有每格状态是 `Grid<T>`：`terrain: Grid<DefId<TerrainDef>>`、`buildings: Grid<Option<DefId<ThingDef>>>`、`building_stuff`、`home: Grid<bool>`、`plant_grid: Grid<Option<ItemId>>`、`growing_at: Grid<Option<usize>>`；可选层 `roofs: Option<Grid<bool>>`、`natural_roofs: Option<Grid<u8>>`（1 薄 2 厚）、`build_roof: Option<Grid<bool>>`、`under_terrain: Option<Grid<Option<DefId<TerrainDef>>>>`（铺地板前的原地形）；`light: Option<Grid<LightCell>>`（`#[serde(skip)]` 派生，由 `refresh_light` 重建）。**顺序敏感列表**：`items: Vec<Item>`（spawn 序）、`filth_in_home: Vec<ItemId>`、`constructibles: Vec<Constructible>`、`doors: Vec<Door>`、`structures: Vec<Structure>`、`plants: Vec<Plant>`（+ `plant_index: HashMap<ItemId, usize>` `#[serde(skip)]` 读档重建 `reindex_plants`）、`growing: Vec<GrowingZone>`、`corpses`（在 `Sim` 里 `BTreeMap<ItemId, PawnId>`）、`mined: Vec<(Cell, i32, f32)>`（受损岩石：格、剩余 HP、已挖产量）。设计ation 列表：`mine_designations / remove_floor_designations / smooth_floor_designations / smooth_wall_designations / deconstruct_designations / flick_designations / hunt_designations / cut_designations / harvest_designations`（全部按标记顺序 `Vec`）。`next_item_id: u32`（单调分配，`ItemId` 与 `Constructible` 共享编号空间）。`build_path_grid`（`map.rs:1278`）综合 terrain 的 `path_cost/passability`、building 的 `path_cost/passability/fill_percent` 生成 `PathGrid` 与 `full_buildings` 掩码；`standable_things`（`:1182`）、`ground_glow`（`:592`, `sky_glow*terrain/roof/light 合成`，供 `StatPart_Glow`）、`nearest_walkable`（`:1344`）。
- `Item`（`map.rs:24-51`）：`{id, def, position, stack_count, thickness(污物), grow_tick, rot: f32(#default), id_number, hit_points: Option<i32>, disappear_after, forbidden}`。`blend_hit_points`/`blend_rot` 定义堆叠合并规则（`map.rs:61-78`）。
- `Structure`（`map.rs:227-246`）：`{id, def, stuff, footprint: Footprint, owners: Vec<PawnId>, fuel: f32, id_number, edifice: bool(默认 true), power: StructurePower}`；`StructurePower { on, output: f32(W, 负=耗), stored: f32(W·天), switch_on, connect_parent: Option<ItemId>, target_temperature(默认 21.0), want_switch_on, high_power, broken_down }`（`map.rs:277-314`）。`Door`（`map.rs:166-222`）：`{cell, open, ticks_since_open, ticks_until_close, last_friendly_touch, ticks_to_open, close_delay, id_number, powered}`；方法 `slows_pawns`（未通电或 `ticks_to_open > 20`）、`must_wait`（`slows_pawns && (!open || ticks_till_fully_opened > 0)`）、`open_door`、`will_close_soon`；常量 `DOOR_CLOSE_DELAY_TICKS = 110`、`DOOR_TOUCH_MEMORY_TICKS = 120`（`map.rs:161-163`）。`Footprint`（`geom.rs:32-100`）：`{center, rot, size}`，`rect()` 按 `GenAdj.AdjustForRotation`（横转交换 size、偶数尺寸补中心偏移），`cells()` 矩形格、`adjacent_8_way()` 外环、`sleeping_slots()`（床的睡眠槽数，`BedUtility`），用于所有大于 1×1 的建筑。
- 地图生成两条路径：`native_mapgen.rs`（780 行，复刻原游戏 `GenStep_ElevationFertility / GenStep_RocksFromGrid / GenStep_Terrain`）：`TileInput { world_seed, tile, size, hilliness, biome, starting_map, forced_rocks, ore_blotches_override }`，`Hilliness::{Flat, SmallHills, LargeHills, Mountainous, Impassable}` 对应 `elevation_factor` 0.8–1.2 与 `ore_blotches_per_10k` 4.0–16.0；`Generated { elevation, fertility, rock_types, rock_noise_seeds, rock, roof, terrain, step_streams: [(u32,u32);3] }`；`map_seed(world_seed, tile) = hash_combine(stable_string_hash(world_seed), tile.wrapping_mul(397))`（`:154-156`）；`SEED_PART_ELEVATION=826_504_671`、`SEED_PART_ROCKS=1_182_952_823`、`SEED_PART_TERRAIN=262_606_459`（`:18-22`）；`ROCK_ELEVATION=0.7`、`MIN_ROOFED_CELLS_PER_GROUP=20`；`noise.rs` 自写 `Perlin/Displace/RotateY/ScaleBias/StretchX/Times` 模块以对齐原游戏 Perlin 采样；`to_map` 把层写入 `Map`（`terrain/buildings/set_natural_roof`）。`mapgen.rs` 是更简单的 `generate_test_map(TestMapPalette)` 供 `--showcase`；`boot.rs:253-287` 决定走哪条。
- 其它：`roof.rs` 屋顶持有 (`holds_roof/roof_holder_or_impassable/within_range_of_roof_holder/connected_to_roof_holder/blocking_plant`，`MAX_SUPPORT_DISTANCE = 6.9`，`roof.rs:14`)、`auto_roof_area`（房间格数 ≤26 region、≤320 格、不靠边、边界全为己方 roof holder 且 `allow_autoroof`）与 `room_signature`；`sim/collapse.rs` 屋顶塌落 `collapse_marked_roofs`；`sim/roofing.rs` `queue_changed_rooms/resolve_queued_roofs`、`roof_interval`。

### 4.2 房间与区域（`region.rs`、`sim.rs:3216-3224`、`sim/flooring.rs`、`sim/mining.rs`）

- `REGION_SIZE = 12`（`region.rs:22`）；`RegionType::{Normal, Portal(单格门), ImpassableFreeAir(不可走但不填满, 如水面)}`；`Normal|Portal` 为 `passable()`（`region.rs:33-46`）。
- 构建算法（`Regions::build`，`region.rs:152-175`）：(1) `expected_type(map, defs, grid, c)`（`:134-148`）：门→Portal；可走→Normal；建筑 `fill_percent > 0.99`→None（区域外）；否则 ImpassableFreeAir。(2) 以 `z→x` 扫描未分配的格作根，`generate`（`:241-309`）：块 = 根所在 12×12 对齐块；块内 BFS（`FILL_ORDER = [S, W, N, E]`，`region.rs:24-30`）收集同类型 4 连通格（Portal 只取自身一格）；计算 `extents`、`cell_count`；对每个格按 `north→south→east→west` 调 `sweep_link` 扫出相邻异类型的边段 `Span{root, north, len}`，用 `link_index: HashMap<Span, usize>` 去重，`Link{regions: [Option<RegionId>; 2]}` 记录两端（`region.rs:312-395`）。
- 聚合（`assign_rooms`，`region.rs:186-223`）：`room_of = flood(Normal|ImpassableFreeAir)`——**空气穿过水面/低障碍**，故水不隔断房间；`component_of = flood(passable)`——经门可连通；每个 Portal 自成一室（`room_of` 分配新编号）。`flood` 是对 region 链接图的 DFS。
- 查询：`region_at(c)`、`room_at(c)`、`room_of_region(id)`、`component_at(c)`、`connected(a,b)`（两格同连通分量，即“能开门就可达”）、`rooms() -> Vec<Vec<RegionId>>`（每室 region 列表，温度系统用）、`cells(id)`（按 extents 行列序过滤）、`random_cell(id, rng)`（最多 1000 次在 extents 随机抽样命中该 region，否则首格）、`try_find_random_cell_in_region(id, validator, rng)`（先 10 次随机、再整体 shuffle 线性找、末尾无论成败再抽一次 `random_cell` 对齐原游戏抽签数，`region.rs:500-519`）、`traverse(root, entry, processor, max_regions)`（带 `closed` 访问表与 `max_regions` 上限的 BFS，Portal 不计入 max_regions，`region.rs:442-475`）、`neighbors(id)`（按 link 序可重复）。
- **何时重建**：任何 walkability 变化→`refresh_path_grid` 比较后 `rebuild_regions`（§2.7）；全量重建代价 O(area + 链接) —— 250×250 ~62k 格，每次建房/挖矿触发一次 `[推断]` 是当前最高频的全局成本之一。

### 4.3 温度（`sim/temperature.rs`、`climate.rs`、`sim/lighting.rs`、`sim/power.rs:759-875`、`plant.rs`）

- 常量（`sim/temperature.rs:13-24`）：`EQUALIZE_INTERVAL=120`、`EQUALIZE_OFFSET=7`（每 120 tick 在 `(T-1)%120==7` 触发）；`WALL_EQUALIZE_FACTOR=0.00017`、`FRACTION_WALL_EQUALIZE_CELLS=0.2`、`THIN_ROOF_EQUALIZE_RATE=5e-5`、`NO_ROOF_EQUALIZE_RATE=0.0007`；门 `DOOR_EQUALIZE_INTERVAL_CLOSED=375` / `OPEN=34` / `RATE=1.0`。
- `RoomTemps { temps: Vec<f32>, cycle: Vec<usize>, data: Vec<RoomData>, roof_revision: Option<u64> }`（`sim/temperature.rs:27-47`）；`RoomData { cells, doorway, uses_outdoor, no_roof, thin_roof, equalize: Vec<Cell> }`。`uses_outdoor` = 房间任一格贴地图边 或 无顶格数 ≥ `ceil(cells*0.25)`（`:226-227`）。`regenerate_room_data` 每次 `roof_revision` 变化时重建，`equalize` 是“墙外两步远的他室/无室格”（`RegenerateEqualizeCells`，`:250-289`），且 **`self.rng.shuffle(&mut d.equalize)`**——重建会消耗随机流，所以 `data` 被存进存档（`RoomTemps` 的 `data` 有 `Serialize/Deserialize`，`sim/save.rs:79, 244-246`；`sim/temperature.rs:32-33` 注释：“saved, since rebuilding shuffles with the random stream”）。
- 每 120 tick `tick_room_temperatures`（`:294-328`）：`uses_outdoor` 室直接设为 `outdoor`；`doorway`（纯门室）跳过；否则 `t += thin + open + wall`：`thin = diff_adjusted(outdoor, t) * thin_roof * 5e-5 * 120`，`open = diff_adjusted(outdoor,t) * no_roof * 0.0007 * 120`，`wall = 每次取 ceil(n*0.2) 个 `equalize` 格（`cycle` 轮转）的温差均值 × `n_count * 120 * 0.00017 / cells`（`:333-350`）；`diff_adjusted(outdoor,t)`：`|d|<100 ? d : sign*100 + 5*(d-sign*100)`（超过 100°C 的温差放大 5 倍，`:49-57`）。`tick_door_temperatures`（`:354-374`）：门开着每 34 tick（自 hash 对齐）、关着每 375 tick hash 对齐时 `equalize_through(cell)`：取门四邻室的均值，门自身室 = 均值；周围室按 `RATE=1.0` 向均值移动且按最小缩放防过冲（`:379-432`）。
- `push_heat(c, energy)`（`:106-135`）：把 `energy / rooms.len() / cells` 加到所在室（无室则按 8 邻逐室累加），`uses_outdoor` 不收热，夹 `[-273.15, 1000.0]`。热量来源：`CompHeatPusher`（`sim/lighting.rs:121-158`：Normal 型每 60 tick hash 推 `heat_per_second`，Rare 型每 250 tick 推 `×4.1666665`）、工作台（`sim/cooking.rs:231-235`）、加热器/空调 `tick_temp_control`（`sim/power.rs:759-875`）。
- 室外温度 `climate.rs`：`outdoor_temperature(climate, latitude, abs_tick, local_day_percent) = tile_temperature + season_offset + sun_offset`；`season_offset = -amplitude * cos(TAU*(year_pct - 10/12))`（北半球最冷在第 11 个 1/12 中段）；`seasonal_amplitude(lat) = seasonal_variation(|sin(lat)|)`（0→3°C、0.1→4°C、1→28°C 线性插值）；`sun_offset = 7.0 * cos(TAU*(day_pct + 0.32))`（约 16:19 最热）；`local_day_percent` 用 `time_zone(longitude)=(longitude/15).round_ties_even()`；`CACHE_TICKS=60`（`sim.rs:687-703` 每 60 tick 刷新一次 `outdoor_temperature`）。近似：未加每日随机变化（3 层 Perlin ×7°C）与 game condition。
- `cell_temperature(c)`（`:72-77`）= 所在室温度或 `outdoor_temperature`；`remap_room_temps(old)` 在 `rebuild_regions` 时按新室所含格旧温度均值继承（`:186-211`）。
- 植物生长温度：`plant.rs:117-166` `fertility_factor/light_factor/temperature_factor/growth_season_now/resting(day_percent)`、`GrowthConditions`、`tick_long`（每 2000 tick 长一截）；`sun_glow(latitude, day_of_year, day_percent)`（`plant.rs:294`）给 `Map.sky_glow`；`sim.rs:732-734` 每 tick 设 `map.sky_glow`。

### 4.4 光照（`light.rs`、`sim/lighting.rs`、`map.rs:592`）

- `LightCell { rgb: [u8;3], overlit: bool }`（`light.rs:15-19`）；`light_grid(size, blocks, lights)` 对每个发光建筑 `flood` 一次 Dijkstra 距离泛洪（4 叉堆 `BinaryHeap<Reverse<(d,x,z)>>`，代价 cardinal=100 / diagonal=141，`limit = round_ties_even(radius*100)`，局部 `(2*reach+1)` 方阵；被 `blocks(c)`（`block_light` 建筑）挡；**对角不允许从两遮挡角之间挤过**（`corner = blockers[a] && blockers[b]`，`light.rs:117-126`）），亮度衰减 `SetGlowFromDist`：`a = 1 - cells/radius`，`b = 1/cells²`，`f = a + (b-a)*0.4`（`light.rs:82-95`）；多灯叠加时 `project` 到 8 位并按 `overlight_radius` 置 `overlit`（`:139-168`）；`lamp_glow = overlit ? 1.0 : min(0.5, max_channel/255 * 3.6)`（`:172-178`）。
- 触发与缓存：`refresh_light`（`sim/lighting.rs:88-114`）以 `map.structure_revision()` 为 key，变化才重算；`lit = (无 refuelable || fuel>0) && (无 power || s.power.on) && switch_on && !broken_down`；`Sim.light_key` 在燃料耗尽、电网变化、debug set fuel 时为 `None`（`sim/lighting.rs:41-43, 71`；`sim/power.rs:233, 507-509`）。
- `ground_glow = max(sky_glow * ... , lamp_glow)` 由 `Map::ground_glow(c)`（`map.rs:592`）合成，被 `MoveCosts` 的 `StatPart_Glow` 曲线（`sim.rs:321-334` 从 `StatDefs["MoveSpeed"].glow_part.curve` 读）与 `plant::light_factor` 使用。

### 4.5 电网（`sim/power.rs`、`map.rs StructurePower`）

- 常量（`sim/power.rs:19-29`）：`WATTS_TO_WATT_DAYS_PER_TICK = 1.666_666_7e-5`、`CONNECT_MAX_DIST = 6`、`MIN_STORED_ENERGY_TO_TURN_ON = 5.0`、`SELF_DISCHARGE_WATTS = 5.0`、`RARE_TICK = 250`、`RARE_SECONDS = 4.166_666_5`。
- `PowerGrid { nets: Vec<PowerNet>, pending: Vec<PowerAction>, children: BTreeMap<ItemId, Vec<ItemId>> }`；`PowerNet { transmitters, traders, batteries, cells }`；`PowerAction::{RegisterTransmitter(id, fp), DeregisterTransmitter(id, fp), RegisterConnector(id), DeregisterConnector(id)}`（`sim/power.rs:32-60`）。
- 生命周期：`power_spawned/power_despawned` 只往 `pending` 压延迟动作（`:70-134`）；每 tick 末尾 `update_power_nets`（`:175-234`）做**三趟**：先处理 deregister/销毁旧网，再对 transmitter 及四邻 `try_create_net_at`（`contiguous_transmitters` 边相邻 transmitter 分层 BFS + 注册 `traders/batteries` + `connect_all_connectors_to` 6 格内空闲 connector），第三趟处理 connector 的 `try_connect_to_any_net`/`disconnect`。`transmits_now` 对 `Building_PowerSwitch` 要求 `switch_on && !broken_down`（`:157-162`）。
- 每 tick `tick_power_nets`（`:502-511`）→ `power_net_tick(n)`（`:577-649`）：`gain = Σ on 状态 traders 的 energy_per_tick`；`stored = Σ 电池 stored`；若 `stored + gain >= -1e-7`：保留 `reserve = stored - 5.0`（有电池且 stored≥0.1 时）；若 `reserve+gain >= 0`：对“想开但没开（`!on && switch_on && !broken_down`）”的 traders 每 `interval = max(200 / wanting.len(), 30)` tick 随机启用 `k = max(round(wanting.len()*0.05), 1)` 个（抽 `rng.range(0, len)`，且 `gain+stored >= -(e+1e-7)` 才开，`self.rng` 被消耗）；最后 `change_stored_energy(batteries, gain)`。**若总能量不足**：每 20 tick 随机关闭 `5%`（至少 1 个）正在耗电的 trader（`:626-647`）。`change_stored_energy`（`:654-737`）：盈余时按 `rng.shuffle` 的电池顺序均摊（按 `can_accept = (max - stored)/eff` 最小者先充满，最多 10000 轮）；亏空时均分抽取（最多 11 轮循环）。`add_battery_energy` 效率损失 `stored += min(amount, (max-stored)/eff) * eff`。
- `tick_fuel`（`sim/lighting.rs:19-44`）：每 tick 对每个 `refuelable` 建筑扣 `consumption_rate / 60_000`（除非 `consume_fuel_only_when_used`、无油、`!switch_on` 或 broken_down）；`tick_temp_control`（`sim/power.rs:759-875`）处理加热器/空调（罕见 tick，每次搬 `energy * 250/60 / cells`）；`tick_breakdowns`（`:929-955`）随机故障；`tick_flick`（`:1165-1208`，`JobDriver_Flick`：走到开关，`FlickStage::Wait{ticks_left}` 后 `toggle_switch`）、`tick_fix`（`:1210-1241`，`FixBrokenDownBuilding`：带 `ComponentIndustrial` 修好）；`update_door_power`（`:517-553`）：通电门 `TicksToOpenNow = 45 / DoorOpenSpeed * (0.25 * poweredDoorOpenSpeedFactor)`、`close_delay = floor(110 * closeFactor)`。

### 4.6 健康（`health.rs`、`rimworld_defs/src/health.rs`、`sim.rs` 健康段、`sim/tending.rs`、`sim/mood.rs` 痛苦/温度）

- `Health`（`health.rs:55-61`）：`{ hediffs: Vec<Hediff>, downed: bool, dead: bool }`；`Hediff { def: DefId<HediffDef>, part: Option<usize>(BodyDef 部件下标), severity: f32, age_ticks: i64, comps: HediffComps }`；`HediffComps { initialized, severity_per_day, disappears_after: i64, tend_ticks_left: i32, tend_quality: f32 }`（`health.rs:27-53`）。**没有单一血条**——伤害是挂在身体部件上的 hediff；部件 HP 归零则 `destroy_part` 加 `MissingBodyPart` 并移除该部件及其子树的 hediff（`health.rs:728-749`）。
- `HealthView<'a>`（零拷贝查询视图，`health.rs:63-71`）实现的能力计算：`coverage_of_not_missing_natural_parts`（`:97-128`）、`summary_health_percent`（`× (1 - min(severity/(75*scale), 0.95))` 夹 0.05..1，`:136-145`）、`part_health`（max_health − 该部件 injuries，round_ties_even；不可破坏部件至少 1，`:193-208`）、`part_efficiency`（`Outside` 且非核心部件时 `inverse_lerp(0.1, 1.0, frac)`，`:213-227`）、`tag_efficiency(_with)`（标签部件效率均值，可带 best-part 权重，`:231-264`）、`limb_efficiency`（四肢核心×节段×指/趾加权，`:281-329`）、`pain_total`（stage pain_offset + injury severity×pain_per_severity/scale + fresh missing 的痛；再乘各 stage 的 `pain_factor`，夹 0..1，`:335-359`）、`bleed_rate(_total)`（未处理伤口 severity × bleed_rate × factor × 部件系数；90k tick 后自停，`bleed_rate_factor` 种族因子，`:387-419`）、`tendable_now/tend_priority`（`1.0 if life_threatening; max(bleed*1.5, 0.025 if heals with tend)`，`:430-461`）、`ticks_until_death_by_blood_loss = (1 - BloodLoss.severity)/bleed * 60_000`（`:476-487`）、`worker_level`/`capacity`/`capable_of`/`can_be_awake`（`Consciousness ≥ 0.3`，`:492-607`）、`should_be_downed`（pain_shock ≥ 阈值（默认 `0.8`）或不能清醒或不能移动，`:611-615`）、`should_be_dead`（达到 lethal_severity、`lethal_flesh` 能力丧失、核心部件效率 ≤ 0.0001、或总 injury severity ≥ `150 × health_scale`，`:620-642`）、`random_not_missing_part(depth, rng)`（按 `coverage_abs` 加权 `random_element_by_weight`，`:648-665`）。
- `apply_damage`（`health.rs:773-917`）：选部位（指定或随机）→ 护甲 `apply_armor`（护甲层反向遍历，先滚一次 `dmg*0.25` 的“衣物受击”抽签，被挡钝则切换 `Blunt` damage def）→ `ReduceDamageToPreserveOutsideParts`（Outside 非核心部件：若 `dmg >= hp`，按 `overkill_pct_to_destroy_part (lo,hi)` 计算 `over = (dmg-hp)/part_max`，`rng.chance(inverse_lerp(lo,hi,over))` 不过则 `dmg = hp-1`）→ `hediff_for` 选 def（`skin_covered && hediff_skin` / `solid && hediff_solid` / 默认 `hediff`）→ `add_injury`（`can_merge` 同 def 同部位累加 severity）→ `harm_all_layers_until_outside` 时对 Inside 部的父链补伤（≥1.0）。
- 每 60/600 tick hash 间隔的 `health_interval`（`sim.rs:1033-1110`）：`bleed_tick = is_hash_interval_tick_delta(t, id, 60, delta)`、`heal_tick = ...600`、`comp_tick = ...200`；`push_body_heat`（`sim.rs:1016-1031`，每 250 tick hash：体温向室温靠拢，再 `push_heat` 给房间）；`check_health_state`（`sim.rs:1164-1212`）用 `state_key()`（`health.rs:924-939`：每 hediff 的 def/part/stage/injury_severity bits/lethal 的向量）做脏检查，只在变化时重算 downed/dead 与 `move_capacity_factor`；变 downed 触发 `drop_carried/cleanup_job/drop_equipment/job=None/...`（§2.5）。`tend` 的 `TendGiver`/`tick_tend` 见 §2.6。`sim/mood.rs` 的 `ThoughtWorker_Pain/Cold/Hot` 等通过 `HealthView` 获取。
- 近似点：护甲/伤害传播/特殊 worker（Cut/Blunt 等）/永久伤/instant-kill protection 未做（`health.rs:768-771`）。

### 4.7 战斗（`combat.rs`、`sim/combat.rs`、`ranged.rs`、`sim/ranged.rs`、`hunt.rs`、`sim/hunting.rs`、`sim/predation.rs`）

- 近战：`melee_verbs(defs, race) -> Vec<MeleeVerb>`（race 的 tools × capacities × maneuvers，`combat.rs:26-49`）；`Attacker`（race/skills/health）计算 `damage_amount = power * group_efficiency * MeleeDamageFactor`、`cooldown_seconds = cooldown * MeleeCooldownFactor`、`initial_weight = dps * chance_factor`（`armor_penetration < 0` 时按 `dmg * 0.015`）、`final_weights` 三档（≥95% 最高 → 0.75 均分；≥25% → 0.25 均分；<25% → 0）；`hit_chance = MeleeHitChance`、`dodge_chance`（不能动=0）。`melee_swing_with`（`sim/combat.rs:148-239`）：`rng.chance(0.04)` 地形工具抽签 → `random_element_by_weight` → `target_immobile || surprise ? 1.0 : hit_chance` → 命中后 `target_immobile || surprise ? 0 : dodge` → 穿透 `verb.armor_penetration < 0 ? amount*0.015 : armor_penetration` → `damage_pawn_full(..., depth: Outside)` → `notify_damage_taken`（反击/逃跑）→ `stance_until = tick + cooldown`，`last_swings.push((id, swing))`（`take_swings()` 给前端/测试取）。`order_melee_attack` 设 forced 的 `AttackMelee{target}`。
- 远程：`ranged.rs`（883 行）把命中建模拆成纯函数：`Vec3`、`pawn_draw_pos(cell, id_number)`、`shot_distance`、`line_of_sight(m, start, end, skip_first)`（`ShotMap` trait 的 `in_bounds/can_see_over/cover_at` 实现于 `sim/ranged.rs:30-75` `SimShotMap`）、`find_shoot_line`、`covers`（掩体 `CoverInfo`）、`ShotReport { standard/ignoring_posture/pass_cover/total_estimate }`、`hit_report`（`TargetFacts`）、`gaussian/unit_vector2/miss_radius/miss_wild`（未命中落点）、`decide_shot`/`launch_destination/starting_ticks`（弹道）、`Projectile`（§2.6）。`Sim` 侧：`Stance/StanceKind`、`VerbState`、`tick_projectiles`（`sim.rs:860`）按 `ticks_to_impact` 递减、到点用 `flags` 决定命中谁（`HIT_INTENDED=1 / HIT_NON_TARGET_PAWNS=2 / HIT_NON_TARGET_WORLD=4`，`ranged.rs:17-19`）；`FRIENDLY_FIRE_FACTOR=0.4`。
- 狩猎与捕食：`hunt.rs`（`CastEnv/find_cast_position/flee_dest_animal/manhunter_on_damage_chance`，266 行）+ `sim/hunting.rs`（615 行）+ `sim/predation.rs`（480 行，`PredatorHunt` 跟随→咬食尸体→`Chew`）；`sim/wildlife.rs`（965 行：`AnimalCheckInterval=1213`、`BASE_ANIMAL_SPAWN_CHANCE=0.026955556`、`ANIMAL_SIGHT_RADIUS_SQ=900`、`WILD_FOOD_REGIONS=30`；`wild_animal_spawner_tick`、放牧 `tick_ingest_in_place`、`tick_exit_map`、`generate_wild_animals`、`desired_animal_density`）。`manhunter`（首次命中非殖民者偷袭 `surprise = first_hit && !is_colonist`）。

### 4.8 寻路（`path.rs`、`cell_finder.rs`）

- 成本模型：`MoveCosts::from_move_speed(ms)`：`per_tick = ms/60`，`cardinal = (1/per_tick).clamp(1, 450)`，`diagonal = (cardinal * 1.41421).clamp(1, 450)`（`path.rs:110-123`）；`search_cardinal/diagonal = round_half_even`；`step_cost(dir, cell_cost, urgency) = min(base + cell_cost, 450)` 再按 `Amble ×3 下限 60`、`Walk ×2 下限 50`、`Jog ×1`、`Sprint ×0.75 round_half_even`，最后 `max(1)`（`path.rs:142-156`）；`cost_paid_per_tick(total) = max(1.0, total / 450)`（`path.rs:164-166`）；`IMPASSABLE = 10_000`。
- `PathGrid { costs: Grid<u32>, full_buildings: Grid<bool> }`；`can_step(from, dir)`：目标可走；对角还要求两个正交侧格可走且非 full-fill 建筑（`path.rs:71-83`）。
- A* `search`（`path.rs:332-422`）：`nodes: Vec<Node{g, f: f32, h, parent, status: None|Open|Closed}>` 长度=面积（每次搜索 O(area) 初始化，无复用池）；`Frontier` 是**4 叉最小堆**（`(i-1)>>2` 父、子 `(i<<2)+1..+4`；上浮严格 `<`，下沉取首最小子节点且 `last.f <= best.f` 即止，`path.rs:217-264`）；邻居顺序固定 `[N, S, E, W, NE, SE, SW, NW]`（`SEARCH_NEIGHBORS`, `:268-277`）；启发式 `((dx+dz) - 0.58579004*min(dx,dz)) * 13.0 * strength`（`COLONIST_HEURISTIC_STRENGTH=1.0`，`:352-356`）；重开已关闭节点仅当 `g + reopen_margin < old_g`，`reopen_margin = ceil(card * 0.8)`（`:351, 408`）；`step = raw_cost(next) + (diag or card)`；`f = (g + h).max(0.0)`；跳过过期堆项（`status==Closed || f != nodes[ci].f`）。`find_path`（`:280-298`）与 `find_path_touch`（`:304-327`，终止条件 `chebyshev(target) <= 1 && allowed(c)`，启发式仍瞄准目标格）。`Path { cells: Vec<Cell>, cost: u32 }`；`PathError::{StartOutOfBounds, GoalOutOfBounds, GoalImpassable, NoPath}`。
- `cell_finder.rs` 是随机格子搜索工具集（复刻 `CellFinder` / `RCellFinder`）：`MapView { map, defs, grid, regions }` 及 `standable`；`try_find_random_reachable_nearby_cell`（取 radius 内可达 region，按格数加权随机挑 region 再随机格，`:52-87`）；`try_random_closewalk_cell_near`（`:90-105`）；`random_wander_dest_for`（≤35 次尝试×每次 ≤5 格，早期更严格，`:119-166`）；`colony_wander_root`（随机可到达的闲散殖民者，`:201-217`）；`spot_to_stand_during_job`（`RCellFinder.SpotToStandDuringJob`，30 次尝试逐步放宽半径/区域数，含“desperate”少检查模式，`:240-293`）；`random_region_near`（按大小加权，`:294-318`）；`IngestionSpotOrder { cardinals: [Cell;4], diagonals: [Cell;4] }` 持久化洗牌顺序与 `ingestion_place_spot`（`Toils_Ingest.TryFindAdjacentIngestionPlaceSpot`：6 次抽签洗牌 cardinal/diagonal 顺序，选第一个可走且无同 def 物品的相邻格，`:322-367`）。
- 复杂度：单次 `find_path` 最坏 O(area log area)（节点数=地图格数，堆操作常数），且每次调用零复用分配 `vec![Node; area]`；`can_reach`（`work.rs:211-233`）对每个候选最多 1+8 次 A*。`[推断]` 在 100×100 地图、3 殖民者下没问题；250×250 地图 + 20 殖民者高频工作扫描时，`try_issue_job` 的 `closest_thing_global(reachable=true)` 每个候选一次 A* 会是主要 CPU 热点（源码注释 `path.rs:332-422` 与 `work.rs:486-526` 的 region BFS 回退就是为此而起，但 30 region 回退后仍会对全图候选做 `can_reach`）。

---

## 5. 存档（serde / 版本）与随机数

### 5.1 存档格式与字段清单（`sim/save.rs`）

- 格式：`serde_json::to_string(&SaveGame)`——**纯 JSON、单文件、无压缩/无分块**；`SAVE_VERSION: u32 = 1`（`sim/save.rs:28`）；`LoadError::{Format(serde_json::Error), Version(u32), Defs}`（`:30-38`）。
- `SaveGame` 字段（`sim/save.rs:40-90`）：`version, defs_fingerprint, tick, map, pawns, next_pawn_id, rng, reservations, destinations, next_job_id, ingest_order, use_work_priorities, enroute, wander, default_update_rate, latitude, outdoor_temperature, wild, start_day_of_year(#[serde(default)]), climate(Option<Climate>, default), longitude(default), next_temperature_refresh(default), room_signatures: Vec<u64>(default, 存时排序), queued_roof_rooms(default), roof_collapse: Vec<Cell>(default), steady_cycle(default), steady_seed(default), room_temps: Option<RoomTemps>(default), corpses: Vec<(ItemId, PawnId)>(default), power: PowerGrid(default), research: ResearchState(default), projectiles: Vec<Projectile>(default), bills: BillStacks(default)`。
- **不存的重建类**：`path_grid`（`load` 里 `map.build_path_grid`）、`regions`（`Regions::build`）、`job_defs`（`JobDefs::resolve`）、`recipe_filters`、`stored_counts`（`load` 末尾 `update_resource_counts`，`sim/save.rs:252`）、`light`（`Map.light` 是 `#[serde(skip)]`）、`plant_index`（`map.reindex_plants`，`:208`）、`room_temps.data` 若 `roof_revision` 不符会重建。`corpses` 存成 `Vec` 因为 `BTreeMap` 在 JSON 里键必须是字符串（`ItemId` 不行）——这是一个实用细节（`sim/save.rs:81, 188, 247`）。
- **`defs_fingerprint`**（`sim/save.rs:92-124`）：FNV-1a 64 位，顺序喂入 16 张 Def 表（terrain, things, pawn_kinds, jobs, think_trees, needs, work_types, work_givers, stats, bodies, body_parts, hediffs, damages, capacities, maneuvers, biomes）的 `def_name` 加 `\0`；**不包含字段值**——同一组 defName 但内容不同（改了 XML 数值）会通过指纹检查；`DefId<T>` 序列化为表下标（`typed.rs:52-60`），因此**不能跨 Def 数据迁移**（`sim/save.rs:5-11` 注释坦承）。
- **版本迁移**：没有迁移框架；`load` 只接受 `version == SAVE_VERSION`，否则 `Version` 错误；新增字段靠 `#[serde(default)]` 兼容**旧档缺字段**（只对后加字段有效，且不会做语义迁移）。`inspect_save.rs` 可读 Ferrocolony 原游戏存档？——不，它是读 rim-rs 自己格式的 save（`Sim::load`）。
- `load` 的兼容补丁：`map.mine_designations.reverse()`（`:209-213`，模拟原游戏 `DesignationManager.ExposeData` 逆序加载，仅挖矿被验证）；`forget_unsaved_state()`（§1.10）。
- **读档后状态的一致性设计**：(1) 只存权威状态；(2) 派生在 `load` 重建；(3) 易失缓存在 `save` 时也清空，保证“存后继续=读后继续”；(4) 指纹拒绝不同 Def 数据。**缺口**：`DefId` 下标不按名重映射（Mod/版本变动即失效）；无 `SAVE_VERSION` 升级函数；`#[serde(default)]` 字段若语义变更是静默错值。`[推断]` 迁移到自研系统时，应改成“Def 引用按 defName/稳定 ID 序列化（或存 `(defName, table)`) + 版本号 + 显式迁移函数链”。

### 5.2 随机数（`rand.rs`）

- `Rand { seed: u32, iterations: u32, stack: Vec<(u32,u32)> }`（`rand.rs:29-35`）；`int()`：`murmur_hash(seed, iterations); iterations = iterations.wrapping_add(1)`（`:86-90`）；`murmur_hash` 是 MurmurHash3 32 位变体但带原游戏的额外流常数 `h ^= 0xA8F3_B65A`（`:11-27`）。`value()`：`(int as f64 + 2^31) / (2^32 - 1) as f32`（双精度中间量，两端可达，`:94-96`）；`bool() = value() < 0.5`；`range(min,max)`：`max<=min` 不抽；否则 `min + |int % width|`（有符号余数取绝对值，**宽度 1 仍抽一次**，`:106-112`）；`range_inclusive` 调 `range(min, max+1)`（`max+1` 会 wrapping）；`range_f32(min,max)`：`(u * (max-min) + min) as f32` 以 f64 求值（`:125-131`）；`chance(p)`：`p<=0` false、`p>=1` true（不抽）、否则 `value() < p`（`:134-142`）；`shuffle(list)` 降序 Fisher-Yates 共 n-1 次抽签（`:145-152`）；`mtb_event_occurs(mtb, unit, check_ticks)`（§1.6，`:158-186`）；`push_state/push_state_seeded/pop_state`（`:64-83`）；`value_seeded(seed: i32) -> f32`（`:50-52`，用于 `malnutrition_per_interval(id_number ^ 0x0026_EF7A)`，`health.rs:954-957`）。`Reservoir<T>`（`:196-229`）：`TryRandomElementByWeight` 的惰性加权蓄水池——第一个正权重项不抽签直接选中；之后每项（含 0 权重）都 `range_f32(0, total+weight) >= total` 才替换；`offer` 顺序敏感。
- **抽签次数即语义**：`rand.rs:3-8` 注释“Helpers consume draws exactly as the game's do (including the cases that consume none), so a caller that draws in the game's order sees the game's numbers”；测试 `rand.rs:239-375` 用原游戏记录值验证。`[归纳]` 这是把 RNG 当作“可观测行为规格”而非实现细节来复刻：只要所有调用顺序一致，`(seed, iterations)` 就与原游戏完全同步，使逐 tick 对拍成为可能。代价是任何遗漏一个“看似无害”的 `rng.chance(0.04)`（如 `sim/combat.rs:178` 的地形工具抽签）都会导致之后全部随机结果错位——所以源码里保留了若干“抽了但不用”的调用。
- `hash::hash_offset(id)`/`is_hash_interval_tick`（`hash.rs:8-40`）不消耗 `Rand` 流，是独立的错峰散列；`hash_combine_int` 按 64 位算中间和再截断（注释：原游戏 `int + uint` 提升，`hash.rs:6-13`）。
- 种子来源：`Sim::with_seed(defs, map, seed as u32)`（`sim.rs:257-274`）；`boot.rs:295` 用 `args.seed`；`native_mapgen` 用 `map_seed(world_seed, tile)` 派生各 `GenStep` 的种子流（`native_mapgen.rs:154-156`、`step_streams`）；`sim.rs:341` `with_room_signatures` 初始化 `room_temps`。

---

## 6. 关键数据结构字段表、可迁移设计、避坑清单

### 6.1 关键数据结构字段表（字段 / 类型 / 语义 / 容器与原因）

**表 A：`Pawn`（`crates/rimworld_sim/src/pawn.rs:44-176`，按职责分组；仅列本专项关注字段）**

| 字段 | 类型 | 语义 | 容器/布局与原因 |
|---|---|---|---|
| `id` | `PawnId(u32)` | 单调递增身份（`next_pawn_id`），无回收 | 值类型 Newtype，在 `Vec<Pawn>` 中做线性查找 |
| `position` | `Cell{i32,i32}` | 权威格坐标（当前/正在离开的格） | `Copy`，8 字节 |
| `step` | `Option<Step{to, cost_left, cost_total}>` | 当前步的代价余量（`visual_position` 线性插值） | `Option<Copy>` |
| `path` | `VecDeque<Cell>` | 剩余路径（不含当前步目标？包含 `step.to` 之后） | `VecDeque` 前端 pop 高效 |
| `destination` | `Option<Cell>` | 当前移动终点（寻路失败重寻用） | |
| `job` | `Option<Job>` | 当前任务（纯数据，可序列化） | `Option<enum>`，~大变体 |
| `job_id` | `u64` | 当前 job 身份（预留键） | 每次 `start_job` 自增 |
| `think_tree` | `Option<DefId<ThinkTreeDef>>` | 种族 `thinkTreeMain` 解析结果 | `DefId` 句柄 |
| `think_trail` | `Vec<String>` | 上次思考成功路径（覆盖判定/调试） | 小 Vec |
| `next_idle_is_wait` | `bool` | 闲逛/等待交替位 | |
| `target_queue`/`target_queue_b`/`count_queue`/`placed_things` | `Vec<ItemId>` / `Vec<(ItemId,u32)>` | `targetQueueA/B`、`countQueue`、`placedThings` | 随 `job` 进存档 |
| `needs` | `Needs{list: Vec<Need>, rates, rest_ticks_at_zero, joy: JoyState}` | Food/Rest/Joy（按 `listPriority` 排序） | 小 Vec；`JoyState` 含 `BTreeMap<String,f32>` tolerances、`BTreeSet` bored（名字序确定） |
| `health` | `Health{hediffs, downed, dead}` | hediff 列表与状态 | `Vec<Hediff>` |
| `timetable` | `Option<Vec<TimeAssignment>>` | 24 小时时间表（`None`=默认） | |
| `work` | `Option<WorkSettings>` | 工作优先级表（仅殖民者） | `Vec<i32>` 按 work type 696 下标 |
| `mind` | `MindState{breaker, mental_state, think_data: BTreeMap<i32,i64>}` | 精神崩溃器、精神态、节点冷却 | `BTreeMap` 键序确定 |
| `mood` | `Option<MoodState>` | 心情与记忆（仅 humanlike） | `Vec<Memory>`（加入序）+ 缓存 `#[serde(skip)]` |
| `mood`…`stance`/`equipment`/`drafted` | `Option<Stance>`/`Option<Equipped>`/`bool` | 战斗态 | 见 §4.7 |
| `update_rate` / `tick_delta` | `u32` / `u32` | 相机 LOD 更新率 ∈[1,15] 与累计计数 | 每帧可能被前端写 |
| `id_number` | `i32` | 哈希错峰用（原游戏 `thingIDNumber`） | 新 pawn = `id.0` |
| `asleep`/`downed`/`dead`/`carried_by`/`carried_pawn`/`carried` | bool/Option | 生命与搬运态 | |

**表 B：`ThinkNodeSpec` / `ThinkTreeDef` / `ThinkContext` / `ThinkResult`（`rimworld_defs/src/think.rs:14-89`；`rimworld_sim/src/think.rs:162-219`）**

| 结构 | 字段 | 类型 | 语义 / 备注 |
|---|---|---|---|
| `ThinkNodeSpec` | `class` | `String` | C# 类名字符串，`eval_inner` 按它 match |
| | `sub_nodes` | `Vec<ThinkNodeSpec>` | 子节点（仅 `<li>`） |
| | `params` | `XmlNode` | 去 `<subNodes>` 的原节点，`param(name)=child_text` |
| | `save_key` | `i32` | `hash_combine(stable_string_hash(treeDefName), preorder_idx)`，`ChancePerHour` 冷却键 |
| `ThinkTreeDef` | `def_name`/`root: Option<ThinkNodeSpec>`/`insert_tag: Option<String>`/`insert_priority: f32` | — | `SubtreesByTag` 按 tag 过滤、按 priority 降序 |
| `ThinkContext<'a>` | `defs, pawn: PawnFacts, map, grid, job_defs, default_wander, claimant, reservations, destinations, regions, colonists: &[Cell], ingest_order: &mut IngestionSpotOrder, work: Option<&GiverLists>, tick, job_queue_out: Vec<ItemId>, rng: &mut Rand, unsupported: BTreeSet<String>, next_idle_is_wait_out: Option<bool>, construction: Option<ConstructionEnv>, beds: Option<BedEnv>, room_temperatures: &[f32], abs_tick: i64, think_data: BTreeMap<i32,i64>` | — | 决策所需全部只读快照 + 少量输出 |
| `ThinkResult` | `job, tag, trail, next_idle_is_wait, queue` | — | 单次 `think` 的产物 |

**表 C：`WorkSettings`/`GiverLists`/`Reservation`/`Destination`（`work.rs`、`reservation.rs`）**

| 结构 | 字段 | 类型 | 语义 |
|---|---|---|---|
| `WorkSettings` | `priorities` | `Vec<i32>` | 索引=work type 下标；0 关，1 最高…4 最低 |
| `GiverLists` | `normal`/`emergency` | `Vec<DefId<WorkGiverDef>>` | 有序 giver 列表 |
| `Reservation` | `claimant`/`job`/`target`/`max_pawns`/`stack_count` | — | `Target ∈ {Item, Cell, Ceiling, Floor, Pawn}`；`STACK_ALL=-1` |
| `Destination` | `cell`/`pawn`/`job: Option<JobId>`/`obsolete: bool` | — | 行“活得比 job 久” |
| `Enroute` | `container`/`pawn`/`def`/`count` | — | 在途材料追踪 |

**表 D：环境/战斗核心结构（各模块）**

| 结构 | 关键字段 | 锚点 |
|---|---|---|
| `Map` | `terrain/buildings/building_stuff/home/plant_grid/growing_at: Grid<...>`；`items/constructibles/doors/structures/plants/growing/mined: Vec`；`roofs/natural_roofs/build_roof/under_terrain/light: Option<Grid>`；各 designations `Vec` | `map.rs:333-437` |
| `RoomTemps` | `temps: Vec<f32>`、`cycle: Vec<usize>`、`data: Vec<RoomData>`、`roof_revision` | `sim/temperature.rs:27-47` |
| `PowerGrid`/`PowerNet`/`PowerAction` | `nets/pending/children`；`transmitters/traders/batteries/cells` | `sim/power.rs:32-60` |
| `Health`/`Hediff`/`HediffComps` | `hediffs/downed/dead`；`def/part/severity/age_ticks/comps` | `health.rs:27-61` |
| `Stance`/`VerbState`/`Projectile` | `kind/ticks_left/target/...`；`bursting/burst_shots_left/ticks_to_next_burst_shot/target/last_shot_tick/can_hit_non_target_pawns`；`origin/destination/ticks_to_impact/lifetime/used/flags/launcher/...` | `ranged.rs:602-686` |
| `Regions` | `grid: Grid<Option<RegionId>>`, `regions: Vec<Region>`, `links: Vec<Link>`, `room_of`, `component_of` | `region.rs:118-129` |
| `PathGrid` | `costs: Grid<u32>`, `full_buildings: Grid<bool>` | `path.rs:26-30` |
| `Rand` | `seed: u32`, `iterations: u32`, `stack: Vec<(u32,u32)>` | `rand.rs:29-35` |
| `SaveGame` | 见 §5.1 | `sim/save.rs:40-90` |

### 6.2 关键常量与参数表（调度/AI 相关）

| 常量 | 值 | 位置 | 语义 |
|---|---|---|---|
| `TICKS_PER_SECOND / HOUR / DAY` | 60 / 2_500 / 60_000 | `sim.rs:82-84` | 时间基 |
| `START_HOUR` | 6 | `sim.rs:88` | tick0 的钟点（近似） |
| `MAX_DEPTH` | 64 | `think.rs:42` | ThinkTree 递归深度上限 |
| `IDLE_ERROR_WAIT_TICKS` | 100 | `think.rs:45` | IdleError 等待（近似） |
| `SAFE_TEMPERATURE_WAIT_TICKS` | 500 | `think.rs:578` | 安全温度原地等待 |
| `GET_FOOD_PRIORITY` | 9.5 | `food.rs:20` | 饿时的 PrioritySorter 权重 |
| `GET_REST_PRIORITY` | 8.0 | `rest.rs:16` | 想睡时的权重 |
| Work 权重 | Work 9.0 / Anything 5.5 / Sleep 3.0 / Joy·Meditate 2.0 | `work.rs:177-187` | 按时间表 |
| Joy 权重 | Anything(<0.35)=6.0 / Joy(<0.95)=7.0 / Sleep(<0.95)=2.0 | `recreation.rs:52-65` | |
| `MAX_PRIORITY / DEFAULT_PRIORITY / INITIAL_ACTIVE_WORKS` | 4 / 3 / 6 | `work.rs:23-28` | 工作优先级表 |
| `GLOBAL_INITIAL_DIST_SQ` / `REACHABLE_RADIUS` / `UNREACHABLE_RADIUS` / `CELL_INITIAL_DIST_SQ` | 2.147_483_6e9 / 9999.0 / 99999.0 / 99999.0 | `work.rs:29-35` | 工作搜索半径 |
| `MAX_REGIONS_BEFORE_GLOBAL` | 30 | `work.rs:425` | region BFS 上限后回退全图 |
| `PATH_START_LATENCY_TICKS` / `PATH_RECHECK_INTERVAL_TICKS` | 2 / 30 | `sim.rs:93-95` | 路径请求延迟与重检 |
| `JOB_OVERRIDE_CHECK_TICKS` | 211 | `sim.rs:98` | 躺醒重想间隔（hash 对齐） |
| `PATHER_ERROR_WAIT_TICKS` | 250 | `sim.rs:109` | 寻路错误后的等待 |
| `MAX_FOOD_RESERVERS` | 10 | `sim.rs:111` | 一个食物堆最多共享预留者 |
| `NEED_INTERVAL_TICKS` | 150 | `needs.rs:13` | 需求结算间隔（hash 对齐） |
| `BODY_HEAT_INTERVAL` | 250 | `sim.rs:90` | 体温推送间隔 |
| `MIN_HAUL_TICKS` | 30 | `haul.rs:23` | 搬运放置前最小延迟 |
| `MAX_ITEMS_IN_CELL` | 1 | `haul.rs:19` | 每格最多 1 个普通堆 |
| `SAMPLE_FRACTION` | (0.005, 0.018) | `haul.rs:25` | 存储搜索随机提前终止比例 |
| `REGION_SIZE` | 12 | `region.rs:22` | 区域块边长 |
| `IMPASSABLE` / `MAX_MOVE_TICKS` / `DIAGONAL_FACTOR` / `HEURISTIC_CELL_COST` / `COLONIST_HEURISTIC_STRENGTH` | 10_000 / 450 / 1.41421 / 13.0 / 1.0 | `path.rs:14-22` | 寻路成本 |
| `FRAME_DELIVERY_RESERVERS` / `BUILD_TOIL_TICKS` / `WORK_PER_SPEED_TICK` | 5 / 5000 / 1.7 | `sim/construction.rs:20-25` | 建造 |
| `RECHECK_FAILED_BILL_TICKS` / `RESOURCE_COUNT_INTERVAL` / `COLLECT_NEXT_MAX_DIST_SQ` | (500,600) / 204 / 64 | `cook.rs:19`；`sim/cooking.rs:24-26` | 账单 |
| `RESEARCH_TOIL_TICKS` / `RESEARCH_POINTS_PER_SPEED` / `RESEARCH_XP_PER_TICK` | 4000 / 0.00825 / 0.1 | `research.rs:14-18` | 研究 |
| `MINING_JOB_TICKS` / `HARVEST_QUEUE_CELLS` / `HARVEST_QUEUE_WORK` | 20_000 / 40 / 2400.0 | `mine.rs:16`；`farm.rs:17-19` | 采集 |
| `HUNT_TIMEOUT_TICKS` / `EXECUTION_TICKS` / `IMPACT_CLAMOR_RADIUS` | 5000 / 180 / 12.0 | `sim/hunting.rs:20-24` | 狩猎 |
| `ANIMAL_CHECK_INTERVAL` / `BASE_ANIMAL_SPAWN_CHANCE` / `ANIMAL_SIGHT_RADIUS_SQ` / `WILD_FOOD_REGIONS` | 1213 / 0.026955556 / 900 / 30 | `sim/wildlife.rs:16-22` | 野生动物 |
| `EQUALIZE_INTERVAL/OFFSET`、`WALL_EQUALIZE_FACTOR`、`FRACTION_WALL_EQUALIZE_CELLS`、`THIN/NO_ROOF_EQUALIZE_RATE`、`DOOR_EQUALIZE_INTERVAL_CLOSED/OPEN` | 120/7、0.00017、0.2、5e-5/0.0007、375/34 | `sim/temperature.rs:13-24` | 房间温度 |
| `CONNECT_MAX_DIST` / `MIN_STORED_ENERGY_TO_TURN_ON` / `SELF_DISCHARGE_WATTS` / `WATTS_TO_WATT_DAYS_PER_TICK` / `RARE_TICK` | 6 / 5.0 / 5.0 / 1.666_666_7e-5 / 250 | `sim/power.rs:19-29` | 电网 |
| `OFFSCREEN_UPDATE_RATE` / `SIZE_RANGE_MIN/MAX` | 15 / 11.0 / 60.0 | `rimworld_sim/src/camera.rs:13-16` | 相机 LOD |
| `DOOR_CLOSE_DELAY_TICKS` / `DOOR_TOUCH_MEMORY_TICKS` | 110 / 120 | `map.rs:161-163` | 门 |
| `FALL_ASLEEP_MAX_LEVEL` / `WAKE_THRESHOLD` / `REST_EXHAUSTED/VERY_TIRED/TIRED` | 0.75 / 1.0 / 0.01/0.14/0.28 | `needs.rs:21-27` | 睡眠阈值 |
| `INITIAL_MOOD` / `MIN_TICKS_BELOW_TO_BREAK` / `BREAK_COOLDOWN_TICKS` / `GAME_START_NO_JOY_TICKS` / `GAME_START_NO_IDLE_JOY_TICKS` | 0.5 / 2000 / 15_000 / 5000 / 60_000 | `mood.rs:15,568-570`；`recreation.rs:18-21` | 心情/娱乐 |
| `LETHAL_DAMAGE_PER_HEALTH_SCALE` / `AWAKE_CONSCIOUSNESS` / `DEFAULT_PAIN_SHOCK_THRESHOLD` / `BLEED_STOP_BASE_TICKS` / `FRESH_MISSING_TICKS` | 150.0 / 0.3 / 0.8 / 90_000 / 90_000 | `health.rs:17-25` | 健康 |
| `CLOSEST_TOUCH_MAX_PATH_COST` | 30 | `food.rs:24` | 进食接近方式判定 |
| `GAME_STARTING_ROOT_SIZE` / `DRAG_THRESHOLD` / `KEY_PAN_SPEED` | 24.0 / 6.0 / 700.0 | `rimworld_app/src/camera.rs:17-34` | 相机 UI |
| `CELL_SIZE` | 32.0 | `rimworld_app/src/view.rs:18` | 1 格=32 世界单位 |

### 6.3 可迁移到自研 WorldBox-like 的 AI / 调度设计（对照表）

| 设计点 | rim-rs 做法 | 自研建议（该做什么） | 不要照抄 / 代价 |
|---|---|---|---|
| **决策与执行分离** | XML 行为树产出纯数据 `Job`；driver 按 `JobKind` 阶段枚举执行；`JobEvent` 回报 | 采用“决策树（数据驱动）× 任务对象（纯数据可序列化）× 阶段机执行器”的三层；Job 不持有对实体的可变引用，只持有 ID/格坐标 | rim-rs 的 `JobKind` 34 变体集中在一个枚举、35 个 `sim/*.rs` 的 `tick_job` 顺序链——实体/工作类型上千时会变成维护瓶颈；[推断] 应改为“Driver 注册表 + `JobKindId → fn` 分桶”或 Bevy 组件驱动 |
| **数据驱动 AI 节点** | `ThinkNodeSpec` 泛型树 + `eval_inner` 字符串 `match` + `is_supported` + `support_stats` 体检 | 保留“中心 match + 未实现→降级 None + 启动覆盖率报告”；节点参数从数据读 | 用 C# 类名当键依赖原游戏 XML；自研应定义自己的稳定节点类型枚举（字符串仅作存档兼容） |
| **优先级公式** | `naturalPriority + (4 - priority) * 100_000`（f32）；emergency 列表阈值分流 | 用“整数主优先级 + 次优先级”两段 key，避免浮点大数（`f32` 在 100_000×4 时仍精确，但可读性差） | 别把分数塞进 f32 |
| **无中央队列的声明式互斥** | `ReservationManager`（普通物品/格/Pawn/层）+ `DestinationManager`（站位，行比 job 活得久）+ `EnrouteManager`（在途量） | 采用“目标级互斥行 + 站位占位行 + 在途清单”三件套；所有行带 `(owner, job_id)`，job 结束按 `(owner, job_id)` 精确释放；数值可共享用 `(max_pawns, stack_count)` | 线性 `Vec` 扫描行：O(rows)；上百 pawn 时行数上千，查找应换 `HashMap<Target, SmallVec<Row>>` + 按 `(pawn,job)` 索引 |
| **优先级抢占** | 仅玩家强制可抢占（`release_others_on` → 清目标 → `end_job(other)`）；自发覆盖仅躺醒 211 tick 检查 | 保留“玩家命令 > AI 自发”的不对称；若需要“紧急工作抢人”，实现显式的 `Preempt { reason, target }` 事件而不是靠扫描 | 没有全局优先级队列 → 不能实现“全村最紧急的活优先派最闲的人”这类全局最优；WorldBox 式多 agent 若需要负载均衡，应加中心调度器或“租约（lease）”机制 |
| **哈希错峰 + 关注度 LOD** | `hash_offset(id)` 决定周期任务相位；相机视野内 update_rate=zoom+1、视野外 15 | 直接照抄；用“实体 id 的 hash 偏移”打散周期，用“是否可见/关注距离”调 interval 的 `delta`（但注意：LOD 改变模拟结果——若要确定性复放，必须固定 update_rate 或把相机状态纳入存档） | 相机依赖的 update_rate 让“带渲染运行”不可复现；要么离线模拟不做 LOD，要么把每个实体的 rate 入档 |
| **冷却/概率门** | `ChancePerHour` 用 `(entity_id, node_key, hour)` 派生独立种子流，冷却只存 last_try_tick；`mtb_event_occurs` 带 `<1e-4` 放缩保护 | 对低频事件全部用 `derive_seed(entity, feature, time_bucket)`；冷却字段只存一个小整数 | 主随机流顺序敏感；不要把 `rng` 到处传导致系统间耦合（rim-rs 正是为此不得不全量复刻抽签次数） |
| **寻路** | 8 向 A*，4 叉堆固定 sift、固定邻居序、octile 系数、重开余量；`find_path_touch` 用于触摸交互 | 保留“固定邻居序 + 固定 tie-break”以获得确定性；用平坦数组 `Vec<Node>` 以格索引；自研应引入节点复用池/开放集上限/分层或 JPS 优化 | 每次搜索 O(area) 分配；`can_reach` 对每候选一次 A*；`close` 检查无上限；大地图需换 |
| **工作扫描** | 全局扫描 + region BFS 30 上限回退；两阶段 `has_job`/`job_on`；`priorityInType` 断点 | 保留“候选预筛（region/空间索引）+ 两阶段验证 + 同优先级别降级”的结构；把 `ItemId` 集合改为空间索引/区域倒排 | `closest_thing_global` 对每个候选调 A* `can_reach`；`haulables()` 每次重建全图列表；[推断] 成百上千物品时是 O(N²) 级别风险 |
| **睡眠/工作/娱乐三表** | 时间表（24 小时 `TimeAssignment`）→ `assignment_for` → 各类 giver 的 priority 数值权重 | 保留“时间表影响权重而非硬开关”（`work_priority` 按时间表返回 2.0–9.0）；用单一 `priority(pawn, giver)` 函数 | 数值硬编码在 `work_priority`/`get_rest_priority` 里，非数据驱动；自研应进 Def/TOML |
| **商品化 job 设计** | 模式 A/B/C/D（§2.6） | 新 job 先套模式：到点工作型 / 取放运型 / 到达即做型 / 队列循环型；用 `Extract/Goto/…` 阶段枚举 + 一个 `tick_xxx(pawn, world) -> Event` 纯函数 | 35 个 `sim/*.rs` 与 `sim.rs` 大 `match` 分散了目标有效性检查；建议用一个 `JobSpec` 表（阶段→动作/失败条件）或 Bevy 组件 tick |
| **存档** | 纯 JSON、版本号、Def 指纹、只存权威状态、`forget_unsaved_state` | 照搬“权威状态 + 派生重建 + 存读一致清缓存”；把 Def 引用改为 `defName`/稳定 ID（避免下标）并写迁移函数链 | `DefId` 下标 + 无迁移；JSON 无压缩；大世界（万级实体）需二进制/分块/增量 |
| **RNG** | counter-based MurmurHash3 `(seed, iterations)`；抽签次数即语义；`Reservoir` | 采用 counter-based PRNG（可派生、可复现、可并行）；把“事件概率”封装为 `chance(p)`、`mtb(mtb, unit, delta)` 且**守卫路径不抽签** | 为对齐原游戏而保留“抽了不用”的调用是反例；自研只需保证自己版本内抽签序列稳定，不要模仿无意义消费 |
| **测试设施** | headless 单测 + real_*（真实数据）+ differential_*（录 trace 对拍）+ `--play` 脚本回放 | 从第一天就建“确定性 trace 对拍”框架：记录 `(tick, 关键状态)` 并回放断言；再加 UI 脚本回放 | trace 不入库导致 CI 里 95 个 differential 测试在无本地数据时静默 skip——自研应把 fixture 以最小化、脱敏合成数据入库以保证 CI 覆盖 |
| **Bevy ECS 使用** | Sim 整体作 `Resource`；FixedUpdate 驱 tick；渲染影子实体；自绘 UI 池；SystemSet 排序 | 若用 Bevy：`FixedUpdate` + `Time::<Fixed>` + 资源边界非常稳；输入做“意图资源+单应用器”；UI 若坚持自绘用对象池；系统顺序用 `SystemSet::chain` 显式声明 | 不用 Bevy Event/States 而全靠 Resource：在单窗口原型可行，多场景（世界地图↔殖民地、菜单↔游戏）时需要 `States`/`OnEnter`；ECS 实体每帧全扫无变更短路；`Sim` 单资源使模拟无法并行 |

### 6.4 避坑清单（每条带证据锚点与触发条件）

1. **`DefId<T>` 是表下标，不是稳定 ID**——存档/网络/Mod 都会失效。证据：`typed.rs:52-60`（`serialize_u32(index)`）、`sim/save.rs:8-10`（注释坦承不能跨 Def 数据）、`sim/save.rs:92-124`（指纹只含 defName 不含字段值）。触发条件：换 RimWorld 版本/装 Mod/改 XML 后读旧档。对策：按名（或稳定 hash）序列化 + 迁移表。
2. **相机依赖的 `update_rate` 破坏“带渲染运行”的可复现性**——`view.rs:154-182` 每帧按窗口/相机写 `Sim.pawns[i].update_rate`；`interval_part` 用 `rate` 决定 `delta`（`sim.rs:1360-1365`）。同一存档在不同窗口大小/缩放下继续跑，Tick 间隔不同、结果不同。触发条件：改变窗口/缩放/相机移动。对策：把 LOD 开关与每个实体的 rate 入档，或模拟层不读相机。
3. **`HashMap` 迭代序 + `rng` 顺序敏感**——`[推断]` 需持续审计：`try_issue_job` 的 giver 遍历顺序、`haulables()` 在 `should_skip` 与 `potential_things` 中调用两次、`closest_thing_reachable` 的 `HashMap<region, Vec<ItemId>>`（值序=set 顺序，安全），但任何新增的 `HashMap.iter()` 写入输出都会引入平台相关的非确定性（Rust `HashMap` 默认 `RandomState` 每次运行种子不同！）。源码里我看到的 `HashMap` 典型用法是 `link_index`（只做 entry 查找）与 `by_region`（只按 key 取，不迭代），但如果自研模仿时把 `HashMap` 用于输出遍历，就会出 bug——**自研一律用 `BTreeMap` 或 `Vec` 保序，或在测试用 `FxHashMap`/固定 hasher**。
4. **线性扫描与每次 A* 的可扩展性悬崖**——`sim.rs:469-485`（`pawn(id)`/`pawn_at` 线性）、`reservation.rs:97-120`（预留行线性扫）、`work.rs:383-421` + `211-233`（每个候选 `can_reach` 一次 `find_path`，每路径 `vec![Node; area]` 分配，`path.rs:358-368`）、`sim.rs:3202-3214`（每次地形/物品变化全量重算 `PathGrid`）、`sim.rs:3475-3686`（每次思考重建十余个候选 `Vec`：`rescue_candidates/feed_candidates/tend_candidates/research_benches/table_infos/...`）。触发条件：地图 ≥250×250 且殖民者/物品 ≥几十~上百。对策：空间哈希、按格索引的 item 列表、预留索引、`Region` 增量更新、路径缓存/复用、候选按需惰性计算。
5. **未建模系统导致随机流与原游戏错位（以及由此带来的“看起来无意义”抽签）**——`docs/status.md:72`、`needs.rs:455-458`（注释承认共享流位置不同）、`sim/combat.rs:178`（`let _terrain = self.rng.chance(0.04)`）。不要以为随机结果能 1:1 匹配原游戏；自研不要继承这种心智负担。
6. **`COMPATIBILITY TODO` 密度 308 处**——`rimworld_sim/src` 274 处；意味着大量规则是近似（如 `JobGiver_IdleError` 100 tick（`think.rs:45`）、无天气/每日随机温差（`climate.rs:62-63`）、`mood` 只支持 `Wander_Sad` 一种精神态（`sim/mood.rs:22-24`）、`faction` 只分殖民者/非殖民者（`think.rs:669-672`）、`work_type_disabled` 恒 false（`sim/work_settings.rs:60-63`）。**更进一步，注释与代码会出现陈旧漂移**：`sim/construction.rs:542-543` 仍写“construction XP (0.25 × delta) is not learned”，但同函数 `:566-569` 已经 `self.learn(i, "Construction", 0.25 * delta as f32)`；因此不能只靠 grep `COMPATIBILITY TODO` 判断实现现状，必须读代码。自研若引用其数值需重新核对原游戏。
7. **未用 `Event`/`States` 的架构上限**——单 `SimState` Resource + `Update` 系统树对单窗口原型够用；`[推断]` 加入主菜单/世界地图/多殖民地/网络同步时，全部状态挤在一个 `Sim` 里会使存档粒度与系统依赖爆炸（`Sim` 60+ 字段、`sim.rs` 4258 行已可见端倪）。
8. **`think_data` 的键是近似 `save_key`**——`rimworld_defs/src/think.rs:23-25` 自述与原游戏 `UniqueSaveKey` 不同；若自研要兼容原游戏存档（不适用）或做跨版本迁移，需另起稳定键。
9. **`#[serde(default)]` 不是迁移**——`sim/save.rs:60-89` 大量新增字段只靠 default 补旧档；字段语义变化（如单位、枚举新增变体）时旧档会被静默错解；`SAVE_VERSION` 从未升过（恒 1）。对策见 §6.3 存档行。
10. **`PrioritySorter` 对包装节点给 0 优先级**——`think.rs:645-662` 只识别 4 个类名；若数据里 `PrioritySorter` 直接包了 `Conditional*`/`Tagger`/`Subtree`，它们在 `PrioritySorter` 下永远不被求值（测试树 `think.rs:1299-1301` 把 `JobGiver_Work` 直接挂上）。触发条件：新增/修改树结构时。对策：若自研采用类似设计，让 `priority()` 可递归穿透装饰器，或在加载时校验树形并告警（rim-rs 仅通过 `support_stats` 统计类名是否支持，不检查“可被排序器选中”的语义）。
11. **`WorkGiver` 扫描期间消耗共享随机流**——`WorkContext.rng: RefCell<&mut Rand>`（`work.rs:196`）允许 `should_skip/potential_things/job_on_thing` 抽签（`haul.rs:188-193` 的 `range_f32`；`HaulGeneral` 注释 `haul.rs:319-322` “成功选择会搜索两次 storage”）；`work_order_options` 用克隆/恢复 `self.rng` 来避免浮菜单查询扰动（`sim/orders.rs:102-107`）。自研应把“查询（预览/浮菜单）”与“提交（真实决策）”的 RNG 流隔离（例如给查询用独立派生子流），不要依赖全局 `clone/restore`。
12. **`Sim::tick` 中 `sim.rs:739-859` 的 pawn 循环内多次 `self.` 借用与克隆 `defs: Arc`**——`[推断]` 为绕 Rust 借用检查，部分路径 `self.defs.clone()`（Arc 克隆，如 `sim/combat.rs:149`、`sim/cooking.rs:215`、`sim/lighting.rs:20`），在高频循环中是原子计数开销（小但真实）；且每次 `think_for` 都 `skills.clone()`（`sim.rs:3522`）。自研可用 `Arc` 只读引用拆分或索引化。
13. **`fixed build` 的 `BUILD_TOIL_TICKS=5000` 定义但未使用**——`sim/construction.rs:20-21` 定义常量并注释“the build toil's duration: after this many ticks the job ends and the pawn looks for work again”，但 `build_interval` 中无该检查（`sim/construction.rs:544-604`），`[推断]` 遗留死常量或行为被简化（一次建成，不中途重想）。类似地 `FALLBACK_MOVE_SPEED`/`DEFAULT_*` 等为近似缺省，不是规格。自研引用时注意“常量定义存在 ≠ 被使用”。

### 6.5 十条核心发现（与 SUMMARY 呼应）

1. ThinkTree 是**只读的“选择树”解释器**：无 running/success 状态、无跨 tick 节点记忆，每需要决策时从根全量重求值；唯一持久化是 `mind.think_data`（每节点冷却 last-try）与 `next_idle_is_wait`。
2. `ThinkNode_PrioritySorter` 的“随机插入洗牌 + 按 priority 依次尝试”是唯一权重选择器；权重来自 `work_priority`（按时间表 2–9）与 `get_rest_priority`（8.0）等硬编码表；洗牌消耗 RNG（n-1 次），因此求值顺序是确定性关键。
3. `ThinkNode_ChancePerHour_Constant` 用 `(id_number, save_key, abs_tick/2500)` 派生独立随机流（`push_state_seeded` 不扰动主流），是低频概率事件的可迁移范本。
4. `JobGiver_Work` 桥接 ThinkTree 与 `WorkGiver` 扫描器：`giver_lists` 用 `naturalPriority + (4-priority)*100000` 排序并按 `threshold` 分流 emergency；`try_issue_job` 是“按名单顺序 → 两阶段验证 → 记住失败目标 → `priorityInType` 变化即停”的调度器。
5. `WorkSettings` 初始化 = 按相关技能均值取前 6 个非 always_active 类型 + 所有 always_active 设 3；非手动模式所有启用类型 effective 恒 3。
6. 互斥靠声明式预留三件套：`ReservationManager`（物品/格/Pawn/层，按 `(pawn, job_id)` 释放，数量可共享 `max_pawns`/`stack_count`）、`DestinationManager`（站位，行比 job 活得久）、`EnrouteManager`（在途材料）；无中央工作队列，优先级无法跨 pawn 抢占。
7. Job = 纯数据 `{def, kind, forced, urgency, start_tick}` + 34 变体枚举（每变体内嵌阶段枚举）；执行靠 `tick_job` 顺序询问 19+ 个 `sim/*.rs` driver（`Option<JobEvent>` 短路）；51 个 `JobEvent` 变体由 `Sim::tick` 大 `match` 处理；`start_job` 负责清理旧预留、新预留、首段寻路与瞬时 toil，失败就等下一 interval 重想。
8. Bevy 0.19 只做前端：`SimState(pub Sim)` 单个 Resource；`FixedUpdate` + `Time::<Fixed>::from_hz(60)` 按 `SimSpeed.ticks_per_step` 调 `Sim::tick`；`Update` 用 `CameraInputSet → UiSet::Begin → UiSet::Widgets(11 个 chain) → UiSet::End → DesignatePlugin → DesignatorSet → SelectSet → InteractSet` 的 SystemSet 链实现输入优先级；**零 Event/States/Message**；UI 是自绘 `UiFrame` 命令表 + 对象池 `PoolBox/PoolText` + `set_if_neq`；`CameraIntent`/`PointerClicks` 设备无关输入意图；脚本回放 `--play` 与合成点击走同一输入入口。
9. 可测试性四层：149 个 headless 单测（含 RNG 位级、哈希对齐、.NET 排序复刻断言）+ 83 个 `real_*`（真实 Defs，无安装则 skip）+ 95 个 `differential_*`（重放原游戏 trace 逐 tick 对拍，trace 不入库则 skip）+ `--play` UI 脚本回放/截图；但后者在 CI 无本地 trace 时大量静默跳过。
10. 存档 = `serde_json` 的 `SaveGame`（`SAVE_VERSION=1`、16 表 defName 的 FNV-1a `defs_fingerprint`、`DefId` 存表下标、大量 `#[serde(default)]`、无迁移函数）；派生状态（path_grid/regions/job_defs/light/plant_index）在 `load` 重建；`forget_unsaved_state` 保证存后继续 = 读后继续；RNG 是 counter-based MurmurHash3 `(seed, iterations)` 且“抽签次数即语义”，但未建模系统的缺失使真实运行仍与原游戏随机流错位。

### 6.6 局限与未读部分

- 未全文精读：`ranged.rs` 883 行中仅通读结构定义与关键函数签名/注释；`mood.rs` 420–650 之间的 `gain_memory`/`observer` 等只读了签名与片段；`sim/farming.rs`(704)、`sim/power.rs` 800 行之后、`sim/joy.rs`、`sim/cooking.rs` 260 行之后、`sim/researching.rs`、`sim/hunting.rs`、`sim/predation.rs`、`sim/wildlife.rs` 70 行之后、`sim/roofing.rs`、`sim/flooring.rs`、`sim/mining.rs`、`sim/deconstructing.rs`、`sim/filth.rs`、`sim/zones.rs`、`sim/placing.rs`、`sim/designators.rs` 90 行之后、`sim/collapse.rs`、`sim/steady.rs`、`sim/rot.rs`、`sim/apparel.rs`、`sim/butchering.rs`、`sim/corpses.rs`、`sim/crawling.rs` 等只按 grep 大纲/头部浏览；`rimworld_defs/src/typed.rs` 4141 行只读前 80 行与结构统计；`rimworld_app` 的 `ui/*` 各 widget 文件只读了 `mod.rs` 与 `float_menu.rs`/`select.rs`/`designator.rs` 片段；`rimworld_assets` 未读。这些未读部分主要影响 §4/§6.6 的完整度，不影响 §1–§3 的核心结论。
- 量化性能数据缺失：仓库无 benchmark/实测帧率/内存数字，本专项所有性能判断为基于代码结构的 `[推断]`。






