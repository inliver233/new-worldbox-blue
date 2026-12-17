# Agent Note: 清理删除授权（D20）、指令记录与三处同步纪律、C 盘移 E 隔离区清理经验

Status: implemented

## Problem

- **清理删除的摩擦与风险**：D05/U13 明确不向用户提问，但原型/实现子进程整理误放文件、空目录、临时构建产物、可再生成缓存时若逐项确认会阻塞主进程并反复触发终端危险命令确认；用户 U20 指示“以后这些删除也直接进行 不要询问我”。另一方面，直接删除存在误删只读仓、原始草案、`.git`、`.secrets/` 或用户个人数据的风险，需要明确的安全边界与可恢复手段。
- **C 盘已满阻塞工具链**：C 盘 200 GiB 已用 193.5 GiB、仅剩 1.383 GB（约 100% 满），用户环境又要求“C 盘满勿写 C 盘”；需要在不询问用户、不关闭用户应用、不触碰系统/用户数据的前提下回收空间。
- **指令分散、易在压缩后漂移**：用户原话存档（U01…U29）、结构化摘要（`workspace/state/directives.csv` D01…D29）、主进程总纲（`CLAUDE.md` §二）与子进程须知（`AGENTS.md` §1）分属不同文件；若只更新其中一处，压缩恢复后子进程可能按旧规则执行（例如 D27–D29 已入 CLAUDE.md/CSV/用户记录，但 `AGENTS.md` §1 仍停在 U26/D26）。需要把“用户原话 / 主进程执行口径（P、D）/ 落盘规则”的记录与同步纪律写死。
- 现有 [并发与实现工作流笔记](2026-12-17-concurrency-and-implementation-workflow.md) §4 只简要记了 U20/D20 的受限条件，未记录 C 盘清理执行结果与经验，也未记录指令记录与三处同步纪律；故另立本过程笔记并互链。

## Decision

### 1. D20 清理删除授权（受限条件）

- **授权范围**：子进程/主进程对**自己创建的误放目录、空目录、临时构建产物、原型中间文件、可再生成缓存**可直接 `rm`/`rmdir` 清理，**不再询问用户**（依据 U20/D20 与 D05/U13）。
- **安全边界（硬约束）**：
  1. 只删明确属于本工程且可再生成的路径；使用相对路径或精确全路径；**禁止**把工程根、`repos/`、原始草案目录 `从零开始的全新worldbox文档大全（也是最初的草案）/`、`.git/`、`.secrets/`、用户个人目录作为删除参数。
  2. 删除前后记录到日志；可恢复的优先移到 `E:/c-drive-quarantine` 或项目内 `.trash/` 再处理。
  3. 拿不准的路径跳过并记录理由；不要为了绕过安全保护而做危险操作。
  4. **C 盘清理不做自动删除**：先出只读计划与干跑报告（`synthesis/ops/c-drive-cleanup-plan.md`、`c-drive-cleanup-dryrun.md`），由主进程确认（同样不向用户提问），执行采用“只移动、不删除”的隔离区方案。

### 2. C 盘清理经验（2026-12-17 19:04–19:17 执行，移 E 隔离区）

- **方式**：只移动、不删除——robocopy 复制到 `E:\c-drive-quarantine\2026-12-17\C\<原路径镜像>` → 校验退出码/目标字节数与源一致 → 删除源；文件为复制→长度校验→删源。未结束任何进程、未改权限/环境变量、未动 junction、未执行 git 操作、未触碰禁止目录与用户数据。详见 `synthesis/ops/c-drive-cleanup-execution.md`。
- **结果**：移动 **593 条**（35 个非 Temp 项 + 558 个 Temp 旧文件），合计 **15,253,228,734 B ≈ 15.25 GB / 14.21 GiB**（manifest 归因释放量）；locked 0、error 0、partial 0；跳过 21 条。`manifest.csv` 614 行数据（593 moved 行逐条校验，verify issues = 0），位于 `E:\c-drive-quarantine\2026-12-17\manifest.csv`。
- **回收观测**：C 盘可用从清理前 1.383 GB → 清理后 22.033 GB（观测增量 **+20.65 GB**；清理后 `fsutil` 22.0 GB、`df` 23G Avail）。观测增量高于 manifest 归因值约 5.4 GB，同时段 E 盘可用空间出现与本次操作无关的剧烈波动，故**归因释放量以 manifest 的 15.25 GB / 14.21 GiB 为准**。
- **跳过项的教训（21 条）**：
  - 4 个“低风险项”（`npm-cache`、`pip`、`go-build`、`CrashDumps`）实际已是 C→E 的目录 junction，C 盘无实际占用；移动 junction 不释放空间且会破坏现有 offload，故未动（报告估算中约 2.2 GB 实际不可回收）。
  - 运行中应用数据（QQ 的 `Temp`/`webkit_cache`/`AuTemp` 与 `qq-chat-updater` installer.exe）跳过，不关应用、不动运行中应用数据。
  - 禁止目录：`C:\Windows\Temp`、任何 `.claude` 路径（含 `.claude\downloads\claude-2.0.37-win32-x64.exe`）从严跳过。
  - 不在批准范围：`C:\Users\inliver\go\pkg`（约 3.67 GB，未批准）、未满 180 天的 updater installer、无 `installer.exe` 的 `pending\` 目录；用户数据目录一律未动。
- **操作细节**：`.bun\install\cache` 的 358 个内部 junction 用 robocopy `/XJ` 排除（只复制真实文件），源用 `rmdir /s /q` 安全删除；`CachedExtensionVSIXs` 与 `ipch` 整目录移动；`.nuget` 仅移 `packages\`、`.cache` 其余子目录保留；PowerShell 5.1 会把无 BOM UTF-8 脚本里的 `§` 误读，写脚本/清单后需用 Python 修正编码（路径/大小/状态不受影响，均为 ASCII）。

### 3. 指令记录与三处同步纪律（P/U 记录体系）

- **三层记录**：
  1. **用户原话（U）**：`用户全部指令记录.md` 逐条存档 U01…U29（原话 + “执行口径”段；U27 另含“思想可驳回”补充原话）；附“持续有效的行为准则”对照表。
  2. **结构化（D；含流程/执行口径 P）**：`workspace/state/directives.csv`（字段 `id,date,source,summary,implementation,status`）登记 D01…D29；每条含来源、摘要、落实载体与状态（`done`/`active`/`ongoing`），主进程执行口径/流程条目（P 类）与 D 条目同表同号追踪。
  3. **落盘规则**：`CLAUDE.md` §二（主进程总纲）与 `AGENTS.md` §1（子进程须知）按同一 D 编号写入行为规则；新用户指令到达时，在同一批次内完成“U 原话 + D 结构化 + CLAUDE.md/AGENTS.md 同步”，并提交/推送（D14/D16/D22）。
- **同步边界**：`workspace/state/**`、`CLAUDE.md`、`AGENTS.md`、`.agents/notes/` 仅主进程写（M-08-8 与 U01 铁律）；子进程只读。跨领域发现写 `synthesis/blueprint/INBOX.md`，由主进程裁决后合入 `SHARED_CONTEXT.md`、`iteration-log.md` 与笔记。
- **版本与笔记纪律**：每波次 `git add -A && git commit` + 推送双仓（docs → `new-worldbox-blue` main、game → `new-worldbox-game` main）+ 里程碑 tag；决策笔记**优先原地同步事实**（路径/符号/默认值/编号），决定或理由翻转才新开一篇并互链；过时提案转 `rejected — <原因>` 或删除，可归档的 implemented 才走 archived 封印；每次变更后 `npm run verify-notes` 三线全绿。
- **已知缺口（截至 2026-12-18）**：`AGENTS.md` §1 仅同步到 U26/D26，U27–U29/D27–D29 尚未写入 AGENTS.md（CLAUDE.md §二、directives.csv、用户全部指令记录均有）；`synthesis/ideas/IDEAS_REGISTRY.md` 与 `workspace/state/ideas.json` 对 I-04…I-06 尚未登记、I-01…I-03 状态列未回写 `adopted`。均由主进程在后续波次补齐（本任务仅改 `.agents/notes/`）。

## Alternatives considered

- **继续对空目录/临时产物逐项向用户确认清理（不授权自动删除）** — 最强论据是零误删风险、最保守。但用户 D05/U13 明确“不要向用户问任何问题”，且 U20 直接指示删除类清理不再询问；故授权直接清理，同时用“只删可再生成路径、精确路径、禁区清单、拿不准跳过并记日志、优先移隔离区”约束风险。
- **C 盘低风险项直接删除，不先移到 E 盘** — 最强论据是省去约 14 GiB 的 E 盘隔离区占用、操作更快。但直接删除不可恢复、误删用户数据的代价不可承受，且用户只授权清理自建可再生成路径；故采用“robocopy 复制 → 校验 → 删源”的只移动方案，保留可原路移回的隔离区。
- **把 4 个已是 junction 的“低风险项”也移动或删除** — 最强论据是按报告清单逐项执行更彻底。但 junction 指向 E 盘 offload 目标，移动链接不释放 C 盘空间且会破坏现有 offload；故跳过并在报告中说明估算偏高约 2.2 GB。
- **以 C 盘可用空间增量 +20.65 GB 作为本次清理成果口径** — 最强论据是反映用户直观看到的空间变化。但观测增量与 manifest 字节数（15.25 GB）相差约 5.4 GB，且同时段有并行进程大量读写 E 盘，归因不纯；故对外与台账以 manifest 字节数为可归因释放量，+20.65 GB 仅作观测值。
- **只在 `directives.csv` 记结构化摘要，或只改 `CLAUDE.md`，不维护用户原话与 `AGENTS.md`** — 最强论据是少维护一处、CSV 可机读。但压缩恢复后主进程依赖原话与“执行口径”还原意图，子进程依赖 AGENTS.md 约束行为，只看 CSV 摘要会丢失原话 nuance 与 U27 补充这类例外；故采用 U 原话 + D 结构化 + CLAUDE/AGENTS 同号同步的三处纪律，并保留用户原话文件。
- **把清理授权、指令同步与 C 盘经验继续塞进并发工作流笔记同一篇** — 最强论据是少一个文件、一处可查。但并发/SHARED_CONTEXT 裁决笔记已经覆盖 R1/R2 与 worktree 主流程，清理与记录纪律属独立的运维过程主题且有独立证据（`synthesis/ops/*`）；故新建本过程笔记并在并发笔记 §4/§5 与 Verification 互链。

## Consequences

- **收益**：子进程清理自建产物不再阻塞主进程与用户（D20）；C 盘从 1.383 GB 空余恢复到 22.033 GB（观测 +20.65 GB，manifest 归因 15.25 GB / 14.21 GiB），且 593 条全部可恢复、verify issues = 0，用户应用与数据零触碰；U/D/CLAUDE/AGENTS 四文件形成可接续的指令记录体系，压缩对话后可按 `CLAUDE.md` → `directives.csv` → `SHARED_CONTEXT.md` → `queue.md` 无损恢复；C 盘避坑经验（junction、运行中应用、`.claude`/Windows 禁区、PowerShell 编码）可复用于下次清理。
- **代价与已知上限**：D20 授权存在误删风险，只能靠禁区清单、“拿不准跳过并记录日志”与定期审阅 `synthesis/ops/` 报告兜底，无独立机械门禁；隔离区占用 E 盘约 14 GiB 直到人工清理；4 个 junction 使报告估算中约 2.2 GB 实际不可回收；指令同步靠主进程纪律，当前已存在 `AGENTS.md` 落后 D27–D29 与 `IDEAS_REGISTRY.md` 状态列滞后的已知缺口；C 盘长期仍可能被会话 transcript（`.claude\projects\...` 约 585 MB 且增长）再次写满，需持续归档/监控。
- **触发重访的信号**：出现任何误删/越界删除事故 → 收紧授权并复核禁区清单；C 盘再次接近写满 → 更新清理计划/干跑报告并按批准范围执行；E 盘空间吃紧 → 清理或移走 `E:\c-drive-quarantine` 旧卷；U/D/CLAUDE/AGENTS 出现口径分歧 → 以用户原话（U）为准重裁并同步三处。

## Verification

- D20 与清理证据：`synthesis/ops/c-drive-cleanup-plan.md`、`c-drive-cleanup-dryrun.md`、`c-drive-cleanup-execution.md`、`c-drive-cleanup-plan-SUMMARY.md`；隔离区 `E:\c-drive-quarantine\2026-12-17\manifest.csv`（614 行数据，593 moved，verify issues = 0）；执行报告核对：清理前 C 可用 1.383 GB → 清理后 22.033 GB（观测 +20.65 GB）、manifest 归因 15,253,228,734 B（≈15.25 GB / 14.21 GiB）。
- 指令同步：`workspace/state/directives.csv`（D01…D29；D20 清理授权、D23–D28 资源/观感/IDEAS LAB、D29 槽位纪律）；`用户全部指令记录.md`（U01…U29，含 U20 原话、U27 补充“思想可驳回”、U28、U29）；`CLAUDE.md` §二（D20–D29）；`AGENTS.md` §1（U20/D20、U21/D21、U22/D22、U23/D23、U24/D24、U25/D25、U26/D26；缺口：U27–U29/D27–D29 未入 AGENTS.md）。
- 关联笔记：[并发与实现工作流（§4 清理授权、§5 D23–D28）](2026-12-17-concurrency-and-implementation-workflow.md)、[M-09…M-11 与 IDEAS LAB 第二轮](../architecture/2026-12-18-m09-m11-rulings-and-ideas-lab-round2.md)、[GitHub 备份策略](2026-12-17-github-backup-policy.md)、[工作区契约](2026-12-17-research-workspace-contract.md)；`npm run verify-notes` 全绿。
