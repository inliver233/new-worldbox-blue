# CONTENT_ONBOARDING_TUTORIAL-SUMMARY

- **交付**：`synthesis/blueprint/CONTENT_ONBOARDING_TUTORIAL.md`（v1.0，2026-12-18，约 6.3 万字符 / 1.74 万汉字 / 885 行）、`synthesis/blueprint/data/onboarding.sample.ron`（883 行）、本摘要；`INBOX.md` 追加 1 条 deliverable。
- **内容**：首小时体验 FHE（目标玩家、情绪曲线、B0–B9 节拍、3 次点击内看到活着、与 V0/V1 对应、14 条失败/挫败避免清单）；新手预设（1024² / 种子 3271 / 火种 S0 / 初火界 / 预热 150 周期，可选 512² seed 7）；12 步非模态教学 `ONB-01…ONB-12`（全可跳过、可重开、不教 Mod/LLM/联机/脚本）；帮助页 8 节 50 条文案（`help.*`）；51 条神力工具提示（41 必装 A6+B10+C13+D12 + E 组 10；`nuclear` 另列）；12 个 `RefuseReason` 文案；29 个键位动作（沿用 11 §7.3，新增 `P/I/T/F2`，倍率按 11 章 1/2/5/10/25/50/100× 不另造 4×）；20 条 toast（6 类）+ 12 条 `NarrativeLog` 模板（fallback，LLM 非必需）；可访问性与本地化（文本长度上限、key 规范、伪本地化 +30%、中文截断规则、WCAG 4.5:1/3:1、CVD）；22 条验收测试 `ONB-T01…ONB-T22` 全部 `[未运行]`；M9/V0/V1/R4/I6 映射与实现落点。
- **RON 校验**：括号/引号/注释配平脚本检查通过（0 错）；`TutorialStep` 12、`PowerTooltip` 52（51 + `nuclear` 1）、`KeyAction` 29、`HelpSection` 8、`HelpEntry` 50、`ToastTemplate` 20、`NarrativeTemplate` 12；顶层 `OnboardingPack` 14 字段；`{arg}` 占位与 `args` 一一对应。
- **待裁决（已写入 INBOX）**：`cancel_hazard` 图标（建议新增 `icon_power_cancel_hazard`，11 §5.4.2 未列）；`P/I/T/F2` 是否补入 11 §7.3；倍率口径按 11 章（无 4×）；部分 `Fact::*` 为占位名待 12/21/22 定稿同步。
- **未做/局限**：未改任何蓝图正文；未访问 `repos/`；英文正文仅 key + 示例句（R4 全量）；所有测试 `[未运行]`。
