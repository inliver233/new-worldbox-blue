# Agent Note: 组件内逻辑与 Method Event 作为主要通信方式

Status: rejected — 与“组件纯数据 + 系统统一处理副作用”的 ECS 红线冲突，会重现同步遗漏与隐式耦合

## Problem

在组件化游戏架构中，让组件自带方法（E/C 风格）或让系统之间以“方法式事件（Method Event）”传递输入/输出，看起来可以让调用更直接：例如 `StackComponent` 自己提供 `Use`/`Split`，`HandsComponent.Pickup(ItemComponent)` 或 `RaiseLocalEvent(uid, new ChangeDamageEvent(10))` 就能完成工作，开发者不必为每个操作写系统公共方法（`src/en/robust-toolbox/ecs.md:120-131,377-389`；`src/en/general-development/codebase-info/conventions.md:461-480`）。

## Proposal

曾考虑（并在旧代码中实际存在）的路线是：组件持有修改自身状态的方法与属性 setter；跨系统请求通过带 input/output 字段的 Method Event（广播或定向）完成，调用方只需抛事件即可获得结果（`ecs.md:377-389`）。

## Alternatives considered

- **系统公共方法 + 事件作为通知/拦截（最终采纳）** — 最强理由：状态变更的副作用（dirty、appearance、事件通知）集中在一个系统方法中，调用方不易遗漏；事件只做通知/可取消的尝试，不承担返回值协议。项目因此禁止 Method Event，只允许“系统方法内部包装 Method Event”这一形式（`conventions.md:463-480`），并在 2021 年清理过滥用（`ecs.md:386`）。
- **保持组件方法但用框架自动 dirty（未采纳）** — 最强理由：可保留对象式 API 的直观性。否掉原因：SS14 没有字段级 ORM/拦截层，组件访问在本仓库中被要求公开且 setter 不得含逻辑，仅靠 `[Access]`/`[Friend]` 与评审约束；文档指出即便 `StackComponent` 字段全公开，正确交互仍必须走 `StackSystem.Use/Split`，因为需要 dirty、设置 appearance 与抛 `StackCountChanged`（`ecs.md:120-122`；`conventions.md:362-379`）。

## Risks

若重新引入：① 任意组件直接改字段会绕过 `Dirty`，在预测下出现客户端与服务端分歧；② Method Event 的 input/output 语义与多订阅者同时处理时难以保证顺序，`Handled`/`Cancelled` 等合约会被破坏；③ 事件无法被引擎静态检查，扩展点变得不可发现。只有当框架能提供自动变更通知（如源生成属性拦截）并证明不破坏预测/序列化时，才值得重提。
