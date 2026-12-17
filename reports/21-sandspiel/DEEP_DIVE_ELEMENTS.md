# 21-sandspiel 元素规则速查卡（DEEP_DIVE_ELEMENTS）

> 面向复刻/移植的逐元素实现清单。锚点相对 `repos/21-sandspiel`。每个元素给：id 与锚点 → 寄存器语义 → 伪代码 → 常量 → 复刻测试用例 → 注意事项。完整叙述见 `REPORT.md` §3.4；统一访问约定见 `REPORT.md` §6、`APPENDIX.md` §A。

## 通用约定（复刻前必读）

- 每格 `Cell { species, ra, rb, clock }`（`crate/src/lib.rs:28-36`）；`set(dx,dy,Cell)` 会写 `clock = gen+1`，同 pass 内该格不再执行规则（`lib.rs:94-108,433-439`）。
- `get(dx,dy)`：`|dx|>2` 或 `|dy|>2` 直接 panic；世界外返回 `Wall`（`lib.rs:78-93`）。
- `get_fluid()` 读 `winds`（上帧 GPU），`set_fluid(w)` 写 `burns`（本帧源）；`burns` 在当前格规则执行前被清零（`lib.rs:109-118,213-226`）。
- 随机：`rand_int(n)`、`once_in(n)`、`rand_dir()`（-1/0/1）、`rand_dir_2()`（±1）、`rand_vec()`（9 向，含 (0,0)）、`rand_vec_8()`（8 向）（`lib.rs:120-167`）。
- 复刻建议：为每元素建 `ElementDef { id, name, wind_threshold, color, burn_ticks, … }`，把下文“常量”集中管理；不要照抄 `transmute`、`rand_int(1)==0` 与未加括号的 `||` 条件。

## 1. Empty（0，`species.rs:42`）
- 行为：无规则；`blow_wind` 直接返回。测试：新建世界全 Empty；`paint` 擦除后是 Empty。

## 2. Wall（1，`species.rs:43`）
- 行为：无规则；风阈值 500（实际永不被吹）；作为世界外哨兵。测试：在边界外 `get` 返回 Wall；Wall 不受火/酸/风影响（acid 不腐蚀 Wall，`species.rs:1194`；火不点燃 Wall）。
- 注意：Wall 在 `gradientSubtract.glsl:31` 是唯一零速固体之一（另一个是 Cloner）。

## 3. Sand（2，`species.rs:69-89`）
- 寄存器：`ra` 仅色相（`paint` 赋予 60..190）。
- 伪代码：`dx=rand_dir_2(); if get(0,1)==Empty → 下落; elif get(dx,1)==Empty → 斜落; elif get(0,1) in {Water,Gas,Oil,Acid} → 与下方交换; else 原地`。
- 测试：单格沙悬空 → 每 tick 下移 1；沙在水上 → 沙下沉水上升；沙在斜 45° 空位 → 可滑。

## 4. Water（3，`species.rs:167-282`）
- 寄存器：`ra` = 水平极性（`ra%2`）+ 色相；`rb` = 滑移惯性（3/6）。
- 伪代码：见 `APPENDIX.md` §C.3。要点：`below ∈ {Empty,Oil}` 交换下落且 `once_in(20)` 重掷 `ra=100+rand_int(50)`；斜落优先 `(dx,1)`；三向不通时按 `dir = ra%2==0 ? +1 : -1`：两格空滑 2 格 `rb=6`；一格空/油滑 1 格 `rb=3`；每次移动后 `rand_vec_8` 邻水同化极性；`rb==0` 且反向空 → `bump`（`ra += dir`）；否则 `rb-=1`。
- 常量：`once_in(20)`、`rb=6/3`、`ra` 重掷 100..150。
- 测试：一列水柱落入坑 → 应摊平到约等高而非单点堆叠（opinion 生效）；水遇油下沉交换；水面左/右对称（交替扫描 + 交替极性）。
- 注意：无静水压；`set(0,0,dxd)` 假定 `dxd` 为空。

## 5. Gas（4，`species.rs:370-413`）
- 寄存器：`rb` = 分子数/寿命（0 时设 5）。
- 行为：随机 9 向找空位：`rb<3` 整团飘走；`rb≥3` 原地留 1、飘走 `rb-1`；与 `rb<4` 的邻气合并（`rb = nbr.rb + cell.rb`）。
- 测试：放置 Gas → 应扩散/变淡而非下落；遇火/Dust 会被点燃（由 `update_fire` 负责）。
- 注意：`(0,0)` 方向时 `nbr` 是自身，合并分支不触发。

## 6. Cloner（5，`species.rs:428-471`）
- 寄存器：`rb` = 被克隆物种 id（0 未定）；`ra` 锁定后设 200。
- 行为：3×3 扫描；`rb==0` 时找到首个非 Empty/Cloner/Wall 邻居 → 记下 `species as u8`、`ra=200`；之后每 tick 以 `rand_int(100)>90` 在随机 3×3 空位生成目标物种（`ra=80+rand_int(30)+|gen%127-60|`）。
- 测试：Cloner 邻接 Sand → 之后在周围持续生成 Sand；邻接 Wall 不克隆。
- 注意：`transmute(rb)` 未校验（`species.rs:429`）——复刻用 `from_u8`；`break` 只跳内层。

## 7. Fire（6，`species.rs:591-630`）
- 寄存器：`ra` = 剩余寿命（`paint` 60..190；点燃产物 130..170；`Cell::new` 100..150）。
- 行为：`ra -= 2+rand_dir()`（1–3）；`set_fluid{dy:150,p:1,d:120}`；邻 Gas/Dust → 变火 `ra=150+(dx+dy)*10` 且 `set_fluid{p:80,d:40}`；`ra<5` 或邻水 → 熄灭；邻空 → 移到邻格（`degraded`）；否则原地 `degraded`。
- 测试：Fire 在空地上应飘动并在数 tick 后消失；遇水立即消失；点燃 Oil/Wood/Plant/Fungus 由其各自规则处理。
- 注意：`ra<3` 时 `degraded.ra` 计算下溢但不使用；`border` 为 Wall 不会熄灭（只有 Water 或寿命尽）。

## 8. Wood（7，`species.rs:680-754`）
- 寄存器：`rb` = 燃烧倒计时（0 未燃，90 点燃）；`ra` 透传为色相。
- 行为：见 `APPENDIX.md` §C.4：`rb>1` 递减 + 每 4 tick 在空位生火 `ra=30+rand_int(60)`；遇水 `ra=50,rb=0` 并 `set_fluid{d:220}`；`rb==1` → Empty。
- 测试：点燃 Wood → 约 90 tick 烧尽并沿途生火；Wood 放水中被浇灭。
- 注意：优先级 bug `rb==0 && Fire || Lava`（686）；燃烧中 `ra` 不变。

## 9. Lava（8，`species.rs:632-678`）
- 行为：`set_fluid{dy:10,p:0,d:60}`；邻 Gas/Dust → 火 `ra=150+(dx+dy)*10`；邻水 → 自变 Stone `ra=150+(dx+dy)*10` 并消耗水；移动仅优先正下 → 斜下 `(dx,1)` → 侧 `(dx,0)`（比水慢，不能滑 2 格/无惯性）。
- 测试：Lava 与水接触 → 石 + 水消失；Lava 上方有 Gas → Gas 变火。

## 10. Ice（9，`species.rs:755-800`）
- 行为：`get_fluid().pressure>120 && rand_int(1)==0` → Water（恒真 bug）；邻 Fire/Lava → Water；邻 Water 且 `rand_int(100)<7` → 邻水变 Ice（蔓延）。
- 测试：Ice 邻接 Water 多帧后应看到缓慢结冰；Ice 邻 Fire 融化。
- 注意：`rand_int(1)==0` 恒真（762）；压力阈值口径见 `REPORT.md` §12-5。

## 11. Plant（11，`species.rs:802-928`）
- 寄存器：`ra` = 高度/能量（>50 向下生长）；`rb` = 燃烧倒计时（20 点燃）；`ra` 也作色相。
- 行为：邻 Wood → 以 `drift=(i%15)-7` 漂移的 `ra` 长到空位；`rand_int(100)>80` 且（邻水 或 邻菌且对面空/水/菌）→ 复制到 `(dx,dy)` 并清空 `(-dx,dy)`；燃烧 `rb>1` 递减并每 tick 在空位生火 `ra=20+rand_int(30)`，遇水 `ra=50,rb=0`；`rb==1` → Empty；`ra>50` 且 `(1,1)`/`(-1,1)` 非 Plant：若 `(0,1)` 空且 `random*random*100+ra>165` → 在 `(0,1)` 生成 `ra+rand_int(30)-20` 的 Plant；否则 `(0,1)` 非空 → `ra-1`。
- 测试：Seed 长成 Plant 后应向下方垂挂生长；火灾沿 Plant 链传播；邻水时蔓延。
- 注意：`set(-dx,dy,EMPTY)` 会清掉任意对侧元素。

## 12. Acid（12，`species.rs:1174-1216`）
- 寄存器：`ra` = 酸度（每次腐蚀 -60，`<80` 消失）。
- 行为：下落/横移；被堵时按 下→`(dx,0)`→`(-dx,0)`→上 找非 Wall/非 Acid 目标，腐蚀（自身 Empty，目标替换为 `degraded`）；`(0,-1)` 还要求非 Empty。
- 测试：Acid 倒向 Sand → Sand 消失（变 Empty）且 Acid 通常也消失；Acid 遇 Wall 不腐蚀。
- 注意：`ra<60` 时减 60 回绕成 196..255，不会消失（见 `REPORT.md` §12-8）；`ra ∈ [140,188]` 可腐蚀两次。

## 13. Stone（13，`species.rs:130-165`）
- 行为：若 `get(-1,-1)` 与 `get(1,-1)` 都是 Stone → 不动（拱形支撑）；否则 `pressure>120 && rand_int(1)==0` → Sand（保留 `ra`）；否则像沙一样下落/斜落/与流体交换。
- 测试：画一个“人”字拱 → 中间悬空石不落；竖直单列石 → 最下面的先落。
- 注意：支撑判定先于下落，所以两石上方都有石的格永远静态；压力阈值口径见 `REPORT.md` §12-5。

## 14. Dust（14，`species.rs:91-128`）
- 行为：`get_fluid().pressure>120` → 变 Fire `ra=150+ra/10` 并 `set_fluid{p:80,d:5}`；否则像沙（可浮在水上：与 Water 交换时 `set(0,0,nbr)` 即水上升）。
- 测试：Dust 落入水 → 浮在水面；旁边爆炸/高压 → 变火。
- 注意：UI 上 Dust 用彩虹渐变色（`ui.js:28-40`），`sand.glsl` 用 `g*2+t*0.0008` 循环色相。

## 15. Mite（15，`species.rs:1218-1294`）
- 寄存器：`ra` 朝向（<20 生效：dx=ra-1）；`rb` 跳跃高度（>10 上升并递减；2..10 下落并递减；<=1 不走）。
- 行为：见 `REPORT.md` §15(4)。三面被 Mite 围住则死；冰上且有横向空位会滑；吃 Plant/Wood/Seed/Dust 概率 20%；触火/熔岩/水/油即死（吃 Dust 时 80% 活/20% 同归于尽）。
- 测试：Mite 在沙地/木板上应蠕动前进；被火碰到消失；在冰面可滑动。

## 16. Oil（16，`species.rs:284-368`）
- 寄存器：`rb` = 燃烧倒计时（0 未燃，50 点燃；邻近燃烧的 Oil `rb∈(1,20)` 会连锁点燃）。
- 行为：见 `APPENDIX.md` §C.4；移动同液体（下→斜下→另一斜下→横移→反向横移）；`rb==1` 时写 `Empty` 但保留 `rb=90`（不可见残留）。
- 测试：Oil 上点燃 → 火焰蔓延、冒烟（`burns{d:180}`）并烧尽；Oil 遇水熄灭 `ra=50`。

## 17. Rocket（17，`species.rs:473-589`）
- 寄存器：`rb` = 目标物种 id（0 初始化、100 未定、否则物种值）；`ra` = 阶段（0 下落/1 点火/2 选向/>50 飞行，方向 `ra-100=join_dy_dx(dx,dy)`）。
- 伪代码：
  ```
  rb==0 → {ra:0, rb:100}; return
  if rb==100: sample = get(rand_vec()); if sample ∉ {Empty,Rocket,Wall,Cloner}: {ra:1, rb:sample.species}; return
  ra==0: gravity like sand
  ra==1: ra=2
  ra==2: (dx,dy)=rand_vec_8(); if get(dx,dy)!=Empty: (-dx,-dy); ra=100+join(dx,dy)
  ra>50: (dx,dy)=split(ra-100); if get(dx,dy*2) ∈ {Empty,Fire,Rocket}:
            self=Cell::new(target); set(0,dy,Cell::new(target))
            next = rand_int(100)%5==0 ? left(dx,dy) : (%5==1 ? right : (dx,dy))
            set(dx,dy*2, {ra:100+join(next)})
         else: self=Empty
  ```
- 测试：Rocket 落在 Sand 上 → 记 Sand；向上发射 → 沿途生成 Sand；撞墙 fizzle。
- 注意：`Cell::new` 用 JS random 赋 `ra`；`3..=50` 的 `ra` 无处理；`transmute(rb)` 未校验。

## 18. Fungus（18，`species.rs:1046-1172`）
- 寄存器：`ra` 能量/色相（>120 生长）；`rb` 燃烧倒计时（10 点燃）。
- 行为：邻格非空/非菌/非火/非冰时，向随机空位扩散（`ra` 漂移 ±7）；`i>9` 且 `(dx,dy)`、`(-dx,dy)`、`(dx,-dy)` 皆 Wood 且目标 `ra%4!=0` → 把目标木变菌；燃烧 `rb>1` 递减并每 tick 生火 `ra=10+rand_int(10)`，遇水 `ra=50,rb=0`；`rb==1` → Empty；`ra>120` 且随机方向空、左右非菌 → `random*random*100+ra>165` 时向空位生长（`ra - (15-rand_int(20))`）。
- 测试：Fungus 邻木 → 逐步把木替换成菌；生长成网状蔓延。

## 19. Seed（19，`species.rs:930-1044`）
- 寄存器：`rb` 0=下落，1..253=已扎根（能量）；`ra` 高度（>60 抽茎、>40 开花、≤40 繁殖）。
- 行为：见 `APPENDIX.md` §C.5。补充：叶/花阶段 `rb` 不递减；抽茎成功时原地变 `Plant{ra:80+rand_int(30), rb:0}`，并在 `(dxr,-1)` 生成新 `Seed`（保留 rb）；抽茎被堵则原地消失；开花要求左右至少一侧为空；繁殖在邻水时 `set(dx,dy,Cell::new(Seed))`。
- 测试：Seed 落沙上 → 抽茎成 Plant 并向上伸；`ra` 降到 40 以下且邻水 → 产生新 Seed。
- 注意：扎根判定只采样随机方向 `(dxf,1)`（`1/3` 概率正下、`2/3` 斜下），可能错过正下方肥沃物继续下落。

## 复刻对照测试最小集（建议 CI）

1. `sand_falls_one_cell_per_tick`（Sand）；
2. `water_levels_horizontally_symmetric`（Water 30 tick 后左右差 < 阈值）；
3. `fire_expires_without_fuel`（Fire 在 200 tick 内消失）；
4. `wood_burns_to_empty_after_rb_ticks`（Wood 着火后约 90 tick 变 Empty）；
5. `lava_plus_water_makes_stone_consumes_water`；
6. `ice_freezes_neighbor_water_eventually`；
7. `seed_on_sand_grows_into_plant`；
8. `rocket_copies_target_species`；
9. `clock_prevents_double_step_in_one_tick`（对移动格断言一帧只移 1 格）；
10. `save_load_roundtrip_preserves_ra_rb`（PNG 转置→逆变换→字节一致）。
