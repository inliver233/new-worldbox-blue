# apply-fhe-backfill 回填日志

| 项 | 内容 |
|---|---|
| 日期 | 2026-12-18 |
| 任务 | `apply-fhe-backfill`（文档回填子进程；**只回填文档，不改代码**） |
| 输入 | `synthesis/blueprint/FHE_ONBOARDING_SPEC.md` v1.0（§0 待裁 4 项、§4 `FHE-T01…T20`、§6 回填建议 BF-01…BF-10）+ `FHE_ONBOARDING_SPEC-SUMMARY.md`；`synthesis/qa/fhe-onboarding-spec-log.md` |
| 工作根 | `E:\新worldbox项目调查\参考项目` |
| 主进程口径 | D42 敏捷 MVP 优先（4 项已裁，见下）；`V0_PLAYABLE_SLICE.md` 为 V0 第一权威；不改版本号；不改 `CONTRACTS-R0.md` 版本（新增 §8.4 验收条目类候选 `V04-ONB-01`，不发明契约类型） |

## 0. 主进程 4 项裁决（已写入 `FHE_ONBOARDING_SPEC.md` §0.0「主进程口径」）

| 待裁项 | 裁决（MVP 优先） | 落点 |
|---|---|---|
| ① V0 范围 vs `V0_PLAYABLE_SLICE.md` §6.2 #8 / 16 M9 | V0 范围与验收以 `V0_PLAYABLE_SLICE.md` 为第一权威；V0 只做**最少提示 + 最小键位**（不做 12 步提示卡链/50 条帮助/无障碍全套/英文全量）；V0/M9 的 FHE 验收子集 = `FHE-T01/T02/T03/T04/T05/T07/T08/T09/T10/T11/T12/T15/T16`（T04=`ONB-T01`、T05=`ONB-T22`、T16=`ONB-T18`）；`FHE-T06/T13/T14/T17/T18/T19/T20`、`ONB-01…ONB-12` 完整 12 步、`ONB-E1…ONB-E4`、`ONB-09/10`、帮助 50 条、六视口/伪本地化/字号缩放 → `[V1]`（V0b/M10 前关闭） | `FHE_ONBOARDING_SPEC.md` §0.0；16 M9（:343）+ V0b（:561）；01 §8.2（:239）；26 `onboarding_full`（:74）/§2.2/§3.4；14 §10.4；GAME_DEV UI-SCR-14/15、F-168、PLY-03、§7.5 |
| ② toast 同屏 3 vs 5 | V0 取最小可行 = **同屏 3 条**（`CONTENT_ONBOARDING_TUTORIAL.md` §7.1 / `ONB-T13`；125 ms 节流、同类同目标 5 s 去重、优先级 ≥4 停留 6 s、其余 3 s）；`GAME_DEV_REQUIREMENTS` UI-SCR-15「上限 5 条」标 `[V1]` | 11 §1.2（:37）；GAME_DEV UI-SCR-15（:197/:200）；26 §2.2 ONB 行；spec §0.0 |
| ③ 首条编年史 60 s vs ONB B8 22–40 min | V0 取**游戏时间口径**：进入世界后首个 **600 tick**（= 60 s @1×；暂停不计、倍速按 tick 折算）内 `ChronicleView::recent()` 非空且含 ≥1 条可读条目（与 `V0_PLAYABLE_SLICE` V0-17 600 tick 断言一致）；FHE-T08「墙钟 60 s」收紧口径与 ONB-11/B8「22–40 min 引导查看」标 `[V1]`；「事件存在」与「引导查看」分离 | spec §0.0；16 M9 `FHE-T08` 注；26 §1.4 `fhe_first_60s`（:75）；14 §10.4；GAME_DEV PLY-02 |
| ④ 「3 次点击」双口径 | 单一 V0 口径 = `CONTENT_ONBOARDING_TUTORIAL.md` §1.5 口径 A（与 `V0_PLAYABLE_SLICE` V0-P08/V0-12 的底栏工具栏→点/拖地图路径一致；验收 `ONB-T01/T22` = `FHE-T04/T05`）；口径 B（三操作组体验链）不作 V0 独立验收门，并入 `FHE-T06` 标 `[V1]` | spec §0.0；27 T312/K2-81；GAME_DEV PLY-02；26 §2.2 FHE 行；14 §10.4 |

## 1. 实际改动（文件:行 → 改动）

| # | 文件:行（改后） | 改动 | 回填条目 |
|---|---|---|---|
| 1 | `synthesis/blueprint/FHE_ONBOARDING_SPEC.md`:10–29 | 顶部新增 `## 0.0 主进程口径（4 项已裁，MVP 优先）`：4 项裁决 + 裁定落点 + 不新设第 28/29 章；版本号不变（v1.0） | 主进程口径 |
| 2 | `从零开始…/01-需求与约束.md`:3（头）/:40/:103/:239/:335 | §2.2 P 表增 `P6` 首小时落点（非新增 MUST；`ONB-T20`/`FHE-T03`/`OE-01`）；§2.7 U 表后注 FHE/ONB；§8.2 V0 行补 FHE V0 子集 + `[V1]` 边界；§11.3 增 `FHE-T01…T20`/`ONB-T01…T22` 族与 V0 子集 | BF-05 |
| 3 | `从零开始…/27-术语表与决策记录索引.md`:12/:239/:447–455/:556–557/:1301/:1307/:1539/:1565–1566/:1581/:1595 | §1.3 标题计数 151→154（T159–T312）；新增 §1.3.10 `T310` FHE / `T311` ONB / `T312` 首个可观察活着证据链（口径 A/B）；§2.2 增 `K2-80`/`K2-81`（标题与注同步 33 对）；§6 增 ONB/FHE 采纳行（22 行）；调研依据增 2 文件行；§9.4 变更记录增一行；D-27-01/M-27-01 计数同步 | BF-06 |
| 4 | `从零开始…/00-总纲要.md`:213 | §3.2 证据库入口增 `FHE_ONBOARDING_SPEC.md` 行（含 `-SUMMARY.md`、日志、用途与落点） | BF-07 |
| 5 | `从零开始…/17-参考资料与学习清单.md`:190 | §2.3 扩展调研/产物库增 `E-ONB（FHE/ONB）` 行（ONBOARDING + FHE_ONBOARDING_SPEC + 证据落盘 + 用于章） | BF-07 |
| 6 | `从零开始…/16-里程碑路线图.md`:343/:561 | M9 验收段追加「FHE 首小时门」：V0 子集必测清单、`[V1]` 边界（完整 12 步/`ONB-T17` 等）、toast 3 条、`FHE-T08` 600 tick 口径；V0 垂直切片门（V0b）验收段追加 V0b 首小时门 | BF-02 |
| 7 | `从零开始…/26-Demo与逻辑验证用例集.md`:75/:132/:146/:272/:417 | §1.4 增 `fhe_first_60s` 可选场景行；§2.1 族表增 FHE 行；§2.2 横切表增「FHE 首小时体验」行（`FHE-T01…T20` 摘要/V0 子集/`[V1]`）；§3.4 增 FHE-T 登记行；§9 周/发布前行补 `FHE-T01…T16`（V0 子集） | BF-03 |
| 8 | `从零开始…/14-测试与验证策略.md`:75/:738/:944 | §1.3 命名空间表增 `FHE-T01…FHE-T20` 行；§10.4 增「首小时体验层（FHE）」段（三入口 + `onboarding_full` 同批断言、V0 子集、`FHE-T17` → `docs/evidence/walkthrough/`）；§14.4 族表补 `FHE-T01…T20` | BF-04 |
| 9 | `从零开始…/11-UI与图标设计规范.md`:37/:656/:662/:1059 | §1.2 吐司规则补 3 条/6 s/5 s/125 ms 与「5 条 `[V1]`」；§6.3 后注 `ONB-T12/13/14`；§6.4 补 toast 色盲口径 `ONB-T14`；§9.4 增 FHE 走查行（`FHE-T01/02/03/06/08/09/17`） | BF-01 残余 |
| 10 | `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`:192/:197/:200–201/:639/:817/:818/:987/:1020 | UI-SCR-14 增 V0 口径注；UI-SCR-15「上限 5 条」→「上限 3 条（V0；5 条 `[V1]`）」×2 + 验收引 `FHE-T07`；F-168 增 V0 口径与 `FHE-T01…T20`；PLY-02 增单一口径 A 与 V0 三项数值口径；PLY-03 增 `FHE-S1…S5` 映射；§7.5 P0 行注 V0 只做最少提示；§7.5 T-next 后增「T-next 首小时验收口径」注 | BF-09 |
| 11 | `synthesis/blueprint/CONTRACTS-R0.md`:1025–1033 | §8.4 新增「ONB/FHE 首小时验收条目（验收条目类候选）」：`V04-ONB-01` 登记 `FHE-T01…T20`/`ONB-T01…T22` 族与 V0 子集；**不改版本号、不改四表、不发明契约类型** | 主进程口径③（可选登记） |

改动文件数：**11**（草案 8 章：00/01/11/14/16/17/26/27；spec 1；GAME_DEV_REQUIREMENTS 1；CONTRACTS-R0 1）+ 本日志。条目：FHE-T 族 20 条在 14/26 全量登记、V0 子集 13 条在 16 M9/V0b/01 §8.2/26 §1.4 挂点；ONB-T 22 条维持 fix-r2-d 登记并补 V0 口径注；27 增 T310–T312、K2-80/81、§6 一行、调研依据 2 行；GAME_DEV 8 处；R0 1 条候选。

## 2. 去重/跳过记录（并发编辑）

- **fix-r2-d 已完成、未重复**：11 §7.3 `P/I/T/F2`、§5.4.2 `icon_power_cancel_hazard`、§9.4 `M-11-12`；14 §1.3 `ONB-T01…T22`、§10.4 ONB 段、§14.4；16 M9「首小时/教学与帮助」交付与 ONB 验收段；26 §1.1 `--play onboarding_full.ron`、§1.4 `onboarding_full`、§2.1/§2.2/§3.4 ONB 行；00/17/27 `CONTENT_ONBOARDING_TUTORIAL.md` 行。本任务仅在其后补 FHE 层与主进程口径注，未重复登记 ONB。
- **BF-08（第 28/29 章）**：**跳过**——盘上为 00–27 共 28 章，主进程口径未新设章节；`FHE_ONBOARDING_SPEC.md` 作为补充规格稿登记 00/17/27 索引，`FHE-T*` 落 14 §1.3/26 §2.2、16 M9/V0b 挂点（已写入 spec §0.0）。
- **BF-10（INBOX）**：`fhe-onboarding-spec` 子进程已追加（`INBOX.md`:1337–1342），未重复。
- **并发说明**：编辑期间 `fix-r2-d`（22:23 结束）、`state-steward`、`content-abilities-effects` 等在跑。所有编辑均先重读目标行再精确替换/受控追加，未整章重写；未发现与并发编辑冲突（以盘上最新为准）。编辑后 `state-steward` 的提交 `7b245f1`、`05f7c85` 已把 01/00/11/14/16/17/26/27/FHE spec/GAME_DEV_REQUIREMENTS 改动一并提交（工作树与其一致，复核无丢失）；本任务自身 commit 仅含 `CONTRACTS-R0.md` + 本日志。
- **未改**：`V0_PLAYABLE_SLICE.md`（只读引用，未改其 §6.2 #8 文字；冲突以它为第一权威由 16 M9/01 §8.2/26/14/GAME_DEV 注记处理）；`repos/`；`workspace/state/*`；任何代码；未 push。

## 3. 文档校验

| 校验 | 结果 |
|---|---|
| `node workspace/scripts/audit_blueprint.mjs --doc NN`（00/01/11/14/16/17/26/27，改后） | 8/8 **error=0**、断链 0、跨章引用失效 0、警告数与改前基线一致（00 23 / 01 3 / 11 2 / 14 6 / 16 6 / 17 10 / 26 7 / 27 33）；`--strict` 全部 exit=0；无戳数字为 warn 级（基线持平，仅新增内容内少量项目编号数字） |
| `node workspace/scripts/audit_reports.mjs` | `total=43 ok=37 warn=6`（与改前基线一致；本任务未改 reports/） |

## 4. 遗留/说明

- `FHE-T01…T20`、`ONB-T01…T22` 现状全部 `[未运行]`（无实现/执行记录，不写通过）；V0 子集依赖 V0-05/07/09/10/11/12/17 等实现任务。
- `FHE_ONBOARDING_SPEC.md` 正文未逐处改写；凡与主进程 4 项裁决不一致处，以顶部 §0.0 为准（已写入 §0.0 说明）。
