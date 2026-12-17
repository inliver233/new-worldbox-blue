# 实现审校报告：`i6-pipeline-roundtrip` — 全栈管线往返集成测试 harness

> 审校对象：`feat/i6-pipeline-roundtrip` @ `6a2f4dd138eed12477c21b65e56cb9238b66c14f`（worktree `E:/新worldbox项目调查/game-worktrees/i6-pipeline-roundtrip`，父提交 `d99793a`；审校期间 `main` 由 `5e37b6e` 推进到 `899a1f5`，已实测 `ec15ce0` 与 `3442e42` 两个快照）
> 审校方式：**只读**静态审读 + 独立复核（worktree 内 `CARGO_TARGET_DIR=E:\rust\target-review-pipe`；另在仓外导出 main 快照 + 本分支两文件，`E:/rust/review-pipe-main{2}`、`E:/rust/review-pipe-probe`，复核后已清理）；未改 worktree、未做 git 写、未访问 `repos/`；复核前后 worktree `git status --short` 为空。
> 依据：`CONTRACTS-R0.md` v0.3.1（`C-01/INV-04`、`C-01/FLAG-01/06`、`C-02/SYS-0086`、`C-03/TYPE-17`、`C-03/SAVE-05/18`、`C-03/SAVE-FOOTER`、`C-04/GATE-03/14/15`、`R0-DEC-22` T-12）、草案 `26-Demo与逻辑验证用例集.md`/`.fusion-notes.md`（§1.1 协议、§2.16 `DA-01…DA-28`）、草案 `12-确定性存档与重放.md`（§8/§10）、`docs/I6_PIPELINE_ROUNDTRIP_REPORT.md`、`docs/I6_WORLDGEN_REPORT.md`、`docs/I4_WBHEADLESS_REPORT.md`、`docs/I4_WBSAVE_REPORT.md`、`docs/I6_*_REPORT.md`、`synthesis/qa/impl-review-i6-*.md` 范例。

---

## 0. 结论

**有条件通过（Conditional Pass）；评分 8.4 / 10；P0×0、P1×3、P2×12。**

交付面与报告一致：**仅新增 2 个文件**（`crates/wb_headless/tests/full_stack.rs` 1861 行 + `docs/I6_PIPELINE_ROUNDTRIP_REPORT.md` 177 行，+2038 行；`Cargo.toml`/`Cargo.lock` 未改，无任何生产源码改动）。16 项集成测试（14 默认 + 2 `#[ignore]`）在 worktree 与合并到 main（`ec15ce0`、`3442e42`）后均全绿；`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 全部 exit 0；报告 §2 全部确定性数字（hash/字节数/计数/事件序）**逐项精确复现**，耗时类数字受负载影响但报告已注明。测试质量总体扎实、断言具体、无墙钟断言、报告对"合成模拟 / CLI 仍 Toy / 未覆盖 DA 用例"诚实披露。

3 条 P1：

1. **P1-1（harness 续跑语义缺口 + `wb_sim` API 缺口）**：`PipelineSim::from_parts` 重建 `CommandQueue` 时用 `CommandQueue::with_world(meta.epoch, …)`（`full_stack.rs:199`），`applied_through` 恒为 `0`，未从快照持久化的 `meta.seq` 恢复；`wb_sim::CommandQueue`（`command.rs:189-208`）也没有可恢复水位的构造器。读档后重投旧 `seq` 会被当作新命令再次应用（探针：原队列 `applied_through=5` 时 `submit(3)` → `Duplicate{seq:3}`；重建队列 `applied_through=0` 时 `submit(3)` → `Queued`）。t07 只投递递增 seq，未覆盖"读档后重复命令被拒"（DA-06×FT-06）。"调度器/时间轮/命令队列/预算为确定性派生态，可由快照 + tick 重建"的声明对队列去重水位不成立。
2. **P1-2（合并门禁 / 报告发现 #1 已过时）**：审校期间 `main` 已合入 `feat/i1-wbedit`（`d422a0c merge(I1): wb_world::edit …`）——报告 §3-3/§5 INBOX#1/§6 open-1 所称"`wb_world::edit` 未合并 main"已不成立；合并前须 `git merge main` 重跑门禁，并把 `t11` 切到 `WorldMap::edit` 批量接口（保留 `set_*` 对照）；同时 `main` 已合 `wb_core::blake3`（`7ccccd7`）与 `feat/i1-wbhash` 在飞（`cbce11c`），哈希双轨条目需按新事实更新（见 P2-8）。
3. **P1-3（契约口径冲突 + ReplaySim 语义分裂，需主进程裁决）**：独立探针复现 `WorldMap::set_water(x,y,0)` 在 512²/135 的 BRACKISH 格（如 (483,3)，`water=3 flags=0x02`）上只清 `FRESH`、保留 `BRACKISH`：`validate_all()` 通过，但 `gen::validate::check_world` 报 8 条违例（`flags_water_required=1`、`water_biome_consistency=1`、`no_orphan_water=6`），存档/读档原样保留 `water=0 flags=0x02`。R0 `C-01/INV-04` 只约束 `FRESH ⇒ water>0`，且 main 的 `edit` 测试 `set_water_does_not_auto_set_fresh_and_keeps_brackish`（`edit/tests.rs:402`）**显式固化** `SetWater{level:0}` 保留 `BRACKISH`——所以这是**生成期 `flags_water_required` 与运行期 `set_water`/`edit` 的契约口径不一致**（非单纯 set_water 笔误）。而 harness 在 `PipelineSim::apply_replay_command` kind 6 私自清 `BRACKISH|LAKE_OUTLET`（`full_stack.rs:374-383`），与 `wb_save::fixture::TestSim`（`fixture.rs:445-451`，不清）以及 main `edit` 语义不一致；同一 NWRP 文件在两个 `ReplaySim` 实现上会得出不同 `world_hash`（另见 kind 1 钳制范围、kind 5 取模次序差异，P2 详列）。

---

## 1. 检查项逐项结论

| # | 检查项 | 结论 | 关键证据（文件:行号） | 级别 |
|---|---|---|---|---|
| 1 | 改动范围/最小侵入 | **PASS** | `git diff --stat d99793a...6a2f4dd`：仅 `crates/wb_headless/tests/full_stack.rs`(+1861) 与 `docs/I6_PIPELINE_ROUNDTRIP_REPORT.md`(+177)；无 Cargo/源码改动；`wb_headless` 已是全部依赖的直接依赖 | — |
| 2 | gen 512²/135 不变量 + 金值（t01/t02/t15） | **PASS** | `full_stack.rs:550-645,1770-1815`；`validate_all` + `check_world` 10 项 0 违规、`violations/repairs=0/0`、17 步哈希两两不同；金值 `5fc84003…72ac`/`8d786c4f…79f6`、1024² `a223e452…74c1`/`f21699d3…c673` 与 `crates/wb_world/results/gen_check.txt:9,11`、`gen_hash_p1.txt:1-2`、`docs/I6_WORLDGEN_REPORT.md:118,120` 逐字一致；`content_hash_world` 复算一致；seed 135≠136；金值绑 `GEN_VERSION=2`+草案 `Hasher256`，hash 统一/换版本需重录（已入报告 open-2） | — |
| 3 | wb_save 往返 / 坏 1 字节拒（t04/t08/t11） | **PASS**（附 P2-6/P2-9） | `full_stack.rs:729-807,1108-1189,1396-1505`；WBSV 1,319,587 B、重编码逐字节一致、`world_hash`/`StateHash` 往返一致、`18D gen_version/gen_t` 保留；段 18 翻转→`ChecksumMismatch{section:Some(18)}`、magic→`BadMagic`、footer 末字节/截断→`Err`；t11 64 次跨块编辑→256 active chunks 与独立 BTreeSet 对拍一致。P2：t07/t06/t04 的 `entities` 均为空，非空实体表/非空暖层 18B 在 full_stack 未覆盖（`wb_save` 自有测试已覆盖） | — |
| 4 | 2×2000 tick 双实例 light/full 一致（t05） | **PASS**（附 P2-6/P2-9） | `full_stack.rs:813-893`；`light_checks=2000/2000`、`full_checks=5/5`（400…2000）、终态 `world_hash`/`state_hash`/`events`/`entities` 全等；`due=114,415`、`ran=96,000`、`deferred=18,415`、`outstanding==deferred`、`done_units==48` 与内置分频表纯函数复算一致（复现）。P2：`state_hash_light` 是采样哈希（5 锚点+64 格+≤32 实体+尾 4 事件+≤8 暖块×4 格，`wb_save/src/world_hash.rs:637-683`），"light 一致"≠全图一致（全图靠 full/终态覆盖）；`exp_due` 用同一 `for_each_due` 复算略循环（`:125-135`） | — |
| 5 | 存@400→读回→续跑@800 终 hash 一致（t07） | **PARTIAL → P1-1/P2-2/P2-9** | `full_stack.rs:997-1106`；终态 `world_hash=451cf5bd…8a6b`、`encode_snapshot` 逐字节一致、light 400/400、full 4/4（500/600/700/800）、events=10 一致（复现）。缺口：重建队列 `applied_through=0` 未恢复自 `meta.seq`（`full_stack.rs:199`、`wb_sim/src/command.rs:189-208`）；`entities=0` 使实体一致断言空泛；时间轮视界相对 `start` 排程（`:186-198`），>20,000 tick 时续跑实例与连续实例排程不同 | **P1-1** |
| 6 | NWRP 1000 tick 校验 + 逐 tick 链 + 篡改 tick50（t09/t10） | **PASS**（附 P1-3/P2-5） | `full_stack.rs:1203-1390`；`cmds=232`、`full=2`、`light=20`、`kf=2`、NWRP 1,335,823 B、`chain=0x62fe8fa8b3cd50ee`、终 hash 与录制一致（复现）；独立逐 tick 重放与 20 个 LightStateHash/2 个 StateHash 检查点逐一相等；篡改首条有效命令 → `Diverge(tick=50, part=roster)`；篡改 `End.final_hash` → `Diverge`。P1-3：`PipelineSim` 与 `wb_save::fixture::TestSim` 的 ReplayCommand 语义不一致；P2-5：t10 断言只验 `tick∈[50,300]∧%50==0`（End@300 也通过），未钉首检查点与 `part` | — |
| 7 | CLI scenario/bench JSON 合法（t12/t13） | **PASS（冒烟）**（附 P2-1） | `full_stack.rs:1612-1764`；退出码 0、stdout 纯 JSON、7 产物齐全、两次同 hash `0x4eff29f8c181de3c`、trace_lines=1、bench stdout==`--json` 文件、字段齐全（复现）。`cli.rs:829` 仍 `execute_scenario::<ToyDriver>`；断言 `driver=="toy"`（`:1653-1656,1747`）在真实驱动落地后会失败；与在飞未提交 `i6-realdriver` 重叠 | — |
| 8 | M-08-2 / `HashCadence`（t14） | **PASS** | `full_stack.rs:1511-1578`；light/full 域分离、`full.world_hash==world_hash`、`parts` 一致、常量 50/400、5 种 cadence 语义与编解码、StateHash 296 B 往返（复现）。P2-11：`FirstDivergence` 只断言 `is_some()` 未验 `part=="terrain"` | — |
| 9 | 与契约/蓝图测试清单对齐（DA-*/FT-*/T-*） | **PARTIAL** | 覆盖：DA-01（同进程双实例，t05/t16）、DA-06（t07，512²/135/400 tick）、DA-14/FT-08（t08 4 类损坏）、DA-16/M-08-2（t14/t09）、DA-19 部分（t10 仅到 Diverge）。**缺失**（报告 §6-4 大多已披露）：DA-02 阶段 checksum（`ChecksumObserver` 可用但 harness 用 `NoopObserver`，`:439`）、DA-03/DA-10 跨进程与跨平台（报告 §6-4 把"跨进程"误标为 DA-01/DA-16；26 §2.16 中跨进程是 DA-03、跨平台是 DA-10）、DA-04 threads 1 vs 8、DA-05 batch 1/2/5、DA-09 内容失配拒载、DA-11 积分等价、DA-17 速度/暂停、DA-18 相机、DA-19 `.wbd` 取证包、DA-25…28 时间轴/分支、FT-15 缺段；`t11` 仍是 `set_*` 替代（main 现已合 `edit`） | — |
| 10 | 报告 5 项发现真实性 | **PARTIAL** | #1 `edit` 未合并：审校时**已过时**（main `d422a0c` 已合 `feat/i1-wbedit`；报告基于 `d99793a`）；#2 哈希双轨：**成立**（需按 main 已合 `wb_core::blake3` 更新）；#3 `set_water` 不清 BRACKISH/LAKE_OUTLET：**事实成立**，但属生成期/运行期契约口径不一致（R0 INV-04 只约束 FRESH；main `edit/tests.rs:402` 显式固化保留 BRACKISH），harness workaround 与 `TestSim`/`edit` 不一致；#4 CLI 仍 Toy：**成立**（与 E2-09/17 同源，且在飞 `i6-realdriver` 已覆盖大部分）；#5 `HotColumnRefs` 无构造器：**表述过强**（字段全 `pub` 且公开重导出，探针用字面量复算出 `world_hash_draft` 一致，仅缺 `from_world`/`world_hash_draft_world` 便捷入口） | P1-2 / P1-3 / P2-7 / P2-8 |
| 11 | API/分层/可维护性 | **PARTIAL** | 放 `wb_headless/tests/` 可编译且不污染 API，但 1861 行单测文件 + 300 行测试内 `PipelineSim`（`:146-451`）不可复用；与在飞 `i6-realdriver`（`crates/wb_headless/src/real_driver.rs`，未提交）重复实现"gen+调度+时间轮+预算+HashCadence"；`full_stack.rs:1243,1326` 直调 `wb_save::blake3::hash`（哈希单源后需改）；依赖 `wb_save::TestEntity/EventRecord` 占位类型 | P2-1/P2-8 |
| 12 | 门禁与测试复核 | **PASS** | `fmt` exit 0；`clippy --workspace --all-targets --locked -D warnings` exit 0；`cargo test --workspace --locked` exit 0（计数与报告 §7 完全一致）；full_stack 14 passed/2 ignored（并行 1.0–1.8 s；`--ignored` 2 passed 2.90 s worktree / 1.31 s 合并副本）；合并 main 快照（`ec15ce0`、`3442e42`）14 passed/2 ignored 1.01–1.23 s | — |
| 13 | 报告数字/结论一致性 | **PASS**（附 P2-12） | 确定性数字全部精确复现（见 §3.2）；耗时随负载 0.4–2×（报告已注明仅遥测）；两处措辞不实（`world_hash_draft` "无公开入口"、`t07` "entities 一致"实为空表）；§6-4 DA 编号误标 | P2-12 |

---

## 2. 问题清单

### P0（阻断）
无。

### P1（合并前必须裁决/处理）

**P1-1 续跑丢失 `CommandQueue.applied_through`：读档后旧 `seq` 可被重复应用（harness + `wb_sim` API 缺口）**
- 位置：`crates/wb_headless/tests/full_stack.rs:199`（`from_parts` 中 `CommandQueue::with_world(meta.epoch, WorldId::new(u128::from(meta.world_seed)))`）；`crates/wb_sim/src/command.rs:189-208`（`new`/`with_world` 均置 `applied_through: 0`，无恢复接口）、`:258-267`（`submit` 以 `cmd.seq <= applied_through` 判重）。
- 事实：`meta.seq` 已持久化（段 5；t06 `full_stack.rs:930,973` 断言 `world.seq==3` 随档往返），但重建队列未恢复水位。独立探针：原队列 drain 后 `applied_through=5`，`submit(seq=3)` → `Duplicate { seq: 3 }`；按 `from_parts` 方式重建的队列 `applied_through=0`，`submit(seq=3)` → `Queued`（会被再次执行并改写世界）。
- 影响：`t07` 仅投递单调递增 `seq`（`:1003-1009,1063-1069`），未覆盖 DA-06×FT-06「读档后迟到/重复命令」；`PipelineSim` 作为未来 `wb_sim::Simulation`/`RealDriver` 参考实现会被照搬；报告 §4 "调度器/时间轮/命令队列/预算为确定性派生态，可由快照 + tick 重建" 对队列去重水位不成立。
- 修复建议（归属 `wb_sim` + `full_stack.rs` + 报告）：① `wb_sim::CommandQueue` 增 `with_progress(epoch, world_id, applied_through)`（或 `restore(applied_through, last_batch_seq)`）；② `PipelineSim::from_parts` 以 `meta.seq`（及 `meta.epoch`）初始化队列；③ `t07` 增加断言：续跑后重投 `seq <= SAVE_TICK 前已应用 seq` → `Duplicate`，且 `world_hash` 不变；④ 报告 §4/§6 补记。

**P1-2 审校期间 main 已合入 `wb_world::edit`（`d422a0c`）：报告发现 #1 过时，`t11` 应切回 `WorldMap::edit` 并重跑合并门禁**
- 事实：`git ls-tree main crates/wb_world/src` 在审校开始时（`d99793a`/`5e37b6e`）无 `edit`；审校期间 main 推进到 `ec15ce0 → 3442e42`，`d422a0c merge(I1): wb_world::edit canonical edit ops, invariants, dirty/effects, edit log, pending_hydro/rehydro + review fixes (feat/i1-wbedit)` 已合入，`crates/wb_world/src/edit/**`（19 `EditOp`、`EditBatch`、`EditLog`、`rehydro_step/full`）与 `lib.rs:76,88` 导出均已在 main。分支基于 `d99793a`，落后 main 多个合并（i1-wbblake3 `7ccccd7`、i2-wbdata `5e37b6e`、i6-life `e557e4f`、i5-wbrender `4122a55`、i3-wbnarrative `ec15ce0`、i6-story `4d45329`、i1-wbedit `d422a0c` 等）。
- 复核：`git merge-tree --write-tree main 6a2f4dd` 两次（`ec15ce0`/`3442e42`）均 exit 0 无冲突（分支只新增 2 文件）；把 2 文件拷入 main 快照（`ec15ce0` 与 `3442e42`）运行 `cargo test -p wb_headless --test full_stack --locked` → 14 passed / 2 ignored（1.01–1.23 s），`--ignored` 2 passed（1.31 s，在 `ec15ce0` 快照）。
- 修复建议（归属本分支 + 报告）：① `git merge main`（合并后 `wb_world::edit`/`wb_core::blake3` 可用），重跑 fmt/clippy/test；② `t11` 改用 `WorldMap::edit` 批量接口（`EditBatch`/`EditOp`）做主路径并保留 `set_*` 对照；③ 更新报告 §3-3、§5 INBOX#1、§6 open-1 与 INBOX 条目；④ 注意 `main` 仍在推进（审校末尾 `899a1f5`），合并前再同步一次。

**P1-3 `set_water(0)` 残留 `BRACKISH/LAKE_OUTLET` 的契约口径冲突 + ReplayCommand 语义在 `PipelineSim` 与 `TestSim` 间分裂（需裁决）**
- 独立探针（`E:/rust/review-pipe-probe`，512²/135 `generate`）：brackish 格 548、outlet 格 307；首 brackish 格 (483,3) `water=3 flags=0x02`，`set_water(483,3,0)` 后 `water=0 flags=0x02`（`BRACKISH` 仍在）；`validate_all()==Ok(())`，`gen::validate::check_world` 报 **8 违例**（`flags_water_required=1`、`water_biome_consistency=1`、`no_orphan_water=6`）；`SaveBuilder`→`SaveReader::snapshot` 往返保留 `water=0 flags=0x02`（18A 解码不拒）。
- 契约口径：R0 v0.3.1 `C-01/INV-04` 只写 `flags.FRESH` 仅当 `water>0`（`flags.FRESH` 与 `flags.BRACKISH` 互斥）；`C-01/FLAG-01/06` 的写入者为 worldgen/rehydro；`gen/validate.rs:298-303` 的 `flags_water_required` 把 `water==0` 且 `FRESH|BRACKISH|LAKE_OUTLET` 均计违例，但 `terrain.rs:480-505` 的 `TerrainBase::validate` 只查 FRESH。main `edit/apply.rs:608-616`（`SetWater` 只 `normalize_fresh`）与 `edit/tests.rs:402` `set_water_does_not_auto_set_fresh_and_keeps_brackish` **明确固化** `water==0` 保留 `BRACKISH`。→ 属**生成期不变量与运行期不变量口径不一致**，不是单纯 `set_water` 笔误。
- 语义分裂：`PipelineSim::apply_replay_command` kind 6（`full_stack.rs:374-383`）在 `depth==0` 时额外 `set_flags(flags & !(BRACKISH|LAKE_OUTLET))`，而 `wb_save::fixture::TestSim::apply_command` kind 6（`fixture.rs:445-451`）只调 `set_water`；另外 kind 1 钳制 `[-2500,2900]`（`full_stack.rs:333-339`）vs `[-8000,8000]`（`fixture.rs:402-409`），kind 5 `(cmd.arg1 % 1000) as u32`（`full_stack.rs:370-373`）vs `(cmd.arg1 as u32) % 1000`（`fixture.rs:440-443`）——同一 NWRP 文件在两实现上重放结果不同（如 `arg1=2^32` 时 owner 296 vs 0）。`replay.rs:88-100` 仅有 kind 名注释，无单一权威实现。
- 建议（请主进程裁决/派修）：① R0 v0.4/03/12 owner 明确：`water==0 ⇒ 清 BRACKISH/LAKE_OUTLET`（改 `Chunk::set_water` + `edit` `normalize_fresh` 扩为 `normalize_water_flags` + `TerrainBase::validate`/`check_world` 对齐），或明确 `flags_water_required` 仅生成期、运行期只保 FRESH 并把 `check_world` 标注为生成期检查；② 在 `wb_save`/`wb_sim` 放一份 `ReplayCommand` kind 1..6 的权威 apply 实现（或 trait 默认方法），`TestSim` 与 `PipelineSim` 共用，删掉 harness 局部 workaround；③ 在 `wb_world::chunk` 单测补 `set_water(0)` 清标志回归（或按裁决补"保留"断言），并在 full_stack 加 1 条命中 brackish 格的 replay 用例；④ 本条不阻塞 test-only 分支合并，但必须进 INBOX/R0 台账。

### P2（建议修复/登记）

1. **P2-1 "全栈"范围与 `i6-realdriver` 重复实现**：`PipelineSim`（`full_stack.rs:146-451`）是测试内合成模拟：每个到期系统只做单格 `mix64` 派生编辑（`apply_scheduler_edit:455-501`），不调用任何业务系统（AI/经济/生态/生命/天气），Power 命令映射到地形编辑（`:293-321`）；CLI 仍 ToyDriver（`cli.rs:829`）。报告 §0/§6-5 已披露，但"全栈"易被读成玩法级往返；且审校时在飞未提交 worktree `game-worktrees/i6-realdriver` 已有 `crates/wb_headless/src/real_driver.rs`（gen+8 阶段+时间轮+预算+HashCadence）与 `tests/real_driver.rs`。建议：报告标题/结论加限定"内核管线级（调度/存档/回放/哈希，非业务系统）"；主进程合并 `i6-realdriver` 后让 `full_stack.rs` 改驱动 `RealDriver` 或把 `PipelineSim` 提炼为共享测试夹具；`t12/t13` 的 `driver=="toy"` 断言（`:1653-1656,1747`）改为接受 `"toy"` 或 `"wb_sim"`/非空。
2. **P2-2 时间轮相对视界**：`full_stack.rs:186-198` 从 `start+1..=start+WHEEL_HORIZON(20,000)` 排 AUTO_SAVE/冷却；连续实例排到 20,000，读档实例（start=400）排到 20,400，>20,000 tick 后二者事件不同（t07 只到 800 未触发）；真实时间轮到期项应持久化（R0 `SAVE-16C` `ScheduledOp`）。建议改为绝对视界或每次 pop 后按 `tick+period` 续排，并在报告注明覆盖上限。
3. **P2-3 合成编辑破坏 gen 10 项不变量而测试只验 `validate_all`**：`apply_scheduler_edit` 盲写 `set_biome((r>>48)%26)`（`:488-490`）、`apply_replay_command` kind 2 盲写 biome（`:342`）、kind 6 盲写 water（`:374-383`）会造出水/陆 biome 不一致、`deep_sea` 深度不足等；独立探针：3478 次盲写 biome 后 `validate_all()==Ok` 但 `check_world` 5060 违例（`water_biome_consistency=3478`、`deep_sea_depth=1582`）。t05/t07/t11/t16 只断言 `validate_all()`（`:867,1097,1452,1854`）。建议：约束合成编辑保持水陆类/深度一致，或在断言与报告明确"仅 TerrainBase 级不变量"。
4. **P2-4 t06 声称"乱序 seq 1/3/2 按 1,2,3 消费"未被断言**：`full_stack.rs:900-943` 三条命令分别改 (10,20) elev / (30,40) moist / (50,60) veg，不同格不同字段，任何消费顺序终态相同；只断言 `applied_through==3`、`world.seq==3`、pending 空。且"重复 seq 先到者胜"用同一内容 `c1` 提交，无法验证。建议 `PipelineSim` 记录已应用 `seq` 日志并断言 `[1,2,3]`，或令两命令冲突于同一格；重复 seq 用不同参数验先到者胜。
5. **P2-5 t10 篡改断言偏松**：`full_stack.rs:1362-1373` 仅断言 `div.tick>=50 && div.tick%50==0 && div.tick<=300`，`End`@300 分歧也通过；未断言首个分歧恰为被篡改命令之后的首个 50-tick 轻量检查点，也未断言 `div.part`。当前 seed 输出确定（tick=50, part=roster）。建议计算被篡改命令 tick，断言 `div.tick == 下一个 50 倍数` 且 `div.part == Some("roster")`（或按 kind 断言），并可补一条 terrain 类篡改用例。
6. **P2-6 轻量 `StateHash` 采样语义**：`wb_save/src/world_hash.rs:637-683` 仅采样 5 锚点+64 派生格+≤32 实体+尾 4 事件+≤8 暖块×4 格；t05 "light 2000/2000"（`:843-849`）、t07 "light 400/400"（`:1073-1077`）只证明采样一致；全图等价靠 full 检查与终态 `world_hash`/重编码逐字节。t05/t07 已配 full 检查（5/5、4/4）故声明可接受，但建议在报告 §2 行与断言消息注明"light=采样（非全图）"。
7. **P2-7 报告发现 #5（`HotColumnRefs`）措辞不实**：`steps_final.rs:204-228` 字段全 `pub` 且 `gen/mod.rs:87` 经 `wb_world::worldgen::HotColumnRefs` 公开重导出；独立探针在外部 crate 以字面量构造 12 列并调用公开 `world_hash_draft(&out.header,&cols)`，结果与 `GenOutput.world_hash_draft` 逐字节一致（`8d786c4f…79f6`）。真正缺口仅是无 `HotColumnRefs::from_world`/`world_hash_draft_world` 便捷函数（`content_hash_world` 有）。建议报告 §3-2/§5#5/§6 改为"缺便捷构造器/复算 helper"（P2 便利项），并在 `wb_world::gen` 补 `from_world` + `world_hash_draft_world`，t02/t04 顺带加读回网格复算断言。
8. **P2-8 报告发现 #2（哈希双轨）需按 main 新事实更新 + 18D 覆盖**：main 已合 `wb_core::blake3`（`7ccccd7`；`crates/wb_core/src/hash.rs:131-155` 导出 `Blake3Hasher`/`hash_bytes`）；`wb_save/src/blake3.rs` 仍是私有副本（探针：`wb_core::hash::hash_bytes` 与 `wb_save::blake3::hash` 在 `abc`/空/22 B 输入上输出相等）；`wb_world::gen::hash::Hasher256` 仍是草案非 BLAKE3；`feat/i1-wbhash`（`cbce11c`）在飞宣称统一 WBH2 world_hash 与单份 BLAKE3。另探针：同网格 `generation(2,453)` 与 `generation(3,999)` 的 `world_hash` **相等**、文件字节不同（footer `file_hash` 不同）——按 R0 `T-12` `gen_meta`（WorldHeader）入 `data_hash` 而非 `world_hash`；但 `wb_save` 当前无 `data_hash` 字段/门禁（段 4 仅 `content_hash`，测试把 `meta.content_hash` 设成 gen 值但读档不校验与 18D 的一致性）。建议：① 报告 INBOX 条更新为"main 已有 `wb_core::blake3`；`wb_save::blake3` 改委托 `wb_core::blake3`；`gen::hash::Hasher256` 切 `wb_core::hash_bytes` 并 bump `GEN_VERSION` + 重录 4 个 `GOLD_*`"；② 12 章/R0 明确 `gen_meta → data_hash` 并在 `SaveBuilder`/`verify` 落地 `data_hash`（或至少 load 时复算 `content_hash_world` 与段 4 比对）；不要把 `gen_t` 塞进 `world_hash`；③ `full_stack.rs:1243,1326` 的 `wb_save::blake3::hash` 在单源后改走 `wb_core::hash::hash_bytes`。
9. **P2-9 覆盖缺口（对齐 DA-*/FT-*/T-*）**：① 未覆盖：DA-02 阶段 checksum（`ChecksumObserver` 已有，harness 用 `NoopObserver` `:439`）、DA-03 跨进程同命令（两独立进程）、DA-04 threads 1 vs 8、DA-05 batch 1/2/5、DA-09 内容失配拒载、DA-10 跨平台 L2、DA-11 积分等价、DA-12/13/15、DA-17 速度/暂停、DA-18 相机/观察者、DA-19 `.wbd` 取证包（t10 只到 `Diverge`）、DA-25…28、FT-15 缺段；② `t07` 输出 `entities=0`、gen `eco_blocks=0`（`crates/wb_world/results/gen_check.txt:9`），`full_stack.rs:1050-1051,1095-1096` 对空实体表/空暖层断言；建议补 1 条"spawn 若干实体 + 暖层非零 → save→load→hash/逐字节重编码"往返；③ `t11` 在 main 合 `edit` 后切 `WorldMap::edit` 批量接口；④ 报告 §6-4 把"跨进程确定性（DA-01/DA-16）"改为 DA-03/DA-10。
10. **P2-10 金值/CI/平台**：`full_stack.rs:69-78` 4 个 `GOLD_*` 与 `crates/wb_world/results/gen_check.txt:9,11`、`gen_hash_p1/p2.txt:1-2` 重复但无共享 fixture（建议 `gen_golden.json` 或 `wb_world` 单测同源，避免两处漂移）；`.github/workflows/ci.yml:53-65` 仅 `cargo test --workspace --locked`（ubuntu-latest），**不跑 `--ignored`** → t15（1024² 金值）/t16（2×10,000 tick）不进 CI；建议 nightly/CI 增 `cargo test -p wb_headless --test full_stack --locked -- --ignored`。金值只在 Windows 开发机验证；`gen` 仅用 IEEE 白名单 f64 `+ − × ÷ floor round sqrt`（`gen/noise.rs:1-5`）预期跨平台一致，首次 Ubuntu CI 即 L2 验证；任何 `GEN_VERSION` bump/哈希统一需同步重录 4 常量。
11. **P2-11 小项**：① `t02` 第 626 行重复断言（620 已断言）；② `t14` `FirstDivergence` 只 `is_some()`（`:1559-1560`）未验 `part=="terrain"`；③ `t14` 计时单样本（`:1562-1571`），报告 11.85 µs/7.79 ms 与复跑 20–27 µs/12–14 ms 有量级差（报告已注明负载波动、仅遥测）；④ 报告表中的 `t07` 终 hash `451cf5bd…`、`t09` chain `0x62fe8fa8b3cd50ee`、`t04` world_hash `16633e59…`、`t05` due=114,415 均仅打印未断言为常量（建议把跨进程/跨 profile 敏感的 2 个终 hash 钉成常量，hash 统一时统一更新）；⑤ `PipelineSim::step` 先 `tick+=1` 再 drain，`Command.commit_tick` 未校验（`:391-417`；`wb_sim/src/command.rs:15-17` 亦标 TODO），提交于 tick t 的命令在 tick t+1 阶段 1 执行；⑥ t06 事件账本 `[100,200,300,400,400]`/`[1,1,1,2,1]` 属 harness 自定义约定（AUTO_SAVE 以事件入账），建议注释标明非 R0 规定。
12. **P2-12 报告/摘要措辞**：① §2 t07 行"events/entities 一致"中 `entities=0`（空表断言），建议注明；② §2 t05 行"每 tick done_units=48"仅在终态断言（`:876`）；③ §6-4 DA 编号误标（见 P2-9④）；④ §3-2/§5#5 `world_hash_draft` "无公开入口"表述过强（见 P2-7）。

---

## 3. 独立复核记录

### 3.1 门禁（worktree `E:/新worldbox项目调查/game-worktrees/i6-pipeline-roundtrip`，`CARGO_TARGET_DIR=E:\rust\target-review-pipe`）
| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check` | ✅ exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ✅ exit 0（0 warning） |
| `cargo test --workspace --locked` | ✅ 全绿（exit 0）：wb_core lib 120 + 14（4+3+2+5）；wb_api 12+1；wb_headless lib 50 + cli 30 + **full_stack 14 passed / 2 ignored（1.78 s）**；wb_save lib 53 + save_contract 10；wb_sim lib 70 + pipeline_smoke 1；wb_world lib 134 + property 5 + terrain_contract 10；wb_path 64；doctests 全过 |
| `cargo test -p wb_headless --test full_stack --locked -- --nocapture`（并行） | ✅ 14 passed / 2 ignored，1.78 s（`--test-threads=1` 串行 8.20 s，首轮冷缓存） |
| `cargo test -p wb_headless --test full_stack --locked -- --ignored --nocapture` | ✅ 2 passed（t15 1024² gen 1084.9 ms/save 4,828,954 B/load 233.7 ms；t16 2×10,000 tick 935.9 ms，full_checks=25，due=572,075，deferred=92,075），2.90 s |

### 3.2 报告数字复核（与 `docs/I6_PIPELINE_ROUNDTRIP_REPORT.md` §2 逐项比对）
- 金值/哈希：t01 `content_hash=5fc84003…72ac`、`world_draft=8d786c4f…79f6`、land=518、23 生境、max_elev=1300、gen_t=453、sites=16/regions=64 ✅；t03 `world_hash 16633e59…→fe14b360…`、active=4 ✅；t04 `1,319,587 B`、`world_hash=16633e59…93b7` ✅；t07 终 hash `451cf5bd…8a6b`、full_checks=4、events=10、entities=0 ✅；t08 `save=1,320,610 B`、terrain@661241 段 18 ✅；t09 `cmds=232`、`nwrp=1,335,823 B`、`chain=0x62fe8fa8b3cd50ee`、full=2/light=20/kf=2 ✅；t10 `tick=50 part=roster` ✅；t11 `256 active chunks`、`save=1,319,721 B` ✅；t12 `hash=0x4eff29f8c181de3c`、trace_lines=1、7 产物 ✅；t15 `save=4,828,954 B`、`world_hash=c2751beb…b0ff`、gen 916.9–1084.9 ms ✅；t16 `due=572,075`、`deferred=92,075`、full_checks=25 ✅；t05 `due=114,415 ran=96,000 deferred=18,415` ✅。
- 耗时类（仅遥测、随负载 0.4–2×）：t01 gen 255–520 ms（报告 306.3）；t04 encode 20.8–25.6 ms / decode 86.9–141.9 ms / world_hash 8.96–20.93 ms（报告 26.3/96.1/12.1）；t14 light 20.9–27.3 µs / full 12.5–14.3 ms（报告 11.85 µs/7.79 ms）；t05 391.6–644.3 ms（报告 586.0）；均与报告"受后台负载波动"的说明一致。
- 16 项测试 = 14 默认 + 2 `#[ignore]` ✅；门禁表测试计数与实跑完全一致 ✅。

### 3.3 合并副本复核（main 快照 + 分支两文件，仓外 `E:/rust/review-pipe-main{2}`，已清理）
- `ec15ce0`（含 i1-wbblake3/i6-life/i2-wbdata/i5-wbrender/i3-wbnarrative）：`git merge-tree --write-tree main 6a2f4dd` exit 0；`cargo test -p wb_headless --test full_stack --locked` → 14 passed / 2 ignored（1.01 s）；`--ignored` → 2 passed（1.31 s）。
- `3442e42`（含 `d422a0c feat/i1-wbedit`、`4d45329 feat/i6-story`）：`git merge-tree --write-tree main 6a2f4dd` exit 0；`cargo test -p wb_headless --test full_stack --locked` → 14 passed / 2 ignored（1.23 s）。
- 结论：分支零文本冲突、与 main 当前 API 兼容；合并后需按 P1-2 切 `t11` 到 `WorldMap::edit` 并更新报告。

### 3.4 独立探针（`E:/rust/review-pipe-probe`，外部 crate 依赖 worktree 三 crate，已清理）
```
brackish cells=548 outlet cells=307 first_brackish=Some((483, 3))
check_world before: ok=true total_violations=0
after set_water(0) at (483,3): before water=3 flags=0x02; after water=0 flags=0x02 (BRACKISH=true FRESH=false OUTLET=false)
validate_all after: Ok(())
check_world after: ok=false violations=8 water_check=1
  flags_water_required=1  water_biome_consistency=1  no_orphan_water=6
save/load after: water=0 flags=0x02
after 3478 blind biome edits: validate_all=Ok(()) check_world ok=false violations=5060
  water_biome_consistency=3478  deep_sea_depth=1582
gen_meta: s1=(2,453) s2=(3,999) world_hash_equal=true bytes_equal=false
content_hash_world==gen: true
queue applied_through after drain=5 dup_submit_3=Duplicate { seq: 3 }
rebuilt queue (as from_parts does) applied_through=0 submit_3=Queued
HotColumnRefs literal constructible; manual world_hash_draft recompute == GenOutput.world_hash_draft: true (8d786c4f…79f6)
wb_core::blake3 vs wb_save::blake3 equal on abc/empty/22B: true (在 main 快照 /e/rust/review-pipe-main 上复核)
```

---

## 4. 建议与合并顺序

1. **可合并性：PASS**。分支仅新增测试与报告，与 main 零冲突；建议主进程：① `git merge main`（当前 main 已含 `wb_world::edit`、`wb_core::blake3` 等）→ 解冲突（预计 0）→ 重跑 fmt/clippy/test；② 修 P1-1（`CommandQueue` 恢复水位 + `PipelineSim::from_parts` + t07 断言 + 报告 §4）与 P2-1/P2-4/P2-5/P2-7/P2-12 的低成本项；③ 把 `t11` 切到 `WorldMap::edit`（保留 `set_*` 对照）；④ 更新报告 §3/§5/§6 与 INBOX 条目（edit 已合、hash 双轨新事实、set_water 口径、HotColumnRefs 措辞）；⑤ 合入 main 并推送。
2. **P1-3 裁决与派修（不阻塞本 test-only 分支）**：主进程裁决 `water==0` 时 `BRACKISH/LAKE_OUTLET` 的契约口径（R0 v0.4 / 03 / 12 owner）：推荐"运行期 `set_water(0)` 清 `FRESH|BRACKISH|LAKE_OUTLET`（`Chunk::set_water` 与 `edit::SetWater` 同步）+ `TerrainBase::validate` 或 `check_world` 对齐"，或明确 `flags_water_required` 仅生成期并把 `check_world` 标注为生成期检查；同时把 `ReplayCommand` kind 1..6 语义收敛到 `wb_save`/`wb_sim` 单一实现，`TestSim`/`PipelineSim` 共用并删掉 harness workaround。
3. **与 `i6-realdriver` 协调**：`game-worktrees/i6-realdriver` 已有未提交 `RealDriver`；建议由该任务吸收 `PipelineSim` 模式或合并后让 `full_stack.rs` 改驱动 `RealDriver`，避免两套"真实驱动"长期分叉；`t12/t13` 的 `driver=="toy"` 断言届时同步放宽。
4. **后续任务（P2 登记）**：DA-02/03/04/05/09/10/11/17/18/19/25-28、FT-15、非空实体/暖层往返、CI `--ignored` 夜跑、golden fixture 单一来源、哈希单源（`wb_save::blake3`→`wb_core::blake3`、`gen::Hasher256`→BLAKE3 + `GEN_VERSION` bump + 重录金值）、`data_hash`/`gen_meta` 门禁、`HotColumnRefs::from_world` + `world_hash_draft_world`。

---

## 5. 审校声明

- 只读审校：未修改 `E:/新worldbox项目调查/game-worktrees/i6-pipeline-roundtrip` 任何文件；未执行 git 写操作（仅 `git log/diff/show/ls-tree/merge-tree/worktree list/archive/rev-parse` 只读）；未访问 `repos/`。
- 复核构建/探针产物仅写入 E 盘仓外 `E:\rust\target-review-pipe*`、`E:/rust/review-pipe-*`（main 快照与探针已清理；target 缓存保留供复跑）；分支 worktree 复核前后 `git status --short` 为空。
- 本报告写入 `synthesis/qa/impl-review-i6-pipeline-roundtrip.md`，摘要写入 `synthesis/qa/impl-review-i6-pipeline-roundtrip-SUMMARY.md`（参考项目设计库文档，不涉及 game 仓库）；关键发现已追加 `synthesis/blueprint/INBOX.md` 末尾。

---

## 6. 修复复验（修复子进程 `i6-pipeline-fix`，2026-12-17）

> 对象：分支 `feat/i6-pipeline-roundtrip` @ `c5e5230`（在 `6a2f4dd` 后 `git merge main` = `899a1f5`，0 冲突；0 改 `main`/其他 worktree，未 push/merge）。验证环境 `CARGO_TARGET_DIR=E:\rust\target-pipeline`。

### 6.1 P1×3 关闭情况

- **P1-1 关闭**：`wb_sim::CommandQueue` 增 `with_progress(epoch, world_id, applied_through)` 与 `restore_progress(applied_through)`（`crates/wb_sim/src/command.rs`，单测 `t0_queue_with_progress_restores_applied_highwater`）；`PipelineSim::from_parts` 以 `meta.seq` 初始化队列（`full_stack.rs`）。`t07` 增断言：读档续跑 `resumed.queue.applied_through()==16==snap.world.seq`；重投已应用 `seq=1`（新参数）→ `Duplicate{seq:1}` 且 `resumed/a` 的 `world_hash` 不变。
- **P1-2 关闭**：已 `git merge main`（合入 `d422a0c feat/i1-wbedit`、`7ccccd7 wb_core::blake3` 等 43 提交，0 冲突，`Cargo.lock` 未改）；`t11` 主路径改为 `WorldMap::edit(&mut EditState, &EditBatch)`（`BatchMode::BestEffort`，64 op：SetElev/SetMoist/SetVeg/SetBiome/SetState，`receipt{ops:64,accepted:64,rejected:0,changed_cells:64}`、`EditLog.len()=64`），保留同批 op 经 `WorldMap::set_*` 落到第二实例的逐字节对照（热层/活跃集/`world_hash` 一致）；报告 §3/§5/§6 已更新（`I6-PR-01` 关闭）。
- **P1-3 关闭（含 `wb_world` 实现 bug 修复，归属 `wb_world`）**：`Chunk::set_water` 在 `water==0` 时清 `FLAG_FRESH|FLAG_BRACKISH|FLAG_LAKE_OUTLET`（`wb_world/src/chunk.rs`、`grid.rs` 文档同步；单元测试与 `wb_world/tests/property.rs` oracle 更新）；`edit/apply.rs::normalize_fresh` 同步清三标志，`edit/tests.rs` 更新为 `set_water_drain_clears_fresh_brackish_and_lake_outlet`。`wb_save::apply_replay_command(world, grid, entities, cmd)` 为 kind 1–6 唯一权威实现（统一 kind 1 钳制 `[-8000,8000]`、kind 5 `arg1.rem_euclid(1000)`、kind 6 经 `set_water`），`TestSim` 与 `PipelineSim` 共用，删除 harness 局部 workaround；`wb_save` 单测 `t0_replay_apply_command_canonical_semantics_and_drain_clears_water_flags`；`full_stack.rs::t18` 命中生成世界首 brackish 格 (483,3)：`water=3 flags=0x02 → water=0 flags=0x00`，`validate_all` 过，`check_world.flags_water_required=0`（修复前 1）。`TerrainBase::validate` 未收紧（仍只查 FRESH）。

### 6.2 P2×12 处理

已处理 12/12（快速项均落地；部分仍留 open 已注记）：P2-1（报告/测试头限定「内核管线级（非业务系统）」；t12/t13 `driver` 断言改非空标识）、P2-2（时间轮 `from_parts` 只排首项，`step()` pop 后 `+400`/`+37` 续排，无预排视界；t05 断言终态 wheel 2 项）、P2-3（调度 biome 保持水陆一致 + t11 biome 同约束；t05/t11 增 `check_world` 0 违规；t09 注明回放仅保证 TerrainBase 级）、P2-4（`applied_seq_log=[1,2,3]`；重复 seq 不同参数 +8/+32 验先到者胜）、P2-5（t10 精确断言 `div.tick==(commit_tick/50+1)*50`、`part==Some("roster")`；补地形类 kind 2/6 篡改 → `part==Some("terrain")`）、P2-6（light=采样（非全图）注释/消息/报告）、P2-7（`wb_world::gen` 增 `HotColumns::from_world/as_refs` 与 `world_hash_draft_world`，t02/t04/t15 复算断言；报告措辞更正）、P2-8（`wb_save::blake3` 改 `wb_core::blake3` 薄重导出；full_stack build_hash 用 `wb_core::hash::hash_bytes`；报告按 main 事实更新：`feat/i1-wbhash` 未合 main）、P2-9（新增 `t17` 非空实体 3+暖块 2 往返；§6-4 DA 编号更正为 DA-03/DA-10；其余 DA/FT 仍 open）、P2-10（CI test job 增 `cargo test -p wb_headless --test full_stack --locked -- --ignored`；golden 共享 fixture 留 open）、P2-11（删 t02 重复断言改复算；t14 断言 `part=="terrain"`；t07 终 hash 钉 `154080b6…e231`、t09 chain 钉 `0x82b3facaf9878bc1`；step 校验 drained `commit_tick<=tick`；t06 注明 AUTO_SAVE 入账为 harness 约定）、P2-12（报告措辞更新）。

### 6.3 门禁复验（`feat/i6-pipeline-roundtrip` @ `c5e5230`）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | ✅ exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ✅ exit 0（0 warning） |
| `cargo test --workspace --locked` | ✅ exit 0（全绿）：wb_headless **full_stack 16 passed / 2 ignored**；wb_save lib 53 + save_contract 10；wb_sim lib 285+2 ignored + pipeline_smoke 1；wb_world lib 180+1 ignored + property 5 + terrain_contract 10；wb_core 133+1 ignored+14；其余 crate 与 doctests 全过 |
| `cargo test -p wb_headless --test full_stack --locked -- --ignored` | ✅ 2 passed（t15 1024² gen 1090.7 ms / 4,828,954 B / world_hash c2751beb…b0ff；t16 2×10,000 tick 929.1 ms / due=572,075 / deferred=92,075 / full_checks=25） |
| 确定性数字 | 金值/字节数 `1,319,587`/`4,828,954`/`1,335,823`/计数 `232/2/20/2` 等复现；因修复轮语义变化更新的数字：t07 终 hash `154080b6…e231`、t09 chain `0x82b3facaf9878bc1`、t08 save `1,320,580 B`；报告 `docs/I6_PIPELINE_ROUNDTRIP_REPORT.md` 已同步 |

### 6.4 结论与遗留

- **可合并：是**（P1×3 全关闭，P2 快速项全部处理，门禁全绿；与 `main 899a1f5` 已合并校验）。
- **遗留 open**：`i6-realdriver` 未合 main / CLI 仍 `ToyDriver`（`I6-PR-04`，t12/t13 已放宽）；`feat/i1-wbhash` 的 WBH2 统一未合 main（合并后需重录 `GOLD_*`/`T07_FINAL_WORLD_HASH`/`T09_CHAIN`）；DA-02/03/04/05/09/10/11/17/18/19/25–28、FT-15、2048²、18C 元素层等覆盖缺口；golden 共享 fixture；单格抽干后 `water_biome_consistency`/`no_orphan_water` 需配合群系/`rehydro`（R0 台账登记）。
- **注意**：本修复触碰 `wb_world`（`set_water`/edit 归一语义 + gen 复算 API）、`wb_save`（blake3 委托/replay 权威 apply）、`wb_sim`（队列恢复 API），合并 main 后建议对 `feat/i1-wbhash` 等在飞分支做 rebase 冲突检查。
