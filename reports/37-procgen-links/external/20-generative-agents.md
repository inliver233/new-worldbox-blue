# 项目条目卡 20：Generative Agents（`README.md:35`）

- 对应仓库条目：`README.md:35`（Procedural History → Social Simulation 下第 3 条：`https://github.com/joonspk-research/generative_agents`）
- 抓取状态：成功。curl HTTP 200，293681 字节；正文抽取 11153 字符，见 `external/_extracted/35.md`，原始 HTML `external/_raw/35.body`
- 性质：论文《Generative Agents: Interactive Simulacra of Human Behavior》（UIST 2023，Park 等）的官方代码库；LLM 驱动的 25 个智能体“Smallville”沙盒
- 对应自研支柱：实体与 AI（LLM 智能体）、存档/回放

## 要点（按原文）
1. **组成**：核心模拟模块（generative agents）+ 游戏环境；智能体是“模拟可信人类行为的计算智能体”（`external/_extracted/35.md:6`）。
2. **双服务器架构**：Django 环境服务器（`environment/frontend_server`）+ 智能体模拟服务器（`reverie/backend_server` 的 `reverie.py`）；需要 OpenAI API key（`external/_extracted/35.md:11-60`）。
3. **时间粒度**：一个 game step 代表 **10 秒**（`external/_extracted/35.md:85`）；命令 `run <step-count>` 推进若干步；`fin` 保存退出、`exit` 不保存退出。
4. **存档与分叉**：保存的模拟下次可作为 “forked simulation” 继续（从保存点重启）；历史初始化文件（CSV）可加载到智能体 memory stream（`external/_extracted/35.md:63-89,115-135`）。
5. **回放**：`/replay/<simulation-name>/<starting-time-step>` 用于调试（角色精灵相同，未优化体积）；`/demo/<name>/<step>/<speed>` 演示（speed 1–5）（`external/_extracted/35.md:91-101`）。
6. **存储位置**：存档在 `environment/frontend_server/storage`，压缩演示在 `compressed_storage`；`compress_sim_storage.py` 压缩（`external/_extracted/35.md:99-109`）。
7. **成本与可靠性警示**：OpenAI API 达到每小时限流时可能挂起，需要重启模拟；建议频繁保存；2023 年初在智能体多时运行“somewhat costly”（`external/_extracted/35.md:103-105`）。

## 可迁移结论
- 对自研 WorldBox-like：若引入 LLM 智能体，应限制在高价值 NPC 上，并采用“步进式模拟 + 分叉存档 + 回放”的调试范式（与游戏常规 save/load 相同，但每步含 LLM 调用，成本高）。
- “每 game step=10 秒、智能体记忆流可初始化”说明 LLM 智能体的状态核心是记忆/历史文本，而不是坐标。
- 环境服务器与模拟服务器分离，是“渲染/交互”与“模拟”解耦的现成样板。

## 原文摘录
> “One game step represents 10 seconds in the game.”（`external/_extracted/35.md:85`）
> “you may need to restart your simulation... recommend saving your simulation often”（`external/_extracted/35.md:105`）

## 局限
仅抓取 README，未读代码；本卡不涉及论文中的记忆检索/反思机制（README 未展开），避免推断。
