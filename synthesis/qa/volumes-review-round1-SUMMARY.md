# 分册审校 Round 1 摘要（volumes-review-round1）

- 主报告：`synthesis/qa/volumes-review-round1.md`（约 8,640 汉字，VR-01…VR-25）。
- **结构/门槛**：01–07 全部齐全（导读、执行摘要≤800 汉字、主体、自研落地清单、决策建议、参考来源、开放冲突）；汉字数 16,532–39,455（04 另附录 4,626），均≥10,000；14 篇 Note 实跑 verify 双 ok；07 与 EXTRA_INDEX 18:58 更新已复核；**01/02/03/04 主文未登记 EXTRA_INDEX**（VR-20）。
- **评级**：01 B、02 B、03 B、04 A-、05 B、06 B+（段号裁决后可升 A-）、07 A-（契约同步后可升 A）。无 C 档。
- **P0（4 项）**：① 存档段号三套并存（R0 C-03/SAVE 0–22；DB §4.6 0–19 旧编号+20–28；06 §3.3/主题 12 混合 0–22 且自称权威）；② 阶段预算仍旧 PB §3.3 九行（0.30/1.00/0.80/路径≤0.50/0.60/0.40/0.20/0.40，2b 0.5–0.6 单列，总 4.5–4.6，GAP-P17 待裁），与 R0 C-04 重分配（env 0.80、perception 0.75、planning 1.00、move 0.40、cycle 0.35、event 0.15、publish 0.25，总 4.00，GAP-P17 已关闭）冲突，涉 01/02/03/04/05/07；③ 16 B 注册表多口径（R0 12 字段零填充 `biome` 首 vs 02 `owner` 首、`state[7:4]` 开放、ElemChunk `temp_idx`+present 0.25 B vs R0 `temp_cx10`+moved；05 仅 11 字段+1 B 填充）；④ 七册 0 处 `〔R0:…〕` 引用，R0 仍“冻结候选”、DB 称 R0 不存在，需合并为唯一 v1.0。
- **P1 摘要**：crate 表多版（01 10+5 含 wb_engine；05 14 但依赖列偏离；07 16 含 wb_replay/wb_testkit；R0 14）；wb_api 类型名/字段分歧（Command/Intent/Issuer、WorldView/FrameDelta、HookHost、GameCommand、PermId）；SystemId 十六进制 vs 1–30 且各册自造 `WorldGen/Elem/BATTLE/LIFE/Rule`；RNG salt 计数器 vs SaltTag；I-01/I-02 回填陈旧（01 仍 exploring/open、05 仍按 wb_script 在建、07 Q-20 称 I-02 探索中；06 正确）；群系语义 02/04“priority+break”vs D-07“后者覆盖”；01 L472 季=120 tick 错、04 缺月=40；人口“抽象乡民/统计群体”混用；05 L428 算术错、03 L884“1 万格”、07 L425 误标 GAP-P18；powdertoy 锚点 3132–3136 失准（实际 692–702/700）；PERF_BUDGET 缺失等过时表述。
- **P2**：时间轮 4096 vs 1024；阶段名/9 阶段残留；L1 线程措辞；主题覆盖缺口（15 战斗健康无专节，18/19/21/25 仅分散覆盖，Storm/WeatherKind 常量缺席）；摘要全字符口径超标（01/06/07）；字段 owner `wb_sim::field`、`wb_world→wb_path` 等。
- **锚点/数字**：抽检 20 条锚点，19 达标、1 失准；全量 553 个 repo 锚点 520 精确命中，其余多为缩写/省略路径；EV-P01…P16 数字基本准确，主要问题是旧预算与少量估算无戳。
- **需主进程裁决**：契约合并与生效、存档段号、阶段预算与 GAP-P17/P15/P18、16 B/元素层终稿、SystemId+WIND、官方 crate 表、群系语义、人口术语、I-01/I-02/I-03 状态、时间轮桶数/L1 措辞、摘要计数口径。
- **可打回分册作者（SendMessage）**：VR-13 数值、VR-14 锚点、VR-15 过时状态、VR-11 局部时间常量、VR-18 L1 措辞、VR-17 阶段名、VR-20 登记、VR-21 摘要、VR-22/23/24 局部一致性；VR-01/02/03/05/06/07/08/09/10/12 在裁决确认后按行号打回。
