# DEEP DIVE：Gaia Maker 可复用的 Bevy ECS / 大规模模拟模式

> 专题：把 `repos/02-gaia-maker` 里“Bevy 0.15 作为应用框架 + 自研大规模模拟内核”的做法抽成可施工模式。所有锚点相对 `repos/02-gaia-maker`。

## 0. 先纠正一个预期：这不是一个“ECS 驱动模拟”的项目

如果带着“学习 Bevy ECS 如何承载大规模实体模拟”的预期读代码，会先感到意外：项目里**没有**逐格或逐单位的 ECS 实体，模拟本体是一个 `Planet` 资源加一组 `pub fn sim_*(planet: &mut Planet, sim: &mut Sim, params: &Params)`（`src/planet/mod.rs:135-151`）。ECS 只用于：

- 状态机：`GameState { AssetLoading, MainMenu, Running }`（`src/main.rs:116-122`）；
- 调度分组：`GameSystemSet { Draw, StartSim, UpdateHoverTile }`（`src/main.rs:133-138`）、`UiWindowsSystemSet`、`MainPanelsSystemSet`、`ManagePlanetSystemSet`、`AssetsListSystemSet`、`ConfLoadSystemSet`；
- 事件：`ManagePlanet`、`SwitchPlanet`、`CursorAction`、`Centering`、`UpdateDraw`、`ConfChange`；
- 渲染组件：`Sprite`/`Mesh2d`/`AnimatedTexture`（`src/draw.rs:49-55`）/`HoverTile`（`src/screen.rs:98-99`）/`Camera2d`；
- 资源：`Planet`、`Sim`、`Params`、`Conf`、`SaveState`、`GlobalData`、`WindowsOpenState`、`OverlayLayerKind`、`CursorMode`、`DisplayOpts` 等。

这种“**ECS 只做壳、模拟走大 Resource**”的架构，恰恰是它能在 17.5k 行内交付完整行星改造玩法的关键。以下 10 个模式可直接迁到自研 WorldBox-like 项目。

## 模式 1：State + SystemSet 表达“生命周期”与“帧内顺序”

- **做法**：`GameState` 用 `OnEnter/OnExit/run_if(in_state(..))` 控制系统启停（`src/manage_planet.rs:70-92`、`src/ui/mod.rs:114-165`）；每帧内用 SystemSet 声明粗粒度顺序：`toolbar(MainPanels) → UiWindows → update_hover_tile(UpdateHoverTile) → mouse_event → cursor_action → manage_planet → Draw → reset_update_draw`（`src/ui/mod.rs:125-161`、`src/screen.rs:67-85`、`src/action.rs:23-29`、`src/manage_planet.rs:80-85`、`src/draw.rs:74-86`）。
- **为什么好**：输入→UI 遮挡→悬停→点击→改世界→重建精灵是一条严格无歧义的链；避免 `.before(具体系统)` 的网。
- **迁移骨架**：

```rust
app.init_state::<AppState>()
   .add_systems(OnExit(AppState::Loading), (load_data, build_rules).chain())
   .add_systems(OnEnter(AppState::Playing), (setup_world, mark_dirty))
   .add_systems(Update, (
        ui_panels.run_if(in_state(AppState::Playing)),
        update_hover.after(update_ui),
        map_input.after(update_hover),
        handle_tool_events.before(GameSet::Draw),
        draw_world.in_set(GameSet::Draw),
        clear_dirty.after(GameSet::Draw),
   ))
   .add_systems(FixedUpdate, step_simulation.run_if(in_state(AppState::Playing)));
```

## 模式 2：Resource 生命周期钩子实现“加载→参数→开局→读档”统一出口

- **做法**：`AssetsPlugin` 的 `LoadingState` 从 `AssetLoading` 自动切到 `MainMenu`（`src/assets.rs:40-51`）；`OnExit(AssetLoading)` 合并 RON 为 `Params`、加载 conf/global/成就；`ManagePlanet::New/Load` 最终都落到 `src/manage_planet.rs:382-398` 统一构造/替换 `Sim` 与 `Planet`、发 `SwitchPlanet`、切 `Running`。`start_sim` 在 `OnEnter(Running)` 置脏 `UpdateDraw`（`src/manage_planet.rs:156-158`）。
- **迁移要点**：把“开新世界”和“读档”收敛到同一个出口函数，确保 `Sim` 重建、`planet.update`（`src/manage_planet.rs:182-185`）、UI 重置、相机居中四件事不会被漏掉。

## 模式 3：AoS 世界 + SoA 双缓冲工作区的“分层状态”

- **做法**：持久世界 `Planet.map: Array2d<Tile>`（`src/planet/mod.rs:119-132`）；瞬态场全放 `Sim`（`src/planet/sim.rs:11-76`）；扩散场用 `a`/`b` 两个 `Array2d<f32>`，每轮并行写 `b`、读 `a`，然后 `std::mem::swap`（`src/planet/heat_transfer.rs:54-101`、`src/planet/water.rs:75-112`）。
- **迁移骨架**：

```rust
#[derive(Resource)] struct World { tiles: Vec<Tile> }         // 存档
#[derive(Resource)] struct Scratch { t0: Vec<f32>, t1: Vec<f32>, albedo: Vec<f32>, /* ... */ } // 不存档
fn diffuse(w: &World, s: &mut Scratch, k: f32) {
    s.t1.par_iter_mut().enumerate().for_each(|(i, out)| {
        let p = coords(i, w.size);
        let mut flow = 0.0;
        for d in FOUR_DIRS { if let Some(q) = wrap(p + d, w.size) { flow += 0.5 * k * (s.t0[q] - s.t0[p]); } }
        *out = s.t0[p] + flow;
    });
    std::mem::swap(&mut s.t0, &mut s.t1);
}
```

- **边界**：全局守恒账本（`atmo` 质量、碳交换）必须串行结算；`Scratch` 重建时要能从 `World` 回填初值（`src/planet/sim.rs:88-94`）。

## 模式 4：分频不靠调度器，靠入口取模 + 相位错峰

- **做法**：每周期函数里 `if planet.cycles % N != 0 { return; }`：动物 5、科技 5、扩张 7、状态 8、随机事件轮盘 10（`%10 == 1..4` 分别触发载具/瘟疫/颓废/战争，`src/planet/civ.rs:314-324`）、兵力 3 偏移 0/1、出埃及 4（`src/planet/exodus.rs:5`）、历史/监控 100、自动存档 1000。
- **迁移建议**：保留“函数自述频率”的简洁，但把所有 `(name, interval, offset)` 收进一个 `TickSchedule` 资源/表，避免 `src/planet/war.rs:5` 与 `src/planet/exodus.rs:5` 这类硬编码与 RON 参数混杂。

## 模式 5：Event 驱动的命令流（UI → Action → 修改 → 脏标记）

- **做法**：`toolbar`/面板只写 `CursorMode`（资源）；`mouse_event` 发 `CursorAction`；`cursor_action` 读事件调用 `Planet` API 并 `update_draw.update()`；`manage_planet` 发 `ManagePlanet` 事件做存档/读档/新建（`src/ui/toolbar.rs:361-393`、`src/manage_planet.rs:253-399`）；相机用 `Centering` 事件（`src/screen.rs:175-198`）。
- **迁移要点**：把“谁可以改世界”限制在少数事件处理系统里，UI 只读 `Res<World>` + 发命令；这样暂停/加速/自动存档/读档都能在一处插入，不需要给每个按钮加锁。

## 模式 6：脏标记 + 可见区域裁剪 + 每系统私有实体池的 2D 地图渲染

- **做法**：`UpdateDraw(bool)` 由模拟节流或玩家操作置位；`DrawPlugin` 在脏时对 `Local<Vec<Entity>>` 全量 despawn 重建，只遍历 `InScreenTileRange`（`src/draw.rs:150-220`、`src/screen.rs:284-296`）；3×3 角块拼贴 + 群系 `z` 叠层（`src/draw.rs:109-148,532-544`）；叠加层用预生成材质 + 图集单色偏移（`src/overlay.rs:149-211`、`src/draw.rs:170,461-509`）。
- **迁移骨架**：

```rust
fn rebuild_scene(mut commands: Commands, dirty: Res<Dirty>, world: Res<World>,
                 view: Res<VisibleTiles>, mut pool: Local<Vec<Entity>>) {
    if !dirty.0 { return; }
    for e in pool.drain(..) { commands.entity(e).despawn(); }
    for p in view.rect.iter() { pool.push(spawn_tile_sprite(&mut commands, &world, p)); }
}
```

## 模式 7：数据资产三件套——`AssetCollection`、类型化 RON、单位适配 serde

- **做法**：`RonAssetPlugin` 注册后缀（`src/assets.rs:29-39`），`AssetCollection` 拉目录（`:132-146`），`OnExit(Loading)` 合并 `Params`（`:182-411`）；`Celsius`/`Percent` 让 RON 用人类单位（`src/planet/serde_with_types.rs`）；`strum` 让字符串直接映射枚举；`t!` 宏做 `a/b/c` 键查表与 `{$var}` 模板（`src/text_assets.rs:42-71,138-164`）。
- **迁移建议**：加 schema 校验（`#[serde(deny_unknown_fields)]`）与表长度/单调性检查；参数写入带版本号。

## 模式 8：存档 = 世界快照 + 派生层重建（而不是保存所有缓存）

- **做法**：`rmp_serde::to_vec(planet)` + 自描述头（版本/时间/名称/元数据）+ 平台层压缩（native zstd，wasm gzip+base64）（`src/saveload.rs:57-189`、`src/platform/{native,wasm}.rs`）；`Sim` 不保存，读档时 `Sim::new` 重建（`src/manage_planet.rs:388`）。
- **迁移建议**：引入 `schema_version` 和迁移函数链；将 `Params` 中影响存档行为的规则版本一并记录（当前旧档会静默使用新参数，见 `REPORT.md` §9.3）。

## 模式 9：rayon 并行与 Bevy 任务池的边界

- **做法**：`main` 把 `--num_threads` 同时传给 rayon 全局池（`src/platform/native.rs:185-190`）和 `TaskPoolPlugin`（`src/main.rs:87-89`）；并行段用 `rayon::prelude::par_iter_mut` 写 SoA 场（`src/planet/heat_transfer.rs:19-46,54-100` 等）；wasm 下 `init_rayon` 为空（`src/platform/wasm.rs:160`），所以并行代码必须与串行结果等价（当前因每格独立/确定性顺序，结果一致[推断]）。
- **关键教训**：并行闭包里不要构造 RNG（当前 `src/planet/biome.rs:196` 每格 `get_rng()`）；用 `(tile_index, cycle, world_seed)` 哈希出确定性随机数；跨格移动/全局账本保持串行。

## 模式 10：把“条件检测”提升为数据（Requirement）与“观测层”独立（Stat/Reports/Monitoring）

- **做法**：`Requirement` 8 变体被成就、教程、UI 门槛三处复用（`src/planet/requirement.rs:5-108`、`src/planet/achivement.rs:61-201`、`src/tutorial.rs:195-252`、`src/ui/control.rs:128-144`）；`Stat` 环形历史 101 条（`src/planet/stat.rs:59-87`）、`Reports` 倒序 BTreeMap + 持久告警（`src/planet/report.rs`）、`monitor` 每 100 周期 4 阈值（`src/planet/monitoring.rs`）。
- **迁移建议**：这三件套在自研中可原样复用；注意 `Requirement::check` 每次全图扫描，频繁调用时应加计数缓存。

## 模式 11（反模式）：不要照抄的部分

| 反模式 | 位置 | 迁移时的替代 |
|---|---|---|
| 同一 `OnceLock` 两次 `get_or_init` + 选表方向写反 | `src/planet/civ.rs:176-197` | 每张表独立缓存或直接存 `Vec<WeightedIndex>`；写分支单测 |
| 随机分布区间 `mean-d..=mean-d` | `src/planet/misc.rs:118-121` | 采样范围单测；使用 `rand` 的分布 API |
| 事件效果中覆盖已算好的量 | `src/planet/tile_event.rs:162-167` | 多步计算用中间变量并加断言/单测 |
| 配置存在未知字段被静默忽略 | `assets/planet.params.ron`（`aerosol_equilibrium_target` 等） | `deny_unknown_fields` + 配置校验测试 |
| `todo!()` 留在用户可见分支 | `src/ui/help.rs:229`、`src/planet/resources.rs:48` | 穷尽 match / 明确 `Result` 错误 |
| 调试工具与正式工具同一枚举且无成本校验 | `src/screen.rs:33-45`、`src/action.rs:110-143` | 独立 `DebugAction` 事件类型，feature 门控 |
| 用 `NaN` 或 `unwrap()` 做运行时哨兵/假设 | `src/planet/heat_transfer.rs:141`、`src/planet/civ.rs:270` | `Option`/`Result` 显式建模 |
| 模拟用 `Time<Real>` 门控却挂在 `FixedUpdate` | `src/manage_planet.rs:79,160-245` | 固定步长累加器 + 独立渲染节流；存档记录步数 |

## 小结：给自研 WorldBox-like 的 Bevy 架构蓝图

1. **`World` Resource**（AoS 网格 + 宏观状态）+ **`Scratch` Resource**（SoA 双缓冲场）+ **`Rules` Resource**（RON 参数表）；
2. **固定 `step(&mut World, &mut Scratch, &Rules)`** 流水线与 **`refresh(&mut World)`**（操作后重算）分离；
3. **`State`**（Loading/Menu/Playing）+ **`SystemSet`**（UI → Hover → Input → Commands → Draw）；
4. **`Tool` Resource + `ToolEvent`** 统一上帝工具入口与成本校验；
5. **`Dirty` 标志 + `VisibleTiles`** 驱动渲染全量重建，叠加层走预生成材质；
6. **快照存档**只存 `World`，派生层重建，带 schema 版本；
7. **确定性 RNG** 与**固定步长**从第一天设计，避免后期回放/同步返工。
