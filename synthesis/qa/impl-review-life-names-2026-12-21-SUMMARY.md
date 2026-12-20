# 实施审校摘要：fix/life-names @ 010f34b

- **结论**：有条件通过（Conditional Pass）｜**评分 8.0/10**｜**P0=0 / P1=2 / P2=5**
- **分支**：`fix/life-names` @ `010f34b`（`739aef1` feat + `010f34b` note）；基于 main `9dc0e00`；参考 `tmp/recovery/LIFE-names.md`。
- **冲突**：对 main `ecfd0ba` 文本冲突 4 文件：`content/manifest.ron`、`crates/wb_sim/src/session/host.rs`、`session/systems.rs`、`session/view_source.rs`（均并集：trait 方法、`SimView` 字段/构造参数/排序去重、`build_view` 收集）；对 `feat/v0-app-three` 零冲突。**语义冲突（merge-tree 不可见）**：main T2 `life/codec.rs:700` `Person::dec` 缺 `name`、`life/roster.rs:802` `Roster::dec` 缺 `name_seed` → 合并后 E0063。
- **实测**：分支 `wb_sim --lib life::names` **10 passed**；`behaviors` 38 / `bootstrap` 24 / `session_root` 47 / `chronicle_feed` 25 / `content_bundle` 26 passed；`clippy -D warnings` exit 0。试合并 main（解冲突 + `build_manifest.mjs` 重生成 142 文件 + codec/roster 补丁 `rebind_names(seed)`）后：`life::names` 10、`behaviors` 38、`bootstrap` 24、`content_bundle` 26 全过。
- **核心判定**：
  - 数据表 `content/names/person_names.ron`（zh/en 两文化、48 姓、原创词表）+ 零依赖 RON 子集解析器（畸形表全部 `Err`，不 panic）；`derive_name(seed, PersonId, sex)` 经 `derive_seed/stream(SystemId::NAMING)` 纯函数派生，文化按世界种子选；`name_key_of = (id<<1)|sex_bit` 往返正确；姓名不入哈希/存档（三者已入哈希）；旧 `state_hash` 金值不变。无 unwrap/expect/panic/unsafe（非测试），零新依赖，无第三方许可问题。
  - **P1-1（合并时必改）**：main T2 穷举 `Person::dec`/`Roster::dec` 补 `name`/`name_seed`；推荐 `LifeState::dec` 解码后 `roster.rebind_names(seed)` 重算全部槽位姓名（已实测通过）。
  - **P1-2**：app-three/T8d 切 `SimSession` 后，`wb_app` 观察器 `obs.name`（现直读 `GameSession.life.roster`）须改走 `EntityExtView.name_key → resolve_name`。
  - P2：`name_book()` 解析失败静默回退 fallback 表；`Roster::new()` 默认 `WorldSeed(0)` 脚枪；`snapshot_names()` 每次 `build_view` 克隆全部显示名；`content/names/` 被 `wb_data` 归 `Ignored`（`include_str!` 绕过 `ContentBundle`，Mod 不可覆盖）；manifest 重生成后复跑 `content_bundle`。
- **报告**：`synthesis/qa/impl-review-life-names-2026-12-21.md`；日志 `tmp/review-fixes-b/logs/life-names-*.log`、`merge-ln*.log`。
