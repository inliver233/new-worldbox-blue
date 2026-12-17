# Agent Note: CPU 元胞自动机与 GPU 稳定流体通过每格 4 字节 Wind 缓冲双向耦合

Status: implemented

## Problem

落沙玩法既需要离散的元胞规则（沙/水/火/植物等），也需要连续的环境效果：风把灰尘和火吹动、火与油产生上升烟柱和压力、爆炸在局部推开风场、烟雾在屏幕上呈现。把这些全部放进 CPU 会拖慢 90k 格的规则循环；把元胞规则搬上 GPU 又难以表达 17 种元素的复杂状态机与分支。需要把“离散规则”与“连续场”分给合适的硬件，同时让两者每帧交换的信息足够小、实现足够简单。

## Decision

项目把连续场（速度、压力、烟密度）交给 GPU 上的稳定流体求解器（改编自 WebGL-Fluid-Simulation，`js/fluid.js:1-21`），把离散规则留在 Rust→WASM；两者只通过 WASM 线性内存里的两个 `Vec<Wind>` 交换，每格 4 字节：

- `Wind { dx: u8, dy: u8, pressure: u8, density: u8 }`（`crate/src/lib.rs:18-26`）；`Universe.winds` 是 GPU→CPU 回写，`Universe.burns` 是 CPU→GPU 源项，初值全零（`crate/src/lib.rs:305-321`）。
- 规则通过 `set_fluid(Wind)` 写 `burns[idx]`（`crate/src/lib.rs:114-118`），通过 `get_fluid()` 读 `winds[idx]`（`:109-113`）。`burns` 在规则 pass 轮到每格时先清零，再由规则写入（`crate/src/lib.rs:213-226`）。
- CPU→GPU：`fluid.update()` 每帧把 `burnsData` 与 `cellsData` 用 `texImage2D(..., RGBA, UNSIGNED_BYTE)` 上传为纹理（`js/fluid.js:595-619`）。着色器消费语义固定：`advection.glsl:13-18` 把 `uWind.w` 加到烟密度（`>0.99` 归零）；`clear.glsl:8-11` 把 `uWind.z` 乘 512 再平方后作为压力源；`gradientSubtract.glsl:24-26` 把 `uWind.xy` 以 `velocity.yx += wind * -25.0` 加入速度；`gradientSubtract.glsl:28-38` 用 `uCells.r` 的物种 id 做边界（Wall=1/Cloner=5 速度清零，Empty/Gas/Fire 不衰减，其余乘 0.95）。
- GPU→CPU：`velocityOut.glsl:8-15` 把 `(vx, vy, p)` 限幅到 ±250、除以 500 再加 0.5 编码进 RGBA8；`js/fluid.js:801-814` 用 `readPixels` 写入 `winds`（WebGL2 非 iOS 走 PBO + `fenceSync`/`clientWaitSync`/`getBufferSubData` 异步路径，WebGL1/iOS 同步写入）。`blow_wind` 解码为 `wx = wind.dy - 126; wy = wind.dx - 126`（`crate/src/lib.rs:399-400`）并按物种阈值表（`crate/src/lib.rs:362-397`）移动元胞。
- 具体反应源项：Fire 写 `Wind{dy:150, pressure:1, density:120}`（`crate/src/species.rs:598-603`）；Lava 写 `{dy:10, pressure:0, density:60}`（`species.rs:633-638`）；Oil 写 `{dy:10, pressure:10, density:180}`（`species.rs:309-314`）；Wood 遇水写 `density:220`（`species.rs:735-740`）；Dust 爆炸写 `{pressure:80, density:5}`（`species.rs:106-111`）；Fire 引燃 Gas/Dust 写 `{pressure:80, density:40}`（`species.rs:615-620`）。

## Alternatives considered

- **纯 CPU 用网格场解风/烟/压力** — 最强论据：无需 WebGL 浮点纹理、无 GPU/CPU 同步延迟、确定性更好、可存档。未采用的原因：压力 Jacobi 迭代（25 次/帧 × 90k 格）与多 pass 平流在 CPU 上代价高，且会与元胞 tick 争抢单线程时间；GPU 流体的多 pass 渲染管线是现成可移植代码。
- **纯 GPU 元胞自动机（片元着色器实现全部规则）** — 最强论据：零 CPU-GPU 同步，可轻松扩到更大网格。未采用的原因：17 种元素的状态机（燃烧链、种子生长、火箭弹道、克隆目标）在 GLSL 中极难维护；规则需要读写邻域并“写后即跳过”，GPU 的并行写有竞态；且存档/调试困难。
- **每帧回传完整速度场/压力场（每格多于 4 字节）** — 最强论据：CPU 规则可直接获得精确风速/压力，无需 `-126`/`120` 这类字节阈值。未采用的原因：回读带宽与编码复杂度上升；4 字节 `Wind` 已经够表达“风 + 压力 + 烟源”，且回写只需一次 RGBA8 `readPixels`。代价是精度只有 8 位、静压零偏与规则阈值口径需要小心对齐（见 Consequences）。

## Consequences

- **收益**：接口窄且稳定（每格 4 字节、两个 `Vec<Wind>`）；火/油/熔岩的烟、压力、上升风由物理求解器自动产生，无需 VFX 脚本；Wall/Cloner 自动成为风场障碍；GPU 求解与 CPU 规则各自演进互不依赖内部实现。
- **代价与已知上限**：默认路径上风/压存在约 1–2 帧延迟（GPU 回读 1 帧 + `burns` 上传后下帧才影响 `winds`），压力/Dust/Stone/Ice 的 `>120` 判定读的是上帧 GPU 结果；`get_fluid` 读 `winds` 而 `set_fluid` 写 `burns`，同 tick 内写入后立刻读取读不到；`velocityOut` 静压 `p=0` 编码为 0.5（约 127/128 字节），而规则以绝对字节 `>120` 判断，按编码推算静息时也可能成立（需运行时核验，见 `reports/21-sandspiel/APPENDIX.md` §G）；`-250..250/500+0.5`、`-126`、`-25`、`512²`、`0.99` 均为无注释魔法数，且 `gradientSubtract.glsl:26` 自认“probably wrong for X”；`burns`/`cells` 纹理以 RG16F 创建却按 RGBA8 上传，WebGL2 下存在格式不匹配风险（`js/fluid.js:354-371,595-619`）；`winds.density` 恒为 0（`velocityOut` 输出 A=0）。
- **重访信号**：若需确定性回放/多人同步，应把 GPU 回读纳入存档（或改用 CPU 场）；若需要更高精度压力，应改为 signed 16 位编码并重写阈值；若把 `burns`/`cells` 纹理格式修正为 RGBA8，应同步验证 `gradientSubtract.glsl` 对 `uCells.r` 的采样。
