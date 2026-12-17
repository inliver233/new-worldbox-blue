# 20-powder-toy 附录（APPENDIX）

> 路径相对 `repos/20-powder-toy/`；commit `b3e723a`（版本 100.1.402）。本附录是 `REPORT.md` 的速查手册：A 字段表、B 常量表、C 公式/伪代码、D 端到端调用链、E 证据锚点索引、F 术语枚举速查、G 未验证项。所有字段名、常量值、公式均来自源码逐行阅读，推断处标 `[推断]`/`[归纳]`。

## A. 核心数据结构字段表

### A.1 `Particle`（`src/simulation/Particle.h:5-22`，sizeof = 56 字节）

| # | 字段 | 类型 | 偏移(字节) | 语义/复用 |
|---|---|---|---|---|
| 1 | `type` | `int` | 0 | 元素 ID；0=`PT_NONE` 空槽 |
| 2 | `life` | `int` | 4 | 寿命/计时；**空闲链 next**（`Simulation.cpp:1788`）；SPRK 剩余步数、FIRE/LAVA 寿命、STKM HP |
| 3 | `ctype` | `int` | 8 | 携带类型：SPRK 载体、LAVA/PIPE 内容物、ICEI 来源、PHOT 30 位波长掩码、PLNT/SEED 基因 |
| 4 | `x` | `float` | 12 | 像素中心坐标（取整 `int(x+0.5f)`） |
| 5 | `y` | `float` | 16 | 同上 |
| 6 | `vx` | `float` | 20 | 速度（像素/帧） |
| 7 | `vy` | `float` | 24 | 同上 |
| 8 | `temp` | `float` | 28 | 温度 K；默认 `R_TEMP+273.15=295.15` |
| 9 | `tmp3` | `int` | 32 | 私有临时量；旧存档压力（`PressureInTmp3`）；别名 `pavg0` |
| 10 | `tmp4` | `int` | 36 | 私有临时量；别名 `pavg1`；PIPE 存档 ctype |
| 11 | `flags` | `int` | 40 | `FLAG_STAGNANT=1`、`FLAG_SKIPMOVE=2`、`FLAG_MOVABLE=FLAG_PHOTDECO=FLAG_OLDSTKM=8` |
| 12 | `tmp` | `int` | 44 | 私有临时量（FIGH→fighters 下标、PLNT 分支掩码、SEED 基因） |
| 13 | `tmp2` | `int` | 48 | 私有临时量（LIFE 状态倒计时等） |
| 14 | `dcolour` | `unsigned int` | 52 | 装饰色 ARGB（`A<<24|R<<16|G<<8|B`）；别名 `dcolor` |

- `FIELD_TYPE=0, FIELD_LIFE=1, FIELD_CTYPE=2, FIELD_TMP=9, FIELD_TMP2=10, FIELD_TMP3=11, FIELD_TMP4=12`（`Particle.h:25-31`，属性表下标）。
- `PossiblyCarriesType()` = `{FIELD_LIFE, FIELD_CTYPE, FIELD_TMP, FIELD_TMP2, FIELD_TMP3, FIELD_TMP4}`（`Particle.cpp:36-62`）；`CarriesTypeIn` 位掩码按此表选择要重映射的字段。
- `Parts`：`std::array<Particle, NPART> data; int active; int pfree;`（私有，`Simulation.h:38-45`）；`NPART=235,008` → 12.55 MiB。

### A.2 `Element`（`src/simulation/Element.h:15-85`）

| 字段 | 类型 | 默认（`Element.cpp:4-55`） | 说明 |
|---|---|---|---|
| `Identifier` | `ByteString` | `"DEFAULT_INVALID"` | 存档/脚本稳定标识 |
| `Name` | `String` | `""` | 显示名（`GetParticleType` 按大写名查找，`SimulationData.cpp:333-339`） |
| `Colour` | `RGB` | `0xFF00FF_rgb` | 基础色 |
| `MenuVisible/MenuSection/MenuSort/Enabled` | `int` ×4 | 0/0/0/0 | 菜单与启用 |
| `Advection`, `AirDrag`, `AirLoss`, `Loss`, `Collision`, `Gravity`, `NewtonianGravity`, `Diffusion`, `HotAir` | `float` ×9 | 0, `-0.0`, 1, 1, 0, 0, 1, 0, 0 | 物理系数 |
| `Falldown` | `int` | 0 | 0=气/固；1=粉；2=液 |
| `Flammable`, `Explosive`, `Meltable`, `Hardness` | `int` ×4 | 0,0,0,30 | 反应/破坏 |
| `PhotonReflectWavelengths` | `unsigned int` | `0x3FFFFFFF` | 30 位光子反射掩码 |
| `Weight` | `int` | 50 | 轻重排序（`can_move`：`moving.Weight <= dest.Weight` → 不可进） |
| `HeatConduct` | `unsigned char` | 128 | 导热概率/250；0=绝缘 |
| `HeatCapacity` | `float` | 1.0f | 体积热容，非零 |
| `Description` | `String` | "No description" | 说明 |
| `Properties` | `unsigned int` | `TYPE_SOLID`(4) | 状态位 + PROP 位 |
| `CarriesTypeIn` | `unsigned int` | 0 | 哪些字段可携带子类型 |
| `LowPressure/HighPressure/LowTemperature/HighTemperature` | `float` ×4 | `IPL(-257)/IPH(257)/ITL(-1)/ITH(10000)` | 转换阈值 |
| `LowPressureTransition/HighPressureTransition/LowTemperatureTransition/HighTemperatureTransition` | `int` ×4 | `NT(-1)` | 目标类型；`ST=512` 走特例代码 |
| `Update/Graphics` | 函数指针 | `nullptr` / `&Element::defaultGraphics` | 行为/渲染钩子 |
| `Create/CreateAllowed/ChangeType/CtypeDraw/IconGenerator` | 函数指针/工厂 | `nullptr` | 生命周期/绘制覆盖钩子 |
| `DefaultProperties` | `Particle` | 全 0，`temp=R_TEMP+273.15` | 生成时的模板 |

- 统一签名宏（`ElementDefs.h:47-63`）：`UPDATE_FUNC_ARGS = Simulation* sim, int i, int x, int y, int surround_space, int nt, Parts& parts, int pmap[YRES][XRES]`；`GRAPHICS_FUNC_ARGS = GraphicsFuncContext& gfctx, const Particle* cpart, int nx, int ny, int* pixel_mode, int* cola, int* colr, int* colg, int* colb, int* firea, int* firer, int* fireg, int* fireb`；`ELEMENT_CREATE_FUNC_ARGS = Simulation* sim, int i, int x, int y, int t, int v`；`ELEMENT_CHANGETYPE_FUNC_ARGS = ..., int from, int to`；`CTYPEDRAW_FUNC_ARGS = Simulation* sim, int i, int t, int v`。
- `Element::GetProperties()` 的 36 项名称/类型/偏移（`Element.cpp:57-109`）包括 `Name, Colour/Color, MenuVisible, MenuSort, MenuSection, Enabled, Advection, AirDrag, AirLoss, Loss, Collision, Gravity, NewtonianGravity, Diffusion, HotAir, Falldown, Flammable, Explosive, Meltable, Hardness, PhotonReflectWavelengths, CarriesTypeIn, Weight, Temperature, HeatConduct, HeatCapacity, Description, State(Removed), Properties, LowPressure, LowPressureTransition, HighPressure, HighPressureTransition, LowTemperature, LowTemperatureTransition, HighTemperature, HighTemperatureTransition`。

### A.3 `SimulationData`（`src/simulation/SimulationData.h:127-175`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `elements` | `std::array<Element, PT_NUM>` | 512 槽元素表 |
| `graphicscache` | `std::array<gcache_item, PT_NUM>` | 静态图形缓存（`isready` + `pixel_mode/cola/colr/colg/colb/firea/firer/fireg/fireb`） |
| `wtypes` | `std::vector<wall_type>` | 19 种墙（`WallType.h:8-17`） |
| `msections` | `std::vector<menu_section>` | 16 个菜单分区（`MenuSection.h:5-33`） |
| `can_move` | `char[PT_NUM][PT_NUM]` | 碰撞/交换矩阵，256 KiB；0=不动 1=交换 2=共存 3=特判 |
| `builtinGol` | `static const std::array<BuiltinGOL, NGOL>` | 24 条内置 GoL 规则 |
| `customGol` | `std::vector<CustomGOLData>` | 自定义规则（按 `rule` 排序二分，`SimulationData.cpp:249-266`） |
| `elementGraphicsMx` | `mutable std::shared_mutex` | 主线程写/渲染线程读元素图形属性 |

### A.4 `Air`（`src/simulation/Air.h:7-34`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `sim` | `Simulation&` | 反向引用 |
| `airMode` | `int` | `AIR_ON=0` 默认 |
| `ambientAirTemp` | `float` | `R_TEMP+273.15 = 295.15` |
| `edgePressure/edgeVelocityX/edgeVelocityY` | `float` | 默认 0 |
| `vorticityCoeff` | `float` | 默认 `0.1f` |
| `convectionMode` | `int` | 默认 `AIRC_BOUSSINESQ` |
| `ovx/ovy/opv/ohv` | `float[YCELLS][XCELLS]` ×4 | 双缓冲；每张 58,752 B |
| `bmap_blockair` | `unsigned char[YCELLS][XCELLS]` | 0/1 空气阻断 |
| `bmap_blockairh` | `unsigned char[YCELLS][XCELLS]` | 环境热阻断/衰减；`0x8`=完全阻断 |
| `kernel` | `float[9]` | 归一化 3×3 高斯核 |

### A.5 `Simulation`/`RenderableSimulation` 内存预算（静态估算）

| 成员 | 类型 | 字节数 | 备注 |
|---|---|---|---|
| `parts.data` | `Particle[235,008]` | 13,160,448 | 12.55 MiB |
| `pmap` | `int[384][612]` | 940,032 | 0.90 MiB |
| `photons` | `int[384][612]` | 940,032 | 0.90 MiB |
| `pmap_count` | `unsigned int[384][612]` | 940,032 | `Simulation.h:153` |
| `gol` | `unsigned int[384][612][5]` | 4,700,160 | 4.48 MiB |
| `portalp` | `Particle[101][8][80]` | 3,619,840 | 3.45 MiB（常驻，见 REPORT 12.2） |
| `vx/vy/pv/hv/fvx/fvy` | `float[96][153]` ×6 | 352,512 | `Simulation.h:100-103,146-147` |
| `bmap/emap` | `u8[96][153]` ×2 | 29,376 | |
| `Air` 双缓冲 `ovx/ovy/opv/ohv` | `float[96][153]` ×4 | 235,008 | |
| `Air` `bmap_blockair/h` | `u8[96][153]` ×2 | 29,376 | |
| `gravIn.mass/mask`, `gravOut.forceX/Y` | 4×14,688×4B | 235,008 | |
| `player/player2` + `fighters[100]` | 结构体 | 约 30 KB（`[推断]`，按 `playerst` 约 150B 估算） | `Stickman.h` |
| `SimulationData::can_move` | `char[512][512]` | 262,144 | 256 KiB |

### A.6 `GameSave`、`Snapshot`、`SnapshotDelta` 对应关系

| 概念 | `Snapshot`（内存/撤销） | `GameSave`（磁盘/网络） |
|---|---|---|
| 粒子 | `std::vector<Particle> Particles`（到 `parts.active`） | `particlesCount` + `particles`（`vector<Particle>`，按 `parts`/`partsPos` 编码） |
| 空气场 | 4 个 `vector<float>`（Pressure/VelocityX/VelocityY/AmbientHeat） | `pressure/velocityX/velocityY/ambientHeat` + `hasPressure/hasAmbientHeat` 标志 |
| 墙/电/风扇 | `BlockMap/ElecMap/BlockAir/BlockAirH/FanVelocityX/FanVelocityY` | `blockMap/fanVelX/Y/blockAir/blockAirh` |
| 引力 | `GravForceX/Y/Mass/Mask` | `gravMass/gravMask/gravForceX/Y`（仅 `grav` 启用时） |
| 无线/portal/角色 | `WirelessData/PortalParticles/players/fighters/fighcount` | `Fighters` 不单独存（FIGH 是粒子）；有 `stkm` 元数据 |
| 时间/随机 | `FrameCount`、`RngState` | `frameCount`、`rngState`、`ensureDeterminism` |
| 作者/告示牌 | `Authors`(JSON)、`signs` | `authors`(BSON)、`signs` |
| 选项 | **不含**（`Editing.cpp:76-78` TODO） | 完整（`gravityMode/airMode/.../edgeMode/legacyEnable/waterEEnabled/...`） |

## B. 关键常量参数表

| 常量 | 值 | 文件:行 | 解释 |
|---|---|---|---|
| `CELL` | 4 | `src/SimulationConfig.h:11` | 粗格边长 |
| `CELLS` | (153, 96) | `:12` | 粗格数 |
| `RES` | (612, 384) | `:13` | 像素网格 |
| `XCELLS/YCELLS/NCELL` | 153/96/14,688 | `:15-17` | |
| `XRES/YRES/NPART` | 612/384/235,008 | `:18-20` | |
| `WINDOW` | (629, 424) | `:25` | RES + (BARSIZE=17, MENUSIZE=40) |
| `MAXSIGNS` | 16 | `:29` | |
| `ISTP` | `CELL/2 = 2` | `:32` | 运动插值步长 |
| `CFDS` | `4.0f/CELL = 1.0f` | `:33` | 空气力换算 |
| `MAX_VELOCITY` | `1e4f` | `:34` | 速度上限 |
| `AIR_TSTEPP` | 0.3f | `:37` | 压力时间步 |
| `AIR_TSTEPV` | 0.4f | `:38` | 速度时间步 |
| `AIR_VADV` | 0.3f | `:39` | 远距平流权重 |
| `AIR_VLOSS` | 0.999f | `:40` | 速度耗散 |
| `AIR_PLOSS` | 0.9999f | `:41` | 压力耗散 |
| `NGOL` | 24 | `:49` | 内置 GoL 规则数 |
| `SURF_RANGE` | 10 | `:54` | 法线边界搜索范围 |
| `NORMAL_MIN_EST` | 3 | `:55` | 法线估计最少命中数 |
| `NORMAL_INTERP` | 20 | `:56` | 法线插值步数 |
| `NORMAL_FRAC` | 16 | `:57` | 法线插值缩放 |
| `REFRACT` | `0x80000000` | `:64` | 法线方向标志 |
| `GLASS_IOR` | 1.9f | `:61` | 玻璃折射率 |
| `GLASS_DISP` | 0.07f | `:62` | 玻璃色散 |
| `R_TEMP` | 22 | `:66` | 室温 ℃ |
| `M_GRAV` | `6.67300e-1f` | `:8` | 牛顿引力常数缩放 |
| `MAX_TEMP/MIN_TEMP` | 9999 / 0 | `src/simulation/ElementDefs.h:5-6` | 温度钳制 |
| `O_MAX_TEMP/O_MIN_TEMP` | 3500 / -273 | `:7-8` | 旧温度范围 |
| `MAX_PRESSURE/MIN_PRESSURE` | ±256.0f | `:10-11` | 压力/速度钳制 |
| `TYPE_PART` | 0x1 | `:13` | 粉末 |
| `TYPE_LIQUID` | 0x2 | `:14` | 液体 |
| `TYPE_SOLID` | 0x4 | `:15` | 固体 |
| `TYPE_GAS` | 0x8 | `:16` | 气体 |
| `TYPE_ENERGY` | 0x10 | `:17` | 能量 |
| `PROP_CONDUCTS` | 0x20 | `:19` | 导电 |
| `PROP_PHOTPASS` | 0x40 | `:20` | 光子可穿 |
| `PROP_NEUTPENETRATE/NEUTABSORB/NEUTPASS` | 0x80/0x100/0x200 | `:21-23` | 中子行为 |
| `PROP_DEADLY` | 0x400 | `:24` | 对火柴人致命 |
| `PROP_HOT_GLOW` | 0x800 | `:25` | 高温发光 |
| `PROP_LIFE` | 0x1000 | `:26` | GoL 类型 |
| `PROP_RADIOACTIVE` | 0x2000 | `:27` | 放射性 |
| `PROP_LIFE_DEC/KILL/KILL_DEC` | 0x4000/0x8000/0x10000 | `:28-30` | 寿命规则 |
| `PROP_SPARKSETTLE` | 0x20000 | `:31` | |
| `PROP_NOAMBHEAT` | 0x40000 | `:32` | 不参与环境热 |
| `PROP_NOCTYPEDRAW` | 0x100000 | `:33` | 不被绘制改 ctype |
| `FLAG_STAGNANT/SKIPMOVE/MOVABLE` | 1/2/8 | `:35-42` | 粒子标志 |
| `PMAPBITS/PMAPMASK/PT_NUM` | 9/511/512 | `:66-84` | 位置图打包 |
| `IPL/IPH/ITL/ITH` | -257/257/-1/10000 | `src/simulation/TransitionConstants.h:4-7` | 转换阈值哨兵 |
| `NT/ST` | -1 / 512 | `:10,13` | 无转换 / 特殊代码 |
| `CHANNELS` | 101 | `src/simulation/Simulation.h:24` | `(9999-73)/100+2` |
| `vorticityCoeff`（默认） | 0.1f | `src/simulation/Air.cpp:560` | 涡量强度 |
| `advDistanceMult` | 0.7f | `src/simulation/Air.cpp:77` | 远距平流距离 |
| `MAX_FIGHTERS` | 100 | `src/simulation/Stickman.h:5` | |
| `scaleFactor`（引力） | `-M_GRAV/(NCELL*4)` | `src/simulation/gravity/Fft.cpp:22` | FFT 核缩放 |
| `blocks`（引力） | `CELLS*2 = (306,192)` | `Fft.cpp:16` | 2× 填充 |
| `transSize` | `(306/2+1)*192 = 29,568` | `Fft.cpp:19` | r2c 输出尺寸 |
| `UI_WALLCOUNT` | 19 | `src/simulation/SimulationData.h:58` | 墙数量 |
| `drawing_budget` | 1,000,000 | `src/graphics/Renderer.cpp:255` | 星芒/闪光像素预算 |
| `DefaultFpsLimit` | `FpsLimitExplicit{60.f}` | `src/FpsLimit.h:33` | 默认 60 步/秒 |
| `DefaultDrawLimit` | `DrawLimitExplicit{60}` | `src/FpsLimit.h:34` | 默认 60 绘制/秒 |
| `FpsLimitExplicit::minSane/maxSane` | 3 / 1000 | `src/FpsLimit.h:10-11` | |
| `Decay` 持久显示 | 每帧 `RGB::Decay()` | `Renderer.cpp:30-35` | |
| `fire_alpha` 核 | `expf(-0.1f*(i*i+j*j))` 卷积 4×4 | `Renderer.cpp:1630-1639` | 火焰扩散核 |

## C. 算法伪代码 / 公式（≥3 段）

### C.1 空气场 `Air::update_air`（`src/simulation/Air.cpp:260-497`）

```
更新边界（每帧，四边 2 格）:
  pv[edge]  = edgePressure  + (pv[edge]  - edgePressure ) * 0.8
  vx/vy[edge]= edgeVel     + (v[edge]   - edgeVel      ) * 0.9

// (1) 墙邻速度清零
for 每格 (x,y): if bmap_blockair[y][x]: vx[y][x±1]=0; vy[y±1][x]=0

// (2) 散度 -> 压力（半时间步）
dp = vx[y][x-1] - vx[y][x+1] + vy[y-1][x] - vy[y+1][x]
pv[y][x] = Mix(edgePressure, pv[y][x], 0.9999) + dp * 0.3 * 0.5

// (3) 梯度 -> 速度（半时间步）
dx = pv[y][x-1] - pv[y][x+1];  dy = pv[y-1][x] - pv[y+1][x]
vx = Mix(edgeVelX, vx, 0.999) + dx * 0.4 * 0.5; if 墙相邻: vx=0
vy = Mix(edgeVelY, vy, 0.999) + dy * 0.4 * 0.5; if 墙相邻: vy=0

// (4) 3x3 高斯核（kernel[i+3j]=exp(-2(i^2+j^2)) 归一化；墙格用自身值代替）
dx,dy,dp = Σ kernel * (v or p)

// (5) 远距平流（advDistanceMult=0.7, AIR_VADV=0.3）
tx = x - dx*0.7; ty = y - dy*0.7
if |dx*0.7|>1 or |dy*0.7|>1 and (tx,ty) 在场内:
    沿主方向逐格回退，遇 bmap_blockair 截断；走满则使用 (tx,ty)
(i,j) = floor(tx,ty); 双线性权重 tx-i, ty-j
dx = dx*(1-0.3) + 0.3*Σ w * vx[i..i+1][j..j+1]

// (6) 涡量约束
w(x,y) = 0.5*((vy[y][x+1]-vy[y][x-1]) - (vx[y+1][x]-vx[y-1][x]))  // 墙邻置 0
dx += (coeff/5) * dwy/(hypot(dwx,dwy)+0.001) * w
dy += (coeff/5) * (-dwx)/(hypot(dwx,dwy)+0.001) * w

// (7) WL_FAN 注入、钳制 ±256、airMode 裁剪、写 ovx/ovy/opv，最后 memcpy 回 vx/vy/pv
```

### C.2 `UpdateParticles` 与 `TransitionPhase` 核心（`src/simulation/Simulation.cpp:2292-2862`）

```
for i in [start, min(end, parts.active)):
    t = parts[i].type; if !t: continue
    (x,y) = round(parts[i].x, parts[i].y)
    if 离屏(CELL 边距): kill_part(i); continue
    if 墙非法(根据 bmap 与 Properties) 且非 STKM/FIGH: kill_part(i); continue
    if WL_STASIS && emap<8: continue
    if WL_DETECT && emap<8: set_emap(cell)
    // 粒子对空气的反作用
    vx[cell] = vx[cell]*AirLoss + AirDrag*parts[i].vx
    vy[cell] = vy[cell]*AirLoss + AirDrag*parts[i].vy
    if HotAir: (GAS/NBLE: pv<3.5 时 pv += 4*HotAir*(3.5-pv); 其它: pv += 4*HotAir)
    n = GetNeighbourhood(i)       // 8 邻域 + 空格数 + nt + 重力(GetGravityField)
    parts[i].vx *= Loss; parts[i].vy *= Loss   // SPNG 可动例外
    parts[i].vx += Advection*vx[cell] + n.pGravX
    parts[i].vy += Advection*vy[cell] + n.pGravY
    if Diffusion: vx += Diffusion*(2*rng.uniform01()-1); vy 同
    if TransitionPhase(i, n): continue          // 相变发生则本帧不再 Update/移动
    if elements[t].Update && Update(this,i,x,y,n.surround_space,n.nt,parts,pmap): continue
    if legacy_enable: Element::legacyUpdate(...)
    if parts[i].type == PT_NONE: continue
    if parts[i].vx == 0 && parts[i].vy == 0: continue
    MovementPhase(i, n)
```

`TransitionPhase`（现代路径）：
```
if !legacy_enable:
    // 液体对流：按 GetGravityField(x,y,-2,-2) 找 1 格内异号位置，与同类型且更热的邻居交换 temp
    if !IsHeatInsulator(parts[i]) && rng.chance(HeatConduct*gel, 250):
        if aheat_enable && !NOAMBHEAT:
            dtemp = hv[cell]-T; hc = HeatCapacityOf(parts[i]); alpha = min(0.04, 0.4*hc)
            T += alpha*dtemp/hc; hv[cell] -= alpha*dtemp
        // 8 邻域热容加权平均
        c_heat = Σ T_k * C_k; hc_total = Σ C_k; pt = clamp(c_heat/hc_total)
        T_i = pt; 所有参与邻居 T_k = pt
        ctemph = pt - 2*pv   (若液体→气体或 LNTG/SLTW)
        ctempl = pt - 2*pv   (若气体→液体或 WTRV)
        if 高温转换阈值满足: 一般/ST 特例换类型（ICEI/LAVA/SNOW/RIME/SLTW/BRMT/CRMC…）
        elif 低温转换阈值满足: 同理（WTRV→RIME/DSTW, LAVA→ctype/STNE…）
        if 发生相变: part_change_type(...) （进入气体时 pv += 0.50; FIRE/PLSM/CFLM life=rng(120,169); LAVA ctype 映射 & life=rng(240,359)）
    else: 若 bmap_blockairh 未置 0x8: ++
// 电火花沿墙电导传播（PROP_CONDUCTS 且相邻粗格 emap==12）
// 爆炸: (Explosive & 2) && pv[cell] > 2.5 → FIRE(life 180..259, T=FIRE默认+Flammable/2, pv+=0.25*CFDS)
// 压力/引力相变: pv>HighPressure 或 pv<LowPressure && gravtot<=LowPressure/4 或 gravtot>HighPressure/4
```

### C.3 `MovementPhase` 的粉/液运动与 `PlanMove`（`src/simulation/Simulation.cpp:2139-2252, 3129-3344`）

```
PlanMove(i):
    mv = max(|vx|,|vy|)
    if mv < ISTP(=2) or isnan: fin = pos + v; clear = pos
    else:
        if mv > 1e4: 缩放 v
        dx,dy = v * ISTP / mv
        loop:
            mv -= ISTP; fin += (dx,dy)
            if EDGE_LOOP: fin 用 remainder_p 回绕到 [CELL, RES-CELL)
            if mv <= 0: fin = pos + v; clear = fin - (dx,dy); break
            eval = eval_move(t, fin)          // can_move 查表 + 墙判定
            if !eval or (can_move==3 && eval==1) or (PHOT && pmap) or WL_DESTROYALL or EHOLE 状态变化:
                clear = fin - (dx,dy); break
    return {fin, clear, v}

// 粉/液（Falldown > 0）：
if water_equal_test && Falldown==2 && rng.chance(1,200): if flood_water(x,y,i): return
if !do_move(fin): 
    if do_move(fin_x, clear_y): 速度 *= Collision
    elif do_move(clear_x, fin_y): 速度 *= Collision
    else:
        r = rng.between(0,1)*2-1
        // 对角滑移
        (dx,dy) = normalize_max(vx - vy*r, vy + vx*r)
        try do_move(clear + (dx,dy)); else try do_move(clear + (dy*r, -dx*r))
        // 垂直重力 + 液体：水平铺展 rt = (!stagnant || nt) ? 30 : 10 （GEL: tmp*0.2+5）
        for j in clear_x ± r .. ±rt:
            若 TYP(pmap[fin_y][j]) != t 或墙: 尝试 do_move(j, fin_yf) / (j, clear_yf)
            否则若遇到异类/非 STREAM 墙: break
        若水平成功(s==1): 沿重力方向 ny±r .. ±rt 尝试下落; 失败则 FLAG_STAGNANT
        // 非垂直重力：沿垂直重力方向走 rt 步，再沿重力方向走 rt 步
        速度 *= Collision
```

### C.4 FFT 牛顿引力（`src/simulation/gravity/Fft.cpp:16-22,102-134,166-176`）

```
blocks = (306, 192) = 2 * CELLS
transSize = (306/2 + 1) * 192 = 29,568
scaleFactor = -M_GRAV / (NCELL * 4)            // M_GRAV=0.673, NCELL=14,688
kernelX[p] = scaleFactor * d.X / |d|^3   (d = p - CELLS; d=0 时为 0)
kernelY[p] = scaleFactor * d.Y / |d|^3
// 预计算: kernelXT = r2c(kernelX), kernelYT = r2c(kernelY)
Work():
    massBig[CELLS + p] = (mask[p] != 0) ? mass[p] : 0     // 2x 填充，超出 CELLS 处保持 0
    massBigT = r2c(massBig)
    forceXBigT = massBigT * kernelXT; forceYBigT = massBigT * kernelYT   // 卷积定理
    forceXBig = c2r(forceXBigT); forceYBig = c2r(forceYBigT)
    forceX[p] = mask[p] ? forceXBig[p] : 0; forceY[p] 同
```

### C.5 热传导/温度公式汇总

- 粒子-空气交换（`Simulation.cpp:2452-2461`）：`α = min(0.04, 0.4·hc)`，`T_p += α·(hv − T_p)/hc`，`hv −= α·(hv − T_p)`，其中 `hc = HeatCapacityOf(part)`（PIPE/PPIP 为管 + 内容物之和，`SimulationData.cpp:356-362`）。
- 8 邻域等温化（`2494-2506`）：`T_eq = clamp( (Σ T_k·C_k) / (Σ C_k), MIN_TEMP, MAX_TEMP )`，粒子与所有参与邻居的 `temp` 均置为 `T_eq`。
- 压力修正：液体/`LNTG`/`SLTW` 的沸点 `ctemph = T_eq − 2.0f·pv[cell]`；气体/`WTRV` 的凝点 `ctempl = T_eq − 2.0f·pv[cell]`（`2508-2516`）。
- 点燃概率：`rng.chance(Flammable + 10·pv, 1000)`（`FIRE.cpp:304-305`）。
- 爆炸阈值：`(Explosive & 2) && pv[cell] > 2.5f`（`Simulation.cpp:2787`）。
- 辐射/导热：`HeatConduct` 作为 `chance(HeatConduct*gel, 250)` 的分子；`gel_scale = tmp*2.55f`（GEL，`2422-2425`）。

## D. 端到端调用链（输入/事件 → 状态变更 → 渲染/存档）

### D.1 鼠标左键落笔放置元素 → 撤销点 → 渲染 → 存档

```
SDL_MOUSEBUTTONDOWN (PowderToySDL.cpp:367-381)
  → engine.onMouseDown(mx,my,btn) → GameView::OnMouseDown (GameView.cpp:1153-1204)
      ├─ toolIndex 根据按键 (1173-1180)，c->SetLastTool(lastTool) (1182)
      ├─ c->HistorySnapshot() (1188)
      │     └─ GameController::HistorySnapshot (GameController.cpp:196-202)
      │           └─ Simulation::CreateSnapshot() (Editing.cpp:14-42) → GameModel::HistoryPush (GameModel.cpp:612-643)
      │                 └─ SnapshotDelta::FromSnapshots(prevSnapshot, newSnapshot) (SnapshotDelta.cpp:182-219)
      └─ drawMode==DrawPoints: c->DrawPoints(toolIndex, lastPoint, currentPoint, false) (1189-1197)
            └─ GameController::DrawPoints (GameController.cpp:399-418)
                  └─ Tool::Draw → ElementTool::Draw (tool/ElementTool.cpp:6-8)
                        └─ Simulation::CreateParts(-2, x, y, ToolID, brush, -1) (Editing.cpp:742-775)
                              └─ for off in brush: CreatePartFlags(-2, x+off.X, y+off.Y, c, flags) (Editing.cpp:358-406)
                                    └─ create_part(-2, x, y, TYP(c), ID(c)) (Simulation.cpp:1839-1974)
                                          ├─ p==-2 且已有粒子且有 CtypeDraw: CtypeDraw(this, ID(pmap), t, v) (1873-1881)
                                          ├─ IsWallBlocking / photons 冲突检查 (1882-1885)
                                          ├─ CreateAllowed 钩子 (1888-1892)
                                          ├─ parts.Alloc() (1909-1914)
                                          ├─ parts[i] = elements[t].DefaultProperties; type/x/y 写入 (1939-1942)
                                          ├─ pmap[y][x] = PMAP(i,t) 或 photons[y][x] (1945-1948)
                                          ├─ pretty_powder: dcolour 噪声 (1951-1963)
                                          ├─ Create 钩子 → ChangeType 钩子 → elementCount[t]++ (1966-1973)

下一帧:
  EngineProcess → engine.SimTick() (PowderToySDL.cpp:482)
    → GameController::Update() (GameController.cpp:917-950)
      → GameModel::UpdateUpTo(NPART) (GameModel.cpp:1696-1721)
        ├─ BeforeSim() (1723-1732) → sim->BeforeSim(true) (Simulation.cpp:3727-3912)
        │     ├─ air->update_air(); air->update_airh(); DispatchNewtonianGravity()
        │     ├─ currentTick++; RecalcFreeParticles() → 重建 pmap/photons，寿命衰减，Parts::Flatten()
        │     ├─ 派生 bmap_blockair*; CheckStacking(1/10); LOVE/LOLZ; WIRE; PPIP; SimulateGoL; wireless
        ├─ sim->UpdateParticles(0, NPART) (Simulation.cpp:2292-2409) // 新粒子经过七阶段
        └─ AfterSim() (1734-1739) → sim->AfterSim() (Simulation.cpp:3914-3926) + Lua AfterSimEvent

下一帧绘制:
  EngineProcess → engine.Draw() (PowderToySDL.cpp:487)
    → GameView::OnDraw() (GameView.cpp:2168-2197)
      ├─ threaded: WaitForRendererThread → DispatchRendererThread (2818-2829: *rendererThreadSim = *sim)
      │            → 渲染线程 RendererThread (2735-2753) → RenderSimulation(*rendererThreadSim,false) (2143-2158)
      ├─ 或非线程: PauseRendererThread → ren->ApplySettings → RenderSimulation(*sim, true)
      │     └─ Renderer::Clear() → RenderBackground() [draw_air()] → RenderSimulation() (Renderer.cpp:24-48)
      │           draw_grav → DrawWalls → render_parts → (PERS decay) → render_fire → draw_other → draw_grav_zones → DrawSigns → (WARP) render_gravlensing
      ├─ AfterSimDraw; rendererFrame = ren->GetVideo() / *rendererThreadResult
      └─ std::copy_n(rendererFrame->data(), WINDOW*RES.Y, g->Data()) (2197) → SDLSetScreen()

存档:
  GameController::Save/TakeSave → Simulation::Save(includePressure, rect) (Simulation.cpp:340-479)
    → GameSave::Serialise() (GameSave.cpp:263-278) → serialiseOPS() (2732-2777: 12B 头 + bzip2(BSON))
    → SaveFile::SetGameSave / 上传 Client API
```

### D.2 读档/粘贴链

```
GameFile / 粘贴: GameSave 构造 (Expand: 206-238 分派 OPS1/PSv) → Simulation::Load(save, includePressure, blockP) (Simulation.cpp:44-338)
  ├─ 已有粒子按区域收集/删除 (86-97,150)
  ├─ create_part(-3) → parts[i] = tempPart (163) → 特殊类型 STKM/STKM2/FIGH/SOAP 处理 (165-240)
  ├─ parts.active = NPART; RecalcFreeParticles(false) (246-251) → 重建 pmap
  ├─ 重建 SOAP 链接 (253-274)、signs (276-289)、bmap/场/引力图 (290-331)、ApproximateBlockAirMaps (334-337)
  └─ force_stacking_check=true, gravWallChanged=true, PPIP 修正
```

## E. 证据锚点索引（符号 + 路径:行号）

| # | 符号/内容 | 路径:行号 |
|---|---|---|
| 1 | `CELL / CELLS / RES / NPART` | `src/SimulationConfig.h:11-20` |
| 2 | `ISTP / CFDS / MAX_VELOCITY` | `src/SimulationConfig.h:32-34` |
| 3 | `AIR_TSTEPP/V, AIR_VADV, AIR_VLOSS/PLOSS` | `src/SimulationConfig.h:37-41` |
| 4 | `M_GRAV` | `src/SimulationConfig.h:8` |
| 5 | `SURF_RANGE/NORMAL_*/GLASS_IOR/DISP/REFRACT/R_TEMP` | `src/SimulationConfig.h:54-66` |
| 6 | `MAX_TEMP/MIN_TEMP/MAX_PRESSURE/TYPE_*/PROP_*` | `src/simulation/ElementDefs.h:5-33` |
| 7 | `FLAG_STAGNANT/SKIPMOVE/MOVABLE/PHOTDECO/OLDSTKM` | `src/simulation/ElementDefs.h:35-42` |
| 8 | `UPDATE_FUNC_ARGS/GRAPHICS_FUNC_ARGS/...` 宏 | `src/simulation/ElementDefs.h:47-63` |
| 9 | `PMAPBITS / ID / TYP / PMAP / PT_NUM` | `src/simulation/ElementDefs.h:66-85` |
| 10 | `struct Particle`（14 字段） | `src/simulation/Particle.h:5-22` |
| 11 | `Particle::GetProperties()` 反射表 | `src/simulation/Particle.cpp:5-24` |
| 12 | `Particle::GetPropertyAliases()`（`pavg0→tmp3`, `pavg1→tmp4`, `dcolor→dcolour`） | `src/simulation/Particle.cpp:26-34` |
| 13 | `Particle::PossiblyCarriesType()` | `src/simulation/Particle.cpp:36-62` |
| 14 | `class Element` 字段与钩子 | `src/simulation/Element.h:15-85` |
| 15 | `Element::Element()` 默认值 | `src/simulation/Element.cpp:4-55` |
| 16 | `Element::GetProperties()` | `src/simulation/Element.cpp:57-109` |
| 17 | `Element::legacyUpdate` | `src/simulation/Element.cpp:111-228` |
| 18 | `Element::defaultGraphics` | `src/simulation/Element.cpp:230-252` |
| 19 | `IPL/IPH/ITL/ITH/NT/ST` | `src/simulation/TransitionConstants.h:4-13` |
| 20 | `struct wall_type` | `src/simulation/WallType.h:8-17` |
| 21 | `struct Parts`（data/active/pfree/Alloc/Free/Flatten 声明） | `src/simulation/Simulation.h:38-84` |
| 22 | `struct RenderableSimulation`（vx/vy/pv/hv、bmap/emap、parts、pmap、photons、gravIn/gravOut、signs、player/fighters） | `src/simulation/Simulation.h:86-116` |
| 23 | `class Simulation` 私有状态（`portalp`、`wireless`、`gol`、`grav`、`air`） | `src/simulation/Simulation.h:118-176` |
| 24 | `struct SimulationImpl` / `Neighbourhood` | `src/simulation/Simulation.cpp:26-42` |
| 25 | `Simulation::Load` | `src/simulation/Simulation.cpp:44-338` |
| 26 | `Simulation::Save` | `src/simulation/Simulation.cpp:340-479` |
| 27 | `Simulation::SaveSimOptions` | `src/simulation/Simulation.cpp:481-498` |
| 28 | `Simulation::getCoordStackSingleton`（`thread_local`，注释 "Future-proofing … multithreaded"） | `src/simulation/Simulation.cpp:512-517` |
| 29 | `Simulation::flood_prop`（`malloc(XRES*YRES)` 位图） | `src/simulation/Simulation.cpp:519-583` |
| 30 | `Simulation::FloodINST` | `src/simulation/Simulation.cpp:585-690` |
| 31 | `Simulation::flood_water`（`new char[XRES*YRES]`） | `src/simulation/Simulation.cpp:692-762,700-702` |
| 32 | `Simulation::SetEdgeMode` | `src/simulation/Simulation.cpp:764-798` |
| 33 | `Simulation::CreateLine` | `src/simulation/Simulation.cpp:802-853` |
| 34 | `is_wire / is_wire_off` | `src/simulation/Simulation.cpp:855-863` |
| 35 | `Simulation::get_wavelength_bin`（30 位波长） | `src/simulation/Simulation.cpp:885-925` |
| 36 | `Simulation::set_emap` | `src/simulation/Simulation.cpp:927-982` |
| 37 | `Simulation::IsWallBlocking` | `src/simulation/Simulation.cpp:1073-1096` |
| 38 | `Simulation::eval_move`（0/1/2/3 语义） | `src/simulation/Simulation.cpp:1104-1188` |
| 39 | `Simulation::try_move`（碰撞反应、VOID/BHOL/WHOL/DEUT/VIBR、交换） | `src/simulation/Simulation.cpp:1190-1500` |
| 40 | `Simulation::do_move / move` | `src/simulation/Simulation.cpp:1503-1563` |
| 41 | `direction_to_map`（TODO 注释） | `src/simulation/Simulation.cpp:1581-1607` |
| 42 | `Simulation::get_normal / get_normal_interp` | `src/simulation/Simulation.cpp:1671-1746` |
| 43 | `Simulation::kill_part` | `src/simulation/Simulation.cpp:1751-1783` |
| 44 | `Parts::Free` | `src/simulation/Simulation.cpp:1785-1790` |
| 45 | `Simulation::part_change_type` | `src/simulation/Simulation.cpp:1794-1835` |
| 46 | `Simulation::create_part` | `src/simulation/Simulation.cpp:1839-1974` |
| 47 | `Parts::Alloc` | `src/simulation/Simulation.cpp:1995-2010` |
| 48 | `Simulation::create_gain_photon / create_cherenkov_photon` | `src/simulation/Simulation.cpp:2012-2083` |
| 49 | `Simulation::GetGravityField` | `src/simulation/Simulation.cpp:2085-2122` |
| 50 | `Simulation::PlanMove` | `src/simulation/Simulation.cpp:2139-2252` |
| 51 | `Simulation::Factory` | `src/simulation/Simulation.cpp:2257-2260` |
| 52 | `SimulationImpl::GetNeighbourhood` | `src/simulation/Simulation.cpp:2262-2290` |
| 53 | `SimulationImpl::UpdateParticles` | `src/simulation/Simulation.cpp:2292-2409` |
| 54 | `SimulationImpl::TransitionPhase` | `src/simulation/Simulation.cpp:2411-2862` |
| 55 | 热传导概率门 `rng.chance(HeatConduct*gel,250)` | `src/simulation/Simulation.cpp:2449` |
| 56 | 粒子-空气热交换 `alpha = min(0.04, 0.4*hc)` | `src/simulation/Simulation.cpp:2452-2461` |
| 57 | 8 邻域等温化（全部赋 `pt`） | `src/simulation/Simulation.cpp:2494-2506` |
| 58 | 压力修正沸点/凝点 `-2.0f*pv` | `src/simulation/Simulation.cpp:2508-2516` |
| 59 | 电火花墙传导（emap==12） | `src/simulation/Simulation.cpp:2752-2784` |
| 60 | `(Explosive&2) && pv>2.5` 爆炸 | `src/simulation/Simulation.cpp:2787-2794` |
| 61 | 高/低压/高引力转换 | `src/simulation/Simulation.cpp:2800-2859` |
| 62 | `SimulationImpl::MovementPhase` | `src/simulation/Simulation.cpp:2864-3345` |
| 63 | 液体铺展 `rt = (!stagnant || nt) ? 30 : 10` | `src/simulation/Simulation.cpp:3186-3235` |
| 64 | `Simulation::RecalcFreeParticles` | `src/simulation/Simulation.cpp:3347-3421` |
| 65 | `Parts::Flatten` | `src/simulation/Simulation.cpp:3423-3441` |
| 66 | `Simulation::SimulateGoL` | `src/simulation/Simulation.cpp:3443-3618` |
| 67 | GoL 5 槽上限注释 | `src/simulation/Simulation.cpp:3507-3513` |
| 68 | `Simulation::CheckStacking` | `src/simulation/Simulation.cpp:3620-3682` |
| 69 | `Simulation::UpdateGravityMask` | `src/simulation/Simulation.cpp:3684-3724` |
| 70 | `Simulation::BeforeSim` | `src/simulation/Simulation.cpp:3727-3912` |
| 71 | `Simulation::AfterSim`（EMP，"pitiful attempt" 注释） | `src/simulation/Simulation.cpp:3914-3926` |
| 72 | `DispatchNewtonianGravity / ResetNewtonianGravity / EnableNewtonianGravity` | `src/simulation/Simulation.cpp:3946-3985` |
| 73 | `CHANNELS` 定义 | `src/simulation/Simulation.h:24` |
| 74 | `Air::make_kernel` | `src/simulation/Air.cpp:8-27` |
| 75 | `Air::vorticity` / `vorticityBmap` | `src/simulation/Air.cpp:30-62` |
| 76 | `advDistanceMult = 0.7f` | `src/simulation/Air.cpp:77` |
| 77 | `Air::update_airh`（环境热/对流） | `src/simulation/Air.cpp:79-253` |
| 78 | `Air::update_air`（五段式） | `src/simulation/Air.cpp:260-497` |
| 79 | `Air::Invert` | `src/simulation/Air.cpp:499-513` |
| 80 | `Air::ApproximateBlockAirMaps` | `src/simulation/Air.cpp:516-551` |
| 81 | `Air::Air` 构造默认值 | `src/simulation/Air.cpp:553-575` |
| 82 | `SimulationData::builtinGol` 24 条规则与位布局注释 | `src/simulation/SimulationData.cpp:13-48` |
| 83 | `LoadWalls` 19 种墙 | `src/simulation/SimulationData.cpp:50-74` |
| 84 | `LoadMenus` 16 分区 | `src/simulation/SimulationData.cpp:76-97` |
| 85 | `SimulationData::init_can_move` | `src/simulation/SimulationData.cpp:99-247` |
| 86 | `SimulationData::SimulationData` | `src/simulation/SimulationData.cpp:343-349` |
| 87 | `IsHeatInsulator / HeatCapacityOf / DestructibilityScore` | `src/simulation/SimulationData.cpp:351-396` |
| 88 | `UI_WALLCOUNT / WL_* / O_WL_*` | `src/simulation/SimulationData.h:18-58` |
| 89 | `class SimulationData`（elements/graphicscache/can_move/elementGraphicsMx） | `src/simulation/SimulationData.h:127-175` |
| 90 | `GravityImpl::Work` | `src/simulation/gravity/Fft.cpp:102-134` |
| 91 | `GravityImpl::Init`（FFTW plan、核、worker thread） | `src/simulation/gravity/Fft.cpp:136-210` |
| 92 | `Gravity::Exchange`（lazy init TODO、memcmp、swap、dispatch） | `src/simulation/gravity/Fft.cpp:209-238` |
| 93 | `GravityInput / GravityOutput` | `src/simulation/gravity/GravityData.h:9-30` |
| 94 | `Snapshot` 字段 | `src/simulation/Snapshot.h:13-50` |
| 95 | `Snapshot::Hash`（FNV-1a） | `src/simulation/Snapshot.cpp:3-45` |
| 96 | `SnapshotDelta` 设计注释 | `src/simulation/SnapshotDelta.cpp:5-69` |
| 97 | `ParticleUint32Count` 及 static_assert | `src/simulation/SnapshotDelta.cpp:71-75` |
| 98 | `SnapshotDelta::FromSnapshots / Forward / Restore` | `src/simulation/SnapshotDelta.cpp:182-293` |
| 99 | `Simulation::CreateSnapshot` / `Restore` | `src/simulation/Editing.cpp:14-42,44-86` |
| 100 | `Simulation::GetSample` | `src/simulation/Editing.cpp:122-160` |
| 101 | `CreateWalls / CreateWallLine / FloodWalls` | `src/simulation/Editing.cpp:171-356` |
| 102 | `CreatePartFlags`（REPLACE_MODE/SPECIFIC_DELETE） | `src/simulation/Editing.cpp:358-406` |
| 103 | `ApplyDecoration`（DECO_DRAW…SMUDGE） | `src/simulation/Editing.cpp:408-577` |
| 104 | `CreateParts / CreateParts(rx,ry) / FloodParts` | `src/simulation/Editing.cpp:742-809,881-1013` |
| 105 | 历史快照 TODO（牛顿引力状态未入历史） | `src/simulation/Editing.cpp:76-78` |
| 106 | `GameModel::HistoryPush/HistoryRestore/HistoryForward` | `src/gui/game/GameModel.cpp:569-643` |
| 107 | `GameModel::UpdateUpTo / BeforeSim / AfterSim` | `src/gui/game/GameModel.cpp:1696-1739` |
| 108 | `GameModel::SetPaused` / `FrameStep` | `src/gui/game/GameModel.cpp:1121-1131,1222-1225` |
| 109 | `GameController::Update`（`UpdateUpTo(NPART)` 调用） | `src/gui/game/GameController.cpp:917-950` |
| 110 | `GameController::HistoryRestore/HistorySnapshot/HistoryForward` | `src/gui/game/GameController.cpp:174-222` |
| 111 | `GameController::DrawPoints` 等工具分派 | `src/gui/game/GameController.cpp:363-418` |
| 112 | `GameController::ThreadedRenderingAllowed` | `src/gui/game/GameController.cpp:1790-1793` |
| 113 | `GameView::OnMouseDown`（`HistorySnapshot` 在 1188 行） | `src/gui/game/GameView.cpp:1153-1204` |
| 114 | `GameView::RenderSimulation`（`elementGraphicsMx` 加锁） | `src/gui/game/GameView.cpp:2143-2158` |
| 115 | `GameView::OnDraw`（线程化渲染开关） | `src/gui/game/GameView.cpp:2168-2197` |
| 116 | `GameView::RendererThread / StartRendererThread / DispatchRendererThread` | `src/gui/game/GameView.cpp:2735-2837` |
| 117 | `ElementTool::Draw/DrawLine/DrawRect/DrawFill` | `src/gui/game/tool/ElementTool.cpp:6-17` |
| 118 | `Renderer::RenderBackground`（仅 `draw_air()`） | `src/graphics/Renderer.cpp:19-22` |
| 119 | `Renderer::RenderSimulation` 顺序 | `src/graphics/Renderer.cpp:24-48` |
| 120 | `Renderer::ApproximateAccumulation` | `src/graphics/Renderer.cpp:50-58` |
| 121 | `Renderer::render_gravlensing` | `src/graphics/Renderer.cpp:60-80` |
| 122 | `Renderer::render_parts`（pixel_mode 流程、stickmen 延迟） | `src/graphics/Renderer.cpp:242-970` |
| 123 | `graphicscache` 读写与 `useLuaCallbacks` | `src/graphics/Renderer.cpp:330-362` |
| 124 | `pixel_mode` 与 `renderMode` 降级/裁剪 | `src/graphics/Renderer.cpp:372-383` |
| 125 | 颜色模式（HEAT/LIFE/BASC/DEST/GRAD） | `src/graphics/Renderer.cpp:386-463` |
| 126 | `PMODE_FLAT/BLEND/ADD/BLOB/GLOW/BLUR/SPARK/FLARE/LFLARE` 绘制 | `src/graphics/Renderer.cpp:736-864` |
| 127 | `draw_air` 各显示模式 | `src/graphics/Renderer.cpp:1051-1133` |
| 128 | `Renderer::DrawWalls` | `src/graphics/Renderer.cpp:1135-1388` |
| 129 | `Renderer::render_fire`（3×3 扩散 + 衰减） | `src/graphics/Renderer.cpp:1390-1428` |
| 130 | `renderModePresets` | `src/graphics/Renderer.cpp:1439-1526` |
| 131 | `prepare_alpha`（TODO: implement size） | `src/graphics/Renderer.cpp:1623-1641` |
| 132 | `Renderer::PopulateTables`（heatTable 等） | `src/graphics/Renderer.cpp:1650-1700` |
| 133 | `ElementGraphics.h` `PMODE_*`/`COLOUR_*`/`DISPLAY_*` | `src/graphics/ElementGraphics.h:4-58` |
| 134 | `GameSave::Expand`（魔数分派） | `src/client/GameSave.cpp:206-238` |
| 135 | `GameSave::readOPS` 头字段与 BSON 读取 | `src/client/GameSave.cpp:466-606` |
| 136 | 解压 200MB 上限 | `src/client/GameSave.cpp:585-587` |
| 137 | `GameSave::readPSv` | `src/client/GameSave.cpp:1345-1372` |
| 138 | `serialiseOPS`（OPS1 头 + bzip2） | `src/client/GameSave.cpp:2732-2777` |
| 139 | `rngState` 写出 | `src/client/GameSave.cpp:2693-2695` |
| 140 | `GameSave` 字段（`GameSave.h:55-149`） | `src/client/GameSave.h:55-149` |
| 141 | `Element_FIRE_update` | `src/simulation/elements/FIRE.cpp:56-324` |
| 142 | FIRE 点燃概率 `rng.chance(Flammable + pv*10, 1000)` | `src/simulation/elements/FIRE.cpp:304-317` |
| 143 | FIRE `graphics` 返回 0（不缓存） | `src/simulation/elements/FIRE.cpp:405-421` |
| 144 | FIRE `create`（life 120..169） | `src/simulation/elements/FIRE.cpp:423-426` |
| 145 | `Element_WATR` 属性与 `update`（SALT/ROCK/FIRE 等反应） | `src/simulation/elements/WATR.cpp:5-47,49-101` |
| 146 | `Element_SPRK` 属性与 `update`（调用 `Element_FIRE_update`、按 ctype 分派） | `src/simulation/elements/SPRK.cpp:10-54,56-150` |
| 147 | `Element_STKM` 属性与钩子 | `src/simulation/elements/STKM.cpp:10-60` |
| 148 | STKM 步态参数 `paramsBest/paramsFast/paramsSlow` | `src/simulation/elements/STKM.cpp:64-69` |
| 149 | `verletStep` | `src/simulation/elements/STKM.cpp:112-117` |
| 150 | `simJoint / simAngle / collide` | `src/simulation/elements/STKM.cpp:143-199,209-323` |
| 151 | `Element_STKM_interact` | `src/simulation/elements/STKM.cpp:413-525` |
| 152 | `Element_STKM_movement` | `src/simulation/elements/STKM.cpp:527-1262` |
| 153 | `Element_STKM_run_stickman` | `src/simulation/elements/STKM.cpp:1266-1430` |
| 154 | `FIGH::update`（目标选择/危险判定/`cutoff` 公式/`frustration`） | `src/simulation/elements/FIGH.cpp:62-200` |
| 155 | `cutoff` "completely bogus formula" 注释 | `src/simulation/elements/FIGH.cpp:129-130` |
| 156 | PLNT 树生长字段注释 | `src/simulation/elements/PLNT.cpp:43-47` |
| 157 | SEED 字段注释 | `src/simulation/elements/SEED.cpp:49-53` |
| 158 | `LuaElements` 元素表读取/写入与钩子替换 | `src/lua/LuaElements.cpp:403-470` |
| 159 | `LuaTools` 自定义工具回调表 | `src/lua/LuaTools.cpp:304-311` |
| 160 | `Task::Start` detached thread | `src/tasks/Task.cpp:5-18` |
| 161 | `X86KillDenormals`（FTZ/DAZ） | `src/X86KillDenormals.cpp:5-9` |
| 162 | `RNG::next`（xoroshiro128+）与 `chance`/`seed` | `src/common/tpt-rand.cpp:10-24,44-49,63-67` |
| 163 | `FrameSchedule::Arm` | `src/FrameSchedule.h:23-36` |
| 164 | `FpsLimit` 变体与默认值 | `src/FpsLimit.h:4-34` |
| 165 | `EngineProcess` 主循环（`SimTick()` 482、`Draw()` 487） | `src/PowderToySDL.cpp:423-504` |
| 166 | `SDL_MOUSEBUTTONDOWN` 分派 | `src/PowderToySDL.cpp:367-381` |
| 167 | `Main` 中 `X86KillDenormals()` 与单例创建 | `src/PowderToy.cpp:530-539` |
| 168 | `FrameTime::Span` 计时（`BeforeSim/AfterSim/UpdateUpTo`） | `src/simulation/FrameTime.h:43-60`、`FrameTime.cpp:7-60` |
| 169 | 注释 "particle order dependent" | `src/simulation/Simulation.cpp:1280-1281` |
| 170 | `Fft.cpp` 注释 "used to be a membwand… not worth it" | `src/simulation/gravity/Fft.cpp:107-111` |
| 171 | `Fft.cpp` 注释 "lazy init … TODO: hide the wait somehow" | `src/simulation/gravity/Fft.cpp:213-218` |
| 172 | 元素列表 `simulation_elem_names` 与 ID 生成 | `src/simulation/elements/meson.build:1-210`、`src/meson.build:208-219` |

> 自查说明：以上锚点在第 0–15 章的写作过程中均以 `Read`/`grep -n` 逐条对照过本地源码；名称（符号）为最终定位依据。

## F. 术语 / 枚举速查

### F.1 枚举

| 枚举 | 值 | 位置 |
|---|---|---|
| `EdgeMode` | `EDGE_VOID=0, EDGE_SOLID=1, EDGE_LOOP=2` | `src/simulation/SimulationSettings.h:3-9` |
| `AirMode` | `AIR_ON=0, AIR_PRESSUREOFF=1, AIR_VELOCITYOFF=2, AIR_OFF=3, AIR_NOUPDATE=4` | `:11-19` |
| `ConvectionMode` | `AIRC_NONE=0, AIRC_LEGACY=1, AIRC_BOUSSINESQ=2` | `:21-27` |
| `GravityMode` | `GRAV_VERTICAL=0, GRAV_OFF=1, GRAV_RADIAL=2, GRAV_CUSTOM=3` | `:29-36` |
| `DecoSpace` | `DECOSPACE_SRGB=0, DECOSPACE_LINEAR=1, DECOSPACE_GAMMA22=2, DECOSPACE_GAMMA18=3` | `:38-45` |
| `TempScale` | `TEMPSCALE_KELVIN=0, TEMPSCALE_CELSIUS=1, TEMPSCALE_FAHRENHEIT=2` | `:47-54` |
| `FpsLimit` 变体 | `FpsLimitNone`、`FpsLimitExplicit{value}`、`FpsLimitFollowDraw` | `src/FpsLimit.h:4-18` |
| `DrawLimit` 变体 | `DrawLimitDisplay`、`DrawLimitExplicit{value}` | `:20-31` |
| `MenuSection`（`SC_*`） | `SC_WALL=0, SC_ELEC=1, SC_POWERED=2, SC_SENSOR=3, SC_FORCE=4, SC_EXPLOSIVE=5, SC_GAS=6, SC_LIQUID=7, SC_POWDERS=8, SC_SOLIDS=9, SC_NUCLEAR=10, SC_SPECIAL=11, SC_LIFE=12, SC_TOOL=13, SC_FAVORITES=14, SC_DECO=15` | `src/simulation/MenuSection.h:12-27` |
| 墙 ID（`WL_*`） | `WL_ERASE=0, WL_WALLELEC=1, WL_EWALL=2, WL_DETECT=3, WL_STREAM=4, WL_FAN=5, WL_ALLOWLIQUID=6, WL_DESTROYALL=7, WL_WALL=8, WL_ALLOWAIR=9, WL_ALLOWPOWDER=10, WL_ALLOWALLELEC=11, WL_EHOLE=12, WL_ALLOWGAS=13, WL_GRAV=14, WL_ALLOWENERGY=15, WL_BLOCKAIR=16, WL_ERASEALL=17, WL_STASIS=18, WL_FLOODHELPER=255` | `src/simulation/SimulationData.h:37-56` |
| 墙操作码（`O_WL_*`） | `O_WL_WALLELEC=122 … O_WL_ALLOWENERGY=145`（见 `SimulationData.h:18-35`） | `:18-35` |
| Deco 模式 | `DECO_DRAW=0, DECO_CLEAR=1, DECO_ADD=2, DECO_SUBTRACT=3, DECO_MULTIPLY=4, DECO_DIVIDE=5, DECO_SMUDGE=6` | `SimulationData.h:63-69` |
| replace/delete 标志 | `REPLACE_MODE=0x1, SPECIFIC_DELETE=0x2` | `SimulationData.h:124-125` |
| `PMODE_*` | `FLAT=0x1, BLOB=0x2, BLUR=0x4, GLOW=0x8, SPARK=0x10, FLARE=0x20, LFLARE=0x40, ADD=0x80, BLEND=0x100, PSPEC_STICKMAN=0x200` | `ElementGraphics.h:4-15` |
| `OPTIONS`/`FIREMODE`/`EFFECT` | `NO_DECO=0x1000, DECO_FIRE=0x2000; FIRE_ADD=0x10000, FIRE_BLEND=0x20000, FIRE_SPARK=0x40000; EFFECT_GRAVIN=0x01000000, EFFECT_GRAVOUT=0x02000000, EFFECT_LINES=0x04000000, EFFECT_DBGLINES=0x08000000` | `ElementGraphics.h:17-30` |
| 渲染模式预设位 | `RENDER_EFFE/FIRE/SPRK/GLOW/BLUR/BLOB/BASC/NONE` | `ElementGraphics.h:32-39` |
| 颜色/显示模式位 | `COLOUR_HEAT=1, LIFE=2, GRAD=4, BASC=8, DEST=0x10; DISPLAY_AIRC=1, AIRP=2, AIRV=4, AIRH=8, WARP=0x10, PERS=0x20, EFFE=0x40, AIRW=0x80` | `ElementGraphics.h:41-58` |
| `StructProperty::PropertyType` | `TransitionType, ParticleType, Colour, Integer, UInteger, Float, BString, String, UChar, Removed` | `StructProperty.h:14-26` |

### F.2 术语

- **粗格（cell）/像素网格（pixel grid）**：`CELL=4` 的 153×96 场格 vs 612×384 粒子格；`pmap/photons` 是像素级，`vx/vy/pv/hv/bmap/emap` 是粗格级。
- **pmap / photons**：普通粒子的位置图 / 能量粒子（`TYPE_ENERGY`）的独立位置图，存 `(id<<9)|type`。
- **Falldown**：0=气体/固体（反弹），1=粉末，2=液体（滑移/铺展）。
- **Transition**：温度/压力阈值触发的通用类型转换；`ST=PT_NUM` 表示需要元素特例代码。
- **Legacy**：`legacy_enable` 下的旧规则路径（旧热传导、旧反应表、旧 STKM 约束）。
- **Snapshot / SnapshotDelta**：内存全量快照 / 相邻快照双向差分，用于撤销重做与 Lua `Hash()`。
- **OPS1 / PSv(fuC)**：新一代（OPS1 头 + bzip2(BSON)）与旧一代存档格式。
- **renderMode / displayMode / colorMode / decorationLevel**：渲染器的正交开关集合（`RendererSettings.h`）。
- **graphicscache**：按元素 ID 缓存 `Graphics` 回调的静态输出（`pixel_mode` 与颜色）。
- **elementCount**：按元素统计的粒子数量，增量维护 + 每 180 帧重数，用于跳过空系统。
- **CGOL / GSPEED**：GoL 分频计数器 / 每代帧数。
- **Newtonian gravity / FFT gravity**：由 `NGRV/PGRV` 工具写入 `gravIn.mass`，经 FFT 求 `gravOut.forceX/Y` 的粗格引力场。
- **coarse block / blockMap**：存档中 `blockSize` 以 `CELL` 为单位（粗格），`partR` 是像素坐标（`Simulation::Save` 的 `partR.TopLeft()/CELL`，`Simulation.cpp:342`）。

## G. 未验证项 / 静态估算清单

| 项目 | 状态 | 说明 |
|---|---|---|
| 性能实测（帧时间、各阶段耗时、渲染线程收益、FFT 初始化耗时） | 未测 | 仅代码有 `FrameTime` 插桩；无基准数据；所有字节/耗时均为静态估算 |
| `portalp`/`gol` 常驻内存对总内存的影响 | 静态估算 | 按 `sizeof(Particle)=56`、`unsigned int=4` 计算；实际对齐/编译器差异可能导致出入 |
| `fighters[100]` 与 `playerst` 的精确大小 | 未精确计算 | 约 30 KB 的 `[推断]` |
| `Simulation::clear_sim` 尾部（约 1058-1072 行） | 未逐行读 | 影响很小，已在 REPORT 14 标明 |
| `GameSave.cpp` 的 `partsPos` 解码、`readPSv` 全文 | 未逐行读 | 只确认了头、magic、字段名与 200MB 上限；旧格式（≤97）细节未核 |
| `LuaSimulation.cpp` 各方法的完整语义 | 仅读函数清单与部分实现 | 未逐行核对每个 `sim:` 方法 |
| `PIPE.cpp`、约 180 个其余元素文件、`src/gui/` 非 `game/` 目录、`src/client/http/*` | 未读/抽读 | 见 `READING_LOG.md` 的“未读文件与原因” |
| `Engine::SimTick()` 到 `GameController::Update()` 的调用跳 | 未逐行读 | 位于 `src/gui/interface/`，但 `Update` 内容与顺序已确认 |
| 跨平台浮点严格确定性（不同 `sin/exp/hypot` 实现） | 推断 | `ensureDeterminism` 只是写出压力/环境热与 RNG 状态，未做浮点平台归一 |
| `flood_water` 在高水量场景的帧率影响 | 推断 | 依据每调用堆分配 + 扫描的代码结构；默认开关关闭 |
| `ApplyDecoration` 的 `DECO_SMUDGE` 颜色空间细节 | 已读主流程、未做数值验证 | `Editing.cpp:483-546` 有 sRGB/Linear/Gamma2.2/Gamma1.8 分支 |

## H. 逐子系统阅读要点与易错点（中文补记）

### H.1 模拟主循环的“隐藏顺序契约”

通读 `Simulation.cpp` 后，最容易被忽略的不是哪条公式，而是各阶段之间靠顺序建立的契约。第一，空气与环境热必须在粒子之前更新，因为粒子更新时会立刻把 `vx/vy` 读进自身速度，并把 `HotAir` 写回 `pv`；如果顺序反过来，粒子对风的贡献要等到下一帧才能进入气压方程，爆炸冲击波会“慢半拍”。第二，`RecalcFreeParticles` 做三张全图 `memset` 后按 `parts.active` 重写 `pmap/pmap_count/photons`，并在这一个循环里同时做寿命衰减、元素重数、叠堆计数；因此任何在 `BeforeSim` 之前直接改 `parts` 而不改 `pmap` 的代码都会在下一帧被自动纠正，这是很多元素代码敢于只写 `parts[i].type = ...` 的底气，但也意味着“同一帧内必须同步维护 pmap”在 `UpdateParticles` 里仍然成立（例如 `part_change_type` 与 `move` 都会更新位置图）。第三，`emap` 的递减、`bmap_blockair` 的重建放在 `RecalcFreeParticles` 之后，保证空气方程读到的是本帧一致的新阻挡图。第四，元素计数门控（WIRE、GoL、LOVE/LOLZ、无线）排在粒子循环之前，意味着它们操作的是上一帧结束时的 `pmap`——对 WIRE 这类“每帧复制一次 tmp=ctype”的逻辑足够，对需要本帧新粒子的系统则会导致一帧延迟。理解这四条顺序契约，比记住任何一个常量都重要。

### H.2 为什么 `TransitionPhase` 如此庞大却仍然值得读

`TransitionPhase`（`Simulation.cpp:2411-2862`）承担了“温度/压力驱动的世界规则”的几乎所有通用部分。它的结构其实是三段：第一段是液体对流与热传导（含粒子-空气热交换、8 邻域热容加权平均）；第二段是温度相变的通用表与少数 `ST` 特例；第三段是电火花墙传导、通用爆炸与压力/引力相变。真正体现设计意图的是“先求平衡温度，再用平衡温度去比较阈值，然后把同一平衡温度写回所有邻居”的做法：它让一次热接触在概率命中时立即完成局部均衡，而不是像真实扩散那样逐帧累积；好处是热现象收敛快、视觉明显，代价是能量不严格守恒、结果与遍历顺序有关。另一个细节是相变后写 `ctype` 保存“原来是什么”，使冰、岩浆等可以按原物质还原；这实际上是“物质历史”最轻量的表达。读这段代码时建议对照 `Element.cpp` 的三阈值默认表与 `TransitionConstants.h` 的哨兵，否则很容易被 `IPL/IPH/ITL/ITH/NT/ST` 绕晕。

### H.3 移动系统的“最后安全点”思想

`PlanMove` 返回的不只是终点 `fin_x/fin_y`，还有最后确认可通过的 `clear_x/clear_y` 及对应浮点坐标。这个设计让后续的滑移、液体铺展与碰撞反弹都有了可靠起点：当终点被阻挡时，先尝试只保留水平或垂直分量到达最后安全位置，再尝试沿对角方向滑移，最后才对液体做横向扫描铺展。整个过程没有任何浮点库的三角函数或开方（除速度归一化外），全部是加法、比较和查表，因而在 23 万格规模下依然可控。读 `MovementPhase` 时还要特别注意 `FLAG_STAGNANT`：它既是“上一帧被阻挡”的标记，也是液体横向搜索半径从 30 缩到 10 的依据，还是液体“静止”与“流动”的分界；新加移动逻辑若忘记同步这个标志，容易出现液体抖动或卡死。

### H.4 渲染器与模拟器的边界

`Renderer` 不拥有任何模拟数据，它的所有输入来自 `const RenderableSimulation *sim` 与 `RendererSettings`；它唯一会写的共享状态是 `SimulationData::graphicscache` 与 `Renderer` 自身的 `fire_r/g/b` 累积图。理解这一点就能理解渲染线程为什么可以用一份切片拷贝工作，也能理解为什么 Lua 图形回调会让线程化渲染自动关闭：Lua 需要在主线程上执行，渲染器在渲染线程调用 `elements[t].Graphics` 回调会与 Lua 状态机冲突。另外，`render_parts` 的 `pixel_mode` 位在设计上是“元素告诉渲染器想要哪些效果”，渲染器再根据当前 `renderMode` 做降级（例如用户关闭了 glow 模式时 `PMODE_GLOW` 退化为 `PMODE_BLEND`），这种“能力协商”式的位掩码比在元素里写死多套绘制代码更灵活，值得在自研渲染层借鉴。

### H.5 存档与撤销的边界差异

`Snapshot` 与 `GameSave` 的字段对照（见 A.6）揭示了一个重要边界：内存撤销关心“精确恢复上一帧的模拟状态”，所以必须覆盖 `portalp/wireless/gol/players/fighters/RngState/FrameCount` 等运行态；而持久存档关心“跨版本、可分享、体积小”，因此只保存必要的世界内容与设置，把 FIGH 等角色交给粒子本身携带，且多出一层元素 ID 映射与缺失元素处理。两个路径都没有把“编辑器/显示/工具状态”塞进模拟状态，这减少了耦合；缺点是模拟相关的全局开关（如牛顿引力启用态）在快照里缺失，导致撤销后需要人工调用 `ResetNewtonianGravity` 等补救。自研系统时建议显式定义 `SimSettings` 结构并同时纳入快照与存档，避免这类不对称。

### H.6 Lua 扩展与线程安全的接缝

Lua 通过 `sim->element(id, table)` 可以改写任何元素属性并替换 `Update/Graphics/Create`，这是 TPT 模组生态的核心能力。阅读相关代码可以确认三条纪律：其一，改元素定义时必须持有 `elementGraphicsMx` 的独占锁，因为渲染线程可能正在读同一张表；其二，存在 `HaveSimGraphicsEventHandlers()` 时渲染线程被禁用，说明作者宁愿牺牲并发也不冒 Lua 状态机跨线程的风险；其三，元素表反射使用 `offsetof`，写回时只覆盖提供的字段，未提供的保持原值。对自研 WorldBox-like 的启示是：把脚本接口做成“字段名 → 类型 → 偏移”的反射表，并用一把读写锁保护“脚本可改、渲染会读”的定义表，是最小且稳妥的并发契约。
### H.7 性能估算的方法与口径说明

本报告涉及的所有内存与带宽数字都按“类型大小 × 元素个数”静态推算，没有运行程序或读取进程内存，因此只能作为量级参考。计算口径如下：`Particle` 的 14 个字段全部是 4 字节，合计 56 字节；`NPART = 612 × 384 = 235,008`，所以粒子数组约 12.55 MiB；`pmap`、`photons`、`pmap_count` 各是 `int[384][612]`，每张约 0.90 MiB；`gol` 是 `unsigned int[384][612][5]`，约 4.48 MiB；`portalp` 是 `Particle[101][8][80]`，约 3.45 MiB。粗格数组每张 `float[96][153]` 约 57.4 KiB，`unsigned char` 图约 14.3 KiB。渲染线程每帧拷贝的 `RenderableSimulation` 至少包含两张像素级位置图与四张粗格浮点场，故空世界下约 2.2 MB；粒子部分按 `active × 56` 字节追加。上述数字用来比较各结构的相对代价（例如为何说粗格场比像素级场便宜约 16 倍、为何说 `SnapshotDelta` 有必要），而不是给出某台机器上的实测耗时。若要在目标硬件上得到可信数据，应利用 `FrameTime` 插桩输出各阶段平均耗时，并在 `GravityImpl::Work` 等工作线程路径外挂计时，再用固定存档做多次重复测量取中位数。
