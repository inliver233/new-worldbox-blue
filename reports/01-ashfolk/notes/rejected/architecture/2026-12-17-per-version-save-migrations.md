# Agent Note: 被否路线：为每一版存档写迁移脚本（“踩坑路线”）

Status: rejected — 生成器每次改动都会改全图地形，逐版写迁移成本高且难验证；改用“按名字+默认值+生成指纹拒绝”并在发生真实事故后补守卫

## Problem

Ashfolk 的存档不保存完整世界：`loadWorld` 用存档里的种子与选项重新生成岛屿，再把存档中的稀疏差量贴到重新生成的层上（`src/workers/simulation-worker-api.ts:160-170`、`src/simulation/world/world-state.ts:232-331`）。这套“小存档”依赖一个隐含前提：**生成器对同一 seed 永远产出同一座岛**。但生成器在持续演进——`docs/plan.md:85-91` 自述，0.6.4 之后的河流改造（`b832fd7` 及其修复）改变了岛屿形状，导致 0.6.4 的旧存档把玩家编辑恢复到了“新河道”上。玩家会看到建筑悬空、桥不在河上、田地淹没等错位。路线图与发布节奏里很自然会想到一个方案：既然存档有 `version: 1`（`src/simulation/saved-world.ts:14, 212`），那就**为每个版本写迁移脚本**，把旧档的差量或基础层换算到新生成器。

## Proposal

（被否/踩坑路线的原方案，冻结保留）

1. 引入 `SAVE_VERSION = 2, 3, ...`，每次改动生成器时递增版本，并编写 `migrateV1toV2(state)` 等脚本，把旧档中的地形差量、植被、水位、建筑/田地坐标转换到新地形（或重采样/贴合到新高度）。
2. 保留所有历史生成器分支，以便迁移时按旧版本重新生成旧岛再对齐。
3. 测试上为每个历史版本保留 fixture，验证迁移后的世界与直接运行新版一致。

## Alternatives considered

- **不做逐版迁移：按名字持久化 + 新字段给默认值 + 生成变化由指纹拒绝**（实际选择）—— 其最强理由写在 `docs/plan.md:689-690`：“No per-version save migrations. Saves keep names, new state has a default, and generation changes are refused by the fingerprint instead of patched.” 具体做法：植物存 `PLANT_SPECIES_NAMES` 名称表（`src/simulation/saved-world.ts:231-239, 284-332`），旧资源 `stone` 在加载时迁移成 `wood`（`src/simulation/saved-resources.ts:7-80`），可选字段缺省按空/默认（`blackHoles/fallingBombs/tornadoes/volcanoes`、旧核弹 `durationTicks` 默认 28，`src/simulation/powers/falling-bombs.ts:6-7, 20`）；而生成器变化不做“修补”，改为**保存时记录 32 位生成指纹**（`src/generation/generation-fingerprint.ts:45-111`、`src/simulation/saved-world.ts:205`），加载时重生成并比对，不一致则 `hasLandChanged=true`，主线程弹 `LandChangedDialog` 暂停并标记，玩家选择继续或重开（`src/simulation/saved-world.ts:335-344`、`src/features/saves/land-changed-dialog.tsx:35-59`）。这是“诚实失败并告知”而非“假装可迁移”。
- **全量保存基础层（压缩）** — 从根上摆脱对生成器的依赖：`docs/plan.md:100-101` 认为这是长期正解（“Store the base layers in the save, compressed… It costs a few megabytes per save in IndexedDB; decide when saves need to survive generator changes.”），但当时判断成本（每档数 MB）与收益（大多数玩家不在意生成器微调）不划算，因此只是推迟决定，不是被否。
- **锁定生成器版本（把旧生成器代码留在仓库按需调用）** — 可以让旧档永远可读。但每改一次生成器就要永久保留一份旧代码与测试 fixture，维护与包体都会膨胀，且与“生成器只朝更好迭代”的方向冲突。

## Consequences

（踩坑路线的真实后果与从实际选择得到的教训）

- **真实事故的代价**：0.6.4 的旧档在河流改动后错位（`docs/plan.md:87-89`），这是实际发生过的问题；指纹守卫与提示框是事后补的（`DOCS-DELTA.md:11` 记录 0.8.x 指纹覆盖植被与群系）。在守卫之前，存档的正确性没有任何保护。
- **选择“不迁移”的代价与上限**：任何生成器改动（包括改变默认 `shrubDensity/slopeRounding`、植被撒布规则、河流参数、生物群系阈值）都会让所有旧档进入 `land changed` 流程，玩家只能接受错位或重开；指纹是 32 位，理论上存在碰撞（`[推断]` 概率极低但非零）；旧档没有指纹时只能靠“≥90% 河流点是否在河上”的启发式判断（`src/simulation/saved-world.ts:241-266`）。`legacyFingerprint` 只针对含 `Boulder` 的旧物种表（`saved-world.ts:280-282`）。
- **重访信号与教训**：若未来上线付费存档/云存档或发布“长期经营”模式，必须执行“压缩存基础层”而非逐版迁移；任何改生成器的 PR 必须在发布说明声明“旧岛屿会提示地形已变”（`docs/plan.md:91-94` 的规则）。自研项目若早期就采用“种子+差分”存档，最好从第一天把基础层压缩存档或把生成器版本纳入存档一并设计，避免重走这段补丁路。
