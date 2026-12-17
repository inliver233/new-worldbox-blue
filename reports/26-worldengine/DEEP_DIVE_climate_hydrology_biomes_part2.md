# WorldEngine 专项深挖：气候、水文与生物群系（Part 2：水文侵蚀、板块与管线、存档绘图、字段表与迁移配方）

> 接 `DEEP_DIVE_climate_hydrology_biomes.md`（Part 1）。读法约定同前：源码路径相对 `repos/26-worldengine/`；锚点 `相对路径:行号`；未运行项目代码；静态推导/未验证结论标 `[推断]`。本文件覆盖任务主题 3（水文与侵蚀）、5（板块与 generation 管线/子种子）、6（protobuf/HDF5 与绘图）、关键数据结构字段表、迁移到自研 WorldBox-like 的配方与避坑清单。

---

## 6. 水文（`WatermapSimulation`）与侵蚀（`ErosionSimulation`）

### 6.1 雨滴水文：`hydrology.py:1-80`

#### 6.1.1 代码地图与参数

| 位置 | 内容 |
|---|---|
| `worldengine/simulations/hydrology.py:11-14` | `execute`：`assert seed is not None`，调 `_watermap(world, 20000)`，写 `world.watermap = (data, thresholds)` |
| `worldengine/simulations/hydrology.py:17-57` | `_watermap` 内嵌 `droplet`：8 邻域比较水面高程、按落差权重分水、递归与终点沉积 |
| `worldengine/simulations/hydrology.py:59-73` | 初始化 `_watermap_data`；`world.random_land(n)` 采 20000 个陆地起点；仅 `precipitation > 0` 的起点撒雨滴 |
| `worldengine/simulations/hydrology.py:75-79` | 取 `ocean` 掩码，算 creek / river / main river 三个陆地分位阈值 |
| `worldengine/model/world.py:383-398` | `random_land(num_samples)`：用**全局** `numpy.random.randint` 采样陆地索引 |
| `worldengine/model/world.py:414-425` | `tiles_around`：8 邻域（`(dx,dy)≠(0,0)`），不环绕、边界裁剪 |
| `worldengine/simulations/basic.py:47-85` | `find_threshold_f`：二分求「恰好 `land_perc` 比例陆地高于它」的阈值 |

| 参数 | 值 | 位置 | 说明 |
|---|---|---|---|
| 雨滴数 `n` | `20000` | `hydrology.py:13` | 每次 `execute` 固定 20000 个采样起点 |
| 邻域 | 8 邻域 | `world.py:414-425` | 不 wrap；边缘格邻域更少 |
| 落差权重 | `dq = int(pos_elev - e) << 2` | `hydrology.py:32` | 4 × 向下取整的水面高差 |
| 递归阈值 | `ql > 0.05` | `hydrology.py:52` | 分到水量 ≤0.05 时只记在 `_watermap`，不继续下泄 |
| creek 分位 | `0.05` | `hydrology.py:77` | 阈值 `t_creek`：陆地中恰 5% 高于它 |
| river 分位 | `0.02` | `hydrology.py:78` | `t_river`：恰 2% 高于它 |
| main river 分位 | `0.007` | `hydrology.py:79` | `t_main`：恰 0.7% 高于它 |

#### 6.1.2 公式与伪代码

水面高程（把已积水计入地形）：`S(x,y) = elevation(x,y) + watermap(x,y)`。

```
droplet(pos=(x,y), q, W):
    if q < 0: return
    pos_elev = E[y,x] + W[y,x]
    lowers = []; min_lower = None; tot = 0
    for p in tiles_around((x,y)):              # 8 邻域，无 wrap
        e = E[p.y,p.x] + W[p.y,p.x]
        if e < pos_elev:
            dq = int(pos_elev - e) << 2         # = 4 * floor(S_pos - S_p)
            if min_lower is None or e < min_lower:
                min_lower = e
                if dq == 0: dq = 1              # 只对新的最低邻格补 1
            lowers.append((dq, p)); tot += dq
    if lowers:
        f = q / tot
        for (s, p) in lowers:
            if not ocean[p]:                    # 海洋格分到的份额被丢弃
                ql = f * s
                W[p] += ql
                if ql > 0.05:
                    droplet(p, ql, W)
    else:
        W[y,x] += q                          # 局部最低点沉积

_watermap(world, n=20000):
    W = zeros(H, W)
    land_sample = world.random_land(n)       # 20000 次全局 RNG 采样
    for i in 1..n:
        (x,y) = land_sample[i]
        if precipitations_at(x,y) > 0:
            droplet((x,y), precipitations_at(x,y), W)
    ocean = layers["ocean"].data
    thresholds = {creek: find_threshold_f(W, 0.05, ocean),
                  river: find_threshold_f(W, 0.02, ocean),
                  "main river": find_threshold_f(W, 0.007, ocean)}
    return W, thresholds
```

#### 6.1.3 语义与细节

- **水量守恒并不严格**：`lowers` 在构造时**不排除海洋格**（`:31-38`），所以 `tot_lowers` 包含流向海洋的权重；但在分配循环里 `if not world.is_ocean(p)` 直接跳过（`:48`）。结果是一部分水量既没有写入海洋格，也没有沉积在陆地，而是静默消失。沿海地带的水量因此被人为截断。`[源码事实 + 推断后果]`
- **水面自抬升**：`pos_elev` 与邻居 `e` 都把已累积的 `watermap` 加进高程（`:22,30`），所以先到的水会把局部水面抬高，后续雨滴可能改道。这是一种「浅水自洽」的近似，但每次都是贪心单滴递归，不是求解平衡态。
- **离散化与权重偏置**：`dq = int(ΔS) << 2` 只保留整数部分再乘 4。`ΔS<1` 时 `dq=0`；`if dq == 0: dq = 1` 只在「该邻格是新的最低邻格」时触发（`:33-36`，N15）。因此：
  - 第一个被遍历到且更低的邻格（若它是新的 `min_lower`）总能得到至少 1 的权重；
  - 其余落差 <1 的更低邻格权重为 0，既不分水也不递归；
  - 落差 ≥1 时权重为 `4*floor(ΔS)`，分水比例与实际水位差近似线性但呈阶梯状。
  这意味着雨滴路径对 8 邻域遍历顺序（`tiles_around` 的 dx/dy 循环）和 `int()` 截断敏感；「8 方向均等」并不成立。
- **沉积与停止**：没有更低邻格时把剩余 `q` 全加到当前格（`:57`）；若 `ql ≤ 0.05`，水被加到邻格但不再继续流（`:50-55`）。这两种机制让 `watermap` 在局部洼地和缓坡上累积，但**没有填洼（depression filling）也没有湖泊识别**；`watermap` 只是「累积水量指数」，与 `lake_map` 无任何关系。
- **阈值方向**：`find_threshold_f(W, 0.05, ocean)` 返回使 5% 陆地 `W > 阈值` 的值，因此 `t_creek > t_river > t_main`。对应 `World` 的（目前坏掉的，见 N7）`contains_*` 语义为：

| 方法（`world.py:634-654`） | 条件 | 直观含义 | 占陆地比例（推导） |
|---|---|---|---|
| `contains_main_river` | `v ≥ t_main` | 主干河 | 顶部 0.7% |
| `contains_river` | `t_river ≤ v < t_main` | 河 | 顶部 0.7%–2%，约 1.3% |
| `contains_creek` | `t_creek ≤ v < t_river` | 溪 | 顶部 2%–5%，约 3% |
| `contains_stream` | 三者并集 | 溪/河/主干河 | 顶部 5% |

- **RNG 与可复现性**：`WatermapSimulation.execute` 的 `seed` 只用于 `assert`，`_watermap` 完全不用它；真正的随机性来自 `random_land` 的全局 `numpy.random.randint(0, len(land_indices))`（`world.py:395`），一共 20000 次。CLI 在 `cli/main.py:570` 用 `numpy.random.seed(seed)` 播种全局 RNG，因此 CLI 下可复现；库调用方若不自行播种全局 RNG，则同一 `world.seed` 可能得到不同的 `watermap`（同时也影响 `add_noise_to_elevation` 的 base，见 §7.4）。测试锁定了 200 滴场景下的 RNG 状态与数值（`tests/simulation_test.py:22-50`：200 次后 `randint(0,100)` 依次为 98、59，`data[3,5]=4.20750776`）。
- **规模与代价**：20000 个起点，每个起点一条可能很长、带递归的路径；`tiles_around` 每次调用都分配列表；递归深度无硬性上限（CLI 用 `--recursion_limit 2000` 兜底，`cli/main.py:276-783` 中设置）。对 512×512 地图来说这是一个纯 Python 递归热点；`[推断]` 在自研实现中应改为显式栈 + 批量/向量化。
- **与侵蚀的关系**：完全独立。`erosion.py` 不读 `watermap`；`hydrology.py` 不读 `rivermap`/`lake_map`；两者都从 `elevation` 和 `precipitation` 出发，但 `Watermap` 在 `Erosion` 之后运行（`generation.py:241,245`），所以它看到的 `elevation` 已是 `cleanUpFlow`/`river_erosion` 修改后的版本（见 §6.3），而 `river_map` 仍是基于侵蚀前流量与旧路径生成的。两层地图之间没有一致性约束。

### 6.2 侵蚀模拟：`erosion.py:1-394`

这是一个**单遍、无迭代、纯几何**的河流路径与谷地雕刻模拟。没有热侵蚀、没有冰川侵蚀、没有坡面扩散、没有基于流量的 stream-power 公式；`erosion_period` 仅存在于 PyPlatec 的 C 参数里（§7.1），与 `erosion.py` 无关。

#### 6.2.1 常量与参数表

| 名称 | 值 | 位置 | 说明 |
|---|---|---|---|
| `wrap` | `True` | `erosion.py:35` | 流向、找低点、A* 环绕均按 `% width/% height` 处理 |
| `RIVER_TH` | `0.02` | `erosion.py:21` | 河源判定阈值（基于 `water_flow`，不是降雨量绝对值） |
| 河源间距 | `in_circle(9, ...)` | `erosion.py:156` | 新河源与已有河源距离 ≤9 则放弃 |
| 找低半径 | `maxRadius=40` | `erosion.py:299` | `findLowerElevation` 同心圆搜索上限 |
| 环绕跳跃半径 | `max_radius=40` | `erosion.py:226` | wrap 分支的边界判定半径 |
| A* 上限 | `counter > 10000` | `astar.py:128-129` | 超过 10000 次扩展即返回 None（当作找不到路） |
| 侵蚀半径 | `radius=2` | `erosion.py:350` | 河谷侧壁窗口 |
| 侧壁系数 | `0.2`（距 1）/`0.05`（距 2） | `erosion.py:367-371` | 把岸坡向河面削的比例 |
| 河源初值 | `celevation=1.0` | `erosion.py:284` | `cleanUpFlow` 的硬编码高程上限 |
| 湖泊标记值 | `0.1` | `erosion.py:70` | `lake_map[ly,lx]=0.1`，与流量无关（TODO） |
| 流量数组范围 | `height-1`、`width-1` | `erosion.py:140-141` | 最后一行/列不参与找流向与河源 |

`DIR_NEIGHBORS = [N, E, S, W]`、`DIR_NEIGHBORS_CENTER = [CENTER, N, E, S, W]`（`erosion.py:8-19`）；`water_path` 用 0 表示无流向，1..4 表示北/东/南/西（`:86-90`）。

#### 6.2.2 五步流程（`execute`，`erosion.py:37-73`）

```
water_flow = zeros(H,W); water_path = zeros(H,W,int)
river_list = []; lake_list = []; river_map = zeros(H,W); lake_map = zeros(H,W)

# Step 1
find_water_flow(world, water_path)
# Step 2
sources = river_sources(world, water_flow, water_path)
# Step 3
for source in sources:
    river = river_flow(source, world, river_list, lake_list)
    if river:
        river_list.append(river)
        cleanUpFlow(river, world)                    # 直接改 elevation
        if not world.is_ocean(river[-1]):
            lake_list.append(river[-1])
# Step 4
for river in river_list:
    river_erosion(river, world)                      # 直接改 elevation
    rivermap_update(river, water_flow, river_map, precipitation)
# Step 5
for lake in lake_list:
    lake_map[ly, lx] = 0.1
world.rivermap = river_map; world.lakemap = lake_map
```

**Step 1：最陡下降流向（4 邻，非 D8）**（`erosion.py:75-122`）

```
for x in 0..W-2:
  for y in 0..H-2:
     path = find_quick_path((x,y))
     if path:
        dir = path - (x,y)
        water_path[y,x] = index in DIR_NEIGHBORS_CENTER (1..4)

find_quick_path((x,y)):
    lowest = elevation[y,x]; new_path = []
    for (dx,dy) in [N,E,S,W]:                      # 只看 4 邻
        tx,ty = overflow(x+dx,W), overflow(y+dy,H) # 环绕
        if elevation[ty,tx] < lowest:              # 严格更低
            lowest = elevation[ty,tx]; new_path = [tx,ty]
    return new_path
```
要点：只选 4 邻中严格最低者；平地（无严格更低邻格）`water_path=0`；最后一行/列永不赋值；`world.contains` 分支在 `wrap=True` 时永不触发（`:109-110` 死代码）。

**Step 2：河源检测**（`erosion.py:124-173`）

```
water_flow = zeros(H,W)
sources = []
for y in 0..H-2:
  for x in 0..W-2:
    rain = precipitation[y,x]                 # 有符号！
    water_flow[y,x] = rain                    # ← 赋值，覆盖之前的累积
    if water_path[y,x] == 0: continue
    cx,cy = x,y
    loop:
      if is_mountain((cx,cy)) and water_flow[cy,cx] >= RIVER_TH:
          if any seed within circle(9, (cx,cy)): break
          sources.append([cx,cy]); break
      if water_path[cy,cx] == 0: break
      (dx,dy) = DIR_NEIGHBORS_CENTER[water_path[cy,cx]]
      nx,ny = cx+dx, cy+dy
      water_flow[ny,nx] += rain               # 向下游加当前格的雨量
      cx,cy = nx,ny
```
这里有一个**顺序相关缺陷（N5）**：`water_flow[y,x] = rain` 是赋值不是累加。由于外层按行优先遍历，若上游格 (x', y') 先被处理并把雨量加到了 (x,y)，当循环到达 (x,y) 时又用自身 `rain` 把该累积值覆盖掉。严格地说，循环结束时：

```
water_flow[y,x] = precipitation[y,x]
                + Σ_{上游格 u 沿 water_path 经过 (x,y)，且 u 在行优先序中晚于 (x,y)}
                    precipitation[u]
```
也就是说，来自「行优先序更早」的上游贡献被覆盖，来自「更晚」的上游贡献保留——**结果取决于地形流向与扫描方向的相对关系**，不是汇流累积。对向东南流的地形（上游在左上）几乎全部丢失上游累积；向西北流的地形（上游在右下）则较完整。`[源码事实 + 推断]` 河源判定是在 `while` 行走时用「当时」的 `water_flow[cy,cx]` 读取的，所以河源位置同样受这个顺序影响。自研实现应改为按高程降序/拓扑序做真正的流量累积（§10）。

另外：`rain` 是可能为负的 `precipitation`（Part 1 N9），负雨量会让 `water_flow` 减少；`RIVER_TH=0.02` 在正常降水范围 `[-1,1]` 内不算大，所以一条河源可能由很小且受顺序影响的流量触发。

**Step 3：`river_flow` 寻路**（`erosion.py:175-279`）

```
path = [source]; cur = source
while True:
   # (a) 4 邻里有已存在的河？并入其尾部并返回
   for dir in N,E,S,W:
       a = wrap(cur + dir)
       for river in river_list:
           if a in river:
               path += river[from a to end]
               return path
   # (b) 到海则结束
   if is_ocean(cur): break
   # (c) 沿 4 邻最陡下降走一步
   q = find_quick_path(cur)
   if q: path.append(q); cur = q; continue
   # (d) 找更低的点（半径 1..40 的同心圆）
   is_wrapped, lower = findLowerElevation(cur)
   if lower and not is_wrapped:
       p = astar(source=cur, dest=lower)
       if p: path += p; cur = p[-1]
       else: break                          # 记湖泊？
   elif lower and is_wrapped:
       ... 计算 wrap 边界跳点 ...
       edge_path = astar(cur -> edge_point)
       if not edge_path: lake_list.append(cur); break
       path += edge_path + [jump_point]; cur = jump_point
       lower_path = astar(cur -> lower)      # 注释：到原来找到的低点
       path += lower_path; cur = path[-1]    # 若 lower_path 为空，path[-1] 仍是 jump_point
   else:
       lake_list.append(cur); break
return path
```
细节与风险：
- 合并时直接取已有河从交点起的尾段（含交点），所以新 `river` 的路径包含两条河的并集尾部；后续 `cleanUpFlow`/`river_erosion`/`rivermap_update` 会重复处理这一段。
- `findLowerElevation`（`:294-338`）从半径 1 到 40 逐圈扫描整圈（`range(-r, r+1)` 方形再用 `in_circle` 过滤），一旦某圈出现更低点，就在**该圈内找最低者**并停止。返回 `(isWrapped, destination)`。`isWrapped` 的实现是 `if destination in wrapped`，而 `wrapped` 只在「原始未 wrap 坐标越界」时追加；这里存在列表引用/坐标相等导致误判的边角（小地图或半径跨越整图时）`[推断]`。
- wrap 分支的边界条件：`if not in_circle(40, cx,cy,lx,cy)` 判断 x 距离；`elif not in_circle(40, cx,cy,cx,ly)` 判断 y 距离；两者都 ≤40 时 `raise Exception("BUG: fix me... we are not in circle")`（`:253`）。对于地图宽高 < 80、对角跨界或前述 `isWrapped` 误判，该异常可能触发 `[推断]`。
- `astar.PathFinder`（`astar.py:203-231`）把高程图按行展平，构造 `SQMapHandler`。代价与启发：`mCost += from.mCost`（节点的初始 `mCost` 是目标格的 elevation，可为负），`em_cost = Manhattan(x,y,dest)`，`score = mCost + em_cost`。这是「把地形高度当路径代价 + 曼哈顿启发」的朴素 A*；由于高度可为负、启发不可采纳（inadmissible），不保证最短/最廉价路径，只保证在 10000 次扩展内找到某条路或返回 None。开放表用 `list.index/pop` 与线性扫描选最小 `score`（`astar.py:65-73,91-116`），大图上会慢。`_trace_path`（`astar.py:75-89`）从终点回溯到 `parent is None` 的节点时不把起点本身放进 `nodes`（`while` 先判 `p.parent is None` 就 break），所以返回路径**不含起点**——调用方 `path += lower_path`/`edge_path` 正好保留了原路径中的当前格，不是 bug，但自研复用时要注意。
- `lake_list` 在两处被加入：`river_flow` 的 wrap 失败/无低点分支，以及 `execute` 中「路径末尾不是海洋」；可能重复。湖泊只是单格 `0.1`，不填洼、不扩张、没有水量。
- `cleanUpFlow`（`:281-292`）：

```
celevation = 1.0
for r in river:
    e = elevation[r]
    if e <= celevation: celevation = e
    else: elevation[r] = celevation        # 把升高点削到前高
```
  初值硬编码 `1.0`（在默认 `ocean_level=1.0` 下正好是海平面）。这带来两个后果：
  1. **上游高于 1.0 的河段会被整段压到 1.0**（只要源点高程 >1.0，第一格就被设为 1.0，此后 `celevation` 维持 1.0，直到遇到 ≤1.0 的格），而不仅是「修正倒坡」；对典型山地世界这是很强的地形改动。如果 `ocean_level` 不是 1.0（例如有人改了默认值或绕过 `--ocean_level` 的问题），该常数就与海平面脱节。
  2. 它**不更新 `ocean` 掩码、不重算高程阈值、不重算温度**；被削到 1.0 的格仍被视为陆地/山（若原本 `is_mountain`），甚至可能出现「陆地高程 = 海平面」。
  `cleanUpFlow` 直接改 `elevation`，且在多条河之间顺序执行，所以后处理的河看到的是前一条河被削平后的地形 `[推断]`。

**Step 4a：`river_erosion` 河谷雕刻**（`erosion.py:340-379`）

```
for r=(rx,ry) in river:
    for x in range(rx-2, rx+2):              # 4 列：rx-2, rx-1, rx, rx+1
        for y in range(ry-2, ry+2):          # 4 行
            if not wrap and not contains: continue      # wrap=True 恒跳过
            x,y = wrap(x), wrap(y)
            if [x,y] == [0,0]: continue     # 只跳过地图原点，非河中心（N6 typo）
            if [x,y] in river: continue
            if elevation[y,x] <= elevation[ry,rx]: continue
            if not in_circle(2, rx,ry, x,y): continue
            adx, ady = |rx-x|, |ry-y|
            curve = 0.2 if (adx == 1 or ady == 1) else (0.05 if adx == 2 or ady == 2 else 1.0)
            diff = elevation[ry,rx] - elevation[y,x]    # < 0
            new = elevation[y,x] + diff * curve          # = e - (e - e_river)*curve
            if new <= elevation[ry,rx]:                  # 对 0<curve<1 不可达
                new = elevation[r, x]                    # r 是列表，坏索引；且仅在死分支
            elevation[y,x] = new
```
要点：
- 方向是**把岸坡降低（削向河面）**，不是抬高；对 `curve=0.2`，距河 1 格的较高邻格被削掉高差的 20%；`curve=0.05` 对应距 2 格。`new = e - (e - e_river)*curve` 始终严格大于河面高程（当 `e>e_river` 且 `0<curve<1`），因此 `new <= e_river` 分支不可达；即使因浮点边界进入，`elevation[r, x]` 里 `r` 是 `[rx, ry]` 列表、`x` 是下一层循环变量（此处还已被覆盖），会产生错误索引/异常（N6）。
- **窗口不对称**：`range(rx-2, rx+2)` 与 `range(ry-2, ry+2)` 生成 4×4，不含 `rx+2`/`ry+2` 一侧。再经 `in_circle(2,...)` 过滤，半径 2 圆内 12 个整数邻点中实际只处理 10 个，缺少右侧 `(dx=+2,dy=0)` 与下侧 `(dx=0,dy=+2)`，所以河谷在右/下方向比左/上方向窄一格。`[源码事实]`
- `wrap` 之后 `[x,y]` 可能远离 `(rx,ry)`（跨边时），再拿 wrap 后的坐标做 `in_circle(2, rx,ry, x,y)` 会把跨边的邻格排除；边缘格的河谷不连续 `[推断]`。
- `[x,y] == [0,0]` 的意图写的是「ignore center」，实际跳过的是地图原点；河中心靠 `[x,y] in river` 排除（正常情况能覆盖），所以这个 typo 只在「原点恰好是待侵蚀邻格」时生效。
- **没有迭代次数**：每条河只执行一次；同一格被多条河重复侵蚀时，效果累积；没有「侵蚀量与流量/坡度」的反馈，也没有随时间的演化。

**Step 4b：`rivermap_update`**（`erosion.py:381-394`）

```
isSeed = True
for (x,y) in river:
    if isSeed: rivermap[y,x] = water_flow[y,x]
    else:      rivermap[y,x] = precipitation[y,x] + rivermap[prev]
    isSeed = False; prev = (x,y)
```
即：源头取 `water_flow`（受 N5 影响的数组），其后每格 = 本格降水（可为负）+ 上一格 river_map。并入已有河的尾段会被重复改写；`cleanUpFlow` 之后的 `water_flow` 没有重算，所以 `rivermap` 与最终地形并不自洽。`lake_map` 仅在 `(ly,lx)` 置 `0.1`。

#### 6.2.3 侵蚀迭代次数与缺失模型（任务点名核查）

| 项目 | 实现情况 |
|---|---|
| 水力侵蚀（河道/河谷） | 有，但是几何式：`cleanUpFlow` 单调削平 + 半径 2 的 `river_erosion` 向河面削坡；无 stream power、无流量-坡度反馈、无时间步 |
| 热侵蚀/坡面扩散 | **没有**；全仓无相关函数 |
| 冰川侵蚀 | **没有**；`icecap.py` 只画海冰厚度，不改变地形 |
| 迭代次数 | `execute` 单遍；每条河一次 `cleanUpFlow`、一次 `river_erosion`；`findLowerElevation` 最多 40 圈；A* 最多 10000 次扩展；`hydrology` 固定 20000 滴；无「侵蚀迭代 N 轮」参数 |
| PyPlatec 的 `erosion_period` | `generate_plates_simulation` 的 C 参数默认 60（`plates.py:26`），属 C 扩展内部逻辑，仓库不含源码，本专项无法验证其公式/迭代 `[推断]` |
| 与 WorldBox 的差异 | WorldEngine 的侵蚀是一次性离线预处理，不是 tick 级运行；自研若需要实时演化，必须另行设计 |

### 6.3 运行顺序带来的气候-地形不一致

`generate_world` 的顺序是 Temperature → Precipitation → **Erosion** → Watermap → …（`generation.py:235-245`）。`ErosionSimulation.execute` 直接写 `world.layers["elevation"].data`（`erosion.py:291,378`），且：

- `temperature` 层、`temperature` 阈值、`precipitation` 层都是在侵蚀**之前**用旧高程算出的；侵蚀后不重算温度/降水/湿度/群系，也不重算 `elevation` 阈值或 `ocean` 掩码。
- 结果：最终 `.world` 里的 `elevation` 与 `temperature` 来自不同地形版本；`is_mountain`（读最终 elevation 与旧阈值）与温度海拔递减所用的 `ml` 可能不一致；被 `cleanUpFlow` 削到 1.0 的「山」仍可能被 `is_mountain` 判为山（阈值没变，但高程 1.0 可能低于阈值，反而变 hill/plain）。
- `IcecapSimulation` 只看温度/海洋，不看最终地形；`draw_satellite` 用最终高程与旧气候层混合绘制，视觉上能看出河道与温度带不匹配的边界 `[推断]`。
- 自研若想保持物理一致性，应在侵蚀/水文之后重算温度与降水（或把侵蚀放在气候之前，且重算受影响的阈值/掩码）。

---

## 7. PyPlatec 板块接口与 `generation.py` 管线

### 7.1 PyPlatec 调用链与参数

`worldengine/plates.py:21-58` 的 `generate_plates_simulation` 是仓库中唯一直接调用 `platec` 的地方（`platec` 是 C 扩展，Windows 上测试被跳过：`tests/generation_test.py:15`、`tests/serialization_test.py:18` 等；`tests/data/data_generator.py:6-8` 注明不同平台结果不一致）。

| 参数 | 默认值 | 传给 `platec.create` 的位置 | 说明 |
|---|---|---|---|
| `seed` | 调用方传 | 第 1 个位置参数 | 直接用世界 seed（不是子种子） |
| `width`, `height` | 调用方传 | 第 2、3 个 | 地图尺寸 |
| `sea_level` | `0.65` | 第 4 个 | **固定默认，CLI/world_gen 不传**；与 `initialize_ocean_and_thresholds` 的 `ocean_level=1.0` 是两套量纲/参数（N3） |
| `erosion_period` | `60` | 第 5 个 | 板块侵蚀周期（C 内部） |
| `folding_ratio` | `0.02` | 第 6 个 | 板块褶皱比例 |
| `aggr_overlap_abs` | `1000000` | 第 7 个 | 板块聚合绝对重叠阈值 |
| `aggr_overlap_rel` | `0.33` | 第 8 个 | 板块聚合相对重叠阈值 |
| `cycle_count` | `2` | 第 9 个 | 板块移动周期数 |
| `num_plates` | `10` | 第 10 个 | 可由 CLI `-q` 设置（经 `world_gen` → `_plates_simulation` → `generate_plates_simulation`，`plates.py:75`） |
| `verbose` | 全局 `get_verbose()` | 不传 C | 仅打印耗时 |

调用序列：`p = platec.create(...)` → `while platec.is_finished(p) == 0: platec.step(p)` → `hm = platec.get_heightmap(p)`、`pm = platec.get_platesmap(p)`（`plates.py:36-54`）。没有超时/步数上限保护（依赖 C 的 `cycle_count` 使其终止）。返回的列表在 `_plates_simulation` 中 reshape 成 `(height,width)`：高程转 NumPy 数组、plates 转 `uint16` 数组（`plates.py:87-88`）。注释建议「乘以 2000 可粗略接近地球尺度」（`plates.py:48`），但代码没有做换算。

**两个 `ocean_level` 断点**（N3）：

1. `world_gen`（`plates.py:92-106`）接收 `ocean_level=1.0`，经 `_plates_simulation` 只写进 `GenerationParameters(num_plates, ocean_level, step)`（`plates.py:81`）；`generate_plates_simulation` 根本没接收它（`plates.py:75` 只传 `seed,width,height,num_plates,verbose`）。
2. `initialize_ocean_and_thresholds(world)` 在 `plates.py:136` 被无参调用，因此总是用函数默认的 `ocean_level=1.0`（`generation.py:103`）去 `fill_ocean`、`harmonize_ocean` 和 `sea_depth`。所以 CLI `--ocean_level`（若存在）只改动 `world.ocean_level` 元数据与 protobuf/HDF5 的 `generationData.ocean_level`，**不会改变实际海平面**。`[源码事实 + 推断]`

### 7.2 地形预处理（`generation.py`）

#### 7.2.1 `center_land`（`generation.py:22-44`）

```
y_sums = elevation.sum(axis=1); y_min = y_sums.argmin()
x_sums = elevation.sum(axis=0); x_min = x_sums.argmin()
latshift = 0
elevation = roll(roll(elevation, -y_min + latshift, axis=0), -x_min, axis=1)
plates   = roll(roll(plates,   -y_min + latshift, axis=0), -x_min, axis=1)
```
把「高程和最小（最多海洋）的行」滚到第 0 行、把「和最小的列」滚到第 0 列，即让海洋尽量靠上/靠左边界，而不是字面上的几何居中。`latshift` 恒 0（预留的纬度平移未启用）。行列分别滚动的顺序固定。

#### 7.2.2 `add_noise_to_elevation`（`generation.py:68-74`）

```
elevation += snoise2(x/freq*2, y/freq*2, octaves=8, base=seed)
# freq = 16*8 = 128 → 坐标 (x/64, y/64)，无 n_scale，无环绕混合
```
- `seed` 不是世界 seed，而是 `numpy.random.randint(0, 4096)` 的全局 RNG 随机数（`plates.py:125-127`），因此这是**全局 RNG 的第一次调用**（注释明确写「should that change, this needs to be taken care of」，`plates.py:127`）。
- 噪声输出约 `[-1,1]`，直接加到任意单位的高程上；没有 `n_scale=1024/H`，因此不同地图尺寸下噪声的像素尺度不同，且不随世界 seed 确定性变化（若库调用方不播种全局 RNG）。

#### 7.2.3 `place_oceans_at_map_borders`（`generation.py:47-65`）

```
ocean_border = int(min(30, max(width/5, height/5)))
for x in range(width):
    for i in range(ocean_border):
        place_ocean(x, i, i)                  # 顶边：因子 i/ocean_border
        place_ocean(x, height-i-1, i)         # 底边
for y in range(height):
    for i in range(ocean_border):
        place_ocean(i, y, i)                  # 左边
        place_ocean(width-i-1, y, i)          # 右边
place_ocean(x,y,i): elevation[y,x] *= i / ocean_border
```
`i=0` 时边缘整行/整列乘 0；`ocean_border` 是各边受影响的带宽（默认 512 地图上 `min(30, 102.4)=30`）。四角相交的 `ocean_border × ocean_border` 方块会被顶/底与左/右各乘一次，等效因子平方 `[推断]`。`fade_borders=False` 时（CLI `--not-fade-borders`，`cli/main.py` 生成参数）跳过此步。

#### 7.2.4 `fill_ocean`（`generation.py:77-100`）

从四条边的「高程 `≤ sea_level`」格出发，用 8 邻域 BFS（`for t in to_expand:` 边遍历边 append 的写法等价于队列）把所有与边缘连通且 `≤ sea_level` 的格标为海洋。要点：
- **不填内陆洼地**：被陆地包围、高程低于海平面的格不会变成海洋（`fill_ocean` 只从边缘出发）。
- 只按阈值判断，不参考温度/冰盖；`ocean` 是 bool 图，之后不再改变（除了侵蚀 bug 造成的高程变化不更新 ocean）。
- 返回布尔数组，赋给 `world.ocean`（`initialize_ocean_and_thresholds` 中 `world.ocean = ocean`）。

#### 7.2.5 `initialize_ocean_and_thresholds`（`generation.py:103-118`）

```
e = elevation
ocean = fill_ocean(e, ocean_level=1.0 默认)
hl = find_threshold_f(e, 0.10)          # 无 ocean 掩码！全图（含海底）top 10%
ml = find_threshold_f(e, 0.03)          # 无 ocean 掩码！全图 top 3%
e_th = [("sea", ocean_level), ("plain", hl), ("hill", ml), ("mountain", None)]
harmonize_ocean(ocean, e, ocean_level)
world.ocean = ocean
world.elevation = (e, e_th)
world.sea_depth = sea_depth(world, ocean_level)
```
高程阈值谓词（`world.py:431-488`）：

| 谓词 | 条件 | 说明 |
|---|---|---|
| `is_mountain` | 非海洋 且 `e > ml` | `ml = thresholds[2][1]`（`start_mountain_th` 同） |
| `is_low_mountain` | `is_mountain` 且 `e < ml+2.0` | 相对高度 |
| `is_high_mountain` | `is_mountain` 且 `e > ml+4.0` | 相对高度 |
| `level_of_mountain` | `e>ml ? e-ml : 0` | 未封顶 |
| `is_hill` | 非海洋 且 `hl < e < ml` | `hl = thresholds[1][1]` |
| `is_land`/`is_ocean` | `ocean` 取反/直读 | `world.py:400-405` |

命名易混：`thresholds[1]` 叫 `"plain"` 但其值是「丘陵起始高程」（top 10% 全图），`thresholds[2]` 叫 `"hill"` 但其值是「山地起始高程」（top 3% 全图）。另外由于 `find_threshold_f` 未排除海洋（N8），`hl`/`ml` 是「全图排序」的阈值，与 `temperature`/`precipitation`/`humidity` 的陆地分位口径不同；`temperature.mountain_level` 也直接用了同一个 `ml`。

#### 7.2.6 `harmonize_ocean`（`generation.py:121-136`）

```
shallow_sea = 0.85 * ocean_level
midpoint    = shallow_sea / 2          # = 0.425 * ocean_level
ocean_points = (elevation < shallow_sea) & ocean
shallow_ocean = (elevation < midpoint) & ocean_points
deep_ocean    = (elevation > midpoint) & ocean_points
elevation[shallow_ocean] = midpoint - (midpoint - elevation[shallow_ocean]) / 5
elevation[deep_ocean]    = midpoint + (elevation[deep_ocean] - midpoint) / 5
```
将 `elevation < 0.85*L` 的海洋格向 `midpoint=0.425L` 压缩 5 倍，使海底更平滑（浅海与深海分别向内收）；`0.85L ≤ e < L` 的海洋格不变。注意它改的是**网格内所有 `elevation<shallow_sea` 的海洋格**，与 `ocean_level` 有关；若将来修复 N3 让它接收自定义 `ocean_level`，`0.85`/`2`/`5` 的硬编码公式会随之缩放。

#### 7.2.7 `sea_depth`（`generation.py:144-193`）

```
next_land: -1 (初始) ; 非海洋 = 0
for dist in 0..4:
    for (y,x) with next_land == dist:
        for 8-neigh in bounds:
            if next_land[ny,nx] == -1: next_land[ny,nx] = dist + 1
factors = [0.0, 0.3, 0.5, 0.7, 0.9]
result = ocean_level - elevation
for each cell:
    if next_land > 0: result *= factors[next_land-1]
result = anti_alias(result, 10)
result = (result - min) / (max - min)
```
- `next_land` 是 Chebyshev（8 邻）到最近陆地的距离，最多算到 5；`-1` 表示离陆地 >5 格的远海。
- 距离 1..5 的海洋深度分别乘 `0, 0.3, 0.5, 0.7, 0.9`；距离 0（陆地）不乘；距离 -1（远海）不乘（乘数 1）。即近岸 1 格深度被乘 0、2 格 0.3、…、5 格 0.9，远海保持原始 `ocean_level - elevation`。
- `anti_alias(result, 10)` 后全局 min-max 到 `[0,1]`。`anti_alias` 公式（`common.py:84-134`）：每一步把当前图 `current` 做 3×3 盒式平均（循环边界）乘 `1/11` 的 9 项和，再加固定的 `(2/11)*map_in`：
  ```
  current_{t+1} = (1/11) * Σ_{3×3 邻域} current_t + (2/11) * map_in
  ```
  权重总和 `9/11 + 2/11 = 1`；`map_in` 始终是最初输入（不是上一轮的 current）。10 步相当于对原图做扩散平滑并向原图收缩。
- `common.count_neighbours(mask, radius=1)`（`common.py:137-156`）：闭合形式等价于在 `(2r+1)×(2r+1)` 窗口内求 `mask` 的和再减自身，**零填充边界**（`numpy.convolve(..., "same")`），与 `anti_alias` 的循环边界不同。它被古地图的 `_find_mountains_mask`、`_build_biome_group_masks` 使用（§8.3）。

### 7.3 九个阶段、层依赖与子种子

`generate_world`（`generation.py:208-270`）在进入前先构造 100 个子种子：

```
rng = numpy.random.RandomState(w.seed)
sub_seeds = rng.randint(0, numpy.iinfo(numpy.int32).max, size=100)
seed_dict = {
  "PrecipitationSimulation": sub_seeds[0],
  "ErosionSimulation":       sub_seeds[1],
  "WatermapSimulation":      sub_seeds[2],
  "IrrigationSimulation":    sub_seeds[3],
  "TemperatureSimulation":   sub_seeds[4],
  "HumiditySimulation":      sub_seeds[5],
  "PermeabilitySimulation":  sub_seeds[6],
  "BiomeSimulation":         sub_seeds[7],
  "IcecapSimulation":        sub_seeds[8],
  "":                        sub_seeds[99],
}
```
注意：映射顺序不是执行顺序（Temperature 第一个执行却用 `sub_seeds[4]`；Precipitation 用 `[0]`；`[99]` 映射空键，未使用）。这是 0.19.0 之后锁定的种子兼容约定（`generation.py:221` 注释「do not ever switch out the seeds here」）。`RandomState(w.seed)` 本身不碰全局 RNG。

| 阶段 | 执行行 | 实现文件 | 输入 | 输出层 | 子种子 | 是否真的使用 seed |
|---|---|---|---|---|---|---|
| 1 Temperature | `:235` | `simulations/temperature.py:12-95` | elevation, ocean, 高程 `ml` | `temperature` (LayerWithThresholds) | `[4]` | 是：`RandomState(seed)` → base、日距、倾角 |
| 2 Precipitation | `:237` | `simulations/precipitation.py:15-109` | temperature, gamma_curve, curve_offset | `precipitation` (LayerWithThresholds) | `[0]` | 是：`RandomState(seed)` → base |
| 3 Erosion | `:241` | `simulations/erosion.py:37-73` | elevation, precipitation, ocean, mountain 阈值 | 就地改 `elevation`；`river_map`、`lake_map` | `[1]` | 否（`execute` 未用 seed） |
| 4 Watermap | `:245` | `simulations/hydrology.py:11-80` | elevation (已侵蚀), ocean, precipitation, 全局 RNG | `watermap` (LayerWithThresholds) | `[2]` | 否（但 assert seed；实际用全局 RNG） |
| 5 Irrigation | `:248` | `simulations/irrigation.py` | watermap, ocean | `irrigation` (Layer) | `[3]` | 否（结果恒 0，Part 1 N1） |
| 6 Humidity | `:249` | `simulations/humidity.py` | precipitation, irrigation | `humidity` (LayerWithQuantiles) | `[5]` | 否（仅 assert） |
| 7 Permeability | `:251` | `simulations/permeability.py` | width, height | `permeability` (LayerWithThresholds) | `[6]` | 是：`RandomState(seed)` → base |
| 8 Biome | `:253` | `simulations/biome.py` | ocean, temperature, humidity | `biome` (object ndarray 存字符串) | `[7]` | 否（仅 assert） |
| 9 Icecap | `:268` | `simulations/icecap.py` | temperature, ocean | `icecap` (ndarray) | `[8]` | 是：`RandomState(seed)` → 每格 `rand()` |

`generate_world` 的两个提前返回：
- `if not step.include_precipitations: return w`（`:212-213`）：连 Temperature/Precipitation 都不跑（step 名为 "plates" 时 `include_precipitations` 仍为 True，见下）。
- `if not step.include_erosion: return w`（`:239-240`）：跑完 Temperature+Precipitation 后返回（对应 `step="precipitations"`）。
`include_biome` 与 `include_plates` 在 `generate_world` 中**从未被读取**；`is_applicable()` 也从未被调用。

**`Step` 的真值表**（`step.py:7-53`）：

| 构造 | `include_plates` | `include_precipitations` | `include_erosion` | `include_biome` | 实际效果 |
|---|---|---|---|---|---|
| `Step("full")`（`full()`） | True（`__init__` 默认） | True | True | True | 跑全部 9 阶段 |
| `Step("precipitations")` | True | True | False | False | 只跑 Temperature+Precipitation，然后返回 |
| `Step("plates")` | True | True | True | True | **与 full 完全相同**（`step.py:42-50` 三个标志都置 True，bug） |
| 未知名 | — | — | — | — | `get_by_name` 抛异常 |

CLI 侧 `check_step`/`step.include_biome` 只影响是否绘制 `_biome.png`（`cli/main.py:105-108`），不阻止 Biome 阶段运行。`Step.__eq__` 比较 `__dict__`，因此 `Step.plates() == Step.full()` 为 True（只是名字不同，不进入比较）。

### 7.4 全局 RNG 调用序列审计

WorldEngine 混用「局部 `RandomState`」与「全局 `numpy.random`」。对 CLI 默认 `worldengine world` 流程，全局 RNG 的调用序列是：

| 顺序 | 位置 | 调用 | 次数 | 备注 |
|---|---|---|---|---|
| 0 | `cli/main.py:568-569` | 若未指定 `-s`：`numpy.random.randint(0, 65535)` 选 seed | 1 | 发生在 `seed()` **之前**，使用进程启动时的默认状态 |
| 1 | `cli/main.py:570` | `numpy.random.seed(seed)` | — | 播种全局状态 |
| 2 | `plates.py:125-127` | `numpy.random.randint(0, 4096)` 作为高程噪声 base | 1 | 注释称这是「第一次调用全局 RNG」 |
| 3 | `hydrology.py:67` → `world.py:394-396` | `world.random_land(20000)` 内部 20000 次 `numpy.random.randint(0, len(land_indices))` | 20000 | 在 Watermap 阶段；每次抽取一个陆地索引（x、y 成对写回） |
| 4 | `draw.py:389` | `draw_satellite` 的 `RandomState(...)` | 局部 | 不是全局（需看参数是否 world.seed；作为局部 RNG 使用） |
| 5 | `drawing_functions.py:369` | `draw_ancientmap` 的 `RandomState(world.seed)` | 局部 | 每张古地图独立 |
| 6 | `drawing_functions.py:326` | `_dynamic_draw_a_mountain` 里的全局 `numpy.random.randint` | 局部 | 该函数带 TODO，当前古地图走 `_draw_a_mountain`，不调用它 |

结论：
- **`world_gen` 不是纯函数**：即使传入相同 `seed`/参数，只要调用方没有把全局 RNG 置于 `seed = world.seed` 的状态，`add_noise_to_elevation` 的 base 与全部 20000 个雨滴起点都会不同，世界也会不同。库文档/测试通过 `numpy.random.seed(...)` 规避（`tests/data/data_generator.py:17-20`；`tests/simulation_test.py:22-50`）。`[源码事实 + 推断]`
- `Temperature/Precipitation/Permeability/Icecap` 的局部 `RandomState(seed)` 与全局 RNG 隔离，这四层在同 `world.seed` 下稳定；`Erosion/Irrigation/Humidity/Biome` 不用 seed；`Watermap` 依赖全局 RNG。
- 若自研保留「子种子表」，必须同时锁定每个阶段的子种子索引与全局 RNG 的调用次数/顺序，否则重排阶段会无意中改变世界；更稳妥的是彻底去全局化（§10）。

---

## 8. 存档（protobuf / HDF5）与绘图

### 8.1 Protobuf 存档（`World.proto` + `model/world.py`）

`worldengine/World.proto` 是 proto2 schema；`World.protobuf_serialize()` 调 `_to_protobuf_world()` 再 `SerializeToString()`（`world.py:131-133`）。表字段 1–36：

| 字段号 | 名称 | 类型 | 必填？ | 对应层/元数据 | 行号（world.py） |
|---|---|---|---|---|---|
| 1 | `worldengine_tag` | int32 | required | 固定 `1466918254`（`"Woen"` = `0x576F656E`） | `:207-209,219` |
| 2 | `worldengine_version` | int32 | required | `major*256^3 + minor*256^2 + patch*256`；0.20.0 → `1310720` | `:211-214,220` |
| 3 | `name` | string | required | 世界名 | `:222` |
| 4/5 | `width`/`height` | int32 | required | 尺寸 | `:223-224` |
| 6 | `heightMapData` | DoubleMatrix | required | `elevation.data` | `:232` |
| 7/8/9 | `heightMapTh_sea/plain/hill` | double | required | 高程 3 个阈值 | `:233-235` |
| 10 | `plates` | IntegerMatrix | required | 板块 id | `:238` |
| 11 | `ocean` | BooleanMatrix | required | 海洋掩码 | `:241` |
| 12 | `sea_depth` | DoubleMatrix | required | 海深（归一化 0..1） | `:242` |
| 13 | `biome` | IntegerMatrix | optional | biome 名→排序索引 | `:244-245` |
| 14 | `humidity` | DoubleMatrixWithQuantiles | optional | 湿度数据 + 7 个 quantile（key 为 int） | `:247-248` |
| 15 | `irrigation` | DoubleMatrix | optional | 灌溉层 | `:250-251` |
| 16/17/18 | `permeabilityData` / `permeability_low` / `permeability_med` | DoubleMatrix / double / double | optional | 渗透率 | `:253-256` |
| 19/20/21/22 | `watermapData` / `watermap_creek` / `watermap_river` / `watermap_mainriver` | DoubleMatrix + 3 double | optional | 水文 + 3 阈值 | `:258-262` |
| 23/24/25 | `precipitationData` / `precipitation_low` / `precipitation_med` | DoubleMatrix + 2 double | optional | 降水 + 2 阈值 | `:270-273` |
| 26–32 | `temperatureData` / `temperature_polar`…`temperature_subtropical` | DoubleMatrix + 6 double | optional | 温度 + 6 阈值 | `:275-282` |
| 33 | `generationData` | GenerationData | optional | seed / n_plates / ocean_level / step | `:226-229` |
| 34 | `lakemap` | DoubleMatrix | optional | 湖泊标记 | `:264-265` |
| 35 | `rivermap` | DoubleMatrix | optional | 河流流量图 | `:267-268` |
| 36 | `icecap` | DoubleMatrix | optional | 冰盖厚度 | `:284-285` |

辅助消息：
- `DoubleRow/BooleanRow/IntegerRow/ByteRow` 与对应 `*Matrix`（`World.proto:6-32`）；`ByteRow` 定义但未使用。
- `DoubleQuantile { required int32 key; required double value; }`（`:34-37`）；`DoubleMatrixWithQuantiles { repeated DoubleQuantile quantiles; repeated DoubleRow rows; }`（`:39-42`）。
- `GenerationData`（`:44-49`）：`optional int32 seed=1; optional int32 n_plates=2; optional float ocean_level=3; optional string step=4;`。`seed` 是 int32（CLI 限制 uint16，`cli/main.py:563-567`）。

读写细节：
- `_to_protobuf_matrix`（`world.py:151-166`）：对 `biome` 会 `numpy.vectorize(biome_name_to_index)`（每格调用一次 `biome_name_to_index`，而后者每次 `sorted(41 个键)`，Part 1 N12）；其余矩阵直接 `row.tolist()` 扩展。`p_row.cells.extend(row.tolist())` 依赖 NumPy 标量到 Python 的隐式兼容（注释 `:160-165`）。
- `_to_protobuf_quantiles`：`entry.key = int(k)`（把 `"12"` 等字符串键转 int）；`_from_protobuf_quantiles`：`str(p_quantile.key)` 还原。
- **CLI 加载**：`__load_world`/`__get_tag__`（`cli/main.py:196-255`）读文件首字节与 varint tag 并与 `World.worldengine_tag()` 比较；只支持 protobuf（`worldengine/version.py` 版本字符串参与 version hash）；`__get_last_byte__` 定义在 `cli/main.py:196-203` 但未被调用（死代码）。HDF5 不走 CLI 加载。
- **不持久化的参数**：`World.temps`、`World.humids`、`World.gamma_curve`、`World.curve_offset`、`fade_borders`（`world_gen` 参数）、PyPlatec 的 `sea_level/erosion_period/folding_ratio/aggr_overlap_*/cycle_count`、`Biome` 注册表顺序本身。`_from_protobuf_world` 重建 `World` 时用构造器默认值（`world.py:289-300`：`World(name, size, seed, GenerationParameters(...))`，未传 temps/humids/gamma/offset），因此加载后的世界虽然用存储的阈值/quantiles 做分类（`is_temperature_*`/`is_humidity_*` 读层内阈值），但重新以相同参数生成、或绘制 scatter 时读取的 `gamma_curve` 等已回退默认值。`[源码事实 + 推断]`
- **biome 索引的稳定性**：索引来自 `sorted(_BiomeMetaclass.biomes.keys())`（`biome.py:271-284`）；新增/删除/改名一个 `Biome` 子类会重排全部索引，旧 `.world` 的相对索引就会错位。`tests/biome_test.py:35-110` 锁定了当前 41 个名字与 0..40 索引；没有单独的 schema 版本号保护 biome 表。
- **意图落空**：`World.from_dict`（`world.py:122-129`）未被任何代码调用；`protobuf_to_file`、`open_protobuf` 是便捷 API。

### 8.2 HDF5 存档（`hdf5_serialization.py`）

依赖可选的 `h5py`；`save_world_to_hdf5(world, filename)`（`:9-109`）创建如下结构：

| 组 / 数据集 | dtype | 写入行 | 备注 |
|---|---|---|---|
| `general/worldengine_version` | 字符串 | `:13` | 只写不读（load 没读取它） |
| `general/name`, `width`, `height` | 字符串/int | `:14-16` | |
| `elevation/data` | float64 | `:23-24` | `write_direct` |
| `elevation/thresholds/sea,plain,hill` | 属性 | `:19-22` | |
| `plates` | uint16 | `:26-27` | |
| `ocean` | bool | `:29-30` | |
| `sea_depth` | float64 | `:32-33` | |
| `biome` | uint16 | `:36-39` | 逐格 `biome_name_to_index`（N12） |
| `humidity/quantiles/{key}` + `humidity/data` | float64 | `:41-47` | quantile key 作组内名称 |
| `irrigation` | float64 | `:49-51` | |
| `permeability/data` + `permeability/thresholds/low,med` | float64 | `:53-59` | |
| `watermap/data` + `watermap/thresholds/creek,river,mainriver` | float64 | `:61-68` | |
| `precipitation/data` + `thresholds/low,med` | float64 | `:70-76` | |
| `temperature/data` + `thresholds/{polar..subtropical}` | float64 | `:78-89` | |
| `icecap` | float64 | `:91-93` | |
| `lake_map`, `river_map` | float64 | `:95-101` | |
| `generation_params/{seed,n_plates,ocean_level,step}` | int/字符串 | `:103-107` | |

加载函数名为 `load_world_to_hdf5(filename)`（`:123-227`，命名语义反了，应为 *load_world_from_hdf5*），仓库内没有调用点，CLI 也不识别 HDF5 输入；函数用 `World(...)` 默认气候参数重建（`:126-139`），与 protobuf 同样丢失 `temps/humids/gamma_curve/curve_offset`；`general/worldengine_version` 不读取；`_from_hdf5_quantiles` 用 `p_quantile.title()`（对数字字符串无影响，`:112-116`）。HDF5 的 `--hdf5` 只影响保存路径（`cli/main.py:579-581,82-86`），后续 `ancient_map`/`info` 如果只支持 protobuf 就无法读回 HDF5 `[推断]`。

### 8.3 绘图子系统（`draw.py`、`drawing_functions.py`、`image_io.py`、`imex`）

#### 8.3.1 基础与常量

- `image_io.PNGWriter`（`image_io.py:32-269`）封装 `pypng`：`rgba_from_dimensions`/`grayscale_from_array` 等构造器、`set_pixel(x,y,(r,g,b,a))`（写入 `array[y,x]`）、`complete()` 落盘；`scale_to_range=True` 会把数组缩到 `2^bitdepth-1`；不依赖 PIL。`PNGReader`（`:272-296`）读出 RGBA 数组供测试比较。
- `draw.py:10-46` 的卫星图常量表：

| 常量 | 值 | 位置 | 用途 |
|---|---|---|---|
| `NOISE_RANGE` | `15` | `:12` | 每像素随机噪声幅度 ±15 |
| `HIGH_MOUNTAIN_ELEV` | `215` | `:16` | 归一化高程阈值（0–255） |
| `MOUNTAIN_ELEV` | `175` | `:17` | 同上 |
| `HIGH_HILL_ELEV` | `160` | `:18` | 同上 |
| `HILL_ELEV` | `145` | `:19` | 同上 |
| `HIGH_MOUNTAIN_NOISE_MODIFIER` | `(10,6,10)` | `:24` | 高程 >215 的 RGB 加项 |
| `MOUNTAIN_NOISE_MODIFIER` | `(-4,-12,-4)` | `:25` | >175 |
| `HIGH_HILL_NOISE_MODIFIER` | `(-3,-10,-3)` | `:26` | >160 |
| `HILL_NOISE_MODIFIER` | `(-2,-6,-2)` | `:27` | >145 |
| `MOUNTAIN_COLOR` | `(50,57,28)` | `:32` | 高山混色 |
| `RIVER_COLOR_CHANGE` | `(-12,-12,4)` | `:35` | 河格 RGB 偏移 |
| `LAKE_COLOR_CHANGE` | `(-12,-12,10)` | `:36` | 湖格 RGB 偏移 |
| `BASE_ELEVATION_INTENSITY_MODIFIER` | `10` | `:40` | 归一化高程 /10 加到颜色 |
| `SAT_SHADOW_SIZE` | `5` | `:43` | 阴影比较的平均窗口 |
| `SAT_SHADOW_DISTANCE_MULTIPLIER` | `9` | `:46` | 阴影高差放大 |

#### 8.3.2 绘图函数一览

| 函数 | 位置 | 输入/前置层 | 说明 |
|---|---|---|---|
| `_elevation_color`/`elevation_color` | `draw.py:150-218` | elevation, sea_level | 分段高程配色（`color_step=1.5`、分带颜色表 51-146） |
| `draw_simple_elevation` | `:327-359` | elevation, ocean, sea_level | 陆地按高度 1..12 着色、海洋按海深/高程归一化；CLI 默认 `_elevation.png` |
| `draw_riversmap` | `:361-370` | `river_map` | 按 river_map>0 上色；CLI `-r` |
| `draw_grayscale_heightmap` | `:372-378` | elevation | 灰度归一化；CLI `--gs` |
| `draw_satellite` | `:380-495` | elevation, biome, ocean, sea_depth, river_map, lake_map, icecap | 卫星图：biome 色 + 噪声与高程修饰、冰盖覆盖、河/湖偏移、5×5 窗口山影；要求完整管线 |
| `draw_elevation` | `:497-532` | elevation, ocean | 带阴影地形图（对角线比较） |
| `draw_ocean` | `:533-543` | ocean | 二值海陆图；CLI 总是生成 `_ocean.png` |
| `draw_precipitation` | `:544-578` | 彩色：`humidity`；灰度：`precipitation` | 见下方 FIXME 与 bug |
| `draw_world` | `:581-592` | biome, sea_depth | 群系/海深综合图（`biome_at` 逐格实例化对象，慢） |
| `draw_temperature_levels` | `:595-628` | temperature 阈值/数据 | 彩色 7 带或灰度；灰度分支有 bug |
| `draw_biome` | `:630-639` | biome | 按 `_biome_colors` 上色 |
| `draw_scatter_plot` | `:642-755` | 全气候层 + temps/humids | 512×512 的 Holdridge 散点图：灰格、阈值线、gamma 曲线、群系散点 |
| `draw_ancientmap`（在 `drawing_functions.py`） | `drawing_functions.py:358-543` | biome, elevation, ocean, river_map, lake_map, icecap | 羊皮纸风古地图：群系图案、山脉/冰川图章、河流；`resize_factor` 可放大 |
| `draw_rivers_on_image` | `drawing_functions.py:40-52` | river_map | 古地图上的河线 |
| `_find_mountains_mask` | `:60-76` | elevation, ocean, 阈值 | `elev > mountain_level` 且非海洋，`count_neighbours(...,3)` ≥32（7×7 窗口 48 邻格中至少 32），再 /4 作为图章尺寸 |
| `_build_biome_group_masks` | `:79-98` | biome, `BiomeGroup` 子类 | 13 个群组分组的掩码；`count_neighbours(...,1)` ≥5（8 邻中至少 5）才保留 |
| `_dynamic_draw_a_mountain` | `:286-332` | — | 带 TODO 的动态山图章，**当前未被古地图调用**，使用全局 `numpy.random`（`:326`） |
| `_draw_a_mountain` | `:335-355` | — | 静态山图章（实际使用） |
| 各群系图案 `_draw_*` | `:101-283` | — | 森林/沙漠/热带等像素图章（`_draw_forest_pattern1/2` 等） |
| `_on_file` 系列 | `draw.py:763-849` | 对应图层 | 创建 PNGWriter 并调用绘制函数；`draw_ancientmap_on_file` 传入 `resize_factor`、`sea_color` 等 |

CLI 的默认生成图（`cli/main.py:92-113`）：总是 `_ocean.png` 与 `_elevation.png`；`include_precipitations` 时额外 `_precipitation.png` 与 `_temperature.png`；`include_biome` 时 `_biome.png`。`--scatter/--sat/--ice/-r/--gs/--bw` 由 `cli/main.py` 的 generate 分组参数控制（`cli/main.py:383-439`）。

#### 8.3.3 绘图已知缺陷（静态）

1. **`draw_precipitation` 的 FIXME**（`draw.py:545`）：彩色模式实际绘制的是 **humidity** 的 8 级（`:563-578` 调用 `world.is_humidity_superarid` … `is_humidity_superhumid`），不是降水。结合 Part 1 的 `humidity = precipitation/4` 推导，彩色图与「降水分位图」在分级上等价，所以视觉上「凑巧」像降水，但若修复灌溉/修改湿度权重，这张图就会变成湿度图而非降水图。
2. **`draw_precipitation` 灰度分支崩溃**（`draw.py:550,551,555`）：`world.precipitation["data"]`，但 `World.precipitation` 是返回 ndarray 的 property（`world.py:757-759`）；ndarray 用字符串索引会 `IndexError`。`--bw` 情况下 `generate_world` 必撞 `draw_precipitation_on_file(... black_and_white=True)`（`cli/main.py:99`）。
3. **`draw_temperature_levels` 灰度分支同样崩溃**（`draw.py:605`，`world.temperature["data"]` vs ndarray property `world.py:805-807`）。
4. **`-t precipitations` 走 CLI 默认输出会崩溃**：该 step 只跑 Temperature+Precipitation（`generation.py:239-240`），没有 `humidity` 层；但 `generate_world` 在 `step.include_precipitations` 时会调用 `draw_precipitation_on_file`（`cli/main.py:97-99`），其彩色分支调用 `world.is_humidity_*` → `self.layers["humidity"]` 不存在 → `KeyError`；灰度分支则先撞上面第 2 点。`[推断]`
5. **`World.contains_stream/creek/river/main_river` 与 `watermap_at` 的同类 bug**（`world.py:637-654`）：`self.watermap["data"]`/`["thresholds"]`，但 `watermap` property 返回 ndarray（`world.py:839-841`），且 `LayerWithThresholds` 的 `thresholds` 也不是字典。全仓没有调用者，属于「一调用就炸」的潜伏 API。
6. `draw_world` 用 `world.biome_at` 逐格 `Biome.by_name` 实例化对象（`biome.py:27-30`），在大图上非常慢；CLI 默认不调用它。
7. `_dynamic_draw_a_mountain` 的 TODO + 全局 RNG（`drawing_functions.py:286-332`）：若以后接入古地图，会破坏「同 seed 同图」的确定性，除非像 `draw_satellite`/`draw_ancientmap` 那样改用 `RandomState(world.seed)`。
8. 古地图要求完整层（biome、river_map、lake_map、icecap 等）；对 `-t precipitations` 生成的世界绘制古地图会缺层 `[推断]`。
9. `draw_satellite` 在 `draw.py:389-391` 用 `numpy.random.RandomState(world.seed)` 建局部 RNG（注释明说为了测试可复现）；`draw_ancientmap` 同样用 `RandomState(world.seed)`（`drawing_functions.py:369`）。只有未启用的 `_dynamic_draw_a_mountain` 例外。
10. **散点图**（`draw.py:642-755`）：横轴湿度（mask 海洋后 min-max），纵轴温度（mask 海洋后 min-max）；灰格来自 `h_values=["62","50","37","25","12"]` 与 `t_values=[0,1,2,3,5]` 的阈值对；黑线是 6 个温度阈值与 7 个湿度分位；红曲线用 `world.gamma_curve`/`world.curve_offset`。加载的 `.world` 丢失了 gamma 参数，所以加载后重绘的散射图曲线会回退默认值 `[源码事实 + 推断]`。

### 8.4 GDAL 导出（`worldengine/imex/__init__.py:1-167`）

可选依赖 GDAL。`export(world, args)`（`:52-167`）把高程层导出为 ENVI/GeoTIFF 等：先按 `args` 的 datatype/bpp 用 `gdal_mapper`（`:35-49`）选数据类型，写临时 ENVI（`.hdr`/`.img`），再用 `gdal.Translate` 处理尺寸/缩放到输出格式（`CreateCopy("%s-%d.%s" % (path, bpp, export_filetype))`）。输出路径为 `f"{output_dir}/{world.name}_elevation"` 衍生（`:118-167`）；支持 `subset`、`scale`、`normalize`。这是 CLI `export` 子命令的实现；不影响生成链。

---

## 9. 关键数据结构字段表

### 9.1 `World`（`worldengine/model/world.py`）

| 字段 | 类型 | 初始来源 | 行号 | 说明 |
|---|---|---|---|---|
| `name` | str | 构造器 | `:92` | 世界名/种子名 |
| `size` | `Size(width,height)` | 构造器 | `:93` | 尺寸对象 |
| `seed` | int | 构造器 | `:94` | 世界 seed（子种子父 RNG 的种子） |
| `temps` | list[6] float | 构造器默认/CLI | `:95` | 温度 6 个自上而下分位；**不持久化** |
| `humids` | list[7] float | 构造器默认/CLI | `:96` | 湿度 7 个自下而上分位；**不持久化** |
| `gamma_curve` | float | 构造器默认 1.25 | `:97` | 降水温度调制指数；**不持久化** |
| `curve_offset` | float | 构造器默认 0.2 | `:98` | 降水曲线补偿；**不持久化** |
| `generation_params` | `GenerationParameters` | 构造器 | `:100` | 元数据（含 step） |
| `layers` | dict[str, Layer] | `__init__` 置空 | `:102` | 所有栅格层 |
| `width`/`height` | int（已废弃别名） | `size.width/height` | `:104-106` | 兼容旧 API |
| `n_plates`/`step`/`ocean_level` | 已废弃别名 | `generation_params.*` | `:107-109` | 只读元数据 |

`Size`（`world.py:10-19`）：`width,height`；`GenerationParameters`（`:22-32`）：`n_plates, ocean_level, step`。

`Layer` 家族（`world.py:35-73`）：

| 类 | 字段 | 额外方法 | 用于哪些层 |
|---|---|---|---|
| `Layer` | `data: ndarray` | `min()`、`max()`、`__eq__`（`_equal`） | `ocean`、`sea_depth`、`plates`、`irrigation`、`icecap`、river_map/lake_map 等 |
| `LayerWithThresholds(Layer)` | `data`、`thresholds: list[(name, float|None)]` | 同上 | `elevation`、`temperature`、`precipitation`、`permeability`、`watermap`（实际 `watermap` 用 dict? 见下） |
| `LayerWithQuantiles(Layer)` | `data`、`quantiles: dict[str,float]` | 同上 | `humidity` |

注意 `watermap` 的阈值是 **dict**（`{"creek":…, "river":…, "main river":…}`，`hydrology.py:76-79`），`irrigation`/`icecap`/`biome` 等是纯 `Layer` 或裸 ndarray；`world.watermap` property 返回 `.data`（`world.py:839-841`），`world.has_watermap()` 等存在性检查在 `world.py:884-915`。

### 9.2 图层键一览

| `layers` 键 | 包装 | dtype | 生产者 | 主要消费者 | protobuf 字段 | HDF5 路径 |
|---|---|---|---|---|---|---|
| `elevation` | LayerWithThresholds | float64 | plates/预处理/侵蚀修改 | 温度、降水归一?（否）、侵蚀、水文、群系?（否）、绘图、古地图 | 6–9 | `elevation/data` + thresholds |
| `plates` | Layer | uint16 | PyPlatec | 绘图/serialization | 10 | `plates` |
| `ocean` | Layer | bool | `fill_ocean` | 温度阈值、湿度阈值、水文、冰盖、群系、绘图 | 11 | `ocean` |
| `sea_depth` | Layer | float64 | `sea_depth()` | 绘图 | 12 | `sea_depth` |
| `temperature` | LayerWithThresholds | float64 | TemperatureSimulation | 降水、群系、冰盖、散点/绘图 | 26–32 | `temperature/*` |
| `precipitation` | LayerWithThresholds | float64 | PrecipitationSimulation | 侵蚀（有符号）、水文（>0 过滤）、湿度、绘图 | 23–25 | `precipitation/*` |
| `biome` | object ndarray/Layer | object（字符串） | BiomeSimulation | 群系图、古地图、`biome_at`、scatter | 13（整数索引） | `biome`（uint16） |
| `irrigation` | Layer | float64 | IrrigationSimulation（恒 0） | 湿度（恒 0） | 15 | `irrigation` |
| `humidity` | LayerWithQuantiles | float64 | HumiditySimulation | 群系、散点、绘图（`draw_precipitation` 彩色） | 14 | `humidity/*` |
| `permeability` | LayerWithThresholds | float64 | PermeabilitySimulation | 无（仅 info/存档） | 16–18 | `permeability/*` |
| `watermap` | LayerWithThresholds（阈值 dict） | float64 | WatermapSimulation | 仅存档/绘图/潜在 API（innactive） | 19–22 | `watermap/*` |
| `river_map` | Layer | float64 | ErosionSimulation | `draw_riversmap`、古地图 | 35（`rivermap`） | `river_map` |
| `lake_map` | Layer | float64 | ErosionSimulation | 古地图/绘图 | 34（`lakemap`） | `lake_map` |
| `icecap` | Layer | float64 | IcecapSimulation | `draw_satellite`、古地图（is_iceland 用的是群系） | 36 | `icecap` |

（`world.rivermap`/`world.lakemap` 是 setter/getter，实际层键为 `river_map`/`lake_map`；如需精确确认 setter 行号见 `world.py:727-760` 附近的属性定义。）

### 9.3 阈值/分位语义总表

| 层 | 阈值结构 | 默认值/来源 | 比较方向 | 备注 |
|---|---|---|---|---|
| elevation | `[("sea",L),("plain",hl),("hill",ml),("mountain",None)]` | `L=1.0`, `hl=find(0.10)`（全图）, `ml=find(0.03)`（全图） | `is_hill`: `hl<e<ml`；`is_mountain`: `e>ml` | 未排除海洋（N8） |
| temperature | 6 个阈值 + `tropical=None` | `find(t, temps[i], ocean)` | `polar: t<th0`；`alpine: th1>t≥th0`；…；`tropical: t≥th5` | 陆地分位；`temps` 自上而下 |
| precipitation | `low=find(0.75, ocean)`, `med=find(0.30, ocean)`, `hig=None` | `precipitation.py:20-24` | 无下游消费者 | 仅存档/显示 |
| watermap | dict `creek=find(0.05)`, `river=find(0.02)`, `main river=find(0.007)` | `hydrology.py:76-79` | `v≥t_main` 主干河；`t_river≤v<t_main` 河；`t_creek≤v<t_river` 溪 | 陆地分位；`contains_*` 目前坏 |
| humidity | dict `key→value`（7 个） | `humids[6..0]` 映射到 `"12".."87"`：`q["12"]=find(0.002)`, `q["25"]=find(0.014)`, `q["37"]=find(0.073)`, `q["50"]=find(0.236)`, `q["62"]=find(0.507)`, `q["75"]=find(0.778)`, `q["87"]=find(0.941)` | `superarid: <q87`；`perarid: q75>h≥q87`；…；`superhumid: ≥q12` | 键名反向；因 irrigation=0 等价于降水分位/4 |
| permeability | `low=find(0.75)`, `med=find(0.25)` | `permeability.py:15-19` | 无人使用 | 惰性层 |

### 9.4 噪声与通用函数参数

| 项目 | 参数/公式 | 位置 |
|---|---|---|
| `snoise2` 签名 | `snoise2(x, y, octaves=1, persistence=0.5, lacunarity=2.0, base=0.0)` | `simplex.py:76` |
| 单层 `_noise2` | `s=F2*(x+y)`; `F2=0.3660254`; `G2=0.211324865`; 三顶点贡献 × 70.0 | `simplex.py:32-67` |
| 分形归一 | `total = Σ amp_k * noise(x*freq_k + z, y*freq_k + z)`；`z=float32(base)`；`amp_k=0.5^k`；返回 `total / amp_max`；float32 | `simplex.py:85-98` |
| `anti_alias(map_in, steps)` | 每步 `current = (1/11)*box3x3(current) + (2/11)*map_in`（循环边界） | `common.py:84-134` |
| `count_neighbours(mask, radius)` | `(2r+1)²` 窗口内 `mask` 求和减自身；零填充边界；等价于对 `mask*f` 做两次长度 f、权重 `-1/√f` 的卷积后减 mask | `common.py:137-156` |
| `find_threshold_f(data, p, ocean, max=1000, mindist=0.005)` | 二分；`count(e)=count(data>e)`（非掩码）；目标 `all_land*p`；约 19 次全图统计 | `basic.py:47-85` |

### 9.5 `World.proto` 字段与 `GenerationData`（速查）

已在 §8.1 表列出 1–36；补充：`GenerationData` 的 `seed` 是 int32（CLI seed 实际限制 `uint16`，`cli/main.py:563-567`）、`ocean_level` 是 float（存储 CLI 元数据，不参与实际海平面，N3）；`step` 是字符串（`"full"`/`"precipitations"`/`"plates"`）。`DoubleMatrixWithQuantiles` 只用于 humidity；其他阈值直接列成独立字段。

---

## 10. 可迁移到自研 WorldBox-like 的科学化生成配方

下面给出「保留 WorldEngine 的轻量确定性 + 补齐其物理因果」的迭代方案。目标不是复刻一整套 GCM，而是在可接受的离线/半离线代价下，让温度、降水、湿度、水文、群系之间具有可解释的因果关系，并为每层保存参数与阈值。伪代码为建议设计，不是 WorldEngine 现有功能的描述。

### 10.1 总原则

1. **参数外置 + 版本化**：所有常量（分位带、gamma、风速、蒸发、侵蚀系数、`lapse_rate` 等）进 JSON/配置文件；存档写入 `config_version`、`seed`、每阶段子种子与阈值。避免 WorldEngine 把 `temps/humids/gamma/offset` 写死在构造器默认值且不持久化的问题。
2. **RNG 全隔离**：用 `numpy.random.SeedSequence(seed).spawn(n_stages)` 或 `hash(seed, stage_name, "v1")` 派生每阶段 RNG；禁止全局 `numpy.random`。为每阶段记录派生索引，并在升级版式时更换 `v` 后缀。WorldEngine 的教训是 `add_noise_to_elevation` 和 `watermap` 偷偷消费全局 RNG。
3. **同一「海平面」变量贯穿**：`sea_level` 只定义一次（高程单位或米），用于地形、阈值、海深、冰盖、绘图；不要把 C 库的 `sea_level=0.65` 与 Python 的 `ocean_level=1.0` 分开（N3）。
4. **分位阈值按陆地掩码统计**：`find_threshold_f` 一律传 `ocean`；或者用固定物理阈值（°C、mm、m）替代分位，分位只作为可选的风格参数。
5. **输出有符号检查**：降水必须非负；任何「湿度=降水-灌溉」的权重/符号先做单位测试（参考 WorldEngine 的 irrigation≡0 退化）。
6. **数据驱动群系表**：7×8 或更细的生命带表放 JSON，用 `uint8` 稳定 ID（不是字符串对象数组）；新增群系不改旧 ID；存档附 `biome_table_version`。
7. **每一层都有消费者或删除**：WorldEngine 的 `permeability` 无消费者、`irrigation` 恒 0、`lake_map` 只是 0.1 标记；自研不要把「预留层」留在主链里白算。

### 10.2 推荐管线（离线生成，tick 层只读）

```
Stage 0  Config & seeds      (JSON config, SeedSequence spawn)
Stage 1  Terrain base        (plates or noise; ocean fill; thresholds; sea depth)
Stage 2  Temperature         (lat + insolation proxy + lapse + optional currents; absolute or quantile)
Stage 3  Moisture transport  (wind belts + evaporation + orographic lift + rain shadow)
Stage 4  Hydrology routing   (priority-flood fill, D8/D∞, accumulation, lakes)
Stage 5  Erosion (optional)  (stream power + hillslope diffusion, N iterations)
Stage 6  Humidity/soil       (effective moisture, distance-to-water, optional permeability)
Stage 7  Biomes & ice        (data-driven Holdridge table, ice from T + ocean)
Stage 8  Persistence         (all params + thresholds + sub-seeds + table version)
```

#### Stage 1 地形

```
raw = platec_or_voronoi_or_fbm(seed1)
raw = warp_fbm(raw, amp, freq, seed1a)                 # 可选 domain warp
raw = (raw - raw.min())/(raw.max()-raw.min())          # 或保留物理单位
if use_plates:
    ocean = fill_ocean_connected(raw, sea_level)        # 从边界 BFS，仅连通海洋
    raw = harmonize_coast(raw, ocean, sea_level)        # 压缩近岸深度
else:
    ocean = connected_flood(raw <= sea_level)
sea_depth = normalized_depth(raw, ocean, sea_level)     # 距离变换 + 可选平滑
hl = quantile_threshold(raw, fraction=hill_frac, mask=~ocean)   # 只算陆地
ml = quantile_threshold(raw, fraction=mountain_frac, mask=~ocean)
```

参数表（建议起点）：`width=height=512/1024`；`land_fraction=0.35–0.45`（`sea_level` 取高程分位的 `1-land_fraction`）；`num_plates=8–12`；`mountain_frac=0.05–0.10`、`hill_frac=0.20–0.30`（陆地分位）；`fade_border_width=min(32, W/16)`。若复用 PyPlatec：显式传 `sea_level` 并让它与 `world.sea_level` 同一值/量纲，记录所有 C 参数到存档 `platec_params`。

#### Stage 2 温度（物理化模板）

```
lat = (y + 0.5)/H * 180 - 90                           # -90..90
hour_angle_proxy = cos(radians(lat - axial_tilt_deg))  # 0..1 的太阳高度代理
L = clip(hour_angle_proxy, 0, 1)                       # 极夜为 0
T_surface_sea = T_pole + (T_eq - T_pole) * L**p        # 例：T_eq=28°C, T_pole=-25°C, p=1.5
T = T_surface_sea - lapse_rate * max(0, elev_m - sea_m) / 1000.0
T += temp_noise_amp * fbm(x*freq, y*freq, octaves, seed2)
# 可选：洋流/海温（暖流 +2~4°C，寒流 -2~4°C）、大陆度（远离海岸的季节振幅）
```

参数表：`T_eq=27–29°C`、`T_pole=-30~-20°C`、`lapse_rate=5.5–6.5°C/km`、`axial_tilt_deg=10–25`（不同物种/气候可调）、`temp_noise_amp=1–3°C`；分位模式则令 `temps` 为陆地带占比，但注意分位阈值会吸收任何全局温度缩放（WorldEngine 的 `distance_to_sun` 教训）。温度带的 `is_temperature_*` 谓词在绝对 °C 模式下用固定断点（例如 polar < -5°C、alpine 等按需求），便于跨世界比较。

#### Stage 3 降水/水汽输送（替代世界引擎的纯噪声）

建议先实现一版「纬度风带 + 水汽平流 + 地形雨」；不需要完整 GCM 也能显著改善雨影：

```
# 1) 蒸发源与风带
wind_dir(y) = determine_wind_belt(lat)         # 0–30°: 东风(向西); 30–60°: 西风(向东); 60–90°: 极地东风
moisture = zeros(H,W)
for y in rows:
    # 海洋格补充水汽（海温越高越多）
    moisture[y, ocean] = max(moisture[y, ocean], k_evap * max(0, T_ocean[y, ocean] - T_min_evap))
    # 沿风向平流（整行/向量化；wrap 可选）
    for x in travel_order(wind_dir):
        upwind = upwind_cell(x,y)
        m = carry * moisture[upwind] + local_evap
        # 2) 地形抬升/雨影
        lift = max(0, elevation[y,x] - elevation[upwind]) / dx
        rain_here = m * lift * k_orographic
        # 3) 背风下沉干燥
        if downslope:
            m *= k_rain_shadow          # 例如 0.85/格
        moisture[y,x] = max(0, m - rain_here)
        rain[y,x] += rain_here
# 4) 对剩余可降水部分按容量释放
rain[y,x] += moisture[y,x] * k_release * (P_capacity(T) - ...)
```

若短期只能做简化版，可保留噪声，但至少乘上「距海距离」与「地形抬升」两项，且加入背风雨影：

```
P_raw = 0.5 + 0.5 * fbm(seed3, octaves=6)              # 0..1
dist_sea = distance_transform(ocean)                    # 海距（格）
P_marine = P_max * exp(-dist_sea / moisture_length)     # 大陆度衰减
P_orographic = k_lift * max(0, upslope_wind_component)  # 迎风坡增雨
P_shadow = exp(-k_shadow * downwind_accumulated_rain)   # 背风坡雨影
P = max(0, P_raw * (P_base + P_marine) + P_orographic - P_shadow)
```

参数表（示例）：`k_evap`、`carry=0.9–0.98/格`、`k_orographic=0.02–0.08 /（高程单位/格）`、`k_rain_shadow=0.8–0.95/格`、`moisture_length=40–150 格`、`P_max=3–10 mm/day` 或相对值。用 `gamma` 调温可选（WorldEngine 的 `t^γ*(1-o)+o` 仅是冷端保底，不必照搬）。**确保 `P ≥ 0`**；如需分位带，另行 `quantile_threshold(P, ..., mask=~ocean)`，不要把 `[-1,1]` 的有符号 min-max 指数传给水文/侵蚀。

#### Stage 4 水文（替代 WorldEngine 的 20000 滴 + 4 邻最陡）

```
# 1) 填洼（优先级队列，Wang & Liu 2006）
filled = priority_flood(elevation, ocean, epsilon=1e-5)
# 2) 流向（D8 或 D∞；把海洋当作抽取边界）
flow_dir = steepest_descent_d8(filled)         # 指向 8 邻中最低；平坦区用扰动/priority-flood 解决
# 3) 汇流累积（按 filled 降序 / 拓扑队列，避免 O(N·path)）
accum = positive_precip(filled)
order = argsort_descending(filled)
for cell in order:
    d = flow_dir[cell]
    if d is inside and not ocean[d]:
        accum[d] += accum[cell]
# 4) 河道阈值（分位或物理流量）与湖泊
river_mask = accum > quantile(accum[land], river_frac)   # e.g. 0.02
lakes = depressions(filled)                              # 填洼前检测的洼地，填 real water level
stream_order = strahler(flow_dir, river_mask)
```
参数：`river_frac=0.01–0.05`；湖面为填洼水位；保留 `accum` 而非 WorldEngine 的有符号 `rivermap`；注意 `ocean` 不接收汇流（与 WorldEngine 雨滴「海洋丢水」不同，要么在河口把水量导出为 sediment/outflow，要么明确丢弃并保证守恒审计）。D8 有方向偏置，若要更平滑用 D∞ 或 MFD。

#### Stage 5 侵蚀（可选；比 WorldEngine 的几何法更物理）

```
# Stream power incision (implicit-ish / small dt)
for it in 1..N_iter:
    A = accum                       # upstream area
    S = slope_along_flow(filled)
    dh = K * A**m * S**n * dt
    dh = min(dh, erosion_cap)
    elevation -= dh * river_mask_soft
    # thermal / hillslope diffusion（可选）
    elevation += D * laplacian(elevation) * dt
    refill depressions if needed; update flow routing every few iterations
```
参数：`K=1e-4–1e-5`（按单位）、`m=0.4–0.5`、`n=1`、`dt` 使 CFL 稳定、`N_iter=10–50`（离线）；`D=0.01–0.1 m²/yr`；每轮后重算 `filled/flow_dir/accum`（或每 5 轮）。WorldEngine 没有这种迭代，只有一次 `cleanUpFlow` + 半径 2 的 `river_erosion`；若资源有限，至少也要把「河源顺序依赖」改成拓扑序，并去掉 `celevation=1.0` 的硬编码。

#### Stage 6 湿度/土壤（修正灌溉/湿度退化）

```
PET = thornthwaite_or_hargreaves(T, lat, day_of_year)   # 或 PET = max(0, a*T + b)
moisture_index = P / max(PET, eps)                      # 0..n
water_influence = exp(-distance_to_water / d_water)     # distance_to_water 可来自海洋+湖泊
soil = permeability_noise(seed4)                        # 0..1，可选
infiltration = (1 - runoff_frac(soil)) * P
humidity = w1 * moisture_index + w2 * water_influence + w3 * soil_storage / PET
# 例如：humidity = 0.7 * P/PET + 0.3 * exp(-d_water/d0)
```
参数：`d_water=20–80 格`、`w1,w2,w3` 和为 1、`PET` 系数。关键：**不要**用 `precipitation - 3*irrigation` 的符号；`water_influence` 应来自距离变换（可从海洋/湖/河网得到），而不是从「只写入陆地格的水面」读海洋格（WorldEngine 的 N1）。若不需要物理湿度，至少把 Holdridge 湿度轴明确命名为 `precip_quantile` 并在 UI/存档里披露。

#### Stage 7 生物群系与冰盖

- 群系表 JSON 示例：`{"table_version": 1, "temp_bands": ["polar", ...], "humidity_bands": [...], "map": [[...]]}`；`map` 为 7×8 的整数 ID；新增 `ocean=0`、`bare_rock=40` 等并固定；`biome_id` 用 `uint8`/`uint16`，不依赖类注册顺序。
- 冰盖：`ice_threshold = T < T_freeze(T_min, polar_band) * max_freeze_percentage`；概率 `chance = clip(interp(T, [T_guaranteed, T_min_freeze], [1,0]), 0, 1)`，用 `T` 与阈值同一量纲（先 `T - T_min` 或在 xp 中加 `T_min`，不要重复 WorldEngine 的绝对/相对混用，N4）；邻域修正用**拷贝**而不是就地更新，避免扫描顺序依赖；`ice_thickness` 可用米（`ice_eq` 公式）或 0..1。
- 若要复刻 WorldEngine 的 7×8 表，直接用 Part 1 §3.4 的表（39 个陆地群系 + ocean），但把「polar→ice」等具体命名/颜色抽到主题配置，避免 UI 乱码。

#### Stage 8 存档/测试

- 存档 schema 至少包含：`schema_version`、`config_version`、`seed`、`sub_seeds`（按 stage 名命名，明确类型）、全部生成参数（含 `sea_level`、`gamma`、风带/降水/侵蚀参数）、每层 `thresholds/quantiles`、biome 表版本、`ocean` mask、时间戳/平台信息；可选 HDF5/Parquet 存栅格 + JSON 存配置。
- 测试建议：固定种子下噪声 golden（float32 容差）、每阶段 RNG 调用计数锁、分位占比不变量（histogram 误差 <1%）、存档 round-trip（含所有参数与阈值）、加载后重新分类等价、`P≥0` 与水量守恒审计（雨滴/汇流两种实现分别测）、禁止 `ndarray["data"]` 类属性的静态检查、灰度/彩色绘图冒烟测试覆盖 `--bw` 与 `-t precipitations`。

### 10.3 WorldEngine → 自研迁移对照表

| 能力 | WorldEngine 现状 | 保留/改写 | 自研建议 |
|---|---|---|---|
| 地形 | PyPlatec + 噪声 + 边界海洋 | 保留接口或替换 | 统一 `sea_level`；明确高程单位；`fill_ocean` 只做连通海洋（若需内陆湖另做填洼） |
| 温度 | 纬度三角 + 8 阶噪声 + 日距（无效）+ 山线以上 /30 | 改写 | `T_eq/T_pole`、真实纬度/倾角、lapse rate、可选洋流；避免全局缩放吸收分位 |
| 降水 | 6 阶噪声 × gamma 调温，归一到 `[-1,1]` | 改写 | 风带/水汽输送/地形雨/雨影；非负；不把有符号值当降雨 |
| 湿度 | `(P - 3I)/4`，I 恒 0 | 改写 | `MI=P/PET` + 距水距离 + 土壤；修正符号/权重 |
| 水文 | 20000 雨滴，递归、丢失海洋份额 | 改写 | priority-flood + D8/D∞ + 拓扑汇流；或保留雨滴但显式栈与海洋出口 |
| 侵蚀 | 单遍几何河谷，`celevation=1.0` 硬编码、顺序相关 | 改写 | stream power（N 轮）+ 热扩散；至少拓扑序与迭代 |
| 群系 | 7×8 硬编码 if/elif，对象字符串 | 保留表/改写存储 | JSON 表 + uint8 ID + 版本 |
| 冰盖 | 只冻海洋，interp 量纲 bug | 改写 | 同量纲阈值、快照更新、厚度物理化 |
| 存档 | protobuf 固定字段，HDF5 半成品，参数缺失 | 改写 | 完整 config + thresholds + sub-seeds + version；HDF5/Parquet 可选 |
| 绘图 | 纯 Python 逐像素，`--bw`/`-t precipitations` 崩溃 | 保留思路/修复 | 向量化或 GPU；测试覆盖分支 |

---

## 11. 避坑清单（按主题，逐条带锚点）

**文档/语义类**
1. README 声称实现 rain shadow（`README.md:17,214-218`），但 `precipitation.py:31-109` 只有噪声 + gamma 调温；不要按文档假设已有雨影/风带。
2. `manual/biomes.rst:37,39-43` 说明所有分位无量纲；`temps/humids` 是排名，不是 °C/mm。不读文档就把它当物理量会导致错误的单位推导。
3. `manual/biomes.rst:19` 明确拒绝 Köppen（无季节）；别把 Holdridge 表当成 Köppen 表。
4. `biomes.scm` 是 GIMP 脚本，不是运行时植被模型；`permeability` 没有消费者。
5. `docs/Biomes.html` 与 `README.md` 可能过时；以源码为准（`manual/biomes.rst` 更接近源码）。

**参数/管线类**
6. `--ocean_level` 不生效：`plates.py:75` 未传 `ocean_level` 给 `generate_plates_simulation`，`plates.py:136` 调用 `initialize_ocean_and_thresholds(world)` 用默认 `1.0`（N3、`generation.py:103`）。
7. `Step.plates()` 把 `include_precipitations/erosion/biome` 全置 True，与 `full()` 等价（`step.py:42-50`）；`generate_world` 从不检查 `include_biome`/`include_plates`。
8. `is_applicable()` 从未被调用；`generate_world` 的早退只看 `include_precipitations`/`include_erosion`（`generation.py:212-213,239-240`）。
9. `world.start_mountain_th()` 用的是全图（未排除海洋）的 top 3% 阈值（`generation.py:112-113`）；若自研期望「陆地 top 3%」请显式传 `ocean`（N8）。
10. `World` 的 `width/height/n_plates/step/ocean_level` 是 `generation_params`/`size` 的废弃别名（`world.py:104-109`），别误当独立字段。
11. `world_gen` 的 `fade_borders` 只在 `plates.py:134-135` 控制边界降低；`--not-fade-borders` 会改变一切后续阈值/气候/群系。
12. `_plates_simulation` 的 `world.elevation = (array, None)`（`plates.py:87`）在 `initialize_ocean_and_thresholds` 前没有阈值；在此期间调用 `is_hill` 等会出错。

**随机性/确定性类**
13. `add_noise_to_elevation` 的 base 来自全局 `numpy.random.randint(0,4096)`（`plates.py:125-127`）；`world.random_land` 也用全局 RNG（`world.py:394-396`）。库调用不播种全局 RNG 时，同 seed 也不可复现。
14. 子种子槽位 0–8 与 99 的映射是历史兼容契约（`generation.py:218-233`）；改顺序或槽位会改变所有旧世界。
15. `Erosion/Watermap/Irrigation/Humidity/Biome` 的 `seed` 未被使用（`hydrology.py:11-14` 只 assert；其余类似）；`Watermap` 实际用全局 RNG。
16. `snoise2` 输出按 `amp_max` 归一，温度噪声上限 ±1/13；若误以为噪声可与纬度项同量级会错估敏感性（`temperature.py:69-90`、`simplex.py:89-98`）。
17. 温度/降水的左右环绕偏移用 `width/freq` 而地图噪声跨度是 `width*n_scale/freq`，H≠1024 不严格周期（N13）；对拼接地图要么修偏移，要么不用环绕混合。
18. `TemperatureSimulation` 的 `distance_to_sun` 是全局正缩放，分位带/群系/冰盖不随它变化（N2）；不要把它当作有效的气候多样性旋钮。

**降水/湿度/群系类**
19. `PrecipitationSimulation._calculate` 输出 `[-1,1]` 有符号值（`precipitation.py:107`）；水文只取正值（`hydrology.py:72`），侵蚀直接当雨量（`erosion.py:142`）。修灌溉/侵蚀时先统一符号/单位（N9）。
20. 降水归一化/调温曲线在常数图会除零（`precipitation.py:64-73,104-107`）；参数校验只检查 `gv>0, 0≤go<1`。
21. `irrigation` 恒 0（N1）导致 `humidity=P/4`；如果只修了 `hydrology` 的海洋写入而没改 `humidity.py:20-23` 的 `-3*irrigation`，湿度会朝反方向变化。先决定符号再修。
22. `humidity` 的 quantile 键 `"12".."87"` 与阈值大小反向，别按字面理解（`humidity.py:29-35`）。
23. 群系表里 polar 的 `superarid` 之外全是 `ice`、alpine 的 `else` 是 rain tundra 等隐含规则（`biome.py:25-111`）；迁移到数据表时逐格核对，别漏掉 `bare rock`（未注册）和 `sea`（从未产出）。
24. `Biome.by_name` 未注册即抛异常（`biome.py:27-30`）；`World.biome_at` 的 `if b is None` 不可达。
25. `biome_name_to_index`/`biome_index_to_name` 每次排序全部 41 个名字（`biome.py:271-284`）；逐格序列化时缓存 `{name:i}` 映射，否则大图极慢（N12）。

**水文/侵蚀类**
26. `watermap` 只写陆地、海洋格恒 0（`hydrology.py:48-57`）；`IrrigationSimulation` 只读海洋格（`irrigation.py:36-50`）——两个过滤互为镜像，是 N1 的直接原因。
27. 雨滴 `lowers` 包含海洋权重但分配时跳过海洋（`hydrology.py:31-38,48`），水量被静默丢弃；若做水量审计要显式处理河口。
28. `dq=int(diff)<<2` 且 `dq==0→1` 只对最小邻格生效（N15）；落差 <1 的其它更低邻格权重 0。
29. `hydrology` 用全局 RNG（20000 次 `randint`）；`tests/simulation_test.py:22-50` 锁定了这个调用序列/数值。改为局部 RNG 会破坏测试与旧地图。
30. `erosion.river_sources` 的 `water_flow[y,x] = rain_fall`（`erosion.py:143`）是赋值覆盖（N5），不是累加；`water_flow` 依赖行优先扫描顺序。
31. `find_water_flow`/`river_sources` 用 `range(W-1)`/`range(H-1)` 跳过最后一行/列（`erosion.py:79-80,140-141`）；地图底部/右缘不会有流向/河源。
32. `cleanUpFlow` 初始 `celevation=1.0`（`erosion.py:284`）；默认海平面为 1.0，上游高于 1.0 的河段全部被压到 1.0，且不更新 ocean/阈值/温度。
33. `river_erosion` 的方向是向下削岸（`newElevation = e + (e_river - e)*curve`），不是抬升；`curve` 仅 0.2/0.05，`new <= river` 分支不可达，且其修复用 `data[r, x]` 坏索引（N6）。
34. `river_erosion` 的循环 `range(rx-2, rx+2)` 是 4×4 不对称窗口，且 `[x,y] == [0,0]` 跳过的是地图原点而非河中心（`erosion.py:351-358`）。
35. `river_flow` 的 wrap 分支在 x/y 距离都 ≤40 时抛 `Exception("BUG: ... not in circle")`（`erosion.py:253`）；小地图/对角跨界可能触发；`astar` 的 10000 步上限（`astar.py:128-129`）会导致 `river_flow` 把可达路径判为「无路 → 湖」。
36. `astar` 用高程作为 mCost（可为负）+ 曼哈顿启发，不保证最优；`_trace_path` 不含起点（调用方知悉即可）。
37. 侵蚀发生在 Temperature/Precipitation 之后且直接修改 elevation（`erosion.py:291,378`），不重算气候/阈值/ocean；最终存档的 climate 与 elevation 版本不一致（§6.3）。
38. `lake_map` 只是单格 `0.1`（`erosion.py:70`），不填洼、不扩张、不与 `watermap` 关联；若需要真实湖泊，需另做填洼/水位。
39. 侵蚀没有热侵蚀/冰川侵蚀/迭代（§6.2.3）；`erosion_period` 只是 PyPlatec C 参数（`plates.py:26`），不可从 Python 源代码验证其内部。
40. `_plates_simulation` 调 PyPlatec 时 `sea_level=0.65` 与 `initialize_ocean_and_thresholds` 的 `ocean_level=1.0` 未对齐；`--ocean_level` 只在元数据中。`tests/generation_test.py:15`、`tests/data/data_generator.py:6-8` 提示跨平台差异/Windows 跳过。

**存档/绘图类**
41. `draw_precipitation` 彩色模式画的是 humidity（FIXME，`draw.py:545`）；`-t precipitations` 无 humidity 层 → `KeyError`（`cli/main.py:97-99`）；`--bw` 路径 `world.precipitation["data"]`/`world.temperature["data"]` 对 ndarray 用字符串索引 → `IndexError`（`draw.py:550,555,605`），两个分支都不可用 `[推断]`。
42. `World.contains_stream/creek/river/main_river`、`watermap_at` 用 `self.watermap["data"]`/`["thresholds"]`（`world.py:637-654`），但 `watermap` property 返回 ndarray（`world.py:839-841`）且阈值是 dict；这些 API 一调用就报错（N7）。
43. `draw_satellite` 需要完整层（elevation/biome/ocean/sea_depth/river_map/lake_map/icecap）；只跑部分步骤时调用会缺键。
44. `draw_world` 与 `biome_at` 逐格实例化 `Biome`；`draw_ancientmap` 是纯 Python 逐像素 + 大半径 `count_neighbours`，大图慢；`resize_factor>1` 还会重复放大数组。
45. 古地图的 `_dynamic_draw_a_mountain` 是未启用的 TODO 且用全局随机（`drawing_functions.py:286-332）；启用前先改为局部 RNG。
46. protobuf/HDF5 **不保存** `temps/humids/gamma_curve/curve_offset/fade_borders`/PyPlatec 参数（`world.py:226-287` 无这些字段；`hdf5_serialization.py:103-107` 仅保存 seed/n_plates/ocean_level/step）；`_from_protobuf_world`/load 用默认构造器（`world.py:289-300`）。不要假设加载后重跑能复现或 scatter 曲线一致。
47. biome 索引是「排序后的类名」的序号（`biome.py:271-284`），新增/改名 Biome 类会静默改旧文件索引；`tests/biome_test.py:35-110` 锁了 0..40 的当前顺序，但没有持久化表版本。
48. HDF5 加载函数名为 `load_world_to_hdf5`（`hdf5_serialization.py:123`），无 CLI 调用点，CLI 的 `__load_world` 只走 protobuf（`cli/main.py:196-255`）；`--hdf5` 只换保存格式，加载/古地图/导出链路不识别 HDF5 `[推断]`。
49. `__get_last_byte__` 是死代码（`cli/main.py:196-203`）；`World.from_dict`（`world.py:122-129`）无调用者；`ByteRow` proto 未使用；`DoubleQuantile` 的 key 是 int→str 转换（`humidity.py` 键 `"12"` 等）`[源码事实]`。
50. 所有 `*_on_file` 绘图最终走 `PNGWriter` 的逐像素 `set_pixel`（`image_io.py:32-269`）；大图 + 多重循环是性能瓶颈；测试用金标 PNG 对比（`tests/draw_test.py:47-76`）且依赖外部 `worldengine-data`（`tests/draw_test.py:26-31`），自研应自带金标/跳过开关。
51. 阈值二分每次约 19 次全图掩码扫描（`basic.py:64-85`）；默认 full 约 22 次 `find_threshold_f`（高程 2 + 温度 6 + 降水 2 + 水文 3 + 湿度 7 + 渗透率 2）≈ 418 次全图扫描（N14）。改造时缓存/复用阈值或改用直方图/`np.quantile`。
52. `find_threshold_f` 用递归二分（`basic.py:64-81`），`max=1000`、`mindist=0.005`；极端值超出 `[-1000,1000]` 会被截断（`elevation` 若被 PyPlatec 放大到地球尺度会超界）`[推断]`。

---

## 12. 源码精读台账与未验证项

### 12.1 已全文/逐段精读的源码与文档（相对 `repos/26-worldengine/`）

- 核心算法：`worldengine/simulations/temperature.py`（1-95）、`precipitation.py`（1-109）、`humidity.py`（1-36）、`irrigation.py`（1-54）、`hydrology.py`（1-80）、`erosion.py`（1-394）、`icecap.py`（1-93）、`permeability.py`（1-32）、`biome.py`（1-116）、`basic.py`（1-85）。
- 管线与模型：`worldengine/generation.py`（1-270）、`plates.py`（1-141）、`step.py`（1-53）、`model/world.py`（1-915，重点字段/属性/序列化）、`biome.py`（1-284）、`simplex.py`（1-98）、`astar.py`（1-231）、`common.py`（1-191）、`World.proto`（1-116）、`hdf5_serialization.py`（1-227）、`version.py`。
- 绘图与 CLI：`draw.py`（1-849，重点常量/绘制函数/on_file）、`drawing_functions.py`（1-542）、`image_io.py`（1-296）、`imex/__init__.py`（1-167）、`cli/main.py`（1-783，重点 generate/load/args）、`basic_map_operations.py`。
- 文档/测试：`README.md`、`manual/biomes.rst`、`manual/cli.rst`、`CHANGELOG.md`、`pyproject.toml`、`setup.py`、`.github/copilot-instructions.md`、`.github/workflows/ci.yml`、`tests/*`（`simulation_test.py`、`generation_test.py`、`serialization_test.py`、`biome_test.py`、`draw_test.py`、`simplex_test.py`、`cli_test.py`、`data/data_generator.py`）、`docs/Biomes.html`、`biomes.scm`。
- 本轮未运行项目自身代码；没有修改仓库内任何文件（仅新增 `reports/26-worldengine/DEEP_DIVE_climate_hydrology_biomes*.md`、`DEEP_DIVE_climate_hydrology_biomes_SUMMARY.md` 与可选 `notes_probe/`）。

### 12.2 待运行验证的静态结论（建议命令/断言）

| 结论 | 验证方式（需在已安装依赖的环境运行） |
|---|---|
| `irrigation ≡ 0`、`humidity == precipitation/4`（N1） | 生成 full 世界后 `assert not numpy.any(w.layers["irrigation"].data)`；`assert numpy.allclose(w.layers["humidity"].data, w.layers["precipitation"].data / 4)` |
| `--ocean_level` 不生效（N3） | 用不同 `--ocean_level` 生成同一 seed，比较 `layers["ocean"].data` 与 `elevation` 阈值应为相同；检查 `plates.py:136` 的调用签名 |
| `distance_to_sun` 不影响分带（N2） | monkeypatch `TemperatureSimulation._calculate` 返回的 `distance_to_sun` 或直接缩放 `t` 后重算 `find_threshold_f`，验证分带相同 |
| 冰盖 `interp` 饱和（N4） | 打印实际 `temp_min`/`freeze_threshold`/`freeze_chance_threshold`，检查 `temp_min + freeze_threshold <= freeze_chance_threshold` 是否成立；统计冻结格与邻域 `solid` 分布 |
| `--bw` 崩溃（N7） | `pytest tests/draw_test.py` 并手动运行 `worldengine world -s 1 --bw`；预期 `IndexError` |
| `-t precipitations` 崩溃（绘图） | 运行 `worldengine world -s 1 -t precipitations`；预期在 `draw_precipitation` 的 `KeyError: 'humidity'` |
| `contains_*` 崩溃（N7） | 调用 `w.contains_creek((0,0))`；预期 `IndexError`/`TypeError` |
| `water_flow` 顺序依赖（N5） | 对比同 seed 下两次运行 `erosion.river_sources` 的 `water_flow`；或在 `erosion.py:143` 改为 `+=` 后比较河源集合/`rivermap` |
| `cleanUpFlow` 压平高于 1.0 河段 | 生成后打印 river 路径上的 max elevation；或单测调用 `cleanUpFlow` 传入 `[ [0,0], [1,0] ]` 与 elevation 2.0/1.5 |
| 分位阈值耗时（N14） | 计时 `generate_world` 各阶段；统计 `find_threshold_f` 调用次数/耗时（可用 Python `cProfile`） |
| `biome_name_to_index` 逐格排序（N12） | 计时 `w.protobuf_serialize()` / `save_world_to_hdf5`；或用 `cProfile` 看 `biome.py:271` 的调用次数（512² 级别） |
| 水汽/风带不存在（§2.5） | `grep -RniE "moisture|wind|rain.?shadow|orograph|vapor" worldengine/simulations` 应无结果（除注释/文档） |
| `-t full` 与 `-t plates` 等价（N11） | 比较 `Step.get_by_name("plates").__dict__ == Step.full().__dict__`；看 `generate_world` 只读两个 flag |

### 12.3 Part 2 小结

- **水文**：20000 个雨滴、8 邻、递归、按 `4*floor(ΔS)` 权重分水、海洋份额被丢弃、局部最低沉积、无填洼；`watermap` 只在陆地非零，直接导致 `irrigation≡0` 与湿度退化。
- **侵蚀**：单遍 4 邻最陡流向 + 行优先河源累积（赋值覆盖、顺序依赖）+ A* 寻路（负高程代价、曼哈顿启发、10000 上限）+ `cleanUpFlow`（硬编码 1.0）+ 4×4 不对称半径 2 削坡 + `rivermap_update`（可负降水）；无热/冰川/迭代；且发生在温度/降水之后，造成存档中气候与地形版本不一致。
- **板块**：PyPlatec 参数未暴露、`sea_level=0.65` 与 `ocean_level=1.0` 脱节、`--ocean_level` 不贯通；`generation.py` 预处理 5 步（center_land/噪声/边界降海/fill_ocean/harmonize/sea_depth）+ 9 阶段有明确层依赖；子种子 0–8/99 仅 Temperature/Precipitation/Permeability/Icecap 真正使用，Watermap 用全局 RNG；`Step.plates()` 全开是 bug。
- **存档**：protobuf 字段 1–36、tag `"Woen"`、version hash；HDF5 结构存在但加载函数未接入且命名反向；两者均不保存 `temps/humids/gamma/offset/fade` 与 PyPlatec 参数；biome 索引依赖排序后的类名。
- **绘图**：卫星图/古地图/散点图/群系图/温度图等实现完整但纯 Python 慢；`draw_precipitation` 彩色画湿度、灰度与 `--bw` 有 ndarray 索引 bug，`-t precipitations` 必崩；古地图依赖 biome group 掩码与图章。
- **迁移**：§10 给出可直接落地的管线/参数/伪代码；§11 给出 52 条带锚点的避坑清单。
