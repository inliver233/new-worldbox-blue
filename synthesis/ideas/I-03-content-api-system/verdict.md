# I-03 裁决：完备内容 API 体系（主进程）

- 日期：2026-12-17
- 状态：**已裁决** — 方案 B（分阶段）`adopted`；C（一步到位完整内容平台）`rejected`；D（现成工具链/编辑器框架）仅**吸收其体验与格式**（LDtk/Tiled/Aseprite/JSON Schema 编辑体验），不把 `bevy_asset` 当内容主加载器。`wb_data` 不改名；不实现脚本层（I-01 C-lite 已 deferred）。
- 依据：`exploration.md`（1.78 万汉字，17 案例）、`debate.md`（2.03 万汉字，10 项交锋、15 条硬约束）、`CONFLICT_ADJUDICATION.md` §C-04/§D/§E、`themes/13`、`research-content-creature-rules.md`、`research-multiplayer-mod-llm.md`。

## 裁决与分期

- **P0（立即，I2 实现阶段首个 `wb_data` 里程碑）**：
  1. Rust 类型 SSOT（`wb_data` 强类型定义：CreatureDef、RuleDef、BiomeDef、PowerDef、ItemDef 等），RON 序列化；
  2. 加载期校验 + `ContentDiagnostic`（文件/行号/条目 ID/字段路径/修复建议）+ 未读字段审计（未知字段拒绝/告警分级）+ 稳定内容 ID + `schema_version` + `content_hash`（source/data/rule_hash 分层）+ 闭集 Patch 规范（append/override/remove）；
  3. 内容加载阶段 0–5（读入→解析→校验→继承/补丁解析→索引构建→冻结哈希），确定性内容哈希，热重载默认关闭。
- **P1**：生成派生物（ID 常量、JSON Schema、文档/图鉴 Markdown、测试注册表）；Mod overlay 校验与存档段 `mod_data`（CONTRACTS-R0 段号为准）；`H01–H19` 钩子点与 `wb_api` 四件套；未读字段/版本兼容诊断。
- **P2**：内容 lint、单向 CSV 导入/导出、AST 迁移链（四轴版本化：schema/内容/存档/规则）、`SafeFields` 热重载离线原型（仅编辑器模式）。
- **P3**：可视化编辑器后置（可借鉴 LDtk/Tiled/JSON Schema 表单体验）。
- **硬约束（写入 R1 13/20/23 章与实现规范）**：schema 版本号必填；稳定内容 ID（不得复用/改名）；确定性 content_hash；运行期不执行任意代码（脚本层 deferred）；校验错误统一 `ContentDiagnostic` 格式；热重载默认关闭且在非确定性编辑模式；source/data/rule_hash 三者分离并进存档/回放校验；“600 物种 × 2–5 万规则”须给出索引与求值预算（与 PERF_BUDGET / GAP-P17 对齐）。
- **重访触发条件**：若内容制作规模超出 RON+代码生成能力（如需要非程序人员实时编辑或复杂图形化逻辑编排），再评估 P3 编辑器；若需要运行期动态脚本，回到 I-01 的 C-lite 触发条件。

## 理由摘要

- 数百种生物 × 数万规则需要强类型 SSOT + 机器校验 + 文档/常量生成，否则不可维护；
- P0 成本低、与 `wb_data` 现有规划一致，直接支撑 I2 实现；P1/P2 逐步叠加，避免一步到位平台化（C）的过度设计；
- 与 I-01（B adopted）、I-02（B0 adopted）、themes/13（RON 强类型原型库+阶段 0–5+未读字段审计）完全一致；遵循“合理最优”。

## 后续动作

- 将硬约束回填 `CONFLICT_ADJUDICATION.md` §E 与 R1 的 02/13/20/23/26/27 章任务口径（R1 子进程可读本文件）。
- 实现阶段 `wb_data` 按 P0 范围编写任务书（I2）。

> 备注：三项 IDEAS LAB 议题裁决完毕——I-01 B adopted（数据 DSL，C-lite/D deferred）、I-02 B0 adopted（离线调参→可读权重表，B1/C deferred、D rejected）、I-03 B 分阶段 adopted。
