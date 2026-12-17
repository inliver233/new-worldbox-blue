# V0-12 HUD/工具栏/观察器/编年史/存读档面板 · 独立审校摘要（任务 `review-v0-12-hud-panels`）

**结论：有条件通过（Conditional Pass），不可按现状直接合并到 main｜总评 7.5/10｜P0×0 / P1×5 / P2×14。** 详版 `synthesis/qa/impl-review-v0-12-hud-panels.md`。

**对象**：`feat/v0-12-hud-panels @ 1bf13e7`（基于 `feat/i5-first-screen @ e41b7fb` 旧基线；34 文件 +6436 −474；`hud/*`、`panels/*`、`ui/{powers,toast,widgets}`、扩展 `state/app_shell/session/screens/ui/i18n/raster/tour/headless/main/lib`、7 张 Bevy 截图 + metrics、报告；零新依赖、未改 `wb_render/wb_sim/wb_save/wb_world`）。审校时 `main=959afe4`（已合 V0-05/V0-17）、`feat/i5-first-screen=f4613f4`（first-screen-fix WIP）。

**复核（实跑，`CARGO_TARGET_DIR=E:\rust\target-review-v012`）**
- `fmt --check` exit 0；`clippy --workspace --all-targets --locked -D warnings` exit 0；`clippy -p wb_app --features bevy_view --all-targets --locked -D warnings` exit 0（2m56s）。
- `cargo test -p wb_app --locked` **55 passed / 0 failed**（4.87s）；`--features bevy_view` 同 55 + 1 ignored；ignored Bevy 截图回归 **1 passed**；`cargo test --workspace --locked` **1204 passed / 0 failed / 5 ignored**。
- Bevy 截图脚本复跑：**7/7 PNG 与提交物逐字节一致**（同 `--save-path` 文件名；`state_hash=00dd8e8aeca44fa5`、pop 16、tick 240、content_hash 同；gen 250.6 vs 报告 254.6 ms、fps 151 vs 146）；首次用 `slot1.wbsv` 仅 `v0_12_05_save.png` 差 190 B（SLOT 行显示存档文件名）。
- headless 双跑：7 图逐字节一致且互异；真实存档 1,343,513 B 可解析；提交物 7 条 bytes/FNV 重算全部一致。
- 试合 `main@959afe4`：**文本 0 冲突**（仅 Cargo.lock/lib.rs）；首次测试失败于 **main 自身** `wb_sim/src/lib.rs:64,123` 重复 re-export `HazardKind/WeatherKind`（E0252，V0-17 merge 引入，与本分支无关）；临时副本删重复导入后 **55 passed**。但 main `check_deps_gate.sh:116` 不含 `wb_world` → 合并后 deps gate FAIL（D44 只在 first-screen-fix）。
- 试合 `feat/i5-first-screen@f4613f4`：**6 文件 25 冲突 hunk**（app_shell×5、main×1、screens×5、session/mod×5、state×4、ui/mod×5；state 327 行、screens 238 行大 hunk）；`ui/i18n.rs`/`headless.rs`/`lib.rs` 自动合并。

**功能真实性（不造假）—— PASS**：观察器读真实 `LifeState`（13 字段/4 需求条/健康条；name/reason/target 记 `missing_fields`）；编年史读真实 `StoryState.log`（Genesis + 16 类 LifeEvent 映射，240t 实跑 37 条，过滤/滚动/选中/定位真实）；存读档走真实 `wb_save`（`save_to` 已修 highwater P0；`SaveReader` 解析真实元数据；损坏/无会话错误路径测试覆盖；读档后 `state_hash` 不连续已在测试/报告诚实标注）；神力/投放只做预览校验 + 诚实 `POWER/PLACE PIPELINE PENDING (V0-07)` toast，**测试断言 `state_hash` 不变**；速度/暂停/逐步真实生效；小地图真实 `bake_thumbnail` + 视口框 + 点击跳转；toast ≤3/30·60 tick/去重；Esc 五级语义栈测试覆盖。**未发现硬编码数据、假效果或空面板伪装。**

**P1×5（合并前须处理/裁决）**
- **P1-1 first-screen-fix 合并冲突与丢修复风险**：fix 把 `UiAction/WorldStyle` 迁 `wb_api::ui`（本分支在 `wb_app::state` 加 20 新变体且携带 `PowerId/PanelId/ToolGroup/...`）、`Intent::LoadWorld` 改分帧 `LoadJob::restore_from_file`（本分支同步 `load_from` + 世界内错误留面板）；若取本分支将丢 fix 的 1024/Watershed、1/2/5/10 拒 4×、默认 `bevy_view`、`UiBackend::hit_test/debug_rects`、DET、分帧读档、AI-roster 绑定、D44 门禁脚本等 P0/P1；且 main deps gate 缺 D44。必须 `reconcile-v0-12`。
- **P1-2 与 main 已合 V0-17/V0-05 双源重复**：main 已有 `SimChronicle`/`history_event_from_life_event`/`history_event_from_world_created`/`DEFAULT_TEMPLATES`(zh/en)/`TemplateTable` + `wb_sim::session::bootstrap`；本分支 `session.rs` 手写 16 类映射 + `panels/chronicle.rs` 17 条硬编码英文模板 + app 侧 `spawn_population` 成第二套真源，合并后需切单一真源。
- **P1-3 UI 抽象 P0-6 未闭合**：`UiBackend` 仅 `render`；Bevy 宿主写死 `CpuUiBackend`；`UiAction` 未入 `wb_api`；无 `wb_api::Command` 写通道（`Intent::SetSpeed` no-op）；`InputMap` 宿主未消费（`main.rs:473` 直走 `map_key → apply_key`；重复 Escape 绑定、死 `Speed4`）；`Lang::Zh/zh()` 运行期不可达，编年史模板与部分文本不在键表；无 `WidgetRegistry`。
- **P1-4 删 3 个既有 screens 测试 + 过时文案 + 报告失实**：基线 `screens/mod.rs:604/651/725`（menu/new_world/loading）被删，报告 §4 称仅重写 1 项；`hud.hint` 仍 `1 2 4: SPEED`（实际 1/2/3/4=1/2/5/10×），出现在全部世界截图；`pwr.hint` `CLICK TO CAST` 与未接线不符。
- **P1-5 面板遮挡小地图**：Inspector/Chronicle/PowerPicker 与 minimap（546..634×228..316）重叠；截图 02/03/04 可见被切的小地图残片。修：面板打开时隐藏小地图或避让。

**P2×14 要点**：`—` 占位在 5×7 ASCII 字体不可渲染（截图 02 NAME/REASON/TARGET 空白）；HEALTH 字段 19% vs 条 20%；编年史类别显示 `LIFEFAMILY`/`LIFEDEATH` 无空格、`(n)` 是过滤后行数且截断 200、页码=scroll+1、scroll 状态可越界；继承未修项（默认 512²、仍收 4×、`default=[]`、`LAND {}P`、步骤名重复、`MAX_CATCHUP=8`、确定性截图 `FPS 0`、顶栏种子重复）；暂停时 toast 不消失 + 回菜单不清/Continue 不复位面板；240 tick 后 48→16 人、编年史全死亡/继承（`wb_sim::life` 调参，非本分支引入）；报告口径（198 非“约 230”、删测试未提、05 图依赖存档名、metrics 路径斜杠混用）；`wrap_lines` 字节/字符混用；InputMap 重复 Escape/死 Speed4；UI 帧预算未测（每帧最多 3 次 VM 构建、交互纹理每帧重烘）；app_shell 1851/state 1451/ui 1216 行、字段全 pub、组合根与 `SimSession` 重复、`state_hash` 自定 64-bit；存读档仅地形+tick+位置、世界内同步读档阻塞；rain 等 Area 目标不校验地形；真实资产/中文字体/动画/光照/旧 01–10 截图未重拍。

**截图观感一句话**：黄铜/珐琅像素 UI 统一、英文可读、面板信息密度合适，比 first-screen 更像游戏；但仍是程序化占位美术 + 全英文，且 02/03/04 有被面板切残的小地图、缺失字段空白、`1 2 4: SPEED` 过时提示与 `FPS 0`。

**是否可合并**：**不可按现状直接合并**。建议：先定稿并合并 `i5-first-screen-fix`（含 D44/默认 bevy_view/1024/1-2-5-10/分帧读档/`wb_api::ui`）→ 派 `reconcile-v0-12` 把本分支 `hud/panels/ui` 新模块迁到 fix 结构（`UiAction` 变体入 `wb_api::ui`、`session/mod.rs` 并入生产者+`moved_this_tick`、世界内读档错误接分帧 restore 回调、接入 fix DET/`realtime`、面板隐藏小地图、恢复 3 测试、修 `hud.hint`/`pwr.hint`）→ 重跑 fmt/clippy/test/deps/unsafe + 重录 7 图 → 再合 main。同时主进程需先修 main `wb_sim/src/lib.rs` 重复 re-export（main 当前编译红）。

**证据**：`synthesis/qa/impl-review-v0-12-hud-panels.md` §0–§5；日志 `/e/rust/review-v012/`；分支 worktree 干净；临时 worktree 与 target 已清理。

---

**修复复验（`v0-12-fix` @ `26bab85`，基于 `a93e4ce`）**：已合并 `feat/i5-first-screen@a93e4ce`（7 文件 26 hunk 并集，保留 first-screen-fix 全部 P0/P1 修复 + 并入 v0-12 hud/panels/ui）；P1-1 解决、本任务口径 P1×5 处理（面板打开隐藏小地图、`—` 可渲染、`1 2 3 4` 提示、D46 字体回退钩子 + `Lang`/`L`、美术另合注明）、P2 修 8 项、恢复 3 个 screens 测试；wb_app 71 lib + 1 集成、workspace 1804 passed / 0 failed / 13 ignored；fmt/clippy×3/deps(D44)/unsafe 全过；7 图重录（`state_hash=50193359aa55b868`）。**结论：可合并到含 a93e4ce 的基线**；合 main 前仍需收口 P1-2 双源（V0-17/V0-05）并另合 v0-10b/字体资产。详见报告 §6。
