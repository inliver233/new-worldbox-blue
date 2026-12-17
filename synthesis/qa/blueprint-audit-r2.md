# 蓝图审校基线报告（R1 / blueprint-audit-r1）

> 工具：`workspace/scripts/audit_blueprint.mjs` v1.0.0（零 npm 依赖）｜生成时间：2026-12-17T11:26:50.650Z｜范围：all
> 草案目录：`从零开始的全新worldbox文档大全（也是最初的草案）/`｜工作根：`E:\新worldbox项目调查\参考项目`
> 阶段状态：blueprint.status=`phase2_research_in_progress`；R1_per_chapter_fusion=`in_progress`；blueprint.json 中 baseline_v0 章节数：19；本次快照实际带 R1 头信息的章节：24（v0 形态 2）；波 1：01(done)、02(done)、12(done)、13(done)、15(done)、17(done)
> 检查项（11 组）：file_inventory、header_block、skeleton_sections、word_count、evidence_stamps、not_found_as_fact、anchors、terms_forbidden、cross_refs、cgap_coverage、markdown_links

## 0. R1 尚未全部完成时的预期状态

- 当前 blueprint.json 的阶段为 `R1_per_chapter_fusion=in_progress`，R1 各波次正在并发改写草案（波 1：01/02/12/13/15/17；其余波次的章节也可能已开始落盘）；部分子进程按“先落盘骨架再回填”工作，审校快照时可能读到尚未写完的中间稿；19–27 新增章节尚未创建（文件缺失属预期）。
- 本次快照：24 章已带 R1 头信息块、2 章仍为 v0 形态；缺失新增章 2 份。v0 草案没有 R1 头信息块、四节统一骨架（调研依据/决策记录/验收与测试/开放问题）、`[依据: …]` 锚点、六档数字戳与 C/GAP 编号引用，因此结构/字数/无戳数字/锚点/C-GAP 等项大面积 FAIL 是**预期基线快照**，不是最终门禁结论。
- 本报告用于冻结 R1 前基线并验证脚本本身；R1 全部完成（波 5 收口）后重跑同一命令，PASS/FAIL 才具门禁意义；建议届时以 `--strict` 全量运行并要求 0 error。
- 波 1 章（01/02/12/13/15/17）若在审校时已改为 R1 稿，其部分指标可能已转好；缺 19–27 导致的跨章引用失败（`target_planned_chapter_missing`）在新增章落盘前属预期。

## 1. 摘要表

| doc | words/下限 | 头信息 | 骨架 | 无戳数字 | 锚点/失效 | C/GAP 覆盖 | 错误/警告 |
|---|---:|---|---|---:|---:|---:|---|
| 00 | 3274/5000 ! | 0/5 noR1 | 1/5 | 15 | 0/0 | 0/12 | 19E/3W |
| 01 | 11293/4000 | OK | OK | 18 | 1/0 | 7/7 | 0E/3W |
| 02 | 16237/5000 | OK | OK | 107 | 0/0 | 6/6 | 0E/14W |
| 03 | 16820/6500 | OK | OK | 179 | 46/3 | 7/7 | 3E/15W |
| 04 | 18866/6500 | OK | OK | 96 | 15/0 | 9/9 | 0E/16W |
| 05 | 16421/6000 | OK | OK | 236 | 45/0 | 8/8 | 0E/7W |
| 06 | 17860/5500 | OK | OK | 174 | 66/0 | 8/8 | 0E/5W |
| 07 | 10823/5000 | OK | OK | 42 | 36/1 | 5/5 | 1E/1W |
| 08 | 17539/7000 | OK | OK | 110 | 39/9 | 10/10 | 9E/20W |
| 09 | 15944/4000 | OK | OK | 155 | 72/0 | 4/4 | 0E/3W |
| 10 | 26614/6000 | OK | OK | 541 | 3/0 | 7/7 | 0E/6W |
| 11 | 15571/4000 | OK | OK | 217 | 46/4 | 7/7 | 4E/2W |
| 12 | 13847/5500 | OK | OK | 142 | 53/0 | 7/7 | 0E/20W |
| 13 | 19095/5000 | OK | OK | 425 | 21/0 | 8/8 | 0E/16W |
| 14 | 19922/5000 | OK | OK | 203 | 14/0 | 5/5 | 1E/6W |
| 15 | 31477/8000 | OK | OK | 69 | 460/5 | 7/7 | 5E/34W |
| 16 | 23646/5000 | OK | OK | 213 | 7/0 | 8/8 | 1E/7W |
| 17 | 13366/3500 | OK | OK | 115 | 7/0 | 3/3 | 0E/9W |
| 18 | 1139/2000 ! | 0/5 noR1 | 0/5 | 2 | 0/0 | 0/2 | 11E/2W |
| 19 | 18017/6000 | OK | OK | 220 | 68/0 | 4/4 | 0E/10W |
| 20 | 20356/8000 | OK | OK | 501 | 72/0 | 8/8 | 0E/4W |
| 21 | 22384/6500 | OK | OK | 354 | 109/0 | 7/7 | 0E/5W |
| 22 | 19004/5000 | OK | OK | 238 | 5/0 | 2/2 | 0E/1W |
| 23 | 26074/5500 | OK | OK | 210 | 72/0 | 5/5 | 0E/2W |
| 24 | 16094/4500 | OK | OK | 65 | 95/0 | 3/3 | 0E/1W |
| 25 | 23583/6000 | OK | OK | 826 | 0/0 | 6/6 | 0E/2W |
| 26 | -/ 5500（缺失） | MISSING | MISSING | - | -/- | 0/4 | 1E/0W |
| 27 | -/ 4500（缺失） | MISSING | MISSING | - | -/- | 0/5 | 1E/0W |

**合计**：章节 28（存在 26，缺失 2）；字数未达标 2；头信息 OK 24；骨架齐全 24；无戳数字 5473（2567 行）；锚点 1352（project_id:path:line 252，path:line 1100；已校验 368，有效 346，失效 22）；C/GAP 提及 151/174；禁用表述 2；旧词/裁决关键词（人工复核）135；【未找到依据】24（疑似当事实 0）；跨章引用 17（失效 1）；内部链接失效 29；**错误 56 / 警告 214**。

## 2. 全局发现

### 2.1 文件清单

- 缺失 2 份（预期：R1 波 3/4 新增章尚未创建）：`26-Demo与逻辑验证用例集.md`（新增）、`27-术语表与决策记录索引.md`（新增）
- 草案目录存在未授权文件（除 *.fusion-notes.md 与 EXTRA_INDEX.md）：`19-元素与网格物理(CA`、`20-内容数据大全-生物图鉴与交互规则(数百种生物`

### 2.2 C/GAP 全书覆盖

- 全书未在任何现有章节中出现的编号（1）：GAP-23
- 说明：C/A/GAP 认领来自 `R1_CHAPTER_BRIEFS.md` §2.0 速查表、GAP 认领矩阵段落与各章任务卡“文件”行；v0 草案未引用这些编号，故大量未提及属预期。

### 2.3 跨章引用（见 NN 章 §x / 见《NN》§x）

- 共 17 处，有效 16，失效 1。

| 文件:行 | 引用 | 目标 | 原因 |
|---|---|---|---|
| 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:662 | 见 26 章 | 26-Demo与逻辑验证用例集.md | target_planned_chapter_missing |

### 2.4 禁用表述 / 旧词 / 裁决关键词

| 规则 | 类别 | 命中数 | 说明 | 示例（文件:行） |
|---|---|---:|---|---|
| old-16b-manual | review | 77 | A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致 | 01-需求与约束.md:135「16 B」；02-技术栈与架构.md:208「16 B」；02-技术栈与架构.md:214「16 B」 |
| camera-lod-mention | review | 12 | 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD） | 05-生物与神话生物AI.md:22「相机缩放只改渲染 LOD」；05-生物与神话生物AI.md:924「LOD 与相机」；10-渲染与像素美术.md:235「相机、缩放与 LOD」 |
| old-term-behavior-tree | review | 11 | 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境 | 05-生物与神话生物AI.md:245「行为树」；05-生物与神话生物AI.md:245「行为树」；05-生物与神话生物AI.md:649「行为树」 |
| old-river_flow | review | 8 | A-01 已删除 river_flow（由 flow_dir + RiverClass 表达） | 00-总纲要.md:57「river_flow」；02-技术栈与架构.md:213「river_flow」；02-技术栈与架构.md:261「river_flow」 |
| 9600w | review | 8 | 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正] | 14-测试与验证策略.md:891「9600 万」；15-经验教训清单.md:13「9600 万」；15-经验教训清单.md:611「9600 万」 |
| serde-default-migrate | review | 6 | 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移 | 15-经验教训清单.md:50「serde(default)` 当迁移」；15-经验教训清单.md:162「serde(default)` 当迁移」；15-经验教训清单.md:340「serde(default)`/缺字段静默忽略当迁移」 |
| 3d-geometry | review | 3 | 不做 3D 几何/深度图（C-18）；此处命中可能是否定语境的 WON'T 列表，请人工确认 | 01-需求与约束.md:143「3D 几何」；03-世界生成与地形.md:11「3D 几何」；15-经验教训清单.md:873「3D 几何」 |
| old-bevy-018 | review | 2 | Bevy 0.18 需注明 C-24 裁决/锁定 =0.18.1 或 0.20.1 | 00-总纲要.md:79「Bevy 0.18」；18-启动提示词.md:7「Bevy 0.18」 |
| old-MAX_TOWNS | review | 2 | 不沿用 MAX_TOWNS=48（R1 §1.7） | 15-经验教训清单.md:184「MAX_TOWNS」；15-经验教训清单.md:278「MAX_TOWNS」 |
| old-6-texel | review | 2 | 不沿用 6 texel/格纹理（R1 §1.7） | 15-经验教训清单.md:184「6 texel/格」；15-经验教训清单.md:279「6 texel/格」 |
| old-rsv | review | 1 | A-01：rsv → state | 03-世界生成与地形.md:782「rsv」 |
| old-17b | review | 1 | 旧每格预算 17 B，已由 A-01 16 B 取代 | 04-气候与生态.md:1189「17 B」 |
| old-12ms-flowfield | review | 1 | 旧数字：12 ms 流场预算（12-mindustry）不得当现行口径 | 09-寻路与空间索引.md:684「流场 12 ms」 |
| biome-23 | review | 1 | 按 §4.1 #12 人工确认：生境计数应为 26（16 陆地 + 10 水体/冰），删“23 种”（C-21） | 15-经验教训清单.md:794「23 种生境」 |
| camera-decides-lod | forbidden | 1 | LOD 不得由渲染相机决定（R1 §1.7 / 专题 06 C-04） | 16-里程碑路线图.md:596「相机决定 LOD」 |
| max-3-subprocess | forbidden | 1 | 并发上限以 00 为准，不得写“最多 3 个子进程”（C-27） | 18-启动提示词.md:20「最多 3 个子进程」 |

> `category=forbidden` 计为 error；`review` 为旧词/裁决关键词提示（人工确认语境，否定/反驳语境已排除）。

### 2.5 【未找到依据】出现位置

- 共 24 处，其中按启发式疑似“当事实” 0 处：
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:56（有限定语） — 本章所有新增/改动的数字、阈值、预算、常量带 DR-04 六档戳 + 行内锚点：`【代码事实】`（源码/配置/工件/权威文档事实）、`【推算】`（公式推导、未实测）、`【前作实测·现行】`、`【旧构建】`、`【复盘记录·待复现】`、`【未找到依据】`（不得当事实）。**原型数字**（`prototype/render-demo/results/`）一律标 `【代码事实】[原型未迁移]` 并写主机/
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:28（有限定语） — - **数字戳规则（DR-04 / PERF_BUDGET §0.2）**：前作数字按六档主戳 `【前作实测·现行】/【旧构建·旧规则】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】` 并附 `EV-xx`；本项目原型实测统一戳 `【原型实测·开发机】`（对应 `evidence-ledger.md` §7.1 的 EV-P 号段，原型阶段不属于前作六档；正文出现时一律带 `EV-
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:166（有限定语） — - **不得与 EV-02 混引**：另一套旧构建 bench 表（EV-02，`【旧构建·旧规则】`，`E:/worldbox/开发文档详细版.md:404-412`）为 512²/10,000：198.08 FPS、P50/P95 0.9/1.6 ms、峰值 83.14 MiB；1024²/50,000：111.09 FPS、2.5/4.0 ms、89.31 MiB；2048²/200,000
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:443（有限定语） — - **前作代码事实（`【代码事实】`，EV-30）**：`E:/worldbox/docs/agents.md:39` 每次最多 96 步只取下一格；`:51` 路线缓存 2048 条、路点与依赖编号合计 524,288 上限、连通分量缓存 1024 项。前作草稿中的 WorldBox 外部数字（「单次 A* 25–80 µs」「社交/跟随类寻路近四成」「单帧约 10% 单位执行 AI」）在调研
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:731（有限定语） — \| 软件渲染「掉帧」 \| EV-24：前作 `strata` 仅有软件渲染检测正则与冒烟启动参数（`quality.ts:74`、`verify-strata.cjs:53`，`【代码事实】`）；「SwiftShader 掉帧」无任何帧时间实测（`【未找到依据】`） \| 无实测，旧稿误当论据 \| 保留「`software_renderer` 单独报告、不合并」规则；删除「前作掉帧」论据；§9 最低
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:861（有限定语） — \| `O-13-06` \| EV-01 与 EV-02 两套 bench 不一致原因；`R:\experiments\baseline\scale.jsonl` 缺失（EV-27） \| `【未找到依据】` \| R2 \| 找到原始文件或同构建复跑后写差异说明；维持两套不混引 \|
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:862（有限定语） — \| `O-13-07` \| EV-30 中 WorldBox 外部数字（A* 25–80 µs、社交/跟随近四成、单帧约 10% 单位执行 AI）无出处，已从本章删除 \| `【未找到依据】`（EV-30） \| 17 章调研索引 / R2 \| 回读 WorldBox 调研 `REPORT.md` 补 `[依据: …]` 或永久删除；严禁写「前作实测」 \|
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:271（有限定语） — - 旧稿「9600 万」教训已核实为前作源码常量 `limit = 96000000`（96,000,000；`archive.js:4`、`session.js:79`、`interface.js:141`，EV-23，`【代码事实】`），不再写【未找到依据】；「SwiftShader 掉帧」无实测数据（EV-24，仅检测正则与测试启动参数事实，`quality.ts:74`、`verify-s
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:6（有限定语） — > 出处写法（DR-04）：数字与事实一律引 `synthesis/blueprint/evidence-ledger.md` 的 `EV-xx` 并带六档主戳 `【前作实测·现行】`、`【旧构建】`、`【旧构建·旧规则】`、`【推算】`、`【代码事实】`、`【复盘记录·待复现】`、`【未找到依据】`；`【旧规则】` 只与 `【旧构建】` 叠加。“复盘记录”只保留在 §1.2 的最小复现清单（EV
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:19（有限定语） — - **状态戳（六档主戳，DR-04）**：`【前作实测·现行】`、`【旧构建】`（可叠 `·旧规则`）、`【推算】`、`【代码事实】`、`【复盘记录·待复现】`、`【未找到依据】`；新增未验证数字写 `[本稿推断，待验证]`。
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:54（有限定语） — - **出处**：专题 20 C9、§避坑 #13/#27/#28/#29；`research-prior-lessons.md` K-04/K-12/L-06；`evidence-ledger.md` EV-20（默认开局版本冲突；【旧构建】）、EV-27（原始 bench 文件缺失；【未找到依据】）。
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:281（有限定语） — \| 两套 bench 混引 \| EV-01（`docs/bench.md:12-20`，HTML `97e7760b9452a200`）vs EV-02（`开发文档详细版.md:404-412`，`R:\experiments\baseline\scale.jsonl` 仓内未找到，EV-27） \| EV-01/EV-02【旧构建·旧规则】；EV-27【未找到依据】 \| bench 以 EV-01
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:283（有限定语） — \| “SwiftShader 掉帧”“31 draw call 仍掉帧”（[已修正]） \| 软件渲染检测正则 `strata/web/render/quality.ts:74` 与冒烟参数 `scripts/verify-strata.cjs:53` 存在；31 draw call（旧版 3 次）为实现笔记事实（`render-art-direction.md:29`），**无帧率/掉帧实测** 
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:612（有限定语） — - **现象/证据**：前作单位版本 V1–V5 且独立于世界外层和乡民版本（`audit-life-behavior-2026-12-15.md:344`）；旧档缺字段靠默认值补（`HANDOFF.md:32`）；原“输入长度上限 9600 万”经 2026-12-17 源码回查定位：`limit=96000000`（`src/archive.js:4`、`src/session.js:79`、
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:764（有限定语） — - **现象/证据**：Go + Three.js 分层版（35 物种、24 biome、63 个 SVG 图标、`strata.exe`≈8.3 MiB）推高复杂度与美术成本；实现笔记记“35 种物种约 5000+ 实例逐帧组装矩阵，31 次 draw call 高于旧版 3 次”，**无帧率实测**（`[依据: 前作 .agents/notes/implemented/architecture
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:768（有限定语） — - **出处/证据戳**：`[依据: EV-19、EV-24；前作 render-art-direction.md:29；strata/web/render/quality.ts:74；scripts/verify-strata.cjs:53]`；31 draw call/检测参数【代码事实】；“掉帧”【未找到依据】。
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:836（有限定语） — **统计**：原“复盘记录”条目由 20 余条降为 5 条（其中 2 条真正无独立文件：LR-01、LR-02；其余 3 条为已回填主锚后的残留细节）；L01–L36 每条均有出处与六档戳，无【未找到依据】当事实。
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:938（有限定语） — \| L30 \| `.agents/notes/implemented/architecture/2026-12-15-render-art-direction.md:29`；`strata/web/render/quality.ts:74`；`scripts/verify-strata.cjs:53`（EV-24/EV-19，【代码事实】；“掉帧”【未找到依据】） \|
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:957（有限定语） — \| 前作文件（EV-01…EV-30 来源；`E:/worldbox/`、`E:/worldbox-审查/`） \| 前作实测/代码事实/推算/旧构建/复盘记录 \| L01–L36 出处 \| 【前作实测·现行】/【旧构建·旧规则】/【代码事实】/【推算】/【复盘记录·待复现】/【未找到依据】 \|
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:986（有限定语） — \| MUST-15-04 \| “复盘记录”状态符合 EV-25/EV-26/EV-23/EV-24：正文【复盘记录·待复现】仅出现在 §1.2 与 L20/L24/L22/L25/L01 对应处；无【未找到依据】作事实断言；9600 万不作“未找到依据” \| LS-04 `no_unverified_assertion`：grep `复盘记录` 仅命中 §1.2 与 LR 行；grep `【未找到
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1028（有限定语） — \| ④ \| 每个新数字有六档戳 + 锚点，无【未找到依据】当事实 \| 通过 \| 9600 万改 EV-23【代码事实】；掉帧按 EV-24 删除/待验证；其余引 EV 号 \|
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1045（有限定语） — \| OQ-15-06 \| “SwiftShader 掉帧”“31 draw call 仍掉帧”维持【未找到依据】（EV-24）；若后续找到前作实测/第三方数据需重判 \| `[待验证]` \| R2 / 17 章 \| 检索 `E:/worldbox/strata`、笔记或第三方资料；找到则新增 EV 行并改 L30/13 §11 \|
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:844（有限定语） — 1. 头信息 5 行齐全；② 四节（调研依据/决策记录/验收与测试/开放问题）齐全；③ 每条 C/GAP 有处置或“不做+理由”；④ 每个新数字有六档戳+锚点，无 `【未找到依据】` 当事实；⑤ 锚点抽检 ≥10 条可定位；⑥ 字段/枚举/常量只在 owner 章定义；⑦ 每条新增条款落到数据结构/伪代码/参数/测试至少一项；⑧ 每条 MUST 有测试 ID/验收方式；⑨ 旧决策保留、改名全章搜索
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:52（有限定语） — \| 简洁边界 \| 不做 3D 几何/深度图；2D 法线光照、视差、高档体积光/雾属 2D 范畴（C-18）；不把「星之海」的分辨率（640×360 仅社区说法）当事实 \| 【未找到依据】分辨率级结论仅标 `[待验证]`（ART-B §7.3） \|

### 2.6 无戳数字采样（全书前 50 条，按章轮转）

| 文件:行 | 数字 token | 上下文 |
|---|---|---|
| 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:43 | `1 格` | \| 空间单位 \| 1 格 = 4 米 \| 与前作一致；成人 1.7 米、树 4–8 米、房 6×6 米占 2×2 格 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:134 | `10×` | \| 倍率 \| 1× 恒速；10× 稳定；25×/50×/100× 分级尽力，HUD 显示 `committed/due` 实测倍率，不丢步 \| `wb_headless bench --speed 100 --wallclock 60`（GAP-P19）；口径见 13 §1.2 \| R-20；T-PF-01 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:24 | `100×` | \| C# / .NET \| 开发效率高、Godot/FNA 可用 \| GC 停顿与分配压力对 100× 倍速不友好；NativeAOT 仍在成熟 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:5 | `16 B` | > 保留原引言（修订日期 2026-12-17 R1）：只凭 `(size, seed, style)` 确定性地生成一张 512²/1024²/2048² 的分块 `WorldMap`，含大陆、山脉、河流、湖泊、海岸、群岛，覆盖 01 文档 W2 的全部生境，并提供**唯一**的地形编辑入口 `WorldMap::edit`。生成、存储、编辑全部在 `wb |
| 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:11 | `16 B` | **一句话**：气候是“生成期一次求解 + 编辑期行级差值传播”的解析场（唯一 `sweep_line` + 派生 `shadow` + 粗格 `ClimateGrid` 季节 NPP），生态是 D-07 的三层结构（预设物种目录 + 表型变异／植被功能型 + NPP 慢层／离屏 Auto-Evo-lite 默认关闭）；火、水、冰、植被以 16 B 热层字段 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:12 | `18 种` | - **范围**：`Fauna`（LOD0/L1 完整个体与简化代理）、L2 统计群体成员物化、L3 宏观表接口、关系表 `ReactionTable` 的物种级稀疏行、`MythState` 与 18 种神话生物状态表、动作→动画快照接口、三组测试与内容门禁。**非范围**：人类个体/家庭/人生事件（06）、承载量与物种账本（04）、寻路算法（09）、通用 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:154 | `15 个` | - **计数口径**：枚举块逐项为 **15 个变体**（生态 7 + 人/文明 8）；`DECISIONS-BASELINE §3.2.9` 速查表写"14 变体"为笔误，以枚举块为准并已在回执 `open` 提请 27 台账勘误。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:7 | `20×` | > R1 修订摘要：修正「八段」与 11 态矛盾（统一 11 态生命周期）；新增 Job/Task 两级与 `JobStep` 前置链、统一 `Reservation`（含 Destination 与 TTL）、八因子 + 有界 ≤20×20 匈牙利匹配（先匹配后移除）、`BlueprintDef`/`Stockpile`/`RecipeDef`、三档建造、 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:4 | `18B` | > 落点：`wb_sim::settlement`、`economy`、`tech`、`culture`、`faith`、`language`、`realm`、`diplomacy`、`motion`、`war`、`territory`、`chronicle`；数据表在 `wb_data`（`tech.ron`、`stock_policy.ron`、`job |
| 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:3 | `06 人` | > 文档版本: v0.2（R1 初融） \| 最近修订: 2026-12-17 R1 \| 主责: R1-CH09 \| 上游: 03 世界生成与地形、05 生物与神话生物 AI、06 人类个体与家庭、07 劳动建造与物流、12 确定性存档与重放、13 性能工程与基准 \| 下游: 02 类型登记簿、05、07、10、11、12、13、26 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:3 | `13 天` | > 文档版本: v0.2（R1 初融） \| 最近修订: 2026-12-17 R1 \| 主责: R1-CH10 \| 上游: 00（铁律 1/2/5、常量）、01（W1–W6、H4、U5）、02（§4 快照差量、§6 视图层、`CHUNK = 32`、§6.3 边界）、03（26 生境）、04（`state`/`water`）、19（24 元素）、21（13  |
| 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:9 | `173 个` | 本章是**面板字段（`PanelField`）、图层总表（`LayerId`，唯一 owner）、图标/主题/字体规范、输入与撤销 UI、`bevy_ui` 实现（0.20.1）与调试面板（F3）**的 owner 章。一句话：**玩家 UI 用 `bevy_ui`（0.20.1，或已有 0.18 代码时精确锁 `=0.18.1`），调试用 `egui`（仅 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:18 | `10 tick` | \| 逻辑刻（tick） \| `Tick(pub u64)`，从 0 起单调递增；10 tick/s = 1×（100 ms/刻）；400 tick = 1 年；`DAY_TICKS = 240`。倍速＝每帧多跑整数 tick，不改 dt（DR-05；T02/T05/T06）。 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:12 | `16 B` | 本章覆盖：① 四口径测量口径与四档（512²/1024²/2048²/压力）×内容档（C0/C1/C2）预算总表（`PB-01…PB-04`）；② 8 阶段预算分解（`PB-05`）与内存分层口径（`PB-06`，16 B/格**热层** + 暖层 + 冷层）；③ 活跃块 / 分频 / 远区积分形式化与 LOD；④ 全项目分频注册表（`FD-xx`）；⑤ 热 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:5 | `26 种` | > 上游依据：[00 总纲要](00-总纲要.md) 铁律 5/6/9/10；[01 需求与约束](01-需求与约束.md) 各表"验收方式"列与 §8；[02 技术栈与架构](02-技术栈与架构.md) §4–§5；[12 确定性存档与重放](12-确定性存档与重放.md) §1/§10/§13；[13 性能工程与基准](13-性能工程与基准.md) §8 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:43 | `10 tick` | - **新项目规则**：① 1× = 10 tick/s、固定 dt、倍速 = 每帧多跑整数 tick（DR-05；`CONTRACTS-R0` C-02）；② 随机只走 `stream(seed, SystemId, entity, tick, salt_tag)`（`salt_tag` 是调用点常量，局部计数不入档；C-09）或入档 PRNG 子流；③  |
| 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:22 | `13 个` | \| `M0` \| 骨架与工具链 \| 空仓库能跑 `verify`/`wb_headless`/`wb_app` 三条命令，契约与证据脚手架就位 \| 13 个 active crate 占位 + `wb_script` 保留不建（`〔R0:C-03/CRATE-*〕`）、`wb_core` 最小实现、`wb_api` 纯类型、`wb_headless` 三入口 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:9 | `43 个` | 本章是《新世界盒》蓝图唯一的**三层学习索引**：A 本轮调研证据库（43 个输入目标 + 扩展来源 + 4 份扩展调研 + 20 专题 + 7 分册 + 12 份蓝本研究/台账 + 原型）→ B 前作研究文档（24 + 13 + 2）→ C 外部一手资料（带核对状态、URL、访问日期与许可）。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:26 | `9 个` | 按 `02-技术栈与架构` 第 2 节建立 Cargo workspace 与 9 个 crate（`wb_core/wb_data/wb_world/wb_path/wb_sim/wb_save/wb_headless/wb_app/wb_render`），固定 `rust-toolchain.toml`，实现 `wb_core` 的全部基础类型与 `Ta |
| 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:5 | `2.32 ms` | > 本章为 R1 新增章节（19–27 之一），**无 v0 草案基线**；上游依据一律引用 `CONTRACTS-R0.md` v0.2（下称 R0，写法 `〔R0:C-01/W-02〕`）与既有 owner 章（03/04/12/13）。凡字段偏移、位域、`SystemId` 数值、crate 依赖、存档段号、预算与分频周期，本章**只引用不重定义**； |
| 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:4 | `201 条` | > 本章配套：`20-内容数据大全-生物图鉴与交互规则.fusion-notes.md`（148 候选 148 行表、201 条正式清单索引、24 条合法 RON 规则全文、96 条规则索引、Schema 全字段表、10 张完整物种卡、26 群系矩阵、原型实测摘录、锚点清单）；结构化样例：`synthesis/blueprint/data/creatures |
| 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:5 | `13 种` | 本文规定《新世界盒》的**天气（13 种 `WeatherKind` + 全局态 + ≤24 个局部天气体）**、**自然灾害（统一稀疏 `Hazard` + 10 类 FSM）**、**上帝神力（`CommandKind::Power(PowerOp)` + 41 项必装能力 + E 组扩展）**、**神话与信仰（`deities/faiths/bless |
| 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:15 | `12 条` | 5. 自建 Story Sifting：模式 DSL、12 条模式（`CONTENT_WORLD_LORE` §5.4）、增量匹配、评分、准入/去重、模板叙事；LLM 仅作为只读事件 id 的润色候选（24 章）。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:57 | `200 ms` | \| 操作延迟 \| ≈ RTT + `D` tick（`D=2`，1× 下 200 ms） \| 本地预测可即时反馈（需实现预测/回滚） \| Follower 只能发意图等往返 \| 本地即时 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:36 | `500 ms` | \| `INV-24-03` \| IO 无锁：`prepare`（模拟线程持锁快照）→ LLM（后台线程，无锁）→ `commit`（模拟线程 `Phase::Command` 持锁裁决/落档）；模拟线程从不 `await`/阻塞于网络 \| 代码审查 + `sim_step_unaffected_by_llm`（注入 500 ms 延迟，模拟步 P95 不变） |
| 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:9 | `16 px` | **一句话结论：用「16 px/格」的低像素密度基线（不默认 2×）+ 五轴复用（模板/色系/部件/缩放/阶段）+ T0–T3 资产分级 + Aseprite CLI 唯一导出 + 自研 `pack_atlas` + 全脚本化门禁（`check_art`/`icon_check`/`artqa`/`fx_check`），把 148 候选 → 300+ 物种、 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:44 | `1 tick` | \| 时间单位 \| 1 tick；10 tick/秒 = 1× \| 400 tick = 1 年（沿用前作，便于复用实验数据） \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:264 | `1 格` | \| 裁决与冻结契约（CONFLICT_ADJUDICATION A-01/A-03、DR-04/05/06/07、D-02/D-04/D-05/D-10；CONTRACTS-R0 C-01/K-04、C-02/SYS-0078；DECISIONS-BASELINE BL-C-10/12/13/16/18/19/21/22） \| 常量沿用（1 格=4 米、10 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:32 | `4 个` | Bevy 在 1.0 前**每 ~3–4 个月一个破坏性 minor**，因此 `wb_app`/`wb_render` 依赖 Bevy，`wb_sim` 及其下层**绝不**依赖任何 `bevy_*`。视图层通过**只读快照 + 差量 + 命令通道**与内核交互；替换 Bevy 只需重写 `wb_app`/`wb_render`；内核测试、基准、重放全部  |
| 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:9 | `17 步` | - **结论**：世界生成是**生成期一次性求解的 17 步固定管线**（每步独立冻结子种子、可单测、可单独重跑、带 `GenStats.ms_by_step` 计时）；稳态只保留一张 **16 B/格的热层 `TerrainBase`**（12 字段，owner 本章）与按需分配的暖层/冷层/派生层；运行期只读 + 慢弛豫，编辑只走 `WorldMap:: |
| 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:13 | `26 条` | **做**：温度/风/雨影/湿度/季节、粗格气候与 NPP、群系判定语义与 26 条规则校验、水深/枯水/RiverClass/冰封/水域连通、火与留种演替、植被再生与取用、统一账本与 `DeathCause`、食物链/承载量/密度桶/扩散、3 类生态事件、物种首批 40 与量产列、RON 样例与校验、长跑不变量与可积分系统清单。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:13 | `18 种` | - **R1 必改落点**：C-02（`f32/cos/sin/normalized` → Q12 + `DIR8` 查表）；C-07（`Fauna`/`MythState`/`altitude`/`heading`/`wound`/`nest` 进类型登记）；C-10（需求统一 Q12 `u16` 0–4096）；C-15（统一 `death::kill` |
| 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:172 | `2,000 人` | `Roster` 热列不放社会深度；以下组件以 `SparseMap<PersonId, T>` 挂接，默认只在具名个体（默认档 2,000 人、大档 8,000 人）分配，L2/L3 不分配（R-HL §2.2；GAP-06）： |
| 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:11 | `20×` | **一句话**：一件实物在同一 tick 只有一个 `Location`；任何一次移动都留下一条 `Receipt`；任何「预留」都只是带 TTL 的额度且保持 `Location` 原样；工单是 11 态生命周期（§3.1）上的 Job/Task 两级数据；分配先匹配后移除、每批有界（≤20×20，§4.5）；`ops` 以在途窗口入档（§1.5）；一切消 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:10 | `4000 tick` | **一句话**：文明层以「具名名册 + 派生聚合」为唯一事实；经济按 **T0 库存补货 → T1 聚落市场（16 商品定长 `GoodMap`、Q12 定点供需反馈价）→ T2 `Coin` 普通商品与价差商队 → T3 税—国库—稳定度** 分层推进（**不做一般均衡**、**运行期必须 tick**）；领土用 **`Chunk.owner`（Realm |
| 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:5 | `8×` | > 保留基线（2026-12-17 R1 修订）: 保留「`wb_path` 不依赖 `wb_world`、`Reach::Unknown≠No`、`KnownGrid` 个人知识、8×8 CSR + 覆盖层、局部 A*、反向流场、32×32 分区、`RouteCache` 三重校验、12 项测试」；旧条款只改名/补写，不删除（见「决策记录」）。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:9 | `16 px` | **一句话结论：画面是已提交快照的纯函数；渲染只读 `WorldView` / `FrameDelta` / `FxEvent`，以「状态增量为主、语义下行为辅」投影世界，用 16 px/格 + 640×360 虚拟画布 + 自研像素相机/分块瓦片/单 pass 2D 光照实现「低像素密度、高内容量、强轮廓」的像素观感，用一套唯一 LOD 阈值（远<4、中  |
| 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:10 | `8 B` | 范围：§1 只读窗口与命令通道；§2 布局；§3 面板（对齐 08 字段）；§4 图层总表与数据可视化（含调试数据视图：海拔/温度/湿度/资源/文化/冲突/疆域）；§5 图标规范与注册表派生流水线（含 41 项必装神力图标清单）；§6 主题、字体与无障碍（含色盲）；§7 输入、暂停与撤销；§8 Bevy 实现（0.20.1 重写，含 F3 调试面板与 egu |
| 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:19 | `8 个` | \| 阶段（Phase） \| 一步内的 8 个固定阶段，顺序即 `Phase` 枚举判别值（〔R0:C-02/STAGE-01..08〕）；`Publish` 是阶段 8 的 I/O 子步，不是第 9 阶段。 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:33 | `10 tick` | 模拟独占一个模拟线程（`〔R0:C-03/CRATE-09〕`，线程模型见 02 §4），倍速只是「每帧多跑整数 tick」，不改 `dt`（`〔R0:C-02/STAGE〕`）。1× = 10 tick/s → 每 tick 墙钟 100 ms（DR-05；`〔R0:C-04/TIME-01〕`）。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:19 | `26 种` | 命名消歧：测试层写作 `L0/L0'/L1…L7/L8/L9`（R-SA §6.1 命名，本章沿用）；15 章教训写作 `L01…L36` 与根因 `L-xx`，两者不互作 ID。与 26 种子 §1.1 的 T0–T9 为同一组测试的分层别名，映射见 §1.3 表。 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:52 | `8 种` | - **新项目规则**：`SaveHeader { save_version, data_hash, gen_version, schema_version, world_seed, … }`（12 §6）；`migrate_vN_to_vN+1` 为纯函数、可单测、失败不覆盖原档；内容/生成指纹不符→提示/拒绝并保留原档，不做静默修补；原子写 + 多代备份 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:23 | `16 B` | \| `M1` \| 世界生成 \| 512²/1024²/2048² 按 03 管线生成并预览，同种子逐字节一致，规模基线前置建立 \| `TerrainBase` 16 B 注册表与 `Chunk`（03）、17 步生成管线（03 §3）、`WorldMap::edit` + `rehydro`、`wb_headless gen/map-preview`、**开 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:31 | `43 个` | \| 输入项目 \| manifest ID：`reports/<id>/…` \| `reports/04-songs-of-foss/SUMMARY.md` \| 43 个，`workspace/manifest.json` 为唯一清单 \| |
| 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:13 | `32×` | **主世界不做全图像素落沙与瓦片级气压**：元素层是 `wb_world::elem` 的**稀疏覆盖层**（`ElemChunk` 32×32 懒分配，持久 4 B/格＋瞬态 `moved` 0.125 B/格，1024² 全活跃最坏 4 MiB、典型 <0.2 MiB，不占 16 B 热层），由 **CPU 顺序确定型 CA**（五阶段固定顺序 + 活跃 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:8 | `201 条` | **本章是「内容数据」的唯一 owner：物种图鉴（`CreatureDef`）、交互规则（`RuleDef` 及其闭合变体 `Trigger/Condition/Effect`）、关系/特质/状态/传播/谱系/群系刷新表（`ReactionTable`/`TraitDef`/`StatusEffectDef`/`SpreadDef`/`_lineage.r |
| 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:8 | `4.00 ms` | > **R1 修订摘要（2026-12-17）**：① 天气/灾害/神力三层全部按 R0 v0.2 的 `SystemId` 十六进制总表与存档段 `16C/16D` 对齐（R-WX 的“12–16 十进制”“段 20–22”作废：`WEATHER/HAZARD` 在 2a、`POWER` 在阶段 1、`FAITH/DOOM` 在阶段 7，天气/灾害入 16 |
| 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:21 | `4 个` | - 不重新定义 06 的 `Event`、`EventKind`、`Belief`、`NameRecord`；不重新定义 08 的 `ChronicleEntry` 字段与 `ChronKind`（本章只确认新增 4 个内容字段与若干 kind，见 §3.2 与 §8.3）；不定义 21 的 `PowerOp`/`Faith`/`Doom`/`Hazard` |
| 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:76 | `5 s` | 3. 每 `H` tick（默认 `50`＝5 s@1×）上报 `world_hash` 与 `PartsHash`；失步**只重同步失步端**； |
| 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:57 | `400 tick` | \| 2 \| 编年史摘要 \| `ChronicleSummary` \| 每游戏年（400 tick）或 50 条重大 `Fact` 增量合并 \| `ChronicleBrief`（段 21 侧车） \| 3–5 条 bullet、每条 ≤60 字、`source_event_ids ≤3`；失败保留旧 brief \| |

> 判定规则：去除围栏代码块、行内代码、标题行后，匹配带单位/预算/阈值数字或千分位数字；同行含六档状态戳、`【原型实测…】`、`[本稿推断，待验证]`、`[依据: …]`、`EV-xx` 或 `[待验证]/[推断]/[待实测]/[设计估算]/[原型未迁移]/[未运行]/[待裁决]` 等限定符则豁免。

### 2.7 失效锚点（reports/synthesis/repos/prototype/workspace 及草稿内引用）

| 文件:行 | 锚点 | 类型 | 原因 | 解析路径/行数 |
|---|---|---|---|---|
| 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:824 | `25-fantasy-map-generator population-generator.ts:29-71` | projectIdSpace | file_missing | repos/25-fantasy-map-generator/population-generator.ts |
| 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:861 | `04-songs-of-foss calculate-grid-elevation.lua:35` | projectIdSpace | file_missing | repos/04-songs-of-foss/calculate-grid-elevation.lua |
| 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:973 | `01-ashfolk water-recomputation.ts:11` | projectIdSpace | file_missing | repos/01-ashfolk/water-recomputation.ts |
| 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:1044 | `10-project-porcupine JobQueue.cs:114-153` | projectIdSpace | file_missing | repos/10-project-porcupine/JobQueue.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:150 | `03-worlds TerrainCell.cs:390-451` | projectIdSpace | file_missing | repos/03-worlds/TerrainCell.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:353 | `25-fantasy-map-generator states-generator.ts:733-736` | projectIdSpace | file_missing | repos/25-fantasy-map-generator/states-generator.ts |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:356 | `08-dwarfcorp DwarfAI.cs:458-528` | projectIdSpace | file_missing | repos/08-dwarfcorp/DwarfAI.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:379 | `33-zhulu-rebuild StabilityManager.cs:20-21` | projectIdSpace | file_missing | repos/33-zhulu-rebuild/StabilityManager.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:384 | `33-zhulu-rebuild StabilityManager.cs:173-175` | projectIdSpace | file_missing | repos/33-zhulu-rebuild/StabilityManager.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:467 | `03-worlds Cultures/CellCulture.cs:273-404` | projectIdSpace | file_missing | repos/03-worlds/Cultures/CellCulture.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:540 | `03-worlds Languages/Language.cs:265-340` | projectIdSpace | file_missing | repos/03-worlds/Languages/Language.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:556 | `33-zhulu-rebuild Scripts/.../ZhuluChineseNamePatches.cs:13-123` | projectIdSpace | file_missing | repos/33-zhulu-rebuild/Scripts/.../ZhuluChineseNamePatches.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:647 | `33-zhulu-rebuild StabilityManager.cs:173-176` | projectIdSpace | file_missing | repos/33-zhulu-rebuild/StabilityManager.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1113 | `33-zhulu-rebuild:Scripts/.../KingdomStateVm.cs:16-17` | projectIdColon | file_missing | repos/33-zhulu-rebuild/Scripts/.../KingdomStateVm.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1115 | `31-neomodloader:TabManager.cs:23-48` | projectIdColon | file_missing | repos/31-neomodloader/TabManager.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1119 | `11-porcupine-fork:OverlayMap.cs:243-300` | projectIdColon | file_missing | repos/11-porcupine-fork/OverlayMap.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1119 | `04-songs-of-foss:sote/.../map-modes.lua:18` | projectIdColon | file_missing | repos/04-songs-of-foss/sote/.../map-modes.lua |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:298 | `20-powder-toy:GameView.cpp:2821` | projectIdColon | file_missing | repos/20-powder-toy/GameView.cpp |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:300 | `12-mindustry:Team.java:49-59` | projectIdColon | file_missing | repos/12-mindustry/Team.java |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:309 | `21-sandspiel:species.rs:136` | projectIdColon | file_missing | repos/21-sandspiel/species.rs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:312 | `10-project-porcupine:Assets/Scripts/Models/Functions/JobQueue.cs:114-153` | projectIdColon | file_missing | repos/10-project-porcupine/Assets/Scripts/Models/Functions/JobQueue.cs |
| 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:324 | `08-dwarfcorp:EntityFactory.cs:31-32` | projectIdColon | file_missing | repos/08-dwarfcorp/EntityFactory.cs |

## 3. 逐章明细（每条问题带文件与行号）

### 00 — 00-总纲要.md

- 字数：3274 / 下限 5000（未达标）；行数 157；状态戳统计：无
- 头信息块：0/5 字段，最近修订未含 R1；统一骨架：1/5；§0 一句话结论：未检出
- 锚点：0（project_id:path:line 0，path:line 0；已校验 0，有效 0，失效 0，外部未校验 0）
- C/GAP：提及 0/12（C/A：0/8；GAP：0/4）；未提及：C-05、C-08、C-13、C-16、C-18、C-21、C-25、C-27、GAP-01、GAP-02、GAP-03、GAP-23
- 跨章引用：1 处，失效 0；内部链接：18 处，失效 0
- 无戳数字：15 处（8 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 2

无戳数字示例（前 8 条，共 15 处 / 8 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:43 — `1 格`（\| 空间单位 \| 1 格 = 4 米 \| 与前作一致；成人 1.7 米、树 4–8 米、房 6×6 米占 2×2 格 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:44 — `1 tick`（\| 时间单位 \| 1 tick；10 tick/秒 = 1× \| 400 tick = 1 年（沿用前作，便于复用实验数据） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:51 — `24 秒`（\| 昼夜与年 \| `DAY_TICKS = 240`（1× 下 24 秒一日，仅驱动光照与"第 N 日"显示）；`YEAR_TICKS = 400`（驱动季节、生日、收成与"第 N 年"） \| 两者不要求整除；HUD 分别显示日与年 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:57 — `5 位`（\| `flow_dir` 低 5 位 \| 03 \| 河流流量等级（`min(31, ilog2(flux))`），等价于 04 所称 `river_flow` \| 04 水系/渔场、09 航行 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:108 — `16×`（- **内容：RON 数据表**，启动时校验 schema；美术：像素瓦片 16×16、人物约 16×24，Aseprite/PNG 图集。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:117 — `60 FPS`（\| M1 看得见的世界 \| 地形生成 + 分块渲染 + 缩放拖动 \| 1024² 地图 60 FPS，种子固定图相同 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:129 — `100×`（\| M13 规模 \| 2048²、分频远区、100× 尽力 + 如实显示 \| 基准报告入仓 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:140 — `9 个`（3. **并行协作**：可开最多 9 个子进程，但**写作用域必须不重叠**（按 crate 或按文件前缀划分，登记在共享任务上）。主进程负责规划、分配、核验，不亲自钻细节实验。）

问题清单：

- [error/header_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 头信息块缺少字段：文档版本/最近修订/主责/上游/下游（首 10 行需含 文档版本/最近修订/主责/上游/下游）
- [error/header_no_r1] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — “最近修订”未包含 R1（R1 修订章应写 2026-12-17 R1）
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 缺少统一骨架节：## 调研依据
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 缺少统一骨架节：## 决策记录
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 缺少统一骨架节：## 验收与测试
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 缺少统一骨架节：## 开放问题
- [error/words_below_min] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 中文字数 3274 < 下限 5000（差 1726）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:57 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:79 — [old-bevy-018] Bevy 0.18 — Bevy 0.18 需注明 C-24 裁决/锁定 =0.18.1 或 0.20.1
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-05
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-08
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-13
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-16
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-18
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-21
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-25
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 C-27
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 GAP-01
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 GAP-02
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 GAP-03
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:1 — 未提及认领矩阵分配的 GAP-23

### 01 — 01-需求与约束.md

- 字数：11293 / 下限 4000（OK）；行数 365；状态戳统计：推算×28、代码事实×58、原型实测×2
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 5「0. 一句话结论与范围」
- 锚点：1（project_id:path:line 1，path:line 0；已校验 1，有效 1，失效 0，外部未校验 0）
- C/GAP：提及 7/7（C/A：3/3；GAP：4/4）
- 跨章引用：0 处，失效 0；内部链接：2 处，失效 0
- 无戳数字：18 处（11 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 2

无戳数字示例（前 11 条，共 18 处 / 11 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:134 — `10×`（\| 倍率 \| 1× 恒速；10× 稳定；25×/50×/100× 分级尽力，HUD 显示 `committed/due` 实测倍率，不丢步 \| `wb_headless bench --speed 100 --wallclock 60`（GAP-P19）；口径见 13 §1.2 \| R-20；T-PF-01 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:264 — `1 格`（\| 裁决与冻结契约（CONFLICT_ADJUDICATION A-01/A-03、DR-04/05/06/07、D-02/D-04/D-05/D-10；CONTRACTS-R0 C-01/K-04、C-02/SYS-0078；DECISIONS-BASELINE BL-C-10/12/13/16/18/19/21/22） \| 常量沿用（1 格=4 米、10）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:280 — `26 种`（\| D-01-09 \| 01 自有验收测试族 `R-01…R-25`；与 14/26 的族并存，不重编他族编号；26 收口时纳入目录。 \| 被否：不设 01 编号，验收列只写文字。最强论据：少一套编号、减少维护。 \| 14/26 收口要求统一前缀时，脚本迁移并保留旧号别名。 \| 14 §9；26 种子 §0.1；R1 任务书 §2.2 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:282 — `13 种`（\| D-01-11 \| 天气/神话/神力只在 01 定义需求与验收口径，参数表、RON 与状态机归 05/20/21 章，不复制。 \| 被否：把 13 种天气与 41 项神力参数表抄进 01 便于单页可查。最强论据：需求文档作为"总菜单"更直观。 \| 无（参数变更不影响需求编号；若需求变更走本节新决策）。 \| 01 禁止清单（任务书 §2.2）；R-WX §）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:292 — `26 个`（\| R-02 \| 生境覆盖与过渡 \| 种子集 + `biomes.ron`；对照 fusion-notes 附表 A \| 26 个 `BiomeId` 全出现；W2 18 项逐项映射；任意相邻生境对有过渡路径 \| W2、W3 \| 自动 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:299 — `400 tick`（\| R-09 \| 劳动真实与守恒 \| 采集→搬运→入仓；拆断供应；长跑每 400 tick 审计 \| 四本账平衡；工地断供停滞、材料留原处；`audit_violations = 0` \| H5、C2 \| 自动 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:305 — `1 年`（\| R-15 \| 天气系统 \| 种子 3271 各季跑 1 年；雨/雪阻止火；线程 1 vs 8 \| 季节分布符合 `season_odds`；同种子 `world_hash` 相同；天气只改 `moist`/`SNOW`；视觉读 `weather_snapshot` \| E7 \| 自动 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:306 — `6 种`（\| R-16 \| 神话生物与扩容 \| 首批 6 种 + X3 扩容批次；每类三组测试 \| RON 状态表校验通过；三组测试齐全；`summon_myth`/信仰/遗迹引用可解析 \| E5、X3 \| 自动 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:328 — `14 层`（- 14 层 L1–L7：单元 / 因果成对（三组）/ 守恒 / 重放确定性 / 长跑 / 截图回归 / 手工走查。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:362 — `26 个`（- 26 个生境与 W2 原 18 项是什么关系？`estuary` 归到哪里、保留什么标记？）
- 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:363 — `13 种`（- 天气有哪些 `WeatherKind`？它允许改哪些每格字段、禁止改哪些？13 种天气由哪一章定义参数？）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:135 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:143 — [3d-geometry] 3D 几何 — 不做 3D 几何/深度图（C-18）；此处命中可能是否定语境的 WON'T 列表，请人工确认

### 02 — 02-技术栈与架构.md

- 字数：16237 / 下限 5000（OK）；行数 871；状态戳统计：推算×2、代码事实×28、原型实测×6
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 5「0. 一句话结论与范围」
- 锚点：0（project_id:path:line 0，path:line 0；已校验 0，有效 0，失效 0，外部未校验 0）
- C/GAP：提及 6/6（C/A：5/5；GAP：1/1）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：107 处（58 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 13

无戳数字示例（前 15 条，共 107 处 / 58 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:24 — `100×`（\| C# / .NET \| 开发效率高、Godot/FNA 可用 \| GC 停顿与分配压力对 100× 倍速不友好；NativeAOT 仍在成熟 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:32 — `4 个`（Bevy 在 1.0 前**每 ~3–4 个月一个破坏性 minor**，因此 `wb_app`/`wb_render` 依赖 Bevy，`wb_sim` 及其下层**绝不**依赖任何 `bevy_*`。视图层通过**只读快照 + 差量 + 命令通道**与内核交互；替换 Bevy 只需重写 `wb_app`/`wb_render`；内核测试、基准、重放全部 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:87 — `14 个`（**crate 数量口径**：内核六 crate = `wb_core`/`wb_world`/`wb_data`/`wb_path`/`wb_sim`/`wb_save`（不依赖 Bevy）；契约层 `wb_api`；视图 `wb_app`/`wb_render`；外围可选 `wb_script`/`wb_mod`/`wb_net`/`wb_narrati）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:116 — `8 MiB`（\| 压缩 \| `zstd 0.14.5`（归档）/`lz4_flex 0.14.2`（低延迟） \| `wb_save` \| 地形热层压缩是默认档 8 MiB 上限的前提（GAP-P13 `[待实测]`） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:141 — `2 周`（- **重访触发条件**（任一命中才评估，先做 2 周 `hecs 0.11.4`"在场实体子域"对照原型；不命中则永久保持 SoA）：① 独立模拟系统超过约 200 个且查询组合爆炸；② 需要运行时热插拔系统 / Mod 脚本直接注册系统；③ 进入多人预测回滚（需按 tick 回滚组件集合）；④ 原型实测单步 > 4 ms 且 profiler 显示 ≥3）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:200 — `1024 位`（- **活跃集与脏传播**：`BitSet` + 紧凑 `Vec<u32>`（`retain` 原地压缩）；网格活跃集 `CellSet`；`Chunk.dirty: [u64; 16]`（1024 位）与 `Chunk.revision: u64` 为缓存失效键；任何 `WorldMap::edit` 必须 bump `revision` 并入 `Edit）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:206 — `19 只`（**02 不定义每格字段**。每格热层只在 `wb_world::chunk` 定义一次（owner 03），唯一权威为 R0 C-01（`C-01/K-01..K-07`、`H-01..H-12`、`INV-01..INV-08`）；02/04/08/12/13/19 只引用行号。要点复述：）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:208 — `16 B`（- **热层 `TerrainBase` 固定 16 B/格**（`biome u8, resource u8, elev i16, water u8, moist u8, temp i8, veg u8, tree u8, flags u8, flow_dir u8, state u8, owner u32`，`#[repr(C)]`，零填充、自然对齐，偏）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:210 — `12 个`（- **块级结构**：`ChunkHot` 为 12 个 SoA 列，每块 32×32 = 1024 格、恰好 16 KiB〔R0:C-01/INV-02〕；块元数据 156 B/块（`revision: u64`、`dirty: [u64;16]`、`active: bool`、`last_tick: u64` 等；模拟模式 `Loaded/Settled）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:211 — `64×`（- **暖层/稀疏层**（不占热层）：`EcoDynamic`（64×64 块懒分配，`grazed`/`recover` 2 B/格最坏，入档稀疏/RLE，R0 C-01/W-01）；`ElemChunk`（32×32 块懒分配，4 B/格，`wb_world::elem`，R0 C-01/W-02）；`TerritoryChunk`（5 B/格仅聚落块，）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:212 — `1 B`（- **派生层**（不入热层、不入档、不入 `world_hash`）：`shadow: Vec<i8>`（1 B/格，读档/编辑后 `sweep_line` 重建）、`ClimateGrid`（粗格）、有效温度、`corner_elev/corner_mix`、`NPP`、`territory.dist`〔R0:C-01/D-01..D-06〕。`rive）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:248 — `10 tick`（\| 1 \| `Tick` / `WorldSeed` \| `wb_core` \| R0 C-02/STAGE；SAVE-05 \| `Tick(u64)` 单调；1×=10 tick/s；种子 u64 入段 5 \| 5 \| 头（tick） \| R0 v0.1 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:249 — `8 B`（\| 2 \| `Handle` \| `wb_core` \| R0 C-03/ID-03 \| `{idx:u32, gen:u32}` 8 B；仅内部；绝不入档/API \| 不入档 \| 否 \| R0 v0.1 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:251 — `13×`（\| 4 \| 域 ID 包装（13 域） \| `wb_core` \| R0 C-03/ID-02 \| `PersonId(AgentId)`、`ItemId`、`JobId`、`BuildId`、`EventId`、`SettlementId`、`RealmId`、`MotionId`、`HazardId`、`WeatherId`、`NarrativeId`、）
- 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:258 — `16 B`（\| 11 \| `TerrainBase`/`CellFields` \| 03 \| R0 C-01/H-01..H-12 \| 16 B/格、12 字段、零填充；`state` 火/冰权威 \| 18A \| ✓ \| R0 v0.1 \|）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:208 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:213 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:214 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:258 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:261 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:280 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:282 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:282 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:285 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:773 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:774 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:817 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/02-技术栈与架构.md:864 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 03 — 03-世界生成与地形.md

- 字数：16820 / 下限 6500（OK）；行数 1253；状态戳统计：前作实测·现行×2、推算×70、代码事实×35、原型实测×3
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 7「0. 一句话结论与范围」
- 锚点：46（project_id:path:line 4，path:line 42；已校验 4，有效 1，失效 3，外部未校验 42）
- C/GAP：提及 7/7（C/A：5/5；GAP：2/2）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：179 处（80 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 14

无戳数字示例（前 15 条，共 179 处 / 80 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:5 — `16 B`（> 保留原引言（修订日期 2026-12-17 R1）：只凭 `(size, seed, style)` 确定性地生成一张 512²/1024²/2048² 的分块 `WorldMap`，含大陆、山脉、河流、湖泊、海岸、群岛，覆盖 01 文档 W2 的全部生境，并提供**唯一**的地形编辑入口 `WorldMap::edit`。生成、存储、编辑全部在 `wb）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:9 — `17 步`（- **结论**：世界生成是**生成期一次性求解的 17 步固定管线**（每步独立冻结子种子、可单测、可单独重跑、带 `GenStats.ms_by_step` 计时）；稳态只保留一张 **16 B/格的热层 `TerrainBase`**（12 字段，owner 本章）与按需分配的暖层/冷层/派生层；运行期只读 + 慢弛豫，编辑只走 `WorldMap::）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:10 — `26 条`（- **本章 owner 对象**：`TerrainBase`/`ChunkHot`/`Chunk`/`WorldMap`/`WorldHeader`/`StageSeeds`/`GenStats`/`HydroJob`/`TerrainEdit`/`EditKind`/`EditReceipt`/`EditLog`/`SeedShare`/`BiomeRu）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:27 — `16 B`（> 旧稿“稳态 ≤16 B/格；生成期临时 ≤20 B/格”改写：**16 B 只是热层**，不得写成地形总内存（PB §6.3 禁止清单 5）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:85 — `32 B`（- `data_hash`/`content_hash` 用 **32 B blake3**，对齐 〔R0:C-03/SAVE-04〕（旧稿 `u64` WyHash 改为 `[u8;32]`，见 D-03-12）；`wb_core::hash` 提供包装（〔R0:C-03/CRATE-01〕）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:87 — `64×`（- 风向：唯一来源 `climate.ron: wind.dir`（默认 West）；`wind_belt_mode` v1=0，3 风带为 P1 可选（§12 Q-03-08）。每 64×64 块 ±30° 摆动只用于火蔓延/气味偏置，走 `stream(seed, WIND, bx, by, tick>>7, salt)`（`WIND` 在 〔R0:C-）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:122 — `26 个`（- `biome_cells` 由 `Vec<(BiomeId,u32)>` 改为定长 `[u32; 26]`：26 个 `BiomeId` 全部有槽，统计口径与 〔R0:C-01/INV-03〕`biome < 26` 一致。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:123 — `0.1 ms`（- `ms_by_step` 长度 15 → **17**（WG-05）；步骤 0 与 15 也记（分别 <0.1 ms 与 ~8 ms）；仅作遥测，固定工作量完成条件见 §3.1 与 〔R0:C-02/FREQ〕。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:137 — `1 格`（- **单位（C-25/DR-05）**：1 格 = 4 m；`elev`/`water` 单位分米（dm，海平面 0）；`temp` 单位 °C；`moist`/`veg` 为 0–255；`tree` 单位米；`Tick` 10 tick/s、`YEAR_TICKS=400`、`DAY_TICKS=240`（〔R0:C-01/K-07〕）。**双密度**）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:139 — `32×`（- **命名口径（C-02 术语纠偏）**：统一写“区块（Chunk，32×32）”“瓦片/格（Tile/Cell，4 m）”“粗格（ClimateGrid 单元，4 或 8 格）”“群系（Biome，分类）”“生态演替（Succession，慢过程，归 04）”；不使用旧译“块/区域”混指。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:143 — `19 只`（> 本节是每格热层字段的**唯一定义处**（〔R0:C-01/K-05〕）。02/04/08/12/13/19 只许引用 〔R0:C-01/H-01..H-12〕，不得另加每格字段；任何新增字段必须先改注册表与 `size_of::<TerrainBase>() == 16` 断言（〔R0:C-01/INV-01〕）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:249 — `64×`（\| `EcoDynamic`（64×64 懒分配） \| `grazed u8` + `recover u8` 基础 2 B/格；可选第 3 字节 `aux`（默认不分配） \| 04；〔R0:C-01/W-01〕〔R0:C-01/K-02〕 \| 生成期不分配；由 04 生态在发生块分配；全零块在阶段 8 回收 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:250 — `32×`（\| `ElemChunk`（32×32 懒分配） \| 4 B/格持久（`kind/aux/temp_cx10`）+ 瞬态 `moved` 位图 128 B/块 \| 19；〔R0:C-01/W-02〕〔R0:C-01/K-03〕 \| 元素→tile 桥接只经 `WorldMap::edit`（§7.1） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:251 — `5 B`（\| `TerritoryChunk`（暖层，仅聚落块） \| 5 B/格（`settlement_owner u32` 入档 + `dist u8` 不落盘） \| 08（存储挂 §6）；〔R0:C-01/W-03〕 \| 生成期为空；`Chunk.territory` 指针 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:253 — `9 B`（\| `ClimateGrid` \| `C×C`，`C = clamp(size/4, 128, 256)`，9 B/粗格（≈144 KiB/576 KiB/576 KiB） \| 04（生成期构建在 §5；〔R0:C-01/D-03/D-05〕） \| 步骤 9/10 填，季节 NPP 归 04 \|）

问题清单：

- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:824 — 失效锚点 25-fantasy-map-generator population-generator.ts:29-71（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:861 — 失效锚点 04-songs-of-foss calculate-grid-elevation.lua:35（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:973 — 失效锚点 01-ashfolk water-recomputation.ts:11（file_missing）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:5 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:9 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:11 — [3d-geometry] 3D 几何 — 不做 3D 几何/深度图（C-18）；此处命中可能是否定语境的 WON'T 列表，请人工确认
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:25 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:129 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:145 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:186 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:245 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:264 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:768 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:782 — [old-rsv] rsv — A-01：rsv → state
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:1110 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:1113 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/03-世界生成与地形.md:1216 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）

### 04 — 04-气候与生态.md

- 字数：18866 / 下限 6500（OK）；行数 1346；状态戳统计：旧构建（含·旧规则）×13、推算×14、代码事实×85、原型实测×3
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 9「0. 一句话结论与范围」
- 锚点：15（project_id:path:line 8，path:line 7；已校验 8，有效 8，失效 0，外部未校验 7）
- C/GAP：提及 9/9（C/A：5/5；GAP：4/4）
- 跨章引用：0 处，失效 0；内部链接：5 处，失效 0
- 无戳数字：96 处（66 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 15

无戳数字示例（前 15 条，共 96 处 / 66 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:11 — `16 B`（**一句话**：气候是“生成期一次求解 + 编辑期行级差值传播”的解析场（唯一 `sweep_line` + 派生 `shadow` + 粗格 `ClimateGrid` 季节 NPP），生态是 D-07 的三层结构（预设物种目录 + 表型变异／植被功能型 + NPP 慢层／离屏 Auto-Evo-lite 默认关闭）；火、水、冰、植被以 16 B 热层字段）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:13 — `26 条`（**做**：温度/风/雨影/湿度/季节、粗格气候与 NPP、群系判定语义与 26 条规则校验、水深/枯水/RiverClass/冰封/水域连通、火与留种演替、植被再生与取用、统一账本与 `DeathCause`、食物链/承载量/密度桶/扩散、3 类生态事件、物种首批 40 与量产列、RON 样例与校验、长跑不变量与可积分系统清单。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:43 — `12 B`（`TerrainBase` 的字段、偏移、位域与 `size_of::<TerrainBase>() == 16` 断言唯一 owner 是 03 章（`wb_world::chunk`，〔R0:C-01/H-01…H-12、INV-01〕）。本节**不重定义**结构体，只声明 04 对各字段的写权限与语义；旧稿“02 已有 12 B、本文新增 4 B 合计）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:58 — `64×`（**暖层 `EcoDynamic`（04 owner，〔R0:C-01/W-01〕）**：64×64 块（`ECO_BLOCK = 2×2` 个 `CHUNK`，4096 格）懒分配，基础 **2 B/格**；第三字节 `aux` 默认不分配（启用须走变更流程并登记子编号，R0-OPEN-03）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:83 — `10 tick`（- `grazed`：采食压力 0–255；`GRAZE`(10 tick) 到期 `saturating_sub(1)`；用于再生乘子 `(255 − grazed)/255` 与火蔓延 `(512 − grazed)/512`。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:85 — `18B`（- 分配条件：块内任一格 `grazed>0` 或 `recover>0`；不分配时读取等价全零；入档走段 18B 的稀疏/RLE（〔R0:C-03/SAVE-18〕），已分配部分进 `world_hash`（`C-01/INV-06`）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:94 — `2 B`（\| `NPP` \| 含在 `ClimateGrid.npp: u16`（每粗格 2 B） \| 每季（100 tick）重算或大改标脏 \| 不入档；可由气候/PFT/植被重算 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:136 — `4 次`（- **LOD 分区由持久模拟状态决定**（D-02、C-03）：块级 `sim_mode ∈ {Loaded, Settled, Periphery, Background}` 存于段 10 `chunks_state`（〔R0:C-03/SAVE-10〕）；区域级生态 LOD0–L3 由“块模式 + 是否有聚落/事件/显式关注命令”推导，关注命令进命令日）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:165 — `8 tick`（- `air_temp_c`：21 章天气 8 tick 缓动的全局气温附加项（只读，不写回 `temp`；〔R0:C-02/SYS-0015〕“不改 `temp` 基准”在此体现为只作为 `temp_at` 加项）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:171 — `4 个`（- 雨影扫描方向只取 `wind.dir` 的 4 个正交方向（W/E 时逐行、N/S 时逐列），保证扫描是“一条线”；`wind_belt_mode = Single`（v1 单盛行风）；3 风带列为 P1 开放问题（§开放问题 #5）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:172 — `64×`（- 每 64×64 块有 ±`wobble_deg`(30°) 的缓慢摆动：`dir_q = wind_dir + wobble(hash(seed, sys::FIRE/WIND, bx, by, tick >> 7))`，只影响火蔓延与 05 的气味/听觉偏置（校准到 8 向之一），**不改变雨影扫描方向**。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:173 — `8 tick`（- 风场只做三件事：火蔓延偏向、05 的听觉/气味传播偏置、空中层漂移；不求解流体，不产生逐格矢量场。风向量采样按块缓存、每 8 tick 刷新（21 章风样本缓存约定）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:225 — `8 格`（3. 收敛判定是“连续 8 格与旧 `shadow` 相同”，不是“水汽回到基线”；最坏 O(W) 只在贯穿地图的极端编辑出现。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:239 — `10 tick`（- 运行期只加减动态项：降雨/干旱（21 的 `WeatherState`/`WeatherCell` 经接口 `apply_weather_moist`，只写 `moist`）、火烘干（四邻 `moist −= 6`/tick，clamp 0）、河湖岸补水（可选并入 `river_bonus` 或每 10 tick 微调，默认关）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:267 — `03 步`（- 采样：`sample_climate(cell) -> (temp_sea, precip, humidity, wind, amp)` 双线性（整数定点权重；越界 clamp）；逐格 `temp` 生成期已按全分辨率算好（03 步骤 9），`climate` 粗格用于 2048² 的 NPP/季节振幅/叠加层/天气（P1）与远区积分系数；当 `size）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:11 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:41 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:320 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:320 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:320 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:579 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:864 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1189 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1189 — [old-17b] 17 B — 旧每格预算 17 B，已由 A-01 16 B 取代
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1190 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1205 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1225 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1242 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1285 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/04-气候与生态.md:1294 — [old-river_flow] river_flow — A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）

### 05 — 05-生物与神话生物AI.md

- 字数：16421 / 下限 6000（OK）；行数 968；状态戳统计：旧构建（含·旧规则）×8、推算×6、代码事实×2、原型实测×5
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 9「0. 一句话结论与范围」
- 锚点：45（project_id:path:line 1，path:line 44；已校验 1，有效 1，失效 0，外部未校验 44）
- C/GAP：提及 8/8（C/A：4/4；GAP：4/4）
- 跨章引用：1 处，失效 0；内部链接：5 处，失效 0
- 无戳数字：236 处（124 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 6

无戳数字示例（前 15 条，共 236 处 / 124 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:12 — `18 种`（- **范围**：`Fauna`（LOD0/L1 完整个体与简化代理）、L2 统计群体成员物化、L3 宏观表接口、关系表 `ReactionTable` 的物种级稀疏行、`MythState` 与 18 种神话生物状态表、动作→动画快照接口、三组测试与内容门禁。**非范围**：人类个体/家庭/人生事件（06）、承载量与物种账本（04）、寻路算法（09）、通用）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:13 — `18 种`（- **R1 必改落点**：C-02（`f32/cos/sin/normalized` → Q12 + `DIR8` 查表）；C-07（`Fauna`/`MythState`/`altitude`/`heading`/`wound`/`nest` 进类型登记）；C-10（需求统一 Q12 `u16` 0–4096）；C-15（统一 `death::kill`）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:14 — `2,000`（- **默认档口径**（〔R0:C-04/TIER-02〕）：1024² 可见/具名个体 ≤2,000（L0 上限 2,000–5,000，按活跃块与 13 §4.1 活跃条件）；野生动物默认背景是 L2 统计群体（成员永久 ID 可确定性展开），可见/具名个体单独建档；**默认档不启用抽象人口**。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:27 — `6 个`（\| 7 数据驱动 \| 关系、阈值、权重、状态转换全在 RON；禁止 `if kind == "dragon"`；物种差异靠 `CreatureDef` 继承/标签/变体 + 规则模板 \| 6 个手写神话状态表抽为 `StateTableDef` RON（§6.2）；扩到 18 种（§6.4） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:34 — `26 条`（\| 03/04 \| 地形列 `TerrainBase`（`C-01/H-*`）、生境 26 条、`state.fire`/`ice`、`Burns`、`EcoDynamic.grazed`、物种 `Ledger`、尸体/进食 `feed`、`K` 承载力 \| `IntentProposal`→04 的捕食/被捕食事实；尸体唯一进食者裁决；`DeathCaus）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:40 — `05 只`（\| 20 \| `CreatureDef`（12 组字段，R-CR §2.2）、`ReactionTable`/`RuleDef`/`Condition`/`Effect`、`TraitDef`、`StatusEffectDef`、`TagIndex`/`ev_index`/`pair_cache` \| 05 只定义物种级稀疏行与 `Condition` 子集）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:41 — `13 种`（\| 21 \| `WeatherKind` 13 种、`HazardKind`、`Cue::Hazard`、`PowerOp::SummonMyth`、`Favor`/信仰 \| 神话生物 `source: Summoned/Doom/Natural`；与 `Cue::Hazard` 的状态边 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:50 — `42 秒`（\| 饥饿从 0 起约 42 秒才觅食 \| `[复盘记录·待复现]`：每 4 步 +1、到 105 才筛猎物 \| 投放 `hunger_start`：神话 0.45（Q12 = 1843）/ 普通 0.25（1024），写入投放事件（§6.6） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:64 — `96 B`（\| `Fauna` \| 05；`wb_sim::fauna` 热列 SoA \| 见 §2.2；约 64–96 B/只【推算，与 C-04/MEM-05 一致】 \| 7 `roster` \| ✓ \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:66 — `32 条`（\| `Belief` / `BeliefStore` \| 05；段 12 `beliefs` \| 有界 ≤32 条；`seen_events` ≤8；`known` ≤16 \| 12 \| ✓ \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:70 — `05 只`（\| `Cue`/`CueKind`/`Observation`/`Intent` \| `wb_api`（〔R0:C-03/TYPE-13/14/21〕） \| 05 只登记 `CueKind` 变体与发射方 \| — \| ✗ \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:72 — `05 只`（\| `Job`/`Reservation` \| 07 \| 05 只引用与映射 `JobKind` \| 11 \| ✓ \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:156 — `60 tick`（- `IntentCooldown`：每个 `AiGoal` 一个 `u16` 剩余冷却 tick（放弃后写入：觅食 40、追猎 60、逃离 0）；失败退避 5–60 tick、同一目标 3 次失败进 180 tick 黑名单（与 07/09 同口径，R-SA §3.4）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:173 — `05 只`（05 只读 20 章 `CreatureDef`（R-CR §2.2 的 12 组）中的：`tags`/`lod_class`/六轴分类学 `taxonomy(niche, body_class, sapience, faction_kind, habitat, myth_tier)`（R-CR §1.1）、`hp`/`armor`/`attack`、`hu）
- 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:190 — `32 条`（\| Belief \| `BeliefStore`（§2.3） \| `subject, last_cell, seen, confidence, root, ttl, kind` \| 阶段 3 写 `FaunaRare.belief` \| 效用、可行性、动画朝向、09 `KnownGrid` \| `tick − seen > ttl` 衰减；`> 2×ttl`）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:22 — [camera-lod-mention] 相机缩放只改渲染 LOD — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:245 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:245 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:307 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:649 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:924 — [camera-lod-mention] LOD 与相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）

### 06 — 06-人类个体与家庭.md

- 字数：17860 / 下限 5500（OK）；行数 1260；状态戳统计：推算×27、代码事实×4、原型实测×2
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 8「0. 一句话结论与范围」
- 锚点：66（project_id:path:line 8，path:line 58；已校验 13，有效 13，失效 0，外部未校验 53）
- C/GAP：提及 8/8（C/A：5/5；GAP：3/3）
- 跨章引用：1 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：174 处（98 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 4

无戳数字示例（前 15 条，共 174 处 / 98 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:154 — `15 个`（- **计数口径**：枚举块逐项为 **15 个变体**（生态 7 + 人/文明 8）；`DECISIONS-BASELINE §3.2.9` 速查表写"14 变体"为笔误，以枚举块为准并已在回执 `open` 提请 27 台账勘误。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:172 — `2,000 人`（`Roster` 热列不放社会深度；以下组件以 `SparseMap<PersonId, T>` 挂接，默认只在具名个体（默认档 2,000 人、大档 8,000 人）分配，L2/L3 不分配（R-HL §2.2；GAP-06）：）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:241 — `100 tick`（- **双通道演化**（专题 16 C16-02/P2；28-cultivation `relation/relations.py:69-141`、`static/config.yml:147-175`）：**漂移**——每季（100 tick）对活跃边以 100‰ 概率执行 `trust += compat; affection += rom_compat）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:243 — `32 条`（- **上限与剪枝**：每人 ≤32 条边（常量 `REL_EDGE_CAP=32`，R-HL §8.1；`[设计初值]`）；超出时保护身份边（Spouse/Parent/Child/Sibling/Mentor/Student/Liege/Vassal），其余按 `(\|trust\| + \|affection\|, other)` 降序保留前 32，落选者只留）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:270 — `512 条`（分页规则：每页 512 条或跨 4000 tick（10 年），先到为准；新死亡追加末页，满页开新页；`by_person` 是唯一查找入口。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:274 — `16 MB`（\| 常规 \| ≤ 100 000 \| ≤ 16 MB \| 全量 `LifeArchive` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:275 — `80 MB`（\| 偏多 \| 100 000 – 500 000 \| ≤ 80 MB \| 全量保留，`summary` 置空 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:276 — `96 MB`（\| 长跑 \| > 500 000 \| 封顶 96 MB \| 最旧页转 `CompactArchive`（≈32 B/条） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:289 — `06 只`（\| `class` \| `SocialClass` \| 08 阶层表（数据可扩） \| 婚配 `economic` 项、08 税收/任官资格 \| 枚举数据表在 08；06 只存 id \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:340 — `06 只`（- **联姻**：跨聚落/跨政权的贵族婚写 `RoyalMarriage` 事件（participants 幼含两户与两政权代表），供 08 §6 外交 `+opinion` 与 `CasusBelli`（继承宣称）使用；06 只负责当事人资格与迁移，裁决归 08。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:369 — `40 tick`（- **分娩**：`spawn_infant`（经 `DeferredOps` 在阶段 6 末分配槽位）、写 `Birth` 事件（participants：母亲 Child/Subject、父亲 Parent），并从家庭粮堆 `custody::transfer` **2 单位到 `Location::Consumed`**（C-14；07 守恒账"食用"）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:380 — `40 tick`（- **技能**：`Skill { level: 0..=10, xp: 0..=1000 }`，`SkillSet` 最多 8 项；在岗 `xp += 1`（按工单难度），师徒同设施按月（40 tick）判定 +1（`stream(seed, CULTURE/PLANNING?, learner, tick, salt)`；系统 ID 以 `wb_core）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:402 — `18 年`（分家触发：户内成年子女 ≥1（≥18 年）且（已婚或有可迁住所）且（户人数 > 住所容量 或 户主 ≥60 年）。执行顺序（`execute → record → notify`）：建新户 → 按每人 3 单位从原户粮堆 `transfer` 到新户粮堆（`accepted == 0` 即止，不透支）→ 逐人改 `home` 与 `settlement` →）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:420 — `64 个`（> **前作证据**：`experiment-families.md` 明确"断代表示该地的创始人及其后代都已离世，和原址是否有居民分开计算"，并统计 64 个世界断代祖籍总数：迁居组 3、留守组 99。本篇把这条定义直接写成代码，避免 UI 把"聚落还在"误报成"家系还在"。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:440 — `2×`（**家庭领粮出发** `depart(h, report) -> Result<TransportId, DepartBlock>` 按序执行：空户返回 `EmptyHousehold` → 目的地供需比 ≤ 原地 ×1.3 返回 `ScoreTooLow` → 路粮 = 2×人数、另带一年口粮，存粮不足返回 `InsufficientFood` → 循环 ）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:773 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:1163 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:1190 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/06-人类个体与家庭.md:1190 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境

### 07 — 07-劳动建造与物流.md

- 字数：10823 / 下限 5000（OK）；行数 1154；状态戳统计：推算×39、代码事实×12、复盘记录·待复现×13
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 9「0. 一句话结论与范围」
- 锚点：36（project_id:path:line 1，path:line 35；已校验 1，有效 0，失效 1，外部未校验 35）
- C/GAP：提及 5/5（C/A：3/3；GAP：2/2）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：42 处（34 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 0

无戳数字示例（前 15 条，共 42 处 / 34 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:7 — `20×`（> R1 修订摘要：修正「八段」与 11 态矛盾（统一 11 态生命周期）；新增 Job/Task 两级与 `JobStep` 前置链、统一 `Reservation`（含 Destination 与 TTL）、八因子 + 有界 ≤20×20 匈牙利匹配（先匹配后移除）、`BlueprintDef`/`Stockpile`/`RecipeDef`、三档建造、）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:11 — `20×`（**一句话**：一件实物在同一 tick 只有一个 `Location`；任何一次移动都留下一条 `Receipt`；任何「预留」都只是带 TTL 的额度且保持 `Location` 原样；工单是 11 态生命周期（§3.1）上的 Job/Task 两级数据；分配先匹配后移除、每批有界（≤20×20，§4.5）；`ops` 以在途窗口入档（§1.5）；一切消）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:105 — `65536 条`（旧条款「`ops` 上限 65536 条、超出淘汰 `op` 最小的那批」不再作为唯一策略。新规则：**保留所有仍在途的 `op`，再保留最近 `W` 条已结算回执**；窗口随存档独立段恢复（`12 §6` 段 11 `jobs_ops`，冻结契约 `C-03/SAVE-11`；BL-C-23 曾建议段 26 `ops_receipts`，段号以 12 章总）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:250 — `08 只`（- `plan`、08 的 `distribute_food` 与市场可售量都读 `disposable`，不再各写 `held - reserved`（08 只引用本函数）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:251 — `40 tick`（- 仓储自动扩容/合并：相邻同 `AcceptFilter` 的堆区在 40 tick 周期合并；容量不足时 `demand` 升高触发新堆区议案（由 08 议案系统落命令）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:261 — `11 个`（原稿标题写「八段」而 `JobPhase` 实有 11 个变体（`Done/Cancelled` 为终态），R1 统一为**单一 11 态生命周期表**（HC-24 / D-07-01），不再保留「八段」表述。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:275 — `1 格`（\| 4 \| `PickUp` \| 领取：`transfer(source -> hand)` \| 距源 ≤1 格且 `held > 0` \| `Hauling`, `ToSource`, `Cancelled` \| 是 \| 回 `ToSource` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:277 — `1 格`（\| 6 \| `HandOver` \| 交接：`transfer(hand -> site/vessel/store)` \| 距目标 ≤1 格且 `free > 0` \| `ToPost`, `Claimed`, `Cancelled` \| 是 \| 带货等或落地 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:338 — `16 tick`（- **解冻**：`pre_reqs` 全部 `Done` 后父作业才从 `Open` 进入可匹配；任一子作业 `Failed/Cancelled` 触发 `ChildFailed`，父作业不删除、写 `Blocked` 并记录 `wake`（如 `SupplyAt`），由 16 tick `JOB_CYCLE` 重试。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:407 — `400 tick`（- **超时回收**：`expires = tick + RESERVE_TTL`（400 tick）；`JOB_CYCLE`（`SYS-0066`）每 16 tick 用环形队列巡检到期项（`expires <= tick` 且非 `Destination`）回收，防死锁；`Destination` 在 job 结束后保留到被新目标替代（`obsolete）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:506 — `16 tick`（- **候选桶**：工单按 `(kind, settlement, chunk)` 入桶；工人按 `(settlement, role, free)` 入桶；每 16 tick 由聚落错相刷新（`SETTLEMENT`，`SYS-0065`）。禁止每 tick 全表过滤（rim-rs `try_issue_job` 反例）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:507 — `20 张`（- **Top-K**：每组只取该 `(priority, kind)` 下最老/最紧急的 ≤20 张单与 ≤20 名空闲工人；不足 20 按实际 n×m 建矩阵，空位填 1。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:512 — `40 tick`（- **抢占冷却**：同一工单 40 tick 内不得被同一人重复抢占（§3.3）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:679 — `20%`（\| Saw \| 铁器 \| 建造 \| 木料需求 −20% \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:760 — `0.2 格`（\| Canoe \| 独木舟 \| 1 舱 × 4 \| 1 \| 0.2 格/步 \| 20 \|）

问题清单：

- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/07-劳动建造与物流.md:1044 — 失效锚点 10-project-porcupine JobQueue.cs:114-153（file_missing）

### 08 — 08-文明经济与政权.md

- 字数：17539 / 下限 7000（OK）；行数 1390；状态戳统计：推算×3、代码事实×25
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 8「0. 一句话结论与范围」
- 锚点：39（project_id:path:line 22，path:line 17；已校验 22，有效 13，失效 9，外部未校验 17）
- C/GAP：提及 10/10（C/A：5/5；GAP：5/5）
- 跨章引用：0 处，失效 0；内部链接：18 处，失效 14
- 无戳数字：110 处（81 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 5

无戳数字示例（前 15 条，共 110 处 / 81 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:4 — `18B`（> 落点：`wb_sim::settlement`、`economy`、`tech`、`culture`、`faith`、`language`、`realm`、`diplomacy`、`motion`、`war`、`territory`、`chronicle`；数据表在 `wb_data`（`tech.ron`、`stock_policy.ron`、`job）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:10 — `4000 tick`（**一句话**：文明层以「具名名册 + 派生聚合」为唯一事实；经济按 **T0 库存补货 → T1 聚落市场（16 商品定长 `GoodMap`、Q12 定点供需反馈价）→ T2 `Coin` 普通商品与价差商队 → T3 税—国库—稳定度** 分层推进（**不做一般均衡**、**运行期必须 tick**）；领土用 **`Chunk.owner`（Realm）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:13 — `16 B`（**非目标（不做什么）**：不做一般均衡、央行、汇率、完整货币工资（P0-4：粮本位起步，`Coin` 为普通商品）；不做逐格文化/宗教场；不做每格 prominence 向量；不向 16 B 热层新增任何字段；不做链式附庸；不把「抽象接触战」当终版；省份/城邦联盟/党派为 M12+ 可选，首版不做；神话生物物种表归 05/20/21，08 只留信仰与战争接）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:43 — `16B`（\| `Settlement`/`Derived`/`Market`/`GoodMap`/`Treasury`/`TaxLedger` \| 16B \| ✓ \| `Derived` 的成员集与人口可重算，但入档以便对账；`Market` 价格/置信度/期望概率入哈希 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:46 — `18B`（\| `TerritoryChunk.settlement_owner` \| 18B \| ✓ \| 仅含聚落/声索的块分配；**`dist` 不落盘、不入哈希**，读档/`rehydro` 后重算（BL-C-04） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:47 — `08 只`（\| `Chunk.owner`（RealmId） \| 18A 热层 \| ✓ \| 定义与偏移见 `CONTRACTS-R0` §1.2，08 只写算法 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:55 — `5 B`（\| C-01 每格字节预算 \| 删除旧 §10 的每格 +5 B；`settlement_owner` 入暖层稀疏 `TerritoryChunk`、`dist` 不落盘、不向 16 B 热层加字段 \| §0.3、§10.1 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:58 — `08 只`（\| C-13 图层数量三套 \| 11 为图层总表唯一 owner；08 只声明数据源（疆域三档 + 忠诚/战争/贸易/科技/饥荒；市场/信仰/稳定度为 M12+ 候选） \| §11 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:60 — `08 只`（\| GAP-05 神话生物生态位 \| **不做 + 理由**：物种/状态机 owner 为 05/20/21；08 只提供 `Faith.deity/forms` 与 `HolyWar`/讨伐议案的稳定 ID 引用与解析断言 \| §4.2、§8 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:62 — `2B`（\| GAP-07 市场/价格/贸易/税收/国库 \| T1 `Market`（16 商品 `GoodMap`、Q12 价、置信度、双概率）+ T2 `TradeRoute`/`Coin`/关税/工资 + T3 税—国库—稳定度；不做一般均衡 \| §2B、§2C、§2D \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:97 — `40 tick`（`recompute` 遍历 `roster.alive_ids()`（`PersonId` 升序），把 `home` 家庭的 `settlement == Some(sid)` 者插入 `BTreeSet`；`population = members.len()`；`housing_capacity` 由完工且耐久 > 0 的 `House` 容量求和；`）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:116 — `400 tick`（1. **声索/核心区**（每 400 tick，即年，由 `PLANNING`/`REALM` 只读预计算）：用 §10.5 的 FMG 式预算扩张内核（`FlatQueue` 最小堆 + 每格边际成本 + 总预算）为每个聚落计算可扩张腹地（只到有水源、食物、可达、非他国核心的格），得到候选新镇址 `colony_sites`（按分数降序，**间距 ≥ 2）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:117 — `1 年`（2. **实际建镇**：门槛全满足才发起——母城人口 ≥ 96、存粮 ≥ 1 年余粮、科技 ≥ 2（`derived.tech` 已解锁数）、住房容量有富余、至少 3 户愿意迁出（06 家庭意愿）；随后由 06 `depart/arrive` 真实搬人、搬粮、建镇；新镇 `civil` 继承母城政权，文化/信仰/语言按 §4 继承（低一级或同源）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:133 — `08 只`（权重取自 R-HL §4.2 的建议式【本稿推断，待验证】；`site_score` 定义归 06，08 只引用。**里程碑**：M9 仅实现"选址评分只读展示 + 06 迁居落地"；M12 起政权主动拓荒（`Colony` 迁徙类型，§1.3）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:149 — `40 tick`（- `Demography` 每 40 tick 在 `recompute` 内由名册与 06 事件（`Birth`/`Death`/`depart`/`arrive`）汇总；**只读派生**，不另设人口数字事实。年龄组按 `age`（400 tick/年）分桶，`age_cohorts` 五桶之和必须等于 `pop`（`demography_sums_to）

问题清单：

- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:150 — 失效锚点 03-worlds TerrainCell.cs:390-451（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:353 — 失效锚点 25-fantasy-map-generator states-generator.ts:733-736（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:356 — 失效锚点 08-dwarfcorp DwarfAI.cs:458-528（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:379 — 失效锚点 33-zhulu-rebuild StabilityManager.cs:20-21（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:384 — 失效锚点 33-zhulu-rebuild StabilityManager.cs:173-175（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:467 — 失效锚点 03-worlds Cultures/CellCulture.cs:273-404（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:540 — 失效锚点 03-worlds Languages/Language.cs:265-340（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:556 — 失效锚点 33-zhulu-rebuild Scripts/.../ZhuluChineseNamePatches.cs:13-123（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:647 — 失效锚点 33-zhulu-rebuild StabilityManager.cs:173-176（file_missing）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:43 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:55 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:1026 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:1321 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:1352 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:178 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:214 — Markdown 链接目标不存在：../industry.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:253 — Markdown 链接目标不存在：../research/politics-research.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:426 — Markdown 链接目标不存在：../industry.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:500 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:500 — Markdown 链接目标不存在：../research/settlement-chains.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:500 — Markdown 链接目标不存在：../research/politics-research.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:590 — Markdown 链接目标不存在：../realms.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:822 — Markdown 链接目标不存在：../research/politics-research.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:888 — Markdown 链接目标不存在：../research/settlement-chains.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:990 — Markdown 链接目标不存在：../research/politics-research.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:990 — Markdown 链接目标不存在：../realms.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:1070 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md:1070 — Markdown 链接目标不存在：../research/current-architecture.md

### 09 — 09-寻路与空间索引.md

- 字数：15944 / 下限 4000（OK）；行数 1196；状态戳统计：推算×32、代码事实×21、原型实测×13
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 9「0. 一句话结论与范围」
- 锚点：72（project_id:path:line 0，path:line 72；已校验 18，有效 18，失效 0，外部未校验 54）
- C/GAP：提及 4/4（C/A：2/2；GAP：2/2）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：155 处（79 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 2

无戳数字示例（前 15 条，共 155 处 / 79 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:3 — `06 人`（> 文档版本: v0.2（R1 初融） \| 最近修订: 2026-12-17 R1 \| 主责: R1-CH09 \| 上游: 03 世界生成与地形、05 生物与神话生物 AI、06 人类个体与家庭、07 劳动建造与物流、12 确定性存档与重放、13 性能工程与基准 \| 下游: 02 类型登记簿、05、07、10、11、12、13、26）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:5 — `8×`（> 保留基线（2026-12-17 R1 修订）: 保留「`wb_path` 不依赖 `wb_world`、`Reach::Unknown≠No`、`KnownGrid` 个人知识、8×8 CSR + 覆盖层、局部 A*、反向流场、32×32 分区、`RouteCache` 三重校验、12 项测试」；旧条款只改名/补写，不删除（见「决策记录」）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:6 — `8 ms`（> R1 变更摘要（D-06、C-06、C-07、GAP-09、GAP-13、GAP-P17）: 补齐「每块存在位图 + 每格占用表」；A* 增 `poll` 分帧/取消与固定工作量预算；流场补「只服务同目标群体、发布式只读 `Arc`、固定节点数分帧」；新增 `PathQueue` 请求调度、预算耗尽状态机与降级梯；三类失效源分离（地图修订 / 临时阻断 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:11 — `8×`（**一句话结论：主索引用 8×8 空间桶 CSR + 每块每层存在位图 + 每格占用表（四叉树/BVH 只留给物理宽相位）；寻路用「直连/缓存快路径 → 局部 A* `poll`（默认 384、硬上限 2048、单片 64 扩展）→ 共享目标反向流场（只服务同目标群体，发布式只读 `Arc`）→ 32×32 分区连通 + Portal 粗图」三层，由 `Pa）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:13 — `8×`（- **原引言（保留，2026-12-17 R1 修订）**：为 2000 具名个体 + 数万生物提供**确定性**、**有预算**、**可失效**的移动查询：8×8 空间桶做近邻，三个互不替代的查询回答"看得见 / 到得了 / 够得着"，局部 A* 走短线，反向流场服务共享目标，32×32 分区分层长途走远路，缓存按修订号失效，个人只按自己知道的图规划。全）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:51 — `9.2 MiB`（\| `CACHE_COMPS_2048` \| 4096 项（≈9.2 MiB） \| 2048² 推荐值：每 (profile, layer) 有 4096 分区，1024 项不够（§7.3） \| [本稿推断，待验证 GAP-P10] \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:65 — `8×`（\| `SpatialIndex`/`BlockPresence`/`Occupancy` \| 09 \| 8×8 CSR + 覆盖层 + 块位图 + 格占用 \| 否（派生，读档重建） \| 否 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:73 — `32×`（\| `PartitionGrid`/`Portal` \| 09 \| 32×32 分区连通与门户 \| 否（派生） \| 否 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:85 — `8×`（**定位（D-06）**：规则瓦片世界的实体存在/范围/最近邻查询以 **8×8 网格桶 CSR（按层）+ 覆盖层 `delta/gone` + 每 32×32 块每层存在位图 + 每格占用表** 为主线；四叉树/BVH 只用于物理宽相位与非均匀几何（抛射物、碰撞、多边形），**不**用于实体业务查询（专题 07 冲突 5）。反例：`06-rim-rs` 的）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:115 — `32×`（- **每格占用表**：`Occupancy` 保证"同层同格唯一"，与 05「同层同格唯一占用」对齐；移动提交（阶段 6）与 `SpatialIndex::moved` 在同一事务内写（与 02 §3.3 / 07 的删除链同步）。`ground` 常驻；其余层按 32×32 块懒分配（无实体层零成本；Cave/Sky 天然稀疏）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:116 — `16 个`（- **每块位图**：`BlockPresence` 以 16 个 `u64` 覆盖 32×32=1024 格；`any_in_block(layer, cx, cy)` O(1) 判空，供矩形/环查询跳过空块、LOD/渲染/感知粗筛复用（只读）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:246 — `96 B`（> 口径：位图与占用表均为**派生**（读档/读图后由实体表重建，不入档、不入 `world_hash`）；`starts`/`ids` 随实体数增长，`BlockPresence`/`Occupancy` 随地图尺寸增长。上述三处勘误（96 B/chunk、64 KiB、A* scratch 未计）已列入回执 `open=`，请 13 章 owner 同步）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:273 — `15 种`（- `Profile` 的**结构**由本章 owner；**数值**来自数据内容（`creature.ron` 的 `Moves(...)`/`Perception(...)`，20 章 / `wb_data` 负责 schema 与校验）。新增物种只填表，不改寻路代码（对照 `08-dwarfcorp` 的 15 种 `MoveType` 能力表，`re）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:379 — `7 条`（`is_inland_river(x, y)` 由 `wb_world::hydro` 提供：`flags.FRESH != 0 && river_class(flow_dir, gen_t) >= RiverClass::Trunk`（R0 `C-01/H-10A`、BL-C-03 第 7 条；旧稿 `flow_dir & 0x1F >= 12` 删除）；）
- 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:383 — `26 条`（\| 生境（26 条口径，见 BL-C-21） \| Ground \| Water \| 备注 \|）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:684 — [old-12ms-flowfield] 流场 12 ms — 旧数字：12 ms 流场预算（12-mindustry）不得当现行口径
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/09-寻路与空间索引.md:849 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 10 — 10-渲染与像素美术.md

- 字数：26614 / 下限 6000（OK）；行数 1218；状态戳统计：前作实测·现行×3、旧构建（含·旧规则）×1、推算×47、代码事实×190、复盘记录·待复现×1、未找到依据×2
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 7「0. 一句话结论与范围」
- 锚点：3（project_id:path:line 0，path:line 3；已校验 0，有效 0，失效 0，外部未校验 3）
- C/GAP：提及 7/7（C/A：4/4；GAP：3/3）
- 跨章引用：2 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：541 处（205 行）；【未找到依据】：1（疑似当事实 0）；术语/禁用命中：error 0 / review 4

无戳数字示例（前 15 条，共 541 处 / 205 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:3 — `13 天`（> 文档版本: v0.2（R1 初融） \| 最近修订: 2026-12-17 R1 \| 主责: R1-CH10 \| 上游: 00（铁律 1/2/5、常量）、01（W1–W6、H4、U5）、02（§4 快照差量、§6 视图层、`CHUNK = 32`、§6.3 边界）、03（26 生境）、04（`state`/`water`）、19（24 元素）、21（13 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:9 — `16 px`（**一句话结论：画面是已提交快照的纯函数；渲染只读 `WorldView` / `FrameDelta` / `FxEvent`，以「状态增量为主、语义下行为辅」投影世界，用 16 px/格 + 640×360 虚拟画布 + 自研像素相机/分块瓦片/单 pass 2D 光照实现「低像素密度、高内容量、强轮廓」的像素观感，用一套唯一 LOD 阈值（远<4、中 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:11 — `16 px`（- **本章 owner**：渲染管线与 `RenderLayer`；`FrameContract`（渲染侧单一字段表）与缓存失效矩阵；渲染 LOD 阈值（唯一来源，C-17）；像素完美相机/虚拟画布/缩放档；2D 光照/昼夜/季节/天气视觉；动画消费与事件帧；像素美术圣经（16 px/格、P01–P64、描边、命名、Aseprite 图层、20 项检查表））
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:13 — `640×`（- **R1 修订摘要（2026-12-17）**：① 调色板去重 P60 → `#ff3b30`，64 色唯一（C-21）；② 过渡帧由「两两 ×4 = 1,300」改 dual-grid `26×16 + 141 + 24 = 581` 帧；③ LOD 阈值收敛为 §4 唯一表并删除旧稿 §9.3 档位表的第二套阈值；④ 新增 640×360 主画布 /）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:37 — `4×`（\| 时间三源 \| 模拟时间（位置插值、太阳相位）、显示时间 `DisplayClock`（步态、循环、闪烁，限速 4×）、真实时间（即时特效/UI 过渡） \| 高倍率闪动、暂停漂移 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:40 — `2 px`（\| 2D 边界 \| 不做 3D 几何/透视/深度图；允许 2D 法线光照、视差、体积光/雾（high）、Bloom（半径 ≤2 px）（C-18） \| 偏离像素风、成本失控 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:44 — `11 层`（**脚点** = 实体与地面接触的世界坐标，其 `y` 即排序键；**锚点** = 精灵图内脚点的像素坐标（来自 Aseprite slice pivot）；**显示比例** `px_per_cell` = 每格在渲染目标上的像素数（§4.3 取 `{2,4,8,16,32,48}`）；**批次** = 一次 draw call；**脏块** = `chun）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:50 — `250 ms`（- **真实时间**：仅 UI 过渡（150–250 ms）、提示、即时特效；不参与模拟与基准动画相位。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:122 — `8 次`（\| L1 \| 装饰 \| 草簇、花、卵石、芦苇、小石堆 \| `veg`、`biome`；位置 `hash(world_seed, cell, salt)` \| 实例化四边形 + 顶点风摆 \| 不消耗模拟随机；同屏同变体重复 ≤8 次（12×12 格窗口） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:124 — `5 位`（\| L3 \| 水面 \| 海、湖、河、冰面、岸边泡沫、熔岩视觉 \| `water`（分米）、`state` 冰位、`flow_dir` 低 5 位等级 \| 与 L0 共用顶点 + 水面子索引 + 水材质 \| 水下地面仍绘制，按深度压暗 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:126 — `48 B`（\| L4 \| y 排序实体 \| 建筑立面、树干、人、动物、船、工地、尸体 \| `entity_changes`、`StructureEvent`、建筑/工单快照 \| 内置 `Sprite` 或 48 B 实例批次；按脚点排序 \| 见 §3.4 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:127 — `60%`（\| L5 \| 树冠/屋顶覆盖 \| 树冠、屋顶、城墙垛口 \| 同 L4 的遮挡体 \| 覆盖精灵，不透明度 0.92 \| 被遮挡 >60% 的选中对象降为 0.45（§3.6） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:183 — `2 px`（\| `atlas_entities` \| 人、动物、树、建筑、工地、船 \| 1024² / 2048²+1024² / **4096²** \| 2 px \| 法线另计（`_n`，RG8）；high 仅本页用 4096²（M-03③） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:184 — `2 px`（\| `atlas_terrain` \| 基瓦、dual-grid 角块、blob、装饰、泡沫、水面 \| 1024² / 2048² / 2048² \| 2 px \| 含 `atlas_terrain_n` 法线 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:185 — `1 px`（\| `atlas_fx` \| 粒子、烟、火、浪、天气条带 \| 512² / 1024² / 1024² \| 1 px \| 无 mipmap；全屏天气/核爆不烘焙（§5.10 PF-09） \|）

问题清单：

- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:56 — 【未找到依据】出现（已有限定语境，人工确认）：本章所有新增/改动的数字、阈值、预算、常量带 DR-04 六档戳 + 行内锚点：`【代码事实】`（源码/配置/工件/权威文档事实）、`【推算】`（公式推导、未实测）、`【前作实测·现行】`、`【旧构建】`、`【复盘记录·待复现】`、`【未找到依据】`（不得当事实）。**原型数字**（`prototype/render-demo/results/`）一律标 `【代码事实】[原型未迁移]` 并写主机/
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:235 — [camera-lod-mention] 相机、缩放与 LOD — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:243 — [camera-lod-mention] 相机/实体吸附）用于 LOD — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:1099 — [camera-lod-mention] 相机只影响渲染 LOD — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/10-渲染与像素美术.md:1209 — [camera-lod-mention] LOD 的区别是什么？相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）

### 11 — 11-UI与图标设计规范.md

- 字数：15571 / 下限 4000（OK）；行数 1218；状态戳统计：前作实测·现行×2、推算×7、代码事实×17
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 7「0. 一句话结论与范围」
- 锚点：46（project_id:path:line 6，path:line 40；已校验 19，有效 15，失效 4，外部未校验 27）
- C/GAP：提及 7/7（C/A：4/4；GAP：3/3）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：217 处（98 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 1

无戳数字示例（前 15 条，共 217 处 / 98 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:9 — `173 个`（本章是**面板字段（`PanelField`）、图层总表（`LayerId`，唯一 owner）、图标/主题/字体规范、输入与撤销 UI、`bevy_ui` 实现（0.20.1）与调试面板（F3）**的 owner 章。一句话：**玩家 UI 用 `bevy_ui`（0.20.1，或已有 0.18 代码时精确锁 `=0.18.1`），调试用 `egui`（仅）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:10 — `8 B`（范围：§1 只读窗口与命令通道；§2 布局；§3 面板（对齐 08 字段）；§4 图层总表与数据可视化（含调试数据视图：海拔/温度/湿度/资源/文化/冲突/疆域）；§5 图标规范与注册表派生流水线（含 41 项必装神力图标清单）；§6 主题、字体与无障碍（含色盲）；§7 输入、暂停与撤销；§8 Bevy 实现（0.20.1 重写，含 F3 调试面板与 egu）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:11 — `1440×`（非目标：不定义模拟字段与 `PowerOp`/`PowerDef` 参数（分别见各 owner 章与 21 §4）；不定义图层数据源算法（03/04/08/10）；不定义撤销机制（12 §9）；不定义图标美术素材规格的像素级细则（25 章）；不把外部控制面（MCP 式）写成 MUST（GAP-12，仅开放问题）。布局尺寸（1440×900 基准、顶栏 40 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:20 — `100 次`（\| 只读优先 \| 图层、选择、悬停、面板全部只读快照（`WorldView`）；只有明确操作才发 `Command` \| 切换图层 100 次，`world_hash` 不变（§4.2） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:21 — `60 秒`（\| 实测倍率 \| 速度条显示请求值与 60 秒窗口实测值 \| 长跑 60 s 比值（§2.4） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:52 — `1 tick`（\| 逐步 \| `.` 或步进按钮；每按一次推进 1 tick，并保持暂停 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:53 — `100×`（\| 倍率按钮 \| 1/2/5/10/25/50/100×，互斥（快捷键 `1`–`7`） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:54 — `60 秒`（\| 实测值 \| `实测 37.2×`，取 60 秒滑动窗口（`ticks_done / secs / 10.0`，10 tick/s = 1×） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:90 — `5 s`（\| 覆盖层烘焙 \| 切层/`revision` 变化/动态层每 5 s 节流；静态层仅脏时重烘；**绝不每帧逐格** \| [主题 19 P6/C12]；`11-porcupine-fork` `OverlayMap.cs:243-300` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:91 — `1 s`（\| 小地图 \| 地形 1 s、覆盖层 100 ms 节流（176 px 原型口径）；本作 200×200 沿用同节流 \| [主题 19 P6]；`01-ashfolk` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:96 — `16.6 ms`（UI 不计入模拟单步预算（13 §1.3 `PB-01…PB-04` 单步 P95 不含渲染）；渲染独立帧预算 16.6 ms/帧 @60 FPS（集显 ≥30 FPS）见 13 §1.3 与 PERF_BUDGET §3.4，本章只引用、不复制第二套预算（C-16）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:136 — `160 px`（左栏「关闭」是 UI 状态（`LayerState::None` = 自然地貌），**不是图层**（§4.1；C-13）。左栏分「环境」「文明」两组（或两个标签页），在 160 px 宽内竖排 12 层 + 关闭；760×1024 以下收为 48 px 图标列/抽屉（§2.7）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:149 — `400 tick`（\| 时间 \| 年、季、日、时段 \| `年3 春 · 第4日 · 白昼` \| `tick` 换算（400 tick/年、`DAY_TICKS=240`） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:192 — `360 px`（- **右侧面板**：宽 360 px（1440 基准），可折叠为 44 px 图标条。观察器与聚落/政权面板共用容器，标题栏「观察器 · 姓名」或「聚落 · 名称」，右上角「定位」「跟随」两个按钮。首屏必须直接回答七个问题（§3.1）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:197 — `200×`（\| 尺寸 \| 200×200 px（1440），160 px（1024），128 px（760），隐藏（≤390） \|）

问题清单：

- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1113 — 失效锚点 33-zhulu-rebuild:Scripts/.../KingdomStateVm.cs:16-17（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1115 — 失效锚点 31-neomodloader:TabManager.cs:23-48（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1119 — 失效锚点 11-porcupine-fork:OverlayMap.cs:243-300（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:1119 — 失效锚点 04-songs-of-foss:sote/.../map-modes.lua:18（file_missing）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/11-UI与图标设计规范.md:910 — [camera-lod-mention] LOD 档位、相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）

### 12 — 12-确定性存档与重放.md

- 字数：13847 / 下限 5500（OK）；行数 739；状态戳统计：原型实测×4
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 7「0. 一句话结论与范围」
- 锚点：53（project_id:path:line 0，path:line 53；已校验 3，有效 3，失效 0，外部未校验 50）
- C/GAP：提及 7/7（C/A：6/6；GAP：1/1）
- 跨章引用：1 处，失效 0；内部链接：17 处，失效 13
- 无戳数字：142 处（72 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 6

无戳数字示例（前 15 条，共 142 处 / 72 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:18 — `10 tick`（\| 逻辑刻（tick） \| `Tick(pub u64)`，从 0 起单调递增；10 tick/s = 1×（100 ms/刻）；400 tick = 1 年；`DAY_TICKS = 240`。倍速＝每帧多跑整数 tick，不改 dt（DR-05；T02/T05/T06）。 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:19 — `8 个`（\| 阶段（Phase） \| 一步内的 8 个固定阶段，顺序即 `Phase` 枚举判别值（〔R0:C-02/STAGE-01..08〕）；`Publish` 是阶段 8 的 I/O 子步，不是第 9 阶段。 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:33 — `5 步`（\| D2 \| 改变分批长度（1/2/5 步成批）不改变结果 \| `replay_batch_1_2_5` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:41 — `10×`（\| D10 \| **速度/暂停不变性**：1×/10×/25×/100×（尽力）与暂停-恢复，同 tick `world_hash` 相等；`Speed`/`Pause` 只改墙钟节奏、不进 `world_hash` \| `speed_invariance` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:56 — `256 格`（**量化入哈希**：`world_hash` 只吃热层字段、暖层稀疏数组、实体表稳定 ID 与**定点化**字段；`f32` 坐标/需求若存在于视图派生列，必须先量化为 Q16.16 或 1/256 格再入哈希；静态/单测门禁 `hash_quantized_f32_forbidden` 扫描 `wb_sim`/`wb_path`/`wb_world` 的裁）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:61 — `4 ms`（模拟线程独占 `World`，一步固定八段（与〔R0:C-02/STAGE-01..08〕一致；旧草案阶段 2 拆 2a/2b 已入 R0）。并行阶段只读共享状态、只写私有缓冲；串行阶段是唯一写入者。**逻辑调度一律用固定工作量预算（节点数/条数/块数），墙钟预算（4 ms/步等）只作验收目标与遥测/UI 守卫**（C-06；PB §0.3）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:66 — `32×`（\| 2 \| 环境 `Environment` \| 地图、气候场、`Burns`、`HeatSources` \| 地图脏格、暖层、元素层（2b） \| 按 32×32 块（`rayon`，只读旧写己新） \| `FIRE`、`WATER`、`ELEM`、`AIR`、`HEAT`、`WEATHER`、`HAZARD`、`CLIMATE`、`INTEGRATE` \| ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:88 — `40 tick`（\| 经济周期（每 40 tick，`ECONOMY`） \| 阶段 6 结束前已入仓库的货 \| 阶段 6 之后入账的货归下一周期 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:89 — `40 tick`（\| 议案复核（每 40 tick，`REALM`） \| 阶段 7 开始时的支持者名单 \| 阶段 7 内迁出的代表本轮仍计票，下轮剔除 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:91 — `16 tick`（\| 疆域重算（每 16 tick，`TERRITORY`） \| 阶段 7 开始时的聚落集合 \| 阶段 7 内新建的聚落下轮才参与 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:92 — `400 tick`（\| 年度账本（每 400 tick，`YEAR_LEDGER`） \| 阶段 7 开始时已归档的 `Fact` \| 阶段 8 才归档的死亡事件归下一年 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:94 — `40 步`（> 前作证据：[current-architecture.md](../research/current-architecture.md) 记录"设工队在第 40 步交付，城镇在这一步的经济结算里仍按交付前库存决定饥荒"与"刚出现的危险也不会自动中断此前已结算的工序"。本项目把保管放阶段 6、结算放阶段 7，并把每类截止点写成可断言规则（阶段 7 只读「本步）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:98 — `400 tick`（`AUTO_SAVE`（〔R0:C-02/SYS-0078〕）只排进固定**游戏时间**的时间轮（默认每 400 tick，即 1 世界年），`due = tick % period == 0`；禁止按墙钟/帧数触发（前作 Widelands `game.cc:878-881` TODO 为反例）。时间轮桶数用 4096（卷 03 口径，待 02/13 统一）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:140 — `5 只`（**`salt` 是固定标签，不是计数器**（C-09；〔R0:C-02/HASH-01〕）：每个调用点一个固定 `salt = SaltTag as u64`（常量枚举，登记在各章常量表，如 `TAG_HIT=1, TAG_BITE=2, TAG_CRIT=3`）；同一次调用内多次抽样直接在同一 `Rng` 值上顺序推进（`Rng.s` 即局部流，与遍历顺）
- 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:186 — `5 步`（\| `replay_batch_1_2_5`（D2） \| 同种子分别按 1/2/5 步成批执行 \| 三者哈希相同 \|）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:324 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:324 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:338 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:451 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:491 — [old-16b-manual] 16B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:625 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:94 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:153 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:249 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:289 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:371 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:411 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:541 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:650 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:651 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:653 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:654 — Markdown 链接目标不存在：../research/current-architecture.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:657 — Markdown 链接目标不存在：../simulation.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:657 — Markdown 链接目标不存在：../realms.md

### 13 — 13-性能工程与基准.md

- 字数：19095 / 下限 5000（OK）；行数 884；状态戳统计：前作实测·现行×7、旧构建（含·旧规则）×15、推算×24、代码事实×5、复盘记录·待复现×1、未找到依据×6、原型实测×33
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 8「0. 一句话结论与范围」
- 锚点：21（project_id:path:line 0，path:line 21；已校验 0，有效 0，失效 0，外部未校验 21）
- C/GAP：提及 8/8（C/A：4/4；GAP：4/4）
- 跨章引用：1 处，失效 0；内部链接：5 处，失效 0
- 无戳数字：425 处（129 行）；【未找到依据】：6（疑似当事实 0）；术语/禁用命中：error 0 / review 9

无戳数字示例（前 15 条，共 425 处 / 129 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:12 — `16 B`（本章覆盖：① 四口径测量口径与四档（512²/1024²/2048²/压力）×内容档（C0/C1/C2）预算总表（`PB-01…PB-04`）；② 8 阶段预算分解（`PB-05`）与内存分层口径（`PB-06`，16 B/格**热层** + 暖层 + 冷层）；③ 活跃块 / 分频 / 远区积分形式化与 LOD；④ 全项目分频注册表（`FD-xx`）；⑤ 热）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:33 — `10 tick`（模拟独占一个模拟线程（`〔R0:C-03/CRATE-09〕`，线程模型见 02 §4），倍速只是「每帧多跑整数 tick」，不改 `dt`（`〔R0:C-02/STAGE〕`）。1× = 10 tick/s → 每 tick 墙钟 100 ms（DR-05；`〔R0:C-04/TIME-01〕`）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:37 — `100 ms`（\| 1× \| 10 \| 100 ms \| 留给读档、首次生成等一次性开销 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:38 — `10×`（\| 10× \| 100 \| 10 ms \| 必须稳定（《01》§3）；`〔R0:C-04/TIME-02〕` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:39 — `25×`（\| 25× \| 250 \| 4 ms \| 与 1024² 默认档单步 P95 目标相同，是设计上限 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:40 — `50×`（\| 50× \| 500 \| 2 ms \| 需活跃块 + 分频把远区成本压到近零 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:41 — `100×`（\| 100× \| 1,000 \| 1 ms \| 尽力：只对活跃块精算，其余积分推进，HUD 报实测倍率 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:43 — `100 ms`（- **不要把 100 ms/tick 与 4/8/12 ms 混写**（`〔R0:C-04/TIME-03〕`）：100 ms 是 1× 的墙钟预算；4/8/12 ms 是「能在 25×/50× 稳定跑」的单步设计目标。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:53 — `2 ms`（\| `PB-01` \| 小 \| 512² \| ≤500 \| 5,000 统计群体单位 \| ≤2 ms \| ≤4 ms \| ≥60 FPS \| ≤192 MiB（地形实际 5–6 MiB） \| ≤1 s \| ≤256 MiB \| ≤2 MiB \| C0 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:54 — `4 ms`（\| `PB-02` \| 默认 \| 1024² \| ≤2,000 \| 20,000 统计群体（可展开，非逐人档案） \| ≤4 ms \| ≤8 ms \| ≥60 FPS \| ≤512 MiB（地形实际 18–22 MiB） \| ≤3 s \| ≤1 GiB \| ≤8 MiB（需地形压缩，GAP-P13） \| C1 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:55 — `8 ms`（\| `PB-03` \| 大 \| 2048² \| ≤8,000 \| 80,000 统计群体 \| ≤8 ms \| ≤16 ms \| ≥60 FPS \| ≤1 GiB（地形实际 72–90 MiB） \| ≤8 s \| ≤2 GiB \| ≤32 MiB（需压缩） \| C2 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:56 — `12 ms`（\| `PB-04` \| 压力 \| 2048² \| ≤20,000 \| 200,000 **抽象人口**（仅本档，HUD 显式标注） \| ≤12 ms（尽力） \| ≤24 ms \| ≥60 FPS \| ≤2 GiB（地形典型 72–90 MiB） \| ≤15 s \| ≤4 GiB \| ≤64 MiB \| C2 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:59 — `30 FPS`（- 集显目标：默认档 1× ≥30 FPS（33.3 ms/帧），画质档位自动降到「中」或「低」（§9）；独显 1× ≥60 FPS（16.6 ms/帧）为渲染独立帧预算（§7，`〔R0:C-04/TIER-05〕`）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:68 — `1,000`（\| `PB-07a` \| C0 \| 40（首批） \| ≈1,000 \| 小 \\| 默认起步 \| 草案现状；首批 40 保留为 `content/creatures/batch1/`（见 04/20 章） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:69 — `5,000`（\| `PB-07b` \| C1 \| 150（二批） \| 5,000 \| 默认 \| 量产验证档 \|）

问题清单：

- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:28 — 【未找到依据】出现（已有限定语境，人工确认）：- **数字戳规则（DR-04 / PERF_BUDGET §0.2）**：前作数字按六档主戳 `【前作实测·现行】/【旧构建·旧规则】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】` 并附 `EV-xx`；本项目原型实测统一戳 `【原型实测·开发机】`（对应 `evidence-ledger.md` §7.1 的 EV-P 号段，原型阶段不属于前作六档；正文出现时一律带 `EV-
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:166 — 【未找到依据】出现（已有限定语境，人工确认）：- **不得与 EV-02 混引**：另一套旧构建 bench 表（EV-02，`【旧构建·旧规则】`，`E:/worldbox/开发文档详细版.md:404-412`）为 512²/10,000：198.08 FPS、P50/P95 0.9/1.6 ms、峰值 83.14 MiB；1024²/50,000：111.09 FPS、2.5/4.0 ms、89.31 MiB；2048²/200,000
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:443 — 【未找到依据】出现（已有限定语境，人工确认）：- **前作代码事实（`【代码事实】`，EV-30）**：`E:/worldbox/docs/agents.md:39` 每次最多 96 步只取下一格；`:51` 路线缓存 2048 条、路点与依赖编号合计 524,288 上限、连通分量缓存 1024 项。前作草稿中的 WorldBox 外部数字（「单次 A* 25–80 µs」「社交/跟随类寻路近四成」「单帧约 10% 单位执行 AI」）在调研
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:731 — 【未找到依据】出现（已有限定语境，人工确认）：\| 软件渲染「掉帧」 \| EV-24：前作 `strata` 仅有软件渲染检测正则与冒烟启动参数（`quality.ts:74`、`verify-strata.cjs:53`，`【代码事实】`）；「SwiftShader 掉帧」无任何帧时间实测（`【未找到依据】`） \| 无实测，旧稿误当论据 \| 保留「`software_renderer` 单独报告、不合并」规则；删除「前作掉帧」论据；§9 最低
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:861 — 【未找到依据】出现（已有限定语境，人工确认）：\| `O-13-06` \| EV-01 与 EV-02 两套 bench 不一致原因；`R:\experiments\baseline\scale.jsonl` 缺失（EV-27） \| `【未找到依据】` \| R2 \| 找到原始文件或同构建复跑后写差异说明；维持两套不混引 \|
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:862 — 【未找到依据】出现（已有限定语境，人工确认）：\| `O-13-07` \| EV-30 中 WorldBox 外部数字（A* 25–80 µs、社交/跟随近四成、单帧约 10% 单位执行 AI）无出处，已从本章删除 \| `【未找到依据】`（EV-30） \| 17 章调研索引 / R2 \| 回读 WorldBox 调研 `REPORT.md` 补 `[依据: …]` 或永久删除；严禁写「前作实测」 \|
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:12 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:76 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:78 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:84 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:760 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:803 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:806 — [camera-lod-mention] LOD 非相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:878 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:878 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 14 — 14-测试与验证策略.md

- 字数：19922 / 下限 5000（OK）；行数 938；状态戳统计：前作实测·现行×13、旧构建（含·旧规则）×16、推算×7、代码事实×3、未找到依据×1、原型实测×2
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 8「0. 一句话结论与范围」
- 锚点：14（project_id:path:line 0，path:line 14；已校验 0，有效 0，失效 0，外部未校验 14）
- C/GAP：提及 5/5（C/A：2/2；GAP：3/3）
- 跨章引用：1 处，失效 1；内部链接：5 处，失效 0
- 无戳数字：203 处（112 行）；【未找到依据】：1（疑似当事实 0）；术语/禁用命中：error 0 / review 4

无戳数字示例（前 15 条，共 203 处 / 112 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:5 — `26 种`（> 上游依据：[00 总纲要](00-总纲要.md) 铁律 5/6/9/10；[01 需求与约束](01-需求与约束.md) 各表"验收方式"列与 §8；[02 技术栈与架构](02-技术栈与架构.md) §4–§5；[12 确定性存档与重放](12-确定性存档与重放.md) §1/§10/§13；[13 性能工程与基准](13-性能工程与基准.md) §8）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:19 — `26 种`（命名消歧：测试层写作 `L0/L0'/L1…L7/L8/L9`（R-SA §6.1 命名，本章沿用）；15 章教训写作 `L01…L36` 与根因 `L-xx`，两者不互作 ID。与 26 种子 §1.1 的 T0–T9 为同一组测试的分层别名，映射见 §1.3 表。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:21 — `26 种`（\| 层 \| 别名（26 种子） \| 目的 \| 入口（主） \| 运行时机 \| 成本（`[设计估算]`） \| 失败意味着 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:23 — `30 s`（\| **L0 属性测试** \| T1 \| 句柄/世代、空间索引 vs 穷举、A* vs Dijkstra、流场 vs Dijkstra、`OrderKey` 全序、`stream()` 同键同值异键低相关、分频 `due()` 与串行逐 tick 等价、规则 `when` 求值无 panic \| `cargo test -p wb_core -p wb_pa）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:24 — `30 s`（\| **L0' 快照测试** \| T2 \| RON 校验错误文本、事件日志片段、A* 路径、tick trace、存档头部/段布局、`world_hash` 稳定值 \| `insta 1.49.0`（`.snap` 入仓，CI `INSTA_UPDATE=no`） \| 每次提交 \| ≤30 s \| 输出意外变化（须显式 `cargo insta review）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:25 — `60 s`（\| **L1 单元** \| T0（部分） \| 纯函数与数据结构：随机流、`Table`、`custody::transfer`、RON 校验、`CellFields` 尺寸/偏移、A*、流场 \| `cargo test -p wb_core -p wb_data -p wb_sim` \| 每次提交 \| ≤60 s \| 局部逻辑错 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:27 — `400 步`（\| **L3 守恒不变量** \| 并入 T0/T4/T5 \| 人口、物料、物种、营养四本账每步成立；新增预留/空间索引/LOD/身份不变量（§3） \| `debug_assert!` + `--audit N`（`--audit-every 400`） \| 每次提交（小世界）、长跑每 400 步、基准末尾 \| 低 \| 有东西凭空产生或消失 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:42 — `310 个`（- 参考先例（均标来源；机制引用不照抄代码）：`13-widelands` `regression_test.py`（无头场景 Lua + 随机隔离 homedir + `--fail-on-errors` + 存档重启循环 + 周期哈希）；`17-project-alice` `tests/determinism_tests.cpp`（双实例逐 tick ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:56 — `26 种`（\| `T01…T30` + `H-01…H-39` \| 06/07/08（H 在 26 索引） \| 06 落地测试 T01–T30；H-01…H-39 为跨 06/07/08 的验收用例号（26 种子 §3.4） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:68 — `26 种`（\| `EV-DEMO-01…06` \| 26 索引 \| demo 剧本聚合编号（对应 26 种子 V1–V6；映射见 §10.3） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:118 — `26 种`（- 五项语义固定为 `observer / tick / action / event / resource_delta`（26 种子 §8.2 与旧稿一致）；期望轨迹由 `fx::expect(name)` 冻结，不得"提高容差"了事。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:159 — `1 线程`（- 校验门：三夹具至少各 1 条断言；`Handwritten` 规则至少被 1 个夹具引用；缺失/空夹具 → `cargo test` 失败（L9）；未触发规则（`runtime_only`）列白名单并每版本复核；断言只读稳定 ID/事件/账本，不读槽位；同夹具 1 线程 vs 8 线程决策序列哈希一致。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:197 — `06 人`（- 唯一枚举：`wb_core::death::DeathCause`（纯类型，04 动物与 06 人共用，02 类型登记簿登记一行；变体清单与判别码以 `wb_core::death` 与 04 §6.2 为准，本章不复制定义）。06 八类映射：`Starvation→Starved`、`OldAge→Aged`、`Disease→Disease`、`Vi）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:200 — `400 tick`（- 检验时机：每年切换 `YEAR_LEDGER`（`〔R0:C-02/SYS-0075〕`，400 tick）、读档后、`wb_headless eco-check`；`balance_ok` 任一年为 `false` 即测试失败并 `panic!`；`bucket_overflow == 0`；旧档无账本走"基线重建"分支并写 `LedgerRebuil）
- 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:227 — `1,000 tick`（- 三处检查：① debug 构建每步 `debug_assert!`；② release 长跑每 `400 tick`、读档后、每世界年切换、`eco-check`；③ 基准末尾（`wb_headless bench` 结束前调用 `check`，把布尔与 `details` 写进报告 JSON 的 `invariants` 字段；每 `1,000 tic）

问题清单：

- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:271 — 【未找到依据】出现（已有限定语境，人工确认）：- 旧稿「9600 万」教训已核实为前作源码常量 `limit = 96000000`（96,000,000；`archive.js:4`、`session.js:79`、`interface.js:141`，EV-23，`【代码事实】`），不再写【未找到依据】；「SwiftShader 掉帧」无实测数据（EV-24，仅检测正则与测试启动参数事实，`quality.ts:74`、`verify-s
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:398 — [camera-lod-mention] LOD 切换 \| 相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:521 — [camera-lod-mention] LOD 切换/特效开关/相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:891 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:894 — [camera-lod-mention] LOD 非相机 — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [error/broken_cross_ref] 从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:662 — 见 26 章 → target_planned_chapter_missing（26-Demo与逻辑验证用例集.md）

### 15 — 15-经验教训清单.md

- 字数：31477 / 下限 8000（OK）；行数 1062；状态戳统计：前作实测·现行×53、旧构建（含·旧规则）×60、旧规则×2、推算×17、代码事实×75、复盘记录·待复现×16、未找到依据×15
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 9「0. 一句话结论与范围」
- 锚点：460（project_id:path:line 166，path:line 294；已校验 166，有效 161，失效 5，外部未校验 294）
- C/GAP：提及 7/7（C/A：5/5；GAP：2/2）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：69 处（50 行）；【未找到依据】：14（疑似当事实 0）；术语/禁用命中：error 0 / review 19

无戳数字示例（前 15 条，共 69 处 / 50 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:43 — `10 tick`（- **新项目规则**：① 1× = 10 tick/s、固定 dt、倍速 = 每帧多跑整数 tick（DR-05；`CONTRACTS-R0` C-02）；② 随机只走 `stream(seed, SystemId, entity, tick, salt_tag)`（`salt_tag` 是调用点常量，局部计数不入档；C-09）或入档 PRNG 子流；③ ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:52 — `8 种`（- **新项目规则**：`SaveHeader { save_version, data_hash, gen_version, schema_version, world_seed, … }`（12 §6）；`migrate_vN_to_vN+1` 为纯函数、可单测、失败不覆盖原档；内容/生成指纹不符→提示/拒绝并保留原档，不做静默修补；原子写 + 多代备份）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:61 — `8 步`（- **新项目规则**：`Event` append-only 进事实归档（C-02 `EVENT/FACT_ARCHIVE/CHRONICLE`；02 §4 第 8 步）；`Fact` 进 `world_hash`、`Narrative`（LLM/叙事文本）不进（12 §8/§10）；`Event { parent_event_id, importance）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:106 — `20,000 步`（- **现象/证据**：前作 12-14 暂停等待玩家体验（`HANDOFF.md:18`）才形成《最初要求》与 P01–P14（`最初要求.txt:1`、`开发文档详细版.md:107-120`）；V2 600 测试 + 20,000 步三图通过后仍有自认缺口（`下一步和当前.md:29-33`）；`research-prior-lessons.md` L）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:117 — `100%`（> 验收（PL-01）：任一 `L-xx` 至少映射 1 条规则层、1 个反例测试名、1 个里程碑门禁；R2 抽检 100% 有映射。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:137 — `7 字节`（- **根因**：人口被当作聚落属性而非世界实体；为省内存把可变状态压到 7 字节而把身份/亲属/经历留空；两套统计口径并存。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:224 — `6 个`（- **现象/证据**：`current-architecture.md:7`：“添加一个运行时模块时，浏览器脚本顺序、Node 加载路径、Worker 安装函数依赖和注册表扩展四处都可能出错”；`开发文档详细版.md:87` 再加“构建名单、类型声明”；`audit-life-behavior.md:355`：“加一个字段要同时改 allocate、enc）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:245 — `4,258`（- **调研交叉**：`06-rim-rs/SUMMARY.md:27`（`Sim` 60+ 字段/4,258 行）、`07-keeperrl/SUMMARY.md:24`（god file）、`09-goblin-camp/SUMMARY.md:27`（`NPC::Think` 约 1,000 行）、`35-dfhack/SUMMARY.md:25`（文档）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:289 — `92 条`（> 来源：`synthesis/themes/20-engineering-pitfalls-community.md`（status=done）§避坑清单 1–48 与附录 §C 49–60；主文 92 条锚点已回读 `repos/`，标 `[报告]` 的条目来自 `REPORT.md` 行号、本轮未逐行回读。每条格式压缩为表列：`编号（原红宝书#）\| 分）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:302 — `3 秒`（\| L52（#55） \| 性能 \| 全量对账/快照周期过密 → CPU/GC 双高、通道打满 \| 无预算/无脏项过滤 → 全量对账低频 + 分档 + 预算 + 只对脏项 \| `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2310-2320`（每秒全量 Actor JSON 打满通道→预）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:312 — `120 秒`（\| L57（#12） \| 正确性 \| 预留/共享资源无协议：先删后判、双重占用、丢任务、无超时 \| 抢占无状态机与 TTL → 先匹配后移除 + 显式预留状态机 + TTL \| `10-project-porcupine:Assets/Scripts/Models/Functions/JobQueue.cs:114-153` `[报告]`；`19-cityb）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:317 — `68 只`（\| L62（#50） \| 正确性 \| “上限”只覆盖部分执行路径，同步读文件卡死占槽 \| 超时/兜底只加在一个分支 → 统一入口、每个阻塞路径有界、超时与取消成对 \| `32-worldbox-mcp:TODOS.md:22-33`（#68 只给主线程分支加 60 秒兜底，`load_world` 同步读完文件；T20 附录 #50） \| `every_bl）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:323 — `248 个`（\| L63（#18） \| 架构 \| 上帝类/巨型文件/扁平根目录，改动半径失控 \| god class 同时管规则/持久化/叙事/视图 → 按领域分 crate/模块；文件行数预警；按层拆分 \| `09-goblin-camp:Source/Entity/NPC.cpp:655-662`（约 1,000 行 `Think`；文件 3,634 行），`Game）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:328 — `2,233 个`（\| L68（#23） \| 架构 \| 把系统—系统依赖当解耦（2,233 个 `[Dependency] ...System`） \| 以注入互调代替事件/门面 → 跨系统调用收敛到少量门面（世界、指令、事件）；其余依赖组件存储与事件总线 \| `14-space-station-14` Content.Server 2,233 个 `[Dependency] .）
- 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:342 — `8 个`（\| L77（#30） \| 数据 \| 零引用配置/设计表与“看起来存在”的死代码 \| 无调用点核对 → CI 做配置键↔调用点/测试引用双向核对；死代码要么接入要么删除 \| `33-zhulu-rebuild:Scripts/Core/ZhuluCompatibilityReport.cs:41-44`（分区 25 vs 自检 23）；`28-cultivat）

问题清单：

- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:6 — 【未找到依据】出现（已有限定语境，人工确认）：> 出处写法（DR-04）：数字与事实一律引 `synthesis/blueprint/evidence-ledger.md` 的 `EV-xx` 并带六档主戳 `【前作实测·现行】`、`【旧构建】`、`【旧构建·旧规则】`、`【推算】`、`【代码事实】`、`【复盘记录·待复现】`、`【未找到依据】`；`【旧规则】` 只与 `【旧构建】` 叠加。“复盘记录”只保留在 §1.2 的最小复现清单（EV
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:19 — 【未找到依据】出现（已有限定语境，人工确认）：- **状态戳（六档主戳，DR-04）**：`【前作实测·现行】`、`【旧构建】`（可叠 `·旧规则`）、`【推算】`、`【代码事实】`、`【复盘记录·待复现】`、`【未找到依据】`；新增未验证数字写 `[本稿推断，待验证]`。
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:54 — 【未找到依据】出现（已有限定语境，人工确认）：- **出处**：专题 20 C9、§避坑 #13/#27/#28/#29；`research-prior-lessons.md` K-04/K-12/L-06；`evidence-ledger.md` EV-20（默认开局版本冲突；【旧构建】）、EV-27（原始 bench 文件缺失；【未找到依据】）。
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:281 — 【未找到依据】出现（已有限定语境，人工确认）：\| 两套 bench 混引 \| EV-01（`docs/bench.md:12-20`，HTML `97e7760b9452a200`）vs EV-02（`开发文档详细版.md:404-412`，`R:\experiments\baseline\scale.jsonl` 仓内未找到，EV-27） \| EV-01/EV-02【旧构建·旧规则】；EV-27【未找到依据】 \| bench 以 EV-01
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:283 — 【未找到依据】出现（已有限定语境，人工确认）：\| “SwiftShader 掉帧”“31 draw call 仍掉帧”（[已修正]） \| 软件渲染检测正则 `strata/web/render/quality.ts:74` 与冒烟参数 `scripts/verify-strata.cjs:53` 存在；31 draw call（旧版 3 次）为实现笔记事实（`render-art-direction.md:29`），**无帧率/掉帧实测** 
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:612 — 【未找到依据】出现（已有限定语境，人工确认）：- **现象/证据**：前作单位版本 V1–V5 且独立于世界外层和乡民版本（`audit-life-behavior-2026-12-15.md:344`）；旧档缺字段靠默认值补（`HANDOFF.md:32`）；原“输入长度上限 9600 万”经 2026-12-17 源码回查定位：`limit=96000000`（`src/archive.js:4`、`src/session.js:79`、
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:764 — 【未找到依据】出现（已有限定语境，人工确认）：- **现象/证据**：Go + Three.js 分层版（35 物种、24 biome、63 个 SVG 图标、`strata.exe`≈8.3 MiB）推高复杂度与美术成本；实现笔记记“35 种物种约 5000+ 实例逐帧组装矩阵，31 次 draw call 高于旧版 3 次”，**无帧率实测**（`[依据: 前作 .agents/notes/implemented/architecture
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:768 — 【未找到依据】出现（已有限定语境，人工确认）：- **出处/证据戳**：`[依据: EV-19、EV-24；前作 render-art-direction.md:29；strata/web/render/quality.ts:74；scripts/verify-strata.cjs:53]`；31 draw call/检测参数【代码事实】；“掉帧”【未找到依据】。
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:836 — 【未找到依据】出现（已有限定语境，人工确认）：**统计**：原“复盘记录”条目由 20 余条降为 5 条（其中 2 条真正无独立文件：LR-01、LR-02；其余 3 条为已回填主锚后的残留细节）；L01–L36 每条均有出处与六档戳，无【未找到依据】当事实。
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:938 — 【未找到依据】出现（已有限定语境，人工确认）：\| L30 \| `.agents/notes/implemented/architecture/2026-12-15-render-art-direction.md:29`；`strata/web/render/quality.ts:74`；`scripts/verify-strata.cjs:53`（EV-24/EV-19，【代码事实】；“掉帧”【未找到依据】） \|
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:957 — 【未找到依据】出现（已有限定语境，人工确认）：\| 前作文件（EV-01…EV-30 来源；`E:/worldbox/`、`E:/worldbox-审查/`） \| 前作实测/代码事实/推算/旧构建/复盘记录 \| L01–L36 出处 \| 【前作实测·现行】/【旧构建·旧规则】/【代码事实】/【推算】/【复盘记录·待复现】/【未找到依据】 \|
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:986 — 【未找到依据】出现（已有限定语境，人工确认）：\| MUST-15-04 \| “复盘记录”状态符合 EV-25/EV-26/EV-23/EV-24：正文【复盘记录·待复现】仅出现在 §1.2 与 L20/L24/L22/L25/L01 对应处；无【未找到依据】作事实断言；9600 万不作“未找到依据” \| LS-04 `no_unverified_assertion`：grep `复盘记录` 仅命中 §1.2 与 LR 行；grep `【未找到
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1028 — 【未找到依据】出现（已有限定语境，人工确认）：\| ④ \| 每个新数字有六档戳 + 锚点，无【未找到依据】当事实 \| 通过 \| 9600 万改 EV-23【代码事实】；掉帧按 EV-24 删除/待验证；其余引 EV 号 \|
- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1045 — 【未找到依据】出现（已有限定语境，人工确认）：\| OQ-15-06 \| “SwiftShader 掉帧”“31 draw call 仍掉帧”维持【未找到依据】（EV-24）；若后续找到前作实测/第三方数据需重判 \| `[待验证]` \| R2 / 17 章 \| 检索 `E:/worldbox/strata`、笔记或第三方资料；找到则新增 EV 行并改 L30/13 §11 \|
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:298 — 失效锚点 20-powder-toy:GameView.cpp:2821（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:300 — 失效锚点 12-mindustry:Team.java:49-59（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:309 — 失效锚点 21-sandspiel:species.rs:136（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:312 — 失效锚点 10-project-porcupine:Assets/Scripts/Models/Functions/JobQueue.cs:114-153（file_missing）
- [error/invalid_anchor] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:324 — 失效锚点 08-dwarfcorp:EntityFactory.cs:31-32（file_missing）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:13 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:50 — [serde-default-migrate] serde(default)` 当迁移 — 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:162 — [serde-default-migrate] serde(default)` 当迁移 — 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:184 — [old-MAX_TOWNS] MAX_TOWNS — 不沿用 MAX_TOWNS=48（R1 §1.7）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:184 — [old-6-texel] 6 texel/格 — 不沿用 6 texel/格纹理（R1 §1.7）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:278 — [old-MAX_TOWNS] MAX_TOWNS — 不沿用 MAX_TOWNS=48（R1 §1.7）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:279 — [old-6-texel] 6 texel/格 — 不沿用 6 texel/格纹理（R1 §1.7）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:340 — [serde-default-migrate] serde(default)`/缺字段静默忽略当迁移 — 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:611 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:612 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:793 — [serde-default-migrate] serde(default)` 当迁移 — 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:794 — [biome-23] 23 种生境 — 按 §4.1 #12 人工确认：生境计数应为 26（16 陆地 + 10 水体/冰），删“23 种”（C-21）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:795 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:873 — [3d-geometry] 3D 几何 — 不做 3D 几何/深度图（C-18）；此处命中可能是否定语境的 WON'T 列表，请人工确认
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:880 — [serde-default-migrate] serde(default)` 当迁移 — 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:986 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1028 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1062 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/15-经验教训清单.md:1062 — [9600w] 9600 万 — 按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]

### 16 — 16-里程碑路线图.md

- 字数：23646 / 下限 5000（OK）；行数 880；状态戳统计：推算×21、代码事实×7、复盘记录·待复现×2、未找到依据×1
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 5「0. 一句话结论与范围」
- 锚点：7（project_id:path:line 0，path:line 7；已校验 0，有效 0，失效 0，外部未校验 7）
- C/GAP：提及 8/8（C/A：3/3；GAP：5/5）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：213 处（129 行）；【未找到依据】：1（疑似当事实 0）；术语/禁用命中：error 1 / review 5

无戳数字示例（前 15 条，共 213 处 / 129 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:22 — `13 个`（\| `M0` \| 骨架与工具链 \| 空仓库能跑 `verify`/`wb_headless`/`wb_app` 三条命令，契约与证据脚手架就位 \| 13 个 active crate 占位 + `wb_script` 保留不建（`〔R0:C-03/CRATE-*〕`）、`wb_core` 最小实现、`wb_api` 纯类型、`wb_headless` 三入口）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:23 — `16 B`（\| `M1` \| 世界生成 \| 512²/1024²/2048² 按 03 管线生成并预览，同种子逐字节一致，规模基线前置建立 \| `TerrainBase` 16 B 注册表与 `Chunk`（03）、17 步生成管线（03 §3）、`WorldMap::edit` + `rehydro`、`wb_headless gen/map-preview`、**开）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:28 — `730 天`（\| `M6` \| 聚落 / 政权 / 外交 \| 聚落→科技→市场→政权→外交→战争→灭亡闭环；S0–S4 故事回归成立；**开局经济预演 730 天** \| `Settlement` 派生、科技 DAG、T0–T1 市场与价格、`Realm` 六条件、`Treaty`/`WarScore`/围城/赔款、领土两层（`Chunk.owner` 与稀疏 `Terr）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:29 — `100 tick`（\| `M7` \| 存读档 / 确定性 / 回放 \| 完整存档段 0–22、迁移、回放、撤销页历史与 L1 硬门禁激活 \| `wb_save` 段 0–22（`〔R0:C-03/SAVE-00…22〕`）、九步读档 + 八类 `LoadError`、字段级迁移与样例档 CI、`world_hash` 全清单、`--replay/--compare-thread）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:39 — `20,000`（\| `C1` \| 物种量产 \| 物种 40 → ≥120 → 300–500 三批（M-01：里程碑门槛 40→≥120→300–500，档位容量 C0/C1/C2=40/150/300+ 给余量）；规则模板随之扩到 20,000–50,000 可求值（C2 基准至少 10k、最终 20k 达标线） \| `content/creatures/batch{1,）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:41 — `18 种`（\| `C3` \| 神话 12–20 \| 18 种神话（12 新 + 原 6）数据化状态表 + 信仰/召唤耦合 \| `assets/state_tables/sm_*.ron`（05 §6.4 总表）、类别模板 6 类、`summon_myth`/信仰 `Favor`/讨伐/祭品接口（21）、图鉴与图标引用（25） \| 每种三组测试；RON 状态表校验通过；`）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:43 — `13 种`（\| `C5` \| 天气 / 灾害全谱 \| 13 种 `WeatherKind` 全谱、9 类灾害 FSM、41 项神力、信仰奇迹与末日 \| `WeatherState`/`WeatherCell`（≤24，R-WX §1.4）、统一稀疏 `Hazard` FSM、`PowerOp` 41 项表、`deities/faiths/blessings/relics）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:44 — `50 tick`（\| `C6` \| Mod / 编辑器（联机/LLM 可选后置） \| RON overlay 五阶段、钩子 H01–H19、`mod_data`；编辑器基础；P2 锁步与 LLM 叙述层为 SHOULD 后置 \| `wb_mod` overlay（register→load→patch→finalize→hash）、`mod_data` 段 20（`〔R0:C）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:52 — `20 个`（\| `A1` \| 像素标杆复刻与管线奠基 \| 管线 + 调色板 + 人形 base + 12–20 个 T0 物种 + 2 生境满配 + 1 族 10 类建筑 + 30 图标 + 6 组 fx，达到“可截图交付”的垂直切片美术 \| `palette.ron`（P60 改 `#ff3b30`，64 色唯一）、字体包、`export.sh`/`pack_atla）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:53 — `24 px`（\| `A2` \| 全资产重绘 \| 26 生境全配、物种 T0/T1/T2 全量、图标到 250–320+、建筑/天气/灾害/季节/无障碍全检 \| 地形 dual-grid + blob + 高频过渡、植被、建筑 4 族、图标注册表并集、天气 6+ 素材、灾害 fx、季节树冠、色盲与 24 px/16 px 全检（25） \| `icon_count_equal）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:54 — `1.8×`（\| `A3` \| 光照 / 材质 / 动画打磨 \| 法线（自动 Sobel + 关键资产手绘）、体积光/雾/极光/Bloom、季节与动画事件帧、夜景可读性、`*_hd` 仅评估 \| 法线图集、high 档光照/天气 pass（含 `ext-research-pixelfx` 与 AP 规则：全屏天气走无状态 WGSL pass）、动画 `events`（hi）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:65 — `10×`（\| `V3` \| 性能压测 \| 四档 × 内容档 C0/C1/C2 基准；2048² 与远区积分；10× 稳定、100× 尽力且如实显示 \| M7 后；C1/C2 后；每里程碑更新基线 \| `wb_headless bench --profile all` 报告字段齐全；`C-04/GATE-07…11`、`GATE-09` 达标；`speed_achiev）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:82 — `16 B`（\| `I1 内核基础件` \| `I1-wbworld`、`I1-wbapi` queued \| `M0 → M1 → M2` \| 16 B 热层注册表、Chunk、活跃集、元素覆盖层原型 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:110 — `13 个`（- Cargo workspace 与 crate 分层：13 个 active crate 的占位 + `wb_script` 仅保留名不创建（`〔R0:C-03/CRATE-01…14〕`，`wb_ui` 不是独立 crate）；`rust-toolchain.toml` 按 `〔R0:C-03/ENV-01〕`（Rust 1.100.1、edition）
- 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:113 — `5 个`（- `wb_data`：RON 加载器 + `validate()` 框架 + 3 个示例物种、5 个生境；`data_hash` 计算骨架；未读字段审计开关。）

问题清单：

- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:844 — 【未找到依据】出现（已有限定语境，人工确认）：1. 头信息 5 行齐全；② 四节（调研依据/决策记录/验收与测试/开放问题）齐全；③ 每条 C/GAP 有处置或“不做+理由”；④ 每个新数字有六档戳+锚点，无 `【未找到依据】` 当事实；⑤ 锚点抽检 ≥10 条可定位；⑥ 字段/枚举/常量只在 owner 章定义；⑦ 每条新增条款落到数据结构/伪代码/参数/测试至少一项；⑧ 每条 MUST 有测试 ID/验收方式；⑨ 旧决策保留、改名全章搜索
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:23 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:82 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:135 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [error/forbidden_term] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:596 — [camera-decides-lod] 相机决定 LOD — LOD 不得由渲染相机决定（R1 §1.7 / 专题 06 C-04）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:596 — [camera-lod-mention] 相机决定 LOD — 按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/16-里程碑路线图.md:649 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 17 — 17-参考资料与学习清单.md

- 字数：13366 / 下限 3500（OK）；行数 755；状态戳统计：旧构建（含·旧规则）×2
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 7「0. 一句话结论与范围」
- 锚点：7（project_id:path:line 0，path:line 7；已校验 0，有效 0，失效 0，外部未校验 7）
- C/GAP：提及 3/3（C/A：1/1；GAP：2/2）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：115 处（85 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 8

无戳数字示例（前 15 条，共 115 处 / 85 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:9 — `43 个`（本章是《新世界盒》蓝图唯一的**三层学习索引**：A 本轮调研证据库（43 个输入目标 + 扩展来源 + 4 份扩展调研 + 20 专题 + 7 分册 + 12 份蓝本研究/台账 + 原型）→ B 前作研究文档（24 + 13 + 2）→ C 外部一手资料（带核对状态、URL、访问日期与许可）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:31 — `43 个`（\| 输入项目 \| manifest ID：`reports/<id>/…` \| `reports/04-songs-of-foss/SUMMARY.md` \| 43 个，`workspace/manifest.json` 为唯一清单 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:55 — `43 个`（- 调研库全部为**静态阅读**，43 个项目没有被构建或运行（`V07 §2.1`）；项目内的性能数字只当源码常量或作者注释，不当本项目验收阈值（DR-06）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:61 — `17 只`（- **各章「调研依据」**：表末列写“详见 17 §x.y”；17 只给索引与阅读判断，不复制任何技术条款、字段或常量。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:66 — `43 个`（**口径**：43 个输入目标由 `workspace/manifest.json` 定义（37 个 git 仓库 + 1 个 git-wiki `w06` + 5 个网页 `w01–w05`；`counts`：total 43、git 38、web 5）。每个项目交付 `reports/<id>/{REPORT.md, SUMMARY.md, ESSENC）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:77 — `128×`（\| 02-gaia-maker \| Gaia Maker \| 128×64 行星改造：热力学/碳循环查表 + 6 时代文明 \| Rust/Bevy 0.15 \| GPL-3.0 / CC BY 4.0 资产 \| 源码·高 \| ★★★/★★★★☆ \| 02/03/04/05/08/10/20 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:78 — `400×`（\| 03-worlds \| Worlds \| 400×200 球面格级聚合世界史：人口/迁徙/文化/语言/政体 \| C#/Unity 6000 \| MIT \| 源码·高 \| ★★★★/★★★★★ \| 03/04/08/16/22 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:110 — `612×`（\| 20-powder-toy \| The Powder Toy \| 612×384 像素 + 粗格场 CELL=4 + 195 元素 + 四阈值相变 \| C++20/SDL2/Lua \| GPL-3.0 \| 源码·高 \| ★★★★★/★★★★★ \| 04/13/19/25 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:111 — `4 B`（\| 21-sandspiel \| Sandspiel \| 300² 落沙：4 B Cell + CPU CA + GPU 流体 + PNG 存档 \| Rust→WASM/WebGL2 \| MIT \| 源码·高 \| ★★★/★★★★★ \| 04/19/25 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:114 — `12×`（\| 24-alien \| ALIEN \| 全 GPU 粒子人工生命：12×16 神经 + 基因组构造 \| C++23/CUDA/Vulkan \| BSD 3-Clause \| 源码·高 \| ★★★★★/★★★★★ \| 04/19/20/25 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:120 — `46 步`（\| 25-fantasy-map-generator \| Azgaar FMG \| 两级 Voronoi + 46 步管线：地形/文化/国家/宗教/命名 \| TS 5.9/Vite \| MIT \| 源码·高 \| ★★★/★★★★★ \| 03/04/08/22/23 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:158 — `3×`（\| X-sandboxels \| Sandboxels \| 509 元素、48 行为预设、1,320 反应、540 `.js` Mod 的网页落沙 \| 单文件 JS / R74n Content License v1.1（非 OSI） \| 源码精读 \| 04/19/20 \| `E-WS §2.1`；`index.html:170-810`（3×3 DSL）、）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:159 — `10 tick`（\| X-openfront \| OpenFront.io \| 确定性内核 + Intent→Turn→Execution + 每 10 tick 哈希 + 回放校验 \| TS / AGPL-3.0 \| 源码精读 \| 12/23 \| `E-WS §2.3`；`docs/Architecture.md:1-60`、`GameImpl.ts:648-715` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:161 — `8 种`（\| X-songs-of-syx \| Songs of Syx \| 每城最多 10,000 居民 + 大部分自动化；8 种族、道路连通外交（闭源） \| Java 系（未核） \| 公开文档（Wiki 15 页） \| 05/08/13 \| `E-WS §2.4`；`E-WS §7 E-27` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:166 — `2,906`（\| X-wb-distill \| WorldBox 拆解（wb-distillation） \| 0.51.2：2,906 类型 / 21,566 方法 / 132 枚举 / 272 `ai.behaviours.*` \| 第三方反编译索引 \| 第三方观察·中 \| 20/23 \| `E-WS §2.9`；`E:/worldbox-审查/refs/wb-dist）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:88 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:216 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:239 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:250 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:384 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:507 — [old-term-behavior-tree] 行为树 — 旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:628 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/17-参考资料与学习清单.md:650 — [serde-default-migrate] serde(default)` 当迁移 — 按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移

### 18 — 18-启动提示词.md

- 字数：1139 / 下限 2000（未达标）；行数 49；状态戳统计：无
- 头信息块：0/5 字段，最近修订未含 R1；统一骨架：0/5；§0 一句话结论：未检出
- 锚点：0（project_id:path:line 0，path:line 0；已校验 0，有效 0，失效 0，外部未校验 0）
- C/GAP：提及 0/2（C/A：0/1；GAP：0/1）；未提及：C-27、GAP-21
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：2 处（1 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 1 / review 1

无戳数字示例（前 1 条，共 2 处 / 1 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:26 — `9 个`（按 `02-技术栈与架构` 第 2 节建立 Cargo workspace 与 9 个 crate（`wb_core/wb_data/wb_world/wb_path/wb_sim/wb_save/wb_headless/wb_app/wb_render`），固定 `rust-toolchain.toml`，实现 `wb_core` 的全部基础类型与 `Ta）

问题清单：

- [error/header_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 头信息块缺少字段：文档版本/最近修订/主责/上游/下游（首 10 行需含 文档版本/最近修订/主责/上游/下游）
- [error/header_no_r1] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — “最近修订”未包含 R1（R1 修订章应写 2026-12-17 R1）
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 缺少统一骨架节：## 调研依据
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 缺少统一骨架节：## 决策记录
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 缺少统一骨架节：## 验收与测试
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 缺少统一骨架节：## 开放问题
- [error/section_missing] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 缺少统一骨架节：## 读完必须能回答
- [error/words_below_min] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 中文字数 1139 < 下限 2000（差 861）
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:7 — [old-bevy-018] Bevy 0.18 — Bevy 0.18 需注明 C-24 裁决/锁定 =0.18.1 或 0.20.1
- [error/forbidden_term] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:20 — [max-3-subprocess] 最多 3 个子进程 — 并发上限以 00 为准，不得写“最多 3 个子进程”（C-27）
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 未提及认领矩阵分配的 C-27
- [error/cgap_unmentioned] 从零开始的全新worldbox文档大全（也是最初的草案）/18-启动提示词.md:1 — 未提及认领矩阵分配的 GAP-21

### 19 — 19-元素与网格物理(CA/气压/热/化学).md

- 字数：18017 / 下限 6000（OK）；行数 1214；状态戳统计：推算×2、代码事实×21、原型实测×6
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 9「0. 一句话结论与范围」
- 锚点：68（project_id:path:line 9，path:line 59；已校验 9，有效 9，失效 0，外部未校验 59）
- C/GAP：提及 4/4（C/A：3/3；GAP：1/1）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：220 处（101 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 9

无戳数字示例（前 15 条，共 220 处 / 101 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:5 — `2.32 ms`（> 本章为 R1 新增章节（19–27 之一），**无 v0 草案基线**；上游依据一律引用 `CONTRACTS-R0.md` v0.2（下称 R0，写法 `〔R0:C-01/W-02〕`）与既有 owner 章（03/04/12/13）。凡字段偏移、位域、`SystemId` 数值、crate 依赖、存档段号、预算与分频周期，本章**只引用不重定义**；）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:13 — `32×`（**主世界不做全图像素落沙与瓦片级气压**：元素层是 `wb_world::elem` 的**稀疏覆盖层**（`ElemChunk` 32×32 懒分配，持久 4 B/格＋瞬态 `moved` 0.125 B/格，1024² 全活跃最坏 4 MiB、典型 <0.2 MiB，不占 16 B 热层），由 **CPU 顺序确定型 CA**（五阶段固定顺序 + 活跃）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:17 — `16 B`（1. **定位层**：给出 tile 层（03/04，16 B 热层，慢变量/大范围）与元素层（19，稀疏覆盖，瞬态/局部/移动）的双层权威边界与单向桥接规则（§1、§8）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:19 — `24 个`（3. **内容表**：v1 24 个元素的属性表（密度/相态/热导/比热/燃点/腐蚀/速度/寿命/`aux` 语义/视觉 ramp）与 ≥10 个完整 RON 样例；四阈值通用相变 + 数据化反应表 ≥8 条样例；禁止跨元素硬编码（§2、§3）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:21 — `3×`（5. **粗格空气/热场**：`CELL=4` 粗格（1024²→256²）双缓冲、3×3 整数核/散度/梯度/远距平流/涡量、边界与背景风来自 `ClimateGrid.wind`；`AirCell`/`HeatCell` 布局与内存与 R0 表一致（§5）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:27 — `26 条`（11. **验证**：26 条测试（正/反/边界）、9 项基准、7 个回归种子与 CI 门禁（§11、§14）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:32 — `3 ms`（- **不做瓦片级大气**：不采用 SS14 式每瓦片 `GasMixture`（9,000 行、15 TPS + 3 ms 预算）或 Porcupine 式房间大气（基地/地下城类子玩法列为 P2+ 独立评估，不进主循环）；主世界只有 `CELL=4` 粗格扰动场 + 解析背景风。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:35 — `16 B`（- **不把元素层写进 16 B 热层**：热层 12 字段已满，`ElemChunk` 是 32×32 懒分配暖层；不新增热层字段、不改 `size_of::<TerrainBase>() == 16`。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:46 — `25 只`（\| 1 模拟与渲染彻底分离 \| §7：CPU 权威；10/25 只读 `ElemView`；渲染不写 `ElemChunk`/`Burns`/`water`；视觉 RNG 与模拟流分离（PF-05） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:49 — `4 只`（\| 4 只认事实/感知 \| 元素层不发 `Cue`；05 的烟/气味感知为 P1 开放项（O-19-09） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:51 — `26 条`（\| 6 三组测试 \| §11.2：26 条测试按正/反/边界三组；每个反应/相变至少 1 条 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:63 — `16 B`（**问题**：04 已把水（`water`）、冰（`state.ice`）、火（`state.fire` + `Burns`）、植被（`veg`/`tree`）放进 16 B 热层；若 19 再做一套水/火/冰 CA，就会形成两套真相（与 C-03 水文双语义同类）。**裁决（A-02）**：按“时间尺度 × 空间范围 × 是否可落盘进 16 B”分两层，规）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:65 — `16 B`（\| 维度 \| tile 层（03/04，16 B 热层） \| 元素层（19，稀疏 `ElemChunk`） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:69 — `16 KiB`（\| 存储 \| `TerrainBase` 每块 `ChunkHot` 16 KiB（〔R0:C-01/H-*、INV-02〕） \| `ElemChunk` 32×32 懒分配：持久 4 KiB/块（4 B/格）＋瞬态 `moved` 128 B/块（0.125 B/格）；合计口径 4.125 B/格（〔R0:C-01/W-02、INV-07、K-03〕） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:94 — `19 只`（\| `wb_world::fire`（04 owner） \| `wb_world` \| `ignite(cell, intensity_pm, cause)` / `extinguish(cell, cause)`；`state.fire` 与 `Burns` 唯一写入口 \| 19 只调用，不复制 \|）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:17 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:63 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:63 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:65 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:867 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:1097 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:1101 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:1151 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/19-元素与网格物理(CA/气压/热/化学).md:1158 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 20 — 20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md

- 字数：20356 / 下限 8000（OK）；行数 1230；状态戳统计：推算×2、代码事实×3、原型实测×10
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 6「0. 一句话结论与范围」
- 锚点：72（project_id:path:line 25，path:line 47；已校验 25，有效 25，失效 0，外部未校验 47）
- C/GAP：提及 8/8（C/A：4/4；GAP：4/4）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：501 处（203 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 3

无戳数字示例（前 15 条，共 501 处 / 203 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:4 — `201 条`（> 本章配套：`20-内容数据大全-生物图鉴与交互规则.fusion-notes.md`（148 候选 148 行表、201 条正式清单索引、24 条合法 RON 规则全文、96 条规则索引、Schema 全字段表、10 张完整物种卡、26 群系矩阵、原型实测摘录、锚点清单）；结构化样例：`synthesis/blueprint/data/creatures）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:8 — `201 条`（**本章是「内容数据」的唯一 owner：物种图鉴（`CreatureDef`）、交互规则（`RuleDef` 及其闭合变体 `Trigger/Condition/Effect`）、关系/特质/状态/传播/谱系/群系刷新表（`ReactionTable`/`TraitDef`/`StatusEffectDef`/`SpreadDef`/`_lineage.r）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:19 — `5,000`（\| `C1` \| 150 / 5,000 \| 二批 ≥120（最低门槛；档位容量 150 给余量），图鉴可见 120–300 \| 13 §1.4 `PB-07b`；M-01；01 X1 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:20 — `10,000`（\| `C2` \| 300+ / ≥10,000（最终以 **20,000** 为达标线；目标 20,000–50,000） \| 三批 300–500 顶层物种（图鉴含变体 300–600） \| 13 §1.4 `PB-07c`；M-01；01 X2 / R-CR §3.5/§6.1 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:22 — `201 只`（- **口径**：`C0/C1/C2` 是**基准档容量**（perf/bench 口径，13 §1.4），**不是物种上限**；40 与 148 都不是上限，201 只是当前正式清单（可继续扩表）；`batch2`/`batch3` 在 `content/creatures/batch2\|batch3/` 追加。`[依据: 13 §1.4；M-01；R-C）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:23 — `96 条`（- **规则双口径（禁止混写）**：**手写规则** = 顶层 `RuleDef`（含模板，当前 96 条；加上 05/21 的规则模板后约 300–500 条；R-CR 上限估算 800–1,200 条 `[设计估算]`）；**可求值规则** = 编译期模板 × 标签对展开、状态效果 × 抗性实例化、群系/天气修正、元素反应、变体/阶段补丁实例化后的扁平 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:24 — `20,000`（- **规则数验收**：`wb_data --stats` 与 `BenchReport` 输出 `rule_count_handwritten`、`rule_count_compiled`、`rules_evaluated_per_tick` 三个分项（`PB-08`）；C2 基准 `rule_count_compiled ≥ 10,000`，里程碑达标线）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:30 — `26 个`（- **群系**：只用 03 §4.10 的 26 个生境 id（16 陆地 + 10 水体/冰），**无 `taiga`、无 `cave`**（`cave` 是感知层 `Layer::Cave`，洞穴物种以宿主群系 + `senses_layers: Cave` 表达）；`taiga → pine`。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:31 — `1 格`（- **数值口径**：`hp` 为 `u32`；移速 `走/跑` 为格/tick（1 格 = 4 m，10 tick/s；`1.2/3.0` = 4.8/12 m/s）；概率/速率/权重在 RON 源写十进制，反序列化即 `round(x×4096)` 进 Q12 整数（1.0 = 4096），运行期全程整数，`data_hash` 覆盖转换后的整数表；1 ）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:46 — `06 人`（\| 智慧 \| `sapience` \| `I` instinct、`Sm` smart（工具/记忆/幻术）、`Sa` sapient（可成族/可外交）、`D` divine \| 能否进入 06 人类系统、LOD 下限、语言与阵营 \| 06 `Person`；21 信仰 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:55 — `2,000`（\| A \| 普通动物·食草与小型 \| 50 \| 0（近景 2） \| 2,000–6,000（多数在 LOD0） \| `mammal/bird/fish`、`herbivore/omnivore`、`prey`、`huntable` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:56 — `4,000`（\| B \| 群居/迁徙/群集 \| 9 \| 1（近景 2） \| 60–180 群（每群 3–40，总量 800–4,000） \| `swarm/flock`、`migratory`、`pollinator/crop_pest` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:57 — `250 个`（\| C \| 捕食者 \| 22 \| 2 \| 80–250 个体 \| `carnivore`、`ambush/pack`、`predator/apex` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:65 — `06 人`（\| K \| 智慧种族/类人 \| 12 \| 2（领袖 3） \| 走 06 人口预算（500–5,000） \| `sapient`、`humanoid`、`tribe` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:72 — `201 条`（\| LOD \| 名称 \| 表示 \| 每实体成本 `[估算]` \| 感知/决策/移动 \| 201 条中的条数 \|）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:75 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:583 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md:1037 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 21 — 21-天气灾害与神话神力.md

- 字数：22384 / 下限 6500（OK）；行数 1290；状态戳统计：代码事实×1
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 10「0. 一句话结论与范围」
- 锚点：109（project_id:path:line 1，path:line 108；已校验 22，有效 22，失效 0，外部未校验 87）
- C/GAP：提及 7/7（C/A：4/4；GAP：3/3）
- 跨章引用：0 处，失效 0；内部链接：5 处，失效 2
- 无戳数字：354 处（173 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 2

无戳数字示例（前 15 条，共 354 处 / 173 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:5 — `13 种`（本文规定《新世界盒》的**天气（13 种 `WeatherKind` + 全局态 + ≤24 个局部天气体）**、**自然灾害（统一稀疏 `Hazard` + 10 类 FSM）**、**上帝神力（`CommandKind::Power(PowerOp)` + 41 项必装能力 + E 组扩展）**、**神话与信仰（`deities/faiths/bless）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:8 — `4.00 ms`（> **R1 修订摘要（2026-12-17）**：① 天气/灾害/神力三层全部按 R0 v0.2 的 `SystemId` 十六进制总表与存档段 `16C/16D` 对齐（R-WX 的“12–16 十进制”“段 20–22”作废：`WEATHER/HAZARD` 在 2a、`POWER` 在阶段 1、`FAITH/DOOM` 在阶段 7，天气/灾害入 16）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:14 — `13 种`（**做**：`WeatherState` + 13 种 `WeatherKind` + ≤24 个 `WeatherCell`（8 tick 平流、覆盖块级效果、可选 1/4 粗格压力场默认关）；统一稀疏 `Hazard` 表与 `Pending→Warning→Active→Waning→Recover→Done` FSM；野火增量、洪水/海啸、火山/熔岩）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:70 — `0.1 s`（\| tick \| 0.1 s（1× 下 10 tick/s） \| 固定逻辑刻；倍速只多跑整数 tick（〔R0:C-04/TIME-01/02〕） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:71 — `240 tick`（\| 日相 `DAY_TICKS` \| 240 tick \| **仅昼夜相位**（光照/夜视/AI 的 `isNight`），不是历法“日”；不用于推算季节 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:72 — `100 tick`（\| 季 \| 100 tick（春 0–99 / 夏 100–199 / 秋 200–299 / 冬 300–399） \| `CLIMATE` 季节边界在 100 tick；天气权重按季查表（04 §2.7） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:73 — `400 tick`（\| 年 \| 400 tick \| `YEAR_LEDGER`；`月 = 40 tick` 仅**账期月**（复用 40 tick 经济/政权周期），不与季嵌套；`刻 = 10 tick` 仅季内显示细分 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:75 — `8 tick`（\| 天气体平流 \| 每 8 tick \| 与 `WIND`(0x008B)、`INTEGRATE` 同频（R0 §2.3；13 FD-09） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:76 — `10 tick`（\| 格级天气效果 \| 活跃块 10 tick / 半活跃 40 tick \| 与 04 的植被/水同频；`precip`/`moist` 步长以 `每 40 tick` 为基准量 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:77 — `8 tick`（\| 灾害结算 \| 活跃灾害每 tick（龙卷风 8 tick 步进；雪崩/滑坡每 2 tick；蝗灾每 4 tick 吃植被、每 8 tick 漂移；瘟疫每 100 tick 一步） \| `HAZARD` 事件驱动，按 `HazardId` 升序（〔R0:C-02/SYS-0016〕）；阶段 1 的 `ScheduledOp` 走 4096 桶时间轮 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:78 — `40 tick`（\| 信仰 `Favor` / 仪式 / 传播 \| 每 40 tick（可配 `variant=100` 季聚合） \| `FAITH`(0x006E)；`IdMod(faith_id)`（〔R0:C-02/SYS-006E〕） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:79 — `40 tick`（\| 末日阶段检查 \| 每 40 tick \| `DOOM`(0x0091)；阶段效果进 `ScheduledOp`（〔R0:C-02/SYS-0091〕） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:80 — `100 tick`（\| 迁徙/难民 `InTransit/Homeless` 结算 \| 每 100 tick \| `MIGRATION`(0x0077)（〔R0:C-02/SYS-0077〕） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:108 — `64×`（\| `WILDFIRE_CUE_MIN` \| 16（同一 64×64 块活跃燃格 ≥16 时发 `Cue::Hazard(Wildfire)` 投影） \| u8 \| `[设计初值]`，本章新增（对齐 05 §4.1 的 Wildfire 线索）；待调 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:111 — `0.13 ms`（**`SystemId`（一律引 R0 §2.2，不另造）**：`POWER=0x0003`（1 Command）、`WEATHER=0x0015`（2a，8/40，子帽 ≤0.13 ms 【设计】）、`HAZARD=0x0016`（2a，事件驱动）、`WIND=0x008B`（2a，8）、`SPAWN=0x008D`（6 Move，经 `DeferredO）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:117 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:1167 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:8 — Markdown 链接目标不存在：21-天气灾害与神话神力.fusion-notes.md
- [warn/broken_link] 从零开始的全新worldbox文档大全（也是最初的草案）/21-天气灾害与神话神力.md:1161 — Markdown 链接目标不存在：21-天气灾害与神话神力.fusion-notes.md

### 22 — 22-宏观历史与涌现叙事.md

- 字数：19004 / 下限 5000（OK）；行数 1401；状态戳统计：推算×7
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：未检出
- 锚点：5（project_id:path:line 0，path:line 5；已校验 0，有效 0，失效 0，外部未校验 5）
- C/GAP：提及 2/2（C/A：0/0；GAP：2/2）
- 跨章引用：1 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：238 处（126 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 0

无戳数字示例（前 15 条，共 238 处 / 126 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:15 — `12 条`（5. 自建 Story Sifting：模式 DSL、12 条模式（`CONTENT_WORLD_LORE` §5.4）、增量匹配、评分、准入/去重、模板叙事；LLM 仅作为只读事件 id 的润色候选（24 章）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:21 — `4 个`（- 不重新定义 06 的 `Event`、`EventKind`、`Belief`、`NameRecord`；不重新定义 08 的 `ChronicleEntry` 字段与 `ChronKind`（本章只确认新增 4 个内容字段与若干 kind，见 §3.2 与 §8.3）；不定义 21 的 `PowerOp`/`Faith`/`Doom`/`Hazard`）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:24 — `40 tick`（- 不做历法日（`DAY_TICKS=240` 仅昼夜相位，DR-05）；不以“月”（40 tick）驱动季节或年份效果。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:30 — `12 条`（**本章产出索引**：长表与全量材料在 `22-宏观历史与涌现叙事.fusion-notes.md`（下称 **FN-22**）——§2 为 32 类 `EventCategory` 全表，§3 为 `HistoryEvent` 字段表，§4 为 story-visible 事件词汇表，§5 为 StoryPattern DSL 与 12 条模式正/反/边界）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:94 — `1,048,576 个`（\| 分段归属 \| `seg = event_id >> 20`（每段 1,048,576 个 id）；段号由 `EventLog` 维护，不写入行（可推导） \| T-HS-24 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:165 — `06 个`（\| 06 个人史/人生事件 `Event`（`Visibility::Fact`，未归并） \| **进** \| `HistoryEvent` 行；`importance<40` 只记账本，`≥40` 晋升编年史 \| 06 §5.1；R-HL §4.8 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:172 — `21 天`（\| 21 天气/灾害/神力/信仰/末日事实 \| **进**（`Fact::Hazard*`/`PowerUsed`/`MiracleWitnessed`/`Doom*` 等；普通天气变化不进） \| 21 段 16C/16D 的事实登记为 `HistoryEvent` \| 21（R1 进行中）；R-WX §7 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:228 — `2 年`（- **分段策略**（容量与推导见 §9.2 与 FN-22 §10）：热段最近 2 年（列式 SoA，字典编码）；温段 2–20 年（列式 + delta/varint，内存或压缩）；冷段 >20 年（按年分块，列式 + zstd；块尾带 CRC32，块头带 `min_event_id/max_event_id` 支持随机读）；`seg = event_i）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:229 — `8×`（- **索引**：`by_actor` 的 CSR 按 `PermId` 升序（构建顺序稳定）；`by_kind` 位图；`by_place` 用 8×8 粗格；`children` 用 `BTreeMap<EventId, SmallVec<EventId,2>>`；所有索引均为**派生**（读档可由账本重建，且必须幂等，见 T-HS-10）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:237 — `14B`（\| `ChronicleEntry` 索引（含 `text_key/args`、tier、parent） \| 段 14（14B） \| **是**（随 12 §8 `facts` 的“编年史索引”项） \| 由账本 + 规则确定性派生；条目本身只存 key+args，不存渲染句子 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:346 — `50 年`（08 §13.2 的 M0–M3 宏观 LOD 中，M2 远区用自适应跨度（1–50 年）到期才结算；为保证因果连续：）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:357 — `10 秒`（- 瞬态事件不入档：03-worlds 事件消息 10 秒淡出（`World.cs:2272-2285`）→ 本作事件持久化（§1.5）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:370 — `600 条`（\| 政体 \| `RealmArchive.chronicle`（08） \| 08 (`ChronicleEntry` 收纳) \| 开国/换君/改朝/受命/宣战/和约/附庸/政策/灭亡 \| 600 条/政权软上限；亡国整体移入 `RealmArchive`，永久条目不丢 \| 08 §9.1/§9.3 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:371 — `2000 条`（\| 世界 \| `WorldChronicle` \| 08/22 \| 世界级事件、时代跃迁、大灾、末日、新物种、宗教创立、全球首例 \| 2000 条全局软上限（含各政权条目或独立统计，按 12 冻结口径） \| 面板“世界史册” \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/22-宏观历史与涌现叙事.md:394 — `4 个`（**本章确认（响应 `CONTENT_WORLD_LORE` §5.3(a) 的 O-LORE 请求）**：`ChronicleEntry` 追加以下 4 个**内容侧只读字段**（由 08 R2 合入 `ChronicleEntry`；均为可选/默认值，向后兼容）：）

### 23 — 23-多人联机与Mod架构.md

- 字数：26074 / 下限 5500（OK）；行数 1422；状态戳统计：推算×2、代码事实×12
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 8「0. 一句话结论与范围」
- 锚点：72（project_id:path:line 0，path:line 72；已校验 4，有效 4，失效 0，外部未校验 68）
- C/GAP：提及 5/5（C/A：3/3；GAP：2/2）
- 跨章引用：4 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：210 处（84 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 1

无戳数字示例（前 15 条，共 210 处 / 84 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:57 — `200 ms`（\| 操作延迟 \| ≈ RTT + `D` tick（`D=2`，1× 下 200 ms） \| 本地预测可即时反馈（需实现预测/回滚） \| Follower 只能发意图等往返 \| 本地即时 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:76 — `5 s`（3. 每 `H` tick（默认 `50`＝5 s@1×）上报 `world_hash` 与 `PartsHash`；失步**只重同步失步端**；）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:77 — `300 ms`（4. 人数默认 `2–8`（`net.max_peers=8`，上限 16），定位为合作/共同上帝，延迟可忍 100–300 ms `[待验证]`。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:85 — `100 ms`（- 34-worldbox-multiplayer **不是确定性帧同步**：King 客户端跑唯一真实模拟、Server 只路由（King 消息 fan-out、非 King 只转 King，`GameServer.cs:327-350`）；Follower 用约 51–94 处 Harmony 补丁（口径不同）逐写入口拦截 AI/伤害/死亡/地形/火/建）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:86 — `800 B`（- 12-mindustry 是**服务端权威状态同步**（`NetServer.sync()` 按 `snapshotInterval` 发 `stateSnapshot`/`entitySnapshot`，单包 ≤800 B 切片走不可靠 UDP，客户端按 id 查表新建/`readSync` 并 `lerp/slerp` 插值，`NetServer.j）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:87 — `200 ms`（- 13-widelands 是锁步先例：三层命令契约（`Command`→`GameLogicCommand`→`PlayerCommand` 带 `sender_`/`cmdserial_`，`command.h:37-122`）、`CmdQueue` 时间轮（65536 桶，`cmd_queue.h:28-46`）、`logic_rand()` 写入同）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:91 — `100×`（1. **操作延迟**：≈ RTT + `D` tick；100× 倍速下 1 tick＝10 ms，2 tick 仅 20 ms，可能小于 RTT——因此命令**按 tick 而非墙钟定时**，高倍速下令仍可能晚到若干 tick 后才执行（上帝操作非实时，可接受）；本地仅做笔刷/光标预览 `[待验证]` 体感。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:93 — `8 MiB`（3. **中途加入必须走快照 + 缓冲重放**（不能像状态同步那样随时增量接纳）；快照体积默认档 1024² 以地形 18A 压缩后 ≤8 MiB 为上限（12 §13.3；GAP-P13 `[待实测]`）；1024² + 2,000 具名的 LAN 入房目标 <10 s 为 `[待验证]`（R-MM §2.12 MP-T04）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:95 — `64 tick`（5. **失步排查负担**：任何非确定性都是线上事故；用 12 §8 的 `PartsHash` + 本章 `SyncRing`（64 tick 事件环）+ `.wbd` 证据包 + `wb_headless replay --compare` 离线复现兜底。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:96 — `16 人`（6. **人数**：默认 `net.max_peers=8`（范围 2–16，`[本稿推断，待验证]`，R-MM §2.11）；超过 8–16 人不在 P2 承诺内。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:129 — `18B`（\| 3 \| 地形热层/暖层/元素层 \| 段 18A/18B/18C \| 仅命令（神力/灾害改地形在命令里） \| 块级哈希 + 脏块 RLE 增量 \| 最大数据；锁步下 0 带宽 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:132 — `30 s`（\| 6 \| 亲属/容器/预留/工单/出站/交通/政权 \| 段 8–11、13、15、16 \| 否 \| 变更事件 + 低频对账 \| 34 的 30 s 对账仅作状态同步参照，不作锁步正确性来源 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:218 — `5 s`（**校验频率**（默认，可配）：每 `hash_every_ticks = 50`（5 s@1×）一次 `HashReport { epoch, tick, world_hash, parts: Some(PartsHash) }`；`〔R0:C-02/SYS-0086〕` 的 `HASH` 周期即 50 tick；每批 `CommandBatch` 应用后）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:273 — `512 MiB`（- **I-NET-3**：接收端拒绝 `total_bytes > net.snapshot_max_bytes`（默认 `536,870,912`＝512 MiB，`[本稿推断，待验证]`；对齐 2048² 压力档存档上限 64 MiB 的 8× 余量，并修正 34 未校验 `TotalBytes` 的问题）、`chunk_count != ceil(t）
- 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:274 — `8 种`（- **I-NET-4**：`wb_save::load` 任一步失败（8 种 `LoadError`）→ 不 swap、不覆盖当前世界与原档，回 `ResyncRequest`；坏档进 `quarantine`（12 §7）。）

问题清单：

- [warn/term_review] 从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md:218 — [old-16b-manual] 16 B — A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致

### 24 — 24-LLM叙述层可选架构.md

- 字数：16094 / 下限 4500（OK）；行数 1014；状态戳统计：推算×3
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 5「0. 一句话结论与范围」
- 锚点：95（project_id:path:line 0，path:line 95；已校验 52，有效 52，失效 0，外部未校验 43）
- C/GAP：提及 3/3（C/A：2/2；GAP：1/1）
- 跨章引用：4 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：65 处（48 行）；【未找到依据】：0（疑似当事实 0）；术语/禁用命中：error 0 / review 0

无戳数字示例（前 15 条，共 65 处 / 48 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:36 — `500 ms`（\| `INV-24-03` \| IO 无锁：`prepare`（模拟线程持锁快照）→ LLM（后台线程，无锁）→ `commit`（模拟线程 `Phase::Command` 持锁裁决/落档）；模拟线程从不 `await`/阻塞于网络 \| 代码审查 + `sim_step_unaffected_by_llm`（注入 500 ms 延迟，模拟步 P95 不变））
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:57 — `400 tick`（\| 2 \| 编年史摘要 \| `ChronicleSummary` \| 每游戏年（400 tick）或 50 条重大 `Fact` 增量合并 \| `ChronicleBrief`（段 21 侧车） \| 3–5 条 bullet、每条 ≤60 字、`source_event_ids ≤3`；失败保留旧 brief \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:60 — `3 年`（\| 5 \| 低频策略提案（可选、默认关） \| `PolicyPropose` \| 每政权每 3 年（可配） \| 经 `Adjudicator` + `can_start` 后转 `NarrativeCmd::PolicyIntent`（`effects_enabled=true` 才可用） \| 合法动作清单 + 动态参数候选（每次 ≤20，分页）；每政权冷却）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:355 — `5 条`（\| `ChronicleSummary` \| `bullets` \| 3–5 条；每条 `{text ≤ 60 字符, source_event_ids ≤ 3}` \| 每条 `source_event_ids ⊆ 输入事件`；不生成新事实；失败保留旧 brief \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:513 — `120 s`（\| `TaskSpec.timeout_ms` \| `u32` \| 20 000（长任务 15 000–60 000） \| 1 000–240 000 \| `[设计估算]`（R-MM §4.6.1；28 的 `urlopen(timeout=120)` 为 120 s 旧值） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:532 — `2 KiB`（\| `raw` 日志截断 \| 字节 \| 2 048 \| ≤2 KiB \| `[设计估算]`（R-MM §4.7 安全条） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:545 — `3 年`（- 冷却与配额：每实体/每政权冷却（如 `PolicyPropose` 每政权 3 年）；`daily_cap` 与任务配额；）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:569 — `13 个`（- **预过滤**：生成前调用各 owner 系统的 `can_possibly_start()` 式纯函数过滤（不满足者不进候选）；动作注册表与参数来源静态登记（13 个来源类别可借鉴，本作按 08/06 领域裁剪）。）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:588 — `15 s`（- `Stage 2 DiplomacyJudge`（Fast、15 s、≤200 tokens）：输入＝玩家消息 + 回复文本 + **世界状态摘要**（当前关系值、条约、是否交战、稳定度、GDP 代理量——修复 29 裁判不看世界状态的缺陷）；输出 `{agreement_reached, agreement_type, summary, relatio）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:624 — `2 KiB`（- 录制行字段（JSONL，见 §3.3）：`key, schema_version, task, task_name, world_id, tick, model, params, prompt_hash, raw, parsed, provider, latency_ms, created_at`；`raw` 落盘可完整（仅日志截断 ≤2 KiB），`c）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:671 — `7 个`（2. **任务分档与注册表**：`Fast`/`Normal` 两档模型；只有注册表里的 7 个任务能调 LLM；provider 调用在类型上不可直达（CI 检查调用点，修 28 两处绕过网关）；）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:681 — `6 条`（\| `StoryExtend` \| Fast \| 按 `Fact` 类型概率（战斗 0.4、关系大事 0.6、日常社交 0.08）；全局每分钟 ≤6 条 `[设计估算]` \| 1 200 \| 300 \| 20 s \| 4 \| 200 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:682 — `1 年`（\| `ChronicleSummary` \| Fast \| 每 1 年（400 tick）或 50 条重大 `Fact` 增量合并 \| 1 800 \| 600 \| 30 s \| 1 \| 10 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:683 — `45 s`（\| `DiplomacyReply` \| Normal \| 玩家发起外交时（可流式） \| 1 200 \| 400 \| 45 s \| 2 \| 按玩家 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md:684 — `15 s`（\| `DiplomacyJudge` \| Fast \| 回复完成后 1 次 \| 1 000 \| 200 \| 15 s \| 2 \| 按玩家 \|）

### 25 — 25-美术素材规格与像素动画管线.md

- 字数：23583 / 下限 6000（OK）；行数 1169；状态戳统计：推算×11、代码事实×13、未找到依据×1
- 头信息块：5/5 字段，最近修订含 R1（OK）；统一骨架：5/5（OK）；§0 一句话结论：行 7「0. 一句话结论与范围」
- 锚点：0（project_id:path:line 0，path:line 0；已校验 0，有效 0，失效 0，外部未校验 0）
- C/GAP：提及 6/6（C/A：4/4；GAP：2/2）
- 跨章引用：0 处，失效 0；内部链接：0 处，失效 0
- 无戳数字：826 处（312 行）；【未找到依据】：1（疑似当事实 0）；术语/禁用命中：error 0 / review 0

无戳数字示例（前 15 条，共 826 处 / 312 行；JSON 保留前 50 条）：

- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:9 — `16 px`（**一句话结论：用「16 px/格」的低像素密度基线（不默认 2×）+ 五轴复用（模板/色系/部件/缩放/阶段）+ T0–T3 资产分级 + Aseprite CLI 唯一导出 + 自研 `pack_atlas` + 全脚本化门禁（`check_art`/`icon_check`/`artqa`/`fx_check`），把 148 候选 → 300+ 物种、）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:11 — `581 帧`（- **本章 owner**：`ArtDef`/`SpeciesArt`/`AnimDef`/`Variant`/`AtlasMeta`/`FxDef`/`FxAct`/`IconDef`/`PartDef`/`ArtGenJobSpec`/`ArtAssetRecord` 的字段规格；素材五元组（画布/占格/anchor/命中盒/备注）全表；逐帧动画默认表）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:31 — `16 px`（\| 2 \| **基线密度 = 16 px/格，不默认 2×**；高精度档只做可替换源 `*_hd`，不改 `px_per_cell` 语义 \| §1.1；`grep` 验收：无「默认 2×」表述；`*_hd` 仅 M5 评估（Q-25-05） \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:35 — `4×`（\| 6 \| **事实动作由模拟事件驱动，装饰动作由显示时钟驱动**：命中/落锤/交接帧对齐裁决 tick；循环/水纹/火苗/风摆由 `DisplayClock`（限速 4×）推导，不用真实 `Time` \| 10 §1.4/§6.2；§5.4；ART-T03/T26 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:36 — `100 ms`（\| 7 \| **10 fps（100 ms）为默认帧率**；idle 4–6 fps；walk 8–12 fps；攻击/死亡逐帧可变时长；12 fps（83/84 ms）只作可选档 \| §5.1–§5.2；ART-T12；`[依据: X-AT §4.2 AT-08]` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:38 — `100%`（\| 9 \| **许可白名单 = CC0 / OGA-BY 3.0+ / CC-BY 4.0（字体另加 OFL-1.1）**；CC-BY-SA、GPL 默认禁入主线（仅独立 mod 包 + 主进程批准）；CC-BY-NC 一律禁；外部素材 100% 登记 `SOURCES.csv` 且发版生成 `THIRD_PARTY_NOTICES.txt` \| §7；AR）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:39 — `0%`（\| 10 \| **AI 仅作草稿**：不得裸入仓；须限色/重描边/改轮廓/重摆关键帧后登记 `ai_assisted`；T0 关键轮廓 AI 直接像素 0%、全项目 AI 直接像素 ≤30%；按 Steam/itch 要求披露 \| §8.6；ART-T21；`[依据: X-AT §2.8.4 AT-28；SHARED_CONTEXT §9 M-06]` \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:40 — `32×`（\| 11 \| **图标由注册表派生、像素直出**：Aseprite/像素源为正式来源（SVG 仅草稿）；32×32 网格、28×28 内容、四边 2 px 留白、1 px `#2a1a12` 描边、每图标 ≤16 色、一物一图；WCAG 3:1/4.5:1、24 px 与 16 px 缩略、色盲模拟 \| §5.7/§10.2；引用 11 §5–§6；ART-）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:51 — `8×`（\| 观感公式 \| **低像素密度 + 极高内容量 + 强轮廓 + 可换色/可组合 + 统一光照/粒子/后期**（8 维可测，见 §1.2） \| 第三方观察 + 归纳：WorldBox 原生瓦片 8×8 px、单位 8–10 px、图标 28×28 px、建筑 23–34 px，观感来自 185 瓦片/去变体 71、52 表型/5 色阶、88 旗色、116 特）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:65 — `24 px`（\| D6 UI 与图标 \| 可读性、体系感 \| 24 px 唯一轮廓、对比度、色阶数、三类语法盲测正确率 \| §5.7；M-07/M-22/M-23；11 §5 \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:76 — `100%`（\| M-02 \| 调色板闭合率 \| 颜色 ∈ 批准盘的比例 \| 100%（素材）；透明像素 RGB 为 0 或描边色 ≥99% \| 全部 \| CI \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:77 — `1 px`（\| M-03 \| 描边与 Alpha \| 外轮廓 1 px 且为 `#2a1a12`（P02）的比例；alpha∉{0,255} 像素占比 \| ≥90%；半透明像素 ≤0.5%（渐变/发光/阴影层除外） \| 角色/建筑/图标 \| CI \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:78 — `5 个`（\| M-04 \| 明度层次 \| 灰度直方图峰数、最小/最大亮度级差（L*） \| ≥5 个可分辨亮度级；明暗极差 ≥25 L* \| 角色/建筑/图标 \| CI \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:79 — `25%`（\| M-05 \| 轮廓对比 \| 轮廓像素均色对草地/沙地/夜底的 WCAG 对比度 \| ≥3:1（或描边像素占比 ≥25%） \| 角色/生物/图标 \| CI \|）
- 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:80 — `100%`（\| M-06 \| 轮廓唯一 \| 二值轮廓哈希两两不同 \| 同类别 100% 唯一；换色变体允许同轮廓但须有色系哈希 \| 图标/物种 \| CI \|）

问题清单：

- [warn/not_found_mention] 从零开始的全新worldbox文档大全（也是最初的草案）/25-美术素材规格与像素动画管线.md:52 — 【未找到依据】出现（已有限定语境，人工确认）：\| 简洁边界 \| 不做 3D 几何/深度图；2D 法线光照、视差、高档体积光/雾属 2D 范畴（C-18）；不把「星之海」的分辨率（640×360 仅社区说法）当事实 \| 【未找到依据】分辨率级结论仅标 `[待验证]`（ART-B §7.3） \|

### 26 — 26-Demo与逻辑验证用例集.md

- 状态：**缺失**（planned_new_chapters 新增章，R1 尚未创建）
- 认领编号（待落盘后覆盖）：GAP-10、GAP-11、GAP-15、GAP-18
- [error/missing_file] 从零开始的全新worldbox文档大全（也是最初的草案）/26-Demo与逻辑验证用例集.md — 新增章节文件缺失（planned_new_chapters）

### 27 — 27-术语表与决策记录索引.md

- 状态：**缺失**（planned_new_chapters 新增章，R1 尚未创建）
- 认领编号（待落盘后覆盖）：DR-01、DR-04、GAP-01、GAP-22、GAP-23
- [error/missing_file] 从零开始的全新worldbox文档大全（也是最初的草案）/27-术语表与决策记录索引.md — 新增章节文件缺失（planned_new_chapters）

---

### 附：检查项清单

1. file_inventory：19 基础 + 9 新增文件存在性与未授权文件
2. header_block：头信息块 5 字段（文档版本/最近修订/主责/上游/下游）且最近修订含 R1
3. skeleton_sections：统一骨架 5 节（调研依据/决策记录/验收与测试/开放问题/读完必须能回答）
4. word_count：中文字符数 ≥ 每章下限（R1_CHAPTER_BRIEFS §2.0）
5. evidence_stamps：带单位/预算/阈值数字须带六档戳或 [本稿推断，待验证]/【原型实测…】/[依据:]
6. not_found_as_fact：【未找到依据】当事实检测
7. anchors：project_id:path:line 与 path:line 锚点计数；reports/synthesis/repos 等路径存在性与行号范围校验
8. terms_forbidden：禁用表述、旧词与已裁决冲突关键词
9. cross_refs：“见 NN 章 §x”跨章引用目标章节/小节存在性
10. cgap_coverage：各章是否提及认领矩阵分配的 C-xx / A-xx / GAP-xx
11. markdown_links：Markdown 内部 .md 链接目标存在性
