# game-dev-requirements 更新日志

| 日期 | 触发 | 变更 | 计数 | 备注 |
|---|---|---|---|---|
| 2026-12-18 | 任务 `game-dev-requirements`（用户要求补全完整游戏开发需求：功能/页面/UI/画面） | `GAME_DEV_REQUIREMENTS.md` v1.0 → **v2.0**：§1 页面详细规格 20→31（每页 9 字段 + 优先级表 + 缺口来源摘要）；§2 功能 F-01…F-186（18 组）；§3 ART-01…40；§4 AUD-01…28；§5 PLY-01…30；§6 NFR-01…47 + ARCH + 门禁；§7 差距矩阵（main `7ccccd7`、18 在飞分支、缺口汇总、T-next-01…16）；§8 编号规则/双向覆盖（58 MUST + X8）/更新协议/待回填 G-1…G-10/变更记录。新建 `GAME_DEV_REQUIREMENTS-SUMMARY.md`（≤1200 字）；INBOX 追加 1 条 | UI-SCR 31（缺口 24/待合 4/数据基础 3）；F 186（已实现-最小 51/待合 46/缺口 89）；ART 40；AUD 28；PLY 30；NFR 47；T-next 16 | 基线以 `git log main`（`7ccccd7` ← `5e37b6e` ← `e557e4f`）、`impl_tasks.csv`、各 `impl-review-*-SUMMARY.md`（20:51–21:05）为准；纠正旧总账「1×2×4×」为 11 章 1/2/5/10/25/50/100×；未改任何蓝图章正文、未访问 `repos/` |

| 2026-12-17 | Ideas 裁决回填 `apply-ideas-verdicts-i09`（I-09 可编程竞技场：不进 V1 主线；P0 离线 spike；P1 五道门控；V2 候选） | `GAME_DEV_REQUIREMENTS.md` v2.1 → **v2.2**：新增 §2.20 F-192…F-196（竞技场离线 spike P0 不排主线 / 五道门控 / 独立 `wb_arena` V2 候选 / 共享规则包·脚本包哈希与默认禁用 P2 / 本地 ELO·关卡·观战·离线解说 P2），状态均 `[延后]`（V2 候选·门控未过不启动）；§1 加 I-09 注记与优先级表 V2 候选行；§7.5 加 I-09 不在本批注；编号范围 F-01…F-196、20 组；`-SUMMARY.md` 追加「后续回填（v2.1/v2.2）」 | F 196（已实现-最小 51 / 待合 46 / 缺口 99；F-192…F-196 `[延后]` 5 条） | 依据 `synthesis/ideas/I-09-arena-programming/verdict.md`、23 §4.7、`CONTRACTS-R0.md` §8.3（`V04-11…V04-16`）；不进 V0/V1，不占 T-next |
