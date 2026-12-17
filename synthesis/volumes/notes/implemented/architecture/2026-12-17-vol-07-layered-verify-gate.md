# Agent Note: 分层 verify 门禁与证据纪律

Status: implemented

## Problem

43 个被调研项目的工程成熟度呈两极：`14-space-station-14`、`13-widelands`、`17-project-alice`、`23-thrive`、`33-zhulu-rebuild` 把 CI、无头回归、双实例对拍、内容 lint 与契约测试做成了日常；`02-gaia-maker`、`05-stella-dei`、`19-citybound`、`29-phos`、`30-worldbox-llm` 则证明“无测试/无门禁”会让缺陷长期潜伏。前作两轮停摆的直接教训是 `L-11`（测试数从 158 涨到 600 仍掩盖默认开局错误与 71 支画笔只有 55 种像素结果）、`L-12`（两套 bench 表与旧构建数字继续被引用）、`L-13`（“能打开/冒烟通过/路线图勾选”被当成完成）与 `L-14`（加一个字段改六处）。若在 M0 直接套用 SS14 式重型流水线，会挤占垂直切片时间；若只保留“原型优先/手测”，则必然重演前作死因。需要一套**分层、二值、可复跑、带证据**的工程门禁，并把它作为后续所有章节的验收接口。

## Decision

采用“分层门禁”，以七条工程铁律（E-1…E-7）为骨架，不追求一次性重型 CI：

- **E-1 单一真源与生成式契约**：帧字段、存档段、枚举、协议、工具清单、钩子表只允许一份定义；其余由生成或启动断言产生；`gen-docs --check`、`docs/coverage-map.md` 由脚本生成。
- **E-2 内核零引擎、无头与正式入口同源**：`wb_sim` 不得依赖 `bevy/wgpu/winit`，`cargo tree -p wb_sim` 断言为空；`wb_headless` 与 `wb_app` 共用 `World::new`，同种子 2000 tick 哈希一致；测试除最小夹具外禁止私有构造器。
- **E-3 一条 `verify`，二值失败、证据落盘**：`scripts/verify.ps1` / `scripts/ci.ps1` 从干净 checkout 跑通；任一步失败即阻断；证据包固定为 `{git_sha, data_hash, rustc, host, results}`。
- **E-4 测试打契约，不打数量**：`docs/contracts.yaml` 列出每个模块不变量并映射测试名；CI 检查缺测；新增 bug 必附“先失败后通过”反例测试；评审看“是否打到契约”，不看测试文件数。
- **E-5 确定性/存档/内容三条红线每次提交**：`DetL1`（旧称 L1）同构建×同平台×同种子×同命令逐字节一致；存档走版本头 + 显式迁移链 + 样例档；内建内容严格失败。
- **E-6 失败必须可观测**：禁空 catch/`let _ =` 吞错误；`tracing` 结构化字段 + 限频告警 + 关键路径守护 + panic hook 本地崩溃报告；主线程只做游戏调用，阻塞 I/O 留池线程。
- **E-7 文档/数字/决策带版本与戳**：代码 + 测试 + 生成文档为唯一真源；每个数字带六档状态戳（`【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】`）或台账行 ID；每个非平凡决定写 Agent Note 并过 `verify-agent-note-*`。

**门禁分层**：M0–V0 前只强制五件事——`cargo fmt --check` + `clippy -D warnings`、纯函数单测、确定性双实例 2000 tick 哈希一致、存档往返、内容加载校验；V0 垂直切片通过后，再增加 T4 官方入口三剧本、T5 长跑守恒、样例档迁移、T7 基准回归、契约覆盖与截图矩阵。测试按 T0–T9 分层：提交级约 15 分钟内（fmt/clippy、T0–T2、T4 子集、T6、确定性快集、基准冒烟、截图子集、生成金值、笔记/数字戳），夜间 ≤4 小时（T1 大样本、T3 全矩阵、T4 全量、T7 全档、T8 `fault --all` + chaos、长跑 20,000×3、32,000 家谱、72 截图、跨平台 L2），周/发布前（S0–S4 40,000 tick、1000 年 400,000 tick、压力档、`verify` 全量、手工走查）。

**确定性口径**：首版只承诺 `DetL1`（旧称 L1；统一写 `DetL1/DetL2/DetL3`）；`DetL2` 跨平台是夜跑目标；`DetL3` 全定点只对锁步/哈希失败热点启用。场景矩阵固定为 threads 1/8、batch 1/2/5、逐步、镜头/渲染/UI 无关、LOD 切换不改哈希、中点存读续跑；失败输出 `FirstDivergence{observer,tick,action,event,resource_delta}`，不得提高容差。全部随机来自 `stream(seed, sys, entity, tick, salt)` 或入档 `RngStream`，渲染/镜头/UI 不得消耗模拟随机。

**性能口径**：四口径分开报告（步耗时 P50/P95/P99/max、渲染 FPS、实测倍率 `speed_achieved`、吞吐 `throughput_sps`）；报告必填字段按 PL-17（`git_sha/data_hash/content_hash/seed/map/ticks/mode/step_ms/throughput_sps/speed_requested/speed_achieved/peak_mib/save_bytes/host.renderer/software_renderer/warmup/batch/threads`）；同机同构建比较，三次取 P95 中位数并报波动，>10% 标“环境不稳定”；软件渲染单列；P95 退化 >10%、`alloc_per_step.p95` 由 0 变非 0、`unknown_rate>5%`、`rules_evaluated_per_tick` 异常放大 → 阻断。所有性能数字唯一来源为 `synthesis/blueprint/PERF_BUDGET.md` v1.1 与 `evidence-ledger.md`（v1.2 §7.2）的 `EV-P`（EV-P01…P35），本决定不另立数字；预算/阶段/crate/存档段/类型引用以 `CONTRACTS-R0.md` v0.3.1 为唯一权威（行内写 `〔R0:…〕`；预算按 `R0-DEC-09` / `C-04/STG-*`：1024² 常规 2.32 / 峰值 4.00 ms，旧 PB 九行 deprecated，GAP-P17 已关闭）。

**内容校验三档**：内建内容严格失败并指出 ID/字段/文件:行（`deny_unknown_fields`、引用完整性、处理器覆盖、图标存在、数值范围）；Mod overlay 可声明 `schema_version` 走迁移，失败则禁用并显示原因，绝不半加载；所有加载器输出未读字段报告与“配置键↔调用点/测试引用”死配置报告。CI 同时检查图标 RGBA/轮廓/24 px 三哈希唯一、关系对称/有向、规则 `when` 无 panic、`demand_is_reachable` 与每条 Handwritten 规则的 `rule_hits`。

**文档与治理**：`gen-docs --check`、`check-anchors --ledger evidence-ledger.md`、`check-digit-stamps`、`verify-agent-note-tree/format` 进 `verify`；文档头写 `last_verified_commit`；社区治理最小集为 LICENSE（代码/素材分开）+ README（数字生成）+ CONTRIBUTING + PR 模板 + 分级 AI 政策（拒收未声明的整包低投入生成与版权风险素材；允许有测试/锚点/人工审查的辅助；生成物注明来源与许可；维护者保留关闭低质量 PR 的权利）+ SemVer/CHANGELOG + 兼容矩阵。

**对应草稿文件**：[红宝书、43 项目矩阵与停止规则](./2026-12-17-vol-07-redbook-and-project-matrix.md)（同目录相对链接）。

## Alternatives considered

- **重型门禁先行（SS14/17 式：20+ CI、集成测试、截图、基准从第一天全开）** — 最强论据是它支撑了“数百系统、上万原型、多人预测”的复杂度，且 `13-widelands` 的 13 条 CI 抓出了自动保存依赖帧率等真实问题。被否原因：M0 前需要 1–2 周搭建，挤压垂直切片；`02-gaia-maker`、`05-stella-dei` 证明无 CI 也能产出研究价值；`10-project-porcupine`/`11-porcupine-fork` 用 17/22 个测试文件仍掩盖核心缺陷，说明“重型形式”不等于“契约覆盖”。因此改为 M0 五件事起步、V0 后逐级加严，且每加一条门禁必须能指出它挡住的缺陷类型（≥2 个项目或前作实锤）。
- **原型优先/手测，不上机器门禁** — 最强论据是速度与探索自由度，前作第一轮 100 分钟就产出了 42 个图标与 16 种地形。被否原因：前作 `L-11/L-12/L-13` 与 `10/11` 的缺陷证明“测了但没打契约”“冒烟=完成”更危险；《新世界盒》要 Mod、要回放、要长跑，门禁收益随复杂度指数上升。
- **只按测试覆盖率百分比设门槛（如行覆盖 ≥80%）** — 最强论据是容易自动化、横向可比。被否原因：覆盖率不区分“测了私有构造器”与“测了契约”；本决定改用“两张清单为零”（`01` MUST→用例/截图映射；契约→测试名映射），并把 `cargo llvm-cov` 仅用于发现“整块没测过的模块”，不设百分比门槛。
- **所有校验都严格失败（含玩家手写 Mod/旧 define）** — 最强论据是简单、无静默错误。被否原因：会阻断旧 Mod 与玩家手写内容，且 `14-space-station-14` 自身也需迁移窗口；改为内建严格、Mod 显式 `schema_version` + 迁移器 + 失败禁用并显示原因，玩家宽松档 `--mods.lax` 告警且禁入多人严格房。
- **不做 AI 贡献政策或一律拒收** — 前者导致低质量 PR 淹没与版权风险；后者（`14`/`13` 立场）对自有团队不现实且挡掉有测试的辅助贡献。改为分级政策，并要求 PR 模板勾选“已运行 verify、已读改动、已附测试/证据”。

## Consequences

- **收益**：四类最贵的失败（契约漂移、确定性破坏、存档破坏、内容静默错误）在最早可发现阶段二值失败；`wb_headless` 与正式入口同源使测试能证明玩家真正运行的东西；数字与旧构建不再跨文档漂移；每个非平凡决策有 Alternatives/Consequences 可追溯；新成员按 PR 模板与红宝书编号即可参与审查。
- **代价与已知上限**：M0 的 `verify` + 契约/测试脚手架约 6–10 人日；夜间全量 ≤4 小时、1000 年长跑约 26.7 分钟纯模拟（默认档，周/发布前才跑）；严格内容校验会阻断旧数据，需要迁移窗口；AI 分级政策可能挡掉部分贡献者；所有门禁的有效性依赖“阈值来自 `01` 需求而非旧脚本”，而 `01` 的 MUST 映射仍需 R1 维护。`prototype/render-demo`（EV-P17–P24）与 `script-bench`（EV-P25–P28）已实测登记（`[原型未迁移]`），仅 `wb_headless bench`/GAP-P18 与 B10/B11/集显/端到端呈现/UI 中文/真实阴影待实测，相关渲染/脚本预算仍标 `[待实测]`/`[原型未迁移]`；跨平台 L2、真实 `verify` 耗时、1000 年长跑可行性均未实测。
- **重访信号**：提交级 `verify` 超过约 15 分钟或夜间超过 4 小时导致开发节奏受阻；门禁 flaky 比例升高；严格内容校验造成大量 Mod/旧 define 无法加载；AI 政策出现真实版权/评审积压问题；跨平台 `DetL2` 方案需要升级为 `DetL1`；`R0-DEC-09` 或 GAP-P15/P18 实测结果改变预算口径。

## Verification

- 本决定的规则清单与检查表落在 `synthesis/volumes/07-engineering-pitfalls-project-matrix.md` §1（E-1…E-7、workspace/profile、T0–T9、`verify` 伪代码、CI 三级预算、PR 评审清单、§1.9 文档/日志/崩溃/治理）。
- 唯一数字来源与实测表见 `synthesis/blueprint/PERF_BUDGET.md` v1.1 §2.1（EV-P01…P35）与 `synthesis/blueprint/evidence-ledger.md`（v1.2 §7.2）；契约/预算/字段/阶段/crate/存档段以 `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1 为唯一权威（`〔R0:C-01…C-04〕`、`R0-DEC-09`）；用例/门禁/清单索引见 `synthesis/blueprint/DEMO_VALIDATION_PLAN.md` §1、§3、§4、§5、§6、§8。
- 草稿笔记树校验：`AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `.../verify-agent-note-format.ts` 均返回 `ok`。
