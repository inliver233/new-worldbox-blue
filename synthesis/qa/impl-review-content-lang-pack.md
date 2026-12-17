# 内容本地化包（`content-lang-pack`）· 独立审校报告（任务 `review-content-lang-pack`）

> 对象：`feat/content-lang-pack @ 445e16d`（基于 `main@9a12f0e`；原 worktree `game-worktrees/content-lang-pack`，审校结束时主进程已合入并清理该 worktree）。审校期间 `main` 从 `dbcdf0e` 推进到 `860ef8f`（V0-04）→ `4cf6d20`（V0-03）→ `782161b`（合并本分支，含 `source.rs` Lang 桶 +8 行）→ `bff651d`（V0-16）。
> 交付核对：`content/lang/zh_cn.ron` 89,244 B / `en.ron` 92,822 B，各 **1,398 键**；`crates/wb_data/src/loc.rs`（745 行，11 单测）；`crates/wb_data/tests/lang_pack.rs`（13 集成测试）；`load.rs`/`validate.rs`/`lib.rs`/`wb_mod/src/overlay.rs`/`content/manifest.ron`/`content/README.md`/`content/tools/author/build_manifest.mjs`；`docs/CONTENT_LANG_PACK_REPORT.md`。零新外部依赖，未改 `wb_app`/`wb_api`/既有内容条目。
> 方法：**只读**；独立 Node 脚本逐键解析两份 lang 文件并与 `content/`、`main` 的 v0-17 模板/枚举、`fix/content-alignment-fix @ 8efe924`、蓝图名表逐项比对；在临时 detached worktree（`game-worktrees/_review-lang-merge`，`445e16d` + `main@860ef8f`）实跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p wb_data --locked`、`wb_sim content_bundle`、`wb_mod`。**未改原分支/原 worktree/main 任何源码，未合并、未推送。**

---

## 0. 结论摘要

**结论：有条件通过（原分支可合并；事实上 main 已于 `782161b` 合入并补齐 `source.rs` Lang 桶）｜总评 8.5/10｜P0×0 / P1×2 / P2×7。**

**一句话**：1398 键双表**真实覆盖**（脚本逐键核对：key 集/占位符 100% 一致、0 空值、0 裸键；101 物种/26 群系/16 商品/52 神力/94 状态/12 动作/15 原因/15 死因/67 编年史/32 分类/13 天气/14 灾害/建筑·科技·职业·配方各 12/95 lore/59 教学/108 帮助/29 快捷键/20 toast/12 叙事/129 错误 全部与内容源一一对应，其中 52 神力/12 教学/50 帮助/20 toast/12 叙事/12 动作/15 原因与权威源**逐字一致**）；`wb_data::loc` 实现干净（无 `unsafe`/无 `unwrap`/无 panic、回退链与诊断码齐全、`wb_mod` overlay 透传）；24 个新测试均为真实内容断言、无假阳性；分支单独 `fmt`/`clippy`/`wb_data` 103 测试全过。**扣分/待办**：① 与 main 已合 v0-17 编年史模板存在 **2 条占位符漂移**（`chron.power_used`/`chron.power_refused` 仍 `#{power}`，main 已改 `{power}`）；② 在飞 `fix/content-alignment-fix @ 8efe924` 已撤回 lang 并留 `NameSource` 端口，但新增 2 条起源神话（`origin_starfall`/`origin_deep_sleeper`）lang 缺键，且端口键约定（`action.<id>.name`、`bld.`）与 `LocBundle`（`action.<key>`、`building.`）需适配；③ 报告 3 处计数/数字小误（E-* 实为 52 非 50、`check_ron_balance` 字节数写错、129 组成算式有误）；④ 若干 P2 边角（`bld.<id>.name` 双后缀、空值不在加载期拦截、测试宽断言、`ui.observer.belief` 中英义偏、`Greenbay Turtle` 等）。

---

## 1. 覆盖与真实性（审校要点 ①）

独立脚本（`_tmp_review_lang/verify.mjs`、`compare.mjs`、`align.mjs`，审校后已清理）逐键解析结果：

| 核对项 | 结果 |
|---|---|
| 键数/重复 | zh 1398 / en 1398；两表重复 key 0；仅 zh / 仅 en key 0；空值 0；值==key 0 |
| 占位符 | zh↔en 逐键 `{name}` 集合一致：0 失配；toast 20 / 叙事 12 的 `args` 与占位符 0 失配 |
| 前缀分布 | action 12 / biome 26 / building 12 / chron 67（35 显式 + 32 `chron.cat.*`）/ creature 101 / death 15 / error 129 / event 32 / hazard 14 / help 108（8 节名+50×title+50×body）/ item 16 / job 12 / log 12 / lore 95 / power 184（52×name/desc/tip+28 warn）/ reason 15 / recipe 12 / status 188（94×name+desc）/ tech 12 / toast 20 / ui 303（=59 教学 +29 `ui.key.*` +215 其他；含 `ui.help.reopen_tutorial` 与 6 条 `ui.toast.*`）/ weather 13 |
| 物种 101 | `content/creatures/**` 101 个 `CreatureDef` 的 `id` 与 `loc` 101/101 命中 `creature.<id>.name`；zh 101/101 与文件头注释逐字一致；en 85/85 与 `CONTENT_BESTIARY_EXPANDED.md` 总表逐字一致，16 个无英文源 id 为新拟（与报告 O-1 列表一致：croc/fish/salmon/turtle/shrimp/crab/eel/heron/urchin/clam/moray/salamander/swallow/gull/dragon/person） |
| 群系 26 | `biomes.ron` 26/26 命中；zh 26/26 与草案 03 §4.10 表一致（含 `rocky_wasteland` 岩荒，无 `estuary`） |
| 商品/建筑/科技/职业/配方 | 16/16、12/12、12/12、12/12、12/12；建筑/科技/职业 zh 与 `name_zh` 逐字一致；无多无缺 |
| 神力 52 | `powers.ron` 52 id == `onboarding.ron` 52 tooltip id；`name/desc/tip` 各 52×2、`warn` 28×2，与 onboarding 的 `*_zh/*_en` **0 失配** |
| 状态 94 | 与 `feat/content-registry-addendum` 的 94 id 一致（含 `trample`/`surprise` 别名）；zh 名 91/92 与蓝图 `CONTENT_ABILITIES_EFFECTS` §3 逐字一致，唯一差异 `blessed` 祝福 vs 受祝福（与 `power.bless` 统一，可接受）；2 别名标「（旧名）」 |
| 动作/原因/死因 | 12/15/15；zh 与 `wb_api::view::ACTION_LABELS_ZH`/`REASON_LABELS_ZH` 逐字一致；死因 15 与 `wb_sim::life::health::DeathCause` 15 变体一一对应 |
| 编年史 67 | key 集与 `main` 的 `wb_sim/src/chronicle/templates.rs` 67 条（35 显式+32 分类）**完全一致**；lore 8 条与 `content/lore/chronicle_templates.ron` zh 逐字一致；**仅 `chron.power_used`/`chron.power_refused` 2 条 zh 文本漂移**（见 P1-1）；en 占位符与 main zh 0 失配 |
| 事件分类 32 | 与 `EventCategory` 32 变体 snake 一一对应；`chron.cat.*` 后缀集合与 `event.cat.*` 完全一致 |
| 天气/灾害 | 13/13 与 `weather.ron` zh 逐字一致；14/14 与 `hazards.ron` CamelCase→snake 一一对应，zh 与 main v0-17 `HazardKind::label_zh` 逐字一致（含 大旱/枯萎病/野火） |
| 教学/帮助/快捷键/toast/叙事 | 59 键（12 步 title/body/hint/done/skip，ONB-12 无 skip）与 onboarding 逐字一致；8 节名+50 title+50 body 与 onboarding 逐字一致，`title_en` 50/50 非空；29 快捷键与 `keymap.actions` 一一对应；20 toast/12 叙事逐字一致 |
| lore 95 | 7 era +12 race +12 faith +14 deity +12 blessing +8 festival +8 myth +5 doom +10 story_pattern +6 origin_myth +1 calendar；zh 与 `content/lore/*.ron` 逐字一致（races en 与 `name_en` 一致）；不含 `power_narratives`(12) 与 `name_bases`(8)（非 UI 显示名，报告已说明口径） |
| 错误 129 | `error.save.*` 7+hint、`error.session.*` 5+hint、`error.content.E-*` **52 码**×2（= `ALL_ERROR_CODES` 全部 E-* 码，含 6 个 `E-LOC-*`）+ `error.content.summary` 1 = 105；合计 14+10+105=129；另 `ui.error.*` 6、`ui.refuse.detail.*` 4 |
| 样本 327 键 | `ui_strings.sample.ron` 327 键全部存在；仅 4 条值差异（`status.freezing.name` 冻结→冰冻、3 条 `event.cat.*` en 微调），与报告 §5 一致 |

**名字质量**：zh 基本来自 content 头注释/onboarding/蓝图，逐字对齐；en 整体地道（非机翻），抽查 101 物种、52 神力、94 状态简述、50 帮助标题、67 编年史、129 错误均通顺，无 CJK 泄漏入 en、无空/双空格/明显拼写错误（脚本扫描 0 命中）。小瑕疵见 P2（`ui.observer.belief`、`Greenbay Turtle`、`moon_mother` 译名、`Fireseed` vs `Firstfire World`）。

---

## 2. `wb_data::loc` 实现质量（审校要点 ②）

- **解析/校验**（`crates/wb_data/src/loc.rs`）：
  - `LocTable` 自定义 `Deserialize`：接受 `locale`（兼容旧 `lang` 别名）、`entries`、可选 `schema_version`；未知字段/缺字段/重复字段/空 locale → `E-LOC-PARSE`；同表重复 key 由 `EntriesMap` Visitor 检出 → `E-LOC-DUP-KEY`；空/空白 key → `E-LOC-KEY`。`parse_loc_file` 用 `ron::Error::span` 给行列（取 end 位置，可接受）。
  - `validate_tables`：同 locale 多表 `E-LOC-DUP-LOCALE`、key 并集缺键 `E-LOC-MISSING`（带 `entry_id=key`）、`{name}` 占位符集合以 `zh_cn` 为基准 `E-LOC-PLACEHOLDER`。6 个码均入 `ALL_ERROR_CODES`（现 52 码，单测 `t0_diag_codes_unique_and_complete` 通过）。
  - `LocBundle`：`get` 回退 请求 locale→`zh_cn`→`en`→None；`t`/`t_locale` 再兜底 key；`display_name` 派生 `<loc>.name` 且 `bld.<id>`→`building.<id>.name`，再回退原样 key；`BTreeMap` 保证确定序。
  - `load_lang_dir` 独立读目录（递归 `.ron`），解析/一致性问题返回 `InvalidData`；与 `Loaded.loc` 等值（`t11`）。
- **加载链**：`SourceSet.lang` 新桶；`read_dir` 调 `load_sub("lang", …)`（目录不存在静默、其他 I/O 错误入 `io_errors`）；`parse_sources` 解析并 `validate_tables`；`Loaded.loc` 从 `parsed.loc_tables` 构建；`all_files()`/`file_count()` 计入 `lang` → `source_hash` 含 lang，`data_hash`/`rule_hash` 不变（`finish_parsed_observed` 先取 `loc_tables`，哈希输入仍为 registry/creatures/rules/content）。真实内容包加载 errors=0、`W-UNKNOWN-FILE` 仍 7（`t01` 实测）。
- **`wb_mod::overlay`**：`PreparedOverlay.loc` 新增；`prepare_overlay` 解析 `base.lang` 并 `validate_tables` 追加诊断；`finalize_overlay` 装入 `DataPack`；Mod `locales/` 仍 `Ignore`（报告 O-7 已声明）。`wb_mod` 76 测试全过（合 main 后实测）。
- **红线**：`loc.rs` 非测试代码无 `unsafe`/`unwrap()`/`expect`/`panic!`/`todo!`（仅测试模块有 `expect`）；`placeholders` 的字节切片在 ASCII 边界安全；`parse_loc_file` 用 `unwrap_or(rest)` 非 panic。无 fs 泄漏到 `wb_sim`/`wb_api`。
- **边角缺陷**（P2）：
  - `display_key_for_loc("bld.<id>.name")` 先命中 `strip_prefix("bld.")` → 产出 `building.<id>.name.name`（内容实际只用 `bld.<id>`，测试只覆盖 `bld.campfire`）。
  - 加载期不拒绝**空 value**（`t02` 仅对真实文件断言）；`E-LOC-DUP-KEY` 消息提取按反引号切分，key 含反引号时消息会截断（不影响诊断码）。
  - `E-LOC-MISSING`/`E-LOC-PLACEHOLDER` 的 `entry_id` 用 key（非 `None`），与既有诊断约定兼容。

---

## 3. 与 main / 在飞分支兼容（审校要点 ③）

### 3.1 与 `main`（含 V0-04 content bundle、V0-17 chronicle）的试合实测

在临时 detached worktree（`445e16d` + `main@860ef8f`）执行 `git merge main`：
- **冲突仅 2 文件**：`crates/wb_data/src/load.rs`（4 处相邻字段/列表/`load_sub` 行，纯 union：`lang` 与 `chronicle_templates` 并存）与 `content/README.md`（文档段落）。无逻辑冲突；`lib.rs`/`overlay.rs`/`validate.rs` 自动合并。
- **发现并验证的合并断点（已由 main 合并 `782161b` 修复）**：`main` 的 V0-04 `crates/wb_data/src/source.rs`（`classify_content_path`/`source_set_from_files`）**不识别 `lang/`**（归 `PathBucket::Ignored`）。合并后：
  - `wb_data::tests::content_pack::t6_load_dir_loads_root_level_files_natively_without_manual_mapping` **FAILED**（`l2.hashes.source_hash != loaded.hashes.source_hash`）；
  - `wb_sim::tests::content_bundle::t4_content_hash_stable_across_reloads_and_matches_wb_data` **FAILED**（`from_files` 与 `from_dir` source_hash 不一致）。
  - 在临时 worktree 给 `source.rs` 加 `PathBucket::Lang`（classify `lang/`→Lang、`source_set_from_files` 入 `src.lang` 并 sort、`summarize_files`/`SourceSummary.lang`）后：`wb_data` **108 passed / 0 failed**（37 lib + 4 content_pack + 9 + 12 + 13 lang_pack + 8 + 20 + 4 + 1 doc）、`wb_sim content_bundle` **26 passed**、`wb_mod` **76 passed**；`cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` 均通过（2m46s，0 warning）。**当前 main `782161b` 已含等价的 `source.rs` Lang 桶 +8 行**（`PathBucket::Lang`/classify/push/sort/summarize/`SourceSummary.lang`），故该断点已闭合。
- **`content_pack` 基线**：合 main 后 `t6` 断言 `warning_count == 44`、`unknown == 7`（buildings/hazards/jobs/manifest/onboarding/tech/weather），lang 不新增警告；分支 `t01` 同样断言 `W-UNKNOWN-FILE == 7`。一致。
- **`content/manifest.ron`**：140 文件 / 815,783 B，`lang/en.ron`(92,822) 与 `lang/zh_cn.ron`(89,244) 条目正确；合 main 后无冲突。

### 3.2 与 v0-17 chronicle（main 已合 `dbcdf0e`/`c09b025`）

- key 集 67/67 与 `templates.rs` 一致；**但** main 在 `c09b025` 已将 `chron.power_used`/`chron.power_refused` 的 `#{power}` 改为 `{power}`，本包 zh/en 仍为 `#{power}`（4 个字符串）。这是与 main 的**真实文本漂移**：v0-17 渲染器切到 `lang` 表后会把 `#` 当字面量输出或与 main 模板不一致（P1-1，修 4 条字符串即可）。
- main `recorder.rs` 的 `weather_kind_label_zh`（晴朗/大雾/降雨/飞雪/阴天）与 lang 天气短名（晴/雾/雨/雪/阴）仍双源（报告 O-10 已登记）；`hazard_kind_label_zh` 与 lang zh 14/14 一致；`RefuseReason` 12 短标签与 lang `ui.refuse.*` 完整句并存（语义一致）。合并期应由 v0-17 改查 `weather.<id>.name`/`hazard.<id>.name`/`ui.refuse.*`，删 `label_zh` 重复表。

### 3.3 与 `fix/content-alignment-fix`（在飞；tip `8efe924`）

- 该分支已按 P0-4 **撤回 lang**（tip 无 `content/lang/`、无 `schema/lang.rs`，`projection.rs` 明确「语言层由 content-lang-pack 负责」，留 `NameSource { name_zh, name_en }` 端口）；此前 `f020b6e` 的 `LangPack` 双源问题已消失。
- 对 tip `8efe924` 内容逐项比对：101 物种 id、26 群系顺序与 zh 名、52 神力 id、52 tooltip 与 12 教学文本**全部与 lang 一致（0 失配）**；`onboarding.ron` 仅改 `v0_demo` 标志，不改文案；`registry.ron` 仍 39 状态（94 来自 addendum 分支）。
- **需适配**：① 新增 2 条起源神话 `origin_starfall`（星陨说）与 `origin_deep_sleeper`（沉眠说）→ lang 缺 `lore.origin_myth.origin_starfall.name` / `origin_deep_sleeper.name`（zh/en，共 4 键；lore 95→97）；② `NameSource` 端口文档约定 `action.<id>.name` 与 `bld.<id>.name`，而 `LocBundle` 用 `action.<key>`（无 `.name`）与 `building.<id>.name`，接线时需适配器（`action.<key>` 特判 + `display_key_for_loc` 的 `bld.` 别名）；③ alignment-fix `manifest.ron` 139 文件（无 lang、+`state_tables/sm_dragon.ron`）→ 合并后应为 141，需重跑 `build_manifest.mjs`；④ 若 alignment-fix 的 `projection` 接 `LocBundle`，需 `impl NameSource for LocBundle`（或 wb_sim 侧适配）。

### 3.4 与 `feat/content-registry-addendum` / `feat/v0-04-content-bundle`

- 状态 94 取 addendum 的 94 id（含 2 别名），addendum 合入后 lang 已就绪；主 `content/registry.ron` 仍 39。
- v0-04 `ContentBundle` 未改；`source.rs` 的 Lang 桶由 main 合并补上；`ContentBundle` 若需暴露 loc，可直接转发 `Loaded.loc`（报告 §7 已说明）。

---

## 4. 测试有效性（审校要点 ④）

- **新增 24 项**：`loc.rs` 11 单测（解析/别名/重复 key/缺字段未知字段/空 key/语法错/占位符/回退链/display_name+`bld.`/validate_tables/to_diagnostic）+ `lang_pack.rs` 13 集成（桶识别与零新警告、key 集/占位符/空值、分组计数+抽检双语、全 `loc` 可解析、onboarding 52 神力名+12 教学标题逐字、回退链、display_name、重复/缺字段/未知字段、注入式 E-LOC 诊断、无 lang 干净、`load_lang_dir`、最小包 `load_dir`、错误人话+V0 UI 键抽样+12 示范神力名）。全部为真实内容断言，**未发现假阳性/空转**。
- **弱点（P2）**：`t01` 只断言 `>=1300` 键（未锁 1398）；`t03` 对 `error.*`/`lore.*` 用 `>=`；`t05` 对 20 toast/12 叙事只查 key 存在、不查文本（本次脚本已补证文本逐字一致）；`t04` 未遍历 status/lore（由 t03 计数兜底）。
- **实跑结果**：
  - 原分支（独立）：`cargo fmt --check` ✅；`cargo test -p wb_data --locked` ✅ **103 passed / 0 failed**（33 lib 含 loc 11 + 3 content_pack + 9 + 12 + 13 lang_pack + 8 + 20 + 4 + 1 doc），与报告一致。
  - 合 main（`860ef8f`）临时 worktree：修 `source.rs` Lang 桶前 2 失败（见 §3.1），修后 `wb_data` 108、`wb_sim content_bundle` 26、`wb_mod` 76 全过；`cargo fmt --check` ✅；`cargo clippy --workspace --all-targets --locked -- -D warnings` ✅ 0 warning。
  - `node content/tools/check_content.mjs` → `check_content: OK`；`check_ron_balance.mjs` → `140 files, 815783 bytes, 0 failed`（分支与合 main 均同）。
  - 注：原 worktree 在审校期间被主进程清理，合 main 实测在 `_review-lang-merge` 临时 worktree 完成，`CARGO_TARGET_DIR=E:\rust\target-review-lang`。

---

## 5. 报告一致性（审校要点 ⑤）

`docs/CONTENT_LANG_PACK_REPORT.md` 主体与实测一致（键数/字节/覆盖/测试数/门禁/真实加载/O-1…O-13 均对得上）；发现 3 处小误（P2-2）：
1. §3/§0 写「50 个 E-* 码」「`error 129 = … 50×2+4 … ui.toast.duplicate`」：实际 `ALL_ERROR_CODES` 共 **52 个 E-* 码**（含 6 个 E-LOC-*），`error.*` 129 = 14 save + 10 session + 52×2 + 1 summary；`ui.toast.duplicate` 属 `ui.*` 不应重复计入 error。
2. §6.2 表格写 `check_ron_balance.mjs` 为 `814,553 bytes`，实测 `815,783`（与 §1/§3/README 一致应为 815,783）。
3. §3 状态行写「92 条 zh 名」；实测 91/92 逐字一致，`blessed`=祝福（蓝图 受祝福）未在 §5 差异表登记；另 `creature.shark` 灰脊鲨、`creature.kraken` 渊潮海怪 与 bestiary 总表（灰鲨/海怪）不同，以 content 头注释为权威（报告已定权威口径，可补一句差异记录）。

---

## 6. 问题清单

### P0（0）
无。

### P1（2）
| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-1** | `chron.power_used` / `chron.power_refused` 文本漂移：lang zh/en 仍含 `#{power}`，main v0-17 `templates.rs` 已为 `{power}` | `content/lang/zh_cn.ron:116-117`、`en.ron:116-117` vs `main:crates/wb_sim/src/chronicle/templates.rs:314,320`（`c09b025` 改） | 将 4 个字符串改为 `{power}`（与 main 模板一致）；v0-17 渲染器切 lang 时占位填显示名 `power.<id>.name`（对应 O-4） |
| **P1-2** | 在飞 `fix/content-alignment-fix @ 8efe924` 新增 2 条 origin myth，lang 缺键；`NameSource` 端口键约定与 `LocBundle` 不一致 | `fix/content-alignment-fix:content/lore/origin_myths.ron`（`origin_starfall` 星陨说、`origin_deep_sleeper` 沉眠说）；`projection.rs` `NameSource` 注释 `action.<id>.name`/`bld.<id>.name`；`crates/wb_data/src/loc.rs` `display_key_for_loc` | 合并 alignment-fix 时补 `lore.origin_myth.{origin_starfall,origin_deep_sleeper}.name`（zh/en，en 可拟 Starfall / Deep Sleeper）；为 `LocBundle` 加 `NameSource` 适配（`action.<key>` 直查、`bld.` 走 `display_key_for_loc`）；manifest 重跑（139+2→141） |

### P2（7）
| ID | 问题 | 证据/说明 | 建议 |
|---|---|---|---|
| **P2-1** | `ui.observer.belief` zh「所知」/ en「Belief」语义不对应（沿自 sample） | `zh_cn.ron` / `en.ron`；`ui_strings.sample.ron:241` 标注 `status: new` | en 改 `Knowledge`（或 zh 改「信念」并另立 `ui.observer.knowledge`） |
| **P2-2** | 报告 3 处计数/数字不实 | 见 §5（E-* 50→52、814,553→815,783、error 129 算式；`blessed` 差异、shark/kraken zh 漂移未登记） | 修报告文字；`status.blessed` 若要贴蓝图改「受祝福」或登记为权威覆盖 |
| **P2-3** | `display_key_for_loc("bld.<id>.name")` 产出 `building.<id>.name.name` | `loc.rs:428-436` 先 `strip_prefix("bld.")` | 先判 `.name` 后缀再处理 `bld.`，并补单测 |
| **P2-4** | 加载期不拒绝空 value；重复 key 消息按反引号切分 | `parse_loc_file`/`validate_tables` 无空值检查；`rest.split('`')` | 加载期对空/纯空白 value 报 `E-LOC-KEY` 或 `E-LOC-EMPTY`（可选）；消息提取改按结尾反引号 |
| **P2-5** | 测试宽断言 | `t01` `>=1300`、`t03` `>=` error/lore、`t05` toast/narrative 仅查存在 | 锁 1398 精确值；t05 对 toast/叙事补文本逐字断言 |
| **P2-6** | 文案小不一致 | `ui.hud.hint`「1 2 3 倍率」vs `help.basics.time.body`「1–7」；`ui.new.mode.hearth` Fireseed vs `ui.new.preset.hearth` Firstfire World；`creature.turtle` Greenbay Turtle；`lore.deity.moon_mother` 汐母→Tide Mother（key 为 moon_mother） | 归 O-2 术语/文风审校一次收口（不阻塞） |
| **P2-7** | 无 `qps_ploc`/`string_budgets`/字形覆盖门禁；`W-*` 与 handler detail 映射未补；生成脚本未入库 | 报告 O-8/O-9/O-11 | 按报告 Open 项后续派发（不阻塞本包） |

---

## 7. 结论与合并建议

- **原分支 `feat/content-lang-pack @ 445e16d`：有条件通过（8.5/10，P0×0 / P1×2 / P2×7），可合并**；事实上 `main` 已于 `782161b` 合并（含 `load.rs`/`README.md` 冲突的 union 解决与 `source.rs` Lang 桶 +8 行），当前 `main@bff651d` 已具备本包。
- **合并后必做（小修，建议一次 follow-up）**：
  1. 修 P1-1 的 4 个 `#{power}` 字符串（与 main `templates.rs` 对齐）。
  2. 等 `fix/content-alignment-fix` 合并时补 2 条 origin myth lore 键 + `NameSource` 适配 + manifest 重跑（P1-2）。
  3. 修报告 P2-2 三处数字；顺手补 P2-3 边角与 P2-5 测试收紧。
- 与 `content-ui-strings-audit` 的对照：P0-01/02/04/07 文本与解析链已闭合；P0-03/P0-06 文本已备、运行链（registry.rs / v0-17 渲染器 / wb_app I18n）待各自合并期接线（报告 O-4/O-5/O-6）；P1-01/02/03/05/07/08/09/10 大部分已修，剩余归 O-3/O-8/O-9/O-10。

---

## 8. 局限与声明

- **只读**：未改原分支/main 任何跟踪文件、未合并、未推送；临时 detached worktree `_review-lang-merge`（含本地 union 解决 + `source.rs` 验证补丁）与临时脚本目录 `_tmp_review_lang` 已在审校结束后清理；`E:\rust\target-review-lang` 缓存保留。
- 未运行 `cargo test --workspace` 全量（时间/范围）；已定向跑 `wb_data`、`wb_sim content_bundle`、`wb_mod` 与 `clippy --workspace --all-targets`。
- 未访问 `repos/`；蓝图权威表以 `参考项目/synthesis/blueprint/` 与草案 03 为准；`fix/content-alignment-fix` 按其提交 `8efe924` 只读比对（该 worktree 当时有未提交合并中间态，未采信其工作区文件）。
- 名字质量审校为抽样 + 脚本全量扫描（CJK/重复/空/占位/args/逐字对照权威源），未做母语级逐句润色。

*报告完（`review-content-lang-pack`，2026-12-18；对象 `feat/content-lang-pack @ 445e16d`；只读审校）。*
