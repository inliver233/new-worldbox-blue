# patrol-e-tests-gates-r3 摘要（E 线：测试与门禁第三轮只读巡检）

- 报告：`synthesis/qa/patrol-e-tests-gates-r3.md`（~48.6k 字符 / 4,938 汉字；含逐条复核、每 crate 盘点、门禁/CI 静态审查、14 项缺项建议、P0/P1/P2 清单、Top 5、复检指标表、复跑命令与只读声明）。
- 快照：main 巡检窗口推进 3 次——**S1 `9933317`**（03:43:49，merge fix/patrol-d-r2；**9 测试红**）→ **S2 `ed70654`**（04:05:58，`fix(sim): state_payload_meta reads v2 payload layout + tests offsets`；**本轮验证快照，全绿**）→ **S3 `f67303a`**（04:16:17，merge chore/hardening-s-batch-1；仅复跑 `check_layering`/静态）。全部 cargo 运行在 `git archive` 仓库外快照 `E:/rust/patrol-e3-out/snap/`（`CARGO_TARGET_DIR=E:\rust\target-patrol-e3`，结束已清理）；未联网，Actions 在线状态不可查。

## r2 P0/P1 现状（一句话）
- **P0-R2-1**（`96a9a4a` 编译红）：已关闭；但新红灯合并 **`9933317`：2210 passed / 9 failed / 15 ignored**（`wb_headless --lib sim_save` 2、`--test sim_driver` 4、`wb_sim --test session_root` 3；WSIM v2 载荷偏移 / `state_payload_meta` 读旧布局），`ed70654` 修复（4 文件 +21/−9）。
- **P0-E3 verify_all**：部分（37 项，新增 `arch.gate_config`；FAIL-only gate、SKIP 不阻断、无 `game.*` 检查仍開）；**且当前 main `verify_all --fast` FAIL exit 1**（见新 P0）。
- **P1-R2-1 D44 三套门禁**：白名单/禁止边三面一致（`arch.gate_config` PASS diffs=0；`check_deps_gate.sh` exit 0；`verify.mjs --only deps` PASS：23 包/12 第三方/13 crate/unsafe 399 文件 0 命中）；**漏第 4 面** `check_layering` `LAY-DEP-03`（default feature 必须关闭 bevy）→ 新 P0。
- **P1-R2-2 i0-verify**：已修并入 main（`6362339`）：heavy 两步 + 超时杀进程树 + `--strict-skip` + perf 探测 + config↔sh 一致性 + `--bin wb_headless` + `--no-default-features`；实测 `--fast` PASS_WITH_SKIP exit 0（4 PASS/3 SKIP；119.3 s）。残余：CI 未用 `--strict-skip`、scenario 探针只探 `demos/`。
- **P1-R2-3 perf harness**：仍 OPEN（`feat/i6-perf-regress` 未合；main 无 `perf_regression.rs`/`thresholds.json`；CI perf job 与 `verify.mjs --only perf-regress` 均 SKIP exit 0）。
- **P1-R2-4 确定性余项**：部分——`longrun/soak` 真实驱动已入 main 且 `gate_eligible=true`（verify_v0 实测 F.longrun PASS）；1T vs 8T 仍仅 toy `cli.rs:437`；windows 仅 stage-09 夜间 `continue-on-error`；CLI 仍无 replay/validate-content/gen/fault；bench/version/scenario 默认 ToyDriver。
- **P1-R2-5 cargo doc**：已修复并实测 exit 0（no-default-features，1m51 s）；CI `docs` job 阻断。
- **P1-R2-6 合并制度**：runbook §5.1 G1–G10 已落盘，近期 5 份合并报告有 G 矩阵；**但 patrol-d-r2 合并提交（9933317）G3 红、修复后 04:15 才补报告（G1–G9 于 ed70654）**、报告缺 CI 状态/离线声明、G2/G3/G8 未带 `--no-default-features`。
- **P2**：allow reason 回退 13 处；panic 面改善（unwrap 0/expect 4/panic 0）；TESTING v1.4 再漂移（1700+/blake3/默认关/longrun 待实现/verify_v0 未合）；`verify_v0*` 已入 main 但未接线；TODO 67；命名前缀 50.9%；helper 4 份重复；台账滞后（VERIFY_ALL_STATUS 14:50Z、game_merge_status 53b5d43、ledger 9933317 且 H-59 记 FIXED）。

## 新问题
- **P0×1**：**P0-R3-1** 文档仓 `verify_all --fast` 在 main **gate FAIL / exit 1**（total 37 / PASS 26 / FAIL 1 / WARN 0 / SKIP 10；233 s）：`arch.layering` `P0=1`，`LAY-DEP-03`「wb_app 的 default feature 启用了 bevy（必须默认关闭）」——`crates/wb_app/Cargo.toml:48 default=["bevy_view"]`（D44/可玩构建，`a074593` 01:37 合入）vs `check_layering.mjs:623-624` 未同步；`arch.gate_config` 不覆盖该规则而报 diffs=0（假绿）。`check_layering` 于 S3 `f67303a` 复跑仍 P0=1 WARN=65（dirty=false）。
- **P1×3**：
  1. **P1-R3-1** main `9933317` 红灯合并（9 failed）→ `ed70654` 修复；`merge-fix-patrol-d-r2` 报告 04:15 补写（如实记录 9 失败+适配，G1–G9 于 ed70654），但 9933317 合并提交本身未过 G3（报告自述「合并后门禁暴露」）；ledger 仍停 9933317、H-59 已记 FIXED；G3/G9 未在合并结果上自动阻断。
  2. **P1-R3-2** `verify_v0.mjs` 已入 main（自测 29/29 PASS）但未接 CI/verify.mjs/verify_all，且 `--skip-cargo --quick` 实跑 **FAIL exit 1**：阶段 E `wb_app --screenshot-script v0` 被拒（`expected hud|screens`）、`tests/screenshots/v0/` 0 基线；11 项 PENDING（依赖 V0-08 slice-run、CLI `--save/--load`、`wb_app --soak`、`thresholds.json`/`perf_regress.json`）。
  3. **P1-R3-3** CI 提交级 stage-03/04/06（validate-content/replay/gen-golden）因缺子命令恒 SKIP exit 0（空转；无 `--strict-skip`、不消费 `summary.result`）；`--full` 现含真实 longrun（3×20k+32k @512²，P95 2ms/P99 4ms）且 stage-10 阻断（负载噪声风险：本轮 t15 gen 0.89→6.80 s）；verify.mjs scenario 只探 `demos/` 而实际 `crates/wb_headless/scenarios/{v0_slice,first-minute}.ron` 存在且 `--driver sim` 可跑。
- **P2×8**：allow 无 reason 13；TESTING 过时；8 个 bench ignored 无 CI 入口（14 个 `#[ignore]` 全带 reason ✓）；台账滞后/失真；TODO 67/命名 50.9%/helper 重复 4 份/dup 40；`verify_all` 233 s + `--with-cargo` 缺 `--no-default-features` + runbook G2/G3/G8 同漂移；CI 治理余项（阻断级仅 ubuntu、nextest/deny/machete/bevy_view 编译缺）；E 盘写满（375 MB 余量 → ENOSPC / `os error 112`）与 pagefile `os error 1455`。

## 关键数字（S2 `ed70654`）
- `cargo test --workspace --locked --no-default-features --no-fail-fast`：**2221 passed / 0 failed / 15 ignored**（76 result 行；13 doctest 套件 22 passed + 2 ignored）；套件运行 ≈90 s。
- 每 crate passed/ignored（suites）：wb_sim 588/7（11）、wb_world 346/3（5）、wb_render 194/1（3）、wb_headless 172/2（13）、wb_save 168/1（5）、wb_core 161/1（6）、wb_data 118/0（9）、wb_net 104/0（5）、wb_narrative 93/0（3）、wb_mod 76/0（5）、wb_app 75/0（5）、wb_path 72/0（2）、wb_api 54/0（4）。
- fmt exit 0；clippy（no-default）exit 0（54 s）；doc（no-default）exit 0（1m51 s）；heavy 2 passed（负载下 8.61 s：t15 gen 6798 ms/save 4.83 MB/t16 2×10k 3745 ms；复跑 2.16 s）；deps/unsafe exit 0；`verify.mjs --fast` PASS_WITH_SKIP exit 0；`--only deps/docs` PASS、`--only perf-regress` SKIP（exit 0）。
- check_layering（f67303a）：files 343、loc 260,279/prod 219,755、tests 静态 1653、ignored 15、allow 57、unwrap 0/expect 4/panic 0、todo 67（v0.3 34）、dup 40（watchlist 22）、oversized 118、hollow 4；唯一 P0=LAY-DEP-03。
- S1 `9933317`：2210/9/15（75 行）；r2 终态 `7b1268b`：2006/0/15（no-default）→ 本轮 +215 passed。
- verify_all `--fast --no-write`：26 PASS / 1 FAIL / 0 WARN / 10 SKIP → gate FAIL exit 1（S1 生成；S3 在 f67303a 复跑 `check_layering` 同 P0）。

## Top 5 立即补项
1. 修 **P0-R3-1**：`check_layering` LAY-DEP-03 允许 `wb_app` default 含 `bevy_view`（与 D44/可玩构建一致），`arch.gate_config` 增加 default-feature 规则断言，runbook G10 同步；目标 `verify_all --fast` 27 PASS / 0 FAIL gate PASS。
2. 收口 **P1-R3-1**：`merge-fix-patrol-d-r2` 报告已 04:15 补写；仍须让 merge runner 自动执行合并后 G1–G4/G9（失败回滚不推送）+ 报告 CI 状态/「离线未验」字段 + ledger 更正 H-59 / 登记 ed70654、f67303a。
3. 收口 **P1-R3-2**：对齐 `--screenshot-script` 名称与 `tests/screenshots/v0/`；把 `verify_v0 --json` 接入 `verify.mjs --full`/夜间/`verify_all`；登记 11 项 PENDING 依赖到 V0 接线计划。
4. 处理 **P1-R3-3**：stage-03/04/06 用 `--strict-skip` 或能力断言；scenario 探针改用仓内场景文件 + `--driver sim`；stage-10 longrun 先观察一轮；合 `feat/i6-perf-regress` 并重测 32 指标；补真实内核 1T vs 8T 测试。
5. 卫生与一致性：修 13 处 allow reason；`docs/TESTING.md` v1.5 与 runbook 命令口径（`--no-default-features`）同步；刷新 `VERIFY_ALL_STATUS.md`/`game_merge_status.md`/`ARCH_HEALTH_PATROL_LEDGER.md`；关注 E 盘 target/pagefile 清理。

## 复检要点（下一轮）
- `verify_all --fast --no-write` gate PASS（27 PASS / 0 FAIL），`arch.layering` P0=0，`arch.gate_config` 覆盖 LAY-DEP-03；
- main 最新 HEAD 无红灯窗口：`cargo test --workspace --no-default-features --locked --no-fail-fast` 全绿 + heavy 2 passed + fmt/clippy/doc/deps/unsafe exit 0；
- `merge-fix-patrol-d-r2` 报告存在（04:15 已补）；`9933317`/`ed70654` 已入 ledger；每个合并有 G1–G10 + CI 状态/离线声明；合并结果上自动阻断红灯；
- `verify_v0` Quick/完整无 FAIL 或 PENDING 逐项有依赖登记；已被 CI/verify.mjs 调用；`tests/screenshots/v0/` 规范基线就位或口径变更已记录；
- CI stage-03/04/06 不再空转（`--strict-skip`/能力断言）；scenario 用 `crates/wb_headless/scenarios/*.ron` + `--driver sim`；longrun 阈值先观察后阻断；perf harness 合入；1T vs 8T 测试存在；
- allow 无 reason=0；TESTING/runbook/台账与 main（2221+ tests、默认 bevy_view 开、longrun/soak 已实现、verify_v0 已入 main）一致；各 bench ignored 有 CI 入口。
