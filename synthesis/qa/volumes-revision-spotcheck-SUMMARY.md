# 分册 R0 v0.2 修订复检 SUMMARY

- 范围：01/03/04/05/06/07 六册（02 跳过）；对照 R0 v0.2 与 Round 1 的 VR 清单，只读复检，未改分册。
- 结论：**5/6 册 PASS**（03、04、05、06、07）；**01 册 PARTIAL**（1 处 P1 + 3 处 P2）。
- 最严重残留：`01-overview-reference-architecture.md:506` 仍写旧 PB §3.3 九行预算（2a 0.30、2b 0.50–0.60 待 R1 裁决、总 4.5–4.6 ms；感知 1.00/规划 0.80/提交 0.60/周期 0.40/事件 0.20/发布 0.40），未标 deprecated，且与本册 §3.3 L354“不再复述旧分配”自相矛盾；须改为 R0 C-04 常规/峰值两列（0.02/0.05…；合计 2.32/4.00 ms）。
- 其余 P2：01 L505 `PathQueue 1 ms/tick 预算` 应标峰值上限/硬守卫；01 L656 仍称 I-01/02/03 未过裁决；01 L36 `state[1:0]` 火/冰缺 `state[3:2]` 冰；04 L637 残留“抽象乡民”；05 L120 `SYS-ALIAS` 应为 `C-02/ALIAS`。
- 已清干净：旧预算 0.30+0.70、4.5–4.6（除 01 L506）、时间轮 1024 桶（全部 4096）、9 阶段、自造 SystemId、wb_engine/wb_replay/wb_testkit、wb_script active、20–28 段/mods=段 12、11 字段/rsv/flags 火冰位/ElemChunk 8 B；`〔R0:…〕` 引用 01=88、03=160、04=102（附录 14）、05=111、06=136、07=104，行号 0 未知；EXTRA_INDEX 已登记 01–04 主文；notes tree/format verify 均 ok；锚点抽检 15+ 条全部准确（07 的 250 条 repo 锚点精确命中 250/250）。
- 建议：03/04/05/06/07 直接进入卷审 Round 2；01 打回作者修 L506（必改）+L505/L656/L36，修后放行。已追加 1 条 INBOX（from=volumes-spotcheck）。
- 报告：`synthesis/qa/volumes-revision-spotcheck.md`。
