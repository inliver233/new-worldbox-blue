# 20-powder-toy 逐文件精读台账（READING_LOG）

> 路径相对 `repos/20-powder-toy/`；commit `b3e723a`（版本 100.1.402）。阅读方式：**全文** = 用 `Read`/`cat` 逐段覆盖整个文件；**分段** = 用 `Read` 精读关键大段（>60%）而未逐行覆盖全部；**检索** = 仅 `rg`/`grep -n` 与局部 `Read` 抽查。行数为 `wc -l` 结果。全表共 83 条文件记录：阅读方式为“全文”58 条（其中多个是 10–100 行的声明头/小文件，另有 `Simulation.cpp`/`Renderer.cpp`/`Air.cpp`/`Editing.cpp`/`Fft.cpp`/`GameSave.cpp` 等大文件全文或近全文）、分段 16 条、检索 6 条，另有 3 条目录级扫描。

## 一、模拟核心（`src/simulation/` 与 `src/` 常量）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `src/SimulationConfig.h` | 66 | 全文 | 全局常量/双网格 | CELL=4、CELLS 153×96、RES 612×384、NPART 235,008；AIR_TSTEPP/V、VLOSS/PLOSS、VADV；最大速度 1e4；光子 SURF_RANGE/GLASS_IOR 等 | `:8,11-20,32-41,54-66` |
| `src/simulation/Particle.h` | 31 | 全文 | 粒子布局 | 14 个 4 字节字段 = 56B；FIELD_* 为属性表下标 | `:5-31` |
| `src/simulation/Particle.cpp` | 62 | 全文 | 粒子反射表 | offsetof 属性表；别名 pavg0→tmp3、pavg1→tmp4、dcolor→dcolour；PossiblyCarriesType 6 字段 | `:5-62` |
| `src/simulation/Element.h` | 85 | 全文 | 元素表 | 30+ 字段分组：物理系数/反应属性/热/四阈值/7 个函数钩子/DefaultProperties；`ELEMENT_NUMBERS` 声明 `Element_XXX()` | `:15-85` |
| `src/simulation/Element.cpp` | 290 | 全文 | 元素表/反射/legacy | 构造默认值；GetProperties 36 项；legacyUpdate 旧反应（WTRV/WATR/SLTW/DSTW/ICEI/SNOW 与 pv 阈值）；defaultGraphics；basicCtypeDraw/ctypeDrawVInTmp/VInCtype | `:4-55,57-109,111-228,230-290` |
| `src/simulation/ElementDefs.h` | 96 | 全文 | 类型/属性位/宏/PMAP | TYPE_* 五态、PROP_* 位、FLAG_*、UPDATE/GRAPHICS/CREATE/CTYPEDRAW 宏、PMAPBITS=9、ID/TYP/PMAP；MAX_TEMP/MIN_TEMP/MAX_PRESSURE | `:5-33,35-42,47-63,66-85` |
| `src/simulation/ElementGraphics.h` | 57 | 全文 | 渲染模式位 | PMODE_*、OPTIONS/NO_DECO/DECO_FIRE、FIRE_*、EFFECT_*、RENDER_*、COLOUR_*、DISPLAY_* | `:4-58` |
| `src/simulation/ElementCommon.h` | 14 | 全文 | 元素公共包含 | 所有元素 .cpp 的统一头 | `:1-14` |
| `src/simulation/TransitionConstants.h` | 13 | 全文 | 转换哨兵 | IPL/IPH/ITL/ITH、NT=-1、ST=PT_NUM | `:4-13` |
| `src/simulation/StructProperty.h` | 41 | 全文 | 反射类型 | PropertyType 枚举 10 项、PropertyValue variant、StructProperty/StructPropertyAlias | `:6-41` |
| `src/simulation/Air.h` | 34 | 全文 | 空气子系统声明 | 10 个 float 场 + 2 张阻挡图 + kernel[9]；make_kernel/update_air/update_airh | `:7-34` |
| `src/simulation/Air.cpp` | 575 | 全文 | 空气/环境热 | 高斯核 exp(-2(i²+j²))；update_air 五段式；update_airh 扩散+远距平流+Boussinesq 对流；vorticity/vorticityBmap；ApproximateBlockAirMaps；构造默认 295.15K/AIRC_BOUSSINESQ/vortCoeff 0.1 | `:8-27,47-62,79-253,260-497,516-575` |
| `src/simulation/Simulation.h` | 283 | 全文 | 核心状态容器 | Parts(data/active/pfree/Alloc/Free/Flatten)；RenderableSimulation 只读渲染态；Simulation 私有态(grav/air/rng/portalp[101][8][80]/wireless/gol[YRES][XRES][5]/pmap_count)；CHANNELS=101；water_equal_test=0 | `:24,38-116,118-176` |
| `src/simulation/SimulationData.h` | 175 | 全文 | 数据表声明 | O_WL_*/WL_* 墙操作码与 ID；UI_WALLCOUNT=19；SimulationData(elements[512]/graphicscache/wtypes/msections/can_move[512][512]/builtinGol/customGol/elementGraphicsMx) | `:18-58,127-175` |
| `src/simulation/SimulationData.cpp` | 396 | 全文 | 元素/墙/菜单/碰撞表 | builtinGol 24 条与 ruleset 位布局注释；LoadWalls 19 项；LoadMenus 16 分区；init_can_move 全规则；GetCustomGOLByRule 二分；IsHeatInsulator/HeatCapacityOf/DestructibilityScore | `:13-48,50-74,76-97,99-247,343-396` |
| `src/simulation/Simulation.cpp` | 3,988 | 全文（分 15 段 Read 覆盖 1–3988，仅 clear_sim 尾部 ~15 行未逐行） | 模拟引擎全部 | Load/Save/SaveSimOptions；flood_prop/FloodINST/flood_water；set_emap；IsWallBlocking；eval_move/try_move/do_move/move；get_normal(_interp)；kill/part_change_type/create_part/Alloc；PlanMove；GetNeighbourhood；UpdateParticles；TransitionPhase；MovementPhase；RecalcFreeParticles/Flatten；SimulateGoL；CheckStacking；UpdateGravityMask；BeforeSim/AfterSim；DispatchNewtonianGravity/EnableNewtonianGravity | `:26-42,44-338,340-498,512-583,692-762,927-982,1073-1188,1190-1500,1581-1607,1671-1746,1751-2010,2085-2252,2262-2409,2411-2862,2864-3345,3347-3441,3443-3618,3620-3724,3727-3985` |
| `src/simulation/Snapshot.h` | 50 | 全文 | 快照结构 | 全量状态字段清单（含 RngState、FrameCount、Authors）与 Hash() | `:13-50` |
| `src/simulation/Snapshot.cpp` | 45 | 全文 | 快照哈希 | FNV-1a 覆盖除 signs/Authors 外全部字段 | `:3-45` |
| `src/simulation/SnapshotDelta.h` | 81 | 全文 | 差分结构 | Diff/Hunk/SingleDiff/HalfHunk；FromSnapshots/Forward/Restore | `:9-81` |
| `src/simulation/SnapshotDelta.cpp` | 293 | 全文 | 快照差分 | 设计注释（静态/动态字段、粒子逐 uint32 属性 diff、HunkVector 语义）；FillHunkVectorPtr/Apply*；FromSnapshots/Forward/Restore | `:5-75,100-180,182-293` |
| `src/simulation/Editing.cpp` | 1,013 | 全文 | 编辑/笔刷/快照/装饰 | CreateSnapshot/Restore；clear_area；GetSample；CreateWalls/CreateWallLine/CreateWallBox/FloodWalls；CreatePartFlags(REPLACE/DELETE)；ApplyDecoration(DRAW..SMUDGE, sRGB/Linear/Gamma)；CreateParts(brush 迭代)；CreateLine/CreateBox/FloodParts(CoordStack) | `:14-86,122-160,171-356,358-406,408-577,742-809,840-1013` |
| `src/simulation/WallType.h` | 17 | 全文 | 墙类型结构 | wall_type{colour, eglow, drawstyle, textureGen, name, identifier, descs} | `:8-17` |
| `src/simulation/Stickman.h` | 35 | 全文 | 火柴人状态 | MAX_FIGHTERS=100；playerst/ fighterst 字段 | `:5-35` |
| `src/simulation/SimulationSettings.h` | 53 | 全文 | 设置枚举 | EdgeMode/AirMode/ConvectionMode/GravityMode/DecoSpace/TempScale | `:3-53` |
| `src/simulation/Sample.h` | 21 | 全文 | 光标采样 | SimulationSample 字段（粒子/墙/空气/引力/NUM_PARTS） | `:5-21` |
| `src/simulation/MenuSection.h` | 27 | 全文 | 菜单分区 | SC_WALL=0..SC_DECO=15 | `:12-27` |
| `src/simulation/BuiltinGOL.h` | 15 | 全文 | GOL 结构 | BuiltinGOL 字段 | `:6-15` |
| `src/simulation/CustomGOLData.h` | 15 | 全文 | 自定义 GOL | CustomGOLData{rule, colour1, colour2, nameString} 与 `operator<` | `:6-15` |
| `src/simulation/CoordStack.h` | 70 | 全文 | 洪泛栈 | 固定容量 XRES*YRES 的 `unsigned short[][2]` 栈，越界抛异常 | `:25-70` |
| `src/simulation/FrameTime.h` | 96 | 分段（1–60 行） | 阶段计时 | FrameTime/Span/RetiredSpan/AveragedSpan；RAII PushSpan/PopSpan | `:9-60` |
| `src/simulation/FrameTime.cpp` | 49 | 全文 | 阶段计时实现 | EndFrame 对同名 span 做 0.05 滑动平均 | `:7-49` |

## 二、引力子系统（`src/simulation/gravity/`）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `gravity/Gravity.h` | 15 | 全文 | 引力接口 | Gravity::Exchange / Create | `:6-15` |
| `gravity/GravityData.h` | 29 | 全文 | 引力数据 | GravityInput{mass,mask}、GravityOutput{forceX,forceY}，粗格 PlaneAdapter | `:9-29` |
| `gravity/GravityPtr.h` | 9 | 全文 | 智能指针 | 唯一指针+删除器 | `:1-9` |
| `gravity/Null.cpp` | 15 | 全文 | 空实现（渲染侧） | Exchange 空操作、Create 返回空对象（meson 给 render_files） | `:1-15` |
| `gravity/Fft.cpp` | 251 | 全文 | FFT 牛顿引力 | blocks=2*CELLS、transSize=29,568、scaleFactor=-M_GRAV/(NCELL*4)；r2c/c2r plan；核 d/|d|³；worker 线程与条件变量；Exchange 的 lazy init TODO、memcmp 跳过、swap 输入输出 | `:14-27,102-134,136-210,209-251` |

## 三、环境工具（`src/simulation/simtools/`）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `simtools/HEAT.cpp` | 28 | 全文 | 加热工具 | SimTool::Tool_HEAT + perform 修改 cpart->temp（PUMP/GPMP 系数 0.1，其余 2.0）并钳制 | `:7-36` |
| `simtools/WIND.cpp` | 37 | 全文 | 风工具 | performDrawLine 按拖动方向与强度修改粗格 vx/vy | `:9-37` |
| `simtools/NGRV.cpp` / `PGRV.cpp` | 18 / 18 | 全文 | 短时引力井 | 每帧把 `gravIn.mass[cell] = ±strength*5.0f` | `:14-18` |
| `simtools/meson.build` | 21 | 全文 | 工具列表 | 11 个工具名 → ID 生成 | `:1-21` |

## 四、元素实现（`src/simulation/elements/`）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `elements/WATR.cpp` | 101 | 全文 | 液体/导电 | 属性表（Advection .6、Loss .95、Falldown 2、Weight 30、HeatConduct 29、373K→WTRV、273.15K→ICEI）；update 3×3 邻域 SALT/RBDM/FIRE/SLTW/ROCK 反应 | `:5-47,49-101` |
| `elements/DUST.cpp` | 45 | 全文 | 粉末 | 轻粉 DUST：Advection .7、Loss .8、Falldown 1、Weight 85、HeatConduct 70、Flammable 10；无 update | `:3-45` |
| `elements/OIL.cpp` | 42 | 全文 | 液体 | Weight 20、HeatConduct 42、333K→GAS | `:3-42` |
| `elements/GAS.cpp` | 43 | 全文 | 气体 | Diffusion .75、Weight 1、Collision -0.1；573K→FIRE；高压 6→OIL | `:3-43` |
| `elements/FIRE.cpp` | 426 | 全文 | 高温/点燃/LAVA 化学 | Element_FIRE_update 按 FIRE/PLSM/LAVA 分派；5×5 邻域点燃概率 `chance(Flammable+pv*10,1000)`；LAVA 高压变质出矿（BRMT/GOLD/QRTZ/IRON/URAN…）；graphics 用 flameTable 且返回 0 不缓存；create life 120..169；updateLegacy 旧反应 | `:9-54,56-324,326-403,405-426` |
| `elements/SPRK.cpp` | 421 | 分段（1–150 行精读） | 电火花 | 属性 HeatConduct 251、TYPE_SOLID\|LIFE_DEC、CarriesTypeIn ctype；life<=0 按 ctype 设寿命并回退；分派 NTCT/PTCT/ETRD/NBLE/TESC；调用 Element_FIRE_update | `:10-54,56-150` |
| `elements/STKM.cpp` | 2,002 | 分段（约 75%：1–60、60–530、527–1056、1330–1435、1880–2002） | 火柴人运动/AI 共用层 | 步态参数 paramsBest/Fast/Slow；verletStep/simJoint/simAngle/collide；interact 感知伤害/吸收元素；movement 步态状态机+游泳+火箭靴+动作键；run_stickman 入口；init_legs；set_element；legacy 段 | `:10-60,64-69,112-117,143-199,209-323,413-525,527-1262,1266-1430,1888-2002` |
| `elements/FIGH.cpp` | 292 | 分段（1–200 行精读） | 斗士 AI | 目标选择；shootable/harmful/dangerous 判定；cutoff 公式（"completely bogus formula"）；score/frustration 启发式 | `:60-200` |
| `elements/PLNT.cpp` | 435 | 分段（1–80 行） | 植物/树 | 树生长字段打包注释（ctype/tmp-tmp4/life）；温度窗口 278.15–343.15K | `:9-41,43-70` |
| `elements/SEED.cpp` | 304 | 分段（1–60 行） | 种子基因 | 与 PLNT 共用字段语义，ctype 首位表示已杂交；673.15K→FIRE | `:9-47,49-53` |
| `elements/CLNE.cpp` | 92 | 分段（1–50 行） | 克隆元素 | CarriesTypeIn ctype；CtypeDraw=ctypeDrawVInTmp；PROP_NOCTYPEDRAW | `:5-48` |
| `elements/LIFE.cpp` | 119 | 分段（1–40 行） | 生命游戏元素 | PROP_LIFE、temp 9000、默认 B3/S23 | `:6-40` |
| `elements/meson.build` | 210 | 全文 | 元素注册 | 195 个元素名按序分配 ID；foreach 生成 `simulation_elem_src/ids` | `:1-210` |

## 五、图形与渲染（`src/graphics/`）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `graphics/Renderer.h` | 105 | 全文 | 渲染器声明 | 成员 video/persistentVideo/warpVideo/fire_r/g/b/fire_alpha；方法表；RenderPreset | `:19-105` |
| `graphics/Renderer.cpp` | 1,736 | 全文 | 软件渲染 | RenderBackground 仅 draw_air；RenderSimulation 顺序；ApproximateAccumulation 15 遍；render_parts graphicscache/HOT_GLOW/颜色模式/装饰混合/pixel_mode 全套原语/drawing_budget；draw_air 各模式；DrawWalls drawstyle 0-4 与 WL_STREAM 流线；render_fire 3×3 扩散衰减；renderModePresets；AdjustHdispLimit；prepare_alpha TODO；PopulateTables 渐变表；ApplySettings | `:19-80,242-970,972-1133,1135-1428,1439-1526,1528-1596,1598-1641,1650-1736` |

## 六、平台/入口/公共

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `src/PowderToySDL.cpp` | 509 | 全文 | 平台主循环/事件 | EngineProcess 双节拍（tickSchedule/drawSchedule/clientTickSchedule/fpsUpdateSchedule）；FpsLimit 三模式；EventProcess 各 SDL 事件（KEY/TEXT/MOUSE/DROP）；SDLSetScreen 窗口重建；blit | `:31-34,89-92,107-115,174-299,301-421,423-504` |
| `src/PowderToy.cpp` | 612 | 分段（约 50%：1–90 入口与 495–560 初始化） | 进程入口 | main→Platform::InvokeMain；Main 中 X86KillDenormals()、单例创建、openSave、bluescreen 捕获 | `:246-253,495-560` |
| `src/FrameSchedule.h` | 41 | 全文 | 帧调度 | 时间块对齐 `Arm(fps)`、`HasElapsed`、`GetFrameTime` | `:6-40` |
| `src/FpsLimit.h` | 34 | 全文 | 帧率枚举 | FpsLimit/DrawLimit 变体；minSane/maxSane；默认 60/60 | `:4-34` |
| `src/X86KillDenormals.cpp` | 9 | 全文 | 浮点环境 | `_MM_SET_FLUSH_ZERO_MODE(ON)`、`_MM_SET_DENORMALS_ZERO_MODE(ON)` | `:5-9` |
| `common/tpt-rand.h` | 39 | 全文 | RNG 接口 | xoroshiro128+ State = array<u64,2>；线程 RNG 使用约定注释 | `:7-38` |
| `common/tpt-rand.cpp` | 70 | 全文 | RNG 实现 | next/gen/operator()/between/chance/uniform01；seed 将两半设为 sd | `:10-67` |
| `tasks/Task.h` | 49 | 全文 | 后台任务 | 进度/状态/错误字段 + 主线程通知方法 | `:7-49` |
| `tasks/Task.cpp` | 170 | 全文 | 后台任务实现 | detach 线程 doWork_wrapper + taskMutex；主线程 Notify* | `:5-170` |
| `gui/game/tool/Tool.h` | 69 | 全文 | 工具基类 | ToolID/Identifier/Strength/标志；Click/Draw/DrawLine/DrawRect/DrawFill/Drag/Select | `:13-69` |
| `gui/game/tool/ElementTool.cpp` | 53 | 全文 | 元素工具 | Draw→CreateParts(-2)、DrawLine→CreateLine、DrawRect→CreateBox、DrawFill→FloodParts；PlopTool | `:6-53` |
| `gui/game/Brush.h` | 92 | 分段（1–60 行） | 笔刷 | bitmap/outline PlaneAdapter、迭代器只枚举 bitmap 真值偏移、radius | `:10-60` |

## 七、GUI 主控（分段精读）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `gui/game/GameModel.cpp` | 1,968 | 分段（约 25%） | MVC 模型/模拟步进/历史 | Tick 轮询投票；SetPaused 补齐分片；FrameStep/queuedFrames；UpdateUpTo 分段接口；BeforeSim/AfterSim 与 Lua 事件；HistoryPush/Restore/Forward；CustomGOL 持久化 | `:559-686,1121-1135,1222-1225,1660-1739` |
| `gui/game/GameModel.h` | 355 | 分段（检索关键成员） | 模型声明 | history deque、paused/queuedFrames、IsSimRunning | `:55-100,340-355` |
| `gui/game/GameView.cpp` | 2,862 | 分段（约 20%） | 视图/输入/渲染线程 | OnMouseDown 历史快照与工具分派；OnMouseUp；OnKeyPress 撤销/重做；OnDraw 线程化渲染分支；RenderSimulation 带锁；RendererThread/Start/Stop/Pause/Dispatch/Wait；HUD FrameTime 显示 | `:1105-1260,1360-1525,2143-2197,2590-2655,2735-2861` |
| `gui/game/GameController.cpp` | 1,806 | 分段（约 15%） | 控制器 | HistoryRestore/Snapshot/Forward；PlaceSave；DrawRect/Line/Fill/Points；Update（UpdateUpTo(NPART)）；ThreadedRenderingAllowed | `:174-222,253-260,363-418,917-999,1790-1793` |

## 八、存档与客户端（分段精读）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `client/GameSave.h` | 149 | 全文 | 存档模型 | 字段表（blockSize/version/particles/各粗格 PlaneAdapter/选项/stkm/authors） | `:55-149` |
| `client/GameSave.cpp` | 2,914 | 分段（约 25%） | 存档序列化 | Expand 魔数分派；readOPS 头/上限/BSON 字段；CarriesTypeIn 重映射与缺失元素；serialiseOPS 头+压缩；rngState/frameCount；readPSv 入口；partsPos/parts 编解码片段 | `:180-238,466-606,629-655,938-1074,1345-1372,2680-2777` |
| `client/SaveFile.cpp` | 89 | 分段（1–60 行） | 存档文件 | 懒加载、错误字符串、取/设 GameSave | `:1-60` |

## 九、Lua（检索 + 关键段）

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `lua/LuaElements.cpp` | 909 | 检索 + 关键段（400–470） | 元素表脚本接口 | `sim:element(id, table)` 按 Element::GetProperties 写回；Update/Graphics/Create 钩子替换为 lua*Wrapper；false 还原内置 | `:403-470` |
| `lua/LuaTools.cpp` | 431 | 检索（300–315） | 自定义工具 | 回调表 perform/click/drag/draw/drawLine/drawRect/drawFill/select | `:304-311` |
| `lua/LuaSimulation.cpp` | 2,290 | 检索（函数清单） | 模拟脚本 API | 60+ `sim:` 方法清单（ambientHeatSim/heatSim/newtonianGravity/…/createParts/floodParts/deco*/saveStamp/loadStamp） | `:21-992` 区域 |

## 十、其余只做了目录/检索扫描的目录

| 目录/文件 | 方式 | 说明 |
|---|---|---|
| `src/debug/*` | 检索 | 调试叠加层（DebugParts/ElementPopulation/AirVelocity/ParticleDebug/SurfaceNormals）只确认文件与 Draw 接口 |
| `src/gui/`（非 `game/`） | 目录 + 检索 | `interface/`、`dialogues/`、`options/`、`render/` 等未精读 |
| `src/client/http/*`、`src/client/Client.*` | 检索 | 仅确认 libcurl worker 线程与投票轮询引用点 |
| `src/prefs/`、`src/resampler/`、`src/bzip2/` | 目录 + 检索 | 未读实现 |
| `android/`、`cross-examples/`、`resources/`、`subprojects/`、`.github/` | 目录 | 构建/打包/CI，非模拟逻辑 |
| `README.md`、`LICENSE`、`meson.build`、`meson_options.txt`、`src/meson.build` | 检索/摘抄 | 版本 100.1.402、C++20、依赖、GPLv3、元素 ID 生成；未把 README 宣传语当结论 |

## 未读文件与原因

1. **约 180 个其余元素文件**（`src/simulation/elements/*.cpp` 共 195 个）：它们遵循同一“属性表 + update 5×5/3×3 邻域 + graphics/create 钩子”范式，已通过 FIRE/SPRK/WATR/DUST/OIL/GAS/STKM/FIGH/PLNT/SEED/CLNE/LIFE 覆盖范式；仅在需要核对具体反应时才检索；逐读不会增加新的架构性结论。特别未读：`PIPE.cpp`（629 行，管道传输/PPIP）、`LIFE.cpp` 全部、`ACID.cpp`。
2. **`src/lua/LuaScriptInterface.cpp`、`LuaSimulation.cpp` 全文、`LuaRenderer.cpp` 等**：Lua 是外围脚本层，已读 `LuaElements.cpp:403-470` 与 `LuaTools.cpp:304-311` 两个关键接缝、并列出 `LuaSimulation.cpp` 的 API 清单；未逐行读实现。
3. **`src/gui/` 的大多数对话框、文件浏览器、选项页、控制台**：UI 细节与模拟架构无关。
4. **`src/client/GameSave.cpp` 的 `partsPos` 完整解码/编码与 `readPSv` 旧格式全文**：格式很旧（≤77.0 时代）且篇幅大；只确认头/分派/上限/字段名，作为“旧格式迁移存在”的证据。
5. **`src/simulation/Simulation.cpp` 中 `clear_sim` 尾部约 15 行（约 1058–1072）** 与 **`STKM.cpp` 的 legacy 约束/锁链段（约 1056–1330、1435–1880）**：前者为清空状态代码、后者为旧版兼容实现，已读其入口/出口与注释。
6. **`src/prefs/`、`src/resampler/`、`src/bzip2/`、`src/tasks/TaskWindow.*`、`src/client/http/*`**：非核心；只确认被引用方式。
7. **未构建、未运行任何仓库脚本**（仅执行 `git log`、`wc`、`grep`/`rg` 与 `Read` 只读操作）；本报告无实测数据，所有数值为静态估算并标 `[推断]`。
