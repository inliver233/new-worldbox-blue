# Agent Note: 模拟与渲染解耦：脏标记 + 可见瓦片范围的全量重建

Status: implemented

## Problem

8192 格的地图如果每帧为每格维护精灵，会很贵；如果只在模拟改变时整图重建，则每次模拟推进都重建全部格子，同样浪费。玩家还希望暂停时点击建筑立刻看到结果、镜头移动/缩放响应及时、叠加层（温度/降雨/肥力等）切换清晰。项目又同时支持 wasm 单线程与多档画质，渲染不能拖慢模拟，也不能在低配机掉帧时反压模拟。

## Decision

渲染层完全由 `Planet` 数据派生，不保存世界状态的副本；用 4 个机制解耦：

1. **脏标记 `UpdateDraw`**：`#[derive(Resource, Event)] pub struct UpdateDraw { need_update: bool }`，`update()` 置位（`src/draw.rs:12-40`）。模拟推进由 `manage_planet::update` 按真实时间与 `screen_refresh_rate` 节流后才置位，默认 Low/Medium/High → 7/15/30 FPS（`src/manage_planet.rs:235-243`、`assets/default.conf.toml:9`）；玩家动作（`src/action.rs:77-84,103-117`）直接置位保证暂停即时反馈；`reset_update_draw` 每帧在 `GameSystemSet::Draw` 之后清除（`src/draw.rs:86,546-548`）。
2. **可见范围裁剪**：`ScreenPlugin` 在 `Centering`/`OnResize` 时，由相机缩放与窗口尺寸反算 `InScreenTileRange { from, to, y_to_from_not_clamped }`（`src/screen.rs:284-296`）；所有绘制系统只遍历该矩形（`src/draw.rs:173,243,340,419,494`），屏幕外格子不产生实体。相机 4 档缩放（1.5/1.0/0.75/0.5，`src/screen.rs:243-252`）使可见格数在 0.5 倍时显著减少。
3. **每系统私有实体列表 + 全量 despawn/重建**：五个绘制函数各持 `Local<Vec<Entity>>`，在脏时先 `commands.entity(*e).despawn()` 清空再生成新实体（`src/draw.rs:159-168,236-239,330-333,412-415,477-480`），不做逐格差异比对；`spawn_map_textures` 用 `LayeredTexMap` 预计算的“每格群系层列表”（`:109-148`）决定每格要画哪些层、每个角片的图集索引。
4. **渲染细节与地图数据解耦**：地形用 3×3 角块拼贴（`corner_idx` 5 种，`:532-544`）与群系 `z` 值排序（`:213`）；事件动画用 500 ms 定时器只改 `Sprite.texture_atlas.index`（`:511-530`）；叠加层用预生成的 64 级半透明 `ColorMaterial` 放在 `Mesh2d`（`src/draw.rs:461-509`、`src/overlay.rs:149-211`），同时把地图精灵切到单色图集行偏移（`src/draw.rs:170,192,241,273`）。小地图 `map_img` 另有 60 帧/脏标记双节流（`src/ui/map.rs:120-126`）。

## Alternatives considered

- **ECS 组件式增量更新**：为每个可见格保留 Entity，在模拟变更时只更新受影响的 `Sprite`/`TextureAtlas`。最强理由：避免 despawn/respawn 分配与整图重建。被否原因：需要在 `Planet` 之外维护“格子→Entity”映射与失效逻辑，玩家一次燃烧/核爆/群系迁移会涉及大量格子与多层角块邻居的连锁更新，diff 复杂度高于全量重建；按项目规模每次重绘至多数千精灵，Bevy 足以承受。
- **整图渲染到一张 `Handle<Image>` 纹理（CPU 写像素或 GPU 渲染到纹理）**：最强理由：实体只 1 个，天然适合小地图/叠加层。被否原因：需要维护整图分辨率纹理并按块上传；缩放/平移时重采样；动态精灵动画（动物、载具、部队、火）与建筑叠加难以复用纹理；项目选择“小地图用像素图、主视图用精灵”的折中（`src/ui/map.rs:240-326`）。
- **只渲染可见格但按模拟周期重绘（不引入 FPS 节流）**：最简单，但 Fast 档模拟接近 30 周期/秒时渲染会被无意义地推高；因此引入 `screen_refresh_rate` 三级节流与 `UpdateDraw` 独立门控。

## Consequences

- **收益**：模拟速度与渲染帧率互不牵制，Fast 档可在 30 Hz 模拟下以 7/15 FPS 渲染；地图外零精灵成本；渲染代码简单（无 diff、无状态同步 bug 面）；`UpdateDraw` 同时用于玩家操作即时刷新与模拟节流刷新，路径统一；叠加层切换只改材质与图集偏移。
- **代价与已知上限**：每帧重建会产生 `Commands` 队列、实体分配与 GPU 精灵批处理抖动，可能在缩放/拖动视角时出现尖峰（由 7/15/30 FPS 与 `PresentMode::Fifo` 缓解）；`InScreenTileRange` 依赖 `Centering` 事件更新，若窗口尺寸变化未触发 `on_resize`（`src/screen.rs:457-477`）会出现可见范围滞后；当前 `update_layered_tex_map` 每次脏时重置并重算全图每格层表（`src/draw.rs:119-147`，不限于可见区域），在地图远大于 8192 格时需改为只算可见范围。**重访信号**：当格子数 >3–5 万或需要 60 FPS 平滑镜头时，应转向“可见集 + 复用实体池 + 仅重算视野内 LayeredTexMap”的混合方案，而不是继续全量重建。

## Verification

- `rg -n "need_update" src/draw.rs` 命中 `UpdateDraw` 定义、各 `spawn_*` 的早退与 `reset_update_draw`。
- `src/manage_planet.rs:235-243` 的 `refresh_frame` 分支与 `src/screen.rs:284-296` 的 `InScreenTileRange` 计算共同实现节流+裁剪。
- `src/draw.rs:532-544` 的 `corner_idx` 与 `src/assets.rs:197-255` 的 3×3 角块图集布局对应。
