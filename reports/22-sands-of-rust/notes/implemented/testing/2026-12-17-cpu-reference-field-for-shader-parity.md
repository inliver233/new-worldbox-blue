# Agent Note: 用 CPU 参考实现与单元测试校准 GPU 着色器

Status: implemented

## Problem

GPU 片元着色器没有 `println`、断点或单步执行，作者自述只能“条件满足时把像素染成某色”来调试，慢且痛苦（`text:39-42`）。需要一种能在 CPU 上离线验证 BCA 规则语义与邻域编码是否正确的手段，再据此对齐 GLSL 实现。

## Decision

- 在 `src/field.rs` 中以 `#[cfg(test)]` 提供 CPU 参考：`grid_idx`（按 `time_step % 2` 交换 `1↔4,2↔3`，`field.rs:40-61`）、`encodde_neighborhood`（按 `gid` 对四种 2×2 块取 `[CellType;4]`，`field.rs:73-90`）、`get_idx_clamp` 边界钳制（`field.rs:107-114`）、`Field::step` 全同步双缓冲更新（`field.rs:126-151`）。
- `Rules::rules` 在测试配置下做线性查找，未匹配返回原图案（`src/rules.rs:81-84`）；`Rules::new` 与 `with_symmetry` 在非测试构建同样可用。
- 5 个单测（`field.rs:191-278`）：`test_grid_idx` 校验相位奇偶、`test_rules_invariant` 校验四沙不变、`test_encode_nh` 与 `test_encode_nh_small_field` 校验邻域编码、`test_step` 用 4×5 小场验证一次步进后的邻域。
- `Makefile:10-11` 的 `test` 目标执行 `cargo test`；`Cargo.toml:8` 同时声明 `cdylib` 与 `rlib` 以支持测试。

## 已知偏差

- CPU 参考只实现两相位（`t%2`），GPU 着色器为四相位（`shaders/compute.frag:72-122`），两者不是等价 oracle。
- `encodde_neighborhood` 中 `gid=1` 的右邻为 `(r,c+1)`（`field.rs:78`），而着色器注释把 `(-1,0)` 标为 right（`shaders/compute.frag:140`）；因规则表对 Y 轴对称闭合（`rules.rs:14-21`），行为自洽但不可逐位对照。
- `Field::step` 与 `test_step` 残留 `println!` 调试输出（`field.rs:144-146,266-272`）。

## Alternatives considered

### Why not 只在 GPU 上用颜色标记调试？

作者确实这样干过并明确嫌慢（`text:39-40`）；在 CPU 上写参考实现可以跑 `cargo test`、可打印完整场（`Field` 的 `Display` 实现，`field.rs:155-181`），定位邻域/相位错误更快。

### Why not 不写参考实现，直接对着 GLSL 推演？

只有 9 条规则与两种相位时看似可行，但坐标翻转、行序、`gid` 映射极易出错；作者自述“不得不写 Rust 参考实现来确认自己没做显然不成立的事”（`text:42`）。

## Consequences

- 收益：规则语义（守恒、镜像、未匹配恒等）可在 CI 中低成本回归；`Field::Display` 提供可视化快照。
- 代价：CPU 与 GPU 两套实现存在漂移风险（两相位 vs 四相位、方向约定差异）；参考实现被 `#[cfg(test)]` 锁死，不能作为运行期/导出路径复用；`Field::new` 的 `fill: Fn(usize)` 与 `h-1` 行数怪癖增加了理解成本。对应的 GPU 侧设计见 [块元胞自动机与步进网格](../architecture/2026-12-17-gpu-block-cellular-automata-stepping-grid.md)。
