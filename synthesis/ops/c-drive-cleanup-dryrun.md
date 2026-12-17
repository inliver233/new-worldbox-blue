# C 盘低风险清理 — Dry-Run 清单（执行前）

> 时间：2026-12-17 19:05–19:15（本机实时观测）
> 依据：`synthesis/ops/c-drive-cleanup-plan.md` §6.A（低风险自动批准清单）+ 本次任务书第 3 条明确点名的缓存/临时/安装包残留类别
> 方式：**只读枚举**（PowerShell `Get-ChildItem`/`Get-Item`），未移动/删除/修改任何文件
> 执行前 C 盘可用：**1.383 GB**（`Get-PSDrive C`：Used 198.62 GB / Free 1.383 GB）；E 盘可用 194.34 GB
> 目标 quarantine：`E:\c-drive-quarantine\2026-12-17\C\<原路径镜像>`
> **原则：仅移动（复制 → 校验 → 删除源），不直接删除；被占用/运行中的应用一律跳过；不动 `.claude`、系统目录、用户数据、项目文件与 git。**

## 1. 与报告 §6.A 逐条核对

| §6.A 编号 | 报告条目 | 实测（19:05） | 处置 | 理由 |
|---|---|---|---|---|
| A1 | `AppData\Roaming\Tencent\OD\Temp`（3.28 GB） | 存在，3,526,149,031 B / 1,376 文件，最新 mtime 2023-11-08 12:45，非 junction | **移动整个目录** | 在 §6.A；3 年未写，低风险 |
| A2 | `AppData\Local\npm-cache`（1.02 GB） | 存在，**是 junction** → `E:\meme2\offload\c_users_inliver\AppData-Local__npm-cache`（目标存在；最新 mtime 2026-12-17 19:06 仍在写） | **跳过（不占 C 盘）** | 数据已在 E 盘（junction），移动链接不释放 C 盘空间且会破坏现有 offload |
| A3 | `AppData\Local\pip`（0.64 GB） | 存在，**是 junction** → `E:\meme2\offload\c_users_inliver\AppData-Local__pip` | **跳过（不占 C 盘）** | 同上 |
| A4 | `AppData\Local\go-build`（0.38 GB） | 存在，**是 junction** → `E:\meme2\offload\c_users_inliver\AppData-Local__go-build` | **跳过（不占 C 盘）** | 同上 |
| A5 | `pypoetry\Cache`（0.39 GB）、`pnpm-cache`（0.11 GB）、`.nuget`（0.29 GB） | 存在，均非 junction：pypoetry\Cache 398,259,448 B / 6,273 文件（2025-06-28）；pnpm-cache 118,843,000 B / 1,204 文件（最新 2026-11-17）；`.nuget` 下仅有 `packages\` 304,129,330 B / 743 文件 | **移动** `pypoetry\Cache`、`pnpm-cache`、`.nuget\packages` | 在 §6.A；可重建缓存；`.nuget` 目录本身保留 |
| A6 | `.cache\{puppeteer,chrome-devtools-mcp,pre-commit,selenium,torch}`（1.09 GB） | 5 个子目录均存在且非 junction：628,861,538 / 198,960,011 / 127,595,611 / 120,618,018 / 46,341,978 B，合计 1,122,377,156 B | **移动这 5 个子目录** | 在 §6.A；`.cache` 其余子目录（ai-novel-editor、chroma 等）保留不动 |
| A7 | `.bun\install\cache`（约 0.6 GB） | 存在，336,588,472 B / 20,382 文件，2026-01-25~2026-03-30；内部含 358 个指向同目录树内真实目录的 junction（bun 缓存结构），无文件级 reparse | **移动整个 cache 目录**（robocopy `/XJ`，只复制真实文件；删除源时用 `rmdir /s /q` 安全处理 junction） | 在 §6.A；`.bun` 下无 `bin`（仅有 `install\cache`） |
| A8 | `AppData\Local\CrashDumps\*.dmp`（0.19 GB） | 存在，**CrashDumps 是 junction** → `E:\meme2\offload\c_users_inliver\AppData-Local__CrashDumps`；10 个 dmp 共 197,863,684 B | **跳过（不占 C 盘）** | 数据已在 E 盘；不释放 C 盘空间 |
| A9 | `vscode-cpptools` 旧哈希目录（约 0.45 GB）、`Roaming\Code\CachedExtensionVSIXs`（0.37 GB）、`Roaming\Cursor\CachedExtensionVSIXs`（0.28 GB） | 均存在且非 junction；VS Code / Cursor 进程均未运行（已检查）。vscode-cpptools 共 527,097,976 B：11 个哈希目录 + `ipch`（339,279,992 B）；最新哈希目录 `a0591ba179245fa76a5810343e09a56b`（2025-05-20 19:28，2,113,536 B）。Code VSIX 383,891,947 B / 9 文件；Cursor VSIX 292,618,828 B / 20 文件 | **移动**：除最新哈希目录 `a0591ba…` 外的 10 个哈希目录 + `ipch`（合计 524,984,440 B）；两个 `CachedExtensionVSIXs` 整个目录 | 在 §6.A；编辑器未运行，无占用；保留最新哈希目录 |
| A10 | `C:\Windows\Temp` 与 `AppData\Local\Temp` 中 >7 天文件 | `C:\Windows\Temp` 169,748,733 B / 165 文件（属 Windows 系统目录）；`AppData\Local\Temp` 中 >7 天且 <200 MB 的文件 558 个 / 650,399 B（最新 2026-10-18 02:04，无 reparse 文件） | `Windows\Temp` **跳过（严禁触碰系统目录）**；用户 Temp 的 558 个旧文件**移动**（保留相对路径） | §6.A 允许，但任务书明确严禁触碰 Windows 系统目录，从严跳过；用户 Temp 旧文件量小但安全 |
| A11 | `.claude\downloads\claude-2.0.37-win32-x64.exe`（0.08 GB） | 存在，85,189,988 B，2025-11-13 16:01 | **跳过（严禁触碰任何 .claude 目录）** | 任务书明确严禁触碰 `.claude` 及其中内容（即使报告认为低风险） |
| A12 | Edge/Chrome 浏览器缓存（合计 0.83 GB） | Edge 正在运行（34 个 msedge 进程）；浏览器配置属禁止项 | **跳过** | 任务书严禁浏览器配置；报告也要求关闭浏览器或走浏览器设置，不关应用 |

## 2. 任务书第 3 条点名的缓存/临时/安装包残留（报告 §6.B 低–中风险项，按“应用未运行才处理、占用即跳过”从严）

| 项 | 实测 | 处置 | 理由 |
|---|---|---|---|
| 百度网盘 `AppData\Roaming\baidu\BaiduYunKernel\.accelerate` | 存在，非 junction，6,532,420,744 B / 1,754 文件，2026-04-23~2026-11-17 04:12；**BaiduNetdisk/BaiduYunKernel 进程未运行** | **移动整个目录** | 任务书点名的“验证过的百度 `.accelerate` 缓存”；P2P 分块缓存，移 E 可逆，不影响账号文件；执行前脚本再检查一次进程 |
| QQ 旧缓存 `Tencent\QQ\Temp`（1.37 GB）、`webkit_cache`（1.28 GB）、`AuTemp`（0.72 GB） | 均存在，最新 mtime 2024-08-01~03；**QQ.exe（D:\QQNT\QQ.exe，9 进程）正在运行** | **跳过（应用运行中）** | 任务书：不动正在运行的程序/应用数据，不关应用；报告要求关闭 QQ 后清理。`libcef` 未列入、不碰 |
| 各应用 updater 安装包 `AppData\Local\*-updater\installer.exe` | 23 个目录；按报告模板 C 只处理 `installer.exe` 且 mtime 早于 180 天（< 2026-06-20）者，见下表 | **移动 11 个旧 installer.exe**；其余跳过（新包 / 无 installer / QQ 运行中） | 任务书点名“updater 安装包”；保留目录与 `pending\`；`5eclient` 等 5 个新包不满足 180 天条件；`qq-chat-updater` 所属 QQ 正在运行，从严跳过 |

### 2.1 将移动的 updater `installer.exe`（11 个，合计 1,712,315,939 B）

| 目录 | installer.exe 大小 | mtime |
|---|---|---|
| `adspower_global-updater` | 291,488,064 B | 2025-12-14 01:43 |
| `atk-hub-updater` | 153,028,992 B | 2025-12-21 19:10 |
| `atk-v-hub-updater` | 259,032,728 B | 2024-10-14 16:55 |
| `casemove-updater` | 67,457,808 B | 2024-02-07 14:32 |
| `desktop-updater` | 81,076,080 B | 2024-01-06 20:03 |
| `lx-music-desktop-updater` | 80,520,014 B | 2024-02-12 20:02 |
| `ocs desktop-updater` | 82,874,456 B | 2023-10-19 09:51 |
| `perfectworldarena-updater` | 287,451,872 B | 2026-03-10 01:12 |
| `qq_guild-updater` | 103,877,344 B | 2022-10-05 09:46 |
| `star-rail-tools-updater` | 85,411,637 B | 2024-05-18 00:46 |
| `vgn-drive-updater` | 220,096,944 B | 2023-09-11 17:41 |

跳过的 updater：`5eclient-updater`（installer 2026-08-02，<180 天）、`@zcodedesktop-updater`（2026-08-15）、`cherrystudio-updater`（2026-08-04）、`luketv-updater`（2026-09-13）、`mihomo-party-updater`（2026-11-20）→ 未满 180 天；`qq-chat-updater`（2024-06-23，121,596,200 B）→ QQ 运行中；`adrive-desktop-updater`（145 MB pending）、`quark-cloud-drive-updater`（131 MB pending）、`xyz.chatboxapp.app-updater`（158 MB pending）、`unityhub-updater`、`skybox-updater`、`cursor-updater` → 无 `installer.exe`（只有 pending），按模板 C 不动 pending。

## 3. 将移动清单（汇总）

### 3.1 整个目录（13 项，合计 13,015,277,956 B ≈ 12.12 GiB）

| # | 原路径 | 大小 | 文件数 | 最新 mtime |
|---|---|---|---|---|
| 1 | `C:\Users\inliver\AppData\Roaming\Tencent\OD\Temp` | 3,526,149,031 B（3.28 GiB） | 1,376 | 2023-11-08 12:45 |
| 2 | `C:\Users\inliver\AppData\Local\pypoetry\Cache` | 398,259,448 B（379.8 MiB） | 6,273 | 2025-06-28 17:39 |
| 3 | `C:\Users\inliver\AppData\Local\pnpm-cache` | 118,843,000 B（113.3 MiB） | 1,204 | 2026-11-17 01:06 |
| 4 | `C:\Users\inliver\.nuget\packages` | 304,129,330 B（290.0 MiB） | 743 | 2026-09-02 00:33 |
| 5 | `C:\Users\inliver\.cache\puppeteer` | 628,861,538 B（599.7 MiB） | 267 | 2026-01-05 23:29 |
| 6 | `C:\Users\inliver\.cache\chrome-devtools-mcp` | 198,960,011 B（189.7 MiB） | 2,364 | 2026-10-17 19:26 |
| 7 | `C:\Users\inliver\.cache\pre-commit` | 127,595,611 B（121.7 MiB） | 6,366 | 2026-02-03 20:47 |
| 8 | `C:\Users\inliver\.cache\selenium` | 120,618,018 B（115.0 MiB） | 7 | 2026-08-05 01:32 |
| 9 | `C:\Users\inliver\.cache\torch` | 46,341,978 B（44.2 MiB） | 1 | 2026-04-17 04:47 |
| 10 | `C:\Users\inliver\.bun\install\cache` | 336,588,472 B（321.0 MiB） | 20,382 | 2026-03-30 12:58 |
| 11 | `C:\Users\inliver\AppData\Roaming\Code\CachedExtensionVSIXs` | 383,891,947 B（366.1 MiB） | 9 | 2026-12-14 02:58 |
| 12 | `C:\Users\inliver\AppData\Roaming\Cursor\CachedExtensionVSIXs` | 292,618,828 B（279.1 MiB） | 20 | 2026-02-02 19:58 |
| 13 | `C:\Users\inliver\AppData\Roaming\baidu\BaiduYunKernel\.accelerate` | 6,532,420,744 B（6.08 GiB） | 1,754 | 2026-11-17 04:12 |

### 3.2 `vscode-cpptools` 子目录（保留最新哈希目录 `a0591ba179245fa76a5810343e09a56b`）

- 移动：`23d234b1…`（37.5 MB）、`69418bce…`（1.0 MB）、`77b0f8a9…`（1.0 MB）、`89c00c8d…`（23.4 MB）、`9126d0d4…`（2.1 MB）、`99af08f1…`（1.8 MB）、`a05c4b2d…`（35.4 MB）、`b4ba884a…`（23.5 MB）、`b8d9da63…`（26.6 MB）、`d80f6236…`（33.5 MB）、`ipch`（339.3 MB，预编译头缓存）——10 个哈希目录 + ipch，合计 524,984,440 B（500.7 MiB）。
- 保留：`a0591ba179245fa76a5810343e09a56b`（2,113,536 B，最新 2025-05-20）。

### 3.3 单个文件

- 11 个旧 `installer.exe`（见 §2.1）：1,712,315,939 B（1.59 GiB）。
- `AppData\Local\Temp` 中 >7 天且 <200 MB 文件：558 个，650,399 B（0.62 MiB），逐文件保留相对路径移入 quarantine。

### 3.4 预计移走总量

**15,253,228,734 B ≈ 14.21 GiB**（目录 12.12 + cpptools 0.49 + updater 1.59 + Temp 0.0006 GiB）。

## 4. 明确跳过 / 不处理清单

| 对象 | 状态 | 原因 |
|---|---|---|
| `npm-cache`、`pip`、`go-build`、`CrashDumps` | skipped_junction | 已是到 `E:\meme2\offload\c_users_inliver\...` 的 junction，C 盘无实际占用 |
| `Tencent\QQ\{Temp,webkit_cache,AuTemp}`、`qq-chat-updater\installer.exe` | skipped_running_app | QQ.exe 正在运行（D:\QQNT）；不关应用、不动运行中应用数据 |
| `C:\Windows\Temp` | skipped_forbidden | 任务书严禁触碰 Windows 系统目录 |
| `.claude\downloads\claude-2.0.37-win32-x64.exe` 及整个 `.claude` | skipped_forbidden | 任务书严禁触碰任何 `.claude` 目录及内容 |
| Edge/Chrome 缓存 | skipped_forbidden_or_running | 浏览器配置禁止项；Edge 正在运行 |
| `C:\Users\inliver\go\pkg`（3.67 GB，140,441 文件） | skipped_not_approved | 报告 §6.B.5（低–中风险，需确认近期是否离线构建），不在 §6.A；留待主进程决定 |
| 5 个未满 180 天的新 installer.exe、6 个无 installer 的 pending-only updater | skipped_policy | 不符合报告“仅 >180 天且仅 installer.exe”规则 |
| 其余 §6.B / §6.C / §6.D 全部项（`.codex.bak`、`.rembg`、`.codex\sessions`、Reqable、Downloads、Screenshots、Documents、HiSuite、extensions、ms-playwright、camoufox、Roaming\npm、游戏 demo、DingTalk、SogouPY 等） | 未纳入 | 不在本次批准范围 / 属用户数据或禁止项 |

## 5. 安全边界自查

- 不触碰任何 `.claude` 路径（含活动 transcript）、`E:\新worldbox项目调查` 下任何文件、`Downloads`/`Documents`/`Desktop`/`Pictures`/`Screenshots`、`Windows`/`Program Files*`/`ProgramData`、浏览器配置、凭据/密钥、页面/休眠文件。
- 不结束任何进程、不改权限、不改环境变量、不改 junction、不执行 git 操作。
- 每个大目录执行方式：robocopy 复制到 quarantine → 用 robocopy 退出码（<8 视为无失败）确认 → 复核目标存在 → 删除源目录；若复制失败则保留源、清理部分目标并标记 `locked`/`error`。
