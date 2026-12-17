# 架构分层审校摘要（`arch-layering-u38`，首轮基线巡检，`main @ d422a0c`）

> 详版：`synthesis/qa/arch-layering-u38.md`；强制规范：`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`。审计期间 `main` 从 `e557e4f` 推进到 `d422a0c`（合入 wb_data / wb_core blake3 / wb_render+wb_app / wb_narrative / wb_render::audio / wb_sim::ai / wb_sim::story / wb_world::edit）；本文按 `d422a0c` 快照。

**结论：分层方向正确、依赖方向 0 硬违规、0 环、无 unsafe/无 `wb_script`；综合 6.0/10（首轮基线）。P0×6、P1×14、P2×9。**

**依赖图主要发现**：
1. **无反向/循环依赖、声明依赖全部在 R0 允许列内**，但大量「空壳边」：`wb_sim→wb_data/wb_path/wb_world`、`wb_headless→6 crate`、`wb_save→wb_data`、`wb_render/wb_app→wb_core` 均仅 `use as _` 无实际调用；真实有效耦合仍是「星形」：仅 `wb_data→wb_api/core`、`wb_save→wb_world`、`wb_narrative→wb_save`（仅 blake3）、`wb_render/wb_app→wb_api`、`wb_sim→wb_core/wb_api`。
2. **契约为空**：`wb_api` 7 个跨层 trait（`ViewSource/WorldView/PowerHandler/HookHost/SectionWriter/SnapshotSource/SaveSectionProvider`）生产实现=0（仅 Dummy/`TestSim`/`DemoWorld`）；`wb_sim` 无 `Simulation` 组合根；`wb_headless` 自建 `SimDriver`+`ToyDriver`；`wb_app` 只有 `DemoWorld`+最小 Bevy 截图（无 `ui/` 模块）。
3. **多源**：BLAKE3 实现 4 处（`wb_core::blake3`、`wb_save::blake3`、`wb_data` 的 `blake3` crate、`wb_world::gen::hash::Hasher256`），`wb_save::world_hash` 与待合 `feat/i1-wbhash` 的 `wb_world::hash` 字节流不同；`Layer×3`、`Phase×2`、`Q12×2`、`Cell×2+CellCoord/CellPos`、`Command×2`、`FirstDivergence×2`；`wb_sim::ai` 平行 DSL（`RuleDef/Trigger/Effect/Intent/Needs/LifeEventKind`）与 `wb_data::dsl`/`wb_api`/`wb_sim::life` 同名异义；`PassGrid` 因 R0 禁止 `wb_world↔wb_path` 无法为 `WorldMap` 实现（孤儿规则死锁）；`wb_data::load` 直接 `std::fs`；`wb_render` 18.3k LOC/1,207 pub 行混合相机/瓦片/光照/动画/UI 布局/音频导演；`wb_app` 公共面几乎全是 demo。

**P0（6）**：P0-1 契约空转+无组合根；P0-2 哈希/BLAKE3 多源（M-14）；P0-3 类型多源（含 `wb_api::Layer` 3 变体与六层契约冲突）；P0-4 `wb_sim::ai` 平行 DSL；P0-5 `PassGrid` 归属死锁；P0-6 UI 抽象缺位（先定 `UiBackend/UiFrame/UiAction/UiState/ScreenRegistry` 再写第一屏）。
**P1（14）**：空壳边清单、`ContentSource`（wb_data 去 fs）、内容表迁 `wb_data`（econ/life/ai/wx/story）、`wb_headless` 占位 driver/哈希、`gen` hash 切 BLAKE3+重录金值、`wb_narrative` 去 `wb_save::blake3`、`wb_render` 合并冲突与 feature 化、`wb_save` 夹具 public、`SaveError`/错误统一、`wb_api` 42 TODO/通配导出、在飞分支类型碰撞、`wb_path` Instant、文档漂移、pub 面收窄。
**P2（9）**：大文件拆分、`wb_app` demo 外移、JSON 重复、别名清理、clippy 收紧、bench 归位、StateHash 命名、Cell/Layer 过渡、crate README/自动度量。

**最重要 3 条整改**：① 先建 `wb_sim::Simulation` 组合根并真正实现 `wb_api` 7 trait（`SimDriver` 上移 `wb_api`），让 `wb_headless`/`wb_app` 共用同一内核；② 按 M-14 收口哈希/类型单源（`wb_core::blake3` 唯一、`wb_api` 收 `Cell/Layer六层/Phase/Q12/HashCadence/FirstDivergence`、`wb_world::hash` 唯一实现、`wb_save` 只引用、`wb_sim::ai` 改 `wb_data::dsl`+`wb_api::Intent`）；③ 第一张 UI 页面开工前落 `wb_app::ui` 骨架（UiState/ViewModel/UiAction→Command/UiBackend/ScreenRegistry/Theme/I18n），`wb_render::ui` 只留渲染布局度量。

**合并窗口**：`feat/i1-wbhash` 合并前必须先做哈希单源，否则金值/回放二次重录；`feat/i3-wbnet` 删本地 `HashCadence/StateHash/CommandEnvelope`；`feat/i2-wbmod` 的 `PatchOp/PatchList/PatchValue/ModSysId` 与 `wb_data/wb_core` 消歧；`feat/i5-atlas` 与 main 的 `wb_render/src/atlas.rs` 模块形态及 `Anim*` 冲突；`feat/i6-wx/poli/story` 的 `HazardKind/Settlement/LifeEvent/ChronicleEntry/RelKind` 同名。

**门禁**：新增 `workspace/scripts/check_layering.mjs`（`cargo metadata` 依赖矩阵/环/空壳边/feature 传播/同名类型/`pub use *`/fs·Instant·unsafe·unwrap` 计数/度量）+ `RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps` + 全 crate `missing_docs` + crate README + D38 review checklist 10 项；巡检清单 21 项见主报告 §7（含下一轮 8 个重点复查项）。
