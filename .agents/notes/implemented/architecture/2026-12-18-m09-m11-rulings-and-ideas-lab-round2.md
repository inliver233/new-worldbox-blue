# Agent Note: M-09 R1 开放项批量裁决、M-10 观感与缩放、M-11 多尺度方向提案与 IDEAS LAB 第二轮（I-04–I-06 探索）及常设支线 D28

Status: implemented

## Problem

2026-12-18 前后，主进程在 R1 收口 → R2 审校与 I1–I6 实现并行的过渡期集中处理四类事项，若不落盘为决策笔记，后续章节 R2 修订、扩展调研和 Ideas Lab 会各自按不同口径推进：

- **R1 开放项积压（M-09）**：`synthesis/qa/r1-open-items-triage.md` 统计 16 章共 213 条 open 项，归并为 41 条 `NEEDS-MASTER-RULING`（台账合并为 `T-01…T-32`）与 8 簇重复（`T-33…T-40`）。这些条目横跨 R0 契约（内存/存档子区/过绘/哈希）、06/08/13/21/03 章 owner 与实现里程碑映射，不批量裁决则 R2 无法闭项、R0 v0.3 勘误没有依据。
- **观感与缩放口径（M-10，用户 U24）**：此前对“个体/建筑占屏面积过大”的默认处理可能是限制单体占屏比例，用户明确否定该思路——只要做好缩放、足够大的地图、丝滑缩放即可。需要给出地图档位、连续缩放规则、跨章落点与预算边界。
- **多尺度世界愿景及其定位（M-11，用户 U27 + 同日补充）**：用户提出“地图足够大、可以不断放大”——从像素动画/个体/地形微细节一路到小地图/大地图/区域/大陆/星球乃至宇宙尺度（类 No Man's Sky 尺度思维），任意一小块都包含大量内容，要求无损丝滑放大、计算看不见的点、平衡性能与表现。随后用户补充：这是“思想”而非硬性要求，可按流程评估、权衡、部分采纳、延后或驳回。需要明确它不推翻现行 R0 冻结档，以可被裁决的方向进入扩展调研与 Ideas Lab。
- **IDEAS LAB 第二轮与常设支线（D28，用户 U28）**：I-01/I-02/I-03 已在 2026-12-17 完成探索→辩论→裁决（B / B0 / B 分阶段 adopted），但第二轮的 I-04（多尺度世界与连续缩放）、I-05（活世界导演）、I-06（世界时间机器）在 2026-12-17 只产出 `exploration.md`，`debate.md`/`verdict.md` 尚未出现；`IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json` 仍只登记 I-01…I-03（且台账状态列仍写 `open`）。用户要求把 IDEAS LAB 作为常设支线：专用子进程做奇思妙想/复杂调查 → 合理流程评判（讨论/辩论/测试）→ 可被驳回，与主线并行且不让槽位空闲。

## Decision

主进程在 `synthesis/blueprint/SHARED_CONTEXT.md` §12（M-09）、§13（M-10）、§14（M-11）与 `synthesis/CONFLICT_ADJUDICATION.md` §F（F-20 等）落盘裁决，并写入 `workspace/state/directives.csv`（D24/D27/D28）与 `用户全部指令记录.md`（U24/U27/U28）。下列为**当前生效**口径（详见 [SHARED_CONTEXT.md](../../../../synthesis/blueprint/SHARED_CONTEXT.md) §12–§14、[CONTRACTS-R0.md](../../../../synthesis/blueprint/CONTRACTS-R0.md) v0.3.1 与 [CONFLICT_ADJUDICATION.md](../../../../synthesis/CONFLICT_ADJUDICATION.md) §F）。

### M-09 R1 开放项总台账批量采纳（2026-12-18；整体采纳 `T-01…T-32` 建议裁决列）

- **T-01** 积分层 `INTEGRATE`/`SimMode::Integrated` 默认关；默认档只启用脏块跳过 + 分频；通过严格等价测试后才可开启。
- **T-02** `BlockPresence` 为 768 B/chunk（6 层 × 1024 bit；1024² 768 KiB、2048² 3 MiB）；CSR 6 层 `starts` 384 KiB@1024²；R0 `C-04/MEM-05` 原 96 B 算术错误由 R0 v0.3 勘误。
- **T-03** `Ledger`/`corpses`/`meals`/`detritus_pool` 入 16B/18B 子区（`Burns` 按 `C-01/W-04` 稀疏入档），由 12 章 owner 登记进 R0 §3.4（R0 v0.3；`ecology_state`）。
- **T-04** 过绘分档：low/medium ≤2.5×、high（仅桌面独显）≤10×；起步可见实体 ≤5,000。
- **T-05** `GroupAgent` 与 `expand(seed, group_id, tick)` owner = 06 章；02 章登记类型。
- **T-06** 06 章扩展组件入段 7 `roster` 分页热列、`RelGraph` 入段 8、`NameRecord.meaning_id/taken` 入档并由 `world_hash` 覆盖。
- **T-07** T3 税—国库—稳定度入主线（owner 08 章 `TAX`/`SYS-0071`，周期 40）；`Coin` 仅作 T2 普通商品。
- **T-08** 编号归口按 M-08-1（16 章 `M0–M9/C1–C6/A1–A3/V0–V4` 唯一；26 章给旧 `V1–V6` → `V0–V4` 映射）。
- **T-09** A-03 `p=v/40` 仅约束环境扩散/概率门；具名实体位移按逻辑格/tick 三档步速（`MOVE`）。
- **T-10** v1 单一 `wind.dir`（默认 West）；3 风带留 P1 重访。
- **T-11** `lapse_c_per_m=0.35` 保持 `climate.ron` 可配（`[设计]`）；高程量程按 03 章 `i16`/`elev_range_dm`。
- **T-12** 18D 子区增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数）。
- **T-13** 个人知识/退避/黑名单/`KnownGrid` 入段 12 `beliefs` 冷页（入档；不直接入 `world_hash`，按 12 章规则）。
- **T-14** 水力侵蚀首版 `erosion=none`，保留参数/预算；开启须升 `GEN_VERSION` 并重录生成金值。
- **T-15** `BlockMapSpec` 归 11 编辑器规格；03 章只 owner 数据结构与导入校验。
- **T-16** 智慧种族复用 06 章 `Person`；05 章保留 `sapience` 标签与神话状态机；地精走 06/08/20 内容。
- **T-17** 首版 P0 `LifeEvent` 12 个（marry/have_child/apprentice/migrate/move_out/inherit/start_job/quit_job/promote/convert_faith/befriend/feud），其余 P1/P2。
- **T-18** 省份/城邦联盟/党派/政策首版不做（M12+ 可选）。
- **T-19** E 组 7 项神力图标随 21 章 `powers.ron` enabled 条目按 `every_power_has_icon` 强约束；`nuclear` 首版照常交付。
- **T-20** 调试控制台/外部控制面不入玩家发布面（debug feature，默认关）。
- **T-21** `LayerId`/`LayerState` 首版留 `wb_app`/`wb_render`，不进 `wb_api`（H15 需要再走 R0 变更）。
- **T-22** L1 为硬门禁、L2 生成金值双平台对齐；L3 热点定点化按 M13 压测后走 R0 变更。
- **T-23** 教训编号按任务卡/DR-03：L37 确定性三件套 / L38 显式迁移与内容生成指纹 / L39 事件史持久化与事实叙事分离 / L40 内容加载期校验门禁；R-PL 原四条保留 L41–L44。
- **T-24** 实现仓库 I0–I6 ↔ M/C/A/V 以 16 章 §1.6 映射表为权威；I 轴 `impl-i*` 与 M/C/A/V 不合并编号；R2 对齐 `impl_tasks.csv`。
- **T-25** `presim_days=730` → `presim_ticks=800`（20 经济周期）；`spin_up_cycles=150` 按报告换算入 `gen_params`。
- **T-26** V0b 交付 1 个示范神话 `dragon` + V0 示范神力集，不计入 C3/C5 广度。
- **T-27** M1 建 2048² 基线如实标差距（不判失败）；默认验收档 1024²；GATE-10/11 随 bench 激活。
- **T-28** 许可红线采纳 17 章 §6.4：GPL/CC-BY-SA 仅学设计不入主线；无 LICENSE 仅阅读/引用不拷贝；AI 直接像素 ≤30%、T0 关键轮廓 0%（与 M-06 一致）。
- **T-29** `manifest deep.ok=false` 不影响证据等级（17 章 §2.1 表注说明）。
- **T-30** X8 联机/Mod/LLM 维持 SHOULD/可选（Mod 数据驱动按 I-01/I-03 进主线；LLM 仅可选叙述层）。
- **T-31** 保留 `R-01…R-25` 测试族，26 章索引不改号。
- **T-32** 软件渲染（Minimal 档）不纳入正式发布支持矩阵（仅无 GPU 兜底与测试基准）。
- **T-33…T-40** 均为 CLOSED-BY-R0/M（见台账），各章 R2 只做关闭与引用。
- 勘误落点：`CONFLICT_ADJUDICATION.md` §F-20 已同步 T-01/T-02/T-03/T-04/T-10/T-11/T-12/T-14 与 M-08-2 的 R0 表项勘误；R0 v0.3.1 落盘记录（`r0-v031-changes.md`、git 2cb171e）标注关闭 T-01/02/03/04/10/11/12/14/22/23/24。

### M-10 观感与缩放（2026-12-18；用户原话 U24 / D24）

- **M-10-1 不以限制单体占屏面积换取观感**：允许近景时个体/建筑占较大屏幕比例；观感由“足够大的地图 + 丝滑缩放 + 内容密度”保证。
- **M-10-2 地图档位**：默认 1024²、正式支持 2048²（512² 小档可选）；**评估更大档 4096²**（16 B 热层 ≈256 MiB + 暖层；生成/CA/渲染预算须实测，列入 R0 待评估/后续大档；未实测前不得承诺）。
- **M-10-3 丝滑缩放**：连续缩放（非整档跳变）；缩放锚点保持（鼠标/屏幕中心下世界点不漂移）；像素完美与非整数缩放切换规则（低于整数倍用像素完美最近邻取整步进/吸附，高于阈值允许线性过滤或保持最近邻，按 10 章像素圣经）；缩放范围覆盖“近景个体级 ↔ 全图概览级”；缩放动画/输入平滑（滚轮/捏合/按键）；缩放下 LOD/渲染不进逻辑（D-02/C-03）。
- **M-10-4 载荷**：10 章（渲染/像素相机/缩放规则）、11 章（UI 缩放/小地图/概览）、25 章（近景细节与远景概括的素材规格）、13 章（4096² 档位与缩放性能预算）在 R2 对齐，并在 `render-ext` 原型补“缩放阶梯/连续缩放与像素完美切换”基准（若可行）。

### M-11 多尺度世界与连续缩放方向（2026-12-18；用户原话 U27 + 补充 / D27）

- **愿景**：“地图足够大、可以不断放大”——从单个像素动画/个体/地形细节，到小地图、大地图、区域、大陆，乃至太空/宇宙级宏观尺度（类 No Man's Sky 的尺度思维 + 地图小地图层级思维）；任意很小一块都包含很多内容（个体、生态、事件、历史）。
- **方向要求（后续 R3 扩展调研 + 实现分阶段，不推翻现行 R0 冻结的 1024²/2048² 默认档）**：
  - 多尺度层级：像素细节（16 px/格、动画帧）→ 格/块（32×32 块）→ 区域（64×64/256×256/1024²/2048²）→ 大陆/星球 → 宏观/宇宙（可选远景符号层）；缩放范围/阶梯连续无级。
  - 无损丝滑放大：任意缩放级别不丢信息（或丢失的细节可按确定性种子重建）；缩放锚点保持、连续缩放、像素完美/过滤切换；近景显精灵/动画/地形微细节，中景简化为块聚合/图块，远景为宏观色块/概率分布/符号。
  - LOD 与流式加载：四叉树/金字塔（quadtree/geo-clipmap/pyramid）、分块流式生成/卸载、mipmap/聚合摘要（人口/生物量/生态/事件/归属）、GPU/CPU 预算与缓存；细节在视野内按需重建，视野外只保留宏状态。
  - 不可见点的计算：看不见的区域不逐格/逐个体模拟，而用宏观积分（13 章 `INTEGRATE`/LOD Background、D-02“积分补结等价”）、事件驱动预约（22 章 `schedule_event`）、确定性程序化记账（种子 + 参数可重建）来“计算看不到的点”；返回视野时 catch-up 到一致（06/13 章 `catch_up`/观察一致性）；守恒账本（Ledger/人口/物料）保证宏观一致。
  - 性能与表现平衡：以 13 章/`PERF_BUDGET.md`/渲染预算为基线，用实测决定各尺度激活范围/更新分频/降级（DEG）；不牺牲默认档 1024²/2048² 的可玩性能；超大地图与宇宙尺度作为可扩展选项与 R3 预研。
  - 跨章落点：10/11/25（渲染/相机/缩放/素材多尺度）、13（预算/分频/积分）、06/08/22（宏观统计与叙事）、03/04/19（程序化生成与元素）、26（多尺度 vs 单尺度 demo 用例）。
- **性质声明（用户补充）**：M-11 是**思想/方向性提案**，不是硬性要求；按流程（证据/原型/预算/审校）评估，可部分采纳、延后或驳回并记录理由；与现行 R0 冻结档冲突时以 R0 为准，R3/扩展调研给出结论后再裁决是否进入主线。
- **执行状态**：扩展调研 `synthesis/blueprint/ext-research-multiscale-world-zoom.md` 已于 2026-12-18 落盘（七条结论 + P0/P1/P2 路线图：把多尺度解耦为显示尺度/模拟尺度/持久化尺度三轴；事实层/派生层/可重建层三层真实性；摘要金字塔、连续缩放、4096² 实测门槛、8192²/16384² 流式与星球/宇宙符号层归 P2 预研；不推翻 R0 1024²/2048²）；`render-ext` 原型已补缩放基准（锚点吸附漂移 1.070 虚拟像素、缩放 0.25× 可见 4,561 精灵串行 P95 1.267 ms）；`workspace/state/probes.json` 登记 `ext_multiscale_zoom` 与 `idea_i04_multiscale`。连续缩放完整验证与 4096² 准入实测仍待 R3/`wb_render` 原型。

### I-04 / I-05 / I-06 探索议题与状态（IDEAS LAB 第二轮）

- **共同状态**（原写于 2026-12-18 本笔记落盘时：三份 `exploration.md` 已于 2026-12-17 产出，`debate.md`/`verdict.md` 尚未落盘、待辩论/裁决；**同日后续已落盘并裁决**）：`debate.md` 与主进程 `verdict.md` 均已产出（I-04 部分采纳路线 D′、I-05 部分采纳 A+B-lite+D-lite+C 可选、I-06 采纳 B 分阶段 P0/P1/P2 + R0 v0.4），`synthesis/ideas/IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json` 已登记 I-04…I-06 并回写 I-01…I-03 状态；**当前生效口径见 [IDEAS LAB 第二轮裁决笔记](2026-12-18-ideas-lab-round2-verdicts-i04-i05-i06.md)**。下表为探索阶段的议题与推荐路线记录（保留作背景）：
- **I-04 多尺度世界、连续缩放、不可见点计算与“每一小块都有很多东西”**（来源：U27/M-11）：`synthesis/ideas/I-04-multiscale-world-zoom/exploration.md`。结论把 U27 拆成三件价值不同的事——同图任意尺度好看可操作不丢事实（高价值、兼容现状、值得做）、看不见的地方也在算（中高价值、受 `INTEGRATE` 默认关与 D-02 严格等价门禁约束、审慎推进）、无限大世界/星球—宇宙可玩层/每格无限细节（极高成本、与 R0 冻结档冲突、延后或仅符号/渲染层）。推荐**路线 D（混合：A 务实主线 + B 量力而行的分块手段 + C 仅取渲染/UI 符号层）**；备选 A 当前档位 + 连续缩放 + 分块流式、B 全量流式、C 无限/宇宙可玩层。
- **I-05 “活世界导演”——涌现叙事编排、神话/宗教/传说自动生成与观察者体验**：`synthesis/ideas/I-05-living-world-director/exploration.md`。判断现行 22/24/21/06/08 已覆盖“会记账/会筛选/会写模板句”，增量是补编排缺口（Director 只读、派生、可重建、绝不写世界的呈现调度器）、文化内生缺口（神话/记错历史/教义/节日/传闻扭曲尽量落在既有载体）、观察者体验缺口（多文化/多信仰视角重写）。推荐 **A 骨（StoryPattern 12→30–50 + 模板，P0）+ B-lite 眼（只读导演调度层，不新增 `SystemId`，P1）+ D-lite 魂（纪念日/神话记错/多视角/预言闭环，P1–P2）+ C 可选之声（24 章 `wb_narrative` 说书人风格任务，默认关、可回放、模板 fallback）**；明确驳回 B-full（导演反写模拟事件概率/结果）、LLM 当导演或裁决者、每 tick LLM、`Narrative` 入 `world_hash`；D-deep 权威新状态（圣典/声望/神话变体）延后待原型实测。
- **I-06 “世界时间机器”——可回溯回放、If-世界分支、观察者剪辑与世界 Remix**：`synthesis/ideas/I-06-world-time-machine/exploration.md`。判断时间机器是把 12 章确定性回放等式/NWRP v1/keyframe、22 章事件账本/因果链与观察者投影组装到视图层/无头回放会话，再加一条“分支存档”流程；A/B 不新增 `SystemId`/crate/存档段，需走 R0 变更的只有 NWRP 视图轨记录类型、分支元数据落点、`KeyframeCadence`/`branch_base_hash` 口径。推荐 **B 分阶段（B0 回放观看 + 时间轴 UI → B1 从任意检查点/关键帧分叉 If-世界分支 → B2 分支对比）为采纳主线**；C-lite（因果高亮 + 静帧/相册 + PNG 帧序列/短片导出，不做完整剪辑器、不内嵌视频编码器）延后采纳；**D 实时倒带驳回**（与 tick 不回退/锁步冲突），D-lite 作 B2/C 附属小功能。分支默认保留原 `world_seed`、只换 `world_id`/epoch，原存档只读不回写；防作弊靠可验证重放而非信任分享码；分支存档永不加入 P2 锁步房间。
- **I-01…I-03 裁决状态（已落盘，不变）**：`I-01` 方案 B adopted（数据 DSL + Mod overlay + `wb_api` 预留端口；C-lite 不建 `wb_script`/D deferred；M-05 补充 WASM 后备口径 `wasmi` 默认、`wasmtime` 仅离线/竞技场、Rhai 点缀、0.4 ms 仅 P3 条件预留）；`I-02` 方案 B0 adopted（离线调参 → 可读线性权重/参数表 + 纯 Rust 确定性求值；B1/C deferred、D rejected）；`I-03` 方案 B 分阶段 adopted（P0 强类型 SSOT/RON/诊断/稳定 ID/`content_hash` 分层/闭集 Patch/加载阶段 0–5；C rejected；D 仅吸收 LDtk/Tiled/Aseprite/JSON Schema 编辑体验，不把 `bevy_asset` 当内容主加载器）。

### IDEAS LAB 常设支线（D28，2026-12-18；用户原话 U28）

- **定位**：保持一条“天马行空实验室（IDEAS LAB）”**常设支线**，与主线工程并行、不阻塞主线；不为“新奇”而采纳，任何设想必须能被合理流程评判（讨论/测试/预算/约束参照），**可被驳回**。
- **流程**：立项登记（`synthesis/ideas/IDEAS_REGISTRY.md`、`workspace/state/ideas.json`）→ 专用子进程探索（联网检索/clone/小实验，`exploration.md`，证据锚点 + 约束参照 + 成本/可行性 + 可测试性）→ 正反辩论/裁判（`debate.md`）→ 主进程裁决（`verdict.md`：采纳/部分采纳/延后/驳回，写清触发重访条件）→ 原型/实验验证（可选 `experiment.md`）→ 回填蓝图/实现并在 `.agents/notes/` 记决策笔记。沿用 I-01…I-03 模板。
- **资源纪律**：IDEAS LAB 子进程占用 32 槽位的一部分，按 U21/D21、U23/D23、U25/D25 与 U29/D29 不让槽位空闲（D29：常态用满 32、最多留 2–3 备用，完成即吸收并立刻补位）。
- **当前轮次**：I-04/I-05/I-06 探索已出（2026-12-17），下一步为辩论与主进程裁决（见上节）；M-11 的多尺度扩展调研已独立完成并给出 P0–P2 路线图，可作为 I-04 辩论/裁决的证据输入。

## Alternatives considered

- **M-09 不批量采纳，把 T-01…T-32 留回各章 R2 逐条自行裁决** — 最强论据是每章 owner 最了解上下文、避免主进程“一刀切”误判。但 41 条是跨章冲突/契约/内存算术问题（`BlockPresence` 96 B 错算、`INTEGRATE` 默认值、过绘分档、18D 子区），各章自行决定会再分叉并阻塞 R0 v0.3 勘误；故整体采纳台帐建议列并同步 R0 v0.3.1 / F-20，各章 R2 只做关闭与引用。
- **M-10 继续以限制个体/建筑占屏比例来保观感** — 最强论据是画面更容易保持“大地图”的整齐与可读。但用户 U24 明确否定该手段，且限制占屏会压缩近景细节与“每个生物都有自己的故事”的呈现；故改为靠足够大的地图（1024²/2048²、评估 4096²）+ 连续丝滑缩放 + 内容密度。
- **M-11 作为硬性需求立即进主线并承诺无限大/星球—宇宙可玩层** — 最强论据是愿景完整、避免以后返工。但 U27 补充明确它只是“思想”可按流程驳回；无限/宇宙可玩层与 R0 冻结档、16 B 热层、全图确定性与 I1–I3 合并节奏冲突，成本极高；故记为方向性提案（不推翻 R0），经 `ext-research-multiscale-world-zoom.md` 分 P0/P1/P2 渐进评估，可部分采纳/延后/驳回。
- **I-04 直接采纳“无限大世界 + 星球/宇宙可玩层 + 每格无限细节”** — 最强论据是最贴合 U27 原话的宏大尺度。但探索表明三件事价值/成本差异巨大，第三件与全图确定性假设冲突、成本极高；故推荐只取渲染/UI 符号层并联动 M-11 的渐进路线，待辩论裁决。
- **I-05 让导演层调节事件概率/节奏以制造戏剧高潮（B-full）或让 LLM 当导演/裁决者** — 最强论据是故事更抓人、更“像编剧”。但呈现层反写模拟会破坏确定性、`world_hash` 不变量、联机锁步与涌现真实性，24 章与 R-MM 已否决 LLM 每事件扩写/裁决；故导演仅做只读派生排序/推送/节奏配置，LLM 仅在 24 章既定框架做默认关的可选说书人。
- **I-06 实现实时倒带（按 D 回退当前世界）或把分支做成“撤销/回退 tick”** — 最强论据是动作游戏式的闪回爽感、实现直觉简单。但 12 章明确“撤销是编辑历史、tick 不回退”，实时倒带与锁步和 10 Hz 步长冲突且成本极高；故驳回实时倒带，分支实现为新 `WorldId`/epoch 的新存档 + 血统记录，原存档只读。
- **把 IDEAS LAB 当作一次性活动（只做 I-01…I-03）** — 最强论据是省下槽位给主线。但用户 U28 要求常设支线并强调不让子进程空闲；故立为常设支线，用固定流程约束产出质量、可被驳回，并与主线并行。

## Consequences

- **收益**：M-09 一次性关闭 32 条主进程裁决项与 8 簇重复项，R0 v0.3.1 勘误与 R2 章节有唯一依据；M-10 给出观感/缩放的可执行口径与跨章落点（10/11/25/13）；M-11 以“可被裁决的方向”进入扩展调研而不动摇 1024²/2048² 冻结档，且已有 `ext-research-multiscale-world-zoom.md` 的七条结论与 P0–P2 路线图；I-04/I-05/I-06 探索给辩论/裁决准备好选项与成本；D28 让 IDEAS LAB 成为制度化常设支线，想法可被流程评判与驳回。
- **代价与已知上限**：M-09 整体采纳依赖台账建议文本本身正确（若某条与章节实测冲突需按 R0/原型回退重裁）；M-10 的 4096² 档与丝滑缩放像素完美切换尚未完成完整原型实测，仍是 `[待验证]`；M-11 的 P1/P2（`DetailProvider`/`RegionSummary`/4096² 准入门槛/8192²+ 流式/星球宇宙符号层）仅为调研路线，未进入 R0 契约或实现排期，且可能被后续裁决驳回；I-04/I-05/I-06 后续已裁决（部分采纳/分阶段，见 [IDEAS LAB 第二轮裁决笔记](2026-12-18-ideas-lab-round2-verdicts-i04-i05-i06.md)），其中 I-04 的 4096² 档位延后并附实测门控、I-06 的 P1 If-世界分支需 R0 v0.4，均尚未实测；`IDEAS_REGISTRY.md`/`ideas.json` 对 I-01…I-06 的登记已同步（I-07/I-08/I-09 探索已启动但尚未落盘/登记）。
- **触发重访的信号**：T-01…T-32 任一条被 R0 变更/实测推翻；4096² 实测显示生成/CA/渲染/内存不可接受 → 维持 2048² 上限或降级为可选实验档；I-04/I-05/I-06 裁决（D′ / A+B-lite+D-lite+C / B 分阶段）被原型门控或 R2 对齐推翻；M-11 与 R0 冻结档冲突时由 R3/扩展调研与主进程重新裁决；IDEAS LAB 产出无子进程承接或流程被绕过 → 调整派发。

## Verification

- 裁决存档：`synthesis/blueprint/SHARED_CONTEXT.md` §12（M-09，T-01…T-32 与 T-33…T-40 关闭）、§13（M-10-1…M-10-4）、§14（M-11 愿景/方向/跨章落点/性质声明）；`synthesis/CONFLICT_ADJUDICATION.md` §F-20（M-09 落 R0 表项勘误与 M-08-2 索引）；R0 v0.3.1（`r0-v031-changes.md`、`git log` 2cb171e）关闭 T-01/02/03/04/10/11/12/14/22/23/24。
- 依据：`synthesis/qa/r1-open-items-triage.md` 与 `-SUMMARY.md`（16 章 213 条 open；CLOSED-BY-R0 32、CLOSED-BY-M 18、NEEDS-CHAPTER-FIX 19、NEEDS-MASTER-RULING 41 → T-01…T-32、DEFERRED 103、重复簇 T-33…T-40）；`synthesis/blueprint/ext-research-multiscale-world-zoom.md`（2026-12-18，七条结论 + P0/P1/P2 路线图）；`synthesis/blueprint/prototype-results-render-ext.md`（缩放基准）。
- IDEAS LAB 产物：`synthesis/ideas/I-04-multiscale-world-zoom/`、`I-05-living-world-director/`、`I-06-world-time-machine/` 的 `exploration.md` + `debate.md` + `verdict.md`（本笔记原落盘时仅 exploration，后续已补齐，裁决见 [IDEAS LAB 第二轮裁决笔记](2026-12-18-ideas-lab-round2-verdicts-i04-i05-i06.md)）；`I-01…I-03` 的 `verdict.md` 与 [IDEAS LAB 三项裁决笔记](2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)；`synthesis/ideas/IDEAS_REGISTRY.md`、`workspace/state/ideas.json`（已含 I-01…I-06，状态 `adopted_*`；I-07/I-08/I-09 探索在飞未登记）。
- 指示与状态：`workspace/state/directives.csv` D24、D27、D28、D29；`用户全部指令记录.md` U24、U27（含补充）、U28、U29；`CLAUDE.md` §二 D24/D27/D28/D29；`git log` 2e11fcb、0c6eb47、aa1c6ad、93b581e、cc5ccb48；`workspace/state/probes.json`（`ext_multiscale_zoom`、`idea_i04_multiscale`、`idea_i05_director`、`idea_i06_timemachine`）。
- 关联笔记：[R1 主进程裁决 M-01…M-06](2026-12-17-r1-master-rulings-content-biome-art-script.md)、[R2 过渡期裁决 M-07/M-08](2026-12-18-r1-r2-rulings-content-hash-mod.md)、[IDEAS LAB 三项裁决](2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)、[并发与实现工作流（D23–D28 同步）](../process/2026-12-17-concurrency-and-implementation-workflow.md)、[清理删除与指令同步纪律](../process/2026-12-18-cleanup-deletion-and-version-discipline.md)；`npm run verify-notes` 全绿。
