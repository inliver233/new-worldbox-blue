# 实现审校：I6 音频资产 MVP（`feat/i6-audio-assets-mvp` @ `5551636`）

> 审校类型：独立只读审校（不合并、不改分支源码、不碰分支 git 写）｜审校日期：2026-12-21（`review-old-2`）
> 被审 commit：`5551636e3c907d8f122962edc46a1fb026d746a2`（`feat/i6-audio-assets-mvp`，2026-12-18 04:48 +0800，parent `9933317`）
> 审校时基线：`game` main `785dd4d` → 审校期间推进 `e8ee520` → `cd4809f` → `968c43b` → `01bda43` → `d259265`（2026-12-21 02:50–03:4x；`9933317..d259265` 未触 `assets/audio`、`tools/audio`、`crates/wb_render/src/audio/table.rs`、`crates/wb_app`、`crates/wb_render`）。收尾时另一进程已合入 `feat/i6-art-polish-r2` 到 main `c36aebb`（03:51:49，仅 `assets/art`/`tools/art`/报告），对 audio 无影响；对 main `c36aebb` 复跑 `merge-tree main × audio` 仍 **exit 0**
> 对照：`docs/I6_AUDIO_ASSETS_MVP_REPORT.md`（分支内）、`assets/audio/LICENSE`、`assets/audio/manifest.json`、`crates/wb_render/src/audio/table.rs`（270 条 `CueDef`）、`synthesis/blueprint/AUDIO_PLAN.md` §2–§7、`synthesis/blueprint/V1_SCOPE_PLAN.md` V1-P10 / D48 D-V1-07、`synthesis/ops/branch-triage-2026-12-21.md:25`、`feat/i6-audio-kira`（未合）`crates/wb_app/src/audio/kira_driver.rs:267-290`
> **结论：有条件通过（Conditional Pass）— 7.6/10 — P0×0 / P1×3 / P2×8 — 技术面可合并（纯新增文件、零冲突、校验 PASS、逐字节可复现、零 Rust 改动）；但合入前须先由主进程裁决「60 MiB 未压缩 WAV 进 main 历史 vs D48 V1-P10 口径（≥4 曲+≥40 SFX）」，并在 V1 音频出口（V1-P10 / AUD-T13 / AUD-T24）前补许可登记与 kira 路径适配**

---

## 0. 一句话结论

这是一包**彻底原创、确定性可复现、与 `table.rs` 270 条 cue 1:1 对齐**的程序化合成 WAV（16 music + 10 stingers + 6 layers + 238 SFX，48 kHz/16-bit，59.81 MB）外加零依赖 Node 生成器（3,074 行）与校验器（372 行）。我独立复验：`check_audio_assets.mjs` **PASS（270 文件）**，篡改 1 字节 → **FAIL sha256，exit 1**；`gen_audio_assets.mjs --out <tmp>` 全量重生成 **270 WAV + manifest + LICENSE 与提交逐字节一致（0 DIFF）**；独立解析 270 文件头/sha256/声道（238 单声道 + 32 立体声）/时长/总字节 = manifest；独立用 `parseCueTable` 对照 `manifest` 的 `priority/max_voices/duration_ticks/bus/kind/looped` **0 偏差**；零 Rust/Cargo 改动，`main+audio` 合并树 `cargo test -p wb_render --test real_assets --locked` **5/5**、`cargo test -p wb_app --locked` **74 lib + 1 集成全绿**；与 main `merge-tree` 三次均 **exit 0 零冲突**；许可为 100% 原创程序化合成、无第三方采样/录音/旋律、无 AI 生成、`LICENSE` + manifest `license` 字段齐；对 `feat/v0-10b-assets-bind`/`v0-T2`/`v0-app-three` 均**不新增任何冲突**（audio 全是 A 文件）。

三条 P1 都**不是资产 bug**，而是「范围/体量裁决 + 跨分支契约 + 登记缺口」：① 60 MiB 不可压缩 WAV（zlib6 仅 52.8 MiB，压缩率 0.88）进 main 历史，会把仓库 size-pack 从 11.8 MiB 拉到 ~60 MiB 级，而报告自承「MVP 非成品级、可被替换」，D48 裁决 V1-P10 只需 ≥4 曲 + ≥40 SFX；② 默认 `task` 布局与未合入的 `feat/i6-audio-kira` 驱动 `asset_rel_path()` 不一致，实测 kira 驱动在当前布局只能命中 **194/270**（缺 10 stinger + 6 layer + 24 ui + 36 ambience）；③ `SOURCES.csv`/`CREDITS.csv`/`NOTICE`/`audio.lock.json`/`sound_defs.ron` 未建、manifest 无 `ai_assisted` 字段（报告 §5.3/§8.7 已诚实披露）。全部 MVP 取舍（WAV-only、无变体、时长 8–11.25 s、RMS 非 LUFS、UI 单声道、无试听）在报告 §8.1–8.9 均已列明。

---

## 1. 审校范围与方法（全部实测）

分支改动 275 文件 `+10010/−0`（全为 **A**）：`assets/audio/{music×16,stingers×10,layers×6,sfx×238}/*.wav` 270、`assets/audio/manifest.json`（185,540 B）、`assets/audio/LICENSE`、`tools/audio/gen_audio_assets.mjs`（3,074 行）、`tools/audio/check_audio_assets.mjs`（372 行）、`docs/I6_AUDIO_ASSETS_MVP_REPORT.md`（287 行）。**零 Rust/Cargo 改动**（`git diff 9933317 5551636 -- crates Cargo.toml Cargo.lock` 空）。工具零第三方依赖（`node:fs/path/crypto/url`），无 `Math.random`/`Date.now` 参与合成（仅 CLI 计时），无网络/子进程/嵌入 base64。

| 项 | 实测命令/方式 | 结果 |
|---|---|---|
| 合并冲突 | `git merge-tree --write-tree --name-only main feat/i6-audio-assets-mvp`（`785dd4d`/`e8ee520`/`01bda43`） | **exit 0 零冲突**；合并树相对 main 只新增分支 275 文件（`git diff --name-status main <tree>` 无非新增条目） |
| 校验器（分支自带） | `node tools/audio/check_audio_assets.mjs`（临时 detached worktree，`main+audio` 合并树，输出重定向） | **PASS：270 files**；exit 0；`music 16 -18.10 / stingers 10 -18.01 / layers 6 -18.88 / sfx 238 -18.92 dBFS`；overall mean RMS -18.84；max peak -3.05 dBFS；looped 60；worst seam jump 0.011；耗时 **16.4 s**（报告写 ~7 s） |
| 负例 | 复制包到 tmp，翻转 `sfx/ui_click.wav` 第 100 字节 → `check_audio_assets.mjs --dir <neg>` | **FAIL (1 problems): ui_click: sha256 mismatch，exit 1** |
| 可复现 | `node tools/audio/gen_audio_assets.mjs --out <tmp>` + `diff -rq <tmp> assets/audio` | **0 DIFF**（270 WAV + manifest.json + LICENSE 逐字节一致；35.9 s，报告写 ~100 s） |
| 独立文件核对（自写脚本） | 读 270 文件头与字节：RIFF/WAVE、PCM=1、16-bit、48 kHz、`RIFF size+8==len`、sha256、声道、duration | bad=0；238 单声道 / 32 立体声（16+10+6）；total 62,713,532 B = manifest `total_bytes`；270 个 sha256 全唯一；music 8.00–11.25 s、stingers 3.50–6.00 s、layers 8.00 s、sfx 0.08–0.80 s；by cat：music 29.56 MB、stingers 9.60 MB、layers 9.22 MB、sfx 14.34 MB |
| 独立 table↔manifest 核对 | 导入 `parseCueTable` 得 270 条，与 manifest 逐条比 `kind/bus/looped/priority/max_voices/duration_ticks/category` | **0 mismatch**；manifest 每条 21 字段齐全（`id…table_index`） |
| 信号抽检 | 解码 music/stinger/ui/神力/生物 WAV 的 peak/RMS/ZCR | `mus_menu_overture` -5.28/-18.00 dBFS ZCR 0.033；`ui_click` -5.35/-21.00；`pwr_nuclear` -7.35/-18.00；非静音、非削波、非直流 |
| 压缩率/仓库体量 | zlib level 6 逐文件估算；`git count-objects -vH`；`.gitattributes` | WAV 属近随机 PCM，zlib6 **52.8 MiB（0.88）** → git pack 几乎压不动；当前 main `size-pack 11.83 MiB`（最大 blob 7.3 MB 字体）；仓库**无 Git LFS**（`.gitattributes` 只有 `eol=lf`） |
| 集成测试（`main+audio` 合并树，`CARGO_TARGET_DIR=E:\rust\target-review-old2`） | `cargo test -p wb_render --test real_assets --locked`；`cargo test -p wb_app --locked` | real_assets **5 passed**；wb_app lib **74 passed** + `save_roundtrip` 1 passed；exit 0 |
| 冲突面 | `merge-tree` 与 `v0-10b-assets-bind`、`v0-T2-session-save`、`v0-app-three`、`i6-audio-kira` 两两 | `v0-T2`/`v0-app-three` **exit 0**；`v0-10b` 4 文件（`wb_app/src/{lib.rs,raster.rs,screens/mod.rs,ui/mod.rs}`）与 `main × v0-10b` **完全相同**；`i6-audio-kira` 5 文件（`Cargo.toml`、`crates/wb_app/src/audio/mod.rs` add/add、`lib.rs`、`main.rs`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`）与 `main × i6-audio-kira` **完全相同** → audio 分支**不新增冲突面** |
| 许可/内容扫描 | 读 `LICENSE`、manifest `license`、generator 头部与关键词检索（`http|freesound|opengameart|beethoven|…|base64|readFileSync`） | 仅 `readFileSync(table.rs/manifest)`；无外部 URL/嵌入素材；`assets/audio/LICENSE`：ORIGINAL、无第三方采样/录音/旋律/AI、确定性、可再生成；manifest 顶层与 270 条 `license = "original · synthesized by tools/audio/gen_audio_assets.mjs"` |

说明：首次在 `| tail` 管道下运行校验器时 >180 s 无输出（进程 CPU 仅 1.1 s），强制结束后改写重定向/带 `timeout` 的 4 次运行均 16–50 s 内 **PASS**；不可复现，判断为本机首读 270 个新 WAV 的环境/管道缓冲现象，**不计分支缺陷**。分支 worktree `game-worktrees/i6-audio-assets-mvp` 审校前后 `git status --short` 为空；临时 worktree/生成目录在 `E:/新worldbox项目调查/tmp/`，用后已删；未改 game 仓/未合并/未提交。

---

## 2. 结论、评分与缺陷清单

**评分 7.6/10**（确定性与可复现 9.5、table 对齐 9.5、校验器/负例 8.5、文档诚实度 8.5、许可/AI 原创性 8.0、登记合规 5.5、体量/范围经济性 5.0、生产就绪度 5.0[已披露 MVP]）。结论：**有条件通过 — 技术面可合并；合并前先裁 P1-1（体量/范围），P1-2/P1-3 可随合并或 V1 音频出口前落实**。

| 级别 | 编号 | 问题（证据） | 处置 |
|---|---|---|---|
| **P1** | P1-1 | **60 MiB 不可压缩 WAV 进 main 历史 vs D48 V1-P10 口径**：`git ls-tree -r -l 5551636 -- assets/audio` = 62.9 MB（WAV 62,713,532 B；music 28.2 + stingers 9.2 + layers 8.8 + sfx 13.7 MiB）；zlib6 实测 52.8 MiB（0.88）→ git pack 压不动，main `size-pack` 11.83 MiB → 合入后 ~60 MiB 级；`assets/audio/LICENSE:20-23` 与报告 §8.1 自承「MVP 程序化合成、偏电子/8-bit、非成品级、后续可按白名单替换」；D48 D-V1-07 / `V1_SCOPE_PLAN.md:3` 裁 V1-P10 只需 ≥4 曲 + ≥40 SFX，16 曲/238 SFX 为 V1.x/V2；`branch-triage-2026-12-21.md:25` 与 `GAME_DEV_REQUIREMENTS.md:999` 均标「二进制体量需裁决」；仓库无 Git LFS | **合并前裁决（三选一）**：(a) 转码 music/stingers/layers（46.2 MiB）→ OGG Vorbis q4–q6（估 ~8–14 MiB）+ 保留短 SFX WAV → 总 ~22–28 MiB（入 medium 档 56 MB 内；需补编码脚本，kira `kira-backend` 已带 `ogg+wav` feature，见 `feat/i6-audio-kira:crates/wb_app/Cargo.toml:39`）；(b) 裁剪为 V1-P10 子集（≥4 曲 + ≥40 SFX ≈ 10 MB）再合；(c) 主进程明确接受 60 MiB 进历史 → 原样可合 |
| **P1** | P1-2 | **布局与 `feat/i6-audio-kira` 驱动不匹配**：默认 `task` 布局 `assets/audio/{music,stingers,layers,sfx}/<id>.wav`（报告 `docs/I6_AUDIO_ASSETS_MVP_REPORT.md:100` 已披露）；`feat/i6-audio-kira:crates/wb_app/src/audio/kira_driver.rs:267-290` 期望 `audio/music`（含 Stinger/Layer）、`audio/ui`、`audio/ambience`、`audio/sfx`；实测按 kira 规则 `kira_path == "audio/"+file` 仅 **194/270** 命中，缺 10 stinger + 6 layer + 24 ui + 36 ambience（`sfx/wx_*` 17 循环与 `amb_*` 19 归 Ambience，全被驱动按 `audio/ambience/` 找）→ 合入后 kira 驱动若直接上线，这 76 条会静默找不到文件；当前 main 只有 `NullAudioBackend`（`crates/wb_app/src/audio/mod.rs`），故眼下无运行时影响 | 两者合入 V1 时同批改驱动 4 行（Stinger/Layer→`stingers`/`layers`、Ui→`sfx`、Sfx+Ambience→`sfx`）或读 manifest `kira_path` 映射；或 `--layout kira` 镜像（多占 ~15–20 MB，与 P1-1 冲突，不推荐）；或改默认布局为 kira 布局 + manifest 映射 |
| **P1** | P1-3 | **许可/登记文件缺口（已披露）**：`assets/audio` 仅 `LICENSE` + `manifest.json`；AUDIO_PLAN §2.1/§7 与 AUD-T13/AUD-T24 要求的 `licenses/SOURCES.csv`（可空表+“无外部素材”说明）、`CREDITS.csv`（原创合成也应登记 author/license/attribution）、`THIRD_PARTY_NOTICES.txt`、`audio.lock.json`、`sound_defs.ron`/`sfx_map.ron`/`music_states.ron`/`ambience_map.ron` 均未建（报告 `:209`、`:270` §8.7 明确披露）；manifest **无 `ai_assisted` 字段**（`grep -c ai_assisted manifest.json` = 0；AUDIO_PLAN §6.3 要求在 lock/credits 登记 `ai_assisted: bool`），AI 声明仅在报告 §5.3 与 LICENSE 文本 | 随合并或 V1 音频出口前补：`CREDITS.csv`（270 行或 4 行分类）、`SOURCES.csv`（表头+零外部源说明）、`NOTICE`、`audio.lock.json`（可由 manifest 派生 + `ai_assisted:false` + `generator` 字段）、manifest 顶层/每条加 `ai_assisted:false`。原创无第三方归属义务，**不阻塞合入 main**，但 V1-P10「许可/AI 披露齐全」验收前必须闭合 |
| P2 | P2-1 | `--layout kira` 时 manifest 仍写 `layout: "task"`（`gen_audio_assets.mjs:3038` 硬编码）；`--only` 局部重生成只更新 `cues/total_bytes/counts`（`:3015-3028`），不重算顶层 `loudness.overall_mean_rms_dbfs`/`max_peak_dbfs`（`:3045-3046`）→ 局部重生成后顶层统计陈旧 | 低风险；修 2 行 |
| P2 | P2-2 | 10/238 SFX 的逐文件 RMS 低于类目标 >3 dB（峰值上限 -3 dBFS 触发衰减）：`hum_work_hammer` -24.64、`hum_work_chop` -23.85、`pwr_lightning_strike` -22.76、`hum_build_damage` -22.73、`hum_work_mine` -22.38、`hum_work_anvil` -21.70、`cr_shark` -21.27、`hum_combat_sword` -21.25 等；校验器只查类均值（±2.5 dB）与全包均值 `[-20.5,-17.0]`（`check_audio_assets.mjs:44-46,318-329`），单条不报；报告 §5.2 范围 `-24.64…-18.00` 已如实列出 | 可接受；V1 母带时统一 |
| P2 | P2-3 | 校验器未比对 `priority/max_voices/duration_ticks` 与 `table.rs`（只比 `kind/bus/looped/category`，`:236-239`）；独立核对当前 0 偏差 | 建议补 3 行比对防 `table.rs` 后续变更漂移 |
| P2 | P2-4 | `check_audio_assets.mjs`/`validate_assets.mjs` 均未接入任何 CI/cargo 门禁（`scripts/verify*.mjs` 无引用；继承项） | 继承；CI 接入时一并 |
| P2 | P2-5 | 校验器循环缝判据 `limit = Math.max(0.03, 6*typ+0.012)`（`:161`）含 0.03 绝对底；实测 worst 0.011 远低于底，未误放 | 可接受 |
| P2 | P2-6 | 报告耗时口径：`§7`（`:245`）「生成约 100 s」、`§6`（`:215`）「约 7 s」；本机实测 35.9 s / 16.4 s（机器差异，仅口径注记） | 文档小修 |
| P2 | P2-7 | **与 AUDIO_PLAN 的 MVP 偏离（全部已披露 §8）**：仅 WAV 无 OGG/FLAC；无 SFX 变体（每 cue 1 个）；music 8–11.25 s（目标 1:50–3:00）、wx/amb 循环 0.8 s（目标 4–20/15–40 s）、layers 8 s 未与曲目 BPM/长度对齐；RMS dBFS 近似（非 LUFS-I / dBTP；V1-P10 要求 -18 LUFS）；UI 24 条单声道（AUDIO_PLAN 要求立体声）；`ui_hover/slider_tick/camera_zoom_tick` 被 80 ms 下限抬高；`music_states.ron`/`ambience_map.ron` 等映射未生成；未做试听/频谱/相似度评估（§8.8 披露） | MVP 取舍可接受；V1-P10/V1.x 生产化清单（报告 §8 已列） |
| P2 | P2-8 | manifest 无 `generated_at`/版本哈希无签名；`CREDITS` 无——已在 P1-3；`LICENSE` 文本首行「WorldBox-like project」为描述性用词，无商标/署名问题 | 无需动作 |

---

## 3. 合规核对（许可 / 侵权 / AI 披露）

| 项 | 要求/口径 | 实测 | 判定 |
|---|---|---|---|
| 第三方素材 | 无采样/录音/既有旋律引用 | 生成器 3,074 行全部为自写 DDS/ADSR/正弦·三角·方波·锯齿·FM/噪声/鼓/和弦算法（`tone/noise/bell/drum/inst*`）；关键词扫描无外部 URL/曲名/base64；270 个 sha256 互异（无复制粘贴同一素材） | PASS（原创） |
| AI 生成 | 无未披露 AI 音频 | 报告 §5.3/§9 声明「无 AI 生成音频」；LICENSE 同句；生成器无模型/网络调用 | PASS（附注：manifest 缺机器可读 `ai_assisted:false` 字段，见 P1-3） |
| LICENSE | 明确原创/可再生成/许可归属 | `assets/audio/LICENSE` 16 行：ORIGINAL、无第三方义务、attribution「synthesized by tools/audio/gen_audio_assets.mjs」、固定种子可复现、范围与质量说明、指向 AUDIO_PLAN §6–§7 白名单（CC0/OGA-BY/CC-BY 4.0） | PASS |
| manifest `license` | 每条与顶层 | 顶层 + 270/270 条含 `original`；校验器检查 | PASS |
| `SOURCES.csv`/`CREDITS.csv`/`NOTICE`/`audio.lock.json` | AUDIO_PLAN §2.1/§7、AUD-T13/T24 | **未建**（报告 §5.3/§8.7 披露） | **GAP → P1-3** |
| 与 `table.rs` 单一真源 | 270 条 `CueDef` id/kind/bus/looped/priority/max_voices/duration_ticks | 生成器/校验器**直接解析** `table.rs`（不复制清单，`gen_audio_assets.mjs:77-127`）；独立比对 270 条 **0 偏差**；main 未改 `table.rs` | PASS |
| 对 `world_hash`/回放 | 音频资产不得进模拟哈希 | 纯资产 + 工具，零 Rust 改动；main 外观层不读 `assets/audio` | PASS |

---

## 4. 内容与质量评估（无试听，仅客观指标）

- 结构：music 16 曲各有 `{bpm, beats, root, scale, prog}`、乐器与独立 render（报告 §4.3 表）；6 分层 8 s 循环；238 SFX 逐 id 显式配方（报告 §4.6）；循环缓冲模长回卷 + 持续音频率量化整数周期 + 包络首尾归零；实测 worst seam jump 0.011（满幅 1.0）。
- 响度：逐文件 RMS 归一到分类目标（music/stinger -18、layer -18.5、ui -21、loop -20、sfx -18 dBFS）+ 峰值上限 -3.05 dBFS；全包均值 -18.84；最大峰 -3.05（≤ 任务 -3 dBFS，严于 AUDIO_PLAN -1 dBTP 上限）。**是 RMS 近似，不是 ITU BS.1770 LUFS**（报告已声明）。
- 抽检信号（独立解码）：见 §1 表；peak/RMS/ZCR 合理，无静音/削波/直流。
- 可区分性设计（报告 §4.6）：体型越大基频越低（`cr_small_call` 1.25 kHz vs `cr_giant_call` 72 Hz）等，属配方级声明，未试听；**本审校无听感结论**，报告 §8.8 亦承认无人工听评。
- 结论：作为「让整条音频链路有文件可加载、可校验、可替换」的 MVP 达标；作为 V1-P10 成品出口不达标（已披露）。

---

## 5. 与 main / 在飞分支冲突面

| 组合 | `merge-tree` | 冲突文件 | 是否 audio 引入 |
|---|---|---|---|
| `main × audio`（`785dd4d`/`e8ee520`/`01bda43`） | **exit 0** | 无 | — |
| `audio × v0-10b-assets-bind` | exit 1 | `crates/wb_app/src/lib.rs`、`raster.rs`、`screens/mod.rs`、`ui/mod.rs` | **否**：`main × v0-10b` 单独同 4 文件；audio 与 v0-10b 零重叠路径 |
| `audio × v0-T2-session-save` | exit 0 | 无 | 否 |
| `audio × v0-app-three` | exit 0 | 无 | 否（`main × v0-app-three` 亦 exit 0） |
| `audio × i6-audio-kira` | exit 1 | `Cargo.toml`、`crates/wb_app/src/audio/mod.rs`(add/add)、`lib.rs`、`main.rs`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md` | **否**：`main × i6-audio-kira` 单独同 5 文件；两者路径零重叠（kira 有 `tools/audio/gen_placeholders.py`，audio 有 `gen_audio_assets.mjs`/`check_audio_assets.mjs`） |

→ 资产文件层对 main 与所有在飞分支**零文件重叠**；`feat/v0-app-three` 绑定 `assets/art`、`feat/v0-T2` 改 `assets/ui`，均不触 `assets/audio`。

---

## 6. 合并前必改项 / 裁决项

1. **（合并前裁决）P1-1 体量/范围**：主进程三选一——(a) 转 OGG（music/stingers/layers→Vorbis q4–q6，SFX 保留 WAV，总 ~22–28 MiB）；(b) 裁 V1-P10 子集（≥4 曲 + ≥40 SFX ≈ 10 MB）；(c) 明确接受 60 MiB 进 main 历史原样合。若选 (a)/(b) 需在分支补提交后再合；选 (c) 则技术面可立即合。
2. **（V1 合入 kira 时同批）P1-2**：改 `kira_driver.rs::asset_rel_path()` 4 行或按 manifest `kira_path` 加载；补一条「270 cue 全部能在 `assets/audio` 找到文件」的测试。
3. **（V1 音频出口前，可随合并）P1-3**：补 `CREDITS.csv`/`SOURCES.csv`（空表+说明）/`NOTICE`/`audio.lock.json`，manifest 加 `ai_assisted:false`；接入 CI/AUD-T13/T24。
4. P2：`--layout kira` 的 `layout` 字段、`--only` 顶层响度字段、校验器补 `priority/max_voices/duration_ticks` 比对、报告耗时口径；V1 生产化按报告 §8 清单推进。
5. 合入后复跑：`node tools/audio/check_audio_assets.mjs`、`cargo test -p wb_render --test real_assets --locked`（本审校已在 `01bda43+audio` 合并树验过 5/5 与 wb_app 74+1）。

## 7. 证据路径
- 分支报告：`feat/i6-audio-assets-mvp:docs/I6_AUDIO_ASSETS_MVP_REPORT.md`（`:18` 体量、`:100` 布局不一致、`:209`/`:270` 登记未建、`:215`/`:245` 耗时、`:267` 编码）；`assets/audio/LICENSE`；`assets/audio/manifest.json`。
- 代码：`tools/audio/gen_audio_assets.mjs:77-127`（parseCueTable）、`:2921,3038`（layout 字段）、`:3015-3028,3045-3046`（`--only`）；`tools/audio/check_audio_assets.mjs:161`（seam limit）、`:236-239`（表比对）、`:308-335`（统计）。
- 对照：`crates/wb_render/src/audio/table.rs`（270 `CueDef`）；`feat/i6-audio-kira:crates/wb_app/src/audio/kira_driver.rs:267-290`、`crates/wb_app/Cargo.toml:39`（`features=["ogg","wav"]`）；`synthesis/blueprint/AUDIO_PLAN.md` §2（`:188-205` 目录树、`:233` 格式矩阵、`:269-271` 三档预算）、§5（`:246-250` 响度/时长）、§6（`:873-883` 登记）、§7（`:918-940` AUD-T）；`synthesis/blueprint/V1_SCOPE_PLAN.md:3,40,66`；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md:940,999`；`synthesis/ops/branch-triage-2026-12-21.md:25`。
- 审校时 main：起 `785dd4d`、终 `d259265`（收尾时 `c36aebb` 合入 art-polish，对 audio 无影响）；分支 `5551636`。
