# 《新世界盒》音频方案（AUDIO_PLAN）

> **文档性质**：蓝图第 10 章《渲染与像素美术》音频小节、第 25 章《美术素材规格与像素动画管线》音频附录（或独立“音频与声音设计”章）与 R4 音频工程的施工种子文档（汇总，不改蓝图正文）。**读者**：R1-10/25 章节 owner、R4 视图/音频工程、R2/R3 审校、外包/音频制作。
> **版本**：v1.1（2026-12-18，R2 `fix-r2-d`：吸收 `ext-research-audio-assets.md` 的 AA-01/AA-02/AA-04/AA-05/AA-09；归属措辞改为数据层 `wb_render::audio` + 真后端 `wb_app::audio::KiraBackend`；AUD-T03 增 Vorbis 断言）；基于 v1.0（2026-12-17）。**输入**：`SHARED_CONTEXT.md`（D-03、A-01/A-02/A-03）、`ext-research-rendering-animation.md`（下称 [X-RA]，§7 音频与 RD-09/RD-08）、`themes/19-rendering-ui-god-tools.md`（下称 [T19]，S6 音频总线）、`ART_CONTENT_PIPELINE_PLAN.md`（下称 [ART-P]，目录/许可/AI/分期口径）、`PERF_BUDGET.md`（下称 [EV-P]，内存/预算口径）、`research-weather-disaster-powers.md`（下称 [R-WX]，13 天气 / 灾害 / 神力 / 末日）、`research-content-creature-rules.md`（下称 [R-CR]，148 候选生物）、`research-humans-labor-civ-economy.md`（下称 [R-HC]，人生/文明事件）、草案 `00/01/02/05/12/16/17`、参考项目 `repos/01-ashfolk/src/audio/*` 与 `scripts/*sound*`（下称 [ASH-A]），以及 crates.io / docs.rs / GitHub / FFmpeg / CC / Freesound / Kenney / jsfxr 的 2026-12-17 在线核查（见 §10）。
> **编号约定**：沿用既有编号不重排——`RD-*`、`ART-T*`、`WX-*`、`CR-*`、`AT-*`、`EV-P*`、`D-ART-*`；**新增** `AUD-T01…AUD-T24`（可脚本化验收测试）、`AU-01…AU-20`（对蓝图 10/25 及相邻章的修改建议）、`Q-AU-01…Q-AU-10`（开放问题）、`D-AUD-01…D-AUD-12`（建议决策，主进程确认后写入 25 章/02 章）。
> **一句话**：用 **bevy_kira_audio 0.27.1（kira 0.12，关闭 Bevy 默认 `audio` feature）** 做四总线混音与动态音乐，用 **Fact/EventLog/Cue 事件驱动 + 参数化环境混合 + 24 声部优先级抢占** 把音频彻底隔离在视图层；素材以 **CC0/OGA-BY/CC-BY 4.0 白名单 + 原创合成/采样 + AI 仅草稿并登记** 获取，统一 48 kHz、-1 dBTP 与分级 LUFS 目标，三档包体 ≤24/56/112 MB，并用 `--audio-null` 事件流把覆盖率、并发与确定性变成 CI 红绿灯。

---

## 0. 定位、范围与不变量

### 0.1 做什么、不做什么

| 做（本方案 = 技术选型 + 规格书 + 清单 + 管线 + 验收书） | 不做（由其他章/其他文档负责） |
|---|---|
| Bevy 0.20.1 音频栈选型与 Cargo feature 约束；音频线程与模拟解耦；四总线/声部池/优先级/限频；音乐状态机与动态分层；资产格式/采样率/响度/预算；≥150 条 SFX 清单与 50 个特定生物音；程序化/事件驱动音频；许可/AI/credits；AUD-T 验收与 M0–M6 计划 | 模拟内核的 `Sound` 听觉传播算法（草案 05 §2.2 与 [R-CR]，本方案只共享 `SoundKind` 枚举与响度口径）；渲染/粒子实现（10 章 + `wb_render`）；UI 布局（11 章）；生物/天气/神力规则本身（20/21 章）；音频中间件商业授权（FMOD/Wwise 不采用，仅作概念参考） |

### 0.2 十二条不变量（R1/R4 必须原样吸收）

1. **模拟—音频彻底解耦**：音频只读视图快照、差量与事件流（`Fact`/`EventLog`/`Cue`/`fx_events`/界面输入）；**绝不写世界、绝不消耗模拟 RNG、绝不进入 `world_hash`/回放等式**。依据：草案 `00-总纲要.md:26`（“渲染、UI、音效、镜头、帧率永远不得改变模拟结果，也不得消耗模拟的随机数”）、`12-确定性存档与重放.md:55`（“显示/渲染/音频/相机/插值不…”）。
2. **事件驱动而非轮询**：一次性声音全部由事件/命令/界面输入触发；持续声只允许由**只读快照**（`weather_snapshot`、`hazard_snapshot`、相机视口）派生的混合权重驱动，禁止音频系统遍历模拟实体找声音。
3. **音频时钟用真实时间**：循环、淡入淡出、延迟一律用真实时间（`Time<Real>` / kira 时钟）；**不随模拟倍率变调或变速**；高倍率下靠限频、合并、截断（[X-RA] §7、[T19] S6）。
4. **四总线 + 主音量**：`ambience` / `effects` / `interface` / `music` 挂 `master`；默认值沿用 Ashfolk（master 0.8、ambience 0.7、effects 0.8、interface 0.6、music 0.5），增益映射 `gain = level²`（[ASH-A] `sound-engine.ts:16-34,88-90`）。
5. **24 个一次性声部硬上限**：优先级权重 `(priority+1) × heard_loudness` 抢占；每音效并发上限 + 冷却；同 20×20 格（80 m）桶内同 ID 合并（[T19]:523；[ASH-A] `voices.ts:14-33`）。
6. **首选 `bevy_kira_audio 0.27.1` + `kira 0.12.x`**，必须关闭 Bevy 默认 `audio` feature；备选内置 `bevy_audio`；不采用 `oddio`、不直接裸用 `cpal`；Web 原型用 WebAudio 参考实现（§1）。
7. **资产单一 48 kHz 标准**、统一响度与真峰值 ≤ **-1 dBTP**；音乐与长环境声**流式**，短音效常驻解码且受热集上限约束（§2）。
8. **许可白名单 = CC0 1.0 / OGA-BY 3.0+ / CC-BY 4.0**；CC-BY-SA、GPL、CC-BY-NC、自定义不明条款一律禁入主线；**商业游戏音频（WorldBox 及 Ashfolk 的 ElevenLabs 音频“all rights reserved”）只可听感参考，不得下载、截取、重采样、转写或作为 AI prompt**（§6；[ASH-A] `sounds/README.md:1-5`）。
9. **AI 生成音频仅作草稿/变体**：须人工剪辑/分层/EQ/重合成并登记 `ai_assisted`；主旋律、UI 核心、雷/龙/末日等“签名音”必须人工或纯合成原创；全项目 AI 直接产出音频占比 ≤30%（与美术 M-26 同口径）；发行时按 Steam/itch 披露（§6.4）。
10. **可访问性**：优先级 ≥3 或标记 `caption` 的声音必须带字幕与视觉提示；静音/无音频设备下，任何关键信息仍能从编年史、通知、图标与屏幕提示获得（§5.6）。
11. **资源与测试进 CI**：`audio_manifest.json`/`audio.lock.json` 与 `SoundId` 双向覆盖；缺失/孤儿/超响/削波/超并发/未登记许可 = 构建失败；`--audio-null` 输出可断言的事件 JSONL（§7）。
12. **音频是视图层可选模块**：无音频设备、无头基准（`wb_headless`）、CI 全部可无声运行；开/关音频的 `world_hash` 必须逐字节一致（AUD-T10）。

### 0.3 术语与两套“响度”的区分

| 术语 | 定义 | 备注 |
|---|---|---|
| 播放音频（Audio） | 本方案：**数据层** `wb_render::audio`（总线/声部池/事件映射/表，视图模块）+ **真后端** `wb_app::audio::KiraBackend`（bevy_kira_audio 解码播放），输出到声卡（R2 `fix-r2-d` 归属对齐，D-U05） | 不影响模拟、不入档、不进哈希 |
| 模拟听觉（`Sounds`/`SoundKind`/`loudness`） | 草案 05 §2.2：`commit` 阶段写 `Sounds` 队列，感知阶段做有界 Dijkstra；决定 AI“听到什么” | **模拟权威**，进存档/哈希；与播放音量无关 |
| `Fact`/`EventLog` | 模拟每 tick 提交的事实与编年史（草案 12 §阶段 8） | 音频唯一的世界事件来源 |
| `Cue` | 面向视图的派生提示（如 `Cue::Weather(kind)`、`Cue::Hazard`，[R-WX]:271,469） | 只读、不写模拟 |
| `fx_events`/`AnimEvent` | 视图差量里的表现事件（命中帧/音效帧，[X-RA] §5.6） | 装饰音效与动画关键帧对齐 |
| `AudioCue` | 本方案：`AudioDirector` 把 `Fact`/`Cue`/`fx_events`/UI 输入映射成的播放请求 | 由 `sfx_map.ron` 单一映射表生成 |
| 总线（bus）/ 声部（voice）/ 变体（variant）/ 分层（stem） | 混音分组 / 一个正在播放的一次性实例 / 同 ID 的多个录音文件 / 同一曲目的并行分轨 | — |
| LUFS / dBTP | EBU R128 / ITU-R BS.1770 综合响度 / 真峰值（FFmpeg `ebur128`、`loudnorm` 可测） | 目标见 §2.7 |

> **关键提醒**：草案 05 §2.2 的 `loudness` 是“传播步数预算（格）”，是整数且入档；本方案的 `volume`/`ref_distance_cells` 是视图浮点参数、不入档。两者共享 `SoundKind` 枚举（放 `wb_api`），但**必须两张表**，不得用播放参数反推 AI 听觉。

---

## 1. 技术选型

### 1.1 约束与既有决策

- **Bevy 0.20.1 仅作视图层**（D-03；草案 `02-技术栈与架构.md:46-47,119`），`wb_app` 负责“窗口、输入、UI、渲染装配、音频、线程桥”（草案 `02:84` CRATE-13）。音频模块归属 `wb_app::audio`（或 `wb_render` 内 `audio` 子模块，若主进程拆 crate 则以 02 章为准）。
- **Bevy 0.20.1 默认 feature 含 `audio`**：crates.io 实测 `default = ["2d","3d","ui","audio"]`，且 `audio = ["bevy_audio","vorbis"]`（即 `bevy_audio 0.20.1` + `rodio ^0.22` + lewton Vorbis）。启用 `bevy_kira_audio` 时**必须** `default-features = false` 并显式去掉 `audio`，否则与内置 rodio 版冲突（[X-RA]:20,418-419；`bevy_kira_audio` README 2026-12-17）。
- **无 unsafe 纪律**：自研代码 `#![forbid(unsafe_code)]`（草案 02:58）；第三方 crate（kira/cpal/symphonia）内部 unsafe 不算本项目代码。
- **版本锁定**：`Cargo.toml` 用 `=x.y.z` 精确锁，`Cargo.lock` 入库，升级走独立 PR 并重跑基准（草案 02:50）。草案 17 章把 `bevy_kira_audio` 标为“未核对”（`17-参考资料与学习清单.md:22`），本方案已完成在线核对。
- **Web 原型**：参考项目 `01-ashfolk` 的 WebAudio 引擎（[ASH-A] `sound-engine.ts` 515 行）已验证四总线、24 声部、声像/距离衰减、手势解锁与页面隐藏挂起，可作为浏览器原型的直接蓝本，但**其音频文件为 ElevenLabs 生成且版权保留，不可复用**（`sounds/README.md:1-5`）。

### 1.2 候选方案对比（2026-12-17 在线核查）

| 维度 | **bevy_kira_audio 0.27.1** | 内置 bevy_audio 0.20.1（rodio 0.22） | kira 0.12.6 直接使用 | oddio 0.7.4（+cpal） | cpal 0.18.2 自研引擎 | WebAudio（Web 原型） |
|---|---|---|---|---|---|---|
| 发布/维护（2026-12-17 核查） | 2026-10-13；477★；59.4 万下载；活跃 | Bevy 0.20.1（2026-10-28）；rodio 0.22.2（2026-03-05）；仓库 README 自述“正在重写核心引擎、文档不足”（2026-12-17 抓取） | 2026-10-28（0.12.6）；1085★；134 万下载；活跃 | **2023-10-15 后无新版本/提交**；167★ | 2026-08-16（0.18.2）；4059★；活跃 | 浏览器标准；Ashfolk 已验证 |
| 许可 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 | Apache-2.0 | W3C 标准 |
| 混音/总线 | ✅ 通道（channel）独立音量/暂停/停止/声像/速率；kira track 可挂效果 | ❌ 仅 `GlobalVolume` + 每实体音量；无总线 | ✅ 主轨 + 任意子轨 + 效果 + send 轨 | ⚠️ 需自建 mixer（`Signal` 可组合） | ❌ 全自研 | ✅ `GainNode` 总线（Ashfolk 4 总线） |
| 循环 | ✅ `.looped()` / `.loop_from(t)`（intro+loop） | ✅ `PlaybackSettings::LOOP` | ✅ 循环点/无缝 | ✅ 帧循环 | 自研 | ✅ `AudioBufferSourceNode.loop` + offset |
| 流式 | ✅ kira `StreamingSoundData`（长音乐/环境） | ⚠️ 依赖 rodio 解码器（`Decoder` 流式） | ✅ 同左 | ✅ `Signal` 流式 | 自研 | ✅ `MediaElementAudioSourceNode` / `fetch+decode` |
| 空间化 | ⚠️ **有限**：README 明言只按收发位置自动调音量与声像（2D 俯视足够） | ✅ `SpatialListener`/`SpatialAudioSink`/`SpatialScale`（3D） | ✅ spatial track（距离驱动效果参数） | ✅ 3D + 多普勒 + 传播延迟 | 自研 | ✅ `PannerNode`（inverse/equalpower，[ASH-A] `sound-engine.ts:120-131`） |
| 效果/补间 | ✅ `fade_in`/`fade_out`/`with_effect(FilterBuilder…)`/`with_panning`/`with_playback_rate`/`reverse`；效果可挂单音或通道 | ❌ 无补间/滤波（需换 Source 包装） | ✅ filter/reverb/delay/distortion/compressor/EQ + Tween | ⚠️ 自写 | 自研 | ✅ 原生节点（Ashfolk 用 `setTargetAtTime` 平滑） |
| 动态音乐 | ✅ 多通道 + 补间 + kira Clock 对齐 + 分层 stem 各占通道 | ⚠️ 只能同时播多实体再手调音量，无节拍对齐 | ✅ 时钟 + 轨道 + 补间（最灵活，但胶水自写） | ⚠️ | 自研 | ✅ GainNode 淡入淡出（Ashfolk 4 s 入/3 s 出） |
| 格式 | ogg/vorbis、flac、wav、mp3（feature 开关；默认仅 `ogg`+`spatial`） | vorbis、wav、flac、mp3、aac…（feature） | 同 bevy_kira_audio（symphonia 0.6） | 无解码器（自备） | 无解码器 | 浏览器支持的解码格式 |
| 采样率/延迟 | 跟随输出设备；cpal 0.18；不强制重采样；延迟“交互级” [待实测] | 跟随设备；rodio 0.22 | 同左 | 自管回调 | 最低层可控 | `AudioContext({latencyHint:"interactive"})` |
| 与 Bevy 集成 | ✅ AssetLoader/`AssetServer`/ECS 通道资源 | ✅ 原生 | ❌ 自写 Asset/System/资源 | ❌ 自写 | ❌ 自写 | 仅 Web |
| 性能/内存量级 | 每声部 f32 DSP；静态音整段解码入内存（需热集上限）；流式仅环形缓冲 | 轻量但功能少 | 同 bevy_kira_audio | 极轻 | 取决于自研 | 浏览器 GC 与解码内存不可控 [估算] |
| 结论 | **首选** | **备选（MVP/零依赖回退）** | 不直接采用（胶水重复） | **不采用**（停更 3 年） | **不采用**（重复造轮子） | Web 原型参考实现 |

**核查要点（均 2026-12-17）**：

- `bevy_kira_audio 0.27.1` 依赖 `bevy_* ^0.20`、`kira ^0.12.1`（`cpal` feature）；features：`default=["ogg","spatial"]`，可选 `flac`、`wav`、`mp3`、`settings_loader`（RON 音频设置）。README 的兼容表写 `Bevy 0.20 ↔ bevy_kira_audio 0.27`；支持 Web 构建；明确要求关闭 Bevy `audio` feature（crates.io API + README）。
- `kira 0.12.6`：`AudioManager`、`StaticSoundData`/`StreamingSoundData`、`track`（混音台/子轨/效果/send/空间轨）、`clock`（精确时钟，可 `SecondsPerTick`/`TicksPerMinute`）、`Tween`；默认 features 含 `cpal`、`cpal-realtime`、`mp3/ogg/vorbis/flac/wav/pcm`（docs.rs）。
- `bevy_audio 0.20.1`：`AudioPlayer`、`PlaybackSettings`、`AudioSink`、`SpatialListener`、`GlobalVolume`、`Pitch`（正弦源）；feature 含 `vorbis/wav/flac/mp3/aac/symphonia-*`（docs.rs + crates.io）。无通道混音、无补间、无时钟。
- `oddio 0.7.4`：README 主打“轻量、sans-I/O、实时、3D（多普勒+传播延迟）、`Signal` 可扩展自定义合成”，但 2023-10 后停更，且需要自己写 cpal 回调与解码（README + GitHub API）。
- `rodio` README（master，2026-12-17）自述正在重写核心音频引擎、当前“可用但文档不足”，这为内置 `bevy_audio` 路线增加升级不确定性。

### 1.3 推荐与 Cargo 配置

**首选**：`bevy_kira_audio = "=0.27.1"`（拉入 `kira 0.12.x`），关闭 Bevy `audio` feature：

```toml
# 示意；Bevy feature 集以 02 章最终锁定为准，硬约束是【不得包含 "audio"】
bevy = { version = "=0.20.1", default-features = false, features = [
  "2d", "ui", "bevy_asset", "bevy_winit", "bevy_render", "bevy_core_pipeline",
  "bevy_sprite", "bevy_text", "bevy_ui", "png", "x11", "wayland"
] }
bevy_kira_audio = { version = "=0.27.1", default-features = false, features = [
  "ogg", "flac", "wav", "spatial", "settings_loader"
] }
# 不使用 mp3；不启用 Bevy 的 "audio"/"vorbis"/"bevy_audio"
```

- `flac` 用于母带/高保真一次性音效与测试；`wav` 用于短音效；`ogg` 用于音乐与长循环；`spatial` 启用通道声像/距离；`settings_loader` 可选（把混音设置写 RON，与 `settings.ron` 统一）。
- **版本事实（AA-04/AA-05，R2 `fix-r2-d` 吸收）**：`bevy_kira_audio 0.27.1` 解析 `kira 0.12.6`、`cpal 0.18.2`；features `default=["ogg","spatial"]`；`settings_loader` 的 RON 字段在 0.27.0 由 `file` 改名 `asset`（若启用须按 0.27.1 写样例并加回归测试，或暂不启用、设置放 `settings.ron` 自读）；**kira 0.12.6 无 `opus` feature → OGG 容器一律 Vorbis，不使用 Ogg Opus 资产**（`AUD-T03` 增 `codec_name == "vorbis"` 断言）。
- **不引入** `bevy_audio`（feature 已关闭）；若未来 MVP 想减依赖，切回内置 `bevy_audio` 只需在 02 章改 feature（`audio`+`vorbis`+`wav`）并用 `AudioPlayer`/`PlaybackSettings` 重写 `AudioBackend` 实现（接口见 §1.4，切换成本 ≤1 人周 [估算]）。

**备选（MVP/回退）**：内置 `bevy_audio 0.20.1`，仅实现“BGM 循环 + 单次音效 + 全局音量”。放弃总线独立音量、补间、滤波与时钟；用 `AudioSink::set_volume` 手写淡入淡出。风险：rodio 正在重写、无通道级混音。

**不采用**：
- `oddio`：停更（2023-10），无 Bevy 集成，无解码器；仅保留其“`Signal` 可组合合成”的思路作为未来运行时合成参考。
- 直接使用 `kira`：`bevy_kira_audio` 已封装 `AssetLoader`、`AudioChannel`、实例控制与 ECS 资源；直接使用等于重写这些胶水。
- 直接用 `cpal` 自研引擎：解码（symphonia）、混音、补间、重采样、声像全部自研，违背“不重复造轮子”（SHARED_CONTEXT §3）。
- 商业中间件（FMOD/Wwise）：授权与包体成本不适合本项目；只参考其“bus/event/adaptive music”概念。
- Web 端：仅原型使用 WebAudio（[ASH-A] 蓝图），桌面正式构建不依赖浏览器音频。

### 1.4 音频线程与模拟解耦架构

```text
wb_sim 模拟线程（10 Hz tick，确定性）
  └─ Fact / EventLog / Cue / fx_events（每 tick 发布）
        │ 只读快照 + 差量（wb_app 视图线程，60 Hz）
        ▼
wb_app::snapshot ──► wb_render（精灵/粒子/光照）
        │
        └──► AudioDirector（Bevy Resource，Update 末/Last，真实时间）
               ├─ SfxMap（wb_data 加载 sfx_map.ron）── Fact/Cue/AnimEvent ──► AudioCue
               ├─ AmbienceMixer（weather_snapshot + hazard_snapshot + 相机视口，只读）
               ├─ MusicDirector（状态机 + 强度参数 + 分层 stem 增益）
               ├─ VoiceManager（≤24 一次性声部、优先级抢占、冷却、80 m 桶合并）
               └─ AudioBackend trait
                    ├─ KiraBackend（默认：kira AudioManager + cpal 音频线程）
                    ├─ NullBackend（测试/无头：记录 JSONL，不发声）
                    └─ WebBackend（浏览器原型：WebAudio 4 总线）
```

**硬规则**：

1. **单向数据流**：`AudioDirector` 只读视图快照/事件/相机与界面状态，不调用模拟 API、不发送 `Command`、不持有模拟引用。
2. **不在 tick 里播**：模拟线程零音频开销；音频只在视图线程的 `Update` 末或 `Last` 运行，使用 `Time<Real>`。
3. **有界命令队列**：每帧最多入队 256 条 `AudioCmd`（`Play`/`PlayLoop`/`SetLoopGain`/`StopLoop`/`Music`/`Stinger`）；队满时丢弃权重最低者并累计 `audio_dropped_total` 遥测。
4. **暂停/失焦/读档**：暂停时音乐与环境声继续、世界一次性声停止/静音、UI 音保留；窗口隐藏/失焦时主音量降到 0（或 kira 暂停），Web 端 `visibilitychange` 调用 `context.suspend()`（[ASH-A] `sound-engine.ts:202-209,500-514`）；读档/传送后清空待播队列、以 2 s 宽限重置音乐状态机。
5. **独立音频 RNG**：`AudioRng = hash(world_seed, SaltTag::Audio)`（视图侧，不入档、不触碰模拟 RNG）；用于变体抽取、音高/音量抖动、音乐轮换。NullBackend 在固定相机脚本下必须可复现同一事件流（AUD-T09）。
6. **两套响度不混用**：模拟 `SoundKind` 的 `loudness`（传播步数，整数，入档）与播放 `SoundDef` 的 `volume/ref_distance_cells`（浮点，不入档）分别维护；`SoundKind` 枚举放 `wb_api`，播放映射表放 `wb_data`。

### 1.5 并发、优先级、池化与限频

- **声部权重**：`weight = (priority + 1) × heard_loudness`；新声部权重严格大于当前最弱声部才抢占，否则丢弃；抢占用 40 ms 淡出（沿用 Ashfolk：`MAXIMUM_VOICES=24`、`STEAL_FADE_SECONDS=0.04`、`voices.ts:14-33`、`sound-engine.ts:6-8,381-426`）。
- **距离衰减**：`heard = volume × ref / (ref + rolloff × (max(d, ref) − ref))`，`rolloff = 1`（[ASH-A] `voices.ts:3-12`）；距离以“格”为单位（1 格 = 4 m，A-03），`ref_distance_cells` 由 `SoundDef` 声明（例：人类工作 5 格、战斗 6 格、中型兽 15 格、灾害 60–90 格、雷声 250 格）。`heard < 0.01` 不播（Ashfolk `QUIETEST_HEARD=0.01`）。
- **声像**：`pan = clamp((dx) / max(dist, 1), -1, 1)`（相机中心为听者）；bevy_kira_audio 通道 `.with_panning(pan)` 或 kira 空间轨；垂直方向不参与衰减（俯视 2D）。
- **每 ID 约束**：`max_concurrent`（1–4）、`cooldown_ms`（0–2000）、`pitch_spread`（effects 默认 ±0.05，即 `playback_rate ∈ [0.95,1.05]`；interface/music/loops 为 0）、`gain_jitter_db`（±1.5 dB）。
- **80 m 桶合并**：相机视口按 20×20 格（80 m）分桶；同一帧同 ID 同桶的多个事件合并为 1 个声部并 +1…+3 dB；每桶每 100 ms 至多 2 个同 ID 声部（[T19]:523）。
- **全局限频**：effects 总线令牌桶：1× 时 12 个/s，随模拟倍率亚线性提升到 ≥10× 时 24 个/s；UI 音与 priority 5 豁免；超过时按权重丢弃并计数。
- **声部预算**：一次性声部 ≤24（其中 interface 预留 ≤4，effects ≤20）；环境循环 ≤6 路同时激活（典型 3–5 路）；音乐流 ≤6 路（当前曲目 stems ≤4 + 淡出旧曲 1 + stinger 1）。kira 总活动流 ≤36。
- **池化与预加载**：
  - 启动：加载 UI 全集 + 主菜单曲 + 当前世界基础环境层（≤2 MB 解码）。
  - 按需：进入某群系/天气时加载对应环境循环；首次出现某 `SoundId` 时解码并缓存；环境层静默 30 s 后释放（Ashfolk `RELEASE_SECONDS=30`、`STOP_FADE_SECONDS=1.5`、`LEVEL_SMOOTHING_SECONDS=2.5`，`ambience.ts:13-21,141-190`）。
  - 热集：effects 解码缓存 LRU ≤260 个文件（约 ≤32 MiB，medium 档）；超出按最近最少使用逐出；战斗中/灾害中的高优先级音不逐出。
  - 变体不重复：≥3 变体时避免与上一次相同；2 变体时 25% 概率重复（Ashfolk `sound-variations.ts:3-35`）。

### 1.6 采样率、延迟与格式策略

- **资产标准 48 kHz**：所有入库音频统一离线重采样到 48 kHz（Ashfolk 的编码管线即 `aresample=48000`，`scripts/encode-sounds.ts:33`）；桌面输出由 kira/cpal 打开默认设备，若设备采样率非 48 kHz 由 kira 重采样；**不在运行时对资产逐个重采样**。
- **延迟**：目标交互级（10–30 ms 感知可接受，[待实测]）；不追求专业音频级超低延迟；kira 默认 cpal 后端，`cpal-realtime` 在 kira 默认 feature 中启用。
- **格式矩阵**：音乐/环境循环/长音效 = **OGG 容器一律 Vorbis**（kira 0.12.6 无 opus；Vorbis q4/q5/q6 对照：q4≈64 kbps、q5≈80 kbps、q6≈96 kbps；高保真档 q6，低档 q4）；短音效（<1.5 s）= WAV PCM 16-bit 单声道（签名音可用 24-bit）；FLAC 仅作 `assets/audio/src/` 母带与测试；MP3 不启用。编码参数见 §2。
- **声道**：世界定位音效一律**单声道**（由引擎做声像/衰减，Ashfolk 编码时即 `pan=mono|c0=0.5*c0+0.5*c1`，`encode-sounds.ts:39-40`）；UI、音乐、环境床为立体声；点源环境（瀑布、篝火）用单声道。

### 1.7 风险与缓解

| 风险 | 证据/触发条件 | 缓解 |
|---|---|---|
| 忘记关闭 Bevy `audio` feature 导致编译/运行时冲突 | `bevy_kira_audio` README 明示；Bevy 0.20.1 默认含 `audio` | CI 检查 `cargo tree -e features` 无 `bevy_audio`/`rodio`；02 章 feature 清单写明 |
| 静态音效全量解码导致内存膨胀 | kira `StaticSoundData` 为 f32 PCM：48 kHz 单声道 = 192 KB/s | 热集 LRU ≤260 文件；长音/环境/音乐一律流式；AUD-T12 内存断言 |
| rodio/bevy_audio 重写导致 API 漂移 | rodio README（2026-12-17）自述核心重写 | 只用首选 kira 栈；`AudioBackend` 隔离，切回备选成本可控 |
| 高倍率下“机关枪”叠音 | 100× 时 1 现实秒 = 1000 tick | 事件合并 + 令牌桶 + 每 ID 冷却；音频时钟真实时间（不随倍率变调） |
| 浏览器自动播放限制 | 无用户手势时 `AudioContext` 挂起 | 首个 `pointerdown/keydown/touchend` 解锁；`visibilitychange` 挂起（[ASH-A] `sound-engine.ts:15,189-214,482-514`） |
| 音频 RNG 误用模拟 RNG 破坏回放 | 任何 `sim_rng` 调用都会改变世界 | 类型隔离：`AudioRng` 独立；AUD-T10 开/关音频 `world_hash` 对比 |
| 响度失控/削波 | 多声部叠加 + 未归一素材 | 资产级 LUFS/峰值闸门 + 主总线 compressor（kira compressor 效果）兜底 |
| 许可/AI 合规 | 外部采样与 AI 生成音频 | 白名单 + 五步核查 + `SOURCES.csv`/`CREDITS.csv` + AI 登记 + CI 闸门（§6） |

---

## 2. 音频资产规格与资源预算

### 2.1 目录结构与数据文件

沿用 [ART-P] §6.1 的分层原则（源/数据/构建/产物分离，禁止手改生成物，二进制入 Git LFS）：

```text
assets/audio/
├─ src/                                  # 母带（.wav/.flac，Git LFS，不入包）
├─ music/<track_id>/full.ogg             # 单混音版（入包）
├─ music/<track_id>/stems/<stem>.ogg     # 分层分轨（入包，仅分层曲目）
├─ sfx/<category>/<sound_id>_<n>.wav|ogg # 短音效 WAV，长音效/循环 OGG
├─ ambience/<layer>_<n>.ogg              # 环境循环（立体声/单声道点源）
├─ data/
│  ├─ sound_defs.ron                     # 手写：SoundDef 定义（bus/priority/ref_distance/变体/冷却…）
│  ├─ sfx_map.ron                        # 手写：Fact/Cue/PowerOp/AnimEvent → SoundId 映射
│  ├─ music_states.ron                   # 手写：音乐状态机、曲目、分层、阈值
│  ├─ ambience_map.ron                   # 手写：环境层与混合权重参数
│  ├─ audio_manifest.json                # 生成：文件清单/哈希/时长/格式/响度
│  └─ audio.lock.json                    # 生成：每个 SoundId → (files, sha256, lufs, peak, ai_assisted…)
├─ licenses/
│  ├─ SOURCES.csv                        # 外部素材登记（同 [ART-P] 字段）
│  ├─ LICENSES/<source_id>/              # 许可原文快照
│  └─ THIRD_PARTY_NOTICES.txt            # 发版生成
└─ CREDITS.csv                           # 生成：author, license, url, modified, attribution_text

tools/audio/
├─ check_audio                           # Rust 或 Python：清单/格式/响度/循环缝/许可/AI 检查
├─ synth_sfx                             # 自研参数化合成器（Rust bin 或 Python+numpy）：生成确定性 WAV
├─ encode_audio.sh                       # ffmpeg/ffprobe 批量归一、重采样、编码、测 LUFS
└─ make_audio                            # 总入口：validate → build → manifest/lock → report
```

- **单一映射表**：`sfx_map.ron` 是“事件 → 声音”的唯一来源，由 `wb_data::validate()` 校验（同 `anim_map.ron` 纳入校验的做法，[X-RA] RD-08）；`sound_defs.ron` 中每个 `SoundId` 必须有文件、必须被至少一条映射或音乐/环境表引用，否则失败。
- **数据 schema 示例**：

```ron
// assets/audio/data/sound_defs.ron（节选）
SoundDef(
  id: "pwr_meteor_impact", bus: Effects,
  files: ["sfx/powers/pwr_meteor_impact_1.wav", "sfx/powers/pwr_meteor_impact_2.wav", "sfx/powers/pwr_meteor_impact_3.wav"],
  priority: 5, max_concurrent: 2, cooldown_ms: 120, ref_distance_cells: 75,
  volume: 1.0, pitch_spread: 0.05, gain_jitter_db: 1.5,
  looped: false, stream: false, caption: Some("陨石撞击"),
  production: Sample, ai_assisted: false, source_id: Some("orig_2026_meteor"),
)
```

### 2.2 音乐规格

| 项 | 规格 | 依据/备注 |
|---|---|---|
| 格式 | 入包 OGG Vorbis（high q6 ≈96 kbps、medium q5 ≈80 kbps、low q4 ≈64 kbps）；母带 FLAC 48 kHz/24-bit 存 `src/` | 流式解码（kira `StreamingSoundData`）；[ASH-A] 用 libopus 64k 音乐、48k 音效，我们选 Vorbis 以对齐 kira 默认 `ogg` feature |
| 采样率/声道 | 48 kHz、立体声 | 全项目统一 48 kHz（§1.6） |
| 时长 | 单曲 1:50–3:00；stinger 6–15 s；分层曲目各 stem 等长 | 循环曲以 2:00–3:00 避免听感疲劳 |
| 循环方式 | ① 整曲无缝循环（首尾零交叉、样本级对齐）；② intro + loop（`loop_from(t)`，intro 4–12 s）；③ 状态歌单轮换 + 20–40 s 休止（和平状态） | ②用 bevy_kira_audio `.loop_from(t)`；③参考 Ashfolk 休止 45–120 s（`music-player.ts:5-12`） |
| 分层（stems） | 仅分层曲目提供：base（必播）+ 2–3 个附加 stem；所有 stem **同 BPM、同调、同长度、样本对齐**（总采样数一致，差 0 样本） | 通过 kira Clock 对齐；运行期只调各 stem 增益（`set_volume` 补间） |
| 响度 | 完整混音：**-18 LUFS-I**（±1 LU），真峰值 ≤ **-1 dBTP**；各 stem 单独预母带使“全开叠加 = 完整混音目标”，单 stem 峰值 ≤ -6 dBFS | 参考 Ashfolk 音乐 -20 LUFS-I、峰值上限 -1 dBFS（`scripts/sound-leveling.ts:10-29`）；本作整体电平略高 2 LU，[设计] 可调 |
| 动态范围 | LRA ≤ 12 LU（避免游戏内音量跳变）；无静音段 >2 s（循环点除外） | [设计] |
| 过渡 | 状态切换交叉淡化 3–5 s；stinger 压低音乐 -6 dB（ducking）并在 stinger 结束后恢复 | 参考 Ashfolk 淡入 4 s/淡出 3 s（`music-player.ts:9-10`） |

### 2.3 音效（SFX）规格

| 类别 | 时长范围 | 格式 | 声道 | 变体数 | 随机音高 | 响度/峰值目标 |
|---|---|---|---|---|---|---|
| UI 音 | 15–350 ms；横幅/成就 0.5–1.2 s | WAV 16-bit（长 UI 可 OGG） | 立体声 | 1–3 | 0（保持品牌一致） | 最响 400 ms 瞬态 ≤ **-27 LUFS**；峰值 ≤ -1 dBTP |
| 短音效（命中/脚步/工作/叫声/一次性神力） | 60 ms–1.5 s | WAV PCM 16-bit（签名音 24-bit） | 单声道 | 2–4 | ±5%（±0.05） | 最响 400 ms 瞬态 ≤ **-22 LUFS**；峰值 ≤ -1 dBTP |
| 长音效（地震/海啸/火山/陨石/末日/雷声尾） | 1.5–6 s | OGG Vorbis q6（或 24-bit WAV） | 单声道 | 1–3 | ±3% | 最响 400 ms 瞬态 ≤ **-18 LUFS**；峰值 ≤ -1 dBTP |
| 循环音效（火/熔岩/龙卷风/洪水/虫群/雷暴底噪） | 4–20 s 无缝循环 | OGG Vorbis q5–q6 | 单声道（点源）或立体声（区域） | 1–2 | 0 | 综合 ≤ **-26 LUFS-I**；峰值 ≤ -1 dBTP |
| 环境循环（风/雨/林鸟/虫鸣/海浪/溪流） | 15–40 s 无缝循环 | OGG Vorbis q5 | 立体声（床）或单声道（瀑布/篝火点源） | 1–2 | 0 | 综合 ≤ **-28 LUFS-I**；峰值 ≤ -1 dBTP |

- **响度口径**：一次性音效取“最响 400 ms 瞬态（Momentary max）”而非整段综合（沿用 Ashfolk `sound-leveling.ts`：`effects=-24, interface=-27, effectLoops=-27, ambience=-26, music=-20`，峰值上限 -1 dBFS，4 轮压缩收敛到 0.1 dB；`encode-sounds.ts:25,47-52`）。本方案整体比 Ashfolk 提高约 2 LU（[设计]），最终以试听校准为准。
- **母带处理**：一次性音效首尾做 30 ms 淡入、尾部去静音（`silenceremove` + `afade=t=in:d=0.03`，`encode-sounds.ts:47-52`）；循环音**不做**首尾淡化，改用首尾交叉拼接并做循环缝检查（AUD-T05）。
- **变体与去重**：同 ID 各变体 sha256 必须不同；变体间响度差 ≤1.5 LU；变体数按清单“变体”列执行（M1 可先 1–2 个占位，M3 补齐）。

### 2.4 环境声与 UI 音补充规格

- **环境床**：立体声，15–40 s 无缝循环；按 [ASH-A] `ambience-levels.ts` 的 15 层映射压缩为本作 16 层（§5.2）；每层 1–2 变体；循环点随机偏移（`loop` 时 `offsetSeconds = rand × duration`，`sound-engine.ts:329-333`）避免多路同相位。
- **点源环境**：瀑布/篝火/市场/洞穴滴水等单声道循环，按世界位置衰减（ref 5–30 格），由 `fx_events`/快照中的地物位置生成，最多 4 路同时。
- **UI 音**：短促、无混响尾巴（<350 ms）、音量低（-27 LUFS），避免高频疲劳；同一交互 100 ms 内只响一次。
- **无语音（v1）**：不做旁白/TTS 配音；文明与神话的“声音叙事”用号角、钟声、圣咏短句与字幕承担（§5.6）。若未来加 LLM 配音，须另行登记 AI 与许可（Q-AU-06）。

### 2.5 资源预算（三档）

假设（[估算]，±30%）：音乐 96/80/64 kbps 对应 ≈0.72/0.60/0.48 MB/min；WAV 48 kHz/16-bit 单声道 = 96 KB/s；环境立体声 OGG ≈0.36 MB/30 s（96 kbps）。

| 档位 | 音乐（曲目/分层） | 音效（条目/文件） | 环境循环 | 入包总大小目标 | 运行时音频内存目标（解码+流缓冲+DSP） |
|---|---|---|---|---|---|
| **low** | 8 首、无 stems（≈18 min）≈ 8.5 MB | 110 条 × 1.5 变体 ≈ 165 文件 ≈ 8 MB | 9 层 × 20 s ≈ 1.5 MB | **≤ 24 MB**（估算 ≈18 MB） | **≤ 32 MiB**（SFX 热集 ≤16 MiB） |
| **medium** | 12 首 + 3 首分层（额外 2 stems/首）≈ 41 min ≈ 25 MB | 150 条 × 2.2 变体 ≈ 330 文件 ≈ 17 MB | 14 层 × 25 s ≈ 4.2 MB | **≤ 56 MB**（估算 ≈47 MB） | **≤ 56 MiB**（SFX 热集 ≤32 MiB） |
| **high** | 16 首 + 6 首分层（额外 3 stems/首）≈ 82 min ≈ 59 MB | 190 条 × 3 变体 ≈ 570 文件 ≈ 30 MB | 18 层 × 30 s ≈ 6.5 MB | **≤ 112 MB**（估算 ≈96 MB） | **≤ 88 MiB**（SFX 热集 ≤48 MiB） |

- **解码内存公式**：`bytes = 时长(s) × 采样率 × 声道数 × 4`（f32）。48 kHz 单声道 1 s = 192 KB；若 570 个文件全量常驻 ≈ 60 MiB，因此**必须**热集 LRU + 长音流式；音乐/环境流式环形缓冲按每路 1–2 s 估算（立体声 48 kHz f32 ≈ 384 KB/s → 2 s ≈ 0.77 MiB/路），≤12 路 ≈ 9 MiB。
- **对照**：Ashfolk 129 个 webm 共 18 MB（`repos/01-ashfolk/src/audio/sounds/`，2026-12-17 统计），说明 20 MB 级低档完全可行。
- **降级顺序**（预算不足从后往前砍）：① 减少分层曲目（6→3→0）；② 降低 OGG 码率（q6→q5→q4）；③ 变体 3→2→1；④ 减少环境层（18→14→9）；⑤ 削减非必需曲目（喜剧/悲歌/夜曲可并入同曲变体）。
- **预算定位**：音频不计入模拟 tick 预算（[EV-P] §3.1 的三档内存上限为 ≤192 MiB / ≤512 MiB / ≤1 GiB）；音频是视图层新增占用，需在 13 章内存表新增“音频（解码+流缓冲）”分项（AU-09）。

### 2.6 命名与 ID 规则

- `SoundId`：小写蛇形，前缀表类别：`ui_*`、`pwr_*`、`cr_*`（通用 `cr_small_call` 等；特定 `cr_<species_id>`）、`hum_*`、`civ_*`、`wx_*`、`amb_*`、`mus_*`、`stg_*`。
- 文件名：`<sound_id>_<n>.wav|ogg`，`n` 从 1 起；曲目目录 `music/<track_id>/full.ogg` 与 `stems/<stem>.ogg`；stem 名：`base`、`lead`、`perc`、`choir`、`brass`、`strings`、`drums`、`pad`、`bells`、`tension`（按曲目声明）。
- 禁止在 ID 中写临时/作者/日期；元数据（作者、来源、许可、AI）只进 manifest/lock/CSV。

---
## 3. 音乐设计

### 3.1 状态机与情绪映射

音乐由 `MusicDirector` 根据只读快照推导出的**音乐状态**驱动（不读模拟内部状态；输入仅：`Chronicle`/`Fact` 摘要、`hazard_snapshot`、`weather_snapshot`、战争/聚落/人口/信仰的视图统计量）。状态按优先级仲裁，带**最短停留（dwell）**与**滞回**，避免边界抖动：

| 状态 | 进入条件（视图统计） | 优先级 | 最短停留 | 退出/回退 | 曲目池（见 §3.3） |
|---|---|---:|---:|---|---|
| **Menu** | 主菜单/暂停菜单打开（界面显式覆盖） | 200 | 0 | 关闭菜单后回到上一状态 | `mus_menu_overture` |
| **Endgame** | `DoomRun` 活跃（Running）或 `Fact::DoomEnded` 后/文明崩溃 | 100 | 永久（直到新世界/读档） | 不自动退出 | Doom 中：`mus_endgame_eclipse`；结束后：`mus_endgame_ashes` |
| **Cataclysm** | 活跃 `Hazard` ≥1 或灾害 `Warning`，或灾害死亡/损失超阈值 | 80 | 20 s | 灾害清零且 30 s 无新灾害 → 回落 | `mus_cataclysm_omen`（hazard_i<0.5）/ `mus_cataclysm_ruin`（≥0.5） |
| **Genesis** | 新世界首次进入后的前 60–120 s（或 tick < 1200） | 70 | 60 s（一次性） | 播完/超时 → Peace（不重复触发） | `mus_genesis_awakening` |
| **War** | `WarDeclared` 未 `PeaceSigned`，且双方均有活跃军队/近期战斗 | 60 | 20 s | 和约或 60 s 无战斗 → 回落 | `mus_war_march`（war_i<0.5）/ `mus_war_siege`（≥0.5） |
| **Myth** | 神话生物（LOD3）现身、神迹/召唤、信仰高涨（临时事件态） | 50 | 25 s（临时） | 25–45 s 后回到先前状态 | `mus_myth_dragon` / `mus_myth_sanctum` |
| **Sorrow** | 饥荒/瘟疫/亡国/人口骤降（非末日） | 40 | 45 s | 指标恢复 60 s → 回落 | `mus_sorrow_famine` |
| **Whimsy**（可选，默认关） | 玩家连续使用娱乐性神力且无战事/灾害 | 25 | 30 s | 30 s 无神力 → 回落 | `mus_arcade_whimsy` |
| **Peace** | 以上均不满足（默认态） | 20 | 45 s | 被更高优先级抢占 | 昼夜/聚落轮换：`mus_peace_dawn` / `mus_peace_hearth` / `mus_peace_night` |

- **状态优先级只决定“谁覆盖谁”**：高优先级进入时交叉淡化 3–5 s；高优先级退出后回到“仍在有效条件内的最高优先级”，否则回 Peace。
- **子曲切换**：同状态内子曲变化（如 Peace 从 dawn→hearth）用 2.5–4 s 交叉淡化；Peace 歌单两曲之间允许 20–40 s 休止（Ashfolk 休止 45–120 s、首曲延迟 8 s、淡入 4 s、淡出 3 s，`music-player.ts:5-12,60-118`）；War/Cataclysm/Endgame 不设休止。
- **不打断**：任何曲目至少播放 45 s 才允许因状态切换被淡出（stinger 与 Menu 除外）；读档后以 2 s 宽限重新判定状态，不立刻硬切。

### 3.2 强度参数与动态分层（stems）

**强度参数**（全部为视图侧 `f32 ∈ [0,1]`，由快照统计量线性/饱和映射；阈值写 `music_states.ron`，[设计] 可调）：

```text
war_i     = clamp(0.6 * engaged_armies_norm + 0.4 * battles_recent_norm, 0, 1)
hazard_i  = clamp(0.5 * hazard_strength_norm + 0.3 * hazard_deaths_norm + 0.2 * weather_severity, 0, 1)
myth_i    = clamp(0.6 * myth_creatures_norm + 0.4 * faith_norm, 0, 1)
sorrow_i  = clamp(max(famine_norm, plague_norm, pop_drop_norm), 0, 1)
peace_i   = 1 - max(war_i, hazard_i, sorrow_i)
```

**分层方式（vertical layering，纵向叠加）**：

- 每条分层曲目有 1 个 `base` stem（常播）与 2–3 个附加 stem；所有 stem **同 BPM、同调、同长度、样本对齐**，由 kira `Clock`（`TicksPerMinute` 或 `SecondsPerTick`）统一对齐；`AudioDirector` 只对附加 stem 做增益补间（`set_volume(gain, Tween)`，平滑 1.5–3 s）。
- 每 stem 声明开启区间 `[lo, hi]`：`gain_s = base_floor + (1 - base_floor) * smoothstep(lo, hi, intensity)`；`intensity` 低于 `lo` 时 `gain_s = 0`（保留时钟同步但静音，避免重启错拍）。
- 推荐阈值（写入 `music_states.ron`，[设计]）：`perc` 0.25–0.55、`lead` 0.40–0.70、`brass`/`drums` 0.50–0.80、`choir` 0.60–0.90、`bells` 0.55–0.85；`base_floor = 0`。
- **横向重排（horizontal resequencing）**：仅用于 Peace 歌单与 stinger 触发；不做小节级跳转，降低实现复杂度。
- **Ducking**：播放 stinger 或 priority 5 的一次性音（雷击、龙吼、末日号角）时，音乐总线在 150 ms 内压低 -6 dB，3 s 内恢复（kira 通道音量补间或 kira compressor/volume 效果）。
- **示例（`music_states.ron` 节选）**：

```ron
MusicState(
  id: "war", priority: 60, min_dwell_s: 20, cooldown_s: 30, crossfade_s: 4.0,
  sub: [
    SubTrack(id: "march", when: "war_i < 0.5", track: "mus_war_march", intensity: "war_i"),
    SubTrack(id: "siege", when: "war_i >= 0.5", track: "mus_war_siege", intensity: "war_i"),
  ],
)
MusicTrack(
  id: "mus_war_march", bpm: 120, key: "E minor", length_samples: 6_220_800,  // 2:10 @ 48 kHz，全部 stem 等长
  loop: LoopFrom(0.0), stems: [
    Stem(id: "base",  file: "music/mus_war_march/stems/base.ogg",  always: true),
    Stem(id: "drums", file: "music/mus_war_march/stems/drums.ogg", lo: 0.25, hi: 0.55),
    Stem(id: "brass", file: "music/mus_war_march/stems/brass.ogg", lo: 0.50, hi: 0.80),
    Stem(id: "choir", file: "music/mus_war_march/stems/choir.ogg", lo: 0.60, hi: 0.90),
  ],
)
```

- **音乐 RNG**：曲目轮换、休止时长用 `AudioRng`（§1.4），不触碰模拟 RNG；同一快照序列在 NullBackend 下可复现（AUD-T09/AUD-T16）。

### 3.3 曲目清单（16 首 + 10 条 stinger）

> “参考风格”只描述类型、配器与情绪，**不抄旋律、不模仿具体商业作品片段**；所有曲目原创或使用白名单素材（§6）。制作方式：合成 = 自研/DAW 合成器；采样 = 白名单采样库/原创录制；二者可混合。工时为 [估算]。

| # | track_id | 用途/状态 | 情绪与配器 | BPM / 调式 | 时长 | 循环方式 | 动态层（stems） | 参考风格（类型） | 制作方式 |
|---:|---|---|---|---|---|---|---|---|---|
| 1 | `mus_menu_overture` | Menu 主菜单 | 庄重、神秘、期待；竖琴+低弦+女声哼鸣+远钟 | 72 / D Dorian | 2:40 | 整曲无缝循环 | base + choir（2） | 凯尔特奇幻序曲 | 采样+合成 |
| 2 | `mus_genesis_awakening` | Genesis 创世/新世界 | 空灵、初生、渐强；合成垫+木琴+合唱+上升音簇 | 80 / C Lydian | 2:20 | intro 8 s + loop | pad + pulse + choir（3） | 环境音乐/新纪元 | 合成 |
| 3 | `mus_peace_dawn` | Peace·黎明/白天（聚落少） | 温暖、田园、开阔；木吉他+竖琴+长笛+轻手鼓 | 96 / G Major | 2:30 | 整曲循环 | base + lead + perc（3） | 田园民谣 | 采样+合成 |
| 4 | `mus_peace_hearth` | Peace·聚落繁荣（城镇多） | 热闹、烟火气；手风琴+提琴+铃鼓+口哨 | 108 / D Major | 2:45 | 整曲循环 | base + lead + perc + whistle（4） | 酒馆舞曲 | 采样 |
| 5 | `mus_peace_night` | Peace·夜晚/安宁 | 静谧、摇篮；钢琴+八音盒+弦乐垫 | 66 / A Minor | 2:20 | 整曲循环 | piano + pad（2） | 夜曲/八音盒 | 合成 |
| 6 | `mus_war_march` | War·行军/备战（war_i<0.5） | 紧张、坚定；战鼓+低铜管+弦乐固定音型 | 120 / E Minor | 2:10 | 整曲循环 | base + drums + brass + strings（4） | 史诗战鼓 | 合成+采样 |
| 7 | `mus_war_siege` | War·围攻/大战（war_i≥0.5） | 激烈、压迫；太鼓+合唱+失真铜管+快速弦乐 | 144 / F Minor | 2:30 | 整曲循环 | base + drums + brass + choir（4） | 史诗战斗合唱 | 合成+采样 |
| 8 | `mus_cataclysm_omen` | Cataclysm·预兆（hazard_i<0.5） | 不安、悬疑；低音持续音+心跳鼓+不协和弦乐 | 60 / C Phrygian | 2:00 | 整曲循环 | drone + tension（2） | 悬疑惊悚 | 合成 |
| 9 | `mus_cataclysm_ruin` | Cataclysm·毁灭（hazard_i≥0.5） | 混乱、悲壮；定音鼓+失谐铜管+合唱+噪声扫频 | 132 / C Phrygian | 2:40 | 整曲循环 | base + drums + brass + choir（4） | 灾难电影配乐 | 合成 |
| 10 | `mus_myth_sanctum` | Myth·圣所/神迹/祝福 | 神圣、空灵；管风琴+唱诗班+钟+竖琴 | 76 / F Major | 2:50 | 整曲循环 | organ + choir + bells（3） | 宗教合唱/圣咏 | 采样+合成 |
| 11 | `mus_myth_dragon` | Myth·巨龙/神话生物登场 | 威严、危险；号角+低音鼓+类龙吟合成音+合唱 | 100 / D Minor | 2:20 | 整曲循环 | base + horns + choir（3） | 神话史诗 | 合成+采样 |
| 12 | `mus_endgame_eclipse` | Endgame·日蚀（末日进行中） | 宏大、宿命；全合唱+管弦+钟声+渐强 | 90 / B Minor | 3:00 | intro 10 s + loop | pad + choir + brass + drums（4） | 终局交响合唱 | 合成+采样 |
| 13 | `mus_endgame_ashes` | Endgame·余烬（末日结束/文明残存） | 哀伤、释然；大提琴独奏+钢琴+稀疏钟声 | 58 / A Minor | 2:30 | 整曲循环 | cello + piano（2） | 挽歌 | 采样+合成 |
| 14 | `mus_era_triumph` | 纪元更替/文明胜利/伟业落成（一次性 + 循环尾） | 昂扬、荣耀；铜管号角+定音鼓+合唱 | 112 / C Major | 0:45 + 循环尾 | intro + loop | base + brass（2） | 庆典号角 | 采样+合成 |
| 15 | `mus_sorrow_famine` | Sorrow·饥荒/瘟疫/亡国 | 低沉、压抑；大提琴/二胡+低音鼓+风声 | 64 / D Minor | 2:10 | 整曲循环 | base + lead（2） | 东方/凯尔特挽歌 | 采样+合成 |
| 16 | `mus_arcade_whimsy`（可选） | Whimsy·沙盒娱乐（默认关闭） | 俏皮、轻快；拨弦+马林巴+口哨 | 118 / G Major | 1:50 | 整曲循环 | base + lead（2） | 轻松喜剧 | 合成 |

**Stinger（短曲，不循环，走 `music` 总线，触发时 ducking -6 dB）**：

| # | stinger_id | 触发 | 时长 | 说明 |
|---:|---|---|---|---|
| S1 | `stg_world_born` | 新世界生成完成（Genesis 首帧） | 6–8 s | 与 `mus_genesis_awakening` 同调，可叠在其 intro 上 |
| S2 | `stg_war_declared` | `ChronicleEntry(WarDeclared)` | 6–9 s | 号角 + 战鼓短句 |
| S3 | `stg_peace_signed` | `PeaceSigned` | 5–7 s | 号角+钟，温暖收束 |
| S4 | `stg_disaster_warning` | `HazardPhase::Warning`（地震/海啸/火山/陨石/龙卷风） | 3–5 s | 低沉警报号角；同时触发字幕与屏幕边缘提示 |
| S5 | `stg_doom_start` | `Fact::DoomStarted` | 8–12 s | 全合唱+钟+低频冲击 |
| S6 | `stg_doom_end` | `Fact::DoomEnded` | 8–12 s | 余烬长音+单声钟 |
| S7 | `stg_victory` | 战争胜利/伟业落成（`WonderBuilt`/`CityFallen` 胜方） | 6–8 s | 与 `mus_era_triumph` 共用素材 |
| S8 | `stg_defeat` | 城市陷落/亡国（败方） | 6–8 s | 下行铜管+丧钟 |
| S9 | `stg_era_up` | `TechDiscovered`/纪元晋升（`ChronKind`） | 4–6 s | 明亮上行琶音 |
| S10 | `stg_myth_summon` | `Fact::MythSummoned`/神话生物现身 | 6–9 s | 号角+合唱+低吼 |

> **制作优先级**：M1 先做 `mus_menu_overture`、`mus_peace_dawn`、`mus_genesis_awakening`（3 首）与 `stg_world_born`；M2 加 `mus_war_march`、`mus_cataclysm_omen`、`mus_peace_night`；M3 加分层 stems（War/Peace/Cataclysm）与 4 首；M4 补齐 16 首与 10 条 stinger（§8）。

### 3.4 与 Ashfolk 的对照（学什么、不照抄什么）

| 学 | 不照抄 |
|---|---|
| 四总线 + 音乐独立通道 + 3–4 s 淡入淡出 + 休止间隔 + 页面隐藏挂起（`sound-engine.ts:92-118,216-234`；`music-player.ts:60-118`） | Ashfolk 只有 day/dusk/night 三种情绪与“播完→休止→下一首”的简单歌单（`music-player.ts:14-31`），没有状态优先级、强度分层与 stinger；本作按 §3.1–§3.2 扩展 |
| 音频文件管线：48 kHz 重采样、mono 化、响度归一、ffmpeg 4 轮收敛（`scripts/sound-leveling.ts`、`encode-sounds.ts`） | Ashfolk 音频为 ElevenLabs 生成且“all rights reserved, please don't reuse”（`sounds/README.md:1-5`）；本作一律原创/白名单/合成，AI 仅草稿并登记 |
| 距离衰减与声部权重公式（`voices.ts`） | Ashfolk 用 WebAudio `PannerNode` 3D inverse 模型与米制距离；本作是 2D 俯视、格制距离，用 pan+衰减即可 |

---

## 4. SFX 清单（共 238 条：A–H 八类）

> **列说明**：**优先级** 0–5（0 装饰/环境、1 常驻小音、2 常规反馈、3 重要事件、4 重大事件、5 关键/全局）；**并发** = 该 ID 同时最多声部数（全局一次性声部硬上限 24，见 §1.5）；**时长** 为量级；**变体** = 录音文件数；**制作** = 合成 / 采样 / 程序化（§5 定义；可混合时写“合成+采样”）。触发事件列括号内为来源（`PowerOp::*` 见 [R-WX] §4.2；`HazardKind` 见 [R-WX] §3.1；`WeatherKind` 见 [R-WX] §2.2；`ChronKind` 见 [R-HC] §4.8；`Fact::*` 见 [R-WX] §3/§5；生物见 [R-CR] §6.3）。**占位名说明**：`Fact::PersonBorn/PersonHurt/PersonDied`、`Fact::BuildingCompleted/BuildingDamaged/BuildingDestroyed` 等为事件语义占位名，R1 定稿时以 12 章 `Fact` 枚举为准，`sfx_map.ron` 与枚举同步改名；已见于研究稿的 `Fact::PowerUsed/PowerRefused/WeatherChanged/DoomStarted/DoomEnded/MythSummoned/RelicFound/RelicLost` 直接采用；`JobKind::Chop/Mine/Dig/Farm/Build/Saw/Smith/Cook/Haul/Eat` 为作业语义占位名，以 07 章 Job 枚举为准。

### 4.A UI 与交互（24 条，`interface` 总线）

| ID | 触发事件 | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `ui_hover` | 指针悬停按钮/图标（节流 60 ms） | 1 | 2 | 20–50 ms | 2 | 合成 |
| `ui_click` | 主按钮/工具点击 | 2 | 3 | 40–90 ms | 3 | 合成 |
| `ui_confirm` | 确认/应用（神力执行回执 `Receipt::Applied`，[R-WX] §4.1） | 3 | 2 | 80–160 ms | 2 | 合成 |
| `ui_cancel` | 取消/关闭面板 | 2 | 2 | 60–120 ms | 2 | 合成 |
| `ui_tab` | 切换工具栏分类/标签 | 2 | 2 | 40–90 ms | 3 | 合成 |
| `ui_toggle_on` | 开关开启（图层/音效开关等） | 2 | 1 | 50–100 ms | 1 | 合成 |
| `ui_toggle_off` | 开关关闭 | 2 | 1 | 50–100 ms | 1 | 合成 |
| `ui_open` | 打开检查器/面板 | 2 | 2 | 80–150 ms | 2 | 合成 |
| `ui_close` | 关闭面板 | 2 | 2 | 80–150 ms | 2 | 合成 |
| `ui_error` | 非法操作/参数无效 | 3 | 1 | 150–260 ms | 2 | 合成 |
| `ui_notify` | 通知/事件提示（高优先级 toast） | 3 | 2 | 180–350 ms | 2 | 合成 |
| `ui_slider_tick` | 拖动滑条/画笔大小步进（节流 50 ms） | 1 | 2 | 15–30 ms | 2 | 合成 |
| `ui_speed_change` | 切换模拟倍率（1×/2×/5×/10×…） | 2 | 1 | 80–150 ms | 2 | 合成 |
| `ui_pause` | 暂停 | 2 | 1 | 80–140 ms | 1 | 合成 |
| `ui_resume` | 恢复运行 | 2 | 1 | 80–140 ms | 1 | 合成 |
| `ui_bookmark` | 书签/镜头跳转 | 2 | 1 | 100–180 ms | 2 | 合成 |
| `ui_power_select` | 选中神力工具 | 2 | 2 | 60–120 ms | 3 | 合成 |
| `ui_power_aim` | 神力瞄准开始（按下/拖动起点） | 2 | 1 | 60–120 ms | 2 | 合成 |
| `ui_undo` | 撤销（`CommandKind::Undo`/`PowerOp::Undo`，以 12/21 章为准） | 2 | 1 | 100–180 ms | 1 | 合成 |
| `ui_redo` | 重做 | 2 | 1 | 100–180 ms | 1 | 合成 |
| `ui_chronicle_open` | 打开编年史/事件日志 | 2 | 1 | 120–220 ms | 1 | 合成 |
| `ui_era_banner` | 纪元横幅弹出 | 3 | 1 | 600–1200 ms | 1 | 合成 |
| `ui_achievement` | 成就/图鉴发现解锁 | 3 | 1 | 500–900 ms | 2 | 合成 |
| `ui_camera_zoom_tick` | 缩放跨越 LOD 档位（轻微提示，可关） | 0 | 1 | 20–40 ms | 1 | 合成 |

### 4.B 地形、天气、灾害与神力（56 条，`effects` 总线；`pwr_*`）

| ID | 触发事件 | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `pwr_raise` | 抬升笔刷（`PowerOp::Raise`，拖动中按 200 ms 节流） | 1 | 1 | 150–300 ms | 2 | 合成 |
| `pwr_lower` | 下挖笔刷（`PowerOp::Lower`，节流） | 1 | 1 | 150–300 ms | 2 | 合成 |
| `pwr_flatten` | 平整笔刷（`PowerOp::Flatten`，节流） | 1 | 1 | 150–300 ms | 2 | 合成 |
| `pwr_smooth` | 平滑笔刷（`PowerOp::Smooth`，节流） | 1 | 1 | 150–300 ms | 2 | 合成 |
| `pwr_paint_ground` | 涂抹地表材质（`PowerOp::PaintGround`，节流） | 1 | 1 | 100–220 ms | 3 | 合成 |
| `pwr_forest` | 播种森林（`PowerOp::Forest`，落笔） | 2 | 1 | 300–700 ms | 2 | 采样 |
| `pwr_forest_done` | 树苗成林（`fx_events` 批量种植完成） | 1 | 2 | 200–400 ms | 2 | 合成 |
| `pwr_rain_start` | 神力降雨（`PowerOp::Rain`） | 3 | 1 | 400–900 ms | 2 | 合成+采样 |
| `pwr_snow_start` | 神力降雪（`PowerOp::Snow`） | 2 | 1 | 500–1000 ms | 1 | 采样 |
| `pwr_fog_start` | 神力起雾（`PowerOp::Fog`） | 1 | 1 | 800–1500 ms | 1 | 程序化 |
| `pwr_lightning_strike` | 神力单道闪电（`PowerOp::Lightning`；落点脆响+延迟雷声） | 5 | 2 | 150–400 ms + 尾 1.5–3 s | 3 | 合成 |
| `pwr_lightning_storm_start` | 雷暴连击开始（`PowerOp::LightningStorm`） | 4 | 1 | 600–1200 ms | 2 | 合成 |
| `pwr_heatwave` | 热浪降临（`PowerOp::Heatwave`） | 2 | 1 | 800–1500 ms | 1 | 采样 |
| `pwr_coldwave` | 寒潮降临（`PowerOp::Coldwave`） | 2 | 1 | 800–1500 ms | 1 | 采样 |
| `pwr_drought` | 干旱降临（`PowerOp::Drought`） | 2 | 1 | 1000–2000 ms | 1 | 程序化 |
| `pwr_sandstorm` | 沙尘暴起（`PowerOp::Sandstorm`） | 2 | 1 | 800–1500 ms | 1 | 程序化 |
| `pwr_set_weather` | 锁定/切换全局天气（`PowerOp::SetWeather`） | 2 | 1 | 300–600 ms | 1 | 合成 |
| `pwr_fire_start` | 点燃笔刷（`PowerOp::Fire`，落笔） | 3 | 2 | 200–500 ms | 3 | 合成 |
| `pwr_quake_start` | 地震开始/震中（`PowerOp::Quake`；自然地震同用） | 5 | 1 | 600–1200 ms + 尾 2–4 s | 3 | 采样+合成 |
| `pwr_aftershock` | 余震（`HazardData::Quake` 余震调度） | 3 | 1 | 400–900 ms | 2 | 采样 |
| `pwr_volcano_rise` | 火山隆起（`PowerOp::Volcano` 生成） | 5 | 1 | 2–4 s | 2 | 采样 |
| `pwr_volcano_erupt` | 火山喷发（`HazardKind::Volcano` → Active） | 5 | 1 | 3–6 s | 2 | 采样 |
| `pwr_tsunami_start` | 海啸生成（`PowerOp::Tsunami`/`HazardKind::Tsunami`） | 5 | 1 | 2–4 s | 2 | 采样 |
| `pwr_flood_start` | 洪水灌注（`PowerOp::Flood`/河溢流） | 3 | 1 | 600–1200 ms | 2 | 采样 |
| `pwr_meteor_fall` | 陨石下落呼啸（`PowerOp::Meteor` 的 `fall_ticks` 开始） | 5 | 2 | 1–2 s | 3 | 合成 |
| `pwr_meteor_impact` | 陨石撞击（`HazardKind::Meteor` → Active） | 5 | 2 | 1.5–3 s | 3 | 采样+合成 |
| `pwr_meteor_shower` | 陨石雨开始（`PowerOp::MeteorShower`） | 4 | 1 | 400–800 ms | 1 | 合成 |
| `pwr_tornado_start` | 龙卷风生成（`PowerOp::Tornado`/`HazardKind::Tornado`） | 4 | 1 | 1–2 s | 2 | 程序化 |
| `pwr_tornado_swarm` | 龙卷风群（`PowerOp::TornadoSwarm`） | 4 | 1 | 1–2 s | 1 | 程序化 |
| `pwr_hurricane_start` | 飓风生成（`PowerOp::Hurricane`） | 4 | 1 | 2–3 s | 1 | 程序化 |
| `pwr_plague_start` | 瘟疫降临（`PowerOp::Plague`） | 3 | 1 | 1–2 s | 1 | 采样 |
| `pwr_locust_start` | 蝗灾降临（`PowerOp::Locust`） | 3 | 1 | 800–1500 ms | 1 | 合成 |
| `pwr_avalanche_start` | 雪崩触发（`PowerOp::Avalanche`） | 4 | 1 | 1–2 s | 1 | 采样 |
| `pwr_nuclear` | 核爆彩蛋（`PowerOp::Nuclear`，默认 `enabled=false`） | 5 | 1 | 1–2 s + 尾 3 s | 1 | 合成 |
| `pwr_spawn_person` | 投放人类（`PowerOp::SpawnPerson`） | 2 | 2 | 150–350 ms | 2 | 合成 |
| `pwr_spawn_tribe` | 投放部落（`PowerOp::SpawnTribe`） | 3 | 1 | 400–800 ms | 2 | 合成 |
| `pwr_spawn_herd` | 投放兽群（`PowerOp::SpawnHerd`） | 2 | 2 | 250–500 ms | 3 | 采样 |
| `pwr_spawn_tree` | 种树（`PowerOp::SpawnTree`） | 1 | 2 | 150–350 ms | 2 | 合成 |
| `pwr_spawn_building` | 放置建筑（`PowerOp::SpawnBuilding`，蓝图落成） | 2 | 2 | 200–400 ms | 2 | 采样 |
| `pwr_summon_myth` | 召唤神话生物（`PowerOp::SummonMyth`/`Fact::MythSummoned`） | 5 | 1 | 1.5–3 s | 3 | 合成+采样 |
| `pwr_inspire` | 启迪（`PowerOp::Inspire`） | 3 | 1 | 600–1200 ms | 2 | 合成 |
| `pwr_abundance` | 丰饶（`PowerOp::Abundance`） | 3 | 1 | 600–1200 ms | 2 | 合成 |
| `pwr_heal` | 治愈（`PowerOp::Heal`） | 3 | 1 | 600–1200 ms | 2 | 合成 |
| `pwr_harm` | 伤害（`PowerOp::Harm`） | 3 | 2 | 250–500 ms | 2 | 合成 |
| `pwr_fund` | 资助/资源注入（`PowerOp::Fund`） | 2 | 1 | 300–600 ms | 2 | 合成 |
| `pwr_mediate` | 调停（`PowerOp::Mediate`，钟声+和弦） | 3 | 1 | 800–1500 ms | 1 | 合成 |
| `pwr_bless` | 祝福（`PowerOp::Bless`） | 3 | 1 | 900–1600 ms | 2 | 合成 |
| `pwr_curse` | 诅咒（`PowerOp::Curse`） | 3 | 1 | 900–1600 ms | 2 | 合成 |
| `pwr_consecrate` | 祝圣/圣地（`PowerOp::Consecrate`） | 3 | 1 | 1–2 s | 1 | 合成 |
| `pwr_relic_grant` | 赐予神器（`PowerOp::RelicGrant`/`Fact::RelicFound`） | 3 | 1 | 700–1300 ms | 1 | 合成 |
| `pwr_relic_ruin` | 摧毁神器（`PowerOp::RelicRuin`/`Fact::RelicLost`） | 3 | 1 | 700–1300 ms | 1 | 合成 |
| `pwr_doom_start` | 末日启动（`PowerOp::DoomStart`/`Fact::DoomStarted`） | 5 | 1 | 2–4 s | 2 | 合成 |
| `pwr_doom_stage` | 末日阶段推进（`DoomRun.stage += 1`） | 4 | 1 | 1–2 s | 2 | 合成 |
| `pwr_doom_end` | 末日终末（`Fact::DoomEnded`） | 5 | 1 | 3–6 s | 1 | 合成 |
| `pwr_refuse` | 神力被拒（`Fact::PowerRefused`，附原因字幕） | 3 | 1 | 150–300 ms | 2 | 合成 |
| `pwr_undo` | 撤销神力（`CommandKind::Undo`/`PowerOp::Undo` 生效） | 2 | 1 | 200–400 ms | 1 | 合成 |

### 4.C 生物通用音（按体型/类目，16 条；`species.ron` 未指定专属音时的回退）

| ID | 触发事件 | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `cr_small_call` | 小型动物通用叫声（兔/鼠/旱獭/狐猴等 `call`） | 1 | 3 | 100–300 ms | 4 | 合成 |
| `cr_medium_call` | 中型兽通用叫声（羊/鹿/猪/狼等） | 2 | 3 | 200–600 ms | 4 | 采样 |
| `cr_large_call` | 大型兽通用叫声（牛/犀/熊/驼鹿等） | 2 | 2 | 400–1000 ms | 3 | 采样 |
| `cr_giant_call` | 巨兽通用叫声（猛犸/巨猿/巨龟/巨鲸等） | 3 | 2 | 800–2000 ms | 3 | 采样 |
| `cr_small_hurt` | 小型动物受击/受伤 | 1 | 3 | 80–200 ms | 3 | 合成 |
| `cr_medium_hurt` | 中型动物受击/受伤 | 2 | 3 | 120–300 ms | 3 | 采样 |
| `cr_large_hurt` | 大型/巨兽受击 | 2 | 2 | 200–500 ms | 3 | 采样 |
| `cr_death_generic` | 通用死亡哀鸣（`cr_*_death` 缺失时回退） | 2 | 2 | 300–800 ms | 3 | 合成+采样 |
| `cr_bird_flap` | 鸟类振翅起飞/飞过 | 1 | 3 | 80–200 ms | 2 | 合成 |
| `cr_bird_call` | 鸟类通用鸣叫（未指定专属音时） | 1 | 3 | 150–500 ms | 4 | 采样 |
| `cr_aquatic_splash` | 水生生物跃出/拍水/入水 | 2 | 3 | 200–500 ms | 3 | 合成 |
| `cr_swarm_buzz` | 虫群/蜂群/蚁群嗡鸣（循环 1–2 s，位置点源） | 1 | 2 | 1–2 s 循环 | 2 | 程序化 |
| `cr_undead_moan` | 亡灵类通用低吟/嘶声 | 2 | 2 | 500–1200 ms | 3 | 合成 |
| `cr_elemental_hum` | 元素生物脉动/噼啪/流动 | 2 | 2 | 500–1200 ms | 3 | 合成 |
| `cr_dragon_roar_generic` | 龙类通用咆哮（未指定专属音时） | 5 | 1 | 1–2 s | 2 | 合成 |
| `cr_divine_voice` | 神祇/半神显灵（低频+和声，非语音） | 5 | 1 | 1.5–3 s | 2 | 合成 |

### 4.D 特定生物音（50 条，`species.ron` 的 `audio.call` 绑定；触发：受惊/求偶/攻击/死亡，按 `species.audio` 规则选变体）

| ID | 触发事件（生物） | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `cr_deer` | 斑鹿（`deer`）鸣叫/受惊 | 2 | 3 | 250–600 ms | 3 | 采样 |
| `cr_wolf` | 灰狼（`wolf`）嚎叫/低吼 | 3 | 2 | 800–2000 ms | 3 | 合成+采样 |
| `cr_bear` | 棕熊（`bear`）咆哮 | 3 | 2 | 500–1200 ms | 3 | 采样 |
| `cr_lion` | 狮（`lion`）吼叫 | 3 | 2 | 600–1400 ms | 3 | 采样 |
| `cr_tiger` | 虎（`tiger`）虎啸 | 3 | 2 | 500–1200 ms | 3 | 采样 |
| `cr_boar` | 野猪（`boar`）哼叫/冲锋 | 2 | 2 | 200–500 ms | 3 | 合成 |
| `cr_bison` | 野牛（`bison`）低哞 | 2 | 3 | 400–900 ms | 2 | 采样 |
| `cr_moose` | 驼鹿（`moose`）鸣叫 | 2 | 2 | 400–900 ms | 2 | 采样 |
| `cr_camel` | 骆驼（`camel`）嘶鸣 | 2 | 2 | 300–700 ms | 2 | 合成 |
| `cr_mammoth` | 猛犸（`mammoth`）长鸣 | 3 | 1 | 800–1800 ms | 2 | 合成 |
| `cr_eagle` | 金雕（`eagle`）尖啸 | 3 | 2 | 400–900 ms | 3 | 合成 |
| `cr_owl` | 猫头鹰（`owl`）夜啼 | 2 | 2 | 300–700 ms | 3 | 合成 |
| `cr_falcon` | 游隼（`falcon`）俯冲鸣叫 | 2 | 2 | 150–400 ms | 2 | 合成 |
| `cr_shark` | 灰鲨（`shark`）出水/咬合 | 2 | 2 | 250–600 ms | 2 | 合成 |
| `cr_crocodile` | 沼鳄（`crocodile`）低吼/咬合 | 3 | 2 | 400–1000 ms | 2 | 采样 |
| `cr_whale` | 巨鲸（`whale`）鲸歌 | 4 | 1 | 2–4 s | 2 | 合成 |
| `cr_octopus` | 章鱼（`octopus`）喷墨/触腕 | 2 | 2 | 200–500 ms | 2 | 合成 |
| `cr_seagull` | 海鸥（`seagull`）鸣叫 | 1 | 3 | 250–600 ms | 3 | 采样 |
| `cr_bat` | 洞蝠（`bat`）回声吱叫 | 1 | 3 | 80–200 ms | 3 | 合成 |
| `cr_piranha` | 食人鱼（`piranha`）群咬水花 | 2 | 2 | 150–400 ms | 2 | 合成 |
| `cr_unicorn` | 独角兽（`unicorn`）清越嘶鸣 | 3 | 1 | 600–1200 ms | 2 | 合成 |
| `cr_griffin` | 狮鹫（`griffin`）鹰啸+低吼 | 3 | 2 | 500–1200 ms | 2 | 合成 |
| `cr_pegasus` | 飞马（`pegasus`）长嘶+振翅 | 3 | 1 | 600–1200 ms | 2 | 合成 |
| `cr_hydra` | 九头蛇（`hydra`）多声部嘶吼 | 4 | 1 | 1–2 s | 2 | 合成 |
| `cr_treant` | 树精（`treant`）枝干摩擦/低鸣 | 3 | 1 | 800–1600 ms | 2 | 合成 |
| `cr_fairy` | 仙子（`fairy`）铃音闪烁 | 1 | 3 | 200–500 ms | 3 | 合成 |
| `cr_slime` | 史莱姆（`slime`）黏滑蠕动/分裂 | 1 | 3 | 150–400 ms | 3 | 合成 |
| `cr_cyclops` | 独眼巨人（`cyclops`）沉重脚步+咆哮 | 4 | 1 | 800–1600 ms | 2 | 合成 |
| `cr_yeti` | 雪人（`yeti`）低沉吼叫 | 3 | 1 | 700–1500 ms | 2 | 合成 |
| `cr_kitsune` | 九尾狐（`kitsune`）狐鸣/幻术铃 | 3 | 2 | 400–900 ms | 2 | 合成 |
| `cr_skeleton` | 骷髅兵（`skeleton`）骨骼碰撞咔嗒 | 2 | 3 | 100–300 ms | 3 | 合成 |
| `cr_zombie` | 行尸（`zombie`）低沉嘶哑 | 2 | 3 | 400–900 ms | 3 | 合成 |
| `cr_wraith` | 幽魂（`wraith`）空灵低语（无词） | 3 | 2 | 600–1400 ms | 2 | 合成 |
| `cr_banshee` | 怨灵（`banshee`）哀嚎 | 4 | 1 | 1–2 s | 2 | 合成 |
| `cr_lich` | 巫妖（`lich`）咒语低吟+骨铃 | 4 | 1 | 1–2 s | 2 | 合成 |
| `cr_fire_elemental` | 火元素（`fire_elemental`）爆燃噼啪 | 3 | 2 | 400–900 ms | 2 | 合成 |
| `cr_water_elemental` | 水元素（`water_elemental`）水涌 | 2 | 2 | 400–900 ms | 2 | 合成 |
| `cr_earth_elemental` | 土元素（`earth_elemental`）岩石摩擦 | 3 | 2 | 500–1200 ms | 2 | 合成 |
| `cr_ice_elemental` | 冰元素（`ice_elemental`）结冰碎裂 | 3 | 2 | 300–800 ms | 2 | 合成 |
| `cr_lightning_elemental` | 雷元素（`lightning_elemental`）电弧噼啪 | 3 | 2 | 200–600 ms | 3 | 合成 |
| `cr_red_dragon` | 赤龙（`red_dragon`）咆哮+火焰吐息 | 5 | 1 | 1.5–3 s | 3 | 合成+采样 |
| `cr_blue_dragon` | 蓝龙（`blue_dragon`）雷息龙吟 | 5 | 1 | 1.5–3 s | 3 | 合成 |
| `cr_ice_dragon` | 冰龙（`ice_dragon`）霜息低吟 | 5 | 1 | 1.5–3 s | 2 | 合成 |
| `cr_black_dragon` | 黑龙（`black_dragon`）酸息嘶吼 | 5 | 1 | 1.5–3 s | 2 | 合成 |
| `cr_wyvern` | 双足飞龙（`wyvern`）尖啸 | 4 | 2 | 600–1400 ms | 2 | 合成 |
| `cr_jiao` | 蛟龙（`jiao`）深水龙吟 | 5 | 1 | 1.5–3 s | 2 | 合成 |
| `cr_roc` | 鹏（`roc`）高空长鸣+振翅 | 4 | 1 | 1–2 s | 2 | 合成 |
| `cr_kraken` | 海怪（`kraken`）深海低吼+触腕拍水 | 5 | 1 | 1.5–3 s | 2 | 合成 |
| `cr_phoenix` | 凤凰（`phoenix`）清鸣+火焰升腾 | 4 | 1 | 1–2 s | 2 | 合成 |
| `cr_leviathan` | 利维坦（`leviathan`）鲸歌式长鸣 | 5 | 1 | 2–4 s | 2 | 合成 |

### 4.E 人类（31 条：脚步 7、工作 9、建造 3、战斗 4、生命 8）

| ID | 触发事件 | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `hum_footstep_grass` | 人在草甸/森林地面行走（步态帧，距离驱动） | 1 | 3 | 80–160 ms | 4 | 合成 |
| `hum_footstep_dirt` | 泥地/农田脚步 | 1 | 3 | 80–160 ms | 4 | 合成 |
| `hum_footstep_stone` | 岩石/石板/城内脚步 | 1 | 3 | 80–160 ms | 4 | 合成 |
| `hum_footstep_snow` | 雪地脚步 | 1 | 3 | 100–200 ms | 3 | 合成 |
| `hum_footstep_sand` | 沙地脚步 | 1 | 3 | 100–200 ms | 3 | 合成 |
| `hum_footstep_wood` | 木桥/木地板脚步 | 1 | 3 | 80–160 ms | 3 | 合成 |
| `hum_footstep_water` | 涉水脚步（浅水） | 1 | 3 | 120–250 ms | 3 | 合成 |
| `hum_work_chop` | 伐木（`JobKind::Chop` 命中帧） | 1 | 2 | 150–350 ms | 3 | 合成 |
| `hum_work_mine` | 采矿镐击（`JobKind::Mine` 命中帧） | 1 | 2 | 150–350 ms | 3 | 合成 |
| `hum_work_dig` | 挖掘（`JobKind::Dig`） | 1 | 2 | 120–300 ms | 2 | 合成 |
| `hum_work_hoe` | 耕作（`JobKind::Farm`） | 1 | 2 | 120–280 ms | 2 | 合成 |
| `hum_work_hammer` | 建造敲击（`JobKind::Build` 命中帧） | 1 | 2 | 100–250 ms | 3 | 合成 |
| `hum_work_saw` | 锯木（`JobKind::Saw`，循环 0.6–1.2 s） | 1 | 2 | 600–1200 ms | 2 | 合成 |
| `hum_work_anvil` | 锻造（`JobKind::Smith` 命中帧） | 2 | 2 | 200–450 ms | 3 | 合成 |
| `hum_work_cook` | 烹饪/灶火（`JobKind::Cook`） | 1 | 2 | 300–700 ms | 2 | 合成 |
| `hum_work_haul` | 搬运放下货物（`JobKind::Haul` 完成） | 1 | 2 | 120–300 ms | 2 | 合成 |
| `hum_build_complete` | 建筑落成（`Fact::BuildingCompleted`/蓝图施工完成） | 3 | 2 | 400–900 ms | 2 | 合成+采样 |
| `hum_build_damage` | 建筑受损（`Fact::BuildingDamaged`，节流 500 ms） | 2 | 2 | 200–500 ms | 2 | 合成 |
| `hum_build_collapse` | 建筑倒塌（`Fact::BuildingDestroyed`） | 3 | 1 | 800–1800 ms | 2 | 采样 |
| `hum_combat_sword` | 刀剑挥砍（`fx_events` 命中帧前 1 帧） | 2 | 3 | 120–300 ms | 3 | 合成 |
| `hum_combat_bow` | 弓箭射击（`fx_events` 放箭帧） | 2 | 3 | 100–250 ms | 3 | 合成 |
| `hum_combat_hit` | 命中肉体（`fx_events` 命中帧） | 2 | 3 | 80–200 ms | 3 | 合成 |
| `hum_combat_block` | 格挡/盾牌 | 2 | 2 | 100–250 ms | 2 | 合成 |
| `hum_hurt` | 人类受伤（`Fact::PersonHurt`） | 2 | 2 | 150–350 ms | 3 | 合成 |
| `hum_death` | 人类死亡（`Fact::PersonDied`） | 3 | 2 | 400–900 ms | 3 | 合成+采样 |
| `hum_birth` | 出生/婴儿啼哭（`Fact::PersonBorn`） | 2 | 1 | 500–1000 ms | 2 | 合成 |
| `hum_cheer` | 欢呼/庆典（节庆、胜利、丰饶） | 2 | 2 | 600–1400 ms | 2 | 采样 |
| `hum_cry` | 哭泣/悲伤（饥荒、丧亲、亡国） | 2 | 2 | 500–1200 ms | 2 | 合成 |
| `hum_cough` | 咳嗽/生病（瘟疫/疾病态，节流 1.5 s） | 1 | 2 | 150–350 ms | 2 | 合成 |
| `hum_drown` | 溺水（洪水/海啸/深水） | 3 | 1 | 400–900 ms | 2 | 合成 |
| `hum_eat` | 进食（`JobKind::Eat`/进餐时刻） | 0 | 2 | 200–500 ms | 2 | 合成 |

### 4.F 文明（18 条：号角 3、钟 2、战鼓 1、聚落/纪元/信仰 4、外交/贸易/节庆 5、其他 3）

| ID | 触发事件 | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `civ_horn_watch` | 瞭望/发现新地（`ChronKind::Founding`/侦察） | 2 | 1 | 600–1200 ms | 2 | 合成 |
| `civ_horn_war` | 宣战（`ChronKind::WarDeclared`） | 4 | 1 | 1–2 s | 2 | 合成 |
| `civ_horn_rally` | 集结/冲锋（战斗开始，`ChronKind::Battle`） | 3 | 1 | 500–1000 ms | 2 | 合成 |
| `civ_bell_town` | 城镇钟声（每日晨/暮，`Chronicle` 级事件） | 2 | 1 | 1.5–3 s | 2 | 采样+合成 |
| `civ_bell_alarm` | 火警/敌袭警钟（城市遇袭/大火） | 4 | 1 | 1–2 s | 2 | 采样+合成 |
| `civ_drums_war` | 战鼓（大战持续中，节流 8 s） | 3 | 1 | 1.5–3 s | 2 | 合成 |
| `civ_found_settlement` | 聚落建立（`ChronKind::Founding`） | 3 | 1 | 800–1500 ms | 2 | 合成 |
| `civ_era_up` | 纪元晋升（`ChronKind::TechDiscovered` 里程碑） | 4 | 1 | 1.5–3 s | 1 | 合成 |
| `civ_tech_discover` | 科技发现（`ChronKind::TechDiscovered`） | 2 | 1 | 500–1000 ms | 2 | 合成 |
| `civ_faith_founded` | 宗教创立/圣歌（`ChronKind::FaithFounded`） | 3 | 1 | 1.5–3 s | 1 | 合成 |
| `civ_diplomacy_offer` | 外交提议/使节（`ChronKind` 外交类） | 2 | 1 | 300–700 ms | 2 | 合成 |
| `civ_trade_caravan` | 商队到达/交易成交（`Market` 交易汇总事件） | 1 | 2 | 250–600 ms | 3 | 合成 |
| `civ_coin` | 钱币/税收（`T2 Coin` 结算，节流 2 s） | 0 | 2 | 100–250 ms | 2 | 合成 |
| `civ_festival` | 节庆音乐短句（节日/庆典） | 2 | 1 | 2–4 s | 2 | 采样+合成 |
| `civ_riot` | 暴动/不满（稳定度低/暴动事件） | 3 | 1 | 800–1600 ms | 2 | 合成 |
| `civ_ship_horn` | 船只/港口（船队出航/到达） | 2 | 1 | 1–2 s | 2 | 合成 |
| `civ_refugee` | 难民迁徙（`ChronKind::Migration`/逃难） | 2 | 1 | 600–1400 ms | 2 | 合成 |
| `civ_city_fallen` | 城市陷落/亡国（`ChronKind::CityFallen`） | 4 | 1 | 2–4 s | 1 | 采样+合成 |

### 4.G 天气与灾害（持续循环与一次性，24 条）

| ID | 触发事件 | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `wx_rain_light` | 小雨（`WeatherKind::Rain` 且 `precip` 低 / `WeatherCell(Rain)` 权重） | 0 | 1 循环 | 15–30 s 循环 | 2 | 程序化 |
| `wx_rain_heavy` | 大雨/雷暴雨幕（`precip` 高/`Thunderstorm`） | 0 | 1 循环 | 15–30 s 循环 | 2 | 程序化 |
| `wx_thunder_near` | 近处雷击（雷暴倒计时落雷，距离 <30 格） | 4 | 2 | 1.5–3 s | 3 | 采样+合成 |
| `wx_thunder_far` | 远处雷声（雷暴背景，距离 ≥30 格） | 2 | 2 | 2–4 s | 3 | 采样 |
| `wx_wind_light` | 微风（`Gale` 以下/晴天风） | 0 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_wind_strong` | 大风（`WeatherKind::Gale`） | 0 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_wind_snowy` | 风雪（`Snow`/`Blizzard` 环境层） | 0 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_blizzard` | 暴风雪（`WeatherKind::Blizzard`） | 1 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_hail` | 冰雹（暴风雪/寒潮强降水时一次性） | 2 | 2 | 1–3 s | 2 | 合成 |
| `wx_sandstorm` | 沙尘暴（`WeatherKind::Sandstorm`） | 1 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_fog_hum` | 雾（`WeatherKind::Fog`，低沉环境层） | 0 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_heat_crackle` | 热浪（`WeatherKind::HeatWave`，干燥噼啪） | 0 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `wx_lightning_crack` | 闪电落点脆响（自然雷击 `strike_natural_lightning`） | 5 | 2 | 150–400 ms | 3 | 合成 |
| `wx_fire_small` | 小型火焰（活跃燃烧格少，点源循环） | 1 | 2 循环 | 6–12 s 循环 | 2 | 程序化 |
| `wx_fire_large` | 大型野火（活跃燃烧格多，区域循环） | 2 | 1 循环 | 8–15 s 循环 | 2 | 程序化 |
| `wx_lava_bubble` | 熔岩/火山口（`HazardKind::Volcano`/熔岩格） | 2 | 2 循环 | 8–15 s 循环 | 2 | 程序化 |
| `wx_flood_rush` | 洪水急流（`HazardKind::Flood` Active，区域） | 2 | 1 循环 | 8–15 s 循环 | 2 | 采样+程序化 |
| `wx_tsunami_wave` | 海啸波前（`HazardKind::Tsunami` Active） | 5 | 1 | 3–6 s | 2 | 采样 |
| `wx_quake_rumble` | 地震轰鸣（`HazardKind::Earthquake` Active，区域循环） | 4 | 1 循环 | 4–8 s 循环 | 2 | 采样+合成 |
| `wx_tornado_funnel` | 龙卷风漏斗（`HazardKind::Tornado` Active，点源循环） | 3 | 2 循环 | 6–12 s 循环 | 2 | 程序化 |
| `wx_locust_swarm` | 蝗群（`HazardKind::Locust` Active，区域循环） | 2 | 1 循环 | 8–15 s 循环 | 1 | 合成 |
| `wx_avalanche_roar` | 雪崩/滑坡（`HazardKind::Avalanche`/`Landslide` Active） | 4 | 1 | 2–4 s | 1 | 采样 |
| `wx_meteor_whistle` | 陨石下落啸叫（`HazardKind::Meteor` Warning→Active） | 4 | 2 | 1–2 s | 2 | 合成 |
| `wx_volcano_rumble` | 火山低频轰鸣（`HazardKind::Volcano` Active 背景） | 3 | 1 循环 | 8–15 s 循环 | 1 | 采样 |

### 4.H 环境氛围（19 条，`ambience` 总线；混合权重见 §5.2）

| ID | 触发事件（环境层） | 优先级 | 并发 | 时长 | 变体 | 制作 |
|---|---|---:|---:|---|---:|---|
| `amb_birds_dawn` | 黎明鸟鸣（`dawn(hours) × 陆地占比 × 季节/天气遮蔽`） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_birds_forest` | 白天森林鸟鸣（`forest` 占比） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_birds_meadow` | 白天草甸/开阔地鸟鸣（`open` 占比） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_birds_taiga` | 针叶林/寒带鸟鸣（`cold` 占比） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_cicadas` | 夏日蝉鸣（`isHot` 或 `dry` 占比） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样+合成 |
| `amb_crickets` | 夜晚蟋蟀（`night × 开阔/林/旱地`） | 0 | 1 循环 | 20–40 s 循环 | 1 | 合成 |
| `amb_frogs` | 沼泽蛙鸣（`swamp` 占比） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_waves` | 海浪（`water` 占比） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_stream` | 溪流（`brook` 占比，近景） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_waterfall` | 瀑布（地形瀑布/落差，点源单声道） | 1 | 1 循环 | 15–25 s 循环 | 1 | 采样 |
| `amb_cave_drip` | 洞穴滴水（洞穴生境，点源） | 0 | 1 循环 | 15–30 s 循环 | 1 | 采样+合成 |
| `amb_owl_night` | 夜晚猫头鹰（`night × forest/cold`，稀疏） | 0 | 1 循环 | 20–40 s 循环 | 1 | 合成 |
| `amb_wolves_howl` | 夜晚狼嚎（`night × forest/cold × 有狼`，稀疏） | 1 | 1 循环 | 20–40 s 循环 | 1 | 合成 |
| `amb_leaves_rustle` | 树叶沙沙（`wind × forest`） | 0 | 1 循环 | 15–30 s 循环 | 1 | 程序化 |
| `amb_campfire` | 篝火（聚落/营地，点源） | 0 | 2 循环 | 8–15 s 循环 | 2 | 程序化 |
| `amb_market_murmur` | 集市人声（城镇市场，点源） | 0 | 1 循环 | 15–30 s 循环 | 1 | 采样 |
| `amb_wind_high` | 高空风声（相机拉远/高地，`height`） | 0 | 1 循环 | 20–40 s 循环 | 1 | 程序化 |
| `amb_swamp` | 沼泽环境（蛙+虫+水，`swamp`） | 0 | 1 循环 | 20–40 s 循环 | 1 | 采样 |
| `amb_ruins_drone` | 遗迹/废墟低鸣（遗迹地物/古代战场，稀疏） | 0 | 1 循环 | 20–40 s 循环 | 1 | 合成 |

> **计数核对**：A 24 + B 56 + C 16 + D 50 + E 31 + F 18 + G 24 + H 19 = **238 条**（≥120；特定生物 50）。低档可裁到 110 条（保留 A、B 核心、C 全部、D 的 20 条代表种、E、G 核心、H 9 层），见 §8 降级顺序。

---
## 5. 程序化 / 事件驱动音频

### 5.1 事件驱动播放管线（`Fact`/`Cue`/`fx_events` → `AudioCue`）

1. **来源**：视图线程每帧收到自上次以来的增量：`facts: Vec<Fact>`、`chronicle: Vec<ChronicleEntry>`、`cues: Vec<Cue>`（如 `Cue::Weather(kind)`、`Cue::Hazard`）、`fx_events: Vec<FxEvent>`（命中帧/爆炸/落雷点等，[X-RA] §5.6）、`anim_events`（帧→音效表）以及界面输入事件。音频**不直接读**模拟 World。
2. **映射**：`wb_data` 的 `sfx_map.ron` 把事件映射为 `AudioCue { sound: SoundId, at: Option<Cell>, source_event: EventId, caption_key: Option<StringId>, delay_ms: u32 }`。示例：

```ron
// assets/audio/data/sfx_map.ron（节选）
SfxMap(
  facts: [
    (kind: "PowerUsed", arg: "meteor",  sound: "pwr_meteor_impact", pos: EventCell, lead: 0),
    (kind: "PowerUsed", arg: "quake",   sound: "pwr_quake_start",   pos: EventCell, lead: 0),
    (kind: "PowerUsed", arg: "lightning", sound: "pwr_lightning_strike", pos: EventCell, lead: 0),
    (kind: "PowerRefused",              sound: "pwr_refuse",        pos: None,      lead: 0),
    (kind: "HazardEnded", arg: "Meteor", sound: "Silent", reason: "impact 已在 Active 播过"),
    (kind: "PersonDied", cause: "Drown", sound: "hum_drown",       pos: EventCell, lead: 0),
  ],
  cues: [
    (cue: "Weather", arg: "Thunderstorm", loop: "wx_rain_heavy", ambience: true),
    (cue: "Weather", arg: "Blizzard",     loop: "wx_blizzard",   ambience: true),
  ],
  anim_events: [
    (anim: "attack", frame: 2, sfx: "hum_combat_sword"),
    (anim: "attack", frame: 2, species_tag: "large", sfx: "cr_large_hurt"),
  ],
  silent: [
    (kind: "WeatherChanged", reason: "由持续环境层与 stinger 表达，不单独发声"),
  ],
)
```

3. **覆盖规则**：`wb_api` 中每个 `FactKind`/`CueKind`/`PowerOp`/`ChronKind`/`HazardKind`/`WeatherKind` 必须在 `sfx_map.ron` 里被登记为“映射到某 `SoundId`”或“显式静音 + 原因”；**未分类 = CI 失败**（AUD-T01）。
4. **合并与限频（每帧一次）**：按 `(SoundId, 20×20 格桶)` 分组；同组多个事件合并为 1 个声部并 `+1…+3 dB`（`+0.5 dB × (n-1)`，上限 +3 dB）；应用每 ID 冷却、每 ID 并发与全局令牌桶（§1.5）；按权重排序后入队（≤256 条/帧）。
5. **真实时间延迟**：
   - **雷声延迟**：`delay_s = distance_cells × 4 / 343`（1 格 = 4 m，声速 343 m/s ≈ 0.01166 s/格；100 格 ≈ 1.17 s，上限 5 s）；闪电脆响即时播，雷声用 kira 延迟/`start_time` 排队；距离 ≥30 格用 `wx_thunder_far`，否则 `wx_thunder_near`。
   - **陨石下落**：`PowerOp::Meteor` 的 `fall_ticks`（5–60，[R-WX] §4.2）开始时播 `pwr_meteor_fall`/`wx_meteor_whistle`，落地帧播 `pwr_meteor_impact`；`HazardPhase::Warning` 触发 `stg_disaster_warning`。
   - **动画事件帧**：`AnimEvent.sfx` 与 `sfx_map.anim_events` 二选一为权威（建议以 `sfx_map.ron` 为权威，`AnimEvent` 只保留 `frame`/`kind`，避免两处维护；[X-RA] §5.6 的 `frame→sfx` 表即此表）。
6. **模拟倍率映射**（音频时钟始终真实时间，不随倍率变调）：

| 模拟倍率 | 世界一次性声部令牌桶 | 冷却/节流基准 | 说明 |
|---|---|---|---|
| 暂停 | 0（世界一次性声停止；音乐/环境继续） | — | 与 Ashfolk `speed=0` 停定时声部一致（`disaster-sounds.ts:60-64`） |
| 1× | 12 个/s | 真实毫秒 | 正常 |
| 2×–5× | 13–15 个/s | 真实毫秒 | 优先保留高优先级 |
| 10×–25× | 16–20 个/s | 真实毫秒 | 同类合并加强 |
| 50×–100× | 22–24 个/s | 真实毫秒 | 只保留 priority ≥3 与合并声部 |

### 5.2 参数化环境声（风 / 雨 / 火 / 水 / 生物）

**v1 策略**：**离线预渲染无缝循环 + 运行时参数化混合（增益/滤波/偏移）**，不做运行时逐样本合成；这样既保留“程序化”的可控与低内存，又避免音频线程跑复杂 DSP。

- **采样**：每 0.5 s（非每帧）以相机焦点为中心取 7×7 网格（49 点）统计 `land` 占比（`cold`/`dry`/`forest`/`open`/`swamp`）、`water`、`brook` 占比；采样半径 `reach = clamp(viewDistance × 0.4, 40, 1200)`（Ashfolk 米制常量，按 1 格 = 4 m 换算为 10–300 格；`ambience.ts:13-21,63-117`）。只读视图侧地形快照，不写世界。
- **权重公式**（沿用 Ashfolk `ambience-levels.ts:44-76` 的结构与常量，单位换算为本作格/秒；全部阈值写 `ambience_map.ron`）：

```rust
// wb_app::audio::ambience（示意；常量与阈值来自 ambience_map.ron）
fn levels(s: &AmbienceSample) -> AmbienceLevels {
    let wind = (s.wind_mps as f32 / 30.0).min(1.0);          // Ashfolk: windSpeed / (MAXIMUM_WIND_SPEED*0.5)
    let rain = if s.is_snowing { 0.0 } else { s.precip };    // precip 0..1
    let snow = if s.is_snowing { s.precip } else { 0.0 };
    let nearness = 1.0 - smoothstep(100.0, 800.0, s.view_dist_cells);   // 对应 400–3200 m
    let height   = smoothstep(375.0, 1500.0, s.view_dist_cells);        // 对应 1500–6000 m
    let day      = smoothstep(5.0, 7.0, s.hours) * (1.0 - smoothstep(19.0, 21.0, s.hours));
    let night    = 1.0 - day;
    let dawn     = smoothstep(4.5, 6.0, s.hours) * (1.0 - smoothstep(7.5, 9.0, s.hours));
    let shelter  = 1.0 - 0.85 * rain.max(snow).max(s.storm);
    let life     = (if s.is_winter { 0.2 } else { 1.0 }) * shelter * nearness;
    let seasonal = if s.is_winter { 0.2 } else { 1.0 };
    let warmth   = if s.is_summer { 1.0 } else { 0.6 };
    AmbienceLevels {
        birds_dawn:   dawn * (s.land.open + s.land.forest + s.land.cold) * life,
        birds_forest: day * s.land.forest * life,
        birds_meadow: day * s.land.open * life,
        birds_taiga:  day * s.land.cold * life,
        cicadas:      day * if s.is_hot { 1.0 } else { s.land.dry * 0.7 } * warmth * life,
        crickets:     night * (s.land.open + s.land.forest + s.land.dry).min(1.0) * warmth * life,
        frogs:        s.land.swamp * (0.4 + 0.6 * night) * seasonal * nearness,
        rain_heavy:   smoothstep(0.6, 1.0, rain) * nearness.max(0.6),
        rain_light:   rain * (1.0 - smoothstep(0.6, 1.0, rain) * 0.7) * nearness.max(0.5),
        stream:       (s.brook * 3.0).min(1.0) * nearness,
        waves:        (s.water * 1.5).min(1.0) * nearness,
        wind_high:    height * (0.5 + 0.5 * wind),
        wind_light:   (1.0 - smoothstep(0.35, 0.75, wind)) * (0.3 + 0.7 * wind) * (1.0 - height * 0.6),
        wind_snowy:   (snow * (0.4 + wind)).min(1.0),
        wind_strong:  smoothstep(0.3, 0.9, wind.max(s.storm)) * (1.0 - snow * 0.5),
        // 本作新增（[R-WX] 13 天气）：雾/沙尘/热浪/暴风雪/火灾
        fog:          s.fog * 0.8,
        sandstorm:    s.sandstorm * (0.5 + 0.5 * wind),
        heat_crackle: s.heat * (1.0 - shelter) * nearness,
        blizzard:     smoothstep(0.5, 1.0, snow.max(s.storm)) * 0.8,
    }
}
```

- **火灾/熔岩/洪水/龙卷风**：由 `hazard_snapshot`/`fx_events` 提供点源位置；按 20×20 格桶聚合并取每桶最强者；`fire_i = clamp(burning_cells_in_bucket / 200, 0, 1)`；`fire_i ≥ 0.5` 用 `wx_fire_large` 否则 `wx_fire_small`；每个点源是一个循环声部（单声道，按距离衰减），最多 2 个火点源 + 1 个熔岩 + 1 个洪水 + 2 个龙卷风同时。
- **混合与释放**：层增益用 2.5 s 平滑（`setTargetAtTime` 等价）；`level ≥ 0.02` 才启动；低于阈值持续 30 s 后释放（1.5 s 淡出）；同时最多 6 路环境层，超出按权重丢弃最低者（Ashfolk `ambience.ts:13-21,141-190`）。循环随机偏移起始点避免同相位叠加（`sound-engine.ts:329-333`）。
- **可选滤波**：相机拉远/洞穴/浓雾时对 `ambience` 总线挂 kira 低通（截止 20 kHz → 1.5 kHz 随 `nearness`/`fog` 补间），模拟“隔层/雾化”听感；默认开启，可在设置关闭。
- **程序化循环配方**（离线 `synth_sfx` 生成，写进 manifest）：

| 循环 | 配方（层） | 滤波/LFO | 循环时长 |
|---|---|---|---|
| 风（轻/强/雪/高空） | 粉噪 + 褐噪 ×2 路；强风加 80–200 Hz 带通共振 | 带通 200–1200 Hz；LFO 0.07–0.25 Hz 调制中心频率与增益（±3 dB） | 20–30 s |
| 雨（小/大） | 白噪高频雨点（6–10 kHz 高通）+ 稀疏脉冲雨滴（随机 2–5 ms 颗粒）+ 低频雨幕（200–500 Hz） | 高通 1.5 kHz + 低频层低通 600 Hz；LFO 0.1 Hz ±1.5 dB | 15–30 s |
| 火（小/大） | 褐噪低通 + 随机爆裂颗粒（30–80 ms 带通 400–1500 Hz）+ 轻微嘶声 | 低通 1.2 kHz；颗粒密度随强度 2→12 个/s | 8–15 s |
| 熔岩 | 褐噪 40–150 Hz + 气泡脉冲（80–200 Hz 上扫） | 低通 300 Hz；LFO 0.2 Hz | 8–15 s |
| 水流/瀑布 | 白噪经 300–2000 Hz 带通 + 粉噪 + 高频水花层 | 带通 500 Hz–2 kHz；LFO 0.15 Hz | 15–25 s |
| 树叶沙沙 | 白噪高频（3–8 kHz）幅度包络随机 | 带通 4 kHz；LFO 0.3 Hz + 阵风包络 | 15–30 s |
| 虫鸣/蝉/蟋蟀 | 正弦脉冲串（蝉 4–6 kHz 调幅；蟋蟀 3–4.5 kHz 短脉冲） | 窄带通；脉冲周期 0.3–0.6 s | 20–40 s |

- 所有程序化循环离线生成后同样走 §2.3 的响度/峰值与 AUD-T05 循环缝检查；**运行时不再合成**，保证跨平台一致与零音频线程风险。

### 5.3 运行时随机化与轻量级物理音

- **随机化**：effects 音高 `playback_rate = 1 + U(-0.05, +0.05)`（Ashfolk `EFFECT_PITCH_SPREAD=0.05`，`sound-engine.ts:12,395-397`）；音量 `±1.5 dB`；变体选择不立即重复（§1.5）；UI/音乐/循环不做音高抖动。
- **轻量物理音 = “材质 × 能量”预渲染网格**：不做运行时 DSP 合成，而是离线生成 6 材质（木/石/金属/血肉/水/叶）× 3 能量（轻/中/重）× 2 变体 = 36 个短音，运行时按事件参数查表并加音高/音量抖动：

| 材质 | 轻（energy<0.33） | 中（0.33–0.66） | 重（≥0.66） | 典型事件 |
|---|---|---|---|---|
| 木 `wood` | `hum_work_hammer` 变体 | `hum_work_chop` | `hum_build_collapse`（木） | 伐木/建造/倒塌 |
| 石 `stone` | 石片轻碰 | `hum_work_mine` | `hum_build_collapse`（石） | 采矿/滚石/倒塌 |
| 金属 `metal` | `hum_combat_block` | `hum_work_anvil` | 金属重击 | 格挡/锻造/攻城 |
| 血肉 `flesh` | `hum_combat_hit`（轻） | `hum_combat_hit`（中） | 重击（低音+撕裂） | 命中/撕咬 |
| 水 `water` | `cr_aquatic_splash`（小） | `cr_aquatic_splash`（中） | `wx_flood_rush` 起音 | 入水/拍水/落水 |
| 叶 `leaf` | `amb_leaves_rustle` 短音 | 树冠晃动 | 倒木 | 穿林/倒树 |

- **脚步**：由步态/距离驱动（1.4 m/s ≈ 11 帧/s，[ART-P] §2.1 与 10 章）；每步触发一次 `hum_footstep_<surface>`（约 2 步/s），同一个人 300 ms 内不重复；`surface` 由所站格 `biome`/雪位/桥面派生。
- **命中与动画对齐**：攻击命中帧（帧 2，[X-RT]/10 章裁决）发 `hum_combat_sword`（挥砍在命中帧前 1 帧）+ `hum_combat_hit`（命中帧）；事件来自 `fx_events`/`AnimEvent`，不靠音频侧计时。
- **何时才升级为运行时合成**：若后续需要“随强度连续变化”的龙息/魔法音，优先离线烘焙 3–5 档强度变体；仍不足时再用 kira 自定义 `Effect`/`Source`（kira 允许实现自定义效果；`oddio::Signal` 仅作参考），并单独过性能/确定性闸门。

### 5.4 离线程序化合成工具链

- **`tools/audio/synth_sfx`**（Rust 单 bin，建议依赖仅 `hound` 写 WAV；纯整数/确定性浮点运算，固定种子 `hash(sound_id, variant)`）：原语含白/粉/褐噪、正弦/锯齿/方波/三角、FM、ADSR 包络、双二阶滤波、音高包络、延迟/混响、比特压碎；输出 48 kHz/16-bit 单声道 WAV；同一 `sound_id` 在任意平台重跑得到逐样本一致文件（纳入 `audio.lock.json` 的 `generator` 字段：`synth_sfx@0.1 seed=…`）。
- **原型期**：允许用 `jsfxr`（Unlicense，GitHub `chr15m/jsfxr`，2026-05-05 仍更新）或 FFmpeg `aevalsrc`/`anoisesrc` 滤镜快速出草稿；定稿一律进 `synth_sfx` 或人工制作，manifest 记录工具与版本。
- **离线编码/归一**：`tools/audio/encode_audio.sh` 调 FFmpeg（构建期工具，不随游戏分发）：`aresample=48000`、单声道化、首尾处理、`ebur128=peak=true` 测量、`volume` 增益、libvorbis（`-c:a libvorbis -q:a 6`）；音乐/环境循环用交叉淡化拼接保证样本级无缝。
- **确定性**：程序化生成只发生在构建期；运行期音频不读取模拟随机数、不因机器不同而生成不同声音。

### 5.5 确定性说明（音频不影响回放）

- **回放等式不变**：`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`（INBOX vol-04/06 口径）；音频资产、manifest、`audio.lock.json` 属**视图资源**，**不得进入 `rule_hash`/`data_hash`**，否则换一个音效就会使旧回放失效；建议单独设 `audio_hash` 仅用于资源锁定/CI（AU-08）。
- **不碰模拟 RNG**：`AudioRng` 独立种子；模拟的 `Sounds` 队列（草案 05 §2.2）只由模拟事件写入，音频不读不写。
- **时间源**：音频只用 `Time<Real>` 与 kira 时钟；暂停/倍率/读档/窗口失焦均不改变模拟结果。
- **可测性**：`NullBackend` 把每帧决策写成 JSONL（`frame, real_ms, sound_id, cell, gain_db, pitch, priority, active_voices, decision`）；同一 `seed + CommandLog + 固定相机脚本` 两次运行必须逐行一致（AUD-T09）；开/关音频的 `world_hash` 必须一致（AUD-T10）；无头基准默认 `--audio-null`。
- **边界**：音频文件本身有损编码（OGG）不追求逐样本可复现；可复现的是**事件流与混音决策**。

### 5.6 静音与可访问性

- **音量设置**：`master / music / effects / ambience / interface` 五档（0–100，默认 80/50/80/70/60，§0.2 第 4 条），`gain = level²`；`M` 静音；设置存 `settings.ron`（不入存档）。
- **声音字幕（Captions）**：所有 `priority ≥3` 或 `caption: Some(_)` 的 `SoundDef` 必须在 `audio_captions.ron` 有中/英文本与方向模板；字幕区显示最近 3 条、每条 3 s；示例：`[雷击 · 东北 · 远]`、`[陨石撞击 · 西 · 近]`、`[龙吼 · 东南 · 中]`、`[城市陷落 · 钟声]`；方向由 `cell` 相对相机位置取 8 向，距离分 近（≤10 格）/中（10–40 格）/远（>40 格）；同 ID 1.5 s 内合并。
- **视觉提示**：priority ≥4 的离屏灾害在屏幕边缘显示方向箭头/脉冲（与 `stg_disaster_warning` 同步）；雷击白闪、地震屏幕震动、陨石轨迹本就在渲染层（10 章/21 章）；静音时所有关键事件仍通过通知、编年史与图标可查。
- **降低突发响度**：设置项“柔和动态/夜间模式”：在主总线挂 kira compressor/limiter（阈值约 -14 dBFS、比率 4:1、启动 5 ms、释放 200 ms [设计]），将瞬态压低约 4–6 dB；默认关闭（保持设计动态）。
- **其他**：可选“单声道输出”（合并 L/R，供单耳/听力辅助）；“关闭音乐/关闭战斗低频”开关；字幕字号 3 档与背景不透明度；色盲无关（声音提示不依赖颜色）；Web 端在 `AudioContext` 被浏览器挂起时显示“点击启用声音”的非阻塞提示。
- **不做**：v1 不做语音朗读/旁白；不把关键规则信息只放在声音里。

---

## 6. 许可与来源

### 6.1 许可白名单（与 [ART-P] §6.5 同口径，音频补充）

| 许可 | 商用 | 可修改 | 署名 | 反 DRM/ShareAlike | 音频处置 | 依据 |
|---|---|---|---|---|---|---|
| **CC0 1.0** | 是 | 是 | 不要求（仍登记） | 无 | **白名单（第一梯队）** | CC0 deed（2026-12-17）：“copy, modify, distribute and perform… even for commercial purposes, all without asking permission” |
| **OGA-BY 3.0/4.0** | 是 | 是 | 必须 | 无（移除反 DRM 限制） | **白名单（第一梯队，须署名）** | [X-AT] §3.1、AT-03（[S54] OGA FAQ）；LPC README 建议 DRM 平台只用 CC0/OGA-BY（[S62]） |
| **CC-BY 4.0** | 是 | 是 | 必须 + 注明修改 + 许可链接 | 无 | **白名单（第二梯队）** | CC-BY 4.0 deed（2026-12-17）；避免 CC-BY 3.0 的反 DRM 条款歧义（[X-AT] AT-03） |
| **CC-BY 3.0-only** | 是 | 是 | 必须 | **含反 DRM 条款** | **不入白名单（显式排除，AA-02）**：实测 OGA 热门音乐 49 条中 15 条仅 CC-BY 3.0 或更差（含 Matthew Pablo 多首）；如需使用须联系作者改 CC-BY 4.0/OGA-BY 3.0 或取得书面豁免（Q-AA-03） | OGA FAQ“不得用于 DRM 分发”原文；[X-AT] §3.1；AA-02 §2.4 |
| **条件白名单（主进程逐包审批，AA-01）** | 视条款 | 视条款 | 视条款 | 视条款 | **条件允许**：Sonniss #GameAudioGDC（EULA v2.0，2026-08-27；商用/修改/免署名；**禁再分发素材包、禁 AI 训练/增强**；只允许人工选定片段经剪辑/EQ/重合成后入包；每文件 `source_id=gdc2024_bundleN`、`license_listed="Sonniss GDC Bundle EULA v2.0"`、`approved_by=main`、`ai_assisted=false`、`notes` 标 `no_redistribute_as_pack; no_ai_training`；保存许可页快照）；Andrew Sitkov Free Music Starter Pack（自定义；商用/免署名/可改/禁转售再分发/无 AI）；Zapsplat Basic（须署名 “ZapSplat”，仅 mp3，仅缺口时评估）；itch SubspaceAudio 400 loops（付费 CC-BY 4.0） | AA-01；Q-AA-01/05；S28/S29/S33/S43/S44/S30 |
| CC-BY-SA 3.0/4.0 | 是 | 是 | 必须 | ShareAlike（传染衍生素材） | **默认禁**（仅独立 mod 包且主进程批准） | [X-AT] AT-03；[ART-P] §6.5 |
| GPL 2.0/3.0（音频素材） | 是 | 是 | 必须 | 衍生同许可 | **默认禁** | 同上 |
| CC-BY-NC / Sampling+ | 否/受限 | — | — | — | **禁**（Freesound 的 Attribution Noncommercial 不得用于商业发行） | Freesound FAQ（2026-12-17） |
| “Royalty-free”自定义包（itch 免费音频包等） | 视条款 | 视条款 | 视条款 | 视条款 | **默认不进白名单**：逐包读正文，仅当明确允许商业游戏、允许修改、无再分发冲突并经主进程批准；Sonniss GDC 已按 AA-01 列条件白名单（见上行） | [X-AT] §3.1–3.3（“免费 ≠ 可商用”） |
| 商业游戏音频（WorldBox、Ashfolk 等） | — | — | — | — | **仅听感参考；禁止下载/解包/截取/转写/重采样/作为 AI prompt** | [ART-P] §0.2 第 1 条；[ASH-A] `sounds/README.md:1-5`（ElevenLabs 生成、版权保留、不可复用） |

### 6.2 来源与工具清单（2026-12-17 核查）

| 来源/工具 | 许可/条款要点 | 用途与限制 |
|---|---|---|
| **Kenney 音频包**（kenney.nl） | 官网支持页：“all game assets on the asset pages are public domain licensed (CC0)… even in commercial projects”；署名非必需；不得单独使用 Kenney logo | 占位/UI 点击/基础打击音的首选 CC0 来源；采用后仍登记 `source_id` |
| **OpenGameArt（OGA）** | 逐素材 CC0 / OGA-BY / CC-BY / CC-BY-SA / GPL 并存；多许可可选其一（优先 OGA-BY 3.0）；须逐页保存许可原文 | 环境循环/音乐/音效；只取白名单许可，逐条留证 |
| **Freesound** | 许可为 CC0 / CC-BY / CC-BY-NC；FAQ（2026-12-17）：上传 AI 生成音频须打 GenAI 标签并在描述注明模型；训练生成式 AI 受许可限制（CC-BY-NC 不得用于商业训练等） | 只取 CC0 与 CC-BY；排除 CC-BY-NC；下载页与作者/许可/URL/日期写入 `SOURCES.csv` |
| **jsfxr**（GitHub `chr15m/jsfxr`） | Unlicense（公有领域）；505★；2026-05-05 更新 | 原型期 UI/合成音草稿；定稿进 `synth_sfx` 或人工重制 |
| **自研 `synth_sfx`** | 项目原创，著作权归项目 | 风/雨/火/水循环、UI、神力、元素生物音的主力；可复现生成 |
| **原创录制/外包** | 合同：著作权转让或独占许可；交付 48 kHz WAV 母带 + 工程文件；不得复用/转售；AI 使用声明；验收按 §2/§7；付款节点 | 签名音（主菜单主题、UI 核心、雷/龙/末日）；合同要点沿用 [ART-P] §6.5 外包条款 |
| **AI 音频服务**（生成式音效/音乐） | 仅草稿/变体；须核对该服务 ToS 允许商业使用与输出归属；不得投喂他人 IP/商业音频；登记 `ai_tools` | 按 §6.4 登记与披露；签名音禁用 |
| **FFmpeg / ffprobe / SoX** | 构建期 CLI 工具（FFmpeg 为 LGPL/GPL 构建）；**不随游戏分发、不链接进二进制** | 离线重采样、归一、编码、`ebur128`/`loudnorm` 测量（FFmpeg 文档 2026-12-17） |
| **黑/灰名单（AA-09，R2 `fix-r2-d`）** | BBC Sound Effects（个人/教育；商用须另购 licence）→ **禁**；FreePD.com（2008–2025 后永久关闭）→ 不可依赖；Pixabay（Cloudflare 未核验、非 CC0、禁独立分发）→ **默认禁**；Purple Planet / Musopen（抓取异常/拦截）→ 待核验；Abstraction Music（先联系+付费支持+部分专辑禁游戏）→ **禁**；Incompetech（CC-BY 4.0）可作 M1 temp（须署名，Q-AA-04 待裁） | 见 §5.4 首选清单；逐条留证，不得以「免费」跳过白名单 |

### 6.3 五步核查法与登记字段（音频版）

① **留证**：抓取素材页/包内 `LICENSE*`/`README*` 到 `assets/audio/licenses/LICENSES/<source_id>/`，记 `source_url/fetched_at/author`；② **读许可**：同时看标准化许可字段与正文（Freesound 看单音页面 License；OGA 看页面 License 段）；③ **过白名单**（§6.1）；④ **登记** `SOURCES.csv` + 生成 `CREDITS.csv`；⑤ **验证**：CI 校验每个外部音频有 `source_id` 且许可 ∈ 白名单、`CREDITS.csv` 含全部 `attribution_text`、发版生成 `THIRD_PARTY_NOTICES.txt`、游戏内 Credits 屏文本包含全部条目（AUD-T13）。

**`assets/audio/licenses/SOURCES.csv` 字段**（与 [ART-P] 一致）：`source_id, asset_paths, title, author, source_url, download_url, fetched_at, license_listed, license_chosen, drm_clause_waived, attribution_text, modified, modification_note, ai_assisted, sha256, snapshot_dir, approved_by, notes`。
**`assets/audio/CREDITS.csv` 字段**：`sound_id, file, author, license, url, modified, attribution_text, source_id`。
**署名格式**：`<asset name> by <author> licensed <license>: <url>`；多作者全列；CC-BY 4.0 必注“是否修改”与许可链接；CC0/OGA-BY 也记录以便审计；发版把 `assets/audio/licenses/` 与 `assets/art/` 合并生成根 `THIRD_PARTY_NOTICES.txt` 与 Credits 屏。

### 6.4 AI 生成音频登记规则（对齐 [ART-P] §6.6 与 Steam/itch 披露）

- **允许**：环境床草稿、非签名音效的变体草稿、无词生物叫声音色草图、噪声层素材；**必须**经人工剪辑/分层/EQ/变调/重合成/混音后再入仓。
- **禁止**：主旋律与 stinger（`mus_menu_overture`、`stg_world_born`、`stg_doom_start` 等）、UI 核心音（`ui_click`/`ui_confirm`/`ui_error`）、闪电/雷/龙吼/末日等签名音使用 AI 直接定稿（必须人工或纯合成原创）；禁止用他人商业游戏音频/角色作为 prompt 或参考音频；禁止用 Freesound CC-BY-NC 素材训练模型。
- **登记字段**（写入 `sound_defs.ron` 的 `credits` 与 `audio.lock.json`）：`ai_assisted: bool`、`ai_tools: ["tool:model@version"]`、`ai_prompt_digest`（哈希摘要，不存全文）、`ai_date`、`human_edit_note`（如“重合成 60%、分层、EQ、重剪 40%”）、`ai_reviewer`；签名音额外 `human_original: true`。
- **比例红线**：AI 直接产出入包音频条目 ≤**30%**（按入包文件计数；music 按曲目/分钟计；与美术 M-26 同口径），`audio_report` 输出比例；签名音 0% AI。
- **披露与留痕**：保留“AI 草稿 → 人工定稿”两版与修改说明；发行时在 Steam 内容调查表“Generative AI Content”的音频项与 itch 页面按实际填报；规则同步写入 25 章与发布检查单（AU-14）。

### 6.5 credits 模板

```csv
# assets/audio/CREDITS.csv（示例行）
sound_id,file,author,license,url,modified,attribution_text,source_id
ui_click,sfx/ui/ui_click_1.wav,新世界盒音频组 (原创),Project-Owned,internal,false,原创合成：新世界盒音频组,orig_2026_ui
amb_birds_forest,ambience/amb_birds_forest_1.ogg,Example Author,CC0 1.0,https://example.org/sound/123,true,"Birds Forest Loop by Example Author (CC0 1.0): https://example.org/sound/123（已剪辑、重采样 48 kHz、响度归一）",freesound_123
mus_peace_dawn,music/mus_peace_dawn/full.ogg,Example Composer,OGA-BY 3.0,https://example.org/music/45,true,"Peace Dawn by Example Composer licensed OGA-BY 3.0: https://example.org/music/45（已重新编曲/混音）",oga_45
```

游戏内 Credits 屏（“音频”分节）示例：

```text
音频 / Audio
- 原创音乐与音效：新世界盒音频组（合成/采样/原创录制）
- “Birds Forest Loop” by Example Author — CC0 1.0 — https://example.org/sound/123（已剪辑）
- “Peace Dawn” by Example Composer — OGA-BY 3.0 — https://example.org/music/45（已修改）
- 完整第三方许可清单见 THIRD_PARTY_NOTICES.txt
```

---

## 7. 验收与测试

### 7.1 测试清单（AUD-T01…AUD-T24）

> **实现与测试现状（R2 `fix-r2-d`，2026-12-18）**：数据层 `wb_render::audio`（`game/crates/wb_render/src/audio/`，i6-audio 已落盘）已实测 AUD-T06/T07/T09/T16/T22 等数据层项（见 `game/docs/I6_AUDIO_REPORT.md`）；真后端（`wb_app::audio::KiraBackend`）与资产管线 AUD-T02–T05/T11–T14/T17–T21/T23/T24 仍未实现/未测；26 §2.2 与 14 §1.3 登记的全部 AUD-T 仍标 `[未运行]`，**不得把数据层结果写成整机音频通过**。

| 编号 | 名称 | 方法 | 通过标准 | 闸门 |
|---|---|---|---|---|
| AUD-T01 | `event_coverage` | 从 `wb_api`/`wb_data` 枚举 `FactKind`/`CueKind`/`PowerOp`/`ChronKind`/`HazardKind`/`WeatherKind`/`AnimEvent`；对照 `sfx_map.ron` 的映射与 `silent(reason)` | 100% 分类；未分类 = 失败 | CI（PR） |
| AUD-T02 | `asset_existence` | 扫描 `sound_defs.ron`/`sfx_map.ron`/`music_states.ron`/`ambience_map.ron`/`species.ron.audio` 与文件系统、`audio.lock.json` 三方比对 | 每个 `SoundId` 有文件；每个文件被引用；无孤儿；sha256 一致 | CI（PR） |
| AUD-T03 | `format_spec` | ffprobe/symphonia 逐文件检查 | 48 kHz；声道符合类别；位深/编码符合 §2；**`codec_name == "vorbis"`**（kira 0.12.6 无 opus，OGG 一律 Vorbis，AA-05）；时长在类别范围 | CI（PR） |
| AUD-T04 | `loudness_peak` | `ffmpeg ebur128=peak=true`（一次性音补 0.4 s 静音取最响 M；音乐/循环取 I） | 各组 LUFS 在目标 ±1 LU；真峰值 ≤ -1 dBTP；结果缓存进 manifest | CI（PR，按 sha256 缓存） |
| AUD-T05 | `loop_seam` | 循环类：首 50 ms 与末 50 ms RMS 差；首尾零交叉/最大跳变；分层曲全部 stem 采样数 | RMS 差 ≤1.5 dB；无 >0.2 FS 的单样本跳变（归一后）；stems 等长（差 0 样本） | CI（PR） |
| AUD-T06 | `concurrency_limit` | NullBackend 脚本同帧注入 500 个不同事件（含高优先级） | 活跃一次性声部 ≤24；每 ID ≤ `max_concurrent`；高优先级保留；无 panic | 单元/集成 |
| AUD-T07 | `rate_limit_speed` | 100× 模拟跑 60 s 真实时间，含战争+灾害 | 世界一次性声部 ≤24 个/s；合并生效；`audio_dropped_total` 有记录不溢出 | 集成 |
| AUD-T08 | `variant_random` | 1000 次抽取 | ≥3 变体不立即重复；2 变体重复率 ≤35%；音高 ∈ ±spread；增益抖动 ≤±1.5 dB | 单元 |
| AUD-T09 | `null_event_determinism` | 同 seed+CommandLog+固定相机脚本跑两次 `--audio-null` | JSONL 逐行一致；移动相机不改变世界 `Fact` 流 | CI |
| AUD-T10 | `audio_off_on_hash` | 同一夹具分别以音频开启（Null 或真设备）与 `--audio-null` 运行 | `world_hash`、回放结果逐字节一致 | CI |
| AUD-T11 | `cpu_budget` | `wb_audio_bench`：24 声部 + 6 环境循环 + 分层音乐，i7-12700H [待实测] | 主线程 `audio_director_ms_p95 ≤ 0.2 ms/帧`；混音线程 ≤3% 单核 | 基准（周） |
| AUD-T12 | `memory_budget` | 同上记录解码/流缓冲/RSS | 解码 SFX ≤16/32/48 MiB（low/med/high）；流缓冲 ≤10 MiB；音频 RSS ≤32/56/88 MiB | 基准（周） |
| AUD-T13 | `license_credits` | `check_audio --licenses` | 外部文件 100% 有 `source_id` 且许可 ∈ 白名单；`CREDITS.csv` 含全部署名；`THIRD_PARTY_NOTICES.txt` 与 Credits 屏文本测试通过 | CI + 发版 |
| AUD-T14 | `ai_registration_ratio` | `check_audio --ai` | 每个 `ai_assisted=true` 有工具/日期/人工修改说明/审核人；签名音 0% AI；总 AI 直接条目 ≤30% | CI + 发版 |
| AUD-T15 | `mute_accessibility` | UI 自动化/手动 | 静音 100 ms 内全总线归零；字幕对 `caption` 音出现且含方向；设置持久化 | 集成 + 手工 |
| AUD-T16 | `music_state_machine` | 单元测试输入合成快照序列 | 不早于 `min_dwell` 切换；优先级/滞回正确；交叉淡化；stem 增益 ∈[0,1]；stinger ducking 生效 | 单元 |
| AUD-T17 | `no_device_fallback` | 无音频设备/无头/CI 启动；44.1 kHz 与 48 kHz 设备冒烟 | 初始化失败自动回退 NullBackend 并告警；游戏可运行；音高/时长正确 | 集成 + 手工 |
| AUD-T18 | `web_audio_smoke` | Chromium/Playwright：点击解锁、切后台、四总线、24 声部上限 | `AudioContext.state=running`；隐藏即 `suspended`；无 console error | CI（Web 原型） |
| AUD-T19 | `caption_coverage` | 扫描 `priority ≥3` 或 `caption` 的 `SoundDef` 对照 `audio_captions.ron` | 中/英 key 100% 覆盖；无空串 | CI（PR） |
| AUD-T20 | `soak_stability` | 10 min 真实时间 @10×（战争+灾害+天气） | 声部数回到基线；无句柄泄漏；内存波动 ≤5%；无爆音日志 | 基准（周） |
| AUD-T21 | `preload_budget` | 冷启动到首音 | 启动解码 ≤8 MiB；首音 ≤1.5 s（开发机）；加载期间主线程无 >16 ms 卡顿 [待实测] | 基准（周） |
| AUD-T22 | `bus_gain_defaults` | 单元测试 | 默认值与 `gain=level²` 正确；master 静音；`settings.ron` 往返一致 | 单元 |
| AUD-T23 | `event_latency` | NullBackend 记录 cue 帧与播放帧 | UI/effects ≤1 帧（60 FPS 下 16.7 ms）；雷声延迟 = `dist×4/343` ±1 帧 | 单元/集成 |
| AUD-T24 | `audio_lock_gate` | CI 比较 `audio.lock.json` | 新增/修改/删除音频必须显式 `make audio-accept` 更新 lock 与报告，否则失败 | CI（PR） |

### 7.2 性能预算（音频侧，[估算/待实测]）

| 项 | low | medium | high | 测量方式 |
|---|---|---|---|---|
| 主线程 `AudioDirector` | ≤0.2 ms/帧 P95（三档同） | 同左 | 同左 | `wb_audio_bench` 帧时采样 |
| 混音线程 CPU（kira/cpal） | ≤2% 单核 @16 声部 | ≤3% 单核 @24 声部 | ≤4% 单核 @24 声部 + 效果 | 进程 CPU 采样 |
| 一次性声部峰值 | 16 | 24 | 24 | 运行时计数器 |
| 环境循环 / 音乐流 | ≤4 / ≤4 | ≤6 / ≤6 | ≤6 / ≤6 | 运行时计数器 |
| 解码 SFX 缓存 | ≤16 MiB | ≤32 MiB | ≤48 MiB | 内存计数 |
| 流式缓冲（音乐+环境） | ≤6 MiB | ≤10 MiB | ≤10 MiB | 内存计数 |
| 音频总 RSS 增量 | ≤32 MiB | ≤56 MiB | ≤88 MiB | 进程 RSS 差分 |
| 冷启动首音 | ≤1.0 s | ≤1.5 s | ≤1.5 s | 启动打点 |
| 入包磁盘 | ≤24 MB | ≤56 MB | ≤112 MB | `du`/manifest |

> **与 PERF_BUDGET 的关系**：音频不计入模拟 tick 的 4 ms 预算（[EV-P] §3.1），但它是视图线程与内存的净增量；13 章内存表应新增“音频（解码+流缓冲）”一行，验收以本表为准（AU-09）。

### 7.3 测试工具与 CI 流程

- `make audio-check`：静态检查（AUD-T01/02/03/05/13/14/19/24，秒级，PR 必跑）。
- `make audio-test`：`cargo test -p wb_app audio`（NullBackend 单元/集成：AUD-T06/08/09/16/22/23）。
- `make audio-bench`：`wb_audio_bench`（AUD-T11/12/20/21，周跑，产出 `audio_report.json` + `audio_report.html`）。
- 夜间全量：AUD-T04 响度全检（缓存失效时）、AUD-T17 真机/无声卡、AUD-T18 Web 冒烟、AUD-T07 100× 限频。
- `make audio`：`validate → encode → manifest/lock → report` 一键重建；`make audio-accept` 仅由 owner 在评审后更新 lock。

### 7.4 手工验收清单（发布前）

1. **混音平衡**：默认音量下 1× 游玩 15 min，音乐不压对白式 UI 提示，雷/陨石/龙吼能“吓一跳但不刺耳”；四总线分别拉到 0 检查互不串扰。
2. **重复疲劳**：连续 5 min 砍树/采矿/脚步/和平歌单，无明显机械重复（变体/音高/休止生效）。
3. **循环缝**：所有环境循环戴耳机听 3 个循环周期，无“咔哒”与可辨接缝。
4. **字幕/静音**：全静音游玩 10 min，关键事件（宣战、灾害预警、城市陷落、末日）均可通过字幕/通知/编年史获知；字幕不遮挡主要 UI。
5. **设备**：48 kHz 与 44.1 kHz 输出设备、蓝牙耳机（高延迟）、无音频设备、切换默认设备各冒烟一次。
6. **Web 原型**：首次点击后有声；切后台停、回前台恢复；移动端不报错。
7. **许可/AI**：抽 10 个外部音频回溯 `SOURCES.csv` 与许可原文；Credits 屏与 `THIRD_PARTY_NOTICES.txt` 一致。

---
## 8. 分阶段音频制作计划（M0–M6）与工作量估算

> 里程碑编号与 [ART-P] §8、草案 16 章对齐；工时 `[估算，±50%]`，按 1 名全职 ≈40 h/周 × 80% 有效；并行按人数线性折算（管线/评审/混音不可压缩）。出口条件以 `audio_report.json/html` + AUD-T 闸门为准。

| 阶段 | 目标（出口条件） | 新增内容量 | 工时（h） | 优先级 | 并行/依赖 |
|---|---|---|---:|---|---|
| **M0 管线奠基**（1–2 周） | `assets/audio/` 目录树 + `sound_defs/sfx_map/music_states/ambience_map` schema + `check_audio`/`encode_audio`/`synth_sfx` 骨架 + 4 总线 + 24 声部管理器 + `NullBackend` + 占位音（UI 6、神力 6、脚步 3、环境 2）；AUD-T01/02/06/09/10/22 可跑；`audio.lock.json` 就绪；02 章 feature 约束落地 | 约 20 个占位 WAV（合成） | 60–100 | P0 | 依赖 02 章 crate/feature；R4 工程 |
| **M1 垂直切片** | `AudioDirector` + `KiraBackend` + `SfxMap` 接通 M1–M3 里程碑事件（投放/工作/建造/基础天气）；字幕（priority ≥3）；3 首音乐（`mus_menu_overture`、`mus_peace_dawn`、`mus_genesis_awakening`）+ `stg_world_born`；4 层环境（风轻、草甸鸟、森林鸟、溪流） | 40–60 条 SFX（UI 20、人类 15、通用生物 8、神力核心 10） | 140–220 | P0 | 依赖 M1 渲染/事件帧；`fx_events` |
| **M2 世界可读** | 13 天气/16 环境层混合（§5.2）+ 天气与灾害循环（雨/风/火/熔岩/洪水/地震/龙卷风/蝗群等）+ 音乐状态机（Peace/War/Cataclysm 基础，子曲与淡入淡出）+ 文明音 12；AUD-T04/05/07/16 可跑 | 累计 100–120 条 SFX；6 首音乐；10 层环境；5 条 stinger | 200–320 | P0 | 依赖 21 章天气/灾害 `Cue` 与 `weather_snapshot` |
| **M3 内容扩展** | 50 个特定生物音（先做 25 个高频种）；剩余神力（doom/祝福/诅咒/神器）；人类 31 条补齐；分层 stems（War/Peace/Cataclysm 3 首）；强度参数与 ducking；14 层环境；AUD-T19 字幕全覆盖 | 累计 150–170 条 SFX；10 首音乐（3 首分层）；14 层环境；8 条 stinger | 260–420 | P1 | 依赖 20 章 `species.ron audio` 字段；21 章末日事件 |
| **M4 规模化** | 50 个特定生物音补齐；全量 238 条（或 high 档 190 条）SFX；16 首音乐 + 10 条 stinger；6 首分层；19 层环境；可选曲（`mus_arcade_whimsy`/`mus_sorrow_famine`/`mus_peace_night`）；Web 原型后端对齐（可选） | 累计 190–238 条 SFX；16 首音乐 + 10 stinger；19 层环境 | 300–480 | P1 | 可与美术 M3/M4 并行；外包启动 |
| **M5 打磨与高档** | 全量响度重母带、循环缝复检、混音平衡（四总线）、stinger ducking/主总线 compressor、单声道/柔和动态开关、设备冒烟（48k/44.1k/蓝牙/无声卡）、性能调优 AUD-T11/12/20/21；外包返修 | 以返修为主（新增 ≤10 条） | 150–260 | P2 | 依赖 13 章基准与真机 |
| **M6 发布收口** | `CREDITS.csv`/`THIRD_PARTY_NOTICES.txt`/Credits 屏测试；Steam/itch AI 披露表；许可终审；`audio-v1.0` 标签与 `audio.lock.json` 冻结；Mod 音频规范页；AUD-T13/14/17/24 通过；长稳测试 | 返修/补漏 | 60–120 | P0 | 全章出口 |
| **合计** | 238 条 SFX + 50 特定生物 + 16 首音乐 + 10 stinger + 19 环境层 + 工具/CI | — | **1,170–1,920 h** | | 1 人全职约 7–12 个月；作曲 + 音频工程 2 人并行约 4–6 个月 |

- **角色拆分（[估算]）**：音频工程（Rust：`AudioDirector`/`KiraBackend`/`NullBackend`/`synth_sfx`/CI 工具/基准）≈30–35%；作曲与声音设计（音乐 16 首 + stinger + 环境/音效设计/混音）≈50%；QA/许可/AI 登记/发布 ≈15%。
- **降级/裁剪顺序**（预算不足从后往前砍）：① 可选曲（`mus_arcade_whimsy`、`mus_sorrow_famine`、`mus_peace_night`）并入相近曲目；② 分层曲目 6→3→0；③ 特定生物音 50→25（其余走 16 条通用音）；④ SFX 变体 3→2→1；⑤ 环境层 19→14→9；⑥ 码率 q6→q5→q4；⑦ 长音效改 OGG 降码率。
- **不可砍（P0 底线）**：四总线 + 24 声部 + 事件驱动管线 + `sfx_map.ron` 覆盖 + 字幕/静音可玩 + 许可/AI 登记 + AUD-T01/02/04/09/10/13 + M1 的 3 首音乐与核心 UI/人类/神力音。

---

## 9. 建议决策、对蓝图 10/25 章的修改建议与开放问题

### 9.1 建议决策（D-AUD-01…12，主进程确认后写入 25 章/02 章）

| 编号 | 建议决策 | 备选与不采用理由 | 重访信号 |
|---|---|---|---|
| D-AUD-01 | 首选 `bevy_kira_audio 0.27.1` + kira 0.12，关闭 Bevy `audio` feature；备选内置 `bevy_audio` | oddio 停更、裸 kira 胶水重复、cpal 自研违背不重复造轮子 | kira/bevy_kira_audio 停更或 Bevy 官方音频重写成熟 |
| D-AUD-02 | 四总线（ambience/effects/interface/music）+ master；默认 80/70/80/60/50；`gain=level²` | 三总线无法独立压低环境/UI；线性增益听感不平 | 试听发现 UI 过响/环境过闷 |
| D-AUD-03 | 一次性声部硬上限 24；权重 `(priority+1)×heard`；40 ms 抢占淡出；80 m 桶合并；令牌桶 12→24/s | 不限并发会叠音削波；限得太死则大战无声 | 大规模战争实测丢音过多/过吵 |
| D-AUD-04 | 资产统一 48 kHz；短 SFX WAV 16-bit 单声道、长音/循环/音乐 OGG Vorbis、母带 FLAC 存 `src/` | 44.1 kHz 亦可，但设备/录屏多为 48 kHz；MP3 不必要 | 设备兼容性问题或包体超预算 |
| D-AUD-05 | 响度目标：音乐 -18 LUFS-I、一次性 -22（UI -27、长音 -18）、循环 -26、环境 -28；真峰值 ≤ -1 dBTP | 全按广播 -23 LUFS 会整体偏小；过高则削波 | 试听/真机混音校准 |
| D-AUD-06 | 事件驱动：`sfx_map.ron` 单一映射 + `--audio-null` JSONL + 100% 事件分类 | 在代码里散落 `match` 映射难校验、易漏 | 映射表过大影响可读性时按类别拆分 |
| D-AUD-07 | 音频 RNG 独立；音频资产与 lock 不进 `world_hash`/回放；单列 `audio_hash` | 若把音频放进 `data_hash`，换音效会使旧回放失效 | 12 章确定回放等式时确认 |
| D-AUD-08 | 环境声 = 离线预渲染无缝循环 + 运行时参数化增益混合（v1 不做运行时 DSP 合成） | 运行时合成省磁盘但增 CPU/跨平台不一致风险 | 需要连续强度变化且烘焙档位不足时 |
| D-AUD-09 | 音乐 9 状态机 + 16 曲 + 10 stinger + 6 首分层；Peace 歌单休止 20–40 s；状态切换 3–5 s 交叉淡化 | 只做昼夜歌单（Ashfolk）缺战争/灾厄/神话表达 | 分层收益不明显时降到 3 首 |
| D-AUD-10 | 许可白名单 CC0/OGA-BY/CC-BY 4.0；AI 仅草稿、签名音 0% AI、AI 直接条目 ≤30% 并披露 | 完全禁 AI 成本高；放开 AI 有合规/版权风险 | 发行平台政策变化 |
| D-AUD-11 | 可访问性：priority ≥3 字幕（方向+距离）、离屏灾害视觉提示、柔和动态、单声道输出、静音可玩 | 只做音量滑条不满足无障碍 | 无障碍评审反馈 |
| D-AUD-12 | 三档包体 ≤24/56/112 MB；运行时音频内存 ≤32/56/88 MiB；启动首音 ≤1.5 s | 全量解码简单但内存翻倍 | 实测超预算或包体受限 |

### 9.2 对蓝图 10/25 章及相邻章的修改建议（AU-01…AU-20）

| 编号 | 目标章 | 建议修改 | 依据 |
|---|---|---|---|
| AU-01 | 10 章（§6/新增 §7 音频小节） | 写入“音频在 `wb_app::audio`、只读快照/事件、真实时间、四总线、24 声部、不随倍率变调、不写世界”；10 章不展开资产清单，只放接口与约束 | 草案 00:26、02:84；[T19] S6；本方案 §0–§1 |
| AU-02 | 02 章（§1.2/§2.3/§6） | `bevy` 用 `default-features=false` 去掉 `audio`；`bevy_kira_audio = "=0.27.1"` features `["ogg","flac","wav","spatial","settings_loader"]`；CI 断言 `cargo tree` 无 `bevy_audio`/`rodio`；17 章把 `bevy_kira_audio` 由“未核对”改为“已核对（2026-12-17，Bevy 0.20 ↔ 0.27）” | 草案 02:46-47,50,119；[X-RA]:418-419,562；crates.io 核查 |
| AU-03 | 25 章（范围与结构） | 25 章扩为“美术与音频素材规格与管线”或新增音频附录：§2 资产规格（音乐/SFX/环境/UI、48 kHz、LUFS、变体/音高）、§2.5 三档预算、§6 目录与工具、§7 AUD-T 验收、§8 M0–M6 音频行 | 本方案 §2/§7/§8；[ART-P] §6.1 |
| AU-04 | 25 章/02 章（目录与台账） | 采用 `assets/audio/{src,music,sfx,ambience,data,licenses}` + `tools/audio/`；`SOURCES.csv`/`CREDITS.csv` 与美术同 schema、发版合并 `THIRD_PARTY_NOTICES.txt`；`audio.lock.json` 类比 `art.lock.json`；二进制入 LFS | [ART-P] §6.1,§6.5,§6.7；本方案 §2.1,§6.3 |
| AU-05 | 20 章（`species.ron`） | 增加 `audio: { call: SoundId, fallback_tag: small/medium/large/giant/bird/aquatic/swarm/undead/elemental/dragon/divine, pitch: [f32;2], aggression: u8, caption_key }`；`wb_data::validate()` 校验 `call` 存在且无孤儿；148 候选默认映射到 16 条通用音，50 个指定专属音 | [R-CR] §6.3；本方案 §4.C/§4.D |
| AU-06 | 21 章（天气/灾害/神力/末日） | 写入 `WeatherKind`/`HazardKind`/`HazardPhase`/`PowerOp`/`Doom` → `sfx_map.ron`/`ambience_map.ron` 的对应表（本方案 §4.B/§4.G/§5.1–5.2）；`Warning`→stinger+字幕，`Active`→循环，`Ended`→停循环；雷声距离延迟 `dist×4/343 s` | [R-WX] §2.2,§3.1,§4.2,§5.7；本方案 §5.1 |
| AU-07 | 05 章/12 章（两套响度） | 明确区分模拟听觉（`Sounds`/`SoundKind`/`loudness` 整数传播步数，入档、影响 AI）与播放音频（视图浮点、不入档）；`SoundKind` 放 `wb_api`；播放系统不写 `Sounds`；05 §2.2 的表为模拟唯一来源 | 草案 05:91-120；本方案 §0.3,§5.5 |
| AU-08 | 12 章/13 章（确定性与回放） | 回放等式与 `world_hash` 排除音频资产/`audio.lock.json`；单列 `audio_hash` 仅用于资源锁定；`--audio-null` 测试模式；视图 RNG 盐 `SaltTag::Audio`；无头基准默认无声；开/关音频 `world_hash` 一致用例 | 草案 12:55；本方案 §5.5；AUD-T09/T10 |
| AU-09 | 13 章（性能/内存表） | 新增“音频”行：主线程 `AudioDirector` ≤0.2 ms/帧 P95、混音线程 ≤3% 单核 @24 声部、音频 RSS ≤32/56/88 MiB、入包 ≤24/56/112 MB；不计入模拟 tick 4 ms 预算 | [EV-P] §3.1,§3.7；本方案 §7.2 |
| AU-10 | 19 章/10 章（S6 细化） | 把 S6 从一句话细化为：四总线默认值、`gain=level²`、权重 `(priority+1)×heard`、距离衰减公式、pitch ±0.05、40 ms 抢占、80 m 桶、24 声部、真实时间、环境 7×7 采样与 2.5 s/30 s/1.5 s 常量 | [T19]:523；[ASH-A] `sound-engine.ts`、`voices.ts`、`ambience.ts`；本方案 §1.5,§5.2 |
| AU-11 | 11 章（UI 设置与字幕） | 设置面板新增音频页（5 音量、静音、字幕开关/字号/背景、柔和动态、单声道、关闭音乐）；字幕区最多 3 行 × 3 s；`M` 静音；Credits 屏增加“音频”分节 | 本方案 §5.6,§6.5；[T19] S7 |
| AU-12 | 10 章/20 章/25 章（事件帧） | `AnimEvent`/`fx_events` 的 `sfx` 以 `sfx_map.ron` 的 `anim_events` 为权威（命中帧、放箭帧、挥砍前 1 帧等）；`events` 元数据只保留 `frame`/`kind`，避免两处维护 | [X-RA] §5.6（`:306-333`）；本方案 §5.1,§5.3 |
| AU-13 | 06/07/08 章（人类/文明事件） | 把本方案 §4.E/§4.F 的 `hum_*`/`civ_*` 映射写入各章事件/编年史节或引用 `sfx_map.ron`；`ChronKind` 的 WarDeclared/PeaceSigned/CityFallen/Founding/TechDiscovered/FaithFounded/Migration 等与 `civ_*`/`stg_*` 一一对应 | [R-HC] §4.8；本方案 §4.E/§4.F/§3.3 |
| AU-14 | 25 章/发布清单（AI 披露） | 25 章 §6.6 扩为“AI 生成素材登记（图/音）”：音频字段 `ai_tools/ai_prompt_digest/ai_date/human_edit_note/ai_reviewer`、签名音 0% AI、总 AI 直接条目 ≤30%、Steam/itch 披露表 | [ART-P] §6.6；本方案 §6.4；Freesound FAQ（GenAI 标签） |
| AU-15 | 26 章（验证用例集） | 把 AUD-T01…AUD-T24 纳入 V4 用例；`make audio-check/test/bench` 作为 CI 入口；`audio_report.json/html` 作为出口物 | 本方案 §7；[ART-P] §7 同类做法 |
| AU-16 | 16 章（路线图） | 草案 16:317-321 的“程序化音效”细化为音频 M0–M6 里程碑与出口条件；M1 垂直切片含 3 首音乐 + 40–60 SFX；M14 打磨对应音频 M5–M6 | 草案 16:317-321；本方案 §8 |
| AU-17 | 14 章（联机） | 音频纯本地/视图层：不参与锁步校验、不广播音频事件；各端从同步后的 `Fact` 各自派生声音；音量/字幕/语言为本地设置；回放/观战同理 | D-04；本方案 §0.2 第 1 条、§5.5 |
| AU-18 | 23 章（Mod） | 音频 Mod 命名空间 `mods/<mod_id>/audio/...`、`SoundId` 前缀 `mod.<mod_id>.*`；缺失回退 Null + 警告不崩溃；Mod 音频同样过许可/AI 登记；默认不覆盖核心签名音 | [ART-P] §0.2 第 1/9 条；本方案 §6 |
| AU-19 | 24 章（LLM 叙述层） | v1 不做 TTS/语音叙述；若后续加入，按 AI 生成音频登记 + 字幕优先 + 可关闭；叙事文本与音频解耦（文本先于音频） | 本方案 §2.4,§6.4；Q-AU-06 |
| AU-20 | 10 章/25 章（可访问性） | 把声音字幕、离屏灾害方向提示、柔和动态、单声道输出、静音可玩性纳入可访问性规格与发布门（与 [T19] S7 六视口/对比度并列） | 本方案 §5.6；[T19] S7 |

### 9.3 开放问题（Q-AU-01…Q-AU-10，建议主进程裁决/写入 INBOX）

| 编号 | 问题 | 建议默认 | 影响 |
|---|---|---|---|
| Q-AU-01 | 音频规格放在 25 章附录还是独立成章？ | 25 章扩为“美术与音频素材管线”，本文件作为音频附录/施工种子 | 25 章字数与 R1 排期 |
| Q-AU-02 | 音乐 -18 LUFS-I、一次性 -22 是否合适（Ashfolk 为 -20/-24）？ | 先用 -18/-22，M1 试听校准后可回调 | 响度闸门阈值 |
| Q-AU-03 | 分层曲目 6 首（high）是否值得？ | M3 先做 3 首（War/Peace/Cataclysm）验证收益，再决定是否扩到 6 | 包体（约 ±15 MB）与工作量 |
| Q-AU-04 | 50 个特定生物音是否与 20 章首版物种（T0 40 种）对齐？ | 优先覆盖 T0 物种（本方案 50 个中约 18 个为 T0；可按 20 章定稿调整名单） | 外包/工作量 |
| Q-AU-05 | AI 生成音频用于非签名音效（≤30%）还是完全禁止？ | 允许草稿+人工重制并登记，签名音 0% AI | 成本 vs 合规 |
| Q-AU-06 | 是否/何时引入 TTS 旁白（24 章 LLM 叙述层）？ | v1 不做；v2 评估，须字幕优先与登记 | 24 章、本地化、包体 |
| Q-AU-07 | 是否保留可选曲（`mus_arcade_whimsy`、`mus_sorrow_famine`、`mus_peace_night`）？ | 保留在曲目表，按预算裁剪 | 音乐工作量 |
| Q-AU-08 | 截图回归是否固定音频相位？ | 不固定；截图回归默认 `--audio-null`，只断言音频事件流 | 10 章截图回归、AUD-T09 |
| Q-AU-09 | 音乐/环境外包比例与预算？ | 签名音乐 2–3 首原创外包 + 其余内部/采样；M4 前启动外包 | 成本、M0–M6 排期 |
| Q-AU-10 | 浏览器原型是否纳入主线验收（长期支持 Web 构建）？ | 仅原型验收（AUD-T18）；桌面为主 | 02 章目标平台、WebBackend 维护 |

---

## 10. 证据锚点、来源与交接

### 10.1 内部锚点（路径:行号）

| 锚点 | 要点 |
|---|---|
| `synthesis/blueprint/ext-research-rendering-animation.md:20,49,416-421,446,561-562` | `bevy_kira_audio` 0.25.0/0.27.1、kira 0.12.1、MIT/Apache、477★、59.4 万下载；必须关闭 Bevy `audio` feature；格式/通道/补间/滤波/RON；内置 `bevy_audio`（rodio 0.20/0.22）；音频时钟用真实时间、高倍率限频合并；RD-09 要求写明版本与 feature 约束 |
| `synthesis/themes/19-rendering-ui-god-tools.md:523` | S6 音频总线与语音上限：4 总线、24 voices、pitch ±0.05、80 m 桶、真实时间不随倍率变调；工作量 2–3 人日 |
| `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md:418-450,492-507,558-576` | `assets/` 目录约定（`audio/` 标“非本章范围”）；许可白名单/五步核查/`SOURCES.csv` 字段/外包要点/AI 登记规则；M0–M6 美术分期与降级顺序 |
| `synthesis/blueprint/PERF_BUDGET.md:121-134,201-208` | 三档内存上限（≤192 MiB/≤512 MiB/≤1 GiB）与“内存不是瓶颈，压力在单步算力/存档/渲染”；三档/压力档表；过程指标 |
| `synthesis/blueprint/research-weather-disaster-powers.md:149-207,271,423-470,826-903,1176-1202` | 13 种 `WeatherKind` 与默认参数；`Cue::Weather(kind)`；`HazardKind`/`HazardPhase`/`Hazard` 字段；`PowerOp` 能力清单（地形/天气/灾变/投放/信仰/末日）；`DoomRun` 状态机与 `Fact::DoomStarted/DoomEnded` |
| `synthesis/blueprint/research-content-creature-rules.md:832-1041` | 148 个候选生物清单（A–K 11 类，含 14 龙/海怪、8 神祇、6 模板），本方案 50 个特定生物音取自其中 |
| `synthesis/blueprint/research-humans-labor-civ-economy.md:203-212,793-818` | 人生事件/里程碑；`ChronicleEntry.kind`（`ChronKind`：Founding/RealmFounded/WarDeclared/PeaceSigned/Battle/CityFallen/TechDiscovered/FaithFounded/GreatFamine/Plague/Disaster/Migration/Extinction 等） |
| `从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:26,104` | “渲染、UI、音效、镜头、帧率永远不得改变模拟结果，也不得消耗模拟的随机数”；Bevy 0.18 仅作视图层（含音频） |
| `草案/01-需求与约束.md:111` | SHOULD：音效（程序化合成优先） |
| `草案/02-技术栈与架构.md:46-47,50,58,84,119` | 方案 A：`bevy = "=0.20.1"` + `bevy_kira_audio 0.27.1`；版本规则（精确锁、升级重跑基准）；无 unsafe；`wb_app` 含音频；视图依赖表 |
| `草案/05-生物与神话生物AI.md:91-120` | 声音是事件不是场：`Sounds` 队列、`SoundKind` loudness、有界 Dijkstra 传播、到达步/位置误差；与本方案“播放音频”区分 |
| `草案/12-确定性存档与重放.md:55,72,159` | 浮点白名单只限生成期；“显示/渲染/音频/相机/插值不…”；`Event` 阶段发布事实；阶段枚举 |
| `草案/16-里程碑路线图.md:317-321` | M14 打磨：美术圣经、音效、发布包；“程序化音效；性能回归；安装包/单二进制 + assets” |
| `草案/17-参考资料与学习清单.md:22` | `bevy_kira_audio` 条目“未核对”（本方案已核对，见 AU-02） |
| `repos/01-ashfolk/src/audio/sound-engine.ts:6-16,27-34,88-90,92-118,120-131,216-234,282-300,329-333,366-418,482-514` | 24 voices、0.01 阈值、40 ms 抢占淡出、±0.05 pitch、4 总线、默认电平、`gain=level²`、`PannerNode` inverse/equalpower、总线平滑、手势解锁、`visibilitychange` 挂起、变体+循环随机偏移、权重抢占实现 |
| `repos/01-ashfolk/src/audio/voices.ts:1-33` | `ROLLOFF=1`；`heardLoudness` 公式；`weightOf=(priority+1)×loudness`；`voiceToReplace` |
| `repos/01-ashfolk/src/audio/sound-variations.ts:3-35` | 变体选择：≥3 不立即重复；2 变体 25% 重复 |
| `repos/01-ashfolk/src/audio/sound-catalog.ts:1-525` | 四总线 `SoundDefinition`（bus/files/priority/referenceDistance/volume）、约 70 个音效/环境层/5 组音乐 |
| `repos/01-ashfolk/src/audio/ambience.ts:13-21,63-117,119-139,141-190` | 7×7 采样、reach 0.4×视距 clamp 40–1200 m、2.5 s 平滑、0.02 启动阈值、30 s 释放、1.5 s 停淡、`AmbienceMixer` |
| `repos/01-ashfolk/src/audio/ambience-levels.ts:32-76` | daylight/dawn/seasonLife 与 15 层权重公式（wind/rain/snow/nearness/height/shelter/life 等） |
| `repos/01-ashfolk/src/audio/music-player.ts:5-12,14-31,60-118` | 首曲延迟 8 s、休止 45–120 s、淡入 4 s/淡出 3 s；day/dusk/night 三情绪；播完→休止→下一首 |
| `repos/01-ashfolk/src/audio/disaster-sounds.ts:60-64` | 暂停或不可听时 speed=0 停定时声部 |
| `repos/01-ashfolk/scripts/sound-leveling.ts:10-29,77,95-115` | 峰值上限 -1 dBFS；4 轮收敛 0.1 dB；`LOUDNESS = {ambience:-26, effectLoops:-27, effects:-24, interface:-27, music:-20}`；床用 integrated、一次性用 momentary max |
| `repos/01-ashfolk/scripts/encode-sounds.ts:10-12,25,33,39-40,47-52,55-80` | 0.4 s 静音补垫测 momentary；`aresample=48000`；`pan=mono`；`silenceremove`+30 ms `afade`；libopus 64k（音乐）/48k（音效）；-45 dB 静音丢弃、最短 0.15 s |
| `repos/01-ashfolk/src/audio/sounds/README.md:1-5` | 音频由 ElevenLabs 为 Ashfolk 制作，“not covered by the MIT license… all rights reserved. Please don't reuse them outside Ashfolk.” |

### 10.2 外部来源（均于 2026-12-17 访问/核查）

| 来源 | URL | 核查要点 |
|---|---|---|
| crates.io API：`bevy_kira_audio` | https://crates.io/api/v1/crates/bevy_kira_audio | 0.27.1（2026-10-13）；MIT OR Apache-2.0；593,547 下载；依赖 `kira ^0.12.1`、`bevy_* ^0.20`；features `default=["ogg","spatial"]`、`flac/wav/mp3/settings_loader` |
| bevy_kira_audio README | https://github.com/NiklasEi/bevy_kira_audio | 477★；2026-10-13 推送；支持 ogg/mp3/flac/wav 与 Web；必须关闭 Bevy `audio` feature；通道/补间/效果/空间“有限（仅音量与声像）”；Bevy 0.20 ↔ 0.27 |
| crates.io / docs.rs：`kira` | https://crates.io/crates/kira ；https://docs.rs/kira/0.12.6/kira/ | 0.12.6（2026-10-28）；1085★；MIT OR Apache-2.0；`AudioManager`、`StaticSoundData`/`StreamingSoundData`、track 混音/效果/send/空间轨、clock 时钟、Tween；默认 features 含 cpal/cpal-realtime 与 ogg/vorbis/flac/wav/mp3/pcm |
| crates.io：`bevy_audio` / `bevy` 0.20.1 | https://crates.io/crates/bevy_audio ；https://crates.io/api/v1/crates/bevy/0.20.1 | `bevy_audio 0.20.1`（2026-10-28）依赖 `rodio ^0.22`；`bevy 0.20.1` 默认 features `["2d","3d","ui","audio"]`，`audio=["bevy_audio","vorbis"]` |
| docs.rs：`bevy_audio 0.20.1` | https://docs.rs/bevy_audio/0.20.1/bevy_audio/ | `AudioPlayer`/`PlaybackSettings`/`AudioSink`/`SpatialListener`/`SpatialScale`/`GlobalVolume`/`Pitch`；无总线/补间/时钟 |
| rodio README | https://github.com/RustAudio/rodio | 2026-10-11 推送；README 警告“正在重写核心音频引擎…文档不足”；0.23.0（2026-10-11） |
| crates.io：`cpal` / `oddio` | https://crates.io/crates/cpal ；https://crates.io/crates/oddio | cpal 0.18.2（2026-08-16，Apache-2.0，4059★）；oddio 0.7.4（2023-10-15，MIT OR Apache-2.0，167★，停更） |
| oddio README | https://github.com/Ralith/oddio | 轻量、sans-I/O、实时、3D（多普勒/传播延迟）、`Signal` 可扩展合成 |
| FFmpeg Filters（`loudnorm` / `ebur128`） | https://ffmpeg.org/ffmpeg-filters.html | `loudnorm`：EBU R128 响度归一（动态/线性，单/双遍，可设 IL/LRA/最大真峰值）；`ebur128` 测量 |
| Creative Commons CC0 1.0 | https://creativecommons.org/publicdomain/zero/1.0/ | 可复制/修改/分发/表演，含商业目的，无需许可 |
| Creative Commons CC-BY 4.0 | https://creativecommons.org/licenses/by/4.0/ | 可共享/改编（含商业）；须署名、提供许可链接、注明是否修改；不得附加限制 |
| Freesound FAQ | https://freesound.org/help/faq/ | 许可为 CC0 / Attribution / Attribution Noncommercial；AI 生成上传须 GenAI 标签并注明模型；训练生成式 AI 受许可限制（CC-BY-NC 不得商业训练等） |
| Kenney 支持页 | https://kenney.nl/support | “all game assets on the asset pages are public domain licensed (CC0)… even in commercial projects”；署名非必需；勿单独使用 Kenney logo |
| jsfxr（GitHub） | https://github.com/chr15m/jsfxr | 505★；2026-05-05 推送；Unlicense |

### 10.3 未验证/待实测清单

- kira/bevy_kira_audio 在目标 Windows 11 机器上的实际延迟、CPU 与解码内存（AUD-T11/T12/T21 均标 [待实测]）；流式缓冲默认大小与可配置项未实测。
- 48 kHz vs 44.1 kHz 输出设备、蓝牙耳机延迟、切换默认设备的行为未实测（AUD-T17 手工项）。
- 音乐 -18 LUFS-I / 一次性 -22 / 环境 -28 等响度目标为 [设计]，需 M1 试听校准（Q-AU-02）。
- `AudioDirector` 0.2 ms/帧、混音线程 3% 单核、启动首音 1.5 s 为 [估算]，需 `wb_audio_bench` 实测。
- 环境混合 16 层在目标机上的实际声部/CPU 占用未实测；`ambience-levels.ts` 的视距阈值（400–3200 m、1500–6000 m）换算为本作格数（100–800、375–1500 格）为 [推断]，需按相机缩放实测校准。
- 50 个特定生物音与 20 章首版物种名单的最终对齐（Q-AU-04）；AI 生成音频比例与外包比例（Q-AU-05/Q-AU-09）待主进程裁决。
- 浏览器原型（WebAudio）仅验证了 Ashfolk 的参考实现；本作若做 Web 原型需另测（AUD-T18）。

### 10.4 交接清单

- **给 R1-10 章 owner**：吸收 AU-01、AU-10、AU-12、AU-20；§1.4 架构图与 §1.5 常量写入 10 章音频小节（或引用本方案）。
- **给 R1-25 章 owner**：吸收 AU-03、AU-04、AU-14、AU-15、AU-20；建议 25 章音频部分章节结构：§A 技术栈与架构（本方案 §1）→ §B 资产规格与预算（§2）→ §C 音乐设计（§3）→ §D SFX 清单（§4，可拆附录）→ §E 程序化/事件驱动（§5）→ §F 许可/AI/credits（§6）→ §G 验收（§7）→ §H M0–M6（§8）→ §I 修改建议与开放问题（§9）→ §J 来源（§10）。
- **给 R4 音频工程（按依赖排序）**：① 02 章 feature 落地 + `AudioBackend` trait + `NullBackend`（M0）；② `AudioDirector`/`VoiceManager`/`SfxMap`/`KiraBackend`（M0–M1）；③ `AmbienceMixer`/`MusicDirector`（M2）；④ `synth_sfx`/`check_audio`/`encode_audio.sh`/`make_audio`（M0 起持续）；⑤ `wb_audio_bench` 与 CI 闸门（M2–M5）。
- **给主进程**：请裁决 Q-AU-01…10，并把 D-AUD-01/04/05/07/10/12 写入 `CONFLICT_ADJUDICATION.md`/25 章；INBOX 已追加本条汇总。

---

*（完）*



