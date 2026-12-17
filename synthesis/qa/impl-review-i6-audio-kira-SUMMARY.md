# I6 音频 Kira 后端接入（`feat/i6-audio-kira` @ `88c5648`）审校摘要

**结论：有条件通过（Conditional Pass），无 P0；可合并（当前 main `3d59423` 合并无冲突）。评分 8.3/10。** 详版 `synthesis/qa/impl-review-i6-audio-kira.md`。19 文件 / +3770 −26。独立复跑：fmt ✅、clippy `-D warnings` ✅（20s）、`cargo test --workspace --locked` **1339 passed / 0 failed / 6 ignored**（48 块，与报告一致）、默认 `cargo tree -e normal` 无 kira、CI `deps` 门禁逻辑模拟 `fail=0`；feature 下 `cargo check -p wb_app --features kira-backend --locked --offline` ✅（2m08s）、`cargo test -p wb_app --features kira-backend --lib` **17 passed**（实测复现）。默认构建零新增依赖、feature `kira-backend` 默认关。

**依赖/许可复核**：`kira 0.27.1` 不存在（index cache 最高 0.12.6）、`bevy_kira_audio 0.27.1` 存在（MIT OR Apache-2.0，rust-version 1.96，default=`ogg+spatial`）→ 实际 `kira 0.12.6`（MIT/Apache）；lock **+33 条目 / +32 新包名**（无删除/版本变更；`glam 0.34.3` 为第二版本；`parking_lot 0.12.5`/`uuid 1.29.3` 为既有锁包，报告误称新增）。33 条目逐个核许可：**24 宽松**（MIT/Apache/BSD-2/Zlib）+ **9 个 MPL-2.0**（`symphonia`×8 + **`triple_buffer 9.0.1`**）。主进程已裁 symphonia 可接受、parking_lot 登记；**`triple_buffer 9.0.1`（kira 无条件依赖，MPL-2.0）未披露/未登记**（P1-1），须补入裁决/NOTICE/AUD-T13。无 `scripts/check_deps_gate.sh`（门禁在 `.github/workflows/ci.yml:111-190`）；默认 feature 白名单无需改；若 CI 增 feature 构建需扩 Bevy+kira 闭包并装 `libasound2-dev`。

**P1×3**：① **P1-1** 许可漏 `triple_buffer 9.0.1` MPL-2.0（报告 L36/L47/L283）。② **P1-2** `kira_driver.rs:332-339,385-391`：`Stop`/`Shutdown` 在 `AudioInstance` 未落 `Assets` 时被静默丢弃（资产异步加载期被停 → 循环加载后永久循环/读档残留；同 flush 内 `Start+Fade+Stop` 可达，`director.rs:530-537`）；需 pending-stop 重试。③ **P1-3** 与在飞 `feat/i5-first-screen` 的 `wb_app/src/audio/mod.rs` **add/add 冲突且 trait 语义重复**（first-screen 另定义 `AudioBackend`/`AudioEvent`/`NullAudioBackend` 占位，无调用点）；报告 Open #12 漏列；合并前须裁决保留本分支 `wb_render::audio::AudioBackend` + `AudioBridge`。

**P2×13**：parking_lot/uuid 措辞与双 glam；features 仅 `ogg+wav` 偏离 AUD-01/DEV_STANDARDS/§25 五 feature 未同步文档；`KiraAudioConfig.assets_root` 与 `AssetServer` 根不一致；无设备时上游不排空 `AudioChannel.commands` 队列增长且未实现 AUD-17 回退 Null；驱动/`bevy_null` 零测试；`--smoke --audio-null` stdout 混排且忽略 `--frames`；`Bus::Master` 双计（不可达）；`AudioBridge<B>` 不能持 `Box<dyn>`；自然播完未回传 `voice_finished`（已披露）；demo 驱动待替换；`bevy_null` 写错误被忽略；`--audio-log` 单独给出被忽略；报告 §9.3 测试口径。

**事实/报告核对**：kira 版本事实 ✅；LUFS 未校准、占位音、无设备 no-op（上游 `AudioOutput::from_world` manager=None + warn）、Open 诚实 ✅；“32 新增锁包”含既有包 ❌；许可漏项 ❌；first-screen 冲突漏项 ❌。分层（D38/D-U05）：`wb_render::audio` 零第三方数据+桥接、`wb_app::audio` 后端+驱动+CLI，符合；换后端只需实现 trait。

**是否可合并**：**可合并**；合并后立即登记 P1-1、修 P1-2、与 first-screen 合并前裁 P1-3。**复核**：只读，未改 game 仓/未合并；`CARGO_TARGET_DIR=E:\rust\target-review-audio`。
