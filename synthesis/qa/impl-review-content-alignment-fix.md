# 内容对齐层修复 · 独立审校报告（任务 `review-content-alignment-fix`）

> 对象：`fix/content-alignment-fix @ f020b6e`（worktree `E:/新worldbox项目调查/game-worktrees/content-alignment-fix`；父提交 `96a9a4a`；未合）。
> 对照：`synthesis/qa/content-playability-review.md`（P0×4 / P1×12 / P2×10 原文）；声明自述 `docs/CONTENT_ALIGNMENT_FIX_REPORT.md`。
> 快照：fix 分支 `f020b6e`（工作树干净）；审校开始时 `game` main `5d1bc45`→`959afe4`，试合实验以 **main `959afe4`** 为基准；审校期间 main 仍在推进（随后观察到 `b26aa54`/`db4e4be` 与未提交合并态，与 `96a9a4a` 归属结论无关）。
> 只读约束：未改 fix 分支/main 任何源码、未合并、未做分支写操作；试合与 cherry-pick 实验在临时 detached worktree（已清理）内进行；构建用 `CARGO_TARGET_DIR='E:\rust\target-review-align'`。证据标记：**实测**＝给出命令/输出；**核对**＝程序化/逐项对照；**推演**＝静态代码阅读。

---

## 0. 结论摘要

**一句话**：**内容对齐本体质量高、P0×4 在"契约/数据/投影层"真实落地且分支自身全绿（fmt/clippy/59 组 1755 passed）；但分支基于已被 main 重置的 `96a9a4a`（含整条未合 `feat/i6-powers-handlers` 合并，+8653 行），其 §4「main 编译断点修复」针对的 `PowerHandler::apply/PowerHost/PowerShape` 契约在当前 main（V0-01 只读 `preview/resolve`）已不存在，且与在飞 `content-lang-pack` 在 `content/lang` 格式/键上直接冲突——不可按现状合并，需"剥离 96a9a4a + 保留内容对齐改动 + 解决 3 处集成冲突"后重放。**

| 维度 | 评分 | 简评 |
|---|---:|---|
| 内容对齐正确性（BIOME_KEYS / 物种别名 / V0 神力 / 内容数据） | 8.5 | 26 群系逐项同序、26 色逐行迁移正确、别名 31 条 canonical 全存在、101 物种名 101/101 对齐注释、onboarding v0_demo=8 精确、manifest 141 文件 SHA-256 全对 |
| 内容投影与 API 设计（ContentCatalog / projection / content_hud） | 7.5 | 纯数据投影、分层干净、查询 API 完整；但与 main V0-01 `ContentBundle` 视图双轨并存（字段近义异名），`power_info` zh 回退有 latent bug，未接任何真实 UI |
| 测试有效性 | 8.0 | content_pack 7 / content_alignment 6 / content_hud 2 / biome 2 / render 1 / app 1 均有实质断言；弱点：BIOME_BASE_COLORS 顺序测试仅 3 色抽检、投影回退路径无测、`implemented==12` 脆 |
| 与当前 main / 在飞分支兼容性 | 4.0 | **基线错误**：`96a9a4a` 不在 main 祖先链；直合 7 文件冲突 + 自动带入 8.6k 行 powers-handlers；cherry-pick 仍 6 处冲突；§4 host/session 改动与 main V0-01 契约相反；`content/lang` 与在飞 `content-lang-pack` add/add 且格式/键不同 |
| 文档与报告一致性 | 6.5 | 门禁数字全部复现；但"44 条别名"实为 31、"30 个映射"实为 29、`check_content` 并无 sha256 实算校验、"P1 9（含 2 项部分）"实为 5 项部分/约定/文档、8 个 content 文件 LF→CRLF 造成 ~2500 行噪声 |
| **总评** | **7.0 / 10** | **有条件通过（内容对齐可采纳）；不可按现状直接合并到 main**。建议按 §9 的"重放路径"拆分后合并 |

**问题计数（本次审校）：P0 × 4 / P1 × 5 / P2 × 10。**

**实跑门禁（fix 分支 `f020b6e`，实测）**

| 门禁 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all --check` | pass |
| Lint | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | pass（0 warning，1m32s） |
| 全量测试 | `cargo test --workspace --locked --offline` | **59 个 test 组 / 1755 passed / 0 failed / 12 ignored**（与报告一致） |
| 定向 | `-p wb_data --test content_pack` / `-p wb_sim --test content_alignment` | **7 passed / 6 passed** |
| 内容脚本 | `check_content.mjs` / `check_ron_balance.mjs` / `recompute_prey_of.mjs --check` / `check_batch2.mjs` | ok=true errors=0 warnings=45（27+8+9+1）；141 文件 698,026 B 0 failed；101 物种 142 边 0/0；OK 0/0 |
| 独立复核 | 自写 Python（不调作者脚本） | 26 群系序 == `BIOME_KEYS` == registry == lang zh/en 名；101 物种名 101/101 与头注释一致；别名 canonical 0 缺失；legacy 45 = 15 同名 + 29 别名 + 1 无对应；manifest 141 条 bytes/sha256 全对（仅 manifest 自条目 TBD）；origin_myths 8 条 deity/race 全部有效 |

---

## 1. 逐条核对：P0 × 4（审校原文 → 声明 → 证据 → 判定）

| 审校 ID | 分支声明 | 实测/核对证据 | 判定 |
|---|---|---|---|
| **CP-P0-01** 生境索引错位 | 已修：`wb_core::biome::BIOME_KEYS` 唯一权威；`wb_render::BIOME_BASE_COLORS` 重排；`wb_app::DemoWorld`/atlas 用规范 id；`wb_world` 重导出；测试 4 处 | `crates/wb_core/src/biome.rs`（260 行，`BIOME_KEYS`/`ids`/`biome_key`/`biome_index`/`BIOME_NAMES_ZH/EN`）；`content/biomes.ron` 26 条与 `BIOME_KEYS` **逐项相等**、`registry.biomes` 相等、lang `biome.*.name` 与 `BIOME_NAMES_ZH/EN` **0 失配**（脚本核对）；`wb_render/src/tiles.rs` 26 行新色已逐行对迁移表核对一致（rocky←wasteland、meadow←meadow、forest←temperate_forest、plateau←hills、alpine←alpine、volcano←volcanic、shallow/deep/reef/stream/river/falls/pond/lake/ice/swamp 均正确；新增 grassland/grove/stream/falls/pond 合理；旧 snow_peak 色弃用、rainforest 取旧 boreal 色）；`wb_app/src/lib.rs:249-265` 用 `wb_core::biome::ids::*`；`wb_render/atlas/registry.rs:942-946` 迭代 `BIOME_KEYS`；`wb_world/gen/biomes.rs` re-export。全仓 grep 无旧 26 序残留（`wb_app`/`wb_render`/`wb_headless` 无旧数字下标）。 | **已修（渲染/数据层）**；资产侧 `i6-real-assets-a1-extra@2168c9c` 仍旧序（manifest `biome_order` 首项 `deep_sea`、`species_map` 45 旧 id）→ 端到端未闭合（报告 §6 已列，属 `extra` 任务） |
| **CP-P0-02** 物种 id 三源分裂 | 已修：content 101 id 权威 + `SPECIES_ALIASES`（声称 44 条）+ `LEGACY_SPECIES_WITHOUT_CONTENT=["slime_green"]` + `V0_SPECIES_IDS` 9 项 | `crates/wb_api/src/content.rs`：**实测 31 条别名**（29 旧资产 + `rabbit→hare` + `bird→swallow`）；脚本核对：canonical 全部在 content 101、legacy 不与 content 撞名、无重复 legacy；旧样例 `crates/wb_data/data/creatures` 45 个非模板 id：15 直接同名命中、29 经别名命中、1（`slime_green`）显式无对应；`V0_SPECIES_IDS` 9 项全存在；与在飞 `feat/v0-06-fauna-behavior@f22ed2c` 一致：其 `species.rs` 内置 `deer/wolf/hare/swallow/fish/sheep/boar/dragon`，`v005.rs` 显式 `"hare"\|"rabbit"`、`"swallow"\|"bird"`（与别名表完全一致）。**但**：main `wb_sim/src/session/bootstrap.rs:412-514`（V0-05 已合 main `5d1bc45`）仍用 `"rabbit"`/`"bird"` 与超集栖息地，本分支未改（别名表只做解析兼容）；资产分支仍 45 旧 id。 | **已修（契约+别名表）**；V0-05/资产消费方对齐留后续（报告 §6 已列）。文档计数错误见 P1-4 |
| **CP-P0-03** V0 神力口径不一致 | 已修：`wb_sim::powers::V0_DEMO_POWER_IDS` 8 项 = `fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake`；`onboarding.ron` `v0_demo` 17→8；测试 + `check_content` 断言 | 实测 `onboarding.ron` 52 tooltip 中 `v0_demo=true` 集合 == 上述 8 项（`content_alignment.rs::p0_03` 与 `check_content` 均过）；`lightning`/`spawn_herd`/`volcano`/`tsunami`/`spawn_tribe`/`spawn_tree`/`spawn_building`/`summon_myth`/`harm`/`fund`/`mediate`/`undo` 均 false。**但**：常量与 `v0_demo_ids()` 位于 `crates/wb_sim/src/powers/registry.rs`（96a9a4a 线；main 无 `wb_sim::powers`，见 P0-3）；`docs/V0_PLAYABLE_SLICE.md` V0-P08/V0-07 仍写「闪电/投放兽/`spawn_herd`」；main `crates/wb_headless/scenarios/v0_slice.ron:60,69,110` 仍用 `power: "lightning"`（非 `lightning_storm`）。 | **内容侧已修**；文档/场景未同步（P1-2），常量落点需移植（P0-3） |
| **CP-P0-04** 内容投影缺口 | 已修：`wb_api::content::ContentCatalog`（`SpeciesInfo`/`PowerInfo`/`BiomeInfo`/`ActionInfo`）+ `wb_data::projection::{build_catalog,load_content_catalog,read_content_pack_dir}` + `wb_data::onboarding::parse_onboarding`（`ron::Value` 全量）+ `wb_data::schema::lang::LangPack` + `wb_app::content_hud` | 实测 `load_content_catalog(content/)`：物种 101 / 神力 52 / 群系 26 / 动作 ≥54（intents 25 + keymap 29）；`SpeciesInfo` 含 diet/prey_of/habitat/habitat_ids/lod/locomotion×4/myth_tier/sapience/tags/v0；`PowerInfo` 含 name/desc/tip/icon/category(6)/group/scope/danger/cooldown/cost/radius/strength/params/enabled/undoable/v0_demo/kind/tags；`BiomeInfo` 含 index/id/name/forage/tags；`content_hud` 提供 6 分类分组/tooltip/V0 工具栏/物种摘要（含别名）/群系/动作/fauna 标签；`onboarding.ron` 全量解析 52/29/12/50/20/12；`read_dir` 新增 `lang`/`state_tables` 桶（W-UNKNOWN-FILE 保持 7）。**缺陷/风险**：① `projection.rs:power_info` zh 回退 bug（P1-3）；② 与 main V0-01 `ContentBundle` 视图双轨（P1-1）；③ `content/lang` 与在飞 `content-lang-pack` 冲突（P0-4）；④ `content_hud` 未接任何 UI（main `wb_app/main.rs` 与在飞 `v0-12` 均未用）。 | **已修（投影层）**；消费方接线与 API 收敛留后续 |

---

## 2. 逐条核对：P1 × 9 / P2 × 7（声明项）

| 审校 ID | 分支处置 | 核对结果 |
|---|---|---|
| P1-01 名称表 | 新增 `content/lang/{zh_cn,en}.ron`（各 414 键：creature 101 / biome 26 / power 52×3 / item 16 / bld·tech·job 12 each / weather 13 / action 54 / blessing 12） | **部分成立**：zh 物种名 101/101 与头注释一致、群系名与 `wb_core` 一致、power name/desc/tip 52/52 齐全；en 物种名为 id title-case 骨架（报告已声明）。**但与在飞 `content-lang-pack` 格式/键冲突（P0-4）**；缺 power `warn`(28) 与 `action` 键命名分歧 |
| P1-02 biome→动物 | 不建 `biome_fauna.ron`；`ContentCatalog::fauna_for_biome(index)` 由 `habitat` 反推（按物种 id 升序） | **成立**：`content_alignment.rs` 断言 forest 含 deer/wolf/person；`content_hud::fauna_labels_for_biome`。V0-05 尚未消费（后续） |
| P1-03 编年史模板 | `chronicle_templates.ron` 8→20（+12 V0 键，`kind` 对齐 `EventKind`，`args` 与占位符对应） | **成立**（实测 20 条、8 个 V0 键存在）；但 `content` 8 条旧键与 V0-17 内置 59 条仍零重叠（旧问题，V0-17 主表已合 main；`content_alignment` 仅测 V0 键存在） |
| P1-04 神话状态表 | 新增 `content/state_tables/sm_dragon.ron`（9 `StateDef` + `terminal: ["Despawn"]`）；其余 22 张留 C1 | **部分**（如实声明）：`sm_dragon` 9 状态存在；`myths.ron` 的 `red_dragon`/`storm_avatar` 未收口；`wb_data` 无 `StateTableDef` schema（`state_tables` 仅入源哈希） |
| P1-05 lore 悬空 | `deities.avatar_species` 3 处改 `None`；`origin_myths` +2（`origin_starfall`/`origin_deep_sleeper`，deity/races 均有效，实测）；`check_content` 增 deities/races/myths 引用检查；faiths.shrine 9 座降为 warning | **部分**（如实声明）：deities 引用闭合（以"去化身"换闭合，P2-7）；races.origin_myth 8/8 闭合；shrine 9 座仍 warning；`buildings/tech/jobs/recipes` 悬空未动 |
| P1-06 动态 tag | 仅 README D-17 约定（young/pack_mate/flammable/immune_plague 派生规则），求值器注入留 C1；27 条 `W-RULE-NO-SUBJECT-TAG` 保留 | **约定+文档**（非代码修复，如实） |
| P1-07 forage 覆盖 | 26 群系 forage 扩展；`check_content` 增 forage↔diet（zero=0, gaps=0）；`content_alignment`/`content_pack` 断言 | **成立**（实测 zero=0 gaps=0）；但扩展偏宽松（P2-6） |
| P1-09 扩展域 schema | 新增 `LangPack`、`OnboardingLite`（ron::Value 全量）、`SourceSet.{lang,state_tables}`；其余扩展域留 C1 | **部分**（如实声明）；`OnboardingLite` 仅抽子集（warn/help 正文等未建模） |
| P1-11 V0 LOD 语义 | README D-20 写明例外；`SpeciesInfo.lod_class` 已投影 | **文档**（如实） |
| P2-01 计数 | README/creatures README 更新（142 边、101 lineage、23 state_tables、141 文件 698,026 B、lore_total 136） | **成立**（实测数字一致）；README §11 "44 个旧 id" 错（P1-4） |
| P2-02 manifest sha256 | `build_manifest.mjs` 实算 140 文件 SHA-256，manifest 自条目 TBD | **成立**（实测 141 条、140 条 sha 全对、bytes 全对、total 698,026 对、141 个 .ron 对） |
| P2-03 命名 | dragon 注释/zh 名改「赤龙」；vulture 保留；grain_mother 跨域注明 | **部分**（如实）：`35_dragon.ron` 头注释与 lang zh 均为赤龙；但 `content-lang-pack` 仍「恶龙」、`myths.ron` 未改 |
| P2-04 hydra | 保持 Hero+tier2，README 说明 | **说明项**（如实） |
| P2-06 onboarding 解析 | `ron::Value` 全量解析（语法/类型错误 `Err`，2 单测） | **成立**（实测真实文件 52/29/12/50/20/12） |
| P2-08 bless 约定 | README §11 写 blessing_id 顺序=文件顺序；scope 保持 | **约定**（如实） |
| P2-10 三源神力 | `content_alignment.rs::p2_10`（52 条 POWER_DEFS ↔ powers.ron ↔ onboarding tooltip 逐项）+ `check_content` 冷却/分类/名/图标 | **成立**（在 96a9a4a 线上实测通过）；依赖 `wb_sim::powers`（P0-3） |

**未做项（如实登记，与审校原分类一致）**：P1-08（资产）、P1-10（batch3 图鉴）、P1-12（registry addendum 在飞）、P2-05（lore 子集）、P2-07（batch1 11 id 对账）、P2-09（规则重排）。

**报告计数偏差**：报告 §0 称 P1「9（含 2 项部分）」，实际为 **5 项部分/约定/文档**（P1-04、P1-05、P1-06、P1-09、P1-11）；P2「7」中 P2-03 为部分、P2-04/P2-08 为说明/约定——与自述口径可接受，但"含 2 项部分"表述失实（P1-4）。

---

## 3. 兼容风险专项（本次审校重点）

### 3.1 基线错误：`96a9a4a` 不是 main 祖先（P0-1）

- **实测**：`git merge-base --is-ancestor 96a9a4a main` → **NO**；`git merge-base f020b6e main` = `1f5be7e`。
- main reflog（`git reflog show main`）：`1f5be7e → 96a9a4a (merge feat/i6-powers-handlers) → reset 1f5be7e → b0eeaf6 (V0-01) → 9a12f0e → 195a3c5 → a84e261 → 5d1bc45 (V0-05) → 959afe4 (V0-17)`（审校期间继续推进到 `b26aa54`/`db4e4be`）。即：主进程曾把 `feat/i6-powers-handlers` 合到 main（96a9a4a），随后 **reset 回 1f5be7e** 并让 main 沿 V0-01 等推进；powers-handlers 在 `feat/i6-powers-handlers@115a053` 按 V0-01 只读契约重做。
- `fix/content-alignment-fix` 基于 `96a9a4a` 创建，因此其树相对 merge-base `1f5be7e` 含 **整条 powers-handlers 合并**：`git diff --stat 1f5be7e..96a9a4a` = 15 文件 **+8653 行**（`wb_api/{power(+716),command(+880),codec,lib,view}.rs`、`wb_sim/src/powers/*` 7 文件、`wb_headless/tests/powers_world_hash.rs`、`docs/I6_POWERS_HANDLERS_REPORT.md`）。
- **试合实验**（临时 detached worktree @ main `959afe4`）：
  - `git merge --no-commit --no-ff f020b6e` → **7 个冲突文件**：`crates/wb_api/src/{power,command,content,lib,view}.rs`、`crates/wb_sim/src/session/host.rs`、`crates/wb_sim/tests/session_root.rs`；且自动合并会带入 `crates/wb_sim/src/powers/*`（`wb_sim/src/lib.rs` 自动合出 `pub mod powers` 与重导出）、`wb_api/src/codec.rs`、`powers_world_hash.rs`。
  - `git cherry-pick --no-commit f020b6e`（只重放修复提交本身）→ 仍 **6 处冲突**：`wb_api/src/content.rs`（双方都在文件尾追加：main V0-01 `ContentBundle` 视图 vs 本分支别名+`ContentCatalog`）、`wb_sim/src/lib.rs`（`pub use powers::…V0_DEMO_POWER_IDS`）、`wb_sim/src/powers/{mod,registry}.rs`（modify/delete：main 无此目录）、`wb_sim/src/session/host.rs`、`wb_sim/tests/session_root.rs`。
- **结论**：直接 merge 会把已被 main 重置的 powers-handlers 旧实现（旧 `PowerHandler` 契约）重新塞回 main，与 V0-01 语义冲突；即使 cherry-pick 也需人工剥离 §4 改动。

### 3.2 §4「main 编译断点修复」与 main V0-01 契约相反（P0-2）

- **main（`959afe4`，实测）**：`crates/wb_api/src/power.rs:169-201` 的 `PowerHandler` 仅 `preview(&dyn WorldView,&PowerOp)->PowerPreview` 与 `resolve(...)->Result<Resolution,RefuseReason>`；`PowerPreview { tick, revision }`；`Resolution`/`PowerEffects` 均为 unit struct；写路径是 `wb_sim/src/session/host.rs:1285-1316` 的本地 `pub trait PowerHost { fn apply_power(&self, op, tick) -> Receipt }`；`session_root.rs:333-370` 断言 `resolve(...) == Ok(Resolution)` + `PowerHost::apply_power`。
- **fix 分支（`f020b6e`）**：`session/host.rs:1125-1200` 改为 `preview` 返回 `PowerPreview { bbox, hit_circle, affected_est, legal, refuse, stale, tick, revision }`、`resolve` 返回 `Resolution { effects, center, radius, shape, cells, terrain_ops, … }`、`apply(&self, &mut dyn PowerHost, …)`；`session_root.rs` 新增 `StubHost` 实现 `wb_api::power::PowerHost`（`view/tick/revision/execute/record_refused`）。这些类型（`PowerHost`、`PowerShape`、完整 `PowerPreview`/`Resolution`）**在 main 不存在**，只在 96a9a4a 与重做的 `feat/i6-powers-handlers@115a053` 存在——且 115a053 已自带 `host.rs` 实现（`115a053:crates/wb_sim/src/session/host.rs:1126+`）与 `session_root` 适配。
- `session/systems.rs` 的 `SimSystem: Send + Sync` 在 main 上不必要（main 的 `PowerHandler` 无 `apply`，`SimSession` 不被要求 `Sync`）；main 唯一自定义系统 `CounterSystem`（`session_root.rs:555`）恰好是 `Sync`，暂不会炸，但属无谓契约收紧；`tick.rs` 的 `PowerEffects::default()` 无害。
- **结论**：§4 改动属于**已废弃线**，合并时**应整体丢弃**（`host.rs`/`systems.rs`/`tick.rs`/`session_root.rs`），由 `115a053`（或后续 powers 合并）承担。

### 3.3 `wb_sim::powers` 依赖（P0-3）

- `crates/wb_sim/tests/content_alignment.rs` 顶部 `use wb_sim::powers::{POWER_COUNT, POWER_DEFS, PowerRegistry, PowerStatus, V0_DEMO_POWER_IDS}`，`p0_03_*`、`p2_10_*` 依赖它；`V0_DEMO_POWER_IDS`/`v0_demo_ids()` 加在 `crates/wb_sim/src/powers/registry.rs`（1675→1700 行）与 `powers/mod.rs`、`wb_sim/src/lib.rs` 重导出。main 无 `wb_sim::powers` → cherry-pick 后这两测试无法编译。
- **可移植性核对**：`115a053:crates/wb_sim/src/powers/registry.rs` 有 `PowerMeta{id,name_zh,category,base_radius,max_radius,default_strength,cost_faith,cooldown_ticks,params,status,undoable,enabled,…}`、`ParamMeta{name,min,max,default}`、`PowerCategory::name()`、`by_name`/`meta`/`implemented_ids`，`POWER_COUNT` 位于 1483-1484、`placeholder_ids` 1606-1612（与本分支补丁上下文一致），12 个已实现 handler 集合相同。→ `V0_DEMO_POWER_IDS` + `v0_demo_ids()` + `lib.rs` 重导出可**原样移植**到 115a053。
- **建议**：把 `V0_DEMO_POWER_IDS` 随 powers-handlers（115a053）合并；`content_alignment.rs` 的 P0-03/P2-10 在 powers 合入前以 `#[cfg(feature = …)]`/移入 powers 分支或改为只测 `onboarding` + `wb_data`；其余 4 个测试（P0-01/02/04、P1 一致性）不依赖 powers，可直接落 main。

### 3.4 `content/lang` 与在飞 `content-lang-pack` 直接冲突（P0-4）

- 在飞 worktree `game-worktrees/content-lang-pack`（HEAD `9a12f0e`，**未提交**：`content/lang/` 未跟踪 + `crates/wb_data/src/loc.rs`、`tests/lang_pack.rs` 新增 + `load.rs/lib.rs/validate.rs/wb_mod/overlay.rs` 修改）也在落 `content/lang/zh_cn.ron` + `en.ron`。两者实测对比：

| 项 | fix 分支（本审校对象） | content-lang-pack（在飞） |
|---|---|---|
| 顶层类型 | `LangPack(locale, entries)`（`wb_data::schema::lang`） | `LocTable(locale, entries)`（`wb_data::loc`） |
| 键数 | 414 ×2 | ≈1382 ×2（含 ui/help/toast/log/error/status/reason/chron 等） |
| 公共键 | 336 | 336（其中 7 个值不同：`creature.dragon.name` 赤龙/恶龙、`item.{cloth,coin,hide,ingot,stone,wood}.name` 译名不同） |
| 动作键 | `action.<id>.name`（54：intents 25 + keymap 29） | `action.<key>`（12，游戏行为） |
| 建筑键 | `bld.<id>.name`（12） | `building.<id>.name`（12；`bld.` 由 loader 映射） |
| 神力 warn | 无（156 = 52×3） | 有（184 = 52×3 + 28 warn） |
| 回退/校验 | 无（`LangPack::get`） | `LocBundle` 回退链 + `E-LOC-MISSING/PLACEHOLDER/DUP-KEY` 校验 + 进 `Loaded.loc` |

- **后果**：两分支合并时 `content/lang/{zh_cn,en}.ron` 为 add/add 冲突、`wb_data/src/load.rs` 的 `SourceSet.lang` 同位置冲突、`schema/lang.rs` vs `loc.rs` 双 schema；若 `content-lang-pack` 胜出，本分支 `projection::parse_lang_pack` 解析 `LocTable` 失败 → 静默回退（`deer.name_zh` 变 `"deer"`），`content_pack`/`content_alignment` 测试失败；反之 `content-lang-pack` 的 `LocTable` 解析 `LangPack` 失败。**必须二选一或让 `projection` 改读 `LocBundle`**。建议：以 `content-lang-pack` 的 `LocTable/LocBundle` 为唯一语言层（键更全、带校验与回退），本分支 `projection` 改为从 `LocBundle` 取名（`power.<id>.desc/tip`、`action.<id>.name` 需按 LocTable 键规范适配或由 lang-pack 补 alias 键），并统一 dragon=赤龙。
- 另：`content-lang-pack` 是未提交 WIP；若主进程先合本分支再合它，同样要按上表重放。

### 3.5 与 V0-05 / V0-06 / 资产分支的对齐

- **V0-05（已合 main `5d1bc45`）**：`crates/wb_sim/src/session/bootstrap.rs:412-514` 仍 `"rabbit"`/`"bird"`，栖息地为 content 超集（deer 含 GRASSLAND/SAVANNA/PINE/TUNDRA/PLATEAU/SWAMP；wolf 含 MEADOW/GRASSLAND/BADLANDS/PLATEAU 等）；本分支未改此文件（不在其基线）。别名表让 `ContentCatalog::species_resolved("rabbit")` 命中 `hare`，但 V0-05 `InitialFauna` 的 key 仍是旧 id，需 V0-06 的 `v005.rs` 适配或后续改 bootstrap。
- **V0-06（`feat/v0-06-fauna-behavior@f22ed2c`，工作树有未提交 WIP）**：已用 content 规范 id `hare`/`swallow` 并保留 `rabbit`/`bird` 别名 → **与别名表一致**；其 `FaunaSpeciesTable::from_content_species` 的输入源待与 `ContentCatalog`/`ContentBundle` 对齐。
- **V0-04（`feat/v0-04-content-bundle@9abccab`）**：其 `wb_sim/src/content/bundle.rs` 的 `ContentBundle` 视图仍是 V0-01 的 5 字段 `SpeciesView`（无 diet/habitat）、`PowerDefView` 无 name/desc/icon/params；与本分支 `ContentCatalog` 平行（见 P1-1）。
- **V0-12（`feat/v0-12-hud-panels@1bf13e7`）**：`crates/wb_app/src/ui/powers.rs` 仍硬编码 `V0_POWERS` 与 `t("power.rain.name")`；未消费 `content_hud`/`ContentCatalog`。
- **资产（`feat/i6-real-assets-a1-extra@2168c9c`）**：`assets/art/manifest.json` 的 `biome_order` 首项仍 `deep_sea`（旧 26 序）、`species_map` 仍 45 旧 id → 本分支报告 §1.1/§1.2 的迁移表/别名表尚未被消费（报告 §6 已列）。
- **main 测试金值**：main 测试不 golden `content/` 目录哈希（`content_pack.rs` 为唯一读取者；`full_stack` 的 `content_hash` 是 worldgen 内容哈希），content 改动不会破坏 main 金值（推演 + grep）。

---

## 4. `BIOME_KEYS` / 物种别名专项核对结果

1. **26 群系顺序**：`wb_core::biome::BIOME_KEYS` == `content/biomes.ron` 26 条 == `content/registry.ron biomes` == `wb_world::gen::BIOME_KEYS`（re-export）== `wb_render::biome_key(i)` == `wb_app` DemoWorld/atlas 帧序 == `content/lang/{zh_cn,en}.ron` 的 `biome.<id>.name` 顺序（26/26，0 失配）。**权威链成立**。
2. **localization 用谁**：`wb_core::biome::BIOME_NAMES_ZH/EN` 提供编译期回退名，`content/lang/*.ron` 为显示名真源（实测 26/26 与 `BIOME_NAMES_*` 相同）；`wb_data::projection` 优先 lang、缺省回退 `wb_core`；`content_hud::biome_label` → `ContentCatalog::biome_name` → `wb_core` 回退。
3. **asset 映射用谁**：渲染侧 `wb_render::BIOME_BASE_COLORS` 按 `BIOME_KEYS` 下标（26 行已核对）；`wb_render::atlas::registry::IconSources::placeholder` 迭代 `BIOME_KEYS` 生成 26 个 `icon_biome_*`；**真实像素资产**（`i6-real-assets-a1-extra`）仍是旧序旧 id，待按报告迁移表重排/重绘（不在本分支）。
4. **物种别名表**：31 条（29 旧资产 + 2 V0）；`canonical_species_id` 对未知 id 原样返回；`ContentCatalog::species_resolved` 应用别名；`V0_SPECIES_IDS` 9 项。与 `v0-06` 的 `rabbit→hare`、`bird→swallow` 一致。**语义近似风险**见 P2-1。
5. **文档计数**：`SPECIES_ALIASES` 文档/报告/README 写"44 条/44 个旧 id"，实测 **31 条**（29+2）；"旧样例 45 id 中 30 个映射"实为 **29 映射 + 15 同名 + 1 无对应**（P1-4）。

---

## 5. 测试有效性

| 测试 | 位置 | 有效性评价 |
|---|---|---|
| `wb_core::biome` ×2 | `crates/wb_core/src/biome.rs` | 好：key 唯一、双向映射、26 对常量逐项、zh/en 名抽查 |
| `wb_render` 规范序回归 ×1 | `crates/wb_render/src/tiles.rs:1242` | 中：验 `biome_key/index` 双向（trivially true）+ 3 色语义抽查（rocky 暖、deep 蓝、grass 绿）+ 0/17 不等 + 越界取模；**未逐行核对 26 行颜色与 key 对应**（行交换 forest/pine 或 savanna/desert 不报错）→ P2-2 |
| `wb_app::t0_app_demo_biomes_use_canonical_ids` | `crates/wb_app/src/lib.rs:701` | 好：遍历 DemoWorld 全图断言 biome 只能取 5 个规范 id 且 key 匹配；图集 26 帧均值 ≈ `biome_base_color(i)`（±8） |
| `content_pack` ×7 | `crates/wb_data/tests/content_pack.rs` | 好：真实加载 0 error；群系序 == `BIOME_KEYS` == registry；Catalog 101/52/26/≥54 + 名称/diet/habitat/别名；别名表 canonical 存在 + 旧样例目录 45 id 全映射；onboarding 52/29/12/50/20/12 + v0 8 + lang 解析 + sm_dragon 9 + chronicle 键。**缺**：投影回退路径、en 文本质量、manifest 校验（靠 node） |
| `content_alignment` ×6 | `crates/wb_sim/tests/content_alignment.rs` | 好：P0-01 序、P0-02 别名（含 45 旧样例）、P0-03 `implemented==12` 与 onboarding v0 集合、P0-04 Catalog 全字段/别名/fauna、P2-10 三源逐项（52 条半径/强度/信仰/冷却/参数/name_zh/category/icon）、P1-03/04/05/07 一致性。**弱**：`implemented==expected12` 与 handler 集合硬绑（后续加 handler 即红）；依赖 `wb_sim::powers`（P0-3） |
| `content_hud` ×2 | `crates/wb_app/src/content_hud.rs` | 中：用样例 Catalog 测分组/tooltip/V0 工具栏/物种摘要/别名/群系/动作/fauna；无真实 content 的 HUD 集成测试（由 `content_alignment` 覆盖 Catalog 侧） |
| `wb_data` 单测 ×3 | `onboarding.rs` ×2、`projection.rs` ×1 | 中：onboarding 正常/畸形解析；`q12_centi` 舍入；**未测 `power_info`/`species_info` 回退分支**（掩盖 P1-3） |

---

## 6. API / 分层 / 可维护性

- **好**：`wb_core::biome` 零依赖、const、带文档与测试；`wb_render`/`wb_app` 只依赖 `wb_core::biome`（`wb_app`/`wb_render` 已有 `wb_core` 依赖，未新增依赖）；`wb_data::projection` 仅用既有 `wb_api`/`wb_core`/`ron` 依赖，分层未越界；`wb_app::content_hud` 不依赖 `wb_data`（宿主注入 `ContentCatalog`）；`wb_api::content` 纯数据、无 I/O。
- **双投影 API（P1-1）**：main V0-01 已有 `ContentBundle` 视图（`PowerDefView`/`PowerParamView`/`SpeciesView`/`BiomeView`/`ChronicleTemplateView`），本分支再加 `ContentCatalog` 视图（`PowerInfo`/`PowerParamInfo`/`SpeciesInfo`/`BiomeInfo`/`ActionInfo`）与 `wb_data::projection::load_content_catalog`；V0-04 的 `wb_sim::content::build_bundle` 是第三条路径。三处字段近义异名（`default_radius` vs `base_radius`、`kind: u8` vs `kind: String`、`name_key: String` vs `LocaleKey`）。违反"单一内容门面"，V0-06/V0-12 接入时会出现两套查询 API。建议：把 diet/prey_of/habitat/lod/locomotion/myth_tier、power name/desc/tip/icon/category6/params/enabled/undoable/v0_demo、biome forage 扩进 `ContentBundle` 视图，`ContentCatalog` 作为由 `ContentBundle` 派生的 UI 便捷层（或直接合并）；`wb_data::projection` 改为消费 bundle/共用 `Loaded`。
- **重复/硬编码**：`PowerInfo.undoable` 硬编码 `!matches!(id, "pause_step_speed"|"undo"|"combo")`（115a053 `PowerMeta.undoable` 已有权威值）；`enabled` 同时看 tooltip `enabled_default` 与 `optional_disabled` tag；`species_tooltip` 缺 `lod_class` 回退 `"Individual"` 任意；`BIOME_NAMES_ZH/EN` 与 lang 文件、`content/biomes.ron`、`registry.biomes` 为 4 份同步拷贝（测试/脚本保证一致，属可接受的"测试强制的单一真源"）。
- **`wb_sim` 契约改动**：`SimSystem: Send + Sync`、host/tick/session_root 改动属旧契约，见 P0-2。
- **CRLF（P1-5）**：8 个 content 文件被整体转为 CRLF（`biomes.ron`、`onboarding.ron`、`README.md`、`creatures/README.md`、`chronicle_templates.ron`、`deities.ron`、`origin_myths.ron`、`35_dragon.ron`、`15_hydra.ron`；`15_hydra.ron` 零实质改动），无 `.gitattributes`；`git diff` 行数：`onboarding.ron` 889/889（实质 32 行）、`biomes.ron` 268/268（实质 40 行）、`README.md` 414/396（实质 50 行）。会与任何同时改这些文件的在飞分支冲突并污染 blame。

---

## 7. 文档与报告一致性

- **数字可复现**：59 组/1755/0、content_pack 7、content_alignment 6、warnings 45、141 文件 698,026 B、142 prey 边、101 lineage、20 chronicle、8 origin_myths、sm_dragon 9、onboarding v0_demo 8 —— 全部实测复现。
- **失实/偏差**：
  1. "44 条/44 个旧 id" → 实为 31 条（报告 §1.2、`content.rs:99` 文档、README §11）。
  2. "旧样例 45 id 中 30 个映射" → 实为 29 映射 + 15 同名 + 1 无对应。
  3. README §11 称 `check_content.mjs` 增 "sha256 清单检查" → 实际 `check_content.mjs:1542-1547` 只查 `sha256` 为字符串，实算在 `build_manifest.mjs`（P2-02 仍成立）。
  4. 报告 §0 "P1 9（含 2 项部分）" → 实为 5 项部分/约定/文档（P1-04/05/06/09/11）。
  5. 报告 §4 把 `96a9a4a` 称作 "main 集成断点" → 该提交已被 main 重置，不在当前 main（§3.1）。
  6. 报告未提及在飞 `content-lang-pack`（同文件冲突）。
- 报告 §1.1 迁移表与 §1.2 别名表清晰、可直接供 `i6-real-assets-a1-extra` 消费（但条数需更正）。

---

## 8. 问题清单

### P0（合并前必须解决）

| ID | 问题 | 证据 | 建议修法 |
|---|---|---|---|
| **P0-1** | 基线错误：基于已被 main 重置的 `96a9a4a`，分支含整条未合 `feat/i6-powers-handlers`（+8653 行）；直合 main 7 文件冲突并带入旧 powers 实现；cherry-pick 仍 6 处冲突 | `git merge-base --is-ancestor 96a9a4a main` = NO；merge-base=`1f5be7e`；`git diff --stat 1f5be7e..96a9a4a` 15 文件 +8653；试合 main `959afe4` 冲突 7 文件；cherry-pick 冲突 6 文件 | **不要 merge 分支**；把内容对齐改动（content/**、wb_core/biome.rs、wb_api content 追加、wb_data projection/onboarding/lang、wb_app content_hud+lib、wb_render tiles/atlas/lib、wb_world biomes、tests、docs）重放到 main（或 main + 115a053）；丢弃 `wb_sim/src/powers/*`、`wb_api/{power,command,codec,view,lib}.rs`、`docs/I6_POWERS_HANDLERS_REPORT.md` 的 96a9a4a 部分 |
| **P0-2** | §4「main 编译断点修复」针对旧契约（`PowerHandler::apply`/`PowerHost`/`PowerShape`/完整 `PowerPreview`/`Resolution`），与 main V0-01 只读 `PowerHandler` 相反；`SimSystem: Send + Sync` 在 main 不必要 | main `wb_api/src/power.rs:169-201`、`wb_sim/src/session/host.rs:1267-1316`、`session_root.rs:333-370`；fix `session/host.rs:1125-1200`、`session_root.rs` `StubHost`；115a053 已自带正确实现 | 丢弃 fix 对 `wb_sim/src/session/{host,systems,tick}.rs` 与 `wb_sim/tests/session_root.rs` 的改动；若需 powers 集成以 `115a053` 为准 |
| **P0-3** | `content_alignment.rs` 的 `p0_03_*`/`p2_10_*` 与 `V0_DEMO_POWER_IDS`/`v0_demo_ids()` 依赖 main 不存在的 `wb_sim::powers` | `crates/wb_sim/tests/content_alignment.rs:21`；`wb_sim/src/powers/registry.rs:1486-1503,1622-1628`；main 无 `crates/wb_sim/src/powers/` | 将 `V0_DEMO_POWER_IDS`+`v0_demo_ids()`+`lib.rs` 重导出移植到 `feat/i6-powers-handlers@115a053`（上下文/API 匹配）；powers 合入前 content_alignment 仅保留不依赖 powers 的 4 项（P0-01/02/04、P1 一致性），或把 2 项随 powers 分支走 |
| **P0-4** | `content/lang/{zh_cn,en}.ron` 与在飞 `content-lang-pack` add/add 冲突：顶层类型 `LangPack` vs `LocTable`、键 414 vs ≈1382、`action.<id>.name` vs `action.<key>`、`bld.` vs `building.`、dragon 赤龙 vs 恶龙；`load.rs` `SourceSet.lang` 同点冲突 | worktree `content-lang-pack` 未提交 `content/lang/*` + `wb_data/src/loc.rs`；脚本比对（336 公共键、7 值不同、键前缀差异）；`projection::parse_lang_pack` 读 `LocTable` 会失败 | 主进程裁决单一语言层：建议采 `content-lang-pack` 的 `LocTable/LocBundle`（更全、带校验/回退/进 `Loaded`），本分支 `projection` 改读 `LocBundle` 并适配键（`power.*.{name,desc,tip}`、`action.*`、`building.*`）；统一 dragon=赤龙；删除本分支 `schema/lang.rs` 与 414 键文件 |

### P1（合并/集成时处理）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-1** | `wb_api::content` 双投影 API 并存（V0-01 `ContentBundle` 视图 vs 本分支 `ContentCatalog` 视图）+ 三构建路径（`build_bundle` / `load_content_catalog` / 手工）；字段近义异名 | main `content.rs:200-330` vs fix `content.rs:300-560`；`v0-04` `bundle.rs`；`v0-12` 未消费 | 扩 `ContentBundle` 视图字段并由其派生 `ContentCatalog`（或合并为一套）；V0-06/V0-12 接入前定稿；`wb_data::projection` 复用 `Loaded`/`LocBundle` |
| **P1-2** | P0-03/P0-02/P0-04 未全链闭合：V0 文档/场景仍 `lightning`/`spawn_herd`；V0-05 bootstrap 仍 `rabbit`/`bird` + 超集栖息地；`content_hud` 未接 UI；资产仍旧序旧 id | `V0_PLAYABLE_SLICE.md:41,492`；main `wb_headless/scenarios/v0_slice.ron:60,69,110`；main `bootstrap.rs:412-514`；`i6-real-assets-a1-extra` manifest | 同步 `V0_PLAYABLE_SLICE.md` V0-P08/V0-07（雷暴/落雷；投放兽延后）与 `v0_slice.ron`（`lightning`→`lightning_storm`）；V0-05 改消费 `ContentCatalog`/规范 id；V0-12 接 `content_hud`；资产按报告迁移表对齐 |
| **P1-3** | `projection.rs::power_info` 中文回退 bug（latent）：`name_zh` 回退查 `lang_en` 的 `power.<id>.name`；`desc_zh`/`tip_zh` 回退查不存在的 `power.<id>.desc_zh`/`tip_zh`（lang 实为 `.desc`/`.tip`） | `crates/wb_data/src/projection.rs:243-283`；`content/lang/zh_cn.ron` 键为 `power.<id>.{name,desc,tip}` | `pick` 改按语言显式传 `LangPack` 与 key 后缀（`.name`/`.desc`/`.tip`），补回退单测（构造空 tooltip 的 catalog） |
| **P1-4** | 文档/报告计数失实：44 条别名实为 31；"30 映射"实为 29；README 称 `check_content` 有 sha256 清单检查（实仅类型检查）；"P1 含 2 项部分"实为 5 项 | §4/§7 证据 | 更正 `content.rs:99` 注释、报告 §0/§1.2、README §11；或在 `check_content.mjs` 补 sha256 实算校验 |
| **P1-5** | 8 个 content 文件 LF→CRLF 整体重写（~2500 行噪声；`15_hydra.ron` 零内容改动） | `file` 实测；`git diff` vs `git diff -w` | 恢复 LF 后重放实质改动；建议加 `.gitattributes`（`*.ron text eol=lf`） |

### P2（打磨/后续）

| ID | 问题 | 建议 |
|---|---|---|
| **P2-1** | 别名语义近似：`lion→tiger`、`fox_red→fennec`、`snake_viper→basilisk`、`cleaner_wrasse→fish`、`hawk_storm→eagle`、`stone_golem→earth_elemental`、`steam_cloud→water_elemental`、`steam_wisp/storm_wisp→air_elemental`、`sun_god→solar_avatar` | 标注 `approximate` 或把明显不等价者（lion/fox_red/snake_viper/cleaner_wrasse）移入 `LEGACY_SPECIES_WITHOUT_CONTENT`，资产侧重绘 content id |
| **P2-2** | `BIOME_BASE_COLORS` 顺序测试弱（3 色抽检，非 26 行对账） | 改 `[(&str,[u8;3]);26]` 或补关键映射断言（forest/rainforest/pine、savanna/desert、shallow/deep/reef、pond/lake） |
| **P2-3** | `PowerInfo` 缺 `warn_zh/warn_en`（28 条）；`undoable` 硬编码；`enabled` 双判；`species_tooltip` 缺 `lod_class` 回退 `"Individual"` | 抽取 warn、`undoable` 取 `PowerMeta`/约定表、缺省回退改 `"Unknown"` |
| **P2-4** | `name_key` 为 `loc` 前缀（`creature.deer`/`power.rain`），lang 键为 `<prefix>.name`；调用方直接查 lang 会 miss | 文档注明或改存完整键 |
| **P2-5** | `content/lang` 质量：en 物种名 title-case 骨架；缺 warn；item 6 处译名与 lang-pack 不一致 | 采 `content-lang-pack` 统一 |
| **P2-6** | forage 扩展偏宽松（pine 补 fruit/grain/insects/nectar；alpine 补 fruit/grain/insects；tundra 补 grass/leaves/wood；badlands 补 fungus/wood/grain），生态区分度下降 | 只补真实可食项，C1 细化；保留 zero/gaps 检查 |
| **P2-7** | `deities.avatar_species` 3 处置 `None`（tempest/grain_mother/plague_bringer 失去化身）；`myths.ron` `red_dragon`/`storm_avatar` 未收口；22 张 `sm_*` 缺定义 | C1 补 `storm_avatar`/`harvest_guardian`/`plague_avatar` 或恢复引用；`myths` 增 `creature_id` |
| **P2-8** | `projection` 静默回退：`biome_index(...).unwrap_or(i as u8)`、onboarding/lang 解析失败无诊断、`ContentCatalog::new` 重复 id 静默覆盖、`biome()` 线性查 | 返回诊断或 `debug_assert`；`biome()` 用数组/索引 |
| **P2-9** | 96a9a4a 带入 `docs/I6_POWERS_HANDLERS_REPORT.md` 等 powers 文件 | 重放时勿带入 |
| **P2-10** | `check_content.mjs` 仍用正则切 onboarding `PowerTooltip` 块（与 `wb_data` 全量解析双轨） | C1 统一到 Rust 解析或由 node 调导出 JSON |

---

## 9. 结论与合并建议

**结论：有条件通过（内容对齐可采纳），不可按现状直接合并到 main。** 评分 **7.0/10**（内容对齐 8.5 / 投影 7.5 / 测试 8.0 / 兼容 4.0 / 文档 6.5）；P0×4 / P1×5 / P2×10。

**推荐合并路径（给主进程）**：
1. **不要 `git merge f020b6e`**（会把已重置的 96a9a4a powers-handlers 旧实现塞回 main 并产生 7 文件冲突）。
2. 在 main（或 main + 115a053）上新建 `fix/content-alignment-rebased`，**只重放内容对齐改动**：
   - 直接取：`content/**`（先恢复 LF、修正 44→31 等文档计数、并与 `content-lang-pack` 统一 lang 方案）、`crates/wb_core/src/{biome.rs,lib.rs}`、`crates/wb_render/src/{tiles.rs,atlas/registry.rs,lib.rs}`、`crates/wb_app/src/{content_hud.rs,lib.rs}`、`crates/wb_world/src/gen/biomes.rs`、`crates/wb_data/src/{onboarding.rs,projection.rs,load.rs,lib.rs,schema/mod.rs,tests/content_pack.rs}`、`crates/wb_api/src/content.rs` 的别名+Catalog 部分（与 main V0-01 `ContentBundle` 合并保留，按 P1-1 收敛）。
   - 丢弃：`crates/wb_sim/src/powers/*`、`wb_api/src/{power,command,codec,view,lib}.rs`、`wb_sim/src/session/{host,systems,tick}.rs`、`wb_sim/tests/session_root.rs`、`docs/I6_POWERS_HANDLERS_REPORT.md`。
   - `V0_DEMO_POWER_IDS`+`v0_demo_ids()` 单独移植到 `feat/i6-powers-handlers@115a053`（其 registry 上下文匹配）。
   - `content_alignment.rs`：保留 P0-01/02/04、P1 一致性 4 项于 main；P0-03/P2-10 两项随 powers 分支（或 cfg gate）。
3. **裁决语言层**：与在飞 `content-lang-pack` 二选一（建议采 `LocTable/LocBundle`，本分支 `projection` 改读 `LocBundle`）。
4. 同步 `V0_PLAYABLE_SLICE.md` V0-P08/V0-07 与 `wb_headless/scenarios/v0_slice.ron`（`lightning`→`lightning_storm`；投放兽延后）。
5. 重放后门禁：`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked`、4 个 node 内容脚本；并回归 `content_pack` 7 + `content_alignment`（4 或 6）+ `content_hud` 2 + `wb_core` biome 2 + `wb_render`/`wb_app` 规范序测试。

---

## 10. 局限与声明

- **未做**：未实跑 `wb_app` 截图 / 渲染观感（本分支仅改 DemoWorld 群系编号与色表，截图无直接产物）；未验证资产分支按迁移表重排后的画面；未对 `content-lang-pack` 未提交 WIP 做完整审校（只比对其 `content/lang` 与 `loc.rs` 头部）；未在 main 上实际重放修复（仅做了 merge 与 cherry-pick 冲突实验）。
- **main 快照**：试合实验用 `959afe4`；审校结束前 main 已推进到 `b26aa54` 且处于未提交合并态；`96a9a4a` 不在 main 祖先链、main 无 `crates/wb_sim/src/powers/` 两点在 `b26aa54` 复验仍成立。
- **清理**：临时 detached worktree `game-worktrees/_review-content-align-merge` 已删除；构建/测试日志已删除；`E:\rust\target-review-align` 缓存保留（可再生成）。fix 分支 worktree `git status` 为空（未改任何源码）。
- **产出**：本报告、`synthesis/qa/impl-review-content-alignment-fix-SUMMARY.md`、`synthesis/blueprint/INBOX.md` 追加 1 条。

---

## 11. 修复复验（r2；修复子进程回报，待主进程/独立审校复核）

> 对象：`fix/content-alignment-fix` r2，commit `5cb57a0`（worktree `E:/新worldbox项目调查/game-worktrees/content-alignment-fix`）。
> 历史：r1 `f020b6e` → `8efe924`（merge main `a074593`）→ `341bf05`（merge `7ea367c`：V0-04 + V0-03 + content-lang-pack）→ `02f4559`（merge `3474e3c`：V0-06）→ `2964e35`（merge `0ce6bd1`：I6 powers 重做版 + I6 ecology）→ `5cb57a0`（merge `7241d83`：I6 real assets extra）。`main` 其后 `767dedc` 仅新增 assets/tools/docs，未触及 crates/content。
> 约束：只在 worktree/分支内工作；未 push / 未 merge main；`CARGO_TARGET_DIR='E:\rust\target-align'`。

### 11.1 P0×4（审校 §8）

| 审校 ID | 状态 | 证据（实测/核对） |
|---|---|---|
| **P0-1** 基线/旧 powers | **已修** | 4 次 merge main（a074593/7ea367c/3474e3c/0ce6bd1/7241d83）；第 1 轮 7 处冲突（2 union + 2 modify/delete 删旧 powers + 3 取 main），第 2 轮 6 处（语言层/V0-04 并集），第 3 轮 2 处（V0-06 `load.rs`/`source.rs` 并集）；`0ce6bd1`/`7241d83` 无冲突（仅 `wb_world/src/lib.rs` 自动合并 `StepReport` 重复导出，取 main）。r1 基线 `96a9a4a` 的旧 powers 文件全部去除；main 重做版 `wb_sim::powers`（b4563fb）原样保留。`git diff main -- crates/wb_sim/src/lib.rs crates/wb_sim/src/session crates/wb_sim/tests/session_root.rs crates/wb_api/src/power.rs crates/wb_api/src/command.rs crates/wb_sim/src/powers` 为空。 |
| **P0-2** §4 旧契约 | **已修** | `wb_sim/src/session/{host,systems,tick}.rs`、`wb_sim/tests/session_root.rs`、`wb_sim/src/lib.rs` 均等于 main（只读 `PowerHandler` + `PowerHost::apply_power`；`SimSystem: Send`；`PowerEffects` 单位结构）。 |
| **P0-3** `wb_sim::powers` 依赖 | **已修** | `content_alignment.rs` 重写：`p0_03`/`p2_10` 不再 import `wb_sim::powers`，改为 `content/powers.ron` ↔ `onboarding.ron` ↔ `ContentBundle/ContentCatalog` 三源逐项（按 id 对照、`power_id == sorted index`）；`V0_DEMO_POWER_IDS` 移至 `wb_api::content`（powers 分支可重导出）；`p0_04` 增 `bundle → catalog` 等价断言。`grep wb_sim::powers crates` 仅注释。 |
| **P0-4** `content/lang` 冲突 | **已修（终态）** | r1 的 414 键 `LangPack`/`schema/lang.rs`/`parse_lang_pack` 已删除；main `content-lang-pack`（`LocTable`/`LocBundle`，1398 键 ×2）保留，本分支实现 `impl NameSource for LocBundle`（`wb_data::projection`）：物种/群系/动作 `action.<id>` 名称注入；神力名称/描述/提示/警示以 `onboarding.ron` tooltip 为权威、缺省回退 LocBundle；`dragon` 统一「赤龙」（含 `lang_pack.rs` 断言）。`lang_pack` 13 测试通过。 |

### 11.2 P1×5（审校 §8）

| 审校 ID | 状态 | 证据 |
|---|---|---|
| **P1-1** 双投影 API | **已修** | `ContentBundle` 视图扩展为唯一门面（`PowerInfo=PowerDefView`、`SpeciesInfo=SpeciesView`、`BiomeInfo=BiomeView`、`PowerParamInfo=PowerParamView` 类型别名；新增 `variant_of`/`actions`/warn/undoable/食性/栖息/forage 等字段）；`ContentCatalog::from_bundle` 派生（只列 101 基础种）；`wb_data::projection::{build_content_bundle, load_content_bundle, load_content_catalog, build_catalog}`；V0-04 `wb_sim::content::build_bundle` 委托同一投影（bundle 163 种含变体、神力按 id 升序编号、群系声明序、20 条模板、诊断/错误语义不变）；`content_alignment::p0_04` 与 `content_pack::t6_content_pack_catalog_projection` 断言 `load_content_catalog == from_bundle(load_content_bundle)`；`size_report` 上界更新并注释。 |
| **P1-2** V0 链同步 | **已修（场景/文档）** | `crates/wb_headless/scenarios/v0_slice.ron`（`lightning`→`lightning_storm`，含越界拒绝用例与说明）、`scenarios/README.md`、`docs/V0_SLICE_SCENARIOS_REPORT.md`、文档仓 `synthesis/blueprint/V0_PLAYABLE_SLICE.md`（V0-P08/V0-07：`lightning_storm`，`spawn_herd` 延后）已同步；V0-05 `bootstrap.rs` 仍 `rabbit`/`bird`（别名兼容）与 V0-12/资产接入为后续项（报告 §5）。 |
| **P1-3** zh 回退 bug | **已修** | `projection::pick_text(tooltip, names, lang, key, fallback)` 按语言显式取 tooltip → 同名语言 `NameSource` → 回退；修复「zh 查 en 源 / 查不存在 `.desc_zh`/`.tip_zh` 键」；`projection.rs::tests` 3 组单测（无 tooltip 分语言、无名称源回退、空 tooltip 字段逐字段回退）。 |
| **P1-4** 计数/文档 | **已修** | 别名 44→**31**、映射 30→**29**（`content.rs` 注释、README §11、报告）；`check_content.mjs` 增 sha256+bytes 实算校验（manifest.ron 自条目 TBD 除外）；报告 §0 计数表重写。 |
| **P1-5** CRLF | **已修** | 8 个 content 文件 CRLF→LF（`15_hydra.ron` 还原 main）；新增 `.gitattributes`（`*.ron/*.md/*.rs/*.toml text eol=lf`）；`git diff main --stat content/` 仅实质改动（README/清单/工具脚本因 LF 规范化行数较大）。 |

### 11.3 P2×10（r2 修 7 项）

P2-1 近似别名（`APPROXIMATE_SPECIES_ALIASES` 10 条）、P2-2 26 行色表对账测试（`tiles.rs`）、P2-3 `warn_zh/warn_en` + `NON_UNDOABLE_POWER_IDS` 约定表 + LOD 回退 `"Unknown"`、P2-4 `name_key` 前缀口径注释、P2-5 随统一语言层消解、P2-8 重复 id `debug_assert!` + 群系二分查找、P2-9 旧 powers 文件去除——**已修**；P2-6 forage 偏宽松、P2-7 神话状态表/化身、P2-10 node 正则 onboarding——**说明/后续（C1）**。

### 11.4 门禁实测（`5cb57a0`）

- `cargo fmt --all --check`：pass
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：pass（0 warning）
- `cargo test --workspace --locked`：**70 test 组 / 2124 passed / 0 failed / 16 ignored**（merge `0ce6bd1` 实测；merge `7241d83` 后 `wb_render --test real_assets` 5 passed）；其中 `wb_data --test content_pack` 8、`lang_pack` 13、`wb_sim --test content_alignment` 6、`content_bundle` 26、`chronicle_feed` 25。
- 内容脚本：`check_content.mjs` → `ok=true errors=0 warnings=45`；`check_ron_balance.mjs` 141 文件 / 831,990 B / 0 failed；`recompute_prey_of.mjs --check` 101 物种 142 边 0 错；`check_batch2.mjs` OK；`build_manifest.mjs` 重生成 manifest（sha256 实算）。
- 结论：审校 P0×4 / P1×5 全部闭环，P2 修 7 项；分支基于最新 main（merge `7241d83`，其后 `767dedc` 仅 assets/tools/docs），工作树干净，**建议可合并**（由主进程最终裁决）。
