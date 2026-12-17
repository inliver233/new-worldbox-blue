# 25-美术素材规格与像素动画管线 · 摘要

主文件 `synthesis/blueprint/ART_CONTENT_PIPELINE_PLAN.md`（1.43 万中文字），供 R1-25 与 R4 使用；新增 ART-T01…T26、D-ART-01…12、Q-ART-01…10。

**五条核心结论**
1. 显示：16 px/格不默认 2×；世界虚拟画布 640×360 为主（×2=1280×720），480×270 低档回退；UI 独立相机。人物 16×24，锚点由 slice pivot 导出，固定画布不 trim、禁旋转；64 色盘（P60 改 `#ff3b30`）；描边 1 px `#2a1a12`、左上光；字体 Fusion Pixel（OFL，12/24 px）+ Noto 子集。
2. 动画：默认 10 fps/100 ms，逐帧 40–300 ms，累计毫秒取帧；idle 4–6、walk 6–8（距离驱动）、attack 5 帧 hit 在帧 2 对齐裁决 tick、hurt 2、dead 3，补 swim/fly/神话状态；3 向+水平镜像；事实动作由模拟事件驱动，循环由 DisplayClock 驱动。
3. 生物：五轴复用（9 模板×5 阶 ramp×部件×缩放×阶段）+ T0–T3 分级（40/80/180/余量，≈4,060 帧、1.5–2.5 页 2048²）；区分渲染 LOD 与模拟 LOD 0–3；148 候选按 A–K 11 类附 18 条示例；Mythic 主体 ≤64×48 分段，8 神祇另规格。
4. 地形/特效：dual-grid 416 + blob 141 + 高频 24 = 581 帧取代 1,300 帧；植被≈328、建筑≈213；13 种天气与火/烟/熔岩/闪电/陨石/火山/海啸/龙卷风/地震特效全部无状态；24 元素映射 ramp+fx_id；粒子上限 128/512/2048。
5. 管线/验收：assets/art 四层分离；Aseprite CLI（`ASEPRITE_BIN`）+ 自研 pack_atlas/check_art；纹理预算 low≤16 / medium≤64 / high≤128 MiB；make art-check → make art → art_report.html；许可白名单 CC0/OGA-BY/CC-BY 4.0，禁 CC-BY-SA/GPL/NC；AI 仅草稿、登记、≤30%、T0 轮廓 0%；图标注册表派生≈250–320 个、像素直出、WCAG 与 24/16 px 色盲检查；M0–M6 合计≈8,400–10,800 帧、≈2,300–3,860 h。

待裁决：Q-ART-01 虚拟画布与 B8 补测；Q-ART-02 medium 64/80 MiB；Q-ART-03 首版神话范围（见 §9.2、INBOX）。
