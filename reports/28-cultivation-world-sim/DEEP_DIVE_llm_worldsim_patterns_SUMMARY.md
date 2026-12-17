# LLM × 世界模拟工程模式手册 — 摘要

> 正文：`DEEP_DIVE_llm_worldsim_patterns.md`（约 11,600 中文字，12 章）；依据三项目既有报告 + 关键源码回读核验；未运行代码，推断标 `[推断]`。

## 一句话

**28** 单次 JSON 提案 + 规则裁决（LLM 从动态合法动作/参数候选中选，规则结算一切）；**29** 增量提案 + 外交表演/裁判双调用 + 双层 clamp；**30** 单次全量状态增量（LLM 即状态转移函数，仅 sanitize 钳制）。共同底线：LLM 输出不可信，解析失败从不崩主循环。

## 10 条核心发现

1. **写权决定鲁棒性**：28 规则独享写权（`commit_next_plan` 二次 `can_start`）；29 仅 delta + 解析/引擎双 clamp；30 全量直写，键漂移与失忆不可控。
2. **闭集候选防幻觉**：28 `can_possibly_start` 过滤动作 + `param_options` 动态候选（上限 20）；代价是显示名当 value、截断偏置。
3. **相位管线 + 单步快照 + finalize 集中入库**：28 共 29 相位，`SimulationStepContext` 抓快照，`finalize_step` 统一去重/传播/入库/月+1。
4. **记忆三层分离**：28 事实（`is_major`）与故事（`is_story`）分离；SQLite 四表 + 1 跳亲密传播（90/70）+ 观察者视角改写。
5. **两级记忆前缀 + 延迟后果**：29 `nation_brief + dynamic_brief`（每 3 回合压缩）+ `PendingConsequence`（1–4 月后触发）是成本最低的长线因果。
6. **表演与裁定分离**：29 外交“角色流式回复 + 独立裁判 JSON”两次调用；代价是裁判不看世界状态、枚举易漂移。
7. **纵深 sanitize + 诊断**：30 `extractJSON → sanitizeState → summarizeWarnings` + `{state, raw, warnings}` 保证脏输出可渲染；但 warnings 只查类型不查数值。
8. **网关统一治理**：28 网关管任务分档、信号量 10（1–50）、重试 3、超时 120s、`test_mode` 失败封闭 fallback；29/30 无重试无超时。
9. **已知缺陷**：29 `at_war_with` 无写入入口致战争不可达、条约枚举错配奖励恒 0；28 `RelationResolver` 死路径、空壳相位、`create_task` 不取消、全局表原地改；30 双端 sanitize 漂移、无持久化/超时、共享 Key。
10. **自研落点**：LLM 只做叙述/外交角色/内容生成/低频提案，规则守物理与不变量；接口=提案→裁决→事件日志；补三项目空白：**录制回放/确定性种子、超时与取消、硬预算熔断、单源契约与 schemaVersion**。

## 局限

未运行任何项目代码/LLM；运行时判断为静态推断；未重读 28 前端 Vue 与 29 前端全部组件，仅引报告结论。
