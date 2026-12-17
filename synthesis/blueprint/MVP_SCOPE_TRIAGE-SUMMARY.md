# MVP_SCOPE_TRIAGE 摘要（2026-12-18，任务 `mvp-scope-triage`）

主文件 `synthesis/blueprint/MVP_SCOPE_TRIAGE.md`（v1.0，904 行 / 约 1.45 万汉字）。只读依据 `GAME_DEV_REQUIREMENTS.md` v2.2（372 条；v2.0 口径 362 条）、`V0_PLAYABLE_SLICE.md`、`FHE_ONBOARDING_SPEC.md`、`patrol-g/arch-layering/patrol-b/c/d/e/f`、`queue.md`、`impl_tasks.csv`、`game_merge_status.md`、I-01…I-09 裁决、`game` main `1a8754d` 与 `game-worktrees/` 快照（未读 `repos/`；未改其他在飞文件）。

## 分级统计（现行 v2.2 372 条）
- **MVP-V0 174 / V1 142 / V2 32 / CUT/冻结 24**（折算 v2.0 口径 362 条 = 174/140/30/18）。
- 分族：UI-SCR 8/14/4/5；F 97/66/17/16；ART 23/17/0/0；AUD 3/24/1/0；PLY 9/12/6/3；NFR 34/9/4/0。
- **V0 必须 8 页**：UI-SCR-01/02/03/04/05/06/09/12（+15 的 toast/提示条/RefuseReason 子集随 HUD）。其余 V1：07/08/10/11/14/15/17/18/21/22/26/27/28/29；V2：16/19/25/30；CUT：13/20/23/24/31。
- **T-next 16 项**：MVP-V0 11 项（01/02/03/06/07/08/09/10/12/13/15；其中纯阻塞首次可玩的关键 9 项 = 01/03/06/08/09/10/12/13/15，02/07 已合收尾）；V1 5 项（04/05/11/14/16）；0 项 V2/CUT。
- **CUT/冻结**：I-09 F-192…196、I-08 P2 铸造器、I-05 D-lite、4096²、content batch2/3（F-127）、SHOULD/MAY（F-183/184）、Mod UI/钩子/热重载/分发（UI-SCR-13/F-129/130/180/PLY-20）、联机（UI-SCR-20/PLY-21）、LLM 叙述（PLY-22）、回放剪辑/成就/编辑器（UI-SCR-23/24/31）、`Coin`（F-81）等。

## V0 最短可玩路径（18 个阻塞项）
- 已合：wbdata/wbworld/wbsim(life/econ/ai/poli/story)/wbpath/wbsave/wbrender/wbapp 骨架/audio 数据/wbmod/wbnarrative/timeline/wbhash/seedshare v2/patrol-D。
- 在飞 WIP：`v0-01-wbapi-contracts`（已提交 `45353a2`，待审合）、`arch-sim-composition-root`+`v0-05-session-bootstrap`（合并为 V0-02）、`m1-gen-spinup-preview`、`i6-powers-handlers`+`i6-wx`、`i6-realdriver`+`v0-slice-scenarios`、`i5-first-screen`（V0-09/10/11）、`i6-real-assets-a1`+`i5-atlas`、`arch-passgrid-cell-fix`、`i0-verify-entry`+`fix-patrol-e-ci`、`content-fix-lab`（修 `i6-content` Blocked P0×2）。
- **未派硬缺口 4+ 项**：`v0-03-session-save-roundtrip`（真实段编码+DA-06+18A ≤8 MiB+CommandQueue 恢复）、`v0-06-fauna-behavior`（姓名/动作/原因/目标/移动）、`v0-12-hud-panels`（HUD/观察器/编年史/存档面板+输入路由）、`v0-17-chronicle-feed`（事件生产者+SimChronicle）；`v0-16-verify-v0` 随后。
- 关键路径：`v0-01` → `SimSession(V0-02)` → `V0-05/06/07/13/14` → `V0-08` → `V0-09/10/11/12` → `V0-16`；并行度 8–10。建议冻结/降并发 `i3-wbnet`、`content-batch2`、`i3-m5-custody-jobs-build`、`i6-audio-kira`、`i6-evo-observatory-p0`、`i6-perf-regress`、`i6-baseline`。

## 敏捷节拍
Iter-0 解阻+冻结 → Iter-1「生成→看见世界」→ Iter-2「时间流动+生物活动+神力」→ Iter-3「编年史+存读档续跑」→ Iter-4「首分钟 FHE+截图/artqa+soak」→ Iter-5「V0 验收审校+M9 出口」；每迭代 1 个可玩 build 增量 + 出口 DoD（V0-P/FHE-T 子集）+ 可砍项 + 并行数（10–12→8–10→10–12→6–8→5–7→3–5）。

## 质量 vs 速度
红线每轮必做（fmt/clippy/test、独立审校含分层/D40、确定性 L1、依赖方向、防 panic、截图/JSON 证据、接入主循环、状态回填、内容/artqa、许可合规）；存量债（unwrap 清理、类型多源、空壳边、大文件拆分、性能微优化、额外资产、文档回填）入 hardening backlog（V0 关闭后 1–2 轮）。

## 5 条建议
① V0 前冻结 24 条 CUT/冻结项与 6–8 个非 V0 在飞任务，合并只收 MVP-V0/阻塞可玩修复；② 立刻审校合 `v0-01-wbapi-contracts` 并收口 `content-fix-lab`/`i6-wx`/`i5-atlas`/`arch-passgrid`/CI；③ 合并并行 WIP 并补派 4 个缺口任务（V0-03/06/12/17）；④ 按 Iter-0…5 推进、每迭代末 FHE/playtest 检查，只按 V0-P/FHE-T 判进度；⑤ 质量红线不降、存量债入 hardening，并请主进程裁 FHE-R07/R14 与 M9 出口口径（龙版/12 神力移 M10 早期）。

## 待回填
§1.9 给出机器可读 JSON（各 ID 标签统计/V0 页面/T-next/阻塞分支）与总账 WON'T 附录建议，供 `game-dev-requirements` 子进程合入；本任务未改 `GAME_DEV_REQUIREMENTS.md`。
