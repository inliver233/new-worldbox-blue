# `wb_headless validate-content` 移植分支独立审校（`feat/validate-content-port @ 16f8242`）

**被审**：`feat/validate-content-port @ 16f8242`（2 commits：`12aab39` 移植 `validate-content` 子命令 + `16f8242` Agent Note；基线 `785dd4d`）。**对照 main**：审校开始 `e8ee520`，审校期间 main 前进到 `01bda43` 与 **`d259265`**（首父 6 个合并）。**依据**：`tmp/recovery/PORT-validate-content.md`、`docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md`、`crates/wb_headless/src/{validate_content.rs,cli.rs,lib.rs}`、`crates/wb_headless/tests/validate_content.rs`、`crates/wb_data/src/load.rs`、`scripts/verify.mjs`、`scripts/verify_v0.mjs`、`docs/HOLLOW_EDGES.md`。

---

## 0. 结论

| 项 | 值 |
|---|---|
| 结论 | **有条件通过（Conditional Pass）｜修后可合**：合入零文本冲突，功能与测试在分支树全绿；但 main 的 `content-registry-addendum`（`cd4809f`）已改内容计数，分支测试硬编码 `buildings=12/jobs=12`，合入 main 后 **2/8 条 `validate_content` 集成测试必挂**（已实测；审校末 main 已到 `c36aebb`，未触 content/wb_headless/wb_data，merge-tree 仍 exit 0），文档数字同样过期——修完 P0-1 / P1-1 后可合 |
| 评分 | **7.7 / 10** |
| P0 / P1 / P2 | **1 / 2 / 10** |
| 可合并性 | `git merge-tree --write-tree main feat/validate-content-port` **exit 0**（零文本冲突，合并树 `75815be`）；语义冲突：`tests/validate_content.rs` 对 main 新 `content/` 的硬编码计数；合并后 `wb_headless` 除该 2 条外全绿（184 passed / 2 failed / 2 ignored） |

---

## 1. 交付核对与合并干跑

- 分支：`git log --oneline main..feat/validate-content-port` → `16f8242 docs(notes): validate-content CLI port Agent Note (D01/U03)`、`12aab39 feat(headless): validate-content subcommand … + tests`。
- `git diff --stat 785dd4d feat/validate-content-port`（8 文件，+1947/−13）：`crates/wb_headless/Cargo.toml`（+2 `default-run = "wb_headless"`）、`src/cli.rs`（+79/−…：`CliCommand::ValidateContent`、`COMMANDS:`/`VALIDATE-CONTENT OPTIONS`/退出码说明/`list` 输出/单测 `cli_parse_validate_content`）、`src/lib.rs`（模块声明 + 导出；删除 `use wb_data as _; // PLACEHOLDER-EDGE(HB-011)`，保留 `wb_path` 占位）、`src/validate_content.rs`（新 1056 行，5 条单测）、`tests/validate_content.rs`（新 511 行，8 条 CLI 集成测试）、`docs/HOLLOW_EDGES.md`（−3/+1，移除第 2 条）、`docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md`（新 262 行）、`docs/agent-notes/implemented/feature/2026-12-21-validate-content-cli.md`（新 35 行）。`Cargo.lock`、`Cargo.toml`（根）、`crates/wb_data/**`、`crates/wb_app/**` 均未改。
- 合并干跑（审校期间 main 从 `e8ee520` 前进到 `01bda43`、`d259265`、`81a9918`、`c36aebb`）：每次 `git merge-tree --write-tree main feat/validate-content-port` 均 **exit 0**（初始树 `6ed010b3…`，`d259265` 树 `75815befb087fdb5b8f4ac209e5f32282a870279`，审校末 `c36aebb` 树 `2ecb60f72f59c0561b981e2ad7b4ec0794eff9e6`；`c36aebb` 仅动 `assets/`、`tools/art`、`.github/workflows/ci.yml`、`scripts/verify_ci_local.sh`、`README.md`、`wb_app`，未触 `content`/`wb_headless`/`wb_data`）。合并树中分支侧文件（`validate_content.rs`/`cli.rs`/`tests/validate_content.rs`/`Cargo.toml`）与 `16f8242` 逐字节一致，`content/**` 取 main 版（`buildings.ron` = `8bf58163…` = main），无冲突需解。
- main 在 `785dd4d` 之后的漂移（`git diff --name-status 785dd4d main`，84 文件）：内容侧 `content-registry-addendum`（`cd4809f`，`buildings.ron` +8 仪式建筑 → **20**、`jobs.ron` +healer → **13**、`registry.ron` tags 83→117 / status 39→94 / items 55→59、`manifest.ron`、lang 9 键、`rules/10_predation.ron`、`28_bat`/`07_locust`/`31_mammoth`）；代码侧 `wb_sim` 的 V0-T5/T6a/T2 集成（`e8ee520`、`01bda43`）、`3932014` 修 16E 解码臂、`d259265` note。未触及 `wb_headless/src/**`、`wb_data/src/**`、`Cargo.lock`；仅 `wb_headless/tests/{powers_world_hash,session_codec_roundtrip}.rs` 有 main 侧改动（与本分支无交集）。
- **关键语义漂移**：`cd4809f` 于 02:26 合入 main，`12aab39` 于 02:33 提交——移植时 main 已是 20/13，但分支仍以 `785dd4d` 为基线，只刷新了 lore 122→136（也漏掉 `buildings`/`jobs`），见 P0-1。
- 另一条与分支无关的 main 既有红灯：`main@01bda43` 上 `session_codec_roundtrip` 2 条失败（`SaveError("E-SAVE-SIM-SYSTEM-UNKNOWN")`，`v0_save.rs` 无 `"fauna"`/`"powers"` 解码臂）；审校期间 main `3932014`（03:32）已修，最终合并树上该组 3/3 通过，**不计入本分支问题**。

## 2. 实测复核

全部在临时 detached worktree `game-worktrees/review-vc`（`CARGO_TARGET_DIR=E:\rust\target-review-vc`，`CARGO_HOME=E:\rust\cargo`，`--locked`）执行：

| 检查 | 结果 |
|---|---|
| `cargo test -p wb_headless --locked`（分支 `16f8242` 原树） | **EXIT 0：184 passed / 0 failed / 2 ignored**（lib 94、cli 33、full_stack 16+2 ignored、longrun 8、patrol_d_r2_cli 1、powers_world_hash 2、session_codec_roundtrip 1、sim_driver 8、v0_scenarios 12、validate_content 8、doctest 1），与报告一致 |
| `cargo run -q -p wb_headless --locked -- validate-content --dir content --json` | **exit 0**，stderr 空；`schema=wb-validate-content-v1`、`schema_version=1`、`status=ok`、`exit_code=0`、`errors.count=0`、`warnings.count=44`（`W-LINT-HP=2`、`W-RULE-CONST=8`、`W-RULE-NO-SUBJECT-TAG=27`、`W-UNKNOWN-FILE=7`，文件为 `buildings/hazards/jobs/manifest/onboarding/tech/weather.ron`）、`pack={1, core_default, 1}`、`files={wb_data_files:127, bytes:728725, patches_applied:0, lore_files:13, extension_files 全 true}`、计数与报告 §6 一致（buildings 12 / jobs 12 / lore 136 / lore_domains 13 域）、`content_hash == data_hash = 38d81577…`、`source_hash = ec3764b0…`、`rule_hash = 77ed7ec2…` |
| 同上，以 `main@d259265` 的 `content/` 快照（`git archive main content`）运行 | **exit 0**、errors 0、warnings 44 同分类；`buildings=20`、`jobs=13`、`bytes=738654`、`wb_data_files=127`、`lore=136`；`source_hash=7eef939339ed928c68a2590e509e9f74363fc7b849ef1e1b918d47a119bb427e`、`data_hash=content_hash=d11723f72eba07e6f26688da5386de803e63a51a3d4b847dc3327c222a1042ec`、`rule_hash=2a49a7d17252e43466acb4107b016d7c09a2d13d31e190b49d9d10f945300f97` |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p wb_headless --all-targets --locked -- -D warnings` | exit 0（0 warning） |
| `bash scripts/check_deps_gate.sh` | exit 0（13 active + wb_script 保留；第三方白名单不变） |
| `node workspace/scripts/check_layering.mjs --path <wt> --json --no-baseline` | `P0=0`、`warn=65`、`hollow_edges=3`（main `01bda43` 为 `P0=0`、`warn=66`、`hollow_edges=4`；`wb_headless→wb_data` 空壳项已消失）；`wb_headless` 无 `LAY-PANIC-01` 告警 |
| `node scripts/verify.mjs --only validate-content --json` | **PASS**（步骤 `validate-content C0 --lint = PASS`；`--help` 探测命中 `validate-content`） |
| `node scripts/verify.mjs --only deps --json` | PASS |
| `cargo run -q -p wb_headless --locked -- --help` / `list` | `COMMANDS:` 含 `validate-content`；`VALIDATE-CONTENT OPTIONS` 与退出码 0/1/2/3 说明存在；`subcommands: …, longrun, soak, validate-content, list, version, help`、`validate_content_schema: wb-validate-content-v1` |
| `cargo build -p wb_headless --bin wb_scenario_check` | exit 0（辅助 bin 仍可编） |
| Agent Note（game 仓）verify | `AGENT_NOTE_ROOT=<wt>/docs/agent-notes`：tree `ok: 1 note(s)`、format `ok: 1 note(s)`、archived `ok: 0 archived` |
| **合并树 `75815be`（main `d259265` + 分支）上 `cargo test -p wb_headless --locked --no-fail-fast`** | **EXIT 101：184 passed / 2 failed / 2 ignored**——仅 `validate_content_real_pack_json_exit_zero_counts_and_hashes`（`:166` 左 20 右 12）与 `validate_content_real_pack_human_summary_and_quiet`（`:219`）失败；其余 10 组（含 `session_codec_roundtrip` 3/3、`cli` 33、`lib` 94）全绿 |

## 3. 静态审阅（CLI 边界 / 退出码 / JSON / 确定性 / panic 面 / 依赖方向）

- **CLI 解析边界**（`validate_content.rs:122-243,909-945`）：
  - 未知参数、位置参数、短选项、缺值（`--dir` 后紧跟 `--xxx` 或末尾）、`--dir=`、`--content C9`、`--out ../x`、`--out .` 全部拒绝 → `parse_args` Err → `run()` 打印 stderr、**exit 1**、stdout 空（集成测试覆盖）。
  - `--dir` 不存在 / 是普通文件 → `is_dir()` 拒绝 → Err → exit 1（覆盖）。
  - 空目录 → exit 2、`errors.count=1`（`E-REQUIRED` 缺 `registry.ron`）+ `W-SCHEMA-VERSION-MISSING=1`，JSON 合法（探针实测，**未有测试**）。
  - 超大文件：`wb_data::load::read_ron_dir` 单文件 >8 MiB → `E-IO` 诊断、exit 2、不读入内存（实测 9 MiB 文件）；非 UTF-8 → `E-IO`、exit 2（实测）；深度 >8 / 文件数 >4096 / 不跟随符号链接在 `wb_data` 侧兜底。
  - 写路径：`--out` 与 `--json=<file>` 都过 `validate_safe_path`（拒 `..`、拒 `.`/根，允许盘符绝对路径）；`--out` 指向目录/不可写 → Err → exit 1（实测）。`--dir` **未**过 `validate_safe_path`（`--dir ..` 被接受并按父目录校验，exit 2；只读故非安全问题，见 P2-2）。
  - `--json=`（空值）被当作普通 `--json` 静默接受（P2-3）；重复 `--dir`/`--out` 后者覆盖前者（与其它子命令一致）；`--content` 大小写不敏感（`c2`→`C2`，报错文案用大写后的值，P2-9）。
- **退出码语义**：`errors>0 → 2`（`EXIT_CONTENT_ERROR`），`--strict-warnings && 0 errors && warnings>0 → 3`（`EXIT_STRICT_WARNINGS`，实测真实 `content/`：exit 3、`status=warnings_strict`、stdout 空（`--quiet`）、stderr 汇总一行）；错误优先于严格警告（同时坏 RON + strict → exit 2，有测试）；参数/IO → 1；无错误 → 0。JSON `exit_code`/`status` 与进程码一致。退出码 3 与 `longrun` 非 gate 共用，已在 `cli.rs` 顶部文档、`USAGE`、`list` 与报告写明（P2-8）。
- **JSON schema 稳定性**：顶层 16 键顺序固定（`schema, schema_version, tool, dir, content_tier, lint, strict_warnings, status, exit_code, elapsed_ms, errors, warnings, counts, hashes, pack, files`）；`warnings.by_code` 与 `counts.lore_domains` 用 `BTreeMap` 排序；`errors/warnings.items` 上限 200 且 `count`/`truncated` 全量（实测 210 错 → `count=210, items=200, truncated=true`）。中文/非 ASCII 路径原样 UTF-8 输出、可被严格 JSON 解析（实测 `--dir E:/新…/content` 与 `--json --out <中文路径>` 均合法）。
- **确定性**：同输入两次 `--json` 跑，除 `elapsed_ms` 一行外**逐字节一致**（实测 raw 对比 true）；`hashes`/`counts`/`warnings`/`pack` 跨次相等有集成测试；`hashes` 来自 `wb_data::Loaded.hashes`（无墙钟）；`elapsed_ms` 仅遥测、不入哈希（`round3` 3 位小数）。
- **panic 面**：`validate_content.rs` 非测试段（1–962 行）**零 `unwrap`/`expect`/`panic!`/`unreachable!`/`todo!`**，`clippy -D warnings` 过；`lib.rs:58` `#![forbid(unsafe_code)]`、`main.rs:3` 同；新增测试与 `cli.rs` 测试里的 `expect/unwrap/panic` 属测试代码。`count_list_items` 的 `clean[..idx]` 起点取自 `char_indices`、`end` 按 `len_utf8` 累加，均为字符边界；`paren`/`bracket`/`brace` 用 i32 计数无溢出风险；扫描受 8 MiB 单文件上限约束（O(n²) 前缀扫描见 P2-7）。
- **依赖方向**：`crates/wb_headless/Cargo.toml` 依赖集不变（`wb_core/api/world/sim/path/data/save`），**无 `wb_app`**、无新第三方依赖、`Cargo.lock` 未改；`wb_headless→wb_data` 由 `use as _` 转为真实模块引用，`check_deps_gate.sh` 与 `verify.mjs deps` 均 PASS，layering `hollow_edges` 4→3。`default-run = "wb_headless"` 不影响辅助 bin 构建。

## 4. 测试充分性

- 覆盖：真实 `content/` 全量计数/警告分类/哈希/pack/files（1 条重型断言）、人读摘要 + `--quiet` + `--json --quiet`、仓库根默认 `--dir content` 与 verify.mjs 形态（`--content C0 --lint`）、`--out`/`--json=<file>` 落盘等价、坏 RON → exit 2（`E-PARSE-CREATURE` + file/field/message/line/rendered）、缺 `registry.ron` → `E-REQUIRED`、缺失/非法目录与 6 组非法参数 → exit 1、`--strict-warnings` → exit 3 及错误优先、两次运行确定性；模块内 5 条单测覆盖去注释器、列表计数器（嵌套/字符串/尾逗号/未闭合/前缀不误中）、参数解析默认与拒绝。
- 缺口（P2-6）：**空目录**（探针 exit 2 + `E-REQUIRED` + `W-SCHEMA-VERSION-MISSING`）、扩展域损坏 RON（见 P1-2）、>8 MiB / 非 UTF-8（探针 `E-IO` exit 2）、`--out` 不可写/指向目录（exit 1）、>200 条截断、`--content C1/C2`、`adapt_layout`/`scan_extensions` 无直接单测（真实加载路径下 `adapt_layout` 实为空操作，见 P2-4）。
- 与 main 内容耦合：除 buildings/jobs 外，测试还硬编码 creatures 101/163/62、rules 104/96/8、biomes 26、powers 52、goods 16、recipes 12、tech 12、weather 13/10、hazards 14、lineage 101、lore 136、warnings 44；`bytes > 500000`、`wb_data_files >= 123` 为宽松断言。报告 §4 已提示后续内容增长需同步，但本次漏了 `cd4809f` 的 20/13（P0-1）。

## 5. 问题清单

### P0（1，合并前必改）

- **P0-1 硬编码 `buildings=12`/`jobs=12` 与 main 新内容冲突，合入后 2/8 集成测试必挂**：`crates/wb_headless/tests/validate_content.rs:166`（`buildings` 期望 12，实际 20）、`:168`（`jobs` 期望 12，实际 13）、`:219`（人读摘要 `buildings=12, tech=12, jobs=12`）、文件头注释 `:4`（`12 建筑 / 12 科技`）。main `cd4809f`（content-registry-addendum）已把 `buildings.ron` 增至 20、`jobs.ron` 增至 13，`content/manifest.ron` 记 `buildings: 20, techs: 12, jobs: 13`。合并树 `75815be`（main `d259265` + 本分支）实测 `cargo test -p wb_headless --test validate_content` → `FAILED. 6 passed; 2 failed`：`:166` `left: 20 right: 12`；`:219` `assertion failed: out.contains("buildings=12, tech=12, jobs=12, weather=13(+10 cells), hazards=14")`。CLI 本身正常（main 内容下 `buildings=20, jobs=13, errors=0, warnings=44, exit 0`）。**修法**：`:166` `12→20`、`:168` `12→13`、`:219` `buildings=20, tech=12, jobs=13`、`:4` 注释同步；其余断言（tech 12、warnings 44 等）在主 main 内容下不变，可保留。同源漏改见 P1-1。

### P1（2）

- **P1-1【合并前必改，与 P0-1 同源】文档数字与声明过期**：
  - `docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md:5` 称重放到 `785dd4d`「其余计数/警告/退出码不变」，`:164`/`:183` 记 `buildings=12, tech=12, jobs=12`，`:166-171` 哈希与 `bytes=728725` 均为 `785dd4d` 旧内容值；对 main `d259265` 内容实际为 buildings 20 / jobs 13 / bytes 738654 / `source_hash=7eef9393…`、`data_hash=content_hash=d11723f7…`、`rule_hash=2a49a7d1…`。
  - `docs/agent-notes/implemented/feature/2026-12-21-validate-content-cli.md:18`「其余计数……不变」、`:34`「`bytes=728725`」同步过期。
  - 同报告其它过期陈述：`:212`「72 lib 单测」（main 基线已 89，分支后 94）、`:260`「本分支基于 main `a074593`」、§9 称「verify.mjs 的 `headlessArgs` 未带 `--bin`」（分支自带 `scripts/verify.mjs:837,873-875` 已带 `--bin wb_headless`，`default-run` 只是锦上添花而非必需）。
  - `tmp/recovery/PORT-validate-content.md` §3 的哈希/bytes 亦基于 `785dd4d`，建议补一段「合入 main 后实测」。
- **P1-2【追踪，不阻塞合并】扩展域损坏 RON 静默 exit 0，T6 门禁覆盖面窄于名称**：`validate_content.rs:481-538` 的 `scan_extensions` 只做容错列表计数，`count_list_items` 失败记 0；探针实测 `buildings.ron` 半截 RON、`lore/deities.ron` 半截、`weather.ron` 内容为 `not even ron {{{{` → `exit 0`、`status=ok`、`errors=0`、`buildings=0/lore=0/weather=0`，只有 2 条 `W-UNKNOWN-FILE`，无任何语法告警。`wb_data` 不加载的 7 个根文件（`buildings/hazards/jobs/manifest/onboarding/tech/weather.ron`）与 `lore/`、`species/_lineage.ron` 因此不在门禁内；报告 §10 披露了「无 Rust schema、仅计数展示」，但未说明「语法损坏也 exit 0」。CI 的 `verify.mjs --only validate-content` 现已自动由 SKIP 转 PASS，建议至少在扩展域文件存在而计数解析失败时给一条 warning（或 `--lint` 下升级），并在报告/`TESTING.md` 写明门禁边界。

### P2（10，要点）

1. **人读模式截断文案错误**（`validate_content.rs:882-889`）：`for d in &errors` 打印全部错误（不 `take(MAX_DIAG_ITEMS)`），随后又追加 `... {error_count - MAX_DIAG_ITEMS} more error(s) (see --json for full count)`；实测 210 条错误 → 210 行明细 + 「... 10 more error(s)」，与 JSON `items=200, truncated=true` 口径不一致。要么人读也只打 200 条，要么去掉误导行。
2. **`--dir` 未走 `validate_safe_path`**（`validate_content.rs:196-202` vs `:207-223`）：`--out`/`--json=<file>` 拒 `..`，`--dir ..` 却接受（只读，按父目录校验，exit 2）。若有意允许任意读目录，应在 `--help`/报告写明；否则统一安全路径校验。
3. **`--json=` 空值静默等价 `--json`**（`validate_content.rs:213-223`）：`if let Some(v) = inline && !v.is_empty()` 跳过空值，不报错；与 `--out=`/`--dir=` 空值报错不一致。
4. **`adapt_layout` 在真实路径下是空操作**（`validate_content.rs:249-261`）：`wb_data::load::read_dir`（`load.rs:704-716`）已原生把根级 `biomes/powers/goods/recipes.ron` 归入对应桶，不进 `other`；`adapt_layout` 只对合成 `SourceSet` 生效，文档却称加载前必需映射（重复逻辑，可删或改为注释说明）。
5. **`scan_extensions` 二次读盘并吞错**（`validate_content.rs:513-536`）：`lore/`、`species/` 用 `read_ron_dir` 重读，忽略 `src` 已读文本，`if let Ok(files)` 静默吞 I/O 错误 → 计数 0 无诊断；且无单测（无 `adapt_layout`/`scan_extensions` 直接测试）。
6. **测试缺口**：空目录、扩展域坏 RON、>8 MiB、非 UTF-8、`--out` 写入失败、>200 条截断、`--content C1/C2` 均无自动化测试（本次以探针手工验证行为合理）。
7. **文本扫描器局限**（`validate_content.rs:277-478`）：`strip_ron_comments` 不识别 RON 字符字面量（如 `'/'`）与原始字符串 `r"…"`；`count_list_items` 对每个标识符做 `clean[..idx].chars().next_back()` 前缀切片，最坏 O(n²)（受 8 MiB 上限约束）。当前 `content/` 无反斜杠/raw string，属潜在风险。
8. **退出码 3 语义复用**：`longrun` 非 gate 与 `validate-content --strict-warnings` 共用 3；`cli.rs`/`list`/报告均已写明，JSON `status`（`warnings_strict`）可区分，脚本判定需看 `status`。
9. **`--content` 报错文案**（`validate_content.rs:153-162`）：`parse_content_tier` 先 `to_ascii_uppercase` 再报 `other`，`--content c9` 报 `invalid value C9` 而非用户原输入；纯文案问题。
10. **分支工作树残留**：`game-worktrees/validate-content-port` 有 4 个与本分支无关的 CRLF 历史文档显示 modified（`docs/{CONTENT_LAB_FIX_REPORT,I1_WBAPI_REPORT,I5_ATLAS_REPORT,V0_05_SESSION_BOOTSTRAP_REPORT}.md`），与 PORT 报告一致，非本次改动；合并不影响。

## 6. 合并前必改项与建议步骤

1. **修 P0-1**：`crates/wb_headless/tests/validate_content.rs:166,168,219,4` → buildings 20、jobs 13（`tech` 12 不变）。
2. **修 P1-1**：`docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md` §6/§8/§9/§10 与 game 仓 Agent Note `:18`/`:34` 刷新到 main `d259265` 内容实测（buildings 20、jobs 13、bytes 738654、三哈希 `7eef9393…`/`d11723f7…`/`2a49a7d1…`、lib 94 单测、删「verify.mjs 无 `--bin`」说法）；PORT 报告加合并后实测附注；顺手改 P2-1（人读截断文案）与 P2-3（`--json=` 空值报错）。
3. **合并后复跑**（建议在合并树上）：`cargo test -p wb_headless --locked`（期望 186 passed / 0 failed / 2 ignored）、`cargo run -p wb_headless --locked -- validate-content --dir content --json`（期望 exit 0、errors 0、warnings 44、buildings 20、jobs 13）、`cargo fmt --all -- --check`、`cargo clippy -p wb_headless --all-targets --locked -- -D warnings`、`node scripts/verify.mjs --only validate-content --json`。
4. **非阻塞后续（合并后 backlog）**：P1-2（扩展域损坏 RON 至少给 warning 或写明边界）、P2-4/5/6/7 的清理与补测。

## 7. 验证记录（可复现）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' \
  CARGO_TARGET_DIR='E:\rust\target-review-vc'
git -C game worktree add --detach ../game-worktrees/review-vc 16f8242
cd game-worktrees/review-vc
cargo test -p wb_headless --locked                                   # 184 passed / 0 failed / 2 ignored
cargo run -q -p wb_headless --locked -- validate-content --dir content --json   # exit 0, errors 0, warnings 44
cargo fmt --all -- --check                                           # exit 0
cargo clippy -p wb_headless --all-targets --locked -- -D warnings    # exit 0
bash scripts/check_deps_gate.sh                                      # 通过
node scripts/verify.mjs --only validate-content --json --out <tmp>   # PASS
node scripts/verify.mjs --only deps --json --out <tmp>               # PASS
# 模拟合并：把 merge-tree 树写入工作树后复跑
MT=$(git -C ../.. merge-tree --write-tree main feat/validate-content-port | head -1)   # 75815be…
git restore --source=$MT --staged --worktree .
cargo test -p wb_headless --locked --no-fail-fast                    # EXIT 101：184 passed / 2 failed / 2 ignored（仅 validate_content 2 条）
# 清理
git -C ../.. worktree remove --force ../game-worktrees/review-vc
rm -rf /e/rust/target-review-vc /e/新worldbox项目调查/tmp/review-vc
```

探针（分支二进制，临时目录）：空目录 exit 2 `E-REQUIRED`+`W-SCHEMA-VERSION-MISSING`；9 MiB 文件 exit 2 `E-IO`；非 UTF-8 exit 2 `E-IO`；210 条坏 RON exit 2 `count=210 items=200 truncated=true` 且人读 210 行 +「... 10 more」；扩展域三文件损坏 exit 0 计数 0；`--strict-warnings` 真实内容 exit 3 `warnings_strict`；`--dir ..` exit 2；`--out <目录>` exit 1；`--json=` exit 0；`--out <中文路径>` exit 0 且 JSON 合法；同输入两次 `--json` 除 `elapsed_ms` 行外逐字节一致；真实 `content/` 在分支树与 main `d259265` 内容快照上均 exit 0 / errors 0 / warnings 44（后者 buildings 20、jobs 13、bytes 738654）。

## 8. 证据与清理

- 分支 `16f8242`（树 `12aab39` + note）、main 审校末 `d259265`、合并树 `75815befb087fdb5b8f4ac209e5f32282a870279`。
- 临时 worktree `game-worktrees/review-vc` 已 `git worktree remove --force`，`E:\rust\target-review-vc` 已删，`tmp/review-vc` 已删；主工作树与分支工作树未改（分支工作树 4 个 CRLF 历史文档为既有状态）；未 commit、未 push、未写 C 盘、未访问仓库外 secrets；审校中一次误重定向（`> "/e/新世界"`，bash 报 Is a directory）在 `E:\` 产生的空目录 `E:\新世界项目调查` 与残留文件 `E:\新世界项目调查` 已删除（均为本次审校自建临时物）；`E:\新世界` 为空目录且创建于 2026-12-17，非本次产生，未动；`E:\新世界box项目调查`（03:02 创建、含他进程 cargo 缓存）非本次审校创建，未动。
- 报告：`synthesis/qa/impl-review-validate-content-port.md` 与 `-SUMMARY.md`；Agent Note：`synthesis/qa/agent-notes/review-validate-content/implemented/testing/2026-12-21-validate-content-review.md`（tree/format/archived verify 均 ok）。
