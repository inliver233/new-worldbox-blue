# Agent Note: 用原游戏 trace 差分回放、位级单测与脚本化 UI 回放证明“行为兼容”

Status: implemented

## Problem

“行为兼容”不能靠 README 声明或几个冒烟测试证明：模拟差异往往来自很小的东西——移动扣费每 tick 的取整、门打开延迟、随机抽签次数、平局排序、浮点宽算与收窄、hash 错峰相位、系统处理顺序。只写“规则单测”（断言某个函数在给定输入下的返回值）无法发现这些时序/顺序/抽签偏差；而完整录制游戏又可能涉及版权与分发问题。项目需要一个既能逐 tick 验证、又能在没有安装/录制物的公开环境中降级运行的测试体系。

## Decision

项目组合了四层验证手段，并在代码与文档里用统一标签标注可信度：

1. **差分回放（DIFFERENTIAL VERIFIED）**：`crates/rimworld_sim/tests/differential.rs:1-60` 读取本地录制的原游戏 trace（`tick,x,z,next_x,next_z,cost_left,cost_total,job,move_speed`），用相同起点/状态在 `Sim` 中回放并逐 tick 比较；其他 `differential_*.rs` 覆盖建造、采矿、光照、温度、狩猎、睡眠等子系统。录制物来自本地诊断 Mod，不随仓库分发，从 `local/research/traces/` 或 `FERROCOLONY_TRACES` 读取，缺失时测试直接跳过（`tests/differential.rs:1-11`、`README.md:202-211`）。`docs/status.md:9-15` 定义了 `STATIC VERIFIED`（仅按数据/行为描述核对）、`DIFFERENTIAL VERIFIED`、`COMPATIBILITY TODO: currently approximate` 三种标签，并在代码注释中统一使用（如 `sim.rs:725-728`、`path.rs:105-108`、`sim/combat.rs:146-147`）。
2. **位级固定用例**：`rand.rs:233-262` 固定 6 组种子的前几个 `int()` 输出与 `value()` 的 f32 位模式；`ranged.rs:742-880` 断言距离因子、种子命中/未命中/掩体结果与秒→tick 的位级一致；`mood.rs:731-1050` 对 `seek`、记忆合并、过期、分组、崩溃计数与恢复抽签做固定结果；`hash.rs:45-78` 用原游戏观测到的需求 tick 列表（id=1046、间隔 150 → 119/269/419/569）验证错峰。
3. **合成 Defs 的无安装单测**：`sim.rs`、`think.rs`、`work_tests.rs`、`health.rs`、`mood.rs` 等内置测试用最小 XML 构造 `GameDefs`（如 `mood.rs:731-760` 的 `DEFS`），覆盖不依赖真实游戏安装的规则与顺序。
4. **脚本化回放与 UI 自动测试**：`crates/rimworld_app/src/script.rs:1-60` 定义 `--play <file>` 的按键/悬停/点击/拖拽/`uiclick`/`tick`/`shot`/`quit` 等命令，`ScriptPlugin` 在 `PreUpdate` 注入与真实输入相同的资源（`script.rs:242-250`）；`autotest.rs:38-110` 支持 `--order`、合成指针事件（`click-test`/`box-test`）、按帧或按 tick 截图后退出。`--check` 路径只加载 Defs/建图/打印摘要（`app/main.rs:47-49`、`app/boot.rs`）用于环境自检。

## Alternatives considered

- **只写规则级单元测试与静态核对（STATIC VERIFIED）** — 最强论据：不需要任何游戏录制物，可在公开 CI 全量运行，测试不依赖本地安装与时间敏感 trace，维护成本低。否掉的原因：规则单测无法发现抽签次数/顺序、浮点求值宽度、堆弹出顺序、hash 相位造成的 tick 级差异；这类差异正是“行为兼容”的核心，作者用 `DIFFERENTIAL VERIFIED` 与 `STATIC VERIFIED` 明确区分两者可信度（`docs/status.md:9-15`），并在注释中把很多未对拍的规则标为 `COMPATIBILITY TODO: currently approximate`。
- **把原游戏的录制文件提交进仓库** — 最强论据：CI 可以直接跑全部差分测试，结论可公开复现。否掉的原因：`docs/provenance.md:13-31` 明确禁止提交任何来自游戏的内容（XML、纹理、反编译产物、dump 等，录制物属于游戏派生研究工件），仓库用白名单 `.gitignore` 与 Git hooks/`guard.sh` 强制执行；因此录制物留在 `local/` 且测试缺失时 skip。
- **只用手工/截图验收** — 最强论据：实现简单，能覆盖界面与基本流程。否掉的原因：截图无法逐 tick 验证移动扣费、睡眠时刻、门延迟等；因此保留 `--screenshot` 作为补充（`autotest.rs:79-110`）而非唯一手段。

## Consequences

- **收益**：差分 trace 能把“看似能跑”变成“逐 tick 对齐”的硬证据，并直接驱动了 `hash.rs`/`rand.rs`/`netsort.rs`/`path.rs` 等基础件的精确复刻；位级单测在无游戏安装的环境也能运行；`--play` 让整条“输入→UI→设计器→命令→模拟→渲染”链路可无人值守回归。
- **代价与已知上限**：公开环境没有录制物时差分测试 skip，`DIFFERENTIAL VERIFIED` 全仓仅 6 处、`STATIC VERIFIED` 1 处，大量行为仍为近似（`COMPATIBILITY TODO` 308 处）；录制测试依赖固定的原游戏版本（1.6.4871 rev591，`docs/compatibility.md:5-8`）与诊断 Mod；脚本化 UI 依赖元素名与帧数，UI 改动会让脚本脆弱；`docs/research.md` 未发布导致部分 `§` 引用无法复核（`README.md:269-270`）。重访信号：需要公开 CI 验证兼容性时，应提供“合成/脱敏的黄金 trace + 回放驱动”而非依赖游戏录制件；规则变化时同步更新位级断言与标签。

## Verification

可在有安装与录制物的本地运行 `cargo test --workspace`；无安装/录制物时这些测试按 `README.md:202-211` 与 `tests/differential.rs:1-11` 跳过。静态核对点：`docs/status.md:9-17` 的标签定义、`rand.rs:233-262` 的位级断言、`ranged.rs:742-880` 的录制位级测试、`script.rs:1-60` 的脚本命令表与 `autotest.rs:38-110` 的注入/截图实现。
