# 蓝图工程共享上下文（SHARED_CONTEXT）——所有子进程开工前必读

> 本文件由主进程维护，是所有子进程之间的**信息同步单点**：已锁定的方向、技术栈、约束、禁止事项与开放问题。子进程**不得直接修改本文件**；需要补充/纠错时写入 `synthesis/blueprint/INBOX.md`（追加式），由主进程定期合入本文件并在 `synthesis/blueprint/iteration-log.md` 留痕。最后更新：2026-12-21（§17 恢复更新：D48–D51、V0 实测现状、在飞分支、子进程宪章；此前 2026-12-18 fix-patrol-f-r2 补 M-14 收口与 HashCadence 现状注；2026-12-21 docs-backfill-d52-d53 追加 §18：D52/D53 IDEAS LAB 裁决）。

## 0. 主进程统筹原则

- 主进程永远是统筹规划者：只维护状态表、派发与审查、裁决冲突、防止方向跑偏；源码/资料的细读与撰写全部由子进程完成。
- 子进程只在各自获准路径读写；跨领域发现写入 `INBOX.md`，不要越权修改他人的文件或蓝图正文（除非任务明确要求改写该蓝图章节）。
- “合理最优”：优先保证整体架构、核心循环、可玩闭环、性能基线、美术一致性；小部件不钻牛角尖，每条设计写清已知局限与代价上限。
- 质量底线：真实锚点（`路径:行号` 或 URL+日期）、推断标 `[推断]/[归纳]/[自述]/[待验证]`、禁止编造、简体中文正文、无上限原则（下限不是上限）。

## 1. 已锁定的方向（v0，可被证据推翻但须写入 INBOX 并说明理由）

- 目标产品：2D 俯视像素风世界沙盒《新世界盒》（暂名），玩家是上帝；WorldBox 的上帝视角/笔刷/大地图缩放 + 矮人要塞式个体可追溯 + 雨世界式生态行为；核心卖点是“每个生物/人都有自己的理由，可点开查一生”。
- 技术栈（来自草案 `00-总纲要.md`/`18-启动提示词.md`，待扩展调研与原型验证复核）：
  - 语言/内核：**Rust**，模拟内核为不依赖引擎的独立 crate（确定性、可测试、可无头运行）；
  - 视图层：**Bevy**（版本以调研时的最新稳定版为准，草案写 0.18；需在原型中确认）；
  - 数据：数据驱动内容（schema 待内容研究定稿），存档确定性与版本迁移；
  - 渲染：像素完美缩放、瓦片层、精灵动画、2D 光照/着色器。
- 蓝图基底：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 19 份 v0 文档（00-总纲要 … 18-启动提示词）；最终目标是把它们多轮改写为“只差填代码”的实现级蓝图，并新增章节（19 元素网格物理、20 生物图鉴与交互规则、21 天气灾害与神力、22 宏观历史与涌现叙事、23 联机与 Mod、24 LLM 叙述层、25 美术素材规格与像素动画管线、26 Demo 与逻辑验证用例集、27 术语与决策索引）。
- 环境：Rust 1.100.1 已安装于 `E:\rust\cargo\bin`（`CARGO_HOME=E:\rust\cargo`，`RUSTUP_HOME=E:\rust\rustup`；C 盘已满，工具链装在 E 盘）。子进程调用 Rust：`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'`。Node v24、Python 3.14/3.13/3.11、Go 1.22、.NET 7 可用。代理：`http://127.0.0.1:7892`。

## 2. 证据地图（去哪找）

- 43 个输入目标调研：`reports/<id>/{REPORT.md, SUMMARY.md, ESSENCE.md, APPENDIX.md, READING_LOG.md, notes/, DEEP_DIVE_*.md}`；清单见 `workspace/manifest.json`。
- 专题聚合（将产出）：`synthesis/themes/NN-<slug>.md`；分册：`synthesis/volumes/`；总纲：`synthesis/MASTER_ARCHITECTURE_BIBLE.md`。
- 扩展调研与蓝图研究：`synthesis/blueprint/*.md`（`00-baseline-review.md`、`art-baseline-research.md`、`research-*.md`、`ext-research-*.md`、`prototype-results.md`、`review-rounds.md`、`iteration-log.md`）。
- 术语与冲突：`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_PRESCAN.md`、`synthesis/CONFLICT_ADJUDICATION.md`。
- 历史复盘（只读参考）：`E:/worldbox/docs/`、`E:/worldbox-审查/reports/`、`E:/worldbox/HANDOFF.md`、`下一步和当前.md`。

## 3. 禁止事项

- 不修改 `repos/`、`web_refs/`、`E:/worldbox/`、`E:/worldbox-审查/`；不运行被调研项目的构建/脚本。
- 不越权写其他子进程目录；不编造事实/路径/数字；不把 README 营销语当结论；不把 `[推断]` 写成确定事实。
- 不为小部件牺牲整体；不重复造轮子（先用成熟实现，自制须基于成熟实现并说明理由）。

## 4. 开放问题（待裁决，最新状态看 INBOX）

> **2026-12-18 注（patrol-f r1 复核）**：Q1–Q6 均已在后续裁决/章节中闭合，以下保留原文作历史——Q1 见 02 §3.1（三层混合：场层+实体层+视图层，内核禁用 `bevy_ecs`/`hecs`/`shipyard`）；Q2 见 10/25 章与 R0 `C-03/BEVY-01`（Bevy `=0.20.1` 视图层，CPU 权威）；Q3 见 02/20 章与 R0 `C-03/CRATE-03`（RON 内容 DSL）；Q4 见 23 章与 `C-03/NET-01`（锁步/权威主机可切换，P2 预留）；Q5 见 24 章与 R0 `C-03/CRATE-12`（可选、离线可复现）；Q6 见 R0 `C-04/TIER-01..04`（512²/1024²/2048²/压力档）。最新以 `CONTRACTS-R0.md` v0.3.2 与各 owner 章为准。

- Q1 模拟内核是否采用 ECS（bevy_ecs 独立使用 / 自研 SoA / 混合）——等 ext-research-sim-foundations 与专题 04。
- Q2 渲染路径：Bevy 默认 2D vs 自定义 wgpu 管线——等 ext-research-rendering 与原型。
- Q3 内容数据格式：RON/TOML/JSON + 代码生成？——等内容研究定稿。
- Q4 多人联机是否进入蓝图主线（P0–P2）或仅设计预留接口。
- Q5 LLM 叙述层的定位（可选模块，离线可复现）。
- Q6 世界规模目标（512²/1024²/2048²）与性能预算（tick 时间、实体数上限）——等原型实测。

## 5. 主进程已裁决事项（最新在前；详见 `synthesis/CONFLICT_ADJUDICATION.md`）

- **A-01 每格 16 B 热层注册表**：`state` 为火/冰唯一权威，`flags` 移除火/冰位；`grazed/recover` 入暖层；`shadow` 派生；删 `river_flow`（`flow_dir`+`RiverClass`）；字段布局已由 R0 v0.3.2 `C-01/H-01..H-12` 冻结为 12 字段零填充 16 B（`biome@0, resource@1, elev@2–3, water@4, moist@5, temp@6, veg@7, tree@8, flags@9, flow_dir@10, state@11, owner@12–15`；`state` 位 0–1 火/2–3 冰/4–7 演替阶段，见 `C-01/STATE`；旧 10/11 字段与 `rsv` 措辞作废）。总预算 16 B/格（1024²=16 MiB、2048²=64 MiB）。热层新增字段须改注册表与 `size_of` 断言。
- **A-02 元素层为稀疏覆盖层**：主世界不做全图落沙/气压；第 19 章稀疏元素覆盖层（4 B/格，仅活跃 32×32 块，4 KiB/块），crate `wb_world::elem`，火/水以 04 章 `Burns`/`water` 为权威，经 `HeatSources`/`water`/`Burns` 三接口交互；GPU 仅视觉。
- **A-03 尺度换算**：1 格=4 m、10 tick/s → `p = v(m/s)/40` 概率门/冷却；任何“每 tick 扩散一格”必须附换算依据。

## 6. 主进程已裁决事项 · 基线/前作（DR-01…DR-08 摘要；详见 CONFLICT_ADJUDICATION.md §B）

- 双层编号：L-xx 根因层（15 号 §1.5）+ L01–L36 规则层。
- 唯一数字来源：`synthesis/blueprint/evidence-ledger.md`（待 R1 建档，骨架用 research-prior-lessons §4.2）；数字必须带六档状态戳 + 行内依据；旧 V1 数字标 `【旧构建】`；蓝图 13/14 前作基线只用 V2 20,000 步（EV-05）；bench 以 `E:/worldbox/docs/bench.md` 那套为唯一历史参照。
- 15 号由 R1 授权修订（L37–L40、重写复盘记录状态，保留原编号与证据戳）。
- 沿用常量：1 格=4 米、10 tick/s、400 tick=1 年、DAY_TICKS=240、对照种子 135/136/3271；不沿用抽象乡民 5 万–20 万、MAX_TOWNS=48、6 texel/格纹理、16×16 营地锁区。
- 原型迁移门：引用原型结论须附 fixture+test+差异说明或标 `[原型未迁移]`。
- 证据等级：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断；闭源机制只写“公开声称/第三方观察”。
- 旧脚本仅 `tools/legacy/` 或 `docs/evidence/legacy/` 作历史对照；新 `wb_headless` 用 Rust 重写。

## 7. 主进程已裁决事项 · 专题 06 上报（C-01…C-04 摘要；详见 CONFLICT_ADJUDICATION.md §C）

- AI 分层：可见个体（≤~2000）=效用+数据 Job+阶段枚举+分桶 driver+声明式预留；宏观/离屏=人生事件加权抽签（补冷却/互斥/parent_event_id）或 JSON 事件；HTN 仅关键个体（4ms 后台队列、≤128/tick）；行为树仅局部动作序列；GOAP 零实现，不得写成已有实现。
- 术语：思考树=只读选择器（无跨 tick 状态）；行为树=局部动作序列；KeeperRL ByCollective=固定优先级瀑布；Context Steering=局部避障≠影响图；影响图保持低置信设计建议。
- LOD 确定性：update_rate/离屏档位由逻辑固定或存档保存，不得由渲染相机决定；派生种子+累计 dt 概率门。
- I-01 脚本五条硬约束：仅扩展四类（条件纯函数/权重数据/事务 Effect 回调/元数据注册）；不进每 tick 热路径；不改世界不持引用；只读快照+派生 RNG+限时限调用沙箱+降级；VM 选型只做离线评估。

## 8. 主进程已裁决事项 · 专题阶段汇总（D-01…D-10 摘要；详见 CONFLICT_ADJUDICATION.md §D）

- D-01 分层字段注册表：热层 TerrainBase 16B（state 火/冰权威、flow_dir 低 5 位等级、flags 去掉火/冰位）；recover/grazed 入 64×64 懒分配 EcoDynamic；shadow/river_flow 派生。
- D-02 确定性 L1/L2/L3 分级（L1 同构建同平台同种子逐字节一致为首版硬门禁）；积分补结须等价测试；LOD 由持久状态分区。
- D-03 内核显式 SoA+世代槽位+u64 ID+固定阶段+定向事件/命令队列，不用 ECS 当数据库；ECS 仅 wb_app；纯类型契约 crate wb_api；Bevy 0.20.1 + 自研像素相机/分块瓦片/单 pass 光照；bevy_ui + egui 调试；工作线程不建 GPU 资源；PowerOp 命令化可回滚。
- D-04 联机：P0–P1 单机确定性；P2 主机排序确定性合作锁步（commit_tick=host_tick+D，D=2）+ wb_save 快照切换+缓冲重放+Epoch；不做 P2P/预测回滚；Mindustry 非锁步。
- D-05 经济 T0→T3 分层：T0 库存池+配方+最低库存派单 → T1 聚落 Market（16 商品定长 GoodMap，Q12 定点供需反馈价）→ T2 Coin 商品+价差商队 → T3 税-国库-稳定度；不做一般均衡；运行期经济必须 tick。
- D-06 寻路：8×8 空间桶 CSR+位图；同模拟线程跨 tick 分帧+发布式只读；32×32 分区+Portal 粗图；A* poll 384/2048；共享目标流场+1ms/tick PathQueue；影响图只打分/steering 不进代价；JPS/D*Lite 不用；Mindustry 流场 8ms。
- D-07 三层生态（物种目录+表型变异 / 植被功能型+NPP 慢层 / 离屏 Auto-Evo-lite）；随机 hash(worldSeed,…)+入档 PRNG；群系“后者覆盖”（rocky-wasteland 首位）。
- D-08 轻物理+数据表群系；26 无雨影、05 温室量纲错、02 无风带、24 细胞 14 项。
- D-09 wb_script 只依赖 wb_core+wb_api；只读 Observation→白名单 Intent；失败回退原生 AI；纯类型入 wb_api。
- D-10 性能数字唯一来源 PERF_BUDGET.md / EV-P；实测 CA 1024² 1.79ms、2048² 7.74ms 等。

## 9. 主进程裁决（R1 期间 · 2026-12-17 晚；来源：INBOX 裁决请求、R1 章节上报、redteam 摘要）

- **M-01 内容规模口径（裁 r1-ch01 vs 13 §1.4）**：`C0/C1/C2` 是基准**档位容量**（C0=40 物种/≈1,000 规则；C1=150/5,000；C2=300+/10,000，`PB-07a…c` 保留）；**里程碑门槛**按 01 X1/X2：首批 40 → 二批 ≥120 → 三批 300–500（120 为最低门槛，档位容量 150 给余量）；**规则规模门槛**以 01 X2 / R-CR / 20 章为准：编译后可求值规则 20,000–50,000（模板×标签展开，非手写），基准档 C2 至少 10k、最终以 20k 为达标线（13 `O-13-10` 注明）。13 §1.4、01、16 C1、20、26 按此对齐；13 §1.4 可加注「X 系列门槛见 01 §7.1 / 20 章」。
- **M-02 群系语义最终口径（裁 r1-ch04 上报）**：D-07 不变——**后者覆盖**（`priority` 升序；无条件兜底 `meadow`/`rocky-wasteland` 置首 `priority=0`；命中继续、后匹配覆盖前者；校验可达性/唯一 priority/遮蔽报告）。04 §2.6 为 owner 写法，03 §4.10 `biomes.ron` 语义必须同步（不得写成“命中即 break”）。
- **M-03 美术三裁决（ext-aiart 决策请求）**：① 采纳 **自动法线为默认**、手绘仅崖/山/建筑/巨兽等关键资产（AP-01/ART-14）；② 10 §7.4 与 25 统一 **P60 = `#ff3b30`**，并声明「源调色板 vs 着色参数」边界（ART-17/AP-19）；③ 纹理预算统一为一张表：**low ≤16 / medium ≤64 / high ≤128 MiB**（含法线与字体；high 仅 `atlas_entities` 4096²），10/13/25 一致。
- **M-04 第 20 章内容数据裁决（bestiary 上报）**：Q-20-1 规则原子以 `wb_data::dsl::atoms` 为单一真源；Q-20-2 新增 45 条物种的 T0/T1 美术归属按 ART-P T0 40 种预算裁剪；Q-20-3 `evolve_from` 权威文件定为 `assets/species/_lineage.ron`，与 `SpeciesPrototype.evolve_from` 双向校验。
- **M-05 脚本/WASM 口径（I-01 细节补充，不改 verdict B）**：蓝图主线仍是数据 DSL（不建 `wb_script`；脚本化 mod 运行时 deferred）；若 P3 可选 WASM mod 运行时启用：**wasmi 为确定性默认后端，wasmtime 仅离线/竞技场加速**；Rhai 仅点缀（≤~20 次/tick）；脚本子预算 0.4 ms 仅作 P3 条件性预留，不进 13/23 主线预算。
- **M-06 AI 素材与工具（ext-aiart 采纳）**：25 章采纳 `tools/artgen`（幂等 job+内容哈希+check_cost 预算门+catalog lint+raw/approved 分离）与 `tools/artqa`（色数/网格/alpha 二值/四边透明/接缝比/帧间调色板漂移/脚线循环/唯一性，硬/警分级），AP-13…AP-18；AI 仅草稿/变体/图标/非 T0 基础帧，总 AI 像素 ≤30%、T0 关键轮廓 0% AI；合规登记（人类修改/Steam 申报/中国《标识办法》2025-09-01）。pixelfx 采纳 PF-01…PF-24：显示时钟+派生 RNG、`FxAct` 仅表现层（hit-stop 不冻结 10 Hz tick）、`fx_check` 9 门禁、全屏天气/核爆大表不入库（走 WGSL/小 one-shot 烘焙）。

## 10. 主进程裁决 · 内容数据第二批（M-07，2026-12-18 初；来源：content-buildings 上报 / content-data 交叉核对）

- **M-07-1 16 Good 口径**：`GoodMap` 槽位固定 16 个核心商品（D-05 不变），**不含 `Potion`**；药水/消耗品走 ext 槽（内容侧已用 8 个扩展槽解决）并在 08/09 章 R2 统一表述；`butcher.tool_req="knife"` 映射到 `flint_knife` 工具 id。
- **M-07-2 科技研读节奏**：草案 08 `learn_tick` 逐 tick 累加会使 20 点科技数刻完成——改为 **40 tick 周期结算**（与账期月/经济周期一致），08 章 R2 修订。
- **M-07-3 战利品与稀有掉落**：27 条战利品与 `drops.rare` 1:1 对应，**默认不进 `Luxury` 槽**。
- **M-07-4 平衡锚**：1 农夫 ≈ 养 5–6 人，与「成人 5–6 营养单位/年」一致，作为 T0 经济与人口平衡基准锚点。
- **M-07-5 内容规模落盘**：物品 271（244 主表+27 战利品，21 类目，16 Good 全覆盖）、建筑 105（11 类目）、配方 87（6 条生产链）、科技 55（E0–E6：7/9/8/10/8/7/6，13 文化变体）、职业 52（JobKind 28 桶、43 技能）、T0 价表 24 商品 + T1 参数；`synthesis/blueprint/data/items_buildings_tech.sample.ron` 71 条。

## 11. 主进程裁决 · R2 过渡期（M-08，2026-12-18）

- **M-08-1 Demo/V 编号归口**：里程碑 V 系列**以 16 章 `V0–V4` 为唯一编号**（V0 垂直切片门、V1 demo 剧本、V2 数值/故事长跑、V3 性能/生态/灾害回归、V4 美术/截图/跨平台）；26 章的旧 `V1–V6` 在 26 章内做映射表（旧→新）并注明；`EV-DEMO-xx` 仅作用例 ID 前缀，与 V 系列分离；14 章 EV-DEMO 引用 26 的登记。
- **M-08-2 `world_hash` 与 `StateHash` 口径（裁 mini-sim/save-bench 发现）**：`StateHash`（每 tick/每阶段可用的轻量增量哈希）≠ `world_hash`（全图事实哈希，覆盖事实、排除叙事/派生/诊断）。`world_hash` 全图只在存档、回放检查点、失步诊断等低频点计算（默认每 400 tick 或命令驱动；实测 1024² 约 23.2 ms、2048² 93.7 ms，禁止每 50 tick 全图造成帧尖峰）；`Fact`（改变世界事实）才进 `world_hash`；叙事/诊断类 Fact 不进（与 D-23-15 一致）。12 章 owner 在 R2 写明并给出 `HashCadence` 配置；14/26 的确定性测试用正确口径。
- **M-08-3 Mod 多父继承**：**last-wins**（按拓扑/声明顺序，后声明父覆盖前父；同层同字段冲突报诊断）；专题 13 C2「首父优先」标 superseded。
- **M-08-4 23 章 D-23 系列采纳**：不新增 `Receipt::Rejected`（改用 `NetMsg::RejectIntent`+`RefuseReason`）；联机会话控制命令用 `Issuer::Player(host_peer)` 广播，不新增 `Issuer::Host`；`Diagnostic` 类 Fact 不进 `world_hash`；`NarrativeCmd` 归 24 章定义、主机统一调用并广播 `NarrativeRecord`、H18 只读脱敏。
- **M-08-5 `effects_enabled`**：24 章 `NarrativeCmd` 的效果性变体首发**默认关闭**（仅叙述/记录启用）；重访条件：回放测试通过且 08 章确认经济/外交无副作用。
- **M-08-6 命名消歧**：`PatchOp` 专指 `wb_mod` 的闭集补丁操作（23 章）；20 章 `CreatureDef` 内的补丁字段在 R2 改名为 `overlay_ops`/`mod_ops` 以免同名不同义。
- **M-08-7 纹理预算（重申 M-03）**：low≤16 / medium≤64 / high≤128 MiB（含法线与字体）；high 主图集 `atlas_entities` 4096²，其余图集 ≤2048²；旧「3×2048²」标 deprecated。
- **M-08-8 `.claude` 与 `workspace/state` 纪律**：状态文件仅主进程改；子进程只写各自产物与报告。

## 12. 主进程裁决 · R1 开放项总台账批量采纳（M-09，2026-12-18；来源 `synthesis/qa/r1-open-items-triage.md`）

主进程**整体采纳**台账中 `T-01…T-32` 的「建议裁决」列（逐条以 `r1-open-items-triage.md` §2 表中建议文本为准），要点：
- **T-01** 积分层 `INTEGRATE`/`SimMode::Integrated` 默认关（默认档仅启用脏块跳过+分频）；严格等价测试后方可启。
- **T-02** `BlockPresence` 为 **768 B/chunk**（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB），CSR 6 层 `starts` 384 KiB@1024²；R0 `C-04/MEM-05` 96 B 算术错由 R0 v0.3 勘误。
- **T-03** `Ledger`/`corpses`/`meals`/`detritus_pool` 入 16B/18B 子区（`Burns` 按 `C-01/W-04` 稀疏入档），由 12 owner 登记进 R0 §3.4（R0 v0.3）。
- **T-04** 过绘分档：low/medium ≤2.5×、high（仅桌面独显）≤10×；起步可见实体 ≤5,000。
- **T-05** `GroupAgent` 与 `expand(seed, group_id, tick)` owner=06；02 登记类型。
- **T-06** 06 扩展组件入段 7 `roster` 分页热列、`RelGraph` 入段 8、`NameRecord.meaning_id/taken` 入档并由 `world_hash` 覆盖。
- **T-07** T3 税—国库—稳定度入主线（owner 08 `TAX`/`SYS-0071`，周期 40）；`Coin` 仅作 T2 普通商品。
- **T-08** 编号归口按 M-08-1（16 章 M0–M9/C1–C6/A1–A3/V0–V4 唯一；26 给 V1–V6→V0–V4 映射）。
- **T-09** A-03 `p=v/40` 仅约束环境扩散/概率门；具名实体位移按逻辑格/tick 三档步速（`MOVE`）。
- **T-10** v1 单一 `wind.dir`（默认 West）；3 风带 P1 重访。
- **T-11** `lapse_c_per_m=0.35` 保持 `climate.ron` 可配（`[设计]`）；高程量程按 03 的 `i16`/`elev_range_dm`。
- **T-12** 18D 子区增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数）。
- **T-13** 个人知识/退避/黑名单/`KnownGrid` 入段 12 `beliefs` 冷页（入档；不直接入 `world_hash`，按 12 章规则）。
- **T-14** 水力侵蚀首版 `erosion=none`，保留参数/预算；开启须升 `GEN_VERSION` 并重录生成金值。
- **T-15** `BlockMapSpec` 归 11 编辑器规格；03 只 owner 数据结构与导入校验。
- **T-16** 智慧种族复用 06 `Person`；05 保留 `sapience` 标签与神话状态机；地精走 06/08/20 内容。
- **T-17** 首版 P0 `LifeEvent` 12 个（marry/have_child/apprentice/migrate/move_out/inherit/start_job/quit_job/promote/convert_faith/befriend/feud），其余 P1/P2。
- **T-18** 省份/城邦联盟/党派/政策首版不做（M12+ 可选）。
- **T-19** E 组 7 项神力图标随 21 `powers.ron` enabled 条目按 `every_power_has_icon` 强约束；`nuclear` 首版照常交付。
- **T-20** 调试控制台/外部控制面不入玩家发布面（debug feature，默认关）。
- **T-21** `LayerId`/`LayerState` 首版留 `wb_app`/`wb_render`，不进 `wb_api`（H15 需要再走 R0 变更）。
- **T-22** L1 为硬门禁、L2 生成金值双平台对齐；L3 热点定点化按 M13 压测后走 R0 变更。
- **T-23** 教训编号按任务卡/DR-03：L37 确定性三件套 / L38 显式迁移与内容生成指纹 / L39 事件史持久化与事实叙事分离 / L40 内容加载期校验门禁；R-PL 原四条保留 L41–L44。
- **T-24** 实现仓库 I0–I6 ↔ M/C/A/V 以 16 §1.6 映射表为权威；I 轴 `impl-i*` 与 M/C/A/V 不合并编号；R2 对齐 `impl_tasks.csv`。
- **T-25** `presim_days=730` → `presim_ticks=800`（20 经济周期）；`spin_up_cycles=150` 按报告换算入 `gen_params`。
- **T-26** V0b 交付 1 个示范神话 `dragon` + V0 示范神力集，不计入 C3/C5 广度。
- **T-27** M1 建 2048² 基线如实标差距（不判失败）；默认验收档 1024²；GATE-10/11 随 bench 激活。
- **T-28** 许可红线采纳 17 §6.4：GPL/CC-BY-SA 仅学设计不入主线；无 LICENSE 仅阅读/引用不拷贝；AI 直接像素 ≤30%、T0 关键轮廓 0%（与 M-06 一致）。
- **T-29** `manifest deep.ok=false` 不影响证据等级（17 §2.1 表注说明）。
- **T-30** X8 联机/Mod/LLM 维持 SHOULD/可选（Mod 数据驱动按 I-01/I-03 进主线；LLM 仅可选叙述层）。
- **T-31** 保留 `R-01…R-25` 测试族，26 章索引不改号。
- **T-32** 软件渲染（Minimal 档）不纳入正式发布支持矩阵（仅无 GPU 兜底与测试基准）。
- **T-33…T-40** 均为 CLOSED-BY-R0/M（见台账），各章 R2 只做关闭与引用。

## 13. 主进程裁决 · 观感与缩放（M-10，2026-12-18；用户原话 U24）

- **M-10-1 不以限制单体占屏面积换取观感**：允许近景时个体/建筑占较大屏幕比例；观感由「足够大的地图 + 丝滑缩放 + 内容密度」保证。
- **M-10-2 地图档位**：默认 1024²、正式支持 2048²（512² 小档可选）；**评估更大档 4096²**（内存：16 B 热层 ≈256 MiB + 暖层；生成/CA/渲染预算需实测，列入 R0 待评估/后续大档；不得在未实测前承诺）。
- **M-10-3 丝滑缩放**：连续缩放（非整档跳变）、缩放锚点保持（鼠标/屏幕中心下世界点不漂移）、像素完美与非整数缩放切换规则（低于整数倍用像素完美最近邻取整步进/吸附，高于阈值允许线性过滤或保持最近邻按 10 章像素圣经）、缩放范围覆盖「近景个体级 ↔ 全图概览级」、缩放动画/输入平滑（滚轮/捏合/按键），缩放下 LOD/渲染不进逻辑（D-02/C-03）。
- **M-10-4 载荷**：10 章（渲染/像素相机/缩放规则）、11 章（UI 缩放/小地图/概览）、25 章（近景细节与远景概括的素材规格）、13 章（4096² 档位与缩放性能预算）在 R2 对齐并在 `render-ext` 原型补「缩放阶梯/连续缩放与像素完美切换」基准（若可行）。

## 14. 主进程裁决/方向 · 多尺度世界与连续缩放（M-11，2026-12-18；用户原话 U27）

- **愿景**：「地图足够大、可以不断放大」——从单个像素动画/个体/地形细节，到小地图、大地图、区域、大陆，乃至太空/宇宙级宏观尺度（类 No Man's Sky 的尺度思维 + 地图小地图层级思维）；任意很小一块都包含很多内容（个体、生态、事件、历史）。
- **方向要求（后续 R3 扩展调研 + 实现分阶段，不推翻现行 R0 冻结的 1024²/2048² 默认档）**：
  - **多尺度层级**：像素细节（16px/格、动画帧）→ 格/块（32×32 块）→ 区域（64×64/256×256/1024²/2048²）→ 大陆/星球 → 宏观/宇宙（可选远景符号层）；缩放范围/阶梯连续无级。
  - **无损丝滑放大**：任意缩放级别不丢信息（或丢失的细节可按确定性种子重建）；缩放锚点保持、连续缩放、像素完美/过滤切换；近景显精灵/动画/地形微细节，中景简化为块聚合/图块，远景为宏观色块/概率分布/符号。
  - **LOD 与流式加载**：四叉树/金字塔（quadtree/geo-clipmap/pyramid）、分块流式生成/卸载、mipmap/聚合摘要（不同尺度摘要：人口/生物量/生态/事件/归属）、GPU/CPU 预算与缓存；细节在视野内按需重建，视野外只保留宏状态。
  - **不可见点的计算**：看不见的区域不逐格/逐个体模拟，而用宏观积分（13 章 `INTEGRATE`/LOD Background、D-02 «积分补结等价»）、事件驱动预约（22 章 `schedule_event`）、确定性程序化记账（种子+参数可重建）来「计算看不到的点」；返回视野时 catch-up 到一致（06/13 章 `catch_up`/观察一致性）；守恒账本（Ledger/人口/物料）保证宏观一致。
  - **性能与表现平衡**：以 13 章/PERF_BUDGET/渲染预算为基线，用实测决定各尺度激活范围/更新分频/降级（DEG）；不牺牲默认档 1024²/2048² 的可玩性能；超大地图与宇宙尺度作为可扩展选项与 R3 预研。
  - **跨章落点**：10/11/25（渲染/相机/缩放/素材多尺度）、13（预算/分频/积分）、06/08/22（宏观统计与叙事）、03/04/19（程序化生成与元素）、26（多尺度 vs 单尺度 demo 用例）。
- **下一步**：派发扩展调研《多尺度世界/连续缩放/不可见点计算》（网络检索成熟实现与算法），产出 `ext-research-multiscale-world-zoom.md`（≥15 条可采纳项 MS-01…/开放问题），并在 render-ext/wb_render 原型中补连续缩放验证；不阻塞当前 I1–I3 合并与 R2。

- **M-11 性质声明（用户补充 U27）**：本条是**思想/方向性提案**，不是硬性要求；按流程评估（证据/原型/预算/审校），可部分采纳、延后或驳回并记录理由；与现行 R0 冻结档冲突时以 R0 为准，R3/扩展调研给出结论后再裁决是否进入主线。

## 15. 主进程裁决 · 哈希单源与元素/存档口径（M-14，2026-12-18；依据 R2 E 组 E2-01 与 i1-wbhash 审校）

- **① blake3 单源** = `wb_core::blake3`（i1-wbblake3 `af70113`，官方 105 向量、~900 MiB/s）；`wb_world::hash` 与 `wb_save` 的临时/自写哈希在合并时统一改引 `wb_core::blake3`，删除重复实现（过渡期允许存在但须标注待切换）。
- **② 哈希纯类型单源** = `wb_api`（`StateHash`/`PartsHash` 等）；**节奏类型单源** = `wb_core::hash::HashCadence`（enum：`Every/OnSave/OnCommand/OnCheckpoint`；`wb_api`/`wb_save` 重导出；**规范类型唯一，但 game main `9a12f0e` 仍存 `wb_net/src/hash.rs` 同名异型 `pub struct HashCadence { sync_every, keyframe_every, hash_each_batch }`——D45 C-03 裁删/改名，`fix/patrol-c-r2` `9c0a2bb` 已改名 `NetHashCadence` 未合 main（open，F2-P0-03/H-55）**）；**实现单源** = `wb_world::hash`（`world_layer_hash`/`LightStateHash`/`StateHashCache`/`HashSchedule`；`wb_save::world_hash` 为唯一对外全图 `world_hash`（`WBH2`），`wb_save::blake3` 已为 `wb_core::blake3` 薄重导出）。`world_hash` 全图默认每 400 tick 或命令驱动、`StateHash` 每 50 tick（M-08-2）。**2026-12-18 深夜复核（game main `9a12f0e`：`i1-wbhash` `d7f7d78` + `fix/m14-hash-patrol-c` `c2c985b` 已合）**：M-14 主体已收口——`wb_api` `pub use wb_core::hash::HashCadence`；`wb_save` 重导出；`wb_data` 删除外部 `blake3` 依赖改调 `wb_core::blake3`；`wb_world::gen::hash::Hasher256` 改为 `wb_core::blake3` 增量封装（同 API）并 bump `GEN_VERSION` 2→3 重录金值（地形/气候/群系输出与 2 逐格一致，仅哈希/头变）；`wb_narrative::hash` 直引 `wb_core::blake3`；`wb_mod` 经 `wb_data::hash` 同源。**剩余 open**：`wb_net` 本地同名 `HashCadence` struct（见上；D45 C-03；`fix/patrol-c-r2` 改名 `NetHashCadence` 未合 main）。
- **③ 18C / HeatSources 存档段**：以 R0 v0.3.2（已落盘，2026-12-18）为准——`HeatSources` → 18C；`ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + `elem_backlog_cursor` 入 18C/`chunks_state`。
- **④ 19 章 2b 超预算**（64k dense 4.96 ms vs 0.25/0.50 ms）为已知差距：默认活跃元素上限 16k + 分块轮转/欠账 + DEG 降级；64k 仅压力测试，R0 v0.3.2/v0.4 按实测重估预算（暂不改冻结数字，标待裁）。
- 落点：27 章台账同步登记；相关实现任务（i1-wbhash / i1-wbblake3 / i4-wbsave / 19 章 2b 优化）按此执行。

## 16. 主进程裁决索引 · M-12 / M-13 与 M-13 命名消歧（2026-12-18；patrol-f r1 回填）

- **M-12**：在 `synthesis/` 中未找到独立裁决节/定义（截至 2026-12-18 复核）；编号保留，若需引用请向主进程确认。凡 `M-12` 字样多为美术指标（`M-01…M-28`，25 章/ART 规范）或测试族 `M-12-*`，与主进程裁决无关。
- **M-13**（主进程裁决批次，2026-12-18）：对 R2 台账 NEEDS-MASTER 条目的批量裁决（全部采纳各条建议/默认方案），落盘见 `synthesis/qa/master-rulings-m13-log.md` 与 `CONTRACTS-R0.md` v0.3.2（`R0-DEC-24`、§6.1 变更记录）；覆盖 R2I-0059/0060/0094/0112/0141/0143/0158/0171/0172/0175/0189 等 11 条。
- **命名约定（与 27 章 `K2-62` 一致）**：主进程裁决用连字符 `M-xx`（`M-01…M-14`）；旧里程碑压测节点用 `Mxx`（如 `M13 压测`）；美术指标为 `M-01…M-28`（带“美术指标”限定）；章节测试族为 `M-<NN>-xx`；裸写 `M-xx` 必须带限定词。

## 17. 2026-12-21 恢复更新（D48–D51、V0 现状、在飞分支、子进程宪章）

> 本节为 2026-12-21 主进程恢复轮更新（写前 docs main `c443b4f`）；§1–§16 保持 2026-12-18 快照口径，冲突时以本节与本轮 `directives.csv` 为准。

- **D48（V1 口径，2026-12-21）**：采纳 `synthesis/blueprint/V1_SCOPE_PLAN.md` 推荐 **A**——`D-V1-01…08` 全部签字（V1a/V1b 分组门控；V1 出口 V1-P01…P14 共 14 条；神力 V1a ≥20 项→V1b 全谱分阶段；V1 守 40 T0 + 26 生境、batch2 维持冻结；I-05 B-lite 提前通道、I-06/07/08 留 V1 后 + R0 v0.4 + 原型门控；zh-CN/en 双语；音频取 V1-P10 口径 ≥4 曲 + ≥40 SFX；Windows 离线单包）；§6 建议 S-01…S-04 延后 V1（V0/M9 关闭后第一波），S-05 质量红线延续即刻生效。只冻结 V1 口径，不改变 D43 的 V0 优先与 V0 期间不新派 V1 任务。
- **D49（bevy 默认关，2026-12-21）**：`wb_app` 改回 `default=[]`（`bevy_view` 须显式 `--features bevy_view`）；`check_layering` LAY-DEP-03 保持「bevy 必须默认关闭」口径，不改门禁去追认默认开；补 `arch.gate_config` 默认 feature 断言并同步文档/CI；D44 依赖白名单不变（`wb_app` 可依赖下层 L0–L3）。——**取代 A7 盘点中「追认 `default=["bevy_view"]`」的推荐 A，以主进程 D49 为准**。
- **D50（并发 40，2026-12-21；更新取代初记 32）**：本轮恢复会话主进程自设并发上限 **40 子进程、在飞 30+**（取代 D41 的 34；项目 `.claude/settings.local.json` 并发 env 已由 37→40，全局 `settings.json` 不改；可继续提高并发）；在飞低于 30 立即补位，优先保留集成链合并/审校、旁路修复、门禁与巡检任务。
- **D51（子进程授权最大化，2026-12-21，用户 U43）**：主进程只给目标、边界与验收标准，不微观限制手段；子进程在任务范围内有完整自主权（方案/架构细节、联网学习、E 盘装依赖、用全部 skills、自有 worktree/分支提交并推送分支备份、清理自有临时物、追加 INBOX、回执直给结论与风险）；质量红线由主进程与独立审校把关。**子进程开工前必读 `synthesis/ops/SUBAGENT_CHARTER.md`**（权利/义务/任务书模板/回执 ≤350 字/接口）。注：`push_github.sh`/`push_game_github.sh` 推 HEAD→main，仅主进程用；子进程推自有分支用 `git push <remote> HEAD:refs/heads/<branch>`（token 仅经进程环境变量，不打印/不落盘）。
- **INBOX 裁决（2026-12-21）**：A7 盘点（`tmp/recovery/A7-rulings.md`）列出的 23 条待裁请求（R-01…R-23，`INBOX.md` 末尾 23 条）已逐条追加「**主进程裁决（2026-12-21）**」行：21 条主项属 V0 内可做（R-07/R-08/R-09 为收尾分支合入；多项含延后 V1 子项），R-21 主项延后 V1，R-13 即 D48 签字；R-14/R-17/R-18/R-20 的 bevy 项按 D49 裁 B。早期 Q-01…Q-12 已闭合留档。
- **V0 现状（实测口径，2026-12-21）**：**V0 尚不可玩**——V0-P01…P18 实测 **已满足 0 / 部分 14 / 未满足 3（P05/P08/P15）/ 未运行 1（P14）**；U40 八步闭环端到端 **0/8**（实现级 3 通、4 半通、1 未通）；`verify_v0 --skip-cargo` @`9933317` overall=FAIL（E/F 两阶段 FAIL）；game main 由 `f67303a` 前进到 **`9dc0e00`**（2026-12-21 01:44 合入 `feat/i6-evo-observatory-p0`：`536bb49`→`bb11de8`→`44bfee2`→`9dc0e00`；`f67303a..9dc0e00` 仅此 4 提交）。根因：`wb_app` 仍用自造 `wb_app::session::GameSession` 栈（不消费 `SimSession`/ContentBundle/FaunaSystem/PowerRuntime/SimChronicle/WbsvCodec）；T2–T7 集成接线未合；规范截图基线 0 张、`--soak` 缺、longrun p99 尖峰未复测。
- **本轮在飞分支（据 game `git worktree list` / 分支 tip 2026-12-21 01:41–01:49 快照，非完整清单）**：集成 `feat/v0-integ-t2`（`f1f54fa`，T2 真段存读+WBH2）、`feat/v0-integ-t34`、`feat/v0-integ-t56`、`feat/v0-T8d-app-bridge`（=`feat/v0-app-three` `738d719`）、`feat/v0-T7-real-scenario`（WIP 工作树，基于 `4f5525d`）；修复 `fix/bevy-default-gate`、`fix/hardening-r3`、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/verify-v0-calibration`、`feat/cjk-font-render`、`feat/app-soak`；审校/基线 `review-t2`（`202fa68` detached）、`review-t6a`（`d6e7bc6` detached）、`verify-baseline`（`9dc0e00` detached）；另有 20+ 条未合分支（A1 盘点 @`f67303a` 记 24 条，含 `feat/v0-T3/T4/T5/T6a`、`feat/v0-08-slice-run`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/i6-perf-regress`、`feat/i6-headless-validate-content`、`feat/i6-audio-kira`、`feat/content-registry-addendum`、`feat/i3-m5-custody-jobs-build`、`chore/hardening-s-batch-2/3` 等）。
- **子进程宪章指针**：`synthesis/ops/SUBAGENT_CHARTER.md`（D51 配套；权利 8 项 / 义务与质量红线 / 任务书模板 / 回执 ≤350 字与 INBOX 接口）。全部任务书按宪章 §3 模板写「目标/背景/参考文档指针/边界/验收/回执格式」。
- **docs 仓状态**：写前 docs main `c443b4f`（A6 推送，远端一致）；本轮文档改动（U43、D51、宪章、INBOX 23 条裁决、本 §17、`iteration-log.md`、`V1_SCOPE_PLAN.md` 裁决注）由 docs-charter 落盘，**待 state steward 统一提交推送**（子进程未 commit/push）。`directives.csv` 现含 D48–D51（D48 V1_SCOPE_PLAN、D49 bevy 默认关、D50 并发 40、D51 子进程授权），编号无冲突。

## 18. 2026-12-21 IDEAS LAB 裁决（D52 / D53：I-10 Art Pack、I-12 Logic Swap）

> 本节为 2026-12-21 主进程两项 IDEAS LAB 裁决的同步条（写前 docs main `cb93664` 之后工作树；§1–§17 保持原快照口径，冲突时以本节与 `directives.csv` D52/D53 为准）。依据：`synthesis/ideas/I-10-art-pack-swap/verdict.md`（D52）、`synthesis/ideas/I-12-logic-swap/verdict.md`（D53）；落盘：`workspace/state/directives.csv` D52/D53、`V1_SCOPE_PLAN.md` §8「D52/D53 IDEAS LAB 裁决注」、`ART_CONTENT_PIPELINE_PLAN.md` §12「Art Pack 接口预留（D52）」、`GAME_DEV_REQUIREMENTS.md` §3 末尾「ART 注记（D52/D53）」+ §8.5 v2.4。

- **D52（I-10 Art Pack / Theme Swap，`adopted_partial`）**：**V0** 仅做在飞 `feat/art-pack-swap` 的最小替换（`--art-pack <dir>` / `WB_ART_PACK` overlay 目录 + 可选 `pack.json`：`name`/`version`/`license`/`credits`/`art_version`/`overrides`）+ 只读校验脚本（`tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`，输出 `artpack_report.json`）+ 1 个 palette-swap 夹具包（`tests/fixtures/artpacks/`）+「同存档同 tick 序列 core 与夹具包下 `world_hash` 逐字节一致」单测；挂 V0 既有资产/字体/CI 任务，**不新派 V0 页面/新 crate（D43）**，未设包时与现状逐字节一致。**V1** 只做 Theme Overlay + `wb_headless artpack validate`：`wb_render::atlas::pack`（std-only：清单最小 schema、V-01…V-16 的 V1 子集校验、回退表、`artpack_hash` 输入拼接，不读文件、不依赖 Bevy）+ `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、`ArtPackSet`、加载期 64 项索引→索引 remap 查表、`artpack_report.json`、警告/错误分级、CLI/环境变量切换、进程重启生效）+ 演练子集（core + palette-swap + slate-theme，4–8 张基准截图 + diff 报告，**不进 V1-P09 72 截图矩阵**）；作为 **V1b Iter-10 美术全量顺带项**（约 2.5–4 人日 `[估算]`），**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**；V1-P09 只认 core 包渲染结果。**V2 门控**：社区包本地导入/禁用、运行时原子切换 + 设置页「美术包/主题」下拉、逐帧/文件监听热重载、局部覆盖（`EditImage` 类）、AI 包审查流、`wb_mod` 加载序集成（六条门控全过才启动，V2a/V2b 各自独立 go/no-go）。**驳回**：在线包市场/自动下载/账号评分、包内脚本/代码、美术包改内容定义（物种/规则/物品/群系）、包签名/PKI、AI Live-Generated。**硬边界**：① `artpack_hash = blake3("wb_artpack.v1" ‖ pack_id ‖ pack_version ‖ sorted(path ‖ sha256))`（复用 `wb_core::blake3`）**只属表现层，永不进入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`，不进存档段/回放校验/联机匹配**；`wb_sim`/`wb_world`/`wb_save` 不知道包存在（D44 方向不变）；remap 后单列 `remap_hash`/`effective_palette_hash`，不得用原 `palette_hash` 冒充包声明色板；② **D46 零迁移 + 一种清单格式**：核心包 = 现有 `assets/art` + `assets/ui` + `assets/fonts`（`id: "core"` 固定；路径、`ui_icon_*`/`art_icon_*` 命名空间、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 不变）；替代包沿用同一语义 ID；`manifest.json` 仍是生成器产物（校验器只读）；**V0 只认在飞 `pack.json`，V1 一次迁并为 `artpack.ron` 唯一权威**（`pack.json` 兼容读入带 deprecation 警告或直接废弃）；③ **V1 不碰 `V1_SCOPE_PLAN.md` §4.2 CUT 面**：F-129/F-130 热重载三档、F-180 Mod/内容分发、UI-SCR-13 Mod 管理、PLY-20 Mod 玩法维持 CUT，V1 不接 `wb_mod`；数据/校验/加载在默认 features（无 bevy，D49）可工作。**许可/AI/回退分级**：许可白名单（CC0 / OGA-BY 3.0、4.0 / CC-BY 4.0 / OFL 1.1；禁 CC-BY-SA / GPL / NC）按分发链分级——官方/随游戏发行包 Error 拒载，玩家本地自用独立 mod 包 Warn + UI 红标；AI 字段必填（`ai_assisted`/`ai_tools`/`direct_pixel_ratio ≤ 30`/`t0_human_redrawn`/`prompt_digests` 仅摘要/`human_edit_note`），自报 + 抽检，仅离线制作期使用；Error（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活，Warn（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中 >20%、缺可选字段）= 可激活 + 诊断 + 报告，L4 占位只在 L0–L3 全失败时发生且禁止静默回退帧 0，core 与官方发行包禁止 L4；包内路径必须为包根内相对路径（禁 `..`/绝对路径/盘符/符号链接逃逸）；纹理预算以 VRAM 字节预算 low 16 / medium 64 / high 128 MiB 为准（取代 `max_pages: 8` 硬计数）。**重访信号**：任何把 `artpack_hash` 写入模拟/存档/回放哈希的提案、第二套 `ui_icon_*` 权威或第二套包清单长期并存、L2 命中 >20% 的包流入发布、替代/AI 包替代 V1-P09 验收、low 档纹理 >16 MiB 或切换丢帧超 1 帧、社区包导入前未完成路径穿越/zip 炸弹测试。
- **D53（I-12 Logic Swap，`adopted_partial`）**：替换对象 = 槽位（slot，复用 `SimSystem::name()` 或 `PowerId`）+ 对象安全端口 trait + 默认实现（builtin）+ 替代实现 + `ModuleManifest` 指纹 + A/B 三档验收（T0 逐字节等价 / T1 不变量 + 行为指标 / T2 预算）；只认 LS-L1 源码级 / LS-L2 装配期端口（`Box<dyn Port>`，V1 主推）/ LS-L3 编译期 feature（仅实验/对照构建，**默认 feature 永远只含 builtin**）。**V0**：V0 关闭前、时间盒 1–2 个子进程，只做最薄「可替换演练」——`PowerRegistry::replace_handler`（或等价 handler 注册替换）+ 一个 `wb_sim` 测试证明替换 handler **不改内核**即可生效 + A/B 对照（同一 seed/同一命令序列 → `state_hash` 或行为指标一致）+ `SimSystem::impl_id`/`SimSession::module_manifest` 最小接口（若成本低）；零 R0 改动、不改存档、不改 `wb_api` 公开类型语义；替代实现仅测试专用（`cfg(test)`），探索 V0 的 `wb_headless scenario --module` 与报告字段不在 V0（并入 V1 `wb_headless ab`）。**V1**（V0/M9 关闭后，归 V1-P14 / HB-025 门控内，不新增 V1-P 编号、不占 V1a 关键路径）：① 首批 4 端口 `DecisionPolicy`（AI，`wb_sim::ai`）/ `PathPlanner`（寻路，`wb_api::path` + `wb_path` 实现）/ `WeatherModel`（天气灾害，`wb_sim::wx`，复用 `WeatherSink`/`HazardSink`）/ `FaunaModel`（动物生态，`wb_sim::fauna`，复用 `FaunaHabitat`），默认实现即现有内置、T0 逐字节零变化；② `wb_headless ab`（A/B 差分命令，T0/T1/T2 判定 + `FirstDivergence` 首处分歧定位，3 个 golden 场景 `v0_slice` 1000 tick / `year10` 4000 tick / `path_stress`）；③ `ModuleManifest` 读档校验（不符即拒 `ModuleMismatch`，不静默回退 builtin）；④ R0 v0.4 候选 **`V04-LS-01`**（存档 meta/检查点记录 `module_hash`，不参与 `world_hash`；现行权威仍 v0.3.2）；`StorySelector`/`EcologyModel` 为 V1b 低成本追加；每端口十条合同（`exploration.md` §5.9）+ ≥3 Mutant（确定性/语义/预算分配）。**V2 门控**：运行期同档热切换、动态库（`abi_stable`/`hot-lib-reloader`）、WASM（Extism/wasmi）、经济/政治/生命周期/生成管线/调度端口、跨构建模块等价（DetL2）（六条门控全过才启动，V2a/V2b 各自独立 go/no-go）。**驳回**：运行期同存档热切换（LS-L4，破坏 `world_hash` 连续性与重放等式；需求由 I-06 检查点分叉承担）、`wb_mod` 加载代码模块（违背 NFR-40）、复活 `wb_script`/公开 ABI（**I-01 裁决 B 保持**）、`ModuleManifest` 指纹进入 `world_hash`。**硬边界**：`ModuleManifest`/`module_fingerprint`/`module_hash`/`impl_id` **永不进入** `world_hash`/`state_hash`/`PartsHash`/`content_hash`/`data_hash`/`rule_hash`；替换实现必须复用槽位名、阶段、排序键；`state_hash()` 纯函数、规范字段序，随机只经既有 `stream(seed, sys, entity, tick, salt)`，禁墙钟/环境随机/`HashMap` 迭代序/浮点入裁决；端口每 tick/每批一次批量调用，热路径零堆分配（`alloc_per_step.p95 == 0`，GATE-07）；跨 crate 端口 trait 只放 `wb_api`（纯类型、对象安全、无泛型方法，改动走 `[CONTRACT-CHANGE]`），`wb_sim` 不得依赖 `wb_mod`/`wb_net`/`wb_narrative`/`bevy_*`（D44 方向不变）；不建新 crate、不新增 `SystemId`/阶段、不改存档格式、不改 `SimConfig` 字段；端口合同携带 `BudgetGuard`/固定工作量配额（超额记 `deferred`），`PathQueue` 1.0 ms 硬守卫与 `PATH-01` 配额、`STG-4U ≤0.30 ms`、`STG-4P ≤0.50 ms`、天气子帽 ≤0.13 ms 属端口合同；T2 判据 1024² `step_ms.p95 ≤ 4.00`/`p99 ≤ 8.00`、相对 A 的 P95 退化 ≤10%；被采纳的替代实现替换内置实现而非长期并存。**重访信号**：`ModuleManifest`/`impl_id` 写入 `world_hash` 等哈希、批量 `dyn` 使 `STG-4U`/`STG-4P` 退化 >10%、V1 前读档切到分段型编码需重审 `encode_state/decode_state`、出现闭源/独立分发第三方逻辑需求、某端口出现第二个长期并存实现、经济/政治/生命出现具体重写需求、以「替换实现」为名绕过审校或触碰 `wb_mod`、`debate.md` 落盘提出相反新证据。
- **对 V1 清单/编号的影响**：I-10、I-12 均**不新增 V1-P 编号、不占 V1a 关键路径、不进 V1 142 条计数**；D52 的 V1 工作 = V1b Iter-10 美术全量顺带项；D53 的 V1 工作 = V1-P14（可扩展性演练）/ HB-025 替换演练门控内的逻辑侧延伸；V0 内唯一可做项 = D53 最薄可替换演练（时间盒 1–2 子进程）+ D52 在飞 `feat/art-pack-swap` 收敛合入（挂 V0 既有资产/字体/CI 任务，不新派 V0 页面/新 crate）。`GAME_DEV_REQUIREMENTS.md` 既有编号与状态计数不变（ART 40 / F 196 / UI 31 / AUD 28 / PLY 30 / NFR 47）。
- **遗留/待办（交主进程/state steward）**：`ARCHITECTURE_LAYERING_GUIDELINES.md` 增补「Logic Swap 约定」与 §9 第 6 条逻辑模块替换演练（D53）；`CONTRACTS-R0.md` §8 候选节登记 `V04-LS-01`（不改版本号）；`workspace/state/ideas.json` 记 I-10 / I-12 verdict（当前该文件尚无 I-10/I-12 条目；`IDEAS_REGISTRY.md` 已记 I-10、I-12 均为 `adopted_partial`）；`queue.md` / `impl_tasks.csv` 登记 D53 V0 时间盒任务（LS-T01 + 演练测试 + 可选 LS-T02 的 `impl_id`/`module_manifest` 部分）与 V1 待派（LS-T05…LS-T08）；I-12 `debate.md` 待辩论子进程落盘后原位归档（不改 D53 结论）；docs 改动由 docs-backfill-d52-d53 子进程落盘，**未 commit/push**（待 state steward 统一提交推送）。
