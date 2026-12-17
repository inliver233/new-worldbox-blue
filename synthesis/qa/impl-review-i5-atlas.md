# I5 `wb_render::atlas` 实现审校报告（task `i5-atlas`，commit `6661e8a`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i5-atlas`，分支 `feat/i5-atlas`，commit `6661e8a`（父 `1736fc8`，merge I4 wb_save）。`git diff --stat 1736fc8..6661e8a`：14 文件 / +8207 −0 —— `crates/wb_render/src/atlas/{mod,json,atlas_meta,anim,palette,artdef,registry}.rs`、`crates/wb_render/src/lib.rs`（+3）、`crates/wb_render/Cargo.toml`（+4：`[[bench]] atlas_bench`）、`crates/wb_render/benches/atlas_bench.rs`、`crates/wb_render/results/atlas_run{1,2,3}.txt`、`docs/I5_ATLAS_REPORT.md`；未改 `Cargo.lock`、根 `Cargo.toml`、其他 crate。
> **基线/主线变化（关键）**：分支报告（`docs/I5_ATLAS_REPORT.md:3`）写“从 `main` `85801d1` 创建”，**不实**——`6661e8a` 的父提交是 `1736fc8`（20:26），`85801d1`（20:36）不是其祖先（`git merge-base 6661e8a 85801d1 = 1736fc8`）。审校时 `main` 已前进到 **`3442e42`**，其中 **`4122a55` 已合入 `feat/i5-wbrender`**（`wb_render::{anim,atlas,camera,instance,layer,lighting,palette,quality,shaders,tiles,ui,vec}`，含 `crates/wb_render/src/atlas.rs`、`anim.rs`、`palette.rs`），其后又合入 `i6-audio`（`wb_render::audio`）等。**`6661e8a` 不含 i5-wbrender 内容**；与当前 `main` 合并存在**硬编译冲突**（见 §1、§3 P1-1）。
> 权威依据：`CONTRACTS-R0.md` v0.3.1 §3.1（`C-03/CRATE-08`、`C-03/BEVY-01`）、§4.5（`C-04/RENDER-*`）；蓝图 25 章 §2.1–§2.3/§3.1–§3.2/§5.1–§5.5/§8.1–§8.3/§10.1、10 章 §3.3/§6.1–§6.5/§7.4/§7.7、11 章 §5.2/§5.4/§5.4.1/§5.4.2/§5.6/§6.1、03 章 §4.10（26 `BiomeId`）；`prototype/artqa-pipeline`（`README.md`、`out/atlas/atlas.json`、`tools/lib/palette.mjs`、`packer.mjs`）；`synthesis/blueprint/{art-baseline-research.md,ext-research-art-tool-assets.md,ext-research-art-asset-sources.md}`；`game/docs/DEV_STANDARDS.md`。
> 审校方式：只读审查全部源码/测试/报告/结果；worktree 内实跑 fmt / clippy / test（`CARGO_TARGET_DIR=E:\rust\target-review-atlas`，不写 C 盘）；**在仓库外副本** `E:/rust/review-i5-atlas-merge{,2}`（`git archive` 解出，已清理）验证合并冲突、解决路径、真实 `prototype/artqa-pipeline/out/atlas/atlas.json` 解析探针与自定义动画 tag / 图标 ID 探针；`git merge-tree --write-tree`（只生成树对象，不改分支/工作区）比对当前 `main`。未修改游戏仓库任何文件，未做分支/提交写操作，未访问 `repos/`。
> 环境：rustc 1.100.1；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-atlas`；审校时 `main`=`3442e42`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 8.2 / 10｜P0×0、P1×4、P2×17。**

代码本身质量高：std-only、纯整数、确定性（无 HashMap 迭代序、诊断排序去重）、`#![forbid(unsafe_code)]`、零第三方依赖；`AtlasMeta` 解析/写出/校验、`AnimDef`/`AnimPlayer`、64 色板（与 10 §7.4 **64/64 逐项一致**，P60=`#ff3b30`）与查表换色、`ArtDef`、`SpriteRegistry`/`IconRegistry` 语义清晰；**50 个测试**与报告逐项吻合；fmt/clippy/`test --locked` 全绿；基准 3 次复跑与 `results/atlas_run1..3.txt` 及报告 §5 中位同量级可复现；真实原型 `atlas.json`（232 帧）解析成功且 `parse(to_json(a))==a`。

**4 条 P1（合并前须处理）**：

1. **P1-1 合并门禁（硬编译冲突）**：当前 `main`（`3442e42`，含 `4122a55` i5-wbrender）已有 `crates/wb_render/src/atlas.rs`，本分支新增 `crates/wb_render/src/atlas/mod.rs` + 子模块并 `pub mod atlas;` → `git merge-tree` 仅报 `lib.rs` 文本冲突，但**即使按常规解冲突，`cargo check` 仍报 `E0761: file for module 'atlas' found at both crates/wb_render/src/atlas.rs and crates/wb_render/src/atlas/mod.rs`**。已实测可解方案：把 main 的 `atlas.rs` 移为 `atlas/layout.rs` 并在 `atlas/mod.rs` `pub use layout::{AtlasBudget, AtlasFrame, AtlasPageSpec, MAX_ATLAS_PAGES, anchor_offset, frame_uv};`，`lib.rs` 取 main 块（已含 `pub mod atlas;`）→ 合并副本 `cargo test -p wb_render --locked` **144 passed + 1 doctest 全绿**。
2. **P1-2 与 main 已合入的 `wb_render::anim`/`palette` 类型/语义重复（须裁决单一真源）**：main 的 `anim.rs` 已有 `AnimState`（14 态、`tag()`、`from_tag` 仅规范名）、`AnimEventKind`（9 项含 `Death`）、`AnimEvent`、`AnimClip`、`AnimPlayer`（`start`/`advance(clip, now_ms)`）、`Gait`、`AnimLod`、`ArtTier`、`default_frames`/`default_clip`、`MAX_ANIM_FRAMES=16`；`palette.rs` 已有 `PALETTE: [[u8;3];64]`/`PALETTE_LEN`/`P60_INDEX`/`P60_RGB`/`UI_TOKENS`/`flash_for`/`BAYER_4X4`。本分支 `atlas::anim`/`atlas::palette` 另起一套（别名 `from_tag`、`AnimEventKind` 11 项 +`Sound`/`Spawn`、`AnimPlayer::tick(advance_ms)`、`AnimDef`、`MAX_ANIM_FRAMES=64`、`WORLD_PALETTE`/`PaletteId`/`PaletteSwap`）。合并后同 crate 并存两套同名类型/两份 64 色盘/两个帧数上限，且 `wb_app` 现用根导出 `wb_render::AnimState` 等 → 必须裁决：让 `atlas::anim` 复用 `crate::anim`（`AnimEventKind` 补 `Sound`/`Spawn`、`from_tag` 补别名）、`atlas::palette` 复用 `crate::palette`（或反向薄封装并保留 `Gait`/`AnimLod`/`default_clip` 等导出），统一 `MAX_ANIM_FRAMES` 与 `AnimPlayer` 时钟模型。
3. **P1-3 `SpriteRegistry::from_art_defs` 无法注入 `ArtContext`/自定义动画白名单**：`registry.rs:217` 写死 `ArtContext::empty()`、`registry.rs:242` 用 `anim.validate()`（空白名单）。探针实证：合法物种专属动画 `howl`（25 §5.2 允许白名单、§8.3 神话 `Circle/Approach/Attack/Rest`）经 `from_art_defs` 产出 **2 条 error**（`ART-INVALID-ANIM ... ART-ANIM-UNKNOWN-TAG`、`ART-INVALID-ARTDEF ... ART-UNKNOWN-ANIM`）；同时 `known_ramps`/`known_part_ids` 为 `None`，未知 ramp/部件 id 不报 `ART-UNKNOWN-RAMP`/`ART-UNKNOWN-PART`（ART-T09 要求）。建议加 `from_art_defs_with(atlas, entries, ctx: &ArtContext, anim_whitelist: &[&str])`（或 `RegistryOptions`），`from_art_defs` 保留空上下文默认；报告未披露此限制。
4. **P1-4 图标 ID 契约不一致（`icon_brush_size` 不可解析；`IconCategory` 缺 `brush`/`badge`）**：`IconCategory`（`registry.rs:283-307`）11 类缺 11 §5.2 规则 9 正则中的 `brush`、`badge`；`IconSources::placeholder` 把 `brush_size` 放进 `Spawn` 生成 `icon_spawn_brush_size`（`registry.rs:705-708`），而 11 §5.4/§5.4.1/§B.2 规范 ID 是 `icon_brush_size`。探针：`IconId::parse("icon_brush_size")` → `Err(UnknownPrefix)`；`IconId::new(Spawn,"brush_size")` → `icon_spawn_brush_size`；`IconId::parse("icon_power_strength")` → Ok。接入真实 `toolbar.ron` 后 ART-T06/T18 图标覆盖会出现假缺图/孤儿。

**P2×17 要点**：`hit`/`light_anchor`/`normals` 被忽略且往返丢失；9-slice 未建模且报告未提；神祇 64×64 画布被拒；5 阶 ramp 与 25 章示例不一致（蓝图示例含盘外色 `#8a6a48`）；占位生境 8/26 与 03 §4.10 冻结表不符、资源 `fruit` vs `icon_resource_berries`；`from_art_defs` 不检物种孤儿帧；`derive_from_sources` 静默丢弃非法 ID；`ICON-ORPHAN` 为 Warning 与模块头「孤儿图 = 构建失败」/ART-T18 矛盾；`AtlasMeta::issues` 缺 `group`/`anim`/帧名正则/同动画 anchor 一致检查；`to_json`/`to_ron` 字段与 artqa/25 样例差异（`utilization` 截断 0.0507 vs artqa 0.0508）；Aseprite `meta.slices[].pivot` 未解析；`set_dir` 不改帧名；`AnimPlayer` 每实例克隆 `AnimDef`+帧名字符串；`palette.rs:791` 库代码 `expect` 无 invariant 注释、`index_of` 忽略 alpha；`frames()` `as u16` 截断；基准注释「约 300 KiB」与 `attack` 基准口径；报告基线/行数小误。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 正确性（图集/动画/调色板/ArtDef/registry 语义） | 8.4 | 解析/校验/取帧/换色/诊断主体正确，真实原型 232 帧解析通过；`from_art_defs` 假阳/假阴（P1-3）；`hit/light_anchor/normals` 丢弃、神祇 64×64、9-slice、物种孤儿（P2）。 |
| 2. 契约一致性（JSON/RON/art.lock/图标计数/与 main 重叠） | 7.6 | 64 色与原型 RAMPS 17 条一致、`P60=#ff3b30`；与 main 的 `anim`/`palette`/`atlas` 重叠（P1-2）；`icon_brush_size`/`brush`/`badge`（P1-4）；ramp 示例、占位生境、utilization 舍入、art.lock 未纳入（open-2）。 |
| 3. 性能（复跑 3 次） | 8.6 | 解析 10.9 ms/1000 帧、校验 59.5 µs、查找 29.8 ns、walk tick 154.6 µs/10k、换色 231 ns 与报告同量级；解析为离线一次开销合理；`attack` 基准多为 finished 快路径（P2-15）。 |
| 4. API 稳定性/分层 | 7.8 | `atlas` 纯 std、无 wgpu/窗口/`wb_core` 依赖、`forbid(unsafe_code)`；`pub mod json`/`parse_json` 暴露面偏大；与 main 两套同名类型；无 RON 解析器时 `to_ron` 无解析方（open-3）；`from_art_defs` 上下文缺口。 |
| 5. 测试充分性（50 条） | 8.6 | 断言具体（数值/边界/往返/对拍/确定性/ART-T13 正反例/1000 帧）；缺自定义 tag 白名单、`ArtContext` 跨表、神祇 64×64、`icon_brush_size`、物种孤儿、真实 artqa 样本夹具。 |
| 6. 代码质量 | 8.6 | 命名/文档/模块边界清晰；`palette.rs:791` expect、`frames()` 截断、`set_dir` 脚枪、`json.rs:331` 注释、`AtlasRules` 与 `self.gutter` 脱钩。 |
| 7. 报告一致性 | 8.0 | 范围/测试/基准/门禁/开放问题基本诚实；基线 `85801d1` 不实、`lib.rs +2` 实为 +3、未披露与 i5-wbrender 的模块与类型重叠、§3.1 覆盖声明略高估。 |
| 8. 可合并性 | 6.5 | 与当前 main 文本冲突 1 处 + **E0761 模块冲突** + 语义重复；已实测解决路径（144 tests 全绿），但需主进程裁决模块布局与单一真源。 |
| **总评** | **8.2 / 10** | 代码达标；**合并前须解 P1-1（模块冲突）并裁决 P1-2（类型去重）**，P1-3/P1-4 建议随合并补丁修。 |

---

## 1. 独立复核结果（实跑）

| 命令 / 探针 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过（exit 0） |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（exit 0；增量 3.6 s） |
| `cargo test -p wb_render --locked` | **50 passed; 0 failed**（json 3 / palette 9 / anim 13 / artdef 5 / atlas_meta 12 / registry 8），doctest 0 |
| `cargo test --workspace --locked` | 全过（wb_core 120+4+3+2+5、wb_path 64、wb_save 53、wb_render 50 等；exit 0） |
| `cargo tree -p wb_render --locked --offline -e normal` | 仅 `wb_api`、`wb_core`（零第三方；`Cargo.lock` 未变） |
| unsafe 扫描（`src/atlas/`、`lib.rs`、`benches/`） | 0 命中（`#![forbid(unsafe_code)]`） |
| clippy `-W clippy::unwrap_used -W clippy::expect_used` | 库代码仅 `palette.rs:791` 的静态 ramp `expect`（测试代码多处）；见 P2-13 |
| 真实原型样本探针：`prototype/artqa-pipeline/out/atlas/atlas.json`（232 帧） | `from_json_str` 成功：`name=atlas version=1 pages=1 frames=232 gutter=2 border=2 algo=skyline page_size=2048×2048`，`source_hash=sha256:1129e8…74b5` 与原型一致；`validate()` 报 **48 条 `ATLAS-DIR-W`**（原型含 48 个 `w` 帧，默认规则禁落盘 `w`，与 ART-T16 一致）；`page_stats`: `frame_count=232 used_px=212992 utilization_bps=507`（原型 `utilization=0.0508`，本实现写 `0.0507`，截断差异）；`to_json()` 往返 `a==b`；`SpriteRegistry`: len=232、4 个物种（wolf/bird/goblin/slime）；`with_events=128 with_anchor=192 with_pivot=0 dir_none=40` |
| 自定义 tag 探针（`ArtDef.anims=["howl"]` + `AnimDef("howl")`） | `from_art_defs` 产出 2 条 error：`ART-INVALID-ANIM wolf:howl: ART-ANIM-UNKNOWN-TAG`、`ART-INVALID-ARTDEF wolf: ART-UNKNOWN-ANIM`（见 P1-3） |
| 图标 ID 探针 | `IconId::parse("icon_brush_size") = Err(UnknownPrefix)`；`IconId::new(Spawn,"brush_size") = "icon_spawn_brush_size"`；`IconId::parse("icon_power_strength") = Ok("icon_power_strength")`（见 P1-4） |
| 基准 3 次复跑（预编译 bench 二进制，见下表） | 与 `results/atlas_run1..3.txt` 及报告 §5 同量级；报告 3 次中位逐项复算吻合（见 §3） |
| `git merge-tree --write-tree --messages main 6661e8a` | 仅 `crates/wb_render/src/lib.rs` 文本冲突；解冲突后 `cargo check -p wb_render` **失败 E0761**（`atlas.rs` 与 `atlas/mod.rs` 并存） |
| 合并副本方案验证（仓库外，已清理） | 把 main `atlas.rs` → `atlas/layout.rs` + `atlas/mod.rs` 追加 `pub use layout::{...}`；`lib.rs` 取 main 块 → `cargo test -p wb_render --locked` **144 passed + 1 doctest 全绿**（main 94 + 本分支 50） |

**基准复跑（本机，3 次完整运行，每项内部 3 次取中位；与报告 §5 对照）**

| 指标 | 复跑 run1 / run2 / run3 | 复跑中位 | 报告 3 次中位 | 结论 |
|---|---|---:|---:|---|
| 解析 1000 帧（JSON 440.1 KiB） | 7113.4 / 11256.4 / 10943.7 µs | 10943.7 µs | 10513.7 µs | 同量级（+4%）；run 间波动受并行负载影响 |
| 校验 1000 帧 | 59.0 / 59.5 / 107.3 µs | 59.5 µs | 103.0 µs | 同量级（更快） |
| 帧查找 10k 次 | 22.3 / 29.8 / 33.0 ns | 29.8 ns | 31.6 ns | 一致 |
| 动画 tick walk 10k 次 | 90.1 / 154.6 / 163.3 µs | 154.6 µs | 162.6 µs | 一致 |
| 动画 tick attack 10k 次 | 72.1 / 97.3 / 82.0 µs | 82.0 µs | 87.6 µs | 一致（口径见 P2-15） |
| 换色 `apply_indices` 16×16 | 231.3 / 165.8 / 331.8 ns | 231.3 ns | 263.1 ns | 一致 |
| 换色 `apply_indices_in_place`（含 clone） | 292.3 / 99.6 / 220.9 ns | 220.9 ns | 175.2 ns | 同量级（波动大） |

报告 §5 的“3 次中位”复算核对：解析 `[11024.2, 10513.7, 9629.0] → 10513.7` ✓；校验 `[120.5, 103.0, 82.8] → 103.0` ✓；查找 `[31.7, 31.6, 29.9] → 31.6` ✓；walk `[163.7, 152.6, 162.6] → 162.6` ✓；attack `[87.1, 90.6, 87.6] → 87.6` ✓；换色 `[263.1, 298.2, 253.8] → 263.1` ✓；原地 `[175.2, 179.9, 132.3] → 175.2` ✓；各 run 内部 3 次中位也与 `results/atlas_run*.txt` 原始行逐项吻合（如 run1 解析 `11850.1/11024.2/10685.5 → 11024.2`）。

---

## 2. 检查项逐条结论

### 检查项 ① 正确性

**结论：PASS（主干）+ PARTIAL（P1-3、P2-1～P2-5、P2-8、P2-11、P2-14）**

| 子项 | 证据 | 结果 |
|---|---|---|
| `AtlasMeta`/`FrameMeta` 解析（artqa `atlas.json` + RON 别名 + json-hash 对象映射） | `atlas_meta.rs:1145-1251`、`1265-1417`；真实原型 232 帧探针解析成功、往返相等；`to_json`/`to_ron` 固定字段顺序确定性（`atlas_meta.rs:248-487`） | PASS（P2-9/P2-10 差异） |
| 图集校验（越界/重叠/gutter/重名/缺页/旋转/裁剪/锚点/pivot/POT/时长/`w` 方向） | `atlas_meta.rs:505-719`：x 排序 sweep（`active.retain(right+gutter > cur.x)` 正确）；`conflicts_with(pad)` 对 `gap < pad` 报 `ATLAS-GUTTER`（恰为 gutter 合法）；`ATLAS-TRIM-MISMATCH` 校验 `rect`/`spriteSourceSize` 与 `sourceSize` 一致；18 个码与报告 §3.1 表一致 | PASS（P2-8 缺口） |
| 9-slice | `FrameMeta`/`AtlasMeta` 无 slice/`center` 字段；报告未提；11 §6.1/§8.5 要求 UI 面板 Aseprite 9-patch（`ui_<widget>_<state>_<slice>`） | **缺口（P2-2）** |
| anchor / pivot | `anchor`/`pivot` 均解析、`effective_anchor()=anchor.or(pivot)`（`atlas_meta.rs:145-147`）；默认校验锚点/pivot 在源画布内；`anchor.y ≥ 内容最高点` 与同动画一致需像素/跨帧，报告 §3.1 已说明像素部分；但 Aseprite `meta.slices[].keys[].pivot` 未解析（仅每帧 `pivot` 别名，`atlas_meta.rs:1352`） | PASS（P2-10） |
| hit frame / 10fps 事件 | `DEFAULT_FPS=10`、`DEFAULT_FRAME_MS=100`（`anim.rs:22-24`）；`AnimEventKind` 11 项（10 章 8 + `Death` + `Sound`/`Spawn`，open-11 已标注待裁）；`AnimPlayer::tick` 累计整数毫秒取帧、首次 `tick(0)` 发帧 0 事件、跨帧按进入顺序、循环回绕累加并重发帧 0、一次性到末帧 `finished` 不再发事件、超大 advance 整循环快进 O(帧数)、0 时长帧 1 ms 兜底（`anim.rs:877-955`）；ART-T13 规则：`fight` 恰 1 个在范围 `hit`、`walk/run` 2 个 `footstep`、`hurt` 有 `hurt`、`dead` 末帧 `corpse`、`work_*` 有 `impact`、`spawn/emerge` 有 `emerge`（`anim.rs:558-641`）；`looped` 与状态默认一致（`anim.rs:135-147,503-517`） | PASS |
| 调色板 / 换色 | `WORLD_PALETTE_HEX` 与 10 §7.4 **64/64 一致**、两两唯一、`P60=#ff3b30`、`P22=#318a99`、`P02=#2a1a12`、`P08=#ffffff`（程序化比对 0 差异）；原型 `palette.mjs` 17 条 RAMPS 与代码逐项一致；`PaletteSwap::from_ramps` 等长非空、保护 P02/P08 源、只改索引缓冲；`apply_indices`/`in_place` 一致 | PASS（P2-4 ramp 示例差异、P2-13） |
| `ArtDef` | `template` 9 + `mythic`、`PART_SLOTS` 12、`scale_x100 ∈ {60,75,100,125,150}`、`hit_body` 格×10、`palette_series`/`parts`/`anims` 校验、`ArtContext` 跨表（`artdef.rs:20-437`）；与 25 §2.3 `art: Art(...)` 样例一致 | PASS（P2-3 神祇 64×64） |
| `SpriteRegistry` / `IconRegistry` | `from_atlas` O(1) 查表、物种归集；`from_art_defs` 缺帧/缺 AnimDef/别名 `attack↔fight`/非法 ArtDef/AnimDef、诊断 `(code,subject,message)` 排序去重；`IconId` 校验、`derive_from_sources` 并集、`missing_in_atlas`/`orphans_in_atlas`/`coverage` 确定性 | PASS（P1-3、P1-4、P2-6、P2-7、P2-8） |
| `AnimLod` / `Gait` 缺失 | 报告 §7 open-5/6 明确标注未在 `AnimPlayer` 实现；且当前 main 的 `wb_render::anim` 已实现 `Gait`/`AnimLod`/`default_clip`（P1-2 合并后应复用，而非重写） | 已标注（P1-2） |

### 检查项 ② 契约一致性（JSON vs RON 镜像、art.lock、hash/版本、图标占位差 3）

**结论：PARTIAL（P1-2、P1-4、P2-4、P2-5、P2-9、P2-10）**

- **JSON ↔ RON 镜像**：`to_json()` 为 artqa 风格（多写 `pivot`、`pages[].name`）；`to_ron()` 为文本镜像（`atlas_meta.rs:378-487`），与 25 §2.3 `Frame(...)` 样例相比用 `frame:`（一致）、多 `pivot`/`tier`、`Page` 多 `name`/`used_px` 而少 `utilization`，缺 `hit`/`light_anchor`/`normals`；仓内无 RON 解析器（open-3 已披露），`to_ron` 输出无任何解析方；`parse(to_json(a))==a` 仅对已建模字段成立。真实原型 `atlas.json` 探测 `utilization` 由 `bps=507` 截断为 `0.0507`（artqa `toFixed(4)` 为 `0.0508`）。
- **`art.lock.json` 与 hash/版本**：`AtlasMeta.source_hash` 字段可解析/写出、`version` u32 保留；`art.lock.json`（逐帧 `palette_hash/silhouette_hash/frame_hash`、`w/h/rect/anchor/duration_ms/events/ai_assisted`）未建模（open-2 已披露）；`source_hash` 无格式校验（`sha256:`+64 hex），ART-T19「`source_hash` 与 lock 一致」尚无法校验；`hashes` 字段解析时忽略（按设计归 lock）。
- **图标占位 170/278/430 与复用去重差 3（任务重点，已独立复算）**：
  - 11 §5.4 逐项和 `5+5+51+16+6+4+5+40+26+5+10 = 173`（40 物种）**未去重**：神力 D 组 `spawn_person`/`spawn_tree`/`spawn_building` 与投放工具组 `icon_spawn_person/tree/building` 是同一图标 ID，被计两次 → 并集唯一数 `173 − 3 = 170`；148 物种 `133+148−3 = 278`；300 物种 `133+300−3 = 430`（≥400 ✓）。本实现 `130 + n` 与 `duplicates_merged = 3`（测试断言）正确，且与 ART-T06/T18「并集、无重复、无孤儿」口径一致。另 11 §5.4 注「另 1 角标 `icon_power_strength`」未纳入占位（+1 → 171/279/431），报告 open-7 已披露。**影响**：仅文档数字，建议 R2 把 11 §5.4 的 `≈173/281/433` 改为 `130+n` 或注明去重 3 与角标 1；代码无需改。
  - 但占位清单另有 ID 偏差：`brush_size` 生成 `icon_spawn_brush_size` 而 11 章规范为 `icon_brush_size`（P1-4）；资源 `fruit` 而 fusion-notes §B.5 为 `icon_resource_berries`；占位生境 8/26 不在 03 §4.10 冻结 `BiomeId`（P2-5）。
- **版本/依赖/边界**：`Cargo.lock` 未改、`wb_render/Cargo.toml` 仅加 `[[bench]]`；`lib.rs` 仅加 `pub mod atlas;`（+3 行，报告写 +2）；未越界改其他 crate/根配置。

### 检查项 ③ 性能

**结论：PASS（附 P2-12、P2-15）**

- 复跑 3 次见 §1 表：解析 1000 帧 ~10.9 ms（≈40 MiB/s）、校验 ~59.5 µs、查找 ~29.8 ns、walk tick 154.6 µs/10k（15.5 ns/tick）、attack 82.0 µs/10k、换色 231 ns/帧（0.90 ns/px）、原地 221 ns（含 256 B clone）；与报告同量级、可复现（本机并行审校负载导致 run 间 ±30% 波动，报告已注明 ±15% 背景负载）。
- 解析为通用 `JsonValue` 值树（每帧 ~30 次分配），离线/加载期一次 ~10 ms；R4 4,060 帧约 40 ms，可接受（open-8 已披露）。
- `AtlasMeta::issues` 重叠/gutter 用 x 排序 sweep（典型 O(n log n)，`atlas_meta.rs:675-717`）；1000 帧 59–103 µs 合理。
- `AnimPlayer::tick` 每次 `Vec::new()` 无事件时不分配；快进 O(帧数)。
- P2-12：`AnimPlayer` 每实例 `def.clone()` + `Vec<String>` 帧名（8 帧 walk = 8 次 `format!` 分配）；20k 实体生成/切换开销未测。P2-15：`attack` 基准 10k 次中约 9,975 次只走 `finished` 早退（400 ms 播完后），8.8 ns/tick 不代表一次性播放；bench 头注释「约 300 KiB」实为 440.1 KiB。

### 检查项 ④ API 稳定性/分层

**结论：PARTIAL（P1-2、P1-3；P2-12、P2-13）**

- `wb_render::atlas` 仅用 `std`（`std::collections`/`std::fmt`），**不依赖 wgpu/窗口/bevy/wb_core/wb_api**；`wb_render` 依赖仍仅 `wb_core`/`wb_api`；`#![forbid(unsafe_code)]`；纯数据+查询+确定性状态机，无墙钟/RNG/IO；`HashMap` 仅用于查表（`SpriteRegistry.frames`、`seen_names`、`missing_in_atlas` 的 `HashSet`），输出顺序由 `BTreeMap`/`Vec`/排序决定 ✓。
- **可替换性/无 RON 解析器时**：`AtlasMeta::from_json_str` 是唯一加载入口；`to_ron()` 只出文本；`AtlasMeta`/`ArtDef`/`AnimDef` 未派生 serde，而 `C-03/CRATE-03` 禁止 `wb_data → wb_render`、`C-03/CRATE-08` 的 `wb_render` 允许依赖不含 `wb_data` → 真实 `atlas_*.ron`/`species_art.ron` 无法直接载入这些类型，需在 `wb_app`（L4）做 RON→这些类型的转换层，或经依赖授予给 `wb_render` 加 serde/ron；报告 open-3 已披露“未写 RON 解析器”，建议把该依赖方向约束一并写明。
- **与 main 已有 API 重叠**：见 P1-2（两套 `AnimState`/`AnimEventKind`/`AnimPlayer`/`AnimClip` vs `AnimDef`、两套 64 色盘、`MAX_ANIM_FRAMES` 16 vs 64、`from_tag` 别名差异）。
- **pub 面**：`pub mod json` + `pub use json::{JsonError, JsonValue, parse as parse_json}` 把内部 JSON 解析器暴露到公共 API；`JsonValue`/`parse_json` 仅 `atlas_meta` 内部使用，建议 `pub(crate)`（`JsonError` 因 `AtlasParseError::Json(JsonError)` 需公开）。
- `from_art_defs` 上下文缺口见 P1-3；`set_dir` 只改 `flip_x` 不改帧名（`anim.rs:848-851`）见 P2-11。

### 检查项 ⑤ 测试充分性（50 条）

**结论：PASS（附测试缺口）**

- 数量与分布：json 3 / palette 9 / anim 13 / artdef 5 / atlas_meta 12 / registry 8 = **50**（`cargo test -p wb_render --locked` 实跑 50 passed），与报告 §4 表逐项吻合。
- 质量：断言具体（64 色唯一与 hex↔RGBA 逐项、P60/P02、P22 不撞色；5/9 阶换色映射逐项；P02/P08 保护；16×16 索引帧原地/非原地一致与确定性；越界索引原样；walk 事件时间点 t=0/400/800 回绕；attack 命中帧/结束态/reset；hurt `tick(0)`/大步长补发；u32::MAX 快进确定性；事件上限 64；空动画/0 时长；双实例 2000×10 ms 确定性；`ArtDef` 各字段正反例与 12 槽位/9 模板/scale 档位/16 段边界；`AtlasMeta` 重叠/gutter 贴边/对角线、越界/零尺寸/零页、重名/缺页/重复页、旋转/裁剪/`w`/锚点/pivot、POT/时长 39/301/40/300、多页/64×48/65×49、1000 帧往返；registry 查表/缺帧 3 方向/别名/空图集 12 缺帧/诊断确定性、占位计数 170/278/430、缺失/孤儿/覆盖、严格注册/字典序）。
- 缺口（对应 P1-3、P1-4、P2-1～P2-3、P2-5、P2-6、P2-8、P2-10）：无自定义动画 tag 白名单 + `ArtContext` 跨表用例（P1-3 漏网）、无神祇 64×64 画布、无 `icon_brush_size`/`brush`/`badge`、无物种孤儿帧、无 `hit`/`light_anchor`/`normals`、无真实 `prototype/atlas.json` 夹具测试、无 `to_ron` 解析对拍（无解析器）、无 `AtlasMeta::issues` 对 `group`/`anim`/帧名正则检查。

### 检查项 ⑥ 代码质量

**结论：PASS（附 P2-11～P2-15）**

- 命名/文档/模块边界清晰；公开项均有文档注释（workspace `missing_docs=warn` 在 `-D warnings` 下通过）；无 `unsafe`；无 `unwrap()`（库代码仅 `palette.rs:791` 静态表 `expect`，见 P2-13）；除 `from_art_defs` 的 `anim.validate()` 外无空白名单问题；无溢出/越界风险（`Rect::right/bottom` u32、`conflicts_with` pad u32、`Size::area` u32 不溢出 65535²；`AnimPlayer` 快进用 u64 中间量并饱和）。
- 小问题：`anim.rs:419-421` `frames()` `len() as u16` 截断；`json.rs:331` 注释“零拷贝”实为 `to_string()` 一次拷贝；`palette.rs:661-667` `index_of` 按 `pack_rgb` 忽略 alpha（文档写“按 RGBA 查”）；`AtlasRules::default().min_gutter=2` 不读 `AtlasMeta.gutter`（`gutter:1` 的图集用默认 `validate()` 会按 2 报 `ATLAS-GUTTER`，需 `AtlasRules::fx()`/自定规则）。

### 检查项 ⑦ 报告一致性

**结论：PARTIAL（P2-16）**

- 诚实项：范围（14 文件）、行数（mod 238 / json 553 / atlas_meta 2189 / anim 1576 / palette 1142 / artdef 692 / registry 1332 / bench 275）、50 测试分布、基准 7 项 3 次中位、门禁命令、11 条 open（PNG/art.lock/RON/像素级/AnimLod/Gait/图标计数/JSON 性能/渲染侧/许可/Sound-Spawn 事件）均与实测吻合；`to_ron` 标明“非 RON 解析器产物”；`Sound`/`Spawn` 标明待主进程裁决。
- 不实/遗漏：
  1. `docs/I5_ATLAS_REPORT.md:3` “从 `main` `85801d1` 创建”不实（实际父 `1736fc8`，`85801d1` 非祖先）。
  2. `:153` “合并 feat/i5-wbrender 时若其也改 lib.rs/Cargo.toml，本分支只占 pub mod atlas; 一行与 [[bench]] 四行”——低估：与 main 的 `src/atlas.rs` 模块文件冲突（E0761）且 `anim`/`palette` 类型重复（P1-1/P1-2）。
  3. §3.1 “ART-T02/T09/T12/T13/T16/T18 的元数据部分已覆盖”略高估：`group` 非空/同组同页、`anim ∈ AnimState`、帧名正则（ART-T17）、同动画 anchor 一致（ART-T14 元数据部分）未校验；ART-T09 的未知 ramp/部件在 registry 路径未校验（P1-3）。
  4. §1 表 `src/lib.rs` 写 `+2` 实为 `+3` 行；§2.3 “25 章示例 5 阶”与 25 §3.1/§7.1 示例值不一致（P2-4）；未列 `hit`/`light_anchor`/`normals` 丢弃、9-slice、神祇 64×64、占位生境偏差、`icon_brush_size` 到 open 清单。

### 检查项 ⑧ 门禁与基准复核

见 §1 表：fmt ✓、clippy `--workspace --all-targets --locked -- -D warnings` ✓、`test -p wb_render --locked` 50 ✓、`test --workspace --locked` ✓、基准 3 次复跑与报告同量级且报告中位逐项复算吻合、依赖树零第三方、无 unsafe。

---

## 3. 问题清单（按严重度）

### P0（无）

### P1（4）

| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| P1-1 | **合并当前 main 后编译失败（E0761）**：main（`3442e42`，含 `4122a55` i5-wbrender）有 `crates/wb_render/src/atlas.rs`，本分支有 `crates/wb_render/src/atlas/mod.rs` + 子模块并 `pub mod atlas;`；`git merge-tree` 只报 `lib.rs` 冲突，但常规解冲突后 `cargo check` 报 `file for module 'atlas' found at both atlas.rs and atlas/mod.rs`。报告基线 `85801d1` 不实（实际 `1736fc8`） | `crates/wb_render/src/lib.rs`（冲突）；`crates/wb_render/src/atlas.rs`（main）vs `src/atlas/mod.rs`（分支）；`docs/I5_ATLAS_REPORT.md:3,153` | 合并时二选一：**推荐**把 main 的 `atlas.rs` 移入 `atlas/layout.rs` 并在 `atlas/mod.rs` `pub use layout::{AtlasBudget, AtlasFrame, AtlasPageSpec, MAX_ATLAS_PAGES, anchor_offset, frame_uv};`；`lib.rs` 取 main 块（已有 `pub mod atlas;` 与 `pub use atlas::{...}`），不再重复加 `pub mod atlas;`；`Cargo.toml` 追加 `[[bench]] atlas_bench`。已实测合并副本 `cargo test -p wb_render --locked` 144 passed + 1 doctest 全绿。修正报告基线说明 |
| P1-2 | **与 main 已合入的 `wb_render::anim`/`palette` 重复且语义不一致（单一真源被破坏）**：main 已有 `AnimState`(14 态，`tag()`，`from_tag` 仅规范名)、`AnimEventKind`(9 项含 `Death`，无 `Sound`/`Spawn`)、`AnimEvent`、`AnimClip`、`AnimPlayer`(`start`/`advance(clip, now_ms)`)、`Gait`、`AnimLod`、`ArtTier`、`default_clip`/`default_frames`、`MAX_ANIM_FRAMES=16`、`PALETTE:[[u8;3];64]`/`P60_INDEX`/`P60_RGB`/`UI_TOKENS`/`flash_for`；本分支 `atlas::anim`/`atlas::palette` 另起 `AnimState`(带别名)、`AnimEventKind`(11 项)、`AnimPlayer::tick(advance_ms)`、`AnimDef`、`MAX_ANIM_FRAMES=64`、`WORLD_PALETTE`/`PaletteId`/`PaletteSwap`。`wb_app` 现用根导出 `wb_render::{AnimState,...}` | `crates/wb_render/src/atlas/anim.rs:34,42-181,742-956`；`src/atlas/palette.rs:100-450`；main `crates/wb_render/src/{anim,palette}.rs` | 主进程裁决单一真源：`atlas::anim` 复用 `crate::anim::{AnimState, AnimEventKind, AnimEvent}`（`AnimEventKind` 增 `Sound`/`Spawn` 或删；`AnimState::from_tag` 增 `attack/death/gather/harvest/build/craft` 别名），`atlas::palette` 复用 `crate::palette::{PALETTE, ...}`（或让 `anim`/`palette` 改为对 `atlas` 的薄封装并保留 `Gait`/`AnimLod`/`default_clip` 等既有导出）；统一 `MAX_ANIM_FRAMES`（16 或 64）与 `AnimPlayer` 时钟模型（`tick(dt)` vs `advance(now_ms)`）；报告 open-5/6 的 `AnimLod`/`Gait` 可改为复用 main 已有实现 |
| P1-3 | **`SpriteRegistry::from_art_defs` 写死 `ArtContext::empty()` 与空白名单**：`entry.art.validate(&ArtContext::empty())` 不校验 `known_ramps`/`known_part_ids`（未知 ramp/部件不报 `ART-UNKNOWN-RAMP`/`ART-UNKNOWN-PART`，ART-T09 假阴）；`anim.validate()` 空白名单使 25 §5.2 允许的物种专属 tag（`howl`/`graze`、§8.3 神话 `Circle/Approach/Attack/Rest`）被报 `ART-ANIM-UNKNOWN-TAG` + `ART-UNKNOWN-ANIM`（探针：`howl` 产生 2 条 error，ART-T11 假阳）。API 无参数可传上下文/白名单 | `crates/wb_render/src/atlas/registry.rs:213-268`（`:217`、`:242`）；`anim.rs:429-431`；`artdef.rs:173-176,328-348` | 增加 `from_art_defs_with(atlas, entries, ctx: &ArtContext, anim_whitelist: &[&str]) -> (Self, Vec<Diagnostic>)`（或 `RegistryOptions { ctx, anim_whitelist }`），内部用 `art.validate(ctx)` 与 `anim.validate_with_whitelist(anim_whitelist)`；`from_art_defs` 保持默认空上下文；补自定义 tag + 未知 ramp/part 的测试；报告 §2.4/§7 补披露 |
| P1-4 | **图标 ID 契约不一致**：`IconCategory`（11 类）缺 11 §5.2 规则 9 正则中的 `brush`、`badge`；`IconSources::placeholder` 将 `brush_size` 放 `Spawn` 生成 `icon_spawn_brush_size`，而 11 §5.4/§5.4.1/§B.2 规范为 `icon_brush_size`；`IconId::parse("icon_brush_size")` → `Err(UnknownPrefix)`（探针）；`icon_power_strength` 可解析但占位未含（open-7 已披露） | `crates/wb_render/src/atlas/registry.rs:283-307,399-410,705-708` | 补 `IconCategory::Brush`（与 `Badge`）或把 `brush_size` 的规范 ID 定为 `icon_brush_size`（`IconId::parse` 接受 `icon_brush_` 前缀）；修正占位清单与测试；报告 §2.4 补记 |

### P2（17）

| ID | 问题 | 位置 |
|---|---|---|
| P2-1 | 25 §2.3 的 `hit`、`light_anchor`、`normals` 解析时忽略且 `to_json`/`to_ron` 不写出（真实原型 `atlas.json` 有 65 处相关键）→ 往返静默丢失；建筑 `light_anchor`（AT-30 必填）与逐帧 `hit` 无承载字段；报告 §2.1 一句带过、未入 §7 open | `crates/wb_render/src/atlas/atlas_meta.rs:6-7,77-116,1265-1417,248-487`；蓝图 25 §2.3 字段表 |
| P2-2 | 9-slice 未建模且报告未提：11 §6.1/§8.5 UI 面板用 Aseprite slice 9-patch（`center` 矩形，`ui_<widget>_<state>_<slice>`）；`FrameMeta`/`AtlasMeta` 无 slice/center 字段 | `crates/wb_render/src/atlas/atlas_meta.rs:77-116`；报告 §2/§7 |
| P2-3 | 神祇 64×64 画布被拒：`MAX_CREATURE_CANVAS=64×48` 且 `AnimDef::validate` 对 `>64×48` 报 `CanvasTooLarge`；25 §2.1/§8.3「主体 ≤64×48（**仅神祇可 64×64**，超限拆分段）」；`artdef.rs:20` 注释自己写了“神祇可 64×64”与实现矛盾 | `crates/wb_render/src/atlas/artdef.rs:20-21`；`anim.rs:527-540`；报告 §2.2 |
| P2-4 | 5 阶 ramp 与 25 章示例不一致：`fur_wolf` 代码 `P13,P14,P15,P44,P16`（25 §3.1/§7.1 示例 `#2b1d14,#5a3a22,#8a6a48,#c9a06a,#efdcb2`，其中 `#8a6a48` 不在 P01–P64，属蓝图笔误，`#efdcb2`=P20）；`cloth_blue` 代码 `P57,P59,P22,P23,P61`（25 §7.1 示例 = P57,P58,P59,P23,P61）；报告 §2.3 称“25 章示例 5 阶” | `crates/wb_render/src/atlas/palette.rs:793-810`；25 §3.1/§7.1；报告 §2.3 |
| P2-5 | 图标占位其余 ID 偏差：资源 `fruit` vs fusion-notes §B.5 `icon_resource_berries`；占位生境 8/26 不在 03 §4.10 冻结 26 `BiomeId`：多 `taiga/snowfield/ocean/ice_sheet/sea_ice/glacier/mangrove/marsh`，缺 `rainforest/pine/mountain/volcano/stream/falls/pond/ice`（计数仍 26，不影响 170/278/430） | `crates/wb_render/src/atlas/registry.rs:809-843`；11 §B.5；03 §4.10 |
| P2-6 | `from_art_defs` 不检测物种孤儿帧：atlas 中 `group=species/<id>` 但不属于任何 `ArtEntry` 的帧无诊断（ART-T18 双向覆盖只做“缺失”方向）；`IconRegistry` 有 `orphans_in_atlas`，`SpriteRegistry` 无对应 | `crates/wb_render/src/atlas/registry.rs:213-268,137-206` |
| P2-7 | `IconRegistry::derive_from_sources` 静默丢弃非法 ID（`if let Ok(icon)`）：大写/空/含非法字符的 id 不产生诊断，静默少图标，ART-T06 覆盖会被骗过 | `crates/wb_render/src/atlas/registry.rs:550-588` |
| P2-8 | `AtlasMeta::issues` 元数据校验缺口：未查 `group` 非空与“同组同页”（25 §2.3 表）、未查 `anim ∈ AnimState`/白名单（ART-T02）、未查帧名正则（ART-T17）、未查同动画 anchor 一致（ART-T14 元数据部分）；报告 §3.1 “ART-T02/T09/… 元数据部分已覆盖”略高估 | `crates/wb_render/src/atlas/atlas_meta.rs:505-719`；报告 §3.1 |
| P2-9 | `to_json`/`to_ron` 与 artqa/25 样例差异：`to_json` 多写 `pivot`、`pages[].name`；真实原型 `utilization` 由 `bps=507` 截断写 `0.0507`（artqa `toFixed(4)` 为 `0.0508`）；`to_ron` 用 `frame:`、多 `pivot`/`tier`/`Page.name`/`used_px`，缺 `utilization`/`hit`/`light_anchor`/`normals`，且仓内无解析方（open-3） | `crates/wb_render/src/atlas/atlas_meta.rs:248-487,219-245`；`prototype/artqa-pipeline/tools/lib/packer.mjs:181-183,432,442` |
| P2-10 | Aseprite json-hash `meta.slices[].keys[].pivot` 未解析：仅支持每帧 `pivot` 别名（`opt_point(..., "pivot")`），根 `meta` 整体忽略；报告 §3 表把 `pivot` 行写成“Aseprite `slices[].pivot`”易误读为已支持 | `crates/wb_render/src/atlas/atlas_meta.rs:1145-1251,1351-1352`；报告 §3 |
| P2-11 | `AnimPlayer::set_dir` 只改 `flip_x` 不改帧名：`for_entity(def, id, Dir::E)` 后 `set_dir(Dir::N)`，`frame_name` 仍为 `_e_` 帧（取错帧）；代码注释已写“只改翻转位，不改帧命名”，但 API 名易误用 | `crates/wb_render/src/atlas/anim.rs:848-851`（测试 `1496-1539` 只断言 `flip_x`） |
| P2-12 | `AnimPlayer` 每实例克隆整个 `AnimDef` + `Vec<String>` 帧名（walk 8 帧 = 1 次 def clone + 8 次 `format!` 分配）；报告 §5 只测 tick，未测 20k 实体 spawn/状态切换内存与耗时 | `crates/wb_render/src/atlas/anim.rs:772-804` |
| P2-13 | 库代码 `expect` 无 invariant 注释（`Ramp::from_codes(...).expect(...)`，`clippy::expect_used` 命中；DEV_STANDARDS §4“expect 仅用于加载期已校验不变量并写 `// invariant:`”）；`Palette::index_of` 按 `pack_rgb` 忽略 alpha，与文档“按 RGBA 查”不符 | `crates/wb_render/src/atlas/palette.rs:789-791,661-667` |
| P2-14 | `AnimDef::frames()` 返回 `len() as u16`，>65535 帧（未校验输入）截断；`with_names` 用 `frames()` 而 `tick` 用 `durations_ms.len()`，极端输入下不一致 | `crates/wb_render/src/atlas/anim.rs:419-421,772-793,877-890` |
| P2-15 | 基准/注释小疵：bench 头注释“约 300 KiB”实为 440.1 KiB；`attack` 基准 10k tick 中约 9,975 次只走 `finished` 早退（8.8 ns/tick 不代表一次性播放，报告未注明）；`json.rs:331` 注释“零拷贝切片快路径”实为 `to_string()` 一次拷贝；`AtlasRules::default().min_gutter=2` 与 `AtlasMeta.gutter` 脱钩（`gutter:1` 图集需显式 `AtlasRules::fx()`） | `crates/wb_render/benches/atlas_bench.rs:4,188-212`；`src/atlas/json.rs:331`；`src/atlas/atlas_meta.rs:754-788` |
| P2-16 | 报告口径：基线 `85801d1` 不实（实际父 `1736fc8`）；§1 表 `src/lib.rs +2` 实为 +3 行；未披露与 i5-wbrender 的模块/类型重叠；§3.1 覆盖声明略高估（见 P2-8） | `docs/I5_ATLAS_REPORT.md:3,24,153` |
| P2-17 | 语义细节：`ICON-ORPHAN` 严重级为 `Warning`（`DiagCode::severity`）而模块头（`registry.rs:4`）写“缺图/孤儿图 = 构建失败”、ART-T18 要求“孤儿 0”——用 `is_error()` 做门禁时孤儿不会失败；`AnimDef::validate` 未查 25 §5.2 的 `run` 80–100 ms（ART-T12 只要求 idle/walk，按 T12 合规）与 `dead` 帧 0 `death`（T13 只要求末帧 `corpse`） | `crates/wb_render/src/atlas/registry.rs:4,63-68`；`src/atlas/anim.rs:503-641` |

---

## 4. 合并建议（给主进程）

1. **先裁决模块布局与单一真源**（P1-1/P1-2）：建议把本分支作为 `wb_render::atlas` 的权威数据层；将 main 的 `atlas.rs`（`AtlasFrame`/`AtlasPageSpec`/`frame_uv`/`anchor_offset`/`AtlasBudget`/`MAX_ATLAS_PAGES`）迁入 `atlas/layout.rs` 并在 `atlas/mod.rs` `pub use`；`lib.rs` 取 main 块（已有 `pub mod atlas;`/`pub use atlas::{...}`），只追加 `[[bench]] atlas_bench`。`anim`/`palette` 二选一：
   - 方案 A（推荐）：`atlas::anim`/`atlas::palette` 复用 `crate::anim`/`crate::palette` 的 `AnimState`/`AnimEventKind`/`AnimEvent`/`PALETTE`（在 `AnimEventKind` 增 `Sound`/`Spawn` 或裁掉；`AnimState::from_tag` 增别名；`MAX_ANIM_FRAMES` 统一），`AnimPlayer` 明确一种时钟模型；`Gait`/`AnimLod`/`default_clip` 继续由 `anim.rs` 提供。
   - 方案 B：保留 `atlas::anim` 为唯一实现，把 `anim.rs`/`palette.rs` 改为 `pub use crate::atlas::anim::*` 等薄封装并保留 `Gait`/`AnimLod`/`default_clip`/`UI_TOKENS`/`flash_for` 等现有导出；`wb_app` 与 `tiles.rs`/`instance.rs`/`lighting.rs` 不需改调用点。
2. 修 P1-3（`from_art_defs_with` + 白名单/上下文）与 P1-4（`icon_brush_size`/`Brush`/`Badge`），补对应测试；同批可顺手修 P2-1（`light_anchor`/`hit`/`normals` 可选字段或登记 open）、P2-3（神祇 64×64）、P2-5（占位生境/资源 ID）、P2-7/P2-8/P2-13 等低成本项。
3. 合并前/后重跑：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo bench -p wb_render --bench atlas_bench --locked`（3 次；`wb_render` 视图层 release 不开 overflow-checks，与报告口径一致）；更新报告 §1 基线/行数、§3.1 覆盖声明、§7 open（补 hit/light_anchor/normals、9-slice、神祇 64×64、from_art_defs 上下文、占位 ID、与 i5-wbrender 去重）。
4. 文档侧（可入 INBOX）：11 §5.4 的 `≈173/281/433` 注明“未去重 3 个 spawn 复用图标；并集唯一数 130+n；另 1 角标 `icon_power_strength`”；25 §3.1 `fur_wolf` 示例的 `#8a6a48` 不在 P01–P64（建议 R2 勘误）；25 §2.3 `HitRect` 两种单位（格×10 vs 1/16 格定点）统一为格×10（与 `art:` 样例一致）。

---

## 5. 主要证据索引（绝对路径）

- 源码：`E:/新worldbox项目调查/game-worktrees/i5-atlas/crates/wb_render/src/atlas/{mod,json,atlas_meta,anim,palette,artdef,registry}.rs`、`E:/新worldbox项目调查/game-worktrees/i5-atlas/crates/wb_render/src/lib.rs`、`E:/新worldbox项目调查/game-worktrees/i5-atlas/crates/wb_render/Cargo.toml`、`E:/新worldbox项目调查/game-worktrees/i5-atlas/crates/wb_render/benches/atlas_bench.rs`、`E:/新worldbox项目调查/game-worktrees/i5-atlas/crates/wb_render/results/atlas_run{1,2,3}.txt`。
- 报告：`E:/新worldbox项目调查/game-worktrees/i5-atlas/docs/I5_ATLAS_REPORT.md`。
- 当前 main 对照（只读）：`E:/新worldbox项目调查/game` `main`=`3442e42`（`4122a55` 合入 i5-wbrender）`crates/wb_render/src/{atlas.rs,anim.rs,palette.rs,lib.rs}`；`feat/i5-atlas`=`6661e8a`（父 `1736fc8`）。
- 蓝图/原型：`E:/新worldbox项目调查/参考项目/从零开始的全新worldbox文档大全（也是最初的草案）/{03-世界生成与地形.md §4.10, 10-渲染与像素美术.md §3.3/§6/§7.4/§7.7, 11-UI与图标设计规范.md §5.2–§5.6/§6.1, 25-美术素材规格与像素动画管线.md §2/§3/§5/§8/§10}`、`25-…fusion-notes.md §7.1`、`11-…fusion-notes.md §A/§B`；`E:/新worldbox项目调查/参考项目/prototype/artqa-pipeline/{README.md, out/atlas/atlas.json, tools/lib/palette.mjs, tools/lib/packer.mjs}`；`E:/新worldbox项目调查/参考项目/synthesis/blueprint/{CONTRACTS-R0.md, art-baseline-research.md, ext-research-art-tool-assets.md, ext-research-art-asset-sources.md}`。
- 规范：`E:/新worldbox项目调查/game/docs/DEV_STANDARDS.md`。
- 审校临时物（仓库外）：`E:/rust/target-review-atlas/`（构建缓存）；合并副本/探针副本已清理；worktree 复核后 `git status --porcelain` 为空。

---

## 6. 修复复验（任务 `i5-atlas-fix`，commit `89da934`，merge `main` `d7f7d78`）

> 复验对象：worktree `E:/新worldbox项目调查/game-worktrees/i5-atlas`，分支 `feat/i5-atlas`，commit `89da934`（父：`6661e8a` 原实现 + `d7f7d78` main tip；已合并 main 并解决冲突）。复验方式：实跑门禁 + 只读核对修改点；未 push/未 merge 到 main。

### 6.1 结论

**P1×4 全部修复；P2 快速修复 10 项（P2-3/5/6/7/9/11/13/14/15/17）；其余 P2（P2-1/2/4/8/10/12 与 P2-17 残余）登记在 `docs/I5_ATLAS_REPORT.md` §7 open。合并冲突（E0761 + 类型重复）已消除，门禁全绿 → 可合并。**

### 6.2 P1 逐条复验

| ID | 状态 | 证据 |
|---|---|---|
| P1-1 合并 E0761 | FIXED | 保留 main `crates/wb_render/src/atlas.rs` 为模块入口（并入原 `atlas/mod.rs` 的 `Point/Size/Rect/Dir/frame_name`、`pub mod`/re-export），子模块在 `atlas/{json,atlas_meta,anim,palette,artdef,registry}.rs`；`atlas/mod.rs` 已删除；`lib.rs` 取 main 块（冲突已解，无重复 `pub mod atlas;`）；main 的 `AtlasFrame`/`AtlasPageSpec`/`frame_uv`/`anchor_offset`/`AtlasBudget`/`MAX_ATLAS_PAGES` 仍在 `atlas` 根并被 `lib.rs`/`wb_app` 使用。 |
| P1-2 anim/palette 重复 | FIXED | `atlas/anim.rs` 删除本地 `AnimState`/`AnimEventKind`/`AnimEvent`/`MIN_FRAME_MS`/`MAX_FRAME_MS`/`MAX_ANIM_FRAMES` 定义，改为 `pub use crate::anim::...`；`crate::anim::AnimEventKind` 增 `Sound`/`Spawn`（11 项）+`ALL/as_str/from_tag/Display`，`AnimState` 增 `from_tag` 别名 + `canonical/is_loop_default/Display`，`AnimEvent` 增 `new/from_tag`；`MAX_ANIM_FRAMES` 统一为 16；atlas 事件播放器更名 `AnimDefPlayer`，main `AnimPlayer` 保留；`atlas/palette.rs` 删除本地 64 色数值表，`WORLD_PALETTE`/`P60_RGBA`/`OUTLINE_RGBA`/`PALETTE_LEN` 由 `crate::palette` 派生；`atlas::AnimState == wb_render::AnimState`。 |
| P1-3 上下文/白名单 | FIXED | `SpriteRegistry::from_art_defs_with(atlas, entries, ctx: &ArtContext, anim_whitelist: &[&str])`（`registry.rs`）；`from_art_defs` 委托 `ArtContext::empty()` + 空白名单；`anim_whitelist ∪ ctx.custom_anim_whitelist` 用于 `ArtDef.anims` 与 `AnimDef`；`art.validate(ctx)` 报 `ART-UNKNOWN-RAMP`/`ART-UNKNOWN-PART`；测试 `t0_sprite_registry_with_ctx_whitelist_mythic_and_orphans` 覆盖 `howl` 正反例与未知 ramp/部件。 |
| P1-4 图标 ID | FIXED | `IconCategory::ALL` 13 类（新增 `Brush`、`Badge`）；占位 `Brush("size")` → `icon_brush_size`；`IconId::parse("icon_brush_size")` → `Brush`/`size`、`icon_badge_*` 可解析；占位计数仍 170/278/430（`duplicates_merged=3`）；测试覆盖。 |

### 6.3 P2 处置

- **已修（10）**：P2-3 神祇 64×64（`MAX_MYTHIC_CANVAS`/`ArtDef::max_canvas()`/`AnimDef::validate_with_whitelist_and_canvas`，registry 按模板取上限）；P2-5 占位生境改 03 §4.10 冻结 26 `BiomeId`、资源 `berries`；P2-6 物种孤儿帧 `ATLAS-ORPHAN-FRAME`；P2-7 `derive_from_sources_checked` + `ICON-INVALID-ID`；P2-9 `utilization_bps` 四舍五入（真实样本 → `0.0508`）；P2-11 `AnimDefPlayer::set_dir` 对 `for_entity` 重建帧名；P2-13 `default_ramps` `expect` 加 `// invariant:`、`index_of` 四通道全等；P2-14 `frames()` 饱和；P2-15 bench 注释 440.1 KiB / attack 口径、`json.rs` 注释、`AtlasMeta::validate()` 取 `self.gutter`；P2-17 `ICON-ORPHAN` 与新增诊断统一 Error。
- **延后（登记报告 §7）**：P2-1 `hit`/`light_anchor`/`normals`；P2-2 9-slice；P2-4 蓝图 ramp 示例勘误；P2-8 `AtlasMeta::issues` 元数据缺口；P2-10 `meta.slices[].pivot`；P2-12 播放器克隆开销；P2-17 残余（`run` 80–100 ms、`dead` 帧 0 `death`）。

### 6.4 门禁复跑（`CARGO_TARGET_DIR=E:ust	arget-atlas`，rustc 1.100.1）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | exit 0（全 workspace 全绿） |
| `cargo test -p wb_render --locked`（含 `wb_render::audio`） | **185 passed; 0 failed; 1 ignored**（ignored 为 main 既有 `audio::bench` 手工微基准）+ 1 doctest；其中 atlas 相关 **54**（`atlas.rs` 2 + json 3 + palette 9 + anim 13 + artdef 5 + atlas_meta 12 + registry 10） |
| `wb_app` 测试 | 6 passed（lib）；screenshot_regression 0（默认 `bevy_view` 关） |
| 其他 crate | wb_core 134、wb_data 19+9+11+8+17、wb_mod 21+13+9+30、wb_narrative 28+61、wb_path 64、wb_headless 50+30、wb_save 53+10、wb_sim 332+1、wb_world 212+5+10 全绿 |

> 备注：合并时 main tip 实际为 `d7f7d78`（含 `6164961` 及其后 `feat/i1-wbhash` 合并）；工作仅限 `feat/i5-atlas` 分支/worktree，未 push、未 merge 到 main。

