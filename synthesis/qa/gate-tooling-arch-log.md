# 门禁工具链实现日志（`gate-tooling-arch`，U39 巡检制度化 / 架构审校 A 线 §门禁建议）

> 任务：`gate-tooling-arch`（对应 `synthesis/qa/arch-layering-u38.md` §5.2/§7、`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md` §1/§6、patrol-b §6.1 / patrol-d §9.2 / patrol-f §6.2 的自动检查建议）。
> 范围：只在 docs 仓写 `workspace/scripts/`、`workspace/scripts/README.md`、`synthesis/qa/`（及 `workspace/state/arch_metrics_baseline.json` 基线）；game 仓仅只读（`cargo metadata --no-deps --offline`、源码读取、`git rev-parse/status`）；未改 game 源码、未改其他章节、未 push。
> 日期：2026-12-17（UTC 14:00–14:25）；docs 仓基线 `701c488`（工作区有其他子进程未提交改动，本任务只 `git add` 自己的文件）。

## 1. 交付物

| 文件 | 行数/大小 | 说明 |
|---|---|---|
| `workspace/scripts/check_layering.mjs`（新建） | 1359 行（~54 KB） | 零第三方依赖（`node:fs/path/url/child_process`）；game 仓架构分层/依赖方向/环/空壳边/unsafe/度量/同名类型/IO/墙钟/超大文件/基线对比；人类摘要 + `--json` + `--out` + `--snapshot` + `--compare` + `--strict` + `--since` + `--path` + `--cargo` |
| `workspace/scripts/verify_all.mjs`（修改） | 1559 行（原 1094 行） | 新增 5 组检查：`arch.layering`、`docs.contracts_refs`、`state.ideas_sync`、`docs.extra_index_counts`、`cargo.{fmt,clippy,test,doc}`（`--with-cargo`）；新增 `--quick`（`--fast` 别名）、`--with-cargo`、`--cargo-timeout`、`--strict-docs`；notes 检查对 npx/tsx 缓存竞态重试一次；原有 28 项保持不变 |
| `workspace/scripts/README.md`（追加） | 163 行（原 63 行） | `check_layering.mjs` 用法/规则 ID/输出/复检清单；`verify_all.mjs` 新选项/新检查项/环境变量/退出码 |
| `workspace/state/arch_metrics_baseline.json`（新建） | ~43 KB | 指标基线（schema `arch_metrics_baseline/v1`，game `main @ 1a8754d18`，2026-12-17T14:23:07Z） |
| `synthesis/qa/arch-metrics-r1.json`（新建） | ~100 KB | 完整检查结果 JSON（schema `arch_layering/v1`，含 findings/dependencies/metrics） |
| `synthesis/qa/VERIFY_ALL_STATUS.md` / `verify_all_status.json` / `verify_all.log`（重生成） | — | 最终完整运行（36 项，gate PASS） |
| `synthesis/qa/gate-tooling-arch-log.md`（本文件） | — | 实现/验证记录 |

未改 `synthesis/ops/ARCH_HEALTH_PATROL.md`：检查时该文件已被其他子进程修改（`git status` 显示 M，+2 行，mtime 22:07，新增 V2 评估/I-09 门控段落），按任务约定跳过并在此记录；建议后续由 patrol owner 在 §2/§6 追加“自动度量/复检”节引用 `check_layering.mjs` 与 `verify_all.mjs --with-cargo`。

## 2. `check_layering.mjs` 实现要点

- 数据源：`cargo metadata --format-version 1 --no-deps --offline`（`cwd`=game 仓；自动定位 `cargo`：`--cargo` > env `CARGO` > PATH > `E:\rust\cargo\bin\cargo.exe`，兜底 `CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`）；`git -C <game> rev-parse HEAD/--abbrev-ref/status --porcelain` 只读。
- 规则表（单一来源 `ARCHITECTURE_LAYERING_GUIDELINES.md` §1 / `CONTRACTS-R0.md` §3.1）：
  - 层：L0 `wb_core`；L1 `wb_api,wb_data`；L2 `wb_world,wb_path,wb_mod,wb_sim`；L3 `wb_save,wb_net,wb_narrative`；L4 `wb_render,wb_app,wb_headless`；13 active crate 名单冻结。
  - 允许内部直接依赖矩阵（同 CI deps job / R0 CRATE-01..14）；第三方授予：`wb_data: serde,ron,blake3`（`blake3` 为 M-14 过渡项记 P2）、`wb_mod: serde,ron`、`wb_app: bevy`（仅 optional + `feature bevy_view` 默认关；feature 命名/默认开启/未被引用均检查）。
  - 传递闭包禁止项（默认 feature 非 optional 边）：引擎 `bevy/wgpu/winit/kira` 仅允许 `wb_app` optional；内核/渲染/无头越层检测。`wb_net/wb_narrative → wb_save → wb_world` 为 R0 允许链（CRATE-10 允许 `wb_save→wb_world`，CRATE-11/12 仅禁 `wb_sim` 内部与 `bevy_*`），不判违规（见 §5 观察 1）。
  - 判级：`LAY-DEP-01/02/03/04/05/06`、`LAY-MEMBER-02`、`LAY-SAFE-01` 为 P0→FAIL；其余（`LAY-HOLLOW-01`、`LAY-UNDECL-01`、`LAY-PUB-01`、`LAY-TYPE-01`、`LAY-IO-01`、`LAY-CLK-01`、`LAY-PANIC-01`、`LAY-STUB-01`、`LAY-ALLOW-01`、`LAY-TODO-01`、`LAY-SIZE-01`）为 WARN（P1/P2）。
- 源码扫描：自写 Rust 词法器 `stripRust`（剥 `//`、嵌套 `/* */`、普通/字节/C 字符串、raw string `r#"…"#`、字符字面量，保留换行与偏移）；`removeCfgTest` 花括号配平移除 `#[cfg(test)]` 标注项；测试/非库文件 = `tests/`、`tests.rs`/`bench.rs`、以及 `cargo metadata` 中非 lib 目标（bin/bench/example/test）源文件（如 `wb_world/src/gen/seedshare_bench.rs` 不计生产代码）。
- 空壳边：对每个 crate 统计非测试库代码中 `wb_x::`/`wb_x` 真实引用（先剔除 `use wb_x as _;` 占位），与声明的内部依赖比对；输出 `hollow_edges[{crate,target,kind: use-as-underscore|declared-unused,markers:[{file,line}],used_in_tests_only}]`；未声明引用 → `LAY-UNDECL-01`。
- 度量：每 crate files/LOC/prod_loc/pub 行（`^\s*pub `，不含 `pub(crate)`）/pub 项分类/unsafe/unwrap/expect/panic!/todo!/unimplemented!/unreachable!/`#[allow(`/TODO/FIXME/HACK（含 `TODO(v0.3)`）/`#[test]`/`#[ignore]`/通配 `pub use *`/`std::fs`/`Instant|SystemTime` 命中（附 `file:line`）/max_file；超大文件 >800 行（>1500 记 hard，标注 `[test]`）；跨 crate 同名 `pub struct/enum/trait/type`（附定义处 `crate(file:line)`，watchlist 记 P1，其余 P2）。
- 退出码：默认 0（仅报告）；`--strict` 且 `P0>0 || unsafe>0` → 1；参数/致命错误（找不到 game 仓、cargo 不可用、metadata 失败）→ 2。`--since <ref>`：`git diff --name-only <ref>...HEAD` + `git status --porcelain` 过滤带 `file` 的 findings（无 file 的全局项保留）。
- 基线：默认读取 `workspace/state/arch_metrics_baseline.json`（存在时自动对比，`--no-baseline` 关闭）；`--snapshot <file>` 写同 schema 快照；`--compare <file>` 指定其他快照。对比输出逐 crate `LOC/pub/panic 面/tests/空壳边/unsafe` 的基线→当前 Δ 与 Δ%；漂移提示：LOC/pub 环比 ±15%（base≥200/50）、新增 unsafe、新增空壳边、新增同名类型、新增依赖边、生产 panic 面增加、P0 findings。

## 3. 实际运行结果（只读）

### 3.1 `check_layering.mjs --json`（game `main @ 1a8754d18`，2026-12-17 22:19 +0800，工作区干净）

```text
Status: WARN  P0=0  WARN=61  crates=13  files=222  LOC=165183  prod_LOC=135359  pub=8887  unsafe=0
hollow=15  undeclared=0  dupTypes=25  oversized(>800)=71  hard(>1500)=29
unwrap=2  expect=18  panic!=2  unreachable!=5  todo!=0  unimplemented!=0  allow=33  TODO=72 (TODO(v0.3)=41)  FIXME=0  HACK=0  tests=1165  ignored=10  glob_reexports=7  fs=15  clock=6
```

- **P0 违规 = 0**：声明依赖全部落在 R0 允许列；无反向/环；无 `wb_script`；无未授予第三方（`wb_data→serde,ron,blake3`、`wb_mod→serde,ron`、`wb_app→bevy` optional+`bevy_view` 默认关）；`unsafe=0`；`--strict` 退出码 0。
- 依赖矩阵（internal / third-party / 空壳）：
  - `wb_core`(L0)→∅；`wb_api`(L1)→wb_core；`wb_data`(L1)→wb_core,wb_api + serde,ron,blake3；`wb_world`(L2)→wb_core；`wb_path`(L2)→wb_core；`wb_mod`(L2)→wb_data + serde,ron；`wb_sim`(L2)→wb_core,wb_api,wb_world,wb_path,wb_data；`wb_save`(L3)→wb_core,wb_api,wb_world,wb_data；`wb_net`(L3)→wb_core,wb_api,wb_save；`wb_narrative`(L3)→wb_core,wb_api,wb_save；`wb_render`(L4)→wb_core,wb_api；`wb_app`(L4)→wb_core,wb_api,wb_render + bevy?；`wb_headless`(L4)→wb_core,wb_api,wb_sim,wb_save,wb_world,wb_path,wb_data。
- WARN 按规则：`LAY-HOLLOW-01`×15、`LAY-TYPE-01`×25、`LAY-PANIC-01`×8、`LAY-PUB-01`×7、`LAY-CLK-01`×2（`wb_path` 已知遥测 2 处 `queue.rs:25`；`wb_world` 非墙钟 crate 0 处——`seedshare_bench.rs` 已按非 lib 目标排除）、`LAY-SIZE-01`×1、`LAY-DEP-02`×1（`wb_data→blake3` M-14 过渡）、`LAY-IO-01`×1（`wb_data` std::fs 8 处，过渡期 P2）、`LAY-ALLOW-01`×1（33 处）、`LAY-TODO-01`×1。
- 空壳边（15 条）：`wb_app→wb_core`(declared-unused)；`wb_headless→{wb_api,wb_data,wb_path,wb_save,wb_sim,wb_world}`(use-as-underscore)；`wb_net→{wb_api,wb_core,wb_save}`(use-as-underscore)；`wb_render→wb_core`、`wb_save→wb_data`、`wb_sim→{wb_data,wb_path,wb_world}`(use-as-underscore)。与 `arch-layering-u38.md §1.3` 的 18 条空壳边相比：`wb_sim`/`wb_save`/`wb_render`/`wb_app` 部分已在合并中真实接入（`wb_mod`/`wb_net` 已合入但 `wb_net` 仍占位；`wb_sim→wb_data/wb_path/wb_world` 仍空壳）。
- 跨 crate 同名类型（25 个，全部在 watchlist）：`Cell[wb_api+wb_path]`、`Cmp[wb_data+wb_sim]`、`Command[wb_api+wb_headless]`、`Condition[wb_data+wb_world]`、`CueKind[wb_api+wb_render]`、`Effect[wb_data+wb_sim]`、`FirstDivergence[wb_headless+wb_save]`、`GenOutput[wb_data+wb_world]`、`Intent[wb_api+wb_sim]`、`Layer[wb_api+wb_path+wb_world]`、`Loaded[wb_data+wb_save]`、`NeedKind[wb_data+wb_sim]`、`PatchList/PatchOp/PatchValue[wb_data+wb_mod]`、`PeriodicBucket[wb_data+wb_sim]`、`Phase[wb_core+wb_sim]`、`Poll[wb_path+wb_sim]`、`Q12[wb_core+wb_data]`、`Reaction[wb_data+wb_world]`、`Reader[wb_mod+wb_save]`、`RuleDef[wb_data+wb_sim]`、`Season[wb_data+wb_render]`、`Trigger[wb_data+wb_sim]`、`Value[wb_headless+wb_narrative]`。（对比 `arch-layering-u38.md §1.5`：`wb_mod`/`wb_net`/`wb_save::blake3`/`HashCadence`/`StateHash` 等已随合并部分收口；`PatchOp/PatchList/PatchValue`、`Reader` 为合并后新增；`Layer/Cell/Phase/Q12/Command/FirstDivergence` 仍未清。）
- 超大文件：71 个 >800 行（29 个 >1500 行；非测试 >1500 如 `wb_sim/src/story/tests.rs` 5030[test]、`wb_render/src/audio/table.rs` 4116、`wb_data/src/validate.rs` 4059、`wb_world/src/edit/tests.rs` 3908[test]、`wb_sim/src/ai/rules.rs` 3303、`wb_sim/src/story/event.rs` 2244、`wb_mod/src/patch.rs` 2292、`wb_mod/src/overlay.rs` 1949、`wb_headless/src/scenario_file.rs` 1997、`wb_sim/src/story/sift.rs` 1771、`wb_sim/src/freq.rs` 1724、`wb_headless/src/report.rs` 1649、`wb_save/src/container.rs` 1611 等）。
- IO/墙钟：`std::fs` 15 处（`wb_data` 8[过渡期允许]、`wb_headless` 6[允许]、`wb_mod` 1[允许]；`wb_app` 0）；`Instant/SystemTime` 6 处（`wb_headless` 4[允许]、`wb_path` 2[已知遥测豁免，`queue.rs:25`]）。

### 3.2 crate 度量基线（`main @ 1a8754d18`，写入 `workspace/state/arch_metrics_baseline.json`）

| crate | 层 | files | LOC | pub 行 | unsafe | unwrap/expect/panic!/unreachable! | allow | TODO | tests | fs | clk |
|---|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| wb_api | L1 | 7 | 2,106 | 227 | 0 | 0/0/0/0 | 0 | 42 | 12 | 0 | 0 |
| wb_app | L4 | 2 | 1,113 | 46 | 0 | 0/0/0/0 | 0 | 0 | 6 | 0 | 0 |
| wb_core | L0 | 11 | 7,811 | 268 | 0 | 0/1/0/0 | 2 | 0 | 135 | 0 | 0 |
| wb_data | L1 | 16 | 12,468 | 829 | 0 | 1/2/0/0 | 3 | 0 | 19 | 8 | 0 |
| wb_headless | L4 | 10 | 7,860 | 414 | 0 | 0/0/0/0 | 0 | 0 | 54 | 6 | 4 |
| wb_mod | L2 | 12 | 7,874 | 409 | 0 | 0/5/0/1 | 5 | 0 | 21 | 1 | 0 |
| wb_narrative | L3 | 10 | 5,774 | 421 | 0 | 0/4/0/0 | 1 | 0 | 28 | 0 | 0 |
| wb_net | L3 | 1 | 17 | 0 | 0 | 0/0/0/0 | 0 | 0 | 0 | 0 | 0 |
| wb_path | L2 | 8 | 7,176 | 382 | 0 | 1/1/0/0 | 8 | 0 | 67 | 0 | 2 |
| wb_render | L4 | 25 | 18,277 | 1,206 | 0 | 0/0/0/0 | 1 | 0 | 134 | 0 | 0 |
| wb_save | L3 | 25 | 13,480 | 678 | 0 | 0/2/0/0 | 0 | 0 | 114 | 0 | 0 |
| wb_sim | L2 | 47 | 46,163 | 2,531 | 0 | 0/2/1/0 | 4 | 30 | 335 | 0 | 0 |
| wb_world | L2 | 48 | 35,064 | 1,476 | 0 | 0/1/1/4 | 9 | 0 | 240 | 0 | 0 |
| **TOTAL** | — | **222** | **165,183** | **8,887** | **0** | **2/18/2/5** | **33** | **72** | **1,165** | **15** | **6** |

口径差异说明：与 `arch-layering-u38.md §1.2`（`d422a0c`：175 文件 / 136,262 LOC / 7,673 pub 行）不同源于 (a) game main 在任务期间持续合并（`d422a0c` → `f888a23` → `01bcad4` → `1a8754d`，新增 `wb_mod`/`wb_sim::poli`/`wb_save::timeline`/`wb_world::hash`/`seedshare` 等）；(b) 本脚本 `pub` 行仅统计非测试生产代码且不含 `pub(crate)`（报告口径含全部 `^\s*pub` 行与内联测试）；`unsafe`/TODO 为原始源码（去注释/字符串后 unsafe 词元）计数，与报告略有口径差异；`unwrap/expect` 为去 `#[cfg(test)]` 后的生产代码计数（patrol-d 基线 2/8@d422a0c，现 2/18@1a8754d，新增来自 `wb_mod`/`wb_narrative`/`wb_sim`/`wb_save` 合并）。

### 3.3 基线对比漂移演示（`--snapshot` @ 01bcad4 → `--compare` @ 1a8754d）

任务期间先后在 `01bcad4` 与 `1a8754d` 取快照，对比输出真实捕获了 main 的推进：`wb_world` LOC 30,360→35,064（+4,704，+15.5%，超 ±15% 阈值）、生产 panic 面 2→6（+4）、tests 213→240、oversized 69→71；其余 crate 无变化；无新增 unsafe/空壳边/同名类型/依赖边。该演示证明 `--compare`/默认基线的复检表可用（最终基线已刷新至 `1a8754d`，`synthesis/qa/arch-metrics-r1.json` 与之同源）。

### 3.4 合成违规工作区自测（`--strict`）

临时工作区（`E:/rust/layering_selftest`，已清理）含 `wb_core→wb_api` 反向依赖、`wb_api→wb_core` 环、`wb_save→serde` 未授予第三方、`unsafe {}`、`unwrap()`：
`--strict --json` 退出码 **1**，status FAIL，P0=5：`LAY-DEP-01`（非法直接依赖）、`LAY-DEP-02`（未授予第三方）、`LAY-DEP-04`（循环 `wb_api→wb_core→wb_api`）、`LAY-DEP-06`（传递闭包）、`LAY-SAFE-01`（unsafe）；另报 `LAY-HOLLOW-01`×2、`LAY-MEMBER-01`×10（13 crate 缺失）、`LAY-PANIC-01`（unwrap=1）。`--path E:/nonexistent` 退出码 **2**；`--help` 退出码 0；`--since HEAD` 仅保留无 file 的全局项（2 条）。

### 3.5 `verify_all.mjs` 实际运行

| 运行 | 命令 | 结果 |
|---|---|---|
| 快速（只读） | `node workspace/scripts/verify_all.mjs --fast --no-write` | 36 项：PASS 21 / FAIL 0 / WARN 5 / SKIP 10 → gate PASS（新增 4 项实际检查：`arch.layering` WARN、`docs.contracts_refs` WARN、`state.ideas_sync` WARN、`docs.extra_index_counts` WARN；cargo×4 SKIP） |
| 完整（第一次） | `node workspace/scripts/verify_all.mjs` | 36 项：FAIL 1（`notes.themes.archived`：`npx` 共享缓存竞态 `Cannot find module …\_npx\…\tsx\dist\cli.mjs`，与本次改动无关；手动重跑同命令通过）→ 已在 `checkNotes` 对 npx/tsx loader 错误加重试一次 |
| 完整（最终，写三件套） | `node workspace/scripts/verify_all.mjs`（2026-12-17T14:24:32Z） | **36 项：PASS 24 / FAIL 0 / WARN 8 / SKIP 4 → gate PASS，exit 0，64.6 s**；新增项：`arch.layering` WARN `P0=0 WARN=61`（crates=13 loc=165183 pub=8887 unsafe=0 hollow=15 dupTypes=25 oversized=71 head=1a8754d18）、`docs.contracts_refs` WARN `tokens=3093 unresolved=4`、`state.ideas_sync` WARN `ideas=9 verdicts=9/9 mismatch=3`、`docs.extra_index_counts` WARN `entries=50 mismatches=6`、`cargo.*`×4 SKIP |
| `--with-cargo` 冒烟 | `node workspace/scripts/verify_all.mjs --fast --no-write --with-cargo --cargo-timeout 15000` | 代码路径正常（4 项 cargo 实际启动、解析并输出）；当时 game main 正处于其他子进程合并中间态（`cargo.fmt` exit=1 diffs=0、`cargo.clippy` 报 `encountered diff marker`、`cargo.test`/`cargo.doc` 亦受影响），**非最终门禁结论**；因并发 cargo 构建争用 `E:\rust\target`，最终门禁未启用 `--with-cargo`（合并前/里程碑前应实跑） |

原有 28 项在最终运行中的状态：notes×9 全 PASS；`audit.blueprint` PASS（E0/W255）；`audit.reports` WARN 37/43；`audit.deep` WARN 35/43；`state.json`×7 全 PASS；`state.csv`×3 全 PASS（directives rows=42）；`dir.*`：`dir.r2_deliverables` WARN（0/9 旧命名未落盘）、其余 4 项 PASS；`docs.links_spotcheck` WARN（checked=123 broken=8，既有断链）。

新增文档检查明细：
- `docs.contracts_refs`：92 文件、R0 267 token、文档 3093 引用、未解析 4：`C-02/SAVE-04`×2（`00-总纲要.fusion-notes.md:287`、`00-总纲要.md:32`）、`C-02/ENG-06`×2（`07-engineering-pitfalls-project-matrix.md:965,1032`）；已按 patrol-f 口径排除 `C-0x/D-xx` 决策引用/串联。
- `state.ideas_sync`：9 条 ideas 均有 verdict；3 处不一致：`IDEAS_REGISTRY.md` 仅 3 行 < 9 条，且 I-01/I-02/I-03 登记状态仍为 `open` 而 `ideas.json` 已为 `adopted_*`（对应 patrol-f P1-08）。
- `docs.extra_index_counts`：themes 28 + volumes 22 共 50 条，±35% 阈值下 6 条超阈（如 `theme-20` 中文字声明 2400 实测 3537、`theme-16` 声明 5900 实测 3147、`15-combat-health-items-building.appendix` 中文字/字符均超阈、`vol-05-cpu-…` 字符 8300→12809、`vol-01-reference-architecture` 字符 9565→14268；对应 patrol-f P2-01 的 7 条口径略有差异）。

## 4. 环境变量 / 退出码（摘要，详见 README）

- `check_layering.mjs`：`GAME_REPO`、`CARGO`；退出码 0/1（`--strict` P0 或 unsafe）/2（参数或致命）。
- `verify_all.mjs`：新增 `--quick`（=`--fast`）、`--with-cargo`、`--cargo-timeout`（默认 900000 ms）、`--strict-docs`；沿用 0/1/2 退出码与 PASS/FAIL/WARN/SKIP 输出格式。

## 5. 观察与遗留

1. **CI deps job 与 R0 不一致（发现，未改 game）**：`game/.github/workflows/ci.yml` 的 `forbid wb_net/wb_narrative` 正则包含 `wb_world`，但 `wb_net/wb_narrative → wb_save → wb_world` 是 R0 允许链（CRATE-10 允许 `wb_save→wb_world`；CRATE-11/12 仅禁止 `wb_sim` 内部与 `bevy_*`），`cargo tree -p wb_narrative` 实测包含 `wb_world` → 该 CI deps job 在当前 main 上会误报失败。本脚本按 R0 权威口径不将传递 `wb_world` 判 P0（仅直接依赖越界由 `LAY-DEP-01` 拦截）。建议 CI owner 修正正则或为 `wb_save→wb_world` 加 feature 门控，并在 R0/CI 间对齐。
2. **空壳边登记**：15 条空壳边（含 `wb_headless` 6、`wb_net` 3、`wb_sim` 3、`wb_app/wb_render/wb_save` 各 1）仍需 `game/docs/HOLLOW_EDGES.md` 清单 + 到期里程碑（arch-layering-u38 P1-1 / G1）。
3. **类型/哈希多源**：25 个跨 crate 同名类型（`Layer/Cell/Phase/Q12/Command/FirstDivergence/Intent/Effect/Trigger/RuleDef/PatchOp/…`）仍待 `arch-p0-types-unify`/`arch-p0-hash-unify`/`arch-p0-ai-dsl` 收口；`wb_data→blake3` 仍为第三方直依赖（M-14 过渡，P2）。
4. **生产 panic 面**：`unwrap=2`（`wb_data/src/index.rs:1391`、`wb_path/src/flow.rs:408`）、`expect=18`、`panic!=2`（`wb_sim/src/ai/step.rs:331`、`wb_world/src/gen/seed_share/mod.rs:165`）、`unreachable!=5`（`wb_world` 4、`wb_mod` 1）；`expect` 较 patrol-d 基线（d422a0c 的 8）增加来自合并；建议巡检按 `LAY-PANIC-01` 逐条确认是否不变量并附 `// invariant:`，或改 `Result`。
5. **超大文件**：>800 行 71 个（>1500 行 29 个）；`wb_data/validate.rs` 4059、`wb_render/audio/table.rs` 4116、`wb_sim/ai/rules.rs` 3303、`wb_sim/story/event.rs` 2244、`wb_mod/patch.rs` 2292、`wb_sim/poli/mod.rs` 2232 等仍需拆分（P2）。
6. **文档债（既有，已由新检查暴露为 WARN）**：`contracts_refs` 4 处错引、`IDEAS_REGISTRY.md` 3 行/状态滞后（P1-08）、`EXTRA_INDEX` 6 条字数超阈（P2-01）；默认 WARN 不阻断，`--strict-docs` 可升级为 FAIL。
7. **`--with-cargo` 未作为最终门禁实跑**：任务期间 game main 被其他子进程频繁合并/构建（并发 cargo 占 `E:\rust\target`，并观察到一次合并中间态 diff marker），最终运行未启用 `--with-cargo`；建议合并门禁/夜间由 merge runner 或巡检子进程在干净 HEAD 上运行 `node workspace/scripts/verify_all.mjs --with-cargo` 并留痕。
8. **基线滚动**：`workspace/state/arch_metrics_baseline.json` 记录 `game_head=1a8754d18`（2026-12-17T14:23:07Z）；game main 每波合并后应 `--snapshot` 刷新，漂移 >15% 需在合并说明/巡检中解释。
9. **`ARCH_HEALTH_PATROL.md` 追加节跳过**：该文件当时被其他子进程修改（+2 行 V2 评估/I-09 门控），未触碰；建议 patrol owner 后续补“自动度量/复检”节。
10. **notes 检查稳定性**：首次完整运行遇到 npx 共享缓存竞态导致 `notes.themes.archived` 瞬时失败；已在 `verify_all.mjs` 对 `Cannot find module|_npx|tsx` 的 npx 失败自动重试一次并记日志（`[retry]`），第二次完整运行 9 项 notes 全 PASS。并发 `npx --yes tsx` 仍可能慢（本次完整 64.6s），后续可考虑固定 tsx 版本或本地安装。
