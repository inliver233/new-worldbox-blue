# w02-stella-dei-itch 精炼摘要

- 项目：Stella Dei | 来源：https://zenith391.itch.io/stella-dei | commit：`master@006940ad` | 许可证：GPL-3.0
- 技术栈：Zig 0.13-dev（`2024.5.0-mach`）、OpenGL 4.0/3.3、GLFW、NanoVG、miniaudio、Tracy；OpenCL 内核被禁用 | 规模：tree 619 项，`src/` 29 文件约 275 KB
- 架构范式：过程式/数据导向（SoA 场 + 双缓冲 + 状态机），无 ECS/Actor/数据驱动
- 一句话定位：SimEarth 启发的 3D 行星上帝沙盒原型，玩家调太阳常数、地形、水、植被与生命，观察气候、水循环和“兔子生态”
- 成熟度：实验性原型、更新停滞（最新 0.2.0 停在 2023-02，最近 push 2024-11，7 个 open issue，主菜单 Load/Settings 为空壳）

## 五大精华
1. 球面六邻域离散：ico-sphere 布点 + `[][6]u32` 邻接表，所有场按“每点一柱”扩散/平流（`page-3.txt:18-29`、`page-src-src_simulation_planet.zig:190-232`）。
2. 有量纲热力学：Fourier 传导 + 太阳辐照 + Stefan-Boltzmann − 极简温室项，热容按水量混合；小 `dt` 精确分支、大 `dt` 平均化（`page-src-src_simulation_planet.zig:750-880`）。
3. 水循环与 0 维大气：`waterMass`（10⁹ kg）按高差向 6 邻居分水；Tetens 查表求饱和水汽压，蒸发/沸腾/降雨成环；理想气体分压给气压；Coriolis+阻力风，气压梯度风被 `if(false)` 禁用（`page-src-src_simulation_planet.zig:951-1238`）。
4. 兔子状态机：`wander/go_to_point/gestation`，按饱食、深水、>60°C、10 天寿命死亡；求偶 `sexualCriteria` 阈值 1/100 受孕，1 天妊娠后 1/6 难产死亡（`page-src-src_simulation_life.zig:72-231`）。
5. 最小神力工具集：注水/排水/植被/抬升/降低/放生命 6 工具 + 点详情 + 5 种显示模式（F5）+ 太阳常数 0–5000（`page-src-src_states_play.zig:87-99`、`607-720`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 球面六邻域离散层：等面积近似 + 邻接表承载所有场（`page-src-src_utils.zig:37-103`）
- [Must] 双缓冲场 + 固定阶段顺序（温度→水/风→生命→植被）后 `swap`（`page-src-src_simulation_planet.zig:1454-1523`）
- [Must] 最小神权工具 + 场可视化/点详情（`page-src-src_states_play.zig:616-653`、`911-1046`）
- [Should] 有量纲“每点一柱”物理，游戏化修正（热导率 ×10、高度 ×10 仅渲染）写明注释（`page-src-src_simulation_planet.zig:438`、`754-757`）
- [Should] 简单生命状态机 + 植被 CO2→O2 资源反馈（`page-src-src_simulation_life.zig:72-231`、`page-src-src_simulation_planet.zig:1402-1452`）

## 避坑与不要照抄 Top 3
- 模拟时间用实际耗时推进：`gameTime += updateTime * timeScale` 与物理步长 `dt*timeScale` 脱节（`page-src-src_states_play.zig:696`）。
- 半死路径与半成品：`USE_OPENCL=false` 且 `.cl` 内核失同步；存档硬编码 `saves/abc`、不存生命体、无读档；Load/Settings 空壳；UI 注释错位、PlaceLife 复用植被图标。
- 把愿景写进商店页：“civilizations”“unlockable divine abilities” 源码零实现；devlog 承认忽视技术债（`page-3.txt:36`）。

## 独特亮点（其他项目没有的）
- 用 SI 单位（km、K、Pa、W/m²、10⁹ kg）驱动行星气候模型，保留 Fourier/Stefan-Boltzmann/Tetens 注释，可当教学级简化地球模型。
- 植被颜色由太阳常数→黑体温度→Wien 峰值波长→RGB 决定（`page-src-src_utils.zig:268-306`）。
- 3D 球面 + HDR/bloom + 10×10 步进大气散射后处理（`page-src-src_shaders_postprocess.fs:52-105`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 先定坐标系与邻接/每格面积，再写所有扩散公式。
- 状态场与渲染量分离，模拟不依赖 `transformedPoints`。
- 用游戏步长而非实际耗时推进；倍率分档，预留宏观聚合层。
- 早期定存档 schema + 版本号 + PRNG 状态。
- 神力从 6 个直接改场工具起步，配场可视化与点详情。

## 局限与未验证项
- 未运行/编译，性能与手感为源码推断；0.2.0 二进制未查，master 在 0.2.0 后有多次提交。
- Homepage 404、Wiki 空、Reddit 403、Discord 需登录，均未取得内容。
- `addLifeform` 疑似锁重入死锁；测试签名不符，未跑 `zig build test`。

## 关键源码路径
- `page-src-src_simulation_planet.zig:96-180` — `Planet` 场与单位；`:716-880` — `simulateTemperature`；`:951-1184` — `simulateWater`；`:1402-1452` — `simulateVegetation`；`:1454-1629` — `simulate`
- `page-src-src_simulation_life.zig:72-231` — `Lifeform.aiStep`
- `page-src-src_states_play.zig:607-720` — 工具与时间推进；`:1073-1137` — `saveGame`
- `page-src-src_loop.zig:132-204` — `EventLoop`/`Job`
- `page-src-src_shaders_postprocess.fs:52-105` — 大气散射

## 置信度与推荐精读指数
- 置信度：中（页面与源码快照直接核对，未运行；0.2.0 与 master 有差异，部分外部来源失败） | 精读指数：★★★（3/5） | 原文报告：`reports/w02-stella-dei-itch/REPORT.md`（约 6500 中文字）
