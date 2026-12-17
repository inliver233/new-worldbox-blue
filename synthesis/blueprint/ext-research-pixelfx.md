# 扩展来源调研：patch-gg/pixelfx —— 代码驱动的像素特效库（对照 Sprite Fusion / Hollow Crown / Rust 2D、粒子与后处理生态）

> **元信息**：调研日期 2026-12-17。仓库 `https://github.com/patch-gg/pixelfx`，本地 clone `repos/ext-pixelfx/`（`--depth 1`；commit `5294518ce7c72e48b6100a744596e0acf57f2826`，2026-11-12，v0.3.1）。实验与日志：`prototype/pixelfx-demo/`。只读对照：`synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/CONFLICT_ADJUDICATION.md`（D-03、D-10）、`ext-research-rendering-animation.md`（下称 X-RA）、`art-baseline-research.md`（ART-B）、`ext-research-art-tools-assets.md`（X-AT）、`themes/19-rendering-ui-god-tools.md`、`prototype-results.md`。
>
> **证据规则**：源码锚点写法 `repos/ext-pixelfx/<路径>:<行号>`（已逐条回读）；外部事实给 URL + 抓取日期；推断标 `[推断]`、归纳标 `[归纳]`、未验证标 `[待验证]`。

---

## 0. 一页结论（先看这里）

1. **它是什么（纠正点名时的猜测）**：pixelfx **不是**像素字体库，也不是像素 GUI 框架。它是 Patch（patch.gg）于 2026-10-30 创建、11-12 停在 v0.3.1 的 **代码驱动像素美术特效 / 动画库**：244 个特效（21 类：火焰、爆炸、水、冰、闪电、科幻、近战、受击、弹道、生成/死亡、奥术、神圣、暗影、状态、自然、天气、UI、拾取、转场、小生物、连招），每个特效是一个无图片、零运行时依赖的 ESM 文件，向「颜色 + 光」两块 CPU 像素缓冲绘制；另带 1 套角色表演数据（`act`，73 个特效含角色或连招）、1 套 Aseprite 风格精灵表导出工具、1 个静态画廊和 1 个 Claude Code 技能（`skills/pixelfx/SKILL.md`）（`repos/ext-pixelfx/README.md:7-26,200-215`；`repos/ext-pixelfx/docs/CATALOG.md:3-5`）。它自带的 `font.js` 只是 3×5 / 5×7 两套手写 ASCII 位图字（`repos/ext-pixelfx/src/core/font.js:1-2,59-62`），仅服务十来个特效内文字（伤害数字、LEVEL UP），**不是文本引擎**。
2. **可运行性（实测）**：clone 成功；Node 24.11.1 下 `node tools/check.mjs` 全量自检 **244 pass / 0 fail / 4 warn**，耗时 **3 分 57.7 秒**（4 个 warning 均为慢帧 4.4–5.3 ms：`explosions/nuke`、`ice/frost-breath`、`weather/falling-leaves`、`weather/snow`，`prototype/pixelfx-demo/check-all.log`）；`render.mjs`（contact sheet + `--sheet`）、`act.mjs`（12 fps 动作条与 act 精灵表）、`sheets.mjs fire`、`compare.mjs`、`list.mjs`、`--opts` 调色板替换全部成功。本机 PATH 无 `ffmpeg`，故 `--gif/--mp4` 未验证（工具对缺失 ffmpeg 返回 false，不报错，`tools/lib/fxlib.mjs:246-262`）。未安装 `esbuild`，`build-gallery.mjs` 未跑。另做了 Rust 1.100.1 对拍实验：按 `fx.js` 复写 `composite()` 与 4×4 Bayer 阈值，输出与 JS 完全一致（`[255,102,51,255]` / `1010`，`prototype/pixelfx-demo/port_check.rs`、`port_check.out`）。
3. **核心工程资产（值得抄的 5 件事）**：① **两缓冲帧契约** `{ w, h, ox, oy, color, light }`：`color` 是不透明/抖动/真 alpha 的像素，`light` 是加色光，两者在 `composite()` 一次合成（`src/core/fx.js:12-14,100-130`）；② **纯函数特效 vs 模拟特效** 两分类：纯特效 `draw(p,t,o)` 是时间闭式函数可任意 scrub/循环/烘焙，模拟特效 `create(o)` 以 120 Hz 子步进保证帧率无关（`src/core/fx.js:63-69`；`docs/AUTHORING.md:13-45`）；③ **确定性随机/无缝循环数学**：`hash(...ns)`/`rand(...ns)` 无状态像素级随机、mulberry32 `Rng`、`loopNoise`/`tileNoise`/`tileFbm`、按整周期滚动的烘焙噪声场（`src/core/math.js:53-152`；`src/fx/weather/_lib.js:183-236`）；④ **`act` 动作编排数据契约**：前摇/爆发/命中停顿/震屏/目标弹簧反应全部是数据，可由游戏自有角色读取（`src/core/act.js:208-466`）；⑤ **`tools/check.mjs` 式内容门禁**：把「越界、末帧不空、循环接缝、调色板孔洞、非确定性、act 键序/手部瞬移、慢帧」做成可 CI 执行的静态+动态检查（`tools/check.mjs:1-6,83-216`）。
4. **集成结论**：**不引入任何 Rust 依赖**（它只有 JS，无 Rust 绑定、无 npm 正式包、无 release/tag、v0.3.x API 未稳定）。建议把它当三类来源：**(a) MIT 配方与公式库**（火舌、火团冷却、烟三盘、地面椭圆环、水波坡度着光、中点位移闪电、CRT 转场等），按需用 WGSL 或 Rust CPU 重写；**(b) 小画布 one-shot 的烘焙素材源**（导出 PNG+Aseprite JSON，但须注意发光烘焙进 alpha 只适合暗底，且全量原始 RGBA 达 2.94 GB，必须按预算筛选）；**(c) 工作流与门禁范本**（contact sheet、12 fps 动作条、check 规则、`actTiming` 字段、调色板 `palette` 换色）。**全屏天气（雨/雪/雾/极光）与大型神力（核爆、大爆炸、陨石召唤）绝不能整段烘焙成精灵表**：320×180×360 帧的循环单张解码后 79 MB，核爆 400×320×271 帧 132 MB，直接击穿我们 64/128 MiB 纹理预算，应走低分辨率 RT 上的 WGSL 程序化 pass。建议采纳 PF-01…PF-24（§5.2），落点为蓝图 10 / 19 / 25 章，测试落点 14 章，预算落点 13 章。
5. **风险与边界**：JS CPU 逐像素在 320×180 全屏效果上实测 2–4 ms/帧（中位数），核爆 5.05 ms 中位 / 15.6 ms P95；它是**侧视 2D**（y 向下、重力 950 px/s²、地面线 y=0）且角色是 24×38 的 3D 球体 z-buffer 骨架（`src/core/rig.js:1-10,37-40`），与我们的俯视 3/4 视角、16 px/格、10 Hz 固定 tick 不同，不能照搬坐标系和骨架；`check.mjs` 的 4 个 slow 告警**不会让 CI 失败**（warn 与 fail 分级），且文档写「<2 ms」而检查器阈值是 4 ms（`docs/AUTHORING.md:196` vs `tools/check.mjs:174,205`）——引用时以实测为准。许可 MIT 兼容，但须保留 Patch + Hugo Duprez + Hollow Crown 三方版权声明，且 `gallery/fonts` 的 Patch Pixel 字体**不在 MIT 范围**（`NOTICE.md:10-11`）。

---

## 1. 项目本体：是什么、怎么组织、怎么工作

### 1.1 基本盘（元数据）

| 项 | 事实 | 证据 |
|---|---|---|
| 定位 | 代码驱动的像素美术特效/动画库 + Claude Code 技能 + 画廊 + 导出工具 | `repos/ext-pixelfx/README.md:7-10`；`package.json:2-5` |
| 版本/时间 | v0.3.1；仓库创建 2026-10-30T06:43:25Z；最新 commit 2026-11-12（作者 Christos Antonopoulos，"Link pixelfx's page on Patch (#13)"）；无 tag、无 release，分支 `main` + `readme/part-of-patch` | `package.json:3`；GitHub 仓库页 HTML 元数据（2026-12-17 抓取）；`git ls-remote` |
| 关注度 | GitHub 页面 `stargazerCount=13103`、`forksCount=1629`（2026-12-17；REST API 因匿名限流 403，改用页面内嵌元数据） | GitHub 仓库页 HTML（2026-12-17） |
| 许可 | MIT，Copyright (c) 2026 Patch + 2026 Hugo Duprez；`NOTICE.md` 列 Hugo Duprez（sim.js 与相关特效）与 Hollow Crown（act.js）；Patch Pixel 字体不受 MIT 覆盖 | `repos/ext-pixelfx/LICENSE:1-21`；`NOTICE.md:1-11` |
| 语言/运行 | 纯 ESM JavaScript（`"type": "module"`），Node ≥ 18；运行时零依赖，仅 `devDependencies.esbuild ^0.25.10` 用于打包画廊；GIF/MP4 预览依赖可选 `ffmpeg` | `package.json:5-22`；`docs/AUTHORING.md` 同见；`skills/pixelfx/SKILL.md:5` |
| 规模 | 313 个文件；282 个 `.js` + 13 个 `.mjs`；`src/core` 16 文件 2,646 行；`src/fx` 41,224 行（244 特效 + 21 个 `_lib.js` + 自动生成的 `index.js`）；`tools` 约 1,025 行；`docs` 766 行；`gallery/app.js` 337 行；全库 JS 约 45,752 行；仓库 38 MB（其中 docs 的 GIF 约 12 MB） | `find`/`wc -l` 实测（2026-12-17） |
| 上游渊源 | 方法取自 Hugo Duprez《How to make (good) pixel art effects with Claude》（Sprite Fusion 博客 2026-10-28，25 个 MIT 特效）；`src/core/sim.js` 与 203 个特效文件头部/正文注明源自 Sprite Fusion；`src/core/act.js` 改编自 Hollow Crown（MIT，2026 rehan-remade） | `README.md:22-26,217-221`；`NOTICE.md:3-8`；`grep -rl "Sprite Fusion\|Hugo Duprez" src` = 204 |
| 维护状态 | 年轻（创建仅 48 天）、单人主导、无版本发布与变更日志、无 issue/PR 模板；CI 仅跑 check + 画廊构建并部署 Pages | `.github/workflows/gallery.yml:14-26`；GitHub HTML |

### 1.2 目录与模块覆盖表

| 路径 | 职责 | 关键文件（已精读） | 核心机制 | 可借鉴点 |
|---|---|---|---|---|
| `src/core/` | 渲染内核与运行时（16 文件，2.6k 行） | `fx.js`、`painter.js`、`color.js`、`math.js`、`sim.js`、`particles.js`、`shapes.js`、`act.js`、`rig.js`、`actor.js`、`poses.js`、`chain.js`、`font.js`、`scene.js`、`index.js` | 两缓冲帧、Painter 软件光栅、哈希 RNG、120 Hz 粒子/碎片/光、act 编排、3D 骨架→像素、效果链 | 两缓冲契约、alpha 规则、确定性随机、闭环循环、act 数据 |
| `src/fx/<21 类>/` | 244 个特效 + 各类 `_lib.js` 配方库 | 例：`fire/campfire.js`、`fire/_lib.js`、`weather/rain.js`、`weather/_lib.js`、`water/ripples.js`、`lightning/lightning-strike.js`、`explosions/small-explosion.js`、`transitions/crt-off.js`、`status/burning.js`、`moves/sword-combo.js` | 每特效导出 `meta` + `draw`（纯）或 `create`（模拟），可选 `drawBack`、`act`、`actorAlpha`；`_lib.js` 沉淀同类配方 | 火/水/雨/雷/转场/状态的公式与参数表 |
| `src/fx/index.js`、`categories.js` | 自动生成的注册表与分类元数据 | `index.js`（495 行，import 全部 244 个模块）、`categories.js` | 由 `tools/index.mjs` 生成，同时重写 `docs/CATALOG.md` 与 README 计数 | 注册表/清单由脚本生成，防漂移 |
| `tools/` | Node CLI：列表、模板、渲染、动作条、导出、检查、对比、拼图、服务、构建 | `check.mjs`、`lib/fxlib.mjs`、`lib/png.mjs`、`render.mjs`、`act.mjs`、`sheets.mjs`、`index.mjs`、`new.mjs`、`compare.mjs`、`build-gallery.mjs` | 零依赖 PNG 编码（zlib level 9 + Sub 滤波）、contact sheet、Aseprite JSON 导出、ffmpeg 管道、质量门禁 | 门禁规则、导出格式、作者工具链 |
| `gallery/` | 静态画廊（浏览器内实时跑全部特效） | `app.js`、`index.html`、`style.css`、`fonts/`（Patch Pixel，非 MIT） | `Player` 按 `meta.fps` 固定步累积、IntersectionObserver 懒启动、弹窗展示选项/调色板/种子/镜像/精灵表/代码 | 展示与验收形态 |
| `docs/`、`skills/` | 作者契约、目录、Claude 技能 | `docs/AUTHORING.md`、`docs/CATALOG.md`、`skills/pixelfx/SKILL.md` | 质量十条、Painter API 表、写法契约、迭代方法（draft→render→look→fix） | 写入 25 章的美术/特效创作规范 |
| `.claude-plugin/`、`.github/` | Claude 插件清单与 Pages CI | `plugin.json`、`marketplace.json`、`gallery.yml` | CI：`npm ci` → `node tools/check.mjs` → `build-gallery.mjs` → 上传/部署 Pages | CI 必跑 check 的先例 |

### 1.3 核心 API 与数据契约

**特效模块形状**（`docs/AUTHORING.md:46-69`；`src/core/fx.js:38-93`）：
- `meta`：`{ name, desc, tags[], size:[w,h], origin:[ox,oy], duration, loop, fps:30, bg, actor?:1|2, options:{palette, seed, ...} }`。实测 244 个特效全部 fps=30，画布宽 56–480、高至 320，时长 0.3–12 s，全部带 `options`（`prototype/pixelfx-demo/bench-out.txt`）。
- 两种实现：**纯特效**导出 `draw(p, t, o)` 与可选 `drawBack(p, t, o)`，帧只依赖 `t`；**模拟特效**导出 `create(o)` 返回 `{ update(dt), draw(p), drawBack?(p) }`（`docs/AUTHORING.md:13-45`）。
- 运行时实例：`createFx(mod, o)` 返回 `{ meta, options, t, update(dt), draw(frame, layer?), stop(), done() }`。`update` 在 `impl.update` 存在时按 `n = Math.max(1, Math.ceil(dt*120 - 1e-9))` 拆成 120 Hz 或更细子步（`fx.js:63-69`）；`draw` 先 `p.place(x, y, flip, angle)`，置 `p.fade` 与 `p.lightK = o.light ?? 1`，`tt = loop ? t % D : Math.min(t, D)`，`layer !== "front"` 时画 `drawBack`，`layer !== "back"` 时画 `draw`（`fx.js:70-84`）；`stop()` 让循环在 0.3 s 内淡出（`FADE = 0.3`，`fx.js:29,85-91`）。
- 选项解析：`resolveOptions(meta, o)` 把调用方选项覆盖默认值；任何被识别为色带（数组元素为数字或 `#rgb/#rrggbb` 十六进制）且长度与默认不同的选项用 `fit()` 重采样到默认长度；`meta.actor` 存在且未传 `o.actor` 时注入 `stockActor(2|1)`（`fx.js:31-44`）。保留选项名 `x, y, flip, angle, light`，`check.mjs` 会拒绝特效自定义同名选项（`check.mjs:91-92`）。

**帧与合成**（字段表，对应我们可能的 Rust 移植）：

| 字段/函数 | 类型 | 语义 | 布局/实现要点 | 锚点 |
|---|---|---|---|---|
| `frame.w, h, ox, oy` | int | 画布宽高与画布左上角在「世界/屏幕」中的偏移 | `ox/oy` 可为负（`check.mjs` 用 `createFrame(W+48,H+48,-24,-24)` 留 24 px 边距查越界） | `fx.js:12-14`；`check.mjs:14,97` |
| `frame.color` | `Uint32Array(w*h)` | 颜色缓冲 | 按小端 RGBA 字节排布：`rgb(r,g,b)=(255<<24)\|(b<<16)\|(g<<8)\|r`，可直接 `new ImageData(new Uint8ClampedArray(buf.buffer),w,h)` | `color.js:1-6`；`fx.js:13` |
| `frame.light` | `Uint32Array(w*h)` | 加色光缓冲 | 存 0x00BBGGRR（alpha 位保留 255），每像素累加并 clamp 255 | `fx.js:13`；`painter.js:54-64` |
| `clearFrame(f)` | fn | 清空双缓冲 | `color.fill(0); light.fill(0)` | `fx.js:15-19` |
| `composite(f, out, bg=null, lightK=1)` | fn | 颜色 over 背景 + 光相加 → RGBA 字节 | `color` 的 alpha=255 直接覆盖；`bg=null` 保留颜色 alpha；否则按 `ca/255` 线性混合到纯色或逐像素背景；`light` 非零时：不透明像素直接 RGB 加 `l*lightK` 并 clamp，半透明像素先预乘再加光再按 `na = min(1, max(pa, max(lr,lg,lb)/255))` 反除 alpha | `fx.js:100-130` |
| `painterFor(frame)` | fn | 取帧的 Painter 单例并 `reset()` | `WeakMap` 每帧复用一个 Painter，减少分配 | `fx.js:21-27` |
| `Painter.put/add/blendPx` | 方法 | 原始写：不透明/抖动、加光、真 alpha blend | `put`: `c==0` 不擦除已有像素；`a<1` 时与 4×4 Bayer 阈值比较决定是否落笔；`add`: 低于 0.004 丢弃；`blendPx`: 标准 over，保留目标 alpha | `painter.js:46-77` |

**Painter 方法面**（`src/core/painter.js:30-353`；`docs/AUTHORING.md:149-170`）：`px/dot/blend/disc/get/light`、`shade(x0,y0,x1,y1,fn)`（逐像素回调，可设 `c,a,l,k`）、`line/polyline/beam/circle/ellipse/ring/arc/rect/poly/tri`、`glow/glowLine/glowRing`、`sprite(rows,pal,x,y,opts)`、`text/measure`、`mask/outline`。所有坐标是**局部坐标**（原点=脚底/落点/火炬底座/枪口，x 右 y 下，1 单位=1 美术像素）；`toX/toY/fromX/fromY` 做平移+镜像+旋转，`cellX/cellY` 把局部点先取 `floor+0.5` 再变换取整，保证镜像/旋转落在整像素格上（`painter.js:36-43`）。`each()` 对局部包围盒做逆变换后的屏幕像素中心采样（`painter.js:104-121`），所有形状共用它，所以镜像/旋转下形状精确；`rect` 在未旋转时走快速路径（`painter.js:223-234`）。注意 `Painter` 是纯 CPU 软件光栅，**仓库没有任何 GPU 着色器**；`p.shade` 是逐像素 JS 回调；天气类里的 `pass()/rows()` 是对整幅画布的「软件全屏着色器」快速通路（`src/fx/weather/_lib.js:58-160`）。

### 1.4 端到端调用链（以 `createAct(melee/sword-slash)` 一帧为例）

1. 加载：`import * as slash from "./src/fx/melee/sword-slash.js"` → 读取 `meta`（136×104，origin [44,92]，0.75 s，30 fps，actor:2，palette/sparks/radius/seed）与 `act`（poses/hits/dust），以及 `create(o)`（`src/fx/melee/sword-slash.js:5-43,98-137`）。
2. 实例化：`createAct(mod, {x,y,flip,seed})` → 内部 `createFx(mod,o)` 并算出 `span = { from: min(0, 首键), to: max(duration, 末键) }`（前摇为负时间）；创建 `Target` 稻草人（`act.js:198-217`）。
3. 每帧 `act.update(dt)`：若 `stop > 0` 则只递减 `stop` 并返回（冻结）；否则 `t += dt`，`t0 < 0` 时只把跨过 0 的剩余时间喂给 `fx.update`；遍历到期的 `hits`：置 `stop`（命中停顿）、`shakeT/shake0/amp`（震屏）、对目标 `hit()`（推弹簧角速度、闪白、皮肤、稻草粒子），可回调 `onHit`；推进 `dust` 尘粒；计算当前姿态 `poseAt(track, tt)`（肢体 12 fps 阶跃、位移平滑；若长时间静止则每 1/30 s 呼吸一次 crouch/fy/by）；推进目标弹簧与稻草；按 `q.ghost` 每 1/30 s 推一张残影（最多 7 张，寿命 0.16 s）（`act.js:217-301`）。
4. `act.draw(frame)`：按 `a.onBody` 分支；普通情况按「特效 back → 目标 → 地面阴影 → 残影（写入 light 缓冲）→ 骨架像素 → 特效 front → 稻草/尘」顺序绘制；`onBody` 时先用暂存帧把特效画在站立假人上，再按骨架像素的 `src → NEAREST` 映射把每像素搬回姿势并做亮度比传递（`act.js:303-435`）。
5. 合成：`composite(frame, img.data, bg)` 得到 RGBA；`act.shake` 返回 `[round(sin(f*2.4)*k), round(cos(f*3.7)*k*0.7)]` 由外部位移画面（`act.js:239-243`）。
6. 导出：`tools/act.mjs <id> --sheet` 用 `renderAct()` 生成全表演帧，`spriteSheet()` 输出透明 PNG + Aseprite JSON，`meta.pixelfx.act = actTiming(mod)` 把 `windup/recovery/onBody/targets/hits/poses` 写成纯数据（`tools/act.mjs:23-30`；`fxlib.mjs:222-242`；`act.js:454-466`）。

### 1.5 确定性、噪声与循环数学

所有随机都来自 `o.seed`，源码中没有 `Math.random`/`Date`（`grep -rn "Math\.random\|new Date\|Date\.now" src/fx src/core` 为空；`check.mjs:93` 另有拦截）。`src/core/math.js` 提供的原语如下（均为纯函数）：

| 函数 | 公式/实现 | 用途与锚点 |
|---|---|---|
| `hash(...ns)` / `rand(...ns)` | 32 位混合：`h=0x9e3779b9`，对每个整数 `h=imul(h^n,0x85ebca6b); h^=h>>>13; h=imul(h,0xc2b2ae35); h^=h>>>16`；`rand = hash/2^32 ∈ [0,1)` | 像素级/粒子级无状态随机：`rand(x, y, seed)`、`rand(seed, i, wrap(k,m), salt)`；`math.js:53-65` |
| `Rng` | mulberry32（`s += 0x6d2b79f5` 后三轮 mix）；`range/int/chance/sign/pick/gauss` | 模拟态顺序随机（粒子生成、闪电分叉、骨架武器采样）；`math.js:67-97` |
| `rng(seed, ...ns)` | `new Rng(hash(...ns))` | 给「第 i 个粒子」独立且每帧可重放的随机流；`math.js:98-99` |
| `noise/noise2`、`fbm` | value noise，三次 Hermite 平滑，输出 [-1,1]；fbm 3 octave、倍频 2.03、幅度 0.5 | 火舌边缘抖动、风摆；`math.js:101-124` |
| `tileNoise(x,y,px,py,seed)` / `tileFbm` | 晶格坐标对周期取模；fbm 每 octave 周期同步 ×2 | 无缝滚动噪声：`tileNoise(x, y+phase*py, 0, py)` 滚动整周期无缝；`math.js:125-147` |
| `loopNoise(phase, radius, seed)` | 在半径 `radius` 的圆周上采样 2D noise：`noise2(cos(a)*r+50, sin(a)*r+50)` | 相位 0 与 1 严格相同的循环摆动；`math.js:148-152` |
| `fly/flyV`（`particles.js`） | 含线性阻力闭式解：`f=(1-e^{-drag·t})/drag`，`vt=g/drag`，`x=x0+vx·f`，`y=y0+vt·t+(vy-vt)·f` | 纯特效粒子位置/速度是 t 的闭式函数，可 scrub；`particles.js:10-20` |
| `cycle/looped`、`stream/trips` | 每个粒子有独立出生相位、每周期重放；`age = (((t-born)%D)+D)%D` | 无状态循环粒子；`particles.js:34-55`；`fire/_lib.js:33-39`；`weather/_lib.js:219-224` |
| 时间量化 | `t = Math.round(t*3e4)/3e4`（如 rain/storm/ripple 用 `snap(t)`） | 消除浮点累积误差导致循环末帧/回击帧错位；`weather/rain.js:44,59`；`weather/storm.js:47-48` |

雨天循环的关键设计（`weather/rain.js:24-32,64-97`）：四层雨（far→near：200/150/96/42 条，每 loop 下落 10–13、14–17、19–23、25–29 次，条长 2/4/7/13 px，颜色取色带 2–7 阶）；前两层在半空消失、后两层落地并生成「皇冠溅射」或水洼双环；阵风用 256×128 的烘焙 tile-noise 场 `field(seed,256,128,[4,8,16,32])` 以 `sweep = 256*t/D` 滚动整块（`weather/_lib.js:183-212`），因此 8 s 循环首尾无缝。`field` 用 Float32Array 缓存到 `FIELDS` Map，同种子只烘焙一次。

### 1.6 粒子、碎片与光的模拟（`sim.js`，改编自 Sprite Fusion）

`Particles` 是面向「小画布模拟特效」的状态累积系统，主循环 120 Hz 子步（`src/core/sim.js:31-236`）：

- 常量：`GRAVITY = 950` px/s²（`sim.js:10`）；`FIRE_RAMP` 9 阶（白→黄→橙→红→暗红）、`SMOKE_RAMP` 5 阶（`sim.js:15-16`）；`HOT` 4 阶火星色（`sim.js:13`）。
- 粒子种类 `P`（12 种）：`SPARK, MOTE, STREAK, FLAKE, VAPOUR, DUST, STAR, EMBER, SMOKE, FIRE, BRAND, GRIT`；标志 `PF.SMOKES/BIG/BACK`；柔体集合 `SOFT={VAPOUR,DUST,SMOKE}` 默认画在 back 层（`sim.js:19-23,138-141`）。
- `spawn(k,x,y,vx,vy,life,col=WHITE,size=1,delay=0,flag=0)`：记录 `{k,x,y,vx,vy,life,max,col,size,seed,delay,flag}`；`col=0` 让 FIRE/SMOKE 走自带色带（`sim.js:41-44`）。
- 逐类物理（`sim.js:48-137`）：FIRE 上浮 `vy-=95dt`、正弦横摆 ±30、阻力 5/3.2，死亡时若 `PF.SMOKES` 生成 SMOKE；GRIT 重力、阻力 0.8，落地时 `vy>130` 且 40% 概率以 0.25 反弹否则静止并缩短寿命；BRAND 重力×0.8，按 `0.9*min(1,dt*60)` 概率掉 FIRE、落地回调 `onLand`；SPARK 重力×0.45、阻力 2.2、落地 `vy=-0.45vy`、`vx*=0.7`；STREAK 速度自增 3/s；FLAKE 阻力 2.2 + 上浮 35 + 正弦横漂；EMBER 受 `-30+sin*20` 浮力与 `cos*45` 横摆；SMOKE 上浮 16（BIG 23）、正弦横摆 8、阻力 1.6/1.2；其余默认阻力 4（柔体）或 1.6 并加 5 向下。
- 逐类绘制（`sim.js:138-235`）：SPARK 是速度拉伸的两段线（长度 `min(9, 1+sp*0.022)`）+ 头色随寿命三档 + `glow(r=3,k=0.45k)`；FIRE 用 `heat = pow(age,0.62)+seed*0.1` 查 9 阶色带，先画亮边圆、再叠暗芯与左上高光、顶部火舌，`idx<6` 时叠 `glow(r=2.4r+2, 0.18k)`；SMOKE 是三个软圆盘（体、低位密芯、年轻时的亮帽），颜色随 `age` 向 SMOKE_RAMP 混合；VAPOUR/DUST 是 `p.disc`（真 alpha，`pow(k,1.3)*0.45/0.7`）。**烟从不用抖动棋盘格**——这是 AUTHORING 质量条的直接落地（`docs/AUTHORING.md:182-184`）。
- `Bits` 碎片（`sim.js:285-341`）：`SHARD/CHUNK/DRIP`；重力×`g`、阻力、`bounce` 阈值 70 px/s，静止后 `rest=true`；CHUNK 用 5 阶 ramp 画左上亮/右下暗/暗边；SHARD 用线段加白尖端；DRIP 落地即消失。
- `Lights`（`sim.js:344-360`）：`add(x,y,r,color,k,life)`；绘制半径 `r*(0.55+0.45k)`、强度 `l.k*k*k`（其中 `k=life/max`，`sim.js:355-358`）。
- `Blazes`（`sim.js:242-276`）：记录落地余火，每秒按 `6+16·intensity` 往粒子系统喂 FIRE（30% 带 SMOKES）、6% 概率 EMBER；`drawBack` 画一个热像素 + `glow(6+5k·power)`。
- 通用几何 helper：`sparkle`（十字星芒 + 白心 + 光）、`flare`（8 向射线）、`band`（倾斜平面上的环，`sy=0.16` 贴地，`keep(angle)` 可只画远半/近半，按带宽走 ramp）、`crystal`（棱面冰晶：亮脊 + 左亮面/右暗面 + 暗描边 + 可选扫光 `glint`）（`sim.js:362-442`）。

`sim.js` 的 `Particles.update` 逆序遍历并用 `splice(i,1)` 删除粒子（`sim.js:51-64`）；对特效规模（几十到几百）足够，但若迁移到数千粒子的运行时需换 swap-remove 或 freelist `[推断]`。

### 1.7 `act` 表演系统与 3D 骨架（可选借鉴，不建议照搬）

- **姿态与时间轴**（`src/core/act.js:14-62`）：`poses: [[t, pose, how?], ...]`，`how ∈ smooth(默认 smoothstep) | out | in | line | snap`；`poseAt` 在相邻键间对数值字段线性插值，但对肢体字段先用 `stepped = t0 + floor((t-t0)*12)/12` 量化为 **12 fps 阶跃**，而身体位移 `x,y` 用连续 `u` 平滑；`snap` 保持前一姿态并在键上跳变；`lerpPose` 让未在新键中出现的 `hx/hy/lean/crouch` 回 0、`wl` 回 1；`isHeld` 判断长静止段，`poseNow` 每 1/30 s 给 `crouch/fy/by` 加 1 px 做呼吸（`act.js:221-229`）。
- **目标弹簧**（`act.js:111-163`）：`omega += (-60*theta - 3.4*omega)*dt`（二阶欠阻尼弹簧，ω≈7.75 rad/s、ζ≈0.22），`theta` 夹在 [-0.4, 0.42]；命中时给 `omega += push`、`flashT`、`skin/skins`（8 种：flash/char/ice/shadow/holy/red/shock/poison）、`shiver`、并按 `straw` 数喷稻草粒（30% 向后）；`draw` 按 `theta` 逐行水平偏移（tan×0.8）模拟木桩后仰，`shiver` 以 30 Hz 抖动 1 px。
- **命中**：`hits: [{ t, stop, shake, amp, push, straw, flash, skin, shiver, at, target }]`；`check.mjs` 要求 `t` 在 acts 范围内，`stop > 0.3 s` 告警「读起来像卡顿」（`check.mjs:40-43`）；AUTHORING 给出的经验值：重击 0.03–0.2 s（`docs/AUTHORING.md:109-110`）。
- **`onBody` 重投影**（`act.js:166-195,369-435`）：站立假人 24×38 像素（`HERO2`）每像素映射到姿势骨架像素 `src`；先建 24×38 的 `NEAREST` 表（未在身体上的格子找 ≤7 px 内最近的身体格）；特效先画在站立假人上得到 A/B 帧，再按姿势像素循环：若该姿势像素来自站立格 s，则取站立格处被特效改过的颜色 `v`，用亮度比 `k = clamp(lum(own)/lum(rest), 0.45, 1.5)` 调整后贴到姿势像素；离身体的粒子按「腰带以上随胸走（lean/crouch/follow）、地板像素不动」的 `shiftOf(ly)` 平滑搬运（`act.js:379-384`）。**用途**：让冰霜、毒、扫描线等“画在身体上”的效果跟着动作走。这套机制强绑定 24×38 假人与 3D 骨架，我们不应照搬，只借「状态特效挂在轮廓与锚点上」的意图。
- **骨架**（`src/core/rig.js:1-516`，516 行）：2-bone 解析 IK（`ik`，`rig.js:45-53`），身体尺寸表 `M = { pelvis:19.7, thigh:8.6, shin:8.3, upper:7.6, fore:7.4, turn:36° }`（`rig.js:37-40`）；`solve()` 先按脚位置下沉骨盆保证够得着，再由手的前伸量推导胸朝向（±44°/28° 等），手臂够不到时肩前探 ≤1.8 px；持械时把手部极向量在 16 个候选方向里按「前臂与柄垂直」打分选最优（`rig.js:98-123`）；绘制用 300×240 深度缓冲 + 球/椭圆体/胶囊扫掠（`sphere/sweep/ellipsoid`），15 个刚体帧、24 个部件；`finish()` 把光照量化为 4 档平涂色、孤立像素多数表决邻色、部件交界按深度差 `dz>2.2` 或钢制画墨线否则画缝线、外轮廓 1 px 墨线（`rig.js:355-428`）；`posed()` 结果按量化姿态键缓存，超过 6000 条清空（`rig.js:459-483`）。10 种武器（剑/大剑/匕首/矛/锤/镰/爪/弓/手枪/发射器/柄）以沿轴挤出的方式画进同一 z-buffer（`rig.js:265-352`）。模块级全局暂存数组（`Zb/Tone/Part/...`）意味着**不可重入**，单线程可用。

### 1.8 内置字体与 UI 类特效（回答「是不是像素字体/UI 库」）

- `src/core/font.js`：两套硬编码位图字——`mini` 3×5、`big` 5×7，字形手册按列裁剪（`I` 只有 3 列），`space 2/3`、`gap 1`，查找失败回退 `ch.toUpperCase()`；`rasterText` 只对墨点调用 `plot(x,y)`；支持字符约 A–Z、0–9 与 `+ - ! ? . , : / % x * ' ( ) < > = _ #`（`font.js:4-47,59-87`）。Painter 的 `text()` 在此之上叠 outline（1 px 外扩）、shadow（右下偏移）、对齐与整数缩放（`painter.js:323-339`）。
- `src/fx/ui/_lib.js`：`spell(str,font)` 排版；`drawWord()` 做逐字渐变、顶边高光、底边暗面、1–2 px 描边、投影、斜体斜切和扫光（`ui/_lib.js:12-107`）；`tintActor/lightActor/haloActor/panel/shake` 等 UI 小组件（`ui/_lib.js:109-195`）。UI 类 12 个特效：成就、金币收集、连击、彩纸、倒计时、暴击数字、伤害数字、惊叹号、血条受击、失去爱心、升级、任务完成。
- 结论：pixelfx 的文本能力**仅够特效内英文短词/数字**，不含字距/回退/中文/布局/字体图集。我们的正式 UI 与中文正文仍走 `bevy_ui` + Fusion Pixel / Noto（X-RA RD-13/14）；但**世界内飘字（伤害数字、+1、暴击、等级）**可直接借用 mini/big 位图字思路或 Fusion Pixel 12 px 档，不必进 UI 布局系统。

### 1.9 工具链、导出格式与 CI

| 工具 | 做什么 | 关键实现与锚点 |
|---|---|---|
| `tools/list.mjs` | 按 id/name/tags/desc 过滤列出；实测无参数输出 244 effects | `list.mjs:7-22` |
| `tools/new.mjs` | 生成 `src/fx/<cat>/<name>.js` 模板（`--loop` 出循环版），默认 48×48、origin [24,32]、0.7 s/1.2 s | `new.mjs:9-61` |
| `tools/render.mjs` | 渲染 `records/<id>/contact.png`；`--gif/--mp4/--sheet/--all/--max/--zoom/--scale/--bg/--seed/--fps/--opts/--out/--no-actor/--loops` | `render.mjs:19-59` |
| `tools/act.mjs` | 以 12 fps 连续步输出动作条 PNG（默认 8 列）；`--mp4`；`--sheet` 导出整段表演精灵表 | `act.mjs:20-58` |
| `tools/sheets.mjs` | 全库或指定分类导出 `sheets/<cat>/<name>.{png,json}` 与 `index.json` | `sheets.mjs:12-24` |
| `tools/index.mjs` | 重新生成 `src/fx/index.js`、`docs/CATALOG.md`、README 计数与分类表 | `index.mjs:11-68` |
| `tools/compare.mjs` | 多个草稿/候选并排同一时刻对比成一张图 | `compare.mjs:12-32` |
| `tools/check.mjs` | 质量门禁（详见 §2.3） | `check.mjs:1-216` |
| `tools/lib/fxlib.mjs` | `allIds/resolveIds/loadEffect/renderFrames/renderAct/isScreen/edgeFade/upscale/canvas/contactSheet/spriteSheet/writeVideo` | `fxlib.mjs:15-269` |
| `tools/lib/png.mjs` | 手写 RGBA PNG 编码器（node:zlib，level 9，每行 Sub 滤波） | `png.mjs:24-43` |
| `tools/build-gallery.mjs` | esbuild 打包画廊并生成单页版（字体 base64 内联）；依赖 `esbuild` | `build-gallery.mjs:7-38` |
| `tools/serve.mjs` | 静态服务器，带路径穿越防护 | `serve.mjs:17-29` |

**渲染细节**（`fxlib.mjs:54-112`）：`renderFrames` 每帧 `update(1/fps)`，同时画 `bare`（透明、无假人，供精灵表）与 `shown`（带背景与站立假人）；非全屏特效在 0 边距时对 `light` 缓冲做 8 px 边缘渐隐 `edgeFade`，避免光照被画布边切出「方框」（`fxlib.mjs:126-143`）；帧数 `n = max(1, round(duration*fps) + (loop?0:1))`，即 one-shot 多渲一帧用于证明 `t=duration` 为空。`renderAct` 以 `actBounds` 自动放大画布、60 fps 采样、每帧记录 `frozen` 并应用 `act.shake` 位移（`fxlib.mjs:90-121`）。

**精灵表格式**（`fxlib.mjs:222-242`）：PNG 网格 `cols = min(n, max(1, ceil(sqrt(n*h/w))))`；JSON 为 Aseprite 风格：`frames[i] = { filename:"<name> <i>", frame:{x,y,w,h}, rotated:false, trimmed:false, spriteSourceSize:{0,0,w,h}, sourceSize:{w,h}, duration:round(1000/fps) }`；`meta = { app, version:"1", image, format:"RGBA8888", size, scale:"1", frameTags:[{name,from,to,direction:"forward"}], pixelfx:{ id, name, fps, loop, frames, frameSize:[w,h], pivot:[ox,oy], columns, act? } }`。实测 `records/weather/rain/rain.json`：240 帧、frameSize [320,180]、pivot [160,170]、columns 12；`records/fire/torch/torch.json`：60 帧、pivot [36,94]、columns 10。`actTiming` 输出 `{ windup, recovery, onBody, targets, hits:[{t,freeze,shake,amp,push,skin,at}], poses:[{t,how,pose}] }`（`act.js:454-466`）。

**CI**（`.github/workflows/gallery.yml:14-26`）：push 到 `main` → `npm ci` → **`node tools/check.mjs`** → `node tools/build-gallery.mjs` → 上传并部署 GitHub Pages。注意工作流未设 `continue-on-error`，但 `check.mjs` 仅在 `fails>0` 时退出码 1（`check.mjs:215-216`），因此 **warn 不阻断部署**。

### 1.10 典型特效拆解（配方视角）

- **火（`fire/campfire.js` + `fire/_lib.js`）**：`flameTongue()` 用 4 层 `[宽比, 高比, 色带阶]`（`LAYERS=[[1,1,6],[0.76,0.86,4],[0.54,0.68,2],[0.3,0.42,0]]`，大火焰 6 层 `BIG_LAYERS`、后排 `BACK_LAYERS` 降一档）从底部到顶逐行算半宽 `w·lw·(1-u)^0.85·min(1,(r+1.5)/3.5) + noise*jit`，中心线 `x + sx·u²·lh + noise·u·wob`，每行填 `H[ri]`（`fire/_lib.js:47-76`）；`firePuff()` 按 `age` 查 9 阶热色带画「亮边圆 + 主色圆 + 左上高光小圆 + 顶端舌 + 老时 `glow`」（`fire/_lib.js:124-136`）；`smokePuff()` 三软盘；`ember/spark`；`floorLight()` 地面椭圆光池（`fire/_lib.js:225-238`）；营火本体用 11 根火舌（含 4 根后排）、48 个 `looped` 烟团、`T.length*24` 个焰团、`looped` 火星/余烬/爆裂火花，外加 4 个 `p.glow` + `floorLight`（`fire/campfire.js:98-187`）。整个 3 s/30 fps 循环是 `t` 的纯函数。
- **水波（`water/ripples.js:17-55`）**：`radius(a)=2+(RMAX-2)·ease.outCubic(a/LIFE)`，`power(a)=(1-a/LIFE)^1.5·min(1,a/0.08)`；对倾斜平面（`SY=0.26`）上每个像素求 `r=hypot(x, y/SY)`，把每个活环的坡度叠加：`slope += k·exp(-(d/w)²)·(-sin(1.15d))·1.15`，其中 `d=r-R`、`w=3+2.2a`；法线朝向光源（`face = slope · (-(x·-0.55+z·-0.84)/max(1,r))`），`face>0.18` 用亮色 `blend`、`face<-0.25` 用暗色 `blend`；环线本身再由 `ring()` 画 2 条带缺口的椭圆弧并带 glint。**它不是贴图动画，而是对「环形波叠加坡度」的像素级光照**（`ripples.js:33-55`；`water/_lib.js:98-126`）。
- **雨/风暴（`weather/rain.js`、`weather/storm.js`、`weather/_lib.js`）**：四层雨 + 烘焙滚动噪声阵风 + 水洼/皇冠/薄雾；`pass()`/`rows()` 是全画布逐行快速着色器通路（`weather/_lib.js:58-160`），`clip()` 用 `Object.create(p)` 包装 Painter 丢弃画布外像素（`weather/_lib.js:18-39`）；风暴再做「云内片状闪电、先导下行、首次回击+重击、沿通道 dart 预亮、通道冷却崩解」（`weather/storm.js:1-60`；`weather/_lib.js:231-253`）。
- **闪电打击（`lightning/lightning-strike.js`）**：符号充能（22 段虚线环 + 十字 + 内环 + 心跳）→ 场景压暗遮罩（`smooth(0.46,0.66)` 至首击）→ 先导分 9 步下探 + 地面迎面流上行（`t=0.48..0.76`）→ 3 次回击，亮度按 7 帧 `FLICK=[1,0.72,0.3,0.95,0.5,0.8,0.22]` 频闪 → 通道分片从顶向下崩解（每片 `last.t+0.25+0.75*(0.55*rand+0.45*(1-y/TOP))`）→ 地面 Lichtenberg 裂缝按 `REACH*ease.outCubic(a/0.35)` 扩展、余热 `T0·(1.15-q)` 查 `heat()` 色带并随 `1-smooth(2.3,2.95,t)` 淡出（`lightning-strike.js:19-24,95-113,115-258`）。
- **转场（`transitions/crt-off.js`）**：320×180 全屏；时间轴 `SQ0=0.06, SQ1=0.34, LN1=0.56, DOT1=0.86, ON0=1.06, ON1=1.16, OPEN1=1.42`；`shape(t)` 给出可见区域高度/线半长；压缩段按 `sq=1-h/H` 叠扫描线、边缘发光、上下黑边；线/点段画白芯 + 淡边 + 静电杂点 + 余辉横向拖尾；开机段叠加暖化辉光、刷新带与扫描线（`crt-off.js:16-27,29-87`）。
- **状态（`status/burning.js`）**：`actor:2` + `act.onBody:true`；每 0.6 s 一次 tick，`actorAlpha(t)` 在白帧把假人隐藏让特效自己画白身，随后 0.186 s 橙色渐变；加 4 处火舌热点（由轮廓 `shape(a)` 找发梢/肩/背/袖）+ 每 tick 两处焦痕斑块（只在衣服中亮部），`cycle()` 叠烟/火星，`drawBack` 里地面暖光闪烁（`burning.js:27-38,40-133`）。**状态特效不改变角色像素数据，只是读 `o.actor.pixels/mask` 的只读覆盖绘制**。
- **连招（`moves/sword-combo.js:1-40`）**：`chain([{fx:slash,t:0},{fx:double,t:0.5,x:10},{fx:cleave,t:1.04,x:20}])` 把三个子特效当「cue」按时间、位置、可截断 (`until`) 播放；`shiftKeys/shiftHits` 复用子特效的 `act` 键并整体平移 dt/dx/覆盖姿态字段；每个子特效获得 `seed+i`（`chain.js:10-41`）。

### 1.11 性能主张与实测

- 文档主张：质量条第 10 条「under 2 ms a frame (`tools/check.mjs`)」（`docs/AUTHORING.md:196`）；但 `check.mjs` 实际只在帧耗时中位数 `>4 ms` 时打 `warn`（`check.mjs:172-174,204-205`），二者不一致。
- 本次未复现作者的机器基线；在 i7-12700H / Node 24.11.1 / Win11（有背景负载）用 `prototype/pixelfx-demo/bench.mjs` 测得每帧耗时（ms，中位/P95；`draw` 为单帧绘制，`composite` 为 32 位 RGBA 合成，`total=update+draw+composite` 中位）：

| 特效 | 类型 | 画布 | 帧数 | update 中位 | draw 中位 | draw P95 | composite 中位 | total 中位 |
|---|---|---|---|---|---|---|---|---|
| `fire/torch` | pure loop | 72×120 | 90 | 0 | 0.396 | 0.639 | 0.126 | 0.523 |
| `fire/campfire` | pure loop | 128×128 | 90 | 0.002 | 0.85 | 1.66 | 0.185 | 1.036 |
| `water/ripples` | pure loop | 136×52 | 90 | 0.001 | 0.795 | 1.415 | 0.074 | 0.87 |
| `water/waterfall` | pure loop | 144×136 | 90 | 0.002 | 1.817 | 3.405 | 0.211 | 2.029 |
| `weather/rain` | pure loop | 320×180 | 90 | 0.002 | 2.062 | 3.194 | 0.448 | 2.511 |
| `weather/fog` | pure loop | 320×180 | 90 | 0.001 | 2.046 | 3.026 | 0.425 | 2.473 |
| `weather/snow` | pure loop | 320×180 | 90 | 0.003 | 2.431 | 4.1 | 0.412 | 2.846 |
| `weather/storm` | pure loop | 320×180 | 90 | 0.002 | 3.406 | 6.432 | 0.357 | 3.766 |
| `transitions/crt-off` | pure | 320×180 | 60 | 0.001 | 0.849 | 3.118 | 0.36 | 1.21 |
| `transitions/pixel-dissolve` | pure | 320×180 | 66 | 0.001 | 2.382 | 4.015 | 0.536 | 2.919 |
| `lightning/lightning-strike` | sim | 240×264 | 90 | 0.012 | 0.373 | 2.654 | 0.402 | 0.788 |
| `explosions/small-explosion` | sim | 300×240 | 150 | 0.008 | 0.296 | 2.44 | 0.413 | 0.717 |
| `explosions/nuke` | sim | 400×320 | 150 | 0.078 | 5.052 | 15.589 | 0.986 | 6.116 |
| `arcane/portal` | pure loop | 152×116 | 90 | 0.002 | 4.197 | 5.11 | 0.227 | 4.426 |
| `ui/level-up` | sim+act | 176×138 | 96 | 0.019 | 0.532 | 1.721 | 0.214 | 0.765 |
| `moves/sword-combo` | sim+act | 264×150 | 89 | 0.014 | 0.769 | 2.303 | 0.253 | 1.035 |

- `update` 对模拟特效极便宜（纯 JS 粒子积分 0.01–0.08 ms/帧），**成本几乎全在逐像素 draw**：小画布 0.1–1 ms，全屏 2–4 ms，400×320 核爆 5 ms 中位/15.6 ms P95（集中在爆闪/大烟柱帧）。`createAct` 整段（update+draw）中位：sword-slash 0.545 ms（P95 2.16）、sword-combo 1.263（3.19）、level-up 1.289（3.51）、burning 0.673（1.05）（`bench-out.txt` 第二张表）。
- 这些数字是 **Node/V8 单线程 + 本机** 的量级参考，不是蓝图验收阈值（D-10：性能数字唯一来源为 `PERF_BUDGET.md`）；但足以说明：同分辨率的 WGSL 全屏 pass 在 GPU 上成本远低于 CPU 逐像素 `[推断]`；若要在 Rust 端实时跑同类 CPU 光栅，320×180 全屏约 2–4 ms 会吃掉我们 8 ms 整步预算的相当比例 `[推断]`。

### 1.12 维护状态、许可与供应链风险

- **维护**：2026-10-30 创建，11-12 最后一 commit，v0.3.1，无 tag/release/CHANGELOG；README 宣称 244 特效（`README.md:7`）与 `docs/CATALOG.md:3` 一致；`tools/index.mjs` 会自动同步计数，无漂移。高关注（13k star）但历史极短、无正式版本策略 `[推断：API 可能继续变动]`；若引用应 pin 到 commit `5294518`。
- **供应链**：运行时零 npm 依赖（只有 `package.json` 的 `devDependencies.esbuild` 用于画廊构建）；工具链只用 Node 内置模块（`node:fs/path/url/child_process/zlib/http`），无原生模块、无 postinstall；`npm i github:patch-gg/pixelfx` 直接取仓库（`README.md:81`）。gallery 引用 Google Fonts（Funnel Sans / Red Hat Mono）只在展示页，不影响库。
- **许可**：MIT（`LICENSE:1-21`）；改编来源均为 MIT（Sprite Fusion/Hugo Duprez、Hollow Crown/rehan-remade）；`NOTICE.md` 要求在分发时保留声明。唯一例外是 `gallery/fonts/PatchPixel-Regular.woff2`（`NOTICE.md:10-11`、`gallery/fonts/NOTICE.md`）——**不得复制进我们的项目**。

---

## 2. 实际构建、运行与测试记录

### 2.1 环境

- Windows 11、Git Bash；Node **v24.11.1**（`package.json` 要求 ≥18）；Python 3.14（仅用于解析 JSON/PNG 头）；Rust **1.100.1**（`E:\rust\cargo\bin`，`CARGO_HOME=E:\rust\cargo`，`RUSTUP_HOME=E:\rust\rustup`）；CPU i7-12700H（20 线程）；代理 `http://127.0.0.1:7892`。
- **无 `ffmpeg`**（`which ffmpeg` 失败）；**未执行 `npm ci`**（仓库无 `node_modules`，画廊构建缺 `esbuild`）。
- clone 命令：`git clone --depth 1 https://github.com/patch-gg/pixelfx.git repos/ext-pixelfx`（成功；`git log -1` = `5294518… 2026-11-12 Link pixelfx's page on Patch (#13)`）。

### 2.2 命令与结果

| 命令（cwd=`repos/ext-pixelfx`） | 结果 | 备注/产物 |
|---|---|---|
| `node tools/list.mjs` / `list.mjs frost` | 成功：244 effects；frost 命中 11 条 | 纯元数据扫描 |
| `node tools/render.mjs fire/torch --sheet` | 成功（约 1.5 s）：60 帧 → `records/fire/torch/{contact.png,torch.png,torch.json}` | PNG 720×720，解码 1.98 MB；JSON 60 帧、pivot [36,94]、columns 10 |
| `node tools/render.mjs fire/torch --sheet --opts '{"palette":[...]}'` | 成功 | 验证 `resolveOptions` 色带重采样与 `--opts` |
| `node tools/render.mjs weather/rain --sheet` | 成功（约 5.2 s）：240 帧 → `records/weather/rain/rain.png`（3840×3600，磁盘 2.94 MB，解码 **52.73 MB**）、`rain.json` | 全屏 8 s 循环实测 |
| `node tools/act.mjs melee/sword-slash` | 成功（0.89 s）：21 个 12 fps 步 → `records/act/melee-sword-slash.png` | 动作条 |
| `node tools/act.mjs melee/sword-slash --sheet` | 成功：49 帧 150×116 → `records/act/melee-sword-slash.sheet.png`（1050×812，解码 3.25 MB） | 含 `meta.pixelfx.act` |
| `node tools/sheets.mjs fire` | 成功（13.4 s）：12 张表 → `sheets/fire/*.{png,json}` | 全类导出 |
| `node tools/compare.mjs fire/torch fire/campfire --frames 6` | 成功（0.9 s）：`records/compare-fires.png` | 并排对比 |
| `node tools/check.mjs fire/torch ui/level-up weather/rain melee/sword-slash` | 成功：4 pass / 0 fail / 0 warn | 逐条显示 `ok` |
| `node tools/check.mjs`（全量） | **244 pass / 0 fail / 4 warn**；墙钟 3 分 57.7 秒；exit 0 | 日志 `prototype/pixelfx-demo/check-all.log`；warn：nuke 4.5 ms、frost-breath 5.3 ms、falling-leaves 4.9 ms、snow 4.4 ms |
| `node prototype/pixelfx-demo/bench.mjs` | 成功；输出库存统计 + 21 个代表特效逐帧耗时 + 4 个 act 耗时 + composite 样本 | `prototype/pixelfx-demo/bench-out.txt` |
| `node prototype/pixelfx-demo/sheetsize.mjs` | 成功；估算 244 个特效原始 RGBA 精灵表体积 | 总 2,937.9 MB；均值 12.04 MB；>2 MB 189 个、>5 MB 125 个、>10 MB 76 个；最大 nuke 132.32 MB |
| `rustc -O port_check.rs -o port_check.exe && ./port_check.exe` | 成功：`[255, 102, 51, 255]`、`1010`，与 JS 输出一致 | Rust 1.100.1；验证 `composite` 与 4×4 Bayer 可 1:1 移植 |
| `node tools/build-gallery.mjs` | **未执行**（缺 `esbuild`；按约定不联网安装依赖） | 不影响库本体 |
| `node tools/render.mjs fire/torch --gif/--mp4` | **未执行**（缺 `ffmpeg`；代码在缺 ffmpeg 时返回 false） | 见 `fxlib.mjs:258-262` |

### 2.3 `check.mjs` 规则清单（可直接转成我们的「特效内容门禁」）

| 检查项 | 级别 | 判定逻辑（锚点） | 本次全量结果 |
|---|---|---|---|
| `meta` 完整性 | **error** | `name/desc(≥12 字，>180 告警)/tags/size(整数 8..480)/origin(2 元)/duration(0..12 s)/bg ∈ BACKDROPS`；保留选项名冲突（`check.mjs:83-92`） | 全过 |
| 禁用 `Math.random` | **error** | 对源码正则 `/Math\.random/`（`check.mjs:93`）；**未检查 `Date`**，尽管 AUTHORING 也禁 Date（`AUTHORING.md:59`） | 全过 |
| act 结构 | **error/warn** | `poses` 非空、键按时间升序、姿态字段 ∈ `POSE_KEYS`（31 个）；命中 t 在 act 范围内；循环 act 必须末键=duration 且含 t=0 键；`shortfall>3.5 px`、`stop>0.3 s`、手部 1/12 s 步进 >30 px、循环首尾跳 >2 px 为 warn；act 900 步内必须结束（`check.mjs:24-70`） | 全过（73 个 act） |
| 越界（spill） | **warn** | 在 `W+48 × H+48`、origin 偏移 -24 的画布上，用默认种子与种子 2/3/7 采样，统计画到 `W×H` 外的颜色像素与亮 >90 的光像素（光 >60 告警）（`check.mjs:97-133,196-198`） | 无告警（说明 244 个在测试种子下均不越界） |
| one-shot 末帧为空 | **warn** | 在 `t=duration` 再画一次，统计画布内仍不透明像素（`check.mjs:134-139,200-203`） | 无告警 |
| 循环无缝 | **warn** | 取 n=round(D*fps) 帧，比较首尾帧差与全部相邻帧差的 P90：`seam > max(2×P90, 12 px)` 告警（`check.mjs:140-151`） | 无告警（108 个 loop） |
| 调色板孔洞 | **error** | 用 4 色 `palette` 调 `resolveOptions` 后画 9 帧，monkey-patch `Painter.prototype.put` 统计非数字/NaN 颜色（即未用 `fit(o.palette,n)` 的越界取色）（`check.mjs:152-165`） | 全过 |
| 确定性 | **error** | 纯特效：同一 t 连画两次逐像素相同；模拟特效：同种子完整跑两遍逐帧相同（`check.mjs:166-171,194-199`） | 全过 |
| 慢帧 | **warn** | 纯/模拟均在 `performance.now()` 中位 >4 ms 告警（`check.mjs:172-174,204-205`） | 4 个 warn |

**评价**：这套规则覆盖了像素特效最常见的事故面（越界、脏收尾、循环缝、未定义颜色、非确定性），实现约 216 行、零依赖，值得作为我们 25 章/14 章的模板。它的三个缺口也应在我们版本里修掉：① **warn 不算失败**（CI 绿灯带病）；② 只查 `Math.random` 不查 `Date`/间接调用，且是源码正则；③ 性能阈值 4 ms 是作者机器拍的，与文档 2 ms 矛盾，需要与我们 13 章预算绑定并按硬件/档位分级。另外它只做「同进程同机器」确定性，不覆盖跨平台浮点差异（JS 一律 IEEE754 double，问题较小；Rust 端若用 f32 需另设约束，呼应 C-02 的 f32 禁用裁决）。

### 2.4 Rust 对拍实验（`prototype/pixelfx-demo/port_check.rs`）

- 目的：确认两缓冲合成与 4×4 Bayer 判定的数值语义可以逐字节移植到 Rust（未来 `wb_render::fx` 的 CPU 参考/烘焙器）。
- 实现：`composite_px(c,l,bg,lightK)` 完全按 `fx.js:100-130` 写；`bayer_threshold(x,y)` 按 `painter.js:9-10` 写；样本 `c=0xff336699`（小端：R=0x99、G=0x66、B=0x33、A=0xff）、`l=0x000000ff`、`lightK=1`（JS 侧用 `p.light(...,0.5)` 预缩放为 127，这里直接传 0xff 并乘 1）→ `[255,102,51,255]`；alpha=0.5 时 4×4 Bayer 顶行 → `1010`。Rust 输出与 Node 输出完全一致（`bench-out.txt` 的 `COMPOSITE_SAMPLE`/`BAYER_ROW` 与 `port_check.out`）。说明：**公式简单、无隐藏依赖；难点不在合成而在 Painter 的坐标变换/形状/配方与资产管线**。
- 构建命令：`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'; rustc -O port_check.rs -o port_check.exe`（单文件、无第三方 crate、不写 C 盘）。

### 2.5 未验证/失败项

- 无头环境未打开画廊页面（`serve.mjs` 可用但未启动浏览器）；画廊交互逻辑仅静态阅读 `gallery/app.js`。
- `--gif`/`--mp4` 未验证（无 ffmpeg）；`build-gallery` 未验证（无 esbuild）。
- 未在作者原机复测「2 ms」；我们的数字为 Node/V8 本机量级值。
- 未逐一精读 244 个特效文件：精读了全部 16 个 core 文件、13 个 tools 文件、`docs/AUTHORING.md`、`docs/CATALOG.md` 头部与 `skills/pixelfx/SKILL.md`、`gallery/app.js`、`gallery/index.html`、CI 与元数据文件，以及 12 个代表特效与 6 个 `_lib.js`（fire/weather/water/transitions/ui/lightning 的头部与关键函数）；其余特效按 `meta`/`grep` 扫描统计（见 `bench-out.txt` 的库存与 `sheetsize.mjs`）。

---

## 3. 与成熟实现对比（≥5 个；实际 13 个）

### 3.1 对比总表

| 项目（版本，2026-12-17） | 许可 | 定位 | 像素完美文本/UI | 像素化/缩放/后处理 | 特效实现方式 | 性能模型/实测 | 对我们可用性 |
|---|---|---|---|---|---|---|---|
| **pixelfx 0.3.1**（本报告） | MIT（字体除外） | JS 像素 VFX 配方库 244 个 + 技能 | 仅 3×5/5×7 ASCII 位图字，非文本引擎 | 无（canvas CSS 整数放大；转场是烘焙特效而非 GPU 后处理） | CPU 逐像素：纯 f(t) 闭环 / 模拟 120 Hz 子步 | V8 单线程：小画布 0.1–1 ms、320×180 2–4 ms、nuke 5 ms 中位/15.6 P95 | 配方/门禁/小素材源；不作运行时 |
| **Sprite Fusion pixel-art-vfx**（25 effects，2026-10） | MIT | 上游 JS 像素 VFX 库，供 AI agent 参考 | 无 | 无 | 同款两缓冲 `{w,h,ox,oy,color,light}`；世界单位 2/px | 未测（我们未 clone） | pixelfx 的母本；许可同源，配方可同源署名 |
| **Hollow Crown**（2026-09，MIT） | MIT | 浏览器像素 RPG（Unity 6 + Canvas 2D 程序化美术） | 自绘像素字/伤害数字 | 无 | 技能循环：12 fps 姿态步进、hitstop、稻草人弹簧/逐行剪切晃动（`act.js` 来源） | 未测 | 借鉴「前摇-命中停顿-目标反应」编排；代码仅参考 |
| **bevy_hanabi 0.20.0**（2026-11-01） | MIT/Apache-2.0 | Bevy GPU compute 粒子插件（1,464 star） | — | HDR+bloom | GPU compute 状态累积；圆/球/锥初始化、重力/径向/切向力、阻力、生命周期尺寸/颜色曲线、拖尾/缎带、2D/3D 相机；**无碰撞**；wasm 仅 WebGPU | GPU 端，CPU 干预少；状态在 GPU 不利于快照/回放逐字节一致（X-RA RD-18） | 仅可作非基准装饰特效候选；我们的确定性天气/神力不应依赖它 |
| **bevy_enoki 0.8.0**（2026-10-11） | MIT | Bevy 2D 精灵粒子 | — | 自定义材质 | 2D sprite 粒子、wasm/移动端 | GPU 实例 | 可替代 hanabi 作 2D 装饰粒子候选（待原型实测） |
| **bevy_light_2d 0.11.0**（2026-10-09） | MIT | Bevy 2D 点光/法线光 | — | 光照贴图 | SDF+light map；82 点光/128 遮挡/48 步（X-RA） | 参考实现 | 仅作我们自研 single-pass 光照的对照（D-03） |
| **bevy_modern_pixel_camera 0.6.0** vs `bevy_pixel_camera 0.13.0`（2024-02） | MIT/Apache | Bevy 像素完美相机 | — | 整数缩放 + 像素吸附 | 相机 | — | 旧者停更；我们自研 ~150 行（X-RA RD-02） |
| **lyon 1.0.19**（2026-03-08） | MIT/Apache | Rust GPU 路径细分（2,619 star） | 无（只管几何） | 矢量路径填充/描边，抗锯齿 | 三角化→GPU | GPU 矢量 | 只适合调试线/UI 矢量；与像素硬边目标相反 |
| **tiny-skia 0.12.0**（2026-02-02） | BSD-3-Clause | CPU Skia 子集（1,705 star），resvg 后端 | 无文本（README 明示） | 高质量抗锯齿 2D 栅格/混合/裁剪 | CPU 扫描线光栅 | CPU 多线程可选 | 用于 SVG 图标离线烘焙（X-RA RD-12）；像素特效需关 AA/二值化，不直接用于像素 VFX |
| **tetra 0.9.1**（2025-09-29） | MIT（1,012 star） | Rust 2D 框架（SDL + OpenGL 3.2） | 内置字体渲染（非像素） | 相机/屏幕缩放 | 批处理 2D、确定性主循环 | — | README 自述 2022-01 起被动维护；不在 wgpu/Bevy 栈，不采用 |
| **cosmic-text 0.19.0**（2026-04-22）+ **swash 0.2.11**（2026-12-14） | MIT/Apache | Rust 文本塑形/布局与字形光栅 | **是**（塑形、回退、多行；Bevy 0.18 用 cosmic-text 0.16，0.20 换 parley+swash，X-RA） | 字形光栅可关平滑 | CPU 塑形 + 字形图集 | — | 我们 UI 的底层文本栈（经 Bevy）；像素字体需 `FontSmoothing::None` + 限定字号（RD-14） |
| **pixi.js filters**（`pixijs/filters`，MIT，1,170 star） | MIT | WebGL 全屏后处理滤镜集 | — | CRT/Glitch/Pixelate/Shockwave/Bloom/Displacement 等 GPU 滤镜 | 全屏 shader pass（`filters-README.md:41-95`） | GPU，与分辨率线性 | 我们转场/后处理/受击变形的 shader 思路参照；JS 不直接可移植 |
| **Godot CanvasItem shaders + GPUParticles2D**（官方文档 200 可达） | MIT（引擎） | 引擎级 2D shader 与 GPU 粒子 | 内置文本 | CanvasItem `shader_type canvas_item`、`SCREEN_TEXTURE` 后处理 | GPU 粒子（`fixed_fps`、`explosiveness` 等语义，ART-B §3.6） | GPU | 语义对照（粒子参数、混合模式、后处理），非依赖 |
| **Shadertoy 像素风后处理**（社区） | 逐作品（常见 CC BY-NC-SA） | 全屏片元着色器灵感库 | — | CRT/扫描线/抖动/色差等 | GLSL 全屏 | GPU | **仅作灵感**；许可多为非商用/SA，不得复制（`shadertoy.com/terms` 抓取 403，逐作品核对 `[待验证]`） |

### 3.2 像素完美文本与 UI

- **pixelfx 不解决这个问题**：`font.js` 是两套按墨迹列裁剪的等距/比例位图字（无字偶距、无 hinting、无回退、无 CJK），`text()` 仅做 outline/shadow/align/整数缩放（`painter.js:323-339`）；`ui/*` 的 `drawWord` 做逐字渐变/斜切/扫光，但仍是「特效内装饰字」（`ui/_lib.js:35-107`）。它验证了一个事实：**特效里的短英文/数字用位图字 + 1 px 描边 + 偏移投影 + 整数缩放即可读，不必进布局引擎**。
- **成熟文本栈**：`cosmic-text`（塑形/布局/回退）+ `swash`（字形光栅）是 Bevy 0.18/0.20 的文本底座（X-RA §6.4）；它们默认追求抗锯齿与亚像素定位，做像素字体必须 `FontSmoothing::None`、限制字号档（12/24 px）、整数坐标、每（字体,字号）建图集（X-RA RD-14）。`lyon`/`tiny-skia` 是矢量/抗锯齿路线，与「1 px 硬边、无中间色」冲突，真要用只能离线烘焙后量化（X-RA RD-12）。
- **对我们的落点**：世界内飘字（伤害/暴击/经验/+1）与战斗提示走「特效位图字」：ASCII 用 3×5/5×7 或 Fusion Pixel 的 12 px 档，白字 + 1 px 深色描边（`#0b0a10` 类似 pixelfx `INK`）+ 右下 1 px 阴影；中文 UI 仍走 `bevy_ui` + Fusion Pixel/Noto。不要把 pixelfx 的 `font.js` 当字体资产（仅约 55 个字符（A–Z、0–9 与少量标点））。

### 3.3 像素化、缩放与后处理

- pixelfx 没有引擎级后处理：缩放靠 `upscale()` 最近邻与画廊 CSS `image-rendering: pixelated`（`gallery/app.js:44-46`）；「CRT off」「glitch wipe」「pixel dissolve」等是**按帧烘焙的像素特效**（320×180，一次 60 帧），不是可实时调参的 GPU 滤镜。
- pixi-filters 提供的是真正的后处理管线（CRTFilter/GlitchFilter/PixelateFilter/ShockwaveFilter/BloomFilter/DisplacementFilter 等，`filters-README.md:41-95`）；Godot 用 `canvas_item` shader + `SCREEN_TEXTURE` 做同等事情。它们的共同点是：全屏单 pass、参数化、按屏幕像素工作；缺点是会破坏像素网格/引入亚像素采样，需要配合低分辨率 RT 或点采样。
- 我们 D-03 已定「自研像素相机 + 单 pass 光照」，后处理应走「低分辨率 RT → 整数倍放大」路线；pixelfx 的转场时间轴（压扁→线→点→余辉→开机；blinds/iris/diamond wipe/pixel dissolve）可以直接用 WGSL `f(t)` 重写，成本几乎为零，且天然可暂停/scrub（纯函数）。

### 3.4 火/水/烟/雨雪/闪电的实现方式对照

- **火焰/熔岩**：pixelfx 用「多层色带舌 + 噪声抖动 + 上升冷却的焰团 + 三盘软烟 + 发光池」的闭式/粒子混合（`fire/_lib.js:47-136`；`sim.js:188-202`）。优点：1 px 层次清晰、色带换色即换风格、循环无缝；缺点：CPU 绘制成本，无法做数千独立火源。GPU 替代：片元着色器用 `tileNoise` 滚动的多阈值 ramp（每个阈值一个色带台阶），粒子化的焰团用少量实例化 quad；bevy_hanabi/Godot 粒子擅长大规模但随机风格偏平滑，需要纹理/曲线硬边化。我们的**火格可以做成“每格一个共享 shader 的 32×32/32×48 小 RT 或图集变体”**，只在活跃燃烧格渲染。
- **水/水波**：pixelfx 的 ripples 用「环形波叠加求坡度→像素级明暗」的思路（`ripples.js:33-55`），比单纯贴图环更有体积感；rain 的 puddle/rings/crown 溅射也是同一思路（`weather/rain.js:100-138`）。GPU 替代：水面片元着色器用 2–4 个同心环 + 法线扰动 + 预量化色带，或半分辨率波场；我们 02 册已有 `water` 字段，10/19 章可直接把「水面坡度高光」作为渲染派生函数。
- **烟/爆炸**：pixelfx 用软圆盘（真 alpha）叠三层 + 火团冷却 + 碎片/火星/余烬/落地余火 + 地面焦痕余热（`sim.js:119-202,285-341`；`explosions/_lib.js` 与 `small-explosion.js`）。关键是「烟不抖动、火用色带台阶、光独立缓冲」。GPU 替代：粒子实例 + soft-disc 贴图 + alpha；焦痕用 decal/覆盖层，余温用 light buffer。
- **雨/雪/雾**：pixelfx 是 320×180 全屏 2–4 层条纹 + 烘焙滚动噪声 + 水洼/雾；实测 2–4 ms/帧 CPU。GPU 替代：全屏 WGSL pass，逐像素哈希生成雨条/雪片（无状态，位置=hash+时间），噪声用 256×128 R8 纹理滚动；这正是 X-RA RD-18 建议的「无状态着色器粒子」。
- **闪电**：pixelfx 用中点位移生成树（`weather/_lib.js:231-253`）+ 预生成分叉 + 多帧 `FLICK` 包络 + 通道崩解 + 裂缝余热色带（`lightning-strike.js`）。GPU 替代：每次闪电事件由种子在 CPU 生成 1 次折线顶点（几十到几百点，成本 <0.1 ms），作为 `LineStrip`/带状 quad 画 3–5 帧，或用全屏 shader 按 `segment` 距离场画；余热裂缝仍用 decal。这比通用粒子系统更贴近像素风。
- **受击/连招**：pixelfx 以 `act` 数据驱动（前摇/命中停顿/震屏/目标后仰/稻草），并与特效播放共享时间轴（`act.js`）；Hollow Crown 是同一思路的原型。bevy_hanabi/Godot 粒子不负责这套「表演编排」，它属于游戏反馈层（我们 10 章 §6 事件帧 + `wb_app` 表现层）。对我们最有价值的是 **`actTiming` 字段表与时序经验值**，而不是它的 3D 骨架实现。

### 3.5 性能模型对照

| 模型 | 代表 | 优点 | 代价/风险 | 我们的取舍 |
|---|---|---|---|---|
| CPU 逐像素闭式 | pixelfx 纯特效 | 零 GPU 状态、确定性、可 scrub/烘焙、换色简单 | 全屏 2–4 ms/帧（JS；Rust 优化后可能同量级 `[推断]`），分辨率线性 | 只用于离线烘焙/参考实现/测试 oracle |
| CPU 状态粒子（120 Hz 子步） | pixelfx 模拟特效 | 物理帧率无关、回放可复现 | 状态需序列化/截图一致；CPU 绘制仍是瓶颈 | 不进入模拟 tick；表现层如需可用显示时钟+闭式 |
| GPU compute 粒子 | bevy_hanabi | 万级粒子、功能全 | 状态在 GPU、快照/回放不可逐字节复现、wasm 限 WebGPU、无碰撞 | 仅非基准装饰候选（RD-18） |
| GPU 实例化 sprite 粒子 | bevy_enoki | 2D 友好、wasm | 仍是 GPU 状态累积 | 可作装饰粒子备选（待实测） |
| GPU 全屏 pass | 自研 WGSL / pixi-filters / Godot shader | 成本与分辨率线性且远低于 CPU；无状态 `f(t,hash)` 天然确定 | 需要 shader 编写/调试；像素网格与抖动需手动保证 | **天气/转场/水波/神力大场面的首选** |
| GPU 矢量细分/抗锯齿光栅 | lyon / tiny-skia | 通用、平滑 | 与像素硬边冲突、无像素吸附 | 不用作像素特效；tiny-skia 仅 SVG 图标烘焙 |

### 3.6 谁能替代谁（结论）

- **运行时替代**：无。pixelfx 不能替代我们的渲染管线；bevy_hanabi 也不能替代确定性天气。程序化 WGSL（自研）+ 少量烘焙 sheet（小 one-shot）是主线。
- **素材/配方替代**：pixelfx 能加速火焰、水波、雨雪雾、闪电、CRT/wipe 转场、受击数字、连招编排的原型与灵感，且 MIT 可商用（保留声明）。
- **门禁替代**：pixelfx 的 `check.mjs` 思路可直接嫁接到我们的特效/动画资产测试；比 lyon/tiny-skia 更贴近「像素特效质量」。

---

## 4. 与我们技术栈的集成评估（Bevy 0.20.1 + wgpu + 自研像素相机 / 单 pass 光照）

前提（D-03）：内核显式 SoA、Bevy 仅 `wb_app`；表现层 Bevy 0.20.1 + 自研像素相机（~150 行）+ 分块瓦片 + 单 pass 光照（HDR + SSBO，桌面）/ 自研实例批次；工作线程只产 CPU 顶点，主线程上传 GPU 资源；`PowerOp` 命令化可预览回滚；性能数字以 `PERF_BUDGET.md`/D-10 为准。pixelfx 对我们的价值必须放在这个边界内评估。

### 4.1 可复用清单（按「直接用 / 改写 / 仅参考 / 不用」分级）

| 条目 | 级别 | 说明与落点 |
|---|---|---|
| 两缓冲 `color`+`light` 与 `composite` 公式 | **改写（Rust/WGSL）** | 公式 30 行（已用 `port_check.rs` 对拍）；对应我们光照/自发光通道；可用于 CPU 烘焙器输出「颜色表 + 光表」两张图，或作为 shader 合成约定 `wb_render/src/fx/README` |
| 4×4 Bayer 抖动 vs 真 alpha 规则 | **直接用（规范）** | 写进 10/25：硬边像素淡出用有序抖动，烟/雾用真 alpha（或抖动的软阈值），禁 AA；`check` 可检测半透明像素比例 |
| 色带 `fit/at/blend` 与 27 组 hue-shift 预设 | **直接参考** | 我们的 `palette.ron` 已有色族（ART-B §5.3）；可借 `PAL.fire/ice/water/volt/holy/...` 作为特效默认 ramp 的对照，`at()` 量化、`blend()` 仅光用 |
| 确定性随机三件套（hash/rand、mulberry32、tileNoise/loopNoise/cycle） | **改写（Rust）** | 与 C-02/D-07「派生种子 hash(worldSeed,…)」一致；视觉特效独立 RNG 流 `hash(effectSeed, entityId, tick, salt)`，不得污染模拟 RNG；t 量化 1/30000 写进 10 章 |
| 闭环纯特效方法论（`draw(t)`、无缝 loop、scrub、烘焙） | **直接采纳（方法）** | 与 RD-18「无状态着色器粒子：位置=f(显示时间, 视图哈希)」完全同构；装饰天气一律此路线 |
| 火/水/雨/雷/转场/状态配方（`fire/_lib.js`、`water/ripples.js`、`weather/_lib.js`、`lightning-strike.js`、`crt-off.js`、`burning.js`） | **改写为 WGSL + 少量 Rust CPU** | 具体公式与参数见 §1.10；优先做「雷击/火环/水波/雨雪雾/CRT 转场」5 个 shader |
| `act` 编排数据与 `actTiming` 字段 | **直接采纳（数据规范）** | 写进 10 §6/25：`windup/recovery/hits[{t,stop,shake,amp,push,skin}]/poses`；我们模拟 10 Hz tick，hit-stop 只作用于表现时钟（见 §4.5）；`check` 经验值（stop≤0.3 s、手部步进≤30 px、循环首尾≤2 px）可参数化采纳 |
| `check.mjs` 门禁规则 | **直接采纳并加强** | `wb_render`/`tools/fx_check`（Rust 或 Node 均可）：schema、末帧空、循环缝、色板孔洞、确定性、act 结构、越界/性能；warn 也应进 CI 报告，阈值按 13 章 |
| Aseprite JSON + `meta.pixelfx`（fps/loop/pivot/columns/act） | **直接兼容** | 与 X-RA RD-07/AT §4.8 的 Aseprite 管线对齐；我们可加 `meta.pixelfx.light`（单独光图）或双 PNG（color+light），弥补 glow 烘焙 alpha 的缺陷 |
| 3D 骨架 `rig.js` + `onBody` 像素重投影 | **不用** | 强绑定 24×38 侧视假人；我们角色是 2D 俯视 3/4 多向精灵（10 章 3 向 + 镜像），状态特效只需「轮廓遮罩 + 调色 swap/白闪 + 锚点火舌」，用 shader tint/mask 即可，代码量远小 |
| `font.js` 位图字 + `ui/_lib.js drawWord` | **参考** | 仅用于世界内飘字；中文 UI 仍 Fusion Pixel/Noto + `bevy_ui` |
| `gallery/` 与 `skills/pixelfx/SKILL.md` | **参考（流程）** | 画廊的「实时验证 + 选项/种子/镜像/调色板 + 一键导出」体验值得做进我们的 `tools/fx-kit`；技能里的「draft→render→look→fix，三轮起步、以 12 fps 连续帧判运动」写进 25 章流程 |
| Patch Pixel 字体 | **不用** | 不在 MIT 范围 |

### 4.2 三条落地路径与准入规则

**路径 A：离线烘焙精灵表（小 one-shot / 局部特效）**
- 适用：画布小、帧数少、不与角色强绑定或可接受固定朝向的 one-shot（受击火花、斩击、爆炸、拾取、飘字、状态标记）。
- 准入（建议写入 25 章）：① 单表解码后 RGBA ≤ **2 MiB**（约 136×104×23 帧或 96×96×30 帧以内），或索引色/降帧后 ≤1 MiB；② 帧数 ≤ **32**（15/30 fps）；③ 不以全屏为画布（`isScreen` 类走路径 B）；④ 发光若在白天场景使用需额外导出 light 图（或关 glow 重渲一版）；⑤ 需在 credits 标注 pixelfx MIT 来源。
- 预算影响：全库 244 个原始 RGBA 合计 **2,937.9 MB**（`sheetsize.mjs`）；`>10 MB` 76 个、`>2 MB` 189 个、均值 12.04 MB；**绝不能整库导入**。按准入筛选后可控制在数 MiB–数十 MiB 的按需加载包 `[推断：需按实际清单核算]`。

**路径 B：WGSL 程序化 pass（全屏天气 / 转场 / 水面 / 神力大场面）**
- 实现形态：每个特效一个 `fn fx_<id>(uv, t, seed) -> (color, light)` 的 WGSL 模块，在低分辨率世界 RT（如 480×270 或 640×360 档）上绘制到对应世界/屏幕矩形；所有随机用 `hash`、循环用整周期滚动；`t` 来自**显示时钟**（非 tick），暂停/倍速按 10 章三时钟处理。
- 优先级建议：P0 雨/雪/雾/闪电（天气，与 21 章挂钩）、雷击/陨石/火环（神力，21/19 章）、CRT/wipe 转场（10 章）；P1 火焰/水面波纹/水花（19 章元素视觉，按活跃格驱动）；P2 其余。
- 成本：全屏 pass 在 640×360 上 ~0.23M 像素，对现代 GPU 属轻量 `[推断，需 render-demo 实测]`；但**每个全屏层都要参与过绘预算**，应合并为一个天气 pass 的多个分支，而不是 4 个独立全屏层。

**路径 C：配方/门禁/工具链**
- 将 §5.1 的条款写进 10/25 章；`check.mjs` 规则译为 Rust/Node 内容检查工具；contact sheet、12 fps 动作条、并排 compare 纳入美术验收；在 `prototype/render-demo` 的截图回归之外，增加「特效单帧/循环接缝/确定性」的自动断言（14 章）。

### 4.3 精灵表内存实测（为什么必须设准入）

`prototype/pixelfx-demo/sheetsize.mjs` 按 `frames = round(duration*fps)+(loop?0:1)`、`bytes = frames*w*h*4` 估算（1×、未裁剪）：

| 排名 | 特效 | 画布 | 帧数 | 原始 RGBA |
|---|---|---|---|---|
| 1 | `explosions/nuke` | 400×320 | 271 | **132.32 MB** |
| 2 | `explosions/big-explosion` | 360×300 | 217 | 89.40 MB |
| 3 | `moves/rocket-launcher` | 480×244 | 198 | 88.46 MB |
| 4–8 | `weather/{aurora,clouds,fireflies,fog,snow}` | 320×180 | 360（12 s×30） | 各 **79.10 MB** |
| 9 | `moves/fireball-throw` | 356×244 | 205 | 67.93 MB |
| 10 | `moves/meteor-call` | 380×240 | 194 | 67.49 MB |
| 11–15 | `weather/{cherry-blossoms,falling-leaves,god-rays,shooting-stars,storm}` | 320×180 | 300（10 s×30） | 各 65.92 MB |

- 分类合计（MB）：weather 831、explosions 475、moves 373、transitions 147、shadow 119、fire 107、nature 103、lightning 89、holy 84、arcane 80、ice 73、projectiles 64、spawn 64、water 60、scifi 57、ui 56、impacts 42、critters 41、melee 32、pickups 25、status 17。
- 16:9 全屏特效（`isScreen`）23 个，原始 RGBA 合计 **979.3 MB**（最大 79.1 MB）。实测 `weather/rain` 导出 PNG 仅 2.94 MB（PNG 压缩好），但 GPU 纹理内存按**解码后的未压缩 RGBA8** 计 = **52.73 MB**（3840×3600）；即使转 8 位索引色也只降到约 13 MB，仍占我们 medium 64 MiB 的 20%。因此全屏循环只适合程序化 pass；局部小特效（torch 1.98 MB 解码、sword-slash 约 1.3 MB、campfire 5.62 MB 需谨慎）才考虑烘焙，且建议索引色或降帧。

### 4.4 与单 pass 光照 / 昼夜 / 调色板的接线

- pixelfx 的 `light` 缓冲是「额外加色」，合成时字面 clamp 到 255（`fx.js:116-126`）。我们 D-03 是单 pass 光照（HDR + SSBO）；若把特效光做成第二遍加色会违背单 pass 目标。建议：特效在光照 pass 中同时输出 `albedo` 与 `emissive`（或把 `light` 当作 2D 光照的点光/自发光项传入同一 SSBO），由同一次 shader 完成 `col = albedo * ambient(depth/time) + emissive * lightK`，而不是事后叠加。
- **昼夜/白天场景的发光**：pixelfx 的精灵表把光烘成 alpha，只在暗底近似加色，亮底会出现灰/白边（`skills/pixelfx/SKILL.md:71-72` 明确提醒）。我们的 10 章有昼夜与天气；建议 `lightK` 随环境光/夜度调制（白天 0.25–0.4、夜晚 1.0），并把「烘焙 sheet 的 glow」限制在夜间/暗场景或单独 light 图。粒子/自发光在 HDR 下保留 >1 的亮度信息（`Rgba16Float`）以支持后续 tonemap，而不是像 JS 那样每步 clamp 255。
- **调色板**：pixelfx 的 `options.palette` 重采样让一个特效吃任意长度暗→亮 ramp；我们已有 64 色唯一主盘 + 色族（ART-B §5.3）。建议特效 `fx.ron` 声明 `default_palette`（引用色族或自定义 ramp，7–9 阶），运行时允许品质档/生物群系/阵营覆盖；shader 用 1D LUT 纹理或 `const` ramp，避免每特效硬编码颜色。
- **背景/边缘**：`edgeFade` 的 8 px 光边渐隐是防止全屏/局部光被画布硬切出方框的实用小技巧（`fxlib.mjs:131-143`）；若我们烘焙局部特效，应保留同等处理（或让 shader 靠 alpha 衰减自然收边）。

### 4.5 时间、确定性与 hit-stop

- pixelfx 的时间模型：特效秒 `t`（`duration` 决定 one-shot；`loop` 用 `t % D`）；模拟特效在 `createFx.update` 内拆 120 Hz 子步（`fx.js:66-69`）；act 允许负时间前摇，并用 `stop` 冻结**全部**表演（`act.js:248-252`）。
- 我们的约束：模拟固定 10 Hz tick（100 ms），决定性与联机回放要求表现层不得改模拟状态。因此：**hit-stop 只能冻结渲染/表现时钟（如 0.03–0.2 s 内 `display_time` 不前进、或仅冻结该角色的特效/动画时钟），不能跳过模拟 tick**；震屏是相机偏移（整数像素），不回写世界坐标；`act` 中的 `mix-up` 前摇时间以「特效秒」表达，映射到显示时钟（可用 `tick + alpha` 的表现时间）。10 Hz tick 下 0.06 s 前摇小于 1 tick，说明这类反馈必须挂在表现层而非模拟事件帧 `[推断]`；若 05/10 章要求命中事件对齐模拟 tick，则 hit-stop 只在表现层叠加，不做模拟停顿。
- 确定性：pixelfx 的「同种子两遍一致」是对同进程浮点的检查；我们需遵守 C-02（`f32` 不进裁决/`world_hash`），特效 RNG 用 `hash(seed, …)` 的整数混合并尽量以整数/定点运算生成随机；显示时间用 `tick`/帧计数推导而非累加浮点，或像 pixelfx 一样 `round(t*3e4)/3e4` 消除累积误差（`weather/rain.js:44`；`weather/storm.js:47-48`）。

### 4.6 视角与坐标系差异（侧视 vs 俯视 3/4）

- pixelfx 是**侧视**：x 右、y 下、原点在脚底/落点，重力 +y（950 px/s²），地面是 y=0 的线，地面环用 `sy=0.16–0.26` 压扁（`sim.js:10,395-406`；`water/ripples.js:17`）；角色 24×38、画布 56–480 px。
- 我们是**俯视 3/4**：16 px/格 = 4 m（A-03），角色约 16×24 px/格 1–1.5 格高，世界移动在二维格平面。可直接迁移的是：地面环/水波/焦痕/影子的「倾斜平面压缩」画法（sy≈0.16–0.26 与我们的俯视投影接近）、局部原点/锚点约定、y 向下屏幕坐标、`back/front` 分层。需要重定义的是：**竖直高度**——把 pixelfx 的 y 当作我们的「屏幕 y 偏移 = 地面 y − 高度 z」，重力用于假想高度轴（抛射物/烟/碎片），落地判定在 `z=0`；映射到屏幕时用统一 `Z_TO_SCREEN` 系数（建议 1.0，即 1 高度 px = 屏幕上移 1 px）`[设计建议]`。尺寸换算：pixelfx 火把 72×120 约 4.5×7.5 格，偏大；俯视格内火焰应缩为 16×24–32×48 变体，或把 244 个特效视为「神力/战斗特写」而非逐格常态特效。
- 方向：pixelfx 定向特效一律朝右，用 `flip` 镜像左侧；我们的 4/8 向可复用「只画右侧再镜像 + 对上下向旋转/换行」的规则（10 章 3 向 + 镜像一致）。

### 4.7 许可兼容性矩阵

| 来源/依赖 | 许可 | 与我们（MIT/Apache 目标）兼容 | 义务/注意 |
|---|---|---|---|
| pixelfx 代码与特效 | MIT（Patch 2026 + Hugo Duprez 2026） | 是 | 保留 `LICENSE`/`NOTICE` 版权与许可文本；单个文件若有 "adapted from" 注释应保留；生成物（sheet）作为衍生作品在 credits 注明 |
| Sprite Fusion pixel-art-vfx（上游 25 个） | MIT（官网 FAQ 明示，2026-10-28 博客） | 是 | 同上（Hugo Duprez 2026）；不要照搬其具体作品（AUTHORING 第 9 条：只用技法、设计原创，`AUTHORING.md:194-195`） |
| Hollow Crown `act.js` 思路/代码 | MIT（rehan-remade 2026） | 是 | 若复制代码需版权声明；只借数据规范则写「受其启发」更稳妥 |
| Patch Pixel 字体（`gallery/fonts`） | 非 MIT（Patch 自有） | **否** | 不复制、不打包；用 Fusion Pixel（OFL）等 |
| bevy_hanabi / bevy_enoki / bevy_light_2d / bevy_modern_pixel_camera | MIT 或 MIT/Apache-2.0 | 是 | 版本锁定与替代方案按 X-RA §8；hanabi 仅装饰用途 |
| lyon / cosmic-text / swash / tetra | MIT 或 MIT/Apache-2.0 | 是 | tetra 被动维护；cosmic-text/swash 经 Bevy 文本栈引入 |
| tiny-skia | BSD-3-Clause | 是 | 保留版权/许可；仅作 SVG 图标离线烘焙 |
| bevy / Godot 引擎 | MIT | 是 | 引擎自带声明随依赖分发 |
| pixijs/filters | MIT（`LICENSE` 2013-2025 Mathew Groves, Chad Engler） | 是（代码） | JS 不直接运行；重写 shader 属独立实现，仍建议注明灵感 |
| Shadertoy 作品 | 逐作品（常见 CC BY-NC-SA 3.0） | **多数否** | 仅看思路，不复制代码/参数；如要用须逐条核对许可与商用条款 `[待验证]` |
| 外部素材/字体 | 见 X-AT §3 | 按白名单 CC0/OGA-BY/CC-BY 4.0 | CC-BY-SA/GPL/NC 默认禁 |

### 4.8 工程化与标准化建议（像素单位 / 资产格式 / 测试基准）

1. **像素单位**：定义 `FX 单位 = 1 美术像素 @ 1× 相机缩放`；世界映射 `16 FX px = 1 格 = 4 m`；角色参考高 24 FX px（≈1.5 格）；竖直高度轴 `z` 以 FX px 计，屏幕 `y_screen = y_ground − z`；重力默认 `g_FX = 950 px/s²` 作为「24 px 角色比例」基准，按特效尺寸系数 `s` 线性缩放（`g = 950·s`）`[设计建议，可调]`；地面椭圆压缩 `SY = 0.16–0.26`（贴地环、水波、焦痕）；1 单位 = 1 px 的局部原点=脚底/落点/发射口（与 pixelfx 的 `origin` 约定一致）。所有坐标在输出到屏幕前取整到整像素（`round`），旋转/镜像用像素中心采样。
2. **资产格式（建议 `fx.ron` + 可选 Aseprite JSON）**：
   - `fx.ron` 字段：`id, category, kind: "sheet"|"shader", size:[w,h], origin:[ox,oy], fps, duration, loop, palette:"fire"|[...], layers:["back","front"], anchor:"world"|"tile"|"entity"|"screen", light:{mode:"none"|"baked"|"separate"|"shader", k}, frames:"fx/<id>.png"(sheet), sheet:{columns, frame_rects...} 或 `shader:"fx_<id>"`, act?:{windup,recovery,hits,poses}, budget:{vram_bytes, frame_budget_us}, credit:"pixelfx MIT (Patch, Hugo Duprez)"`。
   - 精灵表默认沿用 Aseprite JSON（`frames[]` + `meta`），`meta.pixelfx` 扩展 `pivot/fps/loop/columns/act` 与可选 `lightImage`；PNG 优先 8 位索引色或 RGBA8，四边留 ≥1 px 透明；`one-shot` 末帧必须为空（或显式 `hold_last`）。
   - 生成器：`tools/fx_index` 从 `fx.ron` 生成 Rust 枚举/注册表与清单（学 `tools/index.mjs` 不让手写清单漂移）；`catalog` 文档同步生成。
3. **测试基准（14 章 + 13 章）**：
   - **L-fx-1 结构**：`fx.ron` 字段合法、引用存在、id 唯一、size≤预算、duration≤12 s、fps 档位（15/30）。
   - **L-fx-2 收尾**：one-shot 在 `t=duration` 画布为空（≤0 不透明像素）；loop 首尾帧差 ≤ max(2×P90 相邻帧差, 12 px)。
   - **L-fx-3 越界**：以 24 px 边距画布检测颜色越界=0、光越界≤阈值（学 `check.mjs:97-133`）。
   - **L-fx-4 色板**：任意 4 色 `palette` 覆盖下不出现未定义颜色（`fit()` 路径）；所有不透明像素 ∈ 该特效声明 ramp（或主盘）或允许的描边色。
   - **L-fx-5 确定性**：同 seed/t/显示时间两次绘制逐字节一致；shader 路径用固定 `t` 渲染两遍 GPU 读回一致（容许 GPU 驱动内一致，不要求跨厂商 `[待验证]`）；特效 RNG 调用不进入模拟流。
   - **L-fx-6 act 校验**：键有序、字段白名单、命中在区间、`stop≤0.3 s`（或按设计）、手/锚点 1/12 s 位移≤阈值、循环首尾≤2 px、900 步内结束（学 `check.mjs:26-70`）。
   - **L-fx-7 性能**：每个特效/每类 shader 记录 P50/P95/最大帧耗时与 GPU 时间；预算按 13 章（例如单特效 ≤0.15 ms CPU/≤0.3 ms GPU `[设计值，待 render-demo 实测]`），在低配机与 2× 画布复测；全屏特效不得叠加多层。
   - **L-fx-8 视觉**：contact sheet（≤16 帧）、12 fps 动作条、并排 compare、截图回归（固定 display_time/seed/相机/档位）；人工按「质量十条」（§5.1）评审，迭代 ≥3 轮。

---

## 5. 像素特效标准清单（pixelfx 可借鉴点）与蓝图建议

### 5.1 像素特效资产标准（建议写入 25 章 / 10 章；可检查条款）

**A. 画面与像素规则**
- A1 1× 可读：在 1× 像素缩放、单帧内有一个清晰焦点；无「散点噪声」塞满形状（`docs/AUTHORING.md:193`）。
- A2 线条与光，不是大色块：`docs/AUTHORING.md:176-178`「lines and light, not fills」；大块饱和色只用于剪影，亮部靠白热芯 + 色带台阶 + 光层。
- A3 硬边无抗锯齿：形状以像素中心采样（Painter `each`）；半透明只允许两种——硬边淡出用 4×4 Bayer 有序抖动、体积烟/雾用真 alpha 软盘；**烟不得用棋盘格**（`docs/AUTHORING.md:182-184`；`painter.js:9-10,46-53,69-77`）。
- A4 色带量化：暗→亮 hue-shift ramp（7–9 阶）；主色索引用 `at()` 不混色，只有光/软体积用 `blend()`（`color.js:42-48`）；任何一个 `palette` 选项必须经 `fit(palette, n)` 重采样后再按固定下标取色（`color.js:37-41`；`check.mjs:152-165`）。
- A5 左上方光源：受击白闪 0.03–0.1 s（1–2 帧白热帧 + 余辉），高光在左上、暗部在右下；地面光池用椭圆 `floorLight`（`fire/_lib.js:225-238`）。
- A6 深度：地板环/水波用倾斜椭圆（`sy 0.16–0.26`），远半在角色后（`drawBack`/`band(..., keep)`）、近半在前（`sim.js:395-406`）。
- A7 字：特效内短英文/数字 ≤ 8 字符用 3×5/5×7 或 Fusion Pixel 12 px，1 px 深描边 + 1 px 右下阴影，整数缩放；不混用矢量抗锯齿字体。

**B. 时间与运动**
- B1 两分类：能写成 `f(t)` 的装饰/循环特效必须做成纯函数（可 scrub、无缝、可 GPU 化）；有粒子物理的一次性特效才用状态模拟，且模拟步长固定 ≥120 Hz 子步或离线烘焙 `[对应当前引擎的固定子步]`（`fx.js:66-69`；`AUTHORING.md:13-45`）。
- B2 无缝循环：只用整周期滚动噪声（`tileNoise`/`tileFbm`）、`loopNoise`、`cycle/looped` 相位粒子、整拍正弦；时间量化 `round(t·3e4)/3e4`。
- B3 一次性收尾：`t=duration` 画布必须为空；单次 0.3–12 s（大多数 0.6–5 s）；复杂大特效 2–4 s 烟尘收尾（`AUTHORING.md:190-192`）。
- B4 相位编排：蓄力/预备 → 释放（1–2 帧白热主帧）→ 扩散 → 持续（闪烁/余烬）→ 衰减/崩解；快攻慢收（`ease.outExpo/outCubic`），不要匀速（`AUTHORING.md:186-192`）。
- B5 运动真实：火花随速度拉长、落地弹跳；碎片翻滚、弹跳、静止、淡出；火上升冷却成烟；落地扬尘；有阻力（快出慢飘）（`AUTHORING.md:184-185`）。
- B6 表演（act）：任何有角色的攻击必须有前摇（反向蓄力）、释放帧剪影变化、命中冻结（0.03–0.2 s，>0.3 s 告警）、过冲回落、恢复；目标有受击后仰/闪白/皮肤；数据化导出 `actTiming`（`AUTHORING.md:71-111`；`act.js:454-466`）。
- B7 帧率：特效 30 fps 采样/导出（可降 15 fps）；角色肢体 12 fps 阶跃 + 位移平滑；与模拟 10 Hz tick 解耦，特效以显示时间驱动。

**C. 确定性与随机**
- C1 特效禁止 `Math.random`/`Date`/系统时钟；一律 `hash(effectSeed, id, tick/index, salt)` 或派生 `Rng`；模拟 RNG 与特效 RNG 分流。
- C2 种子：默认 seed 写入 `fx.ron`；玩家/调试可改 seed；同 seed 同显示时间逐字节一致。
- C3 循环/粒子编号必须可复现：`rng(seed, i)`、`rand(seed, i, wrap(k,m), salt)`，不得依赖遍历顺序以外的全局状态（`math.js:53-99`；`weather/_lib.js:219-224`）。

**D. 资产与性能**
- D1 准入：原始 RGBA 解码 ≤2 MiB 或索引色/降帧 ≤1 MiB、帧数 ≤32、非 16:9 全屏（§4.2 路径 A）；否则走 WGSL 程序化（路径 B）。
- D2 元数据：`size/origin(=pivot)/fps/duration/loop/palette/layers/anchor/light/credit/act`；origin 必须在画布内且为锚点像素；定向朝右、地面 y=0。
- D3 导出：透明 PNG + Aseprite JSON；`meta.pixelfx` 含 `fps/loop/frameSize/pivot/columns/act`；光单独导出或注明「仅暗底」；`one-shot` 末帧空。
- D4 预算：记录单特效 VRAM 估算与单帧耗时；全屏 pass 必须合并；发热特效/天气在低档机降帧或关层（与 10 章 `quality` 档位联动）。
- D5 可读性验收：contact sheet（≤16 帧）+ 12 fps 连续动作条 + 并排 compare + `check` 全绿（把 warn 也当待办）。

### 5.2 对蓝图 10 / 19 / 25 章的建议清单（PF-01…PF-24）

| 编号 | 落点 | 现状（草案/研究稿） | 建议 | 依据 |
|---|---|---|---|---|
| **PF-01** | 10 §5、25 | 只有「单 pass 光照」「GPU 粒子」；没有特效自身的颜色/光分离契约 | 在 10 章新增「特效双通道输出」：`albedo`（硬边色）与 `emissive/light`（加色、HDR 可 >1）在同一光照 pass 合成；禁止二次加色 pass；CPU 烘焙器沿用 `color+light` 两数组 | `fx.js:12-14,100-130`；`port_check.rs` 对拍 |
| **PF-02** | 10 §4、25 | 未规定特效半透明规则 | 写入像素 alpha 规则：硬边淡出=4×4 Bayer 抖动（阈值 `(v+0.5)/16`）；烟/雾/汽=真 alpha 软盘；**烟禁棋盘格**；所有形状像素中心采样、无 AA；`blend` 仅用于体积与光 | `painter.js:9-10,46-77`；`AUTHORING.md:182-184`；`SKILL.md:126` |
| **PF-03** | 10 §7、25 | 主盘 64 色已定，但特效 ramp/换色无规则 | 建立「特效 ramp」子规范：7–9 阶暗→亮 hue-shift；`fit()` 任意长度重采样；`at()` 量化取色、`blend()` 仅光；`fx.ron` 声明 `palette` 引用或内联；允许按品质/群系/阵营覆盖；可参考 pixelfx `PAL` 27 组作为色相偏移样例（不替换主盘） | `color.js:37-80`；`fx.js:38-44` |
| **PF-04** | 10 §3.3、25 | 草案「GPU 粒子，绝对时间直算」较粗 | 明确两分类：**Pure 特效**（时间闭式，装饰/循环/天气，可 scrub 与烘焙）与 **Baked/Stateful 特效**（有限生命周期一次性，离线烘焙或固定子步）；与 RD-18 的「无状态着色器粒子」合并为一条 | `AUTHORING.md:13-45`；`fx.js:63-69`；X-RA RD-18 |
| **PF-05** | 10 §6、12/14 | 有 `hash(worldSeed,…)`，但特效侧随机未规定 | 新增「特效随机规范」：`hash(seed,id,index,salt)` 整数混合 + 派生 RNG；特效流与模拟流独立；禁 `Math.random`/`Date`；循环时间量化 `round(t·3e4)/3e4`；测试加「同 seed 两遍逐字节一致」 | `math.js:53-99`；`weather/rain.js:44`；`check.mjs:166-171,194-199` |
| **PF-06** | 10、25 | 循环特效无无缝度量 | 写入无缝循环三件套（整周期 `tileNoise`/`tileFbm`、`loopNoise`、`cycle` 相位粒子）与验收：首尾帧差 ≤ max(2×相邻帧 P90, 12 px) | `math.js:125-152`；`weather/_lib.js:183-236`；`check.mjs:140-151` |
| **PF-07** | 25 §4.8、10 | Aseprite JSON 已有，缺特效元数据 | 定义 `fx.ron`（id/category/kind/size/origin/fps/duration/loop/palette/layers/anchor/light/act/budget/credit）；origin=pivot；定向朝右、地面 y=0；本地坐标 1 单位=1 美术像素；`act` 字段表 | `AUTHORING.md:46-70`；`fxlib.mjs:222-242`；`act.js:454-466` |
| **PF-08** | 25 §4.2、10 §3.3 | 角色动画默认 10 fps（AT-08） | 区分：**角色/生物帧动画 10 fps**（既有裁决）与 **特效采样/导出 30 fps（可降 15）**；肢体阶跃 12 fps 仅作动作设计参考；特效时长 0.3–12 s，one-shot 末帧为空 | `meta.fps=30`（244/244）；`AUTHORING.md:54-56,190-192`；`act.js:36-51` |
| **PF-09** | 10 §8、25 | 天气视觉在 GAP-12/C-18；未分全屏/局部 | 把 16:9 全屏特效（天气/转场/冲击帧）单列类别：只走 WGSL 全屏 pass（低分辨率 RT，合并为一个天气 pass 多分支），禁止烘焙 sheet；局部特效可烘焙或小 shader | `fxlib.mjs:123-125`（isScreen）；`sheetsize.mjs`（全屏 23 个原始 979 MB） |
| **PF-10** | 10 §7、25 | 美术验收已有 ART 指标 | 增补「特效品质十条」（线条与光、处处有光、半透明体积、真实运动、相位编排、深度、节奏、1× 可读、原创、干净收尾/确定性/预算）；写入评审清单 | `AUTHORING.md:174-196` |
| **PF-11** | 10 §5、25 | 夜/昼与发光关系未细化 | 特效发光强度随环境光/夜度调制（白天降低、夜晚满值）；HDR  emissive 不提前 clamp；烘焙 sheet 的 glow 仅暗底或单独 light 图；避免白天「白边」 | `fx.js:116-126`；`SKILL.md:71-72`；ART-B §3.7 |
| **PF-12** | 14 §、25 §7 | 14 章有截图回归/内容校验，但无特效专用门禁 | 将 `check.mjs` 9 条规则移植为 `fx_check`（结构/meta、禁随机、越界、末帧空、循环缝、色板孔洞、确定性、act、性能），warn 也进 CI 摘要；阈值绑 13 章 | `check.mjs:83-216` |
| **PF-13** | 25 §5、10 §10 | 有截图回归，缺「看运动」的评审工具 | 在美术工具链加 `fx contact`（≤16 帧/全帧）、`fx strip`（12 fps 连续步）、`fx compare`（候选并排）、`fx sheet`（PNG+JSON）；评审以运动为先、≥3 轮迭代 | `render.mjs`、`act.mjs`、`compare.mjs`；`SKILL.md:87-113` |
| **PF-14** | 10 §6、25 §4 | `AnimEvent` 已有；攻击前摇/命中停顿无数据字段 | 在 10 §6 / 25 增补 `FxAct` 数据契约：`windup/recovery/hits[{t,stop,shake,amp,push,skin}]/poses`（可只取时序子集供自研角色），由 05/15 战斗消费；经验值：重击停顿 0.03–0.2 s、>0.3 s 告警；震幅 2 px 量级 | `act.js:454-466`；`AUTHORING.md:71-111`；`check.mjs:40-43` |
| **PF-15** | 10 §6、11 | 未说明 hit-stop 与 10 Hz 模拟关系 | 明确 hit-stop/震屏/顿帧只作用于**表现时钟/相机**，不冻结模拟 tick、不改 `world_hash`；用整数像素抖动；回放/联机下由事件时间戳重放表现 | `act.js:239-252`；D-03/D-04；A-03（10 tick/s） |
| **PF-16** | 10 §3、25 | 图层已有 11 层；特效内部前后层未规定 | 特效内部统一 `back/front` 两层（软粒子/远半环/地面影在 back；实体环/火花/光在 front），与角色绘制交错；地面环/水波 `SY=0.16–0.26` | `fx.js:70-84`；`sim.js:138-141,395-406` |
| **PF-17** | 19 §、10 §8 | 19 章元素仅视觉、A-02；天气视觉 GAP-12 | 给元素→视觉映射表：火→FIRE_RAMP 冷却到烟；烟→三软盘；水波→环叠加坡度着光；雨→四深度层+水洼/皇冠；闪电→中点位移树+多次回击+裂缝余热；熔岩→lava ramp + 地面光池；全部是只读显示函数，不改元素权威 | `sim.js:15-16,188-202`；`ripples.js:33-55`；`rain.js:24-32`；`lightning-strike.js:19-24` |
| **PF-18** | 13 §、10 §9、25 | 纹理预算 64/128 MiB（ART-04/RD-17）；无特效表预算 | 新增「特效表内存估算」：按 `frames·w·h·4` 记账并在 `fx.ron` 写 `vram_bytes`；原始 RGBA >2 MiB 或 >32 帧或 16:9 全屏不烘焙；全库 pixelfx 原始 2.94 GB、单张雨 52.7 MB、核爆 132 MB 作为反例；考虑索引色/降帧/裁剪 | `sheetsize.mjs`；实测 rain PNG 解码 52.73 MB |
| **PF-19** | 25 §4.8、10 §3 | Aseprite 导入格式已定 | 兼容 pixelfx/Aseprite 的 `frames[] + meta`；`meta.pixelfx` 扩展 pivot/fps/loop/columns/act；可选 `lightImage`；帧 `duration` 取 `round(1000/fps)`；`frameTags` 单个 forward | `fxlib.mjs:222-242`；实测 torch/rain JSON |
| **PF-20** | 25 §5.2、10 §7 | 调色板/变体批量导出已有（ART-B） | 特效只画一份、按 `palette` 重着色：为每个特效声明 1 个默认 ramp（7–9 阶），运行时/烘焙时重采样；与 64 色主盘分账（特效 ramp 可超出主盘但须登记） | `color.js:37-44,52-80`；`fx.js:38-44` |
| **PF-21** | 11 §6、10 §7 | 中文 UI 用 Fusion Pixel/Noto；世界内飘字未单列 | 世界内飘字（伤害/暴击/等级/+1）单列为「特效位图字」：3×5/5×7 ASCII 或 Fusion Pixel 12 px，白字+1 px 深描边+右下阴影+整数缩放；不进 `bevy_ui` 布局；中文字符仍走 Fusion Pixel 12 px（若数字含中文） | `font.js:1-2,59-87`；`painter.js:323-339`；`ui/_lib.js:35-107` |
| **PF-22** | 25 §许可、17 参考 | 许可白名单已定（CC0/OGA-BY/CC-BY 4.0） | 增补「MIT 代码/配方来源台账」：pixelfx（Patch+Hugo Duprez）、Sprite Fusion、Hollow Crown 均为 MIT，可作配方/占位素材但须在 `CREDITS` 与 `LICENSES/` 保留版权与 NOTICE；Patch Pixel 字体禁用；生成 sheet 也须署名；Shadertoy 作品默认不可复制 | `LICENSE:1-21`；`NOTICE.md:1-11`；官网 FAQ |
| **PF-23** | 25 §5、20 | 内容注册表由 schema 生成（I-03 建议） | 效仿 `tools/index.mjs`：由 `fx.ron` 自动生成 Rust 注册表、索引与 CATALOG，避免手写清单/计数漂移；CI 校验生成物与源一致 | `tools/index.mjs:11-68`；`README.md:30-54` 计数/目录标记 |
| **PF-24** | 25 §5、13 §8 | 工具链已有 Aseprite/pack_atlas；缺特效作者 CLI | 增 `fx` 子命令族：`new`（模板）、`list`、`render/contact`、`strip`、`sheet`、`check`、`compare`；用显示时钟固定输出，帧号/时间写进标题便于评审；可选 Light 图导出 | `new.mjs`、`render.mjs`、`act.mjs`、`sheet.mjs`、`compare.mjs`、`check.mjs` |

### 5.3 对第 10 章《渲染与像素美术》的具体建议

1. 在 §3（分层合成）补 PF-01/PF-16：特效双通道（albedo+emissive）与 back/front 层；把「特效光」纳入单 pass 光照的同一 SSBO/材质参数，而不是另起加色 pass。
2. 在 §4（像素完美/LOD）补 PF-02/PF-06/PF-07：像素中心采样、Bayer 抖动、无 AA；循环特效无缝度量；特效本地坐标/锚点（origin=pivot）、地面环压缩；在缩放档切换时特效按档位降帧/关层（高倍率特效不必 30 fps）。
3. 在 §5（光照/昼夜/天气）补 PF-11/PF-17：白天/夜晚对 `lightK` 的调制；天气效果的元素状态→视觉映射表（与 19 章共享）；全屏天气作为单 pass 程序化 shader 的接口（参数：视图矩形、显示时间、天气强度 0–1、风向、种子）。
4. 在 §6（动画与事件帧）补 PF-08/PF-14/PF-15：特效时间轴以显示时钟为准；`FxAct` 数据契约与 `AnimEvent` 并列；hit-stop/震屏在表现层（整数像素），不冻结模拟。
5. 在 §9（缓存/预算/截图回归）补 PF-18/PF-12：特效 VRAM 记账口径 `frames·w·h·4` 与准入阈值；`fx_check` 门禁；截图回归固定 `display_time` 与特效 seed。
6. 在 §10（实施顺序）建议顺序：先 `fx_check` 与 `fx.ron` schema → 再 5 个 WGSL 特效（雨、雪/雾、火、水波、雷击）→ 再烘焙小 one-shot → 最后转场/状态与飘字。

### 5.4 对第 19 章《元素与网格物理》的具体建议

- 19 章定位为模拟/稀疏元素层，pixelfx 不提供任何模拟权威，**只能做视觉映射**（与 A-02「GPU 仅视觉」一致）。建议在 19 章新增「元素视觉只读接口」小节：`ElemVisual { kind, phase 0..1, intensity 0..1, dir, temp_idx } → FxVisual`，明确「渲染不得写 `ElemChunk`/`Burns`/`water`」。
- 映射表直接引用 PF-17：火/熔岩→FIRE_RAMP/LAVA ramp 冷却；烟/蒸汽→三软盘；水波→环坡度着光；雨/雪→全屏 pass；闪电/雷击→事件触发折线（由 21 章 `Hazard`/神力触发，不由元素层每 tick 生成）；酸/毒→poison ramp + 气泡；灰/焦痕→decal 覆盖层。所有效果只依赖 `phase`/`intensity`/`display_time`/`seed`，保证同快照同显示时间逐字节可复现（供截图回归与回放）。
- 19 章基准测试可加「视觉开销不计入 sim 预算」的说明：元素层 CPU 预算是模拟成本（0.5–0.6 ms 等，按 PERF_BUDGET），特效渲染成本归 10/13 章；避免把「每活跃火格一个 shader」写进模拟预算。
- 若 19 章后期要做 GPU 元素视觉，建议把「活跃格」按 32×32 块聚合成 tile quad（类似 pixelfx 对同类小图画在一个 canvas 的做法），而非每格一个材质 `[推断]`。

### 5.5 对第 25 章《美术素材规格与像素动画管线》的具体建议

- 把 §5.1 的 A/B/C/D 四组条款作为「像素特效规范」新增小节（建议 §4.x 与 §5.x）；把 PF-07/PF-19/PF-22/PF-23/PF-24 落到 `fx.ron`、Aseprite JSON 扩展、许可台账、生成器与 `fx` CLI。
- 在第 25 章种子（`ART_CONTENT_PIPELINE_PLAN.md`）的 T0–T3 资产分级之外，新增「特效资产分级」：T0 核心战斗/神力 20–30 个（斩击/受击/火/雷/雨/雪/雾/转场/飘字）、T1 天气与自然灾害、T2 装饰；每个列 `kind(sheet|shader)、size、frames、vram、来源(MIT/自研)、credit`。pixelfx 仅作原型/参考来源或少量 MIT 占位（须署名），不整体纳入。
- 许可：在 `LICENSES/` 增加 `pixelfx-MIT.txt`（含 Patch + Hugo Duprez 版权行）与 `NOTICE-pixelfx.md`（含 Hollow Crown）；CREDITS 中列出「配方受 pixelfx/Sprite Fusion/Hollow Crown 启发」，并明确 Patch Pixel 字体未使用。若二次分发烘焙 sheet，附同一许可文本。
- 验收：ART-T 系列里加 `ART-T-FX01…` 对应 L-fx-1…8（§4.8），并把 contact sheet/12 fps strip 评审写进流程（≥3 轮）。

### 5.6 开放问题（Q-PX）

1. **Q-PX-01（10/19/21）**：首批 WGSL 特效 shader 选哪 5 个？建议：雨/雪/雾（天气，合并 1 个 pass）、火/熔岩（元素视觉）、水波/水花（元素视觉）、雷击（神力/灾害）、CRT/wipe 转场。需 `render-demo` 实测每项 GPU 时间与过绘。
2. **Q-PX-02（25/13）**：烘焙 sheet 准入阈值（2 MiB/32 帧）是否采纳？还是全部走 shader？需按 T0 清单核算并回填 `PERF_BUDGET` 的纹理预算细目。
3. **Q-PX-03（10/25）**：俯视 3/4 下「高度轴」与重力系数如何标准化（1 高度 px=1 屏幕 px？g=950·s？），以及 16 px/格下角色 24 px 高与 pixelfx 24×38 假人的比例换算，需在 10 章坐标系小节定稿。
4. **Q-PX-04（10/19）**：特效 emissive 与单 pass 光照/昼夜的接线方式（SSBO 自发光项 vs 材质 emissive 通道 vs 半分辨率光图），需在 `render-demo` 里 A/B。
5. **Q-PX-05（10/05/15）**：hit-stop 采用表现时钟冻结（推荐）还是不做？冻结是否影响回放同步/联机（D-04 锁步）需 05/15 章确认：表现冻结不进 tick 与 `world_hash`。
6. **Q-PX-06（13/14）**：`fx_check` 的 warn 是否阻断 CI？性能阈值如何按档位/硬件设定？建议首版：error 阻断、warn 记入基线表并每周清零。
7. **Q-PX-07（25）**：Demo 阶段是否允许直接使用 pixelfx 的少量 MIT 特效（如 sword-slash、fire/torch、lightning-strike）作为占位，待自研替换？若允许，需在 CREDITS 标注并在 25 章列「临时素材清单」。
8. **Q-PX-08（10/19）**：pixelfx 的 `onBody` 像素重投影（状态跟随动作）我们不采用，但状态特效如何跟随 2D 多向角色（遮罩/锚点/换色）？建议 25 章定义「状态特效锚点表」（头/肩/脚/全身）与 shader 白闪/染色，避免重造 3D 骨架。
9. **Q-PX-09（12/14）**：跨平台确定性——pixelfx 只验证同进程；我们若用 Rust CPU 烘焙器，浮点三角函数（sin/exp）跨平台差异是否影响烘焙输出？建议烘焙在 CI 单平台产出并入库哈希，运行时不再烘焙 `[推断]`。
10. **Q-PX-10（17/25）**：是否跟踪 pixelfx 后续版本（当前 0.3.1、无 release、48 天内 13k star）？建议只 pin commit `5294518` 作为素材/配方参考快照，不建立版本依赖。

---

## 6. 证据锚点索引（关键 66 条，均已回读）

**仓库与元数据**
1. `repos/ext-pixelfx/package.json:2-22` — name/version 0.3.1/type module/license MIT/engines node>=18/exports/devDeps esbuild。
2. `repos/ext-pixelfx/LICENSE:1-3` — MIT，Copyright (c) 2026 Patch；Copyright (c) 2026 Hugo Duprez。
3. `repos/ext-pixelfx/NOTICE.md:3-11` — Hugo Duprez（Sprite Fusion）、Hollow Crown（rehan-remade）、Patch Pixel 字体例外。
4. `repos/ext-pixelfx/README.md:7-26` — 244 特效、无图片、Claude Code skill、Hugo Duprez 方法来源。
5. `repos/ext-pixelfx/README.md:60-98` — 浏览器用法、精灵表用法（`node tools/render.mjs ice/frost-nova --sheet`）、palette 选项。
6. `repos/ext-pixelfx/README.md:200-215` — 「how it works」：纯/模拟、两缓冲、seed、本地空间、骨架、与 Sprite Fusion 同帧形状。
7. `repos/ext-pixelfx/README.md:217-221` — MIT 许可与非 MIT 字体说明。
8. `repos/ext-pixelfx/docs/CATALOG.md:3-5` — 244 effects in 21 categories。
9. `repos/ext-pixelfx/.github/workflows/gallery.yml:14-26` — CI：npm ci → check.mjs → build-gallery → Pages。
10. `repos/ext-pixelfx/.claude-plugin/plugin.json:1-15` — 插件描述（20 categories 文案与 CATALOG 21 类的差异，不影响库）。

**核心契约**
11. `repos/ext-pixelfx/src/core/fx.js:12-19` — createFrame/clearFrame，color+light 两个 Uint32Array。
12. `repos/ext-pixelfx/src/core/fx.js:29-44` — FADE=0.3、resolveOptions、ramp 重采样、stockActor 注入。
13. `repos/ext-pixelfx/src/core/fx.js:51-93` — createFx：120 Hz 子步、place/fade/lightK、loop 取模、drawBack/draw 分层、stop/done。
14. `repos/ext-pixelfx/src/core/fx.js:100-130` — composite 公式（颜色 over 背景 + light 加色/透明预乘）。
15. `repos/ext-pixelfx/src/core/painter.js:9-10` — 4×4 Bayer 阈值 `(v+0.5)/16`。
16. `repos/ext-pixelfx/src/core/painter.js:30-43` — place/toX/toY/fromX/fromY/cellX/cellY（整像素格变换）。
17. `repos/ext-pixelfx/src/core/painter.js:46-77` — put（抖动/不擦 0）、add（加光）、blendPx（真 alpha over）。
18. `repos/ext-pixelfx/src/core/painter.js:104-135` — each（像素中心逆变换采样）与 shade（逐像素回调 out.c/a/l/k）。
19. `repos/ext-pixelfx/src/core/painter.js:253-296` — glow/glowLine/glowRing 的 `f=1-sqrt(d)`、`f*f*k` 衰减。
20. `repos/ext-pixelfx/src/core/painter.js:323-339` — text/measure（mini/big、outline、shadow、align、scale）。
21. `repos/ext-pixelfx/src/core/color.js:37-48` — fit/at/blend（重采样、量化、仅光混合）。
22. `repos/ext-pixelfx/src/core/color.js:52-80` — PAL 27 组 hue-shift 色带。
23. `repos/ext-pixelfx/src/core/math.js:53-99` — hash/rand/mulberry32 Rng/rng。
24. `repos/ext-pixelfx/src/core/math.js:125-152` — tileNoise/tileFbm/loopNoise。
25. `repos/ext-pixelfx/src/core/particles.js:10-55` — fly/flyV 闭式阻力解、burst/cycle/stream。

**模拟与配方**
26. `repos/ext-pixelfx/src/core/sim.js:10-23` — GRAVITY=950、FIRE_RAMP/SMOKE_RAMP、P 12 种、PF 3 标志。
27. `repos/ext-pixelfx/src/core/sim.js:41-137` — spawn 字段与逐类物理公式。
28. `repos/ext-pixelfx/src/core/sim.js:138-235` — 逐类绘制（SPARK 拉伸、FIRE 冷却色带、SMOKE 三软盘、VAPOUR/DUST）。
29. `repos/ext-pixelfx/src/core/sim.js:242-276` — Blazes 余火发射（6+16·intensity/s、6% ember）。
30. `repos/ext-pixelfx/src/core/sim.js:285-360` — Bits 碎片（SHARD/CHUNK/DRIP）与 Lights。
31. `repos/ext-pixelfx/src/core/sim.js:362-442` — sparkle/flare/band（sy=0.16，keep）/crystal。
32. `repos/ext-pixelfx/src/core/shapes.js:9-33` — bolt 中点位移（jag=0.22、depth=5）与 forks。
33. `repos/ext-pixelfx/src/fx/fire/_lib.js:47-76,124-136` — flameTongue 分层与 firePuff 冷却。
34. `repos/ext-pixelfx/src/fx/fire/campfire.js:98-187` — 营火闭环合成（11 舌、looped 烟/焰/火星、4 glow + floorLight）。
35. `repos/ext-pixelfx/src/fx/water/ripples.js:17-55` — 环半径/强度、坡度叠加与像素着光（SY=0.26）。
36. `repos/ext-pixelfx/src/fx/weather/rain.js:24-32,44,64-97` — 四层雨参数、t 量化、层循环/阵风/水洼/皇冠。
37. `repos/ext-pixelfx/src/fx/weather/_lib.js:63-160,183-236` — pass/rows 全屏软件着色器、field/sample 烘焙噪声、trips、tree、crown/splash。
38. `repos/ext-pixelfx/src/fx/weather/storm.js:1-60` — 风暴云内闪电/先导/双回击/片状闪电时间常量。
39. `repos/ext-pixelfx/src/fx/lightning/lightning-strike.js:19-24,95-113,115-258` — 雷击时间线、FLICK、先导、回击、裂缝、余热。
40. `repos/ext-pixelfx/src/fx/transitions/crt-off.js:16-27,29-87` — CRT 关机/开机时间轴与扫描线/余辉。
41. `repos/ext-pixelfx/src/fx/status/burning.js:27-38,74-133` — onBody 状态、actorAlpha 白帧、0.6 s tick、焦痕、热点火舌。

**Act 与骨架**
42. `repos/ext-pixelfx/src/core/act.js:36-51` — poseAt 12 fps 步进 + 位移平滑 + snap。
43. `repos/ext-pixelfx/src/core/act.js:111-163` — Target 弹簧（-60θ-3.4ω）、SKINS、稻草。
44. `repos/ext-pixelfx/src/core/act.js:208-301` — createAct：span、stop 冻结、hits、shake 公式、dust、ghost、呼吸。
45. `repos/ext-pixelfx/src/core/act.js:303-435` — draw 顺序、onBody 重投影（NEAREST/carry/shiftOf）。
46. `repos/ext-pixelfx/src/core/act.js:454-466` — actTiming 纯数据导出。
47. `repos/ext-pixelfx/src/core/rig.js:37-53,67-137` — 身体尺寸 M、2-bone IK、solve（胸朝向/骨盆下沉/持械极向量）。
48. `repos/ext-pixelfx/src/core/rig.js:140-158,355-428` — z-buffer 网格、4 档平涂/墨线/轮廓、srcFor 站立映射。
49. `repos/ext-pixelfx/src/core/actor.js:39-78,104-108` — HERO2 24×38 与 stockActor。
50. `repos/ext-pixelfx/src/core/chain.js:10-46` — chain/cue 与 shiftKeys/shiftHits。

**工具与文档**
51. `repos/ext-pixelfx/tools/check.mjs:83-216` — meta/act/spill/末帧/循环缝/色板/确定性/慢帧规则与退出码。
52. `repos/ext-pixelfx/tools/lib/fxlib.mjs:54-143,222-262` — renderFrames/renderAct/edgeFade/spriteSheet/writeVideo。
53. `repos/ext-pixelfx/tools/act.mjs:20-58` — 12 fps 动作条与 act sheet。
54. `repos/ext-pixelfx/tools/index.mjs:11-68` — 自动生成注册表/CATALOG/README 计数。
55. `repos/ext-pixelfx/docs/AUTHORING.md:13-70,71-125,172-214` — 两分类、契约、acts、质量十条、方法。
56. `repos/ext-pixelfx/skills/pixelfx/SKILL.md:39-85,87-144` — 接入游戏、`meta.pixelfx` 导出、act 用法、原生移植建议（保留两缓冲/Bayer/ramp）。

**外部来源（抓取 2026-12-17）**
57. https://www.spritefusion.com/pixel-art-vfx — 「Open Source Pixel Art VFX for your game」，25 free effects，FAQ「open source under the MIT license」。
58. https://www.spritefusion.com/blog/how-to-make-good-pixel-art-effects-with-claude — Hugo Duprez，2026-10-28，「Code is clay / Trust your eyes / references」。
59. https://github.com/rehan-remade/hollow-crown — MIT，2026-09-24 创建；README：技能循环「straw training dummy that actually reacts」「hitstop, per-row shear wobble on the dummy」。
60. https://github.com/djeedai/bevy_hanabi — 1,464 star；crates.io 0.20.0（2026-11-01，MIT OR Apache-2.0）；X-RA §4.4（无碰撞、wasm 仅 WebGPU）。
61. https://crates.io/api/v1/crates/{lyon,tiny-skia,cosmic-text,swash,tetra,bevy_enoki,bevy_modern_pixel_camera,bevy_light_2d,bevy_ecs_tilemap,bevy_pixel_camera} — 版本/更新日/许可（见 §3.1）。
62. https://github.com/17cupsofcoffee/tetra — README：SDL + OpenGL 3.2；passively maintained since January 2022。
63. https://github.com/linebender/tiny-skia — README：CPU only Skia subset，no text，「more of a research project」。
64. https://github.com/pixijs/filters — 1,170 star；LICENSE MIT；README:41-95 滤镜列表（CRT/Glitch/Pixelate/Shockwave/Bloom/Displacement）。
65. https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/canvas_item_shader.html、.../2d/particle_systems_2d.html、.../classes/class_gpuparticles2d.html — HTTP 200；Godot MIT。
66. https://github.com/patch-gg/pixelfx（HTML 元数据）— createdAt 2026-10-30T06:43:25Z、stargazerCount 13103、forksCount 1629、isFork=false。

---

## 7. 原型、实验与附件（`prototype/pixelfx-demo/`）

| 文件 | 内容 | 结论 |
|---|---|---|
| `bench.mjs` / `bench-out.txt` | 库存统计（244：loop 108/once 136；pure 112/sim 132；act 73；actor 73；drawBack 66；fps 全 30；宽度分布 <120:63、120–199:88、200–319:63、≥320:30）；21 个代表特效逐帧 update/draw/composite 耗时；4 个 act 整段耗时；composite 样本与 Bayer 行 | 见 §1.11；全屏 CPU 2–4 ms，核爆 5 ms 中位/15.6 P95 |
| `sheetsize.mjs` | 按 meta 估算 244 个特效 1× 原始 RGBA 精灵表体积 | 总 2,937.9 MB，均值 12.04 MB；>10 MB 76 个；全屏 23 个共 979.3 MB；最大 nuke 132.32 MB |
| `check-all.log` | `node tools/check.mjs` 全量输出（warn 4 条 + 汇总） | 244 pass / 0 fail / 4 warn；3m57.7s；exit 0 |
| `port_check.rs` / `port_check.exe` / `port_check.out` | Rust 1.100.1 复写 composite 与 Bayer，与 JS 对拍 | 输出一致：`[255,102,51,255]`、`1010` |
| `filters-README.md`、`sf-blog.html` / `sf-blog.txt` | 外部摘录（pixi-filters README；Sprite Fusion 博客正文） | 引用来源 |

**复现命令**（Git Bash，cwd=`E:/新worldbox项目调查/参考项目`）：
```bash
cd repos/ext-pixelfx
node tools/check.mjs                       # 全量门禁（约 4 分钟）
node tools/render.mjs fire/torch --sheet   # 单特效 contact + 透明 sheet + JSON
node tools/act.mjs melee/sword-slash --sheet
node tools/sheets.mjs fire                 # 按类导出
cd ../..
node prototype/pixelfx-demo/bench.mjs
node prototype/pixelfx-demo/sheetsize.mjs
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'
cd prototype/pixelfx-demo && rustc -O port_check.rs -o port_check.exe && ./port_check.exe
```

---

## 结语（三句话）

1. pixelfx 是「把像素艺术特效写成代码」的 MIT 配方库与工作流范本，不是文本/UI 引擎；它最值钱的是两缓冲帧契约、确定性闭环数学、`act` 编排数据与 `check.mjs` 式门禁，而不是 244 个 JS 特效本身。
2. 对我们的运行时：**不引依赖、不全量搬素材**；全屏天气/转场/大场面用 WGSL 无状态 pass，小画布 one-shot 按 2 MiB/32 帧准入烘焙，配方与参数（火舌、水波坡度、雨层、雷击时间线、CRT 转轴）以 MIT 署名方式移植。
3. 对蓝图：把 PF-01…PF-24 吸收进 10/19/25 章，用「显示时钟 + 派生 RNG + back/front 分层 + color/emissive 双通道 + 末帧空/循环缝/确定性门禁」统一我们未来的像素特效系统；hit-stop 只在表现层，不碰 10 Hz 模拟与回滚确定性。
