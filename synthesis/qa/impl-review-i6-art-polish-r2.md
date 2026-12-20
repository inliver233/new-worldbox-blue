# 实现审校：I6 美术资产打磨 R2（`feat/i6-art-polish-r2` @ `099a732`）

> 审校类型：独立只读审校（不合并、不改分支源码、不碰分支 git 写）｜审校日期：2026-12-21（`review-old-2`）
> 被审 commit：`099a732ee6edfdfdc47621a0927228e92c5c301f`（`feat/i6-art-polish-r2`，2026-12-18 05:15 +0800，parent `9933317`）
> 审校时基线：`game` main `785dd4d` → 审校期间推进 `e8ee520` → `cd4809f` → `968c43b` → `01bda43` → `d259265`（2026-12-21 02:50–03:4x；`9933317..d259265` 未触 `assets/`、`tools/art`、`crates/wb_app`、`crates/wb_render`）。**审校收尾时（03:51:49 +0800）另一进程已将本分支合入 main `c36aebb`（`merge(art): i6 art polish R2 …`）并删除分支 ref**；实测 `git diff 099a732 c36aebb -- assets/art tools/art docs/I6_ART_POLISH_R2_REPORT.md` 为空（合入内容与本审校对象逐字节一致），本报告的判定基于 `099a732`，同样适用于 `c36aebb` 中的 R2 资产
> 对照：`docs/I6_ART_POLISH_R2_REPORT.md`（分支内）、`assets/art/README.md`、`crates/wb_render/tests/real_assets.rs`、前轮 `synthesis/qa/impl-review-i6-real-assets-a1-extra.md`、`synthesis/qa/artqa-v0-r2-2026-12-21.md`、`synthesis/ops/branch-triage-2026-12-21.md`、AGENTS/CLAUDE D46
> **结论：有条件通过（Conditional Pass）— 8.4/10 — P0×0 / P1×2 / P2×7 — 可合并（零冲突、门禁全绿、无回归、可复现、D46 合规）；P1 为「新门禁强度不足 + 报告/README 口径夸大」，不阻塞合入，但须随合并或 V1 美术迭代修正**

---

## 0. 一句话结论

R2 在不新增帧/页的前提下确实交付了硬改进：**131/131 物种 idle 剪影二值唯一（main A1x 实测 106/131、25 重复，复算一致）**；`dead` 由「垂直压扁」改为 24 原型倒地绘制器（`dead_02` 宽比 min 0.833、面积比 min 0.354 / 中位 0.735，与报告一致；独立 3× 放大目检龙/海怪/人形/四足/树人尸体确为侧卧/摊地姿态）；六类水体均色与 ΔE76 **独立复算** min 8.5（deep_sea~ocean）、水陆 min 43.0（river~meadow）；`atlas.json` 与 main **同 2,907 帧名、0 个 rect 差异、0 个 meta 差异**（仅 hash 变），消费方零适配；`validate_assets.mjs` 13 组 **PASS 0/0**；`gen_assets.mjs --out` 重生成 **0 DIFF**（含 reports 幂等）；`cargo test -p wb_render --locked` **188 + 5 + 1 全绿**（`real_assets` 5/5：真 `AtlasMeta::validate()`、`atlas.ron==to_ron()`、`IconRegistry` 130/130）；`cargo test -p wb_app --locked` 74 lib + 1 集成 **全绿**；与 main（`785dd4d`/`e8ee520`/`01bda43`）试合 **exit 0 零冲突**；D46 合规（135 `art_icon_*` + 45 `art_icon16_*`，与 main `assets/ui/atlas_ui.json` 102 帧 **0 同名**，无裸 `icon_*`）；许可/原创/AI 声明完整（`SOURCES/CREDITS.csv` 已更新，2,907 帧 `ai_assisted:false`，无第三方、无嵌入素材）。

两处 P1 都是「度量口径」而非资产回归：
1. **色盲对比门只看「最佳单个主体色像素」**（`best = Math.max`，`validate_assets.mjs:928,931`）：独立按「主体像素中达到 3:1 的占比」复算，deutan 下 **37/180** 图标不足一半主体像素达标、18 个 <25%、最差 `art_icon_power_curse` 仅 1%（靠 1 个高光像素 16.25 过门）；normal 下 20/180 不足一半；且这一分布与 main A1x **完全相同（20/37/38）**——10 个图标的「亮色冗余点」只抬高了最优单像素最小值（deutan min 1.39→3.15），未改变主体可读性。报告 §5.1 用了「最佳对比度」措辞（诚实），但 §0/§7 与 README:15/45 的「180 帧全部 ≥3:1」「主体色…均 ≥3:1」属夸大。
2. **剪影唯一门只判「二值像素完全相同」**（`SIL-DUP`，`validate_assets.mjs:791`），无最小差异阈值：独立同画布 Hamming 最近邻——`dragon↔ice_dragon` **1 px**、`dwarf↔dwarf_iron` **1 px**、`gull↔hawk_storm` 2 px、`kraken↔sea_god` 2 px；≤2 px 共 8 个物种、≤8 px 31 个、≤16 px 61 个（/131）。故报告 §2.2「10 条龙只靠剪影即可区分」「content↔legacy 对应体全部可辨」不成立（其余 9 龙互相 ≥21 px；`red_dragon↔dragon` 21 px）。

---

## 1. 审校范围与方法（全部实测）

分支改动 30 文件 `+9384/−6097`：`assets/art/**` 20（atlas 4 PNG + atlas.json/ron/lock + manifest + README + licenses 2 + preview 6 + reports 2）、`tools/art/**` 9（`lib/corpses.mjs` NEW 2,082 行、`lib/roles.mjs` NEW 100 行、gen/validate 改、creatures/species_extra/tiles/icons/icons32_maps 改）、`docs/I6_ART_POLISH_R2_REPORT.md` 1。**零 Rust/Cargo 改动**（`git diff 9933317 099a732 -- crates Cargo.toml Cargo.lock` 空）。

| 项 | 实测命令/方式 | 结果 |
|---|---|---|
| 合并冲突 | `git merge-tree --write-tree --name-only main feat/i6-art-polish-r2`（`785dd4d`/`e8ee520`/`01bda43` 三次） | **exit 0 零冲突**；合并树相对 main 仅多分支文件 + 报告（`git diff --name-status main <tree>`） |
| 校验器 | `node tools/art/validate_assets.mjs`（临时 detached worktree，含 main+R2 合并树） | **PASS errors=0 warnings=0**，13 组，exit 0；重跑后 `reports/` 0 diff（幂等） |
| 可复现 | `node tools/art/gen_assets.mjs --out <tmp>` + `diff -rq --exclude=README.md --exclude=reports` | **0 DIFF**（26 生成文件逐字节一致，5.3 s）；`source_hash=sha256:2ac4b56f…` 与 manifest/atlas.ron 一致 |
| 集成测试 | `cargo test -p wb_render --locked`（`CARGO_TARGET_DIR=E:\rust\target-review-old2`，合并树） | lib **188 passed / 0 failed / 1 ignored**；`real_assets` **5/5**；doctest **1/1** |
| app 编译/测试 | `cargo test -p wb_app --locked`（合并树） | lib **74 passed**；`save_roundtrip` 1 passed；`screenshot_regression` 0 tests；exit 0（3m18s 含编译） |
| 独立像素度量（自写脚本，解码用仓库 `lib/png.mjs` 但度量自写） | 131 物种 idle 剪影两两 Hamming；尸体宽/面积比；六水均色 ΔE76；180 图标 CVD 对比「最优像素 vs 主体像素占比」；16px LOD | 见 §4；与 main A1x 同法对照 |
| 结构与 D46 | 解析 `atlas.json` 2,907 帧名 vs `git show main:assets/ui/atlas_ui.json`（102 帧）；比对 main 与 R2 的 rect/meta | 名称集合相同、rect 0 差异、meta 0 差异；`art_icon_` 135 / `art_icon16_` 45 / 其它前缀 0；与 `ui_icon_*`/其余 ui 帧 0 同名 |
| 许可/AI | 读 `licenses/SOURCES.csv`、`CREDITS.csv`、`manifest.license/ai_assisted/ai_direct_pixel_ratio`、帧级 `ai_assisted` | 原创程序化、无第三方、`ai_assisted:false`、`ai_direct_pixel_ratio:0`、2,907 帧 `ai_assisted:false` 0 例外 |
| 体积 | `git ls-tree -r -l` / `du -sb` | `assets/art/**` 6,395,961 B（main 6,360,404 B，**+35,557 B**）；7 页 PNG 199,333 B（main 181,694 B）；manifest `total_png_bytes` 262,834→280,027（含 previews） |
| 视觉目检 | Read 看 `preview_sheet.png`、`preview/scene_mock_640x360.png`、`preview/creatures_contact.png`；自拼 2× idle/dead_01/dead_02 条（10 物种）与 3× 剪影 XOR 对（16 对） | 见 §4.2/§4.5 |

只读说明：分支 worktree `game-worktrees/i6-art-polish-r2` 审校前后 `git status --short` 为空；临时 detached worktree 与生成目录在 `E:/新worldbox项目调查/tmp/`，用后已删；未改 game 仓/未合并/未提交。

---

## 2. 结论、评分与缺陷清单

**评分 8.4/10**（工程/可复现 9.2、D46/许可 9.0、硬规格门禁 9.0、门禁强度 6.5、报告口径准确度 6.5、观感改进 8.0）。结论：**有条件通过 — 可合并**（建议按 triage 顺序在 `feat/v0-app-three` 之前合入并重录截图；合入后 1 个文档修正提交处理 P1-1/P1-2 口径与门）。

| 级别 | 编号 | 问题（证据） | 处置 |
|---|---|---|---|
| **P1** | P1-1 | **CVD 对比门只取「最佳单像素主体色」**：`tools/art/validate_assets.mjs:927-931` 对图标全部非描边色求 `contrastRatio` 后取 `best=Math.max(...)`，仅 `best<3.0` 报错。独立复算（Viénot 1999，HUD `#0d2422`）：deutan 下主体像素达 3:1 的占比 <50% 的图标 **37/180**、<25% **18**、最差 `art_icon_power_curse` **0.01**（best 16.25，靠单个高光）、`art_icon16_power_curse` 0.02、`art_icon_biome_rocky_wasteland` 0.04、`art_icon_biome_deep_sea` 0.05、`art_icon_layer_loyalty` 0.05、`art_icon_power_harm` 0.05、`art_icon_power_doom_start` 0.05、`art_icon_biome_badlands` 0.07、`art_icon_biome_pine` 0.07、`art_icon_power_plague` 0.07；normal <50% 20 个（<25% 7）、protan 38 个（<25% 16）。**main A1x 同法对照：<50% 的图标数 20/37/38 完全相同**（main best 最小值 normal 1.48 / deutan 1.39 / protan 1.44）→ R2 只抬高「最优单像素」最小值 3.15/3.35/3.39，主体可读性未变。报告 §5.1 写「最佳对比度 … 全部 ≥3:1」自洽，但 §0 L10「全部 ≥ 3:1（最小 3.15）」、§7 表 L128「180 帧 normal/deutan/protan 全部 ≥3:1」、README:15「主体色对深色 HUD … 均 ≥3:1」、README:45「主体色 … 均 ≥3:1」**与像素级事实不符** | 合入前后续文档修正：门改为「主体像素占比 ≥X%（如 50% 或按面积加权中位）」或「代表色/主色」口径并同时保留 best；README/报告改口径并把 37 个图标记 V1.x 美术债；若短期不改门，至少在 README/报告显式写「best-of-palette 口径，不等于整体可读」 |
| **P1** | P1-2 | **剪影唯一门仅判完全相等，且多对物种实际不可分**：`validate_assets.mjs:782-794` `silSeen.has(sil)` 只比二值字符串完全相等。独立同画布对齐 Hamming 最近邻：`dragon↔ice_dragon` **1 px**（(29,38)，opaque 1288 vs 1287）、`dwarf↔dwarf_iron` **1 px**（(13,11)）、`gull↔hawk_storm` 2、`kraken↔sea_god` 2、`cleaner_wrasse↔salmon` 3、`earth_elemental↔stone_golem` 3、`eel↔moray` 3、`merfolk↔vampire` 4、`person↔skeleton` 4、`orc↔orc_grunt` 6、`skeleton_warrior↔skeleton` 6、`feral_vampire↔person` 7、`forest_mother↔treeman` 7、`blindfish↔shrimp` 8；**≤2 px 8 个物种、≤8 px 31、≤16 px 61（/131）**。3× XOR 目检：dragon/ice_dragon、dwarf/dwarf_iron 剪影几乎重合（`crownSpikes`/斧未破轮廓）。报告 §2.2 L51「10 条龙只靠剪影即可区分」（其余 9 龙互距 ≥21 px 成立，唯 `dragon↔ice_dragon` 1 px）、L58「content↔legacy 对应体全部可辨」**不成立** | 给 `SIL-DUP` 加最小差异门（如 Hamming ≥N 或 IoU ≤0.98、或按画布面积归一化）；至少把 `ice_dragon`（冰晶冠/脊刺出轮廓）、`dwarf_iron`（斧/盔出轮廓）、`sea_god`、`earth_elemental` 的差异画出轮廓；其余 ≤16 px 对记 V1.x 美术债并改报告措辞 |
| P2 | P2-1 | `SOURCES.csv` sha256 列 = `sha256hex(Buffer.from(sourceHash))`（`gen_assets.mjs:891`），实测 `6909ec75…` = sha256(`"sha256:2ac4b56f…"`)，非产物/文件哈希；沿用旧口径（artqa r1/r2 已记） | 记 V1 清理；改文档说明或改列口径 |
| P2 | P2-2 | `asset_version` 仍 `art-v0.2.0-a1x`，仅 `source_hash` 变（`real_assets.rs:476` 与 `feat/v0-app-three` `ART_VERSION` 均断言该串）；README:112/报告 §8.5 已披露 | 可接受（不破坏 v0-app-three）；V1 升版时三处同改 |
| P2 | P2-3 | 角色冗余门只覆盖 `ROLE_OF` 100/131 物种（31 未归类：`blue/ice/black_dragon`、`hydra`、`jiao`、`wyvern`、三树人、四魔像、`fire/air_elemental`、`bee/bee_swarm/glowmoth/locust`、`gull/swallow/heron`、`slime_green` 等）；归类可疑（`shark_great/kraken/sea_god/leviathan/water_elemental` 归 aquatic 且要求 `luminance≥0.27`；`mimic/hellhound` 归 enemy）；阈值由同一批帧手调拟合（`roles.mjs:11-43` + `validate_assets.mjs:865-875`），无过拟合余量记录 | 报告已写「100 个代表物种」；门属启发式，记 V1.x 时扩全量或改成不依赖人工标签的指标 |
| P2 | P2-4 | 角色标签文件 `lib/roles.mjs` 由生成器与校验器共用（自证），非独立真源；`validate_assets.mjs` 仍不在 cargo/CI 门禁（继承） | 继承项；CI 接入时一并 |
| P2 | P2-5 | `creatures.png` 1024×2048、7 页 vs 4 逻辑页、利用率 12.1–70.3% 沿旧（RGBA8 13.75 MiB ≤16 MiB low） | 继承项 |
| P2 | P2-6 | main 的 `wb_app` 不加载真实图集（绑定在未合入的 `feat/v0-app-three`，其 `assets.rs` 读 `atlas/atlas.json` + `ART_VERSION="art-v0.2.0-a1x"`、测试断言 2,907 帧/版串/`art_icon16_spawn_person` 等，R2 均不变）；本审校只验了 `wb_app` 测试不回归，真实图集加载测试仍在 `wb_render::real_assets` | 合入顺序：先 art-polish → 再 v0-app-three（其合并不覆盖 R2 资产，因 v0-app-three 树中 `assets/art` 与 main 相同）并重录截图 |
| P2 | P2-7 | `atlas.json`/`art.lock.json` 各 5,820 行行级 diff 但 rect/meta 0 变化（纯 hash 字段）；`data.source_hash` 变化对按版本号缓存的消费方不可见 | 无需动作；提示消费方以 `source_hash` 判别 |

---

## 3. D46 / 规范符合性

| 项 | 要求（D46） | 实测 | 判定 |
|---|---|---|---|
| 图标命名空间 | `assets/art` icons 仅世界/物种/物品，加 `art_` 前缀；`assets/ui/atlas_ui.*` 为 UI 唯一权威 | 帧名 2,907：`art_icon_` 135、`art_icon16_` 45、其它 `icon` 命名 0；带 `icon` 字样但非 `art_icon(16)?_` 的帧 **0**；与 `main:assets/ui/atlas_ui.json` 102 帧 **0 同名**；`real_assets.rs:260-274` 断言同义 | PASS |
| 图标类目 | `cat ∈ tool/spawn/brush/power/layer/panel/speed/nav/species/biome/resource/build/badge` | biome 26、brush 1、build 10、layer 16、nav 5、panel 6、power 50、resource 5、spawn 6、speed 4、tool 6；species/badge 0（报告 §8.2 已披露） | PASS（附注） |
| 字体 | `assets/fonts/` 唯一真源；art 位图字体 deprecated | manifest `fonts.status` 标 deprecated/reference-only；本次未改字体帧 | PASS |
| CVD 测试底色 | 与 `assets/ui/theme.ron` 令牌一致 | `roles.mjs:98-99` `HUD_DARK_RGB #0d2422`、`PAPER_RGB #efe0bd` 与 `main:assets/ui/theme.ron:10` `ink/paper` 一致 | PASS |
| UI 图标无覆盖 | 不得引入 `ui_icon_*` | 0 | PASS |

---

## 4. 独立复验数据

### 4.1 剪影 / 尸体 / 水体（与报告一致性）
- idle 剪影唯一（精确）：R2 131/131；main 同法 106/131、25 重复 ✔（与报告「原 106/131」一致）。**但见 P1-2 的近似重复分布**。
- 尸体 `dead_02` vs `idle_00`：宽比 min **0.833**、面积比 min **0.354**、中位 **0.735** ✔（报告同值；门限 0.80/0.33，余量 0.033/0.024 偏薄，记入 P2 余量讨论）。
- 六水均色（独立）：deep_sea 22,64,98；ocean 31,84,118；shallow_sea 133,202,233；reef 79,158,144；lake 44,112,144；river 58,133,143；两两 ΔE76 min **8.5**（deep_sea~ocean）；水 vs 草地/沙滩 min **43.0**（river~meadow）✔。
- 16px LOD：45 帧，不透明 min 46、主维 ≥10、描边 1.000（校验器报告值；单文件级复核未逐帧，与 `validate_assets` 一致）。

### 4.2 尸体与场景目检
`preview_sheet.png`、`scene_mock_640x360.png`、`creatures_contact.png` 实看：水面为干净大色块+波纹线（无椒盐点）、海岸浅水亮青/深海深蓝层次清楚；自拼 2× `idle/dead_01/dead_02` 条（dragon/ice_dragon/kraken/sea_god/person/skeleton/wolf/bear/treeman/forest_mother）：龙塌翼侧卧、海怪触手摊地（sea_god 金冠仍可辨）、人形仰卧、四足侧卧、树人连根倒伏——与「专属倒地姿态」一致；人形尸体明显小于站立（面积比 0.43–0.48，报告已披露）。

### 4.3 图标色盲对比（best 像素 vs 主体像素占比）
| 口径 | normal | deuteranopia | protanopia |
|---|---|---|---|
| best 像素 min（仓库门；报告值） | 3.35 | 3.15 | 3.39 |
| best 像素 min（main A1x） | 1.48 | 1.39 | 1.44 |
| 主体像素 ≥3:1 占比 <50% 的图标数（R2） | 20/180 | **37/180** | 38/180 |
| 同上（main A1x） | 20/180 | 37/180 | 38/180 |
| <25% 的图标数（R2） | 7 | 18 | 16 |
| 占比中位（R2） | 1.00 | 0.93 | 0.93 |

→ 见 P1-1。校验器门 `ICON-CVD` 的 `best` 与报告 §5.1「最佳对比度」一致；§0/§7 与 README 的「全部 ≥3:1 / 主体色均 ≥3:1」不成立。

### 4.4 体积 / 许可 / AI
- `assets/art/**` 6,395,961 B（29 文件；main 6,360,404 B）。7 页 PNG 199,333 B（main 181,694 B；creatures +19,156 B、terrain −1,470 B、icons +108 B、icons16 +3 B）。RGBA8 不变 13.75 MiB。合理。
- `licenses/SOURCES.csv` / `CREDITS.csv` 已追加 r2 说明（`ai_assisted=false`）；manifest `license` 文本「no third-party assets; no AI-generated pixels; no commercial-game assets referenced」，`ai_assisted:false`、`ai_direct_pixel_ratio:0`，帧级 2,907/2,907 `ai_assisted:false`。生成器零第三方 import（`node:fs/path/crypto/url/zlib` + 本地 lib），无 `Math.random`/`Date.now`/网络/子进程。无侵权风险。

---

## 5. 冲突面（与 main 及在飞资产分支）

| 组合 | `merge-tree` 结果 | 冲突文件 | 说明 |
|---|---|---|---|
| `main × art`（`785dd4d`/`e8ee520`/`01bda43`） | **exit 0** | 无 | 合并树相对 main 只加分支 30 文件 |
| `art × v0-10b-assets-bind`（`99c987f`） | exit 1 | `crates/wb_app/src/lib.rs`、`raster.rs`、`screens/mod.rs`、`ui/mod.rs` | **与 art 无关**：`main × v0-10b` 单独同样 4 文件冲突；`v0-10b` 的 `assets/art` 与 main 相同（0 差异），资产层零重叠 |
| `art × v0-T2-session-save` | exit 0 | 无 | — |
| `art × v0-app-three`（`738d719`） | exit 0 | 无 | `main × v0-app-three` 也 exit 0；先合 art 后合 v0-app-three，`assets/art` 取 R2（v0-app-three 自身不改 art）；需重录截图 |

---

## 6. 合并前必改项 / 合并顺序

1. （必须、可随合并）**P1-1**：改 README:15/45 与报告 §0/§7 措辞为「best-of-palette」口径；把 `ICON-CVD` 门改为主体像素占比/代表色（或新增门）并列出 37 个不达标图标进 V1.x 债务。
2. （必须、可随合并）**P1-2**：给 `SIL-DUP` 加最小差异阈值并把 `dragon/ice_dragon`、`dwarf/dwarf_iron`（及 `kraken/sea_god`、`earth_elemental/stone_golem`）画出轮廓差异；更正报告 §2.2 L51/L58。
3. 合并顺序（triage 已定）：`feat/i6-art-polish-r2` → 再 `feat/v0-app-three`（重录 `01..10`）→ 不阻塞 V0 其他合入。
4. 合入后复跑：`node tools/art/validate_assets.mjs`、`cargo test -p wb_render --locked`（`real_assets` 5/5），确认 main 合入树一致（本审校已在 `01bda43+art` 合并树验过 validate PASS）。

## 7. 证据路径
- 分支报告：`feat/i6-art-polish-r2:docs/I6_ART_POLISH_R2_REPORT.md`；`assets/art/README.md`；`assets/art/reports/validation_report.md`；`assets/art/manifest.json`（`quality_r2`）。
- 代码位置：`tools/art/validate_assets.mjs:782-794`（SIL-DUP）、`:865-875`（ROLE 门）、`:909-932`（ICON-CVD best）、`:945-990`（LOD16/水体）；`tools/art/lib/roles.mjs:11-43,58-100`；`tools/art/lib/species_extra.mjs:607-613`（ice_dragon）、`:663`（sea_god）、`:690-694`（earth_elemental）；`tools/art/gen_assets.mjs:888-891`（SOURCES）。
- 测试：`crates/wb_render/tests/real_assets.rs:260-353`（D46/注册表/尺寸）、`:476`（版本串）。
- 对照：`synthesis/qa/artqa-v0-r2-2026-12-21.md`（独立 7.6 观感/零冲突/13 组 0/0）、`synthesis/qa/impl-review-i6-real-assets-a1-extra.md`、`synthesis/ops/branch-triage-2026-12-21.md:24`。
- 审校时 main：起 `785dd4d`、终 `d259265`；分支 `099a732`。收尾时 main `c36aebb` 已由另一进程合入本分支（内容同 `099a732`，分支 ref 已删）。
