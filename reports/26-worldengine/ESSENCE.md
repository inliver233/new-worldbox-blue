# 26-worldengine 精华提炼卡（ESSENCE）

> 每条固定五段：机制（带真实锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。共 12 条（下限 ≥8）。

### 精华 1：分阶段管线 + 冻结子种子表
- **机制**：`generation.generate_world`（`worldengine/generation.py:208-270`）先做 `rng = numpy.random.RandomState(w.seed)`，`sub_seeds = rng.randint(0, int32.max, size=100)`，把 `sub_seeds[0..8]` 固定分配给 Precipitation/Erosion/Watermap/Irrigation/Temperature/Humidity/Permeability/Biome/Icecap（`:222-233`），注释“0.19.0 之后不要换这里”（`:221`）；然后固定顺序调用 9 个 `XxxSimulation().execute(w, seed)`（`:235-268`）。
- **洞察**：把“阶段顺序”与“随机流”都当成需要版本锁定的公开契约；每个阶段拥有独立子种子，日后重排/新增阶段不会让旧世界的某一段随机序列整体漂移。这是低成本实现“可复现生成版本化”的关键。
- **可迁移模式**：`STAGE_SEEDS = {index: name}` 冻结表 + `seed_seq.spawn()`；每个阶段只接受 `(world, stage_rng)`；新增阶段只能从 `sub_seeds[9..97]` 取新槽位。
- **边界与代价**：仅锁住“库内随机流”；PyPlatec 跨平台、全局 RNG 调用（`plates.py:125-127`、`world.py:395`）仍破坏承诺；新增阶段若插在中间会改变后续阶段的输入图层（不可完全隔离）。
- **落点**：自研开档生成器直接用“每阶段独立 RNG + 冻结映射 + 管线版本号”，并把参数（含气候分位）一并写入存档。

### 精华 2：分位阈值（percentile threshold）代替绝对阈值
- **机制**：`find_threshold_f(map_data, land_perc, ocean=None, max=1000.0, mindist=0.005)`（`worldengine/simulations/basic.py:47-85`）对掩码数组做二分搜索，`count(e) = numpy.ma.masked_less_equal(mask, e).count()` 统计 `> e` 的未掩码格数，返回“恰有 `land_perc` 比例陆地高于该阈值”的值；被 `initialize_ocean_and_thresholds`（`generation.py:112-114`，top10% hill、top3% mountain）、温度 7 带（`temperature.py:18-26`）、降水（`precipitation.py:20-24`）、湿度 7 分位（`humidity.py:28-35`）、水文三级（`hydrology.py:76-79`）、渗透率（`permeability.py:15-19`）统一使用。
- **洞察**：绝对阈值在不同板块种子/地图尺寸/气候参数下会让山、极地、沙漠比例剧烈漂移；分位阈值只依赖“分布形状”，天然保证地图比例可控，且让 `--temps/--humidity` 直接成为“比例旋钮”。
- **可迁移模式**：伪代码：
  ```python
  def pct_threshold(a, p, mask):
      v = a[~mask]; target = len(v) * p; lo, hi = v.min(), v.max()
      while hi - lo > 1e-3:
          mid = (lo + hi) / 2
          if (v > mid).sum() > target: lo = mid
          else: hi = mid
      return (lo + hi) / 2
  ```
  配 `band = ("polar", th0), ("alpine", th1), ...` 这样的有序阈值表，随数据序列化。
- **边界与代价**：分位把“绝对气候”变成“相对气候”，无法表达“整个行星比地球冷/热”；地图上出现大量海洋时若忘记传掩码会把阈值拉偏（`generation.py:112-113` 当前就没传 ocean，源码注释“all (!) land”自相矛盾）；极端地图（全海/全陆）需退化处理。
- **落点**：自研游戏可把“地貌/气候带比例”作为导演参数（如 10% 山、12% 极地），在任意随机种子下稳定出图；对真实气候敏感的场景可同时保留“绝对阈值模式”。

### 精华 3：温度 = 纬度插值 × 轨道扰动 + 海拔递减
- **机制**：`temperature._calculate`（`worldengine/simulations/temperature.py:30-95`）：`distance_to_sun ~ N(1, 0.12/1.1774)` 后平方、`axial_tilt ~ N(0, 0.07/1.1774)` clamp ±0.5（`:57-66`）；`latitude_factor = numpy.interp(y/H - 0.5, [tilt-0.5, tilt, tilt+0.5], [0,1,0])`（`:79-81`）；8 octave simplex 噪声并左 1/4 环绕混合（`:84-88`）；`temp = (lat*12 + n)/13 / d²`（`:90`）；海拔只在线性山线以上生效：`drop=(e-mtn)/30`、`e > mtn+29` 取 0.033（`:93-95`）。
- **洞察**：用一个可解释的线性插值表达“最热纬度可随轴倾角移动”，用一个高斯变量表达“距离恒星整体冷暖”，再用噪声打破完美条带；全部 NumPy 向量化，成本极低。
- **可迁移模式**：`climate_field = (lat_curve(y)*W_lat + fbm(x,y)*W_noise)/norm / orbital_scale; if elev > snowline: *= lapse_factor(depth_above_snowline)`；纬度曲线可换成 `cos(lat)`/季节表。
- **边界与代价**：只产生条带+噪声的近似，无季节、无大气、无洋流；海拔参考山线（top3%）导致不同地图同一高程温度不同；`d` 全图一个值只缩放不产生梯度；噪声权重 1/13 很小，热带—极地带状明显。
- **落点**：自研 2D 世界用它做“开档气候底图”完全够用；若要更真实，补季节振幅表（按纬度）、海陆热力差、lapse rate 改以海平面为基准。

### 精华 4：降水 = 噪声底图 × 温度 gamma 曲线（且没有雨影）
- **机制**：`precipitation._calculate`（`worldengine/simulations/precipitation.py:31-109`）：`octaves=6, freq=64*6, n_scale=1024/height`；simplex 噪声 + 左 1/4 与平移 `+width` 采样线性混合做左右环绕（`:49-61`）；归一化 `p`,`t` 到 `[0,1]`；`curve = t^γ*(1-o)+o`，`p' = p*curve`，再归一化到 `[-1,1]`（`:64-107`）。`gamma_curve=1.25, curve_offset=0.2` 可经 CLI `-gv/-go` 调（`cli/main.py:416-432`）。
- **洞察**：Holdridge 世界里冷区最大持水量低，若降水与温度独立，会出现大片“极地沙漠”；乘一条下界为 `o` 的 gamma 曲线让冷区自动变干，是极省算力的“生态合理性修正”。
- **可迁移模式**：`p = normalize(fbm(x*scale,y*scale)); t = normalize(temp); precip = normalize(p * ((t**g)*(1-o)+o))`；若补雨影：沿盛行风扫列，`moisture` 每格加蒸发、遇山按 `Δh` 凝结扣除，背风 `exp(-Δh/H)` 衰减后再乘本曲线。
- **边界与代价**：源码**没有** `elevation` 输入、没有风向/雨影/海洋距离（README 宣称雨影为不实 `[归纳]`）；温度曲线是全局映射，山区与沿海没有独立差异；降水值域 `[-1,1]` 无量纲，仅用于分位分级与河流流量权重。
- **落点**：可先照搬底图+gamma 曲线，再自行叠加“风向带 + 山地雨影”阶段（`[推断]` 约 100 行向量化伪代码）；在自研里降水可直接驱动生物群系、河流与作物/农业产出。

### 精华 5：河流侵蚀的五步闭包与“几何式河谷”
- **机制**：`ErosionSimulation.execute`（`worldengine/simulations/erosion.py:37-73`）：① `find_water_flow` 4 邻最陡下降写 `water_path`（`:75-122`）；② `river_sources` 沿流向把降水累加到下游，山地且 `>= RIVER_TH(0.02)` 且与已有源距离 ≥9 的格成为河源（`:125-173`）；③ `river_flow` 从源追踪：遇已有河并入、入海结束、最陡下降、否则 `findLowerElevation` 半径 1..40 找圈内最低、A* 接地/环绕接边、失败成湖（`:175-338`，`astar.py:212-231`）；④ 对每条河 `cleanUpFlow` 压平河床 + `river_erosion` 半径 2 侧壁 `newElevation = e + (river_e - e)*curve`（邻格 0.2、距 2 格 0.05）（`:281-379`）；⑤ `rivermap_update` 沿河累加降水（`:381-394`），`lake_map[ly,lx]=0.1`（`:70`）。
- **洞察**：用“汇流阈值 + 半径 2 抬升”替代昂贵的物理侵蚀方程，既得到分叉河网视觉，又让河两侧自然形成谷地；河源限定在山地避免平原凭空生河；源间距 9 防止“毛刺河”。
- **可迁移模式**：若性能允许可直接照搬；大地图建议换 D8/D-infinity + priority-flood 填洼 + 按高程降序累加 `flow_acc`（`O(WH log WH)`），侵蚀用 `k*A^m*S^n` 或保留线性侧壁。
- **边界与代价**：`river_sources` 最坏 `O((WH)²)`、`findLowerElevation` 每步最多 1600 格扫描、朴素 A*（open 线性扫描/10000 上限）；`wrap=True` 与边界强制海洋语义冲突；`cleanUpFlow` 初始 `celevation=1.0` 假设河源 ≤1.0；`erosion.py:377` 打印分支有 `data[r,x]` 潜在 bug；湖泊无面积/水位（仅 0.1 标记）。
- **落点**：自研可在开档时离线跑（可接受秒级），或改为向量化汇流；产出的 `river_map`/`lake_map` 可直接用于寻路代价、灌溉、港口/定居点评分与地图表现。

### 精华 6：雨滴粒子水量图（Monte Carlo runoff）
- **机制**：`WatermapSimulation`（`worldengine/simulations/hydrology.py:11-80`）：`n=20000` 个随机陆地起点（`world.random_land`，`world.py:383-398`）；每滴在 8 邻中找“高程+已有水”更低的格，权重 `dq = int(pos_elev - e) << 2`，按 `q * dq / tot_lowers` 分流，`ql > 0.05` 才递归继续，没有更低邻格则把 `q` 全部沉积（`:18-57`）；阈值 `creek/river/main river` 为 5%/2%/0.7% 陆地分位（`:77-79`）。
- **洞察**：与解析式河流（精华 5）互补：河水图反映“哪里汇水多”（流域/河谷/洪泛风险），且不需要全局拓扑排序，递归深度受 `ql>0.05` 衰减自然限制；权重取整 `<<2` 兼顾简单与确定性。
- **可迁移模式**：带显式栈的迭代版本 `stack=[(pos,q)]; while stack: ...` 避免 Python 递归；对每滴用局部种子；可把“水量+海平面”用于洪涝、湿地、沼泽判定。
- **边界与代价**：依赖全局 RNG 抽起点（破坏库级可复现）；每滴每步调用 `tiles_around` 生成列表（`TODO: switch to numpy`，`:28`）；比较 `elevation+watermap` 但没有蒸发/下渗/湖泊回流；20000 是写死常量，地图越大越稀疏；阈值分位依赖 `find_threshold_f` 的精度。
- **落点**：自研若只想要“径流强度底图”，用 5000–20000 滴水即可在开档时完成；若做 WorldBox 式实时洪水/降雨玩法，可把它抽成“每帧少量雨滴”的增量系统（需改沉积与蒸发）。

### 精华 7：海洋距离衰减核 → 湿度 → Holdridge 二维生命带
- **机制**：① `IrrigationSimulation`（`simulations/irrigation.py:13-54`）：对每个海洋格，把 `watermap[y,x] / logs` 累加到半径 10 的陆地切片，`logs = ln(sqrt(dx²+dy²)+1)+1`（`:24-27,45-50`）；② `HumiditySimulation`（`humidity.py:15-36`）：`data = (precip*1.0 - irrigation*3)/4`，再按 `humids` 取 7 个陆地分位；③ `BiomeSimulation`（`simulations/biome.py:10-116`）：7 温度带 × 8 湿度级嵌套 if/elif 得 41 注册名之一；④ `biome.py:13-38` 元类自动注册 + `biome.py:271-284` 排序索引。
- **洞察**：用“距海距离核”这种极便宜的卷积近似“海洋水汽可达性/地下水”，让内陆更干、沿海更湿；再用两张分位“气候表”查 Holdridge 表，得到 39 种陆地生物群系，视觉/生态多样性高而计算量是 `O(WH)` 的核累加。
- **可迁移模式**：`irrigation` 核可换成“距海距离的指数衰减”或“离大河距离”；`biome_id = LOOKUP[temp_band][humidity_band]`（外置 JSON/数组，`uint8` 枚举）；湿度级用真实百分位键。注意源码用**减号**（高 irrigation 更干，`humidity.py:20-23`），若想表达“近海更湿”需改加号并重新校准权重。
- **边界与代价**：灌溉只从海洋出发，大陆内部大湖/大河不贡献；核半径 10 写死；`humids` 键名 `"87"` 对应 5.9% 分位（方向反直觉，`humidity.py:28-35`、`world.py:576-628`）；`biome` 用 `object` 数组存字符串；`"bare rock"` 无注册类；`Sea` 类从不产出。
- **落点**：自研可把“海陆距离场 + 分位湿度 + Holdridge 查表”作为开档生态层；之后每个格子的 biome 决定树木/动物/作物/建筑权重，是 WorldBox 式生态玩法最划算的底层。

### 精华 8：海冰概率生长模型
- **机制**：`IcecapSimulation._calculate`（`worldengine/simulations/icecap.py:21-93`）：只对海洋格；`max_freeze_percentage=0.60`（最冷的 60% 冷区可结冰）、`freeze_chance_window=0.20`、`surrounding_tile_influence=0.5`；`freeze_threshold = (polar_th - temp_min)*0.60`，`chance = interp(T, [Tmin, Tc, Th], [1, 1, 0])`；3×3 `solid_map` 邻域固体数映射到 `[-1,1]` 再加 `±0.5`；`rng.rand() <= chance` 则结冰，厚度 `freeze_threshold - (T - Tmin)`（`:36-93`）。
- **洞察**：极简元胞+概率模型就能得到“靠近陆地/已有冰的海面更容易结冰”的渐变冰盖，比硬阈值自然；厚度与温度差线性，便于渲染冰盖图/影响航运。
- **可迁移模式**：`p = clamp(interp(T, [Tmin, Tc, Th], [1,1,0]) + interp(count_solid_neighbors, [0,8], [-1,1])*0.5); if rng() < p: ice += thickness`；用固定局部 RNG 可复现。
- **边界与代价**：`world.is_ocean((x,y))` 每格 Python 调用 + 双循环；边界一圈跳过邻域修正（`:80`）；不冻结河流/湖泊（`TODO:11`）；没有融化/季节；阈值取 temperature 第一个阈值（polar）。
- **落点**：自研做极地海洋/冻港/冰上通行时可直接用；要实时融化/结冰可每帧对少数边界格重算。

### 精华 9：Layer 字典 + 阈值/分位随数据走 + protobuf/HDF5 双格式
- **机制**：`World.layers: dict[str, Layer]`（`worldengine/model/world.py:102`）；`Layer(data)`、`LayerWithThresholds(data, thresholds: list[(name, value|None)])`、`LayerWithQuantiles(data, quantiles: dict[str,float])`（`:35-73`）；setter 强制 `(height,width)`（`:685-878`）；protobuf `.world` schema `World.proto:1-116`，首两字段 magic “Woen” 与版本 hash（`world.py:207-214`）；HDF5 用 group/dataset 镜像（`hdf5_serialization.py:9-109,123-227`）；CLI 加载只认 protobuf（`cli/main.py:247-255`）。
- **洞察**：把“分类阈值”和“分位字典”与栅格数据存在同一个世界对象并一起序列化，读档后查询/渲染不需要重跑模拟；两种标准格式（protobuf 跨语言、HDF5 科学计算）覆盖不同下游。
- **可迁移模式**：`LayerSpec{name,dtype,kind,persist}` 注册表 + `World.layers` + `world.meta`；写档带 schema 版本与迁移函数表 `MIGRATIONS = {1: v1_to_v2}`；对矩阵用 `np.asarray` 的批量写/读（而非逐格 `tolist()`/Python 循环）。
- **边界与代价**：`GenerationData` 只有 `seed,n_plates,ocean_level,step`，**丢 temps/humids/gamma_curve/curve_offset/fade_borders**（`World.proto:44-49`）；版本字段写入但不校验/迁移（`world.py:220,289-370`）；HDF5 `load_world_to_hdf5` 命名相反且 CLI 未接；`watermap.thresholds` 实为 dict 但被 `LayerWithThresholds` 包装；protobuf 逐格读入/`numpy.vectorize` 写 biome 都是 Python 循环；512² 多 double 图层文件大。
- **落点**：自研必须把“生成参数全集 + 管线/存档版本 + biome 名称表”写进存档并实现迁移；图层元数据随数据走的设计可直接用。

### 精华 10：程序化古地图的“群组掩码 + 字符画图案 + 防重叠”
- **机制**：`draw_ancientmap`（`worldengine/drawing_functions.py:358-560`）：`scaled_ocean` 用 `numpy.repeat` 放大（`:377`）；`borders` 用 `count_neighbours(scaled_ocean)>0` 得海岸线，`border_neighbours[6]/[9]` 预计算（`:379-386`）；`_find_mountains_mask` 以 `elevation>mountain_level` 为源、`count_neighbours(...,3)` 求邻域和、阈值 32、/4 得宽度（`:60-77`）；`_build_biome_group_masks` 对 13 个 `BiomeGroup` 分别生成掩码（`:79-98`）；按顺序 `_draw_biome(name, func, w, h, r)` 用硬编码像素偏移的森林/沙漠/山体图案绘制，并在 `biome_masks[y-r:y+r+1, x-r:x+r+1]=0` 清空邻域防止叠加（`:406-433,498-509`）；山脉 `h=3+int(world.level_of_mountain(...))`，遇海岸 `border_neighbours[r]<=2` 跳过（`:512-538`）；通道 `anti_alias_channel(...,1)` 抗锯齿（`:469`）。
- **洞察**：不依赖任何美术资产或 Pillow，纯数组/像素操作即可生成“手绘羊皮纸风”地图；群组掩码与多继承让“生态分类→地图图案”解耦；边界邻域缓存使“图案不压海岸线/不重叠”可控。
- **可迁移模式**：`mask = repeat(count_neighbours(mask, r), factor)`；`for group in GROUPS: for y,x in mask: draw_pattern(); clear_box()`；图案函数用相对坐标常量表（forest/desert/mountain/glacier）；可把像素偏移表外置为 JSON，或改成 SVG/Canvas 画刷。
- **边界与代价**：纯 Python 双循环 + `set_pixel`，`resize_factor=3` 时 9 倍像素；图案硬编码、与分辨率和 `factor` 强耦合（山/树比例随 factor 改变）；`_dynamic_draw_a_mountain` 未完成且引用泄漏变量；`borders` 的 `count_neighbours` 需 `numpy.rint` 规避浮点误差（源码自注 `:66-70`）；测试依赖外部 blessed 图。
- **落点**：WorldBox 式地图若要做“世界地图/历史地图/势力图”，可复用群组掩码+图案化思路（转为图块/贴图渲染），并把 `resize_factor` 交给缩放手柄而不是重复放大像素。

### 精华 11：卫星视图与温度-湿度散点图（自带 QA 工具）
- **机制**：`draw_satellite`（`worldengine/draw.py:380-494`）：`get_normalized_elevation_array` 把陆/海分别归一到 128..255/0..127（`:237-260`）；`get_biome_color_based_on_elevation` 对陆格加 `±15` RGB 噪声，按 `elev > 215/175/160/145` 叠加不同噪声并与 `MOUNTAIN_COLOR` 平均、再加 `elev/10` 亮度（`:12-46,262-325`）；冰盖覆写近白；3×3 平滑；河流/湖泊偏色；西北向 5 格均值差×9 做山体光照（`:466-494`）。`draw_scatter_plot`（`:642-755`）在 512² 画布上画温度 x 湿度：灰色块表示 Holdridge 不存在组合、黑线为阈值、红线为 gamma 曲线、每个陆地格按温度/湿度着红蓝分量打点。
- **洞察**：散点图既是视觉效果也是**调参 QA 工具**——调 `-gv/-go` 时可直接看陆地格是否落在灰色“不可能区”、是否被 gamma 曲线合理约束；卫星图把群系色、噪声、高程明暗与河湖叠加成“像地球”的观感，展示层完全由数据驱动。
- **可迁移模式**：`rgb = base_biome_color + noise(±N) + elevation_tint + hillshade(prev_n_mean)`；散点图可直接在自研地图编辑器中实时显示“生物群系相图”。
- **边界与代价**：逐像素 Python + 3×3 邻居求和、噪声用局部 `RandomState(world.seed)`；阈值硬编码 145/160/175/215 与 `size=512`；与 `biome` 字符串表强绑定；没有阴影/光照方向配置；卫星图仅静态离线。
- **落点**：自研可以用同样“噪声+群系色+高程明暗”做 2D 地图缩略图；把散点图作为世界生成质量检查面板。

### 精华 12：可复现测试三件套：blessed 图 + 噪声金值 + RNG 序列锁
- **机制**：`tests/draw_test.py:19-76` 的 `_assert_img_equal` 读 `worldengine-data/tests/images/<name>.png` 逐像素比较并在差异时报首个像素；`tests/blessed_images/generated_blessed_images.py:29-51` 从固定 `seed_28070.world` 重生成 13 张 blessed 图；`tests/simplex_test.py:1-10,209-240` 用 `GOLDEN` 表对照旧 `noise` C 扩展（float32 容差 1e-6）并测数组/标量一致、输出有界；`tests/simulation_test.py:22-50` 固定 `numpy.random.seed(12345)` 断言水文后 `randint(0,100)` 为 98/59；`tests/biome_test.py:35-110` 锁死 41 个名↔索引；`tests/generation_test.py:43-201` 锁死 11×11 海深矩阵；`tests/data/data_generator.py:7-9` 说明用离线数据规避 PyPlatec 跨平台差异。
- **洞察**：在一个“随机 + 平台相关 + 多阶段”的生成器里，仅仅断言“不崩”远不够；用固定世界+金值/像素快照/RNG 消耗序列把“无意改变生成结果”变成可检测的回归，代价低且非常有效；同时明确哪些兼容性是刻意锁定的（索引、种子映射）。
- **可迁移模式**：① 固定种子世界 → 逐层哈希/像素快照（必要时容差）；② 纯函数数值金值表（噪声/分位/单步迭代）；③ RNG 消耗序列测试（改实现前明确是否要兼容）；④ 把外部平台相关（C 扩展）固定为离线 fixture。
- **边界与代价**：blessed 测试依赖外部 `worldengine-data` 仓库（CI 需 checkout 第二仓库，`.github/workflows/ci.yml`），不同 NumPy/PNG 库版本或浮点差异可能导致误报；Windows 上大量生成测试被 skip（`tests/generation_test.py:15`），核心生成回归覆盖不足；`serialization_test.py:52` 注释掉全等断言；性能无基准。
- **落点**：自研世界生成应保留“种子→快照哈希/截图”回归与纯函数金值；把跨平台差异大的模块（外部 C/浮点）隔离成可替换后端并锁 fixture。
