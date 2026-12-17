# Agent Note: 自研世界模拟的“半自治经济”规则集以 Widelands 官网文档为基线

Status: implemented

## Problem

自研 WorldBox 式世界模拟需要一套“玩家下意图、系统跑物流”的聚落经济：既不能让玩家逐个指挥数千居民（Widelands 官网 Description 原话：there can be thousands of them，`page-02.txt:139`），也不能把物流全自动到玩家无事可做。缺少一份可落地的规则基线时，实现容易滑向两个极端：要么全手动微操，要么数值自动跳变、没有可见的运输与阻塞。

## Decision

以 Widelands 官方 Wiki/FAQ/蓝图页为证据，把下列规则作为自研经济子系统的设计基线（每条均带页面锚点，细节见 `reports/w04-widelands-site/REPORT.md` §4/§5/§6）：

1. **旗—路—搬运工模型**：道路由相邻旗（flag）之间的路段组成，每一段常驻一名搬运工（carrier），路段越多运力越大；道路坡度分三档影响速度（绿=平、黄=陡、红=很陡）；建筑必须接到路网才能建造/运转（`page-17.txt:145`、`page-16.txt:241`、`page-02.txt:137`）。
2. **请求—供应—运输（Request / Supply / Transfer）**：建筑发出 `Request`，生产出的货物生成 `Supply`，经济系统匹配后建立 `Transfer` 并把货物运到请求建筑，到达后回调 `WaresQueue` 并撤销请求（`page-38.txt:187-197`）。工人与士兵的请求用“需求列表 + 品质/经验（minQos、becomes() 晋升链）”匹配（`page-38.txt:199-201`）。
3. **目标库存（economy options / target stock）**：每个独立路网（economy）有自己的目标库存表；仓库中某货物低于目标值时生产建筑继续生产，高于目标值则停工；升级到 1.0 后支持建筑级货物优先级（very highest priority 定向供货）与输入储量上限（降到 0 可释放被占用的原料）（`page-16.txt:289`、`page-23.txt:251-253`、`page-24.txt:209`）。
4. **工人由“仓库 + 工具 + 请求”三者合成**：仓库里工具齐备且存在请求时，才在仓库生成对应工人（例如野蛮人伐木工需要 felling axe，士兵需要对应武器，训练师需要武器/护甲）（`page-10.txt`、`page-24.txt:201-207`）；士兵自 Build 20 起改由兵营（Barracks）征募（`page-24.txt:207`）。
5. **升级建筑 + 经验晋升链**：工人按经验等级晋升（如野蛮人矿工 19 级→Chief Miner、28 级→Master Miner；`encyclopedia_barbarians.md` 工人表），高级建筑需要高级工人；这是“产能增长靠人”的核心约束（`page-24.txt:213`、`page-12.txt:177-181`）。
6. **半自治而非微操**：`StockLevels` 蓝图提出“玩家的决策应产生持续影响（continuous consequences）而非即时影响（immediate consequences）”，据此把军事建筑容量改成期望驻军/期望库存（`page-36.txt:145-171`）；`WorkerDistribution` 蓝图则主张把工人调配决策放在 Economy 层全局做，而不是各建筑各自为政（`page-38.txt:155-163`）。

## Alternatives considered

- **纯统计型聚落（无个体搬运工）**：实现最省，但会丢掉“道路布局=物流瓶颈”这一可玩核心；Widelands 的 Tips 页专门教玩家修“旗距不超过两格、仓库周围摆加工厂”（`page-24.txt:227`），说明空间物流本身就是玩法。
- **全手动指派每个工人**：与 Widelands 明确的设计目标冲突（delegate in times of war and in times of peace，`page-02.txt:141`），且对上千单位不可行。
- **照搬 Widelands 全部数值（242 座建筑/219 种货物）**：对自研体量过重；只采纳机制骨架与少量样例数值，数据表另建。

## Consequences

- **收益**：经济子系统的规则来源全部可回溯到官网页面锚点；可直接照此设计 `Request/Supply/Transfer` 三类对象与“目标库存 + 优先级”两层控制面。
- **代价与已知上限**：Widelands 是即时战略（RTS）节奏、四小时一局（`page-22.txt:328-434`），自研世界模拟是长时段演化，需把“每段路 1 名搬运工”的显式单位改成可聚合的运力模型；官网未给出内部 tick 频率与队列实现，需回源码深访（`reports/13-widelands`）核对。
- **重访信号**：若自研引擎决定不采用显式道路，应重写本 Note 第 1、2 条，而不是沿用。
