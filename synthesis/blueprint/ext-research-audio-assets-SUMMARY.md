# 扩展调研摘要：音频素材来源、许可核验与合成工具

> 主报告：`synthesis/blueprint/ext-research-audio-assets.md`（约 1.08 万汉字）；来源台账：`web_refs/ext-audio/SOURCES.md`（S01–S242，含 URL/日期/许可/摘录/verified）；原始件在 `web_refs/ext-audio/raw|txt`。支撑 `AUDIO_PLAN.md`。

## 核心结论

1. **白名单可执行但要防 CC-BY 3.0**：OGA 热门音乐 49 条中 36 条含白名单许可（25 可选 CC0、4 可选 OGA-BY 3.0、7 条 CC-BY 4.0），15 条仅 CC-BY 3.0 或更差（含 Matthew Pablo 6 首），因反 DRM 歧义默认禁入（AA-02）。CC0 音效首选 Kenney 8 包 595 文件与 OGA rubberduck/qubodup/HaelDB/Kenney 等 CC0 包（S101–S160）。
2. **Freesound**：CC0 过滤可用（62 组查询、约 130 条候选）；下载需登录、批量走 API；2026-07 起有 AI 偏好面板；采前逐页复核留证（S19–S27）。
3. **Sonniss #GameAudioGDC 建议列条件白名单**：EULA v2.0（2026-08-27）允许商用/修改/免署名，但禁再分发为素材包、**禁 AI 训练/使用**；GDC 2024 共 9 卷 23.5 GB（S28–S29）。Zapsplat Basic 可商用但须署名；Andrew Sitkov Free Starter Pack（20 曲/OGG 83 MB）自定义商用免署名、禁转售（S33、S43–S44）。
4. **黑名单**：BBC Sound Effects（仅个人/教育）、Pixabay（被拦截未核验）、FreePD.com（已关闭）、Purple Planet/Musopen（异常/拦截）、Abstraction Music（须先联系）、CC-BY-SA/GPL/NC/CC-BY 3.0-only。
5. **音乐候选 76 行（含 2 曲包）**：OGA 36、Incompetech（CC-BY 4.0，1,443 首目录含时长/BPM）30+、Scott Buckley、Sitkov；M1 可用 M01 Town Theme RPG（CC0）、M03 The Field Of Dreams（CC0）、M39 Celtic Impulse（CC-BY 4.0，D Dorian）作 temp。
6. **工具**：jsfxr Unlicense、sfxr MIT、Bfxr Apache-2.0、rFXGen Zlib、ChipTone 输出 CC0、FamiStudio MIT、Bosca Ceoil Blue MIT、LMMS/Ardour GPL-2.0、REAPER $60/$225、SuperCollider GPL-3.0、Csound LGPL-2.1+、Sonic Pi MIT（samples 另许可）、Tidal 已归档；工具许可不传染输出，自带 samples 单独受许可约束。
7. **Bevy 栈复核通过**：bevy_kira_audio 0.27.1 ↔ bevy_* ^0.20 + kira ^0.12.1；Bevy 0.20.1 的 audio feature 必须关闭；**kira 0.12.6 无 opus feature → OGG 必须是 Vorbis**；0.27.0 新增效果 API、RON `file` 改名 `asset`；bevy_audio 0.20.1 仍锁 rodio ^0.22。
8. **238 SFX 覆盖**：§5 按 58 个子类组（A–H 8/8 大类、58/58 组）每组给 2–4 个候选（名称/来源/许可/时长/URL）；≥170/238（约 71%）可映射外部候选或合成路径。
9. **合规**：三种署名模板、实测黑名单、AI 标注（签名音 0% AI、总量 ≤30%、Sonniss 禁 AI、Freesound 偏好）、`credits.csv` 宽表模板（含 orig_sha256、license_chosen、source_ai_policy、approved_by）。

## 未决与局限

AA-01…AA-24、Q-AA-01…Q-AA-12（条件白名单、CC-BY 3.0 作者沟通、Freesound 账号、M1 temp 曲）。局限：Pixabay/Musopen/Purple Planet/BBC FAQ 未取到；Freesound 仅 5 条逐页核验；OGA 时长未 ffprobe；Sonniss 未实际下载。
