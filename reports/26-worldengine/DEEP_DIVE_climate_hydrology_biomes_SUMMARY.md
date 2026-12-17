# WorldEngine 气候/水文/群系专项深挖摘要

文档：`DEEP_DIVE_climate_hydrology_biomes.md`（Part1：温度/降水/湿度/群系/冰盖，约 6.4k 汉字）与 `DEEP_DIVE_climate_hydrology_biomes_part2.md`（Part2：水文侵蚀/板块管线/存档绘图/字段表/迁移配方/52 条避坑清单，约 10.3k 汉字），共约 16.7k 汉字。路径相对 `repos/26-worldengine/`；未运行代码，推断标 `[推断]`。

10 条核心发现：
1. 温度 `T=(12L+n)/13/D`：L 为轴倾角平移的三角纬度，n 为 8 阶 simplex（占 1/13），D 为日距平方；仅 `e>mountain` 分位（全图 top3%）乘 `1-(e-ml)/30`；无洋流/季节。日距只是全局正缩放，不影响分位带/群系/冰盖 `[推断]`（temperature.py:57-95）。
2. 降水=6 阶噪声×`t^1.25*0.8+0.2` 后全图归一到 `[-1,1]`；无雨影/风带/水汽/海拔/海距，README 雨影宣称不实（precipitation.py:31-109）。
3. Irrigation 恒 0：水只写陆地、灌溉只读海洋格，故 `humidity=P/4`，湿度轴=降水分位轴 `[推断]`；quantile 键 "12".."87" 反向（hydrology.py:48-57；irrigation.py:36-50；humidity.py:20-23）。
4. Holdridge 7×8 硬编码表给 39 个陆地群系+ocean；注册 41 名多出未用 sea、bare rock 未注册；无 Köppen/土壤/植被，permeability 惰性；biome_name_to_index 每次排序 41 键（biome.py:25-111,271-284）。
5. 冰盖只冻海洋；interp 拿绝对温度 t 比相对温差阈值，典型参数下概率饱和为 1，仅剩 3×3 邻域修正；就地更新 solid_map 依赖扫描顺序 `[推断]`（icecap.py:57-91）。
6. 水文：20000 雨滴从陆地起、8 邻、水面=高程+watermap、`dq=4*floor(ΔS)`、`ql>0.05` 递归；海洋格权重计入却分配时跳过（丢水）；无填洼；阈值按陆地 5%/2%/0.7%；用全局 RNG（hydrology.py:17-80）。
7. 侵蚀单遍无迭代：4 邻最陡流向；河源 `water_flow[y,x]=rain_fall` 赋值覆盖致顺序依赖；`cleanUpFlow` 硬编码 1.0 压平 >1.0 河段；`river_erosion` 4×4 不对称窗口，死分支 `data[r,x]` 坏索引；无热/冰川侵蚀（erosion.py:140-173,281-292,340-378）。它在温度/降水后运行且不重算，存档气候与地形不一致。
8. PyPlatec 固定 sea_level=0.65，world 侧 ocean_level=1.0；`--ocean_level` 未传下游；`Step.plates()==full`；子种子仅 T/P/Permeability/Icecap 真用 seed，Watermap 用全局 RNG（plates.py:75,136；generation.py:218-268；step.py:42-50）。
9. 存档：protobuf 1–36 字段、tag 1466918254、version hash；HDF5 加载函数逆向命名且未接 CLI；两者均不保存 temps/humids/gamma/offset/fade 与 platec 参数；biome 索引依赖排序类名（World.proto；world.py:216-370；hdf5_serialization.py:9-139）。
10. 绘图/潜伏 bug：`draw_precipitation` 彩色画湿度→`-t precipitations` KeyError；`--bw` 分支 `ndarray["data"]`→IndexError；`contains_*`、`watermap_at` 同类；`find_threshold_f` 约 19 次全图扫描/次，full 约 22 次（draw.py:544-605；world.py:637-654；basic.py:47-85）。

迁移配方见 Part2 §10，避坑 52 条见 Part2 §11。
