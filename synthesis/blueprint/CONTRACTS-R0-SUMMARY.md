# R0 冻结契约摘要（CONTRACTS-R0 v0.1）

- 主文件：`synthesis/blueprint/CONTRACTS-R0.md`（v0.1，2026-12-17，约1.28万中文字）。本摘要仅作导航，冲突以主文件为准。
- **四表规模**：C-01 每格字段：热层 12 字段/16B、暖/动态层 6 项、派生层 6 项、8 条不变量；C-02 调度：8 阶段、64 行 SystemId（含 Mod 区间 0x8000–0xFFFF）、freq.ron 草案与 derive_seed；C-03 crate/类型：14 个 crate、22 类 wb_api 纯类型、ID/句柄规则、存档段 0–22＋footer；C-04 预算：4 档时间口径、三档阶段分配、内存/渲染表、15 项 CI 门禁。
- **核心结论**：
  1. 热层 `TerrainBase` 16B 零填充重排（修正 R-WG 草案对齐会变 20B）；`state` 为火/冰唯一权威，`flags` 移除火/冰；`flow_dir` 低 5 位等级、等级 0 方向清零；EcoDynamic 64×64 懒分配（2B 基础＋可选 1B），元素层 4B/格仅活跃 32×32 块。
  2. 10Hz 逻辑刻、8 阶段冻结；1024² 单步 4.00ms 分配为命令 .05/环境 .80（2a .30＋2b .50）/感知 .75/规划 1.00（路径典型 .70、PathQueue 1.0ms 硬守卫）/裁决 .25/移动 .40/周期 .35/事件 .15/发布 .25；P95≤4ms、P99≤8ms。
  3. `wb_api` 仅依赖 `wb_core`；`wb_sim` 不依赖引擎/网络/脚本/Mod；`wb_script` 只依赖 `wb_core+wb_api`；`wb_save`/`wb_render` 不依赖 `wb_sim` 实现。
  4. 存档段 0–22 统一：10 `chunks_state`、17 `mods`、18 `terrain`（含元素层子区）、19 `patches`、20 `mod_data`、21 `narrative_log`、22 `external_inputs`；校验和移 footer；旧随机根/预留并入段 5/9。
  5. 数字均带 EV-P/推算/待实测戳；硬门禁与待激活门禁分开；R1 只能按 `〔R0:表/行〕` 引用，变更走 INBOX→主进程裁决→版本号＋变更记录。
- 主要待实测：GAP-P02/P03/P13/P15/P17/P18（渲染、脚本、存档压缩、元素/气候、PathQueue 对齐、整机基准）。
