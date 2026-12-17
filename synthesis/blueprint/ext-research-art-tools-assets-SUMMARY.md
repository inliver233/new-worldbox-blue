# 扩展调研摘要：像素美术工具链、素材许可、动画规范与批量管线（ext-art）

> 主报告：`synthesis/blueprint/ext-research-art-tools-assets.md`（约 2.15 万中文字）；来源台账：`web_refs/ext-art/SOURCES.md`（79 条 `[Sxx]`，含 URL/日期/许可原文要点）；原文与文本在 `raw/`、`txt/`。2026-12-17。与 `art-baseline-research.md` 分工：该文管 WorldBox 实测与 ART-xx，本文管外部工具/许可/动画外部证据/量产管线/清单组织，给 AT-01…AT-32。

## 核心结论

1. **工具**：主路线 Aseprite（$19.99/人；EULA 禁再分发二进制，作品归作者；v1.3.18.7）+ 自研 pack_atlas/检查器；零预算用 Pixelorama（MIT）或 LibreSprite（GPL-2.0）。CLI 已覆盖 10 号 §7.8，只需写全命令与约定（AT-01/10/11）。
2. **元数据**：json-hash 字段 frame/rotated/trimmed/spriteSourceSize/sourceSize/duration；anchor 取 slice pivot（--list-slices）；禁“--trim+统一 anchor”；禁旋转；events 自建并入 RON。
3. **许可**：白名单=CC0/OGA-BY/CC-BY 4.0；CC-BY-SA、GPL 默认禁；CC-BY-NC 禁。itch 免费包≠可商用（Tiny Swords 可商用不可再分发；Sprout Lands、Mystic Woods 免费版仅非商用；LimeZu 付费可商用须署名；Kenney/0x72/Pixel Adventure 为 CC0）。Lospec 无统一许可字段，只选正文 CC0 的，默认自建主盘。严禁 WorldBox/星之海/星露谷等商业素材（AT-03/04/06/29）。
4. **动画**：默认 10 fps（100 ms；12 fps 只能写 83/84 ms 会漂移）；idle 4–6、walk 8–12；Slynyrd 8/6/4 帧步态与 contact/down/pass/swing；俯视 walk 4/run 8；3 向+镜像；攻击 5 帧（hit 对齐裁决）、death 3 帧、补 hurt/swim/fly（AT-08/09）。
5. **高精度观感**：低分辨率+整数放大、hue-shift 色带（9 阶 +20°）、5 级明度、左上光、克制抖动、禁全屏模糊；图标加 WCAG 对比（图形 3:1、文字 4.5:1）与色盲/24px 测试；地形过渡用 16 角块（26 生境=416 帧）。含 M-01…M-28 验收表与三道闸（AT-07/14/17）。
6. **量产**：借 LPC 生成器模型（10 类部件、zPos/priority、逐图 credits、1 源 N 色）；`make art` 流水线；T0–T3 分级：300 种≈4,060 帧≈1.5–2.5 页 2048²，约 1,470–2,610 人时（估算）；AI 仅作草稿、须修订登记并按平台披露（AT-21/27/28）。

## 未决与局限

AT 32 条（§8）；Q-AT-01…10：CC-BY-SA/GPL 是否全禁、AI 占比与披露、2× 高精度档、high 档 64/128 MiB、packer 自研或购买、图标源像素化、Tiled/LDtk 定位、调色板自建、8 向、AI 采购定位。局限：Wikipedia 429、搜索被质询；“12 原则/HD-2D”正文与 Sea of Stars 官方分辨率未取到（640×360 仅社区 `[待验证]`）。
