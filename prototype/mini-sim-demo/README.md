# mini-sim-demo — 《新世界盒》最小可运行集成模拟原型

把已裁决的核心设计串成一条可运行、可复现、可基准的 10 Hz 模拟管线：**16 B/格 `TerrainBase` 热层 + 64×64 分块与活跃集 + 简易整数世界生成 + 草/树/水/火 CA + 8 阶段 tick + 分频注册表 + 计数预算 + 3 物种数据驱动规则 + 确定性 RNG/StateHash + 人类聚落 Job/库存最小示例**。

不是游戏，不画图；目的是验证“合同能否落地、确定性是否成立、性能量级如何”。完整结果与分析见：

- `synthesis/blueprint/prototype-results.md` 的 `## mini-sim-demo 集成原型（2026-12-17）` 一节
- `synthesis/blueprint/prototype-results-SUMMARY.md`
- 原始输出：`results/`（`run_256x160_1000ticks_seed135.json`、`determinism.json`、`bench*.json`、`hashseq_seed*.txt`、`run_log.txt`、`external_determinism_check.txt`）

## 环境与依赖

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1`，`x86_64-pc-windows-msvc`；edition 2024；`#![forbid(unsafe_code)]`。
- 测试机：12th Gen Intel(R) Core(TM) i7-12700H（14 核 / 20 线程，24 MiB L3）、15.8 GiB RAM、Windows 11 Home China 10.0.26100（与 sim-core 同一台开发机，非空闲机）。
- **零第三方依赖（纯 std）**：不引入 serde/ron/rayon/rustc-hash；内容表用内置静态结构，JSON 手写，RNG/哈希自实现。
- release 配置：`opt-level=3, lto="thin", codegen-units=1`。
- 单元测试：`cargo test --release` **23 项全过**（0.06 s），覆盖 TerrainBase 尺寸/偏移、RNG 参考向量、derive_seed、FNV-1a 向量、CSR==朴素查询、世界生成不变量、暖层懒分配、活跃集、A* 合法性与预算、火/植被/水 CA 不变量、分频 `due()`、计数预算，以及 150 tick 双实例同种子哈希一致 + 不同种子不同。

## 运行

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target'
cd prototype/mini-sim-demo

cargo test --release                 # 23 项单测
cargo run --release -- run           # 默认场景 256×160 / 320 实体 / 1000 tick → results/run_256x160_1000ticks_seed135.json
cargo run --release -- determinism   # 同种子两次 + 不同种子（各 1000 tick）→ results/determinism.json + hashseq_*.txt
cargo run --release -- bench         # 512² & 1024² / 512 实体 / 3 次试验 → results/bench*.json
cargo run --release -- all           # 以上全部（约 10 s）
```

常用选项：`--seed <u64>`（默认 135）、`--width/--height/--entities/--ticks`、`--out <file.json>`、`--hashseq <file.txt>`、`--results-dir <dir>`；bench 另有 `--sizes 512,1024 --warmup 150 --measure 850 --trials 3`。`run` 默认 320 实体，`bench` 默认 512 实体。

## 模块与文件

| 文件 | 内容 |
|---|---|
| `src/cell.rs` | C-01 热层 `TerrainBase` 16 B 注册表、`const assert!` 尺寸/对齐/偏移断言、`state`/`flags` 位定义 |
| `src/rng.rs` | SplitMix64、PCG32（XSH-RR）、`derive_seed`/`stream`（照 C-02/HASH-01 公式）、固定 salt 标签、FNV-1a 64 |
| `src/schedule.rs` | `SystemId`、`Stage`、`FreqSpec`/`Stagger`/`due()`、分频注册表（21 条）、`CountBudget` 与计数上限 |
| `src/content.rs` | 13 个群系定义与有序群系阈值表、3 个物种 `SpeciesDef`（鹿/狼/人类）、11 条 `DecisionRule`、火/水/工单常量 |
| `src/world.rs` | 64×64 分块、懒分配 `EcoDynamic` 暖层、`Burns` 稀疏表、活跃集、整数 fBm 世界生成、聚落选址 |
| `src/entities.rs` | 显式 SoA 实体列（槽位只追加、稳定 `PermId`）、8×8 空间桶 CSR（计数排序重建） |
| `src/path.rs` | 4 邻域 A*（稠密 scratch 12 B/格 + 二叉堆懒删除，单请求 384 扩展）、有界 PathQueue（优先级出队） |
| `src/ca.rs` | 火（Burns 8 邻蔓延）、植被（草/树生长、焦土恢复、grazed 衰减）、淡水 CA（A-03 p=1/20 深水流动 + 缓慢漫滩） |
| `src/sim.rs` | `Sim` 状态、初始化场景、8 阶段 `step()`、预算统计 |
| `src/sim_ai.rs` | 阶段 1–3：Input/Cmd（Ignite 命令）、Perception（CSR + 线索）、AI（需求 + 效用规则） |
| `src/sim_move.rs` | 阶段 4–5：Job/Move（JOB_CLAIM 贪心匹配、动作/移动/攻击/进食/工作、Deferred kills）、Path（A* 预算服务） |
| `src/sim_eco.rs` | 阶段 6–8：World/CA、Climate/Eco（出生、聚落派单、工单巡检、经济记账、季节计数）、Stats/Hash（出生落定、StateHash） |
| `src/metrics.rs` / `src/bench.rs` / `src/main.rs` | 采集与统计、内存估算、手写 JSON、CLI/确定性/基准编排 |

## 场景与数据

- **默认回归**：256×160（4×3=12 块；最后一行块高 32）、seed 135、目标 320 实体（鹿 200 / 狼 40 / 人类 80，来自 `initial_counts` 的 5/8、1/8、1/4）、1000 tick。
- **世界生成**（简化 5 步，代替 17 步管线）：`MASK`+`DETAIL` 整数 fBm 高程（穹丘边缘衰减）→ `CLIMATE` 纬向温度 + lapse → `MOIST` 湿度 → 有序群系规则表（13 群系子集：`deep_sea/shallow_sea/lake/beach/grassland/savanna/desert/forest/pine_forest/swamp/tundra/mountain/alpine`）→ `RESOURCE` 草/树/资源码。内陆低洼（h<-50 且离边 <170）为淡水湖；其余 h<0 为浅海/深海。无侵蚀/填洼/汇流/河网/过渡/道路。**全部整数、无浮点**。
- **默认 256×160 生成统计**：陆地 31,391 / 水体 9,569 / 淡水 121 格（3 个淡水活跃块）；`forest 11,408、tundra 6,704、pine_forest 5,213、desert 2,391、grassland 2,009、savanna 1,992、mountain 795、swamp 444、beach 435、deep_sea 173、lake 121、alpine 0`。1024²/512² 的 land_fraction 均为 0.8096。
- **实体**：3 物种（`deer` 食草、`wolf` 食肉、`human` 部落）。需求：`hunger`（Q12，0 饱…4096 饿，速率 2–3/tick）与 `energy`（Q12，休息 +6/+7，移动 −1/tick）；饥饿满格后每 tick −1 HP 直至饿死（本回归未出现）；鹿吃草、狼攻击猎杀鹿并进食、人类从聚落库存进食。
- **数据驱动规则**：`DecisionRule` 表按物种给出条件（捕食者/猎物/草格/工单/库存食物、饥饿与能量阈值）与效用分（`base + hunger_w×hunger/64 + energy_w×(4096−energy)/64`），最高分者胜。鹿：Flee/Rest/Graze/Wander；狼：Hunt/Rest/Wander；人类：EatStock/Rest/Work/Wander。同分按 priority、再按表序。缺省 failed-closed（无规则不行动）。
- **人类聚落**（1 个，位于淡水湖/海岸附近草地/森林）：库存 `food/wood`，初始 food 40、wood 14；每 16 tick（`SETTLEMENT`，IdMod settlement_id）盘点：`stock_food < 24 + pop/4` 时最多补 3 个 Forage 工单（目标草格 veg≥55，14 工作 tick，产 6 food，耗 45 veg），`stock_wood < 30` 时最多补 2 个 Chop 工单（树高≥4，18 工作 tick，产 5 wood，耗 5 tree）。每 4 tick（`JOB_CLAIM`）最近空闲人类贪心认领；人类走到工位 1 格内逐 tick 推进 `work_done`；死亡/超时（`JOB_CYCLE`，160 tick）释放或取消。每 40 tick（`ECONOMY`）计算 `wealth = food×10 + wood×15` 快照。饥饿≥800 且库存有粮时在聚落中心 4 格内进食（−1 food，饥饿 −1200）。
- **出生/死亡**：`ECOLOGY` 每 4 tick 按 PermId 错峰检查：成年、冷却结束、饥饿/能量达标、物种未达 `pop_cap`（鹿 420 / 狼 72 / 人类 200）、千分比概率（鹿 95、狼 42、人类 24）且人类聚落库存 ≥12（出生扣 4 food）；母体扣能量/加饥饿/设冷却；出生写入 `DeferredOps`，阶段 8 在母体 8 邻域…半径 4 内找空陆地落定。
- **脚本命令**：Seed 135 默认世界在 tick 180 于 `(109,80)`、tick 520 于 `(136,89)` 各发一条 `Ignite`（草地/稀树草原且 6 格内有高燃料林缘；寻址见 `results/run_*.json` 的 `scenario`）。命令经阶段 1 的 seq 去重与 epoch 门控；`Ignite` 只接受无水、未燃、有燃料的格。

## 契约落地

### 1) 热层 TerrainBase（C-01/H-01..H-12，16 B，零填充）

| 偏移 | 0 | 1 | 2–3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12–15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 字段 | `biome` u8 | `resource` u8 | `elev` i16 | `water` u8 | `moist` u8 | `temp` i8 | `veg` u8 | `tree` u8 | `flags` u8 | `flow_dir` u8 | `state` u8 | `owner` u32 |

`size_of==16`、`align_of==4` 与全部偏移由编译期 `const assert!` + 测试断言（C-01/INV-01、C-04/GATE-01）。`state`：bits 1:0 火（0/1 燃烧/2 焦土）、3:2 冰、7:4 演替；`flags`：FRESH/BRACKISH/SNOW/BRIDGE/SPARE4/ROAD/LAKE_OUTLET/SPARE7。暖层 `EcoDynamic { grazed: [u8;4096], recover: [u8;4096] }`（2 B/格，首次采食才分配）；`Burns: BTreeMap<u32, BurnState{ttl,fuel}>`。本原型未用 `flow_dir`/`owner`/冰/演替/资源消耗（保留为 0 或只写不读）。

### 2) 分块与活跃集

- 任务书要求 64×64 分块；契约 C-01/K-01 的 `CHUNK` 是 32×32、`ECO_BLOCK` 是 64×64。本原型把 **64×64 同时用作分块与暖层单元**（差异见“合同问题”1）。
- 活跃集每 tick 重建，块号升序：`含存活实体的块 ∪ 含 Burns 的块 ∪ 淡水活跃块 ∪ wake_until > tick 的事件唤醒块`。`wake_3x3` 在点火/火蔓延/水流动/采食/工单完成后把 3×3 邻块唤醒 2 tick。1024²/512 实体实测活跃块均值 24.5 / 35（9.6% / 13.7%）；512²/512 实体为 28.2 / 34（44% / 53%，小图实体占比高）。

### 3) 8 阶段 tick（任务书命名）与 C-02 映射、计数预算

| # | 任务书 Stage | 做什么 | 映射 C-02 Phase | 计数预算（上限；本原型实测最大用量） | C-04 1024² ms 预算 |
|---:|---|---|---|---|---:|
| 1 | Input/Cmd | 脚本命令按 tick 到达、seq 去重、Ignite 落格 | 1 Command | 32 条命令（默认 1，1024²/512 1） | 0.05 |
| 2 | Perception | 重建 8×8 CSR；按物种 `think_variant`（鹿 3、狼/人 2）Hash 错峰；邻域猎物的捕食者/猎物/同种 + 食草半径 4 草格扫描 | 3 Perception | 2048 次实体查询（默认 194，1024² 274） | 0.75 |
| 3 | AI | 全部存活个体需求/冷却/饿死判定；到期的按规则表效用决策、设置意图/目标/路径请求 | 4 Planning（效用/需求） | 8192 工作单元（默认 643，1024² 925） | 0.30（STG-4U） |
| 4 | Job/Move | JOB_CLAIM（4 tick IdMod 聚落）→ 按槽位执行动作：A* 路径/贪心移动、采食、攻击、进食、工作；阶段末落定 Deferred kills | 5 Adjudicate + 6 Move | 4096 动作/认领（默认 457，1024² 652） | 0.25 + 0.40 |
| 5 | Path | A* 服务上一阶段入队的路径请求（优先级出队，单请求 384 扩展，总扩展预算 4096/tick） | 4 Planning（PATH；跨 tick 滞后服务） | 4096 扩展（默认 1559，1024² 2093） | 0.70（守卫 1.00） |
| 6 | World/CA | 活跃集刷新 + FIRE（Burns ≤1024 条）+ VEGETATION（10 tick IdMod 活跃块，≤24 块）+ WATER（淡水活跃块轮询 ≤4 块）；总预算按“格访问”计 | 2 Environment（2a；2b 未实现） | 262,144 格访问（默认 18,432，1024² 45,056） | 0.30（STG-2A） |
| 7 | Climate/Eco | SEASON 计数（100 tick）；ECOLOGY 出生检查（4 tick IdMod）；SETTLEMENT 派单、JOB_CYCLE 巡检、ECONOMY 记账（16/16/40 tick IdMod） | 7 Cycle | 8192 工作单元（默认 155，1024² 223） | 0.35 |
| 8 | Stats/Hash | 落定 Deferred births、统计存活、每 50 tick 计算 StateHash | 8 Event（I/O Publish 未实现） | 8192 工作单元（默认 459，1024² 652；哈希 16 MiB 不按格计入计数预算） | 0.15 |

- 所有周期判定只经 `schedule::due()`（Hash 错峰用 `splitmix64(seed ^ entity×0x9E37… ^ salt) % period`，IdMod 用 `entity % period`，None 用 `tick % period == 0`），无散落 `tick % N`。
- 预算为**固定计数上限**，不看墙钟；耗尽时跳过/延后并计入 `hits`/`exhausted_ticks`。本轮全部回归中 `exhausted_ticks == 0`。阶段 6 内还有 `FIRE_CELL_BUDGET=1024`（按 key 前 N 条，超限计 `fire_deferred`）、`VEG_CHUNK_BUDGET=24`、`WATER_CHUNK_BUDGET=4` 的子上限。

### 4) 分频注册表（`FREQ_TABLE`，21 条）

`COMMAND_INPUT 1/None · FIRE 1 · WATER 1 · PERCEPTION 2/3/4 Hash · PLANNING 2/3/4 Hash · PATH 1 · JOB_CLAIM 4 IdMod · ADJUDICATE 1 · MOVE 1 · ECOLOGY 4 IdMod · VEGETATION 10 IdMod · SETTLEMENT 16 IdMod · JOB_CYCLE 16 IdMod · ECONOMY 40 IdMod · REALM 40 IdMod（已登记、未执行）· SEASON 100 None · HASH 50 None`；`phase_in_step` 保留 C-02 阶段号（1..8），与任务书 Stage 的映射见上表。未实现系统（WEATHER/ELEM/AIR/HEAT/CLIMATE/INTEGRATE/COMBAT/REALM 等）不在执行路径内。

## 确定性设计

- **RNG**：自实现 SplitMix64（无状态混合 + 有状态生成器）与 PCG32（XSH-RR；对齐 `pcg32_srandom_r(42,54)` 前 6 个输出；SplitMix64 对齐标准向量 0xE220A8397B1DCDAF…）。`derive_seed`/`stream` 逐字照 C-02/HASH-01；salt 为固定标签（`salt::*` 常量），不是计数器。世界裁决路径无浮点、无随机 HashMap 迭代；排序用稳定键/全序，路径堆键 `(f,g,cell)` 全序。
- **确定性约束**：实体槽位只追加、不复用（槽位序==PermId 升序）；Burns 用 BTreeMap 全序；spread 候选排序去重；事件/工单按固定索引；`Pcg32` 在固定调用点抽样。耗时测量（`Instant`）只写入报告，不进状态、不进 hash。
- **StateHash**：每 50 tick（`HASH`，含 tick 0 初值，1000 tick 共 21 个）用 FNV-1a 64 覆盖：尺寸/seed/tick/season/water_cursor；热层 12 字段（按块行主序、格行主序，逐字段 LE 字节）；已分配暖层（存在标记 + grazed/recover 各 4096 B）；Burns（key/ttl/fuel）；聚落（库存/人口/wealth/账本）；工单（含 worker PermId）；实体权威列（存活者按槽位：PermId/物种/位置/hp/hunger/energy/age/intent/target/flag/job/home/冷却）；累计统计（出生/死亡/工单/进食/采食/攻击/命令及分物种死亡）。**不含**派生缓存：cues、路径、path_token/wait、occ、active/wake_until、计时。FNV-1a 仅因任务书指定而用于 StateHash；它不是密码学哈希，且 C-02 的 `world_hash` 用 blake3，两者不可混用。
- **回归结果（seed 135，256×160/320 实体/1000 tick）**：`simA` 与 `simB` 两次独立运行（进程内）哈希序列均为 21 条、481 字节，**逐字节一致**（`first_diff_byte_index = -1`），最终人口/出生/死亡/工单完成数一致（[163,72,121]、258、222、50）；另以两个独立进程各跑一次并 `cmp`，同样字节一致且与进程内序列一致（`results/external_determinism_check.txt`）。seed 136 在 **tick 0** 即不同（`0x45d463de0d1b74d9` vs `0x5a0770607ea31502`），最终人口 [277,72,119] 不同。完整哈希序列见 `results/hashseq_seed135_run1.txt`（首 `0x5a0770607ea31502`，末 tick 1000 `0xc72223f4c3300eb3`）与 `hashseq_seed136_run1.txt`。

## 结果摘要（release，i7-12700H/20T · Win11，2026-12-17）

### 默认场景（256×160，seed 135，320 实体，1000 tick；见 `run_256x160_1000ticks_seed135.json`）

| 指标 | 数值 |
|---|---|
| 整步耗时 | **median 0.240 ms，P95 0.341 ms，P99 0.947 ms**，mean 0.250 ms，max 1.133 ms；非哈希 tick P95 0.322 ms；哈希 tick 20 次，avg 0.933 ms、max 1.018 ms |
| 阶段平均 ms | cmd 0.0000 / perception 0.1140 / ai 0.0133 / job_move 0.0087 / path 0.0490 / world_ca 0.0467 / climate_eco 0.0036 / stats_hash 0.0143 |
| 阶段 P95 ms | cmd 0.0001 / perception 0.1344 / ai 0.0160 / job_move 0.0124 / path 0.0974 / world_ca 0.0697 / climate_eco 0.0054 / stats_hash 0.0005（哈希 tick 占 2%，不入 P95） |
| 人口 | 初始 320（200/40/80）→ 终 356（鹿 163、狼 72、人 121）；出生 258（185/32/41）、出生失败 2；死亡 222（全为鹿被狼捕食；饿死 0） |
| 活跃集 / CA | 活跃块 avg 9.92 / max 12（共 12 块）；火：命令 2 条，Burns max 113 / 终 64，处理 53,994 格次，新点燃 1,805，熄灭 1,743，焦土 703 格；植被：处理 993 块次、长草 1,220,126 格、长树 6,864 格、grazed 衰减 18,210；淡水：处理 3,000 块次、水转移 2,926 格次；世界 CA 16.0M 格访问 |
| 生物/路径 | 移动 45,819；采食 795 次；攻击 679 次、捕杀 222；人类进食 124 次；路径入队 19,745、成功 19,558、失败 0、过期 187、扩展 506,617、队列峰值 0、丢弃 0 |
| 聚落 | 人口 121、stock_food 20、stock_wood 34、wealth 720、经济周期 25；派单 53、认领事件 56、完成 50、重开 3、超时 3、取消 0；累计采粮 276、采木 20、进食 124 |
| 内存估算 | **1.389 MiB**（热层 0.625 + A* scratch 0.469 + occ 0.156 + 实体 0.079 + 暖层 0.039 + 其余 ≈0.02） |
| 预算用量（max/limit） | cmd 1/32、perception 194/2048、ai 643/8192、job_move 457/4096、path 1559/4096、world_ca 18432/262144、climate_eco 155/8192、stats_hash 459/8192；全部 `exhausted_ticks=0` |

### 基准（512 实体；预热 150 tick + 实测 850 tick，3 次试验；`bench.json`）

| 指标 | 512² | 1024² |
|---|---:|---:|
| 世界生成（仅 `World::generate`） | 37.6 ms | **152.6 ms** |
| 整步 median（3 次试验中位数） | 0.302 ms | **0.376 ms** |
| 整步 **P95**（3 次试验 P95 的中位数） | **0.431 ms** | **0.503 ms** |
| 整步 P99（同上） | 4.656 ms | **17.296 ms** |
| 非哈希 tick P95 | 0.407 ms | 0.479 ms |
| 哈希 tick avg / max | 4.722 / 5.218 ms | 17.438 / 20.730 ms |
| 门槛与判定（C-04/GATE-09） | P95≤2 ms **PASS**（余 1.57）；P99≤4 ms **FAIL**（差 −0.66） | P95≤4 ms **PASS**（余 3.50）；P99≤8 ms **FAIL**（差 −9.30） |
| 阶段平均 ms（1024² 列） | 见下 | perception 0.217 / ai 0.019 / job_move 0.015 / path 0.039 / world_ca 0.087 / climate_eco 0.004 / stats_hash 0.342 / cmd 0.000 |
| 阶段 P95 ms（1024²） | — | perception 0.261 / ai 0.022 / job_move 0.023 / path 0.070 / world_ca 0.149 / climate_eco 0.006 / stats_hash 0.001 / cmd 0.000 |
| 1024² 阶段均值 / C-04 预算 | — | perception 0.29× / ai 0.06× / job_move 0.02× / path 0.06× / world_ca 0.29× / climate_eco 0.01×；**stats_hash 2.28×（因哈希 tick 均摊）** |
| 活跃块 avg / max（占块数） | 28.2 / 34（64 块，44%） | 24.5 / 35（256 块，9.6%） |
| 人口（终/出生/死亡） | 628 / 260 / 144；鹿 420（封顶）、狼 70、人 138 | 639 / 299 / 172；鹿 408、狼 72、人 159 |
| 路径 / 火 | 入队 15,497、扩展 221,745、pending max 0；Burns max 4 | 入队 17,678、扩展 322,546、pending max 0；Burns max 4 |
| 内存估算 | 8.294 MiB（热 4.0 + A* 3.0 + occ 1.0 + 其他 0.29） | **32.372 MiB**（热 16.0 + A* scratch 12.0 + occ 4.0 + 空间桶 0.129 + 实体 0.104 + 暖层 0.086 + 其他 0.05） |
| 预算最大用量（1024²） | path 2158/4096、world_ca 40960/262144 等，全部 0 耗尽 | path 2093/4096、world_ca 45056/262144、ai 925/8192、perception 274/2048，全部 0 耗尽 |

**对照 PERF_BUDGET / C-04 的结论**：

1. **常规 tick 余量很大，但只覆盖子集负载**：1024²/512 实体 P95 0.503 ms（4 ms 设计步预算的 12.6%；相对 1× 墙钟 100 ms/tick 仅 0.5%），非哈希 P95 0.479 ms；512² P95 0.431 ms（2 ms 门禁的 21.5%，100 ms 的 0.43%）；1024² 各映射阶段均值 0.02–0.29× C-04 预算（哈希均摊除外）。注意：本原型**未实现 2b 元素/空气/热（C-04 给 0.50 ms）与 PUB（0.25 ms）**、单线程、512 实体 < 默认档 2000 具名个体，且基准中脚本火只烧 4 格（默认小图烧 703 格）；这组数字证明框架/规则/计数预算的量级成立，**不等于全系统性能达标**。
2. **P99 被每 50 tick 的整图 StateHash 击穿**：1024² 哈希 tick 平均 17.44 ms（16 MiB 热层 + 暖层/实体，FNV-1a 实测约 0.96 GB/s），占 850 tick 的 2%，因此 **P99 = 17.30 ms > 8 ms**；512² 同样 4.66 ms > 4 ms。若 C-04/GATE-09 的 P99 把哈希 tick 计入（当前字面是），则 **合同自身矛盾**：STG-8 只给 0.15 ms，而每 50 tick 全量 FNV-1a/blake3 都远超它；要么 P99 门禁排除 HASH tick 并单列 `hash_ms` 预算，要么改增量/分块 Merkle 哈希或降低全量哈希频率。
3. **世界生成**：简化 5 步在 1024² 耗时 152.6 ms（C-04/BUD-GEN 串行 ≤300 ms）；但缺 17 步中的侵蚀/填洼/汇流/河网/过渡，完整管线预算未验证。
4. **内存**：1024² 估算 32.37 MiB < 512 MiB 上限，但高于合同“典型 18–22 MiB”：多出的约 10–14 MiB 来自本原型的稠密 A* scratch（12 B/格=12 MiB）与占用表（4 B/格=4 MiB）。若生产用稀疏/分帧路径或位图占用，可回落；合同未给这两项的显式内存科目（只在流场缓存/CSR 里提到）。
5. **活跃集**：1024² 活跃块均值 24.5/256（9.6%，其中 9 个淡水活跃块常驻 ≈3.5%），接近 ENV-06 的“≤10%”假设；**512² 为 28.2/64（44%）**，小图/高实体密度下该假设不成立，需要按实体数/面积缩放或允许更多并行/降级。

## 集成中暴露的合同问题清单

1. **字段/分块（C-01/K-01 vs 任务书）**：契约 `CHUNK=32×32`（热层块 16 KiB）与 `ECO_BLOCK=64×64`；任务书与原型按 64×64 分块（热层块 64 KiB、暖层同块）。影响活跃块单位、3×3 唤醒范围、ENV-06 的 10%/块数口径与内存元数据（156 B/块 vs 块数减半）。建议：要么明确生产用 CHUNK=32 + ECO_BLOCK=64 双层（本原型 64 仅验证），要么修订 C-01 并把活跃块预算按 64×64 重算。
2. **阶段顺序/命名（C-02 vs 任务书）**：任务书 `Cmd→Perception→AI→Job/Move→Path→World/CA→Climate/Eco→Stats/Hash` 与 C-02 `Command→Environment→Perception→Planning→Adjudicate→Move→Cycle→Event` 不同；尤其 **Path 在 Move 之后**（C-02 在 Planning 内、Adjudicate/Move 之前）、World/CA 在 Stage 6（C-02 是 Phase 2）、Climate/Eco 混入 Cycle。原型用“Path 为下一 tick 服务（1 tick 延迟）+ 阶段预算映射表”兜住；生产需冻结唯一权威阶段表或明确 crosswalk，并决定 PATH 是否移回 Move 前（否则首步寻路延迟/双缓冲路径语义要写进 C-02）。
3. **2b 环境与 PUB 的预算归属**：C-04 1024² 8 阶段预算合计 4.00 ms = 映射后的 3.25 ms + STG-2B 0.50 ms + STG-PUB 0.25 ms；任务书 8 阶段没有 2b（元素/空气/热）与 PUB 的位置，容易把 3.25 ms 误当全步预算。建议在 C-02 阶段表把 2b 绑定到 Environment 阶段、PUB 绑定到 Event 末，并在任务书/验收口径同步。
4. **HASH 的算法/周期/预算冲突（预算+接口）**：C-02/SYS-0086 规定 `HASH` 周期 50、C-04/STG-8 给 0.15 ms、`world_hash` 纯函数 blake3；任务书要 FNV-1a。实测 1024² 全图 FNV-1a 17.44 ms/tick（≈0.96 GB/s，与 PERF_BUDGET 记录的 5.52 ms/5.34 MB 一致），既超 STG-8 百倍，又让 GATE-09 的 P99 必然 FAIL。需要：① 把“哈希 tick 是否计入 P95/P99”写死；② 给 hash 单列真实预算；③ 改增量/分块哈希（脏块更新 + 根合并）或允许后台/分帧；④ 明确 StateHash（原型 FNV-1a）与 world_hash（blake3/非 std 依赖）不同，零依赖纯 std 构建无法实现合同哈希。
5. **C-01/INV-06 稀疏暖层与哈希等价性张力（字段+接口）**：合同说“未分配暖层 ≡ 全零”，但 `world_hash` 只哈希已分配块；本原型 `EcoDynamic` 在 grazed 衰减回 0 后仍保留分配（StateHash 写分配标记），与从未分配的等价状态会得到不同哈希。需要统一规则：哈希前把全零 `EcoDynamic` 归一化为未分配（或阶段 8 DeferredOps 释放后再哈希），否则跨存档/不同操作历史会出现“状态等价、哈希不等价”。
6. **计数预算与 ms 预算无换算表**：本原型给了每阶段固定计数上限（32/2048/8192/4096/4096/262144/8192/8192）并实测从未耗尽；但 C-04 只有 ms 预算，没有计数预算标准与每单位成本。建议在 C-02/FREQ 旁增列“计数预算 + 实测 ns/单位”校准表，并给各部分超限策略（目前 FIRE 取 BTreeMap 前 N 条会饿死高 key；VEGETATION `IdMod(chunk)`+24 块预算在活跃块 >240 时会漏拍；WATER 每 tick 至多 4 块；均需轮转游标/欠账规则）。
7. **活跃集的定义缺失（接口/验收）**：C-02/C-04 只说“活跃块/脏块”，没有规定哪些来源使块活跃、持续多久、谁负责唤醒、如何统计。本原型用“实体/Burns/淡水/2-tick wake_3x3”，1024² 9.6% 但 512² 44%；ENV-06 的 ≤10% 假设未绑定地图档与实体密度。建议在 13 章给 `ActiveSet` 权威定义、来源登记表、`active_chunks` 遥测口径与按档阈值。
8. **Job/Reservation 接口**：合同 Job 带 `steps/pre_reqs/parent/reservations`，本原型只做单步站点工单 + “同坐标开放工单即预留”的简化，验证了库存→派单→认领→执行→回执→超时闭环（50 完成/53 派单/3 重开/0 取消），但暴露：`JOB_CLAIM`(4) 与 `SETTLEMENT`(16) 错峰导致最长 4 tick 派工延迟；工人被阻挡/不可达时靠 160 tick 超时回收（出现 3 次），说明 `Reservation/Destination` 与失败回执需显式接口与更短重试；`JobCycle`/claim 的 O(工单+人口) 扫描在 2000 具名个体/多聚落下需要分桶/矩阵匹配（合同 ≤20 匈牙利未验证）。
9. **`resource` 字段只写不读**：热层 `resource` 按 C-01/H-02A 写入 Fish/Stone/WildCrop/Ore 码，但原型 Job 只看 `veg`/`tree`，`resource` 对行为零影响（只入哈希）。生产要么把采集/渔猎/采矿 Job 接到 `resource`（避免“死字段”），要么明确其为预留并给测试防漂移。
10. **规则/内容接口**：零依赖原型用内置 `DecisionRule` 表（无 serde/RON）；它没有合同 RuleDef 的 `All/Any/Not`、`Exists(Nearest(...))`、Effect 列表、逐规则 cooldown、标签/来源元数据；且“每 tick 所有存活个体结算需求”不是 C-02 的 `NEEDS` 4 tick 分频（原型为简化每 tick 做，8 阶段预算中计入 AI）。迁移到 `wb_data` 真实 DSL 时需带回阈值/权重并验证分频后的事件率不变（C-03 LOD 规则）。
11. **季节/气候只有占位**：`SEASON` 100 tick 只递增 `world.season`，未写 `CLIMATE` 的 `state.ice/flags.SNOW/moist`；`temp` 保持世界生成基准（符合只读规则）；火险/生长季节效应未验证。`Climate/Eco` 阶段名易被误解为气候已实现。

## 已知局限与 `[待验证]`

- **范围**：无 17 步完整世界生成（无侵蚀/填洼/汇流/河网/过渡/编辑重算）、无 2b 元素/空气/热、无天气/灾害、无季节气候场、无战斗（人类/狼互斗）、无渴/睡眠/社交/家庭/婚配/继承、无市场/价格/贸易、无时间轮/延迟命令、无存档往返、无发布/视图层、无并行（单线程）。内容只 13 群系 / 3 物种 / 11 规则；生物上限是全局物种上限，不是区域承载力 `K`。
- **数值**：规则/概率为演示调参（3 次 1000 tick 回归中种群从 320→356、512→628/639，鹿在基准中触顶 420、狼触顶 72/70）；人类每 1000 tick 增长 50% 左右（121/130→159），只说明闭环能跑，不代表平衡。`[待验证]`：不同 seed 的稳定性与种群周期、火在 1024² 上是否越界（基准脚本火只烧 4 格，默认小图烧 703 格，火负载未在 1024² 充分施压）、工单/库存长期（>1000 tick）是否震荡。
- **预算/性能 `[待验证]`**：真实 2000 具名个体 + 2b 环境 + 流场/分帧路径 + 8 线程并行下的整步 P95/P99；热路径零分配（GATE-07，未用 Counting allocator 测）；哈希增量/Merkle 方案与 blake3/CRC 实测；32×32 vs 64×64 块、2048²、空闲机复测；A* 稠密 scratch 12 MiB 的替代（稀疏 open/closed 集、位图 occ）对内存与速度的影响；PathQueue 欠账（pending 峰值本回归为 0，未触发 MAX_PENDING=512/预算耗尽路径；需长距/拥挤场景压测）；FIRE 超 1024 条、VEGETATION 超 24 块/tick 的轮转策略；`JobClaim` 匈牙利/分桶匹配与预留过期回收成本。
- **确定性 `[待验证]`**：单线程同构建同平台 L1 已在本原型通过（含独立进程）；跨线程数/并行分区（GATE-03 1T vs 8T）未测；跨平台/跨构建 L2、全定点 L3 未测；`StateHash` 用 FNV-1a 仅为原型口径，不能替代合同 `world_hash`；当前未覆盖暖层回收/存档往返/命令日志回放。
- 测试机为共享开发机（有后台负载）；本报告 3 次试验中 512² P95 0.386–0.431 ms、1024² 0.494–0.503 ms，波动 <12%；正式基线须按 C-04/GATE-09 在空闲机复测。

## 结果文件

| 文件 | 说明 |
|---|---|
| `results/run_256x160_1000ticks_seed135.json` | 默认 1000 tick 完整指标（阶段耗时、人口/出生/死亡、活跃块、路径、CA、聚落、预算、内存、21 条哈希） |
| `results/determinism.json`、`hashseq_seed{135_run1,135_run2,136_run1}.txt` | 同种子两次 + 不同种子；481 字节规范序列 |
| `results/external_determinism_check.txt` | 两个独立进程 `run` + `cmp` 结果 |
| `results/bench.json`、`bench_512x512.json`、`bench_1024x1024.json` | 3 次试验的逐次与汇总（median/P95/P99、阶段均值/P95、门槛、预算、内存、活动） |
| `results/run_log.txt` | `cargo run --release -- all` 的 stdout |
