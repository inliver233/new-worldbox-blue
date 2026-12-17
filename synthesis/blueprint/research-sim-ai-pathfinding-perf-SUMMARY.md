# 模拟内核/调度/实体 AI/寻路/性能/测试 · 融合研究摘要（≤1500 字）

**对象**：为 02/05/09/13/14 五章起草的融合设计研究（正文约 1.66 万中文字，SA-01…SA-46，Q-01…Q-13）。依据：43 项目 SUMMARY/ESSENCE/DEEP_DIVE（重点 rim-rs、SS14、Veloren、Mindustry、Widelands、CDDA、Citybound、Thrive、Gaia Maker、Ashfolk、KeeperRL、DwarfCorp、GoblinCamp、Porcupine、Project Alice、ALIEN、Powder Toy、Neighborly）、CONFLICT_PRESCAN、00-baseline-review、草案 00/02/05/09/13/14、`prototype/sim-core` 已落地模块。`prototype-results.md` 尚未产出，凡实测处写「待回填」并给出读取协议。

**十条核心裁决**：
1. 内核=**三层混合**：场层分块 SoA＋实体层分域列式表+稀有组件旁表+世代句柄＋视图层 Bevy ECS；不把通用 ECS 当模拟数据库；写明重访触发条件。
2. 依赖图改职责表：删 `wb_render→wb_save`；`wb_sim` 不依赖 `wb_save`；`wb_render` 子 crate 拆分标待验证。
3. tick：10 Hz 固定步、倍速=每帧多 tick；9 步对齐 12 的**8 阶段**＋发布为 I/O；**分频注册表**（周期/错峰/阶段）替代散落取模；**时间轮**（1024 桶+溢出表）承载冷却/超时/自动存档；重系统走**同线程跨 tick 预算状态机**（C-06）；迭代中禁增删，走 `DeferredOps`。
4. 确定性（C-02）：**A 基线**（同构建×同平台×同线程×同 data_hash 逐字节一致）＋**B 选项**（M13 全定点/查表）；写死浮点白名单、`SystemId` 总表、salt 计数器。
5. LOD 四档（完整个体/简化代理/统计群体/rtsim 表），**只看模拟状态不看镜头**（否 rim-rs 相机 LOD）；身份跨档保持；C-19「抽象乡民」仅压力模式且可确定性展开。
6. 实体：`PermId(u64)` 对外 + `Handle{idx,gen}` 对内；删除统一 `kill_entity`（一具尸体一次）；不搬移槽位＋阶段 8 压实（或末槽填洞二选一，外部引用只认永久 ID）。
7. AI：**LifeEvent（宏观，补冷却/互斥/索引）→ 效用选意图（Q12）→ 可中断 Job+小 FSM/步骤驱动器**；神话生物状态表 RON 化；HTN 仅可选；**GOAP 不用**；工作分配=优先级公式＋先匹配后移除＋预留 TTL＋低频有界匈牙利匹配（每类≤20）。
8. 300+ 物种/万级规则：模板继承＋标签＋片段组合，关系规则按 tag 加载期展开，校验门含未读字段审计与三组测试自动骨架。
9. 寻路：保留 8×8 CSR＋覆盖层、A*（384/2048，`Found/No/Unknown`）、流场发布式只读 `Arc`、32×32 分区＋走廊；增补 `poll(budget)` 分帧、raycast 快路径、路径请求调度（1 ms/tick 预算、每实体在途≤1、退避 5–60、黑名单 180）、降级梯；**JPS 不采用**（零实现证据且与变权地形不兼容）；影响图只做 AI 打分。
10. 性能/测试：预算表加内容档 C0/C1/C2 与 `ai_evals_per_tick`/路径指标；增 L0 属性测试、L0' 快照、L8 混沌、L9 内容校验门；确定性回归加双实例逐 tick、阶段 checksum、LOD 切换顺序、观察者一致性；demo V1–V6。

**SA 分布**：02=SA-01…09；05=SA-10…20；09=SA-21…30；13=SA-31…38；14=SA-39…46。**开放问题**：确定性升 B 时机、抽象乡民、热点定义、Bevy 版本、Table 删除策略、路径预算初值、分区重算策略、HTN、多 Z 层、内容档规模、关系展开是否入档、流场缓存上限、prototype-results 回填。

**文件**：`synthesis/blueprint/research-sim-ai-pathfinding-perf.md`；本摘要。
