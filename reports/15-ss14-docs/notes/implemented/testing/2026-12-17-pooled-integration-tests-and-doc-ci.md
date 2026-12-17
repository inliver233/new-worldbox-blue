# Agent Note: 池化集成测试、全量原型校验与文档 CI 门禁

Status: implemented

## Problem

Space Station 14 的行为由大量 YAML 原型、数据驱动的系统与跨系统交互构成，单测难以覆盖“真实加载与模拟后是否仍一致”：YAML 的拼写错误或隐蔽继承问题在启动时才暴露，代码改动可能悄悄破坏跨系统行为（如某物品被错误地优先消费）。同时，文档站内容由社区开放式编辑，容易出现“页面存在但不在目录树里”“引用外部万图导致不可离线构建”“伪造过时页面”的问题（`src/en/ss14-by-example/your-first-integration-test.md:5-15`；`src/en/general-development/codebase-info/releases.md:3-11`；`tests/test_summary.py:1-3`）。

## Decision

仓库用三层自动化门禁把“运行行为”“内容数据”“文档可发现性”都纳入 PR 检查。

- **集成测试池**：`Content.IntegrationTests` 运行真实加载资源、YAML 解析、原型管理与服务端/客户端模拟的短时测试；PR 必须全部通过。测试基类（`GameTest`、`InteractionTest`、`MovementTest` 等）封装玩家 mob、网格与交互辅助；`PoolManager` 复用并行的服务端/客户端模拟对与实体系统，`TestPair` 暴露 Client/Server 实例、CVar 与依赖解析；每个测试结束后 `TestPair` 清理测试地图与实体，nullspace 实体需用 `GameTest.SSpawn` 等跟踪清理；大规模回合变更用 `PoolSettings { Dirty = true }` 丢弃重建（`your-first-integration-test.md:39-60,166-201`；`src/en/general-development/tips/debugging-tools.md:39-55`）。示例断言流程：`SpawnTarget("MobHuman")` → `Comp<InteractionPopupComponent>` → `Assert.That(..., Is.Default)` → `await Interact()` → 断言字段变化（`your-first-integration-test.md:89-161`）。
- **原型与命令校验**：`Content.YAMLLinter` 对所有 `.yml` 原型执行反序列化与字段校验，报告不能序列化的原型（`debugging-tools.md:33-37`）；Partial 原型可通过 `IPrototypeManager.ValidateDirectory(partialNoOriginalError)` 检查悬空 partial（`src/en/robust-toolbox/partial-prototypes.md:286-290`）；SS14 的 Toolshed 命令必须声明权限，由集成测试 `AdminTest.AllCommandsHavePermissions` 强制检查（`src/en/robust-toolbox/toolshed/development.md:336-343`）。
- **文档站 CI**：每次 PR 用固定版本的 `mdbook` 及插件链构建站点并上传 `book/html` artifact 供人工查看（`.github/workflows/test.yml`）；`tests/test_summary.py` 检查 `src/en` 下所有 `.md` 都被 `src/SUMMARY.md` 链接（豁免 `assets`/`templates`），缺失返回非零（`tests/test_summary.py:17-82`）；`tests/test_image_links.py` 禁止任何非白名单主机的图片外链，只允许 `spacestation14.com` 与 `hedgedoc.spacestation14.com`，强制资源自托管（`tests/test_image_links.py:19-61`）。push 到 `master` 时通过 GitHub Pages 部署（`.github/workflows/deploy.yml`）。
- **测试运行建议**：在 IDE 或 `dotnet test -e COMPlus_gcServer=1` 中开 server GC，文档称可把集成测试时间减半；`dotnet test --filter` 可只跑单个测试（`debugging-tools.md:39-74`）。

## Alternatives considered

- **每个测试单独启动全新服务端/客户端** — 最强理由：隔离最好，不存在测试间状态污染或复用带来的隐藏耦合。被否原因：启动加载资源与原型非常耗时；`PoolManager` 复用模拟对并允许并行跑测试，“在整套测试上节省大量时间”（`your-first-integration-test.md:194-198`），因此改为池化 + 显式 `Dirty` 重启。
- **只做单元测试与人工游戏内验证** — 最强理由：单元测试快且确定性好；人工测试能覆盖真实手感。被否原因：大量缺陷只在加载资源、YAML 解析与跨系统交互时出现（例如拿物品时某动作覆盖拥抱），集成测试能在 PR 阶段稳定捕获（`your-first-integration-test.md:5-15`）；文档强调 unit test 与 integration test 的区别（`debugging-tools.md:49-55`）。
- **用外部链接检查器（link checker）替代自研脚本** — 最强理由：现成工具功能全面，无需维护脚本。被否原因：对“SUMMARY 覆盖所有页面”与“禁止外链图片（强制自托管）”这类项目特定规则，外部检查器无法表达；仓库用两个几十行的 Python 脚本即可在 CI 上稳定执行，并且 `mdbook-linkcheck` 因绝对链接/LaTeX 误报被 `warning-policy = "ignore"`（`book.toml:45-51`；`tests/test_image_links.py:1-5`）。

## Consequences

- **收益**：PR 自动捕获原型反序列化错误、跨系统回归、权限遗漏、文档不可达与外部图片引用；池化与并行让测试可接受；文档构建 artifact 让评审无需本地装工具。
- **代价与已知上限**：集成测试较慢，仍建议 `--filter`；池化带来状态泄漏风险——必须记得清理 nullspace 实体或标 `Dirty`（`your-first-integration-test.md:166-182`）；当测试间相互影响时排错成本高；文档脚本只覆盖 `src/en`，`src/ru` 未纳入；`mdbook-linkcheck` 实际被忽略可能放过死链；YAML Linter 与 `AllCommandsHavePermissions` 等检查依赖 SS14 侧工程，其实现源码不在本仓库，无法在此验证。
- **重访信号**：出现测试因共享池互相污染而偶发失败时，应扩大 `Dirty` 使用或改进清理钩子；若文档目录迁移/多语言启用，需要把 `src/ru` 与 `SUMMARY.md` 多语言结构纳入脚本。

## Verification

- 测试框架：`your-first-integration-test.md:39-201`；`debugging-tools.md:39-74`。
- 校验工具与权限测试：`debugging-tools.md:33-37`、`partial-prototypes.md:286-290`、`toolshed/development.md:336-343`。
- 文档 CI：`.github/workflows/test.yml`、`.github/workflows/test-summary.yml`、`.github/workflows/test-image-links.yml`、`.github/workflows/deploy.yml`、`tests/test_summary.py`、`tests/test_image_links.py`、`book.toml:45-51`。
