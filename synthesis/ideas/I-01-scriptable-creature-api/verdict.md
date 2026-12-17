# I-01 裁决：生物行为脚本 / 可编程 API（主进程）

- 日期：2026-12-17
- 状态：**已裁决** — 方案 B `adopted`；C-lite `deferred`（不建 `wb_script`、不公开 ABI）；D `deferred`（后置）
- 依据：`exploration.md`（17,972 字，9+2 案例）、`debate.md`（16,600 字正反辩论与裁判建议）、`CONFLICT_ADJUDICATION.md` §C-04（五条硬约束）、`research-content-creature-rules.md`、`research-multiplayer-mod-llm.md`。

## 裁决

1. **采纳（B，立即执行）**：
   - 生物/规则行为以内置**数据 DSL**（RON RuleDef：`trigger → when → then`，条件/权重/效果/元数据 schema 化）与 **Mod 数据覆盖**（RON overlay：追加/覆盖/继承，校验+版本化）承载；
   - 在类型与文档层面**预留扩展端口**（`wb_api` 中 `AgentFacts/Observation/Intent/Effect` 等纯类型与事件订阅点 H01–H19），R1 蓝图 05/13/23 章写明端口但**不实现脚本 VM**；
   - 所有规则求值遵循 C-04：不进每 tick 热路径以外的新增脚本调用；只读快照；派生 RNG `derive_seed(...)`；事务 Effect 可回滚；schema 校验与降级。
2. **暂缓（C-lite：可选沙箱脚本层 Rhai/Luau/WASM）**：蓝图只写“触发条件 + 设计草案（附录）”，**不创建 `wb_script` crate、不公开 ABI、不承诺兼容**。触发重访条件（全部满足才评估）：
   - 核心玩法闭环（P1）稳定、数据 DSL schema v1 冻结；
   - 内容/Mod 作者出现 DSL 无法表达的真实需求清单（≥5 个具体用例）；
   - 原型 `prototype/script-bench`（在飞）显示脚本调用可控制在 0.2–0.4ms/4ms 预算内且确定性/回放可验证；
   - 具备 6–9 人周的独立排期（不与主线抢资源）。
3. **后置（D：开放编程竞技场，WASM ABI + ELO + 幽灵回放）**：仅在 C-lite 落地并验证后作为独立外围模式；不与核心模拟耦合，不影响主线。
4. **对蓝图的回填**：
   - 05 章（AI 分层）：明确“脚本不作为核心机制；可选扩展端口见 13 章附录”；
   - 13 章（数据驱动/Mod/扩展 API）：写清数据 DSL、Mod overlay、H01–H19 订阅点、调试面与 `wb_api` 端口；附录保留 C-lite 草案与五条硬约束；
   - 23 章（Mod 架构）：Mod 走数据 overlay + 钩子（无热编译）；脚本仅作 P3 可选评估项；
   - I-01 探索/辩论文件保留为决策依据（`synthesis/ideas/I-01-scriptable-creature-api/`）。

## 理由摘要（为何不立即 C/D）

- 编程对抗游戏确有成熟先例（只读视图→Intent→刻末裁决→硬预算→确定性回放），且与本项目架构一致；但 C-04 把脚本限制在四类扩展，与 RuleDef 数据 DSL 能力高度重叠，边际收益有限；
- 预算紧张：CA 已占 1.79/4 ms，规则求值 0.35–0.7 ms，脚本运行起点 0.1–0.2 ms、硬上限 0.4 ms；
- 成本被低估：生产级 C-lite 6–9 人周、D 8–16 人周起，另有 ABI/治理/调试黑盒成本；
- 遵循“合理最优、不为小部件牺牲整体”：先做内容/玩法闭环与数据 DSL，把脚本层留给真实需求触发的重访。

## 后续动作

- `prototype/script-bench` 结果作为重访证据归档（不改变本次裁决）。
- I-02（极小快速决策模型）、I-03（内容 API 体系）继续各自探索 → 辩论 → 裁决流程。
