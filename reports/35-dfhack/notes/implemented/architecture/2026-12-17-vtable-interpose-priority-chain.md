# Agent Note: 以 vtable 方法拦截（VTableInterpose）按优先级链注入，并自动传播到子类

Status: implemented

## Problem

DFHack 需要在不修改 DF 可执行文件的前提下拦截 DF 对象上的虚方法调用：例如在 16 个 `viewscreen_*` 的 `logic/feed/render` 前后插入覆盖层控件、在 `building` 子类上替换动力/占用/绘制行为、或在某些任务与计算中注入自定义逻辑。多个插件可能同时想钩住同一虚方法，且插件需要可卸载；直接写死单个替换会互相覆盖或卸载后留下悬垂指针。

## Decision

`VMethodInterposeLinkBase` 与模板 `VMethodInterposeLink<Base, Ptr>` 用“链式替换”实现可叠加的虚表拦截（`library/include/VTableInterpose.h:40-216`，实现 `library/VTableInterpose.cpp:418-600`）。插件按如下方式声明（`VTableInterpose.h:40-52` 注释给出完整用法）：

```cpp
struct my_hack : df::someclass {
    typedef df::someclass interpose_base;
    DEFINE_VMETHOD_INTERPOSE(int, foo, (int arg)) {
        int orig_retval = INTERPOSE_NEXT(foo)(arg);
        ...
    }
};
IMPLEMENT_VMETHOD_INTERPOSE(my_hack, foo);
INTERPOSE_HOOK(my_hack, foo).apply();
```

每个链接对象记录宿主类身份、虚方法索引、替换函数地址、链指针字段地址、优先级；`apply()` 读取当前虚表项并写入新指针，同时把原方法（或前一个更高优先级 hook）保存到 `chain` 供 `INTERPOSE_NEXT` 调用（`VTableInterpose.cpp:418-470`）。同一宿主上按优先级从高到低链接；通过 `find_child_hosts` 把 hook 传播到继承该虚表项的子类，并以 `child_hosts/child_next` 维护分支链（`VTableInterpose.cpp:343-390`、`470-540`）；`remove()`/`~VMethodInterposeLinkBase` 负责恢复原指针并清理子类链（`541-600`）。实际写入经 `virtual_identity::set_vmethod_ptr` 与 `MemoryPatcher`（`VTableInterpose.cpp:219-225`）。`plugins/overlay.cpp:77-190` 是代表性用法：对每个目标 viewscreen 类型各生成一个 `viewscreen_overlay<T>`，以优先级 100 同时拦截 `logic/feed/render`，启用/关闭时逐个 `apply/remove`。

## Alternatives considered

- **直接二进制补丁（`binpatch` / 手动改指令）** — 最强论据是能改非虚函数与任意指令，覆盖面最广；但强依赖具体二进制版本与平台，需反汇编技能，且破坏可维护性。项目文档 `docs/dev/Binpatches.rst:12-16` 明确建议优先使用脚本或插件而非原始补丁，并说明 0.34.11 后无现成补丁。
- **仅提供事件/回调层，不拦截虚方法** — 无版本脆弱性与崩溃风险；但无法插入 viewscreen 的渲染与输入路径，也无法改变建筑/物品等对象自身虚方法行为，覆盖不到 UI 与底层逻辑钩子。
- **对每个目标方法在调用点做二进制 hook（如 trampoline）** — 可拦截非虚函数；但 DF 代码的调用点与内联情况随版本变化，维护成本高于虚表替换，且与 PGO/LTO 等代码生成改动冲突（`docs/dev/performance-plan.rst:52-57`）。

## Consequences

- **收益**：多个插件可同时挂钩同一虚方法并按优先级排序；卸载插件时自动摘链，不破坏其他 hook；对子类传播避免逐个重写；`INTERPOSE_NEXT` 保留原行为，便于做“前置/后置增强”。
- **代价与已知上限**：不能拦截子类虚函数体内对父类方法的非虚（直接限定）调用，必须对每个覆盖该方法的子类再挂一次（`VTableInterpose.h:70-84`）；某些虚方法由 DF 工作线程或渲染线程调用，hook 内不可取 `CoreSuspender`（`docs/dev/CoreSuspender.rst:250-270`）；虚表布局改变会使索引失效，需随 DF 版本更新生成代码；`INTERPOSE_HOOK(...).apply()` 失败时插件必须关闭并回报（`overlay.cpp:153-190` 的模式）。重访信号：若 DF 提供官方方法级钩子或开放事件 API，可缩小自研拦截层的使用面。
