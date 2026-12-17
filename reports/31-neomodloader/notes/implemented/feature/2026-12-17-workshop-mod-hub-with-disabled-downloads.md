# Agent Note: Mod Hub 的 Workshop 目录、串行下载队列与"新下载默认禁用"

Status: implemented

## Problem

WorldBox 的 Steam Workshop 既是 NML 自身的分发渠道，也是社区 mod 的主要来源。此前用户需要在游戏外订阅、再回到游戏目录手动管理文件。NML 希望在游戏内提供统一的 Mod Hub：既能管理本地已装 mod，又能浏览 Steam Workshop、下载/更新/取消订阅、上传 mod。难点有三：Steam 的查询接口只支持少数排序，筛选条件（更新时间、分类、AI 披露、安装状态）在本地才准确；下载过程是异步且可能长时间无进展；更关键的是，从 Workshop 下载的 mod 本质是未审阅的第三方代码，如果下载完成即自动编译执行，用户等于在不知情的情况下运行任意代码。

## Decision

`ModHubWindow` 复用宿主原生 `ScrollWindow` 的 `WindowMetaTabButtonsContainer`，把 `ModManagerPage`（已装 mod）与 `ModBrowserPage`（Workshop）作为两个页签挂入（`ui/ModHubWindow.cs:10-68`）。入口按钮 `NML_ModsList` 由 `UIManager.init` 用 `PowerButtonCreator.CreateWindowButton` 放到 main Tab（`ui/UIManager.cs:21-25`）。页面偏好（排序、筛选、搜索模式、分类、安全提示是否已接受、未完成下载的 Steam 文件 ID）持久化到 `NML/mod_hub_settings.json` 的 `ModHubSettings`，搜索文本刻意为会话级不落盘（`services/ModHubSettings.cs:7-16`、`21-75`）。

浏览侧：`WorkshopCatalog` 在首次使用时构造，拉取所有页（每页最多 50 条，`MaxPages = 40`），每来一页就通知 `Changed`，`generation` 令牌让取消或重新加载后的过期页被丢弃（`services/WorkshopCatalog.cs:32-46`、`81-95`、`134-169`）。`AddItems` 用 `known_ids` 去重并过滤 NML 自身（`WorkshopIds = 3080294469`）（`:171-179`）。过滤、搜索与排序全部在本地由 `ModListingQuery` 完成：`UpdatedWithin` 映射为 7/30/90/365 天，`AIContent` 依据上传标签 `ai-made`/`ai-assisted`/`human authored` 判断，排序支持更新时间、订阅数、Steam 趋势排名（`TrendingRank` 缺失时退回订阅数）、评分、创建时间与名称（`services/ModListingQuery.cs:34-48`、`90-99`、`126-192`）。趋势排序单独再拉一次 `RankedByTrend().WithTrendDays(7)` 的查询建立 `TrendingRank`（`services/ModWorkshopServiceWindows.cs:292-324`、`WorkshopCatalog.cs:101-118`）。

下载侧：`WorkshopDownloadQueue` 是主线程串行的状态机，`DownloadEntry` 持有 `Listing`、`State`（`Queued/Downloading/Installing/Completed/Failed/Cancelled`）、`Progress`、`Error`、`SubscribedByQueue`、`CancelRequested`（`services/WorkshopDownloadQueue.cs:18-59`）。`Enqueue` 对同一未完成条目直接返回旧对象；`RunAsync` 逐条 `ProcessAsync`：必要时订阅、`StartDownload`、轮询 `WaitUntilInstalledAsync`，用 `Downloading|DownloadPending|Installed|Progress` 签名判断是否停滞，超过 `StallTimeout=90s`（忙）或 `IdleTimeout=15s`（闲）判失败，进度只按整百分比通知（`services/WorkshopDownloadQueue.cs:100-110`、`133-144`、`158-228`、`234-266`、`287-293`）。失败或取消时，如果物品不是已安装状态且由队列订阅，则 `RollbackSubscriptionAsync` 退订，避免留下占位（`:268-285`）。持久化层 `WorkshopItemStateCache` 把 Steam 物品状态缓存 5 秒（`services/WorkshopItemStateCache.cs:8-37`）。

安装语义：`ModDownloadService.Install` 被队列在 Steam 安装完成后回调；解析不出 `mod.json` 或类型不是 `NEOMOD` 时返回错误 key；若该 UID 尚未被 NML 认知，则调用 `ModInfoUtils.setModDisabled(uid, true)` 并 `EnsureRecognizedMod`，即**新下载的 mod 一律保存为禁用**，由玩家在 Manage Mods 中手动启用；已认知的 mod 更新时若当前已加载则记入 `restart_pending`，否则 `UpdateFrom` 并 `EnsureNode`（`services/ModDownloadService.cs:204-227`、`112-126`）。若 Steam 在游戏关闭期间完成下载，`findAndPrepareMods` 通过 `pending_downloads` 列表识别并把该 mod 也保存为禁用（`utils/ModInfoUtils.cs:274-285`、`ModHubSettings.cs:66-75`）。用户首次点击下载前会看到"Workshop mod 是未审阅代码"的 `ConfirmWindow`，确认结果写入 `SecurityNoticeAccepted`（`ui/ModBrowserPage.cs:86-101`）。

上传侧：`ModWorkshopService.UploadMod` 把 mod 文件夹（按 `.gitignore` 与内置忽略目录过滤）复制到 `SaveManager.generateMainPath("workshop_upload_mod") + UID`，写回 `mod.json`，生成预览图并按 `AIAttribution/AIBadgeCorner/AIBadgeStyle` 把内嵌的 `b_*.png`/`i_*.png` 徽章合成到缩略图（`services/ModWorkshopService.cs:47-78`、`216-371`）。描述中按规则追加或替换 AI 内容披露段落，并把 `AI-Made`/`AI-Assisted`/`Human Authored` 作为 Workshop 标签与分类标签一起 `WithTag`（`services/ModWorkshopService.cs:80-175`、`ModWorkshopServiceWindows.cs:76-102`、`164-196`）。平台差异由 `IPlatformSpecificModWorkshopService` 抽象，Windows 使用 `Facepunch.Steamworks.Win64`、Unix 使用 `Posix` 版本（`NeoModLoader.csproj:48-55`、`services/IPlatformSpecificModWorkshopService.cs`）。

## Alternatives considered

- **下载完成即编译并启用** — 最强论据是体验最顺滑，用户点一下就能玩；BepInEx 与许多游戏启动器也采用类似默认。被否的原因是这段代码会被 Roslyn 编译并作为宿主进程内程序集执行，没有沙箱与签名；NML 选择"新下载默认禁用 + 首次下载安全提示 + 已加载 mod 更新需重启"把执行时机交还给用户（`ModDownloadService.cs:222-226`、`InstalledMod.cs:80-84`）。
- **把过滤、排序、搜索交给 Steam 查询 API** — 最强论据是省流量、服务端排序结果权威、代码最少。被否的原因是 Steam 只支持少数排序维度，且"是否已安装/是否有更新/AI 标签/分类"等条件依赖本机状态与上传标签，在服务端查询无法保证完整；NML 选择一次会话拉全量（上限 40 页）本地过滤排序，并在趋势排序上另行拉取排名保证一致性（`WorkshopCatalog.cs:26-31`）。
- **依赖 Steam 的 `unsubscribed` 延迟清理并在失败时保留订阅** — 最强论据是失败后用户可重试、少调一次 Steam API。被否的原因是队列为"用户明确点下载"的条目建立了订阅，若下载/安装失败仍保留订阅会造成未安装条目长期占用且 Steam 可能后台重试；因此失败与取消都尝试退订，除非该物品本就已安装（`WorkshopDownloadQueue.cs:268-285`）。
- **用 `DownloadBytesDownloaded` 计算进度** — 最强论据是字节级精确。被否的原因是首次下载时该值读数为 0，`GetItemState` 注释明确改用 `DownloadAmount`（`ModWorkshopServiceWindows.cs:326-342`）。

## Consequences

- **收益**：用户可在游戏内完成浏览、下载、更新、启用、上传全流程；下载失败不会留下半订阅；新下载不会静默执行；AI 披露在标签、描述与缩略图三处一致落地。
- **代价与已知上限**：全量分页拉取在 Workshop 条目很多时受 `MaxPages=40` 限制，超出会置 `ReachedPageCap` 并在底部提示（`WorkshopCatalog.cs:142-146`、`ModBrowserPage.cs:175`）；目录只在会话内加载一次，刷新需手动 `Refresh`（`ModBrowserPage.cs:250-251`）；主线程串行下载使多条队列需要等待前一条完成；`ModWorkshopService` 仍标注 `[Experimental]`（`services/ModWorkshopService.cs:15`）；Windows 上链接 BepInEx 插件需要 `cmd.exe runas` 执行 `mklink /D`，且检测到 BepInEx 插件而本机没有 BepInEx 时会从 GitHub 下载 5.4.22（`utils/ModInfoUtils.cs:293-425`）——这是外部进程与网络依赖，离线或权限受限环境会失败。重访信号：Workshop 条目数超过翻页上限、需要服务端搜索，或宿主/Steamworks 版本变更导致查询接口失效。
