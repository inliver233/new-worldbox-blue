# 扩展调研摘要：开源游戏 Mod 生态

> 主报告 `ext-research-oss-game-mods.md`（约 2.06 万中文字）；台账 `web_refs/ext-mods/SOURCES.md`；原始抓取 `web_refs/ext-mods/raw/`；浅克隆 `repos/ext-mods/` 4 个 WorldBox Mod。

## 核心结论

成熟 Mod 生态的骨架是六件契约：内容声明、补丁语义、加载顺序、校验报错、版本协商、存档归属；脚本/代码补丁只是闭源宿主缺扩展点时的替代品。

- WorldBox/NML：宿主设施最全（事务启用、资源覆盖、本地化、热重载），但内容即 C# 代码、依赖无版本范围、不可卸载。可迁移：ChineseName 命名包（format/requires/priority/补丁/迁移/按世界启用/失败原因）；PoliticalWorld SDK（能力协商、PW1xx 校验码、事件总线隔离与深度上限、WorldQuery 上限、Data/Tags/Migrations、KNOWN_RISKS）；Cultivation-Way 的 SmoothLoader 步骤插入与旁路存档（迁移仍是 NotImplementedException，反例）。
- CDDA：copy-from+abstract+延迟队列；extend/delete/relative（仅容器、仅已有 copy-from）；mod_interactions/<mod_id>/ 条件跨 Mod 补丁；EOC DSL；update_mapgen；monstergroup 整份重定义；缺失 Mod 弹窗。
- DFHack/raws：info.txt + objects/graphics + scripts_modactive/installed；SELECT 优于 CUT；eventful/saveSiteData/onStateChange/custom raw token；模组按世界启用且不可关闭。
- RimWorld：About.xml + 版本目录 + LoadFolders.xml + 12+ 种 PatchOperation（Def 载入后、继承展开前按 Mod 顺序）；Harmony、HugsLib（生命周期事件、UWO、错峰 tick、日志附补丁清单）、VEF。
- 其他：KeeperRL 同名配置叠加+inherit/append+硬 tag 匹配+失败回退 vanilla；Mindustry content/<type>/+scripts+patches+严格引用报错；Starsector mod_info.json+data/ 镜像；SoS V71/+_Info.txt+__OVERWRITE/单键覆盖（社区文档）；Stellaris/CK3 descriptor.mod+事件脚本+ck3-tiger 校验。

## 交付

- §8：模板目录、mod.ron、各类内容 schema 草案、stage 0–7 管线（逐字段来源追踪、when.mod_loaded）。
- §9：26 条避坑与设计要点。
- §10：22 条蓝图建议（13 章 GM-01…03；20 章 GM-04…10；23 章 GM-11…18；25 章 GM-19…22）与 Q-GM-01…08。

## 局限

全部静态阅读未运行；Paradox wiki 被拦截；SoS 细节来自社区指南；Starsector 合并语义未验证。
