# 架构 / 健康度巡检制度（ARCH_HEALTH_PATROL）

> 依据：用户指令 **U39 / D39**（2026-12-18，原话「你可以单独分配一些任务 用于审核整个项目的架构 框架 分层 模块 可维护性 整体稳定性等等 时不时就进行严格检查 根据建议修改 要经常进行」）与 **U38 / D38**、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §8 NFR/ARCH。
> 范围：**文档蓝图仓**（参考项目：28 章蓝图、R0 契约、7 分册、实现报告、状态/台账）与**游戏代码仓**（`E:/新worldbox项目调查/game`）双仓。
> 定位：常设巡检支线，由**独立审校子进程**（不参与被检代码/文档的编写）执行，主进程只派发、裁决、确认；与每轮实现审校（impl-review）互补——impl-review 看单个任务的正确性/质量，巡检看**跨模块、跨轮、全局架构健康度**。

## 1. 巡检类别（7 类，每轮至少覆盖 A/B/D/E，深度巡检全覆盖）

| 类别 | 名称 | 检查要点 | 典型证据/命令 |
|---|---|---|---|
| **A** | 架构分层与依赖方向 | crate 依赖单向（wb_core ← wb_api ← wb_data/wb_world ← wb_sim ← wb_save/wb_headless/wb_render/wb_app）；无反向依赖/循环依赖；无越层调用（如 UI/渲染直接改模拟状态、wb_sim 依赖 wb_render）；模块职责单一、文件/函数规模合理；数据流（Command→Sim→FrameDelta→View）清晰 | `cargo tree -e normal`、`grep` 依赖边、`cargo metadata`、文档 02/05/13 章、R0 C-03 CRATE/LAYER 表 |
| **B** | 模块边界与接口可替换性 | 接口 trait/适配层隔离易变实现（渲染后端 Bevy/wgpu、音频 kira、LLM/叙事 provider、存档 I/O、Mod 加载、平台层）；公共 API 面（wb_api）稳定、纯类型、无泄漏实现细节；替换一个实现不牵动核心；内容与表现解耦（`content/` 经 wb_data 消费，渲染/UI 只读视图） | `grep -n "trait "`、适配层存在性、公共 API 清单、内容包 RON 与渲染绑定 |
| **C** | 代码质量与规范 | `cargo fmt --check`、`clippy --workspace --all-targets -D warnings`、`#![forbid(unsafe_code)]`、零外部依赖（默认 feature）、命名/注释/文档规范、错误处理/diagnostics、重复实现（如哈希多源）、死代码/过时 TODO、魔法数字/硬编码、提交规范 | 门禁命令、`cargo tree`、`grep` 重复实现、实现报告 |
| **D** | 稳定性与健壮性 | 库内 `panic!/unwrap()/expect()`（非测试）、整数溢出/`as` 截断、有界容量（去重表/时间轮/队列/活层）与资源上限、内存/栈上限、并发/线程/竞态、确定性（浮点/HashMap/墙钟/线程数影响）、输入校验（存档/Mod/内容包恶意或损坏数据）、模糊/边界测试 | `grep`、`clippy`、cargo test、模糊/边界用例、审校报告 |
| **E** | 测试与门禁 | 测试覆盖与分层（单测/集成/property/金值/基准）、基准回归阈值、CI/verify_all/文档验证门禁是否真实运行并留痕、`Cargo.lock` / 工具链锁定、禁止项扫描（unsafe/依赖授予表）、新模块是否带测试与基准 | `cargo test`、`verify_all.mjs`、audit 报告、CI 配置、报告数字与实测一致性 |
| **F** | 文档-契约-实现一致性 | R0 v0.3.x 契约 ↔ 分册 ↔ 28 章蓝图 ↔ game 实现（crate/SystemId/阶段/段号/预算/类型名）一致；实现报告数字与代码/实测一致；状态文件（impl_tasks/probes/r1_chapters/volumes）与 git 事实一致；过期宣称/断链/锚点失效 | `audit_blueprint.mjs --strict`、`verify_all.mjs`、交叉检索、git log 对照 |
| **G** | 需求覆盖与可维护性 / UI 可替换 | `GAME_DEV_REQUIREMENTS.md` UI-SCR-01…20 / 功能清单 ↔ 实现/缺口对照是否及时更新；模块是否便于后期大量更新修改（开闭原则、扩展点、配置驱动）；UI 页面/面板通过独立模块与状态契约接入，可维护可替换；新需求/变更的落点清晰 | GAME_DEV_REQUIREMENTS 状态表、UI 模块边界检查、扩展样例 |

> **V2 评估：I-09 五道门控**（2026-12-17 裁决，`synthesis/ideas/I-09-arena-programming/verdict.md`）：可编程竞技场**不进 V1 主线**；P0 离线 spike 不排主线；P1 五道门控（① V0/V1 可玩闭环稳定；② R0 v0.4 发布并明确竞技场类型/命名空间/哈希角色；③ 闭集规则语言与内容沙箱审校；④ 性能配额/确定性回放/共享包哈希通过；⑤ 主进程批准新裁决 + 巡检无 P0）全部满足后才进入 V2 候选（独立 `wb_arena` 只读 `wb_api`）。**A 线巡检职责**：V2 前每次巡检复查竞技场是否被误带入主线 `wb_sim`/`wb_world`（P0 即冻结）；`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL。门控清单全文见 `workspace/state/queue.md`「2026-12-18 V2 评估门控（I-09 可编程竞技场裁决）」；R0 候选见 `CONTRACTS-R0.md` §8.3（`V04-11…V04-16`）；需求条目见 `GAME_DEV_REQUIREMENTS.md` F-192…F-196。

## 2. 节奏（经常进行，不死板）

| 类型 | 触发时机 | 深度/时长 | 产出 |
|---|---|---|---|
| **轻量巡检（Quick）** | 每次合并 / 每波次提交后 | A/B/D/E 抽查 + 门禁实跑；1 个巡检子进程，约 1 轮 | `synthesis/ops/patrols/quick-<date>-<n>.md`（≤1 页）+ 台账登记 |
| **常规巡检（Standard）** | 每 3–5 轮任务，或每完成一批合并后 | A–G 全类；2–3 个巡检子进程并行（代码仓 / 文档仓 / 稳定性专项） | `synthesis/ops/patrols/patrol-<date>-<n>.md`（含 P0/P1/P2 清单） |
| **深度巡检（Deep）** | 里程碑前必做（M1…M9 / I1…I6 节点）；大重构或架构裁决后 | A–G 全类 + 依赖图/模块度量/替换演练/稳定性压力/文档全量审计 | `synthesis/ops/patrols/deep-<milestone>-<date>.md` + 复核记录 |

- 巡检子进程独立于实现/审校子进程；巡检任务登记在 `workspace/state/queue.md`「常设巡检」节。
- **路径约定（2026-12-18 patrol-f r1 补注）**：并行/专线巡检报告可落 `synthesis/qa/patrol-<line>-<round>.md`（首轮 A–G 七线即如此：`arch-layering-u38.md`、`synthesis/qa/patrol-{b,c,d,e,f,g}-*-r1.md`）并在台账登记；`synthesis/ops/patrols/` 保留给 Quick/Standard/Deep 例行报告。台账文件名统一为 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（已建册，H-xx 编号）。
- 巡检人轮值见 §4；每次巡检须写明确切的文件路径/行号/命令输出作为证据，不臆测。

## 3. 闭环流程与门禁规则

1. **检查**：巡检子进程按类别清单逐项核对，记录 PASS / 偏差 / 风险；跑真实门禁与只读命令。
2. **建议**：每条问题给编号 `ARCH-<日期>-<nn>`、类别（A–G）、严重级（P0/P1/P2）、证据、建议修法、影响范围、建议负责模块/任务。
3. **派修复**：主进程按严重级派发给对应实现/文档子进程（P0 立即；P1 本轮/下一批；P2 排期）。
4. **复验**：修复提交后由巡检子进程（或独立复验子进程）复验并记录 `FIXED / WONTFIX / DEFERRED（理由）`。
5. **登记台账**：更新 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（或并入 `synthesis/qa/R2_ISSUES_REGISTRY` 的 ARCH 分区）与 `workspace/state/tasks.csv` / `queue.md`。
6. **硬规则**：**巡检未关闭的 P0/P1 不得进入下一里程碑**（P0 必须为 0；P1 必须 FIXED、WONTFIX（有主进程裁决理由）或 DEFERRED（有明确期限与风险接受））；门槛不满足时主进程推迟里程碑或显式裁决豁免并记录。
7. **频率红线**：任意连续 5 轮没有巡检记录，或任意一次里程碑评审无深度巡检，视为违反 D39，需立即补检。

## 4. 轮值与分工建议（主进程可按 37 槽位调度）

| 轮值角色 | 职责 | 建议人选 |
|---|---|---|
| 架构巡检-A/B 组 | 依赖方向、分层、模块边界、接口 trait/适配层、替换演练 | 熟悉 game crate 结构的独立审校子进程 |
| 稳定性/质量巡检-C/D 组 | 代码规范、重复实现、panic/unwrap/溢出/资源上限/并发/确定性 | 独立审校子进程（只读） |
| 文档/需求巡检-E/F/G 组 | 测试与门禁、R0/蓝图/实现/状态一致性、GAME_DEV_REQUIREMENTS 覆盖与 UI 可替换 | 文档审校子进程 |
| 巡检汇总/复验 | 合并清单、定级、核销 | 主进程指派的巡检负责人 |

- 轮值表（示例，实际以 `queue.md` 登记为准）：Quick 巡检按合并批次轮换 A/B、C/D、E/F/G 三组；Standard 巡检三组并行；Deep 巡检全组 + 主进程裁决。
- **线名对齐**：A=架构分层与依赖方向、B=模块边界与接口可替换性、C=代码质量与规范、D=稳定性与健壮性、E=测试与门禁、F=文档-契约-实现一致性、G=需求覆盖与可维护性/UI 可替换；三组（A/B、C/D、E/F/G）只是调度合并，与 A–G 线一一对应。
- 巡检报告不得改他人正文/代码，只读检查并产出报告与清单；修复由对应实现子进程执行。

## 5. 台账格式（`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` 或合并至 R2_ISSUES_REGISTRY 的 ARCH 区）

| 字段 | 说明 |
|---|---|
| id | `ARCH-YYYYMMDD-nn` |
| date | 发现日期 |
| patrol | 所属巡检报告路径（quick/standard/deep） |
| category | A 分层依赖 / B 边界接口 / C 代码质量 / D 稳定性 / E 测试门禁 / F 文档契约实现一致 / G 需求覆盖与可维护性 |
| severity | P0 / P1 / P2 |
| scope | 文件:行号 / crate / 文档章节 / 契约条目 |
| finding | 问题描述与证据（命令输出/摘录） |
| suggestion | 建议修法 |
| owner | 修复任务/子进程 id |
| status | OPEN / FIXING / FIXED / WONTFIX / DEFERRED / NEEDS-MASTER |
| recheck | 复验人/日期/结果 |

## 6. 首次巡检基线（建议下一批立即执行）

- Quick：合并后门禁实跑（fmt/clippy/test/deps/unsafe）+ A/B/D 抽查（wb_save 自建 HashCadence/StateHash、wb_world::hash 自写 blake3 等待切换项，见 M-14）。
- Deep（M1 前）：A–G 全量，重点：依赖图与循环依赖、接口/适配层缺失面（渲染/音频/LLM/存档/Mod/UI）、库内 unwrap/panic 与溢出、测试门禁真实性、R0 v0.3.2 与实现一致性、UI-SCR-01…20 缺口对照。

## 7. 巡检分诊（U42/D42 敏捷迭代协议，2026-12-18 追加）

> 依据：U42/D42——避免细节牛角尖阻塞可玩节拍；巡检发现必须分诊为「阻塞可玩」或「非阻塞」。

| 分诊 | 判定 | 处置 | 是否阻塞合入/里程碑 |
|---|---|---|---|
| **阻塞可玩（当轮修）** | 直接影响 V0 真可玩闭环（新游戏→生成世界→看到画面→时间流动→生物活动→玩家干预→存读档→连续游玩）、导致门禁红/崩溃/数据损坏、或违反硬红线（unsafe/破坏确定性/公共 API panic） | 当轮派修（P0 优先），修复+复验后关闭 | **是**（P0 必须清零；关键 P1 当轮修） |
| **非阻塞（入 hardening backlog）** | 不阻塞当前可玩闭环的 P1/P2（如代码风格统一、pub 面收窄、拆分大文件、文档措辞、性能长尾、可维护性改进） | 登记入 backlog/台账（标注 `[D42 非阻塞]` + 可玩影响 + 建议批次），按 3–5 轮/里程碑前后批量处理 | **否**（不得以此为借口阻塞可玩节拍；但必须有账、有 owner、有复检点） |

- 巡检报告每条问题须给出 `triage: 阻塞可玩 | 非阻塞` 字段；P0 默认「阻塞可玩」，P1/P2 由巡检人按上表判定并注明理由。
- **硬边界**：认证「阻塞可玩 → 当轮修」不得借 MVP 名义跳过测试/门禁/接入主循环（D40 严禁 demo 拼接；D38 分层不可破坏）；技术债必须显式记账（backlog/台账 `[MVP 简化]`），不得隐性遗留。
- 里程碑门禁仍按 §3 第 6 条：未关闭 P0（及被判为阻塞可玩的 P1）不得进入下一里程碑；非阻塞项可带账进入下一里程碑但须在台账中可见。
- 台账：`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-01… 逐条 P0/P1 转派与关闭状态，含 `triage` 列）。
