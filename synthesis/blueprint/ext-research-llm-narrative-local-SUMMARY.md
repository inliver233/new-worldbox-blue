# ext-research-llm-narrative-local 摘要（2026-12-17）

正文 11,350 汉字，LN-01…22、Q-LN-01…14；来源 `web_refs/ext-llm/SOURCES.md`。

- 选型：本地优先/远程可选/都默认关。`provider=local` 走 OpenAI 兼容 HTTP；可选托管 llama.cpp v1.2.0 `llama-server`（离线/关缓存/单槽/关思考/鉴权/健康检查），失败落模板+Notice。不嵌入 llama-cpp-2（需 clang/unsafe）；rustformers 已归档；Ollama 仅自管端点，不引 ollama-rs（许可证非标准）。
- 模型：Fast=Qwen3.5-0.8B（Apache-2.0，Q4_0 0.56 GB，201 语言）；Normal=Qwen3.5-4B（Q4_K_M 3.03 GB）；备选 Gemma 4 E2B/E4B（3.35/5.15 GB）、Ministral 3 3B（2.15 GB）。Llama 3.2 非 OSI 且无中文，不默认。CPU 9B Q4 实测 2.84 tok/s（#31381）→4B 约 4–6、0.8B 15–25 tok/s `[推断]`；本地档放宽超时，显式 `--ctx-size 4096`、`--no-mmproj`、F16 KV。
- 结构化输出：llama-server `json_schema`（GBNF 子集；schema 不注入 prompt）；OpenAI strict json_schema、Anthropic `output_config.format`（无 oneOf/递归/数值长度约束）、Gemini 忽略 allOf、DeepSeek 仅 json_object（可能空白）、OpenRouter `require_parameters:true`。约束解码只保语法，仍须 schemars→jsonschema→clamp→Adjudicator→重试≤2→模板。
- 成本：72k tokens/游戏年→便宜档约 $0.007–0.022/年，中档 $0.05–0.35/年；默认关是隐私/离线/确定性而非省钱。
- 确定性/安全：同配置 greedy 一致，但换后端/-ub/slots/prompt cache 会变（#32034）；KV q4/q8 静默破坏枚举/ID（#34396）→只承诺录制回放（D11）；建议键加 schema_hash、model_id 含运行时/量化/模型哈希。OWASP 2026：禁 tools、纯文本渲染、预算熔断、AI 标识。
- Rust/测试：tokio/reqwest/tokio-util/json5/blake3；dev wiremock/httpmock；新增 LLM-T25…T30。优先 LN-01/02/04/07/08/10/14/16/18 与 R-MM §4 同步。
