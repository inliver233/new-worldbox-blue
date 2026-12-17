# Agent Note: 快照差分撤销历史 + OPS1 持久存档双轨

Status: implemented

## Problem

The Powder Toy 同时面对两种“保存/恢复”需求，且它们的约束不同：

1. **撤销/重做**：玩家每次落笔（放置/删除/墙/装饰/清空等）前都要能 Ctrl+Z 回退，再 Ctrl+Y 回到撤销前；沙盒里的物理模拟会持续改变大量粒子，用户操作无法靠“重放操作日志”复原（模拟副作用与 RNG 消耗不可逆推）。
2. **存档/分享/读档**：需要把当前世界写成文件或上传到在线社区，能跨版本读取（历史上的 `fuC/PSv` 老存档）、能识别缺失元素、能限制解压后体积防止恶意存档，并支持“只保存/粘贴一块区域”的蓝图。

如果两者共用一种格式：全量快照太大且不含编辑器状态；OPS 文件格式又过于“持久化”（要处理版本/压缩/元素 ID），不适合每次鼠标按下都做。项目需要两套互补的机制。

## Decision

项目维护两条独立的序列化路径：内存中的 `Snapshot` + `SnapshotDelta`（撤销/重做与哈希校验）与磁盘/网络的 `GameSave`（OPS1/bzip2/BSON 及旧 PSv 解析）。

**（A）内存快照与增量差分**：

- `Snapshot` 字段（`src/simulation/Snapshot.h:13-50`）：`AirPressure/AirVelocityX/AirVelocityY/AmbientHeat`（`vector<float>`，NCELL=14,688）、`Particles`（`vector<Particle>`，只到 `parts.active`）、`GravForceX/Y/Mass/Mask`、`BlockMap/ElecMap/BlockAir/BlockAirH`（`vector<unsigned char>`）、`FanVelocityX/Y`、`PortalParticles`、`WirelessData`、`players`(2)、`fighters`(100)、`signs`、`fighcount`、`FrameCount`、`RngState`、`Authors`(JSON)。
- `Simulation::CreateSnapshot()` 从全部网格拷贝（`src/simulation/Editing.cpp:14-42`）；`Simulation::Restore(snap)` 清空 `parts.data` 的 `type`、逐字段拷回、`ResetNewtonianGravity`、`parts.active = NPART` 后 `RecalcFreeParticles(false)` 重建 `pmap` 与空闲链（`:44-86`）。
- `Snapshot::Hash()` 对所有字段（除 `signs/Authors`）做 FNV-1a 32 位（`src/simulation/Snapshot.cpp:3-45`），经 Lua `sim:hash()` 暴露（`src/lua/LuaSimulation.cpp:2010`）。
- `SnapshotDelta` 是双向差分 `d = B - A`（设计注释见 `src/simulation/SnapshotDelta.cpp:5-69`）：
  - 固定尺寸字段用 `HunkVector<T>`：`Hunk{offset, vector<Diff<T>> diffs}`，只记录连续不同段（`FillHunkVectorPtr`，`:100-134`、`:136-165`）；
  - `Particles` 取新旧快照公共前缀 `min(size)`，把 `Particle` 视为 14 个 `uint32_t` 逐属性比较（`ParticleUint32Count = sizeof(Particle)/4`，`static_assert` 见 `:71-78`），尾部多余粒子进 `extraPartsOld/extraPartsNew`（`:210-216`）；`players/fighters/PortalParticles` 用同类 `FillHunkVectorPtr`；
  - 小字段 `signs/Authors/FrameCount/RngState/fighcount` 用 `SingleDiff`（仅变化时存 old/new，`:142-151,201-205`）；
  - `Forward(oldSnap)` / `Restore(newSnap)` 在不修改入参的前提下生成另一侧快照（`:221-293`）。
- 历史管理：`GameModel` 持 `std::deque<HistoryEntry> history` + `historyPosition`（`src/gui/game/GameModel.h:95`）；`HistoryPush(newSnap)` 在压入新全量快照时，把上一条全量快照替换为其与前一条之间的 delta（`prev.delta = SnapshotDelta::FromSnapshots(*rebaseOnto, *last); prev.snap.reset()`，`GameModel.cpp:612-643`）；`HistoryRestore/HistoryForward` 用 delta 前后恢复（`:569-610`）；`undoHistoryLimit` 限制长度（`:645-654`）。
- 打点时机：鼠标按下 `GameView::OnMouseDown` 先 `c->HistorySnapshot()` 再落笔（`src/gui/game/GameView.cpp:1188`）；`GameController::HistorySnapshot()` 调 `Simulation::CreateSnapshot()` 并 `HistoryPush`（`src/gui/game/GameController.cpp:196-202`）；首次撤销时把当前状态另存 `beforeRestore` 以便 Ctrl+Y 回到“撤销前”（`:174-194`）。

**（B）持久存档 `GameSave` 与 OPS1**：

- 顶层模型 `GameSave`（`src/client/GameSave.h:55-149`）：`blockSize`（粗格数）、`version`、`particlesCount/particles`、按 `blockSize` 的 `PlaneAdapter` 粗格图（`blockMap/fanVelX/Y/pressure/velocityX/Y/ambientHeat/blockAir/blockAirh/gravMass/gravMask/gravForceX/Y`）、模拟选项（`gravityMode/airMode/ambientAirTemp/edgePressure/edgeVelocityX/Y/vorticityCoeff/convectionMode/edgeMode/legacyEnable/waterEEnabled/gravityEnable/aheatEnable/paused/customGravityX/Y`）、`rngState/frameCount/ensureDeterminism/signs/authors/stkm`。
- 分派：`GameSave::Expand(data)` 按魔数：`fuC`/`PSv` → `readPSv`（旧格式）；`OPS`+`'1'` → `readOPS`；其它抛 `Corrupt`；更高版本抛 `WrongVersion`（`src/client/GameSave.cpp:206-238`）。
- **OPS1 头（12 字节）**：`'O','P','S','1'`、版本主号、`CELL`、`blockS.X`、`blockS.Y`、解压后 BSON 长度（u32 LE）；体为 **bzip2 压缩的 BSON**（写出 `serialiseOPS`，`GameSave.cpp:2732-2777`；读取 `readOPS`，`:466-606`）。
- **读取校验**：`CELL` 必须等于 4；`blockS` 须在 `CELLS` 范围内且 `blockP+blockS` 不越界；解压长度 `toAlloc` 超过 200MB（209,715,200）或为 0 拒绝（`:567-587`）。
- **BSON 字段**：`parts`、`partsPos`（粒子流/位置编码）、`wallMap`、`pressMap`、`vxMap`、`vyMap`、`ambientMap`、`blockAir`、`gravity`、`fanMap`、`soapLinks`、选项、`origin{minorVersion, releaseType}`、`rngState`（原始 16 字节 `RNG::State`）、`frameCount`、`ensureDeterminism`、`signs`、`authors`（`GameSave.cpp:610-655,2680-2730`）。
- **元素 ID 迁移**：读入时对每个粒子按 `elements[type].CarriesTypeIn` 位掩码与 `Particle::PossiblyCarriesType()` 字段做 `paletteLookup` 重映射，缺失元素记录到 `MissingElements`（`GameSave.cpp:180-204`、`Particle.cpp:36-62`）。
- **区域保存/粘贴**：`Simulation::Save(includePressure, partR)` 把 `partR` 区域内粒子相对化、重映射 SOAP 下标、导出告示牌/墙/场/选项/`rngState`/`frameCount`/`stkm`（`Simulation.cpp:340-479`）；`Simulation::Load(save, includePressure, blockP)` 按 `blockP*CELL` 粘贴，按 `CreateAllowed`/唯一性/旧粒子清除后 `RecalcFreeParticles` 重建（`:44-338`）。
- **版本补丁**（加载旧档时）：STKM 的 `SPC_AIR/OLD_SPC_AIR` 风扇语义（`Simulation.cpp:172-180,188-198,208-216`）；`PressureInTmp3` 旧压力字段（`:241-244`）；旧 `readPSv`（`GameSave.cpp:1345-1372`）；`ensureDeterminism` 强制写出压力与环境热（`Simulation.cpp:457-462`）。

## Alternatives considered

- **只保留全量快照做撤销（不用 delta）**：实现最简单，恢复最快（直接 memcpy）；但每个历史点都要保存约 `parts(active×56B) + pmap 不存? + 空气场/墙/重力` 的全量数据：空世界也约 8 张粗格图 × 58KB + 墙图等 ≈ 0.6MB/快照，大场景还要加 `active×56B`；`deque` 存几十步会迅速占用内存。差分后每个历史点只存变化的 hunks + 粒子差异，通常远小于全量。
- **只存操作日志（输入/工具调用）并重放**：内存最小，可做完美回放；但物理模拟的副作用（粒子碰撞/相变/随机）无法从操作日志逆推，重放需要从头算且必须与 RNG 消费顺序完全一致；且 `undoHistoryLimit` 面向“数十步内的快速撤销”，日志方案成本反而更高。
- **每次操作都写一个 OPS1 文件做撤销**：复用了持久化代码；但 OPS1 的压缩/BSON 编码/元素重映射每次落笔都要几百毫秒 `[推断]`，且 OPS 不覆盖 `portalp/wireless/players/fighters/fighcount/RngState` 等内存撤销需要的状态。
- **把 `GameSave` 也做成纯二进制 flat 格式（不用 BSON）**：更紧凑；但 BSON 的键值可选读取让新增字段向后兼容、且“用户自定义 blob”可直接承载粒子/数组，不用为每个字段写版本分支；`readPSv` 已证明手写二进制格式的迁移成本很高。
- **不限制解压长度**：实现更少；但恶意/损坏存档可以声明巨大长度导致内存爆炸。200MB 上限是明确的防护取舍（`GameSave.cpp:585-587`）。

## Consequences

- **收益**：
  - 撤销/重做覆盖了模拟的全部状态（含 RNG 状态与 `frameCount`），撤销后继续模拟的随机序列也能复原；`SnapshotDelta` 的 `Forward/Restore` 保持入参不变，可以“撤销到任意历史点再重做回当前”。
  - OPS1 持久格式：12 字节头可在解压前校验尺寸/版本/上限；bzip2 压缩适合文本/重复粒子；BSON 字段可选读取 + 版本分支 + 元素 ID 重映射让旧档可读、缺失元素可控。
  - `Simulation::Save/Load` 同时支持全图与矩形区域，蓝图/粘贴/在线分享共用同一模型。
  - `Snapshot::Hash()` 提供了端到端的确定性校验表面。
- **代价与已知上限**：
  - 快照不含“影响模拟的全局设置”：`Editing.cpp:76-78` TODO 承认牛顿引力启用状态不在历史中；撤销后可能出现“状态回到旧帧但引力仍开/关”的不一致。新项目应把模拟开关纳入快照或在恢复时回滚。
  - `SnapshotDelta` 不覆盖 `signs` 以外的动态结构（`Portalp` 用 Hunk 处理，但 `Sign`/`Authors` 只做整体 SingleDiff），且 `Particle` 逐 14×u32 比较依赖“所有字段 4 字节”的 `static_assert`（`SnapshotDelta.cpp:71-75`）；若 `Particle` 加 `float/double` 混排或非 4 字节字段，需要重写差分器。
  - 读 `OPS1` 时 `partsPos` 与 `parts` 的编解码较复杂（`GameSave.cpp:938-1074` 未逐行细读 `[自述]`）；`readPSv` 旧格式代码长期滞留。
  - 两条路径内存/格式语义并不完全一致（例如 `GameSave` 不直接存 `fighters` 数组而是由 FIGH 粒子重建、`RungState` 仅 OPS1 有），需要维护者明确“哪些状态属于模拟、哪些属于编辑器”。
  - 重访信号：若需要“多人同步/回放录像”，应把 `SnapshotDelta` + RNG 状态扩展为可落盘的帧历史，而不是依赖 OPS1；若 `Particle` 字段布局变化，需要同步更新 `SnapshotDelta` 的比较方式和存档编解码。

## Verification

- 快照/差分：`src/simulation/Snapshot.h:13-50`、`Snapshot.cpp:3-45`、`SnapshotDelta.h:9-81`、`SnapshotDelta.cpp:5-75,100-293`、`src/simulation/Editing.cpp:14-86`、`src/gui/game/GameModel.cpp:569-654`、`src/gui/game/GameController.cpp:174-222`、`src/gui/game/GameView.cpp:1188`。
- OPS1：`src/client/GameSave.h:55-149`、`src/client/GameSave.cpp:206-238,466-606,567-587,2732-2777,2693-2695`；加载链 `src/simulation/Simulation.cpp:44-338,340-479,457-462`。
- 历史 TODO：`src/simulation/Editing.cpp:76-78`。
