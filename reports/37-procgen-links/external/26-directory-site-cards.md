# 外部资料卡 26：目录型/工具型条目速览（PCG Wiki、RogueBasin、donjon、Job Talle、Frozen Fractal、Nick's Blog、Mewo2、Experilous）

本卡汇总 README 中“首页/目录型”条目在本次抓取中的可读内容与状态，用于补全 42 条清单的分类综述。

| README 行 | 条目 | 抓取状态 | 要点 |
|---|---|---|---|
| `README.md:7` | PCG Wiki（`pcg.wikidot.com`） | 200，抽取 5724 字符（`external/_extracted/7.md`） | 自述是 PCG 的中心知识库与游戏目录；把 PCG 定义为“程序化生成游戏内容（影响玩法的内容）”，区别于一般 procedural generation（如光照贴图/纹理）；栏目含 Fundamentals、Level Design、World Design、Procedural Storytelling、Algorithms、Papers、Blogs 等（`external/_extracted/7.md:12-34`）。 |
| `README.md:10` | RogueBasin Articles | 200，抽取 9222 字符（`external/_extracted/10.md`） | 按 Development / Design / Implementation 分类的 Roguelike 文章总目录；Implementation 下含 Map（BSP、CA 洞穴、Voronoi 荒野、DLA）、AI（需求驱动 AI、Dijkstra Maps）、FOV、时间管理（优先队列/能量制回合调度）等；Extensibility 含 ECS、Rule and Event Systems（`external/_extracted/10.md:20-29,204-333`）。 |
| `README.md:20` | donjon RPG Tools | 200，抽取 12810 字符（`external/_extracted/20.md`） | 一堆随机生成器：Markov Name Generator、Fractal World Generator、Random Weather Generator、Fantasy World Generator、Medieval Demographics Calculator、Random Dungeon Generator 等（`external/_extracted/20.md:8-30`）。工具入口，无文章正文。 |
| `README.md:24` | Job Talle | 200，抽取 4754 字符（`external/_extracted/24.md`） | 博客文章列表：Distance field transparency、Digital koi breeding、Random procedural generation、Evolving Lindenmayer systems、Simulating hydraulic erosion、Simulated ecosystems、Swarm behaviour、Cubic noise、Layered voxel rendering、Convolutional textures（`external/_extracted/24.md:4-84`）。 |
| `README.md:23` | Frozen Fractal | 200，抽取 515 字符（`external/_extracted/23.md`） | 首页仅显示最新一篇《Around The World, Part 26: Biomes》（2025-09-26）：为无生气的地形加植被/群系（`external/_extracted/23.md:4-8`）。 |
| `README.md:14` | Nick's Blog | 200，但正文为 JS 动态内容（抽取仅 25 字符，`external/_extracted/14.md`） | 仅得站点标题 “Nick's Blog – Projects in Math, Science and Programming”。需浏览器渲染，curl/静态抽取不可读。 |
| `README.md:18` | mewo2.com | 200，抽取 457 字符（`external/_extracted/18.md`） | 站点已变为 Martin O'Leary 的个人主页（“I help people think about technology… Head of Studio at the Pervasive Media Studio”，`external/_extracted/18.md:4-12`）；README 链接的原博客内容已不在该路径（本次探测 `https://mewo2.com/notes/terrain/` 返回 404）。 |
| `README.md:48` | Experilous 博客（Wayback 2019-08-30 快照） | 200，抽取 2747 字符（`external/_extracted/48.md`） | 快照抓到的是作者宣布停止 Make It Tile / Worldbuilder 开发、加入 Paradox 的博文，而非星球生成正文（`external/_extracted/48.md:3-11`）。Red Blob 文章引用的实际星球生成文章另在 Wayback 路径 `.../post/procedural-planet-generation`（`external/_extracted/39.md:238`）。 |

## 可迁移结论
- 目录型资源（PCG Wiki、RogueBasin）适合做“按问题检索”的入口：如要新增洞穴层→查 RogueBasin Map 栏；要接入 ECS→查 RogueBasin Extensibility 栏。
- 多个博客链接只抓到首页最新文（Blogspot/WordPress 特性）；若团队要引用具体算法，应把文章级 URL 摘出来存档，而不是只存域名。
- `README.md:18`（mewo2）与 `README.md:48`（Experilous）说明“域名型链接”会随时间失效/变形，链接清单必须有抓取日期和快照（Wayback）兜底。

## 原文摘录
> “This wiki uses the term procedural content generation as opposed to procedural generation: the wikipedia definition of procedural generation includes using dynamic as opposed to precomputed light maps, and procedurally generated textures, which while procedural in scope, do not affect game play in a meaningful way.”（`external/_extracted/7.md:34`）
> “First, I am discontinuing development of two of my products, Make It Tile for Unity, and the standalone Worldbuilder for Windows.”（`external/_extracted/48.md:7`）

## 局限
本卡不含 PCG Wiki / RogueBasin 的二级文章正文；Nick's Blog 因 JS 渲染未能读取；Experilous 的真实星球文章未被该 Wayback 时间戳捕获。
