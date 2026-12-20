# 蓝图迭代日志（iteration-log）

> 每轮迭代（R0–R5）与主进程裁决的简短记录：日期 | 轮次 | 变更摘要 | 负责 | 结论/遗留问题。

| 日期 | 轮次 | 变更摘要 | 负责 | 结论/遗留 |
|---|---|---|---|---|
| 2026-12-17 | R0 | 草案 19 份复制为 v0 基底；完成 00-baseline-review（27 冲突/24 GAP）、术语表、冲突预扫描、各蓝图研究、扩展调研、sim-core/render-demo/script-bench/content-schema 原型；主进程裁决 A/C/D/DR 系列；evidence-ledger、R1_CHAPTER_BRIEFS、PERF_BUDGET、DEMO_VALIDATION_PLAN、ART_CONTENT_PIPELINE_PLAN、CONTRACTS-R0、DECISIONS-BASELINE 编制中 | 主进程+子进程 | 待 R0 冻结契约与基线裁决落盘后进入 R1 波 1 |

## 2026-12-17 晚间裁决（M-01…M-06）
- 追加 SHARED_CONTEXT §9：内容规模口径、群系后者覆盖、美术三裁决、20 章内容数据、脚本/WASM 口径、AI 素材工具；对应 INBOX 中 r1-ch01/r1-ch04/ext-aiart/content-bestiary 裁决请求。
- R1 进度：01/04/05/07/08/12/13/17 完成；03/06/09/10/11 在飞；波 3 派发 14/16/20/25；波 3 余 19/21/23 待 R0 v0.2 落盘。
- 专题审校 R2 修复：02/10/15/13/17/20 已发修订；07/11 待 R0 v0.2 后发。
- redteam 评审完成（6.8/10，P0×8/P1×12）；R0 v0.2 正在落地。

## 2026-12-21 恢复轮裁决（D48–D51，主进程）

- **D48**：采纳 `V1_SCOPE_PLAN.md` 推荐 A——`D-V1-01…D-V1-08` 全部按推荐 A 签字（口径冻结）；§6 建议 S-01…S-04 延后 V1（V0/M9 关闭后第一波），S-05 质量红线延续即刻生效；不改变 D43 的 V0 优先与 V0 期间不新派 V1 任务。落盘：`V1_SCOPE_PLAN.md` 顶部裁决注 + §5.2 指针 + 变更记录 v1.1；`SHARED_CONTEXT.md` §17；`INBOX.md` R-13 条。
- **D49**：**bevy 默认关**——`wb_app` 回退 `default=[]`（`bevy_view` 须显式 `--features bevy_view`）；`check_layering` LAY-DEP-03 保持「默认关」口径；补 `arch.gate_config` 默认 feature 断言并同步文档/CI；D44 依赖白名单不变。取代 A7 盘点「追认 `default=["bevy_view"]`」的推荐 A（R-14/R-17/R-18/R-20 的 bevy 项均按 D49 裁 B）。
- **D50**：本轮恢复会话主进程自设并发上限 **32 子进程、在飞 30+**（取代 D41 的 34；不改 `settings.json` 的 37）；在飞低于 30 立即补位；优先保留集成链合并/审校、旁路修复、门禁与巡检任务。
- **D51（用户 U43）**：**子进程授权最大化**——主进程只给目标/边界/验收标准，不微观限制手段；子进程在任务范围内完整自主（方案/架构细节、联网、E 盘装依赖、全部 skills、自有 worktree/分支提交并推送分支备份、清理自有临时物、追加 INBOX、回执直给结论与风险）；质量红线由主进程与独立审校把关。新设 `synthesis/ops/SUBAGENT_CHARTER.md`（权利 8 项/义务与红线/任务书模板/接口，回执 ≤350 字）。
- **INBOX 裁决**：`INBOX.md` 末尾 23 条待裁请求（R-01…R-23，据 `tmp/recovery/A7-rulings.md`）逐条追加「**主进程裁决（2026-12-21）**」行（21 条主项 V0 内/部分+延后，R-21 主项延后 V1，R-13=D48 签字）；未删原文（+23 行）。
- **V0 现状**：实测 V0-P01…P18 已满足 0 / 部分 14 / 未满足 3（P05/P08/P15）/ 未运行 1（P14）；U40 八步端到端 0/8；game main `f67303a`→`9dc0e00`（合入 `feat/i6-evo-observatory-p0`）。
- **变更文件**：`用户全部指令记录.md`（U43）、`workspace/state/directives.csv`（D51）、`synthesis/ops/SUBAGENT_CHARTER.md`（新）、`synthesis/blueprint/INBOX.md`（23 行裁决）、`synthesis/blueprint/SHARED_CONTEXT.md`（§17）、`synthesis/blueprint/V1_SCOPE_PLAN.md`（D48 裁决注）、本文件。由 docs-charter 子进程落盘，**未 commit/push**（待 state steward 统一提交）。
- **遗留**：`directives.csv` D48–D51 已齐（D48–D50 由主进程/state steward 落盘，D51 由 docs-charter 落盘）；D49 需派小 worktree 回退 `wb_app` `default=[]` 并同步门禁/文档；R-01…R-23 裁决动作按 D43/D47 排入 V0 内任务或 V1 backlog。
| 2026-12-21 | IDEAS LAB 裁决回填（D52/D53，主进程） | I-10 Art Pack / Theme Swap（D52，`adopted_partial`：V0 在飞 `--art-pack` 最小替换 + 校验脚本 + 夹具 + 确定性单测；V1b Iter-10 美术顺带 Theme Overlay + `wb_headless artpack validate`，不新增 V1-P、不占 V1a；V2 门控社区包/运行时切换/热重载/局部覆盖；`artpack_hash` 独立域 `wb_artpack.v1` 永不进入 `world_hash`/`content_hash`/存档/回放哈希；D46 零迁移、一种清单格式 V0 `pack.json`→V1 `artpack.ron`；V1 不碰 §4.2 CUT 面）与 I-12 Logic Swap（D53，`adopted_partial`：V0 时间盒 1–2 子进程最薄可替换演练 `PowerRegistry::replace_handler` 或等价 + `wb_sim` 测试 + A/B 对照 + `impl_id`/`module_manifest` 最小接口若成本低；V1 四端口 `DecisionPolicy`/`PathPlanner`/`WeatherModel`/`FaunaModel` + `wb_headless ab` + `ModuleManifest` 读档校验 + R0 v0.4 候选 `V04-LS-01`；V2 门控运行期切换/dylib/WASM/经济·政治·生命端口；不复活 `wb_script`）。落盘：`directives.csv` D52/D53、`V1_SCOPE_PLAN.md` §8（v1.2，+§4.2 注、§4.3 I-10/I-12 行）、`ART_CONTENT_PIPELINE_PLAN.md` §12、`GAME_DEV_REQUIREMENTS.md` §3 ART 注记 + §8.5 v2.4、`SHARED_CONTEXT.md` §18、本文件 | docs-backfill-d52-d53 子进程 | 未 commit/push（待 state steward 统一提交）；不改 V1 142 条计数/V1-P 编号/ART 既有编号与状态计数；遗留：`ARCHITECTURE_LAYERING_GUIDELINES.md` 逻辑替换演练节、`CONTRACTS-R0.md` `V04-LS-01` 候选、`ideas.json` I-10/I-12、`queue.md`/`impl_tasks.csv` V0 时间盒任务登记、I-12 `debate.md` 待补 |
