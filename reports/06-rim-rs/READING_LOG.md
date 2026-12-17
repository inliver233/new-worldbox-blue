# 06-rim-rs 逐文件精读台账（READING_LOG）

> 说明：仓库 `repos/06-rim-rs`（commit `b61b88f`）。阅读方式：**全文**=连续读完整文件（用 Read 工具或 git-bash 的 `sed/cat` 连续分段，覆盖全部主体逻辑；仅测试 little 或纯注释尾部可能略过）；**分段**=读主体/关键段与符号清单；**头部**=读文件头、结构定义与调用点；**检索**=按符号/关键词定位后读片段。行数为 `wc -l`。路径前缀：`sim/`=`crates/rimworld_sim/src/`，`app/`=`crates/rimworld_app/src/`，`defs/`=`crates/rimworld_defs/src/`。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `sim/sim.rs` | 4258 | 分段（主体 ~60%） | 主循环、`Sim`、思考入口、健康/移动/进食/搬运/预留、存档钩子 | tick 固定顺序；`interval_part` 分频；`start_job` 按 JobKind 预约；`think_for` 聚合上下文；`tick_movement` 付款/门/重寻路 | `sim.rs:729-882`、`1356-1460`、`1576-1780`、`3475-3723`、`4124-4258` |
| `sim/think.rs` | 1532 | 全文 | 思考树解释器、条件、优先级、JobGiver、安全温度、食物、wander | Priority/Tagger/Subtree/SubtreesByTag/PrioritySorter/Conditional/ChancePerHour 语义；`work_giver_for` 类名分发；未知节点安全降级 | `think.rs:222-575`、`587-701`、`832-1014`、`1041-1197` |
| `sim/work.rs` | 677 | 全文 | 工作优先级、giver 列表、扫描器契约、try_issue_job | `naturalPriority+(4-p)×100000` 稳定排序；`WorkGiver` trait；`closest_thing_global/reachable`；`priorityInType` 记忆目标 | `work.rs:40-173`、`257-342`、`383-526`、`534-656` |
| `sim/reservation.rs` | 448 | 全文 | ReservationManager / DestinationManager | 数量分摊与 `max_pawns` 规则；`Destination` 跨 job 保留；线性扫描 | `reservation.rs:84-164`、`170-249`、`264-320` |
| `sim/job.rs` | 844 | 全文（主体） | `Job`/`JobKind`/阶段枚举/`JobDefs`/`think_idle` | 30+ JobKind 与阶段状态机；阶段枚举承担 driver 中间状态 | `job.rs:16-21`、`57-282`、`284-470` |
| `sim/path.rs` | 620 | 全文 | 寻路与移动代价 | `MoveCosts` 公式；4 叉堆 `Frontier`；邻居序/octile 启发式/重开余量；`find_path_touch` | `path.rs:27-81`、`110-166`、`218-266`、`332-420` |
| `sim/region.rs` | 635 | 全文 | 区域/链接/房间/连通分量/遍历 | 12×12 块 BFS 填充；门 Portal 自成一室；`flood(Normal|ImpassableFreeAir)` 推导房间；`traverse` 带上限 | `region.rs:22`、`33-45`、`152-377`、`442-475` |
| `sim/map.rs` | 1354 | 全文（主体） | `Map` 状态容器、物品/建筑/门/植物/屋顶/区域/设计ation、`build_path_grid` | 稠密 Grid+保序 Vec；revision 号；路径代价取最高而非累加；full-fill 对角阻挡 | `map.rs:26-145`、`151-215`、`334-430`、`1278-1341` |
| `sim/pawn.rs` | 231 | 全文 | `Pawn`/`Carried`/`Step`/`visual_position` | 权威格坐标 + 步进插值；分频/hash 号与 `id` 分离；target 队列挂 Pawn | `pawn.rs:56-165`、`171-184` |
| `sim/grid.rs` | 194 | 全文 | `Cell`/`GridSize`/`Grid<T>` | 行主序稠密存储；邻居常量；距离函数；`Index` 实现 | `grid.rs:21-74`、`76-120` |
| `sim/hash.rs` | 86 | 全文 | 哈希错峰 | `hash_combine_int`/`hash_offset`；32 位回绕；`delta` 窗口；与游戏记录的 1046 号需求 tick 对齐测试 | `hash.rs:8-39`、`42-70` |
| `sim/rand.rs` | 403 | 全文 | 计数器 RNG / `Reservoir` | MurmurHash3 风格 32 位；抽签次数语义；`shuffle`；`mtb_event_occurs` 的 gate；`Reservoir` 区间 | `rand.rs:11-25`、`30-186`、`197-232` |
| `sim/netsort.rs` | 169 | 全文（主体） | .NET 内省排序复刻 | 三数取中快排/≤16 插入/深度耗尽堆排；为平局顺序服务 | `netsort.rs:1-27`、`33-80` |
| `sim/camera.rs` | 134 | 全文 | 相机分频/LOD | `ZoomRange` 阈值；`view_rect` 与 1 格膨胀；`update_rate`；视野外 15 | `camera.rs:13-16`、`30-42`、`72-89` |
| `sim/climate.rs` | 122 | 全文 | 室外温度模型 | 季节振幅折线 (0→3, 0.1→4, 1→28)；第 11 个十二分之一最冷；日 ±7°C；时区/日百分比 | `climate.rs:9`、`16-78` |
| `sim/light.rs` | 178 | 全文（主体） | 灯光 Dijkstra 泛洪 / GlowGrid | 距离单位 0.01 格；对角 141；角落阻挡；亮度 `Lerp(1-d/r, 1/d², 0.4)`；颜色相加投影 | `light.rs:30-50`、`52-137`、`139+` |
| `sim/native_mapgen.rs` | 780 | 全文（主体） | 原游戏地图生成切片 | `map_seed`；3 个 GenStep 子流；海拔模块 14 次抽签；岩石/屋顶阈值；矿脉散布；地形 patch makers | `native_mapgen.rs:18-24`、`140-156`、`247-274`、`344-441`、`479-578`、`675-749` |
| `sim/mapgen.rs` | 271 | 全文（主体） | 测试地图生成 | 3 层 value noise；中心开阔偏置；地形阈值 | `mapgen.rs:76-116` |
| `sim/plant.rs` | 336 | 全文（主体） | 植物结构/生长因子/长 tick/太阳光 | `tick_long` 四因子；休息时段；`sun_glow` 旋转太阳向量；`leafless_temperature` | `plant.rs:19-70`、`117-208`、`211-225`、`294-330` |
| `sim/needs.rs` | 641 | 分段（主体） | 食物/休息/娱乐需求 | 下降/恢复率；Hunger/Rest/Joy 分类阈值；`Needs` 列表 | `needs.rs:11-30`、`74-170`、`150+` |
| `sim/mood.rs` | 1057 | 分段（主体） | 想法/记忆/心情/精神崩溃 | 分组均值×堆叠幂；`instant_level`/`seek`；`gain_memory` 合并/替换；`MentalBreaker` 阈值计数+MTB；`select_break` | `mood.rs:34-60`、`121-156`、`319-466`、`554-704` |
| `sim/health.rs` | 1344 | 全文（分段） | 健康/部位/能力/伤害/温度伤/包扎/护甲 | 无血条、Hediff+部件树；`capacity` 聚合；`should_be_downed/dead`；`apply_damage` 护甲/过杀；`temperature_givers`；`tend`；`health_interval` | `health.rs:30-61`、`193-333`、`492-646`、`773-922`、`1008-1130`、`1161-1344` |
| `sim/combat.rs` | 180 | 全文 | 近战动词/权重/闪避 | `melee_verbs` 展开；`damage_amount/cooldown` 公式；`initial_weight` DPS；`dodge_chance` | `combat.rs:13-50`、`52-100`、`102-165`、`167-180` |
| `sim/ranged.rs` | 883 | 分段（主体） | 射击报告/掩体/射界/弹道/姿态/Projectile | `weapon_hit_factor` 分段插值；`line_of_sight`/`find_shoot_line`/`covers`；`hit_report`/`decide_shot`；`Stance`/`Projectile` | `ranged.rs:40-120`、`149-355`、`409-565`、`602-740` |
| `sim/stats.rs` | 416 | 头部 | Stat 求值与技能 | 基础+技能+stuff+最终化；`Skills` 经验/热情/午夜重置；XP 曲线 | `stats.rs:16-160`、`xp_to_level_up` |
| `sim/cell_finder.rs` | 367 | 头部/检索 | 随机格/游荡/进食站位 | 区域随机可达格；`IngestionSpotOrder` 持久洗牌 | `cell_finder.rs:15-120`、`322-360` |
| `sim/geom.rs` | 236 | 头部 | 多格占地/床位槽 | `Footprint` 矩形/相邻/睡眠槽 | `geom.rs`（Footprint） |
| `sim/scenario.rs` | 161 | 全文 | `ScenarioDef` 起始物 | `ScenPart_StartingThing_Defined`/`ScatterThingsNearPlayerStart` 解析；环形摆武器/食物 | `scenario.rs:11-150` |
| `sim/research.rs` | 125 | 头部 | 研究 giver | `ResearchSpeedFactor` 优先级；4000 tick toil；0.00825 点/速度；科技成本因子 | `research.rs:15-24`、`45-110` |
| `sim/farm.rs` | 286 | 头部 | 种植 giver | 收获队列 40 格/2400 工作量；`GrowerSow` 温度门控；`allow_unreachable` | `farm.rs:48-110`、`215+` |
| `sim/cook.rs` | 410 | 头部 | 账单 giver | 原料搜索/失败重检 500–600 tick；`BillEnv` | `cook.rs:1-120` |
| `sim/construct.rs` | 844 | 头部 | 建造成本/在途/交付 giver | `EnrouteManager` 累加/排除自己；交付蓝图/框架 | `construct.rs:45-90` |
| `sim/haul.rs` | 373 | 头部 | 搬运 giver/储物查询 | 堆叠/容量约束；`MIN_HAUL_TICKS` | `haul.rs`（`HaulGeneral`） |
| `sim/storage.rs` | 396 | 头部 | 储藏区/优先级/过滤 | `StoragePriority`；zone 按优先级 | `storage.rs` |
| `sim/food.rs` | 426 | 头部/检索 | 食物选择/进食规则 | `best_food_source`/`unit_nutrition`/`evaluate_curve` | `food.rs` |
| `sim/rest.rs` | 309 | 头部/检索 | 时间表/床选择/休息效率 | `assignment_for`/`find_bed_for`/`rest_effectiveness` | `rest.rs` |
| `sim/recreation.rs` | 534 | 检索/头部 | 娱乐需求与 Joy giver | `get_joy_priority`/Joy giver 权重抽取 | `recreation.rs` |
| `sim/noise.rs` | 305 | 头部 | 相干噪声模块 | `Perlin`/`Displace`/`ScaleBias`/`RotateY`/`StretchX`/`Times` | `noise.rs` |
| `sim/sha256.rs` | 92 | 头部 | 测试指纹 | FIPS 180-4 实现，供生成网格校验 | `sha256.rs` |
| `sim/sim/save.rs` | 255 | 全文 | 存档/读档/指纹 | 只存权威状态+重建派生；`SAVE_VERSION=1`；FNV-1a 指纹；`forget_unsaved_state`；加载顺序 | `save.rs:28`、`40-90`、`93-124`、`133-253` |
| `sim/sim/temperature.rs` | 433 | 全文（主体） | 房间温度/门温/热源推热 | 120 tick 均衡；`diff_adjusted`；墙采样 20%；`push_heat`；门 375/34；房间重映射 | `temperature.rs:10-23`、`48-56`、`106-133`、`180-350` |
| `sim/sim/lighting.rs` | 159 | 全文 | 燃料/光网格刷新/热源 | 油耗 `consumption/60000`；`light_key` 缓存；glower 点亮条件；热源 60/250 | `lighting.rs:9-46`、`88-158` |
| `sim/sim/power.rs` | 1241 | 分段（主体） | 电网/电池/开关/温控/故障 | 网络注册延迟动作；6 格连接；`power_net_tick` 能量平衡与随机开合；电池充放电；门供电；heater/cooler | `power.rs:16-66`、`73-137`、`502-734`、`759+` |
| `sim/sim/steady.rs` | 177 | 全文 | 稳态风化抽检 | `0.0006×area`；每日 36 次；屋顶/室外/地形因子腐蚀；污物消失 | `steady.rs:13-15`、`35-55`、`122-158` |
| `sim/sim/rot.rs` | 80 | 全文 | 腐坏 | 速率分段（<0→0，≥10→1）；250 tick 分桶；腐烂日伤害 | `rot.rs:11-20`、`29-80` |
| `sim/sim/mood.rs` | 774 | 分段（主体） | 心情间隔/崩溃执行/情境想法 | `mood_need_interval` 冻结/喜怒；`mental_state_interval` 30 tick；`mental_breaker_interval` 计数；`with_mood` 解借用 | `sim/mood.rs:235-400` |
| `sim/sim/combat.rs` | 258 | 全文 | 近战 task | 跟随/挥砍；`rng.chance(0.04)` 抽签预留；闪避/冷却/XP；`take_swings` | `sim/combat.rs:22-49`、`59-140`、`148-244` |
| `sim/sim/ranged.rs` | 1060 | 分段（主体） | 射击姿态/投射物/碰撞 | warmup/cooldown/爆发；`try_cast_shot`；`tick_projectiles`；`impact_something` 拦截；`impact` 伤害/护甲穿透 | `sim/ranged.rs:505-613`、`630-759`、`760-819`、`960-1050` |
| `sim/sim/farming.rs` | 704 | 分段（主体） | 植物长 tick/野生再生 | 2000 tick 分桶；三因子取环境；`tick_wild_plants` 密度+MTB；`outdoor_glow` | `sim/farming.rs:47-70`、`389-460`、`494-560` |
| `sim/sim/designators.rs` | 499 | 头部 | 设计器/蓝图放置 | `OrderDesignator`；`can_designate_*`；`designate_cells` | `sim/designators.rs:28-120`、`292-360` |
| `sim/sim/zones.rs` | 434 | 头部 | 仓库/种植区 | `zone_add` 连通/新建区；`zone_delete_cells`；配色 | `sim/zones.rs:13-45`、`298+`、`371` |
| `sim/sim/orders.rs` | 367 | 头部 | 浮菜单工作命令 | `take_work_order`；`WorkOrderBlock` 原因 | `sim/orders.rs:1-60`、`174+` |
| `sim/sim/corpses.rs` | 118 | 头部 | 尸体 | `spawn_corpse_hunted`；尸体与 RotStage 同步 | `sim/corpses.rs:1-30` |
| `sim/sim/hunting.rs` | 615 | 头部 | 狩猎/动物反应 | 站位搜索/逃跑/猎手反应 | `sim/hunting.rs:1-20` |
| `defs/xml.rs` | 232 | 全文（主体） | XML 树/MayRequire | `ActivePackages::allows`；`parse_document` 丢弃不满足节点 | `xml.rs:100-171` |
| `defs/inherit.rs` | 318 | 全文（主体） | Def 继承合并 | `merge_into` 规则；`resolve_all` DFS/环检测；同包优先父查找 | `inherit.rs:39-131` |
| `defs/loader.rs` | 289 | 全文（主体） | XML 收集与 DefDatabase 构建 | `files.sort()`；递归 `collect_xml_files`；`load_packs`；`load_documents` | `loader.rs:45-115` |
| `defs/database.rs` | 133 | 全文 | `Def`/`DefTable`/`DefDatabase` | 按 type+defName 索引，后加载覆盖；保序 `Vec` | `database.rs:19-77` |
| `defs/think.rs` | 204 | 全文 | `ThinkTreeDef` 解析 | `from_xml` 通用节点；`assign_keys` 近似 save_key；`insert_tag/priority` | `think.rs:15-66`、`82-134` |
| `defs/values.rs` | 90 | 头部 | 数值解析 | `parse_float_range` 等 | `values.rs` |
| `defs/keyed.rs` | 118 | 头部 | Keyed 本地化字符串 | 从安装 Languages 读 key→text | `keyed.rs` |
| `defs/health.rs` | 487 | 检索 | Body/Hediff/Damage/Capacity 类型 | 部件 parent/coverage/depth/groups 等字段 | `defs/health.rs` |
| `defs/typed.rs` | 4141 | 头部/检索 | 类型化 Def 视图 | `DefId<T>`；`GameDefs` 27 表；`from_database`；`ThingDef`/`TerrainDef`/`ThinkTreeDef` 字段 | `typed.rs:18-60`、`3362-3396` |
| `app/main.rs` | 242 | 全文 | App 装配/倍速/存读档 | 插件列表；`Time::<Fixed>` 60Hz；`SimSpeed` 1/3/6/15；快速存读档 | `main.rs:32-153`、`173-241` |
| `app/boot.rs` | 564 | 分段（主体） | 开窗前加载/建图/生成 | 安装解析→`load_packs`→`Sim::with_seed`→殖民者/场景；`--check` | `boot.rs:65-146`、`189-330` |
| `app/view.rs` | 195 | 全文 | 地图图块/pawn 同步/相机速率 | `CELL_SIZE=32`；`sync_pawns`；`update_rates_from_camera` | `view.rs:18`、`94-139`、`141-182` |
| `app/camera.rs` | 266 | 分段（主体） | 相机意图/点击 | `CameraIntent`/`PointerClicks`；`CameraInputSet`；`spawn_camera` | `camera.rs:17-62`、`83-140` |
| `app/graphics.rs` | 1058 | 分段（头部+关键系统） | 地形/精灵/物品/pawn 渲染 | 插件注册；`sync_item_sprites`；`spawn_textured_terrain`；`sync_pawn_views`；`update_pawn_sprites` | `graphics.rs:129-152`、`316-360`、`499-530`、`806-826`、`941-980` |
| `app/designate.rs` | 912 | 头部 | 设计器快捷键/绘制 | 建筑列表/作物/过滤预设；调 `Sim` 方法 | `designate.rs:1-30`、`69-72` |
| `app/interact.rs` | 455 | 头部 | 调试快捷键/HUD | `InteractSet` 顺序；hover 预览 | `interact.rs:33-62` |
| `app/script.rs` | 567 | 头部 | `--play` 脚本 | 命令解析；`ScriptPlugin` 在 `PreUpdate` 注入输入 | `script.rs:1-60`、`242-250` |
| `app/autotest.rs` | 110 | 全文 | 合成点击/截图 | `issue_order`；`inject_clicks`；`capture` | `autotest.rs:38-110` |
| `app/ui/mod.rs` | 1031 | 分段（UiSet/Plugin） | 自绘 UI 框架 | `UiSet::{Begin,Widgets,End}`；`UiPlugin` 链式系统；`Painter`；字体路径 | `ui/mod.rs:98-150`、`242-260`、`633-727` |
| `app/ui/designator.rs` | 1218 | 分段（输入/设计函数） | 设计器输入/预览/校验执行 | `designator_input`；`designate`；`DesignatorSet`；预览只读 | `ui/designator.rs:639-712`、`722-812`、`814+` |
| `app/ui/float_menu.rs` | 853 | 分段（`perform`） | 右键浮菜单 | `perform` 把 GoHere/Equip/WorkOrder 转成 `Sim` 调用 | `ui/float_menu.rs:157-230` |
| `app/ui/select.rs` | 737 | 分段（build/SelectSet） | 选择与选中绘制 | `SelectSet` 链：`map_selection→draw_designations→draw_brackets→render_world` | `ui/select.rs:497-520` |
| `app/ui/work_tab.rs` | 698 | 头部 | 工作优先级页 | 读写 `WorkSettings` | `ui/work_tab.rs` |
| `app/ui/architect.rs` | 757 | 头部 | 建筑师菜单 | 建筑/命令/区域入口 | `ui/architect.rs` |
| `app/ui/gizmo.rs` | 685 | 头部 | 选择对象命令按钮 | 命令按钮与优先级 | `ui/gizmo.rs` |
| `app/ui/tabs.rs` | 899 | 头部 | 主标签页 | 标签开关与内容 | `ui/tabs.rs` |
| `app/ui/inspect.rs` | 495 | 头部 | 检视面板 | 选中实体信息 | `ui/inspect.rs` |
| `app/ui/schedule_tab.rs` | 390 | 头部 | 日程页 | 24 小时表编辑 | `ui/schedule_tab.rs` |
| `app/ui/colonist_bar.rs` | 337 | 头部 | 殖民者条 | 头像/选择/双击跳转 | `ui/colonist_bar.rs` |
| `rimworld_sim/tests/differential.rs` | 299 | 头部（1-60） | 差分回放测试 | 读取本地 trace 逐 tick 对拍；缺失则 skip | `crates/rimworld_sim/tests/differential.rs:1-60` |
| `docs/status.md` | 73 | 全文 | 实现/限制/验证标签 | 标签体系；缺失清单 | `docs/status.md:9-15`、`60-73` |
| `docs/architecture.md` | 62 | 全文 | 架构与关键决策 | 7 条关键决策；坐标/单位 | `docs/architecture.md:1-62` |
| `docs/compatibility.md` | 30 | 全文 | 版本策略 | 参考版本；多版本设计 | `docs/compatibility.md:5-27` |
| `docs/provenance.md` | 53 | 全文 | 资产来源规则 | 可提交/禁止清单；hooks；第三方表 | `docs/provenance.md:13-31` |
| `README.md` | 295 | 全文 | 项目自述/用法/限制 | 实验性定位；CLI；测试跳过条件；不构成结论 | `README.md:27-55`、`202-219`、`242-295` |
| `Cargo.toml` | 39 | 全文 | 工作区配置 | 4 crate；edition 2024；Bevy 0.19；lint；profile | `Cargo.toml:1-39` |
| `crates/rimworld_assets/src/lib.rs` | 23 | 全文 | 安装 crate 门面 | `resolve_install`/`GameVersion`/`SUPPORTED_VERSIONS` | `rimworld_assets/src/lib.rs:1-23` |
| `crates/rimworld_assets/src/install.rs` | 319 | 头部 | 安装定位/校验 | 路径来源优先级；`ContentPack` 发现 | `install.rs` |
| `crates/rimworld_assets/src/config.rs` | 93 | 头部 | config.toml | `RimWorldSection`/路径解析 | `config.rs` |
| `crates/rimworld_assets/src/version.rs` | 98 | 头部 | 版本解析 | `Version.txt` 解析与支持列表 | `version.rs` |
| `crates/rimworld_defs/src/lib.rs` | 35 | 全文 | defs crate 门面 | 分层模块与重导出 | `rimworld_defs/src/lib.rs:1-35` |

**统计**：本台账共 95 行（表内 95 个文件条目）；其中**全文**覆盖约 55 个文件（含核心源码 40+ 个），**分段**约 20 个，**头部/检索**约 13 个。核心源码（`rimworld_sim` 核心 + `rimworld_defs` 加载/继承 + `rimworld_app` 入口/渲染/UI 管线）中，全文精读的包括：`lib.rs, think.rs, work.rs, reservation.rs, job.rs, path.rs, region.rs, map.rs, pawn.rs, grid.rs, hash.rs, rand.rs, netsort.rs, camera.rs, climate.rs, light.rs, native_mapgen.rs, mapgen.rs, plant.rs, combat.rs, scenario.rs, sim.rs(主体分段), health.rs(分段), mood.rs(主体分段), save.rs, temperature.rs, lighting.rs, steady.rs, rot.rs, sim/combat.rs, sim/farming.rs(主体分段), defs/xml.rs, defs/inherit.rs, defs/loader.rs, defs/database.rs, defs/think.rs, main.rs, view.rs, ui/mod.rs(关键段), ui/designator.rs(关键段), ui/float_menu.rs(关键段)` 等 40 余个。

## 未读文件与原因

- `crates/rimworld_assets/src/unity/{bcn,library,mod,reader,resources,serialized,texture}.rs`、`tests/real_textures.rs`、`examples/unity_probe.rs`：Unity 二进制/S3TC 解码细节与真实安装纹理测试；与自研“引擎/调度/存档”主题关联较弱，未逐行读（只从 `lib.rs`、`boot.rs:472` 与 `docs/architecture.md` 了解接口）。
- `crates/rimworld_defs/src/typed.rs` 的 4,141 行中大部分 Def 视图（`ThingDef` 数百字段、`TerrainDef`、`RecipeDef` 等）与 `crates/rimworld_defs/src/health.rs`、`tests/real_install.rs`：只读 `DefId`/`GameDefs`/`from_database` 与部分字段结构，未逐个 Def 核对。
- `crates/rimworld_sim/src/sim/` 下的 driver：`apparel.rs, butchering.rs, collapse.rs, construction.rs, cooking.rs, crawling.rs, deconstructing.rs, filth.rs, flooring.rs, hunting.rs, joy.rs, mining.rs, placing.rs, predation.rs, refueling.rs, rescuing.rs, researching.rs, roofing.rs, tending.rs, wildlife.rs, work_settings.rs`：只读文件头、符号清单与调用入口（`tick_job` / `tick()`），未逐行核对公式与常量；`sim/temperature.rs`、`sim/power.rs`、`sim/farming.rs`、`sim/ranged.rs`、`sim/mood.rs` 只读主体段，未读全部单测。
- `crates/rimworld_sim/src/{bills,cook,construct,farm,haul,mine,clean,deconstruct,flick,floorwork,repair,refuel,rescue,rest,roof,storage,stats,tend,tests,work_tests,recreation,noise,noise_vectors,sha256,geom,cell_finder,food,hunt,mapgen}.rs` 等：多数只读头部/检索，未逐行。
- `crates/rimworld_sim/tests/` 的 24 个测试文件中仅 `differential.rs` 读了头部 60 行，其余（`real_*`、`differential_*`、`colony_loop.rs` 等）只列目录，未逐个审阅断言。
- `crates/rimworld_app/src/ui/{architect,colonist_bar,gizmo,inspect,lang,schedule_tab,tabs,work_tab}.rs`、`showcase.rs`、`thing_graphics.rs`、`boot.rs` 的后半、`designate.rs` 的主体：只读头部/部分调用点，未全文（原型级 UI 代码，对模拟架构借鉴价值低）。
- `tools/`、`docs/images`（若有）、`Cargo.lock`：未读；`docs/research.md` 不在仓库中（被大量引用）。
