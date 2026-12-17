# patrol-d-stability-r1 — SUMMARY（D 线稳定性/健壮性第一轮巡检）

- **对象/快照**：`E:/新worldbox项目调查/game` 只读 main 工作树；巡检期间主干高频合并（91k→150k 行），计数以 **`d422a0c`（2026-12-17 21:33）** 为准，门禁在 `5bc164b` 与 `d422a0c` 实跑。
- **门禁（d422a0c）**：`cargo fmt --all -- --check` PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` PASS；`cargo test --workspace --locked` PASS（44 suites，**1,155 passed / 0 failed / 5 ignored**，5 个均为带运行说明的手动 bench）；`#![forbid(unsafe_code)]` 13/13 crate 覆盖，生产 `unsafe` 0 处；生产 HashMap/HashSet 0 处；wb_sim/wb_path/wb_api 生产 0 浮点；wb_world 仅 `gen/*` 用白名单 f64（无超越函数）。
- **风险分级**：**P0 = 2，P1 = 7，P2 = 11**（编号 `ARCH-20261217-D01…D20`，见报告 §8）。
- **P0**：
  1. **D-01** `wb_headless` 的 `scenario_file.rs`/`json.rs` 递归下降解析无深度上限——实测 4 KB 深嵌套场景文件（N=2000）触发 `thread 'main' has overflowed its stack`、exit=127（N=500/1000 为正常 exit 1）。修法：加 `MAX_DEPTH`（参考 `wb_narrative::value::parse_json` 的 32/128 范式）+ 回归测试。
  2. **D-02** `wb_data::Index::pair_cache` 跨两次加锁 TOCTOU：`contains_key`（`index.rs:1273`）后重锁再 `&cache.map[&key]`（`:1280`），并发 `clear_pair_cache()`（`:733`）可致 panic（`Index: Sync+Send` 已宣称并有用例）。修法：单锁 `get()` + 命中计数同锁 + 并发压力测试。
- **P1**：D-03 `wb_data::load::read_dir/read_ron_dir` 静默吞 IO/UTF-8 错误（`load.rs:402/406/412/443`）；D-04 `wb_path::PathQueue::tick` 无条件 `Instant::now()` 且 `TickStats` 派生 `PartialEq` 含墙钟字段（`queue.rs:682/818/300-332`）；D-05 `WorldMap::new`/`EcoLayer::new`/`FlowBuilder::new` 无边长/面积上限；D-06 `elem/layer.rs:320/343` 非法 kind：debug panic、release 静默 `Ok(())`；D-07 release `overflow-checks` 缺 `wb_narrative`；D-08 `read_ron_dir` 无 visited/深度上限且跟随 symlink（环风险）；D-09 `--threads`/`--batch` 无上界（实测 `--threads 4294967295` 被接受）。
- **P2 摘要**：D-10 18A 先分配后验载荷长度（14 B→约 258 MiB，有界）；D-11 全容器 fuzz 式变异/截断测试缺失（仅 18A 有）；D-12 ron 递归上限未显式固定；D-13 wb_save/wb_core 双份 BLAKE3；D-14 约 14 处 `#[allow]` 缺 `// reason:`、无 `clippy.toml`；D-15 `Rect::contains` 溢出/`Cell::at` 截断/`bilinear_i16` l==0；D-16 场景文件无大小上限、`AiState::new` panic 需边界校验；D-17 `let _ = set_cell(...)` 等静默丢错；D-18 `fixture`/`generator` 编入生产库、`unix_millis_now` 死代码；D-19 CI 不编译 `wb_app --features bevy_view`；D-20 `serialize_ron` expect 等小项。
- **最值得马上做（3–5 条）**：D-01 → D-02 → D-03 → D-04 → D-05/D-06；每条均可切为 1 个编码子任务（粒度见报告 §8）。
- **正面项**：wb_save 容器/段/实体/事件/地形/回放上限与损坏检测完整且有 18A fuzz 式测试与多类篡改用例；wb_narrative `parse_json` 有 `MAX_DEPTH=32`；零 HashMap 迭代序；无 `rand`/无生产线程/无 `unsafe`；`cargo tree` 默认 feature 第三方仅 15 包且均获授予；`Cargo.lock` 412 包（Bevy 0.20.1 仅 `wb_app` optional `bevy_view`，闭包 264 包）；`cargo-audit`/`cargo-deny` 未安装（离线未跑）；仓库根无 `LICENSE` 文件（占位 TBD）。
- **过程提示**：合并窗口内曾出现 `UU Cargo.lock` 中间态与一次瞬时 `wb_render --doc` doctest 失败（`ec15ce0`，下一合并恢复）；建议门禁只在合并完成提交上跑并记录 SHA。
- **复检**：命令、指标基线与自动脚本伪代码见报告 §9（含深嵌套 2000 层期望 exit=1、`WorldMap::new(65536,65536)` 期望 Err、并发 `match_event`+`clear_pair_cache` 压力用例）。
- **完整报告**：`synthesis/qa/patrol-d-stability-r1.md`（7,003 汉字；含逐项证据、文件:行、P0/P1/P2 清单、子任务切分、复检清单）。未修改 game 仓任何文件；临时工具/用例位于 `E:/rust/patrol-d-tools/`（仓库外）。
