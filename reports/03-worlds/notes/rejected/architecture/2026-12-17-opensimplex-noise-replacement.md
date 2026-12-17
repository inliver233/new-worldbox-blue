# Agent Note: 以 OpenSimplex 3D 噪声替代自研 Perlin 作为地形/随机源（原型留存但未启用）

Status: rejected — 仓库保留 `OpenSimplexNoise.cs` 与注释掉的调用（`World.cs:407`、`:545`、`:3464-3470`），但生成与局部随机全部走 `PerlinNoise` + `RngOffsets`

## Problem

地形生成与局部确定性随机需要“3D 球面采样 + 可复现、与位置和日期绑定的哈希/连续噪声”。自研 `Assets/Tools/Scripts/PerlinNoise.cs`（235 行）实现了 3D Perlin 与排列表 `GetPermutationValue(x,y,z)`；而开源 `OpenSimplexNoise.cs`（2588 行，含 2D/3D/4D `eval`）提供了更高质量的 3D/4D 噪声实现。是否用 OpenSimplex 替代 Perlin 做地形高度/温度/湿度/图层噪声，是作者曾经尝试过的问题。

## Proposal

（按仓库中被注释的代码重构）

- 在 `World` 增加 `private OpenSimplexNoise _openSimplexNoise;`（`World.cs:407` 仍可见注释），在 `StartInitialization` 里 `_openSimplexNoise = new OpenSimplexNoise(Seed);`（`World.cs:545` 注释行）。
- 增加 `GetRandomNoiseFromPolarCoordinates_OpenSimplex(alpha, beta, radius, offset)`，用 `(float)_openSimplexNoise.eval(pos.x, pos.y, pos.z)` 代替 `PerlinNoise.GetValue(pos.x, pos.y, pos.z)`（`World.cs:3464-3470` 注释块），使地形噪声与 `RngOffsets` 局部随机统一到 OpenSimplex。
- 由该函数替换 `GenerateTerrainAltitude` 的 9 层采样、温度/降雨/图层/可耕性噪声调用（`World.cs:3275-3283`、`:3654-3656`、`:4355-4356`、`:4467`、`:4656-4668`）。

## Alternatives considered

- **继续自研 `PerlinNoise` 3D + `GetPermutationValue` 哈希**：代码量小、与 `GetLocalRandomInt` 的排列表哈希共享同一底层、性能可控；代价是 Perlin 有轴向伪影、各向同性不如 Simplex，且 `GetPermutationValue` 被复用为离散 RNG，换哈希会改变所有历史。最终保留。
- **OpenSimplex 3D 替换全部噪声**：噪声质量更高，API 已现成（`OpenSimplexNoise.cs:202` 有 `eval(x,y,z)`）；但需要额外种子管理、与 `RngOffsets` 的离散随机无直接对应（其排列表种子语义不同），替换会改变 `Seed` 对应的地形与所有依赖局部随机结果的历史；且该文件体积大（2588 行）、带 4D 噪声等未用代码。放弃（推断为性能/一致性/维护折中；源码未写放弃原因）。
- **两者混用（地形用 OpenSimplex、局部随机继续用 Perlin 排列表）**：可保留历史确定性只换地形；但会引入两套噪声/种子语义、增加 `World` 状态与重生成一致性负担，收益有限。未采用。

## Consequences

- **收益（现状）**：单一 `PerlinNoise` 实现同时承担 3D 连续噪声与离散排列表哈希，`Seed` 一个入口、代码路径统一、重生成/局部重算的噪声偏移全部保存在 `World._*NoiseOffset` 与 `ManagerTask<Vector3>` 字段（`World.cs:370-391`、`:3429-3435`），读档可用。
- **代价与已知上限**：Perlin 的方向性伪影与“排列表哈希质量”没有 OpenSimplex 好；`PerlinNoise.GetPermutationValue` 的模运算质量决定了局部随机分布（`TerrainCell.cs:960-977`）；`OpenSimplexNoise.cs` 成为 2588 行的死代码（`grep openSimplex` 仅命中注释），增加仓库体积与阅读干扰。
- **重访信号**：若要做“跨平台一致性/更高视觉质量的地形”或“可更换噪声算法的 Mod 化”，可把噪声采样抽象为 `INoiseProvider` 并在 `Seed` 之外显式保存算法 id，再引入 OpenSimplex；注意任何改变局部随机哈希的实现都会改变历史，必须与 [SaveLoad 确定性回归](../../implemented/testing/2026-12-17-deterministic-save-load-regression.md) 一起升级。
