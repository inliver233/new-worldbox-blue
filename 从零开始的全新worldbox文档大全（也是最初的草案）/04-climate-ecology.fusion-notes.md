# 04 气候与生态 — R1 融合附注（fusion-notes）

> 配套主文件：`04-气候与生态.md`（v0.3，R1 初融，2026-12-17）。本文件只放主文件放不下的长证据表、推导与映射，不另立第二套定义；与主文件冲突时以主文件与 `CONTRACTS-R0.md` 为准。状态戳沿用 §1.6 六档；`[本稿推断，待验证]` 为设计初值。

## 1. 证据锚点长表（项目/专题 → 结论 → 落点）

| # | 锚点（文件:行 / 节） | 结论要点 | 主文件落点 | 证据等级 |
|---:|---|---|---|---|
| 1 | `04-songs-of-foss:sote/game/ecology/recalculate-biomes.lua:18-109` | 逐条范围匹配、`t.biome = b` 后不 break → 后匹配覆盖前者；非“第一匹配胜出” | §2.6 勘误、D-04-01 | 公开源码（专题 02/10 回读） |
| 2 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua:429-472` | 42 群系 `biomes_load_order`；`rocky-wasteland` 排首位（兜底位置） | §2.6 | 公开源码（专题 02 回读） |
| 3 | `04-songs-of-foss:sote/game/raws/biomes-loader.lua` + `tile.lua:70` | `bog/marsh/swamp` 依赖 `has_marsh`，该字段只初始化为 false、全仓无置真 → 三群系永不可达 | §2.6 可达性校验、§12.2 | 公开源码（专题 02 回读） |
| 4 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:38-86,190-232,438-500` | 四功能型（灌木/草/针叶/阔叶）乘子模型、60000 软上限归一、季节雨差惩罚 `(low/high)^1.75` | §5.1、§5.4（系数入 RON） | 公开源码（专题 02 回读） |
| 5 | `04-songs-of-foss:sote/game/ecology/plant-simulation.lua:147-158` | `if sand >= sand_max` 分支里算 `clay_aeration_loss`（实锤静态 bug，应比较 clay）；第 229/343 行默认值语义不一致 | §5.1 属性测试、§12.2 避坑 3 | 公开源码（专题 02 回读） |
| 6 | `04-songs-of-foss:sote/main.lua:96`、`sote/game/entities/world.lua:405-420` | 月度弛豫 `VEGETATION_GROWTH=0.005`；只对 `settled_province` 弛豫、未定居区停生成值 | §5.1、§5.2、§12.2 避坑 12 | 公开源码（专题 02 回读） |
| 7 | `04-songs-of-foss:sote/game/economy/diet-breadth-model.lua:79-148` | `Te=(18W−10C)/(W−C+8)`、温权、`pp/wood/game/fruit/seeds/fungi` 系数（0.5/0.4/0.3/0.2、0.125、0.875、0.25/0.75） | §5.4 NPP 生产层 | 公开源码（专题 02 回读） |
| 8 | `04-songs-of-foss:sote/game/ecology/carrying-capacity.lua:14-23`、`world-gen/spawn-tribes.lua:52,134-148` | 按省汇总 `foragers_limit`；出生人口与部落落地门槛 | §5.4 `RegionSnapshot`、§8.2 | 公开源码（专题 02 回读） |
| 9 | `23-thrive:src/auto-evo/Miche.cs:213-309`、`simulation/MichePopulation.cs:399-447` | Miche 生态位树、相对分 + 剪枝、叶能量 / 个体成本 = 人口 | §8.5 | 公开源码（专题 10 回读） |
| 10 | `23-thrive:src/auto-evo/steps/ModifyExistingSpecies.cs:30,82-117`、`simulation_parameters/Constants.cs:1331,1637,1661` | 每物种 `TotalMutationsToTry=20`、递归上限 3、`AUTO_EVO_MINIMUM_VIABLE_POPULATION=5`、突变结果默认就地继承父种 ID | §8.5、§6.4 | 公开源码（专题 10 回读） |
| 11 | `23-thrive:src/auto-evo/AutoEvoRun.cs:72-89,336-379` | `GatheringInfo→Stepping→Ended` 后台步骤、`ExternalEffect` 合并、单步 5–20 ms 可取消 | §8.5、§5.4（外部效果语义） | 公开源码（专题 10 回读） |
| 12 | `23-thrive:src/auto-evo/steps/CalculatePopulation.cs:67-69` | `new XoShiRo256starstar()` 未显式种子 → Auto-Evo 非确定（反例） | §8.5 随机纪律、§12.2 避坑 17 | 公开源码（专题 10 回读） |
| 13 | `02-gaia-maker:src/planet/biome.rs:194-265`、`assets/biomes/list.biomes.ron:1-140` | 群系 `priority` + `mean_transition_time`（80–200 周期）+ Fire/Nuclear 强制 1.0；`evolve_from` 加权 DAG | §2.6 迟滞相变、§8.5 `evolve_from` | 公开源码（专题 02/10 回读） |
| 14 | `02-gaia-maker:src/planet/plague.rs:46-95`、`src/planet/sim.rs:97` | 聚落级瘟疫状态机（lethality/target_pop/传播）；`Sim.rng` 不存档（反例） | §8.4 瘟疫、§12.2 避坑 4 | 公开源码（专题 02 回读） |
| 15 | `01-ashfolk:src/simulation/nature/fire.ts:28-29,304-331,386-401` | 上坡 `exp(1.5·slope·rise)` 0.4–3、余烬抛射、受热阈值、雪阻断引燃 | §4.3 坡度增量（默认关）、§3.5 | 公开源码（专题 02 回读） |
| 16 | `01-ashfolk:src/simulation/nature/succession.ts:24-32,72-124,180-211` | 顶极哈希（不落盘）、72 天上限、种子来源半径 4 格/8 天、恢复预算 | §4.5、§8.3 | 公开源码（专题 02 回读） |
| 17 | `01-ashfolk:src/simulation/nature/surface.ts:8-24`、`src/world/cell-set.ts:1-87` | 每 tick 只处理 32 行、活跃集 `CellSet` | §1.4、§11.4 | 公开源码（专题 03 回读） |
| 18 | `26-worldengine:worldengine/simulations/biome.py:10-116`、`precipitation.py:31-109` | Holdridge 7×8 生命带；降水无高程/风向（“雨影”宣称未实现） | §2.6 派生 Holdridge、§2.8 反例 | 公开源码（专题 01/02 回读） |
| 19 | `20-powder-toy:src/SimulationConfig.h:10-41` | `CELL=4` 粗格连续场、`AIR_TSTEPP/TSTEPV/VADV`、`HeatConduct/250` | §1.4（粗格预留）、§3.5 | 公开源码（专题 03 回读） |
| 20 | `24-alien:README.md:50`、`source/Data/CellTypeConstants.h:46-63`、`CudaNumberGenerator.cuh:130` | 开放式演化无适应度；枚举 14 项细胞类型（12 功能）；主机 `rand()` 原子游标非确定 | §8.5 反例、§12.2 | 公开源码（专题 10/11 回读） |
| 21 | `05-stella-dei:src/simulation/planet.zig:1402-1453`、`DEEP_DIVE_climate_grid_simd_SUMMARY.md` | 温室项量纲错约 10⁹、热传导不守恒 → 不做碳氧闭环 | §0、§2.8 | 报告（研究稿 R-WG 转引） |
| 22 | `06-rim-rs:crates/rimworld_sim/src/camera.rs:30-42` | 渲染镜头写回 `update_rate` 使确定性破裂（反例） | §1.4、§8.3（LOD 持久状态） | 公开源码（专题 02/06 转引） |
| 23 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125` | 错峰 + 累计 dt / `discrete_chance` | §1.4、§11.4 | 公开源码（专题 02/10 转引） |
| 24 | `E:/worldbox/docs/research/verification.md:18`；`E:/worldbox/docs/ecology.md:144,167` | 旧构建 12 图 25 年物种账逐 ID 对账（EV-14）；雷击林火 634/692/615/943→0/19/0/0 | §6.1、§8.2、§12.2 | 台账【旧构建】EV-13/EV-14 |
| 25 | `synthesis/blueprint/PERF_BUDGET.md` §2.1/§2.3/§3.3 | EV-P01/P02/P03/P13/P15/P16；结论 1–2（全图精算不可行、脏块需活跃 ≤10% 才进 0.30 ms） | §1.1、§11.4、§12.2 | 原型实测（`[原型未迁移]`） |

> 说明：锚点 1–23 经专题 02/03/10 与 R-WG/R-WX/R-CR 回读并登记；本次 R1 未直接重读 `repos/`。`E:/worldbox` 锚点来自 `evidence-ledger.md` EV-13/EV-14。

## 2. `SPREAD_LUT` 推导与抽样（误差 ≤ 1‰）

公式：`SPREAD_LUT[f] = round(1000 × 0.08 × (f/255)^1.5)`，`f = 0..=255`，`LUT[255] = 80`（千分比）。构建期由该公式离线生成 256 项 `u16` 表并冻结进 `fire.ron`（`data_hash` 覆盖），运行期零浮点。旧稿 `0.08 * (f/255).powf(1.5) * wind_f * …` 与新表的最大差 ≤ 1‰（即 `chance_permille` 的 1000 分格中至多 1 格），满足“与旧 `powf` 误差 ≤1 级”验收。

| `fuel f` | 0 | 16 | 32 | 48 | 64 | 96 | 128 | 160 | 192 | 224 | 255 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 旧公式（‰，未取整） | 0.00 | 1.26 | 3.56 | 6.53 | 10.06 | 18.48 | 28.45 | 39.76 | 52.27 | 65.86 | 80.00 |
| `SPREAD_LUT[f]` | 0 | 1 | 4 | 7 | 10 | 18 | 28 | 40 | 52 | 66 | 80 |

**上限核对**：`base 80 × wind_f 30/10 × diag 10/10 = 240‰ = 0.24/tick`；`0.24/tick × 4 m / 0.1 s = 9.6 m/s`（A-03 范本）。斜角 `×7/10` → 168‰。湿度、采食、干旱只能降低；坡度默认 `slope_k_x10=0`（`slope_q10=1000`），开启后 `p.min(240)` 封顶。若同时有 `drought_mult ×2`，仍被 240 封顶（即干旱只提高达到上限的概率，不提高火线物理上界；如要放宽须重新走 A-03）。

## 3. 旧 → 新 气候/生态值逐条修订详表（R-WG §3.8 全表扩展）

| 草案位置（v0.2） | 旧值/旧写法 | 新值/新写法 | 依据 | 证据等级/戳 |
|---|---|---|---|---|
| §1.2 每格预算 | 12 B + 新增 4 B = 16 B“正好触顶” | 引用 `C-01`：16 B 热层 12 字段 + `EcoDynamic` 2 B/格（懒分配）+ 派生 `shadow` | C-01、A-01、D-01 | 【代码事实】〔R0:C-01〕 |
| §1.2 `grazed` 衰减 | 每 4 tick 衰减 1 | `GRAZE`(10 tick) 到期 −1 | `C-01/W-01` | 【代码事实】〔R0:C-01/W-01〕 |
| §2.1 温度递减 | 每 100 m 降 6.5 °C | `lapse_c_per_m = 0.35`（压缩高程） | D-01 | 【代码事实】〔R0:C-01/H-03 邻近；研究稿 R-WG §5.1〕；[依据: R-WG §1.4 D-01] |
| §2.1 海洋保温 | 水格 `t×0.6 + sea_c×0.4` | `sea_blend_dist=8`、`sea_blend=0.5`（近海 8 格内与海面温度混合） | D-08 | [依据: R-WG §1.4 D-08] |
| §2.1 季节写回 | 季节切换写 `temp = base + offset + heat` | `temp` 只读基准；`temp_at(base, tick, amp, heat, air)` 查询；季节只写 `flags.SNOW`/`state.ice` | 03 温度单函数 | [依据: R-WG §3.1、§3.4] |
| §2.2 湿度 | `biome.base_moist + shadow + rain_offset − dry_offset` | 生成期 `moist_base + coast_bonus + river_bonus − shadow_s`；运行期只加减动态项；删 `biome.base_moist` | D-04 | [依据: R-WG §1.3.4] |
| §2.3 雨影 | 04 自带扫描；03 另有亏缺累加 | 04 的 `sweep_line` 为唯一实现，03 调用；补 `old_shadow` | D-03 | [依据: R-WG §1.3.3] |
| §2.4 风向 | `hash(world_seed,"wind")` 四选一 | `climate.ron` 的 `wind.dir` 默认 West，入 `WorldHeader`；块摆动只影响火/气味 | C-03 | 【代码事实】〔R0:C-01/H-10 邻近〕；[依据: R-WG §1.3.2] |
| §2.5 活跃块 | 32/64 tick 轮询季节 | 保留；周期表单一引用 `C-02/FREQ` 与 13 章 | C-11 | 【代码事实】〔R0:C-02/FREQ〕 |
| §3.1 水深 | `(base as f32 * flow).round()` | `(base as u16 * flow_permille + 500) / 1000` | C-02 | [依据: R-WG §1.2.3] |
| §3.2 河流 | `flow: 0–4`；切河下游每 400 tick 水位 −1 | 消费 `flow_dir`（低 5 位 `level`）+ `RiverClass`（None/Creek/Trunk/Great/Mega；阈值 `T/3T/9T/27T`）；编辑走 `rehydro` | C-03、D-07 | 【代码事实】〔R0:C-01/H-10〕；[依据: R-WG §1.3.1] |
| §3.3 冰封 | `state` 位 2–3 + `flags.ICE` | `state[3:2]`；`flags` 无 ICE（位 2 = `SNOW`）；薄/厚按连续两冬 | D-06 | 【代码事实】〔R0:C-01/STATE-02、FLAG-02〕 |
| §4.3 火蔓延 | `0.08 * (f/255).powf(1.5) * wind_f * …`，`f32`，`rng::u01` | `SPREAD_LUT[256]` + 整数权重 + `chance_permille`；上界 240‰ | C-02、A-03 | 【代码事实】〔裁决 A-03〕；[依据: R-WG §5.6(6)] |
| §4.5 留种 | `recover = years_to_mature×4`（最大 20） | `EcoDynamic.recover: u8`（≤20）+ `state[7:4]=stage`（8/12…） | D-02 | 【代码事实】〔R0:C-01/W-01、STATE-03〕 |
| §6.2 死因 | 7 类 `DeathCause` | 14 变体 `wb_core::death::DeathCause` + `Ledger` 13 列映射 + `wb_sim::death::kill` | C-15 / BL-C-15 | 【代码事实】〔R0:BL-C-15〕 |
| §7.2 承载量 | `f32` 五因子乘积 + `ceil` | `habitat_score_q10`（Q10 整数 + `range_fit` 查表 + `eps_q10`）；生产层 NPP→`foragers_limit` | C-02 | [依据: R-WG §3.7] |
| §7.1 营养级 | `Prey/Plant` 单一营养级 | 最长路径 + 杂食多来源权重；寄生/共生不计营养级 | — | [依据: R-CR CR-15] |
| §8.2 饥饿阈值 | `饥饿 ≥ 400`（0–1000 尺度） | `hunger_q ≥ 40`（0–100 尺度，C-10）；冷却 `next_search_tick` 不用 `(tick+id)%170` | C-10 | 【代码事实】〔R0:C-10〕 |
| §9 物种清单 | 40 静态表 | 首批 40 + 批/LOD/测试组/CR/art 列；目标 300–600；生境引用 03 的 26 id | GAP-02、CR-12/14/22 | 【代码事实】〔R0:D-07〕 |
| §10.2 `biome.ron` | 含 `base_moist` | 删除 `base_moist`；加 `eco` 子块（`pft_base`、`tree_max_m`、`pft_tree_conifer_permille`、`transition_time_cycles`） | D-04 | [依据: R-WG §3.8] |
| §10.3 物种文件 | `Species(...)` in `species.ron` | `CreatureDef(...)` in `assets/species/<id>.ron`；`Species` 只作生态学术语；运行期 `Fauna` | C-07、CR-22 | [依据: R-CR CR-22] |
| §2 群系 | 未写判定语义 | 26 = 16 陆 + 10 水/冰；“后者覆盖”+ 兜底置首 + 可达性 | C-21、D-07 | 【代码事实】〔R0:D-07〕 |
| §11 长跑 | 每年列 22 项 | 加 `foragers_limit_q10, npp_sum, bucket_overflow, biome_coverage_ok`；加 `biome_coverage.csv`/`event_log.csv` | GAP-13 | 【代码事实】[依据: 专题 02 R12] |

## 4. 可积分公式与误差界推导（GAP-13 补充）

**口径**：13 章是“远区积分/激活补结”的唯一 owner（`C-02/SYS-0018` `INTEGRATE`，周期 8，`Stagger::Hash(0x494E5445)` 按块坐标错相；`chunks_state` 段 10 存 `sim_mode/last_tick/revision`）；本节只证 04 的可积分量误差界。

1. **`recover` 季度倒计时**：令 `q(t) = floor(t/100)`。对区间 `[t0, t1]`：`r(t1) = max(0, r(t0) − (q(t1) − q(t0)))`；跨过的每个季度边界按 `recover` 当时的阶段应用恢复曲线。因 `recover` 是整数、每季 −1，闭式与逐步精算逐位相等（误差 0）。`t1 mod 100 != 0` 的余数不扣，留到下次 `catch_up`。
2. **`veg` 再生**：在无天气/无火/无编辑的块上，`k = regen × tf × mf × gf >> 30` 与 `t0` 时的 `temp/moist/cloud/grazed` 有关；这些量在区间内不变（否则块会被 `WeatherCell`/编辑唤醒），故为常数。令 `n = (t1 − t0)/10`（整周期数），`v(t1) = min(cap, v(t0) + k·n)`。整数乘加与 clamp 结合：若逐步累加 `v ← min(cap, v + k)` 单调不减，则与闭式 `min(cap, v0 + k·n)` 完全相等（误差 0）；`v0 + k·n` 用 `u32` 计算不溢出（`k ≤ 255×? ≈ 1024`、`n ≤ 大图/8` 可取 `u64`）。`n` 的余数（`(t1 − t0) mod 10`）留到激活补结或下轮积分。恢复期曲线为分段线性（`progress = 1 − recover/maturity`），在季度边界间线性，故在整格季度步上同样精确；非季度边界不推进恢复曲线（见 1）。
3. **`grazed` 衰减**：`g(t1) = max(0, g(t0) − n)`，`n = (t1−t0)/10`；与逐步 `saturating_sub(1)` 逐位相等（误差 0）。
4. **天气耦合（`moist`/`flags.SNOW`/`air_temp_c`）**：若块被 `WeatherCell` 覆盖，闭式 `clamp(m + round(Δmoist × w̄ × Δt/40))` 与逐 40 tick 步进在单调段完全一致；仅在跨 0/255 饱和或 `w̄` 取区间中点时差 ≤ 1（±1 容差，T-WX-06，[依据: 研究稿 R-WX §2.6]）。默认策略更保守：被 `WeatherCell` 或 `Hazard` 覆盖的块**不积分**，直接唤醒进精算；闭式只用于“天气体强度恒定段”的休眠/半活跃块。
5. **`state.ice` / `flags.SNOW`**：阈值判定只在 100 tick 季节边界执行（`t0, t1` 取整到季节边界）；季节之间 `temp_at` 的 `season_offset` 不变，冰/雪无天气时恒定，闭式 = 逐步（误差 0）。寒潮/暴风雪（`WeatherCell`）覆盖的块不积分。
6. **不可积分**：`Burns`（火恒在活跃块；8 邻传播）；薄冰破裂（个体交互，事件驱动）；连通分量（图结构，事件标脏重建）；元素层（只活跃块）；`NPP`/承载量/`RegionSnapshot`（每季全量重算）。**任何 8 邻传播或图结构变化都不得积分**。
7. **激活补结**：块从 `Periphery/Background` 切回 `Loaded/Settled` 时，先对 `[last_tick, now)` 跑闭式积分（含余数），再交给精算；由于闭式与逐步等价（或天气 ±1），`world_hash` 与“全图常热”一致（T-ECO-25，D12-08）。若等价测试失败，按 `C-04 §4.7` 默认只保留“脏块跳过 + 分频”，关闭积分层。

## 5. 首批 40 → 20 章 148 候选映射与二/三批配额建议

- 映射见主文件 §9 `CR` 列：1,2,3,6,5,7,8,11,12,13（食草 A 组）；29,30,32,34,56,42,43（捕食/飞行）；51,52,53（洞穴）；55,57,58,59（水生/底栖/海鸥）；72,108,113,114,115,121（神话）。`新` = 148 候选中无同名条目（`fish/salmon/turtle/shrimp/crab/eel/heron/urchin/clam/swallow`，10 个），建议 20 章在二批补入候选池（可作为鱼群/底栖/湿地鸟类的生态位补充；`turtle` 与候选 #102 `giant_turtle` 不是同一物种，不强行合并）。
- 批次建议（与 01 X 系列、20 章对齐）：`batch1` = 40（C0 内容档，本章表）；`batch2` ≈ 80–120（区域特化 + 水生/洞穴/飞行补全，C1）；`batch3` ≈ 60–100 顶层 + 200–350 变体/成长阶段（C2）；神话 6 → 12–20（05/21）。
- 三组测试自动生成：每个 `CreatureDef.eco` 生成 `spawn/hunt/starve` 三条夹具（触发 / 阻止 / 迟到失败），由 20 章 §6.6 L3 门禁统一跑；`eco-run 5000 tick` smoke 检查“活得过且不爆炸”。

## 6. 自检 10 项（§1.11）结果

1. 头信息块 5 行齐全（标题 + 版本/修订/主责/上游/下游）：通过（第 1/3 行，块位于前 5 行）。
2. 四节齐全：`调研依据`、`决策记录`、`验收与测试`、`开放问题` 均存在且带 C/GAP 处置表：通过。
3. 每条 C/GAP 有处置或“不做 + 理由”：C-01/02/03/11/15、GAP-02/06/12/13 全部在 `调研依据` 处置表与 §0“不做”列明；GAP-06 只做切片并说明其余不做：通过。
4. 新数字带六档戳/`[本稿推断，待验证]` + 行内锚点；无 `【未找到依据】` 当事实：通过（`[依据: …]` 133 处、`〔R0:…〕` 94 处）。
5. 锚点抽检 ≥10 条可定位：通过（见 §1 长表 1–25；R0 行号、研究稿节号、专题号、EV-P/EV 号均存在）。
6. 字段/枚举/常量只在一处定义：`TerrainBase` 归 03、`SystemId` 归 `wb_core`/12、`DeathCause` 归 `wb_core::death`、`BiomeRule` 归 03、`CreatureDef` 归 20、预算数字归 13；04 只定义 `EcoDynamic`/`BurnState`/`ClimateGrid`/`RegionSnapshot`/`SpeciesVariant`/`NicheNode`/`ExternalEffect`/`EnvKind` 等 04 owner 对象：通过。
7. 每条新增落到数据结构/伪代码/参数/测试至少一项：通过（每节均含代码块、参数表或测试 ID）。
8. 每条 MUST 有测试 ID：M-04-01…M-04-29 ↔ T-ECO-01…T-ECO-29：通过。
9. 旧决策保留、改名全章替换：§12.3 以删除线保留被推翻条款；旧 `DeathCause`/`flow 0–4`/`river_flow`/`base_moist`/`powf`/`6.5 °C/100 m` 均已记录并替换；全章搜索无旧定义残留（删除线行除外）：通过。
10. 中文字数 ≥ 6500（不含本附注）：主文件约 1.88 万汉字（见 CH-04.md 统计）：通过。
