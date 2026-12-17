# 26-worldengine 逐文件精读台账（READING_LOG）

- 仓库：`repos/26-worldengine`（commit `3b9113ecfad884cab4b32081d138a15e6262ada8`，版本 0.20.0）
- 统计：仓库 80 文件、49 个 `.py`；`worldengine/` 包内 Python 约 6227 行；测试 11 个 `*_test.py` 共 49 个 `def test_*`。
- 精读核心文件（全文）≥23 个；本台账共登记 34 行（含测试/文档/配置）。
- 阅读方式说明：**全文** = 用 Read 从第 1 行读到文件末尾（超长文件分 2–4 段连续 Read 覆盖全文）；**分段** = 读主要区段并核对其余区段；**检索** = `rg`/`grep` + 少量 `sed -n` 定向核对；**摘要** = 只读头部/清单未逐行。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---:|---|---|---|---|
| `worldengine/plates.py` | 141 | 全文 | 板块入口/总装配 | ① PyPlatec 全部参数与 `while is_finished/step` 循环；② `world_gen` 预处理六步装配；③ 注释“高度图×2000≈地球尺度” | `:21-58`、`:61-89`、`:92-141` |
| `worldengine/generation.py` | 270 | 全文 | 地形预处理 + 管线编排 | ① `center_land` 行列和 argmin+roll；② `fill_ocean` 边界 BFS 与分位阈值 `find_threshold_f(e,0.10/0.03)`；③ `generate_world` 100 子种子表与 9 阶段顺序、`include_biome` 未检查 | `:22-44`、`:77-118`、`:144-193`、`:208-270` |
| `worldengine/step.py` | 53 | 全文 | 生成深度开关 | ① 三个布尔标志；② `Step.plates()` 把三者全置 True，与名字/文档矛盾；③ `get_by_name` 对未知名字直接抛异常 | `:7-12`、`:15-22`、`:25-50` |
| `worldengine/cli/main.py` | 783 | 全文 | CLI/操作分发/种子 | ① 五操作 `world|plates|ancient_map|info|export`；② `numpy.random.seed(seed)` 与种子范围 0..65535；③ 默认输出五张 PNG、手写 protobuf tag varint 校验、`load_world` 只支持 protobuf | `:37`、`:42-114`、`:196-255`、`:276-525`、`:564-570` |
| `worldengine/model/world.py` | 915 | 全文 | 核心数据模型/查询/序列化 | ① `World.layers` dict + 三种 Layer；② protobuf 逐行矩阵写读与 magic/version hash；③ 山脉/温度/湿度判定与 property 形状校验 | `:35-110`、`:131-370`、`:431-628`、`:685-915` |
| `worldengine/simulations/temperature.py` | 95 | 全文 | 温度 | ① 轨道高斯参数（HWHM 0.12/0.07）；② 纬度 `numpy.interp` 随轴倾角偏移；③ 公式与海拔递减（/30、0.033、mtn+29） | `:14-27`、`:57-95` |
| `worldengine/simulations/precipitation.py` | 109 | 全文 | 降水 | ① 6 octave simplex + 左 1/4 环绕混合；② 温度 gamma 曲线 `t^γ(1-o)+o` 调制并归一化 [-1,1]；③ 确认无雨影/高程输入 | `:31-109` |
| `worldengine/simulations/erosion.py` | 393 | 全文 | 河流侵蚀 | ① 流向/河源（RIVER_TH=0.02、源距 9）；② 河道路径汇合/环绕/A*/成湖；③ 河谷侧壁 `curve 0.2/0.05` 与 `rivermap_update` | `:37-73`、`:75-173`、`:175-338`、`:340-394` |
| `worldengine/simulations/hydrology.py` | 80 | 全文 | 雨滴水文 | ① 20000 雨滴递归、`dq=int(Δe)<<2`、`ql>0.05`；② 8 邻 `tiles_around`；③ creek/river/main 分位 5%/2%/0.7% 与全局 RNG 约束 | `:17-80` |
| `worldengine/simulations/irrigation.py` | 54 | 全文 | 海洋距离衰减 | ① 半径 10 核 `ln(√(dx²+dy²)+1)+1`；② 海洋格向陆地切片累加；③ 性能注释（迭代/内存） | `:13-54` |
| `worldengine/simulations/humidity.py` | 36 | 全文 | 湿度合成 | ① 权重 1:3 的减法公式；② 7 个分位与键名反向语义；③ `humids` 默认值来源 | `:15-36` |
| `worldengine/simulations/permeability.py` | 32 | 全文 | 渗透率 | ① 独立 6 octave simplex（无缩放/环绕）；② 分位 0.75/0.25；③ 全仓库无消费者（未用图层） | `:23-32` |
| `worldengine/simulations/biome.py` | 116 | 全文 | Holdridge 分类 | ① 7 温度带 × 8 湿度级嵌套 if/elif；② `object` 数组存字符串；③ `"bare rock"` 兜底无注册类、`cm` 恒空 | `:10-116` |
| `worldengine/simulations/icecap.py` | 93 | 全文 | 海冰 | ① max_freeze 0.60/window 0.20/influence 0.5；② 3×3 固体邻域修正 + RNG 判定；③ 厚度线性刻度与 TODO | `:21-93` |
| `worldengine/simulations/basic.py` | 85 | 全文 | 分位阈值工具 | ① `find_threshold_f` 掩码二分（统计 >e）；② 区间 [-1000,1000]、精度 0.005；③ `find_threshold` 整型版未用 | `:4-85` |
| `worldengine/biome.py` | 284 | 全文 | 生物群系注册/群组/索引 | ① 元类自动注册 + 去驼峰；② 41 个 Biome 类 + 13 个群组多继承；③ 排序索引映射 271-284 | `:8-38`、`:41-99`、`:102-264`、`:271-284` |
| `worldengine/common.py` | 191 | 全文 | 公共工具 | ① `anti_alias` 可分离卷积（11 权重/循环边界）；② `count_neighbours`；③ `_equal` 递归比较（TODO 移除） | `:61-156`、`:159-191` |
| `worldengine/simplex.py` | 98 | 全文 | 噪声 | ① float32 纯 NumPy 移植 `_noise2/snoise2`；② fBm persistence 0.5/lacunarity 2.0；③ 与旧 C 库逐位兼容说明 | `:1-6`、`:40-98` |
| `worldengine/astar.py` | 231 | 全文 | A* 寻路 | ① Node/AStar 三个列表与线性 open；② 4 邻 + 曼哈顿启发 + 高度值代价 + 10000 上限；③ 迷宫测试 39 点 | `:21-136`、`:153-231` |
| `worldengine/imex/__init__.py` | 167 | 全文 | GDAL 导出 | ① datatype 映射与 ENVI 中转；② resize/scale/subset 参数与命名 `path-bpp.ext`；③ GDAL 缺失退出 | `:14-49`、`:52-167` |
| `worldengine/hdf5_serialization.py` | 227 | 全文 | HDF5 存取 | ① group/dataset 层级与 `write_direct`；② `load_world_to_hdf5` 命名与读取分支；③ 同样缺 temps/humids/gamma | `:9-109`、`:123-227` |
| `worldengine/image_io.py` | 296 | 全文 | PNG I/O | ① PNGWriter 字段/`set_pixel` 补全/`complete`；② dtype 选择与 `flatten("C").tolist()`；③ PNGReader 测试用 | `:32-270`、`:272-296` |
| `worldengine/draw.py` | 849 | 全文（分段 4 段，颜色表抽样） | 渲染/卫星图/散点图 | ① 41 项群系色表与卫星色表；② 卫星图 4 步（噪声/平滑/河湖/光照）；③ 散点图与 gamma 曲线、precipitation 画湿度的 FIXME | `:12-46`、`:51-146`、`:380-494`、`:544-578`、`:642-755`、`:763-849` |
| `worldengine/drawing_functions.py` | 542 | 分段（1-140、180-560） | 古地图绘制 | ① 山脉/群组掩码；② 字符画式森林/沙漠/山体；③ 古地图主循环/边界缓存/时间打印 | `:60-98`、`:109-283`、`:335-355`、`:358-560` |
| `worldengine/World.proto` | 116 | 全文 | 存档 schema | ① proto2 字段号 1–36；② `GenerationData` 仅 4 字段；③ Double/Boolean/Integer Matrix 嵌套 | `:1-116` |
| `worldengine/protobuf/World_pb2.py` | 50 | 全文 | 生成代码 | ① 由 protoc 6.33.1 生成；② 序列化描述符含全部字段；③ 与运行依赖 >=4.21 的版本落差 | `:1-12`、`:20-25` |
| `worldengine/basic_map_operations.py` | 24 | 全文 | 通用工具（死代码） | ① `distance`/`index_of_nearest`；② 仅测试引用，worldengine 内无调用 | `:1-24` |
| `worldengine/__main__.py` / `__init__.py` / `version.py` | 8 / 3 / 1 | 全文 | 入口/版本 | ① `python -m worldengine` 路径补丁后调 `cli.main.main`；② 导出 `__version__` | `__main__.py:1-8`、`version.py:1` |
| `tests/generation_test.py` | 205 | 全文 | 测试 | ① 32×16 不爆炸测试 + Windows skip；② 海深 11×11 期望矩阵逐格断言；③ center_land 边界均值断言 | `:15-19`、`:43-201` |
| `tests/simulation_test.py` | 82 | 全文 | 测试 | ① 水文固定 RNG 状态（98/59）与 (4,4)=0、 (3,5)=4.20750776；② 无陆地不崩；③ random_land 只返回陆地 | `:22-79` |
| `tests/serialization_test.py` | 59 | 全文 | 测试 | ① protobuf 往返逐层比较；② HDF5 往返；③ `assertEqual(w, unserialized)` 被注释 | `:19-31`、`:34-55` |
| `tests/biome_test.py` | 139 | 全文 | 测试 | ① 41 项 name↔index 金值锁定；② `BiomeSimulation` 测试仅调用无断言 | `:35-110`、`:128-131` |
| `tests/simplex_test.py` | 241 | 全文 | 测试 | ① 金值表对照旧 C 库（TOLERANCE 1e-6）；② 数组/标量一致、输出 ≤1、octaves 校验 | `:1-10`、`:209-240` |
| `tests/draw_test.py` + `tests/blessed_images/generated_blessed_images.py` | 180 + 57 | 全文 | 测试 | ① blessed 图逐像素比对（`_assert_img_equal`）；② 固定 seed_28070 世界生成 13 张图 + rivers factor2 | `draw_test.py:19-76`；`generated_blessed_images.py:29-51` |
| `tests/cli_test.py` / `tests/astar_test.py` / `tests/common_test.py` / `tests/drawing_functions_test.py` / `tests/basic_map_operations_test.py` | 120 / 68 / 54 / 37 / 25 | 全文 | 测试 | ① CLI 参数校验与 smoke；② A* 迷宫 39 点；③ anti_alias 数值、Counter、gradient、index_of_nearest | 各文件 `:1-end` |
| `README.md` / `CHANGELOG.md` / `manual/*.rst` | 376 / 84 / 81+100+… | 全文/分段 | 文档 | ① 宣称雨影（不实）、Python 3.9+（不一致）；② 0.19/0.20 变更与移除 pickle；③ Holdridge 二维说明与 CLI/Holdridge 默认分位解释 | `README.md:17,57,214,359`；`CHANGELOG.md:1-19`；`manual/biomes.rst:11-73`；`manual/cli.rst:1-100` |
| `Dockerfile` / `setup_venv.sh` / `bin/run_in_docker.sh` / `pyproject.toml` / `setup.py` | 19 / 约 200 / 14 / 133 / 77 | 摘要/检索 | 构建配置 | ① 三方 Python 版本口径不一；② 依赖 PyPlatec 1.4.3/pypng/numpy/protobuf + 可选 hdf5/gdal；③ console script 入口 | `pyproject.toml:15,29-64,74`；`setup.py:31`；`Dockerfile:1`；`setup_venv.sh:15` |

**未读文件与原因**
- `docs/Biomes.html`（26 KB）：仅用 `rg` 扫标题/关键字，未逐节阅读；内容为生物群系静态说明，核心分类逻辑已从 `simulations/biome.py` 与 `manual/biomes.rst` 核实。
- `biomes.scm`（24 KB）：全仓库无任何代码/文档引用（`rg biomes.scm` 无命中），判断为遗留资源，未逐行阅读。
- `worldengine/protobuf/__init__.py`、`worldengine/simulations/__init__.py`、`worldengine/cli/__init__.py`、`worldengine/model/__init__.py`：空文件（0 字节）。
- `tests/data/` 外部数据文件、`worldengine-data` 仓库（`seed_28070.world` 与 blessed 图片）：不在本仓库，未读取（不可访问其他 repos/外部目录）。
- `uv.lock`（208 KB）：仅确认存在，未逐行阅读；依赖版本以 `pyproject.toml` 为准。
- `manual/Makefile`、`setup_venv.sh` 中后段、`.pre-commit-config.yaml`、`tox.ini`、`setup.cfg`、`.github/workflows/release.yml`：只读头部/摘要，与运行机制无关。
