# R2 全量审校 · B 组（跨章流程闭环）摘要

- 范围：R1 全部 29 章六条链路；权威 R0 v0.3.1；`audit_blueprint --strict` 0 error/246 warning。
- 计数：B-01…B-20，**P0 0 / P1 6 / P2 14**。链 3（AI/寻路/劳动/经济）PASS；链 1/2/4/5/6 PARTIAL，无 FAIL；无孤儿 MUST/GAP（01 MUST、R-01…R-25、GAP-01…24 与 26 双向齐全）。
- 最严重 3 条：
  1. B-01（P1）R0 v0.3.1 T-03/T-12 存档子区未落稿：12 §6.2/§8 缺 16B `ecology_state`、18D `resources`/`gen_meta`（12:348 仍“待 v0.3”），03 Q-03-16、04:1317/1341 同样滞后。
  2. B-02（P1）`IgniteCause`/`ExtinguishReason` owner=04 但 04 无枚举定义；19/21/27 引用，27 仍写 `ExtCause`。
  3. B-03（P1）`ChronicleEntry` 4 字段与 `ChronKind` 扩展未并入 08；08/22 词表异名，22:403 的 `DoomStart/DoomEnd` 与正文 `DoomStarted/DoomEnded` 不一。
- 其余 P1：B-04 火种 2–4 处（01/14/26）vs 06/15/22 写死 3 处；B-05 `RelKind` 同名异义（05/20 物种级 vs 06 人级且称共用）；B-06 12 章仍 L1/L2/L3、缺 `DetL1–3`/`SaveHeader`。
- P2：02 登记簿缺新类型（B-07）；21 `FD-31`→`FD-64`（B-08）；16 `FD-32…FD-39` 应为 `FD-35…FD-44`（B-09）；`FaithState.favor`/`FaithWorld.favor` 双份（B-10）；`CommandKind` 复制 `Issuer`（B-12）；`StageSeeds[16]` 未冻结＋两套重试无衔接（B-13）；24 段 21 侧车未入 R0（B-17）；`PATH_EXPANSIONS_PER_TICK` 待登记（B-18）；`HeatSources` 子区未定（B-19）；`SiteCandidate` 无消费者（B-20）。
- 待裁 8 项（§3 D-B1…D-B8）与 owner 分派（§4）见 `r2-group-b-flow.md`；P1 均可 owner 章 R2 就地修订。
