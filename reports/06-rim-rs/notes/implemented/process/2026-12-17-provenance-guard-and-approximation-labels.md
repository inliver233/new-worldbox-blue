# Agent Note: 运行时只读用户资产 + 白名单仓库 + 提交闸门 + 统一近似标签

Status: implemented

## Problem

本项目的功能依赖用户自己合法安装的 RimWorld 数据（XML Defs、纹理、本地化字符串）。如果开发者在仓库里放任何一份游戏数据、反编译产物、Dump 或纹理截图，项目就会从“独立重实现”变成分发版权内容，带来法律风险；同时，下游读者必须能分清哪些行为是已对拍的、哪些只是按数据/描述静态核对的、哪些是已知近似。口头约定（“不要提交游戏文件”）在多人/多会话协作中很容易失效，需要可机械执行的闸门与统一的标注规范。

## Decision

- **仓库白名单**：`.gitignore:1-30` 采用“先忽略根下全部内容 `/*`，再按 `!` 显式放行项目骨架（Cargo.toml、docs、crates、README、LICENSE 等）”的白名单模式；`local/` 与任何未列入白名单的路径默认不会入库。
- **Provenance 规则与来源清单**：`docs/provenance.md:13-31` 明确列出“可提交”（原创 Rust 源码、构建脚本、测试、自有文档、格式说明、手写合成 fixture 且 XML 需含 `synthetic-fixture` 标记）与“禁止提交”（游戏可执行文件、DLL、XML/数据、纹理、音频、字体、本地化、DLC 内容、反编译代码/输出、dump、内存转储等）；`docs/provenance.md` 的 Resources 表逐项记录 RimWorld 安装（运行时读取、不重分发）、RimWorld Wiki（CC BY-SA 3.0，仅语义参考）、Bevy、roxmltree、toml/serde、Unity SerializedFile/Texture2D 公开格式知识、S3TC/BCn 公开规范、libnoise `vectortable.h`（公有领域）等来源与许可。
- **提交/推送闸门**：`tools/git-hooks/pre-commit` 调用 `tools/asset-guard/guard.sh staged`（路径、扩展名、大小、签名检查，可选与本地安装做字节比对），`pre-push` 调用 `guard.sh history` 审计每个可达提交的 blob；仓库在 README 中要求每克隆启用一次 `git config core.hooksPath tools/git-hooks`（`README.md:278-282`、`docs/provenance.md:23-31`）。
- **运行时不落盘**：安装发现与校验在 `rimworld_assets`（`resolve_install`、`ContentPack`、`GameVersion`，`crates/rimworld_assets/src/lib.rs:1-23`）；Defs 从用户安装读取到内存（`rimworld_defs/src/loader.rs:45-80`）；纹理由自写 Unity 解码器内存解码成 `TextureLibrary`，由 `boot.rs` 放入 `GameTextures` 资源（`app/boot.rs:472`、`boot.rs:183`），不向磁盘复制任何游戏数据。
- **统一可信度标签**：`docs/status.md:9-15` 定义 `STATIC VERIFIED`、`DIFFERENTIAL VERIFIED`、`COMPATIBILITY TODO: currently approximate` 三种注释标签；代码中统一使用（全仓 308 处 `COMPATIBILITY TODO`、6 处 `DIFFERENTIAL VERIFIED`、1 处 `STATIC VERIFIED`），并在 README 贡献指南要求用 `// COMPATIBILITY TODO: currently approximate` 标记已知近似（`README.md:284-287`）。同时工作区 `unsafe_code = "forbid"`、clippy 全警告、提交前 `cargo fmt --all --check` 与 `cargo clippy --workspace --all-targets -- -D warnings`（`Cargo.toml:28-32`、`README.md:213-219`）。

## Alternatives considered

- **仅在 README/贡献指南里约定“不要提交游戏数据”，不设自动检查** — 最强论据：零维护成本，不限制开发者的提交流程，也无需维护脚本与钩子。否掉的原因：本项目的开发过程需要频繁对照本地安装的 XML/纹理做研究，误提交（哪怕是一张截图或一个 fixture）就会污染整个 Git 历史，而事后清理历史成本极高；白名单 `.gitignore` + pre-commit/pre-push 审计提供了机械防线，且钩子可选启用（`README.md:278-282`）。
- **直接把 Def XML/需要的纹理抽样放进仓库以便测试与分发** — 最强论据：用户无需拥有游戏即可运行/测试，CI 可跑全部数据相关测试，体验最顺。否掉的原因：RimWorld 数据与资产是 Ludeon Studios 的版权内容，README 明确项目不包含任何游戏文件、需要用户合法获得的副本（`README.md:12-20`）；`docs/provenance.md:13-31` 与 `guard.sh` 即为此而设。测试因此使用 `synthetic-fixture` 合成 XML 或跳过需要安装的用例（`README.md:202-211`）。
- **不区分验证等级，统一标“已验证”** — 最强论据：对外表述简单，文档更整洁。否掉的原因：项目大量规则只有静态核对或近似（`docs/status.md` 与 README 自述“experimental and incomplete”），统一宣称会误导使用者；标签体系让读者能按可信度筛选（例如 `§12` 避坑表中的近似项），也方便后续按 `DIFFERENTIAL VERIFIED` 清单逐项补齐对拍。

## Consequences

- **收益**：仓库历史中不含游戏资产，可公开；贡献者能在提交前得到即时拦截；代码注释成为“已知近似/已对拍”的单一事实来源，审计时可直接 grep；`unsafe_code = "forbid"` 与 clippy/fmt 检查减少内存安全与风格漂移风险。
- **代价与已知上限**：钩子需要每个克隆手动启用 `core.hooksPath`，未启用时白名单仍生效但签名/字节检查不运行；`guard.sh` 与 provenance 文档需要随第三方来源变化维护；`docs/research.md` 引用的研究笔记未发布，导致部分标签的“验证依据”在仓库外；标签靠人工维护，存在注释与实现不一致的风险（例如 `sim.rs:1160-1163` 的注释称不生成尸体，而 `die()` 实际调用 `spawn_corpse_hunted`，`sim.rs:1132-1158`）。重访信号：若项目引入外部贡献者或 CI 镜像，应在服务端（而非仅本地 hooks）运行等价检查，并发布可复核的研究/测试夹具。

## Verification

静态核对：`.gitignore:1-30` 的 whitelist 规则、`docs/provenance.md:13-53`、`tools/git-hooks/pre-commit`/`pre-push` 与 `tools/asset-guard/guard.sh` 的存在、`Cargo.toml:28-32` 的 lint、`README.md:202-219` 与 `278-287` 的贡献流程；`grep -rn "COMPATIBILITY TODO" crates --include='*.rs' | wc -l` 得到 308，`DIFFERENTIAL VERIFIED` 6，`STATIC VERIFIED` 1（本环境只读统计，未运行钩子）。
