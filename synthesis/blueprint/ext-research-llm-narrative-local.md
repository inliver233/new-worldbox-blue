# 扩展来源调研：本地/离线 LLM 推理与结构化输出工具链（叙述层可选架构）

> 调研日期：**2026-12-17**。调研方向：llm-narrative-local（为蓝图 24 章《LLM 叙述层可选架构》与 `research-multiplayer-mod-llm.md` §4 补齐「本地/离线推理运行时、小模型、结构化输出、远程可选档、安全、测试回放、Rust 集成」的最新现状与可落地模式）。
> 服务蓝图：`从零开始的全新worldbox文档大全（也是最初的草案）/24-LLM叙述层可选架构.md`（R1 v0.1，下称「24 章」）、`synthesis/blueprint/research-multiplayer-mod-llm.md` §4（下称「[R-MM]」）、`synthesis/ideas/I-02-tiny-decision-models/verdict.md`（B0：常规决策不走 LLM，LLM 仅可选叙述层）、`I-03-content-api-system/verdict.md`（内容契约 P0/P1）。
> 资料落盘：`web_refs/ext-llm/`（`raw/` 约 40 个 crates.io 原件、HF 模型元数据/GGUF 文件树、GitHub 仓库/Release/讨论、OpenRouter 模型快照；`pages/` 约 60 份 README/官方文档/模型卡/定价页；`SOURCES.md` 来源台账）。
> 证据约定：版本号、许可证、日期、★、下载量、价格均为 **2026-12-17 当日**抓取（见 `SOURCES.md`）；`[实证]`＝直接抓到的元数据/文档/讨论原文；`[推断]`＝由实证外推但未在本机编译/实测；`[待验证]`＝需原型、实测或二次核对。本文不改蓝图正文；编号新增 `LN-01…LN-22`（修改建议）与 `Q-LN-01…Q-LN-14`（开放问题），不重排既有 `LLM-T*`、`D-24-*`、`O-24-*`、`MM-*`。

---

## 0. 结论速览与选型建议

### 0.1 一句话总判断

**叙述层本地优先 = 「独立进程的 `llama.cpp`（`llama-server`）+ 一个 Apache-2.0 的 0.8B–4B 小模型（Qwen3.5 家族为主、Gemma 4 / Ministral 3 为备选）+ 服务端 JSON Schema 约束解码 + 客户端 `schemars`/`jsonschema` 二次校验 + 录制回放」；远程 API 仅作显式可选档（OpenAI 兼容协议统一接入），本地与远程都默认关闭。** 不把 C++/ONNX 推理嵌入 `wb_narrative` 进程：`llama-cpp-2` 需要 clang/bindgen、作者自述“不安全、接近裸绑定、不遵守 semver”，与 `#![forbid(unsafe_code)]`、Windows 零构建负担、以及 24 章「`wb_narrative` 只做 HTTP/解析/录制」的边界冲突；而 `llama-server` 在 2026-12 已发布 **v1.2.0**，Windows x64 原生 CPU/CUDA/Vulkan/SYCL/ROCm 发行包齐全，OpenAI 兼容 `/v1/chat/completions` 原生支持 `response_format: json_schema`、`seed`、`--reasoning off`、`--api-key`、`--no-webui`、`--offline`，可以零改动接进 24 章既有的 `provider=local`（OpenAI 兼容 HTTP）设计。

结构化输出只保证「**语法正确**」，不保证「**语义/候选集正确**」：llama.cpp GBNF 与各厂商 Structured Outputs 都是约束解码，**仍必须**走 24 章既有的 `schema::validate` → 解析层 clamp → `Adjudicator`（世界校验 + 候选 `⊆` + 引擎层二次 clamp）→ 失败重试 ≤2 → 模板 fallback；OpenAI 文档也明说“应用仍需处理拒绝、不完整响应、API 错误，并校验 schema 表达不了的业务规则”。此外，2026-11/12 的 llama.cpp 公开实测给出两条硬约束：① 同一配置 greedy 重跑逐位一致，但 **CPU 后端档位、`-ub`、flash attention、prompt cache、parallel slots 会改变输出**（#32034）；② **KV 量化（q4_0/q8_0）下 JSON 语法与 schema 校验可能仍通过，但枚举/ID/数值会被静默破坏**（#34396）。所以叙述层不能承诺“重生成可复现”，只承诺“录制回放可复现”；本地托管模式应固定 `-np 1`、`--no-cache-prompt`、F16 KV、`--reasoning off`。

成本不是主要矛盾：按 24 章 §6.5 的 82 次/游戏年、约 72k tokens/游戏年（输入约 47.5k、输出约 24.6k）估算，最便宜的远程档（DeepSeek Flash off-peak / gpt-6-luna / Claude Haiku 5.5 / Qwen3.5-9B on OpenRouter）约 **$0.007–0.022/世界年**，主流中档约 **$0.05–0.35/世界年**；本地档 API 成本为 0，代价是 CPU 延迟（4B Q4 在 6 核笔记本 CPU 上约 4–6 tok/s `[推断]`，300 tokens 需 50–75 s）。因此“默认关闭”的理由是**隐私、离线可玩、质量可控与确定性**，而不是省钱；启用后真正的成本风险在“有人把概率/频率配错导致高频调用”（OWASP LLM06:2026 Unbounded Consumption），仍由六层阀门 + 预算熔断兜底。

### 0.2 当日基线数字（先记住这 16 个数）

| 项 | 2026-12-17 实测值（`[实证]`） | 对 24 章的直接影响 |
|---|---|---|
| llama.cpp | **v1.2.0**（2026-12-16）；b13413；★139,510；MIT | 本地运行时首选；Windows 发行包含 CPU/CUDA/Vulkan/SYCL/ROCm/OpenVINO |
| llama-server 默认端口 | 当前 README 写 **9931**（旧资料多为 8080） | 托管启动必须显式 `--port`，勿依赖默认值 |
| `llama-cpp-2` | 0.1.161（2026-11-03）；MIT OR Apache-2.0；需 clang/bindgen；README 自述“not safe…UB” | **不嵌入**；仅作为“若必须进程内推理”的备选评估 |
| mistral.rs | GitHub **v0.9.5**（2026-10-19）；crates.io `mistralrs` **0.8.1**（2026-04-02） | 发布渠道不同步；若未来要纯 Rust 运行时，先核对 crates.io 版本 |
| rustformers/llm | **已归档**（2024-06-24，★6,141）；`rustformers-llm` 不在 crates.io | 维护状态：**不采用** |
| Ollama | v0.40.23（2026-12-14）；MIT；★190,457 | 可作“用户自管本地端点”（OpenAI 兼容），非默认托管；云端不支持 structured outputs |
| Qwen3.5-0.8B | 2026-02-28；0.87B；Apache-2.0；262,144 ctx；201 语言；Q4_0 **0.56 GB**；默认 non-thinking | **Fast 档首选**（中文、轻量） |
| Qwen3.5-2B / 4B | 2026-02-27/28；2.27B / 4.66B；Apache-2.0；262,144 ctx；Q4_K_M **1.28 GB / 3.03 GB**（unsloth 4B 2.74 GB） | 2B 作 CPU 折中；4B 作 Normal 档/有 GPU 时 |
| Gemma 4 E2B / E4B | 2026-03-02（HF）；2.3B/4.5B 有效（含嵌入 5.1B/8B）；**Apache-2.0**；128K ctx；140+ 语言；QAT q4_0 **3.35 / 5.15 GB** | 备选（体积因 PLE 嵌入偏大）；原生 system role |
| Ministral 3 3B Instruct 2512 | 3.85B；Apache-2.0；256K ctx；支持中文；原生 JSON/function calling；Q4_K_M **2.15 GB** | 备选（非 Qwen 路线的中文 JSON 选手） |
| Llama 3.2 1B/3B | 2024-09；Llama 3.2 Community License（非 OSI）；不含中文 `[待验证]` | 不作为默认（许可证 + 语言） |
| CPU 吞吐实测 | Qwen3.5-9B Q4_K_M，i7-10850H 6C/12T，CPU-only：**2.84 tok/s**（#31381） | 9B 在 CPU 上不适合 20 s 超时；4B/2B/0.8B 需实测 |
| llama.cpp 确定性 | 同配置 greedy 重跑逐位一致；换后端/`-ub`/slots/prompt cache 会变输出（#32034） | 只承诺录制回放，不承诺重生成一致 |
| KV 量化风险 | q4_0/q8_0 KV 下 JSON 可解析但枚举/ID/数值静默损坏（#34396） | 本地默认 F16 KV + 枚举 `⊆` 校验 + 双层钳制 |
| llguidance | 1.10.1（2026-12-15）；MIT；MSRV 1.87；~50 µs/token | 仅当自嵌推理或 GBNF 子集不够时才评估；默认用 llama-server 内置 GBNF |
| 价格锚点 | gpt-6-luna $0.10/$0.50；Claude Haiku 5.5 $0.10/$0.50；DeepSeek flash $0.15–0.30/$0.60–1.20；Gemini 3.1 Flash-Lite $0.25/$1.50；Qwen3.5-9B OR $0.085/$0.125（每 1M tokens，`[待验证]`） | 72k tokens/游戏年 → 约 $0.007–0.05/年（便宜档） |
| Rust 关键 crate | `schemars 1.2.3`、`jsonschema 0.66.1`、`tokio 1.54.2`、`reqwest 0.13.5`、`tokio-util 0.7.20`、`blake3 1.8.9`、`json5 1.3.8`、`wiremock 0.6.5` | 全部 MIT/Apache-2.0/CC0；`ollama-rs` 许可证非标准不采用 |

### 0.3 选型总表（首选 / 备选 / 不采用）

| 领域 | 首选 | 备选 | 不采用（原因） | 落点 |
|---|---|---|---|---|
| 本地推理运行时 | **llama.cpp v1.2.0 `llama-server` 独立进程**（OpenAI 兼容 HTTP） | Ollama v0.40.23（用户自管端点，走同一 `openai_compatible`）；mistral.rs v0.9.5（若未来要 Rust 进程内运行时） | `llama-cpp-2` 嵌入（clang/bindgen、unsafe FFI、semver 弱）；`candle`（非开箱服务）；`ort`（需自写解码/约束）；`rustformers/llm`（归档） | 24 章 §2.1/§6.6；`wb_narrative` 不新增 C++ 依赖 |
| 本地 Fast 模型 | **Qwen3.5-0.8B**（Q4_0/Q4_K_M，0.56 GB，Apache-2.0，中文/201 语言） | Qwen3.5-2B Q4_K_M（1.28 GB）；Ministral 3 3B（2.15 GB） | Llama 3.2 1B（许可证 + 无中文）；SmolLM3（无中文）；Phi-4-mini（英文为主） | `model_fast` 默认建议 |
| 本地 Normal 模型 | **Qwen3.5-4B**（Q4_K_M，3.03 GB，Apache-2.0） | Gemma 4 E2B/E4B（Apache-2.0，3.35/5.15 GB）；Qwen3-4B-Instruct-2507（无 thinking） | 9B+（CPU 2.84 tok/s，超时不够）；27B/35B-A3B（体积/延迟） | `model_normal` 默认建议 |
| 本地结构化输出 | `llama-server` `response_format: json_schema`（GBNF） + 客户端 `jsonschema` 校验 + `Adjudicator` | llguidance 1.10.1（`-DLLAMA_LLGUIDANCE=ON`，若 GBNF 子集受限） | 仅 `json_object`（不保证 schema）；把 grammar 当语义校验 | 24 章 §4/§5 |
| 远程适配 | 自写 `Transport` + `reqwest 0.13.5`（`openai_compatible` 覆盖 OpenAI/DeepSeek/OpenRouter/Ollama/vLLM/llama-server；`anthropic` 单独适配） | `async-openai 0.43.0`（可选）；`genai 0.7.7`（可选） | `rig-core`（过重、MSRV 1.97.1、Agent 框架）；`ollama-rs`（许可证 non-standard） | 24 章 §6.6；O-24-06 |
| 本地进程治理 | `wb_app`/`wb_headless` 可选 feature `narrative-local` 内的 supervisor（`tokio::process`） | 用户手动启动 `llama-server`/Ollama，配置 `base_url` | 自动静默下载模型/自动升级二进制 | 24 章新增 §2.4/§6.8 |
| 测试与回放 | `MockTransport`（单测）+ `wiremock 0.6.5`（HTTP 层）+ `insta`/`proptest` + 录制 JSONL | `httpmock 0.9.0`（同步） | 依赖真实模型做 CI 断言（慢/不确定/需 GPU） | 24 章 §9 |
| 安全基线 | OWASP 2026（LLM01/03/06/07/10）+ 结构控制（无工具、候选集、Adjudicator、纯文本渲染） | Dual LLM 模式作概念参照 | 仅靠 system prompt 隔离/内容审核 | 24 章 §7 |

### 0.4 对 24 章的五条硬结论（先看这五条）

1. **`provider=local` 保持“OpenAI 兼容 HTTP 端点”语义，不新增协议**；新增的是可选“托管本地运行时”supervisor（spawn `llama-server` 子进程，loopback + 随机 `--api-key` + 健康检查 + `kill_on_drop`），失败一律降级模板并发 `NarrativeNotice`。Ollama 作为“用户自管端点”走同一 `openai_compatible`，不引入 `ollama-rs`。
2. **本地默认模型建议写进配置模板但不得随包分发权重**：Fast=`Qwen3.5-0.8B`（Q4_0/Q4_K_M），Normal=`Qwen3.5-4B`（Q4_K_M）；记录模型文件 blake3；用户可从 HF 手动下载或用启动器经用户确认后下载；许可证提示（Apache-2.0；Llama 3.2 为非 OSI 许可，不作默认）。
3. **结构化输出链路固定为**：`TaskSpec` 单一源渲染消息 2 + 生成 JSON Schema（`schemars` 或手写常量）→ 约束解码（llama-server `response_format: json_schema` / 远端原生 structured outputs）→ `parse_with_repair` → `jsonschema` 校验 → 解析层 clamp → `Adjudicator`（候选 `⊆`、世界校验、引擎层二次 clamp）→ 失败重试 ≤2 → 模板 fallback。**禁止**把 `json_object` 当 schema 约束（DeepSeek 只有 `json_object`，需额外提示 + 本地校验）；**禁止**让 `maxLength/minimum` 等约束只存在于 prompt 而不在校验器。
4. **录制键补强**：`model_id` 建议规范化为 `local:llama.cpp/<version>/<repo>/<quant>/<artifact_blake3>`（远端如 `openai:gpt-6-luna`），`params` 固定包含 `temperature/top_p/max_tokens/seed/thinking=false`；建议把 `schema_hash = blake3(canonical schema)` 也纳入 `recording_key`（与 `schema_version` 并存）；录制行新增 `runtime_version`、`model_artifact_hash`、`backend` 元数据（不进键但供审计/复现）。
5. **测试新增 `LLM-T25…LLM-T30`**：本地服务未启动/崩溃/超时→模板+Notice；本地结构化输出枚举越界/候选外→拒绝；本地/远程 `json_object` 非 schema 路径的解析修复；`--reasoning off` 下无 `<think>` 泄漏进 `raw` 解析；可选 greedy 重复一致（仅托管固定参数）；价格表 `as_of` 与成本估算夹具。

---

## 1. 本地推理运行时（Rust 优先）

### 1.1 全景对照

| 运行时 | 形态 | 版本/活跃（2026-12-17） | 许可证 | 平台/后端 | 结构化输出 | 适合本项目？ |
|---|---|---|---|---|---|---|
| **llama.cpp / llama-server** | C/C++ 可执行 + 库；自带 OpenAI 兼容 HTTP 服务 | v1.2.0（2026-12-16）；★139,510；日更 | MIT | Windows/Linux/macOS；CPU/CUDA/Vulkan/SYCL/ROCm/OpenVINO/Metal | `json_schema`（GBNF）、`grammar`、tools；`--jinja` 默认开 | **是（首选，独立进程）** |
| **llama-cpp-2** | Rust FFI 绑定（llama-cpp-sys-2） | 0.1.161（2026-11-03）；★688；近期提交 2026-12-16 | MIT OR Apache-2.0 | 同上（需自行构建） | 取决于绑定暴露的 sampler/grammar API（需核对） | 否（构建/unsafe/semver 风险） |
| **mistral.rs** | 纯 Rust 推理引擎 + `mistralrs serve` | GitHub v0.9.5（2026-10-19）；crates.io 0.8.1（2026-04-02）；★7,945 | MIT | CUDA/Metal/CPU；GGUF/ISQ/UQFF 等 | 文档列结构化输出/工具（`llguidance` 集成 PR #899） | 备选（若未来要求纯 Rust 进程内运行时） |
| **candle** | Rust ML 张量框架 | candle-core 0.11.1（2026-10-31）；★21,562 | MIT OR Apache-2.0 | CPU/CUDA/Metal/WASM | 无内置约束解码 | 否（需自写 LLM 服务/采样/语法） |
| **ort** | ONNX Runtime 的 Rust 绑定 | 2.0.0-rc.15（2026-10-19）；ONNX Runtime 1.31.0；★2,656 | MIT OR Apache-2.0 | CPU/CUDA/DirectML 等 EP | 无 | 否（适合小分类器/嵌入，不适合 LLM 叙事层） |
| **Ollama** | Go 服务 + 模型管理 | v0.40.23（2026-12-14）；★190,457 | MIT | Windows/macOS/Linux；CPU/GPU | `format` JSON Schema；OpenAI 兼容 `response_format` | 备选（用户自管端点） |
| **ollama-rs** | Rust 客户端 | 0.3.7（2026-11-28） | crates.io 标 `non-standard` | — | — | 否（许可证非标准） |
| **rustformers/llm** | Rust 库（历史） | 归档（2024-06-24） | Apache-2.0 | — | — | 否（已停维护） |

### 1.2 llama.cpp / llama-server：为什么是首选

1. **发行与 Windows 兼容**：v1.2.0 的 Release 资产包含 Windows x64 CPU、CUDA 12/13、Vulkan、SYCL、OpenVINO、ROCm 10.0 与 arm64 变体（`rel_llama_100.json` body `[实证]`）；用户无需编译即可运行；主进程只需把 `llama-server.exe` 当外部工具管理。
2. **协议面刚好覆盖 24 章**：`/v1/chat/completions` 支持 `response_format`（`json_object` / `json_schema`，兼容 OpenAI 包装形式 `{type:"json_schema", json_schema:{name, strict, schema}}`）、`seed`、`max_tokens`、`t_max_predict_ms`、`chat_template_kwargs`（如 `{"enable_thinking": false}`）、`reasoning_format`；另有 `/v1/responses` 与 Anthropic Messages 兼容端点（可选，不建议作为主路径）。`/health`、`/props`、`/slots`、`/metrics` 提供健康/观测；`--api-key` 支持鉴权。
3. **约束解码内置**：`json_schema` 走 GBNF 转换；也可直接传 `grammar`（GBNF 文件/字符串）或 `--grammar`/`--grammar-file`。服务端支持 `--reasoning off|on|auto`、`--reasoning-budget N`、`--reasoning-format`，可压住 Qwen3.5/Gemma 4 的 thinking token 膨胀。
4. **可运营**：`--no-webui` 关闭内置聊天 UI；`--offline` 禁止联网（只用本地缓存）；`--no-cache-prompt` 关闭前缀缓存（提升重复一致性，见 §6.1）；`-np 1` 单槽位；`--ctx-size` 显式设置（否则可能按模型元数据 262K 分配 KV）；`--no-mmproj` 跳过多模态投影（文本叙事不需要，省 0.1–0.7 GB）；router 模式可多模型（Fast/Normal）共存，按 LRU 卸载。
5. **成本**：MIT；单二进制；不引入任何 C++ 构建到 `cargo build`（用户机器无 clang 也能跑）；与 `wb_narrative` 的纯 Rust + `reqwest` 边界一致。

**注意点**：
- 默认端口在当前 README 为 **9931**（不是旧资料的 8080），托管启动必须显式 `--port <ephemeral>` 并从 `/health` 等待就绪。
- 服务端 `-c/--ctx-size` 默认 0 = 取自模型元数据；Qwen3.5 系列原生 262K，若不显式 `-c 4096` 可能一次性分配过大 KV/显存。建议托管默认 `--ctx-size 4096`（24 章上下文预算 ≤1800 tokens，`max_tokens` ≤800）。
- `--timeout` 默认 3600 秒，是服务端读写超时，不是任务超时；任务超时由 `wb_narrative` 的 `reqwest` 超时 + `CancellationToken` 负责。
- `--cache-prompt` 默认开启；同一 prompt 前缀复用 KV 会改变 batch 形状，进而影响 greedy 输出的逐位一致性（#32034/#34396 建议 `--no-cache-prompt -np 1`）。叙述层调用低频，关缓存损失可忽略。
- `--jinja` 默认开启；不同模型的 chat template 对 system 角色支持不同（Qwen3.5 有 `<think>`；Gemma 4 用 `<|think|>` 触发思考、原生支持 `system` role；Ministral 3 强调 system prompt 遵从）。托管模式应固定 `--chat-template-kwargs '{"enable_thinking": false}'`（Qwen）或 `--reasoning off`，并在录制中记录。

### 1.3 嵌入式 vs 独立进程

| 维度 | 嵌入 `llama-cpp-2`（或 mistral.rs/candle/ort） | 独立进程 `llama-server`（推荐） |
|---|---|---|
| 构建 | 需 clang/bindgen（`llama-cpp-2` README 明示）与 CMake/C++ 工具链；Windows 用户机易失败；可能拖慢 CI | 仅下载/解压预编译二进制；`cargo build` 零变化 |
| 安全/unsafe | `llama-cpp-2` 自述“not safe… ways to misuse … UB”；与项目 `#![forbid(unsafe_code)]` 精神不符（依赖层虽可 unsafe，但风险外溢） | `wb_narrative` 纯 Rust；仅 HTTP 客户端 |
| 版本/崩溃隔离 | 模型加载 OOM/崩溃会带崩宿主进程；升级需重编译 | 进程崩溃可由 supervisor 重启/降级模板；升级仅换二进制 |
| 延迟 | 省去 HTTP 序列化（本地 loopback 开销 <1 ms，可忽略） | loopback HTTP 开销可忽略；首 token 受模型加载/预热影响 |
| 复用 | 需要自己实现 chat template、采样、grammar、并发队列、取消 | 全部现成；支持 `/v1/chat/completions`、slots、metrics |
| 许可证/分发 | 依赖 C++ 构建产物与绑定版本 | MIT 二进制单独分发（注意附带第三方许可声明） |

**结论**：v0 只做独立进程；`wb_narrative` 不依赖任何推理 crate。若未来产品要求“单文件绿色版、零外部进程”，再按 `Q-LN-01` 评估 mistral.rs（纯 Rust、但 crates.io 版本滞后）或静态链接 llama.cpp；届时另立 ADR，不改本章协议。

### 1.4 其他运行时的定位

- **Ollama（v0.40.23）**：用户机器上很常见，适合作为“用户自管本地端点”支持：`provider=openai_compatible`，`base_url=http://127.0.0.1:11434/v1`，模型名如 `qwen3.5:0.8b`/`qwen3.5:4b`（以 Ollama 库实际 tag 为准 `[待验证]`）。注意其官方文档明示 **Ollama 云端目前不支持 structured outputs**（本地 `/api/chat` 的 `format` 支持 JSON Schema；OpenAI 兼容接口经 `response_format`）；仍建议在 `wb_narrative` 侧做 `jsonschema` 校验。**不引入 `ollama-rs`**（许可证字段 non-standard）。
- **mistral.rs（GitHub v0.9.5 / crates.io 0.8.1）**：纯 Rust、支持 GGUF/ISQ/UQFF、PagedAttention、OpenAI `/v1` + Anthropic `/v1/messages`、README 给出 Gemma 4 E4B/26B-A4B 在 GB10/B200/H100 上相对 llama.cpp 的 prefill/decode 对比（GPU 场景）。若未来要“进程内 + 无 C++ 构建”，它是第一备选；但 crates.io 最新仅 0.8.1（2026-04-02），README 的 0.9.5 特性可能需 git 依赖，须锁 commit 并评估 MSRV 1.88 与编译时间。
- **candle（0.11.1）**：张量框架而非推理服务；自带示例（LLaMA/Phi/Whisper 等）但不提供 chat template/grammar/OpenAI 服务；若团队要自研极小模型（如 I-02 的 B1/C 重访）可作研究工具，不进叙事层主线。
- **ort（2.0.0-rc.15）**：ONNX Runtime 绑定；HF 已有 `Ministral-3-3B-Instruct-2512-ONNX` 等 ONNX 导出，但 LLM 的 KV cache、采样、约束解码、chat template 都要自己写；更适合 I-02 的“可选直觉层”或内容审核分类器（若未来需要），**不作叙事 LLM 运行时**。
- **rustformers/llm**：仓库 2024-06 已归档，README 标题即 `[Unmaintained, see README]`；crates.io 上同名 `llm 1.3.8` 是另一个项目（graniet/llm）。不采用。

### 1.5 推荐的集成形态（本地托管 supervisor）

```text
wb_app / wb_headless (feature `narrative-local`, 默认关)
  └─ LocalRuntimeSupervisor (std thread 或 tokio task)
       ├─ 解析配置：binary_path / model_path / model_hash / ctx_size / threads / gpu_layers
       ├─ 生成随机 api_key（仅内存；不落盘/不写日志）
       ├─ spawn: llama-server --model <path> --host 127.0.0.1 --port <ephemeral>
       │         --ctx-size 4096 --no-webui --offline --no-cache-prompt -np 1
       │         --reasoning off --api-key <rand> --no-mmproj [--n-gpu-layers N]
       │         --log-disable (或 --log-file <dir>/llama-server.log，轮转/截断)
       ├─ 轮询 GET /health（每 250 ms，超时 startup_timeout_ms=30s；失败→Template+Notice）
       ├─ 把 base_url=http://127.0.0.1:<port>/v1 + api_key 交给 LLMGateway
       ├─ Drop / 世界卸载 / 进程退出：child.kill_on_drop(true) / kill + wait（Windows 用 Job Object 可选）
       └─ 崩溃检测：exit 非 0 → 记录 stderr 尾部（≤2 KiB）→ 最多重启 1 次（退避 1 s）→ 仍失败则熔断到模板
```

- 模型文件**不随游戏分发**：首次启用时由 UI 明确提示体积/许可证，用户手动放置或确认下载；启动前计算/校验 `model_blake3`（可缓存）；哈希不匹配拒绝加载。
- 二进制来源：随安装包附带或用户指定路径；版本写入录制元数据（`runtime_version`）。
- 端口：绑定 `127.0.0.1` 与临时端口；若端口被占则重试 ≤3 次；防火墙仅 loopback。
- 日志：`llama-server` 可能打印 prompt 片段；托管默认 `--log-disable` 或仅保留 stderr 尾部且截断，绝不写完整 prompt/Key。
- 进程退出：`tokio::process::Command::kill_on_drop(true)`；Windows 下建议 `CREATE_NO_WINDOW` 避免弹窗（`std::os::windows::process::CommandExt` 属宿主侧，不影响 `wb_narrative` 的 `forbid(unsafe_code)`）`[待验证]`。

---

## 2. 适合叙事层的小模型（2025–2026 世代）

### 2.1 候选总表（2026-12 视角）

| 模型 | 发布时间 | 参数 | 许可证 | 上下文 | 语言/中文 | 量化体积（Q4 级） | 定位 |
|---|---|---:|---|---|---|---|---|
| **Qwen3.5-0.8B** | 2026-02 | 0.87B | Apache-2.0 | 262,144 原生 | 201 语言；中文强项；0.8B 默认 non-thinking | Q4_0 0.56 GB；Q8_0 0.83 GB | **Fast 首选**（中文叙事扩写/命名/分类） |
| **Qwen3.5-2B** | 2026-02 | 2.27B | Apache-2.0 | 262,144 原生 | 同上；thinking 默认 | Q4_K_M 1.28 GB | CPU 折中/轻量 Normal |
| **Qwen3.5-4B** | 2026-02 | 4.66B | Apache-2.0 | 262,144 原生（可扩 1.01M） | 同上；thinking 默认；tool calling | Q4_K_M 3.03 GB（ggml-org）/2.74 GB（unsloth） | **Normal 首选**（摘要/外交/传说改写） |
| **Qwen3-4B-Instruct-2507** | 2025-08 | 4.02B | Apache-2.0 | 262,144 原生 | 多语言；无 thinking | ~2.5 GB `[推断]` | 2025 世代稳定备选（不吃 thinking 预算） |
| **Gemma 4 E2B-it** | 2026-03（HF） | 2.3B 有效（含嵌入 5.1B） | **Apache-2.0** | 128K | 140+ 预训练/35+ 开箱；中文可用 `[待验证]` | QAT q4_0 3.35 GB + mmproj 0.99 GB | 备选；原生 system role、thinking 可配、多模态 |
| **Gemma 4 E4B-it** | 2026-03（HF） | 4.5B 有效（含嵌入 8B） | Apache-2.0 | 128K | 同上 | QAT q4_0 5.15 GB + mmproj 0.99 GB | 备选（体积偏大） |
| **Ministral 3 3B Instruct 2512** | 2025-10 | 3.85B（3.4B LM+0.4B 视觉） | Apache-2.0 | 256K | 含中文；原生 JSON/function calling | Q4_K_M 2.15 GB；BF16 6.87 GB | 备选（非 Qwen 路线） |
| **Llama 3.2 1B/3B Instruct** | 2024-09 | 1.24B/3.21B | Llama 3.2 Community License | 128K `[待验证]` | 8 语言（不含中文）`[待验证]` | ~0.8/2.0 GB `[推断]` | 不默认（许可证 + 语言） |
| **Phi-4-mini-instruct** | 2025-02 | 3.84B | MIT | 128K | 英文为主，非英文下降（卡片自述） | ~2.4 GB `[推断]` | 不默认（中文叙事弱） |
| **SmolLM3-3B** | 2025-07 | 3.08B | Apache-2.0 | 64K（YaRN 128K） | 6 语言，不含中文 | ~1.8 GB `[推断]` | 不默认（无中文） |

> 2026-12 的 Qwen 家族还有 Qwen3.5-9B/27B/35B-A3B、Qwen3.6、Qwen3.8、Qwen4-35B-A3B 等更大规模模型；它们不是本地默认档，但可作为“远程/有 GPU 用户”的 Normal 档候选。Gemma 4 12B/26B-A4B/31B 同理。

### 2.2 量化体积与内存

- **权重**：Qwen3.5-0.8B Q4_0 0.56 GB；Qwen3.5-2B Q4_K_M 1.28 GB；Qwen3.5-4B Q4_K_M 2.74–3.03 GB；Ministral 3 3B Q4_K_M 2.15 GB；Gemma 4 E2B/E4B QAT q4_0 3.35/5.15 GB（PLE 嵌入表大，体积不随“有效参数”线性缩小）。
- **KV cache**：Qwen3.5 采用混合架构（Gated DeltaNet + 少量 Gated Attention；0.8B 为 6 组、每组 1 层 Gated Attention，8 Q 头/2 KV 头、head dim 256）。按 4K 上下文粗算 0.8B 的 KV 仅约 50 MB `[推断]`；4B 同量级略大。**因此本地默认 `--ctx-size 4096` 足够，且必须显式设置**（否则按 262K 元数据分配会浪费数 GB 内存/显存）。若未来要长上下文摘要，再按任务单独调大。
- **多模态投影**：Qwen3.5 与 Gemma 4 带视觉/音频编码器；叙事层纯文本，托管默认 `--no-mmproj`（Qwen3.5-4B 省 0.37–0.68 GB；Gemma 4 省 0.99 GB）。
- **总内存粗估**：0.8B Q4 + 4K KV + 运行时 ≈ 0.8–1.0 GB；2B ≈ 1.5–1.8 GB；4B ≈ 3.3–3.8 GB；Gemma 4 E2B QAT ≈ 3.6–4.2 GB。默认档 8 GB 内存机器可跑 0.8B/2B；16 GB 可跑 4B `[推断]`。
- **KV 精度**：见 §6.1（#34396），叙事层默认 F16 KV；不要为了省几十 MB 用 q4_0/q8_0 KV。

### 2.3 CPU 吞吐公开基准与外推

| 模型/量化 | 硬件/后端 | 实测 | 来源 |
|---|---|---|---|
| Qwen3.5-9B Q4_K_M | i7-10850H 6C/12T，CPU-only `-ngl 0 -t 6 -tb 6`，ctx 4096，thinking off | **≈2.84 tok/s**（146 tokens/55 s；加载 7.1 s） | llama.cpp discussion #31381（2026-10-29）`[实证]` |
| Qwen3-4B-Instruct Q4_K_M | Apple M3 Pro，Metal `ngl 33` | 30.81 tok/s（Q8_0 24.22） | #33021（2026-11-25）`[实证]` |
| Qwen3-0.6B Q8_0 | 消费级 Windows CPU-only，ctx 2048，greedy | 只验证逐 token 一致（无速度数字） | #34826（2026-12-15）`[实证]` |
| Gemma 4 E2B | Apple Silicon（Metal），自动补全 | 中位 56 ms（冷却后 95–130 ms，预热后 49–53 ms） | #32609（2026-11-19）`[实证]` |
| Qwen3.5-4B Q4_K_M | 6 核 x86 笔记本 CPU（外推） | 约 **4–6 tok/s** `[推断]` | 由 9B 2.84 tok/s 按参数量/带宽外推 |
| Qwen3.5-2B Q4_K_M | 同上（外推） | 约 **8–12 tok/s** `[推断]` | 同上 |
| Qwen3.5-0.8B Q4 | 同上（外推） | 约 **15–25 tok/s** `[推断]` | 同上 |
| Qwen3.5-4B Q4_K_M | 8 GB 显存 GPU（外推） | 约 **30–60 tok/s** `[推断]` | 参照 M3 Pro 4B 30.81 tok/s 与桌面 GPU 量级 |

**对 24 章预算的直接含义**：24 章默认 `StoryExtend` 超时 20 s、`max_tokens` 300。若在 6 核 CPU 上跑 4B（4–6 tok/s），300 tokens 需 **50–75 s**，必然超时；因此本地档必须二选一：① Fast 档用 0.8B/2B（300 tokens 约 12–38 s），或 ② 本地档单独放宽超时（Fast 30–60 s、Normal 90–120 s），并靠异步队列/“生成中”占位不阻塞玩家。建议两者都做：`timeout_ms` 按 provider profile 覆盖（`local` 档给更宽超时），且默认 `model_fast=Qwen3.5-0.8B`、`model_normal=Qwen3.5-4B` 只在有 GPU 或用户显式选择时用 4B；纯 CPU 用户 Normal 档可降为 2B。以上外推必须在开发机（i7-12700H，见既有原型记录）用 `llama-bench`/`wb_headless` 实测后写入 `[待实测]` 槽位（见 `Q-LN-02`）。

### 2.4 中文能力与结构化输出能力

- **中文**：Qwen3.5 全系卡片声明 201 语言与方言；Ministral 3 明示支持中文；Gemma 4 预训练 140+ 语言、开箱 35+；Llama 3.2 与 SmolLM3 不支持中文，Phi-4-mini 英文为主。**中文叙事层默认选 Qwen3.5**。
- **结构化输出**：这些模型本身都不是“保证 JSON Schema”的——保证来自**约束解码**（llama-server GBNF / 远端 structured outputs）与**本地校验**。Qwen3.5 卡片强调 tool calling / BFCL-V4 与指令遵循；Ministral 3 卡片强调 native function calling 与 JSON output；Gemma 4 卡片强调 native function calling 与 system role；但官方卡片都没有给出 JSON Schema 约束解码下的成功率专项数字 `[待验证]`。小模型（0.8B/2B）在长枚举、多字段 schema 上更容易“语法对但语义错/漏引事实”，因此 24 章的候选集 ≤20、`cited_fact_ids ⊆`、`last_rejected` 回灌与模板 fallback 对小模型尤其重要。
- **thinking 模式**：Qwen3.5-4B/2B 默认 thinking（`<think>…</think>`），0.8B 默认 non-thinking；Gemma 4 用 `<|think|>` 系统提示触发；thinking 会显著增加输出 token 与延迟，且可能把推理文本混进 `raw`。建议叙事层所有任务默认关闭 thinking（`chat_template_kwargs: {"enable_thinking": false}` / `--reasoning off` / `--reasoning-budget 0`），并把“思考开关”作为 `TaskSpec` 参数记入录制键。

---

## 3. 结构化输出 / 约束解码

### 3.1 机制对比

| 机制 | 代表 | 原理 | 保证 | 优点 | 缺点 |
|---|---|---|---|---|---|
| **GBNF / JSON Schema→GBNF** | llama.cpp（`json_schema`/`grammar`） | 每步解码按文法计算 token 掩码 | 输出符合文法/子集 schema | 服务端内置、零额外依赖、Windows 二进制可用 | schema 子集有限；schema 不注入 prompt；`number` 范围不支持；复杂 schema 慢 |
| **LLGuidance** | llguidance 1.10.1（Rust） | Earley + 正则导数 lexer；~50 µs/token | 大 JSON Schema 子集、regex、Lark 变体 | Rust 原生、启动成本低、llama.cpp 可 `-DLLAMA_LLGUIDANCE=ON` 启用 | 需换构建/或自嵌；仍需本地校验语义 |
| **XGrammar** | xgrammar（C++，vLLM/SGLang/TensorRT 默认） | 栈式字符级解析 + 掩码预计算 | CFG/JSON/regex | 生态广、近零开销 | Rust 绑定为社区 crate；与 llama.cpp 主线默认路径不同 |
| **Outlines** | outlines / outlines-core | 自动机 + 预计算掩码 | JSON Schema/regex | Python 生态好 | Rust 核心下载量低；复杂约束启动成本/内存高 |
| **厂商 Structured Outputs** | OpenAI / Anthropic / Gemini / OpenRouter | 服务端约束解码（OpenAI 据 llguidance README 称由 LLGuidance 支撑） | 各自 schema 子集 | 无需本地运行时、模型强 | 仅部分模型/端点；schema 子集与限制各异；数据外发 |
| **JSON mode（弱）** | DeepSeek `json_object`、Ollama `format:"json"`、OpenAI `json_object` | 仅保证“是 JSON”，不保证字段/枚举 | 语法级 JSON | 兼容性最好 | 键漂移/缺字段/错类型；不能当 schema 用 |
| **工具调用（function calling）** | 各模型原生 tools | 模型输出 tool call JSON | 依赖模型遵循 + 服务端校验 | 适合动作选择 | 叙事层不需要工具；开工具=增加攻击面（OWASP LLM03）；建议禁用 |

### 3.2 llama.cpp GBNF / JSON Schema 子集（`[实证]` 来自 grammars/README.md）

- 支持：基础类型、`enum`、`required`、`additionalProperties`（**默认 false**，显式 true 可能产生含换行键）、字符串 `minLength/maxLength`（示例 `maxLength:100`）、整数 `minimum/maximum`、数组 `minItems/maxItems`、`items`、`pattern`（必须以 `^` 开头 `$` 结尾）。
- 已知限制：`properties` 与 `anyOf/oneOf` 不能在同一类型混用；`prefixItems` 损坏（`items` 可用）；`minimum/exclusiveMinimum/maximum/exclusiveMaximum` **只支持 integer 不支持 number**；嵌套 `$ref` 损坏；远端 `$ref` C++ 不支持；`uniqueItems`、`contains`、`$anchor`、`not`、`if/then/else`、`dependentSchemas`、`patternProperties` 不支持；不支持的 feature 会被**静默跳过**（建议用转换器/校验器检查）。
- **schema 不注入 prompt**：`json_schema` 只约束输出，模型看不到 schema；必须在消息 2 里用自然语言/JSON 描述字段、枚举、范围（与 24 章「单一数据源渲染消息 2」一致）；工具调用例外（schema 会注入 prompt，但叙事层不开工具）。
- 对 24 章的适配：所有数值字段用**整数/Q12**（`relation_delta` 整数、`economy_delta` 用 Q12 整数或千分比整数），即可用整数范围约束；字符串长度用 `maxLength` + 解析层 clamp 双保险；枚举用 `enum`（静态动作/参数）或“动态候选集 schema”（≤20 个稳定 ID 直接写进 enum）减少候选外输出；`cited_fact_ids` 用 `items: {type:"string"}` + 本地 `⊆` 校验（不要用 `uniqueItems`）。
- 若未来 schema 复杂到 GBNF 子集不够（如嵌套 `$ref`/联合类型），再评估 `-DLLAMA_LLGUIDANCE=ON` 构建（`Q-LN-04`）；默认不换。

### 3.3 远端 provider 结构化输出差异（2026-12-17 文档）

| Provider | 参数 | 保证 | 关键限制/注意 |
|---|---|---|---|
| **OpenAI** | `response_format:{type:"json_schema", json_schema:{name, strict:true, schema}}`；Responses `text.format` | 严格遵循支持子集 | 支持 string/number/boolean/integer/object/array/enum/anyOf；对象 `additionalProperties:false`；不支持 `allOf`/`not`/`dependent*`/`if-then-else`；微调模型还不支持字符串/数值/数组约束；拒绝/不完整可检测；应用仍需校验业务规则 |
| **Anthropic** | `output_config.format = {type:"json_schema", schema}`（旧 `output_format` 弃用；beta 头不再需要） | 稳定版 structured outputs | 不支持递归 schema、`oneOf`、`not`、与 type/properties 同级 `anyOf`、`minimum/maximum`、`minLength/maxLength`、`additionalProperties!=false`；SDK 会剥离这些约束并写进 description，再用原 schema 校验响应；Rust SDK 用 `schemars`；ZDR：仅 schema 缓存 ≤24h |
| **Gemini** | JSON Schema（文档示例 `response_format={"type":"text","mime_type":"application/json","schema":...}`） | 支持子集 | 忽略 `allOf`；`oneOf` 当 `anyOf`；与 sibling `type` 的 `anyOf/oneOf` 被忽略；建议缩短属性名、去掉数组/数值边界（状态爆炸）；应用层校验 |
| **DeepSeek** | `response_format={"type":"json_object"}` | 仅 JSON 对象，**无 schema** | prompt 必须含 “json” 并给示例；设足 `max_tokens`；非 JSON 输出被替换为空格（可能返回空白）→ 必须处理空内容并重试/模板 |
| **OpenRouter** | Chat `response_format`（json_schema）或 Responses `text.format`；`require_parameters:true` | 取决于被路由的端点 | 需按模型 `supported_parameters` 过滤；`require_parameters` 避免路由到不支持 structured outputs 的端点；不同上游行为可能不同 |
| **Ollama** | `/api/chat` `format`（JSON Schema 或 `"json"`）；OpenAI 兼容 `response_format` | 本地 JSON Schema 约束（实现细节未公开） | **云端不支持 structured outputs**；建议 `temperature=0`；把 schema 写进 prompt 辅助 |
| **vLLM** | `structured_outputs`（`guided_*` 在 v0.12.0 移除）；后端 xgrammar/guidance/outlines | 取决于后端 | 后端使用 Rust 风格 regex；迁移需验证正则/JSON Schema；不是本项目默认本地路径（llama-server 更轻） |

**统一结论**：无论哪家，**服务端结构化输出只是第一道门**；`wb_narrative` 必须保留 `parse_with_repair` → `jsonschema` → `Adjudicator`。远端 schema 应限制在“所有厂商交集”内：对象 + `additionalProperties:false` + 全字段 `required` + 基础类型 + `enum` + 字符串 `maxLength`（远端可能剥离，靠本地校验）+ 整数范围（远端可能剥离，靠本地 clamp），不用递归、`oneOf`、`allOf`、`patternProperties`、`$ref` 嵌套。

### 3.4 与「schema 校验 + 双层钳制」的配合流程（建议写入 24 章 §4.1 前置步骤）

```text
TaskSpec (Rust 类型 / schemars) ──┬─▶ 消息 2：字段/枚举/范围说明（人类可读，单一常量源）
                                  ├─▶ JSON Schema（canonical；schema_hash=blake3）
                                  └─▶ 校验器（jsonschema）+ Adjudicator（同一常量源）
LLM（约束解码：llama-server json_schema / 远端 native）
  → raw（可能含围栏/前后缀/思考文本）
  → parse_with_repair（严格 JSON → JSON5 → 提取首个 JSON 对象；重试 ≤max_parse_retries）
  → schema::validate（jsonschema 0.66.1；核心层 additionalProperties=false）
  → 解析层 normalize/coerce/clamp/fill/unknown_keys → warnings（raw↔sanitized 差分）
  → Adjudicator（只读 WorldView：实体存在、候选 ⊆、冷却/配额、can_start、引擎层二次 clamp、白名单）
  → 接受：NarrativeLog / NarrativeCmd；拒绝：Reject{code,field,hint} → last_rejected ≤3 回灌
  → 仍失败：模板 fallback + NarrativeNotice + 审计（fallback_reason）
```

**draft 校验不通过的 fallback 路径（按失败点分类）**：

| 失败点 | 检出 | 处理 | 是否消耗预算/是否重试 |
|---|---|---|---|
| 超时/连接失败 | `reqwest` timeout / `CancellationToken` / HTTP 错误 | 重试 0–1（429/5xx 退避 ≤2）；否则模板 | 已发请求按实际 token 计费；重试计入 `retry_count` |
| 非 JSON / 截断 | `parse_with_repair` | 解析修复重试 ≤`max_parse_retries`（默认 2）；仍失败→模板 + `ParseFailedFinal` | 重试需重新调用；预算按次扣 |
| JSON 合法但 schema 不符 | `jsonschema` | 同上；`warnings`/`rejected` 记录字段路径 | 同上 |
| schema 过但值越界/枚举非法 | 解析层 clamp + `Adjudicator` | 拒绝或 clamp（按字段策略）；回灌 `last_rejected` | 不重试当前提案（避免死循环）；下一轮上下文带 hint |
| 候选外 ID / 不存在实体 | `Adjudicator` | 拒绝整条（不猜测）；回灌 | 不重试当前提案 |
| 本地服务崩溃/未启动 | supervisor 健康检查/退出码 | 重启 1 次；失败→熔断到模板 + Notice | 不重试请求 |
| 远端 401/403 | HTTP 状态 | 立即熔断（不重试），通知 Key 无效 | — |
| 远端 400（schema 不支持） | HTTP 状态 | 记录 provider 错误；降级模板（不重试同一请求） | — |
| 远端返回空白（DeepSeek） | 空 `content` | 视为解析失败；重试 ≤1；否则模板 | — |

---

## 4. 远程 API 与成本（可选档）

### 4.1 价格表（2026-12-17 抓取；USD / 1M tokens；`[待验证]`）

| 档位 | 模型 | 输入 | 输出 | 备注 |
|---|---|---:|---:|---|
| 极低价 | OpenRouter `deepseek/deepseek-v4.1-flash-1214` | $0.034 | $0.460 | 1M ctx；structured_outputs ✓ |
| 极低价 | OpenRouter `qwen/qwen3.5-9b` | $0.085 | $0.125 | 262K ctx；中文强；structured_outputs ✓ |
| 极低价 | DeepSeek `deepseek-flash` | $0.15（off-peak）/ $0.30（peak） | $0.60 / $1.20 | cache hit $0.003/$0.006；JSON Output（无 schema） |
| 低价 | OpenAI `gpt-6-luna` | $0.10 | $0.50 | cached $0.01 |
| 低价 | OpenAI `gpt-5.4-nano` | $0.20 | $1.25 | cached $0.02 |
| 低价 | Anthropic `Claude Haiku 5.5` | $0.10（≤100K） | $0.50 | cache hit $0.01 |
| 低价 | Gemini `3.1 Flash-Lite` | $0.25 | $1.50 | |
| 低价 | Gemini `3.5 Flash-Lite` | $0.30 | $2.50 | |
| 中档 | OpenAI `gpt-6.1-terra` | $1.00 | $5.00 | cached $0.05 |
| 中档 | Anthropic `Claude Sonnet 5.5` | $2.00 | $10.00 | cache hit $0.10 |
| 中档 | Gemini `3.8 Flash` | $0.75 | $3.75 | |
| 中高档 | OpenAI `gpt-6.2-sol` | $2.00 | $10.00 | |
| 高档 | OpenAI `gpt-6.3-astra` | $8.00 | $40.00 | |
| 高档 | Anthropic `Claude Opus 5.5` | $4.00 | $20.00 | |
| 高档 | Gemini `4 Hydrogen` | $1.50 | $7.50 | |
| 高档 | Gemini `4 Neon` / `4 Carbon` | $3.00 / $4.00 | $15.00 / $20.00 | |

> 价格来自官方定价页/文档抓取（见 `SOURCES.md` §4）；不同批次/缓存/长上下文（OpenAI >272K 输入、Anthropic >100K 提示、Gemini Batch 50%）价格不同；**成本估算表必须带 `as_of` 日期并可在配置中覆盖**，不要把价格写进录制键或 `world_hash`。

### 4.2 一游戏年成本估算（按 24 章 §6.5 的 82 次/年、输入 47.5k、输出 24.6k tokens）

| 档位 | 年成本（USD，`[推算]`） | 说明 |
|---|---:|---|
| 本地 Qwen3.5-0.8B/4B | $0 API + 电费可忽略 | 延迟与硬件是代价 |
| OpenRouter Qwen3.5-9B | ≈ $0.007 | 47.5k×0.085 + 24.6k×0.125 |
| OpenAI gpt-6-luna / Claude Haiku 5.5 | ≈ $0.017 | 47.5k×0.10 + 24.6k×0.50 |
| DeepSeek flash（off-peak） | ≈ $0.022 | 47.5k×0.15 + 24.6k×0.60 |
| Gemini 3.1 Flash-Lite | ≈ $0.049 | 47.5k×0.25 + 24.6k×1.50 |
| OpenAI gpt-6.1-terra | ≈ $0.17 | 47.5k×1 + 24.6k×5 |
| Claude Sonnet 5.5 | ≈ $0.34 | 47.5k×2 + 24.6k×10 |

**结论**：在 24 章的“低频 + 每世界预算 + 六层阀门”设计下，远程 API 的年成本是**分币级到几毛美元级**；成本不是默认关闭的理由，隐私/离线/确定性/质量才是。真正的成本风险是配置错误（概率配成 1.0、每 tick 触发、无预算）——由 `max_calls=400`、`max_tokens=300k`、`max_concurrent_requests=4` 与熔断兜底。`max_cost_micros` 建议保留为可选“护栏”，使用带 `as_of` 的 `pricing.ron` 做近似估算（输入/输出分开计价，缓存价可选），不要做硬性精确计费。

### 4.3 速率 / 超时 / 重试 / 熔断最佳实践

- **超时分层**：`connect_timeout`（2–5 s）< `request_timeout`（任务 `timeout_ms`，本地档另设更宽）；服务端 `t_max_predict_ms` 可作第二道保险（llama-server 支持）；总超时由 `tokio::time::timeout` + `CancellationToken` 强制取消。
- **重试策略**：401/403 立即熔断不重试；400 不重试（schema/参数错）；429/5xx 指数退避 ≤2 次（带 jitter）；超时重试 0–1 次；解析失败走解析修复重试 ≤2（与传输重试分开计数，避免叠加爆炸）。
- **并发**：`Semaphore(max_concurrent_requests=4)`；每 provider 可单独设上限；本地托管默认并发 1–2（单槽 `-np 1` 时服务端串行，客户端信号量防排队过长）。
- **熔断**：连续失败阈值（如 5 次 5xx/超时）→ 打开熔断 60 s → 半开探测；预算超限 → 窗口内熔断；熔断状态进 `NarrativeNotice`/审计，不进 `world_hash`。
- **优先级**：沿用 24 章：`DiplomacyReply` > `StoryExtend`（重大）> `ChronicleSummary` > `NameSuggest` > `PolicyPropose` > `StoryExtend`（小事）；本地单槽时队列等待时间更长，UI 必须显示“生成中/排队中”。
- **超时与本地 CPU**：见 §2.3，本地档必须放宽 `StoryExtend`/`ChronicleSummary`/`LoreRewrite` 的超时，否则 4B CPU 上必然 fallback（fallback 不是错，但会让启用 LLM 的体验退化为模板）。

### 4.4 数据外发 / 隐私 / 合规

- **本地优先**：本地托管模式下提示词/事实/玩家文本不出机器；这是默认推荐的启用方式。
- **远程显式同意**：启用远程 provider 时，UI 必须说明“将发送：事实摘要 + 候选集 + 必要名称 + 玩家外交消息”，不发送存档、路径、账号、机器信息；提供“仅本地/仅模板”选项。
- **最小化**：`redact_names` 用占位符替换专名后再还原（`[推断]`，24 章已列）；对外部请求去掉 `world_id`/`tick` 以外的运营字段；日志截断 `raw ≤2 KiB`；Key 只从环境变量/系统钥匙串读取，不进存档/日志/录制/git。
- **Provider 数据条款**：Anthropic structured outputs 文档标注 ZDR 资格（排除 Covered Models）：提示与输出不存储，仅 JSON schema 缓存至多 24 小时；其他厂商条款不同，启用前由主进程/合规清单核对（与 24 章 O-24-09 一致）。
- **合规标识**：AI 生成文本在 UI 显式标注（24 章已有）；公开部署另加内容过滤/举报；本地单机默认不限制内容但保留“隐藏/重生成”。
- **供应链**：模型权重来自固定 HF 仓库 + 固定 revision/文件哈希；只加载本地校验通过的 GGUF；不自动更新二进制/模型（OWASP LLM04:2026 Supply Chain / LLM05 Data and Model Poisoning）。

---

## 5. 提示注入与安全

### 5.1 OWASP 2026 映射（`[实证]` 页面 2026 版）

| OWASP 2026 项 | 与叙述层的关系 | 24 章已有防线 | 本文补充 |
|---|---|---|---|
| **LLM01:2026 Prompt Injection** | 玩家世界主题、外交消息、Mod 名称/描述、事件标题都是不可信输入；LLM 不区分指令与数据（OWASP 引 NCSC 2025） | 三消息隔离（风格/格式/事实）、候选 `⊆`、schema、`Adjudicator`、`cited_fact_ids ⊆` | 明确“隔离是纵深防御而非边界”：真正边界是**无写权 + 无工具 + 结构化输出 + 确定性裁决 + 回放**；对不可信文本做长度上限、控制字符剥离、分隔符/标注；回归测试加入多语言/Base64/零宽字符注入向量 |
| **LLM03:2026 Excessive Agency** | 若开启 tool calling/函数调用，模型可请求外部动作 | 无写权；`NarrativeCmd` 白名单；`effects_enabled=false` | **禁用 tools/function calling**；请求体不携带 tools；本地 `llama-server` 关闭 webui/MCP proxy；模型只能产出文本/提案 |
| **LLM06:2026 Unbounded Consumption** | 高频触发/重试风暴/超长输出/公共部署共享 Key | 六层阀门、信号量 4、预算 400 次/300k tokens、熔断、超时、`max_tokens` | 本地 CPU 慢导致排队，需队列上限与丢弃策略；`max_parse_retries` 与传输重试分开计数；单请求 `max_tokens` 上限；每玩家配额（多人） |
| **LLM07:2026 Misinformation** | 幻觉文本被当作世界事实 | Fact/Narrative 分层；`cited_fact_ids`；UI 标注“AI 生成文本”；故事不进规则记忆 | 叙事正文渲染时显示“AI 生成/模板生成”来源；`source` 随记录展示；禁止把叙事文本作为后续 LLM 的“事实上下文”（只喂 `Fact` 摘要） |
| **LLM10:2026 Improper Output Handling** | 生成文本进入 UI/日志/终端时的注入与外泄 | 输出仅展示；raw 截断 | **纯文本渲染**：不解析 Markdown/HTML、不自动加载外链图片/iframe/链接预览（OWASP 明示可外泄上下文）、中和 ANSI 转义/控制字符、显示长度上限；日志转义换行/控制字符；导出文本做 CSV 公式注入防护（若导出） |
| **LLM02:2026 Sensitive Information Disclosure** | 上下文误带密钥/路径/账号 | Key 不入日志/存档；数据最小化 | 本地 `--log-disable`；录制不存 Key；错误消息不回显请求头；`redact_names` |
| **LLM04:2026 Supply Chain / LLM05:2026 Data and Model Poisoning** | 下载被替换的 GGUF/二进制；Mod 提供恶意文本 | Mod 只读/脱敏钩子 | 模型文件 blake3 校验；二进制版本固定；不从不可信镜像下载；Mod 文本按不可信输入处理 |

### 5.2 为什么“双 System 隔离”不够，以及结构控制清单

OWASP LLM01:2026 明确指出：LLM 对“指令”和“数据”没有架构级区分，没有类似 SQL 参数化查询的干净隔离；RAG/微调也不能完全消除提示注入。因此 24 章的三消息隔离（风格/人格、格式契约、事实与候选）应定位为**降低概率与便于回归测试**，而不是安全边界。真正的安全边界是：

1. **无工具、无网络回调**：请求不携带 tools/function definitions；不启用本地 webui/MCP proxy；模型不能触发任何外部请求。
2. **只读上下文 + 最小数据**：只发送事实摘要与候选；不发送存档、路径、账号、Key；`include_only_observed_facts` 观察者投影裁剪。
3. **输出永不直接生效**：`Proposal → Adjudicator（纯函数）→ NarrativeLog/NarrativeCmd`；`NarrativeCmd` 白名单闭集；默认 `effects_enabled=false`。
4. **候选集封闭 + 稳定 ID + ≤20**：动态枚举写进 schema（若用约束解码），提交再做 `⊆`；不在候选集的 ID 拒绝而非猜测。
5. **schema + 双层钳制 + 差分 warnings**：解析层与引擎层各自 clamp；核心层 `additionalProperties=false`；扩展层别名/并集/变化率上限（24 章已有）。
6. **输出长度与内容限制**：`max_tokens`、字段 `maxLength`、显示长度；控制字符/ANSI 剥离；纯文本渲染。
7. **离线回放**：录制键 = `blake3(task ‖ schema_version ‖ schema_hash ‖ template_hash ‖ canonical(context) ‖ model_id ‖ params)`；回放不调用 provider；CI 用录制。
8. **审计与可见**：`LLM_CALL` 记录 `prompt_hash/model/params/warnings/fallback_reason/rejected_plans`；玩家可见“AI 生成”标识与失败原因。

### 5.3 Dual LLM 模式与本项目的对应

Simon Willison 的 Dual LLM 模式（2023-04-25）把“能接触特权/工具的 LLM”和“只能接触不可信输入的隔离 LLM”分开。本项目的对应是更强的**确定性隔离**：LLM（无论本地或远程）是“隔离 LLM”，只产出文本/结构化提案；`Adjudicator` 与 `wb_sim` 是“特权侧”，但**不是 LLM**，而是纯函数规则。这避免了“用另一个 LLM 做裁判”的二次注入面；29 的“表演 + 独立裁判”双调用中，裁判仍是 LLM，所以 24 章要求裁判输入必须带世界状态摘要、枚举单源、引擎层二次 clamp——本文补充：裁判输出同样只走 `Adjudicator`，且裁判任务与表演任务串行、共享同一录制/预算/取消语义。

### 5.4 既有项目模式（仅引用蓝图研究稿结论，不重读 repos）

- 28（cultivation）：单次 JSON 提案 + 规则裁决、`can_start` 二次校验、非法计划回灌 `last_rejected`、统一网关 + `test_mode` 失败封闭、零 LLM 背景板——24 章已采纳；本文补充：**不要让“LLM 未返回”变成“静默跳过”**，必须有 `fallback_reason` 与 `NarrativeNotice`。
- 29（phos）：表演/裁判分离、增量契约 + 解析层/引擎层双 clamp——24 章已采纳；本文补充：裁判枚举从代码常量生成，且远端/本地 schema 都限制在交集子集。
- 30（worldbox-llm）：双 System 隔离、`{state, raw, warnings}` 诊断、强度语义化——24 章已采纳；本文补充：其“LLM 即状态转移函数、开放 schema 全量替换”是反面教材，结构化输出不能成为开放 schema 的借口。
- 33（zhulu）：主线程 `Enqueue`（幂等键去重、每局上限、熔断不耗额度、全局串行 worker）→ 后台 HTTP → 主线程 `Pump()` 落库 → 进快照；401/403 立即熔断；候选集 + 确定性笔法；无 Key 模板兜底——24 章已采纳；本文补充：本地托管同样采用“主线程入队 → 后台线程 HTTP → 主线程阶段 1 收割”的两段式，`generation` 丢弃过期结果。

---

## 6. 测试与回放

### 6.1 确定性边界（必须写进 24 章“不承诺什么”）

- **能承诺**：同 seed + 同命令 + 同录制 + 同内容包 → `world_hash` 与 `NarrativeLog` 逐字节相同（12 章 D11 / 24 章 `replay_llm_recorded`）。
- **不能承诺**：删除录制后“同 prompt 重生成逐字节相同”。证据：llama.cpp #32034 显示同一 GGUF、同一 greedy、同机重跑逐位一致，但换 CPU 后端档位/`-ub`/flash attention/repacking/prompt cache/parallel slots 会改变输出；跨机器/跨量化/跨运行时更不可能一致。#34396 进一步显示 KV 量化会静默改变枚举/数值。
- **可选的“尽力一致”**：托管本地模式固定 `-np 1`、`--no-cache-prompt`、F16 KV、固定 `--threads`/`--batch-size`/`--ubatch-size`、固定二进制版本与模型文件哈希、`--reasoning off`、`temperature=0`（或固定 seed）；即便如此，不同 CPU 指令集后端（AVX2 vs AVX-512 vs ARM）仍可能不同，故仅作开发调试用，不作 CI 断言。
- **录制键**：24 章 §5.2 公式已含 `task_name/schema_version/template_hash/context_view/model_id/params`；建议 **加 `schema_hash`**（schema 改字段但忘了 bump `schema_version` 时不会误命中旧录制）并把 `model_id` 规范化（§0.4 第 4 条）；录制行加 `runtime_version`、`model_artifact_hash`、`backend`（不进键、供审计与“为何 miss”诊断）。是否改键公式属于契约变更（见 `Q-LN-05`/`Q-LN-06`），由主进程/R2 裁决；若不改键公式，则把 `schema_hash` 塞进 `model_id` 不合适，建议单独域。
- **录制体积估算**：每行 `raw`（~1–3 KB）+ `parsed`（~0.5–2 KB）+ 元数据 ≈ 2–5 KB；82 次/年 ≈ 0.2–0.4 MB/年；10 年 ≈ 2–4 MB/世界；即使触发 400 次/年上限，约 1–2 MB/年。JSONL 足够，无需引入压缩依赖；段 22 只存索引（24 章已有）。

### 6.2 `test_mode`、MockTransport 与 HTTP mock

- **`MockTransport`（单元测试）**：实现 `Transport` trait，按 `TaskSpec`/`recording_key` 返回脚本化响应（正常 JSON、围栏 JSON、截断 JSON、空内容、越界数值、候选外 ID、超时、429、500、401），断言 `parse_with_repair`/`schema::validate`/`Adjudicator`/`warnings`/`fallback_reason`。`test_mode=true` 时 `MockTransport` 的调用计数必须为 0（走 `test_fallback` 或失败封闭）。
- **HTTP 层 mock**：`wiremock 0.6.5`（异步，适合 tokio/reqwest；MIT/Apache-2.0）或 `httpmock 0.9.0`（同步；MIT）；用于验证真实 `reqwest` 请求体（`response_format`、`seed`、`max_tokens`、`chat_template_kwargs`、headers/API Key 不泄漏）、超时取消、重试退避、429/5xx 处理、`require_parameters` 等。注意 `wiremock 0.6.5` 发布于 2025-08，仍活跃使用（近期下载 45M/90d）；`httpmock` 更新更近（2026-10-20）。
- **本地托管集成测试**：不在 PR CI 跑真实模型；在开发机/夜间可选跑 0.8B Q4：启动 `llama-server` → `/health` → 发 5 个任务 schema → 断言“HTTP 200 + 可解析 + 通过 schema + Adjudicator 接受率 ≥ 阈值”，**不**断言文本逐字节相等。若服务器未安装/未启动，测试应 skip 而非 fail（feature-gated `narrative-local-it`）。
- **golden/属性测试**：`insta`（24 章既有）用于 `parse_with_repair` 向量集、`warnings` 差分、`recording_key` 向量；`proptest` 生成随机 JSON 噪声（前后缀、围栏、注释、截断、Unicode 控制字符）验证不 panic、不吞 raw。
- **`test_mode` 与 `--no-llm`**：24 章已定义；本文补充：`test_mode` 下**也不得启动本地托管进程**（零进程、零端口、零网络）；`--no-llm` 下 `wb_app` 不加载 `narrative-local` 代码路径（feature 关闭时连 supervisor 类型都不编译）。

### 6.3 成本预算门与 dry-run

- `wb_headless narrative-dry-run --year` 应输出：各任务调用次数、输入/输出 token 估算、按 `pricing.ron`（带 `as_of`）的成本估算、熔断触发点；不调用网络。
- 预算门测试：`LLM-T07` 已覆盖预算耗尽；新增“价格表 `as_of` 过期（如超过 180 天）时只告警不阻断（成本是估算）”；`max_cost_micros` 在价格缺失时回退到“只按 tokens 预算”。
- 多世界：预算账本按 `world_id` 隔离；网关共享信号量；取消/丢弃按 `generation`；测试 `concurrency_no_cross_world` 已列。

### 6.4 新增测试建议（`LLM-T25…LLM-T30`）

| ID | 场景 | 断言 |
|---|---|---|
| `LLM-T25` | 本地运行时不可用：未安装二进制 / 启动超时 / `/health` 失败 / 运行中崩溃 | 不阻塞模拟线程；全部任务落 `Template`；`NarrativeNotice::ProviderUnavailable` 恰一条；审计 `fallback_reason=local_unavailable`；无孤儿进程（子进程已 kill） |
| `LLM-T26` | 本地结构化输出：schema 内枚举/候选外 ID/越界整数/缺字段/多余字段 | llama-server `response_format: json_schema` 请求体正确（`additionalProperties:false`、整数边界）；客户端仍拒绝候选外/越界；`rejected` 回灌 ≤3 |
| `LLM-T27` | `--reasoning off` / `enable_thinking:false` 下 Qwen3.5/Gemma 4 输出 | `raw` 不含 `<think>` / Gemma 4 的 think 起始标记泄漏（或按 `reasoning_format` 分离）；解析不受影响；thinking token 不写入 `NarrativeRecord` |
| `LLM-T28` | 远端弱 JSON 模式（DeepSeek `json_object` / 返回空白） | 空内容视为解析失败；重试 ≤1；仍失败→模板 + Notice；不 panic、不静默归零 |
| `LLM-T29` | 录制键/元数据：schema 变更但 `schema_version` 未变；model 文件哈希变化 | `schema_hash` 变化导致 key 变化（若采纳）；`model_id` 变化导致 miss；`ReplayPolicy::Strict` 返回 `ReplayMiss`；`RecordIfMiss` 追加新录制 |
| `LLM-T30` | 可选：托管本地 greedy 重复一致性（开发机） | 同配置两次请求输出逐字节一致（`-np 1 --no-cache-prompt` F16 KV）；不满足则标 `[待验证]` 不阻断 CI；**不得**作为 D11 回放测试的替代 |

---

## 7. 与 Rust 生态集成

### 7.1 依赖建议（全部 2026-12-17 crates.io 实测）

| crate | 版本 | 许可证 | MSRV | 用途 | 备注 |
|---|---|---|---|---|---|
| `schemars` | 1.2.3 | MIT | 1.74 | 从 Rust 类型生成 JSON Schema（单一数据源） | `#[derive(JsonSchema)]`；与 `serde` 类型同源；远端 Anthropic Rust SDK 也用 schemars |
| `jsonschema` | 0.66.1 | MIT | 1.85 | JSON Schema 校验 | 支持 draft 2020-12 等；与 `schemars` 输出配合需固定 draft/配置；校验错误带路径 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | 1.71 | JSON 解析/序列化 | 已在项目依赖 |
| `json5` | 1.3.8 | MIT | — | 宽松 JSON（注释/尾逗号/单引号） | `parse_with_repair` 第二级；解析失败要回退到提取 JSON 片段 |
| `blake3` | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | — | 录制键/prompt_hash/schema_hash/模型哈希 | [X-DT] 已确认白名单需含 CC0-1.0 |
| `tokio` | 1.54.2 | MIT | 1.85 | 异步运行时（`wb_narrative` 专用线程内） | 仅 feature 开启时编译；不进入 `wb_sim` |
| `tokio-util` | 0.7.20 | MIT | 1.85 | `CancellationToken` | 取消在途请求；配合 `select!` |
| `reqwest` | 0.13.5 | MIT OR Apache-2.0 | 1.85 | HTTP 客户端 | `timeout`、`json`、可选 `rustls-tls`/`native-tls`；本地 loopback 不需 TLS，但远程需要；建议默认 `rustls-tls` 减少系统依赖 `[待验证]` |
| `wiremock` | 0.6.5（dev） | MIT/Apache-2.0 | — | HTTP 层 mock | 异步；近期下载高 |
| `httpmock` | 0.9.0（dev 备选） | MIT | 1.88 | 同步 HTTP mock | 若测试不用 tokio |
| `insta` / `proptest` | 见 [X-DT] | Apache-2.0 / MIT OR Apache-2.0 | — | golden/属性测试 | 已在测试工具链 |
| `async-openai` | 0.43.0（可选） | MIT | 1.75 | OpenAI 兼容客户端 | 若不想手写；但只覆盖 OpenAI 风格，Anthropic 需另写；~200 行 `reqwest` 自写更可控 |
| `genai` | 0.7.7（可选） | MIT OR Apache-2.0 | — | 多厂商客户端 | 备选；需评估其结构化输出/超时/取消能力 |
| `rig-core` | 0.47.2（不采用） | MIT | 1.97.1 | Agent/RAG 框架 | 过重、MSRV 高、与 `wb_narrative` 轻量边界不符 |
| `ollama-rs` | 0.3.7（不采用） | non-standard | — | Ollama 客户端 | 许可证字段非标准；用 OpenAI 兼容 HTTP 替代 |

> 所有新增依赖仅挂在 `wb_narrative` 的 `narrative` feature 下；`wb_sim`/`wb_world`/`wb_save` 的依赖图不变（24 章 INV-24-02 / `cargo tree` 门禁）。`reqwest` 的 TLS 后端与 `cargo-deny` 白名单需在实现前核对（`ring`/`aws-lc-rs` 等传递依赖许可证）；若只做本地端点，可用 feature 拆出 `narrative-local`（无 TLS）与 `narrative-remote`（TLS），减小依赖面 `[推断]`。

### 7.2 架构：`wb_narrative` 线程 + tokio + Transport trait

```rust
// 概念签名（不改变 24 章既有类型；仅示意边界）
pub trait Transport: Send + Sync + 'static {
    fn send(&self, req: TransportRequest, cancel: CancellationToken)
        -> impl std::future::Future<Output = Result<TransportResponse, TransportError>> + Send;
}
pub struct TransportRequest {
    pub task: LlmTaskKind,
    pub model_id: String,          // "local:llama.cpp/v1.2.0/Qwen3.5-0.8B/Q4_0/<blake3>"
    pub messages: [ChatMessage; 3],// 1 风格/人格（可含玩家文本） 2 格式契约 3 事实+候选
    pub schema: Option<serde_json::Value>, // canonical JSON Schema
    pub params: GenerationParams,  // temperature, top_p, max_tokens, seed, reasoning=false
    pub timeout: Duration,
}
pub struct TransportResponse {
    pub raw: String,
    pub prompt_tokens: Option<u32>,
    pub completion_tokens: Option<u32>,
    pub finish_reason: Option<String>,
    pub latency_ms: u64,
    pub provider_meta: ProviderMeta, // runtime_version, backend, model_artifact_hash
}
```

- **两种实现**：`OpenAiCompatTransport`（`reqwest`；覆盖 llama-server、Ollama `/v1`、vLLM、OpenRouter、DeepSeek、OpenAI）与 `AnthropicTransport`（`output_config.format`）；`MockTransport`/`ReplayTransport`/`TemplateTransport` 在网关内组合（24 章已有 `ReplayPolicy`/`test_mode`）。
- **请求体**：`openai_compatible` 发送 `{model, messages, temperature, top_p, max_tokens, seed, response_format: {type:"json_schema", json_schema:{name, strict:true, schema}}, chat_template_kwargs: {enable_thinking:false}}`；**不发送 `tools`**；`stream=true` 仅用于 `DiplomacyReply`（若启用），流式片段不进 `NarrativeLog` 完整槽，超时标记不完整（24 章 LLM-T15）。
- **响应解析**：`choices[0].message.content`（llama-server 可能把思考放 `reasoning_content`，`content` 仅最终答案；仍以 `--reasoning off` 为主）；检查 `finish_reason`（`length` 视为截断→解析失败）；记录 `usage` token 数。
- **Anthropic 适配**：`messages` 用 system 参数 + user 消息（注意三消息结构映射：system 可含风格与格式契约？为保持双 System 隔离，Anthropic 的 `system` 可传两块文本，或把格式契约放 user 消息的独立块并标注；需在实现时确保玩家文本与格式契约不在同一文本块 `[待验证]`）；`output_config.format` 传 schema；处理 `stop_reason` 与拒绝。
- **本地 supervisor**：放在 `wb_app`/`wb_headless`（依赖 `tokio::process`），或 `wb_narrative::local` feature 内；不进入 `wb_sim`。`wb_narrative` 只拿 `base_url + api_key + model_id`。

### 7.3 与 Bevy 线程模型

- 沿用 [X-DT] 核实的 **Bevy 0.20.1**（2026-10-28，MSRV 1.97.1）；`wb_narrative` 不依赖 `bevy_*`（24 章约束）。
- 模拟线程（独占 `World`）在 `Phase::Command` 非阻塞 `try_recv` 收割 `NarrativeProposal`；`wb_narrative` 后台线程拥有一个 tokio runtime（`Builder::new_multi_thread().worker_threads(2).enable_all()` 或 current-thread + 阻塞 HTTP 线程池；推荐 multi-thread 小规模），通过 `std::sync::mpsc` 或 `crossbeam-channel` 与模拟线程通信；**不要**在模拟线程调用 `blocking_recv`。
- UI（Bevy）只读 `NarrativeLog` 快照/事件，渲染“生成中”占位与“AI 生成”标识；不要用 `bevy_tasks` 做网络 IO（避免与主线程调度耦合）；本地 supervisor 进程的生命周期挂在 `wb_app` 的 `AppExit`/世界切换事件上。
- 取消：`CancellationToken` 存于任务表（`HashMap<TaskKey, CancellationToken>`）；世界读档/卸载/撤销时 `cancel_all()` + `generation += 1`；`reqwest` future 被 drop 即取消连接；本地 `llama-server` 继续生成的问题：请求取消后服务端可能仍占用槽位，需在托管模式设 `-np 1` 并可选调用 `/slots/{id}?action=erase` 或直接重启/忽略（24 章只需丢弃结果；资源层面本地单用户可接受）`[待验证]`。

### 7.4 超时、取消与错误类型

- `tokio::time::timeout(task.timeout_ms, transport.send(...))`；外层再包 `tokio::select! { _ = cancel.cancelled() => ..., res = fut => ... }`；`reqwest::ClientBuilder::connect_timeout(5s)` + 每请求 `.timeout(...)`。
- 错误分类枚举（与 24 章失败矩阵对齐）：`Timeout`、`Cancelled`、`Transport(StatusCode/Network)`、`ParseFailed`、`SchemaInvalid`、`AdjudicatedReject`、`BudgetExhausted`、`ProviderUnavailable`、`ReplayMiss`、`TestModeUnsupported`、`LocalRuntimeFailed`。每个错误带 `fallback_reason` 字符串写入审计。
- 不要 `panic!`/`unwrap()` 在 provider 响应解析路径；`raw` 永远保留（截断仅用于日志，录制保留完整或按配置上限）。

---

## 8. 对 24 章 / R-MM §4 的修改建议与开放问题

### 8.1 修改建议 `LN-01…LN-22`

| 编号 | 目标位置 | 建议（改什么） | 优先级 | 依据 |
|---|---|---|---|---|
| `LN-01` | 24 章 §0/§6.6；R-MM §4.6.4 | 明确「本地优先、远程可选、都默认关闭」：`narrative.provider=none` 默认；`local` = 托管 `llama-server`（OpenAI 兼容 HTTP）；`openai_compatible` 覆盖远程与用户自管 Ollama；`anthropic` 单独适配；无 Key 模板 fallback | Must | §0.1、§1.2、§4 |
| `LN-02` | 24 章 §2.1/§2.2；02 依赖 | 本地运行时选型写入 ADR/接口：`llama.cpp v1.2.0 llama-server` 独立进程；`wb_narrative` 不依赖 `llama-cpp-2`/C++/clang；仅依赖 `reqwest`；Windows 用预编译二进制 | Must | §1.2–§1.3；`llama-cpp-2` README 自述 unsafe/需 clang |
| `LN-03` | 24 章 §6.6/§11；17 章参考资料 | 记录备选与不采用：Ollama v0.40.23（用户自管端点，云端不支持 structured outputs）；mistral.rs v0.9.5（GitHub）vs crates.io 0.8.1 差异；candle/ort 定位；rustformers 已归档；不引入 `ollama-rs`（许可证 non-standard） | Should | §1.4；`SOURCES.md` §1/§6 |
| `LN-04` | 24 章新增 §2.4（或 §6.8）「本地模型档位」 | 默认建议：Fast=`Qwen3.5-0.8B`（Q4_0/Q4_K_M，Apache-2.0，中文/201 语言，0.8B 默认 non-thinking）；Normal=`Qwen3.5-4B`（Q4_K_M 3.03 GB）；备选 Gemma 4 E2B/E4B（Apache-2.0，3.35/5.15 GB）、Ministral 3 3B（2.15 GB）；不默认 Llama 3.2（非 OSI 许可/无中文）、Phi-4-mini（英文为主）、SmolLM3（无中文） | Must | §2.1、§2.4 |
| `LN-05` | 24 章 §6.2/§6.6；配置模板 | 本地资源参数：`--ctx-size 4096` 必须显式设置；`--no-mmproj`；F16 KV；Q4_K_M 默认；权重不随包分发；模型文件 blake3 校验；许可证提示；不自动下载/升级 | Must | §2.2、§6.1 |
| `LN-06` | 24 章 §6.2/§6.4 | 本地延迟与超时 profile：CPU 实测 9B 2.84 tok/s → 4B 约 4–6 tok/s `[推断]`；本地档 `StoryExtend` 30–60 s、`ChronicleSummary` 60–90 s、`LoreRewrite` 120 s/job；纯 CPU 用户 Normal 档可降 2B；`max_tokens` 不放大；UI“生成中/排队中” | Must | §2.3；`[推断]` 需实测 |
| `LN-07` | 24 章 §2.2/§6.4；`wb_app` 实现说明 | 本地 supervisor：loopback + 临时端口 + 随机 `--api-key` + `--no-webui` + `--offline` + `--no-cache-prompt` + `-np 1` + `--reasoning off` + `/health` 就绪 + `kill_on_drop` + 崩溃重启 ≤1 + 失败落模板 + Notice；stderr 截断 ≤2 KiB；日志不落 prompt/Key | Must | §1.5、§6.1 |
| `LN-08` | 24 章 §4.1/§4.4；schema 生成 | 结构化输出实现：`TaskSpec` 用 `schemars 1.2.3`（或手写常量）生成 JSON Schema；发送 `response_format: json_schema`（llama-server）或厂商原生；schema 限制在交集子集（`additionalProperties:false`、全字段 required、整数/Q12 数值、enum、字符串 maxLength）；GBNF 不支持 `number` 范围/嵌套 `$ref`/`anyOf+properties`/`uniqueItems`；schema 不注入 prompt，消息 2 仍由同一常量源渲染 | Must | §3.2–§3.4 |
| `LN-09` | 24 章 §4.1/§4.3 | 动态候选枚举：≤20 稳定 ID 可直接写入 schema `enum`（选择型任务）减少候选外输出；仍保留 `⊆` 校验 + 候选外拒绝 + `last_rejected` 回灌；静态动作/参数枚举与校验共用 `const`（24 章 INV-24-08 已有） | Should | §3.2、§3.4 |
| `LN-10` | 24 章 §3/§4/§6.6 | thinking 默认关闭：`chat_template_kwargs: {"enable_thinking": false}`（Qwen3.5）/ `--reasoning off` / `--reasoning-budget 0`（Gemma 4 用其系统提示 think 标记开启）；若开启则独立 token 预算、`reasoning_format` 分离、绝不写入 `NarrativeRecord`；作为 `TaskSpec` 参数入录制键 | Must | §2.4、§3.2 |
| `LN-11` | 24 章 §6.6；R-MM §4.6.4 | 远程适配差异表：OpenAI `json_schema`+`strict:true`；Anthropic `output_config.format`（无 oneOf/递归/数值长度约束，SDK 剥离并校验）；Gemini 忽略 `allOf`/`oneOf`≈`anyOf`/去边界；DeepSeek 仅 `json_object`+prompt 含 “json”+可能空白；OpenRouter `require_parameters:true`；所有响应仍走统一 `parse_with_repair`+schema+Adjudicator | Must | §3.3、§3.4 |
| `LN-12` | 24 章 §6.3/§6.5；R-MM §4.6 | 成本：新增带 `as_of` 的 `pricing.ron`（示例：gpt-6-luna $0.10/$0.50、Claude Haiku 5.5 $0.10/$0.50、DeepSeek flash $0.15–0.30/$0.60–1.20、Gemini 3.1 Flash-Lite $0.25/$1.50、Qwen3.5-9B OR $0.085/$0.125）；72k tokens/年 → $0.007–0.35/年；`max_cost_micros` 仅作可选护栏，主预算仍是 calls/tokens；价格不进入录制键/`world_hash` | Should | §4.1–§4.2 |
| `LN-13` | 24 章 §5.2/§5.3；R-MM §4.5.2 | 录制键补强：`model_id` 规范化为 `local:llama.cpp/<ver>/<repo>/<quant>/<artifact_blake3>` 或 `openai:<model>`；`params` 固定含 `temperature/top_p/max_tokens/seed/reasoning=false`；建议加入 `schema_hash = blake3(canonical schema)` 域；录制行新增 `runtime_version`、`model_artifact_hash`、`backend`（非键元数据） | Should | §0.4、§6.1 |
| `LN-14` | 24 章 §5.1/§5.4/§9；R-MM §4.5 | 明确确定性边界：只承诺“录制回放逐字节一致”（D11）；不承诺重生成一致；本地托管固定 `-np 1 --no-cache-prompt` F16 KV 固定 threads/ubatch；跨后端/跨量化不可复现；CI 用录制不跑真实模型；开发机可选 smoke test 只断言 schema/裁决通过率 | Must | §6.1 |
| `LN-15` | 24 章 §9；R-MM §4.8 | 测试补充：`LLM-T25` 本地不可用/崩溃→模板+Notice+无孤儿进程；`LLM-T26` 本地结构化输出拒绝候选外/越界；`LLM-T27` thinking 不泄漏；`LLM-T28` DeepSeek 空白/弱 JSON；`LLM-T29` schema_hash/model 变化→ReplayMiss；`LLM-T30` 可选 greedy 一致性（开发机） | Should | §6.2–§6.4 |
| `LN-16` | 24 章 §7；R-MM §4.7 | 安全映射 OWASP 2026：LLM01 注入（隔离是纵深防御不是边界）、LLM03 过度代理（禁用 tools/function calling、关 webui/MCP proxy）、LLM06 无界消耗、LLM07 错误信息（AI 标注/引用）、LLM10 不当输出处理（纯文本渲染、不自动加载外链、ANSI/控制字符中和、导出 CSV 防公式注入） | Must | §5.1–§5.2 |
| `LN-17` | 24 章 §7.4/§7.8 | 数据最小化与合规：本地默认不出机；远程显式同意并说明发送内容；`redact_names`；Anthropic structured outputs ZDR 说明（仅 schema 缓存 ≤24h）；Key 不入日志/录制/存档；本地 `--log-disable`；模型/二进制供应链固定来源+哈希 | Should | §4.4、§5.1 |
| `LN-18` | 24 章 §6.6 配置表；R-MM §4.6.4 | 新增配置：`narrative.local.{runtime,binary_path,model_path,model_hash,ctx_size,threads,gpu_layers,port,auto_start,startup_timeout_ms,no_mmproj,kv_cache_type,extra_args}`、`narrative.reasoning`（默认 `off`）、`narrative.pricing_file`、`narrative.remote_consent`（默认 `false`）；`model_fast`/`model_normal` 示例带 `model_id` 格式 | Must | §1.5、§6.1、§7.2 |
| `LN-19` | 24 章 §6.2 任务预算表 | 增加“本地 CPU 档”超时列（或 `timeout_profile = remote / local`）；本地并发建议 1–2；本地单槽队列等待可见；本地档不放大 `max_tokens`；重试策略：本地超时重试 0–1 | Should | §2.3、§4.3 |
| `LN-20` | 24 章 §11；02/17 依赖 | Rust 依赖清单：`schemars 1.2.3`、`jsonschema 0.66.1`、`serde_json 1.0.157`、`json5 1.3.8`、`blake3 1.8.9`、`tokio 1.54.2`、`tokio-util 0.7.20`、`reqwest 0.13.5`；dev：`wiremock 0.6.5`/`httpmock 0.9.0`、`insta`/`proptest`；不引入 `rig-core`/`ollama-rs`；可选 `async-openai`/`genai`；feature 分层 `narrative-local`（无 TLS）与 `narrative-remote`（TLS） | Should | §7.1 |
| `LN-21` | 24 章 §14 开放问题；R-MM §4.5.5 | 关闭/更新开放问题：O-24-06（传输选型）→ `reqwest 0.13.5` + `tokio 1.54.2` + `tokio-util 0.7.20`；O-24-07（params 规范化）→ 固定参数集合与十进制字符串；新增 O-24-13 本地运行时/模型、O-24-14 模型许可证与分发、O-24-15 价格表维护 | Should | §7、§8.2 |
| `LN-22` | R-MM §4.2.2/§4.3/§4.6.2/§4.7/§4.8 | R-MM 死路径/失败矩阵补充：嵌入 `llama-cpp-2`（clang/unsafe/semver 风险）；thinking token 膨胀；KV 量化静默破坏枚举；`json_object` 误当 schema；DeepSeek 空白；本地服务未启动/崩溃；输出渲染外链/ANSI；对应 §4.3 图加“本地 supervisor 子进程”虚线框 | Should | §1–§6 |

### 8.2 开放问题 `Q-LN-01…Q-LN-14`

| 编号 | 问题 | 选项/建议 | 影响 | 状态 |
|---|---|---|---|---|
| `Q-LN-01` | 本地运行时由谁提供：启动器托管 `llama-server`，还是只支持用户自管端点？ | 建议：两者都支持——`provider=local` 可 `auto_start=true`（托管）或 `base_url` 指向用户自管 Ollama/llama-server；**不自动下载模型**（用户确认后才下载） | 24 章 §2.4/§6.8、`wb_app` 实现 | 待主进程裁决 |
| `Q-LN-02` | 本地默认模型最终选型与档位（Qwen3.5-0.8B/2B/4B vs Gemma 4 E2B/E4B vs Ministral 3 3B） | 建议：Fast=Qwen3.5-0.8B，Normal=Qwen3.5-4B（中文优先）；在开发机 i7-12700H 上实测 0.8B/2B/4B Q4 的 tok/s、schema 通过率、中文质量后再冻结 | `model_fast`/`model_normal`、超时表 | 待实测 |
| `Q-LN-03` | 模型权重分发与许可证提示 | 建议：不随包分发；提供下载清单（repo/revision/文件名/blake3/size/license）；Qwen3.5/Gemma4/Ministral 为 Apache-2.0；Llama 3.2 为非 OSI 许可不作默认；UI 首次启用展示许可证 | 合规/安装体验 | 待主进程裁决 |
| `Q-LN-04` | 是否启用 llguidance 后端（`-DLLAMA_LLGUIDANCE=ON`）替代 GBNF | 建议：默认 GBNF（官方二进制直接可用）；仅当 schema 子集受限（嵌套 `$ref`/联合类型）且需要复杂 schema 时再评估自定义构建 | 本地二进制分发 | 待验证 |
| `Q-LN-05` | `schema_hash` 是否纳入 `recording_key` | 建议：纳入（防“改了 schema 忘了 bump 版本”）；`schema_version` 保留用于迁移；若 R0/12 章认为改键公式成本高，则在 `model_id` 外单列 `schema_hash` 域 | 录制键契约（12/24） | 待主进程/R2 |
| `Q-LN-06` | `model_id` 是否包含模型文件哈希与运行时版本 | 建议：包含（量化/模型/运行时变更即 miss，避免错误复用录制）；开发用 `RecordIfMiss` 自动补录 | 录制兼容性 | 待裁决 |
| `Q-LN-07` | 本地/远程超时默认值是否分 profile | 建议：`timeout_profile=local` 放宽（§LN-06/LN-19）；远程保持 24 章默认 20/30/45/60 s | 任务预算表 | 待裁决 |
| `Q-LN-08` | 远程 provider 是否需要显式同意与发送内容预览 | 建议：默认关闭；首次启用弹窗列出“将发送的字段”，保存 `remote_consent=true`；不发送存档/路径/账号 | 隐私/合规 | 待主进程裁决 |
| `Q-LN-09` | 成本预算：是否强制 `max_cost_micros`？ | 建议：主预算 calls/tokens；`max_cost_micros` 仅可选，依赖 `pricing.ron`（带 `as_of`，过期告警不阻断） | 24 章 §6.3/§6.6 | 待裁决 |
| `Q-LN-10` | 本地单机内容审核与 AI 标识 | 建议：单机默认不限制内容，但强制“AI 生成/模板生成”标识；公开部署加过滤/举报；与 24 章 O-24-09 合并 | 合规 | 待主进程裁决 |
| `Q-LN-11` | 是否官方支持 Ollama 作为本地端点 | 建议：支持（`openai_compatible` + `base_url=http://127.0.0.1:11434/v1`）；不引入 `ollama-rs`；文档注明 Ollama 云端不支持 structured outputs | 24 章 §6.6、用户指引 | 待裁决 |
| `Q-LN-12` | 托管模式是否强制 `-np 1 --no-cache-prompt` 与 F16 KV | 建议：强制（低频场景性能损失可忽略，换取重复一致性与枚举/ID 保真）；允许高级用户覆盖但录制元数据记录 | 本地确定性/吞吐 | 待裁决 |
| `Q-LN-13` | CI 是否跑真实本地模型 smoke test | 建议：PR CI 不跑（用录制/Mock）；夜间或开发机可选跑 0.8B，只断言 schema/裁决通过率，不断言文本逐字节相等；feature-gated | 测试策略/成本 | 待裁决 |
| `Q-LN-14` | 所有任务默认关闭 thinking 是否足够，还是提供 per-task `reasoning` | 建议：默认 `off`；`TaskSpec.reasoning: bool=false`；若某任务开启，独立 `max_thinking_tokens` 与超时，且 thinking 永不入 `NarrativeRecord` | 质量/延迟/预算 | 待裁决 |

### 8.3 新增夹具与命令（建议）

- `fixtures/llm/schemas/*.json`：由 `schemars` 从 Rust 类型生成的 golden schema（与 `TaskSpec` 单测比对，防止手写漂移）。
- `fixtures/llm/recordings/local_*_sample.jsonl`：录制/回放夹具（可手写，不依赖真实模型）；包含 `schema_hash`/`runtime_version`/`model_artifact_hash` 示例行。
- `fixtures/llm/pricing_2026-12-17.ron`：带 `as_of` 的价格表快照（仅测试/估算用）。
- 命令：`wb_headless narrative-dry-run --year --pricing fixtures/llm/pricing_2026-12-17.ron`；`wb_headless replay --llm-replay strict`（既有）；`wb_app --enable-narrative --provider local --local-auto-start`（实现期可选）。

### 8.4 对 R-MM §4 的最小改动点

1. §4.2.1 可抄模式表：新增一行「llama-server 独立进程 + OpenAI 兼容 + JSON Schema 约束解码 + supervisor 降级」（来源：本文 §1/§3）。
2. §4.2.2 死路径表：新增「嵌入 llama-cpp-2 / C++ 构建与 unsafe」「thinking token 膨胀」「KV 量化静默破坏枚举」「`json_object` 误当 schema」「DeepSeek 空白响应」「输出渲染外链/ANSI」。
3. §4.3 架构图：在 `wb_narrative` 后台线程下方加「可选：本地 supervisor 子进程 `llama-server`（127.0.0.1，随机 Key，/health）」虚线框；明确其不在 `wb_sim` 线程。
4. §4.6.4 配置表：`narrative.provider` 增加 `local`（托管/自管）、`narrative.local.*`、`narrative.reasoning`、`narrative.pricing_file`、`narrative.remote_consent`。
5. §4.8 测试表：追加 `LLM-T25…LLM-T30`（或标注并入 24 章 §9）；§4.5.2 录制键说明加 `schema_hash` 讨论（指向 `Q-LN-05`）。

---

## 9. 读完必须能回答（自检）

1. 为什么本地推理首选 `llama-server` 独立进程而不是 `llama-cpp-2`/mistral.rs/candle/ort 嵌入？各自的构建、安全、崩溃隔离与许可证代价是什么？
2. Qwen3.5-0.8B/2B/4B、Gemma 4 E2B/E4B、Ministral 3 3B 的体积、许可证、上下文、中文与 thinking 行为差异？为什么 Llama 3.2/Phi-4-mini/SmolLM3 不作默认？
3. 本地 CPU 上 4B/2B/0.8B 的延迟量级如何影响 24 章超时与任务预算？为什么必须显式 `--ctx-size 4096` 与 `--no-mmproj`？
4. llama.cpp GBNF 支持/不支持哪些 JSON Schema 特性？为什么“schema 不注入 prompt”意味着消息 2 仍要由单一常量源渲染？`schema` 校验与 `Adjudicator` 各防什么？
5. 为什么“同配置 greedy 重跑一致”不等于“可复现”？`#32034` 与 `#34396` 分别说明什么？录制键为什么必须包含模型/量化/运行时/schema 信息？
6. OpenAI / Anthropic / Gemini / DeepSeek / OpenRouter 的结构化输出差异与限制？DeepSeek 为什么只能当弱 JSON 模式？
7. 按 24 章 §6.5 的调用量，远程 API 年成本是多少？为什么默认关闭的理由不是省钱？
8. OWASP 2026 的 LLM01/03/06/07/10 分别对应叙述层的哪些防线？为什么双 System 隔离不够？UI 渲染叙事文本还要防什么？
9. `test_mode`、`MockTransport`、`wiremock`、`replay strict` 各自负责哪一层？哪些测试绝不能依赖真实模型？
10. `wb_narrative` 的 tokio runtime、Transport trait、取消/超时、Bevy 线程边界如何设计？新增依赖的许可证与 feature 分层是什么？
