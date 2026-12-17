# Agent Note: 逻辑块的单步 VM、每块预算与文本双表示存档

Status: implemented

## Problem

游戏内玩家可编程逻辑（逻辑块）需要在同一模拟循环里满足：

1. 可写任意脚本（比较、跳转、循环、读写方块、雷达感知、单位控制、世界处理器）；
2. 单服务器上成百上千个处理器时总指令量有界，`while(true)` 或无 `wait` 死循环不能卡死主线程；
3. 指令的文本表示（玩家编辑/蓝图分享）与执行表示（对象/指令数组）可互转，存档可压缩；
4. 世界处理器拥有修改环境的权限，必须与普通处理器隔离（`@server/@client` 常量、`privileged` 标志、编辑器/单机限制）。

## Decision

用“每个逻辑块一个 `LExecutor` + `LogicBuild` 每帧按 `accumulator` 单步执行 + 每块 `ipt` 预算”的模型：

- **预算与节流**：`LogicBlock` 默认 `maxInstructionScale=5`、`instructionsPerTick=1`、`maxInstructionsPerTick=40`（仅 privileged）；预设 micro=2 / logic=8 / hyper=25，world=8 且 `privileged=true, maxInstructionsPerTick=1000`（`LogicBlock.java:45-48`；`Blocks.java:6895-6916, 6998-7007`）。`updateTile` 中：
  `if(accumulator > maxInstructionScale*ipt) accumulator = maxInstructionScale*ipt; while(accumulator >= 1f){ executor.runOnce(); if(executor.yield){ executor.yield=false; break; } accumulator--; } accumulator += edelta() * ipt;`
  增量放在 `while` **之后**，源码注释说明前提是 `WaitI` 的 `curTime` 累加与 `accumulator` 推进保持同步（`LogicBlock.java:555-571`）。
- **单步与让出**：`LExecutor.runOnce()` 用 `counter.numval` 索引指令并在越界/负数时归零；`WaitI` 在等待时 `counter.numval--`（回到自身）+ `yield=true` + `curTime += Time.delta/60f`，`StopI` `counter--; yield=true; stop=true`；`EndI` 结束脚本（`LExecutor.java:110-124, 1231-1272, 903`）。`runLogicScript` 提供进程内脚本入口，默认上限 100_000 条（`LExecutor.java:73-95`）。
- **上限**：`maxInstructions=1000`（可配）、`maxGraphicsBuffer=256`、`maxDisplayBuffer=1024`、`maxTextBuffer=400`；`PrintI` 在 `textBuffer` 达 400 字符截断（`LExecutor.java:40-45, 1051-1075`）。
- **缓存昂贵的感知**：`RadarI` 对建筑每 `30f` tick 重算一次（`Interval`），单位走 `LogicAI.checkTargetTimer`；结果缓存在指令实例的 `lastTarget/lastSourceBuild` 与静态 `best/bestValue`（`LExecutor.java:727-800`）。`ControlI` 对 `LAccess.enabled=false` 设置 `b.lastDisabler = exec.build`，enable 时 `b.noSleep()`（`LExecutor.java:558-590`），与 `BuildingComp` 的 60 帧休眠协作。
- **文本 ⇄ 对象**：54 条语句类用 `@RegisterStatement` 标注，`LogicStatementProcessor` 生成 `LogicIO.write(obj, StringBuilder)` 与 `LogicIO.read(String[] tokens, int length)`（含父类字段、Enum 用 `name()/valueOf`、primitive 用 boxed `valueOf`，末尾 `afterRead()`）（`LogicStatementProcessor.java:14-106`）；`LParser` 用静态 `tokens[16]`、`maxJumps=500`、`opNameChanges` 解析（`LParser.java:12-165`）。
- **存档**：`LogicBuild.version()=5`；`write` 写 `compress(code, links)`（`DeflaterOutputStream`，格式版本字节 1 + code 长度/内容 + 链接 name/short x/short y）→ 变量（非 null 对象 `TypeIO.writeObject`，`@unit` 单列）→ 旧 memory 占位 `i(0)` → `ipt`（privileged 存绝对值，否则 `== 默认值 ? 0 : 值`）→ `tag/iconTag` → 所有 `WaitI` 的 `(index, curTime)` → `accumulator`；`read` 按 `revision` 分支，`revision>=1` 读压缩代码，`>=2` privileged ipt，`>=3` tag，`>=4` Wait/accumulator，`>=5` 普通 ipt；读后 `loadBlock` 延迟到 `checkReadCode()`/`afterReadAll()` 重建（`LogicBlock.java:776-950`）。`pointConfig` 校验 `maxCompressedLen`、`maxByteLen`、`maxLinks`（`:186-230`）。
- **权限与客户端**：`privileged` 处理器需 `accessible()`（非 privileged、编辑器、playtesting 或 `rules.allowEditWorldProcessors`，`LogicBlock.java:121`）；`disableWorldProcessors` 时直接跳过（`:554`）；`LExecutor` 中改世界的指令在客户端 `if(net.client()) return;`；`GlobalVars` 定义 `@server/@client`（`GlobalVars.java:81-82, 210-211`）。`LogicAI.logicControlTimeout=600f`、`transferDelay=90f`（`LogicAI.java:16-18`）。

## Alternatives considered

- **每个处理器一个线程/协程**：天然支持阻塞与长脚本，但成百上千线程的调度与锁成本不可接受，且需与 60fps 模拟顺序同步；项目选择“主循环内单步 + 每块预算”。
- **解释执行文本（AST 遍历）**：易于热更新，但每帧字符串解析与树遍历开销高；项目先汇编为 `LInstruction[]`，文本仅用于编辑/存档/蓝图，并由 `LogicIO` 生成互转代码。
- **持久化编译后的字节码而非文本**：读档更快，但蓝图/粘贴/跨版本迁移与玩家可读性差；项目选择存压缩文本 + 链接 + 少量运行态（Wait 计时、accumulator、ipt）。
- **编译器内嵌任意表达式循环不受限**：最强表达力；但等价于服务器任意代码执行，与沙盒/权限目标冲突，因此设 `maxJumps`、指令/缓冲上限、`privileged` 白名单与客户端不执行改世界指令。

## Consequences

- **收益**：总指令量由 `ipt × maxInstructionScale` 与块数共同封顶；`WaitI`/`StopI` 的 yield 让“等待”不占用预算；雷达 30 tick 缓存把 O(单位数) 扫描摊薄；文本双表示让蓝图分享和存档压缩（Deflate）简单；`version()` 5 级 revision 覆盖多次格式演进。
- **代价/风险**：① `RadarI.best/bestValue`、`LParser.tokens` 为静态共享，单线程假设，Mod/并行执行会竞争（`LExecutor.java:740-741`；`LParser.java:12`）；② 增量放 `while` 之后与 `WaitI` 在 `Time.delta` 上耦合，若其他代码临时改 `Time.delta`（如未使用的 `EntityGroup.fixedUpdate`）会破坏计时语义（`LogicBlock.java:568-570`）；③ `accumulator` 上限 `5*ipt` 会丢弃长时间停顿后的积压，低效/断电时逻辑变慢；④ 逻辑块在 `Groups.build.update()` 内与普通建筑同循环，观察者/主循环阻塞时逻辑块变慢；⑤ 游戏内 VM 是 `LStatements` 文本解析（16 token 栈、`maxJumps=500`）与指令数组，复杂脚本仍需拆块；⑥ privileged 处理器是唯一可改世界的路径，规则 `disableWorldProcessors`/`allowEditWorldProcessors` 必须正确配置，否则等于开放服务器脚本编辑。另：`LogicBlock` 未设 `sync=true`，其执行结果依赖核心/方块快照或建筑同步体现，具体跨端一致性路径待核验。
