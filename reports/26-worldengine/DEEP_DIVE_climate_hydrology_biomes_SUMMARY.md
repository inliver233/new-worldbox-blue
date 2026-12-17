# WorldEngine 气候/水文/群系专项深挖摘要

文档：`DEEP_DIVE_climate_hydrology_biomes.md`（Part1）与 `DEEP_DIVE_climate_hydrology_biomes_part2.md`（Part2），共约 16.7k 汉字；路径相对 `repos/26-worldengine/`，未运行代码，推断标 `[推断]`。

10 条发现：
1. 温度由三角纬度、8 阶 simplex（权重 1/13）、日距平方缩放组成，仅全图 top3% 山地以上有 /30 海拔递减；无洋流/季节；日距仅全局正缩放，不影响分位带/群系/冰盖 `[推断]`。
2. 降水为 6 阶噪声乘 t^1.25*0.8+0.2 后全图归一到 [-1,1]；无雨影/风带/水汽/海拔/海距，README 雨影宣称不实。
3. Irrigation 恒 0（水只写陆地、灌溉只读海洋格）→ humidity=P/4，湿度轴=降水分位轴 `[推断]`；湿度 quantile 键反向。
4. Holdridge 7×8 硬编码表给 39 个陆地群系+ocean；注册 41 名多出未用 sea、bare rock 未注册；无 Köppen/土壤/植被；biome_name_to_index 每次排序 41 键。
5. 冰盖只冻海洋；interp 混用绝对温度与相对温差阈值，典型参数下概率饱和为 1，仅剩 3×3 邻域修正；就地更新 solid_map 依赖扫描顺序 `[推断]`。
6. 水文：20000 雨滴、8 邻、水面=高程+watermap、dq=4*floor(ΔS)、ql>0.05 递归；海洋份额计入权重后被丢弃；无填洼；阈值按陆地 5%/2%/0.7%；用全局 RNG。
7. 侵蚀单遍无迭代：4 邻最陡流向；河源 water_flow 被赋值覆盖致顺序依赖；cleanUpFlow 硬编码 1.0 压平高处河段；river_erosion 4×4 不对称窗口+坏索引死分支；无热/冰川侵蚀；在温度/降水后运行且不重算。
8. PyPlatec 固定 sea_level=0.65 而 world 侧 ocean_level=1.0；--ocean_level 未传下游；Step.plates()==full；子种子仅 T/P/Permeability/Icecap 真用 seed，Watermap 用全局 RNG。
9. 存档：protobuf 1–36 字段、tag "Woen"、version hash；HDF5 加载函数命名反向且未接 CLI；两者均不保存 temps/humids/gamma/offset/fade 与 platec 参数；biome 索引依赖排序类名。
10. 绘图/潜伏 bug：draw_precipitation 彩色画湿度→-t precipitations KeyError；--bw 的 ndarray["data"]→IndexError；contains_*/watermap_at 同类；find_threshold_f 约 19 次全图扫描/次，full 约 22 次。

详细公式、字段表、伪代码、迁移配方与 52 条避坑清单见两篇正文；结论均带 `路径:行号` 锚点。
