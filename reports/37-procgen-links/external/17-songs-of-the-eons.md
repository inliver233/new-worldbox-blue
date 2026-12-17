# 项目条目卡 17：Songs of the Eons (SotE) 0.2（`README.md:31`）

- 对应仓库条目：`README.md:31`（Procedural History 下：`https://demiansky.itch.io/songs-of-the-eons`）
- 抓取状态：成功。curl HTTP 200，39212 字节；正文抽取 6819 字符，见 `external/_extracted/31.md`，原始 HTML `external/_raw/31.body`
- 性质：Unity 制作的“后 4X”奇幻世界模拟器（itch.io，版本 0.2 "Niflheim"，页面显示 Status = In development；开篇注明 SotE 已停止积极开发，开发者之一 Calandiel 去做后继项目）
- 对应自研支柱：世界生成与环境模拟（板块/气候/水文/土壤/植被/雪）、宏观系统（文明兴衰）

## 要点（按原文）
1. **定位**：living sandbox fantasy world simulator，玩家通过 eons 影响社会命运与演化；强调“decay mechanics 与 growth 同样健全”，没有胜利条件，只有不同文明兴衰的“songs”（`external/_extracted/31.md:16-25`）。
2. **反 4X 设计**：不追求科技/经济不可逆提升；偏远山谷文明可能比先进大陆帝国更持久；有真实的生态与经济系统、动态贸易（供需+距离/地形/盗匪带来的交易成本）、有限政府（不是全知上帝王）（`external/_extracted/31.md:23-27`）。
3. **0.2 已有世界生成特性**（`external/_extracted/31.md:31-41`）：
   - 复杂板块构造系统：沿板块边界生成地质特征、热点等；
   - 考虑地形并影响天气模式的气候系统；
   - 降水、地表水运动、温度分布、受地形与气候影响的侵蚀；
   - 可调数十个世界生成参数（板块速度/频率、火山活动、历史造山频率等）；
   - 复杂水体系统：互联的河、湖、海，每个水体有基于地质与水文地质的独特特征；
   - 细致土壤：质地、肥力、水分、养分、土层深度，受冰川/河流/风/化学物理风化影响，并强烈影响植被与农业；
   - 植被生长模拟与“基于植物的群系分类”：每格记录草、灌木、针叶、阔叶覆盖率及树高；苔藓地衣由推断得出并贡献土壤有机质；
   - 动态积雪与融化（雪与冰川）；
   - 基于当地基岩类型的资源生成。
4. **路线**：0.3 聚焦狩猎采集与石器时代社会，将是首个有实际玩法（gameplay）的版本；目标是“每一层模拟都以前一层为基础”（`external/_extracted/31.md:42`）。

## 可迁移结论
- 这是与 WorldBox-like 世界生成最接近的公开设计清单：把“土壤—植被—资源—人类”串成依赖链，说明分层模拟（layer-by-layer）的依赖方向：板块→气候→水文→土壤→植被→文明。
- 对自研：即使不实现全部，也应预留“每格土壤属性/覆盖率”这类中间层，否则文明与农业只能靠抽象数值。
- 代价：如此多层在 Unity 中维护成本高，项目最终停更；自研应优先做 3–4 层并保持每层可独立简化。

## 原文摘录
> “Our ultimate goal is to build numerous layers of simulation using each prior layer as a foundation.”（`external/_extracted/31.md:42`）
> “In a game where decay mechanics are just as robust as growth mechanics, a society guided toward resiliency might easily outlast the society that is geared toward rapid expansion”（`external/_extracted/31.md:23`）

## 局限
仅抓取 itch 页面文案，未读代码/文档；页面所述均为计划或宣传性描述（“will be”），需与版本实际能力区分（本卡已标注“0.2 已有特性”以原文列表为准，原文列表标题为 “Current features include”）。
