# 画面目视审校 V0 — 摘要（visual-review-v0-2026-12-21）

- **对象**：运行时画面（app-stack 真实资产 10 张 + cjk-shot/zh 中文 + v0_daynight 夜景/雨 + onboarding 提示卡 + app-menu release Bevy 菜单 + shots-baseline-v0 旧基线对照）；只读 PNG。
- **结论**：有条件通过｜**总评 6.3/10**｜V0-13 未通过。真实资产已绑定、中文 HUD 渲染质量好、全景河网与近景陆地精灵「像样」；距一流像素游戏尚远。
- **分项**：主菜单 7.0（zh 7.0 / Bevy 6.8）｜新世界页 6.5｜加载页 6.3｜近景 z1 6.0｜中景 6.0｜近景 2.0× 6.8｜全景 6.8｜**0.25× 远景 4.5（最差）**｜中文 HUD 5.5｜夜景 5.5｜雨景 5.0｜引导卡 6.0｜神力面板 5.5｜暂停 6.3｜旧基线 4.8。
- **Top 8 观感问题**：① 水体=浅蓝/白噪点棋盘格（最大杀手）；② 0.25× 远景 LOD 灰蓝空屏；③ 人物单一无朝向无动作；④ 夜景仅统一乘色（HUD 钟与光照相位不一致、无暖光源、小地图不随色偏）；⑤ 雨几乎不可见；⑥ 生境硬切无角块过渡；⑦ 原型残留（`V0.1 FIRST SCREEN`、三处 `PENDING`、`STEP 9/17`、toast 常驻重叠）；⑧ 主菜单 3 秒钩子弱。
- **三问**：首屏钩子不够；最像原型处=水体噪点/远景空屏/调试残字/人物同款/硬切；中文显示清晰完整无缺字（小字号略密）。
- **后续任务**：art-water-r2(P0) / art-lod-fix(P0) / art-entity-variety / polish-no-proto-tokens / art-night-rain-r2 / menu-hook。
- **与 artqa 关系**：artqa 6.6 评资产包本体（PASS）；本审校 6.3 评运行时观感——问题在 wb_app 光栅化/运行时消费层。
- **证据**：逐图草稿 `tmp/recovery/VISUAL-review-DRAFT.md`；详版 `synthesis/qa/visual-review-v0-2026-12-21.md`。
