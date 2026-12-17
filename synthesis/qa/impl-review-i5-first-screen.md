# I5 第一屏（`wb_app` 真可玩首屏）实现审校报告（task `i5-first-screen`，commit `e41b7fb`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i5-first-screen`，分支 `feat/i5-first-screen`，commit `e41b7fb`（父 `3442e42`，单提交）。`git diff 3442e42..e41b7fb --stat`：36 文件 / +8654 −139 —— `crates/wb_app/**`（22 个 .rs，9459 行含测试）、`crates/wb_app/Cargo.toml`、`Cargo.lock`（+3 行 wb_app 依赖边）、`tests/screenshots/*`（10 张 Bevy 截图 + `v0_first_screen_metrics.json`；旧 `i5_wbrender.png` 保留）、`docs/I5_FIRST_SCREEN_REPORT.md`；`wb_render` 零改动（`git diff -- crates/wb_render` 为空）。
> **基线/主线变化**：分支基线 `3442e42`；审校时 `main` 已前进到 **`6e43b77`**（任务书写 `8b3d26e`；其后又合入 `feat/m1-gen-spinup-preview` 的 gen 进度/seedshare，343 文件 +89804）。main 自 `3442e42` 起对 `wb_app` 仅改 `Cargo.lock`（wb_mod 的 serde/ron 2 行），对 `wb_render`/`wb_world`/`wb_sim`/`wb_save` 有大量改动（atlas/anim/palette、wx/poli/hash、gen steps_final/progress、save 等）。
> 权威依据：`V0_PLAYABLE_SLICE.md`（V0 定义、V0-P01…P18、§1.1 判定总则、§2、§4 V0-09/10/11/12/13/14、§5 画面质量）；`FHE_ONBOARDING_SPEC.md`（“3 次点击看到活着”、FHE-S1/FHE-T01…T10）；`GAME_DEV_REQUIREMENTS.md` UI-SCR-01/02/03/04/05/06/09/12、ART-01…40；`synthesis/qa/arch-layering-u38.md` P0-6；`docs/I5_FIRST_SCREEN_REPORT.md`。
> 审校方式：只读审查全部新增源码/测试/报告/截图；在临时 `--detach` worktree（`_review-i5-first-screen` @ `e41b7fb`、`_review-i5-merge` @ main + merge `e41b7fb`，审校后均已 `git worktree remove --force` 清理）实跑 fmt / clippy / test / 截图冒烟 / headless / save 探针；`git merge-tree --write-tree` 与实际 `git merge --no-commit` 验证合并；未修改分支源码、未合并/推送、未访问 `repos/`。
> 环境：rustc/cargo 1.100.1；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-firstscreen`（合并副本 `E:\rust\target-review-firstscreen-merge`）；Windows 11 / RTX 3060 Laptop / Vulkan；审校时 `main`=`6e43b77`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），但不可按现状直接合并｜总评 7.3 / 10｜P0×1、P1×7、P2×18。**

这是一个**真正接通了真实链路**的首屏骨架：主菜单 → 新世界 → 17 步 `wb_world::gen::Pipeline` 分帧加载 → 真实 512² 地形世界（`wb_render` 相机/可见块/实例/排序/合批 + 缩略图 LOD）→ 可交互缩放/平移/暂停/变速/全图适配 → HUD（顶栏/速度条/缩放/提示/toast/暂停徽标）；`--screenshot-dir` 的 10 张 Bevy 截图在本机**逐字节复现**（FNV-64 全部吻合），Bevy 与 headless 两条路径的 `state_hash=794297e0f056b88b`、`content_hash=70132c86…ae666d1a`、`instances=993/DC=3`、`pop=48` 完全一致；fmt / clippy（含 `--features bevy_view`）/ `cargo test --workspace --locked` 全绿（1187 passed / 5 ignored / 0 failed；wb_app lib 38）。与当前 main 的文本合并**零冲突**（仅 `Cargo.lock` 自动合并），合并副本 `cargo check -p wb_app --features bevy_view --locked` 与 `cargo test -p wb_app --locked` 通过。

但存在 **1 个 P0 功能缺陷**与 **7 个 P1**：

- **P0-1（F5 存档实际必失败，报告失实）**：`GameSession::save_to`（`session.rs:693-721`）用 `WorldMeta::for_seed` 后从未设置 `meta.highwater[0]`（默认 0），而 `SaveBuilder::build`（`wb_save/src/container.rs:240-247`）对 `last.id > highwater[0]` 直接拒绝。实跑探针：`save_to` 返回 `InvalidInput("entity id 48 exceeds highwater[0]=0")`。即**任何有人口的世界按 F5 都存不出文件**，主菜单 Continue 只能走内存会话；报告 §0/§2/§8 却写“F5 保存（wb_save）→ 主菜单 Continue 读 saves/slot1.wbsv”“F5 保存可用”。截图 `01_main_menu.png` 的 `NO SAVE FOUND` 与此一致。修法极小（`meta.highwater[0] = max entity id`，实测设置后 512² 存 1,344,537 B、`load_from`/`from_loaded` 可恢复地形/tick/人口/位置；但 `state_hash` 前后不同 `29d07b75ab6e8b2d → e9afe8c0284921fd`，DA-06 仍不满足，属 V0-03 范围）。
- **P1-1 `wb_app → wb_world` 直依赖违反 R0/CI**：`crates/wb_app/Cargo.toml:20` 新增 `wb_world`；`.github/workflows/ci.yml` 的 `check_direct_deps wb_app "wb_core wb_api wb_sim wb_save wb_render wb_mod wb_net wb_narrative"` 不含 `wb_world` → **CI `deps` job 会 FAIL**；`docs/ARCHITECTURE.md:137` 亦写 `wb_app` 禁直依赖 `wb_world`。需主进程裁决：R0 v0.4/CI 白名单增 `wb_world`（只读生成/地图）或改经 `wb_sim::session`/`wb_api` 门面转出 `GenOutput/WorldMap`。
- **P1-2 “真实模拟链路”存在口径夸大（状态岛）**：每 tick 确实调用 `tick_life`/`movement_step`/`step_economy`/`tick_story`/`planning_phase_step`，`tick 0.0129–0.0205 ms` 是真实耗时；但 `AiState::new(seed, 32, 1, 16)`（`session.rs:434`）的 **32 个 actor 是 splitmix64 合成的内部角色，与 48 名 `LifeState` 村民无关**，`ai_decisions=1600` 不是村民的 AI 决策；`StoryState::with_default` 的 `ambient_period_ticks=0`（`wb_sim/src/story/mod.rs:184`）且无生产者 → 编年史为空、`tick_story` 近乎空转；`EconState` 的 4 个聚落也未绑定名册/位置。报告 §2/§5/§9 未点明“AI actor ≠ roster、story 无事件”，只说“真实每 tick 驱动、HUD 只显示摘要”。唯一可见活动是明确标注为临时的 `movement_step` 胶水（`session.rs:578-645`，文档与报告均标“应用层占位，待 07/09 替换”，这点是诚实的）。
- **P1-3 默认可玩构建仍是 DemoWorld 冒烟**：`bevy_view` 默认关（`Cargo.toml:46-48`），不带 feature 的 `wb_app` 仍走 `run_smoke`/`DemoWorld`（`main.rs:70-95`、`lib.rs:700`）；V0 §1.1 要求 DemoWorld 从发布路径移除（仅测试夹具），FHE-T01/V0-P01 要求“双击启动即主菜单”。报告已披露 `bevy_view` 默认关与保留 DemoWorld，但未把它列为对 V0-P01 的阻塞。
- **P1-4 首屏规格偏差**：默认新世界 `512² / Continent`（`state.rs:106-115`、`AppConfig::default`），而 V0-P02/FHE 新手预设为 **1024²**（可选 512²）；速度条为 `1×/2×/4×`（`state.rs:399`、`screens/mod.rs`、`ui/mod.rs:568-570`），V0-P04/FHE-T10 要求 `1×/2×/5×/10×`（键 `1/2/3/4`，明确“不出现 4× 档”）；`MAX_CATCHUP_TICKS=8`（`tick_clock.rs:9`）而 V0-09 写 4。
- **P1-5 无中文、无真实资产**：UI 全部英文（`ui/i18n.rs` `LANG="en"` + 内置 5×7 ASCII 字），V0-P01/FHE-S1 要求“中文正常/不豆腐块”；`feat/i6-real-assets-a1`（`9061d24`，`assets/art/**`）未接入，图集为 `wb_app/src/atlas.rs` 程序化 512×512（26 生境×4 变体 + 3 树 + 4 装饰 + 16 人物单帧），未用 main 已合的 `wb_render::atlas`（AtlasMeta/ArtDef/AnimDefPlayer/SpriteRegistry/IconRegistry），无动画帧/四时段 tint/天气/FX。报告 §8/§9 已诚实标 V0-13 未做，但这是“画面像游戏”与 V0 出口的硬缺口。
- **P1-6 与在飞分支的接口重叠/冲突（非 main 文本冲突）**：与 `feat/v0-14-input-script`（`6257bd1`）直接撞车——本分支新增 `src/session.rs`（文件）+ `session/{bridge,tick_clock}.rs`，v0-14 新增 `src/session/mod.rs` + `session/script/**`，两者合并将触发 **E0761**（`session.rs` 与 `session/mod.rs` 并存）；`src/input/mod.rs` 各自定义 `InputBackend/InputEvent/NullInputBackend/ScriptedInputBackend` 且本分支另有 `ui::InputMap/InputAction`，与 v0-14 `input::{backend,event,keymap,router,state}` 的 `InputMap/InputAction/InputRouter` 同名异义；`lib.rs`/`main.rs`/`Cargo.toml`/`Cargo.lock` 双方都改；`--screenshot-script`（v0-14）与本分支 `--screenshot-dir`/`tour.rs` 功能重叠。另与 `feat/v0-01-wbapi-contracts`（`45353a2`）+ `feat/arch-sim-composition-root`（`050fb27`，`wb_sim::session::SimSession`）存在**设计重复**：本分支在 `wb_app::session::GameSession` 自建组合根，而 V0-02 要求组合根在 `wb_sim::session`；`SessionPort`/`SessionBridge` 只是预留适配位。
- **P1-7 UI 抽象部分达标、后端可替换性未闭合（对照 arch P0-6）**：已有 `UiState`(ViewModel)/`UiFrame`/`DrawOp`/`UiHit`/`UiBackend`/`NullUiBackend`/`CpuUiBackend`/`Screen`/`ScreenRegistry`/`Theme`(9 令牌 + 扩展)/`i18n` 键表/`InputMap`/`InputAction`/4 个 Screen 模块；但：① Bevy 宿主写死具体类型 `CpuUiBackend`（`main.rs:151,306`），不是 `Box<dyn UiBackend>`/泛型，换 egui/bevy_ui 需改宿主而非“只替换插件”；② `UiBackend` trait 只有 `render`，缺 P0-6 的 `hit_test`/`debug_rects`（命中测试在 `UiFrame` 上）；③ `UiAction` 在 `wb_app::state` 而非 `wb_api`，且无 `UiAction → wb_api::Command` 唯一写通道（当前经 `Intent`；因无神力/命令总线，尚可接受但需登记）；④ 无 `BevyUiBackend`/egui，无 `PanelRegistry`/`WidgetRegistry`，无 Screen 栈（仅 `AppScreen` 枚举 4 态）；⑤ i18n 是 `t(key)` 函数表而非可加载表/结构。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 真链路/确定性（gen→sim→render→save） | 7.0 | gen/render/headless 交叉验证强（state_hash/PNG 逐字节一致）；**save 实际必失败（P0）**；sim 模块真实调用但 actor/roster/econ/story 彼此解耦（P1-2）。 |
| 2. 画面/截图质量（U40） | 6.8 | 菜单/新世界/加载/世界 HUD 版式统一、可读，像游戏骨架；世界是程序化占位（无动画/光照/天气/聚落建筑），英文，`LAND 52P` 错字，0.25× 概览块状、HUD 显示 `FPS 0`。 |
| 3. UI 抽象（P0-6） | 7.0 | 模型/屏幕/主题/输入/命中/Null 后端齐；后端写死 CPU 纹理、缺 hit_test/debug_rects、UiAction 未入 wb_api、无 bevy_ui/egui。 |
| 4. 代码质量/分层/依赖 | 7.5 | `#![forbid(unsafe_code)]`、无 TODO、非测试仅 5 处 `expect`（4 处带 checked/invariant，1 处 `Scheduler::from_builtin().expect` 可改 Result）；模块 715–901 行偏大；**wb_app→wb_world 违反 R0/CI（P1-1）**；组合根重复（P1-6）。 |
| 5. 测试有效性 | 7.4 | 38 单测真实（状态机/时钟/UI/命中/图集/场景/PNG 校验/headless 双跑逐字节/端到端 512 生成→模拟→缩放→暂停→变速→返回继续）；**无 save/load 测试**（漏掉 P0）；Bevy 截图回归 `#[ignore]` 不在 CI；跨路径 hash 一致仅手工验证。 |
| 6. 与 main 合并兼容性 | 8.0 | 文本 0 冲突（Cargo.lock 自动合并），合并副本编译+38 测试通过；但 CI `deps` 门禁因 `wb_world` 会红；与 v0-14/sim-root/v0-03/real-assets 需协调。 |
| 7. 报告一致性 | 6.6 | 范围/测试数/指标/截图/Open 大体诚实；**F5 存档“可用”失实（P0）**；“真实模拟链路”未披露 AI 合成 actor/story 空转；metrics JSON 写死绝对路径。 |
| 8. 可玩性（V0/FHE 首屏） | 7.0 | 主菜单→新世界→加载→世界→缩放/平移/暂停/变速/全图可用；缺中文、默认 512²、速度档不符、无神力/观察器/编年史/存档面板、Continue 仅内存会话。 |
| **总评** | **7.3 / 10** | 真链路骨架达标；**先修 P0-1（F5 存档）与 P1-1（依赖边），修正报告口径，再走 merge-main/reconcile 子任务**。 |

---

## 1. 独立复核结果（实跑）

| 命令 / 探针 | 结果 |
|---|---|
| `cargo fmt --all -- --check`（e41b7fb） | 通过（exit 0） |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（exit 0；16.1 s） |
| `cargo clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings` | 通过（exit 0；2m08s） |
| `cargo test --workspace --locked` | **1187 passed / 5 ignored / 0 failed**（wb_app lib **38 passed**；与报告一致） |
| `cargo test -p wb_app --features bevy_view --test screenshot_regression --locked -- --ignored` | **1 passed**（2.35 s；`--screenshot` 单张路径 + metrics 字段校验；seed 135/512/10 tick → 310,849 B PNG 1280×720、991 实例/3 DC、`state_hash=d37864134733a2b0`） |
| 实跑 Bevy 10 图：`wb_app --seed 3271 --size 512 --style continent --ticks 30 --screenshot-dir <tmp> --metrics <tmp>` | 成功；**10 张 PNG 与提交文件逐字节一致**（大小与 FNV-1a64 全部吻合：24271/29291/22215/407564/1300837/61306/295827/134256/407634/407639）；`state_hash=794297e0f056b88b`、`content_hash=70132c86…ae666d1a`、`pop=48`、`settlements=4`、`instances=993`、`draw_calls=3`、`lod=TILES`、`ticks=50`、`frames=250`；本次 `gen_ms=270.1`、`load_ms=271.0`、`tick_avg=0.0129/max=0.0733 ms`、`avg_frame=5.808 ms/172.2 FPS`（报告为 339.95/341.1/0.0205/0.115/6.76/147.94 —— 同量级，机器负载波动） |
| 实跑 headless 10 图：`wb_app --headless --seed 3271 --size 512 --style continent --ticks 30 --screenshot-dir <tmp>` | 成功；**`state_hash=794297e0f056b88b` 与 Bevy 一致**；`pop=48`、`instances=993`、`draw_calls=3`、`gen_ms=237.0`、`load_ms=238.3`、`tick_avg=0.013`；PNG 为 stored-deflate 未压缩（每张 3,687,468 B） |
| 1024² Watershed headless：`--seed 3271 --size 1024 --style watershed --ticks 5 --screenshot` | 成功；`gen_ms=982.3`（报告 1213.2，同量级）、`load_ms=984.6`、`tick_avg=0.0394/max=0.1031`、`pop=48`、`instances=999`、`DC=3`、`state_hash=378a55970324906d` |
| **F5 存档探针**（临时集成测试调用 `GameSession::save_to`，与 `main.rs:473-485` 同路径） | **失败**：`SAVE ERR: InvalidInput("entity id 48 exceeds highwater[0]=0")`（`session.rs:694-713` 未设 `meta.highwater[0]`；`wb_save/src/container.rs:240-247` 校验） |
| 存档修复探针（手工 `meta.highwater[0]=48` 重建 SaveBuilder） | build 成功 `1,344,537 B`（48 实体）；`GameSession::load_from` 成功（`tick=40`、`w=512`、`content_hash`/`seed` 一致）；`from_loaded` 后 `pop=48`、位置逐一相等、`tick=40`；但 `state_hash` 前后不同（`29d07b75ab6e8b2d → e9afe8c0284921fd`）→ 仅地形+tick+位置，DA-06 不满足 |
| `git diff 3442e42..e41b7fb -- crates/wb_render` | 空（wb_render 零改动，符合报告） |
| `git merge-tree --write-tree main e41b7fb` 与临时 worktree 实际 `git merge --no-commit --no-ff e41b7fb`（main=`6e43b77`） | **文本合并 0 冲突**（仅 `Cargo.lock` 双方改动、自动合并）；合并副本 `cargo check -p wb_app --features bevy_view --locked` 通过（3m11s）、`cargo test -p wb_app --locked` **38 passed** |
| `git show e41b7fb --stat` / `git status --porcelain`（分支 worktree） | 36 文件 +8654 −139；分支 worktree 干净（审校未改任何文件） |
| unsafe / TODO 扫描 | 0 unsafe（`#![forbid(unsafe_code)]` 于 `lib.rs:28`、`main.rs:8`；workspace lints）；0 TODO/FIXME；非测试代码 5 处 `expect`：`app_shell.rs:221`/`headless.rs:42`/`main.rs:548,593`（均 `checked` 不变量）、`session.rs:435` `Scheduler::from_builtin().expect(...)` |

---

## 2. 检查项逐条结论

### ① “真可玩 / 非 demo 拼接”核验 —— **PASS（gen/render/save 路径真实）+ PARTIAL（sim 状态岛；save 实际失败）**

| 子项 | 证据 | 结论 |
|---|---|---|
| 主循环真实调用 gen | `AppRuntime::handle_intents(GenerateWorld)` → `LoadJob::new` → `wb_world::gen::Pipeline::new`（步骤 0），每帧 `tick_step()` → `Pipeline::run_next()` 一步（`session.rs:255-330`、`app_shell.rs:168-271`）；17 步完成 `Pipeline::finish()` → `GenOutput` → `WorldData::from_gen`（真实 `WorldMap` + `stats` + `content_hash`）；headless 与 Bevy 同一 `AppRuntime`/`build_tour` | **真实**；1024² 最大单步（debug opt1）step15 ≈349 ms（报告），交互模式每帧 1 步 → 单步期间主线程阻塞（加载屏帧间隔 = 单步耗时，非 60fps 平滑；512² ≤~80 ms） |
| 分帧/不冻结 | 交互：`main.rs:509-510` 每帧 `tick_loading(1)`；tour `WaitWorld` 每帧 2 步；`Esc` 取消（`state.rs:467-473` + `main.rs:511-514`）；`LoadingVm` 进度/步骤名来自真实 `steps_done`/`STEP_NAMES` | **基本达标**；1024² debug 单步 349 ms 会掉帧（release 未测，报告已标 open） |
| 渲染真实消费 | `scene.rs:57-210`：`visible_chunks(camera, grid, 64.0)` → 近景逐格 `world.tile(cell)`（`WorldView`）→ `FirstAtlas` 帧 → `InstanceBuilder::push` → `finish`（排序/合批）；远景 `WorldData::thumbnail()`（`wb_render::bake_thumbnail`）；Bevy 精灵池按 rank 写 z（`main.rs:640-688`）；`PixelCamera` 拖拽/滚轮锚点缩放/WASD/阶梯/FIT | **真实**；`build_chunk_mesh` 仅在 `scene.rs:166-181` 为首可见块建一次网格取顶点数（未用于渲染，纯验证开销）；`LightingUniforms` 算了但 Bevy 未消费（无 tint/shader） |
| 模拟驱动 | `session.rs:551-576` 每 tick：`tick_life` → `movement_step`（胶水，已标临时）→ `step_economy` → `tick_story` → `planning_phase_step(Scheduler+BudgetGuard)` → `sync_entities` | **真实调用但解耦**：`tick_life` 对 48 名真实 `LifeState` 个体（需求/情绪/家庭/关系/生育/事件/LOD）；`movement_step` 是唯一可见活动（明确标注“应用层占位”）；**`AiState::new(seed,32,1,16)` 的 32 个 actor 是 splitmix 合成角色，与 48 村民无关联**（`ai_decisions=1600 = 32×50` 不是村民决策）；`StoryState::with_default` → `ambient_period_ticks=0`、无生产者 → `tick_story` 无事件/编年史为空；`EconState` 4 聚落未绑名册/位置（treasury 196608 / food 151 为模块内部真实值但未上 UI） |
| `tick 0.0205 ms` 口径 | 50 tick × 48 人 + 4 聚落 econ + 32 AI actor + story；实测 0.0129–0.0205 ms avg / 0.073–0.115 ms max（debug opt1） | **真实但轻**：不是空转（life/econ/ai 有计算），但**不是“48 人村民 AI 决策 + 编年史 + 经济耦合”的完整会话**；报告应写明 AI actor 合成、story 零事件 |
| `state_hash` 交叉验证 | `session.rs:674-681`：`StateHasher` 64-bit over `tick + life.state_hash + econ.state_hash + ai.state_hash`（不含 story/world）；实测 Bevy=`794297e0f056b88b`、headless=`794297e0f056b88b`、报告同值；content_hash 同 | **两条路径一致，可复现**；但口径是**应用自定 64-bit**，非 `wb_api::StateHash`/`wb_save::world_hash`（WBH2），不能替代 DA-06/L1 门禁 |
| 存档 F5 | `main.rs:472-485` F5 → `GameSession::save_to(&save_path)`（`saves/slot1.wbsv`）→ `SaveBuilder::new(&meta,&map).entities(&TestEntity)`（18A 地形 + 元数据 + `TestEntity` 位置） | **P0：必失败**（highwater 未设）。即便修好：仅地形+tick+实体位置，`LifeState/Econ/Ai/Story/相机` 不持久化；`from_loaded` 用 `fallback_centers` 重新 spawn 12×N 人再覆盖位置（年龄/性别/家庭/需求/经济/AI 重置；tick 还原），`state_hash` 不连续 → 与 V0-03/DA-06/V0-P11/P12 差距大（报告 §8/§9 已披露“最小档”，但 F5 可用性描述失实） |
| DemoWorld 是否在发布路径 | `lib.rs:295` `DemoWorld` 保留；`run_smoke`/`--smoke` 与无 `bevy_view` 默认构建仍用它（`main.rs:70-95`） | **P1-3**：默认构建不是可玩首屏；V0 §1.1 要求 DemoWorld 仅测试夹具 |
| 代码组织/可替换点 | `SessionPort`/`SessionBridge`/`MockSession`（`session/bridge.rs`）；`UiState→UiFrame→UiBackend` 单向流；`WorldData: WorldView` 只读 | 好；但组合根在 `wb_app` 而非 `wb_sim::session`（V0-02），与 `feat/arch-sim-composition-root` 重复（P1-6） |

### ② 画面 / 截图质量（U40） —— **PARTIAL（V0 骨架可用，非成品美术）**

逐张目检（1280×720，640×360 RT ×2 最近邻）：

| 截图 | 观察 |
|---|---|
| `01_main_menu` | 深青底 + 双层黄铜框 + 星点、像素大标题 `NEW WORLD BOX`、副标题、4 按钮（NEW WORLD / CONTINUE 禁用灰 / SETTINGS / QUIT）、`NO SAVE FOUND`、底部键位提示。版式统一、可读、像游戏菜单；无中文、无 logo/背景画；无存档时仍显示 `ENTER: CONTINUE`（按 Enter 仅提示 NO SAVE FOUND）。 |
| `02_new_world` | 面板、SEED 输入框（3271）、RANDOM、SIZE（512×512 选中 / 1024×1024）、STYLE 2×2（CONTINENT 选中）、PRESET 行（`DEFAULT TEMPERATE LAND 52%` 正确）、摘要行 **`... LAND 52P`（错字：应为 `52%`；`screens/mod.rs:234` 写死 `"LAND {}P"`，字体本身有 `%` 字形）**、START/BACK、键位提示。无生成预览缩略图/内容档/模式。 |
| `03_loading` | 标题 `GENERATING WORLD`、参数、进度条 9/17、**`STEP 9/17   9 CLIMATE (CLIMATE)`（步骤名重复）**、8 个进度点、tip。清晰；未提示 Esc 取消。 |
| `04_world_hud_z1` | 1.0×（16 px/格）：真实地形（海/沙滩/草原/浅水）、树/石/灌木/花、16 色人物；HUD 顶栏（`WORLD 3271 SEED 3271` / `512 CONTINENT` / `Y1 SPRING D8 03:00` / `1X T30` / `POP 48` / `ENT 993 DC 3`）、toast `WORLD READY SEED 3271`、底部提示条 + 速度/缩放/FIT/读数 + 性能读数。可读、层次清楚；**瓦片为程序化平色+噪点、树为“方冠+细干”、人物为简单色块小人（无动画/朝向帧）、无房屋/聚落建筑/火堆/道路、无光照/阴影/四时段 tint、无天气**；右下 `FPS 0  FRAME 0.0MS  TICK 0.00MS`（确定性模式清零，看起来像坏了）。 |
| `05_world_zoom_0_5` | 0.5×（8 px/格）：仍为逐格瓦片（阈值 `<8` 才切远景），3774 实例/3 DC，画面正常；文件 1.3 MB。 |
| `06_world_zoom_0_25` | 0.25×（4 px/格）：`OVERVIEW`，缩略图 1 px/格最近邻放大 4× → 块状；画面中部大片米色带棕色块与亮青/绿细线（河流/河谷色在缩略图中观感像伪影），`ENT 0 DC 1`；可读性一般。 |
| `07_world_overview_fit` | FIT（1.2 px/格）：整块大陆可辨（荒漠/草原/森林/雪地/海洋/河流），缩略图观感尚可；沙漠上细绿/青线（河流）与整体色板略突兀。 |
| `08_world_zoom_2_0` | 2.0×（32 px/格）：像素完美（最近邻整数 2×），人物/瓦片/树清晰，观感最好的一张。 |
| `09_world_paused_z1` | 暂停：`PAUSED` 徽标 + `PAUSED T30` + 暂停按钮选中态；清楚。 |
| `10_world_speed2_after_ticks` | 2× 再推 20 tick：`2X T50`、`Y1 SPRING D13 05:00`、人物位置变化、2X 选中；正确。 |

**与真实资产差距**：`feat/i6-real-assets-a1`（`9061d24`）已有 `assets/art/{manifest.json,palette.ron/png/gpl,preview/*,reports/*}` + `tools/art/**` + `wb_render/tests/real_assets.rs`（tiles/decor/24+ creatures/24+ icons/fx），main 已合 `feat/i5-atlas` 的 `wb_render::atlas`（AtlasMeta/ArtDef/AnimDefPlayer/SpriteRegistry/IconRegistry）；本分支**完全未接入**（`atlas.rs` 自建 `FirstAtlas`，512×512 程序化；无 `AnimPlayer`/动画帧；无 `palette.ron` 校验/artqa）。结论：达到“可辨、非纯色块”的 V0 最低观感下限，但**明显是程序化占位，离“像一款成品像素游戏/星之海级”还差真实资产 + 动画 + 光照 + 天气 + 聚落建筑 + 中文 UI**。报告 §8 V0-13“未做（用程序化替身）”、§9.2 已诚实披露。

**占位/割裂/丑清单**：`LAND 52P` 错字（P2-1）；`STEP 9/17 9 CLIMATE (CLIMATE)` 重复（P2-2）；`FPS 0 FRAME 0.0MS TICK 0.00MS`（P2-3）；0.25× 缩略图块状/色线（P2-4）；无中文（P1-5）；无动画/光照/聚落建筑（P1-5/P2-5）；主菜单无存档仍显示 `ENTER: CONTINUE`（P2-6）。

### ③ UI 抽象符合性（arch-layering-u38 P0-6） —— **PARTIAL（P1-7）**

| P0-6 要求 | 本分支 | 结论 |
|---|---|---|
| `UiState`（纯视图状态/ViewModel） | `ui/mod.rs:240` `UiState{screen,hovered,status,menu,new_world,loading,world}`；`AppRuntime::ui_state()` 构建只读快照 | ✅ |
| `UiFrame`/`UiAction` | `UiFrame{width,height,ops:Vec<DrawOp>,hits:Vec<UiHit>}` + `action_at`；`UiAction` 在 `state.rs:160`（15 变体） | ✅（但不在 `wb_api`） |
| `UiBackend` trait + `NullUiBackend` | `ui/mod.rs:33` `trait UiBackend{type Output; fn render(&mut self,&UiFrame)->Output}`；`NullUiBackend`；`CpuUiBackend`（`raster.rs`，`UiFrame→640×360 RGBA`）；Bevy 把 RGBA 上传为纹理精灵 | ⚠️ 仅 `render`，缺 `hit_test`/`debug_rects`；**Bevy 宿主写死 `CpuUiBackend`**（`main.rs:151,306`） |
| `ScreenRegistry` / Screen 模块 | `Screen` trait + `ScreenRegistry::{register,has,ids,build,first_screen}`；4 屏 `MainMenuScreen/NewWorldScreen/LoadingScreen/WorldHudScreen`（`screens/mod.rs`） | ✅；无 Screen 栈（`AppScreen` 4 态枚举）；无 `PanelRegistry/WidgetRegistry` |
| `Theme`（9 令牌） | `ui/theme.rs` 从 `wb_render::UI_TOKENS` 9 色派生 + 按钮三态/禁用/危险/进度条等 19 字段；`Theme::default` | ✅；无 `theme.ron`（已标 open） |
| `I18n` | `ui/i18n.rs`：`LANG="en"` + `t(key)` match 表 + `ALL_KEYS` + 测试；未知键 `"?"` | ⚠️ 函数表非数据表；仅英文 |
| `InputMap` | `ui/mod.rs:540` `InputMap`（`AppKey→InputAction`，20 绑定，`rebind`）；`input/mod.rs` `InputBackend`/`NullInputBackend`/`ScriptedInputBackend`/`route_pointer_click`/`route_key`；Bevy 轮询在 `main.rs:402-520`（角色上等同 `BevyInputBackend`） | ✅；但与 `feat/v0-14-input-script` 重名/重功能（P1-6） |
| `UiAction → wb_api::Command` 唯一写通道 | 无：`UiAction → AppState::apply_action → Intent`（`GenerateWorld/LoadWorld/Quit/CameraZoom*/SetSpeed`）；世界写入仅 `GameSession::step_tick`（壳持有并主线程步进） | ⚠️ 当前无神力/命令可发；待 V0-07 接入 `CommandQueue`（P1-7④） |
| `--screenshot` 走同一路径 | Bevy `drive()` 与 tour 均用 `AppRuntime::build_ui_frame()` + `CpuUiBackend::render`；headless 用同 `AppRuntime` + `CpuUiBackend` + `compose_alpha` | ✅（10 图逐字节复现佐证） |
| UI 可替换为 egui/bevy_ui | `Screen::build` 产出后端无关 `DrawOp`（Fill/Frame/Text/TextCentered/Bar）+ `UiHit`，理论上可映射 egui shapes；但宿主硬编码 `CpuUiBackend` 且无 egui/bevy_ui feature（`Cargo.toml` 未启 `bevy_ui/bevy_text/bevy_input`） | ⚠️ 需先抽象宿主为 `Box<dyn UiBackend>`/泛型并加 feature |
| `wb_render::ui` 不承载屏幕逻辑 | 未改 `wb_render`；本分支只用 `wb_render::UiRect` | ✅（但自建 `ui/font.rs` 5×7 与 `ui/mod.rs` 布局度量，与 `wb_render::ui` 度量并存，未复用/说明） |

### ④ 代码质量 / 分层 / 依赖 —— **PASS（质量）+ FAIL（依赖边）**

- **依赖**：`wb_app → {wb_core, wb_api, wb_render, wb_world, wb_sim, wb_save}` + optional `bevy =0.20.1`（feature `bevy_view` 默认关，未加 bevy_ui/bevy_text/bevy_input）；未依赖 `wb_data`、`wb_path`、`wb_script`；`wb_render` 未改、仍零第三方。`Cargo.lock` 无新第三方包（仅 wb_app 依赖列表 +3）。
  - **`wb_app → wb_world` 不在 R0 v0.3 `CRATE-13` 允许列，也不在 `ci.yml` `check_direct_deps wb_app` 白名单 → CI `deps` job FAIL**（实测逻辑：`wb_world` 属 `allowed_workspace` 且不在 `allowed` → `FAIL: wb_app -> wb_world 不在 R0 v0.3 允许依赖内`）。`docs/ARCHITECTURE.md:137`、`docs/DEV_STANDARDS.md:50/54` 需同步。
  - `wb_sim`/`wb_save` 为 R0 允许边（`CRATE-13`、`ci.yml` 已含）✅。
- **unsafe/panic**：`#![forbid(unsafe_code)]`（`lib.rs:28`、`main.rs:8`）+ workspace lints；0 unsafe 命中；非测试 5 处 `expect`（4 处 `checked` 不变量；`session.rs:435` `Scheduler::from_builtin().expect("builtin FREQ_TABLE must validate")` 是生产 panic 路径，建议 `Result` 上抛）。0 TODO/FIXME。
- **pub 面**：507 行 `pub`；`lib.rs` 根 re-export `AppRuntime/WorldScene/GameSession/...` 14 组；`GameSession`/`WorldData`/`AppRuntime` 字段全 pub（含 `world`/`life`/`econ`/`story`/`ai`/`scheduler`/`budget`），外部可直接改模拟状态 —— 与“UI/视图只读”约定相悖，建议收窄或 `pub(crate)` + 只读访问器（P2）。
- **模块大小**：`main.rs` 901、`screens/mod.rs` 824、`session.rs` 796、`app_shell.rs` 749、`state.rs` 747、`ui/mod.rs` 715、`atlas.rs` 593、`raster.rs` 585（含测试）；可接受但偏大，`screens/mod.rs` 4 屏合一建议拆文件（P2）。
- **代码风格**：命名/文档注释完整（`#![warn(missing_docs)]`）、纯整数/确定性（无 HashMap 迭代序、无墙钟入模拟；`Instant` 仅遥测）；`WorldData::walkable` 在 app 侧重写可行格判定（`water==0 && biome 8..=25 && biome!=6`）而非 `wb_path::PassGrid`（P2，待寻路系统替换）；`from_loaded` 用 `fallback_centers` 而非原生成站点（P2）。
- **重复/死代码**：`lib.rs` 保留旧 `DemoWorld`/`generate_atlas`/`build_scene`/`run_smoke`（旧测试用）；`atlas.rs` 与旧 `generate_atlas` 并存；`game_view/mod.rs` 仅 re-export（11 行）；`audio`/`input` 已有 trait 但 Bevy 交互未走 `InputBackend`（`main.rs` 直接读 Bevy `ButtonInput`，`NullAudioBackend` 未在宿主 emit）——报告 §3 已说明“Bevy 轮询在 main.rs（BevyInputBackend 角色）”，但 `audio` 实际未接线（仅 trait + 测试），属 P2 诚实性小项。

### ⑤ 测试有效性 —— **PASS（真实，不造假）+ 覆盖缺口**

- **38 项 lib 单测**（+1 `#[ignore]` 集成）分布：`app_shell` 3、`atlas` 1、`audio` 1、`headless` 2、`input` 1、`lib` 6、`metrics` 1、`raster` 4、`scene` 1、`screens` 4、`session/bridge` 1、`session/tick_clock` 2、`state` 3、`tour` 1、`ui/font` 2、`ui/i18n` 1、`ui/mod` 3、`ui/theme` 1、`screenshot_regression` 1（ignored）。
- 真实断言示例：`t0_runtime_menu_new_world_loading_world_pause_flow` 走真实 512² 生成（seed 135）→ 验证 17 步跨多帧、地形海陆、48 人、40 tick 后位置变化且全在可行格、暂停不推进、4× 推进、缩放阶梯/FIT、HUD 数据绑定、Esc 回菜单后 Continue 恢复同 tick；`t0_runtime_deterministic_two_runs_same_hash` 双跑同 hash；`t0_headless_menu_and_world_screenshot_smoke` 双跑同 `state_hash` 与 PNG FNV 逐字节一致；`t0_headless_tour_writes_all_screens_and_checks_png` 10 图 + 指标；`t0_world_scene_near_far_and_deterministic` 近/远 LOD、排序、UV 反查、边界 clamp；`t0_png_encoder_checksums_and_dims` CRC32/Adler32/FNV 校验向量。
- **未覆盖/缺口**：① `save_to/load_from/from_loaded` **零测试** → 漏掉 P0；② headless vs Bevy 跨路径 hash 一致、10 图逐字节复现仅手工（无自动测试/脚本）；③ Bevy 截图回归 `#[ignore]` 且 CI 无 `bevy_view` job（默认 `cargo test` 不编译 Bevy 路径）；④ `tour::build_tour` 无截图单张/loading 取消端到端测试；⑤ 相机锚点保持/缩放漂移在 wb_app 无测试（依赖 `wb_render` 相机测试）；⑥ 无 1024² 测试（仅 512² 与 128×128 tiny）；⑦ `TickClock::advance` 实测倍率 `speed_achieved` 仅单测未上 HUD；⑧ 无 `from_loaded` 连续 tick 行为测试。
- **是否“假的通过”**：否。测试真跑生成/模拟/光栅；无硬编码期望的假断言（截图冒烟校验尺寸/大小/指纹/双跑一致）。

### ⑥ 与当前 main 的合并兼容性 —— **PASS（文本 0 冲突，编译/测试通过）+ CI 门禁风险**

- 审校时 main=`6e43b77`（比任务书 `8b3d26e` 多 1 个 merge：`feat/m1-gen-spinup-preview`）。`git merge-tree --write-tree main e41b7fb` exit 0 无冲突；临时 worktree 实际 `git merge --no-commit --no-ff e41b7fb` → “Automatic merge went well”，仅 `Cargo.lock` 双方改动（main 改 wb_mod serde/ron 2 行；本分支给 wb_app +3 行），自动合并结果 `--locked` 校验通过。
- 合并副本实跑：`cargo check -p wb_app --features bevy_view --locked` ✅（3m11s）、`cargo test -p wb_app --locked` ✅ 38 passed（main 对 `wb_world::worldgen`、`wb_sim::{ai,econ,life,story,schedule,budget,phase}`、`wb_save::{SaveBuilder,SaveReader,TestEntity,WorldMeta}`、`wb_render` 根导出的改动**未破坏**本分支编译；`STEP_COUNT/STEP_NAMES/SiteCandidate/GenStats` 仍在）。
- **合并前必须处理**：
  1. `.github/workflows/ci.yml` `check_direct_deps wb_app` 白名单增 `wb_world`（或改经 `wb_sim` 门面）——否则 main 上 CI `deps` job 必红（P1-1）；
  2. `docs/ARCHITECTURE.md:137`/`docs/DEV_STANDARDS.md:50,54` 依赖表同步；
  3. 与 **`feat/v0-14-input-script`（`6257bd1`）** 的接口协调（P1-6）：`src/session.rs` vs `src/session/mod.rs` **E0761**、`input/mod.rs` 两套 `InputBackend/InputEvent/Null/Scripted/InputMap/InputAction`、`lib.rs`/`main.rs`/`Cargo.toml`/`Cargo.lock` 双改、`--screenshot-script` vs `--screenshot-dir`/`tour.rs`。建议以 v0-14 的 `input/{backend,event,keymap,router,state}` 为输入层唯一真源，本分支 `main.rs` 轮询改走 `InputRouter`/`QueuedInputBackend`，`tour.rs` 作为 `ScriptExecutor` 适配或与 script runner 合并；`session.rs` 拆为 `session/mod.rs` 并纳入 `bridge/tick_clock`。
  4. 与 **`feat/v0-01-wbapi-contracts`（`45353a2`）+ `feat/arch-sim-composition-root`（`050fb27`）** 收口：`wb_app::session::GameSession` 组合根改为 `wb_sim::session::SimSession`（或经 `SessionPort` 适配并在 `wb_app` 只保留壳）；`WorldData` 换 `Arc<dyn WorldView>` 快照（`SimView`）；`state_hash` 切 `wb_api::StateHash`/`wb_save::world_hash`；`UiAction`/`Intent` 对齐 `wb_api::Command`/`session` 契约。
  5. 与 **`feat/v0-03-save-roundtrip`** 衔接：`save_to/load_from` 替换为 `SessionSaveSource`/`SaveCodec` 真实段编码（先修 P0 highwater 作为临时兜底）。
  6. 与 **`feat/i6-real-assets-a1`** 衔接：`FirstAtlas` → `wb_render::atlas` + `assets/art/**` 打包产物；`AnimPlayer`/动画帧；中文字体（`feat/i6-fonts-ui-assets` 若合入）。
  7. 建议单独开 **`merge-main`/`reconcile-i5-first-screen`** 子任务执行合并 + 上述协调 + 重跑 fmt/clippy/test/截图，不在本分支上继续堆叠。

### ⑦ 报告一致性 —— **PARTIAL（F5 失实；口径需补）**

| 报告声明 | 复核 | 结论 |
|---|---|---|
| 10 张 Bevy 截图 1280×720 + metrics JSON | 实跑逐字节一致（FNV 全部吻合） | ✅ |
| 512² gen 340 ms / load 341 ms / tick 0.0205（max 0.115）/ 993 实例 / 3 DC / 6.76 ms / 148 FPS | 复跑 270/271/0.0129(0.073)/993/3/5.81/172；同量级 | ✅（波动合理） |
| 1024² gen 1213 ms | 复跑 982 ms（headless Watershed 3271） | ✅ 同量级 |
| Bevy 与 headless `state_hash=794297e0f056b88b` 一致 | 实跑两者均同值；content_hash 同 | ✅（但口径为应用自定 64-bit，报告未说明） |
| workspace 1187 passed / 5 ignored / 0 failed；wb_app lib 38；fmt/clippy（含 bevy_view）/test --locked 全过 | 全部复现 | ✅ |
| `wb_render` 未改动、零新第三方、`--locked` | 复核为空 diff；Cargo.lock 仅 wb_app +3 行；无新包 | ✅ |
| F5 保存可用 / Continue 读 saves/slot1.wbsv（§0 行 11、§2 行 45、§3 行 85、§8 行 160/164） | **`save_to` 必失败**（highwater=0）；无存档文件可产生；Continue 仅内存会话可用 | ❌ **P0 / 报告失实** |
| “真实模拟链路：每 tick 调用 life/econ/story/ai… 无任何假 demo 数据”（§0/§2） | 调用真实，但 AI 是 32 个合成 actor（≠48 村民）、story ambient=0 无事件、econ 未绑名册；报告未披露 | ⚠️ 需补充口径（P1-2） |
| 分帧不冻结 UI / 512² 每步 ≤~80 ms @debug opt1 | 512² 属实；1024² step15 349 ms（报告自己列出）单步阻塞主线程 | ✅/⚠️ 已披露 |
| V0-13 未做（程序化替身）、UI 后端 CPU 纹理、缺面板/神力/音频/中文字体、存档仅地形+位置 | 与代码一致；但 §8 V0-03 行仍写“F5 经 wb_save 写…Continue 读档恢复” | ⚠️ 与 P0 矛盾 |
| 依赖说明（wb_world 需 R0/CI 裁决） | 属实；但未明说 CI `deps` job 当前会 FAIL | ✅ 补一句即可 |
| metrics JSON 内容 | `shots[].path` 为绝对路径 `E:/新worldbox项目调查/game-worktrees/i5-first-screen/tests/screenshots\...`（混用斜杠） | ⚠️ P2：入库应相对路径 |

---

## 3. 问题清单

### P0（阻塞合并/阻塞可玩）

| ID | 问题 | 证据 | 修复 |
|---|---|---|---|
| **P0-1** | **F5 存档必失败**：`GameSession::save_to` 未设 `meta.highwater[0]`，`SaveBuilder::build` 对 `last.id(48) > highwater[0](0)` 返回 `InvalidInput` → 任何有人口世界 F5 都失败，磁盘 Continue 不可达；报告 §0/§2/§8 声称“F5 保存可用/Continue 读档恢复”失实；无测试覆盖 | `crates/wb_app/src/session.rs:693-721`；`crates/wb_save/src/container.rs:240-247`；`crates/wb_save/src/world_hash.rs:233-255`；探针 `SAVE ERR: InvalidInput("entity id 48 exceeds highwater[0]=0")`；`docs/I5_FIRST_SCREEN_REPORT.md:11,45,85,160,164` | ① `save_to` 设 `meta.highwater[0] = max(entity ids)`（实测即可保存 1.34 MB + 读档恢复地形/tick/人口/位置）；② 加 `wb_app` save/load 往返测试（含 tick/位置/人口/地形）；③ 修正报告 V0-03/§0/§8 措辞（明确仅地形+tick+位置、DA-06 未满足、life/econ/ai/story 不持久化）；④ 正式方案随 V0-03 换真实段编码 |

### P1（合并前须修/须裁决）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-1** | `wb_app → wb_world` 违反 R0 `CRATE-13`/CI `check_direct_deps wb_app` → **CI `deps` job FAIL** | `crates/wb_app/Cargo.toml:20`；`.github/workflows/ci.yml` `check_direct_deps wb_app "wb_core wb_api wb_sim wb_save wb_render wb_mod wb_net wb_narrative"`；`docs/ARCHITECTURE.md:137` | 二选一（主进程裁）：① R0 v0.4 增边 `wb_app → wb_world`（只读 gen/map）+ `ci.yml` 白名单 + ARCH/DEV_STANDARDS 同步；② 短期先 ①，V0-02 合入后改经 `wb_sim::session`/`wb_api` 门面转出 `GenOutput/WorldMap` 并去掉直依赖 |
| **P1-2** | 模拟链路口径夸大/状态岛：`AiState` 32 个合成 actor ≠ 48 村民；`StoryState::with_default` 无事件；`EconState` 未绑名册；`ai_decisions=1600` 非村民决策 | `session.rs:433-434,562-566`；`wb_sim/src/ai/step.rs:248-300`；`wb_sim/src/story/mod.rs:177-188`；报告 §2/§5/§9 | 报告明确写“AI actor 为 AiState 内部 32 合成角色（未绑 roster）；story 无生产者/编年史空；econ 独立”；`tick` 指标旁注驱动清单；后续由 V0-02 `SimSession`/V0-06/V0-17 收口 |
| **P1-3** | 默认可玩构建仍是 DemoWorld 冒烟（`bevy_view` 默认关；无 feature 时打印 smoke） | `crates/wb_app/Cargo.toml:46-48`；`main.rs:70-95`；`lib.rs:295,700` | 增设默认开的 `game`/`v0` feature 或 `default = ["bevy_view"]`（CI 用 `--no-default-features` 保持轻量）；`DemoWorld` 移入 `#[cfg(test)]`/`demo` feature；`--smoke` 保留但标测试 |
| **P1-4** | 首屏规格偏差：默认 512²/Continent（V0-P02/FHE 默认 1024²）；速度 `1/2/4`（V0-P04/FHE-T10 要 `1/2/5/10`，键 `1/2/3/4`，不得出现 4×）；`MAX_CATCHUP_TICKS=8`（V0-09 写 4） | `state.rs:106-115,399-405,482-505`；`screens/mod.rs` speed_rects；`ui/mod.rs:568-570`；`tick_clock.rs:9`；`AppConfig::default` | 默认改 1024²（可选 512²）、风格按 FHE 预设（Watershed 或文档确认）；速度档改 1/2/5/10 并更新 HUD/提示/键位/测试；`MAX_CATCHUP` 对齐 4 或在报告登记偏差 |
| **P1-5** | 无中文（全英文 5×7 ASCII）；无真实资产/动画/光照/天气（程序化 `FirstAtlas`；`wb_render::atlas`/`assets/art` 未接） | `ui/i18n.rs`、`ui/font.rs`、`atlas.rs`、`scene.rs`；`feat/i6-real-assets-a1` `9061d24`；报告 §8 V0-13/§9.2 | 按 V0-13/FHE 排期接入中文字体（Fusion Pixel/Noto 子集）与 `assets/art` + `wb_render::atlas`（AtlasMeta/AnimDefPlayer/SpriteRegistry）；至少先出中文文案表 + 真实 tiles/人物/图标切片；截图重录 |
| **P1-6** | 与在飞分支重叠：`feat/v0-14-input-script`（`session.rs` vs `session/mod.rs` E0761、input 双套类型、`lib.rs`/`main.rs`、`--screenshot-script` vs `--screenshot-dir`）；与 `v0-01`+`arch-sim-composition-root` 组合根重复；与 `v0-03`/`real-assets` 衔接 | `git show feat/v0-14-input-script:crates/wb_app/src/{input/mod.rs,session/mod.rs}`；`feat/arch-sim-composition-root:crates/wb_sim/src/session/mod.rs`；本分支 `src/session.rs`、`src/input/mod.rs`、`src/tour.rs` | 开 `merge-main`/`reconcile` 子任务：以 v0-14 `input/*` 为输入层唯一实现（本分支 `main.rs` 改用 `InputRouter`/`QueuedInputBackend`），`tour.rs` 与 `script` 合并；`session.rs` 改 `session/mod.rs` 并入 `SessionBridge/TickClock`；`GameSession` 改 `SimSession` 适配；统一 `--screenshot-dir` 与 `--screenshot-script` |
| **P1-7** | UI 抽象未闭合：Bevy 宿主写死 `CpuUiBackend`；`UiBackend` 缺 `hit_test/debug_rects`；`UiAction` 不在 `wb_api`、无 `Command` 通道；无 `BevyUiBackend`/egui、无 `PanelRegistry/WidgetRegistry`/Screen 栈；i18n 为函数表 | `ui/mod.rs:33-53`、`main.rs:151,306`、`state.rs:160,241`、`ui/i18n.rs` | 宿主改 `Box<dyn UiBackend<Output=...>>` 或泛型；`UiBackend` 增 `hit_test`/`debug_rects`（或文档化由 `UiFrame` 负责并登记）；`UiAction/Intent` 映射到 `wb_api::Command`（随 V0-07）；增 `bevy_ui`/`egui` 可选 feature 与 `BevyUiBackend` 占位；`PanelRegistry/WidgetRegistry` 随面板任务补 |

### P2（打磨/后置）

| ID | 问题 | 证据 |
|---|---|---|
| P2-1 | 新世界摘要 **`LAND 52P` 错字**（应为 `52%`；字体有 `%` 字形）—— 直接出现在交付截图 `02_new_world.png` | `screens/mod.rs:234` `"LAND {}P"` |
| P2-2 | 加载屏步骤名重复：`STEP 9/17  9 CLIMATE (CLIMATE)`（`STEP_NAMES` 自带序号+括号，UI 再 upper） | `screens/mod.rs:307-313`；`wb_world/src/gen/mod.rs:108` |
| P2-3 | 确定性模式 HUD 显示 `FPS 0  FRAME 0.0MS  TICK 0.00MS`，观感像坏掉；可改显示 `DET`/省略或截图模式用固定占位值 | `app_shell.rs:448-468`；截图 04/05/07/08/09/10 |
| P2-4 | 0.25× 概览缩略图 1 px/格放大 4× 块状、荒漠上青/绿河线像伪影；可做 2×2 主导生境+河流渐隐/概览色板 | 截图 `06_world_zoom_0_25.png`/`07_world_overview_fit.png`；`wb_render/src/tiles.rs:709-760` |
| P2-5 | 世界无聚落建筑/火堆/道路、无人物动画帧/朝向、无四时段 tint/阴影/天气/FX；`LightingUniforms` 算了未用；`build_chunk_mesh` 每场景为验证建一次网格 | `scene.rs:166-193`；`atlas.rs`；`main.rs` |
| P2-6 | 主菜单无存档仍显示 `ENTER: CONTINUE`（按 Enter 只给 NO SAVE FOUND）；无存档禁用按钮未给原因文案（仅灰色） | `ui/i18n.rs` `menu.hint`；截图 01；`state.rs:338-348` |
| P2-7 | `from_loaded` 用 `fallback_centers` 而非原生成站点；`saved` 为空仍 spawn 12×N 人；load 后 `state_hash` 不连续（DA-06 差距，随 V0-03） | `session.rs:397-426,769-788` |
| P2-8 | `state_hash` 为应用自定 64-bit（tick+life+econ+ai，不含 story/world），非 `wb_api::StateHash`/`wb_save::world_hash`；报告未注明 | `session.rs:673-681` |
| P2-9 | `Scheduler::from_builtin().expect(...)` 生产 panic 路径（可 `Result` 上抛） | `session.rs:435` |
| P2-10 | `GameSession`/`WorldData`/`AppRuntime` 字段全 pub，视图/外部可直接改模拟状态（违背只读边界） | `session.rs:333-364`、`app_shell.rs:42-96` |
| P2-11 | `walkable` 在 app 侧重写可行格规则（未走 `wb_path::PassGrid`） | `session.rs:154-161` |
| P2-12 | 窗口 resize 未处理（`rt.viewport` 固定 [1280,720]、`cursor_rt` 用实际 window，缩放/相机 rt_scale 失配）；无窗口缩放测试 | `main.rs:362-367`、`app_shell.rs:60` |
| P2-13 | 1024² debug 单步 349 ms 阻塞主线程一帧（交互加载会掉帧）；未做 release 基准/无 vsync 帧时间/0.5× 实例多档 P95 | 报告 §5/§9.6；`metrics` step_ms |
| P2-14 | metrics JSON `shots[].path` 写死本机绝对路径且斜杠混用；提交物应相对路径 | `tests/screenshots/v0_first_screen_metrics.json:32-41` |
| P2-15 | 缺测试：save/load（P0 漏网）、跨路径 hash 自动比对、Bevy 截图进 CI、1024²、相机锚点漂移、`from_loaded` 续跑 | `crates/wb_app/tests/screenshot_regression.rs`；`session.rs` |
| P2-16 | `audio` 仅有 trait+测试，Bevy 宿主未 emit（`NullAudioBackend` 未接）；`input::InputBackend` 未被 Bevy 交互使用（直接读 Bevy `ButtonInput`）；`game_view/mod.rs` 仅 re-export；`lib.rs` 旧 `DemoWorld/generate_atlas/build_scene` 与 `atlas.rs` 并存 | `audio/mod.rs`、`input/mod.rs`、`game_view/mod.rs`、`lib.rs` |
| P2-17 | 模块偏大（`main.rs` 901、`screens/mod.rs` 824、`session.rs` 796、`app_shell.rs` 749）；`screens/mod.rs` 4 屏合一建议拆 `screens/{main_menu,new_world,loading,world_hud}.rs` | 行数统计 |
| P2-18 | `wb_render::ui` 度量未复用（自建 `ui/font.rs` 5×7 + 文本宽度）；`UiRect` 用了但 `measure_text` 等未用，需说明或复用 | `ui/font.rs`、`ui/mod.rs` |

---

## 4. 合并/修复建议（给主进程）

1. **不在本分支直接合并**：先派 `fix-i5-first-screen-p0`（或由实现子进程补提交）修 **P0-1**（`meta.highwater[0]` + save/load 测试 + 报告修正）与 **P1-3/P1-4**（默认可玩 feature、默认 1024²、速度档 1/2/5/10、`MAX_CATCHUP=4` 或登记偏差）、**P2-1/2/3**（`52%`、步骤名、FPS 占位）——均为小改。
2. **主进程裁决 P1-1**：推荐 R0 v0.4 增边 `wb_app → wb_world`（只读 gen/map）+ `.github/workflows/ci.yml` `check_direct_deps wb_app` 白名单加 `wb_world` + `docs/ARCHITECTURE.md:137`/`docs/DEV_STANDARDS.md:50,54` 同步；中期（V0-02 合入后）再由 `wb_sim::session` 门面转出 `GenOutput/WorldMap` 去掉直依赖。
3. **合并路径**：先合 `feat/v0-01-wbapi-contracts` + `feat/arch-sim-composition-root` + `feat/v0-14-input-script`（或至少先定接口），再开 `merge-main`/`reconcile-i5-first-screen` 子任务：合并 `main`（当前 0 文本冲突）→ 按 §2⑥ 协调 `session/mod.rs`、input 单一真源、`GameSession→SimSession`、`--screenshot-dir`/`--screenshot-script` → 重跑 fmt/clippy（含 bevy_view）/test/10 图截图冒烟并对比 FNV。
4. **CI**：增可选 `bevy_view` job（`clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings` + `cargo test -p wb_app --features bevy_view --test screenshot_regression -- --ignored`，自托管 GPU runner 或 `continue-on-error` 先行）；把 headless 10 图双跑逐字节与跨路径 `state_hash` 比对纳入 `verify` 脚本。
5. **下一批任务**（对齐 V0）：`V0-03` 真实存档段编码（替换 `TestEntity`、DA-06）；`V0-12` HUD/工具栏/观察器/编年史/存档面板（当前仅最小子集）；`V0-13`/`i6-real-assets-a1` 真实资产 + 中文字体 + 动画/光照；`V0-07` 神力与 `CommandQueue`（`UiAction→Command`）；`V0-02/05` 火种 bootstrap/SimSession（去掉 app 侧 `spawn_population`/`movement_step` 胶水）。
6. **报告修订**（`docs/I5_FIRST_SCREEN_REPORT.md`）：§0/§2/§8 的 F5 存档表述改为“代码已接 `wb_save` 但当前因 highwater 未设会失败（已修/待修）”；§2/§5/§9 补充 AI actor 合成/story 零事件/econ 独立；§7 明说 CI deps 门禁当前会 FAIL；§4 指标加“本次复跑同量级”注；metrics JSON 路径改相对。

---

## 5. 证据索引

- 分支源码：`E:/新worldbox项目调查/game-worktrees/i5-first-screen/crates/wb_app/src/{session.rs,app_shell.rs,state.rs,main.rs,scene.rs,atlas.rs,raster.rs,headless.rs,tour.rs,metrics.rs,lib.rs}`、`ui/{mod,theme,i18n,font}.rs`、`screens/mod.rs`、`session/{bridge,tick_clock}.rs`、`input/mod.rs`、`audio/mod.rs`、`game_view/mod.rs`、`Cargo.toml`、`tests/screenshot_regression.rs`。
- 截图与指标：`E:/新worldbox项目调查/game-worktrees/i5-first-screen/tests/screenshots/{01_main_menu,02_new_world,03_loading,04_world_hud_z1,05_world_zoom_0_5,06_world_zoom_0_25,07_world_overview_fit,08_world_zoom_2_0,09_world_paused_z1,10_world_speed2_after_ticks}.png`、`v0_first_screen_metrics.json`、`i5_wbrender.png`。
- 报告：`E:/新worldbox项目调查/game-worktrees/i5-first-screen/docs/I5_FIRST_SCREEN_REPORT.md`。
- 依赖/契约：`E:/新worldbox项目调查/game/.github/workflows/ci.yml`（`check_direct_deps wb_app`）、`docs/ARCHITECTURE.md:137`、`docs/DEV_STANDARDS.md:50,54`；`wb_save/src/{container.rs:240-247,world_hash.rs:212-255}`；`wb_sim/src/ai/step.rs:248-300`、`story/mod.rs:177-188`；`wb_render/src/{camera.rs,tiles.rs:709-760}`。
- 对照分支：`feat/v0-14-input-script`（`6257bd1`，`crates/wb_app/src/{input/mod.rs,session/mod.rs,lib.rs,main.rs}`）、`feat/arch-sim-composition-root`（`050fb27`，`crates/wb_sim/src/session/**`）、`feat/v0-01-wbapi-contracts`（`45353a2`，`crates/wb_api/src/{session.rs,chronicle.rs,save.rs,content.rs}`）、`feat/i6-real-assets-a1`（`9061d24`，`assets/art/**`、`tools/art/**`）、`feat/v0-03-save-roundtrip`、`feat/i6-fonts-ui-assets`。
- 权威文档：`synthesis/blueprint/{V0_PLAYABLE_SLICE.md,FHE_ONBOARDING_SPEC.md,GAME_DEV_REQUIREMENTS.md}`、`synthesis/qa/arch-layering-u38.md` P0-6、`synthesis/qa/impl-review-{i5-wbrender,i5-atlas}.md`。
- 审校实跑日志/临时目录（已清理 worktree 与输出；target 保留）：`E:/rust/review-i5-logs/{clippy-ws.log,clippy-bevy.log,test-ws.log,merge-check.log,merge-test.log,bevy-build.log,bevy-run.log}`、`E:/rust/target-review-firstscreen`、`E:/rust/target-review-firstscreen-merge`。
- 审校未修改 `game` 仓库任何文件、未合并/推送/建分支；分支 worktree `git status --porcelain` 为空；临时 `_review-i5-first-screen`/`_review-i5-merge` worktree 已删除。

---

## 6. 修复复验（task `i5-first-screen-fix`，2026-12-18）

> 对象：worktree `E:/新worldbox项目调查/game-worktrees/i5-first-screen`，分支 `feat/i5-first-screen`（在 `e41b7fb` 之上追加修复提交；最终 commit 见分支 `git log`）。合并 `main` 快照：**`a84e261`**（合并提交 `3d7242d`，0 冲突）。任务期间 main 并发前进 `96a9a4a→9a12f0e→a84e261→959afe4→b26aa54`；后两者在 `wb_sim/src/lib.rs` 存在 `HazardKind`/`WeatherKind` 重复导出编译错误（非本分支引入），已回退该次合并并保持已验证的 `a84e261` 快照，待 main 修复后由 merge runner 重放。
> 环境：`CARGO_TARGET_DIR=E:\rust\target-firstscreen`；rustc/cargo 1.100.1；Windows 11 / RTX 3060 Laptop / Vulkan。

### 6.1 P0（1/1 已修并复验）

| ID | 修复与证据 |
|---|---|
| P0-1 F5 存档必失败 | `session/mod.rs::save_bytes` 设 `meta.highwater[0] = max(entity id)`（另设 `world_seed`/`tick`/`content_hash`，写 `meta_json(AppSaveMeta{seed,size,style,tick,population,state_hash})`），`save_to` 复用。实测：单测 `session::tests::t0_save_highwater_and_restore_hash_roundtrip`（`SaveReader::world_meta().highwater[0] >= max id`；`restore_from_bytes` 后 `tick/人口/实体表/state_hash` 与保存时逐一相等；续跑 20 tick 与连续会话哈希一致）与 `t0_save_to_file_and_restore_from_file`（真实落盘 >100 KB、坏档翻转 1 字节被拒）；集成测试 `crates/wb_app/tests/save_roundtrip.rs::t0_f5_save_then_exit_and_continue_restores_same_hash`（AppRuntime：512²/135 新世界→30 tick→`save_to`→丢弃运行时→新 AppRuntime 主菜单 `has_save`→`MenuContinue`→`Loading` 分帧 `LoadJob::restore_from_file`→世界：tick=30、人口/实体(id,x,y,hp)/`state_hash` 全等→再 20 tick 与连续跑哈希一致）。Continue 为 **WBSV 校验 + 确定性重演**（临时，V0-03 真实段编码替换；与 `SimSession::restore_from_bytes` 同思路；512² ~0.3–0.4 s、1024² ~1.2 s，交互走 Loading 分帧）。报告已如实改写“F5 可用/已测”与存档范围（DA-06/WBH2 未满足），并披露 AI/story 口径。 |

### 6.2 P1（7 项：5 修复 + 1 缓解并披露 + 1 延后并披露）

| ID | 状态 | 复验要点 |
|---|---|---|
| P1-1 deps/CI | **已修** | `scripts/check_deps_gate.sh` 按主进程 D44 放行 `wb_app → {wb_core,wb_api,wb_world,wb_sim,wb_save,wb_data,wb_path,wb_render,wb_headless,wb_mod,wb_net,wb_narrative}`，保留反向禁止边与 `wb_script` 保留名；`cargo tree --no-default-features`；实跑 `bash scripts/check_deps_gate.sh` 通过。`docs/ARCHITECTURE.md`/`docs/DEV_STANDARDS.md`/`ci.yml` 同步。 |
| P1-2 模拟口径 | **已修（缓解+披露）** | `AiState::new(seed, life.roster.alive_count(), 1, 16)`（metrics `ai_actors=48 == population`、`ai_decisions=2400=48×50`）；`StoryConfig{ambient_period_ticks: AMBIENT_PERIOD_TICKS(100)}`：单测 `t0_ai_actors_bound_to_roster_and_story_produces_events` 断言 400 tick 后 `story_event_count()>0` 且 `chronicle_len()>0`（50 tick 截图巡演 `story_events=0`，首条最早 tick 100）；`state_hash` 纳入 `story.state_fingerprint()` 并注明非 WBH2；报告披露 AiActor 属性仍为 splitmix 合成、未逐人绑定 `PersonId`、econ 未绑名册/位置、未接 main 的 V0-17 `SimChronicle`。 |
| P1-3 默认可玩构建 | **已修** | `crates/wb_app/Cargo.toml` `default=["bevy_view"]`；CI clippy/test/nextest 与 deps 门禁加 `--no-default-features`；`DemoWorld/run_smoke` 仅 `--smoke`/轻量构建/测试夹具。 |
| P1-4 首屏规格 | **已修** | 默认预设 `1024²/Watershed/3271`（`NewWorldConfig::default`、`AppConfig::default().size`、`NewWorldVm/WorldHudVm::default`）；速度 `1/2/5/10`（键 1/2/3/4，`HudSpeed(4)` 被拒，HUD 5 按钮 暂停/1X/2X/5X/10X，`InputAction::Speed1/2/5/10`，`SPEED_LEVELS` 来自 `wb_api::session`）；`.` 逐步（`AppKey::Period`→`Intent::StepOnce`，暂停下走 1 tick 并保持暂停）；`MAX_CATCHUP_TICKS = wb_api::session::MAX_CATCHUP = 4` 并有单测。 |
| P1-5 中文/真实资产/动画/光照 | **未修（延后，如实披露）** | `feat/i6-real-assets-a1`/`feat/i6-fonts-ui-assets` 不在 main；报告 §9.1 明确列为 V0-13 硬缺口，不虚报完成。 |
| P1-6 在飞分支重叠 | **已修（合并部分）** | merge main 至 `a84e261` 0 冲突；`session.rs → session/mod.rs` 目录模块已消除与 v0-14 `session/mod.rs` 的 E0761；v0-14 仍未合 main，输入层/`tour.rs` 合并约定写入报告 §9.5。 |
| P1-7 UI 抽象 | **已修（核心）** | `wb_api::ui::{UiAction, WorldStyle}`（`wb_app::state` 重导出 + `WorldStyleExt`）；`UiBackend: Send + Sync` 增 `hit_test`/`debug_rects`（`UiDebugRect`，默认委托 `UiFrame`，`NullUiBackend` 单测覆盖）；Bevy `BevyRes.ui_backend: Box<dyn UiBackend<Output=Vec<u8>>>`、headless `run_headless_with(..., &mut dyn UiBackend<...>)`；`Intent::control()`→`SessionControl`（对齐 `wb_api::session::GameSession::{set_speed,set_paused,request_step}`）；`NullAudioBackend` 在 `AppRuntime` 实际接线。仍开放：egui/bevy_ui feature、`PanelRegistry/WidgetRegistry`/Screen 栈、i18n 数据表。 |

### 6.3 P2（修/部分修 11 项；Open 7 项）

已修：P2-1（`LAND {}%`，截图 02 显示 `LAND 58%`）、P2-2（`display_step_name`，截图 03 `STEP 9/17  CLIMATE`）、P2-3（确定性模式 HUD `DET TILES`/`DETERMINISTIC`，截图 04）、P2-6（无存档底部提示 `N: NEW WORLD  ESC: BACK  (NO SAVE TO CONTINUE)`，截图 01）、P2-8（`state_hash` 口径注明 + 含 story）、P2-9（`Scheduler::from_builtin` 改 `Result` 上抛）、P2-12（窗口 resize 同步 viewport/相机）、P2-14（metrics 相对路径 `tests/screenshots/…`）、P2-16（音频 Null 接线；Bevy 输入仍轮询并声明）、部分修：P2-7（`centers_from_saved` + 正常读档走重演；`from_loaded` 仅旧档兜底）、P2-15（新增 save/load 单测×2+集成×1、AI/story、速度/逐步/control、UiBackend、音频、步骤名/默认预设、路径规范化测试；`screenshot_regression` 默认 feature 下实跑通过；跨路径 hash 自动化/Bevy CI/1024² 专项仍缺）。Open：P2-4 概览缩略图、P2-5 建筑/动画/光照/天气、P2-10 字段全 pub、P2-11 `walkable` 未走 `PassGrid`、P2-13 1024² debug 单步 ~326 ms 阻塞、P2-17 `screens/mod.rs` 未拆、P2-18 未复用 `wb_render::ui` 度量。

### 6.4 实跑门禁与产物（修复后）

- `cargo fmt --all -- --check`：通过。
- `cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings`：通过；`cargo clippy -p wb_app --all-targets --locked -- -D warnings`（默认 `bevy_view`）：通过。
- `cargo test --workspace --no-default-features --locked`（合并 `a84e261` 后）：**1788 passed / 0 failed / 12 ignored**（`wb_app` lib 44 + 集成 `save_roundtrip` 1；`wb_headless` full_stack 随 main `GEN_VERSION=3` 金值通过）。
- `cargo test -p wb_app --locked`：44 lib + 1 集成 passed，1 ignored；`cargo test -p wb_app --locked --test screenshot_regression -- --ignored`：1 passed（seed 135/512/10 tick，PNG 1280×720、310,522 B、`state_hash=d1cb385228c2a4d9`、991 实例/3 DC）。
- 截图重录（默认预设 1024² Watershed，`wb_app --seed 3271 --ticks 30 --screenshot-dir tests/screenshots --metrics tests/screenshots/v0_first_screen_metrics.json`）：10 张 1280×720（24,529 / 29,545 / 21,769 / 257,162 / 942,938 / 42,730 / 669,485 / 91,660 / 257,309 / 256,424 B；FNV 见报告 §4）；`gen_ms=1237.6`、`load_ms=1242.0`、`tick_avg=0.0263 ms (max 0.1543)`、`pop=48`、`settlements=4`、`ai_actors=48`、`story_events=0`、`ai_decisions=2400`、`instances=999`、`DC=3`、`state_hash=6d2e8d03cb51f90e`、`content_hash=30067415…f8ea4`、`avg_frame=9.55 ms / 104.7 FPS`；`shots[].path` 为相对路径。
- `bash scripts/check_deps_gate.sh`：通过（D44 白名单；`--no-default-features`）。

### 6.5 复验结论

- **P0 已清零**：F5 存档真实可用（highwater 已修）、存档→退出→Continue 读回 `state_hash`/tick/人口/实体一致且续跑一致（单测+集成测试断言），报告失实表述已改写并补充 AI/story 现状披露。
- **P1**：除 P1-5（中文字体/真实美术/动画/光照，属 V0-13 资产任务，已如实延后披露）外，P1-1/2/3/4/6/7 已修复并复验；P1-2 为“绑定+披露”级缓解（AI actor 属性合成、story 原型事件、未接 V0-17 `SimChronicle`），后续由 V0-02/06/17 收口。
- **P2**：18 项中修/部分修 11 项，其余 7 项登记 Open。
- **合并性**：与已验证的 main 快照 `a84e261` 合并 0 冲突且全部门禁/测试绿；`v0-14-input-script` 未在 main，`session.rs→session/mod.rs` 已预解 E0761，`input/*`/`tour.rs` 协调列入后续。注意：main 最新 `959afe4`/`b26aa54` 自身在 `wb_sim/src/lib.rs` 有重复导出编译错误（非本分支引入），merge runner 需待 main 修复后再重放合并。
- 建议：**可合并**（在 main 修复 `wb_sim` 重复导出后由 merge runner 重放 `main → feat/i5-first-screen` 并跑 CI 三门禁）；P1-5 按 V0-13 排期。
