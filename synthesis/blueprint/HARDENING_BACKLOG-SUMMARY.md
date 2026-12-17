# HARDENING_BACKLOG 摘要（非阻塞项 Hardening Backlog 总表）

> 详版：`synthesis/blueprint/HARDENING_BACKLOG.md`（HB-001…HB-111，435 行 / 约 8.5 万字符）。任务：`hardening-backlog-extraction`（U39/D39 巡检制度化 + D42 非阻塞项入 hardening backlog）。快照：`game` main `b574f0c`；输入为 A–G 七线巡检、`ARCH_HEALTH_PATROL_LEDGER`（H-01…H-36）、`MVP_SCOPE_TRIAGE` §3/§4/§5、`impl-review-*` 遗留 P1/P2、fix 日志、`content-review-abilities-effects` §11、`prototype-results*`、`CONTRACTS-R0` v0.4 候选、`GAME_DEV_REQUIREMENTS` §7、`queue.md`。

**归并结果：111 条 HB 条目（去重后），类别**：架构 26、质量 16、稳定 13、测试门禁 15、文档 10、性能 10、内容 6、美术 3、音频 2、V1 功能 7、资产 3。
**波次**：Iter-1…5 期间 36｜V0 后 hardening 41｜V1 30｜V2 4。
**难度**：S 48｜M 47｜L 16（S+M 占 85.6%）。
**与在飞任务重叠 30 条**（其中约 12 条为「修复分支已做、待合即关闭」）；**假债务/已关闭约 38 项**（D-01…D-09/D-12/部分 D-15/D-16 随 `01bcad4` 关闭；E 线 P0-E1 与 4 项 P1/P2 修在 `fix-patrol-e-ci` 分支 4527786 待合；F 线 H-17/H-19 已修；各已合分支的 P1 已随 review fixes 关闭）。

**Top 20（收益/成本）**：① HB-050 `wb_data` 去外部 blake3（S★）② HB-027 生产 unwrap/expect 红线清理（M★）③ HB-028 allow reason 治理（S★）④ HB-039 results 产物移出 git（S）⑤ HB-057 合并 runbook 门禁矩阵（S★）⑥ HB-059 verify_all SKIP→FAIL + spec（S★）⑦ HB-063 bench.exe 重名（S）⑧ HB-003 时间常量/CHUNK 单一来源（S）⑨ HB-011 HOLLOW_EDGES 登记（S）⑩ HB-012 wb_api 通配导出改显式（S）⑪ HB-043 18A 分配前下界检查（S）⑫ HB-044 全容器 fuzz 回归（M）⑬ HB-014 错误类型补齐（M）⑭ HB-015 wb_api 契约补全（M）⑮ HB-049 gen hash 切 BLAKE3 + GEN_VERSION bump（M★）⑯ HB-072 权威文档同步批（S）⑰ HB-056 性能回归 harness 合入 + CI（M★）⑱ HB-058 金值/跨平台/真实续跑覆盖（M）⑲ HB-033 mix64 改名（S）⑳ HB-065 verify_all --with-cargo 实跑（M★）。

**可立即并行派发（8 条，不与 V0 冲突）**：HB-039（results 清除 + bench 输出路径）、HB-063（examples 重命名）、HB-043（18A 下界预检）、HB-044（全容器 fuzz 式测试）、HB-014a（StampError/LifeAuditError Error+Display）、HB-057+059（runbook + verify_all 策略）、HB-072+074+080（文档同步批：R0/SHARED_CONTEXT/GAME_DEV/PERF/directives.csv/queue.md）、HB-011（HOLLOW_EDGES 登记）。详版 §3.1 含涉及文件、预计改动与验收命令。

**防复发门禁**：`check_layering.mjs` 已有 19 类规则（LAY-DEP-01…06/MEMBER/SAFE/HOLLOW/UNDECL/PUB-01/TYPE-01/IO/CLK/PANIC/STUB/TODO/ALLOW/SIZE）+ `verify_all.mjs` 已有 `arch.layering`/`docs.contracts_refs`/`state.ideas_sync`/`docs.extra_index_counts`/`cargo.*`；仍需补 14 项（allow reason 校验、版本同步、合并门禁矩阵、台账/需求审计、生产 println、bevy_view job、perf 进 CI、金样钉值、依赖 deny/machete、API 快照、测试卫生、文档命令存在性、硬编码文案、ADR 门禁）。

**给主进程 3 条建议**：① V0 期间只合已修分支 + 存量冻结、新增零容忍（`check_layering --since` + 生产 unwrap 新增 0 + allow 必带 reason），不做新清理任务；② V0 后按「三圈」跑第一批 hardening（第 1 圈机械 S 级 → 第 2 圈安全/门禁 M 级 → 第 3 圈 L 级类型/DSL/拆分重构，每批 1 L + 2–3 S 配套）；③ 把 HB 台账与巡检台账双向映射并设为出口闸门（M9 要求 36 条「Iter 期间」全关闭或裁 DEFERRED；V1 前 Top 20 关闭 ≥80%、S 级清零），每轮 `check_layering --json` 刷新基线与统计。
