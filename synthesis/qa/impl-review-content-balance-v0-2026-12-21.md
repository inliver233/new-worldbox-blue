# content-balance-v0 审校报告（`review-fixes-a`，2026-12-21）

- 被审：`fix/content-balance-v0 @ ecfe7ae7d7d088119223837c949411cc4894f0ca`（审校期间由作者从 `1dd85fc`（基于 `9dc0e00`）rebase 重写为 `ecfe7ae`（基于 `01bda43`））；审校收尾 main `ecfd0ba`。
- 审校者：独立子进程 review-fixes-a（只读分支；临时 worktree 与 target 已清理）。
- 结论：**可合（Pass，带 1 条合并前必改：解决 `v0_save.rs` 单文件冲突取 main 版），8.0/10，P0×0 / P1×1 / P2×6**。
- 参考：`synthesis/qa/content-balance-review.md`（原平衡审校 6.0/10，P0×2/P1×19/P2×12）、`tmp/recovery/CONTENT-balance.md`。

## 1. 分支概况

```
git -C game log --oneline main..fix/content-balance-v0
ecfe7ae fix(powers): fire/meteor lifecycle + V0 power effects/params + test alignment (content-balance-v0)
git -C game merge-base main fix/content-balance-v0 → 01bda43
git -C game diff --stat 01bda43 ecfe7ae
 16 files changed, 1173 insertions(+), 253 deletions(-)
  content/{hazards,manifest,onboarding,powers}.ron、content/tools/author/data_world.mjs
  crates/wb_sim/src/powers/{handlers,harness,registry,runtime,tests}.rs
  crates/wb_sim/src/session/v0_save.rs（+13，与 main 冲突）
  crates/wb_data/tests/content_pack.rs、crates/wb_sim/tests/{content_alignment,powers_session}.rs
  crates/wb_headless/tests/powers_world_hash.rs
  docs/agent-notes/implemented/bug-fix/2026-12-21-content-balance-v0-fire-lifecycle-powers.md
```

`git merge-tree --write-tree main ecfe7ae` → **1 冲突文件**：`crates/wb_sim/src/session/v0_save.rs`（tree `ab0588e`）。

## 2. 冲突分析与解决

- main `3932014`（`fix(sim): 16E decode arms for fauna+powers`）把 `decode_sim_systems` 签名改为 `(bytes, seed, size)`，并新增 `"fauna"` 臂与 `"powers"` 臂：`if !data.is_empty() { return Err(E-SAVE-SIM-SYSTEMS) }` + `PowerSystem::new(seed, size, size, PowerRegistry::builtin())`。
- C 分支在 `01bda43` 上加的 `"powers"` 臂为 `PowerSystem::new(0, 32, 32, …)`、不校验空载荷。两边语义相同但 main 更严格且带 seed/size。
- **解决：取 main 版 `v0_save.rs`，丢弃 C 的 `"powers"` 臂**。C 对 `v0_save.rs` 的改动即作废，无功能损失（C 的测试 `session_root` 47、`session_codec_roundtrip` 3 在 `wt-CM3` 取 main 版后全绿）。
- 实跑（`wt-CM3` = main@`ecfd0ba` × `ecfe7ae`，`v0_save.rs` 取 main，独立 target）：`wb_sim --lib powers::` 41 passed；`session_root` 47 passed；`powers_session` 9 passed；`content_alignment` 6 passed；`wb_headless --test session_codec_roundtrip` 3 passed；`powers_world_hash` 2 passed；`wb_data --test content_pack` 9 passed；`wb_sim --test save_v0_roundtrip` 12 passed。全 0 failed。分支自身（`wt-C` @ `ecfe7ae`）：powers 41、registry 3、wb_data --lib 43 passed。`check_content.mjs` OK（0 error）、`check_ron_balance.mjs` 141 files OK；`manifest.ron` 140 条 sha256/bytes 重算 0 mismatch（自条目 bytes 计入 total_bytes=842229）。

## 3. 修复内容审阅

### 3.1 P0-2 火/陨石生命周期（`powers/runtime.rs`）

- 常量：`FIRE_STEP_TICKS=8`、`BURN_VEG_PER_STEP=16`、`BURN_TREE_PER_STEP=8`、`FIRE_MAX_BURN_STEPS=32`、`FIRE_MAX_BURN_TICKS=256`、`MAX_BURNING_CELLS=4096`。
- `PowerRuntime` 新字段 `burning: BTreeSet<(u16,u16)>`（`(y,x)`）；`track_fire_op` 在 `apply_power_inner` 批提交成功后（`Ok` 分支）与 `undo` 恢复批提交后逐条 `SetState`（mask 含 `STATE_FIRE_MASK`）同步 insert/remove；`note_fire_edit`（夹具 `PowerHarness::apply_edit`）同步并置 `has_fire`；`mark_fire` 置 `has_fire=true`。
- `advance_tick`：`now > prev && now % 8 == 0` → `spread_fire(world, edit, now)` + `tick_modifiers(now)`。
- `spread_fire`：`!has_fire` 直接返回；`burning.is_empty()` 时惰性全图扫描 `state&3==1` 重建（外部写火）；`std::mem::take(&mut burning)` 后逐格：已非燃跳过；`weather_fire_mult_at(bx,by)==0` → `SetState{value:0}` 熄灭（不焦土不耗燃料）；否则 `veg-=16, tree-=8`（`saturating_sub`），两者为 0 → `SetState{value:2}` 焦土；否则保留在 `next_burning`，未达 `MAX_BURNING_CELLS` 时对 4 邻（`seen` 去重）检查 `water>0 || state&3!=0 || is_snow() || moist>=128 || (veg==0 && tree==0)` 跳过、`weather_fire_mult_at==0` 跳过，`roll = mix64(0x4649_5245_5350_5244 ^ ux<<32 ^ uy ^ tick) % 1000` 与 `prob = (300 - moist*300/128).saturating × mult / 1000`（≤1000）比较，命中入 `ignitions`；遍历完把 `ignitions` 并入 `next_burning` 并推 `SetState{value:1}`；`has_fire = !next_burning.is_empty()`；`burning = next_burning`；`ops` 分块 `apply_batch_with_effects`（`EditCause::Power`, `BestEffort`），失败 `edit_errors += 1`。
- `weather_fire_mult_at`：遍历 `self.weather`（`WeatherRecord{kind,center,radius,expire_tick}`），`within_radius` 内取 `wx::WEATHER_DEFS.get(kind.code() as usize).map_or(1000, |d| d.fire_mult_permille)` 的最小值；`WeatherKind::code() = self as u8`，`WEATHER_DEFS` 13 行按 `Clear..Sandstorm` 枚举序，索引一致；雨/雪/暴风雪/雷暴 = 0、干旱 2200、热浪 1800、大风 1500、沙暴 1200、寒潮 600、多云 900、阴 850、晴/雾 1000。
- 确定性：只用 `BTreeSet`、`mix64`、整数；`ignitions` 排序后写入；无浮点/无 RNG。
- 测试：`t01_fire_lifecycle_fuel_exhaustion_scorched_and_duration_cap`（veg=32 两步焦土、裸地零效果、veg=255+tree=255 恰 32 步/256 tick 焦土、`const assert!(FIRE_MAX_BURN_TICKS >= DAY_TICKS)`）；`t01_rain_weather_extinguishes_fire_and_blocks_spread`（雨区熄灭不耗燃料、雨区外正常燃烧）；`t01_fire_spreads_deterministically_every_8_ticks`（非 8 倍数不蔓延、tick 8 蔓延+燃料 200→184、双实例指纹一致）。

### 3.2 P1-2..8 handler 效果（`powers/handlers.rs`）

- `has_fuel = veg>0 || tree>0`、`is_snowy = flags & FLAG_SNOW != 0`、`can_ignite = water==0 && state&3==0 && !snowy && has_fuel`；`fire`/`lightning_storm`/`meteor` 统一走 `can_ignite`（原 `state&0b11 != 1` 判断把焦土 2 当可燃，已修正）。
- `rain` 加湿 `strength*10/1000`（默认 700→+7）。
- `lightning_storm`：每道落雷 `in_radius(*strike, 1)` 取 Person/Agent → `EntityOp::Harm{damage:25}`（25%）。
- `quake`：`radius = if op.radius != 0 { normalized_radius } else { param_radius.min(meta.max_radius) }`；`want = 1 + magnitude*(weight+500)/1000/50`（×3）；`tree>0` 格 `roll = mix64(base ^ cell_key) % 1000 < magnitude*weight/1000` → `SetTree{height:0}`；`terrain_ops.sort_by_key((cell_key, layer))`；`in_radius(center, radius)` 实体 `Harm{damage: (magnitude/20).clamp(1,100)}`。
- `meteor`：`base_depth = (2 + strength/100)*3`；点燃 `eff = strength*600/1000*(weight+500)/1000` 且 `can_ignite`；`Harm{damage: (strength/10).clamp(1,100)}`（默认 60%）。
- `raise`/`lower`：`base_dm = 3 + radius/4 + strength/100`。
- `heal`：`hazards_in_radius(center, radius)` 中 `kind == HazardKind::Plague.code()` 推入 `cancel_hazards`；runtime `EntityOp::Heal` 置 `hp_q=max_hp_q`、`hunger_q=0`、`warmth_q=0`、移除 Curse。
- `tick_modifiers`：每 8 tick 对存活实体，Bless（`tick < until_tick`）回 `max_hp*50/1000`（≥1，封顶 max）、Curse 掉 `max_hp*20/1000`（≥1）。
- `PowerEntity` 新字段 `hunger_q/warmth_q` 入 `state_fingerprint`；`spawn` 初始化 0。
- 测试：`t01_v0_{quake,meteor,lightning_storm,heal,bless,fire_meteor_rain_caps_and_cooldowns}` 覆盖上述效果与冷却/半径上限；`powers::` 41 passed。

### 3.3 内容参数同步（`content/powers.ron` ↔ `registry.rs` ↔ `onboarding.ron` ↔ `data_world.mjs` ↔ `manifest.ron`）

- 核对一致项：rain cd 8→40/ttl 300→200/r 64→48/faith 5；lightning_storm count 5→8/cd 40→60/faith 15；fire cd 0→20/str 600→450/r 38→24/faith 5；quake cd 60→90/radius 70..225·100→16..64·64/faith 30；meteor cd 60→90/r 64→40/faith 40；spawn_person cd 0→20/count max 16→8/faith 5；heal cd 40→60/faith 15；bless cd 40→60/faith 10；curse faith 10；harm cd 0→30/faith 10；spawn_tribe cd 0→120/faith 20；summon_myth faith 60；nuclear faith 200；volcano radius max 65→64；hurricane 60..120·80→40..64·60；cancel_hazard radius max 128→64；set_weather kind 0..13·13→0..12·0；spawn_herd/summon_myth species max 63→100。`hazards.ron` QuakeHazard `(16,64) default 64`；`data_world.mjs` 的 `FAITH` 表（13 项）与 `.map` 注入与 `powers.ron` 一致。`manifest.ron` 由工具重算且实测 140 条 hash 全对。
- `onboarding.ron`：rain/lightning_storm/fire/quake/meteor/spawn_person/spawn_tribe/heal/harm/bless 的 `cooldown_ticks` 与 `powers.ron` 一致；tooltip 文案改为与实现一致（去掉余震/延迟/每 4 tick 连击描述）。

### 3.4 测试对齐

- `wb_data/tests/content_pack.rs:581` rain cd 8→40；`wb_sim/tests/content_alignment.rs:461` cd 8→40、ttl 300→200；`wb_sim/tests/powers_session.rs` 4 处 `until: Tick::new(8)`→`40`、`while sim.tick() < 40`、meteor 强度 1000→默认 600（避免先手秒杀 spawn_person 实体）；`wb_headless/tests/powers_world_hash.rs` 两处先铺 veg=100（64×64 每格 `apply_edit`）。`wb_app/src/content_hud.rs:282` 为硬编码 `sample_catalog()` 夹具（非读 content），不受影响。
- 更新后的断言仍测真实语义（冷却/默认参数/有燃料才点燃），不是放宽阈值。

## 4. 问题清单

| # | 级别 | 项 | 证据/建议 |
|---|---|---|---|
| P1-1 | P1 | **T2 恢复后 `PowerRuntime` 不追踪火态**（跨分支语义缺口） | main `3932014` 的 `"powers"` 解码臂 `PowerSystem::new(seed,size,size,…)` → `has_fire=false, burning=空`；C 的 `spread_fire` 入口 `if !self.has_fire { return; }`；T2 恢复不重放命令日志 → 存档时正在燃烧的格恢复后不再耗燃料/蔓延/被雨熄灭。建议：`PowerSystem::from_runtime`/`SimSession::restore_from_loaded` 后调用一次 `runtime.mark_fire()`（有火时惰性重建），或 `decode_sim_systems` 的 powers 臂后扫描地形 `state&3==1`。合并时顺手修或建单交 T6/T8d |
| P2-1 | P2 | `wx::HAZARD_DEFS` Earthquake `radius_min/max/default = 70/225/100` 与 `hazards.ron` `16/64/64` 不一致 | `HazardTable::spawn` 按 `HAZARD_DEFS` 校验；当前 `wx` 自然灾害路径未消费 quake 半径，接线时 16..63 会被拒；作者笔记已列遗留 |
| P2-2 | P2 | `cost_faith` 仅在 `PowerCostMode::Faith` 生效（默认 `Free`） | 52 条神力 cost 改动当前为设计态；`onboarding.cooldown_ticks` 与 `powers.ron.cooldown_ticks` 无自动一致性检查，建议加进 `check_content.mjs` |
| P2-3 | P2 | 火/陨石/落雷只点燃 `veg>0||tree>0` 陆格 | 裸地/雪地零效果；场景/演示脚本需先铺植被；`powers_world_hash.rs` 以 4096 次 `apply_edit` 铺植被使测试变慢（可接受） |
| P2-4 | P2 | `FIRE_MAX_BURN_STEPS` 名义上限 vs 实际由燃料导出 | `veg=255,tree=255` 恰 32 步；若调 `BURN_*` 常量须同步；测试只守 `>= DAY_TICKS` |
| P2-5 | P2 | `spread_fire` 的 `ops` 未按 `cell_key` 排序 | 顺序为燃格（BTreeSet 升序）+ ignitions（BTreeSet 升序），确定性成立；与 handlers 的 `sort_by_key` 风格不一，仅一致性建议 |
| P2-6 | P2 | `quake` 文案去掉「余震」但 `wx::HAZARD_DEFS` 仍留 `aftershock_*` 字段（未接线）；`meteor` 的 `fall_ticks` 仍只是 hazard ttl | 设计态说明，已在笔记「未做」列明 |

## 5. 确定性 / 性能 / 安全

- 火生命周期无浮点/无 RNG（`mix64` 纯函数）、`BTreeSet` 有序；`weather_fire_mult_at` 每燃格 O(#weather)（≤ `MAX_WEATHER_CELLS` 小），每 8 tick 只遍历 `burning`（≤4096）而非全图（原实现每 8 tick O(W·H) 扫描，C 顺带消除）。
- 无 `unsafe`；生产 `expect/unwrap/panic` 0 新增（C 自身扫描：`powers/`、`session/` 无新增；`tick.rs:369` 来自 main）。未改预算/阈值/门禁；未新增依赖。

## 6. 结论

**可合（Pass，带条件），8.0/10，P0=0、P1=1、P2=6。**
合并前必改项：
1. 合并时解 `crates/wb_sim/src/session/v0_save.rs` 冲突——**保留 main 版**（`decode_sim_systems(bytes, seed, size)` + `"fauna"`/`"powers"` 臂），丢弃 C 的 `"powers"` 臂。
2. 合并后跑 `wb_sim --test save_v0_roundtrip`（12）与 `wb_sim --test powers_session`（9）、`wb_headless --test session_codec_roundtrip`（3）确认绿（已在 `wt-CM3` 预演全绿）。
3. P1-1（恢复后火态不追踪）随合并顺手加 `mark_fire()`，或明确建单交 T6/T8d（否则「存档时有火 → 读档后火静止」是可见缺陷）。
