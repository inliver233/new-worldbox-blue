# 蓝图审计 r2 快照说明（blueprint-audit-r2-notes）

> 对应快照：`synthesis/qa/blueprint-audit-r2.md`、`synthesis/qa/blueprint-audit-r2.json`（由 `workspace/scripts/audit_blueprint.mjs` 生成，快照时间 **2026-12-17T11:26:50.650Z / 19:26 本地**；`r2.md` 内部标题沿用脚本硬编码的“blueprint-audit-r1”字样，文件本身为 r2 快照）。
> r1 基线未动：`blueprint-audit-r1.md`（sha256 `19772fae…`）、`blueprint-audit-r1.json`（sha256 `7414f92d…`）与任务前逐字节一致。
> 说明：本次为 R1 并发写作中途快照（`R1_per_chapter_fusion=in_progress`）；快照后仍有章节与原型文档落盘（如 `prototype-results-save.md` 11:28Z 出现），下文数字均以 11:26:50Z 快照为准。

## 1. 28 章完成/缺失清单（以 r2 快照为准）

| 状态 | 章 | 说明 |
|---|---|---|
| **R1 已完成（结构全部达标）** — 24 章 | 01–17（17 章）+ 19–25（7 章） | 头信息 OK、5 节骨架 OK、CJK ≥ 下限、C/GAP 全覆盖（00/18 除外） |
| **仍为 v0 形态（R1 波次 4 未落盘，预期）** — 2 章 | `00-总纲要`（3274/5000 字，0/5 头信息，1/5 骨架）、`18-启动提示词`（1139/2000 字，0/5 头信息，0/5 骨架） | `R1_CHAPTER_BRIEFS.md`：00 = 保留+修订｜波次 4；18 = 需重写｜波次 4 |
| **缺失（新增章，R1 波次 4 未落盘，预期）** — 2 章 | `26-Demo与逻辑验证用例集.md`（下限 5500）、`27-术语表与决策记录索引.md`（下限 4500） | 同上：新增｜波次 4 |

- 快照计数：章节 28（存在 26 / 缺失 2）；words_below_min 2（00/18）；header_ok 24；sections_ok 24；C/GAP 提及 151/174。
- 全书唯一未被任何章节提及的认领编号：`GAP-23`（预期由 00 / 27 章落盘后覆盖）。
- 注：19、20 章文件名含 `/`，在 Windows 上实际落为嵌套目录（`19-元素与网格物理(CA/气压/热/化学).md` → `19-元素与网格物理(CA/` 目录），审计按路径字符串可读到内容（19：18017 字、20：20356 字），但 `global.unauthorized_files` 将两段顶层目录名列为未授权项（见 §5 真实问题）。

## 2. r1 → r2 关键数字变化

| 指标 | r1（19 章存在，11:06Z） | r2（26 章存在，11:26Z） | 变化 |
|---|---:|---:|---|
| present / missing | 19 / 9 | 26 / 2 | +7 / −7（19–25 落盘） |
| header_ok / sections_ok | 15 / 15 | 24 / 24 | +9 / +9 |
| words_below_min | 4 | 2 | −2（14/16 达标；余 00/18） |
| **errors** | **91** | **56** | **−35** |
| **warnings** | **178** | **214** | **+36** |
| unstamped_total（行数） | 2698（1313 行） | 5473（2567 行） | +2775（新增 7 章 + 14/16 扩写） |
| anchors_total / checked / invalid | 905 / 251 / 22 | 1352 / 368 / 22 | +447 / +117 / 0（同一批 22 条，仅 03 章行号位 815/852/964→824/861/973） |
| C/GAP mentioned | 102/174 | 151/174 | +49 |
| terms_forbidden / terms_review | 1 / 111 | 2 / 135 | +1 / +24 |
| crossrefs（失效） | 7（2） | 17（1） | +10（−1） |
| broken links | 27 | 29 | +2（21 章新增 2） |
| not_found（as_fact） | 21（0） | 24（0） | +3（as_fact 恒 0） |

逐章 errors 变化：14 章 12E→1E、16 章 15E→1E（R1 重写后仅余 1 条）；05/10/12 章各 1E→0E；19–25 章由 MISSING（1E）→ 0E 落盘；**新增/残留**：16 章新增 forbidden_term 1 条（原 15E 已清）、21 章 broken_link +2。errors 仍集中在 00（19E）、18（11E）、08（9E）、15（5E）、11（4E）、03（3E）、07/14/16（各 1E）、26/27（各 1E，缺失）。

## 3. error 分类（r1 → r2）

| 类型 | 级别 | r1 | r2 | 归属 |
|---|---|---:|---:|---|
| missing_file | E | 9 | 2 | **预期**：26、27（波次 4 新增章） |
| header_missing | E | 4 | 2 | **预期**：00、18 |
| header_no_r1 | E | 4 | 2 | **预期**：00、18 |
| section_missing | E | 17 | 9 | **预期**：00（4 节）、18（5 节） |
| words_below_min | E | 4 | 2 | **预期**：00、18 |
| cgap_unmentioned | E | 28 | 14 | **预期**：00（12 个编号）、18（2 个编号） |
| broken_cross_ref | E | 2 | 1 | **预期**：14:662 “见 26 章”→ 目标章未落盘 |
| **invalid_anchor** | E | 22 | 22 | **真实问题**：03×3、07×1、08×9、11×4、15×5；全部 `file_missing`，3 条路径含 `...` 省略 |
| **forbidden_term** | E | 1 | 2 | **真实问题**：16:596 `相机决定 LOD`；18:20 `最多 3 个子进程`（18 章波次 4 重写时应消除；r1 已存在） |

## 4. top 10 问题类别（r2，按数量；含 warning）

| # | 类别 | 级别 | 数量 | 性质 / 说明 |
|---:|---|---|---:|---|
| 1 | `unstamped_numbers`（无戳数字） | W | 26 章 / 5473 处（2567 行） | **真实问题（批量）**：25 章 826、10 章 541、20 章 501、13 章 425、21 章 354；需 R2 证据戳补全（非结构阻塞） |
| 2 | `term_review`（旧词/裁决关键词人工复核） | W | 135 | **真实问题（复核）**：`old-16b-manual` 77、`camera-lod-mention` 12、`old-term-behavior-tree` 11、`old-river_flow` 8、`9600w` 8、`serde-default-migrate` 6、`3d-geometry` 3、`old-bevy-018` 2、`old-MAX_TOWNS` 2、`old-6-texel` 2、`old-rsv` 1、`old-17b` 1、`old-12ms-flowfield` 1、`biome-23` 1 |
| 3 | `broken_link`（内部 Markdown 链接失效） | W | 29 | **真实问题**：08 章 14 条、12 章 13 条（指向 `../research/current-architecture.md`、`../research/politics-research.md`、`../research/settlement-chains.md`、`../industry.md`、`../simulation.md`、`../realms.md`，均非草案目录内文件）；21 章 2 条（`21-天气灾害与神话神力.fusion-notes.md` 不存在） |
| 4 | `not_found_mention`（【未找到依据】出现） | W | 24（asFact 0） | **真实问题（抽查）**：15 章 14、13 章 6、10/14/16/25 各 1；均限定语境，未当事实 |
| 5 | `invalid_anchor`（失效锚点） | E | 22 | **真实问题**：见 §3；03 章在飞可能重写，其余 07/08/11/15 需 owner 补全真实相对路径 |
| 6 | `cgap_unmentioned`（未提及认领 C/GAP） | E | 14 | **预期**：00×12、18×2（均为 v0 波次 4） |
| 7 | `section_missing`（骨架缺节） | E | 9 | **预期**：00×4、18×5 |
| 8 | `missing_file`（新增章缺失） | E | 2 | **预期**：26、27 |
| 9 | `header_missing`+`header_no_r1`+`words_below_min` | E | 6 | **预期**：00、18 |
| 10 | `forbidden_term`（禁用表述） | E | 2 | **真实问题**：16:596 `相机决定 LOD`；18:20 `最多 3 个子进程` |
| — | `broken_cross_ref` | E | 1 | **预期**：14:662 → 26 章 |
| — | `unauthorized_files`（global，不计 error） | — | 2 | **真实问题（文件系统）**：19/20 章名含 `/` 被拆为嵌套目录，审计列为未授权项 |

## 5. 区分结论

- **R1 在飞导致的预期项**（待波次 4 落盘自然消失）：00、18 两章的全部结构/字数/C-GAP 错误 + 26、27 两章缺失 + 14:662 对 26 章的跨章引用 + GAP-23 全书未提及（56 条 error 中占 32 条：00 19 条、18 的 10 条［不含 forbidden_term］、26/27 各 1 条、14 跨章引用 1 条）。
- **真实问题**（R2/owner 需处理）：
  1. `invalid_anchor` 22 条（03:3、07:1、08:9、11:4、15:5；全部 file_missing，3 条含 `...` 省略路径，其余缺 `src/` 等子目录）——最集中的 error 项。
  2. `forbidden_term` 2 条：16:596 `相机决定 LOD`（owner 改）；18:20 随波次 4 重写消除。
  3. `broken_link` 29 条（08:14、12:13、21:2）——08/12 指向不存在的 `../research/*`、`../industry.md` 等模板残留链接；21 指向自身 `.fusion-notes.md`（文件不存在）。
  4. 19/20 章嵌套目录（Windows 路径分隔符问题）：建议改名为无 `/` 文件名，并同步 `workspace/state/blueprint.json planned_new_chapters`、R1 任务书与引用。
  5. 人工复核类 warning：无戳数字 5473 处（R2 批量补戳）、term_review 135 条、not_found_mention 24 条（限定语境，可抽查）。
- **门禁阻塞判断**：已完成 R1 的 24 章中 17 章为 0E；其余 7 章为 03(3E)/07(1E)/08(9E)/11(4E)/15(5E)/16(1E)/14(1E)。其中 14 章 1E 为预期跨章引用（指向未落盘的 26 章）；已落盘章的真实 error = 22 条 `invalid_anchor` + 1 条 `forbidden_term`（16:596）= 23 条；加上 00/18 中 1 条 `forbidden_term`（18:20），全书 56 条 error = 预期 32 条 + 真实 24 条。

（附：r1 文件保留在 `synthesis/qa/blueprint-audit-r1.{md,json}`，sha256 与任务前一致；r2 文件为新增，未覆盖 r1。）
