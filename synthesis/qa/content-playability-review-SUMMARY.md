# content-playability-review — 摘要

**任务**：`content-playability-review`（U40 可玩性 / 内容需求 / V0 垂直切片内容）。只读审校 game `content/`（101 物种 / 163 concrete / 104 规则 / 26 群系 / 52 神力 / 16 商品 / 12 配方 / 13 天气 / 14 灾害 / 12 建筑·科技·职业 / 101 谱系 / 122 lore / 52 tooltip），快照 main `53b5d43`→`1f5be7e`（`content/` 自 `46f4fda` 未变）。详版 `synthesis/qa/content-playability-review.md`（6,194 汉字）。

**结论：有条件通过，6.8/10；P0 × 4 / P1 × 12 / P2 × 10。**

- **实跑**：`cargo test -p wb_data --test content_pack --locked` **3 passed**（0 error；warnings 44 = 7 unknown-file + 8 rule-const + 27 no-subject-tag + 2 lint-hp）；`check_content` 0 error/35 warning；`check_batch2` 0/0；`recompute_prey_of --check` 101 物种/142 边/0 失配/0 环；`check_ron_balance` 138 文件 0 failed；独立 Python 全量复核计数/引用/平衡一致。
- **12 示范神力 id 对齐（✅ 0 差异）**：`raise/lower/rain/lightning_storm/fire/quake/meteor/spawn_person/heal/bless/curse/cancel_hazard` 全部存在于 `content/powers.ron` 52 条；中英文名、6 分类、半径/强度/冷却/参数与 `onboarding.ron` 52 tooltip、`feat/i6-powers-handlers` `POWER_DEFS` 三处逐条一致。
- **V0 内容判定**：数据底座**够用**（物种/diet/prey_of/群系/天气/灾害/神力/教学/叙事模板齐备）；**缺对齐层**——生境索引错位、物种 id 三源分裂、V0 神力口径不一致、内容投影契约不足。
- **P0**：① 生境索引错位（`wb_render::BIOME_BASE_COLORS` / 资产 terrain 旧 26 序 0=`deep_sea` vs `wb_world::BIOME_KEYS` / content 0=`rocky_wasteland` → 真实地图渲染全错）；② 物种 id 三源分裂（资产 45 个旧样例 id 仅 15 与 content 重合、86 缺精灵、无 `person`/建筑；V0-05/V0-06 内置 `rabbit`/`bird` 不在 content）；③ V0 神力不一致（V0-P08 要 `lightning`/`spawn_herd`，handler 只实现 `lightning_storm`/`spawn_person`；onboarding `v0_demo` 17 项中 12 项无 handler）；④ 投影缺口（`SpeciesView` 无 diet/prey_of/habitat/lod；`PowerDefView` 无名/描述/参数/图标；`onboarding.ron` 未加载）。
- **P1 要点**：无 `lang/zh_cn|en`（物种名仅在注释，仅 races 有 name_en）；无 `biome_fauna` 表且 V0-05 栖息群系与 content 不一致；`chronicle_templates.ron` 仅 8 条宏大模板缺 V0 类别（V0-17 内置兜底可跑）；23 张 `sm_*` 状态表无定义（dragon 引用 `sm_dragon`）；lore 悬空（神祇化身 3 / 种族起源 2 / 信仰圣地 9 / D-12 建筑·科技·职业·配方）；规则 4 个 tag 无物种携带；群系 forage 与 diet 104 组合缺口；图标 52 tooltip vs 资产 17 覆盖（35 缺，16×16 未达 32×32）；扩展域无 Rust schema；图鉴 88/189；V0 物种 LOD 冲突（deer/hare/fish=Stat）；abilities/effects 61 条未进 content（`content-registry-addendum` 在飞未提交）。
- **资产覆盖**：45/101（交集 15，资产独有 30，content 缺精灵 86，`person` 无图，无建筑帧，terrain 群系序错位）；UI 图标 WIP 39 个（仅 3 个 tooltip 别名）。
- **新增任务建议（3）**：`content-art-align`（P0，统一 id/群系序/补 V0 8 物种+person+建筑+32×32 图标）；`content-v0-projection`（扩 SpeciesView/PowerDefView、加载 onboarding + lang、补 V0 编年史模板与 `sm_dragon`）；`content-consistency-c1`（lore 引用、动态 tag、forage、abilities 落盘、文档计数）。
- **给主进程 3 建议**：① 裁决 content 101 id + `BIOME_KEYS` 序为唯一真源；② 收敛 V0 神力清单（建议 fire/rain/lightning_storm/spawn_person/bless/heal/meteor/quake）并同步 V0 文档/`v0_demo`；③ V0-04 合入前先扩内容投影，内容对齐打包为 `content-*` 任务。
- **局限**：未运行 `wb_app`/截图；seed 3271 的 deer/wolf 共现为静态推演；在飞 worktree 行号可能前进；审计期间主进程合并致 game HEAD 推进（`content/` 干净）。
