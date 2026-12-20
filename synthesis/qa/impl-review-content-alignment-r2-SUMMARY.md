# 内容对齐层修复 r2 · 独立审校摘要（任务 `review-content-alignment-r2`）

**结论：通过（已达标）｜总评 8.8/10｜P0×0 / P1×2 / P2×6。** 详版 `synthesis/qa/impl-review-content-alignment-r2.md`。

**对象**：`fix/content-alignment-fix @ 5cb57a0`（合并 `b364a6e`，已合入 main；审校时 main `4f5525d`）。对照 r1 审校 `impl-review-content-alignment-fix.md` 与 `docs/CONTENT_ALIGNMENT_FIX_REPORT.md`。主工作树当时处于另一任务未提交 merge 冲突态，审校在临时 detached worktree @ main `4f5525d` 进行（已清理），`CARGO_TARGET_DIR='E:\rust\target-review-align2'`。

**门禁复跑（main 4f5525d 实测）**
- `cargo fmt --all --check` pass；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings` pass（0 warning，2m02s）。
- `cargo test --workspace --locked --offline`：**2203 passed / 0 failed / 16 ignored**（61 测试目标 + 13 Doc-tests = 74 条 result）；`content_pack` 8、`lang_pack` 13、`content_alignment` 6、`content_bundle` 26、`chronicle_feed` 25、`wb_app` 74、`wb_render` 188 + `real_assets` 5 等全过。
- 内容脚本 4/4：`check_content` OK errors=0 warnings=45；`check_ron_balance` 141 文件 831,990 B 0 failed；`recompute_prey_of --check` 101/142/0；`check_batch2` OK 0/0。
- 独立 Python 复核：26 群系 `biomes.ron == registry.biomes == BIOME_KEYS`、zh 名 26/26 == `BIOME_NAMES_ZH`；101 物种；31 别名 canonical 0 缺失、旧样例 45 = 15+29+1；lang zh/en 键集一致 1398/1398；物种/群系/神力名 0 缺失；onboarding v0_demo 8 项；content+crates 0 个 CRLF；manifest 141 条/831,990 B。

**r1 P0×4 全部闭合**
- P0-1/2：`b364a6e` 对 main 的 `wb_sim/src/powers`、`session/*`、`wb_api/{power,command}` **零改动**（`git diff 8ac356d b364a6e -- …` 为空）；main 重做版 powers `b4563fb` 保留；旧 `StubHost` 无命中；r1 `LangPack`/`schema/lang`/`parse_lang_pack` 0 命中。
- P0-3：`content_alignment.rs` 不再依赖 `wb_sim::powers`（仅 `wb_api::content`）；`V0_DEMO_POWER_IDS` 入 `wb_api::content`；`p0_03`/`p2_10` 改 `powers.ron ↔ onboarding.ron ↔ ContentBundle/Catalog` 三源逐项，6 passed。
- P0-4：`content/lang` 采 main `LocTable/LocBundle`（1398×2）；`projection.rs:44-52` `impl NameSource for LocBundle`，`load_content_bundle`/`build_bundle` 缺省名称源 = `loaded.loc`；`dragon` 统一「赤龙」。

**r1 P1×5**：P1-1（`ContentBundle` 单一门面 + `ContentCatalog::from_bundle` + `build_bundle` 委托）、P1-3（`pick_text` 按语言 + 3 单测）、P1-4（31/29 计数 + `check_content` 实算 sha256/bytes）、P1-5（0 CRLF + `.gitattributes`）**闭合**；**P1-2 部分闭合**：`v0_slice.ron`/README/报告/docs `V0_PLAYABLE_SLICE.md` 已 `lightning_storm`、`spawn_herd` 延后，但 V0-12 HUD、资产地形序未闭合（见 P1-R1/R2），bootstrap 旧 id 为 P2-R5（均已登记 §5）。

**残留问题**
- **P1-R1**：V0-12 `crates/wb_app/src/ui/powers.rs:99` `V0_POWERS` 硬编码 12 项、未接 `content_hud`；8/12 非 V0 demo，`earthquake` 在 `powers.ron`/lang 均不存在（content 为 `quake`），`lightning` 应为 `lightning_storm`；`power_picker.rs:9` 直接使用。
- **P1-R2**：地形图集 `tools/art/lib/tiles.mjs:12-40` `BIOMES` 与 `assets/art/manifest.json:133 biome_order` 仍旧 26 序（0=deep_sea），而 `TerrainArt::tile_ref` 按新 `BIOME_KEYS` 算 `frame = biome*4+variant` → 逐群系帧错位（当前 app 未采样 `mesh.tiles`，潜伏；`real_assets` 不校验帧序）。
- **P2-R1**：`NON_UNDOABLE_POWER_IDS` 与 main `PowerMeta.undoable` 冲突（nuclear：投影 true/registry false；pause/undo/combo 反之）。
- **P2-R2**：lang 仅 12 条 `action.*`，6/25 intent、0/29 keymap 有名称，48/54 动作回退裸 id。
- **P2-R3**：`NameSource::name_en` 经 `LocBundle::get` 缺键时回落中文（latent，键集目前一致）。
- **P2-R4**：文档残留——`content/README.md:288` D-21 仍写 649500=139 文件；`bundle.rs:30-40` 仍写 8 条零重叠（实际 20 条含 V0 重叠）；`tiles.mjs` 注释误称新序；`content.rs` 单测夹具 `name_key` 用完整键。
- **P2-R5**：`bootstrap.rs:448,481` 仍 `rabbit`/`bird`（别名兼容，已登记）。
- **P2-R6**：`grove` 与 `grassland` 同色；`content_hud` 无真实 content 集成测试；`check_content` 正则 onboarding（P2-10 延后）。
- 已登记延后（不计新问题）：P2-6 forage 偏宽松、P2-7 神话状态表/化身、P2-10。

**是否达标**：**是**（r2 合并有效；无 P0，2 个 P1 为已登记的集成后续项）。建议：立 2 个 P1 后续任务（V0-12 接 `content_hud`/`ContentBundle`；地形图集重排 + `real_assets` 帧序断言）；P2-R1/R2/R4 随下轮批次处理；主进程注意 game 主工作树当时处于另一任务未提交 merge 冲突态（与本合并无关，推送前需收口）。

**证据**：`synthesis/qa/impl-review-content-alignment-r2.md` §0–§8；main `4f5525d`、合并 `b364a6e`、分支 `5cb57a0`；日志 `E:\rust\target-review-align2\{test-main,clippy-main,check_content}.log`。
