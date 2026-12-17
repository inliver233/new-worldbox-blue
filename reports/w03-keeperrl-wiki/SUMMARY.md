# w03-keeperrl-wiki 精炼摘要

- 项目：KeeperRL 社区 Wiki | 来源：https://miki151.github.io/keeperrl_wiki/ ｜ 仓库：github.com/miki151/keeperrl_wiki（HEAD `5babcdc`，2026-10-13） | 许可证：仓库未见 LICENSE
- 技术栈：Jekyll 静态站点（GitHub Pages 自动重编译），620 `.md` + 18 `.html` | 规模：636 内容页（可读 522 / 存根 94 / 空壳 20），纯文本 86 万字符
- 架构范式：数据驱动设计文档——命名条目表 + 继承覆盖 + Effect 链 + 谓词过滤的文本 DSL
- 一句话定位：KeeperRL（实时地牢经营 RTS + 回合制 Roguelike 突袭/冒险）的官方主站外规则手册、攻略百科与 Mod 配置参考
- 成熟度：活跃（Alpha 36；部分页面按 1.0 口径；带 94 个断链存根）

## 五大精华
1. **实时经营+回合制接管共用同一套对象数据**，切换不推进时钟，远征期基地 Stasis、移动零耗时（`Roguelike_Realtime_Strategy_Concept.md:41`；`Counter-Attacks.md:18`）。
2. **俘虏—转化—逃逸闭环**：Order Capture→倒地 300 回合→囚室 15 铁/格→酷刑 50% 转化（不可见 `creatureId` 决定）→囚多于兵则暴动（`Quick_Start_Walkthrough.md:390-404`；`Prisoner_Guide.md:19-50`）。
3. **移民=多条件加权吸引模型**：`AttractionInfo`/`MinTurnRequirement`/`CostInfo`/`SunlightState`/`TechId`/`Pregnancy` 等 requirement + 概率 specialTraits（`Modding_Old/Modding_Immigration.md:53-120`）。
4. **Luxury 单标量双用途**：工位效率≤2x；10–14 级老兵宿舍门槛；未给足即 "unrealized experience"（`Luxury.md:20-22`；`Experience.md:46-54`）。
5. **Mod 即文本 DSL**：`inherit`/`append`/宏/算术表达式/Filter 谓词/可 Mod 属性与 Buff；Alpha 23→35 连续把硬编码搬进表（`ModTutorialChapter1-3.html`；`Alpha30-35.md`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 触发条件表驱动的部落 AI：`RoomTrigger "THRONE" 0.0003`、`StolenItems`、`NumConquered`、`attackBehaviour = KillLeader`（`ModTutorialChapter3.html:448-500`）
- [Must] 加权移民/人才流入模型（`Immigration_Requirements.md:9-23`）
- [Must] 冷却区间+spell speed 换算的法术体系（`Spell_Guide.md:14-20`）
- [Must] 统一 Effect 链（`Modding_Effect_Types.md`；`Alpha30.md:99-112`）
- [Should] Z 层资源带（3/14/24 层）+ 区块地图 + 距离难度曲线（`Underground Features.md:18-21`；`Forge.md:23-30`）

## 避坑与不要照抄 Top 3
- 新旧口径混写（王座 500 vs 800 金、Bridge 5 vs 20 木、Adoxite/Adoxium、`intialTech` 拼写）——数值表要自动生成并标版本。
- 数值表时效：Bestiary 源自 2018 年代码快照，`Minions.md` 自标过时，只可当结构参考。
- "半回合 + 3 档速度"与"农田只刷不宰"是历史包袱/工程折中，不应无脑照搬。

## 独特亮点（其他项目没有的）
- 把"远征时基地冻结（Stasis）"做成异步 UGC 并发方案；退休地牢上传/Steam Workshop 分享。
- 囚犯转化由不可见种子决定，刻意鼓励"多抓几只对冲方差"。
- 元素装甲/武器"符文（glyph）"、自动机"先做部件后拼装"、坐骑按体型匹配。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 先立 DSL 规则层（表+继承+append+Effect 链），别做逐物种硬编码。
- 把"打赢"与"杀光"解耦：俘虏/转化/赎金/奴役是给阵营冲突加中间态的最省力办法。
- 移民、人口上限、Luxury、科技全部做成"建筑×资源×时间"的函数。
- 用触发条件表（房间/物品/行为事件×概率）驱动国家 AI，而不是行为树。
- 距离难度曲线 + 垂直层 + 区块地图，让"探索半径"= "收益/风险半径"。

## 局限与未验证项
- Wiki 非源码：并发、寻路、AI 调度、序列化等底层细节缺失或仅为自述（`Counter-Attacks.md:24`）。
- Alpha 15–36 历史页与 1.0 口径页并存，部分价格/规则冲突。
- 94 missing + 20 stub/tiny 无内容；JS 动态页（`VanillaConfigs.html`、`Structs.html` 等）静态抓取只有骨架。
- 未用第三方 fandom wiki；线上抽样 6 页均 200。

## 关键源码路径
- 无源码（Wiki 目标）。高价值页面：`Gameplay/RTS/Quick_Start_Walkthrough.md`、`Prisoner_Guide.md`、`Creature/Spell/Spell_Guide.md`、`Dungeon/Technology/Technologies.md`、`Modding/Modding_Old/Understanding_the_file_formats_for_KeeperRL.md`、`Modding/Modding_Old/Modding_Immigration.md`、`Releases/Alpha30–36.md`。
- 全量逐页登记 `READING_LOG.md`；速查 `APPENDIX.md`；精华 `ESSENCE.md`；笔记 3 篇 `notes/`。

## 置信度与推荐精读指数
- 置信度：中高（全量实读+机械清单；数值时效为扣分项） | 精读指数：★★★★☆（4/5） | 原文报告：`reports/w03-keeperrl-wiki/REPORT.md`（约 7600 中文字）
