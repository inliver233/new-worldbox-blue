# I6 音频导演数据层/状态机（`wb_render::audio`）实现审校报告

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-audio`，分支 `feat/i6-audio`，commit `48dcf40`（`impl(I6): wb_render::audio AudioDirector data model, buses/voices, 16+10+6+238 cue tables, mood FSM, event mapping + benches`），基于 `main` `b210788`；`git diff --stat b210788..HEAD`：17 文件 / +10533 −3（`crates/wb_render/src/audio/*` 12 文件 9539 行、`crates/wb_render/src/lib.rs` +14/−3、`crates/wb_render/results/audio_run1..3.txt`、`docs/I6_AUDIO_REPORT.md` 210 行）。
> 权威依据：`synthesis/blueprint/AUDIO_PLAN.md` v1.0（§0.2 不变量、§1.4–§1.5 池化/限频、§3 音乐状态机/曲目表、§4.A–4.H 238 SFX 表、§5.1–§5.2、§7.1 AUD-T01..24、§7.2 预算）、`synthesis/blueprint/ext-research-audio-assets.md`（AA-04/AA-05/AA-17）、`CONTRACTS-R0.md`（§1.5 派生层不入 `world_hash`、C-01/INV-09、C-04/GATE-06）。
> 审校方式：只读审查全部源码/测试/基准/报告；在 worktree 内独立运行 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test -p wb_render --lib`、release 复跑 `audio_bench`（`CARGO_TARGET_DIR=E:\rust\target-review-audio`）；用独立脚本把 `table.rs` 全部 270 条 `CueDef` 与 `AUDIO_PLAN.md` §4.A–4.H 表格逐字段比对，核对 `events_gen.rs` 8 子枚举与 238 个 cue 映射；另把 worktree 源码复制到仓库外临时目录（`E:/rust/review_tmp_audio/copy`，不改 worktree）追加 4 个探针测试实证基准稳态、`reset_for_load` 重复 stop、每 tick 预算豁免与限频行为。未修改 game 仓库任何文件、未做 git 写操作；复核后 worktree `git status --short` 为空。
> 环境：`rustc/cargo 1.100.1`（Win11 x86_64，20 逻辑核），未写 C 盘。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），建议在 `i5-wbrender` 合入 `main` 之后合并；无 P0。**

核心交付（4 总线 + Master、24 一次性槽 = interface 4 + effects 20、6 环境循环槽、6 音乐流、16 曲 + 10 stinger + 6 分层 + 238 SFX = 270 cue 表、248 事件 + 64 样例映射、9 态音乐 FSM/交叉淡化/ducking/分层、后端 trait + `NullBackend`）与 `AUDIO_PLAN.md` 主体逐项一致；`table.rs` 的 238 条 SFX 的 **id/优先级/并发/时长/循环/总线归属/ducking** 经脚本全量比对 **0 偏差**；纯整数、无浮点、无 `HashMap`/墙钟/RNG、`#![forbid(unsafe_code)]`、零外部依赖、不依赖 `wb_sim`/`wb_save`/`kira`/`bevy`；门禁全绿（fmt 0、clippy `-D warnings` 0、workspace 测试全过、`wb_render` 36 passed / 1 ignored）；36 条测试具实质断言（624 处 `assert*`）；基准数字可复现（我复跑 198.8 µs / 142.1 ns / 0.057 µs/tick，与报告 227.4 µs / 156.9 ns / 0.082 µs/tick 同量级）。

**P1×2（均不阻塞“数据层可合并”，但须在合并前登记/裁决或随合并补丁修复）**：
1. **P1-1 全局限频模型偏离 `AUDIO_PLAN` §1.5/§5.1 且未在报告 Open 披露**：实现为“每 10 ms 音频 tick 至多 4 个新声部”（≈400/s），对 **UI 与 priority 5 同样生效、不随模拟倍率调节、无令牌桶（1× 12/s → ≥10× 24/s）、环境循环启动共用同一预算**；探针复现：同 tick 4 条后 `CUE_PWR_LIGHTNING_STRIKE`（prio 5）与 5 条 `ui_*` 全部 `Dropped(Budget)`（`voice.rs:23`、`director.rs:549-552,704-708`、`tests.rs:691-735` 把 4/tick 固化为预期）。
2. **P1-2 基准 ③ `flush` 稳态声明与实际状态不符**：`bench.rs` 每个 `tick % 50` 在同 tick 灌 16 effects + 4 UI + 6 ambience，被每 tick 预算 4 截断（探针实测 10,000 tick 内 `max effects=11, interface=0, ambience=0, layers=3, streams=5`，`dropped_budget=3587`、`dropped_quota=813`），并非报告/结果文件/`bench.rs:11-12,164,241` 所称“16 effects + 4 interface + 6 环境循环 + 当前曲 + 3 分层 + stinger”。数字本身可复现，但测的是显著更轻的状态（不覆盖 interface 槽、环境槽、满 24 槽扫描）。

P2×11（见 §8）：交叉淡化中途 `reset_for_load` 导致同一 `VoiceId` 两次 `Stop`（探针复现）；报告 §2.2 称 reset “以 2 s 淡出全部活跃声部”不实（一次性 100 ms/环境 1.5 s/曲目 2 s）；`bench.rs:6` 写 64 事件实为 16 样本；reset 不清 `last_played`（冷却跨读档残留）；分层低于门限即 `Stop`（偏离 §3.2 “保留时钟同步静音避免重启错拍”）且 =lo 时激活 gain 0 空声部；stinger 表全 prio 5 致“更高优先级替换”不可达；`CueDef` 无 `caption` 字段；报告缺 AUD-T01..24 逐项归属矩阵；`AudioCmd::BusVolume` 死变体 + 队列满时可能丢 `Start` 留 `Fade`；duck 恢复期再触发会跳回 -6 dB；`play_cue_weighted` 仅存权重，距离/pan/bucket/AudioRng 未实现（Open #3 已披露）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 与 `AUDIO_PLAN`/AA-xx 一致性（表/映射/FSM/总线/池/抢占/ducking） | 8.6 | 270 表全量比对零偏差；248+64 映射全可达；FSM 9 态/最短停留/45 s/交叉淡化/Genesis 一次性/Endgame 永久/Menu 覆盖均对齐；4.G 分流、stinger 名义常量、空间桶/环境混合在 Open 诚实列出。扣分：限频模型偏离且未披露（P1-1）；分层停播策略偏离 §3.2；caption 字段缺失。 |
| 2. 确定性 / 不入 `world_hash` / 隔离 | 9.5 | 全整数无浮点、无 `HashMap`/墙钟/RNG；`determinism` 与 `volume_and_mute_do_not_change_logic` 实质验证；无 `wb_sim`/`wb_save`/`kira` 依赖；音频状态不参与任何哈希路径。 |
| 3. 基准复核 | 7.0 | ① ② 数字可复现且方法学正确；③ `flush` 数字可复现但稳态未达到所宣称的满配置（P1-2），`bench.rs` 注释 64 vs 16 不一致。 |
| 4. 36 测试质量 / 安全 / 依赖 / 报告诚实性 | 8.7 | 36 测试 624 断言，正反/边界/确定性/静音隔离/竞态齐备；`forbid(unsafe_code)`、零外部依赖、`Cargo.toml` 未改；报告 Open 9 条覆盖 kira/空间桶/AUD-T/4.G/stinger 名义常量等，但遗漏限频偏差、reset 淡出时长与基准稳态表述不实。 |
| 5. 可合并性 | 8.5 | 基于 `b210788`，`main` 现 `85801d1` 未触碰 `wb_render`；与 `feat/i5-wbrender` 仅在 `crates/wb_render/src/lib.rs` 文本冲突（模块表/头注释/`pub mod` 插入），无 Cargo/锁文件冲突；建议 `i5-wbrender` 先合、`i6-audio` 随后 rebase 并在其上跑门禁。 |
| **总评** | **8.4 / 10** | 有条件通过；数据层质量高、范围克制；P1-1 需主进程裁决（补令牌桶/豁免或显式登记为 wb_app 后续），P1-2 合并前更正基准填充与报告字面即可。 |

---

## 1. 检查项 1：`crates/wb_render/src/audio/**` 与 `AUDIO_PLAN.md`/AA-xx 一致性 — **PARTIAL**（P1-1 限频；其余 PASS）

### 1.1 四总线 / 音量 / 混音（`bus.rs`）— PASS

- `Bus::{Master, Ambience, Effects, Interface, Music}`（`bus.rs:10-21`），`DEFAULT_LEVELS = [80,70,80,60,50]`（`bus.rs:89`），`gain = level²` 定量 Q12（`bus.rs:64-67`，4096=1.0），`effective_gain_q12 = master × bus ÷ 4096`（`bus.rs:147-155`）。
- 独立复核：`50→1024、60→1475、70→2007、80→2621、100→4096`；子总线默认有效增益 Music 655 / Ambience 1284 / Effects 1677 / Interface 943，与报告 §2.1 一致。
- `DB_GAIN_Q12` 37 项查表（-30..+6 dB）逐项与 `round(10^(db/20)×4096)` 比对偏差 ≤1 LSB（`bus.rs:70-86`）；`-6 dB = 2053`、`+1/2/3 dB = 4596/5157/5786` 与 §7.2/§3.2 一致。
- 静音仅影响 `effective_bus_q12`，不参与任何决策（`bus.rs:138-155`；测试 `volume_and_mute_do_not_change_logic`、`flush_emits_bus_volumes_on_init_and_change`）。

### 1.2 Cue 表（`table.rs`）— PASS（脚本全量比对）

独立脚本（解析 `AUDIO_PLAN.md` §4.A–4.H 全部 238 行表格与 `table.rs` 270 条 `CueDef`）结果：

| 检查 | 结果 |
|---|---|
| 计数 | `MUSIC_DEFS 16 + STINGER_DEFS 10 + LAYER_DEFS 6 + SFX_DEFS 238 = CUE_COUNT 270`（`table.rs:3278-3280`；`lib.rs` 编译期数组长度约束） |
| 顺序/前缀 | `music 0..16`（`mus_`）→ `stinger 16..26`（`stg_`）→ `layer 26..32`（`lyr_`）→ `sfx 32..270`（`ui_ 24, pwr_ 56, cr_ 66, hum_ 31, civ_ 18, wx_ 24, amb_ 19`）；270 个 `CUE_*` 常量与下标一一对齐 |
| id 唯一/小写蛇形 | 270 唯一，无空/首尾 `_`/`__`；按名往返一致（`tests.rs:47-76` 补强） |
| SFX id 来源 | 238 个 id **全部**命中 `AUDIO_PLAN.md` §4.A–4.H 表格，缺 0、多 0（非占位生成） |
| 优先级（"优先级"列） | 238/238 一致 |
| 并发（"并发"列首数） | 238/238 一致 |
| `looped` | 38 条：19 个 `amb_*` + 17 条 4.G 循环 + `cr_swarm_buzz`（§4.C "循环 1–2 s"）+ `hum_work_saw`（§4.E "循环 0.6–1.2 s"）——与表意一致 |
| `duration_ticks`（非循环 SFX） | 按"最长段上界，10 ms/tick 向上取整"复算 0 偏差（如 `pwr_lightning_strike` 尾 3 s→300、`hum_cough` 350 ms→35、`ui_hover` 50 ms→5、`wx_tsunami_wave` 6 s→600） |
| `bus` | 4.A→Interface；4.B–4.F→Effects；4.H→Ambience；4.G 循环 17→Ambience、一次性 7→Effects；0 偏差（4.G 分流已在报告 §6-7 披露待裁决） |
| `duck_group` | 全部 stinger + 22 条 `priority ≥ 5` 的 SFX = Music（与 §3.2 逐条吻合，0 偏差；名单与报告一致） |
| `gain_db` | 全 0（资产按 LUFS 母带，合理） |
| 冷却 | 显式节流：`ui_hover 6`、`ui_slider_tick 5`、`pwr_raise/lower/flatten/smooth/paint_ground 20`、`hum_build_damage 50`、`hum_cough 150`、`civ_drums_war 800`、`civ_coin 200`；UI 其余 10、其余一次性 10、循环 0、stinger 100（表外派生，合理） |
| 音乐/stinger/分层字段 | 16 曲 `looped=true, cooldown=0, duck=None, priority=1`；10 stinger `looped=false, priority=5, duck=Music`；6 分层 `looped=true, max_voices=1` |

`CueDef::needs_caption()` 仅按 `priority >= 3`（`cue.rs:129-131`），缺独立的 `caption` 标记字段（AUDIO_PLAN §0.2 第 10 条为“优先级 ≥3 **或**标记 caption”）→ P2-7。

### 1.3 事件映射（`events_gen.rs` + `event.rs`）— PASS

- 脚本核对：8 子枚举变体数 = 24/56/16/50/31/18/24/19 = **238**，每个 `cue()` 映射到 1 个唯一有效 cue 共 238 臂；`MetaEvent` 10 条；`AudioEvent` 共 **248**；`all_events()` 恰好 248；测试验证映射并集 = `16..26 ∪ 32..270`（10 stinger + 238 SFX，`tests.rs:1299-1336`）。
- 元事件映射与报告 §2.5 一致：`WorldBorn→stg_world_born`；`WarDeclared→stg_war_declared+civ_horn_war`；`PeaceSigned→stg_peace_signed`；`DisasterWarning→stg_disaster_warning`；`DoomStarted→stg_doom_start+pwr_doom_start`；`DoomEnded→stg_doom_end+pwr_doom_end`；`Victory→stg_victory`；`Defeat→stg_defeat+civ_city_fallen`；`EraUp→stg_era_up+civ_era_up`；`MythSummoned→stg_myth_summon+pwr_summon_myth`（`event.rs:63-76`）。
- `EVENT_SAMPLES` 逐项脚本计数 64 条（8/12/5/5/6/6/8/4/10），每条与 `event_cues` 逐项核对；`CueList` 内联 4 零分配（`cue.rs:147-242`，`tests.rs:244-269`）。
- 报告诚实：Open #2 明确 248 事件枚举为 `sfx_map.ron` 的 Rust 镜像，`Fact/Cue/ChronKind/PowerOp/WeatherKind/HazardKind → AudioEvent` 翻译层留 `wb_app::audio`。

### 1.4 声部池 / 优先级 / 抢占 / 冷却 / 合并（`voice.rs` + `director.rs`）— PASS（限频除外，见 §3）

- 池常量：`MAX_VOICES 24 = MAX_INTERFACE_VOICES 4 + MAX_EFFECT_VOICES 20`、`MAX_AMBIENCE_VOICES 6`、`MAX_MUSIC_STREAMS 6 = 1+1+1+MAX_ACTIVE_LAYERS 3`、`MAX_PENDING_CMDS 256`（`voice.rs:10-25`；`director.rs:1354-1359` 编译期断言）。
- 权重 `weight_q = (priority.min(5)+1) × heard_q8`（`director.rs:488-498`），`heard < 3`（≈0.01）丢弃（`voice.rs:27`、`director.rs:490-493`）；抢占须 **严格大于**最弱者 `(weight_q, start_tick, slot)` 最小者（`director.rs:583-603,1317-1351`）；抢占 40 ms `Fade(→0)` + 到期 `Stop`（`director.rs:617-623`）；等权不抢、高权抢最弱（`tests.rs:616-641`）；effects 20 满额、低权丢弃、prio 5 抢占 + duck + 到期 stop（`tests.rs:537-613`）。
- 冷却：`tick < last_played + cooldown_ticks` → `Dropped(Cooldown)`（`director.rs:541-547`）；同 tick 合并 `+1..+3 dB` 上限（`director.rs:515-538`，`tests.rs:456-512`）；同 cue `max_voices` 非循环满额 → `Quota`、循环满额 → `Merged`（`director.rs:554-573`）；每音效并发与回收 `voice_finished`（`director.rs:1237-1255`）。
- 暂停：`set_paused(true)` 淡出并停全部 `Effects` 一次性声（含 `EffectLoop`），拒绝新 `effects` 请求，保留音乐/环境/UI（`director.rs:1153-1176`；`tests.rs:644-689`）；循环停止 `stop_loop` 1.5 s 淡出（`director.rs:781-816`）；环境循环 6 槽去重/抢占/停止（`tests.rs:1478-1527`）。
- 路由：`Music`/`Layer` → `NotPlayable`、`Stinger` → `play_stinger`、`looped && bus == Ambience` → 环境池、其余 → 24 槽（`director.rs:480-503`）。表内 `bus == Ambience` 的 36 条全部 `looped`，`Effects` 的 2 条循环（`hum_work_saw`、`cr_swarm_buzz`）走一次性池 `VoiceRole::EffectLoop` 且受暂停停止——自洽。

### 1.5 音乐状态机 / 交叉淡化 / stinger / 分层（`music.rs` + `director.rs`）— PASS（含 P2-5/P2-6）

- 9 态优先级 200/100/80/70/60/50/40/25/20，最短停留 0/∞/20/60/20/25/45/30/45 s（`music.rs:63-91`）与 §3.1 表逐项一致；`pick_mood` 仲裁序 `Menu > Endgame > Cataclysm > Genesis > War > Myth > Sorrow > Whimsy > Peace`（`music.rs:206-225`）；Whimsy 默认关（`music.rs:200`、`MusicInputs::peace()`）。
- 子曲映射全对：Menu→overture；Endgame→eclipse/ashes；Cataclysm→omen(<0.5)/ruin；Genesis→awakening；War→march/siege；Myth→dragon(dragon_present)/sanctum；Sorrow→famine；Whimsy→arcade；Peace→night/dawn/hearth（`music.rs:228-274`）；`mus_era_triumph` 不入情绪池已在报告 §2.4/Open #5 披露。
- 迁移规则（`music.rs:581-718`）：首次 None→`Start` 3 s 淡入；Menu 进出不受 dwell/45 s 限制并回 `previous_mood`；Endgame 永久锁定（仅 Menu 可覆盖）；Genesis 一次性 + 120 s 超时（`GENESIS_MAX_TICKS=12000`）；其它切换需 `mood dwell` 且 `track ≥45 s` 且交叉淡化空闲；情绪切换 4 s、子曲 3 s 交叉淡化；旧曲 `Fade(→0)` + 到期 `Stop`、新曲 `Start+Fade(0→vol)`（`director.rs:978-1019`）。测试覆盖 `tests.rs:757-1066`（含 MenuReturn/GenesisTimeout/SubTrack/Endgame）。
- Stinger 不打断音乐：当前曲目声部保持、无 `Stop`；占用音乐流 1 路；duck -6 dB / 150 ms 进入 / 3 s 恢复；同 cue 合并；到时（800 tick 名义）自动 20 tick 淡出 + `Stop`；`end_stinger` 提前结束并立即恢复（`director.rs:387-404,819-915,419-421`；`tests.rs:1069-1163`）。名义 8 s 常量已在 Open #6 诚实披露。
- 分层：6 条 `LAYER_RULES`（War 3 条 250–550/500–800/600–900、Myth 350–750、Cataclysm 200–600、Peace 夜 pad 300–700，吻合 §3.2 推荐阈值）；`layer_gain_q12` 整数 smoothstep（`music.rs:383-394`），复核 700→3033、700→1061、500→3456/1296、400→2048 均精确；激活/调整/关闭与 `LAYER_GAIN_DEADBAND_Q12=32`、流上限 6、跨情绪强制关闭（`director.rs:1066-1149`；`tests.rs:1166-1294`）。
- 偏差（P2-5）：强度低于 `lo` 时发 `Fade(→0,150)` 并 `Stop` 分层声部（`director.rs:1116-1128`），而 §3.2 写“低于 lo 时 gain=0（保留时钟同步但静音，避免重启错拍）”；`update_layers` 判 `want = val >= lo_q`（`director.rs:1073`）在恰好 `lo` 时会激活增益 0 的空声部。数据层亦无节拍相位/Clock 字段，若要后端做 kira Clock 对齐需在交接中说明。

### 1.6 后端 trait 与 flush（`backend.rs` + `director.rs`）— PASS

- `AudioBackend` 4 方法 `start/stop/set_volume/fade`（`backend.rs:19-28`），`NullBackend` 记录全部调用并提供 `start_count/stop_count/has_stop/last_volume`（`backend.rs:97-181`）；`AudioCmd` + 256 上限 + `cmd_dropped`（`director.rs:330-336`；`tests.rs:1565-1593`）。
- `flush` 顺序：`advance` → 逐总线有效增益变化（首次 5 条）/含 music duck → 排空命令队列 → `retiring` 到期 `stop`（`director.rs:1264-1312`）；每次启动均 `Start` 后紧跟 `Fade`（`director.rs:658-666,763-771,892-900,1053-1061`）。
- 报告对 `wb_app` 接入 kira/AA-04/AA-05/AA-17 的描述均属实（已核对 `ext-research-audio-assets.md:391-393,588-601`）：`settings_loader` RON 字段 0.27.0 `file→asset`、kira 0.12.6 无 Opus→OGG 一律 Vorbis、ducking/compressor 可下沉 kira `AudioTrack` 保留音量补间回退。

### 1.7 音量预算/限频 — **PARTIAL（P1-1）**，详见 §3。

---

## 2. 检查项 2：确定性、隔离与“不入 `world_hash`” — **PASS**

- 全模块（除 `bench.rs` 的 `Instant`）无 `f32/f64`、无 `HashMap/HashSet`、无 `Instant/SystemTime/rand`（grep 实测 0 命中）；数组/切片固定顺序扫描，`BTreeSet` 仅测试用；`next_voice_id` 单调、`Vec` 命令队列与 `retiring` 顺序确定。
- 音频 tick = 10 ms 真实时间（`voice.rs:31-34`），独立于 `wb_sim::Tick`；模块不读取任何模拟状态、不依赖 `wb_sim`/`wb_world`/`wb_save`（`Cargo.toml` 仅 `wb_core`/`wb_api`，`Cargo.lock` 无新增）；`lib.rs` 仅 `pub mod audio;`，无其它 crate 引用 `wb_render::audio`。
- 测试 `determinism_same_events_same_decisions`：同一 23 事件脚本两次运行，决策轨迹/声部 ID/后端日志/统计逐项相等（`tests.rs:1377-1458`）；`volume_and_mute_do_not_change_logic`：抖动音量/静音后轨迹一致、非 `SetVolume` 后端调用一致（`tests.rs:1460-1475`）。
- 结论：开/关音频、音量/静音/ducking 均不触及模拟与 `world_hash`；符合 §0.2 第 1/12 条与 `CONTRACTS-R0` §1.5。

---

## 3. P1-1：全局限频与 `AUDIO_PLAN` §1.5/§5.1 的偏差（探针实证）

`AUDIO_PLAN.md:156`：“effects 总线令牌桶：1× 时 12 个/s，随模拟倍率亚线性提升到 ≥10× 时 24 个/s；**UI 音与 priority 5 豁免**；超过时按权重丢弃并计数”；§5.1 表（`:718-728`）：暂停 0、1× 12/s、2×–5× 13–15/s、10×–25× 16–20/s、50×–100× 22–24/s 且只保留 priority ≥3 与合并声部。

实现（`voice.rs:23`、`director.rs:410-413,549-552,704-708`）：
- `MAX_NEW_VOICES_PER_TICK = 4`，每 10 ms tick 重置，一次性池与环境循环池共用，无总线区分、无优先级/UI 豁免、无模拟倍率输入。理论 ≤400 新声部/s（远高于 12–24/s；实际由 24 槽/时长/冷却约束）。
- 探针（临时副本 `probe_budget_exemption_and_rate`）：同 tick 依次 `pwr_rain_start/ snow_start/ fog_start/ heatwave` 4 条 `Started` 后，`pwr_coldwave`（prio 2）与 **`pwr_lightning_strike`（prio 5）** 均 `Dropped(Budget)`；随后 5 条不同 `ui_*`（含 `ui_error`/`ui_notify` prio 3）**全部** `Dropped(Budget)`。
- 现有测试 `per_tick_budget_and_merge_exemption`（`tests.rs:691-735`）与 `on_event_plays_maps_and_respects_cooldown_budget`（`tests.rs:1356-1369`）把 4/tick 固化为预期；报告 §2.2 第 8 条只陈述规则，**Open（§6）未列该项**（Open #3 仅列 bucket 合并/距离/变体）。
- 影响：高倍率/灾害爆发帧下 UI 回执音与 prio 5 关键音（雷击/龙吼/末日）会被 `Budget` 丢弃，与 §1.5 的豁免直接冲突；且 wb_app 接倍率映射时无可配置入口。
- 建议（二选一）：(a) 在 `AudioDirector` 补令牌桶（`tokens` + 由 wb_app 喂入的 `sim_speed`/每 tick 补充速率，`Bus::Interface` 与 `prio == 5` 跳过令牌），保留 4/tick 仅作突发上限并补豁免/倍率测试；(b) 至少在报告 §6 Open 明确“12→24/s 令牌桶与 UI/prio 5 豁免未实现，当前 4/tick 仅为每 tick 突发上限，留 wb_app 令牌桶先行合并后调用 `play_cue`”，并在 §2.2/test 名中避免“限频”歧义。

---

## 4. 检查项 3：基准复核 — **PARTIAL（P1-2）**

### 4.1 复跑结果（release，`CARGO_TARGET_DIR=E:\rust\target-review-audio`，同机 i7-12700H 级/20 线程）

| 指标 | 提交 3 轮（run1/2/3）→ 报告三轮中位 | 本审校复跑（单次调用内 3 reps 中位） |
|---|---|---|
| ① 1k 事件（1000 事件；4 事件/tick；每 10 事件 `update_music`） | 241.0 / **227.4** / 139.6 µs → 227.4 µs | **198.8 µs**（reps 229.70/198.80/190.80） |
| ② 10k `play_cue`（32 cue 轮转，1 tick 间隔，默认优先级） | 1432.8 / 2083.5 / 1569.2 µs → 156.9 ns/call | **142.1 ns/call**（1421.0 µs） |
| ③ `flush` 稳态（声称 16+4+6+曲+3 层+stinger；10,000 tick） | 0.091 / **0.082** / 0.053 µs/tick → 0.082 µs | **0.057 µs/tick**（0.062/0.057/0.057） |

- 提交的 `audio_run1..3.txt` 与报告 §5 表一致（报告取 3 轮中位：① 227.4、② 156.9、③ 0.082，计算正确）；本机复跑同量级、无异常偏差，数字可复现。
- ① 的“最坏批量”口径合理（一次性灌 1000 事件且每 10 事件 `update_music`）；② 单次 `play_cue ≈ 0.14–0.16 µs` 合理；两者均低于 §7.2“主线程 `AudioDirector ≤0.2 ms/帧 P95`”预算（且基准只测数据层，真实 kira/DSP/解码按报告 Open #1/#9 明示未测）。

### 4.2 P1-2：③ 的“稳态”实际远未达到宣称配置

- `bench.rs:166-187` 在 `tick % 50 == 0` 的同一 tick 内连调 16 fill + 4 UI + 6 amb 共 26 次 `play_cue`；`play_cue` 先 `advance(tick)`，该 tick 预算仅 4 条，因此第 5 次起全部 `Dropped(Budget)`（UI 与 ambience 永远排在 fill 之后，**从未启动**）。
- 探针 `probe_bench_flush_steady_state`（完全复刻 bench 循环，统计 10,000 tick）：`max_eff=11, max_if=0, max_amb=0, max_layers=3, streams=5`；`started_total=817, dropped_budget=3587, dropped_quota=813, expired_total=792`。即稳态实际上是 ~8–11 个 effects（每 50 tick 补 4 个、按长短过期）+ 曲目 + 3 分层 + stinger（5–6 路音乐流），**0 个 interface、0 个环境循环**。
- 因此 `bench.rs:11-12,164,241`、`audio_run1..3.txt` 头行、报告 §5 表 ③ 的“16 effects + 4 interface + 6 环境循环 + 当前曲 + 3 分层 + stinger”不实；`flush` 的 `advance` 24 槽过期扫描与 `retiring` 扫描未在满槽下测量（偏差量级预计仍远低于 0.2 ms/帧，但声明与实测状态不符，且掩盖了 P1-1 的预算问题）。
- 修法：fill 改为跨 tick 摊开（例如每 tick 1–2 条、到 tick 20 前补满）并用 `assert_eq!(active_oneshot_on_bus(Effects), 16)` / `Interface==4` / `active_ambience_count()==6` / `music_stream_count()==6` 锁定稳态后再开始计时；同步更正 `bench.rs` 注释与报告。
- 另：`bench.rs:6` 注释“64 个混合事件”与代码 `[AudioEvent; 16]`（`bench.rs:44-61`）不一致（P2-3）。

---

## 5. 检查项 4：36 测试质量 — **PASS**（附小缺口）

- 实测 `cargo test -p wb_render --lib`：**36 passed, 0 failed, 1 ignored**（ignored 为 `audio_bench`）；`cargo test --workspace` 其余 crate 既有测试全过；`cargo clippy --workspace --all-targets -- -D warnings` 通过；`cargo fmt --all --check` 通过。
- 测试清单报告 §3 的 36 项与代码逐一对应；1593 行内 624 处断言，非空壳：表完整性 5 条（含全表遍历范围/前缀/分类/样点）、总线与 flush 2 条、`play_cue` 流程 10 条（冷却边界 0/5/9/10、合并 +1/+2/+3 上限与后端 Fade、max_voices、20 满额抢最弱 + 40 ms 淡出 + stop 幂等、等权不抢、heard<3、暂停/恢复、每 tick 预算与合并豁免、priority 裁剪与权重公式）、音乐 8 条（仲裁/子曲、初始淡入、45 s 阻塞 + 4 s 交叉淡化 + 旧曲 stop、Peace 歌单、Menu 覆盖返回、Genesis 一次 + 超时、Endgame 永久）、stinger/duck 2 条（含恢复中点 3074、Music 有效增益 328、无 stop 曲目）、分层 2 条（4096/3033/1061/302、3456/1296、smoothstep 端点）、事件 2 条、确定性/音量隔离 2 条、环境循环/读档/队列 3 条。
- 独立测试质量复核：抽样断言数值均与公式复算一致（如 `brass=3033`、`choir=1061`、`perc(300)=302`、duck 恢复中点 3074、Music 有效增益 655/328）。
- 缺口（P2，不阻塞）：① `reset_for_load` 测试未覆盖“交叉淡化进行中 reset”路径（掩盖 P2-1）；② 无限频令牌桶/豁免测试（因 P1-1）；③ 未断言 stinger 到时在 `music_stream_count()` 上限的边界；④ `tests.rs:1` 注释仍写“≥22 条”。

---

## 6. 检查项 5：`#![forbid(unsafe_code)]`、零外部依赖、无 kira、报告 open 诚实 — **PASS（PARTIAL：open 遗漏见 P2）**

- `crates/wb_render/src/lib.rs:20` `#![forbid(unsafe_code)]`；grep 音频模块无 `unsafe` 代码（仅注释提及）；workspace lints `unsafe_code = "forbid"`、`missing_docs = "warn"` 下 clippy `-D warnings` 通过（全部公有项有文档）。
- `crates/wb_render/Cargo.toml` 未改（仅 `wb_core`/`wb_api`）；`Cargo.lock` 无新增依赖；音频源码无 `bevy`/`kira` 依赖（仅文档注释指向 `wb_app` 的 `KiraBackend`）。
- 报告 Open（§6 9 条）逐项核验：
  - #1 `wb_app` 接 `bevy_kira_audio 0.27.1`/`kira 0.12.6`、关闭 Bevy `audio`、OGG=Vorbis、`settings_loader` `asset`、`--audio-null` JSONL、挂 `Update` 末/`Last` —— 诚实且与 AA-04/05/17 一致。
  - #2 资产键占位/`sound_defs.ron`/`sfx_map.ron`/`audio.lock.json`（AUD-T24）—— 诚实。
  - #3 80 m 桶合并、距离衰减、pitch 抖动、变体抽取、`AudioRng` 未含 —— 诚实（`play_cue_weighted(heard_q8)` 已留入口）。
  - #4 环境参数化混合（7×7 采样/权重/6 路/30 s 释放/2.5 s 平滑）留 wb_app —— 诚实。
  - #5 Peace 休止、自然结束回调、`mus_era_triumph` 触发、AudioRng 轮换未建模、45 s 从严解释 —— 诚实。
  - #6 stinger 800 tick 名义常量 —— 诚实。
  - #7 4.G 循环 17→Ambience、一次性 7→Effects，待主进程裁决 —— 诚实且已核对表内确为 17/7。
  - #8 字幕/可访问性留 wb_app/UI —— 基本诚实，但未点名 `CueDef` 无 `caption` 字段（P2-7）。
  - #9 真实设备 AUD-T11/T12/T21 未实测 —— 诚实。
- **遗漏**：P1-1（限频偏差）、P2-2（reset 淡出时长）、P1-2（基准稳态）、P2-4（reset 不清冷却）、P2-5（分层停播 vs 静音）、P2-8（AUD-T 全量归属矩阵）。报告 §2.2 L55 称 4/tick 为预算但未标“替代性实现”；§2.2 L62 与代码不符。

---

## 7. 检查项 6：可合并性（基于 `b210788`；`main` 现 `85801d1`；`feat/i5-wbrender` 待合）

- 基线差异：`git diff --name-only b210788..main -- crates/wb_render` 为空；`main` 自 `b210788` 增加 `85801d1`（wb_world worldgen）与 `1736fc8` 等，只触及 `wb_world`/`wb_headless`/`wb_path`/`wb_save`/`wb_sim`/`Cargo.lock`/docs 等，**不触及 `wb_render`** → 音频分支对 `main` 无语义冲突。
- 与 `feat/i5-wbrender`（`fb3d3e9`，merge-base `d99793a`）的冲突面：
  - **`crates/wb_render/src/lib.rs`（唯一文本冲突文件）**：i5 把 lib.rs 从 17 行扩为 ~108 行（`#![warn(missing_docs)]`、文档模块一览表、`pub mod anim/atlas/camera/instance/layer/lighting/palette/quality/shaders/tiles/ui/vec;`、大量 `pub use`、结尾 `use wb_api as _; use wb_core as _;`）；音频分支对 lib.rs 只改头注释（+8 行音频段、禁止依赖加 `bevy_*`/`kira`、状态行）并在 `#![forbid(unsafe_code)]` 后插 `pub mod audio;`。两分支都改动了同一注释块与 `pub mod` 区域 → 合并时冲突预期在头注释与 `pub mod` 插入点。
  - 建议解冲突：**取 i5 版 lib.rs 为底**，在其模块列表加 `pub mod audio;`（建议置于 `pub mod anim;` 前或 `pub mod ui;` 后保持字母序），文档“模块一览”表追加 `[`audio`]` 行，头注释保留 i5 的职责/依赖边界并追加音频段与“禁止依赖 `bevy_*`/`kira`”，保留 i5 结尾两条 `use ... as _;`。`#![warn(missing_docs)]` 无风险：音频分支在工作区 `missing_docs=warn` 下已零告警通过。
  - 其它文件无冲突：`crates/wb_render/Cargo.toml` 两分支均未改；结果文件命名不同（音频 `results/audio_run1..3.txt` vs i5 `results/run1..3.txt`）；i5 新增 `examples/bench_render.rs`、`shaders/*.wgsl`、`crates/wb_app/**`、`Cargo.lock`，音频均未触碰；音频新增 `docs/I6_AUDIO_REPORT.md` 与 i5 `docs/I5_WBRENDER_REPORT.md` 各不相干。
  - `wb_app`：i5 在 `crates/wb_app/Cargo.toml` 加可选 `bevy =0.20.1`（`bevy_view` feature，默认关），音频无 wb_app 改动 → 音频的“wb_app 接 kira”后续任务需在 i5 合入后基于其 wb_app 骨架进行（kira/bevy_kira_audio 依赖授权另走 TOOLCHAIN/DEP 授予表）。
- **合并顺序建议**：① 先合 `feat/i5-wbrender` 到 `main`（按既有审校意见）；② 将 `feat/i6-audio` rebase 到新 `main`（预期仅 lib.rs 冲突，按上解）；③ 在结果上重跑 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test --release -p wb_render --lib audio::bench -- --ignored --nocapture`；④ 若按 P1-1/P1-2 修复（令牌桶/豁免或改 Open 明示、bench 摊开填充并改注释/重录 `audio_run*.txt`），建议随合并补丁或独立 follow-up（分支有 `fix/i6-audio` 先例）完成，并在报告 §5/§6 更新。
- 不阻塞合并的注意事项：i5 合入后 `wb_render` 若引入 `#![warn(missing_docs)]`+`missing_docs` 保留；音频 `mod.rs` 的 `#![allow(clippy::module_inception)]` 无害；`bench.rs` 用 `Instant` 仅在 `#[cfg(test)]`（符合 DEV_STANDARDS 基准计时豁免）。

---

## 8. 问题清单（P0/P1/P2）

### P0
- 无。

### P1（合并前须主进程裁决/修正）
1. **P1-1 全局限频偏离 `AUDIO_PLAN` §1.5/§5.1 且 Open 未披露**：`voice.rs:23`、`director.rs:410-413,549-552,704-708`；无 12→24/s 令牌桶、无倍率输入、UI 与 priority-5 未豁免、环境循环共用预算；探针实证 prio-5 与 UI 在每 tick 第 5 条起被 `Budget` 丢弃；`tests.rs:691-735,1356-1369` 固化 4/tick；报告 §2.2 L55 仅陈述规则、§6 未列。修法见 §3。
2. **P1-2 基准 ③ `flush` 稳态声明不实**：`bench.rs:11-12,164,166-191,241`、`results/audio_run1..3.txt`、报告 §5 L191；探针复刻得 `max_eff=11, if=0, amb=0, layers=3, streams=5`，`dropped_budget=3587, dropped_quota=813`；未测到所宣称的 16+4+6 满稳态。修法见 §4.2。

### P2（建议改进/记录，不阻塞）
1. **P2-1 交叉淡化中途 `reset_for_load` 对旧曲重复 `Stop`**：`director.rs:992`（Crossfade 已 `retiring.push((old.id, tick+ticks))`）与 `director.rs:1215-1222`（reset 对 `fading_voice` 再 `retiring.push((v.id, tick))`）。探针 `probe_reset_during_crossfade_double_stop`：`old_id=VoiceId(1)` 在 tick 5100 与 5400 各收一次 `Stop`（`stops_total=3`，`retired_total=3`）。建议 reset 时把该 `id` 从 `retiring` 中移除（或 `retiring.clear()` 后按需重建），并补测试。
2. **P2-2 报告 §2.2 L62 reset 淡出时长不实**：实际一次性声 `PAUSE_FADE_OUT_TICKS=10`（100 ms，`director.rs:1185-1193`）、环境循环 `LOOP_FADE_OUT_TICKS=150`（1.5 s，`:1195-1206`）、`fading_voice`/stinger 立即（`ticks: 0`，`:1215-1230`）、仅当前曲 `LOAD_GRACE_TICKS=200`（2 s，`:1207-1214`）。建议报告按实际写，或统一为 2 s。
3. **P2-3 `bench.rs:6` 注释“64 个混合事件”与代码 16 样本（`:44-61`）不一致**；`bench.rs:9` 注释写“64 条 cue”与代码 32 cue（`:86-119`）不一致。
4. **P2-4 `reset_for_load` 不清 `last_played`**（`director.rs:1180-1234`）：`last_played` 字段（`:87,114`）仅初始化，读档后旧世界冷却残留最长 800 tick（8 s，`civ_drums_war`）；新世界首秒可能静默某些 cue。建议 reset 时 `self.last_played = [NO_TICK; CUE_COUNT]`。
5. **P2-5 分层低于门限即停播、无节拍相位**：`director.rs:1073-1078,1116-1128` 与 `AUDIO_PLAN.md:327-329` “gain_s=0 保留时钟同步避免重启错拍”相反；`= lo_q` 时激活 gain 0 声部占分层流槽；若由 wb_app kira Clock 对齐需在交接/Open 写清（当前 Open #5 未提）。
6. **P2-6 stinger “更高优先级替换”不可达**：表内 10 条 stinger 均 `priority=5`（`table.rs:220-...`），`play_stinger_inner` 仅 `prio > st.priority` 替换（`director.rs:858`），而 `priority` 裁剪到 ≤5 → 不同 stinger 在活跃期内必 `Quota`（`tests.rs:1102-1108` 已记录）；建议明确“同一时刻只播一条 stinger，或按剩余时长/到期先到先服务”，避免死分支。
7. **P2-7 `CueDef` 无 `caption` 标记**：`cue.rs:85-106,129-131` 仅 `priority >= 3`；`AUDIO_PLAN` §0.2 第 10 条为“≥3 或标记 caption”，AUD-T19 需 `caption` 覆盖；建议 `CueDef` 增 `caption: bool` 或报告 Open #8 点名。
8. **P2-8 报告缺 AUD-T01..24 逐项归属矩阵**：§6 Open 仅零散提 T24/T01/T02/T09/T10/T23/T11/T12/T21 及正文 T16；未说明 T03/T04/T05（资产/响度/循环缝，属管线工具）、T06（并发部分由 `tests.rs:537-613` 覆盖）、T07（倍率限频，见 P1-1）、T08（变体随机，未含）、T13/T14（许可/AI）、T15（静音字幕）、T17/T18（设备/Web）、T19（caption）、T20（soak）、T22（bus 增益，由 `bus_gain_defaults_and_level_squared` 覆盖）。建议加一张“本层已测/留后续”表。
9. **P2-9 `AudioCmd::BusVolume` 永不构造**（`backend.rs:55-60`，flush 仅处理未触发；总线音量经 `last_bus_q12` 直发 `:1266-1275`）；且 `push_cmd` 队列满时丢的是新命令（`:330-336`），若恰丢 `Start` 保留 `Fade`（`:658-666`）会对未知声部下 fade。属极端边界，建议删死变体或队列满时成对丢弃/合并。
10. **P2-10 duck 恢复期再触发跳变**：`trigger_duck`（`director.rs:339-349`）在 `active && tick > until_tick`（3 s 释放中）时只把 `until_tick` 推到 `tick+hold`、不改 `started_tick`，`duck_q12`（`:352-374`）由当前释放值直接跳回 `DUCK_GAIN_Q12`；建议重设 `started_tick = tick`（从当前值平滑压下）或接受并记录。
11. **P2-11 杂项**：① `live` 播放参数 `play_cue` 未带 `heard` 距离衰减，`play_cue_weighted` 只进权重不调音量（Open #3 已披露）；② `CueKind::Sfx` doc “§4.B–§4.G 共 195 条”正确（214 Sfx = 195+19 amb），无 issue；③ `find_voice` 对分层返回合成 `Voice`（`start_tick=0`，`director.rs:231-253`），与真实 `Voice` 字段不完全一致；④ `events_gen` 变体 doc 与表一致；⑤ `tests.rs:1` “≥22 条”注释可更新为 36。

---

## 9. 检查项结论表

| # | 检查项 | 结论 | 依据/备注 |
|---|---|---|---|
| 1 | `audio/**` 与 `AUDIO_PLAN`/AA-xx：4 总线/24 声部/优先级/抢占/冷却/合并 | **PASS** | §1.1–1.4；表 238 id/优先级/并发/时长/总线/ducking 0 偏差；权重 `(p+1)×heard` 严格大于抢最弱、40 ms 淡出、冷却/同 tick 合并 +1..3 dB、暂停/循环/回收齐全。 |
| 1b | 16 曲 + 10 stinger + 6 分层 + 238 SFX = 270 cue、id 唯一/前缀/248 事件/64 样例 | **PASS** | §1.2–1.3；脚本全量比对 + 依赖测试 `tests.rs:21-241,1299-1336`；4.G 分流 17/7 与报告一致。 |
| 1c | 音乐 FSM/交叉淡化/stinger 不打断/分层 | **PASS**（P2-5/P2-6） | §1.5；9 态阈值/仲裁/45 s/Genesis/Endgame/Menu/duck 曲线全部实测对齐；stinger 无曲目 stop；分层 smoothstep 复算精确；停播 vs 静音、stinger 同刻唯一为 P2。 |
| 1d | 音量/限频预算 | **PARTIAL（P1-1）** | 总线增益/ducking/静音 PASS；每 tick 4 声部替代 §1.5 12→24/s 令牌桶且 UI/prio-5 未豁免、未在 Open 披露（§3）。 |
| 1e | 后端 trait | **PASS** | §1.6；4 方法 + `NullBackend` + `AudioCmd` + 256 队列；kira/AA-04/05/17 描述准确。 |
| 1f | 确定性 / 不入 `world_hash` | **PASS** | §2；无浮点/HashMap/墙钟/RNG；无 sim/save 依赖；测试双跑一致、音量不影响逻辑。 |
| 2 | 36 测试质量 | **PASS** | §5；36 passed/1 ignored，624 断言，正反/边界/确定性充分；小缺口 P2-1/P1-1 相关。 |
| 3 | 基准复核（227.4 µs / 156.9 ns / 0.082 µs） | **PARTIAL（P1-2）** | §4；数字复现（198.8 µs / 142.1 ns / 0.057 µs）；③ 稳态声明与实际（11 effects/0 if/0 amb/3 layers/5 streams）不符。 |
| 4 | `forbid(unsafe_code)`、零外部依赖、无 kira、报告 open 诚实 | **PASS**（P2-2/3/8） | §6；门禁全绿；Cargo.toml/lock 未动；Open 9 条逐项核实，4.G/stinger 名义常量/kira 接入诚实；遗漏限频、reset 时长、bench 稳态。 |
| 5 | 可合并性（`b210788`→`main` `85801d1`；i5-wbrender） | **PASS（附带条件）** | §7；`main` 未触碰 `wb_render`；唯一文本冲突 `crates/wb_render/src/lib.rs`（i5 重写 + audio 头注释/`pub mod audio;`）；建议 i5 先合、i6-audio 随后 rebase 解 lib.rs、跑 fmt/clippy/test/bench 门禁。 |

> 审校未修改 worktree 任何文件；探针测试仅在仓库外临时副本 `E:/rust/review_tmp_audio/copy` 运行；复核后 worktree `git status --short` 为空。报告路径：`E:/新worldbox项目调查/参考项目/synthesis/qa/impl-review-i6-audio.md`（摘要 `impl-review-i6-audio-SUMMARY.md`）。
