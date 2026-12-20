# 实施审校：feat/daynight-tint @ fb74a48（V0-P05 四时段色偏 + 雨视觉 + wx 降水灭火）

> 审校：review-fixes-b（独立审校子进程）｜日期：2026-12-21｜审校时 main = `ecfd0ba`、feat/v0-app-three = `738d719`（另有 `feat/v0-app-three-r1` = `e658413`）
> 分支：`feat/daynight-tint`，任务书写 `@8d7c875`（WIP），审校中作者推进：`8d7c875` → `a5dd88b`（fmt/clippy/雨像素断言）→ `0bf1258`（7 张截图 + metrics）→ `1a04ad7`（merge main）→ `1dc57aa`（wx codec 补 `fire_extinguished` + 重录 metrics）→ **`fb74a48`**（Agent Note）。本报告以 **fb74a48** 为准，并记录 `8d7c875`/`1a04ad7` 的中间缺陷。

## 0. 结论

**有条件通过（Conditional Pass），7.5/10，P0=0 / P1=2 / P2=5。**

- 分支本体：四时段（Dawn/Day/Dusk/Night）参数收口在 `wb_render::lighting`（`TimeOfDay/DayNightTint/display_phase/with_day_night_tint`）；`wb_app::daynight` 由逻辑 tick 派生 `LightingUniforms`（`SunState::at_phase(display_phase(tick))` + 夏季色偏 + `WeatherTint::from_cloud`）；CPU 光栅 `apply_scene_lighting` 消费 UBO、`apply_rain_overlay` 以 `(seed, tick)` 无状态哈希叠加雨丝；`GameSession` 内嵌真实 `wb_sim::wx::Weather` 并每 tick `step_weather`；`wx` 降水（`fire_mult_permille==0`）扑灭 `Burning` 格并计数。全部确定性（双跑逐字节一致）、无墙钟、非测试代码无 unwrap/expect/panic/unsafe、零新依赖。`fb74a48` 实测：`wb_render` lighting 14 passed、`wb_sim` `t0_wx_rain_*` 1 passed、`wb_app` daynight 7 passed、`wb_app` 全量 81+1 passed、`cargo check -p wb_app --features bevy_view --all-targets` exit 0。
- **对 main `ecfd0ba`：`merge-tree` exit 0 零冲突**（1a04ad7 已把 main 合入分支；1dc57aa 修掉了合入后 `wx/codec.rs` 缺 `fire_extinguished` 的 E0063——审校在 `1a04ad7` 实测到该编译失败，`fb74a48` 已修）。
- **对 `feat/v0-app-three`：3 文件文本冲突且是语义移植而非并集**：`crates/wb_app/src/app_shell.rs`、`crates/wb_app/src/lib.rs`、`crates/wb_app/src/scene.rs`（app-three 把 `build_world_scene`/`render_world_rt` 的 `&FirstAtlas` 改为 `&dyn WorldArt` 并新增 `frame_uv`/`anchor_offset` 布局；本分支加 `build_world_scene_with_weather(..., WeatherVisual)`、`WorldScene.{period,phase,weather,time_sec}`、`lighting_for` 与 `render_world_rt` 内的光照/雨丝调用）。合并时须在 app-three 的新签名上重新套用 `lighting_for`/`apply_scene_lighting`/`apply_rain_overlay`。
- **D40 可玩路径缺口（P1-2）**：Bevy 视图路径只做 `Sprite.color = ambient + sun_color×sun_intensity×0.5`（`sprite_light`），**不含** `season_tint`/`weather_tint`，也**不画雨丝**（`apply_rain_overlay` 只在 CPU 光栅/headless 路径）；即真实桌面窗口里下雨既无雨丝也无阴天色偏，雨视觉只存在于 headless 截图。且 `AppRuntime::set_rain` 无任何调用方。

## 1. 元数据与冲突

| 项 | 值 |
|---|---|
| 分支 tip | `fb74a48`（8d7c875 WIP → a5dd88b → 0bf1258 → 1a04ad7 merge main → 1dc57aa → fb74a48 note） |
| diff --stat（main→fb74a48） | 21 文件 +1410/−48：`wb_app/src/{daynight.rs 新增 434, headless.rs +191, raster.rs +108, scene.rs 47, tour.rs +104, session/mod.rs +34, lib.rs 32, main.rs +21, app_shell.rs 20}`、`wb_render/src/{lighting.rs +247, lib.rs 11}`、`wb_sim/src/wx/{weather.rs +68, tests.rs +99}`、`tests/screenshots/v0_daynight_{01..07}.png`（7×3.69 MB）+ `v0_daynight_metrics.json`、Agent Note |
| `git merge-tree main fb74a48` | **exit 0**，零冲突 |
| `git merge-tree feat/v0-app-three fb74a48` | **exit 1**：`crates/wb_app/src/app_shell.rs`、`crates/wb_app/src/lib.rs`、`crates/wb_app/src/scene.rs` |
| `git merge-tree feat/v0-app-three-r1 fb74a48` | exit 1：同上 3 文件 |
| 中间态缺陷（已修） | `1a04ad7`：`cargo check -p wb_sim` → `E0063 missing field fire_extinguished in initializer of WeatherCounters`（main T2 新增 `wx/codec.rs::Dec for WeatherCounters` 穷举字面量）；`1dc57aa` 在 `wx/codec.rs` 加 `fire_extinguished: 0` 修复 |

## 2. 实测

- `cargo check -p wb_sim --all-targets --locked`（`1a04ad7`）→ **E0063**（`wx/codec.rs:168` 缺 `fire_extinguished`，见上）。
- `cargo check -p wb_sim -p wb_render -p wb_app --all-targets --locked`（`fb74a48`）→ exit 0。
- `cargo check -p wb_app --features bevy_view --all-targets --locked`（`fb74a48`）→ exit 0（Bevy 视图路径编译通过）。
- `cargo test -p wb_render --locked lighting` → **14 passed**（含 `t0_lighting_time_of_day_boundaries`、`t0_lighting_day_night_tints_deterministic_and_distinct`）。
- `cargo test -p wb_sim --lib --locked t0_wx_rain` → **1 passed**（`t0_wx_rain_raises_moist_and_extinguishes_fire`：Rain 灭火+加湿+双跑一致；Clear/Drought 不灭火）。
- `cargo test -p wb_app --locked daynight` → **7 passed**（`daynight::tests` 5 + `tour` 1 + `headless` 1：四时段渲染更暗更蓝、雨丝像素断言、局部雨天气体、旧签名等价 Clear、7 张截图双跑逐字节一致）。
- `cargo test -p wb_app --locked`（全量）→ lib **81 passed** + `save_roundtrip` 1 passed，exit 0。
- main 基线对照：`ecfd0ba` 上 `wb_app` 全量通过（本分支 `wb_app` 全量亦通过）。

## 3. 正确性审阅

### 3.1 四时段参数与显示时钟（`wb_render::lighting`）
- `TimeOfDay::from_phase`：`rem_euclid(1.0)` 回绕，边界 `0.12/0.62/0.75` 左闭右开，与 `SunState` 关键帧一致；`DayNightTint::for_period` 乘色 `#c8b4dc/#ffffff/#ffbd8a/#485aa8`；`display_phase(tick) = (tick % 240)/240 + 0.30`（`DAY_TICKS = TimeConsts::DAY_TICKS = 240`，1× 下 24 s/日）；`with_day_night_tint` 写 UBO `day_night_tint`（rgb=乘色，w=1），并注明 GPU 光照 pass 与 `ambient` 二选一避免二次压暗。纯常量/纯函数，无墙钟。
- `wb_app::daynight::lighting_for`：`SunState::at_phase(phase)` + `SeasonTint::for_season(Summer)` + `WeatherTint::from_cloud(weather.cloud)` + `build_lighting_uniforms(..., exposure 1.0, 0)`；`day_night_tint` 保持恒等（时段色由 `ambient`/`sun_color` 承载）。`weather_visual(&Weather)`：全局 Rain/Thunderstorm 取 `precip/255`，局部雨/雷暴天气体取 `intensity/255` 最大值；`cloud_amount` 同理；`force_weather` 置 `manual=true` 并直接落目标分量（截图/测试确定性）。合理。

### 3.2 CPU 光栅消费（`raster.rs`）
- `render_world_rt` 实例合成后：`apply_scene_lighting(&mut rt, &scene.lighting)`；若 `scene.weather.is_raining()` → `apply_rain_overlay(rt, rw, rh, strength, time_sec, world.seed)`。
- `apply_scene_lighting`：`light = ambient + sun_color × sun_intensity × 0.5` → 季节色偏（soft-light/multiply 按 strength 混合）→ 天气色偏 `v += (v·weather.rgb − v)·strength` → `× day_night_tint` → `1 − exp(−exposure·v)` tonemap。与 `lighting.wgsl::fs_light` 同式简化（无法线/阴影/点光）。
- `apply_rain_overlay`：`wind=[10,34]`、条带色 `[0.78,0.86,0.95]`、`k = rain×0.5`；`p=(x+wind.x·t)·0.08 + s·0.137, (y+wind.y·t)·0.02 + s·0.071`，`hash21(floor(p))>=0.985 && fract(p.x+p.y·3)>=0.5` 才画；只依赖 `(seed, time_sec)`，`time_sec = tick/10.0`（逻辑 tick 派生）→ 无墙钟、确定性。`seed` 用 `world.seed`（`GameSession` 与 `WorldData` 同源）。
- 说明：`apply_scene_lighting` 在无雨白天也对整幅 RT 逐像素 `exp()`，且白昼 `ambient=1.0 + sun` 经 tonemap 后 255 反照率约降到 ~217（不是恒等）——有意与着色器同式，见 P2-3。

### 3.3 `GameSession` 天气接线（`wb_app/src/session/mod.rs`）
- 新增 `weather: Weather`、`wx_budget: BudgetGuard`（`WEATHER_BUDGET_UNITS = 20_000`）；`step_tick` 第 6 步 `step_weather(&mut self.weather, &mut self.world.map, next, &mut self.wx_budget)`（`step_weather` 内部 `guard.begin_tick()`，每 tick 重置预算——已核对 `weather.rs:1787`）。`weather_state()/weather_visual()/set_weather(kind)` 只读/手动入口。
- 天气只写 `moist`/雪位/灭火，不进 `GameSession.state_hash`（口径不变，`t0_runtime_deterministic_two_runs_same_hash` 通过）；存档为回放式（`restore_from_bytes` 按 seed 重放 tick），`Weather::new(seed,…)` 起步 + 确定性 `step_weather` → 读档后天气可由回放重建（未单测存档后天气一致，P2 备注）。
- `AppRuntime::build_world_scene`：`self.weather.combine(sess.weather_visual())`（表现层覆盖 `set_rain` 与真实 wx 取最大）；`set_rain` 无调用方（P2-4）。

### 3.4 `wb_sim::wx` 降水灭火（`weather.rs`）
- `WeatherSink` 新增默认 `burning(x,y)->bool`（默认 false）与 `extinguish(&mut self,x,y)`（默认空操作）；`WorldMap` 适配 `fire_raw()==1` / `set_fire(FireState::None)`。`apply_block`（局部体选中或全局兜底分支）与 `apply_global_only` 在 `fire_mult_permille==0 && w>0 && sink.burning` 时 `extinguish` 并计 `fire_extinguished`；`ApplyStats`/`WeatherCounters` 新增 `fire_extinguished` 字段。不破坏既有 `FlatSink/TestSink` 等实现（默认方法）。
- 注意：`WeatherCounters` 不入 `world_hash`（`hash_weather_into` 注明「不含派生缓存/计数器」），`wx/codec.rs::Enc` 未编码 `fire_extinguished`，`Dec` 置 0（1dc57aa）→ 存档往返字节一致、但读档后该计数归零（P2-1）。
- `t0_wx_rain_raises_moist_and_extinguishes_fire` 覆盖 Rain/Clear/Drought、局部天气体、Burning→None、Scorched 保持、双跑 `hash_weather` 一致。

### 3.5 截图脚本与指标
- `--screenshot-script daynight`（`tour.rs::build_daynight_tour`）：tick 30 白昼 / 78 黄昏 / 110 夜晚 / 170 黎明 / 194+Rain / 194+Clear / 350+Rain，7 张 1280×720；`lib.rs::parse_args` 校验 `hud|screens|daynight`（对非法值报错，修正了 app-three 审校记的静默问题在本分支的同类风险——daynight 值有校验）。`headless.rs` 测试 `t0_headless_daynight_script_writes_night_and_rain_shots` 解码 PNG 断言亮度/偏色/雨像素/双跑逐字节一致。
- `tests/screenshots/v0_daynight_metrics.json` 中 `population: 0`、`ai_actors: 48`：截图取自 main（未含 life-births 修复）的 `GameSession` 路径，350 tick 后人口归零 → 7 张截图里没有人；life-births 合入后应重录（P2-5）。

## 4. 确定性
- `display_phase` 纯整数取模 + f32 常量；`lighting_for` 纯函数；`apply_rain_overlay` 只用 `(seed, time_sec)` 与 `sin` 哈希（同平台确定）；`force_weather` 直接落常量；`step_weather` 既有确定性。双跑测试：`t4`-类渲染双跑（`t0_daynight_rain_overlay_deterministic_and_has_rain_pixels`：同 seed/tick 逐字节一致、换 tick 不同）、`t0_headless_daynight_script_writes_night_and_rain_shots`：7 图 fnv1a64 双跑一致、`t0_wx_rain_*` 双跑 `hash_weather` 一致。Bevy 视图双跑确定性无证据（继承 app-three 审校 P2，未变）。
- `tick as f32 / 10.0` 硬编码 10（`TICKS_PER_SECOND` 单一真源未引用）与 f32 大 tick 精度：P2-2。

## 5. 性能
- `apply_scene_lighting`：每帧全 RT（640×360=230,400 px）× 3 通道 `exp()` + 季节 soft-light → 约 70 万次 `exp`/帧，未做查表或按像素缓存；`apply_rain_overlay`：下雨时全 RT 每像素 `sin` 哈希（≥2 次/px）+ 条带混合，O(像素)。两者仅 CPU 光栅/headless 路径（Bevy 路径不走），headless 截图测试 7 张耗时 3.6 s（含生成），可接受；但若将来 Bevy 走 CPU 回退光栅，每帧成本需基准（P2-3，无基准数据）。
- `GameSession::step_tick` 每 tick 多一次 `step_weather`（无天气体时近零；`tick_avg_ms 0.0486`、`tick_max_ms 2.3253`，较 8d7c875 的 0.0341/0.7652 有上升，但为 headless 生成阶段含首 tick 抖动，量级可接受）。

## 6. P0 / P1 / P2

| 级别 | 项 | 位置 | 必改/说明 |
|---|---|---|---|
| **P1-1** | 与 `feat/v0-app-three`（及 `-r1`）冲突 3 文件且为语义移植：app-three 把 `build_world_scene`/`render_world_rt` 改为 `&dyn WorldArt` 签名 + `frame_uv/anchor_offset`；本分支的 `build_world_scene_with_weather`、`WorldScene.{period,phase,weather,time_sec}`、`lighting_for`、`apply_scene_lighting/apply_rain_overlay` 调用须在其新签名上重套；`lib.rs` `AppConfig`/`parse_args`、`app_shell.rs` 的 `art` 字段与 `build_world_scene` 并集 | `crates/wb_app/src/{scene.rs, raster.rs, app_shell.rs, lib.rs}` | **合并 app-three 时必改**（合并后复跑 `daynight::tests`、`headless::t0_headless_daynight_*` 并重录 7 图） |
| **P1-2** | Bevy 可玩路径雨视觉缺失：`sprite_light` 只取 `ambient + sun_color×intensity×0.5`（无 `weather_tint`/`season_tint`），雨丝 `apply_rain_overlay` 只在 CPU 光栅/headless 路径；桌面窗口下雨无雨丝、无阴天色偏（D40 可玩闭环缺口）；`AppRuntime::set_rain` 无调用方 | `crates/wb_app/src/main.rs:706-714`、`app_shell.rs:1248` | 合并前/后必补：Bevy 精灵色乘 `weather_tint`/`season_tint`，雨丝改走 `weather.wgsl` 或 CPU 覆盖层；否则 V0-P05「雨有视觉表现」仅在截图成立 |
| P2-1 | `WeatherCounters.fire_extinguished` 不入 `Enc`、`Dec` 恒 0 → 存档恢复后计数归零（不入哈希，无一致性风险） | `crates/wb_sim/src/wx/codec.rs:142-170` | 可接受；如要持久化需同步 Enc/Dec 并注意旧档版本 |
| P2-2 | `time_sec = tick as f32 / 10.0` 硬编码 10（应引 `wb_core::TimeConsts::TICKS_PER_SECOND`）；`display_phase` 用 f32（大 tick 精度/跨平台舍入） | `crates/wb_app/src/scene.rs:206`、`wb_render/src/lighting.rs` | 低风险；建议改常量 |
| P2-3 | CPU 光照每帧全 RT 逐像素 `exp()`×3 + 下雨全 RT `sin` 哈希；白昼经 tonemap 后 255 反照率约降到 ~217（非恒等）；无渲染耗时基准 | `crates/wb_app/src/raster.rs:370-460` | 可接受（仅 CPU 路径）；若 Bevy 回退 CPU 光栅需基准 |
| P2-4 | `AppRuntime::set_rain` 为无调用方的公开 API（表现层覆盖未接线） | `crates/wb_app/src/app_shell.rs:1248-1250` | 删除或接到调试键 |
| P2-5 | `v0_daynight_*.png` 7×3.69 MB 入库（25.8 MB）；截图 `population: 0`（取自未含 life-births 的 main，画面无人物）；`tick_max_ms` 2.33 | `tests/screenshots/v0_daynight_*` | life-births 合入后重录；PNG 无压缩入库是否合规由主进程定 |

## 7. 合并建议
1. `git merge fb74a48` 到 main：`merge-tree main fb74a48` 实测 **exit 0**，直接合；复跑 `cargo test -p wb_render -p wb_sim --lib -p wb_app --locked` 与 `cargo check -p wb_app --features bevy_view --all-targets --locked`。
2. 合并 `feat/v0-app-three`（或 `-r1`）时按 P1-1 移植：在 app-three 的 `build_world_scene(camera, world, art: &dyn WorldArt, tick)` 上增加 `weather: WeatherVisual` 参数（或新函数 `build_world_scene_with_weather`），保留 `WorldScene.{period,phase,weather,time_sec}` 与 `lighting_for` 调用；`render_world_rt(camera, world, art, scene)` 末尾保留 `apply_scene_lighting` + `apply_rain_overlay`；`AppConfig` 并集 `lang`/`script_log`/`shot_set`；`app_shell.rs` 保留 `art` 字段与 `build_world_scene` 的 `weather.combine(sess.weather_visual())`；`main.rs` 的 `SceneKey.weather_epoch`、`sprite_light`、`TourStep::SetWeather` 分支与 app-three 的 `main.rs` 改动合并。
3. P1-2：给 `sprite_light` 加 `weather_tint`/`season_tint` 乘色；雨丝至少在 Bevy 侧加覆盖层或接入 `weather.wgsl`（或在合并 app-three 后由 T8d 统一走 `SimSession` 的 `WeatherSystem`）。
4. 重录 `v0_daynight_*.png`（life-births 合入后，画面有居民）并复跑 `t0_headless_daynight_script_writes_night_and_rain_shots`。

## 8. 验证清单
- `git -C game merge-tree --write-tree --name-only main feat/daynight-tint`（fb74a48）→ exit 0。
- `git -C game merge-tree --write-tree --name-only feat/v0-app-three feat/daynight-tint` → `app_shell.rs`、`lib.rs`、`scene.rs`（exit 1）。
- `cargo check -p wb_sim --all-targets --locked`（`1a04ad7`）→ E0063 `fire_extinguished`；`fb74a48` → exit 0；`--features bevy_view` → exit 0。
- `cargo test -p wb_render --locked lighting` → 14 passed；`wb_sim --lib t0_wx_rain` → 1 passed；`wb_app daynight` → 7 passed；`wb_app` 全量 → 81 + 1 passed。
- 日志：`E:/新worldbox项目调查/tmp/review-fixes-b/logs/daynight-*.log`。
