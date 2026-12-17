# I-05 裁决：活世界导演 / 涌现叙事 / 神话与信仰自然生成

> 主进程裁决（2026-12-18）｜依据 `exploration.md`（14 概念 C-01…C-14、路线 A/B/C/D、推荐 A 主 + B-lite + D-lite + C 可选）、`debate.md`（推荐 A(P0)+B-lite(P1)+D-lite(P1–P2)+C(P2 默认关)；驳回 B-full；延后 D-deep；R0 暂不 v0.4）、`CONTRACTS-R0.md` v0.3.1、M-08（Narrative 不入 world_hash、effects_enabled 默认关、M-08-6）、24 章可选 LLM 层、22 章 Story Sifting、21 章 Faith/Favor/Deity/Doom。

## 结论：**部分采纳：A(P0) + B-lite(P1) + D-lite(P1–P2) + C(P2 默认关)**

- **A（P0，采纳）**：22 章现有数据驱动 StoryPattern/StoryCard/编年史模板/Sifting 为主干；内容侧可先落「故事模式/编年史模板/命名基/节日/预言」RON 内容（`CONTENT_WORLD_LORE.md` 已提供 27 编年史模板/12 故事筛选/12 命名基等）；无需新系统。
- **B-lite（P1，采纳）**：**只读导演（Director）**——只消费 `HistoryEvent`/编年史/重要性分数，做「值得看的事件」选择/推送/标注/镜头建议（表现层与 UI），**不影响事件生成、不写世界状态、不进 world_hash**；不新增 SystemId（如需新系统，提案 `0x0095` 走 R0 变更流程，不在本轮冻结）；确定性、可回放。
- **D-lite（P1–P2，采纳）**：**文化内生的神话/信仰演化最小版**——`Faith`/`Favor`/`Deity`/`Blessing`/`Doom`（21 章）与 22 章事件史结合：圣典化（关键事件→教义/模板）、纪念日/节日、口传失真（叙事层「记错」而非事实层错误）、RUMOR 传播/扭曲（若实现，遵守稀疏与存档段/R0 变更）。**先原型验证再进主线**；D-deep（权威新状态/更复杂宗教模拟）延后。
- **C（P2，默认关）**：LLM 仅作「说书人」声音（诗歌/碑文/史官口吻等模板改写），受 24 章边界约束（`effects_enabled` 默认关、Narrative 不入 world_hash、录制回放、模板 fallback）。
- **驳回**：B-full（Director affect event generation / LLM 当导演 / Narrative 入 world_hash）；D-deep 直接进主线（延后先原型）。

## 落点（R2/后续）
- 22 章：Director 只读接口/推送事件选择、圣典化/纪念日/传闻扭曲与 `HistoryEvent` 关系（写成可选扩展）；24 章：说书人声音模板与 C 边界；21 章：D-lite 与 Faith/Favor/Doom 衔接；06/08：事件源与影响；11/26：UI 推送与用例；27：登记 C-01…C-14 采纳台账。
- R0：本轮无需 v0.4；如 D-lite 需新 SystemId/RUMOR 新字段，按变更流程单独提案。
- 原型/实验（供后续）：Director+StoryCard 的 10 年故事回归原型；D-lite 圣典化/纪念日/传闻原型（可择一先做）。
- 保留反对意见：避免过度脚本化/导演化破坏涌现；LLM 不得当导演；Narrative 永不进 `world_hash`。
