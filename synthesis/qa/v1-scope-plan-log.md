# v1-scope-plan 任务日志

| 项 | 内容 |
|---|---|
| 日期 | 2026-12-18 |
| 任务 | `v1-scope-plan`（规划子进程）：V1 定义与目标、142 条 V1 清单归 8 Epic 与优先级、Iter-6…Iter-12 迭代计划、V2/冻结对照与 Ideas 门控、5 大风险 + 8 条待裁决、5 条主进程建议 |
| 写出文件（仅新文件 + INBOX 1 条） | `synthesis/blueprint/V1_SCOPE_PLAN.md`（612 行 / 121,922 字节 / **17,447 汉字**）、`synthesis/blueprint/V1_SCOPE_PLAN-SUMMARY.md`（4,146 字符）、`synthesis/qa/v1-scope-plan-log.md`（本文件）；`synthesis/blueprint/INBOX.md` 末尾追加 1 条（见下「INBOX 与提交说明」） |
| 未修改（只读） | `game/` 仓（仅 `git log --oneline --first-parent -40`）、`MVP_SCOPE_TRIAGE.md`、`GAME_DEV_REQUIREMENTS.md`、`V0_PLAYABLE_SLICE.md`、`V0_INTEGRATION_WIRING_PLAN.md`、`V0_ACCEPTANCE_CHECKLIST.md`、`FHE_ONBOARDING_SPEC.md`、`AGILE_PLAY_PROTOCOL.md`、`HARDENING_BACKLOG.md`、`synthesis/ideas/I-05…I-09/verdict.md`、`queue.md`、`impl_tasks.csv` 等（全部只读） |
| 未运行声明 | 未运行任何 cargo / verify / wb_headless / wb_app / playtest；所有状态为只读快照；未访问 `repos/` |

## 观测快照

- `game` main HEAD = **`9933317`**（`merge(fix): patrol d r2 (fix/patrol-d-r2)`，2026-12-18）；first-parent 近期：`9933317` ← `4f5525d` ← `78c5320`（arch-p0-passgrid-merge）← `a4a75f9` ← `feae086` ← `112b557`（V0-12 HUD panels）← `49924ed`（simroot p1 fix r2）← `d12b3fd` ← `cc376d6`（V0 T1 seg encoding）← `86c07c4` ← `6362339`（patrol e r2）← `b364a6e`（content alignment fix）← `8ac356d`（perf/sim-tick-spike）← `44de2d6`（arch-p0-types-unify）← `6e26b9f` ← `767dedc`（fonts/ui assets）← `7241d83`（I6 real assets extra）← `f90f873`（I6 real assets）← `f7b8e3d`（i6-eco）← `b4563fb`（i6-powers-handlers：52 神力元数据 + 12 示范 handler + 40 占位）← `3474e3c`（V0-06 fauna）← `cf199bf`（V0-18 soak/longrun）← `bff651d`（V0-16 verify_v0）← `782161b`（content-lang-pack）← `4cf6d20`（V0-03 save roundtrip）← `860ef8f`（V0-04 content bundle）← `dbcdf0e`（V0-17 chronicle）← `a074593`（i5 first screen）← `5d1bc45`（V0-05 bootstrap）等。
- 依据 `GAME_DEV_REQUIREMENTS.md` §0（快照 main `9933317`）：**19 个未合分支**（`chore/hardening-s-batch-1/2`、`feat/arch-ai-dsl-unify`、`feat/content-registry-addendum`、`feat/i0-verify-entry`、`feat/i3-m5-custody-jobs-build`、`feat/i6-audio-kira`、`feat/i6-baseline`、`feat/i6-evo-observatory-p0`、`feat/i6-headless-validate-content`、`feat/i6-perf-regress`、`feat/i6-realdriver`、`feat/v0-08-slice-run`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/v0-16-verify-scaffold`、`feat/v0-T2-session-save`、`feat/v0-T3-content-bootstrap-driver`、`feat/v0-T4-chronicle-producers`）；**V0/M9 尚未关闭**（`verify_v0` 全量、≥8 基线截图、独立可玩审校、U39 Deep 巡检、`m9-v0-playable` tag 未完成；T2/T3/T4/T5/T6a/T7/app-three 在飞）。
- 只读复核：`V0_ACCEPTANCE_CHECKLIST.md`（V0-P 矩阵 / FHE-T 映射 / Iter DoD，快照 `1f5be7e` 时 V0-P 0/18 已满足，已落后当前 main）、`V0_INTEGRATION_WIRING_PLAN.md`（T1–T9）、`FHE_ONBOARDING_SPEC.md`（§0.0 裁决：V0 必测 FHE-T 13 条、`[V1]` 7 条）、`HARDENING_BACKLOG.md`（111 条，V1 波次 30 条）、`AGILE_PLAY_PROTOCOL.md`（PWP v1.1）、`MVP_SCOPE_TRIAGE.md` §0.3/§1/§4/§8、`synthesis/ideas/I-05…I-09/verdict.md`、`queue.md`（D42/D43、V2 评估门控）。

## 交付计数

| 项 | 数量 | 明细 |
|---|---:|---|
| V1 条目 | 142 | UI-SCR 14 / F 66 / ART 17 / AUD 24 / PLY 12 / NFR 9（脚本核对与 `MVP_SCOPE_TRIAGE.md` 逐行 V1 标签一致） |
| Epic | 8 | E1 43（22/20/1）、E2 15（9/5/1）、E3 52（21/24/7）、E4 3（2/1/0）、E5 13（5/5/3）、E6 5（2/3/0）、E7 9（4/4/1）、E8 2（2/0/0） |
| 优先级 | P0 67 / P1 62 / P2 13 | 本稿分类 `[估算]`；每条唯一主 Epic，脚本核对 142 条无重无漏 |
| V1 出口验收项 | 14 | V1-P01…V1-P14（沿用并量化；V1-P14 合并可扩展性演练 + 发布就绪） |
| 迭代 | 7 | Iter-6…Iter-12（V1a：Iter-6/7/8/9；V1b：Iter-10/11/12）；每迭代含目标/包含条目/并行数/DoD/可砍项/出口检查 |
| 相关 open/P1 归属 | 4 组 | T-next V1 5（04/05/11/14/16）、HB V1 30、FHE V1 7、V0 子集→V1 全量约 26 条 |
| 砍单表 | 13 刀 | §4.1 预提交有序砍单（V1→V2/V1.x） |
| Ideas 门控 | 5 | I-05/06/07/08/09 各自「V1 内做什么 / V2 门控 / 解冻条件 / 时点」 |
| 风险 | 5 | R1 范围膨胀、R2 神力/灾害/耦合质量、R3 美术/音频产能、R4 性能/确定性/存档回归、R5 本地化/无障碍/音频/发布合规 |
| 待裁决 | 8 | D-V1-01…D-V1-08（各带推荐） |
| 主进程建议 | 5 | §6（V0 完成后第一批 V1 任务怎么排） |

## 核对与自检

- 脚本核对（Python，只读）：`V1_SCOPE_PLAN.md` §2.1–2.8 表格行解析出 142 个唯一 ID（P0 67 / P1 62 / P2 13），与 `MVP_SCOPE_TRIAGE.md` V1 标签集合（142）完全一致：`missing=[] extra=[] dups=[]`；各 Epic 计数与 §1.5/§2.0 表一致。
- 汉字数：17,447 汉字（≥5,000 要求）；总字符 121,922 字节 / 75,774 字符；612 行。
- 未修改任何 owner 文档/状态表/代码；`game` 仓只读。

## INBOX 与提交说明

- `synthesis/blueprint/INBOX.md` 末尾追加 1 条（`from=v1-scope-plan type=plan`）。
- 提交时仅 `git add` 本任务 3 个新文件（`V1_SCOPE_PLAN.md`、`V1_SCOPE_PLAN-SUMMARY.md`、`synthesis/qa/v1-scope-plan-log.md`）；**未把 `INBOX.md` 纳入本次提交**——原因是写作期间该文件已带有另一子进程（`review-content-registry-addendum`）的未提交追加，且工作区行尾被改写为 LF（相对 HEAD 的 CRLF 产生 1,500+ 行整文件 diff）；本任务只在其末尾追加 1 条、未触碰他人内容，留给主进程下次统一收口提交。未 push。

## 关键判断（供主进程参考）

1. 142 条 V1 全部归入 8 Epic 且每条只归一个主 Epic；P0 = 阻塞 V1-P01…V1-P14 的 67 条，P1 = 应该 62 条，P2 = 可延后 13 条（F-35、UI-SCR-22、ART-27/28/33/36/38、F-146/156、F-66/67/71、NFR-28）。
2. 迭代采用 7 个（Iter-6…Iter-12），V1a（Iter-6…9）过 V1-P01 之前不启 V1b 内容批量；Iter-9 末做正式 V1-P01（3 种子×20–30 分钟）+ 5 人 FHE 走查（FHE-T17），以结果裁决 V1b 宽度。
3. `V0b 关闭项`（F-110 dragon、PLY-07 龙版、PLY-08 first-year、F-122、12 神力、ONB-09…12）已在 V1 清单内且是 M10 出口前置，统一放入 Iter-6 并计入 V1-P11，不重复计费。
4. 40 个神力占位 handler 是 V1a 第一大工程风险（R2）：建议「五套参数化 handler 工厂 + 通用 resolve」模板化，V1a 先 20 项、V1b 补 41+10 全谱（D-V1-03）。
5. I-05 B-lite / I-06 P1 / I-07 P1 / I-08 P1 统一在「V1 发布 + R0 v0.4 + 原型门控」后解冻；I-05 B-lite 保留一条由 V1a 试玩 Q10 证据触发的 V1b 提前通道；I-09 不进 V1，五道门控① 由 V1 发布满足。

## 局限

- V0/M9 未关闭，V0-P 状态快照已落后当前 main，本稿不重算 V0-P；以「V0/M9 关闭后」为 V1 进入条件。
- P0/P1/P2 分类、规模 S/M/L、并行数、迭代波次均为 `[估算]`，非 owner 文档既有标签；依赖 D34 现行 37 槽位口径。
- `verify_v1` 阶段 H–N 为 `[建议]`，需合并 runner/verify 维护者采纳并与 `verify_v0` 校准。
- 未读 `repos/`；未运行任何命令。
