# 摘要：pixelfx（patch-gg/pixelfx）

全文 `synthesis/blueprint/ext-research-pixelfx.md`（约1.5万中文字，66锚点）；实验 `prototype/pixelfx-demo/`；clone `repos/ext-pixelfx/`（v0.3.1，`5294518`，MIT，字体除外）。

**定位**：JS 代码驱动像素特效库（非字体/GUI）：244 特效/21 类，无图片、零依赖、无 GPU shader；color+light 双缓冲，纯函数 f(t) 与 120Hz 子步模拟两类；带 act 表演、Aseprite 精灵表导出、画廊与 Claude 技能。上游 Sprite Fusion 与 Hollow Crown（均 MIT）。

**实测**：clone 成功；Node 24.11.1 `check.mjs` 244 pass/0 fail/4 warn（3m58s，warn 为慢帧 4.4–5.3ms）；render/act/sheets/compare/list/--opts 成功；缺 ffmpeg/esbuild 故 gif/mp4/画廊未测。Rust 对拍 composite/Bayer 一致。320×180 全屏 draw 2–4ms/帧（V8），核爆 5.05ms 中位/15.6ms P95。

**核心发现**：① color+light 双缓冲与合成公式；硬边 4×4 Bayer、烟雾真 alpha、禁棋盘格烟；② 纯 f(t) vs 模拟、hash/mulberry32/tileNoise 确定性随机与循环，同构 RD-18 无状态粒子；③ act 纯数据编排（前摇、12fps 肢体、hit-stop 0.03–0.2s、震屏、目标弹簧）；hit-stop 仅表现层、不冻结 tick；④ check.mjs 9 条门禁可做 fx_check，但 warn 不阻断、未查 Date、4ms 与文档 2ms 矛盾；⑤ 244 表原始 RGBA 共 2.94GB（核爆 132MB、全屏天气 65–79MB、雨解码 52.7MB）：仅 ≤2MiB/≤32 帧/非全屏可烘焙，其余走 WGSL。

**集成**：不引依赖；MIT 兼容（保留 Patch/Hugo/Hollow Crown 声明，Patch Pixel 字体禁用；Shadertoy 多 NC-SA 仅参考）。侧视 2D/24×38 骨架不适配俯视 3/4、16px/格：只借配方，不搬 rig/onBody。

**建议**：PF-01…24 落 10/19/25 章；Q-PX-01…10 待裁。
