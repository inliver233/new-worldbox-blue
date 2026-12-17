# 外部资料卡 01：Red Blob Games《Procedural map generation on a sphere》（星球程序化地图生成）

- 对应仓库条目：`README.md:39`（World Generation → Fibonacci Sphere 下第 3 条：`https://www.redblobgames.com/x/1843-planet-generation/`）
- 作者/站点：Amit Patel（Red Blob Games）；ProcJam 2018 一周实验（/x/ 系列）
- 抓取状态：成功。curl 直连 HTTP 200，53725 字节 HTML；正文抽取 12543 字符，见 `external/_extracted/39.md`，原始 HTML `external/_raw/39.body`
- 原文链接：https://www.redblobgames.com/x/1843-planet-generation/
- 对应自研支柱：网格/环境物理（世界生成）、性能与 GPU（渲染）

## 一句话价值
把“在一个 Voronoi 球面网格上从零生成一颗星球”压缩成一条 7 步管线：抖动点 → 板块 → 板块运动造山 → 生物群系 → 渲染 → 河流，并公开了每一步的失败与参数取舍。

## 核心要点（按原文）
1. **等距点要加抖动**：作者先花 11 小时做均匀分布点，随后发现“均匀分布看起来无聊（Evenly distributed points look boring!）”，于是给点加随机抖动（`external/_extracted/39.md:20-26`）。
2. **噪声起步但改用板块**：3D Simplex 噪声能给每个点高度，但“不够有趣”；改用构造板块法，遵循 Andy Gainey 等人的路线，目标是“simplest thing that could possibly work”（`external/_extracted/39.md:30-40`）。
3. **板块分配：随机填充而非 BFS**：在 `numRegions` 个 Voronoi 区域中随机选 N 个种子（N 取 10–50 较合理），然后做“随机填充”——每次从队列中随机取一个元素扩展，而非 BFS 的队首或 DFS 的队尾；理由是 BFS 的板块边界“有点平滑”，随机填充边界更好（`external/_extracted/39.md:40-122`）。
4. **板块运动造山规则**：给每块板块随机方向向量；比较边界两侧运动方向，若相邻区域距离减小则造山、增大则海岸线。初版对任何微小运动都触发山脉导致“每块板块最后都有陆地边界”，作者加入阈值 **Δdistance < -0.75** 才造山（`external/_extracted/39.md:132-160`）。作者自评 0.75 是任意值、待调。
5. **板块内部插值**：板块内部用三个距离场插值（引 2017 年博文），并把每块板块中心先设为 ocean 或 coastline 再算距离场以改善结果（`external/_extracted/39.md:149,166`）。
6. **已知 bug 与参数锁死**：2022 年更新承认板块代码有 bug，导致当时效果不佳；但“其余参数都是围绕有 bug 的代码调出来的”，修复并不容易（`external/_extracted/39.md:170`）。
7. **生物群系走捷径**：本可用大气模拟算湿度，但时间耗尽，改为给每块大陆板块随机分配湿度，再查表得群系（`external/_extracted/39.md:180`）。
8. **河流代码不改即可跑在球面图结构上**：作者在 mapgen4 里的河流代码作用在 graph 而非 grid，球面地图也是图，因此无需修改；只是球面河流渲染要重写（`external/_extracted/39.md:196-206`）。
9. **渲染兜底**：没有现成轮廓渲染器可用，用 regl.js 重写；WebGL 不支持不同线宽，用 alpha 透明度模拟河流宽度；河水入海的重绘冲突用“河水改成浅海同色”糊过去（`external/_extracted/39.md:184-218`）。

## 关键公式 / 算法 / 参数
- 板块数 `N ∈ [10, 50]`（原文：`setting N between 10 and 50 seemed reasonable`）。
- 随机填充伪代码见 `external/_extracted/39.md:59-118`：`queue` 初始为板块种子集合，循环 `queue_out` 从 0 到 `numRegions`，用 `randInt` 随机选 `pos` 与 `queue[queue_out]` 交换后扩展邻居；`r_plate[neighbor_r] === -1` 才认领。
- 板块边界造山判定表（`external/_extracted/39.md:144-160`）：最终版 `Δdistance < -0.75` 时 land+land→mountain、land+ocean→mountain、ocean+ocean→coastline；否则 land+ocean→coastline、ocean+ocean→ocean、land+land→do nothing。

## 可迁移结论
- 对自研 WorldBox-like：球面/或大世界地图的板块层不必精确地球物理；“随机填充 + 边界距离变化阈值”就是几十行可落地的低成本造山方案，且阈值是必须可调的 Mod 参数。
- 图结构（region graph）优先于栅格：河流、道路、群系等系统只要建立在“点-邻接-边”图上，就天然可复用到平面/球面/六边形多种网格。
- 世界生成系统要留“退化路径”（随机湿度、同色海水）以保证时间预算内可交付；但要标注为临时近似。

## 原文摘录（关键句）
> “Once I started working on the maps, the first thing I noticed is that all the time I spent finding evenly distributed points was wasted. Evenly distributed points look boring!”（`external/_extracted/39.md:20`）
> “It turns out my code for this is buggy, and that's probably why I had poor results. Unfortunately, the rest of the parameters in the generator are tuned based on the buggy code”（`external/_extracted/39.md:170`）

## 抓取备注与局限
原文内嵌大量交互 demo 与图片，纯文本抽取丢失了示意图；关键数值与规则以正文表格和代码块为准。页面中另有大量“More reading”外链（板块构造/气候），未逐一抓取。
