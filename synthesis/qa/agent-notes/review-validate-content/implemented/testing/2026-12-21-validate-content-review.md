# Agent Note: wb_headless validate-content 移植分支独立审校（feat/validate-content-port @ 16f8242）

Status: implemented

## Problem

`feat/validate-content-port @ 16f8242` 把旧分支 `feat/i6-headless-validate-content @ f0ad109` 的 `validate-content` 子命令（真实 `wb_data` 加载器 → `wb-validate-content-v1` JSON + 退出码 0/1/2/3 + 8 条 CLI 集成测试）cherry-pick 到 main `785dd4d`，并加了 game 仓 Agent Note。合并前需要回答四件事：① 与当前 main（审校期间从 `e8ee520` 前进到 `01bda43`、`d259265`、`81a9918`、`c36aebb`）是否冲突、合并后测试是否仍绿；② CLI 参数边界（`--dir` 不存在/越界/超大文件）、退出码语义、JSON schema 稳定性、确定性、panic 面、依赖方向（无 `wb_app`、无新第三方依赖）是否成立；③ 测试是否覆盖错误内容包、空目录、坏 RON 等失败路径；④ 分支报告与 Agent Note 的数字是否与 main 现状一致。

## Decision

审校结论为**有条件通过（Conditional Pass）｜修后可合｜7.7/10｜P0=1 / P1=2 / P2=10**，报告落盘 `synthesis/qa/impl-review-validate-content-port.md` 与 `-SUMMARY.md`。核心判定事实如下：

- **零文本冲突、合并后有 2 条测试必挂（P0-1）**：`git merge-tree --write-tree main feat/validate-content-port` exit 0（`d259265` 合并树 `75815bef`，分支侧 4 文件与 `16f8242` 逐字节一致、`content/**` 取 main；审校末 `c36aebb` 合并树 `2ecb60f7` 仍 exit 0，`c36aebb` 未触 `content`/`wb_headless`/`wb_data`）。但 main 的 `cd4809f`（content-registry-addendum，02:26）已把 `buildings.ron` 增到 20、`jobs.ron` 增到 13，`12aab39`（02:33，基于 `785dd4d`）只刷新了 lore 122→136，`crates/wb_headless/tests/validate_content.rs:166/168/219` 仍硬编码 `buildings=12`/`jobs=12`。合并树 `75815be` 实测 `cargo test -p wb_headless --locked --no-fail-fast` → 184 passed / 2 failed / 2 ignored，失败仅 `validate_content_real_pack_json_exit_zero_counts_and_hashes`（`:166` 左 20 右 12）与 `validate_content_real_pack_human_summary_and_quiet`（`:219`）；CLI 在 main 内容快照上 exit 0、errors 0、warnings 44、buildings 20、jobs 13。
- **分支树全绿（实测）**：`cargo test -p wb_headless --locked` 184 passed / 0 failed / 2 ignored；`validate-content --dir content --json` exit 0、stderr 空、`schema=wb-validate-content-v1`、`errors=0`、`warnings=44`、`content_hash==data_hash=38d81577…`；`fmt --check`、`clippy -p wb_headless --all-targets -D warnings`、`check_deps_gate.sh`、`verify.mjs --only validate-content` 与 `--only deps` 均 PASS；`check_layering --no-baseline` `P0=0 / warn=65 / hollow=3`（main `01bda43` 为 0/66/4，`wb_headless→wb_data` 空壳消除）。
- **实现质量通过**：退出码 0/1/2/3 语义清晰且错误优先于 `--strict-warnings`，JSON `status`/`exit_code` 与进程码一致；JSON 顶层 16 键顺序固定、`by_code`/`lore_domains` 用 `BTreeMap`、`items` 上限 200 且 `count`/`truncated` 全量；同输入两次 `--json` 除 `elapsed_ms` 行外逐字节一致；非 ASCII 路径 JSON 合法；未知参数/位置参数/缺值/`--content C9`/`--out ../x`/不存在目录均 exit 1 且 stdout 空；9 MiB 文件与非 UTF-8 → `E-IO` exit 2；`validate_content.rs` 非测试段零 `unwrap/expect/panic`、`#![forbid(unsafe_code)]`；无 `wb_app` 依赖、无新第三方依赖、`Cargo.lock` 未改。
- **P1-1（合并前必改，与 P0-1 同源）**：`docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md:5,164,166-171,183` 与 game 仓 Agent Note `:18`/`:34` 的 buildings/jobs/bytes/三哈希仍是 `785dd4d` 旧值（main `d259265` 实测 buildings 20、jobs 13、bytes 738654、`source_hash=7eef9393…`、`data_hash=d11723f7…`、`rule_hash=2a49a7d1…`）；同报告 `:212`「72 lib 单测」、`:260`「基于 `a074593`」、§9「verify.mjs 的 `headlessArgs` 未带 `--bin`」均过期（`scripts/verify.mjs:837,873-875` 已带 `--bin wb_headless`）。
- **P1-2（追踪，不阻塞）**：扩展域（`buildings/tech/jobs/weather/hazards/lineage/lore`）损坏 RON 静默 exit 0（`scan_extensions` 容错计数失败记 0，实测三文件损坏仅 2 条 `W-UNKNOWN-FILE`、`errors=0`），T6 门禁覆盖面窄于名称；报告 §10 只披露「仅计数展示」未说明语法损坏也 exit 0，CI 的 `validate-content` 阶段却已由 SKIP 转 PASS。
- **P2 要点**：人读模式截断文案错（`validate_content.rs:882-889`，210 条错误打 210 行后又写「... 10 more error(s)」，JSON 为 `items=200 truncated=true`）；`--dir` 未走 `validate_safe_path`（`--out` 拒 `..` 而 `--dir ..` 接受，只读无安全问题）；`--json=` 空值静默等价 `--json`；`adapt_layout` 在真实路径为空操作（`wb_data::load::read_dir` 已原生归桶）；`scan_extensions` 二次读盘并吞 I/O 错误且无单测；测试缺空目录/扩展域坏 RON/>8 MiB/非 UTF-8/`--out` 写失败/>200 截断/`--content C1/C2`；`strip_ron_comments` 不认字符字面量与 raw string、`count_list_items` 前缀切片最坏 O(n²)；退出码 3 与 `longrun` 复用（文档已写明）；`--content c9` 报错文案用大写后值；分支工作树 4 个 CRLF 历史文档显示 modified（既有，非本分支改动）。

合并前必改项两条：① `tests/validate_content.rs:166,168,219,4` → `buildings=20`、`jobs=13`（`tech=12` 不变）；② 报告与 Agent Note 数字刷新到 main `d259265` 实测并删「verify.mjs 无 `--bin`」说法，顺手修 P2-1/P2-3；合并后复跑 `cargo test -p wb_headless --locked`（期望 186 passed / 0 failed / 2 ignored）与 CLI。

## Alternatives considered

### 把 P0-1 降为 P2（视作「main 内容漂移、非本分支缺陷」）

论据：`tests/validate_content.rs` 的计数断言本就对 `content/` 敏感，PORT 报告 §4 也预先声明「若后续 main 再改 `content/` 硬编码计数可能需刷新」，且 `cd4809f` 在本分支 commit 前 7 分钟才合入 main，分支作者未必可见。但合并动作发生在 `d259265` 之上，合入即红（已实测 2 条失败），而修复只是 4 处数字；按「合并后 `wb_headless` 测试必须全绿」的门禁口径记 P0 并列为合并前必改，比合并后另开修复分支更省成本，故不降级。

### 把 P1-2（扩展域损坏 RON 静默 exit 0）升级为 P0/P1 必改

论据：子命令定位是 T6 内容门（`docs/TESTING.md` T6），而 `buildings.ron`/`weather.ron`/`lore/*.ron` 损坏时门禁给 exit 0，可能让坏内容溜过 CI；CI 的 `validate-content` 阶段确实已由 SKIP 转 PASS。但 ① 这些扩展域在 `wb_data` 侧本无 Rust schema，作者侧 `content/tools/check_content.mjs` 才是语义校验权威；② 支线与 main 的真实 `content/` 上 errors=0、warnings 口径与 `wb_data` 测试一致，C0 包不会误放行；③ 补语法告警需要为 7 类包装文件定义最小解析口径，超出本次移植范围。故记 P1 追踪并要求在报告/`TESTING.md` 写明门禁边界，不卡合并。

### 只静态阅读，不建 worktree 跑测试与合并树实测

论据：改动只有 1 个模块 + CLI 接线，`git merge-tree` 已证零文本冲突，静态可确认退出码/JSON/panic 面。但静态无法证明 184 测试真绿、JSON 除 `elapsed_ms` 外逐字节一致、以及合并树 `75815be` 上 2 条失败的具体行号（`:166` 20 vs 12、`:219` 文本断言）；编译 + 测试约 2 分钟且磁盘余量充足，故实际建 detached worktree 跑分支树与合并树两轮，并保留探针实测（空目录、9 MiB、非 UTF-8、210 条截断、扩展域损坏、`--strict-warnings`、`--dir ..`、`--out <目录>`、中文路径）。

### 先合并到 main 再在合并结果上审校

论据：能省一次 `git restore --source=<merge-tree>` 模拟。但审校职责是给出「可合/不可合」判定而非改变 main；把 merge-tree 树写入临时工作树等价于在合并结果上编译测试，且不触 main，故不采用先合后审。

## Consequences

- **收益**：给主进程一份可直接执行的合并清单——文本零冲突、分支树 184 测试与 CLI 全绿、各门禁实测通过，同时把「合入即红的 2 条测试」钉到 `tests/validate_content.rs:166/168/219` 与 main 实测值；P1-2 把 T6 门禁的真实边界（扩展域只计数不校验语法）写明，避免 CI `validate-content` 转 PASS 后被误当作内容全量校验已完成；顺带记录 `main@01bda43` 上 `session_codec_roundtrip` 2 条红灯由 main `3932014` 修复，避免错记到本分支。
- **代价与已知上限**：未复跑全 workspace 测试与 `cargo clippy --workspace`（只跑 `wb_headless` 包）；未在 main 合并树（`git merge`）上运行 `verify_v0.mjs` 或其它包测试（main 漂移未触及 `wb_headless/src` 与 `wb_data/src`，风险低）；扩展域计数器的 O(n²) 与 raw string 局限只在当前 `content/` 无触发，未做变异/fuzz 测试；P2-1/P2-3 属建议顺手修，未强制阻塞。
- **触发重访的信号**：若后续 main 再改 `content/`（新增建筑/职业/物种/规则/警告或 lore 域），`tests/validate_content.rs` 的计数断言与报告 §4/§6 数字会再次过期，应把计数断言改为读取 `content/manifest.ron` 或拆分「结构与哈希」/「当前计数」两类测试；若 `wb_data` 为扩展域补齐 Rust schema，应删除 `scan_extensions` 文本计数并同步收窄 P1-2；若 `verify.mjs` 启用 `--strict-warnings`，需先清零或豁免 44 条已有警告。

## Verification

- 合并干跑：`git merge-tree --write-tree main feat/validate-content-port` → exit 0，`d259265` 树 `75815befb087fdb5b8f4ac209e5f32282a870279`（main + 分支），审校末 `c36aebb` 树 `2ecb60f72f59c0561b981e2ad7b4ec0794eff9e6`。
- 分支树（临时 detached worktree `game-worktrees/review-vc @ 16f8242`，`CARGO_TARGET_DIR=E:\rust\target-review-vc`，`--locked`）：`cargo test -p wb_headless --locked` → 184 passed / 0 failed / 2 ignored；`cargo run -q -p wb_headless --locked -- validate-content --dir content --json` → exit 0、errors 0、warnings 44、`content_hash==data_hash=38d81577…`；`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_headless --all-targets --locked -- -D warnings` exit 0；`bash scripts/check_deps_gate.sh` exit 0；`node scripts/verify.mjs --only validate-content --json` PASS；`check_layering.mjs --no-baseline` `P0=0 / warn=65 / hollow=3`；Agent Note tree/format/archived 全 ok。
- 合并树（`git restore --source=75815be --staged --worktree .` 后）：`cargo test -p wb_headless --locked --no-fail-fast` → 184 passed / 2 failed / 2 ignored，失败为 `tests/validate_content.rs:166`（left 20 / right 12）与 `:219`；main `d259265` 内容快照上 CLI exit 0、buildings 20、jobs 13、bytes 738654、`source_hash=7eef9393…`、`data_hash=d11723f7…`、`rule_hash=2a49a7d1…`。
- 探针：空目录 exit 2（`E-REQUIRED`+`W-SCHEMA-VERSION-MISSING`）；9 MiB 与非 UTF-8 文件 exit 2 `E-IO`；210 条坏 RON exit 2 `count=210 items=200 truncated=true`、人读 210 行 +「... 10 more」；扩展域三文件损坏 exit 0；`--strict-warnings` 真实内容 exit 3 `warnings_strict`；`--dir ..` exit 2；`--out <目录>` exit 1；`--json=` exit 0；中文路径 `--out` JSON 合法；同输入两次 `--json` 除 `elapsed_ms` 行外逐字节一致。
- 证据与清理：临时 worktree 已 `git worktree remove --force`，`E:\rust\target-review-vc` 与 `tmp/review-vc` 已删；分支/主工作树未改，未 commit、未 push；报告 `synthesis/qa/impl-review-validate-content-port.md` 与 `-SUMMARY.md`。
