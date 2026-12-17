# triage-closure-verification 摘要

按 `r1-open-items-triage.md` T-01…T-40 + M-09 + R0 v0.3.1 逐条对章/册核验（只读，20:45 快照）。
- 统计：APPLIED 17、PARTIAL 18、NOT-APPLIED 5（T-03、T-05、T-11、T-12、T-15）、NA 0。
- 根因：M-09（19:57）/R0 v0.3.1（20:02）之后仅 00/10/11/13/14/18–27/vol04–05 被改；01–09/12/15–17 最后修改 19:37–19:57，M-09 项多未落。
- R0 v0.3.1 自身 8 项已落（§6.2、SYS-0018、MEM-05、SAVE-16/18、RENDER-04、SYS-008B、D-03）。
- 最严重残留：① 13:89 仍 BlockPresence 96 B/chunk；13:566/951 过绘仅 2.5×（T-02/T-04）；② 04/12 仍 16E/18B（T-03）、03/12 18D 仍“待 v0.3”（T-12）；③ 06/02 GroupAgent 仍“待裁决”（T-05）；04/03 lapse 仍 worldgen.ron（T-11）；03 Q-03-14 待裁、11 无 BlockMapSpec（T-15）。
- 主进程消歧：T-19 nuclear「照常交付」vs 11/21「默认 enabled=false」。
- 未核：12:143/149/716、05–08 预算逐行、vol01–04/06–07 已记 §3.4。
详见 `synthesis/qa/triage-closure-verification.md`。
