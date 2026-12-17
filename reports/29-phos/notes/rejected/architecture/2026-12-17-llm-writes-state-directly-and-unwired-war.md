# Agent Note: 让 LLM 直接改写国家状态，并用"无人写入的字段"承载战争规则（被否路线）

Status: rejected — 让模型直接改状态会破坏不变量，而把完整战争规则挂在没有写入入口的字段上会让整套系统空转；只保留为踩坑警示。

## Problem

在 LLM 驱动的历史/地缘模拟器里，为了让"玩家说一句话就能改变世界"，很容易走向两条捷径：一是让模型直接返回/修改国家状态对象（或调用改状态工具），省去"字段枚举 + 钳制 + 结算"的中间层；二是先把规则写完整（例如渐进战争、制裁、国内法案），并把开关挂在 `at_war_with`、`sanctions_by`、`active_events` 这类状态字段上，指望"以后某处会设置它们"。Phos 的实际代码同时展示了这两条捷径的诱惑与代价：大量展示字段只读不写、完整战争规则因缺少写入入口而无法触发，调试者很难判断是模型没触发还是系统根本没接通。

## Proposal

曾拟议/实际走过的路线（冻结记录，供后来者识别不要再走）：

1. **让 LLM 直接产出或修改状态**：把 `country_states` 的完整对象（或任意 JSON Patch）交给模型作为输出格式，由后端直接合并；理由是字段无关、扩展快慢由模型决定，且演示时任何玩法都"看起来能做"。
2. **规则先行、入口后补**：先实现 `_progress_war_invasions`、`_trigger_alliance_defense`、`_end_war`、`_apply_war_attrition` 等完整战争函数（`backend/app/services/game_engine.py:825-1067`），并约定用 `CountryState.at_war_with`（`models/country.py:64`）表示交战；行动与事件 schema 暂不提供宣战字段，等后续版本再加。同样先把 `sanctions_by`、`active_events` 放进状态结构并做合并/读取（`game_engine.py:80-82, 684-686`），但暂时不提供写入者。
3. **展示即功能**：前端 `RegionPanel` 显示 "Regions can be automatically captured during simulation." 并提示 Active conflicts（`frontend/src/components/Regions/RegionPanel.tsx:107-112`），默认玩家会认为战争已可玩。

## Alternatives considered

- **直接改状态（本提案路线）** — 最强论据是表达自由度最高、任何新玩法无需改后端解析器，LLM 的创造力不被字段表束缚；但被否掉的原因是：范围/外键/不变量交给模型（关系分可越界、稳定度可负数、国家可指向不存在 ID），一旦出错难以定位且存档会被污染；同时产物无法稳定解析，前端也依赖固定字段（`frontend/src/types/index.ts`）。Phos 最终实现了现在时版本：LLM 只输出受枚举字段约束的增量，由 `_parse_action_json` 与 `apply_action_result_to_session` 两层钳制（`ai_service.py:622-701`、`game_engine.py:212-318`）。
- **规则先行、入口后补（本提案路线）** — 最强论据是先把复杂算法写好、以后接入口很省事，且便于单独测试规则函数；但被否掉的原因是：没有写入者的状态字段会让"展示层承诺"与"实际行为"永久脱节——在当前代码里 `at_war_with` 的唯一写入点是 `_trigger_alliance_defense`（`game_engine.py:852-856`），而它只在 `_progress_war_invasions` 遍历既有战争对时被调用（`941-953`），LLM 的行动 schema 与事件 schema 都没有 war 字段（`ai_service.py:486-529, 735-745`），所以战争永远不启动；`sanctions_by`、`active_events` 同样没有任何写入之处。若重提，必须先同时交付"写入入口 + 读取消费 + 端到端测试"三件套。
- **保留展示但不实现/隐藏未通功能** — 最强论据是减少未完成功能暴露；但被否掉的原因是隐藏规则会浪费已写好的代码与 UI 空间，不如显式标注实验状态；当前仓库选择了展示但未接线，正是要避免的中间态。

## Risks

若有人重新提出"让模型直接改状态"或"先把规则写出、入口后补"，需要先满足以下条件才可接受：

- 直接改状态方案必须配合 JSON Schema 强校验、外键校验、服务端 diff 审核与事务回滚，且证明其解析/合并代码不比固定字段枚举更短更可测；
- 规则先行方案必须把新状态字段的"写者（入口）、读者（消费）、触发条件、测试用例"写进同一份设计与 PR，且在前端/文档中明确"未接线"状态，禁止展示层暗示功能已生效；
- 任何宣称可玩的能力都要有一条从玩家输入到状态落盘、再到前端渲染的端到端测试，并且能被 `rg` 找到唯一写入点。
