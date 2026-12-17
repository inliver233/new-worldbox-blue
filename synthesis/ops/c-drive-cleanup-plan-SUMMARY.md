# C 盘空间审计摘要

现状：C 盘 200 GiB 已用 193.5 GiB，仅剩 1.4 GiB（满）；E 盘可用约 195 GB。全程只读。

占用：用户目录约 106 GB（AppData 74.9：腾讯 12.4、Microsoft 7.0、百度 6.2、npm 3.9、Reqable 3.2、DingTalk 2.8），Windows 40、Program Files 37、Program Files (x86) 8.9、ProgramData 6.9，Recovery/Python/Xbox 等约 8。页面文件在 D 盘、休眠未启用；回收站约 0，更新缓存 48 MB。

Top 5 候选：①百度网盘 .accelerate 6.08 GB；②Tencent\OD\Temp 3.28 GB（2023 后未改）；③QQ 旧缓存 3.13 GB；④20 个 updater 安装包约 4.5 GB；⑤开发缓存约 5 GB（npm、pip、.cache、go 等）。

释放：低风险自动约 10 GB；关应用后另约 18.5 GB；清理合计约 28.5 GB；迁移需确认另约 25–35 GB（Downloads、Screenshots、.codex.bak 等）。总潜在 55–65 GB。

工程：transcript 在 .claude\projects\E---worldbox---------\0044d7c0-…（约 585 MB，subagents 562 MB 且增长），是再写满的主因，会后归档 E 盘；勿动 .claude 配置/技能/凭据。TEMP 已在 E 盘。

建议：仅批准报告 §6.A 自动执行（先 dry-run、移 E 不直删）；其余需关应用或用户确认。详见 c-drive-cleanup-plan.md。
