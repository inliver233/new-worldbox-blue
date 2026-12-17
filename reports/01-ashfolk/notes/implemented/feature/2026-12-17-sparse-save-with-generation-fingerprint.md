# Agent Note: 稀疏差分存档与生成指纹守卫

Status: implemented

## Problem

640×640 格世界若把 12 个地形层、8 个地表字段、占用、作物码、植被（容量约 51 万槽）全部写入浏览器 IndexedDB，单档会是数十 MB，自动保存（默认每 60 秒）会频繁产生大对象与卡顿。另一方面，世界本身由种子确定性生成（`src/generation/world-generator.ts:173-330`），理论上下载只需存“种子 + 玩家改动”。但把“生成结果”当作存档基线有一个致命弱点：**任何对生成器的改动都会让旧存档的稀疏差异落到另一座岛上**。项目在 `docs/plan.md:80-101` 自述已经发生过一次：0.6.4 之后的河流改造使旧档把编辑恢复到了新河道上。此外，存档还必须面对改名（植物物种）、删资源（`stone`→`wood`）、新字段缺省、以及“正在结算中”的状态。

## Decision

- **存档只保存种子/选项 + 稀疏差分 + 少量全量**：`SavedWorldState` = `{generationFingerprint, plantSpecies, request, simulation, summary, version: 1}`（`src/simulation/saved-world.ts:204-224`）。`WorldState` 保留一份 `#generatedTerrain`（6 个可编辑层，`src/simulation/world/world-state.ts:52-59, 195`），`WorldSnapshot` 中对这 6 层、5 个稀疏地表字段（`crop/fire/fuel/heat/scorch/trodden`）、`occupancy/cropCodes/canopyFuel/initialCanopyFuel/disturbedDay` 存 `sparseDifference(current, baseline)`；`snow/wetness` 稠密全量；植被因可被玩家改种/移动，存完整通道（`src/simulation/world/world-state.ts:232-272`、`src/world/vegetation-store.ts:423-441`）。
- **读档 = 重新生成 + 应用差分 + 显式恢复顺序**：`loadWorld` 用存档 `request` 调 `generateWorld`，再 `restoreSavedWorld` → `migrateSavedResources` → `Simulation.restore`（`src/workers/simulation-worker-api.ts:160-170`、`src/simulation/saved-world.ts:284-333`、`src/simulation/simulation.ts:375-410`）。恢复顺序固定为 world → 水重算状态 → 导航重建 → 日历/天气/编年史/ID/随机 → 火/余烬/危险区/地表行/植被生长 → 建筑/部落/动物 → 世仇 → 火山/规则/环境/时间 → 黑洞/核弹/龙卷风；依赖方（导航、障碍、床位、袭击者任务、跨桥动物的路线）在之后重建（`src/simulation/simulation.ts:132-184, 375-410`、`src/simulation/society/rivalry/raid-campaigns.ts:130-138`）。
- **生成指纹守卫**：`generationFingerprint(world)` 对 11 个地形层、5 个植被通道（含 `count`）与水体/桥/遗迹/矿藏特征做 `Math.imul` 混合哈希（`src/generation/generation-fingerprint.ts:45-111`），保存为 32 位无符号数（旧档默认 `null`，`src/simulation/saved-world.ts:205`）。加载时若指纹与当前 `generationFingerprint` 及 `legacyFingerprint` 都不等，`hasLandChanged=true`，主线程弹出 `LandChangedDialog`：暂停模拟、`markLandChanged(worldId)` 标记存档，由玩家选择“继续游玩当前地形”或“重新生长”（`src/simulation/saved-world.ts:335-344`、`src/features/saves/land-changed-dialog.tsx:35-59`）。
- **按名字持久化与最小迁移**：植物用 `PLANT_SPECIES_NAMES` 名称表，加载时重映射到当前枚举；缺失物种移除，苗圃与果园/林地地块同步（`src/simulation/saved-world.ts:231-239, 284-332`）；`migrateSavedResources` 把旧 `stone` 库存/工具/武器/携带/战利品换算为 `wood`（`src/simulation/saved-resources.ts:7-80`）；可选字段（`blackHoles/fallingBombs/tornadoes/volcanoes`）缺省按空数组，旧核弹用 `ORIGINAL_BOMB_FALL_TICKS=28`（`src/simulation/saved-world.ts:87-198`、`src/simulation/powers/falling-bombs.ts:6-7, 20`）；`SAVE_VERSION=1` 用 `z.literal(1)` 严格匹配（`src/simulation/saved-world.ts:14, 212`）。
- **一致性守卫在快照之外**：`Simulation.snapshot()` 在 `#hasPendingEdits`（笔刷、抓取、定时任务、待结算水位）时返回 `null`（`src/simulation/simulation.ts:272-278, 340-343`）；`GameSession.saveWorld` 先 `whenIdle`，必要时 `update(0)` 让 worker 冲刷未发命令再等空闲（`src/game/game-session.ts:132-145`）；`WorldSaver` 把 `null` 视为 `busy` 并最多重试 6 次×500ms（`src/features/saves/world-saver.ts:6-7, 40-76`）。主线程用 IndexedDB 两个仓库分离列表元数据与状态（`worlds`/`states`，`src/features/saves/save-database.ts:13-16, 52-56, 116-124`）。

## Alternatives considered

- **全量保存所有地形/地表/植被数组** — 实现最简单，读档不依赖生成器，生成器怎么改都不坏档。代码里 `snow/wetness` 与植被就是这样存的（`src/simulation/world/world-state.ts:243-252`、`src/world/vegetation-store.ts:423-441`）。但 12 个地形层+8 个地表字段全量在 640² 下是“数十 MB/档”，且每个 60 秒自动保存都序列化大数组，体验与存储都吃紧；作者在 `docs/plan.md:100-101` 把“压缩存基础层”列为长期方案，说明这是用工程复杂度换体积的折中，而非认为当前方案最优。
- **逐版本存档迁移脚本** — 可以在保留稀疏差分的同时把旧档“升”到新生成器。项目明确列为不做（`docs/plan.md:689-690`：“No per-version save migrations. Saves keep names, new state has a default, and generation changes are refused by the fingerprint instead of patched.”），因为生成器每次改动都会改变全部地形，写迁移成本高且易错；取而代之是名称表 + 缺省值 + 指纹拒绝。
- **把基础层写进存档并压缩** — 作者在 `docs/plan.md:100-101` 认为是长期正解（“Store the base layers in the save, compressed… decide when saves need to survive generator changes”），尚未实施；见 `notes/rejected/architecture/2026-12-17-per-version-save-migrations.md`。

## Consequences

- **收益**：存档体积随玩家改动量而非地图大小增长；读档重建导出一致的地形/水/植被；指纹把“存档在无声中损坏”变成可见的产品提示；按名字持久化让植物枚举调整不直接崩档；读档顺序保证派生索引一致。
- **代价与已知上限**：① 生成器改动=所有旧档弹窗，玩家只能重开或接受错位；② 快照在玩家连续笔刷/抓取时返回 `null`，自动保存可能多次 busy；③ `snapshot()` 每次需扫描全图做 `sparseDifference`（O(cells)），大岛保存有瞬时开销（`[推断]`）；④ 恢复顺序靠人工维护，新增系统若忘记加入 `snapshot/restore` 或派生重建会静默丢状态；⑤ 植被全量存储使“只改了一棵树”的存档仍然很大；⑥ `version` 严格为 1，未来格式升级还没有迁移框架。
- **重访信号**：若出现“玩家因 land changed 流失”或“存档体积/保存耗时成为投诉”，立即切换到压缩基础层存档；若新增系统需要保存“进行中的动作”，需先改 `snapshot` 的 pending 策略。

## Verification

- 快照/稀疏差分：`src/simulation/world/world-state.ts:232-331`；指纹：`src/generation/generation-fingerprint.ts:45-111`；`hasLandChanged`：`src/simulation/saved-world.ts:335-344`。
- 加载路径：`src/workers/simulation-worker-api.ts:160-170`；恢复顺序：`src/simulation/simulation.ts:375-410`；物种/资源迁移：`src/simulation/saved-world.ts:284-332`、`src/simulation/saved-resources.ts:7-80`。
- 保存状态机：`src/features/saves/world-saver.ts:40-116`；`GameSession.saveWorld`：`src/game/game-session.ts:132-145`；IndexedDB：`src/features/saves/save-database.ts:13-16, 116-124`。
- 测试存在性：`src/simulation/saved-world.test.ts`、`src/generation/generation-fingerprint.test.ts`（存在，未执行）。
