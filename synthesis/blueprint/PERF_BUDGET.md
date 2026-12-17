# 《新世界盒》性能预算书（PERF_BUDGET）——实测驱动 · R1 统一引用

> 版本：v1.2（2026-12-18；**在 v1.1 基础上追加 §8 新原型实测对照节（EV-P36…EV-P87，13 个原型）并把 §2.5 索引补到 EV-P87；不改任何预算数字；**v1.2 注（2026-12-18 fix-patrol-f-r2）：新增 §0.4「R0 v0.4 候选预算（R-1…R-9/D45）与现行冻结值对照」，不升版本、不改数字**）｜定位：蓝图 R1 各章引用性能数字与预算口径的**统一入口**；三层分工（R0 v0.3.2 §C-04）：**预算数字的唯一权威是 `CONTRACTS-R0.md` v0.3.2 §C-04**；本文件（与 `evidence-ledger.md` 的 EV-P）是**实测依据与修订底稿**；13 章是执行引用与分频注册表 owner（C-16/C-11），不再自称“性能预算总表唯一来源”（本文件 §3.3 起只引用 `〔R0:C-04/…〕`，不复制改写）。
> 上游依据：`synthesis/blueprint/prototype-results.md`（十八节：sim-core / script-bench / content-schema / render-demo / pixelfx 已登记 EV-P01…P35；mini-sim-demo / save-bench / path-bench / weather-elem / ai-bench / economy-bench / lod-catchup / worldgen-bench / render-demo 扩展 / artqa-pipeline / net-loopback / ecosystem-bench / multiscale-pyramid 已在台账 v1.3 登记为 EV-P36…P87，下称 PR）与 10 份独立分卷 `prototype-results-{save,weather-elem,ai,economy,worldgen,lod,net,render-ext,ecosystem,multiscale}.md`、各原型 `results/` 原始日志、`synthesis/blueprint/evidence-ledger.md` v1.3（数字唯一真源，EV-P01…P87 在 §7.2/§7.2.6）、`synthesis/blueprint/CONTRACTS-R0.md` v0.2（C-04 预算/门禁/降级权威）、`synthesis/blueprint/ext-research-pixelfx.md`（下称 X-PX）、`synthesis/CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、C-01…C-04）、`synthesis/blueprint/SHARED_CONTEXT.md` §5–§7、`research-worldgen-climate-gridphysics.md`（R-WG）、`research-sim-ai-pathfinding-perf.md`（R-SA）、`ext-research-sim-foundations.md`（ER-SF）、`ext-research-rendering-animation.md`（ER-RA）、`themes/11-performance-parallel-gpu.md`（T11）、草案 `13-性能工程与基准.md`（《13》）/`02`/`03`/`04`/`05`。
> **状态声明（v1.2）**：`prototype/sim-core`（EV-P01…P16）、`prototype/render-demo`（EV-P17…P24）、`prototype/script-bench`（EV-P25…P28）、`prototype/content-schema`（EV-P29…P32）、`prototype/pixelfx`（EV-P33…P35）已完整运行并落盘 PR 与台账 v1.2；**v1.3 台账（2026-12-18）新增登记 EV-P36…EV-P87**（path-bench P36–P40、weather-elem P41–P45、save P46–P49、ai P50–P55、economy P56–P60、worldgen P61–P64、lod-catchup P65–P67、net-loopback P68–P70、artqa P71–P73、render-demo 扩展 P74–P78、mini-sim P79–P81、ecosystem P82–P84、multiscale-pyramid P85–P87），**真源以台账 §7.2.6 为准，本文件 §8 只做对照/索引、不复制预算数字**；`wb_headless bench` 骨架已合（CLI `bench` + `ToyDriver` 占位，非生产指标）；真实 driver/整机基线待产（GAP-P18，预留 EV-P88+）。凡未实测项一律写 `[待实测]`，推算写 `[推算]`，推断写 `[推断]`；所有原型数字标 `[原型未迁移]`（DR-06），不是目标机保证或验收阈值。

---

## 0. 引用总则（R1 开工先读）

### 0.1 四口径永远分开
模拟步耗时（ms/步）、渲染帧率（FPS/帧时间）、实测倍率（committed/due）、吞吐（步/秒）是四个不同的数，任何一个达标不能替代另外三个（《13》§0、§2.1）。本文件的“实测”均为**进程内微基准**（模拟内核片段/脚本 VM/内容加载/离屏渲染/JS CPU 特效），不含端到端整机世界负载、UI、命令传输与磁盘 I/O；整机验收只认 `wb_headless bench`（《13》§8）。

### 0.2 数字等级与状态戳
- 原型数字统一戳 **`【原型实测·开发机】`**（对应 `evidence-ledger.md` §1.1 的 `EV-Pxx` 号段；六档前作戳不适用于本项目原型，EV-P 行必须自带完整口径：主机/构建/线程/模式/样本/中位数/后台负载）。分组：sim-core EV-P01…P16、render-demo EV-P17…P24、script-bench EV-P25…P28、content-schema EV-P29…P32、pixelfx EV-P33…P35（台账 v1.2 §7.2.1–§7.2.5 为 7 列正式行，**真源以台账为准**）。
- 未出实测的项写 `[待实测]`；由实测外推的写 `[推算]`（附公式与假设）；由调研/源码推出的写 `[推断]`；前作数字按台账 EV-01（`【旧构建·旧规则】`）、EV-05（`【前作实测·现行】`）、EV-17（`【推算】`）引用，不得与 EV-P 混引。
- **原型数字回答“量级是否可信”，不是验收阈值**（R-SA §5.8；DR-06：蓝图正文引用原型结论须附 fixture+test+差异说明，或标 `[原型未迁移]`）。
- **预算数字（阶段/档位/内存/渲染/门禁）的权威是 `CONTRACTS-R0.md` v0.2 §4（`〔R0:C-04/…〕`）**；本文件只做实测对照与引用，不另立预算值。

### 0.3 六条硬规则
1. 任何章节不得复制无 EV-P/EV 编号、无口径、无状态戳的性能数字；引用本文件须写 `见 PERF_BUDGET.md §x / EV-Pxx`，并保留各组“开发机 + 3 次中位 + 后台负载”限制。
2. 凡引用 2048² 结果不得用 1024² 结果替代，反之亦然；三档必须分别标注（《13》§1.2）。
3. 原型单线程基准用于“逻辑步预算”；多线程只在阶段 2/3/4 的只读/双缓冲并行成立，且必须与串行逐字节一致（PR 结论 3；T11 冲突 1）。
4. 原型中带 `[波动]` 的项（三次最大相对波动 > 20%）只按量级使用，不得写进验收阈值；正式基线须在空闲机器上按《13》§12 复测。
5. 预算分两类：**逻辑预算 = 固定工作量**（活跃块数、元素格数、A* 扩展节点数、请求条数），墙钟预算（4 ms/步等）只做遥测与展示层守卫（T11 冲突 5；INBOX 2026-12-17T19:10 theme-11）。
6. **不得复制改写预算数字**：阶段/档位预算一律引用 `〔R0:C-04/STG-* / TIER-* / MEM-* / RENDER-* / GATE-*〕`；本文件 §3.3 的旧 v1.0 9 步数字全部 `deprecated (R0 v0.2)`，仅保留 PB 小节/修订编号供旧引用解析，禁止再引用其数值。

### 0.4 R0 v0.4 候选预算（R-1…R-9/D45）与现行冻结值对照（2026-12-18 增补，不改预算数字）

> 现行权威仍为 `CONTRACTS-R0.md` v0.3.2 §C-04（冻结值）；下表右列为 `CONTRACTS-R0.md` §8.2 `V04-R1…R9` / D45 已裁候选（待 v0.4 发布才生效）。引用候选须写「R0 v0.4 候选（未冻结）」。

| 项 | v0.3.2 冻结值 | v0.4 候选（D45 已裁·待发布） |
|---|---|---|
| `ENV-02` 活跃元素/粗格 | 1024² 64k/tick、粗格 16k/tick | `V04-R1`：8k–12k/tick（`elem_backlog` 轮转）；粗格 ~6k 或 `ENV-04` 放宽 0.25–0.30 ms |
| `BUD-GEN` | 1024² ≤300 ms（8T ≤100） | `V04-R2`：1T ≤550 / 8T ≤250 ms；512² ≤130/≤65；2048² ≤2300/≤1000；rehydro ≤250 ms |
| `STG-7` 生态 | 0.30 ms 峰值（含于 Cycle） | `V04-R3`：独立子预算 ECOLOGY ≤0.35 / VEG(+GRAZE) ≤0.25 / CLIMATE·NPP ≤0.30（合计 0.9–1.0 ms）+ 慢层 40 tick 分 8 片 + NPP 2.5–3 ms/季 |
| `STG-4U` 4u 子项 | 4u 合计 0.30 ms | `V04-R4`：效用 ≤0.06 + 规则 ≤0.08 + JobClaim ≤0.16；4096 规则 ≤~1600 查询/tick |
| `PATH-01` 路径 | `ASTAR 384/512/2048`；`SLICE=64`；`MAX_PENDING=4096` | `V04-R5`：`ASTAR_SHORT_BUDGET` 512；`PATH_EXPANSIONS_PER_TICK=2048`；`PATH_SLICES_PER_TICK=32`；流场 1 片/tick |
| `MEM-05` 块元数据 | 156 B/块（名义） | `C-15/Q-13`（`V04-55`）：**168 B/块（D45 已裁，v0.4 生效；注「旧 156 B 为名义值」，旧实测 152 B 同为名义值）**；game main `9a12f0e` 旧快照 `ChunkMeta`=152 B（`Chunk`=16,536 B）为旧名义值，v0.4 发布后由实现侧对齐 168 B/块 |

**候选不改变现行验收口径**：`GATE-09/10/11` 仍按 v0.3.2 冻结值；候选数值仅用于 v0.4 发布前对照与 03/04/13 章回写准备。完整条目见 `CONTRACTS-R0.md` §8.2 与 `master-rulings-r0-v04.md`。

---

## 1. 实测硬件与口径

### 1.1 硬件与工具链（PR §sim-core；`prototype/sim-core/README.md`）
| 项 | 值 |
|---|---|
| CPU | 12th Gen Intel(R) Core(TM) i7-12700H（6 P 核 + 8 E 核，14 核 / 20 逻辑线程，24 MiB L3） |
| RAM | 15.8 GiB |
| OS | Microsoft Windows 11 Home China 10.0.26100（`x86_64-pc-windows-msvc`） |
| 编译器 | `rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1` |
| 构建配置 | `[profile.release] opt-level=3, lto="thin", codegen-units=1`，无 debug 断言 |
| 依赖 | `rayon 1.12.0`、`serde 1.0.230`、`bincode 1.3.3`（仅对照，**不得进 `wb_save`**，ER-SF §1.3 判 bincode 3.0.0 为墓碑版）、`rustc-hash 2.1.5`；RNG 自实现 PCG32 / xoshiro256** / SplitMix64 |
| 正确性 | `cargo test --release` 11 项单测全过；每项基准自带校验（跳过==全量、并行==串行、守恒、哈希==朴素、A* 合法、BFS==最大连通分量、存档往返、调度 B==C==D），3 次运行全部 PASS（PR §表注 L55） |
| 命令 | `cargo test --release` → `cargo run --release`（全量约 40–55 s；可 `-- ca` 等单项）；原始 stdout 在 `prototype/sim-core/results/run{1,2,3}.txt` |

**其余原型的硬件/工具链（各节独立口径，不得与 sim-core 混用；详见 PR 各节与台账 §7.2）**：

| 原型（EV-P 号段） | 主机/GPU | 运行时/构建 | 口径要点 |
|---|---|---|---|
| render-demo（EV-P17…P24） | RTX 3060 Laptop GPU（6144 MiB，驱动 560.94，Vulkan，TIMESTAMP_QUERY）· i7-12700H（14C/20T）· 15.8 GiB · Win11 10.0.26100 | rustc 1.100.1、edition 2024、release（opt3 / lto=false / cgu=16）；自研 wgpu 31.0.1 最小 2D 渲染器（WGSL、离屏 RT + `poll(wait)`、**无窗口/呈现**、非 Bevy）；Bevy 对照 0.20.1（=0.20.1、wgpu 30.0.2、真实 1280×720 窗口、AutoNoVsync、Msaa::Off、`scale_factor_override(1.0)`） | 26 配置×200 帧、预热 60、3 次完整运行中位；1% low=1000/P99；32 并发背景负载（小 N GPU 时间戳近噪声底 0.02–0.13 ms） |
| script-bench（EV-P25…P28） | i7-12700H（14C/20T/24 MiB L3）· 15.8 GiB · Win11 10.0.26100 | rustc 1.100.1 release（opt3 / lto thin / cgu1）；Rhai 1.27.0（default-features=false，`std`）、wasmi 2.0.6（`consume_fuel(true)`+`floats(false)`、LazyTranslation）、wasmtime 51.0.1（Cranelift+runtime+std、`consume_fuel(true)`）、wat 1 | 单线程；最小整数/定点生物决策（2378 B Rhai / 703 B WAT）；3 引擎×131,072 输入对 Rust 参考 0 不一致；`Instant` 粒度 100 ns（逐次分布被量化，以批量均值为准）；3 次中位；run3 有后台负载慢 10–40%；两 wasm 的 fuel 单价不可比 |
| content-schema（EV-P29…P32） | i7-12700H（14C/20T/24 MiB L3）· 15.8 GiB · Win11 10.0.26100 | rustc 1.100.1 release（opt3 / lto thin / cgu1）；serde 1.0.230 + ron 0.8.1（`implicit_some`）；计数分配器量堆 | 单线程；每规模 3 次完整管线（每次重读磁盘）×100 随机查询（10 热身）取中位；top_k=5；后台负载未隔离（查询中位波动 ~10–15%）；10 集成测试全过 |
| pixelfx（EV-P33…P35） | i7-12700H（14C/20T/24 MiB L3）· 15.8 GiB · Win11 10.0.26100 | Node 24.11.1（V8 单线程）；Rust 对拍 rustc 1.100.1 `-O`；上游 patch-gg/pixelfx v0.3.1（commit `5294518`，MIT，字体除外） | JS CPU 逐像素、无 GPU；`check.mjs` 全量 244；`bench.mjs` 仅 21/244 代表特效单次运行；`sheetsize.mjs` 为 `frames×w×h×4`（1× 未裁剪）估算；有背景负载；不是验收阈值 |

### 1.2 测量口径
- **中位数**：每项先对多 tick/多轮取中位数，再对 3 次完整运行取中位数（PR L14）；P95 用“排序后向上取整第 k 个”（最近秩，与《13》§8.3 一致）。计时用 `std::time::Instant`（script-bench 本机 `Instant` 粒度 100 ns，wasmtime 逐次值被量化，以批量均值为准）。
- **单线程 vs 多线程**：除“并行 CA”外，全部基准为**单线程**（与《13》§8.1 `--threads` 默认 1 一致）。并行 CA 用 rayon 线程池，线程数 ∈ {1, 2, 4, 8, 20}，按 32×32 块划分、双缓冲 `cur→next`，每线程只写自己的 `next` 块，结果与串行全量**逐字节一致**。
- **后台负载（重要限制）**：sim-core 测试期间机器有约 **50% 背景 CPU 占用**（其他子进程/浏览器）；**run2 中途出现负载尖峰**，部分 2048² 与并行指标约 2× 慢（例：2048² 全量 7.74/13.22/7.45 ms；1024² 8 线程 0.404/0.830/0.389 ms）。三次间最大相对波动 > 20% 的项在 PR 中标 `[波动]`。其余原型同样在非空闲机（32 并发任务环境）测得，各自在 PR 小节标注（render-demo 双峰、script-bench run3 慢 10–40%、content-schema 查询波动 10–15%、pixelfx 有背景负载）。**本文件所有数字均带此背景**；正式基线须在空闲机器、固定电源模式下复测（§5 GAP-P01）。
- **覆盖边界**：
  - sim-core：CA 为简化“沙/水”规则（每格 `kind u8 + energy u16` = 3 B，双缓冲 6 B/格，1024² 3.0 MiB/缓冲、2048² 12.0 MiB/缓冲），**不是**生产环境物理（火/温度/压力/蒸汽/植被）；空间索引用 `FxHashMap<u64, Vec<u32>>`（非《09》的侵入式链表 + CSR）；流场为均匀 BFS（非生产 10/14 代价 Dijkstra）；存档只测内存内往返（未测磁盘/压缩/冷热分页）；未测整机世界负载、AI 效用/规则求值。
  - render-demo：离屏无呈现、非 Bevy（Bevy 对照另测且含窗口呈现）；无 UI/中文/交互吸附；光照为简化全屏 pass（无法线/半分辨率阴影）；软渲染为单线程无 GPU 降级基准。
  - script-bench：只测纯计算导出函数（未测 host 导入跨边界调用）、最小整数逻辑、单线程；wasmi 默认 `LazyTranslation`、wasmtime JIT。
  - content-schema：随机规则集为最坏情况（与“规则模板×标签→Derived”真实体积不同）；未测热重载/代码生成/本地化/Mod 覆盖/规则实际执行（EffectQueue/冷却/空间查询）。
  - pixelfx：JS CPU 逐像素、21/244 特效抽样；Rust 只对拍 `composite` 与 4×4 Bayer；未跑 ffmpeg/esbuild 相关路径。

---

## 2. 实测汇总表（EV-P01…EV-P35）

### 2.1 sim-core 实测总表（EV-P01…EV-P16；来源：PR §sim-core 结果表 L16–L55；`【原型实测·开发机】`）
| EV | 基准项 | 规模 | 实测（3 次中位） | 吞吐 / 备注 | 来源 |
|---|---|---|---|---|---|
| **EV-P01** | CA 串行·全量扫描·动态期 | 1024×1024（1024 块） | **1.79 ms/tick**（p95 2.47–2.71，max 3.57；三次 1.79/1.79/1.74） | 1.71 ns/格；每 tick 读 `u8`+`u16` 写双缓冲 | PR L20 |
| **EV-P02** | CA 串行·全量扫描·动态期 | 2048×2048（4096 块） | **7.74 ms/tick**（7.74/13.22/7.45；干净两次 7.45–7.74）`[波动]` | 1.85 ns/格；4.19M 格 | PR L25 |
| **EV-P03** | CA 1024²·脏块跳过 | 1024² | 动态期 **0.408 ms**（4.3×，活跃块均值 161/1024=15.7%）；静止后 **2.1 µs** `[波动]`（≈800×，沉降 666 tick）；顶部降雨 **0.773 ms**（2.6×，活跃 300.4=29.3%）；局部笔刷 **0.080 ms**（24.5×，活跃 39.2=3.8%） | 与全量逐字节一致；沙/水守恒 | PR L21–24 |
| **EV-P04** | CA 2048²·脏块跳过 | 2048² | 动态期 **0.982 ms**（8.3×，活跃 342/4096=8.3%）；静止后 **8.1 µs**（≈860×，沉降 1301 tick）；顶部降雨 **1.54 ms**（4.8×，活跃 599.8=14.6%）；局部笔刷 **0.124 ms**（57.4×，活跃 53.9=1.3%） | 同上 | PR L26–29 |
| **EV-P05** | 并行 CA·全量·动态期 | 1024² / 2048² | 2 线程 1.19/4.42 ms（**1.60×/1.60×**）；4 线程 0.696/2.40 ms（**2.77×/3.02×**）；8 线程 0.404/1.38 ms（**4.65×/5.25×**）；20 线程 0.295/1.03 ms `[波动]`（**6.38×/6.89×**） | 逐字节一致；混合核 + 带宽受限，8 线程后收益递减 | PR L30–33 |
| **EV-P06** | 并行 CA + 脏块跳过（8 线程，顶部降雨） | 1024² / 2048² | 0.405 / 0.752 ms（较串行跳过 0.773/1.54 ms 仅 **1.9×/2.05×**） | 每 tick 工作量小，rayon 调度开销占比高；<0.3 ms 阶段并行不划算 | PR L34、结论 2(b) |
| **EV-P07** | 空间哈希·构建 | 10 万点，世界 1024²，cell=16 | **3.29 ms** `[波动: 2.97–3.52]` | 32.9 ns/点；`FxHashMap<u64, Vec<u32>>`；外推 10k ≈ 0.33 ms | PR L35 |
| **EV-P08** | 空间哈希·半径查询 | 2 万次，r∈[4,24] | 22.1 ms 总；**1.03–1.11 µs/次** | 平均命中 67.8、候选检查 193（约 3×3–4×4 格）；朴素 O(N²) 81.4 µs/次，**约 74×** | PR L36–37 |
| **EV-P09** | 空间哈希·动态操作 | 20 万次（50% move / 25% remove / 25% insert） | **9.31 ms** | 46.6 ns/op；动态操作后 200 次随机查询与朴素一致 | PR L38 |
| **EV-P10** | A*·短距离（本地规划） | 256²，20.2% 障碍，1000 对，octile 8–32（均值 22.8） | **median 8.6 µs**，p95 27.8 µs，max 98–101 `[波动]` | 路径均值 22.9 步；扩展 P50/P95/mean/max = 72/220/88/702；超 384 仅 5/1000（0.5%），超 2048 为 0；1000 条全合法 | PR L40 |
| **EV-P11** | A*·长距离 | 同上，octile 均值 150.5 格 | **median 381 µs**，p95 1.38 ms，max 3.29 ms | 路径均值 142.1 步；扩展 median 2525 / p95 8741 / max 19813；**超 384 为 944/1000，超 2048 为 598/1000** | PR L39 |
| **EV-P12** | 流场·单目标全图 BFS 建场（8 邻域、不穿角） | 256×256，1000 独立目标 | 建场 **median 1.96 ms**，p95 2.40 ms `[波动: 2.16–2.95]`；回溯 median 0.8 µs / p95 1.9 µs | 访问 52,145 格（最大连通分量 79.6%）；共享目标：1 建场 + 1000 回溯 median 0.5 µs / p95 1.1 µs；路径均值 141.3 步（比 A* −0.9）；**盈亏平衡 ≈5 次长距 A* 或 ≈230 次短 A*** | PR L41–42、结论 5 |
| **EV-P13** | RNG 与噪声 | 1e8 u32；1024² 噪声 | PCG32 **109.0 ms** `[波动: 104–112]`；xoshiro256** **96.3 ms** `[波动: 93–101]`；白噪声 1024² **0.895 ms**；4 倍频 value-noise fBm 1024² **40.5 ms** `[波动]` | PCG32 1.12 ns/个（0.90 G u32/s，3.58 GB/s）；xoshiro 0.96 ns/个（1.04 G u32/s，4.15 GB/s）；白噪声 1.17 G cell/s；fBm 25.7 M cell/s（38.6 ns/格）；对齐官方向量 | PR L43–46 |
| **EV-P14** | 存档·10 万实体 SoA（14 列，56 B/实体，5.34 MiB） | 5,600,090 B（手写）/ 5,600,112 B（bincode +22 B） | 手写：纯编码 **1.22 ms**（4.4 GiB/s）、纯解码 **1.38 ms**（3.9 GiB/s）；**FNV-1a 逐字节校验另占 5.52 ms（967 MiB/s）**；含校验编码 6.73 / 解码 6.90 ms `[波动]`；bincode 1.54 / 2.32 ms | 往返逐字段一致；FNV-1a 占总编码时间约 80% | PR L47–48、结论 7 |
| **EV-P15** | 实体调度·100 万条（18 B/实体，17.2 MiB，period∈{1,2,4,8,16,40}，71 桶，到期 18.3%） | 160 tick | A 全量顺序扫描 **0.705 ms/tick**（0.70 ns/实体）；B 全量+取模过滤 3.49 ms（0.20×）；B2 位掩码 2.63 ms（0.27×）；C 预分桶索引 **3.09 ms** `[波动]`（0.23×，18–19 ns/到期）；**D 分频相位分组存储 0.103 ms**（6.3×，0.56 ns/到期，较 C 约 30×） | B/B2/C/D 到期访问次数（29,262,160 次/160 tick）与最终状态逐字节一致 | PR L49–53、结论 8 |
| **EV-P16** | 原型正确性校验汇总 | 全量 3 次 | 11 单测全过；跳过==全量、并行(1/2/4/8/20)==串行、守恒、空间哈希==朴素、A* 全合法、BFS 可达集==最大连通分量、存档往返、调度 B==C==D，3 次运行全部 PASS | 证明“并行/跳过不改变结果”在纯局部规则下成立 | PR L12、L55 |

> 表注：CA 块 32×32，halo 2 格；规则为 4 邻域移动（沙下落/与水交换；水下落/侧向扩散）+ 3×3 读口消歧 + 上方第 2 格判落水；首选侧由 `(x + tick) & 1` 交替（**依赖 tick 奇偶**，这是脏块必须 2-tick 保留的根因）。

### 2.1.2 render-demo 实测总表（EV-P17…EV-P24；来源：PR §render-demo L230–L328；`【原型实测·开发机】`；RTX 3060 Laptop·Vulkan·wgpu 31.0.1·离屏无呈现·非 Bevy；详细 7 列行见台账 v1.2 §7.2.2）

| EV | 基准项 | 规模 | 实测（3 次中位） | 备注 |
|---|---|---|---|---|
| **EV-P17** | 主路径 rt640 实例化单页 Y 排序（5 draw） | 1k / 5k / 20k 精灵 + 3 层瓦片 1280×720 输出 | 串行 P50/P95/P99 **0.249/0.348/0.982**、**0.378/0.455/0.686**、**0.741/0.933/1.240** ms；CPU 合计 P95 0.181/0.262/0.639；GPU 场景 P50/P95 20k 0.136/0.138、合计 P95 0.151；1% low 1018/1457/**806** FPS；流水线 0.088/0.112/0.189 ms/帧 | 20k 覆盖 7.94 Mpix/帧=34.5×640×360；上传 960 KB/帧；CPU 分段 P95 update 0.056+sort 0.130+build 0.183+submit 0.249；**60 FPS 万级达标**；非 Bevy/无 UI/无呈现 |
| **EV-P18** | 合批/draw-call 对照 | 20k（1k/5k 辅） | 逐精灵 20,004 draw 串行 P95 **2.738** ms（CPU submit 1.985=实例化 8.0×）；4 页 Y 排序 14,990 draw **2.738**（流水线 0.921）；4 页分桶 8 draw **0.952**（跨页 Y 序失效）；不排序 0.894（仅省 0.13）；1k/5k 逐精灵 P95 0.387/0.815 | **实体图集必须单页**；4 页断批不可接受 |
| **EV-P19** | 模式对比（20k） | native1280 vs rt640 vs rt480x270 | native1280 4 draw 串行 **1.197/1.551/1.876**、GPU 合计 P95 0.507、覆盖 31.77 Mpix（31.77×）、流水线 0.483；rt480x270 5 draw 串行 **0.739/1.017/1.587**、GPU 合计 0.156、流水线 0.201；仅瓦片 N=0 串行 P50 0.180 | **RT 低分辨率+最近邻整数放大优于 native 2× 直绘**；native 仅作无 RT 降级 |
| **EV-P20** | 简化全屏光照 64/128 点光 | 20k rt640/native | rt640 L64 GPU 光照 P95 **0.125**/合计 0.275/串行 P95 1.270；L128 光照 P95 **0.263**/合计 0.413/串行 1.393；5k L64 串行 P95 0.509；native L64 光照 0.659/合计 1.165/串行 P95 2.281 | 无法线/半分辨率阴影；真实 2D 光照另测 `[待验证]` |
| **EV-P21** | 排序/实例构建微基准 | 1k/5k/20k | 写键 0.0015/0.0066/0.0280；16-bit 基数排序 0.0465/0.0586/**0.1028**；`sort_unstable` 0.0100/0.0631/0.4340；构建 48 B 实例 0.0086/0.0408/0.1788；排序+构建 **0.056/0.100/0.310** ms | 20k 基数比 std 快 4.2×；N≤3k 标准更快；满足 B6 ≤0.8 ms |
| **EV-P22** | CPU 软渲染（单线程 RGBA8） | 1k/5k/20k @640×360 与 1280×720×2 | 640×360 P50/P95 **1.74/1.80、5.39/8.07、19.15/24.28** ms（575/185/52 FPS）；1280×720×2 **8.55/11.23、22.22/29.05、75.13/82.22**（117/45/13 FPS）；0.201–0.247 Gpix/s；过绘 1.9/5.0/16.7× | 只作 ≤5k 降级/测试基准；20k 无 GPU 不可玩 |
| **EV-P23** | Bevy 0.20.1 内置 `Sprite`（B4 对照） | 1,177 瓦片+1k/5k/20k，1280×720，Msaa::Off，AutoNoVsync | 20k 最空闲 P50 **18.69**/P95 **21.19** ms、1% low **41.9** FPS（5 次中位 32.18，双峰 18.69–32.57）；5k 5.93（P95 7.78）；1k 2.70；0 1.28；Msaa 默认 Sample4 20k P95 25.4；Bevy 编译 374 s/exe 43.2 MiB | **未达 B4**（P95≤8.8 ms/1% low≥55 FPS）；比自研 wgpu 实例化串行慢 12–20×；支持 RD-05 |
| **EV-P24** | 像素级自测与正确性 | 7 项 selftest + 4 单测 + 26 配置×200 帧×3 | selftest **7/7 PASS**：2× 放大 0/921,600 不一致；两次独立渲染一致；480×270 黑边 0；瓦片 GPU vs CPU 0/230,400；Y 序/闪白/夜晚光照（0.59）；7 张截图 | B10 全量 3 次逐像素截图回归/B11 交互吸附未闭合 `[待验证]` |

### 2.1.3 script-bench 实测总表（EV-P25…EV-P28；来源：PR §script-bench L80–L171；`【原型实测·开发机】`；i7-12700H·Win11·rustc 1.100.1 release；详细 7 列行见台账 v1.2 §7.2.3）

| EV | 基准项 | 规模 | 实测（3 次中位） | 备注 |
|---|---|---|---|---|
| **EV-P25** | 单次调用延迟（n=1000） | 同一 think；n=100/1k/10k/100k | Rhai **16.17 µs**（≈21 ns/op）；wasmi **0.418 µs**；wasmtime **0.149 µs**（n=10000 0.114）；nop 0.104/0.074/0.014 µs | 3 引擎×131,072 输入 vs Rust 参考 0 不一致；Rhai 弱点缀档 |
| **EV-P26** | 每 tick 批量（N=100/1000/4000） | N 个实体各调 think | Rhai **1.66 / 16.78 / 73.50** ms；wasmi **0.049 / 0.445 / 1.474** ms；wasmtime **0.0118 / 0.123 / 0.573** ms；0.4 ms 内容量 Rhai ≈22–24、wasmi ≈810–1,085、wasmtime ≈2,791–3,390 次 | Rhai 不适合全员/高频；wasmi 可覆盖默认 200–800 实体与 100–1000 单位竞技场；wasmtime 约 3× 但冷编译重（2.6–4.4 ms/17 MB） |
| **EV-P27** | 加载/实例化/内存 | Rhai scope / wasmi 1000 / wasmtime 500 | Rhai ≈0.5 KiB/实例、200 ns；wasmi 创建 32.4 µs、**69.6 KiB/实例**；wasmtime 10.3 µs、**79.2 KiB/实例**；wasmtime 模块编译 2.58 ms；wasmi 0.007 ms | **每实体一 wasm 实例不可行**（4000 实体≈272–309 MiB）；每 worker/分区 1 实例+偏移状态区，或仅少量英雄实例 |
| **EV-P28** | 限额与确定性 | 131,072 输入；10k/50k 上限；20 次 spin | 3 引擎 0 不一致；Rhai 743 ops 最小通过、spin 212.6–323.4/1058.7–1484 µs；wasmi fuel 745–883（**首调 +2905**，Eager 后 794）、spin 3.9–5.2/19.1–26.6 µs；wasmtime fuel 658–784、spin 1.3–3.4/3.2–11.1 µs；think@10k/50k 0 错 | **wasmi 默认 LazyTranslation 首调燃料坑必须写进实现**；fuel 单价不可跨运行时比较 |

### 2.1.4 content-schema 实测总表（EV-P29…EV-P32；来源：PR §content-schema L173–L228；`【原型实测·开发机】`；i7-12700H·Win11·rustc 1.100.1 release；详细 7 列行见台账 v1.2 §7.2.4）

| EV | 基准项 | 规模 | 实测（3 次中位） | 备注 |
|---|---|---|---|---|
| **EV-P29** | 手写数据校验与诊断 | 53 生物（64 concrete）/29 规则，78.3 KiB | 0 error / 0 warning；parse 1.21 / resolve 0.83 / validate 0.34 / index 0.02 ms（wall 16.52 含冷 IO）；invalid 样本 79 error+2 warn、22 类码 | 语义错无行号（entry+path+hint）；RON 需 `implicit_some`；DSL 须改 10 处（README §7.3） |
| **EV-P30** | 500 生物 / 5,000 规则管线 | 2.79 MiB，500+26 文件 | IO **109.3**（118.0/109.3/101.2）、parse 27.0、resolve 7.1、validate 9.3、index 1.07、总 **156.5** ms；live 8.02 / peak 10.62 MiB；0 错 | IO 占 ~70%；生成+写盘 232.5 ms |
| **EV-P31** | 1,000 生物 / 20,000 规则管线 | 9.30 MiB，1000+101 文件 | IO **220.1**、parse 94.2、resolve 14.0、validate 36.2、index 5.02、总 **372.6** ms；live 27.31 / peak 33.24 MiB；0 错 | ~1.4–1.6 KiB/规则；20k 加载在启动期一次性可接受 |
| **EV-P32** | 规则匹配（100 随机查询，top5） | 500/5000 与 1000/20000 | median **7.30 µs**（P95 30.4）/ **44.6 µs**（P95 195.7）；候选 ~1400→位集 824→when 108→命中 59（20k） | 折 500 事件/tick **≈22–32 ms `[推断]`**，远超 0.5 ms 目标（40–60×）；须复合倒排/pair_cache/编译 ID/周期二次分桶 |

### 2.1.5 pixelfx 实测总表（EV-P33…EV-P35；来源：PR §pixelfx L330–L395；`【原型实测·开发机】`；Node 24.11.1 单线程·i7-12700H·Win11·rustc 对拍 1.100.1；详细 7 列行见台账 v1.2 §7.2.5）

| EV | 基准项 | 规模 | 实测 | 备注 |
|---|---|---|---|---|
| **EV-P33** | 全量自检 `check.mjs` | 244 特效 / 21 类 | **244 pass / 0 fail / 4 warn**；墙钟 3m57.7s；exit 0；4 warn 慢帧 4.4–5.3 ms | 9 类规则可作 `fx_check` 模板；须修 warn 不阻断/未查 Date/4 ms 与文档 2 ms 矛盾 |
| **EV-P34** | 每帧耗时（21 代表特效，V8 CPU） | 72×120–400×320 | 320×180 全屏 draw **2.05–3.41** / P95 3.03–6.43 ms；`nuke` 400×320 **5.05 / 15.59**（total 6.12）；小画布 0.14–1.82；composite 0.04–0.99；update ≤0.08；act draw 0.545–1.289 | JS CPU 全屏 2–4 ms 不可作运行时 → WGSL 程序化 pass；小画布 one-shot 才考虑烘焙 |
| **EV-P35** | 原始精灵表体积 + Rust 对拍 | 244 特效 / 样本 | 原始 RGBA 合计 **2,937.9 MB（≈2.94 GB）**、均值 12.04 MB、最大 nuke 132.32 MB；16:9 全屏 23 个 979.3 MB；rain PNG 2.94 MB→解码 52.73 MB；Rust `composite` `[255,102,51,255]`、Bayer `1010` 与 JS 一致 | **2.94 GB 不可整库入库**；准入 ≤2 MiB/≤32 帧/非全屏，其余 WGSL；合成公式可 1:1 移植 |

### 2.2 原型状态（2026-12-17 晚；已测与未测边界）
| 原型 | 现状 | 已覆盖 / 剩余未测 | EV-P / 处理 |
|---|---|---|---|
| `prototype/render-demo` | **已实测并落盘**：PR §render-demo L230–L328；`results/summary_table.md`、`bench_run{1..3}.json`、`selftest.json`、7 张截图、`bevy_20k_run{1..5}.json` | 已覆盖：rt640/native1280/rt480×270、1k/5k/20k、实例化/4 页/逐精灵、64/128 点光、排序微基准、CPU 软渲染、Bevy 0.20.1 对照、selftest 7/7。**未覆盖**：UI/中文、交互像素吸附（B11）、B10 全量三次逐像素截图回归、端到端含呈现/vsync、集显/WebGL2、真实法线+阴影光照、Bevy 内自研批次 | **EV-P17…P24**（台账 §7.2.2）；GAP-P02 收窄为上述剩余项 |
| `prototype/script-bench` | **已实测并落盘**：PR §script-bench L80–L171；`results/summary.txt`、`run{1,2,3}.txt`、`probe.txt` | 已覆盖：Rhai 1.27 / wasmi 2.0.6 / wasmtime 51 单次与批量延迟、加载/实例/内存、fuel/操作数限额、131,072 输入确定性。**未覆盖**：host 导入调用、多线程分区、wasmi Eager 全量回放、Lua/QuickJS、更强脚本复杂度 | **EV-P25…P28**（台账 §7.2.3）；GAP-P03 改为“已测待迁移/重访时用”；I-01 仍 C-lite deferred（`BUD-SCRIPT` 恒 0） |
| `prototype/content-schema` | **已实测并落盘**：PR §content-schema L173–L228；`results/{validate,demo-errors,gen_500_5000,run1..3}.txt` | 已覆盖：53/29 手写样例、500/5000 与 1000/20000 管线、诊断、内存、匹配。**未覆盖**：热重载、代码生成、本地化、Mod 覆盖、模板×标签展开器、规则实际执行、pair_cache/复合倒排 | **EV-P29…P32**（台账 §7.2.4）；规则匹配 0.5 ms 目标**未达标**（当前最小索引 22–32 ms/500 事件 `[推断]`） |
| `prototype/pixelfx-demo` | **已实测并落盘**：PR §pixelfx L330–L395；`check-all.log`、`bench-out.txt`、`port_check.out`、`sheetsize.mjs`；调研 `ext-research-pixelfx.md` | 已覆盖：244 全量自检、21 代表特效每帧、精灵表体积估算、Rust 对拍 composite/Bayer。**未覆盖**：244 全量逐帧基准、WGSL 移植、Painter 全量移植、ffmpeg/esbuild 路径、空闲机复测 | **EV-P33…P35**（台账 §7.2.5）；pixelfx 仅作配方/离线烘焙/门禁范本，不作运行时 |
| `prototype/mini-sim-demo` | 已实测登记为 **EV-P79…P81**（`evidence-ledger` v1.3 §7.2.6；`path-bench` 为 EV-P36…P40） | **已分配 EV-P79…P81**（原“未分配/预留 EV-P36+”已过时）；暴露合同冲突：全图 FNV 哈希 tick 使 P99 超 `GATE-09` 且远超 `STG-8` 预算、512² 活跃块比例超 `ENV-06` ≤10% 假设、CHUNK 32 vs 64、阶段序、2b/PUB 预算归属、稀疏暖层等价/哈希、计数预算缺轮转 | 登记前**不得引用其数字**；原型 owner 按 §7.3 落 EV-P、主进程按 INBOX 裁决合同冲突 |
| `wb_headless bench` | 骨架已合（CLI `bench` + `ToyDriver` 占位，`d99793a`；非生产指标；R-SA §5.8 的整机基准待真实 driver） | 《13》§8.1 命令与 JSON；四档 × C0/C1/C2；`alloc_per_step`、阶段 P95、RSS、存档峰值、实测倍率 | 正式验收唯一依据；**预留 EV-P88+**（整机四档 × 内容档基线/空闲机复测）；未登记前不得引用其数字 |

### 2.3 由实测直接得出的十条结论（R1 可直接引用）
1. **全图精算不可行**：2048² 单线程全图 CA 7.74 ms ≈ 大档整步预算（`〔R0:C-04/STG-SUM〕` 8.00 ms）的 **96.8%**；1024² 1.79 ms 占默认档 4 ms 的 **44.8%**，是 `〔R0:C-04/STG-2A〕` 常规分配（见 R0 行）的约 **6 倍**（PR 结论 1；旧“0.30 ms 预算”表述 deprecated (R0 v0.2)）。
2. **脏块跳过收益真实但取决于活跃比例**：静止 2–8 µs（约 800×）、局部笔刷 0.08–0.12 ms（24–57×）、动态期 0.41–0.98 ms（4.3–8.3×）；顶部持续降雨（粒子穿过整图，活跃块 15–29%）只有 2.6–4.8×。1024² 要进 `〔R0:C-04/STG-2A〕` 常规预算，活跃块须压到 **≤约 100/1024（≤10%）**（PR 结论 1；`C-04/DEG-01`）。
3. **2-tick 保留 + 3×3 邻块唤醒会放大活跃集**：因为规则含 tick 奇偶交替，变化块必须连续重算 2 tick，且每次变化唤醒 3×3 邻块，约“每变化 1 块 ≈ 多算 18 块”；建议规则改静态方向偏好（按格哈希）或只唤醒受影响边界，可望把活跃集再减半 `[待验证]`（PR 结论 2(a)、`[待验证]` 第 1 条）。
4. **并行拐点在 8 线程**：2/4/8/20 线程 = 1.60× / 2.8–3.0× / 4.7–5.3× / 6.4–6.9×；i7-12700H 为 6P+8E 混合核，8 线程后受 E 核与内存带宽限制。工作量 < ~0.3 ms 时 rayon 不划算（雨天 300 活跃块 8 线程仅 1.9×，0.405 ms），小阶段应串行或并入同一并行批次（PR 结论 2(b)、3）。
5. **纯局部规则 + 双缓冲按块并行与串行逐字节一致**（所有线程数下），直接支撑《02》§4 环境阶段按块并行与《12》D1 线程无关确定性（PR 结论 3、EV-P16）。
6. **空间哈希满足查询预算但重建偏紧**：半径查询 1.0–1.1 µs（《09》§10 目标 ≤2 µs）；10 万点插入 32.9 ns/点，10k 外推 0.33 ms，贴近“10k 重建 ≤0.3 ms”；move/remove/insert 46.6 ns/op（每 tick 1 万次移动 ≈ 0.47 ms）。生产应按《09》/《13》§6.1–6.2 用固定 8×8 桶 + 池化 CSR，避免 HashMap+Vec 每桶堆分配（PR 结论 4）。
7. **A* 384 节点预算只适合短距**：短距（8–32 格）median 8.6 µs、扩展 P50/P95 72/220、超 384 仅 0.5%；长距（约 150 格、20% 随机障碍）median 381 µs、扩展中位 2525，944/1000 超 384，**不可直接用于长距**。流场 256² 全图 BFS 建场 1.96 ms（p95 2.40 ms）、回溯 0.5–0.8 µs/次；**同一目标在缓存窗内 ≥5 个查询就走流场**；按 1 ms/tick 分片需 2–3 帧（PR 结论 5）。
8. **RNG 不是瓶颈，噪声每 tick 重算不可行**：PCG32/xoshiro 约 1 ns/u32（1e8 次约 0.1 s）；白噪声 1024² 0.9 ms；4 倍频 fBm 1024² 40.5 ms（38.6 ns/格）——生成期一次性可用，运行期须缓存/增量；SplitMix64 无状态流每次派生约 2–3 ns `[推断]`，2000 实体/万级事件可忽略（PR 结论 6）。
9. **存档编解码远低于峰值预算，但慢校验是陷阱**：5.34 MiB 纯编码 1.22 ms、纯解码 1.38 ms；逐字节 FNV-1a 校验单占 5.52 ms（占含校验编码 80%）。应用 CRC32/xxhash/blake3（量级 > 5 GiB/s `[待验证]`），禁止 FNV-1a 类逐字节慢校验；bincode 1.3 仅作对照且不得进 `wb_save`（PR 结论 7；ER-SF §1.3）。
10. **分频错峰的收益完全取决于存储布局**：全量顺序扫描 0.705 ms（100 万条）；全量+错峰过滤 2.6–3.5 ms（分支误预测）；预分桶索引遍历原 SoA 3.09 ms（离散访存，比全扫慢约 4×）；**按 (period, phase) 分组连续存储 0.103 ms（6.3×）**。分频实体必须相位分组存储或接受顺序全扫 + 无分支掩码（≈0.7 ms/百万），**不要**“原槽位 SoA + 到期桶下标列表”（PR 结论 8）。

### 2.3b 新原型补充结论（11–18；R1 可直接引用；均 `[原型未迁移]`）

11. **渲染主路径达标，瓶颈在 CPU 提交而非 GPU**（EV-P17–P24，RTX 3060 Laptop·Vulkan·wgpu 31·离屏无呈现·非 Bevy）：20k 精灵+3 层瓦片、rt640 实例化单页 Y 排序（5 draw）串行 P95 **0.933 ms**、1% low **806 FPS**、GPU 合计 P95 0.151 ms、CPU 合计 P95 0.639 ms；native1280 2× 直绘串行 P95 1.551 ms、GPU 0.507 ms（约为 rt640 3.3×）；**模式 B（低分辨率 RT+最近邻整数放大）应作默认管线**。逐精灵 20,004 draw 串行 P95 2.738 ms（CPU submit 1.985 ms=实例化 8.0×）；4 页 Y 排序 14,990 draw 2.738 ms；**实体图集必须单页**；不排序仅省 0.13 ms。
12. **Bevy 0.20.1 内置 `Sprite` 20k 未达 B4**（EV-P23）：最乐观 P50 18.69 / P95 21.19 ms、1% low 41.9 FPS（繁忙 31–33 ms），5k 5.93/7.78 ms；比自研 wgpu 实例化串行口径慢 12–20×；Bevy 编译约 6.2 min、exe 43.2 MiB；`Msaa` 默认 Sample4 与 Windows 高 DPI 是必须写进实现的坑。→ 20k 可见精灵必须自研 48 B 实例批（1 draw）或 LOD 压到约 2–5k。
13. **过绘上限冲突实测确认**（EV-P17/P19/P23）：20k 全可见 16×24 精灵=7.68 Mpix=34.5×640×360 虚拟屏（native 1280×720 下 31.77 Mpix/帧）；“过绘 ≤2.5× 屏幕像素”仅在可见精灵 ≤约 1,500（未扣瓦片）时成立，不能同时声称 20k 全可见+过绘 2.5×；待 10 §9.4/RENDER-04 定分档。排序：20k 基数 0.103 ms（+写键 0.028+构建 0.179=0.31 ms，满足 B6 ≤0.8 ms；比 std 快 4.2×；N≤3k 标准更快）。简化光照（无阴影/法线）远低于 1.5 ms 预算（rt640 L64/L128 GPU 0.125/0.263 ms；native L64 0.659 ms）`[待验证]` 真实阴影。CPU 软渲染 0.20–0.25 Gpix/s：20k@640×360 24.28 ms P95（52 FPS）、20k@1280×720 75 ms（13 FPS）、5k@640×360 8.07 ms（185 FPS）→只可作 ≤5k 降级/基准。
14. **脚本 VM 成本已量化（I-01/脚本预算）**（EV-P25–P28）：Rhai 单次 ≈16.17 µs（≈21 ns/op），0.4 ms 仅 ≈22–24 次/tick，1000 单位竞技场 16.8 ms/tick、4000 单位 73.5 ms/tick→**仅适合点缀档**（≤200 实体、错峰）；wasmi 单次 0.418 µs（0.4 ms ≈810–1,085 次；1000 单位 0.445 ms、4000 单位 1.474 ms）、wasmtime 0.149 µs（0.4 ms ≈2,791–3,390 次；4000 单位 0.573 ms）。**wasm 每实体一实例不可行**（wasmi 69.6 KiB、wasmtime 79.2 KiB/实例；4000 实体≈272–309 MiB）→每 worker/分区 1 实例+每实体状态区，或仅少量英雄/神话实例。限额：Rhai 操作数/两 wasm fuel 均可在 10k/50k 上限确定性中止（Rhai 0.21–1.48 ms；wasm 3.9–26.6 µs），think 全通过；**wasmi 默认 LazyTranslation 首调额外 +2905 fuel** 必须 Eager 或预热；fuel 值是运行时元数据须入档；当前 I-01 仍 C-lite deferred、`BUD-SCRIPT` 恒 0。
15. **内容加载/校验管线便宜，当前最小索引不满足规则匹配 0.5 ms 目标**（EV-P29–P32）：1000 生物/20,000 规则完整加载 372.6 ms（IO 220.1>parse 94.2>validate 36.2>resolve 14.0>index 5.02；live 27.31 MiB/peak 33.24 MiB）；500/5000 为 156.5 ms；手写 53/29 <1 ms。匹配 100 随机查询 median 7.30 µs（5k 规则）/ **44.6 µs**（20k 规则，P95 195.7）；20k 候选漏斗 ev 733+周期 666→位集 824（只滤 41%）→`when` 108→命中 59；折 500 事件/tick **≈22–32 ms `[推断]`**（0.5 ms 目标的 40–60×）→须 `(event×subject_tag)` 复合倒排/pair_cache、规范化顶层正合取、`(period,phase,subject_tag)` 二次分桶、tag/status 编译为 u16 ID/位集；DSL 必须按 README §7.3 改 10 处（含 RON `implicit_some`）。
16. **pixelfx 只作配方/离线烘焙/门禁范本，不作运行时**（EV-P33–P35）：全量 `check.mjs` 244 pass/0 fail/4 warn（3m57.7s；慢帧 4.4–5.3 ms 仅 warn，文档 2 ms 与检查器 4 ms 矛盾）；JS CPU 全屏 320×180 2–4 ms/帧、核爆 5.05/15.59 ms（中位/P95）→全屏天气/大型神力应走低分辨率 RT 的 WGSL 无状态 pass；小画布 one-shot 才考虑烘焙。**244 特效原始 RGBA 精灵表 2.94 GB 不可整库入库**（均值 12.04 MB、最大核爆 132.32 MB、16:9 全屏 23 个 979.3 MB、雨解码 52.73 MB）→准入 ≤2 MiB 解码/≤32 帧/非全屏，其余程序化；color+light 合成与 4×4 Bayer 已与 Rust 1:1 对拍（`[255,102,51,255]`/`1010`）。
17. **确定性/限额的可迁移边界**：sim-core 证明“纯局部规则+双缓冲按块并行/脏块跳过”逐字节一致（EV-P16）；script-bench 证明整数/定点逻辑三引擎单机 0 不一致、限额可确定性中止（EV-P28）；render-demo selftest 7/7 证明 2× 放大/最近邻/Y 序/GPU=CPU 瓦片/闪白/光照数值可复现（EV-P24）；content-schema 证明 Schema/RON/诊断可一次报全（EV-P29）。**均未覆盖**：生产 16 B 热层、整机 `world_hash`/线程无关（GAP-P04）、跨平台 JIT/浮点、脚本 host 导入、真实 AI/寻路成本（GAP-P09）、UI/端到端渲染（GAP-P02）、存档压缩/磁盘（GAP-P13）。
18. **R0 v0.2 预算口径**：阶段/档位预算唯一权威是 `〔R0:C-04/…〕`（8 阶段+`Publish` I/O 子步；1024² 峰值合计 4.00 ms/常规 2.32 ms；512² 2.00；2048² 8.00；PathQueue 1.0 ms/tick P95 峰值硬守卫、常规 0.20–0.40 摊销；Move 0.40 与 EV-P09 10k 移动≈0.47 ms 的残余冲突见 §5 GAP-P21/INBOX）。**实测只证明“量级与可行性”，验收只认 `wb_headless bench`（GAP-P18）与空闲机复测（GAP-P01）。**

### 2.4 证据台账 EV-P 登记行（EV-P01…P16 7 列对照；已合入 `evidence-ledger.md` v1.2 §7.2.1）
格式与 `evidence-ledger.md` §1.3 对齐：`编号 | 数字/事实 | 来源文件:行号 | 状态戳 | 口径 | 允许使用的蓝图章节 | 备注`。**台账 v1.2 已合入 EV-P01…P35 全部 7 列正式行**（EV-P01–P16 在 §7.2.1，EV-P17–P24 在 §7.2.2，EV-P25–P28 在 §7.2.3，EV-P29–P32 在 §7.2.4，EV-P33–P35 在 §7.2.5）；**真源以台账为准**，本节 EV-P01–P16 行仅作对照。

| 编号 | 数字/事实（核心值） | 来源文件:行号 | 状态戳 | 口径（构建/规则/主机/线程/样本） | 允许使用的蓝图章节 | 备注 |
|---|---|---|---|---|---|---|
| EV-P01 | CA 1024² 串行全量 1.79 ms/tick（1.71 ns/格，p95 2.47–2.71） | `synthesis/blueprint/prototype-results.md:20`；`prototype/sim-core/results/run{1,2,3}.txt:14` | 【原型实测·开发机】 | rustc 1.100.1 release（opt3/lto thin/cgu1）；i7-12700H/20T·Win11；单线程；简化沙/水 CA（3 B/格，双缓冲）；200 tick×3 次运行取中位；约 50% 背景负载 | 13 §1.4/§4；02 §4；19（元素物理量级）；26（基准） | 非生产物理；生产 16 B 热层更慢 `[待验证]` |
| EV-P02 | CA 2048² 串行全量 7.74 ms/tick（1.85 ns/格；7.74/13.22/7.45） | `prototype-results.md:25`；`run{1,2,3}.txt:30` | 【原型实测·开发机】`[波动]` | 同上；4096 块；run2 负载尖峰 | 13 §1.4/§4；02 §4；16（大档） | 占大档 8 ms 的 96.8% |
| EV-P03 | CA 1024² 脏块跳过：动态 0.408 ms（4.3×）/静止 2.1 µs/降雨 0.773 ms（2.6×）/笔刷 0.080 ms（24.5×）；活跃 161/300/39 | `prototype-results.md:21-24`；`run{1,2,3}.txt:15-20` | 【原型实测·开发机】`[波动]` | 同上；与全量逐字节一致；沉降 666 tick | 13 §4/§5/§12；02 §4；19 | 静止项波动 2.1–3.8 µs |
| EV-P04 | CA 2048² 脏块跳过：动态 0.982 ms（8.3×）/静止 8.1 µs/降雨 1.54 ms（4.8×）/笔刷 0.124 ms（57.4×）；活跃 342/600/54 | `prototype-results.md:26-29`；`run{1,2,3}.txt:31-36` | 【原型实测·开发机】`[波动]` | 同上；沉降 1301 tick | 13 §4/§5/§12；16 | 动态项 0.929/1.57/0.982 |
| EV-P05 | 并行 CA 加速 2/4/8/20 线程 = 1.60×/2.77–3.02×/4.65–5.25×/6.38–6.89×；逐字节一致 | `prototype-results.md:30-33`；`run{1,2,3}.txt:22-25,38-41` | 【原型实测·开发机】`[波动]` | 同上；rayon 1.12.0；每项 60 tick；线程池 1/2/4/8/20 | 02 §4/§5；13 §4/§12；12（D1）；11（专题） | 8 线程拐点；run2 尖峰 |
| EV-P06 | 并行 CA+脏块跳过（8T，降雨）0.405/0.752 ms（较串行跳过 1.9×/2.05×） | `prototype-results.md:34`；`run{1,2,3}.txt` 对应行 | 【原型实测·开发机】 | 同上；活跃 300/600 | 13 §4/§5；02 §4 | <0.3 ms 阶段并行不划算 |
| EV-P07 | 空间哈希构建 10 万点 3.29 ms（32.9 ns/点） | `prototype-results.md:35`；`run*.txt:45` | 【原型实测·开发机】`[波动]` | FxHashMap<u64,Vec<u32>>，cell=16，世界 1024² | 09 §10；13 §6.1/§6.2 | 非 CSR；10k 外推 0.33 ms |
| EV-P08 | 空间哈希半径查询 1.03–1.11 µs/次（2 万次 r∈[4,24]）；朴素 81.4 µs（74×） | `prototype-results.md:36-37`；`run*.txt:47-48` | 【原型实测·开发机】 | 平均命中 67.8、候选 193 | 09 §10；13 §6.1；05 §2 | 满足 ≤2 µs 目标 |
| EV-P09 | 空间哈希动态操作 20 万次 9.31 ms（46.6 ns/op） | `prototype-results.md:38`；`run*.txt:49` | 【原型实测·开发机】 | 50% move/25% remove/25% insert；查询与朴素一致 | 09 §2/§10；13 §6.1 | 1 万次移动 ≈0.47 ms |
| EV-P10 | A* 短距（8–32 格）median 8.6 µs、p95 27.8 µs；扩展 P50/P95 72/220；超 384 仅 0.5% | `prototype-results.md:40`；`run*.txt:57` | 【原型实测·开发机】`[波动]` | 256²、20.2% 障碍、1000 对、BinaryHeap+懒删除+epoch、octile 10/14、不穿角 | 09 §4/§10；05 §2.4/§3；13 §6.6 | 支撑 384 节点预算 |
| EV-P11 | A* 长距（均值 150.5 格）median 381 µs、p95 1.38 ms；扩展中位 2525；超 384 944/1000 | `prototype-results.md:39`；`run*.txt:55` | 【原型实测·开发机】 | 同上；长距 octile≥48 | 09 §4/§6/§7；13 §6.6 | 长距须流场/分层 |
| EV-P12 | 流场 256² BFS 建场 median 1.96 ms、p95 2.40 ms；回溯 0.5–0.8 µs；共享目标 0.5 µs | `prototype-results.md:41-42`；`run*.txt:58-60` | 【原型实测·开发机】`[波动]` | 8 邻域不穿角；1000 独立目标；访问 52,145 格；BFS 可达集==最大连通分量 | 09 §6/§10；13 §6.6；05 §3 | 盈亏平衡 ≈5 次长距 A*；生产 Dijkstra 更慢 `[待验证]` |
| EV-P13 | RNG PCG32 109 ms/1e8 u32（1.12 ns/个）、xoshiro256** 96.3 ms；白噪声 0.895 ms；fBm 4 倍频 40.5 ms | `prototype-results.md:43-46`；`run*.txt:5-9` | 【原型实测·开发机】`[波动]` | 自实现；对齐官方向量；1024² | 12 §2；03 §3.1；13 §1.4 | fBm 只可生成期用 |
| EV-P14 | 存档 10 万实体/5.34 MiB：纯编 1.22/纯解 1.38 ms；FNV-1a 另 5.52 ms；bincode 1.54/2.32 ms | `prototype-results.md:47-48`；`run*.txt:64-68` | 【原型实测·开发机】`[波动]` | SoA 14 列 56 B/实体；内存内往返；不含磁盘/压缩 | 12 §6/§7；13 §6.5/§8 | 禁 FNV-1a；bincode 不进 wb_save |
| EV-P15 | 调度 100 万条：A 0.705 ms；B 3.49；B2 2.63；C 3.09；D 0.103 ms（6.3×，较 C 约 30×） | `prototype-results.md:49-53`；`run*.txt:71-76` | 【原型实测·开发机】`[波动]` | 18 B/实体、17.2 MiB、period∈{1,2,4,8,16,40}、到期 18.3%、160 tick | 13 §5；02 §3.3；05 §1.4；04（分频） | 相位分组存储是前提 |
| EV-P16 | 原型 11 单测全过；跳过==全量、并行==串行、守恒、哈希==朴素、路径合法、BFS==最大连通分量、往返、B==C==D 全 PASS | `prototype-results.md:12,55`；`run*.txt` 各校验行 | 【原型实测·开发机】 | 3 次完整运行 | 02 §5；12 §2；14（测试模板）；13 §12 | 仅覆盖原型范围 |

**号段规则（v1.1）**：EV-P01…P16＝sim-core；EV-P17…P24＝render-demo；EV-P25…P28＝script-bench；EV-P29…P32＝content-schema；EV-P33…P35＝pixelfx；**EV-P36…P87**＝v1.3 新增 13 个原型（path-bench、weather-elem、save-bench、ai-bench、economy-bench、worldgen-bench、lod-catchup、net-loopback、artqa、render-ext、mini-sim-demo、ecosystem-bench、multiscale-pyramid）；**预留 EV-P88+**＝`wb_headless bench` 四档 × 内容档正式基线/空闲机复测。**不得把 EV-P 回填到 EV-01…EV-99**（`evidence-ledger.md` §1.1）。

### 2.5 原型实测汇总索引（EV-P01…EV-P35；真源=`evidence-ledger.md` v1.2 §7.2）

> 本表只做号段—原型—来源—允许引用章节的索引，**不复制数字**；逐项 7 列登记、口径、允许章节与备注以台账 §7.2.1–§7.2.5 为唯一真源；PR=`synthesis/blueprint/prototype-results.md`。

| EV-P 号段 | 原型 | 主题 | 真源（台账 §7.2） | 原始结果/日志 | PR 节 | 主机/口径要点（引用必带） |
|---|---|---|---|---|---|---|
| **EV-P01…P16** | sim-core | CA 全图/脏块/并行、空间哈希、A*/流场、RNG/噪声、存档、分频调度、正确性 | `evidence-ledger.md` §7.2.1 | `prototype/sim-core/results/run{1,2,3}.txt` | PR L7–L78 | i7-12700H/20T·Win11·rustc 1.100.1 release；单线程（并行 CA 用 rayon）；3 次中位；约 50% 背景负载；简化 3 B/格 CA |
| **EV-P17…P24** | render-demo | 主路径 1k/5k/20k、合批/draw call、native/rt480/rt640、光照 64/128、排序微基准、CPU 软渲染、Bevy 0.20.1 对照、selftest | §7.2.2 | `prototype/render-demo/results/{summary_table.md,bench_run{1,2,3}.json,selftest.txt,selftest.json,bevy_20k_run{1..5}.json,screenshot_*.png}` | PR L230–L328 | RTX 3060 Laptop（Vulkan/wgpu 31.0.1）·i7-12700H·Win11；离屏 `poll(wait)` 无呈现；非 Bevy（Bevy 对照含窗口）；3 次中位；32 并发背景负载 |
| **EV-P25…P28** | script-bench | 单次调用、每 tick 批量、加载/实例/内存、限额与确定性 | §7.2.3 | `prototype/script-bench/results/{summary.txt,run{1,2,3}.txt,probe.txt}` | PR L80–L171 | i7-12700H/20T·Win11·rustc 1.100.1 release；单线程；Rhai 1.27/wasmi 2.0.6/wasmtime 51；3 引擎×131,072 输入对拍；3 次中位；后台负载（run3 慢 10–40%） |
| **EV-P29…P32** | content-schema | 手写数据与诊断、500/5000 与 1000/20000 管线、规则匹配 | §7.2.4 | `prototype/content-schema/results/{validate.txt,demo-errors.txt,gen_500_5000.txt,run{1,2,3}.txt}` | PR L173–L228 | i7-12700H/20T·Win11·rustc 1.100.1 release；单线程；serde+ron（`implicit_some`）；计数分配器；3 次中位×100 查询；后台负载未隔离 |
| **EV-P33…P35** | pixelfx | 244 全量自检、21 特效每帧耗时、精灵表体积估算、Rust 对拍 | §7.2.5 | `prototype/pixelfx-demo/{check-all.log,bench-out.txt,port_check.out,bench.mjs,sheetsize.mjs,port_check.rs}`；`ext-research-pixelfx.md` | PR L330–L395 | i7-12700H/20T·Win11；Node 24.11.1 V8 单线程（+rustc 1.100.1 `-O` 对拍）；JS CPU 逐像素；21/244 抽样；估算非实测表；背景负载 |
| **EV-P36…P40** | path-bench | 8×8 CSR 空间桶、A* poll 分帧（地形代价）、Dijkstra 流场、PathQueue、确定性 | `evidence-ledger.md` §7.2.6 | `prototype/path-bench/results/run{1,2,3}.txt` | PR L483–L580 | i7-12700H/20T·Win11·rustc 1.100.1 release；单线程；3 次中位；后台负载；RectGrid 1024²/2048²、20% 障碍、地形代价 10–22；15 测试 |
| **EV-P41…P45** | weather-elem-bench | 2b 网格物理、粗格空气/热、天气错相、灾害 FSM、确定性与内存 | §7.2.6 | `prototype/weather-elem-bench/results/run{1,2,3}.txt` | PR L583–L588 + 分卷 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载；ElemChunk 32×32、24 ElemKind、15 反应、CELL=4 10 B；41 单测+5 集成 |
| **EV-P46…P49** | save-bench | 标量 BLAKE3 world_hash、地形 RLE、整档体积/编解码、回放/迁移/测试 | §7.2.6 | `prototype/save-bench/results/{run{1,2,3},summary,tests}.txt` | PR L470–L481 + 分卷 | i7-12700H/20T·Win11；std-only 单线程；自写标量 BLAKE3；3 次中位；后台负载；合成 1024²/2048²、20k/100k 实体；18 单测 |
| **EV-P50…P55** | ai-bench | 效用 AI、规则位集索引、JobClaim、4096 桶时间轮、LifeEvent、集成确定性 | §7.2.6 | `prototype/ai-bench/results/{run{1,2,3},summary}.txt` | PR L590–L595 + 分卷 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载 10–40%；零浮点/零 HashMap/零 unsafe；10 单测 |
| **EV-P56…P60** | economy-bench | 每 tick/40t 经济周期、价格微基准、稳态、冲击恢复、确定性 | §7.2.6 | `prototype/economy-bench/results/{run{1,2,3},summary}.txt` | PR L598–L603 + 分卷 | i7-12700H/20T·Win11；std-only 单线程；全整数/Q12；100k tick；3 次中位；25 测试 |
| **EV-P61…P64** | worldgen-bench | 17 步生成耗时、内存、确定性/不变量/金值、12 条缺口 | §7.2.6 | `prototype/worldgen-bench/results/run{1,2,3}.txt` | PR L613–L618 + 分卷 | i7-12700H/20T·Win11；std-only 单/8T；3 次×3 重复中位；后台负载；16 B 热层；128-bit 哈希；26 单测 |
| **EV-P65…P67** | lod-catchup-bench | Active/BG 积分、catch_up、迟滞、误差界、观察者一致性 | §7.2.6 | `prototype/lod-catchup-bench/results/{run{1,2,3},tests}.txt` | PR L605–L610 + 分卷 | i7-12700H/20T·Win11；std-only 整数/Q12；单线程；32 并发负载；3 次中位；28 单测 |
| **EV-P68…P70** | net-loopback-bench | 锁步微基准/带宽/丢包、失步→Resync、重连、时间控制、确定性 | §7.2.6 | `prototype/net-loopback-bench/results/{run{1,2,3},summary,tests}.txt` | PR L692–L697 + 分卷 | i7-12700H/20T·Win11；std-only；进程内 loopback；3 次中位；1024 格+64 单位；42 测试 |
| **EV-P71…P73** | artqa-pipeline | artgen/artqa/pack_atlas/ci/bench（4,060 帧端到端、图集、坏夹具） | §7.2.6 | `prototype/artqa-pipeline/results/{run1..3,median}.txt / .json` | PR L627–L689 | Node v24.11.1 单进程零 npm；i7-12700H/20T·Win11；3 次中位；后台负载；53 测试 |
| **EV-P74…P78** | render-demo 扩展（render-ext） | B5 48 B 实例批、B8 场景、B9 字体/UI、B10 容差、B11/B12 光照/FX、U24 缩放 | §7.2.6 | `prototype/render-demo/results/{render-ext_run{1,2,3}.json,render-ext-zoom_run{1,2,3}.json,render-ext-summary.md,ext_selftest.txt}` | PR L620–L625 + 分卷 | RTX 3060 Laptop·Vulkan/wgpu 31.0.1·离屏无呈现；i7-12700H·Win11；3 次中位；32 并发负载；7 单测+9/9 自测 |
| **EV-P79…P81** | mini-sim-demo | 默认回归、512 实体基准（P95/P99/内存/阶段/计数预算）、L1 确定性 | §7.2.6 | `prototype/mini-sim-demo/results/*.json` | PR L401–L468 | i7-12700H/20T·Win11；std-only 单线程；3 次试验中位；后台负载；23 单测；16 B 热层/简化 5 步生成 |
| **EV-P82…P84** | ecosystem-bench | 稳定性 S1–S5、每 tick 性能矩阵/微基准、确定性与测试 | §7.2.6 | `prototype/ecosystem-bench/results/{run{1,2,3},summary}.txt` | PR L700–L705 + 分卷 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载 10–40%；38 测试 |
| **EV-P85…P87** | multiscale-pyramid | 摘要金字塔/dirty、小地图、ZoomLadder、Detail/ChunkDelta、CatchUpBatcher、4096² 推算 | §7.2.6 | `prototype/multiscale-pyramid/results/{run{1,2,3},median,tests}.txt` | PR L708–L713 + 分卷 | i7-12700H/20T·Win11；std-only 单线程；32 并发负载；3 次中位；33 单测；4096² 仅 `[推算]` |
| **EV-P88+（预留）** | `wb_headless bench` / 空闲机复测 | 整机四档 × C0/C1/C2、阶段 P95/RSS/存档峰值/实测倍率；空闲机复测 | 待登记 | 待产出 | 未登记 | 未登记前**不得引用**任何数字 |

---

## 3. 世界规模预算表（512² / 1024² / 2048²）

### 3.1 内存预算（按 A-01/A-02 修正后的分层口径）
口径来自 `research-worldgen-climate-gridphysics.md` §1.1.2–1.1.5、§2.2 与 `CONFLICT_ADJUDICATION.md` A-01/A-02：**每格 16 B 只是“热层”**（`biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + flags u8 + flow_dir u8 + resource u8 + state u8` = 16 B，`state` 为火/冰唯一权威，`rsv` 已删）；`grazed/recover`（2 B/格最坏）、元素层 `ElemChunk`（4.125 B/格，仅分配块，A-02 记 4 B/格）、领土层（5 B/格，仅有聚落块）在**暖层**按块可选分配；`ClimateGrid`（`C=clamp(size/4,128,256)`，9 B/粗格）、`AirField/HeatField`（粗格 CELL=4，双缓冲）、`shadow`（1 B/格派生，不存档）、`NPP` 属**冷层/派生缓存**。

| 尺寸 | 格数 n | chunk 数（32×32） | 热层 16 B/格 | 块元数据 **168 B/块**（D45 已裁，v0.4 生效；旧 156 B 名义/152 B 旧实测为名义值） | 暖层最坏 grazed+recover 2 B/格 | 元素层最坏 4 B/格（仅分配块） | 冷层/粗格场（Air+Heat 双缓冲 CELL=4） | 粗格气候 ClimateGrid | 典型稳态合计（R-WG） | 全暖层最坏合计（本稿加总） | 《13》§1.3 稳态内存上限 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **512²** | 262,144 | **256**（16×16） | **4 MiB** | 42 KiB | 0.5 MiB | 1 MiB | 128²×12 B×2×2 ≈ **0.75 MiB** | 128²×9 B ≈ 144 KiB | ≈ 5–6 MiB | ≈ 6.4 MiB | ≤ 192 MiB（小档） |
| **1024²** | 1,048,576 | **1,024**（32×32） | **16 MiB** | 168 KiB | 2 MiB | 4 MiB | 256²×12 B×2×2 ≈ **3 MiB** | 256²×9 B ≈ 576 KiB | ≈ 18–22 MiB | ≈ 25.8 MiB | ≤ 512 MiB（默认档） |
| **2048²** | 4,194,304 | **4,096**（64×64） | **64 MiB** | 672 KiB | 8 MiB | 16 MiB | 512²×12 B×2×2 ≈ **12 MiB** | 256²×9 B ≈ 576 KiB | ≈ 72–90 MiB | ≈ 101 MiB | ≤ 1 GiB（大档）/ ≤ 2 GiB（压力档） |
- **块元数据口径（2026-12-18，docs-chunk168-sync；D45 已裁）**：`C-04/MEM-05` 块元数据为 **168 B/块**（D45 C-15/Q-13 已裁，v0.4 生效）；v0.3.2 原文 156 B/块 与 game main `9a12f0e` 旧快照实测 `ChunkMeta`=152 B（`Chunk`=16 KiB+152 B=16,536 B，编译期断言 `size_of::<ChunkMeta>()==152`）均为名义值；本表按 168 B/块计：512² 42 KiB、1024² 168 KiB、2048² 672 KiB（旧名义 39/156/625 KiB；按旧 152 B 实测为 38/152/608 KiB）；代码侧按 v0.4 对齐 168 B 由实现/发布任务承接。

- **口径纠正**：旧《13》“16 B/格、2048² 64 MiB”只覆盖热层；按 A-01，2048² 热层 64 MiB + 暖层最坏 8+16 MiB + 粗格场 12 MiB ≈ 101 MiB 上限（典型 72–90 MiB），仍远低于 1 GiB 上限。领土暖层 5 B/格仅在聚落块分配（全图铺满才 +20 MiB @2048²，实际不会）。元素层典型 <5%（<0.8 MiB @2048²），最坏值假设全图铺满（R-WG §1.1.5 注）。
- **生成期临时内存**（草案 03 §2.2、R-WG §2.2）：峰值 20 B/格（512² ≈5 MiB、1024² ≈20 MiB、2048² ≈80 MiB），分阶段释放，不入稳态。
- **实体与索引（估算，SA-38；原型 56 B/行仅作存档对照）**：具名个体约 160–240 B/人 → 2,000 人 ≈ 0.3–0.5 MiB、8,000 人 ≈ 1.3–1.9 MiB、20,000 人 ≈ 3.2–4.8 MiB；动物约 64–96 B/只；规则约 64 B/条（C2 档 10,000 条 ≈ 0.6 MiB）。8×8 CSR 桶：1024² 共 128×128=16,384 桶，`offsets` u32 ≈ 64 KiB + `members` 4 B/实体；每块存在位图 6 层×1024 bit = **768 B/chunk**（6×128 B；R0 v0.3.1 T-02 勘误：原 96 B/chunk 为算术误）→ 1024² 约 **768 KiB**、2048² 约 3 MiB；CSR 6 层 `starts` 384 KiB@1024²（Ground 单层 64 KiB）；流场缓存上限 8 场 × ≈320 KB ≤ 2.6 MB（R-SA §4.9）；路线缓存 2,048 条 / 路点 524,288 上限（《09》§1.2）。
- **内存结论**：三档内存都远低于上限，**内存不是三档的瓶颈**；真正压力在 ① 单步算力（CA/环境、AI、寻路）；② 存档大小（见下）与读档峰值；③ 渲染纹理/过绘。
- **存档大小缺口**：原型 EV-P14 只测 10 万实体 SoA = 5.34 MiB（56 B/行）。但 1024² 热层未压缩就有 16 MiB，而《13》§1.3 默认档存档上限 ≤ 8 MiB（2048² 热层 64 MiB vs 大档上限 32 MiB）→ **地形热层必须 RLE/分块压缩或稀疏编码才能进上限**；压缩耗时与压缩后体积未实测（GAP-P13）。按 56 B/行外推，8 MiB 可容纳约 14 万同规模实体 `[推断]`；默认档（2000 具名 + 2 万乡民、行更轻）宽裕，压力档 20 万实体必须冷热分离/分页/压缩（PR 结论 7）。

### 3.2 每 tick 时间预算：10 Hz 逻辑刻与倍率换算
1× = 10 tick/s → 每 tick 墙钟 100 ms；倍速只是“每帧多跑整数 tick”（《13》§1.2/§3）：

| 档位 | 步/秒 | 每步预算（含快照发布） | 说明 |
|---|---:|---:|---|
| 1× | 10 | 100 ms | 留给读档、生成、存档等一次性开销 |
| 10× | 100 | 10 ms | 必须稳定（《01》§3） |
| 25× | 250 | 4 ms | 与 1024² 默认档单步 P95 目标相同，是设计上限 |
| 50× | 500 | 2 ms | 需活跃块 + 分频把远区成本压到近零 |
| 100× | 1,000 | 1 ms | 尽力：只对活跃块精算、其余积分推进，HUD 报实测倍率 |

单步 P95 目标（《13》§1.3）：小 512² ≤2 ms（P99 ≤4）；默认 1024² ≤4 ms（≤8）；大 2048² ≤8 ms（≤16）；压力 2048² ≤12 ms（≤24，尽力）。**注意**：100 ms/tick 是 1× 的墙钟预算；4/8/12 ms 是“能在 10×/25×/50× 稳定跑”的设计目标，两者不要混写。

### 3.3 1024² 默认档 8 阶段单步预算（R0 v0.2 权威；整步 P95 4 ms / P99 ≤8 ms）vs 实测

> **同步声明（v1.1，2026-12-17）**：本节 v1.0 的“旧 9 步预算表”已**废弃（deprecated (R0 v0.2)）**。预算数字的**唯一权威**是 `CONTRACTS-R0.md` v0.2 §4.2/§4.2.1（`〔R0:C-04/STG-1…STG-SUM〕`，commit d84c175）：**8 阶段 + `Publish` I/O 子步**（`C-02/STAGE-IO`，非第 9 阶段）；**1024² 峰值合计 4.00 ms、常规 2.32 ms；512² 峰值 2.00 ms、2048² 峰值 8.00 ms**（`〔R0:C-04/STG-SUM〕`）；PathQueue **1.0 ms/tick P95 为峰值上限/硬守卫**、常规 0.20–0.40 ms 摊销（`〔R0:C-04/STG-4P/GATE-08〕`）。**本表不再复制/改写预算数字**；需引用时写 `〔R0:C-04/STG-x〕` 并回读 R0 行；旧 PB 行号（§3.3 原 10 行、§4 修订 #1–#16）保留供旧引用解析，但旧数值（0.30/0.50–0.60/1.00/0.80/0.25/0.60/0.40/0.20/0.40 与“叠加 2b 后 4.5–4.6 ms”）**一律不得再引用**。

| 阶段（R0 行） | 可并行 | 预算（唯一权威） | 实测/推算（`【原型实测·开发机】`/`[推算]`；数字来源 EV-Pxx） | 判定与达标条件（R0 v0.2 口径） |
|---|---|---|---|---|
| 1 Command（`〔R0:C-04/STG-1〕`） | 否 | 见 R0 行 | 无直接实测；量级 <0.01 ms `[推断]` | 待 `wb_headless bench` 确认（GAP-P18） |
| 2a Environment（火/水/天气/灾害/气候/积分/风场；`〔R0:C-04/STG-2A〕`） | 是（按块） | 见 R0 行（常规/峰值两列） | 1024² CA 全图串行 **1.79 ms**（EV-P01，**禁止常态**）；8T 全图 0.404 ms（EV-P05）；脏块动态 0.408 ms、笔刷 0.080 ms、降雨 0.773 ms（EV-P03）；2048² 全图 7.74 ms（EV-P02） | **全图不可行**；常规活跃块 ~0.3–0.6 ms；须脏块跳过（静态/笔刷 24–57×）或 8T 并行（仅阶段 ≥0.3 ms；EV-P05/P06）；超 R0 STG-2A 峰值触发降级（`C-04/DEG-01`）；生产规则更重 `[待验证]` |
| 2b Environment：元素层+粗格空气/热场（`grid_physics`；`〔R0:C-04/STG-2B〕`） | 是（按块） | 见 R0 行（`[推算，待实测 GAP-P15]`） | 估算：64k 活跃元素格 × 10–20 ns/格 = 0.6–1.3 ms `[推断，待实测]`；粗格场 ≤16k 单元/tick（`〔R0:C-04/ENV-02〕`） | 偏紧：需“静止格跳过 + 元素格上限 64k + 超限轮转欠账 `elem_backlog`”（`C-04/DEG-02`）；2b 已纳入 R0 的 2a+2b 环境合计并从其余阶段重分配保持峰值合计 4.00（旧“4.5–4.6 ms”算法作废） |
| 2 Environment 合计（2a+2b；`〔R0:C-04/STG-2〕`） | 是 | 见 R0 行 | — | R0 已吸收 2b；`C-04/DEG-01/02` |
| 3 Perception（`〔R0:C-04/STG-3〕`） | 是（按分区） | 见 R0 行（v0.2 峰值已由 v0.1 的 1.00 重分配至 R0 行值） | 空间查询 1.03–1.11 µs/次（EV-P08）。外推：2,000 可见个体每 tick 全查 ≈ **2.1–2.2 ms**；按分频 2–4 摊平 ≈ 0.5–1.1 ms/tick `[推算]` | 必须：感知分频 2–4 + 相位错开 + 每 tick 查询上限 ≤1,500 次（超限 deferred）+ CSR 桶替代 HashMap（`C-04/DEG-06`）；超 R0 峰值触发降级 `[待验证]` |
| 4 Planning（AI/规则/路径共享预算；`〔R0:C-04/STG-4〕`＝`STG-4U` 效用/规则 + `STG-4P` 路径） | 是（按分区） | 见 R0 行（4u 与 4p 子项见 `STG-4U/STG-4P`；PathQueue 1.0 ms 峰值硬守卫 `GATE-08`、常规 0.20–0.40 摊销） | 短 A* median 8.6 µs / p95 27.8 µs（EV-P10）；长 A* median 381 µs（EV-P11）；流场 256² 建场 1.96 ms → 1 ms/tick 分片 2–3 帧、共享目标回溯 0.5 µs（EV-P12）；规则匹配 20k 规则 44.6 µs/查询（EV-P32，当前最小索引） | **GAP-P17 已按 R0 v0.2 §4.2.1 关闭**（旧“规划 0.80 + 路径冲突”作废）；同 tick 规则/路径同时达峰超出 R0 STG-4 的部分必须降级分帧（`C-04/DEG-03/04/05`）；靠路径缓存/流场/raycast 快路径/闲逛降级；AI 真实成本未测（GAP-P09） |
| 5 Adjudicate（`〔R0:C-04/STG-5〕`） | 否 | 见 R0 行 | 无实测；2,000 意图稳定排序 <0.05 ms `[推算]` | 待整机确认（GAP-P18） |
| 6 Move（移动/保管/战斗/Deferred；`〔R0:C-04/STG-6〕`） | 否 | 见 R0 行（PB 原 commit 0.60 已 deprecated） | 空间动态操作 46.6 ns/op（EV-P09）→ 2,000 具名移动 ≈ **0.093 ms**；10,000 移动 ≈ **0.47 ms** | **残余冲突**：10,000 移动/tick ≈0.47 ms > R0 Move 峰值 0.40 ms（GAP-P21/INBOX）；只对具名/可见个体逐格移动，2,000 具名远低于预算；抽象人口不逐人移动 |
| 7 Cycle（家庭/聚落/生态/政权/经济/文化/宗教/战争；`〔R0:C-04/STG-7〕`） | 否（内部可并行） | 见 R0 行（PB 原 0.40 已 deprecated） | 调度 D 0.103 ms/百万到期 18.3%（EV-P15）→ 2 万–20 万实体 <0.02 ms；真实成本在每个到期实体的 AI 工作量 `[推断]` | 分频注册表（C-11）统一周期；相位分组存储；真实实体工作量 `[待实测 GAP-P09]` |
| 8 Event（归档/哈希/存档编解码，不含磁盘；`〔R0:C-04/STG-8〕`） | 否 | 见 R0 行（PB 原 0.20 已 deprecated） | 存档 10 万实体/5.34 MiB：纯编 1.22/纯解 1.38 ms（EV-P14，内存内往返，不含磁盘/压缩） | 环形缓冲 + 冷分页；`C-04/DEG` 无关；压缩/磁盘 `[待实测 GAP-P13]` |
| Publish I/O 子步（`〔R0:C-04/STG-PUB〕`；非第 9 阶段） | 否 | 见 R0 行（PB 原 publish 0.40 已 deprecated） | 无实测；主线程快照同步 ≤1.5 ms 另计（`〔R0:C-04/RENDER-02〕`） | 只发脏 ID，三缓冲；`[待实测]` |
| **合计**（`〔R0:C-04/STG-SUM〕`） | | **见 R0 行**：1024² 峰值 4.00 ms / 常规 2.32 ms；512² 峰值 2.00 ms；2048² 峰值 8.00 ms（`[设计冻结]`，验收 `GATE-09`） | 阶段 P95 之和 > 整步 P95 属正常（不同 tick 达峰）；整步 P95≤4.00/P99≤8 ms 为准 | 不同 tick 达峰允许阶段之和短时超过 4.0 ms；同 tick 同时达峰须按 R0 §4.2.3/§4.7 降级分帧（`C-04/DEG-07`）；**验收只认 `wb_headless bench`（GAP-P18）** |

**旧 9 步预算行（全部 `deprecated (R0 v0.2)`；保留 PB §3.3 行标签以便旧引用定位，禁止再引用其数值）**：

| PB §3.3 旧行（v1.0） | 旧值（deprecated (R0 v0.2)） | 取代它的 R0 v0.2 行 |
|---|---|---|
| 1 apply_commands | 0.05 ms | `〔R0:C-04/STG-1〕` |
| 2a environment | 0.30 ms | `〔R0:C-04/STG-2A〕` |
| 2b grid_physics（“新增待裁”） | 0.50–0.60 ms | `〔R0:C-04/STG-2B〕`（纳入 2a+2b 合计，`〔STG-2〕`） |
| 3 perception | 1.00 ms | `〔R0:C-04/STG-3〕` |
| 4 planning | 0.80 ms（路径 ≤0.50+效用 ≤0.30；“预算冲突待裁 GAP-P17”） | `〔R0:C-04/STG-4/STG-4U/STG-4P〕`；GAP-P17 已关闭 |
| 5 adjudicate | 0.25 ms | `〔R0:C-04/STG-5〕` |
| 6 commit | 0.60 ms | `〔R0:C-04/STG-6〕` |
| 7 cycles | 0.40 ms | `〔R0:C-04/STG-7〕` |
| 8 events | 0.20 ms | `〔R0:C-04/STG-8〕` |
| 9 publish | 0.40 ms | `〔R0:C-04/STG-PUB〕`（I/O 子步） |
| 合计（旧） | 4.00 ms；叠加 2b 后 4.5–4.6 ms | `〔R0:C-04/STG-SUM〕`（4.00 ms；2b 已吸收） |

> 注：R0 v0.2 在 commit d84c175 把 v0.1 的“规划 1.00＝0.30+0.70 / 环境 0.80＝0.30+0.50 / 感知 0.75 / 周期 0.35”回退为当前 R0 表值（`CONTRACTS-R0.md:650-655,757,829`）。若某章/专题按旧版 R0 写了 1.00/0.70，以现行 R0 表行与 `STG-*` 为准并回改（见 `synthesis/qa/perf-sync-v02-log.md` 与 INBOX）。

### 3.4 各子系统预算分配与实测对照（三档汇总；预算列只引 R0 行，实测列引 EV-P）
| 子系统 | 512² 峰值 | 1024² 常规 / 峰值 | 2048² 峰值 | 实测依据 / 说明 |
|---|---|---|---|---|
| CA/环境 2a | `〔R0:C-04/STG-2A〕` 512 行 | `〔R0:C-04/STG-2A〕` | `〔R0:C-04/STG-2A〕` 2048 行 | EV-P01–P06。实测：1024² 全图 1.79 ms、脏块 0.08–0.77 ms、8T 全图 0.404 ms；2048² 全图 7.74 ms、脏块 0.124–1.54 ms、8T 1.38 ms；512² 全图外推 ≈0.45 ms `[推算]`。2048² 只有 8T 全量或脏块能落进量级，全图串行绝无可能；旧 PB 0.30/0.60 数字 deprecated (R0 v0.2) |
| 气候（粗格） | 粗格 128²；赛季重建 <2 ms/100 tick `[推断]`（R-WG §3.4） | 粗格 256²；每 100 tick 重建 <2 ms `[推断]`；每 tick 活跃粗格 ≤16k | 粗格 256²（1/64）；每 tick 活跃粗格 ≤32k | `〔R0:C-04/ENV-05〕`；R-WG §2.2/§3.4/§4.10；粗格把气候成本降约 16× 或 64×；待实测（GAP-P15） |
| 生态 | 分频（周期 4 或 10，待 C-11 注册表统一），`chunk_index % 4` | 同左；植被再生每 10 tick 仅活跃块（草案 04 §1.1） | 同左 | 成本并入 cycles/environment；**ecosystem-bench 已实测（EV-P82–P84，`[原型未迁移]`）：1024² 外推 1.8–2.5 ms/tick（超 STG-7 0.30 的 6–8×）、月度慢层 ≈18–19 ms 尖峰、NPP 1024² ≈2.4 ms；R-3 已裁：独立子预算 ECOLOGY ≤0.35 / VEG(+GRAZE) ≤0.25 / CLIMATE/NPP ≤0.30（合计 0.9–1.0 ms）+ 慢层 40 tick 分 8 片 + NPP 2.5–3 ms/季 + LOD 降频 4→10/20 tick（R0 v0.4 候选）** |
| AI（可见个体 ≤2,000，C-01） | `〔R0:C-04/STG-3/STG-4〕` 512 行；≤500 具名 | `〔R0:C-04/STG-3/STG-4〕`；≤2,000 具名；L0 感知 1–2 tick、规划每 tick；HTN ≤128/tick | `〔R0:C-04/STG-3/STG-4〕` 2048 行；≤8,000 具名但 L0 上限仍按活跃块/可见 ≤2,000–5,000；其余 L1/L2/L3 | 效用+Job+FSM；每 tick 评估次数上限（如 20k 次/tick，超限 deferred 可见，R-SA §2.5）；**真实 AI 成本未测（GAP-P09）**；EV-P32 规则匹配 20k 规则 44.6 µs/查询（当前最小索引 500 事件≈22–32 ms `[推算]`，不满足 0.5 ms 目标）；EV-P25–P28 脚本 VM 成本（未启用） |
| 寻路 PathQueue | `〔R0:C-04/GATE-08〕` 守卫 | **1.0 ms/tick P95 峰值上限/硬守卫**（常规 0.20–0.40 ms 摊销、规划内峰值子预算见 `〔R0:C-04/STG-4P〕`；旧“规划 0.80/路径 ≤0.50 冲突”已 deprecated） | 1.0 ms/tick P95 峰值守卫（不随地图放大；靠流场/分层） | 参数：`SLICE_EXPANSIONS=64`、A* 384/2048、`MAX_PENDING_REQUESTS=4096`、每实体在途 ≤1、退避 5–60 tick、黑名单 180 tick、`FLOW_CACHE_MAX=8`（R-SA §4.9）。实测短 A* 8.6 µs / 长 A* 381 µs / 流场 1.96 ms（EV-P10–P12）；超 0.40/0.50 节流、>1.0 熔断（`C-04/DEG-03/04`） |
| 经济/文明 | `〔R0:C-04/STG-7〕` | 聚落每 16、政权每 40 tick；并入 Cycle（`〔R0:C-04/STG-7〕`；旧 0.40 deprecated） | 同左；实体更多但分频摊平 | 调度 D 0.103 ms/百万条（EV-P15）；真实成本待整机 |
| 事件/发布 | `〔R0:C-04/STG-8/STG-PUB〕` | 同左；快照同步 ≤1.5 ms（主线程，`〔R0:C-04/RENDER-02〕`） | 同左 | 只发脏 ID（三缓冲/差量，草案 02 §4）；旧 0.20+0.40 deprecated |
| **渲染（独立帧预算）** | `〔R0:C-04/RENDER-01〕` 引用 | 同左；快照同步 ≤1.5 ms、UI ≤1 ms；20k 精灵整帧目标见 `〔R0:C-04/RENDER-03〕`；可见上限/过绘见 `〔R0:C-04/RENDER-04〕` | 同左；LOD 与可见上限联动 | **已出开发机实测（EV-P17–P24，RTX 3060 Laptop·Vulkan·wgpu 31·离屏无呈现·非 Bevy，`[原型未迁移]`）**：rt640 实例化单页 Y 排序 20k 串行 P95 **0.933 ms**、1% low **806 FPS**、GPU 合计 P95 0.151 ms、CPU 合计 0.639 ms；native1280 2× 直绘 20k 串行 P95 1.551 ms/GPU 0.507 ms；逐精灵 20,004 draw 2.738 ms；Bevy 0.20.1 内置 Sprite 20k 最乐观 P50 18.69/P95 21.19/1% low 41.9 FPS **未达 B4**；CPU 软渲染 20k@640×360 24.28 ms P95（52 FPS）、1280×720 75 ms（13 FPS）→≤5k 才是降级路径。**过绘冲突实测确认**：20k 全可见=34.5×640×360 虚拟屏，“≤2.5×”只到约 1,500 可见精灵；须与可见上限/LOD/RT 模式联动分档（待 10 §9.4/RENDER-04）。集显/端到端呈现/UI 中文/B11 像素吸附/真实阴影 `[待实测 GAP-P02]` |

### 3.5 三档可行性判定矩阵（基于实测外推；预算数字见 `〔R0:C-04/…〕`）
| 组合 | 判定 | 理由（实测） |
|---|---|---|
| 512² + 全图 CA 每 tick 串行 | **可行** | 外推全图 ≈0.45 ms `[推算]`；相对 `〔R0:C-04/TIER-01/STG-SUM〕` 小档峰值 2.00 ms 余量足；内存 5–6 MiB |
| 1024² + 全图 CA 每 tick 串行 | **不可行（对整步 P95 4 ms）** | 单 CA 1.79 ms 占 4 ms 的 45%，且 2a 全图 1.79 ms 是 `〔R0:C-04/STG-2A〕` 常规值的约 6 倍；全图禁止常态（`C-04/ENV-06`）；最多 10×（10 ms）稳定 |
| 1024² + 脏块跳过（动态期 0.41 ms） | **临界可行** | EV-P03 动态 0.408 ms 略超 `STG-2A` 常规 0.30、在峰值 0.60 内（见 R0 行）；需规则去奇偶依赖把活跃集再压 `[待验证]`（GAP-P08） |
| 1024² + 脏块跳过（局部笔刷 0.080 ms） | **可行** | 活跃 39/1024（3.8%），0.080 ms 远低于 `STG-2A` 预算 |
| 1024² + 8 线程全图 CA（0.404 ms） | **临界可行** | 与脏块动态相当；需线程池与逐字节一致（EV-P05/P16 已验证）；<0.3 ms 阶段并行不划算（EV-P06） |
| 1024² + 2a+2b 环境（2b 元素层 `grid_physics`） | **已由 R0 v0.2 重分配吸收；待实测** | `〔R0:C-04/STG-2/STG-2B/STG-SUM〕`：2b 0.50 ms 已纳入 2a+2b 合计并从其余阶段重分配，峰值合计保持 4.00 ms（旧“4.5–4.6 ms” deprecated）；2b 为 `[推算，待实测 GAP-P15]`，超限走 `elem_backlog`（`C-04/DEG-02`） |
| 1024² + 100×（1 ms/步） | **不可行（全图）；仅活跃块“尽力”** | 全图 CA 1.79 ms > 1 ms；仅当活跃块 ≤~10% 且其余阶段近零才可能，HUD 必须报实测倍率（GAP-P19） |
| 2048² + 全图 CA 每 tick 串行 | **不可行** | 7.74 ms ≈ `〔R0:C-04/STG-SUM〕` 大档峰值 8.00 ms 的 97%，其余阶段无空间；压力档 12 ms 下也占 65% |
| 2048² + 8 线程全图 CA（1.38 ms）或脏块（0.98 ms 动态） | **可行（有条件）** | 约占大档峰值 8.00 ms 的 17%/12%；但 2048² 具名 8,000 + 统计 80,000 是默认档的 4× 实体，预算只 2× → 必须 LOD（L0 上限 ≤2,000–5,000）+ 分频 + 远区积分，不能线性外推 |
| 2048² 压力档（20,000 具名 + 200,000 抽象，P95≤12 ms 尽力） | **有条件可行** | CA 用 8T/脏块后余量 ~10 ms；抽象人口靠事件/积分与相位分组存储（EV-P15）；需冷热分离/压缩才能满足存档上限（`C-04/MEM-06`） |
| 20k 可见精灵渲染（RTX 3060 Laptop 级独显，离屏基准） | **自研实例批达标；Bevy 内置 Sprite 不达标；集显待测** | EV-P17：rt640 实例化单页 Y 排序 20k 串行 P95 0.933 ms/1% low 806 FPS/GPU 合计 P95 0.151 ms；EV-P23：Bevy 0.20.1 内置 Sprite 20k 最乐观 P50 18.69/P95 21.19 ms/41.9 FPS **未达 B4**；EV-P22：无 GPU 软渲染 20k@640×360 52 FPS；20k 全可见=34.5× 虚拟屏与过绘 ≤2.5× 冲突（`C-04/RENDER-04` 待分档）；集显/端到端/UI 中文 `[待实测 GAP-P02]`（`[原型未迁移]`） |

### 3.6 超预算时的降级策略（按优先级；与 `CONTRACTS-R0.md` §4.2.3/§4.7 一致，R1 不得另创优先级）
> R0 v0.2 的权威降级触发条件为 `C-04/DEG-01…DEG-07`（`CONTRACTS-R0.md:659-669`）与 §4.7 顺序（`:741-750`）；本节只做实测依据映射。
1. **脏块跳过（已验证）**：块级“上一 tick/本 tick 有变化 + 8 邻”活跃集；静态/局部编辑 24–57× 提速；但规则含 tick 奇偶时须 2-tick 保留 + 3×3 邻块唤醒（≈18× 放大），建议改静态方向偏好或只唤醒受影响边界 `[待验证]`。静止后 2–8 µs，几乎零成本（`C-04/DEG-01`）。
2. **远区积分推进（《13》§4.2）**：非活跃块保存 `last_tick`，每 8 tick（错相）闭合积分；被激活时先 `catch_up` 补结离散事件；只看模拟状态不看镜头（铁律 1）。
3. **LOD 四档（R-SA §2.5；C-03）**：L0 完整个体（活跃块/具名个体，≤2,000–5,000）/ L1 简化代理（4–10 tick 错峰）/ L2 统计群体（8–16 tick，成员永久 ID 可展开）/ L3 rtsim 表（10 tick 错峰/季节事件）。档位由逻辑规则固定或存档保存，**不得由渲染相机决定**；切换带迟滞（进 2 次热、退 4 次冷）。
4. **同线程跨帧分帧（固定工作量预算）**：流场建场按 1 ms/tick 分片（1.96 ms → 2–3 帧）；PathQueue 峰值守卫 1.0 ms/tick P95、常规 0.20–0.40 ms 摊销、每请求单片 64 扩展（`〔R0:C-04/GATE-08/STG-4P〕`、`C-04/DEG-03/04`）；元素层超 64k 活跃格按块轮转欠账（`elem_backlog`，`C-04/DEG-02`）；HTN ≤128/tick；所有“未完成”写 `deferred/backlog` 计数，不静默丢。
5. **并行（仅阶段 2/3/4）**：rayon 按 32×32 块/分区只读输入→写各自 `next`/分区缓冲；8 线程是拐点（4.7–5.3×，EV-P05），20 线程仅 6.4–6.9×；<0.3 ms 阶段不并行（EV-P06）；阶段 5–8 串行唯一写入。
6. **感知/规划分频与上限**：感知 2–4 tick（按物种）、生态 4、家庭 8、聚落 16、政权 40（C-02/FREQ）；每 tick 评估次数上限（如 20k 次/tick，超限 visible deferred）、路径挂起上限 4096（`〔R0:C-04/DEG-05/06〕`）；低优先级（闲逛）可丢弃或降级为直线。
7. **渲染侧独立降级**：只改 `wb_render` 视觉项（光照/点光/阴影/精灵 LOD/RT 模式），**绝不改模拟精度、活跃块、分频与 LOD 成员语义**（`〔R0:C-04/RENDER-06〕`；《13》§10）；可见实体上限与过绘/纹理预算联动（ER-RA RD-23；EV-P17/P19/P23 已实测确认 20k 全可见=34.5× 虚拟屏与过绘 ≤2.5× 冲突）。实测旁证：硬降级可切 CPU 软渲染，但只适用于 ≤5k 可见精灵（20k@640×360 仅 52 FPS，EV-P22）；Bevy 内置 Sprite 20k 不达标（EV-P23）→ 自研 48 B 实例批 + 单页图集 + RT 低分辨率整数放大为默认路径（EV-P17/P18/P19）。
8. **质量档位自动降档**（《13》§10）：滚动 120 帧 P95 > 预算×1.25 持续 3 秒降一档；恢复需 <预算×0.6 持续 30 秒且距上次降档 >60 秒（`C-04/DEG-07`）。

### 3.7 档位预算索引（权威=`CONTRACTS-R0.md` v0.2 §4.4–§4.6；本表不复制预算数字）
> v1.1 起本表改为**索引**：v1.0 表中的数值版“建议 R1 采用的预算表”已由 `CONTRACTS-R0.md` v0.2 的 `C-04/TIER-*`、`MEM-*`、`GATE-*` 冻结；需要数字时回读 R0 行。过程指标仍写入 `wb_headless bench` JSON。

| 档 | 地图 | 四档目标 | 内存/存档上限 | 渲染/内容档 | 权威行 |
|---|---|---|---|---|---|
| 小 | 512² | 单步 P95/P99 | 稳态 RSS/存档体积 + 实际地形 5–6 MiB | 60 FPS/集显 ≥30；C0 | `〔R0:C-04/TIER-01〕`、`MEM-01`、`MEM-06`、`GATE-09/10/11` |
| 默认 | 1024² | 单步 P95/P99 | 稳态 RSS/存档体积 + 实际地形 18–22 MiB（存档需地形压缩 GAP-P13） | 同上；C1 | `〔R0:C-04/TIER-02〕`、`MEM-02`、`MEM-06`、`GATE-09/10/11` |
| 大 | 2048² | 单步 P95/P99 | 稳态 RSS/存档体积 + 实际地形 72–90 MiB（最坏 ≈101 MiB） | 同上；C2 | `〔R0:C-04/TIER-03〕`、`MEM-03`、`MEM-06`、`GATE-09/10/11` |
| 压力 | 2048² | 单步 P95/P99（尽力）；抽象人口 200,000 仅本档显式标注 | 稳态 RSS/存档体积 | 同上；C2 | `〔R0:C-04/TIER-04〕`、`MEM-04`、`MEM-06`、`GATE-09/10/11` |

> 过程指标（写进 bench JSON）：`ai_evals_per_tick`、`rules_evaluated_per_tick`、`path_requests_issued/completed/unknown/pending`、`path_ms_p95`、`flow_fields_built`、`entities_by_tier{L0,L1,L2,L3}`、`active_chunks`、`spatial_rebuilds`、`deferred_evals`、`alloc_per_step`、`mem_mib`（热/暖/冷/实体/索引分项）、`speed_achieved`、`backlog_ticks`（`〔R0:C-04/GATE-09/10〕`）。

---

## 4. 与草案 13 章旧数字的对照与修订清单

| # | 旧文位置/旧数字 | 问题 | 修订（R1 应改写为） | 依据 |
|---:|---|---|---|---|
| 1 | 《13》§1.3 表“稳态内存 ≤512 MiB / ≤1 GiB”及“每格 16 B/格（1024²=16 MiB、2048²=64 MiB）” | 旧口径把 16 B/格当成全部地形内存，且 02/03/04 各章字段相加实际 17–25 B 相互打架 | 按 **A-01** 改为“16 B/格**热层** + 暖层（grazed/recover 2 B/格最坏、elem 4 B/格稀疏、territory 5 B/格仅聚落块）+ 冷层/粗格场（Air+Heat 12 MiB@2048²）”；2048² 热层 64 MiB、全暖层最坏合计 ≈101 MiB、典型 72–90 MiB | `CONFLICT_ADJUDICATION.md` A-01/A-02；R-WG §1.1.5；INBOX theme-03 纠错 |
| 2 | 《13》§1.4 阶段表：environment 0.30 ms；无 grid_physics | 实测 1024² 全图 CA 1.79 ms 是旧 0.30 的 6 倍；旧“2b 0.5–0.6 使总预算 4.5–4.6”已由 R0 重分配 | **已按 R0 v0.2 §4.2 关闭**：8 阶段 + `Publish` 子步；2b 纳入 2a+2b 合计并重分配保持 1024² 峰值合计 4.00 ms（`〔R0:C-04/STG-2A/2B/2/STG-SUM〕`）；旧 0.30/0.5–0.6/4.5–4.6 标 **deprecated (R0 v0.2)**；13 只引用 R0 行并保留“全图 1.79 ms 禁止常态、活跃块 ≤10% 或并行/脏块”（`C-04/ENV-06`） | EV-P01/P02/P03/P05/P06；`CONTRACTS-R0.md:628-655`；PR 结论 1 |
| 3 | 《13》§1.4 planning 0.80 ms（路径 ≤0.50 + 效用 ≤0.30）与《09》§10 PathQueue 1.0 ms/tick P95 | 旧预算冲突（0.50 < 1.00 < 0.80）；R0 v0.2 后又将 v0.1 的“1.00＝0.30+0.70”回退为当前表值 | **已按 R0 v0.2 §4.2.1 关闭（GAP-P17）**：规划峰值 0.80＝4u 0.30+4p 0.50（`〔STG-4/4U/4P〕`）；**PathQueue 1.0 ms/tick P95 是峰值上限/硬守卫**（`〔GATE-08〕`），常规 0.20–0.40 ms 摊销；超限节流/分帧/欠账（`C-04/DEG-03/04`）。旧 0.80/≤0.50 行与 v0.1 的 1.00/0.70 均 deprecated；13/09 须按现 R0 行回读 | R-SA §4.9/§5.1；`CONTRACTS-R0.md:640-655,732`；《09》§10 |
| 4 | 《13》§1.5 前作基线表（JS 版 512²/10,000、1024²/50,000、2048²/200,000） | 为 V1 旧规则、抽象乡民、无具名档案；易被误读为新项目目标 | 表头标 `【旧构建·旧规则】` 与构建哈希/口径（EV-01）；注明“仅模拟步耗时下限参照，不含传输/绘制/UI”；另一套表（EV-02）不得混引；13/14 前作基线改引 V2 20,000 步（EV-05） | EV-01/EV-02/EV-05；DR-02；C-19 |
| 5 | 《13》§1.2 “25×=4 ms 是设计上限，100× 靠活跃块 + 积分” | 结论方向正确，但缺实测支撑 | 补实测：1024² 全图 CA 1.79 ms > 1 ms，100× 只有活跃块 ≤~10% 才可能；2048² 全图 7.74 ms ≈ 8 ms 的 97%；写明“100× 为尽力档，HUD 读实测倍率” | EV-P01/P02；PR 结论 1；《13》§3 |
| 6 | 《13》§5 分频表（感知 2–4、生态 4、家庭 8、聚落 16、政权 40） | 周期与 04 §1.1（植被 10、季节 100）、06 §4.4（`h%4`/40）散落（C-11）；未规定存储布局 | 升级为“全项目分频注册表（系统/周期/相位函数/来源文档）”，周期入 `data_hash`；**明确相位分组紧凑存储**（实测 0.103 ms vs 桶索引 3.09 ms，约 30×）；禁止“原槽位 SoA + 到期桶下标列表” | EV-P15；PR 结论 8；C-11；R-SA §1.3 |
| 7 | 《13》§6.1 空间桶（8×8 侵入式链表）与 §6.2 池化 CSR | 无实测；重建 10k ≤0.3 ms 未验证 | 补实测：查询 1.0–1.1 µs（满足 ≤2 µs）；10 万点插入 32.9 ns/点（10k 外推 0.33 ms，贴近 0.3 ms）；动态 46.6 ns/op（1 万移动 ≈0.47 ms）。**保留 CSR 方向**并标 `[待验证]`（CSR 计数排序应快于 FxHashMap） | EV-P07/P08/P09；PR 结论 4；ER-SF B-02 |
| 8 | 《13》§6.6 寻路成本（WorldBox 25–80 µs、流场优先、A* 限程） | 缺 Rust 实测；384 节点预算的适用范围未写 | 补：短距 A* median 8.6 µs / p95 27.8 µs（384 预算仅适用短距，超 384 仅 0.5%）；长距 median 381 µs、扩展中位 2525（944/1000 超 384）不可直接用；流场 256² BFS 建场 1.96 ms、回溯 0.5–0.8 µs，共享目标 ≥5 查询即用流场，1 ms/tick 分片 2–3 帧；生产 Dijkstra/分层长途 `[待验证]` | EV-P10/P11/P12；PR 结论 5；R-SA §4.2/§4.9 |
| 9 | 《13》§6.3 零分配（`Counting` 分配器断言） | 原型未测（无分配计数） | 保留为 CI 门禁（`alloc_per_step.p95 == 0`），标 `[待实测]`（GAP-P11） | ER-SF B-08；《13》§12.4 |
| 10 | 《13》§7 渲染预算（LOD 三档、精灵 ≤6,000、draw call ≤40、纹理 ≤64 MiB） | LOD 阈值与 10 §4 冲突（C-17）；可见精灵上限与过绘预算在 20k 精灵时冲突（≈3.7× 像素 vs ≤2.5×）；v1.0 时 render-demo 未出数 | LOD 阈值以 10 §4 为准（远<4、中 4–16、近 ≥16 px/格；滞回 4.0/3.2、16.0/12.8），13 只引用；**已补开发机实测 EV-P17–P24**：rt640 实例化单页 Y 排序 20k 串行 P95 0.933 ms/1% low 806 FPS/5 draw；native 1.551 ms；逐精灵 20,004 draw 2.738 ms；**实体图集须单页、RT 低分辨率+整数放大为默认**；Bevy 0.20.1 内置 Sprite 20k 最乐观 18.69/21.19 ms/41.9 FPS **未达 B4**→自研 48 B 实例批或 LOD 2–5k；**过绘冲突实测确认**：20k 全可见=34.5× 虚拟屏，≤2.5× 仅约 1,500 精灵（`RENDER-04` 待分档）；纹理 9 MiB/上传 960 KB/帧、4×4096² 不可行；CPU 软渲染只 ≤5k。集显/端到端/UI 中文/B10/B11 仍 `[待实测 GAP-P02]`（`[原型未迁移]`） | C-17；EV-P17–P24；`CONTRACTS-R0.md:708-717`；GAP-P02/GAP-P22 |
| 11 | 《13》§8 基准脚本与 JSON 报告 | 缺原型 Rust 基线表；缺内容档与过程指标；未注明原型不是验收 | 新增“Rust 微基准基线（EV-P01…P35，开发机，按 5 原型分表）”子表；JSON 增 `--content C0/C1/C2`、`--threads`、`--tier-bench`、`--path-bench` 与 §3.7 过程指标；明确“原型微基准回答量级，验收只认 `wb_headless bench`” | R-SA §5.6/§5.8/SA-36；ER-SF §11；GAP-P18 |
| 12 | 《13》§8.4 内存采样（RSS、存档峰值） | 未拆分热/暖/冷层与 GPU 纹理 | 增 `mem_mib` 分项：热层/暖层/冷层/实体/索引/纹理（GPU 单独由 wgpu 诊断报告，不计入 RSS）；存档峰值采样加密到 10 ms | R-WG §1.1.5；ER-SF B-08；《13》§8.4 |
| 13 | 《13》§11 坑清单（11 条） | 未含原型新踩的坑 | 增补：① tick 奇偶规则导致 2-tick 保留 + 3×3 邻块唤醒（≈18× 放大）；② 分频用“原槽位 SoA + 桶下标”比全扫慢约 4×；③ FNV-1a 逐字节校验 5.5 ms 占总编码 80%（改 CRC32/blake3）；④ <0.3 ms 阶段 rayon 并行不划算（8T 仅 1.9×）；⑤ bincode 1.3 仅对照、bincode 3.0 墓碑版禁入 `wb_save`；⑥ 全图 CA 在 2048² 占满 8 ms 预算 97% | EV-P03/P05/P06/P14/P15；PR 结论 2/7/8；ER-SF §1.3 |
| 14 | 《13》§12 达标规则（三次取 P95 中位数、波动 >10% 标环境不稳定） | 原型实测有 ~50% 后台负载与 run2 尖峰 | 保留规则；补“原型基线是在 ~50% 背景负载下取得，带 `[波动]` 项只按量级用；正式基线须空闲机 + 固定电源模式 + 报最大相对波动”；禁止把原型数字当验收阈值（DR-06） | PR L14；《13》§12；DR-06 |
| 15 | 《13》§1.3 “默认档存档 ≤8 MiB” | 热层 16 MiB 未压缩已超上限，旧文未提压缩 | 注明“存档上限以地形热层压缩（RLE/分块压缩）+ 实体/事件分页为前提”；压缩后体积/耗时 `[待实测]`（GAP-P13） | EV-P14；R-WG §1.1.5；《12》§6 |
| 16 | 《13》未覆盖 RNG/噪声成本 | 无 fBm/白噪声量级 | 在 §1.4 或 §6 补：PCG32/xoshiro ≈1 ns/u32（1e8 次 0.1 s）；白噪声 1024² 0.9 ms；4 倍频 fBm 1024² 40.5 ms——只可生成期一次性用，运行期须缓存/增量 | EV-P13；PR 结论 6；草案 03 §3.1 |
| 17 | 《13》§7 渲染实测缺口（v1.0 时） | 无渲染实测；Bevy vs 自研未定；模式 B 未定 | 补 EV-P17–P24：rt640 实例化单页 Y 排序 20k 串行 P95 0.933 ms、GPU 合计 0.151 ms、5 draw、1% low 806 FPS；native1280 2× 直绘 P95 1.551/GPU 0.507 ms；逐精灵 20,004 draw P95 2.738 ms（CPU submit 8×）；4 页断批 14,990 draw；**模式 B（低分 RT+整数放大）为默认**；Bevy 内置 Sprite 20k 最乐观 18.69/21.19 ms/41.9 FPS 未达 B4（`Msaa` 默认 Sample4、高 DPI 坑）；20k 全可见=34.5× 虚拟屏与过绘 ≤2.5× 冲突（RD-23 确认）；纹理 9 MiB/上传 960 KB/帧；CPU 软渲染 ≤5k 才可用；selftest 7/7（2× 放大 0/921,600、GPU=CPU 瓦片 0/230,400） | EV-P17–P24；PR §render-demo L230–L328；GAP-P02 |
| 18 | 《13》§5/§6 与 20/23 章未覆盖脚本 VM 成本 | I-01 若重访，无运行时数据 | 补 EV-P25–P28：Rhai 16.17 µs/次（0.4 ms≈22–24 次、1000 单位 16.8 ms/tick 不可接受）；wasmi 0.418 µs（0.4 ms≈810–1,085 次、4000 单位 1.474 ms）；wasmtime 0.149 µs（0.4 ms≈2,791–3,390 次、4000 单位 0.573 ms）；**wasm 每实体一实例不可行**（69.6/79.2 KiB/实例）→每 worker/分区 1 实例+偏移状态区；Rhai 操作数/两 wasm fuel 可确定性中止；**wasmi 默认 LazyTranslation 首调 +2905 fuel 必须 Eager/预热**；131,072 输入 0 不一致；当前 `wb_script` 不创建、`BUD-SCRIPT` 恒 0（I-01 B） | EV-P25–P28；PR §script-bench L80–L171；`CONTRACTS-R0.md:687,737`；GAP-P03 |
| 19 | 《13》§1.4/§6 与 20 章未覆盖内容加载与规则匹配成本 | 0.5 ms/tick 规则预算无实测 | 补 EV-P29–P32：1000 生物/20k 规则加载 372.6 ms（IO 220.1>parse 94.2>validate 36.2>resolve 14.0>index 5.02；live 27.31/peak 33.24 MiB），500/5000 为 156.5 ms；规则匹配 100 随机查询 median 7.30 µs（5k）/44.6 µs（20k，P95 195.7），20k 漏斗 ev 733+periodic 666→位集 824→when 108→命中 59；折 500 事件/tick **≈22–32 ms `[推断]`**，远超 0.5 ms 目标（40–60×）→须复合倒排/pair_cache/规范化正合取/`(period,phase,subject_tag)` 二次分桶/tag-status 编译 u16 ID；DSL 必须改 10 处（README §7.3，RON `implicit_some`） | EV-P29–P32；PR §content-schema L173–L228；GAP-P09/P21（规则）/GAP-P15 |
| 20 | 《13》§7/§25 未覆盖像素特效资产与门禁 | 无特效表预算/准入规则 | 补 EV-P33–P35：pixelfx 244 全量自检 244 pass/0 fail/4 warn（3m57.7s；warn 不阻断、未查 Date、阈值 4 ms vs 文档 2 ms）；JS CPU 全屏 320×180 2–4 ms/帧、核爆 5.05/15.59 ms → 全屏天气/大型神力走 WGSL 程序化；**244 特效原始 RGBA 2.94 GB 不可整库入库**（均值 12.04 MB、最大 132.32 MB、16:9 全屏 23 个 979.3 MB、雨解码 52.73 MB）→准入 ≤2 MiB/≤32 帧/非全屏（索引色/降帧可 ≤1 MiB）；`composite`+4×4 Bayer 已与 Rust 1:1 对拍；check.mjs 9 规则改作 `fx_check` 模板 | EV-P33–P35；PR §pixelfx L330–L395；`ext-research-pixelfx.md`；GAP-P02/GAP-P23 |

---

## 5. 待实测缺口清单（每条含验证方法）

| 编号 | 缺口 | 当前状态 | 影响 | 验证方法 / 验收口径 | 建议责任 |
|---|---|---|---|---|---|
| GAP-P01 | 空闲机正式复测全部原型 | sim-core/render-demo/script-bench/content-schema/pixelfx 均在非空闲机（约 50% 或 32 并发背景负载）测得 | 所有 `[波动]` 项与并行/2048²/GPU 小 N/查询中位只能按量级用 | 空闲机、AC 电源/高性能模式，按《13》§12 各组 3 次完整运行；报每项 P95 中位数与三次最大相对波动（>10% 标环境不稳定）；对比 PR 中位，另开 EV-P 号（不复用开发机号） | 原型 owner / M13 |
| GAP-P02 | `render-demo` 剩余项（B1–B12 未闭合部分） | **已实测 EV-P17–P24 + render-ext EV-P74–P78**（B5 48 B `WbInstance`、B8/B15 640×360、B10 跨后端 FX 1.21%、B13 光照、B14 FX、B16 位图字体；**集显 `[未能验证]`**、WARP 单列）：主路径/合批/模式/光照 64·128/排序/软渲染/Bevy 对照/selftest 7/7（PR L230–L328；RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy）；仍缺 UI/中文、B11 交互像素吸附、B10 全量三次逐像素截图回归、端到端含呈现/vsync、集显/WebGL2/移动、真实法线+半分辨率阴影、Bevy 内自研批次、4 页图集折中方案 | 剩余项无实测；集显/低端与含呈现帧时间未知；过绘 ≤2.5× 与 20k 全可见冲突已确认（EV-P17/P19/P23） | 补 B10/B11、UI/中文、含呈现端到端（空闲机）、集显/WebGL2 档、真实阴影光照与 Bevy 内自研批次；过绘分档回写 10 §9.4 与 `〔R0:C-04/RENDER-04〕`；实测数字均为开发机独显，不得写成集显保证 | 渲染原型 owner |
| GAP-P03 | `script-bench`（I-01 脚本扩展成本） | **已实测 EV-P25–P28**（PR L80–L171；Rhai/wasmi/wasmtime 131,072 输入 0 不一致；单次/批量/加载内存/限额确定性）；I-01 仍为 C-lite deferred（`wb_script` 保留不建、`BUD-SCRIPT` 恒 0）；契约起点 0.10–0.20 ms 与 bench 换算假设 0.4 ms 的取舍待 C-lite 重访裁决 | 剩余未测：host 导入跨边界调用、多线程分区 world_hash、wasmi Eager 全量回放、更强脚本（状态机/记忆）、Lua/QuickJS；**未迁移生产内核** `[原型未迁移]` | 若 C-lite 重访：按 EV-P25–P28 评估后端（wasmi 确定性默认、wasmtime 可选）、每 worker/分区 1 实例+偏移状态区、wasmi Eager/预热 + fuel/操作数上限入档；补 host 导入与多线程用例并登记新 EV-P | 脚本/内容 owner |
| GAP-P04 | 多线程确定性（整机 1T vs 8T 世界哈希） | 原型仅证明“CA 纯局部规则 + 双缓冲按块并行”逐字节一致（EV-P16）；script-bench/render-demo 仅有单机局部确定性（EV-P28/P24） | 感知/规划并行、rayon 调度顺序、浮点归约、LOD 切换顺序、跨平台 JIT 未验证 | `wb_headless --threads 1` 与 `--threads 8` 各跑 2,000 tick（含 LOD 升降、读档续跑），比较 `world_hash` 与每阶段 checksum；双实例逐 tick 对拍；断言并行闭包无 RNG 新建、无浮点归约、无 HashMap 迭代入裁决 | 内核/测试 owner |
| GAP-P05 | GPU 路线与渲染后端 | 部分实测：render-demo 给出 wgpu 离屏 GPU 时间戳（场景/光照/放大）与图集 9 MiB/上传 960 KB/帧（EV-P17–P21）；权威模拟仍裁决在 CPU（T11 冲突 3/8） | GPU 视觉层（WGSL 全屏天气/粒子/水波）成本与回读延迟、WebGPU/集显降级、真实阴影仍无数据 | 用既有 wgpu 基准框架加 WGSL 程序化全屏 pass（天气/水体/光照）测 GPU 时间与过绘；立独立原型评估整数纹理/storage buffer/异步回读 + CPU 对拍 + “关掉 GPU 仍正确存档/回放”；GPU 计算不承载权威状态 | 渲染 owner |
| GAP-P06 | 内存带宽与混合核扩展 | 实测 8 线程后收益递减（1.60/2.77–3.02/4.65–5.25/6.38–6.89×），未直接测带宽 | 生产 16 B 热层读写的带宽需求未知；20 线程收益是否值得 | 用 STREAM 类或自写读写微基准测单线程/8T/20T 持续带宽（GB/s）；对生产热层布局（16 B/格）跑 CA 微基准；记录硬件计数器/缓存未命中；按实测给出 `PARALLEL_THREADS` 默认值（建议 8） | 内核 owner |
| GAP-P07 | 真实世界物理负载 | 原型 CA 为 3 B/格简化沙/水（1.71–1.85 ns/格） | 火/温度/压力/蒸汽/植被规则更重，实际每格成本可能数倍；`〔R0:C-04/STG-2A〕` 常规预算依赖活跃块 ≤10% 的分布假设 | 用生产规则子集（至少火蔓延 + 水 + 植被再生 + 温度）实现 32×32 分块原型，测 ns/格、活跃块分布、脏块跳过倍率；对比 1.71–1.85 ns/格基线；登记新 EV-P | 内核/元素物理 owner |
| GAP-P08 | 规则去 tick 奇偶依赖与块尺寸 | 原型每变化块 ≈ 多算 18 块（2-tick 保留 + 3×3 邻块唤醒） | 活跃集可能被放大 2×，影响 `STG-2A` 常规预算 | 实现静态方向偏好（按格哈希）或只唤醒受影响边界，对比 2-tick 保留方案；同时测 16×16 vs 32×32 块；输出活跃块数与 ms/tick，验收“活跃集减半”假设 | 内核 owner |
| GAP-P09 | 实体 AI 真实成本（效用/Job/HTN/脚本） | **已部分实测**：调度遍历（EV-P15）、规则匹配（EV-P32，20k 规则 44.6 µs/查询）、脚本 VM（EV-P25–P28，未启用）、**ai-bench EV-P50–P55（效用 45.1 µs、规则 4096 条 2000 查询 367 µs、JobClaim 156.9 µs、双实例 10k tick 同哈希；R-4 子项配额 + 4096 条 ≤~1600 查询/tick）**；HTN 仍无原型 | `〔R0:C-04/STG-3/STG-4〕` 是否够用未知；每 tick 20k 次评估上限未验证；EV-P32 表明规则侧必须优化索引后才能谈 0.5 ms 目标 | 实现最小 AI 桩（2000 个体、效用打分 + Job 选择 + FSM + 2 次空间查询/感知 tick + 1 次路径请求），测阶段 3/4 P95、`ai_evals_per_tick`、`rules_evaluated_per_tick`；按 R0 STG-3/4 对比；HTN 测 128/tick 配额；规则侧实现复合倒排/pair_cache/编译 ID 后复测 EV-P32 场景 | AI/内核 owner |
| GAP-P10 | 流场生产版与分层长途 | 原型为均匀 BFS（1.96 ms/256²）；生产为 10/14 代价 Dijkstra + 32×32 分层 | 建场更慢，1 ms/tick 分片可能需 3–5 帧；分层长途未测 | 实现 10/14 代价 Dijkstra（二叉堆 vs 4 叉堆/桶队列）与 32×32 分区粗图，测 256²/512²/1024² 建场 P50/P95、分片调度开销、回溯 ns；对比 BFS 1.96 ms；验收“同一目标 ≥5 查询用流场”的盈亏平衡仍成立 | 寻路 owner |
| GAP-P11 | A* 堆选型/tie-break 与零分配 | 原型用 BinaryHeap + 懒删除，未测 4 叉堆/桶队列/复用 scratch；未测分配计数 | 短距扩展 P50 72 想降到 ≤60；`alloc_per_step.p95==0` 未验证 | 在 `wb_path/benches` 用 criterion 对比 BinaryHeap/4 叉堆/桶队列 + 更强 tie-break；短距 500 查询测扩展 P50/P95/P99 与 Unknown 率（目标 ≤5%）；debug `Counting` 分配器断言 step 内 0 分配 | 寻路 owner |
| GAP-P12 | CSR 空间桶重建与维护 | 原型为 FxHashMap+Vec；CSR 计数排序未测 | 10k 重建 ≤0.3 ms、矩形查询 ≤2 µs 是否达标未验证；覆盖层 >1/4 重建阈值未测 | 实现 8×8 CSR + 覆盖层（delta/gone），测 1k/10k/100k 重建 P50/P95、查询 P95、动态增删移成本；与原型 FxHashMap 对比；用 proptest 与穷举对拍 | 寻路/索引 owner |
| GAP-P13 | 存档校验、压缩、磁盘与峰值 RSS | **已部分实测（save-bench EV-P46–P49，`[原型未迁移]`）**：BLAKE3 851.7 MiB/s、`world_hash` 1024²/20k 23.22 ms；RLE 18A 1024² 10.58 MiB（1.513×）；全档 1024²/20k 13.13 MiB（>8 MiB 1.64×）；编码+哈希 62.26 ms/读档 51.90 ms | **8 MiB 上限以 RLE+zstd（或 lz4）为前提（R-9）**；zstd/lz4 压缩耗时/体积与读档 ≤3 s 仍 `[待实测]` | 对 5.6 MB 存档测 CRC32/xxhash/blake3 耗时（目标 >5 GiB/s `[待验证]`）；对 1024² 热层 16 MiB 测 RLE/zstd-1/lz4 压缩后体积与耗时；测 save/load P95、save_peak RSS、load→跑 100 tick 与不读档哈希一致 | 存档 owner |
| GAP-P14 | 分频相位分组存储的维护成本 | 原型只测静态分组遍历（0.103 ms） | 移动/增删/槽位填洞时跨桶迁移或周期重排成本未知 | 实现 (period, phase) 分组存储，测：跨桶迁移 ns/op、每 80/40 tick 重排 ms、稳定 ID 重映射成本；对比“顺序全扫 + 无分支掩码 ≈0.7 ms/百万”；给出移动频繁时的推荐方案 | 内核 owner |
| GAP-P15 | 气候粗格与元素层实测 | **已部分实测（weather-elem-bench EV-P41–P45，`[原型未迁移]`）**：2b dense 64k 4.956/5.987 ms（9–10× 超）、16k 1.487/1.731 ms、粗格 16k 0.260/0.321 ms、天气 P95 0.135 ms、灾害 20 个 0.191/0.296 ms | 原 `[推断]` 已替换；**R-1 已裁**：ENV-02 活跃元素 8k–12k/tick + `elem_backlog` 确定性轮转、粗格 ~6k 或 ENV-04 0.25–0.30 ms；`ClimateGrid` 256² 重建仍待测 | 实现 ClimateGrid 256² 季节重建（测 ms）与 ElemChunk 活跃 32×32 块 CA（测 ns/格、活跃格上限 64k 的 ms、粗格场 16k 单元/tick 的 ms）；对比 R0 `STG-2B` 与 `ENV-02/04` 行（回读 R0） | 世界生成/元素物理 owner |
| GAP-P16 | 世界生成管线耗时 | **已实测（worldgen-bench EV-P61–P64，`[原型未迁移]`）**：1024² 1T 526.6 / 8T 234.3 ms（超旧 ≤300/≤100 1.76×/2.34×）；512² 128.8/60.4、2048² 2160.4/941.3；rehydro 244 ms；临时峰值 19 B/格；G1–G12 | 原目标无实测支撑 → **已实测：旧预算不达标 → R-2 已裁：1T ≤550 / 8T ≤250 ms、rehydro ≤250 ms（R0 v0.4 候选）**；8T 串行段 ≈122 ms 优化列后续任务 | 按 R-WG §2.1 的 17 步管线实现并记录 `GenStats.ms_by_step`；测 512²/1024²/2048² 串行与 8 线程；对比 `〔R0:C-04/BUD-GEN〕` 行；输出 `content_hash` 金值 | 世界生成 owner |
| GAP-P17 | PathQueue 1.0 ms vs planning 0.80 ms 预算冲突 | **已关闭（R0 v0.2 §4.2.1；PERF_BUDGET v1.1 §3.3 已同步）** | 按现行 R0：规划峰值 0.80＝4u 0.30+4p 0.50；PathQueue 1.0 ms/tick P95 为峰值上限/硬守卫、常规 0.20–0.40 摊销；R0 v0.1 的 1.00＝0.30+0.70 已取代（`CONTRACTS-R0.md:640-655,732`） | 由 M13 `wb_headless bench` 复核 `path_ms_p95` 与阶段 4 P95（GAP-P18）；专题 11/13 若仍按 1.00/0.70 书写，R2 按 R0 §4.2.1/§5.1 回改（已写 INBOX） | 主进程/R1 13 owner（关闭） |
| GAP-P18 | `wb_headless bench` 整机基准（四档 × 内容档） | **骨架已合**（`wb_headless bench` CLI + `ToyDriver` 占位，`d99793a`，非生产指标）；**18 原型 EV-P01–P87 均 `[原型未迁移]`（开发机微基准）**；`EV-P88+` 预留整机/空闲机复测 | 所有验收阈值（单步 P95、内存、倍率、存档）尚无整机实测 | 按《13》§8.1 实现命令与 JSON；跑 small/default/large/stress × C0/C1/C2；输出步耗时 P50/P95/P99、阶段 P95、RSS 分项、存档峰值、`throughput_sps`、`speed_achieved`、`alloc_per_step`、§3.7 过程指标；3 次取 P95 中位数并报波动；登记 EV-P88+ | 基准/内核 owner（M13） |
| GAP-P19 | 100× 实测倍率与欠账策略 | 无实测；仅知 1024² 全图 CA 1.79 ms > 1 ms | “10× 稳定、100× 尽力并如实显示”无兑现证据 | `wb_headless bench --size 1024 --speed 100 --wallclock 60`：记录 committed/due、实测倍率、backlog、是否静默丢步；分别测“全图精算”与“活跃块 + 积分”两种模式；验收不丢步且 HUD=committed/due | 调度/基准 owner |
| GAP-P20 | 真实世界长跑与负载分布（活跃块比例） | 原型 CA 活跃块比例来自合成场景（动态 15.7%、降雨 29.3%、笔刷 3.8%）；net-loopback（EV-P68–P70）仅 loopback 规模 | 真实游戏中活跃块比例未知，直接决定 `〔R0:C-04/STG-2A〕` 常规预算成立与否 | 在 1024²/2048² 默认世界跑 20,000 tick（含玩家笔刷/降雨/火灾/战争），每 100 tick 采样 `active_chunks`、元素活跃格、阶段 P95；验收分布假设（≤10% 常态、降雨/灾害峰值允许降级） | 基准/玩法 owner |
| GAP-P21 | **Move 预算 0.40 ms vs EV-P09 外推 10,000 移动≈0.47 ms** | R0 v0.2 `STG-6/BUD-MOVE` 为 0.40 ms（峰值）；EV-P09 46.6 ns/op → 2,000 具名≈0.093 ms、10,000≈0.47 ms；R0 注明“只对具名/可见个体逐格移动”（默认档具名 ≤2,000） | 若单 tick 实际移动 10,000 个具名/可见个体，Move 峰值会被超出约 0.07 ms；默认档 2,000 具名远低于预算 | 主进程裁决口径：① 接受“10,000 移动/tick 仅压力/边缘，靠 LOD 上限与分帧”；或② 回写 R0 STG-6（走 R0 变更流程）。`wb_headless bench` M13 实测阶段 6 P95（含保管/战斗）后复核 | 主进程 + 13 owner；已写 INBOX |
| GAP-P22 | **渲染过绘 ≤2.5× 与 20k 全可见冲突 + B10/B11/集显/端到端剩余项** | EV-P17/P19/P23：20k 全可见=34.5×640×360 虚拟屏（native 31.77 Mpix/帧），≤2.5× 仅约 1,500 精灵；Bevy 内置 20k 未达 B4；自研 rt640 20k 达标（P95 0.933 ms）；`RENDER-04` 现文仍写 ≤2.5×| 10 §9.4 拟分档（low/medium ≤2.5×、high/桌面独显 ≤10×、20k 仅压测）尚未进 R0；B10 三次逐像素截图回归/B11 交互吸附/UI 中文/端到端呈现/集显/真实阴影未测 | 主进程按 10 §9.4 裁决并回写 `〔R0:C-04/RENDER-04〕` 与 13 §7；渲染原型 owner 补 B10/B11/UI 中文/端到端（空闲机）/集显/WebGL2/真实光照 | 主进程 + 10/13/25 |
| GAP-P23 | **五原型结果迁移到生产内核 + fixture/test 绑定** | EV-P01…P35 均为开发机微基准，未附逐项 fixture/test/差异说明（DR-06）；pixelfx 仅 21/244 抽样、未落盘 sheetsize 输出；content-schema 未测规则执行/复合倒排/pair_cache；render-demo 非 Bevy/离屏无呈现；script-bench 未测 host 导入 | 全部 EV-P 正文只可作量级参考并标 `[原型未迁移]`，不得作验收阈值；pixelfx 全屏特效 WGSL 成本未测 | 原型 owner 补各 README fixture 表与每项 test 名/命令（M13 前）；生产内核实现后按同口径复测并另开 EV-P 号；pixelfx 全屏 WGSL pass 原型；content-schema 优化后复测 0.5 ms 目标 | 原型 owner + 内核/渲染/内容 owner |

---

## 6. 给 R1 的引用规范

### 6.1 引用语法（统一写法）
- 蓝图正文引用实测数字：`（见 PERF_BUDGET.md §2.1 / EV-P01，【原型实测·开发机】）`，必要时附最小数值；新原型引用 §2.1.2–§2.1.5 / EV-P17–P35（真源 `evidence-ledger.md` §7.2）。**数值与 EV-P 必须同源同口径**，不得只写数字不写 EV-P；各组须带自己的主机/口径标签（render-demo 附 RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy；script-bench 附单线程/3 引擎；content-schema 附 serde+ron/3 次中位；pixelfx 附 Node 24.11.1/JS CPU 抽样）。
- 引用阶段/档位/内存/渲染预算：写 `〔R0:C-04/STG-x / TIER-x / MEM-x / RENDER-x / GATE-x〕`（见 `CONTRACTS-R0.md` v0.2）；**不要从本文件旧 §3.3 表或旧 §3.7 表抄数字**。
- 引用本文件推导的实测/可行性结论：`（见 PERF_BUDGET.md §3.3 / EV-P01、P03）`；引用推算：`[推算]`；引用未出原型：`[待实测]` + GAP-P 编号（如 `GAP-P02`）。
- 引用前作数字：只写 `EV-xx`（由 `evidence-ledger.md` 维护），不另起数字；旧构建必须带 `【旧构建·旧规则】`。
- 每处引用若进入验收/阈值语境，必须同时写“口径 + 迁移门状态”：`[原型未迁移]` 或附 fixture+test+差异说明（DR-06）。

### 6.2 各章引用映射
| 章 | 应引用本文件的小节 / EV-P | 写法示例 |
|---|---|---|
| **13 性能工程与基准**（owner） | §3.3/§3.4/§3.5 阶段预算（只引 `〔R0:C-04/…〕`）与可行性；§2.1.1–§2.1.5 EV-P01…P35 进 §1.5“Rust 微基准基线”分表；§4 逐条修订 §1.3/§1.4/§5/§6/§7/§8/§11/§12；§3.6 降级策略（R0 §4.2.3/§4.7）；§5 GAP 清单 | “1024² 全图 CA 1.79 ms/tick 占 4 ms 的 45%（EV-P01），故环境阶段按〔R0:C-04/STG-2A〕仅在活跃块 ≤10% 或并行/脏块时可达（PERF_BUDGET.md §3.3）”；“20k 渲染 rt640 实例化串行 P95 0.933 ms / Bevy 内置 41.9 FPS（EV-P17/P23，RTX 3060 Laptop，[原型未迁移]）” |
| **05 生物与神话生物 AI** | §3.4 AI 行（可见个体 ≤2,000、L0 感知 1–2 tick、HTN ≤128/tick；预算见 R0 STG-3/4）；EV-P08 空间查询 1.0–1.1 µs；EV-P10/P11/P12 寻路；EV-P25–P28 脚本 VM；EV-P32 规则匹配；§3.6 LOD 四档；GAP-P03/P09 | “可见个体上限 2,000（C-01）；每 tick 感知查询按 1.0–1.1 µs/次外推需分频摊平（EV-P08，PERF_BUDGET.md §3.3）；脚本层当前不启用（EV-P25–P28 仅作重访输入）” |
| **02 技术栈与架构** | §1.2 单/多线程口径；§3.6 并行规则（阶段 2/3/4、8 线程拐点、逐字节一致）；EV-P05/P06/P16；EV-P17–P24（自研 wgpu 48 B 实例批 vs Bevy 内置 Sprite 20k 不达标，EV-P23）；EV-P27 wasm 实例内存；§3.1 内存（16 B 热层 + 暖层）；§3.7 指向 R0 | “并行仅阶段 2/3/4，8 线程加速 4.65–5.25×（EV-P05），结果与串行逐字节一致（EV-P16）；<0.3 ms 阶段不并行（EV-P06）；20k 精灵须自研实例批或 LOD 2k–5k（EV-P23，[原型未迁移]）” |
| **03 世界生成与地形** | §3.1 内存表（chunk 数、16 B 热层、暖/冷层）；EV-P13 fBm 40.5 ms（仅生成期）；GAP-P16 生成管线 | “1024² 热层 16 MiB、1024 chunk；4 倍频 fBm 40.5 ms（EV-P13），生成期一次性可用、运行期须缓存” |
| **04 气候与生态** | §3.4 气候粗格（128²/256² 分频）；EV-P13 噪声；§3.1 暖层 grazed/recover 2 B/格 | “粗格 128²/256² 与暖层字段引用 PERF_BUDGET.md §3.1/§3.4（R-WG 口径）” |
| **09 寻路与空间索引** | EV-P07/P08/P09（空间）；EV-P10/P11/P12（A*/流场）；§3.4 PathQueue（`〔R0:C-04/GATE-08/STG-4P〕` 峰值 1.0 ms 守卫、常规 0.20–0.40 摊销、参数）；GAP-P10/P11/P12 | “短距 A* median 8.6 µs、扩展 P50/P95 72/220（EV-P10）；长距 381 µs、扩展中位 2525（EV-P11），384 预算只适用短距；PathQueue 1.0 ms 为峰值硬守卫（〔R0:C-04/GATE-08〕）” |
| **10/25 渲染与美术** | §2.1.2/§2.1.5 EV-P17–P24、EV-P33–P35；§3.4 渲染行；`〔R0:C-04/RENDER-01…06〕`；GAP-P02/P22/P23 | “rt640 实例化单页 Y 排序 20k 串行 P95 0.933 ms、1% low 806 FPS、GPU 合计 0.151 ms（EV-P17，RTX 3060 Laptop·Vulkan·离屏无呈现·非 Bevy，[原型未迁移]）；模式 B（低分 RT+整数放大）为默认；实体图集须单页（EV-P18）；20k 全可见=34.5× 虚拟屏与过绘 ≤2.5× 冲突（EV-P19）；Bevy 内置 20k 未达 B4（EV-P23）；pixelfx 244 自检 244/0/4 warn、2.94 GB 原始表不可入库（EV-P33/P35）” |
| **11 UI 与图标规范** | 仅可引 §2.1.2 渲染背景量级（EV-P17–P19/P24）；**UI/中文字/交互吸附仍 `[待实测 GAP-P02]`** | “渲染帧预算 16.6 ms 独立于模拟步（〔R0:C-04/RENDER-01〕）；UI/中文/像素吸附未实测（GAP-P02）” |
| **20 内容数据大全** | §2.1.3/§2.1.4 EV-P25–P32；§3.4 AI 行；GAP-P09/P23；`〔R0:C-04/BUD-SCRIPT〕`（保留键=0） | “20k 规则加载 372.6 ms（EV-P31），匹配当前最小索引 44.6 µs/查询→500 事件≈22–32 ms `[推算]` 不满足 0.5 ms 目标（EV-P32）；DSL 须改 10 处；脚本层不启用（EV-P25–P28 供重访评估）” |
| **12 确定性存档与重放** | EV-P14（5.34 MiB/100k、1.22/1.38 ms、FNV-1a 5.52 ms）；EV-P28 限额确定性；§3.1 存档大小缺口；GAP-P13；§3.6 三缓冲/差量 | “10 万实体 5.34 MiB 编解码 1.22/1.38 ms（EV-P14）；禁用逐字节 FNV-1a（5.52 ms 占 80%），改 CRC32/blake3” |
| **16 里程碑路线图** | §3.5 可行性矩阵；§3.7（指向 R0）；§5 GAP-P18（M13 整机基准）；GAP-P02/P03/P22/P23 | “M13 交付 `wb_headless bench` 四档报告并按 R0 GATE-09/10/11 验收（GAP-P18）；五原型结果迁移生产内核（GAP-P23）” |
| **01 需求与约束 / 14 测试 / 26 用例** | §3.7（预算唯一来源=13/R0）；§5 GAP-P04/P19 的验收方法；EV-P16/P24/P33 正确性校验模板 | “非功能指标引用 13 §1.3 与 R0 C-04；原型数字不作验收阈值（DR-06）” |

### 6.3 禁止清单
1. 禁止把 EV-P 数字写成验收阈值或“新项目已达到”；原型是开发机微基准，不是整机验收（R-SA §5.8；DR-06）。
2. 禁止把 `[推算]`（如 512² 全图 ≈0.45 ms、2,000 感知查询 2.1–2.2 ms、500 事件/tick ≈22–32 ms）写成实测；必须保留 `[推算]` 与公式。
3. 禁止把未测项写成“预计达标”：render-demo 剩余项（UI/中文/B10/B11/集显/端到端/真实阴影）、脚本 host 导入、pixelfx 全量逐帧/WGSL 移植、AI 真实成本等仍 `[待实测]`；已测项引用必须带各自主机/口径与 `[原型未迁移]`。
4. 禁止混引 EV-01 与 EV-02，禁止把 EV-17（前作预算草稿【推算】9.1 ms）写成实测。
5. 禁止把“16 B/格、2048² 64 MiB”写成地形总内存；必须写“热层 64 MiB，暖/冷层另计，典型 72–90 MiB、最坏 ≈101 MiB”（A-01）。
6. 禁止把“模拟线程 + 阶段 2/3/4 并行”写成“全阶段多线程”或“后台线程写世界”；墙钟预算不得决定单步结果（T11 冲突 1/5）。
7. 禁止复制无 EV 号、无口径、无状态戳的数字；引用本文件必须带 §号与 EV-P 号。
8. **禁止复制/改写阶段与档位预算数字**：一律引 `〔R0:C-04/STG-*/TIER-*/MEM-*/RENDER-*/GATE-*〕`；禁止再引用 `deprecated (R0 v0.2)` 的旧 9 步数值（含 0.30/0.50–0.60/1.00/0.80/0.25/0.60/0.40/0.20/0.40、4.5–4.6 ms 及已回退的 planning 1.00=0.30+0.70）。
9. 禁止跨原型混用主机/口径（如把 render-demo 的 RTX 3060 Laptop 数字写成集显/目标机保证；把 pixelfx 的 JS CPU 数字写成 Rust/WGSL 实测）。

### 6.4 迁移门（DR-06）与 R1 自检
R1 各章引用本文件时自检三问：① 数字是否带 EV-P/EV 号与状态戳？② 是否带口径（开发机/单线程/3 次中位/背景负载；render-demo 另加离屏无呈现/非 Bevy；pixelfx 另加 Node/21 抽样）或注明“见本文件”？③ 若用于验收/阈值，是否已写 `[原型未迁移]` 或附 fixture+test+差异说明？三问任一为“否”即打回。

### 6.5 EV-P 台账合并状态（v1.1 已闭合）
- `evidence-ledger.md` v1.2 §7.2 已合入 EV-P01…P35（§7.2.1 sim-core P01–P16；§7.2.2 render-demo P17–P24；§7.2.3 script-bench P25–P28；§7.2.4 content-schema P29–P32；§7.2.5 pixelfx P33–P35），戳名 `【原型实测·开发机】`，口径字段齐全。预留 **EV-P36+**（`wb_headless bench`/空闲机复测/后续原型）。
- 本文件 v1.1 仅同步实测索引与预算引用；`CONTRACTS-R0.md` 为只读权威（残余问题已写 INBOX：R0 GATE-12/13 措辞、Move 0.40 vs EV-P09 0.47 ms、R0-SUMMARY 仍是 v0.1、专题 11/13 可能仍按旧版 R0 写 1.00=0.30+0.70）。

---

## 7. 变更记录
| 版本 | 日期 | 变更 | 依据 |
|---|---|---|---|
| v1.0 | 2026-12-17 | 首版：收录 sim-core 3 次实测（EV-P01…P16）、A-01/A-02 内存分层口径、三档预算与可行性矩阵、13 章旧数字 16 条修订、20 条实测缺口、R1 引用规范 | `prototype-results.md`；`CONFLICT_ADJUDICATION.md`；R-WG；R-SA；ER-SF；ER-RA；T11；草案 13/02/03/04/05 |
| **v1.1** | **2026-12-17** | ① 同步 `CONTRACTS-R0.md` v0.2 §4.2/§4.2.1：§3.3 改写为引用 `〔R0:C-04/STG-*〕`（8 阶段 + `Publish` I/O 子步），旧 9 步数值全部标 `deprecated (R0 v0.2)`（保留 PB §3.3 行标签）；§3.4–§3.7 预算列改为引用 R0 行，§3.7 改索引表；② 新增 render-demo EV-P17–P24、script-bench EV-P25–P28、content-schema EV-P29–P32、pixelfx EV-P33–P35 的实测总表（§2.1.2–§2.1.5）、状态表（§2.2）、补充结论（§2.3b 11–18）、号段规则与 **§2.5 原型实测汇总索引（EV-P01…P35→evidence-ledger §7.2）**；③ §1.1 增加其余四原型硬件/口径表；§2.4 标注已合入台账 v1.2；④ §4 修订 #2/#3/#10/#11 并新增 #17–#20（渲染/脚本/内容/pixelfx）；⑤ §5 更新 GAP-P01/02/03/04/05/07/08/09/15/16/20，关闭 GAP-P17，新增 GAP-P21（Move 0.40 vs 0.47 ms）/GAP-P22（过绘分档+渲染剩余项）/GAP-P23（迁移与 fixture/test）；⑥ §6 引用规范/映射/禁止清单/合并状态更新；⑦ §7 增 v1.1 记录 | `prototype-results.md`（L7–L395）；`evidence-ledger.md` v1.2 §7.2；`CONTRACTS-R0.md` v0.2（L619-739）；`synthesis/qa/perf-sync-v02-log.md`；各原型 `results/` |
| **v1.2** | **2026-12-18** | ① 头部/状态声明更新为台账 v1.3（EV-P01…EV-P87）；② §2.5 索引补 13 个新原型行（EV-P36…P87）并把“预留”改为 EV-P88+（`wb_headless bench`/空闲机复测）；③ **新增 §8 新原型实测对照节（只添索引/对照，不改任何预算数字）**：13 原型逐组主机/口径、台账 §7.2.6 指向、引用限制；④ §7 增 v1.2 记录。**未改 §3 预算表数字与 R0 引用口径** | `evidence-ledger.md` v1.3 §7.2.6；`synthesis/qa/evp-registration-log.md`；`prototype-results.md` L401–L713 + 10 份独立分卷；各原型 `results/` |

---

## 8. v1.2 新增原型实测对照（EV-P36…EV-P87；只添索引与对照，不改预算数字）

> **定位（v1.2）**：本节只把 v1.3 台账（`evidence-ledger.md` §7.2.6）新登记的 13 个原型实测接入本文件的“实测对照/引用入口”；**逐项 7 列正式行、口径、允许引用章节与备注以 `evidence-ledger.md` v1.3 §7.2.6 为唯一真源**，本节不复制整表。**预算数字的唯一权威仍是 `CONTRACTS-R0.md` v0.3.1 §4（`〔R0:C-04/…〕`）**，本节及 §3 均不改写预算数字；下列“与预算关系/结论”只作量级对照与冲突登记，**不得把原型数字写成达标或阈值**。全部 `【原型实测·开发机】` + `[原型未迁移]`（DR-06：均未附逐项 fixture/test 绑定）。

| EV-P 号段 | 原型 | 主题（关键数字，详见台账 §7.2.6） | 台账真源 | 原始结果/日志 | PR 节（`prototype-results.md`） | 主机/口径要点（引用必带） | 与预算/契约的对照结论（不得写成达标） |
|---|---|---|---|---|---|---|---|
| **EV-P36…P40** | path-bench | 8×8 CSR 空间桶（构建 0.714 ms@100k / 查询 1.38 µs@100k）；A* 地形代价短距 P50 28.1 µs、长距 ~200 格 2048 仍 999/1000 Unknown；Dijkstra 流场 256² 6.08 ms；PathQueue 固定工作量 4096 扩展/tick P50 1.522 ms | §7.2.6 | `prototype/path-bench/results/run{1,2,3}.txt` | L483–L580 | i7-12700H/20T·Win11·rustc 1.100.1 release；单线程；3 次中位；后台负载；RectGrid 1024²/2048²、20% 障碍、地形代价 10–22；15 测试 | 路径常规 0.20–0.40 ms/峰值子预算 0.50/上限 1.0 ms：墙钟守卫可达（700 µs→P95 0.725；1000 µs→1.022），但固定工作量 4096 扩展/tick 在交错稀疏后端需 1.3–1.6 ms **超预算** → 建议 `PATH_EXPANSIONS_PER_TICK` 2000–2500 或混合调度；A* 384 预算须按地形代价重估（512–768）；流场区域 256² 必须坚持（全图 1024²/2048² 113/604 ms，1 ms/tick 需 112/664 帧） |
| **EV-P41…P45** | weather-elem-bench | 2b dense 64k 4.956 ms（P95 5.987；分项 field 0.275/transition 2.279/update 0.550/move 1.833）；粗格 16k/64k 0.260/1.055 ms；scattered 64k 1024² 8.779 ms / 2048² 20.135 ms；天气错相 P95 0.1352 ms、平均 0.013 ms；灾害 5 类各 1 P50 0.060/P95 0.120 ms，20 个 0.191/0.296 ms | §7.2.6 | `prototype/weather-elem-bench/results/run{1,2,3}.txt` | L583–L588 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载；ElemChunk 32×32、24 ElemKind、15 反应、CELL=4 10 B；天气 13 种/≤24 体；灾害 5 类 ≤32/4096 格·tick；41 单测+5 集成 | **`STG-2B` 0.25/0.50 ms 实测不达标（≈9–10×）**：0.5–0.6 ms 仅够约 3k–5k 活跃元素；`ENV-04` `AIR+HEAT ≤0.10 ms` 只够约 6k 粗格单元（16k 上限不相容，二选一）；天气错相是 `ENV-01` ≤0.13 ms 达标的必要条件（集中单 tick ≈1.3 ms）；`HAZARD_BUDGET_CELLS_PER_TICK=4096` 对应 ≈0.2–0.3 ms 超 0.08 子预算 2.4–3.7×；建议走 O-13-13/R0 变更流程 |
| **EV-P46…P49** | save-bench | 标量 BLAKE3 851.7 MiB/s；world_hash 全图 1024²/20k 23.22 ms、2048²/100k 93.70 ms；地形 RLE 1024² 16→10.58 MiB（1.513×）；1024²/20k 整档 13.13 MiB（超 8 MiB）、编码+哈希 62.26 ms；2048²/100k 53.36 MiB（超 32 MiB）；回放 0.476 ms/tick | §7.2.6 | `prototype/save-bench/results/{run{1,2,3},summary,tests}.txt` | L470–L481 | i7-12700H/20T·Win11；std-only 单线程；自写标量 BLAKE3；3 次中位；后台负载；合成 1024²/2048²、20k/100k 实体 64 B；18 单测 | **GAP-P13 部分回答**：RLE 单独不足（1.51×，随机地形 0.335× 须 raw 回退）→ zstd 是进 8/32 MiB 上限的必要条件；全图 world_hash 远高于 12 §8 的 1–3 ms 估计 → 2048² 降频/按块 Merkle（SIMD blake3 5–7 ms `[推断]`）；`PartsHash` 只在失配时算；建议默认 K=400 用于回放/CI；2048² 一次性存档 ≈390 ms 超 1× 100 ms 槽位 → 后台/分帧 |
| **EV-P50…P55** | ai-bench | 效用 23.3 ns/dec、N=2000 think=1 45.1 µs（4u 15%）；规则位集 128 条 35.8 ns/query、4096 条 183.5 ns/query（2000 查询/tick 367 µs=122%）；JobClaim 156.9 µs（316 请求/tick、95.3% 争用）；时间轮空轮 2.8 ns/tick、10k pending 4.20 µs/tick；LifeEvent E=100/250/500 7.9/20.1/39.6 µs；集成步进 102.5 µs/tick + 每 tick 全量哈希 154.6 µs | §7.2.6 | `prototype/ai-bench/results/{run{1,2,3},summary}.txt` | L590–L595 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载 10–40%；零浮点/零 HashMap/零 unsafe；10 单测 | 4u 0.30 ms 峰值可达但须把「效用 45 + 规则 70 + JobClaim 157 = 272 µs」一起看（同 tick 达峰为峰值 91%/常规 136%）→ JobClaim 需开放工单门控/错峰/单列子项；规则成本由候选数决定，4096 条×2000 查询/tick 超 0.30 ms 须事件驱动/错峰；时间轮/LifeEvent 余量充足；状态哈希 154.6 µs/次（50 tick 摊销 3.1 µs/tick；每 tick 哈希另计或改增量） |
| **EV-P56…P60** | economy-bench | 每 tick 0.19/0.50/1.10/1.42 µs（2×200/4×600/8×1200/8×2000）；40t 周期 p95 1.1–8.1 µs；bench_price_200x8 18.39 µs（23% of 0.08 ms）；稳态偏差 32–38‰、缺货 0‰、贸易 269–2,814 次/100k tick；冲击峰值 6,428‰、487 周期恢复 | §7.2.6 | `prototype/economy-bench/results/{run{1,2,3},summary}.txt` | L598–L603 | i7-12700H/20T·Win11；std-only 单线程；全整数/Q12；100k tick；3 次中位；后台负载；25 测试 | 08 §2B `bench_price_200x8 <0.08 ms` 达标（余量 4.4×），无需 80 tick 降级；40t 周期占 4 ms tick ≤0.2%；08 §2B demand 须补合意库存/锚（否则价格跌至 MIN 粘住）；副产物不单独派单；T2 需本地成本差；恢复受 `SPEED_Q12=0.02` 步长约束 |
| **EV-P61…P64** | worldgen-bench | 17 步总耗时 1T 128.8/526.6/2160.4 ms、8T 60.4/234.3/941.3 ms（1.76–2.42× 超 60/300/1200 与 25/100/450）；生成期临时峰值 19 B/格；10 种子不变量 0 违规；rehydro 244–374 ms（超 ≤60 ms 4–6×）；12 条缺口 G1–G12 | §7.2.6 | `prototype/worldgen-bench/results/run{1,2,3}.txt` | L613–L618 | i7-12700H/20T·Win11；std-only 单/8T；3 次×3 重复中位；后台负载；16 B 热层；128-bit 哈希替代 blake3；26 单测 | **`BUD-GEN` 60/25、300/100、1200/450 实测超 1.76–2.42×**：主因每格 fBm/noise（detail 118.7 ms/23%、moist 75.9、biome 70.4、flux 57.5）与 8T 串行段 ≈122 ms > 100 ms；建议粗格/低阶噪声、桶队列 flood、并行 erosion、sites 默认关，或按实测上调预算（~550 / ~250 ms）；内存 19 B/格 ≤20 B/格预算成立；G1–G12 已写 INBOX（不写成达标） |
| **EV-P65…P67** | lod-catchup-bench | Active 1k/2k 6.6/13.2 µs/tick；BG 错相 20k 14.9 µs/tick、200k 194.1 µs/tick（全量扫 200k 3.1–3.3 ms）；Periphery 200k 1,490 µs/tick（不可行）；catch_up 1000 组 0→40 161.6 µs、0→400 1,078.3 µs（折叠 230.0 µs）；误差 ≤1 人、观察者一致性 within_bounds | §7.2.6 | `prototype/lod-catchup-bench/results/{run{1,2,3},tests}.txt` | L605–L610 | i7-12700H/20T·Win11；std-only 整数/Q12；单线程；32 并发负载；3 次中位；28 单测 | 200k 抽象人口必须 Background/40 tick + 相位分组（≈0.19 ms/tick）；Periphery 仅远区具名聚落；`F_n` 人口必须带 Q12 余量（否则死区 4096/r 人、误差 34%+）+ Q32 LUT；Background 可折叠 period=40（4.6×）；迟滞“进 2 退 4”成立但冷信号 <32 tick 不降档；误差界可写 13 §4.3 |
| **EV-P68…P70** | net-loopback-bench | world_hash 2.28 µs / parts_hash 2.26 µs（1024 格+64 单位；2,161 单位 40.6 µs）；S2 4 peer×10k tick 328.0 ms、6.29 帧/tick、354.6 B/tick；2% 丢包 333.6 ms、重传 2.009%、重同步 0；失步 tamper@3003→检出 3050、快照 5,552 B/11 块、Ack 7 tick；42 测试 | §7.2.6 | `prototype/net-loopback-bench/results/{run{1,2,3},summary,tests}.txt` | L692–L697 | i7-12700H/20T·Win11；std-only；进程内 loopback（逐帧 ack）；3 次中位；1024 格+64 单位；42 测试 | 23 §7.3 应在赋值 tick 广播 `CommandBatch`（非 commit_tick 当刻）；`D ≥ 单向延迟+抖动`、`D=0` 仅 solo；RTO 须 > 最大 RTT 2×(L+J)、`D ≥ k×RTO+L+J`；epoch bump 已同步端保留在途命令（或全端屏障）；重放丢弃 `commit_tick < snap.tick`；`H=50` 全图哈希不可行（结合 EV-P46 23.2 ms）→ 50 tick 轻量/分块/PartsHash、400 tick 全图；1024² 快照 8–13 MiB 按 2×48 KiB/tick 需 8–14 s，与 MP-T04 <10 s 冲突 → 快照 lane 改字节预算/流控 |
| **EV-P71…P73** | artqa-pipeline | 4,060 帧端到端 471.0 ms（gen 68.9 / PNG 190.2 / artqa 107.4 / pack 87.0+28.6）；RSS 278.6 MiB；2048² 1 页 47.5%、1024² 3 页 63.3–87.9%、4096² 1 页 11.9%；232 帧样本 38.6 ms、300 帧 CI 446.6 ms；53 测试+17 坏夹具 | §7.2.6 | `prototype/artqa-pipeline/results/{run{1,2,3},median}.txt / .json` | L627–L689 | i7-12700H/20T·Win11；Node v24.11.1 单进程零 npm；3 次中位（run1 偏慢 2×）；后台负载；合成占位帧 | `make art-check <30 s` 在 artqa/pack_atlas 侧余量 >50×；25 §9.1「≈1.5–2.5 页 2048²」对本合成 4,060 帧偏保守（实测 1 页 2048² 47.5%）；4096² 低效支持 Q-25-01；Q7/Q11/Q14/Q17/Q6 门禁口径待 25 章修订；检查器 Q1–Q17 可作 `art_qa`/`fx_check` 模板 |
| **EV-P74…P78** | render-demo 扩展（render-ext） | B5 48 B 20k 单批 5 draws GPU 合计 P95 0.188 ms / 串行 P95 2.239 ms；拆批 9 draws 0.200/1.550；50k 0.415/3.375；B8 20k 全场景 12 draws GPU 0.281 / 串行 P50/P95 1.494/2.027 ms；B9 UI 0.426 ms、字体 0.188 MiB 1 页；B10 同 GPU 0 差异、DX12 含 FX 1.21%、WARP 6.95%；B11 光照 0.009 ms、+0.119 ms、纹理 14.72 MiB；B12 FX 0.009 ms；U24 缩放 4× 仅 19 精灵 | §7.2.6 | `prototype/render-demo/results/{render-ext_run{1,2,3}.json,render-ext-zoom_run{1,2,3}.json,render-ext-summary.md,ext_selftest.txt}` | L620–L625 | RTX 3060 Laptop·Vulkan/wgpu 31.0.1·离屏无呈现；i7-12700H·Win11；3 次中位；32 并发负载；7 单测+9/9 自测；DX12/WARP 对照 | 20k 全场景 GPU 0.281 ms / 串行 2.03 ms 远低于 16.6 ms 预算（独显离屏，非集显保证）；WARP 单列不达标；**集显 `[未能验证]`**；48 B 字段表须按原型修正 10 §3.4（R1 稿 52 B 笔误）；4096 拆批可按 4096 落地；B10 容差目录按 (GPU, 后端, 驱动) 三维 + FX 阶段单列 + 软渲染单列；U24 整数档像素完美、非整数档需吸附/滞回；4096² 地图 `[推算]` 可行 |
| **EV-P79…P81** | mini-sim-demo | 默认 256×160/320 实体 0.240/0.341/0.947 ms；512 实体 512²/1024² P95 0.431/0.503（PASS）、P99 4.656/17.296（FAIL，哈希 tick）；1024² 内存 32.372 MiB；活跃块 24.5/256=9.6%（512² 44%）；简化 5 步生成 37.6/152.6 ms；21 哈希逐字节一致 | §7.2.6 | `prototype/mini-sim-demo/results/*.json` | L401–L468 | i7-12700H/20T·Win11；std-only 单线程；3 次试验中位；后台负载；23 单测；16 B 热层；简化 5 步生成；8 阶段任务书命名 | 常规 tick 余量大但只覆盖子集负载（未含 2b/PUB、单线程、512 实体 < 2000 具名）；**每 50 tick 全图哈希使 P99 必败且超 STG-8 0.15 ms 百倍** → 合同需修订（P99 是否含哈希 tick/增量分块/降频）；512² 活跃块 44% 超 ENV-06 ≤10% 假设；CHUNK 32 vs 64、阶段序、2b/PUB 归属、稀疏暖层哈希等合同冲突待主进程裁决 |
| **EV-P82…P84** | ecosystem-bench | 256²/32 种 100 年 28/28 存活、0 全球灭绝；食草 7,830/捕食 150/杂食 867/分解者 6,196；覆盖 44.6%；256²/24 full_pft 122.9 µs/tick、512²/64 589.7 µs；NPP 0.147/0.595 ms；月度慢层 1.253/4.782 ms；Auto-Evo 0.061–0.082 ms；38 测试；10/10 确定性 | §7.2.6 | `prototype/ecosystem-bench/results/{run{1,2,3},summary}.txt` | L700–L705 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载 10–40%；38 测试；区域统计群体 | 1024² 外推 `full_pft` ≈1.8–2.5 ms/tick `[推算]` 远超 `STG-7` 0.30 ms（无生态子预算）→ 须活跃块 LOD/切片或单列预算（建议 ≤0.9–1.0 ms/tick@1024²/32）；月度慢层 40 tick 单次尖峰 4.8 ms@512²（≈18 ms@1024²）须切片/后台；NPP 1024² 外推 ≈2.4 ms 略超 R-WG ≤2 ms；采食/捕食须 Holling II、再生密度因子、增长率按年校准、捕食者初始 ~10%；Holling II+空间平均强阻尼周期 |
| **EV-P85…P87** | multiscale-pyramid | 摘要重建 256²/512²/1024² = 0.085/0.370/1.542 ms，1024² 摘要 44,813 B，dirty 单块 2.700 µs；小地图 128×72 28.2 µs（103×）、320×180 284.6 µs；ZoomLadder 20k 块 113–162 µs/帧、锚点漂移 0；CatchUp 4096/8192/16384 = 38.5/61.1/161.8 µs/tick（一次性 4.775 ms）；Detail 全块 3.841 ms；33 测试；4096² 全 `[推算]` | §7.2.6 | `prototype/multiscale-pyramid/results/{run{1,2,3},median,tests}.txt` | L708–L713 | i7-12700H/20T·Win11；std-only 单线程；32 并发负载；3 次中位；33 单测；4096² 仅 `[推算]` | 摘要金字塔仅只读派生（不入档/不入 world_hash）；`ppc≥1→L0`、`ppc<1→对数最近摘要层（平局 1/ppc=64 取更细 L1）`、锚点漂移 0；小地图区分摘要点采样 vs 面积平均；catch-up 必须固定配额分帧 + `CatchingUp` 过渡态；4096² 门控（8T 生成 ≤5 s、全图 hash ≤0.5 s、RSS ≤1.5 GiB、摘要重建 ≤50 ms、catch-up 分帧 ≈61 µs/tick、单步 P95 ≤8 ms）须 `wb_headless bench` 实测，未过不承诺 |

> **引用边界（v1.2，与台账 §7.5 一致）**：① 引用任一 EV-P36…P87 必须写 `（见 PERF_BUDGET.md §8 / EV-Pxx，【原型实测·开发机】）`，保留该原型的“主机 + 3 次中位/3 次运行中位 + 后台负载 + `[波动]` 只按量级”，并标 `[原型未迁移]`；② **不得**把原型数字写成验收阈值或“已达标”（尤其 weather-elem 2b、path-bench 固定工作量、worldgen `BUD-GEN`、ecosystem 1024² 外推、mini-sim P99、save RLE-only 与全图 `world_hash`），冲突一律写“实测不达标/冲突待裁（O-13-13/O-13-14/GAP-P13/GAP-P15/GAP-P18）”；③ 不得跨原型混用主机/口径；④ 本文件 §3 预算数字与 `〔R0:C-04/…〕` 引用**未因 v1.2 改动**；若后续 R0 变更预算，按 R0 变更流程处理，本文件只跟引用。

