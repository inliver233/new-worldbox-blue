# I-03 辩论摘要（2026-12-17｜正文 debate.md 约 2.03 万汉字）

**建议裁决：`adopted`（方案 B 分阶段）**。P0 现在做最小强类型 RON + 加载校验 + 错误报告 + 未读字段审计；P1/P2 触发后分别做生成派生物/Mod overlay 校验、内容 lint/迁移链/SafeFields 原型；P3 可视化编辑器后置不承诺。C（一步到位平台）不推荐；D 仅吸收 LDtk/Tiled/Aseprite（地图/美术）与 JSON Schema 编辑体验，不把 bevy_asset 当内容主加载器；`wb_data` 不改名。

**最强正方**：规模（148 候选→300–600 物种；约 800–1,200 手写规则→1.6 万–3.3 万编译规则）使人工审阅不可持续；错误定位、未读字段审计、稳定 ID 与确定性哈希是规模化前提；生成 JSON Schema/文档/ID 常量防漂移；版本化越早越便宜；P0 可与 theme 13 的 M1/M2/M3/M7 合并，I-03 增量 ≤10 人日 [推断]。

**最强反方**：P1 后能力非 MVP 刚需；早期 schema 高频变动，过早冻结 api_version 是永久负债；schemars 对 RON 表达、HotDiff 耗时、加载性能均未实测（Q1–Q5）；SafeFields 热重载与确定性/缓存失效冲突，Factorio/CDDA/RimWorld 均不做热重载；已有 RON overlay+DSL+校验研究已覆盖 80%，应先把 40 物种 demo 与玩法闭环跑通。

**裁判要点**：P0 把不可逆契约写死——Rust 类型 SSOT、稳定 ID 命名空间、`CONTENT_SCHEMA_VERSION=1`、`data_hash`/`rule_hash`、五层叠加顺序、补丁闭集、`ContentDiagnostic` 全量收集 + `file:line:col` + `path` + `did_you_mean` + `--format json`；热重载默认 `NewWorldOnly`，`SafeFields` 仅 P2 离线原型、仅单机/编辑器，回放/联机禁用或记外部输入；不实现脚本 VM/脚本元数据注册（I-01 C-lite deferred，仅预留 `scripts` 段端口）；I-02 权重表仅在其采纳后作为内容资产。

**回填**：02/12/13/14/20/23/26/27 章 + R1 任务书 + IDEAS_REGISTRY。**待验证**：Q1 RON 诊断、Q3 加载性能、Q5 双平台 data_hash（P0 前）；Q2 schemars、Q7 冲突检测（P1 前）；Q4 HotDiff、Q11 迁移链（P2 前）。
