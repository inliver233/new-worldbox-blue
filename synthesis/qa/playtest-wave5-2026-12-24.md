# 冷启动试玩复评 · Wave-5（main `13002b9`，2026-12-24）

> 子进程 cold-playtest-wave5（按 `AGILE_PLAY_PROTOCOL.md` §6：新玩家视角、不读源码）｜被测：main `13002b9`（= `9839f4f` 游戏代码相同），release CPU 离屏 `wb_app`/`wb_headless`，另参 Bevy 窗口版实测（见 `playable/`）｜证据目录 `tmp/recovery/playtest-wave5/`（v0-en/zh、v0flow/zh、v0smoke、daynight、onboarding/zh、scenario、scenario-512、scenario-dual、scenario-real、longrun、longrun-2、soak 等）。
> 说明：子进程成稿前被上游 API 抖动中断，本报告由主进程依据其落盘草稿 `tmp/recovery/playtest-wave5/DRAFT.md` 与证据目录整理定稿；所有数字均为实跑。

## 0. 一句话结论

**评分 7.0/10（Wave-1 为 3.0/10）——从「不可玩」变为「可玩的第一版」**。V0 八步闭环 **8/8 PASS**；中文全界面、观察器有真实姓名/原因、神力真实生效、存读档回到同一 tick、longrun 性能 PASS。距离「愿意长期玩」仍差：神力面板残留 `PENDING` 文案、引导步骤与界面不同步、人只是「觅食+生老病死」没有工作/建造/聚落感、雨天/夜景视觉弱、512² 场景神力断言不适用、1024² soak p99 略超预算。

## 1. 八步闭环（`v0_flow`，45/45 步，13 图，`state_hash=b285ca78a42c757d`，en/zh 一致）

| # | 步骤 | 判定 | 证据 |
|---|---|---|---|
| 1 | 新游戏 | PASS | 主菜单→新世界（种子 3271/1024²/Watershed）→加载→进入世界 |
| 2 | 生成/首帧 | PASS | 首帧真实像素地形+HUD+小地图+中文 |
| 3 | 看到画面 | PASS | 真实资产地形/植被/居民/水域；四时段光照 |
| 4 | 时间流动 | PASS | 1×/2×/5×/10×、暂停、逐步；tick/年季日 HUD 更新 |
| 5 | 生物活动 | PASS | 居民移动、觅食、出生/死亡；观察器显示「Kaeloth Crawford 男 21Y 动作 静止 原因 安全 健康 100% 位置 112,242 家庭 HH #1 聚落 SET #1」 |
| 6 | 神力干预 | PASS | 选 FIRE→点击世界→`POWER #16: 神力已生效 (5 CELLS)`，世界出现火格；越界被拒 |
| 7 | 存读档 | PASS | 存 tick 67→续跑到 88→读档回 tick 67 同 `state_hash` |
| 8 | 继续游玩 | PASS | 读档后继续推进、再存、退出 exit 0 |

其它实跑：`scenario v0_slice --driver sim` **19/19 PASS**、`--dual` 双跑一致、`--driver real` 19/19 同 hash；`first-minute` 13/13；`longrun --driver auto --size 512 --ticks 2000` **verdict PASS**（p50 0.0125 / p95 0.3125 / p99 0.8167 ms，max 6.58 ms，5 tick 超预算，pop 64→74，panic 0）。

## 2. 10 问评分（yes 4 / partial 6 / no 0 → 7.0/10）

| # | 问题 | 判定 | 理由 |
|---|---|---|---|
| Q1 | 第一眼是否像一个真正的游戏？ | partial | 真实资产+中文+HUD 齐全，但主菜单无插画、水体噪点、调试字残留 |
| Q2 | 能否顺利开始一局新世界？ | yes | 主菜单→新世界→生成→进入，≤数秒（512²） |
| Q3 | 世界是否在动、有生命感？ | yes | 人口 64→74，移动/觅食/出生/死亡，编年史有记录 |
| Q4 | 玩家干预是否有效且反馈清楚？ | partial | 神力真生效有 toast，但面板仍写 `CAST: V0-07 PENDING` 误导 |
| Q5 | 能否看懂发生了什么（观察器/编年史）？ | partial | 观察器 13 字段有真实姓名/原因；编年史仍偏日志式、部分裸 token（`LIFE BIRTH`/`CUSTOM`） |
| Q6 | 存读档是否可靠？ | yes | 回到同 tick 同 state_hash，可续玩 |
| Q7 | 画面是否达到像素游戏基本水准？ | partial | 陆地精灵不错，水体噪点/远景 LOD/人物单一/雨夜弱（见 visual-review 6.3/10） |
| Q8 | 中文与文案是否自然？ | partial | 中文渲染完整；残留 `V0.1 第一屏`、`PERSON #1`、`HH #1/SET #1`、`POWER #16` 等开发 token |
| Q9 | 性能是否可接受？ | yes | longrun 512² p99 0.82 ms PASS；1024² soak p99 5.68 ms 略超 4 ms 预算（21 tick 超预算，max 46.6 ms） |
| Q10 | 是否想再开一局 / 想继续玩下去？ | partial | 第一局新鲜感够；中后期目标感弱（无工作/建造/聚落/灾害/动物捕食） |

## 3. 与 Wave-1（3.0/10）逐项对比

| 项 | Wave-1（01bda43） | Wave-5（13002b9） |
|---|---|---|
| 神力 | 仅预览 `CAST: V0-07 PENDING`，世界无变化 | 真生效（fire 烧格、rain/lightning 等 12 handler），越界被拒 |
| 人口 | 240 tick 64→0 | 64→74（出生/死亡/觅食） |
| 语言 | 全英文 | 中文全界面（`--lang zh`），观察器姓名/原因/目标有值 |
| 画面 | 程序化图集、灰色噪点 | 真实像素资产、四时段光照、HUD/小地图 |
| 存读档 | 重生成+回放过渡 | T2 真段存档，回到同 tick 同 state_hash |
| longrun | FAIL（p99 46–131 ms） | PASS（p99 0.82 ms） |
| 八步 | 走到第 5 步、第 6 步阻断 | 8/8 PASS |
| 评分 | 3.0/10 | **7.0/10** |

## 4. 阻断/困惑 Top 3（玩家视角）

1. **神力面板文案与实际不符**：仍显示 `CAST: V0-07 PENDING` / `施放待 V0-07 接线` / `待接内容表`，但实际已能施放（toast `POWER #16: 神力已生效 (5 CELLS)`）——纯文案残留，最伤「成品感」。
2. **引导步骤与界面不同步**：ONB 第 3 步让点「为什么」，界面没有该元素；教学卡停在 1/10 而面板已切到神力步骤。
3. **CLI 不一致**：默认（无 bevy）构建里 `--screenshot-script v0` 可直接跑，但 `daynight`/`onboarding`/`v0_flow`/`v0_smoke` 需 `--headless` 否则 exit 1「requires bevy_view (or use --headless)」；`scenario --size 512` exit 2（`powers_used expected>=5 actual=0`，场景坐标按 1024² 校准）。

## 5. 最想修的 5 件事

1. 去 `PENDING`/`V0.1`/`POWER #16`/`PERSON #1`/`HH #1`/`SET #1`/`LIFE BIRTH` 等开发 token（→ polish-no-proto）。
2. 引导步骤与界面同步（ONB 步骤元素存在性校验）。
3. 1024² soak p99 压到 ≤4 ms（→ soak-600-fix）并统一 CLI 的 `--headless` 语义/场景 512² 兼容。
4. 画面 P0：水体噪点、0.25× 远景 LOD、人物/动物多样性、雨/夜视觉（→ art-water-lod / art-entity-variety / art-night-rain-r2）。
5. 世界「有事发生」：工作/建造/聚落/灾害/动物捕食（→ econ-jobs-wire / poli-wire / wx-runtime / fauna-behavior-visual）。

## 6. 结论与建议

- V0 可玩闭环已成立（独立试玩口径 7.0/10、八步 8/8），可作为阶段性可玩版本交付（`E:\新worldbox项目调查\playable\`）。
- 距 `m9-v0-playable` 出口：verify_v0 需清零 F.app_soak/G.budget/G.perf_regress（E 已随 shots-rebaseline-4 转绿）；观感与「世界有事发生」按 V1a 优先级继续推进。
