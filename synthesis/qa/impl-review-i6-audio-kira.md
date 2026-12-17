# I6 音频 Kira 后端接入（`feat/i6-audio-kira`）独立审校报告

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-audio-kira`，分支 `feat/i6-audio-kira`，commit `88c5648`（`feat(audio): AudioBackend trait + NullBackend + kira backend (feature-gated) + --audio-null + bridge from AudioDirector + tests`），父 `d7f7d78`（已含 `i6-audio` 合入 `5bc164b`）；`git diff --stat d7f7d78..88c5648`：**19 文件 / +3770 −26**（`Cargo.toml` +6、`crates/wb_app/Cargo.toml` +5、`Cargo.lock` +374/−4、`wb_render::audio` 扩展 + bridge + 14 测试、`wb_app::audio` 6 文件、CLI 集成 3 测试、`docs/I6_AUDIO_KIRA_REPORT.md` 314 行、`tools/audio/gen_placeholders.py` 115 行）。
> 权威依据：`GAME_DEV_REQUIREMENTS.md` §4 AUD-01…28（AUD-01/13/17/20/25/26/28 为主）、草案 `25-美术素材规格与像素动画管线.md` §15（L1187–1196）、`synthesis/blueprint/AUDIO_PLAN.md` v1.1（§0.2、§1.3–1.5、§5.5、§6、§7.1 AUD-T01…24）、`docs/I6_AUDIO_REPORT.md` v1.1、`docs/DEV_STANDARDS.md` §2.3/§2.4、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`、`synthesis/blueprint/V0_PLAYABLE_SLICE.md` V0-15。
> 审校方式：**只读**审查全部 diff 与源码；在 worktree 内独立复跑 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo check -p wb_app --features kira-backend --locked --offline`、`cargo test -p wb_app --features kira-backend --lib --locked --offline`、`cargo tree`（默认与 feature 两种闭包）、CI `deps` 门禁逻辑模拟、`git merge-tree`（main vs 88c5648）；用本地 registry cache / crates.io API 核对全部 33 个新增锁包许可；逐符号核对 `bevy_kira_audio 0.27.1` 源码 API；`git show feat/i5-first-screen` 评估冲突。**未修改 game 仓任何文件、未合并、未做 git 写操作**；未写 C 盘；`CARGO_TARGET_DIR=E:\rust\target-review-audio`。
> 环境：rustc/cargo 1.100.1（Win11 x86_64）；代理 `127.0.0.1:7892` 仅用于 8 个非 Windows 目标包（alsa/coreaudio/objc2 等）的 crates.io 许可查询。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），无 P0；可合并（当前 main `3d59423` 文本合并无冲突）。** 默认构建/测试零第三方新增依赖（`cargo tree -e normal` 与 CI deps 门禁实测均不受影响）；feature `kira-backend` 默认关、独立编译通过（`cargo check` 2m08s exit 0；feature 下 `wb_app --lib` **17 passed** 实测复现）；workspace `1339 passed / 0 failed / 6 ignored` 实测复现；`kira 0.27.1` 不存在、实际 `bevy_kira_audio =0.27.1 → kira 0.12.6` 的版本事实经 crates.io index cache 复核成立；桥接/队列/JSONL 设计清晰、确定性口径与测试扎实。

**P0×0 / P1×3 / P2×13**：
- **P1-1 许可复核不完整**：`triple_buffer 9.0.1` 为 **MPL-2.0**（kira 0.12.6 无条件依赖），报告 §2.1/§2.2/Open #5 只列了 `symphonia*`（8 个 MPL-2.0 crate）与 parking_lot，未披露/未登记 `triple_buffer`；按主进程“MPL-2.0 文件级弱 copyleft、未修改可接受”的裁决可延续，但裁决记录/NOTICE/AUD-T13 必须补列（MPL-2.0 合计 **9 个包**）。
- **P1-2 Kira 驱动 `Stop`/`Shutdown` 在 `AudioInstance` 尚未落入 `Assets<AudioInstance>` 时被静默丢弃**（`kira_driver.rs:332-339,385-391`）：资产异步加载期被停（循环 → 加载完成后永久循环/读档残留旧声）与同一次 flush 内 `Start+Fade+Stop`（大 `dt_ms`/到期一次性声部）均可触发；声部已被移出 `state.voices`，无重试。
- **P1-3 与在飞 `feat/i5-first-screen` 的 `wb_app::audio` 同名同路径 add/add 冲突且 trait 语义重复**：first-screen 在同路径定义了另一套 `AudioBackend`（`emit`/`drain_log`）+ `AudioEvent` + `NullAudioBackend`（99 行、1 测试、当前无调用点）；报告 Open #12 只列了 `lib.rs`/`main.rs` 冲突。不阻塞本次对 main 的合并，但两分支合并前必须裁决统一（保留本分支 `wb_render::audio::AudioBackend` + `AudioBridge`）。

**P2 摘要**：① `parking_lot`/`uuid` 为既有锁包非新增、`glam 0.34.3` 为第二版本（报告措辞）；② features 仅 `ogg+wav` 偏离 AUD-01/DEV_STANDARDS/§25 的五 feature 清单且未同步文档；③ `KiraAudioConfig.assets_root` 与 `AssetServer` 根不一致；④ 无设备时上游不排空 `AudioChannel.commands` 致队列只增不减，且未实现 AUD-17 “回退 NullBackend + 告警”；⑤ 驱动/`bevy_null` 零测试；⑥ `--smoke --audio-null` stdout 混排且忽略 `--frames`；⑦ `Bus::Master` 双计 master（不可达）；⑧ `AudioBridge<B>` 不能持 `Box<dyn AudioBackend>`；⑨ 自然播完未回传 `voice_finished`（Open #8 已披露）；⑩ `drive_kira_demo_audio` 演示系统需追踪替换；⑪ `bevy_null` 写文件错误被忽略；⑫ `--audio-log` 单独给出被静默忽略；⑬ 报告 §9.3 “17 passed” 不含驱动行为覆盖。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 依赖与许可（版本事实/锁文件/许可/白名单/门禁） | 7.8 | 版本事实全部核实（kira 0.27.1 不存在、bevy_kira_audio 0.27.1 真实存在）；默认零影响实测通过；33 个新增条目许可逐个核对，24 个宽松 + 9 个 MPL-2.0；**漏披露 triple_buffer MPL-2.0（P1-1）**；报告把 parking_lot/uuid 写成新增锁包（实为既有）；CI 白名单在默认 feature 下无需改、feature 构建需扩表（已披露）。 |
| 2. 功能正确性（trait/Null/Kira 队列/桥接/确定性/feature-off） | 8.7 | 桥接语义（优先级/可听阈值/令牌桶/50×/总线 level²/静音/听者/10 ms tick/shutdown 幂等）与导演一致且测试充分；`--audio-null` 无浮点、同 seed 逐字节一致、不改 smoke/scene；feature-off 无 JSONL 污染；**驱动 Stop-before-instance 丢失（P1-2）**、assets_root 不一致、无设备队列增长。 |
| 3. 测试有效性（28 + feature 17） | 8.0 | 28 条=14+11+3 计数属实、无硬件依赖、断言有实质内容；feature 17 为既有 lib 测试，**驱动/`bevy_null` 零覆盖**；CLI 测试覆盖确定性与参数矩阵。 |
| 4. 分层与可替换性（D38） | 8.8 | 与 D-U05/草案 25 §15 一致：数据层/桥接在 `wb_render::audio`（零第三方）、真后端在 `wb_app::audio`；换后端仅需实现 `AudioBackend`；`KiraBackend` 队列默认编译可 headless 测；小缺口：`Box<dyn AudioBackend>` 不可直接入 `AudioBridge`。 |
| 5. 衔接/冲突/报告一致性 | 7.8 | 当前 main 合并干净；与 first-screen 存在 add/add `audio/mod.rs` 与 main.rs/lib.rs 冲突（P1-3）；报告事实基本诚实（kira 版本、LUFS 未校准、占位音、无设备 no-op），但许可漏项与“32 个新增锁包”含既有包不准确。 |
| **总评** | **8.3 / 10** | 有条件通过、可合并；合并后立即登记/修复 P1-1（许可登记）、P1-2（驱动 stop 重试）、P1-3（与 first-screen 合并裁决）。 |

---

## 1. 依赖与许可复核

### 1.1 版本事实核查（crates.io index cache + 本地 registry src）

| 核查项 | 结果 | 证据 |
|---|---|---|
| `kira = 0.27.1` 是否存在 | **不存在**（index cache `kira` 共 56 个版本，最高 `0.12.6`，无 0.27.x） | `E:/rust/cargo/registry/index/.../.cache/ki/ra/kira` 解析；报告 §1 L14/§2.1 L33 属实 |
| `bevy_kira_audio 0.27.1` 是否存在/许可/rust-version | 存在；`MIT OR Apache-2.0`；`rust-version = "1.96"`（工具链 1.100.1 满足）；`edition 2024`；`default = ["ogg","spatial"]`；features `ogg/flac/mp3/wav/spatial/settings_loader` | `bevy_kira_audio-0.27.1/Cargo.toml:19-64` |
| 实际解析版本 | `bevy_kira_audio 0.27.1` → `kira 0.12.6`（MIT OR Apache-2.0）→ `cpal 0.18.2`（Apache-2.0）、`symphonia 0.6.1`（MPL-2.0）、`triple_buffer 9.0.1`（**MPL-2.0**） | `Cargo.lock`；各包 `Cargo.toml` |
| `bevy_kira_audio 0.27.1` normal 依赖 | `anyhow ^1.0`、`bevy_app/bevy_asset/bevy_ecs/bevy_platform/bevy_reflect ^0.20`、`kira ^0.12.1`（features `cpal`，`default-features=false`）、`parking_lot ^0.12`、`thiserror ^2`、`tracing ^0.1`、`uuid ^1`（`fast-rng`）；可选 `bevy_curve/bevy_math/bevy_transform`（spatial）、`ron/serde`（settings_loader） | 同 manifest L156-231；报告 §2.1 L35 一致 |
| kira 0.12.6 实际启用的 features | `cpal`（来自 bevy_kira_audio）+ `ogg`+`vorbis`+`wav`+`pcm`（来自本分支 `features=["ogg","wav"]`）；**未启用** `cpal-realtime`/`cpal-realtime-dbus`/`mp3`/`flac`/`opus`（kira 0.12.6 本就无 opus） | `kira-0.12.6/Cargo.toml:54-120`；`cargo tree` |
| 是否误带 Bevy `audio`/rodio | **否**：`cargo tree -p wb_app --features kira-backend -e normal` 中无 `bevy_audio`/`rodio` | 实测（`bevy_kira_audio`/`kira` 命中，无 rodio） |
| `spatial`/`settings_loader`/`flac` | 已关闭（未拉 `bevy_curve` 等；但 Bevy 视图栈自身已含 `bevy_math/bevy_transform`） | `Cargo.toml:31`、`wb_app/Cargo.toml:39` |

### 1.2 `Cargo.lock` 变更（`88c5648^` vs `88c5648`）

- 条目 **412 → 445（+33）**，唯一包名 **389 → 421（+32）**；**无删除、无既有版本变更**。
- 33 个新增 `[[package]]` 中 `glam 0.34.3` 为**第二个 glam 版本**（既有 `glam 0.33.12` 供 Bevy），仅启用 `kira-backend` 时双份编译；其余 32 个为新包名。
- `parking_lot 0.12.5` 与 `uuid 1.29.3` 在 `88c5648^:Cargo.lock` **已存在**（Bevy 可选闭包），本提交未新增；报告 §2.2 L48-49 把它们与“32 个新增锁包”混写（P2-1）。

### 1.3 33 个新增锁包许可复核表

来源：本地 registry `src/.../Cargo.toml`（已解包）或 crates.io API（仅 Linux/macOS 目标包 `alsa/alsa-sys/coreaudio-rs/num-derive/objc2-*`，未在本地缓存）。白名单依据 `DEV_STANDARDS.md:69`（MIT/Apache-2.0/BSD-2/BSD-3/ISC/Zlib/CC0/Unlicense/NCSA/Unicode-3.0；MPL-2.0 仅外围）。

| 包 | 版本 | 许可 | 判定 | 备注 |
|---|---|---|---|---|
| bevy_kira_audio | 0.27.1 | MIT OR Apache-2.0 | ✅ 白名单 | 直接依赖（optional） |
| kira | 0.12.6 | MIT OR Apache-2.0 | ✅ | 传递（白名单“不直接依赖”） |
| cpal | 0.18.2 | Apache-2.0 | ✅ | 设备后端 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | ✅ | 传递 |
| atomic-arena | 0.1.2 | MIT OR Apache-2.0 | ✅ | kira |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | ✅ | uuid fast-rng 路径 |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | ✅ | cpal |
| extended | 0.1.0 | MIT | ✅ | |
| glam | 0.34.3 | MIT OR Apache-2.0 | ✅ | 第二版本（与 0.33.12 并存） |
| mach2 | 0.6.0 | BSD-2-Clause OR MIT OR Apache-2.0 | ✅ | |
| mint | 0.5.9 | MIT | ✅ | |
| num-complex | 0.4.6 | MIT OR Apache-2.0 | ✅ | |
| num-derive | 0.4.2 | MIT OR Apache-2.0 | ✅ | crates.io API |
| pastey | 0.2.3 | MIT OR Apache-2.0 | ✅ | |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | ✅ | 构建期（alsa-sys） |
| regex-lite | 0.1.9 | MIT OR Apache-2.0 | ✅ | |
| rtrb | 0.4.1 | MIT OR Apache-2.0 | ✅ | kira |
| alsa | 0.11.0 | Apache-2.0/MIT | ✅ | Linux 目标；crates.io API |
| alsa-sys | 0.4.0 | MIT | ✅ | Linux 目标；crates.io API |
| coreaudio-rs | 0.14.2 | MIT/Apache-2.0 | ✅ | macOS 目标；crates.io API |
| objc2-audio-toolbox | 0.3.2 | Zlib OR Apache-2.0 OR MIT | ✅ | macOS；crates.io API |
| objc2-avf-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | ✅ | 同上 |
| objc2-core-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | ✅ | 同上 |
| objc2-core-audio-types | 0.3.2 | Zlib OR Apache-2.0 OR MIT | ✅ | 同上 |
| symphonia | 0.6.1 | **MPL-2.0** | ⚠ 已披露/主进程已裁 | 报告 §2.2 已列；文件级弱 copyleft、未修改 |
| symphonia-codec-pcm | 0.6.1 | **MPL-2.0** | ⚠ 同上 | 8 个 symphonia crate 均同 |
| symphonia-codec-vorbis | 0.6.1 | **MPL-2.0** | ⚠ 同上 | |
| symphonia-common | 0.6.1 | **MPL-2.0** | ⚠ 同上 | |
| symphonia-core | 0.6.1 | **MPL-2.0** | ⚠ 同上 | |
| symphonia-format-ogg | 0.6.1 | **MPL-2.0** | ⚠ 同上 | |
| symphonia-format-riff | 0.6.1 | **MPL-2.0** | ⚠ 同上 | |
| symphonia-metadata | 0.6.1 | **MPL-2.0** | ⚠ 同上 | |
| triple_buffer | 9.0.1 | **MPL-2.0** | ⚠ **未披露（P1-1）** | kira 0.12.6 无条件依赖（`Cargo.toml:176-177`；`src/command.rs:22`） |

统计：宽松许可 24 个 + MPL-2.0 9 个（symphonia×8 + triple_buffer×1）。**无 GPL/LGPL/AGPL/CDDL/NC/商业许可**。`parking_lot 0.12.5`（MIT OR Apache-2.0）与 `uuid 1.29.3`（Apache-2.0 OR MIT）为既有锁包、主进程已裁 parking_lot 按白名单登记。

### 1.4 白名单与 CI 门禁

- **不存在 `scripts/check_deps_gate.sh`**（game 仓与参考项目 `workspace/scripts` 均无）；依赖门禁内联在 `.github/workflows/ci.yml:111-190`（`deps` job，`normal_third_party` 白名单在 L140，`cargo tree --locked --offline --workspace -e normal/-e all` 在 L152-153）。
- **默认 feature（无 `kira-backend`）**：实测 `cargo tree --locked --offline --workspace -e normal --prefix none` 的非 `wb_*` 包仅 15 个（`arrayvec bitflags blake3 cfg-if constant_time_eq cpufeatures proc-macro2 quote ron serde serde_core serde_derive syn typeid unicode-ident`），无 `bevy_kira_audio`/`kira`/`cpal`/`symphonia`；按 ci.yml 逻辑逐包模拟 `fail=0`（`-e all` 同样只有 I2 闭包）。**CI 默认门禁不失败、无需改白名单。**
- **feature `kira-backend` 开**：实测闭包除既有 Bevy 视图栈（`bevy`/`bevy_*`/`wgpu`/`winit`/`naga`/…，当前 ci.yml 白名单本就不含 Bevy 因为 `bevy_view` 也默认关）外，新增 `bevy_kira_audio kira cpal symphonia×8 triple_buffer anyhow parking_lot uuid glam(0.34) …`。若 CI 新增 `--features bevy_view`/`kira-backend` 构建：① `normal_third_party` 需按流程追加 Bevy + kira 闭包（并同步 `TOOLCHAIN_DECISIONS.md`/`DEV_STANDARDS.md` §2.4/`TOOLCHAIN_COMPLIANCE_REPORT.md`）；② Linux runner 需 `libasound2-dev`（`alsa-sys` 经 `pkg-config` 链接）；③ Windows 下 `alsa/coreaudio/objc2` 不编译。报告 §2.2 L50 已如实披露。

### 1.5 许可结论

在主进程裁决（symphonia MPL-2.0 可接受、文件级弱 copyleft、未修改；parking_lot 按白名单登记）下，整个闭包可接受，**前提是**：将 `triple_buffer 9.0.1`（MPL-2.0）与 8 个 `symphonia*` 一并写入裁决记录、`TOOLCHAIN_COMPLIANCE_REPORT.md`、发版 `THIRD_PARTY_NOTICES.txt`（若发布包启用 `kira-backend`）与 `AUD-T13` 许可清单（P1-1）。

---

## 2. 默认构建零影响与门禁复核（独立复跑）

| 命令 | 结果 | 说明 |
|---|---|---|
| `cargo fmt --all --check` | ✅ 通过 | 实测 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ✅ 通过（20.13s） | 实测 |
| `cargo test --workspace --locked` | ✅ **48 结果块 / 1339 passed / 0 failed / 6 ignored** | 实测，与报告 §9.2 完全一致 |
| `cargo tree --locked --offline --workspace -e normal` | ✅ 不含 kira/bevy_kira_audio/symphonia/cpal | 实测 |
| CI `deps` 门禁逻辑模拟（默认 feature） | ✅ `fail=0` | 实测（逐包比对白名单） |
| `cargo check -p wb_app --features kira-backend --locked --offline` | ✅ 通过（2m08s，Bevy 0.20.1 + bevy_kira_audio 0.27.1 + kira 0.12.6） | 实测；同时编译 `bevy_null.rs`（`bevy_view` 隐含） |
| `cargo test -p wb_app --features kira-backend --lib --locked --offline` | ✅ **17 passed / 0 failed**（6 `lib.rs` + 11 `audio::tests`） | 实测，与报告 §9.3 一致 |
| `cargo clippy -p wb_app --features kira-backend --all-targets --locked -- -D warnings` | 未独立复跑 | 报告声称通过；`cargo check` 已通过且默认 clippy 全绿 |
| 窗口/真机播放/截图 | 未运行 | 无声卡/无窗口环境；报告 §11 已披露 |

---

## 3. 功能正确性审查

### 3.1 `AudioBackend` / `NullBackend` / `KiraBackend` — PASS（附 P2-8）

- `wb_render::audio::backend::AudioBackend`（`backend.rs:124-159`）：4 必选原语（`start/stop/set_volume/fade`）+ 5 默认方法（`set_bus_volume/set_listener/tick/play_cue/shutdown`）；对象安全（`&mut dyn AudioBackend` 驱动 `flush` 测试 `bridge_tests.rs:29-58`）。`flush` 签名放宽 `&mut (impl AudioBackend + ?Sized)`（`director.rs:1396`）且改调 `set_bus_volume`（默认转发 `set_volume`，既有测试与 `NullBackend` 仍记录 `SetVolume`）。语义不变：24 槽/6 循环/6 音乐流/权重抢占/40 ms 淡出/令牌桶 12→24/s/50× 过滤/ducking/9 态 FSM 均由 `AudioDirector` 决定（`director.rs` 仅 4 行改动）。
- `NullBackend`（`backend.rs:244-380`）：记录 8 种 `BackendCall`；`play_cue` 对越界 `CueId(≥270)` 返回 `false` 不记录；辅助统计完整。
- `KiraBackend`（`wb_app/src/audio/kira_backend.rs:80-180`）：默认构建零第三方、可 headless 测；`bus_q12[5]` 记录；`DIRECT_VOICE_BASE = 0x4000_0000` 高段 ID 与导演 1 起 ID 不冲突；`shutdown` 幂等且之后忽略全部调用（含 `play_cue`/`set_volume`）。正确。

### 3.2 `AudioBridge<B>`（`wb_render/src/audio/bridge.rs`）— PASS

- `play_cue`：`priority=None` 取 `CueDef.priority`、`Some` 裁剪到 ≤5；`heard_q8` 交导演裁剪/丢弃；仅入队，`tick/flush` 才下发（`bridge.rs:117-129,205-223`）。
- `tick(dt_ms)`：真实毫秒累积，10 ms/tick（`AUDIO_TICK_MS`），余数保留；顺序 `backend.tick(dt_ms)` → `director.flush`；不随模拟倍率变调（`bridge.rs:205-215`）。
- `set_bus_volume(bus, level 0..=100)` → 导演 `set_bus_level`（`gain=level²`，>100 裁剪）；`flush` 仅在有效增益变化时按 `Bus::ALL` 顺序下发 5 条；`set_bus_muted`/`set_master_muted` 不影响决策（`bridge_tests.rs` 14 与 `volume_and_mute_do_not_change_decisions` 验证）。
- `set_listener` 存储并立即转发、不触任何 cue 决策；`shutdown` 先 flush 再 `backend.shutdown()`、幂等，之后 `tick/flush` 返回默认且不触碰后端（`bridge.rs:226-233`；测试 #10）。
- 确定性：`wb_render::audio` + `KiraBackend` 无浮点/无墙钟/无 RNG/无 `HashMap` 迭代；`bridge_script_determinism_two_runs_identical` 验证日志/统计/状态哈希一致。正确。

### 3.3 `--audio-null` 确定性 / feature-off 行为 — PASS（附 P2-6、P2-12）

- `NullAudioSession`（`wb_app/src/audio/mod.rs:98-251`）：每次 `tick/flush/shutdown` 采集新增 `BackendCall` 为 JSONL 后清空；`call_to_jsonl`/`q12_to_db_x100` 整数定点（`null_log.rs:15-112`），无 NaN/inf，字段顺序固定；同 seed 两次输出逐字节一致（单测 + CLI 集成测试实测）。
- 脚本 60 帧 × 16 ms（`mod.rs:263-348`）覆盖 9 类事件/音乐/stinger/总线音量/静音/主静音/10× 倍率/暂停恢复/ducking；seed 仅影响听者格坐标。
- 不改模拟/场景：`null_script_does_not_change_smoke_or_scene` 验证 `run_smoke`/`DemoWorld::entities`/`build_scene` 前后逐项一致；CLI 测试验证 `--no-audio` 与默认 smoke 输出一致、互斥/缺值退出码 2。**AUD-T10 仅为子集**（本分支无 `SimSession`/`world_hash` 路径），报告 §7/§10 已诚实标注。
- feature-off：默认 `AudioMode::Null` 但不输出 JSONL；`--no-audio` 完全关闭；`--audio-null` 强制 Null。行为符合设计。

### 3.4 Kira 驱动（feature `kira-backend`，`kira_driver.rs`）— PARTIAL（P1-2；P2-3/4/7/9/10）

- 逐符号核对 `bevy_kira_audio 0.27.1` 源码：`AudioPlugin`、`AudioApp::add_audio_channel::<T>()`、`AudioSystemSet::PlayTypedChannels`、`AudioChannel<T>`/`AudioControl::play(&self, Handle<AudioSource>) -> PlayAudioCommand`、`PlayAudioCommand::{looped,with_volume,linear_fade_in,handle}`、`AudioInstance::{set_decibels,stop}`、`AudioTween::linear(Duration)`、`Decibels: From<f32>`、`AssetServer::load` 均存在且签名匹配；`cargo check --features kira-backend` 实测通过。
- 总线合成：`eff_q12[5]` 由 `SetBusVolume` 维护；`sub = eff(sub)×4096÷eff(master)`（master≤0 → 0），再 `master×sub×voice` 合成 dB（`kira_driver.rs:135-161`）。数学上 `master×sub = eff(sub)`（master 抵消），最终 `eff(sub)×voice/4096²`，与导演“子总线有效增益已含 master 链与 ducking”语义一致。
- 声部映射：`Start` 同批预读配对 `Fade` 作初始增益与 `linear_fade_in(ticks×10 ms)`；`Fade` 既有声部 `set_decibels`，实例未落 `Assets` 时记 `pending_fade_ms` 并在帧首重试（`kira_driver.rs:250-256,314-331`）；`Stop` 移除并 `stop(10 ms)`；4 条类型化通道按 `CueDef.bus` 路由；`CueDef.looped` → `.looped()`；缺失资产按 `{assets_root}/audio/{music|sfx|ui|ambience}/{id}.{ogg|wav}` 再回退 `audio/{id}.*` 查找，不存在则每资产一次 `eprintln!` + no-op（`kira_driver.rs:107-115,164-201`）。资产异步未就绪时 `bevy_kira_audio` 自身 `Retry`（`audio_output.rs:361-365`），同帧 `Start` 经 `PlayTypedChannels` 执行。
- 无设备：核对 `bevy_kira_audio/src/audio_output.rs:47-57` —— `AudioManager::new` 失败时 `manager = None` + `warn!`，不 panic；`play_channel` 在 `manager.is_none()` 时直接 return（L294-297）。报告“安全 no-op”属实；但（P2-4）该路径不排空 `AudioChannel.commands`，驱动每帧仍 `channel.play()` 入队，长时无声卡会话队列只增不减；且 AUD-17 “自动回退 NullBackend 并告警”未实现（仅上游 warn + 静默丢弃）。
- **P1-2（Stop/Shutdown 丢失）**：见 §8。`AudioInstance` 在 `PlayTypedChannels`（同帧稍后）或资产加载完成后才插入 `Assets<AudioInstance>`；`kira_driver.rs:332-339` 的 `Stop` 与 `385-391` 的 `Shutdown` 在 `instances.get_mut(&handle)` 为 `None` 时静默跳过并已移除/清空声部表。同帧 `Start+Fade+Stop` 可达：`AudioDirector::advance` 在 `flush` 内先执行，到期一次性声部把 `AudioCmd::Stop` 压入同一 `cmd_queue`（`director.rs:530-537`，flush L1396-1420 顺序排空），故 `dt_ms` 较大或 `duration_ticks ≤ dt`（表内最短 3 tick）时同批下发；资产加载期被抢占/暂停/`stop_loop`/`reset_for_load` 同样触发。循环类被 `stop_loop`/`reset_for_load` 停掉时若资产尚未加载完成，加载后将成为无法停止的循环声。
- **P2-3**：`resolve_asset` 用 `cfg.assets_root.join(rel).is_file()` 判定，但 `asset_server.load(rel)` 相对 AssetServer 的根（默认 `assets`）；`assets_root != "assets"` 时存在性检查与加载路径错位。
- **P2-7**：`combine_decibels` 对 `Bus::Master` 会把 master 计两次（`sub_bus_q12(Master)=eff[Master]` 再乘 master）；实测 `table.rs` 中 `Bus::Master` 出现 0 次，当前不可达，属潜在缺陷。
- **P2-9**：未把 `PlaybackState::Stopped` 回传 `director.voice_finished`（报告 Open #8 已披露）；一次性声部依赖表内 `duration_ticks` 过期，真实素材时长偏离时会提前 Stop 截断或拖尾。
- **P2-10**：`drive_kira_demo_audio`（`kira_driver.rs:398-405`）为首帧 UI 点击+和平音乐、固定 16 ms 的演示系统；报告 Open #4 已披露，需在第一屏/Simulation 合并后替换为真实 `dt_ms`/事件/统计接线并防止遗留。

### 3.5 占位音脚本（`tools/audio/gen_placeholders.py`）— PASS

- 纯 stdlib（`wave/struct/math/re`），解析 `table.rs` 的 `CueDef` 270 条、按 `kind/bus` 分类（`Music/Stinger/Layer→music`、`Ui→ui`、`Sfx+Ambience→ambience`、其余 `sfx`），与 `kira_driver::asset_rel_path` 规则一致；48 kHz/16-bit 单声道；非循环 0.12 s、循环/音乐/stinger/分层 1.0 s，5 ms/20 ms 包络；`--dry-run/--only-ui/--out`；`--out` 末级目录名 `audio` 时自动避免 `audio/audio/`。生成物未入库（`git status` 干净）。

---

## 4. 测试有效性

- 计数核实：`bridge_tests.rs` 14、`wb_app/src/audio/tests.rs` 11、`tests/audio_null_cli.rs` 3 = **28**（`grep -c '#\[test\]'`），报告一致；feature 下 `wb_app --lib` **17**（6 个既有 `lib.rs` 测试 + 11 audio 测试）实测一致。
- 默认 28 条全部无需硬件/GPU/声卡；覆盖：trait 默认方法/对象安全、NullBackend 记录、桥接 flush 顺序（5 总线→Start→Fade→Stop）、tick 累积、优先级/可听阈值、令牌桶/豁免/50× 过滤、总线 level²/静音/裁剪、听者转发、事件/音乐/stinger、shutdown 幂等、声部回收/冷却、暂停/读档 reset、确定性双跑、音量不影响决策；`--audio-null` JSONL 形状/确定性/seed 敏感/smoke 不变/写文件；CLI 确定性/文件与 stdout 不混/参数错误码。断言实质、边界齐全。
- 不足（P2-5）：`kira_driver.rs` 与 `bevy_null.rs` **零测试**（feature 17 条不含任何驱动/插件/资产路径/dB 合成测试）；`combine_decibels`/`sub_bus_q12`/`asset_rel_path` 可下沉为默认构建可测纯函数；P1-2 的 Stop-before-instance 场景无覆盖。
- 小瑕疵（不影响通过）：`bridge_tests.rs` `bridge_token_bucket_rate_exemptions_and_high_speed_filter` 末尾 `assert!(matches!(tail, Some(BackendCall::Fade { .. })))` 断言较弱且与主题无关。

---

## 5. 分层与可替换性（D38 / 草案 25 §15 D-U05）

- **归属正确**：数据层/状态机/桥接在 `wb_render::audio`（零第三方依赖、`std`-only、`#![forbid(unsafe_code)]`、整数确定性）；真后端（`KiraBackend` 队列 + `kira_driver` + `bevy_null` + CLI JSONL）在 `wb_app::audio`；内核 crate（`wb_core..wb_headless`）不依赖音频。与 `AUDIO_PLAN.md` §0.3 / 草案 25 §15 L1195 一致。
- **可替换性**：换后端只需实现 `AudioBackend`（4 必选 + 可选覆盖）并包进 `AudioBridge<B>`；`KiraBackend` 默认编译、无第三方，队列语义可 headless 测试；kira/Bevy 依赖仅 feature `kira-backend` 开启时进入。
- 小缺口（P2-8）：`AudioBridge<B: AudioBackend>` 无 `impl AudioBackend for Box<dyn AudioBackend>`，无法运行时装入 `Box<dyn AudioBackend>`（需枚举或 blanket impl）——对无设备回退/热切换后端有影响；当前静态 `KiraBackend` 路线不受影响。

---

## 6. 衔接与合并冲突预估

- **与 `i6-audio`（已合 main `5bc164b`）**：本分支父提交 `d7f7d78` 已含 `5bc164b`；`wb_render::audio` 原有 39 条测试保持通过（现 53 passed）；`director.rs` 仅 4 行改动，语义不变。PASS。
- **与 `V0-15`（音频最小接线）**：已提供 `AudioBackend` 实装、`KiraAudioBackend`（feature 可选）、`--audio-null` JSONL、AUD-T10 子集；`SessionEvent→AudioEvent` 翻译层与 `wb_headless --audio-null` 未做（报告 Open #4/#11 已披露），符合 V0-15 “可先起（Null 路径）”。
- **与当前 main `3d59423`**：`git merge-tree` 实测 **0 冲突标记**（`merged`）；main 自 `d7f7d78` 起仅在 `Cargo.toml` 末尾加 `wb_narrative` profile、`ci.yml` 加 ignored 测试步骤、`TOOLCHAIN_COMPLIANCE_REPORT.md` 一行，**未触碰 `wb_app`/`wb_render::audio`/`Cargo.lock`**。**当前可直接合并。**
- **与在飞 `feat/i5-first-screen`（未合 main）**：该分支相对 merge-base 改 24 文件 +8434/−139，其中：
  1. `crates/wb_app/src/audio/mod.rs`：first-screen 新增 99 行占位（**另一套 `AudioBackend` trait（`emit`/`drain_log`）、`AudioEvent{UiClick,WorldReady,SpeedChanged,Screenshot}`、`NullAudioBackend`**，1 个测试 `t0_null_audio_backend_logs_jsonl`，当前无调用点但 `lib.rs:33` 有 `pub mod audio;`）→ 与本分支同路径 **add/add 冲突**，且同名 trait 语义冲突，不能并集（P1-3）。
  2. `crates/wb_app/src/lib.rs`（+112 行）：`AppConfig` 增约 15 字段（`screen/shot_dir/size/style/ticks/metrics/headless/save_path/...`）、`parse_args`/`USAGE`/`Default` 大改 → 与本分支 `AppConfig` 3 字段/解析/USAGE 冲突。
  3. `crates/wb_app/src/main.rs`（878 行改动）：重写为 `--headless` + 主菜单→新世界→世界视图流程；本分支在旧 `bevy_main::run` 上的音频装配块（`--audio-null`/Kira）将被替换，需迁入 first-screen 新结构。
  4. `crates/wb_app/Cargo.toml`（+7 行 `wb_world/wb_sim/wb_save` 依赖）与本分支 feature/optional 依赖相邻，`Cargo.lock` 双方均改（first-screen 另改 `wb_app`/`wb_mod` 依赖条目）。
  5. 报告 Open #12 只列了 `AppConfig/main.rs` 冲突，**漏列 `audio/mod.rs` add/add 与 trait 重复**。
  - **建议合并顺序**：若先合本分支（当前 main 干净）→ first-screen 合并/rebase 时按裁决保留本分支 `wb_app::audio`（唯一后端抽象），删除 first-screen 的占位 `audio/mod.rs`（其 1 个测试移除或改测 `NullAudioSession`），first-screen 的 UI/状态事件改调 `AudioBridge::on_event/play_cue/update_music/tick`；若 first-screen 先合，则本分支 rebase 时同样按此裁决解冲突，并把 `bevy_main` 音频装配迁入新 App 流程（替换 `drive_kira_demo_audio`）。

---

## 7. 报告一致性核对（`docs/I6_AUDIO_KIRA_REPORT.md`）

| 报告声明 | 复核 | 判定 |
|---|---|---|
| `kira 0.27.1` 不存在；实际 `bevy_kira_audio 0.27.1 → kira 0.12.6` | index cache 复核成立（kira max 0.12.6；bevy_kira_audio 0.27.1 存在） | ✅ 准确 |
| `Cargo.lock` 新增 32 唯一包名（389→421 / 412→445 条目） | 实测 +33 条目 / +32 名称；无删除/版本变更 | ✅（“32 包”宜写明 33 条目含第二 glam） |
| `parking_lot 0.12.5`/`uuid 1.29.3` 属“32 个新增锁包” | 二者在 `88c5648^:Cargo.lock` 已存在（Bevy 闭包） | ❌ 措辞不准（P2-1） |
| 许可：仅 symphonia 为 MPL-2.0 待裁 | `triple_buffer 9.0.1` 同为 MPL-2.0 且未列 | ❌ 漏项（P1-1） |
| 默认构建零新增编译依赖 | `cargo tree` 默认无 kira；CI deps 模拟 `fail=0` | ✅ |
| 新增 28 测试（14+11+3） | `grep -c '#\[test\]'` = 14/11/3 | ✅ |
| workspace `1339 passed / 0 failed / 6 ignored` | 实测一致 | ✅ |
| feature 下 `wb_app --lib` 17 passed | 实测一致（含 `audio_mode_from_config_matrix` 在 feature 开时返回 Kira） | ✅（但不含驱动行为测试，P2-13） |
| `cargo check`/`clippy --features kira-backend` 通过 | check 实测通过；feature clippy 未独立复跑 | ✅/未复跑 |
| LUFS 未校准、占位音非最终素材、无设备走查未做、真实资产 Open | 报告 §6/§8/§11 明确披露；占位脚本未入库 | ✅ 诚实 |
| 与 first-screen 冲突点 | 漏列 `audio/mod.rs` add/add 与 trait 重复 | ⚠（P1-3） |
| 无 `scripts/check_deps_gate.sh`（任务书口径） | 门禁在 `.github/workflows/ci.yml` `deps` job | 说明 |

---

## 8. 问题清单（P0 / P1 / P2）

### P0（0）
无。

### P1（3）

1. **P1-1 许可复核漏项：`triple_buffer 9.0.1` 为 MPL-2.0 未披露/未登记。**
   - 位置：`docs/I6_AUDIO_KIRA_REPORT.md:36`（只列依赖名）、`:47`（仅列 symphonia）、`:283`（Open #5 仅列 symphonia/parking_lot/uuid）；`Cargo.lock` `triple_buffer 9.0.1`；`kira-0.12.6/Cargo.toml:176-177` 无条件依赖；`triple_buffer-9.0.1/Cargo.toml:40` `license = "MPL-2.0"`。
   - 影响：许可门禁（NFR-30 / AUD-T13）清单不完整；`kira-backend` 发布构建的 NOTICE 会漏 1 个 MPL-2.0 包（合计 9 个：symphonia×8 + triple_buffer）。
   - 建议：报告 §2.2/§11 补 `triple_buffer 9.0.1`（MPL-2.0、未修改、仅视图层静态链接、经 kira 传递）；主进程裁决记录扩展至该包；`TOOLCHAIN_COMPLIANCE_REPORT.md`/`THIRD_PARTY_NOTICES.txt`（feature 发布包）/AUD-T13 清单同步为 9 个 MPL-2.0 包。

2. **P1-2 Kira 驱动 `Stop`/`Shutdown` 在 `AudioInstance` 尚未落入 `Assets<AudioInstance>` 时静默丢失。**
   - 位置：`crates/wb_app/src/audio/kira_driver.rs:332-339`（`Stop`：`if let Some(mut inst) = instances.get_mut(&v.handle)`，`None` 时仅移除声部）、`:385-391`（`Shutdown` 同）；同帧 `Start+Fade+Stop` 来源 `crates/wb_render/src/audio/director.rs:530-537` + `:1396-1420`；上游资产未就绪 `Retry` 在 `bevy_kira_audio-0.27.1/src/audio_output.rs:361-365`，实例插入在 `:283-286`。
   - 影响：① 资产异步加载期声部被抢占/暂停/`stop_loop`/`reset_for_load` 停止 → Stop 丢失且声部已移出 `state.voices` → 资产就绪后声音照常播放且无法停止（循环类永久循环、读档后残留旧声）；② 同一次 flush 内 `Start+Fade+Stop`（大 `dt_ms` 或 `duration_ticks ≤ dt`，表内最短 3 tick）→ 实例要到同帧 `PlayTypedChannels` 才创建，Stop 丢失 → 已到期的一次性声部仍会播放；③ `Shutdown` 在加载期同理。
   - 建议：`KiraDriverState` 增 `pending_stop: Vec<Handle<AudioInstance>>`（或在 `KiraVoice` 保留 `stop_requested: bool`，在帧首重试区对已物化实例 `stop(10 ms)` 后移除）；`Stop`/`Shutdown` 遇到 `instances.get_mut` 为 `None` 时转入 pending 而非丢弃；补 feature 下测试（至少覆盖“Start→Stop 同批/下一帧才物化”的纯状态逻辑，可把命令应用逻辑抽成不依赖 Bevy 运行时的函数测试）。

3. **P1-3 与在飞 `feat/i5-first-screen` 的 `wb_app::audio` 同路径 add/add 冲突 + trait 语义重复（合并裁决项）。**
   - 位置：本分支 `crates/wb_app/src/audio/mod.rs`（360 行）vs `feat/i5-first-screen:crates/wb_app/src/audio/mod.rs`（99 行，另一套 `AudioBackend`/`AudioEvent`/`NullAudioBackend`，`lib.rs:33 pub mod audio;`）；报告 `docs/I6_AUDIO_KIRA_REPORT.md:290` Open #12 只列 `AppConfig/parse_args` 与 `bevy_main::run`。
   - 影响：两分支合并时 `audio/mod.rs` 冲突且不能并集；若误留两套 `AudioBackend` 会违反“单一后端抽象”与 D38 可替换性；first-screen 的 `t0_null_audio_backend_logs_jsonl` 需迁移/删除。
   - 建议：主进程明确裁决——本分支 `wb_app::audio`（`wb_render::audio::AudioBackend` + `AudioBridge` + `NullAudioSession` + `KiraBackend`）为唯一实现；first-screen 合并/rebase 时删除其占位 `audio/mod.rs`（或改为 re-export 本分支 `AudioMode`/`NullAudioSession`），把 UI/状态事件接入 `AudioBridge`；报告 Open #12 补列该文件。

### P2（13）

1. **P2-1 报告依赖措辞**：`parking_lot 0.12.5`/`uuid 1.29.3` 为 `88c5648^` 既有锁包，并非本提交新增；实际新增 33 条目/32 包名，`glam 0.34.3` 为第二个 glam 版本。建议报告 §2.2 L48-49 与 §1 L16 修正，并注明 feature 开时双 glam 编译开销（`Cargo.lock` 现状）。
2. **P2-2 features 偏差未同步需求/治理文档**：实现仅 `ogg`+`wav`（`Cargo.toml:31`、`wb_app/Cargo.toml:39`），而 `GAME_DEV_REQUIREMENTS.md:779` AUD-01、草案 25 §15 L1191、`docs/DEV_STANDARDS.md:74` 写 `ogg/flac/wav/spatial/settings_loader`。收窄对 MVP 合理（少 ron/serde/bevy_curve 与 flac 解码），但需同步：更新 AUD-01/§15/§2.4 为“MVP: ogg+wav；spatial/settings_loader/flac 延后”，并注明 `ListenerParams` 仅存储（无 panning/空间轨）、音量设置走自读 `settings.ron`（非 `settings_loader`）、FLAC 仅母带。
3. **P2-3 `KiraAudioConfig.assets_root` 与 `AssetServer` 根不一致**：`kira_driver.rs:189-201` 用 `cfg.assets_root.join(rel).is_file()` 检查却 `asset_server.load(rel)`（相对 AssetServer 根，默认 `assets`）。建议删去可配置项或与 `AssetPlugin.file_path` 对齐并在文档注明；`assets_root != "assets"` 时当前会检查通过但加载错位。
4. **P2-4 无设备降级不完整（AUD-13/AUD-17）**：上游 `AudioOutput.manager=None` 时 `play_channel` 直接 return 不排空 `AudioChannel.commands`（`bevy_kira_audio/src/audio_output.rs:294-297`），本驱动仍每帧 `channel.play()`（`kira_driver.rs:203-219`）→ 无设备长时会话 `AudioChannel.commands` 只增不减；且未实现“自动回退 NullBackend + 告警”。建议：feature 下检测无设备后停用驱动或切 `NullBackend` 记录；至少在 Open #5/#6 登记并纳入 AUD-T17/soak。
5. **P2-5 驱动/`bevy_null` 零测试**：28+17 条均不触达 `KiraAudioPlugin`/`drive_kira_audio`/`resolve_asset`/`combine_decibels`/`sub_bus_q12`/`asset_rel_path`/`bevy_null`。建议将纯函数移出 feature 门控（或 `#[cfg(test)]` 可测）并补：dB 合成（含 master/静音/voice 边界）、资产路径候选顺序、Stop-before-instance 重试、无设备/缺资产 no-op。
6. **P2-6 `--smoke --audio-null` stdout 混排且忽略 `--frames`**：`main.rs:13-14` `run_audio_null_script(cfg.seed, 0)` 固定 60 帧；`:44-49` 先打印 smoke 摘要再打印 JSONL，CLI 测试靠过滤 `{` 行。建议 stdout 只输出 JSONL（smoke 摘要走 stderr）或要求 `--audio-log`，并统一 `--frames` 语义（Bevy 路径用 `effective_frames()`）。
7. **P2-7 `combine_decibels` 对 `Bus::Master` 双计 master**：`kira_driver.rs:135-161`；当前 `table.rs` 无 `Bus::Master` cue（0 次）不可达。建议对 `Bus::Master` 直接返回 `voice_q12` 合成值或 `debug_assert!(bus != Bus::Master)`。
8. **P2-8 `AudioBridge<B>` 不能持 `Box<dyn AudioBackend>`**：无 `impl AudioBackend for Box<dyn AudioBackend>`/枚举；运行时切换后端（无设备回退）需额外包装。建议补 blanket impl（`backend.rs`）或文档注明。
9. **P2-9 自然播完未回传 `voice_finished`**（报告 Open #8 已披露）：一次性声部靠表内 `duration_ticks` 过期，真实素材时长偏离会提前 Stop 或拖尾；接入真实资产时用 `AudioInstance::state()`/通道状态回传 `director.voice_finished`。
10. **P2-10 `drive_kira_demo_audio` 演示系统**（`kira_driver.rs:398-405`）：固定 16 ms、首帧点击+和平音乐；第一屏/Simulation 合并后须替换为真实 `dt_ms`/事件/统计/倍率/暂停/读档接线并删演示系统（建议在任务台账挂追踪项）。
11. **P2-11 `bevy_null.rs:61-66` 写文件忽略错误**（`let _ = f.write_all/flush`）；CLI 路径写失败会 exit 1，Bevy 路径静默。建议 stderr 告警并让 AppExit 非零或至少记录。
12. **P2-12 `--audio-log` 单独给出被静默忽略**（`lib.rs` parse_args 接受，但无 `--audio-null` 时不用）；建议报错或文档说明“仅与 `--audio-null` 联用”。
13. **P2-13 报告 §9.3 测试口径**：`17 passed` 为 `wb_app --lib`（6 既有 + 11 audio），不含驱动行为覆盖；建议报告标注“驱动/插件路径仅有编译验证，无运行时测试”。

---

## 9. 是否可合并与建议

- **可合并（Yes）**：无 P0；默认构建/测试零新增依赖与零回归（实测 1339 passed / clippy / fmt / deps gate 模拟全绿）；feature `kira-backend` 默认关、编译与 17 lib 测试实测通过；当前 main `3d59423` 合并无文本冲突（`git merge-tree` 0 冲突）。
- **合并时/合并后立即处理**：
  1. 登记/裁决 P1-1（`triple_buffer 9.0.1` MPL-2.0 补入许可表/NOTICE/AUD-T13），并修正 P2-1/P2-2/P2-13 报告与需求文档口径（AUD-01 features 收窄）。
  2. 合并后尽快修 P1-2（驱动 Stop/Shutdown pending 重试）并补驱动纯函数/状态测试（P2-5）；在启用 `kira-backend` 发布构建前闭合 P2-3/P2-4。
  3. 与 `feat/i5-first-screen` 的合并前先做 P1-3 裁决（保留本分支 `wb_app::audio`，删 first-screen 占位 `audio/mod.rs`，迁移其事件调用到 `AudioBridge`），并同步 Open #12。
  4. 若 CI 未来增加 `--features bevy_view`/`kira-backend` job：按 §1.4 扩 `normal_third_party` 白名单、同步治理文档、Linux 装 `libasound2-dev`。
- **不影响合并的 Open（报告已披露，保持）**：真实音频素材/LUFS 校准/音量 UI 与持久化/完整事件接线/`wb_headless --audio-null`/空间化/`AudioTrack` 效果/真机走查。

---

## 10. 复现命令（本次独立复跑）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'
export CARGO_TARGET_DIR='E:\rust\target-review-audio'
cd E:/新worldbox项目调查/game-worktrees/i6-audio-kira

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked            # 48 blocks: 1339 passed / 0 failed / 6 ignored
cargo tree --locked --offline --workspace -e normal --prefix none   # 无 kira/bevy_kira_audio
cargo check -p wb_app --features kira-backend --locked --offline    # OK (2m08s)
cargo test -p wb_app --features kira-backend --lib --locked --offline  # 17 passed
# 合并冲突预演（只读）：
#   git -C E:/新worldbox项目调查/game merge-tree $(git merge-base main 88c5648) main 88c5648  # 0 conflict markers
```

---

## 11. 修复复验（`i6-audio-kira-fix`，2026-12-17，worktree `game-worktrees/i6-audio-kira`，分支 `feat/i6-audio-kira`）

> 修复子进程在 `feat/i6-audio-kira` 内执行：基于 `88c5648` + `git merge main`（`53b5d43`，330 文件，**无冲突自动合并**；`full_stack.rs` 金值以 main WBH2 为准，本分支未改）。本复验为修复子进程自测记录（非独立二次审校）。

| 项 | 处置 | 验证 |
|---|---|---|
| **P1-1 许可** | 33 个新增锁包逐一登记（24 宽松 + 9 MPL-2.0 = `symphonia*`×8 + **`triple_buffer 9.0.1`**）；MPL-2.0 文件级弱 copyleft、未修改、仅视图层静态链接、默认 feature 关 → 可接受；写入 `docs/I6_AUDIO_KIRA_REPORT.md` §2.2/§11/附录 A、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md` §8、`docs/DEV_STANDARDS.md` §2.3/§2.4；AUD-T13 义务（发布 feature 包 NOTICE 列 9 包） | 逐包表 33 行；无 GPL/LGPL/AGPL/CDDL/NC/商业许可 |
| **P1-2 Stop/Shutdown 丢失** | `KiraDriverState.pending_stop`（上限 128、保序）+ 帧首 `retry_pending_stops`（物化后 `stop(10 ms)` 并移出）；`Stop`/`Shutdown` 遇 `instances.get_mut == None` 入队；同批 `Start→Stop`/`PlayCue→Stop` 由 `later_stop_in_batch` 直接抵消 | feature 下 6 条驱动测试（同批抵消、待停重试、队列上限等）通过；feature lib **23 passed** |
| **P1-3 first-screen 冲突** | Open #12 补列 `crates/wb_app/src/audio/mod.rs` add/add 与 first-screen 占位 `AudioBackend`/`AudioEvent`/`NullAudioBackend` 重复；给出裁决建议（保留本分支 `wb_app::audio` 为唯一后端抽象，first-screen 删占位 `audio/mod.rs` 并把事件接入 `AudioBridge`；`AppConfig/main.rs` 冲突迁移音频装配并替换 `drive_kira_demo_audio`） | 文档裁决项（合并 first-screen 时执行） |
| **P2-1..13** | 已处理 12 项：P2-1 报告措辞（33 条目/32 名/第二 glam；parking_lot/uuid 既有）；P2-2 features 收窄同步 DEV_STANDARDS（MVP `ogg`+`wav`）；P2-3 删除 `assets_root`，固定 `ASSETS_ROOT="assets"` 对齐 `AssetPlugin.file_path`；P2-4 无设备探测（连续 120 帧无物化 → 告警 + 清空 + 静默降级不再入队播放）；P2-5 驱动纯函数/状态 6 测试；P2-6 `--smoke --audio-null` stdout 纯 JSONL / smoke 摘要走 stderr + `--frames` 生效；P2-7 `sub_bus_q12(Master)=4096` 不双计；P2-8 `impl AudioBackend for Box<dyn AudioBackend>` + 测试；P2-10 `drive_kira_demo_audio` 标注待替换追踪；P2-11 `bevy_null` 写失败 stderr 告警 + `AppExit::error()`；P2-12 `--audio-log` 无 `--audio-null` 报错退出码 2；P2-13 报告 §9.3 口径修正（23 = 6 既有 + 11 audio + 6 驱动，无 Bevy 运行时测试）。**P2-9 保持 Open #8**（自然播完未回传 `voice_finished`） | 默认新增测试 30（`wb_render` 15 + `wb_app` 11 + CLI 4） |
| **门禁复跑**（`CARGO_TARGET_DIR=E:\rust\target-audio`） | `cargo fmt --all --check` ✅；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` ✅；`cargo test --workspace --locked --offline` ✅ **1731 passed / 0 failed / 12 ignored**（58 块）；`cargo clippy -p wb_app --features kira-backend --all-targets --locked --offline -- -D warnings` ✅；`cargo test -p wb_app --features kira-backend --lib --locked --offline` ✅ **23 passed / 0 failed**；`bash scripts/check_deps_gate.sh` ✅（默认 feature 白名单不变）；`bash scripts/check_unsafe_scan.sh` ✅；默认 `cargo tree -e normal` 无 kira 闭包（命中 0） | 全部通过 |

**复验结论**：P1×3 已处理（P1-3 为合并裁决文档项）；P2 12/13 已修（P2-9 为已披露 Open）；许可清单 33 条逐一登记；默认构建零新增依赖、feature 构建编译/测试/ clippy 全绿；**可合并到 main**。
