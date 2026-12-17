# Agent Note: 互斥的地图导入工作流与 define 版本容错

Status: implemented

## Problem

Gleba 的玩家反复踩到两个坑：(1) 导入界面把高度图、地壳图、板块图三个入口放在一起，玩家误以为要同时提供三张图，结果"板块与高度图对不上"，作者承认"UI 组织可能需要改进"（`web_refs/w01-gleba-itch/thread-17.body.txt:17-18,36`）；(2) 世界定义文件（define，包含某世界全部生成设置）跨版本加载会崩溃：0.3.1/0.3.0 的 define 载入 0.3.2 直接崩溃，0.2.0 以下因 `plate_count` 变更需手改（`thread-12.body.txt:12` 玩家实测）。自研世界生成器若提供"导入自己的地图/保存世界参数"，必须一开始就设计好这两点，否则后续版本迭代会不断制造不可复现的世界。

## Decision

自研世界生成器采用三条**互斥**的输入工作流，并在读取端做 schema 容错：

1. **完全随机**：不导入任何图，生成完整随机世界（面向尚无明确构想的用户）。
2. **crustmap 和/或 platemap 导入**：用"地壳图（白=大陆地壳、黑=大洋地壳）+ 板块图（每板块唯一颜色，边界像素级锐利）"控制陆块与板块；可选在板块上放黑/白两点指定运动方向（黑→白，速度按点对距离的相对值）（`thread-15.body.txt:5-17`）。
3. **heightmap 导入**：只生成气候数据，其余字段以随机占位；UI 必须显式提示"仅气候"，且在该模式下禁用板块/地壳导入入口（`thread-17.body.txt:28-32`；`thread-19.body.txt:4`）。

世界定义（define）文件携带 schema 版本号；读取旧版本时**用默认值补全缺失字段**而非崩溃，对应 Gleba v0.3.3 的"Allowed loading of defines from old versions by automatically filling missing features with default values"（`web_refs/w01-gleba-itch/page-8.txt:28,36`）。导入校验在加载时就检查颜色种类/边界平滑度并给出可读报错（Gleba 教程指出抗锯齿会让边界每个像素被当成 1 像素小板块，`thread-15.body.txt:8`）。

生态/土壤生成在 heightmap 模式下关闭：生物群系需要基岩、土壤质地/深度/肥力等数据，无法从高度图一致地生成——这也是 Gleba v0.3 的选择（`thread-01.body.txt:86-88`）。

## Alternatives considered

- **统一导入界面，允许三张图混合上传** — 最强理由：用户想"高度图 + 板块"一起给，理论上信息最全（玩家 3184G12344 在 `thread-19.body.txt:3` 就是这样期望的）。被否原因：高度图几乎不含重建板块图所需的信息，Gleba 直接不尝试（`thread-17.body.txt:28-32`），混合模式只会让用户得到对不上的板块与地形；作者给出的结论是"三种互斥工作流"（`thread-17.body.txt:17-18,29-32`），并计划用专门的世界编辑器处理缺数据问题（`thread-01.body.txt:88`）。
- **不做版本容错，版本变更时要求重新生成世界** — 最强理由：省掉 schema 迁移代码，行为最可预测。被否原因：社区用同一世界跨 7 个版本做对照（`thread-12.body.txt:12`），define 是分享与复现的唯一载体；Gleba 在 v0.3.3 专门补了默认值填充与跨版本兼容，说明不可复现的代价更高。

## Consequences

- **收益**：用户不会因"只给一半数据"得到自相矛盾的世界；旧 define 在后续版本仍可加载，便于版本对照与 bug 复现；导入错误可在加载期给出可读原因。
- **代价与已知上限**：heightmap 模式功能受限（无生物群系/土壤/资源），用户可能失望，需在 UI 明确说明；默认值填充可能掩盖"该字段在旧版本应有意义"的情形，迁移后应记录哪些字段被补了默认值。Gleba 在 v0.3.6 仍修复了 platemap 加载问题（`page-5.txt:32`），说明导入路径仍需持续测试。

## Verification

- `web_refs/w01-gleba-itch/thread-17.body.txt:28-32,36`：作者"三种互斥工作流"原话与 heightmap 只出气候的说明。
- `web_refs/w01-gleba-itch/page-8.txt:28,36`：v0.3.3 define 默认值填充与跨版本兼容。
- `web_refs/w01-gleba-itch/thread-15.body.txt:5-17`：crustmap/platemap 格式与运动矢量规则。
