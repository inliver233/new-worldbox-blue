# I6 worldgen 实现审校摘要（`eda7992`，`feat/i6-worldgen`）

**结论：有条件通过（Conditional Pass），建议合并；无 P0。** 详版 `synthesis/qa/impl-review-i6-worldgen.md`。23 文件 / +8764 −0（仅 `crates/wb_world/**` + `docs/I6_WORLDGEN_REPORT.md`）；fmt 0、clippy `-D warnings` 0、`cargo test --workspace` 0（`wb_world` 87 lib = 既有 51 + 新 36、property 5、terrain_contract 10、doctest 2；`wb_core` 87+4）；零外部依赖、`forbid(unsafe_code)`、默认路径无 panic。

- **项 1（17 步/03/04 一致性）PARTIAL**：步骤表/顺序、26 规则（priority 升序 + 兜底 `priority=0` 置首 + 16 陆+10 水/冰/湿 + 后者覆盖）、`flow_dir` 低 5 位编码（`level=0→0x00`）、土壤/群系/资源/植被/出生点/校验修复/哈希/写 16 B 热层均与 03/04 主体一致；多数偏差已在 §9 披露（流向改用 D8 `(spill,rank)`、Atoll/边缘 3200 标定、步骤 4 拒绝、`content_hash` 草案非 blake3、rehydro 归编辑接口 open 等）。发现见 P2。
- **项 2（确定性）PASS**：独立重建/跨进程复算三档金值与 17 步哈希逐字节一致；双实例全等；`GEN_VERSION=1`、`StageSeeds[0..32]` 公式与 `main` 的 `wb_core::derive_seed` 逐字一致；10 种子（含 135/136/3271）0 违规 0 修复 + `validate_all` 通过；无墙钟/`HashMap`/白名单外浮点。
- **项 3（基准）PASS（附 P1-1）**：复测 143.9/589.6/2373.0 ms，与提交中位 146.4/601.5/2406.2 一致 → BUD-GEN 60/300/1200 的 2.44×/2.01×/2.01×、相对原型 1T 1.14×/1.14×/1.11×；报告明确“三档均未达 BUD”“临时峰值 31 B/格 > 20 B/格 预算（+11）”，未称达标；热层 16 B/格、暖层 0。
- **P1-1（合并门禁）**：基准在旧 profile（无 `overflow-checks`）测得且报告未注明；`main` 已为 `wb_world` 开 `overflow-checks=true`（D-10 要求复测）。我以 OC 构建复测：**161.1/665.4/3002.0 ms**（+10–25%），哈希不变，release+OC 下 36 gen 测试全过。合并后须重跑 `--run 1..3/--check/--hash` 并更新报告 §8 与 `results/*`。
- **项 4（测试/安全/报告）PASS（附 P2）**：36 测试扎实（10 种子、1024² 逐格、唯一写入口/哈希复算、全图流向追踪、校验器坏列修复幂等、哈希敏感性）；报告基本诚实，但 §9-7“仅 reef 用抖动温度”不实（实际全部规则用抖动后 temp+moist）。
- **项 5（可合并性）PASS**：`d795002` 是 `main`（`b210788`）祖先、`main` 未改 `wb_world`，`merge-tree` 无冲突；`Cargo.lock`/根 `Cargo.toml`/`wb_core` 均无文本冲突。顺序：merge main → 重跑 fmt/clippy/test → 按合并后 profile 复测基准并更新报告/结果 → 合入；`gen::rng` 可随后切 `wb_core::rng`（金值不变）；`wb_core::hash` 仍无 blake3 实现（需先立项引入依赖）。

**P2×12 要点**：① 粗格 `precip/humidity` 用全格而非陆地格均值、`temp_sea` 用行中心纬度、`wind_speed` 恒 128（03 §5.2 偏离且未披露）；② 抖动作用于全部规则（报告表述需更正）；③ step 12 无 near-threshold（30% 边界陆格借用，已披露 open）；④ 湖溢流点 `!seen[out[p]]` 跨洼地对角出流漏标 bit2；⑤ 平底微坡未实现未列；⑥ 报告“12 B/格工作列”应为 11 B/格，31 B/格为逻辑口径不含堆/队列；⑦ 自定义 tuning `rain_max` 无上界可致 flux 溢出（OC release panic）；⑧ `GenStats` 少 `content_hash`、step0“可重入”表述；⑨ 死变量 `river_class_none`、`t31` 断言偏松、`init_eco_minimal` 空转；⑩ 穹丘 `v>0`、海格 water clamp、展宽 key 单调、wind_dir 0..=3 等未逐条列 §9；⑪ blake3 前置条件；⑫ 提交信息非 Conventional Commits。

**复核**：worktree 只读，`CARGO_TARGET_DIR=E:\rust\target-review-wg`（OC 另用 `…-oc`），未改 game 仓库，复核后 `git status --short` 为空。
