# 项目条目卡 19：Village Simulator（`README.md:34`）

- 对应仓库条目：`README.md:34`（Procedural History → Social Simulation 下第 2 条：`https://github.com/Kontari/Village/`）
- 抓取状态：成功。curl HTTP 200，206747 字节；正文抽取 974 字符（仓库 README 很短），见 `external/_extracted/34.md`，原始 HTML `external/_raw/34.body`
- 性质：Python 小体量“村庄模拟器”，作者自述深受 Dwarf Fortress 历史生成系统启发
- 对应自研支柱：实体与 AI（人格/关系/事件）

## 要点（按原文）
1. **定位**：A civilization simulator with a focus on person to person interactions and personality archetypes；**“Heavily inspired from the history generation system Dwarf Fortress.”**（`external/_extracted/34.md:6-8`）。
2. **运行方式**：`python3 main.py`，按任意键推进一天；事件随机发生（村民相遇交谈、酒吧斗殴等）（`external/_extracted/34.md:13-18`）。
3. **可调参数**：改 `configGlobals.py` 变量可产生截然不同的村庄结果（`external/_extracted/34.md:22-23`）。
4. **关系**：村民会因行为增减对彼此的好感（favor）；被讨厌者可能攻击对手，老朋友可能一起在酒馆喝酒（`external/_extracted/34.md:27-30`）。
5. **人格**：基于 **OCEAN 大五模型** 的五维人格（作者类比 Myers-Briggs）；影响协作、幸福度以及适合的工作（`external/_extracted/34.md:34-37`）。

## 可迁移结论
- 对自研 WorldBox-like：这是“微型社会模拟”的最小可行结构——人格五维 + 关系好感 + 每日随机事件；可作为第一批村民 AI 原型的参考。
- 把全局参数集中在 `configGlobals.py`（如初始人口、事件率）符合 Mod/实验友好原则。
- 由“被讨厌→攻击”“好友→共饮”可知：关系值驱动事件选择，是低成本涌现叙事的核心。

## 原文摘录
> “A civilization simulator with a focus on person to person interactions and personality archetypes. Heavily inspired from the history generation system Dwarf Fortress.”（`external/_extracted/34.md:4-8`）

## 局限
README 极短，无算法细节；本次未读源码（受仓库读取范围限制）。注意：这是仓库 README 中唯一直接点名 Dwarf Fortress 作为灵感来源的条目（另一处是 neighborly 的 README 介绍文字，`external/_extracted/33.md:12`）。
