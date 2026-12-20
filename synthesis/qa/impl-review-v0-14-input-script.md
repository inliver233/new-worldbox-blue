# V0-14 输入抽象与脚本自动化 · 独立审校报告（任务 `review-v0-14-input-script`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/v0-14-input-script`，分支 `feat/v0-14-input-script` @ `6257bd1`（父 `f5fba43` = `merge(I6): full-stack pipeline roundtrip`）。`git show --stat 6257bd1`：**16 文件 / +7323 −3** —— `crates/wb_app/src/input/{backend,event,keymap,router,state,mod}.rs`、`crates/wb_app/src/session/script/{mod,json,runner}.rs`、`crates/wb_app/src/lib.rs`、`main.rs`、`session/mod.rs`（新增）、`tests/input_script.rs`、`tests/scripts/{v0_flow,first_minute}.json`、`docs/V0_14_INPUT_SCRIPT_REPORT.md`；**零新第三方依赖**（`Cargo.toml`/`Cargo.lock` 未改）。
> **基线关键事实**：父提交 `f5fba43` **不在 main 上**（`git merge-base --is-ancestor f5fba43 main` = NO；`merge-base(f5fba43, main)=1a8754d`），是未合的 `feat/i6-pipeline-roundtrip` 合并线；W7 所述 `wb_world/*`、`wb_save/*`、`wb_sim/src/command.rs`、`wb_headless/tests/full_stack.rs` 等旧基线改动**全部来自 f5fba43 及其祖先，不在 6257bd1 自身 diff 内**。6257bd1 自身只改 `wb_app` + 报告（已核实）。
> 审校时 main 快照 `4f5525d`（已含 v0-12 HUD panels `112b557`、first-screen 修复、passgrid `78c5320`；审校期间 main 前进到 `ed70654`，未改 wb_app 相关结论）。
> 权威依据：`V0_INTEGRATION_WIRING_PLAN.md` W7 §7.1（T8c）/T8、`V0_PLAYABLE_SLICE.md` V0-14 行、`CONTENT_ONBOARDING_TUTORIAL.md` §6.2 键位表（29 动作，`0`=全图、`1..7`=1/2/5/10/25/50/100×、`F`=跟随、`G`=定位、`H`=HUD）、`impl-review-v0-12-hud-panels.md`、`impl-review-i5-first-screen.md`、`docs/V0_14_INPUT_SCRIPT_REPORT.md`。
> 审校方式：只读审查全部新增/改动源码、测试、示例脚本、报告；分支实跑 fmt/clippy/test/二进制 CLI；在临时 detached worktree（main `4f5525d`）做**拆包合并试合**（cherry-pick `6257bd1` 量冲突 + 手工适配 4 文件后跑全部门禁）；未修改分支源码/未合并/未推送；临时 worktree 与 target 已清理。
> 环境：rustc/cargo 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-review-v014`（及 `-bevy`）；Windows 11。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 7.8 / 10｜P0×0、P1×6、P2×11。**
**合并方式：不可 `git merge 6257bd1`（会把 f5fba43 未合旧基线线整条带入 main，200 文件 / 67k 行删除级差异）；可 `git cherry-pick 6257bd1` 或按清单拷 16 文件，仅 4 文件需手工适配。试合验证：123 测试全绿（lib 107 + input_script 15 + save_roundtrip 1），fmt/clippy（no-default-features）通过，默认 `bevy_view` `cargo check --tests` 通过。**

本分支交付了 V0-14 的**纯逻辑底座**，质量高、真实、可测：

- **输入抽象**（`wb_app::input`）：`InputBackend` 端口 + `NullInputBackend` / `QueuedInputBackend`（`BevyInputBackend` 别名）/ `ScriptedInputBackend`（按 `(at_ms, 插入顺序)` 确定性回放）；`InputState`/`InputFrame` 跨帧 held + 本帧瞬态；`InputMap` 29 动作/34 物理键位（与 ONB §6.2 逐项一致，含冲突检测/保留键/原子覆盖/`OverrideNotice`/重映射）；`InputRouter`（UI 命中优先、`blocks_world=false` 穿透、模态抑制、文本输入/IME 暂停快捷键、Tab/Shift+Tab/Enter 焦点、拖拽/长按 500 ms/双击 300 ms/右键、重复事件不触发边沿、Shift 加速对角归一化平移、滚轮锚点）。
- **脚本自动化**（`wb_app::session::script`）：零依赖严格 JSON 解析器（行列号、拒注释/尾随逗号/重复键/深度>32/前导零/坏代理对）；`parse_script`/`load_script` 严格校验（10 种 op、未知字段/op/缺字段/类型错/路径 `..`/1 MiB/10,000 步/步骤号）；`ScriptRunner`（`wait ms/ticks/frames`、总超时、最大帧保护、`__summary`、确定性 JSONL）；`ScriptExecutor` 端口 + `MockScriptExecutor`（10 Hz×倍率 tick）；CLI `--screenshot-script <file>` + `--script-log <path>`（退出码 0/1/2）。
- **测试**：55 项（lib 40 = 既有 6 + 新增 34；集成 15 含 2 项真实二进制 CLI 测试）；无假通过、无硬编码期望；非测试代码 0 `unwrap/expect/panic/unsafe/TODO`。
- **门禁复核**：`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过；`cargo test -p wb_app --locked` **55 passed / 0 failed**；二进制 `--screenshot-script v0_flow.json --script-log` 实跑 exit 0（30/30 步、31 条 JSONL、帧 338、tick 56）。

**但**：① `--screenshot-script` 与 main 现有**同名旗标语义冲突**（main=`hud|screens` 命名预设，分支=JSON 文件路径）；② 键位表与 main 运行期键位存在**语义冲突**（`F`、`0`、缺 `F5`/`L`/菜单键）；③ 路由器/执行器**尚未接入宿主**——`--screenshot-script v0_flow.json` 只产出 Mock JSONL 动作日志，**不产出截图**，V0-14 行验收（全流程截图）未闭合（报告已诚实列为 Open，留 V0-10/11）；④ 存在 `input::InputMap`/`PanelId`/`InputAction` 与 main `ui::InputMap`/`wb_api::ui::PanelId`/`UiAction` 的**双套抽象**；⑤ 分支基线是未合兄弟线，必须拆包；⑥ 报告有数处口径小误。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 输入抽象设计（Backend/State/KeyMap/Router） | 8.6 | 端口清晰、纯逻辑零依赖；UI 命中优先/穿透/模态/IME/焦点/手势/重复/长按/双击/重映射/覆盖全部有实现+测试；确定性好（BTreeSet、稳定排序、无 HashMap/墙钟）。 |
| 2. 脚本格式/校验/Runner/日志 | 8.6 | 严格 JSON 自研解析器质量高、错误可读带行列/步骤号；10 op 语义完整；Runner 确定性、超时/最大帧/错误路径清晰；JSONL 字段固定。 |
| 3. 测试有效性 | 8.5 | 55 项真实测试覆盖路由语义、解析 40+ 反例、Runner 等待/超时/错误/自定义执行器、双跑确定性、二进制 CLI（退出码/日志/help/smoke）；合并后 123 项全绿。 |
| 4. 代码质量/门禁 | 9.0 | fmt/clippy/test 全过；0 unsafe/0 unwrap/0 TODO；`#![forbid(unsafe_code)]` 继承；模块划分清楚（router 1448 行含测试）。 |
| 5. 与 main / 宿主合并兼容 | 6.5 | 自身 diff 干净（16 文件）；但基线 `f5fba43` 不在 main → 不可直接 merge；cherry-pick 4 文件冲突（input/mod.rs、lib.rs、main.rs、session/mod.rs）；`--screenshot-script` 同名冲突；键位语义冲突；双套 InputMap/PanelId/UiAction。 |
| 6. V0-14 需求完整性 | 6.0 | 输入端口+路由+脚本解析+Mock Runner 完整；Bevy 输入适配器、真实 `ScriptExecutor`（截图落盘/世界格→屏幕/存读档/退出）、UI `UiHitTest` 适配器、改键 UI 均未接线；V0-14 验收“产出全流程截图”未达成（诚实登记 Open）。 |
| 7. 报告一致性 | 7.2 | 测试数/fmt/clippy/门禁/CLI 行为基本可核实；但基线表述失实（“基于 main f5fba43”）、`first_minute` 22 步实为 24、script 单测 5 实为 6、keymap 头注释 30 键位实为 34、stdout 混入非 JSON 摘要行未说明。 |
| **总评** | **7.8 / 10** | **有条件通过；按拆包清单 cherry-pick 并适配 4 文件后可合 main（作为 V0-14 底座），真实 Bevy 执行器/路由器接线另立 T8d/V0-10/11 后续任务。** |

---

## 1. 独立复核结果（实跑）

| 命令 / 探针 | 结果 |
|---|---|
| `git show --stat 6257bd1` | 16 文件 +7323 −3（全部 `crates/wb_app/**` + `docs/V0_14_INPUT_SCRIPT_REPORT.md`）；无 Cargo.toml/Cargo.lock/非 app crate |
| `git merge-base --is-ancestor f5fba43 main` | **NO**（`merge-base=1a8754d`）；`f5fba43` 是 `feat/i6-pipeline-roundtrip` 合并线，仅 `feat/v0-14-input-script` 分支含它 |
| `cargo fmt --all -- --check`（分支） | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`（分支） | exit 0（1m06s，0 warning） |
| `cargo test -p wb_app --locked`（分支） | **40 lib + 15 input_script passed / 0 failed**（55/55；`screenshot_regression` 0 tests） |
| 二进制 `wb_app --screenshot-script crates/wb_app/tests/scripts/v0_flow.json --script-log out/flow.jsonl` | exit 0；stdout `script v0_flow finished: status=quit steps=30/30 frames=338 elapsed_ms=5633.3 mock_commands=23 log_entries=31`；JSONL 31 行（30 步 + `__summary`）；**未生成任何 PNG**（Mock 仅记录命令） |
| 源码扫描（非测试段） | 0 `unwrap`/`expect`/`panic!`/`todo!`/`unsafe`/TODO/FIXME（9 个新文件） |
| **拆包试合 1**：临时 worktree `main@4f5525d` + `git cherry-pick --no-commit 6257bd1` | 12 文件干净应用；**4 文件冲突**：`input/mod.rs`（add/add）、`session/mod.rs`（add/add）、`lib.rs`（4 hunk）、`main.rs`（1 hunk）；**未带入任何非 app 文件** |
| **拆包试合 2**：同一 worktree 手工适配 4 文件（替换 `input/mod.rs`；`session/mod.rs` 加 `pub mod script;`；`lib.rs` 加 `pub use session::script;` + `script_log` 字段 + `--screenshot-script` 双模 `hud\|screens\|<file>` + `--script-log`；`main.rs` 加 `run_script_headless` + 非预设值分支） | `cargo test -p wb_app --no-default-features --locked`：**107 lib + 15 input_script + 1 save_roundtrip passed / 0 failed**（main 原 `t0_input_backends_and_routing` 随旧 `input/mod.rs` 移除，净 107）；`cargo clippy -p wb_app --no-default-features --all-targets --locked -D warnings` exit 0；`cargo check -p wb_app --locked --tests`（默认 `bevy_view`，新 target 3m52s）exit 0；合并后二进制 `--screenshot-script first_minute.json` exit 0（24/24 步）；`--screenshot-script hud` 仍走 headless 预设（main `t0_headless_v012_hud_script_writes_panels_and_metrics` 通过） |
| 分支 worktree 状态 | 审校全程 `git status --porcelain` 为空；临时 worktree `_review-v014-merge`/`_review-v014-cp` 与 `E:/rust/target-review-v014*` 已清理 |

---

## 2. 审校要点逐条结论

### ① 输入抽象设计 —— **PASS（设计质量高；与 main 键位/类型有冲突面）**

| 子项 | 证据 | 结论 |
|---|---|---|
| `InputBackend` 端口 | `backend.rs:22-35`：`poll() -> InputFrame`、`name()`、`is_finished()`；`Null`（空帧，`is_finished=true`）、`Queued`（`push` 入队、`poll` 排空，帧号递增）、`Scripted`（`schedule_ms/schedule_frame`，稳定排序，`at_ms <= frame*frame_ms+1e-9` 触发；`fps` 钳 1..=1000） | ✅ 端口合理；`BevyInputBackend` 为 `QueuedInputBackend` 类型别名（`backend.rs:150`），诚实标注待 `bevy_input` 适配器；`is_finished` 对实时后端恒 false |
| `ScriptedInputBackend` 确定性 | 稳定排序 `(at_ms, 插入顺序)`、`frame` 单调、无墙钟；`t01` 双跑逐帧 `InputFrame` + 路由动作全等；`backend.rs` 4 单测（含 100 ms 第 6 帧触发、repeat 不置 pressed） | ✅ 完全确定，可作回放/测试基座 |
| `InputState`/`InputFrame` | `state.rs`：held（`BTreeSet` 升序）+ 瞬态（pressed/released/repeated/wheel/text/delta）；`FocusLost` 清 held/buttons/modifiers 不产 pressed；`PointerButton` 更新指针与修饰键；`take_frame` 清瞬态留 held | ✅ 干净；`InputFrame::default` 视口 1280×720 |
| `InputMap`/`KeyMap` | `keymap.rs`：29 动作（`ActionId::ALL` 29）、34 物理键位；与 ONB §6.2 表逐项一致（W/S/A/D+方向、`+`/`=`、`-`、`0` 全图、`F` 跟随、`G` 定位、`H` HUD、`Space`、`.`、`1..7`→1/2/5/10/25/50/100、`P/I/T/F1/F2/F3/Esc`、`Ctrl+Z/Y/Shift+Z`）；`bind` 冲突/重复/保留键非空；`apply_overrides` 原子提交 + `OverrideNotice`（后加载覆盖先加载）；`resolve_held` 忽略 Shift 支持加速；`SpeedSet` 仅 1..=7 | ✅ 与 ONB 权威表一致；**文档头注释写“30 物理键位”实为 34**（P2）；与 main `ui::InputMap` 语义不同（见下） |
| `InputRouter` | `router.rs`：UI 命中优先（`blocks_world` 过滤；UI 捕获后拖出只发 `Ui(PointerUp)` 不泄漏世界）；`blocks_world=false` 穿透；模态抑制世界指针/快捷键/滚轮/平移，模态内 Esc→`Ui(Cancel)`，模态外点击吞掉；文本输入/IME 暂停全局快捷键并转发 Key/Repeat/Text；Tab/Shift+Tab→FocusNext/Prev，Enter+焦点→FocusActivate；世界手势 PointerDown→DragStart/Drag/DragEnd 或 PointerUp+Click，长按 500 ms 恰好一次且不产 Click，双击 300 ms/6 px 在 Click 后追加 DoubleClick；`keys_repeated` 不触发边沿；`keys_down` 每帧合成一条 `CameraPan`（单位向量/对角归一/`fast=shift`）；滚轮 UI 命中→`Ui(Wheel)` 否则 `World(CameraZoom{steps,anchor})`；`resolve` 精确匹配修饰键 | ✅ 语义完整、可单测、无渲染依赖；`UiHitTest`/`RectHitTest`/闭包 impl 便于 V0-11 `UiFrame` 适配 |
| 快捷键 vs main | **速度键**：main `1/2/3/4`=1/2/5/10× 与 v0-14 `speed.set_1..4` **一致**；v0-14 增 `5/6/7`=25/50/100×（ONB §6.2）；**`0` 冲突**：main `state.rs:774-784` 为暂停切换，v0-14/ONB 为 `camera.fullmap`；**`F` 冲突**：main `state.rs:770` 为 `CameraZoomFit`（HUD 提示 `F: FIT`），v0-14/ONB 为 `CameraFollow`；`G` main 为 `LocateSelected`（需有选中），v0-14 为 `CameraLocate`；`H` 仅 v0-14；**main 有 `F5` 存档、`L` 语言切换、菜单 `Enter/N/R/Esc`，v0-14 `InputMap` 均未绑定**；`Escape` 双方一致；`+`/`=`/`-`/`.`/`P/I/T` 一致 | ⚠️ **P1-2**：若直接把 router 接到宿主，`F`/`0`/`F5`/`L`/菜单键会回归；需按 ONB §6.2 统一并保留 main 扩展键。`V0_PLAYABLE_SLICE` V0-14 行写“1/2/5/0 倍速”与 ONB 权威表矛盾，报告选 ONB 合理，应在总账记裁决 |
| `Plus`+Shift 潜在坑 | `Equals`/`Plus` 均绑无修饰键；`resolve` 精确匹配修饰键。Bevy 适配器若把 `Equal+Shift` 映射为 `KeyCode::Plus` 但保留 `Modifiers.shift`，`Plus+shift` 不匹配任何绑定 → `Shift+=` 无法放大 | ⚠️ P2（V0-10/11 适配器必须同时清 Shift 或在键位表绑 `Plus+shift`） |
| 多键同帧修饰键 | `router.rs:732-788` 对所有 `keys_pressed` 使用 `frame.modifiers`（`InputState` 仅保留最后事件的修饰键快照）；同帧多键按下且修饰键不同时可能误判 | ⚠️ P2（实际罕见；可在 `InputEvent::Key` 逐键解析或适配器保证） |
| `PanelId`/`InputAction` 重复 | v0-14 `input::router::PanelId{Power,Inspector,Timeline,Help}` vs main `wb_api::ui::PanelId{Inspector,Chronicle,SaveLoad,PowerPicker}`；v0-14 `input::InputMap`/`input::InputAction` vs main `ui::InputMap`/`ui::InputAction`（`AppRuntime.input_map` 仅测试，生产走 `map_key→AppKey→apply_key`） | ⚠️ **P1-4**：双套真源；接线时需映射表（Power→PowerPicker、Timeline→Chronicle、Help→帮助屏/无）或迁移 main 到 `input::InputMap`，并明确 `WorldAction→Intent/UiAction` 的唯一转换点 |

### ② 脚本格式 / 解析 / Runner / 日志 / CLI —— **PASS（实现扎实；与 main CLI 有同名语义冲突）**

| 子项 | 证据 | 结论 |
|---|---|---|
| 严格 JSON 解析器 | `json.rs`：对象/数组/字符串（`\uXXXX`+代理对）/数字/布尔/null；拒注释、尾随逗号、单引号、重复键、未转义控制字符、尾随内容、深度>32、前导零、`1.`、坏转义、孤立代理；错误带行列号（1 起） | ✅ 质量高；`json` 2 单测覆盖 16 个反例 + 嵌套深度 + 行列号 |
| 脚本解析/校验 | `script/mod.rs`：根字段白名单（name/version/fps/default_timeout_ms/viewport/steps）；`fps 1..=240`、`timeout 1..=86400000`、`viewport 1..=16384`、`steps` 非空 ≤10,000；10 op：`wait`（`ms`/`ticks`/`frames` 三选一 + 上限）、`screenshot`/`save`/`load`（路径非空 ≤1024 无控制字符禁 `..`）、`click`（有限数）、`click_cell`（`col+row` 或 `world:[x,y]` 二选一）、`key`（`KeyCode::from_name` 大小写不敏感+别名，`action` tap/press/release）、`set_speed`（仅 1/2/5/10/25/50/100）、`pause`（默认 true）、`quit`；未知字段/op/缺字段/类型错/重复键/空 steps/1 MiB/10,000 步全拒；`load_script` 先查 `metadata.len()` + UTF-8/IO 可读错误 | ✅ 严格、可读、边界明确；错误 `step N:` 1 起；`parse_rejects_invalid_scripts` 40+ 反例 |
| 指令语义与 V0-14 行对照 | 行要求：wait/screenshot/click/click_cell/key/set_speed/pause/save/load/quit 全部支持；`click_cell` 支持格坐标与世界像素；`key` 支持 tap/press/release；`wait` 支持 ms/ticks/frames | ✅ 超出最低要求 |
| `ScriptRunner` | `runner.rs`：每帧 `frame+1`、`elapsed+dt`、`exec.advance(dt)` → 超时/最大帧检查 → 循环执行就绪步骤；`wait` 首次记目标（`ms`=当前 elapsed+ms、`ticks`=当前 tick+n、`frames`=当前 frame+n），满足后记日志进下一步；其余同帧顺序执行；`quit` 立即 Quit；`execute Err` → `Failed("step N: ...")`；结束追加 `__summary`；`run_to_completion` 固定 `dt=frame_ms`（确定性模拟时钟，非墙钟） | ✅ 状态机清晰；`wait ms` 首帧先 `advance` 再加目标 → 实际等待约 `ms + 1 帧`（100 ms 在 60 fps 为第 7 帧/116.7 ms），有测试固定口径，可接受但建议文档明示（P2） |
| JSONL 日志 | 字段固定 `seq,step,op,frame,tick,elapsed_ms,result,detail`；`json_escape` 转义引号/反斜杠/换行/控制字符；`elapsed_ms` 3 位小数；每行以 `\n` 结尾 | ✅ 确定性、可 diff；测试双跑 `log_jsonl()` 完全相等 |
| `MockScriptExecutor` | 记录命令；`SetSpeed`/`SetPaused` 生效；10 Hz×倍率累加 tick（1× 60 fps = 0.1667 tick/帧）；`fail_on_op` 错误注入 | ✅ 适合无头测试；明确标注非真实模拟 |
| CLI 与 main 兼容性 | 分支 `main.rs`：`--screenshot-script <file>` + `--script-log <path>`（写文件或 stdout），退出码 0=completed/quit、1=超时/失败/写日志失败、2=解析/参数错；`--help`/`--smoke`/`--screenshot`/`--frames`/`--seed` 不变 | ✅ 分支内自洽；**与 main 冲突**：main `--screenshot-script` 只接受 `hud\|screens`（命名预设，`tour.rs:100`/`headless.rs:343`/`lib.rs:276-288`），分支接受任意路径；main 无 `--script-log`；main 有 `--screenshot-dir`/`--headless`/`--size`/`--style`/`--ticks`/`--metrics`/`--save-path`/`--screen`，分支基线均无（旧基线）；main 当前**无 `--shot-set`**（仅 `verify_v0.mjs` 能力探测预留） | ⚠️ **P1-1**：同名旗标双语义。试合采用 `hud\|screens` 保留为预设、其余视为脚本文件（USAGE 写 `hud\|screens\|<file.json>`），main 既有测试与 `--headless --screenshot-script hud` 全部通过；更稳妥可加 `--script <file>` 别名/按 `.json` 后缀判定并同步 `verify_v0.mjs` 能力探测 |
| 真实截图/执行器 | `run_script_headless` 始终用 `MockScriptExecutor`：只写 JSONL，**不写 PNG、不读存档、不点 UI、不注入输入**；`bevy_view` 下也只打印提示后走 Mock；`tests/screenshots/v0/` 目录不存在 | ⚠️ **P1-3**：V0-14 行验收“`--screenshot-script v0_flow.json` 产出全流程截图 + 动作日志”**未达成**；报告 §9.2 已诚实列 Open（Bevy `ScriptExecutor` 适配器留 V0-10/11），W7 T8c 验收只要求 `cargo test -p wb_app --test input_script`，故作为底座可合，但须跟踪后续任务，不能把 V0-14 标为完成 |
| stdout 混格式 | 无 `--script-log` 时先 `print!(jsonl)` 再 `println!("wb_app: script ... finished ...")` → stdout 不是纯 JSONL | ⚠️ P2：摘要改 stderr 或改为 JSON 行，避免下游 JSONL 解析器报错 |

### ③ 测试有效性 —— **PASS（真实、覆盖充分）**

- 55 项：lib 40（router 7、keymap 4、backend 4、state 2、event 2、script 6、json 2、runner 7、旧 wb_app 6）+ 集成 15（`t01` Scripted 双跑逐帧/路由全等；`t02` Null/Queued/Bevy 别名；`t03` 键位/冲突/保留/覆盖；`t04` UI 优先/穿透/滚轮；`t05` 模态/文本/IME/Tab/Enter/Esc；`t06` 运行期改键/重复/长按阈值/自定义倍率；`t07` Shift 对角平移 + 神力拖拽序列；`t08` 示例脚本与全部 op；`t09` 解析错误严格清晰；`t10` v0_flow Mock 全流程 + JSONL 字段；`t11` 超时/执行器错误/自定义 `ScriptExecutor` 可替换；`t12` 暂停等待超时 + 双跑确定性；`t13` CLI 参数兼容；`t14` 二进制脚本日志（文件/stdout）；`t15` 二进制非法脚本退出 2 + `--help`/`--smoke`/未知参数不变）。
- 断言具体（动作序列、字段、退出码、日志行数、帧/tick 值），无硬编码假通过；`t14/t15` 真跑编译出的二进制。
- 缺口：无真实 Bevy/UI 命中集成（本分支无此能力，属后续）；无 1024²/性能测试（纯逻辑无必要）；无 `--screenshot-script` 与 main `hud|screens` 共存测试（分支基线无 main 预设）；未测 `Shift+=` 缩放；`PanelId`/`WorldAction→Intent` 映射无测试（尚未实现）。

### ④ 拆包方案可行性 / 与 main 冲突面 —— **可行（已验证），但需按 cherry-pick/拷文件而非 merge**

**分支基线事实**：`6257bd1` 的父 `f5fba43` 不在 main；`git diff f5fba43..6257bd1` 恰为 16 文件（全部 wb_app + 报告）。因此：
- ❌ `git merge 6257bd1` 会把 `f5fba43` 的 `feat/i6-pipeline-roundtrip` 线（200 文件、`wb_world/passgrid.rs` 等 −67k 行级差异、`ci.yml`、`wb_headless/tests/full_stack.rs`）带入 main → 禁止。
- ✅ `git cherry-pick 6257bd1`（或拷 16 文件）只带入 app 文件，**不会**带入 W7 担心的 `wb_world/*`、`wb_save/*`、`wb_sim/src/command.rs`、`wb_headless/tests/full_stack.rs`；那些属于 `f5fba43` 祖先线，无需逐项裁决，只要不 merge 父线。
- 实测 cherry-pick 冲突仅 **4 文件**：
  1. `crates/wb_app/src/input/mod.rs`（add/add）：用 v0-14 版本覆盖；main 旧 `input/mod.rs` 的 `RoutedInput`/`route_pointer_click`/`route_key` 及 `t0_input_backends_and_routing` 随之移除（已 grep 确认 main 生产代码/其他测试无引用，仅 `app_shell.rs:146,226` 用 `ui::InputMap` 不受影响）。
  2. `crates/wb_app/src/session/mod.rs`（add/add）：保留 main 现文件，仅追加 `pub mod script;`（`bridge`/`tick_clock`/`GameSession` 等全部保留）。
  3. `crates/wb_app/src/lib.rs`（4 hunk）：保留 main 全部模块/字段/测试；追加 `pub use session::script;`、`AppConfig.script_log: Option<String>`（Default=None）、`parse_args` 的 `--screenshot-script` 双模（`hud|screens` 预设原样，其余为非空脚本路径）+ `--script-log`、USAGE 更新。
  4. `crates/wb_app/src/main.rs`（1 hunk）：保留 main 的 `--headless`/bevy 分支；在 `help` 之后、`smoke`/`headless` 之前插入“非 `hud|screens` 的 `--screenshot-script` → `run_script_headless`”分支；`run_script_headless` 函数原样迁入（`use std::path::Path; use wb_app::{AppConfig, ..., script};`）。
- 试合结果（main `4f5525d`）：`--no-default-features` 全测试 **123 passed / 0 failed**（lib 107 = main 原 74 − 旧 input 1 + v0-14 新 34；input_script 15；save_roundtrip 1）；clippy `--no-default-features --all-targets -D warnings` 通过；默认 `bevy_view` `cargo check --tests` 通过；`--screenshot-script hud` 预设与 `--screenshot-script file.json` 均工作。合并后需 `cargo fmt` 整理（试合脚本写文件产生 CRLF/use 排序差异，非代码问题）。
- 与 v0-12 冲突面：仅上述 4 文件；`hud/*`/`panels/*`/`ui/*`/`app_shell.rs`/`state.rs`/`tour.rs`/`headless.rs` 零改动零冲突（因为 v0-14 只碰 lib/main/session/input）。但**语义整合**（P1-2/P1-4）仍待 T8d：把 `InputRouter` 的 `WorldAction` 映射到 main 的 `Intent`/`UiAction`，把 `UiFrame::hit_test` 适配为 `UiHitTest`，把 `PanelId` 映射到 `wb_api::ui::PanelId`，并统一键位真源。

### ⑤ 代码质量 / 分层 / 依赖 —— **PASS**

- 依赖：`wb_app` 未新增依赖边/未改 Cargo；新代码仅 `std`；`#![forbid(unsafe_code)]`（lib/main 继承）；非测试段 0 `unwrap/expect/panic/unsafe/TODO`。
- 模块：`router.rs` 1448 行（含 7 个测试 ~560 行）、`script/mod.rs` 963（含测试）、`runner.rs` 935（含测试）、`keymap.rs` 718、`event.rs` 682——单文件偏长但职责内聚、注释/文档齐全（`#![warn(missing_docs)]` 下全 doc）。
- 确定性：`BTreeSet`/稳定排序/无 HashMap/无墙钟/无浮点入模拟（仅帧时钟 f64 与 `total_cmp`）；`InputState`/`ScriptRunner` 可 `Clone`。
- 边界：`InputRouter` 不依赖 UI 渲染；`ScriptRunner` 不依赖 Bevy/FS；`run_script_headless` 在 `main.rs` 是唯一 FS/CLI 胶水（合理）。

### ⑥ 报告一致性 —— **PARTIAL（主体可核实，5 处口径小误）**

| 报告声明 | 复核 | 结论 |
|---|---|---|
| 16 文件清单、零新依赖、`Cargo.toml` 未改 | 与 `git show --stat 6257bd1` 一致 | ✅ |
| 55 测试（lib 40 + 集成 15）、fmt/clippy/test 全过 | 复现 40+15 passed；fmt/clippy workspace exit 0 | ✅ |
| §1/§7 单测分布“script 5” | 实为 **6**（parse_example/minimal/all/rejects/oversized/load_script） | ⚠️ 小误（P2） |
| §5 `first_minute.json`（22 步） | 实为 **24 步**（`steps_done=24/24`） | ⚠️ 小误（P2） |
| §3 `InputMap` 29 动作 / 34 物理键位 | 与 `total_chords()==34` 一致；但 `keymap.rs:4,297` 头注释写“30 物理键位” | ⚠️ 代码注释小误（P2） |
| 头注“基于 main `f5fba43`；主分支其后推进到 `b574f0c`” | `f5fba43` **不在 main**（是未合 `feat/i6-pipeline-roundtrip` 合并线，merge-base `1a8754d`）；`b574f0c` 是 main 另一线 | ❌ 基线表述失实（P2，但影响合并策略判断） |
| §9 Open（Bevy 后端/执行器/手柄/改键 UI/脚本格式 RON/多指针） | 与代码一致；另应补：与 main `--screenshot-script hud\|screens` 冲突、键位与 main `F`/`0`/`F5`/`L`/菜单键冲突、双套 `InputMap`/`PanelId`、分支基线未合 main、stdout 混格式 | ⚠️ 需补（P2） |
| “`--screenshot-script v0_flow.json` 产出 8 张截图路径” | 仅下发 `ScriptCommand::Screenshot` 到 Mock，不写 PNG | ✅ 已诚实标注 Open；但措辞“8 张截图路径即基线矩阵子集”易误解，应写“待执行器落盘” |

---

## 3. 问题清单

### P0（阻塞合并/阻塞可玩）

**无。** 未发现假数据、必失败路径、panic 红线或破坏 main 的合并风险（前提是按拆包方式合并）。

### P1（合并前须处理/须裁决）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-1** | **`--screenshot-script` 同名旗标双语义**：main=`hud\|screens` 命名预设（`lib.rs:276-288`、`tour.rs:100`、`headless.rs:343`、`tour.rs:373/420/427` 测试）；分支=任意 JSON 文件路径且先于 smoke/headless 处理。直接合并会把 `--screenshot-script hud` 当文件加载 → exit 2，破坏 v0-12 7 图脚本与 `verify_v0` 能力探测 | main `lib.rs:276-288`、`tour.rs:100`；分支 `lib.rs:182-190`、`main.rs:75-89` | 采用双模：`hud\|screens` 保留预设（走 main 原路径），其余非空值视为脚本文件；USAGE 写 `--screenshot-script hud\|screens\|<file.json>`；或新增 `--script <file>` 别名并同步 `verify_v0.mjs`；保留 main `--screenshot-dir`/`--headless` 全部字段。试合已验证双模可行 |
| **P1-2** | **键位语义冲突（router 未接线但接上即回归）**：`F` main=`ZoomFit` vs v0-14/ONB=`Follow`；`0` main=暂停切换 vs v0-14/ONB=`fullmap`；`F5` 存档、`L` 语言、菜单 `Enter/N/R` 在 main 有、v0-14 `InputMap` 无；`H`/`5..7` 仅 v0-14；`G` 语义略异 | main `state.rs:698-816`、`ui/mod.rs:994-1025`、`ui/i18n.rs:167-169`；分支 `keymap.rs:298-341`、`router.rs:854-888`；ONB §6.2 | 裁决以 ONB §6.2 为准（`0`=全图、`F`=跟随、`1..7` 全档、`H` HUD），同时保留 main 扩展键（`F5` 存档、`L` 语言、菜单键由 `AppState::apply_key` 或 router 焦点/模式处理）；T8d 接线时同步更新 main `ui::InputMap` 或删除之，统一到 `input::InputMap` |
| **P1-3** | **真实执行器/输入适配器未接线，V0-14 验收未闭合**：`--screenshot-script v0_flow.json` 仅输出 Mock JSONL，不产 PNG/不点 UI/不存读档；`BevyInputBackend` 只是 `QueuedInputBackend` 别名；`UiFrame` 未实现 `UiHitTest`；`v0_flow.json` 的点击坐标与 `F` 键语义未对真实 UI 校准 | 分支 `main.rs:18-62`、`backend.rs:148-150`、`router.rs:91-110`；报告 §9.2；实跑无 PNG | 按报告/计划立后续任务（V0-10/V0-11 或 T8d/T9）：`BevyInputPlugin`（winit/bevy_input→InputEvent）、`BevyScriptExecutor`（截图落盘+建父目录、`ClickCell` 世界→屏幕、`Save/Load`→`SaveStore`、`Quit`→`AppExit`、经 `ScriptedInputBackend`/`QueuedInputBackend` 注入）、`UiFrame::hit_test`→`UiHitTest` 适配；校准两份示例脚本坐标；在此之前不得把 V0-14 标为完成 |
| **P1-4** | **双套抽象/真源**：`input::InputMap`/`input::InputAction`/`input::PanelId` 与 main `ui::InputMap`/`ui::InputAction`/`wb_api::ui::PanelId` 并存；`AppRuntime.input_map` 仅测试，生产走 `map_key→AppKey→apply_key`；`WorldAction` 与 `Intent`/`UiAction` 无映射 | main `app_shell.rs:146,226,303`、`ui/mod.rs:980-1025`、`wb_api/src/ui.rs:404-413`；分支 `keymap.rs:28-76`、`router.rs:212-340` | T8d 明确唯一转换点：`InputRouter::route → WorldAction/UiInputAction → Intent/UiAction`（映射 `PanelId::Power→PowerPicker`、`Timeline→Chronicle`、`Inspector→Inspector`、`Help→帮助`；`CameraPan/Zoom/FullMap/Follow/Locate→` 相机 `Intent`；`TogglePause/SetSpeed/Step→Intent::SetSpeed/StepOnce`；`Click/Drag/Pointer*→` 现有 `click_world`/神力拖拽）；随后移除或改造 main `ui::InputMap` 避免双源 |
| **P1-5** | **分支基线是未合兄弟线，禁止 `git merge 6257bd1`**：父 `f5fba43` 不在 main（merge-base `1a8754d`），含 200 文件旧基线差异；W7“必须拆包”实际只需只取 `6257bd1` 提交（16 文件） | `git merge-base --is-ancestor f5fba43 main`=NO；`git show --stat 6257bd1`；试 cherry-pick 仅 4 冲突 | 合并走 `git cherry-pick 6257bd1`（或按清单拷 16 文件）并解 4 文件冲突；**不要** merge 分支头；合并后 `cargo fmt`/`clippy`/`test` 全跑；更新报告“基线”表述 |
| **P1-6** | **报告口径失实（影响判断）**：声称“基于 main f5fba43；主分支其后推进到 b574f0c 未触碰 wb_app”——实际 f5fba43 非 main，main 已合 v0-12/first-screen 等大改；另 `first_minute` 步数、script 测试数、keymap 注释数小误 | 报告 §头/§5/§7/§3；`git merge-base`；实测步数 24/24 | 合并前修订报告：基线改为“基于未合 I6 线 `f5fba43`，与 main 分歧于 `1a8754d`；自身提交仅 app 16 文件”；补“与 main `--screenshot-script`/键位/双抽象冲突”与“真实执行器未接线”到 Open；修正计数 |

### P2（打磨/后置）

| ID | 问题 | 证据 |
|---|---|---|
| P2-1 | `Shift+=` 缩放潜在失效：`Equals`/`Plus` 绑无修饰键，`resolve` 精确匹配；适配器把 `Equal+Shift→Plus` 时须清 `Modifiers.shift`，否则 `Plus+shift` 不匹配 | `keymap.rs:306,354-359`；`router.rs:770-777`；报告 §9.1 |
| P2-2 | 同帧多键按下共用 `frame.modifiers`（最后事件快照），不同修饰键混按可能误判 | `state.rs:154-175`、`router.rs:732-788` |
| P2-3 | `run_script_headless` 无 `--script-log` 时 stdout 混入非 JSON 摘要行，破坏纯 JSONL | `main.rs:48-59`；实跑输出 |
| P2-4 | `InputRouter` 文档优先级（模态 2 → 文本输入 3）与代码顺序（`typing` 先于 `modal`；模态+文本框聚焦时 `Esc` 走 `Ui(Key)` 非 `Ui(Cancel)`）略不一致 | `router.rs:9-14` vs `router.rs:744-762` |
| P2-5 | `wait ms` 首帧先 `advance` 再加目标 → 实际等待 `ms + 1 帧`（100 ms→116.7 ms）；`timeout` 检查在步骤执行前（`>` 非 `>=`），临界帧可能先超时再执行 | `runner.rs:430-459,477-497`；`runner.rs` 测试 `runner_waits_ms_frames_and_ticks` |
| P2-6 | `keymap.rs` 头注释“29 动作 / 30 物理键位”与 `total_chords()==34`、测试名 `..._30_chords` 不一致（报告写 34） | `keymap.rs:4,297,517`、测试 `:522` |
| P2-7 | 示例脚本坐标/键位未对 main 真实 UI 校准：`v0_flow.json`/`first_minute.json` 用 `F`（ONB 跟随，main 现为 ZoomFit）、固定点击 (360,250)/(980,620)/(520,660)，且 `tests/screenshots/v0/` 目录不存在 | `tests/scripts/*.json`；main `state.rs:770`；分支无 `tests/screenshots/v0/` |
| P2-8 | `PanelId` 命名/语义与 `wb_api::ui::PanelId` 不一致（Power vs PowerPicker、Timeline vs Chronicle；v0-14 有 Help） | `router.rs:212-223`；`wb_api/src/ui.rs:404-413` |
| P2-9 | `parse_path` 允许绝对路径/盘符（仅禁 `..`/控制字符/超长）；本地自动化工具可接受，但若要防越界写需加根目录限制 | `script/mod.rs:363-390` |
| P2-10 | `ScriptRunner` 日志不含脚本名/视口/fps（仅 `__summary` detail 有 steps/frames/elapsed）；`MockScriptExecutor` 与真实模拟口径不同需在消费方注明 | `runner.rs:309-324,599-624` |
| P2-11 | 报告计数小误（script 单测 5→6；`first_minute` 22→24 步；`v0_flow` 8 张“路径”非实际截图）；`session::script::tests` 列表与实际测试名可对齐 | `docs/V0_14_INPUT_SCRIPT_REPORT.md:153-155,170-179` |

---

## 4. 合并/后续建议（给主进程）

1. **合并方式**：不 merge 分支头；在 main 上 `git cherry-pick 6257bd1`（或拷 16 文件），按 §2④ 解 4 文件冲突（`input/mod.rs` 用新；`session/mod.rs` 保留 main + `pub mod script;`；`lib.rs`/`main.rs` 保留 main 全部功能 + 双模 `--screenshot-script` + `--script-log` + `run_script_headless`）。
2. **必须同步处理**：P1-1（CLI 双模/别名）、P1-5（cherry-pick 而非 merge）、P1-6（报告修订）；P1-2/P1-4 在 T8d 接线前完成键位与 `WorldAction→Intent/UiAction` 映射裁决；P1-3 立 follow-up（Bevy 输入插件 + `BevyScriptExecutor` + `UiHitTest` 适配 + 示例脚本校准 + 真实截图落盘），并保持 V0-14 行状态为“底座已合/验收待执行器”。
3. **试合验收基线（main `4f5525d`）**：`cargo fmt --all -- --check`；`cargo clippy -p wb_app --no-default-features --all-targets --locked -- -D warnings`；`cargo test -p wb_app --no-default-features --locked`（107 lib + 15 + 1）；`cargo test -p wb_app --locked`（默认 `bevy_view`）；`wb_app --screenshot-script tests/scripts/v0_flow.json --script-log out/v0_flow.jsonl`（exit 0，31 行 JSONL）；`wb_app --headless --screenshot-script hud`（7 图预设不变）。
4. **清理**：审校临时 worktree/target 已删；未改 game 仓分支/main/工作树。

---

## 5. 证据索引

- 分支源码：`E:/新worldbox项目调查/game-worktrees/v0-14-input-script/crates/wb_app/src/{input/*,session/script/*,lib.rs,main.rs,session/mod.rs}`、`crates/wb_app/tests/{input_script.rs,scripts/*.json}`、`docs/V0_14_INPUT_SCRIPT_REPORT.md`。
- 对照 main（快照 `4f5525d`）：`crates/wb_app/src/{lib.rs,main.rs,input/mod.rs,session/mod.rs,state.rs,ui/mod.rs,ui/i18n.rs,tour.rs,headless.rs,app_shell.rs}`、`crates/wb_api/src/ui.rs:404-413`。
- 权威文档：`synthesis/blueprint/{V0_INTEGRATION_WIRING_PLAN.md（§7.1/T8c、T8 验收）,V0_PLAYABLE_SLICE.md（V0-14 行）,CONTENT_ONBOARDING_TUTORIAL.md（§6.2）}`、`synthesis/qa/{impl-review-v0-12-hud-panels.md,impl-review-i5-first-screen.md}`。
- 实跑日志：fmt/clippy/test 输出见审校会话；试合 worktree `_review-v014-merge`/`_review-v014-cp` 与 `E:/rust/target-review-v014*` 已清理；分支 worktree 状态空。
- 审校未修改 `game` 仓库任何文件、未合并/推送/建分支；未访问 `repos/`。
