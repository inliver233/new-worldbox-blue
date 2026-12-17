# fhe-onboarding-spec 任务日志

| 项 | 内容 |
|---|---|
| 日期 | 2026-12-18 |
| 任务 | `fhe-onboarding-spec`（游戏体验设计子进程）：FHE 首小时体验规格、ONB-01…12 设计、无假 demo 最小证据路径、FHE-T01…T20 验收、可玩性风险、回填建议 |
| 写出文件（仅新文件） | `synthesis/blueprint/FHE_ONBOARDING_SPEC.md`（359 行 / 50,484 字符 / **13,920 中文字**）、`synthesis/blueprint/FHE_ONBOARDING_SPEC-SUMMARY.md`、`synthesis/qa/fhe-onboarding-spec-log.md`；`synthesis/blueprint/INBOX.md` 追加 1 条 |
| 未修改（只读） | `从零开始的全新worldbox文档大全（也是最初的草案）/`（00–27）、`CONTRACTS-R0.md`、`GAME_DEV_REQUIREMENTS.md`、`CONTENT_ONBOARDING_TUTORIAL.md`、`V0_PLAYABLE_SLICE.md`、`game/` 仓库与 `game-worktrees/` |

## 交付计数

| 项 | 数量 | 明细 |
|---|---:|---|
| FHE 时间线段 | 5 | FHE-S1 0:00–1:00；FHE-S2 1:00–5:00；FHE-S3 5:00–15:00；FHE-S4 15:00–30:00；FHE-S5 30:00–60:00（每段 6 维：看到/能做/系统/情感/成功信号/失败信号） |
| “3 次点击”口径 | 2 | 口径 A（ONB 稿 §1.5，权威：投放 3 点击、降雨 3 点击）；口径 B（本稿 §1.4：进入首屏→施放神力→时间/观察 3 操作组） |
| ONB 条数 | 12 + 4 可选 | `ONB-01…ONB-12`（对齐 ONB 稿 v1.0 步序/文案/完成判定）；可选延展 `ONB-E1` 读档、`ONB-E2` 事件中心、`ONB-E3` 时间轴回放、`ONB-E4` 首个故事卡 |
| FHE-T 条数 | 20 | `FHE-T01…FHE-T20`（全部 `[未运行]`；含 5 人可用性脚本模板） |
| 可玩性风险 | 20 | P0×5（FHE-R01…R05）、P1×9（FHE-R06…R14）、P2×6（FHE-R15…R20） |
| 回填建议 | 10 | BF-01…BF-10（11/16/26/14/01/27/00/17/29 章/GAME_DEV_REQUIREMENTS） |

## 输入依据（只读）

- `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` v2.0：§0/§1（UI-SCR-01…31，重点 01–06/08/09/12/14/15/17/29/30）、§3 ART、§4 AUD、§5 PLY-01…30、§7（差距矩阵、T-next-01…16）、§8。
- `synthesis/blueprint/CONTENT_ONBOARDING_TUTORIAL.md` v1.0（FHE/ONB owner：§1–§3、§4–§8 摘要、§9 ONB-T01…T22、§10–§12）与 `-SUMMARY.md`、`data/onboarding.sample.ron`。
- 草案 `01`（§1/§2.2 P/§2.7 U/§8/§11）、`11`（§1.4/§1.5/§2.2/§5.4.2/§6/§7.3/§9.4/§9.10）、`13`（§1.3 PB-01…04、§7 渲染预算）、`14`（§1.3 命名空间、§10.4）、`16`（§1.4 V0–V4、§2.1 M9、V0/V1、§1.6）、`26`（§1.1/§1.2/§1.4/§2.2/§3.4/§9）、`27`（索引）。
- `synthesis/blueprint/V0_PLAYABLE_SLICE.md`（§1.2 V0-P01…P18、§2.1–2.4 缺口、§4.2 V0-00…18、§5.1、§6.2 WON'T、§7.1 M9）；`PERF_BUDGET.md`（冷启动/生成/渲染/内存存档口径）；`SHARED_CONTEXT.md`（M-10/M-11/M-14）。
- QA：`synthesis/qa/r2-group-d-content-art-audio.md`（D-T01、D-A06、§4.2 FHE→M9 评估）、`synthesis/qa/patrol-g-requirements-r1.md`（P0/P1/G-8 等）、`synthesis/qa/R2_REVIEW_PLAN.md`（§1.1 “29 章”口径说明）。
- `game` 只读快照：main `f888a23`（2026-12-17 21:59 +0800，`git log` 含 i5-wbrender/i3-wbai/i3-wbnarrative/i6-worldgen/i6-econ/i6-life/i6-story/i6-audio/i1-wbhash/i6-poli/i2-wbmod/i6-timeline 等合并）；未合：`i6-wx`/`i6-eco`/`i6-content`/`i5-atlas`/`i6-realdriver`/`content-batch2`；在飞 worktree：`feat/i5-first-screen`（未提交 WIP：`app_shell.rs`/`scene.rs`/`session.rs`/`state.rs`/`atlas.rs`/`raster.rs`/`tour.rs`/`ui/`）、`feat/arch-sim-composition-root`/`feat/i6-powers-handlers`/`feat/m1-gen-spinup-preview`/`feat/i0-verify-entry`/`feat/i3-m5-custody-jobs-build`（空）。`game/docs/I5_FIRST_SCREEN_REPORT.md` 未产出（仅有 `I5_WBRENDER_REPORT.md`）。
- 未访问 `repos/`。

## 关键核对结论（写入正文）

1. **ONB/FHE 回填现状**：`11` §7.3（`P/I/T/F2`→29 动作）、`11` §5.4.2（`icon_power_cancel_hazard`）、`11` §9.4（`M-11-12`）、`14` §1.3（`ONB-T01…T22`）、`16` M9（“首小时/教学”交付+验收，含 ONB-T17/01/22/05/18/07/15/02 必测）、`26` §1.1/§1.4/§2.1/§2.2/§3.4（`--play onboarding_full.ron`、`onboarding_full` 场景、ONB-T 表）**均已由 `fix-r2-d` 接入**；仍 0 命中：`00`、`01`、`17`、`27`。
2. **“29 章”**：盘上为 `00–27` 共 28 章（`R2_REVIEW_PLAN.md` §1.1 记为任务口径多 1 章、预留 1 章槽位）；本稿不假设存在第 29 章，BF-08 给出“若新设第 28/29 章”的骨架与“不新设时”的折入位置。
3. **真实系统可观察性**：main 有 `wb_world::{gen,edit,elem,eco}`、`wb_sim::{sched,econ,life,ai,poli,story}`、`wb_path`、`wb_save`（含 timeline）、`wb_render`（契约/数据）、`wb_mod`、`wb_narrative`；但 `wb_app` 仍为 `DemoWorld`（128² 假世界 + 程序化图集），无 `Simulation`/`GameSession`、无 `PowerHandler` 实现、`wb_headless` 仅 `ToyDriver`、`content/` 未合、`story` 无事件生产者、`wb_save` 只存地形+TestEntity → **当前 main 无可诚实展示的“活着”画面**；最小无假 demo 路径逐依赖标注在正文 §3.2。
4. **口径冲突（待主进程裁）**：① `V0_PLAYABLE_SLICE` §6.2 #8「V0 不做完整 12 步教学/50 帮助/无障碍（V1 补）」vs `16` M9（fix-r2-d 后把 ONB-01…12/ONB-T01…22 列为 M9 交付与验收）；② `ONB` §7.1/`ONB-T13` toast 同屏 ≤3 条 vs `GAME_DEV_REQUIREMENTS` UI-SCR-15「上限 5 条」；③ ONB B8「22–40 min 第一条编年史」vs 本稿 FHE-T08「进入世界 ≤60 s 已有 ≥1 条可读事件」（已设计为「事件存在（60 s）与引导查看（15–30 min）分离」）；④ 本稿“3 次点击”双口径（A=ONB 权威；B=FHE 体验链）。

## 验证

- 正文中文字数：13,920（≥6,000 要求）——脚本统计 `[\u4e00-\u9fff]`。
- 摘要：≤300 字（见 `FHE_ONBOARDING_SPEC-SUMMARY.md`，脚本核对）。
- 新文件 3 个 + INBOX 追加 1 条；未改动任何既有文件；未访问 `repos/`。
- 所有 FHE-T/ONB-T 现状：`[未运行]`（无代码可跑，不写成通过）。

## 待主进程 / 后续

- 回填：按 BF-01…BF-10 由回填/需求子进程落盘（先裁 FHE-R07 / R06 / R14 三个口径）。
- 执行：M9 前跑 3 人内测、V0b 前跑 5 人走查（FHE-T17 → `docs/evidence/walkthrough/`，闭合 G-8）。
