# 外部资料卡 15：BorisTheBrave《Fractal Jittered Voronoi Partitions》（及 NetHack 地牢生成一文）

- 对应仓库条目：`README.md:22`（ProcGen Practitioner Blogs 下 `https://www.boristhebrave.com/`）；首页最新文为思维实验（`external/_extracted/22.md`），本卡内容来自首页归档中与程序化生成直接相关的两篇二级文章
- 作者/站点：Tommaso Checchi（BorisTheBrave.Com）
- 抓取状态：两篇均成功。`fractal-jittered-voronoi-partitions` HTTP 200（83909 字节，正文抽取 5890 字符，`external/_extracted/94.md`，原始 `external/_raw/94.body`）；`dungeon-generation-in-the-gnomish-mines-of-nethack` HTTP 200（74815 字节，抽取 1708 字符，`external/_extracted/95.md`，原始 `external/_raw/95.body`）
- 原文链接：https://www.boristhebrave.com/2026/08/29/fractal-jittered-voronoi-partitions/ ；https://www.boristhebrave.com/2026/10/18/dungeon-generation-in-the-gnomish-mines-of-nethack/
- 对应自研支柱：网格/环境物理（海岸线/区域划分）、实体与 AI（地牢生成）

## 要点（按原文）
### A. Fractal Jittered Voronoi Partitions
1. **动机**：给 Voronoi 单元加分形边界，适合海岸线；且计算高效（`external/_extracted/94.md:3`）。
2. **基础：Jittered Voronoi = Worley 噪声的“归属”版本**：无限网格每格随机放一个 site，对查询点 p 只需检查最近 5×5 个格子的 site（哈希 PRNG 生成），取最近者；无需真的构造 Voronoi 图（`external/_extracted/94.md:9-11`）。
3. **分层递归构造**：第 0 层网格边长 1 放 root sites；第 1 层网格边长 1/2 放 sites，每个第 1 层 site 找最近的第 0 层 site 作父；反复递归。每个 site 的最终分区 = 向上追溯到的 root（`external/_extracted/94.md:13-21`）。
4. **有限深度近似**：对 p 在第 depth 层找最近 site，然后向上追溯；代码给出完整 Python（含 `@cache`）（`external/_extracted/94.md:23-102`）。
5. **自适应提前终止**：若当前层所有可能影响 p 的 site（半径 `influence_radius = 2√2·s`，查 ±3 格）都属于同一个 root，则更深层不会改变结果，可停止；否则到 max_depth 近似（`external/_extracted/94.md:104-168`）。
6. **参数/复杂度**：每层常数次哈希查询（25 或 49 格）+ 向上追溯 depth 步；分层存储可按需缓存。

### B. Dungeon Generation in the Gnomish Mines of NetHack
1. **流程**：随机把 40% 格设为 floor → 4 遍元胞自动机 → 用额外走廊修补不连通洞穴（`external/_extracted/95.md:7-11`）。
2. **两态**：floor / rock；每遍统计 8 邻域 floor 数（`external/_extracted/95.md:12`）。
3. **四遍规则**（`external/_extracted/95.md:14`）：
   - Pass 1：0–2→rock；3–4→不变；5–8→floor（**原地更新/unbuffered**，避免“rock→floor 与 floor→rock 来回震荡”）；
   - Pass 2：0–4 不变；5→rock；6–8 不变（作者也不懂设计意图）；
   - Pass 3：0–2→rock；3–8 不变；
   - Pass 4：同 Pass 3（后三遍均为 buffered，全部算完再统一写回）。
4. **作用**：Pass 1 是“聚类”；Pass 3/4 是“侵蚀”，消除尖角与小孤岛（`external/_extracted/95.md:18-20`）。

## 可迁移结论
- 对自研 WorldBox-like：
  - 分形抖动 Voronoi 可作为“海岸线/国界/生态区”的 O(1)/点 生成器，且无需预生成全图——适合无限/分块世界；
  - NetHack 的 4 遍 CA 规则（尤其 Pass 1 非缓冲、其余缓冲）是生成洞穴/地下层的最小可行模板，可直接照抄并参数化。
- CA 的“buffered/unbuffered 选择”是生成稳定性的关键细节，迁移时不要忽略。

## 原文摘录
> “It has the nice property that it's very easy to compute on a per-point basis: for a point p you just find the nearest 25 grid cells, find each of their sites (via a hashed pseudo-random number generator), and then find which is nearest to your point.”（`external/_extracted/94.md:11`）
> “Pass 1 is unbuffered. Each cell is updated in place before moving to the next cell. All the rest are buffered”（`external/_extracted/95.md:16`）

## 抓取备注与局限
两篇均为 BorisTheBrave 博客二级文章（由首页归档/站内链接发现，非 README 直接 URL）；代码块在 HTML 抽取中保留了原始 Python 逻辑，缩进已整理但内容未改。
