# Agent Note: 增量脏格渲染 + 可观察更新类型过滤

Status: implemented

## Problem

世界是 400×200 格、每格贴图 4×4 像素（`PixelToCellRatio = 4`，`Manager.cs:221`；1600×800 的 ARGB32 纹理）。事件驱动模拟每帧只改少量格（人口/文化/政体/领土/道路），若每帧对所有格重算颜色并上传整张纹理，渲染成本会与模拟规模脱钩并成为主线程瓶颈；同时用户可切换 40+ 种叠加层（人口/政体/文化/语言/流域/迁徙压力/更新跨度…），不同叠加层关心的更新类型不同，不应改了什么就重算什么。

## Decision

- **模拟侧声明“变化的格 + 类型/子类型”**：`Manager.AddUpdatedCell(cell, CellUpdateType, CellUpdateSubType)`（`Manager.cs:1175-1191`）先调 `ValidUpdateTypeAndSubtype(updateType, updateSubType)`（`:1139-1167`）与当前叠加层要求的 `_observableUpdateTypes/_observableUpdateSubTypes`（由 `SetPlanetOverlay`/`SetObservableUpdateTypes` 在切换叠加层时设置，`:1741-1860`）做位与判断，不相关的更新直接丢弃；通过后加入 `UpdatedCells`，若含 `Terrain` 子类型再加入 `TerrainUpdatedCells`，需要高亮则加入 `HighlightedCells`（`Manager.cs:201-203`、`:1175-1191`）。类型位定义见 `TerrainCell.cs:19-49`（`CellUpdateType`: None/Cell/Group/Region/Territory/Route/Cluster/Language；`CellUpdateSubType`: Culture/Population/Terrain/Relationship/Membership/Core/CoreDistance）。批量登记有 `AddUpdatedCells(Polity/Territory/Region, ...)`（`Manager.cs:1193-1236`）。
- **只在帧末更新脏格像素**：`Manager.UpdateTextures()`（`Manager.cs:2624-2661`）依次 `UpdateMapTextureColors`（仅 `TerrainUpdatedCells`）、`UpdateMapOverlayTextureColors`（`_lastUpdatedCells` 与 `UpdatedCells`）、`UpdateMapActivityTextureColors`（路线/群体活动与 `HighlightedCells`）、可选 `UpdateMapOverlayShaderTextureColors`（流域动画），然后 `SetPixels32` + `Apply` 四张纹理，最后 `ResetUpdatedAndHighlightedCells()` 清脏集合（`:2658`）。每格只重写其 `r×r` 像素（`UpdateMapTextureColorsFromCell` 等，`:2850` 起 `int r = PixelToCellRatio;`）。
- **全量只在必要时发生**：叠加层切换/新世界/读档/编辑器批量操作走 `Manager.GenerateTextures(doMapTexture, doOverlayMapTexture)`（`:1113-1137`）→ `GenerateMapTextureFromWorld`（`:3121`）/`GenerateTextureColorsFromWorld`（`:3081-3120`）全图重算；`GuiManagerScript` 用 `_regenMapTexture/_regenMapOverlayTexture` 标志决定调用哪种（`GuiManagerScript.cs:764-819`）。
- **表现层只读纹理**：`MapScript.RefreshTexture()` 把 `Manager.CurrentMapTexture/CurrentMapOverlayTexture/CurrentMapActivityTexture` 绑定到 UGUI `RawImage`，并按叠加层切换材质（`MapScript.cs:107-132`）；3D 走 `PlanetScript.RefreshTexture()`。高光/指针叠加层单独维护 `PointerOverlayTexture`，编辑器模式下每帧更新（`GuiManagerScript.cs:773-777`、`Manager.cs:2245-2260`）。
- **地形斜率高光缓存**：`_currentCellSlants: float?[,]`（`Manager.cs:371`）缓存每格着色斜率，地形改动后 `ResetSlantsAround` 只重算该格与邻域（`:2367-2381`、`World.cs:759`）。

## 契约与边界

- 任何直接改 `TerrainCell` 字段的代码（编辑器、Mod 效果、模拟）都必须随后调用 `Manager.AddUpdatedCell(...)` 并在需要时 `cell.Modified = true`（保存用，`TerrainCell.cs:80`）；否则表现层不会刷新，存档也不会记录地形 diff。源码中 `World.SetTerrainCellAlterationAndFinishRegenCell` 等是正面示例（`World.cs:746-765`）。
- 若叠加层不关心某更新（例如当前无叠加层而只是地形变化），`ValidUpdateTypeAndSubtype` 会丢弃——意味着切换叠加层后必须全量重算（`SetPlanetOverlay` 设 `_regenMapOverlayTexture`）。
- `UpdatedCells` 是 `HashSet<TerrainCell>`，每帧遍历顺序不保证，但只用于写像素，不影响模拟结果。

## Alternatives considered

- **每帧全图重算纹理**：代码最简单、无需脏集合；但 128 万像素 × 多张纹理逐帧重算 + `Apply()` 上传在 60fps 下不可接受，且 99% 的格没有变化。被否。
- **按叠加层维护独立的“每类脏集合”**：可省去 `ValidUpdateTypeAndSubtype` 的位运算与切换时的全量重算；但叠加层有 40+ 种（`Manager.cs:34-77`），维护 40+ 脏集合与订阅管理成本高，且每种新叠加层都要改模拟侧登记逻辑。统一脏集合 + 观察位掩码是折中。被否。
- **在模拟侧直接写 `Color32[]`/材质**：省去中间集合与遍历；但会让 WorldEngine 依赖渲染状态，破坏“模拟层可脱离 UI 运行/读档/测试”的边界（`World` 里的大量 `[XmlIgnore]` 与无 UI 引用）。被否。
- **每格独立 GameObject/Sprite（类似 WorldBox 的像素体渲染）**：表现力强、支持每格动画；但 80,000 GameObject 的更新/合批成本远高于单纹理写像素，且本项目有 3D 球面投影需纹理映射。被否。

## Consequences

- **收益**：模拟成本与渲染成本解耦；大多数帧只改几千像素；叠加层切换成本被限制在用户操作时；WorldEngine 保持无 UI 依赖，便于无头测试与后台线程生成。
- **代价与已知上限**：① 必须全链路遵守“改格→登记”（见上）；② `UpdateTextures` 每次都 `SetPixels32 + Apply` 所有纹理（即使只改 1 格），对超大分辨率不自适应 `[推断]`；③ 40+ 叠加层的颜色计算分散在 `Manager` 的大 switch 中（`Manager.cs:2676-3040` 附近），难扩展；④ `PixelToCellRatio` 写死为 4，放大倍率与贴图尺寸耦合。
- **重访信号**：当格数或叠加层数量大幅上升，应改为按叠加层分通道/RenderTexture + Compute Shader 或按行分块只上传变化区域；当引入每格动画/单位精灵时，需要另一套表现层（可保留本管线作底图）。
