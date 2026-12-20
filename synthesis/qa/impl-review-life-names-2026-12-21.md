# 实施审校：fix/life-names @ 010f34b（确定性人名系统，V0-P07 NAME 数据源）

> 审校：review-fixes-b（独立审校子进程）｜日期：2026-12-21｜审校时 main = `ecfd0ba`（审校起点 `01bda43`，期间 main 推进），feat/v0-app-three = `738d719`
> 分支：`fix/life-names`，tip **`010f34b`**（`739aef1` 代码 + `010f34b` Agent Note），基于 main `9dc0e00`（落后 main 约 12 提交：T2/T5/T6a/T3/T4）。

## 0. 结论

**有条件通过（Conditional Pass），8.0/10，P0=0 / P1=2 / P2=5。**

- 分支自身：确定性、零第三方依赖、10 个单测 + 全套集成测试绿、clippy `-D warnings` 干净、无 unwrap/expect/panic/unsafe（非测试代码）。
- 合并到 main 时：`merge-tree` 报 4 个文本冲突（`content/manifest.ron`、`session/host.rs`、`session/systems.rs`、`session/view_source.rs`），均为并集；**另有一个 merge-tree 不可见的语义编译错误**（P1-1）：main 的 T2 `life/codec.rs::Person::dec` 与 `life/roster.rs::Roster::dec` 是穷举结构体字面量，缺本分支新增的 `Person.name` / `Roster.name_seed` → 合并后 E0063。试合并中按「解码后以真实 seed 重绑姓名」补丁后，全部测试通过（见 §2）。
- 对 `feat/v0-app-three`：`merge-tree` 零冲突（app-three 不改 `wb_sim`）；但 app-three/T8d 切到 `SimSession` 后，`wb_app` 观察器 `obs.name` 的接入点需改走 `EntityExtView.name_key → WorldView::resolve_name`（本分支目前走 `GameSession.life.roster` 直读，P1-2）。

## 1. 元数据与冲突

| 项 | 值 |
|---|---|
| 分支 tip | `010f34b`（`739aef1` feat + `010f34b` docs note） |
| merge-base(main, b) | `9dc0e00` |
| diff --stat（merge-base→b） | 13 文件 +1296/−20：`life/names.rs` 新增 1047 行、`content/names/person_names.ron` 新增（5414 B）、`content/manifest.ron`（141→142）、`life/roster.rs`、`life/mod.rs`、`lib.rs`、`fauna/view.rs`、`session/{systems,host,view_source}.rs`、`tests/behaviors.rs`、`wb_app/src/app_shell.rs`、Agent Note |
| `git merge-tree main 010f34b` | **exit 1**：`content/manifest.ron`、`crates/wb_sim/src/session/host.rs`、`crates/wb_sim/src/session/systems.rs`、`crates/wb_sim/src/session/view_source.rs` |
| `git merge-tree feat/v0-app-three 010f34b` | exit 0，零冲突 |
| 语义冲突 | `life/codec.rs:700` `Person::dec` 缺 `name`；`life/roster.rs:802` `Roster::dec` 缺 `name_seed`（均为 main T2 新增） |

冲突性质（逐一看过合并树）：`systems.rs` 是 trait 默认方法并集（main 的 `snapshot_ext_entities(tick)` + 本分支 `snapshot_names()`）；`host.rs` 是 `build_view` 收集 `ext_entities` 与 `names` 并集 + `SimView::new` 多传一参；`view_source.rs` 是 `SimView` 字段/构造参数/排序去重并集（`too_many_arguments` 的 `reason` 文本合并）；`manifest.ron` 是计数与自条目 bytes 冲突，重跑 `node content/tools/author/build_manifest.mjs content` 即可。

## 2. 实测

- `cargo test -p wb_sim --lib --locked life::names`（分支）：**10 passed**（`content_table_parses_and_is_valid`、`parser_rejects_malformed_tables`、`names_are_non_empty_and_have_components`、`culture_follows_world_seed_and_name_depends_on_seed_id_sex`、`duplicate_rate_is_reasonable`、`roster_spawn_names_are_deterministic_and_keyed_by_id`、`name_key_roundtrip_and_bounds`、`entity_ext_and_resolve_name_expose_person_name`、`save_restore_preserves_names`、`bootstrap_persons_have_deterministic_names`）。
- `cargo test -p wb_sim --locked --test behaviors --test bootstrap --test session_root --test chronicle_feed --test content_bundle`：**38 / 24 / 47 / 25 / 26 passed，0 failed**。
- `cargo clippy -p wb_sim --all-targets --locked -- -D warnings`：exit 0，0 warning。
- 试合并到 main（`wt-merge-ln2`，基于 `fe52f15`；之后 main 又推进到 `ecfd0ba` 但未改 `life/`/`session/` 相关代码）：解决 4 文件冲突 + `build_manifest.mjs` 重生成（142 文件 / total_bytes 847505 / registry_tags 117 / manifest.ron 27916 B）+ 补 codec/roster 补丁（`Person::dec` 先按 `WorldSeed(0)` 派生、`Roster::dec` 置 `name_seed=WorldSeed(0)`、`LifeState::dec` 调 `roster.rebind_names(seed)` 重算全部槽位姓名）后：`life::names` **10 passed**、`behaviors` 38、`bootstrap` 24、`content_bundle` 26 全过。
- 注：审校中一次 `cargo test --lib life::names` 因跨 worktree 复用同一 `CARGO_TARGET_DIR` 的陈旧测试二进制返回 0 tests；`touch lib.rs` 强制重编后 10 个测试正常列出并通过（非分支缺陷，记录以防误判）。

## 3. 正确性审阅

### 3.1 数据表与解析（`content/names/person_names.ron`、`life/names.rs`）
- `person_names.ron`：`PersonNames(schema_version: 1, pack_id: "core_default", cultures: [hearth_zh, hearth_en])`；zh 姓前（48 姓 × 30×30 给定名两段 + 10 称号，separator `""`），en 名前（48 姓 × 26×20 + 10 称号，separator `" "`）。数据为项目原创词表（无第三方许可问题）。
- 自写 RON 子集解析器 `parse_person_names`：只覆盖本表子集（Ident 字段、字符串列表、整数、枚举、`//`/`/* */` 注释、转义）；未知字段/缺字段/尾随字节/空表/空串条目/重复文化 id 一律 `Err(NameParseError)`（带字节偏移）；`validate_name_book` 校验 `schema_version==1`、非空 pack_id、非空 cultures、唯一 id、各词表非空且无空串。越界读取用 `.get()`，`read_string` 处理了未终止/原始换行/不支持转义 → 不 panic。
- `name_book()` 用 `OnceLock` 缓存 `include_str!` 的内嵌文本；解析失败时 `unwrap_or_else(|_| fallback_book())` 回退到 2 文化最小表（8 姓 × 4×4），保证永不 panic、永不空名（P2-1：生产路径静默回退会掩盖内容表编辑错误，虽有单测 `content_table_parses_and_is_valid` 与 `try_name_book` 兜底）。

### 3.2 确定性派生（`derive_name` / `culture_for_world` / `name_key_of`）
- 文化：`derive_seed(seed, SystemId::NAMING, 0, Tick::ZERO, SALT_CULTURE) % cultures.len()`（`SystemId::NAMING = 0x0083` 存在于 `wb_core::sys`）。同一世界同一文化。
- 个人：`stream(seed, SystemId::NAMING, id.raw(), Tick::ZERO, SALT_NAME)` 依次抽姓、给定名两段（叠字时 `j=(j+1)%len`）、称号门（`chance_permille(62)` 约 1/16）。纯函数，不读墙钟/环境/遍历序；跨进程/跨平台一致（仅整数 RNG + 字符串拼接）。
- `name_key_of(id, sex) = ((raw as u32) << 1) | sex_bit`（男 1 女 0）；`raw==0` 或 `> MAX_NAME_KEY_PERSON_RAW = 0x7FFF_FFFF` 返回 `NAME_KEY_NONE=0`；`decode_name_key` 逆向（`key==0` 或 `raw==0` → `None`）；`name_for_key` 还原。往返测试覆盖 1..=1000 双性别 + 边界。满足 `wb_api::view::EntityExtView.name_key` 冻结口径「非 0 由 `WorldView::resolve_name` 解析」。
- `Person::name` 不入 `state_hash`（`hash_config`/`Person` 哈希只写既有字段——本分支未改 `life/mod.rs` 的 `state_hash`；姓名由 `(seed, id, sex)` 纯函数重算，三者均已入哈希）。旧 `state_hash`/`world_hash` 金值零变化（`behaviors.rs::human_ext_view_mapping` 仅更新 `name_key` 期望为 `!= NAME_KEY_NONE` 且 `== p.name_key()`）。

### 3.3 视图链路
- `Roster::spawn` 填 `name: names::derive_name(self.name_seed, id, spec.sex)`；`LifeState::new` 用 `Roster::with_seed(seed)`；`Roster::new()/Default` 保留 `WorldSeed(0)`（P2-2 脚枪：任何不经 `with_seed` 构造的 `Roster` 姓名都按 seed 0 派生——main 的 T2 `Roster::dec` 就是这种路径）。
- `human_ext_view` 填 `name_key: person.name_key()`（动物仍 0）；`SimSystem::snapshot_names()` 默认空、`LifeSystem` 返回存活者 `(name_key, name.full())`；`build_view` 收集 → `SimView::new` 按 key 排序去重 → `WorldView::resolve_name` 二分查找（0 键恒 `None`）；`SimSession::person_name(id)` 直读。
- `wb_app/src/app_shell.rs` 观察器 `obs.name` 改为 `p.name.full()`（原占位 `—` + `missing_fields` 含 `name`），测试断言同步更新（`obs.name` 非空非 `—`、`missing_fields` 只剩 `reason`/`target`）。在 main 的 `GameSession` 路径上正确（`sess.life.roster` 是真实 `LifeState`）；P1-2 见下。

### 3.4 存档/读档
- 姓名不入 `session/save.rs` 载荷（回放式恢复：重放 `(seed, id, sex)` 自然一致）；`save_restore_preserves_names` 测试覆盖。T2 真段恢复（main `v0_save.rs` 直接 `decode_state::<LifeState>`）**不会重放**，因此必须由 codec 重算（P1-1）。

## 4. 性能
- 派生仅在 `spawn` 时一次；`derive_name` 含 3~4 次 `String` clone（`family`/`given`/`epithet`），2000 名存活个体约 200 KB 量级。
- `snapshot_names()` 每次 `build_view` 为每名存活个体 `clone()` 完整显示名 → 每次 `world_view()` 约 2000 次 String 分配（P2-3：可改为复用/按需解析，`name_for_key` 已能由 key 还原）。
- 解析器 `OnceLock` 一次解析 5.4 KB 文本；`culture_for_world` 每次 `derive_name` 调用做一次 `derive_seed`（哈希）——可缓存文化下标，量级可忽略。

## 5. 许可 / D46
- 人名表为项目原创词表（无第三方素材）；不涉及字体/图标真源；`assets/fonts`/`assets/ui` 未触碰；零新增第三方依赖（`Cargo.toml`/`Cargo.lock` 未改，`check_deps_gate` 口径保持）。

## 6. P0 / P1 / P2

| 级别 | 项 | 位置 | 必改/说明 |
|---|---|---|---|
| **P1-1** | main T2 `life/codec.rs:700` `Person::dec` 缺 `name`、`life/roster.rs:802` `Roster::dec` 缺 `name_seed` → 合并后 **E0063 编译失败**（merge-tree 不可见） | `crates/wb_sim/src/life/codec.rs`、`crates/wb_sim/src/life/roster.rs`（main 侧） | **合并时必改**：`LifeState::dec` 解码 roster 后 `roster.rebind_names(seed)` 重算全部槽位姓名（或 `Person::dec` 内 `derive_name(seed, id, sex)`；注意 `Person::dec` 当前不持有 seed，推荐 rebind 方案，已实测通过） |
| **P1-2** | app-three/T8d 切到 `SimSession` 后，`wb_app` 观察器 `obs.name` 须改走 `EntityExtView.name_key → WorldView::resolve_name`；现 `app_shell.rs:961` 直读 `GameSession.life.roster` | `crates/wb_app/src/app_shell.rs` | 与 app-three 合并时必改（本分支对 app-three 零文本冲突，但语义上两套名字路径并存） |
| P2-1 | `name_book()` 解析失败静默回退 `fallback_book`（生产路径掩盖内容表错误） | `life/names.rs:182-188` | 建议 debug 下 panic/日志告警；单测已拦 |
| P2-2 | `Roster::new()/Default` 用 `WorldSeed(0)`，非 `LifeState::new` 路径构造的 Roster 姓名按 seed 0 派生 | `life/roster.rs:493-497` | 文档已注明；codec 修复见 P1-1 |
| P2-3 | `snapshot_names()` 每次 `build_view` 克隆全部存活者显示名（O(n) String 分配） | `session/systems.rs:349-358` | 2000 人量级可接受；可按需解析优化 |
| P2-4 | `content/names/person_names.ron` 被 `wb_data::source::classify_content_path` 归为 `Ignored`，`wb_sim` 用 `include_str!` 直读，绕过 `ContentBundle`/`data_hash`；Mod 无法覆盖人名表 | `content/names/`、`wb_sim/src/life/names.rs:41` | 记入内容管线 backlog；当前 `content_bundle` 26 测不受影响 |
| P2-5 | manifest 冲突需重生成（main 141→本分支 142）；合并后 `content_bundle`/`check_content` 须复跑 | `content/manifest.ron` | 已实测重生成后 26 测通过 |

## 7. 合并建议
1. `git merge 010f34b` 到 main，解决 4 文件冲突：`systems.rs`（两 trait 方法并存）、`host.rs`（`ext_entities` + `names` 同收集同传参）、`view_source.rs`（字段/参数/排序去重并集，`reason` 文本合并）、`manifest.ron`（`node content/tools/author/build_manifest.mjs content` 重生成）。
2. `life/codec.rs` + `life/roster.rs`：`Roster::dec` 置 `name_seed: WorldSeed(0)` 并新增 `pub(crate) fn rebind_names(&mut self, seed)`；`Person::dec` 补 `name`（占位派生）；`LifeState::dec` 中 `let mut roster = Roster::dec(r)?; roster.rebind_names(seed);`。
3. 复跑 `cargo test -p wb_sim --locked`（重点 `life::names`、`behaviors`、`bootstrap`、`content_bundle`、`save_v0_roundtrip`、`chronicle_session`）与 `wb_app --no-default-features` 观察器测试 `t0_runtime_v012_observer`。
4. 与 app-three 合并时按 P1-2 把 `obs.name` 切到 `resolve_name`，保留本分支更新的 `missing_fields` 断言。

## 8. 验证清单
- `git -C game merge-tree --write-tree --name-only main fix/life-names` → 4 文件冲突（exit 1）。
- `cargo test -p wb_sim --lib --locked life::names` → 10 passed；`behaviors` 38 / `bootstrap` 24 / `session_root` 47 / `chronicle_feed` 25 / `content_bundle` 26 passed。
- `cargo clippy -p wb_sim --all-targets --locked -- -D warnings` → exit 0 / 0 warning。
- 试合并 main + 补丁：`life::names` 10、`behaviors` 38、`bootstrap` 24、`content_bundle` 26 passed。
- 日志：`E:/新worldbox项目调查/tmp/review-fixes-b/logs/life-names-*.log`、`merge-ln*.log`。
