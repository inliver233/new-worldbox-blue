# workspace/scripts

## audit_blueprint.mjs — 蓝图 R1/R2 机械审校工具

零 npm 依赖（仅 `node:fs` / `node:path` / `node:url`），只读草案目录 `从零开始的全新worldbox文档大全（也是最初的草案）/`，输出终端摘要表 + Markdown/JSON 报告。

### 用法

```bash
node workspace/scripts/audit_blueprint.mjs                      # 全书审计 + 写 synthesis/qa/blueprint-audit-r1.{md,json}
node workspace/scripts/audit_blueprint.mjs --json               # 全书审计，仅 stdout 输出 JSON（不写文件；加 --write 可同时写）
node workspace/scripts/audit_blueprint.mjs --doc 01             # 单章审校（终端表；不写全书报告）
node workspace/scripts/audit_blueprint.mjs --doc 01 --json      # 单章 JSON
node workspace/scripts/audit_blueprint.mjs --doc 01 --strict    # 单章严格模式：有 error 退出码 1
node workspace/scripts/audit_blueprint.mjs --strict             # 全书严格模式
node workspace/scripts/audit_blueprint.mjs --self-test          # 内置自测（CLI 参数 + 纯函数 + 真实文件）
node workspace/scripts/audit_blueprint.mjs --help
```

环境变量 `BLUEPRINT_AUDIT_ROOT` 可覆盖工作根（默认脚本上两级目录）。

### 检查项（11 组）

1. **file_inventory**：按 `workspace/state/blueprint.json` 的 19 基础章 + `planned_new_chapters` 9 新增章检查文件存在/缺失；草案目录未授权文件（允许 `*.fusion-notes.md`、`EXTRA_INDEX.md`）。
2. **header_block**：首 10 行含 `文档版本/最近修订/主责/上游/下游` 五字段，且 `最近修订` 含 `R1`。
3. **skeleton_sections**：统一骨架 5 节 `调研依据 / 决策记录 / 验收与测试 / 开放问题 / 读完必须能回答`。
4. **word_count**：中文字符数（`[\u4e00-\u9fff]`）≥ 每章下限（解析 `R1_CHAPTER_BRIEFS.md` §2.0 表，缺失用内置表）。
5. **evidence_stamps**：去除围栏代码块/行内代码/标题行后，带单位或千分位的数字须同行带六档戳、`【原型实测…】`、`[本稿推断，待验证]`、`[依据: …]`、`EV-xx` 或 `[待验证]/[推断]/[待实测]/[设计估算]/[原型未迁移]/[未运行]/[待裁决]` 等限定符；统计无戳数字并保留前 50 条样本。
6. **not_found_as_fact**：`【未找到依据】` 出现位置；在 `调研依据/决策记录/开放问题` 之外、且无否定/限定语境时标为“疑似当事实”。
7. **anchors**：提取 `project_id:path:line`、`project_id path:line`、`project_id/path:line`、`reports/…:line`、`synthesis/…:line`、`repos/…:line`、`prototype|workspace/…:line` 与通用 `path:line`；对 `reports/`、`synthesis/`、`repos/`、`prototype/`、`workspace/` 及草稿同目录 `NN-*.md:line` 校验文件存在与行号范围（外部/前作路径仅计数不校验）。
8. **terms_forbidden**：禁用表述/旧词/已裁决冲突关键词（GOAP 已有实现、JPS 采用、Story Sifting 已有、KeeperRL 行为树、Context Steering 影响图、相机决定 LOD、每 tick 移动一格、每格 20 B、23 种生境、9600 万、12 ms 流场、17 B、Bevy 0.18 未限定、river_flow、rsv 等）；子句内否定/反驳语境（不做/不得/反例/被否/删旧/[已修正] 等）豁免；`forbidden` 计 error，`review` 计 warning。
9. **cross_refs**：`见 NN 章 §x` 与 `见《NN》§x` 跨章引用：目标章节存在、小节编号在目标章标题中存在。
10. **cgap_coverage**：解析 `R1_CHAPTER_BRIEFS.md` §2.0 速查表（必改 C / 主 GAP 列）、GAP 认领矩阵段落与各章任务卡“文件”行，汇总每章分配的 C-xx / A-xx / GAP-xx，检查章节正文是否提及。
11. **markdown_links**：草稿目录内 `[…](*.md)` 相对链接目标存在。

### 现行口径说明

- 无戳数字的“单位数字”单位表对齐 `evidence-ledger.md` §6 并略扩（含 `条/次/种/像素/格/tick` 等）；≤3 的通用计数（个/条/种/张/次…）与 `1×` 视为琐碎计数，不纳入无戳统计。
- 行号按文件 `\r?\n` 切分，1 基；跨行 `start-end` 会校验结束行范围。
- 默认全书运行写 `synthesis/qa/blueprint-audit-r1.md` 与 `.json`；`--doc` / `--json` 默认不写文件，避免覆盖基线报告。
- 自测：`node workspace/scripts/audit_blueprint.mjs --self-test`（覆盖参数解析、矩阵/认领解析、证据戳/术语/锚点纯函数、真实 `blueprint.json` 与 `01-需求与约束.md`、单章端到端）。

## verify_all.mjs — 统一验证入口（文档/仓库门禁汇总）

零 npm 依赖（仅 `node:fs` / `node:path` / `node:url` / `node:child_process`），Node >= 18，跨平台；串行执行文档/仓库门禁并输出汇总 JSON/Markdown/日志。

### 用法

```bash
node workspace/scripts/verify_all.mjs                 # 完整模式，写三件套报告
node workspace/scripts/verify_all.mjs --fast          # 快速模式：跳过 archived notes / audit_reports / audit_deep / 链接抽检（记 SKIP）
node workspace/scripts/verify_all.mjs --json          # stdout 仅输出汇总 JSON（仍写报告，除非 --no-write）
node workspace/scripts/verify_all.mjs --out <file>    # 自定义状态 JSON 输出路径（默认 synthesis/qa/verify_all_status.json）
node workspace/scripts/verify_all.mjs --no-write      # 只读运行：不写任何文件（调试/自测用）
node workspace/scripts/verify_all.mjs --timeout <ms>  # 单个子命令超时（默认 180000 ms）
node workspace/scripts/verify_all.mjs --help
```

- **输出**：`synthesis/qa/VERIFY_ALL_STATUS.md`、`synthesis/qa/verify_all_status.json`（schema `verify_all_status/v1`）、`synthesis/qa/verify_all.log`。
- **只读保证**：不修改 `workspace/state/*`、`reports/`、`synthesis/` 既有内容；只写上述报告文件（`--out` 可改 JSON 路径）。
- **退出码**：`0` = 无 FAIL（WARN/SKIP 不阻断）；`1` = 存在 FAIL；`2` = 参数/致命错误。
- 相关产物：`synthesis/qa/VERIFY_ALL_STATUS.md`、`synthesis/qa/verify_all_status.json`、`synthesis/qa/verify_all.log`。
