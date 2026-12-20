# 实施审校摘要：feat/daynight-tint @ fb74a48

- **结论**：有条件通过（Conditional Pass）｜**评分 7.5/10**｜**P0=0 / P1=2 / P2=5**
- **分支**：`feat/daynight-tint`，任务书写 `@8d7c875`（WIP），审校中作者推进到 **`fb74a48`**（`8d7c875` → `a5dd88b` → `0bf1258` → `1a04ad7` merge main → `1dc57aa` 修 wx codec → `fb74a48` Agent Note）。
- **冲突**：对 main `ecfd0ba` **零冲突**（exit 0；1a04ad7 已合 main）。对 `feat/v0-app-three`（及 `-r1`）冲突 **3 文件** `crates/wb_app/src/app_shell.rs`、`lib.rs`、`scene.rs`，且是语义移植（app-three 改 `&dyn WorldArt` 签名与 `frame_uv/anchor_offset` 布局，本分支的 `build_world_scene_with_weather`/`lighting_for`/`apply_scene_lighting`/`apply_rain_overlay` 须在新签名上重套）。中间态 `1a04ad7` 实测 `cargo check -p wb_sim` **E0063**（`wx/codec.rs` `WeatherCounters` 缺 `fire_extinguished`），`1dc57aa` 已修（`Dec` 置 0）。
- **实测**（fb74a48）：`wb_render lighting` **14 passed**；`wb_sim --lib t0_wx_rain_raises_moist_and_extinguishes_fire` **1 passed**；`wb_app daynight` **7 passed**；`wb_app` 全量 **81 + 1 passed**；`cargo check -p wb_app --features bevy_view --all-targets --locked` exit 0。
- **核心判定**：
  - 四时段（Dawn 0–0.12 / Day 0.12–0.62 / Dusk 0.62–0.75 / Night 0.75–1.0）收口 `wb_render::lighting`，`display_phase(tick)=(tick%240)/240+0.30`；`daynight::lighting_for` 用 `SunState::at_phase` + 夏季色偏 + `WeatherTint::from_cloud`；CPU 光栅 `apply_scene_lighting`（ambient+sun → 季节/天气 mix → tonemap `1−exp(−exposure·v)`）与 `apply_rain_overlay`（`(seed, tick/10)` 无状态 `hash21` 雨丝）确定性、双跑逐字节一致；`GameSession` 内嵌真实 `Weather` 每 tick `step_weather`（预算内部 `begin_tick`）；`wx` 降水 `fire_mult_permille==0` 扑灭 `Burning` 并计 `fire_extinguished`。无 unwrap/expect/panic/unsafe（非测试），零新依赖。
  - **P1-1**：与 app-three 3 文件语义冲突（见上）。
  - **P1-2（D40）**：Bevy 可玩路径 `sprite_light` 只乘 `ambient+sun`，**无 weather_tint/season_tint、无雨丝**（雨视觉只在 CPU/headless 光栅）；桌面窗口下雨无视觉表现；`AppRuntime::set_rain` 无调用方。
  - P2：`fire_extinguished` 不入 Enc、Dec 恒 0（读档计数归零）；`time_sec` 硬编码 `/10.0` 未引 `TICKS_PER_SECOND` + f32 相位；CPU 光照全 RT 逐像素 `exp()`×3 与雨丝全 RT `sin` 哈希无基准、白昼 255→~217 非恒等；`set_rain` 死 API；7 张 PNG 25.8 MB 入库且 `population: 0`（取自未含 life-births 的 main，life-births 合入后须重录）。
- **报告**：`synthesis/qa/impl-review-daynight-tint-2026-12-21.md`；日志 `tmp/review-fixes-b/logs/daynight-*.log`。
