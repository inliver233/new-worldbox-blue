# Agent Note: 阶段三扩展调研、基础件搭建与原型验证工程（超越 43 目标清单）

Status: implemented

## Problem

最终蓝图（`从零开始的全新worldbox文档大全（也是最初的草案）/`）的验收标准很高：美术、动画、底层逻辑、性能四方面都要达到一流像素游戏水准（如《星之海》级表现、WorldBox 级内容规模），且需要吸收几十个开源项目的经验。仅靠输入清单里的 43 个目标不足以覆盖：现代 Rust 渲染/动画/像素管线（Bevy 生态、wgpu、像素相机、光照、着色器）、高性能寻路/空间索引/调度库、程序化美术与动画工具、基准测试框架等。同时，“只差代码实现”的蓝图必须建立在**可运行的基础件与原型验证**之上：在选定技术栈（Rust + Bevy 视图层 + 独立模拟内核）上配置环境、搭建最小可编译的基础件（网格/CA 原型、调度器、寻路、存档、像素渲染 demo、性能基准），必要时基于成熟开源实现自制更贴合项目要求的引擎配件。若不把这些纳入流程，蓝图中的性能数字与美术规格就只是纸面断言。

## Decision

在原有阶段（43 项目深访 → 专题 → 冲突裁决 → 分册 → 蓝图 R0–R5）之上，新增并行的“扩展调研 + 基础件 + 原型验证”主线：

1. **扩展来源（不限 43 目标）**：子智能体用 WebSearch/WebFetch/`git clone --depth 1`（代理 `http://127.0.0.1:7892`）广泛搜集并精读成熟开源项目与资料，落盘到 `web_refs/ext-<id>/` 或 `repos/ext-<id>/`，研究报告写入 `reports/ext-<id>/`（按同一 REPORT/SUMMARY/ESSENCE 标准，简版）。首批主题：
   - 像素渲染与动画：Bevy 像素相机/缩放/后处理、wgpu 2D 渲染、autotile、像素光照、着色器（描边/调色板 swap/水波/昼夜）、Aseprite 管线与运行时、骨骼/切片动画、粒子系统（bevy_hanabi 等）、UI（bevy_egui/bevy_ui）、字体渲染；
   - 高性能模拟基础件：ECS 生态（bevy_ecs、hecs、shipyard、legion）、并行任务（rayon、bevy_tasks）、空间索引（grid/rstar、spatial hash、BVH）、寻路（pathfinding crate、JPS、HPA*、流场）、噪声（noise-rs、fastnoise2）、确定性随机（rand_pcg、rand_chacha、smallrng）、序列化（serde、bincode、postcard、rmp、zstd、bitcode）；
   - 世界模拟与生态：额外发现的 God-sim/生态模拟/人工生命/历史模拟开源项目（如 Sandboxels、The Bibites、Aevum、Emergent Garden、RimWorld 类开源、Songs of Syx 设计分析、Dwarf Fortress 资料、WorldBox 逆向资料）；
   - 美术素材与工具：Lospec 调色板、Aseprite、PixelLab、Tiled、LDtk、OpenGameArt、Kenney 等公开资源与许可证审查（仅记录可合法复用/参考的素材与规范，不盗用商业素材）。
2. **基础件与原型验证（`prototype/` Cargo workspace）**：在 `prototype/` 下用选定技术栈建立最小可运行工程（不污染 `repos/`），按优先级搭建并实测：
   - `sim-core` 微基准原型：网格存储/SoA、CA 更新（CPU/GPU 对照）、调度器（分频/预算/时间轮）、空间哈希、A* 与流场、确定性 RNG、存档往返；
   - `render-demo`：Bevy/wgpu 像素渲染 demo（像素完美缩放、相机、瓦片层、精灵动画、光照/着色器、千级/万级精灵性能测试）；
   - `content-schema`：生物/规则数据 schema 校验器原型（serde + 校验 + 引用完整性）；
   - 每个原型给出：运行方式、实测数据（时间/内存/帧率）、结论（采纳/否决/待定）与对蓝图的参数回填。
3. **证据回填**：扩展调研与原型结论写入 `synthesis/blueprint/`（`research-*.md`、`prototype-results.md`）与 `synthesis/MASTER_ARCHITECTURE_BIBLE.md` 的相关决策；蓝图融合（R1–R5）必须引用这些实测结果，不写未验证的性能断言。
4. **调度**：32 槽位长期保持占用——队列优先级：① 调研/探针收尾补位；② 专题聚合（20）；③ 扩展调研与原型验证（与专题并行）；④ 分册（7）；⑤ 蓝图融合 R1–R5 与审校。不为了填槽派无规划任务。
5. **登记**：`workspace/state/probes.json`（研究任务）、`workspace/state/blueprint.json`（阶段与章节）、`workspace/state/ext_sources.json`（扩展来源清单）。

## Alternatives considered

- **只基于 43 个清单目标写蓝图，不做扩展调研与原型** — 最强论据是范围可控、交付更快。但用户明确要求达到一流像素游戏精度并“无限制手段搜集成熟实现”，且性能/美术规格若无原型实测就是空话，故否决。
- **先搭完整原型工程再写蓝图** — 最强论据是蓝图完全由实测驱动。但原型工程量接近正式开发，且调研/专题证据已能覆盖大部分架构决策；改为“专题并行 + 最小微基准/渲染 demo 原型”，按需扩大，故否决全面重做。
- **所有基础件一律自研** — 最强论据是完全贴合需求、无外部依赖风险。但用户强调“学习成熟的永远比自己瞎想的好，自制也是基于别人的大量成熟实现”，故采用“成熟 crate/引擎优先，缺失或性能不达标处再自制”的路线。

## Consequences

- **收益**：蓝图将包含经过实测的选型（渲染/ECS/寻路/序列化/并行）与可运行的最小原型，降低后续实现阶段的返工；扩展来源弥补 43 目标清单的盲区（尤其美术/动画/工具链）。
- **代价与已知上限**：扩展调研与原型会占用并发槽位与磁盘（`repos/` 已 5.1 GB，剩余约 50 GB，扩展克隆需控制体积，优先文档/小仓库）；原型验证只保证最小可行路径与关键微基准，不等同于完整游戏。
- 触发重访的信号：原型实测显示选定技术栈（如 Bevy 版本/渲染路径）不满足像素完美或性能目标，需在 `00-总纲要.md` 决策记录中重新选型。

## Verification

- `workspace/state/ext_sources.json` 列出全部扩展来源（id、URL、用途、状态、产物路径）；`reports/ext-*/SUMMARY.md` 存在。
- `prototype/` 下每个 crate 有 `README.md`（运行方式与实测结果）与可执行基准输出；`synthesis/blueprint/prototype-results.md` 汇总。
- 蓝图中涉及性能/帧率/内存的数字均能追溯到 `prototype-results.md` 或项目实测引用，否则标注 `[待验证]`。
