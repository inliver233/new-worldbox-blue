# Agent Note: 元素属性表 + 四阈值转换 + 概率门作为扩展与性能契约

Status: implemented

## Problem

The Powder Toy 有 195 个元素（`src/simulation/elements/meson.build:1-198`），从粉末、液体、气体、固体到能量粒子、电路元件、爆炸物、生命游戏、植物种子与火柴人。若每个元素都写一套完整的移动、热传导、相变、爆炸与渲染逻辑，引擎会被特例淹没，且每帧对所有元素做精确计算会导致全局帧率崩溃。

需要同时满足三点：

1. 新增元素尽量是“填一张表 + 写一个可选函数”，不复制引擎代码；
2. 引擎主循环是统一、可预测、确定的顺序（见单线程模拟的决策），元素的物理差异用数据表达；
3. 热传导、点燃、腐蚀这类“慢过程”不能每帧对每个粒子做精确判定。

## Decision

元素是 `Element` 表中的一行；引擎只实现少数通用机制（运动、相变、爆炸），其余差异由字段、位标志、函数指针与**随机采样概率**表达。

**元素表（数据驱动）**：

- 每个元素一个 `src/simulation/elements/XXX.cpp`，实现 `void Element::Element_XXX()` 给 `Element` 的字段赋值并设置钩子（模板见 `WATR.cpp:5-47`、`DUST.cpp:3-45`、`FIRE.cpp:9-54`）。
- 字段分为：物理系数（`Advection/AirDrag/AirLoss/Loss/Collision/Gravity/NewtonianGravity/Diffusion/HotAir` 与 `Falldown`）、反应属性（`Flammable/Explosive/Meltable/Hardness/PhotonReflectWavelengths`）、热（`HeatConduct/HeatCapacity`）、状态位（`Properties` 的 `TYPE_*`/`PROP_*`）、携带位（`CarriesTypeIn`）、四组阈值与转换目标（`Low/High Pressure/Temperature` + `*Transition`）、7 个函数钩子（`Update/Graphics/Create/CreateAllowed/ChangeType/CtypeDraw/IconGenerator`）以及 `DefaultProperties`（`src/simulation/Element.h:15-85`、默认值 `src/simulation/Element.cpp:4-55`）。
- 构建期生成 `ElementNumbers.h`（`src/meson.build:208-219`），`GetElements()` 的 `DoOnce` 静态对象按 ID 顺序调用每个 `Element_XXX()`（`src/simulation/ElementClasses.cpp:4-20`）；新增元素 = 在 `simulation_elem_names` 末尾追加名字 + 新建一个 `.cpp`（`src/simulation/elements/meson.build:201-210`，ID 顺序即历史兼容顺序）。
- 半径 2 格的“是否能穿过/交换”规则由 `can_move[PT_NUM][PT_NUM]` 预计算表表达（`src/simulation/SimulationData.h:134`、`src/simulation/SimulationData.cpp:99-247`）；`eval_move` 只查表（`src/simulation/Simulation.cpp:1122`）。
- 反射表 `StructProperty{Name, Type, Offset}`（`src/simulation/StructProperty.h:12-36`）由 `Element::GetProperties()`（`src/simulation/Element.cpp:57-109`）与 `Particle::GetProperties()`（`src/simulation/Particle.cpp:5-24`）提供，供 Lua/属性工具/元素查找过滤器共用；Lua 还能替换 `Update/Graphics/Create` 为包装函数（`src/lua/LuaElements.cpp:403-470`）。

**通用运动（不写在元素里）**：`PlanMove → do_move/eval_move/can_move → MovementPhase` 根据 `Falldown` 三分支（0=气/固反弹、1=粉、2=液）与系数（`Advection/Loss/Collision/Diffusion/Gravity`）统一处理（`src/simulation/Simulation.cpp:2139-2252,2864-3345`）。

**四阈值通用相变**：`TransitionPhase` 用 `Low/High Temperature/Pressure` 与 `*Transition` 处理温度/压力/引力驱动的类型变化（`src/simulation/Simulation.cpp:2411-2862`）；`IPL/IPH/ITL/ITH` 是“永不触发”的哨兵，`NT=-1` 无转换、`ST=PT_NUM` 表示走元素特例代码（`src/simulation/TransitionConstants.h:4-13`）。沸点/凝点随压力修正 `-2.0f * pv[cell]`（`:2508-2516`）；`Explosive & 2 && pv > 2.5f` 直接引爆为 FIRE（`:2787-2794`）。

**概率门**：慢过程用 `RNG::chance(numerator, denominator)`（`next() % denominator < numerator`，`src/common/tpt-rand.cpp:44-49`）每帧采样：

- 热传导触发：`rng.chance(int(HeatConduct * gel_scale), 250)`（`src/simulation/Simulation.cpp:2449`），`HeatConduct=0` 是绝缘（`SimulationData::IsHeatInsulator`，`SimulationData.cpp:351-354`），GEL 用 `tmp*2.55f` 缩放（`Simulation.cpp:2422-2425`）；
- 被点燃：`rng.chance(elements[rt].Flammable + pv*10, 1000)`（`src/simulation/elements/FIRE.cpp:304-305`），在火源元素（FIRE/PLSM/LAVA/SPRK/PHOT 等）的 `Update` 里对 5×5 邻域扫描；
- 液态均衡：`water_equal_test && Falldown==2 && rng.chance(1, 200)`（`Simulation.cpp:3132-3136`，开关默认 0，`Simulation.h:159`）；
- 叠堆检查：`rng.chance(1, 10)`（`Simulation.cpp:3787`）；
- 元素私有反应同样带概率（如 `WATR + SALT` 1/50，`WATR.cpp:60-66`；`WATR + ROCK` 1/1000 蚀刻，`WATR.cpp:89-96`）。

**元素计数门控**：`elementCount[t]` 在 `create_part/kill_part/part_change_type` 中增量维护（`Simulation.cpp:1779,1817-1819,1972`），每 180 帧全量重数（`:3755-3757`）；`BeforeSim` 只在 `elementCount[PT_WIRE]>0`、`elementCount[PT_LIFE]>0`、`elementCount[PT_LOVE/PT_LOLZ]>0`、`emp_trigger_count` 时运行对应系统（`:3793-3922`）。

## Alternatives considered

- **把所有元素行为写在中心化的 switch / 脚本 DSL 里**：DSL 对玩家更友好、无需编译；但 195 个元素有大量需要访问 `pmap`、邻居、速度与状态字段的复杂逻辑（如 LAVA 高压变质出矿 `FIRE.cpp:101-160`、SPRK 按 ctype 分派元件 `SPRK.cpp:88+`），DSL 表达力与性能都不如原生 C++ 回调；项目选择“C++ 回调 + 数据表”， تنها Lua 作为运行时覆盖层（`LuaElements.cpp:403-470`）`[自述：Half-方案由 Lua 覆盖补足]`。
- **对热传导/点燃做精确速率（每个粒子每帧按导热系数做确定性的能量通量）**：更“物理”、每步可解析；但需要对每个粒子做浮点通量计算与邻居能量守恒维护，成本高且在 60Hz 的粒子数量级下难以稳定。概率门把 `HeatConduct` 变成“每帧传导概率”，一次随机数抽签即可跳过绝大多数粒子，代价是统计性而非精确。
- **把每种元素的“特殊转换”全部写成阈值表而不保留 `ST`**：表最干净；但 ICEI 解冻回 `ctype`、LAVA 冷却回 `ctype`、BRMT(TUNG)/CRMC 压力相关熔点、RIME 变 ACID 等需要读写额外字段，无法用四元组表达。保留 `ST` 分支是现实妥协（`Simulation.cpp:2520-2665`）。
- **完全取消 `legacy_enable` 旧规则**：会减少约一半的相变/反应维护面；但大量旧存档依赖旧规则（`GameSave.cpp` 的 `legacyEnable`），作者选择保留双轨而不是提供规则版本迁移（见“不要照抄”的教训）。

## Consequences

- **收益**：
  - 新元素主要落在单个 `.cpp` 文件；`FIRE/WATR/DUST/GAS/OIL` 等文件都只有 40–426 行（STKM/PIPE/PLNT 等复杂元素除外）。
  - 通用相变覆盖了绝大多数“温度/压力变化 → 变另一种物质”的需求；`enable` 的 Lua 覆盖让 Mod 可以不编译 C++ 改元素属性与回调。
  - 概率门让热传导、点燃、腐蚀等慢过程的平均成本与“命中事件率”成正比；`elementCount` 门控让空系统零成本。
  - 反射表让 Lua、属性工具、元素查找过滤器共享字段定义，并支持旧字段别名（`pavg0→tmp3`、`pavg1→tmp4`、`dcolor→dcolour`，`Particle.cpp:26-34`）。
- **代价与已知上限**：
  - **跨元素反应散落**：`FIRE.cpp:165-320` 硬编码了 THRM/COAL/BCOL/QRTZ/CLST/O2/SLCN/METL/BMTL/NSCN/PSCN/SALT/LITH/HEAC/ROCK/GOLD/GLAS 等二十多种元素的反应；`SPRK.cpp:88-150` 的 `switch(ct)` 与 `Simulation.cpp:1219-1461` 的 `try_move` 也内置大量特殊组合。新增元素若与这些已有元素交互，往往需要修改既有文件而非只写新文件 `[归纳]`。
  - **字段复用无 schema**：`tmp/tmp2/tmp3/tmp4/ctype/life` 在几十种元素里各有语义（PLNT 基因、FIGH 索引、PIPE 内容物、旧存档压力兼容 `PressureInTmp3`），没有类型检查；新元素容易冲突（见 REPORT §12.2）。
  - **概率门依赖 RNG 消费顺序**：改动任何一处 `rng.chance` 的调用次数或元素遍历顺序都会改变后续随机结果；确定性靠保存 RNG 状态而非“无随机”。
  - **等温化非严格守恒**：8 邻域加权平均后把粒子与所有参与邻居的 `temp` 都赋为同一个 `pt`（`Simulation.cpp:2494-2506`），热容不等时总热能会变化 `[归纳]`；重访信号：若要求严格热力学守恒，应改为成对通量或能量变量形式。
  - 若 `HeatConduct` 过低，相变块几乎不触发，表现为“温度卡死” `[推断]`；重访信号：玩家/测试抱怨某种物质“永远烧不开”，应检查其 `HeatConduct` 与温度阈值。

## Verification

- 元素表与默认值：`src/simulation/Element.h:15-85`、`src/simulation/Element.cpp:4-55,57-109`。
- 注册链：`src/simulation/elements/meson.build:1-210`、`src/meson.build:208-219`、`src/simulation/ElementClasses.cpp:4-20`。
- 通用运动/相变：`src/simulation/Simulation.cpp:2139-2252,2411-2862,2864-3345`。
- 概率门与阈值哨兵：`src/simulation/Simulation.cpp:2422-2425,2449,2508-2516,2787-2794,2800-2859,3132-3136,3787`；`src/simulation/elements/FIRE.cpp:304-317`；`src/simulation/TransitionConstants.h:4-13`；`src/common/tpt-rand.cpp:44-49`。
- 元素计数门控：`src/simulation/Simulation.cpp:3755-3757,3793-3922`。
- 预计算表：`src/simulation/SimulationData.cpp:99-247`、`src/simulation/Simulation.cpp:1122`。
- Lua 覆盖：`src/lua/LuaElements.cpp:403-470`。
