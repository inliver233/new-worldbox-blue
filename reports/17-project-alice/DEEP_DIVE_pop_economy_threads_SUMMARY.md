# Project Alice 深挖摘要：数据容器、POP、经济与多线程

正文：DEEP_DIVE_pop_economy_threads.md（约1.2万字；锚点已核对，未运行代码，推断标[推断]）。

摘要：四层容器（dcon schema 61对象/79关系；object contiguous39/erasable19/compactable3；tagged_vector、已死的fixed_size_vector、ve缓冲、SPSC队列）。POP 每日7路并行计算→7路应用→串行apply，操作按day+0/1/6/7/8/9/10交错；demographics 双缓冲并行汇总后swap。经济 daily_update 约3000行47个profile点：消费→市场出清→满意度→就业→生产→收入→税→价格；730天预模拟在release仅2步。并行按市场/国/省/pop四类；隐患见正文§4.5。

10条核心发现
1. pop属compactable，id不稳定，跨tick须存（省,文化,宗教,职业）四元组（docs/accessing_data.md:99）。
2. POP两阶段见system_state.cpp:4969-5118，改关系/建删pop全串行。
3. 按日交错用execute_staggered_blocks（demographics.cpp:2116）。
4. demographics 按职业/文化/意识形态/议题/宗教分段平铺、全量存float；省/州/国有alt版并swappable。
5. 价格用exp_minus_one多项式（price.hpp:14）；信心每日+1/365回升（economy.cpp:5777-5782）。
6. 市场出清看expected/actual双概率（alice_sat_delay_factor=0.1）。
7. 就业正梯度受sat≥0.7门槛（economy_production.cpp:2040-2055）。
8. 最大隐患：parallel_for内投递SPSC队列（military.cpp:8055→notifications.cpp:13），队列满静默丢消息；ui_state累加按国分片实为单写者，非竞态。
9. scratch buffer只靠注释契约（economy.cpp:1839/1922；dcon_generated.txt:4796），另有20余处函数内static缓冲隐含串行。
10. sanity_check为空（economy.cpp:132）；NDEBUG下presim只跑2步而非730步，debug与release初值不同。
