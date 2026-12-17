# 原型结果摘要（2026-12-17，v2；含 6 节）
环境：i7-12700H（14C/20T/24MiB）/15.8GiB/Win11/rustc 1.100.1 release；渲染另用 RTX 3060 Laptop 560.94/Vulkan/wgpu 31.0.1；pixelfx 用 Node 24.11.1 单线程；详见 `prototype-results.md`（6 节：sim-core / mini-sim-demo / script-bench / content-schema / render-demo / pixelfx）；数字台账 `evidence-ledger.md` v1.2 §7.2（EV-P01…P35，`【原型实测·开发机】`、`[原型未迁移]`）。

## sim-core（EV-P01…P16；11 单测，3 次中位）
- CA 全图 1.79/7.74 ms/tick（1024²/2048²）；脏块跳过 2.1 µs–0.98 ms（最高 57×）；并行 2/4/8/20 线程 1.6/2.8–3.0/4.7–5.3/6.4–6.9×。
- 空间哈希 1.0–1.1 µs；A* 短距 8.6 µs、长距 381 µs（944/1000 超 384）；流场建场 1.96 ms；存档 5.34 MiB 手写 1.22/1.38 ms、FNV 5.52 ms；调度 100 万条 0.705 vs 相位分组 0.103 ms。
- 结论：2048² CA≈8 ms 预算 96%→须活跃块+远区积分；长线用流场；校验改 CRC/blake3；分频配相位分组；10k 哈希宜 CSR。

## mini-sim-demo 集成原型（2026-12-17；纯 std 零依赖；23 单测全过；`prototype/mini-sim-demo/`）
- 范围：16 B 热层注册表（size/offset 编译断言）+64×64 分块/活跃集+整数噪声世界生成+草/树/水/火 CA+任务书 8 阶段+分频 `due()` 表+计数预算+3 物种/11 规则+聚落 Forage/Chop 工单/库存+PCG32/SplitMix64/derive_seed+StateHash(FNV-1a)。
- 确定性：256×160/320 实体/seed 135/1000 tick 同种子两次+两个独立进程，21 条哈希（481 B）逐字节一致；seed 136 在 tick 0 分叉；序列 `0x5a07…1502→0xc722…0eb3`。
- 默认回归：整步 median 0.240/P95 0.341/P99 0.947 ms；终 356（鹿163/狼72/人121），出生 258/死亡 222（全捕食），活跃块 9.9/12，Burns 峰值 113/焦土 703 格，工单 53 派/50 完，内存估算 1.39 MiB。
- 基准（512 实体，150 预热+850 实测×3，i7-12700H）：512²/1024² 世界生成 37.6/152.6 ms；整步 median 0.302/0.376 ms，**P95 0.431/0.503 ms（门 2/4 ms PASS）**，P99 4.66/17.30 ms（门 4/8 ms FAIL）；哈希 tick avg 4.72/17.44 ms（16 MiB FNV-1a≈0.96 GB/s）；1024² 内存 32.37 MiB（热 16+A* scratch 12+occ 4），活跃块 24.5/256=9.6%（512² 28.2/64=44%），计数预算全程 0 耗尽。
- 结论/合同问题：常规 tick 余量大（但缺 2b/PUB、512 实体、单线程）；每 50 tick 全图哈希使 P99 必败且超 STG-8 0.15 ms 百倍→需明确 P99 是否含哈希 tick、改增量/分块哈希或分帧；另暴露 CHUNK=32 vs 64、任务书阶段序（Path 在 Move 后）vs C-02、2b/PUB 预算归属、稀疏暖层全零≡未分配与 world_hash 不等价、计数预算缺换算/轮转、活跃集/Job/Reservation 接口、resource 只写不读、季节仅占位等 11 项。详见 `prototype-results.md` 与 `prototype/mini-sim-demo/README.md`。
- [待验证]：2000 具名+2b+并行整步 P95/P99；路径欠账（本轮队列峰 0）；1024² 大火/预算轮转；长时种群/库存稳定；L2/L3/1T vs 8T/存档/零分配/空闲机复测；完整 17 步世界生成。

## script-bench 脚本 VM（EV-P25…P28；3 引擎 131,072 输入 0 不一致，3 次中位）
- 单次 think（n=1000 中位）：Rhai **16.17 µs** / wasmi **0.418 µs** / wasmtime **0.149 µs**（n=10000 0.114 µs）；nop 0.104/0.074/0.014 µs。
- 批量每 tick（N=100/1000/4000）：Rhai 1.66/16.78/73.50 ms；wasmi 0.049/0.445/1.474 ms；wasmtime 0.0118/0.123/0.573 ms。0.4 ms 子预算容量：Rhai ≈22–24 次、wasmi ≈810–1,085 次、wasmtime ≈2,791–3,390 次/tick。
- 内存/实例：Rhai Scope ≈0.5 KiB、200 ns；wasmi 创建 32.4 µs、**69.6 KiB/实例**；wasmtime 10.3 µs、**79.2 KiB/实例** → **每实体一 wasm 实例不可行**（4000 实体 ≈272–309 MiB）；应每 worker/分区 1 实例 + 每实体状态区，或仅英雄/神话少量实例。
- 限额：Rhai max_operations 10k/50k 中止 212.6/1077 µs；wasmi fuel 中止 4.6/23.7 µs；wasmtime 3.3/11.1 µs；think@10k 上限 0 失败。**坑**：wasmi 默认惰性翻译首调额外 +2905 fuel（Eager 后首调=稳态 794）。Rhai 不适合全员/高频（1000 单位竞技场 16.8 ms/tick）；wasmi 可作确定性默认后端，wasmtime 可选加速。
- 未覆盖：host 导入调用、多线程分区 world_hash、wasmi Eager 全量回放、Lua/QuickJS 对照。

## content-schema 内容校验（EV-P29…P32；serde+ron，10 单测全过）
- 手写 data/：8 模板+45 生物（展开 64）+29 规则，78.3 KiB，0 错 0 警；invalid 样本 79 error/2 warn、22 类码。
- 500 生物/5000 规则 2.79 MiB = 156.5 ms（IO 109.3 > 解析 27.0 > 校验 9.3 > 合并 7.1 > 索引 1.1）；1000/20000 9.30 MiB = 372.6 ms（IO 220.1 > 解析 94.2 > 校验 36.2 > 合并 14.0 > 索引 5.0）；均 0 错；堆 8.02/10.62 与 27.31/33.24 MiB。
- 匹配 top5：7.30/44.6 µs（100 查询中位）；候选 ~1400（ev 733+周期 666）→位集 824→when 108→命中 59；500 事件/tick 约 22–32 ms≫0.5 ms→须事件×tag 倒排/原型缓存/编译 ID/周期分桶。DSL 须改 10 处（prototype/content-schema/README.md §7.3）；未覆盖热重载/代码生成/本地化/规则执行。

## render-demo 渲染（EV-P17…P24；wgpu 31.0.1 离屏 + Bevy 0.20.1 对照；3 次中位）
- 构建：独立 target、lto=false；89 依赖 91 s+本 crate 4.5 s；exe 7.24 MiB；4 单测+7 项 GPU 像素自测全过（2× 放大 0/921,600 不一致；瓦片 GPU=CPU 0/230,400 差异；Y 序/闪白/480×270 黑边/确定性/光照）。踩坑：共享 target 并发编译致 rustc 1.100.1 LLVM OOM（soft.rs 单循环算参数+调泛型 blit，改两段式修复）；Bevy 首次编译 374 s（~280 crate）、exe 43.2 MiB；Bevy Msaa 默认 Sample4 须显式 Off，高 DPI 须 scale_factor_override(1.0)。
- 场景：640×360+最近邻 2×→1280×720；瓦片 3 层 1,330 实例（64×64 图集 4 MiB）；实体 16×24、8 物种×4 帧、单页 512² 1 MiB、5% 受击闪白；N=1k/5k/20k Y 排序；串行=每帧 submit+poll（无呈现），GPU=200 帧时间戳。
- 实测（rt640 实例化单页 Y 排序，5 draw）：1k 串行 P50/P95 0.249/0.348、GPU 合计 P95 0.037 ms；5k 0.378/0.455、0.076；20k 串行 0.741/0.933/1.240 ms（1% low 806 FPS）、GPU 场景 0.136/0.138、合计 P95 0.151、流水线 0.189 ms/帧；CPU 分段 P95=更新 0.056+排序 0.130+构建 0.183+提交 0.249 ms。
- 策略：20k 逐精灵 20,004 draw→串行 P95 2.74 ms、提交 1.99 ms（8×）；4 页 Y 排序断批 14,990 draw→2.74 ms、流水线 0.92；按页分桶 8 draw→0.95 ms 但跨页 Y 序失效；不排序仅省 0.13。native1280（2× 直绘）20k GPU 0.458/0.507、串行 P50 1.20 ms；rt480×270 模式 B GPU 0.139。光照 64/128 点光@640×360=0.125/0.263，@1280×720 64 光 0.659 ms。
- 排序：20k 基数 0.103 vs std 0.434 ms；+写键+构建实例 0.31 ms（B6 达标）；N≤3k 标准更快。软渲染（单线程 0.20–0.25 Gpix/s）：20k@640×360 19.15 ms（52 FPS）、@1280×720 75 ms（13 FPS）→无 GPU 只能 ≤5k。
- Bevy 0.20.1 内置 Sprite（1,177 瓦片+20k 精灵，1280×720，Msaa::Off，AutoNoVsync）：最空闲 run P50 18.69/P95 21.19 ms、1% low 41.9 FPS；5 次中位 32.2（负载双峰 18.7–32.6）；5k 5.93、1k 2.70、0 1.28 ms；主调度 5.1+渲染/呈现 13.7（透明 pass GPU 2.8–3.0，余约 10 ms 为提取/排队/prepare CPU）。不达 60 FPS，比自研实例化串行慢 12–20×→支持 RD-05：20k 须自研实例批次或 LOD 压到 2k–5k。
- 结论：60 FPS@万级精灵在独显达标且余量大，瓶颈在 CPU 构建/提交而非 GPU；RT+整数放大优于 native；实体图集须单页（单页+48 B 实例化+Y 排序=5 draw）；20k 全可见=34.5× 虚拟屏，与过绘≤2.5× 冲突（RD-23 确认）；纹理 9 MiB、上传 960 KB/帧，4×4096² 不可行（RD-17 成立）。
- [待验证]：含呈现/vsync 端到端帧时间与空闲机复测；真实 2D 光照；Bevy 内自研实例批次；DPI 125%/150% 与相机亚像素吸附；多线程软渲染；集显/WebGL2 档。

## pixelfx 像素特效（EV-P33…P35；Node 24.11.1 单线程；Rust 1.100.1 对拍）
- 全量 `check.mjs`：**244 pass / 0 fail / 4 warn**，3m57.7s，exit 0；4 warn 为慢帧 4.4–5.3 ms（nuke/frost-breath/falling-leaves/snow；检查器阈值 >4 ms 仅 warn、文档写 2 ms）；库存 108 loop/136 once、112 pure/132 sim、73 act、全部 fps=30、最大 480×320、≤12 s。
- 每帧（21 代表特效，V8 CPU 逐像素，ms）：小画布 0.1–1；320×180 全屏 2–4（rain 2.06/3.19 P95、storm 3.41/6.43、fog 2.05/3.03、snow 2.43/4.10）；核爆 400×320 5.05 中位 / 15.59 P95；composite 0.04–0.99；update 0.00–0.08；act draw 0.545–1.289 中位。
- 资产：244 特效原始 RGBA 精灵表合计 **2,937.9 MB（≈2.94 GB）**、均值 12.04 MB、>2MB 189 / >10MB 76、最大核爆 132.32 MB；16:9 全屏类 23 个合计 979.3 MB（最大 79.1 MB）；rain PNG 2.94 MB → 解码 **52.73 MB** → **不可整库入库**；仅 ≤2 MiB/≤32 帧/非全屏可烘焙，其余走 WGSL 程序化。
- Rust 对拍：`composite` 样本 `[255,102,51,255]`、Bayer 顶行 `1010` 与 JS 完全一致 → 公式可 1:1 移植（2.94 GB 原始资产不入库）。
- 未覆盖：ffmpeg/esbuild 相关导出与画廊、全量 244 特效逐帧基准、WGSL 移植、Painter 全量移植。

## save-bench 存档/哈希/回放原型（18 单测全过；3 次中位；详 `prototype-results-save.md`）
- 纯 std 零依赖；自写标量 BLAKE3 851.7 MiB/s；1024²=256×64×64 块（R0 K-01 为 32×32，RLE 比几乎无差）；WBSV 23 段 TOC+footer；NWRP 快照+927 命令+每 400 tick StateHash。
- 地形 RLE 1024² 16→10.58 MiB（1.51×，编 21.7/解 18.4 ms）；2048² 64→42.45 MiB；32×32 1.49×；delta+RLE 1.43×（负收益）；随机最坏 0.335×（须 raw 回退）。
- 存档：1024²/20k 13.13 MiB（编码+哈希 62.3、校验 32.2、读档 51.9、盘写 12.7 ms）超 8 MiB 上限；1024²/100k 18.20 MiB；2048²/100k 53.36 MiB（325.4/225.8 ms）超 32 MiB 上限；往返 `world_hash`+重编码字节一致 3/3。
- `world_hash` 全图 1024² 23.2 ms（地形 19.0 ms）/2048² 93.7 ms；`PartsHash` 23.6 ms。回放 10k tick 校验 0.476 ms/tick（step 0.399+hash 0.062），hash/100 为 0.746；篡改首条命令报 tick=400 part=roster；3 次最终哈希全同。迁移 0.367 ms/12 Assumption。
- 结论：GAP-P13 证 RLE 单独不足→zstd 必选+raw 回退；全图 hash 远高于 1–3 ms 估计→2048² 降频/按块 Merkle；12 §6.1 段 1 自指需澄清、§8 补 clock 字段；2048² 存档需后台。

## path-bench 寻路原型（15 单测全过；纯 std；3 次中位；详 `prototype-results.md`「path-bench 寻路原型」节）
- 空间桶 CSR 8×8（计数排序+位图+覆盖层）：构建 1024² 2k/20k/100k = 0.21/0.30/0.71 ms（100k 7.1 ns/点 vs EV-P07 3.29 ms）；2048² 2k/20k = 0.92/1.04 ms；查询 2k/20k/100k = 0.15/0.46/1.38 µs（20k 命中 13.7、100k 命中 68.6；朴素 25/140 µs）；覆盖层 BTree 0.36–0.45 µs/op（邻近 ±1 格 0.19–0.25），N=2k 阈值重建 757 次→2048² 摊薄 3.82 µs/op（建议阈值下限 max(live/4,2048) 或只维护 Ground 层 starts）；修正 09 §2.3 insert 清 gone 导致重复 / remove 未摘 delta 向量两处缺陷与 BlockPresence 块坐标（bx/4,by/4）。
- A* poll（1024² 20% 障碍+地形代价 10–22）：短距(8–32 格) P50 28.1/P95 68.9 µs，扩展 P50 214/P95 459，超 384 为 124/1000（地形代价削弱 octile；EV-P10 均匀代价 0.5%）；长距(~200 格) budget 384 与 2048 均 999/1000 Unknown，扩到 32768 才 Found 498/500（P50 2.31/P95 3.56 ms，扩展 P50 14,870）；真 No（封闭小室）P50 4.0 µs/81 扩展；4 vs 8 邻接代价 1.14×；每 tick 容量（0.70/1.0 ms）：短 P50 25/36 次、短 P95 10/15 次、长成功 0.3/0.4 次；密集 4096 扩展 ≈0.59 ms（85% of 0.70）；SparseJob（每 job 稀疏，P50 52 KiB vs 12 MiB 密集）211–307 ns/扩展，与 Dense 逐字段一致；2048² 短 P50 54.6 µs（scratch 48 MiB）。
- 流场 Dijkstra 10/14：256² 单目标 6.08 ms（EV-P12 BFS 1.96 的 3.1×）、512 源 9.03 ms、回溯 1.70 µs（复核）/0.60 µs（原始）、next_step 12 ns；整行墙多连通域可达集==分量并集；固定 4096 pops/片×4 片/tick：256² 4 tick、1024² 52 tick、2048² 205 tick；1 ms/tick 墙钟分片 7/112/664 帧；全图建场 113/604 ms。
- PathQueue（2000 实体 200 tick）：墙钟守卫达标（mixed 700 µs tick P95 0.725 ms、1000 µs P95 1.022）；mixed 700 µs 完成 622/200 tick、吞吐 4344 req/s、等待 P95 128 ticks（90.8 ms）；short_only 700 µs 完成 2151（10.8/tick、14,991 req/s）；轻载 400/400 等待 P95 1 tick；固定工作量 4096 扩展/tick tick P50 1.52 ms（370 ns/扩展）→ 超 0.70/1.0 ms，建议 PATH_EXPANSIONS_PER_TICK 2000–2500 或短整跑+长分片；切片 64/128/256 哈希一致。
- 确定性：同种子双实例/跨 3 次运行指纹 0x0416164B69D0A862 全同；固定工作量队列哈希 0x7F4BFEC4D81BEA0B；切片无关 0xC1A260AA1F1F287A；15 测试全过。
- 结论：CSR 优于 FxHashMap 但覆盖层 BTree 与小 N 重建阈值需调；384 预算须按地形代价重估（512–768）；2048 硬上限对 ~200 格长距不够→流场/分层；区域流场必须坚持；PathQueue 固定工作量 4096 扩展与 0.70/1.0 ms 预算冲突（GAP-P17 新证据）；09/13 需修正 insert/gone、BlockPresence 坐标、流场反向方向笔误、多 job 交错状态后端。
- 未覆盖：生产 PassGrid（水/火/冰/门/高程/多 Z）、分层长途/流场缓存/RouteCache、Retry/Blacklist、4 叉堆/桶队列、零分配计数、空闲机复测。


## weather-elem-bench 元素/天气/灾害原型（std-only；46 测试全过=41 单测+5 集成；3 次中位；`prototype/weather-elem-bench/`；详见 `prototype-results-weather-elem.md`）
- 网格物理 2b `[原型实测·开发机]` `[原型未迁移]`：1024² dense 0/1k/16k/64k 元素 = 0.001 / 0.102 / 1.487 / 4.956 ms（64k 实测均 55.3k 元素、176 块；分项 field 0.275 + transition 2.279 + update 0.550 + move 1.833 + bridge 0.001）；2048² dense 64k = 5.468 ms；scattered 64k（1024² 全 1024 块 / 2048² 全 4096 块）= 8.78 / 20.1 ms `[波动 17.6–25.5]`。
- 粗格空气/热场（CELL=4，10 B/粗格）：16,000 单元 = 0.260 ms（≈16 ns/单元）；64,000 = 1.055 ms；1024² dense 64k 自然覆盖 11.5k 粗格 = 0.275 ms；2048² scattered 需求 262k 被 cap 32k（backlog 230k）。
- 天气（13 枚举、24 天气体、8 tick 平流、区块级 moist/snow 只写）：错相（block%10）后 P50 0.0003 ms / P95 0.135 ms（1024²、覆盖 488 块、effect tick ≈54 块×2.4 µs）、平均 0.013 ms/tick；2048² P95 0.135 ms；`cover_blocked=0`、refused 2；若集中一 tick 尖峰 ≈1.3 ms（10× 超）。
- 灾害 FSM（≤32；5 类 Wildfire(原型扩展)/Flood/Volcano/Earthquake/Tornado；共享 4096 格/tick）：5 类各 1 = 0.060 ms P50 / 0.120 ms P95（2,474 格/tick，budget_exceeded 0）；20 个 = 0.191/0.296 ms（3,077 格/tick，8 个/tick 被截断，flood 12.3k 格、lava 838 格）；2048² 同量级（0.062/0.188 ms）。
- 确定性：600 tick 双实例逐 tick 哈希/逐字节 0 不一致；三次独立进程最终哈希同为 `0xd90cc1b67cbb9f67`；`elem_backlog` 路径（cap 4000）双实例一致；41 单测 + 5 集成全过。
- 结论：**2b 0.5–0.6 ms @64k 元素不达标（≈9–10× 超）**，0.5–0.6 ms 仅够约 3k–5k 活跃元素；`AIR+HEAT ≤0.10 ms` 只够约 6k 粗格单元；32×32 块活跃集分散时退化为全图扫描 → 需 8×8 子块位图/活跃格列表且粗格活跃按元素密度阈值推导；天气需错相（建议写入 21 章/ENV-01 口径）；`HAZARD_BUDGET_CELLS_PER_TICK=4096` 实测 ≈0.2–0.3 ms（建议降到 ~1.2k–1.5k）；`aux: u8` 放不下 Steam 600/Gas 1200 寿命。
- `[待验证]`：优化后 64k 元素下界（块内切片/SoA/活跃格列表/反应批量）、rayon 2b 并行收益与逐字节一致、接入 Burns/热层/EditLog/存档后的 2b/2a 合计、空闲机复测、含渲染的整步 4 ms 闭合。

## ai-bench AI 决策/调度原型（std-only；10 测试全过；3 次中位；`prototype/ai-bench/`；详见 `prototype-results-ai.md`）
- 效用 AI `[原型实测·开发机]` `[原型未迁移]`：N=2000 纯决策 23.3 ns/decision；全员每 tick（think=1）45.1 µs（P95 47.6/P99 50.7，4u 0.30 ms 的 15%）；think=5/10 为 9.7/4.7 µs；N=500 think=1 9.6 µs；N=2000 下相位分组 vs 全量+过滤仅 1.12–1.30×（9.7 vs 10.9 µs）。
- 规则表 `event×tag` 位集索引：128 条 35.8 ns/query（候选 1.76、命中 0.162、20.3 ns/规则；暴力 69.5 ns，2.0×）；2000 次/tick 70.3 µs（P95 74.3；4u 23.4%）、500 次/tick 16.5 µs；1024 条 80.9 ns/query（候选 13.77，2000 次/tick 162 µs=54%）；4096 条 183.5 ns/query（候选 55.31，暴力 6.0×，2000 次/tick 367 µs=122% 超 0.30 ms）。
- JobClaim（512 槽，16×16 网格）：最近位搜索 86.8 ns/req vs 全表 518.2 ns（6.1×，0 不一致）；默认档 N=2000 think=4 请求 315.6/tick、claim 14.9/tick、释放 14.7、争用 95.3%、tick 156.9 µs（P95 218.7/P99 613.2）；小档 N=500 请求 43.7/tick、claim 15.1、争用 65.4%、16.6 µs；压力档 think=1 请求 1707.8/tick、claim 15.9、争用 99.1%、685.5 µs；不变量全 OK。
- 4096 桶时间轮：空轮 2.8 ns/tick、入轮 34.4 ns/op、1000/10000 事件逐 tick 推进合计 0.01/0.03 ms（13.7/3.1 ns/事件）、稳态 churn pending 1000/10000 = 0.40/4.20 µs/tick（P95 0.8/9.4）、10,000 事件（半溢出，migrated 5,005）与 BTreeSet 全序一致；25 系统分频循环 26.8 ns/tick vs LCM 位图（12,000 tick/93.75 KB）2.0 ns/tick（13.5×），占 STG-1 0.05 ms 的 0.05%/0.00%。
- 宏观 LifeEvent（20,000 群体，Fenwick 整数加权抽样）：E=100/250/500 = 7.9/20.1/39.6 µs/tick（约 79 ns/event；06 份额 0.10 ms 的 7.9%/20.1%/39.6%，BUD-CYC 0.30 ms 的 2.6%/6.7%/13.2%），守恒 OK；全量扫描 0.05 ms/tick（慢 7×）。具名 LifeEvent（2,000 人×24 def×5 考虑项，1/100 错峰）10.1 µs/tick（均值 20 人/tick、最大 32；505 ns/人、21 ns/def）。
- 确定性：双实例 10,000 tick 逐 tick 状态哈希 10000/10000 逐字节一致（末态 `f11f33f158841583`、rolling `408c76caca5b6e61`、链摘要 `5dc313b4a4916c24`）；阶段顺序全程 `[1..8]`；集成世界 257.1 µs/tick（含每 tick 全量哈希 154.6 µs → 步进 ≈102.5 µs/tick，占 4 ms 的 2.6%）；0 浮点/0 HashMap/0 unsafe。
- 结论：4u 0.30 ms 可达但「效用 45+规则 70+JobClaim 157=272 µs」同 tick 达峰 = 峰值 91%/常规 136% → JobClaim 需开放工单门控/错峰；规则成本由候选数决定，4096 条×2000 查询/tick 超预算（须事件驱动/错峰）；时间轮/LifeEvent 余量充足；状态哈希 154.6 µs/次（50 tick 摊销 3.1 µs/tick）。
- `[待验证]`：rayon 分区并行与 4p 同 tick 合计、20k 规则完整 DSL、JobClaim 8 因子评分/匈牙利匹配/门控、8000/20000 具名与 100k 时间轮压力、宏观 LifeEvent 落具名事件/存档、每 tick vs 增量哈希、空闲机复测。


## economy-bench 经济原型（纯 Rust std-only；25 测试全过；3 次中位；prototype/economy-bench/）
- 每 tick（T0+T1+T2-lite+T3-lite，100k tick）：2×200 **0.19 µs**、4×600 **0.50 µs**、8×1200 **1.10 µs**、8×2000 **1.42 µs**（p95 0.6/1.8/3.8/4.8 µs）；40 tick 经济周期 p95 1.1/2.7/8.1/6.8 µs；`bench_price_200x8` **18.39 µs**（0.08 ms 预算的 23%，余量 4.4×；200×16=37.2 µs）。
- 稳态价格（warmup 20k tick）：平均相对基准偏差 38/34/34/32‰、最大 557/459/483/424‰（副产物 Hide ~0.70–0.75× + 专精成本锚 0.75×）、单周期变动最大 1–5‰、前后半均值差 8–11‰（无发散）、缺货 0‰、积压 0–8‰、稳定度 50.5–51.0；贸易 269/776/2487/2814 次（货量 2.6k–53.7k 件）；双实例 10k tick 逐字节一致（bytes 6082–29638），守恒全过。
- 冲击（4×600：歉收 80% 食物 + 前 100 周期 20% 工人在岗）：食物价格 913‰→峰值 6428‰（+103 周期）→487 周期回到 ±5%×5 周期；缺货 101 周期/8516 件；守恒 PASS。
- 结论：D-05 分层可行、成本远低 50 µs/tick；08 §2B 须补 demand 的合意库存项（否则正库存下价格跌至 MIN 并粘住）；Alice 公式无均衡锚 + 锯齿×expm1 凸性 → 原型用 order-up-to-target + 价格弹性/专精成本锚；T2 需本地成本差 > 阈值；价格步长上限决定灾后恢复慢（~487 周期）；副产物不应独立派单。
- `[待验证]`：空闲机复测、多种子/参数敏感性、真实商队在途/关税/Coin/工资、与 wb_data/wb_sim 迁移集成。

## lod-catchup-bench LOD 积分/补结原型（28 单测全过；纯 std；3 次中位；详 `prototype-results-lod.md`）
- 模型：统计群体/聚落 `Group`（64 B：`pop` 整数 + `pop_acc` Q12 余量、`food` Q12、`housing/land_cap/mood`、`last_tick/mode/dirty/revision/迟滞计数/focus`）；`step_active` 参考精算（食物产出−消耗→饥荒死亡 ceil→几何松弛→情绪→到期事件）；`BgState{id,pop_q12,food,mood,last_tick}` 互转；`LODW1` 文本入档 + FNV-1a。
- 闭式 `F_n`：Q32 查表 `(1−r/4096)^n`；`f_n_pop_q12`、`avg_pop_q12_geom`、`apply_f_n`（连续闭式 + 饥荒离散修正 + clamp）；n=1 与精算逐位相等（1000/1000）。关键坑：整数截断死区 `4096/r` 人 → 加 Q12 余量后消失（否则误差 34%+）。
- 误差表（1000 组含 270 组初始超载；`catch_up(0→n)` 周期 8 分段+事件）：n=1 逐位相等；n=8/10 max|Δpop|=0；n=40/100/400/1000 max|Δpop|=1 人、pop_rel max 1.64%（小人口 1 人舍入主导）；max|Δfood| 32/32/104/168/304/1960 Q12（food_rel max 0.008/0.011/0.020/0.028/0.036/0.230%）；agg rel ≤0.0066%；界：|Δpop|≤1（n≤1000）、|Δfood|≤n·8 Q12。折叠 period=40 分段：max|Δfood| 160/656/1888 Q12（n=40/400/1000），仍在界内且快 2.8–4.6×。
- `catch_up` 七步（读背景态→8 tick 积分点+到期事件分段→钳制→写回→dirty→记录→切 Loaded）；`catch_up_exact` P1 回退；zone 四档 `Loaded/Settled/Periphery/Background` + 迟滞 2 热/4 冷/Periphery→Background 8 冷，检查 8 tick 错相，`focus` 为模拟状态不看镜头。
- 观察者一致性（256 组；cold=40/50/100/400，ticks=cycle×30/10）：全部 within_bounds；终态 agg pop ≤0.007%、food ≤0.0001%、max|Δpop|=1 人、max|Δfood|≤56 Q12；逐 tick 最大 agg 偏差 1.71% pop/2.42% food（含 Background 积分滞后 ≤40 tick）；FirstDivergence=None。完整 zone 状态机（warm=300/cold=700，4200 tick）终态与对照组逐位相等；确定性双实例校验和全同。
- 性能（3 次中位，`[原型实测·开发机]` `[原型未迁移]`）：Active 1k/2k = **6.6 / 13.2 µs/tick**（6.6 ns/组）；Background 全量单 tick 扫 20k/200k `F_8` = 320.2 / 3,256.8 µs；错相摊销 period=40：20k **14.9 µs/tick**、200k **194.1 µs/tick**（≈0.19 ms，相位分组前提）；Periphery period=8：20k 93.7 µs/tick、200k 1,490 µs/tick（不可行）；`catch_up` 1,000 组 0→40 = **161.6 µs**（exact 324.6、折叠 67.0）、0→400 = **1,078.3 µs**（折叠 230.0）；迟滞切换 burst=1: 0 vs 1,249,500；burst=2: 0 vs 937,500；burst=4: 311,000 vs 625,500（0.50×）；burst=8: 233,500 vs 313,500（0.75×）。
- 结论：13 §4.3 应写明 Q12 人口余量 + Q32 LUT + n=1 逐位形式；误差界/一致性实测支持 D-02 等价门禁方向；建议 Background catch_up 允许 period=40 折叠分段（4.6×）；200k 抽象人口走 Background 40 tick + 相位分组（0.19 ms/tick），Periphery 仅远区具名聚落；迟滞「进 2 退 4」成立但冷信号 <32 tick 不降档。
- 未覆盖：INT-01…05/08、多组迁移/商队、EventLog 逐事件等价与事件率 ≤1‰、20,000 tick 长跑、真实 wb_world 块/存档/相机无关、空闲机复测。


## worldgen-bench 世界生成原型（EV-P36+ 待登记；26 单测全过；3 次运行×3 重复跨 run 中位）
- 17 步管线（步骤 0–16 + prewarm + validate/repair；`StageSeeds[0..15]`；16 B 热层 SoA + `TerrainBase` 布局断言；std-only 128-bit 哈希替代 blake3）。总耗时 1T：512²/1024²/2048² = **128.8 / 526.6 / 2160.4 ms**；8T = **60.4 / 234.3 / 941.3 ms**（预算 60/300/1200 与 25/100/450 → 1.76–2.42×；`[波动]` 并发负载下 2048² 1T 2045–2992 ms）。
- 步骤占比（1024² 1T）：detail 118.7（23%）> moist 75.9（15%）> biome 70.4（14%）> flood 58.0（11%，串行）> flux 57.5（11%）> resource 24.2 > climate 21.8 > rivers 19.2 > erosion 14.0 > write/hash 11.5 ≈ sites 11.3 > transition 9.4 > coast 8.7 > mask 3.9 > fresh 1.5。8T 下串行段（flood 57.4+rivers 20+erosion 13.8+write 11.5+sites 11+coast 7.9 ≈122 ms）已超 100 ms 预算 → 须桶队列 flood / 并行 erosion / sites 可选，或按实测上调预算（~550/250 ms）。
- 内存（逻辑缓冲核算）：热层 4/16/64 MiB（16 B/格）；生成期临时峰值 4.75/19.0/76.0 MiB（19 B/格 ≤20 预算）；粗格气候 0.14/0.56/0.56 MiB；稳态 5.14/20.56/80.56 MiB；峰值合计 8.89/35.56/140.56 MiB。
- 确定性/不变量：同种子双实例 12 列+shadow+soil+world_hash 全等；1T==8T；10 固定种子（含 135/136/3271）10 项不变量 0 违规；陆地占比 4 style 均在目标 ±3‰；17 回归种子跑通并出 `content_hash`（512² Continent 135 `cc465ccd…`；1024² Watershed 3271 `e472e83b…`；2048² Continent 8191 `24c7fff8…`）。
- rehydro_full（1024² 3271，39 格河谷横断面 +80 dm）：ponds 10820→11486、lakes 7649→6924、恢复后逐字节相等；244/232/374 ms（超 R-WG ≤60 ms 预算 4–6×，未并行）。
- 缺口（12 条，见 `prototype-results-worldgen.md` §5 与 INBOX）：① 洪泛父节点 `out` 作流向在平地退化（河道 11%→4.9% 用 `(spill,rank)` 最陡下降修正）；② 展宽缺宽度类+可成环（946 格违规）；③ `rock==0` 海格 water=0（2652 违规）；④ 陆地占比 406→518‰ 需 step 2 全分辨率校正；⑤ step 9/11 循环依赖（dist_coast / FRESH 谓词）；⑥ `sweep_line` 8 格收敛不可靠且无 `(vapor,prev)` 初值；⑦ `RiverClass` 量化错配（T=453 时 8% 河格判 None；T-WG-06 示例与 R0 公式矛盾）；⑧ 矿脉 23% 陆地不稀疏；⑨ Atoll 参数不可达/闭合环巨型湖；⑩ `season_amp u8` 装不下 1000‰；⑪ 预算低估噪声步骤；⑫ plateau+alpine 占陆地 ~32%（未调参）。
- `[待验证]`：空闲机复测；降本方案（粗格/低阶噪声、桶队列、并行 erosion）实测；迁移 `wb_world`（blake3 32 B / ChunkHot）等价性与跨平台；目视质量（雪线 60–80%、河网、生境比例）；步骤 4/道路/湖水位/局部 rehydro/粗格气候容差。

## artqa-pipeline 美术生成/质检/图集原型（Node 24 零 npm 依赖；53 测试全过；3 次中位；`prototype/artqa-pipeline/`；`[原型实测·开发机]` `[原型未迁移]`）
- 范围：`artgen`（确定性程序化占位：16×16 瓦片 8 地形×4 变体=32 + 32×32 生物 4 种×4 向×3 动画×4 帧=192 + 32×32 图标 8 = 232 帧；`spec_hash` 幂等、raw 追加式 take、`rejected/`、prompt 禁词/尺寸/商业游戏名 + 预算门）、`artqa`（Q1–Q17 硬/警分级 + 指标/报告；17 个坏夹具全部检出）、`pack_atlas`（skyline/shelf、多页 POT、gutter/border 2、禁旋转/裁剪、`atlas.json`+`atlas.ron`+`art.lock.json`、逐帧 roundtrip、low 16/medium 64/high 128 MiB 预算）、`ci_demo`（6/6 门禁：clean=0、坏帧/漏图/lint+超预算=1）。
- 4,060 帧（25 §9.1 合成规模：40×34@32×32 + 80×18@16×12 + 180×7@16×16；1.99 M px / cell 2.34 M px）：生成 **68.9 ms**、PNG 编码 **190.2 ms**（合计 0.64 MiB）、artqa in-mem **107.4 ms**（0/0）、skyline@2048 **87.0 ms** + roundtrip validate 28.6 ms；端到端 **471.0 ms**；RSS 278.6 MiB；内容哈希 3 次一致（`sha256:3c01c471…c2c7`）。
- 打包：**2048² 1 页利用率 47.5%**（16 MiB）；**1024² 3 页均值 63.3%/峰值 87.9%**（12 MiB ≤ low 16）；4096² 1 页 11.9%（64 MiB）→ 25 章「≈1.5–2.5 页 2048²」对本合成 4,060 帧偏保守，4096² 低效支持 Q-25-01 倾向；skyline≈shelf（规整同尺寸负载）。
- 文件级 CI（300 帧）：gen 12.1 + png 23.2 + write 211.6 + artqa 138.0 + pack 9.9 + validate 1.9 = **446.6 ms**（写小文件占主）；`make art-check <30 s` 在检查/打包侧余量 >50×。
- 发现：Q7 接缝比在 16×16 上噪声大（周期噪声 4/32 瓦片 1.20–1.48，外圈 1px 归底后恒 0）；Q11 应按像素加权（paletteShared ≥0.75 且 foreignPixelRatio ≤0.15）；Q14 重复帧应限同 `(group,anim,dir)`；`w` 方向用 `flip_of`（像素==hflip(e)）零告警、`--no-w` 严格报 48 错；Q17 仅 manifest↔文件（注册表三向覆盖待 RON 解析）；Q6 5% 对 16×12 偏紧；Windows E: 盘 `fs.rmSync({recursive})` 静默失效（改手动 unlink/rmdir）。
- `[待验证]`：真实像素美术/变体/T0 16×24/trim/法线下的 4,060 帧页数与利用率；迁移 Rust `wb_render`/`pack_atlas` 与 Aseprite json-hash、`ArtAssetRecord`/AI 比例、注册表三向覆盖、icon_check、截图回归；CIEDE2000；索引色 PNG/oxipng；空闲机复测。

## render-demo 扩展验证（B5/B8/B9/B10/B11/B12 + U24/M-10 缩放；2026-12-17 晚；详 `prototype-results-render-ext.md` 与 `prototype/render-demo/README.md` §10）
- 构建：新增 4 模块+1 WGSL，增量 release 重建 5.9 s，exe 7.60 MiB；7 单测 + 9/9 扩展自测 PASS；未再触发 LLVM OOM；3 次运行中位（32 并发负载下 CPU 分段约旧基准 1.5–2×）。
- B5 48 B `WbInstance`（pos/size/uv/palette/page+flags/key，`size_of==48`）：20k 单批 5 draws GPU 合计 P95 **0.188 ms**、串行 P50/P95/P99 1.31/2.24/4.58 ms；20k 按 4096 拆批 9 draws 0.200/1.55 ms；50k 单批 0.415 ms/3.38 ms（拆批 17 draws 0.390/2.88）；与旧 48 B 管线 0/921,600 像素差；拆批=单批逐像素一致。发现：10 章 R1 §3.4 片段实为 52 B；旧原型 flags 未接线（flip 实为 id&1）。
- B8 640×360→1280×720 完整场景（20k 精灵+3 层瓦片+法线光照+雨/雾/Bayer 抖动/水面+UI 120 标签，12 draws）：GPU 合计 P95 **0.281 ms**、串行 P50/P95 **1.49/2.03 ms**（P99 12.1 ms 为共享负载尖峰）、余量 8×/59×；5k：0.139/1.07 ms；同 GPU DX12 0.312/2.35 ms；WARP 软适配器 381/410 ms（单列不达标）；**集显 `[未能验证]`**（无 IntegratedGpu 适配器）。
- B9 代码生成位图字体（5×7，8/16 px 单页 256×192=196,608 B=0.188 MiB，原创 CC0）500 标签：6,563 实例/2 UI draws；UI 构建+提交 P95 **0.426 ms ≤1 ms PASS**、GPU UI 0.025 ms、串行 P50 0.487 ms；对照 11 章 UI≤1 ms/字体图集≤4 张达标；真实 CJK 字体 `[待验证]`。
- B10 容差：同 GPU 同后端 3 次独立进程 PNG md5 全同（0 差异）；比较器 `tolerance` 实现通道差/MAD/ΔE76（默认 ratio≤0.5%、MAD≤2、maxΔE≤4）自测 PASS；Vulkan vs DX12 基础+光照 0 差异、含 FX 1.21% 像素超 ±2（maxCh 74、MAD 0.332、maxΔE 31.9）；WARP 基础 maxCh 1、含 FX 6.95%（MAD 2.71）→ 容差目录按 (GPU, 后端, 驱动) 三维、FX 阶段单列、软渲染单列；跨厂商硬件 `[未能验证]`。
- B11 单 pass 法线光照（albedo+法线图+环境+太阳方向光+2 点光）：光照 pass P95 0.009 ms、MRT 场景 +0.11 ms、GPU 合计 0.170→0.289 ms（+0.119 ms）；点光区亮度比 1.31；纹理合计 14.72 MiB ≤128 MiB、单 pass ✓；无阴影/HDR `[待验证]`。
- B12 1 个全屏 FX pass（4×4 Bayer 抖动+水面扭曲+雨丝+雾）0.009–0.010 ms、合计 +0.011 ms；风摆顶点位移 ≈0；显示时钟+hash 派生 RNG（对齐 pixelfx FxAct 仅表现层）。
- U24/M-10 缩放阶梯（4096×4096 世界像素/256² 格，20k 精灵，逐帧 AABB 剔除）：0.25×–8× 全档 RT GPU 合计 P95 ≤0.12 ms、串行 P50 0.54–0.93 ms/P95 ≤1.5 ms；4× 近景仅 **19 精灵/84 瓦片/206 三角形**可见；RT640×2 广视角比 native1280 快 ~8×；锚点不吸附漂移 3.1e-5 世界像素、吸附 ≤1.07 虚拟像素；相机更新 4 ns；整数档 1/2/3/4/6/8 严格像素对齐、非整数档 0.25/0.5/0.75/1.5 最近邻宽窄交替（建议离散档+滞回）；线性剔除 0.25–0.61 ms（生产改块索引）；4096² 地图渲染层 `[推算]` 可行，需 32×32 块可见集索引+脏块重建。
- 回写：10 §3.4 48 B 字段表与单批 4096 拆批、10 §5.2 光照、10 §5.7/§9.4 FX 与截图门禁、11 §6/§9 字体 UI、14 §7.2 容差三档、26 种子测试建议。

## net-loopback-bench 锁步/失步/重连原型（42 测试全过；纯 std；3 次中位；详 `prototype-results-net.md`）
- 微基准：`world_hash` **2.28 µs** / `parts_hash` 2.26 µs（1024 格+64 单位；2,161 单位时 40.6 µs）；`CommandBatch` 1/4/16 cmd = 110/226/690 B，encode 0.15/0.32/0.95 µs、decode 0.16/0.35/1.11 µs；Intent 65 B、IntentAck 55 B、HashReport 127 B、Invalidate 47 B、WBN1 开销 30 B；快照 2,258 B（encode 2.84/decode 3.94 µs）。
- 锁步：4 peer × 10,000 tick 密集（6,090 命令，latency 0，D=2，H=50）= **328.0 ms**、**6.29 帧/tick、354.6 B/tick**（数据 3.15 帧/326.2 B，ack 占近半帧数）、峰值 22 帧/1,449 B、10.33 帧/582 B 每命令；host 788 KB/peer 133 KB（2,161 单位）。2/3/4 peer × 10k（每 10 tick/客户端）= 52.9/110.6/189.7 ms、0.70/1.80/3.30 帧/tick、36.4/99.1/188.1 B/tick。无输入 2 peer：0.08 帧/5.84 B 每 tick。延迟 2+抖动 1（D=4）、延迟 5+抖动 1（D=7）均一致。
- 丢包：2% 丢包（latency 1、jitter 1、RTO 5、D=12）= 333.6 ms、重传 1,226（2.009%）、重复丢弃 609、**重同步 0**、一致；RTO 扫描（0% 丢包，L=2/J=1）：RTO 4/5/6/7 → 重传 2,436/763/0/0 → **RTO 须 > 最大 RTT 2×(L+J)**；`D ≥ k×RTO + L + J`。
- 失步→Resync：tamper(peer2,Cell)@3003 → 检出 tick **3050**（延迟 47 tick，`diff_parts=["terrain"]`）；快照 tick 3051、5,552 B、11 块（512 B/块、2 块/tick）；Ack 延迟 **7 tick**；epoch=1；peer1/3 0 mismatch；一致；host/peer `.wbd` 13,345/13,376 B。篡改单位能量 → `diff_parts=["roster"]`（tick 250）。t13 慢速快照（128 B/块、1 块/tick）期间每 5 tick 命令流入 → 缓冲重放 seq 连续、不重不漏。
- 重连/中途加入：3 peer 起步，Join(3)@1200 → 3,194 B/7 块/Ack 5 tick；Disconnect(2)@2000、Reconnect(2)@2300 → 4,274 B/9 块/Ack 6 tick；其他端 0 mismatch；一致（36.2 ms/5000 tick）。
- 时间控制/协议：暂停+10/20/5 倍速 vs 1× → 哈希与命令日志逐字节相同；非排序者 `SetSpeed/SetPaused` → `NotSequencer`；同 tick 多客户端按 `(issuer_rank, client_seq, kind_tag)` 全序；重复 `client_seq`×3 → 1 条命令；旧 epoch 意图/批次被拒/丢弃；seq 缺口/迟到 → `Desynced`+`.wbd`+`ResyncRequest`；D=0 联网带输入必检测失步（D=0 仅 solo/无输入）；solo D=0 与直接 `step_world` 等价。
- 确定性：双实例（丢包+抖动）指纹 `5089f9b19007b5e684a2544d0dbc6499` 三次进程相同、2,685 条投递逐字节一致、命令日志/校验点日志一致。
- 结论/回写：① 23 §7.3 伪代码应在**赋值 tick** 广播 `CommandBatch`（非 `commit_tick` 当刻），并写明 `D ≥ 单向延迟+抖动`；② RTO 与 D 耦合规则补入 23 §2.4/§2.5；③ epoch bump 时已同步端保留在途命令（或全端 `effective_tick` 屏障）；④ `H=50` 全图哈希在 1024²（save-bench 23.2 ms）不可行 → 50 tick 轻量/分块/`PartsHash`、400 tick 全图；⑤ 1024² 快照 8–13 MiB 在 2×48 KiB/tick（0.96 MiB/s）需 8–14 s，与 MP-T04 <10 s 冲突 → 快照 lane 改字节预算/流控并重估 8 MiB 上限；⑥ I-NET-7 重放丢弃条件写 `commit_tick < snap.tick`（刻开始世界时钟）。
- `[待验证]`：生产规模快照/重连时长；真实 QUIC/TCP RTT 与 D 自适应；content_hash 握手/限速/Mod/主机迁移/`pause_on_desync`；50,000 条缓冲上限真实触发；多线程归属与 `encode_snapshot` 5 ms 阈值；空闲机复测。


## ecosystem-bench 生态/演化原型（std-only；38 测试全过=14 单测+24 集成；3 次中位；`prototype/ecosystem-bench/`；详见 `prototype-results-ecosystem.md`）
- 稳定性 `[原型实测·开发机]` `[原型未迁移]`：256²/32 种 100 年 28/28 物种全程存活、0 全球灭绝（食草 7,830 rel_amp 0.06/周期 39y、捕食 150、杂食 867、分解者 6,196；植被 66.7/255、覆盖 44.6%、树 50.7；局部灭绝 2,364/再定居 1,958）；仅草食 12/12、食草 18,411（2.35×）、覆盖 37.2%；Auto-Evo 开启 9 事件 43 新种/33 淘汰（基础 28 种仍存活）；异种子 3271 28/28（食草 11,203、捕食 263）；512² 50 年 28/28（食草 31,961、捕食 611、485 µs/tick）；`pred_scale` 0.5×–2.0× 均 28/28，0× 丢 1 种且食草 18,144（过牧）。
- 性能 `[原型实测·开发机]` `[原型未迁移]`：每 tick 平均（P95）256²/24 = 69.9(83.9) / 88.4(118.1) / 122.9(115.6) / 120.3(102.5) µs（herb_only/full/full_pft/full_pft_evo）；256²/64 = 79.1/97.8/153.8/156.8 µs；512²/24 = 295/325/462/457 µs；512²/64 = 309/403/590/573 µs（full_pft P99 6.4 ms = 月度慢层 tick）；NPP 单次 0.147/0.595 ms（256²/512²）；月度慢层 1.25/4.78 ms；整图 ECOLOGY 0.062–0.677 ms（摊 15.6–168.5 µs/tick）；整图 VEGETATION 0.29–1.30 ms（摊 29–130 µs/tick）；Auto-Evo 单次 0.06–0.09 ms（摊 0.02 µs/tick）。
- 确定性：双实例 10,000 tick（256²/32）每 1000 tick 逐字节一致 10/10，末态哈希 `0x15661ac547c4552a`（1,218,551 B），三次进程相同；Auto-Evo 关时 0 事件/0 状态写入，与「开启但周期极大」`eco_state_bytes` 逐字节一致；模拟内 0 浮点/0 HashMap/0 unsafe。
- 结论：采食/捕食须 Holling II（`pool/(pool+12·demand)`；`enc/(enc+demand)`，attack_q10 30–42），再生须密度因子 `veg/veg_cap`，增长率按年校准（repro 6–24/1024 每 4 tick），捕食者初始播种 K 的 ~10% 且仅核心区，分解者共享池，迁移以整只为单位；1024² 外推 full_pft ≈1.8–2.5 ms/tick 远超 STG-7 0.30 ms（无生态子预算）→ 须活跃块 LOD/切片或单列预算（建议 ≤0.9–1.0 ms/tick@1024²/32），月度慢层 4.8 ms@512²（≈18 ms@1024²）尖峰须切片/后台 Job，NPP 1024² 外推 ≈2.4 ms 略超 ≤2 ms；周期被空间平均强阻尼（幅度 0.05–0.09）；边界测试暴露 i16 区域温度累加溢出（须 i32/u32）。
- `[待验证]`：64×64 ECO_BLOCK + 5 只灭绝阈值的面积换算、300–500 物种 + 05 逐个体 LOD 混合、04 §5.4 完整 NPP（8 类觅食产出/海洋）、Thrive 式生态位树/递归 ≤3 代/ExternalEffect、可观赏 LV 周期机制、INTEGRATE 等价与成本、空闲机复测。


## multiscale-pyramid 多尺度摘要/缩放原型（33 单测全过；纯 std；3 次中位；详 `prototype-results-multiscale.md`）
- 范围：I-04 裁决（部分采纳路线 D′）与 `ext-research-multiscale-world-zoom.md`（MS-01…37）最小验证：`World`（16 B/格，256²/512²/1024²，SplitMix64 确定性生成，`truth_rect`）；`SummaryPyramid`（L1=32×32、L2=4×4 块=128 格、L3=512 格…top=1×1；40 B `Summary`，可加性守恒误差 0，`rev` 内容变化才递增，`rebuild_full` 幂等，`rebuild_dirty(budget)` 懒重算）；`ZoomLadder`（Q16.16 定点 ppc/相机、像素中心最近邻、`select_level` 对数最近平局取更细、`apply_zoom` 锚点保持、`band_for`）；小地图（金字塔摘要点采样 vs 直接面积平均）；`DetailProvider`/`ChunkDelta`（`hash2(seed,gen_version,content_hash,x,y)` 占位、`CD1\0` 稀疏 delta）；`CatchUpBatcher`（L3=512² 宏观态望远镜式整数分配到格，守恒误差 0，分帧==一次性）。
- 实测（`[原型实测·开发机]` `[原型未迁移]`；3 run 中位）：全量重建 256²/512²/1024² = **0.085 / 0.370 / 1.542 ms**（≈1.3–2.2 ns/格；1024² 摘要 43.7 KiB + dirty 1,093 B = 44,813 B，1,093 节点）；dirty 单块（改 1 格→L1..L4 4 节点）**2.7 µs**（p95 3.3–3.6 µs；dirty==full）；小地图 128×72 **28.2 µs** vs 直接扫全图 2,915 µs（**103.4×**）、320×180 **284.6 µs**（安静 min 177.2 µs）vs 4,772 µs（**16.8× / 安静 26.9×**），≈3 ns/px；ZoomLadder 选级 `1.0→L0/Far、0.5/0.25→L1/Overview、1/64→L1（平局）、1/128→L2`；20k 块/帧 **Overview 162.1 µs / cell 113.3 µs / Near 114.8 µs**（5.7–8.1 ns/query），整帧 640×360 概览采样 2,018.7 µs（上界），锚点漂移 **0 Q16 单位**、`apply_zoom` 3.0 ns；CatchUp 1024² 一次性 4.775 ms（4.6 ns/格）、分帧 4096/8192/16384 格/tick = **38.5 / 61.1 / 161.8 µs/tick**（256/128/64 tick；分帧==一次性、守恒误差 0；plan 构建 4.17 ms），256² 1 块/tick 4.6 µs/tick；Detail 1,024 块 ≈2.1–3.9 ms（≈2–4 µs/块），`gen_hash==view_hash`，delta 134 fields→830 B 往返通过；确定性指纹 pipeline256 `d3f6311fd32de10b`、world1024 `aa40b33e0c6f82a6`、金字塔 `68d5a3927b7ae7fd`、小地图 `c06fbc1b08391f8b`、detail `4b98b771ce883002`、补结 `f7d4f4bc429eee7b` 跨 run 一致。
- 4096² `[推算]`：热层 256 MiB + 暖 32 MiB + 摘要 682.7 KiB（17,477 节点）；全量重建 ≈25 ms、dirty 2.7 µs（常数）、小地图/Zoom 常数、catch-up 一次性 ≈76 ms（禁单帧）、分帧 61.1 µs/tick × 2,048 tick、Detail 全物化 ≈62 ms、全图 hash ≈0.37 s、8T 生成 ≈3.8 s；建议 go/no-go：8T 生成 ≤5 s、全图 hash ≤0.5 s（400 tick/分片）、稳态 RSS ≤1.5 GiB、摘要重建 ≤50 ms、catch-up 分帧 ≈0.06–0.1 ms/tick、单步 P95 ≤8 ms。
- 结论/回写：① 10 §4 `ZoomLadder` 选级/锚点/像素中心规则可直接采用（锚点漂移 0 可做到，门限 ≤1 虚拟像素）；② 10/11 章摘要金字塔（L1=32×32…）与 11 章小地图消费 `SummaryPyramid`（区分摘要点采样 vs 面积平均）；③ 13 章 `CatchUpBatcher` 固定配额分帧 + `CatchingUp`/`deferred_catchup`，与 lod-catchup（14.9/194.1 µs/tick、误差 ≤1.64%）结论一致（本原型守恒误差 0）；④ 12 章 `DetailProvider`/`ChunkDelta` 的 `gen_hash` 只覆盖纯生成基线、delta 单独落盘；⑤ 14/26 章测试族最小清单（33 项映射）；⑥ 4096² 门控阈值见上。
- `[待验证]`：未接真实 `wb_world`/`wb_render`/`wb_sim`（`world_hash`/`StateHash@50`/Bevy/wgpu/`T-PF-04`/`SimMode` 滞回）；`CatchUpBatcher` 不含积分误差与 `CatchingUp` 状态机；未实现 log2 输入平滑/Linear 过渡/整数吸附/滞回带；`mode_*` 为子摘要加权众数非全局精确众数；非整除/非方形地图未测；4096² 全为线性外推；空闲机复测。


## time-machine-branch 世界时间机器/If-分支原型（I-06 P1 门控；29 集成测试全过；纯 std；3 次中位；详 `prototype-results-timemachine.md`）
- 范围：P0（WTS1 快照/每 tick `state_hash`/关键帧/事件书签索引/scrub/`replay_all`/`first_divergence_tick`） + P1（`branch_world_from_base` 身份派生、基线等价 `base_state_hash`、方案 A 全量 / **B 稀疏 delta** / B-cow 块级 COW、冷/暖恢复、`diff_worlds`、10/100 分支存储、10M tick 外推）；1024²×16 平面 + 10,000 实体 + 10,000 tick 玩具模拟、kf/100、tick 1600 陨石。
- 快照/回放/scrub `[原型实测·开发机]` `[原型未迁移]`：快照 5,228,530 B（4.99 MiB，RLE 3.21×），编码 **51.16 ms** / 读取 **19.94 ms**，`world_hash` 33.91 ms，`base_state_hash` 36.82 ms，`state_hash` 0.45 µs；回放 10k tick **4,982.7 ms**（0.492 ms/tick，0 mismatch，末态 `85092ceb…e3ca` 三次一致）；scrub(kf=100, 12 偏移) 平均 **30.74 ms** / 最坏 **56.76 ms**（load 均 16.87 ms + step 0.339 ms/tick）；scrub@9999 51.21 ms；512²/kf=40 均 5.26 ms / 最坏 7.25 ms（快照 1.23 MiB）；事件/书签查询 0.01–0.02 µs。
- 分支（tick 1200 → 2000，+200 tick 无陨石）：A 全量创建 **55.47 ms**、5,228,676 B（100.003%）、恢复 12.68 ms；**B 稀疏 delta 创建 0.0105 ms（物化 clone 3.58 ms）、分叉 294 B（0.00562%）→ +200 tick 706,708 B（13.516%；19,402 格 + 10,117 实体 upsert + 288 事件 + 53 命令）、恢复冷 19.42 ms / 暖 8.78 ms**；COW 创建 0.003 ms / 306 B → +200 tick 17,152,423 B（**328.05%**，256/256 块 × 64 KiB raw）、恢复 17.22 ms。
- 多分支/diff：10 分支×200t：A 49.9 MiB / 稀疏 **4.31 MiB（8.63%）** / COW 163.5 MiB（327.9%）；100 分支×20t：A 外推 498.6 MiB / 稀疏 **35.3 MiB（7.085%）** / COW 1,384.4 MiB；稀疏恢复 10/100 分支均 21.22/19.01 ms；diff 主线 vs 无陨石@2000 **40.69 ms**（pop 10006→10008、地形 441 格、事件 289 vs 288、common 142、首差异事件 1600、首差异格 512512），分支间 diff 34.44 ms；首分歧 tick **1601**（同命令 -1）；确定性命中（`branch_determinism_ok=1`、同命令 `base_state_hash` 等、隔离=1、恢复=1）。
- 10M tick 外推：命令 10.0 MiB、StateHash@50 采样 7.6 MiB、事件 110 MiB、kf/100 全量 = 0.5 TiB；64 MiB 预算仅 12 锚点 → 旧间距 833k tick，最坏 seek 玩具 282.5 s / 生产 2.32 ms 步长 1,933 s；近窗口 400 tick seek 玩具 135.6 ms / 生产 928 ms。
- **门控结论：GO**（`verdict.md:13` 阈值：增量 <50% 全量、恢复 ≤200 ms）：分叉 0.00562% / +200t 13.52% / 10 分支 8.63% / 100 分支 7.085%，恢复冷 19.42 ms（最坏 run 49.35）→ **PASS**；**块级 COW 328% → NO-GO**（弥散写）。
- 回写：12 章新增 `base_state_hash`（排除身份）作为分支基线/对比口径、`world_hash` 含身份不可跨分支比较；分支存档 = 关键帧引用 + meta + 稀疏 delta（禁止块级 COW）；稀疏 delta ~3.5 KB/tick，≈700 tick 触及 50% → 须在 >25% 时再锚定分支关键帧链；kf cadence 必须按预算自适应；`FirstDivergence` = 命令后 T+1；tick 0 书签边界语义。
- `[待验证]`：生产 zstd 快照（6–8 MiB）下 sparse/full 比例、2048²/100k 时延、delta 再锚定/压缩、分支容器/TOC/配额、10 万事件因果查询（P2）、空闲机复测（3 run 计时 ≈2× 波动）。

## creature-interaction-lab 多生物交互/逻辑测试原型（Node 24 零 npm 依赖；33 结构测试全过；3 次中位；`prototype/creature-interaction-lab/`；`[原型实测·开发机]` `[原型未迁移]`）
- 数据：真实包 `i6-content/content`（batch1 41 物种 + 96 规则 + 8 模板 + 16 商品 + 41 谱系）并入已落盘 `content-batch2/content/creatures/batch2`（+60）→ **101 物种 / 104 规则 / 170 文件 / 0 解析失败 / content_hash b46c4bfd…**；最小 RON 子集解析器含样例回退（`creatures.sample.ron` 62 + `rules.sample.ron` 96，`mode=sample-fallback` 0 解析失败）；规则引用 13 类 registry 符号 **0 未登记**。
- 断言：**6867 条**（creature 5050 = 101×50；rule 1760；global 57）**6784 通过 / 83 失败**（44 error + 39 warn），hash 82fe60d6 3 次一致。error 44 = diet→prey_of 未回填 31 物种（batch2 的 31 个捕食者吃 17 物种，59 处）+ predator/carnivore 无 Prey 10（bat/skeleton/wraith/5 元素/phoenix/imp，Mana/Blood/Detritus/Carrion 食性）+ hare/jerboa `herd_min=2 > group_size=(1,1)` 2 + global diet_prey_of 1。warn 39 = `social.leader=true` 但无 `"leader"` tag 58（r21/r27/r34 静态死）+ 静态死规则 8（r16/r19 parent、r21/r34 leader、r27、r52 cleaner_fish、r53/r54 parasite/host 均无物种带 tag）+ batch2 60 物种无谱系（lineage=41）+ 14 个新 Hero 缺 state_table/aura + 6 物种 base_state swim/soar 未入 registry + drops.bones 无 item 登记 + 显式 relations 通道缺失等。
- 关系矩阵：N=101，5050 无序对，**非中立 2304（45.6%）**（有序 3044/10100），多关系 187 对；捕食 131（=食物网边，交叉一致）/ 竞争 538 / 恐惧 1691 / 领地 59 / 驯化 48 / 共生 30 / 寄生 0；孤立：无天敌 69、无猎物 50、无敌对 0、完全孤立 0；推导↔显式冲突 0（无显式 relations 字段；`prey_of` 互推冲突 59）。
- 食物网：131 边、**0 环/0 自食**、最大营养级 4（L1 50/L2 26/L3 23/L4 2 = jiao/leviathan）、生产者根 50、noRoot 0、食物网孤立 28（元素/神祇/mammoth/giant_ape/bee/locust/panda 等 eat 非动物资源且未被 Prey 指名）；瓶颈：person 是 7 个捕食者的唯一猎物、hare 2；中心性 TOP person 1086 / hare 744 / fish 629。
- 性能（3 次中位，i7-12700H/Node 24.11.1）：加载解析 **92.6 ms**（170 文件冷 IO）、索引 13.9 ms、关系全量 N=101 **14.4 ms（2.86 µs/无序对；单对 1.24 µs）**、规则匹配 1k 查询 **0.36 µs/query**（0.63 µs 冷；候选/查询 6.2、命中 1.83）→ 500 事件/tick 折算 **0.18 ms/tick**（对照 20 章 `[设计估算]` 0.35–0.7 ms/tick 与 content-schema 44.6 µs/query；规模/查询集不同不可直接对比，只作真实内容规模下界）、断言 29.2 ms、食物网 6.8 ms、heap 54.8 MiB / RSS 188.1 MiB。
- 建议：`wb_data::validate` 把 diet⇔prey_of 互推（CN-L2-03/INV-C03）设 error 阻断；生成器按 `social.leader` 补 `"leader"` tag（或规则改字段原子）；20 章 §4.2 明示 V1 无显式 relations 或补 schema `relations: Vec<RelRow>`；把 `checks.mjs` 50 条/物种断言移植为 `wb_data --lint`；`biome_fauna` 把 `Prey("tag:large_prey")` 等 tag 目标纳入食物网；batch3 补 parent/cleaner_fish/parasite/host 物种或改 tag 口径。
- `[待验证]`：Rust `wb_data` 同断言 golden 对照；batch2 修数据后归零；300 物种全量关系/食物网/bench；20k 规则展开后 CN-PERF-01/02；运行时 tag（parent）静态分析豁免；空闲机复测。
