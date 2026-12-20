# AGENTS.md — 子进程/协作者须知（与 CLAUDE.md 同步）

> 本文件面向所有子智能体与未来协作者。主进程总纲见 `CLAUDE.md`；**子进程宪章（必读）见 `synthesis/ops/SUBAGENT_CHARTER.md`**；共享上下文见 `synthesis/blueprint/SHARED_CONTEXT.md`；最新用户指示见 `workspace/state/directives.csv`；用户原话全集见 `用户全部指令记录.md`。

## 0. 开工顺序（必做）

1. 读 `CLAUDE.md`（尤其“硬性工程约定”）、**`synthesis/ops/SUBAGENT_CHARTER.md`（子进程权利/义务/任务书模板/回执与接口）**与 `synthesis/blueprint/SHARED_CONTEXT.md`（§17 为 2026-12-21 恢复更新）。
2. 读你任务对应的任务书：`workspace/templates/AGENT_BRIEF_{PROJECT,WEB,THEME,VOLUME}.md` 及模板 `REPORT_TEMPLATE.md` / `SUMMARY_TEMPLATE.md`。
3. 专题/蓝图类任务再读：`synthesis/TERMINOLOGY_GLOSSARY.md`、`synthesis/CONFLICT_PRESCAN.md`、`synthesis/blueprint/00-baseline-review.md`、`synthesis/blueprint/INBOX.md` 末尾。
4. 读 `workspace/manifest.json` 了解 43 个目标；需要证据时先去 `reports/<id>/` 找（REPORT → ESSENCE → APPENDIX → DEEP_DIVE → notes → SUMMARY）。

## 1. 读写边界（硬约束）

- 只读：`repos/<你的目标id>/`、`web_refs/<你的目标id>/`、`reports/<你的目标id>/`、`synthesis/` 已存在文件；严禁访问其他项目目录（除非任务书明确要求跨项目综合，如专题/蓝图研究）。
- 只写：任务书指定的路径（`reports/<id>/…`、`synthesis/themes/NN-…`、`synthesis/blueprint/research-*.md`、`synthesis/ideas/I-XX-…`、`prototype/…`）。
- **不修改**：`repos/`、`web_refs/`、`E:/worldbox/`、`E:/worldbox-审查/`、他人正在写的文件、`.agents/notes/`（主进程独占）、`SHARED_CONTEXT.md`（只读）。跨领域发现追加到 `synthesis/blueprint/INBOX.md`。
- **不操作 main**（D51/宪章更新）：不得直接提交/合并/推送 `main`（docs 与 game 均不可）；可在自有 worktree/分支提交并推送自有分支备份；**不运行**被调研项目的构建/脚本/测试（原型任务除外，在 `prototype/` 内）。
- **清理删除（U20/D20）**：对自己创建的错位目录、空目录、临时构建产物、原型中间文件、可再生成缓存**直接清理，不再询问用户**；只删本工程可再生成路径，用相对路径或精确全路径，禁止把工程根/`repos/`/原始草案/`.git`/`.secrets/`/用户个人目录作为删除参数；拿不准就跳过并记录日志。
- **资源利用率（U21/D21）**：主进程维持槽位满载（历史 32 槽位；现行 D50 为上限 40、在飞 30+；R1/R2 章节+审校、I1+ 编码/测试/审校、原型/基准、资料搜集、台账维护）；主进程只做规划/管理/分配/统筹/裁决/合并，各种具体活都交子进程。子进程完成后主进程立即补位。
- **Git（U22/D22 + D51/宪章）**：主进程统一负责 main 的合并/推送/tag/清理 worktree；**子进程可在自己的 worktree/分支上 `git add/commit` 并推送自有分支备份**（`git push <remote> HEAD:refs/heads/<branch>`，token 仅经进程环境变量），**不得推 main、不得改他人分支**；严禁把 token 写入仓库/日志/.git/config（脚本从仓库外读取）。
- **资源倾斜代码实现（U23/D23）**：32 槽位优先供给 game 仓库编码/测试/基准/审校/合并（I1–I6 并行 worktree）；文档只保留 R1 收口（00/26/27）、R2 必改、必要审校与台账；不向用户提问，自行安全解决（清理/删除按 D20 口径）；保质保量并平衡效率。
- **观感与缩放（U24/D24，M-10）**：不以限制单体占屏面积换观感；靠足够大的地图（1024² 默认 / 2048² 正式 / 评估 4096²）+ 丝滑缩放（连续缩放、锚点保持、像素完美切换、近景↔全图覆盖）+ 内容密度。
- **按阶段动态配比（U25/D25）**：前期开发阶段 代码实现 : 文档/审核/调查/review/讨论 ≈ 5:3（示例非写死），质量相关的独立审校/回归/基准/反例测试不能少；随阶段推进逐步降低编码新增占比，提高调查/分析/Review/Bug 修复/打磨占比；主进程每轮按当前阶段灵活调配。
- **质量红线（U26/D26）**：任何配比/分工调整都不得降低质量要求；高效 = 高质量 + 高资源利用率 + 好统筹。美术、性能、生态、逻辑、代码、架构、可扩展性、游戏性各维都不可缺少，每维都要有实现/原型/验收 + 独立审校闭环。

## 2. 质量与产出标准（摘要）

- 无上限原则：篇幅/锚点/笔记/精华条数只有下限没有上限；唯一简短的是 `SUMMARY.md`（1200–3000 字）与回执（≤400 字）。
- 证据：真实 `路径:行号` 或 URL+日期；推断标 `[推断]/[归纳]/[自述]/[待验证]`；禁止编造路径/符号/数字；不把 README 营销语当结论。
- 深读：核心文件用 Read 读全文；READING_LOG 台账、ESSENCE 精华卡、APPENDIX 字段表/常量表/伪代码/调用链、REPORT §15 自测十问、全模块覆盖表。
- 用 Skill（**强制，D07/D51**）：`write-notes-like-deepseek`（读取 `.agents/skills/write-notes-like-deepseek/SKILL.md`）；**每个子进程必须用该 Skill 写 Agent Note**，并运行 `AGENT_NOTE_ROOT=<你的 notes 目录> npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`，必须输出 `ok`。**Agent Note 落盘根（AGENT_NOTE_ROOT）**：game/worktree 任务用 `<worktree>/docs/agent-notes`（即 game 仓 `docs/agent-notes/`）；文档/审校任务用 `参考项目/synthesis/qa/agent-notes/<task-id>`（已落盘示例：`review-app-three/`、`review-t5/`、`review-t6a/`）；主进程决策笔记在 `参考项目/.agents/notes/`（仅主进程写）。
- 合理最优：整体优先，不钻牛角尖；每条设计写清代价上限与重访信号；关键主张要可验证（测试/基准/demo/成熟项目实测）。

## 3. 环境

- Rust 1.100.1：`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target'`（C 盘已满，禁止写 C 盘）。
- 代理：`export https_proxy=http://127.0.0.1:7892 http_proxy=http://127.0.0.1:7892 HTTPS_PROXY=http://127.0.0.1:7892 HTTP_PROXY=http://127.0.0.1:7892`。
- Node v24 / Python 3.14 / Go 1.22 / .NET 7 可用。Windows + Git Bash 环境；路径含中文时优先用 node 处理或加引号。
- 资料抓取：`curl -L -A "Mozilla/5.0" -x http://127.0.0.1:7892 -sS <url>`；clone：`git clone --depth 1`。

## 4. 最终回执格式

≤400 字（宪章任务书口径 ≤350 字，以任务书为准），含：任务/项目 id、状态、产物路径与字数、notes 篇数与 verify 结果、核心发现 3–5 条、caveats。不要粘贴正文。

## 5. 清理命令规范（D20/D30）

- 禁止对 E 盘根级或关键路径使用通配符 `rm -rf`；只用 worktree/工作目录内精确相对路径删除，或 `node -e "fs.rmSync('精确路径',{recursive:true,force:true})"`，或移到 `E:/c-drive-quarantine/`。
- 严禁删除 `repos/`、原始草案、`.git`、`.secrets/`、用户个人目录。
- 主进程自行决定一切、不向用户提问（D30）；**并发以现行 D50 为准：最多 40 子进程、在飞 30+（项目 settings.local.json env=40；取代 D41 的 34、D34 的 37；旧 D31「48」已作废）**。

## 6. 新增指令同步（2026-12-18；2026-12-21 追加 D48–D51）

- **D33（U33）**：主进程只做规划/分配/裁决/确认；合并、门禁、状态维护、清理、检查审核、文档收尾等交子进程执行。
- **D34（U34）**：总进程上限 38（含主进程）= 子进程最多 37；优先保留编码/审校/合并等关键任务，关闭不必要的子进程与支线。
- **D35（U35）**：文档仓 `new-worldbox-blue` main 与游戏仓 `new-worldbox-game` main 每批次/合并后都要用 token 推送；token 仅从 `.secrets/gh_token.txt` 读入环境变量，不落盘/不入库/不打印/不写 `.git/config`。
- **D36（U36）**：完整游戏开发需求持续对照 `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`，每轮同步状态与缺口派发。
- **D37（U37）**：一切模块/调研/审校/IDEAS 服务于最终做成完整、好玩、高质量的游戏；学习开源项目只是手段。
- **D38（U38）**：游戏性/画面/代码规范质量与拓展性并重；结构清晰、模块与分层设计合理，便于后期大量更新修改与 UI/接口维护/替换；架构审计与分层契约纳入每轮 review 门禁（详见 `GAME_DEV_REQUIREMENTS.md` §8）。
- **D39（U39）**：常设架构/健康度巡检制度——周期性分配独立子进程严格检查架构/框架/分层/模块/可维护性/整体稳定性（文档蓝图 + 游戏代码双仓），检查→建议→修改→复验闭环；见 `synthesis/ops/ARCH_HEALTH_PATROL.md` 与 `workspace/state/queue.md`。
- **D40（U40）**：游戏必须真正可玩——完整统一的整体游戏（RimWorld/Rain World/WorldBox/Dwarf Fortress 级），严禁技术 demo/测试大拼接；画面要求高；各层解耦便于局部快速敏捷替换修改；每个合并服务整体可玩闭环，不以 demo 数量充当进度（见 `GAME_DEV_REQUIREMENTS.md` D40 铁律与 V0 垂直切片）。
- **D41（U41）**：主进程自设并发上限 37 → **34 子进程**（仅约束主进程派发数量，不改 settings.json/CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS=37 设置）；在飞自然完成，后续按 34 槽位调度，优先保留编码/审校/合并/巡检。
- **D42（U42）**：敏捷可玩优先——以尽快拿到可玩版本为节拍；MVP/最小实现优先、时间盒、避免细节牛角尖卡死；不降低质量与目标（分层/可替换/技术债记账/后续加固）；可派联网调研子进程学习游戏开发方法论；见 `queue.md` 敏捷迭代协议与 `GAME_DEV_REQUIREMENTS.md` §8.6。
- **D43（MVP_SCOPE_TRIAGE 裁决）**：V0 前冻结 24 条 CUT/冻结项与非 V0 新派，集中 V0 垂直切片（174/142/32/24；Iter-0…Iter-5）；FHE-R07 M9 必测 ONB-01…08/11/12 子集、FHE-R14 toast 同屏 3、V0 出口龙版项移 M9 收尾→M10 早期、M9 前 3 人内测/V0b 前 5 人走查；详见 `GAME_DEV_REQUIREMENTS.md` §8.7 与 `queue.md`。
- **D44（依赖白名单/分层裁决）**：`wb_app`（L4）可依赖下层 L0–L3（wb_world/wb_sim/wb_save/wb_data/wb_path/wb_api/wb_core/wb_render/wb_headless）；下层不得反向依赖 L4；`wb_headless→wb_app` 仍禁止；更新 R0 CRATE-13/CI 白名单（wb_app→wb_world 合法）。见 `CONTRACTS-R0.md` §8.5。
- **D45（R0 v0.4 草案裁决）**：采纳 `master-rulings-r0-v04.md` C-01…C-24/Q-01…Q-20；PowerHandler preview/resolve/apply 同源、WB_API_VERSION 保持 1、wb_net TimeCtrl 登记偏差；v0.4 在 V0 稳定后专门发布（现仍 v0.3.2）；派生任务入 `queue.md`。
- **D46（单一真源）**：UI 图标/九宫格/光标/令牌唯一权威 `assets/ui/atlas_ui.*`；`assets/art` icons 仅世界/物种/物品（`art_` 前缀）；字体唯一真源 `assets/fonts/`（art 位图字体 deprecated；回退 Fusion Pixel→Noto 子集→bitmap8）。
- **D47（V0 集成接线计划）**：采纳 `V0_INTEGRATION_WIRING_PLAN.md` T1–T9 波次；V0 集成期按 W1–W9 推进；接受 `WB_API_VERSION=2` 并入 v0.4 注记。
- **D48（V1 范围裁决，2026-12-21）**：`V1_SCOPE_PLAN` 的 D-V1-01…08 全部采纳推荐 A（V1a/V1b 门控；V1-P01…P14 14 条出口；神力 V1a ≥20 项→V1b 41+10 全谱；守 40 T0+26 生境、content-batch2 维持冻结；Ideas P1 统一 V1 后 + I-05 B-lite 提前通道；只承诺 zh-CN/en 双语；音频取 V1-P10 口径 ≥4 曲+≥40 SFX；只承诺 Windows 离线单包）；**V1 执行一律在 V0/M9 关闭后（D43）**。见 `synthesis/blueprint/V1_SCOPE_PLAN.md`。
- **D49（bevy 默认关，2026-12-21）**：`wb_app` default features 必须为空，bevy 仅可选 feature `bevy_view`；LAY-DEP-03 门禁保持 P0 不变、不放宽；可玩桌面构建 `cargo build -p wb_app --release --features bevy_view`（`scripts/build_playable.sh`）；`cargo test` 需默认与 `--features bevy_view` 各跑一遍（见宪章质量红线）。
- **D50（并发口径，2026-12-21，现行）**：**最多 40 个子进程、在飞保持 30+**；项目 `.claude/settings.local.json` 并发 env 已 37→40（全局 `settings.json` 不改）；取代 D41 的 34；大量并行分配任务、提高效率，可继续提高并发；在飞低于 30 立即补位，优先保留集成链合并/审校、旁路修复、门禁与巡检任务。
- **D51（子进程授权最大化，2026-12-21，用户 U43）**：主进程完整读用户原话文档；对子进程不设过多限制，给子进程很大的权利/自主权（可有一些主进程没有的权限/自由度）以保好质量；主进程把握质量、管理大量子进程、提效同时严苛质量与优秀游戏品质。**子进程开工前必读 `synthesis/ops/SUBAGENT_CHARTER.md`**（权利 8 项/义务与质量红线/任务书模板/回执 ≤350 字/接口）；`push_github.sh`/`push_game_github.sh` 仅主进程用，子进程推自有分支用 `git push <remote> HEAD:refs/heads/<branch>`。
- **子进程必须用 `write-notes-like-deepseek` Skill 写 Agent Note**：非平凡改动/审校/决策/流程变更必写；`AGENT_NOTE_ROOT=<worktree>/docs/agent-notes`（game/worktree 任务）或 `AGENT_NOTE_ROOT=参考项目/synthesis/qa/agent-notes/<task-id>`（文档/审校任务），并跑 `verify-agent-note-tree.ts` / `verify-agent-note-format.ts` 输出 `ok`；路径 `{lifecycle}/{class}/yyyy-mm-dd-topic.md`，`implemented` 必含 `## Problem`/`## Decision`/`## Alternatives considered`/`## Consequences`。
- **IDEAS LAB 通道**：任何大胆设想走 `synthesis/ideas/README.md` + `IDEAS_REGISTRY.md`（登记 → 联网探索 → 小实验 → 正反辩论 → 主进程裁决采纳/延后/驳回 → 决策笔记/回填蓝图）；子进程可提 IDEAS 候选，不得自行纳入主线；结论必须回答「让游戏更好玩/更可扩展/更好维护吗？成本上限？不损害性能与确定性吗？」。
- **子进程角色与比例（参考 `synthesis/ops/AGILE_PLAY_PROTOCOL.md` §8，按 D50 40 槽位折算）**：思考/规划（Shaping 1–2）、实现 Builder ≤16–18、审校 Reviewer/巡检 ≤8–10、文档/状态 State steward 1–3、合并 Merge runner 1–2、试玩 Cold Playtester 1–2（wave 末）、IDEAS/调研/美术预备 ≤4、备用 2–4；主进程只做投注/裁决/确认；P0 修复可抢占任意槽位。
