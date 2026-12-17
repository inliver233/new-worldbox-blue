# 外部资料卡 21：Undiscovered Worlds 博客《River flow》（`README.md:17`）

- 对应仓库条目：`README.md:17`（ProcGen Practitioner Blogs 下 `https://undiscoveredworlds.blogspot.com/`）
- 抓取状态：成功。curl HTTP 200，105642 字节；正文抽取 3165 字符，见 `external/_extracted/17.md`，原始 HTML `external/_raw/17.body`
- 原文链接：https://undiscoveredworlds.blogspot.com/（首页最新文章，内容为河流流量追踪的改进）
- 对应自研支柱：网格/环境物理（水文/季节）

## 一句话价值
说明为什么“河流流量”只存 1 月与 7 月无法插值出其他月份：上游气候与本地不同，必须对 12 个月分别累计汇流。

## 核心要点（按原文）
1. **背景**：作者正在把旧区域绘制函数迁移到新的全球语境；发现旧的河流流量追踪方式不够精确（`external/_extracted/17.md:3-5`）。
2. **温度/降水可用 1 月与 7 月外推**：UW 为全球每点存 1 月与 7 月温度、降水，需要时结合行星倾角、偏心率等外推其他月份（`external/_extracted/17.md:5`）。
3. **河流流量不可外推的原因**：河流流量不只由本地决定——水从别处来，上游可能处于截然不同的气候；因此不能用“3 月降水少→流量小”的本地推理（`external/_extracted/17.md:5`）。
4. **新方案**：对全球每个点计算全年 12 个月的流量，并逐月累加到每一个下游格；这样变化才准确（`external/_extracted/17.md:7`）。
5. **验证样例**：一条穿过沙漠与苔原的长河：本地几乎无降水但全年流量稳定（源头在降水均匀的北方）；另一条河源头在苔原/北极山地，夏融雪时流量暴增（`external/_extracted/17.md:9-15`）。
6. **表现**：计划在区域级动态显示河流粗细随月份涨落（`external/_extracted/17.md:19`）。

## 关键公式 / 算法 / 参数
- 月份数 12；对每月：`flow[month][cell]` 计算后在汇流拓扑上向下游累加（原文描述，无公式）。

## 可迁移结论
- 自研 WorldBox-like 的水文若要与季节/农业/洪水联动，流量必须像“沿流向的累计和”一样逐月处理；存储代价从 2 个月×每格升到 12 个月×每格（可只对河网节点而非所有格存）。
- 这是“系统依赖方向”的明确证据：河流依赖上游集合而非本地，不能只对单格做本地函数；宏观系统设计时要注意“非局部依赖”。

## 原文摘录（关键句）
> “This is because river flow is determined by more than just information about that point on the map. The water comes from elsewhere...”（`external/_extracted/17.md:5`）
> “When the rivers are calculated, it goes through every cell on the globe and calculates how much water will be flowing for every month, and then adds that, month by month, to every downstream cell from that point.”（`external/_extracted/17.md:7`）

## 抓取备注与局限
仅抓取博客首页最新一篇；博客其他文章未抓取。无图片。
