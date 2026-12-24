# 冷启动试玩复评 Wave-5 — 摘要（main 13002b9，2026-12-24）

- **结论**：评分 **7.0/10**（Wave-1 为 3.0/10）——从「不可玩」变为「可玩的第一版」。V0 八步闭环 **8/8 PASS**（v0_flow 45/45 步、13 图、state_hash b285ca78a42c757d，en/zh 一致）。
- **10 问**：yes 4（Q2 开始一局/Q3 世界在动/Q6 存读档/Q9 性能）/ partial 6（Q1 第一眼/Q4 干预反馈/Q5 可读性/Q7 画面/Q8 中文文案/Q10 再开一局）/ no 0。
- **实跑**：scenario v0_slice 19/19、--dual 一致、--driver real 19/19；first-minute 13/13；longrun 512²/2000t verdict PASS（p99 0.8167 ms，pop 64→74，panic 0）；soak 1024² 60s p99 5.68 ms 略超 4 ms 预算（21 tick 超，max 46.6 ms）；`--size 512` scenario exit 2（powers_used=0，场景按 1024² 校准）。
- **阻断/困惑 Top3**：① 神力面板仍写 `CAST: V0-07 PENDING` 但实际已能施放（文案残留）；② 引导步骤与界面不同步；③ CLI 不一致（daynight/onboarding/v0_flow/v0_smoke 需 `--headless`；512² 场景神力断言不适用）。
- **最想修的 5 件事**：去开发 token（polish-no-proto）｜引导步骤同步｜soak p99 ≤4 ms + CLI/512 兼容｜画面 P0（水体/LOD/精灵多样性/雨夜）｜世界有事发生（工作/建造/聚落/灾害/动物捕食）。
- **证据**：`tmp/recovery/playtest-wave5/`（v0-en/zh、v0flow/zh、v0smoke、daynight、onboarding/zh、scenario*、longrun*、soak、DRAFT.md）；详版 `synthesis/qa/playtest-wave5-2026-12-24.md`。
- **说明**：子进程成稿前被上游抖动中断，由主进程依据其落盘草稿与证据目录整理定稿。
