# 21-sandspiel GPU 流体管线精读（DEEP_DIVE_FLUID）

> 锚点相对 `repos/21-sandspiel`；聚焦 `js/fluid.js`（1009 行）+ `js/glsl/*.glsl`。与 `REPORT.md` §8、`APPENDIX.md` §A.5/§B 配套。

## 1. 初始化与能力探测（`js/fluid.js:47-300`）

1. 画布尺寸 = 世界尺寸：`canvas.width = universe.width(); canvas.height = universe.height()`（`fluid.js:48-49`）→ 300×300。
2. 默认配置（`fluid.js:50-58`）：`TEXTURE_DOWNSAMPLE:0`、`DENSITY_DISSIPATION:0.98`、`VELOCITY_DISSIPATION:0.99`、`PRESSURE_DISSIPATION:0.8`、`PRESSURE_ITERATIONS:25`、`CURL:15`、`SPLAT_RADIUS:0.005`；`dat.GUI` 可实时调（`195-224`，`gui.close()`）。
3. `getWebGLContext(canvas)`（`81-141`）：
   - 上下文参数：`alpha:false, depth:false, stencil:false, antialias:false, preserveDrawingBuffer:false`（`82-88`）；
   - 先 `webgl2`，失败退 `webgl`/`experimental-webgl`（`90-95`）；
   - WebGL2：`EXT_color_buffer_float` + `OES_texture_float_linear`；WebGL1：`OES_texture_half_float` + `OES_texture_half_float_linear`（`97-105`）；
   - `halfFloatTexType = HALF_FLOAT`（WebGL2）或 `HALF_FLOAT_OES`（WebGL1）（`109-111`）；
   - 格式：WebGL2 尝试 `RGBA16F/RGBA`、`RG16F/RG`、`R16F/RED`；WebGL1 全部退化为 `RGBA/RGBA`（`116-129`）。
4. `getSupportedFormat`（`143-159`）：若 `supportRenderTextureFormat` 失败，按 `R16F → RG16F → RGBA16F` 逐级回退，全失败返回 `null`。`supportRenderTextureFormat`（`161-193`）创建 4×4 纹理+FBO 检查 `FRAMEBUFFER_COMPLETE`。
5. 着色器编译：`compileShaders(gl)`（`js/fluidShaders.js:16-75`）编译 12 个着色器：`baseVertex`（顶点）、`clear`、`display`、`splat`、`advection`、`advectionManualFiltering`、`divergence`、`curl`、`vorticity`、`pressure`、`gradientSubtract`、`velocityOut`。
6. `GLProgram`（`fluid.js:239-267`）：创建/链接 program，遍历 `ACTIVE_UNIFORMS` 缓存 `uniformName → location`。
7. `initFramebuffers()`（`300-381`）：
   - `texWidth = gl.drawingBufferWidth >> TEXTURE_DOWNSAMPLE`、`texHeight = ...`（`301-302`）；
   - 创建：`velocity`（DoubleFBO, RG, LINEAR）、`density`（DoubleFBO, RGBA, LINEAR）、`divergence`（R, NEAREST）、`curl`（R, NEAREST）、`pressure`（DoubleFBO, R, NEAREST）、`burns`（RG, LINEAR）、`cells`（RG, LINEAR）、`velocityOut`（RGBA/UNSIGNED_BYTE, LINEAR）（`309-380`）；每个 FBO 分配固定纹理单元 id（0..10）用于绑定（`383-417`），`viewport` 并 `clear`。
8. `blit`（`441-472`）：全屏四边形 `[-1,-1,-1,1,1,1,1,-1]` + EBO `[0,1,2,0,2,3]`；WebGL2 非 iOS 时额外分配 PBO `Uint8Array(width*height*4)`（`455-463`）。
9. WASM 视图（`478-494`）：`winds`、`burnsData`、`cellsData` 各 `Uint8Array(memory.buffer, ptr, W*H*4)`；因 `memory.buffer` 可能增长 detach，`update()` 每帧重建（`545-554`）。
10. `reset()`（`496-540`）：用 `clearProgram`（`value=0`）对 `density`、`pressure`、`velocity` 各做一次 `blit(write)+swap`，把当前读缓冲清零。

## 2. 逐 pass 细节（`js/fluid.js:544-868`）

| # | 绑定程序 | 纹理单元/Uniform | 数学/说明 | 目标 |
|---:|---|---|---|---|
| 0 | — | `dt = min((Date.now()-lastTime)/1000, 0.016)`；`gl.viewport(0,0,texWidth,texHeight)` | 真实时间步，截断 | — |
| 1 | `advectionProgram` | `uVelocity=velocity.read[0]`、`uSource=velocity.read[0]`、`texelSize=1/tex`、`dt`、`dissipation=0.99` | 速度自平流（半拉格朗日） | `velocity.write→swap` |
| 2 | — | `burns[0] ← texImage2D(RGBA,UNSIGNED_BYTE,burnsData)`；`cells[0] ← ...cellsData` | 上传 CPU 源项；注意纹理创建为 RG 格式（§4 风险） | 纹理更新 |
| 3 | `advectionProgram`（沿用 #1 的 dt/texelSize） | `uWind=burns[0]`、`uVelocity=velocity.read`、`uSource=density.read`、`dissipation=0.98` | 密度平流 + `smoke = uWind.w`（>0.99→0） | `density.write→swap` |
| 4 | `splatProgram` | 仅 `pointer.moved && window.UI.state.selectedElement < 0`：速度 splat `point=(y/H, x/W)`、`color=(dy,dx,1)`、`radius=(size+1)/600`、`aspectRatio=W/H`；密度 splat `color=[1,1,0.8]` | 高斯 `exp(-dot(p,p)/radius)` 叠加 | velocity / density 各 swap |
| 5 | `curlProgram` | `uVelocity=velocity.read`、`texelSize` | `ω = R - L - T + B` | `curl` |
| 6 | `vorticityProgram` | `uVelocity`、`uCurl=curl`、`curl=15`、`dt` | 涡旋约束 `force = (|T|-|B|,0) * curl*C / (|force|+1e-5)` | `velocity.write→swap` |
| 7 | `divergenceProgram` | `uVelocity`、`texelSize` | `div = 0.5*(R-L+T-B)`，越界 uv 夹取并乘 -1 | `divergence` |
| 8 | `clearProgram` | `uWind=burns[0]`（`.z` 压力源）、`uTexture=pressure.read`、`value=0.8` | `out = 0.8*(pressure + (z*512)²)` | `pressure.write→swap` |
| 9 | `pressureProgram` ×25 | `uDivergence=divergence`、`uPressure=pressure`（循环中每次 `bindTexture(pressure.read); blit(pressure.write); swap()`） | Jacobi：`p=(L+R+B+T-div)*0.25`，边界 `boundary()` 夹取 | `pressure` |
| 10 | `velocityOutProgram` | `uTexture=velocity.read`、`uPressure=pressure.read` | `v=rg, p=r; clamp(±250); /500; +0.5` → RGBA8 | `velocityOut` |
| 11 | — | WebGL1/iOS：`readPixels(0,0,W,H,RGBA,UNSIGNED_BYTE,winds)`；WebGL2：PBO 路径（见 §3） | 回写 WASM `winds` | — |
| 12 | `gradientSubtractProgram` | `uWind=burns[0]`、`uPressure=pressure.read`、`uVelocity=velocity.read`、`uCells=cells[0]`、`texelSize` | `v -= (R-L,T-B)`；`v.yx += wind*-25`；按 `uCells.r` 物种 id 做边界/阻尼 | `velocity.write→swap` |
| 13 | `displayProgram` | `gl.viewport(0,0,drawingBufferWidth,drawingBufferHeight)`；`uTexture=density.read` | 烟雾反相暗色叠加并旋转采样 | 默认帧缓冲 |

> 顺序注意：`gradientSubtract` 在 `velocityOut` 之后执行，因此回读给 CPU 的风/压是“投影后的速度 + 压力”，但尚未加上本帧 `burns` 源项与 `uCells` 边界；这些会在下一帧平流时体现[归纳]。

## 3. 回读路径（`js/fluid.js:801-814`）

```
if (!isWebGL2 || isIOS) {
    gl.readPixels(0,0,width,height, gl.RGBA, gl.UNSIGNED_BYTE, winds);   // 同步直写 WASM
} else if (sync === undefined) {
    gl.readPixels(0,0,width,height, gl.RGBA, gl.UNSIGNED_BYTE, 0);       // 读入 PBO
    sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
} else {
    const status = gl.clientWaitSync(sync, 0, 0);
    if (status === gl.ALREADY_SIGNALED || status === gl.CONDITION_SATISFIED) {
        gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, winds);             // 拷贝上一帧结果
        gl.readPixels(0,0,width,height, gl.RGBA, gl.UNSIGNED_BYTE, 0);   // 发起本帧读取
        sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    }
}
```

- 已知边界：未 `SIGNALED` 时 `winds` 保持旧值；`reset()` 不重置 `sync`；PBO 只在 `blit` 初始化时按初始 `width*height*4` 分配（`fluid.js:455-463`），尺寸固定 300×300，无需重建[归纳]。

## 4. 已知问题与移植注意

1. **RG16F vs RGBA 上传不匹配**：`burns`/`cells` 以 `ext.formatRG`（WebGL2:`RG16F/RG`）创建（`fluid.js:354-371`），但 `texImage2D` 用 `gl.RGBA` 内格式与 `UNSIGNED_BYTE`（`595-619`）。按 WebGL2 规范会产生 `INVALID_OPERATION`。移植时统一为 `RGBA8`（`gl.RGBA/gl.RGBA/gl.UNSIGNED_BYTE`）创建这两张纹理；着色器 `uCells.r`/`uWind.xyz` 语义不变。
2. **静压零偏**：`velocityOut` 把 0 编码为 0.5（127/128 字节）；规则用 `wind.pressure > 120` 绝对阈值（`species.rs:95,136,762`）。移植时用有符号解码：`p_signed = (byte as i16 - 128)`，并在着色器与规则间约定阈值；`blow_wind` 已用 `-126` 近似处理静风。
3. **风力系数与轴**：`gradientSubtract.glsl:24-26` `velocity.yx += wind * -25.` 注释“probably wrong for X”；`Wind.dx` 影响 `velocity.y`、`Wind.dy` 影响 `velocity.x`。因为网格内存是 x 主序、纹理 s↔网格 y、t↔网格 x，这等价于“Wind.dx=水平（网格 x）、Wind.dy=垂直（网格 y）”；移植时直接用语义化的 `Wind{wind_x, wind_y}` 并在上传纹理前做同样轴映射即可。
4. **烟源阈值 0.99**：`advection.glsl:14-16` 把 `uWind.w/255 > 0.99`（≈252）归零，正常写入的 density 最大 220（wood 遇水）不会触发；这是为“避免整片爆白”的保护[推断]。移植时直接以浮点密度输入即可，无需该阈值。
5. **压力源 `z*512` 平方**：`clear.glsl:8-10` 把 `burns.pressure` 字节（通常 0/1/10/80）放大为 `(z/255*512)²*0.8`；`z=1` 时约 3.2，`z=80` 时约 20000（远超 velocityOut 的 ±250 限幅），所以回读的 `pressure` 在爆炸附近饱和为 255，静处约 127/128[推断]。若要得到有意义的压力标量，应重设比例。
6. **显示层**：`display.glsl:5-12` 对 `density.read` 采样 `vec2(1-vUv.y, vUv.x)` 并 `*0.1*0.5`、`min(0.9)`、反相、乘 `(0.95,0.9,0.9)`；它画在 `#fluid-canvas`（叠在沙层上方，背景 Empty 在非快照模式 alpha 0.1 透明）。移植时可改成正常 alpha 叠加，避免反相颜色。
7. **WebGL1 降级**：`advectionManualFilter.glsl` 用 `gl_FragCoord.xy - dt*velocity` 与 4 点 `bilerp`；WebGL1 的 `RGBA/RGBA/HALF_FLOAT_OES` FBO 需 `EXT_color_buffer_half_float`[推断]，项目只检测 `OES_texture_half_float`。移植到移动端需实测。
8. **WebGPU 迁移**（[归纳]）：本管线可 1:1 映射到 WebGPU compute/render pass：每 pass 一个 storage texture + compute pipeline；`velocityOut` 用 `mapAsync` 读回 staging buffer 直接 `getMappedRange` 写入 WASM 内存（或共享 `ArrayBuffer`）；可去掉 PBO/fence 的复杂状态机，但需处理 `mapAsync` 的异步延迟（同样 1 帧级）。
9. **CPU 降级**（[归纳]）：若不需要烟/压力，仅保留 `winds` 的“风”语义：可用低频网格风场（如 perlin + 温度上升项）以 `Wind` 4 字节写回；`blow_wind` 阈值表与 `set_fluid` 接口不变，规则层零改动。

## 5. 流体相关常量速查（补）

| 参数 | 值 | 位置 |
|---|---|---|
| `TEXTURE_DOWNSAMPLE` | 0（GUI 选项 Full/Half/Quarter） | `fluid.js:51,198-200` |
| `DENSITY_DISSIPATION` | 0.98 | `fluid.js:52` |
| `VELOCITY_DISSIPATION` | 0.99 | `fluid.js:53` |
| `PRESSURE_DISSIPATION` | 0.8 | `fluid.js:54` |
| `PRESSURE_ITERATIONS` | 25（GUI 1..60） | `fluid.js:55,208` |
| `CURL` | 15（GUI 0..50） | `fluid.js:56,209` |
| `SPLAT_RADIUS` | 0.005（GUI 0.0001..0.01；实际 splat 用 `(UI.size+1)/600`） | `fluid.js:57,210,891` |
| `fluidColor` | `[1, 1, 0.8]` | `fluid.js:30` |
| pointer `dx/dy` 系数 | `*10.0` | `fluid.js:940-941,962-963` |
| 随机 splat 数量 | `rand*20+5`（按钮） | `fluid.js:216` |
| 随机 splat 速度 | `1000*(rand-0.5)` | `fluid.js:911-912` |
| 截图/回读同帧顺序 | `fluid.update()` 在 `tick()` 之后、`drawSand()` 之前 | `index.js:105-108` |
