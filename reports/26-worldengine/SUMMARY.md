# 26-worldengine 精炼摘要

- 项目：WorldEngine | 来源：https://github.com/Mindwerks/worldengine | commit：`3b9113e`（2026-11-16，单提交快照） | 许可证：MIT
- 技术栈：Python 3.11+ / NumPy / PyPlatec(C) / pypng / protobuf，可选 h5py、GDAL、Cython | 规模：80 文件，约 6227 行 Python，核心目录 `worldengine/`（cli、model、simulations、imex、protobuf）
- 架构范式：顺序批处理管线（非 ECS/非 tick 引擎）+ 图层字典（numpy 2D 数组）+ OOP 数据模型/生物群系元类注册
- 一句话定位：离线“科学化”行星生成器——板块→温度→降水→河流侵蚀→水文→湿度→Holdridge 生物群系→冰盖，输出 `.world`（protobuf/HDF5）与一组 PNG 地图；不含运行时模拟、实体、AI、文明、网络
- 成熟度：活跃维护的工具/库（CI 覆盖三平台 × Python 3.11–3.14，v0.20.0），但代码遗留半成品开关与 TODO，Windows 上 PyPlatec 测试被跳过

## 五大精华
1. **9 阶段生成管线与固定子种子表**：`generation.py:218-233` 由 `RandomState(world.seed)` 派生 100 个 32 位子种子并冻结槽位分配给 Temperature/Precipitation/Erosion/Watermap/Irrigation/Humidity/Permeability/Biome/Icecap，顺序写死在 `generation.py:235-268`；脚本入口还会先 `numpy.random.seed(seed)`（`cli/main.py:570`）。
2. **分位数阈值世界观**：`find_threshold_f`（`simulations/basic.py:47-85`）二分搜索“恰有 p 比例陆地高于阈值”，用于 hill/mountain（top 10%/3%）、温度七带、降水/湿度/水量/渗透率分级；`find_threshold_f` 借助 `masked_less_equal(...).count()` 统计 >e 的格子。
3. **气候模型**：温度 `T=(lat·12+n)/13/d²`，高斯轨道距离（HWHM 0.12）平方、轴倾角（HWHM 0.07）平移最热纬度 `numpy.interp`，山线上每单位降 1/30、超山线 29 单位钳 0.033（`temperature.py:57-95`）；降水为 6 octave simplex × 温度 gamma 曲线 `t^γ(1-o)+o`（γ=1.25、o=0.2）再归一化 `[-1,1]`（`precipitation.py:31-109`）。**源码无雨影/风向/高程降水**，README 的“rain shadows”未实现。
4. **河流侵蚀 + 雨滴水文双轨**：`ErosionSimulation` 降水累积→山地且流量≥0.02 为河源（源间距 9）→最陡下降/合并已有河/半径 40 找更低 + A* 接地/跨图环绕/A*→`cleanUpFlow` 压平河床→半径 2 侧壁 `e+=(river_e-e)·curve`（0.2/0.05）→`rivermap` 累加降水（`erosion.py:37-394`）；`WatermapSimulation` 用 20000 个随机陆地雨滴递归分流（`dq=Δe<<2`，`ql>0.05` 继续），阈值 creek/river/main 为 5%/2%/0.7%（`hydrology.py:17-80`）。
5. **Holdridge 二维生命带 + 冰盖**：`BiomeSimulation`（`simulations/biome.py:10-116`）按 7 温度带 × 8 湿度级嵌套分类出 39 个陆地生物群系，元类自动注册 41 个群系并锁定名称↔索引（`biome.py:13-38,271-284`）；`IcecapSimulation` 对最冷 60% 海洋按 `interp(T,[Tmin,Tc,Th],[1,1,0])` 加邻域固体数 ±0.5 修正后 RNG 判定结冰（`icecap.py:36-93`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **每阶段子种子 + 顺序管线**：改一阶段不扰动其它阶段、可锁种子兼容（`generation.py:218-233`）。
- [Must] **分位阈值分类**：自适应任意地图的温度带/地貌/水量分级（`simulations/basic.py:47-85`）。
- [Must] **Holdridge 温度×湿度查表**：结构清晰可外置 JSON，名称/索引稳定（`simulations/biome.py:10-116`、`biome.py:102-264`）。
- [Should] **距陆海深 DP + 因子表 + anti_alias**：海底层次美观且廉价（`generation.py:144-193`；`common.py:61-156` 可分离卷积抗锯齿/邻域计数）。
- [Should] **海洋距离衰减核 `1/(ln(r)+1)`（r≤10）**：可复用为距海湿润/盐雾场，但湿度公式对 irrigation 取负号需重新校准（`irrigation.py:13-54`、`humidity.py:17-23`）。

## 避坑与不要照抄 Top 3
- **开关半成品**：`Step.plates()` 把三个 include 标志全置 True（`step.py:42-50`），`generate_world` 也不检查 `include_biome`，CLI `-t plates` 实际跑完整管线；8 个 `is_applicable()` 从未被调用；`permeability` 算了没人用；`"bare rock"` 无注册类（`simulations/biome.py:111`）。
- **可复现性脆弱且参数不持久化**：`add_noise_to_elevation`、`World.random_land`、古地图纹理用全局 RNG（`plates.py:125-127`、`world.py:395`）；PyPlatec 跨平台不一致（`tests/data/data_generator.py:7-9`）；`GenerationData` 只存 seed/n_plates/ocean_level/step，不存 temps/humids/gamma（`World.proto:44-49`），读档丢自定义气候。
- **性能与文档陷阱**：河源提取全图沿路径追溯接近 O((WH)²)、水文 Python 递归、A* 线性 open 表+10000 步上限、绘图逐像素循环；`draw_precipitation` 彩色模式实际画湿度（`draw.py:545` FIXME）；README 与 copilot 指南多处过时（雨影、pickle、noise 包、Python 版本三处不一致）。

## 独特亮点（其他项目没有的）
- 纯 NumPy 的 2D simplex 噪声移植（`simplex.py:1-98`），float32 逐位对齐旧 `noise` C 扩展并带金值回归测试（`tests/simplex_test.py`）。
- 用 `BiomeGroup` 多重继承 + 字符画式像素图案绘制古地图（森林/沙漠/山体 glyph，`drawing_functions.py:109-355,358-560`），并可用 `resize_factor` 放大、非 PIL/Pillow 仅 pypng。
- 卫星视图：生物群系卫星色 + 高程分档噪声 + 3×3 平滑 + 沿西北—东南 5 格高程差的 hillshade（`draw.py:380-494`）与温度-湿度散点图（含 gamma 曲线与 Holdridge 空洞灰块，`draw.py:642-755`）。
- blessed 图像逐像素回归测试与 Web/Java 互操作（protobuf 自定义 magic tag，`world.py:207-214`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 把 WorldEngine 当作“开档前离线地形/气候生成器”：生成高程、温度、降水、湿度、河流/水量、生物群系、海深、冰盖图层，供 WorldBox 式运行时模拟初始化，不作为实时主循环。
- 迁移“分位阈值 + Holdridge 表 + 稳定枚举索引”的组合，地图比例可控、读档兼容，代价低。
- 温度/降水公式对比度好、易解释；若追求真实感，需补海平面参考的 lapse rate、纬度带、雨影与季节（源码均未实现）。
- 洪水/河流用 D8 汇流+优先队列填洼、向量化/并行重写替代 Python 逐格递归；把常量（RIVER_TH、20000 滴、radius 10、冻结比例 0.60）做成数据驱动配置。
- 存档 schema 显式记录全部生成参数与种子映射版本，并加入 blessed 图像/数值回归测试。

## 局限与未验证项
- PyPlatec C 源码不在仓库，板块运动/碰撞/俯冲/褶皱的内部算法与参数语义无法验证，只能确认转发接口（`plates.py:36-47`）。
- 未运行代码与测试；性能倍数、递归深度、`"bare rock"` 触发、`erosion.py:377` 潜在越界均为静态推断 `[推断]`。未读 `worldengine-data` 定版图、`docs/Biomes.html` 精读、外部 GUI 项目。
- 文档与实现不一致已确认：无雨影实现；`Step.plates()` 与说明不符；`README.md:359` 参数重现仅对默认值成立；`draw_precipitation` 彩色模式画湿度。

## 关键源码路径
- `worldengine/plates.py:21-58,92-141` — 板块模拟与 `world_gen` 总装配
- `worldengine/generation.py:103-193` — 海洋/阈值/海底平整/海深
- `worldengine/generation.py:208-270` — 子种子表与 9 阶段执行顺序
- `worldengine/simulations/temperature.py:57-95` — 温度公式
- `worldengine/simulations/precipitation.py:31-109` — 降水与 gamma 调制
- `worldengine/simulations/erosion.py:37-73,124-173,281-379` — 河流/侵蚀
- `worldengine/simulations/hydrology.py:17-80` — 雨滴水量图
- `worldengine/simulations/biome.py:10-116`、`worldengine/biome.py:13-38,271-284` — Holdridge 分类与注册
- `worldengine/simulations/icecap.py:36-93` — 海冰
- `worldengine/model/world.py:76-110,131-370` — World 模型与 protobuf
- `worldengine/hdf5_serialization.py:9-109,123-227` — HDF5
- `worldengine/cli/main.py:42-114,276-764` — CLI
- `worldengine/draw.py:380-494,642-755`、`drawing_functions.py:358-560` — 卫星图/散点图/古地图

## 置信度与推荐精读指数
- 置信度：高（核心生成/模型/序列化/CLI/绘图主干均已读源码并带锚点；无法验证的仅外部 PyPlatec 内部与运行结果） | 精读指数：★★★★☆（对世界生成、气候/生物群系与 2D 地图表现层研究价值高，但无运行时模拟与文明系统） | 原文报告：`reports/26-worldengine/REPORT.md`（约 9200 中文字符）
