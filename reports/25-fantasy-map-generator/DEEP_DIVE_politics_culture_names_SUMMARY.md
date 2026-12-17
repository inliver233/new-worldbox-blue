# 专项深挖摘要：政治/领土、文化/宗教、贸易/路线、命名、历史

**范围**：FMG v1.162.0 六大子系统；正文 `DEEP_DIVE_politics_culture_names.md` 与 `_part2.md`，锚点为 `路径:行号`。结论：FMG 的"文明层"是**确定性、一次性、回溯式**的生成系统，而非模拟系统；可复用的三件套是"预算 Dijkstra 扩张 + 语义两步命名 + 回溯事件账本"。

**10 条核心发现**

1. 领域扩张共用"固定预算 + 每格成本/扩张性"的 FlatQueue Dijkstra；国家预算 `(cells.length/2)*density*growthRate`（states:466），同文化 −9、异文化 +100（states:497-504）。
2. 管线硬顺序：人口→文化→burg→国家→路线→发展度→宗教→政体→省→市场→军事→zones；州名依赖文化中心群系，政体依赖宗教扩张（generation-pipeline:39-84）。
3. 政体/财政是权重表：5 类政体 74 头衔、5 组税率/开支/腐败默认值（states:108-226）；稳定度 8 项线性加权、无回路（stability.ts:23-55）。
4. 外交为 9 态离散关系 + 4 张采样表；附庸条件人口比>2 且 P(0.8)（states:733-736）；关税按关系取 0/0.05/0.2/0.3/禁运（states:844-874）。
5. 宗教三值扩张（global/state/culture）、14 种命名法、7 类词表 327 词；预算 `cells.length/20*density*cultures.growthRate`（religions:1071-1074），异端生于边界格（religions:952-990）。
6. 路线用 Urquhart 图 + 陆/水成本，成本乘数复用给贸易与宗教通行（routes:20-31、religions:1215-1222）；贸易另有格级两状态 Dijkstra（trade-routes.ts:25）。
7. 命名是"抽 Meaning（pattern+tokens+salt）→ NameBase 渲染"两步；80 名字库、426 概念、10 模板；合成用 `seededRandom(base|pattern|tokens|salt)` 与 STRICT/LOOSE/ANY 阶梯（meanings.ts:163-196）。
8. 重名三级：盐值重抽 → 上限 12/48 次 → 编号 12%（toponyms:717-725、81-106）；局部 PRNG 保证改一名不影响他人。
9. 历史回溯生成：每州 0.6 场战争上限 20；事件单写入者、按 start 二分插入、支持 remap/repair 与用户事件保护（events.ts:248-258、292-324、752-761）。
10. 风险：改写全局 Math.random、文档与代码漂移（税率/宗教/发展度）、`getDiversity` 默认遍历全格、宗教借文化 growthRate、zone 与 event 两套模型（详见正文 §9 的 20 条）。

**迁移首选**：区域扩张 → 最小语义命名壳 → 回溯事件账本。
