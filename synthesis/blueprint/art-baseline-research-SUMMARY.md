# 美术基线调研 · 摘要（供蓝图 R4 美术融合）

**文件**：`synthesis/blueprint/art-baseline-research.md`（约 1.7 万中文字，7 章，只读）。**方法**：通读草案 10/11、前作复盘与调研库 ESSENCE；抓取 WorldBox 官方 Wiki、Aseprite、RimWorld Wiki、Godot/Unity、Lospec、PixelLab、Steam；并对 WorldBox 像素原图逐像素实测。证据标 `[实测]/[官方]/[二手]/[推断]/[待验证]`；来源见 §7。

## 核心发现
1. **WorldBox ProMax 观感 = 低像素密度 + 极高内容量 + 黑描边 + 可换色组合**：瓦片 8×8、单位 8–10 px、图标 28×28、建筑 23–34 px；185 瓦片（去变体 71）、52 表型（5 色阶）、88 旗色、116 特质、350+ 神力条目、10 时代。建议维持 16 px/格基线，不默认 2×。
2. **10 号内部矛盾**：调色板重复（P22=P60=`#318a99`，唯一 63）；建筑高度公式与 5 行表不符；狼 `frame_size` 02/10 冲突；`flip` bit1 与验收冲突；图集 64 MiB 与 13 号 64/48/32 MiB 对不上；LOD 三套阈值；截图 4/16 落在滞回边界。
3. **过渡帧换算法**：26 生境两两×4=1300 帧；改 dual-grid（16 帧/生境=416）+ 水/岸/崖 blob 141 + 高频过渡 24 ≈ 580 帧。
4. **高复用五轴**：身体模板 × 表型 5 阶色系 × 部件 × 缩放 × 角色阶段；`species.ron` 的 `art` 扩为 `{template, palette_series, parts, scale, anims, hit_body}` 并启动校验（课 L19）。
5. **动画与工具**：距离驱动步态 1.4 m/s 下≈11 帧/秒，符合 8–12 fps 指南；补 `hit/stun/swim/fly/神话状态`、逐帧时长与 `events`（命中帧对齐裁决 tick）；Aseprite CLI 可出 packed 图集 + json-hash + slices/pivot + tags，`--palette` 换色；PixelLab 只作草稿。
6. **图标由注册表派生**：物种/生境/资源/建筑约 128 个（现清单 51 个）；`toolbar.ron` 与 §4.4 缺 3 项。

## 修改清单（36 条，详见 §6）
10 号 ART-01～27（P0：调色板去重、图集预算、LOD 单一来源、过渡方案、`art` 扩展）；11 号 ART-28～36（P0：图标随注册表派生；P1：`toolbar.ron` 对齐、SVG 烘焙量化、调色板边界）；新增 10 条自动测试。

## 开放问题
Q-05 是否做 2× 高精度素材档（建议不换轴）；过渡方案择一（建议 dual-grid）；纹理总预算 64 或 128 MiB；UI/世界两段式调色板；Aseprite CLI 为唯一导出路径。

## 未核实
Sea of Stars/Eastward/Hades/Kingdom 像素尺寸与帧数；WorldBox 帧时长；Stardew 数据来自搜索摘要；`usvg` 关抗锯齿需原型验证（§7.3）。
