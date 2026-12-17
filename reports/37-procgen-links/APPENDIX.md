# 37-procgen-links 附录（APPENDIX）

> 本附录服务于 `REPORT.md`，提供结构化的字段表、参数表、公式/伪代码、端到端链路、证据锚点索引、术语速查与未验证清单。所有路径均相对于 `reports/37-procgen-links/`，外部抽取文本位于 `external/_extracted/`，原始抓取位于 `external/_raw/`；仓库内相对路径以 `repos/37-procgen-links/README.md` 为准。

## A. 核心数据结构字段表

### A.1 仓库本体：README 的目录结构（唯一的“源码”）

文件 `repos/37-procgen-links/README.md` 共 56 行、2515 字节，结构如下（行号已核验）：

| 元素 | 行号 | 类型 | 语义 | 备注 |
|---|---|---|---|---|
| 一级标题 `# procgen_links` | `README.md:1` | Markdown H1 | 项目名 | 全文件唯一 H1 |
| 简介句 | `README.md:2` | 文本 | “A collection of interesting links to various procedural generation related stuff.” | 仅此一句说明 |
| 二级标题 `## Link Collections / Wikis` | `README.md:4` | H2 分类 | 链接集合/维基 | 下含 5 条（`README.md:6-10`） |
| 二级标题 `## ProcGen Practitioner Blogs` | `README.md:12` | H2 分类 | 从业者博客 | 下含 11 条（`README.md:14-24`） |
| 二级标题 `## World Generation` | `README.md:26` | H2 分类 | 世界生成 | 下含 26 条（`README.md:29-56`） |
| 三级列表项 `Procedural History` | `README.md:28` | 嵌套列表 | 程序化历史/社会模拟 | 含 7 条，内有 `Social Simulation`（`README.md:32`） |
| 三级列表项 `Fibonacci Sphere` | `README.md:36` | 嵌套列表 | 球面均匀布点与球面图 | 含 3 条（`README.md:37-39`） |
| 三级列表项 `Square tiled planet` | `README.md:40` | 嵌套列表 | 立方体/方形瓦片球面 | 含 6 条（`README.md:41-46`） |
| 行内双链接 | `README.md:29` | 列表项 | `Worlds` 仓库 + itch 页 | 一行两 URL，是 42 条中唯一重复行 |

**字段缺失（对照结构化清单）**：每条只有 URL；无标题、作者、摘要、标签、日期、语言、许可证、校验状态。唯一例外是 4 条带行内说明（`README.md:45` “Fluid simulation”、`README.md:46` “Andrew Willmott (Spore) Tech Notes”、`README.md:50` “(SimEarth on the GPU (somewhat))”、`README.md:52-56` 的 Tectonics/Protoplanet/Hydraulic Erosion/Global Wind circulation/Erosion on a Sphere 标签）。

### A.2 外部资源清单 `resources.json` 的条目 schema（`README.md:6` 指向）

来源：`external/_raw/resources.json`（308 条，63979 字节；统计见 `external/25-procgenspace-resources-json.md`）。

| 字段 | 类型 | 出现条数/308 | 语义 | 取值示例 | 布局/备注 |
|---|---|---|---|---|---|
| `title` | string | 308 | 资源标题 | “Generation and Evaluation of Diverse Buildings” | 必填 |
| `url` | string | 308 | 资源链接 | `http(s)://...` | 必填 |
| `medium` | string | 285 | 媒介类型 | Article 135、Talk 54、Video 50、Paper 31、talk 12、Book 2、Resource 1、缺失 23 | 大小写不统一 |
| `tags` | string[] | 282 | 主题标签 | Terrain 45、Houdini 28、Dungeon 27、Noise 24… 共 41 种 | 无层级、拼写有误 |
| `game` | string | 44 | 所属/示例游戏 | Moon Hunters、Dwarf Fortress、No Man's Sky 等 | 可选 |
| `pdf` | boolean | 24 | 是否 PDF | `true` | 可选 |
| （缺）`description` | — | 0 | 摘要 | — | 原文没有 |
| （缺）`checked_at`/`http_status` | — | 0 | 健康状态 | — | 原文没有；本报告在 `external/_status.md` 补齐 |

### A.3 本报告产出的“证据卡”结构（`external/NN-*.md`）

| 字段/节 | 语义 | 示例锚点 |
|---|---|---|
| 标题 H1 | 卡片主题 | `external/01-redblob-planet-generation.md:1` |
| 对应仓库条目 | README 行号 + 原始 URL | `external/01-redblob-planet-generation.md:3` |
| 抓取状态 | HTTP 结果、字节数、抽取字符数、原始文件路径 | `external/05-extremelearning-fibonacci-sphere.md:5` |
| 一句话价值 | 该资料对自研的最高价值 | `external/11-davidar-sim-glsl.md:12` |
| 核心要点 | 按原文顺序编号 | `external/04-redblob-planetary-dungeon.md:14-31` |
| 关键公式/算法/参数 | 公式表或代码块 | `external/11-davidar-sim-glsl.md:33-40` |
| 可迁移结论 | 对 WorldBox-like 的落点 | `external/03-redblob-square-tiling-sphere.md:33-39` |
| 原文摘录（关键句） | 带 `external/_extracted/NN.md:行号` 的直接引文 | `external/02-redblob-delaunay-voronoi-sphere.md:32-40` |
| 抓取备注与局限 | 失败/截断/图片丢失等 | `external/01-redblob-planet-generation.md:36-38` |

### A.4 外部资料中的核心数据结构（可迁移到自研引擎）

| 结构 | 字段/组成 | 来源与锚点 | 用途/备注 |
|---|---|---|---|
| 球面 Voronoi 图 | `points[]`（Fibonacci 球+抖动）、Delaunay 三角、`regions`（顶点为三角形外心或质心）、邻接关系 `r_circulate_r` | `external/_extracted/38.md:13-53`；`external/_extracted/39.md:59-118` | 球面世界的地块图；`Int32Array(numRegions)` 与 `r_plate` 一一对应 |
| 板块数组 | `r_plate: Int32Array(numRegions)`（-1 未分配，否则为板块种子区域 id）；`plate_r: Set` | `external/_extracted/39.md:59-118` | 随机填充的并查集式归属 |
| 板块方向向量 | 每板块一个随机方向 `vec2/vec3`；边界距离变化 `Δdistance` | `external/_extracted/39.md:132-160` | 与阈值 -0.75 比较 |
| 立方体球坐标 | `(face ∈ 0..5, x, y)`，或 `(row, col, x, y, orientation ∈ 0..3)` | `external/_extracted/42.md:18-27,66-75` | 全局 tile id 编码 `id = face·N² + x·N + y` |
| Unity 网格面参数 | `Side { float3 uvOrigin, uVector, vVector; float3 normal; float4 tangent; }` | `external/_extracted/43.md:90-92,162-180` | 6 面独立 quad 生成 |
| 星球高度/气候场 | `height`（float，归一化）、`water`、`mslp`、`temp`、`velocity(x,y)`、`c(植被,食草,食肉)` | `external/_extracted/50.md:36-54,143-147` | GLSL 版按像素/片元存储；CPU 可改为每地块 float 数组 |
| 玩家/实体足迹（Cell 属性） | `cell_height`（0.2–0.8）、`coastal_temperature`、降水等级 0–9、群系 ID 0–21 | `external/_extracted/91.md:41-83` | Azgaar 群系模型 |
| 村落人物（Village） | 五维 OCEAN 人格、favor 关系值、职业/工作、每日事件 | `external/_extracted/34.md:22-31` | 最小社会模拟原型 |
| Neighborly 实体 | ECS 组件（traits、status、relationships、occupations、life events）+ 插件 `load_plugin(sim)` | `external/_extracted/33.md:19-32,118-127` | 低精度社会模拟 |
| 历史模拟存档（Generative Agents） | 分叉存储目录 `storage/<sim>`、`memory stream` CSV 初始化、replay/demo 时间步 | `external/_extracted/35.md:63-109,115-135` | LLM 智能体的步进存档 |

## B. 关键常量与参数表

| 参数/常量 | 数值 | 语义 | 来源锚点 |
|---|---|---|---|
| README 行数/字节 | 56 行 / 2515 字节 | 仓库全部内容 | `repos/37-procgen-links/README.md:1-56` |
| 链接总数 | 42 个 URL（含 `README.md:29` 一行两个） | 清单规模 | `external/_status.md:11-54` |
| 提交数 | 本地浅克隆 1；GitHub API 10 次（2023-05-28 至 2026-03-08） | 维护历史 | `external/27-dwarf-fortress-tarn-adams-in-repo.md:32` |
| 板块种子数 N | 10–50 | Red Blob 星球生成的经验合理范围 | `external/_extracted/39.md:40` |
| 造山阈值 Δdistance | < -0.75 造山（否则按表返回 coastline/ocean/nothing） | 任意初值，作者自认待调 | `external/_extracted/39.md:155-162` |
| 斐波那契球 canonical δ* | 3.09（所有 n） | 归一化最小最近邻指标 | `external/_extracted/37.md:122` |
| 偏移 Fibonacci 最优 ε（最小距离） | n<24: 0.33；24–177: 1.33；177–890: 3.33；890–11,000: 10；11,000–39,000: 27；40万–60万: 75；≥60万: 214 | 阶梯表（原文表 39,000–400,000 空缺） | `external/_extracted/37.md:154` |
| 偏移 Fibonacci δ* 提升 | 最高 3.35（n=50,000），相对 +8.2% | 最大最小间距 | `external/_extracted/37.md:189-191` |
| 补极点 ε₂ | n<80: 2.66；80–1000: 3.33；1000–40,000: 10；≥40,000: 25 | 两极各放点后其余 n-2 点 | `external/_extracted/37.md:211` |
| 平均最近邻最优 ε | 0.36（<0.5，更靠近极点） | 与最小距离目标相反 | `external/_extracted/37.md:219-223` |
| 柏拉图立体奇点 | 四面体 4×180°；立方体 8×90°；八面体 6×120°；二十面体 12×60°；十二面体 20×36° | 球面铺贴失真 | `external/_extracted/41.md:27-34` |
| Cube→Sphere 替代映射 | `p·sqrt(1 - ((p²).yxx+(p²).zzy)/2 + (p²).yxx·(p²).zzy/3)` | Catlike Coding | `external/_extracted/43.md:679-686` |
| 行星地牢 tile 约束 | 单轴 wrap；双轴 wrap 抛错 “double wrap not allowed” | Red Blob Planetary Dungeon | `external/_extracted/42.md:257-261` |
| 流功率侵蚀 | `elevation -= 0.05·water^0.8·slope^2` | davidar | `external/_extracted/50.md:81` |
| 陨坑层数/权重 | 5 层；`w = clamp(3·0.4^i, 0, 1)`；`height = pow(height,3)` | davidar | `external/_extracted/50.md:24-31` |
| MSLP 公式常数 | 陆地 `1012.5 - 6·cos(lat·π/45)`；海洋 `1014.5 - 20·cos(lat·π/30)` | 纬度单位度，MSLP 单位 hPa | `external/_extracted/50.md:99-103` |
| MSLP 季节差 | 陆地 `15·sin(lat·π/90)`；海洋 `20·sin(lat·π/35)·|lat|/90` | 1 月/7 月差 | `external/_extracted/50.md:111-115` |
| MSLP 高斯模糊 σ | 10–15° | 消除海陆突变 | `external/_extracted/50.md:106` |
| 温度公式 | `40·tanh(2.2·exp(-0.5·((lat+5·season)/30)²)) - 15 - (mslp-1012)/1.8 + 1.5·land - 4·elevation` | season ∈ [-1,1] | `external/_extracted/50.md:121-122` |
| 科里奥利系数 | 15 | `15·sin(lat·π/180)·(-grad.y, grad.x)` | `external/_extracted/50.md:128` |
| Lotka–Volterra dt | 0.1 | 植被/食草/食肉三变量 | `external/_extracted/50.md:146` |
| 人类碳排放 | 5 万亿吨碳，全球均温升近 10°C | davidar 末节 | `external/_extracted/50.md:156` |
| 地形降水 | `ΔP = max(0, 0.005·z - 7.6)` | forhinhexes | `external/_extracted/93.md:9` |
| Azgaar 温度 | `coastal_temperature - (cell_height - 0.2)·20`；coastal ∈ [0,20]，cell_height ∈ [0.2,0.8] | 每 0.01 高度 = 0.2°C | `external/_extracted/91.md:41` |
| Azgaar 海拔 | `cell_height·(cell_height-0.195)·4000`（米） | 约 4–1936 m | `external/_extracted/91.md:43` |
| Azgaar 群系矩阵 | 100 温度档 × 10 降水档；modifier=12；降水等级 0–9；群系 22 种 | `x = cell_height·100 - (coastal_temperature - modifier)/0.2` | `external/_extracted/91.md:48-83` |
| 直减率 | 约 6.5°C/km（Azgaar 引述） | 实际实现用 20/高度单位 | `external/_extracted/91.md:39` |
| 河流流量存储 | 12 个月 × 每格（原为 1 月/7 月） | Undiscovered Worlds | `external/_extracted/17.md:5-7` |
| Earthgen 瓦片数 | 21872（示例）；可至 196832 | 二十面体细分的六边形/五边形 | `external/_extracted/47.md:10` |
| 季节存储 | 示例 32 季 | Earthgen | `external/_extracted/47.md:30` |
| NetHack 矿洞 CA | 40% 初始 floor；4 遍 8 邻域 CA；Pass 1 非缓冲 | 规则见附录 C.4 | `external/_extracted/95.md:7-20` |
| 世界高度图映射 | 灰度 [0,1] → 高度 [-15000 m, +15000 m]；最低 400×200，超出缩放到 400×200（2:1） | Worlds | `external/_extracted/29a.md:7-13` |
| 世界模拟速度档 | 8 档：1 天/秒、7 天/秒、30 天/秒、1 年/秒、10 年/秒、100 年/秒、1000 年/秒、Unlimited | Worlds 键盘 1–8 | `external/_extracted/29a.md:55-62` |
| 群系标签规模 | 308 条资源；medium Article 135/Talk 66/Video 50/Paper 31；标签 41 种 | resources.json | `external/25-procgenspace-resources-json.md:9-13,14-17` |
| 抓取统计 | 直连 200=34；402=1；TLS 失败 1（Wayback 200）；403=6 | 42 条 URL | `external/_status.md:55` |
| 本报告笔记/卡数 | 证据卡 27 篇 + 目录卡 1 篇 + 核查卡 1 篇（共 27 个编号文件中的 27 篇正文卡 + 状态表） | — | `EXTRA_INDEX.md` |

> 说明：上表“本报告笔记/卡数”以 `EXTRA_INDEX.md` 为准；`external/` 下编号 01–27 的 `.md` 文件均为本报告撰写的外部资料卡（27 篇）。

## C. 核心算法伪代码 / 公式（≥3 段）

### C.1 球面 Delaunay + Voronoi（Red Blob，`external/_extracted/38.md:23-53`）

```
input: n points on unit sphere (Fibonacci lattice + jitter)
1. stereographic_project(points from north pole) -> points on infinite plane
2. delaunay_triangulation_2d(plane points)          # unmodified library (Delaunator)
3. inverse_stereographic_project(triangles) -> sphere triangles
4. # convex-hull boundary wraps into a hole near south pole
   add a point at south pole; connect hole edges to new point
5. voronoi vertex(triangle) = normalize(circumcenter(triangle))   # or centroid(triangle)
6. voronoi region(point) = polygon of adjacent triangles' vertices
```

关键取舍：用 `centroid` 替代 `circumcenter`，因为外心会使部分 Voronoi 边长过短/为零，妨碍沿边放道路和河流（`external/_extracted/38.md:53`）。

### C.2 板块划分随机填充 + 边界造山（Red Blob，`external/_extracted/39.md:59-160`）

```
N = randInt(10, 50)
plate_seeds = random N region ids from [0, numRegions)
r_plate = Int32Array(numRegions).fill(-1)
queue = Array.from(plate_seeds)
for r in plate_seeds: r_plate[r] = r
for queue_out in 0 .. numRegions-1:
    pos = queue_out + randInt(queue.length - queue_out)
    swap(queue[pos], queue[queue_out])        # random element, not head/tail
    cur = queue[queue_out]
    for nb in neighbors(cur):
        if r_plate[nb] == -1:
            r_plate[nb] = r_plate[cur]
            queue.push(nb)
# each plate gets random direction vector v[plate]
for boundary edge (a, b) with r_plate[a] != r_plate[b]:
    dd = distance_after_move(a, b, v[r_plate[a]], v[r_plate[b]]) - distance_before(a, b)
    if dd < -0.75:
        land+land -> mountain ; land+ocean -> mountain ; ocean+ocean -> coastline
    else:
        land+ocean -> coastline ; ocean+ocean -> ocean ; land+land -> nothing
# interior regions: interpolate with 3 distance fields
# plate centres set to ocean or coastline before distance field
```

### C.3 Cube→Sphere 映射与替代映射（Catlike Coding，`external/_extracted/43.md:638-686`）

```
# 简单归一化（面中心被放大、边缘被压缩）
CubeToSphere(p) = p / length(p)

# 替代映射（更均匀；p ∈ [-1,1]³，至少一维 |p_i|=1）
CubeToSphere(p) = p * sqrt(
    1 - ((p*p).yxx + (p*p).zzy)/2 + (p*p).yxx * (p*p).zzy / 3
)
# 2D 类比：c = ( x*sqrt(1 - y²/2), y*sqrt(1 - x²/2) )
```

### C.4 星球地牢：tile id 编解码与单轴跨面回卷（Red Blob，`external/_extracted/42.md:18-27,217-303`）

```
encode(face, x, y):  id = face * N*N + x*N + y        # bounds-checked variant throws
decode(id):
    face = floor(id / (N*N))
    x    = floor(id / N) % N
    y    = id % N

wrapTileId(face, x, y):
    if in_bounds: return encode(face, x, y)
    if x >= N: dir = 1; x -= N
    elif x < 0: dir = 3; x += N
    elif y >= N: dir = 2; y -= N
    elif y < 0: dir = 0; y += N
    if still out_of_bounds: throw "double wrap not allowed"
    new = FaceCoordinate(face, 0).neighbor(dir)
    # rotate (x,y) by new.orientation:
    # 0: unchanged ; 1: [y, N-1-x] ; 2: [N-1-x, N-1-y] ; 3: [N-1-y, x]
    return encode(new.faceId, rotated_x, rotated_y)
```

### C.5 行星环境全流程（davidar，`external/_extracted/50.md`）

```
# 1) craters (5 LODs)
height = 0
for i in 0..4:
    c = craters(0.4 * 2.2^i * p)
    noise = 0.4 * exp(-3*c) * FBM(10*p)
    w = clamp(3 * 0.4^i, 0, 1)
    height += w * (c + noise)
height = pow(height, 3)

craters(x):
    p = floor(x); f = fract(x)
    for i,j,k in -2..2:
        g = vec3(i,j,k); o = 0.8 * hash33(p+g)
        d = distance(f-g, o); w = exp(-4*d)
        va += w * sin(2*PI*sqrt(d)); wt += w
    return abs(va / wt)

# 2) hydraulic erosion (8-neighbour steepest descent)
slope = max over 8 neighbours of (elev - elev_nb)/dist
elevation -= 0.05 * pow(water, 0.8) * pow(slope, 2)
elevation = max(elevation, elev_downstream)

# 3) climate
mslp = land ? 1012.5 - 6*cos(lat*PI/45) : 1014.5 - 20*cos(lat*PI/30)
mslp = gaussian_blur(mslp, sigma_deg=10..15)
delta = land ? 15*sin(lat*PI/90) : 20*sin(lat*PI/35)*abs(lat)/90
temp = 40*tanh(2.2*exp(-0.5*pow((lat + 5*season)/30, 2)))
       - 15 - (mslp - 1012)/1.8 + 1.5*land - 4*elevation
coriolis = 15*sin(lat*PI/180)*vec2(-grad.y, grad.x)
velocity = coriolis - grad(mslp)

# 4) ecosystems (Lotka-Volterra, dt=0.1)
dx = plant_growth - c.y
dy = reproduction*c.x - predation*c.z - 1
dz = predation*c.y - 1
c.xyz += 0.1 * c.xyz * vec3(dx, dy, dz)
```

### C.6 Azgaar 群系查表（`external/_extracted/91.md:41-83`）

```
T = coastal_temperature - (cell_height - 0.2) * 20          # [0,20] coastal, height 0.2..0.8
alt_m = cell_height * (cell_height - 0.195) * 4000          # reference only
precip_level = clamp(floor(raw_precip * 9), 0, 9)           # 0 wettest .. 9 driest (作者表示最干旱=9)
temp_index = clamp(cell_height * 100 - (coastal_temperature - modifier) / 0.2, 0, 99)  # modifier=12
biome_id = BIOME_MATRIX[precip_level][temp_index]            # 100 x 10 matrix, 22 biome ids
# optional: 2-3 passes of neighbour averaging on matrix to smooth
```

### C.7 NetHack 矿洞元胞自动机（`external/_extracted/95.md:7-20`）

```
init: 40% cells = floor , rest = rock
Pass1 (unbuffered, in-place): n = floor neighbours in 8-neighbourhood
    n in 0..2 -> rock ; n in 3..4 -> unchanged ; n in 5..8 -> floor
Pass2 (buffered): n in 0..4 -> unchanged ; n == 5 -> rock ; n in 6..8 -> unchanged
Pass3 (buffered): n in 0..2 -> rock ; n in 3..8 -> unchanged
Pass4 (buffered): same as Pass3
fix disconnected caves with extra corridors
```

### C.8 分形抖动 Voronoi（BorisTheBrave，`external/_extracted/94.md:33-102`）

```
cell_size(layer) = 2^(-layer)
site(layer, cell) = cell_size(layer) * (cell + hash2(layer, cell))      # hash2 -> [0,1)²
nearest_site(layer, p):
    s = cell_size(layer); centre = floor(p/s)
    for dx,dy in -2..2: q = site(layer, centre+(dx,dy)); keep closest
parent(layer, cell) = nearest_site(layer-1, site(layer, cell)).cell
root(layer, cell) = iterate parent until layer == 0
partition(p, depth) = root(depth, nearest_site(depth, p).cell)
# adaptive: influence_radius = 2*sqrt(2)*s ; stop if all sites within radius share one root
```

## D. 端到端链路

### D.1 本项目的“数据流”：从仓库清单 → 可验证知识资产

```
[1] repos/37-procgen-links/README.md (56 行)
      │  grep -noE 'https?://[^ )]+'
      ▼
[2] reports/37-procgen-links/tools/links.tsv (42 行: line, url, label)          # external/../tools/links.tsv
      │  xargs -P 8 → tools/check_one.sh <idx> <url> <outdir>
      │  curl -sS -L -m 30 -A UA -o external/_raw/<idx>.body -w '%{http_code}\t%{size_download}\t%{content_type}\t%{url_effective}'
      ▼
[3] external/_status.tsv  +  external/_raw/<idx>.body (原始 HTML/JSON)
      │  python -I tools/extract.py external/_raw external/_extracted
      │  BeautifulSoup(lxml) 选 main/article/.entry-content/body → 清理 script/style/nav → markdown-ish 文本
      ▼
[4] external/_extracted/<idx>.md（正文文本，保留行号供引用；_meta.json 记录 title/selector/chars）
      │  人工精读 + 逐条摘录 → external/NN-<slug>.md（证据卡，含 README 行号、最终 URL、状态、要点、公式、摘录、局限）
      ▼
[5] external/_status.md（42 条全量核验表）→ ESSENCE.md / APPENDIX.md / REPORT.md / SUMMARY.md / EXTRA_INDEX.md
```

补充分支：
- 失败兜底：`README.md:37` 直连 TLS 失败 → `https://web.archive.org/web/20241202151131/https://extremelearning.com.au/...` → `external/_raw/37_wayback.body` → `external/_extracted/37.md`（“抓取状态”已如实记录）。
- 二级链接：`azgaar.wordpress.com` 首页只出摘要 → 从 `external/_raw/21.body` 的 `href` 提取二级文 URL → `external/_raw/91.body` → `external/_extracted/91.md` → `external/12-azgaar-biomes.md`。
- 结构化对照：`README.md:6` → GitHub blob 页 `external/_raw/6.body` + raw `external/_raw/resources.json` → 308 条统计 → `external/25-procgenspace-resources-json.md`。

### D.2 参考“自研世界模拟学习+检索”的端到端链路（从本清单出发）

```
需求：实现 WorldBox-like 的「地形 + 气候 + 文明历史」最小闭环
  1) 地形/网格：README.md:39 → external/01-redblob-planet-generation.md
                 → 平面版先用网格+噪声；球面版再读 README.md:38/41/43 → 02/03/06 卡
  2) 气候：     README.md:50 → external/11-davidar-sim-glsl.md（MSLP/温度/风公式）
                 README.md:21 → external/12-azgaar-biomes.md（温度×降水群系矩阵）
  3) 水文：     README.md:17 → external/21-undiscoveredworlds-river-flow.md（逐月累计）
                 README.md:16 → external/13-forhinhexes-tectonics-rain.md（地形降水）
  4) 历史：     README.md:29 → external/16-worldhistorysim-worlds.md（速度档/政体）
                 README.md:31 → external/17-songs-of-the-eons.md（分层依赖）
                 README.md:33 → external/18-neighborly.md（低精度社会模拟+插件）
  5) 叙事/AI：  README.md:34 → external/19-village.md（人格+关系）
                 README.md:35 → external/20-generative-agents.md（LLM 智能体+存档/回放）
  6) 验证：     用 external/_status.md 的字段格式维护内部清单；对每个引用的外部 URL 记录 checked_at/http_status。
```

### D.3 外部资料中可复用的“主 tick 调用链”参考（基于已抓取原文的抽象）

```
World.step(dt):
  ├─ Environment.tick(dt):           # 低频/分块
  │    ├─ PlateSim.move_plates()     # davidar: 整像素离散移动；Red Blob: 方向向量
  │    ├─ Erosion.run()              # elevation -= 0.05*water^0.8*slope^2
  │    └─ Climate.update()           # MSLP → blur → wind → temp → precip (月/季)
  ├─ Ecology.tick(dt):               # Lotka-Volterra, dt=0.1
  ├─ Settlement.tick(dt):            # neighborly/Village 风格：事件+关系+职业
  └─ MacroHistory.tick(season/year)  # Worlds 式 8 档速度；polities/culture/language
```

（注：此链为对已抓取外部资料的归纳，不是仓库内已有实现——本仓库无代码。）

## E. 证据锚点索引（符号/要点 + 路径:行号，逐条真实）

### E.1 仓库本体（README.md）

1. 项目标题与简介 — `repos/37-procgen-links/README.md:1-2`
2. 分类 `## Link Collections / Wikis` — `README.md:4`
3. 第 1 条链接（resources.json） — `README.md:6`
4. 第 2 条链接（PCG Wiki） — `README.md:7`
5. 第 3 条链接（nikiv wiki，实测 402） — `README.md:8`
6. 第 4 条链接（Amit Patel Pinboard，验证码） — `README.md:9`
7. 第 5 条链接（RogueBasin Articles） — `README.md:10`
8. `## ProcGen Practitioner Blogs` — `README.md:12`
9. Here Dragons Abound — `README.md:15`
10. forhinhexes — `README.md:16`
11. Undiscovered Worlds — `README.md:17`
12. mewo2（站点已改名） — `README.md:18`
13. Red Blob Games — `README.md:19`
14. Azgaar — `README.md:21`
15. BorisTheBrave — `README.md:22`
16. `## World Generation` — `README.md:26`
17. `Procedural History` 列表项 — `README.md:28`
18. Worlds + WorldHistorySim（同一行两条） — `README.md:29`
19. Acko Making Worlds Introduction — `README.md:30`
20. Songs of the Eons — `README.md:31`
21. `Social Simulation` 子项 — `README.md:32`
22. neighborly — `README.md:33`
23. Village — `README.md:34`
24. Generative Agents — `README.md:35`
25. `Fibonacci Sphere` 列表项 — `README.md:36`
26. Extreme Learning 斐波那契球 — `README.md:37`
27. Red Blob Delaunay+Voronoi on a sphere — `README.md:38`
28. Red Blob Procedural map generation on a sphere — `README.md:39`
29. `Square tiled planet` 列表项 — `README.md:40`
30. Red Blob Wraparound square tile maps on a sphere — `README.md:41`
31. Red Blob Planetary Dungeon — `README.md:42`
32. Catlike Coding Cube Sphere — `README.md:43`
33. Acko Making Worlds 1 — `README.md:44`
34. Gaseous Giganticus — `README.md:45`
35. Andrew Willmott Tech Notes — `README.md:46`
36. earthgen-old — `README.md:47`
37. Experilous blog (Wayback) — `README.md:48`
38. Patrick Celentano planet-sim-part-1 — `README.md:49`
39. davidar sim-glsl — `README.md:50`
40. Shadertoy 主演示（SimEarth GPU） — `README.md:51`
41. Shadertoy Tectonics — `README.md:52`
42. Shadertoy Protoplanet — `README.md:53`
43. Shadertoy Hydraulic Erosion — `README.md:54`
44. Shadertoy Global Wind circulation — `README.md:55`
45. Shadertoy Erosion on a Sphere — `README.md:56`

### E.2 抽取正文/核验表/工具锚点

46. 板块种子 N 10–50 — `external/_extracted/39.md:40`
47. 随机填充算法 — `external/_extracted/39.md:59-118`
48. 造山阈值 -0.75 决策表 — `external/_extracted/39.md:144-160`
49. 板块代码 bug 与参数锁死 — `external/_extracted/39.md:170`
50. 河流代码可复用于球面图 — `external/_extracted/39.md:196`
51. 立体投影做球面 Delaunay — `external/_extracted/38.md:23-28`
52. “改输入不改算法”原则 — `external/_extracted/38.md:26`
53. 质心替代外心 — `external/_extracted/38.md:53`
54. 柏拉图立体奇点表 — `external/_extracted/41.md:27-34`
55. cube→sphere 归一化与失真 — `external/_extracted/41.md:52-56`
56. 立方体面坐标（row/col + orientation） — `external/_extracted/41.md:66-73`
57. tangent adjustment π/4·atan(w) — `external/_extracted/41.md:79-85`
58. 三类失真不可兼得 — `external/_extracted/41.md:92`
59. 全局 tile id 编解码 — `external/_extracted/42.md:18-27`
60. 并行 BFS vs 串行 BFS — `external/_extracted/42.md:87-111`
61. 门扫描条件与 (room,room) 哈希表 — `external/_extracted/42.md:141-177`
62. wrapTileId 四种旋转 — `external/_extracted/42.md:269-299`
63. 双轴 wrap 抛错/回避硬问题 — `external/_extracted/42.md:257-314`
64. 斐波那契球公式 — `external/_extracted/37.md:35-43,104-122`
65. ε 阶梯表 — `external/_extracted/37.md:154`
66. δ* 3.09→3.35 对比 — `external/_extracted/37.md:189-199`
67. ε=0.36 平均最近邻最优 — `external/_extracted/37.md:219-223`
68. CubeSphere Side 结构 — `external/_extracted/43.md:90-92`
69. 替代映射公式与代码 — `external/_extracted/43.md:664-686`
70. QuadCube 选型 — `external/_extracted/44.md:32-42`
71. Chunked LOD 四叉树 — `external/_extracted/44.md:50-58`
72. Spore cube map Jacobian / 大圆性质 — `external/_extracted/46.md:20-28`
73. 高度图阴影单遍线性扫描 — `external/_extracted/46.md:48-50`
74. Voronoi 多边形 CPU 瓶颈 — `external/_extracted/49.md:29-49`
75. 计算便宜、内存昂贵 — `external/_extracted/49.md:106-108`
76. 陨坑五层 LOD 公式 — `external/_extracted/50.md:23-32`
77. 板块离散移动 — `external/_extracted/50.md:64-70`
78. 流功率侵蚀公式 — `external/_extracted/50.md:78-82`
79. MSLP 公式与模糊 — `external/_extracted/50.md:96-116`
80. 温度与科里奥利风 — `external/_extracted/50.md:121-130`
81. Lotka–Volterra 生态 — `external/_extracted/50.md:140-152`
82. Azgaar 温度/海拔公式 — `external/_extracted/91.md:41-43`
83. Azgaar 群系矩阵 100×10 — `external/_extracted/91.md:48-52`
84. Azgaar 22 种群系表 — `external/_extracted/91.md:61-83`
85. 地形降水公式 — `external/_extracted/93.md:9`
86. 板块边界类型学 — `external/_extracted/92.md:3-11`
87. 12 个月河流流量 — `external/_extracted/17.md:5-7`
88. 保守 vs 创造生成器 — `external/_extracted/15.md:7-13`
89. temperature 规则权重示例 — `external/_extracted/15.md:15-28`
90. 分形抖动 Voronoi — `external/_extracted/94.md:9-102`
91. NetHack CA 四遍规则 — `external/_extracted/95.md:7-20`
92. Worlds 高度图映射 — `external/_extracted/29a.md:7-13`
93. Worlds 速度档 — `external/_extracted/29a.md:55-62`
94. Worlds 特性与 Mod — `external/_extracted/29b.md:16-26`
95. SotE 分层模拟清单 — `external/_extracted/31.md:31-41`
96. neighborly 特性/ECS/插件 — `external/_extracted/33.md:19-32,118-127`
97. neighborly 系统约束 — `external/_extracted/33.md:34-38`
98. Village OCEAN 人格 — `external/_extracted/34.md:34-37`
99. Village 受 DF 历史生成启发 — `external/_extracted/34.md:6-8`
100. Generative Agents 10 秒/步 — `external/_extracted/35.md:85`
101. Earthgen 瓦片/气候要点 — `external/_extracted/47.md:10-30`
102. 气态巨行星流体未显著提升观感 — `external/_extracted/45.md:61-68`
103. PCG 定义区分 — `external/_extracted/7.md:34`
104. RogueBasin 栏目结构 — `external/_extracted/10.md:20-29`
105. 全量状态：402 — `external/_status.md:12`
106. 全量状态：TLS 失败→Wayback — `external/_status.md:33`
107. 全量状态：Shadertoy 403 — `external/_status.md:46-51`
108. resources.json 统计 — `external/25-procgenspace-resources-json.md:9-13,14-17`
109. Dwarf Fortress 核查 — `external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`
110. 抓取脚本 `check_one.sh` — `tools/check_one.sh:1`
111. 正文抽取脚本 `extract.py` — `tools/extract.py:1`

## F. 项目专有术语 / 枚举速查

### F.1 README 分类枚举
- `Link Collections / Wikis`：索引型资源（5 条）。
- `ProcGen Practitioner Blogs`：个人/团队博客（11 条）。
- `World Generation` → `Procedural History`：程序化历史，含 `Social Simulation`（7 条）。
- `World Generation` → `Fibonacci Sphere`：球面均匀布点/球面 Voronoi（3 条）。
- `World Generation` → `Square tiled planet`：立方体球/方形瓦片球面/流体模拟/Spore 技术笔记（6 条）。
- `World Generation` 末尾独立条目：工具/文章/GPU 着色器（10 条）。

### F.2 resources.json 的 medium 枚举（原始大小写）
`Article`(135)、`Talk`(54)、`Video`(50)、`Paper`(31)、`talk`(12)、`Book`(2)、`Resource`(1)、缺失(23)。

### F.3 resources.json 高频 tags（原文拼写）
`Terrain`、`Houdini`、`Dungeon`、`Noise`、`Buildings`、`Workmode`、`Map`、`Erosion`、`Levels`、`Cities`、`Curves`、`Voronoi`、`Wave Function Collapse`、`Grammars`、`Texture`、`Maze`、`Narrative`、`Graph`、`Floor Plans`、`Cellular Automata`、`Modular`、`Animation`、`Plants`、`Point Sampling`、`Text`、`Puzzle`、`Delaunay Triangulation`、`Biomes`、`Caves`、`Simulation`、`Midpoint Displacement`、`Tiles`、`Boids`、`RNG`、`Design Aspects & Analysis`、`Music`、`Interpolation`、`Subdivision`、`Roads`、`Evolutionary Algoritms`（原文拼写）。

### F.4 外部资料术语
- **QuadCube / Cube Sphere / inflated cube map**：立方体六面网格投影到球面（`external/_extracted/44.md:32`、`external/_extracted/46.md:20`）。
- **Fibonacci Sphere / Fibonacci Lattice / Golden Spiral**：球面均匀布点公式（`external/_extracted/37.md:3`、`external/_extracted/38.md:15`）。
- **Tammes problem**：最大化球面点集最小间距的数学问题（`external/_extracted/37.md:78`、`external/_extracted/38.md:19`）。
- **Voronoi / Delaunay / Delaunator / d3-geo-voronoi**：球面剖分工具（`external/_extracted/38.md:43,65`）。
- **Chunked LOD / quadtree**：Acko 的渲染层级方案（`external/_extracted/44.md:50`）。
- **SPH（Smoothed-Particle Hydrodynamics）**：Celentano 的粒子地壳/流体方案（`external/_extracted/49.md:84-100`）。
- **MSLP**：mean sea-level pressure（`external/_extracted/50.md:92`）。
- **Stream power law**：河流功率侵蚀定律（`external/_extracted/50.md:78`）。
- **Lotka–Volterra**：三物种生态方程（`external/_extracted/50.md:140`）。
- **Whittaker diagram**：温度×降水群系图（`external/_extracted/91.md:5`）。
- **OCEAN model**：大五人格（`external/_extracted/34.md:34-37`）。
- **ECS**：Entity-Component-System（neighborly，`external/_extracted/33.md:23`）。
- **low-fidelity social simulation**：neighborly 对自身社会模拟的定位（`external/_extracted/33.md:22`）。
- **emergent narrative**：neighborly 的研究目标（`external/_extracted/33.md:10`）。
- **forked simulation / memory stream**：Generative Agents 的存档/初始化术语（`external/_extracted/35.md:63,131`）。

## G2. 补充字段表与公式（抓取/核验流程 + 球面采样）

### G2.1 抓取状态记录 `external/_status.tsv` 的列

| 列 | 名称 | 语义 | 示例 | 备注 |
|---|---|---|---|---|
| 1 | `idx` | README URL 序号（行号之一） | `6`、`29`、`37` | 与 `external/_raw/<idx>.body`、`external/_extracted/<idx>.md` 同名 |
| 2 | `url` | README 原文 URL | `https://www.redblobgames.com/` | 不改写 |
| 3 | `http_code` | curl `%{http_code}` | `200`、`402`、`403`、`000` | `000` 表示传输层失败 |
| 4 | `size_download` | 下载字节数 | `53725` | 0 即未取到内容 |
| 5 | `content_type` | 响应 Content-Type | `text/html; charset=UTF-8` | `text/plain` 11 字节为 Cloudflare 拦截体 |
| 6 | `url_effective` | 跟随重定向后的最终 URL | `https://patrickcelentano.com/blog/...` | 用于识别改版/迁移 |
| 7 | 错误备注（失败行） | curl 退出码与信息摘要 | `curl_exit_35: schannel ... SEC_E_ILLEGAL_MESSAGE` | 仅失败时追加在末列 |

### G2.2 抽取元数据 `external/_extracted/_meta.json` 字段

| 字段 | 类型 | 语义 | 示例 |
|---|---|---|---|
| 键 | string | 抽取文件序号 | `"39"` |
| `title` | string | 页面 `<title>` 文本 | `"Procedural map generation on a sphere"` |
| `selector` | string | 命中的正文选择器 | `main`、`.entry-content`、`article`、`body` |
| `chars` | number | 抽取正文 Markdown 字符数 | `12543` |
| `plain_chars` | number | 选择器纯文本字符数（对照用） | — |

### G2.3 本报告证据卡的固定小节（再述）

每张 `external/NN-*.md` 均含：标题、对应仓库条目（README 行号+原 URL）、作者/站点、抓取状态、原文链接、对应自研支柱、一句话价值、核心要点（带 `external/_extracted/NN.md:行`）、关键公式/算法/参数、可迁移结论、原文摘录（带行号引文）、抓取备注与局限。该结构保证“来源—原文—结论—局限”四段可分离，下游可只信“带行号的部分”。

### G2.4 球面均匀布点标准实现（Extreme Learning 原文代码语义）

```
from numpy import arange, pi, sin, cos, arccos
n = 50
goldenRatio = (1 + 5**0.5)/2
i = arange(0, n)
epsilon = 查阶梯表(n)            # 0.33 / 1.33 / 3.33 / 10 / 27 / 75 / 214
theta = 2*pi * i / goldenRatio
phi = arccos(1 - 2*(i + epsilon)/(n - 1 + 2*epsilon))
x, y, z = cos(theta)*sin(phi), sin(theta)*sin(phi), cos(phi)
```

- 取 `epsilon = 0.5` 即 canonical lattice（`external/_extracted/37.md:106-120`）；取 `epsilon = 0.36` 则优化平均最近邻（`external/_extracted/37.md:219-223`）。
- 指标：`δ_min(n)=min_i δ_i`，`δ*(n)=√n·δ(n)`；表值 canonical 3.09、offset 最高 3.35、Coulomb/Log Energy 3.37（`external/_extracted/37.md:98-100,189-199`）。

### G2.5 分形抖动 Voronoi 自适应终止（BorisTheBrave 原文语义）

```
influence_radius = 2 * sqrt(2) * s          # s = cell_size(layer)
radius = 3                                   # 检查 ±3 格可覆盖影响半径内所有 site
possible_roots = { root(layer, cell) : |site(layer,cell) - p| <= influence_radius }
if len(possible_roots) == 1: 当前层即可安全停止（更深层不会改变结果）
else: 继续下一层，直到 max_depth
```

（`external/_extracted/94.md:106-168`）——该性质等价于“用有限层近似分形边界，误差只在少数边界点”。

### G2.6 方块世界/圆盘世界的失真取舍（Acko & Red Blob）

- 柏拉图立体：奇点越少→单点失真越大、奇点越多→单点失真越小但拓扑约束越强（十二面体 20 个 36° 奇点最小但不可规则铺贴五边形面，`external/_extracted/41.md:34`）。
- 立方体球角点：只有 3 格相交（其他为 4 格），决定其失真不可消除（`external/_extracted/43.md:632`）。
- cube map 投影使 cube 空间直线 = 球面大圆，故玩法可在 2.5D 平面上处理并只在跨面处 wrap（`external/_extracted/46.md:26`）。
- 经纬网格在极点格距趋近 0，比 cube map 更差（`external/_extracted/44.md:42`）。

## G. 未验证项与待核验清单

1. **仓库历史版本**：本地 `repos/37-procgen-links` 为浅克隆（`git rev-list --count HEAD` = 1）；GitHub API 显示 10 次提交，未逐次查看 diff，不能排除早期提交含 Dwarf Fortress/Tarn Adams 相关链接（`external/27-dwarf-fortress-tarn-adams-in-repo.md:32`）。
2. **Shadertoy 6 条（`README.md:51-56`）**：直连 403，Wayback 亦 429/压缩未解码；未取得 GLSL 源码，无法核实与 davidar 文章的一致性。
3. **GitHub Issues**：API 显示 open_issues_count = 1，本次未读取 issue 内容。
4. **mewo2 旧博客**：`https://mewo2.com/notes/terrain/` 返回 404；README 链接时的原始内容（“Generating fantasy maps” 系列）未通过 Wayback 补抓，是否仍在其他路径不明。
5. **Experilous 真实文章**：Wayback 快照抓到的是停更博文（`external/_extracted/48.md`），真正的 “procedural-planet-generation” 文章在 `external/_extracted/39.md:238` 的链接中指向另一 Wayback 时间戳，本次未抓。
6. **资源卡中的二级文章**：Azgaar Biomes、forhinhexes Tectonics/Rain、BorisTheBrave 两篇均为从首页/引文发现的二级链接，非 README 直接列出的 URL；其正文抽取字符数偏少（forhinhexes 两篇 1.2k/1.5k），可能漏掉图片内文字。
7. **Blogspot/WordPress 首页**：Here Dragons Abound、forhinhexes、Undiscovered Worlds、Frozen Fractal 只抓到首页最新一篇；更早文章未抓。
8. **resources.json 条目 187/188/193 的 YouTube 内容**：未抓取字幕/页面，无法确认演讲中是否涉及 Metadata-driven RAWs / Story Sifting。
9. **GitHub API 元数据**：仓库无 LICENSE 字段（license = None），无 topics；stars=3、forks=0、created 2023-05-28，为 2026-12-17 查询时点值，可能变化。
10. **外部文章数值公式**：davidar、Azgaar、forhinhexes、Red Blob 的公式均为原文转写；部分为作者经验/艺术近似，未经本报告独立复现验证；`external/_extracted/*.md` 中代码块的换行/缩进受 HTML 抽取影响，引用时以“数值与条件”为准。
11. **语言与许可证**：README 未声明许可证；引用外部内容时遵循各站版权（本次仅用于研究性摘要与短引文）。
12. **抓取结果的时效性**：所有 HTTP 状态为 2026-12-17 当天；链接可能随后变化，重访前请核对 `external/_status.md` 的日期说明。
## H. 分类统计、Top 外部资料逐篇提炼与引用规范

### H.1 42 条链接的分类统计（本报告归类，`[归纳]`）

| 大类 | 子类 | 条数 | README 行 | 代表条目 | 抓取可读（本次） |
|---|---|---|---|---|---|
| 链接集合/维基 | 索引、Wiki | 5 | 6–10 | resources.json、PCG Wiki、RogueBasin | 3/5（`README.md:8` 402，`README.md:9` 验证码） |
| 从业者博客 | 地图/世界生成作者 | 11 | 14–24 | Red Blob、Here Dragons Abound、Azgaar、BorisTheBrave、forhinhexes | 10/11（`README.md:14` JS 不可读；`README.md:18` 已改名） |
| 程序化历史 | 历史/文明模拟器 | 4 | 29–31,30 | Worlds、WorldHistorySim、Songs of the Eons、Acko 引言 | 5/5（含 `README.md:29` 的两个 URL） |
| 社会模拟 | 人物/LLM | 3 | 33–35 | neighborly、Village、Generative Agents | 3/3 |
| 球面几何 | Fibonacci Sphere + Square tiled planet | 9 | 37–46 | Red Blob×5、Extreme Learning、Catlike Coding、Acko、Gaseous Giganticus、Willmott | 9/9（`README.md:37` 经 Wayback） |
| 工具/文章/GPU 演示 | 星球生成器、博客、Shadertoy | 10 | 47–56 | earthgen-old、Experilous、Celentano、davidar、Shadertoy×6 | 4/10（Shadertoy 6 条 403；Experilous 快照为停更文） |
| 合计 | — | **42** | 6–56 | — | 34/42 直连 200；加 Wayback 共 35/42 可达 |

> 注：`README.md:29` 一行两 URL 使“程序化历史”行数 29–31 只占 3 行但 URL 4 个；上表合计以 URL 计。

### H.2 15 篇 Top 外部资料的“核心公式/思想/可迁移结论”一句话提炼

| # | 资料 | 核心公式/思想 | 可迁移结论 | 卡片 |
|---|---|---|---|---|
| 1 | davidar sim-glsl | 侵蚀 `0.05·w^0.8·s²`；MSLP `1012.5-6cos(latπ/45)`；温度 `40tanh(2.2e^{-0.5((lat+5s)/30)²})-15-(mslp-1012)/1.8+1.5·land-4·elev`；风 `15sin(latπ/180)(-g.y,g.x)-g`；生态 `dt=0.1` | 环境公式可直接低成本移植，先近似后精确 | `external/11-davidar-sim-glsl.md` |
| 2 | Red Blob planet generation | 板块随机填充 N=10–50；`Δd<-0.75` 造山；三距离场插值；随机湿度 | 图上的局部规则即可产生大陆/山脉；阈值必须可调 | `external/01-redblob-planet-generation.md` |
| 3 | Red Blob Delaunay+Voronoi | 立体投影→2D Delaunay→反投影→南极补点；质心代替外心 | 改输入不改算法；区域图比栅格更适合沿边系统 | `external/02-redblob-delaunay-voronoi-sphere.md` |
| 4 | Red Blob Planetary Dungeon | `id=face·N²+x·N+y`；门扫描 `(room,room)` 哈希表；单轴 wrap 四旋转 | 房间生成与门解耦、tile id 整数化 | `external/04-redblob-planetary-dungeon.md` |
| 5 | Red Blob square tiling | 柏拉图立体奇点表；跨面三类转换；面积/长宽/角度三不可兼得 | 球面方形网格需显式朝向与失真校正 | `external/03-redblob-square-tiling-sphere.md` |
| 6 | Extreme Learning 斐波那契球 | `ε` 偏移阶梯表；`δ*` 3.09→3.35；平均最近邻 `ε=0.36` | 一行改动可显著提升球面采样质量；参数可外置 | `external/05-extremelearning-fibonacci-sphere.md` |
| 7 | Catlike Coding Cube Sphere | 替代映射 `p·sqrt(1-((p²).yxx+(p²).zzy)/2+(p²).yxx(p²).zzy/3)` | Unity 程序化网格可直接照做；角点失真不可消 | `external/06-catlikecoding-cube-sphere.md` |
| 8 | Willmott Tech Notes | cube map 直线=大圆；高度图阴影单遍 row-scan | 球面玩法可退化为 2.5D；单遍扫描做地形阴影 | `external/09-willmott-tech-notes.md` |
| 9 | Azgaar Biomes | `T=coastal-(h-0.2)·20`；矩阵 `100×10`、modifier 12、22 群系 | 群系查表数据化，Mod 友好；注意岛屿尺度假设 | `external/12-azgaar-biomes.md` |
| 10 | Celentano planet-sim | Voronoi→compute shader→SPH；内存比算力贵 | 架构选型要按瓶颈换；地壳形变代价高 | `external/10-patrickcelentano-planet-sim-1.md` |
| 11 | Acko Making Worlds 1 | quadcube；chunked 四叉树 LOD；chunk 数据互不依赖 | chunk 化可同时服务渲染、流式加载与存档 | `external/07-acko-making-worlds-1.md` |
| 12 | neighborly README | 低精度社会模拟；ECS；`load_plugin(sim)`；不建模位置 | 宏观历史层可脱离微观位置；插件即注册函数 | `external/18-neighborly.md` |
| 13 | BorisTheBrave Fractal Jittered Voronoi | 分层 site+父链追溯；5×5/7×7 邻域；`2√2·s` 停止半径 | O(1)/点 分形边界，可做海岸线/国界 | `external/15-boristhebrave-fractal-jittered-voronoi.md` |
| 14 | Undiscovered Worlds river flow | 12 个月逐月累计，1/7 月不可外推 | 非局部依赖系统不能做纯本地近似 | `external/21-undiscoveredworlds-river-flow.md` |
| 15 | Worlds | 8 档速度（1 天/秒→Unlimited）；单一起点扩散；政体/语言/文化；Mod | 历史快进靠速度档与宏观抽象 | `external/16-worldhistorysim-worlds.md` |

### H.3 引用与复核规范

1. **仓库原文**：任何关于“这份清单说了什么”的结论必须给 `repos/37-procgen-links/README.md:<行>`；涉及分类/计数时同时给起始与结束行。
2. **外部原文**：任何来自外部页面的数字、公式、引语必须给 `external/_extracted/<NN>.md:<行>`（抽取文本的行号）；卡片本身也可作为二级入口（`external/NN-*.md`）。
3. **状态声明**：涉及“抓取失败/不可读”的表述必须对应 `external/_status.md` 的行或 `external/_status.tsv` 的行；不得把失败条目写成“已读”。
4. **标注约定**：`[自述]` 用于原文作者自评（如“code is buggy”）；`[归纳]` 用于本报告跨来源总结（如“双时钟”）；`[推断]` 用于无直接原文支撑的建议（如“需另找一手来源补齐 Tarn Adams 原则”）。禁止把 `[归纳]/[推断]` 写成直接引文。
5. **数字口径**：`字` 均指中文字符数（U+4E00–U+9FFF），与 `workspace/scripts/audit_deep.mjs` 的 `CJK` 正则一致；`字节` 指 curl `size_download`；`字符` 指 `tools/extract.py` 统计的正文长度。
6. **复核脚本**（只读）：`node workspace/scripts/audit_deep.mjs`（查 REPORT/SUMMARY/APPENDIX/READING_LOG/ESSENCE/notes/selfTest）；`AGENT_NOTE_ROOT=reports/37-procgen-links/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts`（notes 结构校验，均输出 `ok`）。

### H.4 对自研五大支柱的覆盖度自查（`manifest.json` 关注点对照）

| 自研支柱 | 本清单覆盖度 | 最强入口 | 缺口/说明 |
|---|---|---|---|
| 网格/环境物理 | 高 | `README.md:37-50` 共 14 条 | 缺动力气象/洋流环流方程原文（仅洋流计划，未实现：`external/_extracted/31.md:29`、`external/_extracted/49.md:118-127`） |
| 实体与 AI 调度 | 中低 | `README.md:33-35` | 无行为树/GOAP/效用 AI、无寻路正文；社会模拟多以事件规则驱动 |
| 宏观历史演化 | 中 | `README.md:29,31,33` | 有政体/文化/语言概念与速度档，但无成文规则（Worlds 多为 Planned features，`external/_extracted/29b.md:30`） |
| 数据驱动/存档/Mod | 中 | `README.md:33,29,31` | 有插件契约/群系参数/JSON 导出；缺存档版本迁移、确定性回放 |
| 性能与并行 | 中 | `README.md:44,46,49,50` | 有 GPU/单遍扫描/chunk LOD 思想；缺 CPU 多线程/任务调度/缓存实测数字（仅“10 万点偏慢”一句，`external/_extracted/38.md:57`） |

