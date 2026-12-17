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
node workspace/scripts/verify_all.mjs --quick         # --fast 的别名
node workspace/scripts/verify_all.mjs --with-cargo    # 追加 game 仓 cargo 门禁：fmt / clippy / test / rustdoc（耗时，默认 SKIP）
node workspace/scripts/verify_all.mjs --cargo-timeout <ms>  # 单个 cargo 子命令超时（默认 900000 ms，仅 --with-cargo）
node workspace/scripts/verify_all.mjs --strict-docs   # 新文档检查（contracts_refs / ideas_sync / extra_index_counts）有问题时记 FAIL 而非 WARN
node workspace/scripts/verify_all.mjs --json          # stdout 仅输出汇总 JSON（仍写报告，除非 --no-write）
node workspace/scripts/verify_all.mjs --out <file>    # 自定义状态 JSON 输出路径（默认 synthesis/qa/verify_all_status.json）
node workspace/scripts/verify_all.mjs --no-write      # 只读运行：不写任何文件（调试/自测用）
node workspace/scripts/verify_all.mjs --timeout <ms>  # 单个子命令超时（默认 180000 ms）
node workspace/scripts/verify_all.mjs --help
```

- **输出**：`synthesis/qa/VERIFY_ALL_STATUS.md`、`synthesis/qa/verify_all_status.json`（schema `verify_all_status/v1`）、`synthesis/qa/verify_all.log`。
- **只读保证**：不修改 `workspace/state/*`、`reports/`、`synthesis/` 既有内容；只写上述报告文件（`--out` 可改 JSON 路径）。`--with-cargo` 只在 game 仓运行 cargo（构建产物写 `CARGO_TARGET_DIR`，不改源码）。
- **退出码**：`0` = 无 FAIL（WARN/SKIP 不阻断）；`1` = 存在 FAIL；`2` = 参数/致命错误。
- 相关产物：`synthesis/qa/VERIFY_ALL_STATUS.md`、`synthesis/qa/verify_all_status.json`、`synthesis/qa/verify_all.log`。

### 检查项（共 36 项：默认执行 32 项 + 4 项 cargo 门禁默认 SKIP）

原有 28 项（notes×9、audit_blueprint、audit_reports、audit_deep、state.json×7、state.csv×3、dir×5、docs.links_spotcheck）保持不变；新增：

| # | 检查项 id | 内容 | 判级 | 说明 |
|---:|---|---|---|---|
| 29 | `arch.layering` | 调用 `check_layering.mjs --json`：game 仓依赖方向/环/unsafe/空壳边/同名类型/度量 | P0 → **FAIL**；其余 WARN；game 仓或 cargo 不可用 → SKIP | 约 2–4 s（含 `cargo metadata --no-deps --offline`）；默认读 `workspace/state/arch_metrics_baseline.json` 做对比（不写文件） |
| 30 | `docs.contracts_refs` | 草案/专题/分册中 `C-0x/FAMILY-NN` 契约引用在 `CONTRACTS-R0.md` 存在性（排除 `C-0x/D-xx` 决策引用/串联） | 默认 **WARN**；`--strict-docs` → FAIL | 当前基线：tokens≈3093，未解析 4（`C-02/SAVE-04`×2、`C-02/ENG-06`×2，对应 patrol-f P2 记录） |
| 31 | `state.ideas_sync` | `ideas.json` ↔ `verdict.md` ↔ `IDEAS_REGISTRY.md` 状态/行数一致性 | 默认 **WARN**；`--strict-docs` → FAIL | 当前基线：I-01…I-09 均有 verdict；IDEAS_REGISTRY 仅 3 行且状态仍为 open（patrol-f P1-08） |
| 32 | `docs.extra_index_counts` | `synthesis/{themes,volumes}/EXTRA_INDEX.md` 声明中文字/字符数 vs 实测（±35% 阈值） | 默认 **WARN**；`--strict-docs` → FAIL | 当前基线：50 条中 6 条偏差超阈（patrol-f P2-01 的 7 条口径略有不同） |
| 33–36 | `cargo.fmt` / `cargo.clippy` / `cargo.test` / `cargo.doc` | game 仓 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | 仅 `--with-cargo` 运行；未启用记 SKIP；失败 → FAIL | 耗时（冷构建可达数分钟）；默认 `--cargo-timeout 900000`；`--fast` 不影响（仍需显式 `--with-cargo`）；game 仓默认 `<docsRoot>/../game` 或 `GAME_REPO` |

- 新增文档检查默认 WARN 以免把既有已知文档债（patrol-f 已登记的 P1-08 / P2-01 等）变成门禁 FAIL；`--strict-docs` 可升级为 FAIL。
- `cargo.*` 在 `--fast` 下不会自动运行（避免拖慢快速门禁）；适合合并前/夜间/发布前使用 `node workspace/scripts/verify_all.mjs --with-cargo`。
- 环境变量：`GAME_REPO`（game 仓路径）、`CARGO`（cargo 可执行文件）；`cargo` 默认查找 `PATH` 与 `E:\rust\cargo\bin\cargo(.exe)`，并兜底 `CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`。

## check_layering.mjs — 游戏仓架构分层 / 依赖方向 / 度量门禁

零第三方依赖（仅 `node:fs` / `node:path` / `node:url` / `node:child_process`），Node >= 18，跨平台；**只读** game 仓（`cargo metadata --no-deps --offline` + 源码词法扫描 + `git rev-parse/status` 只读），不写 game 任何文件。

### 用法

```bash
node workspace/scripts/check_layering.mjs                        # 人类摘要（自动对比 workspace/state/arch_metrics_baseline.json 若存在）
node workspace/scripts/check_layering.mjs --json                 # stdout 仅输出 JSON（schema arch_layering/v1）
node workspace/scripts/check_layering.mjs --out <file>           # 同时把完整 JSON 写入文件
node workspace/scripts/check_layering.mjs --strict               # P0 违规/unsafe 非 0 退出（退出码 1）
node workspace/scripts/check_layering.mjs --snapshot <file>      # 保存指标快照（arch_metrics_baseline/v1）
node workspace/scripts/check_layering.mjs --compare <file>       # 与指定快照对比并输出复检表（覆盖默认基线）
node workspace/scripts/check_layering.mjs --no-baseline          # 不自动读取默认基线
node workspace/scripts/check_layering.mjs --since <ref>          # 仅保留 <ref>...HEAD + 工作区改动文件相关 findings（PR 级，best-effort；无 file 的全局项保留）
node workspace/scripts/check_layering.mjs --path <gameDir>       # 指定游戏仓（默认 <docsRoot>/../game 或 env GAME_REPO）
node workspace/scripts/check_layering.mjs --cargo <bin>          # 指定 cargo（默认 env CARGO 或 PATH / E:\rust\cargo\bin）
node workspace/scripts/check_layering.mjs --help
```

### 环境变量与退出码

- `GAME_REPO`：game 仓路径（默认 `<docsRoot>/../game`，即 `E:/新worldbox项目调查/game`）；`--path` 优先。
- `CARGO`：cargo 可执行文件；未找到时自动尝试 `E:\rust\cargo\bin\cargo.exe`（Windows）/ `/e/rust/cargo/bin/cargo`，并兜底 `CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`（PATH 自动前置 cargo bin）。
- **退出码**：`0` = 正常完成（默认不因违规失败，仅报告）；`1` = `--strict` 且存在 P0 违规或 `unsafe`；`2` = 参数/致命错误（找不到 game 仓、cargo 不可用、`cargo metadata` 失败/JSON 不可解析）。
- 默认基线：`workspace/state/arch_metrics_baseline.json`（若存在自动对比并在 JSON `comparison` 与人类摘要 §8 输出复检表）；`--snapshot` 写入同格式快照；`--compare <file>` 指定其他快照。

### 规则 ID 与判级

| 规则 ID | 检查 | 判级 |
|---|---|---|
| `LAY-DEP-01` | 直接内部依赖 ∈ R0 §3.1 允许列（13 active crate 矩阵）；dev 内部边越界记 P1 | P0 |
| `LAY-DEP-02` | 非 optional 第三方 ∈ 授予表（`wb_data: serde/ron/blake3`、`wb_mod: serde/ron`、`wb_app: bevy`）；`wb_data→blake3` 为 M-14 过渡项记 P2 | P0 |
| `LAY-DEP-03` | optional 第三方/引擎泄漏：`bevy` 仅 `wb_app` optional + feature `bevy_view`（默认关）；内核/渲染 crate 任何 feature 不得见 bevy/wgpu/winit/kira | P0（feature 命名记 P1） |
| `LAY-DEP-04` | 循环依赖（DFS）与反向（向上层）依赖 | P0 |
| `LAY-DEP-05` | `wb_script` 保留名不得存在（目录/依赖树） | P0 |
| `LAY-DEP-06` | 传递闭包禁止项（基于默认 feature 的 normal 非 optional 边）：内核/渲染/无头越层与引擎泄漏；`wb_net/wb_narrative → wb_save → wb_world` 为 R0 允许链不报 | P0 |
| `LAY-MEMBER-01/02` | R0 13 active crate 名单：缺 → WARN；多出 → P0 | P1/P0 |
| `LAY-SAFE-01` | `unsafe` 词元（去注释/字符串后全部 src，含测试）必须为 0 | P0 |
| `LAY-HOLLOW-01` | 空壳边：声明内部依赖但非测试库代码未使用 / 仅 `use wb_x as _;` 占位（附 `file:line` 标记与「仅测试使用」提示） | P1 WARN |
| `LAY-UNDECL-01` | 非测试库代码使用 `wb_x::` 但 Cargo.toml 未声明 | P1 WARN |
| `LAY-PUB-01` | `pub use ...::*;` 通配重导出（附 `file:line`） | P1 WARN |
| `LAY-TYPE-01` | 跨 crate 同名 `pub struct/enum/trait/type`（watchlist 内记 P1，其余 P2；附定义处 `crate(file:line)`） | P1/P2 WARN |
| `LAY-IO-01` | 生产代码 `std::fs` 命中：允许 `wb_data/wb_mod/wb_save/wb_headless/wb_app`（`wb_data` 标过渡期 P2）；其他 crate → P1 WARN | P1/P2 WARN |
| `LAY-CLK-01` | 生产代码 `Instant/SystemTime`：允许 `wb_headless/wb_app`；`wb_path` 为已知遥测豁免（待 Clock 注入）；其他 crate → P2 WARN | P2 WARN |
| `LAY-PANIC-01` | 生产代码 `unwrap()/expect(/panic!(/unreachable!(` 计数与样本（每 crate 一条） | P2 WARN |
| `LAY-STUB-01` | 生产代码 `todo!(/unimplemented!(` | P1 WARN |
| `LAY-ALLOW-01` | `#[allow(...)]` 计数（全部/生产） | P2 WARN |
| `LAY-TODO-01` | 注释 `TODO/FIXME/HACK` 计数（含 `TODO(v0.3)` 细分） | P2 WARN |
| `LAY-SIZE-01` | 超大文件 >800 行清单（>1500 行记 P1，否则 P2；测试文件标注 `[test]`，不改变判级） | P1/P2 WARN |

### 输出

- **JSON（`--json` / `--out`）**：`{schema:"arch_layering/v1", generated_at, game_path, game_head, game_branch, game_dirty, rules, summary, findings[], dependencies{matrix,edges,closure,hollow_edges,undeclared,cycles}, metrics{totals,crates,oversized_files,duplicate_types,io_clock}, since, comparison}`。
- **快照（`--snapshot` / 默认基线）**：`{schema:"arch_metrics_baseline/v1", generated_at, game_head, totals, crates, hollow_edges, duplicate_types, oversized_files, dependency_matrix, findings_summary}`。
- **复检表（`--compare` 或默认基线存在时）**：逐 crate `LOC / pub 行 / panic 面 / tests / 空壳边 / unsafe` 基线→当前与 Δ%；总量行；漂移提示（±15% LOC/pub 阈值、新增 unsafe/空壳边/同名类型/依赖边、P0 findings）。
- **人类摘要**：依赖矩阵、P0 违规、WARN 按规则汇总、crate 度量表、超大文件 top、跨 crate 同名类型、IO/墙钟命中、基线对比表。
- 口径说明：LOC 含注释/测试（与 arch-layering-u38 §1.1 一致）；`pub` 行指生产代码（去 `#[cfg(test)]`、去注释/字符串）中行首 `pub ` 的声明/字段行（不含 `pub(crate)`）；`unsafe`/注释类计数基于原始源码；空壳边/同名类型/IO/墙钟/panic 面基于去注释+去字符串+去 `#[cfg(test)]` 的非测试文件代码；测试/非库文件 = `tests/` 目录、`tests.rs`/`bench.rs`、以及 `cargo metadata` 中非 lib 目标（bin/bench/example/test）的源文件（如 `wb_world/src/gen/seedshare_bench.rs`）。

### 复检清单（每轮巡检 / 合并后）

```bash
cd "E:/新worldbox项目调查/参考项目"
node workspace/scripts/check_layering.mjs                       # 人类摘要 + 与基线对比
node workspace/scripts/check_layering.mjs --json --out synthesis/qa/arch-metrics-r1.json
node workspace/scripts/check_layering.mjs --strict              # 门禁：P0/unsafe 非 0 退出
node workspace/scripts/check_layering.mjs --snapshot workspace/state/arch_metrics_baseline.json  # 基线滚动（里程碑/重大合并后）
node workspace/scripts/verify_all.mjs                           # 汇总门禁（含 arch.layering 与 3 项文档检查）
node workspace/scripts/verify_all.mjs --with-cargo              # 追加 game cargo fmt/clippy/test/doc（耗时）
```

1. `P0` 必须为 0（非法依赖/环/反向依赖/unsafe/未授予第三方/保留名）；`--strict` 退出码 0。
2. 空壳边（`hollow_edges`）只减不增，且逐条有 `docs/HOLLOW_EDGES.md` 登记/到期里程碑；`use wb_x as _;` 随真实接入移除。
3. 跨 crate 同名类型 watchlist（`Layer/Cell/Phase/Q12/Command/FirstDivergence/StateHash/HashCadence/...`）随 `arch-p0-types-unify`/`arch-p0-hash-unify` 收口递减。
4. `unsafe=0`；生产 `unwrap/expect/panic/unreachable` 与 `#[allow(` 不高于基线（新增需理由/审校）；`todo!/unimplemented!` 为 0。
5. 超大文件 >1500 行（非测试）不新增；`std::fs` 越界 0（`wb_data` 过渡项随 `ContentSource` 清零）；墙钟越界 0（`wb_path` 遥测随 Clock 注入清零）。
6. 每波/里程碑后 `--snapshot` 刷新基线（记录 `game_head`），漂移 >15% LOC/pub 需在合并说明中解释。
7. `verify_all.mjs --with-cargo` 在合并前/里程碑前实跑：`cargo.fmt/clippy/test/doc` 全 PASS（CI 同款门禁）。
8. 与 `synthesis/qa/arch-layering-u38.md` §7 的巡检项对照：A 依赖（规则 LAY-DEP-*）、B 类型/接口（LAY-TYPE/LAY-HOLLOW/LAY-PUB）、C 质量（LAY-SAFE/PANIC/STUB/TODO/ALLOW）、D 稳定（LAY-IO/CLK）；F 文档（verify_all 的 contracts_refs / ideas_sync / extra_index_counts）。

