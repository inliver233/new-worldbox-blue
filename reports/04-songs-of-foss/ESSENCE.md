# 04-songs-of-foss 精华提炼卡（ESSENCE）

> 每条：机制（带真实锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。路径相对 `repos/04-songs-of-foss/`。共 20 条。

### 精华 1：分层世界生成状态机 + 固定阶段管线

- **机制**：`wg.states` 枚举（`idle/init/phase_01/cleanup/post_tectonic/phase_02/constraints_failed/error/completed`，`sote/libsote/world-generator.lua:4-17`）驱动 `get_gen_coro`（`:242-286`）；阶段 02 在 `gen_phase_02()`（`:171-227`）里按硬编码顺序调用 `gen-rocks → gen-climate → 初始水体 → 初始水流 → 冰川(含母质) → 动态湖泊 → 河流 → 火山灰/沙丘/减薄/基岩缓冲/泥沙/冲积质地/冲积土 → recalc_waterflow`，每个模块统一 `xxx.run(world)`。
- **设计洞察**：环境量的依赖关系是 DAG，拆成只读写共享 SoA 数组的独立阶段后，可单测、可调序、可临时禁用某阶段做诊断，也能把昂贵阶段放到协程里按帧让出。`check_constraints()` 返回恒 true（`:114-116`）是预留给“生成结果验收/重试”的钩子。
- **可迁移模式**：`enum GenState` + 阶段注册表 `{name, run, enabled, profilingTag}`；每个阶段声明“读哪些层、写哪些层、是否随机”，运行时校验依赖顺序。
- **边界与代价**：阶段间靠共享可变数组 + 未文档化的暂存区约定传递中间量（`world-generator.lua:139-148` 临时改质地再清空），没有显式 schema；阶段顺序一改就可能破坏隐式前置条件（如 `gen-alluvial-soils` 依赖 `gen-sediment-load` 写入的 `wb.sand_load`）。
- **对自研落点**：把 WorldBox-like 的地形→气候→水文→土壤→植被→群系做成同样的一等公民管线；用数据清单管理阶段输入输出，而不是散落在各函数里。

### 精华 2：粗格气候格网 + 双线性上采样 + 高程递减

- **机制**：气候在独立 `256×256` 等距圆柱格网求解（`sote/game/entities/world.lua:94`；`sote/game/climate/utils.lua:39-122`）；tile 用 `get_tile_lerp_factors` 对 4 个格双线性插值（`utils.lua:124-152`、`:154-179`），温度按 `TEMP_DELTA_PER_KM = 4.3` 随高程递减（`utils.lua:168-171`）；只有 1 月/7 月端点，其余月线性插值（`sote/libsote/world.lua:408-422`）。
- **设计洞察**：气候是大尺度光滑场，在 1,004,672 个 tile 上逐格积分纯属浪费；65,536 格把计算压低约 15 倍，双线性保证 tile 级连续；把海拔单独扣减（而不是在格网平均高程上算温度）保留山地垂直带。
- **可迁移模式**：`ClimateGrid[N×N]` + `sample_bilinear(lat, lon)`；`TempDeltaPerKm` 作为配置；月内插值用 `lerp(jan, jul, 1 - |m-6|/6)`。
- **边界与代价**：256×256 在 1,000 万格尺度或小区域地图上分辨率需自适应；气候不随运行期地形/季节实时变化；两季近似丢失春秋细节。
- **对自研落点**：WorldBox-like 可用 128×64 或 256×128 的粗格网，tile 取值时叠高程递减；每隔 N 个游戏年或玩家使用“气候工具”时重跑一次粗格网即可。

### 精华 3：可解释的标量天气候分量分解与“经向陆海盈余”移动带

- **机制**：`buffer-tile-data.run_hex`（`sote/game/climate/buffer-tile-data.lua:17-21`）依次算：距海 BFS（`calculate-distance-to-sea.lua:3-101`）→ 每经度列南北半球陆地加权盈余 `saldo_north/south`（`calculate-saldo.lua:8-35`）→ 用盈余把 Hadley（24°±10°）、ITCZ（1 月 -8°±15°、7 月 8°±15°）、地中海（32°±8°）带整体偏移（`calculate-saldo-based-zones.lua:9-39`、`:43-65`）→ 双向扫描大陆度/雨影（`calculate-continentality.lua:4-118`）→ 6 次 5 点平滑（`post-process-tile-data.lua:27`、`:56`）→ 合成（`climate-simulation.lua:35-275`）。
- **设计洞察**：把复杂气候拆成少数人类可命名的分量（副热带高压、赤道辐合带、西岸地中海、内陆干燥、雨影、大尺度环流），每个分量一行公式、一组常量；整条管线无迭代求解、无偏微分方程，纯标量场 + 前缀扫描，稳定且可调。
- **可迁移模式**：气候 = `base(lat) + Σ feature_band(center_shifted_by_land_saldo) * gaussian_or_linear_band`；所有常量集中在模块顶部（`climate-simulation.lua:4-33`）。
- **边界与代价**：公式多为经验标定（`*2/3` 连作者都说 “don't ask me why”，`calculate-continentality.lua:113`）；只有标量风速无风向；洋流仅原版 DLL 有；ITCZ 带高度经验化。
- **对自研落点**：先做“纬向基温 + 距海 + 内陆度 + 雨影 + 两三个经向带”即可获得很像样的世界；把每个分量做成可在调试热图里单独查看的图层。

### 精华 4：双向扫描 + `sigmoid(±k·lat)^6` 加权：用一趟前缀扫描廉价模拟盛行风

- **机制**：`calculate-continentality.lua:4-118` 对每行分别从左到右、从右到左扫描：从水格出发，陆地累加 `cont += (1/N)*0.5`，遇水衰减 `cont -= (1/N)*0.5*4`；雨影随爬升 `Δelev/10000` 增加、每步 `-(1/N)*6` 衰减、遇水 `-water_fraction*(1/N)*30`；两方向结果按 `w_LR = sigmoid(6·lat/90)^6 + sigmoid(-6·lat/90)^6` 融合。低纬以向东为主、中纬以向西为主，对应信风/西风带。
- **设计洞察**：无需风向网格与平流迭代，只需两次 O(N×N) 扫描就能让“迎风坡多雨、背风坡干旱、西岸地中海”自然出现；平滑与融合公式全部是解析函数，极易移植。
- **可迁移模式**：`for dir in {+1, -1}: scan_row(dir)`；`true = LR*w(lat) + RL*(1-w(lat))`；每行无水源时 `cont=1, rs=0`（`:65-80`）。
- **边界与代价**：扫描起点依赖“行内存在水格”，无水的极大陆行直接判 `cont=1`；分辨率低时雨影长度不物理；两个已知死代码/重复邻居缺陷（`:46`、`calculate-distance-to-sea.lua:84/92`）。
- **对自研落点**：在平面/球面网格上都能直接复刻；若地图有东西边界环绕，注意横向 wrap（本实现 `get_x` 环绕，`utils.lua:13-25`）。

### 精华 5：按高程排序的单趟多流向汇流 + 大河不蒸发

- **机制**：`world:create_elevation_list()`（`sote/libsote/world.lua:469-472`）用 FFI 堆排序得降序索引；`process_waterflow` 按序调用 `process_tile_waterflow`（`calculate-waterflow.lua:51-367`）：降水/积雪/融雪 → 下渗（容量 = 质地加权 × 土层深 × 5000，`:220`）→ 土壤水 → 蒸发（`<6000` 且 T>0 时 `sqrt(water)/humidity`，`:290-301`）→ 按 `(e_tile - e_nbr)/Σ` 把剩余水全部分给所有更低邻居（`:303-333`）。
- **设计洞察**：“先按高程排一次序，再单趟处理”同时解决了流向判定与汇聚顺序（下游格一定后处理，能拿到上游全部来水），把迭代松弛变成 O(N log N) 一次过；`post-tectonic` 消平等高（`post-tectonic.lua:5-27`）是这套单趟算法的硬前提。“`>=6000` 永不蒸发”保证大河（所谓 Nile）不会在沙漠中蒸发消失。
- **可迁移模式**：`order = argsort_desc(elev)`；`runoff[n] += w_n * runoff[t]`；常量 `infil_cap_scale=5000`、`big_river=6000`、`evap = sqrt(w)/humidity`。
- **边界与代价**：水量单位是抽象的（非 m³/s）；汇流方向依赖高程严格下降，平台/洼地要么被消平要么进入湖泊模块；没有实际流速/河道宽度；时间步是“模式”（1 月/7 月/年均/当前）而非真正的日步长。
- **对自研落点**：WorldBox-like 的地表水/河流层可直接复用这一算法；若要做“洪水”或“降雨事件”，只需重复调用 `current` 模式并把结果映射为水位。

### 精华 6：动态湖泊——前沿配水 + 体积填满 → 合并/排水/吞并

- **机制**：`gen-dynamic-lakes.lua:317-405`：局部高点作为第一批水源（`:19-45`），`water_flow_from_tile_to_tile`（`:47-145`）每轮把 `tmp_float_2` 扣除蒸发后沿低邻按高差分配，遇无低邻的格建成 `saltwater_lake`；`resize_lakes` 用 `water_to_disburse = 累计水/20`（`lake_divisor=20`，`:145`）逐轮 `manage_expansion_and_drainage`（`:171-254`）：`volume = (最低岸高程 - water_level) * size`，不够则抬水位，够了则看最低岸邻格——同水位水体合并、有更低邻格则转为 `lake_open=true` 的淡水湖并排水、否则吞并岸格扩大湖面。
- **设计洞察**：不显式检测“洼地”，让水自然流到无路可走处形成湖；`体积=高差×面积` 的抽象避免了真实体积积分；湖泊可生长、可合并、可排水，最终得到真实的内流湖/外流湖与溢出河。
- **可迁移模式**：多轮前沿推进（`now/later` 双缓冲 + `already_added` 防重复）+ 湖泊状态机（grow → merge / drain / absorb）。
- **边界与代价**：`is_land` 在湖泊扩张时被改写，导致后续阶段必须使用更新后的 `is_land`；`true_elevation_for_waterflow` 又没有随淹没更新；轮数取决于最长路径，极端地形耗时；`set_water_movement_for_lakes` 清零旧水流（`hydrology/open-issues.lua:20-25`）。
- **对自研落点**：适合“地形编辑后自动生成湖泊/河流”的玩法；若地图较小可把 `lake_divisor` 与轮数作为配置。

### 精华 7：河口反推的河网分级与水体拓扑（source/drain）+ 湿地

- **机制**：`gen-rivers.lua:517-537` 的 10 阶段：河口候选（perimeter 且流量 `>=6000`，`:41-57`）→ 按高程升序 → 从河口向上游 BFS 建盆地（`>2000` 且更高，`:59-102`）→ 找源头（`>=6000` 且同水体无更高同级邻居）并沿下游计 `fork_count`（`:145-211`）→ 记录旧盆地为 `watershed`（`:213`）→ 按 `fork_count` 相同的准则把每条支流拆成独立 `river` 水体（`:270-315`）→ 冰下河删除（加权占比 >0.5，`:319-351`）→ 为首/末格连 `source`/`drain`（无 drain 直接 `error`，`:353-439`）→ `basin` 归属 → 湿地（`:448-515`）。
- **设计洞察**：用“分叉计数”把流量场自然切分为有意义的河段；有向图（source→drain）使下游泥沙搬运与下游链长成为简单的图遍历；冰下河判定用冰厚分档加权，避免冰川下的假河。
- **可迁移模式**：flow accumulation 之后做 basin/tributary 分段，再建 `drain` 指针图；湿地 = 非水体高流量格且 ≥3 个邻格也是水体/高流量格。
- **边界与代价**：阈值 2000/6000 是魔法数且强烈依赖水量单位；拆分出的水体数量多；`error` 对异常地形不宽容。
- **对自研落点**：WorldBox-like 若只需要“河流线”，可跳过支流拆分，只保留“流域盆地 + 干流路径 + 河级（流量分档）”。

### 精华 8：冰川两趟过程——高程惩罚距离扩散 + 冰流 + 四档粉砂保留

- **机制**：`glacial-formation.lua:600-618` 依次跑 `ice_age` 与 `game_age` 两趟。种子 = `avg_temp < 阈值`（冰期 0、现代 -15）且水体 <20000，`ice_depth = avg_temp*-0.25*(janR + julR/80)`（`:57-85`）；`find_distance_of_each_glacier_tile_from_edge`（`:113-171`）用 `invasion += floor(100 / (max(500,elev)/500))` 过 300 阈值的轮数作“距冰缘距离”；按距离排序后 25/10 轮冰流（`process_ice_expansion`，`:218-266`：`U=真高程+冰`，向更低 U 的邻居转移 `min(ice/3, ΔU/2)`，向边缘加 boost，否则 /3）；磨蚀量 = `ice_moved * mass_conversion * weathering_rate / 100`（`:337-351`）；融冰省扩张后按 `invasion_ticker` 分摊（`:504-583`）；粉砂保留率 `r = min((true_water/60)^2 * steepest_slope_retention * temp_factor, 1)` 按 50/200/1000/5000 四档用 0.25–2 次幂保留（`:620-718`）。
- **设计洞察**：用“高程惩罚的扩散轮数”近似冰川推进时间，避免了时间步长积分；冰流是局部高程重分配，保证质量守恒；把“冰蚀产物”与“保留/搬运”分成两段，可以独立调节（冰期冰只提供母质，当前冰才写 `world.ice`）。
- **可迁移模式**：`dist_from_edge` 作为核心标量场（决定冰深、搬运方向与沉积分配）；四档幂次保留是一种低成本“非线性沉积”技巧。
- **边界与代价**：代码约 790 行，是管线中最重模块之一；两层冰（ice/ice_age_ice）各跑一遍全图，生成耗时明显；若干经验系数（`/80`、`/40`、`/100`、`*0.25`）缺乏物理解释；`open-issues` 里保留 `use_original` 开关说明它仍在“对拍”状态。
- **对自研落点**：若 WorldBox-like 有“冰河世纪”事件，可只保留“种子阈值 + 距离扩散 + 冰厚 + 融冰区粉砂富集”四个要点，网格降到 256² 即可。

### 精华 9：岩石特性表驱动的土壤质地/养分与风化乘子

- **机制**：`rock-qualities.lua` 为 14 类岩石定义 `sand/silt/clay` 百分比、`mass_conversion`、`weathering_rate`、`mineral_nutrients`；`gen-parent-material.lua:72-104` 以 `风化乘子 = 1 + 冰劈(跨 0℃) + 流水(water_movement^(1/3)/10 + rain/100) + 生物(1+rain/200)` 乘 `weathered_volume_tuner=10`、岩石质量转换与风化率，再经偏置调整后把砂/粉/黏/矿质写入 tile；非火山岩养分再乘坡度因子。
- **设计洞察**：土壤质地不再是噪声，而是“基岩类型 × 气候风化强度”的可解释结果；玩家能从地图模式理解“为什么这里是肥沃河谷/贫瘠山地”；改动岩石表即可改变地质风格。
- **可迁移模式**：数据表 `RockType → {sand%, silt%, clay%, conversion, weatherRate, nutrients}`；`weathering = base + ice_wedging + waterflow + biological + slope`。
- **边界与代价**：偏置矩阵 `gen-bias-matrix` 最终是占位（全 1，`gen-bias-matrix.lua:44-53`）；`uint16` 质地值存在整数截断与上限风险；`gen-bedrock-buffer` 用 100 轮扩散把养分摊平，开销大。
- **对自研落点**：适合在 WorldBox-like 中作为“土壤/肥力/矿产”的物理来源，让上帝之手“放一座山”能推导出周围土壤。

### 精华 10：四类植被功能型乘子模型 + 月度线性弛豫

- **机制**：`plant-simulation.lua:38-500` 对每个 tile 用土壤质地计算持水 `tilePerm`，`可利用水 = 年降水 × tilePerm`；再由土层深/矿质算有机质与养分；四类植被（灌木/草/针叶/阔叶）各以“基础生长 × 水乘子 × 养分乘子 × 光乘子 × 土层乘子 × 温度乘子（针叶/阔叶再乘季节雨不均惩罚）”得到理想丰度，在 60000 总量处软封顶并归一化，写入 `tile.grass/shrub/conifer/broadleaf` 与 `ideal_*`。运行期每月 `v = v*(1-0.005) + ideal*0.005`（`world.lua:412-415`、`main.lua:96`）。
- **设计洞察**：用功能型（PFT）而不是具体物种，四类就足以撑起完整的群系与觅食产出；“理想值生成期求解 + 运行期缓慢弛豫”把生态动态变成 O(tile) 的简单线性更新；阈值表让人能一眼看出每种植物喜欢多少水/养分/光。
- **可迁移模式**：`value_type = base * Π mult_i(env_i)`，乘子为分段幂函数（低于下限按幂下降、高于上限按反比或次幂下降）；总和超阈值用软封顶；`ideal` 与 `current` 分离。
- **边界与代价**：常数较多，且存在疑似 bug（`:155-157` 通气条件用 `sand` 判黏土；`:229`、`:343` 土层乘子变量复用）；只对已定居省份弛豫，未定居区域永远停在生成时理想值。
- **对自研落点**：非常适合 WorldBox-like：四类植被 + 3–4 个环境因子即可做出“降水/温度/土壤决定植被”的直观效果，且每帧/每月代价极低。

### 精华 11：群系 = 有序范围表（第一匹配 + 通配兜底）

- **机制**：`biomes-loader.lua:5-472` 以 `Biome:new{...}` 定义 42 个群系，只写非空阈值（`Biome:new` 把缺省填为 `MIN/MAX=±99999999`，`biomes.lua:56-…`）；`biomes_load_order`（`:429-472`）决定优先级，`recalculate-biomes.lua:3-118` 逐 tile 按顺序检查约 26 组范围（坡度、水生、沼泽、冰、高程、降水、可用水、温度/夏/冬、土层深、矿质、砂/黏/粉、灌木/草/树/枯地/针叶比例），第一个全部满足者胜出；`rocky-wasteland` 无条件排第一作兜底。
- **设计洞察**：把分类问题退化成“有序 if 链的数据化”，新增群系不改算法、调优先级即调结果；阈值阈值全部显式可检索。
- **可迁移模式**：`for b in load_order: if match(tile, b): return b`；`load_order` 同时是文件内数据列表，可在 UI 中排序。
- **边界与代价**：依赖阈值之间的隐含“留白/不重叠”关系，顺序错误会造成某些群系永远匹配不到（需要统计各群系 tile 数，`recalculate-biomes.lua:108-116` 已内置 BIOMES STATS 打印）；坡度用四邻绝对高差均值 `/4`，分辨率依赖强。
- **对自研落点**：与 WorldBox 的 biome 表高度契合；建议把统计打印做成调试面板。

### 精华 12：承载力/觅食产出：生物温度 NPP → 8 类觅食资源 → 饮食广度模型

- **机制**：`diet-breadth-model.lua:79-113` 用 `Te = (18*最热 - 10*最冷)/(最热 - 最冷 + 8)`（类似 Holdridge 生物温度）与 Logistic 权重算四类植被加权 NPP 与木材，并叠加沼泽/河流/海邻的海洋产出；`net_foraging_production`（`:116-148`）把它拆成 8 种觅食资源（水果/种子按 `fruit_percentage` 分配，动物固定 0.125，海洋按温度分贝类/鱼，真菌 0.125）；`set_foraging_targets`（`:184-238`）给出省 `foragers_limit = net_pp` 与各类资源的商品产出；`cultural_foragable_targets`（`:261-392`）用 `search_time=amount/size`、`handle_time=amount/效率×search`、`output=energy×amount×search` 的“饮食广度”挑出回报高于平均的资源并归一，文化传统目标每轮 5% 新 + 95% 旧滑动。
- **设计洞察**：只从“气候 + 植被 + 土壤”就能推出一套可玩的采集经济与人口上限，不需要单独放置“浆果丛/鱼群”实体（这正是 README 放弃动物 POP 的理由）；饮食广度模型让不同文化自然形成不同食谱。
- **可迁移模式**：`NPP(tile) → resource yield vector`；`limit = Σ net_pp`；文化偏好用指数滑动平均。
- **边界与代价**：参数多（0.125、0.875、1.6、2、0.25/0.75 等产出系数），依赖 `province.size` 与 `foragers_limit` 的语义一致；`accumulate_foraging_production` 每省遍历 tile 是月度成本之一。
- **对自研落点**：WorldBox-like 用它把“生态”直接连到“文明食物上限”，无需动物 AI；若只需要人口，可只算 `net_pp`。

### 精华 13：经度错峰月度槽 + 帧预算限流 + `4^speed`

- **机制**：`ticks_per_hour = 120`、`ticks_per_month = 86,400`（`world.lua:772-773`）；`set_settled_province` 按 `ceil(lon_norm * 86400)` 把省登记到 `settled_provinces_by_identifier[slot]`（`world.lua:137-148`）；每 tick 只处理当前槽位（`:399-579`）。`game.lua:442-491` 中每 `1/30` 秒触发一次 tick，速度档 `for _ = 1, 4^speed` 但超过 `timer_threshold = 1/120` 秒就 break；地图刷新协程同样每帧最多 1/120 秒。玩家事件/决策选择通过 `pending_player_event_reaction` 挂起 tick。
- **设计洞察**：月度结算是重活，按经度摊到 86,400 个 tick 上，每 tick 只有约 1/86,400 的省在结算，帧时间非常平滑；时间预算 + `4^speed` 让“高速档”在慢机上自动降速而不是掉帧；错峰槽同时让不同经度的省份看起来“在各自的地方时间更新”。
- **可迁移模式**：`slot = floor(normalized_x * ticksPerMonth)`；`if slot == currentTick then process(province)`；`budgetedTick(maxSeconds)`。
- **边界与代价**：一个省的月度更新发生在“它的时间槽”而非月初，UI 上可能出现不同省“同一天”数据不同步；`current_tick_in_month` 在 `day==31` 时重置（`:658-660`），月份长度固定 30 天；帧预算被地图刷新抢占（`handle_map_refresh` 先返回）。
- **对自研落点**：在任何“区块/省份按月更新”的模拟里都应默认采用错峰与时间预算；WorldBox-like 可简化为按 `(x+y) % N` 分 N 个 bucket。

### 精华 14：FFI SoA 数组 + 堆排序索引 + 共享暂存区约定

- **机制**：`libsote/world.lua:6-111`：`allocate_array(name,size,type)=ffi.new(type.."[?]",size)`，约 45 个数组；`heap-sort.lua:111-160` 用 `uint32_t` 索引堆排；`tmp_float_1..5`、`tmp_bool_1..3`、`tmp_int_1..4` 跨阶段复用（各模块入口 `fill_ffi_array` 清零，如 `glacial-formation.lua:748-760`）。
- **设计洞察**：在 LuaJIT 下，FFI 定长数组既避免 GC 又保持 C 数组缓存局部性；索引排序避免搬动大对象/表；复用的暂存数组省下数 MB 内存（约 12 个 × 4 字节 × 1M ≈ 48MB）。
- **可迁移模式**：所有栅格量一个 `Float32Array[N]`；用整数索引排序；工作区“借出-归还”函数。
- **边界与代价**：0 基下标与 Lua 1 基混用易错；暂存区隐式语义是最大的维护风险（第 12 章第 6 条）；FFI 数组无越界检查。
- **对自研落点**：若自研用 C#/Rust/JS，对应的是 `NativeArray<T>/Vec<T>/TypedArray`；核心原则相同：**大世界按列存、按索引算、复用缓冲**。

### 精华 15：概率门控决策链 + 事件/延迟行动队列 + 玩家事件挂起

- **机制**：`decide.run_character`（`decide.lua:59-115`）：`base_probability → pretrigger → 最多 ai_targetting_attempts 轮：ai_target → clickable → ai_secondary_target → available → ai_will_do → effect`。事件由 `emit_event`（即时入 `events_queue`）或带延迟入 `deferred_events_queue`；行动由 `emit_action` 入 `deferred_actions_queue`，每日 tick 递减（`world.lua:596-653`）；`event_tick` 遇玩家根角色直接置 `pending_player_event_reaction` 并 return，事件屏接管（`world.lua:352-357`、`game.lua:656-662`）；`handle_event` 在 `viable()` 选项里取 `ai_preference()` 最高者执行 `outcome()`（`world.lua:320-344`）。
- **设计洞察**：`base_probability` 先用最便宜的随机数筛掉绝大多数决策，避免遍历目标/计算效用；决策与事件用同一套字段契约，UI 与 AI 共用 `viable/available/clickable`；“延迟天数的队列”实现旅行/建设/阴谋等耗时任务，无需行为树或复杂调度器。
- **可迁移模式**：`Decision{pretrigger, ai_target, available, ai_will_do, effect}` + `Queue{event, root, data, delayDays}`；玩家事件=挂起模拟+弹窗。
- **边界与代价**：无优先级/抢占（FIFO 队列，玩家暂停是唯一高优先）；随机数未种子化导致不可复现；`events_queue` 每 tick 清空，若事件大量触发可能有峰值。
- **对自研落点**：WorldBox-like 的国王/英雄/怪物事件可用同样的“概率门控 + 目标尝试”；延迟队列天然适合“行军 N 天”“建造 N 天”。

### 精华 16：数据驱动 RAWS + 注册表（加载顺序即优先级）

- **机制**：`raws.lua:5-69` 按固定顺序调各 `*-loader.lua`，loader 里直接 `Race:new{...}`/`Biome:new{...}`/`Event:new{...}` 把对象登记到 `RAWS_MANAGER.*_by_name`；`biomes_load_order` 等数组保存顺序；加载后做反向回填（`unlocked_by`）；`RAWS_MANAGER`（`entities/raws_manager.lua:1-58`）是所有查询入口。
- **设计洞察**：把“数值/内容”从代码中彻底剥出；新增种族/群系/科技/建筑/事件只写数据块；`loader` 就是文档。
- **可迁移模式**：`registry = {}`；`function load() for _, def in ipairs(defs) do register(def) end; post_process() end`；用 `*_load_order` 显式表达优先级。
- **边界与代价**：没有外部 mod 包/沙箱/版本校验（所谓 mod 支持=改 Lua 数据文件）；raws 对象也被序列化进存档，删除/改名会破坏旧档。
- **对自研落点**：直接采用“数据表 + 注册表 + 后处理”三件套；建议用 JSON/TOML 而非 Lua 文件以便非程序员改数值（但保留 Lua 作为高级入口）。

### 精华 17：自研 bitser 序列化——类型标签 + 共享引用 + 协程分帧 + 类注册

- **机制**：`bitser.lua:155-440`：单字节类型标签（小整数 0..127 对应 -27..100、短字符串 192..223、小引用 128..191、表 240、实例 242 等）；`seen` 表把对象映射为编号实现共享引用与环；`write_table` 返回回调队列，`serialize`/`serialize_async` 用 `callback_stack` 迭代展开，每 1000 个 Tile `coroutine.yield`；`deserialize`（`:544-745`）是显式 `TableReader` 状态机，每 10000 个 Tile `yield("tiles count")`；`registerClass`（`:962-1008`）把类名映射到反序列化器（本项目为 hump.class 风格 `__index == class`）；`dumpLoveFile_async`（`:871`）供存档场景逐帧推进。
- **设计洞察**：世界对象图很大且充满环（provinces↔tiles↔pops），通用 JSON 会爆；带 `seen` 的二进制序列化一次解决大小与环问题；协程分帧把“可能卡数秒”的存档变成有进度条的流式操作；迭代展开避免深递归。
- **可迁移模式**：`tag byte + varint/small ints + ref table + iterative stack`；`yield` 每 N 个同类对象；`registerClass(name, cls)`。
- **边界与代价**：没有存档版本号/迁移/校验和；类名硬编码，重构即坏档；RNG 状态未入档；只能序列化 number/string/table/boolean/nil/cdata。
- **对自研落点**：可直接参考其设计，但建议加“文件头（魔数+版本+世界尺寸）、逐块独立校验、字段缺省迁移函数、RNG 状态”。

### 精华 18：open-issues 隔离 + `align_rng` 对拍式移植

- **机制**：`libsote/hydrology/open-issues.lua`、`glaciation/open-issues.lua`、`soils/open-issues.lua` 集中放置与原 C++ 有出入的函数并逐条注释；`glacial-formation.lua:26` 的 `use_original` 开关、`:739-742` 的 `align_rng`（`randomness:new(seed + 19832)`）、`gen-alluvial-soils.lua:228-230` 同款开关可在“照抄原版”与“修正版”之间切换，便于与原作者结果对拍。
- **设计洞察**：移植/重写旧算法时，最大风险是“说不清哪里与原版不同”；把不确定点集中成命名函数 + 注释 + 开关，既保留知识又允许渐进修正。
- **可迁移模式**：`open_issues.<decision>(...)` 函数 + 布尔开关 + 对拍 RNG 种子偏移；每个函数注释写“原版是什么、现在是什么、为什么”。
- **边界与代价**：`use_original` 为模块级常量，切换需改代码；`align_rng` 只对齐单阶段 RNG 流，不等价于全局一致。
- **对自研落点**：在任何“复刻经典模拟”或“重写旧原型”时采用此模式，并把每条 open issue 对应一个回归测试。

### 精华 19：调试可视化体系——热图通道 + 等距 PNG 导出 + 固定种子 + PROFILER + 热重载

- **机制**：`world:adjust_debug_channels` 为每 tile 分配 4 个 `uint8_t` 数组（`libsote/world.lua:12-36`）；各阶段 `enable_debug` 时写 RGBA（如 `gen-sediment-load.lua:299-319` 用 `log(1+mineral_stash)` 映射为热图）；`dump_maps_from`（`libsote/world-loader.lua:261-…`）把高程/岩性/降水/水流/水体/流域/调试通道输出为 2000×1000 等距 PNG；`debug-control-panel` 提供 `fixed_seed`、`save_maps`、`align_rng` 等开关；`PROFILER`（`main.lua:61-88`）与 `run_with_profiling`（`profiling-helper.lua:36-40`）打印每阶段毫秒；F9/F12 热重载（`main.lua:245-280`、`engine/hot-load.lua`）；`--dev` 开 lovebird 8000 端口控制台。
- **设计洞察**：环境模拟的正确性几乎只能“看图”验证；每阶段一张热图 + 固定种子复现 + 阶段耗时，是最低成本的调参闭环。
- **可迁移模式**：`debug_channel[k][tile] = RGBA`；`if debugFlag then dumpPNG(stage_name) end`；`seed` 可通过 URL/参数固定。
- **边界与代价**：调试通道在 1M 格上每通道 4MB；`enable_debug` 默认 false 且需改代码打开；日志多为 `print` 刷屏。
- **对自研落点**：第一天就应把“固定种子 + 阶段热图 + 耗时表”做进生成器；WorldBox-like 可把它们做成开发者面板开关。

### 精华 20：行星渲染——CPU 写颜色缓存 + GPU 着色器混合（3×2 图集 + 平滑插值 + 程序噪声）

- **机制**：地图模式函数只写 `tile.real_r/g/b`（或 `province.center.real_r/g/b`）；`_refresh_map_mode` 用 `ffi.cast("uint8_t*", imageData:getFFIPointer())` 把颜色批量写进 `dim = world_size*3` 的图集（6 面按 3×2 排布，`game.lua:1846-1877`、`:2547-2624`），刷新协程每 1000 tile `yield`；`planet.lua:5-…` 生成带 `Face` 属性的立方球网格；`planet-shader.lua:48-66` 把 6 面映射到图集偏移，`:170-184` 用四角 `smoothstep` 权重做图块间平滑，`:114-127` 程序值噪声做细节；uniform 由 `game.lua:752-800` 每帧发送；拾取用射线—球求交（`:718-738`）；战争迷雾/省界/id 纹理均由 GPU 采样。
- **设计洞察**：模拟层只需输出“每格一个颜色”，渲染层负责一切外观变化；着色器承担插值/混合/噪声，使地图模式数量增长不增加渲染代码；静态模式缓存纹理 + 空纹理占位让切换无停顿感。
- **可迁移模式**：`colorBuffer[tile] → Texture`；`GPU: atlas + face/uv + border/mask textures`；新增图层 = 新颜色函数 + 注册项。
- **边界与代价**：每次刷新整张纹理 `newImage`（1230²×4≈6MB 上传）；CPU 侧逐 tile 循环无并行；`real_r/g/b` 存在 tile 表里增加内存；着色器 783 行难维护。
- **对自研落点**：WorldBox-like 若用平面单图，可简化为“直接写像素图 + 一张 overlay 着色器”；地图模式注册表与“颜色缓存/缓存纹理”的思路可直接复用。

