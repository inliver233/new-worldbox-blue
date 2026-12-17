# I-09 进度存档（主进程收尾通知，2026-12-17 中断）

- 状态：**未完成**。`exploration.md` 尚未落盘（无半写文件）；收到主进程并发下调通知后停止。
- 已完成：
  - 已读 I-01 exploration §0 / verdict / debate-SUMMARY、I-02 verdict、I-03 verdict、IDEAS_REGISTRY、SHARED_CONTEXT §7–§14、CONTRACTS-R0 v0.3.1 相关节（SYS-0004 SCRIPT、CRATE-06 wb_script、TYPE-13/14/19、BUD-SCRIPT、GATE-13、§3.1.1）、草案 23 章 §4、18 章、prototype/script-bench 与 ai-bench 结果、game 仓库现状（wb_headless 子命令、wb_api IntentKind、workspace 13 crate）。
  - 已抓取并保存外部快照 11 项到 `web_refs/idea-09/`（Blockly、CodinGame、Colobot、Terraria Wiring、Autonauts、The Farmer Was Replaced、Screeps: Arena Steam、Minecraft Code Builder、Bot Bowl、GitHub API 检索、Veloren GitLab），来源清单与失败记录写入 `web_refs/idea-09/SOURCES.md`；复用 `web_refs/idea-01/` 快照。
  - 已完成正文构思与 §0 草稿：推荐路线 **A+B 首发（同一 Arena IR：积木/卡牌/文本前端）+ C 可选（wasmi 默认，独立 wb_arena/feature 默认关）+ D 仅离线可选（解说/教练/代理，默认关）**；不改写 I-01 裁决；不解禁 SCRIPT、不建 wb_script。
- 待恢复时完成：`synthesis/ideas/I-09-arena-programming/exploration.md`（≥9,000 中文字），章节：§0 路线 A/B/C/D 推荐与做/延后/驳回；§1 概念 ≥10（已规划 16 个：积木/卡牌编辑、Arena IR 与驯化算法循环、独立 arena 旁路、回合/实时与观战回放、共享程序包 content_hash、课程关卡挑战、PvP/PvE 与赛季变体、燃料/性能配额、安全沙箱与信任分级、燃烧/电力/信号行为原语、观战解说 24 LLM 可选、本地 ELO/幽灵排行、社区赛季治理、Arena→World 导出、回放调试器、场景/规则集数据化）；§2 蓝图整合（SCRIPT/wb_script/沙箱预算/只读视图/Intent 白名单/确定性回放/wasmi 版本内存/五条硬约束/I-01 重访/R0 v0.4 需求）；§3 性能成本模型（script-bench EV-P25–P28、ai-bench 对照）；§4 最小 arena 原型验证计划；§5 风险/开放；§6 辩论题 ≥8（已规划 12–13 题）。
