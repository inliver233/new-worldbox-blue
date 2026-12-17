# 项目条目卡 22：Gaseous Giganticus（`README.md:45`）

- 对应仓库条目：`README.md:45`（World Generation → Square tiled planet 下：`Fluid simulation https://github.com/smcameron/gaseous-giganticus`）
- 抓取状态：成功。curl HTTP 200，292339 字节；正文抽取 4073 字符，见 `external/_extracted/45.md`，原始 HTML `external/_raw/45.body`
- 性质：C 程序，为 Space Nerds In Space 程序化生成气态巨行星 cubemap 纹理（6 张正方形贴图）；GPL-2.0
- 对应自研支柱：世界生成（外观纹理）、性能与并行（GPU 流体试验）

## 要点（按原文）
1. **输入/输出**：输入 1 张约 200 像素宽、约 1200 像素高的模糊 PNG；输出 6 张正方形图，作为立方体贴图“充气”为球面；给出 6 面展开布局图（`external/_extracted/45.md:13-39`）。
2. **依赖与用法**：`make`，需要 libpng；`mesh_viewer` 来自 space-nerds-in-space 用于看进度（`external/_extracted/45.md:17-42`）。
3. **作者 2014–2026 的心愿**：一直想加流体动力学模拟，认为会更好看；AI 编码变强后让 Claude Opus 5.5 重写并加流体，得到 `gaseous-gusty-ball`——但**加流体并没有显著改善观感**（`external/_extracted/45.md:61-68`）。
4. **历史**：2018-10-21 从 space-nerds-in-space 仓库拆出，保留 git 历史（99.9% 成功），Makefile 为后加（`external/_extracted/45.md:82-100`）。

## 关键公式 / 算法 / 参数
- 输入图约 200×1200；输出 6 面 cube map；无公式在 README。

## 可迁移结论
- 对自研 WorldBox-like：气态巨行星/特殊天体的外观可用“低维噪声图 + 立方体贴图”低成本生成；项目中立方体→球面的 cubemap 管线与 Acko/Willmott 一致。
- 一个反直觉教训：增加物理正确性（流体）未必提升观感；渲染层应优先服务风格，而不是堆物理。

## 原文摘录
> “However, adding fluid dynamics did not dramatically improve the look of the output.”（`external/_extracted/45.md:66`）

## 局限
仅抓取 README；未读 C 源码与 slideshow。
