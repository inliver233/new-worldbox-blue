# Agent Note: 地转风近似驱动的季节气候管线

Status: implemented

## Problem

自研世界生成器要在普通终端设备上生成"看起来合理"的降水/温度分布（Gleba 作者的目标是能在 Pixel 级手机运行、高帧率，`web_refs/w01-gleba-itch/page-15.txt:38`），完整求解 Navier-Stokes 或移植 ExoPlaSim 级 GCM 都超出预算；而纯纬度的气候带过滤 + 静态洋流又会让 ITCZ 季节迁移、雨影、大陆东西岸差异失真——Gleba 作者直接点名 Songs of the Eons 与自己的早期版本用的是"naive, latitude based detection filters"（`page-12.txt:78`），SotE 的洋流也只是为世界生成服务的静态模型（`sote-readme.md:85`）。Gleba 在 v0.3.0 给出了一个在计算预算内可接受的替代方案。

## Decision

采用"气压带 → 高低压场 → 地转风 → 雨影/洋流 → 分类"的季节循环气候管线（Gleba v0.3.0 起，`page-12.txt:72-78`、`page-11.txt:68`）：

1. **年内 12 个采样**（从 2 次提升；2 次时 ITCZ 分辨率低，跨高原时 STHZ 断裂、ITCZ 偏弱——玩家报告与作者确认见 `thread-11.body.txt:3-9`）。
2. 每个采样计算 ITCZ 迁移位置（7 月红/1 月蓝可视化）、副热带高压带（STHZ）与极锋（PF）。
3. 由气压带得到高/低气压区，用**地转风近似**由气压场推出风场，不求解完整 Navier-Stokes（`page-12.txt:72`）。
4. 洋流作为独立环流场参与水汽/热量再分配并做动画地图模式（`page-12.txt:32,68`）。
5. 地形抬升产生雨影（`page-11.txt:40,68`）。
6. 气候带由季节风与洋流格局分类，不再用纬度过滤器（`page-12.txt:78`）；命名沿用柯本式符号（v0.3.5 提到 Dw*，`page-6.txt:28`）。
7. 全球温度异常作为独立标量只作用于温度，不作用于湿度（v0.0.1f 修正，`page-14.txt:38`）。

该管线接受拓扑无关的 tile 图接口（见 [拓扑无关的 tile 图抽象](../../implemented/architecture/2026-12-17-topology-agnostic-tile-graph.md)）做邻域平流，并支持用 16 bit `.tiff` 高度图驱动气候生成（`page-12.txt:62`）。

## Alternatives considered

- **完整 Navier-Stokes / 原始方程 GCM** — 最强理由：物理最准确，可直接对标 ExoPlaSim。被否原因：作者明确以"computational budget"为约束（`page-12.txt:62,72`），地转风近似"everything runs extremely quickly"；且作者判断 SotE 与 ClimaSim 的气候"just not good enough"，而自己重写后"isn't much slower than it used to be, in spite of being way better"（`page-12.txt:62,72`）。
- **沿用纬度过滤 + 静态洋流（SotE 路线）** — 最强理由：实现简单、成本极低、已能产出可看的地图。被否原因：无法表达 ITCZ 季节迁移与大陆东西岸差异，且是作者自己点名要抛弃的"naive"做法（`page-12.txt:78`、`sote-readme.md:85`）。
- **只增加采样数而不改风场模型** — 最强理由：改动最小（2→12 只需重跑）。被否原因：没有气压带与地转风，12 采样只提升时间分辨率而不解决"风从哪来"；作者在 12 采样之外仍同步做了风/洋流/雨影与气压带地图模式（`page-12.txt:70-78`）。

## Consequences

- **收益**：在生成期预算内得到季节风带、雨影、洋流动画与基于风/洋流的气候带；气候数据可暴露给 UI 与模组 API（v0.3.4，`page-7.txt:32`）。
- **代价与已知上限**：干旱/雨影参数仍需要以真实地球为基准回归——v0.3.4 再平衡（`page-7.txt:34`）、v0.3.5 修风带后"temporarily lost Dw* climates"（`page-6.txt:28`），说明需要维护一套地球气候对照集（作者以"印度、加拿大、中国不再过干"作为验收）；大高原（青藏）与 STHZ/ITCZ 的交互仍需进一步修正（`thread-11.body.txt:9`）；模型高度调参，超出参数范围（更大行星、不同恒星）会失真（`thread-09.body.txt:6-7`、`thread-04.body.txt:12`）。

## Verification

- `web_refs/w01-gleba-itch/page-12.txt:72,76,78`：地转风近似、STHZ/PF 与放弃纬度过滤器的原话。
- `web_refs/w01-gleba-itch/page-11.txt:68`：12 采样/年替代 2 采样/年与热带离散误差说明。
- `web_refs/w01-gleba-itch/thread-11.body.txt:3-9`：ITCZ/STHZ 与高原地形交互缺陷及作者确认。
- `web_refs/w01-gleba-itch/page-6.txt:28`：v0.3.5 风带修复与 Dw* 气候回归的说明。
