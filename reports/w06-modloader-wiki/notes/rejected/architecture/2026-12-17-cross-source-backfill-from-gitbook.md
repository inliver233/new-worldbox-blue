# Agent Note: 以 GitBook 与 ModLoader 源码仓库回填 wiki 占位页

Status: rejected — 超出 w06 任务“只读本地 wiki 克隆、不读 repos 下其他项目”的范围边界，且未经授权

## Problem

NeoModLoader wiki 的 44 篇中有 24 篇无正文，且 `Home(简体中文).md:3` 指向 GitBook（`https://worldboxopenmods.gitbook.io/mod-tutorial-zh/`），`Mod制作教程主页.md:3` 指向 `.xml` 文档，`Mod制作教程6-资源加载.md:31`、`Mod制作教程7-装备.md:12`、`Mod进阶教程2-监听与处理.md:14`、`Mod进阶教程8-模组重载.md:12,15` 等页面直接链接了 ModLoader 源码路径。仅靠 wiki 无法回答 tick 钩子、AI、地形/Terraform 等核心问题。

## Proposal

在完成 wiki 本地仓库精读后，额外用 curl/WebFetch 抓取 GitBook 中文教程全文与 ModLoader 源码仓库关键文件（`api/IReloadable.cs`、`api/attributes/HotfixableAttribute.cs`、`general/event/listeners/CityCreateListener.cs`、`general/game/ItemAssetCreator.cs`、`utils/SpriteLoadUtils.cs` 等），把占位页对应章节补齐，并在报告中以“源码补充”单列来源。

## Alternatives considered

- **只做本地 wiki 精读并如实披露空缺（最终采用）** — 符合“只读 `web_refs/w06-modloader-wiki/`、严禁访问 repos 下其他项目目录”的硬边界，产出可复核、可离线锚定；代价是核心模拟主题只能写“不适用”，并把 GitBook/源码列为未验证线索。
- **仅抓取 GitBook 网页、不读源码** — 看似风险较低且仍是公开文档，但 GitBook 属于任务界限之外的来源，且与 wiki 内容存在版本差（wiki 停在 2023-12-24），混用会破坏“单一来源可追溯”的锚点体系，故一并否掉。

## Risks

若后续任务书放宽来源边界，可重提本方案，但需满足：明确允许访问的 URL/仓库范围；新增来源单独建锚点前缀（不与 `web_refs/w06-modloader-wiki/` 混引）；对与 wiki 冲突之处标注版本差异。否则不得回填。
