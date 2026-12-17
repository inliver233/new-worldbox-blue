# EV-P 登记与回填映射日志（evidence-ledger v1.3 / PERF_BUDGET v1.2）

> 任务：`evidence-ledger-v13`｜日期：2026-12-18｜产物：`synthesis/blueprint/evidence-ledger.md` **v1.3**（新增 §7.2.6 **EV-P36…EV-P87**，13 个原型 52 行）、`evidence-ledger-SUMMARY.md` v1.3、`synthesis/blueprint/PERF_BUDGET.md` **v1.2**（§2.5 索引补 EV-P36…P87 + 追加 §8 对照节，不改预算数字）、`PERF_BUDGET-SUMMARY.md` v1.2、本文件。
> 依据：`evidence-ledger.md` §1.3/§5.4/§7 规则（7 列、`【原型实测·开发机】`、`[原型未迁移]`、不得作验收阈值）、`synthesis/qa/r2-early-review-0026.md`（V-31 / X-44 / N-26：26 章引用未登记原型数字）、`prototype-results.md`（L401–L713 十节）+ 10 份独立分卷 + 各原型 `results/` 原始日志。
> **本任务未改任何章节正文**（26 章由 `fix-r2-0026` 修）；本文件只提供回填映射与差异清单。章节行号以 2026-12-18 快照为准——多个章节正在并发编辑，**行号可能漂移，回填时以“章节号 + §节 + 关键词/数字”定位为准**。

## 0. 结论（一页）

- **EV-P36…EV-P87 已分配（52 行，13 原型）**，按任务优先顺序：path-bench（P36–P40）→ weather-elem-bench（P41–P45）→ save-bench（P46–P49）→ ai-bench（P50–P55）→ economy-bench（P56–P60）→ worldgen-bench（P61–P64）→ lod-catchup-bench（P65–P67）→ net-loopback-bench（P68–P70）→ artqa-pipeline（P71–P73）→ render-demo 扩展 render-ext（P74–P78）→ mini-sim-demo（P79–P81）→ ecosystem-bench（P82–P84）→ multiscale-pyramid（P85–P87）。**预留 EV-P88+**＝`wb_headless bench`/空闲机复测（GAP-P18/GAP-P01，仍 `[待实测]`）。
- 所有新行均 `【原型实测·开发机】` + `[原型未迁移]`：13 原型都有测试全过与 3 次运行/中位日志，但**均无 `git_sha` 与逐项 fixture/test 映射（`fixture_sha256` 缺）** → 按 DR-06 正文可引数字，但须带 EV-P 号、主机/口径、`[原型未迁移]`，不得写入验收阈值。
- **26 章主文件现状**：V-31 修订后 26 正文已**不再含**未登记原型的数字（本机 grep 4.96/28.1/6.08/13.13/23.2/93.7/1.35/45.1/18.39/526.6/194.1/328.0/471 等无命中）；它现在的问题从“越权引数”变为“**仍称 12 批未登记、仍写 `[EV-P 待分配]`、仍写‘登记前不得引用其数字’**”，需 `fix-r2-0026` 按 §2 把占位升级为 EV-P 号并恢复“量级参照”数字（可选）。
- **26 章与原型数字的差异**：主文件已无未登记原型数字可比对；**未发现 26 已登记 EV-P01…P35 数字与原型不符**（N-26 抽查一致）。发现的差异是**状态/清单类**（见 §4）：ecosystem 已有 PR 节（L700–L705）而非“尚无 PR 节”；multiscale-pyramid 为第 13 个原型未列入 26 的 12 批；`evidence-ledger` v1.2 / `PERF_BUDGET` v1.1 版本引用过时；13 章对 `prototype-results.md` 的 L481–578 行号漂移（现为 L483–580）。

## 1. 新登记一览（EV-P36…EV-P87 ↔ 原型 ↔ 来源 ↔ 测试）

| EV-P 范围 | 行数 | 原型 | 主线来源（真源=台账 §7.2.6） | 独立分卷 / 原始日志 | 测试数 | 主机/口径要点（引用必带） |
|---|---:|---|---|---|---|---|
| **P36–P40** | 5 | path-bench | `prototype-results.md:483-580`；`prototype/path-bench/results/run{1,2,3}.txt` | 无独立分卷（PR 节 + README + results） | 15 | i7-12700H/20T·Win11·rustc 1.100.1 release；std-only 单线程；3 次中位；后台负载；RectGrid 1024²/2048²、20% 障碍、地形代价 10–22 |
| **P41–P45** | 5 | weather-elem-bench | `prototype-results-weather-elem.md:13-87`；`prototype-results.md:583-588` | `prototype/weather-elem-bench/results/run{1,2,3}.txt` | 46（41+5） | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载；ElemChunk 32×32、24 ElemKind、15 反应、CELL=4 10 B；天气 13 种/≤24 体；灾害 5 类/4096 格·tick |
| **P46–P49** | 4 | save-bench | `prototype-results-save.md:3-90`；`prototype-results.md:470-481` | `prototype/save-bench/results/{run{1,2,3},summary,tests}.txt` | 18 | i7-12700H/20T·Win11；std-only 单线程；自写标量 BLAKE3；3 次中位；后台负载；合成 1024²/2048²、20k/100k 实体 64 B；WBSV 23 段+NWRP |
| **P50–P55** | 6 | ai-bench | `prototype-results-ai.md:20-124`；`prototype-results.md:590-595` | `prototype/ai-bench/results/{run{1,2,3},summary}.txt` | 10 | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载 10–40%；零浮点/零 HashMap/零 unsafe；N=500/2000；128/1024/4096 规则；512 槽；4096 桶；20k 群体 |
| **P56–P60** | 5 | economy-bench | `prototype-results-economy.md:17-114`；`prototype-results.md:598-603` | `prototype/economy-bench/results/{run{1,2,3},summary}.txt` | 25（14+11） | i7-12700H/20T·Win11；std-only 单线程；全整数/Q12；100k tick（warmup 20k）；3 次中位；后台负载；16 商品/14 配方 |
| **P61–P64** | 4 | worldgen-bench | `prototype-results-worldgen.md:11-85`；`prototype-results.md:613-618` | `prototype/worldgen-bench/results/run{1,2,3}.txt` | 26 | i7-12700H/20T·Win11；std-only 单/8T；3 次×3 重复跨 run 中位；后台负载；16 B 热层；128-bit 哈希替代 blake3；17 步 |
| **P65–P67** | 3 | lod-catchup-bench | `prototype-results-lod.md:39-105`；`prototype-results.md:605-610` | `prototype/lod-catchup-bench/results/{run{1,2,3},tests}.txt` | 28 | i7-12700H/20T·Win11；std-only 整数/Q12；单线程；32 并发负载；3 次中位；固定 seed 0x5EED1234ABCD0001；Group 64 B |
| **P68–P70** | 3 | net-loopback-bench | `prototype-results-net.md:26-134`；`prototype-results.md:692-697` | `prototype/net-loopback-bench/results/{run{1,2,3},summary,tests}.txt` | 42（12+14+16） | i7-12700H/20T·Win11；std-only；进程内离散事件 loopback（逐帧 ack）；3 次中位；1024 格+64 单位；自写 128-bit 哈希 |
| **P71–P73** | 3 | artqa-pipeline | `prototype-results.md:627-689` | `prototype/artqa-pipeline/results/{run1..3,median}.txt / .json` | 53 | i7-12700H/20T·Win11；Node v24.11.1 单进程零 npm；3 次中位（run1 偏慢 2×）；后台负载；合成占位帧 232/300/4,060 |
| **P74–P78** | 5 | render-demo 扩展（render-ext） | `prototype-results-render-ext.md:7-119`；`prototype-results.md:620-625` | `prototype/render-demo/results/{render-ext_run{1,2,3}.json,render-ext-zoom_run{1,2,3}.json,render-ext-summary.md,ext_selftest.txt}` | 7 单测+9/9 自测 | RTX 3060 Laptop·Vulkan/wgpu 31.0.1·离屏无呈现；i7-12700H·Win11；3 次中位；32 并发负载；DX12/WARP 对照；集显 `[未能验证]` |
| **P79–P81** | 3 | mini-sim-demo | `prototype-results.md:401-468` | `prototype/mini-sim-demo/results/*.json` | 23 | i7-12700H/20T·Win11；std-only 单线程；3 次试验中位；后台负载；16 B 热层；简化 5 步生成；8 阶段任务书命名；计数预算 |
| **P82–P84** | 3 | ecosystem-bench | `prototype-results-ecosystem.md:19-150`；`prototype-results.md:700-705` | `prototype/ecosystem-bench/results/{run{1,2,3},summary}.txt` | 38（14+24） | i7-12700H/20T·Win11；std-only 单线程；3 次中位；后台负载 10–40%；零浮点（报告层除外）；区域 16×16 统计群体 |
| **P85–P87** | 3 | multiscale-pyramid | `prototype-results-multiscale.md:20-112`；`prototype-results.md:708-713` | `prototype/multiscale-pyramid/results/{run{1,2,3},median,tests}.txt` | 33 | i7-12700H/20T·Win11；std-only 单线程；32 并发负载；3 次中位；16 B Cell / 40 B Summary；4096² 仅 `[推算]` |

## 2. 26 章（26-Demo与逻辑验证用例集.md + fusion-notes）回填映射（给 `fix-r2-0026`）

> 26 章正文当前状态：V-31 修订后**所有未登记原型数字已删除**，只剩 `[EV-P 待分配: <原型名>]` 占位与“12 批未登记”清单。下表给“占位/行 → 新 EV-P 号 → 可恢复的量级数字（每项须带 `[原型实测·开发机]` `[原型未迁移]`，不写入阈值列）”。行号为快照，回填时按关键词定位。

### 2.1 主文件（26-Demo与逻辑验证用例集.md）

| 行（快照） | 位置/关键词 | 现状 | 回填为（EV-P 与数字） |
|---:|---|---|---|
| 97 | §1.6 表最后一行“未登记原型（`[EV-P 待分配: <原型名>]`，预留 EV-P36+）…共 12 批” | 列名/路径、不引数；含“ecosystem 尚无 PR 节” | 改为“**已登记原型（EV-P36…EV-P87，13 原型 52 行；`【原型实测·开发机】` `[原型未迁移]`）**：`path-bench`（EV-P36–P40）、`weather-elem-bench`（P41–P45）、`save-bench`（P46–P49）、`ai-bench`（P50–P55）、`economy-bench`（P56–P60）、`worldgen-bench`（P61–P64）、`lod-catchup-bench`（P65–P67）、`net-loopback-bench`（P68–P70）、`artqa-pipeline`（P71–P73）、`render-demo` 扩展 render-ext（P74–P78）、`mini-sim-demo`（P79–P81）、`ecosystem-bench`（P82–P84）、`multiscale-pyramid`（P85–P87）”；删“尚无 PR 节”（PR 现含 `ecosystem-bench` 节 L700–L705），补 `prototype-results-ecosystem.md`、`prototype-results-multiscale.md`；阈值列仍“否；`[原型未迁移]`” |
| 294 | §4.2 行“A* 短距 median 8.6 µs / 长距 381 µs；流场 256² 建场 1.96 ms ｜ EV-P10/P11/P12”备注列“未登记原型 path-bench 仅列名” | 仅列名 | 备注改：“**path-bench（EV-P36–P40，`【原型实测·开发机】` `[原型未迁移]`）**：CSR 构建 1024² 2k/20k/100k = 0.208/0.297/0.714 ms、查询 0.146/0.461/1.38 µs；A* 地形代价 10–22 短距 P50 28.1 µs/P95 68.9（超 384 12.4%）、长距 ~200 格 2048 仍 999/1000 Unknown；Dijkstra 流场 256² 6.08 ms；PathQueue 固定工作量 4096 扩展/tick P50 1.522 ms（超 0.70/1.0 ms）；仍不入阈值列” |
| 296 | §4.2 行“存档 10 万实体 5.34 MiB… ｜ EV-P14”备注列“未登记原型 save-bench 仅列名” | 仅列名 | 备注改：“**save-bench（EV-P46–P49，`【原型实测·开发机】` `[原型未迁移]`）**：`world_hash` 1024²/20k 23.22 ms、2048²/100k 93.70 ms（标量 BLAKE3）；地形 RLE 1.513×（16→10.58 MiB）；1024²/20k 整档 13.13 MiB（超 8 MiB）、2048²/100k 53.36 MiB（超 32 MiB）；回放 0.476 ms/tick；仍不入阈值列” |
| 302 | §4.2 表末“未登记原型（`[EV-P 待分配: <原型名>]`，预留 EV-P36+）：…（共 12 批）” | 列名/路径、不引数 | 改为“**已登记（EV-P36…P87，13 原型）** 的量级参照（每项 `【原型实测·开发机】` `[原型未迁移]`，不作阈值）：path-bench（P36–P40）；weather-elem（P41–P45）2b 4.956 ms（≈9–10× 超 `STG-2B`）、天气 P95 0.135 ms、灾害 0.060–0.296 ms；save（P46–P49）；ai（P50–P55）45.1 µs/156.9 µs/35.8–183.5 ns/query；economy（P56–P60）0.19–1.42 µs/tick、18.39 µs；worldgen（P61–P64）526.6 ms（1T）/234.3 ms（8T）；lod（P65–P67）14.9/194.1 µs/tick；net（P68–P70）2.28 µs、328.0 ms；artqa（P71–P73）471.0 ms；render-ext（P74–P78）0.188/0.281/0.426 ms；mini-sim（P79–P81）P95 0.431/0.503、P99 4.656/17.296；ecosystem（P82–P84）28/28、122.9–589.7 µs/tick；multiscale（P85–P87）1.542 ms/2.7 µs”；保留“定性冲突见 O-26-08 / O-26-07 已部分关闭” |
| 385 | §8 `HashCadence`（M-08-2） | 可能仍写状态性表述 | 如需：`world_hash` 全图 1024² 23.2 ms/2048² 93.7 ms → EV-P46；`StateHash` 每 tick 全量 154.6 µs → EV-P55；`H=50` 全图不可行 → EV-P46/P68；均 `[原型未迁移]` |
| 406 | §8 “CI 不跑…未登记 EV-P 的原型（`[EV-P 待分配]`）不得写成已通过（14 §1.4；已登记 EV-P17…P35 的 …）” | 未登记占位 | 改：“CI 不跑原型（DR-08）；原型（EV-P01…P87，含 v1.3 登记的 EV-P36–P87）只可标 `[原型实测·开发机]`+`[原型未迁移]`，不得写成正式内核‘已通过’；`wb_headless bench`（EV-P88+，GAP-P18）未产出前无整机通过” |
| 431 | §11 参考行“`evidence-ledger.md` v1.2（EV-P01…P35，预留 EV-P36+）与 `PERF_BUDGET.md` v1.1” | 旧版本 | 改：“`evidence-ledger.md` **v1.3**（EV-01…30；EV-P01…P87，EV-P88+ 预留；§7.2.6 为 v1.3 新登记）与 `PERF_BUDGET.md` **v1.2**（§8 EV-P36…P87 对照节）” |
| 432 | §11 参考行“`prototype-results.md` 及 `prototype-results-{save,weather-elem,ai,economy,worldgen,render-ext,lod,net}.md`…” | 缺分卷 | 补 `prototype-results-ecosystem.md`、`prototype-results-multiscale.md`；PR 现为十八节（L7–L713） |
| 451 | D-26-08 “未登记原型（`[EV-P 待分配]`，预留 EV-P36+）**只列名与路径、不引数**” | 旧决策 | 改写为：“已登记原型（EV-P01…P87）数字单列 §4.2 并标 `[原型实测·开发机]` `[原型未迁移]`；未登记项仅剩 `wb_headless bench`/空闲机复测（EV-P88+），仍只列名/路径” |
| 469 | M-26-07 “未登记原型（12 批）只列名与路径、不引数” | 自检项 | 改：“13 原型已登记 EV-P36…P87，可引量级数字并带戳；自检 grep `[EV-P 待分配]` 应清零（除 EV-P88+）”；判值随正文更新（如正文恢复数字则仍须 `[原型未迁移]`） |
| 473 | M-26-11 诚实性“未登记原型仅列名/路径、不引数” | 同上 | 同步改口径（原型数字带 `[原型未迁移]` 可引，不当阈值） |
| 495 | §13 自检 4 “未登记原型（12 批）只列名/路径、不引数” | 同上 | 改为“已登记 EV-P36…P87 带戳引用；`wb_headless bench`（EV-P88+）只列名” |
| 502 | §13 修订记录 11（可追加新条） | — | 追加：“R2/v1.3 回填：EV-P36…P87 登记（evidence-ledger v1.3）；§1.6/§4.2/FN §3.3 由 `[EV-P 待分配]` 升级为 EV-P 号 + 量级数字（仍 `[原型未迁移]`、不入阈值）” |
| 514 | O-26-07 “原型 EV-P 登记：12 批未登记原型…待台账 owner 分配 EV-P36+” | `[待验证]` | 改为“**已关闭（2026-12-18，台账 v1.3）**：13 原型已分配 EV-P36…P87（§7.2.6）；原 12 批 + `multiscale-pyramid`；本章 §1.6/§4.2/FN §3.3 已按本文件 §2 回填” |
| 515 | O-26-08 “未登记原型的预算冲突…登记 EV-P 前不引用” | `[待裁决]` | 改为“EV-P 已登记，数字可引（仍 `[原型未迁移]`）：weather-elem 2b 4.956 ms≈9–10× 超 `STG-2B`（EV-P41）、path-bench 固定工作量 4096 扩展/tick 1.52–1.90 ms（EV-P39，O-13-14）、4096 格/tick 灾害 0.2–0.3 ms 超 0.08 子预算（EV-P44）→ 仍待 R0 变更裁决；裁决前 PF-04/PF-05 判据只写 R0 现行行号” |
| 540 | § 自问“哪些原型 EV-P 尚未登记（12 批）且只列名不引数？” | 自问 | 改：“哪些原型已登记 EV-P36…P87（13 原型）？哪些仍待登记（`wb_headless bench`/空闲机复测，EV-P88+）？” |

### 2.2 融合注记（26-Demo与逻辑验证用例集.fusion-notes.md）

| 行（快照） | 位置/关键词 | 回填为 |
|---:|---|---|
| 342 | DA-16 行（`StateHash`/`world_hash` 节奏） | 可补：全图 `world_hash` 1024² 23.2 ms/2048² 93.7 ms（EV-P46）；`StateHash` 每 tick 全量 154.6 µs（EV-P55）；`H=50` 全图不可行（EV-P46/P68） |
| 534 / 537 / 539 | EV-P07 / EV-P10 / EV-P12 行的备注“未登记原型 path-bench 仅列名（`[EV-P 待分配: path-bench]`，不引数）” | 改为 `path-bench`（EV-P36–P40，`[原型实测·开发机]` `[原型未迁移]`）：CSR 比 FxHashMap 快 4.6×（EV-P36）；地形代价短距 28.1/68.9 µs、超 384 12.4%（EV-P37）；Dijkstra 流场 6.08 ms（EV-P38） |
| 553–570 | §3.3 标题“未登记原型（12 批；EV-P36+ 预留；…登记前不得引用其数字；此处仅列名与路径，不引数）”与 12 行表 | 标题改“**已登记原型（EV-P36…EV-P87，13 原型；台账 v1.3 §7.2.6；`【原型实测·开发机】` `[原型未迁移]`）**”；每行状态列由 `[EV-P 待分配: X]` 改为对应 EV-P 号（按 §1 表：mini-sim 79–81、path-bench 36–40、weather-elem 41–45、save 46–49、ai 50–55、economy 56–60、worldgen 61–64、artqa 71–73、render-ext 74–78、lod 65–67、net 68–70、ecosystem 82–84）+ 新增 `multiscale-pyramid` 行（85–87）；ecosystem 行“尚无 PR 节”改“`prototype-results-ecosystem.md`；PR L700–L705”；可附最小数字或仅号段（见 §2.1 行 302） |
| 709 | 23 章映射行 `net-loopback` | 可注明“原型 `net-loopback-bench` EV-P68–P70（`[原型未迁移]`）” |
| 900–916 | 依据表：`evidence-ledger.md` v1.2 §7.2 / `R0-OPEN-11` / `prototype-results.md` | 更新为 `evidence-ledger.md` v1.3（§7.2.6）；`R0-OPEN-11` 仅余 EV-P88+；PR 十八节 + 全部分卷 |

## 3. 其他章“引用数字 → 新 EV-P”映射（只列有实测数字或占位需回填的章）

> 共 18 章正文引用原型/数字；下列为主要“数字→EV-P”映射。每处回填写法统一：`（EV-Pxx，`【原型实测·开发机】`，`[原型未迁移]`，见 PERF_BUDGET.md §8）`，保留该组主机/口径（见 §1 表）。

### 3.1 13 章（13-性能工程与基准.md）——主要数字引用章

| 行（快照） | 章节/关键词 | 数字 | → 新 EV-P |
|---:|---|---|---|
| 146–163 | §2.4 weather-elem-bench“待登记 EV-P” | 0.102/0.119、1.487/1.731、4.956/5.987、5.126/6.026、8.779/10.423、20.1、0.260/0.321、1.055/1.348、0.1352、0.013、1.3、0.060/0.120、0.191/0.296、2,474、3,077、8/tick、0xd90cc1b67cbb9f67、0/600、cap=4000 | EV-P41（2b dense）、EV-P42（粗格/scattered）、EV-P43（天气）、EV-P44（灾害）、EV-P45（确定性/内存）；把 `[EV-P 待分配: weather-elem-bench]` 全替换为 `EV-P41…P45` |
| 165–183 | §2.5 path-bench“待登记 EV-P” | CSR 0.208/0.297/0.714 ms、0.146/0.461/1.38 µs、0.36–0.45 µs/op、757 次、1.09/3.82、28.1/68.9/116.2 µs、214/459、12.4%、999/1000、2.31/3.56/4.53 ms、14,870、54.6/138.3 µs、49.9 µs、52,224 B、48 MiB/12 MiB、6.08/6.77 ms、9.03/10.98 ms、1.70/0.60 µs、12.1 ns、4096 pops、7/112/664 帧、113/604 ms、0.709/0.725/0.739、1.007/1.022、0.708/0.719、1.008/1.019、0.210/0.717、622/2,151/400、4,344/14,991/5,869 req/s、128/178 tick、1.522/1.900/2.049 ms、370 ns、1.32–1.62、0xC1A260AA1F1F287A、0x0416164B69D0A862、0x7F4BFEC4D81BEA0B、0.59 ms、85% | EV-P36（CSR/覆盖层/内存）、EV-P37（A* 短/长/2048²/容量/固定工作量 0.59）、EV-P38（流场/分片/全图）、EV-P39（PathQueue 墙钟/固定工作量/等待/哈希）、EV-P40（确定性/测试）；`[EV-P 待分配: path-bench]` → `EV-P36…P40` |
| 358 | §4.6 观察一致性原型 | 14.9 µs/tick、194.1 µs/tick、3.1 ms、1,078.3 µs、1.64%、n=1 逐位相等 | EV-P65、EV-P66、EV-P67 |
| 361 | §4.6 4096² 门控 | 1024² 1T 527 ms | EV-P61（worldgen 1026/1024 实测 526.6 ms）；4096² 外推 → EV-P85–P87（`[推算]`） |
| 357 | §4.6“待 render-ext 原型 P-A 实测” | — | 已过时：render-ext U24/M-10 已测 → EV-P78（0.25×–8×、4× 19 精灵、锚点漂移 0.000031、相机 4 ns）；建议改“已测见 EV-P78” |
| 516–518 | §6.3 寻路成本（path-bench 行） | 28.1/68.9 µs、214/459、12.4%、999/1000、2.31 ms、6.08 ms、7 帧/112/664、113/604 ms 等 | EV-P37、EV-P38 |
| 559 | §7 渲染行 | “已出数并登记为 EV-P17…P24” + B8/B9/B10/B11/B12/B5 字样 | 补充 render-ext：B5 EV-P74、B8/B11/B12 EV-P75、B9 EV-P76、B10 EV-P77、U24 缩放 EV-P78 |
| 567 / 573 | §7 表 B4/B5 行、像素吸附行 | “otherwise B5 自研紧凑批次（48 B）”、“B11/B10” | 补 EV-P74（B5 48 B 20k 0.188/2.239 ms）、EV-P75、EV-P76、EV-P77、EV-P78；保留 EV-P17/P23/P24 |
| 766 / 859 / 916 / 951 | §7/§11 状态 | “B3/B9/B10 完整项/B11 交互吸附仍缺” | 更新：B9/B10/B11 已由 render-ext 实测（EV-P76/P77/P75，`[原型未迁移]`）；仍缺 CJK 字体、跨厂商硬件的 B10、集显、端到端呈现、真实阴影 |
| 886 | §13.3 现状说明 | 原型清单 EV-P01…P35 | 追加 EV-P36…P87（13 原型）与台账 v1.3/PERF_BUDGET v1.2 |
| 955 | O-13-13 | `[EV-P 待分配: weather-elem-bench]` + 4.96/5.99/0.26/1.06/0.135/0.060/0.120/0.191/0.296/0.90/0/600 | 改 `EV-P41–P45`（数字不变；仍“不达标/待 R0 裁”） |
| 956 | O-13-14 | `[EV-P 待分配: path-bench]` + 28.1/68.9/12.4%/15k/2.31/999/1000/6.08/…/1.35–1.63 ms + “L481–578” | 改 `EV-P36–P40`；行号改 `L483–580`；建议补固定工作量 P50 1.522/P95 1.900 与 `PATH_EXPANSIONS_PER_TICK` 2000–2500 |

> 13 章未直接引用 save/ai/economy/artqa/mini-sim/ecosystem/multiscale 数字（若需引用，分别按 EV-P46–P49 / P50–P55 / P56–P60 / P71–P73 / P79–P81 / P82–P84 / P85–P87）。

### 3.2 19 章（`19-元素与网格物理(CA/气压/热/化学).md`）

| 行（快照） | 位置 | 数字（节选） | → 新 EV-P |
|---:|---|---|---|
| 907–918 | §9 实测警示表 | 0.102/0.119、1.487/1.731、4.956/5.987（field 0.275/transition 2.279/update 0.550/move 1.833）、5.126/6.026、8.779/10.423、0.260/0.321、1.055/1.348、55,283/176/11,544、1,024 块、backlog 49,536、3k–5k 活跃元素 | EV-P41、EV-P42（+EV-P43/P44 见下） |
| 920 | 确定性行 | 0/600、0xd90cc1b67cbb9f67、cap=4000、processed ≤ cap+1024 | EV-P45 |
| 960–975 | §9.4b weather-elem-bench | 全表 2b/天气/灾害/确定性数字 | EV-P41–P45；标题 `[EV-P 待分配: weather-elem-bench]` → `EV-P41–P45` |
| 1017 | 原型实测口径 | size_of=4096、4.125 B/格、4 MiB+128 KiB、16 MiB+512 KiB、粗格 640 KiB/2.5 MiB、`aux: u8` 寿命 | EV-P45（+EV-P41/P42） |
| 1092 / 1164 / 1184 / 1209 / 1214 / 1223 / 1233 | 状态/依据/决策/待验证/闭环 | `[EV-P 待分配: weather-elem-bench]`、4.96 等 | 统一改 `EV-P41–P45`（每处带 `[原型未迁移]`；EV-P 号已分配） |

### 3.3 21 章（21-天气灾害与神话神力.md）

| 行（快照） | 位置 | 数字（节选） | → 新 EV-P |
|---:|---|---|---|
| 1035–1042 | §原型实测对照表 | 0.013 ms/tick、0.135 ms（P95；2048² 0.135）、cover_blocked=0/refused=2、1.3 ms；0.060/0.120、0.062/0.079；0.191/0.296、budget_exceeded=8/tick；4.956/5.987、1.487/1.731、0.260/0.321、1.055/1.348、8.78/10.42；0/600、0xd90cc1b67cbb9f67 | EV-P43（天气）、EV-P44（灾害）、EV-P41（2b dense）、EV-P42（粗格/scattered）、EV-P45（确定性） |
| 1203–1228 | 依据/可行性节 | 天气/灾害数字（同上）；`weather-elem-bench` | 同上（EV-P41–P45） |
| 1252 / 1272 / 1287 | 测试/开放问题/引用 | 0.13 ms、0.135、0.060/0.120、0.191/0.296、4.96（“登记前不引用”类措辞） | 改 `EV-P43` / `EV-P44` / `EV-P41`（可引数字，仍 `[原型未迁移]`、待 R0 裁） |

### 3.4 09 章（09-寻路与空间索引.md）

| 行（快照） | 位置 | 数字（节选） | → 新 EV-P |
|---:|---|---|---|
| 7 / 39 / 51 / 52 / 96 / 121 / 156 / 169 / 176 / 191 / 245 / 251 / … | 摘要、参数表（`ASTAR_SHORT_EXTEND_MAX`、`FLOW_SLICE_NODES`、`FLOW_BALANCE_MIN_QUERIES` 等） | 214/459、12.4%、512–768、4096 pop/片、1 片/tick、5 次、6.08 ms ≈2.6 次长距 A* | EV-P36–P40（主要 P37/P38/P39） |
| 603 / 670 / 801 | 建场/生产版 Dijkstra/每 tick 请求容量 | 1.96 vs 6.08 ms、9.03 ms、1.70/0.60 µs、12.1 ns、25/36 次、10/15 次、0.3/0.4 次、4096 扩展 ≈0.59 ms | EV-P38、EV-P37 |
| 1090–1092 | §验收/基准表 | 28.1/68.9/116.2、214/459/582、12.4%、2.31/3.56/4.53、14,870/21,427、6.08/6.77、52,308 pops、320 KiB、9.03/10.98、4096/52/205、7/112/664 帧、113.1/603.6 ms、1.70/0.60 µs、12.1 ns | EV-P36–P40；把“EV 待登记”改“EV-P36–P40” |
| 1151 | 依据/锚点行 | `prototype/path-bench` …“EV 待登记” | 改 EV-P36–P40 |

### 3.5 08 章（08-文明经济与政权.md）

| 行（快照） | 位置 | 数字（节选） | → 新 EV-P |
|---:|---|---|---|
| 214 / 261 / 291 / 301 / 309 / 349–356 / 376 / 385 | §2A–§2D 与 R2 落地段 | 0.19/0.50/1.10/1.42 µs/tick、p95 1.1–8.1 µs、18.39 µs、37.24 µs、32–38‰、424–557‰、8–11‰、0‰、0–8‰、269–2,814、6,428‰、487 周期、101 周期、8,516、13,026、29,638 等 | EV-P56（每 tick/周期）、EV-P57（价格微基准）、EV-P58（稳态/税/贸易）、EV-P59（冲击）、EV-P60（确定性/测试） |
| 1306 / 1342 / 1362 / 1408 / 1412 | 预算/依据/决策/开放问题 | “编号待台账登记，预留 EV-P36+”“EV 号待分配”等 | 改 EV-P56–P60；Q-08-18 可关闭；保留 `[原型未迁移]` |
| 349 | §2B 原型实测段头 | “`[原型实测·开发机]` `[原型未迁移]`；EV 号待台账登记，预留 EV-P36+” | 改“EV-P56–P60（`evp-registration-log.md` §3.5；台账 v1.3 §7.2.6）” |

### 3.6 12 章（12-确定性存档与重放.md）

| 行（快照） | 位置 | 数字（节选） | → 新 EV-P |
|---:|---|---|---|
| 503 | §HashCadence 段（裁 mini-sim/save-bench 发现） | StateHash/world_hash 概念 | 可补 EV-P46（全图 23.2/93.7 ms）、EV-P55（每 tick 全量 154.6 µs）、EV-P79–P81（mini-sim L1 21 哈希） |
| 617 / 690 / 709 | net-loopback 引用（双实例/回放/NWRP） | “`net-loopback`”/D9–D11 | EV-P68–P70（`net-loopback-bench` 原型） |
| 644 | 依据表（save-bench / mini-sim-demo 节） | 1024² 23.2 ms、2048² 93.7 ms | EV-P46；mini-sim → EV-P79–P81 |
| 729 / 740 | `world_hash` 全图成本 | 23.2 ms（地形 19.0+4.3）、93.7 ms、PartsHash 23.6 ms | EV-P46（`[原型实测·开发机]` `[原型未迁移]`） |

### 3.7 23 章（23-多人联机与Mod架构.md）

| 行（快照） | 位置 | 内容 | → 新 EV-P |
|---:|---|---|---|
| 76 / 239 / 1370 | HashCadence/两级哈希 | `H=50` 全图 hash 的可行性、成本 | EV-P46（23.2 ms）、EV-P68（轻量 world_hash 2.28 µs / parts 2.26 µs） |
| 364 / 923 / 1158 / 1189 / 1323 / 1399 / 1436 / 1448–1449 | 联机协议/测试/依据 | `net-loopback` / `CommandBatch`/`.wbd`/RTO/快照 | EV-P68–P70（若引数字须带 `[原型未迁移]`；原型≠`wb_net`） |

### 3.8 10 / 11 / 25 章与 14 章

| 章 | 行（快照） | 位置/数字（节选） | → 新 EV-P |
|---|---:|---|---|
| 10 | 323 / 327–329 | 概览/摘要金字塔/4096² 门控 | EV-P85–P87（`[原型未迁移]`；4096² 仅 `[推算]`）；摘要 96 B/chunk 设计为 `[推算]`，原型实测为 40 B `Summary`+dirty → 以原型为准可校正 |
| 10 | 597 | “300 种 ≈4,060 帧 ≈1.5–2.5 页 2048²【推算】” | 实测 EV-P71/P72：4,060 帧 2048² 1 页 47.5%（1024² 3 页 63.3%/87.9%；4096² 11.9%）→ 可改“原型实测 1 页 2048² 47.5%（EV-P72，合成占位帧，`[原型未迁移]`）” |
| 10 | 852–873 / 957–1007 / 1068–1112 / 1184–1208 | 渲染管线/光照/FX/字号/缩放/截图门禁 | 可补 EV-P74（48 B）、EV-P75（单 pass 光照 0.009 ms/+0.119 ms、纹理 14.72 MiB、FX 0.009 ms）、EV-P76（B9）、EV-P77（B10 容差）、EV-P78（U24 缩放）；保留 EV-P17–P24 |
| 11 | 92–93 / 638 / 1092–1212 | 字体图集 ≤4 张、UI ≤1 ms、缩放/概览 | EV-P76（500 标签 0.426 ms、0.188 MiB 1 页）；EV-P85–P87（SummaryPyramid/小地图/缩放）；真实 CJK 字体仍 `[待验证]` |
| 25 | 3 / 9 / 11 / 23 / 71 / 109–110 / 517 / 600 / 648–704 等 | 4,060 帧页数/利用率/artqa 门禁/资产规格 | EV-P71（4,060 帧 471.0 ms）、EV-P72（页数/利用率）、EV-P73（CI 446.6 ms、坏夹具、Q7/Q11/Q14/Q17）、EV-P74–P78（B5/B8/B9/B10/B11/B12/U24 回写建议） |
| 14 | 79 | “原型数字已登记（ledger v1.2）…EV-P17…P35” | 更新为 ledger v1.3、EV-P01…P87 |
| 14 | 433 / 440 / 952 | net-loopback/测试矩阵 | EV-P68–P70 |
| 14 | 458 / 463 | 多尺度/缩放一致性 AR-21/22 | EV-P85–P87（锚点漂移 1.070 虚拟像素上界、1.542 ms 等） |
| 14 | 967–991 | render-ext 容差/字体/光照/缩放测试建议（0.426、0.025、0.009、0.12、14.72、1.070 等） | EV-P74–P78（B9→P76、B11→P75、B10→P77、U24→P78、B5→P74） |

### 3.9 其余章（仅定性/索引，不建议逐处改数）

- **00 / 17 / 27**：仅清单/索引/规则类引用（00:151/209 声明 `[EV-P 待分配]` 规则；17:198/205/268/709/734/757 目录索引；27:1089–1090/1175/1242/1257/1342/1380 索引/决策）。回填建议：全局把 `EV-P36+（预留）` 改 `EV-P01…P87（已登记），EV-P88+ 预留（wb_headless bench）`；00 §2.3 的“未登记原型写 `[EV-P 待分配: …]`”保留作规则（仅 EV-P88+ 使用）。
- **01**（182/317/350）、**02**（85/52/428–429/555/669/792/818/885——多数为 Bevy 版本/技术栈词条）、**05**（881）、**06**（530）、**16**（44/277/456/461/465/522/812）、**24**（675/1003）：均为定性引用或 BEVY/架构语境；若出现数字，按对应 EV-P 号加戳（`net`→P68–P70；`render-ext`→P74–P78；`save/hash`→P46–P49；`mini-sim`→P79–P81）。

## 4. 26 章与原型/台账的差异清单（供 `fix-r2-0026` 与主进程）

1. **26 主文件已无未登记原型数字**（V-31 已修；本机 grep `4.96|28.1|6.08|13.13|23.2|93.7|1.35|45.1|18.39|526.6|194.1|328.0|471|0.188|0.426|0.281|0.503|17.29|4.66|14.9|61.1|1.542|28/28` 在 26 主文件与 FN 均 0 命中）→ **无“数字与原型不符”项**；已登记 EV-P01…P35 的 26 引用与原型/台账一致（N-26 复核）。
2. **“12 批/未登记/待分配”状态已过期**：26:97、302、451、469、473、495、514、540 与 FN:553–570 仍称“12 批未登记原型、`[EV-P 待分配]`、登记前不得引用其数字”。v1.3 已登记 **13 原型（EV-P36…P87）** → 应升级为 EV-P 号 + 量级数字（仍 `[原型未迁移]`、不入阈值）；O-26-07 可关闭。
3. **ecosystem-bench 描述过时**：26:97/FN:579 写“ecosystem 尚无 PR 节 / 待 PR 落节后登记”；实际 `prototype-results.md` 已有 `ecosystem-bench` 节（L700–L705）与独立分卷 `prototype-results-ecosystem.md` → 可改引 EV-P82–P84。
4. **漏列第 13 个原型**：26 的 12 批清单未含 `multiscale-pyramid`（2026-12-18，PR L708–L713，`prototype-results-multiscale.md`，EV-P85–P87）；且多尺度/缩放设计（I-04 / M-10）已在 10/13/14/25 章引用。FN:564 标题与 26 §1.6/§4.2 应补为 13 原型。
5. **版本引用过时**：26:431 引 `evidence-ledger.md` v1.2 / `PERF_BUDGET.md` v1.1 → 应为 **v1.3 / v1.2**；26:432 分卷清单缺 `-ecosystem.md`、`-multiscale.md`。
6. **R0-OPEN-11 口径**：26 §1.6/FN:570 以 `R0-OPEN-11`“登记前不得引用其数字”为依据；现台账已登记，数字可引，但 `R0-OPEN-11` 在 `CONTRACTS-R0.md`（只读，本任务未改）仍写“mini-sim-demo 未登记 EV-P（预留 EV-P36+）”→ 主进程需在 R0 更新/关闭（或注明“已由台账 v1.3 登记”）；`wb_headless bench` 仍预留 EV-P88+。
7. **13 章行号/状态漂移**（非 26，但属回填差异）：
   - 13:165 与 O-13-14（956）写 `prototype-results.md L481–578`；实际 path-bench 节为 **L483–L580**（内容一致，仅行号漂移 2 行）。
   - 13:357 写“待 `render-ext` 原型 P-A 实测”已过时（U24/M-10 已测 → EV-P78）。
   - 13:766/859/951 写“B3/B9/B10 完整项/B11 交互吸附仍缺”：B9/B10/B11 已由 render-ext 实测（EV-P76/P77/P75）；仍缺 CJK 字体、跨厂商硬件（`[未能验证]`）、集显、端到端呈现、真实阴影。
   - 13:886 原型状态只列 EV-P01…P35 → 补 EV-P36…P87。
   - 14:79 “原型数字已登记（ledger v1.2）” → v1.3 / EV-P01…P87。
   - 10:323–329 摘要 96 B/chunk 为 `[推算]`；原型 `Summary` 为 40 B+1,093 B dirty（EV-P85）→ 可校正为“原型 40 B/节点（合成），生产 96 B 为设计推算”。
8. **被引数字与原型一致性抽查**：13 §2.4/§2.5、19 §9、21 原型表、09 §验收表、08 §2B、12 §13、14 §9 中的上述数字与 `prototype-results*.md`/SUMMARY 逐项一致（未发现数值错配）；13 对 EV-P12/EV-P07/P10 与 path-bench 的“对照/更慢/更快”描述一致（CSR 0.714 vs 3.29 ms 4.6×；短距 28.1 vs 8.6 µs ≈3×；Dijkstra 6.08 vs BFS 1.96 ms 3.1×）。

## 5. 检查记录

- 台账结构：新增 §7.2.6 共 52 行 `| **EV-Pxx** |`，每行 7 列（未转义管道校验 8 个 `|`/行；`\|` 转义仅用于 `max|Δpop|` 等绝对值）；状态戳全为 `【原型实测·开发机】`；每行备注含 `[原型未迁移]`；无重复号（EV-P36…P87 连续）；未回填到 EV-xx/EV-R。
- 源锚点：逐条对照 `prototype-results.md` 与独立分卷的 Read 行号（v1.3 编辑时快照；PR L401–L713 十节 + 分卷 L1–L150）；原始日志路径存在性抽查（各原型 `results/` 目录）。
- 章节正文：**未改**任何 `从零开始的全新worldbox文档大全（也是最初的草案）/*.md`；未改 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`。
- 已知限制：`wb_headless bench`（EV-P88+）仍未产出；全部 EV-P36…P87 缺 `git_sha`/逐项 fixture/test 绑定（`[原型未迁移]`）；prototype 多为合成/简化场景（差异见台账 §7.2.6 备注）；multiscale 4096² 与 ecosystem 1024² 外推为 `[推算]`。
