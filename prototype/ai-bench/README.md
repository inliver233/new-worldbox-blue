# ai-bench — 《新世界盒》AI 决策/调度微基准原型

纯 Rust、**std-only、零外部依赖**的独立 Cargo 项目（不是游戏，不实现玩法）。用最小但真实的整数/定点实现验证蓝图 05/06/13 章、`research-sim-ai-pathfinding-perf.md`（R-SA）与 `CONTRACTS-R0.md` v0.2（§2.1 8 阶段、§2.2 SystemId、§2.3 分频、§4.2 预算 4u=0.30 ms 峰值/0.20 ms 常规）中的 7 组关键假设：

1. **效用 AI**（N=500/2000；6 需求 0..=1000；8 候选；Q12 定点 + LUT 响应曲线；平局取候选 id 小者；think_rate 1/5/10 + `hash(seed, PLANNING, id) % period` 错峰）
2. **数据驱动规则表 + 倒排索引**（128 条 `const` 规则；`event×tag` 位集；`when` 过滤；规模 128/1024/4096；对照暴力扫描）
3. **JobClaim / Reservation**（512 稀疏工作位；16×16 空间网格环搜索 + 全表对照；`(score desc, stable_id asc)` 裁决；释放/重生；争用率/吞吐）
4. **4096 桶时间轮 + 分频调度**（桶内 `(due, category, serial)` 全序；`BTreeMap` 溢出表迁回；25 系统周期表对照循环取模 vs LCM 窗口位图）
5. **宏观 LifeEvent 加权抽样**（20,000 统计群体；Fenwick 树整数加权抽样；100/250/500 事件/tick；出生/死亡/迁移计数；守恒）+ 具名个体 LifeEvent（2,000 人 × 24 def × 5 考虑项，季/年错峰 1/100）
6. **确定性**（同种子双实例 10,000 tick 逐 tick 状态哈希逐字节一致；8 阶段顺序固定；无浮点、无 HashMap、无 unsafe）

结果与结论（含 `[待验证]`）见 `synthesis/blueprint/prototype-results-ai.md`（`prototype-results.md` 末尾有链接）；原始输出见 `results/run{1,2,3}.txt`，3 次中位汇总见 `results/summary.txt`。

## 环境与依赖

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1`、`x86_64-pc-windows-msvc`
- 测试机：`12th Gen Intel(R) Core(TM) i7-12700H`（6P+8E，14 核 / 20 逻辑线程，24 MiB L3）、15.8 GiB RAM、Windows 11 Home China 10.0.26100
- 依赖：**无**（`[dependencies]` 为空）；`#![forbid(unsafe_code)]`
- 构建配置：`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1`
- 独立 target：`CARGO_TARGET_DIR='E:\rust\target-aibench'`（不写 C 盘、不共享 target）

## 运行

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' \
       CARGO_TARGET_DIR='E:\rust\target-aibench' TMP='E:\rust\tmp' TEMP='E:\rust\tmp'
cd prototype/ai-bench
cargo test --release                              # 10 项单测（约 0.2 s）
cargo build --release
target/release/ai-bench.exe                       # 全部基准（约 8–10 s）
target/release/ai-bench.exe agent rules           # 只跑指定项：agent|rules|jobs|wheel|life|det（可多个）
for i in 1 2 3; do target/release/ai-bench.exe > results/run$i.txt 2>&1; done
python tools/summarize.py                         # 3 次中位 → results/summary.txt
```

stdout 第一行打印 CPU 型号/核数/内存/OS/rustc 版本与构建配置。**口径**：每项先对多 tick 取中位数，再对 3 次完整运行取中位数；P50/P95/P99 为最近秩百分位；测试期间开发机有其他子进程背景负载（逐次运行可能有 10–40% 波动，已在报告注明）。

## 模块与验证内容

| 文件 | 内容 | 正确性校验（`cargo test`） |
|---|---|---|
| `src/rng.rs` | `derive_seed`（与 R0 §2.4 同式）、`splitmix64`、`Rng::below`（128 位乘移位）、`Hasher`（64 位混合校验） | 派生对各字段敏感；`splitmix64(0)` 已知向量；流可复现；`below(0)==0` |
| `src/agent.rs` | `AgentSim`：6 需求（饥饿/疲劳/健康/社交/安全/保暖）、8 候选（Forage/Rest/Socialize/Flee/Work/Drink/WarmUp/Idle）、3 种响应曲线 LUT（1001 项）、Q12 打分、`commit_bias=614`、切换冷却、特质 bias；相位分组遍历 vs 全量扫描+过滤 | 平局取小 id；双实例 500 tick 逐字段一致；相位分组完备互斥 |
| `src/rules.rs` | `Rule{on,tags_req,when(need/flag/dist/cooldown),then,priority,weight,tags}`；`RULES_128` const 表；`event_any` + `postings[event][tag]` u64 位集索引；`query` vs `query_bruteforce` | 128/1024 规则下索引与暴力命中数/最优规则完全一致；索引候选 ⊆ 暴力 `on==ev` 集合 |
| `src/jobs.rs` | `JobBoard`：512 槽（资源节点耗尽重生 / 工位复用）；16×16 桶（64×64 格）；Chebyshev 环 + Manhattan 精确比较 + 平局小槽 id；超 `MAX_RING=12` 退回全表扫描；`adjudicate` 全序排序；`release_due`；`check_invariants` | `find_slot == find_slot_direct`；同分小 stable_id 胜；双实例 300 tick 哈希一致；不变量（无重复占用、free_count、claims=releases+active） |
| `src/wheel.rs` | `TimeWheel`：4096 桶（每桶有序 Vec）+ `BTreeMap` 溢出表；`advance` 迁回+弹出；25 条 `FreqSpec`（周期 1/2/3/4/8/10/16/40/100/400/4000）；`due_loop` vs `FreqBitmap`（LCM 窗口=12000） | 10,000 事件（半溢出）弹出序列 == `BTreeSet` 全序；稳态 churn 保持 pending；位图与循环 24,000 tick 逐 tick 一致 |
| `src/life.rs` | `Fenwick`（前缀和 + `lower_bound`）；`MacroLife`（20,000 群体，birth/death/migrate 整数权重，迁移内部守恒）；`NamedLife`（2,000 人 × 24 `LifeDef`，硬守卫 + 5 考虑项带否决算术平均 + 加权抽 1 + 冷却/互斥/季内 ≤1）；全量扫描基线 | Fenwick `lower_bound` 对 5,000 随机 r 与暴力一致；宏观守恒 `pop = pop0 + births − deaths`；双实例哈希一致；具名双实例一致且确有事件 |
| `src/world.rs` | 确定性集成世界：8 阶段固定顺序（1 Command 时间轮 → 2 Environment 漂移 → 3 Perception → 4 Planning 效用+规则+Job 请求 → 5 Adjudicate → 6 Move/Commit → 7 Cycle 宏观 LifeEvent 100/tick → 8 Event 哈希）；`compute_state_hash` 覆盖全部可变列 | 双实例 200 tick 逐 tick 状态哈希逐字节一致、阶段序列恒为 `[1..8]`、JobBoard 不变量、异种子不同 |
| `src/util.rs` / `src/main.rs` / `src/tests.rs` | 统计/格式化/主机信息/CLI 过滤；10 项单测 | — |

## 简化清单（相对蓝图）

- **效用公式**：保留 05 §5.1 结构（`w·sat(need)·benefit` + base + commit_bias + time_cost + 冷却折半），但收益/基础效用/权重为合成常量（非 I-02 调参后的内容表）；没有 `exposure/abandon` 的路径积分项，没有情绪 `mood_mod` 查表与 `WakeList` 立即唤醒。
- **规则 DSL**：条件只含 `tags_req / need>=thr / flag_req / flag_ban / dist<= / cooldown(elapsed)` 六类，无 `And/Or/Not` 嵌套、派生谓词、pair_cache、Mod 覆盖；128 条表由 const fn 确定性生成（等价于简化 RON 表），1024/4096 为同公式扩展。
- **JobClaim**：贪心 top-1 最近可用位（非 07 的 8 因子 `assign_score`、无匈牙利匹配 ≤20、无聚落 16 tick 工单周期、无多候选回退、无 `pre_reqs`、无 TTL 超时回收——到期释放由工作步长与耗尽重生模拟）；只做单线程。
- **时间轮**：`Op` 只带 `(due, category, serial, payload)`；溢出表用 `BTreeMap<u64, Vec<Op>>`；没有存档重建路径（读档后按 `due % 4096` 重建由 R0 §2.3 规定，本原型不涉及）。
- **LifeEvent**：宏观效果仅为计数（出生 +1 / 死亡 −1（组≥1）/ 迁移内部转移 + 权重微调），不落具名 `Event`/`parent_event_id`/`LifeArchive`；具名层效果仅改标量字段，无 `transfer/DeferredOps`、无 `life_trace`、无 `LifeEventBlocked` 事件；考虑项为合成函数。
- **确定性世界**：Environment/Perception 为最小替身（需求漂移、由需求派生事件种类）；不含寻路（4p，见 `sim-core`/`path-bench`）、不含感知空间查询、不含真实内容数据、单线程。
- 计时用 `std::time::Instant`；`f32/f64` 仅出现在计时统计/格式化，**模拟逻辑零浮点**。

## 关键结果（3 次运行中位；详见 `synthesis/blueprint/prototype-results-ai.md` 与 `results/summary.txt`）

| 基准 | 规模 | 3 次中位 | 备注 |
|---|---|---|---|
| 效用 AI 纯决策吞吐 | N=2000 | **23.3 ns/decision** | 8 候选 × 6 需求，Q12 + LUT |
| 效用 AI 每 tick（think=1，全量） | N=2000 | **45.1 µs**（P95 47.6 / P99 50.7） | 占 4u 0.30 ms 峰值 15% |
| 效用 AI 每 tick（think=5 / 10） | N=2000 | **9.7 / 4.7 µs**（P95 10.3 / 5.5） | 400 / 200 决策/tick |
| 规则查询（128 条索引） | 16 事件 × 1000 | **35.8 ns/query**；候选 1.76；20.3 ns/规则 | 暴力 69.5 ns/query（2.0×） |
| 规则查询每 tick（2000 次） | 128 条 | **70.3 µs**（P95 74.3 / P99 89.0） | 4u 0.30 ms 的 23.4% |
| 规则查询规模 | 1024 / 4096 条 | **80.9 / 183.5 ns/query**；2000 次/tick **162 / 367 µs** | 4096 条超出 0.30 ms（1.22×） |
| JobClaim 最近位搜索 | 512 槽，2 万次 | 网格 **86.8 ns/req** vs 全表 518.2 ns（6.1×） | 结果 0 不一致 |
| JobClaim 默认档（N=2000 think=4） | 512 槽，500 到期/tick | **156.9 µs/tick**（P95 218.7 / P99 613.2）；请求 315.6/tick；claim 14.9/tick；争用 95.3% | 槽位不足 → 饱和 |
| JobClaim 小档（N=500 think=4） | 512 槽 | 16.6 µs/tick（P95 52.5）；请求 43.7/tick；claim 15.1/tick；争用 65.4% | — |
| 时间轮空转 / 入轮 | 4096 桶 | **2.8 ns/tick** / **34.4 ns/op** | — |
| 时间轮弹出（1000 / 10000 事件） | 4096 tick | 合计 **0.01 / 0.03 ms**；稳态 churn **0.40 / 4.20 µs/tick** | 顺序与 BTreeSet 全序一致 |
| 25 系统分频调度 | 1,000,000 tick | 循环取模 **26.8 ns/tick** vs LCM 位图 **2.0 ns/tick** | STG-1 0.05 ms 的 0.05%/0.00% |
| 宏观 LifeEvent（E=100/250/500） | 20,000 群体 | **7.9 / 20.1 / 39.6 µs/tick**（约 79 ns/event） | 全量扫描 0.05 ms/tick（7× 慢） |
| 具名 LifeEvent（2,000 人，1/100 错峰） | 24 def × 5 考虑项 | **10.1 µs/tick**（均值 20 人/tick，最大 32） | 505 ns/人；21 ns/def |
| 确定性集成世界 | 10,000 tick × 2 实例 | 逐 tick 哈希 **10000/10000 相同**；257.1 µs/tick（含哈希 154.6 µs → 步进 ≈102.5 µs） | 阶段序固定 `[1..8]`；0 浮点/0 HashMap/0 unsafe |

## 局限与 `[待验证]`

- 单线程；未测 rayon 分区并行（R0 §2.1 阶段 4 按分区并行）。
- 规则表规模到 4096 条（每事件 256 条）；真实 20,000 条规则 + 完整 DSL 条件的查询成本未实测（按 4096 条 197 ns/query、候选 55/查询外推，20k 规则下需事件驱动/错峰或进一步编译）。
- JobClaim 未做匈牙利匹配、8 因子评分、多候选回退与 16 tick 工单周期；512 槽的槽位数量与工作步长是合成值。
- 未测 2048²/8000 或压力档 20,000 具名个体；未测 100k+ 时间轮 pending 与长周期（>4096 tick）溢出压力。
- 宏观 LifeEvent 未落具名事件/编年史/存档，效果为计数；具名 LifeEvent 未含 `Event` 账本与事务回滚。
- 测试机在 3 次运行期间存在背景负载（开发机多子进程），P95/P99 有噪声；空闲机复测与 `wb_headless bench` 整机口径待做。
