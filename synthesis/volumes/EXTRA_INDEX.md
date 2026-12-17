# 分册阶段额外文档索引（EXTRA_INDEX，追加式）

> 规则：每册子进程在文件末尾追加自己的行：`- <相对路径> — 一句话内容 — 字数 — 第 NN 册`。不要重写/删除他人条目。
- synthesis/volumes/05-architecture-performance-gpu.md — 第 05 册：架构范式、性能、并发与 GPU（十二条铁律、ECS/Actor/数据驱动/OOP 对比、三层混合存储与 wb_api crate 表、8 阶段管线、双时钟与倍速、分频/时间轮/固定工作量预算、内存预算表、线程模型、确定性并行、SIMD 与 L1/L2/L3、CPU 权威/GPU 仅视觉、锁步接口、基准与 CI 门禁、开放冲突）— 约 2.1 万中文字（8.8 万字符）— 第 05 册
- synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-05-deterministic-core-thread-and-budget-model.md — 第 05 册 Agent Note 草稿 1：单线程 10Hz 确定性内核、双时钟与倍速、8 阶段、只读固定分区并行、固定工作量预算（非墙钟）、零分配与 LOD 只看模拟状态（含 6 组备选、后果与验收）— 约 7,900 字符 — 第 05 册
- synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-05-cpu-authoritative-gpu-visual-and-wb-api-boundary.md — 第 05 册 Agent Note 草稿 2：三层混合存储（SoA+世代槽位+u64 ID）、纯类型契约 wb_api 与依赖表、CPU CA 权威、GPU 仅视觉层与内存预算（含 5 组备选、后果与验收）— 约 8,300 字符 — 第 05 册
- synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-02-terrain-climate-water.md — 第 02 册决策草稿：16 B 热层注册表、17 步子种子管线、轻物理气候/唯一 sweep_line、显式 priority 群系、flow_dir/RiverClass 与有界 rehydro — 2276 汉字 — 第 02 册
- synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-02-element-grid-physics.md — 第 02 册决策草稿：稀疏元素覆盖层（4 B/格×活跃块）、p=v/40 尺度换算、固定阶段 CA、反应/相变表、CPU 权威/GPU 视觉 — 2259 汉字 — 第 02 册
- synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-03-time-ai-pathfinding-contract.md — 第 03 册 Agent Note 草稿 1：时间、AI 与寻路总契约（10Hz 双时钟 8 阶段、分频注册表+4096 桶时间轮+固定工作量预算续跑、AI 三层与 GOAP 零实现/思考树≠行为树、8×8 CSR+32×32 分区+流场+PathQueue 降级梯+三类失效源；含 9 组备选与后果/重访信号，verify=ok）— 约 3,200 中文字（10,807 字符）— 第 03 册
- synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-03-entity-lod-and-script-boundary.md — 第 03 册 Agent Note 草稿 2：实体表示、LOD 持久分区与脚本/决策边界（三层混合+双轨 ID+唯一生命周期入口；四档 LOD 只看模拟状态、三闸门与积分补结等价；脚本只读 Observation→白名单 Intent 与影响图定位；含 7 组备选与后果/重访信号，verify=ok）— 约 3,600 中文字（10,446 字符）— 第 03 册
