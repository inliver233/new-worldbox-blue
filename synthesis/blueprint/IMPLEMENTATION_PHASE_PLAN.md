# 实现阶段实施计划（IMPLEMENTATION PHASE PLAN）

> 地点：`E:\新worldbox项目调查\game`（独立 git 仓库，主进程管理其提交/推送；子进程按任务书在该目录内读写）。
> 启动条件：20/20 专题完成、7/7 分册已派发（多册落盘）、R0 冻结契约（DECISIONS-BASELINE / CONTRACTS-R0）与 PERF_BUDGET/证据台账在飞/落盘中、sim-core 原型实测完成 → 可“慢慢一点点”开始实现基础件并迭代。最后更新：2026-12-17。

## 一、仓库与协作规则

- 仓库：`E:/新worldbox项目调查/game`，分支 `main`；备份远程：`https://github.com/inliver233/new-worldbox-blue.git` 的 `game` 分支（主进程用 `GH_TOKEN` 环境变量推送，token 不落盘）；里程碑打 tag（`impl-i0`, `impl-i1`, …）。
- 技术栈（裁决 D-03 / ext-research）：Rust 1.100.1（E:\rust\cargo\bin，CARGO_HOME=E:\rust\cargo，RUSTUP_HOME=E:\rust\rustup，CARGO_TARGET_DIR=E:\rust\target，勿写 C 盘）；视图层 Bevy 0.20.1（或锁 `=0.18.1`）；数据 RON；内核零引擎依赖。
- Crate 规划（D-03）：`wb_core`（ID/句柄/RNG/哈希/定点/错误）、`wb_api`（纯类型契约，不依赖实现）、`wb_world`（网格/字段注册表/区块/元素层）、`wb_sim`（调度/阶段/系统/命令队列）、`wb_path`（空间索引/寻路）、`wb_data`（内容 Schema/加载/校验）、`wb_save`（存档/迁移/回放）、`wb_render`（渲染契约/表现层）、`wb_app`（Bevy 视图层）、`wb_script`（**暂不创建**：I-01 C-lite deferred）、`wb_headless`（无头运行/基准/回归）。
- 依赖方向：`wb_core ← wb_api ← (wb_world/wb_sim/wb_path/wb_data/wb_save/…)`；`wb_app → wb_render → wb_api`；`wb_script`（未来）仅依赖 `wb_core + wb_api`。
- 质量门：`cargo fmt --check`、`cargo clippy -D warnings`、`cargo test`（每 crate 单测 + 属性/快照/确定性回归）、`cargo bench`（基准回归，criterion/divan 或自写）；CI 脚本骨架落在 `.github/workflows/ci.yml`；禁止 `unsafe`（除非评审批准 + 注释说明）；零分配门禁（热路径）；数字口径与状态戳遵循 `evidence-ledger.md`。
- 工作流：每个实现任务 = 主进程派发任务书（目标 crate/文件、验收用例、禁止清单）→ 子进程实现 + 自测 → 审校子进程 review（正确性/性能/规范，问题清单）→ 修复 → 主进程 git 提交 + 推送到 `game` 分支并登记 `workspace/state/impl_tasks.csv`。

## 二、里程碑（I0–I6，与蓝图里程碑对应；逐步推进）

| 里程碑 | 内容 | 验收 |
|---|---|---|
| I0 脚手架 | cargo workspace 全部 crate 占位；rust-toolchain.toml；.gitignore；README；docs/DEV_STANDARDS.md；CI 骨架；`cargo check/test` 通过 | CI 绿；目录符合契约 |
| I1 内核基础件 | `wb_core`（稳定 u64 ID + 世代槽位、SplitMix64/PCG32 派生 RNG、`derive_seed`、Q12 定点、哈希）、`wb_world` 地形热层 16B 注册表 + Chunk + 脏块跟踪 + 活跃集（从 sim-core 移植 + 修正）、元素稀疏覆盖层原型 | 单测/属性测试/确定性回归；基准回填 PERF_BUDGET |
| I2 内容与数据 | `wb_data`：CreatureDef/规则 DSL Schema + RON 加载 + 校验 + 标签倒排索引 + 未读字段审计（从 content-schema 原型提升） | 500 生物/5,000 规则基准；校验/错误报告测试 |
| I3 模拟循环与 AI | `wb_sim` 8 阶段 tick、分频注册表（freq.ron）、时间轮、命令队列、预算状态机；`wb_path` 空间桶/分区/寻路/流场；Job/Reservation/效用 AI 基础 | V1–V3 Demo 化测试；确定性 L1 哈希回归 |
| I4 存档/回放/无头 | `wb_save` TOC 分段存档 + 迁移 + NWRP 回放；`wb_headless` 场景脚本与基准回归 | 存档往返一致；回放逐字节一致 |
| I5 渲染/表现层 | `wb_render`/`wb_app`：Bevy 像素相机、瓦片层/精灵/动画、单 pass 光照、UI 骨架（先以 prototype/render-demo 实测为准） | render-demo 指标达标 |
| I6 内容与玩法闭环 | 世界生成、生态、聚落/经济/政治、天气/神力、编年史；按蓝图 R1–R5 定稿逐章落地 | V1–V6 Demo 通过；M0–M6 门禁 |

## 三、首批任务

1. `impl-I0-scaffold`：建立 game 仓库脚手架 + `wb_core` 最小实现（ID/世代槽位/RNG/哈希/定点）+ 单测 + CI 骨架。
2. `impl-docs-standards`：`game/docs/` 下建立开发规范（DEV_STANDARDS）、测试策略（TESTING）、Mod 模板与 RON schema 草案（与 research-content-creature-rules / theme 13 对齐）。
3. `impl-I1-wbworld`（待脚手架落盘后派发）：地形热层注册表 + Chunk + 活跃集 + 基准。
