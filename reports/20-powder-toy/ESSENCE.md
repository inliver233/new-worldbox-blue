# 20-powder-toy 精华提炼卡（ESSENCE）

> 每条 5 个字段：机制（带锚点）→ 为什么有效 / 设计洞察 → 可迁移模式（数据结构 / 接口 / 伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。锚点均相对 `repos/20-powder-toy/`，已逐条对照源码；推断处标 `[推断]`/`[归纳]`。

## 精华 1：像素网格 + 粗格场的双网格分层（最值得抄）

- **机制**：个体与碰撞在 612×384 的像素网格（`RES`、`NPART=235,008`）；需要邻域模板的连续场在 153×96 粗格（`CELL=4`，`NCELL=14,688`）：`vx/vy/pv/hv`（`Simulation.h:100-103`）、`bmap/emap`（`:105-106`）、`fvx/fvy`（`:146-147`）与引力的 `gravIn/gravOut`。粒子每帧只读所在粗格：`vx[cell] = vx[cell]*AirLoss + AirDrag*parts[i].vx`，`parts[i].vx += Advection*vx[cell] + pGravX`（`Simulation.cpp:2341-2342,2366-2367`）。注释写明 "CELL, the size of the pressure, gravity, and wall maps. Larger than 1 to prevent extreme lag"（`SimulationConfig.h:10-11`）。
- **为什么有效 / 设计洞察**：全局扩散/平流/压力求解的复杂度是 O(N_cells × stencil)，放到 1/16 格子上直接把成本降一个数量级；同时粒子只需要一次整数除法 `x/CELL` 就能采样风/温/压；4×4 粗格还天然成为墙与背景场可视化的粒度。粗格与像素的映射固定，不需要插值（最近格采样），牺牲空间精度换实时性。
- **可迁移模式**：
  ```
  constexpr int CELL = 4;
  struct Field { std::array<float, XCELLS*YCELLS> vx, vy, pv, hv; };
  // 每帧：solveField(field, walls)   // 3x3 stencil，双缓冲
  // 每个实体：int cx = x / CELL, cy = y / CELL; v += advection * field.vx[cy][cx];
  ```
- **适用边界与代价**：粗格场无法表达小于 4 像素的细节（沙粒级风向/温度梯度被抹平）；粒子移动快时采样会“跳格”`[归纳]`。若模拟格与渲染格比例更大（如 1/8），精度损失更明显；TPT 通过 `kernel` 平滑 + 远距平流弥补粗网格的数值耗散。
- **对自研 WorldBox-like 的落点**：把“温度、风/洋流、湿度、魔力/污染、疾病”等环境变量全部放粗格（16px 或 32px 区块），每帧先算场；实体/地块/居民每帧采样场值驱动反应、移动与状态；渲染背景直接放大粗格色块（如 `Renderer::RenderBackground → draw_air`，`Renderer.cpp:19-22`）。

## 精华 2：定长 56 字节 `Particle` + 侵入式空闲链表 + 打包位置图

- **机制**：`Particle` 固定 14 个 4 字节字段（`Particle.h:5-22`），`Parts::data` 为 `std::array<Particle, NPART>`（`Simulation.h:43`）。空闲槽的 `life` 存下一个空闲下标，`pfree` 指向链头（`Simulation.cpp:1785-1790`）；`Alloc()` 先弹空闲链，否则 `active++`（`1995-2010`）；`Flatten()` 每帧把非空粒子向左压实并重建空闲链（`3423-3441`）。位置图 `pmap[y][x] = (id<<9)|(type&511)`，`photons` 另存能量粒子（`ElementDefs.h:66-85`、`Simulation.cpp:3358-3384`）。
- **为什么有效 / 设计洞察**：遍历只扫 `[0, active)`，缓存命中率高、零分配、无指针；打包成 `int` 使“按位置取实体 + 类型”一次内存访问完成；`Flatten` 让“活粒子密集区”永远在数组前部，且空闲链走 `life` 不占额外内存。`RecalcFreeParticles` 每帧从 `parts` 重建 `pmap`，使位置图永远自洽，无需在每次移动中做复杂回滚（`move()` 仍维护）。
- **可迁移模式**：
  ```
  template<class T, int N> struct Pool {
      std::array<T, N> data; int active = 0, pfree = -1;
      int alloc() { if (pfree != -1) { int i = pfree; pfree = data[i].life; return i; }
                    return active < N ? active++ : -1; }
      void free(int i) { data[i].type = 0; data[i].life = pfree; pfree = i; }
      void flatten() { /* 压缩并重建空闲链 */ }
  };
  // locator: uint32_t pmap[H*W]; ID(r)=r>>9; TYP(r)=r&511;
  ```
- **适用边界与代价**：`Flatten` 后粒子下标改变，跨帧的实体引用不能存下标（TPT 只在帧内用下标，SOAP 链接在读档/粘贴后统一重映射，`Simulation.cpp:253-274`）；字段 `life` 兼作链表指针，若元素把 `life` 当其他含义需避开空闲语义（TPT 的 `Free` 会覆盖它）；固定上限 `NPART` 用满后 `create_part` 返回 -1（`MaxPartsReached`，`Simulation.h:80-83`）。
- **对自研 WorldBox-like 的落点**：底层像素/体素单元与“掉落物/粒子特效”用定长池；上层居民/建筑等长期实体用带代际的句柄（`{index, generation}`）而不是裸下标，避免压缩/复用后悬垂引用。

## 精华 3：顺序固定的一帧流水线（场 → 位置图 → 全局系统 → 逐粒子三阶段）

- **机制**：`BeforeSim` 固定顺序：`air->update_air()` → `update_airh()` → `DispatchNewtonianGravity()` → `RecalcFreeParticles()` → 派生 `blockair` → `CheckStacking()`（1/10 概率）→ LOVE/LOLZ/WIRE/PPIP/GoL/wireless（`Simulation.cpp:3727-3912`）；随后 `UpdateParticles` 对每个粒子：越界/墙判定 → 风场反作用/HotAir → `GetNeighbourhood` → 速度 `Loss/Advection/Diffusion` → `TransitionPhase` → 元素 `Update` → 可选 `legacyUpdate` → `MovementPhase`（`Simulation.cpp:2292-2409`）；`AfterSim` 做延迟 EMP 与 `frameCount++`（`3914-3926`）。
- **为什么有效 / 设计洞察**：所有系统单向依赖“上一帧或本帧更早的阶段”，没有环（除 FFT 延迟一帧），因此可以用单一顺序保证确定性、无需锁、易于复现与调试。相变先于 `Update` 且转换后 `continue`，避免同帧双重处理；空气先于粒子，使粒子读到本帧最新风场。
- **可迁移模式**：
  ```
  void step(World& w) {
      air.update(w); heat.update(w); gravity.exchange(w);     // 场
      rebuildLocators(w); deriveBlocking(w);                  // 索引/派生
      for (g : gatedSystems(w.counts)) g.run(w);              // 门控全局系统
      for (int i = 0; i < w.parts.active; ++i) {
          if (!precheck(w, i)) continue;
          recomputeVelocity(w, i);
          if (transition(w, i)) continue;
          if (updateHook(w, i)) continue;
          move(w, i);
      }
      w.frame++;
  }
  ```
- **适用边界与代价**：单线程吞吐受限（见精华 9、10）；顺序依赖意味着“同一帧里先处理者先动”，结果对粒子顺序/生成顺序敏感（`Simulation.cpp:1280` 注释 "probably particle order dependent"）；元素作者必须知道“相变后本帧不再 Update/移动”的契约。
- **对自研 WorldBox-like 的落点**：先把“每 tick 的阶段表”写成显式函数列表并配单元测试/哈希；等确定性验证后再把“可延迟的场”移到后台线程或 GPU，不要先并行化逐实体循环。

## 精华 4：四阈值相变表 + 概率门 + 元素私有邻域反应

- **机制**：`Element` 带 `LowPressure/HighPressure/LowTemperature/HighTemperature` 与四个 `*Transition` 目标（默认 `IPL/IPH/ITL/ITH` 与 `NT` 表示永不触发，`Element.cpp:39-46`、`TransitionConstants.h:4-13`）；通用相变在 `TransitionPhase` 里处理热传导（`rng.chance(HeatConduct*gel_scale, 250)`，`Simulation.cpp:2449`）、8 邻域热容加权等温化（`2463-2506`）、压力修正沸点（`ctemph -= 2.0f*pv`，`2511-2516`）、高/低温转换与 `ST` 特例（`2523-2671`）、`Explosive&2 && pv>2.5` 爆炸（`2787-2794`）、高/低压与高引力转换（`2800-2829`）。被点燃规则在火源元素的 `Update` 里：`rng.chance(Flammable + pv*10, 1000)`（`FIRE.cpp:304-317`）。更复杂的反应写在各元素的 `update()` 5×5 邻域循环（`FIRE.cpp:165-302`、`WATR.cpp:49-101`）。
- **为什么有效 / 设计洞察**：用“阈值 + 目标类型”覆盖 80% 的相变需求，新元素只需填表；热传导/点燃按概率采样而非每帧精确计算，把慢过程的平均成本压到“事件率”量级；`ST` 宏把少数需要读写额外状态的相变集中在一个 `if/else` 链，避免每个元素写一套温度判定。`HeatCapacity` 参与加权平均让比热不同的物质“拽”平均温度，近似热惯性。
- **可迁移模式**：
  ```
  struct Transition { float threshold; int target; }; // NT = 永不, ST = 特殊代码
  if (rngChance(el.heatConduct * gel, 250)) {
      float T = heatEquilibrium(parts[i], neighbours);     // ΣT·C / ΣC
      float boiling = T - 2.0f * pressure[cell];           // 压力修正
      if (boiling >= el.highTemp) changeType(i, el.highTrans);
  }
  ```
- **适用边界与代价**：等温化把 9 个格子都赋同一个 `T`（`Simulation.cpp:2502-2506`），在热容不等时**不严格守恒** `[归纳]`；概率门使物理结果带随机性、依赖 `rng` 消耗顺序；跨元素反应散落各处（见精华 12 警示）。`legacy_enable` 下还有一整套旧反应表（`Element.cpp:111-228`、`FIRE.cpp:326-403`）。
- **对自研 WorldBox-like 的落点**：把“温度/压力/湿度/魔力”做成统一的阈值转换表（物种 → 四种环境阈值 → 新物种/状态），并配“每帧采样概率”；特殊反应（瘟疫、净化、进化）用独立的数据表或处理器注册，而不是塞进通用相变。

## 精华 5：快照 + 差分撤销 + 哈希校验

- **机制**：`Snapshot` 保存完整模拟态（空气/热/粒子/重力/墙图/风扇/portal/无线/玩家/斗士/告示牌/`FrameCount`/`RngState`/`Authors`，`Snapshot.h:13-50`、`Editing.cpp:14-42`）；`SnapshotDelta` 对固定大小字段用 `HunkVector{offset, [[old,new]…]}`，对粒子用公共前缀的 14×`uint32_t` 逐属性 diff + 尾部 `extraPartsOld/New`，对小字段用 `SingleDiff`（`SnapshotDelta.cpp:5-75,182-293`）；`Snapshot::Hash()` 为 FNV-1a 32 位（`Snapshot.cpp:3-45`，经 `LuaSimulation.cpp:2010` 暴露给脚本）。`GameModel` 用 `std::deque<HistoryEntry> history` + `historyPosition` 管理，`HistoryPush` 把上一条快照折算为 delta（`GameModel.cpp:612-643`）；操作前打点发生在 `GameView::OnMouseDown` 的 `c->HistorySnapshot()`（`GameView.cpp:1188`）。
- **为什么有效 / 设计洞察**：沙盒每隔几秒就会改地形/造物，纯操作日志无法重放物理副作用，纯全量快照又太占内存；差分快照在“内存可控”与“状态完全一致”之间取平衡，且天然支持 `Forward/Restore` 双向与“撤销后重做回到当前态”（`beforeRestore`，`GameController.cpp:174-222`）。把 `RngState` 纳入快照意味着撤销后后续随机序列也能复原（真正的“时间倒流”）。
- **可迁移模式**：
  ```
  template<class T> struct Hunk { int offset; vector<pair<T,T>> diffs; };
  struct Delta { HunkVector<float> pressure, temp, ...; vector<Particle> extraOld, extraNew;
                 SingleDiff<uint64_t> frame; SingleDiff<Rng::State> rng; };
  Delta FromSnapshots(A, B);  // 连续不同段 → Hunk；粒子按公共前缀逐属性 diff
  Snapshot Forward(Delta, A); Snapshot Restore(Delta, B);
  ```
- **适用边界与代价**：差分构建与恢复都是 O(字段大小)，对 14,688 格 × 8 字段 + `active` 粒子每步做一次，撤销栈上限受 `undoHistoryLimit` 限制（`GameModel.cpp:645-654`）；快照不包含“牛顿引力是否启用”等模拟设置（`Editing.cpp:76-78` TODO）；`portalp`（3.62MB）等大字段也在快照里随之拷贝。`Hash()` 不覆盖 `signs/Authors`（`Snapshot.cpp:43`）。
- **对自研 WorldBox-like 的落点**：把“世界状态”拆成 `SimState`（可快照）与 `EditorState`（设置/工具/UI，变化少），对 `SimState` 做快照差分；任何影响模拟的开关要么进快照，要么在存档中显式版本化。提供 `hashWorld()` 供回放/多人对账。

## 精华 6：延迟一帧的异步全局求解器（FFT 牛顿引力）

- **机制**：`GravityImpl` 构造后按需 `Init()`：`blocks = CELLS*2 = 306×192`，`transSize = (306/2+1)*192 = 29,568`，`scaleFactor = -M_GRAV/(NCELL*4)`（`Fft.cpp:16-22`）；3 个 FFTW plan 做 r2c 与两个 c2r（`152-155`）；核 `kernelX[p] = scaleFactor*d.X/|d|³`（`174-175`）预先变换。工作线程 `Work()` 把粗格 `mass` 填入 2× 缓冲→前向 FFT→频域乘核→逆 FFT→写回 `gravOut.forceX/Y`（`102-134`）。`Exchange()` 先等上次完成、取回输出，再 `memcmp` 比较本次 `mass/mask` 与上次输入，不同才 `swap` 并 `Dispatch()`（`209-238`）；`Simulation::BeforeSim` 每帧派发后清零 `gravIn.mass`（`Simulation.cpp:3739-3744`）。
- **为什么有效 / 设计洞察**：把 O(N²) 的点质量引力变成 O(N log N) 的 FFT 卷积，并把整个计算移出主线程；由于引力场变化缓慢，一帧延迟几乎不可感知，作者用“双缓冲 + 上一帧结果”实现延迟隐藏。`memcmp` 跳过未变输入，使静态场景零成本。质量输入是瞬态（每帧清零），NGRV/PGRV 工具通过每帧写入 `±5*strength` 实现“短时引力井”（`src/simulation/simtools/NGRV.cpp:14-18`、`PGRV.cpp:14-18`），读档时 `hasGravityMaps` 可一次性灌入。
- **可迁移模式**：
  ```
  void exchange(Out& out, In& in, bool force) {
      wait(); swap(out, worker.out);              // 取上一帧结果
      if (force || memcmp(worker.in.mass, in.mass) != 0) {
          swap(in.mass, worker.in.mass);           // 提交本帧输入
          dispatch();                              // notify 工作线程
      }
  }
  ```
- **适用边界与代价**：首次 `Init()` 同步执行 FFTW 计划（`FFTW_MEASURE` 默认开），注释承认 "this takes a noticeable amount of time; TODO: hide the wait somehow"（`Fft.cpp:213-218`）；循环卷积仍有轻微 wrap-around（注释 `14-15`）；输入若每帧剧变（大量引力井同时变化）则每次都要 FFT；快照/存档需同时保存输入与输出（`Editing.cpp:33-36`、`Simulation.cpp:441-447`），恢复时要 `ResetNewtonianGravity` 并置 `gravForceRecalc=true`（`Simulation.cpp:3955-3967`）。
- **对自研 WorldBox-like 的落点**：把“气候/湿度/人口扩散/魔法流”等慢变量做成通用 `AsyncFieldSolver`（CPU FFT/多重网格/扩散迭代），结果延迟一帧或几帧；对静态部分用哈希/memcmp 跳过；初始化放到加载画面；快照同时保存 in/out/dirty。

## 精华 7：空气的五段式可压缩欧拉近似（散度→压力→梯度→速度→平滑+远距平流+涡量）

- **机制**（`Air.cpp:260-497`）：(1) 边界松弛 `Mix(edge, val, 0.8/0.9)`；(2) 墙邻速度清零；(3) 压力由速度散度更新：`pv = Mix(edge, pv, AIR_PLOSS) + (vx[x-1]-vx[x+1]+vy[y-1]-vy[y+1]) * AIR_TSTEPP * 0.5`；(4) 速度由压力梯度更新：`vx = Mix(edge, vx, AIR_VLOSS) + (pv[x-1]-pv[x+1]) * AIR_TSTEPV * 0.5`，墙前一面置零；(5) 3×3 高斯核平滑 → 远距平流（`advDistanceMult=0.7`，沿主方向逐格走查 `bmap_blockair` 遇墙截断，按 `AIR_VADV=0.3` 双线性混入）→ 涡量约束（`vorticityCoeff/5 * dwy/(norm+0.001)*w`）→ `WL_FAN` 墙注入 `fvx/fvy` → 钳制 ±256 → `airMode` 裁剪 → 双缓冲 `memcpy`。
- **为什么有效 / 设计洞察**：每步只做 3 遍 O(N_cells) 局部运算，却能产生像样的爆炸冲击波、风洞、对流与涡旋；远距平流用“一步回溯 + 插值”代替多次迭代，低成本弥补粗网格的数值耗散；涡量约束（`Air.cpp:47-62,442-451`）把小尺度旋涡重新注入，让烟/火看起来更自然；双缓冲让 stencil 读取一致的旧值。
- **可迁移模式**：
  ```
  // 气压—速度交错推进（半单位时间步）
  pv[y][x] = mix(edge, pv[y][x], 0.9999f) + div(v)[y][x] * 0.3f * 0.5f;
  v[y][x]  = mix(edge, v[y][x],  0.999f)  - grad(pv)[y][x] * 0.4f * 0.5f;
  v = blur3x3(v); applyUpwindAdvection(v, pv, 0.7, 0.3, walls); addVorticity(v, 0.1);
  clamp(v, pv, ±256); swap(buf, cur);
  ```
- **适用边界与代价**：粗格 4px 的分辨率导致风场是块状的、只适合“氛围/推动粒子/扬尘”；场景是 2D 可压缩近似而非严格 Navier-Stokes；`airMode` 提供关压力/关速度/全关/不更新四档，便于性能与玩法取舍（`SimulationSettings.h:11-19`）。
- **对自研 WorldBox-like 的落点**：如果要做“风推动云/雨/船/旗帜/火灾蔓延”，可直接迁移这套低成本的粗格气压-风速场；即便不做完整空气，也可只保留“标量势 + 梯度”的简化版（压力场驱动风向），并保留 `airMode` 式的开关供性能选项。

## 精华 8：环境热场 + Boussinesq 对流 + 粒子/粗格双向热交换

- **机制**：`aheat_enable` 时 `Air::update_airh()`（`Air.cpp:79-253`）先重置边界 `hv=ambientAirTemp`，对 `hv` 做 3×3 核扩散 + 远距平流（遇 `bmap_blockairh&0x8` 截断），再做浮力对流：`weight = (hv - ambientAirTemp)/10000`（上限 0.01），重力向量限幅到 0.1 倍后 `dv += weight*convGrav`（`214-236`）；默认 `AIRC_BOUSSINESQ`，另有 `AIRC_LEGACY` 与 `AIRC_NONE`（`SimulationSettings.h:21-27`）。粒子与空气的热交换在 `TransitionPhase`：`alpha = min(0.04f, 0.4f*hc)`，`T += alpha*(hv-T)/hc`，`hv -= alpha*(hv-T)`（`Simulation.cpp:2452-2461`）；`PROP_NOAMBHEAT` 互不传热；不在传导概率门内则不吸收环境热（`2740-2744`）。
- **为什么有效 / 设计洞察**：环境热是“全局缓慢”变量放粗格，粒子温度是“局部快速”变量放粒子；两者通过守恒松弛交换。Boussinesq 近似把密度变化只放在重力项（热空气密度小 → 受浮力逆重力），用一行线性权重就得到烟囱/热气流效果；对流受重力模式（径向/自定义/牛顿）影响，使火星/太空等场景也能有合理热对流。
- **可迁移模式**：
  ```
  hv_next = blur(hv) + upwindAdvection(hv, wind);
  float w = clamp((hv - ambient)/10000, -?, 0.01f);
  v += w * clampMagnitude(gravity(x,y), 0.1f);          // 浮力
  // 粒子-空气交换
  float alpha = min(0.04f, 0.4f * heatCapacity);
  T_part += alpha*(hv - T_part)/heatCapacity;  hv -= alpha*(hv - T_part);
  ```
- **适用边界与代价**：环境热默认关闭（`aheat_enable` 初始 0，`Simulation.h:112`），因为它对每粗格多做一遍 3×3+远距+对流，增加约 1 倍空气场成本 `[推断]`；在静止空气中无风时热传导仅靠粒子间 8 邻域等温化；`hv` 是相对 295.15K 的绝对温度，数值范围 0–9999 需防御次正规/极端值。
- **对自研 WorldBox-like 的落点**：可把“温度场”作为粗格环境层：季节/纬度/火山/火灾改变 `hv`，Boussinesq 式浮力驱动云与风；实体（生物/作物/建筑）通过 `heatCapacity` 与 `PROP_NOAMBHEAT` 式的“隔热”标志决定是否受环境温度影响；默认提供开关。

## 精华 9：概率门与计数门控（用随机采样代替精确每帧计算）

- **机制**：热传导 `rng.chance(HeatConduct*gel_scale, 250)`（`Simulation.cpp:2449`，`chance(n,d)` 即 `next()%d < n`，`tpt-rand.cpp:44-49`）；点燃 `rng.chance(Flammable + pv*10, 1000)`（`FIRE.cpp:304-305`）；叠堆检查 `rng.chance(1,10)`（`Simulation.cpp:3787`）；液态均衡 `chance(1,200)`（`3132`）；水+盐水 `chance(1,2000)`（`WATR.cpp:84`）；`elementCount[]` 门控 WIRE/LOVE/LOLZ/GoL/EMP/wireless（`Simulation.cpp:3793,3863,3894,3900,3918`），每 180 步全量重数（`3755`）。
- **为什么有效 / 设计洞察**：对“慢过程”（热扩散、反应概率∝接触面积/浓度/温度）用每次遍历的一次随机数抽签，平均每帧只执行“命中”的昂贵逻辑；`HeatConduct` 本身变成“每帧触发概率”而非导热系数，省去了为每个粒子维护能量通量；`elementCount` 让空系统零成本跳过全图扫描。代价是随机消耗与顺序敏感（确定性靠保存 RNG 状态维持）。
- **可迁移模式**：
  ```
  if (rng.chance(def.conductProb * scale, 250)) doHeatTransfer(id);
  if (counts[Element::Wire] > 0) updateAllWires();
  // 每 180 tick: recount();  // 增量计数纠错
  ```
- **适用边界与代价**：概率门让模拟的“物理速率”是统计平均，单步不可预测、不可用解析式调试；对需要严格守恒/精确速率的系统（如经济、人口增长）不适用；随机数消耗随元素类型/数量变化，会改变后续所有随机结果（改元素即改全局随机序列）。
- **对自研 WorldBox-like 的落点**：适合“火灾蔓延、疾病传播、腐蚀、扩散、天气粒子”等概率过程（每 tick 用 `chance(rate, N)`）；宏观确定性系统（人口、资源）仍用整数累加器；为脚本/回放保存 RNG 状态。

## 精华 10：渲染线程 + 只读模拟切片 + 图形缓存 + 位掩码像素模式

- **机制**：`RenderableSimulation` 只含渲染可见状态（`Simulation.h:86-116`），`Simulation` 在其上加私有状态；渲染线程在 `RendererThread()` 循环等 `rendererThreadOwnsRenderer`（`GameView.cpp:2735-2753`），主线程每帧 `DispatchRendererThread()`：`ren->ApplySettings(...); *rendererThreadSim = *sim; rendererThreadSim->useLuaCallbacks=false;`（`2818-2829`）；只有满足 `GetThreadedRendering() && !GetPaused() && !HaveSimGraphicsEventHandlers()` 才启用（`GameController.cpp:1790-1793`）。`Renderer::render_parts` 用 `graphicscache[t]` 缓存静态 `Graphics` 结果（`Renderer.cpp:330-362`），用 `pixel_mode` 位（`PMODE_*`/`FIRE_*`/`EFFECT_*`，`ElementGraphics.h:4-38`）组合效果；火焰按粗格累积 `fire_r/g/b`，`render_fire()` 用预计算 `fire_alpha` 扩散并衰减（`Renderer.cpp:1390-1428,1623-1641`）；SPARK/FLARE 受 `drawing_budget=1,000,000` 限制（`255,805,833,856`）。
- **为什么有效 / 设计洞察**：把“渲染可见状态”显式抽成基类，渲染线程只读切片拷贝即可并发；`graphicscache` 让无动态的元素每帧只做一次查表；位掩码让 195 个元素的视觉差异不需要 195 个分支；火焰累积图以粗格为单位，扩散/衰减成本与像素无关。
- **可迁移模式**：
  ```
  struct RenderView : public RenderWorldBase { /* 只读数组：parts, pmap, fields... */ };
  class World : public RenderView { /* + rng, ai, solvers, ... */ };
  void drawLoop() { waitPrev(); view = world; /* 拷贝切片 */ dispatch(); }
  ```
- **适用边界与代价**：每帧整份拷贝约 ≥2.2 MB（加 `active×56B` 粒子，`[推断]`，见 REPORT 8.2）；Lua 图形回调/暂停时退化为单线程渲染；`graphicscache` 只对“返回非 0”的静态 `Graphics` 有效，动态元素仍每帧回调；写入 `graphicscache` 与主线程改元素属性通过 `elementGraphicsMx` 读写锁串行化（`SimulationData.h:136-143`）。
- **对自研 WorldBox-like 的落点**：若世界规模中等（几万格 + 数百实体），可先做“渲染线程 + 只读副本”；规模大时改为“区块级脏拷贝/双缓冲”或把模拟放独立线程用三缓冲交换；无论哪种，都把“渲染可见态”定义成独立、可切片的数据结构。

## 精华 11：元素表 + `offsetof` 反射 + Lua 运行时覆盖钩子

- **机制**：`Element` 表字段（`Element.h:15-85`）由 195 个 `Element::Element_XXX()` 成员函数赋值（`elements/meson.build:1-210`、`ElementClasses.cpp:4-20`）；`Element::GetProperties()`/`Particle::GetProperties()` 用 `offsetof` 列出名称→类型→偏移并带 `Removed`/别名迁移（`Element.cpp:57-109`、`Particle.cpp:5-34`、`StructProperty.h:12-36`）；Lua `sim:element(id, table)` 按该表写回字段，可把 `Update/Graphics/Create` 换成包装函数（`LuaElements.cpp:403-470`），粒子属性 `partProperty` 同样按表读写（`LuaSimulation.cpp:416-477`）；渲染器 `FindingElement` 也靠同一张表过滤（`Renderer.cpp:500-518`）。
- **为什么有效 / 设计洞察**：一张表同时驱动 UI、脚本、属性工具、过滤器、存档迁移，减少“同一概念多处枚举”；元素扩展=加文件+列表登记，Lua 扩展=运行时换函数指针，无需重新编译；`StructProperty::Removed`/别名让脚本 API 兼容旧字段名（`pavg0/pavg1/dcolor`）。
- **可迁移模式**：
  ```
  #define F(name, type) { #name, FieldType::type, offsetof(Def, name) }
  static constexpr Field fields[] = { F(name, String), F(heatConduct, UChar), ... };
  template<class T> T get(void* obj, const Field& f) { return *(T*)((char*)obj + f.offset); }
  ```
- **适用边界与代价**：`offsetof` 反射要求字段是标准布局且类型安全靠约定；`tmp/tmp2/tmp3/tmp4` 的语义无法由反射表区分（见精华 13 警示）；Lua 修改元素定义会触发全局 `elementGraphicsMx` 锁与缓存失效（`useLuaCallbacks`），且在模拟中途被禁止 `[推断：AssertMutableToolsEvent]`。
- **对自研 WorldBox-like 的落点**：给“物种/建筑/物品/法术”定义统一 `Def` 表 + 字段反射，脚本/控制台/Mod 都通过字段名读写；给每个物种预留少量“私有参数”字段但要求声明注释；对旧字段保留 `Removed`/别名。

## 精华 12：两人共用的 Verlet 骨架角色 + 指令位（玩家与 AI 同一运动学）

- **机制**：STKM/STKM2/FIGH 头部是一个 `TYPE_ENERGY` 粒子，旁挂 `playerst`（`legs[4]/legsp[4]/accs[4]`、`downVec`、`comm`、`gaitState/gaitTimer`、`elem` 等，字段见 `Stickman.h:7-44`）。每帧 `Element_STKM_run_stickman` → `Element_STKM_interact`（感知/踩踏吸收/受伤）→ `Element_STKM_movement`：`dt=0.7` Verlet 积分（`STKM.cpp:112-117`），腿部 4 轮 `simAngle+simJoint` 约束（`603-618`），重力投影到 `downVec`，游泳/火箭靴/步态状态机（0/2 支撑、1/3 摆动、13 个 `paramsBest/Fast/Slow` 参数 PD 控制，`64-69,805-877`），`collide()` 逐像素线段碰撞 + 冰面滑移（`209-323`）；`comm` 位 1/2/4/8 由玩家键盘或 FIGH AI 写入（`FIGH.cpp:137-200`）。
- **为什么有效 / 设计洞察**：骨架 + 约束求解让火柴人在任意重力方向、斜坡、水中、可破坏地形上都能“自然”运动，且实现只有几百行；把“感知/决策”压缩成 4 个指令位，使玩家与 AI 共用同一物理层；FIGH 用理想距离 `cutoff` 公式 + `frustration` 计数器，以极低成本获得“会走位、会射击、会卡住后变招”的表现。
- **可迁移模式**：
  ```
  struct Agent { Vec2f nodes[4], prev[4], acc[4]; uint8_t cmd; int gait, gaitTimer; ElementId power; };
  // 每帧：感知（邻域伤害/可吸收元素）→ 写 cmd（玩家 / AI 启发式）→ Verlet + 约束 + 碰撞 → 回写位置
  ```
- **适用边界与代价**：无多步规划/寻路（复杂障碍会卡住，只能随机化）；`MAX_FIGHTERS=100` 硬上限；`legacy` 路径存在第二套约束（`simJointLegacy` 有符号错误被保留以兼容旧存档，`STKM.cpp:120-126` 注释直言 "incorrect … that's how legacy code does it"）；AI 的 `cutoff` 公式带主观性（注释 "completely bogus formula inspired by physics"，`FIGH.cpp:129`）。
- **对自研 WorldBox-like 的落点**：小规模角色/生物可用“少量物理节点 + 指令位 + 状态机”，玩家与 AI 写同一指令层；等文明/军队规模上百上千时，再把决策层换成效用/行为树/流场寻路，物理层不动。

## 精华 13：GoL 位打包邻域表（同格多规则多色元胞自动机）

- **机制**：`gol[YRES][XRES][5]`（4.7MB）每槽一个 `uint32_t`：bits 20..0 规则号（内置 0..23 映射到 `builtinGol` 的 21 位 ruleset：bits 0..8 存活掩码、9..16 出生掩码、17..20 状态数-2，`SimulationData.cpp:14-23`），bits 23..21 同种计数-1，bits 26..24 `yy&3`/`xx&3` 来源方向，bits 30..28 总邻居数-1（`Simulation.cpp:3485-3505`）。第一遍对每个活格把 8 邻域的计数器加 1 并登记/创建槽；第二遍对空格按 `begin` 掩码 + 多数决（`计数 >= majority`）选最小 `golnum` 出生并复制来源颜色，对活格按存活掩码/状态数递减 `tmp2`；第三遍删 `tmp2<=0`（`3526-3618`）。注释说明为何 5 槽足够：出现第 6 种时它最多 3 个，不可能赢多数决（`3507-3513`）。
- **为什么有效 / 设计洞察**：避免“每格存 8 邻居的类型数组”的内存爆炸；两个全图扫描 + 活格 8 邻域读写即可完成多规则多态判定的确定性同步更新；把“颜色基因”（`dcolour/tmp` 从来源邻居复制）内建，玩家可玩“彩色生命游戏”；`CGOL/GSPEED` 分频（`Simulation.h:142-143`、`Simulation.cpp:3894-3897`）支持慢速观察。
- **可迁移模式**：用 32 位槽把“类型 id + 计数 + 来源方向 + 总邻居”打包，先投票/计数再决策；用 `tmp2` 作为状态机倒计时实现多状态细胞；规则用位掩码（`stayMask << 0 | bornMask << 9`）编码。
- **适用边界与代价**：5 槽上限与“多数决出生”语义绑定；边界用 `XRES-2*CELL` 环形回绕（`3479-3480`）且`CELL` 边框不可用；`gol` 常驻 4.7MB 即使没有生命元素；`PT_LIFE` 每帧 `temp -= 50`（`Simulation.cpp:2748-2751`）是渲染特技而非物理。
- **对自研 WorldBox-like 的落点**：若要做“魔法阵/细胞自动机/规则驱动的地块演化”，可借这种位打包邻域表 + 规则位掩码 + 颜色继承；规则可用字符串 DSL 暴露给玩家（参考 `GOLString.cpp` 的 `ParseGOLString/SerialiseGOLRule`）。

## 精华 14：存档与迁移——OPS1 头 + bzip2(BSON) + 字段可选读取 + 元素 ID 重映射 + 版本补丁

- **机制**：`GameSave::Expand` 按魔数分派 `fuC/PSv`（旧）与 `OPS1`（`GameSave.cpp:206-238`）；OPS1 12 字节头：`'O','P','S','1'`、版本、`CELL`、`blockS.X/Y`、解压长度（`2732-2777`）；体为 bzip2 压缩的 BSON，字段包括 `parts/partsPos`（粒子流/位置差）、`wallMap/pressMap/vxMap/vyMap/ambientMap/blockAir/gravity/fanMap/soapLinks`、选项、`rngState`、`frameCount`、`signs`、`authors`（`readOPS` 用 `getAddressIfUser`/`copyIf*`，`629-655`）；读取时校验 `CELL`、尺寸与 200MB 上限（`567-587`）；`MapPalette()` 通过 `CarriesTypeIn` 重映射携带的子类型 ID 并记录 `MissingElements`（`180-204`）；旧版 STKM 风扇语义、`PressureInTmp3` 等由 `Simulation::Load` 做版本补丁（`Simulation.cpp:172-216,241-244`）；`ensureDeterminism` 强制写入压力/环境热与 `rngState`（`457-462`、`GameSave.cpp:2689-2695`）。
- **为什么有效 / 设计洞察**：头足够小可先验校验尺寸/版本，避免解压炸弹；BSON 的“用户自定义二进制 blob”很适合粒子与整图数组，其它字段用键值便于向后兼容；ID 重映射让元素列表可以增删而不破坏旧存档；`PSv` 解析与版本分支保证 77.0 时代的老档可读。`Snapshot`（内存撤销）与 `GameSave`（持久化）分离，前者求全求快、后者求稳求小。
- **可迁移模式**：
  ```
  [12-byte header: magic|ver|cell|blockW|blockH|rawLen][bzip2(bson)]
  read: check magic/ver/cell/bounds/rawLen<=limit; decompress; for each key: copyIfPresent(key, field);
  old version → patch semantics; element id → paletteLookup(id); missing → placeholder
  ```
- **适用边界与代价**：没有显式的逐字段 schema 版本，靠 `version` 分支与“缺字段=默认值”；新增字段忘记在 `serialiseOPS` 写出不会报错但会丢设置；`partsPos` 与 `soapLinks` 的编解码复杂（`GameSave.cpp:938-1074` 未逐行细读）；`ensureDeterminism` 只是标志，跨平台浮点差异仍可能破坏严格确定性 `[推断]`。
- **对自研 WorldBox-like 的落点**：存档 = 小头（魔数/版本/维度/压缩长度）+ 压缩键值块；字段一律“可选读取 + 默认值”；维护元素/物种 ID 映射表并显式处理缺失；关键模拟开关与 RNG 状态入档；保留旧版本解析器与迁移函数，而不是在热路径保留 legacy 分支。
