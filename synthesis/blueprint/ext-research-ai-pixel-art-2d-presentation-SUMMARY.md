# 摘要：AI 像素美术 / 像素动画 / 2D 表现力调研（2026-12-17）

全文 `synthesis/blueprint/ext-research-ai-pixel-art-2d-presentation.md`（约 1.3 万字；来源 A01–A89 见 `web_refs/ext-aiart/SOURCES.md`）。

**结论**：AI 像素生成只在“专用像素模型+后处理+人工精修”下可用；2D 表现应保持 16 px/格 管线，叠加 HD-2D 原则、2.5D 法线与动态天气，而非改 3D。AI=草稿/变体/图标/非 T0 生物基础帧加速器；T0 英雄、神话巨兽、人物基础帧、命中帧与标志建筑不得由 AI 定稿（AT-28：T0 轮廓 0%、AI 像素 ≤30%）。与 25 章种子文档对齐；增量在外部证据、动画评估、2D 成本表与 artgen/artqa 规格。

**关键事实**
- RD Flow 64（271M、像素空间 flow matching）自测真网格/真透明 100%、约 40 色；FLUX.1 dev、Qwen-Image 2.1、Nano Banana 2、GPT Image 2 真网格 0%、1,550–1,700 色。清洗靠网格检测+两阶段重建（MIT Pixel Art Fixer：精确还原 77%、对齐 94%）。
- Burrow：17 h、791 请求、1,804 候选→529 批准（约 29%）；先锁 17 张参考与 luma 表；QA 硬门含部分透明、未去背、接缝比 >1.5、帧间调色板漂移；2 px 环 inpaint 做地形族；按像素路由模型。
- 价格：RD $0.05–0.18/图（订阅 $10–60/月）；PixelLab 月订阅，Aseprite 扩展需 ≥1.3.7；均称输出可商用。美版权局 2025-01：纯 AI 生成不受版权，人类修改可受保护；Steam 须申报；中国《标识办法》2025-09-01 施行。
- 动画：PixelLab/RD 可出小怪 idle/walk 草稿，命中帧人工。视频扩散（Wan2.2、ToonCrafter 等）与 2024–2026 论文可插值/外推但会漂移；替代路线：Dead Cells 式 3D 预渲染转像素（30 fps、约 50 px）。
- 2D：Sea of Stars 用 6 个月做 100% 动态光照；Sandfox 教训：32×32 法线只“雕刻大形”；Godot 2D 方向光阴影恒无限长；Terraria 雨三档、风 20/16 滞回、雷暴 wind≥20 且 rain≥50%、闪电蓄电 4 s；Noita 每像素物理；Animal Well 流体层+背景法线；2D GI 仅后置。

**选型**：必做=像素完美/顶点色/单 pass 光照/无状态粒子/调色板 lint；增做=自动法线+大形优先、天气状态机（湿面/云影/闪电/风摆）、雪盖与 pft_mix 季节、LUT 换色；后置=2D GI、SSR、3D 预渲染、GPU 流体、程序化；不做=全 3D HD-2D、Spine/Live2D、CRT/色差默认开。

**AP 24 条**：AP-01/02 法线；AP-03/04/10 天气与水面；AP-05 季节三层；AP-06 AI 动画入口；AP-07 artqa 16 项；AP-13–18 AI 登记/分级/工具/调色板/提示词；AP-20 截图回归；AP-23 发行合规。开放问题 Q-AP-01…10。
