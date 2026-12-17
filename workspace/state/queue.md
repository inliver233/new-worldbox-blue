# 调研待办队列（主进程内部用）

## Wave-1 在飞（32）——完成后从下列队列补位，保持 32 在飞

## 队列 A：剩余目标（11）
1. `w06-modloader-wiki`（web_refs/w06-modloader-wiki，已克隆 modloader.wiki.git 44 篇 md；用 AGENT_BRIEF_WEB.md，tier2，聚焦 Mod 开发教程：入口、Harmony 补丁、生命周期、常用 API）
2. `37-procgen-links`（repos/37-procgen-links；tier2；链接分类与高价值条目要点摘要，可 WebFetch 3–6 篇关键外部文章；写 reports/37-procgen-links/）
3. `33-zhulu-rebuild`（repos/33-zhulu-rebuild；tier2；WorldBox 政治/王朝重构 Mod）
4. `34-worldbox-multiplayer`（repos/34-worldbox-multiplayer；tier2；联机架构/状态同步）
5. `11-porcupine-fork`（repos/11-porcupine-fork；tier3；与 10 原版差异清单）
6. `30-worldbox-llm`（repos/30-worldbox-llm；tier3；极简 LLM 文字上帝模拟）
7. `w01-gleba-itch`（web；calandiel.itch.io/gleba）
8. `w02-stella-dei-itch`（web；zenith391.itch.io/stella-dei）
9. `w03-keeperrl-wiki`（web；miki151.github.io/keeperrl_wiki/，可先试 clone miki151/keeperrl_wiki）
10. `w04-widelands-site`（web；widelands.org + wiki/设计文档页）
11. `w05-ss14-docs-site`（web；docs.spacestation14.com，重点 /en/robust-toolbox/ecs.html 等）

## 队列 B：二次深挖探针（写 reports/<id>/DEEP_DIVE_<topic>.md + DEEP_DIVE_<topic>_SUMMARY.md，不覆盖主报告）
- D1 14-space-station-14：大气/化学/电网/人体器官/医疗等子系统实现 + 预测/网络同步
- D2 13-widelands：经济线程剥离 + Lua 部落数据驱动 + 多人同步
- D3 17-project-alice：POP/经济数据导向多线程 + 规则脚本
- D4 18-cataclysm-dda：submap/overmap/多 Z 与温度光照性能 + 数据校验加载
- D5 16-veloren：rtsim/economy/worldsim 深度
- D6 12-mindustry：确定性网络同步 + Entityc 注解处理
- D7 07-keeperrl：AI/小队/敌对部落生态深度
- D8 20-powder-toy：空气压力/热传导/线程分区深度
- D9 24-alien：CUDA kernel/神经控制器/演化深度
- D10 23-thrive：Auto-Evo 深度
- D11 27-neighborly：Story Sifting/GOAP 深度
- D12 25-fantasy-map-generator：政治/文化/宗教/命名深度
- D13 36-df-structures + 35-dfhack：DF 核心对象模型速查（合并探针）
- D14 02-gaia-maker / 06-rim-rs：Bevy ECS 模式对比
- D15 04-songs-of-foss / 26-worldengine / 05-stella-dei：科学化世界生成算法对比

## 专题阶段（20）见 workspace/state/themes.json
## 分册阶段（7）见 synthesis/MASTER_OUTLINE.md

## 2026-12-17 更新
- 用户反馈后已向全部在飞/复跑子智能体下发两轮追加指令：①深度强化（精读 8–12 核心源码文件、tier-1≥10000/tier-2≥5500 字、端到端调用链、数据结构字段表、证据化避坑）；②用 `write-notes-like-deepseek` Skill 在各自沙盒写 2–4 篇 Agent Note（`reports/<id>/notes/`，需通过 verify 脚本）+ `APPENDIX.md`。
- 宿主硬上限：同时 32 个子智能体（含复跑第 2 轮者）。33-zhulu-rebuild / 34-worldbox-multiplayer / 37-procgen-links 已在队列等待，任一槽位释放立即派发。
- 已完成初稿：21-sandspiel、05-stella-dei、15-ss14-docs、26-worldengine（正在做深度强化+notes 追加轮）。

## 2026-12-17 第三阶段（蓝图融合）待派发队列（槽位满时排队）
- P1 `prototype/sim-core` 微基准原型（Rust 1.100.1 已装 E:\rust；env: PATH=/e/rust/cargo/bin, CARGO_HOME=E:\rust\cargo, RUSTUP_HOME=E:\rust\rustup, CARGO_TARGET_DIR=E:\rust\target；代理 7892；写 prototype/sim-core + synthesis/blueprint/prototype-results.md）
- P2 `prototype/render-demo` 像素渲染 demo（等 ext-research-rendering 结论）
- P3 专题阶段 20 个专题（synthesis/themes/NN-<slug>.md，待 43 摘要齐备 + 术语/冲突预扫描完成）
- P4 主进程 CONFLICT_ADJUDICATION.md → 7 分册 → 蓝图 R1 逐章融合 → R2 审校 → R3 验证 → R5 定稿

## 2026-12-17 第四段待派发（槽位满排队，按此顺序补位）
1. 专题 01–20（synthesis/themes/NN-<slug>.md + notes/ + EXTRA_INDEX），首批 01 worldgen-terrain、03 cellular-automata-grid-physics、06 agent-ai-jobs、04 architecture-paradigms、12 save-determinism-replay、10 evolution-artificial-life（证据已齐）
2. Ideas Lab I-02 探索（极小快速决策模型）→ I-01/I-02/I-03 debate 与裁决
3. prototype/render-demo（等 ext-research-rendering-animation）
4. 主进程 CONFLICT_ADJUDICATION.md → 7 分册 → 蓝图 R1 逐章融合 → R2/R3/R5

## 2026-12-18 待办登记（U38/D38 架构分层与扩展性审计/门禁）
- [ ] **架构分层与扩展性审计**（子进程）：按 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §8 NFR/ARCH 检查 game 仓库——依赖方向（wb_core→wb_api→wb_data/wb_world→wb_sim→装配层，禁反向/环依赖）、模块边界、接口 trait/适配层（渲染/音频/LLM/存档/Mod）、内容与表现解耦、UI 模块（UI-SCR-01…20）可维护可替换；产出 `synthesis/qa/arch-layering-audit.md` + 问题清单。
- [ ] **review 门禁升级**：在实现审校检查清单/模板中加入「架构分层与扩展性检查」必检小节（NFR-03…08），后续 impl-review 子进程执行；由主进程裁决后回写 `synthesis/qa/R2_ISSUES_REGISTRY` 或新 ARCH 台账。
- [ ] **替换演练/扩展样例**：新增一个内容包条目与一个 UI 页面/适配层替换样例，验证不改内核即可扩展（排入 I5/I6 后续批次）。

## 2026-12-18 常设巡检（U39/D39，经常进行）
- [ ] **架构/健康度巡检（Quick，每次合并后）**：按 `synthesis/ops/ARCH_HEALTH_PATROL.md` 维度 A/B/D/E 抽查 + 门禁实跑 → `synthesis/ops/patrols/quick-<date>-<n>.md` + 台账。
- [ ] **架构/健康度巡检（Standard，每 3–5 轮）**：A–G 全类（代码仓 / 文档仓 / 稳定性专项并行）→ `synthesis/ops/patrols/patrol-<date>-<n>.md`。
- [ ] **架构/健康度巡检（Deep，里程碑前必做）**：A–G 全量 + 依赖图/模块度量/替换演练/压力/文档全量审计 → `synthesis/ops/patrols/deep-<milestone>-<date>.md`；**未关闭 P0/P1 不得进入下一里程碑**。
- [ ] 维护 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（ARCH-YYYYMMDD-nn 台账：OPEN→FIXING→FIXED/WONTFIX/DEFERRED，含复验）。

## 2026-12-18 V0 垂直切片（U40/D40 可玩性铁律，最高优先）
- [ ] **V0 真可玩垂直切片**：打通「新游戏 → 生成世界 → 看到画面（wb_app 第一屏：地形+相机缩放+HUD 骨架）→ 时间流动（sim 8 阶段在真实世界跑起来）→ 生物活动（content/ 生物+AI 在画面中可见活动）→ 玩家干预（至少一个神力/命令生效并有可见反馈）→ 存读档（wb_save 往返 + 读回继续跑）→ 连续游玩循环（重复运行不崩、哈希一致、可截图/录屏验收）」。
  - 依赖：i5-wbrender 合入、wb_data + content/ 加载接入、wb_headless 真实 driver（gen→world→sim→save→replay）、wb_sim（econ/life/ai）合入、wb_save 合入。
  - 验收：一份端到端脚本/场景 + 截图矩阵 + 无头指标（tick/哈希/耗时）+ 独立审校「这确实是一个能玩的整体，而不是 demo 拼接」。
  - 门禁：每个后续合并必须说明其对 V0 可玩闭环的贡献；不以 demo/原型数量充当进度。

## 2026-12-18 调度口径（U41/D41，现行）
- 主进程**自设并发上限 34 子进程**（由 37 减少 3 个槽位；**不改** `settings.json` / `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`=37 设置）；在飞任务自然完成，不再按 37 补满，后续按 34 槽位调度，优先保留编码 / 审校 / 合并 / 巡检等关键任务。

## 2026-12-18 巡检轮值与在飞巡检线（U39/D39，架构/健康度巡检）
- 规则/维度/台账见 `synthesis/ops/ARCH_HEALTH_PATROL.md`；报告落 `synthesis/ops/patrols/`，台账 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`。
- 轮值：Quick 巡检按合并批次轮换 A/B、C/D、E/F/G 三组；Standard 巡检三组并行；Deep 巡检（里程碑前必做）全组 + 主进程裁决。
- 在飞巡检线（2026-12-18 首批，37→34 调度期间跟踪）：
  - A（架构分层与依赖方向）=`arch-layering-u38`
  - B（模块边界与接口可替换性）=`patrol-b-api-interfaces-r1`
  - D（稳定性与健壮性）=`patrol-d-stability-r1`
  - E（测试与门禁）=`patrol-e-tests-gates-r1`
  - F（文档-契约-实现一致性）=`patrol-f-consistency-r1`
  - G（需求覆盖与可维护性/UI 可替换）=`patrol-g-requirements-r1`
  - （C 代码质量与规范并入 D/E 组或后续补位；巡检未关闭 P0/P1 不得进入下一里程碑。）

## 2026-12-18 V2 评估门控（I-09 可编程竞技场裁决，非 V0/V1 范围）
- 可编程竞技场**不进 V1 主线**；P0 离线 spike（A-lite + B，共享 Arena IR，不建 crate / 不排主线）。
- P1 五道门控全部满足后才可进入 V2 候选实现（独立 `wb_arena` crate、8 条硬约束、确定性计数裁决、3 个新哈希角色进 R0 v0.4）：
  1. V0/V1 可玩闭环已达成且稳定；
  2. R0 v0.4 已发布且明确竞技场类型 / 命名空间 / 哈希角色；
  3. 闭集规则语言与内容沙箱通过审校（不复活 `wb_script`；若需 wasm 另行裁决）；
  4. 性能配额 / 确定性回放 / 共享包内容哈希（3 个新哈希角色）通过测试与审校；
  5. U38/D38 分层与 U40/D40 可玩性门禁通过（独立 `wb_arena` 只读 `wb_api`，不污染 `wb_sim`/`wb_world` 主路径）。
- 其他：C（wasmi 脚本）延后；D 仅离线解说可选 P2（在线代理玩家驳回）；在线赛季/云排行驳回；本地 ELO/关卡/观战/社区数据包 P2（默认禁用）。
- 落地：P0 离线 spike 设计稿（`prototype/arena-spike/` 或设计稿，不写入 `wb_*` crate）；R0 v0.4 候选增量登记；张望门控（每次架构巡检 A 线复查竞技场是否误带入主线）。
- 裁决文件：`synthesis/ideas/I-09-arena-programming/verdict.md`。

## 2026-12-18 V0 垂直切片（U40/D40）补充
- V0 真可玩垂直切片任务见上节；细化待 `V0_PLAYABLE_SLICE.md` 产出后更新本队列（负责人/任务拆分/验收脚本/截图矩阵）。
