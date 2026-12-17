# V0-01 `wb_api` 契约增量 · QA 速记

> 任务：`v0-01-wbapi-contracts`（worktree `game-worktrees/v0-01-wbapi-contracts`，分支 `feat/v0-01-wbapi-contracts`，基线 main `f888a23`）
> 详情：`game/docs/V0_01_WBAPI_CONTRACTS_REPORT.md`（完整类型清单/衔接/未决项）。

## 产出摘要

- 新增 `wb_api::session`：`GameSession`（对象安全、`Send`：`step_one -> TickReport`、`submit`、`state_hash`、`world_hash`、`view`/`view_source`、`chronicle`、`save_source`、`drain_session_events`、会话控制）、`SessionDriver`（`new_session` + 默认 `restore_session`）、`SessionConfig`/`StartMode`/`SessionPhase`/`TickReport`/`SessionEvent`/`SessionError`、`TickClock`（纯整数宿主节拍 10 Hz×倍速，`MAX_CATCHUP=4`）+ `SpeedReport`。
- 新增 `wb_api::chronicle`：`EventView`/`ChronicleRowView`/`StoryCardView`/`ChronicleView`（对齐 `wb_sim::story` 类型但不依赖 `wb_sim`）。
- 新增 `wb_api::save`：`SessionSaveSource`/`SaveCodec`/`SaveMetaView`/`TerrainPlane`/`LoadedSession`。
- 扩展 `wb_api::content`：`ContentFiles`/`ContentSource`/`ContentError`/`ContentBundle`（`PowerDefView`/`SpeciesView`/`BiomeView`/`ChronicleTemplateView`/`ContentIssueView`；`power_index`/`power`/`species`/`biome` 查表）。
- 扩展 `view`：`EntityExtView` + `WorldView::entity_ext` 默认方法；`power`：`PowerHandler` 收窄为只读 `preview`/`resolve`（移除空转 `apply`）；`command`：`CommandSink`。
- 测试：`wb_api` 单测 26 + `tests/contract_ports.rs` 4（对象安全/默认方法/Mock 协议/TickClock）+ `tests/size_report.rs` 2；`cargo fmt --check`、工作区 clippy `-D warnings`、`RUSTDOCFLAGS=-D warnings cargo doc`、`cargo test --workspace --locked` 见报告 §6。
- R0：未改版本号（仍 v0.3.2）；建议 v0.4 候选 `V04-V001…V04-V007` 见报告 §3（session/chronicle/content/save 端口、EntityExtView、PowerHandler 收窄+CommandSink、content_hash=wb_data data_hash 口径）。
- 下游衔接：V0-02 实现 `GameSession`+`SessionSaveSource`+`SimView::entity_ext`；V0-04 实现 `ContentSource`+`build_bundle`；V0-07 `PowerService` 实现 `PowerHandler` 只读核 + 经命令写世界；V0-08 RealDriver 包装 `Box<dyn GameSession>`；V0-09 复用 `wb_api::TickClock` 与 `CommandSink`。
