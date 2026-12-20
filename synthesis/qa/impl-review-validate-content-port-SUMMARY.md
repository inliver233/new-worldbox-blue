# `wb_headless validate-content` 移植分支 · 独立审校摘要（任务 `review-validate-content`）

**结论：有条件通过（Conditional Pass）｜修后可合｜评分 7.7/10｜P0×1 / P1×2 / P2×10｜合并前必改：P0-1（测试硬编码 `buildings=12/jobs=12` → 20/13）＋ P1-1（报告/Agent Note 数字刷到 main 实测），改完复跑 wb_headless 测试与 CLI 即可合。** 详版 `synthesis/qa/impl-review-validate-content-port.md`；Agent Note `synthesis/qa/agent-notes/review-validate-content/implemented/testing/2026-12-21-validate-content-review.md`（tree/format/archived verify 均 ok）。

**被审**：`feat/validate-content-port @ 16f8242`（2 commits：`12aab39` 移植子命令 + `16f8242` Agent Note；基线 `785dd4d`）。**对照 main**：审校开始 `e8ee520`，期间前进到 `01bda43`、**`d259265`**、`81a9918`、`c36aebb`（首父 9 个合并）。`git diff --stat 785dd4d..16f8242`：8 文件 +1947/−13（`wb_headless/{Cargo.toml,src/cli.rs,src/lib.rs,src/validate_content.rs,tests/validate_content.rs}`、`docs/{HOLLOW_EDGES.md,I6_HEADLESS_VALIDATE_CONTENT_REPORT.md,agent-notes/…}`）；`Cargo.lock`/根 `Cargo.toml`/`wb_data`/`wb_app` 未改。

**合并干跑**：`git merge-tree --write-tree main feat/validate-content-port` **exit 0**（零文本冲突；最终合并树 `75815bef`，分支侧 4 文件与 `16f8242` 逐字节一致，`content/**` 取 main）。main 漂移未触及 `wb_headless/src/**`、`wb_data/src/**`；但 `cd4809f`（02:26，content-registry-addendum）已把 `buildings.ron` 增到 20、`jobs.ron` 增到 13，而 `12aab39`（02:33，基于 `785dd4d`）只刷新了 lore 122→136 —— 语义冲突源。

**分支树实测（临时 detached worktree `review-vc`，`CARGO_TARGET_DIR=E:\rust\target-review-vc`，已清理）**：`cargo test -p wb_headless --locked` **184 passed / 0 failed / 2 ignored**（与报告一致）；`validate-content --dir content --json` **exit 0**、stderr 空、`schema=wb-validate-content-v1`、`errors=0`、`warnings=44`（`W-LINT-HP=2/W-RULE-CONST=8/W-RULE-NO-SUBJECT-TAG=27/W-UNKNOWN-FILE=7`）、`content_hash==data_hash=38d81577…`、`source_hash=ec3764b0…`、`rule_hash=77ed7ec2…`、`wb_data_files=127`、`bytes=728725`、lore 136；`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_headless --all-targets --locked -- -D warnings` exit 0；`bash scripts/check_deps_gate.sh` 通过；`node scripts/verify.mjs --only validate-content --json` **PASS**、`--only deps` PASS；`check_layering.mjs --no-baseline` `P0=0 / warn=65 / hollow=3`（main `01bda43` 为 0/66/4，`wb_headless→wb_data` 空壳消除）；game 仓 Agent Note tree/format/archived 全 ok。

**合并树实测（`main@d259265` + 分支）**：`cargo test -p wb_headless --locked --no-fail-fast` **184 passed / 2 failed / 2 ignored**，仅 `validate_content_real_pack_json_exit_zero_counts_and_hashes`（`:166` 左 20 右 12）与 `validate_content_real_pack_human_summary_and_quiet`（`:219`）失败；`session_codec_roundtrip` 3/3 通过（`main@01bda43` 曾 2 条因缺 `fauna`/`powers` 16E 解码臂红灯，main `3932014` 已修，非本分支问题）。用 main `d259265` 内容快照跑分支二进制：exit 0、errors 0、warnings 44、`buildings=20`、`jobs=13`、`bytes=738654`、`source_hash=7eef9393…`、`data_hash=content_hash=d11723f7…`、`rule_hash=2a49a7d1…`。

**静态审阅（通过项）**：退出码语义清晰（0 无错、1 参数/IO、2 `errors>0`、3 仅 `--strict-warnings` 且无错有警告；错误优先于 strict；JSON `status`/`exit_code` 与进程码一致）；JSON 顶层 16 键顺序固定、`by_code`/`lore_domains` 用 `BTreeMap`、`items` 上限 200 且 `count/truncated` 全量；同输入两次 `--json` 除 `elapsed_ms` 行外逐字节一致；非 ASCII 路径 JSON 合法；参数边界（未知/位置/短选项/缺值/`--dir=`/`--content C9`/`--out ../x`/`--out .`/不存在目录/普通文件）均 exit 1、stdout 空；9 MiB 文件与非 UTF-8 → `E-IO` exit 2；`validate_content.rs` 非测试段零 `unwrap/expect/panic`，`#![forbid(unsafe_code)]`；无 `wb_app` 依赖、无新第三方依赖。

**P0（1，必改）**
- **P0-1 硬编码 `buildings=12`/`jobs=12` 与 main 新内容冲突**：`crates/wb_headless/tests/validate_content.rs:166`（buildings 12→应 20）、`:168`（jobs 12→应 13）、`:219`（人读摘要 `buildings=12, tech=12, jobs=12`）、`:4` 注释；合入 main 后 2/8 集成测试必挂（已实测）。

**P1（2）**
- **P1-1【必改，与 P0-1 同源】文档数字过期**：`docs/I6_HEADLESS_VALIDATE_CONTENT_REPORT.md:5,164,166-171,183`（buildings/jobs/bytes/三哈希为 `785dd4d` 旧值，`「其余计数不变」`失实）；game 仓 Agent Note `:18`/`:34`（`bytes=728725`）；另 `:212`「72 lib 单测」（现 94）、`:260`「基于 `a074593`」、§9「verify.mjs 的 headlessArgs 未带 `--bin`」失实（`scripts/verify.mjs:837,873-875` 已带 `--bin wb_headless`）；`tmp/recovery/PORT-validate-content.md` §3 同源。
- **P1-2【追踪，不阻塞】扩展域损坏 RON 静默 exit 0**：`validate_content.rs:481-538` `scan_extensions` 容错计数失败记 0；实测 `buildings.ron`/`lore/deities.ron`/`weather.ron` 损坏 → `exit 0`、`errors=0`、计数 0，仅 `W-UNKNOWN-FILE`；7 个根文件 + `lore/` + `_lineage.ron` 不在门禁内（报告 §10 只披露「仅计数展示」未说明语法损坏也 exit 0）。CI 的 `validate-content` 阶段现已由 SKIP 转 PASS，建议至少给 warning 或写明门禁边界。

**P2（10，要点）**：① 人读模式截断文案错（`validate_content.rs:882-889`：打印全部 210 行后又写「... 10 more error(s)」，JSON 是 `items=200 truncated=true`）；② `--dir` 未走 `validate_safe_path`（`--out` 拒 `..`，`--dir ..` 却接受，只读无安全影响）；③ `--json=` 空值静默等价 `--json`（与 `--out=`/`--dir=` 报错不一致）；④ `adapt_layout` 在真实路径为空操作（`wb_data::load::read_dir` `load.rs:704-716` 已原生归桶，重复逻辑）；⑤ `scan_extensions` 二次读盘且 `if let Ok` 吞 I/O 错误、无直接单测；⑥ 测试缺口：空目录、扩展域坏 RON、>8 MiB、非 UTF-8、`--out` 写失败、>200 截断、`--content C1/C2`；⑦ `strip_ron_comments` 不认字符字面量/raw string，`count_list_items` 前缀切片 O(n²)（受 8 MiB 上限约束）；⑧ 退出码 3 与 `longrun` 复用（文档已写明，脚本需看 `status`）；⑨ `--content c9` 报错文案用大写后值；⑩ 分支工作树 4 个 CRLF 历史文档显示 modified（既有，非本分支改动）。

**合并前必改项（3 步）**
1. 修 P0-1：`tests/validate_content.rs:166,168,219,4` → `buildings=20`、`jobs=13`（`tech=12` 不变）。
2. 修 P1-1：报告 §6/§8/§9/§10 与 Agent Note `:18`/`:34` 刷新到 main `d259265` 实测（buildings 20、jobs 13、bytes 738654、`7eef9393…`/`d11723f7…`/`2a49a7d1…`、lib 94、删「verify.mjs 无 `--bin`」）；PORT 报告加附注；顺手改 P2-1、P2-3。
3. 合并后复跑：`cargo test -p wb_headless --locked`（期望 186 passed / 0 failed / 2 ignored）、`cargo run -p wb_headless --locked -- validate-content --dir content --json`（exit 0、errors 0、warnings 44、buildings 20、jobs 13）、fmt/clippy、`node scripts/verify.mjs --only validate-content --json`。

**证据/清理**：详版 `synthesis/qa/impl-review-validate-content-port.md` §0–§8；临时 worktree `game-worktrees/review-vc` 已 remove、`E:\rust\target-review-vc` 与 `tmp/review-vc` 已删；分支/主工作树未改；未 commit、未 push、未写 C 盘。
