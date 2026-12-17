# Agent Note: 阶段顺序即隐式数据契约（advance 流水线的半周期滞后）

Status: implemented

## Problem

`Planet::advance` 在单个函数里串联 11 个模拟阶段，各阶段共享同一个 `Planet` 与 `Sim`，没有声明式依赖表，也没有“上周期快照 / 本周期值”的类型区分。维护者或迁移者若只按函数名猜测读写关系，很容易误以为所有阶段看到的都是同一时刻的世界；而像 `update_civ_energy` 这类放在周期头部、却消费上周期环境场的阶段，会让因果调试和阶段重排变得脆弱。

## Decision

作者选择“固定顺序 + 每阶段只读前序已更新的字段”的过程式流水线（`src/planet/mod.rs:134-151`）：`update` → `cycles += 1` → `res.apply_diff` → `atmo` → `civ_energy` → `tile_event` → `buildings` → `heat_transfer` → `water` → `biome` → `animal` → `civ` → `event` → `stat`。

其中 `update_civ_energy` 在周期第 4 步就计算 `sim.domain`、`sim.settlement_cr`、`sim.energy_hydro_geothermal`、`sim.energy_wind_solar` 与每文明的 `fossil_fuel_supply`/`gift_supply`/`total_pop_prev`（`src/planet/civ_energy.rs:8-88`），这些派生表依赖 `map[].rainfall`、`map[].buried_carbon`、`map[].structure` 等**上周期末**的地表值；而第 11 步 `sim_civs` 里的 `process_settlement_energy` 计算 `biomass_eff_factor` 时读到的 `tile.biomass`/`tile.fertility` 已是第 9 步刚更新的**本周期**值（`src/planet/civ_energy.rs:226-236`）。作者通过把全图扫描型派生表统一前置，省掉了一份“上周期快照”字段。

## Alternatives considered

- **为每个阶段保存上周期快照（显式双版本世界）**：语义最清晰，任何阶段都能读到“周期初世界”，也便于重放与对比；被否原因是 `Tile` 13 个字段全量复制两份会让内存与带宽翻倍，而真正跨周期滞后的只有文明能源相关的少数派生表。
- **把 `update_civ_energy` 挪到 `sim_civs` 内部、每次现算**：消除滞后、因果直观；被否原因是 `domain`、`settlement_cr` 还被 `biome`（定居点周边生长 ×0.24）与 `animal`（文明化禁止）消费，且它们需要全图扫描，放进 `sim_civs` 会让“阶段函数按固定顺序各扫一遍”的结构被打乱。
- **声明式调度表（阶段依赖图 + 拓扑排序）**：对扩展友好；被否原因是项目只有 11 个阶段、单线程作者可维护，引入调度器属于过度设计。

## Consequences

- **收益**：每个阶段函数签名统一为 `(planet, sim, params)`，顺序写在 14 行 `advance` 里一目了然；`update()`（玩家操作后的不推进刷新）可复用同一套派生函数（`src/planet/mod.rs:154-167`）。
- **代价与已知上限**：形成“半周期滞后”的隐式契约——文明能源分配用的是“上周期环境 + 本周期地表”的混合快照，玩家调轨道镜后水力/化石供给要下一周期才变，而生物量效率当周期就变；阶段重排会静默改变行为，且没有测试保护（仓库 0 测试）。**重访信号**：当需要回放/联机/多线程分阶段调度，或新增阶段必须读取“周期初世界”时，应把 `Sim` 中依赖上周期地表的字段重命名为 `prev_*` 快照或在阶段函数签名里显式传 `&WorldSnapshot`。
