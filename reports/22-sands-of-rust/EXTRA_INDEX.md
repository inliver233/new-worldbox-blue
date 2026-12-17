# 22-sands-of-rust 额外文档索引（EXTRA_INDEX）

> 登记 `reports/22-sands-of-rust/` 下除主交付物 `REPORT.md`、`SUMMARY.md` 之外的全部文档。“字数”统一按中文字符（CJK 汉字）计；路径均为相对 `reports/22-sands-of-rust/` 的路径。

| 相对路径 | 一句话内容 | 字数（汉字） | 行数 |
|---|---|---|---|
| `READING_LOG.md` | 逐文件精读台账：覆盖 19 个全文精读文件 + 4 个生成物，列明阅读方式、子系统、精华要点、锚点与未读文件原因 | 1021 | 34 |
| `ESSENCE.md` | 精华提炼卡（10 条）：BCA 块规则、四相位步进网格、规则纹理化、`(idx+0.5)/n` 一值两用、模拟/显示解耦、乒乓 FBO、画笔 uniform 注入、CPU 参考实现、枚举驱动 UI、WebGL1 约束与重访 | 3188 | 149 |
| `APPENDIX.md` | 技术附录（A–L）：数据结构字段表、常量参数表、算法伪代码/公式、端到端调用链、63 条证据锚点索引、术语速查、未验证项、18 条规则全表、CPU 参考伪代码、自研接入路线图、合规复现提示、语义自检摘记 | 4498 | 493 |
| `notes/implemented/architecture/2026-12-17-gpu-block-cellular-automata-stepping-grid.md` | Agent Note（implemented/architecture）：采用块元胞自动机 + 四相位步进网格在 GPU 片元着色器并行更新落沙场；含备选（顺序 CA、分段并行、WebGL2/WebGPU）与代价 | 776 | 40 |
| `notes/implemented/architecture/2026-12-17-state-rules-float-texture-ping-pong.md` | Agent Note（implemented/architecture）：场状态与规则表以 RGBA FLOAT 纹理表示并采用 `state_fb`/`temp_fb` 双缓冲乒乓；含纹理布局契约与备选 | 623 | 45 |
| `notes/implemented/testing/2026-12-17-cpu-reference-field-for-shader-parity.md` | Agent Note（implemented/testing）：用 `#[cfg(test)]` CPU 参考实现与 5 个单测校准 GPU 着色器，并记录两相位/四相位漂移 | 487 | 35 |
| `notes/rejected/architecture/2026-12-17-wasm-segment-parallel-falling-sands.md` | Agent Note（rejected/architecture）：被否路线——在 WASM 中以场地切段并行扩展落沙模拟，因边界同步复杂度与当时 WASM 线程不足被否 | 670 | 33 |

**汇总**：额外文档 7 篇，合计汉字约 11,263 字；`notes/` 共 4 篇（3 篇 implemented + 1 篇 rejected），已通过 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 校验（均输出 `ok`）。
