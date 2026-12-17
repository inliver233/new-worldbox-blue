# R2 A 组（契约/接口一致性）摘要

- **范围/基线**：28 章（00–27）+ 7 分册 vs `CONTRACTS-R0.md` v0.3.1；只读；audit 复跑 exit=0（**0E/246W**，基线 3 errors 已修：18:317、21:902×2）。详版 `synthesis/qa/r2-group-a-contracts.md`。
- **计数**：A2-01…A2-30 → **P0=3 / P1=19 / P2=8**。
- **P0**：① A2-01：20/22/25 共 9 处引 `〔R0:C-03/TYPE-59〕` 不存在（R0 TYPE 止于 35；`ArtDef` 仅 02 登记簿行 59）；② A2-02：12:338/340/348/492/720 与 04:1317/1341 仍写 `Ledger` 等入"16E/18B、待 v0.3"，违背 R0 T-03/T-12（16B `ecology_state`、18D `resources`/`gen_meta`；同 B-01）；③ A2-03：13:89/473 仍写 96 B/chunk（应 768 B/chunk，R0 MEM-05）。
- **DIF 关闭**：已修 4（DIF-03 基本、DIF-09 主体、DIF-10 字段、DIF-14）；部分 6（01/06/12/15/16/17）；仍偏离 4（DIF-02 12 仍 L1/L2/L3、DIF-04 M10–M14 221 处、DIF-05 12:617 仍 50 tick `world_hash` 且 12 无 `HashCadence` 结构、DIF-07 02:228 `Item` 缺 5 字段）；待裁 4（08/11/13/18）。
- **其他 P1**：10 章 0 处 `〔R0:…〕` 括号引用；`PathReq` vs `PathRequest`；`ChunkMode` vs `SimMode`；`Chunk` 156→168 B 且无断言；`lapse_c_per_m` 5 处写 `worldgen.ron`（R0 T-11 为 `climate.ron`）；3 处 R0 错前缀；vol06 save 表滞后；DIF-16 M25/MUST/T-MILE（14 缺 09）。
- **编号族**：`SystemId` 74 行 0 未知/0 错配/全被引用；`FD-01…73` 齐；段 0–22 唯一；T01–T280 未重排；D-xx 341 条无重。
- **待裁决**：报告 §6 **D-A1…D-A12**（R0 v0.4 打包：`TYPE-36 ArtDef`/`TYPE-37 OverlayOp+PatchOp`、SAVE-21 侧车、`PATH_EXPANSIONS_PER_TICK`、156→168 B、GATE-03/SYS-0086 措辞、`stream_ctr`；另裁 `Receipt` 改名、lapse 文件、嵌套文件名、EV-P36+ 授权）。
