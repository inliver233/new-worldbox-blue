# w04-widelands-site 精炼摘要

- 项目：Widelands 官网（官方 Wiki / Encyclopedia / Sphinx 开发文档） | 来源：https://www.widelands.org/ | 本地快照：`web_refs/w04-widelands-site/` 92 页（page-01…92，HTML+纯文本，约 3.9 MB） | 抓取时间：2026-12-17 17:10–17:17（UTC+8）
- 许可证：GPL（Add-On 上传即同意 GPL v2，`page-68.txt:279`） | 当前稳定版：1.3.1（2026-02-22，`page-01.txt:159-161`）
- 技术栈/内容形态：官网为静态+Wiki；游戏本体 C++/SDL（`page-91.txt:127`）；内容层 Lua（部落/世界/胜负条件/初始条件/地图生成器/UI 插件/主题），Sphinx 文档由源码注释生成（`page-29.txt:139`、`page-49.txt:139`）
- 规模：百科收录 5 部落 242 条建筑（含升级）、219 种货物、161 条工人记录（`reports/w04-widelands-site/encyclopedia/`）；Wiki 全页清单 1 页约 135 KB（`page-08.txt`）
- 架构范式：确定性“并行模拟”（种子 RNG + 初始条件 + 命令队列）+ 数据驱动 Lua 内容 + Add-On 包（`page-61.txt:24-40`、`page-68.txt:21-70`）
- 一句话定位：以“旗—路—搬运工”物流网络为玩法核心、五部落差异化经济、支持战役/多人/回放/编辑器/Mod 的 Settlers II 精神续作；官网是设计意图的一手来源
- 成熟度：活跃（2021-06 首个稳定版、此前 21 个 beta，约每年一版，`page-91.txt:153`）；但 Wiki 多页标 `Outdated`，文档滞后于代码

## 五大精华

1. **旗—路—搬运工 + 委派式指挥**：道路系统是经济核心，货物由搬运工沿路段（每段 1 名）运输，道路坡度分绿/黄/红三档；居民可达数千，玩家只下命令不微操（`page-02.txt:137-141`、`page-17.txt:145`、`page-16.txt:241`）。
2. **Request / Supply / Transfer 三对象 + 目标库存**：建筑发请求、产物生成供应、经济层撮合传输并回调；玩家只调每个独立路网的目标库存（economy options），1.0 后可按建筑优先级与输入储量上限定向供货（`page-38.txt:187-201`、`page-16.txt:289`、`page-23.txt:251-253`）。
3. **工人=仓库工具+请求合成，经验晋升链**：仓库有工具且有请求才生成工人；工人按经验晋升（如野蛮人 Miner 19 级→Chief Miner、28 级→Master Miner）；Atlanteans 工人无需经验（`page-24.txt:197-207`、`encyclopedia_barbarians.md:115`、`page-09.txt:267`）。
4. **并行模拟与 syncstream**：逻辑仅由种子 RNG + 初始条件 + `Cmd_Queue` 命令序列决定；关键状态写 syncstream 哈希比对，用于多人防 desync 与回放校验；逻辑层禁用 `std::set<Foo*>`（`page-61.txt:24-54`、`page-44.txt:131-157`）。
5. **Lua 数据驱动 + 协程调度 + Add-On 协议**：剧本入口 `scripting/init.lua`，`run()`/`sleep()` 协程经 `Cmd_LuaCoroutine` 按唤醒时间入队，存档用 Eris 持久化 `map/globals.dump`；Add-On 为 `*.wad` 目录 + `addons` ini（10 类 category、`__skip_if_exists`/`__replace_if_exists`、地图生成器按 `kMapID` 确定性）（`page-70.txt:27-75`、`page-68.txt:21-170`）。

## 可复用设计 Top 5（Must/Should）

- [Must] 确定性三要素（种子 RNG + 初始状态 + 命令队列）与禁用地址序容器：多人/回放/调试的共同地基（`page-61.txt:24-54`）。
- [Must] Request/Supply/Transfer 物流匹配 + 每经济独立的目标库存表 + 建筑级优先级：半自治经济唯一玩家入口（`page-38.txt:187-201`、`page-16.txt:289`、`page-23.txt:251-253`）。
- [Must] 工人=仓库工具+请求合成 + 经验晋升链：让“人”成为产能约束（`page-24.txt:197-213`、`page-38.txt:201`）。
- [Should] 军事建筑=领土扩张器（驻军≥1 才占地，攻击仅限会占地的建筑：军事建筑/HQ/港口）（`page-24.txt:239, 283-292`）。
- [Should] 资源三字段 (type, capacity, amount) + 挖掘时间 ∝ end²−start² + 枯竭后 5–10% 概率再出/水井 65%（`page-39.txt:133-167`、`page-23.txt:281-285`）。

## 避坑与不要照抄 Top 3

- **不要用指针序/地址做逻辑决策**（`std::set<Foo*>` 禁令，`page-61.txt:46-54`）；**Lua 不做重计算**（`page-28.txt:137`）。
- **循环依赖死锁**（Frisians 砖/芦苇、Atlanteans 蜘蛛布、Amazons 橡胶/绳索）：官网 Tips 唯一解法是“拆建筑回收并确保送回正确工地”（`page-23.txt:189-255`）；新手开局资源包必须覆盖启动闭环。
- **不要照抄 242 建筑/219 货物的体量**；且 Wiki 大量 `Outdated`/自相矛盾（快捷键 F6 vs Ctrl+Shift+Space；`page-15.txt:241` 仍只列三部落；`page-24.txt:207` 兵营征兵与旧表述并存）——规则文档需与实现做一致性检查。

## 独特亮点（其他项目没有的）

- 官网直接公开了**设计蓝图与失败记录**：StockLevels（持续影响 vs 即时微操哲学）、WorkerDistribution（Economy 层全局换兵算法）、ResourceMining（12 bit 三角形资源与深度积分公式）、DebuggingDesyncs（syncstream 格式样例）、ClientServerDesign（unit sighting 24 bit 带宽估算）、SeafaringImplementation、Ai Training（`wai` DNA 文件与离线筛选）、GarrisonOnAttackables（被否决）。
- 百科每条建筑/货物/工人带**内部脚本名**（如 `barbarians_barracks`）与成本/产出/存储上限，可直接对照源码 `data/tribes/`。
- 地图几何文档给出**环面三角形网格**的投影角 `arccos(1/√3)`、Gouraud 着色与鼠标拾取判据（`page-62.txt:19-62`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 世界模拟的“聚落经济”可保留旗—路—搬运工的**空间物流骨架**，但把“每段 1 人”聚合为边容量以适配长时段演化。
- 玩家控制面只放**持续影响型旋钮**（目标库存、期望驻军、建筑优先级），不提供即时搬运指令。
- 若做多人/回放，必须在第一版锁定确定性三要素并禁用地址序；用 syncstream 哈希做自检。
- 内容层数据驱动（JSON/Lua 均可）+ 元数据（category/requires/version/重名策略）从第一天设计，否则 Mod 与内容迭代会失控。
- 军事=领土扩张器（驻军≥1 才占地）把军事与经济/物流自然耦合，适合 WorldBox 式的“国家扩张”抽象。

## 局限与未验证项

- 17:17 后站点 TLS 握手失败，**未抓**：百科单建筑详情页（工作面积/工人数/程序循环时间）、`/docs/wl/` 自动生成 Lua API 逐类页、论坛/地图库/changelog/战役剧情页/经济网络 PDF。
- `/wiki/The%20Tribes/` 为空页；`/wiki/The%20Sumatrans%20Tribe/` HTTP 410；`/wiki/The%20Barbarians%20Tribe/` 等别名页曾返回无 Location 的 301（已特判保存）。
- 主循环 tick 频率、寻路算法、线程模型、存档二进制格式、网络协议包格式官网未展开，需回源码深访 `reports/13-widelands/` 核对。
- 站点启用 Anubis PoW 反爬，快照依赖 `reports/w04-widelands-site/tools/wl_fetch.py` 解题抓取，站点改版后需重抓。

## 关键网页路径

- `web_refs/w04-widelands-site/page-02.txt:137-143` — 玩法三原则（道路核心/委派/可扩展）
- `web_refs/w04-widelands-site/page-09.txt:183-400` — 五部落对比表
- `web_refs/w04-widelands-site/page-38.txt:187-201` — Request/Supply/Transfer 与 `becomes()`/`minQos`
- `web_refs/w04-widelands-site/page-61.txt:24-54` — 并行模拟三要素与指针序禁令
- `web_refs/w04-widelands-site/page-44.txt:131-157` — syncstream 格式
- `web_refs/w04-widelands-site/page-70.txt:27-75` — `Cmd_LuaScript`/`Cmd_LuaCoroutine`/Luna/Eris
- `web_refs/w04-widelands-site/page-68.txt:21-170` — Add-On 结构与地图生成器全局变量
- `web_refs/w04-widelands-site/page-39.txt:133-167` — 12-bit 资源模型与挖掘公式
- `reports/w04-widelands-site/encyclopedia/encyclopedia_barbarians.md:19-54` — 建筑成本/产出/存储样例

## 置信度与推荐精读指数

- 置信度：高（92 页官方页面原文快照 + 结构化百科 242/219/161 条，所有关键结论带 `page-NN.txt:行号` 锚点；扣分项为未抓详情页与 Wiki 过时页） | 精读指数：★★★★☆ | 原文报告：`reports/w04-widelands-site/REPORT.md`（约 7 100 中文字）
