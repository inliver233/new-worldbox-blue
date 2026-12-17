# 子进程 → 主进程 信息同步收件箱（INBOX，追加式）

> 规则：任何子进程发现“会影响其他子进程/蓝图方向”的信息（与共享上下文冲突的证据、跨领域发现、需要主进程裁决的问题、对他人结论的纠错），在文件末尾**追加**一条记录，不要重写/删除他人条目。格式：
>
> ```
> ## [YYYY-MM-DDTHH:MM] from=<agentId 或 task 名> type=<correction|finding|question|conflict|decision-request>
> - 摘要：一句话
> - 证据：`project_id:路径:行号` 或 URL+日期
> - 影响范围：<蓝图章节 / 专题 / 其他子进程>
> - 建议：<需要主进程做什么>
> ```
>
> 主进程定期读取、裁决，并把结论合入 `SHARED_CONTEXT.md` 与 `synthesis/blueprint/iteration-log.md`。

## 2026-12-17T10:00 from=master type=decision

- 摘要：Rust 1.100.1 已装于 `E:\rust\cargo\bin`（C 盘满）；子进程用 `export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'`。
- 影响范围：所有涉及原型/编译的子进程。
