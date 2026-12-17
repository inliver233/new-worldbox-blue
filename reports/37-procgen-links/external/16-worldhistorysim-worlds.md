# 项目条目卡 16：Worlds / World History Simulator（`README.md:29`）

- 对应仓库条目：`README.md:29`（Procedural History 下：`https://github.com/Zematus/Worlds` and `https://drtardigrade.itch.io/worldhistorysim`）
- 抓取状态：GitHub 仓库页 HTTP 200（245813 字节，正文抽取 3215 字符，`external/_extracted/29a.md`，原始 `external/_raw/29a.body`）；itch.io 页 HTTP 200（35547 字节，抽取 5354 字符，`external/_extracted/29b.md`，原始 `external/_raw/29b.body`）
- 性质：Unity 世界的“人类历史模拟器”（Worlds 0.3.x，作者 DrTardigrade / Juan Bernardo Tamez Pena），开源（MIT，代码）
- 对应自研支柱：宏观历史演化、数据驱动/Mod、存档与编辑器

## 要点（按仓库页面原文）
1. **2D 细胞地形生成**：生成以大陆为基础、带半真实温度/降水/流域的世界，并按每格气候分配沙漠、森林、河流等群系；另有 3D 地球仪可视化（仅装饰性昼夜循环）（`external/_extracted/29b.md:18-19`）。
2. **人类从单一起点扩散**：由玩家选择或随机选择起点，人口向全球扩散并适应环境；不同地区人口增长、社会与技术分化；人口群可结合成政治/领土实体（polities），各自可能发展语言与文化（`external/_extracted/29b.md:21-24`）。
3. **速度档位**：模拟器模式键盘 1–8 对应 Max 1 Day/sec、7 Days/sec、30 Days/sec、1 Year/sec、10 Years/sec、100 Years/sec、1000 Years/sec 到 Unlimited（`external/_extracted/29a.md:55-62`）——范围跨 6 个数量级，是宏观历史模拟“快进”的直接参考。
4. **高度图导入管线**：支持 PSD/TIFF/JPG/TGA/PNG/BMP/PICT；至少 400×200，超过则按 2:1 缩放到 400×200；转灰度后映射到 **-15000 m ~ +15000 m**（灰度 0.5→0 m，0.2→-9000 m，0.6→3000 m）（`external/_extracted/29a.md:7-13`）。
5. **编辑与覆盖层**：编辑器提供缩放地形高度、海平面偏移、世界均温、年均降水及对应笔刷；模拟器有 Population / Polity / General 覆盖层与 Tab 子层；可切换球面/平面投影（`external/_extracted/29a.md:38-62`）。
6. **Mod 支持**：可自定义/新增群系、图层（layers）、区域元素（region elements），以及修改或新增人类可发现的科技（discoveries）（`external/_extracted/29b.md:26`）。
7. **状态**：itch 页面标注 Status = **On hold**（2022-10 后长期停更，“Extended Hiatus Oct 23, 2022”）；代码 MIT、资产 CC-BY 4.0；Made with Unity（`external/_extracted/29b.md:38-46,62`）。

## 可迁移结论
- 自研 WorldBox-like 的“历史快进”可借鉴其 8 档速度设计（从日/秒到无限）；核心是宏观 tick 与微观 tick 的频率解耦，以及“人口/政体覆盖层”作为调试手段。
- 导入真实高度图（-15000..15000 m）+ 可调海平面，是从真实世界数据生成地图的廉价入口。
- 该作“人口群→政体→语言/文化”的层级演化，是宏观系统最小模型：群体属性 + 领土 + 分化规则。

## 原文摘录
> “Humanity starts from a single place on the map, either chosen by you or random, and spreads all over the world, adapting along the way to the diverse environments.”（`external/_extracted/29b.md:21`）
> “8: Set simulation speed to 'Unlimited'”（`external/_extracted/29a.md:62`）

## 局限
仅抓取了 README 与 itch 商店页，未读源码（本报告只允许读 `repos/37-procgen-links`）；仓库自述 0.3.2.2，页面最新 devlog 停在 2022-10，可能含未公开新版本。
