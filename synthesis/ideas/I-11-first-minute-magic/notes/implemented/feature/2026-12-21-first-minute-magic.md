# Agent Note: I-11 第一分钟魔法（First-Minute Magic / Juice）探索结论与表现层边界

Status: implemented

## Problem

V0 垂直切片（M9）要回答的不是「世界能不能跑」，而是「玩家从双击启动到前 3 分钟的体验是否真活、真好看、想再玩一局」。当前 main `785dd4d` 的截图证据显示：真实像素地形、小人、HUD/观察器/编年史面板与 `GameSession` 都已就位，但第一分钟收到的是「技术骨架」信号——顶栏时间 `03:00` 而画面是正午亮绿（`tests/screenshots/04_world_hud_z1.png`）；观察器 `NAME/REASON/TARGET` 三行为「—」（`v0_12_02_observer.png`）；编年史只有 `PERSON #39 DIED` 这类裸 ID 英文（`v0_12_03_chronicle.png`）；神力面板写着 `CAST: V0-07 PENDING`（`v0_12_04_powers.png`）；主菜单与加载页是纯文字（`01_main_menu.png`、`03_loading.png`）。若不解决，冷启动试玩 10 问（`AGILE_PLAY_PROTOCOL.md` §6）预计只能拿 ≤4/10，M9 体验门不过；而继续往模拟里加内容既慢又撞 `AGILE_PLAY_PROTOCOL.md` §3.2 的砍单顺序。

## Decision

I-11 的探索结论把「第一分钟魔法」定义为**只读表现层的 Juice**：把已存在的真实数据（`WorldView`/`FrameDelta`/`Receipt`/`Fact`/`EventLog` 投影、逻辑 `tick`、表现时钟 `display_ms`）按正确时序送到玩家眼前，**零模拟改动、零 R0 契约改动、零存档段改动**。

- **落点边界**：全部新增代码在 `crates/wb_app/src/fx/`（`grade.rs`、`shake.rs`、`particles.rs`、`ambient.rs`、`overlay.rs`）、`crates/wb_app/src/ui/{names.rs,chronicle_text.rs}` 与既有 `raster.rs`/`headless.rs`/`screens/`/`hud/`/`panels/` 的接线；`wb_render` 仅被只读消费（`SunState::at_phase` 在 `lighting.rs:325`、`build_lighting_uniforms` `:515`、`apply_lighting` `:558`、`palette_rgb`/`BAYER_4X4`/`FLASH_DURATION_MS`、`anim` 显示时钟），`wb_sim`/`wb_world`/`wb_save` 不改一行。
- **确定性三律**：输入只来自只读视图 + 逻辑 `tick` + 表现时钟；随机性一律 `hash(seed, id, index, salt)`（同 ART-14 C 类）；表现层不写回模拟、不改 `camera` 本体（震屏只加局部整数偏移）。`world_hash` 在「特效开/关 × 减少动效开/关 × 音频开/关」下逐字节一致。
- **性能边界**：不占模拟单步 4 ms 预算；渲染帧增量 `[推算]` 0.5–1.0 ms（230,400 像素 RT 整型乘色 0.3–0.6 ms + ≤300 粒子 0.1–0.3 ms）；UI 增量 <0.1 ms；`quality` 档降级阶梯只降视觉。
- **V0 必做 Top 8**（顺序即建议落地顺序，前 3 条为「第一分钟」生死线）：① C-01 四时段色偏（CPU `grade_rt` 消费 `SunState`，`day_phase(tick) = (tick % 240)/240`）；② C-06 神力六件套（预览圈→回执→粒子→微震→toast→编年史一行）+ C-12 微震/闪白（≤2 RT px、≤100 ms、≤20% 白）；③ C-08 人名（`default_name(world_seed, person_id)` 表现层确定性派生）+ C-09 编年史人话模板与开篇条目 + C-10 观察器「一生故事」轻版；④ C-04 首帧 3 秒钩子（镜头落位 + 淡入 + C-17 开场标题）；⑤ C-03 雨/火/烟/火星粒子（+ C-14 炊烟/波光两类）；⑥ C-05 加载进度条观感（分段刻度 + 中文阶段名 + 创世小景，Esc 可取消）；⑦ C-18 神力面板去开发态与图标化（+ C-07 toast 图标/语义色/滑入，仍同屏 3 条）；⑧ C-15 主菜单活背景（只许本项目自产场景图）+ C-11 选中环/悬停提示条。
- **V1 再做**：C-02 点光/自发光（火/窗灯/闪电）、C-16 事件卡/故事推送（I-05 B-lite 只读入口）、C-19 水面帧动画与树风摆、C-20 音效接线（`--audio-null` 一致）；以及 11 种天气视觉、季节三层色偏、完整 ONB-01…12。
- **拒绝**：固定开场剧本（10 秒后才开模拟）、震屏 >2 RT px/持续抖动/全屏色差/CRT、全屏高斯 Bloom/景深、非最近邻采样、V0 引入 `bevy_light_2d` 等新渲染依赖、表现层写模拟状态、用商业游戏素材做菜单背景。
- **待主进程裁决**：DR-1 表现层边界；DR-2 人名走派生还是 `wb_sim::life::Person` 权威字段；DR-3 默认开局时刻定在白昼 `08:00–10:00`；DR-4 把「世界 RT + UI 合成 + 放大 + 编码」抽成窗口/无头共用 `compose_frame`。

## 机制边界（谁可以读什么、写什么）

- `FxDirector` 只订阅 `Receipt`/`Fact`/`FxEvent`/`EventLog` 新条目与 `tick`，产出「当前应绘制什么」的只读效果表（`VecDeque` 上限 256）；不调用 `GameSession::submit`。
- `grade_rt` / `particle_frame` / `shake_offset` / `default_name` / `format_event` 均为纯函数：同输入必同输出，可在默认 feature（无 `bevy_view`）的 `cargo test -p wb_app` 下单测（D49）。
- `ToastQueue` 仍按逻辑 tick 到期（同屏 3、普通 30 tick、高优先级 60 tick、去重 50 tick），只新增 `kind/icon` 字段；滑入淡出只用表现时钟，不加 `hit`。
- `NameResolver` 读 `world_seed` 与 `person_id` 派生 2–3 字中文名；**不写入** `WorldMap`/存档/`world_hash`。若 V1 由 `wb_sim` 增权威 `name`，必须沿用同一派生函数作为默认值，保证读档前后同名。
- 截图脚本（`tour.rs`/`headless.rs`）以 `WaitFrames(72)` 等入场动画与微震结束后再截首屏，保证双跑 `fnv1a64` 一致。

## Alternatives considered

- **在 `wb_sim` 内做「juice 系统」（点燃先加冲击伤害、震屏写进模拟状态）** — 最强理由：一处实现、窗口与无头天然一致。但会把表现写进 `world_hash` 与 8 阶段，违背 D38/D40 与确定性 L1，并让「关闭特效」改变模拟结果；否决，改为 `wb_app/src/fx/` 纯表现层。
- **V0 直接上 `bevy_view` + WGSL 单 pass 光照 + `bevy_light_2d` 点光** — 最强理由：一步到位达到 V1 画面目标。但 D49 默认 feature 为空、引入新依赖需走 `[CONTRACT-CHANGE]` 与依赖授予表，且窗口与无头截图两套路径会分裂；否决 V0 采用，作为 V1 目标（C-02/C-19）。
- **先补内容广度（更多神力/生物/天气）而不是补呈现** — 最强理由：内容多才「好玩」。但试玩 Q2/Q4/Q5 的失分点是「看不懂/没反馈」而不是「内容少」，且内容广度已被 D43/D48 冻结；否决。
- **做成固定开场演出（镜头运镜脚本 10 秒再开世界）** — 最强理由：最能保证第一印象。但违反 D40 单一真相与 FHE「不打断」；否决，改为可被任意输入打断的 `IntroAnim`，期间模拟照常推进。
- **继续让编年史保持 `PERSON #39 DIED`、名字留到 V1 权威字段再接** — 最强理由：不改两处数据。但试玩 Q4/Q5 直接归零，且派生名只需一个纯函数；否决，V0 先在表现层派生并在 V1 平滑接管。

## Consequences

- **收益**：把「第一分钟」从 ≤4/10 的预测提升到 ≥7/10（Q2/Q3/Q4/Q5 预计由 no/partial 变 yes）；所有增强由真实数据驱动、可截图 diff、可进 `verify_v0_lite` 冒烟；不改模拟与存档，合并风险低、可逐条独立回滚；为 V1 的单 pass 光照/音频/事件卡留下同构接口（`grade_rt` → WGSL、`FxDirector` → `AudioDirector`/事件卡）。
- **代价与已知上限**：① CPU 整型乘色只是 V0 近似，无法做方向光/法线/长影，夜晚观感上限低于 `LIGHTING_SHADER` 方案；② `default_name` 是表现层派生，V1 若 `wb_sim` 增权威 `name` 必须同步派生函数以免换名；③ 观察器 `REASON/TARGET` 完整度取决于 V0-06/V0-17 的投影字段，过渡期只能是「动作→最小原因」；④ 截图文基线需整体更新一次（四时段+粒子），且截图脚本需等动画/微震结束；⑤ 若 `bevy_view` 窗口 shell 不共用 `compose_frame`，窗口与无头截图会不一致（DR-4 的重访信号）。
- **重访信号**：试玩 Q3 仍为 no（昼夜不明显/夜晚看不清）；双跑截图 `fnv1a64` 不一致；帧时间 P95 >16.6 ms；V1 引入 `Person.name` 权威字段；`bevy_view` 正式成为默认可玩 shell。

## Verification

- 探索报告：`E:/新worldbox项目调查/参考项目/synthesis/ideas/I-11-first-minute-magic/exploration.md`（v1.0，2026-12-21，来源表 S01–S25，含六项专项评估与 10 问得分预期表）。
- 登记：`synthesis/ideas/IDEAS_REGISTRY.md` I-11 行（status=exploring）。
- 代码锚点：`crates/wb_app/src/raster.rs:315`（`render_world_rt`）、`crates/wb_app/src/headless.rs:44`（合成路径）、`crates/wb_app/src/app_shell.rs:589`（`advance_realtime`）、`crates/wb_app/src/tour.rs`（`FocusSettlement`/`WaitFrames`/`WaitTicks`）、`crates/wb_render/src/lighting.rs:22,325,515,558`、`crates/wb_render/src/palette.rs:120,125,129`、`crates/wb_app/src/ui/toast.rs:9-17`。
- 落地后的证明面（计划，尚未实现）：`cargo test -p wb_app` 的纯函数单测（`day_phase`/`grade_rt`/`shake_offset`/`particle_frame`/`default_name`/`format_event`）；`wb_app --screenshot-script v0` 的 4 时段 + 神力前后 + 观察器 + 编年史截图双跑 `fnv1a64` 一致；`wb_headless scenario v0_slice` 共用合成路径；`synthesis/qa/playtest-wave-N.md` 实测 10 问。
