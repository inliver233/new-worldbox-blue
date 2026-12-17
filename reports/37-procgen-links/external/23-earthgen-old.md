# 项目条目卡 23：Earthgen（`README.md:47`）

- 对应仓库条目：`README.md:47`（World Generation 下独立 repo：`https://github.com/vraid/earthgen-old`）
- 抓取状态：成功。curl HTTP 200，227406 字节；正文抽取 1504 字符，见 `external/_extracted/47.md`，原始 HTML `external/_raw/47.body`
- 性质：类地行星生成器（“earthgen-old”），含多边形地形、季节气候
- 对应自研支柱：世界生成与环境模拟（六边形/五边形球面网格、气候）

## 要点（按原文）
1. **功能两句话**：生成带有随机地理特征与“半真实气候”的行星；气候包含温度、风、湿度的季节变化（`external/_extracted/47.md:6-8`）。
2. **几何**：基于细分二十面体的五边形/六边形瓦片；示例行星 21872 个瓦片，也可做到 196832 个（`external/_extracted/47.md:10`）。
3. **地形**：分形算法，在 n 次迭代中抬高表面的三角形部分；海洋目前是连通的，可设覆盖率从 0 到全部（`external/_extracted/47.md:12-14`）。
4. **温度**：随季节、纬度、海拔变化；陆地温度变化比水体快（`external/_extracted/47.md:16-18`）。
5. **湿度**：随行星上的风模式变化；风先假设按理想环流圈流动，再受科里奥利效应影响（`external/_extracted/47.md:20-22`）。
6. **干旱度**：由温度与湿度决定（本质是潜在蒸散量，即空气还能多携带多少水汽）；目前由干旱度决定植被密度（`external/_extracted/47.md:24-26`）。
7. **季节**：每个季节单独存一份；示例用 32 季做动画（`external/_extracted/47.md:28-30`）。
8. **投影**：用 Hammer 投影展示世界（`external/_extracted/47.md:32-34`）。

## 可迁移结论
- “六边形二十面体球（12 个五边形 + 六边形）+ 每季存气候”的方案，适合自研未来做“无极点退化”的球形 WorldBox；196832 瓦片说明六边形方案可扩展。
- “干旱度 = 温度与湿度决定的潜在蒸散量 → 植被密度”是一个极简而有效的生态位公式，可直接替代复杂的群系表。
- 把每个季节存一份（32 季）意味着世界状态 = 若干层的季节快照，利于回放与可视化。

## 原文摘录
> “The geometry consists of pentagonal and hexagonal tiles based on a subdivided icosahedron, with the planet shown having 21872 tiles (though more is certainly possible, here is one with 196832 tiles).”（`external/_extracted/47.md:10`）
> “In essence the potential evapotranspiration, or how much additional water vapour the air could carry in absolute terms. This is currently what determines vegetation density.”（`external/_extracted/47.md:26`）

## 局限
仅抓取 README；作者/年份未在抽取文本中（仓库名含 `-old`，可能已迁移）。
