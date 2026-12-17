# Agent Note: 用伪速度/Modified NGS 取代 Baumgarte 位置修正

Status: rejected — 桥与链在伪速度法下无法从关节分离中恢复、Modified NGS 在高速旋转关节上数值不稳定，而 Baumgarte 成本最低且对空间站常见的接触/关节负载足够稳定，故保留 Baumgarte 并将 Full NGS 留作可选。

## Problem

2D 物理引擎在接触与关节约束上必须做位置修正，否则物体会持续穿透、关节会被拉开或抖动。可选的位置修正算法在“稳定性、成本、实现复杂度”之间差异明显：需要为 SS14 的典型场景（大量碰撞箱、门、桌子、机械、玩家推挤与偶尔的链/摆结构）选定默认算法。

## Proposal

采用 Pseudo Velocities（或 Modified NGS）作为引擎默认的位置修正方案，因为它对“桥与链”比 Baumgarte 更稳定，且理论上无需额外的 Baumgarte bias 参数调参，可减少关节在高负载下被拉开的视觉瑕疵。

## Alternatives considered

- **Pseudo Velocities（当前被否的提案）**：最强论据是比 Baumgarte 更稳定——桥结构在测试中稳定、不会出现 Baumgarte 的伪弹跳与动量污染。但它在链式结构上存在根本缺陷：关节一旦被拉开就无法恢复，且在普通情况下相对 Baumgarte 的收益很小，因此不值得作为默认方案（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.Island.cs:78` 到 `:82`、`:88` 到 `:90`）。
- **Modified Nonlinear Gauss-Seidel（Modified NGS）**：最强论据是桥与链比前两者都稳定，实现上保持每约束重算位置误差。但源码注释记录它在单摆（revolute joint）高速旋转时会出现剧烈不稳定，不是稳健的通用方法（`SharedPhysicsSystem.Island.cs:83` 到 `:85`）。
- **Full NGS（Full Nonlinear Gauss-Seidel）**：最强论据是“所有测试中稳定”、关节刚度好，并适合悬挂桥、长链、布娃娃等高质量模拟。但每条约束重算有效质量、成本最高，对空间站里成百上千的常规接触约束不经济；源码建议作为按关节可选的方案，而非全域默认（`SharedPhysicsSystem.Island.cs:86` 到 `:98`）。
- **Baumgarte（实际采用）**：最强论据是成本最低，虽然有桥/链稳定性问题，但在 SS14 的主要负载（普通接触、门、桌子、玩家推挤）上足够稳定，可通过 bias 等参数调优；最终代码采用 `data.Baumgarte` 进行位置修正（`RobustToolbox/Robust.Shared/Physics/Systems/SharedPhysicsSystem.Solver.cs:714`）。

## Acceptance criteria

（冻结的提案原文）以下场景在同等迭代次数下不得出现关节持续分离或抖动：a) 30 节悬挂桥；b) 30 节链；c) 高速旋转单摆；d) 空间站常见物体堆叠与推挤；且单帧求解耗时不得超过当前 Baumgarte 实现的 1.5 倍。

## Risks

（冻结的提案原文）Pseudo Velocities / Modified NGS 在链式与摆式结构上的数值问题可能导致玩家拖拽、机械关节、缆绳与挂载物出现不可恢复的分离或抖动；若不计成本切换到 Full NGS，则大场景物理帧预算会被击穿。若未来 SS14 大量引入高质量布娃娃、长链、吊桥类玩法，应重新评估按关节选择 Full NGS 或混合求解（源码注释亦持此建议）。
