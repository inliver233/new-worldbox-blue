# Agent Note: 用 kay_codegen 在构建期生成 Actor 胶水并锁定 nightly/cargo-web 工具链

Status: implemented

## Problem

Citybound 的每个模块都把普通 Rust 结构体当作 Actor、把 `pub fn` 当作可跨节点消息处理函数。若手写 ID newtype、消息结构体、`Compact/Clone` 派生、`world.send` 发送方法、spawner 与 handler 注册，每新增一个方法都要同步 3–5 处且容易漏注册；同时服务端依赖原生 nightly 特性、浏览器依赖 `cargo-web` 产出 `wasm32-unknown-unknown` 产物，构建工具链若随系统漂移会让旧代码无法编译。

## Decision

- **扫描式代码生成**：每个含 Actor 的 crate（`cb_simulation`、`cb_planning`、`cb_time`、`cb_util`、`cb_browser_ui`）的 `build.rs` 只调用 `kay_codegen::scan_and_generate("src")`（`cb_simulation/build.rs`、`cb_planning/build.rs`、`cb_time/build.rs`、`cb_browser_ui/build.rs`、`cb_util/Cargo.toml` 的 `[build-dependencies]`），生成 44 个同目录 `kay_auto.rs`（共 6,378 行，占仓库 Rust 行数的约 29%），文件头标注 `//! This is all auto-generated. Do not touch.`（如 `cb_time/src/actors/kay_auto.rs:1-2`）。
- **生成物的固定形态**：以 `cb_time/src/actors/kay_auto.rs` 为范本，生成内容包括：`impl Actor for Time`（`141-150`）、`TimeID(RawID)` newtype 及 `Copy/Clone/Debug/Hash/PartialEq/TypedID` 实现（`152-186`）、每个方法的 `MSG_Time_progress()`/`MSG_Time_wake_up_in(Ticks, SleeperID)` 消息结构体并派生 `Compact, Clone`（`205-210`）、句柄上的 `pub fn progress(self, world: &mut World)` 发送方法（`196-202`）、`spawn` 的 `world.allocate_instance_id::<Time>()` 与 `world.local_broadcast::<Time>()` 流程（`188-194`）、`auto_setup` 中 `add_spawner`/`add_handler` 注册（`213-235`）。
- **trait 也被生成器识别为 Actor 接口**：`cb_time/src/actors/mod.rs:9-15` 的 `Temporal`/`Sleeper` 被生成为 `TemporalID`/`SleeperID` 及 `register_trait`/`register_implementor`（`cb_time/src/actors/kay_auto.rs:52-70, 118-136`）；`Household` trait 的 30 余个默认方法在 `cb_simulation/src/economy/households/kay_auto.rs:52-165` 生成同名消息并逐方法 `add_handler`，任一实现者（`Family` 等）只需 `register_implementor`（`cb_simulation/src/economy/households/household_kinds/family/mod.rs:236-239`）。
- **工具链固定**：`repo_scripts/tooling.js:4-6` 固定 `NIGHTLY_VERSION = "nightly-2020-03-10"`、`NIGHTLY_VERSION_BROWSER = "nightly-2020-03-10"`、`CARGO_WEB_VERSION = "0.6.24"`；`package.json` 的 `ensure-tooling` 调用它，并在系统 Rust 不匹配时执行 `rustup override set`（`repo_scripts/tooling.js:25-50`）。浏览器 crate 声明 `crate-type = ["cdylib"]`、`stdweb = "0.4.9"`、`Web.toml:1 default-target = "wasm32-unknown-unknown"`，`npm run build-rust` 为 `cargo-web build --release && node copyWasm.js`（`cb_browser_ui/package.json`）。
- **生成器的已知边界**：生成器不推导 ID 间强转，需手写 `impl Into<RoughLocationID> for HouseholdID`（`cb_simulation/src/economy/households/mod.rs:43-48` 注释 "TODO: make kay_codegen figure this out on it's own"）；泛型 Actor 的 `Compact` 曾需手写 workaround，现存 `cb_planning/src/plan_manager/compact_workaround.rs` 与 `cb_planning/src/construction/compact_workaround.rs`，但对应 `mod compact_workaround;` 已被注释（`cb_planning/src/plan_manager/mod.rs:34`、`cb_planning/src/construction/mod.rs:57`）。

## Alternatives considered

- **手写全部 Actor 样板（无代码生成）** — 最强理由是 IDE 跳转、错误信息与重构完全友好。但每个方法需要消息类型、发送封装与 handler 注册三处同步，跨 crate 的 trait 实现注册更容易漏；当前实现选择在 `build.rs` 中统一生成（`cb_planning/Cargo.toml` 的 `kay_codegen = {version = "0.3.10"}`），故未采用。
- **运行期反射/宏或过程宏注册（如 `inventory`/`typetag`）** — 最强理由是无生成文件、构建步骤少。但消息类型仍需在编译期固定布局以支持 `Compact` 与网络序列化，且运行期注册不易保证跨节点类型 ID 一致性；当前实现生成静态 `auto_setup` 函数并由各模块 `setup` 显式调用（`cb_simulation/src/lib.rs:33-46`），故未采用。
- **不固定工具链、跟随最新 stable** — 最强理由是安全更新与生态兼容。但代码直接使用 nightly 特性（`cb_simulation/src/lib.rs:2-3` 的 `#![feature(custom_inner_attributes)]`、`cb_server/init.rs:192` 的 `mem::transmute` 函数指针），且 `cargo-web` 只适配特定 wasm 工具链；当前实现用仓库内脚本固定版本（`repo_scripts/tooling.js:4-6`），故未采用。

## Consequences

- **收益**：每个方法只写一次普通 Rust 函数；trait 实现可收 actor 消息并广播；服务端与浏览器共用同一生成物，跨节点 `global_broadcast`/`global_first` 语义一致（`cb_browser_ui/src/lib.rs:84-86` 导出类型映射）。
- **代价与已知上限**：生成代码体量大、IDE 索引与错误定位落在 `kay_auto.rs`；`kay_codegen 0.3.10` 是黑盒依赖且无仓内版本；工具链锁定到 2020-03-10 的 nightly 与 cargo-web 0.6.24，`CONTRIBUTING.md` 也提示 "newest commits on master might temporarily be broken"；`home` 依赖的 `compact`/`kay` 嵌套容器仍有序列化缺陷，浏览器侧不得不写 workaround（`cb_browser_ui/src/households_browser/mod.rs:48-60` 自述 "horrible workaround for Compact mis-serialising the best_offer COption"）。
- **重访信号**：若迁移到现代 Rust 工具链或替换 Actor 运行时，应重新评估 `build.rs` 生成方案与 `static mut`/`External`/`Compact` 的替代（如 `serde` + 显式注册表），并移除 `compact_workaround.rs` 一类遗留物。

## Verification

- 生成入口：`cb_simulation/build.rs`、`cb_planning/build.rs`、`cb_time/build.rs`、`cb_browser_ui/build.rs`、`cb_util/Cargo.toml`。
- 生成范本：`cb_time/src/actors/kay_auto.rs:141-235`。
- 工具链锁定：`repo_scripts/tooling.js:4-50`、`cb_browser_ui/Web.toml:1`、`cb_browser_ui/package.json`。
- 生成器边界与遗留：`cb_simulation/src/economy/households/mod.rs:43-48`、`cb_planning/src/plan_manager/mod.rs:34`、`cb_planning/src/construction/mod.rs:57`。
