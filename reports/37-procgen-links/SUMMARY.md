# 37-procgen-links 精炼摘要

- 项目：procgen_links | 来源：https://github.com/Flokey82/procgen_links | commit：f2e42dd9b561129be1516522cbc9cb88bf8fc125（2026-03-08） | 许可证：无（GitHub API license=null）
- 技术栈：纯 Markdown 链接清单（无代码/无构建） | 规模：1 个文件（README.md，56 行、2515 字节）、42 个 URL；上游共 10 次提交（2023-05-28→2026-03-08）
- 架构范式：无代码架构；资料按“Link Collections/Wikis（5）→ Practitioner Blogs（11）→ World Generation（26，含 Procedural History/Social Simulation、Fibonacci Sphere、Square tiled planet 三个子簇）”三层手工分类
- 一句话定位：程序化生成与世界生成资料的“入口索引”，指向 Red Blob Games、Here Dragons Abound、Azgaar、Worlds、SotE、neighborly、Village、Generative Agents 等作者与项目
- 成熟度：低频维护/个人书签（依据：10 次提交跨约 2.75 年，无 LICENSE/无 issue 讨论；README 与上游 main 一致）

## 五大精华
1. **分类即检索路径**：README 三层结构（索引→作者→专题，`repos/37-procgen-links/README.md:4,12,26`）可直接映射为“先索引、再作者、后文章”的检索顺序；`README.md:6` 的 resources.json 是 308 条可机读的二级索引（`external/25-procgenspace-resources-json.md:9-17`）。
2. **球面 Voronoi 的“改输入不改算法”**：立体投影→2D Delaunay→反投影→南极补点，区域顶点用质心（`external/_extracted/38.md:23-53`）；板块用随机填充+`Δdistance<-0.75`造山（`external/_extracted/39.md:40-160`）。
3. **全流程环境公式可直接抄**：davidar 的流功率侵蚀 `elevation -= 0.05·water^0.8·slope^2`、MSLP/温度/科里奥利风、Lotka–Volterra 生态（`external/_extracted/50.md:81,96-130,143-147`）；Azgaar 的温度×降水 100×10 群系矩阵（`external/_extracted/91.md:41-83`）。
4. **cube-sphere 跨面与 LOD**：tile id `face·N²+x·N+y` + 朝向旋转表（`external/_extracted/42.md:18-27,269-299`）；quadcube+chunked 四叉树 LOD（`external/_extracted/44.md:44-58`）；Spore 证明 cube 空间直线=球面大圆（`external/_extracted/46.md:26`）。
5. **宏观历史靠“低精度社会模拟”与速度档**：neighborly 数分钟跑数百年、不建模实体位置、`load_plugin(sim)` 插件（`external/_extracted/33.md:22,38,118-127`）；Worlds 8 档速度从 1 天/秒到 Unlimited（`external/_extracted/29a.md:55-62`）。
6. **球面均匀布点的最小改进**：斐波那契球 canonical 公式 + 中点规则 `(i+0.5)/n` 使 `δ*=3.09`；沿极轴加偏移 `ε`（阶梯表）把最小最近邻提到最高 3.35（+8%），平均最近邻最优为 `ε=0.36`（`external/_extracted/37.md:104-199,219-223`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 温度×降水群系矩阵 + 地形降水公式 `ΔP=max(0,0.005z−7.6)`（`external/_extracted/91.md:48-52`、`external/_extracted/93.md:9`）
- [Must] 规则化 CA 洞穴（40% floor + 4 遍 CA，Pass 1 非缓冲）（`external/_extracted/95.md:7-20`）
- [Must] 插件契约 `load_plugin(sim)` + 数据表 + 参数配置（`external/_extracted/33.md:118-127`、`external/_extracted/29b.md:26`）
- [Should] 板块随机填充 + 阈值造山 + 三距离场插值（`external/_extracted/39.md:59-160`）
- [Should] 逐月河流流量从上游累计（不可由 1/7 月外推）（`external/_extracted/17.md:5-7`）；生成器保守规则+`temperature`权重（`external/_extracted/15.md:7-28`）
- [Should] 球面 Delaunay：立体投影 + 未修改 2D Delaunay + 南极补点，物理区域顶点用质心（`external/_extracted/38.md:23-53`）
- [Nice] 分形抖动 Voronoi 海岸线（每层查 5×5/7×7 格 + 父链追溯，`external/_extracted/94.md:11,124-151`）；Azgaar 22 种群系表（`external/_extracted/91.md:61-83`）

## 避坑与不要照抄 Top 3
- 不要照抄 Red Blob 的 `-0.75` 阈值与“围绕 bug 调出来的参数”（作者自承代码有 bug，`external/_extracted/39.md:170`）；均匀点要加 jitter（`external/_extracted/39.md:20`）。
- 不要默认“加物理/加多边形=更好”：Voronoi 多边形 CPU 太慢、cubemap compute shader 板块不形变（`external/_extracted/49.md:29-81`）；加流体动力学未显著改善气态行星观感（`external/_extracted/45.md:66`）。
- 不要照抄 Azgaar 的“海岸均温代替纬度”到大陆尺度（作者自评只关注颜色，`external/_extracted/91.md:57`）；河流/气候不能做纯本地近似（`external/_extracted/17.md:7`）。

## 清单分类与必读 Top
- Link Collections/Wikis（5 条，`README.md:4-10`）Top：`README.md:6` resources.json（308 条，Article 135/Talk 66/Video 50/Paper 31，41 个标签，`external/25-procgenspace-resources-json.md:9-17`）、`README.md:10` RogueBasin。
- Practitioner Blogs（11 条，`README.md:12-24`）Top：Red Blob（`README.md:19`）、Azgaar（`README.md:21`）、Here Dragons Abound（`README.md:15`）、for h in hexes（`README.md:16`）。
- Procedural History/Social Simulation（7 条，`README.md:28-35`）Top：neighborly（`README.md:33`）、Worlds（`README.md:29`）、Songs of the Eons（`README.md:31`）、Village（`README.md:34`）。
- Fibonacci Sphere / Square tiled planet（9 条，`README.md:36-46`）Top：Red Blob 球面生成（`README.md:39`）、Red Blob Delaunay+Voronoi（`README.md:38`）、Extreme Learning（`README.md:37`）、Red Blob Planetary Dungeon（`README.md:42`）、Catlike Coding Cube Sphere（`README.md:43`）、Acko Making Worlds 1（`README.md:44`）。
- GPU/工具/文章（10 条，`README.md:47-56`）Top：davidar sim-glsl（`README.md:50`）、Patrick Celentano（`README.md:49`）、earthgen-old（`README.md:47`）、Willmott Tech Notes（`README.md:46`）；Shadertoy 6 条未读。
- 《矮人要塞》/Tarn Adams 原则（任务关注点）：本清单 **无条目**（`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`），最近入口为 neighborly/Village 的二手提及。

## 独特亮点（其他项目没有的）
- 唯一一份把“球面几何→板块→气候→群系→社会模拟→历史”串成 42 条入口的清单，且直接点名 neighborly 以 Dwarf Fortress/RimWorld/WorldBox 为灵感（`external/_extracted/33.md:12`）。
- 链接质量的一手核验：42 条全部实测状态并落盘（`external/_status.md`），含 TLS 失败改用 Wayback、403/402/验证码如实记录。
- 把“世界生成”与“社会模拟/历史”放在同一份清单里：从地形/气候到 neighborly/Village/Generative Agents 的跨越，是其他单点项目资料不具备的组合视角（`README.md:28-35`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 用“平铺数组地块层 + 数据表（群系矩阵/规则权重）+ 插件注册”作为世界模拟的地基（`external/_extracted/91.md:48-52`、`external/_extracted/33.md:118-127`）。
- 环境层先抄 davidar 公式（侵蚀/气候/生态），以月/季低频更新，地形演化按预算帧执行（`external/_extracted/50.md:96-152`）。
- 双时钟：微观格子/人物按日（Village 事件，`external/_extracted/34.md:13-37`），宏观政体/历史按年并给 8 档速度（`external/_extracted/29a.md:55-62`）。
- 球面是第二阶段：先图（Voronoi 区域）后渲染（cube-sphere）；跨面坐标必须带朝向（`external/_extracted/41.md:66-73`、`external/_extracted/42.md:269-299`）。
- 若引入 LLM 智能体，只给高价值角色并做步进存档/分叉/回放（`external/_extracted/35.md:63-109`）。

## 局限与未验证项
- **本清单不含 Dwarf Fortress/Tarn Adams 原则、Metadata-driven RAWs、Story Sifting 条目**（检索命中 0，`external/27-dwarf-fortress-tarn-adams-in-repo.md:5-21`），仅 neighborly/Village README 二手提及 DF 与 resources.json 3 条无摘要演讲。
- 抓取：直连 200=34、402=1（`README.md:8`）、TLS 失败转 Wayback=1（`README.md:37`）、403=6（Shadertoy，`README.md:51-56`）；可达 35/42，可读且主题相关 32/42。
- 本地浅克隆仅 1 个提交（上游 10 次，未看历史 diff）；多数博客只抓首页最新一篇；公式为原文转写未独立验证。
- 清单无任何元数据（作者/年份/标签/状态），分类为本次人工判断；`README.md:18` mewo2 已改名、`README.md:48` 的 Wayback 快照内容与主题不符；Shadertoy 6 条未取得 GLSL。
- 清单不含 ECS 实现、寻路/视野正文、存档版本迁移、网络同步资料；RogueBasin 仅目录（`external/_extracted/10.md:255-290`）。

## 关键源码路径
- `repos/37-procgen-links/README.md:1-56` — 全部内容（42 链接、三层分类）
- `reports/37-procgen-links/external/_status.md:1-58` — 42 条 URL 全量核验表
- `reports/37-procgen-links/external/01-redblob-planet-generation.md` — 球面生成管线（板块/群系/河流）
- `reports/37-procgen-links/external/11-davidar-sim-glsl.md` — 全环境公式
- `reports/37-procgen-links/external/16-worldhistorysim-worlds.md` — 历史模拟速度档/Mod
- `reports/37-procgen-links/external/18-neighborly.md` — 低精度社会模拟/ECS/插件
- `reports/37-procgen-links/external/27-dwarf-fortress-tarn-adams-in-repo.md` — DF/Tarn Adams 缺口核查

## 置信度与推荐精读指数
- 置信度：高（42 条全量实测 HTTP + 27 篇证据卡逐句锚点 + 全部公式可从抽取正文复核；缺口已如实核查） | 精读指数：★★★☆☆（资料清单非实现；对世界生成/宏观模拟入门价值高，需配合具体项目报告） | 原文报告：`reports/37-procgen-links/REPORT.md`（约 10800 中文字）
