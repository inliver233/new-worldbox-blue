# Agent Note: 把“雨影/风带水汽输送”迁移到降水模拟

Status: rejected — 原仓库的降水模拟只有噪声+温度 gamma 调制，README 的 rain shadow 宣称没有对应实现；移植不存在的算法会造成虚假复刻

## Problem

WorldEngine 的 README 算法列表提到 rain shadow（`README.md:17,214-218`），但 `worldengine/simulations/precipitation.py:31-109` 只做：6 阶 `snoise2` 噪声 → 与 `((x*ns)+W)/freq` 的环绕混合 → 全图 min-max 归一化 → 用归一化温度算 `curve = t^gamma*(1-offset)+offset`（默认 gamma=1.25、offset=0.2）→ 乘性调制 → 再全图 min-max 到 `[-1,1]`。它不读取 `elevation`、`ocean`、风向、风带、海距或水汽，也没有任何 `moisture/wind/rain shadow/orographic` 代码。`manual/biomes.rst` 亦只讲 Holdridge 两轴与 gamma 曲线。若自研阶段按 README 去「复刻」雨影，等于实现一个原项目不存在的算法，既无法对照原结果，也会与「按源码为准」的深挖原则冲突。

## Proposal

在 `PrecipitationSimulation` 内加入风带与地形雨影模型：

1. 按纬度划分风带（0–30° 东风/向西，30–60° 西风/向东，60–90° 极地东风）；
2. 海洋格按海温补充水汽 `moisture`，沿风向平流并按 `carry` 衰减；
3. 迎风坡按高程差释放地形雨 `rain_here = moisture * lift * k_orographic`，背风坡按 `k_rain_shadow` 干燥；
4. 剩余水汽以 `k_release` 释放，输出非负降水量并重新分位。

（最大 SDD 影响：新增一个真实的气候因果机制，替换纯噪声降水；会影响 biome、湿度、水文、侵蚀全部下游与所有既有种子结果。）

## Alternatives considered

- **保持原样（只迁移现有行为）**：最忠实于源码；降水仍是噪声×温度 gamma，无雨影。适合「复刻 WorldEngine」不可升级的对照分支。
- **轻量近似**：保留噪声，仅乘 `exp(-dist_to_sea/L)` 大陆度因子和有限的迎风坡增雨/背风雨影系数（`P = max(0, P_noise*(base+marine) + orographic - shadow)`）。实现改动小、可独立开关，但仍需改动 stage 输入（读取 elevation/ocean 与海距）。
- **引入外部气候库或离线 GCM 驱动**：物理上更完整，但依赖重、与 WorldEngine 的轻量离线管线差异大；不适用于快速 WorldBox-like 原型。
- **将雨影仅作为文档/地图注释**：不改变数值，只标注 README 与实现不符；信息量低，无法指导自研升级。

## Risks

- 风带/水汽平流引入新参数（`k_evap`、`carry`、`k_orographic`、`k_rain_shadow`、`moisture_length` 等），会改变所有下游分位阈值与群系分布，必须重建基线图与测试。
- 若不先修复「降水为有符号 `[-1,1]`」「`distance_to_sun` 全局缩放」「分位阈值按全图/陆地统计口径不一致」等既有问题，雨影模型的效果会被旧管线的归一化与分位抵消或符号污染。
- 地形雨依赖 `elevation` 与 `ocean`，而当前 `PrecipitationSimulation.execute` 只接收 `world` 与 `seed`，需扩展接口；同时需决定侵蚀后是否重算降水（原管线在温度/降水之后侵蚀，见 `erosion.py:37-73` 与 `generation.py:235-245`）。
- 该提案若被误标为「WorldEngine 既有功能」，会误导迁移评估；因此状态记为 rejected，仅作为自研阶段的独立升级提案保留。
