# 联机、Mod 架构与 LLM 叙述层研究 · 摘要

**文件**：`research-multiplayer-mod-llm.md`（约 2.3 万中文字）。

**一句话**：联机=把单机命令日志搬上网；Mod=内容加载变成可叠加、可校验、可哈希的 overlay；LLM=在命令日志外再录一条外部输入；三者都挂在 `wb_sim` 命令/事实边界，不另起世界模型。

**核心决策**
1. 联机：P0–P1 单机确定性；P2 默认"主机排序的确定性合作锁步"（意图→排序者赋 seq/commit_tick→CommandBatch 广播→各端重算）+ `wb_save` 快照 cut-over 重连；备选权威主机状态镜像；不做 P2P、预测回滚、默认状态同步。
2. 命令：`Command` 增 `commit_tick/issuer`，`CommandKind` 加 `Player/Mod/Narrative/Net`；客户端只发意图；`invalidate` 加 `Resync/Handover`。
3. 校验：周期 `world_hash`+`PartsHash`+`SyncRing`+`.wbd` 证据包；失步只重同步失步端；快照走独立 lane、缓冲重放、`epoch` 门控。
4. Mod：RON overlay 五阶段（Register→Load 继承/deferred→Patch 拓扑序+interactions→Finalize 校验→Hash）；补丁 Replace/Merge/Append/Remove/Relative/When；热重载三档；脚本 P2 数据行为 DSL、P3 可选 WASM（wasmtime+WIT+fuel），Lua 非首选；引擎内建钩子（订阅点 H01–H19）、只读视图+命令出箱+预算+异常隔离；内建扩展与调试面替代 WorldBox 反射。
5. LLM：可选 crate，默认关闭，只做叙述/外交表演+独立裁判/命名/低频提案；Fact（进 world_hash）/Narrative（进存档不进哈希）/Proposal·ExternalInput（录制）三层分离；提案→Adjudicator→事件日志，双 System 隔离、候选集、预算熔断、test_mode 失败封闭；录制键=blake3(任务+schema+模板+规范化上下文+模型+参数)，重放=seed+命令+外部输入；逐条列 28/29/30 死路径与四项共同空白。

**接口衔接**：12 增段 20 `mod_data`、21 `narrative_log`、22 `external_inputs` 与 D9–D11、`--llm-replay`/`net-loopback`；02 增 `wb_api/wb_mod/wb_script/wb_net/wb_narrative` 五 crate、线程模型、确定性 7–10、CI 与 ADR 7/8/9。

**建议与开放问题**：MM-01…MM-18（Must：MM-01~09、11、14、15）；O-01…O-10 待主进程裁决（联机路线、传输层、专用服、主机迁移、脚本引擎、内容格式、多人 LLM 权威、录制分发、观察者投影、合规）。

**边界**：锚点转引自报告工件（未重读源码，`[待验证]` 需原型抽检），未运行代码。
