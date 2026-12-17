# READING_LOG — w01-gleba-itch（逐页登记）

> 格式：`文件 | URL/来源 | 是否精读 | 要点（带行号锚点）`。所有行号对应 `web_refs/w01-gleba-itch/` 下同名文件。抓取日期 2026-12-17。

## 一、Gleba 官方页面

| # | 文件 | 来源 | 精读 | 要点 |
|---|---|---|---|---|
| 1 | `page-1.txt` | https://calandiel.itch.io/gleba | 是 | 主页：13 条 Current features（`page-1.txt:30-58`）；操作键位（`:60-74`）；元信息 Status/Platform/Rating 5.0(15)/Made with Blender,Godot,GIMP,Krita,Rust/Tags/Multiplayer 1-32/No generative AI（`:78-106`）；下载 v0.3.6 Linux 215MB / Windows 232MB（`:112-116`）；devlog 列表与社区摘要 |
| 2 | `page-2.rss` | https://calandiel.itch.io/gleba/devlog.rss | 是 | RSS：11 篇 devlog 的标题、pubDate（2025-11-29 → 2026-09-02）、摘要片段；用于版本时间线 |
| 3 | `page-3.txt` | https://calandiel.itch.io/gleba/devlog | 是 | 开发日志列表页，11 篇标题与日期，与 RSS 一致 |
| 4 | `page-4.txt` | https://calandiel.itch.io/gleba/community | 是 | 社区页：3 个版块（General 12 topics, Off-topic 2, Questions and tutorials 6）、最近更新与最近回复 |
| 5 | `page-5.txt` | .../devlog/1650277/minor-release-v036 | 是 | v0.3.6（2026-09-02，`:22`）：修 platemap 加载、改进 orogenies/rifts/LIP 外观、修 savannas、海冰拆接地/非接地、修火山岛链（`:32-40`）；"likely last patch before 0.4"（`:42`）；3 条评论（`:104-150`） |
| 6 | `page-6.txt` | .../devlog/1622791/minor-release-v035 | 是 | v0.3.5（2026-08-09）：修风带（India/Canada/China 不再过干、暂失 Dw*，`:28`）；大气渲染开关（`:30`）；开始 states/polities 生成 + Political 地图模式（`:32`）；作者在研究 0.4 资源生成（`:26`）；1 条评论（`:103`） |
| 7 | `page-7.txt` | .../devlog/1594208/minor-release-v034 | 是 | v0.3.4（2026-07-19）：LIP（`:28`）；修碎屑沉积岩稀少（`:30`）；气候数据暴露到 UI 与 modding API（`:32`）；气候变量与真彩图再平衡（`:34`）；Linux 旧 glibc 崩溃修复（`:36`） |
| 8 | `page-8.txt` | .../devlog/1576839/minor-release-v033 | 是 | v0.3.3（2026-07-06）：旧 define 默认值补全（`:28`）；`game.topo` Lua 绑定（`:32`）；土壤渗透率 Lua 绑定（`:34`）；define 跨版本兼容（`:36`）；补齐月/年均温、降水、湿度地图模式（`:38`）；修海岸热侵蚀过强（`:40`）；2 条评论（`:106-120`） |
| 9 | `page-9.txt` | .../devlog/1575847/minor-release-v032 | 是 | v0.3.2（2026-07-05）：含水层（`:28`）；珊瑚礁（`:30`）；青藏高原改进（`:32`）；Tibetan plateau 频率滑块（`:34`）；高海拔高频细节（`:36`）；Lua 地图模式（`:38`）；火山岛链略缩小（`:40`） |
| 10 | `page-10.txt` | .../devlog/1572732/minor-release-v031 | 是 | v0.3.1（2026-07-03）：非拉丁用户名修复（`:30`）；内流盆地地图模式（`:32`）；内流湖渗漏修复（`:34`）；暴露隐藏的生成开关含南北极海陆（`:36`） |
| 11 | `page-11.txt` | .../devlog/1567515/devlog-4-going-interplanetary-v030 | 是 | Devlog #4（v0.3.0，2026-06-28）：总表（`:32-54`）；湖泊/甜咸水（`:58`）；真实色彩（`:60`）；恒星系/卫星/气巨/岩质行星（`:62-66`）；12 采样/雨影（`:68`）；UI 改版（`:70-74`）；geographical regions/areas 与河流自成一类（`:76-78`）；文明落点与 Debug color 分区（`:80-84`）；独立脚本 mod（`:86`）；文件大小（`:100-106`） |
| 12 | `page-12.txt` | .../devlog/1452492/devlog-3-winds-ocean-currents-and-orbs | 是 | Devlog #3（2026-03-08）：winds/currents/新气候/新生物群系/mantle superswells/crust warping/heightmap 气候导入/球形渲染器（`:28-50`）；气候重写与 ExoPlaSim 对比（`:62`）；离开岸风与洋流动画（`:64-70`）；地转风近似（`:72`）；ITCZ/STHZ/PF（`:74-76`）；放弃纬度过滤（`:78`）；mantle superswells（`:80`）；crust warping（`:82`）；2 条评论 |
| 13 | `page-13.txt` | .../devlog/1157865/devlog-2-map-projections-and-qol-updates | 是 | Devlog #2（v0.1.1，2025-12-21）：板块运动导入黑白点（`:30`）；选项界面可模组化占位（`:32`）；Lambert/Hammer 投影（`:34`）；导出文件对话框（`:36`）；subtile 拓扑内存优化、3D 网络/物理修复、侵蚀系数重调、world upscaling 未合入（`:38`）；文件大小（`:42-46`） |
| 14 | `page-14.txt` | .../devlog/1129754/minor-release-v001f | 是 | v0.0.1f（2025-11-30）：Himalayan 造山带改进、边界特征薄 30%、地形少分形（`:30-34`）；温度异常改作用于温度（`:38`）；heightmap tooltip 修复（`:40`）；tile inspector 标签修复（`:42`） |
| 15 | `page-15.txt` | .../devlog/1122695/devlog-1-the-start-of-a-new-adventure-v001 | 是 | Devlog #1（2025-11-29）：项目愿景三层（`:30-44`）；与 SotE 关系（`:32`）；Pixel 级设备目标（`:38`）；Season Unending 例子与"对话需上下文"假设（`:48-68`）；4X/大战略要素（`:73-79`）；5 条评论（`:143-187`） |
| 16 | `profile.txt` | https://calandiel.itch.io/ | 是 | 作者自述 "I'm the author of Gleba and Songs of the Eons. Working on simulation heavy 4x games and RPGs since 2015!"；作品列表：Gleba、spicy（OpenMW 工具）、Songs of the Eons |
| 17 | `page-4.txt` 社区列表 | 同 page-4 | 是 | 社区主题入口（20 个主题全部抓取） |

## 二、社区版块（3）

| # | 文件 | 来源 | 精读 | 要点 |
|---|---|---|---|---|
| 18 | `board-general.txt` | https://itch.io/board/5334607/general | 是 | 12 个主题：置顶 Game Ideas（25 回复, 2404 浏览）、Bibliography、Small updates and screenshots；其余 9 个主题 |
| 19 | `board-off-topic.txt` | https://itch.io/board/5334609/off-topic | 是 | 2 个主题：Hi Calandiel、Waiting for a while |
| 20 | `board-questions-and-tutorials.txt` | https://itch.io/board/5827145/questions-and-tutorials | 是 | 6 个主题：crustmap/platemap 教程、风/流箭头导出、Earth、多陆块、plate movement with height map、subtile/region 导出 |

## 三、社区主题（20/20 全部精读 body.txt）

| # | 文件 | 来源 | 精读 | 要点 |
|---|---|---|---|---|
| 21 | `thread-01.body.txt` | https://itch.io/t/5553786/game-ideas | 是 | 25 回复：3D 视图 tech demo 与缩放（`:23`）；多行星实验（`:47`）；Mac 不可行（`:76`）；经纬度偏移 v0.3.0（`:80`）；heightmap 世界禁用其他生成的原因与世界编辑器计划（`:86-88`）；地图编辑器长期规划（`:104`） |
| 22 | `thread-02.body.txt` | https://itch.io/t/5613907/where-can-the-map-exports-be-found | 是 | 默认导出路径 `AppData\Roaming\Godot\app_userdata\gleba\user_data\cache`（`:7-10`）——确证 Godot |
| 23 | `thread-03.body.txt` | https://itch.io/t/6078859/mac-build | 是 | 无 Mac 版：需 Mac 硬件与构建管线（`:6`） |
| 24 | `thread-04.body.txt` | https://itch.io/t/6083364/solar-parameter | 是 | 恒星辐照度/光度/距离/转轴倾角暂不可调；气候参数 "rudimentary"（`:5-6,12`） |
| 25 | `thread-05.body.txt` | https://itch.io/t/6099144/...small-value | 是 | 小半径行星风/洋流粒子过快与 3D 贴面错位；作者复现并修复（`:3,6-9`） |
| 26 | `thread-06.body.txt` | https://itch.io/t/6182192/...warmer-then-current-earth | 是 | 全球温度异常"下个更新提供"（`:6`） |
| 27 | `thread-07.body.txt` | https://itch.io/t/6195644/souce | 是 | 闭源；保留 Steam 商业化可能；无时间管理开源（`:6`） |
| 28 | `thread-08.body.txt` | https://itch.io/t/6376829/bibliography | 是 | 作者参考书目：Special mentions（Kelly 狩猎采集、Romer 高级宏观、Vallis 大气海洋流体）（`:8-10`）、Demography/Economics/Geology/Climate（含 ExoPlaSim、Planet Simulator、qgs、Molteni）（`:13-60`）；"grand histories"书单与环境可能论（`:61-64`） |
| 29 | `thread-09.body.txt` | https://itch.io/t/6449700/why-cant-you-make-planets-larger-than-earth | 是 | 模型针对参数调优换速度；上限约 1.25–1.5 地球半径未测；下限计划锁到约火星大小（`:6-7`） |
| 30 | `thread-10.body.txt` | https://itch.io/t/6576629/small-updates-and-screenshots | 是 | 珊瑚礁：解决热带缺小岛；仅浅暖水；代表大型礁体，小礁依赖 subtile 与 world upscaling（`:4-7`） |
| 31 | `thread-11.body.txt` | https://itch.io/t/6581403/misgeneration-of-climate | 是 | 玩家报告 ITCZ/STHZ 与青藏高原交互不足；作者确认诊断正确、12 采样后仍需重调（`:3-5,9-10`） |
| 32 | `thread-12.body.txt` | https://itch.io/t/6584062/the-world-through-versions | 是 | 玩家跨 0.1.2/0.1.3/0.2.0/0.2.1/0.3.0/0.3.1/0.3.2 对照；define 跨版本崩溃与 `plate_count` 变更；0.1.3 起板块类型全为 Either（`:4-28`） |
| 33 | `thread-13.body.txt` | https://itch.io/t/3371783/hi-calandiel | 是 | 项目时间线：约 1 年 engine work，1.5 月 simulation，1.5 月 3D/物理/UI（`:16-18`）；拓扑无关算法与"tile 图"定义（`:26-27`） |
| 34 | `thread-14.body.txt` | https://itch.io/t/5611242/waiting-for-a-while | 是 | SotE 5000 年植被模拟 → 全球森林；Gleba 结果完全不同（`:6`） |
| 35 | `thread-15.body.txt` | https://itch.io/t/6057077/how-to-get-started-with-crustmap-and-platemap-imports | 是 | crustmap/platemap 教程：黑白定义大陆/大洋地壳（`:5-8`）；每板块唯一颜色、像素级锐利（`:10-14`）；黑白点指定运动（`:15-17`）；边界判定只在紧邻范围（`:22`） |
| 36 | `thread-16.body.txt` | https://itch.io/t/6291542/is-there-a-way-to-export-the-windcurrent-arrows | 是 | 风/洋流方向暂不可导出（`:6`） |
| 37 | `thread-17.body.txt` | https://itch.io/t/6437965/earth | 是 | 高度图与 crust/plate 互斥（`:17-18`）；三种互斥工作流（`:28-32`）；Gleba 不支持板块向前/向后推演（`:33`） |
| 38 | `thread-18.body.txt` | https://itch.io/t/6683715/is-there-a-way-to-have-several-separate-landmasses | 是 | 分离大陆靠随机；降低 crust clustering 滑块或自定义图（`:6`） |
| 39 | `thread-19.body.txt` | https://itch.io/t/6782339/how-to-simulate-plates-movement-with-a-height-map | 是 | 仅 heightmap 时只有气候正确；三图齐给才能让构造合理（`:6-7`） |
| 40 | `thread-20.body.txt` | https://itch.io/t/7098917/exporting-subtile-region-maps | 是 | 导出 subtile/region 图得纯紫图，疑未实现（`:3`） |

## 四、对照来源与检索记录

| # | 文件 | 来源 | 精读 | 要点 |
|---|---|---|---|---|
| 41 | `sote-page.txt` | https://demiansky.itch.io/songs-of-the-eons | 是 | SotE 停止开发、Calandiel 开启继任 Gleba（`:20`）；SotE 0.2 特性（`:44-62`）；Made with Unity（`:78`）；Patreon/Reddit/Discord/Wiki 链接 |
| 42 | `sote-readme.md` | https://raw.githubusercontent.com/Calandiel/SongsOfFOSS/master/README.md | 是 | SongsOfFOSS 为 Lua、**不含原始世界生成器**（`:5`）；废弃特性（`:33-39`）；0.2 含静态洋流模型（`:83`）；0.3–1.0 路线图；Version 0.5 目标"Finish porting the worldgen out of C++"（`:149`） |
| 43 | `gh-search.json` | GitHub API search `gleba calandiel` | 是 | total_count=0 → 无公开 Gleba 仓库 |
| 44 | `gh-search2.json` | GitHub API search `songs of the eons` | 是 | 确认 Calandiel/SongsOfFOSS（90★，last push 2025-02-08，描述"A FOSS release of source code of the unreleased version 0.3 of Songs of the Eons"）及 climatenet、sote_launcher、sote_net |
| 45 | `ddg-search.html` / `ddg-lite.html` | DuckDuckGo HTML/lite | 是 | 除 itch 自身外仅 indiegoblin、itchdb、bilibili 第三方页；无官方博客/YouTube devlog |
| 46 | `INDEX.md` | 自产 | 是 | URL/标题/状态登记，含 6 条抓取失败记录（Reddit、Mastodon、SotE Wiki、Calandiel slug 404、Bing、Bilibili JS 页） |

## 未覆盖页面（原因）

- Reddit r/gleba、Mastodon @calandiel、SotE Miraheze Wiki：403/登录墙，无法取得正文（见 `INDEX.md` 五）。
- Bilibili 第三方视频 BV1r7c2znERs：JS 渲染页无正文，且非官方来源，仅记录标题。
- itch.io 主页截图 19 张与 devlog 配图（`page-1.html` 的 `class="screenshot"`、`page-11.html` 12 张图）：无 alt 文本，未逐一识图，报告中只引用作者对图的文字说明。
- itch.io 用户主页（如 TheFoeHammer、nikgohn）：非必要，未抓。
