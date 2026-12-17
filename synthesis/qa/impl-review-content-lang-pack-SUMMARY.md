# 内容本地化包（`content-lang-pack`）· 独立审校摘要（任务 `review-content-lang-pack`）

**结论：有条件通过｜总评 8.5/10｜P0×0 / P1×2 / P2×7｜原分支可合并（main 已于 `782161b` 合入并补齐 `source.rs` Lang 桶）。** 详版 `synthesis/qa/impl-review-content-lang-pack.md`。

**对象**：`feat/content-lang-pack @ 445e16d`（基于 `main@9a12f0e`；审校期间 main `dbcdf0e`→`860ef8f` V0-04→`4cf6d20` V0-03→`782161b` 合并本分支→`bff651d` V0-16）。交付：`content/lang/{zh_cn,en}.ron` 各 1,398 键（89,244 / 92,822 B）；`wb_data::loc`（`LocTable`/`LocBundle`/`parse_loc_file`/`load_lang_dir`/`validate_tables`，6 个 `E-LOC-*`）；`SourceSet.lang`→`Loaded.loc`；`wb_mod` overlay 透传；24 新测试（11+13）；`docs/CONTENT_LANG_PACK_REPORT.md`。

**覆盖与真实性（独立脚本逐键核对，PASS）**
- zh/en 1398/1398；重复 key 0；仅单语 key 0；空值 0；值==key 0；占位符失配 0；toast 20/叙事 12 `args`↔占位符 0 失配。
- 物种 101/101（zh 与 101 文件头注释逐字一致；en 85/85 与 bestiary 总表逐字一致，16 新拟与 O-1 一致）；群系 26/26（zh 与草案 03 §4.10 逐字一致，含 `rocky_wasteland` 岩荒、无 `estuary`）；商品 16、建筑/科技/职业/配方各 12、天气 13、灾害 14（zh 与 main v0-17 `label_zh` 一致）全对应；神力 52（name/desc/tip 52×2 + warn 28×2，与 onboarding 0 失配）；状态 94（addendum 94 id 全命中，zh 91/92 与蓝图逐字一致，唯一 `blessed` 祝福 vs 受祝福）；动作 12/原因 15/死因 15（zh 与代码表逐字一致）；编年史 67（key 集与 main `templates.rs` 67 一致）；事件分类 32；教学 59 键/12 步、帮助 8 节+50 title+50 body（`title_en` 50/50）、快捷键 29、toast 20、叙事 12 均与 onboarding 逐字一致；lore 95（zh 与 content 一致）；错误 129（`LoadError` 7+hint、`SessionError` 5+hint、**52 个 E-* 码**×2+summary）；样本 327 键全在（4 条值差异与报告一致）。
- en 无 CJK 泄漏/双空格/明显拼写错；名字整体通顺非机翻。

**代码质量（PASS）**：`loc.rs` 无 `unsafe`/`unwrap()`/`expect`/`panic!`（非测试）；解析（`locale`/`lang` 别名、未知字段、重复 key、空 key、空 locale）、一致性（dup locale/缺键/占位符）、回退链（locale→zh_cn→en→key）、`display_name`（`<loc>.name`、`bld.`→`building.`）齐备；真实加载 errors=0、`W-UNKNOWN-FILE` 仍 7；`data_hash`/`rule_hash` 不变、`source_hash` 含 lang；`wb_mod` overlay 透传 base loc（Mod `locales/` 仍 Ignore）。

**兼容（核心发现）**
- 试合 `main@860ef8f`（临时 detached worktree）：冲突仅 `load.rs`（4 处纯 union）与 `content/README.md`。**合并断点**：main V0-04 `source.rs::classify_content_path`/`source_set_from_files` 不识别 `lang/` → `wb_data content_pack t6` 与 `wb_sim content_bundle t4` 因 source_hash 不一致失败；给 `source.rs` 加 `PathBucket::Lang`（classify/push/sort/summarize）后 `wb_data` 108、`content_bundle` 26、`wb_mod` 76 全过、clippy 0 warning。**当前 main `782161b` 已含等价 +8 行修复**，断点已闭合。
- v0-17：**P1-1** `chron.power_used`/`chron.power_refused` lang 仍 `#{power}`，main `templates.rs` 已改 `{power}`（4 个字符串漂移，需改）。
- `fix/content-alignment-fix @ 8efe924`：已撤回 lang（无 `content/lang`/`schema/lang.rs`），留 `NameSource` 端口；101 物种 id/26 群系/52 神力/52 tooltip/12 教学文本与 lang 0 失配。**P1-2** 其新增 2 条 origin myth（`origin_starfall` 星陨说、`origin_deep_sleeper` 沉眠说）lang 缺 4 键；`NameSource` 约定 `action.<id>.name`/`bld.` 与 `LocBundle`（`action.<key>`/`building.`）需适配；manifest 合并后 141 文件需重跑。
- `content-registry-addendum` 94 状态已对齐；`v0-04 ContentBundle` 未改（可直接转发 `Loaded.loc`）。

**测试/门禁（实跑）**：分支 `cargo fmt --check` ✅；`cargo test -p wb_data --locked` ✅ **103 passed**（33+3+9+12+13+8+20+4+1，与报告一致）；合 main（补 `source.rs` 后）fmt ✅、`clippy --workspace --all-targets --locked -- -D warnings` ✅ 0 warning、`wb_data` 108、`wb_sim content_bundle` 26、`wb_mod` 76 全过；`check_content.mjs` OK；`check_ron_balance.mjs` 140 files / 815,783 B。24 测试均实质断言，无假阳性；弱点：`t01` `>=1300` 未锁 1398、`t03` `>=`、`t05` toast/叙事仅查存在（脚本已补证逐字一致）。

**P1×2**：① `chron.power_{used,refused}` 4 字符串 `#{power}`→`{power}`；② alignment-fix 2 条 origin myth lore 键 + `NameSource` 适配 + manifest 重跑。
**P2×7**：`ui.observer.belief` 所知/Belief 义偏（沿自 sample）；报告 3 处数字（E-* 50→52、814,553→815,783、129 算式）与 `blessed`/shark/kraken 差异未登记；`display_key_for_loc("bld.<id>.name")` 双后缀；加载期不拒空 value + dup-key 消息反引号切分；测试宽断言；文案小不一致（1–3 vs 1–7、Fireseed/Firstfire、Greenbay Turtle、moon_mother）；`qps_ploc`/`string_budgets`/`W-*` 映射/生成脚本未入库（报告 O-8/9/11）。

**建议**：原分支可合并（已合）；后续小修一次：P1-1 4 字符串 + P2-2 报告数字 + P2-3/P2-5；alignment-fix 合并时做 P1-2。审校只读，未改源码/分支/main；临时 worktree `_review-lang-merge` 与 `_tmp_review_lang` 已清理，`E:\rust\target-review-lang` 保留。
