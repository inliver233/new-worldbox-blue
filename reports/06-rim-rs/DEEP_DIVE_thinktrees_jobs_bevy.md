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

