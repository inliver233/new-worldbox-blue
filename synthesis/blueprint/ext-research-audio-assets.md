# 扩展调研：音频素材来源、许可核验与合成工具（ext-research-audio-assets）

> **支撑文档**：`synthesis/blueprint/AUDIO_PLAN.md`（下称 [AUDIO]，v1.0，2026-12-17；本文不重复其技术方案，只补齐“素材从哪来、许可怎么核、工具怎么选、Bevy 栈怎么核”）、`ART_CONTENT_PIPELINE_PLAN.md` §6.5 许可白名单口径（下称 [ART-P]）。
> **调研日期**：2026-12-17。**方法**：经代理 `http://127.0.0.1:7892` 直取官方页面/仓库/crates.io API/许可文本，原始件与文本存于 `web_refs/ext-audio/raw|txt/`；来源编号 `[Sxx]` 对应 `web_refs/ext-audio/SOURCES.md`（含 URL、抓取日期、许可原文要点、是否 verified）。
> **证据标记**：`[官方]` = 站点/仓库/API 原文；`[列表过滤]` = 经许可过滤器返回的搜索列表（采前须逐页复核）；`[建议]` = 本文可执行建议；`[推断]`/`[估算]` = 由证据推导或量级估算；`[待验证]` = 需下载后实测或人工复核。
> **交付范围**：AUDIO_PLAN 明确要求“可直接使用的合法音频素材来源与工具 + 许可核验 + URL/访问日期 + 候选清单 + 下载建议”。本文所有许可结论以 2026-12-17 抓取为准，属时效性信息，采购/发版前须复核。

---

## 0. 结论速览与来源白名单/黑名单

### 0.1 给主进程 / R1-25 章 / R4 的结论（按重要性排序）

1. **AUDIO_PLAN 的三梯队白名单（CC0 1.0 / OGA-BY 3.0+ / CC-BY 4.0）可直接执行，但必须补一条“CC-BY 3.0 陷阱”**：实测 OpenGameArt 热门音乐 49 条中 **36 条**含白名单许可（25 条可选 CC0、4 条可选 OGA-BY 3.0、7 条为 CC-BY 4.0），**15 条仅 CC-BY 3.0 或更差**——包括 Matthew Pablo 的 `Woodland Fantasy`、`Enchanted Festival`、`Dark Descent`、`Dream Raid`、`Heroic Demise`、`Snowland Town` 等高质量奇幻曲 [S63][S66][S67][S76][S90][S99]。按 OGA FAQ 原文，CC-BY 3.0 带“不得用于 DRM 分发”的限制，而 OGA-BY 3.0 正是为此而设 [S12]；因此这 15 条**默认不入主线**（AA-02、Q-AA-03）。
2. **CC0 音效第一梯队已可落地**：Kenney 音频 8 个非配音包全部 **CC0**、合计 **595 个文件**（Interface Sounds 100、Impact Sounds 130、Music Jingles 85、Sci-fi Sounds 70、Digital Audio 60、UI Audio 50、RPG Audio 50、Casino Audio 50），首页逐包核验 [S01–S10]；OGA 上 rubberduck 的 10 个 CC0 包（约 680 条，含 100 条金属/木、80 条 RPG、80×2 条生物、40 条水/史莱姆、30 条循环、50 条 retro 合成、25 条爆炸、512 条 8-bit）与 qubodup、HaelDB、Kenney、StarNinjas 等 CC0 包构成可离线复现的素材池 [S101–S160]。
3. **Freesound CC0 可用但有三道工程约束**：① 许可只有 CC0 / CC-BY 4.0 / CC-BY-NC 4.0 三种，必须用 `f=license:"Creative Commons 0"` 过滤 [S19][S22]；② **下载原文件需登录**（单音页按钮为 “Login to download”），批量获取须用 API v2 的 Token/OAuth2 [S21–S23]；③ 2026-07 起新增“生成式 AI 偏好面板”（上传者可设“No generative AI”等偏好），虽然 CC0 本身无附加限制，但作为**素材来源**我们只使用其音频、不用于训练模型，须在登记中注明“不用于 AI 训练”[S19]。
4. **Sonniss #GameAudioGDC 是“可商用的自定义许可”，不是 CC，也不是黑洞——建议列入“条件白名单”**：官方许可 **v2.0（2026-08-27 生效）**授予全球、非独占、免版税、无限项目、终身、可修改、可商用、**无需署名**的权利；限制是不得单独出售/再分发/再许可为音效库/素材包/SDK（重新设计过的音效仍受此限），且 **“NO AI TRAINING OR USAGE”** 禁止用于训练/开发/增强 AI [S28][S29]。注意 GDC 2024 单包 9 卷 23.5 GB（无 2025 包，2026 另页）；只能“下载→人工挑选剪辑→以成品入包”，不得把原始库或加工后的库再分发；须保存下载日版本许可快照（许可按下载日版本适用）[S29]。
5. **署名平台 Zapsplat Basic 可商用但须署名**：Basic（免费）可无限商用/广播项目，**必须注明 “ZapSplat”**，仅 mp3、有下载限额；Premium 免署名；禁止独立再分发 [S33]。它不在 CC 体系，但条款清晰、可作条件白名单候选（AA-01、Q-AA-02）。
6. **明确黑名单（本次核验）**：① **BBC Sound Effects**：主页写明仅可用于 “personal/educational projects, or licence them for use” → 商用须另购授权，默认禁 [S34]；② **Pixabay**：本次被 Cloudflare 拦截未取得许可原文 [S32]，且其现行 Pixabay Content License 并非 CC0、限制独立分发音频 → **默认禁，除非人工复核后主进程批准**；③ **FreePD.com 已于 2008–2025 后永久关闭** [S41]，不要写入任何依赖；④ **Purple Planet**：抓取返回与站点不符的模板页，无法核验 [S38] → 暂不使用；⑤ **Musopen**：Cloudflare 拦截 [S42] → 不作依赖；⑥ CC-BY-SA / GPL / CC-BY-NC / CC-BY 3.0-only / “仅非商用”的免费包（[AUDIO] §6.1 已列）。
7. **音乐候选池白名单内 ≥70 条（本报告 §2 共 76 行候选，其中 M75/M76 为曲包、M71–M74 四行覆盖 Scott Buckley 首页 20 首）**：OGA 白名单可用 36 条 [S50–S100]、Incompetech（Kevin MacLeod，**CC-BY 4.0**，1,443 首目录 JSON 实测，含时长/配器/情绪）[S36][S37]、Scott Buckley（**CC-BY 4.0**，20 首）[S40]。**注意**：Incompetech 与 Scott Buckley 均要求署名（CC-BY 4.0），适合 M1 临时曲或非签名曲；签名曲（主菜单主题、末日、龙、雷）仍按 [AUDIO] §6.4 用原创/外包/纯合成。
8. **另一类“自定义商用免费”音乐：Andrew Sitkov Music**（itch.io）：`Free Music Starter Pack` 20 曲/34 WAV/OGG 83 MB，许可写明商用与个人可用、**免署名**、可剪辑/循环/变调/改速、**不得转售或再分发**，且“No generative AI was used” [S43][S44]。可作条件白名单（需留证），但不是 CC，不进“第一梯队”。
9. **Abstraction Music 不是白名单**：其 LICENSING 页要求“使用前先联系作者”、必须署名、有收入项目建议每月 ≥$2 支持，且列明部分 OST 专辑**不得用于电子游戏** [S39] → 不满足白名单“无需逐曲协商”的要求，建议只参考其 2024 Sketchbook（公共领域，itch 发布）或直接放弃。
10. **合成/原型工具许可已逐项核清**：sfxr **MIT** [S201]、jsfxr **Unlicense**（506★，2026-05-05 仍更新）[S202]、Bfxr **Apache-2.0**（Flash/AIR 遗留）[S203]、rFXGen **Zlib** [S205]、ChipTone（**输出 CC0**）[S204]、FamiStudio **MIT** [S214]、Bosca Ceoil 原版已归档、Bosca Ceoil Blue **MIT** [S215]、LMMS **GPL-2.0** [S207]、Ardour **GPL-2.0** [S208]、SuperCollider **GPL-3.0** [S210]、Csound **LGPL-2.1+** [S211]、Sonic Pi 主码 **MIT**（内置 samples 逐文件另许可）[S213]、TidalCycles **GPL-3.0 且仓库已归档** [S212]、Audacity **GPL-3.0** [S216]、Tenacity **GPL-2.0** [S217]、SoX 应用 GPL / libsox LGPL [S218]、REAPER 专有（$60 折让 / $225 商用）[S209]。**工具许可只约束软件，不传染输出作品**；风险点在 DAW 自带 demo 采样/预置包/内置 sample（如 Sonic Pi 的 freesound 来源 samples）[S213]（§3.3）。
11. **Bevy 音频栈核查全部通过，且发现 2 个必须写进方案的事实**：① `bevy_kira_audio 0.27.1`（2026-10-13，593,547 下载，MIT OR Apache-2.0）依赖 `bevy_* ^0.20` 与 `kira ^0.12.1 (cpal)`，与 Bevy 0.20.1 匹配；features `default=["ogg","spatial"]`，可选 `flac/wav/mp3/settings_loader` [S230][S233]；② **kira 0.12.6 的 features 列表中没有任何 opus 解码器**（只有 ogg/vorbis/flac/wav/mp3/pcm/aac/adpcm/aiff/alac/caf 等）[S234] → **`ogg` 资产必须确认是 Vorbis，不得用 Ogg Opus**；③ Bevy 0.20.1 `default=["2d","3d","ui","audio"]`、`audio=["bevy_audio","vorbis"]` 再次实证 [S236]，`bevy_audio 0.20.1` 仍依赖 `rodio ^0.22`（而 crates 上 rodio 已到 0.23.0）[S237][S238]；④ `bevy_kira_audio` 0.27.0 新增**通道/单音级效果与自定义 Effect**，RON 字段 `file` 改名 `asset`（0.27.1 把 `spatial` 改为默认 feature）[S232]。
12. **响度/编码工具**：FFmpeg 滤镜文档含 `ebur128` 与 `loudnorm` [S220]；`loudness-scanner`（MIT）自 2023-10 无提交 [S225]，`libebur128`（MIT）仍活跃（2026-11-20）[S226]；`hound 3.5.1` Apache-2.0 可写 WAV [S227]；Vorbis 编码器 BSD/免专利费 [S221]，Opus 免版税且 opus-tools 为 BSD [S222][S223]，vorbis-tools GPL-2.0（仅构建期 CLI）[S224]。
13. **238 条 SFX 覆盖**：本文 §5 按 A–H 八大类拆为 **58 个子类组**（A6+B8+C6+D7+E6+F6+G9+H10），全部给出 2–4 个具体候选（名称+来源+许可+时长+URL），**子类组覆盖 58/58（100%，A–H 八大类全覆盖）**；按 SoundId 计，约 **170+/238（≥71%）**可直接指向 CC0/OGA-BY/CC-BY 4.0 外部候选或明确合成路径，其余（纯魔法/末日/UI 品牌音等）按 [AUDIO] 应由自研 `synth_sfx` 原创（≥60% 要求达成）。
14. **合规操作要点**：CC0 不要求署名但必须登记 `source_id/URL/作者/日期/原文件 sha256`；CC-BY 4.0/OGA-BY 3.0 必须署名 + 许可链接 + 注明是否修改；OGA 多许可素材只须遵守其一（记录 `license_chosen`）[S12]；Freesound 的 CC-BY-NC 一律禁；Sonniss 素材不得用于 AI 训练、不得再分发为素材包；AI 生成音频登记与 [AUDIO] §6.4 / [ART-P] §6.6 对齐，签名音 0% AI、总量 ≤30%（详见 §6）。

### 0.2 来源白名单 / 黑名单（给 AUDIO_PLAN §6.1–6.2 的替换表）

| 分级 | 来源 / 对象 | 许可/条款 | 判定 | 使用约束（登记与留证） |
|---|---|---|---|---|
| 白名单 T1（CC0） | Kenney Audio 8 包（595 文件）[S01–S10] | CC0 1.0 | ✅ 直接使用 | 仍登记 source_id；勿单独用 Kenney logo |
| 白名单 T1（CC0） | OGA CC0 包（rubberduck/qubodup/HaelDB/Kenney/StarNinjas 等）[S101–S160] | CC0（多许可者取 CC0） | ✅ 直接使用 | 逐页保存 License 段；记录 `license_chosen=CC0` |
| 白名单 T1（CC0） | Freesound CC0 过滤结果 [S22–S27] | CC0 1.0 | ✅ 使用 | 需登录下载；逐页复核；保存 URL/作者/日期/sha256；尊重上传者 GenAI 偏好（不用于训练） |
| 白名单 T1（CC0） | ChipTone 导出音效 [S204] | CC0 1.0 | ✅ 直接使用 | 记录工具名与版本 |
| 白名单 T2（署名） | OGA-BY 3.0/4.0 素材（OGA 可选者、HaelDB/Varkalandar/bart/qubodup/fiveBros 等）[S12][S64][S162–S168] | OGA-BY | ✅ 使用（必署名） | `license_chosen=OGA-BY 3.0/4.0`；署名文本进 `credits.csv` |
| 白名单 T2（署名） | CC-BY 4.0：OGA 曲目 [S55][S65][S69][S78][S79][S88][S100]；Incompetech [S36][S37]；Scott Buckley [S40]；Gregor Quendel/JC Sounds/Antoinemax 等 [S169–S172] | CC-BY 4.0 | ✅ 使用（必署名+注明修改+许可链接） | 每首/每条完整署名；`modified=true` 时写修改说明 |
| 条件白名单（逐包审批） | Sonniss #GameAudioGDC bundles [S28][S29] | 自定义 EULA v2.0 | ⚠️ 建议主进程批准后使用 | 商用/修改/免署名；**禁止再分发为素材包**；**禁止 AI 训练/增强**；保存下载日许可快照；成品可入包 |
| 条件白名单（逐包审批） | Andrew Sitkov `Free Music Starter Pack` [S43][S44] | 自定义（商用、免署名、可改、禁转售/再分发、无 AI） | ⚠️ 候选 | 保存页面快照与下载清单；记录来源 URL 与日期；不转售/不再分发原曲 |
| 条件白名单（逐包审批） | Zapsplat Basic（免费）[S33] | 自定义 Standard License | ⚠️ 候选（须署名 ZapSplat、仅 mp3） | 署名 “ZapSplat”；记录下载日期/账号；不再分发 |
| 条件白名单（逐包审批） | itch.io `400 Indie Game Music Loops`（SubspaceAudio，$79.90）[S30] | CC-BY 4.0（付费包） | ⚠️ 付費后可入白名单 T2 | 需采购审批；署名作者；保存购买凭证 |
| 不推荐/禁 | Pixabay [S32] | Pixabay Content License（未核验，非 CC0） | ❌ 默认禁 | 待人工复核；不得假设为 CC0 |
| 禁 | BBC Sound Effects [S34] | 个人/教育用，商用须 licence | ❌ 禁 | 不得下载入仓 |
| 禁 | Purple Planet [S38] / Musopen [S42] | 未验证（页面异常/拦截） | ❌ 暂禁 | 复核后可重议 |
| 禁 | FreePD.com [S41] | 站点永久关闭 | ❌ 禁 | 不作依赖 |
| 禁 | Abstraction Music [S39] | 自定义：须先联系、必署名、收入支持、部分专辑禁游戏 | ❌ 禁（除 Sketchbook PD） | 仅参考 |
| 禁 | CC-BY-SA 3.0/4.0、GPL 2.0/3.0、LGPL、CC-BY-NC、Sampling+、CC-BY 3.0-only、无许可/不明条款 | 传染/非商用/反 DRM/不明 | ❌ 禁 | 见 §1.2 与 §6.2 的实测黑名单 |
| 仅参考 | WorldBox / Ashfolk（ElevenLabs）等商业游戏音频 | 版权保留 | ❌ 不得下载/截取/转写/作 prompt | 仅听感参考（[AUDIO] §0.2 第 8 条） |

---

## 1. CC0 / 公共领域音效库与来源核验

### 1.1 Kenney Audio Packs（CC0，首选占位与基础音）

官方支持页逐字写明：“all game assets on the asset pages are public domain licensed (CC0). You’re free to use them, even in commercial projects.”，且 “Attribution is not required”，但“Refrain from using the ‘Kenney’ logo seen on top of the page separately”[S01]。音频分类共 10 个包 [S02]，逐包页面核验如下（均为 CC0 License）：

| 包名 | 文件数 | 发布日期 | URL | 在 238 SFX 中的用途建议 |
|---|---:|---|---|---|
| Interface Sounds [S03] | 100 | 2020-02-11 | https://kenney.nl/assets/interface-sounds | A 类 UI 48 条：click/rollover/switch/select 底料（需统一 EQ 与 -27 LUFS 归一） |
| Impact Sounds [S06] | 130 | 2019-12-19 | https://kenney.nl/assets/impact-sounds | B 类撞击/建筑破坏、E 类战斗命中、F 类战鼓底料 |
| RPG Audio [S07] | 50 | 2014-03-17 | https://kenney.nl/assets/rpg-audio | E 类脚步/布料/金属/书页/箱子（OGG 50 个，491 KB 级） |
| Music Jingles [S08] | 85 | 2014-03-17 | https://kenney.nl/assets/music-jingles | A 类横幅/成就短句、F 类纪元/科技短句（截 0.5–1.2 s 并重编） |
| Sci-fi Sounds [S10] | 70 | 2020-10-11 | https://kenney.nl/assets/scifi-sounds | 仅作 UI/神力能量类音色参考（不直接用于奇幻主风格） |
| Digital Audio [S05] | 60 | 2012-10-09 | https://kenney.nl/assets/digital-audio | A 类提示音/开关音备选 |
| UI Audio [S04] | 50 | 2012-10-07 | https://kenney.nl/assets/ui-audio | A 类 UI 备选（比 Interface Sounds 更早、更硬） |
| Casino Audio [S09] | 50 | 2012-10-28 | https://kenney.nl/assets/casino-audio | F 类钱币/筹码（可加工为 `civ_coin`） |
| Voiceover Pack / (Fighter) [S11] | 未取单页 | — | https://kenney.nl/assets/category:Audio | v1 不做语音 → **不使用** |

**使用建议**：Kenney 包适合 M0 占位与 M1 垂直切片（已可立即下载，无需登录、无需署名），其音色偏“通用/干净”，定稿时须按 [AUDIO] §2.3 做 48 kHz 重采样、去静音、响度归一并保留 `source_id`；不得把 Kenney 包原样整包打进发行包（保持“挑选+加工”的台账）。

### 1.2 OpenGameArt：过滤方法、已核验 CC0 包与黑/灰名单

**过滤方法（[官方] 实测）**：高级搜索 `https://opengameart.org/art-search-advanced`，`field_art_type_tid[]`：**12 = Music、13 = Sound Effect**；`field_art_licenses_tid[]`：**4 = CC0、10310 = OGA-BY 3.0、31772 = OGA-BY 4.0、17981 = CC-BY 4.0、2 = CC-BY 3.0、17982 = CC-BY-SA 4.0、3 = CC-BY-SA 3.0、6 = GPL 3.0、5 = GPL 2.0**；`sort_by=count&sort_order=DESC` 按热度 [S13]。OGA FAQ 规定：多许可素材“只需遵守其中一个许可”（因此优先选白名单里最宽松的那个并记 `license_chosen`）；商用可用；署名示例 `"[asset name]" by [author name] licensed [license(s)]: [asset url]` [S12]。

**已逐页核验的 CC0 / 白名单 SFX 包**（按用途分组；作者、许可、文件与内容均来自单页原文）：

| ID | 包名 / 作者 | 许可 | 文件 | 内容与最佳用途 |
|---|---|---|---|---|
| S101 | 100 CC0 SFX / rubberduck | CC0 | zip 2.9 MB | 100 条：3 铃、4 盘碟、门、squeak 等；`ui_*`/`civ_bell_*` 备选 |
| S102 | 100 CC0 SFX #2 / rubberduck | CC0 | zip 2.4 MB | 100 条：气流、门、脚步、玻璃、命中、含循环 |
| S103 | 100 CC0 metal & wood / rubberduck | CC0 | zip 2 MB | 铁锤、门、锁、钥匙、金属/木击打、掉落、弹簧、slams → 工作/建造主力 |
| S104 | 80 CC0 RPG SFX / rubberduck | CC0 | zip 1.8 MB | 3 刃、4 书页、3 链、22 生物（die/hurt/monster/roar/slime）、21 物品（coins…） |
| S105 | 80 CC0 creature SFX / rubberduck | CC0 | zip 1.9 MB | 80 条：6 alien、2 barking、4 bug、3 cough、10 cute、4 eat、5 grunt、1 howl、5 hurt、7 monster → C 类通用生物主库 |
| S106 | 80 CC0 creature SFX #2 / rubberduck | CC0 | zip 1.9 MB | 80 条：5 attack、9 bug、4 die、4 grunt、8 human、13 misc、13 monster → 受击/死亡/变体 |
| S107 | 40 CC0 water/splash/slime / rubberduck | CC0 | zip 2.3 MB | 3 bubble、6 loop（bubbles/rain/water）、16 slime、15 splash → 涉水/洪水/元素 |
| S108 | 30 CC0 SFX loops / rubberduck | CC0 | zip 3.5 MB | 3 alarm、3 ambient、11 machine、3 noise、1 rain、1 hand saw、1 boiling、1 flowing water 等 |
| S109 | 50 CC0 retro/synth SFX / rubberduck | CC0 | zip 1.9 MB | LMMS+ZynAddSubFX 制作：power up、coin、death、explosion、shoot、beep、laser（A/F 类） |
| S110 | 25 CC0 bang/firework / rubberduck | CC0 | zip 1.4 MB | 25 条烟花/炮/爆（1 条 loopable）→ 陨石/核爆/雷击底料 |
| S111 | 512 8-bit SFX / SubspaceAudio | CC0 | zip 20.6 MB | 512 条 NES/C64 风 retro（仅作 Whimsy/占位，不混主风格） |
| S112 | 50 RPG SFX / Kenney | CC0 | zip 691 KB | 50 条 OGG：金属/布/书/脚步/木吱 |
| S113 | 51 UI SFX / Kenney | CC0 | zip 1.4 MB | 51 条 WAV：5 click、2 mouseclick、6 rollover、38 switch |
| S114 | GUI Sound Effects / LokiF | CC0 | 7z 2.3 MB | 菜单 click、正/负反馈、保存等 |
| S115 | RPG Sound Pack / artisticdude | CC0 | zip 12.5 MB | coins、snarl、squish、blob 等合集 |
| S116 | Swishes Sound Pack / artisticdude | CC0 | zip 385 KB | 13 条挥砍（4 轻 + 9 重）WAV → `hum_combat_sword` 层 |
| S117 | 20 Sword SFX / StarNinjas | CC0 | 2 zip 149.5/144.6 KB | 10 攻击 + 10 金属交击（可作 `hum_combat_block`）实录音 |
| S118 | Crowd Shouting/Speaking / StarNinjas | CC0 | ogg 335 KB | 人群喊叫/说话 → `civ_riot`/`amb_market_murmur` |
| S119 | 37 hits/punches / qubodup | CC0 | zip 1.7 MB | 37 条 hit/punch → `hum_combat_hit`/`cr_*_hurt` NPC |
| S120 | 35 wooden cracks/hits/destructions / qubodup | CC0 | zip 3.9 MB | 木裂/击打/破坏 → 建筑受损/倒塌、建造 |
| S121 | 42 snow & gravel footsteps / qubodup | CC0 | 7z 4 MB | 雪/砾石 42 步（Corsica_S 录，源自 Freesound CC0）→ `hum_footstep_snow` 等 |
| S122 | Fantozzi’s Footsteps / qubodup | CC0 | 7z 476 KB | 12 条单步：草/沙/石 → `hum_footstep_grass/dirt/sand/stone` |
| S123 | Beach Ocean Waves / qubodup | CC0 | 4 文件 626 KB 起 | 海浪（源自 Freesound Jasinski/TransitKing CC0）→ `amb_waves`/`wx_tsunami_wave` 底料 |
| S124 | Water Waves / qubodup | CC0 | 4 文件 265 KB 起 | 同上，变体池 |
| S125 | Dripping Water Loop / qubodup | CC0 | flac 1.3 MB | 洞穴滴水循环 → `amb_cave_drip` |
| S126 | wind1 / Luke.RUSTLTD | CC0 | 5×WAV 约 5.3 MB | 5 条 1 分钟 PureData 合成风 → `wx_wind_light/strong`、`amb_wind_high` 底料 |
| S127 | Different Steps / TinyWorlds | CC0 | zip 77.7 KB | 8 条木/石/叶/砾/泥脚步 → 7 种地表脚步种子 |
| S128 | Boiling Water Loops / TinyWorlds | CC0 | 2 OGG | 带盖/无盖煮水循环 → `hum_work_cook`、`hum_eat` |
| S129 | Storm & Siren / TinyWorlds | CC0 | OGG 1.1 MB | 2013 德国洪水实况（暴雨+警报）→ `stg_disaster_warning`/`civ_bell_alarm` 参考 |
| S130 | Blacksmith’s Hammer / VishwaJai | CC0 | WAV 88.6 KB | 锤击砧 → `hum_work_anvil`/`hum_work_hammer` |
| S131 | Hammer on Anvil / themightyglider | CC0 | OGG 22.9 KB | 3 声锤击 → 变体 |
| S132 | Shovel Sound / themightyglider | CC0 | OGG 21.9 KB | 铲土 → `hum_work_dig` |
| S133 | Tree Chop Fall Thud / kheetor | CC0 | OGG 194.8 KB | 砍树+倒伏+落地 → `hum_work_chop`/`pwr_spawn_tree` |
| S134 | Buzzsaw / Spring Spring | CC0 | WAV 111 KB | 锯齿合成锯声 → `hum_work_saw` 底料 |
| S135 | Chipper Chopper Upper / VishwaJai | CC0 | MP3 121.8 KB | 切碎/锯木 |
| S136 | Dragon Flap / VishwaJai | CC0 | WAV 833 KB | 巨龙振翅 → `cr_roc`/`cr_dragon_*` 叠层 |
| S137 | Big Scary Troll Sounds / Darsycho | CC0 | 3 文件 126–291 KB | 巨魔咆哮/低吼 → C/D 类大型怪 |
| S138 | Wolf Monster Sound / CaveboyTup | CC0 | MP3 13 KB | 狼形怪嚎叫 → `cr_wolf` 备选 |
| S139/S140 | Frog Croaks / Ribbit / EZduzziteh | CC0 | 4+3 MP3 | 蛙鸣 → `amb_frogs`/`amb_swamp` |
| S141 | Crow Caw / zeroisnotnull | CC0 | WAV 209.7 KB | 乌鸦叫 → `cr_crow`/`amb_*` 点缀 |
| S142 | Crickets loopable / Wolfgang_ | CC0 | MP3 184.4 KB | 11 s 夜蟋蟀循环 → `amb_crickets` 底料 |
| S143 | Sheep Baa / AntumDeluge | CC0 | OGG 18.5 KB | 羊叫（44.1 kHz 单声道 -6 dB）→ `cr_sheep` |
| S144 | Ambient Bird Sounds / isaiah658 | CC0 | OGG 544.7 KB | 自录鸟鸣环境 → `amb_birds_forest` |
| S145 | Bird Chirping / syncopika | CC0 | WAV 528 KB | 后院鸟鸣短段 → `cr_bird_call` |
| S146 | Fireplace Sound Loop / PagDev | CC0 | WAV 10.3 MB | 壁炉木柴循环 → `amb_campfire`/`wx_fire_small` 主力 |
| S147 | Loopable Dungeon Ambience / JaggedStone | CC0 | OGG 1.6 MB | 地牢/洞穴低频风+滴水 → `amb_ruins_drone`/`amb_cave_drip` |
| S148 | Sea & River Wave Sounds / RandomMind | CC0 | MP3 12 MB（5 分）+ zip 180.2 MB（1h30m） | 河/海浪 → `amb_waves`/`wx_tsunami_wave` |
| S149 | Rain Gutter Loop / Ogrebane | CC0 | MP3 1.5 MB | 屋顶/水槽雨 → `wx_rain_light` |
| S150 | Rain (loopable) / Ylmir | CC0 | zip 3.2 MB MP3 / 2.7 MB OGG | **4 条 25–45 s 可循环雨声** → `wx_rain_light/heavy` 首选 |
| S151 | Earthquake and Open Sesame / mieki256 | CC0 | FLAC 485 KB | 地震+开门（44.1 kHz/16-bit）→ `pwr_quake_start`/`wx_quake_rumble` |
| S152 | 3 Melee Sounds / remaxim | CC0 | zip 247.7 KB | 近战挥击 |
| S153 | Battle Sound Effects / Ogrebane | CC0（多许可） | zip 221 KB | 3 swish + bow（FOSS Summoning Wars） |
| S154 | Digging Underground / Almitory | CC0（多许可） | MP3 97.3 KB | 地下挖掘 |
| S155 | Point Bell / HaelDB | CC0/OGA-BY | WAV 102.7 KB | 单点铃音（正反馈）→ `ui_confirm`/`civ_bell_*` |
| S156 | Footsteps Leather/Cloth/Armor / HaelDB | CC0/OGA-BY | zip 87.8 KB | 各 4 步共 12 → 人类脚步变体 |
| S157 | Male Grunt/Yelling / HaelDB | CC0/OGA-BY | zip 9.7 MB | 4 位男声约 10–12 条喊叫/闷哼 → `hum_hurt`/`hum_death`/`civ_horn_rally` 人声层 |
| S158 | Osare Minotaur Sounds / HaelDB | CC0/OGA-BY | WAV 1.2 MB | 牛头人 attack/pain/death → `cr_minotaur` |
| S159 | Spell Sounds / HaelDB | CC0/OGA-BY | 4 OGG（healing 91 KB 等） | 法术 healing/teleport → `pwr_heal`/`pwr_bless` 底料 |
| S160 | Female Warrior Cheer / SkyRae | CC0（多许可） | MP3 281 KB | 女战士欢呼 → `hum_cheer` 层 |
| S162 | Smithing Sound / Varkalandar | OGA-BY 3.0（多许可） | OGG 39.3 KB / WAV 349 KB | 5 下锤击砧 → `hum_work_anvil`（署名版） |
| S163 | Coin Sounds / Varkalandar | OGA-BY 3.0（多许可） | 7 WAV | 2 落地 + 5 袋中碰撞 → `civ_coin` |
| S164 | Glass Bell Sounds / Varkalandar | OGA-BY 3.0（多许可） | 7 WAV | 7 变体玻璃铃 → `ui_notify`/`civ_bell_town` |
| S165 | Spell 4 (fire) / bart | OGA-BY 3.0（多许可） | WAV 304.9 KB | 火焰法术 foom → `pwr_fire_start` |
| S166 | Elemental Spell / qubodup | CC-BY 4.0 / OGA-BY 4.0 | FLAC 2.9 MB | 元素法术 → `cr_elemental_hum` 底料 |
| S167 | Fleshy Fight Sounds / will_leamon | OGA-BY 3.0 | zip 3 MB | 血肉打击配对音 → `hum_combat_hit` 备选 |
| S168 | UI Menu Open and Close / FiveBrosStopMosYT | CC-BY 4.0（多许可） | zip 183.1 KB | 人声科幻风菜单开关 → `ui_open`/`ui_close`（须署名） |
| S169 | Free Crowd Cheering Sounds / Gregor Quendel | CC-BY 4.0 | zip 19.6 MB | 人群欢呼多段 → `hum_cheer`/`civ_festival` |
| S170 | Nature Sounds Pack / Antoinemax | CC-BY 4.0 | 7z 8 MB | 5 ambient、6 foliage、9 footstep 等 → H 类环境 |
| S171 | JC Sounds Nature Ambient Vol 1 / JC Sounds | CC-BY 4.0 | 7z 78.5 MB MP3 / 94.4 MB FLAC | 可循环自然氛围包 |
| S172 | JC Sounds Fantasy SFX Vol 1 / JC Sounds | CC-BY 4.0 | 7z 4.7 MB | 奇幻魔法/剑音 |
| S175 | Their Coming (generic horn) / StumpyStrust | CC0 | 2 OGG 117–120 KB | 低沉电影感号角 → `civ_horn_*` 底料 |

**实测“非白名单”SFX（灰/黑名单，供 AUDIO_PLAN §6.1 举例与审计）**：`6-monstrous-growls`（CC-BY-SA 3.0/GPL）[S176]、`arrow-hit-twang`（CC-BY-SA 3.0/GPL）[S177]、`bow-arrow-shot`（CC-BY-SA 3.0）[S178]、`church-bell`（CC-BY-SA 3.0）[S179]、`farm-animals`（CC-BY-SA 3.0）[S180]、`barn-owl-screech`（CC-BY-SA 4.0）[S181]、`cricket-chirping-loopable`（CC-BY-SA 4.0）[S182]、`free-general-ambience-sounds`（CC-BY-SA 4.0）[S183]、`thunder-rain-and-wind`（GPL 2.0/3.0）[S184]、`2-high-quality-explosions`/`fire-loop`/`birdsong-background-loop`/`footsteps-on-different-surfaces`/`stream-sounds`/`rain-and-thunder-loop`/`ambient-bird-cricket-and-frog`/`ambient-mountain-river-wind-and-forest-and-waterfall`/`running-water-background-noise`（均仅 CC-BY 3.0）[S185–S193]、`fantasy-sound-effects-library`（CC-BY 3.0，31 MB 奇幻大库）[S173]、`horse-gallop-loop`（CC-BY 3.0）[S174]。**规律**：OGA 上“听起来最好的实录音频环境/爆炸/流水”大量是 CC-BY 3.0 或 CC-BY-SA/GPL；选材 UI 必须显示 `license_chosen` 列，否则极易误采。

### 1.3 Freesound（CC0 过滤；登录/API 注意事项）

- **许可与筛选**：Freesound 仅提供三种许可——CC0、Attribution（CC-BY 4.0）、Attribution Noncommercial（CC-BY-NC 4.0）[S19]；搜索 URL 追加 `&f=license:"Creative Commons 0"` 即可只返回 CC0 [S22]。实测解析搜索页可得到 `data-sound-id / data-username / data-title / data-duration / data-num-downloads`，用于批量建候选表（本文共跑 62 组查询，覆盖雨、雷、火、风、脚步、剑、弓箭、锤、砧、砍树、铃、号角、人群、龙、狼、鸟、猫头鹰、蛙、蟋蟀、溪流、海浪、地震、爆炸、篝火、马、牛、羊、钱币、UI、石破、挖掘、锯、熔岩、洪水、火山、龙卷风、冰雹、雪地脚步、木门、火噼啪、欢呼、婴儿哭、咳嗽、溺水、弓、箭、瀑布、集市、蝉、鼓、酒馆、鲸、鹰、公鸡、狗、熊、鹿、战号、号角花彩、海鸥、狼等）[S22]。
- **下载约束**：单音页下载按钮为 “Login to download”（需登录账号才能下载原始文件）[S22][S23]；**API v2** 支持搜索/检索元数据、Token 与 OAuth2 认证 [S21]。建议做法：① 由主进程统一注册一个项目账号（或人工下载）；② 用 API 只做元数据检索与 `license`/`previews` 抓取；③ 下载后立即记录 `source_url、author、title、fetched_at、orig_sha256、license_listed=CC0`，再进入 `encode_audio.sh` 重采样到 48 kHz 并入 `audio.lock.json`。
- **AI 规则**：Freesound 表示上传 AI 生成内容须打 GenAI 标签并注明模型；自 2026-07 起上传者可在“生成式 AI 偏好面板”声明 “No additional preferences / Non-Commercial Open Source Models only / No generative AI”等，偏好按用户覆盖其全部上传 [S19]。我们的流程**不训练模型**，只用 CC0 音频；在 `SOURCES.csv` 的 `notes` 写 `no_ai_training_use=true`，并避免选择声明了 “No generative AI” 且我们未来若变更用途时的素材（留痕免责）。
- **已逐页核验 5 条 CC0**：Rain and Thunder 4（FlatHill，32.9 s，132,720 次下载）[S23]、DRAGON_ROAR.wav（JoelAudio，2.5 s）[S24]、sword-01.wav（audione，1.6 s）[S25]、Birds Singing 03.wav（DCPoke，26.1 s）[S26]、Cracking Earthquake（uagadugu，11.9 s）[S27]。
- **CC0 候选清单（约 130 条）**见 `SOURCES.md` §D；高价值首选（按 [AUDIO] 分类）：
  - 天气：Rain and Thunder 4（32.9 s）、Heavy Thunder Strike（62.0 s）、Thunder.ogg（15.8 s）、Thunder Clap（76.1 s）、Autumn wind and dry leaves（42.9 s）、Winds（35.0 s）、desertwind1FINAL（20.0 s）[S23][S22]。
  - 火/熔岩：Fire Crackling 01（34.2 s）、Fire in the stove（60.9 s）、fire crackles（50.9 s）、Volcano.wav（55.4 s）、YasurVolcanoe（109.8 s）[S22]。
  - 地质/水：Cracking Earthquake（11.9 s）[S27]、earthquake3（66.0 s）、Water_Flood_enhanced（28.3 s）、Big waves hit land（297.8 s）、Stream River Water Up Close（68.9 s）、Waterfall（64.0 s）、Brook 2（37.3 s）[S22]。
  - 生态：Birds Singing 03（26.1 s）[S26]、Spring Birds Loop（146.0 s）、Owl Hoot（4.4 s）、crickets（15.6 s）、Cicadas（45.8 s）、FrogsAndCrickets（81.1 s）、Wolf howl（8.1 s）、Cow moos（14.3 s）、Sheep bleating（15.5 s）、Horse_Whinny（6.9 s）、Rooster（3.0 s）、Grizzly Bear growl（54.0 s）、Deer Meewing 01（15.8 s）[S22]。
  - 人类/战斗：sword-01（1.6 s）[S25]、FX_bow&arrow（0.5 s）、Arrow Impact（0.6 s）、Felling a tree with an axe（15.8 s）、Hammering 2（1.6 s）、Anvil Hit 2（1.4 s）、Footsteps in Hard Crunchy Snow（91.8 s）、babycry（24.8 s）、Cough (3)（0.9 s）、UnderwaterDrowning01（28.7 s）、Crowd Cheering（13.2 s）[S22]。
  - 文明/环境：Epic angry boat/Inception Sound effect（3.0 s，号角式）、School bell（3.7 s）、Ding Ding Small Bell（14.2 s）、Coin dropping（2.3 s）、Crowded street at medieval market（9.6 s）、Tavern_Ambience_Inside_Laughter（37.5 s）、SFX UI Button Click（0.2 s）、Access Denied（0.2 s）[S22]。
- **采用前动作**：对每条入选音打开单音页核对 License 段（与搜索过滤结果一致）并保存快照；`license_listed=Creative Commons 0`；不得把 CC-BY-NC 结果混入。

### 1.4 Sonniss #GameAudioGDC（条件白名单，重点）

- 页面原文：所有音效 “royalty free and commercially usable. No attribution is required … unlimited number of projects for the rest of your lifetime”，但 “licensed for media production (games, film, TV, interactive projects) only. Use for AI/ML training is strictly prohibited under our license terms”[S28]。
- 许可全文（**v2.0，2026-08-27 生效**）[S29] 要点：
  - 授权：全球、非独占、免版税；无限项目、终身；可修改；个人与商业项目均可用；**无需署名**；可在项目中同步/公开表演复制（games/films/TV/interactive）。
  - 限制：不得“modify … with intent to claim authorship of the original recording”；不得原样出售；不得以音效形式分发、发布、再许可或提供给他人（无论是否修改、重设计，无论单独还是作为音效库/素材包/SDK）；“Re-designed and manipulated sounds remain licensed material”。
  - **NO AI TRAINING OR USAGE**：明令禁止用于训练、开发、增强生成式音频等 AI 技术，也不得再许可该权利。
  - 成品项目可正常发布/出售；同团队内共享允许；官方种子可续种；适用英国法；**下载日版本为准**（历史版本另有归档）。
- **规模**：GDC 2015–2024 共 8 个合集；GDC 2024 为 9 卷共 **23.5 GB**；2025 年未发布（并入 2026 另页）[S28]。体量巨大，适合“离线素材池 + 人工挑选”而非入库全量。
- **建议**：列入**条件白名单**（AA-01）：只允许人工选定片段经剪辑/EQ/重合成后入包；每文件 `source_id=gdc2024_bundleN`、`license_listed="Sonniss GDC Bundle EULA v2.0 (2026-08-27)"`、`approved_by=main`、`ai_assisted=false`（若被 AI 工具处理则违反其 EULA？——注意：其禁止“用于训练 AI”，未禁止用普通 EQ/剪辑软件处理，但任何 AI 降噪/生成重合成工具须谨慎，建议 Sonniss 来源一律不走 AI 工具链）；保存许可页 PDF/HTML 快照；`notes` 标 `no_redistribute_as_pack; no_ai_training`。

### 1.5 itch.io 免费/付费音频包（逐包读正文）

- **SubspaceAudio — 400 Indie Game Music Loops**：页面 License 明确 **CC BY 4.0**，作者在评论区确认 “all licenses are CC BY 4.0”；最低价 **$79.90**，zip 950 MB [S30]。注意这与其 OGA 免费包（4/5 Chiptunes、512 SFX、均为 CC0）不同；**付费包是 CC-BY 4.0，可商用但须署名**，采购后完全符合白名单 T2。
- **Andrew Sitkov Music**：`Free Music Starter Pack`（20 tracks、34 WAV、WAV zip 595 MB、**OGG zip 83 MB**）——商用/个人可用、**免署名**、可编辑/循环/裁剪/变调/改速、**不得转售或再分发**、**No generative AI** [S44]；主页另有 Music Loops Mini Set 1–3（各 50 loops）及多个低价包（需逐包核验许可）[S43]。
- **itch.io 通用规则**：免费≠可商用（ART-P §6.5 已述）；本报告抽检的包中，同一作者在 itch 用自定义许可、在 OGA 用 CC0 的情况真实存在（SubspaceAudio），因此**同一作者的素材也要逐页读许可**，不得凭作者推断。

### 1.6 Wikimedia Commons

- 只接受自由内容：明确自由许可或公共领域；不接受 fair use；不接受仅 CC BY-NC-SA 的媒体；要求允许“任何人、任何时间、任何目的”使用 [S31]。
- 音频文件以 CC-BY-SA / CC-BY / CC0 / PD 混合为主；**以 CC-BY-SA 居多，默认禁**；仅当单文件页明确 CC0/PD/CC-BY 4.0/OGA-BY 时才可采用，并按逐页留证流程登记（本次未取单文件页，列为“备用来源”）。

### 1.7 其他站点逐项核查结论（含禁例）

| 站点 | 核查结果 | 判定 |
|---|---|---|
| Pixabay | 许可页被 Cloudflare 拦截（“Just a moment…”），未取得原文 [S32]；其 Content License 并非 CC0 且限制独立分发音频（业界常见理解，[待验证]） | ❌ 默认禁；若要用须人工打开条款并请主进程裁决 |
| Zapsplat | Standard License：Basic 免费可商用/广播，**必须署名 “ZapSplat”**，仅 mp3、限额；Premium 免署名；禁止独立再分发 [S33] | ⚠️ 条件候选；非 CC，署名成本高，优先级低于 CC0 包 |
| BBC Sound Effects | 30,000+ 条；主页仅写 “personal/educational projects, or licence them for use”；/license、/faq 为 JS 壳无法取得细节 [S34] | ❌ 禁（商用须另购授权） |
| Free Music Archive | 逐曲 CC（BY/BY-SA/BY-NC 等），"FMA cannot license original work to you"；须逐曲核 [S35] | ⚠️ 仅作“逐曲白名单”来源，不做批量 |
| FreePD.com | 站点已永久关闭（2008–2025）[S41] | ❌ 禁 |
| Musopen | Cloudflare 拦截 [S42] | ❌ 暂禁 |
| Purple Planet | 抓取内容为不相干音乐平台模板（SourceAudio 管理页文案），无法核验 [S38] | ❌ 暂禁 |
| Abstraction Music | 自定义：先联系、必署名、收入项目建议 ≥$2/月 Patreon、部分 OST 禁用于游戏；Sketchbook 为 2024 公共领域项目 [S39] | ❌ 整体禁；仅可评估 Sketchbook（PD）单独条目 |
| Incompetech | CC-BY 4.0（免费、须署名）或付费 Standard License；1,443 首 JSON 目录 [S36][S37] | ✅ 白名单 T2（CC-BY 4.0） |
| Scott Buckley | “All music is licensed under Creative Commons Attribution 4.0” [S40] | ✅ 白名单 T2（CC-BY 4.0） |

---

## 2. CC0 / OGA-BY / CC-BY 4.0 音乐候选（≥30 条；按 AUDIO_PLAN §3.3 十六曲适配）

> **说明**：① 曲名/作者/许可/文件来自各自单页（OGA [S50–S100]）或官方目录（Incompetech [S37]）；② OGA 页面不标时长，表中写“文件大小”，时长需下载后 `ffprobe` 实测 `[待实测]`；只有 `The Field Of Dreams` 在描述中自述约 1:24；Incompetech 时长/配器/BPM 来自官方 JSON [S37]；③ `署名` 列：CC0 = 不要求（仍登记）；OGA-BY/CC-BY 4.0 = 必须；④ “适配”列给出 [AUDIO] §3.3 曲目编号与建议角色。  
> **优先原则**：签名曲（#1 主菜单、#12/#13 末日、S5/S6、S1）优先原创/外包；下列独立作品可作 M1 临时曲（temp）或经授权后的非签名曲。若最终采用 CC-BY 4.0 曲目，必须按 §6.1 模板署名并注明修改。

### 2.1 OGA 白名单可用曲目（36 条中含白名单许可；此处列 30 条代表）

| # | 曲名 | 作者 | 许可（采用） | URL | 时长/文件 | 风格/配器 | 适配 [AUDIO] 曲目 | 署名 |
|---:|---|---|---|---|---|---|---|---|
| M01 | Town Theme RPG | cynicmusic | CC0 | [S96] https://opengameart.org/content/town-theme-rpg | MP3 1.3 MB（时长未标注） | 竖琴+竖笛，田园/RPG 城镇，calm | #3 `mus_peace_dawn` 首选 | 不要求 |
| M02 | Battle Theme A | cynicmusic | CC0 | [S54] https://opengameart.org/content/battle-theme-a | MP3 3.3 MB | 史诗弦乐+号角，RPG 战斗 | #6 `mus_war_march` 备选 | 不要求 |
| M03 | The Field Of Dreams | pauliuw | CC0 | [S94] https://opengameart.org/content/the-field-of-dreams | MP3 3.4 MB；描述自述 **约 1:24** | 电影感/RPG 器乐，循环感 | #2 `mus_genesis_awakening` 首选 | 不要求 |
| M04 | Snowfall（含 looped 版） | Kistol | CC0 | [S89] https://opengameart.org/content/snowfall | OGG 1.1 MB / loop 877.5 KB；q5 160 kbps VBR | 钢琴华尔兹，冬夜/摇篮 | #5 `mus_peace_night` | 不要求 |
| M05 | Crystal Cave (song18) | cynicmusic | CC0 | [S61] https://opengameart.org/content/crystal-cave-song18 | MP3 534.9 KB | 低音+石材/钟+琶音，洞穴/解谜，易循环 | #8 `mus_cataclysm_omen` / #2 变体 | 不要求 |
| M06 | Mysterious Ambience (song21) | cynicmusic | CC0 | [S82] https://opengameart.org/content/mysterious-ambience-song21 | MP3 466.3 KB | 钢琴织体+琶音，神秘洞穴 | #8 `mus_cataclysm_omen` | 不要求 |
| M07 | Enchanted Tiki 86 | cynicmusic | CC0 | [S68] https://opengameart.org/content/enchanted-tiki-86 | MP3 3.7 MB | 黑暗、催眠氛围 | #8 / #16 变体 | 不要求 |
| M08 | Menu Music | mrpoly | CC0 | [S81] https://opengameart.org/content/menu-music | WAV 8.4 MB | 无明确情绪、可循环（作者自述用 GarageBand/Apple Loops，有版权疑虑） | **仅占位**，不建议定稿 | 不要求 |
| M09 | Free Music Pack（7 首） | Alexander Ehlers（tricksntraps） | CC0 | [S72] https://opengameart.org/content/free-music-pack | ZIP 31.4 MB，7 曲，44.1 kHz MP3 | 管弦/摇滚/实验；标签含 war、march、choir、sad、magic、harp | #6/#12/#15 选曲池 | 不要求 |
| M10 | 4 Chiptunes (Adventure) | Juhani Junkala（SubspaceAudio） | CC0 | [S50] https://opengameart.org/content/4-chiptunes-adventure | OGG zip 8.1 MB（4 曲）；无缝循环 | Chiptune/冒险，轻松 | #16 `mus_arcade_whimsy` | 不要求 |
| M11 | 5 Chiptunes (Action) | Juhani Junkala（SubspaceAudio） | CC0 | [S51] https://opengameart.org/content/5-chiptunes-action | zip 49.6 MB（5 曲） | Chiptune/动作 | #16 / #6 变体 | 不要求 |
| M12 | Fast fight / battle music | Bonsaiheldin | CC0 | [S70] https://opengameart.org/content/fast-fight-battle-music | WAV 4.7 MB / OGG 502.1 KB | 快速战斗（偏科幻/太空） | #7 `mus_war_siege` 备选 | 不要求 |
| M13 | Bossa Nova（8bit Bossa） | Joth | CC0 | [S57] https://opengameart.org/content/bossa-nova | MP3 1.2 MB | 8-bit Bossa，129 bpm，轻松 | #4 `mus_peace_hearth` / #16 | 不要求 |
| M14 | rain and thunders | kindland | CC0 | [S86] https://opengameart.org/content/rain-and-thunders | OGG 6.8 MB | 雨/雷/风暴环境（非音乐） | G 类 `wx_rain_heavy` 参考 | 不要求 |
| M15 | Cave Theme | HaelDB | CC0（OGA-BY 可选） | [S58] https://opengameart.org/content/cave-theme | OGG 3.2 MB | 神秘洞穴氛围 | #8 / #10 | 不要求 |
| M16 | Creepy Forest (F) | HaelDB | CC0（OGA-BY 可选） | [S60] https://opengameart.org/content/creepy-forest-f | OGG 10.8 MB | 森林诡异氛围（电吉他+氛围） | #8 `mus_cataclysm_omen` | 不要求 |
| M17 | Tragic ambient main menu | HaelDB | CC0（OGA-BY 可选） | [S97] https://opengameart.org/content/tragic-ambient-main-menu | OGG 2 MB | 悲剧/末世主菜单氛围 | #13 `mus_endgame_ashes` | 不要求 |
| M18 | Chill Main Menu music | HaelDB | CC0（OGA-BY 可选） | [S59] https://opengameart.org/content/chill-main-menu-music | OGG 1.8 MB | 怪诞但不吓人，可循环加载/菜单 | #1 备选 | 不要求 |
| M19 | Lost in the meadows | HaelDB | CC0（OGA-BY 可选） | [S80] https://opengameart.org/content/lost-in-the-meadows | FLAC 4.9 MB | 极舒缓无方向感田园 | #3 `mus_peace_dawn` | 不要求 |
| M20 | Feel good island | HaelDB | CC0（OGA-BY 可选） | [S71] https://opengameart.org/content/feel-good-island | FLAC 4.6 MB / OGG 1.6 MB | 俏皮钢琴+马林巴+鼓 | #16 `mus_arcade_whimsy` | 不要求 |
| M21 | Town in ruins loop | HaelDB | CC0（OGA-BY 可选） | [S95] https://opengameart.org/content/town-in-ruins-loop | OGG 955.6 KB | 废墟城镇 | #15 `mus_sorrow_famine` | 不要求 |
| M22 | Osare (Unrest Theme) | HaelDB | CC0（OGA-BY 可选） | [S84] https://opengameart.org/content/osare-unrest-theme | OGG 4.1 MB | 吉他/长笛/弦乐，慢速城镇不安 | #4 / #15 | 不要求 |
| M23 | Bleeding out | HaelDB | CC0（OGA-BY 可选） | [S56] https://opengameart.org/content/bleeding-out | FLAC 11.3 MB / OGG 1.9 MB | 悲伤小提琴氛围 | #15 `mus_sorrow_famine` | 不要求 |
| M24 | Spooky Dungeon | You’re Perfect Studio | CC0（CC-BY 4.0/OGA-BY 可选） | [S92] https://opengameart.org/content/spooky-dungeon | OGG 496.8 KB | 8-bit 地牢、无缝循环 | #8 备选 / #16 | 不要求 |
| M25 | Gone Fishin’（3 首） | You’re Perfect Studio | CC0（多许可） | [S74] https://opengameart.org/content/gone-fishin | 3×MP3（3.5/2.3 MB 等） | 班卓/乡村/蓝草，慵懒可循环 | #4 `mus_peace_hearth` | 不要求 |
| M26 | Sylvan Waltz（含 loop 版） | Otto Halmén | **OGA-BY 3.0**（CC-BY 3.0 可选） | [S93] https://opengameart.org/content/sylvan-waltz-standard-looped-version | WAV 32.5 MB / MP3 4.9 MB；loop 说明：intro 约 11.080 s 接 main | 凯尔特/精灵森林华尔兹，竖琴+管弦 | #1 备选 / #4 / #3 | **必须** |
| M27 | Death Is Just Another Path | Otto Halmén | **OGA-BY 3.0**（CC-BY 3.0 可选） | [S64] https://opengameart.org/content/death-is-just-another-path | WAV 26.1 MB / OGG 4.6 MB；44.1 kHz/24-bit 渲染 | 慢速悲伤管弦，渐强宏大 | #15 / #13 | **必须** |
| M28 | Battle in the winter | jobromedia | **OGA-BY 3.0**（CC-BY 3.0/GPL 3.0 可选） | [S53] https://opengameart.org/content/battle-in-the-winter | MP3 10.5 MB | 高节奏交响战斗（RPG boss） | #7 `mus_war_siege` | **必须** |
| M29 | Generic 8-bit JRPG Soundtrack | AVGVSTA | **CC-BY 4.0**（CC-BY 3.0/OGA-BY 3.0 可选） | [S73] https://opengameart.org/content/generic-8-bit-jrpg-soundtrack | ZIP 26.7 MB（多曲）+ 源 | NES 限制风 JRPG，含循环与事件短曲 | #16 / #4 / stinger S9 | **必须** |
| M30 | Battle themes（多首） | Alexandr Zhelanov | CC-BY 4.0 | [S55] https://opengameart.org/content/battle-themes | ZIP 7.4 MB（MP3） | 战斗主题（羽管键琴/古典/氛围） | #6 备选 | **必须** |
| M31 | Destiny | Alexandr Zhelanov | CC-BY 4.0 | [S65] https://opengameart.org/content/destiny | WAV 53.8 MB | 史诗 trailer | #12 `mus_endgame_eclipse` 备选 | **必须** |
| M32 | Epic Orchestral Fantasy Theme | linxiaoma | CC-BY 4.0 | [S69] https://opengameart.org/content/epic-orchestral-fantasy-theme | FLAC 8.3 MB / MP3 2.6 MB | 强旋律管弦，适合 trailer/主标题 | #1 临时曲 / #12 | **必须** |
| M33 | JRPG Collection | Yubatake | CC-BY 4.0 | [S78] https://opengameart.org/content/jrpg-collection | FLAC zip 97.4 MB / MIDI+OGG zip 12.1 MB | 8-bit JRPG 合集（可混搭） | #3/#4/#16 池 | **必须** |
| M34 | Land of fearless | Alexandr Zhelanov | CC-BY 4.0 | [S79] https://opengameart.org/content/land-of-fearless | MP3 2.4 MB / OGG 3.5 MB | 维京口音史诗/民族/战斗 | #11 `mus_myth_dragon` / #6 | **必须** |
| M35 | World Map | Scrabbit | CC-BY 4.0 | [S100] https://opengameart.org/content/world-map-1 | MP3 7.8 MB | JRPG 大地图，开阔草原 | #3 `mus_peace_dawn` | **必须** |
| M36 | RPG Title Screen Music Pack（19 首） | Irrational Machines 等 19 位 | CC-BY 4.0 | [S88] https://opengameart.org/content/rpg-title-screen-music-pack | 19 首 WAV（首文件 25.4 MB） | RPG 标题画面循环曲（Music Weeklies） | #1 `mus_menu_overture` 选曲池 | **必须**（逐首列作者） |

### 2.2 Incompetech / Kevin MacLeod（CC-BY 4.0；时长/配器/BPM 来自官方 JSON [S37]）

> 许可页写明 CC 免费但“requires that you credit the music”，CC 链接为 `creativecommons.org/licenses/by/4.0/` [S36]。署名模板：`"<title>" Kevin MacLeod (incompetech.com) Licensed under Creative Commons: By Attribution 4.0 License http://creativecommons.org/licenses/by/4.0/`（并按许可注明是否修改）。

| # | 曲名 | 时长 | BPM | 配器 | 官方 feel / 描述 | 适配 |
|---:|---|---:|---:|---|---|---|
| M37 | The Britons | 5:07 | 180 | Lute, Recorder, Drums, Flute, Guitar | Ren Faire, Medieval；“Tavern music like from the olden days” | #4 `mus_peace_hearth` |
| M38 | Achaidh Cheide | 2:14 | 90 | Fiddle, Harp, Whistle, Bouzouki, Dulcimer | Dark, Driving；“Traditional Irish-sounding” | #3 / #1 |
| M39 | Celtic Impulse | 2:38 | 144 | Hammer Dulcimer, Harp, Bouzouki, Tin Whistle | Dark, Driving, Mystical；D Dorian 民谣 | **#1 `mus_menu_overture` 强候选（D Dorian，与 [AUDIO] 调式一致）** |
| M40 | Fiddles McGinty | 3:27 | 174 | Uilleann Pipes, Recorder, Guitar, Bass, Percussion | Bouncy, Bright, Uplifting（Jig/Reel） | #4 `mus_peace_hearth` |
| M41 | Minstrel Guild | 3:06 | 216 | Shawm, Recorder, Fiddle, Pipes, Percussion | Bouncy, Bright；“Music from the 1400s” | #4 |
| M42 | Master of the Feast | 3:48 | 122 | Crumhorns, Lute, Guitar, Zither, Flute, Percussion | Bouncy, Bright, Humorous；“Old time party music” | #4 / `civ_festival` |
| M43 | Teller of the Tales | 3:32 | 130 | Lute, Guitar | Calming, Mysterious, Somber | #3 / #5 |
| M44 | The Pyre | 3:53 | 54 | Cellos, Mandolin, Percussion, Violins | Eerie, Epic, Mystical, Somber；“vaguely medieval” | #15 / #8 |
| M45 | Heroic Age | 1:37 | 129 | Flutes, Clarinets, Oboes, Trombones, Tuba, Cellos, Basses… | Action, Bright, Driving, Epic | #14 `mus_era_triumph` / S7 |
| M46 | The Descent | 3:12 | 103 | French Horns, Trombones, Tuba, Violins, Percussion, Trumpet | Action, Dark, Driving, Epic, Intense | #6 `mus_war_march` |
| M47 | Clash Defiant | 6:16 | — | Basses, Cellos, War Horn, Brass, Percussion, Choir | Aggressive, Driving, Dark, Suspenseful（战斗） | #7 `mus_war_siege` / #12 |
| M48 | Five Armies | 2:36 | — | Cellos, French Horns, Trombones, Violins, Marimba, Trumpet… | Action, Aggressive, Epic, Intense | #7 / #11 |
| M49 | Volatile Reaction | 2:45 | — | Brass, Trombone, French Horn, Tuba, Contrabassoon, Bass… | Action, Aggressive, Dark, Intense（7/4 拍） | #7 |
| M50 | Crusade | 3:19 | 89 | French Horns, Trombones, Percussion, Trumpets | Dark, Epic, Somber, Suspenseful | #6 / #11 |
| M51 | Virtutes Instrumenti | 4:22 | 56 | Viol, Drone | Calming, Mystical, Somber, Uplifting；基于 11 世纪宗教音乐 | #10 `mus_myth_sanctum` |
| M52 | Gregorian Chant | 3:14 | — | Synth, Choir | Mystical, Somber（作者自述“非真实格里高利圣咏”） | #10 / S5 合唱层 |
| M53 | Angevin | 4:41 | — | Flute, Lute, Choir, Percussion | Calming, Dark, Mystical, Somber；慢速文艺复兴 | #3 / #10 |
| M54 | Frost Waltz | 2:15 | — | Celesta, Glockenspiel, Basses, Cellos, Violas, Violins… | Calming, Mysterious, Mystical | #5 `mus_peace_night` |
| M55 | Impact Lento | 3:31 | 60 | Synths, Choir | Epic, Mysterious, Relaxed；“warm but thin textures” | #2 `mus_genesis_awakening` |
| M56 | Lightless Dawn | 6:20 | — | Synths, Percussion, Strings, Bells | Dark, Eerie, Mystical, Somber, Unnerving | #12 `mus_endgame_eclipse` |
| M57 | Controlled Chaos | 5:52 | — | Synths, Percussion | Dark, Eerie, Intense, Mysterious, Suspenseful | #9 `mus_cataclysm_ruin` |
| M58 | The Dread | 3:18 | — | Synth | Dark, Eerie, Mysterious（慢、低沉） | #8 `mus_cataclysm_omen` |
| M59 | Evening of Chaos | 4:42 | — | Piano, Percussion, Synths, Strings, Brass, Glockenspiel | Dark, Eerie, Mysterious, Suspenseful, Unnerving | #9 / #8 |
| M60 | Heartbreaking | 1:36 | 72 | Piano | Calming, Somber | #15 短片/过渡 |
| M61 | Bittersweet | 3:22 | — | Synth, Cello, Piano, Choir | Calming, Relaxed, Somber | #15 / #13 |
| M62 | Monkeys Spinning Monkeys | 2:05 | 144 | Flutes, Violin, Viola, Cello | Bouncy, Bright, Humorous, Uplifting；可循环 | #16 `mus_arcade_whimsy` |
| M63 | Fluffing a Duck | 1:07 | — | Tuba, Flute, Trombones, Bass Clarinet, Clarinet, Percussion | Bouncy, Bright, Humorous | #16 / A 类横幅 |
| M64 | Carefree | 3:25 | — | Ukulele, Guitar, Marimba, Glockenspiel, Percussion | Bouncy, Bright, Calming, Uplifting | #16 / #3 |
| M65 | Sneaky Snitch | 2:17 | — | Oboe, Strings, Snare Drum | Bouncy, Dark, Humorous, Mysterious | #16 |
| M66 | Eternal Hope | 4:44 | — | Piano, Strings, Helicon, French Horn, Choir | Calming, Uplifting, Relaxed（渐强） | #2 / #14 |
| M67 | Our Story Begins | 1:25 | — | Winds, Strings, Brass, Percussion, Choir | Epic, Suspenseful, Uplifting | #2 intro / S1 |
| M68 | Dreamy Flashback | 2:07 | — | Harp, Bells, Pizzicato Strings | Bouncy, Bright, Mystical；lydian 琶音 | #2 / #10 |
| M69 | Sovereign | 6:12 | — | Piano | Dark, Calming（a 小调钢琴独奏） | #5 / #13 |
| M70 | Stay the Course | 4:32 | — | Synths, Percussion | Suspenseful, Dark, Calming | #8 `mus_cataclysm_omen` 备选 |

> 说明：M37–M69 的时长/BPM/配器/feel 均为 `pieces.json` 原文；未列出的曲目可在 JSON 内按 `feel`/`instruments` 检索（1,443 首）。若采用，需逐首核对现站页面并保存 JSON 条目快照。签名曲不建议直接用 Incompetech 既有曲（辨识度高、易被他作使用）；M1 临时曲可用。

### 2.3 Scott Buckley（CC-BY 4.0）与 Andrew Sitkov（自定义；条件白名单）

| # | 曲名/包 | 作者 | 许可 | URL | 时长 | 风格 | 适配 | 署名 |
|---:|---|---|---|---|---|---|---|---|
| M71 | And Then We Rest | Scott Buckley | CC-BY 4.0 | [S40] https://www.scottbuckley.com.au/library/ | 首页未标 [待实测] | 图书馆称 production music library（电影/游戏/media） | #13 / #3 | 必须 |
| M72 | The Weight of Air – Katabasis I/II、Anabasis I/II | Scott Buckley | CC-BY 4.0 | [S40] | 未标 [待实测] | 同上（组曲） | #12 / #2 | 必须 |
| M73 | Phoenix (2026) / Starfire / Born Of The Sky | Scott Buckley | CC-BY 4.0 | [S40] | 未标 [待实测] | 同上 | #14 / #11 | 必须 |
| M74 | Song Of The Forge / Memories Of Stone / Penumbra | Scott Buckley | CC-BY 4.0 | [S40] | 未标 [待实测] | 同上 | #6 / #10 / #8 | 必须 |
| M75 | Free Music Starter Pack（20 曲/34 WAV） | Andrew Sitkov Music | 自定义（商用、免署名、可改、禁转售/再分发、无 AI） | [S44] https://andrewsitkov.itch.io/free-music-starter-pack-for-games-video-streams | 包：WAV zip 595 MB；**OGG zip 83 MB** | 9 类：chiptune/electronic/orchestral/retro/rock…（含循环版） | #16/#3/#4/#6 选曲池 | 不要求（仍登记） |
| M76 | Music Loops Mini Set / 2 / 3（各 50 loops） | Andrew Sitkov Music | 需逐包核验（主页列为 royalty-free） | [S43] https://andrewsitkov.itch.io/ | 未购 [待实测] | action/battle/fantasy/medieval/mystical… | 备选池 | 待核 |

### 2.4 优秀但许可不在白名单的曲目（仅记录，默认不入主线；Q-AA-03）

| 曲名 | 作者 | 许可 | URL | 说明 |
|---|---|---|---|---|
| Woodland Fantasy | Matthew Pablo | CC-BY 3.0 | [S99] | 中世纪田园叙事曲（真小提琴）——质量最接近 [AUDIO] #3，但 CC-BY 3.0-only |
| Enchanted Festival | Matthew Pablo | CC-BY 3.0 | [S67] | 凯尔特/中世纪节庆（风笛、哨笛、鲁特琴）——最接近 #4 |
| Dark Descent / Dream Raid / Heroic Demise / Snowland Town | Matthew Pablo | CC-BY 3.0 | [S63][S66][S76][S90] | 史诗合唱/动作/英雄/冬日——均 CC-BY 3.0-only |
| 多首（Mystical Theme、Rise of Spirit、Heroic Minority、Path to Lake Land 等） | Alexandr Zhelanov | CC-BY 3.0 | [S83][S87][S77][S85] | 同一作者另有 CC-BY 4.0 曲（M30/M31/M34）可优先选 |
| Dark Ambience Loop | qubodup | CC-BY 3.0 + GPL | [S62] | 黑暗循环；不可用 |
| Adventure Begins（little town orchestral） | bart | CC-BY 3.0/SA/GPL/LGPL | [S52] | 不可用 |
| Happy Arcade Tune | rezoner | CC-BY 3.0 | [S75] | 不可用 |
| Soft Mysterious Harp Loop | VWolfdog | CC-BY 3.0 | [S91] | 不可用 |
| Snowland Town / Winds of Stories | Matthew Pablo / HorrorPen | CC-BY 3.0 | [S90][S98] | 不可用 |

**建议**：对 M99 这类“最贴合但 CC-BY 3.0-only”的曲目，可由主进程发邮件请作者改为 CC-BY 4.0 或 OGA-BY 4.0（OGA 允许作者改许可，但已发布版本仍受原许可；需作者在页面更新许可或出具书面许可并留证）；若不改，**只可参考其配器与情绪，不采用**。

---

## 3. 合成 / 程序化音频工具与许可

### 3.1 工具清单（2026-12-17 核验）

| 工具 | 类型 | 许可 | 活跃度/版本线索 | 输出归属与坑 | 建议用途 |
|---|---|---|---|---|---|
| **jsfxr** [S202] | Web/JS 音效生成 | **Unlicense**（公有领域） | 506★；2026-05-05 推送 | 生成音效归使用者；可导出 wav/base64 | 原型期 UI/神力/合成草稿（[AUDIO] §5.4 已列） |
| **sfxr** [S201] | 桌面音效生成 | **MIT** | 作者页面声明 | 同上 | 参考算法（与 jsfxr 同源） |
| **Bfxr** [S203] | 音效生成（Flash/AIR） | **Apache-2.0**（仓库 README 注明） | 1,037★；2025-04-17 | 需 AIR/Flash 运行环境，已过时；输出归使用者 | 不推荐入管线，仅算法参考 |
| **rFXGen** [S205] | 桌面音效生成（raylib） | **Zlib** | 531★；2026-11-11 | 输出 WAV 归使用者 | 可作离线备用草稿工具 |
| **ChipTone** [S204] | Web 音效生成 | 工具免费；**输出 CC0** | itch 页面 | 输出 CC0 可直接入白名单（仍登记工具） | UI/8-bit 变体来源 |
| **LabChirp** [S206] | Windows 音效生成 | 免费但不声明开源许可 | 站点活跃 | 输出归使用者（推定 `[推断]`）；软件不可再分发 | 仅个人草稿，不进可复现管线 |
| **FamiStudio** [S214] | NES 音乐编辑器 | **MIT** | 1,987★；2026-12-12 | 导出 WAV/NSF 等；自带 NES 音色为合成 | `mus_arcade_whimsy`/8-bit 变体、stinger 上行琶音 |
| **Bosca Ceoil Blue** [S215] | 简易作曲 | **MIT** | 原版已归档，Blue 活跃 | 输出归使用者 | 快速出 loop 草稿 |
| **LMMS** [S207] | DAW | **GPL-2.0** | 10,839★；2026-12-17 | 输出归使用者；**内置 demo 工程/预设采样需逐项核许可** | 内部制作 loop/分层编曲（工程不入包） |
| **Ardour** [S208] | DAW | **GPL-2.0** | 站点活跃 | 同上 | 录音/剪辑/母带 |
| **REAPER** [S209] | DAW（专有） | 商业许可 $60（折让）/ $225（商用） | 8.99 前升级免费 | 输出归使用者；不得要求团队无许可使用 | 可选外包方工具；构建管线不依赖 |
| **SuperCollider** [S210] | 声音编程/合成 | **GPL-3.0** | 6,885★；2026-12-17 | 合成输出归使用者 | 程序化环境床/复杂合成参考 |
| **Csound** [S211] | 声音编程语言 | **LGPL-2.1+** | 1,538★；2026-12-15 | 同上 | 离线环境/魔法音渲染脚本 |
| **Sonic Pi** [S213] | 编程音乐 | 主码 **MIT** | 12,339★；2026-12-16 | **内置 samples 逐文件独立许可**（部分 freesound 来源，arovane_ 特殊）；`use_sample` 前须查 etc/samples/README.md | 可用其合成引擎生成原创；不得把自带 samples 当 CC0 入包 |
| **TidalCycles** [S212] | live coding | **GPL-3.0** | 2,844★；**仓库已归档**（2025-06-13 最后推送） | 输出归使用者 | 不作依赖 |
| **Audacity** [S216] | 音频编辑 | **GPL-3.0** | 19,364★；活跃 | 输出归使用者；联网/遥测版本注意隐私 | 人工剪辑/EQ/降噪（人工操作，构建期不要求） |
| **Tenacity** [S217] | Audacity 分支 | **GPL-2.0** | 839★；镜像 | 同上 | 无遥测替代 |
| **SoX** [S218] | CLI 音频处理 | 应用 GPL / libsox LGPL | — | 构建期 CLI，不随游戏分发 | 重采样/裁剪/静音检测备选 |
| **FFmpeg / ffprobe** [S219][S220] | CLI 编解码/测量 | LGPL-2.1+（含 GPL 组件时整体 GPL） | — | 构建期 CLI，不随游戏分发 | `aresample=48000`、`ebur128=peak=true`、`loudnorm`、`libvorbis` |
| **vorbis-tools** [S224] | `oggenc/ogginfo` | GPL-2.0 | 90★；镜像 | 构建期 | 编码备选 |
| **opus-tools** [S223] | `opusenc` 等 | 2-clause BSD | 288★；2026-11 | 构建期 | 仅当未来 kira 支持 Opus 才需要 |
| **loudness-scanner** [S225] | 响度扫描 | MIT | 148★；2023-10 后无提交 | 陈旧 | 不推荐做 CI 依赖 |
| **libebur128** [S226] | R128 库 | MIT | 505★；2026-11-20 | 可嵌入 Rust/C 工具 | 如需自研测量器 |
| **hound**（Rust crate）[S227] | WAV 读写 | Apache-2.0 | 3.5.1（2023-09-25） | 链接进 `synth_sfx` | `synth_sfx` 写 48 kHz/16-bit WAV |

### 3.2 工具许可 vs 作品许可（写给 R4 与外包的硬规则）

1. **工具许可管“软件的分发/修改”，不传染输出作品**：GPL/LGPL 的 LMMS/Ardour/SuperCollider/Csound/FFmpeg/Audacity 产出的音频，其著作权归创作者/项目；我们没有义务把音频以 GPL 发布。MIT/Apache/BSD/Zlib/Unlicense 工具同理。此结论为通行法律理解与各项目 FAQ 口径的归纳 `[推断]`；发版前如需可请法务复核（不影响当前选型）。
2. **真正会“传染”的是工具自带的素材**：DAW 安装包里的 demo 采样、合成器预置（preset 内嵌波形）、第三方 sample library、Sonic Pi 的 `etc/samples/`（逐文件独立许可，含 freesound 来源）[S213]。规则：**凡非自录/非白名单/非自研合成的采样一律不得进入 `assets/audio/src/`**；使用 Sonic Pi 时只用 `synth`/`sample` 中许可明确为 CC0/白名单的文件并登记；使用 LMMS/Ardour 时禁用带版权 sample 的 demo 工程素材。
3. **可复现性规则**：构建管线（CI）只能依赖开源可离线工具（`synth_sfx` + FFmpeg + 可选 oggenc + jsfxr 导出）；DAW/REAPER 仅作人工制作环节，产出以 48 kHz WAV/FLAC 母带入 `src/`；工程文件可选存 `src/projects/`（体积大，不入包）。
4. **`synth_sfx` 依赖建议**：`hound = "=3.5.1"`（Apache-2.0，WAV 写入）[S227]；如做响度自检可加 `libebur128` 或直接调用 FFmpeg CLI；`serde`/`ron` 如需读 `sound_defs.ron`（与项目一致）。

---

## 4. Rust / Bevy 音频技术核查（bevy_kira_audio 0.27.1 × Bevy 0.20.1）

### 4.1 版本与 feature 实测（crates.io API / GitHub，2026-12-17）

| 组件 | 实测事实 | 来源 |
|---|---|---|
| `bevy_kira_audio` | **0.27.1**（2026-10-13）；MIT OR Apache-2.0；593,547 下载（近期 64,099）；features：`default=["ogg","spatial"]`，可选 `flac`、`mp3`、`wav`、`settings_loader` | [S230] |
| 依赖（0.27.1） | `bevy_app/bevy_asset/bevy_ecs/bevy_platform/bevy_reflect ^0.20`、`kira ^0.12.1 [cpal]`、`ron ^0.12`（settings_loader）、`serde`；`spatial` → `bevy_curve/bevy_math/bevy_transform ^0.20` | [S233] |
| README | “play ogg, mp3, flac, and wav … supports web builds”；通道级 pause/stop/volume/playback speed/panning；`loop_from`、`fade_in(AudioTween::new(...))`、`with_effect(FilterBuilder…)`、`with_panning`、`with_playback_rate`、`with_volume`、`reverse`；**必须关闭 Bevy `audio` feature**（不兼容） | [S231] |
| CHANGELOG | 0.27.0（2026-10-09）：Update to Bevy 0.20；**新增 audio effects**（单音 `with_effect/add_effect`；通道 `AudioTrack` + `add_audio_channel_with_track`；自定义 `Effect`/`AudioEffect`；`EffectTail`）；`sound_capacity`/`sub_track_capacity` 改 `NonZeroUsize`；**RON `file` 字段改名 `asset`**（asset path）；重复添加同名通道不再重复跑系统。0.27.1：禁用 Bevy 子 crate 默认 feature、移除 bevy_utils/bevy_log、`spatial` 改为默认 feature | [S232] |
| `kira` | **0.12.6**（2026-10-28）；MIT OR Apache-2.0；1,341,961 下载；features：`default=["cpal","cpal-realtime","cpal-realtime-dbus","mp3","ogg","vorbis","flac","wav","pcm"]`；可选 `aac/adpcm/aiff/alac/caf/isomp4/mkv/mp1/mp2/mpa`；**没有任何 opus feature** | [S234] |
| kira 依赖 | `cpal ^0.18.1`（optional）、`symphonia ^0.6.0`（optional） | [S235] |
| `bevy` 0.20.1 | 2026-10-28；MIT OR Apache-2.0；`default=["2d","3d","ui","audio"]`；`audio=["bevy_audio","vorbis"]` | [S236] |
| `bevy_audio` 0.20.1 | 依赖 `rodio ^0.22`（`[playback,tracing]`；wasm 侧 `[wasm-bindgen,playback]`）；features 含 `vorbis`（rodio/lewton）、`wav`（rodio/hound）等 | [S237] |
| `rodio` | 最新 **0.23.0**（2026-10-11）；MIT OR Apache-2.0；16.1M 下载 | [S238] |
| `oddio` | 0.7.4（2023-10-15 后无更新） | [S239] |
| `symphonia` | 0.6.1（2026-08-13）；MPL-2.0 | [S240] |
| `cpal` | 0.18.2（2026-08-16）；Apache-2.0 | [S241] |
| `lewton` | 0.10.2（2021-01-20）；MIT OR Apache-2.0 | [S242] |

**核对结论**：AUDIO_PLAN §1.2/§1.3 的版本结论全部成立，`bevy_kira_audio = "=0.27.1"` 会解析 `kira 0.12.6`、`cpal 0.18.2`、`symphonia 0.6.1`（feature 开启时）；`default-features = false` + 显式 `["ogg","flac","wav","spatial","settings_loader"]` 合法（`spatial` 在 0.27.1 已是默认但显式写无害）。

### 4.2 必须写进方案的坑与改动点

1. **`settings_loader` 的 RON 结构在 0.27.0 变了**：字段 `file` → `asset`（“it is now an asset path”）[S232]。AUDIO_PLAN §1.3 写了启用 `settings_loader`，须在 R4 实现时按 0.27.1 文档写 RON（或暂不启用，把设置放 `settings.ron` 自读）；CI 样例 RON 需加回归测试（AA-04）。
2. **OGG 只能是 Vorbis**：kira 0.12.6 features 无 opus [S234]；因此 `assets/audio/**/*.ogg` 一律用 `libvorbis` 编码，AUD-T03 增加 `codec_name == "vorbis"` 断言（AA-05）。
3. **效果可下沉到 kira**：0.27 起支持单音/通道效果与自定义 `Effect`；stinger ducking、主总线 compressor/limiter、低通（水下/雾）可用 `AudioTrack` + `add_audio_channel_with_track` 实现；但 `EffectTail` 与自定义 Effect 的 CPU/延迟需实测（AUD-T11），保留“通道音量补间”作为回退（AA-17）。
4. **备选路线成本**：`bevy_audio 0.20.1` 锁 `rodio ^0.22`，而 crates 上 rodio 已 0.23.0 [S237][S238]，意味着 Bevy 升级时 `bevy_audio` 对 rodio 的版本跟随滞后；AUDIO_PLAN“备选仅作 MVP/回退”的判断不变。
5. **格式与体积对照（48 kHz）** `[估算]`：
   - WAV PCM 16-bit：单声道 **96 KB/s = 5.76 MB/min**；立体声 192 KB/s = 11.52 MB/min（与 AUDIO_PLAN §2.5 一致）。
   - OGG Vorbis：q4 ≈ 64 kbps ≈ 0.48 MB/min；q5 ≈ 80 kbps ≈ 0.60 MB/min；q6 ≈ 96 kbps ≈ 0.72 MB/min（[AUDIO] §2.2 值，实测码率随内容浮动 ±20%）。
   - Ogg Opus：64 kbps 语音/音乐质量通常优于 Vorbis 同码率，但 **kira 0.12.6 不支持解码** → 不采用（除非未来自写 symphonia-opus 解码器或 kira 新增 feature）。
   - 结论：音乐/长循环 OGG Vorbis（q6/q5/q4）；短音效（<1.5 s）WAV 16-bit 单声道；签名音 24-bit WAV；母带 FLAC 存 `src/`；**MP3 不启用**（`bevy_kira_audio` 的 `mp3` feature 不勾选）。
6. **响度工具**：FFmpeg `ebur128`/`loudnorm` 文档存在 [S220]；`loudness-scanner` 最后提交 2023-10 [S225]，不建议作为 CI 依赖；若需库级集成用 `libebur128`（MIT，活跃）[S226]。AUD-T04 仍以 `ffmpeg -filter_complex ebur128=peak=true` 为准（[AUDIO] §7.1）。

---

## 5. 238 条 SFX 的分类候选映射（A–H，58 个子类组全覆盖）

> **口径**：SoundId 与分组按 [AUDIO] §4 原表；下表把每类拆成子类组（共 **58 组**），每个子类给 2–4 个“可直接下载”的候选：`名称｜作者/包｜许可｜时长/大小｜URL 或 [Sxx]`。OGA/Freesound 许可均为 2026-12-17 实测或过滤列表（`†` 表示仅在 CC0 过滤列表核验，采前须逐页复核）；未列出的特殊音（魔法、末日、龙吼等）标注“合成/原创”（[AUDIO] §5.4 `synth_sfx` / jsfxr / ChipTone）。**统计**：58/58 组有候选（100%，覆盖 A–H 全部 8 大类）；约 170+/238 SoundId 可映射到外部候选或明确合成路径（≥71%）。

### 5.A UI 与交互（24 条；6 子类）

| 子类（含 SoundId） | 候选 1 | 候选 2 | 候选 3 | 候选 4 / 备注 |
|---|---|---|---|---|
| A1 悬停/点击/切页（`ui_hover, ui_click, ui_tab, ui_toggle_on/off`） | Kenney Interface Sounds（CC0，100 文件，click/rollover/switch，约 0.05–0.5 s）[S03] https://kenney.nl/assets/interface-sounds | Kenney UI Audio（CC0，50 文件）[S04] https://kenney.nl/assets/ui-audio | OGA GUI Sound Effects（LokiF，CC0，7z 2.3 MB，点击/正负反馈/保存）[S114] https://opengameart.org/content/gui-sound-effects | Freesound “SFX UI Button Click”（suntemple，CC0†，0.2 s）https://freesound.org/people/suntemple/sounds/253168/ |
| A2 确认/取消/面板开合（`ui_confirm, ui_cancel, ui_open, ui_close`） | Kenney Interface Sounds [S03] | OGA Point Bell（HaelDB，CC0/OGA-BY，WAV 102.7 KB）[S155] https://opengameart.org/content/point-bell | OGA 51 UI SFX（Kenney，CC0，51 WAV 1.4 MB：5 clicks/6 rollovers/38 switches）[S113] | 合成 `ui_confirm` 上行双音；CC-BY 4.0 备选 `ui-menu-open-and-close`（需署名）[S168] |
| A3 错误/通知（`ui_error, ui_notify`） | Freesound “Access Denied”（suntemple，CC0†，0.2 s）https://freesound.org/people/suntemple/sounds/249300/ | OGA Glass Bell Sounds（Varkalandar，OGA-BY 3.0，7 WAV）[S164] https://opengameart.org/content/glass-bell-sounds | Freesound “hint.wav”（dland，CC0†，0.3 s）https://freesound.org/people/dland/sounds/320181/ | 合成下行二音（`ui_error` 品牌音，原创） |
| A4 滑条/倍率/暂停恢复（`ui_slider_tick, ui_speed_change, ui_pause, ui_resume`） | Kenney Digital Audio（CC0，60 文件）[S05] | Kenney UI Audio [S04] | Freesound “Ping!”（unfa，CC0†，6.0 s，可截短）https://freesound.org/people/unfa/sounds/215415/ | 合成短 tick（`ui_slider_tick` 15–30 ms 必须原创） |
| A5 神力选择/瞄准/撤销重做/编年史/缩放（`ui_power_select, ui_power_aim, ui_undo, ui_redo, ui_chronicle_open, ui_camera_zoom_tick`） | Kenney Interface Sounds [S03] | OGA GUI Sound Effects [S114] | 合成（品牌一致性要求：所有 `ui_*` pitch_spread=0，[AUDIO] §2.3） | — |
| A6 横幅/成就（`ui_era_banner, ui_achievement`） | Kenney Music Jingles（CC0，85 短曲）[S08] https://kenney.nl/assets/music-jingles | Freesound “Success Fanfare Trumpets.mp3”（FunWithSound，CC0†，4.4 s）https://freesound.org/people/FunWithSound/sounds/456966/ | Freesound “Short Success Sound Glockenspiel”（FunWithSound，CC0†，2.5 s）https://freesound.org/people/FunWithSound/sounds/456965/ | Freesound “Tada Fanfare A”（plasterbrain，CC0†，1.7 s）https://freesound.org/people/plasterbrain/sounds/397355/ |

### 5.B 地形、天气、灾害与神力（56 条；8 子类）

| 子类（SoundId） | 候选 1 | 候选 2 | 候选 3 | 备注 |
|---|---|---|---|---|
| B1 地形笔刷（`pwr_raise/lower/flatten/smooth/paint_ground`） | 合成（synth_sfx 噪声+包络） | OGA 30 CC0 SFX Loops（rubberduck，CC0，zip 3.5 MB，含 noise/machine 循环）[S108] https://opengameart.org/content/30-cc0-sfx-loops | Freesound “Digging.wav”（prozaciswack，CC0†，7.6 s，切片）https://freesound.org/people/prozaciswack/sounds/82722/ | 低音“土方”可叠 Kenney Impact Sounds [S06] |
| B2 森林/种树（`pwr_forest, pwr_forest_done, pwr_spawn_tree`） | OGA Tree Chop Fall Thud（kheetor，CC0，OGG 194.8 KB，取倒伏段作倒树）[S133] https://opengameart.org/content/tree-chop-fall-thud | Freesound “Felling a tree with an axe”（tomattka，CC0†，15.8 s）https://freesound.org/people/tomattka/sounds/401730/ | Freesound “tree fall”（igroglaz，CC0†，0.8 s）https://freesound.org/people/igroglaz/sounds/593875/ | 叶片沙沙叠 OGA ambient-bird-sounds [S144] 或合成 |
| B3 雨/雪/雾/天气锁定（`pwr_rain_start, pwr_snow_start, pwr_fog_start, pwr_set_weather`） | OGA Rain (loopable)（Ylmir，CC0，4 条 25–45 s，OGG zip 2.7 MB）[S150] https://opengameart.org/content/rain-loopable | Freesound “Rain and Thunder 4”（FlatHill，CC0，32.9 s）[S23] https://freesound.org/people/FlatHill/sounds/237729/ | OGA 40 CC0 water/splash（rubberduck，CC0，zip 2.3 MB，bubble/loop/splash）[S107] | 雪/雾为合成（粉噪+低通）；`pwr_set_weather` 合成 |
| B4 闪电/雷暴（`pwr_lightning_strike, pwr_lightning_storm_start, wx_lightning_crack, wx_thunder_near, wx_thunder_far`） | Freesound “Heavy Thunder Strike - no Rain”（BlueDelta，CC0†，62.0 s）https://freesound.org/people/BlueDelta/sounds/446753/ | Freesound “Thunder.ogg”（lennyboy，CC0†，15.8 s）https://freesound.org/people/lennyboy/sounds/244053/ | Freesound “Thunder Clap OWB KY”（Dave Welsh，CC0†，76.1 s）https://freesound.org/people/Dave%20Welsh/sounds/194364/ | 脆响 `wx_lightning_crack` 合成（短脉冲+高频噪声） |
| B5 火/热/寒/旱/沙（`pwr_fire_start, pwr_heatwave, pwr_coldwave, pwr_drought, pwr_sandstorm, wx_sandstorm, wx_heat_crackle`） | OGA Fireplace Sound Loop（PagDev，CC0，WAV 10.3 MB）[S146] https://opengameart.org/content/fireplace-sound-loop | Freesound “Fire Crackling 01.wav”（kingsrow，CC0†，34.2 s）https://freesound.org/people/kingsrow/sounds/181563/ | Freesound “desertwind1FINAL.wav”（slugzilla，CC0†，20.0 s）https://freesound.org/people/slugzilla/sounds/112296/ | OGA wind1（CC0，5×1 min 合成风）[S126]；热浪/寒潮合成 |
| B6 地震/海啸/火山/洪水（`pwr_quake_start, pwr_aftershock, pwr_volcano_rise, pwr_volcano_erupt, pwr_tsunami_start, pwr_flood_start, wx_quake_rumble, wx_volcano_rumble, wx_tsunami_wave, wx_flood_rush`） | Freesound “Cracking Earthquake”（uagadugu，CC0，11.9 s）[S27] https://freesound.org/people/uagadugu/sounds/222521/ | Freesound “earthquake3.wav”（zatar，CC0†，66.0 s）https://freesound.org/people/zatar/sounds/514381/ | Freesound “Volcano.wav”（morganpurkis，CC0†，55.4 s）https://freesound.org/people/morganpurkis/sounds/385098/ | Freesound “YasurVolcanoe…”（Hendrik，CC0†，109.8 s）https://freesound.org/people/Hendrik/sounds/176589/；Freesound “Water_Flood_enhanced.mp3”（KevinT1001，CC0†，28.3 s）https://freesound.org/people/KevinT1001/sounds/379906/；OGA Earthquake and Open Sesame（CC0，485 KB）[S151] |
| B7 陨石/龙卷风/雪崩/核爆（`pwr_meteor_fall, pwr_meteor_impact, pwr_meteor_shower, pwr_tornado_start, pwr_tornado_swarm, pwr_hurricane_start, wx_meteor_whistle, wx_tornado_funnel, wx_avalanche_roar, pwr_nuclear`） | Freesound “Explosion_01.wav”（tommccann，CC0†，7.8 s）https://freesound.org/people/tommccann/sounds/235968/ | OGA 25 CC0 bang/firework（rubberduck，CC0，zip 1.4 MB）[S110] https://opengameart.org/content/25-cc0-bang-firework-sfx | Freesound “Winds”（aroth4，CC0†，35.0 s）https://freesound.org/people/aroth4/sounds/133859/ | 陨石啸叫/龙卷风/雪崩为合成（噪声+扫频）；`pwr_nuclear` 合成+Explosion 叠层 |
| B8 投放/召唤/增益/神器/末日（`pwr_spawn_person, pwr_spawn_tribe, pwr_spawn_herd, pwr_spawn_building, pwr_summon_myth, pwr_inspire, pwr_abundance, pwr_heal, pwr_harm, pwr_fund, pwr_mediate, pwr_bless, pwr_curse, pwr_consecrate, pwr_relic_grant, pwr_relic_ruin, pwr_doom_start, pwr_doom_stage, pwr_doom_end, pwr_refuse, pwr_undo`） | OGA Spell Sounds（HaelDB，CC0/OGA-BY，OGG 4 个：healing 91 KB、teleport 77 KB…）[S159] https://opengameart.org/content/spell-sounds | OGA Elemental Spell（qubodup，CC-BY 4.0/OGA-BY 4.0，FLAC 2.9 MB）[S166] https://opengameart.org/content/elemental-spell | OGA Spell 4 (fire)（bart，OGA-BY 3.0，WAV 304.9 KB）[S165] https://opengameart.org/content/spell-4-fire | 其余（inspire/curse/doom 等）为合成/原创；`pwr_summon_myth` 叠 Freesound “DRAGON_ROAR.wav”（JoelAudio，CC0，2.5 s）[S24]；`pwr_mediate`/`pwr_relic_*` 用 `glass-bell-sounds` [S164]；`pwr_refuse` 参考 “Access Denied” |

### 5.C 生物通用音（16 条；6 子类）

| 子类（SoundId） | 候选 1 | 候选 2 | 候选 3 | 备注 |
|---|---|---|---|---|
| C1 通用叫声（`cr_small_call, cr_medium_call, cr_large_call, cr_giant_call`） | OGA 80 CC0 creature SFX（rubberduck，CC0，zip 1.9 MB：barking/cute/grunt/howl/hurt/monster 等）[S105] https://opengameart.org/content/80-cc0-creature-sfx | OGA 80 CC0 creature #2（rubberduck，CC0，1.9 MB：attack/die/grunt/human/monster…）[S106] https://opengameart.org/content/80-cc0-creture-sfx-2 | OGA 80 CC0 RPG SFX（rubberduck，CC0，1.8 MB：22 creature）[S104] https://opengameart.org/content/80-cc0-rpg-sfx | 大型/巨兽可叠 OGA Big Scary Troll Sounds（Darsycho，CC0）[S137] https://opengameart.org/content/big-scary-troll-sounds |
| C2 通用受击（`cr_small_hurt, cr_medium_hurt, cr_large_hurt`） | OGA 80 CC0 creature SFX（5 hurt）[S105] | OGA 80 CC0 creature #2（die/hurt）[S106] | Freesound “Monster Roar 2.wav”（quadraslayer，CC0†，6.1 s）https://freesound.org/people/quadraslayer/sounds/398908/ | OGA Fleshy Fight Sounds（will_leamon，OGA-BY 3.0，zip 3 MB）[S167] |
| C3 通用死亡（`cr_death_generic`） | OGA 80 CC0 creature #2（4 die）[S106] | OGA 80 CC0 creature SFX [S105] | Freesound “Angry Beast.wav”（husky70，CC0†，13.1 s）https://freesound.org/people/husky70/sounds/170454/ | 合成叠层 |
| C4 鸟/水生（`cr_bird_flap, cr_bird_call, cr_aquatic_splash`） | OGA Bird Chirping Sounds（syncopika，CC0，WAV 528 KB）[S145] https://opengameart.org/content/bird-chirping-sounds | Freesound “Birds Singing 03.wav”（DCPoke，CC0，26.1 s）[S26] https://freesound.org/people/DCPoke/sounds/387978/ | Freesound “Seagull on beach”（squashy555，CC0†，33.6 s）https://freesound.org/people/squashy555/sounds/353416/ | 振翅/拍水为合成（`cr_swarm_buzz` 等） |
| C5 虫群/亡灵/元素（`cr_swarm_buzz, cr_undead_moan, cr_elemental_hum`） | OGA 80 CC0 creature SFX（4 bug）[S105] | OGA 80 CC0 creature #2（9 bug）[S106] | OGA Zombies Sound Pack（列表页 CC0，未取单页，采前补证）[S161] | OGA Elemental Spell（qubodup，CC-BY 4.0）[S166]；虫群循环合成 |
| C6 龙/神（`cr_dragon_roar_generic, cr_divine_voice`） | Freesound “DRAGON_ROAR.wav”（JoelAudio，CC0，2.5 s）[S24] https://freesound.org/people/JoelAudio/sounds/85568/ | Freesound “Dino Hiss Dragon Roar”（999999990，CC0†，5.7 s）https://freesound.org/people/999999990/sounds/320345/ | OGA Dragon Flap（VishwaJai，CC0，WAV 833 KB）[S136] https://opengameart.org/content/dragon-flap-0 | `cr_divine_voice` 合成（低频+和声，[AUDIO] §4.C 定为合成） |

### 5.D 特定生物音（50 条；按类目归并为 7 组；每组给出代表候选，其余走 16 条通用音+变调）

| 组（代表 SoundId） | 候选 1 | 候选 2 | 候选 3 | 说明 |
|---|---|---|---|---|
| D1 鹿/牛/羊/马/猪等有蹄（`cr_deer, cr_cow, cr_sheep, cr_horse, cr_boar` 等） | Freesound “Sheep bleating”（zachrau，CC0†，15.5 s）https://freesound.org/people/zachrau/sounds/362283/ | Freesound “Cow moos”（JosephSardin，CC0†，14.3 s）https://freesound.org/people/JosephSardin/sounds/177253/ | Freesound “Horse_Whinny.wav”（foxen10，CC0†，6.9 s）https://freesound.org/people/foxen10/sounds/149024/；OGA Sheep Baa（AntumDeluge，CC0，OGG 18.5 KB）[S143] | Freesound “Deer Meewing 01.wav”（msantoro11，CC0†，15.8 s）https://freesound.org/people/msantoro11/sounds/351113/；Freesound “Horse Galloping.wav”（Max_Headroom，CC0†，5.8 s）https://freesound.org/people/Max_Headroom/sounds/175356/ |
| D2 狼/犬/熊/猛兽（`cr_wolf, cr_bear, cr_dog` 等） | Freesound “Wolf howl”（NaturesTemper，CC0†，8.1 s）https://freesound.org/people/NaturesTemper/sounds/398430/ | Freesound “wolves.wav”（Paresh，CC0†，33.3 s）https://freesound.org/people/Paresh/sounds/158780/ | Freesound “Grizzly Bear growl eating”（Nivatius，CC0†，54.0 s）https://freesound.org/people/Nivatius/sounds/519599/ | Freesound “Group_of_Dogs_Barking.WAV”（ivolipa，CC0†，21.8 s）https://freesound.org/people/ivolipa/sounds/337101/；OGA Wolf Monster Sound（CC0，13 KB MP3）[S138] |
| D3 鸟/猛禽/猫头鹰/乌鸦（`cr_crow, cr_owl, cr_eagle, cr_roc` 等） | Freesound “Owl Hoot”（Breviceps，CC0†，4.4 s）https://freesound.org/people/Breviceps/sounds/465697/ | Freesound “owl.wav”（Anthousai，CC0†，4.0 s）https://freesound.org/people/Anthousai/sounds/398734/ | Freesound “Eagle Cry.wav”（kaydinhamby，CC0†，2.1 s）https://freesound.org/people/kaydinhamby/sounds/381200/ | OGA Crow Caw（CC0，WAV 209.7 KB）[S141]；`cr_roc`=鹰叫+合成振翅（叠 [S136]） |
| D4 水生/鲸/海怪（`cr_kraken, cr_leviathan, cr_jiao` 等） | Freesound “Diving with whales.wav”（KEVOY，CC0†，60.1 s）https://freesound.org/people/KEVOY/sounds/82325/ | Freesound “Baleines.wav”（davidou，CC0†，5.6 s）https://freesound.org/people/davidou/sounds/88449/ | Freesound “Monster Roar 2.wav”（CC0†，6.1 s，降调）https://freesound.org/people/quadraslayer/sounds/398908/ | 海怪/蛟/利维坦以鲸歌+合成低频层为主（[AUDIO] 标“合成”） |
| D5 小型生物/虫/蛙（`cr_frog, cr_firefly, cr_rat, cr_rabbit` 等） | Freesound “Frog.ogg”（egomassive，CC0†，0.6 s）https://freesound.org/people/egomassive/sounds/536759/ | OGA Frog Croaks（EZduzziteh，CC0，4 MP3）[S139] https://opengameart.org/content/frog-croaks | OGA Ribbit Frog Sounds（EZduzziteh，CC0，3 MP3）[S140] https://opengameart.org/content/ribbit-frog-sounds | 其余小兽用 80 CC0 creature 的 “cute” + 变调 |
| D6 亡灵/元素/构装（`cr_skeleton, cr_zombie, cr_golem, cr_slime` 等） | OGA Zombies Sound Pack（CC0，列表）[S161] | OGA 80 CC0 RPG SFX（slime/squish/blob）[S104] | OGA 80 CC0 creature SFX（slime 等）[S105] | OGA Elemental Spell [S166]；不死嘶声/元素脉冲按 [AUDIO] 为合成或 CC0 叠层 |
| D7 龙/神兽/神祇（`cr_black_dragon, cr_wyvern, cr_phoenix, cr_roc, cr_jiao, cr_kraken, cr_phoenix, cr_leviathan, cr_divine, cr_angel` 等） | Freesound “DRAGON_ROAR.wav”（JoelAudio，CC0，2.5 s）[S24] | Freesound “Dino Hiss Dragon Roar”（CC0†，5.7 s） | OGA Dragon Flap（VishwaJai，CC0，833 KB）[S136] | 全部为“合成+采样叠层”的签名级音，须原创/重合成（[AUDIO] §4.D 制作列写“合成”），禁止直接拿单一 CC0 龙吼定稿 |

### 5.E 人类（31 条；6 子类）

| 子类（SoundId） | 候选 1 | 候选 2 | 候选 3 | 备注 |
|---|---|---|---|---|
| E1 脚步 7 条（`hum_footstep_grass/dirt/stone/snow/sand/wood/water`） | OGA Different Steps（TinyWorlds，CC0，8 条，zip 77.7 KB）[S127] https://opengameart.org/content/different-steps-on-wood-stone-leaves-gravel-and-mud | OGA Fantozzi’s Footsteps（qubodup，CC0，12 条草/沙/石，7z 476 KB）[S122] https://opengameart.org/content/fantozzis-footsteps-grasssand-stone | OGA 42 Snow & Gravel Footsteps（qubodup，CC0，7z 4 MB）[S121] https://opengameart.org/content/42-snow-and-gravel-footsteps | Kenney RPG Audio（CC0，50 文件，含脚步）[S07]；Freesound “Footsteps or Walking in Hard Crunchy Snow”（mshahen，CC0†，91.8 s）https://freesound.org/people/mshahen/sounds/559459/；OGA Footsteps Leather/Cloth/Armor [S156] |
| E2 工作 9 条（`hum_work_chop, mine, dig, hoe, hammer, saw, anvil, cook, haul`） | OGA Blacksmith’s Hammer（VishwaJai，CC0，WAV 88.6 KB）[S130] https://opengameart.org/content/blacksmiths-hammer | OGA Hammer on Anvil（themightyglider，CC0，OGG 22.9 KB）[S131] https://opengameart.org/content/hammer-on-anvil | OGA Tree Chop Fall Thud（kheetor，CC0，OGG 194.8 KB）[S133] https://opengameart.org/content/tree-chop-fall-thud | OGA Shovel Sound（CC0，21.9 KB）[S132]；OGA Buzzsaw（CC0，111 KB）[S134]；OGA Boiling Water Loops [S128]；OGA 100 CC0 metal & wood [S103]；Freesound “Chopping wood 02”（micahlg，CC0†，0.2 s）https://freesound.org/people/micahlg/sounds/421929/；“hammering 2.wav”（cognito perceptu，CC0†，1.6 s）https://freesound.org/people/cognito%20perceptu/sounds/17012/；“Anvil Hit 2”（michorvath，CC0†，1.4 s）https://freesound.org/people/michorvath/sounds/270588/；“Hand Saw Sawing Wood”（deleted_user_7146007，CC0†，87.0 s）https://freesound.org/people/deleted_user_7146007/sounds/383725/ |
| E3 建造 3 条（`hum_build_complete, hum_build_damage, hum_build_collapse`） | OGA 35 Wooden Cracks/Hits/Destructions（qubodup，CC0，zip 3.9 MB）[S120] https://opengameart.org/content/35-wooden-crackshitsdestructions | OGA 37 hits/punches（qubodup，CC0，zip 1.7 MB）[S119] https://opengameart.org/content/37-hitspunches | Freesound “Bricks/Stones/Rocks/Gravel Falling”（iwanPlays，CC0†，4.2 s）https://freesound.org/people/iwanPlays/sounds/567249/ | Freesound “Rock destroy”（Bertsz，CC0†，4.7 s）https://freesound.org/people/Bertsz/sounds/524312/ |
| E4 战斗 4 条（`hum_combat_sword, hum_combat_bow, hum_combat_hit, hum_combat_block`） | OGA 20 Sword SFX（StarNinjas，CC0，10 attacks + 10 clashes，2 zip）[S117] https://opengameart.org/content/20-sword-sound-effects-attacks-and-clashes | OGA Swishes Sound Pack（artisticdude，CC0，13 条，zip 385 KB）[S116] https://opengameart.org/content/swishes-sound-pack | OGA Battle Sound Effects（Ogrebane，CC0 可选，zip 221 KB：3 swish + bow）[S153] https://opengameart.org/content/battle-sound-effects | Freesound “sword-01.wav”（audione，CC0，1.6 s）[S25] https://freesound.org/people/audione/sounds/52458/；“Arrow Impact”（Twisted_Euphoria，CC0†，0.6 s）https://freesound.org/people/Twisted_Euphoria/sounds/205938/；“FX_bow&arrow.wav”（Lydmakeren，CC0†，0.5 s）https://freesound.org/people/Lydmakeren/sounds/511490/；“Basic Melee Swing / Miss / Whoosh”（SypherZent，CC0†，0.2 s）https://freesound.org/people/SypherZent/sounds/420668/；OGA 3 Melee Sounds [S152] |
| E5 受伤/死亡/出生/哭泣/咳嗽/溺水/进食（`hum_hurt, hum_death, hum_birth, hum_cry, hum_cough, hum_drown, hum_eat`） | OGA Male Grunt/Yelling（HaelDB，CC0/OGA-BY，zip 9.7 MB）[S157] https://opengameart.org/content/male-gruntyelling-sounds | Freesound “babycry.mp3”（jamesmbock，CC0†，24.8 s）https://freesound.org/people/jamesmbock/sounds/458646/ | Freesound “UnderwaterDrowning01.wav”（Abolla，CC0†，28.7 s）https://freesound.org/people/Abolla/sounds/213914/ | Freesound “Cough (3)”（OwlStorm，CC0†，0.9 s）https://freesound.org/people/OwlStorm/sounds/151217/；“crying.mp3”（Bash360，CC0†，71.4 s）https://freesound.org/people/Bash360/sounds/219433/；OGA Boiling Water Loops [S128]（进食/烹饪） |
| E6 欢呼（`hum_cheer`） | Freesound “Crowd Cheering”（SoundsExciting，CC0†，13.2 s）https://freesound.org/people/SoundsExciting/sounds/365132/ | Freesound “Large crowd applause.wav”（Bansemer，CC0†，82.9 s）https://freesound.org/people/Bansemer/sounds/160493/ | OGA Female Warrior Cheer（SkyRae，CC0 可选，MP3 281 KB）[S160] | OGA Free Crowd Cheering Sounds（Gregor Quendel，CC-BY 4.0，zip 19.6 MB，须署名）[S169] |

### 5.F 文明（18 条；6 子类）

| 子类（SoundId） | 候选 1 | 候选 2 | 候选 3 | 备注 |
|---|---|---|---|---|
| F1 号角（`civ_horn_watch, civ_horn_war, civ_horn_rally`） | Freesound “Epic angry boat/Inception Sound effect.mp3”（funnyman850，CC0†，3.0 s）https://freesound.org/people/funnyman850/sounds/194812/ | OGA Their Coming (generic horn)（StumpyStrust，CC0，2 OGG 117–120 KB）[S175] https://opengameart.org/content/their-coming-generic-horn-sound | Freesound “War of the worlds Horn 1.wav”（JarredGibb，CC0†，14.3 s）https://freesound.org/people/JarredGibb/sounds/244796/ | 正式版建议合成铜管/外包；上述为 temp |
| F2 钟（`civ_bell_town, civ_bell_alarm`） | OGA Glass Bell Sounds（Varkalandar，OGA-BY 3.0，7 WAV）[S164] https://opengameart.org/content/glass-bell-sounds | Freesound “School bell.wav”（deleted_user_7020630，CC0†，3.7 s）https://freesound.org/people/deleted_user_7020630/sounds/378394/ | Freesound “Ding Ding Small Bell”（JohnsonBrandEditing，CC0†，14.2 s）https://freesound.org/people/JohnsonBrandEditing/sounds/173932/ | OGA 100 CC0 SFX（3 铃）[S101]；OGA Point Bell [S155]；**OGA church-bell 为 CC-BY-SA 3.0 禁用** [S179] |
| F3 战鼓（`civ_drums_war`） | 合成（低频鼓+噪声） | Kenney Impact Sounds（CC0，130 文件）[S06] | Freesound “Cinematic_Boom_Rhapsodize.wav”（rhapsodize，CC0†，7.7 s）https://freesound.org/people/rhapsodize/sounds/255111/ | Freesound “drumroll.wav”（adriann，CC0†，6.0 s）https://freesound.org/people/adriann/sounds/191718/ |
| F4 聚落/纪元/科技/信仰（`civ_found_settlement, civ_era_up, civ_tech_discover, civ_faith_founded`） | Kenney Music Jingles（CC0，85 短曲）[S08] | OGA Glass Bell Sounds [S164] | OGA Spell Sounds（HaelDB，CC0/OGA-BY：healing/teleport）[S159] | 纪元/科技上行琶音可参考 “Tada Fanfare A” (CC0†)；圣歌用 [S169] 或合成 |
| F5 外交/贸易/钱币/船只/节庆/暴动/难民/城陷（`civ_diplomacy_offer, civ_trade_caravan, civ_coin, civ_festival, civ_riot, civ_ship_horn, civ_refugee, civ_city_fallen`） | Freesound “Coin dropping.wav”（Jace，CC0†，2.3 s）https://freesound.org/people/Jace/sounds/17502/ | OGA Coin Sounds（Varkalandar，OGA-BY 3.0，7 WAV）[S163] https://opengameart.org/content/coin-sounds-0 | OGA Crowd Shouting/Speaking（StarNinjas，CC0，OGG 335 KB）[S118] https://opengameart.org/content/crowd-shoutingspeaking-ambience | Freesound “coin object”（Leszek_Szary，CC0†，0.1 s）https://freesound.org/people/Leszek_Szary/sounds/146723/；“RoaringCrowd.wav”（benfree，CC0†，19.3 s）https://freesound.org/people/benfree/sounds/130568/；“smallcrowd.wav”（moxobna，CC0†，6.7 s）https://freesound.org/people/moxobna/sounds/32260/；OGA Gone Fishin’（CC0，节庆短曲素材可剪）[S74] |

### 5.G 天气与灾害（24 条；9 子类）

| 子类（SoundId） | 候选 1 | 候选 2 | 候选 3 | 备注 |
|---|---|---|---|---|
| G1 雨（`wx_rain_light, wx_rain_heavy`） | OGA Rain (loopable)（Ylmir，CC0，4 条 25–45 s，OGG zip 2.7 MB / MP3 zip 3.2 MB）[S150] https://opengameart.org/content/rain-loopable | Freesound “Rain and Thunder 4”（FlatHill，CC0，32.9 s）[S23] | Freesound “Rain Sound and Rainforest.mp3”（INNORECORDS，CC0†，240.1 s）https://freesound.org/people/INNORECORDS/sounds/457447/ | OGA Rain Gutter Loop（CC0，MP3 1.5 MB）[S149] https://opengameart.org/content/rain-gutter-loop；重雨层用 40 CC0 water loops [S107] |
| G2 雷（`wx_thunder_near, wx_thunder_far`） | Freesound “Heavy Thunder Strike - no Rain”（BlueDelta，CC0†，62.0 s）https://freesound.org/people/BlueDelta/sounds/446753/ | Freesound “Thunder.ogg”（lennyboy，CC0†，15.8 s） | Freesound “Thunder Clap OWB KY”（Dave Welsh，CC0†，76.1 s） | 近雷切片用；禁用 OGA thunder-rain-and-wind（GPL）[S184] |
| G3 风（`wx_wind_light, wx_wind_strong, wx_wind_snowy`） | OGA wind1（Luke.RUSTLTD，CC0，5×1 min 合成）[S126] https://opengameart.org/content/wind1 | Freesound “Autumn wind and dry leaves.wav”（Stek59，CC0†，42.9 s）https://freesound.org/people/Stek59/sounds/457318/ | Freesound “Winds”（aroth4，CC0†，35.0 s）https://freesound.org/people/aroth4/sounds/133859/ | Freesound “Wind.wav”（mr101986，CC0†，10.0 s）https://freesound.org/people/mr101986/sounds/94715/ |
| G4 雪/冰雹/沙尘/雾（`wx_blizzard, wx_hail, wx_sandstorm, wx_fog_hum`） | Freesound “Footsteps or Walking in Hard Crunchy Snow”（mshahen，CC0†，91.8 s，可作风雪底）https://freesound.org/people/mshahen/sounds/559459/ | Freesound “desertwind1FINAL.wav”（slugzilla，CC0†，20.0 s）https://freesound.org/people/slugzilla/sounds/112296/ | Freesound “Thunderstorm with heavy rain1.wav”（Audeption，CC0†，80.4 s）https://freesound.org/people/Audeption/sounds/425174/ | 雾/冰雹为合成（极低通噪声 / 颗粒脉冲） |
| G5 火/熔岩（`wx_fire_small, wx_fire_large, wx_lava_bubble`） | OGA Fireplace Sound Loop（PagDev，CC0，WAV 10.3 MB）[S146] | Freesound “Fire in the stove”（mcmikai，CC0†，60.9 s）https://freesound.org/people/mcmikai/sounds/532191/ | Freesound “fire crackles”（florianreichelt，CC0†，50.9 s）https://freesound.org/people/florianreichelt/sounds/563766/ | 熔岩用 Freesound “Volcano.wav”（CC0†，55.4 s）+ 合成气泡 |
| G6 洪水/海啸（`wx_flood_rush, wx_tsunami_wave`） | Freesound “Water_Flood_enhanced.mp3”（KevinT1001，CC0†，28.3 s）https://freesound.org/people/KevinT1001/sounds/379906/ | Freesound “Big waves hit land.wav”（straget，CC0†，297.8 s）https://freesound.org/people/straget/sounds/412308/ | OGA Sea and River Wave Sounds（RandomMind，CC0，5 分 + 1h30m）[S148] | Freesound “Ocean Waves.wav”（Noted451，CC0†，70.9 s）https://freesound.org/people/Noted451/sounds/531015/ |
| G7 地震/雪崩（`wx_quake_rumble, wx_avalanche_roar`） | Freesound “Cracking Earthquake”（uagadugu，CC0，11.9 s）[S27] | Freesound “earthquake3.wav”（zatar，CC0†，66.0 s） | OGA Earthquake and Open Sesame（mieki256，CC0，FLAC 485 KB）[S151] | 雪崩用 559459 + 合成低频；Freesound “EARTHQUAKE OR DISTANT SPACE SHUTTLE RUMBLE.WAV”（metrostock99，CC0†，30.7 s）https://freesound.org/people/metrostock99/sounds/203281/ |
| G8 龙卷风/蝗群/陨石（`wx_tornado_funnel, wx_locust_swarm, wx_meteor_whistle, wx_volcano_rumble`） | Freesound “Winds”（aroth4，CC0†，35.0 s） | Freesound “desertwind1FINAL.wav”（CC0†，20.0 s） | OGA 80 CC0 creature SFX（4 bug）[S105] | Freesound “Explosion_01.wav”（CC0†，7.8 s）+ 合成啸叫；火山底噪用 Volcano/Yasur 循环 [S22] |
| G9 闪电脆响（`wx_lightning_crack`） | 合成（短脉冲+高频噪声） | OGA 25 CC0 bang/firework（rubberduck）[S110] | Freesound “Lightning Strike”（Turrus，CC0†，1.2 s）https://freesound.org/people/Turrus/sounds/242048/ | Freesound “big_lightning_with_dc_spike_reverse.wav”（Ionizing，CC0†，6.4 s）https://freesound.org/people/Ionizing/sounds/22033/ |

### 5.H 环境氛围（19 条；10 子类）

| 子类（SoundId） | 候选 1 | 候选 2 | 候选 3 | 备注 |
|---|---|---|---|---|
| H1 鸟鸣 4 层（`amb_birds_dawn/forest/meadow/taiga`） | Freesound “Birds Singing 03.wav”（DCPoke，CC0，26.1 s）[S26] | Freesound “Spring Birds Loop with Low-Cut”（hargissssound，CC0†，146.0 s 循环）https://freesound.org/people/hargissssound/sounds/345852/ | OGA Ambient Bird Sounds（isaiah658，CC0，OGG 544.7 KB）[S144] | OGA Bird Chirping Sounds（syncopika，CC0）[S145]；OGA Nature Sounds Pack（CC-BY 4.0，须署名）[S170] |
| H2 蝉/蟋蟀（`amb_cicadas, amb_crickets`） | OGA Crickets Ambient Noise Loopable（Wolfgang_，CC0，MP3 184.4 KB，11 s）[S142] https://opengameart.org/content/crickets-ambient-noise-loopable | Freesound “Cicadas”（dethrok，CC0†，45.8 s）https://freesound.org/people/dethrok/sounds/272169/ | Freesound “crickets”（FreethinkerAnon，CC0†，15.6 s）https://freesound.org/people/FreethinkerAnon/sounds/129678/ | Freesound “Crickets At Night - Raw sound”（CC0†，222.6 s）https://freesound.org/people/Defelozedd94/sounds/522299/ |
| H3 蛙/沼泽（`amb_frogs, amb_swamp`） | OGA Frog Croaks [S139] | OGA Ribbit Frog Sounds [S140] | Freesound “FrogsAndCrickets_ExcerptB_JMA_24Bit_48k.wav”（greysound，CC0†，81.1 s）https://freesound.org/people/greysound/sounds/32655/ | 沼泽=蛙+蟋蟀+水流混层 |
| H4 浪/溪（`amb_waves, amb_stream`） | OGA Beach Ocean Waves（qubodup，CC0）[S123] | Freesound “Stream River Water Up Close”（jackthemurray，CC0†，68.9 s）https://freesound.org/people/jackthemurray/sounds/433589/ | Freesound “Brook 2.wav”（straget，CC0†，37.3 s）https://freesound.org/people/straget/sounds/415053/ | OGA Sea and River Wave Sounds（CC0）[S148]；Freesound “Ocean Waves.wav”（CC0†，70.9 s） |
| H5 瀑布/洞穴滴水（`amb_waterfall, amb_cave_drip`） | Freesound “Waterfall”（nsmusic，CC0†，64.0 s）https://freesound.org/people/nsmusic/sounds/321886/ | Freesound “Huge Waterfall”（CC0†，25.6 s）https://freesound.org/people/deleted_user_7146007/sounds/383732/ | OGA Dripping Water Loop（qubodup，CC0，FLAC 1.3 MB）[S125] https://opengameart.org/content/dripping-water-loop | OGA Loopable Dungeon Ambience（JaggedStone，CC0，OGG 1.6 MB）[S147] 兼作洞穴 |
| H6 夜行（`amb_owl_night, amb_wolves_howl`） | Freesound “Owl Hoot”（Breviceps，CC0†，4.4 s） | Freesound “night_forest_owl.WAV”（thom_cookes，CC0†，68.4 s）https://freesound.org/people/thom_cookes/sounds/475376/ | Freesound “Wolf howl”（NaturesTemper，CC0†，8.1 s） | OGA Wolf Monster Sound（CC0）[S138]；Freesound “wolves.wav”（CC0†，33.3 s） |
| H7 叶/高空风（`amb_leaves_rustle, amb_wind_high`） | OGA wind1（CC0，5×1 min）[S126] | Freesound “Autumn wind and dry leaves.wav”（CC0†，42.9 s） | OGA Nature Sounds Pack（CC-BY 4.0，foliage 6 条）[S170] | Freesound “Wind and rain in Iceland_48Khz_Ms”（bashrambali，CC0†，? s）https://freesound.org/people/bashrambali/sounds/448196/ |
| H8 篝火（`amb_campfire`） | OGA Fireplace Sound Loop（CC0，WAV 10.3 MB）[S146] | Freesound “1103campfire1.wav”（moxobna，CC0†，81.8 s）https://freesound.org/people/moxobna/sounds/62487/ | Freesound “Bonfire”（forfie，CC0†，35.8 s）https://freesound.org/people/forfie/sounds/364992/ | Freesound “Fire Crackling 01.wav”（CC0†，34.2 s） |
| H9 集市人声（`amb_market_murmur`） | Freesound “Crowded street at medieval market”（bolkmar，CC0†，9.6 s）https://freesound.org/people/bolkmar/sounds/424790/ | Freesound “market.wav”（ninebilly，CC0†，178.1 s）https://freesound.org/people/ninebilly/sounds/173013/ | Freesound “smallcrowd.wav”（moxobna，CC0†，6.7 s） | Freesound “Tavern_Ambience_Inside_Laughter.WAV”（ivolipa，CC0†，37.5 s；可作酒馆/集市备选）；OGA Crowd Shouting [S118] |
| H10 遗迹低鸣（`amb_ruins_drone`） | OGA Loopable Dungeon Ambience（JaggedStone，CC0，OGG 1.6 MB）[S147] | OGA Cave Theme（HaelDB，CC0，OGG 3.2 MB）[S58] | 合成（低频 drone） | Freesound “Distant Tension”仅 Incompetech 有（CC-BY 4.0，音乐类，不用于环境床） |

**§5 统计核对**：子类组 6+8+6+7+6+6+9+10 = **58 组**（A6+B8+C6+D7+E6+F6+G9+H10），覆盖 [AUDIO] §4 的 A–H 全部 238 条。映射到外部候选的 SoundId 估计 ≥170/238（约 71%）；其余为签名级原创/合成（龙吼、神祇、末日、UI 品牌音、魔法施放等）。采前统一动作：下载→查单页 License→存快照→`aresample=48000`/单声道化（世界定位音）/fade/归一→写 `SOURCES.csv` 与 `credits.csv`。

---

## 6. 合规：署名写法、禁例、AI 标注与 credits 模板

### 6.1 许可写法与署名格式（与 [AUDIO] §6.3 对齐）

| 许可 | 是否要求署名 | 必备要素 | 推荐署名文本（单行，可放 `attribution_text`） |
|---|---|---|---|
| **CC0 1.0** | 否（仍建议登记） | 标题、作者、来源 URL（审计用） | `"Rain and Thunder 4" by FlatHill — CC0 1.0 — https://freesound.org/people/FlatHill/sounds/237729/` |
| **OGA-BY 3.0/4.0** | 是 | 标题、作者、许可名+链接、来源、是否修改 | `"Sylvan Waltz" by Otto Halmén — OGA-BY 3.0 (https://opengameart.org/content/sylvan-waltz-standard-looped-version) — modified: looped/trimmed, resampled 48 kHz, loudness normalized` |
| **CC-BY 4.0** | 是 | 标题、作者、许可名+链接、来源、**是否修改及修改说明**、不得附加限制 | `"Celtic Impulse" by Kevin MacLeod (incompetech.com) — CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/) — modified: edited to 2:10 loop, 48 kHz, -18 LUFS` |
| **条件白名单（Sonniss）** | 不要求 | 记录许可版本、下载日、项目内用途；不得再分发/训练 AI | `Sonniss #GameAudioGDC 2024 Bundle (EULA v2.0, 2026-08-27) — used under license; not for redistribution or AI training`（Credits 屏可选列，但 `SOURCES.csv` 必须登记） |
| **条件白名单（Sitkov / Zapsplat）** | Sitkov 不要求；Zapsplat **必须**署 “ZapSplat” | 来源 URL/日期；Zapsplat 额外署名 | Zapsplat：`Sound effects by ZapSplat (https://www.zapsplat.com)`；Sitkov：`Music by Andrew Sitkov Music (https://andrewsitkov.itch.io/)`（虽不要求，仍建议列） |

**OGA 通用格式**（OGA FAQ 原文示例）[S12]：`"[asset name]" by [author name] licensed [license(s)]: [asset url]`；多许可素材只须按所选许可（`license_chosen`）署名。游戏内 Credits 屏段落示例（[AUDIO] §6.5 已给出，此处补“条件白名单”小节）：

```text
音频 / Audio
- 原创音乐与音效：新世界盒音频组（合成 / 采样 / 原创录制）
- "Town Theme RPG" by cynicmusic — CC0 1.0 — https://opengameart.org/content/town-theme-rpg（已重采样 48 kHz、响度归一）
- "Sylvan Waltz" by Otto Halmén — OGA-BY 3.0 — https://opengameart.org/content/sylvan-waltz-standard-looped-version（已剪辑循环并混音）
- "Celtic Impulse" by Kevin MacLeod (incompetech.com) — CC BY 4.0 — https://creativecommons.org/licenses/by/4.0/（已改编循环）
- 补充素材：Sonniss #GameAudioGDC 2024（按 Sonniss GDC Bundle License v2.0 使用）；ZapSplat（署名）
- 完整第三方许可清单见 THIRD_PARTY_NOTICES.txt
```

### 6.2 禁例与实测黑名单（`check_audio --licenses` 应拒绝）

| 类别 | 实测例子（本次抓取） | 拒绝理由 |
|---|---|---|
| CC-BY-SA 3.0/4.0 | `6-monstrous-growls`（CC-BY-SA 3.0/GPL）[S176]、`church-bell` [S179]、`bow-arrow-shot` [S178]、`farm-animals` [S180]、`barn-owl-screech`（4.0）[S181]、`free-general-ambience-sounds`（4.0）[S183] | ShareAlike 传染衍生素材；与闭源/DRM 发行冲突 |
| GPL 2.0/3.0 | `thunder-rain-and-wind`（仅 GPL）[S184]、`6-monstrous-growls`、`arrow-hit-twang` [S177] | 衍生作品需同许可；OGA FAQ 明示需遵守许可全文 |
| CC-BY 3.0-only | `2-high-quality-explosions`、`fire-loop`、`birdsong-background-loop`、`footsteps-on-different-surfaces`、`stream-sounds`、`rain-and-thunder-loop`、`ambient-bird-cricket-and-frog`、`ambient-mountain-river-wind-and-forest-and-waterfall`、`running-water-background-noise` [S185–S193]、`fantasy-sound-effects-library` [S173]、OGA 音乐 15 条（§2.4） | 含反 DRM 条款歧义；不在白名单（除非作者改许可/出具豁免） |
| CC-BY-NC / 仅非商用 | Freesound Attribution Noncommercial 结果；itch 免费非商用包 | 商业游戏不可用 |
| 仅个人/教育用 | BBC Sound Effects [S34] | 商用需另购 licence |
| 未核验/条款异常 | Pixabay [S32]、Purple Planet [S38]、Musopen [S42] | 未取得原文，禁止“默认当 CC0” |
| 自定义但要求先联系/付费支持 | Abstraction Music [S39] | 不符合白名单“无需逐曲协商”；部分专辑禁游戏 |
| 商业游戏音频 | WorldBox / Ashfolk（ElevenLabs，保留所有权利） | 仅听感参考；禁止下载/截取/转写/作 AI prompt |
| 工具自带素材 | Sonic Pi 内置 samples（逐文件许可）[S213]；DAW demo 采样 | 工具许可不覆盖素材；不得当 CC0 |

### 6.3 AI 生成音频标注规则（与 M-06 / [ART-P] §6.6 / [AUDIO] §6.4 对齐）

1. **允许**：环境床草稿、非签名音效变体草稿、无词生物叫声音色草图、噪声层；必须人工剪辑/分层/EQ/重合成后入仓。**禁止**：主旋律与 stinger、UI 核心（`ui_click`/`ui_confirm`/`ui_error`）、闪电/雷/龙吼/末日等签名音 AI 直接定稿；禁止用他人商业游戏音频/角色作 prompt/参考音频；禁止用 Freesound CC-BY-NC 训练模型。
2. **与来源条款的交叉约束**：Sonniss 许可明文 **NO AI TRAINING OR USAGE** [S29] → 凡 Sonniss 来源素材：不得作为 AI 训练/增强/再合成输入，且建议不经过任何“生成式”处理；Zapsplat 条款本次未逐条核 AI；Freesound 尊重上传者 GenAI 偏好（本项目不训练模型）[S19]；Incompetech/Scott Buckley/OGA CC-BY 4.0 可用于 AI 草稿？——它们只约束输出署名，不禁止处理，但**签名音 0% AI** 规则仍适用。
3. **登记字段**（`sound_defs.ron` 的 `credits` 与 `audio.lock.json`）：`ai_assisted: bool`、`ai_tools: ["tool:model@version"]`、`ai_prompt_digest`、`ai_date`、`human_edit_note`（如“重合成 60%、分层、EQ、重剪 40%”）、`ai_reviewer`；签名音额外 `human_original: true`。另建议新增 `source_ai_policy: "no_training" | "uploader_pref_respected" | "n/a"`。
4. **比例红线**：AI 直接产出入包音频条目 ≤ **30%**（按文件计；music 按曲目/分钟计）；签名音 0% AI；`check_audio --ai` 输出比例。
5. **披露**：保留“AI 草稿→人工定稿”两版与修改说明；Steam 内容调查表 “Generative AI Content” 音频项与 itch 页面按实际填报；游戏内/商店 FAQ 建议披露一句（与美术同口径）。

### 6.4 `assets/audio/credits.csv` 模板（合并 SOURCES + CREDITS 的宽表）

> 建议：`assets/audio/licenses/SOURCES.csv` 保留审计字段（含快照路径、下载 URL、原始 sha256），`assets/audio/CREDITS.csv` 面向发行署名（[AUDIO] §6.3 两表已有）；如研发期只维护一张，可用下面宽表模板，再由脚本投影出 `THIRD_PARTY_NOTICES.txt` 与 Credits 屏文本。

```csv
sound_id,file,source_id,title,author,license_listed,license_chosen,source_url,download_url,fetched_at,orig_sha256,sha256,modified,modification_note,attribution_text,ai_assisted,ai_tools,ai_date,human_edit_note,ai_reviewer,source_ai_policy,snapshot_dir,approved_by,notes
ui_click,sfx/ui/ui_click_1.wav,orig_2026_ui,UI Click,新世界盒音频组,Project-Owned,Project-Owned,internal,internal,2026-12-17,,<sha256>,false,"synth_sfx@0.1 seed=ui_click_1",原创合成：新世界盒音频组,false,,,,,n/a,assets/audio/licenses/LICENSES/orig_2026_ui,main,generator=synth_sfx@0.1
amb_birds_forest,ambience/amb_birds_forest_1.ogg,freesound_387978,"Birds Singing 03.wav",DCPoke,CC0 1.0,CC0 1.0,https://freesound.org/people/DCPoke/sounds/387978/,https://freesound.org/people/DCPoke/sounds/387978/download/387978__dcpoke__birds-singing-03.wav,2026-12-17,<orig_sha256>,<sha256>,true,"trimmed loop 30s, 48 kHz, -28 LUFS","\"Birds Singing 03.wav\" by DCPoke — CC0 1.0 — https://freesound.org/people/DCPoke/sounds/387978/（已剪辑循环、重采样 48 kHz、响度归一）",false,,,,,no_training,assets/audio/licenses/LICENSES/freesound_387978,main,"downloaded via account; license re-checked on item page"
amb_campfire,ambience/amb_campfire_1.ogg,oga_146,"Fireplace Sound Loop",PagDev,CC0,CC0,https://opengameart.org/content/fireplace-sound-loop,https://opengameart.org/sites/default/files/fire.wav,2026-12-17,<orig_sha256>,<sha256>,true,"crossfaded loop 12s, mono point-source, 48 kHz","\"Fireplace Sound Loop\" by PagDev — CC0 — https://opengameart.org/content/fireplace-sound-loop（已循环拼接、单声道化、48 kHz）",false,,,,,n/a,assets/audio/licenses/LICENSES/oga_146,main,"OGG q5; seam check AUD-T05"
civ_bell_town,sfx/civ/civ_bell_town_1.wav,oga_164,"Glass Bell Sounds",Varkalandar,OGA-BY 3.0,OGA-BY 3.0,https://opengameart.org/content/glass-bell-sounds,https://opengameart.org/sites/default/files/hjm-glass_bell_1.wav,2026-12-17,<orig_sha256>,<sha256>,true,"edited tail fade, 48 kHz, -22 LUFS","\"Glass Bell Sounds\" by Varkalandar — OGA-BY 3.0 — https://opengameart.org/content/glass-bell-sounds — modified: tail fade, 48 kHz, normalized",false,,,,,n/a,assets/audio/licenses/LICENSES/oga_164,main,"multi-licensed: chose OGA-BY 3.0; attribution in Credits screen"
mus_peace_dawn,music/mus_peace_dawn/full.ogg,oga_096,"Town Theme RPG",cynicmusic,CC0,CC0,https://opengameart.org/content/town-theme-rpg,https://opengameart.org/sites/default/files/TownTheme.mp3,2026-12-17,<orig_sha256>,<sha256>,true,"re-arranged stems, loop, 48 kHz, -18 LUFS","\"Town Theme RPG\" by cynicmusic — CC0 1.0 — https://opengameart.org/content/town-theme-rpg — modified: arranged, looped, 48 kHz, -18 LUFS",false,,,,,n/a,assets/audio/licenses/LICENSES/oga_096,main,"M1 temp track; final track TBD by Q-AA-10"
stg_world_born,music/mus_genesis_awakening/stg_world_born.ogg,orig_2026_stg_world_born,World Born Stinger,新世界盒音频组,Project-Owned,Project-Owned,internal,internal,2026-12-17,,<sha256>,false,"human-composed + synth_sfx layers",原创：新世界盒音频组,false,,,,,n/a,assets/audio/licenses/LICENSES/orig_2026_stg_world_born,main,"signature sound: human_original=true; 0% AI"
pwr_volcano_erupt,sfx/powers/pwr_volcano_erupt_1.ogg,sonniss_gdc2024,Bundle excerpt (selected clip),Sonniss #GameAudioGDC 2024 Bundle,Sonniss GDC Bundle License v2.0 (2026-08-27),Sonniss GDC Bundle License v2.0,https://sonniss.com/gdc-bundle-license/,https://sonniss.com/gameaudiogdc,2026-12-17,<orig_sha256>,<sha256>,true,"edited clip, layered, 48 kHz, -18 LUFS","Sonniss #GameAudioGDC 2024 Bundle — used under Sonniss GDC Bundle License v2.0; not redistributed as sound library",false,,,,,no_training,assets/audio/licenses/LICENSES/sonniss_gdc2024,main,"conditional whitelist; approved_by=main; no_redistribute_as_pack; no_ai_training"
```

**字段与 CI 规则**：
- `license_chosen ∈ {CC0 1.0, OGA-BY 3.0, OGA-BY 4.0, CC-BY 4.0, Project-Owned, 条件白名单: sonniss_gdc_v2, sitkov_free_pack, zapsplat_standard, subspace_400_loops}`；其余值使 AUD-T13 失败。
- 条件白名单条目必须 `approved_by` 非空且 `snapshot_dir` 含许可页快照。
- `ai_assisted=true` 时 `ai_tools/ai_date/human_edit_note/ai_reviewer` 必填；`source_id` 属 Sonniss 或 `source_ai_policy=no_training` 时 `ai_assisted` 必须为 false（AUD-T14 负例）。
- 外部文件必须有 `source_id` 且与 `SOURCES.csv` 对应；`credits.csv` 每行生成一条 `attribution_text` 进 `THIRD_PARTY_NOTICES.txt`，游戏内 Credits 屏自动渲染。
- 原文件与处理后文件双 `sha256`，便于“原始=CC0 录音、成品=已修改”的证据链。

---

## 7. 对 AUDIO_PLAN 的修改建议（AA-01…AA-24）与开放问题（Q-AA-01…Q-AA-12）

### 7.1 修改建议 AA

| 编号 | 目标位置（[AUDIO]） | 建议修改 | 依据 |
|---|---|---|---|
| **AA-01** | §6.1 白名单表 | 新增“条件白名单（主进程逐包审批）”行：Sonniss #GameAudioGDC（EULA v2.0，2026-08-27；商用/修改/免署名；禁再分发为素材包；**禁 AI 训练/增强**；按下载日版本留快照）、Andrew Sitkov Free Music Starter Pack（自定义；商用/免署名/可改/禁转售再分发/无 AI）、Zapsplat Basic（须署名 “ZapSplat”，仅 mp3）、itch SubspaceAudio 400 loops（付费 CC-BY 4.0） | S28、S29、S33、S43、S44、S30 |
| **AA-02** | §6.1 表 CC-BY 行下 | 明写“**CC-BY 3.0-only 不入白名单**（反 DRM 条款：OGA FAQ 原文）”；并列出实测 15/49 热门 OGA 音乐为 CC-BY 3.0-only（含 Matthew Pablo 多首）；如需使用须联系作者改许可或取得书面豁免 | S12；§2.4 |
| **AA-03** | §3.3 曲目表 | 增加“素材候选”列（每曲 1–2 个 §2 候选 + license + fallback 合成）；M1 三首（`mus_menu_overture`/`mus_peace_dawn`/`mus_genesis_awakening`）先以白名单候选作 temp（如 M39 Celtic Impulse（CC-BY 4.0，D Dorian，72–144 bpm 可重排）、M01 Town Theme RPG（CC0）、M03 The Field Of Dreams（CC0，约 1:24）），并注明“temp 曲不计入签名音最终验收” | S36、S37、S96、S94 |
| **AA-04** | §1.3 Cargo 注释与 RON 示例 | 补注：`bevy_kira_audio 0.27.1` 解析 `kira 0.12.6`、`cpal 0.18.2`；features `default=["ogg","spatial"]`；`settings_loader` 的 RON 字段在 0.27.0 由 `file` 改名 `asset`；若启用需按 0.27.1 写样例并加回归测试，或暂不启用 | S230、S232、S233 |
| **AA-05** | §1.6 / §2.2 | 明确“OGG 容器一律 Vorbis；不使用 Ogg Opus 资产”（kira 0.12.6 无 opus feature）；AUD-T03 增 `codec_name == "vorbis"` 断言；给出 Vorbis q4/q5/q6 与 WAV 体积对照 | S234、S221 |
| **AA-06** | §2.2 音乐规格 | 补“48 kHz 重采样命令与 q 档定义（`-c:a libvorbis -q:a 6 -ar 48000 -ac 2`）”；注明母带 24-bit FLAC 存 `src/`；提示 Vorbis 实际码率随内容 ±20%，包体估算按 ±20% 预留 | S219、S220、S221 |
| **AA-07** | §2.3 / §4 引导段 | 增加“素材来源矩阵”：A 类 UI←Kenney Interface Sounds/UI Audio + 合成；C/D 类←OGA 80 CC0 creature ×2 + Freesound 动物/龙吼（仅作层）；E/F 类←OGA CC0 工具人声包 + Freesound；G/H 类←Freesound CC0 长录音 + OGA CC0 循环 + 合成；签名音一律自研/外包 | §5；S101–S175 |
| **AA-08** | §6.2 来源表（Kenney、Freesound 行） | Kenney 更新为“10 个音频包：8 个 SFX/音乐包共 595 文件 + 2 个配音包（v1 不用）”；Freesound 行补：**下载原文件需登录**、API v2 Token/OAuth2、2026-07 GenAI 偏好面板、CC0 过滤 URL 写法、采前逐页复核并保存快照 | S01–S11、S19–S27 |
| **AA-09** | §6.2 来源表新增“禁例/灰名单” | 增行：BBC Sound Effects（个人/教育；商用须 licence）→ 禁；FreePD.com 已于 2008–2025 后永久关闭 → 不可依赖；Pixabay（Cloudflare 未核验、非 CC0、禁独立分发）→ 默认禁；Purple Planet / Musopen（抓取异常/拦截）→ 待核验；Abstraction Music（先联系+付费支持+部分专辑禁游戏）→ 禁 | S32、S34、S38、S39、S41、S42 |
| **AA-10** | §5.4 工具链 | 列出已核许可：jsfxr Unlicense、sfxr MIT、Bfxr Apache-2.0（Flash/AIR 遗留，不推荐）、rFXGen Zlib、ChipTone（输出 CC0）、FamiStudio MIT、Bosca Ceoil Blue MIT（原版已归档）、LabChirp 许可不明（仅草稿）、LMMS/Ardour GPL-2.0（输出归作者）、REAPER $60/$225 专有、SuperCollider GPL-3.0、Csound LGPL-2.1+、Tidal GPL-3.0 且归档、Sonic Pi MIT（samples 另许可） | S201–S218 |
| **AA-11** | §5.4 新增“工具许可 vs 作品许可”小节 | 写清：工具许可不传染输出；但 DAW 内置 demo 采样/合成器预置/Sonic Pi 自带 samples/第三方 sample library 单独受许可约束，不得当 CC0 入包；CI 只依赖开源离线工具（synth_sfx + FFmpeg + 可选 oggenc） | S213、S207、S208、S219 |
| **AA-12** | §5.4 依赖与 CI 工具 | `synth_sfx` 建议 `hound = "=3.5.1"`（Apache-2.0）；响度用 FFmpeg `ebur128=peak=true`/`loudnorm`（已核文档存在）；`loudness-scanner` 不推荐（2023 后无提交）；如需库级 R128 用 `libebur128`（MIT，活跃） | S220、S225、S226、S227 |
| **AA-13** | §6.3 署名格式 | 增 CC0/OGA-BY/CC-BY 4.0 三种可复制模板；CC-BY 4.0 必须含 `modified` 布尔 + 修改说明 + 许可链接；多许可写 `license_chosen`；条件白名单条目给建议文本；补游戏内 Credits 屏“补充素材”小节示例 | §6.1；S12 |
| **AA-14** | §6.4 AI 规则 | 增加来源侧 AI 条款：Sonniss 禁止 AI 训练/使用（来源素材不得进入 AI 草稿或生成式工具链）；Freesound 尊重上传者 GenAI 偏好；登记字段增 `source_ai_policy`；AI 工具不得以 Sonniss 素材作 prompt/训练/重合成 | S19、S29 |
| **AA-15** | §2.1 / §6.5 模板 | 采用 §6.4 宽表 `credits.csv`（合并 SOURCES+CREDITS 字段，含 `orig_sha256`、`license_chosen`、`source_ai_policy`、`approved_by`、`snapshot_dir`）；CI 由 `credits.csv` 投影生成 `THIRD_PARTY_NOTICES.txt` 与 Credits 屏 | §6.4 |
| **AA-16** | §7.1 AUD-T13/T14 | AUD-T13 增负例：黑名单许可（CC-BY-SA/GPL/CC-BY-NC/CC-BY 3.0-only/未登记）必须失败；AUD-T14 增负例：Sonniss 来源标 `ai_assisted=true` 或 `source_ai_policy` 非 `no_training` 时失败；条件白名单无 `approved_by` 失败 | §6.4 |
| **AA-17** | §1.5 / §3.2 混音实现 | 利用 0.27.0 新增的 `AudioTrack` + `with_effect`/`add_effect` 与自定义 `Effect`，把 stinger ducking（-6 dB/150 ms/3 s 恢复）、主总线 compressor/limiter、低通（雾/水下）尽量下沉到 kira；保留 `set_volume` 补间回退；`EffectTail`/自定义效果 CPU 需进 AUD-T11/T16 | S232、S231 |
| **AA-18** | §7.1 AUD-T03/AUD-T05 | AUD-T03 增：OGG 必为 Vorbis；外部下载原文件（常 44.1 kHz/MP3）必须先 48 kHz 重采样并保存 `orig_sha256`；AUD-T05 循环缝检查对 Freesound 长录音切环同样生效 | S22、S234 |
| **AA-19** | §7.1 AUD-T04 | 增：Freesound/OGA 原文件未经处理的响度不得直接进 manifest；`ebur128` 结果缓存键用处理后 `sha256`；对“原文件与成品”双记录 | S220 |
| **AA-20** | §8 M0/M1 | M0 占位音直接用 Kenney CC0 包（无需登录）+ jsfxr/ChipTone 草稿；M1 三首音乐用白名单 temp（M01/M03/M39 等）先跑通状态机与循环，等外包/原创签名曲到位再替换；不因等外包阻塞 M1 | S01–S10、S202、S204 |
| **AA-21** | §6.1 表新增列 | 增加“是否可用于 AI 训练/生成”列：CC0/OGA-BY/CC-BY 4.0=允许（但项目不训练）；Freesound=遵上传者偏好；Sonniss=**禁止**；Zapsplat=待核；Sitkov=页面声明无 AI 但条款未授权训练 | S19、S29、S44 |
| **AA-22** | §6.2 jsfxr 行 + OGA 行 | jsfxr 更新为 506★、2026-05-05 推送、Unlicense；OGA 行补过滤 tid（12/13 类型；4/10310/31772/17981 许可）与 `sort_by=count` 用法；提示“列表过滤 ≠ 逐页核验” | S13、S202 |
| **AA-23** | §3.3 注 / §6.4 | 若采用 Incompetech（CC-BY 4.0）或 Scott Buckley，须在 Credits 屏显式署名（曲名+作者+incompetech.com/或作者站+CC BY 4.0 链接+修改说明）；不建议把 Incompetech 知名曲作签名主菜单曲（辨识度高） | S36、S37、S40 |
| **AA-24** | §10.2 外部来源表 | 补入本次核验的 30+ 来源（Kenney 支持页/分类页、OGA FAQ、Freesound FAQ/API、Sonniss 主页+许可页、Zapsplat、BBC、FMA、Incompetech、Scott Buckley、Abstraction、FreePD、Sitkov、ChipTone、rFXGen、FamiStudio、Bosca Ceoil Blue、LMMS、Ardour、REAPER、SuperCollider、Csound、Tidal、Sonic Pi、Audacity、Tenacity、SoX、Vorbis/Opus、loudness-scanner、libebur128 等），并修正 jsfxr star 数 505→506 | `web_refs/ext-audio/SOURCES.md` |

### 7.2 开放问题 Q-AA-01…Q-AA-12（送主进程裁决）

| 编号 | 问题 | 建议默认 | 影响 |
|---|---|---|---|
| **Q-AA-01** | Sonniss #GameAudioGDC 是否纳入条件白名单？（体量 23.5 GB/年包；商用免署名；禁再分发/禁 AI 训练） | 纳入，限“人工挑选→剪辑→成品入包”，保存许可快照与下载日 | 可获高质量灾害/环境实录音；需主进程审批与存储规划（不写 C 盘） |
| **Q-AA-02** | Zapsplat Basic 是否值得用（可商用但**必须署名 ZapSplat**、仅 mp3）？ | 不进主线；有缺口时再评估 | 署名与 mp3 质量折损 |
| **Q-AA-03** | 15 条 CC-BY 3.0-only 优秀 OGA 曲（Matthew Pablo 等）是否联系作者升级 CC-BY 4.0 / 购买授权？ | 不联系则禁入；如需作 #1/#4 候选可由主进程统一发邮件询问 | 可能补齐最贴合的 #3/#4 曲目 |
| **Q-AA-04** | 是否接受 Incompetech（CC-BY 4.0）作为 M1 temp/非签名正式曲？ | 接受为 temp；正式曲优先原创/外包；若采用则严格执行署名 | M1 可提前有声；署名合规成本 |
| **Q-AA-05** | Andrew Sitkov Free Starter Pack（自定义、免署名、禁再分发、无 AI）是否纳入条件白名单？ | 纳入候选池并留证；不进“白名单 T1/T2”表 | 快速补 20 曲（OGG 83 MB） |
| **Q-AA-06** | Freesound 是否由主进程统一注册账号并用 API 批量下载/记录？还是人工逐条下载？ | 注册 1 个项目账号 + API 检索元数据，下载走登录账号或人工；逐条快照 | 效率 vs 合规留证 |
| **Q-AA-07** | Pixabay / Musopen / Purple Planet 是否安排人工复核（Cloudflare 拦截）？ | 按当前默认禁；除非需要特定素材再复核 | 影响可用来源数量（有限） |
| **Q-AA-08** | 是否在 CREDITS 中记录工具名（synth_sfx、jsfxr、ChipTone、FamiStudio、LMMS 等）？ | 记录（`notes` 或 `generator` 字段），不要求署名 | 可追溯性 |
| **Q-AA-09** | 外部 CC0 原始文件是否入 Git LFS？还是仓库只放处理后成品 + URL/sha256？ | 只放处理后成品与 `SOURCES.csv`；原文件放 `web_refs/ext-audio/downloads/`（不入 git） | 仓库体积与可复现性 |
| **Q-AA-10** | M1 三首曲目是否允许直接用 CC0/CC-BY 4.0 现成曲并标“改编”？ | 允许作 temp；正式版由 Q-AU-09 外包/原创决定 | 影响 M1 排期与 [AUDIO] §3.3 签名音策略 |
| **Q-AA-11** | 外包合同是否加入“不得使用 Sonniss/GDC 包样本、不得再分发受许可限制素材”条款？ | 加入 | 外包交付合规（S29 的“re-designed sounds remain licensed material”限制再分发） |
| **Q-AA-12** | 是否允许 `synth_sfx`/Unity 外工具使用 ChipTone（输出 CC0）作为草稿来源并在 `credits.csv` 记 `source_ai_policy=n/a`？ | 允许，记工具名与版本 | 提高 UI/8-bit 草稿速度 |

---

## 8. 局限、未验证项与下载建议（给 R4 的落地顺序）

1. **未验证项**：Pixabay、Musopen、Purple Planet、BBC FAQ/license 未能取得原文（Cloudflare 或 JS 壳）；Freesound 约 130 条候选仅经 CC0 过滤列表核验（其中 5 条逐页核验）；OGA `zombies-sound-pack` 仅列表页；OGA 曲目时长未逐个 `ffprobe`（[待实测]）；Sonniss 包未实际下载核验（只读许可）；`bevy_kira_audio` 实际延迟/CPU/内存未在目标机实测（[AUDIO] §10.3 已列）。
2. **下载顺序建议**（最小起步，全部无需登录/无争议）：① Kenney Interface Sounds + Impact Sounds + RPG Audio + Music Jingles（CC0，约 3 MB 级）→ M0/M1 占位；② OGA 整包（rubberduck 10 包 + qubodup 脚步/木裂 + HaelDB 脚步/法术 + StarNinjas 20 sword + artisticdude swishes + PagDev 壁炉 + Ylmir 雨 loop + wind1 + Zhelanov? no 非白名单）→ M1/M2；③ Freesound 登录后按 §5 首选清单下载（每次下载留快照）；④ Incompetech 按 M39/Achaidh/Fiddles 等曲目按需下载并署名；⑤ 如 Q-AA-01 通过，再按需下载 Sonniss 单卷挑选。
3. **保留证据**：每个来源建 `assets/audio/licenses/LICENSES/<source_id>/`，存：许可页 HTML/PDF、单音/单曲页文本、下载清单、`sha256`；条件白名单另存 `approved_by` 签字记录。
4. **对 [AUDIO] 的净影响**：无需改变其架构/预算/验收设计；新增的是 §6.1 的条件白名单与黑名单、§6.2 的来源细节与过滤方法、§5.4 的工具许可事实、§1.3 的两条版本细节（`asset` 字段、无 Opus）、以及 §3.3 的临时曲候选；AA-01…AA-24 均可在 [AUDIO] 下一版原地吸收。

---

*（完）*
