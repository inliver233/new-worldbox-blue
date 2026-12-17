# Agent Note: 依赖钉死游戏版本、文档计数机器生成与真机验证矩阵

Status: implemented

## Problem

这是一个注入闭源 Unity 游戏的 Mod，加上一个独立发布的 Python MCP 服务器。三类流程问题反复造成真实故障：一是 Mod 运行时绑定的是游戏目录里自带的程序集，而不是 NuGet 还原结果，一次依赖升级在最坏情况下导致 DLL 加载失败，且普通日志看起来正常（0.3.0–0.3.3 全部无法加载，`docs/compatibility.md:10`；`docs/game-api-notes.md:326-336`）。二是工具/命令数量写在 6 个文件里，手写更新已漂移 3 次，文档与实现不一致（`docs/development.md:129-150`；`CLAUDE.md` “Rules that are easy to break”）。三是发布包是否在真实游戏上运行过，无法从“测试绿了”推出，需要显式记录与持续监控游戏更新。

## Decision

**依赖与游戏运行时对齐**：`mod/Directory.Packages.props` 集中管理版本并将 `Newtonsoft.Json` 钉在游戏自带的 `13.0.2`（注释记录 13.0.4 新增 `JToken.ToString(Formatting)` 重载导致游戏内抛 `MissingMethodException`），`UnityEngine.Modules` 钉在 `2022.3.60`（与 WorldBox 0.51.2 的 Unity 2022.3.60f1 对应），`BepInEx.Core` 为 `5.4.21` 仅手动升级，HarmonyX 不再直接引用，`FluentAssertions` 上限 6.x（v7 转商业许可）；两个项目的 `packages.lock.json` 提交进仓库，`RestorePackagesWithLockFile` 让 `--locked-mode` 生效（`mod/Directory.Packages.props:7-35`；`docs/architecture.md:78-89`）。规则写明“绝不添加未使用的包引用”，依赖变更后检查 DLL 引用并做一次真实 `/capabilities` 调用（`CLAUDE.md`；`docs/game-api-notes.md:332-336`）。

**版本与构建溯源进健康检查**：`VersionDetector` 在启动时计算 `Assembly-CSharp.dll` 的 SHA256 并记录 `Application.version` / `Application.unityVersion`，`/health` 与 `/capabilities` 每个响应都带 `mod_version`、`worldbox_version`、`unity_version`、`assembly_csharp_sha256`（`mod/src/WorldBoxBridge/Reflection/VersionDetector.cs:25-65`；`HttpBridge.cs:731-761`；`HealthCommand.cs:49-61`）。`docs/compatibility.md` 记录 0.51.2 的 Steam build `19962337`（2025-09-13），每日 `compat-check.yml` 读取 Steam public 分支 build id 与 `.github/worldbox-build-baseline.txt` 对比，不一致自动开 `wb-update` issue（`docs/compatibility.md:18-20`）。

**工具表面单一事实来源**：`scripts/gen-docs.py` 在进程内导入 MCP server 询问注册工具、统计 C# 源码声明的命令数，重写文档中 `<!-- gen-docs:begin ... -->` 区域（`total`、`total-words`、`bridge-commands`），并做清单校验；CI 运行 `--check`，发布 PR 用 `--skip-release-version` 跳过未发布版本号检查（`scripts/gen-docs.py`；`docs/development.md:127-150`；`CLAUDE.md`）。

**发布承诺与兼容矩阵**：`docs/compatibility.md` 用状态图例 ✅/🔵/⚠️/❌ 逐版本记录，🔵 表示“构建与测试通过但未在真机验证”，只有 e2e smoke 在真实安装跑过才可标 ✅；`TODOS.md` 的 “Blocked” 节列出四项必须真机确认的检查，并说明当前开发机没有 WorldBox 安装（`docs/compatibility.md:3-21`；`TODOS.md:115-125`）。release-please 由 Conventional Commits 生成 `CHANGELOG.md`，合并使用 merge commit 并写非 Conventional 的 body 以防双计（`CLAUDE.md`；`TODOS.md:82-84`）。

## Alternatives considered

- **跟随 NuGet 最新版（Dependabot 自动合并）** — 版本更新更省事，但游戏自带程序集才是运行时真值；0.3.0–0.3.3 已经证明升级会破坏加载且在 `LogOutput.log` 不可见。项目选择手动升级关键包、钉版本、保留 lockfile，并在依赖 PR 上做真机/清单验证。
- **手工维护文档中的工具数量与命令清单** — 文档转换成本低，但已在 6 个文件里漂移 3 次；`gen-docs.py` 虽然增加脚本与生成标记，却让 `--check` 能在 CI 拦截任何漂移，并把每版本资产数量排除在自动改写之外以免丢失历史信息（`docs/development.md:142-148`）。
- **只公布“已发布版本”，不区分是否真机验证** — 发布记录更简洁，但 0.3.0–0.3.3 的坏 DLL 与 0.5.0/0.6.0 的静态证据会被混为一谈；矩阵保留 🔵 与 ❌ 行，并在 `docs/compatibility.md:20` 说明“空行同样会掩盖问题”。
- **在 CI 里跑真实游戏 e2e** — 能直接覆盖反射路径，但 CI runner 没有 WorldBox（Steam 安装、图形环境、授权限制）；项目将 e2e 设为本地 opt-in（`--run-e2e`），CI 默认跳过（`docs/development.md:113-125`）。

## Consequences

- **收益**：依赖事故有明确规则与检查点；任何 bug 报告可通过 `assembly_csharp_sha256` 精确定位到游戏构建；工具数量与示例响应字段由脚本校验，减少文档/实现漂移；游戏更新有每日监控，真机验证状态对使用者透明。
- **代价与已知上限**：三个发布（0.5.0、0.6.0、待发的 0.7.0）连续依赖静态证据，真机缺陷可能延迟暴露（`TODOS.md:44-49`）；`gen-docs.py --check` 与 release-please 的发布流程耦合，需要 `--skip-release-version` 等特例处理；`TODOS.md:96-104` 提到上下文审计工具对该仓库结构（无 `CODEMAP.md`、无 `doc/README.md`、日期格式等）产生 29 条误报，说明脚本化治理本身也有维护成本。
- **必须重访的信号**：若未来升级 Unity/WorldBox 主版本导致 `UnityEngine.Modules` 与 `BepInEx.Core` 失配，应先做真机加载与 `/capabilities` 冒烟再合并；若真机验证无法长期进行，考虑把 e2e 迁移到可控的带游戏安装的专用 runner 或录制回放夹具。
