# artqa-pipeline — 美术生成 / 质检 / 图集打包 最小原型

> 目的：把蓝图 25 章（§6 工具链、§8 量产管线、§10 验收）与 `ART_CONTENT_PIPELINE_PLAN.md` §6、`ext-research-ai-pixel-art-2d-presentation.md`（AP-13…AP-18 / 表 5-1～5-3）中的 `tools/artgen`、`tools/artqa`、`pack_atlas` 概念做成**可运行的最小原型**，验证自动化检查、图集打包、元数据与 CI 门禁的可行性与性能。
>
> 状态口径：全部数字为 `[原型实测·开发机]`（i7-12700H / 20T / 15.8 GiB / Win11 10.0.26100 / Node v24.11.1，单进程 V8，测试期间机器有背景负载）且 `[原型未迁移]`（未进入 `game/` Rust 实现）；**不得当作生产验收通过**。

## 0. 一句话结论

- **零 npm 依赖**（纯 JS ESM + Node 内置 `node:zlib`/`node:crypto`）实现了 `artgen`（确定性程序化占位生成 + 幂等 job + lint/预算门）→ `artqa`（Q1–Q17 硬/警分级，17 个坏夹具全部检出）→ `pack_atlas`（skyline/shelf、多页 POT、`atlas.json`/`atlas.ron`/`art.lock.json`、像素级 roundtrip、预算校验）→ CI 门禁演示。
- **4,060 帧（25 章 §9.1 物种帧规模）**：生成 68.9 ms、PNG 编码 190.2 ms、artqa 107.4 ms、skyline 打包 87.0 ms（3 次中位）；**打包进 1 页 2048²（利用率 47.5%，16 MiB）**，或 3 页 1024²（均值 63.3% / 峰值 87.9%，12 MiB ≤ low 16 MiB）；4096² 单页利用率仅 11.9%（64 MiB）——支持 25 章「high 不用 4096²」的倾向。
- 端到端 4,060 帧（gen + PNG + artqa + pack + roundtrip validate）**中位 471 ms**；300 帧文件级 CI（写盘 + 读盘检查）**中位 446.6 ms**；`make art-check <30 s` 的目标在检查/打包侧余量极大。
- 发现并记录若干门禁口径缺口（§7）：Q7 小瓦片接缝比噪声、Q11 漂移阈值、Q14 跨动画重复帧、Q15 `w` 方向、Q17 仅 manifest↔文件而非注册表三向覆盖等。

## 1. 目录结构

```text
prototype/artqa-pipeline/
├─ tools/
│  ├─ lib/
│  │  ├─ palette.mjs      # P01–P64（10 §7.4，P60=#ff3b30）+ 命名 ramp（全部 ∈ P01–P64）
│  │  ├─ prng.mjs         # splitmix32 + sfc32、SHA-256、deriveSeed、canonicalJson
│  │  ├─ color.mjs        # sRGB→CIELAB(D65)、CIE76 ΔE、Rec.709 luma
│  │  ├─ png.mjs          # 自写最小 PNG 编解码（IHDR/IDAT/IEND + CRC32；deflate 或纯 JS stored 块）
│  │  ├─ artgen.mjs       # 确定性生成：16×16 瓦片 / 32×32 生物 / 32×32 图标；lint；spec_hash
│  │  ├─ artqa.mjs        # Q1–Q17 检查器（硬/警分级 + 指标 + 报告）
│  │  ├─ packer.mjs       # skyline/shelf 打包、多页、atlas 校验、roundtrip、RON、lock
│  │  ├─ loader.mjs       # jobs.json → 解码帧（CLI/bench/tests 共用）
│  │  └─ fsutil.mjs       # 路径/JSON/参数/主机信息/递归删除（手动递归，绕开 Win E: 上 rmSync 静默失效）
│  ├─ artgen/cli.mjs      # artgen run|lint
│  ├─ artqa/cli.mjs       # artqa check --jobs --report
│  ├─ pack_atlas/cli.mjs  # pack_atlas pack --jobs --out
│  ├─ make_bad_fixtures.mjs  # 17 个坏夹具生成（out/bad/）
│  ├─ ci_demo.mjs         # 6 道门禁演示（含「坏帧=失败」「漏图=失败」）
│  ├─ bench.mjs           # 性能基准（sample / N=300 / N=4060）
│  └─ median.mjs          # 3 次运行取中位 → results/median.{txt,json}
├─ jobs/sample-jobs.json  # 3 个 ArtGenJobSpec 风格任务（tiles 32 / creatures 192 / icons 8）
├─ tests/                 # node --test：53 个测试（6 文件）
├─ out/                   # 小样本产物：raw/（232 PNG）、jobs.json、report.json、atlas/、bad/、ci_demo.json
└─ results/               # run1..3.txt / run1..3.json / median.txt / median.json
```

## 2. 快速开始（Node v24，零 npm 依赖）

```sh
cd prototype/artqa-pipeline

# 0) 测试（53 个，约 9–12 s）
node --test tests/*.test.mjs

# 1) artgen：lint → 确定性生成（幂等；重复运行复用 raw/）
node tools/artgen/cli.mjs lint --spec jobs/sample-jobs.json
node tools/artgen/cli.mjs run  --spec jobs/sample-jobs.json --out out

# 2) artqa：CI 硬门（clean=0；有 error 退出 1；用法/IO 错 2）
node tools/artqa/cli.mjs check --jobs out/jobs.json --report out/report.json

# 3) pack_atlas：skyline/shelf 打包 + 元数据 + 预算/roundtrip 校验
node tools/pack_atlas/cli.mjs pack --jobs out/jobs.json --out out/atlas --page 2048 --algo skyline

# 4) 一键 CI 演示（6 道门禁：clean 通过、坏帧/漏图/超预算/lint 均按预期失败）
node tools/ci_demo.mjs

# 5) 性能基准（3 次 + 中位）
node tools/bench.mjs --label run1 --json results/run1.json > results/run1.txt
node tools/bench.mjs --label run2 --json results/run2.json > results/run2.txt
node tools/bench.mjs --label run3 --json results/run3.json > results/run3.txt
node tools/median.mjs
```

退出码约定：`0` 通过；`1` 硬错误/被拒绝；`2` 用法或 IO 错误。失败输出格式 `ARTQA Qxx <asset> <expected> <actual>`（与 25 章 §10.3 一致）。

## 3. `artgen`（程序化生成器 demo）

- **确定性**：`spec_hash = sha256(canonicalJson(job))`；帧像素由 `deriveSeed(seed, ...)` 驱动（splitmix32 + sfc32），同 spec 重复运行 **PNG 字节一致**；内容哈希 `content_hash = sha256(sorted "<name>:<sha256(rgba)>")`，3 次运行一致（`sample` / `n300` / `n4060` 均 `true`）。
- **生成内容**（`jobs/sample-jobs.json`，共 232 帧）：
  - `tiles/terrain`：16×16，8 地形（grass/dirt/water/sand/stone/forest/snow/lava）×4 变体 = 32 帧；周期噪声 + 3×3 周期模糊 + 1px 边缘归底（保证对边同色）；每瓦片 3–4 色（≤8）。
  - `creatures/placeholders`：32×32，4 生物（slime/goblin/wolf/bird）×4 方向（e/n/s/w）×3 动画（idle/walk/attack）×4 帧 = 192 帧；1px `P02 #2a1a12` 外描边、二值 alpha、左上光 3 阶明暗、脚线固定 y=30、锚点 `(16,30)`；`w` 帧为 `e` 帧水平翻转并在 manifest 声明 `flip_of`（见 §7 与 25 章差异）。
  - `icons/basic`：32×32，8 图标（sword/shield/heart/tree/droplet/flame/mountain/star）；四边 2px 透明、1px 描边、≤16 色、剪影唯一。
- **幂等 job / raw 只增不改**：`out/raw/<job_id>/` 写 `*.png` + `manifest.json` + `job.lock.json`（`spec_hash`、`content_hash`、逐文件 sha256）；重复运行 `reused=true` 不重写；spec 变化时写到 `raw/<job_id>__<spec_hash8>/`（新 take），旧目录保持不动。
- **catalog lint + 预算门（check_cost 模拟）**：拦截 prompt/negative 中的 `pixel art`、`transparent`、显式尺寸（`32x32`）、`bypass_prompt_expansion`、商业游戏名（WorldBox/Stardew/Sea of Stars/…）；`estimated_cost_usd = count × $0.01`，超 `budget_usd` 拒绝；被拒任务写 `out/rejected/<id>.json` 且不写 `raw/`。`refs` 允许为空仅因本原型是离线程序化后端（蓝图 AP-15 要求引用 `style_lock`，生产须非空）。
- **PNG 编码**：自写容器（签名 + IHDR + IDAT + IEND + CRC32）；zlib 流两种模式：`deflate`（Node 内置 `node:zlib` deflate L9，默认）与 `stored`（纯 JS stored block + Adler-32，不依赖 zlib 编码）；解码器校验每块 CRC32。**用 Python Pillow 13.0.0 交叉验证**：`atlas.png`、瓦片/生物/图标 PNG 均可读，atlas 裁剪与源帧逐像素一致。

## 4. `artqa`（检查器；Q1–Q17 硬/警分级）

报告结构 `{ok, summary, errors[], warnings[], files[], jobs[]}`；每条 issue 含 `{code, rule, level, job, file, name, expected, actual, message, text}`；`files[]` 含每帧 `metrics`（色数、不透明率、alpha 异常、孤立率、接缝比、luma、脚线 y、描边比、paletteShared、foreignPixelRatio、footDrift、loopPop、frame/silhouette/palette 哈希）。

| 检查 | 规则码 | 指标/算法 | 阈值与级别 | 25 章对应 |
|---|---|---|---|---|
| 尺寸/网格 | `Q1-size` | PNG 实际尺寸 == manifest 画布；缓冲长度 | 不等 → 硬 | Q1 |
| 色数/调色板闭合 | `Q2-colors` / `Q2-palette` / `Q2-kind-colors` | 不透明像素去重色；∈P01–P64 | >64 或盘外色 → 硬；>24 或超 per-kind（tile 8 / creature 16 / icon 16）→ 警 | Q2 / M-01 |
| 透明 | `Q3-alpha` / `Q3-rgb` / `Q3-edge` | alpha∈{0,255}；透明 RGB=0 或 P02；四边透明（角色 1px / 图标 2px） | 违例 → 硬 | Q3 |
| 去背 | `Q4-coverage` | 不透明覆盖率（仅 creature/icon） | >0.92 → 硬 | Q4 |
| 描边 | `Q5-outline` | 外轮廓像素为 P02 的比例（外扩描边环 → 1.0） | <0.9 → 警（`--tier-outline` 时 T0 → 硬） | Q5 |
| 孤立噪声 | `Q6-isolated` | 3×3 无同色的不透明像素占比 | >5% → 警 | Q6 |
| 接缝 | `Q7-seam` | `mean|ΔRGB|(对边) / mean|ΔRGB|(内部相邻)`（仅瓦片） | >1.5 → 硬 | Q7 |
| 亮度 | `Q8-luma` | 均值 luma vs manifest `luma_table` | 偏差 >20 → 警（可选） | Q8 |
| 家族一致 | `Q9-family` | 瓦片变体 vs 变体 0 尺寸/平均色 | 尺寸不等 → 硬；平均色差 >40 → 警 | Q9 |
| 空帧/单帧 | `Q10-empty` / `Q10-single` | 全透明帧；动画帧数 ≥2 | 违例 → 硬 | Q10 |
| 帧间调色板漂移 | `Q11-drift` | 每帧色集合相对动画帧 0（ΔE76 ≤5 容差）：`paletteShared` 与 `foreignPixelRatio` | shared <0.75 或 foreignPx >0.15 → 硬 | Q11 |
| 脚线/锚点 | `Q12-footline` / `Q16-anchor` | 同动画脚底最低 y 极差；锚点同动画恒定、在画布内、不低于内容顶 | 极差 >1px / 锚点违例 → 硬 | Q12 / Q16 |
| 循环 | `Q13-loop` | `diff(末,首) / mean(diff(相邻))`（仅 `loop=true`） | >1.5 → 警 | Q13 |
| 唯一性 | `Q14-duplicate` / `Q14-silhouette` | 同 job 内 RGBA 哈希重复；图标二值轮廓哈希重复 | 重复 → 硬 | Q14 |
| 命名/方向/事件 | `Q15-naming` / `Q15-dir` / `Q15-event` | 命名正则、anim 白名单、dir∈{e,n,s}（`w` 需 `flip_of` 且像素 == hflip(e)；`--no-w` 严格报错）、attack 恰 1 个 `hit`、walk 2 个 `footstep` | 违例 → 硬 | Q15 / ART-T13/T16 |
| manifest↔文件 | `Q17-missing` / `Q17-extra` / `Q17-count` | 漏图、多图、manifest/anim/job 帧数不符 | 违例 → 硬 | ART-T05/T18 |

**故意坏夹具（`out/bad/`，17 个；`node tools/make_bad_fixtures.mjs` 生成）**：`alpha_partial`（半透明像素）、`colors_65`（65 色+盘外色）、`wrong_size`（32×16）、`missing_frame`（漏图）、`extra_frame`（多图）、`palette_drift`（整帧换水色 ramp）、`seam_bad`（左右硬切接缝）、`footline_jump`（上移 3px）、`loop_pop`（末帧右移 4px，仅警）、`duplicate_frame`、`w_without_flip`、`coverage_unkeyed`（整帧不透明）、`outline_wrong`（描边改 P17，仅警）、`event_missing_hit`、`anim_short`（3/4 帧）、`anchor_out`（锚点越界）、`transparent_rgb`（透明像素 RGB=#ff00ff）。全部被检出（`out/bad/expected.json` ↔ `out/bad/report.json`），测试逐例断言。

## 5. `pack_atlas`（打包/元数据/校验）

- **算法**：`skyline`（bottom-left，按 group → 高 → 宽 → 名排序，确定性）与 `shelf`；`gutter=2`、`border=2`（可配）、POT 页、**禁旋转/禁裁剪**（`rotated:false`、`trimmed:false`、`spriteSourceSize` 偏移 0）；同组优先同页；多页上限可配（`--max-pages`）；页面 `atlas.png`（单页）或 `atlas_0.png…`（多页）。
- **元数据**：`atlas.json` 每帧含 `name, page, group, anim, dir, index, frame{x,y,w,h}, rotated, trimmed, spriteSourceSize, sourceSize, duration, loop, anchor, events, flip_of, tier, hashes{frameHash, silhouetteHash, paletteHash}`；同时输出对齐 25 章 §2.3 的 `atlas.ron`（`Atlas(...)`/`Frame(...)` 文本镜像，非 RON 解析器产物）、`art.lock.json`（每帧名→`w,h,rect,anchor,duration_ms,events,palette/silhouette/frame_hash,ai_assisted`）与 `atlas_report.json`。
- **校验**（`validateAtlas`）：无重叠/无越界/gutter≥2（x 扫描线，O(n log n) 级）；帧名唯一；`rotated/trimmed=false`；anchor 在源画布内；字段齐全；**逐帧 roundtrip**（解码 atlas PNG → 裁剪 → 与源帧逐字节比较）；**预算**：`pages×w×h×4 + normals + fonts ≤ low 16 / medium 64 / high 128 MiB`；单页 PNG ≤4 MiB；利用率 <75% 仅警（小样本）。
- **样本**：232 帧 → 1 页 2048²，利用率 5.1%，`atlas.png` 30.4 KiB，lock 232 项，roundtrip 全部一致。
- **预算演示**：`--page 4096 --tier low` → 64 MiB > 16 MiB → `ATLAS-BUDGET`，退出码 1（测试覆盖 64/128 MiB 精确边界与 +1 字节越界）。

## 6. 性能基准（3 次中位；`results/median.txt`；`[原型实测·开发机]` `[原型未迁移]`）

环境：`12th Gen Intel(R) Core(TM) i7-12700H`（20 逻辑核）/ 15.8 GiB / Windows 11 10.0.26100 / Node v24.11.1（V8 13.6，单进程；测试期间有背景负载，run1 偏慢，取 3 次中位）。PNG 编码含 `node:zlib` deflate L9。

| 阶段 | 样本 232 帧 | N=300 合成 | N=4060 合成（T0 40×34@32×32 + T1 80×18@16×12 + T2 180×7@16×16） |
|---|---:|---:|---:|
| 生成 | 38.6 ms | 12.1 ms | 68.9 ms（1.99 M px） |
| PNG 编码（全帧） | 40.4 ms（50.5 KiB） | 23.2 ms（50.6 KiB） | 190.2 ms（0.64 MiB） |
| 写盘（文件级） | 197.7 ms | 211.6 ms | 未写盘（in-memory） |
| artqa 检查 | 170.4 ms（文件级，含解码） | 138.0 ms（文件级） | 107.4 ms（in-memory，0 error / 0 warn） |
| 打包 skyline | 23.7 ms @2048 | 9.9 ms @2048 | **87.0 ms @2048**；81.8 ms @1024；86.9 ms @4096 |
| 打包 shelf | — | 10.8 ms @2048 | 86.2 ms @1024；84.7 ms @2048；86.1 ms @4096 |
| roundtrip validate | 3.3 ms | 1.9 ms | 28.6 ms @2048；24.6 ms @1024；18.9 ms @4096 |
| 端到端合计 | — | 446.6 ms（文件级 CI） | **471.0 ms**（gen+png+check+pack@2048+validate） |
| RSS（阶段后） | — | — | 278.6 MiB |

**4,060 帧打包结果（与 25 章 §9.1/§9.3 对照）**：

| 页规格 | 页数 | 利用率 max / mean | 纹理内存 | 档位预算 | 单页 atlas PNG 合计 |
|---|---:|---|---:|---|---:|
| 1024² | **3** | 87.9% / 63.3% | 12 MiB | low 16 MiB ✓ | 0.11 MiB |
| 2048² | **1** | 47.5% / 47.5% | 16 MiB | high 128 MiB ✓ | 0.11 MiB |
| 4096² | 1 | 11.9% / 11.9% | 64 MiB | high 128 MiB ✓ | 0.15 MiB |

- 帧面积 1.99 M px；含 2px gutter 的 cell 面积 2.34 M px（2048² 单页理论利用率上限 56%，实测 47.5% = cell 面积 85%）。
- **25 章「≈2.6 M px ≈1.5–2.5 页 2048²」对本合成 4,060 帧偏保守**：实际 1 页 2048² 即可（47.5%）；若按 ≥75% 利用率目标，1024²×3（均值 63.3%、峰值 87.9%）或与基线资产（7,600–9,600 帧）合并填满 2048² 更合理；4096² 单页利用率仅 11.9%，进一步支持 25 章「high 用 3×2048² 而不用 4096²」的倾向（Q-25-01）。
- 本工作负载帧尺寸规整（每组同尺寸、按高降序），skyline 与 shelf 得到相同页数/利用率；skyline 在 1024² 略快（81.8 vs 86.2 ms），2048² 两者相当。混合尺寸时（样本/真实内容）需再比较。
- 内容哈希 3 次运行一致：`n4060 = sha256:3c01c471595b470d577dd714867b1a657395be0874f9b4705635f03e7366c2c7`。

## 7. 发现 / 对 25 章与 I5/R4 的建议

1. **Q7 接缝比在小瓦片上有统计噪声**：16×16 瓦片只有 32 对边界样本，周期噪声下 4/32 瓦片接缝比达 1.20–1.48（紧贴 1.5 硬阈值，见开发过程）。原型改为「外圈 1px 归底 + 周期噪声 + 周期模糊」后接缝比恒为 0。建议 25 章补口径：接缝比计算前要求外圈 ≥1px 同色环，或在 2×2 平铺图（32×32）上统计，或对 16×16 瓦片放宽/加样本量，避免手绘瓦片误报。
2. **Q11 调色板漂移阈值应按像素加权**：眨眼帧合法丢掉 ink 色会让集合 Jaccard 降到 0.83；建议采用 `paletteShared ≥0.75 且 foreignPixelRatio ≤0.15`（原型实现），而非集合 Jaccard ≥0.9。
3. **Q14 重复帧范围需限定**：跨动画（idle 帧 0 vs walk 帧 0）在占位/小物种上容易像素相同；建议把「精确重复帧」检查限定在同 `(group, anim, dir)` 或同 job 的显式白名单外，并明确与 Aseprite `--merge-duplicates` 的关系。
4. **`w` 方向**：25 章 §2.3/ART-T16 规定不落盘 `w`（运行时翻转），本任务书要求生成 4 方向。原型以「`flip_of` 声明 + 像素 == hflip(e)」支持 4 方向且默认零告警；`--no-w`/`--strict` 可切到 25 章严格模式（48 个 `w` 帧报错）。建议生产 CI 用 `--no-w`，`flip_of` 仅作原型/历史兼容字段。
5. **Q17 覆盖范围**：原型只做 manifest↔文件（漏图/多图/帧数）；25 章 ART-T18 的「注册表↔species_art/biome_art/icon_registry↔图集帧名」三向覆盖需真实 RON 解析器，尚未覆盖。
6. **Q6 孤立噪声 5% 对 16×12 小精灵偏紧**：小椭圆 + 渐变明暗容易 6–7% 孤立像素；建议按尺寸分档阈值或要求 2px 以上色带（原型合成帧用行/列色带后为 0%）。
7. **`artgen` 侧可迁移的最小门禁**：`spec_hash` 幂等 + raw 追加式 take 目录 + `rejected/` 记录 + prompt 禁词/预算门，均为 25 章 §6.5/§8.6 的直接可实现项；真实后端还需 `check_cost` API、`task_id` 落盘轮询、`style_lock` refs 非空校验与 `ArtAssetRecord` 生成。
8. **Node 工具链注意**：Windows 上 `fs.rmSync({recursive:true})` 在本机 E: 盘静默失效（返回成功但文件仍在）；`fsutil.rmrf` 改为手动 unlink/rmdir。若后续 `tools/index.mjs` 等 Node 工具做清理需注意。
9. **性能结论**：4,060 帧全链路（生成→PNG→检查→打包→roundtrip 校验）中位 471 ms；文件级 300 帧 CI 447 ms（其中写 300 个小文件 212 ms 为主）；`make art-check <30 s` 的检查/打包部分余量 >50×。真实成本将来自 Aseprite 导出、真实内容 RON 校验与截图回归，而非 artqa/pack_atlas。
10. **PNG/元数据**：自写 PNG 编码器 + `node:zlib` 产物可被 Pillow 13.0.0 读取；2048² 图集 PNG 仅 0.11–0.03 MiB（远低于 4 MB/页上限）；`atlas.ron` 为文本镜像（未做 RON 解析对拍）；`art.lock.json` 哈希口径与 25 章 §7.9 对齐。

## 8. 测试（`node --test tests/*.test.mjs`，53 个全部通过）

- `tests/png.test.mjs`（6）：deflate/stored roundtrip、确定性、CRC 损坏拒绝、坏签名、crc32 已知向量、zlib stored 可被 inflate。
- `tests/artgen.test.mjs`（8）：PRNG 确定性、调色板 64 唯一/P60 修复/ramp 闭合、generateJob 确定性、换 seed 像素变化、瓦片 8×4 唯一、lint 禁词/预算、CLI 幂等 + raw 追加 take、CLI lint 退出码。
- `tests/artqa.test.mjs`（24）：clean 样本 0 error/0 warn + 阈值范围；17 个坏夹具逐例断言规则与硬/警级别；严格 `--no-w`；in-memory missing/extra；CLI 退出码 0/1/2；漏图单例。
- `tests/pack_atlas.test.mjs`（11）：232 帧打包校验、逐帧像素 roundtrip、确定性、元数据字段与 RON、多页 128²、skyline/shelf、布局违例（重叠/gutter/越界）、预算 16/64/128 MiB 边界、元数据违例、art.lock 哈希、CLI 退出码 0/1/2。
- `tests/cli.test.mjs`（4）：端到端 clean CI、坏帧门禁、漏图门禁、lint/预算拒绝。

## 9. 局限与 `[待验证]`

- 所有帧均为**几何占位图形**（非真实像素美术），压缩率/利用率/色数分布与真实资产不同；4,060 帧结论需在真实 content drop（含 T0 16×24 人物、变体、trim、法线）上复测。
- 未接入 Aseprite 导出 JSON（json-hash / slice pivot / tags）、`aseprite-loader`、`art_manifest.json`（`ArtAssetRecord` / `human_edit_ratio` / AI 登记比例）、`species_art.ron` 等注册表解析、`icon_check` 五道门/对比度/色盲、截图回归（ART-T10/T26）。
- ΔE 使用 CIE76（非 CIEDE2000）；`atlas.ron` 仅文本镜像；PNG 仅支持 RGBA8/非隔行/filter 0（自产自解），未覆盖索引色 PNG 与 oxipng 再压。
- 性能数字为 Node 单进程开发机实测，含背景负载波动（run1 偏慢 2×）；生产 Rust `pack_atlas`/`artqa` 预期更快，需在 `wb_render`/`wb_headless` 中迁移后复测（`[原型未迁移]`）。
- `artgen` 的预算/后端为模拟（无真实 API、无 `check_cost` 网络调用、无 `style_lock` refs 强制）。
