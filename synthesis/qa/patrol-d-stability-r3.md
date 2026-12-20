# D 线（稳定性与健壮性）第三轮严格巡检报告 — `patrol-d-stability-r3`

- **巡检对象**：`E:/新worldbox项目调查/game`（只读；未修改 main/工作树/分支；未 commit/merge/push）。
- **快照**：观察期间 main 由 `9933317` → `ed70654`（04:05:58）→ `f67303a`（04:16:17，merge `hardening-s-batch-1`）。本报告静态审查、定向测试与探针均在 detached 临时 worktree `game-worktrees/_patrol-d3-head`（初始 `9933317`，后 `git reset --hard f67303a`）上完成；最终结论以 **`f67303a`** 为准。`validate-content` 分支审计在临时 worktree `game-worktrees/_patrol-d3-vc`（`f0ad109`，未合 main）完成。
- **构建/探针环境**：`CARGO_TARGET_DIR='E:\rust\target-patrol-d3'`（`CARGO_INCREMENTAL=0`、`CARGO_PROFILE_DEV_DEBUG=0`、`--offline`）；探针与日志位于仓库外 `E:/rust/patrol-d-tools-r3/`（`probe/`、`bin/`、`out/`、`*.log`）。
- **范围**：① r2 的 P0×3 / P1×4 / P2×8 在 main 现状复核；② 自 r2 快照 `9a12f0e` 之后新合入代码（v0-01/03/04/05/06/12/17/18、T1 seg、simroot-p1-fix、passgrid/merge、first-screen/v0-10b、real-assets/fonts/lang、powers、eco、perf cache、content-alignment、arch types、hardening-s-batch-1 等）的稳定性/健壮性/确定性审计；③ 入口非法/极端输入实测（`scenario`、`wb_scenario_check`、`longrun`、`validate-content` 分支、WSIM/WBSV 存档、`SimConfig`/restore、`PowerRuntime`、`parse_json`、内容目录）；④ 问题清单 P0/P1/P2 + Top 5 + 复检指标表。

---

## 0. 结论摘要

| 维度 | 结论 |
|---|---|
| r2 P0×3 | **全部关闭**：D-21 金值红（`195a3c5`/`a84e261` 已绿，本轮在 `f67303a` 复跑 `gen_golden` 2 passed/1 ignored、`wb_world --lib` 2 passed、`full_stack t01` 1 passed）；D-22 `SimConfig` 上界（实测 `think_period=u32::MAX`/变异载荷全部即时 `InvalidConfig`，0 ms，不 abort）；D-23 编译红（main 编译/探针/定向测试全过，powers 已合 `b4563fb` 无 trait 冲突） |
| r2 P1×4 | **3 关闭 + 1 仍在**：D-24 `target_tick` 挂起（`SimSession::restore_from_bytes` 对 1e9/`u64::MAX`/10,000,001 全部 0 ms 拒绝；但残留 10M 上限的**时间预算**问题 → 新 D-38）；D-25 场景词法 O(n²)（1 MiB/2 MiB/4 MiB 场景 2.16 s/2.23 s/0.83 s，修复前 1 MiB≈30 s；`wb_scenario_check` 2 MiB 0.58 s、17 MiB ~4.9 s 拒绝）；D-26 `parse_json` O(n²)（64/256 KiB 0 ms；>256 KiB 字符串即时拒绝；>1 MiB 输入 `input too large`）；**D-27 powers Drag 越界仍在**（power 模块已入 main；`PowerRuntime::resolve_op` 实测 >4 s 未返回 → 新 D-37，P1） |
| r2 P2×8 | 部分闭环：D-28 `with_capacity` 钳制（144 B 载荷声明 4M 条 0 ms 拒绝）；D-33 `wb_scenario_check` 上限/`--out` 预校验（测试+实测通过）；D-29 部分（`wb_mod` `unreachable!` 改 Err；`#[allow]` 缺 reason 由 22/47 降至 **15/56**）；D-11 部分（`hardening-s-batch-1` 新增 `wb_save/tests/fuzz_style.rs`，1 passed / 12.57 s）；其余 D-15/D-17/D-18/D-30/D-31 仍在（见 D-44） |
| 生产 panic 面（`f67303a`，扫描 221,187 生产行 / 79,727 测试行） | `unwrap()` **0**、`expect(` **6**（r2 为 4；fix-patrol-d-r2 曾清零，新合代码重新引入 6）、`panic!` **0**、`unreachable!` **0**、`todo!/unimplemented!` **0**、`unsafe` 词元 **0**、`while true` **0**。6 处 expect：`wb_app` 5 处（均有前置守卫，缺 `// invariant:`）+ `wb_save::session_io::state::SessionState::new` 1 处（公开夹具 API，文档化 `# Panics`，`persons` 无上界）→ D-40 |
| 确定性风险 | 主库（wb_core/wb_api/wb_data/wb_path/wb_world/wb_sim/wb_save/wb_net/wb_mod/wb_narrative）生产 0 `unsafe`、0 `rand::`、0 `std::thread::spawn`、0 `SystemTime/Instant` 入裁决/哈希；`HashMap/HashSet` 仅 `wb_render::atlas`（6/2，全部 `get/contains/entry` 查找，有序集合用 `BTreeMap`）；`std_time` 仅 wb_app/wb_headless（UI 遥测/时钟/报告）、wb_path `queue.rs:713`（仅守卫模式）、wb_world `gen/progress.rs`（预算/遥测）。ecol 全整数 Q10/Q12/Q8；terrain digest 缓存按块 revision 精确失效（代码审阅 + `terrain_digest_cache_*` 测试通过） |
| `#[forbid(unsafe_code)]` 覆盖 | 13 个 crate `lib.rs` 全部有 `#![forbid(unsafe_code)]`，且 `wb_app/src/main.rs`、`wb_headless/src/main.rs`、`wb_headless/src/bin/wb_scenario_check.rs` 均有；13 个 crate 的 `Cargo.toml` 全部 `[lints] workspace = true`，根 `[workspace.lints.rust] unsafe_code = "forbid"`；release `overflow-checks=true` 已覆盖 10 个核心 crate（含 wb_net/wb_mod/wb_narrative） |
| 本窗口新问题 | **P0 = 1（已闭环，过程回归）**、**P1 = 3**（D-36 wb_app 读档 tick 无界重放挂起；D-37 powers Drag 挂起残留；D-38 SimSession 10M tick 上限的残余时间预算）、**P2 = 7**（D-39…D-45） |
| 实测抽检 | 无 panic、无 abort、无栈溢出；发现 2 个**真实挂起面**（`PowerRuntime::resolve_op` Drag、`wb_app::GameSession::restore_from_bytes` 大 tick）与若干内存/入口上限不一致项（§3） |
| 定向回归测试（`f67303a`） | `wb_sim --test session_root` **47 passed / 0 failed / 2.88 s**；`wb_save --test session_roundtrip` **22 passed / 0 failed / 2.10 s**；`wb_save --test fuzz_style` **1 passed / 0 failed / 12.57 s**；`wb_headless --test patrol_d_r2_cli` **1 passed / 0 failed / 0.10 s**；`wb_world --test gen_golden` **2 passed / 1 ignored / 3.09 s**；`wb_world --lib`（p11/t17 过滤）**2 passed / 1 ignored**；`wb_headless --test full_stack t01_` **1 passed / 1.09 s**。合计 **76 passed / 0 failed / 2 ignored**。全量 workspace 测试未由 D 线重跑（E 线负责；本轮一次全量编译尝试遇 E 盘瞬时写满致 rustc 崩溃，属环境因素，后 E 盘恢复后改跑定向回归） |

**最优先 5 条**：① **D-36**（`wb_app` 读档 `plan.tick` 无上界 → 构造 `world.tick=1e12` 的合法 WBSV 被 `LoadJob` 接受、`GameSession::restore_from_bytes` 实测 >4 s 未返回，且 UI 线程同步调用 → 挂死）；② **D-37**（`PowerRuntime` Drag 矩形不裁剪 `to`，`(65535,65535)` 实测 >4 s 挂起）；③ **D-38**（`SimSession` 10M tick 上限下 64² 重放 ≈425 s、512²+ 更久，建议尺寸感知预算/取消）；④ **D-39**（`wb_app` 与 `FsSaveStore` 多处 `fs::read` 无大小上限）；⑤ **D-40/D-43**（生产 `expect` 6 处红线计数 + `validate-content` 分支未合 main）。

---

## 1. r2 问题现状复核（首轮遗留 + r2 新发现）

| 项 | 级别 | r3 现状（`f67303a`） | 证据 |
|---|---|---|---|
| D-21 main 金值红 | P0 | **已关闭** | `gen_golden` 2 passed/1 ignored；`wb_world --lib`（`p11_golden_not_regressed`、`t17_unicode_and_overlong_inputs`）2 passed/1 ignored；`wb_headless --test full_stack t01_` 1 passed |
| D-22 `SimConfig` 缺上界 → 36 GB abort | P0 | **已关闭** | `host.rs:181-196` 上界（`1..=1_000_000`/`1..=4096`）；`ai/step.rs:248`、`ai/utility.rs:883` 防御 clamp；探针：`validate` 对 `think_period=u32::MAX`、`budget=1_000_001`、`ai_budget=0` 返回 `InvalidConfig`；`SimSession::new(think_period=MAX)` 0 ms Err；WSIM 152 B 变异 `bytes[32..36]` 与 `bytes[35]^0x5A` → `Err(InvalidConfig)` 0 ms，无 abort |
| D-23 main 编译红 / powers 兼容 | P0 | **已关闭** | `b4563fb` 合入 powers 后 main 可编译；探针与 7 个定向测试目标全部编译运行；`PowerHandler` 只读契约统一（`wb_api::power`） |
| D-24 restore `target_tick` 无上界挂起 | P1 | **已关闭（SimSession）；残余见 D-38** | `host.rs:89` `MAX_RESTORE_TICKS=10_000_000`；`save.rs:446/521` 头/体双校验；`wb_headless/sim_save.rs` 加 `state_payload_meta` 一致性校验与 `MAX_SAVE_FILE_BYTES=300 MiB` 预检；探针：1e9、`u64::MAX`、10,000,001 全部 0 ms 拒绝；`t0_load_session_bytes_rejects_*` 测试通过 |
| D-25 场景词法器 O(n²) + `wb_scenario_check` 无上限 | P1 | **已关闭** | `scenario_file.rs:703` `next_utf8_char` 有界解码 + ASCII 快路径；`cli.rs:934` `MAX_INPUT_BYTES=16 MiB`；`wb_scenario_check` 读前 `metadata()` 预检 + `--out` 预校验；探针：`huge_1m` 2155 ms、`huge_2m` 2227 ms、`huge_4m` 825 ms（均 rc=0）；`huge_field` 17 MiB 838 ms rc=1；`wb_scenario_check` 2 MiB 579 ms rc=0、17 MiB rc=1；`patrol_d_r2_cli` 测试 passed |
| D-26 `parse_json` O(n²) | P1 | **已关闭** | `value.rs:272/274` `MAX_INPUT_BYTES=1 MiB`/`MAX_STRING_BYTES=256 KiB`；探针：64 KiB、256 KiB ok=true 0 ms；512/1024 KiB ok=false 0 ms（字符串超限）；>1 MiB `input too large`；单测 `parse_json_large_string_is_linear_time` 等在位 |
| D-27 powers Drag 越界 | P1 | **仍在 → D-37** | `powers/shape.rs:102-111` 仍 `for y in y0..=y1 { for x in x0..=x1 }` 不裁剪 `to`；`handlers.rs` 仅 `check_center(op.center)`；`runtime.rs:resolve_op` 直接调 `handler.resolve`，未走 `session::host::resolve_power_op`；实测 `PowerRuntime::resolve_op`（raise，center=(0,0)，radius=1，Drag to=(65535,65535)）**>4 s 未返回**（`timeout 4` rc=124）；同参数 `SimSession::apply_command` → `Err("power refused: OutOfBounds")` 0 ms（宿主路径安全） |
| D-28 `with_capacity(4M)` 内存放大 | P2 | **已关闭** | `save.rs:536/547/556` 按 `min(声明, remaining/最小条目)` 预分配；探针 144 B 截断载荷 `log_len=4,000,000` → `Err(unexpected end of payload)` 0 ms；`state_payload_meta` 对 4,000,001 拒绝 |
| D-29 新 panic 面登记/invariant | P2 | **部分** | `fix-patrol-d-r2` 已清零旧 4 expect/2 panic/5 unreachable；新合代码引入 6 expect（D-40）；`wb_mod/overlay.rs:1787` `unreachable!` 已改 `Err(E_PATCH_OP)`；`wb_core/fixed.rs` 等补 `reason=`；行级 `// invariant:` 仍未统一 |
| D-30 `wb_mod` manifest/patch 无大小上限 | P2 | **仍在** | `manifest.rs:519 parse_manifest`、`patch.rs:369 parse_patch_list` 无文本大小/ops 数/字符串长度上限；`MAX_MOD_ID_LEN` 仍仅覆盖 id |
| D-31 `StepReport` 派生物理等值含墙钟 | P2 | **仍在** | `wb_world/src/gen/progress.rs:542` 仍 `#[derive(Clone, Debug, PartialEq)]`，字段含 `step_elapsed_us`/`elapsed_us`（`:554` 起） |
| D-32 在飞分支新 expect | P2 | **已落地（合并后）→ D-40** | `feat/i6-realdriver` 合并后的 `real_driver.rs` 已无生产 expect（扫描 0，r2 的 3 处已消）；`feat/i5-first-screen` 的 5 处 expect 原样进入 main（`app_shell.rs:454,813`；`headless.rs:42`；`main.rs:557,602`） |
| D-33 `wb_scenario_check` 入口一致性 | P2 | **已关闭** | `wb_scenario_check.rs` 预检 `metadata().len() <= 16 MiB` + `validate_safe_path(--out)`；探针 `--out ../out2` rc=1、17 MiB rc=1；`patrol_d_r2_cli` 测试通过 |
| D-34 首轮遗留打包 | P2 | **部分** | 见 D-44：D-11 部分闭环（`fuzz_style.rs`）、D-14 15/56 缺 reason、D-15 `wb_api/ids.rs:187-193` `Cell::at` 仍截断 + `gen/noise.rs:57-70` `bilinear_i16` 仍 `l-1` 下溢/不校验 `grid.len()`、D-17 `elem/step.rs` 18 处 `let _ =` + `wb_app/main.rs:868/870`、D-18 `fixture`/`generator` 仍 `pub mod`（`unix_millis_now` 已用于 longrun 报告，非死代码）、D-19 CI 已有 `verify: screenshots (bevy_view)` 步骤编译/运行 wb_app（`ci.yml:190`、`verify.mjs:1191`）→ 已缓解 |

**r2 修复确认结论**：P0×3 全部关闭，P1 有 3 项关闭；`fix/patrol-d-r2` 的 `SimConfig` 上界、`target_tick` 上界、词法/JSON 线性化、`state_payload_meta`、`with_capacity` 钳制均已在 `f67303a` 生效并被回归测试/探针证实。**D-27（Drag）在 powers 合入 main 后重新成为有效问题**（r2 时仅存在于分支）。

---

## 2. 新合入代码稳定性审查（`9a12f0e` → `f67303a`，生产源码约 +40,600 行）

### 2.1 扫描口径与总览

- 扫描 13 crate 生产 `.rs`（剔除 `tests/ benches/ examples/ *_tests.rs *_bench.rs tests.rs bench.rs` 并剥离注释/字符串、截断 `#[cfg(test)]` 块）；生产行 **221,187**、测试/基准行 **79,727**。
- 生产计数：`unwrap=0`、`expect=6`、`panic=0`、`unreachable=0`、`todo=0`、`unimplemented=0`、`unsafe=0`、`HashMap=6`、`HashSet=2`、`std_thread=1`（`wb_headless/report.rs:38 available_parallelism`，仅元数据）、`rand_crate=0`、`while_true=0`、`no_mangle=0`；`as usize/u32/u16/u8` 等转换集中在有界解码与渲染层。
- 新模块的“上限 + 先验剩余字节再 `with_capacity`”模式在 `wb_api::save::seg`、`wb_save::session_io`、`wb_sim::session::save`、`wb_headless::longrun` 普遍落地；未发现 r2 那类“声明长度直接 `with_capacity`”的放大点（`SessionState::new(persons)` 例外，见 D-40）。

### 2.2 `wb_sim::session`（host/save/tick/systems/bootstrap/ports，约 5,700 行新增）

- **配置/载荷**：`SimConfig::validate` 全字段上下界（size 64..=2048 且 32 倍数、persons≤4096、settlements 1..=8、budget/ai_budget 1..=1e6、think_period 1..=4096）；`decode_state_payload` 校验 mode≤2、版本/magic、尾随字节、`target_tick≤MAX_RESTORE_TICKS`、三类长度上限（4M/1M/1M）并在每次 `with_capacity` 前用 `remaining()/MIN_*_BYTES` 钳制；`state_payload_meta` 在 `ed70654` 后与 v2 头严格对齐（探针 roundtrip `load_session_bytes` Ok、`state_payload_meta_matches_saved_tick_and_log_len` passed）。
- **恢复**：`restore_from_bytes` 重放前先 `SimSession::new(payload.config)` 校验；日志按 `apply_tick` 对齐 `0..target_tick`；`expected_world_hash` 校验失败即拒载。残余：`MAX_RESTORE_TICKS=10M` 仍是分钟级预算（D-38）。
- **命令面**：`SimSession::apply_command` 校验 `seq>=1`、`commit_tick>=tick`、Power 经 `resolve_power_op`（含 Drag `to` 越界拒绝、半径≤32、强度≤1000）；`CommandQueue::submit` 去重、未来刻命令留 pending（`BTreeMap`）；`restore_pending` 供读档注入。`pending_powers` 为 `Mutex<Vec<PowerOp>>`，`apply_power` 暂存、tick 阶段 1 消费；无外部输入直接灌满路径。
- **bootstrap（V0-05）**：全部尺寸/范围/间隔由 `BootstrapConfig` 校验；随机仅 `wb_core::stream`；`state_fingerprint` 确定性测试在位（`tests/session_root.rs` 47 项、`tests/bootstrap.rs`）。
- **passgrid 合并**：`wb_world/passgrid.rs` 396 行，`impl PassGrid for WorldMap`；`step` 校验邻接/对角穿角/高差；`revision()` FNV-1a 折叠块修订；无浮点/全局态。
- **perf cache（`8ac356d`）**：`host.rs:302` `TerrainDigestCache` 以 `(width,height,逐块 revision)` 判新鲜；`terrain_digest` 只读热层 12 列；审阅 `chunk.rs` 所有写入口经 `touch()` bump `revision`（`clear_dirty`/`mark_active`/`last_tick` 不变更 revision 也不改热层），缓存失效条件成立；`terrain_digest_cache_hits_are_stable_and_invalidate_on_terrain_write` passed。未发现 stale hash 路径。

### 2.3 `wb_sim::powers`（52 条神力元数据 + 12 handler + runtime/state/undo，约 6,600 行新增）

- 正面：`PowerRuntime` 全整数/确定性哈希（`mix64`），无浮点/墙钟/HashMap 迭代；`gate_check`（未知/禁用/占位/冷却/充能/信仰）与 `limit_check`（`MAX_WEATHER_CELLS=24`、`MAX_HAZARDS=32`、同类上限）在 `resolve_op`/`execute_resolution` 双处执行；`Undo(n)` 校验 `1..=MAX_UNDO_DEPTH(64)`；`Step(n)` 仅 `saturating_add` 计数（无 `for 0..n` 循环）；`radius` 经 `normalized_radius` 限制到元数据 `max_radius`（最大 64，圆 129² 次迭代可控）；`strength≤1000`、`params` 按 `[min,max]` 拒绝（不 clamp）；映射 `params[0]` 的 `count`（如 `spawn_person` max 16、`lightning_storm` max 16）有界；`spawn` 循环 `for _ in 0..count` 受此约束；`spread_fire` 全图扫描仅每 8 tick 且 `now>prev` 触发。
- **缺陷（D-37，P1）**：`shape.rs:102-111` `Aim::Drag{to}` 且 `radius>0` 时矩形 `x0..=x1 × y0..=y1` 直接用未经校验的 `to.x/to.y`（`u16` 最大 65535）作为循环上界，`push` 虽过滤越界但循环体先执行；`handlers.rs` 各 `resolve` 只调用 `check_center(op.center)`，不校验 `aim`；`runtime.rs:resolve_op/preview_op/apply_op/apply_command` 均不经 `session::host::resolve_power_op`。实测 `PowerRuntime::new(32,32,1)` + `raise` center=(0,0) radius=1 Drag to=(65535,65535) 在 `resolve_op` 中 >4 s 未返回（挂起）；`SimSession::apply_command` 同参数 0 ms 返回 `PowerRefused(OutOfBounds)`。当前 main 中 `PowerRuntime` 仅被 `wb_headless/tests/powers_world_hash.rs` 等测试使用，**宿主/场景路径尚未直接接线**（在飞 `v0-T6a-powerruntime-borrow`、`v0-14-input-script` 将接线），因此现网可玩路径暂不可达，但属公开生产 API 的确定挂起面，必须在接线前修（在 `shape_cells` 循环前按 `width/height` 裁剪 `to`，或与 `resolve_power_op` 同口径返回 `OutOfBounds`，并补 `to=(65535,65535)` 回归）。

### 2.4 `wb_sim::fauna` 与 `wb_sim::chronicle`（V0-06 / V0-17，约 6,900 行新增）

- `fauna/state.rs`：默认 `max_fauna=2048`、`species_cap=512`、`max_pending_events=65536`（事件队列满丢弃并计数，不无界增长）；`id_to_slot` 按内部 `next_id` 递增 `resize`，`next_id` 起点 1、`saturating_add`，无外部可控初值；`spatial` 桶按 16×16 格；`spawn` 校验坐标/物种/容量；`step` 受 `max_entries_per_tick` 分片。**缺陷（D-42，P2）**：`FaunaState::new(seed, width: u16, height: u16, ...)` 公开构造无尺寸上限，`SpatialIndex::new` 分配 `ceil(w/16)*ceil(h/16)` 个 `Vec`（`u16::MAX` → 16,777,216 个 `Vec`，数百 MB 级）；`FaunaConfig.max_fauna/species_cap` 亦无上界校验。建议与 `WorldMap` 同限（≤4096）或提供 checked 构造。
- `fauna/system.rs` / `v005.rs`：`FaunaSystem`（阶段 7 `Cycle`/order 40）默认不注册；`snapshot_entities` 用 `max_hp.max(1)` 防除零；`spawn_v005_animals` 返回逐条 `Result` 不 panic。`habitat.rs` 的 `SimpleHabitat`/`WorldPassGrid` 越界返回 `None/0`，`set_cost` clamp 到 `MIN_TERRAIN_COST..=255`。正面。
- `chronicle`：模板解析返回 `TemplateError`（无 unwrap）；`MAX_ROW_TEXT_CHARS=160`、`MAX_ACTORS/MAX_ARGS` 截断；`SimChronicle` 增量 ingest（`chronicle/recorder.rs` 按 tick 游标，不重复、不整表重扫）；`ingest_story` 派生数据不入哈希/存档（`host.rs:414` 注释与重放后重建逻辑一致）。`StoryState.log` 长期增长属设计（历史账本），无上限提示（V1 可加压缩/分段，非 V0 阻断）。

### 2.5 `wb_save`（V0-03 session_io / T1 seg / terrain 18D / fuzz_style）

- **`wb_api::save::seg`（3,484 行）**：段 5/6/7/8/11/14/16/18C/18D 单源；`SegReader::read_bytes` 用 `checked_add`；`read_varint` 拒绝 >10 字节/溢出/非规范（`index>0 && byte==0`）；所有列表解码均先校验声明条数上限（`MAX_PERSONS=1M`、`MAX_KIN_EDGES=4M`、`MAX_JOBS=1M`、`MAX_WORLD_RECORDS=1M`、`MAX_EVENTS=4M`）且 `needed = count.saturating_mul(record_bytes) > remaining` 即 `DecodeLimit`，之后才 `Vec::with_capacity(count)`；`read_subzones`/`decode_sub_blocks` 逐条 `read_bytes(len)` 后 `to_vec`，重复 tag 拒绝；`GenMeta::decode` 的 `extra_len` 先对 `remaining` 校验。审阅结论：**边界处理完整，未发现放大/越界**。
- **`wb_save::session_io` + `store.rs`（1,616 行）**：
  - `WbsvCodec::decode_detailed` 先 `SaveReader::open`（容器 magic/TOC/段哈希/file_hash），再整段 TLV；`scan_section18`/`decode_18d_ext`（`meta_len > remaining` 拒绝）边界完整；`grid_from_terrain_plane` 校验尺寸与长度；`SessionState::from_loaded` 全部 `Result`。
  - `FsSaveStore`：槽位名 1–64 字节 ASCII 字母数字/`_`/`-`，拒 `.`/`..`/分隔符/Windows 保留设备名（含 `CONIN$`/`CONOUT$`/`COM0`/`LPT0`），`slot_path` root.join 前先校验；写路径 `atomic_write` 同目录 `.tmp-<pid>-<counter>` + `write_all` + `sync_all` + `rename`，失败清理 temp；无目录穿越。
  - **缺陷（D-39，P2）**：`FsSaveStore::load`（`store.rs:314`）、`list`（`:343`）、`info`（`:384`）均 `fs::read` 整读且无大小预检；`list()` 对目录中每个 `*.wbsv` 逐个整读并 `peek_detailed`，超大/大量文件可造成内存峰值；`validate_slot` 不限制文件大小。对比 `wb_headless::load_session_file` 已有 `MAX_SAVE_FILE_BYTES=300 MiB`，store 层应复用同一上限（`list` 可只读头部或先 `metadata().len()` 超限则标 `error=Some("E-SAVE-TOO-LARGE")` 不整读）。
  - **缺陷（D-40，P2）**：`state.rs:177-180` `SessionState::new(seed, size, persons)` 是 `pub`（`wb_save::session_io` 导出）且 `WorldMap::new(size,size).expect(...)`（文档 `# Panics`），并且 `:196` `Vec::with_capacity(persons)` 对 `persons: usize` 无上界（`usize::MAX` → capacity overflow abort）；该 API 仅夹具/基准使用，建议 `#[cfg(any(test, feature = "testkit"))]` 或改 `Result` + `persons` 上限。
- **terrain**：`decode_18a` 在 `WorldMap::new` 前新增 `min_payload = chunk_count * TERRAIN_PLANES * 3` 下界（HB-043/D-10）；`decode_18d_ext` 兼容旧 8 B 档并校验 `meta_len ≤ remaining`。
- **fuzz_style（`hardening-s-batch-1`）**：覆盖容器头/TOC/meta/段 7/14/18（18A/18B/18D）/NWRP 回放/旧档迁移的固定 xorshift 变异+截断，`1 passed / 12.57 s`，无 panic。

### 2.6 `wb_world`（ecol / passgrid / hash cache / gen 变更）

- `ecol/`（4,242 行生产：species/fauna/npp/evo）：全整数 Q10/Q12/Q8；无浮点/墙钟/HashMap/rand（随机仅 `wb_core::stream(SystemId::{ECOLOGY,GRAZE,MIGRATION,EVO})`）；`pop`/`veg`/`recover_pending` 等侧表在构造时按 `n_regions*spp_cap`、`width*height` 预分配（`width/height` 来自 `WorldMap` ≤4096，`n_sp` 受 `spp_cap` 常量上限）；`recover(quarters)` 校验 `1..=RECOVER_MAX_QUARTERS(20)`；`EcoBudget` 切片游标防单 tick 尖峰；`EcoLayer::ensure_block` 去 `unreachable!` 改 `get_or_insert_with`；`block_slices*` 越界返回 `None`。`fauna.rs` 索引 `base + s` 由循环 `0..n_sp` 与 `n_regions` 维度约束；审阅未见越界点。正面。
- `passgrid.rs` / `wb_core::sys` 兼容别名 / `biome` 单源 / `terrain::FieldLayer` 改名：纯确定性映射，测试覆盖（`arch_passgrid_cell.rs`、`passgrid.rs` 内 5 项）。
- `gen/biomes.rs` 改为 `pub use wb_core::biome`；`Q12` 改 `from_bits/to_bits`；`replay.rs` 时间常量改 `TimeConsts` 单源；无行为漂移（金值测试 passed）。

### 2.7 `wb_data` 与内容包（V0-04 / lang / content-alignment）

- `source.rs`：`DirContentSource` 复用 `load::read_dir`（深度≤8/文件≤4096/单文件≤8 MiB/不跟随符号链接，`E-IO` 诊断）；`classify_content_path` 拒绝 `..`/绝对/含 `:`；`EmbeddedContentSource`/`MockContentSource` 纯内存；`normalize_content_path` 统一 `\`→`/`。`load.rs` 根级 `biomes/powers/goods/recipes.ron` 映射入桶并重排序确定；`lang/**`、`lore/chronicle_templates.ron`、`state_tables/**` 增补；`read_bounded_text` 统一上限。
- `loc.rs`：`parse_loc_file` 走 `ron_options()`（递归 64）+ serde `deny_unknown_fields`；重复 key/空 key 报 `LocParseError`；`placeholders` 字节扫描边界安全（`text[i+1..j]` 仅 ASCII，安全）；`LocBundle` 用 `BTreeMap` 确定序。
- `projection.rs`/`onboarding.rs`/`bundle.rs`/`tables.rs`：只读投影/组装，返回 `Result`/issues；未发现 panic 面或放大点（扫描 0 unwrap/expect/panic）。
- 实测 `wb_data::load_dir` 坏目录（§3.3）：缺失/非目录返回 `Err`；非 UTF-8/9 MiB/深嵌套/垃圾 RON 返回 `Ok(Loaded)` 但 `diags` 含 `E-IO`/`E-SCHEMA-VERSION` 错误（不静默吞错、不 panic）。

### 2.8 `wb_headless`（longrun / sim_save / scenario / real_driver / cli）

- `longrun.rs`（2,062 行）：`parse_longrun_args` 校验 `--ticks ≤ MAX_TICKS(10M)`、`--size ∈ {512,1024}`、`--persons ≤ 4096`、`--threads 1..=256`、`--progress-every ≤ 10M`、`--out validate_safe_path`、`--driver ∈ {auto,toy,real,sim}`、`--style/--content` 校验；`validate_longrun_args` 二次校验；主循环 `catch_unwind(driver.step)` 计数 panic 并 break；`progress_every>0` 才取模（无除零）；`samples` 预分配钳制到 `min(ticks, 1<<20)`。**缺陷（D-41，P2）**：`samples: Vec<u64>` 每 tick push（10M ticks→80 MB）与 `progress: Vec<ProgressSample>` 每 `progress_every` push（`--ticks 10000000 --progress-every 1` → ~10M 条 ≈ 400 MB+ 并打印 10M 行 stderr）；建议流式分位数/直方图（已有 `HISTOGRAM_BOUNDS_MS`）替代全量 `samples`，并对 `progress` 设上限（如 ≤10,000 条二次抽样）。
- `sim_save.rs`：`load_session_file` 先 `metadata().len() ≤ 300 MiB`；`load_session_bytes` 重放前用 `state_payload_meta` 校验 `target_tick == saved_meta.tick`、`log_len ≤ saved_meta.seq`；`save_session_bytes` 走 `SaveBuilder`。
- `real_driver.rs`：r2 的 3 处生产 expect 已消（扫描 0）；参数映射 clamp（persons、x/y、radius≤32、strength≤1000）；`parse_style` 未知回退；init 失败返回错误不 panic。
- `cli.rs`/`runner.rs`：`MAX_THREADS=256`/`MAX_BATCH=1024`/`MAX_INPUT_BYTES=16 MiB`；`--out` 经 `validate_safe_path`（禁 `..`/`.`/根）；实测全部越界参数 rc=1（§3.1）。`toy.rs` 场景 Save 命令仅记录事件、不做文件 I/O（`traversal.ron` 的 `../evil.save` 未落盘，输出只在 `--out` 目录），建议入口对 `Save` 路径同样拒绝以保持语义一致（低危，记 D-45）。

### 2.9 `wb_app`（first-screen / V0-12 HUD / V0-10b assets-bind / fonts / i18n / audio）

- 新增 16,713 生产行（渲染/UI 层，含大量 f32 几何/绘制），生产 `expect` 5 处（守卫见 D-40）、`unwrap` 0、`panic` 0、`unsafe` 0；`std_time` 18 处仅 UI 时钟/遥测（`TickClock` 用 `MAX_CATCHUP_TICKS=4` 防雪崩）；`first_atlas` 程序化图集 + `assets/fonts` 检测（`WB_FONT_DIR`/cwd/manifest dir，仅 `is_file()` 检查，不读入坏数据）；i18n 全局语言 `AtomicU8`（`cfg(test)` 用 thread-local 规避跨测试竞态，`a4a75f9`/`feae086` 已修）；`app_shell::tick_loading` 以 `loading.take().expect("checked Some")`（前有 `let Some(job)=self.loading.as_mut() else return false;` 守卫）。
- **缺陷（D-36，P1）**：读档路径 `LoadJob::restore_from_bytes`（`session/mod.rs:301-330`）用存档头 `snap.world.tick` 直接作为 `RestorePlan.tick`，`LoadJob` 不校验上界；`GameSession::finish_restore`（`:1002-1023`）在 `for _ in 0..plan.tick { session.step_tick(); }` 中重放后才校验 `state_hash/entities`；`app_shell::tick_loading`（`:466-473`）在 UI 帧同步调用 `finish_restore`。实测：构造合法 WBSV（`SaveBuilder`，`meta.tick=1_000_000_000_000`，`meta_json=AppSaveMeta{...}`，64² 世界，`content_hash` 与重新生成一致），`LoadJob::restore_from_bytes` **接受**并给出 `restore.tick = Some(1_000_000_000_000)`；`GameSession::restore_from_bytes` 在 4,000 ms 后仍运行（挂起）。对比 `wb_headless::load_session_file` 已有 300 MiB 文件预检与 `SimSession` 的 `MAX_RESTORE_TICKS`，wb_app 读档路径**未继承任何 tick/文件上限**。修复：`LoadJob::restore_from_bytes` 校验 `snap.world.tick ≤ MAX_APP_RESTORE_TICKS`（并建议与 `AppSaveMeta.tick` 一致）、`restore_from_file` 前置 `metadata().len() ≤ MAX_SAVE_FILE_BYTES`、重放循环加预算/分帧或取消点；补回归测试。
- **缺陷（D-39，P2，同节）**：`app_shell::read_save_meta`（`:63-100`，启动/打开面板/F5 都调用，整读 `std::fs::read(path)`）、`LoadJob::restore_from_file`（`:335`）、`GameSession::restore_from_file`（`:996`）、`GameSession::load_from`（`:1046`）均无大小预检。
- `audio/mod.rs` 为 `NullAudioBackend`（无 I/O）；`metrics.rs` 写 JSON 到 `--out` 目录；`headless.rs` 截图落盘用 `create_dir_all`/`write` 并 `map_err`。无 panic 面。

### 2.10 `wb_narrative` / `wb_mod` / `wb_net` / `wb_api`

- `wb_narrative`：`parse_json` 输入 1 MiB 上限、字符串 256 KiB 上限、`decode_utf8_at` 有界解码（≤4 字节）、ASCII 快路径；`parse_hex4` 用 `get(pos..pos+4)` 防越界；`parse_object` 用 `BTreeMap`；深度上限 `MAX_DEPTH` 保留。正面。
- `wb_mod`：`overlay.rs` 新增 `loc` 解析/校验（`validate_tables`）；`apply_simple` 的 `When => unreachable!` 改 `Err(E_PATCH_OP)`（D-29 改善）；`register_base_content` 去不必要的 `#[allow(too_many_arguments)]`（改为 `reason=` 规范化进行中）。D-30 仍未修。
- `wb_net`：`Writer/Reader` 改名 `NetWriter/NetReader` 消除与 `wb_save` 同名类型；逻辑未变（既有逐截断/翻位测试仍在）；`HashCadence` 统一使用 `wb_api`。
- `wb_api`：`save/seg.rs` 见 2.5；`power.rs`/`command.rs`/`content.rs` 以 trait/数据为主（生产 0 unwrap/expect/panic）；`ids.rs:187-193` `Cell::at` 仍为截断转换（文档化调用方负责范围校验），见 D-44。

### 2.11 确定性风险汇总（新代码）

| 风险类 | 审查结论 |
|---|---|
| 墙钟进裁决/哈希 | 主库无：`wb_world::gen::progress` 仅预算/遥测；`wb_path::queue.rs:713` 仅 `respect_wall_budget` 守卫模式；`wb_sim::session/powers/ecol/fauna` 无 `Instant`；`wb_headless` 报告时间戳/`elapsed` 不入哈希；`wb_app` 墙钟仅 UI 计时。通过（`StepReport`/`ChunkOutcome` 派生等值隐患仍在 D-31） |
| HashMap 迭代序 | 生产仅 `wb_render::atlas`（6+2），全部 `get/contains/entry/insert` 查找或本地 `present` 成员判断；有序语义用 `BTreeMap`（`SpriteRegistry.species_frames`、`IconRegistry.icons`、`Chronicle`、`CommandQueue`、`PairCache` 等）。通过 |
| 浮点 | `wb_core/wb_api/wb_data/wb_path/wb_world(ecol/passgrid/hash)/wb_sim(除 2 处既有)/wb_save` 无新浮点；`wb_world::gen` 既有 f64 噪声/气候保持原金值（`gen_golden` passed）；`wb_headless`/`wb_app` 浮点仅指标/UI。通过 |
| 线程/RNG/环境 | 生产无 `std::thread::spawn`/`rand::`；`wb_data::index::pair_cache` 单锁（r1 D-02 已修）；`wb_sim::session::{pending_powers,view_state,terrain_cache}` 均 `Mutex` + `unwrap_or_else(into_inner)` 中毒恢复；`std::env` 仅 CLI 参数/字体路径/元数据；`wb_headless::report` `available_parallelism` 仅写报告。通过 |
| 缓存失效 | `TerrainDigestCache` 按块 revision（见 2.2）；`wb_path`/`FlowBuilder` 缓存由修订号驱动；`wb_render` 纹理/缩略图缓存按 `SceneKey`（center/zoom/tick/entities 数/stepped）；无 stale 引入哈希的路径。通过 |
| 外部输入解析 | 新/改解析器（WSIM、WBSV、seg、18A/18B/18D、scenario、narrative JSON、loc RON、content RON、mod RON）全部有界/返回 Result；探针 0 panic。通过（D-37 的 PowerOp 形状参数是唯一入口遗漏） |

### 2.12 错误处理与静默丢错

- 正面：`wb_data` `SourceSet.io_errors` → `E-IO` 诊断（r2 D-03）；`wb_save` 解码全 Result；`Longrun` 捕获 panic 计数并标记 `last_error`；`SimSession` `stats.system_errors`/`edit_errors` 饱和计数；`FsSaveStore::list` 对损坏档标 `error=Some(code)` 不中断。
- 仍在：`wb_world/src/elem/step.rs` 18 处 `let _ =`（r2 D-17）；`wb_app/src/main.rs:868/870` `create_dir_all`/`remove_file` 忽略失败；`wb_app/session/mod.rs:924` `let _ = create_dir_all(parent)`（随后 `fs::write` 会报错，可接受）；`longrun` 的 `eprintln!` 进度输出无 I/O 错误处理（可接受）。

---

## 3. 实测抽检与压测（只读；输出到 `E:/rust/patrol-d-tools-r3/out/`）

> 说明：以下耗时含 Windows 进程启动与杀软扫描抖动（同参数多次可差 ~1 s）；用于判定“线性/拒绝/挂起”，不作性能基准。探针可执行文件 `E:/rust/target-patrol-d3/debug/patrol_probe_r3.exe`（针对 `f67303a` 路径依赖编译）。

### 3.1 CLI 入口（`wb_headless` / `wb_scenario_check`，基于 `f67303a` 源码构建；保存的 `bin/` 为 `9933317` 构建，行为一致）

| # | 输入 | 结果 |
|---|---|---|
| 1 | `scenario --scenario-file deep_20000.ron` / `deep_json.json` | rc=1，`nesting too deep: exceeds maximum depth 64`，1335 ms / —，无栈溢出 |
| 2 | `scenario --scenario-file huge_1m.ron` / `huge_2m.ron` / `huge_4m.ron`（1/2/4 MiB 字符串） | rc=0，2155 / 2227 / 825 ms（旧 1 MiB ≈30 s；线性化确认） |
| 3 | `scenario --scenario-file huge_field.ron`（17 MiB） | rc=1，`is 17825824 bytes, exceeds maximum 16777216`，838 ms |
| 4 | `nonutf8` / `unknown_field` / `bad_ckpt` / `ckpt_over` / `huge_ticks` / `neg_ticks` / `empty` / `garbage` | 全部 rc=1，错误信息明确，无 panic |
| 5 | `traversal.ron`（ScenarioFile 内 `Save{path:"../evil.save"}`） | rc=0；**未**在输出目录外写出 `evil.save`（toy runner 不执行文件 I/O；仅事件日志记录该命令）→ D-45 低危 |
| 6 | `scenario --threads 4294967295`、`--batch 4294967295`、`--ticks 10000001`、`--size 100`、`--driver bogus`、`--content C9` | 全部 rc=1（usage） |
| 7 | `wb_scenario_check huge_1m` / `huge_2m` | rc=0，705 / 579 ms（旧 2 MiB >60 s 超时） |
| 8 | `wb_scenario_check huge_field`（17 MiB） | rc=1，`exceeds maximum`，4884 ms（含启动） |
| 9 | `wb_scenario_check --out ../out2`、缺失文件、garbage/empty/nonutf8 | 全部 rc=1，无 panic（`--out` 预校验 6.5 s 含启动抖动） |
| 10 | `longrun --ticks 10000001` / `4294967295`、`--size 2048`、`--persons 4097`、`--threads 0` / `257`、`--progress-every 10000001`、`--out ../lr_escape`、缺 `--out` | 全部 rc=1，诊断明确（`exceeds maximum`/`expected 512 or 1024`/`must be >= 1`/`contains ..`） |
| 11 | `longrun --driver toy --ticks 5 --size 512 --no-gen --out ...` | rc=3（`NOT_ELIGIBLE_TOY_DRIVER`，按设计）；`soak --help` rc=0 |

### 3.2 存档/载荷健壮性（库级探针，`f67303a`）

| # | 输入 | 结果 |
|---|---|---|
| 12 | 64² `SimSession` WSIM v2 载荷（152 B）逐截断 `0..len` | **152/152 拒绝**，0 panic，0 接受 |
| 13 | WSIM 逐字节 XOR 0x5A（跳过 `target_tick` 70..78 共 8 字节，试 144 字节） | 117 拒绝、**27 接受**（偏移 24,25,28,29 = budget/ai_budget 低位仍合法；36 = builtin 标志；86..94 `next_auto_seq`；94..102 `view_seq`；102 speed；103 paused；104..108 step_pending——全部为**非状态/非哈希**字段或恢复时仅作遥测/配置，属设计内可接受），**0 panic** |
| 14 | WSIM `think_period` 变异（`bytes[32..36]=u32::MAX`、`bytes[35]^0x5A`） | `Err(InvalidConfig("think_period must be within 1..=4096"))`，0 ms，无 abort（D-22 关闭） |
| 15 | WSIM `target_tick=1e9` / `u64::MAX` / `10,000,001` | 全部 0 ms `Err("target_tick exceeds MAX_RESTORE_TICKS")`（D-24 关闭） |
| 16 | WSIM `target_tick=2000`（≤上限，期望哈希不匹配） | 85 ms → `Err(restored simulation state hash does not match saved hash)`；按此标定 64² 约 **0.0425 ms/tick**，`MAX_RESTORE_TICKS=10M` ≈ **425 s**（512²/1024² 更高）→ D-38 |
| 17 | 144 B 截断载荷 + `log_len=4,000,000`；`log_len=4,000,001` | 0 ms `Err("unexpected end of payload")`；meta 解析 `Err("command log length out of range")`（D-28 关闭） |
| 18 | WBSV 完整容器（27,859 B，`save_session_bytes`→`load_session_bytes`） | 往返 `Ok(tick=0)`（证明 `ed70654` 后 `state_payload_meta` 与 v2 头对齐） |
| 19 | WBSV 逐截断 `0..len` | **27,859/27,859 拒绝**，0 接受，0 panic（D-11 实测覆盖） |
| 20 | WBSV 逐字节 XOR 0xFF | **27,859/27,859 拒绝**，0 panic；bad magic → `Invalid(BadMagic)`；shrink-1 → `Invalid(FileLenMismatch)` |

### 3.3 库级入口与坏目录

| # | 输入 | 结果 |
|---|---|---|
| 21 | `SimConfig::validate` 极值（think_period=u32::MAX / max+1、budget=1_000_001、ai_budget=0） | 全部 `InvalidConfig`；`SimSession::new(think_period=u32::MAX)` 0 ms Err |
| 22 | `PowerRuntime::resolve_op`（raise，center=(0,0)，radius=1，Drag to=(65535,65535)） | **>4 s 未返回**（`timeout 4` rc=124，D-37 复现）；同参数 `SimSession::apply_command` → 0 ms `Err("power refused: OutOfBounds")` |
| 23 | `wb_narrative::parse_json`：64/256/512/1024 KiB 长字符串、>1 MiB 输入 | 64/256 KiB ok 0 ms；512/1024 KiB `ok=false` 0 ms（字符串 >256 KiB）；>1 MiB `input too large`（D-26 关闭） |
| 24 | `wb_app` 构造 WBSV（64² 生成 + `meta.tick=1_000_000_000_000` + 有效 `AppSaveMeta`） | `LoadJob::restore_from_bytes` **接受**，`restore.tick=Some(1e12)`；`GameSession::restore_from_bytes` **4,000 ms 后仍在运行**（D-36 复现） |
| 25 | `wb_data::load_dir` 坏目录：不存在 / 传文件 / 非 UTF-8 `schema.ron` / 12 层深嵌套 / 9 MiB RON / 垃圾 RON | 不存在/文件 → `Err`；其余 `Ok` 但 `diags` 含错误（非 UTF-8：2 errors 含 `E-IO`，3 ms；深嵌套：1 error，2 ms；9 MiB：2 errors 含 `E-IO` 9437190>8388608，2 ms；垃圾：2 errors `E-SCHEMA-VERSION`，28 ms）；无 panic、无挂起 |

### 3.4 `validate-content`（分支 `feat/i6-headless-validate-content@f0ad109`，未合 main；临时 worktree `_patrol-d3-vc` 构建 `wb_headless` 实测）

| 输入 | 结果 |
|---|---|
| `--dir out/no_such_dir` / `--dir scan.py`（非目录） | rc=1，`content dir ... does not exist or is not a directory` |
| 空目录 | rc=2，`E-REQUIRED registry.ron`（errors=1） |
| 非 UTF-8 `schema.ron` | rc=2，errors=2（含 `E-IO`） |
| 12 层深嵌套 `din.../x.ron` | rc=2，errors=1（深度限制诊诊断，无 panic） |
| 9 MiB `biomes.ron` | rc=2，errors=2（`E-IO` 超 8 MiB） |
| 垃圾 `schema.ron`（`(((((`） | rc=2，errors=2（`E-SCHEMA-VERSION`） |
| `--out ../escape.json` | rc=1（`validate_safe_path` 预校验，未写文件） |
| `--content C9` | rc=1（usage，`expected C0, C1 or C2`） |
| 真实 `content/`（`--content C0 --lint`） | rc=0，~361 ms（JSON 33,384 B，`status=ok`、`data_hash`/`source_hash`/`rule_hash` 齐全） |

结论：分支实现无 panic/挂起/越界；输入输出路径校验完备；未合 main（当前 main 上 `wb_headless validate-content` 为 unknown subcommand，rc=1）→ D-43。合并前需 rebase 到当前 main（分支基于 `a074593`）并跑门禁。

### 3.5 定向回归测试（`f67303a`，`--offline --locked`）

| 命令（worktree `_patrol-d3-head`，`CARGO_TARGET_DIR=E:\rust\target-patrol-d3`） | 结果 |
|---|---|
| `cargo test -p wb_sim --test session_root` | **47 passed; 0 failed; 0 ignored**（2.88 s）——含 `ai_state_clamps_extreme_think_period_*`、`restore_mutated_think_period_returns_err_without_alloc_abort`、`restore_rejects_target_tick_over_max_immediately`、`state_payload_meta_matches_saved_tick_and_log_len`、`terrain_digest_cache_hits_are_stable_and_invalidate_on_terrain_write` 等 |
| `cargo test -p wb_save --test session_roundtrip --test fuzz_style` | **22 passed**（2.10 s）+ **1 passed**（12.57 s） |
| `cargo test -p wb_headless --test patrol_d_r2_cli` | **1 passed**（0.10 s） |
| `cargo test -p wb_world --test gen_golden` | **2 passed; 1 ignored**（3.09 s） |
| `cargo test -p wb_world --lib -- p11_golden_not_regressed t17_unicode_and_overlong_inputs` | **2 passed; 1 ignored**（3.09 s） |
| `cargo test -p wb_headless --test full_stack -- t01_` | **1 passed**（1.09 s） |

**局限**：D 线未重跑全量 `cargo test --workspace`（含 bevy_view）与 clippy/fmt（E 线门禁职责）；本轮仅对 `f67303a` 做定向编译/测试与探针，未覆盖在飞分支（`v0-T2..T7`、`v0-14`、`arch-ai-dsl-unify`、`content-registry-addendum`、`i6-realdriver` 后续等）。

---

## 4. 门禁与复检建议

1. **生产 panic 面 ratchet**：以 `f67303a` 为基线 `unwrap=0 / expect=6 / panic=0 / unreachable=0 / unsafe=0`；CI 增扫描脚本，`expect` 上升即 FAIL；对保留的 6 处补 `// invariant: <守卫表达式>` 注释或在 `cfg(test)`/`testkit` 隔离（D-40）。
2. **统一“恢复/读档预算”门禁**：对 `SimSession::restore_from_bytes`、`wb_headless::load_session_bytes`、`wb_app::LoadJob/GameSession::restore_*` 统一 `MAX_RESTORE_TICKS`（尺寸感知，如 `ticks * cells ≤ C` 或 ≤ 1,000,000）与文件大小预检（300 MiB）；新增跨 crate 测试：构造 `tick=1e12` / `target_tick=10M` 的合法容器，断言 `< 2 s` 返回 `Err`（覆盖 D-36/D-38/D-39）。
3. **PowerOp 形状 fuzz/边界回归**：对 12 个 handler 遍历 `Aim::Drag{to ∈ {(0,0),(65535,65535),(w,h),(w-1,65535)}} × radius ∈ {0,1,max}`，断言 `resolve_op` 返回 `Result` 且单次 `< 100 ms`、`cells` 均在 `width×height` 内（覆盖 D-37）；在 `shape_cells` 内或 `PowerRuntime::resolve_op` 入口复用 `resolve_power_op` 的 `to` 校验。
4. **存档存储上限**：`FsSaveStore::{load,list,info}`、`wb_app::read_save_meta/restore_from_file` 改用 `metadata().len()` 预检（≤300 MiB），`list()` 对超限档仅返回 `SaveSlotInfo{meta:None, error:Some("E-SAVE-TOO-LARGE")}` 不整读（D-39）。
5. **长跑资源上限**：`longrun` 的 `progress` 采样上限（如 10k 条）与 `samples` 流式直方图；`--progress-every 1 --ticks 10000000` 不得超 100 MB 内存（D-41）。
6. **公共构造器边界**：`FaunaState::new`（尺寸≤4096）与 `SessionState::new`（size 合法 + persons≤4096，或迁 testkit）加校验（D-40/D-42）；为 `wb_mod` `parse_manifest/parse_patch_list` 加文本/条目/字符串上限（D-30）。
7. **合并后门禁**：本轮 D-35 再次证明“合并 commit 必须在干净 worktree 上重跑受影响测试”的必要性——建议 merge runner 将 `cargo test -p wb_sim --test session_root`、`wb_save --test session_roundtrip`、`wb_headless --test patrol_d_r2_cli`、`wb_world --test gen_golden`、`wb_headless --test full_stack -- --ignored` 纳入合并后必跑清单（这几项在 `9933317` 上能直接抓出 `state_payload_meta` 偏移回归）。
8. **validate-content 合并**：`feat/i6-headless-validate-content` rebase 到 main、补 `validate-content` CLI 测试/坏目录用例并纳入 `verify.mjs` 的 `validate-content` 阶段（`scripts/verify.mjs:93` 已引用该子命令，合并前该阶段应显式 SKIP/FAIL）。
9. **CI**：保留 `bevy_view` screenshots 步骤；可加 `cargo check -p wb_app --features bevy_view --offline` 快速失败步骤（D-19 已缓解）。

---

## 5. 问题清单（ARCH-20261218-D35…D-45）

### P0（1 项，已闭环；过程回归）

| ID | 问题 | 位置/证据 | 状态/建议 |
|---|---|---|---|
| **ARCH-20261218-D35** | **合并 `9933317`（fix/patrol-d-r2）后 `state_payload_meta` 仍按 v1 偏移解析 v2 载荷**（缺 `mode`/`content_hash`/`view_seq`/`speed`/`paused`/`step_pending` 字段），测试偏移仍用 `bytes[37..45]`（target_tick）/`bytes[93..97]`（log_len）；导致 `load_session_bytes` 对合法存档 `target_tick mismatch` 拒载、`t0_load_session_bytes_rejects_log_len_exceeding_meta_seq` 等测试红 | 9933317 上静态审阅 + `ed70654` 修复提交（`fix(sim): state_payload_meta reads v2 payload layout + tests offsets`，04:05:58，距 merge 约 22 分钟）；`f67303a` 探针：WSIM 头 v2 偏移 70..78/140..144、`state_payload_meta_matches_saved_tick_and_log_len` passed、WBSV roundtrip Ok | **已闭环（ed70654）**。建议：merge runner 对 wb_sim/wb_save/wb_headless 必跑定向测试；在 `session_root.rs` 增加“`state_payload_meta` 与 `decode_state_payload` 头字段一致”的对照测试防再次漂移 |

### P1（3 项）

| ID | 问题 | 位置/证据 | 影响/修复建议 |
|---|---|---|---|
| **ARCH-20261218-D36** | **`wb_app` 读档路径 `plan.tick` 无上界 → 合法恶意/损坏 WBSV 可致 UI 线程无限重放挂起** | `wb_app/src/session/mod.rs:301-330`（`LoadJob::restore_from_bytes`：`tick: snap.world.tick` 未校验）、`:1002-1023`（`finish_restore`：`for _ in 0..plan.tick { session.step_tick(); }` 在 `state_hash/entities` 校验之前）、`app_shell.rs:466-473`（`tick_loading` 在 UI 帧同步调用 `finish_restore`）。实测（探针 `app-tick`）：`SaveBuilder` 构造 64² WBSV、`meta.tick=1_000_000_000_000` → `LoadJob::restore_from_bytes` 接受且 `restore.tick=Some(1e12)`；`GameSession::restore_from_bytes` 4,000 ms 后仍运行（挂起）。`SimSession` 的 `MAX_RESTORE_TICKS` 未覆盖 app 路径 | 打开分享/损坏的存档即卡死（仅 Ctrl+C/杀进程）。修复：`LoadJob::restore_from_bytes` 校验 `snap.world.tick ≤ MAX_APP_RESTORE_TICKS`（建议 ≤ 1,000,000 或与 `MAX_RESTORE_TICKS` 对齐且尺寸感知）且 `app.tick` 一致；`restore_from_file` 先做文件大小预检（D-39）；重放加分帧/取消/预算；补 `tick=1e12` 返回 Err 的回归测试 |
| **ARCH-20261218-D37** | **powers `shape_cells` Drag 矩形不裁剪 `to` → `PowerRuntime` 挂起（r2 D-27 在 main 上仍成立）** | `crates/wb_sim/src/powers/shape.rs:102-111`（`x0..=x1 × y0..=y1` 由 `to` 决定）；`handlers.rs` 仅 `check_center(center)`；`runtime.rs:resolve_op`/`preview_op`/`apply_op`/`apply_command` 不经 `session::host::resolve_power_op`。实测 `PowerRuntime::new(32,32,1)` + `make_power_op("raise",(0,0))` radius=1 + `Aim::Drag{to:(65535,65535)}` → >4 s 未返回（`timeout 4` rc=124）；同参数 `SimSession::apply_command` → `Err("power refused: OutOfBounds")` 0 ms | 公开生产 API 的确定性 CPU 挂起；当前 main 仅测试/未来接线（`v0-T6a`、`v0-14`）使用 `PowerRuntime`，接线后即达 UI 预览/施放路径。修复：`shape_cells` 前将 `to.x/to.y` 裁剪到 `[0,width-1]`/`[0,height-1]`（或 `check_aim` 返回 `OutOfBounds`，与 `resolve_power_op` 同口径）；补 `to=(65535,65535)` / `to=(w,h)` / 线形 `bresenham` 边界回归测试 |
| **ARCH-20261218-D38** | **`SimSession::restore_from_bytes` 的 `MAX_RESTORE_TICKS=10,000,000` 仍是分钟级 CPU 预算（D-24 残余）** | `wb_sim/src/session/host.rs:89` `MAX_RESTORE_TICKS=10_000_000`、`:1265` `for t in 0..payload.target_tick { step() }`（哈希校验在循环后）；`wb_headless/src/sim_save.rs:104-116` 只校验 `target_tick == saved_meta.tick`（容器头同由攻击者可控，需构造合法 BLAKE3 容器哈希）。实测 64²：2000 tick 85 ms（0.0425 ms/tick）→ 10M ≈ **425 s**；512²/1024² 单 tick 更重（线性以上放大） | 打开精心构造的合法容器可让 `load_session_bytes`/`restore_from_bytes` 卡数分钟至数小时。修复：按世界尺寸收紧上限（如 `min(MAX_RESTORE_TICKS, budget_ms / ms_per_tick_estimate)` 或 `MAX_RESTORE_TICKS=1_000_000`），或恢复循环支持取消/时间预算；并在 `load_session_bytes` 校验 `log_len` 与 `target_tick` 的合理关系（`log_len ≤ target_tick` 等） |

### P2（7 项）

| ID | 问题 | 位置/证据 | 建议 |
|---|---|---|---|
| **ARCH-20261218-D39** | `wb_app` 存档读取与 `FsSaveStore` 整读无大小预检 | `wb_app/src/app_shell.rs:63-100`（`read_save_meta` 启动/面板/F5 每次整读）、`wb_app/src/session/mod.rs:335,996,1046`（`restore_from_file`/`load_from` 整读）；`wb_save/src/session_io/store.rs:314,343,384`（`load`/`list`/`info` 整读，`list` 遍历目录逐档整读）。对比 `wb_headless/src/sim_save.rs:18/185` 已有 300 MiB 预检 | 统一 `MAX_SAVE_FILE_BYTES=300 MiB` 预检；`list` 超限只返回标错槽位不整读；`read_save_meta` 只读头部/`peek` 必要范围 |
| **ARCH-20261218-D40** | 生产 `expect` 6 处（D42 红线计数非零），其中 1 处公开 API 可 panic/巨量分配 | `wb_app/src/app_shell.rs:454`（前有 `let Some(job)=...` 守卫）、`:813`（`click_world` 开头 `session.is_none()` 返回）、`wb_app/src/headless.rs:42`（`session.is_some()` 守卫）、`wb_app/src/main.rs:557,602`（`is_world = ... && session.is_some()` 守卫）——5 处守卫成立但缺 `// invariant:` 注释；`wb_save/src/session_io/state.rs:178` `WorldMap::new(..).expect(...)`（`pub fn SessionState::new`，`# Panics` 文档化，仅夹具/基准调用），且 `:196` `Vec::with_capacity(persons)` 无上限（`usize::MAX` → capacity overflow abort） | 5 处改 `if let Some`/`let Some(..) else` 或补 `// invariant:`；`SessionState::new` 改返回 `Result` 或 `#[cfg(any(test, feature = "testkit"))]`，并对 `persons` 设上限（≤4096） |
| **ARCH-20261218-D41** | `longrun` 采样/进度内存随 ticks 线性增长，参数组合可放大到 ~500 MB | `wb_headless/src/longrun.rs:1262` `samples: Vec<u64>` 每 tick push（10M→80 MB）、`:1269/1310` `progress: Vec<ProgressSample>` 每 `progress_every` push（`--ticks 10000000 --progress-every 1` → ~10M 条 ≈ 400 MB+ 且 10M 行 stderr；两参数各自都 ≤ `MAX_TICKS`，通过校验） | 用既有 `HISTOGRAM_BOUNDS_MS` 做流式直方图/分位数（或对 samples 做蓄水池抽样/固定上限），`progress` 上限 10k 条并自动稀疏化；stderr 打印节流 |
| **ARCH-20261218-D42** | `FaunaState::new` / `SpatialIndex` 公开构造缺尺寸上限；`FaunaConfig` 容量字段无校验 | `wb_sim/src/fauna/state.rs:659` `pub fn new(seed, width: u16, height: u16, ...)`→`:529-544` `SpatialIndex::new` `vec![Vec::new(); cols*rows]`（65535→16.7M 个 Vec）；`FaunaConfig{max_fauna, species_cap, max_entries_per_tick}` 无上界（`state.rs:383-406`）；`max_pending_events` 满则丢（正面） | 与 `WorldMap` 同限（`width/height ≤ 4096` 或返回 `Result`/`InvalidConfig`）；`FaunaConfig` 校验 `max_fauna ≤ 65,536` 等；补边界测试 |
| **ARCH-20261218-D43** | `validate-content` 子命令仍在分支 `feat/i6-headless-validate-content@f0ad109`，未合 main（基于 `a074593`） | `git merge-base f0ad109 main = a074593`；main `f67303a` 上 `CliCommand` 无 `ValidateContent`、`scripts/verify.mjs:93` 已配置 `wb_headless validate-content --content C0 --lint`（合并前依赖 SKIP）；分支静态审计 + 坏目录实测无 panic/挂起（§3.4） | rebase 到 main，合并前跑 fmt/clippy/test 与坏目录用例；把 `validate-content` 纳入 E 线 verify 阶段 |
| **ARCH-20261218-D44** | r2 P2 遗留项未清（部分） | D-11：`wb_save/tests/fuzz_style.rs` 已补（1 passed/12.57 s），容器/WSIM 实测 0 panic，但 `wb_mod`/`wb_data` 仍无 fuzz 式用例；D-14：`#[allow]` 56 处中 **15 处缺 `reason=`**（含 `wb_api/sim.rs:200`、`wb_sim/session/host.rs:1603`、`wb_render/atlas/json.rs:31` 等），无 `clippy.toml disallowed-methods`；D-15：`wb_api/src/ids.rs:187-193` `Cell::at` 仍 `as u16` 截断（文档化），`wb_world/src/gen/noise.rs:57-70` `bilinear_i16` 仍 `(l-1)` 下溢（`l=0`）且未校验 `grid.len() >= l*l`；D-17：`wb_world/src/elem/step.rs` 18 处 `let _ =`、`wb_app/src/main.rs:868/870`；D-18：`wb_save/src/lib.rs:80 pub mod fixture`、`wb_data/src/lib.rs:64 pub mod generator` 仍在生产（`unix_millis_now` 已被 `longrun.rs:1439` 使用，不再死代码）；D-19：CI `verify: screenshots (bevy_view)` 已编译/运行 wb_app（已缓解，可补快速 `cargo check`）；D-30：`wb_mod` `parse_manifest`/`parse_patch_list` 无大小/条数上限；D-31：`wb_world/gen/progress.rs:542` `StepReport` 仍派生 `PartialEq` 含 `step_elapsed_us/elapsed_us`（同类 `ChunkOutcome`）；D-29：旧 panic 面已清、`wb_mod` unreachable 已改 Err，但 `// invariant:` 未统一 | 按项切 1 个 `hardening` 批次：allow reason 清零+clippy.toml；`Cell::at` 改 `try_from` 或 `Cell::new`；`bilinear_i16` 校验 `l≥1 && grid.len()≥l*l`；`let _ =` 处理/`debug_assert`；`fixture/generator` 加 `#[cfg(any(test, feature = "testkit"))]`；`wb_mod` 上限；`StepReport` 手写 `PartialEq` 忽略遥测；`wb_mod`/`wb_data` fuzz 用例 |
| **ARCH-20261218-D45** | 低危语义一致性：toy runner 对 `Save{path}` 命令不拒绝路径穿越（无 I/O 但语义不一致） | `scenario_file.rs` 解析 `Save` 命令 `params.path` 无校验；`traversal.ron` rc=0 且 trace 记录 `path=../evil.save`；toy 驱动不落盘（实测无 `evil.save` 生成），`wb_app` 的保存走独立 `save_to`（`saves/slot1.wbsv`） | 在 CLI/场景 runner 入口对 `Save` 的 `path` 复用 `validate_safe_path` 并记 `Refused` 事件（或明确文档化“toy 驱动忽略文件命令”） |

---

## 6. Top 5（建议主进程派发顺序）

1. **D-36**：`wb_app` 读档 tick 上界 + 文件预检 + 分帧/预算（实测挂起，用户可见；影响首屏/读档核心路径）。
2. **D-37**：`powers::shape::shape_cells` Drag `to` 裁剪/校验 + `PowerRuntime` 回归测试（`v0-T6a`/`v0-14` 接线前必须修）。
3. **D-38**：`SimSession::restore_from_bytes` 尺寸感知 tick 预算/取消 + `load_session_bytes` 关系校验（残余 DoS 面，与 D-36 同批修最省）。
4. **D-39 + D-40**：`wb_app`/`FsSaveStore` 统一 300 MiB 预检；生产 expect 6 处清零/invariant 化 + `SessionState::new` 加限（红线计数回 0）。
5. **D-43 + D-41**：`validate-content` rebase/合并并纳入 verify 门禁；`longrun` 采样/进度上限（V0-18 长跑门持续使用）。

---

## 7. 复检指标表（r2 → r3）

| 指标 | r2 快照 `9a12f0e` | r2 修复后 `9933317` | r3 `f67303a` | 目标 |
|---|---|---|---|---|
| 生产 `unwrap()` / 真实 `expect(` / `panic!` / `unreachable!` | 0 / 4 / 2 / 5 | 0 / 0 / 0 / 0 | **0 / 6 / 0 / 0** | unwrap/panic/unreachable=0；expect 全部带守卫+`// invariant:` 或清零（D-40） |
| `unsafe` 词元 / `#[forbid(unsafe_code)]` 覆盖 | 0 / 13 crate+bin | 0 / 全 | **0 / 13 lib + 3 bin 全** | 保持 |
| `SimConfig::validate` 极值 | think_period=1.5e9 → 36 GB abort | 已修 | **InvalidConfig，0 ms** | 保持 |
| `restore_from_bytes` `target_tick=1e9/`u64::MAX`/10M+1` | 超时挂起 | 立即 Err | **0 ms Err**（但 10M 预算 ≈425 s@64²，D-38） | 立即 Err 且上限尺寸感知 |
| 1 MiB / 2 MiB / 4 MiB 场景字符串 | 30.8 s / >60 s / — | 已修 | **2.16 s / 2.23 s / 0.83 s**（含启动；线性） | < 200 ms 级（解析本体已毫秒级） |
| `wb_scenario_check` 2 MiB / 17 MiB | >60 s 超时 / 无上限 | 已修 | **0.58 s rc=0 / rc=1 拒绝** | 保持 |
| `parse_json` 512 KiB 字符串 / >1 MiB 输入 | 13.2 s / 无上限 | 已修 | **0 ms 拒绝（>256 KiB）/ `input too large`** | 保持 |
| WBSV 容器 逐截断 / 逐字节翻转 | 27,812/27,812 拒绝，0 panic | 保持 | **27,859/27,859 拒绝；XOR 0xFF 27,859/27,859 拒绝；0 panic** | 保持并仓内 fuzz 化（`fuzz_style.rs` 已增） |
| WSIM 逐截断 / 单字节变异（跳过 target_tick） | 105/105 拒绝；think_period abort | 已修 | **152/152 拒绝；144 试：117 拒/27 接受（非状态字段）/0 panic** | 接受集仅限非哈希字段（已符合） |
| `PowerRuntime` Drag `to=(65535,65535)` | 未测（分支代码 4.29e9 循环） | 不适用 main（分支） | **>4 s 挂起（D-37）**；`SimSession` 路径 0 ms OutOfBounds | 裁剪/拒绝并补测试 |
| `wb_app` 读档 `world.tick=1e12` | —（新代码） | — | **LoadJob 接受；GameSession 4 s+ 未返回（D-36）** | `< 2 s` 返回 `Err` |
| `validate-content` 坏目录（分支） | 未合 | 未合 | **rc=1/2 诊断齐全，无 panic/挂起** | rebase 合 main 并入 verify |
| 定向回归（`f67303a`） | — | — | **76 passed / 0 failed / 2 ignored**（7 目标） | 全量 workspace 由 E 线维持绿 |
| Terrain digest 缓存 | — | — | 审阅通过 + `terrain_digest_cache_*` passed | 保持 |
| 确定性（HashMap/墙钟/RNG/线程） | 仅 wb_render 查找 | 保持 | **仅 wb_render 查找；主库 0 墙钟/0 RNG/0 spawn** | 保持 |

---

## 8. 证据、清理与局限

- **工具/证据**：`E:/rust/patrol-d-tools-r3/`：`scan.py` / `scan.json` / `scan_summary_f67303a.txt`（生产 panic 面扫描）；`probe/`（`patrol_probe_r3` 源码与 `Cargo.toml`，依赖 `_patrol-d3-head` 路径）；`bin/wb_headless.exe`、`bin/wb_scenario_check.exe`（`9933317` 构建，用于 CLI 入口探针）；`build_headless*.log`、`probe_build*.log`、`test_*.log`；`out/`（探针输出、YAML/JSON 报告、临时目录 `tmp_dirbad/`、`emptydir/`）。
- **临时 worktree**：`game-worktrees/_patrol-d3-head`（`f67303a` detached，含 CRLF-only 文档差异）与 `game-worktrees/_patrol-d3-vc`（`f0ad109` detached）已在结束后 `git worktree remove --force` 清理；`E:/rust/target-patrol-d3` 保留为可再生成缓存（约 2–3 GB，探针/测试产物；如磁盘紧张可删）。
- **未改动**：`E:/新worldbox项目调查/game` main、工作树、分支、`.git/config`、`.secrets/`、`repos/`；仅新增本报告、`-SUMMARY.md` 并在 `synthesis/blueprint/INBOX.md` 追加 1 条；未 commit/push。
- **局限**：① 全量 workspace 测试/clippy/fmt 未由 D 线重跑（E 线职责；本轮全量编译遭遇 E 盘瞬时写满致 rustc `STATUS_STACK_BUFFER_OVERRUN`，为环境因素）；② 在飞分支（`v0-T2/T3/T4/T5/T6a/T7`、`v0-14`、`arch-ai-dsl-unify`、`content-registry-addendum`、`i6-audio-kira`、`i6-evo-observatory-p0`、`i6-perf-regress`、`i3-m5-custody-jobs-build`、`i0-verify-entry` 等）未纳入本轮静态全审（仅 `validate-content` 分支实测）；③ 大尺寸（1024²/2048²/4096²）的 `longrun`/`restore` 耗时按 64² 标定外推，未直接实测；④ `wb_render`/`wb_app` 渲染层浮点与 UI 布局的正确性不在 D 线范围（仅稳定性/健壮性/panic 面）。
