# C 盘空间审计与清理/迁移方案（只读诊断报告）

> 审计时间：2026-12-17 18:24–19:00（本机实时观测）
> 审计方式：**全程只读**（`df`/`fsutil`、PowerShell `Directory.EnumerateFiles` 统计、`du`、目录列表、mtime 统计）；未读取任何凭据、密钥、聊天记录或 transcript 内容；未删除/移动/修改任何文件。
> 结论先行：**C 盘当前仅剩约 1.4 GiB（100%）**；最大可安全回收项为百度网盘 P2P 缓存（6.08 GB）、腾讯遗留 Temp（3.28 GB）、QQ 旧缓存（3.13 GB）、各类可重建开发缓存（约 10 GB）与 20 个应用 updater 安装包缓存（约 4.5 GB）。**保守可自动批准的低风险项合计约 10 GB；关闭相关应用后可再释放约 18 GB；迁移/需用户确认项另有约 30–35 GB。** 本工程 harness 的 transcript 正在 `C:\Users\inliver\.claude\projects\E---worldbox---------\0044d7c0-…\subagents` 高速增长（审计期间从 516 MB / 304 文件涨到 562 MB / 320 文件），是导致 C 盘再次写满的高风险源，需在会话结束后归档到 E 盘。

---

## 0. 磁盘总览

| 盘符 | 总容量 | 已用 | 可用 | 使用率 |
|---|---|---|---|---|
| C: | 200.0 GiB（214,749,409,280 B） | 193.5 GiB（207,775,145,984 B） | **1.41 GiB（1,512,161,280 B）** | 100% |
| E: | 1.9 TB | 1.7 TB | **约 195–200 GB** | 90% |

- `fsutil volume diskfree C:` 实测可用 1,512,161,280 字节（约 1.41 GiB）；`df -h` 显示 1.4G Avail。
- 卷影副本（VSS）占用 **0 字节**（`vssadmin list shadowstorage`），不存在还原点占用。
- `C:\$Recycle.Bin`：2 项，约 0 MB。
- **页面/休眠文件**：`C:\pagefile.sys` 不存在；页面文件位于 **`D:\pagefile.sys`**（`Win32_PageFileUsage`：AllocatedBaseSize=21021 MB，CurrentUsage≈2852 MB，PeakUsage≈3716 MB，手动管理）。**休眠未启用**，`C:\hiberfil.sys` 不存在。C 盘仅有 `C:\swapfile.sys`（256 MB，系统托管，勿动）。→ **C 盘在页面/休眠文件上无可回收空间。**
- Windows Update 缓存 `C:\Windows\SoftwareDistribution` 合计 **48 MB**（Download 目录 mtime 2026-12-17 15:32），已很小，无需处理。
- `C:\Windows\Temp`：162 MB / 165 文件，仅 2 个文件早于 7 天（合计 0 MB）；`C:\Users\inliver\AppData\Local\Temp`：25 MB / 1605 文件（最旧 2026-10-17，558 个文件早于 7 天但仅 0.6 MB）。→ C 盘 Temp 已基本被清过，可回收量很小；本机 `TEMP`/`TMP` 环境变量指向 **`E:\exe-reverse\_work\tmp`**（位于 E 盘，正常）。

### 顶层占用概览（约数，单位 GB = GiB）

| 位置 | 约占用 | 主要构成（子项实测） |
|---|---|---|
| `C:\Users\inliver` | **~106** | AppData 74.9（Local ~30.6 / Roaming ~44 / LocalLow ~1.2）；Downloads 4.9；Pictures 4.2；go 3.5–3.8；Documents 3.4；.cursor 2.5；.codex 2.3；.vscode 2.3；.codex.bak 1.8；.rembg 1.6；.cache 1.1；.claude 0.6（持续增长）；PycharmProjects 0.55；Desktop 0.5；Saved Games 0.43；.pi 0.34；.bun 0.31；.nuget 0.29；其余小目录/文件约 1.5 |
| `C:\Windows` | **~40** | System32 14.0；WinSxS 9.5；Installer 5.2；assembly 4.3；SysWOW64 1.9；Microsoft.NET 1.0；SystemApps 0.9；Fonts 0.7；symbols 0.23；SystemResources 0.2；Temp 0.16；Speech/OneCore 0.3；servicing 0.15（WinSxS 含硬链接，可能有重复计数） |
| `C:\Program Files` | **~37** | WindowsApps 16.4；Microsoft Office 6.0；NVIDIA Corporation 2.9；dotnet 1.6；WSL 1.2；Electronic Arts 1.2；PlasticSCM5 0.9；Java 0.8；LibreOffice 0.7；PowerToys 0.6；OneDrive 0.6；Google 0.5；SQL Server 0.43；iTunes 0.41；Common Files 0.40；PowerShell 0.28；Go 0.22；ldplayer9box 0.20 + 其余 40 余目录约 2 |
| `C:\Program Files (x86)` | **8.9** | Microsoft 2.2；NVIDIA Corporation 1.1；Microsoft SDKs 0.9；Reference Assemblies 0.8；Tencent 0.7；Google 0.6；Ubisoft 0.55；dotnet 0.46；Windows Kits 0.43；Common Files 0.4 等 |
| `C:\ProgramData` | **6.9** | Microsoft 2.0（Windows Defender 0.93、Search 0.83）；NVIDIA Corporation 1.7（NVIDIA App 0.97、Nsight 0.53）；Lenovo 0.6；Kaspersky Lab Setup Files 0.48（2026-01-07）；Package Cache 0.40；SogouInput 0.27；NVIDIA 0.22；leigod 0.21；chocolatey 0.16 等 |
| `C:\Recovery` | **3.7** | 系统恢复映像（保留） |
| `C:\Python314` | **2.8** | Python 3.14 运行时（保留） |
| `C:\XboxGames` | **1.9** | Xbox/PC 游戏（保留，如不需要请走正规卸载） |
| C 根其他 | ~1.2 | RegBackup 0.31、MinGW 0.16、UnlockTool 0.15、swapfile 0.25、Config.Msi 0.03、MemeSense 0.01 等 |

> 说明：C 盘已用 193.5 GiB；上表因 NTFS 硬链接（WinSxS/WindowsApps）、junction 与四舍五入，简单相加略高于实际值。`C:\Documents and Settings` 是指向 `C:\Users` 的 junction，非真实占用，不计入。

---

## 1. 用户目录 Top 20（实测大小 + 最近 mtime）

> 来源：PowerShell 全量文件枚举（`C:\Users\inliver` 顶层实测，排除 junction 重复计数）+ `du` 交叉验证。`du` 对占用中/锁定文件会低估，冲突处以 PowerShell 为准。

| # | 目录 | 大小 | 最近 mtime | 是什么 |
|---|---|---|---|---|
| 1 | `C:\Users\inliver\AppData\Roaming\Tencent` | 12.36 GB | 2026-12-17 | 腾讯系数据：QQ 4.92、OD 3.37（几乎全是 Temp）、xwechat 1.67、WeChat 1.01、DeskGo 0.69、WeMeet 0.52、WeGame 0.13 |
| 2 | `C:\Users\inliver\AppData\Local\Microsoft` | 6.97 GB | 2026-12-17 | Edge 2.69、Office 0.89、OneDrive 0.88、vscode-cpptools 0.50、Olk 0.37、Windows 0.33 |
| 3 | `C:\Users\inliver\AppData\Roaming\baidu` | 6.23 GB | 2026-11-17 | 百度网盘内核：`.accelerate` 6.08 GB（P2P 分块缓存） |
| 4 | `C:\Users\inliver\Downloads` | 4.91 GB | 2026-12-08 | 下载文件（Telegram Desktop 1.13、Everything 数据库 0.40、毕业照-原图.zip 0.33、微信/网盘 APK、Steam++ 0.17 等） |
| 5 | `C:\Users\inliver\Pictures` | 4.15–4.2 GB | 近期 | `Screenshots` 约 4.2 GB（截图，用户数据） |
| 6 | `C:\Users\inliver\AppData\Roaming\npm` | 3.89 GB | 2026-12-17 | npm 全局包（129,374 文件）：`@anthropic-ai` 609 MB、`@openai` 469、`@google` 457、`@slidev` 363、`opencode-ai` 329、`oh-my-opencode` 278、`@jshookmcp` 201、`@vue` 176、`.opencode-ai-DbRfqXTm` 150、`@earendil-works` 118 等 |
| 7 | `C:\Users\inliver\go` | 3.5–3.8 GB | 近期 | `go\pkg`（Go 模块缓存）约 3.8 GB + `go\bin` 45 MB |
| 8 | `C:\Users\inliver\Documents` | 3.38 GB | 近期 | `HiSuite` 2.17、`My Games` 0.89、`leidian9` 0.19、刺客信条奥德赛存档 0.07 等 |
| 9 | `C:\Users\inliver\AppData\Roaming\Reqable` | 3.15 GB | 2026-10-19 | `capture` 2.8–2.97 GB（抓包会话历史，45,901 文件，2026-10-16~18） |
| 10 | `C:\Users\inliver\AppData\Local\Packages` | 3.03 GB | 2026-12-17 | UWP 应用数据：SnapHutao 1.18、`Claude_pzs8sxrjxfjjc` 0.53、Microsoft.4297127… 0.46、Client.CBS 0.30 等 |
| 11 | `C:\Users\inliver\.cursor` | 2.52 GB | 2026-12-17 | `extensions` 2.69 GB（47 个扩展目录，du 实测）/ PS 2.52 GB |
| 12 | `C:\Users\inliver\AppData\Roaming\DingTalk` | 2.81 GB | 2026-06-24 | 钉钉数据：`3096726827_v2` 2.16 GB（最旧 2022-09，最新 2026-05）、plugins 0.49、log 0.09 |
| 13 | `C:\Users\inliver\AppData\Roaming\5E对战平台` | 2.76 GB | 2026-08-05 | `maps` 1.45、`demo` 0.57、Cache 0.22、Code Cache 0.17 |
| 14 | `C:\Users\inliver\AppData\Local\ms-playwright` | 2.33 GB | 2026-08-03 | Playwright 浏览器二进制（可重装） |
| 15 | `C:\Users\inliver\.codex` | 2.28–2.36 GB | 2026-12-14 | `sessions` 1.35 GB、`.sandbox-bin` 0.37、`logs_2.sqlite.bak-20260623` 0.13、`.tmp` 0.12 |
| 16 | `C:\Users\inliver\.vscode` | 2.27–2.40 GB | 2026-12-17 | `extensions` 2.32 GB（33 个扩展目录） |
| 17 | `C:\Users\inliver\.codex.bak-20260421` | 1.76–1.80 GB | 2026-04-21 | 2026-04-21 的 `.codex` 整目录备份（5,470 文件，全部同日） |
| 18 | `C:\Users\inliver\AppData\Local\Discord` | 1.75 GB | 2026-12-17 | 旧版本 `app-1.0.9273` 0.48 + `app-1.0.9274` 0.48 + `phoenix-2.0.101652` 0.68 + packages 0.11 |
| 19 | `C:\Users\inliver\AppData\Local\Programs` | 1.70 GB | 2026-11-20 | `Python` 1.52 GB（已安装程序，保留）、OCS Desktop 0.29 |
| 20 | `C:\Users\inliver\.rembg` | 1.61–1.65 GB | 近期 | `models`：birefnet-general 0.93、birefnet-general-lite 0.21、isnet 系列 0.34、u2net 0.17（可迁移/可按需重下） |

并列接近：`C:\Users\inliver\AppData\Roaming\Wmpvp` 1.65 GB（`demo` 1.64 GB，CS2 回放）、`C:\Users\inliver\AppData\Roaming\BaiduNetdisk` 1.61 GB（Cache 0.29）、`C:\Users\inliver\AppData\LocalLow\SogouPY` 619 MB（搜狗输入法词库/用户数据，2026-12-17 仍在写，保留）、`C:\Users\inliver\PycharmProjects` 0.55 GB（pythonProject10/11/12 各约 0.15）。

### AppData\Local 其他重要项（实测）

| 路径 | 大小 | mtime | 说明 |
|---|---|---|---|
| `AppData\Local\npm-cache` | 1.02 GB（9,461 文件，最旧 2026-10-21） | 2026-12-17 | npm/npx 缓存（可重建，含 npx 缓存） |
| `AppData\Local\camoufox` | 0.96 GB | 2025-05-14 | 反指纹浏览器二进制（可重装） |
| `AppData\Local\Google` | 0.71 GB | 2026-12-17 | Chrome：Default 520 MB（Cache 252、Code Cache 72） |
| `AppData\Local\pip` | 0.64 GB（240 文件，最旧 2026-11-19） | 2026-12-15 | pip 下载缓存（可重建） |
| `AppData\Local\OpenAI` | 0.63 GB | 2026-12-16 | Codex 应用数据（保留/需确认） |
| `AppData\Local\b1` | 0.59 GB | 2024-11-01 | 历史应用数据（未识别，勿自动删） |
| `AppData\Local\Tencent` | 0.57 GB | 2026-12-17 | 腾讯客户端运行数据 |
| `AppData\Local\Sideloadly` 0.56、`GaiaSWEntry` 0.55、`NRC` 0.50、`atk-v-hub-updater` 0.49、`JetBrains` 0.49、`TslGame` 0.41、`OfficePLUS` 0.37 | — | — | 其中 `*-updater` 为安装包缓存（见候选表） |
| `AppData\Local\pypoetry` | 0.39 GB | 2025-06-28 | `Cache` 394 MB（Poetry 缓存，可重建） |
| `AppData\Local\go-build` | 0.38 GB | 2026-12-15 | Go 构建缓存（可重建） |
| `AppData\Local\pnpm-cache` | 0.11 GB（最旧 2023-12-22） | 2026-11-17 | pnpm 缓存（可重建） |
| `AppData\Local\CrashDumps` | 0.19 GB（10 文件） | 2026-12-14 | Tobii 6×29.5 MB、QQ 9.1 MB、adb 3×0.9 MB 崩溃转储 |
| `AppData\Local\Microsoft\vscode-cpptools` | 0.50 GB | — | C/C++ 扩展按哈希缓存目录（旧版本可清） |
| `AppData\Local\Microsoft\Edge\User Data\Default\Cache` / `Code Cache` / `Service Worker` | 220 / 205 / 84 MB | 近期 | Edge 浏览器缓存（通过浏览器清理） |

### AppData\Roaming 其他重要项（实测）

| 路径 | 大小 | mtime | 说明 |
|---|---|---|---|
| `Roaming\Tencent\OD\Temp` | 3.28 GB（1376 文件，最旧 2022-10-24，**最新 2023-11-08**） | 2023-11-08 | 腾讯客户端 OD 模块遗留临时文件，已 3 年未更新 → 低风险可清 |
| `Roaming\Tencent\QQ\Temp` / `webkit_cache` / `AuTemp` | 1.27 GB / 1.19 GB / 0.67 GB（最新分别 2024-08-03 / 2024-08-01 / 2024-08-03） | 2024-08 | QQ 旧缓存，2024-08 后未再写 |
| `Roaming\Tencent\QQ\libcef` | 0.96 GB（最新 2023-12-31） | 2023-12-31 | QQ 内置 CEF 运行库（不是临时文件，勿自动删） |
| `Roaming\Tencent\xwechat\xplugin` / `radium` / `log` | 812 / 703 / 149 MB | 2026-12-17 | 微信 4.0 运行插件/日志（log 可清，插件保留） |
| `Roaming\Tencent\WeChat\XPlugin` | 978 MB | 2026-12-17 | 微信旧版运行插件（若已升级到 xwechat 可能为旧版残留，需确认） |
| `Roaming\baidu\BaiduYunKernel\.accelerate` | 6.08 GB（1754 文件，2026-04-23~2026-11-17） | 2026-11-17 | 百度网盘 P2P 加速分块缓存（哈希命名） |
| `Roaming\Reqable\capture` | 2.80–2.97 GB（45,901 文件，2026-10-16~18） | 2026-10-18 | Reqable 抓包会话记录（用户数据，建议迁移/让用户确认） |
| `Roaming\DingTalk\3096726827_v2` | 2.16 GB（3,289 文件） | 2026-05-20 | 钉钉账号数据/缓存；`log` 89 MB、`holmeslogs` 11 MB |
| `Roaming\Cursor\WebStorage` | 817 MB（6,813 文件，最旧 2024-10-19，最新 2026-02-02） | 2026-02-02 | Cursor 内置浏览器本地存储（可随扩展迁移/保留） |
| `Roaming\Cursor\CachedExtensionVSIXs` / `Roaming\Code\CachedExtensionVSIXs` | 0.28 / 0.37 GB | — | 编辑器扩展安装包缓存（可清） |
| `Roaming\Discord` | 1.75 GB | 2026-12-17 | 含 2 个旧版本（各 477 MB） |
| `Roaming\5E对战平台\maps` / `demo` | 1.45 GB / 568 MB | 2026-08 | 平台地图与比赛回放（游戏数据，可迁移） |
| `Roaming\Wmpvp\demo` | 1.64 GB | 2026-03-10 | 完美世界竞技平台 CS2 回放（可迁移/游戏内清理） |
| `Roaming\BaiduNetdisk\Cache` | 285 MB | 2026-11 | 网盘客户端缓存 |
| `Roaming\Code` | 885–892 MB | 2026-12-15 | `CachedExtensionVSIXs` 367 MB、User 173 MB、WebStorage 118 MB、Crashpad 99 MB、Cache 65 MB |
| `Roaming\Cursor` | 1.32–1.36 GB | 2026-02-02 | 见上 |

### AppData\Local 下的 updater 安装包缓存（实测，共 20 个，合计约 4.5 GB）

`adspower_global-updater` 556 MB（2025-12-14）、`perfectworldarena-updater` 549（2024-12-28）、`atk-v-hub-updater` 495（2024-10-14）、`cherrystudio-updater` 462（2026-08-12）、`5eclient-updater` 352（2025-04-21）、`@zcodedesktop-updater` 283（2026-08-15）、`vgn-drive-updater` 210（2023-09-11）、`mihomo-party-updater` 201（2025-11-30）、`lx-music-desktop-updater` 154（2024-02-12）、`xyz.chatboxapp.app-updater` 151（2026-01-05）、`atk-hub-updater` 146（2025-12-21）、`adrive-desktop-updater` 139（2023-07-19）、`casemove-updater` 129（2023-11-10）、`quark-cloud-drive-updater` 125（2024-07-21）、`qq-chat-updater` 116（2023-02-03）、`luketv-updater` 106（2026-09-13）、`qq_guild-updater` 100（2022-09-06）、`star-rail-tools-updater` 82（2024-05-18）、`ocs desktop-updater` 80（2023-10-19）、`desktop-updater` 78（2024-01-06）；另有 `cursor-updater`、`ai-novel-editor` 等同类目录。
样例内容（`adspower_global-updater`）：`installer.exe` 291 MB + `pending\`，即下载后未清理的更新安装包。**清理时只删 `installer.exe`（及旧 pending 内容），保留目录本身。**

---

## 2. 本工程 / harness 相关占用（重点）

| 项 | 位置 | 大小 / 状态 |
|---|---|---|
| 本工程 transcript 根 | `C:\Users\inliver\.claude\projects\E---worldbox---------\` | 约 585–620 MB，**审计期间持续增长**；全部文件 mtime 均为 2026-12-17 |
| 其中：当前会话主 transcript | `…\0044d7c0-9603-485c-9575-34d9a733c30c.jsonl` | 12.7 MB → 13.4 MB（增长中） |
| 其中：当前会话 subagents | `…\0044d7c0-9603-485c-9575-34d9a733c30c\subagents\` | **516 MB / 304 文件 → 562 MB / 320 文件（18:37→18:58）**；单文件最大 10.8 MB；全部为 2026-12-17 当天 |
| 其中：tool-results | `…\0044d7c0-…\tool-results\` | 6 MB / 115 文件 |
| 其中：历史小会话 | 同目录下 5 个 `*.jsonl` + `memory\` | 合计约 1.4 MB（2026-12-17 16:32–16:38） |
| 其他工程目录 | `.claude\projects\` 下另 9 个目录（E------、E--tihu 等） | 合计约 8 MB |
| `.claude` 配置/技能/插件 | `skills` 2 MB、`plugins` 18 MB、`transcripts` 9 MB、`backups` 13 MB、`setting备份` 1 MB | 保留，勿动 |
| `.claude\downloads` | `claude-2.0.37-win32-x64.exe` 85,189,988 B（2025-11-13） | 旧版安装包，82 MB，可清 |
| Claude 桌面应用数据 | `AppData\Local\Packages\Claude_pzs8sxrjxfjjc` | 532 MB（用户数据，保留） |
| Claude CLI 全局安装 | `AppData\Roaming\npm\node_modules\@anthropic-ai` | 609 MB（正在使用，保留） |
| npx 缓存 | `AppData\Local\npm-cache` | 1.02 GB（可清，重建即可） |
| 是否在 C 盘有 `AppData\Local\Claude*` / `Anthropic*` | `AppData\Local\Claude`、`AnthropicClaude`、`claude-code` 均**不存在**；`claude-cli-nodejs` 为 0 文件；`AppData\Roaming\Claude` 不存在 | 无额外日志目录 |
| 工程自身文件 | 位于 `E:\新worldbox项目调查\参考项目` | 不占 C 盘 |
| 进程 TEMP | `TEMP=TMP=E:\exe-reverse\_work\tmp`（E 盘） | 正常，不占 C 盘 |

**结论**：C 盘与 harness 相关的占用几乎全部来自 `C:\Users\inliver\.claude\projects\E---worldbox---------\0044d7c0-…`（当前活动会话的 subagent transcript）。由于 HOME 在 C 盘，所有子智能体的 jsonl 都实时写到这里；当并发子智能体多、单个 transcript 大（最大 10.8 MB）时，一轮会话即可增长数百 MB～数 GB，是这次 ENOSPC 的最可能直接推手之一（另一个是百度网盘/腾讯缓存长期积累）。

---

## 3. 清理 / 迁移候选总表

> 风险级别：低 = 可重建缓存/陈旧临时文件，删除不影响功能；中 = 可能影响首次启动速度/需关闭应用/含用户数据需确认；高 = 系统或用户核心数据，不建议动。
> 大小单位：GB（GiB，取实测约值）。

### 3.1 低风险可清理（缓存 / Temp / 陈旧遗留）

| # | 路径 | 大小 | 是什么 | 为何可清 | 风险 | 动作 | 建议命令/方式 |
|---|---|---|---|---|---|---|---|
| L1 | `C:\Users\inliver\AppData\Roaming\Tencent\OD\Temp` | **3.28 GB** | 腾讯 OD 模块临时目录（1376 文件） | 最后修改 2023-11-08，3 年未动 | 低 | 清理（先备份清单） | 见 §4 模板 A；建议先 `Move-Item` 到 `E:\archive\` 观察 |
| L2 | `C:\Users\inliver\AppData\Local\npm-cache` | **1.02 GB** | npm/npx 下载缓存（9461 文件） | 可 `npm cache clean --force` 重建 | 低 | 清理 | `npm cache clean --force`（或删 `_cacache`） |
| L3 | `C:\Users\inliver\AppData\Local\pip` | **0.64 GB** | pip 下载/构建缓存（240 文件） | 可重建 | 低 | 清理 | `pip cache purge` |
| L4 | `C:\Users\inliver\AppData\Local\go-build` | **0.38 GB** | Go 编译缓存 | 可重建 | 低 | 清理 | `go clean -cache` |
| L5 | `C:\Users\inliver\go\pkg`（模块缓存） | **3.8 GB** | Go module cache | `go clean -modcache` 可重建（需网络重下） | 低–中 | 清理（确认近期不离线构建） | `go clean -modcache` |
| L6 | `C:\Users\inliver\AppData\Local\pypoetry\Cache` | **0.39 GB** | Poetry 缓存 | 可重建 | 低 | 清理 | `poetry cache clear --all .` 或删 `Cache\*` |
| L7 | `C:\Users\inliver\AppData\Local\pnpm-cache` | **0.11 GB** | pnpm 缓存（最旧 2023-12） | 可重建 | 低 | 清理 | `pnpm store prune` |
| L8 | `C:\Users\inliver\.cache` | **1.09 GB** | puppeteer 601 MB、chrome-devtools-mcp 196、pre-commit 136、selenium 116、torch 45 | 均会自动重新下载/重建 | 低 | 清理 | 删各子目录内容（保目录）；若近期要用 puppeteer 可保留 puppeteer |
| L9 | `C:\Users\inliver\.nuget` | **0.29 GB** | NuGet 包缓存 | 可重建 | 低 | 清理 | `dotnet nuget locals all --clear` |
| L10 | `C:\Users\inliver\.bun` | **0.62 GB**（40,547 文件，2026-01~03） | Bun 安装缓存 | 可重建 | 低 | 清理 | 删 `install\cache` 内容（保留 `bin`） |
| L11 | `C:\Users\inliver\AppData\Local\CrashDumps` | **0.19 GB** | 10 个崩溃转储（Tobii/QQ/adb） | 2026-12-13~14 崩溃转储，排障用不到 | 低 | 清理 | 删 `*.dmp`（或先移到 E 盘） |
| L12 | `C:\Users\inliver\AppData\Local\Microsoft\vscode-cpptools` | **0.50 GB** | C/C++ 扩展旧哈希缓存 | 旧版本缓存，可重建 | 低 | 清理旧哈希目录 | 保留最新目录，其余移到 E |
| L13 | `AppData\Roaming\Code\CachedExtensionVSIXs` + `AppData\Roaming\Cursor\CachedExtensionVSIXs` | **0.65 GB** | VS Code / Cursor 扩展 VSIX 安装包缓存 | 可重新下载 | 低 | 清理（关闭编辑器） | 删两目录内 `*.vsix` |
| L14 | Edge 缓存：`…\Edge\User Data\Default\Cache` 220 MB + `Code Cache` 205 MB + `Service Worker` 84 MB；Chrome：`Cache` 252 MB + `Code Cache` 72 MB | **0.83 GB** | 浏览器缓存 | 浏览器自带清理即可 | 低 | 清理（关闭浏览器或走设置→清除浏览数据） | 设置中"缓存的图片和文件" |
| L15 | `C:\Windows\Temp` + `C:\Users\inliver\AppData\Local\Temp` | **0.18 GB** | 系统/用户临时文件 | 大多可删；但量很小 | 低 | 清理（仅 >7 天且非占用） | 见 §4 模板 B |
| L16 | `C:\Users\inliver\.claude\downloads\claude-2.0.37-win32-x64.exe` | **0.08 GB** | 旧版 Claude 安装包（2025-11） | 旧版本安装包 | 低 | 清理/移 E | `Move-Item` 到 `E:\archive\` |
| L17 | `C:\Users\inliver\AppData\Local\Microsoft\Edge\User Data\Default\Cache`（已含 L14） | — | — | — | — | — | — |

### 3.2 低–中风险（建议关闭对应应用后清理 / 先移 E 观察）

| # | 路径 | 大小 | 是什么 | 为何可清 | 风险 | 动作 | 建议命令/方式 |
|---|---|---|---|---|---|---|---|
| M1 | `C:\Users\inliver\AppData\Roaming\baidu\BaiduYunKernel\.accelerate` | **6.08 GB**（1754 文件，2026-04-23~11-17） | 百度网盘 P2P 加速分块缓存 | 缓存数据；清除后下次下载可能重新拉取/略慢，不影响账号文件 | 中 | 关闭百度网盘后清理；**若有未完成下载先暂停/完成** | 结束 `BaiduNetdisk*`/`BaiduYunKernel*` 进程后，先 `Move-Item` 到 `E:\archive\baidu-accelerate`，确认网盘正常再决定删 |
| M2 | `C:\Users\inliver\AppData\Roaming\Tencent\QQ\Temp`（1.27 GB）+ `webkit_cache`（1.19 GB）+ `AuTemp`（0.67 GB） | **3.13 GB** | QQ 旧版临时/网页缓存/音频临时文件 | 最新修改 2024-08，QQ 已长期未写这些目录 | 中（QQ 若在运行可能占用） | 关闭 QQ 后清理 | 先 `Move-Item` 到 `E:\archive\qq-cache`；`libcef`（0.96 GB）**不要删** |
| M3 | `AppData\Local\*\*-updater\installer.exe`（20 个 updater 目录） | **约 4.5 GB** | 各应用下好的更新安装包（`installer.exe` + `pending\`） | 安装完即为垃圾；多数为 2023–2025 年旧包 | 低–中 | 关闭对应应用后只删 `installer.exe`/旧 `pending\*`，保留目录 | 见 §4 模板 C（按 mtime > 180 天且仅 `installer.exe`/`pending`） |
| M4 | `C:\Users\inliver\AppData\Local\Discord\app-1.0.9273` + `app-1.0.9274` | **0.95 GB** | Discord 旧版本程序目录 | 当前 `phoenix-2.0.101652` 已存在，旧版本通常可清 | 中 | 关闭 Discord 后清理旧版本目录 | 保守做法：只移 `app-1.0.9273`（较旧）到 E 观察 |
| M5 | `C:\Users\inliver\.codex.bak-20260421` | **1.80 GB**（2026-04-21，5,470 文件） | 2026-04-21 的 `.codex` 整目录备份 | 8 个月前的旧备份，非当前 `.codex` | 中（可能含旧会话记录） | **移动到 E 盘归档**，不删 | `Move-Item 'C:\Users\inliver\.codex.bak-20260421' 'E:\archive\codex.bak-20260421'` |
| M6 | `C:\ProgramData\Kaspersky Lab Setup Files` | **0.48 GB**（29 文件，全部 2026-01-07） | 卡巴斯基安装包残留 | 安装文件，非运行所需 | 中（杀软相关） | 移到 E 盘归档；若 Kaspersky 已卸载可删 | `Move-Item` 到 `E:\archive\` |
| M7 | `C:\Users\inliver\AppData\Roaming\Tencent\WeChat\XPlugin` | **0.98 GB** | 旧版微信插件目录 | 若已迁移到 `xwechat`（新版）则可能为旧残留 | 中 | 先确认微信版本；暂保留 | — |
| M8 | `C:\Users\inliver\AppData\Roaming\Tencent\xwechat\log` + `DingTalk\log` + `holmeslogs` + `Discord\logs` | **~0.30 GB** | 应用日志 | 旧日志可清 | 低–中 | 关闭应用后清日志 | 见模板 B |

### 3.3 中风险：迁移到 E 盘或需用户确认（不建议自动删除）

| # | 路径 | 大小 | 是什么 | 建议 | 风险 | 建议动作 |
|---|---|---|---|---|---|---|
| P1 | `C:\Users\inliver\.claude\projects\E---worldbox---------\0044d7c0-…\subagents`（当前会话） | **0.56 GB 且增长中** | 本工程 subagent transcripts | 会话期间**勿动**（正在写）；本工程结束后整体归档到 E 盘 | 中 | 全部子进程完成后：`Move-Item '…\0044d7c0-…' 'E:\archive\claude-transcripts\2026-12-17-0044d7c0'`；更长期方案：将 `.claude\projects` 迁 E 并建 junction（需停止所有 Claude 进程）或设置 `CLAUDE_CONFIG_DIR` 到 E 盘（需同步迁移配置/凭据，谨慎） |
| P2 | `C:\Users\inliver\.claude\projects\` 其余 9 个工程目录 | ~8 MB | 历史小会话 | 可随 P1 一并归档 | 低 | 移 E 归档 |
| P3 | `C:\Users\inliver\.codex\sessions` | **1.35 GB** | Codex 历史会话 | 旧会话归档到 E 盘；保留当前月 | 中 | `robocopy /MOVE` 到 `E:\archive\codex-sessions\` |
| P4 | `C:\Users\inliver\.rembg\models` | **1.65 GB** | 抠图模型权重（birefnet/u2net/isnet） | 迁移到 E 盘并设置 `U2NET_HOME=E:\...`；或删除不用的模型 | 中 | 迁移（不删），需设置环境变量才可被 rembg 找到 |
| P5 | `C:\Users\inliver\.vscode\extensions`（2.32 GB / 33 个）+ `C:\Users\inliver\.cursor\extensions`（2.69 GB / 47 个） | **~5.0 GB** | 编辑器扩展 | 可迁移到 E 并建目录 junction（`mklink /J`）；**必须关闭编辑器**，且 `Cursor\WebStorage` 817 MB 一并考虑 | 中–高 | 仅在编辑器完全退出后操作；建议先备份列表 `code --list-extensions`，风险自担 |
| P6 | `C:\Users\inliver\AppData\Local\ms-playwright`（2.33 GB）+ `camoufox`（0.96 GB） | **3.29 GB** | 浏览器自动化二进制 | 迁移到 E 并设置 `PLAYWRIGHT_BROWSERS_PATH` / 重装即可 | 中 | 迁移到 `E:\archive\browsers\` 或按需重下 |
| P7 | `C:\Users\inliver\AppData\Roaming\npm\node_modules` 中的老工具 | **最多 ~2.5 GB 可裁** | 全局 npm 包：`@google` 457 MB、`@slidev` 363、`opencode-ai` 329、`oh-my-opencode` 278、`@jshookmcp` 201、`@vue` 176、`.opencode-ai-DbRfqXTm` 150、`@earendil-works` 118 | 卸载不再使用的全局 CLI（保留 `@anthropic-ai`/`@openai` 等在用工具） | 中 | `npm ls -g --depth=0` 列清单，用户勾选后 `npm uninstall -g <pkg>` |
| P8 | `C:\Users\inliver\AppData\Roaming\Reqable\capture` | **2.80–2.97 GB** | 2026-10-16~18 抓包会话（45,901 文件） | 用户数据，建议移动归档或在 Reqable 内清理 | 中 | `Move-Item` 到 `E:\archive\reqable-capture`（先关闭 Reqable） |
| P9 | `C:\Users\inliver\AppData\Roaming\Wmpvp\demo` 1.64 GB + `AppData\Roaming\5E对战平台\demo` 0.57 GB | **2.21 GB** | CS2 比赛回放文件 | 游戏内清理或移到 E 盘 | 中 | 移动归档 |
| P10 | `C:\Users\inliver\AppData\Roaming\DingTalk\3096726827_v2` | **2.16 GB** | 钉钉 2022–2026 账号数据/缓存 | 在钉钉设置内清理缓存，或整体移 E 归档 | 中 | 建议先应用内"清理缓存" |
| P11 | `C:\Users\inliver\Pictures\Screenshots` | **~4.2 GB** | 屏幕截图（用户数据） | 移动到 E 盘（不删） | 中 | `robocopy /MOVE` 到 `E:\archive\Screenshots`，确认后删源 |
| P12 | `C:\Users\inliver\Downloads`（大文件） | **4.91 GB** | 用户下载：Everything.db 403 MB、毕业照-原图.zip 328 MB、Telegram Desktop 1.13 GB（含多个 APK 与 1 个 100 MB 视频）、Steam++ 166 MB、Genshin-Wish-Export 133 MB、Copy of AI绘图查表.xlsx 87 MB、考研数学 PDF 72 MB 等 | **不删**；建议整体移动到 `E:\archive\Downloads-2026`，由用户自行取舍 | 中 | `Move-Item` 或 `robocopy /MOVE` |
| P13 | `C:\Users\inliver\Documents\HiSuite` | **2.17 GB** | 华为手机备份/数据 | 移到 E 盘（不删） | 中 | `Move-Item` 到 `E:\archive\HiSuite` |
| P14 | `C:\Users\inliver\PycharmProjects` | **0.55 GB** | 旧 PyCharm 项目（pythonProject10/11/12） | 用户确认是否还需要；否则移 E 归档 | 中 | `Move-Item` |
| P15 | `C:\Users\inliver\AppData\LocalLow\SogouPY` | 619 MB | 搜狗输入法用户词库/配置 | **保留**（正在使用，2026-12-17 仍在写） | 高 | 保留 |
| P16 | `C:\Users\inliver\AppData\Local\Microsoft\Edge` 主体（2.69 GB，扣除缓存后 ~2.2 GB） | — | Edge 用户配置/收藏/扩展 | 保留；仅清缓存（L14） | 高 | 保留 |
| P17 | `C:\ProgramData\Package Cache`（404 MB）、`C:\ProgramData\NVIDIA Corporation\NVIDIA App`（973 MB）/`Nsight`（526 MB）、`C:\Windows\Installer`（5.2 GB）、`C:\Windows\WinSxS`（9.5 GB） | — | 系统/驱动安装与组件缓存 | 保留；WinSxS 可按需用微软官方 DISM 清理（管理员，收益约 0.5–2 GB，非必要不做） | 高 | 保留 |

### 3.4 必须保留（明确不动）

- `C:\Windows`（System32、WinSxS、Installer、assembly、SysWOW64、Fonts 等）、`C:\Program Files`、`C:\Program Files (x86)`、`C:\ProgramData` 下运行数据（除 M6 安装包残留）。
- `C:\Recovery`（3.7 GB，恢复映像）、`C:\Python314`（2.8 GB）、`C:\XboxGames`（1.9 GB，走正规卸载）、`C:\ProgramData\Microsoft\Windows Defender`（0.93 GB）、`Windows\Installer`。
- 用户数据：`Pictures`（除用户同意迁移）、`Documents`、`Desktop`、`Saved Games`、`SogouPY`、浏览器配置、微信/QQ 聊天数据（本审计未读取任何内容，也不建议动 `Tencent\QQ` 下非 Temp/webkit_cache/AuTemp 目录）。
- `.claude` 配置与技能：`settings.json`、`settings.local.json`、`.credentials.json`、`skills/`（2 MB）、`plugins/`（18 MB）、`CLAUDE-FABLE-5.md`、`override.md`、`history.jsonl`、`backups/`、`session-env/`、`shell-snapshots/`。
- 正在运行的进程占用文件：当前 Claude/子智能体进程、`QQ.exe`、`DingTalk`、`BaiduNetdisk`、浏览器、VS Code/Cursor 等；删除前必须退出对应应用。
- 页面文件在 D 盘且系统未启用休眠 → C 盘无需调整页面/休眠设置。

---

## 4. 安全执行步骤（PowerShell / cmd 命令模板）

> 执行原则：**先 dry-run 列出 → 再移动到 `E:\archive\` → 观察 1–7 天无异常 → 最后由用户决定是否删除归档**；任何情况下不要直接 `Remove-Item -Recurse` 未经列表确认的目录；不要对 `C:\Windows`、`C:\Program Files*`、`.claude\settings*`、`.claude\skills`、`.claude\.credentials.json` 执行删除。
> 建议在执行前以管理员 PowerShell 运行，并确保 E 盘剩余 ≥ 60 GB（当前约 195 GB）。
> 注意：本审计未执行以下任何命令，以下命令由主进程审批后另派任务执行。

### 4.0 dry-run 列表模板（任何清理前必须先跑）

```powershell
# 只列出将要处理的文件/目录（不删不改）
$targets = @(
  'C:\Users\inliver\AppData\Roaming\Tencent\OD\Temp',
  'C:\Users\inliver\AppData\Local\npm-cache',
  'C:\Users\inliver\AppData\Local\pip',
  'C:\Users\inliver\AppData\Local\go-build',
  'C:\Users\inliver\AppData\Local\pypoetry\Cache',
  'C:\Users\inliver\AppData\Local\pnpm-cache',
  'C:\Users\inliver\.cache\puppeteer',
  'C:\Users\inliver\.cache\chrome-devtools-mcp',
  'C:\Users\inliver\.cache\pre-commit',
  'C:\Users\inliver\.cache\selenium',
  'C:\Users\inliver\.cache\torch',
  'C:\Users\inliver\.nuget',
  'C:\Users\inliver\.bun\install\cache',
  'C:\Users\inliver\AppData\Local\CrashDumps',
  'C:\Users\inliver\.codex.bak-20260421',
  'C:\Users\inliver\AppData\Roaming\reqable\capture'
)
foreach ($t in $targets) {
  if (Test-Path -LiteralPath $t) {
    $m = Get-ChildItem -LiteralPath $t -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum
    "{0,-70} {1,10:N1} MB  {2,7} files" -f $t, ($m.Sum/1MB), $m.Count
  } else { "MISSING: $t" }
}
# 检查是否有相关进程占用（有输出则先退出应用）
Get-Process QQ,DingTalk,BaiduNetdisk,BaiduYunKernel,Reqable,Discord,Code,Cursor,WeChat,Weixin -ErrorAction SilentlyContinue | Select-Object Name,Id,Path
```

### 4.1 模板 A：陈旧 Temp → 先移动到 E 盘归档（推荐，不直接删）

```powershell
# 例：Tencent\OD\Temp（3.28 GB，2023-11 后未更新）
$src = 'C:\Users\inliver\AppData\Roaming\Tencent\OD\Temp'
$dst = 'E:\archive\tencent-od-temp-20261217'
New-Item -ItemType Directory -Force -Path 'E:\archive' | Out-Null
# dry-run：统计并确认最新 mtime < 2024-01-01
Get-ChildItem -LiteralPath $src -Recurse -Force -File | Measure-Object Length -Sum | Select-Object Count,@{n='MB';e={[math]::Round($_.Sum/1MB,1)}}
(Get-ChildItem -LiteralPath $src -Recurse -Force -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1).LastWriteTime
# 执行（移动；若目标已存在先改名）
robocopy $src $dst /E /MOVE /R:1 /W:1 /NFL /NDL /NP
# 注意：robocopy /MOVE 成功后源目录会保留空壳，属正常
```

### 4.2 模板 B：缓存/Temp 按“命令自带清理”或“仅清 >7 天文件”

```powershell
# npm / pip / go / poetry / pnpm / dotnet 官方清理命令（低风险、可重建）
npm cache clean --force
# 如 pip 在 PATH 中：pip cache purge
# 如已装 Go（E:\ 或 PATH 中）：go clean -cache ; go clean -modcache
# 如已装 poetry：poetry cache clear --all .
pnpm store prune
dotnet nuget locals all --clear

# Temp 仅清 7 天前文件（自动跳过占用文件；不要清 TEMP 根目录本身）
$cut = (Get-Date).AddDays(-7)
foreach ($p in @('C:\Windows\Temp','C:\Users\inliver\AppData\Local\Temp')) {
  Get-ChildItem -LiteralPath $p -Recurse -Force -File -ErrorAction SilentlyContinue |
    Where-Object { $_.LastWriteTime -lt $cut -and $_.Length -lt 200MB } |
    ForEach-Object { try { Remove-Item -LiteralPath $_.FullName -Force -ErrorAction Stop } catch {} }
}

# 浏览器缓存：建议让用户在 Edge/Chrome 设置→隐私→清除浏览数据→仅勾选"缓存的图片和文件"；如需脚本处理必须先完全退出浏览器
```

### 4.3 模板 C：updater 安装包缓存（只删 installer/pending，保留目录）

```powershell
# dry-run：列出 AppData\Local 下所有 *-updater 目录及其 installer.exe
Get-ChildItem 'C:\Users\inliver\AppData\Local' -Directory -Filter '*updater*' | ForEach-Object {
  $dir = $_.FullName
  $inst = Join-Path $dir 'installer.exe'
  if (Test-Path -LiteralPath $inst) {
    $f = Get-Item -LiteralPath $inst
    "{0,-18} {1,8:N1} MB  {2}" -f $_.Name, ($f.Length/1MB), $f.LastWriteTime.ToString('yyyy-MM-dd')
  }
}
# 执行（仅清理 mtime 早于 180 天且文件名为 installer.exe 的；先移 E 归档）
$cut = (Get-Date).AddDays(-180)
Get-ChildItem 'C:\Users\inliver\AppData\Local' -Directory -Filter '*updater*' | ForEach-Object {
  $inst = Join-Path $_.FullName 'installer.exe'
  if ((Test-Path -LiteralPath $inst) -and ((Get-Item -LiteralPath $inst).LastWriteTime -lt $cut)) {
    $dst = Join-Path 'E:\archive\updater-installers' ($_.Name + '-installer.exe')
    New-Item -ItemType Directory -Force -Path (Split-Path $dst) | Out-Null
    Move-Item -LiteralPath $inst -Destination $dst -Force
  }
}
```

### 4.4 模板 D：用户数据/大目录迁移到 E 盘（robocopy /MOVE，确认后再删源）

```powershell
# robocopy 迁移通用模板：先 /L 列出（dry-run），去掉 /L 并保留 /MOVE 才真正移动
$pairs = @(
  @('C:\Users\inliver\Downloads',                   'E:\archive\Downloads-2026'),
  @('C:\Users\inliver\Pictures\Screenshots',        'E:\archive\Screenshots'),
  @('C:\Users\inliver\Documents\HiSuite',           'E:\archive\HiSuite'),
  @('C:\Users\inliver\.codex.bak-20260421',         'E:\archive\codex.bak-20260421'),
  @('C:\Users\inliver\AppData\Roaming\Wmpvp\demo',  'E:\archive\wmpvp-demo'),
  @('C:\Users\inliver\AppData\Roaming\5E对战平台\demo','E:\archive\5e-demo'),
  @('C:\Users\inliver\.rembg\models',               'E:\archive\rembg-models')
)
foreach ($p in $pairs) { robocopy $p[0] $p[1] /E /L /R:1 /W:1 /NFL /NDL /NP }   # 仅 dry-run 列出
# 确认无误后，逐项执行（把 /L 换成 /MOVE；建议一项一项来，移动后打开验证再处理下一项）
robocopy 'C:\Users\inliver\Downloads' 'E:\archive\Downloads-2026' /E /MOVE /R:1 /W:1 /NFL /NDL /NP
```

### 4.5 模板 E：本工程 transcript 归档（必须等全部 Claude 子进程结束后）

```powershell
# 前置条件：本工程所有 claude / 子智能体进程已退出（Get-Process claude -ErrorAction SilentlyContinue 无输出）
$src = 'C:\Users\inliver\.claude\projects\E---worldbox---------\0044d7c0-9603-485c-9575-34d9a733c30c'
$dst = 'E:\archive\claude-transcripts\2026-12-17-worldbox-0044d7c0'
robocopy $src $dst /E /L /R:1 /W:1 /NP        # dry-run
robocopy $src $dst /E /MOVE /R:1 /W:1 /NP     # 移动（保留顶层 .jsonl 主 transcript 可自行决定是否一起移）
# 风险：移动当前活动会话目录会导致无法继续 resume；只归档已结束的会话/子目录
```

> 长期缓解（需用户拍板，不在自动批准范围）：把 `.claude\projects` 整体迁到 E 盘并建立目录 junction（`mklink /J "C:\Users\inliver\.claude\projects" "E:\claude-data\projects"`），或设置用户环境变量 `CLAUDE_CONFIG_DIR=E:\claude-data`（需同步迁移现有 `.claude` 内容与凭据文件；务必先备份 `.claude` 配置，并在无 Claude 进程时操作）。风险中–高，建议由用户手动执行。

---

## 5. 预计可释放空间汇总

| 类别 | 预计释放 | 说明 |
|---|---|---|
| 低风险可自动执行（无需关闭应用/纯缓存 Temp） | **约 10 GB** | L1 腾讯 OD Temp 3.28 + npm-cache 1.02 + pip 0.64 + go-build 0.38 + pypoetry 0.39 + pnpm 0.11 + .cache 1.09 + .nuget 0.29 + .bun 0.62 + CrashDumps 0.19 + VSIX 缓存 0.65 + vscode-cpptools 0.50 + Temp 0.18 + .claude/downloads 0.08 + 浏览器缓存 0.83 |
| 关闭对应应用后可执行（低–中） | **约 18.5 GB** | 百度 .accelerate 6.08 + QQ 旧缓存 3.13 + updater 安装包 4.5 + Discord 旧版 0.95 + go\pkg modcache 3.8 |
| 小计（清理类） | **约 28.5 GB** | 执行后 C 盘可用约 1.4 + 28.5 ≈ 30 GiB |
| 迁移/需用户确认（不删，移到 E 盘） | **约 25–35 GB** | .claude transcript 0.6+、.codex.bak 1.8、.codex\sessions 1.35、.rembg 1.65、微软/浏览器二进制 3.3、extensions 5.0、npm 全局裁剪 ≤2.5、Reqable 2.8、游戏回放 2.2、DingTalk 2.2、Screenshots 4.2、Downloads 4.9、HiSuite 2.2、PycharmProjects 0.55 等（互有重叠/需用户选择） |
| **合计潜在改善** | **约 55–65 GB** | 足以把 C 盘从 100% 降到约 75%–80% |

---

## 6. 给主进程的建议批准清单

### A. 建议批准自动执行（低风险，先 dry-run 列表、失败不重试、不删用户数据，优先移到 E 盘归档）

1. `C:\Users\inliver\AppData\Roaming\Tencent\OD\Temp`（3.28 GB，2023-11-08 后未改）→ 移 E 归档。
2. `C:\Users\inliver\AppData\Local\npm-cache`（1.02 GB）→ `npm cache clean --force`。
3. `C:\Users\inliver\AppData\Local\pip`（0.64 GB）→ `pip cache purge`（或移 E）。
4. `C:\Users\inliver\AppData\Local\go-build`（0.38 GB）→ `go clean -cache`。
5. `C:\Users\inliver\AppData\Local\pypoetry\Cache`（0.39 GB）、`pnpm-cache`（0.11 GB）、`.nuget`（0.29 GB）→ 官方缓存清理命令。
6. `C:\Users\inliver\.cache\{puppeteer,chrome-devtools-mcp,pre-commit,selenium,torch}`（合计 1.09 GB）→ 移 E 归档。
7. `C:\Users\inliver\.bun\install\cache`（约 0.6 GB，保留 `bin`）→ 移 E 归档。
8. `C:\Users\inliver\AppData\Local\CrashDumps\*.dmp`（0.19 GB）→ 移 E 归档。
9. `C:\Users\inliver\AppData\Local\Microsoft\vscode-cpptools` 旧哈希目录（约 0.45 GB）、`Roaming\Code\CachedExtensionVSIXs`（0.37 GB）、`Roaming\Cursor\CachedExtensionVSIXs`（0.28 GB）→ 移 E 归档（先确认编辑器状态；文件被占用则跳过）。
10. `C:\Windows\Temp` 与 `C:\Users\inliver\AppData\Local\Temp` 中 >7 天文件（约 0.01–0.02 GB 可删，量小）。
11. `C:\Users\inliver\.claude\downloads\claude-2.0.37-win32-x64.exe`（0.08 GB）→ 移 E 归档。
12. 浏览器缓存（Edge/Chrome Cache/Code Cache，合计 0.83 GB）→ 仅通过浏览器设置清理，或关闭浏览器后移 E 归档。

### B. 需关闭应用/先确认后执行（建议主进程授权分步执行，逐项确认进程已退出）

1. 百度网盘 `.accelerate`（6.08 GB）：先 `Get-Process BaiduNetdisk*,BaiduYunKernel*` 确认退出且无未完成下载 → 移 `E:\archive\baidu-accelerate`。
2. QQ 旧缓存 `Temp`/`webkit_cache`/`AuTemp`（3.13 GB）：确认 `QQ` 进程退出 → 移 E 归档（`libcef` 保留）。
3. 20 个 `*-updater` 的 `installer.exe`（约 4.5 GB，仅 >180 天）：逐目录移 E 归档，保留目录与 `pending` 以外内容。
4. Discord 旧版本 `app-1.0.9273`（0.48 GB，较旧那个）：确认 Discord 退出后移 E 归档。
5. `go clean -modcache`（3.8 GB）：若近期需离线构建则跳过。
6. 应用日志（`xwechat\log`、`DingTalk\log`、`holmeslogs`、`Discord\logs`，约 0.3 GB）：对应应用退出后移 E 归档。
7. `.codex.bak-20260421`（1.8 GB）：直接移 E 归档（不删）。

### C. 需用户明确同意（不自动执行，只迁移不删除）

- `.claude\projects\E---worldbox---------\0044d7c0-…`（0.56 GB+，等本工程结束再归档；当前活动会话禁止移动）。
- `.codex\sessions`（1.35 GB）、`.rembg\models`（1.65 GB，迁后需设 `U2NET_HOME`）。
- `.vscode\extensions` / `.cursor\extensions`（约 5 GB，迁 E + junction，风险中–高）。
- `ms-playwright` + `camoufox`（3.29 GB）、`Roaming\npm` 未使用全局包（≤2.5 GB，需 `npm ls -g` 勾选）、`Reqable\capture`（2.8 GB）、游戏 demo（2.2 GB）、`DingTalk` 用户数据（2.16 GB）。
- 用户文件：`Pictures\Screenshots`（4.2 GB）、`Downloads`（4.9 GB）、`Documents\HiSuite`（2.17 GB）、`PycharmProjects`（0.55 GB）。

### D. 明确保留（不得清理）

- `C:\Windows`、`C:\Program Files`、`C:\Program Files (x86)`、`C:\ProgramData`（除 M6）、`C:\Recovery`、`C:\Python314`、`C:\XboxGames`。
- `.claude` 的 `settings.json`、`settings.local.json`、`.credentials.json`、`skills/`、`plugins/`、`history.jsonl`、`backups/`、`CLAUDE-FABLE-5.md`、`override.md`；当前活动会话的 transcript 目录。
- 微信/QQ 聊天数据、浏览器用户配置、`SogouPY`、`Packages\Claude_*`、`AppData\Local\Programs\Python`、`AppData\Roaming\npm\node_modules\@anthropic-ai` 与 `@openai`。
- 页面文件（已在 D 盘）、`swapfile.sys`、`SoftwareDistribution`（仅 48 MB）、`$Recycle.Bin`（约 0）。

---

## 7. 风险与注意事项

1. **C 盘仅剩 1.4 GiB**：任何脚本运行前先在 E 盘生成日志（本报告即写在 E 盘）；不要把归档或临时文件写回 C 盘；`robocopy` 日志用 `/LOG:E:\...`。
2. **活动 transcript 在增长**：`…\subagents` 在 21 分钟内从 516 MB 增到 562 MB（+46 MB / 16 文件），当前会话结束前不要动该目录；如需立刻缓解，可只归档已结束的其他工程目录（8 MB，收益有限）。
3. **文件占用导致统计偏差**：`du` 对正在写入/被锁定的目录（如 Discord、`.claude`、`pip`、`go-build`）会低估，本报告以 PowerShell 枚举为准，并标注了冲突值。
4. **NTFS 硬链接/联接点**：`C:\Documents and Settings`、`AppData\Local\Application Data`、`Local Settings`、`My Documents` 均为 junction，枚举时已排除；`WinSxS` 与 `System32` 存在硬链接，大小相加会略高于实际占用。
5. **应用运行时清理**：QQ、微信、钉钉、百度网盘、Discord、浏览器、Cursor/VS Code 运行时会锁文件或重建缓存；一律“先退出进程、再移动、后确认”。
6. **不要使用通用“C 盘清理”工具一键删除**：本机 `C:\` 下有 `kleaner.tmp`、`UnlockTool`、`RegBackup`、`pz72tmp`、`flash测试` 等来源不明目录，未纳入清理建议，勿自动处理。
7. 本报告未读取任何凭据/密钥/聊天/transcript 文件内容，仅统计文件大小、路径名与 mtime。
