# Agent Note: patrol E/F/G r4——verify_all 转绿但 verify_v0 仍 FAIL；R0 v0.3.2 未登记 16F/G/H；§7.1 计数需按 7fad606 重算

Status: implemented

## Problem

常设巡检 E/F/G 线第四轮（子进程 `patrol-r4-efg-2`，续作昨日 503 中断的同名进程）需要回答三件事：① 测试与门禁现状（verify_all 是否转绿、CI 是否真实阻断、verify_v0 是否接入、测试总数、截图基线与阈值）；② `CONTRACTS-R0.md` v0.3.2 与 game main 实现的一致程度、`game/docs` 报告数字与状态的滞后、D48–D55 回填；③ `GAME_DEV_REQUIREMENTS.md` §7.1 计数、D43 冻结 24 条、UI 可替换性与 IDEAS D52–D55 落地。

快照：开工 `main 7da4d06`（2026-12-22 01:14）→ 巡检中 `7fad606`（onboarding-port-2）；cargo 证据快照 `790bd4c` / `1f0f62d` / `b1728a5` / `6ce60fb`。只读巡检，未改 game 与文档正文。

## Decision

沿用昨日证据（`tmp/recovery/patrol-r4-efg-*`）并做最小只读补查（`git show main:…`、`git branch --no-merged`、GAME_DEV 逐行解析、R0 关键词比对），结论与编号落盘：

- **计数**：`ARCH-20261221-51…73`（接 A/B 01–19、C/D 20–50），**P0=0 / P1=11 / P2=12**。E 51–59、F 60–66、G 67–73。
- **E**：docs `verify_all --fast` 37 项 PASS 25 / FAIL 0 / WARN 2 / SKIP 10 gate PASS（WARN：`arch.layering` P0=0 WARN=67、`state.ideas_sync` mismatch=2）；**verify_all 无任何 game.*/verify_v0 检查**。CI 9 jobs（fmt/clippy/test/deps/unsafe/rustdoc/verify-v0/bevy-view-check/pin-toolchain），但 `verify-v0` 在 ubuntu 空 target `--skip-cargo` → `PASS_WITH_WARNINGS exit 0`、PENDING 12（诚实绿空转，ARCH-52）。测试 b1728a5 2627/0/17 → 7da4d06 2630/0/17（merge 报告）→ 7fad606 进行中。**verify_v0 真跑 @b1728a5 overall=FAIL exit 1**（E.capture_compare 10/10 超容差=基线过期；G.budget 1024² step P99 97.09>8 ms；G.perf_regress PENDING；F.app_soak 仅 `--soak 30` 降档 PASS；B/C/D PASS，DA-06 world_hash `ea484112…c1508` 一致）。**release 60 s soak @1024² verdict=FAIL**（step p95 4.3556>4.0 ms，`fix/soak-perf-fix @c878c8b` 未合）。
- **F**：四表核心数值一致（SystemId 73/73、分频 69、SAVE 23 段、WB_API_VERSION=2、WBH2）；**R0 v0.3.2 缺 16F/16G/16H 与 tag 9**（`seg.rs:161-175`：`SUB_16E_RULES=5`、`SUB_16F_SIM_RUNTIME=6`、`SUB_16G_FAUNA=7`、`SUB_16H_POWERS=8`、`SUB_16E_SIM_SYSTEMS=9`，16E 撞名；`v0_save.rs:516-536` `SystemDecoders::builtin()` 8 系统 econ/life/poli/ai/story/weather/fauna/powers，WBSS）；**v0.4 DRAFT（12-18 00:43 未改）仍冻结 CommandKind 0–14、「WB_API_VERSION 保持 1」、PowerHandler::apply 旧签名**；README/ARCHITECTURE 仍 I0；`game_merge_status.md` 顶部 53b5d43、GAME_DEV 基线 01bda43/44 未合 vs 实测 **7fad606 / 未合 25 / tag 81 / 225 merge**；**D54/D55 未回填** directives.csv/ideas.json/queue（mismatch=2）。
- **G**：§7.1 表与逐行解析**算术一致**（F 122/1/68+5、UI 14/0/17、ART 18/0/22、AUD 3/24/1、PLY 8/1/21）但停在 01bda43，其后 22 合并未回填；**应改为**基线 7fad606/25 未合、UI-SCR 14→约 16（+14 教学 Overlay、+26 语言切换）、F 122→约 126–129（F-46/61/62/182 custody、F-171 perf-regress、F-170/PLY-06 T7），ART/PLY/NFR 注去旧辞；**D43 冻结 24 条本体 0 违反**（收尾合入属允许范围，例外登记仅 H-51，未合 25 支待 triage）；UI traits/registry 齐备、panels 直引 `wb_sim`、app_shell 2714 行、theme 硬编码；assets 可剥离 art-pack 已落（`--art-pack`/`WB_ART_PACK`/overlay/validator/fixture/6 测试）；**D52 基本落地（缺 world_hash 一致测试）｜D53 未落地（无 replace_handler）｜D54 部分（无 fx/ 粒子与 compose_frame/MotionScale）｜D55 未落地（无 balance_sweep）**。
- 关键 3 条：ARCH-51（verify_v0 仍 FAIL，阻塞）、ARCH-60（v0.4 DRAFT 错值，v0.4 发布阻断）、ARCH-61+67（R0 缺 16F/G/H+tag9；§7.1 需重算）。

## Alternatives considered

### 只复用昨日日志、不做任何只读补查

昨日证据都在 b1728a5/6ce60fb，main 已推进到 7fad606 且 D54/D55、git 分支/tag 计数、16F/G/H 契约覆盖、§7.1 逐行解析均未在旧日志中。补查全部为 `git show/grep/branch` 与 docs 文本解析（零构建、零写入 game），成本 <1 分钟，故不采用纯复用。

### 重新起 worktree 跑 cargo test/verify_v0 到 7fad606

会消耗 10+ 分钟与 11 GB target，且 b1728a5→7fad606 只多两个 app 层合并（v0flow-port、onboarding-port-2），不改变 E/F/G 结论；merge 报告与 `train-w5-test-onboard.log` 已给出 7da4d06 的 2630/0/17。故不重跑，只在报告中标注 7fad606 测试仍在跑。

### 直接修改 GAME_DEV_REQUIREMENTS §7.1 / R0 正文

巡检只读（ARCH_HEALTH_PATROL §4：不得改他人正文），且 §7.1 需要逐行复核后由 `game-dev-requirements` 重排。故只给「应改为」建议表与证据，不改正文。

## Consequences

- 收益：把 E/F/G 三线 r4 现状一次收口为 23 条可派发条目（含 4 条阻塞级 P1：51 verify_v0 FAIL、53 soak 60 s FAIL、60 v0.4 草案错值、61 R0 缺 16F/G/H+tag9），并把「verify_all 转绿 / CI 已接 verify_v0」这两个表面绿灯拆穿为「无 game.* 检查 / 空 target 静态档空转」。
- 代价与边界：未在 7fad606 上重跑 cargo/verify_v0（结论基于 b1728a5 日志 + 两个 app 层合并的 diff 范围）；`train-w5-test-onboard.log` 截至 01:32 仅完成 35 套件，onboarding-port-2 的最终测试总数与合并报告待补；G.budget P99 97 ms 与 perf_regress 25/33 regression 受共享机并发负载影响，绝对值待空闲机复测；Chunk 168 B（r3 F3-P0-02）沿用 r3 记录未单独开号。
- 触发重访的信号：`feat/shots-rebaseline-2` 或 `fix/soak-perf-fix` 合入后复跑 verify_v0；`CONTRACTS-R0-v0.4-DRAFT.md` mtime 更新后复查 60；`directives.csv` 出现 D54/D55 后复跑 verify_all 看 `state.ideas_sync` mismatch=0。

## Verification

- 报告：`synthesis/qa/patrol-e-f-g-r4-2026-12-21.md`、`-SUMMARY.md`（≤50 行）；清单 `tmp/recovery/PATROL-r4-e-f-g.md`；本 Agent Note（`verify-agent-note-tree.ts` / `verify-agent-note-format.ts` 以 `AGENT_NOTE_ROOT=synthesis/qa/agent-notes/patrol-r4-efg` 运行，`npm_config_cache=E:/npm-cache-patrol-efg`）。
- 证据：`tmp/recovery/patrol-r4-efg-{verify_all.log,ci.json,v0.json,v0-b.json,soak60-rel.json,layering-b172.json,test-b172.log,r0-sys.txt,r0-save.txt}`；`git -C game log --oneline -1 main`=7fad606；`git -C game branch --no-merged main | wc -l`=25；`git -C game tag | wc -l`=81；`ls synthesis/ops/merge-*.md | wc -l`=71。
