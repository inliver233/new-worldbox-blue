# 实现审校报告：`fix-toolchain`（commit `1b555aa`，分支 `fix/toolchain-docs`）

> 审校对象：`E:/新worldbox项目调查/game-worktrees/fix-toolchain`（`fix/toolchain-docs` = `1b555aa`，父提交 = `main` `9d94a75`；`git diff --stat 9d94a75..1b555aa` = 6 文件 +415/−69）。
> 审校方式：只读审查完整 diff、worktree 内 `Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`.github/workflows/ci.yml`/`docs/{DEV_STANDARDS,TESTING,TOOLCHAIN_COMPLIANCE_REPORT}.md`/`README.md`/`crates/*/Cargo.toml`/`crates/*/src/lib.rs`；对照 `参考项目/synthesis/blueprint/TOOLCHAIN_DECISIONS.md` v1.0（D-01…D-18、Q-TC-01…18）、`CONTRACTS-R0.md` v0.3.1 §3.1（CRATE-01..14/15、BEVY-01、ENV-01）。未修改 game 代码，未做 git 写操作，未访问 `repos/`。
> 复核环境：`rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0c 2026-11-05)` / `rustfmt 1.11.0-stable` / `clippy 0.1.100`；`CARGO_TARGET_DIR=E:\rust\target-review-fixtc`（未写 C 盘）。

---

## 0. 总体结论

**结论：通过（Pass），可快进合并。** `1b555aa` 仅改文档/CI/配置 6 个文件（无业务代码、无依赖、`Cargo.lock` 未动）；D-01…D-18 处置与 `TOOLCHAIN_DECISIONS.md` v1.0 对应，关键口径（Bevy 0.20.1 / wgpu 30.0.2 仅经 Bevy 重导出、toolchain 1.100.1、`--locked`、依赖门禁 normal/dev 白名单、unsafe 仅约束 workspace crate、许可证 TBD、按 crate 授予表）均正确落盘且诚实标注未落地项。实测门禁全绿，报告数字（220 tests）与实测一致。

**问题计数：P0 × 0，P1 × 0，P2 × 6**（均为文档口径/后续项，不阻断合并；详见 §5）。

| 检查项 | 结论 | 简评 |
|---|---|---|
| 1. 差异闭合（D-01…D-18） | **PASS**（附 P2） | 12 项闭合 + 4 项部分 + 2 项待定与报告声明一致；逐条核实见 §2。 |
| 2. 未越界 | **PASS** | 仅 `README.md`、`Cargo.toml`、`docs/DEV_STANDARDS.md`、`docs/TESTING.md`、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`、`.github/workflows/ci.yml`；无 `crates/**`、无 `Cargo.lock`、无新依赖。 |
| 3. 事实性 | **PASS**（附 P2） | crate 13+1、版本号、命令、CI job 自洽；未落地工具均标“尚未引入 / 注释 TODO / `[待验证]`”。 |
| 4. 门禁 | **PASS** | fmt/clippy/test 220/release check/deps 门禁脚本/unsafe 扫描/YAML 解析全过。 |
| 5. 可合并性 | **PASS** | `main` 即父提交，快进无冲突；建议尽早合并。 |

---

## 1. 复核门禁与实测

| 检查 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check` | **PASS**（exit 0） |
| 静态检查 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **PASS**（exit 0，0 warning） |
| 测试 | `cargo test --workspace --locked` | **PASS**：**220 passed / 0 failed / 0 ignored**（`wb_core` 120 单测 + `wb_api` 12 单测 + `wb_api::size_report` 1 + `wb_core` 集成/属性 14（hash 4/math 3/q12 2/slotmap 5）+ `wb_world` 51 单测 + 属性 5 + `terrain_contract` 10 + doctest 6（wb_core）+ doctest 1（wb_world）= 220） |
| Release profile 校验 | `cargo check --workspace --release --locked --offline` | **PASS**（exit 0；`[profile.release.package.*]` 生效） |
| doctest 独立命令 | `cargo test --workspace --doc --locked --no-fail-fast` | **PASS**（exit 0；`nextest-optional` job 第 2 步参数合法） |
| CI YAML 语法 | `python -c "yaml.safe_load(...)"` | **PASS**；jobs = `fmt`、`clippy`、`test`、`nextest-optional`、`deps`；触发 `push[main]` + `pull_request` |
| `deps` job 脚本（原文提取执行） | 从 `ci.yml:122-226` 提取并 `bash` 运行 | **PASS**：`依赖门禁通过：13 active + wb_script 保留未创建；normal 第三方白名单=[]、dev 第三方白名单=[] ...`（exit 0） |
| unsafe 文本扫描（原文提取执行） | 从 `ci.yml:230-243` 提取并 `bash` 运行 | **PASS**：`unsafe 文本扫描通过。`（exit 0；全仓 `crates/*/{src,benches,tests}` 独立 grep 亦 0 命中） |
| 工具链一致性 | `rust-toolchain.toml` vs `rustc --version` vs CI env | **PASS**：三处均为 `1.100.1`；`channel = "1.100.1"` + `components = ["rustfmt","clippy"]`；`@stable` 已绝迹 |
| 锁文件 | `git ls-files Cargo.lock`；内容 | **PASS**：已入库；仍仅 13 个 workspace 包；diff 未改 |

> 说明：报告 §4（`docs/TOOLCHAIN_COMPLIANCE_REPORT.md:61-77`）声称的 220 tests、release check、deps/unsafe 脚本、YAML jobs 均已独立复现一致；未复跑 `cargo bench -p wb_core`（报告已声明为“本机开发数字，非验收基线”，不构成门禁结论）。

---

## 2. 检查项 1：差异闭合（D-01…D-18 逐条核对）

> 权威：`TOOLCHAIN_DECISIONS.md` §4.1（D-01…D-18）、§2.2–2.3、§3.1、§4.3；`CONTRACTS-R0.md` v0.3.1 §3.1。

| 编号 | 权威要求（摘要） | diff / worktree 落点 | 审校 |
|---|---|---|---|
| **D-01** | toolchain 钉 1.100.1；DEV 改为“已固定 1.100.1” | `rust-toolchain.toml:1-3` 已为 `1.100.1`（main 9d94a75 已含 fix-i0 合并，本 commit 未改，准确）；`DEV_STANDARDS.md:28`；`README.md:86` | **PASS（已一致）**，报告 `TOOLCHAIN_COMPLIANCE_REPORT.md:24,108` 说明如实 |
| **D-02** | 13 active + 1 保留名；DEV 依赖图补 `wb_mod`/`wb_net`/`wb_narrative` | `Cargo.toml:4-19`（13 成员 + wb_script 注释）；`DEV_STANDARDS.md:37`（13 active）、`:42-57`（实际声明边与可选边） | **PASS**；逐边核对 13 crate 的 `Cargo.toml` 与 `Cargo.lock` 完全一致 |
| **D-03** | CI `@master`+1.100.1、`--locked`、deps job；再增 nextest/cache/deny/audit/machete/upload-artifact/.gitattributes | `ci.yml:10,21-30,44-49,60-65,88-109,111-243`；env `:11-14`；注释 TODO `:66-82,245-293`；`.gitattributes` **未创建** | **PARTIAL（如实声明）**：cache/env/nextest-optional/注释 TODO 已落；`deny.toml`+`ci-gates` 归 Q-TC-18、`.gitattributes` 未落（见 P2-1） |
| **D-04** | §2.3 补全精确版本（serde_ignored/serde_path_to_error/fixedbitset/crossbeam-channel/libm/spade/tracing-chrome/memory-stats/thiserror/dev 白名单）；明确“当前零第三方，按授予表引入” | `DEV_STANDARDS.md:66-75`（精确版本）、`:77`（当前零第三方/引入四步）、`:81-102`（新增 §2.4 授予表 13 行 + wb_script 行） | **PASS**；核对全部版本号与 `TOOLCHAIN_DECISIONS.md` §0.1/§1/§2.2/§4.3 一致；§2.4 逐行对照 §4.3 无缺项、无擅增 |
| **D-05** | 去掉“`parking_lot` 以外需评审”默认放行；改为 arc-swap/crossbeam-channel 已审计 + 其他须评审 | `DEV_STANDARDS.md:78`（禁用行明列 `parking_lot` 等未审计同步原语；已审计仅 `arc-swap 1.9.5`/`crossbeam-channel 0.5.17` + 经授予 `rayon`） | **PASS** |
| **D-06** | serde_json 用途补 JSON 侧文件校验 + `wb_narrative` 响应解析，仍不用于存档 | `DEV_STANDARDS.md:71`；授予表 `:89,96,99`；`TESTING.md` 无冲突 | **PASS** |
| **D-07** | 许可白名单补 BSL-1.0(条件)/CC0-1.0/NCSA/LLVM-exception/Unlicense；ban CDDL-1.0/AGPL-3.0/CC-BY-NC；`deny.toml` 同步 | `DEV_STANDARDS.md:69`（白名单/条件/禁例与 §3.1 逐项一致）、`:365`（§12.1 同步）；`deny.toml` 未落盘（声明归 Q-TC-18） | **PASS（文档侧）**；分类口径见 P2-3 |
| **D-08** | 澄清 `forbid(unsafe_code)` 仅 workspace crate；第三方内部 unsafe 不属本项目；补 workspace lints 继承 | `DEV_STANDARDS.md:117-119`；`ci.yml:228-243`（注释 + 仅扫 `crates/*`）；实查 13 个 `Cargo.toml` 均含 `[lints] workspace = true`、13 个 `lib.rs` 均含 `#![forbid(unsafe_code)]` | **PASS** |
| **D-09** | 许可证 TBD，主进程确认后落盘 LICENSE | `Cargo.toml:28-29`、`DEV_STANDARDS.md:364`、`README.md:90`、报告 `:32,54,85` 四处一致保持 TBD；无 `LICENSE*` 文件 | **待定（如实）** |
| **D-10** | `[profile.release]` 为核心 crate 设 `overflow-checks=true`，跑基准验证影响 | `Cargo.toml:46-71`（`panic="unwind"` + 7 个内核 crate `overflow-checks=true`：core/api/data/path/world/sim/save；视图/工具层不设并给理由）；`DEV_STANDARDS.md:30`；报告 `:71` 附 bench 影响数字 | **PASS**；7 个“核心/内核 crate”范围与 DEV §1.2 定义一致（R0 ENV-01 未逐名枚举，属合理具体化） |
| **D-11** | 写明 `ron =0.12.3`/`serde =1.0.230`；RON 扩展配置纪律；原型 0.8.1 升级重录 | `DEV_STANDARDS.md:76`（含 `ron::Options` 显式配置 `[待验证]`、避免 flatten/untagged、0.8.1 遗留）、`:133` | **PASS**；`wb_data/Cargo.toml` 确无 ron（未越界改代码） |
| **D-12** | 补 serde_ignored 与 deny_unknown_fields 二选一不混用；serde_path_to_error 组合错误路径 | `DEV_STANDARDS.md:133`（§3.1 序列化行）、`:242`（§6） | **PASS** |
| **D-13** | 保留 `noise =0.9.0`；补“仅 wb_world 生成期；升级 bump gen_version 并重录金样” | `DEV_STANDARDS.md:79`、`:91`（授予表 wb_world 行）、`:73` | **PASS** |
| **D-14** | TESTING 把 `iai-callgrind 0.16.2` 改 `gungraun 0.20.1`（Linux/Valgrind 夜间可选）；同步参考项目 DEMO_VALIDATION_PLAN | `TESTING.md:33`（T7）、`:229`（§6.3）、`:248`（§7）；`ci.yml:276-292` 注释块；`DEV_STANDARDS.md:75,78`；旧 `iai-callgrind` 仅以“已 EOL 替代对象/禁用”出现 | **PARTIAL（如实）**：本仓已改；`DEMO_VALIDATION_PLAN.md` 在只读参考项目内，报告 `:37,92` 声明归主进程 |
| **D-15** | nextest 升 CI/本地首选（cargo test 兜底；harness=false 独立 step 或 libtest-mimic）；`INSTA_UPDATE=no` + `cargo insta test --unreferenced=reject` | `TESTING.md:28,39-41,104-105,187-188`；`ci.yml:12,66-68,84-109`（`nextest-optional` 非阻断，含 doctest 独立 step） | **PARTIAL（如实）**：文档已升级；CI 以非阻断 job 先行验证、未安装则不写“已启用”，报告 `:38` 说明余项 |
| **D-16** | proptest dev-only 授予并接入 T1；`proptest-regressions/` 入仓 | `TESTING.md:27,104`（标 dev-only 授予、尚未引入、当前 I1 确定性伪随机循环 O-20）；`DEV_STANDARDS.md:75,87-99`；`ci.yml:13`（`PROPTEST_CASES=64`） | **PARTIAL（如实）**：授予已落文档，依赖/接入待 I2，未写入“已引入” |
| **D-17** | deps job 改为 `cargo tree -e normal` 白名单 + dev 白名单，不再要求 lock 仅 13 包 | `ci.yml:128-163`（`normal_third_party=""`/`dev_third_party=""`、`-e normal` vs `-e all`、dev 包出现在 normal 闭包即 FAIL）、`:173-220`（直接依赖/禁止边保留）、`:166-171`（wb_script 保留名）；`DEV_STANDARDS.md:77`；`TESTING.md:240` | **PASS**；本地执行通过；对照 R0 §3.1 逐 crate 允许列与禁止列一致 |
| **D-18** | `smallvec`（wb_api）/`blake3`（wb_core）评审或记录改用 Vec 裁决 | 未改代码；`DEV_STANDARDS.md:73,88`（O-11 Vec 现状、O-16 待评审）、`:87`；报告 `:41,86` | **待定（如实）** |

**小结**：报告 `TOOLCHAIN_COMPLIANCE_REPORT.md:11` 的“闭合 12 / 部分 4 / 待定 2”与逐条核对结果一致（D-07 分类口径见 P2-3）。未发现把“未落地”写成“已启用”的情况：nextest、insta、proptest、criterion/divan/gungraun、bevy、bevy_kira_audio 等均明确标“尚未引入 / 拟引入 / 授予上限 / 注释 TODO / `[待验证]`”。

---

## 3. 检查项 2：未越界

`git diff --name-status 9d94a75..fix/toolchain-docs`：

```text
M .github/workflows/ci.yml
M Cargo.toml
M README.md
M docs/DEV_STANDARDS.md
M docs/TESTING.md
A docs/TOOLCHAIN_COMPLIANCE_REPORT.md
```

- **PASS**：无 `crates/**` 改动、`Cargo.lock` 未改（仍 13 包）、无新增/变更依赖、无 `rust-toolchain.toml`/`rustfmt.toml` 改动、无构建产物入库；`git status --porcelain` 为空（worktree 干净）。
- `Cargo.toml` 改动仅注释（`:20-22`）与 `[profile.release]` / `[profile.release.package.*]`（`:46-71`），属 D-10 允许的配置变更。

---

## 4. 检查项 3 & 4 & 5：事实性、门禁、可合并性

### 4.1 事实性要点

| 项 | 核对结果 | 落点 |
|---|---|---|
| crate 数/名 | 13 active（core/api/data/path/world/mod/render/sim/save/net/narrative/app/headless）+ `wb_script` 保留不创建；`wb_ui` 非独立 crate | `Cargo.toml:4-19`；`DEV_STANDARDS.md:37`；`README.md:6-8,66-82`；与 R0 §3.1 一致 |
| Rust 版本 | 1.100.1；`rust-toolchain.toml`、CI env、DEV、README、报告四处一致；`@stable` 未出现 | 实测 `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| Bevy/wgpu 更正 | Bevy `=0.20.1`（触发条件 `=0.18.1`）；wgpu **30.0.2** 仅经 Bevy 重导出、不直接依赖；`render-demo` wgpu 31.0.1 仅原型口径 | `DEV_STANDARDS.md:74,97`；`README.md:60`；`TOOLCHAIN_COMPLIANCE_REPORT.md:13,52`；无旧版“wgpu 31 随 Bevy”误写 |
| RON | 目标 `=0.12.3`；如实记录 `wb_data` 未引入、原型 0.8.1 遗留 | `DEV_STANDARDS.md:76`；`wb_data/Cargo.toml` 无 ron |
| 许可 | `MIT OR Apache-2.0` 占位 **TBD**；白名单/禁例与 §3.1 一致；`THIRD_PARTY_NOTICES.txt` 发版要求写入 | `Cargo.toml:28`；`DEV_STANDARDS.md:69,364-365`；`README.md:90` |
| 命令诚实性 | `fmt/clippy/test --locked` 当前可执行（实测过）；nextest/insta/proptest/gungraun/cargo-deny/audit/machete/cargo-fuzz 均标“尚未引入/TODO/`[待验证]`”，未声称已启用 | `TESTING.md:27-41,185-199,236-253`；`ci.yml:66-109,245-293`；`README.md:86-90,103-118` |
| 报告数字 | 220 passed 与实测一致（220 项分解见 §1）；release check 实测一致；deps/unsafe 脚本/yaml jobs 实测一致 | `TOOLCHAIN_COMPLIANCE_REPORT.md:14,65-76` |
| CI 自洽 | 4 阻塞 job（fmt/clippy/test/deps）+ 1 非阻断 `nextest-optional`；toolchain 先于 cache；`save-if` 仅 main；`--locked` 全覆盖；deps 脚本在本地执行通过；`nextest-optional` 两步命令参数实测合法（`cargo test --doc --no-fail-fast` exit 0） | `ci.yml` 全文 |

### 4.2 可合并性

- `git merge-base --is-ancestor main fix/toolchain-docs` = 真（`1b555aa^` == `main` == `9d94a75`），**可快进、无冲突**。
- 合并顺序建议：**尽早**快进合并到 `main`（优先于任何后续会触碰 `docs/DEV_STANDARDS.md`、`docs/TESTING.md`、`README.md`、`Cargo.toml`、`.github/workflows/ci.yml` 的 I1/I2 分支，可避免文档冲突；其余在飞分支目前均为业务 crate worktree）。合并后推送并观察首轮 GitHub CI（尤其 `nextest-optional` 与 `deps` job），再删除 `fix-toolchain` worktree；`.gitattributes`、`deny.toml`、`LICENSE*` 由主进程单独提交。

---

## 5. 问题清单（P0/P1/P2）

**P0 × 0，P1 × 0，P2 × 6**（均不阻断合并）：

- **P2-1（D-03 余项）`.gitattributes` 未落盘**。`TOOLCHAIN_DECISIONS.md` §2.3/§D-03 建议的 `* text=auto`、`*.snap/*.ron/*.json` LF、`*.png/*.bin` binary 尚未创建；报告 `TOOLCHAIN_COMPLIANCE_REPORT.md:26,88` 已如实披露并给出理由（避免本分支触发全仓重规范化），建议主进程尽快单独提交。
- **P2-2（门禁口径措辞）`docs/DEV_STANDARDS.md:83`** 写“未在表内的第三方 crate 一律视为未授予（CI `deps` 门禁阻断）”。实际 `ci.yml:135-136,149-163` 的 `normal_third_party`/`dev_third_party` 是**全局**白名单，无法校验“某 crate 用了不在自己行内的已授予包”（例如 `wb_save` 的 `serde` 一旦进入 normal 白名单，`wb_path` 声明 `serde` 不会被 CI 拦）；per-crate 授予表目前靠评审/`§2.3` 四步人工核对。建议把措辞改为“CI 拦截全局白名单外第三方 + 评审核对 §2.4 逐 crate 授予表”，或后续由 `deny.toml`/脚本生成 per-crate 矩阵。
- **P2-3（报告分类口径）`docs/TOOLCHAIN_COMPLIANCE_REPORT.md:11,30`** 把 D-07 记为“已闭合（文档侧）”并计入“闭合 12 项”，而 D-07 原建议含“`deny.toml` 同步”，该余项尚未完成（行内已列余项与 `:87`）。建议改为“部分闭合”或加注“文档侧闭合、`deny.toml` 归 Q-TC-18”，保持图例严格性。
- **P2-4（提交信息规范）** `1b555aa` 主题 `docs/ci: apply ...` 的类型 `docs/ci` 不在 `DEV_STANDARDS.md:288` 的 Conventional Commits 允许 type 集合；且 “pin toolchain” 所指的 `rust-toolchain.toml` 在本提交并未改动（main 已钉 1.100.1）。若可改写提交信息，建议改为 `docs(toolchain): apply TOOLCHAIN_DECISIONS D-01..D-18, CI gate & grant table`。
- **P2-5（注释 TODO 未可执行）** `ci.yml:69-72` 的注释步骤 `cargo test --workspace --locked --features proptest` 中 `proptest` 特性在各 crate 均不存在，取消注释即失败；且该步写 “nightly schedule only” 但 `on:`（`ci.yml:3-6`）无 `schedule` 触发器（`nightly-gungraun` 注释 `:279` 已提示需加 schedule）。当前为注释、不影响 CI，启用时需同时接入 feature 与 `schedule`/`workflow_dispatch`。
- **P2-6（前瞻命令标注）** `docs/TESTING.md:27` T1 入口 `cargo test -p wb_core -p wb_path -p wb_sim --features proptest` 与 `:104` 的 `--features proptest` 当前不可执行（proptest 尚未引入、无该 feature）；虽已标“尚未引入”，建议加 `[引入后]` 前缀避免误用。另（**范围外观察**）`README.md:68` 的 `wb_core` “123 测试：103 单测 + 14 集成 + 6 文档”为 main 上既有旧数，当前实为 140（120 单测 + 14 集成/属性 + 6 文档），非本提交引入也无 diff，建议后续文档任务顺手修正。

> 无 P0/P1，故不向 `synthesis/blueprint/INBOX.md` 追加条目。
