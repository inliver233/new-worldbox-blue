# ecosystem-bench — D-07 三层生态（物种目录+表型变异 / 植被 PFT+NPP 慢层 / 离屏 Auto-Evo-lite 默认关）最小实测原型

独立 Cargo 项目（**std-only，零外部依赖**，`#![forbid(unsafe_code)]`）：用最小但真实的整数/定点实现验证蓝图《04 气候与生态》§1.3/§5/§7/§8.5、D-07（三层生态）与 R0 `C-02/SYS-0060/0061/0062/0076`（`ECOLOGY` 4 tick / `VEGETATION` 10 tick / `GRAZE` 10 tick / `EVO` 默认关）的**稳定性、确定性、性能与参数范围**。

- 完整结果与结论：`synthesis/blueprint/prototype-results-ecosystem.md`（`prototype-results.md` 末尾仅留链接；摘要已追加到 `prototype-results-SUMMARY.md`）
- 原始输出：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`（3 次完整运行）；`results/summary.txt`（`tools/summarize.py` 汇总：基准/微基准取 3 次中位，稳定性/确定性/扫描校验一致）
- 戳：所有数字为 `[原型实测·开发机]`；未迁移进游戏内核前引用须标 `[原型未迁移]`

## 环境、构建与运行

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`x86_64-pc-windows-msvc`，edition 2024；`[profile.release] opt-level=3, lto="thin", codegen-units=1`
- 测试机：12th Gen Intel Core i7-12700H（20 逻辑线程）、Windows 11 Home China 10.0.26100（运行期间同机有并发后台负载，p95/p99 行有噪声，故 3 次中位）
- 依赖：**无**（纯 std；不访问网络、不写 C 盘）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-eco'
cd prototype/ecosystem-bench
cargo test --release                                # 14 单测 + 24 集成测试 = 38 项，全过（约 3 s）
cargo build --release
E:/rust/target-eco/release/ecosystem-bench.exe > results/run1.txt 2>&1   # 全量约 70 s
E:/rust/target-eco/release/ecosystem-bench.exe --only selftest|stability|determinism|bench|micro|sweep
python tools/summarize.py                           # results/run1..3.txt → results/summary.txt
```

## 模块

| 文件 | 内容 |
|---|---|
| `src/rng.rs` | SplitMix64（标准参考向量自测）、五参数 `hash(seed, sys, cell, tick, salt)` / `derive_seed`、`chance_permille`、FNV-1a 64 状态哈希；SystemId 常量：`ECOLOGY 0x0060`、`VEGETATION 0x0061`、`GRAZE 0x0062`、`CLIMATE 0x0017`、`SEASON 0x0074`、`YEAR_LEDGER 0x0075`、`EVO 0x0076`、`MIGRATION 0x0077`（原型世界生成 `0x7E01`） |
| `src/species.rs` | `Guild{PlantPft,Decomposer,Herbivore,Predator,Omnivore}`、`NicheTag`（16 种）、`GenomeLite{cont:[i8;12], bits:u16}`、`SpeciesPrototype`（体型/繁殖率/寿命/食性/移动/耐温/耐湿/耐旱/掠食/攻击系数/防御/生境位图/最大密度/采食量/分解率/维持阈值/衰老率/基因位点/父代/世代/alive）、`Catalog::build(24/32/64)`（32 基础：4 PFT + 4 分解者 + 12 食草 + 7 捕食 + 5 杂食；>32 追加变体克隆到 64）、`mutate_species`（12 位点 ±1..2 + 基因带 clamp）、`suitability_q10`（区域×物种栖息地适宜度） |
| `src/world.rs` | 10 群系（water/beach/desert/grassland/savanna/forest/pine/tundra/wetland/mountain）、每格 `biome/base_temp/temp/base_moist/moist/nutrient/veg/tree/grazed/pft_q[4]/veg_cap/tree_cap`、粗格 NPP（4×4 格/粗格）、区域（16×16 格）汇总与适宜度、月度气候/NPP/上限/PFT 弛豫（0.5%/月定点 Q8）、每 10 tick 植被再生与放牧债务落格、年度顶极树弛豫（`tree += (cap−tree)/2`）、`pft_mix`/`pft_ideal`/`npp_from_parts`/`range_fit_q10`/`temp_factor_q10`/`temp_weight` |
| `src/eco.rs` | `EcoConfig` / `EcoSim`：区域 Lotka-Volterra 风格群落更新（Q8 种群）、植物共享采食池（Holling II）、捕食（Holling II 功能反应 + 防御 + 效率损失→碎屑）、分解者共享碎屑池（Holling II）、生长/衰老/密度制约/灭绝阈值、月度迁移（整只迁移）+ 再定居、年度采样、Auto-Evo-lite（`evo_step`，默认关）、状态字节/哈希（`eco_state_bytes`/`state_bytes`/`state_hash`） |
| `src/metrics.rs` | 时间序列统计（报告层允许 f64）：均值/极值/σ/相对幅度、自相关周期（抛物线插值）、过零周期、共存/灭绝/持续物种统计 |
| `src/bench.rs` | selftest、5 个稳定性场景、确定性双实例、基准矩阵（256²/512² × 物种 24/64 × 4 模式）、微基准（NPP/月度慢层/整图 ECOLOGY/整图 VEGETATION/Auto-Evo 单次）、敏感性扫描 |
| `src/main.rs` | CLI：`--only <section>`（默认全量） |
| `tests/eco_tests.rs` | 24 项集成测试（见 §测试） |

## 时间分频（对齐 R0 C-02/SYS 表与 04 §1.1）

| 系统 | 周期（tick） | 错峰 | 本原型实现 |
|---|---:|---|---|
| `ECOLOGY`（0x0060） | 4 | 区域 `r % 4 == tick % 4` | 每 tick 处理 1/4 区域：植物采食 → 捕食 → 分解 → 生长/死亡/灭绝阈值 |
| `VEGETATION`+`GRAZE`（0x0061/0062） | 10 | 区域 `r % 10 == tick % 10` | 每 tick 处理 1/10 区域：`grazed` 衰减 4 → 再生 → 放牧债务按格比例落格 → 重算区域可采食总量 |
| 月度慢层（NPP/气候/PFT 弛豫/适宜度/迁移） | 40（10 月/年） | 全局 | `climate_pass` → `npp_pass`（粗格 4×4）→ `update_caps` → `pft_relax_pass` → `recompute_region_summaries` → `recompute_suitability` → 凋落物 → `migration_step` |
| 年度（顶极树弛豫/年采样/灭绝检测） | 400 | 全局 | `tree_climax_region`（所有区域）+ `sample_year` |
| `EVO`（0x0076） | 默认 4000（可配；04 §8.5 为 400，任务要求 4000） | 全局 | `evo_step`；`evo_enabled=false` 时仅一次布尔判断，不消费随机、不写状态 |

> 原型里「区域」= 16×16 格（256 格/区域，256²→256 区、512²→1024 区），是 04 §7.2 `ECO_BLOCK` 64×64 的 1/16 简化；「粗格」= 4×4 格（256²→64²、512²→128²；R-WG §3.4 在 1024² 为 256²）。

## 模型与公式（全整数/定点；Q8 个体、Q10 比率、Q8 质量）

**植被 PFT + NPP 慢层**
- `pft_ideal(biome, temp, moist) -> [草,灌,林,湿]`：群系基础权重 + 寒冷（林→灌）+ 干旱（林→灌）+ 过湿（草/灌/林→湿），和恒 = 255。
- `npp_from_parts(pft, temp_x10, moist, light, nutrient)`：`prod = (128·草 + 102·灌 + 77·林 + 64·湿) >> 8`；`npp = prod × w(Te) × mf(moist) × light × nutrient >> 26`，clamp `NPP_MAX=8191`；`w` 为 151 项 LUT（`round(255/(1+exp(-0.2(Te-10))))`，0.5°C 步长）；`mf = min(255, moist×255/160)`。
- 每格 cap：`prod_cap = min(255, npp×3/16)`；`herb = 草+湿+灌/2`；`veg_cap = prod_cap×herb/255`；`tree_cap = prod_cap×(255−herb)/255`。
- PFT 弛豫（月度，定点 Q8，和 = 65280）：`pft += round((ideal×256 − pft)/200)`（0.5%/月，e 折 ≈ 16.7 年，取自 04 §5.1 SoE 口径），并把舍入差归一化到最大分量。
- 再生（每 10 tick，每格）：`tf = temp_factor_q10(temp)`（≤0°C 0、10–40°C 1、≥50°C 0）；`mf = moist×light>>8`；`gf = (255 − grazed/4)×4`；`vf = clamp(veg×256/cap, 24, 256)`；`regen = ((REGEN_BASE[biome]×tf×mf×gf) >> 26) × vf >> 8`；`veg = min(veg + regen, veg_cap)`。`grazed` 每 10 tick 衰减 4；放牧债务落格时 `grazed += take×64/v`。
- 年度顶极树弛豫：`tree += round((tree_cap − tree)/2)`。
- 适宜度：`land_frac × temp_fit × moist_fit × biome_fit`（Q10，各因子 `range_fit_q10`，下限 16；`< 24` 记 0）。

**动物/物种群落（每区域每 4 tick 一步）**
- 植物采食（食草 + 杂食的植物份额）：共享草池 `pool_g = Σ veg << 8`、木本池 `pool_b = Σ tree << 8`；每种需求 `demand = n × intake_q8 >> 8`，按 `graze_q10` 分草/木本；**Holling II 采食饱和** `sat_g = pool_g×1024/(pool_g + 12×Σdg)`（木本同理）；实际采食 `dg×sat_g>>10`，从区域总量扣除并累加放牧债务；`sat_plant = (sat_g×graze + sat_b×(1024−graze))>>10`。
- 捕食（捕食 + 杂食的猎物份额，按物种下标顺序结算）：`prey_equiv = Σ (n_q × pref × (1024−defense)) >> 18`；`enc = prey_equiv × attack_q10 >> 10`；`demand = n_p × predation_q10 × pred_scale >> 20`；`sat_holling = enc×1024/(enc + demand)`；`kills = demand×sat_holling>>10` 按 `share = n_q×pref_eff>>8` 比例分配；1/8 捕食效率损失进碎屑；`sat = (sat_plant×plant_share + sat_prey×(1024−plant_share))>>10`。
- 分解者：共享碎屑池 `sat_d = pool×1024/(pool + 8×Σdemand)`，`demand = n×decomp_q10>>10`；碎屑另有 `det −= det/1024` 呼吸衰减；凋落物 `npp_region_sum/2` Q8 质量/月；死亡生物量 `deaths_q8 × body >> 8` 进碎屑。
- 生长/死亡：`k = land × max_density_q8 × suit >> 10`（Q8 个体）；`g_q10 = repro×sat>>10 − repro×maint>>10 − senescence`；`k==0 → g=−1024`；`n>k → g −= over×96>>10`；`g>0 → births = min(n×g>>10, 1.25k−n)`；`g<0 → deaths = n×(−g)>>10`（进碎屑）；`n < 128 Q8（0.5 只）→ 清零并记 extinctions_local`。
- 迁移（月度）：`n ≥ 2 只` 才外迁；`flow = (n×mobility×32>>10)×suit_nb>>10`，`flow ≥ 256 Q8（1 只）` 才转移；空白适宜区（`suit ≥ 256`）从四邻最大种群以 40‰/月 再定居 1–2 只（计 `recolonizations`）。
- 初始播种（按 K 的 guild 比例）：食草 60%、捕食 10%（且仅 `suit ≥ 384`、每 3 区取 1 区播 1 只，`r%3==0`）、杂食 22%、分解者 18%；低于灭绝阈值不播。
- Auto-Evo-lite（`evo_step`，默认关）：适应度 `fit = (0.6×平均饱腹 + 0.4×(0.5 + 0.5×种群增长率))×1024`；`fit < 220 且 pop < 4 只` → 淘汰（清零转碎屑，`evo_culled`）；`fit > 560 且 pop > 200 只` → 每物种 ≤20 候选（`derive_seed(seed, EVO, species, generation, cand)` 初始化 Rng，`mutate_species` 1–3 位点 ±1..2）、按亲代 top-8 区域的候选适宜度×权重 + 耐温分化奖励评分取最优 1 个；新物种从亲代 top-8 区域各转移 1/16 种群（不凭空产生）；每事件 ≤8 新种、总物种 ≤ `max_species=96`；新物种 `generation+1`、`parent=亲代`、键 `*_evo{gen}_{id}`。

## 物种表（32 基础，参数已按「每 ECOLOGY 步 = 4 tick，100 步/年」调校）

| guild | 物种（前 24 个进 24 档；后 8 个进 32 档） | 关键参数范围 |
|---|---|---|
| PlantPft（4） | 草甸禾草、耐旱灌丛、乔木林、湿地植被 | 耐温 −8..40°C、耐湿 20..255（目录/表型层，不占种群数组） |
| Decomposer（4） | 土壤细菌、腐生真菌、蚯蚓（前 24）；跳虫（后 8） | `decomp_q10` 224–300（≈0.22–0.30 质量/个体/步）；repro 10–24、sen 2–4 |
| Herbivore（12） | 田鼠、野兔、跳鼠、旱獭、斑鹿、绵羊、岩羊、野牛（前 24）；驯鹿、貘、瞪羚、马鹿（后 8） | 体型 2–40；`intake_q8` 200–2600；`max_density_q8` 20–140（= 20–140 只/区域@满适宜）；repro 6–24、sen 1–3；`graze_q10` 820–1024（浏览器保留 18–22% 木本） |
| Predator（7） | 灰狼、猞猁、赤狐、金雕、沙蛇、鼬（前 24）；雕鸮（后 8） | `predation_q10` 110–150（0.11–0.15 猎物/捕食者/步饱和）；`attack_q10` 18–42；repro 8–16、sen 2–4；`max_density_q8` 30–80 |
| Omnivore（5） | 野猪、棕熊、獾（前 24）；浣熊、渡鸦（后 8） | `plant_share_q10` 400–600；`predation_q10` 70–120；`attack_q10` 18–34；repro 5–14 |

> 调参要点（详见 §稳定性发现）：所有动物「维持阈值」`sat* = 0.35 + sen/repro` 调到 ≈0.43–0.55；捕食者 `attack_q10 ≈ 30–42`（每捕食者对 1 个「偏好等价猎物」的遭遇率 ≈3–4%/步）是避免「捕食者把猎物吃光→自己饿死」的关键带。

## 测试（38 项 = 14 单测 + 24 集成；`cargo test --release` 全过）

单测（模块内）：SplitMix64 参考向量；`hash` 确定性/参数敏感；`chance_permille` 界与统计；FNV-1a 已知向量；`Catalog` 32 物种 5 guild 全/字段有效；24 档保留全 guild 且猎物下标有效升序；64 档变体键唯一；`mutate_species` 基因带 clamp；`suitability` 水/错群系为 0；`range_fit_q10` 行为；`temp_factor_q10`/`temp_weight` 单调；`PFT_BASE`/`pft_mix`/`pft_ideal` 和为 255；NPP 全零/边界/单调/量级；世界生成确定性与 10 群系全覆盖。

集成（`tests/eco_tests.rs`）：
- t01 目录/guild/字段；t02 pft 和 255 与成熟度单调；t03 NPP 界与零输入；t04 世界生成确定性/群系/水格 NPP=0；t05 PFT 弛豫收敛到 ideal 且和恒 65280；
- t06 双实例 2000 tick 逐字节一致（每 500 tick 检查）且异种子不同；t07 Auto-Evo 关闭：0 事件/0 新种/不写 sat 累计/与「开启但周期极大」生态状态逐字节一致；t08 Auto-Evo 开启：新物种产生（有父代/世代/键）、双实例一致、种群转移不增；
- t09 关闭再生/凋落物/迁移时追踪总质量（植物+动物+碎屑）每步不增；t10 累计出生生物量 ≤ 累计采食（植物+猎物+碎屑）；t11 植被/树/放牧/湿度界与 PFT 归一；t12 零适宜度禁区（纯水区域）种群清零并记 extinctions_local；t13 低于灭绝阈值（0.5 只）种群被清零；
- t14 捕食者-猎物平衡 + 自上而下控制（有捕食 herb < 无捕食；双方存活且有界）；t15 捕食压力 0/1×/2× 单调响应；t16 全 0 世界（无食无温无光）种群全灭；t17 全满世界无溢出、NPP/PFT 有界；t18 仅草食模式非食草 guild 恒 0 且食草繁盛；t19 再定居/迁移事件发生且迁移改变分布；t20 状态哈希对状态敏感；t21 月度/年度调度与光照；t22 种群不超 K 太多（`≤ 2K + 4096`）；t23 20,000 tick 稳定性（≥20 物种存活、全球灭绝 ≤8、覆盖 20–95%、非单一爆发）；t24 五参数哈希不塌缩。

## 结果速览（3 次中位；完整表见 `prototype-results-ecosystem.md`）

- **稳定性**：256²/32 物种 100 年（40,000 tick）默认全食物网 + PFT 慢层：**28/28 物种全程存活**（0 全球灭绝；局部灭绝 2,364 / 再定居 1,958）；食草 7,830（相对幅度 0.06，自相关周期 ≈39 年）、捕食 150、杂食 867、分解者 6,196、总数 15,043；植被均值 66.7/255、覆盖（veg>20）44.6%、树 50.7；优势种份额最大 0.38。异种子 3271：28/28 存活、食草 11,203、捕食 263。512² 50 年：28/28、食草 31,961、捕食 611。仅草食模式：12/12 食草、18,411（2.35×），覆盖 37.2%。Auto-Evo 开启（4000 tick，100 年 9 次事件）：43 新种、33 淘汰、28 基础种仍存活。
- **确定性**：双实例 10,000 tick（256²/32，PFT 慢层）每 1000 tick 状态字节比对 10/10 一致；末态哈希 `0x15661ac547c4552a`（1,218,551 B）；异种子不同；三次进程最终哈希相同。模拟内 0 浮点 / 0 HashMap / 0 unsafe。
- **性能（每 tick 平均 / P95）**：256²/24 `herb_only` 69.9/83.9 µs、`full` 88.4/118.1 µs、`full_pft` 122.9/115.6 µs（P99 1.50 ms = 月度慢层 tick）、`full_pft_evo` 120.3/102.5 µs；256²/64 为 79.1/95.4、97.8/136.2、153.8/170.2、156.8/167.9 µs；512²/24 为 295/351、325/395、462/395、457/399 µs；512²/64 为 309/431、403/572、590/692、573/655 µs（P99 6.1–6.4 ms）。
- **微基准**：月度 NPP 单次 256² 0.147 ms / 512² 0.595 ms；完整月度慢层 1.25 / 4.78 ms；整图 ECOLOGY 一遍 256²/24 0.062 ms（摊 15.6 µs/tick）、512²/64 0.677 ms（摊 168.5 µs/tick）；整图 VEGETATION 一遍 256² 0.29–0.34 ms、512² 1.19–1.30 ms（摊 119–130 µs/tick）；Auto-Evo 单次 0.06–0.09 ms（摊 0.015–0.020 µs/tick）。
- **参数范围（敏感性扫描，50 年，256²/32）**：`pred_scale` 0.5×–2.0× 均 28/28 共存（食草 7,206–9,017，覆盖 41.8–45.5%）；0×（无捕食）27/28、食草 18,144（2.3×）、覆盖 37.4%、1 个全球灭绝 → 捕食压力在 0.5×–2× 内稳健，缺失会过牧并丢 1 种。

## 与蓝图/契约的偏差与简化（引用时须注明）

1. **区域粒度**：16×16 格（256 格）而非 04 §7.2 的 64×64 `ECO_BLOCK`；物种适宜度/承载量/采食/捕食都在区域级统计群体（Q8 个体）上做，非逐个体；`ECO_BLOCK` 级参数需在迁移时按面积缩放（灭绝阈值、密度、迁移率）。
2. **灭绝阈值**：原型 0.5 只/区域（128 Q8），04 §6.4 为 5 只/区域；因区域面积是 1/16，按面积折算 ≈0.3 只 → 取 0.5 只。生产迁移到 64×64 区域时须回到 5 只（或按面积公式）。
3. **植被再生**：原型在 04 §5.2 公式上加了**密度因子** `vf = veg/veg_cap`（下限 24/256）与 Holling II 采食饱和 `pool/(pool+12·demand)`；不加则植被无恢复力（见 `prototype-results-ecosystem.md` §4）。`grazed` 衰减取 4/10 tick、抑制权重 1/4（04 §5.2 为衰减 1、权重 1）——为 50–100 年尺度可观测恢复而调。
4. **NPP 公式**：原型为 4 PFT 简化（`prod×w×mf×light×nutrient>>26`，u16 上限 8191）；未实现 04 §5.4 的 8 类觅食产出（Fruit/Seeds/Game/Fish/Shell/Fungi/Wood/Water）与海洋 `w_mar`/`fungi` 分配；`ClimateGrid` 用 4×4 格/粗格（`C=size/4`：256²→64²、512²→128²），未做 `C=clamp(size/4,128,256)` 的 2048² 折叠。
5. **物种目录**：32 基础种（4 PFT + 4 分解者 + 12 食草 + 7 捕食 + 5 杂食）+ 变体克隆至 64（非 20 章 300–500 全量）；食性为「草/木本份额 + 猎物偏好表」，无 05 章逐个体行为；PFT 物种只在目录/表型层，不占动物种群数组。
6. **Auto-Evo-lite**：周期默认 4000 tick（任务要求；04 §8.5 为 400 tick 可选）；单代变异（未做递归 ≤3 代）；候选评分 = 适宜度×亲代权重 + 耐温分化奖励（非 Thrive 生态位树/能量分配）；新种从亲代区域转移 1/16 种群；未实现 `ExternalEffect` 队列与 `NicheNode`/`PressureKind` 7 压力树；`Generation` 计数与候选随机流按 `derive_seed(seed, EVO, species, generation, cand)`（04 §8.5 为 region/step/salt 口径）。
7. **迁移/再定居**：04 §6.4 为相邻连通分区 10‰/年再引入；原型为四邻最大种群 40‰/月 再定居 1–2 只 + 整只（≥1 只）月度扩散；无陆路/水域连通分量、无 LOD0–LOD3 聚合与 `INTEGRATE` 远区积分。
8. **分解者**：04 无分解者独立物种账；原型作为第 4 guild 进目录（4 种），碎屑池为区域级；碎屑源 = 死亡生物量 + 捕食效率损失 1/8 + 凋落物（NPP 区域和 /2 Q8 质量/月）。
9. **气候**：月度为 10 月/年（40 tick），季节振幅按纬度 1.5–11°C；未实现风场/雨影/云量/光照阴影；`temp/moist` 为每格直接存值（非 16 B 热层布局）。
10. **世界生成**：fBm 值噪声 + 径向衰减 + 温度/湿度/群系规则（10 群系）；种子 135 的 256² 图陆地 49%（水 51%），沙漠/苔原占比小（206/293 格）；非 03 章生产生成器。

## 稳定性发现（对 04/10/13 章的建议摘要）

1. **采食/捕食必须用 Holling II 饱和**：`sat = pool/(pool + K·demand)`（K=12 采食）与 `sat = enc/(enc+demand)`（捕食）。`min(demand, pool)` 在 `pool >> demand` 时恒 sat=1 → 食草动物 K 限制、植被无平衡点被啃到近 0（实测 grassland veg 2.6–31 / cap 179，过牧-崩溃循环）；捕食端 `min(demand, avail)` 等价于「单捕食者每步吃 60% 猎物」→ 猎物 1 年内灭绝。
2. **再生需带密度因子**（种子/根系限制）：`regen ∝ veg/veg_cap`，否则植被无恢复力（中性漂移）。
3. **增长率按年尺度校准**：每 ECOLOGY 步（4 tick，100 步/年）`repro_q10` 取 6–24（而非 40–56）→ 满饱腹年增长 ≈ 0.8–2.5×；捕食者 8–16（≈1.2–1.8×/年）。过大 → 捕食者一年 4–9× 暴发→猎物崩溃→捕食者饿死（实测 2 年内全灭）。
4. **捕食者攻击系数带**：`attack_q10 ≈ 30–42`（每捕食者对 1 个偏好等价猎物的遭遇率 ≈0.03–0.04/步）；200–340 → 捕食者在猎物近灭前仍 sat≈1 → 猎物灭绝→捕食者灭绝漩涡；18–56 且高需求 → sat 7–30% → 捕食者长期饥饿。捕食者初始播种应为 K 的 ~3–10% 且只在 `suit ≥ 384` 的核心区（1 只/区、每 3 区取 1 区），否则开局 6 个小捕食者 guild 各 1 只/区就把小猎物吃崩。
5. **分解者共享池**：按物种顺序扣碎屑池会让首个物种独占（细菌 4558 vs 真菌 3）；改为共享池 + Holling II 后 4 种共存。
6. **小种群迁移碎片**：<1 只的迁移流会被灭绝阈值抹掉 → 迁移以整只（≥256 Q8）为单位、<2 只不外迁；再定居给 1 只繁殖体。
7. **整数累加溢出**：`Σ temp×10`（256 格 × ±600 = ±153,600）放 i16 会溢出 → 区域汇总用 i32/u32 累加（04 §7.2 的 `Σ habitat_score×per_cell` 同理用 u64）。
8. **振荡特征**：在 Holling II + 空间异质 256 区平均下，系统以平衡态为主（总/食草相对幅度 0.05–0.09；自相关周期 24–39 年；捕食者幅度 0.08–0.14）；捕食压力 0.5× 时捕食者幅度升至 0.54。**未观察到经典 Lotka-Volterra 大幅周期**——若 04/10 章需要可观赏的种群周期，需要更弱的空间平均（更少区域/更大区域）或更强的非线性（如捕食者 Allee/领域效应），见 `[待验证]`。
9. **预算**：13 章 `STG-7`（1024² 常规 0.20 / 峰值 0.30 ms，含 27 个 cycle 系统）无生态子项；原型外推 1024²/32 物种 full_pft ≈ 2.0–2.4 ms/tick（ECOLOGY ≈0.24 + VEGETATION ≈0.48 + 月度慢层摊 ≈0.48 + 迁移/其他），1024²/64 ≈ 2.5–3.0 ms/tick，远超 STG-7 峰值，也占满 4 ms 单步。必须：生态只跑活跃/半活跃块（LOD/`INTEGRATE`），月度慢层按 tick 切片或后台 Job（04 §8.5 已允许 5–20 ms 后台步），或给生态单列预算（建议 1024²/32 物种：ECOLOGY ≤0.35、VEGETATION+GRAZE ≤0.25、CLIMATE/NPP 切片 ≤0.30、合计 ≤0.9–1.0 ms/tick）。NPP 单次 512² 0.60 ms → 1024²（粗格 256²）≈2.4 ms，略超 R-WG `bench-climate-grid ≤2 ms`，建议放宽到 2.5–3 ms 或切片。

## `[待验证]`

- 生产 `ECO_BLOCK` 64×64 区域粒度与 5 只灭绝阈值下的同参数稳定性；区域面积放大 16× 后承载量/密度/迁移率/再定居率的换算。
- 真实 20 章 300–500 物种目录与逐个体 05 章行为（`Fauna` SoA）混合 LOD（L0 统计 / L1 代理 / L2 个体）下的守恒与成本；本原型只有区域统计群体。
- 04 §5.4 完整 NPP（8 类觅食产出 + 海洋 `w_mar`/`fungi` + `pft_mix` 4 型含 conifer/broadleaf 拆分）的单次耗时与稳定性；2048² `C=256` 粗格。
- Auto-Evo-lite 的 Thrive 式生态位树/7 压力/能量分配、递归 ≤3 代、`ExternalEffect` 队列、`EVO` 400 tick 周期下的 100 代金样；新种与 05 章行为/20 章 `CreatureDef` 的落盘与 `data_hash`。
- 可观赏的 LV 周期：更少/更大区域、捕食者领域性、猎物避难所、季节振幅/灾害扰动下的种群幅度与周期分布（本原型 256 区平均后过平）。
- 与 04 §11.4 `INTEGRATE` 远区积分（默认关）的严格等价与成本；LOD 切换下 `Σ count_q10` 守恒。
- 空闲机复测（本轮同机有后台负载，p95/p99/max 抖动大；以 `results/summary.txt` 3 次中位为准）。
