# 外部资料卡 05：Extreme Learning《How to evenly distribute points on a sphere more effectively than the canonical Fibonacci Lattice》

- 对应仓库条目：`README.md:37`（World Generation → Fibonacci Sphere 下第 1 条）
- 作者/站点：Dr Martin Roberts（Extreme Learning），首发 2020-06-07，更新 2024-01-29
- 抓取状态：**部分成功**。直连 curl 在 Windows Schannel 下 TLS 握手失败（curl exit 35，`SEC_E_ILLEGAL_MESSAGE`），Python requests 亦 `SSLV3_ALERT_HANDSHAKE_FAILURE`；改用 Wayback Machine 快照（`https://web.archive.org/web/20241202151131/https://extremelearning.com.au/...`）HTTP 200，101077 字节，正文抽取 20544 字符，见 `external/_extracted/37.md`（正文来自 wayback，原始文件 `external/_raw/37_wayback.body`，副本 `external/_raw/37.body`）
- 原文链接：https://extremelearning.com.au/how-to-evenly-distribute-points-on-a-sphere-more-effectively-than-the-canonical-fibonacci-lattice/
- 对应自研支柱：网格/环境物理（球面采样/点位布局）

## 一句话价值
给出斐波那契球（Fibonacci lattice / Golden Spiral）的精确公式、标准实现与一个极小改动（沿极轴加偏移 ε）就能把最小最近邻间距归一化指标从 3.09 提到最高 3.35 的实证参数表。

## 核心要点（按原文）
1. **标准斐波那契格点定义**：单位正方形上 `t_i = (⌊i/φ⌋, i/n)`，`φ=(1+√5)/2`；经圆柱等面积投影映射到球面：
   - `θ_i = 2π x_i`，`φ_i = arccos(1 - 2 y_i)`；
   - `(x_i,y_i,z_i) = (cosθ·sinφ, sinθ·sinφ, cosφ)`（`external/_extracted/37.md:23-43`）。
2. **两个固有问题**：映射是等面积而非等距；螺旋/球面映射在两极有奇点（接近极点但经度差 180° 的两点在球面上其实很近，导致最小距离被极点对拖累）（`external/_extracted/37.md:63-67`）。
3. **“最小最近邻”问题 = Tammes 问题**：作者提醒“柏拉图立体并不总是 n 点最优”（立方体 n=8、十二面体 n=20 都远非最优）；指标用 `δ_min(n) = min_i δ_i` 及其归一化 `δ*(n) = √n·δ(n)`（`external/_extracted/37.md:78-100`）。
4. **Canonical Lattice（中点规则）**：把 `i/n` 换成 `(i+0.5)/n` 后，`δ*` 对所有 n 稳定在 **3.09**；Python 代码只有一行之差（`external/_extracted/37.md:104-122`）。
5. **Offset Fibonacci Lattice**：最小距离瓶颈是极点附近的 `t_0` 与 `t_3`；把点整体推离极点（两端留 ε 空隙）即可改善：
   - `t_i(ε) = ((i+ε)/(n-1+2ε), i/φ)`，ε=1/2 即 canonical（`external/_extracted/37.md:136-146`）。
6. **最优 ε 是阶梯函数**（经验表）：n<24→0.33；24≤n<177→1.33；177≤n<890→3.33；890≤n<11,000→10；11,000≤n<39,000→27；400,000≤n<600,000→75；n≥600,000→214（原文表在 39,000–400,000 之间留空）（`external/_extracted/37.md:152-154`）。
7. **效果**：改进后 `δ*` 最高 3.35（n=50,000），相对 canonical 最多 +8%（表中 1.051–1.082）；与更复杂方法比较：Coulomb/Log Energy 3.37、Offset Fibonacci 3.35、Zonal Equal Area 3.32、Max Determinant 3.19、Canonical 3.09（`external/_extracted/37.md:189-199`）。
8. **补极点缺口**：n>1000 时 ε 较大，两极会出现明显空洞；可在两极各放一点，其余 n-2 点用另一张 ε2 表（n<80→2.66；80–1000→3.33；1000–40,000→10；≥40,000→25），对最小打包仅提升 ≤0.2%（`external/_extracted/37.md:201-211`）。
9. **平均最近邻**：优化最小距离会牺牲平均距离；对所有 n，`ε = 0.36` 给出最优平均最近邻（注意它小于 0.5，即点反而更靠近极点）（`external/_extracted/37.md:213-223`）。
10. **工程实现极简**：文末给完整 Python 代码（用 numpy 计算 theta/phi/x,y,z），无迭代优化（`external/_extracted/37.md:158-187`）。

## 关键公式 / 算法 / 参数
- 标准实现（canonical）：
  ```
  i = arange(0, n)
  theta = 2*pi * i / goldenRatio
  phi = arccos(1 - 2*(i+0.5)/n)
  x, y, z = cos(theta)*sin(phi), sin(theta)*sin(phi), cos(phi)
  ```
- 偏移实现：`phi = arccos(1 - 2*(i+epsilon)/(n-1+2*epsilon))`，epsilon 查阶梯表。
- 指标：`δ_min(n) = min_i δ_i`；归一化 `δ*(n) = √n·δ(n)`。

## 可迁移结论
- 自研世界模拟若用球面或类球面采样（星图、星球槽位、均匀气候带、六边形近似），可直接采用 canonical 公式 + `ε=0.36`（追求平均间距）或阶梯表（追求最大最小间距）。
- 这是“用极小参数改动换取显著质量提升”的范例：可以为世界生成器的每个采样层暴露 `epsilon` / `layout` 参数。
- 注意：对网格化模拟，均匀点只是起点；Red Blob 的实操经验是还需加 jitter 才“好看”，两者应组合使用。

## 原文摘录（关键句）
> “Despite the seemingly trivial inclusion of an additional 1/2 factor to the common algorithm, this new version of the Fibonacci spiral produces stunningly impressive results.”（`external/_extracted/37.md:108`）
> “It turns out that for all n, there is essentially a single value of ε that offers the best configuration. Namely, ε = 0.36.”（`external/_extracted/37.md:219`）

## 抓取备注与局限
直连失败属 TLS 层，非站点 404；Wayback 快照正文包含 LaTeX 源码（`$$...$$` 与表格 `\begin{array}` 残留），本卡已按语义转写公式但未改动任何数值；“ε 阶梯表”中 39,000–400,000 区间原文空缺，本卡照实标注。
