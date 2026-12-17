# Agent Note: 按高程排序的单趟汇流 + 动态湖泊 + 河网分级生成地表水与河流

Status: implemented

## Problem

要从高程、岩性与气候自动生成可信的水系：降水在地表形成径流、下渗土壤、蒸发，沿坡面汇聚；洼地积水成湖并可溢出/合并；大河应能穿过干旱区；最终要得到河流、湖泊、湿地与流域拓扑供土壤、植被、文明使用。若用逐次迭代的水量松弛或完整流体模拟，在 100 万格上成本过高；若只按“最低邻居”画线，又会丢失湖、湿地与汇流面积。

## Decision

水文分四段串联，全部基于“按高程降序单趟 + 前沿多轮推进”，没有通用 PDE 求解器：

1. **初始水体**：`gen-initial-waterbodies.lua:34-37` 对非陆地格 BFS 成 `ocean`；`def-prelim-waterbodies.lua:3-15` 以 `tiles_count > 5000` 分 `ocean` / `saltwater_lake`，并建 `perimeter` 与 `lowest_shore_tile`（`hydrology/waterbody.lua:4-37`、`:86-133`）。
2. **单格水量平衡**（`hydrology/calculate-waterflow.lua:51-367`，入口 `cwf.run` `:489-517`）：按 `for_each_tile_by_elevation` 降序（`sote/libsote/world.lua:469-479`，排序用 `heap-sort.lua:111-160`）。输入为降水/积雪/融雪（冰盖暖季释放、`MONTH_OF_FIRST_MELT=3`、`SOIL_MOISTURE_MULTIPLIER=4`，`:31-32`）；陆地按下渗容量 `((sand*0.25+silt*0.75+clay*1)*min(depth,1000)/1000)*5000`（`:216-220`）与质地入渗权重更新土壤水，超出部分为地表水；蒸发 `sqrt(water)/humidity` 仅在 `water < 6000` 且温度 >0 时发生（`:290-301`），注释称大河水永不蒸发以保“Nile”；剩余水按 `(e_tile - e_nbr)/Σ` 分配给所有更低邻居（`:303-333`）。当前模式另做土壤水侧向再分配（`:423-486`）。
3. **动态湖泊**（`gen-dynamic-lakes.lua:317-405`）：局部高点（`find_start_tiles`，`:19-45`）出发，`water_flow_from_tile_to_tile`（`:47-145`）扣除蒸发后沿低邻分配，无低邻且非水体处建 `saltwater_lake`；`resize_lakes`（`:256-273`）用 `lake_divisor=20`（`:145`）调 `manage_expansion_and_drainage`（`:171-254`）：`volume=(最低岸高程-water_level)*size`，水量不足则抬高水位；够了之后按最低岸邻域决定——同水位水体 `merge_waterbodies`、存在更低格则转 `freshwater_lake` 且 `lake_open=true` 并排水、否则吞并岸格继续扩张。
4. **河网与湿地**（`gen-rivers.lua:517-537`，10 阶段）：河口候选=湖/海 perimeter 上 `water_movement >= 6000`（`:41-57`）→ 升序排序 → 从河口向上游 BFS 建盆地（`>2000` 且更高，`:59-102`）→ 源头（`>=6000` 且同水体无更高同级邻居）沿下游计 `fork_count`（`:145-211`）→ 按 `fork_count` 拆分独立 `river` 水体（`:270-315`）→ 冰下河删除（按冰厚分档权重占比 `>0.5`，`:319-351`）→ 连 `source`/`drain` 拓扑（`:353-439`）→ 湿地（非水体、`>2000`、≥3 个“水体或 >2000”邻居，`:448-515`）。
5. 生成期末 `recalc_waterflow` 再跑 `current/january/july` 三种模式（`world-generator.lua:150-159`），得到 `water_movement` 与 `soil_moisture`；流量分级阈值 100/500/2000/6000/15000/100000/1000000（`sote/libsote/world-loader.lua:21-38`）。

## Alternatives considered

- **在 tile 上做完整侵蚀-堆积迭代（原版 C++ 的水蚀世界生成路线）** — 最强理由：能生成真实的河谷、冲积扇与三角洲，地形与水文真正耦合。仓库中的证据（`gen-dynamic-lakes.lua` 末尾长注释）明确写道：“Now we want to generate a new rivergen model that doesn't actively generate erosion but which still determines sediment load… because erosion isn't going to be reshaping the land and mucking everything up, so we don't need all of the conditional checks to make sure water is going backwards”。否定原因：反复侵蚀需要多轮迭代且难收敛、耗时；Lua 侧改为“一次性汇流 + 基于流量场的泥沙搬运/冲积土模块”（`gen-sediment-load.lua`、`gen-alluvial-soils.lua`）。
- **用优先级洪水填充（Priority-Flood）一次性填洼** — 最强理由：比“多轮前沿推进 + 湖泊状态机”更成熟、有确定复杂度。仓库没有采用，也没有注释说明原因；`gen-dynamic-lakes.lua:19-45` 的起点选取与 `:171-254` 的“水位=最低岸高程、体积=高差×size”模型显然是作者手写的简化物理模型。属可替代实现，不影响外部契约。
- **只在运行时按需重算漫水/河流** — 最强理由：可支持玩家改地形后的动态水系。现实是水文全部在生成期完成，运行期 `world-loader` 仅搬运 `water_movement` 与冰（`sote/libsote/world-loader.lua:169-232`），个月度更新不含水文；运行期 `tile.january_waterflow/july_waterflow` 都被设为年平均（`:192-196`）。

## Consequences

- **收益**：无需迭代松弛即可得到河、湖、湿地与 `source/drain` 有向图；单趟汇流 O(N log N) 排序 + O(N×6)；湖泊可合并/排水；流量场同时驱动泥沙、冲积土、有机质与植被可利用水（`world-gen-utils.true_water_for_tile`，`:87-98`）；`waterbody` 有 id 回收池（`sote/libsote/world.lua:500-534`）避免无限增长。
- **代价与已知上限**：①阈值 2000/6000/15000 等全是抽象水量单位下的经验数，换单位即失效；②`is_land` 会被湖泊扩张改写，`true_elevation_for_waterflow` 却仍按旧高程+冰算，语义微妙；③`hydrology/open-issues.lua:10-29` 中 `add_sea_ice` 未实现、`current_saturation` 恒 0、`set_water_movement_for_lakes` 把先前算出的大湖水流清零；④湖泊/河流前沿轮数依赖地形，最长路径可能很多轮；⑤运行时丢掉了月度水流（只留年平均），生成期 `january/july` 结果未被搬运。
- **重访信号**：若要实现运行期“洪水/干旱/改河道”玩法，需要把月度 `water_movement` 与 `waterbody` 结构搬到运行时世界，并重写 `load_maps_from` 的 `tile.january_waterflow = tile.july_waterflow = water_movement` 简化。
