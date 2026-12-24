# patrol-e-f-g-r4-2026-12-21 — SUMMARY（E 测试与门禁 / F 文档-契约-实现一致 / G 需求覆盖与 UI 可替换）

- **快照**：开工 `game main 7da4d06`（01:14）→ 巡检中 **`7fad606`**（onboarding-port-2，01:19–01:32）；cargo 证据 @`790bd4c`/`1f0f62d`/`b1728a5`/`6ce60fb`。只读（复用昨日同名子进程证据 `tmp/recovery/patrol-r4-efg-*`）；未改 game/文档正文；未打印 token；未写 C 盘。详版 `synthesis/qa/patrol-e-f-g-r4-2026-12-21.md`；清单 `tmp/recovery/PATROL-r4-e-f-g.md`。
- **计数**：**P0=0 / P1=11 / P2=12**（23 条，`ARCH-20261221-51…73`；E 3/6、F 5/2、G 3/4）。阻断级 P1（阻塞可玩）：51、53、60、61。

## E（测试与门禁）
- verify_all（docs）`--fast`：**37 checks / 22.3 s / PASS 25 · FAIL 0 · WARN 2 · SKIP 10 → gate PASS exit 0**；WARN=`arch.layering` P0=0 WARN=67（b172：loc 315,395/prod 268,606、unsafe 0、unwrap 0、**expect 1**、allow 76、todo 87、dup 48、oversized 145/56、tests 1,863）+ `state.ideas_sync` mismatch=2（I-11/I-13）；**无任何 game.* / verify_v0 检查**（r3 P1-R3-2 部分）。
- CI `.github/workflows/ci.yml` 9 jobs：pin-toolchain、fmt、clippy、test、deps、unsafe、rustdoc、**verify-v0**、bevy-view-check（可选）；全 ubuntu-latest；无 nightly/ignored/bench/perf job。
- 测试：b1728a5 **2627/0/17**（83 套件+doctest）→ 7da4d06 **2630/0/17**（97 suites，merge 报告）→ 7fad606 进行中（`train-w5-test-onboard.log` 01:32：35 套件 703/0/4，未完成；无 onboarding-port-2 合并报告）。fmt/clippy/deps/unsafe exit 0。
- **verify_v0**：CI 名义接入但空 target `--skip-cargo` → `PASS_WITH_WARNINGS exit 0`、PASS 5 / PENDING 12 / SKIP 3（诚实绿空转）；**真跑 @b1728a5 overall=FAIL exit 1**（14 PASS/2 FAIL/1 PENDING/3 SKIP）：E.capture_compare 10/10 超容差（基线过期）、G.budget 1024² step P99 **97.0914>8 ms**（P95 0.9874 PASS、save 5.74 MB PASS、peak_rss_mib=null）、G.perf_regress PENDING（无 perf_regress.json）；B/C/D PASS（v0_slice 19/19、first-minute 13/13、DA-06 world_hash `ea484112…c1508` 逐字节一致）；F.app_soak **仅 `--soak 30` 降档 PASS**、F.longrun PASS（P99 1.08 ms）。
- **release soak 60 s @1024² verdict=FAIL**：step p95 4.3556>4.0 ms（p99 5.493、max 25.29、over_budget 81/1350、fps p95 142.11、RSS 100.7 MiB、growth 15.48、panic 0）；600 s @6ce60fb 更差（step p95 18.61、growth 144.3）；`fix/soak-perf-fix @c878c8b` 未合（探针 60 s PASS p95 2.498）。
- 基线/阈值：`tests/screenshots/v0/` 10 张 1280×720（过期，`feat/shots-rebaseline-2 @8782a17` 未合）；`docs/benchmarks/{longrun_thresholds,thresholds}.json` v1.1（32 指标）；容差 ≤2 / ≤0.5% / ≤2；共享机 perf_regress 探针 25/33 regression、15 noisy。
- E 问题：51 verify_v0 仍 FAIL（P1 阻塞）｜52 CI verify-v0 空转绿（P1）｜53 soak 60 s FAIL（P1 阻塞）｜54 verify_all 2 WARN + cargo SKIP（P2）｜55 TESTING v1.4 过期（P2）｜56 17 ignored/bench 无 CI 入口（P2）｜57 计数漂移+缺 onboarding 报告（P2）｜58 expect 正则误计（P2）｜59 peak_rss 缺+perf 噪声（P2）。

## F（一致性）
- 核心四表**一致**：SystemId 枚举 73/73 与 R0 快照全等；分频 69；SAVE 0–22 = `SECTION_COUNT 23` 段名全等；`WB_API_VERSION=2`（lib.rs:127）；WBH2（`session.rs:49`）DA-06 一致。
- **R0 v0.3.2 缺 16F/16G/16H 与 tag 9**：main `seg.rs:161-175` `SUB_16E_RULES=5`、`SUB_16F_SIM_RUNTIME=6`、`SUB_16G_FAUNA=7`、`SUB_16H_POWERS=8`、`SUB_16E_SIM_SYSTEMS=9`（16E 撞名；WBSS）；`v0_save.rs:516-536` `SystemDecoders::builtin()` **8 系统**（econ/life/poli/ai/story/weather/fauna/powers）无契约行。
- **v0.4 DRAFT 未刷新（mtime 12-18 00:43）**：CommandKind 0–14（Pause=0…Power=7）vs main 0x0001–0x000F（Power=1,Pause=2…）；「WB_API_VERSION 保持 1」vs 2；`PowerHandler::apply(&self,&mut dyn PowerHost)` vs 只读 preview/resolve + `PowerHost` 在 `wb_sim::session::host`；落地状态列过期。
- 文档滞后：`game/README.md`「I0 脚手架」、`docs/ARCHITECTURE.md`「I0 / R0 v0.3」；`game_merge_status.md` 顶部 53b5d43；GAME_DEV `:25-26` 写 01bda43/44 未合 vs 实测 **7fad606 / 未合 25 / tag 81 / 225 merge / 71 份 docs merge 报告 / 01bda43 后 29 first-parent（22 合并）**。
- **D48–D53 已回填**（directives.csv/CLAUDE/queue/ideas.json）；**D54（I-11）/D55（I-13）未回填**（directives.csv 末行 D53；ideas.json status='exploring'；queue 写待裁）→ verify_all mismatch=2。
- F 问题：60 v0.4 DRAFT 错值（P1 阻塞）｜61 R0 缺 16F/G/H+tag9 8 系统（P1 阻塞）｜62 README/ARCH I0（P1）｜63 状态文件滞后 git（P1）｜64 D54/D55 未回填（P1）｜65 WB_API_VERSION 注释矛盾+R0 无值行（P2）｜66 merge 报告位置不统一（P2）。

## G（需求覆盖/可维护/UI 可替换）
- GAME_DEV §7.1 逐行解析 = 表：F 196=122/1/68+5 延后；UI-SCR 31=14/0/16 缺口+1 V1；ART 40=18/0/22；AUD 28=3/24/1；PLY 30=8/1/21（**算术一致**），但快照 01bda43，其后 22 合并未回填；行注过时（ART「程序化图集未绑定」、PLY-06「待 T7」、NFR「verify_v0 未接 CI」、longrun 33–59 ms）。**应改为**：基线 7fad606/25 未合；UI-SCR 14→约 16（+14 教学 Overlay、+26 语言切换）；F 122→约 126–129（F-46/61/62/182 custody、F-171 perf-regress、F-170/PLY-06 T7）；ART 注改 ArtBank 已接；§7.3.1 旧表替换。
- **D43 冻结 24 条本体 0 违反**（无 arena/wasmi、audio、Mod UI、联机、编辑器、batch2 扩）；12-21 非 V0 收尾合入（art-polish/perf-regress-port/robustness/custody/content-balance/perf-spike/hardening-r3）属允许范围但仅 H-51 登记 2 项例外；未合 25 支约半数已被 port 分支取代，待 triage。
- **UI 可替换**：`UiBackend/Screen/Panel/ScreenRegistry/PanelRegistry` 齐；screens 4（MainMenu/NewWorld/Loading/WorldHud）+ panels 5（Chronicle/Help/Inspector/PowerPicker/SaveLoad）均 impl；assets 可剥离：`art_pack.rs` 769 行 + `assets.rs` 2306 行 + `--art-pack`/`WB_ART_PACK` overlay + `validate_artpack.mjs` + fixture-palette-swap + `tests/art_pack.rs` 6 测。残余：panels/chronicle.rs:16 与 ui/i18n.rs:136 直引 `wb_sim`、app_shell.rs **2,714 行**、theme.rs 颜色硬编码未读 theme.ron。
- IDEAS：**D52 基本落地**（缺 world_hash 逐字节一致测试）｜**D53 未落地**（PowerRegistry 无 replace_handler，全分支 0 命中）｜**D54 部分**（daynight/life-names/chronicle/T6b/onboarding 已合；无 `fx/` 粒子、无 `compose_frame`/MotionScale）｜**D55 未落地**（无 balance_sweep；`feat/balance-static-tools` 无提交）。
- G 问题：67 §7.1 回填（P1）｜68 D53 未落地（P1）｜69 D54 部分（P1）｜70 D55 未落地（P2）｜71 D52 缺 world_hash 测试（P2）｜72 UI 直引 wb_sim/app_shell 2714 行/theme 硬编码（P2）｜73 D43 例外登记+未合分支 triage（P2）。

## 最关键 3 条
1. **ARCH-51（E，P1 阻塞）**：verify_v0 仍 FAIL exit 1（E 基线过期 + G.budget P99 97 ms + G.perf_regress 缺报告；F.app_soak 30 s 降档而 release 60 s 实测 FAIL→ARCH-53）；CI verify-v0 空转绿（ARCH-52）。
2. **ARCH-60（F，P1 阻塞 v0.4 发布）**：v0.4 DRAFT 仍冻结 CommandKind 0–14/「WB_API_VERSION 保持 1」/PowerHandler::apply 旧签名，照稿发布将冻结错误线格式判别码。
3. **ARCH-61+67（F/G，P1）**：R0 未登记 16F/G/H 与 tag 9「16E 全系统表」8 系统（16E 撞名）；GAME_DEV §7.1 需按 7fad606 重算（UI 14→~16、F 122→~126–129）并去旧注。

- **收尾尾注（01:5x）**：main 再前进到 **`d9c08d6`**（01:41，`feat/shots-rebaseline-2` 仅改 `wb_app/src/ui/mod.rs` +20/−8 的 D54 DR-3 world_clock，**未重录 `tests/screenshots/v0/`**）；`merge-onboarding-port-2026-12-22.md` 已落盘：7fad606 G3 **2648/0/17（98 suites）**；未合 **24**、tag **83**；onboarding 作者未提交 Agent Note/截图。上表计数按此滚动，结论不变。

## 复检要点（r5）
verify_v0 PASS 或每项 PENDING/FAIL 有裁决；verify_v0 真实二进制入 CI/夜间；soak 600 s PASS；verify_all 消费 game/verify_v0；TESTING v1.5；expect=0。
v0.4 修正判别码/版本/签名；R0 补 16F/G/H+tag9 行；README/ARCHITECTURE/game_merge_status/GAME_DEV §0→7fad606+；D54/D55 入 directives/ideas.json。
§7.1 按 7fad606 重算；D53 replace_handler + D54 V0-8 compose_frame/MotionScale + V0-5 粒子；art_pack world_hash 测试；面板去 wb_sim 直引。
