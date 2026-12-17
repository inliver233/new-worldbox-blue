# 主进程冲突裁决记录（CONFLICT_ADJUDICATION）

> 记录跨专题/跨文档冲突的裁决：议题、各方最强论据、裁决、适用边界、重访触发条件。来源：`synthesis/CONFLICT_PRESCAN.md`（G01–G22）、`synthesis/blueprint/00-baseline-review.md`（C-01…C-27）、`synthesis/blueprint/INBOX.md`（子进程上报）。最后更新：2026-12-17。

## A-01 每格字节预算与 `state`/`flags` 权威（来源：INBOX theme-03 correction；基线 C-01；blueprint research-worldgen）

> **【D-01r/A-01r 修订（v0.3，见 §F-13）】**：字段清单以 CONTRACTS-R0 v0.3 §1（`C-01/H-01..H-12`）为准——12 字段含 `resource`、`state[7:4]=stage`、`flags.SNOW`、零填充 16 B、`TerritoryChunk`；本条 10 字段清单作废。

- **冲突**：02 章 9 个数组实为 13 B/格；04 章按 12 B 计再加 `state` 得“16 B”，实际 17 B/格，且 02 `flags` 与 04 `state` 重复编码火/冰位；13 章按 16 B/格算内存。
- **裁决**：采用 16 B/格热层权威注册表（与 `research-worldgen-climate-gridphysics.md` 结论一致）：`biome u8 + elev i16 + water u8 + moist u8 + temp i8 + veg u8 + tree u8 + owner u32 + state u8 + flags u8` 中，以 `state`（位 0–1 火、位 2–3 冰）为火/冰唯一权威，`flags` 移除火/冰位（留给其他派生/临时标志）；`grazed/recover` 移入暖层（按需稀疏/每块侧表）；`shadow` 派生不入热层；删除独立 `river_flow`（由 `flow_dir`+`RiverClass` 表达）；`rsv → state`。总计 16 B/格（1024² = 16 MiB、2048² = 64 MiB）。若后续融合发现 16 B 不含 `grazed/recover` 不够用，则把暖层字段计入暖层预算，不扩热层。
- **适用边界**：蓝图 02/04/13/12/19 章与专题 03/05/12/19；任何新增每格字段必须先改注册表与 `size_of::<CellFields>()` 断言。
- **重访信号**：实测 2048² 下内存/带宽成为瓶颈，或 `state+flags` 位耗尽。

## A-02 元素网格物理的定位：稀疏覆盖层，不做全图落沙（来源：INBOX theme-03 finding）

> **【v0.3 措辞同步（§F-13）】**：`wb_world::elem` 是 `wb_world` 的**模块**（非独立 crate，`C-03/CRATE-05`）；交互为 `HeatSources`/`water`/`Burns` 三接口＋`WorldMap::edit` 桥接（`state.ice`/`flags.SNOW`/`state.fire` 等受控字段）；`ElemChunk` 冻结为 `C-01/W-02`（4 B/格＋瞬态 `moved`，v1 24 种）。

- **冲突**：是否把 Powder Toy/Sandspiel 式落沙 CA（元素/气压/热/化学）做成主世界每格物理？全图 PA 成本高且与 16 B/格热层冲突。
- **裁决**：主世界不做像素落沙与瓦片级气压。新增第 19 章《元素网格物理》采用**稀疏元素覆盖层**（熔岩/油/酸/毒气/烟/蒸汽/沙泥/灰/冰/魔力腐化等），按区块稀疏分配（4 B/格、仅活跃 32×32 块 = 4 KiB/块；1024² 全活跃最坏 4 MiB，典型 < 0.2 MiB），不占热层预算；火/水仍以 04 章 `Burns`/`water` 为权威；元素层只经 `HeatSources`/`water`/`Burns` 三个受控接口与主世界交互；元素层独立 crate `wb_world::elem` 归属与独立存档分区。GPU 仅做视觉层（水波/粒子/光照），不做权威 CA。
- **适用边界**：02 技术栈 crate 结构、04 章接口小节、19 章、12 章存档分区、13 章性能预算、专题 11。
- **重访信号**：若游戏玩法需要“真正的沙盒物理玩具”模式，可作为独立子模式切换而非污染主世界。

## A-03 尺度换算：速度 → 每 tick 概率（来源：INBOX theme-03 finding）

- **冲突**：1 格 = 4 m、10 tick/s 下“每 tick 移动 1 格”等于 40 m/s；瓦片级 CA 直接每 tick 扩散一格会出现 40 m/s 洪水/火线。
- **裁决**：所有瓦片级 CA/流体/火/植被扩散规则必须用概率门或冷却把速度换算为 `p = v(m/s) / 40`（例：水 2 m/s → 1/20、熔岩 0.5 m/s → 1/80、烟 3 m/s → 1/13）；在 19 章参数表与 04 章规则注释中统一写换算公式；任何“每 tick 扩散一格”写法必须附换算依据。04 章火蔓延概率公式（`p = 0.08·fuel^1.5·wind_f·…`，顺风上限约 0.24/tick ≈ 9.6 m/s）作为范本。
- **适用边界**：04/19 章、05 调度倍速、11 性能、所有新增扩散规则。
- **重访信号**：若 tick 频率或格子物理尺寸变更，重算换算常数。

## 待裁决队列（等待专题完成）

- 架构范式：ECS vs Actor vs 数据驱动 vs OOP（专题 04 / 预扫描 G 组）
- 模拟循环：全量 tick vs 分频/事件驱动 vs 回合/跳跃（专题 05）
- AI 架构：行为树/效用/GOAP/HTN/ThinkTree/LifeEvent（专题 06）
- 确定性：同构建同平台逐字节一致 vs 全定点（专题 12；A-01 已倾向“整数裁决白名单 + 浮点替换表”来自 research-worldgen CONFLICT-02 案 A）
- 联机：锁步确定性 vs 服务端权威状态同步（专题 14 / research-multiplayer-mod-llm 已建议 P0–P1 单机、P2 主机锁步+快照重连）
- LLM 定位：仅叙述层（专题 17 / research-multiplayer-mod-llm 与 DEEP_DIVE_llm_worldsim_patterns）
- Mod/脚本：数据 DSL → 可选 WASM（专题 13 / I-01）
- 寻路：A*/JPS/HPA*/流场/区域图选型（专题 07）
- 世界生成：板块+物理气候 vs 噪声+Voronoi 管线（专题 01/18）
- 性能预算：512²/1024²/2048² tick 预算（专题 11 + prototype-results）

## B. 基线/前作相关裁决（DR-01 … DR-08，来源：research-prior-lessons.md §7.1）

- **DR-01 双层编号**：同意。`L-xx`（根因层，写入 15 号新增 §1.5）与 `L01–L36`（规则层）互链共存；其它章引用规则用 L03、引用根因用 L-xx。
- **DR-02 前作数字处置**：批准建立 `synthesis/blueprint/evidence-ledger.md` 为唯一数字来源（EV-01…，骨架见 research-prior-lessons §4.2）。旧 V1 数字保留在台账但标 `【旧构建】/【旧规则】`；蓝图 13/14 的“前作基线”只引 V2 20,000 步（EV-05）；两套 bench 表以 `E:/worldbox/docs/bench.md` 那套（#1，带构建哈希与脚本说明）为唯一历史参照，另一套（#2）仅台账注明差异。未找到依据的“9600 万”“SwiftShader 掉帧”标 `[待验证]` 或删除。
- **DR-03 15 号修订**：同意新增 L37–L40 并重写“复盘记录”状态；由蓝图 R1 的 15 号章节子进程执行（R1 任务书授权其改写 L01–L36，但须保留原编号与证据戳）。
- **DR-04 数字状态戳**：六档强制戳 `【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】` + `[依据: …]` 行内锚点，写入 00 铁律/证据等级；R2/R3 审校做脚本化检查（无戳数字视为未验证）。
- **DR-05 常量沿用**：沿用 `1 格=4 米`、`10 tick/s=1×`、`400 tick=1 年`、`DAY_TICKS=240`、对照种子 135/136/3271/1024²（仅复现命名，不作验收阈值）；不沿用 50,000–200,000 抽象乡民、`MAX_TOWNS=48` 等上限、6 texel/格纹理、16×16 营地锁区。
- **DR-06 研究/原型迁移门**：同意。蓝图正文引用原型结论须附 fixture+test+差异说明，或标 `[原型未迁移]`；写入 R1 任务书与 R3 门禁。
- **DR-07 证据等级**：同意：公开源码 > 官方文档/开发者日志 > 第三方模组/工具 > 传闻/推断；闭源游戏机制只能写“公开声称/第三方观察”，不得写“内部实现是……”；与 00-baseline-review §6.2 合并表述。
- **DR-08 旧脚本迁移**：同意。前作长跑/基准命令与种子仅放 `tools/legacy/` 或 `docs/evidence/legacy/` 作历史对照（不进验收阈值、不进构建链）；新项目 `wb_headless` 用 Rust 重写同口径脚本。

## C. 专题 06（AI/任务调度）上报裁决（C-01…C-04，来源：INBOX theme-06）

- **C-01 个体 AI 分层裁决**：按“可见性 × 数量 × 任务跨度”分层：① 可见个体（≤约 2,000）用“效用/权重选择 + 纯数据 Job（阶段枚举）+ 按 JobKind 分桶 driver + 声明式预留三件套”；② 宏观/离屏角色用“注册式人生事件（带否决算术平均 + ≥0.5 阈值 + 加权抽 1，须补冷却/互斥/候选索引/parent_event_id）”或 JSON 事件驱动加权决策；③ 仅英雄/将领等少量关键个体可选 HTN（后台 4ms 队列 + 每 tick ≤128 配额）；④ 行为树只作局部动作序列壳；⑤ GOAP 零实现、JPS 仅一句建议——蓝图中不得写成“某项目已有实现”。工作供给与领取解耦、有界匹配（≤20 匈牙利/代价堆）、先匹配后移除、预留按 (owner, job_id) 释放。
- **C-02 术语纠偏**（写入总纲/术语表）：`07-keeperrl` 的 ByCollective 是固定优先级瀑布（9 步先命中先返回），不是行为树；其 MonsterAI“效用”是 3–6 个行为打分×权重 + 单调不增支配剪枝 + 正分兜底，不是 GOAP；SS14 Context Steering 是局部避障，不是 InfluenceMap（影响图保持“设计建议、低置信”）；`06-rim-rs` ThinkTree 是只读选择树（无 running/success 状态、无跨 tick 节点记忆，仅 think_data 冷却与 next_idle_is_wait），与行为树不同物。统一写法：“思考树（只读选择器）/行为树（局部动作序列）/效用栈/HTN”。
- **C-03 LOD 与确定性**：每实体 update_rate 与离屏 LOD 档位必须由逻辑规则固定或随存档保存（可从逻辑刻与实体位置推导），**不得由渲染相机临时决定**；回放/联机锁定同一档位；错峰使用派生种子，概率门须配累计 dt/discrete_chance 以免改变每秒事件率。
- **C-04 I-01 脚本 API 五条硬约束（冻结，纳入 13 章与 I-01 辩论）**：① 脚本只扩展四类——考虑项/条件纯函数（只读 AgentFacts/事件）、权重/效用曲线（数据）、Effect/任务完成回调（宿主事务内、可按 source 回滚）、自定义工作/事件/节点元数据（注册到宿主类型表+schema 校验）；② 每 tick 核心循环不调脚本，脚本只在决策边界/事件/任务完成被调用；③ 不得直接改世界或持有实体引用；④ 宿主提供只读快照、派生 RNG `derive_seed(entity, feature, time_bucket)`、限时/限调用沙箱、错误告警与降级；⑤ 脚本 VM（Rhai/Lua/WASM）蓝图阶段只做离线评估不承诺。LLM 同理：仅宏观领袖/外交/编年史提案 + 候选集约束 + 规则裁决 + 模板 fallback + 落档。

## D. 专题阶段（01–19…）上报裁决汇总（D-01…D-10，来源：INBOX theme-01/02/04/05/07/09/10/12/14/19 + proto-sim-core）

- **D-01 分层字段注册表（细化 A-01）**：**〔D-01r，v0.3 §F-13 修订〕** 字段/位域/偏移以 CONTRACTS-R0 v0.3 §1 为唯一权威：12 字段含 `resource`、`state[7:4]=stage`、`flags.SNOW`、零填充 16 B、`TerritoryChunk`；本条 11 字段清单作废。原文保留如下：热层 `TerrainBase` 固定 16 B/格：`biome u8, elev i16, water u8, moist u8, temp i8, veg u8, tree u8, owner u32, state u8, flags u8, flow_dir u8`（按 R1 重排后凑 16 B，`rsv` 删除/并入）；`state` 为火/冰唯一权威（位 0–1 火、位 2–3 冰），`flags` 移除火/冰位；`flow_dir` 低 5 位为河流等级（level=0 表示无下游，方向位清零；禁止 `8<<5` 溢出写法）。`recover/grazed`（及可选扩展）放入按 64×64 块懒分配的 `EcoDynamic`（2–3 B/格，仅发生块）；`shadow`、`river_flow` 为派生不入热层。所有新增每格字段须改注册表与 `size_of::<CellFields>()` 断言。
- **D-02 确定性分级（采纳 theme-12）**：**〔D-02r，v0.3 §F-14 修订〕** 确定性等级统一写 `DetL1/DetL2/DetL3`；`INTEGRATE` 默认关闭，仅 DA-11 严格等价（同 tick `world_hash` 相等）通过后启用，fallback=`DeferredSettlement`，误差界只作观测、不得替代 D9 哈希相等。原文保留如下：`L1` 同构建×同平台×同种子×同命令 → 逐字节一致（首版硬门禁）；`L2` 跨平台/跨构建一致（自研 sqrt/acos/sin/cos 查表或 libm 与双实例夹具）；`L3` 全定点（仅联机锁步/哈希对比失败时对概率、坐标热点启用，不作默认）。**活跃块积分补结（Integrated）必须与逐步精算等价或通过独立等价测试**（D12-08），否则不得启用。LOD 档位由持久模拟状态分区（`Loaded/Settled/Periphery/Background`）决定，不由镜头决定（同 C-03）。
- **D-03 内核与 crate 结构（采纳 theme-04/19）**：内核**不用 ECS 当数据库**：显式 SoA 列 + 世代槽位 + 稳定 u64 ID + 固定阶段管线 + 定向事件/命令队列；ECS 仅存在于 `wb_app`（Bevy 视图层）；Actor 仅作未来联机/跨进程外围服务。依赖方向改为“分层表 + 纯类型契约 crate `wb_api`”（`wb_sim → wb_core/wb_world/wb_path…`；`wb_app → wb_render → wb_api`；`wb_save` 不依赖 `wb_sim` 实现；`wb_script` 只依赖 `wb_core + wb_api`）。表现层：Bevy 0.20.1（或锁 `=0.18.1`）+ 自研像素相机（~150 行）/分块瓦片/单 pass 光照/2D 光照（内置 Sprite 20k 阈值待原型实测）；玩家 UI 用 `bevy_ui`，调试用 `egui`；`wb_app` 只把当前档位可见实体映射为 Bevy 实体；工作线程只产 CPU 顶点数组、主线程创建/上传 GPU 资源；神力 `PowerOp` 命令化可预览回滚。
- **D-04 联机路线（采纳 theme-14）**：**〔D-04r，v0.3 §F-15 修订〕** P2 锁步增补准入门控（同 `build_hash`+同平台/架构或 `DetL2`；`data_hash`/`rule_hash` 一致；周期 `StateHash`；`.wbd` dump；Mod 不一致回退权威主机；`Authority` 可切换）；按档 `max_snapshot_bytes` 2/8/32/64 MiB、重连超时 30/30/90/180 s；`D` 可配 1–4 默认 2；`48KiB/50,000/120s/512MiB` 旧常数作废（50,000/120s 标 `[参考 34/待实测]`）。原文保留如下：P0–P1 单机确定性；**P2 默认“主机排序的确定性合作锁步”**（意图→排序者赋 `seq/commit_tick = host_tick + D (D=2)`→广播 `CommandBatch`→各端同 `step_world` 重算）；断线/中途加入用 `wb_save` 快照 + 切换标记 + 缓冲重放 + Epoch 门控（独立 lane、48KiB、50,000 缓冲、120s、总大小上限）；状态同步/权威主机镜像仅作备选与观战；不做 P2P 与预测回滚。修正：Mindustry 不是锁步（服务端权威快照+输入校验+插值+尽力种子同步）；Widelands `SyncEntry` 注释与实现以源码为准。
- **D-05 经济模型（采纳 theme-09）**：T0 库存池 + 数据配方 + 最低库存派单（40 tick 周期，`floor/target/ceiling/custody`）→ T1 每聚落 `Market`（16 商品定长 `GoodMap`）+ 供需反馈价格（Q12 定点；alice speed 0.02、smoothing 0.0075、置信度 +1/365、期望/实际双概率）→ T2 Coin 即普通商品 + 价差商队 → T3 税—国库—稳定度；不做一般均衡。价格是平滑反馈环；运行期经济必须 tick（Veloren 经济冻结仅作开局预热）；修正：Alice 预模拟 `NDEBUG` 实为 release 730 步 / debug 2 步。
- **D-06 寻路与空间索引（采纳 theme-07）**：主索引 8×8 空间桶 CSR + 位图 + 占用表；四叉树/BVH 仅物理宽相位；寻路默认“同模拟线程跨 tick 分帧 + 发布式只读”，`32×32` 分区连通 + Portal 粗图、A* poll（384/2048）、共享目标流场、`1ms/tick` PathQueue；流场只服务同目标群体；三类失效源分离；影响图只做打分与 12 向 steering、不进寻路代价；JPS/D* Lite 不采用。修正：Mindustry 流场预算 8ms/60Hz（非 12ms/30FPS）。
- **D-07 生态与演化（采纳 theme-10/02）**：**〔D-07r，v0.3 §F-16 修订〕** Auto-Evo 默认关；开启仅在 `Background/Periphery` 持久分区每 400 tick 固定工作量；随机含 generation/regionId/speciesId/step/salt＋按 `(speciesId,variantId)` 稳定排序归约＋区域独立子种子；有状态子流入档；`grazed` 统一 10 tick；群系语义按 M-02（后者覆盖、priority 升序）。原文保留如下：三层生态：① 预设物种目录（`SpeciesPrototype` + `evolve_from` 加权 DAG）承载数百种生物；② 植被功能型 + 顶极/月度弛豫/迟滞相变 + 区域 NPP/承载力慢层；③ 仅离屏生态区做年度/代际后台 Auto-Evo-lite（5–8 压力、生态位树硬约束剪枝 + 相对分、叶能量→人口）。默认不跑 Auto-Evo，代际演化仅作可选显式种子层。随机统一 `hash(worldSeed, 用途, 代, 区域, 物种)` 派生 + 入档 PRNG 子流。群系为“后者覆盖”（`songs-of-foss` 有序表最后匹配者生效；`rocky-wasteland` 必须首位；04 草案“第一匹配”写法须改）。
- **D-08 物理模型“科学宣称”核验（采纳 theme-01）**：**〔D-08r，v0.3 §F-19 补全〕** 24-alien 12 功能类型（枚举 14 含 Base/Void）；02-gaia-maker 无风带/洋流/季节；轻物理+数据表群系为我方设计模型、非物理复现（05 温室/热传导只作反例）；二阶段 EBM/碳氧仅独立模式且过 SI/守恒/量纲测试；`lapse=0.35` 单源写入 `worldgen.ron`。原文保留如下：26-worldengine 无雨影；05-stella-dei 温室量纲错/热传导不守恒；02-gaia-maker 无风带洋流；24-alien 细胞类型源码 14 项（README 15）；故蓝图采用**轻物理 + 数据表群系**为主，物理宣称须回码核验。`flow_dir` 编码与 04-songs-of-foss 群系语义按 D-01/D-07 修正。
- **D-09 脚本层边界（与 C-04 对齐，采纳 theme-04/06/19）**：**〔v0.3 §F-17 同步〕** `wb_script` 保留名、不创建（I-01 B adopted，C-lite/D deferred），仅 `wb_api` 端口预留；`OnThink/OnEvent/OnSpawn/OnDeath` 决策边界超出 C-04 四类扩展，重访需新裁决。原文保留如下：`wb_script` 只依赖 `wb_core + wb_api`；在决策点 `OnThink(interval)/OnEvent/OnSpawn/OnDeath` 接收只读 `Observation`（自身组件视图、半径内感知摘要、所属聚落聚合、订阅事件），只产出白名单 `Intent`（Move/Attack/Flee/…）；失败回退原生 AI；`wb_api` 定义 `FrameDelta/ViewSource/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel` 等纯类型。
- **D-10 性能预算（采纳 proto-sim-core 实测）**：以 `synthesis/blueprint/PERF_BUDGET.md`（由 prototype-results 派生，待产出）为唯一性能数字来源；实测：1024² 全图 CA 1.79ms、2048² 7.74ms（≈8ms 整步预算 96%，必须活跃块精算+远区积分）；脏块跳过 0.002–0.98ms；并行 4/8 线程 2.9×/5.0×；空间哈希查询 1.0µs；A* 短 8.6µs/长 381µs；流场建场 1.96ms；存档 100k 1.22/1.38ms；调度 1M 相位分组 0.103ms。所有蓝图性能数字须引 PERF_BUDGET/EV-P 条目并带状态戳。

## E. IDEAS LAB 裁决

- **I-01 生物行为脚本/可编程 API**：方案 B（数据 DSL + Mod 数据 overlay + 类型/文档级端口预留）**adopted**；C-lite（可选沙箱脚本 `wb_script`）**deferred**（不建 crate、不公开 ABI，列出重访触发条件）；D（编程竞技场）**deferred 后置**。详见 `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`。理由：C-04 约束下与数据 DSL 能力重叠、预算 0.4ms 上限紧张、C-lite 6–9 人周/D 8–16 人周成本、合理最优原则。
- **I-02 极小快速决策模型**：探索在飞，待辩论裁决。
- **I-03 完备内容 API 体系**：探索在飞，待辩论裁决（与 B 方案数据 DSL/overlay 直接衔接）。

## E. IDEAS LAB 裁决（更新）

- **I-02 极小快速决策模型**：B0 `adopted`（离线调参/训练 → 固化为可读参数/线性权重表，纯 Rust 确定性求值，可解释理由输出，无推理引擎依赖）；B1/C `deferred`（重访触发条件见 verdict）；D `rejected`。详见 `synthesis/ideas/I-02-tiny-decision-models/verdict.md`。回填：05/10/13/20 章。

- **I-03 完备内容 API 体系**：方案 B 分阶段 `adopted`（P0：Rust 类型 SSOT + RON + `ContentDiagnostic` + 未读字段审计 + 稳定 ID + schema_version + content_hash 分层 + 闭集 Patch + 阶段 0–5 加载；P1：生成派生物/JSON Schema/文档/Mod overlay 校验 + mod_data + H01–H19；P2：lint/单向 CSV/AST 迁移链/SafeFields 离线原型；P3：编辑器后置）；C `rejected`；D 仅吸收 LDtk/Tiled/Aseprite/JSON Schema 编辑体验，不用 bevy_asset 作内容主加载器；`wb_data` 不改名；不实现脚本层。详见 `synthesis/ideas/I-03-content-api-system/verdict.md`。回填：02/13/20/23/26/27 章。

- **I-04 多尺度世界 / 连续缩放 / 不可见点计算（M-11）**：路线 D′ 部分 `adopted`（P0/P1：连续缩放 + 全景概览；派生摘要金字塔（summary mip chain）派生、不入存档、不入 `world_hash`；观察一致性与宏观积分测试族（`StateHash`@50 / `world_hash`@400 不变）；不可见点计算沿用持久 LOD 分区 + 宏观积分（`INTEGRATE` 默认关）+ 事件预约 + 确定性记账）；4096² 可选大档 `deferred`（附内存/生成/CA/渲染实测门控，未过不承诺）；8192²+ 单体世界与「宇宙级可玩主线」`rejected`。详见 `synthesis/ideas/I-04-multiscale-world-zoom/verdict.md`。回填：10/11/13/14/25/26/27 章（26 `DA-21…DA-24`/`AR-21…AR-22` 扩展族）。

- **I-05 活世界导演 / 涌现叙事 / 神话与信仰自然生成**：部分 `adopted` = A(P0) + B-lite(P1) + D-lite(P1–P2) + C(P2 默认关)；B-full（Director 影响事件生成 / LLM 当导演 / Narrative 入 `world_hash`）`rejected`，D-deep 主线 `deferred`（先原型）。只读 Director 只消费 `HistoryEvent`/编年史/重要性分数，不改事件生成、不写世界状态、不进 `world_hash`；本轮无需 R0 v0.4（如需新 `SystemId` 走 `0x0095+` 变更流程）。详见 `synthesis/ideas/I-05-living-world-director/verdict.md`。回填：06/08/11/21/22/24/26/27 章。

- **I-06 世界时间机器（回放观看 / If-世界分支 / 编舞与 Remix）**：路线 B 分阶段 `adopted`（P0 只读回放观看 + 时间轴 UI，不修改原存档；P1 If-世界分支需 R0 v0.4 登记分支命名空间/增量快照并经 `prototype/time-machine-branch` 实测门控（单分支增量 ≥ 全量快照 50% 或恢复 > 200 ms 回退 P0）；P2 编年史影片/相册导出等 `deferred`）；实时倒带与内嵌编码器 `rejected`；TM-06/分享码/Remix 延后。详见 `synthesis/ideas/I-06-world-time-machine/verdict.md`。回填：11/12/22/23/24/26/27 章（26 `DA-25…DA-28`/`AR-23` 扩展族）。

## F. R0 契约 v0.2 裁决记录（主进程裁决；2026-12-17）

> 本节记录 `CONTRACTS-R0.md` v0.1 → v0.2 的主进程裁决，落实 R1 各章上报的 R0 与 `DECISIONS-BASELINE.md` 不一致及待裁项。生效后 `CONTRACTS-R0.md` v0.2 为字段 / `SystemId` / 阶段 / 分频 / crate / 存档段号 / 预算的唯一权威；`DECISIONS-BASELINE.md` §4 改为指向 R0 v0.2 的索引。修订清单见 `synthesis/blueprint/r0-v02-changes.md`。

- **F-01 权威优先级**：CONTRACTS-R0 为唯一权威；`DECISIONS-BASELINE.md` §4（与 R0 冲突的索引描述）改为“见 CONTRACTS-R0 v0.2 §C-0x”，不得再并列另一套编号/偏移；BL-C 语义裁决仍有效，编号/数值回引 R0。适用：全部 28 章与 R2 审校。
- **F-02 Bevy 版本**：确定 **Bevy 0.20.1**（精确 `=0.20.1`，提交 `Cargo.lock`）；新仓库尚未动工、视觉层 crate `wb_render`/`wb_app` 为占位；触发条件：仅当已有按 0.18 动工的代码或 0.20.1 API/生态阻塞时，精确锁 `=0.18.1` 并在 02/10/11/17/25 标注（`C-03/BEVY-01`；工具链见 `C-03/ENV-01`）。依据：主进程裁决 #2；D-03/BL-C-24。
- **F-03 `wb_script`**：移出 active crate 列表，标注“**保留名，不创建**；仅 `wb_api` 端口预留（I-01 裁决 B adopted，C-lite/D deferred）”；crate 口径统一为 **13 active + 1 reserved**（CRATE-01..05、07..14 active；CRATE-06 reserved）；`wb_app`/`wb_headless` 依赖不含 `wb_script`；`SYS-0004 SCRIPT`、`BUD-SCRIPT`、`GATE-13` 标保留。依据：主进程裁决 #3；I-01 verdict。
- **F-04 内容 crate 名称**：保持 **`wb_data`**（不采用 `wb_content`）；I-03 B 分阶段（P0/P1/P2，P3 后置；不用 `bevy_asset` 主加载；不实现脚本层）。依据：主进程裁决 #4；I-03 verdict。
- **F-05 I-02**：B0 已采纳——作为**数据权重表机制**写入数据/调参约定（离线调参→可读 RON 权重/参数表→纯 Rust 确定性求值＋可解释理由），**无新 crate**；AI 主路径仍为规则/效用；B1/C deferred、D rejected（`C-03/CRATE-03`、§3.1.1）。依据：主进程裁决 #5；I-02 verdict。
- **F-06 `SystemId` 补登**：追加 `0x008B WIND`、`0x008C IGNITE`、`0x008D SPAWN`、`0x008E PATH_TIE`、`0x008F RUMOR`、`0x0090 CONTENT_GEN`、`0x0091 DOOM`、`0x0092 RELATION`、`0x0093 MOOD`、`0x0094 REPRO`（后三个来源 r1-ch06；已用编号不变，总表 74 行）；澄清 `BATTLE` → `COMBAT`（0x0052，阶段 6）+ `WAR`（0x006B，阶段 7）；加别名映射（§2.2.1）与 `freq.ron` 一致性检查（§2.2.2）；阶段统一为 **8 阶段＋`Publish` I/O 子步**（不写 9 阶段）。依据：主进程裁决 #6＋r1-ch06 补充；BL-C-08；CH-02/CH-12 上报。
- **F-07 存档段号**：统一按 CONTRACTS-R0 的 **0–22**；`jobs_ops` 归 **段 11**（含 `ops` 窗口 W=4096/硬顶 65536）；**BL-C-26 的 23–28 描述在 DECISIONS-BASELINE 注明“作废，按 R0 v0.2”**；BL-C-23 段 26 `ops_receipts` 作废；天气/灾害→16C、信仰→16D、元素→18C、`edit_history`→18D；R-MM §5.1.4 D9–D11 撞号统一为 12 章 D9（镜头/热块/积分）、D10（速度/暂停）、D11（外部输入回放，合并 R-MM D9），R-MM D10/D11 降为测试名 `content_mismatch_rejected`/`net_two_instance_equal`（映射见 `r0-v02-changes.md` §4）。依据：主进程裁决 #7。
- **F-08 预算 GAP-P17（PathQueue 1.0 ms vs planning 0.80 ms）**：按 PERF_BUDGET 数据给自洽口径——1024² 单步 4.00 ms 上限中，CA 全图 1.79 ms 为最坏值、禁常态，常规活跃块 ~0.3–0.6 ms（2a 常规 0.30/峰值 0.60）；PathQueue 1.0 ms 为**峰值上限/硬守卫**、典型按 0.20–0.40 ms 摊销（超出则节流/分帧）；AI/规则/规划共享预算（rules ≤0.30 ms 目标、规划峰值 0.80 ms＝0.30+0.50，含在 AI 阶段；同 tick 同时达峰须降级分帧）；C-04 给出“常规负载/峰值负载”两列（1024² 常规 2.32 ms/峰值 4.00 ms）与降级触发 `DEG-01..07`；墙钟仅验收/降级触发，逻辑调度用固定工作量。依据：主进程裁决 #8；PB §3.3/§3.4/§3.6；EV-P01/P03/P05。
- **F-09 置信度折算**：D-05 的“置信度 +1/365 每日”按经济周期折算为 **+410 Q12/经济周期**（40 tick/周期，10 周期/年回满 4096）；08 章 §2B owner，参数入 `wb_data` 并计入 `data_hash`（`R0-DEC-05`）。依据：主进程裁决 #9；CH-08 Q-08-01。
- **F-10 信仰结算 owner**：定为 **21 章 `FAITH` 系统**（`SYS-006E`，阶段 7，周期 40，IdMod(faith_id)，`BUD-CYC`）；08 章 §4 引用/读结算事实；`FaithState` 入段 16D（`R0-DEC-06`）。依据：主进程裁决 #9；CH-08 Q-08-02。
- **F-11 新类型登记**：`Location::Container(ItemId)`、`ItemTrack`、`ToolItem`（别名）、`EquipSlot`、`BlueprintDef`、`Stockpile/AcceptFilter`、`RecipeDef`、`WorkOrderDef`、`JobStep/Reservation`、`Change`、`ChunkDelta/EntityDelta`、`TerritoryField/ProminenceCell` 登记为 `C-03/TYPE-23..34`；`wb_ui` 非独立 crate；`Location::Consumed` 不变。依据：主进程裁决 #9；CH-02/07/08/12。
- **F-12 时间轮**：固定 **4096 桶**（1 桶=1 tick，覆盖 4096 tick=10.24 年）＋溢出表；到期在阶段 1 `Command` 的 `pop_due` 取出；`ScheduledOp` 随段 16C 入档/重建；13 章原 1024 桶口径作废（`C-02/WHEEL-01`，`R0-DEC-11`）。依据：主进程裁决 #9；vol-01/05；CH-02。
- **待裁决队列关闭说明**：v0.1 §待裁决队列所列“架构范式/模拟循环/AI 架构/确定性/联机/LLM/Mod 与脚本/寻路/世界生成/性能预算”已分别由 D-01…D-10、§E I-01…I-03、PB v1.0 与本 §F 实质裁决/关闭；其余 R1 open 项列入 `r0-v02-changes.md` §6“待 R2 裁决清单”，不阻塞 v0.2 生效。

### F（续）· R0 v0.3 裁决补充（2026-12-17；闭合 `r0-v02-verification` P0×4）

- **F-13 D-01r/A-01r 字段注册表修订（RT-02）**：以 CONTRACTS-R0 v0.3 §1（`C-01/H-01..H-12`）为唯一权威——热层 `TerrainBase` 12 字段含 `resource`、零填充 16 B（`size_of==16`、`align==4`）；`state` 位 1:0 火、3:2 冰、**7:4 `stage`**；`flags` 位 2 `SNOW`（雪盖非冰）、位 4 `SPARE4`、位 7 `SPARE7`；暖层含 `TerritoryChunk`（5 B/格，`C-01/W-03`）；`EcoDynamic` 64×64、`ElemChunk` 4 B/格（v1 24 种）。**WX-02 对 `state[7:4]` 与 `flags` bit7（`FLOOD`）的占用申请拒绝/延后**（保留位未分配前必须为 0）。A-01 10 字段清单与 D-01 11 字段清单作废；`wb_world::elem` 为 `wb_world` 模块（非独立 crate）。适用：02/03/04/08/12/13/19/20/21；重访：位耗尽/新增每格字段走 A-01 重访流程。
- **F-14 D-02r 积分默认关与回退（RT-04）**：`INTEGRATE`（`SYS-0018`）**默认关闭（`enabled=false`）**；仅当 DA-11 严格等价测试通过（补结与逐步精算同 tick `world_hash` 相等）才可启用；未通过/未实测时 fallback=`DeferredSettlement`（每 tick 同函数、固定工作量分帧，只推迟完成不改语义）；**误差界只可用于非哈希统计/观测，不得替代 D9 同 tick 哈希相等**；`GATE-04` 未通过则禁用积分。适用：04/12/13/26；重访：DA-11 等价实测通过或新增积分算法。
- **F-15 D-04r 锁步门控与快照/超时（RT-06）**：P2 锁步准入门控——① 同 `build_hash`+同平台/架构或确定性 `DetL2` 已通过（跨平台/跨构建须 DetL2/DetL3 夹具）；② `data_hash`/`rule_hash` 一致；③ 周期 `StateHash`（每 50 tick）一致；④ 失步输出 `.wbd` 取证包；⑤ Mod 不一致/非确定房间自动回退权威主机状态同步；`Authority` 可切换（Lockstep ↔ AuthoritativeHost/StateSync），状态同步/权威主机是跨平台/非确定/Mod 房/观战的合法回退路线。按档 `max_snapshot_bytes`：512² 2 MiB、1024² 8 MiB、2048² 32 MiB、压力 64 MiB；重连超时 30/30/90/180 s（48 KiB/块、≤2 块/tick＝960 KiB/s）；`total_bytes ≤ max_snapshot_bytes`（废弃 512 MiB 总上限）；`D`（`commit_tick=host_tick+D`）可配 1–4，默认 2；快照必含 RNG 根/子流、`chunks_state`、暖层/元素层稀疏位图、`ScheduledOp`、`mod_data`；原 50,000 缓冲/120 s 标 `[参考 34/待实测]`。落点 `C-03/NET-01`、`C-04/GATE-15`。适用：12/14/23；重访：跨平台锁步实测或联机协议变更。
- **F-16 D-07r Auto-Evo 改写（RT-07）**：Auto-Evo-lite 默认关；可选开启时仅在 `Background/Periphery` **持久分区**（非“离屏”相机语义）每 400 tick 固定工作量批处理（`SYS-0076`）；随机 `hash(worldSeed, Purpose::AutoEvo, generation, regionId, speciesId, step, salt)`＋按 `(speciesId, variantId)` 稳定排序归约＋每区域独立子种子；有状态子流仅用于顺序抽样且入档；开启须 `data_hash`/规则版本入档与固定种子 100 代金样；`grazed` 衰减统一 10 tick；群系语义按 M-02（后者覆盖、priority 升序、`meadow`/`rocky-wasteland` 置首 priority=0）。适用：04/10/12/13；重访：启用 Auto-Evo 实测或区域划分变更。
- **F-17 D-09/脚本预算对齐（RT-03/RT-19，M-05）**：`wb_script` 保留名、不创建（I-01 B adopted，C-lite/D deferred）；`OnThink/OnEvent/OnSpawn/OnDeath` 决策边界**超出 C-04 四类扩展，重访需新裁决**；若 P3 可选 WASM mod 运行时启用：wasmi 为确定性默认后端、wasmtime 仅离线/竞技场加速、Rhai 仅点缀（≤~20 次/tick）；脚本子预算 **0.4 ms** 仅作 P3 条件性预留、不进 13/23 主线预算；当前 `BUD-SCRIPT=0`；script-bench 已实测（EV-P25–P28）。适用：02/13/20/23。
- **F-18 路径固定工作量与墙钟语义（RT-05）**：逻辑调度用固定工作量配额——`PATH_REQUESTS_PER_TICK=256`、`SLICE_EXPANSIONS=64`、`ASTAR_EXPANSIONS=384（局部/短途）/512（一般）/硬上限 2048`、`MAX_PENDING_REQUESTS=4096`、`FLOW_NODES_PER_TICK=4096`、`FLOW_CACHE_MAX=8`、每实体在途 ≤1、退避 5/60 tick、黑名单 180 tick；长距走共享目标流场或 32×32 Portal 粗图，`Unknown≠No`；墙钟 `0.40/0.50/1.00/4.00 ms` 仅作验收目标、降级触发与遥测，不作逻辑完成/失败判据；超限只触发节流/分帧/欠账（`path_backlog`），不静默丢步。Move 峰值 0.40 ms 覆盖 ≤~8,500 具名移动/tick（10,000≈0.47 ms 仅压力档极限，按具名/可见上限与分帧处理；不上调 0.40）。落点 `C-04/PATH-01`、`GATE-08`、`DEG-03/04`。适用：09/13/14/26。
- **F-19 D-08r 物理宣称边界（RT-16）**：24-alien 为 12 功能类型（枚举 14 含 Base/Void）；02-gaia-maker 无风带/洋流/季节；蓝图采用“轻物理+数据表群系”，是我方设计模型而非物理复现（05-stella-dei 温室/热传导只作反例）；二阶段 EBM/碳氧仅在独立模式且通过 SI 单位/守恒/量纲测试后评估；`lapse=0.35`、`sweep_line` 雨影、`wind.dir` 单源写入 `worldgen.ron`/C-01/D-03。适用：02/04/21/03。

### F（续）· R0 v0.3.1 勘误注（2026-12-18；M-09 批量裁决与 M-08-2 索引）

- **F-20 M-09 落 R0 表项勘误（不改冻结数字/编号）**：T-02 `BlockPresence`＝768 B/chunk（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB；CSR 6 层 `starts` 384 KiB@1024²）；T-03 `Ledger`/`corpses`/`meals`/`detritus_pool` 入 16B 子区 `ecology_state`（稀疏、入 `world_hash`；`Burns` 按 C-01/W-04 稀疏；owner 12）；T-12 18D 增 `resources`（`OreVein`，入 `world_hash`）与 `gen_meta`（`WorldHeader`，入 `data_hash`），`pending_hydro` 不入档；T-04 过绘 low/medium ≤2.5×、high（仅桌面独显）≤10×，可见 ≤5,000 保留；T-10 `WIND` v1 单一 `wind.dir`（默认 West），3 风带 P1 重访；T-11 `lapse_c_per_m=0.35` 保持 `climate.ron` 可配（取代 F-19 中 `worldgen.ron` 写法）；T-14 水力侵蚀默认 `erosion=none`（开启升 `GEN_VERSION` 重录金值）；T-01 `INTEGRATE` 默认关、默认档 P1 仅脏块跳过+分频；**M-08-2**：`StateHash` 轻量每 50 tick ≠ 全图 `world_hash`（低频默认 400 tick/命令驱动 `HashCadence`，禁止每 50 tick 全图）。详见 CONTRACTS-R0 v0.3.1 §6、§6.2 与 `r0-v031-changes.md`。
