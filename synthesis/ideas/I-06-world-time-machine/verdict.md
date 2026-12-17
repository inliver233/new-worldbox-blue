# I-06 裁决：世界时间机器（回放观看 / If-世界分支 / 编舞与 Remix）

> 主进程裁决（2026-12-18）｜依据 `exploration.md`（15 概念 TM-01…15、路线 A/B/C/D、推荐 B）、`debate.md`（推荐 B 分阶段 P0/P1/P2；延后 TM-06/分享码/Remix；驳回实时倒带与内嵌编码器；需 R0 v0.4）、`CONTRACTS-R0.md` v0.3.1、`prototype-results-save.md`/`prototype-results-net.md`、M-08-2/M-08-4。

## 结论：**采纳路线 B（分阶段 P0 → P1 → P2）**

- **P0（采纳，下一步实现/原型）**：只读**回放观看 + 时间轴 UI**——基于 12 章 TOC/keyframe/`ReplayCheckpoint`/事件史/编年史，时间轴 scrub、关键帧跳转、事件书签、回放中 `StateHash`@50/`world_hash`@400（M-08-2）校验与 `FirstDivergence` 定位；不修改原存档。
- **P1（采纳，需 R0 v0.4 变更或 12 章接口扩展）**：**If-世界分支**——从任意 keyframe 分叉（快照复制/增量 delta + 新分支命名空间：branch_id、派生 seed 保持确定性、不污染原分支），分支对比（diff：人口/疆域/事件/指标）；分支存档独立命名与 TOC 扩展。**需 R0 v0.4 登记段/字段/可能的新 SystemId（走变更流程）**。
- **P2（延后）**：编年史影片/相册导出、世界见证者自动导览、回放集锦、失败博物馆、时间胶囊、联机回放标注等（在 P0/P1 稳定后评估）。
- **延后/驳回**：
  - 延后：TM-06、分享码、Remix（待 content_hash/内容指纹稳定且有需求）。
  - **驳回**：实时倒带（rewind buffer）、内嵌编码器（导出用外部离线工具/脚本）。
- **原型/实验**：`prototype/time-machine-branch`（branch-from-keyframe 确定性分支 + diff + 增量快照大小实测）作为 P1 门控；若分支增量 > 阈值（如单分支 ≥ 全量快照 50% 或恢复 > 200 ms）则回退为「仅 P0 回放观看 + 导出快照文件」。

## 落点
- 12 章：keyframe/分支命名空间/增量快照接口（R0 v0.4 提案）；11 章：时间轴 UI；22 章：事件书签/因果链高亮；23/24/26：desync/replay/用例对齐；27：登记 TM 采纳台账。
- 保留反对意见：分支/存档膨胀与复杂度、联机/防作弊边界、UI 复杂度；以 P0 先行、P1 实测门控、P2 延后控制风险。
