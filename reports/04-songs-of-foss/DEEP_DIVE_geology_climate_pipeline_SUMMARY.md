# 04-songs-of-foss 专项深挖摘要：地质—气候—水文—土壤—生态生成管线

> 配套正文：`DEEP_DIVE_geology_climate_pipeline.md`（约 13,800 汉字）。不改动主报告；本摘要供快速导航。

## 一句话
SotE v0.3 FOSS 的世界生成是“**DLL 板块/地形 → 去平 → 256² 粗格气候标量场 → 按高程降序单趟 MFD 汇流 + 动态湖泊 + 河网拓扑 → 两期冰川 → 母质/火山/沙丘/基岩扩散/泥沙/冲积土壤 → 运行期植被功能型 + 顺序覆盖式群系 + 承载力**”的固定顺序管线，全部在 1,004,672 格的 Goldberg 六边形球面 FFI SoA 上一次性跑完；运行期气候/水文/侵蚀**不重算**。

## 10 条核心发现
1. **两条线**：默认 “New game” 走 `default/*.png` 读图 + 运行期重算气候/生态（A 线）；“New planet (WIP)” 才走 DLL+`libsote`（B 线，`libsote/world-generator.lua:171-225`），且 `world-gen` 场景完成后**无出口**（只能预览，`scenes/world-gen.lua:304-345`）。
2. **纠偏**：群系判定是**最后一个匹配者覆盖**（`recalculate-biomes.lua:18-109` 无 break），`rocky-wasteland` 必须排第一；`bog/marsh/swamp` 因 `has_marsh` 恒 false 永不可达。主报告“第一个匹配者胜出”有误。
3. **网格与内存**：`tile_count = 30·size²+2 = 1,004,672`（size=183）；47 个 FFI 数组共 231 B/tile ≈ **221 MB**（含临时数组）；坐标哈希 `(q+s)<<16|(r+s)<<5|face`；五边形第 6 邻 `-1`。运行期立方球 `6·410²=1,008,600`，两套网格靠经纬度 + `square_to_hex` 对齐。
4. **气候**：256×256 格（65,536，tile 数 1/15），管线 7 步：距海 BFS → saldo 半球带偏移（Hadley/ITCZ/地中海）→ 双向大陆度+雨影扫描（sigmoid 纬度融合）→ 6 次 5 点平滑 → 分段基温表 + ITCZ + 大陆度季节 + 内陆/距海干燥 + 地中海 + Hadley + 雨影² → 湿度/风速；tile 双线性 + `4.3℃/km` 递减，月内线性插值（仅 1/7 月两套值）。柯本仅展示用。
5. **水文**：`post-tectonic` 去平保证无等高；`calculate-waterflow` 按高程降序单趟把水按高差分给未处理低邻（MFD），入渗/蒸发（≥6000 大永不蒸发）/融雪；`gen-dynamic-lakes` 前沿推进+`lake_divisor=20` 蓄水/溢流/合并；`gen-rivers` 10 阶段用 2000/6000 阈值建 `source/drain` 拓扑与湿地；土壤水侧向流仅 `current` 模式跑。
6. **冰川**：冰期/当前两期同一 14 步；种子 `avgT=janT+julT+factor`，高程惩罚扩散（低地 3 轮过阈、5000m 30 轮），25/10 轮势能扩张，融冰省 50 环 + 随机扩张，粉砂按坡度/风速/水热四档幂次保留（50/200/1000/5000）。
7. **土壤**：`rock_type`(14) × 12 种岩石特征表（sand/silt/clay%、mass_conversion、weathering_rate、mineral_nutrients）驱动母质风化、火山灰(35 轮)、沙丘、粉砂减薄(60/30/15)、基岩缓冲(**100 轮全图扩散，最重 O(100×6×N)**)、泥沙搬运(5% 存留)、冲积(20 环洪水)。
8. **生态**：四类植被（灌木/草/针叶/阔叶）各自 5 维 floor/ceil 分段乘子，60000 软上限归一，运行期仅定居省份按月 `0.005` 弛豫（e 折≈16.7 年）；承载力由 Holdridge 生物温度 + 植被加权产出 → `foragers_limit` → 部落出生门槛。
9. **时间与确定性**：`ticks_per_hour=120`、`ticks_per_month=86,400`；省份按经度错峰到月内 tick 槽；帧预算 `1/120s` 限流；但运行期随机混用 `love.math.random` 与 `world.rng`，同 seed 不可复现。
10. **迁移取舍**：该抄“粗格气候+双线性”“单趟 MFD+湖泊状态机+河网拓扑”“岩性→质地→养分表”“植被乘子+承载力接口”“黄金值对拍+open-issues”；不该照抄群系顺序覆盖、`cell.elevation` 覆盖赋值、`clay_aeration_loss` 判 sand、读两次 ice.png、100 轮基岩扩散、运行期不重算气候、DLL 固定地址预留。共 24 条避坑证据见正文 §13。

## 复核与未验证
- 本文用只读 Python 复核：网格格数与共享去重 5,508、SoA 内存、三角形→六边形映射覆盖完备；`hex_coords_to_latlon` 往返偏差 16°–138°（无调用者，勿迁移）。
- 未验证：DLL 内部算法（无源码）、极端种子收敛性、各阶段实测耗时、`default/*.png` 像素分布；均标 `[推断]`/`[验证]`。
