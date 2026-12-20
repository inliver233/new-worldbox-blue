# Agent Note: V0 恢复推进计划（2026-12-21）：T 系列集成链 + 并行审校/修复 + V0 关闭判据 + 本轮并发口径 32/30+

Status: implemented

## Problem

- **中断后的状态真空**：会话在 2026-12-18 04:26 前后中断，`game` main 停在 `f67303a`（2026-12-18 04:16 `merge(chore): hardening S batch 1`）。恢复盘点（A1/A5/A6/A7，落盘 `E:/新worldbox项目调查/tmp/recovery/`）显示：V0 实测 **0 满足 / 14 部分 / 3 未满足（P05/P08/P15）/ 1 未运行（P14）**，`verify_v0 --skip-cargo` exit 1 / overall=FAIL，U40 八步闭环端到端 **0/8**，**24 个分支未合**，docs 已推 `c443b4f`，E 盘清理后可用 ~293GB。
- **四条结构性根因**：① 双组合根——`wb_app` 自造 `wb_app::session::GameSession`（`crates/wb_app/src/session/mod.rs:398`）不消费 `wb_sim::SimSession`；② 神力空转——`apply_world_command` 的 `CommandKind::Power` 只写 `moist` 占位并返回 `PowerEffects::default()`（`wb_sim/src/session/tick.rs:444-462`），`wb_app` 点击只弹 `CAST: V0-07 PENDING` toast；③ 存档回放式——`SimSession::SessionSaveSource` 只写段 16 的 WSIM v2 命令日志载荷（`wb_sim/src/session/save.rs`），未用 `wb_save` 16A–16E 真实段；④ `wb_app` 仍用程序化 `FirstAtlas`（`crates/wb_app/src/atlas.rs`）且 `bevy_view` 默认开触 LAY-DEP-03 P0。
- **不计划的三种风险**：恢复后若继续铺非 V0 功能（V1b 美术/音频/内容广度）、只补文档不碰代码、或逐个串行等合并，都会让 V0 不可玩期继续拉长；D42/D43 要求尽快拿到可玩版本，D47 的 V0 集成接线计划已给出 T1–T9 依赖，但需要恢复会话把集成链、旁路修复、关闭判据和并发口径一次定清。

## Decision

2026-12-21 恢复会话主进程确定如下推进计划（基线：game main `f67303a`、docs main `c443b4f`；E 盘可用 ~293GB）：

### 1. T 系列集成链（串行依赖，D47/V0_INTEGRATION_WIRING_PLAN）

按 `T3+T4 → T5+T6a → T2 → T7 → app-three → T8d → T9` 推进：

- **T3+T4 并集**（`feat/v0-T4-chronicle-producers @86c62de` + `feat/v0-T3-content-bootstrap-driver @1cc7f9f`，同源 `f90f873` 须同批手工并集）：裁 B-P1-1「PowerUsed/PowerRefused 两入口统一由 T4 生产者单点记，删重复推送并改 V0-01 测试」；修 A-P1-1 bundle 恢复哈希。解锁内容/火种开局与 9 类编年史生产者。
- **T5+T6a 并集**（`feat/v0-T5-fauna-save-view @f602f94` + `feat/v0-T6a-powerruntime-borrow @d6e7bc6`）：合前必修 D-37（`powers/shape.rs` Drag `to` 未裁剪致 `PowerRuntime` 挂起）；随后接 `PowerRuntime` 写路径、`FaunaSystem` 注册编解码与 `SimView::entity_ext`。
- **T2**（`feat/v0-T2-session-save @202fa68`）：真实段 5/6/7/8/11/14/16/18 + WBH2 `world_hash` + `restore_from_loaded` 不重放 + 16E/16F/16G/16H/16I；采纳 R-12 裁决 `SUB_16I_SIM_SYSTEMS=9`、段 5 `seq` 取 `applied_through`；重录金值并适配 `session_root`/`bootstrap` 测试。
- **T7**（真驱 scenario runner；`game-worktrees/v0-T7-real-scenario` WIP 为蓝本，以 `feat/v0-08-slice-run @c9acc18` rebase 到新 main）：`RealDriver` 持 `Box<dyn GameSession>`/`SimSessionDriver`/`ContentBundle`/`WbsvCodec`，实现 Bootstrap/Save/Load/`builtin_id`/`--strict`/dual 检查点化、补 `validate-content` 子命令；目标 `v0_slice` 19/19、`first-minute` 13/13、exit 0，解锁 verify_v0 B/C/D/`G.budget`。
- **app-three**（`feat/v0-app-three @738d719`，含 v0-10b 真实资产绑定 + v0-14 输入脚本、26 张 Bevy 截图重录）：可与 T 波并行先合，先解锁 P03/P13/P18 真实资产前置；冲突截图取 main 后重录 `01..10`，同批做 R-02 的 P1-1/P1-2 适配。
- **T8d**（app 会话桥，规划于 `V0_INTEGRATION_WIRING_PLAN.md` §7.2）：`AppRuntime.session` 从自造 `GameSession` 改为 `Box<dyn wb_api::session::GameSession>`/`SimSession`，退役 `wb_app::GameSession`/`SessionBridge`/旧 `SaveBuilder` 路径；接 `ContentBundle`/`LocBundle` + 中文字形、`PowerRuntime` 写路径去 `CAST: V0-07 PENDING`、`FaunaSystem` 视图/姓名/原因/目标、`SimChronicle`、V0-03 段存档 + 自动存档。**唯一组合根**：`wb_api::session::GameSession`（由 `SimSession` 实现）；T8d 前冻结自造栈新玩法。
- **T9**（性能/soak/截图收口）：在最新 main 复测 `longrun` 512²/1024² 并裁决口径冲突（`perf/sim-tick-spike` 合并报告 512² p99 0.933 ms PASS vs `verify-v0-live-run` 59.29 ms FAIL）；profile 修 33/2000 tick 尖峰；合 `feat/i6-perf-regress @036b4bd`（`thresholds.json`/`perf_regress.json`）；`wb_app` 实现 `--soak 600 --metrics`；补 `--screenshot-script v0` 并产出 `tests/screenshots/v0/` 10 张规范基线、重录过期 flat `01..10`；把 `verify_v0` 接入 `verify.mjs`/夜间 job。

### 2. 并行审校/修复（不阻塞集成链，用满 30+ 在飞）

- **hardening-s-batch-4**：D42 红线与稳定性加固续批（生产 `expect` 清零、`verify_code_quality.mjs` 上线接入 verify_all/CI、R-23 稳定性 Top5 剩余项如 D-36 `LoadJob` tick 上界、D-38 `MAX_RESTORE_TICKS` 尺寸感知等）。
- **perf 尖峰**：长跑 p99 稀疏尖峰（512² 55–59 ms、1024² 158.62 ms 对预算 4/8 ms；p95 仅 0.07 ms；33/2000 tick 超预算）在最新 main 复测 + profile 修尖峰，与 T9 汇合。
- **life 出生平衡**：headless 人口 64→0、app 64→16 单调下降、无出生（`LifeEvent::Birth` 未写 `EventLog`/trace、`FaunaSystem` 未注册），按 T3/T5/T8d 责任边界修内容与接线。
- **content 平衡**：`content-balance-review`（成熟度 6.0/10，P0×2/P1×19）的 V0 内“阻塞可玩/防失控”项——神力单链、`fire`/`meteor` 半径与燃烧时长限幅、参数越界（quake `max_radius`、`set_weather.kind`、`spawn_herd.species`）、`elevation_m` 单位修正、8 内置 fauna 对齐、V0 神力收敛为 fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake 8 项；平衡类（繁殖种/巨型种/配方价值/价格派生/词表统一）延后 V1/Iter-7。
- **门禁与收尾并行**：`fix/bevy-default-gate`（`wb_app` `default = []`，见 [bevy_view 裁决](../architecture/2026-12-21-bevy-view-default-off-ruling.md)）；合 `feat/i6-headless-validate-content @f0ad109`（rebase 补 `validate-content` 子命令）；D43 收尾分支（`i6-perf-regress`、`i6-headless-validate-content`、`content-registry-addendum`、`i3-m5-custody`、`i6-evo-observatory-p0` 修 P1-1/P1-2 后合等）照常合入后入 backlog/V1；非 V0 新功能不新派。

### 3. V0 关闭判据（全部满足才关闭并打 tag）

1. `verify_v0` 全绿（A–G 无 FAIL/PENDING，产出 `out/v0_acceptance.json`；含完整阶段 A 的 fmt/clippy/test）；
2. `V0-P01…V0-P18` 全部满足（实测/截图/命令全过，含 ≥8 张规范截图入仓过容差、10 分钟 soak 在预算内）；
3. 独立可玩性审校 PASS（D40 两问：“完整统一可玩整体而非 demo 拼接”）；
4. U39 Deep 巡检 P0=0（P1 全部 FIXED/WONTFIX/DEFERRED）；
5. 打 tag `m9-v0-playable` 并推送双仓（D35）。

辅证按 A1 验收收口：M9 必测 FHE 13 条试玩 / 3 人内测、artqa 复跑与独立美术审校、状态回填。

### 4. 本轮并发口径（取代 D41 的 34）

- 本轮恢复会话主进程自设并发上限 **32 子进程**、**在飞 30+**（只约束主进程派发，不改 `settings.json` / `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` 设置）；在飞低于 30 立即补位。
- 调度方式沿用滑动工作池（[32 并发滑动工作池](2026-12-17-concurrency-scheduling.md) 机制）、回执精炼（D07）与“合并/门禁/状态交给 ops 子进程、主进程只规划/裁决/确认”（D33，[D29–D33 笔记](2026-12-18-slot-discipline-autonomy-delegation-48to64.md)）；优先保留集成链合并/审校、旁路修复、门禁与巡检任务。

## Alternatives considered

- **先做非 V0 功能（V1b 美术/音频全量、内容广度、Ideas、结构债）** — 最强论据：美术/音频产能周期长，早开工可并行摊薄，V1 也要做。但 V0 实测 0/18 满足、八步闭环 0/8，D42/D43 明确 V0 前冻结非 V0 新派，调研 V0-G 的教训正是“宽度先行、可玩没跟上”；先做非 V0 只会延长不可玩期，故否决。
- **只写文档不动代码（继续补蓝图/审校/裁决文档，等后续再集成）** — 最强论据：风险低、不碰 main、能先对齐口径。但卡住 V0 的不是文档，而是四座桥未接（双组合根、神力空转、回放式存档、真实场景驱动）；24 个分支成果已在盘上，只写文档 V0-P01…P18 仍 0 满足，故否决——文档只做本批 notes 与门禁/裁决回填，主线投代码集成。
- **逐个串行等待（一次只推一个分支，审校+门禁+合并全过再开下一个）** — 最强论据：冲突最少、main 最稳、回归易定位。但集成链 7 步各有审校/门禁/合并往返，串行会把 V0 关闭拉长数倍并让槽位大面积闲置，违背 D29/D41 槽位纪律；T3+T4 同源须同批、T5+T6a 与 T2 前序可并行准备、hardening/perf/life/content 旁路与集成链无写冲突，故改为“串行集成链 + 并行审校/修复”。
- **沿用 D41 的 34 子进程上限** — 最强论据：现行口径、改动最小、并发余量更大。但恢复期任务面更宽（7 步集成链 + 4 条旁路修复 + 门禁/巡检/文档），且恢复前 `verify-v0-live-run` 曾因并发构建打满 E 盘（仅剩 52 MB）导致 `cargo test` LLVM IO failure；故收紧为“上限 32、在飞 30+”，留 1–2 槽给临时审校/门禁，同时控制并发构建对 E 盘与 CPU 的争用。

## Consequences

- **收益**：集成链、旁路修复与 V0 关闭判据一次写清，恢复后派发与合并不再各自解读；T 系列逐个消掉双组合根/神力空转/回放式存档/真驱场景四条根因；并行旁路让 30+ 在飞有实质任务（非为分配而分配）；V0 关闭判据可机械/独立核对（`verify_v0` + V0-P01…P18 + 独立可玩审校 + Deep 巡检 P0=0 + tag `m9-v0-playable`）。
- **代价与已知上限**：集成链存在真实串行依赖（T2 依赖 T3/T4/T5/T6a 同改 `wb_sim/session/*`，T7 依赖 T2/T3/T5/T6，T8d 依赖 T2/T3/T5/T6），任一环复审不通过都会拖慢后续；并行修复与集成链可能触碰同一文件（`wb_sim/session/*`、`wb_app/*`），需 worktree + 文件所有权 + 单一集成分支避免冲突；32/30+ 比 D41 的 34 少 2 槽，恢复期吞吐略降；E 盘 293GB 余量仍要防并发构建再次打满（清旧 target、限制并发 cargo）；Deep 巡检与独立可玩性审校尚未运行，属待执行项；本笔记落盘时集成分支/T8d 在飞、T7 为 WIP，`verify_v0` 尚未在最新 main 复跑。
- **触发重访的信号**：集成链任一步复审不通过或冲突无法短期解 → 重排/降级并记入 `queue.md`；E 盘余量再降到告警线（如 <30GB）→ 暂停新构建、清 target；`verify_v0` 在最新 main 复测仍 FAIL 且根因超出 T 波范围 → 追加旁路任务；V0 关闭判据或并发口径再变化 → 新开或更新笔记。

## Verification

- 盘点依据：`E:/新worldbox项目调查/tmp/recovery/A1-v0-acceptance.md`（§0 结论、§3 八步闭环、§4 最短路径）、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`；`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`（T1–T9、§7.2 T8d）；`synthesis/qa/verify-v0-live-run.md`（实测 0/14/3/1、verify_v0 FAIL exit 1）。
- 快照事实（2026-12-21 恢复时）：`git -C game log --oneline -1` = `f67303a`；`git -C game branch --no-merged main` 24 条；`参考项目` docs main = `c443b4f` 已推 origin；E 盘可用 ~293GB（`df` 观测 291G）。
- 关联笔记：[恢复基线快照](2026-12-21-recovery-baseline-snapshot.md)、[bevy_view 默认关闭裁决](../architecture/2026-12-21-bevy-view-default-off-ruling.md)、[V1 范围裁决 D-V1-01…08](../architecture/2026-12-21-v1-scope-rulings-d-v1-01-08.md)、[并发编排与实现工作流](2026-12-17-concurrency-and-implementation-workflow.md)、[D29–D33 槽位纪律与 48–64 槽位（D41 前身口径）](2026-12-18-slot-discipline-autonomy-delegation-48to64.md)、[32 并发滑动工作池](2026-12-17-concurrency-scheduling.md)。
