# DEEP DIVE 摘要：Gaia Maker 模拟内核、气候—碳循环与文明引擎（二次深挖）

> 配套正文：`DEEP_DIVE_climate_civ_engine.md`（§0–§2 模拟内核/气候碳循环）、`_part2.md`（§3–§4 文明/事件）、`_part3.md`（§5–§7 数据存档/渲染交互/字段表/迁移/避坑）。锚点相对 `repos/02-gaia-maker`，共 400+ 条 `文件:行号` 经脚本核对存在且行号不越界。

## 一句话
Gaia Maker 把“行星改造”做成一条 **Planet 单 Resource（AoS 格）+ Sim SoA 双缓冲派生场 + Params 查表规则** 的单向 14 语句流水线：气候（EBM 查表）→ 水文（4 次水汽迭代）→ 生态（肥力/生物量/碳四账本）→ 动物存量 → 文明（6×6 能源贪心拍卖）→ 全球事件 → 观测层，规模 128×64 格、1 周期=1 天。

## 10 条核心发现
1. **阶段顺序是隐性数据契约**：`advance` = `update` + `cycles+=1` + `apply_diff` + 11 个模块阶段（`src/planet/mod.rs:134-151`）。文明能源输入（`update_civ_energy`）在周期最前端用**上周期**环境计算 `domain/cr/水电/化石/赠礼`（`src/planet/civ_energy.rs:8-88`），而 `sim_civs` 末尾读**本周期**生物量——形成“混合快照”的半周期滞后。
2. **双缓冲只用于两个场**：`atemp/atemp_new` 6 次子迭代、`vapor/vapor_new` 4 次子迭代（`heat_transfer.rs:53-102`、`water.rs:74-112`）；其余是“并行算增量场 + 串行回写”（肥力、生物量、海温）或纯并行独立格（热容、反照率、拥挤度）。
3. **EBM 公式与参数**：`T_new = T + [(1−α)S·A + 地热 − σT⁴·A·(1−G_eff)]·Δt/C + 4邻扩散 + 加热器`；`α=sqrt(α_biome²+α_cloud²)`；`G = CO₂表 + 云表`（海拔衰减 `8e-5/m·atm`）；日照用 10 点纬度表（赤道 0.315→极地 0.131）；**无风带/洋流/季节**，水汽靠“只上坡受阻”的 30 行扩散近似地形雨（`water.rs:88-104`）。
4. **碳四账本闭环**：大气 `Atmosphere.mass`（Mt）↔ `Tile.biomass`（kg/m²）↔ `Tile.buried_carbon` ↔ 化石燃烧；增长需 `remove_carbon` 成功（扣 CO₂ 按 44/12、补 O₂ 按 44/32），衰减按 `min(f_O2, f_CO2)` 查表决定“释放 vs 埋藏”（`biome.rs:125-132,167-186`、`atmo.rs:89-105`）；低氧高 CO₂ 星球会自发封碳成化石燃料。
5. **文明 = 每定居点一次能量拍卖**：需求 `pop×人均能耗(10→420 GJ)`；6 能源按 `min(限供×供给, 限需×需求×控制权重)` 拆高效/普通档，效率降序贪心填满，Biomass 兜底；`energy_eff = demand/Σ(eff/η)` 低于 `energy_efficiency_required` 即 `Deserted`；`biomass_consumption = Σ impact·consume / 40000` 回写生态（`civ_energy.rs:114-303`）。
6. **文明起源概率连乘 + 硬上限**：`base_civ_prob(6e-4) × 滑条 × 物种 civ_prob × 海洋 0.15 × 体型系数 × Π(0.25/0.125/0.0625/0/…)`——有 Industrial 文明后新文明概率归零，最多 3–4 个文明（`animal.rs:237-260`、`planet.params.ron:219`）。
7. **事件双层结构**：格子级 `TileEvent`（12 变体、`SmallVec<[_;4]>` 按 `kind()` 去重，`tile_event.rs:4-39`）+ 全球级 `PlanetEvent`（瘟疫/颓废/战争/出埃及，按 kind 每周期分派一次，`event.rs:72-145`）；战争编号 `i`、`cured` 等弱关联；火不蔓延、核爆 10 周期、太阳射线 8 周期挖低 25 m、火山自然 0.4%/周期、人工 `power=20..40`（`geological_event.rs:3-115`）。
8. **数据驱动边界清晰**：动物（20）/初始星球（6）只需加 RON+PNG（动物 id 取自文件名）；群系/建筑/事件类型需改 Rust 枚举；`planet.params.ron` 的 `sim` 段 126 键 vs `SimParams` 124 字段——`aerosol_equilibrium_target`、`fertility_increase_factor_from_nitrogen_table` 被 serde 静默丢弃（脚本比对实锤）；另有 `resource_availability_factor`、`Settlement.kind`、`AnimalAttr.growth_speed` 等死字段。
9. **存档 = Planet 快照 + 自描述头 + zstd/gzip**：`[version][time][name][u16 meta][rmp(Planet)]`（`saveload.rs:128-143`），`Sim` 重建、`metadata`（调试/教程）分离；**无任何版本迁移分支**（`version` 仅打日志），`params` 版本不入档。
10. **实锤缺陷（新增/复核）**：`civ.rs:176-197` 同 `OnceLock` 两次初始化+选表反向；`misc.rs:118-121` `ConstantDist` 区间写成 `mean-d..=mean-d`（火灭绝阈值恒 0.15、太阳射线恒 25 m）；`tile_event.rs:162-167` 核爆释放碳漏乘 `burned_biomass`（恒为 `tile_area×1e-9≈60.9 Mt`）；`buildings.rs:111-122` 碳捕获器与 `remove_carbon` 重复补氧（总氧约 1.5 倍化学计量）；`heat_transfer.rs:141` 用 `NaN` 作非海格哨兵；`new.rs:95-97` 三行无操作；`Cost::Power` 两处 `todo!()`；`FixedUpdate` 里用 `Time<Real>` 门控且 `Sim.rng` 不存档（不可复现）。

## 可迁移模式（7 条）
A 查表一维响应 `linear_interpolation`；B 能量平衡气候（温室/反照率双通道 + 海拔衰减）；C 碳—生物量—氧四账本（化学计量函数统一入口）；D 6×6 能源矩阵 + 双效率档贪心 + 生态冲击系数；E 格槽位 + 全局事件表轻量实体；F 世界种子 + `(cycle, stage, tile)` 哈希确定性 RNG + 固定步长累加器；G 存档 `schema_version + params_hash + 迁移链`。

## 迁移避坑 Top 5
1. 确定性 RNG 与固定步长第一天就上（原实现不可回放/同步）。
2. 阶段顺序写成显式依赖表，避免“半周期滞后”的隐式契约。
3. RON 加 `#[serde(deny_unknown_fields)]` + 解析测试 + 表单调性检查。
4. 所有化学计量交换走统一函数（禁止散落 `mass +=`），并加守恒断言。
5. 别照抄 `NaN` 哨兵、`OnceLock` 双初始化、`ConstantDist` 区间笔误、`todo!()` 留用户分支；并行闭包内不建 RNG；给 `Planet` 变更配 schema 版本迁移。

## 局限
- 未编译运行；性能与内存为源码推断；`tile-geom` 内部布局未读；仓库群系 PNG 实测 150×100 与代码图集 150×200 尺寸不一致（发行包可能含完整贴图）。
- 精读范围：28 个 `src/planet/*.rs` 全文 + `assets.rs`/`draw.rs`/`screen.rs`/`action.rs`/`manage_planet.rs`/`saveload.rs`/`overlay.rs`/`main.rs`/`conf.rs`/`text_assets.rs`/`tutorial.rs`/`achivement_save.rs`/`platform/{native,wasm,client}.rs` 与 `ui/{mod,control,new_planet,toolbar,indicators,hover_tile_tooltip,debug_tools,map,stat,space_buildings}.rs` 关键段 + 全部 RON/TOML 配置。
