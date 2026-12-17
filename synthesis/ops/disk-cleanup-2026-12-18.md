# E 盘 target / 临时构建产物清理报告（disk-cleanup-targets）

- 任务：`disk-cleanup-targets`（运维清理子进程）
- 执行时间：2026-12-18 00:56 – 01:21（UTC+8）
- 授权依据：D20/U20（只删本工程可再生的缓存/临时构建产物；精确路径；禁通配符；拿不准跳过并记录）
- 方法：
  - 只读统计：PowerShell `Get-ChildItem -Recurse` + Node `fs` 递归扫描（size + 最新文件 mtime）
  - 删除：`node -e "fs.rmSync('精确路径',{recursive:true,force:true})"`；`target-v008` 残留部分用 `Remove-Item -LiteralPath`（精确路径）
  - 以下路径**全程未触碰**：`E:/新worldbox项目调查/**`、`E:/rust/cargo`、`E:/rust/rustup`、`C:/**`、`E:/rust/target-merge`
  - 未执行任何 git commit/push（只写本报告文件）

> 重要说明：清理期间存在**并发的其他清理/owner 子进程与活跃编译**。00:56 扫描到的 155 个 `E:/rust/*` 目录中，约 96 个在 01:18 前已由其他进程移除（按其 00:56 扫描大小合计约 102,436 MB ≈ 100.0 GiB）；同时 01:11–01:20 间又有新 target 目录被活跃编译创建（如 `target-fauna-v2`、`target-firstscreen`、`target-review-v012`、`target-powers`、`target-v010b`、`target-v016b`、`target-spike-investigate`、`target-v004` 被删后于 01:19 重建等）。因此 `df` 的总变化不能全部归因于本任务；本任务自身的删除量按删除前扫描/统计的声明大小单列。

## 1. 清理前后 E 盘可用空间（`Get-PSDrive E`）

| 时间点 | Used (bytes) | Free (bytes) | Free (GiB) | Free (GB, 10^9) | 说明 |
|---|---:|---:|---:|---:|---|
| 00:56:23 开始 | 1,893,456,433,152 | 106,996,260,864 | 99.66 | 107.00 | 任务开始（此前其他清理已释放部分空间） |
| 01:13:50 本任务删 target 前 | 1,770,794,475,520 | 229,585,965,056 | 213.82 | 229.59 | 期间 96 个旧目录被其他进程移除（≈100 GiB） |
| 01:15:38 本任务删 9 个 target 后 | 1,741,016,489,984 | 259,363,266,560 | 241.55 | 259.36 | **窗口内 Used −29.78 GB**（本任务声明删除 34.32 GB，并发编译占用约 +4.5 GB） |
| 01:17:19 删旧临时目录/文件后 | — | 257,690,656,768 | 239.99 | 257.69 | 释放 42.99 MB（其他进程波动淹没） |
| 01:20:29 最终 | 1,746,051,112,960 | 254,326,222,848 | 236.86 | 254.33 | 之后仍有活跃编译写入；最终可用 ≈236.9 GiB |

- 任务开始→结束总可用变化：**+99.66 GiB → +236.86 GiB**（合计净增约 137.2 GiB，其中大部分为并发清理/owner 清理贡献，**本任务自身删除约 39.3 GB**，见下）。
- 本任务删除明细（声明大小，按删除前扫描）：10 个 target 目录 **39,272 MB（38.4 GiB / 41.2 GB）** + 22 个临时目录与 28 个文件 **42.99 MB** ≈ **39.31 GB**。

## 2. 本任务删除的目录/文件（精确路径）

### 2.1 过期 target 目录（10 个，mtime > 60 分钟且非 `target-merge`/`cargo`/`rustup`）

| 精确路径 | 声明大小 (MB) | 目录内最新文件 mtime |
|---|---:|---|
| `E:\rust\target` | 3,534 | 2026-12-17 23:03:45 |
| `E:\rust\target-audio` | 9,509 | 2026-12-18 00:09:22 |
| `E:\rust\target-m14c` | 3,658 | 2026-12-17 23:46:09 |
| `E:\rust\target-patrol-c2` | 395 | 2026-12-17 23:44:35 |
| `E:\rust\target-patrol-e2` | 4,940 | 2026-12-17 23:53:14 |
| `E:\rust\target-review-assets-main` | 105 | 2026-12-17 23:22:47 |
| `E:\rust\target-review-audio` | 7,642 | 2026-12-17 23:32:32 |
| `E:\rust\target-v004` | 4,157 | 2026-12-17 23:42:44（01:19 被他人重建，现为新活跃目录，未再触碰） |
| `E:\rust\target-v004-b` | 380 | 2026-12-17 23:34:27 |
| `E:\rust\target-v008` | 4,952 | 2026-12-18 00:17:00（另见下方说明） |
| **合计** | **39,272 MB** | |

- 删除前逐目录重新校验“目录/文件最新 mtime ≥ 60 分钟前则跳过”，并确认 `cargo.exe`/`rustc.exe` 进程数为 0。
- `target-v008`：01:18 扫描时刚越过 60 分钟界线（00:17:00 < cutoff 00:17:31）。Node `rmSync` 首次因**与另一清理进程竞态**完成大部分删除后返回 EPERM（剩余 19 MB：`release/`、`tmp/`、`tmp-wb-headless/`、`ws_test.log`），随后用 `Remove-Item -LiteralPath "E:\rust\target-v008" -Recurse -Force` 成功删除并确认不存在；当时无 cargo/rustc 进程在运行。

### 2.2 过期临时目录（22 个，均位于 `E:\rust\` 顶层）

| 精确路径 | 大小 (MB) | 最新 mtime |
|---|---:|---|
| `E:\rust\blake3-vectors` | 0.56 | 12-17 20:48 |
| `E:\rust\i0-inspect` | 0.08 | 12-18 00:10 |
| `E:\rust\patrol-c-tools` | 1.51 | 12-17 22:21 |
| `E:\rust\patrol-c2-snap` | 10.93 | 12-17 23:36 |
| `E:\rust\patrol-d-fix-repro` | 0.01 | 12-17 22:06 |
| `E:\rust\patrol-d-tools` | 1.30 | 12-17 21:32 |
| `E:\rust\patrol-e2-out` | 11.88 | 12-17 23:53 |
| `E:\rust\recheck-hash-logs` | 0.09 | 12-17 21:46 |
| `E:\rust\review-eco-merge` | 3.25 | 12-17 20:59 |
| `E:\rust\review-i5-logs` | 0.12 | 12-17 23:32 |
| `E:\rust\review-poli-copy` | 1.39 | 12-17 20:35 |
| `E:\rust\review-poli-copy2` | 1.39 | 12-17 20:36 |
| `E:\rust\review-poli-logs` | 1.71 | 12-17 20:39 |
| `E:\rust\review-poli-merge` | 1.99 | 12-17 20:38 |
| `E:\rust\review-wbblake3-tools` | 0.02 | 12-17 20:55 |
| `E:\rust\review-wbblake3-vectors` | 0.03 | 12-17 20:53 |
| `E:\rust\review_tmp_audio` | 1.14 | 12-17 20:44 |
| `E:\rust\tmp` | 0.87 | 12-17 20:55 |
| `E:\rust\tmp-realdriver` | 2.17 | 12-17 21:21 |
| `E:\rust\tmp-review-wbedit` | 0.03 | 12-17 20:51 |
| `E:\rust\tmp-review-wbworld` | 1.71 | 12-17 19:26 |
| `E:\rust\tmp_wbhash` | 0.25 | 12-17 21:31 |

### 2.3 过期临时文件（28 个，均位于 `E:\rust\` 顶层）

- `patch_i6_director.py`、`patch_i6_tests.py`、`patch_i6_tests2.py`（20:56–20:59）
- 日志：`patrol-e-ci-clippy.log`、`patrol-e-ci-test.log`、`patrol_d_fix_test.log`、`patrol_d_fix_test2.log`、`patrol_d_fmt.log`、`patrol_d_gates.log`、`patrol_d_gates2.log`、`patrol_d_gates3.log`、`patrol_d_gates4.log`、`patrol_d_gates5.log`、`review-pipe-clippy.log`、`review-pipe-test.log`、`review-v0618-fauna-bench.log`、`review-v0618-fauna-gates.log`、`review-v0618-longrun-clean.log`、`review-v0618-longrun-gates.log`、`review-v0618-longrun-rerun.log`、`target-review-perfreg-clippy.log`、`target-review-perfreg-merge-clippy.log`、`target-review-perfreg-merge-test.log`、`target-review-perfreg-perf.log`、`target-review-perfreg-test.log`
- 脚本：`target-review-fixtc-deps-2.sh`、`target-review-fixtc-deps-3.sh`、`target-review-fixtc-deps-check.sh`

合计：22 目录 + 28 文件 = **45,078,496 B（42.99 MB）**。

## 3. 保留项与理由

### 3.1 受保护 / 指定保留
- `E:\rust\cargo`、`E:\rust\rustup`：工具链，严禁删除。
- `E:\rust\target-merge`：merge runner 在用（01:06 仍有 mtime 更新）。
- `E:/新worldbox项目调查/**`（含 game、参考项目、game-worktrees、.secrets 等）：禁止删除，全程只读。

### 3.2 保留的活跃/近期 target 目录（约 01:18 扫描，23 个 ≈ 85,910 MB ≈ 83.9 GiB；之后仍有新目录出现）

| 目录 | 大小 (MB) | 最新 mtime |
|---|---:|---|
| `target-align` | 518 | 12-18 00:56 |
| `target-c2fix` | 8,101 | 12-18 00:29 |
| `target-fauna` | 14 | 12-18 00:54 |
| `target-fauna-v2` | 5,131 | 12-18 01:17（活跃） |
| `target-firstscreen` | 11,024 | 12-18 01:17（活跃） |
| `target-hsb1` | 4,749 | 12-18 00:35 |
| `target-patrol-d2` | 9,172 | 12-18 00:33 |
| `target-patrold2` | 2,216 | 12-18 01:17（活跃） |
| `target-powers` | 4,829 | 12-18 01:17（活跃） |
| `target-review-align` | 186 | 12-18 01:17 |
| `target-review-assetsx` | 102 | 12-18 01:13 |
| `target-review-sre2` | 262 | 12-18 01:17 |
| `target-review-v012` | 7,268 | 12-18 01:12 |
| `target-review-v012-mainmerge` | 793 | 12-18 01:17 |
| `target-review-v03417` | 0 | 12-18 00:56 |
| `target-soak` | 8,096 | 12-18 01:07 |
| `target-spike-investigate` | 123 | 12-18 01:17 |
| `target-v003` | 103 | 12-18 01:11 |
| `target-v010b` | 10,659 | 12-18 01:05 |
| `target-v012` | 9,012 | 12-18 00:31 |
| `target-v016b` | 489 | 12-18 01:16 |
| `target-v004`（01:19 重建） | — | 12-18 01:19（活跃） |
| `target-wbnet` | 3,063 | 12-18 01:06 |

- 另：`target-wx` 在 01:13 仍活跃（2,045 MB），01:20 前被其他进程删除，本任务未删。
- 01:20 最终清单中保留的 target 目录共 24 个（含 `target-merge`）。剩余 target 总占用约 80+ GiB，且仍在随活跃编译变化。

### 3.3 保留的近期临时物（60 分钟内被修改，可能正被在飞任务使用）
- 目录：`fixpatrol-e-r2-verify`（00:33）、`patrol-c2-tools`（00:29）、`patrol-d-r2-tools`（01:14）、`patrol-d-tools-r2`（00:32）、`review-assetsx-gen`（01:12）、`review-assetsx-tmp`（01:15）、`review-sre2`（01:16）、`review-v012`（01:17）、`review-v010b`（01:19）、`spike-out`（01:19）、`tmp-hsb1`（00:32）。
- 文件：`align-test.log`（01:00）、`fixpatrol-doc*.log`（6 个，00:17–00:23）、`fixpatrol-e-r2-base.log`（00:16）、`fixpatrol-verify-fast*.log`（00:33/00:37）、`layering-after.err/.json`（00:44/00:45）、`patrol-d-r2-scan.txt`（00:46）、`verifyall-fast*.err/.json`（6 个，00:30–00:52）。

### 3.4 拿不准而跳过的旧临时物（体积很小，留待 owner/主进程裁决）
- `E:\rust\qa-i6-content`（8.0 MB，830 文件，21:18；含 `data`/`data-orig`/`wb`/`wb-main`/`wb-old` 对比副本，可能是 QA 证据）
- `E:\rust\review-v0618-out`（11 文件，约 0.05 MB，00:05；review 输出样例）
- `E:\rust\target-review-perfreg-perf.json`（26,718 B，21:50；性能数字证据文件，其余同名 `.log` 已删）
- `E:\新worldbox项目调查\` 顶层临时目录（因“绝不删除 `E:/新worldbox项目调查/**`”未动）：`tmp`（127.9 MB，770 文件，00:49）、`.scratch-content-fix`（8.2 MB，181 文件，22:28）、`_tmp_r2a`（3.1 MB，22:06）、`.scratch-content-batch2`（1.0 MB，21:04）、`tmp-ext-text`（≈0，20:46）、`.scratch-content-batch2-fix`（≈0，21:33）。

## 4. 报告给 merge runner 的 worktree 异常（未自行删除任何 worktree）

检查时间 01:18–01:19，`git -C E:/新worldbox项目调查/game worktree list --porcelain`；main HEAD 已从任务开始时的 `a84e261` 前进到 `959afe4`（01:12:40）。

- **未注册目录 1 个**：`E:/新worldbox项目调查/game-worktrees/.content-lang-tmp`（5 个文件：`analyze.mjs`、`b2.mjs`、`bestiary.mjs`、`onboarding.json`、`parse_onboarding.mjs`，mtime 00:40–00:46；疑似 `content-lang-pack` 临时脚本目录）。位于禁止路径内，未删。
- **顶层散落文件 4 个**：`review-story-clippy.log`（1,346 B，12-17 20:51）、`review-story-fmt.log`（11 B，20:51）、`review-story-test.log`（31,182 B，20:51）、`_review-align-build.log`（50 B，12-18 01:16）。位于禁止路径内，未删。
- **已合并分支仍保留 worktree 的 16 个**（分支 HEAD 已是 `main` 祖先；标 dirty 的有未提交/未跟踪改动，需 merge runner 确认后再 `git worktree remove` + 删分支）：
  - clean：`arch-p0-types-unify`（feat/arch-p0-types-unify）、`fix-i0-contract`（fix/i0-contract）、`fix-toolchain`（fix/toolchain-docs）、`i1-wbapi`、`i1-wbelem`、`i1-wbworld`、`i3-wbpath`、`i3-wbsim`、`i4-wbheadless`、`i4-wbsave`、`i6-headless-validate-content`（feat/i6-headless-validate-content）、`i6-worldgen`、`v0-17-chronicle-feed`（feat/v0-17-chronicle-feed）
  - dirty：`content-lang-pack`（feat/content-lang-pack，dirty=4）、`fix-patrol-d-r2`（fix/patrol-d-r2，dirty=21）、`v0-16b-verify-v0-upgrade`（feat/v0-16b-verify-v0-upgrade，dirty=1）
- **detached 临时 worktree 8 个**（审校/调查用，建议完成后由 merge runner 移除）：`_review-content-align-merge@959afe4`、`_review-sre2-a@4d7bfa6`、`_review-sre2-b@1f7891b`、`_review-sre2-merge-a@959afe4`、`_review-sre2-merge-b@959afe4`、`_review-v012-i5merge@f4613f4`、`_review-v012-mainmerge@959afe4`、`sim-tick-spike-investigate@3debb34`
- 注册但磁盘缺失的 worktree：0 个（01:18 检查时）。
- 现状：worktree 总数 54 条（含 main），`game-worktrees` 下 53 个注册目录 + `.content-lang-tmp`。注意任务期间有大量新任务/评审在动态创建与复用 worktree，清理前请以最新 `git worktree list` 为准；每个 worktree 自带的 `target*` 若在 `E:/rust` 之外（如在 worktree 内）本次未统计。

## 5. 后续建议

1. 当前 E 盘仍偏紧（最末可用 236.9 GiB，01:11–01:20 期间活跃编译约以 2–5 GB/2 分钟的速度波动），建议主进程/合并 runner：
   - 在每个子任务合并完成后由 owner 清理其专属 `E:/rust/target-*`；
   - 周期性（如每 30–60 分钟）重跑本清理规则（只删 >60 分钟未修改且非 `target-merge`/`cargo`/`rustup` 的 target 目录）。
2. 建议 merge runner 处理第 4 节的 16 个已合并 worktree 与 8 个 detached 临时 worktree，并清理 `.content-lang-tmp` 与散落 log 文件。
3. 本次全程未 commit/push docs 仓；本报告文件仅写入磁盘。

## 6. 备注：并发清理情况
- 00:56 扫描 `E:/rust` 共 155 个目录；到 01:12 已有约 85 个旧目录被其他清理/owner 进程移除，至 01:18 该数字约 96 个（按其扫描大小合计 ≈100 GiB），包括大量 `target-review-*` 与旧次 target；本任务未删除这些目录，但 `df` 的总体改善主要来自这部分并发清理。由于完全并发且文件系统状态高速变化，**无法精确归因各进程的贡献**；本任务贡献按自身删除前统计计为 ≈39.3 GB（10 个 target + 22 临时目录 + 28 文件）。
