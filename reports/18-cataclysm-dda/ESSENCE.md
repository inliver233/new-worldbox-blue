# 18-cataclysm-dda 精华提炼卡（ESSENCE）

> 每条包含六要素：机制（带锚点）→ 设计洞察 → 可迁移模式/伪代码 → 适用边界与代价 → 对自研 WorldBox-like 的落点。共 18 条；所有行号来自 `repos/18-cataclysm-dda` 2026-12-17 快照。推断性判断已标 `[推断]`。

### 精华 1：submap—现实气泡—overmap 三层空间切片（最值得抄的架构决策）

- **机制**：固定尺度常量 `MAPSIZE=11, SEEX=12, MAX_VIEW_DISTANCE=60, OMAPX=180, OVERMAP_LAYERS=21`（`src/map_scale_constants.h:11-51`）。submap 是 12×12 的 SoA 数据块（`src/submap.h:62-72`），现实气泡 `map` 只在 11×11 个 submap 内逐格模拟（`src/map.cpp:915-1042`），`MAPBUFFER` 按需从磁盘 quad 文件读/写 submap（`src/mapbuffer.h:92`、`src/mapbuffer.cpp:233`），`overmap` 只保留 180×180 宏观层（`src/overmap.h:215-226`、`:674`）。
- **设计洞察**：游戏不需要“全世界同精度”。真正昂贵的模拟只发生在观察者附近，离屏必须能降为 OMT/代理粒度。用固定尺寸的层级切片，既让每层数据结构简单（没有动态开缝），又让加载/卸载退化为“搬边缘”而不是“重建世界”。
- **可迁移模式**：`World = map<sm_id, Submap>` + `Bubble = 固定的 11×11 sm 窗口` + `Overmap = 每 OMT 一条记录`；跨层由 `loadn/actualize` 与 `materialize/despawn` 两个显式闸门负责。
  ```
  on_move(delta_sm):
      for edge in new_edges(bubble, delta_sm): loadn(edge)   # 只补新边缘
      for old in leaving_edges: unload(old)                 # 写回 MAPBUFFER
      actualize(entered_subs)                               # 离线补算
  ```
- **边界与代价**：需要多套强类型坐标与大量转换；离线期间细节会降精度（`horde_entity::monster_data` 仅物化后存在，`src/horde_entity.h:18-45`）；写回与引用生命周期靠纪律（`src/mapbuffer.h:82-84` 警告删除在用 submap 会崩溃）。
- **自研落点**：WorldBox 式大地图应先定义 tile→chunk→region→world 四层与每层固定尺寸；玩家/神视角中心定义“活跃窗口”，窗口外只跑聚合规则；所有跨边界必须经 `stream_in/out` 与 `catch_up` 两个函数，禁止玩法代码直接操作离屏 tile。

### 精华 2：uniform submap 懒分配与 SoA 地形数组

- **机制**：`submap::m` 是 `unique_ptr<maptile_soa>`，修改非同质时才 `ensure_nonuniform()`（`src/submap.h:83-92`）；`is_uniform()` 为真则保存时跳过（`src/submap.h:293-295`）；`maptile_soa` 用 7 个并行数组存储 ter/furn/lum/itm/fld/trp/rad（`src/submap.h:62-72`）。
- **设计洞察**：绝大多数区域是单一地形（海洋、岩层、空地），为每个块预先分配物品 colony、字段列表与全部数组太浪费。用“模板地形 + 覆写层”表达稀疏差异，既是内存压缩，也是生成优化。
- **可迁移模式**：块 = `{uniform_ter, optional<Overrides>}`；读访问先判断 `m`，为空直接返回 `uniform_ter`；任何写操作先 copy-on-write 展开。
  ```
  get_ter(x,y): return m ? m->ter[idx] : uniform_ter
  set_ter(x,y,t): ensure_nonuniform(); m->ter[idx]=t
  save(sm): if sm.is_uniform(): return   # 不落盘，读时用 uniform_ter 重建
  ```
- **边界与代价**：写路径每处都要记得调用 `ensure_nonuniform`；存档读回必须知道如何重建 uniform 块；对随机生成的水域/地层非常有效，但对处处异质的地表收益小。
- **自研落点**：WorldBox 的海洋、沙漠、雪原与未探索区可先存“生物群系/地形模板 + 差异层”；所有 tile 写接口统一走 `set_tile()`，防止绕过懒分配。

### 精华 3：overmap 代理对象（horde_entity）+ 物化/反物化 + 分桶索引

- **机制**：`horde_entity` 只存 `destination`（`tripoint_abs_ms`）、`tracking_intensity`、`last_processed`、`moves`、`mtype_int_id` 与可选 `unique_ptr<monster> monster_data`（`src/horde_entity.h:18-45`）；`horde_map` 按活动性分四桶并以 `tripoint_om_sm` → `tripoint_abs_ms` 嵌套 `unordered_map`（`src/horde_map.h:39-51`）；`overmap::move_hordes` 每实体加 `moves`，取 `squares_closer_to` 候选中同 Z 可通行格，若候选在现实气泡内则 `g->place_critter_around` 物化并擦除代理，否则跨 overmap 移动时抽出节点重插（`src/overmap.cpp:1559-1658`）。
- **设计洞察**：离屏实体只需要“在哪、往哪、进度多少、大概是什么”；完整属性与背包只在进入玩家视野时才有意义。这是分层 LOD 的实体版。
- **可迁移模式**：宏观代理表按活跃度分桶，用粗粒度寻路与时间片推进；物化/反物化是仅有的两个转换点。
  ```
  macro_tick:
    for e in horde_map.active:
       e.moves += speed(e); if e.moves < 100: continue
       e.moves -= 100; cand = step_toward(e.destination, passable)
       if in_bubble(cand): world.spawn(full_entity(e, cand)); erase(e)
       else: move_proxy(e, cand)
  ```
- **边界与代价**：物化时丢失的状态无法恢复（物品、伤势、精确血量等）；`horde_map` 的绝对坐标键偏大（`src/horde_map.h:29-33` TODO）；`move_hordes` 缺节流、卡住处理与精细移动成本（`src/overmap.cpp:1560-1601` TODO）。[推断] 若离屏实体必须保留完整状态，应把“不可丢字段”压到代理上，或改为稀疏事件日志。
- **自研落点**：WorldBox 的军队、商队、怪物潮可用“军队代理（位置/目标/人数/兵种权重）+ 进入交互窗口时物化成具体单位”；代理表按是否活动分桶，避免每帧扫全表。

### 精华 4：以移动力为统一时间货币的回合计费与有界子循环

- **机制**：`do_turn.cpp` 每回合先 `calendar::turn += 1_turns`（`src/do_turn.cpp:554`），`time_duration` 以整数 turns 存储、`to_moves = turns*100`（`src/calendar.h:165-290`）；`Creature::process_turn` 加 `moves += get_speed()`（`src/creature.cpp:496-505`）。玩家活动 `based_on=TIME` 扣 `moves_left`，`based_on=SPEED` 由 actor 自行用移动点换进度（`src/activity_type.h`）。NPC 循环在 `moves>0` 且回合<10 时反复 `move()`，9 回合无进展记日志，10 回合 `reboot/昏迷`；怪物循环 `while(moves>0 && turns<10){plan(); move(); process_triggers();}`（`src/do_turn.cpp:278-328`、`:332-428`）。
- **设计洞察**：用“速度=每回合获得移动点，所有行动消耗移动点”统一了不同速度与不同耗时动作；同时用有界子循环防止单个高速实体在一帧内无限行动或死循环卡死主线程。
- **可迁移模式**：`energy += speed; while energy>0 && guard<10: spend(action_cost)`；每个活动有 `TIME/SPEED` 计费模式；超时未完成进降级分支。
  ```
  for c in creatures:
      c.energy += c.speed
      guard = 0
      while c.energy > 0 and guard < 10:
          act = c.choose_action(); c.energy -= act.cost(); c.apply(act); guard += 1
      if guard == 10: c.recover_from_overrun()
  ```
- **边界与代价**：10 回合/子循环上限是经验值，可能截断合法超高速连动；移动点单位（1/100 回合）与真实时间换算散落各处；`do_turn` 内多系统顺序耦合（先气味、再怪物、再玩家生理），跨系统依赖必须按固定顺序写死。
- **自研落点**：直接采用“回合=1 tick，移动力=速度点数”的调度；给 AI 子循环设强制 guard 与恢复到下回合；把动作按“耗时型/速度型”分类。WorldBox 若同时有神速单位与大量单位，必须设置每帧时间片预算而非无限运行时。

### 精华 5：多级脏标记 + generation 版本号 + 输入比对

- **机制**：`level_cache` 每层集中缓存 lm/sun_lm/sm/light_color/outside/floor/transparency/sight/seen/camera/visibility/map_memory/field 等（`src/level_cache.h:30-105`），并带脏位图与 `sight_revision/geometry_revision/field_revision/lightmap_generation/sun_revision/visibility_generation`（`src/level_cache.h:110-196`）。`map::build_map_cache`（`src/map_cache.cpp:209`）只在头像/相机输入变化时重算 FOV；动态光源重组后仅对光源集合变化的 Z 标脏光图；`update_visibility_cache` 用 generation 比对决定是否重算（`src/map_cache.cpp:82`）；缓存来自空闲池（`src/map_cache.cpp:55-67`）。
- **设计洞察**：不要用“每帧重建”或“细粒度事件补丁”二选一；用“粗粒度分区 + 输入哈希/generation 比对 + 复用池”可以在实现复杂度与性能之间取得稳定折中，并让每层独立失效。
- **可迁移模式**：
  ```
  if cache.inputs_gen != current_inputs_gen:
      cache.rebuild(); cache.inputs_gen = current_inputs_gen
  ```
  将“状态版本”分到几何、光照、视野、字段等独立 generation；只在变化时递增。
- **边界与代价**：任何修改地形的路径都必须标脏对应 generation，漏掉即出现幽灵视野/残影；每 Z 层的大数组常驻内存；`level_cache` 依赖 `memset` 可平凡拷贝（static_assert）来清空，对不可平凡类型不友好。
- **自研落点**：声网/热力/光照/视野/寻路缓存都可用“输入版本号比对 + 区域脏位图”；先在单线程里确保正确，再按需要把重建分帧。

### 精华 6：分块缓冲的光线投射 + 射线累计透明度衰减

- **机制**：`LIGHT_TRANSPARENCY_OPEN_AIR = 2.3/MAX_VIEW_DISTANCE`（`src/lightmap.h:45`）；`LIGHT_RANGE(b)=int(-log(LIGHT_AMBIENT_LOW/b)/LIGHT_TRANSPARENCY_OPEN_AIR)`（`src/lightmap.h:50-56`）；`apply_light_ray`（`src/lightmap.cpp:1843-1932`）沿射线累计透明度，按 `lm_val = luminance/(fastexp(transparency*distance)*distance)` 衰减，不透明格终止；`generate_lightmap`（`src/lightmap.cpp:581`）先把光源按 12×12 块缓冲再投射，注释给出 92,160→7,680 条射线的对比（`src/lightmap.cpp:864-865`），再 3×3 颜色模糊；`build_seen_cache`（`src/lightmap.cpp:1391`）跨 21 Z 做阴影投射。
- **设计洞察**：光源很多时，逐光源全距离投射会重复计算重叠区域。把空间分块后每块只追踪“对该块有贡献的光源”，或按块聚合再散射，是 CPU 端光照/视野的实用优化；同时把亮度衰减建模为沿路径乘透明度，自然支持墙体、烟雾与距离衰减。
- **可迁移模式**：
  ```
  for block in 12x12_blocks:
      sources = collect_sources_reaching(block)
      for ray in shadowcast(block, sources): accumulate_light(ray)
  ```
- **边界与代价**：仍是近似（块边界与颜色模糊）；每帧全层重建仍昂贵，需要与脏标记配合；`fastexp` 是性能近似；21 Z 全部投射在极端场景仍可能成为瓶颈。
- **自研落点**：WorldBox 式 2D 顶视优先用“块聚合 + 脏块重算 + 颜色模糊”；需要 3D 洞穴时可借鉴逐 Z 阴影投射，但应限制同时活跃 Z 层数量。

### 精华 7：按处理速度分桶并轮转的活动物品缓存

- **机制**：`active_item_cache` 用 `unordered_map<int, list<item_reference>> active_items` 按 `item::processing_speed()` 分桶（`src/active_item_cache.h:53-100`）；`item::processing_speed()` 对尸体/食物返回 600 回合、对激活/发光/湿润/链接等返回 1、其余 `NO_PROCESSING`（`src/item.cpp:4225-4241`）；`get_for_processing()` 每桶只取 `size()/speed` 向上取整的前若干条并轮转到队尾（`src/active_item_cache.cpp:115-142`）；`map::process_items` 先处理车辆，再处理 `submaps_with_active_items`（`src/map_items.cpp:1102-1270`）。
- **设计洞察**：全图数万物品每回合检查一次不现实。把“多久处理一次”编码进桶键，再让每次取 1/N 轮转，等于给每个物品一个确定性的时间片；600 回合一次的食物腐烂检查与 1 回合一次的激活物品各得其所。
- **可迁移模式**：
  ```
  bucket[speed].push(item_ref)
  k = ceil(len(bucket)/speed)
  for i in 1..k: ref = bucket.pop_front(); bucket.push_back(ref); process(ref)
  ```
- **边界与代价**：`processing_speed` 必须是常量，否则桶会失效（`src/active_item_cache.h:62` 注释）；`item_reference` 用 `safe_reference<item>` 与 `pocket_chain` 处理嵌套容器和删除失效（`src/active_item_cache.h:18-50`）；轮转意味着腐烂/充能精度是离散的。若物品状态变化改变速度，需要重插桶。
- **自研落点**：对地图上大量缓慢变化的实体（作物、建筑、尸体、冷却中的技能）建“按频率分桶的时间轮”，不要每帧遍历全部实体；WorldBox 的人口/军队低频率规则可用同一 `last_updated + interval` 时间轮。

### 精华 8：可序列化的轻量位置句柄与安全引用

- **机制**：`item_location`（`src/item_location.h:48-237`）是轻量可序列化句柄，`type` 枚举行（`src/item_location.h:51-59`）：character/map/vehicle/container/crafting_inventory；内部用 `shared_ptr<impl>` 保存定位信息，复制、移动、移除会使旧句柄失效；物品侧 `safe_reference<item>`（`src/item.h:242`）与 `safe_reference<vehicle>`（`src/item.h:1619`）用于缓存引用防悬空。`item` 本体把热字段放到 `cata::heap`，可选的 `craft_data_` 用 `value_ptr`（`src/item.h:3571-3702`）。
- **设计洞察**：角色、地图、载具、容器都可能持有物品；物品又会被移动、嵌套、销毁。用“路径式句柄 + 代际/安全引用”替代裸指针，是长生命周期沙盒里避免悬空与失效的关键；同时句柄可序列化，读档后能恢复。
- **可迁移模式**：`Handle = {Kind, owner_id, coord/container_path, version}`；访问必须 `resolve()` 返回 optional；缓存只存 handle 或 safe_reference，不存裸指针。
  ```
  resolve(h):
      if h.version != owner.version: return null
      return walk(owner, h.path)
  ```
- **边界与代价**：每次访问有一次间接寻址；路径需处理容器嵌套与移动；失效句柄的销毁与清理需调用者配合；`item` 的堆分配字段增加碎片与序列化复杂度。
- **自研落点**：WorldBox 的“选中单位/建筑/资源”可用可序列化 `EntityRef`；地图格上的对象列表用稳定 ID/槽位而不是指针；所有长期 AI 目标存 ID，每 tick 校验存在性。

### 精华 9：generic_factory 统一契约与 copy-from 延迟解析

- **机制**：`generic_factory<T>`（`src/generic_factory.h:139-584`）用 `vector<T> list` + `unordered_map<string_id<T>,int_id<T>> map` + `abstracts`；`string_id` 把 `_cid` 与 `version` 缓存在自身上，任何 `insert/finalize/reset` 递增版本使缓存失效（`src/generic_factory.h:151-182`、`:392-415`）；`handle_inheritance` 找不到 `copy-from` 来源时写 `deferred` 延迟重试（`src/generic_factory.h:245-286`）；`finalize` 处理延迟、清 abstracts、调用对象 `finalize`（`:418-429`）。字段读取通过 `mandatory/optional` 与 traits 自动支持 `extend/delete/relative/proportional`（`:948-1019`、`:1466-1726`）。
- **设计洞察**：数据类型上百、彼此交叉引用、模组还要覆盖与删除——把“ID 查找、继承、覆盖、延迟、校验”做成一个模板工厂，避免 N 套实现分叉；在 `string_id` 上内联缓存整数下标，是对热路径查找的精准优化。
- **可迁移模式**：
  ```
  load(jo):
      def = inherit(jo)            # copy-from 未就绪则 defer
      id = jo["id"]; insert(id, def) # 版本++
  finalize():
      retry deferred until stable or circular
      bump version; T::finalize() for all
  ```
- **边界与代价**：模板 trait 魔法让编译期错误难读；`version` 失效策略要求任何插入都递增，哪怕只是覆盖已有项；`deferred` 最坏会重复解析；`report_unvisited` 需要大量 `allow_omitted_members` 放行（`src/generic_factory.h:264`、`:802`）。
- **自研落点**：WorldBox 的种族、建筑、物品、事件、法术都可用同一 `Factory<T>`；若使用 C#/Rust，可用属性 + 注册表 + 解析后验证实现；务必在定义加载阶段就实现 `copy-from`/继承的延迟队列。

### 精华 10：BFS 目录加载顺序 + 两阶段模组交互 + 严格字段审计

- **机制**：`find_file_if_bfs`（`src/filesystem.cpp:321-365`）按目录深度 BFS、同层字典序枚举文件；`data/json/LOADING_ORDER.md` 明确根文件先于子目录，依赖深度编码在目录层级。`DynamicDataLoader::load_data_from_path` 用其加载目录（`src/init.cpp:523`），`load_object` 按 `"type"` 分派（`:151`），`load_deferred` 反复重试并检测循环依赖（`:186`）。模组先加载主数据再加载 `mod_interactions`（`src/game_io.cpp:507-545`、`src/init.cpp:553-624`）。`flexbuffer_json.cpp:249-285` 的 `report_unvisited` 用访问位图报告未读字段。
- **设计洞察**：加载顺序是隐式依赖图。与其要求作者手写 `depends_on`，不如用“目录层级 = 依赖层级”的单一约定，使代码简单、可预测；两阶段模组加载解决“模组要改别的模组内容”的鸡生蛋问题；未读字段审计把数据拼写与废弃字段问题变成启动错误。
- **可迁移模式**：`files = bfs_sorted(root)`；按类型注册 loader；`deferred` 队列；最终统一 finalize + check。对 Mod 溢写内容单独放 `compat/` 或 `interactions/` 并最后加载。
- **边界与代价**：目录深度约束不直观且难自动验证（只能靠 check 与文档）；`finalize_loaded_data` 的手工顺序列表容易漏；`report_unvisited` 需正确放行。
- **自研落点**：把数据目录按 `base/`、`overrides/`、`mods/<id>/`、`mods/<id>/interactions/` 分层；启动时打印每个文件的加载顺序与延迟队列长度；为数据定义编写“未访问字段”审计。

### 精华 11：activity_actor 多态长动作 + JSON 元数据 + 进度序列化

- **机制**：`activity_actor` 抽象 `start/do_turn/finish/canceled/clone/serialize/deserialize`（`src/activity_actor.h:18-162`）；`player_activity` 只包 `type/actor/moves_total/moves_left/flags` 等（`src/player_activity.h:33-88`）；`activity_type` 由 JSON 定义计费方式 TIME/SPEED/NEITHER、可中断、多动作等（`src/activity_type.h`）；`player_activity::do_turn` 先公共处理再 `actor->do_turn`（`src/player_activity.cpp:206`）；`Character::process_activity` 在剩余移动力内循环推进（`src/character.cpp:5435`）；子类通过 `deserialize_functions` 表恢复（`src/activity_actor.cpp:15905`、`:16061`）；`craft_activity_actor::do_turn` 用 `item_counter`（1e7）缓存进度并逐步切换（`:7043`）。
- **设计洞察**：长动作的公共状态（进度、类型、中断）与具体逻辑（做什么、消耗什么、何时完成）必须分开；把“中断后恢复”与“读档恢复”统一到同一个对象生命周期的关键，是让每个动作子类自己负责有限字段的序列化与上下文重建。
- **可迁移模式**：`Activity = {meta, progress, impl}`；`impl` 多态；每 tick 调用 `impl.tick(progress, actor)`；完成走 `finish()`，取消走 `canceled()`；持久化只存 `meta + progress + impl.serialize()`。
- **边界与代价**：每个新动作都要加类与注册，旧 `player_activity` 字段与 `activity_handlers` 仍存在形成双轨；`item_counter` 精度与缓存上下文复杂度高；中断恢复需要仔细处理工具/材料变化（`can_resume_with`）。
- **自研落点**：WorldBox 的建筑、研究、单位训练、迁徙等长进程全部用 `Activity`；把进度与所需资源快照持久化；在开始与每步结束各做一次前置条件检查。

### 精华 12：分层 OR 需求模型 + 步骤化配方与批量折扣公式

- **机制**：`requirement_data` 用 `vector<vector<tool_comp>> tools`、`vector<vector<quality_requirement>> qualities`、`vector<vector<item_comp>> components`（`src/requirements.h:223-231`）——外层每个元素是“选择项”，内层是候选 OR 列表；`recipe_step` 携带每步时间、熟练度、批量信息、需求、注意力等（`src/recipe.h:141-146`）；`batch_savings::apply`（`src/recipe.cpp:166-190`）支持线性 `reps*offset + batch*(time-offset)` 与 logistic 公式，缩放 `rsize/6`；`recipe::batch_time`（`src/recipe.cpp:190-255`）叠加熟练度、工具速度、助手系数与批量折扣，最少为单件时间。
- **设计洞察**：需求本质是“多项 AND，每项可 OR”；把 OR 放在内层 vector，避免为组合爆炸建笛卡尔积。批量制作的时间折扣用连续函数而不是阶梯，便于数值平衡与“工具/助手收益递减”。
- **可迁移模式**：`Requirement = list<AllOf( alternatives[] )>`；匹配器返回可用性（有/数量不足/缺工具）而不只是 bool；配方按 step 列表推进，每步可有自己的需求与时间。
  ```
  time(batch, helpers, ctx) =
      base * prof_mult / tool_speed
      * batch_savings(batch)
      * (helpers==0 ? 1 : helpers<=2 ? 0.75 : 0.60)
  ```
- **边界与代价**：每步都要核验库存会造成性能开销，因此制作 actor 做缓存；批量折扣公式与助手系数是硬编码在 C++（JSON 只配参数），扩展新折扣需改代码；`requirement_data` 的“可用性状态”是可变缓存（`mutable available_status`），在共享结构中需注意并发与失效（单线程下无虞）。
- **自研落点**：建筑/制作/研究需求统一成“AND-of-OR”结构；批量生产用前几件全价 + 后续折扣的凸函数；把工具速度、助手数作为乘数而非硬编码规则。

### 精华 13：多频率身体仿真：体温收敛、需求代谢与概率疾病

- **机制**：`Character::update_body` 每回合推体力/氧气，5 分钟 `check_needs_extremes/update_needs/regen/mend`，12 小时睡眠健康，每日 cardio/vitamins，30 分钟 `update_health`，1 分钟血容量/心率/循环，每日技能锈蚀（`src/character_body.cpp:236-390`）。`update_bodytemp`（`:418-808`）以环境温和 19℃（醒）/31℃（睡）为基准，叠加饥饿（`4*min(met_rate,1)-4`）、困倦、日光至 +3℃、BMI、稳态项、风寒与水温，按 `1-exp(-0.002)` 收敛到目标体温，最后映射到 28/31/34/37/40/43/46℃ 的体感档位；`update_body_wetness`（`:126-217`）取 30 分钟平均干燥并扣蒸发降温。`update_needs` 5 分钟更新（`src/character_health.cpp:1422-1555`），`calc_needs_rates` 用代谢率（`:1558-1605`）；`get_sick` 的疾病稀有度 `2^(lifestyle/50)+2+env_resist^0.3`，感冒/流感约每年 3 次、潜伏 18–36h、病程数天（`:1849-1907`）；`update_health` 累计每日健康并以 7 日均值形成 lifestyle（`:1262-1290`）。
- **设计洞察**：生理系统不是每 tick 全量重算，而是多时间尺度分层：快变量（体温收敛、湿润蒸发）逐 tick 平滑更新，慢变量（需求、健康、疾病）按分钟/小时/天批处理；用一阶指数收敛代替复杂微分方程，实现简单且稳定。把温度、湿润、疾病、健康结果都映射到阈值档位，方便 UI 与状态效果消费。
- **可迁移模式**：
  ```
  every minute: needs -= rates(metabolism, activity)
  every turn:   temp += (target_temp - temp) * (1 - exp(-k))
  every day:    health_avg = mean(last_7d); lifestyle = bucket(health_avg)
  ```
- **边界与代价**：代码中保留历史单位混用与 bug 兼容（`character_body.cpp` 的 `/5` 与 `bugged_windchill` 命名），说明长期演化会沉积兼容债务；体温公式有大量经验系数；`update_bodytemp` 长达近 400 行，分支复杂。疾病概率是概率模型，不是确定性模拟，调试需日志。
- **自研落点**：WorldBox 式居民应有“快生理（体温/饥饿/受伤）逐 tick、慢健康（疾病/心情/寿命）按分钟/天”的分频；用指数收敛与阈值档位；把健康生活方式做成长期均值，而不是单次事件。

### 精华 14：行为树骨架 + 谓词/评分 Oracle + 执行器分离的混合 AI

- **机制**：`behavior::node_t`（`src/behavior.h:24-98`）有子节点、策略、条件、可选评分与 `_goal`；`behavior_strategy.cpp:26-85` 实现 sequential/fallback/sequential_until_done/utility 四种策略；谓词/评分表在 `behavior_oracle.cpp:40-89` 注册（NPC 约 30 个谓词与若干评分；怪物仅 5 个谓词：`monster_not_hallucination/items_available/split_possible/adjacent_plants/special_available`）；目标树用 JSON 定义（`data/json/monsters/monster_goals.json` 仅 SPLIT/ABSORB_ITEMS/EAT_CROP；`data/json/npcs/npc_behavior.json` 的 `npc_decision` 为 combat/investigate/priorities 回退，`npc_priorities` 用 utility）。怪物 `plan` 选目标并做可达性节流（`max_turns_for_rate_limiting=1800`, `max_turns_to_skip=600`），`move` 执行动作/特殊/寻路/气味兜底（`src/monmove.cpp:558`、`:976-1260`、`:1658-1750`）。
- **设计洞察**：行为树负责“组合与优先级”，utility 负责“同层多需求取舍”，oracle 表把“判断条件”从树结构里拆出便于按名检索与复用，执行器则继续用命令式代码处理移动、战斗、寻路。对游戏 AI，这种混合体比纯 BT 或纯 GOAP 都更贴近实际。
- **可迁移模式**：树只做选择（返回一个目标节点），真正行动与寻路仍在具体行为函数中；谓词/评分注册为 `string -> function(entity, args) -> bool/float`。
- **边界与代价**：怪物只有 3 个目标、5 个谓词，扩展要改 C++；目标选择在 `plan` 与 `move` 之间分散；`monster_goals` 的树与怪物特例逻辑耦合。`[推断]` utility 评分项若继续增长，需要数据化紧急度权重，否则平衡困难。
- **自研落点**：NPC/军队的宏观目标（吃饭、逃命、巡逻、集结）用 utility；怪物/战团微观行为用 BT 或直接状态机；只把真正可复用的“条件”注册成谓词，避免过度抽象。

### 精华 15：A* 快速通道、填充包围盒与抓取专用状态空间

- **机制**：`pathfinding.h` 用 32 位 `PathfindingFlags` 标志（`src/pathfinding.h:22`、`:57`），`pathfinding_settings` 配置破坏力、最大距离/长度、爬楼成本、开关门、避陷阱/粗糙/危险场、体型（`:143`），target 可为点/相邻/半径（`:198-213`）。`map::route`（`src/pathfinding.cpp:503-740`）：先用 `straight_route` 检查直线是否有特殊标记（`:252`）；超 `max_dist` 直接拒绝；在填充 16 格的包围盒里 A*，8 邻域、对角额外 +1、`extra_cost = pass_cost + avoid_cost`（陷阱/场 500，尖锐地形不可通行），跨 Z 楼梯作为特殊边，启发式 `2*rl_dist`，重建时检查 `max_length` 与只允许跨 Z 的跳转。`route_with_grab`（`:933`）用 `(pos, grab_dir)` 扩展状态空间拖 1 格载具，多格载具直接跳过。
- **设计洞察**：不要把 A* 做成唯一入口：大多数直线可达的请求用零分配快速路径；给有特殊代价的地图标记位图，避免每步查复杂地形；对“拉车”这类需要携带方向状态的寻路，直接把附加状态并入搜索节点，比事后修正更干净。
- **边界与代价**：包围盒 `pad=16` 的注释直言“应该大得多——太小会让寻路变笨”（`src/pathfinding.cpp`）；每步最多 8 邻域 × 多 Z，复杂场景代价高；`pathfinding_cache` 的 `dirty` 与 `dirty_points` 要求地图修改正确标脏；`route_with_grab` 对多格载具不支持，是已知简化。
- **自研落点**：先做直线/贪心快速通道；A* 用节流预算与查询缓存；用位图/字节数组存放可通行与额外代价；若单位携带“牵引/搬运”状态，把该状态纳入寻路 key。

### 精华 16：声音聚类与气味扩散：低成本传播场

- **机制**：`sounds::sound` 记录到 `recent_sounds`/`sounds_since_last_turn`（`src/sounds.cpp:323-347`）；`cluster_sounds`（`:374-471`）把相近声音聚成 `max(min(N,10), log(N))` 个种子并以音量加权质心，合并 `provocative`，避免组合爆炸；`get_signal_for_hordes`（`:448-471`）综合天气 `sound_attn`、地下衰减 `vol/(2*|z|)`、最小 60 与信号 `ceil(vol/SEEX)`，钳制 8..180；`process_sounds`（`:474-525`）通知怪物 `hear_sound`（条件 `vol*2 > dist`）与声音陷阱。气味场 `scent_array = 11×11 submap` 整数数组（`src/scent_map.h`，`SCENT_MAP_Z_REACH=1`）；`scent_map::update`（`src/scent_map.cpp:169-260`）用 3×3 两次求和扩散、`diffusivity=100`（×1000 定点）、阻挡/衰减格，并在 1000 回合无变化后停更。
- **设计洞察**：对“大量微弱信号”做聚类/聚合，再让消费者按距离/音量查询，避免 O(N×M) 两两通知；把环境传播场做成稀疏网格 + 多轮低模板卷积，每 tick 固定成本且视觉上平滑。声音信号再回馈到宏观 horde 追踪，形成微观→宏观的反馈。
- **可迁移模式**：
  ```
  sounds = recent_sounds_this_turn
  clusters = cluster_by_distance(sounds, seeds=min(N,10))
  for c in clusters: for m in monsters_near(c): if c.vol*2 > dist: m.hear(c)
  ```
- **边界与代价**：气味只有 2D 且 Z 半径 1，**无风**（`scent_map` 没有风向项）；1000 回合停更是近似；声音聚类会丢失单个声源的精确方向；阈值与公式是经验值。`[推断]` 若 WorldBox 需要风与多层传播，应扩展为带方向平流项的 3D 标量场。
- **自研落点**：用“每 tick 只处理新增声音 + 聚类”替代全量声音；气味/污染/魔法浓度用低模板卷积 + 停更衰减；把宏观群体吸引（horde signal）做成声音功率到 overmap 信号的桥。

### 精华 17：版本号存档 + 三套并行迁移（MIGRATION / 版本分支 / 遗留加载器）

- **机制**：`savegame_version=40`（`src/savegame.cpp:84`）；`serialize_json` 顺序写出全局状态（`:96-160`），`unserialize` 按版本读入（`:220`）；`savegame_json.cpp` 以 `savegame_loading_version` 的 `<=31/<=28/<36/<40/<=38` 分支读旧结构（如 `:3251`、`:3375`、`:3552`）；物品 `MIGRATION` JSON 与 `item_factory.cpp:4674-4835` 的 `migrate_id/migrate_item/apply_migration` 修 ID、flags、charges、contents、variant、vars；载具 `vpart_migration` 把旧部件迁移到新 ID/变体/工具（`src/veh_type.h:575-597`）；overmap 遇无效地形用 `oter_omt_obsolete` 占位（`src/savegame.cpp:443-560`）。存档含地图、overmap、submap、玩家、NPC、任务、派系、EOC、全局变量等（`src/game_io.cpp:571-601`、`:734`）。
- **设计洞察**：格式演进的技术债不可避免，但要把它集中到“读取边界”并显式化：写入永远只有最新格式，旧格式只在读取侧存在有限分支；ID 改名由数据迁移表承载，字段语义变化由版本闸门承载，默认值由 `optional` 承载。三层迁移各司其职，便于测试与删除旧分支。
- **可迁移模式**：
  ```
  save(): write("# version", CURRENT); write_all(current_schema)
  load(): v = read_header()
          if v > CURRENT: reject
          data = read_with_branches(v)   # 版本分支
          data = apply_id_migrations(data) # 数据表
          upgrade_fields(data, v)        # 字段语义
  ```
- **边界与代价**：版本分支与迁移逻辑分散三处，易漏；`MIGRATION` 只管 ID 不管结构；每保留一个旧版本就多一份读取路径与测试；`overmap::unserialize` 与 `serialize` 顺序耦合，增字段必须同时改两端并保持兼容顺序。
- **自研落点**：第一版就写入 `schema_version` 与只增不改的序列化顺序；ID 改名用 `old->new` 映射表；重大结构变更写版本分支；存档测试用金样（golden save）回放。

### 精华 18：OMT 可通行摘要位图（写时复制）与车辆/载具数据模型

- **机制**：`map_data_summary`（`src/overmap_map_data_cache.h:32-49`）用 `bitset<24*24>` 存一个 OMT（2×2 submap）的可通行格，带 `placeholder`/`was_loaded` 支持按需从 JSON 加载与写时复制；overmap 每层 `map_layer` 持共享 `map_data_summary`（`src/overmap.h:215-226`），overmap 存档只写非占位摘要。载具方面：`vpart_info` 是 JSON 定义的数据（flags 位集、安装/拆除/修理需求与技能、slot、`power/epower/energy_consumption`、`epower`、变体、workbench/engine/wheel/rotor/transform 等可选块，`src/veh_type.h:275-503`）；`vehicle_prototype` 在 finalize 时生成共享 `blueprint` 车辆（`:523-569`）；运行时 `vehicle` 持 `vector<vehicle_part> parts`、engines、wheelcache、`mass_cache`、`velocity`、`face/move`、`engine_on`（`src/vehicle.h:262`、`:2377-2607`）。物理上，`vehicle_move.cpp:120-160` 计算空气阻力 `c_air * mps^2`、滚阻 `c_roll*(const+var)` 乘打滑因子 `1+24|sin(face-move)|`、加速度换算为 vmiph/s；`thrust`（`:462-610`）处理牵引、最大速度、刹车（20mph/s，厚冰×0.25）、倒车 60%（电车除外）、载重与耗油；`gain_moves`（`src/vehicle.cpp:6726-6768`）应用减速、油门、每 5 回合连接车辆、环境效果与自动炮塔；安装走 `vehicle_activity_actor::complete_vehicle`（`src/activity_actor.cpp:12270`）先校验需求并抽取 `base_item`，再 `install_part`（`src/vehicle.cpp:1682`）。
- **设计洞察**：宏观层不必知道每格细节，但“能否通行”足够支撑大量查询（寻路、生成、城市连接、巡逻），24×24 位图 + 写时复制让 180×180×21 的宏观地图查询廉价；载具把静态数据（vpart_info）与运行时状态（vehicle_part）分离、原型共享蓝图、以活动完成原子安装，是“数据驱动复杂多格实体”的范本。
- **可迁移模式**：宏观摘要用紧凑位图 + 共享缓存 + COW；复杂实体 = 静态定义 + 运行时部件数组 + 缓存字段（mass/engines/wheels）+ 物理更新函数；安装/建造等状态变更放到活动 `complete_*` 中一次性结算。
- **边界与代价**：24×24 位图只表达可通行，不表达代价/危险/区域归属，复杂查询仍需细看 submap；载具物理为经验公式且 `vpart_info` 字段极多（flags 已枚举成 60+ 位标志以加速）；车辆缓存刷新在 `map::shift` 有性能注释，`refresh`/`refresh_active_item_cache` 需要多处调用；`gain_moves` 中自动炮塔与环境效果耦合在一个函数内。`[推断]` 小规模游戏无需这么细的载具物理，但“静态定义 + 运行时部件 + 蓝图原型 + 活动安装”四件套可直接复用。
- **自研落点**：WorldBox 的城市/道路/军队移动可用“宏观可通行位图 + 写时复制摘要”；若做多格建筑/飞船，先建 `PartDef` 工厂与 `Instance.parts[]`，安装/拆除统一走活动结算；缓存字段用显式 `refresh()` 与脏标记维护。
