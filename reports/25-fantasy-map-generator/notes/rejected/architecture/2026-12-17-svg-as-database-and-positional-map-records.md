# Agent Note: 以 SVG 自身作数据库 + 行下标存档记录（被否路线）

Status: rejected — 把渲染结果当数据源导致数据无类型、与绘制强耦合、版本迁移与局部编辑脆弱，FMG 在 v1.149 起的 TypeScript 迁移中改为「数据记录 + 渲染输出物」并保留弃用占位下标以兼容旧存档（`docs/updates/v1.149.0/v1.149.0 - Desktop App and the TypeScript Migration.md:85-120`；`src/services/io/save.ts:148-215`）。

## Problem

早期 FMG 把地图状态直接写进导出的 SVG（节点属性与文本标注即数据），加载时再反解析回内存；存档是「每个系统占一行、以固定下标顺序排列」的记录流（0 头、1 options、3 biomes、5 临时 SVG、6 gridGeneral、7–11 grid 数组、12–15 功能实体、16–28 pack cell 数组、29–30 religions/provinces、32 rivers…）。这套格式在「浏览器单页、字段少、只有前端」时写起来快，但要支撑多端（桌面 Electron、移动端）、多人编辑、schema 校验和长期兼容时，问题集中暴露：SVG 节点没有类型，节点顺序与字符属性随渲染细节变化；行下标一改，旧存档就读错位；系统之间靠全局 `pack/grid/options/styles` 隐式耦合。

## Proposal

沿用旧路线并只做局部修补：继续以 SVG 作为导出与持久化的单一载体，在节点上增加 `data-*` 属性承载新字段；存档继续是「按系统分行 + 固定下标」的文本，遇到废弃字段保留空行占位；版本迁移用运行时逐行补字段的「模糊修补」脚本，在加载时根据长度与已知前缀猜测旧字段含义，不做显式版本化。

## Alternatives considered

1. **保留 SVG-as-database，仅补 `data-*` 与校验**：改动最小、旧文件零转换，但数据仍与 DOM/渲染样式耦合，任何绘制变化都可能改变序列化内容；非浏览器端要解析 SVG 才能拿到数据，测试也无法脱离 DOM 构造世界。否决理由直接见作者自述「using its own drawing as a database」（`docs/updates/v1.149.0/...md:85-120`）与现行保存流程中对临时节点的剥离代码（`src/services/io/save.ts:100-121`）。
2. **一次性切换为纯 JSON 对象存档、丢弃旧格式**：模型最干净，但用户积累的 `.map` 全部作废，社区地图无法继承；FMG 选择保留行记录格式，同时在 `load.ts` 中做版本分诊（新于当前版本拒绝、过旧如 <0.70 拒绝、落后则经 `auto-update.ts` 的 `isOlderThan` 迁移，`src/services/io/load.ts:166-231`；`src/services/io/auto-update.ts:131-180`），并为废弃的下标留空占位（`save.ts:151-215` 中编号 2、4、23、28、31、33、41、45 的空字符串）。
3. **把模型改成单一 `map` 对象（当前仍在推进的方向）**：这是 `docs/architecture/future-data-model.md:3-10` 与 `docs/architecture/architecture.md:891-899` 列出的未来项，能消除 `pack/grid/options/styles` 四个全局耦合，但迁移横跨 200+ 文件与 4 万行测试，只能渐进进行；本项目将其视为「尚未完成的正确方向」，而非本次可落地的替代。此条为对路线图文档的归纳。

## Consequences

否决旧路线的代价：0.70 以前的老地图被明确拒绝加载，用户需要先用旧版导出再导入（`load.ts:186` 附近对 ancient 版本的分支）；行下标格式永久冻结了一组「空占位」，新字段只能追加到末尾且不能重排；`auto-update.ts` 成为 2700 行的兼容负担。收益：数据源（`.map` 行记录与内存 typed array）与渲染输出（SVG 字符串）分离后，存档可被校验、导出可被剥离临时节点、加载可走 `Grid.rebuildGraph` → `Pack.generate` → `Features.markupPack` 的确定性重建管线（`load.ts:270-463`）；同一份数据可以喂给 SVG、Canvas 与 3D 三种渲染器。触发条件与防线：只有「旧格式无法通过版本分诊修复」或「需要删除废弃下标」时才重新讨论格式，届时必须同时更新 `versioning.ts` 的 `VERSION` 与 `load.ts` 的版本判断，而不是在渲染代码里打补丁。
