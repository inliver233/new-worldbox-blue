# Agent Note: 场状态与规则表以浮点纹理表示并采用双缓冲乒乓

Status: implemented

## Problem

WebGL 1.0 片元着色器无法直接读写 CPU 数组，需要把二维场的每格状态、规则表与调色板映射到 GPU 可采样的纹理，并保证一步更新中读到的都是旧状态。同时希望显示配色与更新逻辑解耦，新增物质时 UI 自动跟随。

## Decision

- 场地纹理 `[w,h]` RGBA FLOAT（`src/lib.rs:163-169`）；每 texel 仅用 R 通道编码类型：`pack_rgba = [(idx+0.5)/len, 0,0,0]`（`src/cell.rs:29-32`），`len` 由 `CellType` 枚举（`Empty, Sand, Wall`，`src/cell.rs:8-15`）经 `strum::EnumIter` 给出。
- 该编码值同时是 1D 调色板纹理 `[len,1]` 的 texel 中心坐标（`src/cell.rs:44-48`），display 直接以 `vec2(pixel.r,0)` 采样（`shaders/display.frag:12-17`），颜色与类型解耦；JS 调色板由 `sor.CellType` 枚举自动生成（`www/index.js:57-80`）。
- 规则双纹理 `[next_po2,2]`：每条规则占每行 2 texel，第 1 行存 `p0,p1`、第 2 行存 `p2,p3`，结果存同偏移，填充 `[0,0,0,0]`（`src/rules.rs:87-118`）；`useful_size=rules.len()*2`，`next_po2` 为严格大于它的最小 2 的幂（`src/rules.rs:54-58`），当前为 36 → 64。
- 乒乓：`state_fb` 存最新状态、`temp_fb` 存上一状态；每帧 update 读 `temp_fb` 写 `state_fb`，copy 读 `state_fb` 写 `temp_fb`（`src/lib.rs:231-250`）；display 固定读 `state_fb`。
- 初始场由 CPU `Field::new(w,h,|_| Empty)` 生成，`bytes()` 前置一整行 `Wall` 并打包为 `[f32;4]` 上传到 `temp_fb`（`src/lib.rs:147,167`；`src/field.rs:13-34`）。

## 纹理布局与契约

| 纹理 | 尺寸 | 内容 |
|---|---|---|
| `patterns_texture` | `next_po2 × 2` RGBA FLOAT | 行 1：每条规则 `p0,p1`；行 2：`p2,p3`；尾部零填充 |
| `rules_texture` | `next_po2 × 2` RGBA FLOAT | 与 patterns 同偏移存放对应结果四元组 |
| `color_texture` | `len × 1` RGBA FLOAT | 按枚举顺序的 RGBA 颜色，texel 中心即 `pack_rgba` 的 R 值 |
| `state_fb` / `temp_fb` 颜色槽 | `w × h` RGBA FLOAT | 每格 R 通道为类型编码 |

`shaders/compute.frag:199-221` 的采样坐标 `(0.5+i,0.5)/(rules_texture_size,2)` 等必须与上表严格一致；该布局是 Rust 与 GLSL 之间的隐式契约，仓库内没有自动校验。

## Alternatives considered

### Why not 把类型在纹理中按位打包多格/多字段？

RGBA 四通道本可装 4 个元胞或 4 个场，但会引入位运算、调色板查表复杂化，且当前只有 3 种类型；作者优先“简单可读 + texel 中心即颜色坐标”。代价是 3/4 通道与大量带宽未被利用。

### Why not 用整数/无符号纹理存 ID？

WebGL 1.0 没有整数纹理采样与 `texelFetch`，只能借助浮点纹理与 `texture2D`；作者选择 FLOAT RGBA 以最广兼容（需相应浮点扩展，代码未见显式检查）。

### Why not 直接交换两个 FBO 句柄避免 copy？

display 固定读 `state_fb`、update 固定写 `state_fb`，为保持代码简单并未做角色互换；代价是每帧多一次全场复制（`shaders/copy.frag:1-9`）。

## Consequences

- 收益：状态/规则/配色全部纹理化，新增 `CellType` 变体时编码分母、调色板长度、UI 色块自动同步；display 与 update 完全解耦。
- 代价：每格 16 B（RGBA FLOAT）显存，乒乓两张即 `32·w·h` 字节；双缓冲加 copy 带来额外带宽；浮点相等匹配与纹理过滤模式成为隐式前提；`Field::new` 的 `h-1` 与前置换行在 CPU/GPU 之间形成一行偏移语义（`src/field.rs:16,27-34`）。相关算法见 [块元胞自动机与步进网格](2026-12-17-gpu-block-cellular-automata-stepping-grid.md)。
