# I-01 探索摘要

2026-12-17｜正文 exploration.md（约1.8万汉字）｜快照 web_refs/idea-01/｜克隆 repos/idea-01/{warriorjs,microrts,halite3}｜案例 9+2（Screeps、Robocode、Gladiabots、WarriorJS、Halite、Lux、microRTS、Neural MMO、CodeCombat/CheckiO；Voyager、Mindustry 逻辑块）。

## 五大发现
1. 共同骨架：只读视图→每刻意图/命令→刻末统一裁决、下一拍生效→显式 Memory/实例状态→每刻硬预算（CPU ms、燃料、操作数、API 调用数、动作数）→超限中止/禁用→回放靠确定性。无案例允许脚本直写世界。
2. 隔离与计量并行：Screeps 用 Node vm+fork、超时杀 fork（Node 称 vm 非安全边界）；Robocode 每回合 10,000 次 getXXX 上限；WASM 有 wasmtime 燃料/NaN 规范化、wasmi 燃料/可禁浮点/两次审计；mlua sandbox() 仅 Luau；Rhai max_operations 默认不限；Screeps: World 已用 WASM 支持多语言。
3. 确定性十约束：固定步长、无墙钟、受控 RNG(seed+脚本+实体+tick+salt)、燃料/操作数中止、固定合并顺序、无 I/O、浮点定点化、显式状态、content hash+ABI 版本、带脚本 replay；墙钟只做熔断并记 Fact。
4. 蓝图现状：05 已用 RON 关系表+when+效用+小 FSM+神话状态表覆盖大部分行为，明确不用行为树/GOAP(05:196-206)；01:113 仅把 Mod 脚本接口列为 MAY。脚本层应 opt-in：独立 crate wb_script（feature 默认关，先做 Rhai 或 mlua+Luau 原型），阶段 4b 只读 WorldView(H2 过滤)+输出 Intent/Proposal，仅英雄/神话/派系领袖/Mod 挂载，预算 0.2–0.4ms/4ms。
5. 方案：B（现在：规则 DSL+校验/Mod 覆盖+预留端口）→C-lite（1–2 人周原型，测 Rhai vs Luau）→D（后置：独立 wb_headless arena，WASM ABI+回放+ELO/幽灵异步+ModHub 治理）。

## 接口要点
BehaviorHost(on_spawn/think/on_event/on_cycle/save_state/load_state)；WorldView{tick,self_view,visible,cells,events,faction,rng}；脚本只出 Intent，非法记 Fact 并回退内置；manifest 声明 runtime/abi/hooks/apply_to/budget/capabilities/content_hash；WASM ABI 导出 wb_init/wb_tick/wb_state_export，导入仅 wb_rng_next/wb_log/wb_emit_intent；存档记 hash/ABI/状态入 world_hash。

## 不做
脚本直写 World、tick 内 LLM/网络/墙钟、Node vm/裸 Lua 当安全边界、全员脚本、强制依赖破坏零依赖与 4ms P95、静默吞错/假迁移、先建平台后验证需求。

## 待验证
正文 §8 共 12 项：运行时 µs/调用与内存基准；跨平台确定性；墙钟熔断策略；状态大小；H2 越权测试；4b 并行化；作者上手成本；LLM 离线生成；沙箱/Mod 治理；D 需求；存档字段；与 I-02/I-03 边界。
