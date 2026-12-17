# Agent Note: 河流侵蚀与雨滴水量图双轨水文

Status: implemented

## Problem

下游（湿度、生物群系、地图渲染、未来文明/定居点）需要的不只是“哪里是海”，还需要“哪里是河、哪里汇水多、河谷长什么样”。纯噪声无法产生连贯的树枝状河网，纯物理浅水方程求解成本太高；另外 Holridge 湿度需要一个“距海远近/水汽可达性”的代理量。项目需要在纯 Python + NumPy、单次离线生成的预算内同时给出可渲染、可分级、可复现的河流与水系。

## Decision

水文由两条互不写入对方图层的独立轨道组成：**解析式河流侵蚀**（`ErosionSimulation`）与**随机雨滴累积分流**（`WatermapSimulation`），再由灌溉/湿度阶段把它们转换为气候输入。

**轨道一：`ErosionSimulation`（`worldengine/simulations/erosion.py:33-394`）**
1. `find_water_flow`（`:75-122`）：对除最后一行/列外的每格，用 `find_quick_path`（`:92-122`）在 4 邻（`DIR_NEIGHBORS = [NORTH, EAST, SOUTH, WEST]`，`:18`）中找严格更低的最陡下降邻格；`wrap=True` 时经 `overflow(tx, width)=tx % width` 环绕（`:24-25,112`）；把方向编码写入 `water_path`（0=无流向，1..4 对应 `DIR_NEIGHBORS_CENTER`，`:19,87-90`）。
2. `river_sources`（`:125-173`，静态方法）：每格 `water_flow[y,x] = precipitation[y,x]`；若 `water_path` 非 0，沿流向把 `rain_fall` 累加到所有下游 `water_flow[ny,nx] += rain_fall`；当当前格 `world.is_mountain((cx,cy))` 且 `water_flow[cy,cx] >= RIVER_TH`（常量 0.02，`:21`）时，如果它距已有河源都 ≥9 格（`in_circle(9, ...)`，`:156`），则登记为河源并停止追溯，否则跳过。
3. `river_flow`（`:175-279`）：从源出发：若 4 邻中有已生成河流的格，则把已有河从交点起的尾巴拼到 `path` 并返回（汇合，`:186-200`）；若 `world.is_ocean((x,y))` 结束（`:203-204`）；否则走最陡下降（`:207-212`）；若无更低邻格，`findLowerElevation`（`:294-338`）以 `currentRadius=1..maxRadius=40` 的同心圆（`in_circle` 过滤，`overflow` 环绕）找圈内最低的更低格，返回 `(isWrapped, destination)`；非环绕时用 `astar.PathFinder().find(elevation, current, lower)` 接地（`:214-223`）；环绕时（`:224-270`）按 x/y 轴把目标移到对侧边缘做 A*、追加跳点 `[nx,ny]`、再对原目标 A*，若失败登记为湖；全失败则把当前格加入 `lake_list` 并结束（`:272-274`）。
4. `cleanUpFlow`（`:281-292`）：从 `celevation=1.0` 起沿河，若当前格高于上一格则直接改写为上一格高程，强制河床单调不升；`river_erosion`（`:340-379`）：对每河格半径 2 圆内、高于河面且非河道的格，按 `curve = 0.2`（邻 1 格）/`0.05`（距 2 格）做 `newElevation = e + (e_river - e) * curve`（把坡面抬向河面，形成河谷）；`rivermap_update`（`:381-394`）：源头记 `water_flow`，之后每格 `precipitation + 上游累积`。湖泊只在 `lake_map[ly,lx] = 0.1`（`:70`，TODO 按降雨/流量建模）。`execute` 最后写 `world.rivermap`/`world.lakemap`（`:72-73`）。

**轨道二：`WatermapSimulation`（`worldengine/simulations/hydrology.py:11-80`）**
- `execute` 调 `_watermap(world, 20000)`（`:13,17`）：`_watermap_data = zeros((H,W))`；`land_sample = world.random_land(n)`（`world/model/world.py:383-398`，从 `numpy.nonzero(~ocean)` 的陆地索引中用**全局 RNG** 抽 n 个起点，返回 `[x,y]` 交错数组）；对降水 > 0 的起点调用递归 `droplet(world, pos, q, _watermap)`（`:67-73`）。
- `droplet`（`:18-57`）：`pos_elev = elevation[y,x] + watermap[y,x]`；对 `world.tiles_around((x,y))`（8 邻，`world.py:414-425`）中 `e = elevation + watermap < pos_elev` 的格，权重 `dq = int(pos_elev - e) << 2`（若为 0 取 1），累加 `tot_lowers`；有更低邻格时按 `f = q / tot_lowers` 分给每个更低邻格（跳过海洋），`ql = f * s` 加到邻格 `_watermap`，仅当 `ql > 0.05` 时递归继续；否则 `_watermap[y,x] += q`。源码注释说明 `_watermap` 间接调用全局 RNG 是刻意保持旧行为（`:61-65`）。
- 阈值：`creek=find_threshold_f(data, 0.05, ocean)`、`river=...0.02`、`main river=...0.007`（`:76-79`），写入 `world.watermap = (data, thresholds)`。

**下游转换**：`IrrigationSimulation` 对每个海洋格把 `watermap[y,x] / (ln(√(dx²+dy²)+1)+1)` 累加到半径 10 的陆地切片（`simulations/irrigation.py:13-54`）；`HumiditySimulation` 用 `(precip*1 - irrigation*3)/4` 合成湿度（`humidity.py:20-23`）。河流图 `river_map` 只被渲染与存档使用（`draw.py:453`；`drawing_functions.py:45`；`world.py:267-268`），不进入湿度计算；`watermap` 也不用于河流阈值视觉，而是独立分级。

## Alternatives considered

- **只保留雨滴水文、删掉解析式河流侵蚀**：雨滴能给出汇水强度，但不会把河道“刻”进高程，也不会产生河网路径与湖泊标记；渲染需要 `river_map`/`lake_map`，且侵蚀形态是项目宣传的核心特征（`README.md:214`），因此保留双轨。
- **只保留解析式河流、用河图当水量图**：实现更少，但 `river_map` 只累计降雨、没有随机坡面分流与“遇洼沉积”，无法表现没有明确河道的坡面汇流；`humidity` 与后来的渲染依赖 `watermap` 分级。故保留两条。
- **用 D8/D-infinity + priority-flood 填洼的标准汇流算法替代 `river_sources` 的逐格路径累加**：复杂度更优（`O(WH log WH)` vs 最坏 `O((WH)²)`），但对已有 blessed 图与既有种子不兼容（会改变每格流向与河源），且项目需要与旧 `.world` 的 `river_map` 视觉一致；维护者选择保留旧算法。新项目无兼容包袱时可换此方案。
- **用浅水方程/物理侵蚀（如 `E = k·A^m·S^n`）替代线性侧壁抬升**：物理上更真实，但需要迭代求解、参数标定和更多算力，且与 `erosion_period/folding_ratio` 的 PyPlatec 板块侵蚀概念重叠；源码注释已把“基于降雨/流量”的湖泊与更自然环绕列为 TODO（`erosion.py:70,225`），说明团队知道近似但选择先保证可用。

## Consequences

- **收益**：同时得到可视河网（`river_map`）、湖泊点（`lake_map`）、汇水强度分级（`watermap` 5%/2%/0.7%）和“海陆距离衰减场”；河流只从山地且流量达标处发源、河源间距 9 防止密集毛刺；河谷侧壁侵蚀让地形有层次；`tests/simulation_test.py:22-50` 与 blessed `riversmap_28070` 锁定水文与河图输出。
- **代价与已知上限**：`river_sources` 对每个格沿流向追溯到终点，最坏接近 `O((WH)²)`；`findLowerElevation` 每步最多扫 40² 格、朴素 A* 用 Python 列表线性找最小并 `o.index`，且 `find_path` 有 10000 步硬上限（`astar.py:65-136`）；`droplet` 是 Python 递归且每步调用 `tiles_around` 生成列表（`hydrology.py:28` TODO），深路径/平地有递归深度风险（CLI `--recursion_limit` 默认 2000，`cli/main.py:362`）；`wrap=True` 与边界强制海洋语义冲突（`erosion.py:35`、`generation.py:47-65`），环绕修补代码里有 `raise Exception("BUG: fix me...")`（`erosion.py:231-232`）；`cleanUpFlow` 初始 `celevation=1.0` 假设河源海拔 ≤1.0；`erosion.py:377` 打印分支用 `data[r, x]` 可能存在索引错误；湖泊统一 0.1、无面积/水位；`watermap` 依赖全局 RNG 采样起点，库调用不设种子不可复现；两者都未做河流流量与地形侵蚀的定量校准，属游戏化近似而非科学水文。
- **重访信号**：若地图 ≥1024²、需要实时洪水/干旱模拟、或要把河网用于寻路/航运/定居点评分，应把河流改为 D8 + priority-flood、把 `droplet` 改迭代式并改用局部 RNG，同时将 `RIVER_TH=0.02`、`n=20000`、`radius=10`、分级阈值等常量外置为配置。

## Verification

- `tests/simulation_test.py:22-50` 固定 `numpy.random.seed(12345)`，断言水文后 `randint(0,100)` 为 98/59，并断言 `data[4,4]≈0.0`、`data[3,5]≈4.20750776`；`:52-63` 断言全海洋不崩。
- `tests/astar_test.py:16-60` 用 20×20 迷宫校验 A* 返回 39 点最短路径；`tests/generation_test.py:43-201` 锁定海深（间接影响河流流向）的 11×11 期望矩阵。
- `rg -n "RIVER_TH|0\.05|0\.02|0\.007|les_river|main river" worldengine/simulations` 可复核常量与阈值位置。
