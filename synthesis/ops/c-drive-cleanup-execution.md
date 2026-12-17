# C 盘低风险清理 — 执行报告

> 执行时间：2026-12-17 19:04–19:17（本机实时）
> 依据：`synthesis/ops/c-drive-cleanup-plan.md` §6.A + 本次任务书第 3 条点名的缓存/临时/安装包残留；dry-run 先行并经逐条核对：`synthesis/ops/c-drive-cleanup-dryrun.md`
> 方式：**只移动、不删除**（robocopy 复制 → 退出码/大小校验 → 删除源；文件为复制→长度校验→删源），全部落入 `E:\c-drive-quarantine\2026-12-17\C\<原路径镜像>`
> 未结束任何进程、未改权限/环境变量、未动 junction、未执行任何 git 操作、未触碰禁止目录与用户数据
> 结果：**移动 593 条（35 个非 Temp 项 + 558 个 Temp 旧文件），合计 15,253,228,734 B ≈ 14.21 GiB（15.25 GB）；locked 0、error 0、partial 0；跳过 21 条**（均有记录与理由）

## 1. 清理前后 C 盘可用空间

| 时点 | 测量 | C 已用 | C 可用 |
|---|---|---|---|
| 清理前 19:04 | `Get-PSDrive C` | 198.62 GB | **1.383 GB**（≈1.4 GiB，约 100% 满） |
| 清理后 19:16 | `Get-PSDrive C` | 177.97 GB | **22.033 GB** |
| 清理后 19:16 | `fsutil volume diskfree C:` | — | **23,652,233,216 B（22.0 GB）** |
| 清理后 19:16 | `df -h /c` | 178G | **23G Avail（89%）** |

- 观测到的 C 盘可用增量：**+20.65 GB**（1.383 → 22.033 GB）。
- 本次清理 manifest 归因释放量：**15,253,228,734 B = 14,546.6 MiB = 14.21 GiB（15.25 GB）**。
- 两者差约 5.4 GB。同时段 E 盘可用空间出现与本次操作无关的剧烈波动（19:04 194.3 GiB → 19:09 329.1 GiB → 19:15 324.1 GiB → 19:16 348.0 GiB；本次仅向 E 写入约 14 GiB），说明机器上有其他进程/任务在并行大量读写或释放磁盘，**归因于本次清理的释放量以 manifest 的 15.25 GB / 14.21 GiB 为准**。

## 2. 实际移走明细（35 个非 Temp 项，15,252,578,335 B；另 558 个 Temp 旧文件 650,399 B）

| # | item | 原路径 | 大小 (B) | 最新 mtime | 状态 | quarantine 新路径 |
|---|---|---|---|---|---|---|
| 1 | a01_tencent_od_temp | `C:\Users\inliver\AppData\Roaming\Tencent\OD\Temp` | 3,526,149,031 | 2023-11-08 12:45:41 | moved | `E:\c-drive-quarantine\2026-12-17\C\Users\inliver\AppData\Roaming\Tencent\OD\Temp` |
| 2 | a13_baidu_accelerate | `C:\Users\inliver\AppData\Roaming\baidu\BaiduYunKernel\.accelerate` | 6,532,420,744 | 2026-11-17 04:12:21 | moved | `E:\c-drive-quarantine\2026-12-17\C\Users\inliver\AppData\Roaming\baidu\BaiduYunKernel\.accelerate` |
| 3 | a02_pypoetry_cache | `C:\Users\inliver\AppData\Local\pypoetry\Cache` | 398,259,448 | 2025-06-28 17:39:24 | moved | `…\C\Users\inliver\AppData\Local\pypoetry\Cache` |
| 4 | a03_pnpm_cache | `C:\Users\inliver\AppData\Local\pnpm-cache` | 118,843,000 | 2026-11-17 01:06:17 | moved | `…\C\Users\inliver\AppData\Local\pnpm-cache` |
| 5 | a04_nuget_packages | `C:\Users\inliver\.nuget\packages` | 304,129,330 | 2026-09-02 00:33:01 | moved | `…\C\Users\inliver\.nuget\packages` |
| 6 | a05_cache_puppeteer | `C:\Users\inliver\.cache\puppeteer` | 628,861,538 | 2026-01-05 23:29:19 | moved | `…\C\Users\inliver\.cache\puppeteer` |
| 7 | a06_cache_chrome_devtools_mcp | `C:\Users\inliver\.cache\chrome-devtools-mcp` | 198,960,011 | 2026-10-17 19:26:16 | moved | `…\C\Users\inliver\.cache\chrome-devtools-mcp` |
| 8 | a07_cache_pre_commit | `C:\Users\inliver\.cache\pre-commit` | 127,595,611 | 2026-02-03 20:47:14 | moved | `…\C\Users\inliver\.cache\pre-commit` |
| 9 | a08_cache_selenium | `C:\Users\inliver\.cache\selenium` | 120,618,018 | 2026-08-05 01:32:26 | moved | `…\C\Users\inliver\.cache\selenium` |
| 10 | a09_cache_torch | `C:\Users\inliver\.cache\torch` | 46,341,978 | 2026-04-17 04:47:52 | moved | `…\C\Users\inliver\.cache\torch` |
| 11 | a10_bun_install_cache | `C:\Users\inliver\.bun\install\cache` | 336,588,472 | 2026-03-30 12:58:56 | moved | `…\C\Users\inliver\.bun\install\cache` |
| 12 | a11_code_vsix | `C:\Users\inliver\AppData\Roaming\Code\CachedExtensionVSIXs` | 383,891,947 | 2026-12-14 02:58:31 | moved | `…\C\Users\inliver\AppData\Roaming\Code\CachedExtensionVSIXs` |
| 13 | a11_cursor_vsix | `C:\Users\inliver\AppData\Roaming\Cursor\CachedExtensionVSIXs` | 292,618,828 | 2026-02-02 19:58:05 | moved | `…\C\Users\inliver\AppData\Roaming\Cursor\CachedExtensionVSIXs` |
| 14–24 | a11_cpptools_*（10 个旧哈希目录 + `ipch`） | `C:\Users\inliver\AppData\Local\Microsoft\vscode-cpptools\…` | 524,984,440（合计） | 2024-11 ~ 2025-05 | moved | `…\C\Users\inliver\AppData\Local\Microsoft\vscode-cpptools\…`（保留最新 `a0591ba179245fa76a5810343e09a56b`） |
| 25–35 | a12_updater_*（11 个旧 `installer.exe`） | `C:\Users\inliver\AppData\Local\<app>-updater\installer.exe` | 1,712,315,939（合计） | 2022-10 ~ 2026-03 | moved | `…\C\Users\inliver\AppData\Local\<app>-updater\installer.exe`（目录与 `pending\` 保留） |
| 36–593 | a14_temp_old（558 个文件） | `C:\Users\inliver\AppData\Local\Temp\…`（>7 天且 <200 MB） | 650,399（合计） | 2026-10-17 ~ 2026-10-18 | moved | `…\C\Users\inliver\AppData\Local\Temp\<相对路径>` |

- 11 个 updater 旧 `installer.exe`：`adspower_global-updater`（291,488,064）、`atk-hub-updater`（153,028,992）、`atk-v-hub-updater`（259,032,728）、`casemove-updater`（67,457,808）、`desktop-updater`（81,076,080）、`lx-music-desktop-updater`（80,520,014）、`ocs desktop-updater`（82,874,456）、`perfectworldarena-updater`（287,451,872）、`qq_guild-updater`（103,877,344）、`star-rail-tools-updater`（85,411,637）、`vgn-drive-updater`（220,096,944）。
- 全部大目录 robocopy 退出码均为 1（有文件复制成功、无失败），目标字节/文件数与源一致（例：OD Temp 1,376 文件 / 3,526,149,031 B；.accelerate 1,754 文件 / 6,532,420,744 B；.bun cache 20,382 文件 / 336,588,472 B），随后源目录已删除。`.bun\install\cache` 内部的 358 个内部 junction 已由 robocopy `/XJ` 排除（只保留真实文件副本），源用 `rmdir /s /q` 安全删除。
- 两个 `CachedExtensionVSIXs` 与 `ipch` 为整目录移动；`.nuget` 仅移动 `packages\`，父目录保留；`.cache` 其余子目录（ai-novel-editor、chroma、scapy 等）保留；`.bun\install` 父目录保留；`vscode-cpptools` 最新哈希目录保留；updater 目录与 `pending\` 保留。

## 3. 跳过 / 未处理项（21 条 manifest 记录 + 未逐条列出的未批准项）

| 状态 | 对象 | 大小 | 原因 |
|---|---|---|---|
| skipped_junction | `AppData\Local\npm-cache` | 1,065,989,610 B | 已是 junction → `E:\meme2\offload\c_users_inliver\AppData-Local__npm-cache`，C 盘无实际占用，移动链接不会释放空间且会破坏现有 offload；未动 |
| skipped_junction | `AppData\Local\pip` | 672,641,594 B | 同上，junction → `E:\meme2\offload\…\AppData-Local__pip` |
| skipped_junction | `AppData\Local\go-build` | 397,784,967 B | 同上，junction → `E:\meme2\offload\…\AppData-Local__go-build` |
| skipped_junction | `AppData\Local\CrashDumps` | 197,863,684 B | 同上，junction → `E:\meme2\offload\…\AppData-Local__CrashDumps`（10 个 dmp 实际在 E 盘） |
| skipped_running_app | `Tencent\QQ\Temp` | 1,368,890,079 B | QQ.exe 正在运行（D:\QQNT\QQ.exe，9 进程）；不关应用、不动运行中应用数据，未尝试 |
| skipped_running_app | `Tencent\QQ\webkit_cache` | 1,275,756,235 B | 同上 |
| skipped_running_app | `Tencent\QQ\AuTemp` | 715,340,386 B | 同上；`libcef` 未列入、未动 |
| skipped_running_app | `AppData\Local\qq-chat-updater\installer.exe` | 121,596,200 B | 虽 >180 天，但其应用 QQ 正在运行，从严跳过 |
| skipped_forbidden | `C:\Windows\Temp` | 169,748,733 B | 任务书严禁触碰 Windows 系统目录，从严跳过（未计算其中 >7 天文件） |
| skipped_forbidden | `C:\Users\inliver\.claude\downloads\claude-2.0.37-win32-x64.exe` | 85,189,988 B | 任务书严禁触碰任何 `.claude` 目录及内容，跳过（文件仍在原处） |
| skipped_forbidden / running | Edge / Chrome 缓存 | — | 浏览器配置属禁止项；msedge.exe 正在运行；未触碰 |
| skipped_not_approved | `C:\Users\inliver\go\pkg` | 3,665,895,717 B | 报告 §6.B.5（低–中风险，需确认是否离线构建），不在 §6.A 批准范围；未动 |
| skipped_recent | `5eclient-updater`（2026-08-02）、`@zcodedesktop-updater`（2026-08-15）、`cherrystudio-updater`（2026-08-04）、`luketv-updater`（2026-09-13）、`mihomo-party-updater`（2026-11-20）的 `installer.exe` | 833,706,922 B 合计 | 未满足报告模板 C“mtime >180 天”条件；未动 |
| skipped_no_installer | `adrive-desktop-updater\pending`（145,570,770）、`quark-cloud-drive-updater\pending`（130,787,899）、`xyz.chatboxapp.app-updater\pending`（157,984,874）；另 `unityhub-updater`、`skybox-updater`、`cursor-updater` 无 installer | 434,343,543 B 合计 | 无 `installer.exe`；按模板 C 只处理 `installer.exe`，未动 `pending\` |
| 未纳入 | §6.B / §6.C / §6.D 其余全部项（`.codex.bak`、`.codex\sessions`、`.rembg`、Reqable、DingTalk、WMPVP/5E demo、Downloads、Screenshots、Documents、HiSuite、PycharmProjects、extensions、ms-playwright、camoufox、Roaming\npm、SogouPY、浏览器配置、页面/休眠文件等） | — | 不在批准范围 / 用户数据 / 禁止项；一律未动 |

> 没有 `locked` 项：所有目标在执行时均未被占用，robocopy 退出码均 <8，文件复制后长度校验一致。

## 4. 校验与安全边界确认

- `manifest.csv` 生成于 `E:\c-drive-quarantine\2026-12-17\manifest.csv`（UTF-8 BOM，614 行数据 + 表头；列：`seq,item,original_path,size_bytes,mtime,new_path,status,note`）。593 条 `moved` 行逐条校验：quarantine 目标存在、源路径已不存在，**verify issues = 0**。
- 保留项复核（全部仍存在）：`.nuget`（空目录）、`.cache\scapy` 等未列子目录、`vscode-cpptools\a0591ba179245fa76a5810343e09a56b`、`adspower_global-updater\pending` 等 updater 目录、`Tencent\QQ\Temp`、`C:\Windows\Temp`、`.claude\downloads\claude-2.0.37-win32-x64.exe`、`npm-cache` junction 及其 `E:\meme2\offload\…` 目标（4 个 junction 目标均完好）。
- 未触碰：任何 `.claude` 路径、`E:\新worldbox项目调查` 下任何文件、`Downloads`/`Documents`/`Desktop`/`Pictures`/`Screenshots`、`Windows`/`Program Files*`/`ProgramData`、凭据/密钥/配置、页面/休眠文件；未结束进程、未改权限、未改 Hong 环境变量、未执行 git 操作（主进程负责提交）。
- 未删除任何内容：所有被移走的文件均完整位于 quarantine，可原路移回。

## 5. 异常与说明

1. **4 个“低风险项”实际已是 E 盘 junction**：`npm-cache`、`pip`、`go-build`、`CrashDumps` 均为 `C:\Users\inliver\AppData\Local\*` → `E:\meme2\offload\c_users_inliver\AppData-Local__*` 的目录 junction（目标存在），数据不在 C 盘。这正是报告估算 §6.A 约 10 GB 中约 2.2 GB 实际不可回收的原因；本次没有移动这些 junction（移动链接不释放空间且会破坏现有 offload）。
2. **E 盘可用空间异常波动**：同一时间窗内 E 盘可用从 194.3 GiB 跳到 329–348 GiB，又出现 used 在 1 分钟内 +113 GB 的跳变；本次仅向 E 写入约 14 GiB 的 quarantine，无法解释该波动，推断有其他并行任务/进程在 E 盘大量操作。C 盘可用增量（+20.65 GB）高于本次 manifest 归因值（15.25 GB / 14.21 GiB）约 5.4 GB，也归因于同时段外部活动；**建议以 manifest 字节数为本次清理的可归因释放量**。
3. **编码小问题（已修正）**：PowerShell 5.1 把 UTF-8 无 BOM 脚本里的 `§` 误读为 `搂`（写入 `rows.jsonl` 的 note），`manifest.csv` 已由 Python 修正为 `§`；路径/大小/状态不受影响（均为 ASCII 路径）。
4. **Temp 旧文件收益极小**：558 个文件仅 650,399 B；已逐文件移动并记录。
5. **未删除 quarantine**：按“移 E 不直删”原则，需观察 1–7 天无异常后再由用户/主进程决定是否删除 `E:\c-drive-quarantine\2026-12-17\`。

## 6. 后续可选（需主进程/用户决定，本次均未动）

- 关闭 QQ 后可移：`Tencent\QQ\Temp` + `webkit_cache` + `AuTemp`（3.24 GiB）+ `qq-chat-updater\installer.exe`（116 MiB）。
- `C:\Users\inliver\go\pkg`（3.41 GiB）：确认近期无离线 Go 构建后可移 E（或 `go clean -modcache`）。
- 6 个 pending-only updater 目录（0.40 GiB）与 5 个未满 180 天的新 installer（0.78 GiB）。
- `.claude\downloads\claude-2.0.37-win32-x64.exe`（81 MiB）：如主进程确认可动，需单独授权（本次按禁令未动）。
- 其余迁移项见审计报告 §6.C（`.codex.bak` 1.8 GB、`.codex\sessions`、`.rembg`、Reqable、Downloads/HelloSuite/Screenshots、extensions 等）。

## 7. 产物与脚本路径

- Dry-run：`E:\新worldbox项目调查\参考项目\synthesis\ops\c-drive-cleanup-dryrun.md`
- 执行报告：`E:\新worldbox项目调查\参考项目\synthesis\ops\c-drive-cleanup-execution.md`（本文件）
- Quarantine 根：`E:\c-drive-quarantine\2026-12-17\`（C 盘镜像目录 `C\...`）
- Manifest：`E:\c-drive-quarantine\2026-12-17\manifest.csv`
- 脚本与日志：`E:\c-drive-quarantine\_scripts\`（`execute.ps1`、`build_manifest.py`、`finalize.ps1`、`inventory.ps1`/`inspect*.ps1`/`verify_state.ps1`、`rows.jsonl`、`exec_phase1.log`、`exec_phase2.log`、`exec_phase3.log`、`logs\*.log`、`inventory.json`、`verify_state.txt`）
- 时间线：19:04 基线测量 → 19:05–19:08 dry-run 枚举与文档 → 19:09:24–19:09:47 phase1（OD Temp + 百度 .accelerate）→ 19:09:53–19:14:40 phase2（开发缓存/VSIX/cpptools/.bun）→ 19:14:49–19:15:06 phase3（updater 旧 installer + Temp 旧文件）→ 19:15–19:17 manifest 构建、校验、空间复测。
