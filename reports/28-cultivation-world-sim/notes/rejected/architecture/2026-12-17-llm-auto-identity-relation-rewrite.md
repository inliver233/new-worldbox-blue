# Agent Note: 由 LLM 自动判定并改写角色身份关系（RelationResolver 路线）

Status: rejected — 关系身份改由确定性动作结算与数值友好度驱动，全量 LLM 关系裁判在 `src/` 已无用调用方且成本/可控性不达标

## Problem

修仙世界的核心叙事之一是关系的变化：两个角色因共同经历结为道侣、拜师收徒、义结金兰，或因背叛反目。如果所有关系升格都只能由玩家显式发起的动作（表白、收徒）触发，AI 角色之间很难自发形成长期羁绊；但若让数值友好度自动跨过阈值就改身份，又会显得机械——两个互相刷好感的角色为何突然“结为道侣”，缺少叙事理由。系统需要一个能根据最近互动事件判断“这对角色是否应该新增/解除某种身份关系”的机制。

## Proposal

曾拟议并部分实现的路线是 `RelationResolver`：对每一对潜在关系角色，读取最近 10 条两人之间的共同事件、双方详细信息和当前关系描述，调用 LLM 任务 `relation_resolver`（模板 `relation_update.txt`），要求返回 `{changed, change_type: "ADD"|"REMOVE", relation: <Relation 枚举名>, reason}`。若 `changed=True`，按枚举名解析出 `Relation`，ADD 时通过语义化方法写回双方 `RelationState.identity_relations`（并处理 `IS_MASTER_OF`/`IS_DISCIPLE_OF`/`IS_LOVER_OF` 等方向反转），REMOVE 时调用 `cancel_relation`；产出一条 `is_major=True` 的事件，对道侣/师徒/义兄弟还会触发 `configure_positive_bond_event` 与 `apply_positive_bond_warmth` 给亲友加好感；`run_batch(pairs)` 用 `asyncio.gather` 并发处理成对角色（`src/classes/relation/relation_resolver.py:23-181`）。配套配置在 `static/config.yml:14` 把 `relation_resolver` 设为 `fast`；`test_mode_fallbacks.py:53-54` 为其提供 `{"changed": False}` 的 fallback；`tests/conftest.py:257` 在全局 mock 中 patch `RelationResolver.run_batch`。

## Alternatives considered

- **确定性动作/事件结算身份关系（最终采用）。** 最直接的论点是可预测、零 token、易测试：`Confess`（表白）、`SwearBrotherhood`（结拜）、`SectDecider` 招募/传道、`fortune` 拜师、`avatar_init` 出生关系都直接写入 `RelationState`，每次结果都能由参数与随机数确定；LLM 若参与只在“社交类动作后的友好度微调（`relation_delta`，钳制 ±6）”与“是否接受”的有限选择里出现。现存代码即此形态：`phase_handle_interactions` 已退化为只记录事件 ID 的空函数，`phase_evolve_relations` 仅刷新数值关系档位，`phase_update_calculated_relations` 每年 1 月做回归与二阶关系推导（`src/sim/simulator_engine/phases/social.py:7-33`）；数值友好度带阈值/迟滞/冷却/年度回归（`src/classes/relation/relations.py:69-141,440-457`），身份关系另有下限保护（`relations.py:317-323`）。被路线放弃的原因：动作结算已经覆盖了玩家可预期的主要关系来源，且不会让角色凭空“被 LLM 配平”。
- **完全由数值阈值自动升降身份（纯规则路线）。** 最强论点是更简洁、完全可解释：友好度 ≥60 自动变道侣/挚友，≤-60 自动敌人。被否/未采用的原因：身份关系（师徒、道侣、义兄弟）在修仙设定里是有仪式与后果的事件，需要明确动作与事件记录；与 `NumericRelation` 混在一起会让“朋友/挚友”这种数值档位与“道侣”这种身份关系难以区分。最终保留两轨：数值档位由 `friendliness` 推导（含迟滞与冷却），身份关系只能由明确动作/事件写入。
- **保留 LLM 自动裁判，但降低频率/只处理高好感对。** 最强论点是折中：既有叙事理由又能控成本，可以只对 `friendliness` 超过阈值或刚发生大事的少数角色对调用。未落地原因（[归纳]）：项目已把“LLM 做选择”全部收拢为 `single_choice` 与动作决策两类受控入口，再维护一套“开放式关系裁判 + 方向反转 + 事件联动”的并行写路径，与后来统一的 `StepContext`/事件/测试模式设计不一致；且 `relation_update` 输出的是关系枚举名与 change_type，模型可能给出不存在或有向错误的关系，需要额外校验。

## Risks

- **若重新提出该路线，需要先满足的条件**：① 提供成对候选的筛选规则与上限（否则 O(N²) 对 × 每月一次 LLM 不可接受）；② 输出必须改为有限选择或严格白名单（`change_type × relation` 合法组合 + 方向语义），并由 `single_choice` 统一 fallback；③ 明确它与数值友好度、动作结算（表白/结拜/收徒）的优先级，避免同一对角色在同月被动作与 LLM 双重改写；④ 需要把身份关系变更事件与 `apply_positive_bond_warmth` 等亲友连锁效果纳入观察者传播/存档回归测试。
- **当前仓库中的残留风险（如实记录）**：`relation_resolver.py` 仍存在、`config.yml:14` 仍配置档位、`test_mode_fallbacks.py` 仍注册该任务、`tests/conftest.py:257` 仍 patch `run_batch`，极易让人误以为该路径仍在运行；维护时应删除或显式标注为废弃，并补一条测试断言 `src/` 内不存在 `RelationResolver.run_batch(` 调用（或直接移除死代码与配置项）。
