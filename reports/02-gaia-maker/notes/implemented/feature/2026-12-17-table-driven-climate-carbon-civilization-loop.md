# Agent Note: 查表驱动的气候—碳循环—文明能源闭环

Status: implemented

## Problem

行星改造游戏要让玩家的每一个动作（造林、施肥、建碳捕获器、烧化石、核战、火山、轨道镜）都产生连锁且可解释的后果，同时维持开发成本与性能：不能实现完整 GCM/地球化学模型，也不能靠脚本化事件冒充“物理”。项目需要一套既有真实量纲、又能通过数值表快速调平衡、并且能跑在 60 FPS 应用里的模拟规则。`README.md` 宣称的“基于真实物理与地质”是目标，而 `src/planet/` 的实现选择是“量纲真实 + 响应查表”。

## Decision

模拟被组织为三层可查表系统，全部参数集中在 `assets/planet.params.ron`（477 行）并由 `SimParams`/`EventParams` 反序列化（`src/planet/defs.rs:630-1000`）：

1. **物理场层（每周期，能量守恒）**：`Tile` 存 `height/biomass/fertility/temp/sea_temp/rainfall/vapor/buried_carbon/ice`（`src/planet/mod.rs:55-74`）。大气四种气体质量（Mt）换算为摩尔与分压（`src/planet/atmo.rs:118-141`）；温度用 `Planet::advance` 中的 `heat_transfer::advance`（`src/planet/heat_transfer.rs:9-175`）：日照 = 太阳常数 × 纬度表，反照率 `sqrt(α_biome²+α_cloud²)`，温室 `clamp(f_CO2(pCO₂)+f_cloud(云量))` 再乘 `max(0, 1-8e-5·海拔·atm)`，每格能量账 `C·ΔT=(inflow-outflow)·Δt + 四邻扩散 + 加热器`，每周期 6 次子迭代（`assets/planet.params.ron:25`）；降水用 4 次水汽子迭代（`:60`）、海平面二分（`src/planet/water.rs:38-66`）、湿润度 `max(0, rainfall-24·(T°C-10))`（`:122-126`）。
2. **生态—碳循环层（每周期）**：肥力上限 `=100·f_temp·f_humidity·f_N`（`src/planet/biome.rs:43-54`）；生物量增长消耗大气 CO₂（`atmo.remove_carbon`，按 44/12 扣 CO₂、44/32 产 O₂，`src/planet/atmo.rs:89-100`），衰减时按 `min(f_O2(pO₂), f_CO2(pCO₂))` 决定回大气与埋入 `buried_carbon` 的比例（`src/planet/biome.rs:125-132,167-186`）；群系在 10 种之间按阈值 + 优先级 + `mean_transition_time` 概率迁移（`:194-265`）。
3. **文明—能源层（每周期）**：六时代 × 六能源矩阵（`assets/planet.params.ron:272-305`）；`process_settlement_energy`（`src/planet/civ_energy.rs:114-284`）计算需求、本格/8 邻供给、化石与赠礼按人口分摊、核能按时代比例，拆高效/普通档后按效率降序贪心分配，`energy_eff=demand/Σ(consume/eff)` 低于 `energy_efficiency_required[age]` 则定居点变 `Deserted`（`src/planet/civ.rs:159-168`）；生态冲击 `Σ impact[src]·consume[src]/40000` 变为 `biomass_consumption`，化石消耗回写 `buried_carbon` 并 `release_carbon`（`src/planet/civ_energy.rs:286-303`）。

数据驱动扩展点：动物只加 `*.animal.ron` 与图集（`src/planet/defs.rs:238-258`、`src/assets.rs:320-358`）；群系/设施/星球同理；`Requirement` 枚举把成就/教程/UI 门槛统一成可序列化条件（`src/planet/requirement.rs:5-108`）。

## Alternatives considered

- **硬编码规则与常量（无参数文件）**：最快起步、无需 serde 与资产合并。被否原因：气候/生态/文明有上百个相互耦合的系数，改平衡必须重编译，且无法做自定义星球；作者把 `SimParams` 做到 110+ 字段并文档化单位（`src/planet/defs.rs:630-882`），正是为了让调参脱离代码。
- **脚本引擎（Lua/JS）跑规则**：可让 Mod 作者改公式。未被采用：跨平台（含 wasm）嵌入成本高、每格每周期回调会破坏 SoA 批量计算与 rayon 并行；项目只用 RON/TOML 数据文件加 `bevy_asset_loader`（`src/assets.rs:27-61`），没有脚本层。
- **真实数值模型（完整辐射传输/流体/地球化学）**：最接近“真实物理”，但对单人项目与实时帧率不现实；项目改为真实量纲 + 4–12 点折线表近似，并用 6/4 次子迭代弥补显式格式稳定性（`src/planet/heat_transfer.rs:50`、`src/planet/water.rs:74`）。

## Consequences

- **收益**：调整 `planet.params.ron` 即可改变全球反馈；`src/planet/` 对 Bevy 零依赖、函数签名统一 `(planet, sim, params)`；`overlay.rs` 直接把 6 个标量场做成色阶叠层（`src/overlay.rs:38-106`），调试与玩家理解成本低；一个不到 17.5k 行的 Rust 项目支撑起“行星改造 + 生态 + 文明 + 事件”完整体验。
- **代价与已知上限**：没有季节循环（纬度日照表固定，`assets/planet.params.ron:11-22`）、没有风带/洋流（各向同性四邻扩散）、没有磷循环/海洋酸化/甲烷等；表之间没有交叉校验，`assets/planet.params.ron` 已出现 `aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table` 等结构体无对应字段的冗余项（serde 默认忽略）；`SimParams` 单文件过大，修改一个字段的影响范围难从类型上追踪。**重访信号**：当玩法需要季节/洋流/真实气候预测或 Mod 作者自定义公式时，应在保持查表层不变的前提下引入“季节相位维度”与脚本/ WASM 插件接口。
- **确定性与可测试性**：模型全由查表与概率构成，极适合用纯函数单测覆盖（插值、化学计量、梯形隶属），但仓库当前 0 测试且 RNG 不入存档（`src/planet/sim.rs:97`），导致表写错（如 `src/planet/misc.rs:118-121`、`src/planet/tile_event.rs:162-167`）长期未被发现。

## Verification

- `rg -n "fn sim_atmosphere|fn advance\\(planet: &mut Planet, sim: &mut Sim, params: &Params\\)" src/planet/` 可定位物理、生态、文明阶段的入口。
- `src/planet/biome.rs:172-186` 中 `atmo.remove_carbon` / `release_carbon` 与 `buried_carbon` 的写入构成碳闭环；`src/planet/civ_energy.rs:286-303` 的 `consume_buried_carbon` 闭合化石链路。
- `assets/planet.params.ron` 的 `energy_efficiency`/`energy_high_efficiency`/`energy_source_limit_by_age` 与 `src/planet/defs.rs:855-882` 的字段逐项对应。
