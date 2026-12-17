# Agent Note: 把寄存器 rb 直接 transmute 成 Species（被否路线）

Status: rejected — 无校验的枚举判别值转换是未定义行为，且存档可由用户上传注入非法字节

## Problem

克隆机（Cloner）需要记住它第一次接触到的物种，火箭（Rocket）需要记住它要发射的目标物种；两者都用 1 字节的 `Cell.rb` 存储目标物种 id（`crate/src/species.rs:428-471,473-589`）。读取时要从 `u8` 还原为 `Species` 枚举，以便生成新格或比较物种。项目现有的写法是 `unsafe { mem::transmute(cell.rb as u8) }`（`crate/src/species.rs:429,492`），而存档加载会把用户上传 PNG 的字节原样写回 `cells`（`js/components/ui.js:394-396`），服务端默认不校验上传（`functions/src/index.ts:15-27`）。本笔记记录这条被否路线，以防在自研/迁移中照抄。

## Proposal

（冻结保留当时的做法）在 `update_cloner` 里：

```rust
let mut clone_species = unsafe { mem::transmute(cell.rb as u8) };
```

在 `update_rocket` 里：

```rust
let clone_species = if cell.rb != 100 {
    unsafe { mem::transmute(cell.rb as u8) }
} else {
    Species::Sand
};
```

依赖两个隐含前提：`rb` 只会被写入合法 `Species` 判别值；`Species` 的 `#[repr(u8)]` 判别值集合覆盖所有可能读到的字节。

## Alternatives considered

- **保留 `transmute`，靠约定保证 `rb` 合法（当时实际采用的做法）** — 最强论据：零分支、零开销、代码最短；正常游玩路径下 `rb` 只由 `sample.species as u8`（合法值）或 `0`（Empty）写入，`Cloner` 只拷贝邻居的 `species`，看似不会越界。被否的原因：该前提可被外部输入击穿——存档 PNG 的 B 通道就是 `rb`，加载端逐字节回填（`ui.js:394-396`），用户修改 PNG 或在旧版本中存在的取值（`Species` 已删除的 `Sink=10`、注释中的 `X=21`，`species.rs:20,25`）都会制造非法判别值；Rust 中 `transmute` 到无该判别值的枚举立即是 UB（可能产生任意“物种”值继续在 `match` 中走未知分支）。且 `lib.rs:390-395` 明确承认线上存在“hacked species values outside of the enum”（为兼容旧 glitch 保留的未知物种值），说明非法 id 并非纯理论风险。
- **`Species::from_u8(u8) -> Option<Species>`（推荐）** — 最强论据：用 `match` 覆盖 0..=9、11..=19，其余返回 `None`（视为 Empty/Sand 或跳过），无 UB、可测试、可记录告警。被否原因：不是“当时写过的方案”，而是现在推荐的替代；它只增加一次 match（v1 可被编译器优化为查表），不会影响 4 字节布局或性能。
- **用 `#[repr(u8)]` 的 `transmute` 前做范围断言 `debug_assert!`** — 最强论据：零 release 开销。被否原因：release 下断言被移除，UB 仍在；且范围集合会随枚举增删而变化，手写范围易错（当前就有 10/20/21 空洞）。

## Risks

- **触发条件**：任何进入 `Cloner`/`Rocket` 的 `Cell` 的 `rb` 不属于合法判别值集合——包括被篡改的 `.data.png`、旧存档中已删除物种值、外部工具写入的内存、或未来某条规则误把非物种值写入 `rb`（`Rocket` 用 `rb=100` 表示“未定”，靠 `if cell.rb != 100` 规避了 transmute；`Cloner` 没有同等保护，`rb==0` 时 transmute(0)=Empty 合法）。
- **后果**：UB 不保证崩溃，可能生成非法 `Species` 进入 `match self`（无通配分支）产生不可预测行为；在 wasm 中可能表现为静默错误渲染或状态污染，难以调试。
- **若重提需满足的条件**：只有在 `rb` 的合法域被类型系统或强校验完全封闭、且不存在任何外部可写路径时才可考虑；即使如此也应改为 `from_u8` + 回退值。自研项目必须禁止在枚举转换上使用 `unsafe transmute`。
