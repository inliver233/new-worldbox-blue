# Agent Note: 图层注册表 + 视口物化：把 SVG 当画布而不是数据库

Status: implemented

## Problem

一张 1 万格以上地图包含几十万个可绘制对象（国家色块、边界、河流、地名、徽章、图标）。若每个对象一个 DOM 节点并在缩放到全图时全部保留，SVG 节点数会拖垮布局与重绘；若按图层整块重画，每次缩放或平移都要重建全部字符串。同时，用户编辑（改归属、改高度、改名字）只影响局部图层，系统必须知道「哪些图层被改了、按什么顺序画、隐藏时内容丢不丢」。

## Decision

**图层是一张有序注册表，顺序即 z-order、初始化顺序与绘制顺序。** `mapLayers` 在 `src/renderers/layers.ts:264-411` 声明全部 38 个图层（`ocean/landmass/…/labels/military/…/legend` 等），每层带 `id/group/params(draw)/isOn` 等描述；`LayersRegistry.draw(...ids)` 只重画给定层并受 `active` 集合与 `appearance` 门控（`src/renderers/layers.ts:141-148, 229-247`）。层被关闭时，除非该层声明 `keepContent`，否则 `eraseContent` 直接清空其 DOM（`layers.ts:229-255`），把「隐藏」变成「释放」。

**绘制以整层字符串批量写入。** 典型案例 `drawStates`：用 `getIsolines(pack, cells.state)` 把同一国家的格并成多边形路径，再由 `buildFillPaths` 拼成一条 `d`，一次性写 `innerHTML`（`src/renderers/draw-states.ts:9-31`；`src/utils/path-utils.ts:102-157`）。避免逐节点 `createElement`/`appendChild` 带来的常数开销。

**视口内才物化对象。** `ViewportLayers` 维护 12 类视口对象（labels、emblems、relief、burgIcons、rivers、routes、markets、goods、markers、cellIndexes、gridIndexes、ocean-cache），由通用 `Scene<T>` 与 `ViewportRenderer` 管理：缩放/平移只更新一个 transform，经 `requestAnimationFrame` 合并后按当前 bounds 对场景做 reconcile，视野外对象不创建或回收（`src/renderers/viewport/viewport-renderer.ts:34-63, 65-130`）。`ocean-cache` 把海洋栅格底图缓存成对象并监听变化（`src/renderers/ocean-cache.ts:27-50`）。标签碰撞由 `label-spread` 求解器处理（`src/controllers/annotations/labels/label-spread.ts:51-90`）。性能预设 `quality/balance/speed` 只改这三个渲染设置（`src/renderers/performance.ts:11-18`）。

## 机制细节

- `LayersRegistry.change(ids, on)` 负责开/关并触发必要的重画（`layers.ts:229-247`），`StyleWriter` 单独写样式，避免样式改动触发全量图层重绘。
- 隐藏「丢内容」有例外：需要保留状态的层显式设 `keepContent`，例如被别的层依赖或重画成本高的内容。
- 导出时临时克隆 SVG 并剥离临时层/浮雕/徽章等，是「SVG 是输出物」的直接体现（`src/services/io/save.ts:100-121`）。

## Alternatives considered

1. **SVG-as-database（把全部世界状态序列化进 SVG 节点，加载时反解析）**：FMG 的早期路线，作者在 `docs/updates/v1.149.0/v1.149.0 - Desktop App and the TypeScript Migration.md:85-120` 明确自述其问题是「using its own drawing as a database」——渲染与数据耦合、无类型、迁移脆弱。现行方案把 `.map` 行记录作为数据源、SVG 只作为绘制结果，并在保存时用 `TEMPORARY SAFETY MEASURE` 剥离临时节点（`save.ts:100-121`）。
2. **全量 Canvas/WebGL 立即模式渲染**：性能上限更高，但失去 SVG 的 DOM 事件命中、CSS 样式与导出矢量能力；FMG 选择 SVG 为主，只在 3D 视图、战斗画面与地形外观烘焙上懒加载 three.js/WebGL（`docs/domain/3d-view.md`；`src/renderers/erosion-bake.ts:1-60`）。
3. **每次交互整页重画**：实现最简单，但缩放/平移时几十万节点重排不可接受；视口物化 + 单 transform + rAF 合并是现行做法（`viewport-renderer.ts:65-130`）。

## Consequences

收益：图层职责单一，编辑器改完模型只需 `Layers.draw(受影响的 id)`；隐藏即释放内存；缩放/平移稳定；导出可得到干净的矢量 SVG。代价：注册表顺序是隐式契约——新层插错位置会改变遮挡关系；`innerHTML` 批量写入无法做节点级增量更新，小改动也要重写整层字符串；视口物化需处理 `reconcile` 与缓存失效（`ocean-cache` 有 `caches` 失效路径 `ocean-cache.ts:58-76`）；`label-spread` 这类局部求解在极端缩放下需要性能调优。重访信号：若引入 Web Worker 生成或 Canvas 主渲染，需要重新决定「哪层物化在哪一端」以及 bounds 与 transform 的同步协议。
