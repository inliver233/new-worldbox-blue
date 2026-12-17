# V0 可玩垂直切片 · 摘要
- V0 定义：wb_app 启动→主菜单→新世界→见像素世界→时间/昼夜→生物行为→5 神力→编年史→存读档续跑哈希一致→10 分钟稳定；同一 GameSession 驱动，wb_app/wb_headless 共用，禁 demo 拼接。
- 缺口：无会话宿主与真实 ViewSource/PowerHandler/SaveSectionProvider；wb_app 仅 DemoWorld 静态截图；存档只含地形；content 未合且布局错位；神力/UI/输入/字体/资产缺失。
- 架构：12 可替换端口 + wb_app 模块划分；任务 V0-00…18，关键路径 10 项，V0-01/09/13/14 可立即派发；M9 出口=V0-P01…P18+DA-06+截图/artqa+可玩审校+U39 巡检 P0/P1 关闭；M10=V1。
