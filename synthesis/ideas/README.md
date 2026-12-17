# 天马行空实验室（IDEAS LAB）——规则与流程

> 目的：给“可能极大增强游戏可拓展性/可能性”的大胆设想一个正规通道：**提出 → 联网调查/clone 探索 → 小实验 → 正反辩论 → 架构评估 → 主进程裁决（采纳 / 暂缓 / 拒绝）→ 决策笔记**。
> 主进程负责立题、派发、裁决与同步（写入 `synthesis/blueprint/SHARED_CONTEXT.md` 与 `.agents/notes/`）；子进程负责调查与实验。最后更新：2026-12-17。

## 流程（每个 Idea 编号 I-XX）

1. **立项**：在 `IDEAS_REGISTRY.md` 登记：一句话设想、提出者、潜在价值、风险、关联蓝图章节、状态（`open`）。
2. **探索**（子进程，可并发 2–4 个方向）：联网检索成熟项目/论文/游戏、必要时 `git clone --depth 1` 到 `repos/idea-<slug>/` 或资料存 `web_refs/idea-<slug>/`，产出 `synthesis/ideas/I-XX-<slug>/exploration.md`（≥6000 字，带真实来源锚点）。
3. **实验/原型**（可选，若有价值）：最小代码实验或性能估算，写 `synthesis/ideas/I-XX-<slug>/experiment.md`。
4. **辩论**（2 个子进程各执正方/反方 + 1 个裁判，或 1 个结构化辩论子进程）：产出 `synthesis/ideas/I-XX-<slug>/debate.md`：最强论据、适用边界、成本/收益、对架构的影响、结论建议。
5. **裁决**（主进程）：状态改为 `adopted` / `deferred` / `rejected`；采纳者形成正式决策笔记（implemented）并回填蓝图章节；拒绝者进入 `rejected/` 或 registry 记录结论。
6. **原则**：不为“新奇”而采纳；必须回答“它让游戏更好玩/更可扩展/更好维护吗？成本上限是什么？不损害核心性能与确定性吗？”；局部创新不得牺牲整体（合理最优原则）。

## 目录约定

```text
synthesis/ideas/
├── README.md                # 本文件
├── IDEAS_REGISTRY.md        # 全部 Idea 登记表
└── I-XX-<slug>/
    ├── exploration.md       # 探索报告（必选）
    ├── experiment.md        # 小实验/基准（可选）
    ├── debate.md            # 辩论记录（必选）
    └── verdict.md           # 主进程裁决（必选）
```
