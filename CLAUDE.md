# CLAUDE.md — 主进程总纲（每次会话/压缩后必读）

> 本文件是本工程**主进程的持久最高指引**，与 `AGENTS.md` 同步维护。任何会话恢复、上下文压缩后，先读本文件、`workspace/state/directives.csv`、`workspace/state/tasks.csv`、`synthesis/blueprint/SHARED_CONTEXT.md`、`workspace/state/queue.md`，即可无损接续。最后更新：2026-12-21。

## 一、项目终极目标

1. 对 43 个开源世界模拟/上帝模拟/殖民地模拟/CA/人工生命/世界生成/社会模拟/LLM/逆向 Mod 目标（`所有需调查的目标.txt`，清单见 `workspace/manifest.json`）做集群式深度源码调研 → 20 个专题聚合 → 冲突裁决 → 7 分册 → 总纲《架构与经验大全》。
2. 以用户提供的草案文件夹 `从零开始的全新worldbox文档大全（也是最初的草案）/`（已从 `E:/worldbox/docs/blueprint-2d/` 复制 19 份 v0 蓝图作基底）为基础，多轮融合几十个项目经验与扩展调研/原型实测，把它改造成**只差填代码的实现级蓝图集**：技术栈确定（暂定 Rust 模拟内核 + Bevy 视图层，待融合裁决）、每个模块有数据结构/算法/伪代码/参数表/测试与 demo 验证、覆盖数百种生物×数万条规则、地形/天气/灾害/神话生物/人类演化、美术像素动画规格达到一流像素游戏（星之海/WorldBox ProMax 级）观感与验收指标。
3. 设立 IDEAS LAB（`synthesis/ideas/`）：I-01 可编程生物行为脚本 API/编程对抗范式、I-02 极小快速决策模型、I-03 完备内容 API 体系 —— 探索 → 实验 → 正反辩论 → 主进程裁决 → 回填蓝图。
4. 全程验证驱动：大量测试/实验/审校子进程、多轮迭代；追求“合理最优”而非处处最好，不为小部件牺牲整体。

## 二、用户全部指示（原话存档：`用户全部指令记录.md`；结构化摘要：`workspace/state/directives.csv`）

- D01 强制接入 `write-notes-like-deepseek` Skill；主进程独占管理 `.agents/notes/`；每次更新后运行 verify 门禁。
- D02 主进程严禁亲自读 `repos/` 源码与把万字报告全文塞入上下文；只做：维护 manifest/notes、调度监控子进程（只收回执）、审查/裁决/融合。
- D03 拉取与调研阶段并发保持 20–32（尽量 32 满载）；平台硬上限 32 个并发子智能体。（历史口径；现行并发见 D50：最多 40 子进程、在飞 30+）
- D04 严格目录隔离：`repos/<id>` 只读、`reports/<id>` 独占写、`web_refs/<id>`、`synthesis/`；禁止越界。
- D05 **不要向用户问任何问题**，主进程全权决定，联网/讨论/子进程解决。
- D06 **深度要求**：精读核心文件全文不设上限（tier-1 ≥20 文件等）；产物含 REPORT(0–15 章含架构自测十问)/SUMMARY/READING_LOG/ESSENCE/APPENDIX/notes(Skill Agent Notes + verify)/EXTRA_INDEX；随后追加“终极深度标准（§7）”。
- D07 **用 Skill 更详实记录**：子进程用 `write-notes-like-deepseek` 写 Agent Notes 并跑 `verify-agent-note-tree.ts` / `verify-agent-note-format.ts`（`AGENT_NOTE_ROOT=` 各自沙盒）。
- D08 **不要给子进程输出设过多上限**：材料多就多写，不限文档数/笔记数/精华条数，唯一简短的是 `SUMMARY.md` 与回执。
- D09 **不要有大量进程空闲**：32 槽位常满（除非真的没任务）；任务完成吸收后立刻分配新任务；不为分配而分配，做好规划。
- D10 **蓝图融合工程**：调研完成后，以草案文件夹为基底，大量子进程分波次把几十个项目经验逐节融合、逐行可改、多轮迭代审校；验证算法/伪代码/demo；覆盖数百种生物与数万条规则；美术像素动画调研（星之海等）。
- D11 **超越 43 目标清单**：无限制联网搜集学习成熟项目（渲染/动画/性能/生物智能/引擎配件/素材工具），必要时基于成熟实现自制引擎配件；搭建基础件/原型验证；质量验收很高（美术/动画/底层逻辑/性能）。
- D12 **大量测试、实验、审校子进程，多轮迭代找错**；“合理最优”/Pareto，整体优先，局限必然存在，不钻牛角尖；**允许安装必要环境**（Rust 等已装 `E:\rust\cargo\bin`，C 盘满勿写 C 盘），空间不是问题。
- D13 **主进程永远统筹规划**，避免走错方向；**同步子进程之间信息**（`SHARED_CONTEXT.md` + `INBOX.md`）。
- D14 **GitHub 备份**：远程 `https://github.com/inliver233/new-worldbox-blue.git`（main 分支已推、tag `milestone-research-v1`）；脚本 `workspace/scripts/push_github.sh` 从环境变量 `GH_TOKEN` 读 token（**绝不写入任何文件/.git/config/日志**）；每波次提交推送，里程碑打 tag；子进程不碰 git。token 已在对话出现，提醒用户择机轮换。
- D15 **工具协同**：git / GitHub / skills 目录（`.agents/skills/`）/ 子进程 / CSV 状态表，全部为同一目标服务。
- D16 **把要求牢牢写入 CLAUDE.md / AGENTS.md / skills 文档 / CSV**，确保压缩对话后不变形（即本文件 + `AGENTS.md` + `workspace/state/*.csv`）。

- D20 子进程/主进程对**自己创建的误放目录、空目录、临时构建产物、原型中间文件、可再生成缓存**可直接清理删除，不再询问用户（用户原话 U20）；只删本工程可再生成路径，精确路径/相对路径，禁删 `repos/`、原始草案、`.git`、`.secrets/`、用户个人目录；拿不准就跳过并记录。
- D21 32 槽位持续满载：调查/设计完成后转入大量编码实现、测试、审查、修改已有实现；不能并发时做资料/素材搜集、预研、原型、门禁维护；任务完成即补位。主进程只做规划/管理/分配/统筹/裁决，各种活交给子进程（用户原话 U21）。
- D22 双仓备份与 git/GitHub 能力最大化：docs→new-worldbox-blue main、game→new-worldbox-game main 每波次/里程碑推送+tag；worktree 分支可推远端；主进程管合并/评审/CI/tag/清理；善用分支、worktree、PR、CI、tag 做并行试验与大量测试（用户原话 U22）。
- D23 资源分配向代码实现倾斜：32 槽位优先供给 game 仓库编码/测试/基准/审校/合并（I1–I6 并行 worktree），文档只保留 R1 收口（00/26/27）与 R2 必改/必要审校/台账；不向用户提问、自行安全解决；保质保量平衡效率（用户原话 U23）。
- D24 观感/缩放：不以限制单体占屏面积换观感；靠足够大的地图（1024² 默认、2048² 正式、可评估 4096²）+ 丝滑缩放（连续缩放/锚点保持/像素完美切换规则）+ 内容密度（用户原话 U24）。
- D25 按阶段动态配比（示例不写死）：前期开发阶段 代码实现 : 文档/审核/调查/review/讨论 ≈ 5:3，质量审核（独立审校/回归/基准/反例测试）不能少；随阶段推进逐步降低编码新增占比、提高调查/分析/Review/Bug 修复占比；主进程每轮补位按当前阶段灵活调配（用户原话 U25）。
- D26 质量红线：配比/分工调整不得降低质量要求；高效=高质量+高资源利用率+好统筹；美术/性能/生态/逻辑/代码/架构/可拓展性/游戏性等各维都不可缺少，每维都要有实现/原型/验收+独立审校闭环（用户原话 U26）。
- D27 多尺度/连续缩放愿景（M-11）：地图足够大可不断放大（像素级→小地图→大地图→区域/大陆/星球/宇宙尺度）；无损丝滑放大、多尺度 LOD/流式、不可见点用宏观积分/事件预约/确定性程序化记账计算、守恒与观察一致、性能与表现平衡；联网调研算法并落到 R3/实现（用户原话 U27）。
- D28 常设 IDEAS LAB（天马行空实验室）支线：专设子进程做奇思妙想+复杂调查（exploration）→ 正反辩论（debate）→ 裁决（verdict：采纳/部分/延后/驳回）→ 原型验证 → 回填；与主线并行、可驳回；槽位不空闲、高效敏捷高质量（用户原话 U28）。
- D29 槽位纪律：32 槽位常态用满、最多留 2–3 备用；完成即吸收结果并立刻补位新任务，不拖着等待；时间/效率/质量拉满（用户原话 U29）。
- D30 主进程自行决定一切，不向用户提问/确认；`.claude/settings.local.json` 已设 bypassPermissions+allow；子进程禁用关键路径通配符 rm（精确相对路径/node fs.rmSync/移隔离区）。
- D31 子进程并发上限尝试由 32 提到 48（user settings.json 与项目 settings.local.json env：CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS/CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS=48；生效可能需新会话/重启，平台若仍截断以实际为准）。
- D32–D47（2026-12-18）详见 §九 实现期条目（并发/主进程职能/双仓推送/需求总账/质量四维/巡检/可玩性铁律/敏捷可玩/冻结/分层依赖/R0 v0.4/单一真源/V0 集成接线）。
- D48（2026-12-21，主进程裁决）**V1 范围裁决**：采纳 `synthesis/blueprint/V1_SCOPE_PLAN.md` 推荐 A——D-V1-01…08 全部采纳（V1a/V1b 门控；V1-P01…P14 14 条出口；神力 V1a ≥20 项→V1b 41+10 全谱；守 40 T0+26 生境、content-batch2 维持冻结；Ideas P1 统一 V1 后 + I-05 B-lite 提前通道；只承诺 zh-CN/en 双语；音频取 V1-P10 口径 ≥4 曲+≥40 SFX；只承诺 Windows 离线单包）；V1 执行一律在 V0/M9 关闭后（D43）。
- D49（2026-12-21，主进程裁决）**wb_app 默认 feature 为空**：bevy 仅可选 feature `bevy_view`（LAY-DEP-03 门禁保持 P0 不变，不放宽门禁）；可玩桌面构建用 `cargo build -p wb_app --release --features bevy_view`（脚本 `scripts/build_playable.sh`）。
- D50（2026-12-21，用户消息）**并发口径（现行）**：最多 40 个子进程、在飞保持 30+；项目 `.claude/settings.local.json` 并发 env 已 37→40（全局 `settings.json` 不改；取代 D41 的 34）；大量并行分配任务、提高效率，可继续提高并发。
- D51（2026-12-21，用户消息 U43）**子进程授权最大化**：主进程完整读用户原话文档；对子进程不设过多限制，给子进程很大的权利/自主权（可有一些主进程没有的权限/自由度）以保好质量；主进程把握质量、管理大量子进程、提效同时严苛质量与优秀游戏品质。规则见 `synthesis/ops/SUBAGENT_CHARTER.md`。
## 三、硬性工程约定

- 工作根：`E:\新worldbox项目调查\参考项目`（git 仓库，分支 `main`）。账号本地 `user.name=Master Orchestrator`。
- 环境：Rust 1.100.1 在 `E:\rust\cargo\bin`（`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target'`）；Node v24 / Python 3.14 / Go 1.22 / .NET 7。代理：`http://127.0.0.1:7892`（`https_proxy`/`http_proxy`）。C 盘勿写（易满）。磁盘：E 约 50+ GB 剩余。
- 校验门禁：`npm run verify-notes`（notes 树/格式/归档）；`node workspace/scripts/audit_reports.mjs`、`node workspace/scripts/audit_deep.mjs`；笔记/专题/分册自验命令见各任务书。
- 状态文件：`workspace/manifest.json`（43 目标）、`workspace/state/{themes.json, probes.json, ideas.json, blueprint.json, ext_sources.json, queue.md}`、`workspace/state/directives.csv`、`workspace/state/tasks.csv`、`workspace/logs/state_events.jsonl`。
- 任务书模板：`workspace/templates/{AGENT_BRIEF_PROJECT, AGENT_BRIEF_WEB, AGENT_BRIEF_THEME, AGENT_BRIEF_VOLUME, REPORT_TEMPLATE, SUMMARY_TEMPLATE, REVIEW_CHECKLIST}.md`。
- 字典/知识：`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_PRESCAN.md`、`synthesis/MASTER_OUTLINE.md`、`synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/blueprint/INBOX.md`。

## 四、目录地图

```text
所有需调查的目标.txt / 输入要求.txt    原始输入（只读）
.agents/notes/                       决策库（仅主进程写；implemented/rejected/proposed × 6 class）
.agents/skills/write-notes-like-deepseek/   Skill 副本（已入 git）
workspace/manifest.json, scripts/, templates/, state/, logs/
repos/<id>/ (37 仓+wiki, 5.1GB, 不入 git)  web_refs/<id>/ (网页快照+ext-*, 不入 git)
reports/<id>/                        REPORT/SUMMARY/READING_LOG/ESSENCE/APPENDIX/EXTRA_INDEX/notes/parts/DEEP_DIVE_*
synthesis/themes/NN-*.md + notes/ + EXTRA_INDEX.md   20 专题
synthesis/volumes/NN-*.md            7 分册
synthesis/blueprint/*.md             基线审查/各蓝图研究/ext 调研/prototype 结果/INBOX/SHARED_CONTEXT
synthesis/ideas/                     IDEAS LAB
synthesis/MASTER_ARCHITECTURE_BIBLE.md, CONFLICT_ADJUDICATION.md
prototype/sim-core/                  Rust 微基准原型（prototype/render-demo 后续）
从零开始的全新worldbox文档大全（也是最初的草案）/  19 份 v0 蓝图（最终融合目标）
```

## 五、当前进度快照（2026-12-21 恢复会话更新；详见 `workspace/state/queue.md` 恢复基线与 `synthesis/blueprint/SHARED_CONTEXT.md` §17）

- **阶段**：调研/蓝图/契约阶段已收口（43/43 主目标 researched；20 专题、7 分册、R0 v0.3.2 权威、GAME_DEV_REQUIREMENTS 总账在维护）；当前处于 **V0 垂直切片冲刺（M9）**，全部资源优先服务 V0 真可玩闭环（D40/D43）。
- **game 仓 main**：以 `git -C E:/新worldbox项目调查/game log --oneline -1 main` 为准（main 高速推进，本快照写时 **`e8ee520`** `merge(sim): V0-T5 fauna save view + V0-T6a PowerRuntime borrow integration (feat/v0-integ-t56)`；此前 `968c43b` D49 agent note、`785dd4d` 合入 `fix/bevy-default-gate` D49、`9dc0e00` 合入 `feat/i6-evo-observatory-p0`）。docs 仓 main 写前 `cb93664`（state steward 已提交 D48–D50/恢复基线；本轮 D48–D51/U43/U44/宪章/AGENTS 同步改动待提交推送）。
- **V0 验收实测（`verify_v0 --skip-cargo`，最保守实测口径）**：V0-P01…P18 **已满足 0 / 部分 14 / 未满足 3（P05、P08、P15）/ 未运行 1（P14）**；U40 八步闭环端到端 **0/8**；`verify_v0` overall=FAIL（E 截图基线 0 张、F `--soak` 缺/longrun p99 超预算）。**V0 尚不可玩**。
- **关键缺口**：`wb_app` 仍用自造 `wb_app::session::GameSession`（未消费 `SimSession`/ContentBundle/FaunaSystem/PowerRuntime/SimChronicle/WbsvCodec）；T2–T7 集成接线未合；神力空转、存档回放式、中文只探测不绘制；`wb_headless` 缺 `gen`/`validate-content` 子命令。
- **在飞分支概览（2026-12-21 写时观测：`git branch --no-merged main` 41 条；worktree ~55 个）**：集成链 `feat/v0-integ-t2`、`feat/v0-T8d-app-bridge`（=`feat/v0-app-three`）、`feat/v0-T7-real-scenario`（`feat/v0-integ-t56` 已合 `e8ee520`）；T 系列 `feat/v0-T2-session-save`、`T3-content-bootstrap-driver`、`T4-chronicle-producers`、`T5-fauna-save-view`、`T6a-powerruntime-borrow`、`T7-port`、`v0-08-slice-run`、`v0-10b-assets-bind`、`v0-14-input-script`、`v0-16-verify-scaffold`；修复/加固 `fix/hardening-r3`、`fix/life-births`、`fix/life-names`、`fix/content-balance-v0`、`fix/perf-spike`、`feat/app-soak`、`feat/cjk-font-render`、`feat/onboarding-v0-min`；巡检 `patrol-r4-a`、`patrol-r4-cd`；其余见 `queue.md`。
- **并发口径（D50 现行）**：最多 40 子进程、在飞 30+（项目 settings env 已 37→40；取代 D41 的 34）；主进程只做规划/分配/裁决/确认（D33），子进程按 `synthesis/ops/SUBAGENT_CHARTER.md`（D51）自主执行；活跃角色：思考/规划、实现（Builder）、审校（Reviewer/巡检）、文档/状态（State steward）、合并（Merge runner）、试玩（Cold Playtester）、IDEAS LAB 探索/辩论。
- **下一步（按序）**：V0 真可玩闭环（T2–T7 集成接线合入 → 真实截图基线/`--soak`/longrun → `verify_v0` PASS）→ M9 内测 → V0b 走查 → V1（D48 口径，V0/M9 关闭后启动）。

## 六、每次通知到达时的标准动作

1. 用 `mark.mjs` / probes.json / themes.json 更新状态；运行 `audit_deep.mjs --update`（可选）。
2. 从 `queue.md` 取下一任务派发补位（D50：在飞保持 30+、上限 40 子进程）；派发后登记 agentId。
3. `git add -A && git commit`（简短英文/中文 message + Co-Authored-By）；阶段里程碑用 `GH_TOKEN=... bash workspace/scripts/push_github.sh` 推送并打 tag。
4. 定期（每若干完成）读 `synthesis/blueprint/INBOX.md` 末 50 行，裁决跨领域问题并更新 `SHARED_CONTEXT.md`、`iteration-log.md`。
5. 不向用户提问；自主决定并记录理由。

## 七、实现阶段（2026-12-17 用户指示加入）

- 当调查/分析/架构设计基本完成（20/20 专题完成、分册/R0 契约推进中），在 `E:\新worldbox项目调查\game`（独立 git 仓库，主进程管理提交/推送至 `new-worldbox-blue` 的 `game` 分支）开始“慢慢一点点”实现：子进程负责实现 → 测试 → 审校子进程 review → 主进程合并/提交/推送，按里程碑 I0–I6 推进（见 `synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md`、`workspace/state/impl_tasks.csv`）。
- 实现纪律：先脚手架（I0）→ 内核基础件（I1 wb_core/wb_world）→ 内容（I2 wb_data）→ 模拟/AI/寻路（I3）→ 存档/回放/无头（I4）→ 渲染/视图（I5）→ 内容与玩法闭环（I6）；每步 `cargo fmt --check`、`clippy -D warnings`、`cargo test`、基准；`#![forbid(unsafe_code)]`；确定性 L1 门禁；数字口径引用 `PERF_BUDGET.md`/`evidence-ledger.md` 并带状态戳；I-01 裁决为 B（数据 DSL，不建 wb_script）。
- 调研/蓝图融合（专题审校、R0、R1–R5、Ideas Lab I-02/I-03、扩展调研）与实现阶段并行推进，在飞保持 30+（D50 上限 40）。

## 八、代码实现与文档的 Git/Worktree 协作（2026-12-17 用户指示）
- 文档（参考项目 repo → main 分支）与实现代码（`E:/新worldbox项目调查/game` repo → `game` 分支）分开管理；实现子进程在 `E:/新worldbox项目调查/game-worktrees/<task-id>`（`feat/<task-id>` 分支）隔离工作；主进程派发 worktree → 子进程实现+自测 → 独立审校子进程 → 主进程合并/推送/tag → 清理 worktree。
- Token 保存：`E:/新worldbox项目调查/.secrets/gh_token.txt`（仓库外）+ 用户环境变量 GH_TOKEN（setx）；推送前 `export GH_TOKEN=$(cat ...)`；永不写入仓库/日志/.git/config。
- 截图与功能测试：`wb_app --screenshot` 输出 PNG 到 `game/tests/screenshots/`、`wb_headless --scenario` 输出 JSON 指标；纳入合并门禁。
- 详见 `synthesis/blueprint/COLLAB_WORKFLOW.md`。

## 九、实现代码使用独立 GitHub 仓库（2026-12-17 追加）

- 游戏实现仓库：本地 `E:/新worldbox项目调查/game` ↔ GitHub 私有仓库 `https://github.com/inliver233/new-worldbox-game.git`（origin 已设；主进程用 `workspace/scripts/push_game_github.sh` 推送，token 从 `.secrets/gh_token.txt` 读取）；与文档仓库 `new-worldbox-blue` 完全分离。
- 文档仓库：参考项目 ↔ `https://github.com/inliver233/new-worldbox-blue.git`（main）。
- D32 并发上限 64、在飞常态 ≥48（已由 D34 取代上限）；ListAgents 核对后批量派发，覆盖编码/测试/审校/调查/IDEAS/文档/扩展。
- **D33（U33）主进程职能边界**：主进程只做规划 / 分配 / 裁决 / 确认；合并、门禁、状态文件维护、清理、检查审核、文档收尾等一切杂活全部交子进程执行（如 state steward、merge runner），主进程只确认结果。
- **D34（U34，~~现行~~ → 已被 D50 取代）进程上限**：总进程上限 38（含主进程）= 子进程最多 **37**；`C:/Users/inliver/.claude/settings.json` 与项目 `.claude/settings.local.json` 的 `env.CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` / `CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` = **37**。主进程按 37 槽位调度，优先保留编码 / 审校 / 合并等关键任务，关闭不必要的子进程、减少非必要支线；D29/D32「在飞 ≥48」指标作废。
- **D35（U35）双仓 token 推送**：文档仓 `new-worldbox-blue`（main）与游戏仓 `new-worldbox-game`（main）每个批次 / 合并后都要用 token 推送（`workspace/scripts/push_github.sh` / `push_game_github.sh`）；token 仅从 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读入进程环境变量，不落盘 / 不入库 / 不打印 / 不写 `.git/config` 或日志；推送后记录 hash 与结果。
- **D36（U36）完整游戏开发需求总账**：开发需求（功能 / 页面 / UI / 画面 / 美术 / 音频 / 玩法循环）必须持续对照 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（UI-SCR-01…20、功能清单、美术/音频/玩法、实现对照、缺口派发优先级）；每轮状态同步更新需求状态并派发缺口任务，不得只推进内核而遗忘完整游戏功能与页面/UI/画面要求。
- **D37（U37）目的导向**：一切模块 / 调研 / 审校 / IDEAS 都服务于**最终做成一个完整、好玩、高质量的游戏**；学习开源项目只是手段。每轮规划必须对照 `GAME_DEV_REQUIREMENTS.md` 与 V0–V4 里程碑检查整体需求是否有遗漏或偏离。
- **D38（U38）质量四维并重**：游戏性要好、画面要好、代码规范/质量/拓展性要好；结构清晰、模块设计与分层结构合理，便于后期大量更新修改、UI 模块与接口维护、方便替换更新。架构审计与分层契约纳入每轮 review 门禁；要求模块边界 / 接口 trait / 适配层 / 内容与表现解耦；写入 `GAME_DEV_REQUIREMENTS.md` NFR 与 ARCH 章节并在实现 review 检查。
- **D39（U39）常设架构/健康度巡检**：单独分配审校子进程，周期性严格检查整个项目的架构/框架/分层/模块/可维护性/整体稳定性（文档蓝图 + 游戏代码双仓）；检查→建议→修改→复验闭环，经常进行。维度、节奏、轮值与台账见 `synthesis/ops/ARCH_HEALTH_PATROL.md`；未关闭 P0/P1 不得进入下一里程碑。
- **D40（U40）可玩性铁律**：游戏必须**真正可玩**——像 RimWorld / Rain World / WorldBox / Dwarf Fortress 那样完整统一的整体游戏，严禁技术 demo / 测试大拼接；画面要求高；做好各层分离，任一局部被审出问题可快速敏捷替换修改。真可玩判定：新游戏→生成世界→看到画面→时间流动→生物活动→玩家干预→存读档→连续游玩循环；每个合并必须服务于整体可玩闭环，不以 demo 数量充当进度（详见 `GAME_DEV_REQUIREMENTS.md` D40 小节与 `queue.md` V0 垂直切片任务）。
- **D41（U41，~~现行使用口径~~ → 已被 D50 取代）**：主进程自设并发上限 37 → **34 子进程**（只约束主进程派发/使用的数量，**不改** `settings.json` / `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` 设置）；在飞任务自然完成，不再按 37 补满，后续按 34 槽位调度，优先保留编码 / 审校 / 合并 / 巡检等关键任务。
- **D42（U42）敏捷可玩优先**：以「尽快拿到可玩版本」为节拍组织迭代；MVP/最小实现优先、时间盒、避免细节牛角尖与完美主义卡死；**不降低质量与目标**（靠分层/可替换/技术债记账/后续加固保障）；允许派联网调研子进程学习游戏开发方法论指导规划。规则见 `workspace/state/queue.md`「敏捷迭代协议（D42）」与 `GAME_DEV_REQUIREMENTS.md` §8.6；巡检分诊为「阻塞可玩（当轮修）/非阻塞（入 backlog）」。
- **D43（MVP_SCOPE_TRIAGE 裁决）**：V0 前冻结 24 条 CUT/冻结项与非 V0 新派，集中 V0 垂直切片（MVP-V0 174 / V1 142 / V2 32 / CUT 24；Iter-0…Iter-5；在飞收尾分支照常合入后入 backlog/V1）。FHE-R07→M9 必测 ONB-01…08/11/12 子集（ONB-09/10/全量英文/无障碍归 V0b→V1）；FHE-R14→toast 同屏 3（5 归 V1）；V0_PLAYABLE_SLICE §7.1→龙版 first-accident/first-year/12 神力/dragon 移 M9 收尾→M10 早期；M9 前 3 人内测、V0b 前 5 人走查（闭合 G-8）。写于 `GAME_DEV_REQUIREMENTS.md` §0/§8.7、`queue.md`「D42 冻结与优先级」。
- **D44（依赖白名单/分层裁决）**：批准 `wb_app`（L4 表现层）依赖下层 L0–L3 crates：`wb_world`/`wb_sim`/`wb_save`/`wb_data`/`wb_path`/`wb_api`/`wb_core`/`wb_render`/`wb_headless`（用于 `i5-first-screen` 真实会话/生成/存档接线）；**L4 可依赖下层、下层不得反向依赖 L4**（`wb_headless→wb_app` 仍禁止；`wb_render`/`wb_audio` 等表现层内部依赖规则保持）；旧 R0 CRATE-13/CI 白名单禁止边应更新（`wb_app→wb_world` 合法）。见 `CONTRACTS-R0.md` §8.5、`GAME_DEV_REQUIREMENTS.md` NFR-05/06。
- **D45（R0 v0.4 草案裁决）**：采纳 `synthesis/qa/master-rulings-r0-v04.md`（C-01…C-24 / Q-01…Q-20 全部建议）；总则：`PowerHandler` = `preview`+`resolve`+`apply(&mut dyn PowerHost)` 同源（`V04-40` 标 superseded）、`WB_API_VERSION` 保持 1 + `[CONTRACT-CHANGE]`；`wb_net` `TimeCtrl` 允许登记偏差；v0.4 发布在 V0 垂直切片合并稳定后由专门任务执行（当前仍 v0.3.2 权威）。派生任务 `arch-p0-types-unify`/`gen-history-slot16`/`water-flag-unify`/`doc-r0-v04-publish`/docs 同步项登记 `queue.md`「V0 后/V1 待派」。
- **D46（单一真源：UI/字体）**：UI 图标/九宫格/光标/令牌以 `assets/ui/atlas_ui.*` 为唯一权威；`assets/art` icons 仅世界/物种/物品并加 `art_` 前缀；字体以 `assets/fonts/` 为唯一真源，art 位图字体 deprecated；回退链 Fusion Pixel → Noto 子集 → bitmap8。
- **D47（V0 集成接线计划）**：采纳 `synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`——T1–T9 波次；主进程裁决 V0 集成期按计划 W1–W9 推进；接受 `WB_API_VERSION=2` 并记入 v0.4 注记。
- **D48（V1 范围裁决，2026-12-21）**：`V1_SCOPE_PLAN` 裁决 D-V1-01…08 全部采纳推荐 A（V1a/V1b 门控；V1-P01…P14 14 条出口；神力 V1a ≥20 项→V1b 41+10 全谱；守 40 T0+26 生境、content-batch2 维持冻结；Ideas P1 统一 V1 后 + I-05 B-lite 提前通道；只承诺 zh-CN/en 双语；音频取 V1-P10 口径 ≥4 曲+≥40 SFX；只承诺 Windows 离线单包）；V1 执行一律在 V0/M9 关闭后（D43）。
- **D49（bevy 默认关，2026-12-21）**：`wb_app` default features 必须为空，bevy 仅可选 feature `bevy_view`；LAY-DEP-03 门禁保持 P0 不变、不放宽；可玩桌面构建 `cargo build -p wb_app --release --features bevy_view`（`scripts/build_playable.sh`）。
- **D50（并发口径，2026-12-21，现行）**：最多 **40** 个子进程、在飞保持 **30+**；项目 `.claude/settings.local.json` 并发 env 已 37→40（全局 `settings.json` 不改）；取代 D41 的 34；大量并行分配任务、提高效率，可继续提高并发。
- **D51（子进程授权最大化，2026-12-21，U43）**：主进程只给目标、边界与验收标准；子进程在任务范围内拥有完整自主权（方案/架构细节、联网学习、E 盘装依赖、用全部 skills、自有 worktree/分支提交并推送分支备份、清理自有临时物、追加 INBOX、回执直给结论与风险）；质量红线由主进程与独立审校把关。**子进程开工前必读 `synthesis/ops/SUBAGENT_CHARTER.md`**（权利/义务/任务书模板/接口），并用 `write-notes-like-deepseek` Skill 写 Agent Note。

