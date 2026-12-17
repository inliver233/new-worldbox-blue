# I6 世界生成管线（`wb_world::gen`）实现审校报告

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-worldgen`，分支 `feat/i6-worldgen`，commit `eda7992`（`impl(I6): wb_world::gen 17-step deterministic worldgen pipeline, invariants, gold hashes + benches`，父 `d795002`）；`git show --stat eda7992`：23 文件 / +8764 −0（`crates/wb_world/src/gen/*` 14 文件、`crates/wb_world/results/*` 6 文件、`crates/wb_world/{Cargo.toml,+6}`、`crates/wb_world/src/lib.rs +9`、`docs/I6_WORLDGEN_REPORT.md +235`）。
> 权威依据：`sythesis/blueprint/CONTRACTS-R0.md`（§1.2/§1.3、C-01/INV-03/04、C-02/HASH-01、C-04/BUD-GEN/MEM-07）、草案 `03-世界生成与地形.md`（§1–§5）、`04-气候与生态.md`（§2.1–§2.6）、`PERF_BUDGET.md`（§3.1/§7）、`prototype/worldgen-bench/` 与 `synthesis/blueprint/prototype-results-worldgen.md`、主进程任务书。
> 审校方式：只读审查全部源码/测试/报告；在 worktree 内独立运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（`CARGO_TARGET_DIR=E:\rust\target-review-wg`）；release 构建 `wb_world_gen_bench` 复跑 `--run`（基线 profile 与 `overflow-checks=true` 两种）并做 `cargo test --release -p wb_world --lib gen::`（`overflow-checks=true`）；在 `game` 仓库只读检查 `main`（`b210788`）差异、`git merge-tree` 冲突面与 `wb_core` v0.3 API。未修改 game 仓库任何文件、未做 git 写操作；复核后 worktree `git status --short` 为空。
> 环境：`rustc/cargo 1.100.1`（Win11 x86_64），未写 C 盘。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），建议合并；无 P0。** 17 步管线、26 条群系规则（priority 升序、兜底置首、后者覆盖）、`flow_dir` 编码、校验/修复、`content_hash` 草案与写热层入口均已落地，结构清晰、范围克制（仅 `crates/wb_world/**` 与报告）、零新增外部依赖、`#![forbid(unsafe_code)]`；门禁全绿（fmt/clippy/test），36 条新测试具实质断言；确定性经本审校以**全新独立构建/进程**复算三档金值与 17 步哈希**逐字节一致**，10 种子 0 违规 0 修复；基准数字可复现且**如实标注 31 B/格 超 20 B/格 预算、三档均未达 BUD-GEN**，未称达标。与 `main` 无任何文本冲突（`d795002` 是 `main` 的祖先，`main` 未改 `crates/wb_world`）。

**1 条 P1（非代码缺陷，合并条件）**：分支基准是在**旧 profile（无 `overflow-checks`）**下测得，`main` 的 `Cargo.toml` 已为 `wb_world` 开启 `[profile.release.package.wb_world] overflow-checks = true` 且 D-10 明确要求“基准数字须在启用 overflow-checks 后复测”。本审校以 `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true` 复测：哈希不变，耗时约 **161.1 / 665.4 / 3002.0 ms**（单次；较报告中位 +10–25%）。合入 `main` 后须重跑 `--run 1..3/--check/--hash` 并更新报告与 `results/*.txt`（届时 2.2–2.5× 预算）。

P2×12（见 §6）：粗格气候构建偏离 03 §5.2 且未披露；报告 §9-7 对“抖动作用范围”的表述与代码不符；过渡借用无阈值边缘条件（已披露）；湖溢流点位在跨洼地对角出流时漏标；平底微坡未实现且未列；报告内存构成笔误 + 逻辑峰值口径；自定义 tuning 下 `rain_max` 无上界可致溢出；`GenStats` 少 `content_hash` 字段等。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 17 步与 03/04 一致性 | 7.8 | 步骤表/规则表/编码/写入与章节主体一致；偏差多数在 §9 披露；发现 1 处未披露的粗格口径偏差、1 处报告表述不实、若干小项。 |
| 2. 确定性（L1） | 9.5 | 独立重建/跨进程金值与 17 步哈希逐字节一致；双实例全等；无 HashMap/墙钟/白名单外浮点；StageSeeds 公式与 main `wb_core::rng::derive_seed` 逐字一致。 |
| 3. 基准与预算/原型对照 | 8.5 | 数字可复现（差异在噪声内）；超预算与 31 B/格 如实标注；原型对照与提交文件一致；但报告未注明 profile，main 启用 overflow-checks 后须复测（P1-1）。 |
| 4. 测试/安全/依赖/报告诚实性 | 8.8 | 36 测试扎实（含 10 种子、1024² 逐格、校验器构造、哈希敏感性、流网全图追踪）；零依赖、无 unsafe、默认参数无 panic；报告诚实但有两处口径/表述需更正。 |
| 5. 可合并性 | 9.0 | 文本冲突 0；合并面仅 `wb_world/Cargo.toml` 与 `lib.rs`（`main` 未动）；语义交互为 profile 与 wb_core v0.3（rng 可直接切，hash 仍无 blake3 实现）。 |
| **总评** | **8.7 / 10** | 可合并；P1-1 作为合并门禁动作，P2 建议合并后收尾补丁或登记跟踪。 |

---

## 1. 检查项 1：`crates/wb_world/src/gen/**` 17 步与 03/04 章一致性 — **PARTIAL**

### 1.1 17 步对照（步骤号 0–16 与 03 §3.1 表逐行对应）

`STEP_COUNT=17`、`STEP_NAMES[0..17]`（`mod.rs:91-111`）与 03 §3.1（`03-世界生成与地形.md:300-319`）顺序、职责一一对应；`Pipeline` 状态机强制按序（`mod.rs:765-797`，乱序/越界/未完成/步骤 4 开启均有错误变体，`mod.rs:116-149`）。

| # | 实现（函数/行） | 核对结果 |
|---:|---|---|
| 0 | `Pipeline::new`（`mod.rs:664-742`）→ `step0_validate`（`steps_terrain.rs:162-164`） | 参数校验 + `WorldMap::new` + `StageSeeds::derive` + `data_hash` + 步骤哈希 0；`GenParams::validate`（`mod.rs:277-297`）覆盖尺寸/海平面/陆地占比/风向/风带/重试/调参。`run_step(0)` 公开不可重入（`StepOutOfOrder`），报告“可重入复验”表述略过（P2-8）。 |
| 1 | `step1_mask`（`steps_terrain.rs:167-318`） | `L=size/8`，域扭曲（0.049/0.018 × 6/14，warp 1.4 Watershed）、穹丘/造山带/环礁（含 Atoll 通道与 prototype 标定值，已披露 §9-3/4）、三层 fBm + 脊线、边缘压低 `*3200−22`（已披露）、分位阈值 + 峰值缩放、外缘 `min(−16)`，`reject_attempt>0` 混入 `REJECT_SALT` 扰动盐（`steps_terrain.rs:173-182`）。穹丘加 `v>0` 守卫（03 字面为无条件 `e.max`）——更合理但属字面偏差（P2-10）。 |
| 2 | `step2_detail`（`steps_terrain.rs:321-433`） | 抖动 0.30/0.37 + 双线性 + 坡度项 + 5 阶细节（`[0.5,2.0]`×`[3,2]`）、夹取 `[−2550,3000]`、全分辨率直方图陆地占比校正 + 峰值缩放、外缘 `min(−16)`；释放 `elev_lo`。与 03 §4.2 一致。 |
| 3 | `step3_erosion`（`steps_terrain.rs:436-493`） | 8 轮、休止角 26 dm、4 种扫描序轮换、仅陆地间转移（`d>talus && rock[j]>0`，`mv=(d−talus)/2`）；与 03 §4.3 一致。 |
| 4 | `step4_hydro_erosion`（`steps_terrain.rs:497-502`） | 默认关；开启返回 `HydroErosionUnsupported`（不静默忽略，`t17` 验证）；已披露 §9-5。 |
| 5 | `step5_flood`（`steps_terrain.rs:505-557`；`hydro.rs:72-129`） | Priority-Flood：`(spill, cell)` 全序堆键、外缘播种去重、首访固定、`order` 出队序。**偏差**：`out` 不用洪泛父格，改为填洼面 `spill` 上的 D8 最陡下降 `(spill, rank)` 全序（`steps_terrain.rs:519-556`）；系 prototype 发现 G1，报告 §9-6 已披露，建议回写 03 §4.4/§4.6 勘误。 |
| 6 | `step6_flux`（`steps_terrain.rs:560-594`） | 基础降水 `6 + 8×(0.5+0.5·fbm(0.05,4oct))` 量化为 1..14、逆 `order` 累加、海格 `o==c` 跳过；与 03 §4.5 一致。 |
| 7 | `step7_rivers`（`steps_terrain.rs:597-765`） | `T=clamp(land/300,64,4096)`；海格 `water=clamp(−z,1,255)`（prototype G3，03 字面 `(-z).min(255)` 可致 `water=0` 变“陆地”，改进未列入 §9，P2-10）；pond `sp−z≥5`；四档 `(3,1)/(8,2)/(15,3)/(18,4)`；`flow_dir=(dir<<5)|min(31,ilog2(flux))`、`level=0→0x00`；瀑布 `sp−spill[out]≥20`；宽≥2 展宽带 `key(c)<key(nb)` 单调条件（prototype G2，防环）；湖/塘连通块 `≥max(8,n/700)`、`tag` bit0/1/2/6..7。**发现**：① 湖溢流点判定 `!seen[out[p]]`（`:758`）在 `out[p]` 落到“先前已访问的另一洼地连通块”时会漏标 bit2（应为“out 是否属于当前 patch”），P2-4；② 03 §4.6 末“平底微坡打散（`SALT_FLAT`，elev −1..2 dm）”未实现且报告 §9 未列，P2-5。 |
| 8 | `step8_coast`（`steps_terrain.rs:768-833`） | 沙滩候选（`rock≤8` ∧ 四邻 `spill≤0` 海格）、礁候选（`spill≤0 ∧ water≤12` ∧ 四邻陆）、`dist_coast` 多源 BFS（源 `spill≤0`）。与 03 §4.7 一致；把 `dist_coast` 从 03 §4.9 步骤 10 前移至步骤 8（prototype G5 循环依赖修正，报告 §2 表已体现）。 |
| 9 | `step9_climate`（`steps_climate.rs:14-54`） | `ClimateGrid::new`（`C=clamp(size/4,128,256)`，小图退化 `c=min(c,size)`）+ `build_temp_sea`；海格取粗格海温双线性采样；陆格 `base_temp`（北 −12→南 34、lapse 0.35 °C/m、近海 8 格 0.5 混合、±2 °C 噪声、夹取 ±60）。公式与 03 §4.8/04 §2.1 一致。粗格三处简化见 1.3。 |
| 10 | `step10_moist`（`steps_climate.rs:57-125`） | `dist_river` BFS（源宽≥1 河格）、`sweep_line` 唯一模型（`climate.rs:156-197`，与 04 §2.3 逐行一致）+ 四风向 `sweep_shadow` + 3 线 `(1,2,1)/4` 平滑 + `clamp(110+90·n_m+60·coast+50·river−shadow,0,255)`；与 03 §4.9 一致。**偏差未披露**：粗格 `precip/humidity` 用全格（含海）均值而非“陆地格均值”；`temp_sea` 用粗格行中心纬度剖面而非窗口海格均值；`wind_speed` 恒 128 而非推算（P2-1）。 |
| 11 | `step11_biome`（`steps_climate.rs:128-234`；`biomes.rs`） | 26 条 `BIOME_RULES`（priority 0,10,…,250；`priority=0` 唯一 `Always` 兜底置首 `rocky_wasteland`；16 陆 + 10 水/冰/湿；`id=BIOME_KEYS[biome]`；禁 `estuary`；`biome=priority/10`），`classify_biome` 无 early break 后者覆盖（`biomes.rs:547-555`），静态校验 `validate_biome_rules`（`biomes.rs:565-627`）与 03 §4.10/04 §2.6 一致；`t08/t09` 验证覆盖语义与坏表拒绝。特征缓存 `relief8/adj_land8/adj_fresh8`、`BRACKISH` 用 `near_sea_2` 现算（与步骤 14 落位等价）、全图最高陆格 `elev≥1000` 置首为 `volcano`。**偏差**：温湿抖动（±3 °C/±30，波长 3）在**判定前**作用于**全部规则**（`:207-229`），而 03 §4.11 的抖动只在步骤 12 用于阈值边缘判定；报告 §9-7 仅写“reef 规则使用抖动后温度”，与代码不符（P2-2）。`ice` 生成期不可达（`state.ice=0`）与 04 §3.3 一致并已披露。 |
| 12 | `step12_transition`（`steps_climate.rs:238-292`） | 快照 `old`、按 `roll_permille(TRANSITION, i, 73) < 300` 借用 8 邻最常见且不同的陆地生境（平局最小 id）。**偏差**：未做“阈值边缘 ±10%”条件（`near_threshold`），导致所有存在异邻陆格的陆格都有 30% 概率被替换，而非仅阈值边缘格；已在 §9-8/§10 披露，建议主进程登记跟踪（P2-3）。 |
| 13 | `step13_resource`（`steps_final.rs:440-636`） | 土壤冷缓存 1 B/格（不入热层/哈希）、林木 `4+hash%5` 按 `TREE_DENSITY_PERMILLE`（与 prototype 逐值一致）、矿 `ridge>0.80 ∧ elev≥300`（`1−|fbm(x/24,y/24,3oct)|`）→ 高 4 位码 + 丰度 1..15 + 矿脉侧表（键 `(y/16)*(w/16)+(x/16)`，粗块号修正已披露 §9-9；`OreKind` 11 种；`BTreeMap`）、渔场（浅海/礁/河口 `(temp≥18)·2+(4≤water≤20)·2+(river_class≥Trunk)·2` 上限 6；深海丰度 1）、草被 `moist*3/5 + VEG_BONUS`（陆格）；`init_eco_minimal` 经 `EcoLayer::set_*`、v1 恒 0 块。与 03 §4.12 一致；`ore_band` 参数未使用（nit）；`init_eco_minimal` 空转 O(n) 循环（nit）。 |
| 14 | `step14_fresh`（`steps_final.rs:639-672`） | 内陆水（`water>0 ∧ spill>0`）：河格（宽≥1）且 `near_sea_2` → `BRACKISH`，否则 `FRESH`；`tag bit2` → `LAKE_OUTLET`；海格 flags=0。与 03 §4.13 一致；`LAKE_OUTLET` 仅出现在 `water>0∧spill>0`，满足 `INV-04`。 |
| 15 | `step15_finalize`（`steps_final.rs:676-901`） | (a) 预热 2 轮 4 邻 veg 松弛（`enable_prewarm` 可关；`t27` 验证只经 `veg` 影响哈希）→ (b) `check_source` 10 项 + 确定性 `repair_cols` + 复验（`validate.rs:272-542`）→ (c) `content_hash`/`world_hash_draft` 草案（`steps_final.rs:274-299`，12 列行主序平面 + 头部字段）→ (d) 逐格 `WorldMap::write_cell`（唯一入口，校验 + bump revision + dirty/active；`t24` 验证）→ (e) `GenStats`。与 03 §4.14 一致；顺序变化（预热/修复并入 15、哈希示例列序遍历 vs 行主序平面、无 `WorldMap.revision`/侧表在 `GenOutput`）已在 §9-10/§9-14 披露。 |
| 16 | `step16_sites`（`steps_final.rs:904-1048`） | `enable_sites=false` 置空且不影响 `content_hash`（`t27` 验证只变 `step_hashes[16]`）；64×64 区域 + 音节表占位名；Top-16 站点启发式评分（陆格、按 `(score desc, cell asc)` 排序）；不写 `ROAD`/`owner`/地形。与 03 §4.15 一致（占位命名/评分启发式已披露 §9-11）。 |

### 1.2 不变量与校验/修复（03 §2.1、C-01/INV-03/04）

- 10 项检查与 §4 表逐项对应（`validate.rs:27-38,272-380`）：`biome_range`、`flow_dir_encoding`（`level==0→fd==0`）、`flags_fresh_brackish_exclusive`、`flags_water_required`（`water==0` 禁 FRESH/BRACKISH/LAKE_OUTLET + 预留位恒 0）、`state_reserved_codes`（fire/ice 不得为 3）、`water_biome_consistency`（16–24 水/冰需 `water>0`，0–15、25 陆需 `water==0`）、`deep_sea_depth`（`deep_sea ⇒ water≥40`）、`fresh_biome_flag`（19–23 需 FRESH/BRACKISH）、`owner_zero_at_gen`、`no_orphan_water`（O(n) 记忆化 0/1/2/3 状态追踪到海格或 `LAKE_OUTLET`，环/出界/跌入陆地判坏，`validate.rs:204-269`）。
- `repair_cols`（`validate.rs:407-507`）确定性修正 + 孤立水改陆地 + 幂等（`t36` 构造 4×4 坏列逐项断言并验证修复归零/二次 0 修复）。
- `WorldMap::validate_all()` 在 `bench.rs:144,247` 与 `t22/t24/t28` 等测试中对每图调用；`generate()` 库路径本身不直接调 `validate_all`，但经 `check_and_repair_cols` + `write_cell` 逐格校验（可接受；若要求库内断言可加 debug_assert，P2-8）。
- `rehydro`：03 §7.5 的编辑期局部重算/`HydroJob` 未实现——属编辑接口任务，报告 §9-13/§10 已列 open，不属 17 步范围。判定为 **OPEN（已披露）**。

### 1.3 粗格气候构建 vs 03 §5.2（P2-1 详情）

- 03 §5.2（`03-世界生成与地形.md:861`）明确：`precip[b]/humidity[b] = 窗口内陆地格 moist 均值（累加后除以陆地格数）`；`temp_sea[b] = 窗口内海格纬向海面温度年均`；`wind_speed[b]` 由 precip 与距离场近似；`npp[b]` 由 `npp_lut` 查表。
- 实现（`climate.rs:51,97-111,296-330`）：`precip/humidity` 累加窗口内**全部格**（含海格 moist）除以总格数；`temp_sea` 用纬度剖面按粗格行中心取值（不区分窗口是否含海）；`wind_speed` 恒 128；`npp` 线性近似 `(p×(t+40).clamp(0,80))/2`。`npp_lut` 已在报告 §10 open 披露，但前三项**未在 §9 任何条目列出**。
- 影响：粗格为冷层派生、不入档/不入哈希、不影响不变量与 1024² 已生成热层列；但 04 章 `ClimateGrid` 与 T-WG-14 容差测试将消费它；且 03 对“陆地格均值”有明确反例警示。修法：按 §5.2 改为仅累计陆地格（`water==0`）并对 `cnt==0` 回退全格；`temp_sea` 改窗口海格均值 + 无海格回退；`wind_speed` 用 `precip` 近似或 `validate` 注明；同步在报告 §9 登记（或与 prototype README 一并回写 03 勘误）。

---

## 2. 检查项 2：确定性 — **PASS**

- **固定种子 135/136/3271 + 10 种子 0 违规**：`crates/wb_world/results/gen_check.txt` 与 `t22`/bench `--check` 一致：10 种子（0/7/42/111/135/136/3271/4096/8191/12345，覆盖 512/1024/2048 与 4 风格）`viol_before=0 repairs=0 viol_after=0`、`WorldMap::validate_all()` 通过；本审校 `cargo test --workspace` 全过（含 `t22`），release+`overflow-checks=true` 下 `cargo test --release -p wb_world --lib gen::` 36/36 通过（5.86 s）。
- **双实例 / 跨进程**：`t20` 断言双实例 17 步哈希、`content_hash`、`world_hash_draft`、`header`、`stats`、`shadow/soil/climate/regions/sites/ore_veins` 与逐格全等；`gen_hash_p1.txt` 与 `gen_hash_p2.txt` 经 `cmp` 逐字节相同；**本审校以全新 `CARGO_TARGET_DIR` 独立构建并在独立进程复跑三档**，`content_hash`、`world_draft` 与 17 步哈希与提交金值**逐字节一致**（512²/135 `e0fe1497…837d`、1024²/3271 `f9cc4530…1f58`、2048²/8191 `24b1525e…7951`）；`overflow-checks=true` 构建输出哈希同样一致。
- **`GEN_VERSION` / `StageSeeds`**：`GEN_VERSION=1`（`rng.rs:22`），入 `WorldHeader`/`content_hash`/`data_hash`/步骤哈希；`GEN_STAGE_SALT=0x5742_4745_4E31`；`StageSeeds[0..32] = derive_seed(seed, WORLDGEN=0x0001, i, 0, GEN_STAGE_SALT)`（`rng.rs:185-213`），槽 0–15 命名与 03 §3.2 一致，16–31 预留；`t02` 逐槽复算 + 32 槽互异。**已核对 `main` 的 `wb_core::rng::derive_seed`（`rng.rs:275-296`）公式与常数逐字相同**，切 `wb_core` 后输出不变的声明成立。
- **无墙钟/全局随机/HashMap**：库路径无 `Instant/SystemTime`（仅 `gen/bench.rs:14` 作为独立 bin 目标，`test=false`）；`HashMap/HashSet` 0 处；矿脉表 `BTreeMap`；所有遍历行主序或 `order` 序；`sort_by` 稳定排序。`f64` 只用 `+ − × ÷ floor round sqrt abs clamp min max`，无 `sin/cos/tan/exp/ln/log/pow`（静态扫描为空）；`f32` 0 处。
- **残余**：L2 跨平台/跨编译器逐位一致未验证（报告 §6/§10 已列 open）；`Hasher256` 为草案哈希非 blake3（§9-14 披露）；线程并行未实现（故线程数无关天然满足，§9-1 披露）。

---

## 3. 检查项 3：基准、预算与原型对照 — **PASS（附 P1-1 合并后复测条件）**

### 3.1 本审校复测（Win11 x86_64 / rustc 1.100.1 / `opt-level=3, lto=thin, codegen-units=1`）

| 构建 profile | 512²/Continent/135 | 1024²/Watershed/3271 | 2048²/Continent/8191 | 哈希 |
|---|---:|---:|---:|---|
| 提交 `gen_run1..3` 中位（报告 §8.1） | 146.4 ms | 601.5 ms | 2406.2 ms | 同提交金值 |
| 本审校单次（基线 profile，无 overflow-checks） | 143.9 ms | 589.6 ms | 2373.0 ms | 与金值逐字节一致 |
| 本审校单次（`CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true`，对应 main 的 wb_world profile） | 161.1 ms | 665.4 ms | 3002.0 ms | 与金值逐字节一致 |

- 基线 profile 复测与提交中位差 −1.7%/−2.0%/−1.4%，在并发负载噪声内 → **数字可复现**；提交 `gen_run1..3.txt` 的 TOTAL（146.443/159.985/145.734；638.040/601.540/580.587；2978.982/2406.179/2332.870）与报告表逐值吻合。
- 与预算：`C-04/BUD-GEN` 串行 ≤60/≤300/≤1200 ms → **2.44× / 2.01× / 2.01×**（8T 目标 5.86×/6.02×/5.35×），与任务书“2.0–2.4×”一致；报告 §8.1 明写“三档均**未达** BUD-GEN 串行目标……更未达 8T 目标”，**未称达标**。
- 与原型对照：`prototype-results-worldgen.md` 1T 128.8/526.6/2160.4 ms → 实现 1.14×/1.14×/1.11×，与报告一致；各步热点排序一致（detail 19.7% > biome 14.7% > moist 11.9% > flood 10.6% > flux 10.1%）。
- 内存：热层 16 B/格（4/16/64 MiB）；`temp_peak` 实测 31.0 B/格（7.75/31.00/124.00 MiB），报告 §8.1/§10 明确写“**高于** `C-04/MEM-07` 的 20 B/格（+11 B/格）”，并把“降至 ≤20 B/格”列为 open；**未称达标**。合计峰值 11.75/47/188 MiB 与 4+7.75、16+31、64+124 算术一致。
- **P1-1（合并条件）**：上述数字均在**基线 profile（`overflow-checks` 关闭）**下测得，报告与 `results/` 未注明 profile。`main` 的 `Cargo.toml`（提交 `1b555aa`，TOOLCHAIN_DECISIONS）已加 `[profile.release.package.wb_world] overflow-checks = true` 并注明“D-10：基准数字须在启用 overflow-checks 后复测”。本审校实测启用后约 +10–25%（161.1/665.4/3002.0 ms 单次；各步如 biome 87→120 ms、sites 13.6→22.1 ms），哈希不变。合入 main 后必须重跑 `--run 1..3`、`--check`、`--hash`，以新数字更新 `docs/I6_WORLDGEN_REPORT.md` §8 与 `crates/wb_world/results/*`，并在报告写明 profile（届时串行约 2.2–2.5× 预算）。
- 口径备注（P2-6）：31 B/格 为 `transient_bytes()` 的**逻辑核算**（`mod.rs:881-902`；11 B/格工作列 + rock 2 + spill 2 + out/order/flux/rank 16），不含 `BinaryHeap`/BFS 队列/Vec 容量余量（`hydro.rs:78,136` 预留 `n/4` 可增长至 O(n)），也不含热层本身；报告 §2 已称“逻辑临时内存峰值”，但 §8.1 表未注明“不含堆/队列实现开销”，而仅说“合计峰值（热层+临时）”。建议补一句口径说明；另报告 `:161` 写“12 B/格工作热层列”应为 **11 B/格**（9 个 `u8` 列 + `elev` 2 B）。

---

## 4. 检查项 4：测试质量、安全、依赖、无 panic、报告诚实性 — **PASS（附 P2）**

### 4.1 36 条新测试（`gen/tests.rs`：t01..t36，1836 行）

- 实测 `cargo test --workspace`：`wb_world` 87 lib（既有 51 + 新增 36）、property 5、terrain_contract 10、doctest 2；`wb_core` 87 + doctest 4；其余 crate 0；0 failed。与报告 §7 一致。
- 覆盖质量（抽样核读）：原语向量与范围（t01–t06，含 SplitMix64 官方向量、Hasher256 敏感性/列切片尾部）；规则表静态校验与后者覆盖（t07–t09，含坏表拒绝、自定义表经 `GenParams::validate` 透传）；编码/水文/气候基元（t10–t16：`level=0→0x00`、Priority-Flood 碗状填洼、BFS/`near_sea_2`、lapse +100 m→−35 °C、sweep 收敛、四风向、粗格尺寸/9 B/粗格）；错误路径（t17 覆盖全部 `GenError` 变体）；陆地占比四风格 ±30‰（t18）；逐步驱动与 `run_next`/`run_all`/`generate` 逐格等价（t19）；双实例全等 + 17 步哈希两两不同（t20）；异种子/风格差异（t21）；**10 种子 0 违规 0 修复 + `validate_all`（t22）**；**1024² 逐格显式不变量（t23）**；**唯一写入口记账 + `content_hash_world` 复算 + Eco 0 块（t24）**；哈希任一头部字段/列变化敏感（t25）；内存/统计恒等式（t26）；可选步骤与哈希范围（t27）；小尺寸 64/128/256（t28）；参数极值 30/900‰、4 风向、attempt 1..=3、自定义调参（t29）；温度梯度（t30）；群系覆盖与可达性（t31）；区域/站点排序确定性（t32）；**全图每格淡水沿 `flow_dir` 追踪到海/溢流点（t33）**；矿脉侧表与热层自洽（t34）；哈希格式/步骤名（t35）；**校验器构造坏列 → 修复归零 → 幂等（t36）**。
- 小项（P2-9）：`t31` 仅断言 `kinds>=18` 与若干必需生境，报告 §7 标题写“生境覆盖（1024² 25 种）”（实际统计 25 种但测试未钉死）；无随机属性测试（`wb_world/tests/property.rs` 为 I1 范围，本任务 36 条为固定向量；R0 对生成期无属性测试硬要求，可接受）；`t17` 未测“尺寸 0 / 2049 / 非 32 倍数边界”的穷举但已覆盖 1000/32/4 等代表值。

### 4.2 安全、依赖、panic 路径

- `#![forbid(unsafe_code)]`：`lib.rs:66`、`gen/mod.rs:54`、`gen/bench.rs:12`；全模块 `grep unsafe` 仅命中属性；workspace lints 同设 `forbid`。
- 零外部依赖：`crates/wb_world/Cargo.toml` 仅 `wb_core` path 依赖（`cargo tree -p wb_world` 仅两行）；提交未改 `Cargo.lock`/根 `Cargo.toml`；`cargo clippy --workspace --all-targets --locked` 兼容。
- 非测试/非 bench 库代码无 `unwrap()/expect()/panic!/unreachable!/todo!`（静态扫描仅命中模块文档示例）；无 `#[allow]` 抑制（仅 `climate.rs:125` `#[allow(clippy::too_many_arguments)]` 合理）。
- 索引/溢出抽查：`noise` 中 `f64 as i32` 为饱和转换；`bilinear_i16` 在 `l≥4`；step1 `sorted` 索引经 `clamp(1, len-1)`；step2 直方图值域夹取；step6 `flux` 默认上界 14·n ≤ 5.9e7 fits `u32`；step7 `spill−rock ≤ 5550` fits `i16`、`elev` 范围受步骤 2 夹取、`27·gen_t ≤ 110592`；`leading_zeros` 路径因 `rain_min≥1` 保证 `flux≥1`；step11/13 数组下标由规则表校验保证 `<26`；step16 `HABITABILITY[biome]` 依赖校验后 biome 合法。**残余（P2-7）**：`GenTuning::validate`（`params.rs:534-536`）只查 `rain_min≥1 ∧ rain_min≤rain_max`，未给 `rain_max`/`rain_base`/`rain_amp` 合理上界；自定义 `rain_max=u32::MAX` 时 `flux[o] += flux[c]`（`steps_terrain.rs:589`）在 debug 及合并后 main 的 `overflow-checks=true` release 均可溢出 panic（默认调参与全部现有测试不触发）。建议 `validate` 限 `rain_max ≤ 255`（或 `≤ 1024`）并/或累加用 `saturating_add`。

### 4.3 报告诚实性（`docs/I6_WORLDGEN_REPORT.md`）

- **诚实/准确处**：交付范围、依赖、门禁与测试数、金值、统计数字、基准中位与三层对照、超预算与 31 B/格 超 20 B/格 均如实标注且复测吻合；§9 列 18 条差异/简化、§10 列 9 项 open（含 wb_core 切换、并行、侵蚀、rehydro、矿脉侧表、验收重试、npp_lut、L2、wind_belt_mode），与代码事实基本一致。
- **需更正/补充（P2）**：① §9-7“步骤 11 判定：与 03 表一致；reef 规则使用抖动后温度”——代码是**全部规则**用抖动后的 `temp` 与 `moist`（`steps_climate.rs:207-229`），仅 §2 表与 §9-8 侧面提及“抖动在步骤 11”；建议改为明确列出并登记为对 03 §4.11 的偏差（P2-2）。② 粗格构建三处简化未列（P2-1）。③ §8 未注明 benchmark profile，且 main 后须按 D-10 复测（P1-1）。④ 内存构成“12 B/格”应为 11 B/格，且 31 B/格 为逻辑口径（P2-6）。⑤ 步骤 7 平底微坡、海格 `water` clamp、展宽 key 单调条件、步骤 1 穹丘 `v>0` 守卫等原型/实现偏差未逐一列（P2-5/P2-10）。⑥ 提交信息 `impl(I6): …` 非 Conventional Commits（DEV_STANDARDS §9；正文缺“为什么/怎么做/证据”）（P2-12）。

---

## 5. 检查项 5：可合并性 — **PASS（文本冲突 0）**

只读检查（`game` 仓库，未写 git）：

- 基线关系：`git merge-base main feat/i6-worldgen = d795002`，且 `d795002` 是 `main` 的祖先（`a07f3d9 merge(I1)` 带入）；`git diff d795002 main -- crates/wb_world` **为空**（`main` 未改 `wb_world` 任何文件）。
- 分支改动面：`git diff --name-status d795002 eda7992` = `M crates/wb_world/Cargo.toml`、`M crates/wb_world/src/lib.rs`、`A crates/wb_world/src/gen/*`（14）、`A crates/wb_world/results/*`（6）、`A docs/I6_WORLDGEN_REPORT.md`。`Cargo.lock` 未改。
- `git merge-tree --write-tree --name-only main feat/i6-worldgen` 成功输出单棵树 `f94a2527…`，**无冲突标记**。
- `main` 相对基线改动的文件（`git diff --name-status d795002 main`）：`Cargo.lock`、`Cargo.toml`、`crates/wb_core/src/lib.rs`、`rust-toolchain.toml` —— 与分支改动**路径零重叠**。按问题单列：

| 潜在冲突/交互点 | 结论 | 说明与建议 |
|---|---|---|
| `Cargo.lock` | 无冲突 | 分支零新依赖；合并后保持 main 的 lock。 |
| 根 `Cargo.toml` | 无文本冲突；**语义交互（P1-1）** | main 新增 `[profile.release.package.wb_world] overflow-checks = true`（D-10）。合并后 release 基准数字会变慢（实测约 +10–25%），须按 §3 重测并更新报告/`results/`。 |
| `rust-toolchain.toml` | 无冲突 | main 钉 `1.100.1`，与本分支所用编译器一致。 |
| `crates/wb_core`（v0.3） | 无冲突；**可选切换** | main 已有 `rng::{WorldSeed, SplitMix64, derive_seed, stream}`、`sys::SystemId::WORLDGEN`；其 `derive_seed` 公式/常数与 `gen/rng.rs:185-190` 逐字一致 → 合并后可立即把 `gen::rng` 切到 `wb_core::rng`（金值应不变，需重跑 `t02/t20/--hash` 验证）。注意 `gen::rng::Rng` 与 `wb_core::Rng=RngStream` 语义不同，改名避免混淆。 |
| `crates/wb_world/src/lib.rs` | 无冲突 | main 的 `lib.rs` 与基线相同；本分支仅追加 `pub mod r#gen;`、`pub mod worldgen` 别名与 6 个根级再导出（`lib.rs:76-97`）。`cargo fmt/clippy` 通过。 |
| `crates/wb_world` 其他模块（`terrain/chunk/grid/eco/elem/error`） | 无冲突 | main 与基线一致，分支未改动；`gen` 仅调用既有 `WorldMap::write_cell/eco_mut/memory_bytes/validate_all` 与 `EcoLayer::set_*`/`terrain::river_class`。 |
| `wb_core::hash` 的 blake3 切换 | 非本次阻塞 | main 的 `wb_core::hash` 只有 FNV/wyhash/`StateHasher` 与 `Digest32` 占位 trait，**尚无 blake3 实现**且 workspace 仍零第三方依赖 → 报告 open“切 `wb_core::hash`（blake3）”实际须先按依赖授予表引入 `blake3`（属 I3/I4 任务），不是合并后立即可完成的开关；建议在报告 open 处注明该前置条件。 |
| `docs/` 与 CI | 无冲突 | 仅新增 `docs/I6_WORLDGEN_REPORT.md`；main CI 为 `fmt --check` / `clippy --locked -D warnings` / `test --locked`，本分支均满足（本审校实测 fmt=0、clippy=0、test=0）。`wb_world_gen_bench` 设 `test=false`，不干扰 CI 测试；`cargo clippy --all-targets` 覆盖该 bin 通过。 |

**合并顺序建议**：① 在 `feat/i6-worldgen` 上 `merge main`（或 rebase 到 `b210788`）——预期 0 冲突；② 在合并后树重跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`；③ 以合并后 profile（`overflow-checks=true`）`cargo build --release -p wb_world --bin wb_world_gen_bench`，重跑 `--run 1/2/3`、`--check`、`--hash`（双进程 `cmp`），刷新 `crates/wb_world/results/*` 与报告 §8 数字、并注明 profile（关闭 P1-1）；同时更新 §9/§10 披露 P2-1/2/3/4/5/6 等；④ 合入 main 并提交/打 tag；⑤ 后续小任务：切 `gen::rng` → `wb_core::rng`（验证金值不变，可顺手 bump `GEN_VERSION` 说明不变更输出）；修粗格陆地格均值与 `rain_max` 校验上限；湖溢流点判定修正；补 step 12 阈值边缘或回写 03 勘误；blake3 切换另立项（须 bump `GEN_VERSION` + 重录金值）。

---

## 6. 问题清单（P0×0 / P1×1 / P2×12）

### P0（阻断）— 0 条

无。

### P1（合并后立即处理 / 合并门禁动作）

**P1-1　基准数字来自无 `overflow-checks` 的旧 profile；合并 main 后须按 D-10 复测并更新报告/结果**
- 文件:行：`docs/I6_WORLDGEN_REPORT.md:148-160`（§8 基准，未注明 profile）、`docs/I6_WORLDGEN_REPORT.md:225-234`（复现命令沿用本 worktree 根 Cargo.toml）、`crates/wb_world/results/gen_run1..3.txt`；对照 `game/Cargo.toml`（main，提交 `1b555aa`）：`[profile.release.package.wb_world] overflow-checks = true` + 注释“D-10：基准数字须在启用 overflow-checks 后复测”。
- 问题：本分支基线 `d795002` 的根 `Cargo.toml` 无该 profile 项（`git show d795002:Cargo.toml` 仅 `opt-level=3, lto=thin, codegen-units=1, debug=line-tables-only`），报告的 146.4/601.5/2406.2 ms 是关闭溢出检查时测得；合入 main 后 release 构建 `wb_world`（含 `wb_world_gen_bench` bin）自带溢出检查，数字不再代表合并后事实。
- 实测：`CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true` 构建后单次 `wb_world_gen_bench --run 1`：**161.1 / 665.4 / 3002.0 ms**（+10–25%）；`--hash` 输出与金值逐字节一致；`cargo test --release -p wb_world --lib gen::` 36/36 通过（5.86 s）。
- 修法：合并 main 后重跑 `--run 1..3`（3 次中位）、`--check`、`--hash` 双进程，更新 `results/*` 与报告 §8 表/各步中位/比值（预计串行 2.2–2.5× BUD-GEN），并在报告抬头与 §8 写明 profile（`overflow-checks=true`，D-10）；无需改业务代码。

### P2（记录 / 后续清理；建议合并前后收尾补丁或登记跟踪）

**P2-1　粗格气候构建偏离 03 §5.2 且报告 §9 未披露**
- 文件:行：`crates/wb_world/src/gen/climate.rs:296-330`（`fill_coarse_from_moist`：累加窗口内**全部格** `moist` 除以总格数 `cnt`，含海格）、`climate.rs:97-111`（`build_temp_sea` 用粗格行中心纬度剖面，未按“窗口内海格均值 + 无海格回退”）、`climate.rs:51`（`wind_speed` 恒 128）；依据 `03-世界生成与地形.md:861`（“窗口内陆地格 `moist` 均值（累加后除以陆地格数）”“`temp_sea[b]` = 窗口内海格的纬向海面温度年均”“`wind_speed[b]` 由 precip 与距离场近似”）；报告 `I6_WORLDGEN_REPORT.md:196-209`（§9 未列）。
- 影响：冷层派生，不入档/不入哈希/不影响不变量；但 04 章 `ClimateGrid`、T-WG-14 容差与天气/NPP 将消费。修法：仅累计 `water==0` 陆地格（`cnt==0` 回退全格/虚拟海面）；`wind_speed` 给出近似或注明常量；至少先在报告 §9 登记并与 prototype README 一并回写 03/04 勘误。

**P2-2　步骤 11 温湿抖动作用于全部规则；报告 §9-7 表述与代码不符**
- 文件:行：`crates/wb_world/src/gen/steps_climate.rs:207-229`（`tj/mj` 写入 `CellFeatures.temp/moist` 后 `classify_biome`，对所有规则生效；种子 `seeds[BIOME]^0x71/^0x72`）、报告 `docs/I6_WORLDGEN_REPORT.md:198`（§9-7“步骤 11 判定：与 03 表一致；`reef` 规则使用**抖动后**温度”）与 `:56/:199`（§2/§9-8 才提到“判定前温湿抖动”“抖动在步骤 11 已做”）；对照 `03-世界生成与地形.md:758-765`（抖动 + `near_threshold` 位于步骤 12，判定用基准温湿）。
- 问题：§9-7 的“与 03 表一致”对全部规则不成立（±3 °C/±30 会移动所有阈值边界，不只 reef）；虽 §2 与 §9-8 有侧面披露，验收读者易误读。修法：报告 §9-7 如实写“全部规则使用判定前抖动后的 temp/moist；抖动位置从 03 §4.11 前移到步骤 11（prototype 口径）”，由主进程决定回写 03 §4.11 还是后续移回；同步在 §10 开项中列明。

**P2-3　步骤 12 无“阈值边缘 ±10%”条件，30% 全部异邻陆格借用**
- 文件:行：`crates/wb_world/src/gen/steps_climate.rs:238-292`（`:253` 仅判 `water==0 ∧ is_land_biome(b) ∧ roll<300`，无 `near_threshold`）；报告 §9-8（`:199`）已披露、§10（`:216`）列为 open。
- 影响：所有与异陆地生境相邻的陆格（含非阈值边界）有 30% 概率被最常见邻生境替换，对群系拼图/观感影响大于 03 §4.11 的设计意图；不破坏不变量。修法：补 `near_threshold`（或把借用限制到“边界格”并在 03 勘误中固定）；在补丁前保持 open 状态并在 §10 写明“影响范围=所有边界陆格”。

**P2-4　步骤 7 湖溢流点 `!seen[out[p]]` 在跨洼地对角出流时漏标 `tag` bit2**
- 文件:行：`crates/wb_world/src/gen/steps_terrain.rs:752-761`（`seen` 跨 patch 累积；`out` 为 D8 最陡下降可指向对角线邻格；若 `out[p]` 落在**先前已处理**的另一洼地连通块，`seen[out[p]]==true` 被误判为“当前湖内”而不置 `LAKE_OUTLET`）；对照 03 §4.6.1（`out[p]` 不在本 patch 即溢流点）。
- 影响：该格水仍沿 `flow_dir` 流入下游洼地并最终到海/下游溢流点，`no_orphan_water` 仍满足（10 种子 0 违规）；仅 bit2/`LAKE_OUTLET`/`lake_outlet_cells` 计数在罕见对角跨块情形少标。修法：用 per-patch 标记（如 `mark[patch_id]` 或临时 `patch_set`/排序二分）判定 `out[pi]` 是否属于当前 patch，替代全局 `seen`。

**P2-5　步骤 7 未实现 03 §4.6 平底微坡（`SALT_FLAT`），报告 §9 未列**
- 文件:行：`crates/wb_world/src/gen/steps_terrain.rs:617-660`（河格 `elev=sp−depth`，无“`rock[c]==rock[out]` 时 `elev −= 1 + hash%2`”）；依据 `03-世界生成与地形.md:570`；报告 `I6_WORLDGEN_REPORT.md:196-209` 未提及（prototype 亦未实现）。
- 影响：`flow_dir` 已由 `(spill, rank)` 全序保证严格下降无环，不触发不变量；主要是视觉/后续 `rehydro` 口径差异。修法：补微坡或登记为 03 勘误/后续优化。

**P2-6　内存报告两处口径：工作列 11（非 12）B/格；31 B/格 为逻辑核算未含堆/队列/Vec 余量**
- 文件:行：`docs/I6_WORLDGEN_REPORT.md:161`（“12 B/格工作热层列持有至步骤 15”）；`crates/wb_world/src/gen/mod.rs:881-902`（`transient_bytes`：9×`u8` + `elev`×2 = **11 B/格**；峰值 11+2+2+4+4+4+4 = 31 B/格在 step 5–6 末）；`hydro.rs:78,136`（`BinaryHeap` 容量 `n/4+1024` 可扩至 O(n)×8 B、BFS `queue` 可扩至 O(n)×4 B）；报告 `:154` 表头“生成期临时峰值（工作列+aux）”、`:63`“逻辑临时内存峰值”。
- 影响：无碍“31 > 20 且未达标”的结论，但“合计峰值（热层+临时）”未覆盖分配器真实峰值。修法：更正 12→11 B/格，并在 §8.1 加注“逻辑核算，不含 `BinaryHeap`/BFS 队列/Vec 容量增长与分配器开销；`transient_bytes` 采样点为每步末”。

**P2-7　自定义 tuning 未限 `rain_*` 上界，可致 `flux` 累加溢出（合并后 release 亦 panic）**
- 文件:行：`crates/wb_world/src/gen/params.rs:534-536`（仅校验 `rain_min≥1 ∧ rain_min≤rain_max`；`rain_base/rain_amp` 仅查有限）、`steps_terrain.rs:567-583`（单格降水可至 `rain_max`）、`steps_terrain.rs:586-591`（`flux[o] += flux[c]`）。
- 问题：`rain_max=u32::MAX` 等极端自定义调参下累加溢出（debug 与 main 的 `overflow-checks=true` release panic；默认调参与现有测试不触发）。修法：`validate` 增 `rain_max ≤ 255`（或 ≤1024）与 `rain_base/rain_amp` 合理范围；或累加用 `saturating_add` 并在注释固定上界。

**P2-8　`GenStats` 少 03 §1.3 的 `content_hash` 字段；库内未直接 `validate_all`；`step0` “可重入”表述**
- 文件:行：`crates/wb_world/src/gen/mod.rs:349-415`（`GenStats` 无 `content_hash`；值在 `GenOutput.content_hash`/`WorldHeader.content_hash` 与 `GenStats.stage_seeds` 等）、对照 `03-世界生成与地形.md:110-119`；`mod.rs:765-797`/`steps_terrain.rs:162-164`（`step0_validate` 仅 `Pipeline::new` 内可达，公开 `run_step(0)` 必 `StepOutOfOrder`）；`docs/I6_WORLDGEN_REPORT.md:45`（“step0_validate 可重入复验”表述不准确）；`bench.rs:144,247` 与 `t22/t24/t28` 才调 `WorldMap::validate_all()`。
- 修法：`GenStats` 补 `content_hash: [u8; 32]`（在 step15 填入）或在报告 §9 登记“在 GenOutput/WorldHeader”；报告更正 step0 表述；可选在 `Pipeline::finish`（debug_assert）或 `generate` 末尾调 `world.validate_all()`。

**P2-9　小项：未使用计算 `river_class_none`、`t31` 断言偏松、`init_eco_minimal` 空转**
- 文件:行：`crates/wb_world/src/gen/steps_final.rs:829,860-862,889`（`river_class_none` 统计后 `let _ =`）；`tests.rs:1567-1598`（`kinds >= 18`，报告 §7 写“1024² 25 种”）；`steps_final.rs:40-56`（v1 常量 0 仍遍历全图）。
- 修法：删除死变量或入 `GenStats`（如 `river_cells_class_none`，prototype 有）；`t31` 改为断言 `kinds >= 24`（3271/1024 实测 25，`ice` 运行期才可达）；`init_eco_minimal` 在常量 0 时直接返回 0 块。

**P2-10　与 03 字面的若干实现修正/偏差未逐条列入 §9**
- 文件:行：`steps_terrain.rs:235-242`（穹丘加 `v>0` 守卫；03 §4.1 `:399-402` 为无条件 `e.max(...)`，字面会把穹丘外负值抬到基底 `−80` 之上）；`steps_terrain.rs:622-627`（海格 `water=clamp(−z,1,255)`；03 `:547` 为 `(−z).min(255)`，`rock==0` 时得 0）；`steps_terrain.rs:661-704`（展宽增 `key(c)<key(nb)` 与复制宽度类；03 `:564-566` 无）；`mod.rs:123,287-289`（`wind_dir` 仅 0..=3；04 §2.2 `:171` 写“允许 0–7（8 向）”）；`mod.rs:277-280`（尺寸允许 64..=2048 的 32 倍数；03 §1.2 `debug_assert!(matches!(size,512|1024|2048))`）；`steps_climate.rs:33`（海格温度取粗格采样而非平滑纬度）。
- 说明：前 3 项为 prototype G2/G3 已证实必要修正（实现正确），后 3 项为测试/范围友好扩展（报告部分提及）；建议在 §9 逐条列明并回写 03/04 勘误（或主进程 R0 变更登记），避免后续对拍按 03 字面实现出现差异。

**P2-11　blake3 切换的前置条件与哈希草案定位**
- 文件:行：`crates/wb_world/src/gen/hash.rs:1-10`、`rng.rs:1-13`；报告 `:107,205,213`（§9-14/§10 open）；对照 `main` 的 `crates/wb_core/src/hash.rs:9-10`：`wb_core` 目前**不含 blake3 实现**（仅 `Digest32` 占位 trait，零第三方依赖）。
- 修法：报告 open 处注“须先按依赖授予表引入 `blake3` 并由 wb_core 提供实现；切换时 bump `GEN_VERSION` 并重录 `gen_check.txt`/`gen_hash_p*.txt`/金值”；`content_hash` 列序（行主序平面 vs 03 示例 chunk 遍历）需在 R0/12 章定稿。

**P2-12　提交信息非 Conventional Commits**
- 文件:行：commit `eda7992` 标题 `impl(I6): ...`，正文仅 `Co-Authored-By`（DEV_STANDARDS §9 要求 `feat|fix|docs|…` 与中文“为什么/怎么做/验证证据”）；同 I0/I1 初版先例。修法：合并时可保留/由主进程按需整理，后续提交按规范。

---

## 7. 复核命令与输出摘要

环境：`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-review-wg'`；worktree `E:/新worldbox项目调查/game-worktrees/i6-worldgen`；全程只读，复核后 `git status --short` 为空。

1. `cargo fmt --all -- --check` → 退出码 0（无输出）。
2. `cargo clippy --workspace --all-targets -- -D warnings`（含 `wb_world_gen_bench` bin 目标）→ 退出码 0，`Finished dev profile … in 3.30s`，0 warning。
3. `cargo test --workspace` → 退出码 0；`wb_world`：lib **87 passed**（既有 51 + `r#gen::tests` 36）、`tests/property.rs` 5、`tests/terrain_contract.rs` 10、doctest 2；`wb_core`：87 + doctest 4；其余 crate 0；0 failed。
4. `cargo tree -p wb_world` → `wb_world v0.1.0 → wb_core v0.1.0`（两行，零第三方依赖）。
5. 静态扫描（`crates/wb_world/src/gen/`）：`unsafe` 仅 `bench.rs:12`/`mod.rs:54` 的 `#![forbid(unsafe_code)]`；库路径无 `HashMap/HashSet/Instant/SystemTime`、无 `unwrap()/expect()/panic!/unreachable!/todo!`（文档注释除外）；无 `sin/cos/tan/pow/exp/ln/log` 与 `f32`。
6. `cargo build --release -p wb_world --bin wb_world_gen_bench` → 成功；`wb_world_gen_bench.exe --run 9`：512² `TOTAL 143.938 ms`、1024² `589.600 ms`、2048² `2372.996 ms`；三档 `content`/`world_draft` 与提交金值逐字节一致；`mem: temp_peak=7.75/31.00/124.00 MiB (31.0 B/cell)`、`warm=0`。
7. 启用溢出检查复测（`CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true CARGO_TARGET_DIR='E:\rust\target-review-wg-oc'`，不写 worktree）：`cargo build --release -p wb_world --bin wb_world_gen_bench` + `--run 1` → 512² `161.127 ms`、1024² `665.432 ms`、2048² `3001.981 ms`（哈希与金值一致）；`cargo test --release -p wb_world --lib gen::` → **36 passed; 0 failed**（5.86 s）。
8. 提交产物核对：`gen_run1..3.txt` TOTAL 分别为 146.443/159.985/145.734、638.040/601.540/580.587、2978.982/2406.179/2332.870 ms（与报告 §8.1 表逐值吻合）；`cmp gen_hash_p1.txt gen_hash_p2.txt` → 相同；`gen_check.txt` 10 种子 0 违规 0 修复。
9. 合并面检查（只读 `game` 仓库）：`git merge-base main feat/i6-worldgen` = `d795002`；`git merge-base --is-ancestor d795002 main` → 是；`git diff d795002 main -- crates/wb_world` 为空；`git diff --name-status d795002 main` = `Cargo.lock, Cargo.toml, crates/wb_core/src/lib.rs, rust-toolchain.toml`；`git merge-tree --write-tree --name-only main feat/i6-worldgen` 输出树 `f94a25275e70d1ba5c9b0c5fd6a24f812e322de2`（无冲突）；`git show main:crates/wb_core/src/rng.rs` 的 `derive_seed` 公式/常数与 `gen/rng.rs:185-190` 逐字一致；`git show main:crates/wb_core/src/hash.rs` 无 blake3 实现（`Digest32` 占位）；`main:Cargo.toml` 的 `[profile.release.package.wb_world] overflow-checks = true`。
10. 分支范围：`git diff --name-status d795002 eda7992` = `M crates/wb_world/Cargo.toml`、`M crates/wb_world/src/lib.rs`、`A crates/wb_world/src/gen/{bench,biomes,climate,hash,hydro,mod,noise,params,rng,steps_climate,steps_final,steps_terrain,tests,validate}.rs`、`A crates/wb_world/results/gen_{check,hash_p1,hash_p2,run1,run2,run3}.txt`、`A docs/I6_WORLDGEN_REPORT.md`（23 文件 / +8764 −0；未改 `Cargo.lock`/根 `Cargo.toml`/其他 crate）。
