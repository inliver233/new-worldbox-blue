# 21-sandspiel 附录（APPENDIX）

> 配套 `REPORT.md`。锚点相对 `repos/21-sandspiel`（commit `9936e06`）。本附录 = A 核心数据结构字段表 / B 关键常量与参数表 / C 核心算法伪代码与公式 / D 端到端调用链 / E 证据锚点索引（≥30 条）/ F 术语与枚举速查 / G 未验证项与待核验清单。

## A. 核心数据结构字段表

### A.1 `Cell`（`crate/src/lib.rs:18-36`，4 字节）

| 字段 | 类型 | 宽度 | 语义 | 偏移 | GPU 通道 | 存档 |
|---|---|---:|---|---:|---|---|
| `species` | `Species`（`#[repr(u8)]`） | 1 B | 元素 id：0 Empty,1 Wall,2 Sand,3 Water,4 Gas,5 Cloner,6 Fire,7 Wood,8 Lava,9 Ice,11 Plant,12 Acid,13 Stone,14 Dust,15 Mite,16 Oil,17 Rocket,18 Fungus,19 Seed；10/20/21 留洞 | 0 | R | 保留 |
| `ra` | `u8` | 1 B | 寄存器 A：色相/能量/寿命/朝向/极性/阶段（按物种） | 1 | G | 保留 |
| `rb` | `u8` | 1 B | 寄存器 B：倒计时/质量/目标 id/跳跃高度/滑移惯性 | 2 | B | 保留 |
| `clock` | `u8` | 1 B | 写戳：`set` 置 `generation+1`；入口 `clock-generation==1` 跳过；`paint` 置 `generation`；存档写 255 | 3 | A | 丢弃（PNG 中恒 255） |

### A.2 `Wind`（`crate/src/lib.rs:18-26`，4 字节）

| 字段 | 类型 | 语义 | 偏移 | 通道 | 写入方 | 读取方 |
|---|---|---|---:|---|---|---|
| `dx` | `u8` | 速度纹理 x（网格 y 方向）；编码 `clamp(v,±250)/500+0.5` | 0 | R | GPU `velocityOut.glsl:8-15`；CPU `set_fluid` 写 burns | `gradientSubtract.glsl:24-26`（burns.xy → `velocity.yx += wind*-25`）；`blow_wind`：`wy=wind.dx-126` |
| `dy` | `u8` | 速度纹理 y（网格 x 方向） | 1 | G | 同上 | 同上；`blow_wind`：`wx=wind.dy-126` |
| `pressure` | `u8` | 压力编码（静压 0→约127/128；±250 限幅） | 2 | B | GPU `velocityOut`；CPU `set_fluid` 写 pressure 源 | 规则 `fluid.pressure > 120`（Dust/Stone/Ice）；`clear.glsl:8-11` 读 `.z*512` 平方做压力源 |
| `density` | `u8` | 烟/密度源（burns 中有效；winds 中由 velocityOut 输出 0） | 3 | A | CPU `set_fluid`（火 120、油 180、熔岩 60、木遇水 220 等） | `advection.glsl:13-18` 读 `.w` 加到烟密度（>0.99 归零） |

### A.3 `SandApi`（`crate/src/lib.rs:71-168`）

| 成员 | 类型/签名 | 语义 | 行号 |
|---|---|---|---|
| `x`,`y` | `i32` | 当前规则坐标 | 72-73 |
| `universe` | `&'a mut Universe` | 可变借用；规则可直接读 `universe.generation`（`species.rs:430`） | 74 |
| `get(dx,dy)` | `-> Cell` | `\|dx\|>2` 或 `\|dy\|>2` → panic `"oob set"`；世界外 → `Wall{clock:generation}` | 78-93 |
| `set(dx,dy,v)` | `()` | 越界静默丢弃；写入后 `clock=generation+1` | 94-108 |
| `get_fluid()` | `-> Wind` | 返回 `winds[idx]`（上帧 GPU 回写） | 109-113 |
| `set_fluid(v)` | `()` | 写 `burns[idx]`（本帧 CPU 源项） | 114-118 |
| `rand_int(n)` | `-> i32` | `SplitMix64.gen_range(0..n)` | 120-122 |
| `once_in(n)` | `-> bool` | `rand_int(n)==0` | 124-126 |
| `rand_dir()` | `-> i32` | `rand_int(1000)%3 - 1` ∈ {-1,0,1} | 127-130 |
| `rand_dir_2()` | `-> i32` | `rand_int(1000)%2==0 ? -1 : 1` | 131-138 |
| `rand_vec()` | `-> (i32,i32)` | `rand_int(2000)%9` → 9 方向（含 (0,0)，约 1/9） | 140-153 |
| `rand_vec_8()` | `-> (i32,i32)` | `rand_int(8)` → 8 方向均匀 | 155-167 |

### A.4 `Universe`（`crate/src/lib.rs:59-69`）

| 字段 | 类型 | 语义 | 行号 |
|---|---|---|---|
| `width`,`height` | `i32` | 网格尺寸（JS 固定 300） | 61-62 |
| `cells` | `Vec<Cell>` | 主网格 `x*height+y` | 63 |
| `undo_stack` | `VecDeque<Vec<Cell>>` | 快照栈，≤50 | 64 |
| `winds` | `Vec<Wind>` | GPU→CPU 风/压场 | 65 |
| `burns` | `Vec<Wind>` | CPU→GPU 源项 | 66 |
| `generation` | `u8` | 每 pass +1 | 67 |
| `rng` | `SplitMix64` | 固定种子 | 68, 322 |

### A.5 GPU 资源表（`js/fluid.js:300-381`）

| 资源 | 单元 | 格式（WebGL2） | 过滤 | 用途/备注 |
|---|---|---|---|---|
| `velocity` 双 | 0,1 | RG16F/RG/HALF_FLOAT | LINEAR/NEAREST | 速度场 |
| `density` 双 | 2,3 | RGBA16F/RGBA/HALF_FLOAT | LINEAR/NEAREST | 烟密度+颜色 |
| `divergence` | 4 | R16F/RED/HALF_FLOAT | NEAREST | 散度 |
| `curl` | 5 | R16F/RED/HALF_FLOAT | NEAREST | 涡度 |
| `pressure` 双 | 6,7 | R16F/RED/HALF_FLOAT | NEAREST | 压力 Jacobi |
| `burns` | 8 | 创建 RG16F/RG；上传用 RGBA/UNSIGNED_BYTE | LINEAR/NEAREST | CPU `Wind` 源项；格式不匹配风险 |
| `velocityOut` | 9 | RGBA/RGBA/UNSIGNED_BYTE | LINEAR/NEAREST | 回读打包 |
| `cells` | 10 | 创建 RG16F/RG；上传用 RGBA/UNSIGNED_BYTE | LINEAR/NEAREST | CPU `Cell` 字节 |
| PBO | — | `width*height*4` 字节 | — | WebGL2 非 iOS 异步回读 |

### A.6 数据库字段表（`sandspiel.postgres:1-86`）

| 表 | 字段 | 索引/约束 |
|---|---|---|
| `creations` | `id char(20)` PK、`ip inet`、`data_id char(32)`、`title varchar(220)`、`score integer`、`children integer`、`user_id char(32)`、`parent_id char(32)`、`timestamp timestamp`、`tsv tsvector` | id/ip/user_id/data_id/parent_id/timestamp/score 索引；`tsv_idx` GIN；触发器 `tsvectorupdate` |
| `votes` | `id char(20)`、`uid text` | 唯一 `(id,uid)` |
| `reports` | `id char(20)`、`ip inet`、`timestamp` | 唯一 `(id,ip)`；`id` 索引 |
| `bans` | `user_id char(32)`、`timestamp` | `user_id` 索引 |
| `rulings` | `id char(20) REFERENCES creations(id)`、`bad BOOLEAN` | 唯一 `(id)` |

## B. 关键常量与参数表

| 模块 | 常量/参数 | 数值 | 锚点 |
|---|---|---|---|
| 世界 | 宽×高 | 300×300 | `js/index.js:74`；`js/boot.js:11`；`js/benchmark.js:10` |
| 主循环 | 流体 dt 上限 | 0.016 s | `js/fluid.js:558` |
| 主循环 | FPS 窗口 / GA 采样 | 30 帧 / 600 | `js/fps.js:11,29-31,40` |
| 模拟 | generation 增量 | +1/pass，+2/tick | `crate/src/lib.rs:201,230` |
| 模拟 | 撤销上限 / 单快照 | 50 / 360,000 B | `lib.rs:64,288` |
| 模拟 | 邻域上限 | ±2 | `lib.rs:79,95` |
| 风 | 解码偏移 | 126 | `lib.rs:399-400` |
| 风 | 阈值 | Empty/Wall/Cloner 500；Stone/Wood 70；Plant/Lava/Ice 60；Fungus 54；Oil 50；Water/Acid/默认 40；Seed 35；Sand/Mite/Rocket 30；Dust 10；Fire/Gas 5 | `lib.rs:362-397` |
| 风 | 上托两格 | dy=-1 且 (dx,-2) 空且 8 种元素 | `lib.rs:416-428` |
| 画笔 | UI sizeMap | `[1,3,7,19,39]`（`ui.js:60`）；`app.js:13` 另份 `[2,5,10,18,30,45]` 未使用 | `js/components/ui.js:60`、`js/app.js:13` |
| 画笔 | 重复间隔 / 插值步长 / 上限 | 100 ms / `max(size/5,1)` / 1000 点 | `js/paint.js:39,94,101,110` |
| 画笔 | `ra` 初始 | `60+size+rand*30+|gen%127-60|` | `lib.rs:274-277` |
| 水 | 重掷 ra | `once_in(20)`；新 `ra=100+rand_int(50)` | `species.rs:176-179` |
| 水 | 滑移惯性 | 2 格 → `rb=6`；1 格 → `rb=3` | `species.rs:201,220` |
| 尘 | 压力阈值 / 爆炸 / 火寿命 | >120；`burns{pressure:80,density:5}`；`ra=150+ra/10` | `species.rs:95-111` |
| 石 | 压力阈值 / 变沙 | >120；Sand 保留 `ra` | `species.rs:136-147` |
| 冰 | 压力阈值 / 冻结概率 / 融化 | >120；`rand_int(100)<7`；遇火/熔岩变水 | `species.rs:762,788,777-787` |
| 木 | 点燃 / 生火周期 / 火 ra / 淬灭 | `rb=90`；`rb%4==0`；`30+rand_int(60)`；遇水 `ra=50` + `burns density=220` | `species.rs:686-753` |
| 油 | 点燃 / 冒烟 / 生火 / 冷却 | `rb=50`；`burns{dy:10,pressure:10,density:180}`；`rb%4!=0` 时 `ra=20+rand_int(30)`；遇水 `ra=50,rb=0` | `species.rs:290-347` |
| 火 | 寿命消耗 / 熄灭 / burns | `2+rand_dir()`（1–3）；`ra<5`；`{dy:150,pressure:1,density:120}`；点燃 Gas/Dust 时 `{pressure:80,density:40}`，新火 `ra=150+(dx+dy)*10` | `species.rs:591-630` |
| 熔岩 | burns / 水→石 / 火 | `{dy:10,pressure:0,density:60}`；`ra=150+(dx+dy)*10` | `species.rs:632-678` |
| 植物 | 木蔓延漂移 / 水菌蔓延 / 生长 / 燃烧 | `i%15-7`；`rand_int(100)>80`；`ra>50`、`rand*rand*100+ra>165`、`dec=rand_int(30)-20`；`rb=20`、火 `ra=20+rand_int(30)`、遇水 `ra=50` | `species.rs:802-928` |
| 种子 | 扎根能量 / 抽茎 / 开花 / 繁殖 | `rand_int(253)+1`；`ra>60`、`rand_int(100)>75`、`ra-rand_int(10)`、转 Plant `ra=80+rand_int(30)`；`ra>40`、`dec=9-rand_int(3)`、`rand*rand*100+ra>100`；`ra≤40` 遇水 | `species.rs:930-1044` |
| 菌 | 着火 / 生火 / 生长 / 啃木 | `rb=10`；`ra=10+rand_int(10)`；`ra>120`、`rand*rand*100+ra>165`、`dec=15-rand_int(20)`；`i>9` + 三面木 + 目标 `ra%4!=0` | `species.rs:1046-1172` |
| 酸 | 消耗 / 消失阈值 | `ra-=60`；`<80` → Empty | `species.rs:1174-1216` |
| 螨 | 采样 / 跳高 / 吃 / 转向 | `rand_int(1000)`、`i>800`；`rb=10+(i%10)`；若不 `i<6` 则重掷 `ra=1+ndx`（6% 保持）；三面 Mite 死 | `species.rs:1218-1294` |
| 克隆 | 邻域 / 克隆概率 / 新 ra | 3×3；`rand_int(100)>90`；`80+rand_int(30)+|gen%127-60|` | `species.rs:428-471` |
| 火箭 | 阶段 / 步长 / 转向 | `ra∈{0,1,2,>50}`；向前 `dy*2`；`rand_int(100)%5`：0 左/1 右/其余直行；默认 Sand | `species.rs:473-589` |
| 流体配置 | downsample/dissipation/pressure/iter/curl/splat | `0 / 0.98 / 0.99 / 0.8 / 25 / 15 / 0.005` | `js/fluid.js:50-58` |
| 流体编码 | 限幅/比例/偏移 | `±250`、`/500`、`+0.5` | `js/glsl/velocityOut.glsl:10-13` |
| 流体耦合 | 烟阈值 / 压力源 / 风力 / 阻尼 | `>0.99→0`；`z*512` 平方；`-25`；非 0/4/6 → `0.95`；`type 1,5 → 0` | `advection.glsl:14-16`、`clear.glsl:8-10`、`gradientSubtract.glsl:26-38` |
| 存档 | 限流/标题/内容 id | 本地 5 分钟 3 条；IP 40、用户 5；标题 200；`md5(cells)` 前 20 位 | `ui.js:213-222`、`index.ts:126,138-139,206-213` |
| 后端 | 举报限流 / 热词 | 同 IP 2 小时 100 次；最近 1000 条标题，`htcount>2` | `index.ts:702-714,840-865` |
| 后端 | DB 池 | `max: 1`；Cloud SQL socket；Secret Manager `PG_PASSWORD` | `index.ts:29-54` |

## C. 核心算法伪代码与公式

### C.1 `tick` 两遍 + 写戳

```
tick():
  // ① 风送 pass（固定 x 升序）
  for x in 0..W: for y in 0..H:
    c = cells[x*H+y]; w = winds[x*H+y]
    if c.clock.wrapping_sub(gen) == 1: continue
    if c.species == Empty: continue
    wx = w.dy - 126; wy = w.dx - 126
    t  = THRESHOLD[c.species]
    dx = (wx > t) - (wx < -t); dy = (wy > t) - (wy < -t)
    if (dx != 0 || dy != 0) and species_at(x+dx,y+dy) == Empty:
        set(x, y, EMPTY)
        if dy == -1 and species_at(x+dx, y-2) == Empty and c.species in LIFTABLE:
            dy = -2
        set(x+dx, y+dy, c)
  // ②
  gen = gen.wrapping_add(1)
  // ③ 规则 pass（x 方向随 gen 奇偶翻转）
  for i in 0..W:
    x = (gen % 2 == 0) ? W-1-i : i
    for y in 0..H:
      burns[x*H+y] = ZERO
      c = cells[x*H+y]
      if c.clock.wrapping_sub(gen) == 1: continue
      RULES[c.species](c, api(x,y))
  // ④
  gen = gen.wrapping_add(1)

set(x,y,c): cells[x*H+y] = c; cells[x*H+y].clock = gen.wrapping_add(1)
```

公式与不变量：
- 索引 `idx = x*H + y`；写戳 `clock = gen_当前 + 1`；跳过条件 `(clock - gen) mod 256 == 1`。
- 规则 pass 内，A 把副本写入尚未访问的 B（`set(B)`）后，B 的 `clock = gen+1`，B 被访问时差值 = 1 → 被跳过；同一 tick 不会再次执行 B 的规则。
- 风送 pass 被移动的格 `clock = G+1`，进入规则 pass 时 `gen = G+1`，差值 0 → 仍会执行一次规则。
- 未写入格在 `clock - gen` 随 pass 逐步减 1（mod 256）的过程中，每 256 pass（128 tick）会等于 1 一次 → 该 pass 误跳过[推断]。

### C.2 流体每帧管线（顺序/参数见 §B 与 REPORT §8.2）

```
dt = min((now - lastTime)/1000, 0.016)
velocity ← Advect(velocity, velocity, dt, dissipation=0.99)
upload burns, cells textures (RGBA8 ← WASM memory)
density  ← Advect(density, velocity, dt, dissipation=0.98, smoke += burns.w if <=0.99)
for pointer in pointers: if moved and selectedElement < 0: Splat(velocity, density)
curl     ← Curl(velocity)
velocity ← velocity + Vorticity(velocity, curl, dt, curl=15)
div      ← Divergence(velocity)
pressure ← PressureClear(pressure, value=0.8, source = (burns.z*512)^2)
repeat 25: pressure ← Jacobi(pressure, div)
velocityOut ← clamp((velocity.xy, pressure), ±250)/500 + 0.5
readPixels(velocityOut) → winds (PBO+fence async 或同步)
velocity ← velocity - ∇pressure + force(burns.xy, -25); solid mask from cells.r:
            type∈{1,5} → 0; type∈{0,4,6} → unchanged; else ×0.95
display(density) → fluid canvas
```

### C.3 水（opinion）规则伪代码

```
update_water(cell, api):
  dx = rand_dir()                     // -1/0/1
  if below(0,1) in {Empty, Oil}:
      swap(0,1); if once_in(20): ra = 100 + rand_int(50); return
  if (dx,1) in {Empty, Oil}: swap(dx,1); return
  if (-dx,1) == Empty: move(-dx,1); return
  dir = (ra % 2 == 0) ? +1 : -1
  if (dir,0)==Empty and (2*dir,0)==Empty:
      vacate_self(); set(2*dir, 0, {rb:6, ..cell})
      n = rand_vec_8(); if species(n)==Water and n.ra%2 != ra%2: set(n, {ra: ra, ..cell})
  elif (dir,0) in {Empty, Oil}:
      swap(dir,0, {rb:3, ..cell})
      n = rand_vec_8(); if species(n)==Water and n.ra%2 != ra%2: set(n, {ra: ra, ..cell})
  elif rb == 0 and (-dir,0)==Empty:
      ra = ra + dir                  // bump：翻转极性
  else:
      if rb != 0: rb = rb - 1
```

### C.4 燃烧链公式

```
wood:   ignite(rb==0 && Fire) or Lava → rb=90
        if rb>1: rb-=1; if rb%4==0 && nbr==Empty: set(nbr, Fire{ra=30..89})
                 if nbr==Water: set(self,{ra:50,rb:0}); set_fluid(density=220)
        else if rb==1: set(self, Empty)
oil:    ignite → rb=50; if rb>1: rb-=1; set_fluid(dy=10,p=10,d=180)
                                  if rb%4!=0 && nbr==Empty: set(nbr, Fire{ra=20..49})
        else if rb==1: set(self, Empty)
fire:   ra -= (2 + rand_dir())             // 1..3
        set_fluid(dy=150, pressure=1, density=120)
        nbr in {Gas,Dust} → set(nbr, Fire{ra=150+(dx+dy)*10}); set_fluid(p=80,d=40)
        if ra<5 or nbr==Water: self=Empty
        elif nbr==Empty: self=Empty; set(nbr, degraded)
        else: set(self, degraded)
```

### C.5 种子生长判定

```
seed(rb==0): 落到 (dxf,1) ∈ {Sand,Plant,Fungus} → rb = rand_int(253)+1（扎根）
seed(rb>0):
  if ra > 60:  // 抽茎
     if rand_int(100) > 75:
        if (dxr,-1) ∈ {Empty,Sand,Seed} and (±1,-1) 非 Plant:
            set((dxr,-1), Seed{ra - rand_int(10)}); self → Plant{ra=80+rand_int(30)}
        else self = Empty
  elif ra > 40:  // 开花
     if (m) ∈ {Empty,Plant} and (left 或 right)==Empty:
        if (rand()*rand()*100 + ra) > 100: set(m, Seed{ra - (9-rand_int(3))})
  else:  // ra <= 40 繁殖
     if nbr==Water: set(nbr, Cell::new(Seed))
```

## D. 端到端调用链（速查版）

| 步骤 | 调用/数据 | 位置 |
|---|---|---|
| 1 输入按下 | `mousedown` → `universe.push_undo()`、启动 100ms 重复、`paint(event)` | `js/paint.js:34-42` |
| 2 坐标/落笔 | `paint()` → `universe.paint(x,y,sizeMap[size],selectedElement)` | `js/paint.js:130-153` |
| 3 写 cells | `Universe::paint` 圆刷，写 `Cell{species,ra,rb,clock=gen}` | `crate/src/lib.rs:252-284` |
| 4 主循环 | `renderLoop`: `fps.render(); universe.tick(); fluid.update(); drawSand()` | `js/index.js:102-112` |
| 5 tick | 风送读 `winds` → 规则读写 `cells`、写 `burns` | `lib.rs:180-231` |
| 6 上传纹理 | `burnsData`/`cellsData` → `texImage2D` | `js/fluid.js:595-619` |
| 7 GPU 求解 | advection→curl→vorticity→divergence→clear→25×pressure→velocityOut→gradientSubtract→display | `js/fluid.js:663-867` |
| 8 回读 | `readPixels` (PBO+fence) → `winds`/`getBufferSubData` | `js/fluid.js:801-814` |
| 9 渲染 | `dataTexture({cells})` → `sand.glsl` → `sand-canvas` | `js/render.js:22-56`、`js/glsl/sand.glsl:19-137` |
| 10 上传 | `upload()`：snapshot + 转置 PNG（A=255）→ POST `/api/creations` | `js/components/ui.js:171-294` |
| 11 服务端 | 鉴权→词过滤→validateUpload→`md5(cells)`→限流→双 PNG 入 GCS→INSERT creations→children+1 | `functions/src/index.ts:115-295` |
| 12 加载 | `GET /creations/:id`→Storage 下载 `.data.png`→旋转/翻转→逐字节回填 `cells`→暂停 | `js/components/ui.js:326-409` |
| 13 Fork | 再次 Upload 时带 `parent_id=currentSubmission.data.id` | `js/components/ui.js:237-242` |
| 14 浏览 | `GET /creations?parent=<id>`、`fetchParent()`、`fetchChildren()` | `functions/src/index.ts:314-328`、`js/components/Post.js:27-61` |

## E. 证据锚点索引（逐条真实，≥30 条）

| # | 符号/主题 | 锚点 | 说明 |
|---:|---|---|---|
| 1 | `Wind` 结构 | `crate/src/lib.rs:18-26` | 4 字节 dx/dy/pressure/density |
| 2 | `Cell` 结构 | `crate/src/lib.rs:28-36` | 4 字节 species/ra/rb/clock |
| 3 | `Cell::new` JS random | `crate/src/lib.rs:39-46` | `js_sys::Math::random()` 赋 ra |
| 4 | `EMPTY_CELL` | `crate/src/lib.rs:52-57` | 全零常量 |
| 5 | `Universe` 字段 | `crate/src/lib.rs:59-69` | cells/undo_stack/winds/burns/generation/rng |
| 6 | `SandApi::get` 越界 Wall | `crate/src/lib.rs:78-93` | ±2 限制与 oob panic |
| 7 | `SandApi::set` 写戳 | `crate/src/lib.rs:94-108` | `clock = generation+1` |
| 8 | `get_fluid/set_fluid` | `crate/src/lib.rs:109-118` | 读 winds 写 burns |
| 9 | 随机辅助 | `crate/src/lib.rs:120-167` | rand_int/once_in/rand_dir/rand_vec |
| 10 | `Universe::tick` | `crate/src/lib.rs:180-231` | 两遍 pass、gen+2、奇偶扫描、清 burns |
| 11 | `Universe::paint` | `crate/src/lib.rs:252-284` | 圆刷、ra 公式、clock=generation |
| 12 | 撤销 | `crate/src/lib.rs:286-301` | clone/truncate(50)/pop |
| 13 | `Universe::new` | `crate/src/lib.rs:303-333` | 固定种子 0x734f6b89de5f83cc |
| 14 | `get_index` | `crate/src/lib.rs:338-340` | `x*height+y` |
| 15 | `blow_wind` | `crate/src/lib.rs:352-432` | 阈值表、-126 解码、上托 2 格、y=-1 清单 |
| 16 | `update_cell` clock 跳过 | `crate/src/lib.rs:433-439` | `clock - generation == 1` |
| 17 | `Species` 枚举 | `crate/src/species.rs:12-37` | 19 值 + 留洞 |
| 18 | `Species::update` 分派 | `crate/src/species.rs:39-67` | match 到 17 函数 |
| 19 | `update_sand` | `crate/src/species.rs:69-89` | 下落/斜落/密度交换 |
| 20 | `update_dust` | `crate/src/species.rs:91-128` | pressure>120 爆燃、burns{p:80,d:5} |
| 21 | `update_stone` 拱/压力 | `crate/src/species.rs:130-165` | 上左+上右皆石 return；rand_int(1)==0 |
| 22 | `update_water` | `crate/src/species.rs:167-282` | ra 极性、rb 6/3、opinion |
| 23 | `update_oil` | `crate/src/species.rs:284-368` | rb=50、生火、水冷 |
| 24 | `update_gas` | `crate/src/species.rs:370-413` | rb 分子数分裂/合并 |
| 25 | `update_cloner` transmute | `crate/src/species.rs:428-471` | `transmute(rb)`（429）、10% 克隆（454） |
| 26 | `update_rocket` | `crate/src/species.rs:473-589` | ra 阶段、transmute（492）、方向编码（554）、转向（570-575） |
| 27 | `update_fire` | `crate/src/species.rs:591-630` | ra 衰减、burns dy=150、点燃 Gas/Dust |
| 28 | `update_lava` | `crate/src/species.rs:632-678` | 水→Stone、burns d=60 |
| 29 | `update_wood` | `crate/src/species.rs:680-754` | rb=90、rb%4 生火、遇水 d=220 |
| 30 | `update_ice` | `crate/src/species.rs:755-800` | 高压化水（762）、7% 冻结（788） |
| 31 | `update_plant` | `crate/src/species.rs:802-928` | 木/水/菌蔓延、生长 165、燃烧 rb=20 |
| 32 | `update_seed` | `crate/src/species.rs:930-1044` | 扎根 253、抽茎/开花/繁殖 |
| 33 | `update_fungus` | `crate/src/species.rs:1046-1172` | 扩散、啃木、生长 165 |
| 34 | `update_acid` | `crate/src/species.rs:1174-1216` | ra-=60、腐蚀优先序 |
| 35 | `update_mite` | `crate/src/species.rs:1218-1294` | ra 朝向、rb 跳高、3×3 感知 |
| 36 | `adjacency_left/right` | `crate/src/utils.rs:3-28` | 八邻域环转向 |
| 37 | `join_dy_dx/split_dy_dx` | `crate/src/utils.rs:29-41` | 3×3 方向编码 |
| 38 | `renderLoop` | `js/index.js:102-112` | fps→tick→fluid→draw |
| 39 | `reset()` | `js/index.js:119-126` | 清流体 ×2 + universe.reset |
| 40 | Ctrl+Z | `js/index.js:128-133` | reset + pop_undo |
| 41 | 粘贴 SVG | `js/index.js:135-141` | `window.UI.loadSVG` |
| 42 | 画笔按下 | `js/paint.js:34-42` | push_undo + setInterval 100ms |
| 43 | 平滑插值 | `js/paint.js:92-119` | step=max(size/5,1)，≤1000 点 |
| 44 | 落笔调用 | `js/paint.js:130-153` | selectedElement<0 即 Wind；universe.paint |
| 45 | 流体配置 | `js/fluid.js:50-58` | 0/0.98/0.99/0.8/25/15/0.005 |
| 46 | WebGL 能力 | `js/fluid.js:81-193` | webgl2/1、格式回退、FBO 测试 |
| 47 | FBO 创建表 | `js/fluid.js:300-381` | velocity/density/…/burns/cells/velocityOut |
| 48 | WASM 三视图 | `js/fluid.js:478-494` | winds/burnsData/cellsData |
| 49 | 每帧 update | `js/fluid.js:544-868` | 13 步管线 |
| 50 | 上传 burns/cells | `js/fluid.js:595-619` | RGBA/UNSIGNED_BYTE |
| 51 | 烟注入平流 | `js/fluid.js:627-648` | uWind→density advection |
| 52 | splat 条件 | `js/fluid.js:653-659` | selectedElement<0 |
| 53 | 压力迭代 | `js/fluid.js:757-781` | 25 次 Jacobi |
| 54 | velocityOut + 回读 | `js/fluid.js:787-814` | PBO+fence/同步 |
| 55 | gradientSubtract pass | `js/fluid.js:822-851` | uWind/uPressure/uVelocity/uCells |
| 56 | display | `js/fluid.js:858-867` | blit(null) |
| 57 | splat 实现 | `js/fluid.js:870-904` | 高斯 splat、radius=(size+1)/600 |
| 58 | 指针事件 | `js/fluid.js:936-1004` | mousemove/touch、dx*10 |
| 59 | sand 渲染定义 | `js/render.js:10-61` | regl、全屏三角、data uniform 刷新 |
| 60 | snapshot | `js/render.js:64-72` | 150×150 isSnapshot |
| 61 | pallette | `js/render.js:74-100` | 离屏 readPixels 取色 |
| 62 | `rgbaToSpecies` | `js/convertSVG.js:3-79` | 灰阶特判 + 7×3 表 |
| 63 | `svgToImageData` | `js/convertSVG.js:81-132` | 300×300、旋转/翻转 |
| 64 | UI 上传 | `js/components/ui.js:171-212` | 转置 PNG、A=255 |
| 65 | UI 提交 | `js/components/ui.js:223-294` | POST api/creations、错误码文案 |
| 66 | UI loadSVG | `js/components/ui.js:296-324` | rgbaToSpecies、ra 随机 100..150 |
| 67 | UI load | `js/components/ui.js:326-409` | hash、GCS、旋转翻转、逐字节回填 |
| 68 | 元素按钮生成 | `js/components/ui.js:545-551` | `Object.keys(Species)` 过滤 |
| 69 | 尺寸表 | `js/components/ui.js:60`；`js/app.js:13` | 两份不一致 sizeMap |
| 70 | boot 沙丘/种子 | `js/boot.js:26-52` | sin 沙丘、sleep 16/180 |
| 71 | benchmark | `js/benchmark.js:32-104` | 50×20、cpu/fluid 分段 |
| 72 | fps 打点 | `js/fps.js:47-71` | 30 帧均值、<50/40/30/20 |
| 73 | advection 烟源 | `js/glsl/advection.glsl:12-19` | 0.99 阈值、dissipation |
| 74 | advection 手动过滤 | `js/glsl/advectionManualFilter.glsl:8-29` | bilerp |
| 75 | clear 压力源 | `js/glsl/clear.glsl:7-11` | z*512 平方 |
| 76 | curl / vorticity | `js/glsl/curl.glsl:9-15`；`js/glsl/vorticity.glsl:10-17` | 涡度与约束 |
| 77 | divergence / pressure | `js/glsl/divergence.glsl:12-35`；`js/glsl/pressure.glsl:10-22` | 散度、Jacobi |
| 78 | gradientSubtract | `js/glsl/gradientSubtract.glsl:17-40` | 风力-25、固体分类、0.95 阻尼 |
| 79 | velocityOut | `js/glsl/velocityOut.glsl:6-15` | ±250/500+0.5 |
| 80 | splat 着色器 | `js/glsl/splat.glsl:9-14` | exp(-dot(p,p)/radius) |
| 81 | display 着色器 | `js/glsl/display.glsl:5-12` | 反相暗色烟 |
| 82 | sand 着色器 | `js/glsl/sand.glsl:19-137` | 19 分支 HSV、snoise3/snoise2、快照 |
| 83 | sandVertex | `js/glsl/sandVertex.glsl:6-8` | 直通顶点 |
| 84 | baseVertex | `js/glsl/baseVertex.glsl:10-16` | vUv/vL/vR/vT/vB |
| 85 | 后端鉴权 | `functions/src/index.ts:64-111` | Bearer/cookie → verifyIdToken |
| 86 | 可选校验 | `functions/src/index.ts:15-27` | 默认 valid:true |
| 87 | 上传主流程 | `functions/src/index.ts:115-295` | 词过滤、md5、限流、双 PNG、INSERT、children |
| 88 | 内容寻址 | `functions/src/index.ts:138-139,194-199` | md5/20 位/202 |
| 89 | uploadPNG | `functions/src/index.ts:224-242` | base64→Buffer→GCS，`validation:"md5"` |
| 90 | 列表查询 | `functions/src/index.ts:299-489` | user/parent/title/d/score/toprecent；`return true;` 短路（463） |
| 91 | 详情 | `functions/src/index.ts:539-561` | 返回 `id: data.data_id`（32 位） |
| 92 | 投票 | `functions/src/index.ts:591-640` | votes 唯一 + score+1 |
| 93 | 举报/自动裁决 | `functions/src/index.ts:642-731` | report_reply、IP 2h 100 次 |
| 94 | 管理 judge/ban-ip | `functions/src/index.ts:733-836` | isAdmin、bans/ip_bans、rulings |
| 95 | trending | `functions/src/index.ts:840-865` | 正则 `#([^\s.?!]+)`、1000 条、>2 |
| 96 | admin 白名单 | `functions/src/admin.ts:1-12` | 可选 `admin-list` |
| 97 | 数据库 schema | `sandspiel.postgres:1-86` | creations/votes/reports/bans/rulings、tsv 触发器 |
| 98 | postgres 触发/索引 | `sandspiel.postgres:1-46` | tsv GIN、timestamp/score/id/ip/user_id/data_id/parent_id |
| 99 | 构建 configured | `webpack.config.js:16-19,70-72` | wasm-pack-plugin、asyncWebAssembly |
| 100 | README 目标 | `README.md:13-14,16-26,30-31` | 分享/Fork/可编程 API 愿景、构建、流体来源 |

## F. 术语与枚举速查

- **Sandspiel / sandtable**：项目名 / Rust 包名（`Cargo.toml:2`、`package.json:2`）。
- **Falling sand（落沙）**：元胞自动机子类型；本项目直接名 `README.md:9`。
- **Cell / Wind / SandApi / Universe**：见 A.1–A.4。
- **`ra` / `rb`**：通用寄存器 A/B（REPORT §3.3、§6.1）。
- **clock / generation**：写戳与扫描代数（§2.3）。
- **`winds` vs `burns`**：GPU→CPU 回写 vs CPU→GPU 源项（§6.2、§12-4）。
- **Species 枚举**：Empty=0, Wall=1, Sand=2, Water=3, Gas=4, Cloner=5, Fire=6, Wood=7, Lava=8, Ice=9, (Sink=10 留洞), Plant=11, Acid=12, Stone=13, Dust=14, Mite=15, Oil=16, Rocket=17, Fungus=18, Seed=19（`species.rs:12-37`）。
- **`join_dy_dx(dx,dy)`**：`(dx+1)*3+(dy+1)`，方向 0..8（`utils.rs:29-31`）。
- **FBO / DoubleFBO**：帧缓冲对象；双缓冲 `read/write/swap`（`fluid.js:419-436`）。
- **PBO**：`PIXEL_PACK_BUFFER`，回读中转（`fluid.js:455-463`）。
- **Jacobi 压力迭代**：`(L+R+B+T-div)*0.25`（`pressure.glsl:20`）。
- **半拉格朗日平流**：`coord = vUv - dt*velocity*texelSize`（`advection.glsl:12`）。
- **opinion（水极性）**：`ra%2` 水平倾向与邻水同化（`species.rs:193-234`）。
- **Fork / parent_id / data_id / publicId**：社区作品父子关系；32 位 md5 vs 20 位截断（§9.3）。
- **`pallette()`**：离屏取色生成 UI 调色板（`render.js:74-100`）。
- **`isSnapshot`**：快照渲染模式（白底、无抖动）（`sand.glsl:36-45,133-135`）。
- **`stopboot`**：中断初始地形动画的全局标志（`boot.js:39,49`、`ui.js:306,392`）。
- **compress / 压缩**：无；流体 `TEXTURE_DOWNSAMPLE` 属分辨率降采样（`fluid.js:198-200`）。

## G. 未验证项与待核验清单

1. [`fluid.js:595-619`] WebGL2 下 `RG16F` 纹理以 `RGBA/UNSIGNED_BYTE` 上传是否产生 `INVALID_OPERATION`；实际是否仍能更新 `burns`/`cells` 纹理。
2. [`velocityOut.glsl:8-15` + `species.rs:95,136,762`] 静压编码 0→0.5（≈127/128 字节）与规则 `>120` 绝对阈值是否导致 Dust/Stone/Ice 在无压时也触发；运行时 `winds.pressure` 直方图。
3. [`gradientSubtract.glsl:24-38`] `uWind`/`uCells` 在 RG16F 纹理中的通道采样与 `int(cell.r*255+0.1)` 的物种识别是否正确；风力轴向与 `blow_wind` 的 `-126` 解码是否闭环。
4. [`species.rs:1073-1074,1179-1183`] `ra` 为小值时的 u8 回绕是否在实际游玩/存档中出现。
5. [`benchmark.js:17`] `Species.Air` 为 `undefined` 时 `paint` 收到的 `species` 值与 `/bench` 页面是否报错。
6. [`index.js:102-112` + `ui.js:75`] 首帧 `fluid.update()`/`pointer` 事件在 `window.UI` 赋值前是否安全（React 挂载与 rAF 时序）。
7. [`lib.rs:279,434`] 存档加载后 `clock=255` 与 `generation` 初值下，是否出现 `clock-generation==1` 的误跳过；实际表现是否可见。
8. [`lib.rs:339` + `ui.js:372-375`] 转置/旋转不变式在第一轮与第二轮加载后是否保持（两次加载一个已保存世界是否像素一致）。
9. [`functions/src/index.ts:206-213`] 限流 SQL 的具体统计口径（当日还是历史计数、`userCountRows` 过滤条件）未逐行核对。
10. [`js/components/browse.js`, `Post.js:91-174`, `functions/migration.ts`] 未读代码中是否藏有与 id 20/32 位、删除、举报相关的额外逻辑。
11. [`fluid.js:1-21` + 上游 WebGL-Fluid-Simulation] 本仓库对原版求解器的具体改动清单（`velocityOut`、`uWind`/`uCells`、`clear` 压力源、`display` 等）未与上游逐行 diff。
12. [`fluid.js:801-814`] PBO 回读在 `reset()`、窗口尺寸变化（`initFramebuffers` 重建）或 WebGL 上下文丢失时的 fence/旧数据行为。
13. [`crate/Cargo.toml` 的 `getrandom`/`js` feature 与 `rand 0.8.3`] 在目标 wasm 构建中的随机源是否始终可用（未构建验证）。
