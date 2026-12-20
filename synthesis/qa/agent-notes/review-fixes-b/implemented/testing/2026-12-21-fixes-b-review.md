# Agent Note: 四分支独立审校（fix/life-births@bd99430 / fix/life-names@010f34b / feat/cjk-font-render@1a2396f / feat/daynight-tint@fb74a48）

Status: implemented

## Problem

V0 垂直切片冲刺（D40/D43）里四个并行分支待合 main，各自触及不同风险面：A `fix/life-births` 改 `wb_sim::life` 与 `session::{bootstrap,systems,tick}`（人口平衡、事件桥），要与 main 上 T2 真段存档、T4 `ChronicleBridge` 交互；B `fix/life-names` 改 `Person`/`Roster`/`SimView`（确定性姓名），要与 T2 穷举 codec、T5 `EntityExtView` 交互；C `feat/cjk-font-render` 自研 3,000 行纯 Rust 字体解析/光栅器并接 `--lang zh`；D `feat/daynight-tint` 改 `wb_app` 场景/光栅/主循环并动 `wb_sim::wx`。需要回答：分支自身是否正确/确定/无 panic/有测试，以及**合到当前 main 后**会不会编译失败、测试失败或双写。

## Decision

审校结论（报告 `synthesis/qa/impl-review-<name>-2026-12-21.md` 与 `-SUMMARY.md`）：四支均**有条件通过**，A 7.5（P0=1/P1=2/P2=4）、B 8.0（P0=0/P1=2/P2=5）、C 8.5（P0=0/P1=2/P2=5）、D 7.5（P0=0/P1=2/P2=5）。合并前必改项：

- **A P0-1（与 main T4 双写）**：main 自 `db43093` 起 `sync_chronicle_producers → ChronicleBridge::sync_life` 已把 `LifeState.events` 入 `StoryState.log`；本分支 `bridge_life_events_to_story` 用独立游标 `LifeSystem.bridged_seq` 再写一遍，且 T2 真段恢复 `LifeSystem::from_state` 把游标置 0 → 恢复后首次 `step` 重写存档前全部 events。试合并 main `ecfd0ba` 实测 `chronicle_session::restore_from_loaded_reseeds_bridge_and_does_not_duplicate_ledger` 失败（10 vs 8）；删掉桥调用后 `chronicle_session` 14 passed、`life_population` 6 passed。**合并时删除 `bridge_life_events_to_story`/`history_event_from_life`/`bridged_seq*`，由 T4 独占；保留觅食/长辈/推定孕期/夹具户。**
- **A P1-1 / B P1-1（merge-tree 不可见的穷举 codec）**：T2 新增的 `life/codec.rs` 里 `LifeConfig::dec` 缺 A 新增的 `forage_period`/`enable_forage`；`Person::dec` 缺 B 的 `name`、`Roster::dec` 缺 `name_seed` → 文本无冲突但合并后 E0063。实测补丁：A 在 `Enc/Dec` 各补 2 行（位置同 `hash_config`）；B 在 `Roster::dec` 置 `name_seed: WorldSeed(0)`、新增 `pub(crate) fn rebind_names(&mut self, seed)` 重算全部槽位姓名、`LifeState::dec` 解码后调用（推荐；`Person::dec` 只放占位派生）。补后试合并测试通过。
- **B P1-2**：app-three/T8d 切 `SimSession` 后，`wb_app` 观察器 `obs.name` 须从 `GameSession.life.roster` 直读改走 `EntityExtView.name_key → WorldView::resolve_name`。
- **C P1-1/P1-2**：对 `feat/v0-app-three` 仅 `lib.rs` `AppConfig` 冲突（`lang` vs `script_log`/`shot_set` 并集）；英文布局度量从 7 px 行高改 12 px 行高 + 比例前进宽度，既有 `tests/screenshots/*.json` golden 未重录，合并后须重录并复跑 `verify_v0`。
- **D P1-1/P1-2**：对 `feat/v0-app-three` 冲突 3 文件（`app_shell.rs`/`lib.rs`/`scene.rs`）且是语义移植（app-three 把 `build_world_scene`/`render_world_rt` 改为 `&dyn WorldArt` + `frame_uv/anchor_offset`，D 的 `build_world_scene_with_weather`/`lighting_for`/`apply_scene_lighting`/`apply_rain_overlay` 须在新签名上重套）；Bevy 可玩路径 `sprite_light` 只乘 `ambient+sun`、无 `weather_tint`/`season_tint`/雨丝（雨视觉只在 CPU/headless 光栅），`set_rain` 无调用方——D40 可玩闭环缺口。
- **合并矩阵（main `ecfd0ba`）**：A 冲突 `session/systems.rs`（`use` 段并集）；B 冲突 `content/manifest.ron`、`session/host.rs`、`session/systems.rs`、`session/view_source.rs`（并集 + `build_manifest.mjs` 重生成）；C 零冲突；D 零冲突。对 `feat/v0-app-three`：A/B 零冲突、C `lib.rs`、D 3 文件。

## Testing

- A：`wb_sim --lib` 411 passed/5 ignored；`life_population` 6、`bootstrap` 24、`session_root` 47、`behaviors` 38 passed。试合并 main：补 codec 后 `life_population` 6 passed、`chronicle_session` 13/1 FAILED；删桥后 14 passed + 6 passed。
- B：`wb_sim --lib life::names` 10 passed；`behaviors` 38、`bootstrap` 24、`session_root` 47、`chronicle_feed` 25、`content_bundle` 26 passed；`clippy -D warnings` 0 warning；试合并 main + 补丁后 `life::names` 10、`behaviors` 38、`bootstrap` 24、`content_bundle` 26 passed。
- C：`wb_app --no-default-features` 全测 `1a2396f` 78 lib + 7 `cjk_font` + 1 `save_roundtrip` passed（`2fc8d2f` 77+7+1）；`clippy -D warnings` exit 0。
- D：`wb_render lighting` 14 passed；`wb_sim --lib t0_wx_rain` 1 passed；`wb_app daynight` 7 passed；`wb_app` 全量 81 + 1 passed；`cargo check -p wb_app --features bevy_view --all-targets` exit 0。中间态 `1a04ad7` 实测 `wb_sim` E0063（`wx/codec.rs` 缺 `fire_extinguished`），`1dc57aa` 已修（`Dec` 置 0）。
- main 基线：`ecfd0ba` 上 `chronicle_session` 14 passed；`fe52f15` 上 `save_v0_roundtrip` 12 passed、`session_root` 47 passed（`01bda43` 上 `save_v0_roundtrip` 11/1 fail 是 main 自身 16E decode 缺臂，已被 `3932014` 修，不归任何分支）。

## Alternatives considered

### 只看分支自身树、不试合并到 main

分支树上四支都能全绿（A 411、B 10+、C 78+7+1、D 81+7+14+1），仅看分支树会给出「全部可直接合」的结论。但本审校最重的两个发现——A 与 T4 双写导致 `chronicle_session` 失败、A/B 的 `life/codec.rs` 穷举字面量 E0063——**只存在于合并后的树上**（`merge-tree` 只报文本冲突）。因此对 A/B 在临时 worktree 里实际 `git merge --no-commit` 到 main、解冲突、编译、跑相关集成测试；C/D 因 `merge-tree` 对 main 零冲突且不改 `wb_sim` 核心结构，只做 `merge-tree` 判定与分支树测试。

### 把 A 的事件桥双写降为 P1、由合并执行者「合完再看」

`life_population` 在试合并树上（补 codec 后）仍 6/6 通过，因为 T4 桥同 tick 也会入账，测试断言 `Birth/Death in log > 0` 被双写满足。但 `chronicle_session` 的恢复不重复入账测试失败说明双写是真实语义破坏（账本重复事实、`world_hash` events 子区变化），且 T4 已是 main 现行生产者，保留本桥等于在 main 上长期双写；按 P0 处理并要求合并时删除，比「合完再看」明确。

### 把 C 的自研字体解析器（无第三方依赖）视为「过度工程」要求改 fontdue

依赖门禁 `check_deps_gate.sh` / `ALLOWED_THIRD_PARTY` 未授予任何字体 crate（D49 刚收紧默认空闭包），`wb_app` 默认 feature 为空、CPU 离屏路径不经 Bevy；自研方案零依赖、零 unsafe、边界检查完整、测试覆盖回退链/确定性/i18n 全量，符合 D46 与门禁。故不要求替换，只在报告里记上限（CFF 用 f32、子集解析器、13/16 px 未接）。

### 把 D 的 Bevy 无雨丝记为 P2（只影响「观感」）

Bevy 视图 `sprite_light` 已有时段/天气乘色，但雨丝只在 `render_world_rt`（headless 截图）里画；桌面窗口下雨无任何视觉反馈，且 `set_rain` 无调用方。按 D40「真可玩」与 V0-P05「至少雨有视觉表现并影响湿度/火」，桌面路径的雨视觉缺失是功能缺口而非纯观感，故列 P1-2 并在合并建议里给出补法（`sprite_light` 乘 `weather_tint`/`season_tint` + Bevy 雨丝覆盖层或 `weather.wgsl`）。

## Consequences

- **收益**：主进程拿到可直接执行的合并清单：A 合并时删桥 + 补 codec、B 补 rebind codec、C/D 对 main 零冲突（C 重录截图基线）、D 合 app-three 时按 3 文件语义移植并补 Bevy 雨视觉；同时把「`merge-tree` 绿 ≠ 可合」（穷举 codec、T4 双写）固化为教训——凡改 `wb_sim::life` 结构体/事件队列的分支，必须对当前 main 做真实试合并编译与 `chronicle_session`/`save_v0_roundtrip` 回归。
- **代价与已知上限**：未跑全 workspace 2,000+ 测试与 Bevy 实窗口截图；试合并只做了 `wb_sim` 相关集成测试（`life_population`/`chronicle_session`/`bootstrap`/`session_root`/`save_v0_roundtrip`），未在合并树上跑 `wb_app`；审校期间 main 从 `01bda43` 推进到 `ecfd0ba`、分支 tip 三次变动（A `97e5605→bd99430`、C `2fc8d2f→1a2396f`、D `8d7c875→fb74a48`），报告以最终观测 tip 为准；跨 worktree 复用同一 `CARGO_TARGET_DIR` 曾导致陈旧测试二进制（B `--lib life::names` 0 tests），`touch lib.rs` 重编后 10 passed，后续审校应给每个 worktree 独立 target 或先强制重编。
- **信号**：若合并 A 时发现 main 已把 `ChronicleBridge` 再改造（例如 `life_last_seq` 语义变化），或 `life/codec.rs` 已被重构为默认字段，应重跑试合并与 `chronicle_session`；若 `feat/v0-app-three-r1` 取代 `738d719` 成为合入基线，C 的 `ui/font.rs` 冲突与 D 的 3 文件冲突需按 r1 重新评估。

## Verification

- 合并干跑：`git -C game merge-tree --write-tree --name-only main <b>`：A → `session/systems.rs`（exit 1）；B → 4 文件（exit 1）；C → exit 0；D → exit 0。对 `feat/v0-app-three`：A/B exit 0；C → `lib.rs`；D → `app_shell.rs`/`lib.rs`/`scene.rs`。
- 试合并日志：`E:/新worldbox项目调查/tmp/review-fixes-b/logs/{life-births,life-names,cjk,daynight,merge-lb*,merge-ln*,mainbase*}.log`。
- 报告：`参考项目/synthesis/qa/impl-review-{life-births,life-names,cjk-font,daynight-tint}-2026-12-21.md` 与 `-SUMMARY.md`；总回执 `E:/新worldbox项目调查/tmp/recovery/REVIEW-fixes-b.md`。
