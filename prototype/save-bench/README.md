# save-bench — 《新世界盒》存档/哈希/回放原型

独立 Cargo 项目（**纯 std，零外部依赖**，`#![forbid(unsafe_code)]`），用最小但真实的代码验证蓝图 12 章《确定性存档与重放》与 `CONTRACTS-R0.md` v0.2 存档段 0–22（`C-03/SAVE-00..22`）的可实现性，并给出真实硬件上的实测数字。不是游戏，不是生产 `wb_save`。

- 实测结果与结论：`synthesis/blueprint/prototype-results-save.md`（并已在 `prototype-results.md` 末尾追加链接小节）
- 摘要：`synthesis/blueprint/prototype-results-SUMMARY.md`
- 原始输出：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`；汇总 `results/summary.txt`；单测 `results/tests.txt`
- 标记约定：`[原型实测·开发机]`、`[原型未迁移]`（蓝图术语：原型未覆盖到生产实现的部分）。

## 环境与构建

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1`、`x86_64-pc-windows-msvc`
- 测试机：12th Gen Intel(R) Core(TM) i7-12700H（14 核 / 20 逻辑线程，24 MiB L3）、15.8 GiB RAM、Windows 11 Home China 10.0.26100
- 依赖：**无**（不连 crates.io）。哈希为自写标量 BLAKE3（见下），RNG 自写 SplitMix64 / xoshiro256**，无 serde/bincode/rayon/zstd。
- 构建配置：`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1`
- 独立 target 目录（不写 C 盘）：

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-save'
cd prototype/save-bench
cargo test --release                    # 18 项单测（约 0.16 s）
cargo run --release                     # 全量基准（约 25–35 s，stdout）
cargo run --release > results/runN.txt  # 或直接运行 target-save/release/save-bench.exe
python tools/summarize.py               # 3 次运行取中位数 → results/summary.txt
```

## 模块

| 文件 | 内容 | 正确性校验 |
|---|---|---|
| `src/blake3.rs` | 自写 BLAKE3（标量参考实现，32 B 输出，增量 update，1024 B chunk 二叉 Merkle 树）。生产用 `blake3` crate（SIMD/rayon） | 官方测试向量 len=0/1/2/3/4/1024/1025/2048/3072/4096 全过；增量==一次性 |
| `src/rng.rs` | `splitmix64`/`derive`（无状态派生）、`SplitMix64`、`Xoshiro256`（入档 PRNG 子流）、整数 Q8 值噪声/fBm（仅合成地形） | SplitMix64 参考向量；xoshiro 可复现；噪声有界 |
| `src/world.rs` | 合成世界状态 + 极简确定性模拟（8 阶段语义简化）：1024²/2048² 热层 `TerrainBase` 16 B/格（12 字段按 R0 §1.2 偏移拆 16 字节平面，**64×64 块**）、稀疏 `EcoDynamic`（64×64，2 B/格）与 `ElemChunk`（32×32，4 B/格）、定长 64 B 实体名册（10k–100k）、物品/预留/工单/ops 窗口/亲属边/信念/outbox/事实/运输/政权/聚落/市场/天气/灾害/定时操作/信仰/编辑账本/PRNG 流/叙事日志/外部输入；5 种命令 `RaiseElev/WaterFlood/PaintBiome/Spawn/Kill` | 见各单测 |
| `src/save.rs` | WBSV 容器（头 50 B + TOC 55 B/条 + meta + 段体 + footer 40 B）、段 0–22 编码/解码、18A 平面 RLE、`world_hash`/`PartsHash`、9 步读档精简版、结构校验、简化 v0→v1 迁移 | 往返/损坏/版本/哈希/边界/迁移/RLE 单测 |
| `src/replay.rs` | NWRP v1 录制/校验：初始快照（WBSV）+ 命令记录 + 周期 StateHash（hash + 8×16 B parts）+ End；Speed/Pause 仅观众；失步报首个不匹配 tick/部件 | 往返校验、篡改命令/快照/截断/指纹拒绝 |
| `src/bench.rs` | 基准驱动（BLAKE3 吞吐、world_hash、RLE、存档/读档 3 档、10,000 tick 回放、迁移、冒烟） | — |
| `src/main.rs` | `#![forbid(unsafe_code)]` + 模块装配 | — |

## 原型格式（`.wbsv`）

```text
0   4   magic "WBSV"
4   2   format_major=1 | 6 2 format_minor=0 | 8 4 flags (bit2=含 meta JSON)
12  32  generator_fp
44  4   meta_len | 48 2 section_count (=23)
50  ... TOC ×N：{ id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32] }（55 B/条，id 升序，offset 绝对）
...     meta JSON（UTF-8）
...     段体（段号 0..22 升序）
尾  32  file_hash = blake3(文件头+TOC+meta+全部段体)
尾  8   file_len（u64，含 footer 自身；防截断/拼接）
```

- 读档顺序与 R0 约束②一致：magic → 版本（更高 major 先拒绝）→ TOC 范围/重叠/上限 → footer `file_len`/`file_hash` → 逐段 `section_hash` → `world_id`/`rule_hash`/`content_hash` 门禁 → 段解码（计数×记录长 ≤ 剩余字节的 DecodeLimit 检查；RLE `Σrun == 4096`）→ 结构校验（实体/物品/工单/事实 ID 严格递增、高水位、坐标范围、`Fact.tick ≤ tick`、`chunk_states.last_tick ≤ tick`、`warm_alloc`/`elem_active` 与暖层一致、outbox `deliver_at > tick`）→ 核账（各表长度 ≤ 高水位）→ 返回（生产在此 `mem::swap`）。
- 段实现（23 段全部写出，空表也占段）：0 magic、1 header_toc（段体=版本/flags/generator_fp/meta）、2 world_id、3 rule_hash、4 content_hash、5 clock_rng_root（tick/epoch/seq/world_seed）、6 id_highwater（13×u64）、7 roster（64 B/实体）、8 kin_edges、9 custody_reservations（items+reservations）、10 chunks_state（24 B/块）、11 jobs_ops（jobs 40 B + ops 窗口 48 B）、12 beliefs、13 outbox、14 facts（36 B）、15 transport、16 world_state（子区 16A 政权/16B 聚落+市场/16C 天气+灾害+定时操作/16D 信仰/16E 规则+PRNG 流）、17 mods、18 terrain（18A RLE 热层/18B eco/18C elem/18D gen+edit_log）、19 patches（空）、20 mod_data（空）、21 narrative_log、22 external_inputs。
- 18A 编码：每块（64×64）16 个字节平面各自 RLE，`(value u8, len u16)` 3 B/run，平面头 `run_count u16`；`Σrun == 4096` 强校验。格式 0 = plane RLE。

### `world_hash`（原型口径）

`blake3("WBH1" ‖ domain ‖ 覆盖项)`，覆盖：
- clock（tick/epoch/seq/world_seed）、world_id、13 域高水位；
- 热层 16 MiB/64 MiB **原始规范平面字节**（chunk 行主序；与蓝图“归一化 RLE 字节”覆盖语义相同，省去每次哈希的 RLE 编码）；
- 已分配暖层（18B/18C）、chunks_state、roster、kin_edges、items+reservations、jobs+ops、beliefs、outbox、facts、transport、world_state（16A–16E）、edit_log/gen（18D）。

**不覆盖**（但进 `file_hash`）：`narrative_log`（段 21）、`external_inputs`（段 22）、`mods`/`patches`/`mod_data`、meta JSON、容器头/TOC、派生缓存（原型无派生缓存）。单测验证：改叙事/外部输入/Mod 清单 → `world_hash` 不变而 `file_hash` 变；改热层 1 格/实体/PRNG 流/tick → `world_hash` 变。

`PartsHash`：8 部件各 16 B 截断（`terrain / warm / roster / items_jobs / world / facts / rng / meta`），失步时先定位部件（原型仅在 StateHash 失配时计算当前 parts，不拖慢正常回放）。

### NWRP v1（原型）

```text
Header: "NWRP" | ver u16=1 | flags u16=0 | build_hash[32] | content_hash[32] | rule_hash[32] | generator_fp[32]
        | tick_hz=10 | dt_ms=100 | ticks_per_year=400 | seed u64 | start_tick u64 | world_id[16]
        | snap_len u32 | snap[WBSV] | header_hash[32]（覆盖前面全部头字节）
Record: len u32 + { tick u64, seq u64, kind u8, body }
  kind=1 Cmd: cmd_kind u8 + 8 B 参数（seq 去重；在 tick 的阶段 1 应用）
  kind=2 StateHash: world_hash[32] + parts[8×16 B]
  kind=3 Speed / kind=4 Pause: 1 B（仅观众，不改变状态）
  kind=5 End: end_tick u64 + final_hash[32]
```

录制脚本用独立 `SplitMix64(cmd_seed)` 生成命令（每 16 tick 1–2 条，5 种命令），只在录制时读世界选合法坐标/目标；回放只读日志。未实现 Keyframe / ExternalInput 记录 `[原型未迁移]`。

### 简化 v0→v1 迁移

`encode_v0_legacy` 构造 major=0、旧 0..19 段号的简化旧档：旧 5 只有 tick/epoch/seq（24 B）、旧 6 只有 8 域高水位（64 B）、旧 9 仅 items、旧 10=reservations、旧 11 无 ops 窗口、旧 16 仅 16A、旧 17=world_seed+salt、旧 18 仅 18A、旧 19=旧校验占位、无 20–22。`migrate_v0_to_v1` 重编号并记 `Assumption::MissingField`（salt、5 个新域高水位、legacy reservations 合并、chunks_state 默认 Active、ops 窗口、16B–16E、新 17 mods、18B–18D、patches、mod_data/narrative_log/external_inputs，共 12 条），重建 v1 容器后走正常读档；对 `World::minimal(64,64)` 迁移后 `world_hash` 与原 v1 一致。真实 v0-draft12（固定段序无 TOC）未实现 `[原型未迁移]`。

## 结果摘要（3 次运行中位数；详见 `results/summary.txt` 与 `prototype-results-save.md`）

| 项 | 1024² / 20k 实体 | 1024² / 100k | 2048² / 100k |
|---|---|---|---|
| 地形 18A 未压缩 | 16.00 MiB | 16.00 MiB | 64.00 MiB |
| 18A plane RLE | 10.58 MiB（1.51×），编码 21.7 ms / 解码 18.4 ms | 同左 | 42.45 MiB（1.51×），编码 91.1 ms / 解码 76.5 ms |
| 存档文件（含全部段） | **13.13 MiB**（超 8 MiB 默认档上限） | 18.20 MiB | **53.36 MiB**（超 32 MiB 大档上限） |
| 编码+哈希（内存） | 62.3 ms | 73.8 ms | 325.4 ms `[波动]` |
| 磁盘写（write+sync） | 12.7 ms | 18.3 ms | 64.4 ms `[波动]` |
| 仅校验（段哈希+file_hash） | 32.2 ms | 43.9 ms | 160.3 ms `[波动]` |
| 读档（校验+解码，内存） | 51.9 ms | 65.2 ms | 225.8 ms `[波动]` |
| 磁盘读+读档 | 57.9 ms | 71.4 ms | 280.4 ms `[波动]` |
| 往返 `world_hash` 一致 / 重编码逐字节一致 | ✓ 3/3 | ✓ 3/3 | ✓ 3/3 |

| 其他 | 中位数 |
|---|---|
| 自写标量 BLAKE3 吞吐（16 MiB） | 18.79 ms = **851.7 MiB/s** |
| `world_hash` 全图 | 1024²/20k **23.2 ms**（其中地形 blake3 19.0 ms）；2048²/100k **93.7 ms** |
| `PartsHash`（8 部件） | 23.6 ms（1024²/20k） |
| 32×32 块 RLE（蓝图 §6.3 口径）对比 | 10.75 MiB，1.49×（比 64×64 略差 1.7%） |
| 行内 delta + RLE | 11.19 MiB，1.43×（**负收益**） |
| 随机地形最坏情况 RLE | 50.14 MiB，**0.335×**（膨胀 3×，必须 raw 回退） |
| 回放 10,000 tick / 927 命令 / hash 每 400 tick | 校验总 4762.5 ms = **0.476 ms/tick**（step 0.399 + hash 0.062）；记录 5682.9 ms；hash 单次 27.4 ms；NWRP 13.16 MiB |
| 回放 1,000 tick / hash 每 100 tick | 0.746 ms/tick（step 0.393 + hash 0.353），11 次校验 |
| 篡改首条命令 | 首个不匹配 `tick=400`（`part=roster`；命令在 tick 0） |
| 迁移 v0→v1（简化） | 0.367 ms，12 条 Assumption，`world_hash` 一致 |
| 单测 | 18/18 通过 |

## 关键结论（详见 `prototype-results-save.md`）

1. **GAP-P13：仅 RLE 不足以让 1024² 进 8 MiB**。合成“真实噪声地形”上 16 平面 RLE 只有 1.51×（16 → 10.58 MiB），整档 13.13 MiB > 8 MiB（2048² 53.36 MiB > 32 MiB）。蓝图 12 §6.3/13 §1.3 的“RLE+zstd”里 **zstd（或 lz4/熵编码）阶段是必选**；RLE 对随机数据会膨胀 3×，实现必须“RLE 更大则存 raw”回退。
2. **`world_hash` 全图成本高于 12 §8 的 1–3 ms 估计（在标量 BLAKE3 下）**：1024² 23.2 ms（地形 16 MiB 占 19 ms），2048² 93.7 ms；换成 `blake3` crate SIMD（约 3–4 GiB/s）单线程约 5–7 ms / 20–25 ms `[推断]`。每 50 tick 全图哈希在 1024² 可接受（~1–3% 单核），2048² 建议降频或做**按块 Merkle 增量缓存**（只重算脏块）。`PartsHash` 会使哈希成本翻倍，只在失配时计算。
3. **热层哈希不必先 RLE**：原型哈希原始规范平面字节，覆盖语义与“归一化 RLE”相同且更快；建议 12 §8 明确“规范平面字节（raw 或 RLE）二者等价”。
4. **段 1 `header_toc` 的哈希循环**：若段 1 的 `section_hash` 覆盖含自身哈希的 TOC 则无解；原型把 TOC 放在文件头（只被 `file_hash` 覆盖），段 1 段体=版本/flags/generator_fp/meta。建议 12 §6.1 明确该点。
5. **clock 字段入哈希**：12 §8 表列了 `tick`/`world_id`/高水位，未列 `epoch/seq/world_seed`；原型把它们（段 5）纳入 `world_hash`，否则回放去重状态与种子不在哈希内。建议 §8 补列。
6. **块边长不一致**：任务书给 64×64 块（256 块），R0 `C-01/K-01` 冻结 32×32（1024 块、16 KiB/块）；原型按任务书 64×64 实现并实测 32×32 变体（RLE 比 64×64 差 1.7%，块数 4×）；生产应遵循 R0 K-01，并把 12 §6.3 的块头/暖层位图按 1024 块估算。
7. **回放成本**：原型 20k 实体/1024² 的 step 0.40 ms/tick（实体移动随机读热层 water 平面为主）；hash 每 400 tick 增加约 15% 回放时间，每 100 tick 增加约 90%（标量哈希）。命令日志仅 ~40 B/命令；NWRP 体积几乎等于初始快照。
8. **2048² 存档一次性开销 325 ms（编码+哈希）+ 64 ms 磁盘写 > 100 ms 单次槽位**：自动存档/读档需后台异步或放宽大档一次性预算。

## 已知局限 `[原型未迁移]`

- BLAKE3 为自写标量参考实现（851 MiB/s），生产用 `blake3` crate（SIMD/多线程）——绝对耗时按吞吐比例换算，`[推断]`。
- 无 zstd/lz4 容器级压缩（零外部依赖约束）；RLE+zstd 后的体积/耗时 `[待验证]`（需在 I4 或带 zstd 的原型中实测）。
- 模拟是极简原型（实体移动+饥饿+周期市场/聚落/事实），不代表真实 AI/环境成本；回放 step 时间不能当生产 tick 预算。
- 段 19/20 仅空表；`patches`/`mod_data`/`mods` 内容未实现；`KinEdge`/beliefs 等为合成数据。
- 迁移只覆盖简化 v0 容器（同 TOC、旧段号），非真实 v0-draft12 固定段序格式。
- NWRP 未实现 Keyframe / ExternalInput 记录、`--llm-replay` 严格策略；未做多线程/多实例对拍（D1/D11）。
- 读档九步中的第 7 步（派生重建）在原型中为空（无 shadow/dist/空间桶）；第 8 步核账为简化版（表长 ≤ 高水位）。
- 测试期间机器存在后台负载（同 sim-core 报告），多项指标 `[波动]`（run2 回放明显更快）；正式基线须空闲机复测。
