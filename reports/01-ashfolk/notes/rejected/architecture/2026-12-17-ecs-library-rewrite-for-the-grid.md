# Agent Note: 被否路线：引入 ECS 库并全量重写模拟内核

Status: rejected — 网格重数据已是 SoA typed array，ECS 不解决主要扩展痛点，全量重写会破坏种子金值与存档且无法分批交付

## Problem

Ashfolk 的模拟代码被作者自评为“每个功能要手工牵线多处”：新增一个火山改 35 个文件、手工具 41 个、神力要在 4 处注册；元素交互按“对”硬编码；`Simulation` 是 969 行的上帝对象（`docs/plan.md:48-79`）。业界常见的“解药”是引入 ECS 库（bitECS、Koota 等）把一切都变成实体、组件与系统，从而获得组合、查询缓存与模块化。于是有了这条被认真考虑过的路线：**用 ECS 重写模拟内核**。

## Proposal

（被否路线的原提案，冻结保留）

1. 选用一个活跃 ECS 库（项目调研了 bitECS 0.4、Koota 0.6.6、Miniplex、Becsy，见 `docs/plan.md:150-181`），把 `Person`、`Animal`、`Building`、`Plant` 等改为实体 + 组件，把火/地表/生态/部落/寻路改为 ECS 系统。
2. 用 ECS 的组件组合表达“可燃烧/可移动/可被抓取”等属性，新增神力只需新增组件与系统，不再改 4 处注册。
3. 保留 Worker + 帧协议与存档格式（或借重写之机一并调整）。

## Alternatives considered

- **保持对象实体 + SoA 网格，学习 ECS 思想但不引入库，渐进加“模块注册表 + 属性/反应”**（实际选择）—— 其最强理由：Ashfolk 的“重数据”是 40 万格的 typed array 网格，不是成千上万的实体对象；ECS 的查询优势主要作用于实体组件，而网格遍历靠活跃集与分片已经解决。`docs/plan.md:176-181` 的结论原文是：“All of them model entities; Ashfolk's heavy data is a grid of up to millions of cells, already in typed arrays. We take the ideas (data-only definitions, systems in a fixed order, properties as data) and keep our stores.” 另外项目有按种子钉住世界的测试与依赖生成指纹的存档（`src/generation/generation-fingerprint.ts:45-111`、`AGENTS.md:53-55`），全量重写意味着所有金值与存档语义要重新验证，是一次风险极高的大爆炸式迁移。
- **直接采用现成 ECS 引擎/框架整体迁移** — 可一次获得实体调度、序列化生态。但同样无法替代网格模拟；引入外部框架会与“引擎不依赖渲染、模拟不依赖主线程、确定性 within V8”的既有约束冲突（`biome.jsonc:44-104`、`docs/plan.md:146-148`），且存档中的 Map/Set/typed array 快照需要重写。
- **引入事件总线解耦系统** — 看似能消除两两硬编码。项目明确拒绝（`docs/plan.md:686-687`：“No event bus inside the worker. Interactions go through fields and rules in a known order. Events flow one way, to the main thread.”）：worker 内的交互靠字段与固定顺序的规则完成，事件只单向流往主线程；事件总线会引入顺序不确定与隐式依赖，与确定性/可回放目标相悖。

## Consequences

（若执行该提案）

- **可能的收益**：组件组合让新能力少改几处；统一的系统调度。
- **代价与风险**：重写 `simulation/` 26k 行核心与 370 个测试文件后仍需重建金种子与指纹；存档格式（Map/Set/typed array 混用）需要整体重做；地形/水文/火的行切片与活跃集优化要在 ECS 里重新实现；ECS 组件数组与现有 SoA 网格之间存在重复抽象；一次合并的巨型 PR 在“每天 30–100 个 PR、动作要短命”的仓库节奏下不可行（`docs/plan.md:596-600`）。
- **实际留下的教训**：真正痛点是“注册点分散 + 元素两两硬编码”，正确解法是数据目录统一 + 属性/反应注册表 + 迁移分步进行（`docs/plan.md:385-508, 606-657`）；ECS 是思路来源而非依赖。截至当前快照，该提案未实施，`DOCS-DELTA.md:84-86` 仍把 module/reaction registry 列为未完成的路线图项。
