# V0-12 HUD / 工具栏 / 观察器 / 编年史 / 存读档面板 · 独立审校报告（任务 `review-v0-12-hud-panels`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/v0-12-hud-panels`，分支 `feat/v0-12-hud-panels`，commit `1bf13e7`（父 `e41b7fb` = `feat/i5-first-screen` 旧基线；单提交）。`git diff e41b7fb..1bf13e7 --stat`：**34 文件 / +6436 −474** —— `crates/wb_app/src/**`（新增 `hud/{mod,top_bar,bottom_bar,speed_bar,toast,minimap}.rs`、`panels/{mod,inspector,chronicle,save_load,power_picker}.rs`、`ui/{powers,toast,widgets}.rs`；扩展 `app_shell.rs`、`state.rs`、`session.rs`、`screens/mod.rs`、`ui/mod.rs`、`ui/i18n.rs`、`raster.rs`、`tour.rs`、`headless.rs`、`lib.rs`、`main.rs`）、`tests/screenshots/v0_12_01…07_*.png` + `v0_12_hud_metrics.json`、`docs/V0_12_HUD_PANELS_REPORT.md`；**零新第三方依赖**（`Cargo.toml`/`Cargo.lock` 未改）、未触碰 `wb_render`/`wb_sim`/`wb_save`/`wb_world`。
> **基线/主线变化**：本分支基于 `feat/i5-first-screen @ e41b7fb`（审校时 `feat/i5-first-screen` 已推进到 **`f4613f4`** = `46b9f3e`（first-screen P0/P1/P2 修复 WIP）+ merge main；未审校/未合）。审校时 `main` 已前进到 **`959afe4`**（依次合入 V0-01、`9a12f0e` hash single-source、V0-05 `5d1bc45` session bootstrap、V0-17 `959afe4` chronicle feed）。
> 权威依据：`V0_PLAYABLE_SLICE.md` V0-11/V0-12 行与 §2/§3、`FHE_ONBOARDING_SPEC.md`（首分钟/3 次点击/ONB）、`GAME_DEV_REQUIREMENTS.md` UI-SCR-04/05/06/09/12/15、`synthesis/qa/arch-layering-u38.md` P0-6、`synthesis/qa/impl-review-i5-first-screen.md`（P0/P1 清单）、`docs/I5_FIRST_SCREEN_REPORT.md`、`docs/V0_12_HUD_PANELS_REPORT.md`、`synthesis/qa/content-ui-strings-audit.md`。
> 审校方式：只读审查全部新增/改动源码、测试、报告与 7 张截图（Read PNG 目检）；在临时 `--detach` worktree 实跑 fmt / clippy / test / Bevy 截图复现 / headless 确定性；试合并到 `main` 与 `feat/i5-first-screen`（临时 worktree，审校后已 `git worktree remove --force` 清理，临时 target 已删）；未修改分支源码、未合并/推送、未做 git 写操作、未访问 `repos/`。
> 环境：rustc/cargo 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-review-v012`；Windows 11 / RTX 3060 Laptop / Vulkan；审校时 `main=959afe4`、`feat/i5-first-screen=f4613f4`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），不可按现状直接合并到 main｜总评 7.5 / 10｜P0×0、P1×5、P2×14。**

本分支在 first-screen 的 `UiState → UiFrame → UiBackend(CpuUiBackend→Bevy 精灵)` 骨架上补齐了 **V0 最小可玩 UI**，且**核心数据源全部为真实数据、不造假**：

- **观察器**：真实 `LifeState` 个体（`sess.life.roster`）→ 13 字段 + 4 需求条 + 健康条 + LOCATE/FOLLOW；缺失字段（name/reason/target）显式记入 `InspectorVm.missing_fields` 并用占位符（但 `—` 字形不可渲染，见 P2-1）。
- **编年史**：真实 `wb_sim::story::EventLog`（`StoryState.log`）；`GameSession` 写入 Genesis + 16 类 `LifeEvent → HistoryEvent` 映射（经 `append_checked` + `promote_event`）；240 tick 实跑 37 条（截图 `CHRONICLE (37)`），4 档过滤/滚动/选中/定位可用；模板为内置英文表（17 条），诚实标注待 V0-17。
- **存读档**：真实 `wb_save` 写入/读取；`save_to` 已修 first-screen P0（`meta.highwater[0] = max entity id`，`session.rs:818`）；实跑 512²/240t 存出 1,343,513 B 并被 `SaveReader` 解析为 `SLOT/SEED/SIZE/TICK/DATE/POP/ENT/BYTES`（截图 05 真实值）；损坏存档红字 + 禁用 LOAD + 世界屏内失败留在世界；读取后 `state_hash` 不连续已在报告与测试中**如实标注**（`life/econ/ai not persisted (minimal save)`）。
- **神力/投放**：仅预览 + 诚实「待 V0-07 接线」toast（`RAIN: POWER PIPELINE PENDING (V0-07)` / `PLACE PIPELINE PENDING (V0-07)` / `INVALID: WATER` / `REFUSED: NOT ON LAND`），测试断言 **`state_hash` 前后不变**（`app_shell.rs:1676,1702,1723`）——无假效果。
- **速度条/暂停/逐步**：`1X/2X/5X/10X` + 暂停/逐步 + 实测倍率（确定性模式 `ACH --`）；键位 `1/2/3/4` = `1/2/5/10×`（FHE 口径）；真实改变 `AppState.speed/paused` 并驱动 `TickClock`/`step_ticks`。
- **小地图**：真实 `bake_thumbnail` 缩略图（`Arc` 缓存）+ 相机 `visible_world_rect` 2 px 视口框 + 点击跳转（`minimap_to_world` 纯函数 + 测试）。
- **toast**：`ToastQueue` 同屏 ≤3、普通 30 tick / 高优先 60 tick、50 tick 同文去重、逻辑 tick 到期（确定性）；单测 + 运行时测试覆盖。
- **Esc 语义栈**：①取消神力/投放工具并关面板 → ②取消跟随/非默认观察工具 → ③关面板 → ④清选中 → ⑤回主菜单；状态机测试覆盖完整序列。
- **UI 抽象增量**：新增 `Panel`/`PanelRegistry`（4 面板可替换，单测用 `CustomPanel` 覆盖 `SaveLoad`）、`ScreenRegistry` 注册面板、`UiModel = UiState` 别名、`ui/powers.rs` 12 项内置表、`ui/toast.rs`、`ui/widgets.rs`、`i18n` 扩展为 `Lang{En,Zh}` + `t/zh/tr` + `ALL_KEYS` **198 键**（中英一一对应、单测校验）、`InputMap` 扩展 I/T/P/G/F5/Period/3=5×/4=10×。
- **复核全绿**：`fmt` exit 0；`clippy --workspace --all-targets --locked -D warnings` exit 0；`clippy -p wb_app --features bevy_view --all-targets --locked -D warnings` exit 0（2m56s）；`cargo test -p wb_app --locked` **55 passed / 0 failed**；`--features bevy_view` 同 55 + 1 ignored；`cargo test --workspace --locked` **1204 passed / 0 failed / 5 ignored**；Bevy 截图脚本复跑 **7/7 PNG 与提交物逐字节一致**（同 `--save-path` 文件名；`state_hash=00dd8e8aeca44fa5` 与报告一致）；headless 两跑逐字节一致；ignored Bevy 截图回归 1 passed。

**但不可按现状直接合并**（详见 P1-1/P1-2）：

1. **与 `feat/i5-first-screen`（现 `f4613f4`，first-screen-fix WIP）合并必冲突**：`app_shell.rs / main.rs / screens/mod.rs / session/mod.rs / state.rs / ui/mod.rs` **6 文件 25 个冲突 hunk**（含 state.rs 327 行大 hunk、screens/mod.rs 238 行大 hunk）；两处**语义级冲突**（first-screen-fix 把 `UiAction`/`WorldStyle` 迁到 `wb_api::ui`，本分支在 `wb_app::state` 上加了 20 个新变体且携带 `PowerId/PanelId/ObserveTool/PlaceTool/ToolGroup/ChronicleFilter`；first-screen-fix 把 `Intent::LoadWorld` 改为分帧 `LoadJob::restore_from_file`，本分支改为同步 `GameSession::load_from` + 世界内错误留面板）。**若用本分支一侧覆盖，将丢失 first-screen-fix 的全部 P0/P1 修复**（默认 1024²/Watershed、速度 1/2/5/10 拒绝 4×、`bevy_view` 默认开启、`UiBackend::hit_test/debug_rects`、DET 读数、分帧读档、AI-roster 绑定、`session/mod.rs` 拆分）；若取 fix 一侧，则丢 V0-12 面板/HUD。必须做 `reconcile-v0-12`。
2. **对 `main`（`959afe4`）文本合并干净**（仅 `Cargo.lock`、`lib.rs` 自动合并），在临时合并副本补掉 main 自身编译红（见下）后 `cargo test -p wb_app --locked` **55 passed**；但 main 的 `scripts/check_deps_gate.sh:116` 白名单仍不含 `wb_world` → 合并到 main 会使 **deps gate FAIL**（D44 仅同步在 first-screen-fix 分支）；且 main 已合入 **V0-17 编年史生产者/模板（zh/en）** 与 **V0-05 bootstrap**，本分支自建的编年史映射/硬编码英文模板与 app 侧 `spawn_population` 成为**第二套真源**（P1-2）。
3. **main `959afe4` 当前自身编译红**：`crates/wb_sim/src/lib.rs:64,123` 重复 re-export `HazardKind`/`WeatherKind`（V0-17 merge 引入，与本分支无关）；临时副本删除重复导入后即可编译并通过 55 测试。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 功能真实性与“不造假” | 8.6 | 观察器/编年史/存读档/小地图/速度条均为真实 sim/story/wb_save/render 数据；神力/投放仅预览 + 诚实待接线 toast 且 `state_hash` 不变；存档 highwater P0 已修；读档不连续已如实标注。 |
| 2. 画面/截图观感（U40） | 7.0 | 黄铜/珐琅像素 UI 统一、英文可读、面板信息密度合适；程序化占位美术（无真实资产/动画/光照）、无中文、**面板遮挡小地图**（02/03/04 可见残缺小地图）、缺失字段占位空白、提示条 `1 2 4: SPEED` 过时、确定性截图 `FPS 0`。 |
| 3. UI 抽象（arch P0-6） | 7.2 | 新增 `PanelRegistry`/`ScreenRegistry`/`UiModel`/198 键 i18n/`InputMap`/Theme 9 令牌；但 Bevy 宿主写死 `CpuUiBackend`、`UiBackend` 仅 `render`、`UiAction` 未入 `wb_api`、无 `wb_api::Command` 写通道、`InputMap` 宿主未用、`Lang::Zh` 不可达、`WidgetRegistry` 缺位。 |
| 4. 代码质量/分层 | 7.8 | `#![forbid(unsafe_code)]`、0 TODO、生产 `expect` 7 处均为不变量/checked（无新增 unwrap/panic）；模块偏大（app_shell 1851、state 1451、ui/mod 1216）；`GameSession`/`AppRuntime` 字段全 pub；组合根与 main `SimSession` 重复；`state_hash` 仍为应用自定 64-bit。 |
| 5. 测试有效性 | 7.8 | 55 项真实测试（含 512² 生成 + 240 tick 端到端、点选、存读档往返/损坏/无会话、神力/投放 hash 不变、小地图、headless 双跑逐字节、Bevy 截图 `#[ignore]` 可跑）；**删除了 3 个既有 screens 测试**（未在报告披露）；无 UI 性能实测。 |
| 6. 与 main / first-screen-fix 合并兼容 | 6.2 | 对 main 文本 0 冲突、补 main 自身编译红后 55 测试通过；但 main deps gate 缺 D44、main 自身编译红、与 first-screen-fix 6 文件 25 hunk 冲突且有丢修复风险、与 main V0-17/V0-05 双源重复。 |
| 7. 报告一致性 | 7.2 | 截图指纹/字节/state_hash/测试数/fmt/clippy/test/无头确定性/7 图复现基本全部核实；但 §4「仅重写 1 个既有测试」失实（实删 3 个）、§1「ALL_KEYS 约 230」实为 198、Bevy 05 图逐字节依赖 save 文件名、未提 main V0-17/V0-05 已合后的双源。 |
| 8. 可玩性（V0/FHE 首屏） | 7.0 | HUD 三组工具栏/速度条/观察器/编年史/存读档/小地图/Esc 栈全部可操作；神力/投放未执行（V0-07）、默认仍 512²、仍接受 4×、240 tick 后 48→16 人（编年史全是死亡/继承）、无中文/真实资产。 |
| **总评** | **7.5 / 10** | **有条件通过；先定稿并合并 first-screen-fix，再做 `reconcile-v0-12`（把 hud/panels/ui 新模块迁到 fix 的 state/session/ui 结构上）→ 重跑门禁 → 再合 main。** |

---

## 1. 独立复核结果（实跑）

| 命令 / 探针 | 结果 |
|---|---|
| `git status --porcelain`（v0-12 worktree） | 空（审校未改任何文件） |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0（1m20s） |
| `cargo clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings` | exit 0（2m56s） |
| `cargo test -p wb_app --locked` | **55 passed / 0 failed / 0 ignored**（4.87s；含 3 个 512² 运行时端到端测试与 headless v0.12 测试） |
| `cargo test -p wb_app --features bevy_view --locked` | **55 passed / 0 failed**；`tests/screenshot_regression.rs` 1 ignored（需 GPU/窗口） |
| `cargo test -p wb_app --features bevy_view --test screenshot_regression --locked -- --ignored` | **1 passed**（seed 135/512/10t → 319,892 B PNG 1280×720，`state_hash=d37864134733a2b0`） |
| `cargo test --workspace --locked` | **1204 passed / 0 failed / 5 ignored**（44 个 result 行；分支基于旧基线 e41b7fb，故总数少于 main 的 1700+） |
| Bevy 截图脚本复跑 `wb_app --seed 3271 --size 512 --style continent --ticks 30 --screenshot-script hud --screenshot-dir <tmp> --save-path <tmp>/bevy_slot1.wbsv --metrics <tmp>/m.json` | exit 0；**7/7 PNG 与提交文件逐字节一致**（412167/391996/396645/392597/384445/411358/304970 B；FNV 全部吻合）；`state_hash=00dd8e8aeca44fa5`、`content_hash=70132c86…ae666d1a`、`pop=16`、`ticks=240`、`gen_ms=250.6`（报告 254.6）、`tick_avg=0.0110`（报告 0.0114）、`fps=151.1`（报告 145.9）——同量级。注：首次用 `--save-path slot1.wbsv` 时仅 `v0_12_05_save.png` 差 190 B（SLOT 行显示存档文件名 `SLOT1.WBSV` vs `BEVY_SLOT1.WBSV`），换回 `bevy_slot1.wbsv` 即 7/7 相同。 |
| headless 双跑 `wb_app --headless --seed 3271 --size 512 --style continent --ticks 30 --screenshot-script hud --screenshot-dir <tmp> --save-path <tmp>/slot1.wbsv` | 两次 exit 0；**7 张 PNG 两跑逐字节相同**且互异；`state_hash=00dd8e8aeca44fa5`；真实存档 1,343,513 B 可被 `SaveReader` 解析；`population=16`、`settlements=4`、`ai_decisions=7680`、`treasury_q12=196608`、`food_stock=179` |
| 提交物指纹核验（Python FNV-1a64 重算） | `v0_12_hud_metrics.json` 中 7 条 `bytes`/`fnv1a64` 与磁盘 PNG **全部一致** |
| `git diff e41b7fb..1bf13e7 --stat` | 34 文件 +6436 −474；`Cargo.toml`/`Cargo.lock` 无 diff；`wb_render`/`wb_sim`/`wb_save`/`wb_world` 无 diff |
| 源码扫描（非测试） | 0 unsafe（`lib.rs:28`/`main.rs:8` `#![forbid(unsafe_code)]`）；0 TODO/FIXME；`unwrap` 仅测试；生产 `expect` 7 处：`app_shell.rs:432,747`、`headless.rs:42`、`main.rs:544,589`、`panels/mod.rs:76`、`session.rs:440`（均 checked/不变量，`Scheduler::from_builtin().expect` 继承自 first-screen） |
| 试合并 `main`（`959afe4`）← `1bf13e7`（detached worktree + `--no-commit`） | **文本 0 冲突**（仅 `Cargo.lock`、`lib.rs` 自动合并）；`cargo test -p wb_app --locked` 首次失败于 **main 自身** `wb_sim/src/lib.rs:64,123` `HazardKind`/`WeatherKind` 重复 re-export（E0252，与本分支无关）；在临时副本删去重复导入后 **55 passed / 0 failed**（3.05s） |
| 试合并 `feat/i5-first-screen`（`f4613f4`）← `1bf13e7`（detached worktree + `--no-commit`） | **6 文件 25 个冲突 hunk**：`app_shell.rs`×5、`main.rs`×1、`screens/mod.rs`×5、`session/mod.rs`×5（重命名+修改）、`state.rs`×4、`ui/mod.rs`×5；`ui/i18n.rs`、`headless.rs`、`lib.rs` 自动合并 |
| 依赖门禁 | 分支无 `scripts/check_deps_gate.sh`（旧基线）；`main@959afe4` 的脚本 `A["wb_app"]` 不含 `wb_world` → 合并后 deps gate FAIL；`feat/i5-first-screen` 的脚本已按 D44 放行 `wb_app → 下层 crates` |

---

## 2. 检查项逐条结论

### ① 功能真实性与“不造假” —— **PASS（核心数据全真；诚实占位）**

| 子项 | 证据 | 结论 |
|---|---|---|
| 观察器数据源 | `app_shell.rs:841-954 build_inspector_vm` 读 `sess.life.roster.get(PersonId)`：`sex/born_tick(age_years)/cell/needs/health_q12/mood/home/settlement`；`ACTION` 由 `sess.moved_this_tick`（`movement_step` 真实移动）→ `WALKING/IDLE`；`missing_fields` 记录 `name/reason/target`；截图 02：`PERSON #1 MALE 26 Y ADULT WALKING HEALTH 19% MOOD 500/1000 POS 296,35 HOME HH #1 SETTLE SET #1` + 4 需求条 + 健康条 | **真实**；`name/reason/target` 缺失已诚实标注（V0-06/V1 待接） |
| 观察器点选 | `click_world`（`app_shell.rs:742-777`）3 格 Chebyshev 内最近存活实体（按稳定 ID 升序确定），打开 Inspector；测试 `t0_runtime_v012_observer_chronicle_toasts_and_step:1525-1538` 相机对准实体格心 → RT 中心点击 → 选中并打开 | **真实** |
| 编年史数据源 | `session.rs:466-557`：`log_world_created`（`EventKind::Genesis`，importance 90）+ `drain_life_events_to_history`（`life.drain_events()` 16 类 `LifeEventKind` 映射 → `HistoryEvent::new(tick, kind, actors, place)` → `log.append_checked` + `chronicle.promote_event`）；`panels/chronicle.rs:186-205 collect_rows` 读 `story.log.iter_ordered()` 倒序 + 过滤；240 tick 实跑 **37 条**（Genesis + 继承/死亡），截图 03 `CHRONICLE (37)`、`DETAIL: PERSON #41 INHERITED`、`CELL 415,99` | **真实**（`wb_sim::story` 账本，非硬编码列表）；但 `story` 不入 `state_hash`（与 first-screen 相同） |
| 编年史过滤/滚动/选中/定位 | 4 档 `ChronicleFilter` → 32 `EventCategory` 分组（`filter_matches`）；9 行/页；`ChronicleScroll`；`ChronicleSelect(id)` 高亮；`ChronicleLocate` 按 `event_id` 查 `EventLog` 取 `place` 居中相机（测试 `:1504-1511` 断言 Genesis 有 place 并定位）；空态 `NO ENTRIES YET` | **真实可用**；类别显示为原始 `as_str`（P2-3） |
| 存读档数据源 | `session.rs:800-830 save_to`：`WorldMeta::for_seed` + `tick` + `content_hash` + `highwater[0]=max(entity id)`（**已修 first-screen P0**）+ `SaveBuilder::new(&meta,&map).entities(&TestEntity{id,x,y,kind:1,hp})`；`app_shell.rs:62-128 read_save_meta` 用 `SaveReader::open → world_meta()/entities()/snapshot()` 真实解析 `SLOT/SEED/SIZE/TICK/DATE/POP/ENT/BYTES`；截图 05：`BEVY_SLOT1.WBSV / 3271 / 512X512 / 240 / Y1 AUTUMN D11 00:00 / POP 16 / ENT 16 / BYTES 1343513 / SAVED` + toast `WORLD SAVED: 1343513 BYTES` | **真实**；`state_hash` 读档后不连续（仅地形+tick+位置），测试 `:1797-1801` 断言 `assert_ne!` 并注明 `minimal save`，报告 §2.5/§7.6 如实 |
| 存读档错误路径 | 文件不存在 → `NO SAVE FILE`、`can_load=false`；损坏 → `parse_error` 红字 + 禁用 LOAD；世界屏内读档失败留在世界 + 面板 `LOAD FAILED: …` + toast；无会话保存 → `NO WORLD TO SAVE` + toast；F5 走 `AppKey::F5 → Intent::SaveWorld → save_game`（统一通道，旧的直写已移除） | **真实**（测试 `:1748-1850` 覆盖） |
| 神力/投放“不造假” | `click_world`（`app_shell.rs:691-777`）：选中神力 → `power_preview_at` 校验（Land 目标 `walkable`；越界 `INVALID: OUT OF BOUNDS`；否则 `LAND OK`）→ 合法 toast `{name}: POWER PIPELINE PENDING (V0-07)`、非法 `{name}: INVALID: WATER`；投放同理 `PLACE PIPELINE PENDING (V0-07)` / `REFUSED: NOT ON LAND`；**不改任何模拟状态**（测试 `:1668-1676,1700-1702,1720-1723` 断言 `state_hash` 不变）；`ui/powers.rs` 12 项表注释明确“待接 content/powers.ron”；截图 04 描述 `RAIN: BRING RAIN OVER AN AREA (V0-07 PENDING)`、副标题 `V0 SUBSET 12 / CONTENT PENDING` | **诚实、无假效果**（`pwr.hint` "CLICK TO CAST" 措辞略误导，P2-5） |
| 预览圈 | `hud/mod.rs:72-98 draw_power_preview`：`Ring`（合法珐琅高光 / 非法警示红）+ 中心 3×3 落点 + 标签；`raster.rs draw_ring` 真实离屏圆环（单测像素断言）；半径 `radius × px_per_cell` 夹 `[6,72]` RT px | **真实** |
| 速度条/暂停/逐步 | `speed_bar.rs` 6 键（`||`/`>|`/`1X/2X/5X/10X`）+ `SPEED nX ACH 0.xxX`（暂停 `PAUSED ACH --`；确定性 `--`）；`state.rs:709-733` 改 `speed/paused` 产 `Intent::SetSpeed`（`AppRuntime` 中为 no-op，实际由 `advance_realtime` 读 state 驱动 `TickClock::advance`）；`HudStep` 未暂停先暂停 + `Intent::StepOnce` → `clock.step_once`/`step_ticks(1)`；键 `1/2/3/4`→`1/2/5/10×`（`state.rs:986-1017`）；测试 `:1599-1603` 断言逐步 +1 tick | **真实生效**；`HudSpeed` 仍接受旧 `4`（P2-4） |
| 小地图 | `hud/minimap.rs`：88×88（`546..634 × 228..316`），`world_to_minimap/minimap_to_world/viewport_rect_in` 纯函数 + 单测；`app_shell.rs:262-273 ensure_minimap_cache` 从 `sess.world.thumbnail()`（`bake_thumbnail` 真实缩略图）烘一次 `Arc` 缓存；`raster.rs draw_minimap` 最近邻缩采样 + 2 px 视口框 + 边框（单测像素断言）；点击 `MinimapClick → Intent::MinimapJump → minimap_jump_at` 居中相机（运行时测试 `:1731-1743` 断言跳到世界中心 ±96 px；外部返回 false）；截图 01/07 视口框真实反映 16 px/格与 FIT 全图 | **真实联动**（静态缩略图缓存，无拖动，open 已认） |
| toast | `ui/toast.rs`：`MAX_TOASTS=3`、普通 30 tick / `priority>=4` 60 tick、50 tick 同文去重、`expire(now)`；`app_shell.rs` 在 `step_ticks`/`advance_realtime` 用 `sess.tick` 驱动；世界就绪/保存/读档高优先，拒绝/提示普通；截图 05/06 `WORLD SAVED: 1343513 BYTES`；单测 2 项 + 运行时测试 `:1604-1619` + 渲染测试“4 条只画 3 条” | **真实**；暂停时 tick 不走 → toast 不消失（P2-5） |
| Esc 语义栈 | `state.rs:893-922 escape_world` 五级；测试 `t0_panels_tools_groups_and_escape_semantics:1276-1344` 逐级断言（神力→取消+关面板；投放→取消；跟随→取消；面板→关；选中→清；→主菜单） | **真实**（与报告 §2.8 一致） |
| `state_hash` 口径 | 仍为 `GameSession::state_hash()` 应用自定 64-bit（tick+life+econ+ai，不含 story/world；`session.rs:781-788`），非 `wb_api::StateHash`/`wb_save::world_hash`（WBH2）；与本分支同输入（seed 135/512/10t）与 first-screen 一致 `d37864134733a2b0`，证明未改模拟口径 | **继承限制**（报告未重述；P2-11） |

**结论**：① **PASS**。未发现硬编码数据、空面板伪装或假神力效果；缺失/未接线项均以占位、`missing_fields`、`PENDING (V0-07)` toast 与报告 Open 诚实披露。

### ② UI 抽象（arch P0-6） —— **PARTIAL（有增量，未闭合）**

| P0-6 要求 | 本分支 | 结论 |
|---|---|---|
| `UiState`（ViewModel）/`UiModel` | `UiState` 扩展 `PanelsVm/InspectorVm/ChronicleVm/SaveVm/PowerPreviewVm/MinimapVm/ToastVm`；`pub type UiModel = UiState`（`ui/mod.rs:43`）；`AppRuntime::ui_state()` 只读投影 | ✅ |
| `UiFrame`/`DrawOp`/`UiHit` | 新增 `DrawOp::Ring`、`MinimapOp`、`UiFrame.minimap`；`hit_test` 后入优先、`action_at` 过滤禁用（`ui/mod.rs:741-752`） | ✅ |
| `UiBackend` trait + `NullUiBackend` | 仍仅 `fn render(&mut self,&UiFrame)->Output`（`ui/mod.rs:46-51`）；`NullUiBackend` 只计帧数；**无 `hit_test`/`debug_rects`**（first-screen-fix 已加，本分支未含）；Bevy 宿主 `ui_backend: CpuUiBackend` 写死具体类型（`main.rs:151,306`） | ⚠️ 继承 P1-7 |
| `ScreenRegistry`/`PanelRegistry`/`WidgetRegistry` | `Screen` trait + `ScreenRegistry::{register,register_panel,build}`；`Panel` trait + `PanelRegistry::{register,has,ids,build_active,v0_default}`（4 面板）；**无 `WidgetRegistry`**（按钮为 `ui/widgets.rs` 自由函数） | ✅ 面板/屏幕；⚠️ 控件注册表缺 |
| `Theme` | 9 令牌 + 19 字段 `Theme::default`（`ui/theme.rs`），无 `theme.ron`（open） | ✅（继承） |
| `I18n` | `Lang{En,Zh}` + `t()/zh()/tr()` + `ALL_KEYS` **198 键**（中英一一对应、测试校验 CJK/无重复/神力键在内）；但运行期 `t()` 固定英文、无 `Lang` 状态/设置入口、`zh()` 不可达；**编年史模板 17 条硬编码英文**、`PERSON #/HH #/SET #/Y/%` 等拼接文本不在键表；`hud.hint` 过时 | ⚠️ 表完整，接线与覆盖未闭合 |
| `InputMap` | `InputMap::first_screen` 扩展 Period/F5/I/T/P/G/Digit3→Speed5/Digit4→Speed10；`rebind`；测试；但 **Bevy 宿主不消费 `input_map`**（`main.rs:473` 直接 `map_key → apply_key`；`AppRuntime.input_map` 仅测试）；重复 `Escape→Back` + `Escape→Menu`（先注册优先）；`InputAction::Speed4` 死枚举；文档仍写 1/2/4 | ⚠️ 存在但未接线 |
| `UiAction → wb_api::Command` 唯一写通道 | 无：`UiAction` 在 `wb_app::state`（first-screen-fix 已迁 `wb_api::ui`）；`Intent::SetSpeed {..} => {}`（`app_shell.rs:367`，实际读 state）；神力/投放只 toast；无 `CommandQueue` 提交 | ⚠️ 继承（待 V0-07） |
| `wb_render::ui` 不承载屏幕逻辑 | 未改 `wb_render`；但自建 `ui/font.rs` 5×7 与 `ui/mod.rs` 文本度量（继承 P2-18） | ✅/⚠️ |
| 可替换后端 | `CpuUiBackend`（`raster.rs`）→ RGBA 纹理 → Bevy 精灵；`NullUiBackend`；换 egui/bevy_ui 仍需改宿主类型 | ⚠️ |

### ③ 截图观感（U40）与可读性 —— **PARTIAL（版式统一、可读；占位感仍在 + 2 处可见缺陷）**

逐张目检（1280×720，640×360 RT ×2 最近邻；7 张均 Read 实看）：

| 截图 | 观察 |
|---|---|
| `v0_12_01_hud` | 顶栏 `WORLD 3271 SEED 3271`（种子重复）/ `512 CONTINENT` / `Y1 AUTUMN D11 00:00` / `1X T240` / `POP 16` / `ENT 989 DC 3`；底栏三组 + 观察组 5 工具（LAYERS/PIN 禁用灰）+ 缩放 `-/+/FIT 16.0PX 100%` + 速度条 `1X 2X 5X 10X` + `SPEED 1X ACH --` + 右性能读数；小地图 88×88 + 视口框；提示条 **`WASD/DRAG: PAN WHEEL: ZOOM SPACE: PAUSE 1 2 4: SPEED F: FIT ESC: MENU`（过时）**；`FPS 0 FRAME 0.0MS TICK 0.00MS` 观感像坏掉；世界为程序化瓦片/色块小人（无建筑/动画/光照）。可读、层次清楚。 |
| `v0_12_02_observer` | 右侧 222 px 观察器：标题 `OBSERVER: PERSON #1`、13 字段、4 需求条 + 健康条、LOCATE/FOLLOW、X。**NAME/REASON/TARGET 右侧空白**（`—` 字形缺失，P2-1）；HEALTH 字段 `19%` vs 健康条 `20%`（P2-2）；**面板底部压住小地图，右下露出一截被切掉的小地图残片**（P1-5）。 |
| `v0_12_03_chronicle` | `CHRONICLE (37)` + 4 过滤 + 9 行（时间 + 类别 / 文本）+ 右侧 `^`/`v` 滚动 + 页码 + `DETAIL`/`LOCATE`/`CELL 415,99`。行头类别显示 **`LIFEFAMILY` / `LIFEDEATH`（无空格、技术串）**（P2-3）；内容全为死亡/继承（37 条无出生），首屏观感偏“墓地”；同样露出被切的小地图残片。 |
| `v0_12_04_powers` | `POWERS (12)` + `V0 SUBSET 12 / CONTENT PENDING` + 2×6 网格（8×8 色块图标 + 名称，RAIN 选中鎏金框）+ 选中描述 `RAIN: BRING RAIN OVER AN AREA (V0-07 PENDING)` + 提示 `SELECT POWER / CLICK LAND TO PREVIEW / CLICK TO CAST`；世界中央青色预览圈 + `RAIN: LAND OK` 标签；底栏 chip `RAIN`。清晰；`CLICK TO CAST` 略误导（P2-5）；小地图顶部被面板压住 26 px。 |
| `v0_12_05_save` | 居中 `SAVE / LOAD`：SLOT/SEED/SIZE/TICK/DATE/POP/ENT/BYTES 真实值 + `SAVED` + SAVE/LOAD/CLOSE + toast `WORLD SAVED: 1343513 BYTES`。无遮挡、可读；POP 与 ENT 同值（仅人实体）略冗余。 |
| `v0_12_06_paused` | 顶栏 `PAUSED T240`、居中 `PAUSED` 徽标、暂停键选中、`PAUSED ACH --`；上一张的保存 toast 仍挂在屏上（暂停 tick 不走，P2-5）。 |
| `v0_12_07_minimap_overview` | FIT `1.2PX 8%`、`OVERVIEW`、`ENT 0 DC 1`；小地图视口框覆盖全图（整框）；提示条文字压在概览地图上，仍可读。 |

**结论**：版式与配色统一、英文可读、面板信息密度合适，比 first-screen 骨架更像“有 UI 的游戏”；但仍是**程序化占位美术 + 全英文**（真实资产/中文字体未合），且有 **2 处交付截图可见缺陷**（面板遮挡小地图、缺失字段占位空白）与 3 处过时/误导文案（`1 2 4: SPEED`、`CLICK TO CAST`、`FPS 0`）。

### ④ 测试有效性 —— **PASS（真实，不造假）+ 覆盖回退**

- **55 项 lib 测试**（+1 `#[ignore]` Bevy 集成）：分布 `app_shell` 6、`state` 5、`screens` 2、`ui/mod` 4、`ui/i18n` 2、`ui/toast` 2、`ui/powers` 1、`hud/minimap` 1、`panels/mod` 1、`panels/chronicle` 2、`panels/save_load` 1、`panels/power_picker` 1、`raster` 5、`tour` 2、`headless` 3、`session/bridge` 1、`session/tick_clock` 2、`lib` 6、`atlas` 1、`scene` 1、`audio` 1、`metrics` 1、`input` 1、`ui/font` 2、`ui/theme` 1。
- **真实断言示例**：`enter_world` 真实 512² 生成（seed 3271/135）→ 240 tick 编年史 37 条 + Genesis 文本 + 过滤 + 定位；相机对准实体格心点击 → 观察器字段/缺失 `—`/条/LOCATE 精度 <0.01 px/FOLLOW/逐步 +1 tick/toast 30·60 tick 分层到期；降雨合法预览 `LAND OK` + Ring 进帧 + 点击后 `state_hash` 不变 + 水域 `INVALID: WATER` + 越界 + 投放拒绝/待接线 + HUD 区域不消费 + 小地图跳转中心 ±96 px；真实存档文件 + 元数据 8 行 + 读档恢复 tick + `assert_ne!(state_hash)` 诚实 + 损坏存档留世界 + 无会话保存失败；headless v0.12 7 图 1280×720、互异、真实存档可解析、二次运行指纹一致；`raster` 对 Ring/Minimap 做像素级断言；i18n 198 键中英/神力键校验。
- **缺口/回退**：① **删除了 3 个既有 screens 测试**（`t0_main_menu_buttons_hit_and_continue_disabled_state`、`t0_new_world_controls_reflect_view_model_and_validation`、`t0_loading_screen_progress_bar_and_step_name`，基线 `screens/mod.rs:604/651/725`）——主菜单/新世界/加载屏现无直接命中/校验/进度测试（仅 `ui::tests::t0_ui_registry_registers_and_builds_all_screens` 检查非空 ops）；报告 §4 却称“仅 1 个既有测试重写”（P1-4/P2-7）；② Bevy 截图回归 `#[ignore]` 不在 CI；③ 无 1024² UI 测试、无 UI 帧耗时/节流测试；④ 未测 `HudMenu`/Esc 回菜单再 Continue 的面板/toast 复位；⑤ 未测 `InputMap` 与宿主一致性。
- **是否“假的通过”**：否。测试真跑生成/模拟/存档/光栅；断言具体、无硬编码期望的假通过。

### ⑤ 代码质量 / 分层 / 依赖 —— **PASS（质量）+ 继承风险**

- **依赖**：`wb_app → {wb_core, wb_api, wb_render, wb_world, wb_sim, wb_save}` + optional `bevy`（feature `bevy_view` 仍默认关）；本分支未新增依赖边；`--locked` 通过；`wb_render`/`wb_sim`/`wb_save`/`wb_world` 零改动。**但 `wb_app → wb_world` 在 `main@959afe4` 的 `scripts/check_deps_gate.sh:116` 仍不在白名单 → 合并后 deps gate FAIL**（first-screen 继承 P1-1；D44 已在 `feat/i5-first-screen` 的脚本中放行）。
- **unsafe/panic**：`#![forbid(unsafe_code)]`（`lib.rs:28`、`main.rs:8`）；0 unsafe；非测试 0 `unwrap`；生产 `expect` 7 处均 checked/不变量（`app_shell.rs:432,747`、`headless.rs:42`、`main.rs:544,589`、`panels/mod.rs:76`、`session.rs:440` 继承）；0 TODO/FIXME。
- **模块大小**：`app_shell.rs` 1851（含测试 ~580）、`state.rs` 1451、`ui/mod.rs` 1216、`ui/i18n.rs` 734、`session.rs` 905、`screens/mod.rs` 626 行改动（4 屏仍合一）。偏大但可接受，建议后续拆 `panels` 测试/`ui` 子模块。
- **边界**：`GameSession`/`AppRuntime` 字段全 pub（继承 P2-10）；`GameSession` 自建组合根，与 main 已合 `wb_sim::session::SimSession` + V0-05 `bootstrap` 重复；`from_loaded` 用 `fallback_centers` 重新 spawn 再覆盖位置（继承）；`wrap_lines` 用 `word.len()` 字节长与 `chars().count()` 混用（P2-8）；`build_inspector_vm` 用闭包 `field(...)` 生成 13 字段清晰；纯函数模块（`hud/*`、`panels/*`、`ui/toast.rs`、`minimap` 坐标）可测性好；确定性（无 HashMap 迭代序、无墙钟入模拟；`Instant` 仅遥测）。

### ⑥ 与 main / first-screen-fix 合并兼容性 —— **PARTIAL（main 文本干净但 main 自身编译红 + deps gate 缺 D44；与 first-screen-fix 大冲突）**

**A. 对 `main@959afe4`**：
- `git merge-tree --write-tree main 1bf13e7` exit 0；实际 `git merge --no-commit --no-ff 1bf13e7`：**0 冲突**（仅 `Cargo.lock`、`crates/wb_app/src/lib.rs` 自动合并）。
- 编译：**main 自身** `crates/wb_sim/src/lib.rs:64,123` 重复 re-export `HazardKind`/`WeatherKind`（V0-17 merge `959afe4` 引入）→ `cargo test -p wb_app` E0252 失败；在临时副本删去重复导入后 **55 passed / 0 failed** → 本分支源码与 main 现行 `wb_api`/`wb_sim`/`wb_save`/`wb_world`/`wb_render` API **编译兼容**。
- 门禁：main 的 `check_deps_gate.sh:116` 不放行 `wb_app → wb_world` → 合并后 deps gate FAIL（需先合 first-screen-fix 或同步脚本/D44）。
- 设计重复：main 已合 V0-17（`SimChronicle`、`history_event_from_life_event`、`history_event_from_world_created`、`DEFAULT_TEMPLATES` zh/en、`TemplateTable`、`category_matches_kind`）与 V0-05（`wb_sim::session::bootstrap`）→ 本分支 `session.rs` 手写 16 类映射 + Genesis、`panels/chronicle.rs` 17 条硬编码英文模板、app 侧 `spawn_population` 成为**第二套真源**（P1-2）。报告 §6 写“V0-17 落地后替换”是在 V0-17 未合时写的；现应纳入 reconcile。

**B. 对 `feat/i5-first-screen@f4613f4`（first-screen-fix WIP）**：
- `git merge --no-commit --no-ff 1bf13e7` → **6 文件 25 冲突 hunk**：`app_shell.rs`×5、`main.rs`×1、`screens/mod.rs`×5（最大 hunk 369–606 = 238 行：fix 的 inline HUD vs 本分支 `hud::build_world_hud`）、`session/mod.rs`×5（rename vs modify；556–658 = 103 行：本分支 Genesis/LifeEvent 生产者 vs fix 的 `new_unpopulated` 结束）、`state.rs`×4（114–440 = **327 行大 hunk**：fix 把 `UiAction`/`WorldStyle` 迁 `wb_api::ui` 并重排，本分支在该区加 `PanelId/ToolGroup/ObserveTool/PlaceTool/ChronicleFilter/PanelState` + 20 个 `UiAction` 变体）、`ui/mod.rs`×5（`UiBackend` 增 `hit_test/debug_rects`/`UiDebugRect` vs `UiModel`/PanelRegistry/InputMap；`WorldHudVm.realtime` vs `toast`；`Speed4`；测试大 hunk 1182–1299）。
- **会丢失的 first-screen-fix 修复（若用本分支覆盖）**：默认新世界 1024²/Watershed（`state.rs:110` 仍 512/Continent）；速度档拒绝 4×（`state.rs:716` 仍接受 4）；`Cargo.toml` `default=["bevy_view"]`（仍 `default=[]`）；`UiBackend::hit_test/debug_rects`（`ui/mod.rs:46` 仍仅 `render`）；`UiAction`/`WorldStyle` 入 `wb_api::ui`；`Intent::LoadWorld` 分帧 `LoadJob::restore_from_file`（本分支同步 `GameSession::load_from`）；`session/mod.rs` 拆分 + `restore_from_*`/`saved_entities`/`centers_from_saved`/`bind_ai_to_roster`（修 AI 合成 actor）/`story_event_count`/`chronicle_len`/JSON meta；`metrics.rs` 相对路径；DET 读数（`WorldHudVm.realtime`）；`52%`/步骤名/CI `--no-default-features`/D44 门禁脚本；3 个 screens 测试（fix 保留了）。
- **会丢失的 V0-12 能力（若用 fix 覆盖）**：hud/panels 全部、`PanelRegistry`、20 个 `UiAction`、`state.panels`、编年史生产者/存读档面板/观察器/神力预览、7 张截图、+20 测试。
- **结论**：必须做**人工 reconcile**（见 §4），不能机械取一侧；估计 0.5–1 人日（含迁移 `UiAction` 变体到 `wb_api::ui` 或登记临时回退、把 `session.rs` 的 Genesis/LifeEvent 生产者与 `moved_this_tick` 并入 `session/mod.rs`、把世界内读档错误处理接到分帧 `LoadJob` 完成回调、把 `hud::build_world_hud` 接回 fix 的 DET/`realtime` 字段）。

### ⑦ 报告一致性 —— **PARTIAL（主体可核实；3 处口径不准）**

| 报告声明 | 复核 | 结论 |
|---|---|---|
| 7 张 Bevy 截图 + 字节/FNV 表 + `state_hash=00dd8e8aeca44fa5` / pop 16 / tick 240 | 实跑 7/7 逐字节一致（同 `--save-path` 文件名）；metrics 指纹与磁盘一致；state_hash/pop/tick 一致 | ✅（注：`v0_12_05_save.png` 的 SLOT 文本含存档文件名，换名会差 190 B；报告未说明该依赖） |
| `wb_app` 38→55（+17）；fmt/clippy（含 bevy_view）/test --locked 全过 | 复现 55 passed；fmt/clippy×2 exit 0；`--features bevy_view` 55 + 1 ignored；workspace **1204 passed / 0 failed / 5 ignored** | ✅ |
| 无头确定性 7 图互异、两跑逐字节一致 | 复现 | ✅ |
| §4「既有 first-screen 测试保留（仅 `t0_world_hud_binds_view_model_and_hit_targets` …重写）」 | **失实**：另删除 `t0_main_menu_buttons_hit_and_continue_disabled_state`、`t0_new_world_controls_reflect_view_model_and_validation`、`t0_loading_screen_progress_bar_and_step_name` 3 项（基线 `screens/mod.rs:604/651/725`） | ❌ 口径需更正（P1-4） |
| §1「ALL_KEYS 约 230 键」 | 实际 **198 键**（en/zh/ALL_KEYS 三处一致，测试断言） | ⚠️ 小误差（P2-7） |
| 观察器缺失字段「`—` 占位」 | VM 字符串确为 `—`，但 5×7 ASCII 字体无该字形 → 截图实际为空白 | ⚠️ 渲染未达预期（P2-1） |
| 「中英一一对应」「中文表已备待字体」 | 键表 198 键一一对应属实；但 `Lang::Zh` 无运行期入口、编年史模板 17 条硬编码英文不在表内 | ⚠️ 部分（P1-3/P2-8） |
| 「PanelRegistry/ScreenRegistry 可替换」 | 属实（`CustomPanel` 覆盖测试） | ✅ |
| 「`InputMap`」 | 表存在且有测试，但 Bevy 宿主不消费 | ⚠️（P1-3） |
| 「未触碰 wb_render/wb_sim/wb_save」「零新第三方依赖」 | diff 为空；Cargo.toml/lock 无 diff | ✅ |
| §7 Open（真实资产/中文字体/V0-07/V0-03/UI≤1ms/旧 01–10 截图） | 与代码一致；另应补：与 first-screen-fix 冲突、与 main V0-17/V0-05 双源、main deps gate D44、3 个被删测试、`FPS 0`/`LAND 52P`/加载步骤名重复/默认 512² 等继承项未修 | ⚠️ 需补充 |
| 报告 §6「V0-05 未提；V0-17 合入后替换」 | 审校时 main 已合 V0-17 + V0-05 → 应从“未来”改为“合并后立即 reconcile 切换真源” | ⚠️（P1-2） |

---

## 3. 问题清单

### P0（阻塞合并/阻塞可玩）

**无。** 未发现假数据、假效果、必失败路径或 panic 红线。

### P1（合并前须修/须裁决）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-1** | **与 first-screen-fix 合并冲突且丢修复风险**：6 文件 25 hunk（state.rs 327 行、screens 238 行大 hunk）；`UiAction` 已迁 `wb_api::ui` vs 本分支 20 新变体在 `wb_app::state`；`Intent::LoadWorld` 分帧 `LoadJob::restore_from_file` vs 同步 `load_from`；若取本分支将丢 fix 的 1024/Watershed、1/2/5/10 拒 4×、默认 `bevy_view`、`UiBackend::hit_test/debug_rects`、DET、分帧读档、AI-roster 绑定、D44 门禁脚本等 P0/P1；且 main 的 `check_deps_gate.sh:116` 不放行 `wb_app→wb_world` → 合并后 deps gate FAIL | 试合并 `feat/i5-first-screen@f4613f4` + `1bf13e7`；`feat/i5-first-screen` `46b9f3e` diff；`main` `scripts/check_deps_gate.sh:116` | 不直接合并。等 first-screen-fix 定稿合并后，派 `reconcile-v0-12`：以 fix 的 `state.rs`（`wb_api::ui::UiAction` 扩展 + `PanelId/ToolGroup/...` 入 `wb_api::ui` 或保留 app 扩展并登记）、`session/mod.rs`（并入 Genesis/LifeEvent 生产者 + `moved_this_tick`）、`ui/mod.rs`（保留 `hit_test/debug_rects` + 加 `PanelRegistry/UiModel`）为底，把 `hud/`、`panels/`、`ui/{powers,toast,widgets}.rs`、`raster.rs` 新绘制、`tour.rs` 新步骤迁入；`LoadWorld` 世界内错误接到分帧 restore 完成/失败回调；重跑 fmt/clippy/test/截图并重录 7 图 |
| **P1-2** | **与 main 已合 V0-17/V0-05 双源重复**：main `959afe4` 已有 `SimChronicle`/`history_event_from_life_event`/`history_event_from_world_created`/`DEFAULT_TEMPLATES`(zh/en)/`TemplateTable`/`category_matches_kind` + V0-05 `bootstrap`；本分支 `session.rs:466-557` 手写 16 类映射+Genesis、`panels/chronicle.rs:99-183` 17 条硬编码英文模板、app 侧 `spawn_population`；两套模板/生产者/人口生成将漂移 | `main:crates/wb_sim/src/chronicle/{recorder.rs:791,963,templates.rs:148}`、`main:crates/wb_sim/src/session/bootstrap.rs`；本分支 `session.rs:466-557`、`panels/chronicle.rs:99-183` | reconcile 时切到 V0-17 单一真源：`GameSession` 用 `history_event_from_life_event`/`history_event_from_world_created` + `tick_chronicle`/`SimChronicle`，`collect_rows` 经 `ChronicleView`/`TemplateTable`（中文模板随之可用）；人口改用 V0-05 bootstrap（或登记为后续任务并注明双源期限）；至少把“双源”写入报告 Open |
| **P1-3** | **UI 抽象 P0-6 未闭合（继承 first-screen P1-7 + 新缺口）**：`UiBackend` 仅 `render`（`ui/mod.rs:46-51`）；Bevy 宿主写死 `CpuUiBackend`（`main.rs:151,306`）；`UiAction` 未入 `wb_api`；无 `wb_api::Command` 写通道（`Intent::SetSpeed {..} => {}`，`app_shell.rs:367`）；`InputMap` 宿主不消费（`main.rs:473` 直走 `map_key → apply_key`；`AppRuntime.input_map` 仅测试；`Escape` 重复绑定 `ui/mod.rs:981,984`；`Speed4` 死枚举）；`Lang::Zh`/`zh()` 不可达（无语言状态/设置，`t()` 固定英文），编年史模板与 `PERSON #/HH #/SET #` 等不在键表；无 `WidgetRegistry` | 上述行号；`ui/i18n.rs:10,24-46,99-102,216` | 宿主改 `Box<dyn UiBackend<Output=…>>` 或泛型；`UiBackend` 增 `hit_test/debug_rects`（与 fix 合并）；`UiAction` 入 `wb_api::ui`（与 P1-1 一并）；`InputMap` 接入宿主（`map_key` 改为 `input_map.action_for` → 分发）并去重 `Escape`；`AppState` 加 `Lang` 并把 `t` 换 `tr(lang, …)`（或在字体落地前明确登记“i18n 仅数据层”）；补 `WidgetRegistry` 或登记 |
| **P1-4** | **删除 3 个既有 screens 测试 + 误导性用户文案 + 报告失实**：基线 `screens/mod.rs:604/651/725` 的 menu/new_world/loading 3 项测试被删（仅剩 2 项 HUD 测试），报告 §4 却称“仅 1 个既有测试重写”；`hud.hint`（`ui/i18n.rs:100-102`，及 zh `:320-322`）仍写 **`1 2 4: SPEED`**，与键位 `1/2/3/4`=`1/2/5/10×` 和按钮 `1X/2X/5X/10X` 矛盾，出现在全部世界截图；`pwr.hint`（`:216`）`CLICK TO CAST` 与未接线现状不符 | 基线 `git show e41b7fb:crates/wb_app/src/screens/mod.rs`；`ui/i18n.rs:100-102,216`；截图 01–07 | 恢复/移植 3 个 screens 测试（主菜单命中/禁用、新世界控件/校验、加载进度/步骤名）；`hud.hint` 改 `1 2 3 4: SPEED`（中英同步）；`pwr.hint` 改 `CLICK LAND TO PREVIEW`（或 `CAST: V0-07 PENDING`）；报告 §4 更正测试口径 |
| **P1-5** | **面板遮挡小地图（交付截图可见）**：`InspectorPanel` 414..636×26..296、`ChroniclePanel` 336..636×26..296、`PowerPickerPanel` 418..636×26..254 与 `minimap` 546..634×228..316 重叠；面板后绘覆盖 → 截图 02/03 右下露出被切的小地图残片、04 小地图顶部被压 26 px | `panels/inspector.rs:16`、`panels/chronicle.rs:18`、`panels/power_picker.rs:15`、`hud/minimap.rs:14-18`；截图 02/03/04 | 面板打开时隐藏小地图（`hud::build_world_hud` 或 `WorldHudScreen` 判 `vm.panels.open.is_none()` 再画 minimap），或面板/小地图避让（例如面板高度收到 196 或小地图上移/右移到面板外侧）；重录 02/03/04 |

### P2（打磨/后置）

| ID | 问题 | 证据 |
|---|---|---|
| P2-1 | 观察器缺失字段占位 `—` 在 5×7 ASCII 字体不可渲染（`glyph()` 取 `to_ascii_uppercase() as u8` 无 U+2014 → None；`draw_text` 跳过但步进）→ 截图 02 NAME/REASON/TARGET 空白；测试仅断言 VM 字符串 | `ui/font.rs:369-372,434-456`；`ui/i18n.rs:164`；截图 02 |
| P2-2 | 观察器 HEALTH 字段 19%（floor）vs 健康条 20%（round）不一致 | `app_shell.rs:915` vs `panels/inspector.rs:116`；截图 02 |
| P2-3 | 编年史：行头类别用原始 `category.as_str()`（"LifeFamily" 经字体大写显示 `LIFEFAMILY`/`LIFEDEATH` 无空格）；`CHRONICLE (n)` 的 n 为过滤后行数且受 `MAX_ROWS=200` 截断（非日志总数）；页码=scroll+1（按行非页）；scroll 仅 UI 夹取、状态可越界（回滚需多按）；模板 17 条硬编码英文 | `panels/chronicle.rs:196,256-257,283,327,99-183`；截图 03 |
| P2-4 | 继承未修项：默认新世界 512²/Continent（FHE 1024²/Watershed）；`HudSpeed` 仍接受 4×（`state.rs:716`）；`Cargo.toml default=[]`（非可玩构建）；`LAND {}P` 错字（`screens/mod.rs:234`）；加载步骤名重复 `9 CLIMATE (CLIMATE)`（`screens/mod.rs:308-312` + `STEP_NAMES[9]`）；`MAX_CATCHUP_TICKS=8`（V0-09 写 4）；确定性截图 `FPS 0 FRAME 0.0MS TICK 0.00MS`；顶栏 `WORLD 3271 SEED 3271` 种子重复 | 上述行号；截图 01/06/07；`docs/I5_FIRST_SCREEN_REPORT.md` P1-3/P1-4/P2-1/P2-2/P2-3 |
| P2-5 | toast 按逻辑 tick 到期：暂停时永不消失（截图 06 仍挂保存 toast）；`HudMenu`/Esc 回菜单不清 toast；Continue(session_alive) 不经 `on_world_ready` → 旧面板/跟随/选中保留 | `state.rs:655-658,737-740,1054-1064`；`ui/toast.rs:78-82`；截图 06 |
| P2-6 | 模拟观感/FHE：初始 48 → tick 240 仅 16 存活（2/3 死亡），编年史 37 条全为死亡/继承无出生；7 张截图全部 `POP 16`，首屏“活着”体感偏墓地（`wb_sim::life` 调参/继承问题，非本分支引入） | 截图 01–07；`metrics.json population=16`；`session.rs:43,560-633`；`t0_runtime_*` |
| P2-7 | 报告口径：ALL_KEYS 实为 198 非“约 230”；§4 测试“仅重写 1 项”失实（实删 3 项）；Bevy 7 图逐字节依赖 `--save-path` 文件名（SLOT 行显示文件名）；metrics `shots[].path` 分隔符混用（`tests/screenshots\…`），headless 写绝对路径 | `docs/V0_12_HUD_PANELS_REPORT.md:27,176`；`tests/screenshots/v0_12_hud_metrics.json`；实跑对比 |
| P2-8 | `wrap_lines` 用 `word.len()` 字节长与 `cur.chars().count()` 混用 → 中文启用后换行/截断错误；`truncate_chars` 正确 | `panels/mod.rs:46-83` |
| P2-9 | `InputMap` 重复 `Escape→Back` + `Escape→Menu`（`action_for` 先注册优先）；`InputAction::Speed4` 死枚举；`InputMap` 文档仍写 1/2/4 | `ui/mod.rs:918,958-959,981,984` |
| P2-10 | UI 性能未测：Bevy 主循环每帧最多 `build_ui_frame`×2（hover + 最终）+ `ui_state`（变化检测）→ 每帧最多 3 次 VM/帧构建（编年史最多 200 行 clone、minimap Arc clone）；交互模式 `fps` 每帧变化 → UI 纹理每帧重烘上传；未做 release ≤1 ms 实测/125 ms 节流 | `main.rs:410,526-538`；`app_shell.rs:962-1151`；报告 §7.8 |
| P2-11 | 代码规模/边界：`app_shell.rs` 1851、`state.rs` 1451、`ui/mod.rs` 1216（含测试）；`GameSession`/`AppRuntime` 字段全 pub；`GameSession` 组合根与 main `SimSession`/V0-05 重复；`state_hash` 为应用自定 64-bit（非 `wb_api::StateHash`/WBH2）；`session.rs:440` `Scheduler::from_builtin().expect` 继承 | 行数统计；`session.rs:334-367,781-788`；`app_shell.rs:131-190` |
| P2-12 | 存读档：仅地形+tick+实体位置（life/econ/ai/story 不持久化、`state_hash` 不连续、DA-06 未满足；已诚实标注）；世界内读档同步 `load_from`（512² ~0.1 s、1024² 可能 ~0.4 s 阻塞 UI 线程；fix 已改分帧）；`from_loaded` 用 `fallback_centers` 重 spawn 再覆盖位置；无槽位列表/自动存档/缩略图 | `session.rs:402-431,800-841`；`app_shell.rs:312-340`；测试 `:1797-1801` |
| P2-13 | 神力预览细节：`Area/Entity/Global` 目标不校验地形（rain 在水面也显示 `LAND OK`）；12 项为内置表待 `content/powers.ron`；无冷却/回执/撤销/粒子（V0-07 open）；`LAND OK` 对 Area 语义略含糊 | `app_shell.rs:650-685`；`ui/powers.rs:1-10,106`；截图 04 |
| P2-14 | 未做/继承 open：真实美术资产/中文字体/动画/光照/天气/聚落建筑（程序化 tiles/色块人物/色块图标）；旧 `01…10` 截图未重拍（仍 first-screen 基线，与新 HUD 不一致）；小地图无拖动/图层/符号；编年史无搜索/故事卡/个人传；观察器无 name/reason/target/关系/因果链 | 截图 01–07；报告 §7.1–7.9 |

---

## 4. 合并/修复建议（给主进程）

1. **不在现状直接合 main**；先推进 **`i5-first-screen-fix`**（当前 `feat/i5-first-screen@f4613f4` WIP，未审校）定稿并合入（它同时带 D44 门禁脚本、默认 `bevy_view`、1024/Watershed、1/2/5/10、`UiBackend::hit_test/debug_rects`、分帧读档、`wb_api::ui::UiAction`、3 个 screens 测试）。
2. **开 `reconcile-v0-12` 子任务**（基于 first-screen-fix 合并后的 main，建议独立 worktree）：
   - 以 fix 的 `state.rs`/`session/mod.rs`/`ui/mod.rs`/`main.rs`/`screens/mod.rs`/`app_shell.rs` 为底，把本分支 `hud/`、`panels/`、`ui/{powers,toast,widgets}.rs`、`raster.rs`（Ring/MinimapOp）、`tour.rs` 新步骤、`headless.rs` 新步骤迁入；`ui/i18n.rs` 取并集（198 键 + fix 的 12 行改动）；
   - **`UiAction` 扩展**：把 `PanelOpen/PanelClose/ToolGroup/ObserveTool/PlaceTool/PowerSelect/SelectEntity/ObserveLocate/ObserveFollow/Chronicle*/SaveGame/LoadGame/MinimapClick/HudStep` 加入 `wb_api::ui::UiAction`（必要时把 `PanelId/ToolGroup/ObserveTool/PlaceTool/ChronicleFilter/PowerId` 也移入 `wb_api::ui` 或改用纯数据 id），保持 `state.rs` re-export；
   - **`session/mod.rs`**：合并 fix 的 `restore_from_*`/`saved_entities`/`centers_from_saved`/`bind_ai_to_roster`/JSON meta 与本分支的 `log_world_created`/`drain_life_events_to_history`/`moved_this_tick`/`highwater`（fix 已有 highwater）；进一步切到 main 的 V0-17 `history_event_from_*`/`SimChronicle` 与 V0-05 bootstrap（P1-2）；
   - **`LoadWorld`**：保留 fix 的分帧 `LoadJob::restore_from_file`（Loading 屏），把本分支“世界屏内失败留在世界 + 面板错误 + toast”改为读取/恢复失败回调时按来源屏分流；读档成功 toast `WORLD LOADED: T{tick}` 接到 restore 完成；
   - **`hud/screens`**：`WorldHudScreen` 调 `hud::build_world_hud`，接入 fix 的 `realtime`/DET 读数（确定性模式显示 `DET` 而非 `FPS 0`）；面板打开时隐藏小地图（P1-5）；恢复 3 个 screens 测试；
   - **修 P1-4/P2**：`hud.hint` 改 `1 2 3 4: SPEED`、`pwr.hint` 改 preview-only、`HudSpeed` 拒 4、`52%`、加载步骤名去重、`—` 换可渲染占位、HEALTH 取整一致、编年史类别用可读标签、`InputMap` 接宿主并去重 Escape、`Lang` 接线或明确登记；
   - **门禁**：fmt、clippy（默认 + `--no-default-features` + `--features bevy_view`）、`cargo test --workspace --locked`、`check_deps_gate.sh`、`check_unsafe_scan.sh`、Bevy 7 图重录并更新报告/指标。
3. **main 自身**：先修 `crates/wb_sim/src/lib.rs` 重复 re-export（`HazardKind`/`WeatherKind`，V0-17 merge 引入）——否则任何基于 main 的合并副本都编译红。
4. **若主进程选择先合 v0-12 到 main**：文本上可行（0 冲突，补 main 重复导入后 55 测试通过），但必须同批同步 `check_deps_gate.sh` D44（否则 deps gate FAIL），且后续 first-screen-fix 仍要处理同样 6 文件冲突，不省工作量；不建议。
5. **报告修订**（`docs/V0_12_HUD_PANELS_REPORT.md`）：§4 更正测试口径（-3 删除 / +20 新增）；§1 改 198 键；§2.3 注明 `—` 不可渲染；§3 注明 05 图 SLOT 依赖存档文件名；§6 补 main 已合 V0-17/V0-05 的双源与 D44；§7 补与 first-screen-fix 冲突与继承未修项。

---

## 5. 证据索引

- 分支源码：`E:/新worldbox项目调查/game-worktrees/v0-12-hud-panels/crates/wb_app/src/{hud/*,panels/*,ui/*,app_shell.rs,state.rs,session.rs,screens/mod.rs,raster.rs,tour.rs,headless.rs,main.rs,lib.rs}`、`crates/wb_app/tests/screenshot_regression.rs`、`crates/wb_app/Cargo.toml`。
- 截图与指标：`E:/新worldbox项目调查/game-worktrees/v0-12-hud-panels/tests/screenshots/{v0_12_01_hud,v0_12_02_observer,v0_12_03_chronicle,v0_12_04_powers,v0_12_05_save,v0_12_06_paused,v0_12_07_minimap_overview}.png`、`v0_12_hud_metrics.json`、`01…10_*.png`（旧基线未重拍）。
- 报告：`E:/新worldbox项目调查/game-worktrees/v0-12-hud-panels/docs/V0_12_HUD_PANELS_REPORT.md`。
- 对照：`main@959afe4`（`crates/wb_sim/src/lib.rs:64,123` 重复导入；`scripts/check_deps_gate.sh:116`；`crates/wb_sim/src/chronicle/{recorder.rs:791,963,templates.rs:148}`；`crates/wb_sim/src/session/bootstrap.rs`）；`feat/i5-first-screen@f4613f4`（`46b9f3e` diff：`crates/wb_api/src/ui.rs`、`crates/wb_app/src/{state.rs,session/mod.rs,ui/mod.rs,screens/mod.rs,app_shell.rs,main.rs,metrics.rs}`、`.github/workflows/ci.yml`、`scripts/check_deps_gate.sh`）；`e41b7fb`（基线 `crates/wb_app/src/screens/mod.rs:604/651/725` 被删测试）。
- 权威文档：`synthesis/blueprint/{V0_PLAYABLE_SLICE.md,FHE_ONBOARDING_SPEC.md,GAME_DEV_REQUIREMENTS.md}`、`synthesis/qa/arch-layering-u38.md` P0-6、`synthesis/qa/impl-review-i5-first-screen.md`、`synthesis/qa/content-ui-strings-audit.md`。
- 审校日志（`/e/rust/review-v012/`）：`fmt.log`、`clippy-ws.log`、`clippy-bevy.log`、`build-bevy.log`、`test-wbapp.log`、`test-bevy.log`、`test-bevy-ignored.log`、`test-ws.log`、`bevy-run.log`、`bevy-run2.log`、`hl1.log`/`hl2.log`、`mt-main.txt`、`mt_i5.txt`、`merge-main.log`、`merge-i5.log`、`mainmerge-test.log`/`mainmerge-test2.log`、`bevy/`、`bevy2/`、`hl1/`、`hl2/`。
- 审校未修改 `game` 仓库任何文件、未合并/推送/建分支；分支 worktree `git status --porcelain` 为空；临时 worktree `_review-v012-i5merge`/`_review-v012-mainmerge` 与 `E:/rust/target-review-v012`、`E:/rust/target-review-v012-mainmerge` 已清理。

---

## 6. 修复复验（任务 `v0-12-fix`，commit `26bab85`，基于 `feat/i5-first-screen @ a93e4ce`）

> 对象：`feat/v0-12-hud-panels @ 26bab85`（合并提交：父 `1bf13e7` + `feat/i5-first-screen @ a93e4ce`）；worktree `E:/新worldbox项目调查/game-worktrees/v0-12-hud-panels`；环境 `CARGO_TARGET_DIR=E:\rust\target-v012`；未 push/未合 main。

### 6.1 合并 first-screen-fix（P1-1）— 已解决
`git merge feat/i5-first-screen` 实际冲突 **7 文件 26 hunk**（`app_shell.rs`×5、`main.rs`×1、`screens/mod.rs`×5、`session/mod.rs`×5（rename+modify）、`state.rs`×4、`tour.rs`×1、`ui/mod.rs`×5），全部手工并集：
- **保留的 first-screen-fix 修复**：P0 `save_bytes` highwater + `AppSaveMeta` + `LoadJob::restore_from_file`/`finish_restore` 分帧读档 + `state_hash` 精确恢复；默认 1024²/Watershed；`SPEED_LEVELS=[1,2,5,10]`（拒 4×）；`default=["bevy_view"]`；`UiBackend{render,hit_test,debug_rects}` + `UiDebugRect` + `Box<dyn UiBackend>`；`UiAction/WorldStyle` 入 `wb_api::ui`；`session/mod.rs` 拆分；AI actor 绑定名册；story 周期环境事件；`state_hash` 纳入 story；DET 读数；`display_step_name`；3 个恢复的 screens 测试；`scripts/check_deps_gate.sh` D44；`metrics::display_path`。
- **并入的 V0-12 能力**：`hud/*`、`panels/*`、`ui/{powers,toast,widgets}`、`UiModel`/`Panel`/`PanelRegistry`/`InputMap` 扩展、`DrawOp::Ring`/`MinimapOp`/`UiFrame.minimap`、20 个 `UiAction` 变体（加入 `wb_api::ui::UiAction`；`PanelId/ToolGroup/ObserveTool/PlaceTool/ChronicleFilter` 移入 `wb_api::ui`；`PowerId` 复用 `wb_api::ids::PowerId(u16)`，`wb_app::ui::powers::{power_def,power_by_id}` 查表）、toast 队列、光标预览/`click_world`、小地图缓存/点击跳转、存读档面板（世界屏内读档失败经 `load_from_world` 留在世界 + 面板红字 + toast；成功 `WORLD LOADED`）、tour/headless 新步骤。
- `main.rs`：F5 只保留 v0-12 的统一通道（`map_key→AppKey::F5→Intent::SaveWorld→save_game`，去掉 fix 的直写重复路径）；去重 `KeyCode::Period`；`KeyCode::KeyL→AppKey::L`。

### 6.2 P1×5（按本报告与任务书口径）— 5/5 处理
| 项 | 处理 | 证据 |
|---|---|---|
| P1-5 面板遮挡/切残小地图 | 任一面板打开时隐藏小地图（不绘制、不登记 `MinimapClick`、不拦截点击），关闭恢复 | `hud/mod.rs`；`screens` 测试 `t0_top_bar_dedupes_seed_and_minimap_hidden_for_every_panel`、`app_shell` 测试 `t0_runtime_v012_panel_hides_minimap_and_menu_clears_toasts`；截图 02/03/04 重录（无残片） |
| P2-1 缺失字段占位空白 | `font::glyph` 将 `—/–/−` 归一为 `-` 字形，`—` 实际渲染 | 截图 02 NAME/REASON/TARGET 显示 `—`；`ui::font::tests::t0_font_dash_glyph_renders_and_cjk_fallback_is_honest` |
| P1-4 提示 `1 2 4` 过时 | `hud.hint`（en/zh）改 `1 2 3 4: SPEED` + `.: STEP`；`pwr.hint` 改 `…PREVIEW (CAST: V0-07 PENDING)`；`InputMap` 去重 `Escape→Menu`、删死 `Speed4`、测试对齐 `apply_key` | `ui/i18n.rs`；`ui::i18n::tests::t0_i18n_hints_match_input_map_and_lang_fallback`；`ui::tests::t0_ui_panel_registry_register_replace_and_input_map_v012` |
| P1-5 全英文/中文字体回退 | D46 字体钩子 `font::{FONT_ASSETS_DIR,cjk_font_dir,cjk_font_available,font_source}`（`WB_FONT_DIR`→`CARGO_MANIFEST_DIR/../../assets/fonts`→cwd）；`i18n` 运行期 `current_lang/set_lang/try_set_lang/lang_available`；`AppState.lang` + `L` 键；无 `assets/fonts` 时回退内置 5×7 ASCII 且 `try_set_lang(Zh)=false`（诚实回退，不豆腐块） | `ui/font.rs`、`ui/i18n.rs`、`state.rs`；`assets/fonts/` 属 `feat/i6-fonts-ui-assets` 未合入本分支（报告已注明）；中文 bitmap 字形渲染仍需字体合入后接线 |
| P1-5 程序化美术 | 本分支未合 `feat/v0-10b-assets-bind`（ArtBank/`world_art`）与 `feat/i6-real-assets-a1`，仍为程序化 `FirstAtlas`/色块图标；已在报告 §6/§7 注明**另合接线** | 报告 §6/§7 |

另：**P1-4 的 3 个被删 screens 测试已随合并恢复**（menu/new_world/loading，实跑通过）；报告 §4 测试口径已更正（见 6.5）。

### 6.3 P2 — 修 8 项 + 报告口径
- P2-1 破折号字形（见上）；P2-2 HEALTH 字段与健康条统一四舍五入（`health_percent`，测试 `t0_health_percent_rounds_like_bar`）；P2-3 编年史类别 `camel_to_label`（`LIFE FAMILY`/`LIFE DEATH`）+ `total` 为完整匹配数不因 200 上限截断（测试 `t0_chronicle_category_labels_and_total_not_capped_by_max_rows`）；P2-4 确定性 HUD 显示 `DET <LOD> DETERMINISTIC` 而非 `FPS 0` + 顶栏 `WORLD 3271` 不重复 `SEED 3271`（截图 01/02/03/07；`t0_world_hud_binds_view_model_and_toolbar_hits`）；P2-5 `HudMenu`/Esc 回菜单清 toast 与面板、Continue(session_alive) 复位面板（`t0_runtime_v012_panel_hides_minimap_and_menu_clears_toasts`、`t0_panels_tools_groups_and_escape_semantics`）；P2-8 `wrap_lines` 按字符计宽 + 超长词切块 + 截断修正（CJK 测试）；P2-9 InputMap 去重/删死枚举；P2-7 报告更正（ALL_KEYS 202、测试口径、双源、05 图文件名依赖）。
- 未修（仍为 Open）：P2-6 `wb_sim::life` 240t 48→16；P2-10 UI 帧预算；P2-11 模块规模/`state_hash` 口径；P2-12 最小存档（读档已改为分帧重演精确恢复）；P2-13 Area 目标地形语义；P2-14 真实美术/动画/光照/中文。

### 6.4 剩余 P1（本任务范围外，诚实登记）
- **P1-2 双源**：本分支仅合 `feat/i5-first-screen@a93e4ce`（不含 main 的 V0-17 `SimChronicle`/模板 zh/en 与 V0-05 `bootstrap`）；app 侧 Genesis/LifeEvent 生产者、内置英文模板、`spawn_population` 仍是第二套真源；合 main 前需收口到 V0-17/V0-05 单一真源（报告 §6/§7 已注明）。
- **P1-3 部分闭合**：`UiBackend` 已具 `hit_test/debug_rects` + `Box<dyn>`；`UiAction` 已入 `wb_api::ui`；`Lang` 运行期可达（`L`）；`InputMap` 去重且有与 `apply_key` 口径一致性测试，但 Bevy 宿主仍经 `map_key→AppKey→apply_key` 分发（未直接消费 `InputMap`）；仍无 `WidgetRegistry` 与 `wb_api::Command` 写通道（V0-07）。

### 6.5 实跑门禁（`CARGO_TARGET_DIR=E:\rust\target-v012`）
| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo clippy -p wb_app --no-default-features --all-targets --locked -- -D warnings` | 通过 |
| `cargo clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings` | 通过 |
| `cargo test -p wb_app --no-default-features --locked` | **71 lib passed / 0 failed** + 1 集成（save_roundtrip） |
| `cargo test --workspace --locked` | **1804 passed / 0 failed / 13 ignored**（54 suites；含默认 `bevy_view` 下 wb_app 71 + save_roundtrip 1；`screenshot_regression` 1 ignored） |
| `cargo test -p wb_app --features bevy_view --test screenshot_regression --locked -- --ignored` | **1 passed**（Bevy 窗口真实运行） |
| `bash scripts/check_deps_gate.sh` | 通过（D44：`wb_app → 下层 crates` 放行；13 active；无 wb_script） |
| `bash scripts/check_unsafe_scan.sh` | 通过 |
| Bevy 截图重录 `--screenshot-script hud`（seed 3271/512/continent/240t，`--save-path …/bevy_slot1.wbsv`） | 7/7 重录：411,707 / 388,381 / 391,676 / 383,847 / 374,034 / 410,886 / 304,238 B；`state_hash=50193359aa55b868`、`story_events=39`、pop 16、tick 240、`content_hash=3a3ee360…`（story 纳入哈希 + 合并后 gen 版本导致与旧值不同）；目检 02 `—` 可见/HEALTH 20% 一致/无小地图残片、03 类别 `LIFE FAMILY`/`LIFE DEATH`、04 `(CAST: V0-07 PENDING)`、01/07 `DET … DETERMINISTIC` 与 `1 2 3 4: SPEED` |

### 6.6 复验结论
**可合并（merge-ready）到已含 `feat/i5-first-screen@a93e4ce` 的基线**：P1-1 合并冲突解决且未丢 first-screen-fix 修复；本任务口径的 P1×5 全部处理（字体/美术为诚实回退 + 另合注明）；P2 修 8 项；新增 7 项测试、wb_app 71 lib + 1 集成、workspace 1804 passed；fmt/clippy×3/test/deps/unsafe 全过；7 图重录。合入 main 前仍需主进程收口 **P1-2 双源**（V0-17 编年史生产者/模板 + V0-05 bootstrap）并另合 `v0-10b-assets-bind`/`i6-fonts-ui-assets` 完成美术/中文字体接线。
