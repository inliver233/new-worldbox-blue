# I-02 探索摘要：极小快速决策模型

> 全文：`exploration.md`（约 1.26 万汉字）；资料与基准：`web_refs/idea-02/`。

**一句话**：推理成本不是障碍（自测 MLP 单次 0.10–2.3 µs），真正障碍是可解释性、确定性、内容生产与维护成本。建议 P0 立接口（A）→ 首个实做只做"离线调参 + 固化为权重表/行为参数"（B）→ 可选 `wb_intuition`（手写 MLP 或 tract，默认关，仅少数具名个体，C）→ GPU 批量/Transformer/世界模型不进主线（D）。

**五条核心发现**
1. **"jev"=TypeSafe AI 的 Jev（2026-09-15）**：云端"System One"决策模型，只输出类型化决策+校准概率，70–500 ms（官方自述）；不能进 10 Hz 生物循环，但"受约束 schema+置信门控"可借鉴。开源已有 395M 编码器 Von（单次前向、自述 <15 ms）及数百个 17m–150m 小型"decision"模型。JEPA 是另一条线（I-JEPA/V-JEPA/LeJEPA；2026 年才有 MA-JEPA、Pokemon Red 等研究），属亿级世界模型，无可嵌入沙盒的"极小 JEPA"。
2. **案例（20 例）**：独立游戏"每生物小脑"只见于人工生命/演化沙盒（Creatures、Polyworld、Framsticks、The Bibites、ALIEN 12×16 int8/细胞）；模拟经营一律用效用/权重/考虑式抽签/FSM（KeeperRL 3–6 行为×权重；rim-rs ThinkTree；Thrive 5 维行为参数）。42 个参考项目未见运行时神经推理个体决策。
3. **引擎**：热路径手写零分配 MLP（自测 808–6,768 参数网络：AVX2+FMA 102–701 ns，标量 224–2,327 ns，tanh ×1.5–2.0，i16 误差 ~1e-4，batch64 无收益）；需 ONNX 首选 tract 0.23.11（纯 Rust、MSRV 1.91）；candle/burn 作离线训练；ort 仍 rc 且引 C++；tch 不进内核；**luminance 是图形框架，非推理库**。
4. **预算**：100 ms/tick；1 Hz 思考+错峰，2,000 具名+20,000 抽象约 400 次决策/tick，全 1 Hz 也仅 2,200 次→N2 AVX2 约 1.1 ms（1.1%）；风险在框架调用固定开销（5 µs/次则 11%）与特征工程（规则侧本身已是 µs–十 µs 级）。GPU 对 tiny MLP 不划算，且 A-02 已定 GPU 仅视觉。
5. **适用性**：值得——英雄/领袖/外交（少量、低频、规则兜底）、物种差异化（方案 B）；不值得——海量生物每 tick 推理、核心规则/物理/经济裁决、运行时在线学习（ALIEN 已证不可复现）。关键冲突：卖点"每个生物都有理由"vs 黑箱权重；折中是模型只给直觉打分，Intent 与理由仍由规则裁决链生成。

**待验证**：E1/E2 框架调用开销、E3 定点 vs 浮点、E4 确定性、E5 行为克隆、E6 CMA-ES 调参、E7 特征成本、E8 回退注入、E9 可解释性审计、E10 思考频率压测。**不做**：每 tick 全量推理、在线学习、模型定合法性与参数、GPU 推理进内核、Decision Transformer/JEPA 作内核、权重入存档、tch/ort(rc)/dfdx/luminal/microflow 进依赖。已向 INBOX 追加 1 条 finding。
