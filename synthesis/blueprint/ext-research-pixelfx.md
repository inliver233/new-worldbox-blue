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
| 规模 | 313 个文件；282 个 `.js` + 13 个 `.mjs`；`src/core` 16 文件 2,646 行；`src/fx` 41,224 行（244 特效 + 21 个 `_lib.js` + 自动生成的 `index.js`）；`tools` 约 700 行；`docs` 766 行；`gallery/app.js` 337 行；全库 JS 约 45,752 行；仓库 38 MB（其中 docs 的 GIF 约 12 MB） | `find`/`wc -l` 实测（2026-12-17） |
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
| `tools/sheets.mjs` | 全库或指定分类导出 `sheets/<cat>/<name>.png|json` 与 `index.json` | `sheets.mjs:12-24` |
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
