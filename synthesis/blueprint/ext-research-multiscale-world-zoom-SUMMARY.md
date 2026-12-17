# 摘要：多尺度世界、连续缩放与“不可见点”计算（M-11/U27）

全文 `ext-research-multiscale-world-zoom.md`；来源 `web_refs/ext-multiscale/SOURCES.md`。

**结论**：M-11 不需新范式，而是“三轴+三层+一层摘要”。①三轴解耦：显示尺度（ZoomLadder，随镜头）、模拟尺度（SimMode/LOD，只看模拟状态）、持久化/生成尺度（驻留/落盘/可重建）。②“无损”＝语义无损+可重建无损：事实层永存；派生层可重算；未修改生成物/未物化 POI/人物由 seed+gen_version+edit_log 重建并抽样 GenHash 校验。③2D“几何 LOD”替代＝摘要金字塔+按块烘焙缓存+48B 实例脏块重传。

**案例**：NMS 18 quintillion 行星/GDC 2017 管线；DF 区域瓦片 17²–257²（1 区域=16×16 个 48² 块）+世界激活；Factorio 32² 区块/上限 200 万²/20 区块生成+3 区块预载/inactive；Minecraft 加载等级 22–44、模拟距离 4–12 区块、Distant Horizons 256+ 区块；RimWorld 覆盖度 5–100%；Stellaris pop group；WorldBox 576²+名牌 LOD；Qud 25×80 区域；3D 机制见正文§2。

**实测锚点**：Active 1–2k 组 6.6–13.2µs/tick；Background 200k 194µs/tick；catch_up 1000 组 0→400tick 1.08ms（折叠 0.23ms）；生成 1024²/2048² 8T 234/941ms；world_hash 23/94ms（4096²≈0.37s〔估算〕）；48B 实例 20k/50k P95 1.55/2.88ms；摘要 S0 只有热层 1/12。默认档不动；4096² 仅实测准入；8192²+/宇宙层列 P2。

**建议（MS-01…37）**：三轴/三层契约；ZoomLadder（Overview 带 ppc<1、锚点、Nearest 默认、近景吸附 16/32/48）；摘要金字塔+名牌 LOD+聚合守恒；三驻留分离+1 块预取；hash2/gen_version/DetailProvider/ChunkDelta；CatchUpBatcher 分帧+40tick 折叠；Region 256² 对账；4096² 准入+50k 精灵上限；宇宙层边界。开放问题 Q-MS-01…10。

**局限**：外推为〔估算〕，待 wb_headless bench 实测。
