# ext-research-llm-narrative-local 摘要（2026-12-17）

正文 11,350 汉字，LN-01…22、Q-LN-01…14；来源 `web_refs/ext-llm/SOURCES.md`。

- 选型：本地优先/远程可选/都默认关。`provider=local` 走 OpenAI 兼容 HTTP；可选托管 spawn llama.cpp v1.2.0 `llama-server`（Windows 原生包；`--no-webui --offline --no-cache-prompt -np 1 --reasoning off --api-key`+`/health`+`kill_on_drop`），失败落模板+Notice。不嵌入 llama-cpp-2（需 clang、自述 unsafe/UB）；rustformers 已归档；candle/ort 非开箱服务；Ollama 仅作自管端点（云端不支持 structured outputs），不引 ollama-rs（许可证非标准）。
- 模型：Fast=Qwen3.5-0.8B（Apache-2.0，0.87B，201 语言，Q4_0 0.56 GB，默认 non-thinking）；Normal=Qwen3.5-4B（Q4_K_M 3.03 GB）；备选 Gemma 4 E2B/E4B（Apache-2.0，3.35/5.15 GB）、Ministral 3 3B（2.15 GB）。不默认 Llama 3.2（非 OSI、无中文）、Phi-4-mini、SmolLM3。CPU 实测 9B Q4 2.84 tok/s（i7-10850H，#31381）→4B 约 4–6、2B 8–12、0.8B 15–25 tok/s `[推断]`；本地档放宽超时/降档，显式 `--ctx-size 4096`、`--no-mmproj`、F16 KV。
- 结构化输出：llama-server `response_format: json_schema`（GBNF；enum/additionalProperties:false/整数范围/字符串 maxLength；不支持 number 范围、嵌套 $ref、properties+anyOf、uniqueItems；schema 不注入 prompt）。厂商：OpenAI strict json_schema；Anthropic `output_config.format`（无 oneOf/递归/数值长度约束）；Gemini 忽略 allOf、oneOf≈anyOf；DeepSeek 仅 json_object（prompt 含 “json”，可能空白）；OpenRouter `require_parameters:true`。约束解码只保语法，仍须 schemars 1.2.3→jsonschema 0.66.1→解析层 clamp→Adjudicator→重试≤2→模板。
- 成本：72k tokens/游戏年 → 便宜档约 $0.007–0.022/年，中档 $0.05–0.35/年；默认关是隐私/离线/确定性而非省钱；价格表带 as_of，不入键/哈希。
- 确定性/安全：同配置 greedy 逐位一致，但换后端/-ub/slots/prompt cache 会变（#32034）；KV q4/q8 静默破坏枚举/ID（#34396）→只承诺录制回放（D11）；建议录制键加 schema_hash、model_id 含运行时/量化/模型哈希。OWASP 2026 映射：禁 tools、纯文本渲染（不加载外链、中和 ANSI）、预算熔断、AI 标识。
- Rust/测试：tokio 1.54.2、reqwest 0.13.5、tokio-util 0.7.20、json5 1.3.8、blake3 1.8.9；dev wiremock 0.6.5/httpmock 0.9.0。新增 LLM-T25…T30。
- 最优先：LN-01/02/04/07/08/10/14/16/18；R-MM §4.2.2/§4.3/§4.6.4/§4.8 同步。
