# 扩展调研：敏捷 / MVP / 可玩优先（SUMMARY）

> 对应主稿：`synthesis/blueprint/ext-research-agile-mvp-playable.md`（805 行 / 纯汉字 20,400+ / 约 7.5 万字符；2026-12-18）。资料：`web_refs/agile-mvp/`（`SOURCES.md` + `raw/` 快照；S01–S58，约 40 个有效来源）。任务 `research-agile-mvp-gamedev`（U42）。不改蓝图正文；供主进程裁决/规划与 V0/V1 任务书使用。

## 一句话结论

"可玩优先但不降质量"的可执行表述是：**固定时间、护住质量红线、用优先级砍范围**（Timeboxing 原文 "fix the time, protect quality and use priority to manage scope"；Shape Up "fixed time, variable scope"）。对《新世界盒》：`V0_PLAYABLE_SLICE` 方向正确、不需重写；缺的是 **walking skeleton 先行、切片美术"窄而精"、预提交砍单顺序、P2 默认入 backlog、每 wave 冷启动试玩 + 自动可玩门禁、三本台账**。

## 核心发现

1. **概念三分**：Prototype/MVP 证明"该不该做/好不好玩"；Vertical Slice 证明"能不能按成品质量做出来"（Rami Ismail；GDC 2015 Volition："PX→Core→Features→Systems"、"Get it working / right / Polish it"、"quantify tech debt"）；内容扩张才是加量。垂直切片失败三因：Too Big / Too Many Questions / Too Many Things。
2. **最小闭环看"进不进玩家脑子"**：Tynan《The Simulation Dream》——Player Model Principle、Story-Richness、"minimum representation"、"Option 0 – Skip it"；与 D40"可观察因果/反馈闭环"同向。
3. **案例共同节奏**（10 案例：RimWorld、DF、WorldBox、Rain World、Prison Architect、ONI、Factorio、Stardew、Terraria、Caves of Qud）：首版都窄且"已是游戏"，从首版到成熟 2–5 年、内容铺开 5–16 年；可读性工具（观察器/导师/旁观者/边界）与模拟同期；结构重构趁系统少时做（RimWorld Alpha 1 把物品搬上地图）；自主系统必须有安全阀（Rain World 无解 RNG、PA fog of war）。
4. **Early Access 三铁律**（Prison Architect 最典型）：首版本身可玩数小时（alpha 1 即 4–5 小时；3 天 10 万玩家；月度更新 3 年；"Never promise anything"）；固定节奏进度（Factorio 周更 FFF、Qud 周更）；不承诺。
5. **V0 校验 8 条（V0-A…H）**：A 新增 V0-00b walking skeleton（S 级、256–512²、仅火+人+单槽存档，先通全链路）；B V0-13 拆"切片样本包（成品质量、窄）"与"其余简化版（V1 补）"；C V0-P 分 A 级（首次可玩 12 条左右）/B 级（M9 前补齐）；D 预提交砍单顺序（10 刀 + 3 条永不砍红线）；E 神力按闭环难度排序；F 审校 P2 默认 backlog + 标 fix-cost；G V1 拆 V1a（可玩深度→过 V1-P01）/V1b（宽度润色）；H M9 加冷启动试玩体验门 + 技术债量化表。
6. **执行协议（PWP v1，§6）**：角色（主进程=投注台/PO；Shaping/Builder/Reviewer/Merge runner/Cold Playtester/Steward）；wave=1–2 工作日，`T+2` 冻结，wave 末 10–20% cooldown；WIP 限（Builder ≤16、审校队列 ≤8、合并列车 1 列、热点同 crate ≤2、内容预备 ≤4）；P0 阻塞可玩 / P1 必须 / P2 打磨入 backlog / P3 可砍；三级 DoD；MVP 化任务书模板（Appetite、MUST≤5、WON'T≥3、Rabbit holes、降级阶梯、接入点、红线）；时间盒到点三步（交付→降级→停并标 rabbit-hole，禁第 3 轮）；冷启动试玩 10 问评分卡。
7. **反模式 10 条**：M9 前不做 V1 宽度内容占关键槽位；P2 不阻塞合并；无 L/XL 任务书；main 不留不可玩 wave；不做假数据/演示分支；不以"作者点一遍没崩"代试玩；V0 不做 2048²/多线程/SIMD；单合并列车/分支存活 ≤2 wave；只认可复跑实测；"愿意再玩"要提前试测。

## 关键数字 / 事实（带出处见主稿 §2、§8）

- RimWorld：2013-09-15 公布；KS CA$268,132/9,498 人；2013-11-04 pre-alpha build 250；2014-01-27 Alpha 1；2016-07-15 Alpha 14 上 Steam EA；2018-10-17 1.0；团队 2–3 人；Prototype Pack 5 个早期设计。
- DF：2002 起开发；2006-08-08 ASCII alpha；2007 z 轴；2022-12-06 Steam 图形版；"Losing is Fun!"；Tarn："3D graphics can really constrain what you do fundamentally"。
- Rain World：2011 原型仅"蝙蝠→蛞蝓猫→蜥蜴"三生物；KS 2014 $63,255 后 scope 膨胀。
- WorldBox：2011 Flash→2012 Newgrounds→2018-12 Android→2019-02 iOS→2019-10 Win→2021-12-02 Steam EA；0.1.40（2019-02-27）城市系统；0.8 Civilization Update 2021-04-20；0.21 MegaBox 2023-03-12；0.51.4 2026-05-25；Steam 30,453 英文评测 96%。
- Prison Architect：2012-09-26 EA→2015-10-06 1.0；月度更新；发售前 125 万份/$19M（Slate 转引 Eurogamer）。
- ONI：论坛 Alpha 原望几十人实来 10 万+；EA 2017-05-18；1.0 2019-07-30。Factorio：FFF 2013-09-27 起；EA 2016-02-25；1.0 2020-08-14。Stardew：1 人 5 年，2016-02-26。Terraria：2011-01→2011-05。Qud：2007→2010 beta→2015 EA→2024-12-05 1.0。

## 交付物

- 主稿：`synthesis/blueprint/ext-research-agile-mvp-playable.md`（§0 一页结论、§1 方法论、§2 案例、§3 MVP 建议+V0/V1/M9 校验、§4 执行建议、§5 AM-01…AM-30 做法清单、§6 PWP v1 敏捷迭代协议、§7 开放问题与局限、§8 来源台账）。
- 来源：`web_refs/agile-mvp/SOURCES.md` + `raw/`（网页快照与提取文本）+ `tools/`（search/fetch/extract/show）。
- INBOX：追加 1 条（`from=research-agile-mvp-gamedev type=finding`）。

## 开放问题（Q-AM-01…08，详见主稿 §7）

wave 时长（1 天 vs 2 天）；是否设"垂直切片 owner"；P2 backlog 的 fix-now 裁决人；切片样本包边界；V1a/V1b 是否只加分组不改编号；冷启动试玩频率；`tech_debt.csv`/`backlog.csv` 放文档仓还是游戏仓；M9 是否加提前版 V1-P01 试玩。

## 局限

未亲自试玩任何案例；lectern.tv 的 GDC 2017 摘要为 AI 生成（按 `[摘要]` 引用，建议原片复核）；Rami Ismail 页面直连被 Cloudflare 拦截（仅搜索摘要）；Kickstarter/Rain World Wiki/部分 Wikipedia 页面 403/429 已用替代来源并在 SOURCES 记录；wave/槽位/P2 规则为 `[建议]/[推断]`，建议试运行 2–3 wave 后修订（PWP 带版本号）。
