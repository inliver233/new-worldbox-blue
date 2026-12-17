# 04-songs-of-foss 逐文件精读台账（READING_LOG）

> 阅读方式说明：**全文** = 用 Read/分段 Read 或 `cat`/`sed` 逐段覆盖整个文件；**分段** = 只读了关键区段（给出行数占比）；**检索** = 仅 `rg`/功能列表。所有路径相对 `repos/04-songs-of-foss/`；“行数”为 `wc -l` 实测。精读核心文件远超最低线（全文 64 行、约 66 个文件），但 `libSOTE.dll` 为预编译二进制、部分玩法/UI 文件未通读（见末尾“未读文件与原因”）。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点 | 关键锚点 |
|---|---|---|---|---|---|
| `sote/main.lua` | 300 | 全文 | 入口/启动 | LÖVE 回调、`--dev/--profile/--windowed` 参数、bitser 类注册、F9/F12 热重载、PROFILER 与全局常量 | `main.lua:31`、`:96-99`、`:101-131`、`:138`、`:245-280`、`PROFILER.start_timer` `:61` |
| `sote/conf.lua` | 6 | 全文 | 启动 | 仅开启控制台 | `conf.lua:1-6` |
| `sote/libsote/libsote.lua` | 420 | 全文 | 生成 FFI 绑定 | 50 项 `sote_params` 暴露原版世界生成参数；`VirtualAlloc` 固定地址；DLL 任务轮询；逐格取数；Windows-only | `:16-67`、`:76-86`、`:125-154`、`:156-185`、`:202-213`、`:318-395` |
| `sote/libsote/world-generator.lua` | 292 | 全文 | 生成状态机 | 状态枚举；phase_01→cleanup→post_tectonic→phase_02；`gen_phase_02` 完整阶段序；CSV 调试覆盖 | `:4-17`、`:42-108`、`:171-227`、`:242-286` |
| `sote/libsote/world-allocator.lua` | 524 | 全文 | 球面网格 | 二十面体 20 面六边形网格；五边形/棱/次棱共享索引；扁平邻接表；`30s²+2` 校验 | `:7-9`、`:100-166`、`:417-474`、`:477-524` |
| `sote/libsote/world.lua` | 760 | 全文 | 生成数据容器 | ≈45 个 FFI SoA 数组；`neighbors_count` 5/6 邻；高程堆排序遍历；水体系接口；`true_elevation*` 三种定义；tile 气候双线性缓存与双月插值 | `:6-10`、`:38-111`、`:46`、`:205-207`、`:408-422`、`:432-467`、`:469-472`、`:500-534` |
| `sote/libsote/post-tectonic.lua` | 34 | 全文 | 地形修正 | 相邻等高 +rng*0.001 迭代消平，保证严格下降排序不变量 | `:5-27`、`:28-32` |
| `sote/libsote/gen-climate.lua` | 7 | 全文 | 气候入口 | `sim.run_hex` + `cache_climate_data` | `gen-climate.lua:3-6` |
| `sote/libsote/gen-rocks.lua` | 32 | 全文 | 岩性 | 陆地缺省 acid_volcanics；`pcg_hash(rock_type+plate+seed)` 选岩层 | `:5-20`、`:29-32` |
| `sote/libsote/rock-type.lua` | 20 | 全文 | 岩性枚举 | 14 类岩石编号 | `rock-type.lua:4-18` |
| `sote/libsote/rock-layers.lua` | 94 | 全文 | 岩性 | 28 种基岩按酸度/粒度/沉积/变质归入 14 个岩层列表 | `:9-73` |
| `sote/libsote/rock-qualities.lua` | 153 | 分段（前 120 行） | 岩性→土壤 | 每种岩石的砂/粉/黏比例、mass_conversion、weathering_rate、mineral_nutrients 表 | `:5-130` |
| `sote/libsote/world-gen-utils.lua` | 134 | 全文 | 土壤/水文公共 | 渗透率、`true_water_for_tile`、温度因子、坡面高差、融雪折减 | `:6`、`:22-48`、`:87-98`、`:100-113` |
| `sote/libsote/heap-sort.lua` | 152 | 分段（前 120 行） | 排序 | FFI `uint32_t` 索引数组迭代堆排，支持双键/lambda | `:16-70`、`:111` |
| `sote/libsote/randomness.lua` | 70 | 全文 | RNG | 封装 love RandomGenerator，可 get/set_state；PCG hash | `:10-40`、`:75-80` |
| `sote/libsote/profiling-helper.lua` | 40 | 全文 | 性能 | `os.clock()` 计时与嵌套缩进日志 | `:13-40` |
| `sote/libsote/world-loader.lua` | 451 | 全文 | 数据搬运/导出 | 流量分级色；`load_maps_from`（只搬高程/岩性/水流/冰）；`dump_maps_from` 2000×1000 等距 PNG | `:21-40`、`:169-232`、`:261-…` |
| `sote/game/scenes/world-gen.lua` | 420 | 全文 | 生成场景 | seed 选择；协程每帧 resume；`world.empty()` 与六边形映射缓存；预览键位；`refresh_map_mode` 写纹理 | `:21-46`、`:57-146`、`:160-263`、`:357-385` |
| `sote/game/scenes/world-loader.lua` | 501 | 全文 | 加载场景 | 四路分支（empty/default/world_gen/load_save）；`load_default` PNG 世界完整协议（板块/水流/高程/土壤/冰/岩性）；生成链调用顺序 | `:37-51`、`:103-415`、`:416-468`、`:470-501` |
| `sote/game/scenes/game.lua` | 2696 | 分段（init 1-185、update 283-500、draw 650-850、刷新 2332-2696 等，约 1,300 行） | 主场景 | 帧预算 `timer_threshold=1/120`；30Hz tick；`4^speed`；渲染 uniform 全家桶；地图模式刷新/缓存/异步协程 | `:283-408`、`:421-491`、`:650-800`、`:2332-2386`、`:2429-2529`、`:2533-2694` |
| `sote/game/scenes/world-saver.lua` | 55 | 全文 | 存档场景 | `dumpLoveFile_async(DEFINES.world_to_load, WORLD)` + 进度条 | `:25-30` |
| `sote/game/scenes/bitser-world-loading.lua` | 31 | 全文 | 读档 | `loadLoveFile_async` 协程逐帧推进，完成后赋给 `WORLD` | `:1-30` |
| `sote/game/entities/world.lua` | 775 | 全文 | 运行期容器/主循环 | 容器字段；`set_settled_province` 经度分槽；`tick()` 全流程（事件→月度→日→月→年）；延迟队列；`ticks_per_hour=120` | `:24-56`、`:65-125`、`:137-148`、`:219-296`、`:302-365`、`:368-689`、`:772-773` |
| `sote/game/entities/tile.lua` | 587 | 全文 | 运行期 tile | 字段表；立方球 6 面 `get_neighbor` 查表；`move_across_face` 方向修正；`line_iterator`；Vincenty 距离；`perlin`；渲染拾取转索引 | `:8-46`、`:135-151`、`:187-337`、`:359-427`、`:437-442`、`:458-476`、`:505-565` |
| `sote/game/entities/pop.lua` | 301 | 分段（前 80 行） | 实体 POP/Character | POP 兼角色（`character_flag`）；字段清单与构造流程 | `:1-60`、`:60-80` |
| `sote/game/entities/province.lua` | 895 | 分段（前 90 行） | 实体 Province | 字段表（市场、觅食、人口、科技、基建、战团） | `:10-88` |
| `sote/game/entities/realm.lua` | 617 | 检索（定义/构造段） | 实体 Realm | `Realm:new` 位置、王国字段 | `realm.lua:130` |
| `sote/game/entities/raws_manager.lua` | 58 | 全文 | 数据注册表 | 18 张 `*_by_name`/`*_by_color` 表 + `biomes_load_order` 等 | `:1-58` |
| `sote/game/entities/language.lua` | 187 | 分段（前 110 行） | 名称生成 | 音素衰减系数 0.96/0.87/0.80 与最少数量；后缀采样；音节型 | `:6-19`、`:47-110` |
| `sote/game/entities/climate-cell.lua` | 81 | 检索（字段名由气候模块访问反推） | 气候格 | `ClimateCell:new(id)` 字段 | `climate-cell.lua`（被 `reset-cell-data.lua:5-11` 调用） |
| `sote/game/climate/climate-simulation.lua` | 286 | 全文 | 气候 | 常量；纬向分段基温；ITCZ/大陆度/地中海/Hadley/雨影/湿度/风速公式；`run/run_hex` | `:4-33`、`:35-275`、`:276-285` |
| `sote/game/climate/utils.lua` | 196 | 全文 | 气候 | 网格索引、经纬度转换、`get_climate_cell`、双线性权重、4.3℃/km 递减、湿度风速采样 | `:6`、`:39-90`、`:97-196` |
| `sote/game/climate/calculate-continentality.lua` | 118 | 全文 | 气候 | 双向扫描大陆度/雨影；`sigmoid` 纬度盛行风加权；`*2/3`；死分支 | `:4-118`、`:43-52`、`:105-113` |
| `sote/game/climate/calculate-distance-to-sea.lua` | 102 | 全文 | 气候 | 多源 BFS 距海；疑似邻居重复 bug | `:3-101`、`:84`、`:92` |
| `sote/game/climate/calculate-saldo.lua` | 35 | 全文 | 气候 | 每经度列南北半球陆地加权盈余 | `:8-35` |
| `sote/game/climate/calculate-saldo-based-zones.lua` | 68 | 全文 | 气候 | Hadley/ITCZ/地中海带位置与厚度、saldo 偏移、距海衰减 | `:9-39`、`:41-67` |
| `sote/game/climate/post-process-tile-data.lua` | 65 | 全文 | 气候 | 6 次 5 点平滑；Hadley 大陆度抑制与二次平滑 | `:4-64` |
| `sote/game/climate/koppen.lua` | 194 | 全文 | 气候分类 | 两季近似柯本决策树与 28 色表 | `:6-54`、`:57-190` |
| `sote/game/climate/sun.lua` | 29 | 全文 | 光照 | 年辐照度近似公式（含旧 C# 注释） | `:12-27` |
| `sote/game/climate/buffer-tile-data.lua` | 23 | 全文 | 气候 | `run_hex` 预处理顺序 | `:3-21` |
| `sote/game/climate/reset-cell-data.lua` | 29 | 全文 | 气候 | 重建 65,536 格并做 tile→格映射 | `:5-28` |
| `sote/game/climate/calculate-grid-elevation.lua` | 48 | 全文 | 气候 | 格陆地/水域计数、water_fraction；疑似 `elevation` 覆盖 bug | `:4-26`、`:29`、`:38` |
| `sote/libsote/hydrology/calculate-waterflow.lua` | 522 | 全文 | 水文 | 四种 flow_type；冰/雪/融雪；下渗能力 5000；蒸发与大河 6000 保护；按高差分水；土壤水侧向流 | `:15-21`、`:31-32`、`:51-367`、`:220`、`:292`、`:370-391`、`:393-486`、`:489-517` |
| `sote/libsote/hydrology/gen-rivers.lua` | 575 | 全文 | 水文 | 10 阶段：河口候选(≥6000)→盆地 BFS(>2000)→源头/支流拆分→冰下河删除→source/drain 拓扑→湿地(≥3 邻) | `:41-57`、`:59-102`、`:145-211`、`:270-294`、`:319-351`、`:353-439`、`:448-515`、`:517-537` |
| `sote/libsote/hydrology/gen-dynamic-lakes.lua` | 379 | 全文 | 水文 | 前沿配水+蒸发；洼地成湖；体积填满→合并/排水/吞并；`lake_divisor=20` | `:19-45`、`:47-145`、`:171-254`、`:256-315`、`:317-405` |
| `sote/libsote/hydrology/gen-initial-waterbodies.lua` | 38 | 全文 | 水文 | 非陆地格 BFS 成 ocean 类型水体 | `:34-37` |
| `sote/libsote/hydrology/def-prelim-waterbodies.lua` | 17 | 全文 | 水文 | >5000 格 ocean，否则 saltwater_lake；perimeter 与最低岸 | `:3-15` |
| `sote/libsote/hydrology/waterbody.lua` | 137 | 全文 | 水文数据 | 7 种水体类型；字段；perimeter 构建；最低岸计算 | `:4-12`、`:14-37`、`:86-133` |
| `sote/libsote/hydrology/open-issues.lua` | 37 | 全文 | 水文移植口径 | `add_sea_ice` 未实现、`current_saturation` 恒 0、`water_movement` 清零、rank7 水量 50000 | `:10-29` |
| `sote/libsote/hydrology/test-waterflow.lua` | 131 | 分段（前 50 行） | 测试 | 单格黄金值断言（flow_type c2） | `:6-50` |
| `sote/libsote/glaciation/glacial-formation.lua` | 793 | 全文 | 冰川 | 两趟冰期/现代；种子阈值；高程惩罚距离扩散；25/10 轮冰流；化学风化；磨蚀物→融冰省→四档粉砂保留 | `:57-85`、`:113-171`、`:218-287`、`:289-335`、`:504-583`、`:600-618`、`:620-718`、`:731-793` |
| `sote/libsote/glaciation/open-issues.lua` | 165 | 全文 | 冰川移植口径 | `rainfall_contrib`、`use_original` 物料搬运、保留率温度十档表 | `:13-15`、`:38-…`、`:149-170` |
| `sote/libsote/soils/gen-parent-material.lua` | 159 | 全文 | 土壤 | 风化五常量；冰劈/流水/生物/坡度风化乘子；岩石特性→质地/养分 | `:14-21`、`:23-51`、`:72-104`、`:110-120` |
| `sote/libsote/soils/gen-sediment-load.lua` | 354 | 全文 | 土壤/泥沙 | 有机质公式与湿地修饰；可动泥沙；5% 沿途沉积；20000 上限；水体 load | `:32-33`、`:35-75`、`:76-125`、`:150-227`、`:229-252`、`:255-333` |
| `sote/libsote/soils/gen-alluvial-soils.lua` | 268 | 全文 | 冲积土 | 坡度削薄；洪水位与 ≤20 环扩张；穿透值分配；30000 上限 | `:20-37`、`:73-134`、`:136-155`、`:157-208`、`:215-251` |
| `sote/libsote/soils/gen-bias-matrix.lua` | 70 | 全文 | 土壤占位 | 原偏置矩阵未完成；现为全 1 占位 | `:44-53` |
| `sote/libsote/soils/thinning-silts.lua` | 30 | 全文 | 土壤 | 年水 60/30/15 三段粉砂衰减 | `:6-29` |
| `sote/libsote/soils/gen-bedrock-buffer.lua` | 98 | 全文（前 90 行为主体，余为结尾） | 土壤 | 100 轮邻域扩散，性能热点 | `:34-90` |
| `sote/libsote/soils/weather_alluvial_texture.lua` | 135 | 分段（前 90 行） | 水文/土壤 | 河流坡度；下游链长（≤1000 步）；沙→粉砂转换（/700） | `:9-58`、`:62-90` |
| `sote/libsote/soils/gen-volcanic-silt.lua` | 118 | 分段（前 90 行） | 火山灰 | 35 轮随机扩散，距离线性衰减，50 倍率 | `:14-57`、`:82-90` |
| `sote/libsote/soils/gen-sand-dunes.lua` | 373 | 分段（前 90 行） | 沙丘 | 8 格死亡阈值；100 格超级沙丘；按岩性计算养分 | `:21-22`、`:25-67`、`:284` |
| `sote/libsote/soils/open-issues.lua` | 20 | 全文 | 土壤移植口径 | 流水风化待修订；偏置恒正；湿地阈值 1500 | `:4-20` |
| `sote/game/ecology/plant-simulation.lua` | 577 | 全文 | 植被 | 四功能型乘子模型与所有阈值；竞争软上限 60000；疑似 3 处缺陷 | `:38-500`、`:155-157`、`:190-434`、`:444-500` |
| `sote/game/ecology/recalculate-biomes.lua` | 120 | 全文 | 群系 | 顺序匹配 + 26 组范围条件（坡度/温度/水/土/植被） | `:3-118` |
| `sote/game/ecology/carrying-capacity.lua` | 25 | 全文 | 承载力 | 省生成后逐省算觅食目标与 foragers_limit | `:8-25` |
| `sote/game/economy/diet-breadth-model.lua` | 393 | 全文 | 经济/生态耦合 | 生物温度 NPP；8 类觅食资源；觅食效率；饮食广度搜索/处理时间；文化目标 95/5 滑动 | `:65-73`、`:79-148`、`:184-238`、`:261-392` |
| `sote/game/ai/decide.lua` | 115 | 全文 | AI | 决策概率链 6 步；王国与角色同构 | `:5-54`、`:59-115` |
| `sote/game/ai/events.lua` | 20 | 全文 | AI 事件 | 逐省逐角色自动事件概率触发 | `:4-18` |
| `sote/game/ai/pathfinding.lua` | 118 | 分段（前 70 行） | 寻路 | 省份图 Dijkstra；`get_min` 线性扫描；连通域拒绝 | `:1`、`:8-19`、`:34-70` |
| `sote/game/world-gen/province-gen.lua` | 586 | 全文 | 省份 | 5000 省；沿河/沿海/普通三路播种；BFS 生长；中心重算；合并代码被注释 | `:71-140`、`:173-256`、`:272-339`、`:365-400`、`:404-492`、`:552-583` |
| `sote/game/world-gen/spawn-tribes.lua` | 274 | 全文 | 文明初始化 | 种族专长排序；每族约 45 王国；`ProvinceCheck`；初始人口/领袖/贵族/科技；按 `movement_cost` 的 BFS 扩张 | `:21-131`、`:134-149`、`:151-282` |
| `sote/game/world-gen/determine-pathfinding-index.lua` | 30 | 全文 | 寻路索引 | 同陆地/水域连通块 BFS 编号 | `:4-28` |
| `sote/game/world-gen/resource-gen.lua` | 67 | 全文 | 资源 | 8 类条件过滤 + `1/base_frequency` 概率放置；省资源汇总 | `:5-60` |
| `sote/game/raws/raws.lua` | 69 | 全文 | 数据驱动 | 加载顺序与解锁回填 | `:5-69` |
| `sote/game/raws/biomes-loader.lua` | 475 | 全文 | 群系数据 | 42 个群系；阈值；载入顺序（第一匹配） | `:5`、`:57-65`、`:278-280`、`:308-314`、`:429-472` |
| `sote/game/raws/biomes.lua` | 111 | 分段（前 80 行） | 群系类 | 字段清单与缺省 MIN/MAX | `:1-80` |
| `sote/game/raws/decisions.lua` | 430 | 分段（前 90 行） | 决策 schema | 四类决策字段契约 | `:9-70` |
| `sote/game/raws/events/template.lua` | 47 | 全文 | 事件 schema | Event 字段示例 | `:5-44` |
| `sote/game/raws/events/_localisation.lua` | 385 | 分段（前 90 行） | 本地化 | 事件文本函数风格 | `:1-90` |
| `sote/game/scenes/game/planet-shader.lua` | 783 | 分段（前 200 行 + 函数定位） | 渲染 | 3×2 面图集、四角 smoothstep 采样、值噪声、插值核 | `:3`、`:48-66`、`:114-127`、`:170-184` |
| `sote/game/scenes/game/planet.lua` | 198 | 分段（前 90 行） | 渲染 | 立方体 8 顶点→行星网格，顶点属性含 Face | `:5-90` |
| `sote/game/scenes/game/map-modes.lua` | 428 | 分段（前 120 行 + 模式名清单） | 地图模式 | 44 个模式注册；粒度/更新类型 | `:18-…` |
| `sote/engine/bitser.lua` | 1018 | 分段（150-440、442-700、880-1018，约 800 行） | 序列化 | 单字节类型标签；共享引用；回调队列迭代展开；协程分帧；类注册 | `:155`、`:210`、`:318`、`:396`、`:544`、`:871`、`:962-1008` |
| `sote/engine/hot-load.lua` | 92 | 分段（前 60 行） | 热重载 | 按 `package.loaded` 前缀重载；保持 `_G` | `:1-60` |
| `sote/engine/lovebird.lua` | 718 | 分段（前 40 行） | 调试 | 127.0.0.1:8000 HTTP Lua 控制台 | `:22-26` |
| `sote/libsote/hex-utils.lua` | 314 | 分段（前 60 行 + 函数表） | 坐标映射 | 经纬↔立方三角↔六边形；`latlon_to_hex_coords` | `:55`、`:269` |
| `sote/libsote/icosa-defines.lua` | 131 | 分段（前 50 行） | 球面网格 | 12 顶点/20 面/顶点-面邻接表 | `:1-50` |
| `sote/game/defines.lua` | 24 | 全文 | 配置 | 默认 `world_size=410, world_gen=true` | `:16-23` |
| `sote/game/scene-manager.lua` | 75 | 检索（函数表 + 关键行） | 场景 | `init/update/draw/transition` | `:36`、`:46`、`:51`、`:57` |
| `sote/game/world-gen/plate-gen.lua` | 583 | 分段（前 140 行） | 遗留 | 旧运行期板块生成（`disable_plate_gen=true`）；无上限 `repeat` 重试 | `:13`、`:50-140` |
| `sote/game/economy/production-and-consumption.lua` | 1236 | 分段（前 90 行 + 价格公式段 + grep） | 经济 | 价格期望加权；`feature=exp(-sqrt(price)/(1+max(storage+prod-cons,0)))`；购买/消费/生产；TODO 改 FFI | `:64`、`:82-96`、`:102-145` |
| `sote/game/economy/employment.lua` | 166 | 分段（前 60 行） | 经济 | 随机抽 POP 按建筑利润雇佣/解雇 | `:8-60` |
| `sote/game/entities/religion.lua`、`culture.lua` | 59 / 66 | 检索（构造段） | 文化/宗教 | `Religion:new(culture)`、`Culture:new(group)` | `religion.lua:26`、`culture.lua:49` |
| `sote/game/scenes/game/tile-inspector.lua` | 1174 | 检索（首行 TODO） | UI | 已知需拆分 | `:1` |
| `sote/test/lovetest.lua`、`sote/test/lunatest.lua` | 37 / 1142 | 分段/检索 | 测试框架 | `-t/--test` 发现 `test-*.lua`；lunatest 为 xUnit 框架 | `lovetest.lua:18-35` |

## 汇总

- 上表“全文”精读文件：**64 行（约 66 个文件）**（含 12 个气候模块、7 个水文模块、2 个冰川核心、6 个土壤模块、3 个生态模块、2 个 AI 核心、4 个 world-gen 模块、2 个场景入口、3 个渲染/注册文件等）；“分段”约 22 个；“检索”约 10 个。
- 全部锚点在写作时用 `rg -n`/`sed -n` 复核过行号附近内容与符号一致（例：`sote/libsote/world.lua:46`、`sote/game/entities/world.lua:368`、`sote/libsote/hydrology/calculate-waterflow.lua:292`、`sote/game/climate/climate-simulation.lua:35`、`sote/engine/bitser.lua:962`）。

## 未读文件与原因

- `sote/engine/bins/win/libSOTE.dll`、`love.exe`、`*.dll`：预编译二进制，无源码；只能通过 `sote/libsote/libsote.lua` 的 FFI 声明与参数表间接分析（阶段 01 板块/热点/原始地形与原始气候算法不可见）。
- `sote/libsote/docs/waterflow_01.drawio`、`glacial_formation_01.drawio`：draw.io XML 流程图，仅确认头部，未逐图元解码。
- `sote/game/economy/production-and-consumption.lua` 后约 1,100 行、`society/*`（6 个文件仅目录统计与 `pop-growth.lua:97` 抽查）、`raws/events/*` 与 `raws/decisions/*` 大部分条目（仅计数与代表文件）、`scenes/game/inspectors/*` 与 `widgets/*`、`engine/ui.lua`（1637 行仅接口抽查）、`cpml/modules/*`（第三方数学库仅按用途抽查）、`planet-shader.lua` 200 行以后、`planet.lua` 后半、`gen-sand-dunes.lua`/`weather_alluvial_texture.lua`/`gen-volcanic-silt.lua` 后段：属于玩法/UI/渲染细节或第三方库，不影响“环境模拟 + 架构”结论；若需复刻玩法或渲染需补读。
- `sote/audio/music/sfx`、`portraits/*.PNG`、`data/gfx/*` 等素材：二进制资源，未逐一查看（仅通过 `race-loader.lua`、`world-loader.lua` 确认加载协议）。
- 其它 `repos/<其他 id>`：按纪律未访问。
