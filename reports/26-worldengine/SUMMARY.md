# 26-worldengine 精炼摘要

- 项目：WorldEngine | 来源：https://github.com/Mindwerks/worldengine | commit：`3b9113e`（2026-11-16，单提交快照） | 许可证：MIT
- 技术栈：Python 3.11+ / NumPy / PyPlatec(C) / pypng / protobuf，可选 h5py、GDAL、Cython | 规模：80 文件、约 6227 行 Python，包内 5 子包（cli、model、simulations、imex、protobuf）
- 架构范式：离线顺序管线（非 ECS/非 tick 引擎）+ `World.layers` 图层字典（numpy 2D 数组）+ Layer 阈值/分位包装 + 生物群系元类注册
- 一句话定位：离线“科学化”行星生成器——板块→温度→降水→河流侵蚀→雨滴水文→海陆距离→湿度→Holdridge 生物群系→海冰，输出 `.world`（protobuf/HDF5）与一组 PNG 地图；不含运行时模拟、实体、AI、文明、网络
- 成熟度：活跃维护的工具/库（CI 三平台 × Python 3.11–3.14，v0.20.0），但遗留半成品开关与 25 处 TODO，Windows 上 PyPlatec 测试被跳过

## 五大精华
1. **9 阶段管线 + 冻结子种子表**：`generation.py:218-233` 由 `RandomState(w.seed)` 派生 100 个 int32 子种子按固定槽位分给 9 个模拟（注释要求 0.19.0 后不改映射），顺序写死在 `generation.py:235-268`；CLI 先 `numpy.random.seed(seed)`（`cli/main.py:570`）。
2. **分位阈值世界观**：`find_threshold_f`（`simulations/basic.py:47-85`）二分返回“恰有 p 比例陆地高于阈值”的阈值（`masked_less_equal(...).count()` 统计 >e），用于 hill/mountain 10%/3%、温度 7 带、降水、湿度 7 分位、水量三级 5%/2%/0.7%、渗透率。
3. **气候公式**：温度 `T=(lat·12+n)/13/d²`，`lat=interp(y/H-0.5,[tilt-0.5,tilt,tilt+0.5],[0,1,0])`，轨道 `d~N(1,0.12/1.1774)` 平方、`tilt~N(0,0.07/1.1774)` clamp ±0.5，山线以上每单位降 1/30、超 29 单位钳 0.033（`temperature.py:57-95`）；降水 6 octave simplex × 温度 gamma 曲线 `t^γ(1-o)+o`（γ=1.25、o=0.2）再归一化 `[-1,1]`（`precipitation.py:31-109`）。**源码无雨影/风向/高程降水**，README 的“rain shadows”未实现。
4. **河流侵蚀 + 雨滴水文双轨**：`ErosionSimulation`（`erosion.py:37-394`）降水沿流向累加→山地且 ≥0.02 且源距 9 为河源→最陡下降/汇合已有河/半径 40 找更低 + A* 接地或跨图环绕/成湖→`cleanUpFlow` 压平河床→半径 2 侧壁 `e+=(river_e-e)·curve`（0.2/0.05）；`WatermapSimulation`（`hydrology.py:17-80`）20000 雨滴递归，权重 `dq=int(Δe)<<2`，`ql>0.05` 继续，无更低则沉积，阈值 creek/river/main=5%/2%/0.7%。
5. **Holdridge 二维生命带 + 海冰**：`BiomeSimulation`（`simulations/biome.py:10-116`）7 温度带 × 8 湿度级嵌套分类 39 个陆地群系；`biome.py:13-38,271-284` 元类注册 41 个群系并锁定排序索引；`IcecapSimulation`（`icecap.py:36-93`）最冷 60% 海洋按 `interp(T,[Tmin,Tc,Th],[1,1,0])` + 邻域固体数 ±0.5 修正后 RNG 判定，厚度线性。

## 可复用设计 Top 5（Must/Should）
- [Must] **每阶段子种子 + 顺序管线**：改一阶段不扰动其它阶段、可锁种子兼容（`generation.py:218-233`）。
- [Must] **分位阈值分类**：任意地图自适应温度带/地貌/水量分级（`simulations/basic.py:47-85`）；注意 `generation.py:112-113` 未传 ocean 掩码。
- [Must] **Holdridge 温度×湿度查表 + 稳定索引**：结构清晰可外置数据表（`simulations/biome.py:10-116`、`biome.py:271-284`）。
- [Should] **距陆海深 DP + 因子表 + anti_alias**：海底层次美观且廉价（`generation.py:144-193`；`common.py:84-156` 可分离卷积）。
- [Should] **海洋距离衰减核 `1/(ln(r)+1)`（r≤10）**：可复用为距海湿润/盐雾场，但湿度公式对 irrigation 取负号需重标定（`irrigation.py:13-54`、`humidity.py:17-23`）。

## 避坑与不要照抄 Top 3
- **开关与死代码**：`Step.plates()` 把三个 include 标志全置 True（`step.py:42-50`），`generate_world` 不检查 `include_biome`（`generation.py:212,239`），`-t plates` 实际跑完整管线；8 个 `is_applicable()` 从未被调用；`permeability` 计算并序列化却无消费者；`"bare rock"` 无注册类（`simulations/biome.py:111`）；`basic_map_operations.py` 仅测试引用。
- **可复现性脆弱 + 参数不持久化**：`add_noise_to_elevation`（`plates.py:125-127`）、`World.random_land`（`world.py:395`）、古地图纹理用全局 RNG；PyPlatec 跨平台不一致（`tests/data/data_generator.py:7-9`）；`GenerationData` 只存 seed/n_plates/ocean_level/step，不存 temps/humids/gamma/offset（`World.proto:44-49`、`hdf5_serialization.py:103-108`），版本字段 `worldengine_version` 只写不读（`world.py:220,289-370`）；HDF5 读取函数名反向且 CLI 未接（`cli/main.py:247-255`）。
- **性能与文档陷阱**：`river_sources` 最坏近 `O((WH)²)`、`droplet` Python 递归 + `tiles_around`、朴素 A*（open 线性扫描 + 10000 上限，`astar.py:65-136`）、冰盖/群系/绘图逐格 Python；`erosion.py:377` 打印分支 `data[r,x]` 潜在 bug；`draw_precipitation` 彩色模式实际画湿度（`draw.py:545` FIXME）；README/copilot 指南多处过时（雨影、pickle、noise 包、Python 版本三处不一致）。

## 独特亮点（其他项目没有的）
- 纯 NumPy float32 的 2D simplex 移植（`simplex.py:1-98`），逐位对齐旧 `noise` C 扩展并带金值回归（`tests/simplex_test.py`）。
- 古地图“群组掩码 + 字符画图案 + 边界缓存防重叠”纯像素绘制（`drawing_functions.py:60-98,109-355,358-560`），零美术资源、不依赖 PIL/Pillow。
- 卫星视图：群系卫星色 + 高程分档噪声 + 3×3 平滑 + 西北向 5 格高程差 hillshade（`draw.py:380-494`）；温度-湿度散点图含 gamma 曲线与 Holdridge 空洞灰块（`:642-755`）。
- blessed 图像逐像素回归 + RNG 序列锁定 + 离线 fixture 规避平台差异（`tests/draw_test.py:19-76`、`tests/simulation_test.py:22-50`、`tests/data/data_generator.py:7-9`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 把 WorldEngine 定位为“开档前离线地形/气候生成器”：输出高程、温度、降水、湿度、河流/水量、生物群系、海深、冰盖图层供运行时初始化，不作实时主循环。
- 抄“分位阈值 + Holdridge 表 + 稳定枚举索引 + 子种子冻结”，地图比例可控、读档兼容、成本低。
- 温度/降水公式可解释、易向量化；若要真实感需自补海平面参考 lapse rate、纬度带、雨影与季节（源码均未实现）。
- 河流/水文/冰盖/绘图需向量化或换算法（D8+priority-flood 填洼、显式栈、按行缓冲），并把 `RIVER_TH=0.02`、20000 滴、radius 10、冻结比例 0.60 等外置为配置。
- 存档 schema 必须显式记录全部生成参数与版本迁移表，避免 biome 索引/随机映射漂移；测试用“快照+金值+RNG 锁”三件套。

## 局限与未验证项
- PyPlatec C 源码不在仓库，板块运动/碰撞/俯冲/褶皱与参数语义无法验证，只能确认转发接口（`plates.py:36-54`）。
- 未运行代码/测试；性能倍数、递归深度、`"bare rock"` 触发、`erosion.py:377`、`find_threshold_f(e,0.10)` 未传 ocean 的实际影响均为静态推断 `[推断]`。未读 `worldengine-data` 定版图与 `.world`、`docs/Biomes.html` 精读、外部 GUI 项目。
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

## 配套文档导航
- `READING_LOG.md` — 逐文件精读台账（37 行，含未读原因）
- `ESSENCE.md` — 12 条精华提炼卡（机制/洞察/伪代码/代价/落点）
- `APPENDIX.md` — 字段表、参数表、伪代码、端到端调用链、44 条锚点索引、术语、未验证项、取舍对照、锚点密度自查
- `notes/` — 6 篇 Agent Note（5 implemented + 1 rejected，verify 通过）
- `EXTRA_INDEX.md` — 所有额外文档索引（相对路径—内容—字数）

## 置信度与推荐精读指数
- 置信度：高（核心生成/模型/序列化/CLI/渲染主干 23 个文件全文精读并带锚点；无法验证的仅外部 PyPlatec 内部与运行结果） | 精读指数：★★★★☆（对世界生成、气候/生物群系与 2D 地图表现层研究价值高，但无运行时模拟与文明系统） | 原文报告：`reports/26-worldengine/REPORT.md`（约 15000 中文字符）
