# time-machine-branch — I-06 世界时间机器 P1 门控原型

> 标记：`[原型实测·开发机]` `[原型未迁移]`。纯 Rust std、零外部依赖、`#![forbid(unsafe_code)]`、`edition = "2024"`，release `opt-level=3, lto="thin", codegen-units=1`，target `E:\rust\target-tm`。
> 原型不是生产 `wb_save`/`wb_sim`：世界为**玩具模拟**（1024² × 16 平面地形 + 10,000 实体 + 事件/书签 + 6 种命令 + tick 1600 陨石），只验证 I-06 `verdict.md` 的 **P1 门控**（If-世界分支）与 P0 的时间轴/回放/scrub 可行性。

## 1. 范围（对照 `synthesis/ideas/I-06-world-time-machine/verdict.md` 与 `exploration.md` §4）

| 裁决/概念 | 原型实现 | 验证 |
|---|---|---|
| P0 回放观看：关键帧 + 每 tick `StateHash` + 时间轴 scrub + 事件书签 | WTS1 快照（64×64 块 × 16 平面 RLE + 头 + 尾 BLAKE3）；`record_run`（每 100 tick 关键帧、每 tick `state_hash`、命令日志、事件/书签/桶索引）；`scrub`（最近关键帧 + 重放补齐 + 校验）；`replay_all`（逐 tick 校验） | t04–t10、t22、t28、t30 |
| P0：`FirstDivergence` | `first_divergence_tick`（按 `state_hash` 序列定位首个分歧 tick）；陨石 @1600 → 首个分歧 tick **1601** | t15 |
| P1：从任意 tick 分叉（`Branch(T)`） | `branch_world_from_base`：同 `world_seed`、同 `tick`、新 `world_id = blake3("WTM-BRANCH-ID-v1" ‖ parent_world_id ‖ branch_id)`、`branch_id`、`epoch=0`、`seq=0`；`BranchMeta` 编解码（父 `world_id`/tick/`world_hash`/`state_hash`、`seed_policy=SAME`） | t11、t12、t13、t14、t17、t29 |
| 基线等价口径 | `state_hash`（O(1) 增量累加器，不含身份）与 `base_state_hash`（全量 BLAKE3，排除 `world_id/epoch/seq/branch_id`，保留 `tick/world_seed/状态/事实`）；`world_hash` 含身份 | t11、t12、t14、t27 |
| 分支隔离 | 分支演化不触碰 base 世界与主线 `Timeline`；主线 scrub/replay 哈希不变 | t13、t25 |
| P1：增量存储三方案 | **A 全量**：base clone 改身份 → 完整快照（编码+校验+`world_hash`）+ meta；**B 稀疏 delta**：base 关键帧引用 + meta + `SparseDelta`（改动格 `(idx,16B)` 变长差值、实体 upsert/delete、新事件、命令、状态尾 tail；分叉瞬间 delta 为空 294 B）；**B-cow**：64×64 块级 COW（bitmap + 首写复制整块 16 平面 × 4096 B = 64 KiB raw + 实体/事件 delta） | t16、t17、t18、t23、t26、t29、t30 |
| 恢复 | `restore_sparse_cold`（load base 快照 + apply delta）/ `restore_sparse_warm`（clone 内存 base + apply delta）/ `restore_cow_cold`（load base + 覆盖 owned 块 + edelta）；均校验身份一致 | t16–t18、t23、t25、t26、t30 |
| P1：分支对比 diff | `diff_worlds`：人口/聚落/政权/食物/水体/高程和、地形差异格（elev/biome/water/veg）、首个差异格、存活实体差异、分叉后事件差异（common/onlyA/onlyB + 首个差异事件 tick/kind） | t19、t20、t21 |
| P1 门控阈值 | 单分支增量 ≥ 全量快照 50% 或恢复 > 200 ms → 回退仅 P0；否则 GO | `bench.rs` §9 `gate_p1_go` |
| 玩具世界确定性 | 整数 SplitMix64/`derive`/fBm；命令脚本 6 种（RaiseElev/WaterFlood/PaintBiome/Spawn/Kill/Meteor）；`Main`/`NoMeteor`/`MeteorElsewhere`/`ExtraSpawn`/`Clean` | t08、t12 |

**未实现/原型外**：真实 `wb_world`/`wb_save`/`wb_sim`、冻结图/雪/火/水/生态真实写扩散、真实 8 阶段、zstd 压缩（原型只做 RLE）、R0 v0.4 存档段/字段、分支存档容器与 TOC、UI 时间轴、因果链高亮、导出/Remix、跨平台 `DetL2`、生产 2048²/100k 实体。命令与事件类型为玩具子集。

## 2. 算法要点

- **WTS1 快照**：`magic "WTS1" | ver u16 | flags u16 | w u16 | h u16 | tick u64 | epoch u32 | seq u64 | world_seed u64 | world_id[16] | branch_id u64 | rng_state u64 | next_entity_id u32 | next_event_id u32 | metrics(36 B) | terrain_acc[2] u64 | entity_acc[2] u64 | terrain_len u32 + 地形 | entity_count u32 + 32 B×n | event_count u32 + 32 B×n | BLAKE3[32]`。地形按 `64×64 块 × 16 平面`，每块 `mode u8`（0=raw 4096 B；1=RLE：`run_count u16` + `(val u8, len u16)`×n），RLE 不更小则存 raw。校验：magic → 版本 → 尾部 BLAKE3 → 计数上界 → 尾部无多余字节。
- **地形平面主序**：`terrain[p * w*h + y*w + x]`，16 平面。`state_hash` 为 O(1)（头字段 + 3 个 64 位可加性累加器：terrain×2/entity×2，写入时增量更新），`world_hash`/`base_state_hash` 为全量 BLAKE3。
- **稀疏 delta 格式**：`tail(BranchTail 固定 128 B：tick/seq/epoch/branch_id/world_id/rng_state/next_entity_id/next_event_id/metrics/terrain_acc/entity_acc) | n_cells u32 + (idx 差值 varint, 16 B)×n | n_upsert u32 + (id u32, 32 B)×n | n_deleted u32 + id u32×n | n_events u32 + 32 B×n | n_cmds u32 + (tick u64, 17 B)×n`。应用顺序：写格（更新累加器/指标）→ 实体 upsert（按 id 二分/插入）→ 删除 → 追加事件 → 覆盖 tail。
- **COW 块**：`chunk_idx = cy*w/64 + cx`，1 bit/块 bitmap；任何平面字节不同的块整块复制 `PLANES × 4096 B = 65536 B = 64 KiB = CHUNK_RAW_BYTES`（`CHUNK_BYTES=4096` 为每平面块；`extra_bytes` 按整块 64 KiB 计）。
- **唯一性/一致性**：`base_state_hash` 排除身份字段，用于「分支基线 == 母世界 T」与「分支同命令 == 主线同 tick」；`world_hash` 含身份，故分支与主线必然不同（t11/t14/t27 断言）。
- **diff**：O(格数) 逐格比对 + 存活实体双指针归并 + 分叉后事件按键 `(tick, kind, x, y, param, actor)` 顺序比较；`first_diff_event` 给首个差异事件 tick/kind。

## 3. 结果（`[原型实测·开发机]`；i7-12700H/Win11；3 次运行 `results/run1..3.txt`，`results/summary.txt` 中位数）

配置：1024² 世界、10,000 实体、10,000 tick、每 100 tick 全量关键帧（101 个）、脚本 `Main`（tick 1600 陨石 @ (512,512) r=12）、分支自 tick 1200 分叉演化到 2000（+200 tick）。3 次间计时波动 ≈2×（run1 较快，run2/run3 接近；报告取中位并附范围）。

### 3.1 快照 / 回放 / scrub

| 指标 | 中位 | 范围 / 备注 |
|---|---:|---|
| 快照大小 | **5,228,530 B（4.99 MiB）** | RLE 压缩比 3.21×（原始 16 MiB）；重编码逐字节一致 |
| 快照编码（写） | **51.16 ms** | 28.28–54.96；`world_hash` 另计 33.9 ms（19.7–52.6） |
| 快照读取 | **19.94 ms** | 12.85–26.89 |
| `base_state_hash` | 36.82 ms | 19.9–38.1；`state_hash` 0.45 µs |
| 回放 10k tick（顺序、逐 tick 校验） | **4,982.7 ms** | 2,527–5,000；0.492 ms/tick（step 0.491 + hash 0.0017）；`hash_ok=true`，末态 `world_hash` 三次一致 `85092ceb…e3ca` |
| scrub（kf=100，12 个偏移 0–100） | 平均 **30.74 ms** / 最坏 **56.76 ms** | 23.2–49.1 / 35.9–77.1；load 平均 16.87 ms，step 0.339 ms/tick；全部 `hash_ok` |
| scrub @ tick 9999 | 51.21 ms | 37.3–68.0 |
| scrub 512²/kf=40（对比） | 平均 5.26 ms / 最坏 7.25 ms | 快照 1.23 MiB；kf=40 录制 1,017 ms |
| 事件/书签查询 | events 区间 0.023 µs；bookmarks 区间 0.012 µs；next 0.009 µs；bucket 0.014 µs | 时间轴索引 505,940 B（101 关键帧共 534.6 MB —— 每 100 tick 全量关键帧不可持续，见 §5） |

### 3.2 分支创建（tick 1200，A/B/B-cow）

| 方案 | 创建耗时（持久化） | 分叉字节 | 分叉占全量快照 | +200 tick 字节 | +200 tick 占全量 | 恢复（冷） |
|---|---:|---:|---:|---:|---:|---:|
| A 全量复制 | **55.47 ms**（encode 29.9 + world_hash 24.6 + clone/meta） | 5,228,676 B（meta 146 + blob） | 100.003% | 5,242,079 B（100.26%） | — | 12.68 ms |
| **B 稀疏 delta** | **0.0105 ms**（内存物化 clone 另 3.58 ms） | **294 B** | **0.00562%** | **706,708 B**（19,402 格 + 10,117 实体 upsert + 288 事件 + 53 命令） | **13.516%** | **19.42 ms**（暖 8.78 ms） |
| B-cow 块级 COW | 0.003 ms（物化 3.91 ms） | 306 B | 0.00585% | 17,152,423 B（256/256 块 × 64 KiB raw） | 328.05%（失败阈值） | 17.22 ms |

### 3.3 多分支与 diff

| 指标 | 中位/值 |
|---|---|
| 10 分支 × 200 tick 总字节 | **A 52,286,670 B（49.9 MiB）**；**B 稀疏 4,514,610 B（4.31 MiB，8.63%）**；COW 171,434,270 B（163.5 MiB，327.9%） |
| 100 分支 × 20 tick 总字节 | **B 稀疏 37,046,450 B（35.3 MiB，7.085%）**；A 外推 522,866,700 B（498.6 MiB）；COW 1,451,694,350 B（1,384.4 MiB，277.6%） |
| B 稀疏恢复（10 分支平均 / 100 分支平均） | 21.22 ms / 19.01 ms；全部 `state_hash` 一致 |
| diff ms（main@2000 vs if-no-meteor@2000） | **40.69 ms**（20.1–42.7） |
| diff ms（if-no-meteor vs if-extra-spawn） | 34.44 ms（19.6–38.5） |
| diff 结果 | 人口 10006→10008（-2）；地形差异 441 格（elev/biome/veg 各 441，water 0，首格 512512）；事件 289 vs 288、common 142、首差异事件 tick 1600（陨石）；分支间 pop_delta -48、events 288 vs 339、common 0、首差异 tick 1200 |
| 首分歧 tick | 无陨石分支 vs 主线 = **1601**（陨石施于 tick 1600）；同命令（Main）= 无（-1） |
| 确定性/隔离/恢复 | `branch_determinism_ok=1`、`branch_same_cmds_state_eq_main=1`、`branch_same_cmds_base_hash_eq_main=1`、`branch_isolation_ok=1`、`B/Cow/A restore_ok=1` |

### 3.4 10M tick 外推（玩具步长 0.34 ms/tick）

- 命令 10.0 MiB；全量 StateHash 381 MiB（50 tick 采样 7.6 MiB）；事件 110 MiB；每 100 tick 全量关键帧 = 0.5 TiB（不可行）。
- 64 MiB 平衡预算仅放 12 个全量锚点 → 旧间距 833,333 tick，最坏 seek 玩具 282.5 s / 生产步长 2.32 ms 为 1,933 s；近窗口 400 tick seek 玩具 135.6 ms / 生产 928 ms。→ 关键帧 cadence 必须按世界规模与预算自适应，详见 `prototype-results-timemachine.md`。

## 4. P1 门控结论：**GO（限稀疏 delta 方案；块级 COW NO-GO）**

| 门控条件（`verdict.md`） | 实测（3 次中位） | 判定 |
|---|---|---|
| 单分支增量 < 全量快照 50% | 分叉 0.00562%；+200 tick 13.516%；10 分支 8.63%；100 分支（×20 tick）7.085% | **PASS** |
| 恢复 ≤ 200 ms | 稀疏冷 19.42 ms（最坏 run 49.35）/ 暖 8.78 ms / 全量 12.68 ms / COW 17.22 ms | **PASS** |
| 确定性/基线等价/隔离/首分歧 | `state_hash`/`base_state_hash` 等价；首分歧 1601；主线不变；`world_hash` 含身份 | **PASS** |
| COW 块级 | +200 tick 为全量 328%（diffuse 写到 256/256 块，每块 64 KiB raw 未压缩） | **FAIL → 不采用** |

**结论**：I-06 P1「If-世界分支」按「**base 关键帧引用 + `BranchMeta` + 稀疏格/实体/事件/命令/tail delta**」通过门控（GO），条件：走 R0 v0.4 登记 `BranchMeta`/delta 字段与 `base_state_hash` 口径；生产 `wb_save` 用 zstd 后全量快照更小，但稀疏 delta 同样可压缩，比例量级保持；**块级 COW 驳回**（弥散写使 100% 块变脏，且每块整块 raw 复制未压缩）。**长时分支须再锚定**：稀疏 delta 随演化线性增长（本玩具 ~3.5 KB/tick，约 700 tick 将触及全量 50%），P1 实现须规定「分支 delta > 阈值（建议 25% 全量）时固化为分支自己的新关键帧 / 关键帧链」，否则长分支达不到阈值。

## 5. 对蓝图的回写建议（详见 `synthesis/blueprint/prototype-results-timemachine.md`）

1. 12 章：新增 `base_state_hash(world)`（排除身份字段）作为分支基线/对比口径；`world_hash` 保留身份，不能用于分支 vs 主线同 tick 比较；`state_hash` 不含身份，可做首分歧。
2. 12 章分支存档：采用稀疏 delta（keyframe 引用 + meta + cell/entity/event/command/tail delta），分叉成本 O(1)（294 B、0.01 ms）；禁止块级 COW；delta 超过全量 25% 再锚定。
3. 12 章 keyframe cadence：每 100 tick 全量关键帧在 1024² 为 0.5 TiB/10M tick，必须自适应（按预算选间距或 delta 关键帧）；scrub 延迟 ≈ load(10–20 ms) + 步长×≤cadence。
4. 11 章时间轴 UI：scrub 松手后精确落点（本玩具 1024² 平均 31 ms、最坏 57 ms；生产步长更慢时应按 cadence 控制）；查询索引 <0.1 µs 可忽略。
5. `FirstDivergence`：陨石命令在 tick 1600 施加 → state_hash 首分歧在 **1601**（命令后下一状态），测试/文档口径统一。

## 6. 复现命令

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-tm'
cd "E:/新worldbox项目调查/参考项目/prototype/time-machine-branch"
cargo test --release                         # 29 项集成自测（+5 文档/单测空壳）：全过
cargo build --release                        # 无警告
"E:/rust/target-tm/release/time-machine-branch.exe" > results/run1.txt   # ~23–42 s/次
# 重复 3 次 → run2.txt / run3.txt，然后汇总中位：
python -I tools/summarize.py results         # → results/summary.txt
```

## 7. 本次修复的 5 个失败测试（2026-12-17）

| 测试 | 根因 | 修复 |
|---|---|---|
| `t10_bookmark_navigation_boundaries` | tick 0 的 `step` 产生 `EV_CHRONICLE`（importance ≥40）→ 书签位于 tick 0，`prev_bookmark(t,0)` 语义上应为 Some（测试误设无书签） | 断言改为：`first==0` 时 `prev(0)==首书签`；否则 `prev(first-1)` 为 None 且 `prev(first)==first`；补 `next(last+1)` 为 None（强度不降） |
| `t14_branch_same_cmds_matches_main_content` | 断言要求分支 `world_hash == main600.world_hash`，但 `world_hash` 含 `world_id/branch_id` 身份，分支必不同（口径已由 `base_state_hash` 承担） | 改为 `base_state_hash`/`state_hash` 相等 + `world_hash` 不等；恢复后断言 `rw.world_hash==sb.world.world_hash` 且 `rw.base_state_hash==main600.base_state_hash` |
| `t16_sparse_delta_equals_full_snapshot` | 「全量分支恢复一致」拿分叉点（tick 300）的 full 分支对比已演化（tick 500）的稀疏分支（状态时点不同） | 改为对同一终点状态 `save_snapshot(sb.world)`→`load_snapshot` 校验 `world_hash/state_hash/base_state_hash` 全等；保留稀疏 < 全量/2 断言（用同一 base 的 `create_full_branch` 字节） |
| `t18_cow_restore_equals_full` | 常量混淆：`CHUNK_BYTES=4096` 是每平面块，COW 整块 = 16 平面 × 4096 = 65536 B；`CowBranch::extra_bytes` 也按 4096 少算 16×（实现 bug） | 新增 `CHUNK_RAW_BYTES = PLANES * CHUNK_BYTES = 65536`；`extra_bytes` 改用它；测试断言整块总和及 `extra_bytes` 公式 |
| `t30_clean_script_zero_commands` | 测试从 `tl()`（Main 脚本世界）取 tick 100 的 `base`，却用 `t`（Clean 脚本）的关键帧恢复，base 不同 | `base` 改为 `load_snapshot(&t.keyframe_at(100).blob)` |

另清理 `snapshot.rs`/`world.rs` 4 个 unused-assignment 警告，`cargo build --release` 现零警告。

## 8. 目录

```text
prototype/time-machine-branch/
  Cargo.toml  Cargo.lock
  README.md
  STATUS.md
  src/{lib,main,world,snapshot,timeline,branch,bench,blake3,rng}.rs
  tests/selftest.rs            # 29 项
  tools/summarize.py           # 3 次 run → summary.txt 中位
  results/{run1,run2,run3,summary,tests}.txt
```
