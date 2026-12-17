主文件 `AUDIO_PLAN.md`，供 10/25 章与 R4 使用；新增 AUD-T01…T24、AU-01…AU-20、Q-AU-01…10、D-AUD-01…12。

1. **选型**：首选 `bevy_kira_audio =0.27.1`（kira 0.12，MIT/Apache），关闭 Bevy 0.20.1 默认 `audio` feature（含 bevy_audio，冲突）；features 取 ogg/flac/wav/spatial/settings_loader。备选内置 bevy_audio；不用 oddio（停更）、裸 kira、自研 cpal；Web 用 WebAudio。
2. **架构**：`wb_app::audio::AudioDirector` 只读快照与 Fact/EventLog/Cue/fx_events，事件驱动、真实时间、不随倍率变调、不碰模拟 RNG、不进 world_hash；四总线+master（gain=level²）；24 声部按 (priority+1)×heard 抢占，40 ms 淡出、80 m 桶合并、限频 12→24/s；音乐/长环境流式。
3. **内容**：16 首音乐（九状态机）+10 stinger+6 首分层；238 条 SFX（UI 24、神力 56、通用生物 16、特定生物 50、人类 31、文明 18、天气灾害 24、环境 19）；环境声为离线循环+7×7 采样参数化混合。
4. **规格/许可**：48 kHz；短音效 WAV 单声道、长音/音乐 OGG，FLAC 母带；音乐 -18 LUFS-I、一次性 -22、UI -27、循环 -26、环境 -28，峰值 ≤-1 dBTP；包体 ≤24/56/112 MB，运行时 ≤32/56/88 MiB。白名单 CC0/OGA-BY/CC-BY 4.0，禁 CC-BY-SA/GPL/NC 与商业游戏音频（含 Ashfolk）；AI 仅草稿、签名音 0% AI、直接条目 ≤30% 并披露。
5. **验收/计划**：AUD-T01…T24 覆盖事件覆盖、缺失资源、响度、循环缝、并发、`--audio-null` 确定性、哈希一致、CPU/内存、许可/AI；M0–M6 约 1,170–1,920 h；待裁决 Q-AU-01…10。
