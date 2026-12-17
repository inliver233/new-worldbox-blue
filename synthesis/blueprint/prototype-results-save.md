# save-bench 存档/哈希/回放原型实测结果（2026-12-17）

> 追加式记录，对应 `prototype/save-bench/`（纯 std、零外部依赖）。原始 stdout 见 `prototype/save-bench/results/run{1,2,3}.txt`，3 次中位数见 `results/summary.txt`，单测见 `results/tests.txt`。数字标记：`[原型实测·开发机]`（本原型实测）、`[推断]`（按吞吐换算）、`[待验证]`、`[原型未迁移]`（原型简化/未覆盖到生产实现）。主文件 `prototype-results.md` 末尾已追加索引小节。

## 口径与构建

- **原型路径**：`prototype/save-bench/`（独立 Cargo 项目；`README.md` 说明格式、模块、局限）
- **依赖**：**无**（std-only，零外部依赖，`#![forbid(unsafe_code)]`）。BLAKE3 为自写标量参考实现（`src/blake3.rs`，通过官方测试向量 len=0/1/2/3/4/1024/1025/2048/3072/4096）；RNG 自写 SplitMix64 / xoshiro256**；无 serde/bincode/rayon/zstd。
- **构建**：`rustc 1.100.1 (20ddd0171 2026-11-25)`，`x86_64-pc-windows-msvc`，`[profile.release] opt-level=3, lto="thin", codegen-units=1`，`CARGO_TARGET_DIR='E:\rust\target-save'`（不写 C 盘）。
- **命令**：`cargo test --release`（18 项单测全过，约 0.16 s）→ 直接运行 `save-bench.exe`（约 25–35 s，stdout）共 3 次 → `python tools/summarize.py`（3 次中位）。
- **硬件**（程序启动时 PowerShell/WMI 读取，三次一致）：CPU = `12th Gen Intel(R) Core(TM) i7-12700H`（14 核 / 20 逻辑线程，24 MiB L3）；RAM 15.8 GiB；OS = `Microsoft Windows 11 Home China 10.0.26100`。下文简写 `i7-12700H/20T · Win11`。
- **口径**：每项先对多轮取中位数（内存/磁盘基准 3–5 reps），再对 3 次完整运行取中位数；计时 `std::time::Instant`。测试期间机器存在后台负载（同 sim-core/script-bench），波动 >20% 的项标 `[波动]`（run2 回放明显更快，回放指标 3 次范围约 ±25%）。磁盘写 = `File::create + write_all + sync_all`（写到 `results/_bench_*.wbsv` 后删除）；磁盘读 = `fs::read + load`。
- **合成世界**：1024² = 256 个 64×64 块（按任务书；R0 `C-01/K-01` 为 32×32=1024 块，见“与 R0/12 章差异”）；`TerrainBase` 16 B/格按 R0 §1.2 的 12 字段偏移拆 16 个字节平面；噪声生成的“真实感”地形（大陆高程+丘陵、海洋/湖泊水深、湿度/温度/植被/树/资源/旗标/流向/演替/归属区域）；暖层 `EcoDynamic` 稀疏 103/256 块（2 B/格）、`ElemChunk` 61/1024 块（4 B/格）；实体定长 64 B（20k/100k 条）；物品 2,000、工单 400、ops 窗口 500、亲属边 2,500、信念 1,000、outbox 100、事实 2,000、运输 64、政权 8、聚落 64、市场 1,024、天气格 32、定时操作 64、信仰 8、编辑账本 128、叙事日志 64、外部输入 2；PRNG 流状态 xoshiro256**。2048² 为 1024 块（64 MiB 热层）/100k 实体。
- **容器**：WBSV（magic+`format_major=1`/`minor=0`+flags+`generator_fp`+`meta_len`+`section_count`+TOC 55 B/条+meta+段 0–22 段体+footer `file_hash`(32 B)+`file_len`(8 B)）；23 段全部写出；18A 为 64×64 块 × 16 字节平面 RLE（3 B/run）。

## 结果表（3 次运行中位数）

### 1. 哈希（自写标量 BLAKE3）

| 基准项 | 规模 | 实测（中位数） | 备注 | 硬件 |
|---|---|---|---|---|
| BLAKE3 吞吐（16 MiB） | 16 MiB | **18.79 ms = 851.7 MiB/s**（三次 851.7/860.3/840.9） | 标量参考实现；生产 `blake3` crate（SIMD/rayon）应快 3–5× 以上 `[推断]` | i7-12700H/20T · Win11 |
| `world_hash` 全图 | 1024²/20k 实体（16 MiB 热层） | **23.22 ms**（22.89–23.67） | 其中地形 16 MiB blake3 占 **18.96 ms**，其余（实体 1.28 MiB + 暖层 + 小表编码与哈希）≈ 4.3 ms | 同上 |
| `world_hash` 全图 | 2048²/100k 实体（64 MiB 热层） | **93.70 ms**（92.45–103.52） | 约 4× 于 1024² | 同上 |
| `PartsHash`（8 部件，各 16 B 截断） | 1024²/20k | 23.56 ms（22.57–23.61） | 与 world_hash 同量级（重复遍历全部数据）；回放只在失配时计算 | 同上 |

### 2. 地形压缩（GAP-P13）

| 实验 | 规模 | 结果 | 耗时 | 备注 |
|---|---|---|---|---|
| 未压缩热层 | 1024² / 2048² | 16.00 MiB / 64.00 MiB | — | 16 B/格 |
| **18A 平面 RLE（64×64 块）** | 1024² | **10.58 MiB（11,090,393 B），压缩比 1.513×** | 编码 21.75 ms / 解码 18.41 ms | 合成噪声地形（见上）；每平面 run 头 2 B + 3 B/run |
| 18A 平面 RLE（64×64 块） | 2048² | **42.45 MiB（44,514,632 B），1.508×** | 编码 91.13 ms / 解码 76.52 ms `[波动]` | — |
| 18A 平面 RLE（32×32 块，蓝图 12 §6.3 口径） | 1024² | 10.75 MiB（11,275,901 B），1.488× | 编码 ~27 ms | 比 64×64 略差 1.7%（块数 4×，每块平面头开销 ×4） |
| 行内 byte-delta + RLE | 1024² | 11.19 MiB（11,736,365 B），1.430× | — | **负收益**（delta 破坏相邻相等 run） |
| 随机地形（最坏情况） | 1024² | **47.82 MiB（50,143,265 B），0.335×** | — | 每字节 1 run → RLE 膨胀 3×；实现必须“RLE 更大则存 raw”回退 |

### 3. 存档 / 读档（WBSV 全 23 段，含 RLE 18A）

| 场景 | 文件大小 | 编码+哈希（内存） | 磁盘写（write+sync） | 仅校验（段哈希+file_hash） | 读档（校验+解码，内存） | 磁盘读+读档 | 往返 `world_hash` / 重编码字节一致 |
|---|---|---|---|---|---|---|---|
| **1024² / 20k**（默认档量级） | **13,767,074 B = 13.13 MiB**（超 8 MiB 上限） | **62.26 ms**（58.22–66.73） | 12.66 ms | 32.24 ms `[波动]` | **51.90 ms**（50.49–80.61）`[波动]` | 57.94 ms `[波动]` | ✓ 3/3 / ✓ 3/3 |
| 1024² / 100k | 19,087,072 B = 18.20 MiB | 73.76 ms（72.16–79.19） | 18.28 ms | 43.86 ms | 65.19 ms | 71.41 ms | ✓ 3/3 / ✓ 3/3 |
| 2048² / 100k（大档量级） | **55,947,815 B = 53.36 MiB**（超 32 MiB 上限） | 325.36 ms（235.86–374.58）`[波动]` | 64.40 ms `[波动]` | 160.32 ms `[波动]` | 225.81 ms（214.14–340.99）`[波动]` | 280.40 ms `[波动]` | ✓ 3/3 / ✓ 3/3 |

1024²/20k 编码耗时拆分（单次）：`encode_sections` 中 RLE 18A **21.29 ms**、20k 实体编码 0.47 ms；逐段 `section_hash` 合计 **15.76 ms**；`file_hash`（覆盖头+TOC+meta+全部段体 ≈13.1 MiB）**16.86 ms**。即：编码总 62 ms ≈ RLE 21 + 两次 blake3 33 + 其余编码 ~8 ms。`section_hash` 与 `file_hash` 按规范各扫一遍文件大小，换成 SIMD blake3 后两项合计约 8–10 ms `[推断]`。

### 4. 回放（NWRP v1；1024²/20k 实体；5 种命令；10,000 tick；StateHash 每 400 tick）

| 指标 | 实测（中位数） | 备注 |
|---|---|---|
| 命令数 / StateHash 数 | 927 条命令 / 26 次校验（25 周期 + End） | 每 16 tick 1–2 条；`RaiseElev/WaterFlood/PaintBiome/Spawn/Kill` |
| NWRP 文件大小 | 13,799,448 B（13.16 MiB） | 几乎全为初始快照（13.13 MiB）；命令记录约 40 B/条 |
| 录制总耗时 | 5682.9 ms `[波动]`（step 4059.0 + hash 1499.4） | 录制时每个检查点算 `world_hash` + `world_parts`（2×） |
| **回放校验总耗时** | **4762.5 ms `[波动]`**（step 3994.4 + hash 712.4） | **0.476 ms/tick**；纯 step **0.399 ms/tick**；单次 hash 校验 27.4 ms（只在失配时算 parts） |
| 回放（1,000 tick，hash 每 100 tick） | 0.746 ms/tick（step 0.393 + hash 0.353），11 次校验 | 哈希频率 ×4 → 校验时间约 +87%（标量哈希） |
| 篡改首条命令（tick 0） | **首个不匹配 tick=400**（`part=roster`） | 首个 StateHash 检查点；`End` 之前即报错 |
| 确定性 | 3 次运行最终 `world_hash` 完全相同（`b1420b4d5a3e7c14…`）；`verify_ok=1` 3/3 | 同种子同命令脚本重录 → 最终哈希相同 |

回放 step 成本由原型模拟决定（20k 实体每 tick 做 1 次热层 water 平面随机读 + splitmix64 派生，约 20 ns/实体），**不代表生产 AI/环境成本**。

### 5. 迁移与正确性

| 项 | 结果 |
|---|---|
| 简化 v0→v1 迁移（`World::minimal(64,64)`，major=0/旧 19 段/含 salt） | 读档 **0.367 ms**，`from=(0,1)`，**12 条** `Assumption::MissingField`（salt、5 个新域高水位、legacy reservations 合并、chunks_state 默认 Active、ops 窗口、16B–16E、新 17 mods、18B–18D、patches、mod_data/narrative_log/external_inputs），迁移后 `world_hash` 与 v1 一致 ✓ |
| 单测（`cargo test --release`） | **18/18 通过**：BLAKE3 官方向量 + 增量、RNG 向量、往返（`world_hash` 逐字节一致 + 重编码字节一致）、损坏检测（段体 1 bit→`ChecksumMismatch`；magic→`Invalid(BadMagic)`；TOC→`BadToc`/`ChecksumMismatch`；footer/截断→`ChecksumMismatch`/`Truncated`）、版本拒绝（major+1→`UnsupportedVersion(2,0)`）、rule/content/world_id 不符策略（严格拒绝 / `allow_mismatch` 放行）、哈希确定性/排除项（叙事/外部输入/Mod 不进 `world_hash` 但进 `file_hash`）、空/最小世界（1×1、64×64、65×33、全零地形）、RLE 往返与坏 RLE（`Σrun≠4096`→`BadRle`）、DecodeLimit（伪造 count）、回放往返/篡改命令/篡改快照/截断/头部哈希/指纹拒绝/Speed+Pause 忽略、迁移 |
| 运行期冒烟（写入结果文件） | `roundtrip=true`；`corrupt_1bit=ChecksumMismatch`；`higher_version=UnsupportedVersion`；`bad_magic=Invalid` |

## 对蓝图 12 章 / R0 存档段的结论与差异

1. **GAP-P13 部分回答：RLE 单独不足，zstd 阶段是必选**。合成真实感地形上 18A 字节平面 RLE 只有 **1.51×**（16→10.58 MiB；2048² 64→42.45 MiB），整档 1024²/20k = **13.13 MiB > 8 MiB 默认档上限**，2048²/100k = **53.36 MiB > 32 MiB 大档上限**。蓝图 12 §6.3 / 13 §1.3 写的是“RLE+zstd 后须进上限”，本实测说明：**zstd（或 lz4/熵编码）不是可选项而是达到上限的必要条件**（在 RLE 之后再过 zstd 预计可再压 2× 左右 `[待验证]`；本原型零外部依赖无法测 zstd）。同时随机地形 RLE 膨胀 3×（0.335×），18A 每块/平面必须带“RLE 更大则存 raw”回退（或按段 flags 标记 codec）。行内 delta 过滤为负收益（1.43×），不建议在 RLE 前加。块边长 32×32 与 64×64 对 RLE 比影响很小（1.49× vs 1.51×）。
2. **`world_hash` 全图成本远高于 12 §8 的 1–3 ms 估计（标量 BLAKE3 下）**：1024²/20k = **23.2 ms**（地形 16 MiB 占 19.0 ms；其余 4.3 ms），2048²/100k = **93.7 ms**。按生产 `blake3` crate 单线程 SIMD 约 3–4 GiB/s 换算：1024² 约 5–7 ms、2048² 约 20–25 ms `[推断]`；多线程（按块并行）可再降。**建议**：① `HASH` 每 50 tick 全图哈希在 1024² 可接受（5–7 ms × 5 次/s ≈ 单核 2.5–3.5%），2048² 应降频（如 400 tick）或启用**按块 Merkle 增量缓存**（缓存每块 32 B 哈希，仅重算脏块，小编辑时从 ~5–25 ms 降到 <0.1 ms `[推断]`）；② `PartsHash` 与 `world_hash` 同量级，只在失配/取证时计算（原型如此），不要每 50 tick 都算；③ 12 §8 把热层哈希写成“归一化 RLE 字节”——原型哈希**原始规范平面字节**（覆盖语义相同、更快、无需每次 RLE），建议 §8 改为“规范平面字节（raw 或 RLE 二者等价）”。
3. **段 1 `header_toc` 哈希循环缺口**：蓝图 12 §6.1 / SAVE-01 把 TOC 列进段 1 内容，而 TOC 每条含 `section_hash`；若段 1 的 `section_hash` 覆盖 TOC 则自指无解。原型做法：TOC 在文件头（只被 footer `file_hash` 覆盖），段 1 段体只放 `format_major/minor/flags/generator_fp/meta_len/meta`，并校验与文件头一致。建议 12 §6.1 明确“TOC 由 `file_hash` 覆盖，不进段 1 的 `section_hash`”。
4. **clock 字段入哈希**：12 §8 表列了 `tick`、`world_id`、13 域高水位，未列段 5 的 `epoch/seq/world_seed`。原型把 `tick/epoch/seq/world_seed`（段 5）全部纳入 `world_hash`；否则命令去重状态（`seq`）与种子不在哈希内，回放等式不完整。建议 §8 补列 `epoch/seq/world_seed`。
5. **块边长不一致（任务书 vs R0）**：任务书要求 1024² = 256 个 64×64 块，R0 v0.2 `C-01/K-01` 冻结 `CHUNK=32`（1024 块、16 KiB/块；12 §6.3 同）；原型按任务书实现 64×64 并实测了 32×32 变体（RLE 比 64×64 差 1.7%，块数 4×；`chunks_state` 段 1024 块 × 24 B ≈ 24 KiB 对齐 12 §6.2 估算）。生产实现必须回到 R0 K-01 的 32×32；本原型结论（RLE 比、哈希成本、回放成本）与块边长无关。
6. **`world_hash` 排除项验证**：改叙事日志文本、外部输入 body、Mod 清单 → `world_hash` 不变而 `file_hash` 变（单测 `hash_determinism_and_exclusions`）✓；改热层 1 格/实体/PRNG 流/tick → `world_hash` 变 ✓。段 21/22/17/19/20 全部进 `file_hash` 符合 R0 表约束④。
7. **回放成本与哈希频率**：原型 10,000 tick/20k 实体回放校验 0.476 ms/tick（step 0.399 + hash 0.062）；hash 每 100 tick 时 0.746 ms/tick（step 0.393 + hash 0.353）。即 StateHash 频率从 400→100 tick 使回放耗时约 +87%（标量哈希）；换成 SIMD blake3 后 hash 部分约降 4×，每 100 tick 也只增加约 20–25% `[推断]`。建议默认 K=400（1 世界年）用于 10,000 tick 级回放/CI，开发 `--hash-every 1` 只在短程调试使用。NWRP 体积 ≈ 初始快照（命令日志 927 条约 37 KiB，占 0.3%）。
8. **2048² 一次性存档开销**：编码+哈希 325 ms（`[波动]` 236–375 ms）+ 磁盘写 64 ms ≈ 390 ms，超过 1× 速度下 100 ms 的单次槽位（13 §1.3 冷启动/存档预算）；1024² 62+13 = 75 ms 可放进 100 ms。建议：自动存档/读档在 2048² 走后台线程/分帧，或明确大档一次性预算；`section_hash` + `file_hash` 双遍哈希可用 SIMD/多线程并行段哈希压缩。
9. **迁移**：简化 v0 容器（major=0、同 TOC、旧段号 0..19、旧 17 随机状态含 salt、旧 16 仅 16A、旧 18 仅 18A、旧 19 校验占位、无 20–22）→ v1 的迁移链 + 12 条 `Assumption` 工作正常，迁移后 `world_hash` 与原 v1 一致；真实 v0-draft12（固定段序无 TOC）未实现 `[原型未迁移]`。
10. **对比 sim-core EV-P14**：sim-core 10 万实体 5.34 MiB 纯列编码 1.22 ms / 纯解码 1.38 ms、FNV-1a 5.52 ms；本原型 100k 实体 6.4 MiB（64 B/行）编码在 `encode_entities` 中约 2.3 ms 量级（20k 实测 0.47 ms），但整档编码 73.8 ms 的绝大部分是 **RLE 21 ms + 两次 BLAKE3 33 ms**，实体编码 <4%。结论：实体列编码不是瓶颈；**地形压缩与哈希算法/遍数是瓶颈**，与 12 §6.1 禁用 FNV-1a 的裁决一致（本原型 BLAKE3 标量 851 MiB/s，是 FNV-1a 967 MiB/s 的 88%，但生产 SIMD blake3 快 3–5×）。

## `[待验证]`

- RLE 之后接 zstd/lz4 的真实体积与耗时（需带 `zstd 0.14.5` / `lz4_flex 0.14.2` 的原型或 I4 `wb_save`）；预计 1024² 热层可进 8 MiB 上限（当前 RLE-only 10.58 MiB）`[待验证]`。
- 生产 `blake3` crate（SIMD + 可选 rayon 按块并行）在本机的实测吞吐与 1024²/2048² `world_hash` 耗时；按块 Merkle 增量哈希（脏块重算）在编辑/命令负载下的实际成本。
- 真实世界生成器（03 章 17 步管线）产出的地形平面 RLE 比与 zstd 后体积（本原型为合成噪声地形，RLE 比 1.51× 可能偏保守或偏乐观）。
- 生产 20k/200k 实体 + 真实 AI/环境/寻路后的回放 step 成本与 `HASH` 周期预算（本原型 step 0.40 ms/tick 仅含极简移动）。
- NWRP Keyframe（拖动/快进）、ExternalInput 严格回放（`--llm-replay`）、多线程/双实例回放（D1/D11）、真实 v0-draft12 固定段序迁移。
- 空闲机器上按 13 §12 复测（本机共享且有后台负载，回放指标 `[波动]` 明显）。
