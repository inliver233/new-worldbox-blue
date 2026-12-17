# 内容对齐层修复 · 独立审校摘要（任务 `review-content-alignment-fix`）

**结论：有条件通过（内容对齐可采纳），不可按现状直接合并到 main｜总评 7.0/10｜P0×4 / P1×5 / P2×10。** 详版 `synthesis/qa/impl-review-content-alignment-fix.md`。

**对象**：`fix/content-alignment-fix @ f020b6e`（worktree `game-worktrees/content-alignment-fix`；父提交 `96a9a4a`；未合）。对照 `synthesis/qa/content-playability-review.md`（P0×4/P1×12/P2×10）与 `docs/CONTENT_ALIGNMENT_FIX_REPORT.md`。试合基准 main `959afe4`（审校期间 main 继续推进到 `b26aa54`/`db4e4be`）。

**复核（实跑，`CARGO_TARGET_DIR=E:\rust\target-review-align`）**
- `cargo fmt --all --check` pass；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` pass（0 warning）。
- `cargo test --workspace --locked --offline`：**59 组 / 1755 passed / 0 failed / 12 ignored**；定向 `content_pack` **7 passed**、`content_alignment` **6 passed**、`content_hud` 2、`wb_core::biome` 2、`wb_render` 规范序 1、`wb_app` 规范序 1 全过。
- `check_content.mjs` ok=true errors=0 warnings=45（27 no-subject-tag + 8 rule-const + 9 faiths-shrine + 1 forage）；`check_ron_balance` 141 文件 698,026 B 0 failed；`recompute_prey_of --check` 101/142/0/0；`check_batch2` 0/0。
- 独立 Python 复核：26 群系 `content/biomes.ron` == `registry.biomes` == `wb_core::BIOME_KEYS` == lang zh/en 名（0 失配）；101 物种 zh 名 101/101 与头注释一致；别名 canonical 0 缺失；legacy 45 = 15 同名 + 29 别名 + 1 无对应（`slime_green`）；manifest 141 条 bytes/sha256 全对（仅 manifest 自条目 TBD）；origin_myths 8 条 deity/race 有效。

**P0×4 真修核对**
- **CP-P0-01 生境序**：✅ 成立（`wb_core::biome` 唯一权威、26 色逐行对迁移表核对正确、`wb_app` DemoWorld/atlas 与 `wb_render` atlas 图标改规范序、测试 4 处）；资产分支 `i6-real-assets-a1-extra` 仍旧序旧 id（范围外后续）。
- **CP-P0-02 物种 id**：✅ 契约/别名表成立（31 条 = 29 旧资产 + `rabbit→hare` + `bird→swallow`；与 `v0-06` 的 `v005.rs`/`species.rs` 别名完全一致）；main V0-05 `bootstrap.rs` 仍用 `rabbit`/`bird` + 超集栖息地（未改，后续）。
- **CP-P0-03 V0 神力**：✅ 内容侧成立（`onboarding.ron` `v0_demo` == 8 项 `fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake` == `V0_DEMO_POWER_IDS`）；但常量在 `wb_sim::powers`（main 无此模块）；`V0_PLAYABLE_SLICE.md` 与 main `wb_headless/scenarios/v0_slice.ron` 仍写 `lightning`/`spawn_herd`。
- **CP-P0-04 内容投影**：✅ 投影层成立（`ContentCatalog` + `wb_data::projection` + `onboarding` 全量 RON 解析 + `content_hud`，实测 101/52/26/≥54）；缺陷：`power_info` zh 回退 bug（P1-3）、与 main V0-01 `ContentBundle` 双轨（P1-1）、`content_hud` 未接 UI。

**兼容性（核心风险）**
- **P0-1 基线错误**：`96a9a4a` **不是** main 祖先（main reflog：1f5be7e→96a9a4a→reset 1f5be7e→b0eeaf6→…→959afe4）；fix 分支含整条 `feat/i6-powers-handlers` 合并（+8653 行）。临时 worktree 实测：`git merge f020b6e` 到 main → **7 文件冲突**（`wb_api/{power,command,content,lib,view}.rs`、`wb_sim/src/session/host.rs`、`wb_sim/tests/session_root.rs`）并自动带入 `wb_sim/src/powers/*`；`cherry-pick f020b6e` 仍 **6 处冲突**（+`wb_sim/lib.rs`、`powers/{mod,registry}.rs` modify/delete）。
- **P0-2 §4 修复过时/相反**：main `wb_api::power::PowerHandler` 为 V0-01 只读 `preview/resolve`（`PowerPreview{tick,revision}`、`Resolution`/`PowerEffects` unit；写路径为 `wb_sim::session::PowerHost::apply_power`）；fix 把 host.rs 改成 96a9a4a 的 `apply(&mut dyn PowerHost)`+完整 `PowerPreview/Resolution/PowerShape`，main 不存在（重做的 `feat/i6-powers-handlers@115a053` 已自带正确实现）。`SimSystem: Send+Sync` 在 main 不必要。→ 合并时丢弃 host/systems/tick/session_root 改动。
- **P0-3 powers 依赖**：`content_alignment.rs` 的 `p0_03_*`/`p2_10_*` 与 `V0_DEMO_POWER_IDS`/`v0_demo_ids()` 依赖 main 不存在的 `wb_sim::powers`；可原样移植到 `115a053`（`POWER_COUNT`/`placeholder_ids` 上下文、`by_name/meta/implemented_ids/PowerStatus/PowerMeta` 均匹配）。
- **P0-4 lang 冲突**：在飞 worktree `content-lang-pack`（未提交）也落 `content/lang/{zh_cn,en}.ron`：`LangPack` vs `LocTable`、414 vs ≈1382 键、`action.<id>.name` vs `action.<key>`、`bld.` vs `building.`、dragon 赤龙 vs 恶龙（公共键 336，7 值不同）；`load.rs` `SourceSet.lang` 同点冲突；互读失败会静默回退致测试红。需主进程裁决单一语言层（建议采 `LocTable/LocBundle`，本分支 projection 改读 `LocBundle`）。
- 与 `v0-06`（`hare`/`swallow`+别名）一致；与 `v0-04`（ContentBundle 5 字段 SpeciesView）、`v0-12`（硬编码 V0_POWERS）、资产分支（旧序/45 旧 id）需后续接线；main 无 `content/` 哈希金值，content 改动不破 main 金值。

**P1×5**：① `wb_api::content` 双投影 API（V0-01 `ContentBundle` 视图 vs `ContentCatalog` 视图）+ 三构建路径，字段近义异名（`default_radius`/`base_radius`、`kind:u8`/`String`）；② P0-03/02/04 未全链闭合（V0 文档/场景仍 `lightning`/`spawn_herd`、V0-05 bootstrap 旧 id、content_hud 未接 UI、资产未对齐）；③ `projection.rs` `pick()` 中文回退 bug（`name_zh` 查 `lang_en`；`desc_zh`/`tip_zh` 查不存在的 `power.<id>.desc_zh`/`tip_zh`，当前被 52 条全非空 tooltip 掩盖）；④ 文档计数失实（"44 条"别名实为 31、"30 映射"实为 29、README 称 check_content 有 sha256 校验实无、P1"含 2 项部分"实为 5 项）；⑤ 8 个 content 文件 LF→CRLF 整体重写（~2500 行噪声，`15_hydra.ron` 零内容改动）。

**P2×10 要点**：别名语义近似（`lion→tiger`、`fox_red→fennec`、`snake_viper→basilisk`、`cleaner_wrasse→fish` 等）；`BIOME_BASE_COLORS` 顺序测试仅 3 色抽检不逐行对账；`PowerInfo` 缺 warn/undoable 硬编码/enabled 双判；`name_key` 为 loc 前缀非完整键；lang en 骨架+item 译名与 lang-pack 不一致；forage 扩展偏宽松（pine/alpine/tundra/badlands 补出大量非典型食物）；deities 3 处 avatar 置 None 的内容降级；projection 静默回退；96a9a4a 带入 `I6_POWERS_HANDLERS_REPORT.md`；`check_content` 正则切 onboarding 与 Rust 全量解析双轨。

**测试有效性**：content_pack 7 / content_alignment 6 / content_hud 2 / biome 2 / render 1 / app 1 均实质断言；弱点：BIOME_BASE_COLORS 26 行顺序无强约束、投影回退无测、`implemented==expected12` 脆、`content_hud` 仅样例 Catalog。

**是否可合并**：**不可按现状直接合并**。建议：不 merge 分支；在 main（或 main+115a053）新建 rebased 分支只重放内容对齐改动（丢弃 96a9a4a 的 powers/host/session 部分，`V0_DEMO_POWER_IDS` 移植到 115a053）；与 `content-lang-pack` 裁决统一语言层；恢复 LF 并更正文档计数；同步 `V0_PLAYABLE_SLICE.md` 与 `v0_slice.ron` 的 `lightning`→`lightning_storm`；重跑 fmt/clippy/test/内容脚本。

**证据**：`synthesis/qa/impl-review-content-alignment-fix.md` §0–§10；分支 `f020b6e`、`96a9a4a`、`115a053`、main `959afe4`→`b26aa54`；临时 detached worktree 试合（已清理）；`E:\rust\target-review-align`（保留缓存）。
