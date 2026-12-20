# V0 关闭作战计划（2026-12-21 版）
> 只读规划产物（子进程 v0-closure-roadmap）｜2026-12-21｜未做任何 git 写操作。
> 快照：game `main` = **`9dc0e00`**（01:44，`merge(i6): evolution observatory P0`，较 A1/A5/A7 的 `f67303a` 前进 4 提交，新增 `wb_sim/src/observatory/*` 并改 `wb_sim/src/lib.rs`）；docs `main` = `c443b4f`（已推）。`git branch --no-merged main` = **26**。
> 实测基线：V0-P01…P18 **0 已满足 / 14 部分 / 3 未满足（P05/P08/P15）/ 1 未运行（P14）**（@`9933317`）；`verify_v0 --skip-cargo` **exit 1 / FAIL**（PASS 4 / FAIL 2 / PENDING 11 / SKIP 3）；U40 八步端到端 **0/8**；2026-12-21 复测 `longrun` 512²/2000t **p99 33.0 ms > 4 ms FAIL**（32/2000 tick 超预算，max 51.3）；T7-port WIP `v0_slice` **15 PASS / 4 FAIL / 0 PENDING**、`first-minute` 11/2。
> 权威引用：`V0_PLAYABLE_SLICE.md` §7.1（M9 出口 11 条）、`V0_ACCEPTANCE_CHECKLIST.md` §1/§1.1/§1.2/§3.2/§3.3、`V0_INTEGRATION_WIRING_PLAN.md` §3–§5、`tmp/recovery/A1/A5/A7`、`synthesis/qa/verify-v0-live-run-SUMMARY.md`。诚实纪律：未合分支不计已满足；未实跑记「未运行」。

---

## 0. 当前在飞状态（2026-12-21 01:44–01:58 实读）

- **main 已含非 V0 增量**：`9dc0e00` 合入 `feat/i6-evo-observatory-p0`（+7,914 行，改 `wb_sim/src/lib.rs`）→ 所有 sim 分支须先 rebase 到 `9dc0e00`，且需登记 D43 范畴。
- **T 波在飞**：`feat/v0-integ-t34`（T3+T4 并集，worktree **冲突中**：`wb_sim/src/{lib.rs, session/{host,mod,ports,tick}.rs}`、`tests/bootstrap.rs` UU）；`feat/v0-integ-t56`（T5+T6a 并集，**冲突中**：`session/{mod,systems,tick}.rs`、`tests/{bootstrap,session_root}.rs` UU；review 已过 powers 33 / session_root 21）；`feat/v0-integ-t2` @`29e2389`（T2 已 rebase 到 main，**1 ahead 待审合**；`v0_save.rs` 1634 行 + life/econ/ai/poli/story/wx/state codecs + WBH2）。
- **T7 在飞**：`feat/v0-T7-port` @`dc9c27e`（main+1，WIP 救回：`real_driver.rs` +1512、`real_scenario.rs` 1104、`cli.rs`、`scenario_runner.rs`、`wb_api/session.rs` +11、`wb_sim/session/ports.rs` +8；无报告；旧脏树 `game-worktrees/v0-T7-real-scenario` @`4f5525d` 仅留档）。
- **app 在飞**：`feat/v0-app-three` = `feat/v0-T8d-app-bridge` = `feat/app-soak` @`738d719`（7 ahead / 9 behind main；v0-10b 真实资产 + v0-14 输入/截图脚本 + v0-12 HUD 三合、重录 26 图）；T8d 桥与 `--soak` 尚未开工。
- **空分支/刚起 worktree（0 提交或仅未提交改动）**：`fix/verify-v0-calibration`（`scripts/verify_v0.mjs` +279 dirty）、`fix/bevy-default-gate`、`fix/hardening-r3`、`fix/perf-spike`（worktree `perf-spike-fix`）、`fix/life-births`、`fix/life-names`、`feat/cjk-font-render`、`feat/daynight-tint`、`fix/content-balance-v0`、detached `verify-baseline`。
- **可独立合入非 V0**：`feat/i6-perf-regress` @`036b4bd`（`thresholds.json` + `perf_regression.rs`，3 behind）、`feat/i6-headless-validate-content` @`f0ad109`（90 behind）；其余 18 条非 V0 分支（`i6-audio-*`、`hardening-s-batch-2/3`、`arch-ai-dsl-unify`、`content-registry-addendum`、`i3-m5-custody` 等）V0 冻结，不挡主线。

---

## 1. 目标与判据（V0 / M9 关闭 = 以下全部满足）

| # | 判据 | 权威条目 | 通过标准（可复跑） | 当前（`9dc0e00`/实测） | 责任节点 |
|---:|---|---|---|---|---|
| 1 | `verify_v0` A–G 全绿 | CHECKLIST §3.2 步骤 1；§3.3 | `node scripts/verify_v0.mjs` exit 0、`overall=PASS`、`complete=true`、0 FAIL / 0 PENDING；产出 `out/v0/v0_acceptance.json`；接入 `verify.mjs` | exit 1 FAIL（PASS 4/FAIL 2/PENDING 11/SKIP 3） | N19 |
| 2 | V0-P01…P18 全满足 | SLICE §1.2、§7.1 #1；CHECKLIST §1 | 18/18「已满足」+ 独立审校逐条核对证据 | 0 / 14 部分 / 3 未满足 / 1 未运行 | 见 §3 |
| 3 | 八步可玩闭环端到端 | CHECKLIST §1.2 #1；patrol-g §3.1 | ①新游戏→②生成→③看到画面→④时间流动→⑤生物活动→⑥玩家干预→⑦存读档→⑧连续游玩循环 **8/8 PASS** | 端到端 0/8（实现级 3 通 4 半通 1 未通） | N13/N14/N17 |
| 4 | DA-06 1024² 逐字节一致 | CHECKLIST §1.1 DA-06；SLICE §7.1 #2 | `v0_slice` save@120→load@121→240 终态 `world_hash` == 连续跑（逐字节）；save ≤ 8 MiB；1 字节损坏拒载 | main 仅 64²；分支 1024² 实测为旧基线 | N03/N13/N22 |
| 5 | 规范截图基线 8–10 张 | SLICE §7.1 #3；CHECKLIST §3.2 步骤 4 | `tests/screenshots/v0/` 10 张（≥8）命名（`01_main_menu`…`10_save_load_panel`）、1280×720、≥10 KiB、唯一色>32、亮度σ>2；容差 通道≤2 / 差异≤0.5% / MAD≤2；含夜景/神力/中文/真实资产 | **0 张 PNG**（仅 README） | N16/N18 |
| 6 | 独立可玩性审校 PASS | SLICE §7.1 #8；CHECKLIST §1.1 | D40 两问 + 12 端口替换演练（Null/Mock）+ 分层复审；落 `synthesis/qa/playability-review-m9*.md` | 未运行 | N20 |
| 7 | U39 Deep 巡检 | SLICE §7.1 #9 | `deep-m9-*.md` 覆盖 A–G；P0=0；P1 全 FIXED / WONTFIX / DEFERRED（带裁决与期限）；ledger 复验 | 未运行 | N21 |
| 8 | 无头验收 | SLICE §7.1 #2；CHECKLIST §3.2 步骤 2 | `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json` exit 0、19/19；`first-minute` 13/13；`--strict` exit 0；双跑 `world_hash` 一致 | 旧 `v0-08` 15 PASS/4 PENDING；T7-port WIP 15/4 FAIL | N13 |
| 9 | 稳定性与性能 | SLICE §7.1 #4；CHECKLIST 步骤 3 | `wb_app --soak 600 --metrics` panic=0、FPS P95≥60、step P95≤4 ms、RSS≤512 MiB、增长≤64 MiB；`longrun` 1024² P95≤4/P99≤8 ms、512² P95≤2/P99≤4 ms，`gate_eligible=true` | `--soak` 缺；longrun 512² p99 33.0 ms FAIL；Windows `rss_supported=false` | N08/N15/N19 |
| 10 | 确定性（UI/渲染不改哈希） | SLICE §7.1 #5 | 同 seed 同命令双跑 `world_hash`/截图同机一致；`--dual` 检查点化 < 10 s | `C.dual_run` 旧 PASS（legacy）；1024² 真驱双跑未跑 | N13/N16 |
| 11 | 架构/可替换性 | SLICE §7.1 #7 | 12 端口均有真实实现 + Mock/Null；`wb_app`/`wb_headless` 共用 `wb_sim::session`；deps 门禁绿；无 `wb_app::GameSession` 双栈 | 双组合根未收口 | N14/N19 |
| 12 | FHE M9 必测 13 条 + 3 人内测 | CHECKLIST §2；D43 | FHE-T01/02/03/04/05/07/08/09/10/11/12/15/16 有试玩记录；`playtest-wave-*` ≥7/10 且无阻断 | 13 条全未运行 | N17 |
| 13 | 状态回填 + tag + 双仓推送 | SLICE §7.1 #10；D35 | `GAME_DEV_REQUIREMENTS.md` §7.1 / `impl_tasks.csv` / `iteration-log.md` 回填；tag **`m9-v0-playable`**；docs + game 双仓推送 | 未做 | N23/N24 |
| 14 | PL-12 门 | SLICE §7.1 #11 | V0 关闭前不进入 C1 量产 / 多地图 / 多篇章 / 多神力广度 | 进行中（`9dc0e00` observatory 为非 V0 合入，需登记） | N24 |

---

## 2. 依赖图（24 节点；每节点：依赖 / 产出分支 / 验收命令见下表）

```mermaid
flowchart TD
  subgraph W1["Wave-1 合流（本轮在飞 → main）"]
    N01["N01 T3+T4 并集<br/>feat/v0-integ-t34"]
    N02["N02 T5+T6a 并集<br/>feat/v0-integ-t56"]
    N03["N03 T2 真实段存档<br/>feat/v0-integ-t2"]
    N04["N04 app 三合 rebase<br/>feat/v0-app-three"]
    N05["N05 门禁/稳定修复<br/>fix/bevy-default-gate + fix/hardening-r3"]
    N06["N06 perf-regress 合入<br/>feat/i6-perf-regress"]
    N07["N07 validate-content<br/>feat/i6-headless-validate-content"]
    N08["N08 长跑尖峰修复<br/>fix/perf-spike"]
    N09["N09 出生/姓名修复<br/>fix/life-births + fix/life-names"]
    N10["N10 昼夜/中文字形/内容<br/>feat/daynight-tint + feat/cjk-font-render + fix/content-balance-v0"]
    N11["N11 verify_v0 校准<br/>fix/verify-v0-calibration"]
  end
  subgraph W2["Wave-2 集成"]
    N12["N12 T6b 神力端到端接线"]
    N13["N13 T7 真实场景收编<br/>feat/v0-T7-port"]
    N14["N14 T8d app 会话桥<br/>feat/v0-T8d-app-bridge"]
    N15["N15 app soak + v0 截图脚本<br/>feat/app-soak"]
    N16["N16 规范截图基线 v0 10 张"]
    N17["N17 八步脚本 + FHE 13 条 + 3 人内测"]
    N18["N18 artqa 复跑 + 独立美术审校"]
  end
  subgraph W3["Wave-3 验收与关闭"]
    N19["N19 verify_v0 全量实跑 A–G"]
    N20["N20 独立可玩性审校（D40）"]
    N21["N21 U39 Deep 巡检 A–G"]
    N22["N22 DA-06 1024² 逐字节复核"]
    N23["N23 文档总账回填"]
    N24["N24 tag m9-v0-playable + 双仓推送"]
  end
  N01 --> N02 --> N03
  N01 --> N14
  N02 --> N12
  N03 --> N13
  N12 --> N13
  N12 --> N14
  N04 --> N14
  N13 --> N14
  N09 --> N13
  N09 --> N16
  N10 --> N16
  N14 --> N15
  N14 --> N16
  N13 --> N19
  N15 --> N19
  N16 --> N19
  N06 --> N11
  N11 --> N19
  N05 --> N19
  N07 --> N19
  N08 --> N19
  N19 --> N20
  N19 --> N21
  N19 --> N22
  N17 --> N20
  N18 --> N20
  N19 --> N23
  N20 --> N24
  N21 --> N24
  N22 --> N24
  N23 --> N24
```

| 节点 | 依赖 | 产出分支 | 验收命令 / 判据 |
|---|---|---|---|
| N01 T3+T4 并集 | 无（冲突解到 `9dc0e00`） | `feat/v0-integ-t34` → main | `cargo test -p wb_sim --test session_driver --test chronicle_session --test session_root --test bootstrap` + `cargo test --workspace --locked`；B-P1-1 两入口统一记 |
| N02 T5+T6a 并集 | N01 | `feat/v0-integ-t56` → main | `cargo test -p wb_sim --test fauna_session --test powers_session --test behaviors --test session_root`；`cargo test -p wb_headless --test powers_world_hash` |
| N03 T2 真实段 | N01、N02（接口冻结后 rebase） | `feat/v0-integ-t2`（`29e2389`） | `cargo test -p wb_sim --test save_v0_roundtrip --test session_root`；`cargo test -p wb_headless --test session_codec_roundtrip`；WBH2 对照 |
| N04 app 三合 | 无（可最早并行） | `feat/v0-app-three`（`738d719` rebase） | `cargo test -p wb_app --locked`；`wb_app --headless --shot-set v0_10 --screenshot-dir out/shots`；`--screenshot-script screens/hud` |
| N05 门禁/稳定修复 | 无 | `fix/bevy-default-gate`、`fix/hardening-r3` → main | 关 LAY-DEP-03 追认（D44）+ `arch.gate_config`；6 expect 清零 + D-36/D-37/D-38；`verify_all --fast` 27 PASS/0 FAIL；`cargo test -p wb_sim --test session_root` |
| N06 perf-regress | 无 | `feat/i6-perf-regress`（`036b4bd` rebase） | `docs/benchmarks/thresholds.json` 入 main；release 跑 `cargo test -p wb_headless --test perf_regression --release` 产 `perf_regress.json`（或 `WB_PERF_REGRESS_REPORT`） |
| N07 validate-content | 无 | `feat/i6-headless-validate-content`（`f0ad109` rebase） | `cargo run -p wb_headless -- validate-content --dir content --json` → exit 0 |
| N08 长跑尖峰 | 无（读 main 复测） | `fix/perf-spike` → main | `wb_headless longrun --seed 3271 --size 512 --ticks 2000 --driver auto --out out/longrun --json` verdict **PASS**（p99≤4 ms）+ 1024² p95≤4/p99≤8 |
| N09 出生/姓名 | 可与 N01/N02 并行草稿；合在 N03 后 | `fix/life-births`、`fix/life-names` → main | `cargo test -p wb_sim --test behaviors --test bootstrap`；`v0_slice` `births_observed`/`deaths_observed` ≥1；观察器 `NAME` 非空 |
| N10 昼夜/中文/内容 | app 侧在 N04/N14 后 rebase；内容数据可先行 | `feat/daynight-tint`、`feat/cjk-font-render`、`fix/content-balance-v0` → main | 四时段 tint + 雨粒子上屏；`--lang zh_cn` 中文不出现 `?`；content `validate-content` 0 error；8 神力清单收敛 + fire/meteor 限幅 |
| N11 verify_v0 校准 | N06（thresholds 路径） | `fix/verify-v0-calibration` → main | `node scripts/verify_v0.mjs --self-test` 29/29；适配 `--save/--load`、`--screenshot-script v0`/`--shot-set`、`--soak`、`perf_regress.json` 查找、F/G 口径 |
| N12 T6b 神力端到端 | N02 + N03（rebase） | `feat/v0-T6b-power-e2e`（新） | `cargo test -p wb_sim --test powers_session --test session_root`；`wb_headless scenario v0_slice … --driver sim`：`powers_used≥5`、`powers_refused≥1`、越界 `(5000,5000)` 拒 |
| N13 T7 真实场景收编 | N03、N12、N09；N01/N02 | `feat/v0-T7-port`（`dc9c27e`） | `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json` → exit 0、**19/19**、`save/v0_slice_120.wbs`；`first-minute` **13/13**；`--strict` exit 0；`--dual` 检查点化 |
| N14 T8d app 会话桥 | N04、N03、N12（+N01/N02） | `feat/v0-T8d-app-bridge` | `cargo test -p wb_app --locked`；`AppSession{inner: SimSession}` 退役 `wb_app::GameSession`；F5/自动存档走 `WbsvCodec`/`SaveStore`；观察器走 `entity_ext`；编年史走 `chronicle()`；神力 `submit`→回执→toast→撤销；`--lang zh_cn/en` |
| N15 app soak + 截图脚本 | N14（或 N04 起并行做脚本） | `feat/app-soak` | `wb_app --soak 600 --metrics out/soak.json` → panic=0、FPS P95≥60、step P95≤4 ms、RSS≤512 MiB、增长≤64 MiB；`wb_app --screenshot-script v0 --out <dir>` |
| N16 截图基线 v0 10 张 | N14、N10、N09 | `feat/v0-shots-baseline`（新，基于 `verify-baseline`） | `tests/screenshots/v0/*.png` 10 张入仓（1280×720/≥10 KiB）；重录 flat `01..10_*.png`；`verify_v0` E `baselines_present`+`capture_compare` PASS |
| N17 八步脚本 + FHE 13 + 内测 | N13、N14、N15 | `feat/v0-flow-script`（或 `feat/app-soak` 内） | `wb_app --screenshot-script tests/scripts/v0_flow.json`（八步闭环）；`synthesis/qa/playtest-wave-*.md`；FHE-T01/02/03/04/05/07/08/09/10/11/12/15/16 |
| N18 artqa + 美术审校 | N04、N10、N16 | `docs/evidence/artqa-*`（审校产物） | `node tools/art/validate_assets.mjs` 0 FAIL；`artqa-report.json`；独立美术审校 PASS（V0-13） |
| N19 verify_v0 全量 | N05–N08、N11、N13–N16 | 产物 `out/v0/v0_acceptance.json` | `node scripts/verify_v0.mjs` exit 0、overall=PASS、complete=true；A.test 全 workspace 绿 |
| N20 独立可玩性审校 | N17、N19、N18 | `synthesis/qa/playability-review-m9*.md` | 结论 PASS；D40 两问；12 端口替换演练；逐条核对 V0-P01…P18 |
| N21 Deep 巡检 | N19 | `synthesis/ops/patrols/deep-m9-*.md` | A–G 全类；P0=0；P1 全 FIXED/WONTFIX/DEFERRED；ledger 更新 |
| N22 DA-06 1024² 复核 | N19（C/D 阶段） | `out/v0/` 证据 | `C.save_resume_hash`/`D.da06_assertion`/`D.save_artifact`/`D.preserved_state` 全 PASS；`.wbs` 4.61 MiB ≤ 8 MiB |
| N23 文档总账回填 | N19 | docs 仓 main | `GAME_DEV_REQUIREMENTS.md` §7.1、`impl_tasks.csv`、`iteration-log.md`、`game_merge_status.md`、`SHARED_CONTEXT.md` 更新并推送 |
| N24 tag + 双仓推送 | N20、N21、N22、N23 | `m9-v0-playable`（game+docs） | game: `git tag m9-v0-playable` + `workspace/scripts/push_game_github.sh`；docs: `push_github.sh`；远端 hash 核对 |

> 串行合并顺序（单写者门）：`N05/N06/N07（独立）→ N04（app 三合 rebase）→ N01 → N02 → N03 → N12 → N09/N10 → N13 → N14 → N15 → N16 → N11 → N19`。

---

## 3. V0-P01…P18 落点（负责分支/任务 → 预计关闭波次）

| ID | 负责分支/任务 | 关闭波次（节点） | 关闭判据一句话 |
|---|---|---|---|
| P01 | N14 T8d（「读取」入口 + LocBundle i18n）+ N10 cjk 字形 + N04 资产图标；证据 N17 FHE-T01 / N16 `01_main_menu.png` | W2（证据 W3 签收） | 主菜单 5 项可用、≤3 s、中文正确、规范基线入仓 |
| P02 | N01 T3（`SessionBuilder`/`ContentBundle` 火种/session 驱动）+ N14（app 消费 + spin-up 150 进度）+ N04 v0-14 输入脚本 + N10 中文 | W2 | 改种子/1024²/开始进度可用，Cluster 数据驱动 |
| P03 | N04 v0-10b 真实资产 + N01/N02（T3/T5 火种+FaunaSystem）+ N14（app 走 `from_bootstrapped`、动物/聚落渲染）+ N10 | W2 | 1024² 首屏真实资产：≥8 生境、植被、生物精灵、火种聚落 |
| P04 | N04（v0-14 脚本）+ N14（TickClock 统一 `wb_api`/SimSession）+ N17 FHE-T10 | W2 | HUD 年/季/日/时段 + 1/2/5/10×、暂停、逐步，实测倍率有记录 |
| P05 | N10 `daynight-tint`（四时段 tint + 雨粒子/FX）+ N12 T6b（rain 真效果）+ N14 渲染 + N16 `04_world_near_night.png`/`07_power_effect.png` | W2 | 四时段色偏可见、雨有视觉且影响湿度/火 |
| P06 | N01/N02（T3/T5 注册 FaunaSystem/存档/视图）+ N09 life-births + N14 动物精灵 + N13 `births_observed`/`deaths_observed` | W2 | ≥3 类可观察行为（移动/觅食/躲捕/出生/死亡）有事件断言 |
| P07 | N02 T5（`SimView::entity_ext` 13 字段）+ N09 life-names + N14 观察器接 `SimSession::entity_ext` + N16 `08_observer_panel.png` | W2 | 姓名/性别/年龄/动作/原因/目标/需求/健康/位置全有值 |
| P08 | N02 T6a + N12 T6b（PowerSystem/8 神力/限幅）+ N05 D-37 + N13（`builtin_id`/`center`/越界拒）+ N14（submit→toast→undo→预览圈）+ N16 `07_power_effect.png` | W2 | 5 项神力预览圈/回执/可见后果/非法拒绝说明；越界 `(5000,5000)` 被拒 |
| P09 | N01 T4（9 类生产者）+ N14（`SimSession::chronicle()` + 中文模板 + 点击定位 + toast）+ N16 `09_chronicle_panel.png` | W2 | 出生/死亡/神力/天气/世界创建条目可点定位、toast |
| P10 | N03 T2（真实段）+ N14（`WbsvCodec`/`SaveStore` + AUTO_SAVE UI + 元数据）+ N16 `10_save_load_panel.png` | W2 | 手动槽 + 自动存档 + 成功与元数据（种子/时间/人口） |
| P11 | N03 T2 + N13 T7（Save@120/Load@121）+ N14 + N22/N19（verify_v0 C/D） | W2 实现 → **W3** 签收 | 读档同 tick；续跑与不中断 `world_hash` 逐字节一致（DA-06） |
| P12 | N03 T2 + N02（T5/T6a）+ N12 T6b（PowerState 入档）+ N22/N19 `D.preserved_state` | **W3** | 读档后人物/地形改动/神力冷却/事件日志都在 |
| P13 | N04 v0-14 输入脚本 + N10 真实资产 + N16 规范 `03/05/06` + N17 FHE-T03 | W2（基线 W3 签收） | 拖拽/键盘平移、滚轮锚点缩放、近远景有脚本化记录 |
| P14 | N14 + N15 `wb_app --soak 600 --metrics` + N19 `F.app_soak` | W2 实现 → **W3** 验收 | 连续 10 分钟混合操作不崩不卡、内存增长 ≤64 MiB |
| P15 | N08 perf-spike + N06 perf-regress + N15 app soak（FPS/RSS）+ N13 release metrics + N19 `F.longrun`/`G.*` | W2 修复 → **W3** 验收 | 1× ≥60 FPS、1024² P95≤4/P99≤8 ms、RSS≤512 MiB、`perf_regress.json` 无回归 |
| P16 | N13 T7（`--dual` + Keyframe）+ N16 截图容差 + N19 `C.dual_run`/E | **W3** | 同 seed 同命令双跑 `world_hash`/截图逐像素一致 |
| P17 | N13 T7（`v0_slice` 19/19、`first-minute` 13/13、`--strict`）+ N01/N02/N03/N12/N09 | W2 | `wb_headless scenario v0_slice … --driver sim` exit 0、四类产物齐、19 断言全 PASS |
| P18 | N16 基线 10 张 + N15 `--screenshot-script v0` + N14 + N10 + N18 artqa + N19 E | W3（基线产出 W2） | `tests/screenshots/v0/` ≥8（目标 10）张过校验与容差、独立美术审校 PASS |

**关闭波次统计**：P01–P10、P17 共 11 条在 **W2** 关闭（其中 P01/P13 证据于 W3 随 verify_v0 E 签收）；P11、P12、P14、P15、P16、P18 共 6 条在 **W3** 签收（P11/P14/P15/P18 实现/产出在 W2）。

---

## 4. 下一波（Wave-2）任务卡（10 张）

### W2-01 · T6b 神力端到端接线
- 目标：`SimSession` 阶段 1 走 `PowerRuntime` 真 handler + `PowerSystem` 入系统表；8 项 V0 神力（fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake）收敛 + fire/meteor 限幅；`PowerState` 冷却/充能/信仰入档；`RealDriver` 改用 `ContentBundle` 的 `power_id` 与 `center`（越界拒）。
- 基线：main（N02+N03 合入后）；关键文件：`crates/wb_sim/src/session/{tick,host,systems,ports,save,save_v0}.rs`、`crates/wb_sim/src/powers/*`、`crates/wb_headless/src/real_driver.rs`、`content/powers.ron`。
- 验收：`cargo test -p wb_sim --test powers_session --test session_root`；`cargo test -p wb_headless --test powers_world_hash`；`wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json` 中 `powers_used≥5`、`powers_refused≥1`。
- 风险：`session/tick.rs` 与 T2/T4 并集冲突；冷却字段漏档致 DA-06 不等。**时间盒：2.5 h。**

### W2-02 · T7 真实场景收编（`v0-T7-port` 收尾）
- 目标：把 WIP `dc9c27e` 的 4 FAIL 清零：`no_error`/`save_load_roundtrip`（`load_error=true`，虽终态 hash 相等）、`births_observed=0`、`deaths_observed=0`；`--strict`、`--dual` 检查点化（0/120/240）；补 `docs/V0_T7_REAL_SCENARIO_REPORT.md`。
- 基线：`feat/v0-T7-port`（`dc9c27e`，main+1）；关键文件：`crates/wb_headless/src/{real_driver.rs,real_scenario.rs,cli.rs,scenario_runner.rs,sim_save.rs}`、`wb_sim/src/session/ports.rs`、`wb_api/src/session.rs`。
- 验收：`wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json` → exit 0、**19/19 PASS**、save 4.61 MiB、产物齐；`first-minute` 13/13；`--strict` exit 0；`cargo test -p wb_headless --test real_scenario --test sim_driver --test v0_scenarios --test cli`。
- 风险：240 tick 内无自然出生 → 需主进程批准的「场景校准」（有据可查、不得伪造）；load 错误根因在 T2 restore 路径或 Save@N/Load@N tick 语义。**时间盒：3 h。**

### W2-03 · T8d app 会话桥（收尾 / 合并）
- 目标：`AppRuntime.session: Option<AppSession{inner: SimSession, content, view, meta}>`；退役 `wb_app::session::GameSession`/旧 `SaveBuilder` 重演路径；接 `ContentBundle`/`LocBundle`、`SimChronicle`、`entity_ext`、`PowerRuntime` submit 写路径、`WbsvCodec`/`SaveStore` + AUTO_SAVE、`wb_api::TickClock`。
- 基线：`feat/v0-T8d-app-bridge`（基于 N04 `738d719` rebase 到 main + N12/N03）；关键文件：`crates/wb_app/src/{session/mod.rs,app_shell.rs,state.rs,screens/mod.rs,panels/*,ui/i18n.rs,scene.rs,raster.rs,main.rs,lib.rs}`。
- 验收：`cargo test -p wb_app --locked`；`wb_app --headless --size 512 --seed 3271 --ticks 60 --screenshot-dir out/shots --metrics out/m.json`（population>0、tick≥60）；`wb_app --screenshot-script tests/scripts/v0_flow.json`；存读档往返 `world_hash` 一致。
- 风险：`panels/*` 直接访问 `sess.life/story` 字段 → 先 `WorldData` 视图化再换 session，每步 `cargo check -p wb_app`。**时间盒：4 h。**

### W2-04 · 规范截图基线 v0（10 张 + 重录 flat `01..10`）
- 目标：产出 `tests/screenshots/v0/`：`01_main_menu`、`02_new_world`、`03_world_near_day`、`04_world_near_night`、`05_world_mid`、`06_world_far`、`07_power_effect`、`08_observer_panel`、`09_chronicle_panel`、`10_save_load_panel`（1280×720/≥10 KiB/唯一色>32/亮度σ>2；seed 3271、固定 tick/相机/时段）；同步重录 `tests/screenshots/01..10_*.png` 与 metrics；补 `--screenshot-script v0` / `--headless --shot-set v0`。
- 基线：`feat/v0-app-three`（`738d719`）→ N14 合入后；关键文件：`crates/wb_app/src/{tour.rs,lib.rs,main.rs,headless.rs,metrics.rs}`、`tests/screenshots/v0/README.md`。
- 验收：`verify_v0` 阶段 E `E.baselines_present`/`E.baseline_validation`/`E.capture_compare` PASS；双跑截图逐字节一致；`node tools/art/validate_assets.mjs` 0 FAIL。
- 风险：夜景/雨/神力效果依赖 N10/N12 未到位 → 先出 8 张（跳过 04/07 的最晚节点），W3 前补齐；Bevy 与 headless 双路径像素差异。**时间盒：2.5 h。**

### W2-05 · `wb_app --soak 600 --metrics`
- 目标：`wb_app` 支持 `--soak <secs> --metrics <out.json>`：循环 `advance_realtime`/`step_one` 采样 FPS P50/P95、step_ms P50/P95/P99、peak RSS、内存增长、panic=0；`--quick` 15 s 冒烟；与 `scripts/soak.mjs`/`evaluateSoakMetrics` 字段对齐；`--audio-null` 可选。
- 基线：`feat/app-soak`（现指 `738d719`，N14 后 rebase）；关键文件：`crates/wb_app/src/{lib.rs,main.rs,headless.rs,metrics.rs}`、`scripts/soak.mjs`。
- 验收：`wb_app --soak 600 --metrics out/soak.json` → exit 0（panic=0、FPS P95≥60、step P95≤4 ms、RSS≤512 MiB、增长≤64 MiB）；`node scripts/verify_v0.mjs --soak-seconds 600` 的 `F.app_soak` PASS。
- 风险：Windows 无 `/proc` → `rss_supported=false`，需在报告中如实记 N/A 并接受 WARN（主进程裁决）；无窗口 headless 渲染下 FPS 口径需固定。**时间盒：2.5 h。**

### W2-06 · `verify_v0` 校准 + 全量实跑
- 目标：`fix/verify-v0-calibration` 合入（`scripts/verify_v0.mjs` +279：`--save/--load`、`--screenshot-script v0`/`--shot-set`、`--soak`、`perf_regress.json` 查找、F/G 口径、A.test `--no-default-features` 口径）；在干净窗口（E 盘余量 ≥8 GB）跑全量 A–G 并归档 `out/v0/v0_acceptance.json` + html + logs；把 `verify_v0 --json` 接入 `verify.mjs --full`/夜间 job。
- 基线：main（N11 分支上）；关键文件：`game/scripts/verify_v0.mjs`、`verify_v0.README.md`、`crates/`（仅读）。
- 验收：`node scripts/verify_v0.mjs --self-test` 29/29；`node scripts/verify_v0.mjs` → exit 0、overall=`PASS`、complete=true、0 PENDING。
- 风险：`--skip-cargo` 无法覆盖阶段 A；全量 test 时长与 E 盘占用（先清 `E:/rust/target-*` 并设配额）；阶段 B 的 `step_ms` p99（T7 场景 dev 跑 454.9 ms）落入 `G.budget`。**时间盒：2 h（首跑）+ 0.5 h/轮复跑。**

### W2-07 · 性能尖峰收尾（`fix/perf-spike` + `i6-perf-regress`）
- 目标：消除 main `longrun` 512² p99 33.0 ms（32/2000 tick 超 2 ms、max_debt_tick=649）与 1024² 尖峰；核查 WBH2 全图哈希在 `@50/@400`、Save/Load/Keyframe 与地形/天气写入后 `TerrainDigestCache` 失效的代价；T7 场景 240 tick 在 release 下 `step_ms` P95/P99 入预算；`dual` 检查点化 <10 s。
- 基线：`fix/perf-spike`（worktree `perf-spike-fix`，`9dc0e00`）+ `feat/i6-perf-regress`（N06）；关键文件：`crates/wb_sim/src/session/{host.rs,tick.rs,v0_save.rs}`、`crates/wb_headless/src/{longrun.rs,real_driver.rs}`、`docs/benchmarks/{longrun_thresholds,thresholds}.json`。
- 验收：`wb_headless longrun --seed 3271 --size 512 --ticks 2000 --driver auto --out out/longrun --json` → verdict PASS；`--size 1024 --ticks 2000` → p95≤4 ms、p99≤8 ms、`gate_eligible=true`；`cargo test -p wb_sim --test session_root` 缓存用例；`perf_regress.json` 无回归。
- 风险：增量地形摘要若改 `TerrainDigestCache` 命中语义可能破 `state_hash` 金值；时间盒内无法压到 8 ms 时按 §7.1 #4 走「降级并登记差距」但需主进程裁决。**时间盒：3 h。**

### W2-08 · 独立可玩性审校（D40）
- 目标：独立只读子进程逐条走 V0-P01…P18 证据复跑；必答「完整统一的整体游戏 vs demo 拼接」「每个合并对可玩闭环贡献」；12 端口（Session/View/Tick/Command/Content/Save/Renderer/Ui/Audio/Input/Chronicle/Asset）替换演练；双栈是否已收口（`wb_app` 无自带 `GameSession`）；产 `synthesis/qa/playability-review-m9.md` + `-SUMMARY.md`。
- 基线：N19 全量通过后的 main；关键文件：只读 `crates/wb_app`、`crates/wb_sim/src/session`、`tests/screenshots/v0/`、`out/v0/`、`synthesis/qa/playtest-wave-*`。
- 验收：结论 PASS（或 CONDITIONAL 列明阻断项 → 修正后复审 PASS）；逐条证据可复跑并带状态戳。
- 风险：审校发现 P0/P1 阻断 → 回流 N14/N16；不得以「审校后补」方式先 tag。**时间盒：2 h。**

### W2-09 · U39 Deep 巡检 A–G（P0=0）
- 目标：里程碑前深度巡检覆盖 A 架构/分层、B 接口、C 代码质量、D 稳定性、E 测试门禁、F 一致性、G 需求覆盖；关闭 r3 遗留 P0/P1（H-42 U40 闭环、H-44…H-49、H-53…H-55、H-60/H-61）；产出 `synthesis/ops/patrols/deep-m9-*.md` 与 ledger 更新（P0=0；P1 全 FIXED/WONTFIX/DEFERRED 带主进程裁决+期限）。
- 基线：N19 后 main；关键文件：`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`、`workspace/scripts/check_layering.mjs`、`verify_all`。
- 验收：`node workspace/scripts/check_layering.mjs` 0 P0；`verify_all --fast` 27 PASS/0 FAIL；Deep 报告归档。
- 风险：Deep 巡检与审计并行写 docs 冲突 → 只追加 § 与 INBOX 一条；非 V0 项按 D43 归 backlog。**时间盒：2 h。**

### W2-10 · 内容/平衡收尾 + 文档总账回填
- 目标：合 `fix/content-balance-v0`（8 内置 fauna 对齐 content、`biomes.ron elevation_m` 单位、`set_weather.kind`/`spawn_herd.species` 范围、V0 神力清单 8 项、fire/meteor 限幅）与 `fix/life-births`/`fix/life-names`；回填 `GAME_DEV_REQUIREMENTS.md` §7.1 计数、`workspace/state/impl_tasks.csv`、`iteration-log.md`、`game_merge_status.md`、`SHARED_CONTEXT.md`；登记 `9dc0e00` observatory 非 V0 合入与 D43 对照。
- 基线：main（N04/N13 后）；关键文件：`content/{creatures,powers,biomes,hazards}.ron`、`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`、`workspace/state/*`。
- 验收：`wb_headless validate-content --dir content --json` 0 error；`cargo test -p wb_data` 绿；文档回填 commit + 推送（D35）；状态计数与 main 一致。
- 风险：内容改动改 `content_hash` → 截图/场景金值需重录（在 N16 前冻结内容）；文档仓与 game 仓状态错位。**时间盒：2 h。**

---

## 5. Top 5 风险与缓解（含并行冲突 / 合并顺序 / 冲突面）

| # | 风险 | 证据/触发 | 缓解 |
|---:|---|---|---|
| 1 | **并行写同文件 + 合并顺序错**：`wb_sim/src/session/{host,tick,systems,mod,ports,save}.rs`、`wb_sim/src/lib.rs` 同时被 T3/T4/T5/T6a/T2/T6b/life-births/life-names + main 的 `observatory` 改；`wb_app/src/{app_shell,session/mod,scene,raster,screens/mod,save_load,panels,i18n,font,main,lib}` 同时被 app-three/T8d/cjk/daynight/app-soak 改 | `v0-integ-t34`/`v0-integ-t56` 工作树当前有 9 个 `UU`；`feat/v0-app-three/T8d/app-soak` 三支同指 `738d719`；main `9dc0e00` 改 `wb_sim/src/lib.rs` | **单写者串行门**：`t34 → t56 → t2 → T6b` 同一条 sim 队列（t56 在 t34 结果上 rebase，t2 再 rebase）；app 队列 `app-three → T8d → cjk/daynight/app-soak`（cjk/daynight 在 T8d 合入后 rebase，只动独立文件）；life 两分支等 T2 合入后 rebase；任何分支禁直推 main，merge runner 在合并结果跑 `cargo test --workspace --locked` 失败即 reset；合并后 `git ls-tree` 断言 powers/observatory 文件仍在（防 96a9a4a 式丢失）。 |
| 2 | **性能尖峰不达标**（`F.longrun`/`G.budget` 硬失败） | 2026-12-21 main 复测 `longrun` 512²/2000t p99 **33.0 ms** > 4 ms、32/2000 超预算、max 51.3 ms、`max_debt_tick=649`；T7 树 `longrun` ticks=1–4 p95≈90 ms；T7 场景 dev 跑 step p99 **454.9 ms**/max 3564.8 ms；旧 `8ac356d` 报告 p99 0.933 ms PASS 口径冲突 | N08 `fix/perf-spike` 先于其他性能工作开工，profile `@50/@400` 全图 hash、Save/Load Keyframe、WBH2 `compose` 与 `TerrainDigestCache` 失效面；`dual` 检查点化（0/120/240）；T7 场景一律 release 测量；N06 合 `thresholds.json` 后跑 `perf_regression` 产 `perf_regress.json`；不达标不静默（按 §7.1 #4 降级+登记差距须主进程裁决）。 |
| 3 | **T7 `v0_slice` 4 FAIL 拖住 B/C/D/G.budget**：`no_error`（`load_error`）、`save_load_roundtrip`（`load_error=true`）、`births_observed=0`、`deaths_observed=0`；`births_observed` 在 240 tick 内可能无自然出生 | `tmp/recovery/t7-out/asserts.txt`（15/4/0）；`t7-out-fm` 11/2；A7 R5 | W2-02 先修 `Load@121` restore 路径（T2 `restore_from_loaded` + Save@N/Load@N tick 语义）；出生/死亡由 N09 `fix/life-births` + T4/T5 生产者保证；若 240 tick 仍无自然出生，走主进程批准的「场景校准」（如延长 tick 或火种配孕），写入 `V0_ACCEPTANCE` 记录，禁止伪造事件。 |
| 4 | **验收证据缺口与时间盒**：V0-P 0/18 满足；`verify_v0` 阶段 E/F/G 依赖截图基线/`--soak`/`perf_regress.json`；FHE 13 条、3 人内测、独立审校、Deep 巡检全部未运行；Windows `rss_supported=false` | A1 §0/§4、verify-v0-live-run-SUMMARY、CHECKLIST §1.1 | N16/N17/N20/N21 在 Wave-2 提前启动（不串行等 verify_v0），N19 后只做复跑与签收；W2 每卡带时间盒与「不达标即上报」规则；关键交付物（基线 PNG、soak JSON、playtest-wave、审校报告、Deep 报告）列清单逐项销账。 |
| 5 | **主分支漂移 + 非 V0 合入 + 资源/磁盘**：main 在恢复窗口前进（`f67303a → 9dc0e00`，+7,914 行 observatory 改 `wb_sim/src/lib.rs`）且 26 未合分支；E 盘曾被并发构建打满（ENOSPC） | `git log f67303a..main`；verify-v0-live-run-SUMMARY（E 盘 52 MB 曾致 cargo test 失败） | 所有在飞分支以 `9dc0e00`（或最新 main）为基线，merge runner 一批一合一批一验；非 V0 合入按 D43 冻结（observatory 只登记不扩展）；清理 `E:/rust/target-*` 并设 `CARGO_TARGET_DIR` 配额与合并前磁盘余量检查（≥8 GB）；全量 `verify_v0` 选磁盘余量窗口执行。 |

---

## 6. 附：M9 出口一键复跑清单（Wave-3，按序）

1. `cargo fmt --all -- --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`
2. `wb_headless scenario v0_slice --seed 3271 --size 1024 --ticks 240 --driver sim --out out/v0 --json`（exit 0、19/19）＋ `--strict` ＋ `first-minute`（13/13）
3. `wb_headless longrun --seed 3271 --size 512 --ticks 2000 --driver auto --out out/longrun --json`（PASS）
4. `wb_app --soak 600 --metrics out/v0/soak.json`（PASS）＋ `wb_app --screenshot-script v0 --out out/v0/shots`
5. 独立 artqa + 独立可玩性审校（`synthesis/qa/playability-review-m9*.md`）+ U39 Deep 巡检（`synthesis/ops/patrols/deep-m9-*.md`）
6. `node scripts/verify_v0.mjs` → `out/v0/v0_acceptance.json`（overall=PASS、complete=true、0 PENDING）
7. 回填文档总账 → `git tag m9-v0-playable` → 双仓推送（`push_github.sh` / `push_game_github.sh`，token 仅从 `.secrets/gh_token.txt` 读入）。
