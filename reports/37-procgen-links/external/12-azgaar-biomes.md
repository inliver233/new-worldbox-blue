# 外部资料卡 12：Azgaar《Biomes generation and rendering》（Fantasy Map Generator 开发博文）

- 对应仓库条目：`README.md:21`（ProcGen Practitioner Blogs 下 `https://azgaar.wordpress.com/`）。该首页最新文章抽取仅 385 字符，因此顺藤抓取了博文归档中的代表篇 `<https://azgaar.wordpress.com/2017/06/30/biomes-generation-and-rendering/>`（非 README 直接列出，属二级链接）
- 作者/站点：Azgaar（Fantasy Map Generator 作者）
- 抓取状态：首页 HTTP 200（121658 字节，正文抽取 385 字符，见 `external/_extracted/21.md`）；二级博文 HTTP 200（180010 字节，正文抽取 12970 字符，见 `external/_extracted/91.md`，原始 HTML `external/_raw/91.body`）
- 原文链接：https://azgaar.wordpress.com/2017/06/30/biomes-generation-and-rendering/
- 对应自研支柱：网格/环境物理（温度、降水、群系分类）

## 一句话价值
给出一个多边形地图生成器里“从高度推温度、从降水×温度查群系矩阵”的完整手工拟合方案，包含 22 种群系表与对 Whittaker 图的工程化改造。

## 核心要点（按原文）
1. **群系仍用 Whittaker 思路**：作者指出 Jon Gallant、Scott Turner、Amit Patel、Tommy Waters、Miguel Cepero 等人的群系生成都基于 Whittaker 图（年均温 × 降水）；只需为每个多边形定义温度和降水，再查自定义图（`external/_extracted/91.md:5`）。
2. **温度模型（以爱尔兰/冰岛规模岛屿为原型）**：以年均海温（海岸温度）为第一关键值，陆地海拔为第二关键值；不做季节变化（`external/_extracted/91.md:8-12`）。
3. **直减率与山高**：气温随海拔约 6.5°C/km 下降；为让雪线明显，作者把最高海拔从 1km 提到 2km，使海岸 10°C 时山顶约 -3°C（`external/_extracted/91.md:39`）。
4. **核心公式**：
   - 每格温度 `coastal_temperature - (cell_height - sea_level) * 20`，其中 `sea_level = 0.2`，`coastal_temperature ∈ [0,20]`，`cell_height ∈ [0.2,0.8]`；每 0.01 高度差对应 0.2°C（`external/_extracted/91.md:41`）。
   - 陆地海拔（米）：`cell_height * (cell_height - 0.195) * 4000`（二次式，最小约 4m、最大约 1936m，用于让山地变化更剧烈）（`external/_extracted/91.md:43`）。
   - 水深参考式 `(cell_height - 0.2) * 70 / cell_height`（不用于群系）（`external/_extracted/91.md:43`）。
5. **降水离散化**：把降水拟合到 0–9 九个湿度等级（最干旱→9，最湿润→0）；用户可读值 = 原始降水×500（`external/_extracted/91.md:45`）。
6. **群系矩阵**：Whittaker 经典 8–10 种太少且三角形状不便编程，作者扩成约 22 种、矩形数组：y 轴 10 个降水等级，x 轴 100 个温度档（高度 0.2–0.8 只占 60 档，留出平移空间以适应不同海岸温度）；平移公式 `cell_height*100 - (coastal_temperature - modifier)/0.2`，`modifier` 默认 12（`external/_extracted/91.md:48-52`）。
7. **22 种群系表**：ID 0–21，从 Hot desert、Savanna、…、Tundra、Rocky desert、Polar desert 到 Glacier，并给出温度/降水档与颜色（`external/_extracted/91.md:61-83`）。
8. **工程化收尾**：作者把 Excel 表转成 JavaScript，做 jsfiddle 作“biomes workshop”；再对矩阵做 2–3 轮邻域取平均做平滑（`external/_extracted/91.md:52-54,89`）。
9. **作者自评**：分类“messy and illogical”，重点关注颜色而非生态正确性；建议用 Holdridge life zones 分类会更省时（`external/_extracted/91.md:48,57`）。

## 关键公式 / 算法 / 参数
- `T = coastal_temperature - (cell_height - 0.2) * 20`
- `altitude_m = cell_height * (cell_height - 0.195) * 4000`
- `x_axis = cell_height*100 - (coastal_temperature - modifier)/0.2`，modifier=12；矩阵 100×10；precipitation levels 0..9；`precip_user = raw*500`。

## 可迁移结论
- 对自研 WorldBox-like：直接可用“高度→温度（直减率）+ 降水等级 → 矩形群系矩阵”的廉价方案；参数全部数据化（矩阵+modifier+coastal_temperature）后就是 Mod 友好的世界生成配置。
- 注意：作者用“海岸均温”替代纬度，不适用大陆尺度；自研若做全球尺度应保留纬度/季节，或把该模型限制在岛屿/小世界模式。
- 矩阵平滑 2–3 轮是小技巧，可减少“棋盘状”群系跳变。

## 原文摘录（关键句）
> “All that we need is to define precipitation and temperature for each polygon, prepare our own diagram and define the biomes based on these three components.”（`external/_extracted/91.md:5`）
> “This number is too low for me and triangle shape is not very convenient for programming. So, let's consider the intermediate ones to get about 20 biomes and create a rectangular array instead of Whittaker's triangular matrix.”（`external/_extracted/91.md:48`）

## 抓取备注与局限
该篇为二级链接（由首页归档导航发现，非 README 直接 URL）；正文图片（温度表、群系矩阵截图）未保留，但表格数据以文本形式保留在 `external/_extracted/91.md:14-35,61-83`。
