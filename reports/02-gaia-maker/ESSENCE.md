# 02-gaia-maker 精华提炼卡（ESSENCE）

> 每条包含：机制（带锚点）→ 为什么有效 / 设计洞察 → 可迁移模式（数据结构 / 接口 / 伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。所有路径相对 `repos/02-gaia-maker`。

---

### 精华 1：单一 `Planet` Resource + `Sim` SoA 双缓冲工作区（而非逐格 ECS 实体）

- **机制**：整个世界是可序列化的一个 `Planet { cycles, basics, state, res, map: Array2d<Tile>, atmo, water, space_buildings, events, civs, stat, reports }`（`src/planet/mod.rs:118-132`），由 `Planet::advance` 固定顺序调用 12 个过程式阶段（`:135-151`）。瞬态中间量放在不存档的 `Sim`（`src/planet/sim.rs:11-76`），其中温度与水汽用 `atemp/atemp_new`、`vapor/vapor_new` 双缓冲，每轮子迭代后 `std::mem::swap`（`src/planet/heat_transfer.rs:54-102`、`src/planet/water.rs:74-112`）。Bevy ECS 只用于状态、事件、系统排序与精灵组件。
- **为什么有效 / 设计洞察**：行星模拟的实体是 8192 个同构格子，逐格 Entity+Component 会带来 archetype 管理、查询过滤与序列化成本，却换不来局部性；AoS `Tile` 让逐格串行逻辑（事件、动物、文明、碳交换）一次取全字段，SoA 工作区让单一标量场可被 rayon 安全并行。`Sim` 可重建意味着存档只保留“真相状态”，派生量零维护成本。
- **可迁移模式**：
  ```rust
  struct World { tiles: Array2d<Tile>, atmo: Atmo, civs: HashMap<CivId, Civ>, ... } // 可序列化
  struct Scratch { temp_a: Array2d<f32>, temp_b: Array2d<f32>, albedo: Array2d<f32>, ... } // 不序列化
  fn step(w: &mut World, s: &mut Scratch, p: &Params) {
      precompute(w, s, p); // 按阶段写入 Scratch
      for _ in 0..N { par_write_b_from_a(s); swap(a, b); }
      apply(w, s, p);      // 串行结算回 Tile
  }
  ```
- **适用边界与代价**：单 Resource 会被 Bevy 调度器视为独占，所有读写 `Planet` 的系统实际串行；新增阶段需手动维护 `Planet::advance` 的因果顺序；缺少 ECS 的“按组件过滤”表达力，若游戏需要大量异构个体（英雄、部队实体、物品）则需另建代理层。重访信号：当实体种类/数量级增长到逐格槽位无法承载时。
- **对自研 WorldBox-like 的落点**：把“世界物理场 + 宏观文明”放在 Resource 内（吃 AoS+SoA 红利），仅为“可移动个体/肉眼可见单位”建轻量代理池（或 ECS 实体），并用 `Sim` 承载并行场；不要把每个地形格注册成 Entity。

---

### 精华 2：用查表一维函数拼出的能量平衡气候模型（EBM）

- **机制**：每周期（1 周期=1 天，`assets/planet.params.ron:4`）：日照 = 太阳常数 × 纬度表（`src/planet/heat_transfer.rs:194-206`，表 `assets/planet.params.ron:9-20`）；反照率 `sqrt(α_biome² + α_cloud²)`（`src/planet/heat_transfer.rs:37-46`）；温室 `G = clamp(f_CO2(pCO₂) + f_cloud(云量), 0, 1)`（`:183-192`），再乘 `max(0, 1 - 8e-5·max(h_above_sea,0)·atm)` 做海拔修正（`:61-66`）；每格能量账 `C·ΔT = (inflow - outflow)·Δt + Σ 0.5·air_diff·C_air·(T_adj - T_p) + heater`，其中 `outflow = σT⁴·(1-G_eff)`、`inflow = insolation·(1-α)·A + 地热`（`:68-99`）；每周期 6 次子迭代（params `n_loop_atmo_heat_calc: 6`）。海洋有独立深海层热容与 0.02 扩散（`:104-159`），初始温度用 `T=((1-α)S/(σ(1-G)))^{1/4}`（`:209-222`）。
- **为什么有效 / 设计洞察**：全部物理量有真实量纲（K、W/m²、J/K），但响应关系用 6–10 点的折线表表达，使“CO₂ 加倍升温、冰反照率正反馈、海拔降温、云的双向效应”都能通过调表获得；显式扩散用 6 次子迭代换稳定性，代码量不到 230 行却支撑了整个星球的玩法因果。
- **可迁移模式**：`fn table(pairs, x) -> y` 线性插值（越界取端点，`src/planet/misc.rs:4-27`）；所有物理参数集中在 `SimParams` + RON；扩散用 `0.5·k·cap·(T_adj - T_p)` 并只读旧缓冲写新缓冲。
- **适用边界与代价**：忽略风带/洋流/潜热/湿度平流，只做各向同性四邻扩散；显式格式稳定性依赖子步数；对真实气候预测无意义，适合“可解释、可调参、可控成本”的游戏气候。若地图尺寸/时间步改变需重新标定扩散系数与子迭代次数。
- **对自研 WorldBox-like 的落点**：温度/降水层照此实现即可获得“工业变暖—冰盖融化—海平面上升—森林迁移”的叙事链；把表放进数据文件并提供调试叠层（`src/overlay.rs:48-104` 已有 6 层可视化）便于策划调参。

---

### 精华 3：碳—生物量—氧的闭环，以及“埋藏比例表”

- **机制**：肥力上限 `= 100·f_temp(T)·f_humidity(H)·f_N(pN₂)`（`src/planet/biome.rs:43-54`）；生物量上限取 `max_fertility(×O₂ 因子×海陆系数)`、`max_humidity`、`max_pop(定居点人口压制)` 的最小值（`:284-325`）。增长时 `atmo.remove_carbon(Δbiomass·A·1e-9)`（成功才增，CO₂ 按 44/12 扣、O₂ 按 44/32 加，`src/planet/atmo.rs:89-100`）；衰减时按 `ratio = min(f_O2(pO₂), f_CO2(pCO₂))` 把一部分碳埋入 `Tile.buried_carbon`，其余 `release_carbon` 回大气（`src/planet/biome.rs:125-132,167-186`；O₂ 0→1.0、0.5→0.001；CO₂ 0→0、0.2→1.0）。肥力变化还以 `soil_nitrogen=4e-11` 折算大气氮（`src/planet/biome.rs:107-110`）。
- **为什么有效 / 设计洞察**：三条查表曲线就把“森林是碳汇、埋碳成煤、高氧让枯枝落叶氧化返回大气、低氧原始地球封碳”这些复杂地球化学规律压缩成可玩游戏机制，并且让玩家操作（施肥、碳捕获、烧化石）直接进入同一守恒账本。
- **可迁移模式**：`carbon_weight = tile_area * 1e-9 * Δbiomass`（kg/m² → Mt），所有气体操作经 `remove_carbon/release_carbon` 两个原子函数，保证 O₂/CO₂ 化学计量一致；埋藏比例以两轴查表取 min。
- **适用边界与代价**：氮只通过肥力折算，没有氮肥工业/固氮细节；海洋生物量用 `sea_biomass_factor=0.05` 一刀切；没有甲烷、海洋酸化、磷循环。重访信号：需要“农业革命/工业化肥料”级玩法时。
- **对自研 WorldBox-like 的落点**：若做生态/文明联动，优先实现这套“生物量↔CO₂↔埋碳”三相账本；它是文明能源（化石燃料）的物质基础。

---

### 精华 4：群系 = 阈值 + 优先级 + 平均转移时间的迟滞相变

- **机制**：10 个群系定义在 `assets/biomes/list.biomes.ron`（温度/降水/肥力/生物量阈值、`priority` 1–25、`mean_transition_time` 80–200 周期、`z`、反照率、再蒸发率）。每周期 `process_biome_transition`（`src/planet/biome.rs:194-265`，按格并行）：海格按温度切 `Ocean/SeaIce`；冰厚 ≥2 m 立即 `IceSheet`；陆地格在当前满足阈值则取当前优先级，否则 0，在所有满足阈值且优先级更高的群系中选最高者，以 `1/mean_transition_time` 概率迁移；火/核爆事件格概率强制 1.0；`before_start` 阶段用 0.5。
- **为什么有效 / 设计洞察**：避免“气候一过线所有格子齐刷刷跳变”的突变；阈值集合天然形成多稳态（草原↔森林↔沙漠↔冰盖），优先级表达“演替顶极”，平均转移时间让生态演替慢于日天气。
- **可迁移模式**：数据表 `BiomeAttrs{ requirements, priority, mean_transition_time, z, albedo }` + 每格只做一次 O(#biomes) 判定，无需邻域依赖（邻域只用于绘制）。
- **适用边界与代价**：群系不看邻居，会出现棋盘状斑块（所以 `LayeredTexMap` 渲染层做了平滑）；高优先级群系“可越过中间态”直接出现；将群系数×N 的判定放并行闭包且每格新建 RNG 有开销/不可复现。
- **对自研 WorldBox-like 的落点**：可原样迁移为地表类型系统；若要更平滑，可在迁移概率里乘邻域同群系占比或加“传播前沿”修正。

---

### 精华 5：格子槽位 + `SmallVec` 事件的轻量实体模型

- **机制**：`Tile { biome, structure: Option<Structure>, animal: [Option<Animal>; 3], height, biomass, fertility, temp, sea_temp, rainfall, vapor, buried_carbon, ice, tile_events: TileEvents(SmallVec<[TileEvent; 4]>) }`（`src/planet/mod.rs:54-74`）。`Structure` 枚举包含 6 种设施与 `Settlement(Settlement)`（`src/planet/defs.rs:146-154`）；`TileEvent` 12 变体（`:174-221`），`insert` 按 `kind()` 去重替换（`src/planet/tile_event.rs:8-14`），非定居点格自动 `retain` 掉定居点专属事件（`:52-54`）。
- **为什么有效 / 设计洞察**：绝大部分格子没有任何事件，SmallVec 内联 4 槽让常态零堆分配；“同 kind 唯一”简化了推进逻辑；把移动单位（Vehicle/Troop）也表达为“附在格上的事件”后，不需要独立的单位表、ID 池、存读档迁移——它随 Tile 自动序列化。
- **可迁移模式**：`enum TileObj { Building(B), Unit(U), Overlay(Event) }` + 固定槽位；`StructureKind` 由 `EnumDiscriminants` 自动生成用于计数/查表/去重（`src/planet/defs.rs:140-166,168-234`）。
- **适用边界与代价**：一格同时只能一个建筑、每个体型一个动物物种；无法表达两个同类事件并存；移动单位每周期只能一格，且不能随机堆叠数量（Troop 用 `str` 合并）。若未来需要“个体可见的军队/商队”，需扩展为独立代理。
- **对自研 WorldBox-like 的落点**：把“地块建筑 + 地表覆盖事件（火、污染、瘟疫、军队路过）”做成每格槽位，可极大简化存档与销毁逻辑；独立个体（WorldBox 的“小人”）应另建池化实体并以引用的方式关联地块。

---

### 精华 6：动物存量动力学：`n∈[0,1]`、5×5 拥挤核与梯形适宜度

- **机制**：`sim_animal` 每 5 周期（`assets/planet.params.ron:199`）遍历每格三个 `AnimalSize` 槽。生长 `dn = 0.01·(n/cap)·(1 - n/cap)`，clamp ±0.2，`n<0.04` 灭绝（`src/planet/animal.rs:58-74`）。承载力 `calc_cap`：栖息地匹配 ×（陆地 `biomass/12.5`，海洋 `fertility/30`）× 温度梯形适宜度（±5 °C 斜坡）× 按体型的 O₂ 区间（`livable_oxygen_range`）× 定居点效应（`src/planet/animal.rs:189-235`）。拥挤度 `cr` 用 5×5 权重核（外圈 1、内圈 2，中心 excluded：`src/planet/misc.rs:81-103`），同种 1.0、竞争异种 0.2；分裂概率 `clamp(0.7·(0.6n - cr),0,1)`，成功后 8 邻选可承载格、自身 `n/2`（`src/planet/animal.rs:76-113`）；进化 `evo_exp += n`，满 100 后以 `0.01×滑条` 概率查加权演化表（`src/planet/sim.rs:198-240`）；拥挤致死 `clamp(0.02·(cr-0.65),0,1)`；游走概率 0.2、按 `cap_dest/cap` 接受（`src/planet/animal.rs:164-186`）。
- **为什么有效 / 设计洞察**：不模拟个体也能出现“生境梯度决定密度、拥挤导致扩散与死亡、隔离导致演化”的生态感；`n` 是占位率而非数量，天然与格子承载力解耦；梯形隶属函数消除了布尔阈值造成的分布断崖。
- **可迁移模式**：`f(x)=trapezoid(min,max,ramp,x)`（`src/planet/misc.rs:52-78`）；`congestion_rate` 固定偏移数组 `CALC_CONGESTION_TARGET_TILES`；概率 = `clamp(a·(b·n - cr),0,1)` 这类“密度—压力”线性组合。
- **适用边界与代价**：每格每尺寸仅一个物种；演化即替换槽位，不保留谱系；动物模拟串行扫全图且 `calc_cap` 重复计算较多；RNG 不可复现。
- **对自研 WorldBox-like 的落点**：适合做“背景生态层”（鱼群、森林兽群、虫害）驱动文明承载力与资源；需要“可爱可见的小动物”时再叠加表现层个体即可。

---

### 精华 7：文明起源概率的连乘抑制因子

- **机制**：`calc_civ_prob = base_civ_prob(0.0006) × (state.civ_prob/100) × animal.civ_prob × 水生因子(0.15) × 体型因子{0.1,1.0,0.5} × Π_{已有文明} factor_by_existing_civs[该文明最高时代]`，其中 factor 表为 `(0.25, 0.125, 0.0625, 0, 0, 0)`（`src/planet/animal.rs:237-260`、`src/planet/defs.rs:778-781`、`assets/planet.params.ron:216-219`）。进化经验满 100 后先尝试进化，失败分支再尝试文明化（`src/planet/animal.rs:115-161`）；`tutorial::CIVILIZEABLE` 可全局关闭（`src/tutorial.rs:11, 63-90`）。
- **为什么有效 / 设计洞察**：简单的乘法表同时控制了“文明数量上限（1–3 个）”“文明代际压制（越发达的存在越不可能再出现新文明）”“不同物种/体型的天赋差异”，无需全局调度器或硬编码 if；玩家可用“文明概率”滑条统一缩放（0..=200%，`src/ui/control.rs:159-170`）。
- **可迁移模式**：把“世界级稀缺约束”写成随状态变化的概率乘数表；手动干预接口与自动概率共用一个入口（`Planet::civilize_animal`，`src/planet/action.rs:123-126`）。
- **适用边界与代价**：一旦首个文明进入工业时代，新文明概率归零，多样性收敛；概率极低（0.0006 量级）导致自然出现依赖长周期/高演化滑条；`is_evolve` 与 `is_civ` 互斥于同一次判定（同周期只能二选一）。
- **对自研 WorldBox-like 的落点**：若希望“多文明并立”，把乘数表改成随总文明数/地图面积衰减的平滑函数而非硬零；若希望“文明从野蛮部落自然涌现”，保留此机制并给出可观测 UI 提示。

---

### 精华 8：6×6 能源矩阵 + 双效率档贪心分配 + 生态冲击耦合

- **机制**：需求 `demand = pop × energy_demand_per_pop[age]`（10→420 GJ）。供给：本格与 8 邻非定居点格的太阳/风（按太阳常数查表）与水力/地热（按降雨查表 + 地热均摊），乘 `(1 - settlement_cr)` 折减拥挤；化石/赠礼按人口份额从 `civ_sum` 分摊；核能按时代比例（原子 `clamp(0.2+tech_exp,0,1)`、早期太空 1.0）（`src/planet/civ_energy.rs:137-168`）。每类能源分“高效档/普通档”，高效档受 `high_efficiency_limit_by_supply/demand` 与文明 `energy_weight` 限制；按效率降序贪心填满需求（`:170-225`），`energy_eff = demand / Σ(消耗/效率)`（`:237-239`），低于 `energy_efficiency_required[age]` 定居点进入 Deserted（`src/planet/civ.rs:159-168`）。生态冲击 `impact = Σ energy_source_biomass_impact[src]×consume[src]`（生物质 1.0、风/光 0.02、水/地热 8e-5、化石 4e-5、核 2e-5），除以 `biomass_energy_factor=40000` 得生物质消耗（`src/planet/civ_energy.rs:264-284`）；化石能耗再回写埋碳消耗与 CO₂ 释放（`:286-303`）。
- **为什么有效 / 设计洞察**：一张 6×6×多组表让六个时代的能源结构（生物质→水/风→煤→核→太空）在数值上自然演进，不需要写“工业革命触发器”；同时把“烧得越多、林子砍得越多、CO₂ 越高”变成守恒耦合，文明滑条（能源权重）给玩家调控空间。
- **可迁移模式**：`supply[src]`、`consume[src]` 数组 + `(eff, supply)` 候选列表降序贪心；`sum_eff` 求加权调和效率；生态冲击作为能源消费的线性映射回写到共享资源账本。
- **适用边界与代价**：所有定居点同代共享同一张表，空间异质性只通过本格/8 邻资源体现；化石供给被截断为每文明 36 格 Top-N（`src/planet/civ_energy.rs:60-67`）；水资源/矿藏不随消耗枯竭（除埋碳外），导致“水力/核能/地热”近乎永续；核废料只体现为 `waste` 消耗。
- **对自研 WorldBox-like 的落点**：这是本项目最值得完整移植的“宏观文明引擎”骨架；若要深化，可把 `energy_source_biomass_impact` 扩展到水污染/土地占用，把化石资源改为真正可枯竭的储量场。

---

### 精华 9：人口 Logistic + 统一滑条混合公式

- **机制**：定居点容量 `cap = settlement_max_pop[age] × planet_area_factor(radius 相对平方) × 温度/O₂适宜度(含 civ_temp_bonus[age])`；状态修正（Growing=cap；Stable=±5% 波动；Declining/Deserted=pop×0.94/0.20）；`dn = base_pop_growth_speed(0.001) × pop × (1 - pop/cap)`；增长受 `settlement_blocked_by_tile_event` 与 `pop_growth` 滑条影响（`src/planet/civ.rs:54-101`）。滑条统一经 `apply_control_value(value, ratio, control) = value·(1-ratio) + value·ratio·(control/100)`（`src/planet/misc.rs:105-109`），默认 control=100；滑条 UI 0..=200%（`src/ui/control.rs:228-261`）。
- **为什么有效 / 设计洞察**：`ratio` 让“自然部分”与“可被玩家调节部分”解耦（如森林化 90% 可调、10% 固定；人口 100% 可调）；同一公式服务 6 处控制，玩家看到的是“滑块”，模拟里仍是同一套微分/限制逻辑；`planet_area_factor` 让星球半径直接缩放所有定居点容量。
- **可迁移模式**：`struct CivControl { pop_growth: i16, tech_development: i16, aggressiveness: i16, energy_weight: BTreeMap<EnergySource,u8> }`（`src/planet/defs.rs:306-323`）纯数据、可存档、可被 UI 直接绑定。
- **适用边界与代价**：人口是单一标量，无年龄结构、粮食库存、迁徙（除载具/出埃及）；“稳定态”±5% 随机波动引入额外非确定性；滑条倍率超过 200% 无上限风险（`i16` 可表达更大但 UI 限制）。
- **对自研 WorldBox-like 的落点**：任何“玩家可调但默认按自然规律演化”的参数都可套此混合公式；把倍率与比例记在文明结构里即可支持按文明差异化控制与存档。

---

### 精华 10：统一分频约定 + 按周期取模的“随机事件轮盘”

- **机制**：所有低频逻辑在函数入口 `if planet.cycles % INTERVAL != 0 { return; }`：动物 5、扩张 7、科技 5、状态评估 8（`src/planet/civ.rs:12`）、随机事件 10（`:13, 315-321` 中 `cycles%10 == 1/2/3/4` 分别触发载具/瘟疫/颓废/战争）、兵力补给 3 偏移 0、部队与科技传播 3 偏移 1、出埃及检查 4、成就检查 10、地质火山每周期概率、历史与监控 100、自动存档 1000。`setstats` 等用偏移避免同周期扎堆全图扫描。
- **为什么有效 / 设计洞察**：不引入独立调度器或时间轮，每个系统自己声明频率；不同偏移把重计算错峰摊到不同周期，降低单周期峰值（例如扩张 7、科技 5、事件 10 的 lcm 周期才会叠加）；代码极易搜索与审计。
- **可迁移模式**：`fn every(cycles, n, offset)`；常量定义为 `const X_INTERVAL_CYCLES: u64` 或放进 RON（项目二者混用，建议统一到 RON 表）。
- **适用边界与代价**：频率散落各处，没有总表，容易写错/遗漏（如 `src/planet/war.rs:5`、`src/planet/exodus.rs:5` 硬编码未参数化）；“%”语义下暂停/加速会改变低频事件的真实时间间隔；无法表达“下一帧必须执行”的延迟任务（项目里用事件状态 `remaining_cycles` 实现倒计时，如 `TileEvent::BlackDust{remaining_cycles}`）。
- **对自研 WorldBox-like 的落点**：建议做成集中式 `TickSchedule` 表生成各系统频率与相位偏移，兼顾错峰与可调；延迟/倒计时统一用 `remaining_ticks` 字段。

---

### 精华 11：开局预热（spin-up 150 周期）再交给玩家

- **机制**：`Planet::new` 在生成高度→放埋碳→水量二分校准海/陆比例后，先 `advance` 数轮、`init_temp` 辐射平衡初始化、再 `before_start` 状态推进 `cycles_before_start=150`（`assets/planet.params.ron:413`；雪球初始条件强制反照率 0.8，`src/planet/new.rs:82-110`），最后 `cycles=0`、清历史、材料清零并写首条统计（`:112-116`）。
- **为什么有效 / 设计洞察**：噪声高度图、任意大气组成与初始温度直接开始会经历剧烈瞬态（海洋蒸发、暴雪、群系乱跳）；预热让温度场、水汽场、肥力与群系达到准平衡，玩家第一眼看到的就是“稳定世界”。`before_start` 把群系转移概率调高到 0.5，加速从裸岩到植被的演替。
- **可迁移模式**：`fn new_world(seed, params) -> World { gen_height(); place_resources(); calibrate_sea_level(); spin_up(N); reset_counters(); }`；预热参数化，可做加载进度条或异步任务。
- **适用边界与代价**：开局计算量 = N×单周期成本（N=150），低端机/大图需进度提示；预热期间的随机序列消耗影响后续不确定性；`target_sea_level/area` 校准依赖二分调用 `update_sea_level`（每次遍历全图+改群系），较贵但只发生在开局。
- **对自研 WorldBox-like 的落点**：强烈建议引入“世界预热”，尤其当有气候/生态模拟时；可缓存预热后的世界作为“预设星球”，缩短开新档等待。

---

### 精华 12：上帝工具统一入口：`CursorMode` + `CursorAction` + 成本检查 + 立即重算

- **机制**：10 种 `CursorMode`（`src/screen.rs:33-45`）由工具栏/面板写入；`mouse_event` 在地图区域发 `CursorAction { p, _drag }`（`src/screen.rs:201-223`）；`cursor_action` 分发（`src/action.rs:32-146`），先查 `buildable/placeable` 或 `enough_to_consume`（`src/planet/action.rs:4-19,87-103`），再调用 `Planet` 方法写入状态并调用 `planet.update`（不推进周期的重算，`src/planet/mod.rs:154-167`），随后 `update_draw.update()` 置脏；资源不足时悬停提示由 `cursor_mode_lack_and_cost` 统一计算（`src/action.rs:160-200`）。
- **为什么有效 / 设计洞察**：把“选择工具—点击地图—校验成本—改世界—刷新画面”收敛成一条数据流，所有玩法共用资源与重绘机制；`update` 与 `advance` 分离使暂停状态下操作仍即时生效。拖拽（`_drag=true`）使 `EditBiome` 可连续刷群系。
- **可迁移模式**：`enum Tool { None, Build(BuildingKind), Event(EventKind), Spawn(Species), ... }` + `Event<ToolUse>`；`fn apply(...) -> Result<(), Cost>` 统一返回成本缺口供 UI 显示；`fn refresh_derived(world)` 与 `fn step(world)` 分离。
- **适用边界与代价**：调试工具（`EditBiome/ChangeHeight/PlaceSettlement/CauseEvent`）与正式工具混在同一枚举且无成本检查（`src/action.rs:110-143`）；`EditBiome/ChangeHeight` 每次拖动都全图统计建筑（`src/planet/buildings.rs:134-155`）；`Cost::Power` 未实现 `consume`（`src/planet/resources.rs:48`）。
- **对自研 WorldBox-like 的落点**：直接复用这套架构；把调试/作弊工具拆成独立 `DebugAction` 通道；给每个工具声明成本字段，由统一校验器处理，避免“某工具漏检”。

---

### 精华 13：模拟刷新率与渲染帧率解耦（脏标记 + 可见范围裁剪）

- **机制**：`update` 用 `Time<Real>` 门控推进：Slow 250 ms / Medium 100 ms / Fast 每帧（≤30 Hz，`delay_counter` 卡顿降频）→ 到 `screen_refresh_rate`（7/15/30 FPS，`src/manage_planet.rs:235-243`）才 `update_draw.update()`；`DrawPlugin` 只在 `need_update` 时清空并重建 `Local<Vec<Entity>>` 中的精灵，且只遍历 `InScreenTileRange`（`src/draw.rs:150-220,222-315`）；`reset_update_draw` 每帧末清标记（`:546-548`）。相机缩放 4 档（1.5/1.0/0.75/0.5）下，`centering` 由窗口尺寸与相机反算可见瓦片范围（`src/screen.rs:284-296`）。
- **为什么有效 / 设计洞察**：实体重建比“逐格 diff 更新组件”实现简单且无残留 bug；在 8192 格规模下每次重绘至多数千实体，Bevy 足以承受；地图外零渲染成本；玩家操作置脏后下一帧即见反馈，不受模拟速度限制。`update_animation` 以 500 ms 定时器只改图集索引，不触发重建。
- **可迁移模式**：`#[derive(Resource)] struct RepaintFlag(bool)`；`fn mark_dirty` → 渲染系统 `if !flag { return; }`；可见集由相机 + 屏幕矩形求交；`Local<Vec<Entity>>` 作为每系统私有实体池。
- **适用边界与代价**：每帧全量 despawn/respawn 会产生 GC/分配压力与视觉闪烁风险（此处靠瞬时完成与 `PresentMode::Fifo` 掩盖）；`InScreenTileRange` 仅在 `Centering` 事件时更新（若窗口尺寸变化未发 Centering 需依赖 `on_resize` 补发，`src/screen.rs:457-477`）；不适合高频粒子/每帧变化的动态场景。
- **对自研 WorldBox-like 的落点**：大地图优先采用“可见范围重建 + 脏标记”；若需要 60 FPS 流畅镜头移动，可把“相机移动”与“模拟刷新”分开：镜头移动时平移现有实体或重算可见集但不重建全部贴图。

---

### 精华 14：3×3 角块拼贴 + 群系 `z` 层级的地形渲染，及单色叠加层

- **机制**：每个群系贴图是 3×3 格（每格 48 px、内部 24 px 角块，`src/assets.rs:242-255`）；绘制时对每格每层（自身 + 8 邻中 `z` 更低者，`src/draw.rs:109-148`）按四邻是否同层计算角连通类型（`corner_idx` 5 种，`:532-544`），映射到 6×8 图集索引，1 格拆 4 块角片（`:173-219`）；Transform z 用 `biome.z/10` 排序（`:213`）；叠加层激活时给所有贴图图集索引加行偏移切到“单色版”（`:170,192,241,273`），并在最上层放 64 级半透明色板材质的 `Mesh2d` 矩形（`src/draw.rs:461-509`、`src/overlay.rs:39-106,149-211`）。
- **为什么有效 / 设计洞察**：无需外部自动拼贴（autotile）生成器，靠“四角二值组合→5 种角型”就能把方块网格渲染成有有机边界的 2D 地图；群系 `z` 值同时决定“哪些层存在”和“谁盖住谁”（如森林 z 34 低于草原 40，故森林画在草原下方并在地表露出），形成生物群系过渡；叠加层复用同一贴图集切单色，视觉统一且零额外绘制状态爆炸。
- **可迁移模式**：图集布局 `(groupX, groupY)` 3 列×4 行 × 每格 2×2 角片；`corner_idx(a,b,c)` 查表 `(T,T,T)->0,(T,F,_)->1,(F,T,_)->2,(F,F,_)->3,(T,T,F)->4`；`LayeredTexMap: Array2d<ArrayVec<Biome, 9>>` 每格缓存“可见层列表”。
- **适用边界与代价**：每格可能产生 4×层数 个精灵（通常 1–2 层）；需要为每个群系出专门 6×8 图集（含单色变体）；`update_layered_tex_map` 每次脏时全图重算（O(9N·biomes) 但很轻）；依赖贴图规范，不易快速换美术风格。
- **对自研 WorldBox-like 的落点**：若做 2D 方格地形，这套方案可直接照搬；3D/像素风可改用自动瓦片算法，但“z 层叠 + 叠加层单色化”的思路仍适用。

---

### 精华 15：存档只存 `Planet`，`Sim` 重建；自描述头与元数据分离

- **机制**：`save_to` 中 `rmp_serde::to_vec(planet)` → `SaveFile::to_bytes` 依次写 `u8+version`、`u8+time("YYYY-MM-DD HH:MM:SS")`、`u8+name`、`u16 BE+msgpack(named) metadata`、随后 `planet_data`（`src/saveload.rs:128-143`）；native 再 zstd level 3（`src/platform/native.rs:44-58`），wasm gzip+base64 进 localStorage（`src/platform/wasm.rs:27-61`）。读档头部可单独解析用于列表（`header_only`，`src/saveload.rs:145-188`），完整读取后 `rmp_serde::from_slice::<Planet>`，`Sim` 用 `Sim::new` 重建（`src/manage_planet.rs:388`）。`SaveFileMetadata { debug_mode_enabled, tutorial_state }` 与 `Planet` 分离存储（`src/saveload.rs:109-115`）。
- **为什么有效 / 设计洞察**：自描述头让“列存档/显示名称时间”无需反序列化大载荷；元数据独立使“调试模式/教程进度”可以随存档但不污染领域模型；压缩在平台层抽象，原生与浏览器共用同一套 `SaveFile` 布局；每个星球一个目录，自动/手动文件名用前缀区分并保留固定数量（`src/saveload.rs:284-315`）。
- **可迁移模式**：`fn bytes = header(version,time,name,meta) || payload`；`fn load_header(reader)`；`SaveState { current_save_sub_dir, dirs, manual_files, auto_files, metadata }`。
- **适用边界与代价**：没有 schema 版本迁移，只有 serde `default`；`Sim` 中 `working_buildings` 等首帧前为空（靠 `SwitchPlanet` 时 `planet.update` 补齐，`src/manage_planet.rs:182-185`）；`Params` 不随档保存，旧档会使用新版本数值；存档大小随地图 O(N) 线性增长（8192 格估计压缩后百 KB–MB 级）[推断]。
- **对自研 WorldBox-like 的落点**：采用自描述头 + MessagePack/二进制 + 平台层压缩；显式把“世界状态 / 派生缓存 / 规则参数 / 用户元数据”分开；尽早引入 `schema_version` 与迁移函数表，避免后期旧档不可读。

---

### 精华 16：`Requirement` 条件枚举——成就、教程、UI 门槛三处复用

- **机制**：`Requirement` 枚举 8 个变体（`StructureBuilt{kind,n}`、`SpaceBuildingBuilt`、`BiomeTiles`、`PartialPressureHigherThan`、`AnimalTiles`、`Settlements{n,animal_id}`、`CivPopGrowthAdjust{range}`、`OrbitalMirrorAdjust{range}`），`check(&self, planet) -> bool` 直接扫描世界（`src/planet/requirement.rs:3-108`）。成就条件（`src/planet/achivement.rs:61-201`）、教程检查清单（`src/tutorial.rs:195-252`）和 UI 面板解锁条件（`src/ui/control.rs:128-144`）都用它。
- **为什么有效 / 设计洞察**：把“检测型玩法条件”从代码 if 提升成可序列化、可组合的数据类型；成就与教程几乎不需要额外判定逻辑；UI 门槛（如“有施肥厂才显示森林化滑条”）与教程步骤天然一致。
- **可迁移模式**：`#[derive(Serialize, Deserialize)] enum Requirement { ... }` + `fn check(&self, world: &World) -> bool`；achievment = `(id, Requirement)`；tutorial checklist = `Vec<(Step, Requirement)>`。
- **适用边界与代价**：`check` 每次都全图扫描（如 `BiomeTiles`/`Settlements` 计数 `iter().filter().count()`），频繁调用（每帧教程、每 10 周期成就）在 N 很大时是 O(N·条件数)；`range` 条件只检查是否存在满足者而非全部；没有“事件驱动增量计数”。可改为维护计数器/脏更新。
- **对自研 WorldBox-like 的落点**：适合做成就/任务/教程/解锁门槛的统一数据层；性能敏感时加“周期性重算 + 缓存”或由世界变更时更新计数器。

---

### 精华 17：并行边界：能并行的场与不能并行的账本

- **机制**：可并行（`rayon::par_iter_mut` 写新缓冲/读旧缓冲）：热容/反照率/大气温度子迭代/海洋扩散（`src/planet/heat_transfer.rs:19-46,54-133`）、水汽扩散（`src/planet/water.rs:75-112`）、肥力/生物量增量/群系转移（`src/planet/biome.rs:47-96,136-165,195-264`）、拥挤度（`src/planet/civ_energy.rs:12-24`）。必须串行：大气总质量账本（`src/planet/atmo.rs`）、碳交换回写（`src/planet/biome.rs:168-186`）、海气交换（`src/planet/heat_transfer.rs:136-159`）、建筑效果（`src/planet/buildings.rs:62-132`）、动物（可变 RNG 与跨格搬移 `src/planet/animal.rs:44-187`）、文明与事件（`src/planet/civ.rs`、`src/planet/tile_event.rs`）。线程数 `--num_threads` 默认 4（`src/main.rs:44`），wasm 单线程（`src/platform/wasm.rs:160`）。
- **为什么有效 / 设计洞察**：作者精准划分了“纯局部算子”和“全局守恒账本”：凡是只依赖旧缓冲邻居的场都并行，凡是需要全局累加（气体质量、CO₂ 账本）或跨格搬移（动物/载具/部队）的保持串行，避免锁与原子；`Sim` 的 SoA 布局正是为 `par_iter_mut().enumerate()` + `Coords::from_index_size` 服务。
- **可迁移模式**：`par_iter_mut().zip(par_iter()` 同时写新场读旧场；`mem::swap` 交换双缓冲；`std::mem::take` 或闭包返回值收集全局和；静态 `LazyLock<Vec<WeightedIndex>>` 缓存只读权重（注意每张表独立 `OnceLock`，勿复用）。
- **适用边界与代价**：并行闭包内 `misc::get_rng()` 每格新建 RNG（`src/planet/biome.rs:196`）开销与不可复现；串行账本阶段在 N×k 时成为 Amdahl 瓶颈；没有按行分块、任务窃取粒度调优或 SIMD；多线程只在 native 有效，浏览器版性能打折。
- **对自研 WorldBox-like 的落点**：把“纯局部更新”与“全局守恒/跨格移动”分开实现；前者按块并行，后者尽量把累加改成归约（每线程局部和再合并）以减少串行段；RNG 采用“格子坐标+种子+周期”的确定性哈希而非线程 RNG。

---

### 精华 18：值得警惕的“不要照抄”模式（从真实缺陷提炼）

- **机制（反例清单）**：
  1. `src/planet/civ.rs:176-197` 同一 `static CHANGE_WEIGHT: OnceLock<...>` 被两次 `get_or_init`（第二张下降权重表永不生效），且 `if biomass_decrease { change_weight } else { change_weight_decrease }` 分支与命名相反；
  2. `src/planet/misc.rs:118-121` `ConstantDist` 采样区间写成 `mean-d..=mean-d`，随机性退化为常量；
  3. `src/planet/tile_event.rs:162-167` 核爆释放碳覆盖了已算好的 `burned_biomass`，仅用 `biomass_density_to_mass()`（每格 1 kg/m² 对应 Mt）；
  4. `src/ui/help.rs:229` 对 `Cost::Power` 使用 `todo!()`（一配置即 panic）；`src/planet/resources.rs:48` `Cost::Power` 的 `consume` 也是 `todo!()`；
  5. `assets/planet.params.ron` 中 `aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table` 等字段在 `SimParams` 无对应定义，被 serde 静默忽略；
  6. `src/planet/heat_transfer.rs:141` 用 `NaN` 表示非海格 `sea_temp`；`src/planet/civ.rs:270` 对 `civs.get_mut` 直接 `unwrap()`；`src/planet/civ.rs:307` 降代阈值 `-100` 硬编码而升代阈值在 RON。
- **为什么有效 / 设计洞察**：这些缺陷都源于“单一数据源”缺失——同一张表/同一个量在代码多处重复定义、或把校验写成运行时假设。它们为自研提供了具体的测试点与类型设计教训。
- **可迁移模式（防错）**：权重表用独立 `static` 命名或直接用 `HashMap` 缓存；配置结构加 `#[serde(deny_unknown_fields)]`；数值哨兵用 `Option<f32>`/专门枚举；ID 查找用 `get()` + 显式错误处理；硬编码阈值移入参数表并加单测。
- **适用边界与代价**：Rust 编译器能防类型错误，防不了“逻辑自洽但语义相反”的表与分支；需要行为级单测（当前仓库 0 测试）与属性测试（守恒量、概率范围）。
- **对自研 WorldBox-like 的落点**：把以上 6 条直接转为代码审查清单；特别是 RON/JSON 配置加载启用未知字段报错、所有 `todo!()` 禁止进主干、RNG 范围写单测。

---

### 精华 19（补充）：报告/监控/历史/成就的“慢周期观测层”

- **机制**：报告 `BTreeMap<Reverse<u64>, Report>` 最新在前，持久告警单独 `Vec` 合并迭代（`src/planet/report.rs:11-93`）；监控每 100 周期检查 4 阈值并维护持续告警（`src/planet/monitoring.rs`、`assets/planet.params.ron:471-476`）；历史 `VecDeque<Record>` 每 100 周期采样 9 指标保留 101 条（`src/planet/stat.rs:59-87`）；成就每 10 周期检查并将解锁集以 `Vec<u16>` rmp+base64 持久化（`src/achivement_save.rs:19-60`）。`DestroyPlanet` 用 `Stat::record(3000, params)` 回看历史（`src/planet/achivement.rs:165-175`）。
- **为什么有效 / 设计洞察**：把“玩家感知层”全部放在低频采样上，成本极低却形成时间线叙事（历史曲线、告警、成就）；`record(cycles)` 让“曾经辉煌而后毁灭”这类条件成为可能，无需保存完整日志。
- **可迁移模式**：`struct History { ring: VecDeque<Sample> }`，`sample(ticks)` 取 `ticks / interval`；告警用判别式去重（`src/planet/report.rs:55-58`）；成就独立于世界存档。
- **适用边界与代价**：100 周期采样会丢失短期尖峰；`Record` 含每文明人口 `FnvHashMap`，文明数多且历史长时内存线性增长（101 条可接受）；成就读到的是上一周期 `sim` 缓存。
- **对自研 WorldBox-like 的落点**：这层“慢观测”应作为独立子系统设计，供 UI 曲线、成就、教程与新玩家回顾使用；采样间隔、保留条数做成配置。
