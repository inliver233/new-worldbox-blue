# time-machine-branch — I-06 时间机器（回放/scrub + If-世界分支）P1 门控原型结果（2026-12-17）

> 标记：`[原型实测·开发机]` `[原型未迁移]`。测试机 i7-12700H（14C/20T）、Win11 10.0.26100、rustc 1.100.1、release `opt-level=3, lto="thin", codegen-units=1`、**纯 std 零依赖**、`#![forbid(unsafe_code)]`；3 次运行中位（`results/run1..3.txt` → `results/summary.txt`）。原型不是生产 `wb_sim`/`wb_save`：世界为 1024² × 16 字节平面地形 + 10,000 实体 + 事件/书签 + 6 种命令（tick 1600 陨石 @ (512,512) r=12）的**玩具模拟**；键帧为每 100 tick 全量 WTS1 快照（RLE，无 zstd）。
>
> - 代码与复现：`E:/新worldbox项目调查/参考项目/prototype/time-machine-branch/`（`README.md` 含格式/算法/测试修复/复现命令；`src/{lib,main,world,snapshot,timeline,branch,bench,blake3,rng}.rs`、`tests/selftest.rs`、`tools/summarize.py`）
> - 原始输出：`E:/新worldbox项目调查/参考项目/prototype/time-machine-branch/results/{run1,run2,run3,summary,tests}.txt`
> - 测试：**29 项集成自测全过**（`cargo test --release`；另 5 项为 lib/main 空壳；`cargo build --release` 零警告）
> - 输入：`synthesis/ideas/I-06-world-time-machine/verdict.md`（P1 门控阈值）、`exploration.md` §4；对应 TM-04 分支、TM-05 分支对比、TM-12 调试器，顺带 TM-08/TM-09 切片

## 0. 结论（门控判定）

**GO（仅限「base 关键帧引用 + meta + 稀疏格/实体/事件/命令/tail delta」方案；块级 COW NO-GO）**，条件：R0 v0.4 登记 `BranchMeta`/delta 字段与 `base_state_hash` 口径；分支 delta 超过阈值时须再锚定（见 §5 发现 4）。

| 门控条件（`verdict.md:13`） | 实测（3 次中位） | 判定 |
|---|---|---|
| 单分支增量 < 全量快照 50% | 分叉 **0.00562%**（294 B）；+200 tick **13.516%**（706,708 B）；10 分支 ×200 tick **8.63%**；100 分支 ×20 tick **7.085%** | **PASS** |
| 恢复 ≤ 200 ms | 稀疏冷 **19.42 ms**（3 run：15.06 / 49.35 / 19.42）；暖 8.78 ms；全量 A 12.68 ms；COW 17.22 ms | **PASS** |
| 确定性 / 基线等价 / 隔离 / 首分歧 | 全为 1 / true；首分歧 **1601**（陨石施于 1600）；同命令 = 无分歧（-1） | **PASS** |
| 块级 COW | +200 tick **328.05%**（256/256 块全脏，每块 64 KiB raw） | **FAIL → 驳回** |

## 1. 原型覆盖范围（对照 I-06 裁决 P0/P1 与 12 章）

| 要素 | 原型实现 | 验证 |
|---|---|---|
| WTS1 快照（RLE 64×64 块 × 16 平面 + 头 + 尾 BLAKE3） | `snapshot.rs`：`encode_terrain/decode_terrain`、`save_snapshot/load_snapshot`；坏 magic/版本/截断/坏校验/计数上界/尾部多余字节全部拒绝 | t01–t03、t28 |
| 时间轴录制（命令日志 + 每 tick `state_hash` + 每 100 tick 关键帧 + 事件/书签/桶索引） | `timeline.rs::record_run`：101 关键帧、619 命令（10,523 B）、3,608 事件、210 书签（importance ≥40，含 tick 0 编年史）、索引 505,940 B | t08、t09 |
| 顺序回放 + 逐 tick 校验 | `replay_all`：从 tick 0 快照重演 10,000 tick，逐 tick 比 `state_hash`，0 mismatch，末态 `world_hash` == 录制末态 | t04、t30 |
| 时间轴 scrub（最近关键帧 + 重放补齐 + StateHash 校验） | `scrub`：`partition_point` 选 kf → `load_snapshot` → `step` 补齐 → `verify_world_state` | t05–t07、t22、t26 |
| 书签/事件导航边界 | `next_bookmark`/`prev_bookmark`/`events_in_range`/`bookmarks_in_range`/`bucket_event_count`/`nearest_keyframe_tick` | t09、t10 |
| 分支身份（`world_seed` 不变、新 `world_id`/`branch_id`、`epoch=0`、`seq=0`） | `branch_world_from_base` + `make_branch_identity`；`BranchMeta` 编解码 | t11、t12、t29 |
| 基线等价口径 | `state_hash`（O(1)，不含身份）、`base_state_hash`（全量 BLAKE3，排除 `world_id/epoch/seq/branch_id`）、`world_hash`（含身份） | t11、t14、t27 |
| 隔离 | base 世界与主线 `Timeline` 不被分支修改；主线 scrub/replay 哈希不变 | t13、t25 |
| 方案 A 全量分支 | 快照复制 + meta | t14、t16、t26 |
| 方案 B 稀疏 delta | 改动格 (idx,16B) 变长差值 + 实体 upsert/delete + 事件/命令 + 128 B tail；分叉空 delta | t12、t14、t16、t17、t23、t25、t26、t29、t30 |
| 方案 B-cow 块级 COW | bitmap（1 bit/64×64 块）+ 首写复制整块 16 平面×4096 B=64 KiB + 实体/事件 delta | t18 |
| 恢复三路径 | `restore_sparse_cold/warm`、`restore_cow_cold`；校验恢复身份 == meta 身份 | t16–t18、t23、t25、t26、t30 |
| `FirstDivergence` | `first_divergence_tick`（按 `state_hash` 序列；`NoMeteor` vs 主线 = 1601） | t15 |
| 分支对比 diff | `diff_worlds`：指标、地形逐格（elev/biome/water/veg + 首差异格）、存活实体、分叉后事件（common/only/first） | t19–t21 |
| 多分支隔离/确定性 | 同 keyframe 同 branch_id 同命令 → 同 `world_hash`；不同 branch_id → 内容同、`world_hash` 异 | t12、t25 |

**未实现（原型外）**：真实 `wb_world`/`wb_save`/`wb_sim`；zstd 压缩（意味着生产全量快照更小、稀疏 delta 比例会高于本原型的 RLE-only 口径，需在 `wb_save` 上复测）；真实 8 阶段与 100k 实体/2048²；分支存档容器/TOC/命名空间落盘；R0 v0.4 段字段；UI 时间轴；因果链高亮；导出/Remix；跨平台 `DetL2`；冷账本 `ColdFold`；分支配额/清理。

## 2. 快照 / 回放 / scrub 实测（3 次中位，括号为 3 run 范围）

| 指标 | 中位 | 范围 / 备注 |
|---|---:|---|
| 快照大小 | **5,228,530 B（4.986 MiB）** | 原始 16 MiB；RLE 3.209×；重编码逐字节一致（`snapshot_reencode_eq=1`） |
| 快照编码（写） | **51.16 ms** | 28.28–54.96；每关键帧均值同量级（关键帧 101 个共 534,594,012 B = 509.8 MiB） |
| 快照读取 | **19.94 ms** | 12.85–26.89 |
| `world_hash` / `base_state_hash` | 33.91 ms / 36.82 ms | 19.7–52.6 / 19.9–38.1（标量 BLAKE3，全图 16 MiB + 实体/事件） |
| `state_hash` | **0.453 µs** | 每 tick O(1) 增量累加器 |
| 关键帧查找 | 0.0143 µs | binary search |
| 回放 10k tick | **4,982.7 ms** | 2,527–5,000；**0.492 ms/tick**（step 0.491 + hash 0.0017）；load 21.3 ms；`hash_ok=true`；三次末态 `world_hash` 一致 `85092ceb67c45e843251be0dd7faa69e3cf1b4e29f99ea5c420b3c7afd67e3ca` |
| scrub 平均（kf=100，12 偏移） | **30.74 ms** | 23.17–49.12 |
| scrub 最坏（offset=99） | **56.76 ms** | 35.85–77.14（≈ load 17 ms + 99×0.34 ms） |
| scrub @ offset 0 / 100 | 15.36 / 17.65 ms | 即纯 load 开销 |
| scrub step 单步 | 0.339 ms/tick | 0.242–0.479；104 次 scrub 全部 `hash_ok` |
| scrub @ tick 9999 | 51.21 ms | 37.27–67.98；`hash_ok` |
| 512²/kf=40（对比） | 平均 5.26 ms / 最坏 7.25 ms | 快照 1.23 MiB；kf=40 录制 1,017 ms |
| 事件区间 / 书签区间 / next 书签 / 桶计数查询 | 0.023 / 0.012 / 0.009 / 0.014 µs | 索引查询可忽略 |

**解读**：1024² 玩具世界 scrub 主要成本是快照读取（~15–20 ms）+ 按步长重放（≤cadence×0.34 ms）；kf=100 时最坏 ≈57 ms（3 run 峰值），满足「松手后精确落点」的交互量级，但 10M tick × 每 100 tick 全量关键帧 = 0.5 TiB（§3.4），生产必须自适应 cadence 或 delta 关键帧。3 次 run 中 run1 明显快于 run2/3（机器背景负载/降频，~2×），中位已含此波动。

## 3. If-世界分支实测（tick 1200 分叉 → 2000，+200 tick，省略陨石）

### 3.1 创建与存储

| 方案 | 创建耗时（持久化） | 分叉字节 | 分叉占全量 | +200 tick 字节 | +200 tick 占全量 | 恢复（冷） |
|---|---:|---:|---:|---:|---:|---:|
| A 全量复制 | **55.47 ms**（encode 29.9 + world_hash 24.6 + clone/meta 1.0；范围 54.0–80.3） | 5,228,676 B（meta 146 + blob 5,228,530） | 100.003% | 5,242,079 B（100.259%） | — | 12.68 ms（12.27–19.87） |
| **B 稀疏 delta** | **0.0105 ms**（0.0076–0.0318；内存物化 clone 另 3.58 ms） | **294 B** | **0.00562%** | **706,708 B** | **13.516%** | **19.42 ms**（15.06–49.35）；暖 8.78 ms（5.42–13.53） |
| B-cow 块级 COW | 0.003 ms（物化 3.91 ms） | 306 B | 0.00585% | 17,152,423 B（owned 256/256 块 × 64 KiB raw） | **328.05%** | 17.22 ms（15.19–32.11） |

- B 稀疏 delta 组成（+200 tick）：改动格 19,402（≈165 B/tick × 200，17.7 B/格含 varint）；实体 upsert **10,117**（每 tick 全部存活实体移动 → 全量 upsert，36 B/条 ≈ 356 KB）；删除 0；新事件 288（32 B）；命令 53（25 B）。
- COW 失败原因：每 tick 24 个随机环境格写 + 命令扩散，200 tick 内覆盖全部 256 个 64×64 块（1024²）；整块 raw 64 KiB 未压缩，对比 RLE 快照（约 20 KiB/块等效）为 328%。**弥散写场景下块级 COW 不可用**（即使 zstd 后每块压缩，也通常 ≥ RLE 全量）。

### 3.2 多分支总存储

| 场景 | A 全量 | **B 稀疏 delta** | COW 块级 |
|---|---:|---:|---:|
| 10 分支 × 200 tick | 52,286,670 B（49.9 MiB） | **4,514,610 B（4.31 MiB，8.63%）**；均 451,461 B/分支（4,868 格） | 171,434,270 B（163.5 MiB，327.9%） |
| 100 分支 × 20 tick | 522,866,700 B（498.6 MiB；10 分支实测均值 ×100 外推） | **37,046,450 B（35.3 MiB，7.085%）**；均 370,464 B/分支（529 格） | 1,451,694,350 B（1,384.4 MiB，277.6%） |
| 恢复校验 | `restore_ok=1` | 10 分支均 21.22 ms、100 分支抽 5 均 19.01 ms；`state_hash` 全部一致 | 10 分支均 23.38 ms；一致 |
| 创建总耗时 | — | 100 分支持久化创建合计 **0.177 ms**；但 `refresh_delta`（全图逐格 diff + 编码）合计 3,011.9 ms（≈30 ms/分支 ×20 tick），10 分支 ×200 tick 的单次 delta 计算 37.1 ms | `refresh_delta` 100 分支合计 899.8 ms（只扫块，不含编码；但字节爆炸） |

### 3.3 确定性与对比

| 项 | 结果 |
|---|---|
| 分支确定性（同 kf/同 branch_id/同命令） | 相同 `world_hash`（`branch_determinism_ok=1`） |
| 同命令分支 vs 主线内容 | `state_hash` 相等、`base_state_hash` 相等（`branch_same_cmds_*_eq_main=1`）；`world_hash` 因身份不同而不同 |
| 隔离 | base `state_hash` 不变、主线 scrub@1800/@2000 `hash_ok`（`branch_isolation_ok=1`）；t13/t25 同 |
| 首分歧 | 无陨石分支 vs 主线：**1601**（陨石施于 tick 1600）；同命令分支：无（-1） |
| diff（主线@2000 vs 无陨石@2000） | **40.69 ms**（20.11–42.75）；pop 10006→10008（-2）；地形差异 441 格（elev/biome/veg 441、water 0，首格 512512）；事件 289 vs 288、common 142、onlyA 147 / onlyB 146、首差异事件 tick 1600；`diff_pop_delta=-2` |
| diff（无陨石@2000 vs 额外 Spawn@2000） | 34.44 ms（19.57–38.47）；pop_delta -48；地形差异 441 格；事件 288 vs 339、common 0、首差异 tick 1200；`entity_only_b_alive ≥ 40`（t21） |

### 3.4 10M tick 外推（玩具步长 0.339 ms/tick；`tenm_*`）

- 命令 10.0 MiB；每 tick 全量 StateHash 381 MiB（50 tick 采样 7.6 MiB）；事件 110 MiB；书签 12.8 MiB；每 100 tick 全量关键帧 **0.5 TiB**（不可行）。
- 64 MiB 平衡预算 → 12 个全量锚点 → 旧间距 833,333 tick，最坏 seek 玩具 282.5 s / 生产步长 2.32 ms 下 1,933 s；近窗口 400 tick seek 玩具 135.6 ms / 生产 928 ms。
- 结论：10M tick（约 10 万年@400 tick/年）必须用「命令日志 + 稀疏检查点 + 近窗口 delta 关键帧」分层，全量锚点仅按 ~64 MiB 预算稀疏放置；拖动过程用统计/摘要预览（与 `exploration.md` §3.4 一致，本原型给出实测锚点）。

## 4. 对蓝图的具体回写建议

1. **12 章（哈希口径）**：新增 `base_state_hash(world)`（同一预映像但排除 `world_id/epoch/seq/branch_id`，保留 `tick/world_seed/状态/事实`）；`world_hash` 保留身份，**不能**用于「分支 vs 主线同 tick」比较；`state_hash` 不含身份，用于首分歧/每 tick 校验。本原型 t11/t14/t27 给出可运行断言。
2. **12 章（分支存档 / R0 v0.4）**：P1 分支持久化 = `base_keyframe_ref(tick, world_hash) + BranchMeta(parent_world_id/tick/world_hash/state_hash、world_id、branch_id、seed_policy=SAME、kind) + 稀疏 delta(格/实体/事件/命令/tail)`；分叉 O(1)（294 B、0.01 ms）；**不采用块级 COW**（弥散写 + 未压缩块 328%）。
3. **12 章（关键帧 cadence）**：每 100 tick 全量关键帧在 1024²/5 MB 快照下 10M tick 需 0.5 TiB；须按「全量锚点预算（如 64 MiB → ~12 个）+ 近窗口 delta 关键帧 + 按需重放」三档；scrub 延迟模型 `load(≈15–20 ms) + steps × step_ms(0.34 toy / 2.32 生产)`。
4. **12 章（分支 delta 再锚定）**：稀疏 delta 随分支演化线性增长（本玩具 ~3.5 KB/tick：~165 B/tick 格 + ~1.8 KB/tick 实体 upsert + 事件/命令），**约 700 tick 触及全量 50% 门控**（5.23 MB × 50% ÷ 3.5 KB/tick ≈ 740 tick）。P1 实现必须规定：分支 delta > 全量 25% 时固化为分支自己的新关键帧（delta 链/关键帧链），并重设 `base_kf_ref`；否则长分支（如从第 1 年分叉跑到第 100 年）虽内容正确但不再满足增量门槛。实体 delta 可用「上一关键帧相对 diff」或按实体变更日志压缩。
5. **11 章（时间轴 UI）**：查询索引 µs 级；scrub 精确落点 1024² 玩具 31 ms 平均/57 ms 最坏（kf=100），生产中应保持 cadence ≤100 tick + 后台线程执行、拖动中显示预览；书签/事件跳转直接可用（含 tick 0 书签的边界语义：`prev_bookmark(0)` 返回 tick 0 书签）。
6. **22/26 章（事件与测试口径）**：`FirstDivergence` 定义为首个 `state_hash` 不同的 tick（命令在 tick T 施加 → 首个分歧在 T+1）；测试族补充：基线等价、身份敏感、隔离、同命令等价、稀疏恢复 == 全量、COW 字节公式、干净脚本零命令分支。

## 5. 本次修复（5 项失败测试 → 29/29 通过）

1. `t10` 书签边界：tick 0 编年史事件（importance ≥40）产生 tick 0 书签，`prev_bookmark(0)` 语义上为 Some → 断言改为按 `first==0` 分支并补 `next(last+1)` 边界（不降强度）。
2. `t14` 同命令等价：改用 `base_state_hash`/`state_hash` 相等 + `world_hash` 不等（身份含于 `world_hash`）；恢复后 `rw.world_hash == sb.world.world_hash` 且 `rw.base_state_hash == main600.base_state_hash`。
3. `t16` 稀疏 == 全量：全量对比改为对同一终点 `save_snapshot(sb.world)`→`load_snapshot`；字节比仍用同一 base 的 `create_full_branch`。
4. `t18` COW 块公式：实现 bug——`CowBranch::extra_bytes` 用 `CHUNK_BYTES(4096)` 少算 16×；新增 `CHUNK_RAW_BYTES = PLANES × CHUNK_BYTES = 65536` 并同步 `extra_bytes` 与测试断言。
5. `t30` 干净脚本：测试从 Main 时间轴取 base 却用 Clean 时间轴恢复 → base 改为 `load_snapshot(&t.keyframe_at(100).blob)`。
6. 另清 4 个 unused-assignment 警告。

## 6. 未覆盖 / `[待验证]`

- 生产 `wb_save` 的真实量级（1024²/20k 实体 zstd 全量 6–8 MiB、2048²/100k 25–32 MiB）下，稀疏 delta / 全量比例与 zstd 后大小；本原型 RLE-only（4.99 MiB）且 10k 实体全部每 tick 移动（实体 upsert 偏高）。
- 分支 delta 再锚定/关键帧链策略与阈值（25%）的实际效果；delta 压缩（格差值 v2、实体字段级 delta、zstd）。
- 2048²/100k 分支创建/恢复/scrub 时延；scrub 在后台线程与 60 fps UI 下的调度与取消。
- 分支存档容器、TOC、命名空间、配额/清理、联机 `world_id` 拒绝、防作弊口径（不做）。
- 真实事件账本 10 万条 `HistoryEvent` + `cause_tree`/`person_timeline` 查询（P2 范围，本原型只有 3,608 事件玩具索引）。
- 空闲机复测（3 次 run 间计时 ≈2× 波动，run1 较快；中位偏保守）。
