# Agent Note: 语义命名：Meaning × NameBase 两步合成与独立随机流

Status: implemented

## Problem

程序化地图的地名不能只是「随机音节拼接」：同一个世界里，港口应带海/河口意象、山城应带高地意象，首都与小镇的构词模式应不同，邻国地名最好与边界相邻的近邻地名有呼应，同一文化的地名要听起来像同一种语言且不重名；重命名某地时，它的邻地、亲子地名的「谁以谁命名」关系要保持一致。同时命名必须确定性可复现，且不能扰动其他系统的随机序列（`Math.random` 已被全局替换为 `Alea(seed)`）。

## Decision

**命名拆成「语义（Meaning）」与「名基（NameBase）」两层，再由纯函数合成。** `Meaning = { pattern, tokens, origin, after?, salt?, own?, gloss? }`，`pattern` 为 10 种构词模式（`proper/feature/modifier-generic/owner-generic/generic-of/compound/relative/description/root-land/modifier-land`，见 `src/data/name-patterns.ts:16-58` 与 `src/types/names.ts:24`）。`Origin` 是某套名基的 id；`tokens` 里的词项或为普通概念（`landmark`、`generic`、`settlement`、`modifier`、`land`…），或为 `~` 前缀的本族词根（`meanings.ts:426`）。合成由 `Meanings.Composition.compose` 完成：以 `base.id|pattern|tokens|salt` 种入随机流，按 strict→loose→any 三档放宽模板要求，按 effort 0..3 逐级截短/省略词根，经 `SoundRules.join` 拼出形态并与该名基的字形贴合度 `fitsBase` 比对，检查 `STUTTER`（叠词）与 `CLIPPED`（截短阈值 2/3、最小长度 3）后返回 `{name, whole}`（`src/model/society/names/meanings.ts:15-20, 163-196, 426`；`docs/domain/semantic-names.md:72-98, 379-382`）。

**名基是真实的词库与音变规则，不是音素表。** `NameBase` 来自 `src/data/name-bases/` 下约 78 个语言文件（81 个引用），含 `bases`（词义到词形）、`grammar`（度/格/纯音变的模板）、`lexicon`、`soundRules`、`settled` 覆盖等；`NameBases` 按需加载被用到的名基（`docs/domain/semantic-names.md:20-44`；`src/model/society/names/names-generator.ts:87-201`）。

**地点侧先读「站点标签」，再按模式权重选词。** `Sites.read(site)` 从 cell 的 h/t/河/湖/海岸/首府/建筑/群系等推导一组 tag（`port/lake/mouth/mountain/plain/forest/marsh/desert/cold/hot/north/…`）与 `LEANINGS` 权重（`src/model/society/names/sites.ts:86-185`；`semantic-names.md:116-163`）。`Toponyms.burg` 在最多 12 次尝试里按 `Lexicon.patternWeight` 加权的模式填词（`SETTLED=0.85`、`LANDMARK=0.3`、`CAPITAL_ROOT=0.2`、`OWN_PEOPLE=0.1`、`WATER_SHARE=0.5` 等常量见 `src/model/society/names/toponyms-generator.ts:83-106`），每次接受名字时再做去重与「像不像本名基」的检查；首府、邻地、河流/湖/海/岛、国家、大陆各有专用入口（`toponyms-generator.ts:289-362, 393-437, 441-499, 598-662`）。

**独立随机流与严格隔离。** `Toponyms.drawFor(seed|type|id|roll)` 为每次调用开隔离的随机流（`toponyms-generator.ts:237-239`），`Meanings` 内部再用 `seeded(...)` 派生（`meanings.ts:359-362`），因此改名不会扰动其他系统的随机结果。未启用语义模式时回落到 `plainMode`：音节链 + 名基后缀，与旧版本观感一致（`toponyms-generator.ts:874-878`）。不可造的伪音节由马尔可夫链 `Corpora`（3-gram、最小切分 3、3-gram 陌生度重抽 12 次）提供（`src/model/society/names/corpora.ts:18-20, 43-72, 108-166`）。

## 机制细节

- `Sites.pickConcept(kind, site, base, tries)` 的「常见度」= 词项权重平方（`sites.ts:215-217`），低权重词是长尾，保证地名多样而不失主调。
- `after` 字段记录「以谁命名」（河流→河口城、子地→母地），`nameIn`/`renamedAfter` 在被指对象改名后重拼派生名（`toponyms-generator.ts:441-499`）。
- 外来名「归化」由 `Appropriation.adapt` 按编辑代价重拼，`Meaning.own` 保留原形，`nameIn` 依据 `saidIn` 重新拼写（`meanings.ts:426`；`docs/domain/semantic-names.md:116-163`）。
- 命名是「尝试 + 接受」循环：不满足长度、贴合度、去重时会加 `salt` 重试，重试耗尽才退到 `proper`（`toponyms-generator.ts:717-725`）。

## Alternatives considered

1. **纯音节链/马尔可夫链命名（`plainMode`）**：实现最简且快，但名称没有语义，港口与山城无法区分，「谁以谁命名」的关系无处承载；项目保留它作为兼容回退而非主路径（`toponyms-generator.ts:874-878`；`docs/domain/semantic-names.md` 对 `plainMode` 的说明）。
2. **LLM/远程生成地名**：能出语义但不可离线、不可复现、成本高，与 FMG「浏览器内离线、同 seed 同结果」的定位冲突（`docs/domain/semantic-names.md:3-18` 的自述目标）。
3. **把语义直接写进名基模板（无独立 Meaning 层）**：少一层结构，但改名、归化、翻译与「以谁命名」的传播都要重算词库，无法做到「调名基不动世界结构」；`Meanings.Composition` 的纯函数设计正是为了把两层隔开（`meanings.ts:163-196`）。

## Consequences

收益：地名可解释、可去重、可跨名基迁移，能随对象重命名/归并/独立而级联更新；随机流隔离避免命名影响地缘生成结果；`proper/feature/...` 十种模式让地名结构一眼可读。代价：真实词库（约 78 个语言文件）体积大，需按需加载与压缩；`compose` 的多档放宽与重试带来 CPU 成本与代码复杂度；`~` 前缀、`after`、`own`、`salt` 等语义约定必须靠文档与测试维持；新语言接入需理解 `grammar/soundRules/lexicon/settled` 四套结构。重访信号：若把命名搬到 Worker 或改流式生成，需保证 `base.id|pattern|tokens|salt` 的种子格式与随机流隔离不变，否则已存档地名的重生成结果会漂移。
