# Agent Note: 为 FFT 引力质量拷贝引入非临时对齐缓冲（membwand）

Status: rejected — 只为一次未对齐的质量拷贝多开一块缓冲不划算，源码注释明确记录 "not worth it"

## Problem

`GravityImpl::Work()` 每个需要重算的帧都要把 153×96 的粗格质量分布（`NCELL = 14,688` 个 `float`，58,752 字节）拷进 FFTW 使用的 2× 填充缓冲 `massBig`（306×192）的中间区域：

```cpp
auto massBigP = MakePlane<blocks.X, blocks.Y>(blocks, massBig.get());
for (auto p : CELLS.OriginRect())
{
    // used to be a membwand but we'd need a new buffer for this,
    // not worth it just to make this unalinged copy faster
    massBigP[p + CELLS] = gravIn.mask[p] ? gravIn.mass[p] : 0.f;
}
```

（`src/simulation/gravity/Fft.cpp:102-112`）。目标区域每行起点 `p + CELLS` 的列偏移是 `CELLS.X = 153` 个 float，不是 16/32 字节对齐；逐元素赋值执行时既不具对齐存储的条件，也不像 `memcpy` 那样允许编译器生成宽向量搬移。每帧（质量变化时）这次拷贝虽只有 58 KB，却落在 `Gravity` 每次 FFT 的准备路径上。

## Proposal

在 `GravityImpl` 中额外持有一块 16/32 字节对齐的临时缓冲（如用 `fftwf_malloc` 或 `std::aligned_alloc` 分配），用非临时（streaming/`membwand` 类）宽存储指令把 `gravIn.mass`（经 `mask` 选择后）写入对齐缓冲，再以一次对齐 `memcpy`/宽搬移复制到 `massBig` 的填充位置；或在 FFT 前进方向直接让 `massForward` 读取临时缓冲。

期望收益：把每帧最多 14,688 次 4 字节标量存储替换为约 4,600 次 16 字节对齐向量存储，并避免填充区行首的未对齐写。

期望代价：`GravityImpl` 多 58,752 字节（或 2× 填充的 235,008 字节 `[推断]`）的常驻缓冲与一次性分配；代码增加一层“对齐缓冲 → `massBig`”的间接。

## Alternatives considered

- **保持现状：对 `massBig` 做逐元素三元赋值（源码注释的结论）**：最省代码与内存，`mask[p]` 选择本身需要逐元素判断，写操作是否值得向量化存疑；作者已经考虑过并明确认为 "not worth it just to make this unalinged copy faster"（`src/simulation/gravity/Fft.cpp:107-111`）——非临时存储对后续 `fftwf_execute` 读取的缓存局部性可能还有副作用，而拷贝只发生在质量变化的帧（静态场景被 `memcmp` 跳过，`Fft.cpp:225-229`）。
- **用 `memcpy` 先拷整行再处理 mask**：`memcpy` 可实现对齐/非对齐的最优路径，但 `mask[p]==0` 时需要把对应元素清零，等于多一遍扫描；且 `gravIn.mass` 在 `BeforeSim` 已被清零后由工具每帧写入（`Simulation.cpp:3741-3744`），很多格子本来就要逐元素写 0。因此当前循环把 mask 与拷贝融合成一次遍历。
- **把 `blocks.X` 改成 160 的倍数（让 `CELLS + p` 对齐）**：能改善对齐，但 FFTW 的 r2c 输出尺寸 `transSize = (blocks.X/2+1)*blocks.Y` 与核的预计算都依赖当前 `blocks = CELLS*2`；改尺寸会改变循环卷积的周期与频点乘结果（`Fft.cpp:16-22,152-163`），影响物理结果与既有存档引力图的可复现性。

## Risks

- 方案被否的主因是**收益与复杂度不匹配**：质量拷贝仅发生在质量变化帧（`memcmp` 判重，`Fft.cpp:225-229`），且是一次 O(NCELL) 的 58 KB 顺序写，相对 `fftwf_execute` 的三次 2D 变换（306×192 实/复数据）占比很小 `[推断]`。
- 若重提该优化：应先实测 `GravityImpl::Work` 在质量每帧变化场景下的耗时分布（`FrameTime` 插桩，但注意 `GravityImpl::Work` 跑在工作线程上、不在 `FrameTime` span 内，需要另加计时）；若拷贝占比可忽略，继续维持现状；若未来 `blocks` 或质量变化频率显著上升（例如把重力从工具玩法改成每帧由大量移动粒子贡献质量），再以实测为依据重新评估对齐缓冲，并同步评估 `SnapshotDelta`/存档中 `gravMass` 的布局是否受影响。
- 该路径与 `Fft.cpp` 中另一条未竟事项（lazy init 的同步等待，`Fft.cpp:213-218`）独立；修后者不需要触碰这里。
