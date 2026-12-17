# 外部资料卡 04：Red Blob Games《Planetary Dungeon》（行星地牢：球面网格上的地牢生成）

- 对应仓库条目：`README.md:42`（World Generation → Square tiled planet 下第 2 条：`https://www.redblobgames.com/x/1939-planetary-dungeon/`）
- 作者/站点：Amit Patel（Red Blob Games）
- 抓取状态：成功。curl HTTP 200，50476 字节；正文抽取 15492 字符，见 `external/_extracted/42.md`，原始 HTML `external/_raw/42.body`
- 原文链接：https://www.redblobgames.com/x/1939-planetary-dungeon/
- 对应自研支柱：网格/环境物理（球面坐标与跨面）、实体/AI（地图生成流程与房间图）

## 一句话价值
把“在立方体-球面上生成可无缝行走的地牢”拆成可复用的工程组件：全局 tile id 编码、房间生成、门扫描、跨面坐标回卷、罗盘方向，并诚实记录每一步的失败尝试。

## 核心要点（按原文）
1. **全局 tile id 编码**：`id = face × size² + x × size + y`；解码 `face = floor(id / size²)`，`x = floor(id / size) % size`，`y = id % size`；地图数据就是长度 `6 × size²` 的数组（`external/_extracted/42.md:18-47,79`）。
2. **加边界检查版本**：作者先写了紧凑无检查版，后来发现边界检查有助抓 bug 且 `N` 太含糊，改为 `TILES_PER_SIDE` 并在越界时 `throw`（`external/_extracted/42.md:49-77`）。
3. **房间生成两次尝试**：
   - 并行 BFS（随机撒种子同时生长）→ 墙面出现大量斜边、密集区混乱；4 邻域稍好但仍不理想（`external/_extracted/42.md:87-102`）。
   - 串行 BFS（一次只长一个房间、撞边界/他房间即停并放墙，踩到已有房间的种子忽略）→ 房间多样且边界干净（`external/_extracted/42.md:104-111`）。
4. **门是“事后扫描”而非“事前连接”**：自底向上，扫描全图，把“上下都是墙、左右属于两个不同房间”的墙格记为候选门，按 `(room, room)` 作为 key 放进哈希表；每对房间随机选一个候选墙开门，保证相邻房间恰好 1 扇门（`external/_extracted/42.md:113-177`）。作者强调：**门生成与房间生成解耦**，换房间生成器不必改门系统（`external/_extracted/42.md:177`）。
5. **跨面坐标的硬问题**：`neighbor()` 只返回 4 个相邻 tile 不够——BFS 生长需要保留方向（房间尺寸限制是方向相关的），而整数 tile id 会丢方向（`external/_extracted/42.md:183-187`）。
6. **解法：局部坐标构造、写入时转全局**：在单面局部坐标里允许越界；`x<0/x≥N/y<0/y≥N` 时切到对应邻面，先对 x,y 取模回卷，再按目标面朝向旋转坐标（`external/_extracted/42.md:189-215`）。四种旋转：`(x,y)` 不变、`[y, N-1-x]`、`[N-1-x, N-1-y]`、`[N-1-y, x]`（`external/_extracted/42.md:269-299`）。
7. **“双轴同时越界”直接回避**：`wrapTileId` 里 `throw "double wrap not allowed"`；作者用“房间较小 + 不在问题角落生成房间”规避，并总结：“Sometimes, especially in gamedev, it's easier to avoid the hard cases than to solve them.”（`external/_extracted/42.md:257-314`）。
8. **魔法数字的代价**：作者用 `-1` 表墙、`-2` 门、`-3` 禁角，自己吐槽“I use magic numbers a lot, and I need to get better about using named constants”（`external/_extracted/42.md:157-173`）。
9. **罗盘与极点**：赤道面北向恒定、北极面北向指中心、南极面北向指外；作者承认极区与赤道面间有不连续，但“good enough”（`external/_extracted/42.md:326-368`）。
10. **房间图留作后手**：门建立后自然得到房间图，可用于删不可达房间、合并走廊、增加分支与死路、全局重排；本次未做（`external/_extracted/42.md:370-380`）。

## 关键公式 / 算法 / 参数
- 全局 id 编解码（见上，`external/_extracted/42.md:22-27`）。
- 开门候选人条件（`external/_extracted/42.md:141-171`）：
  - 垂直向：`N==WALL && S==WALL && E>=0 && W>=0 && E!==W` → 记 `(W,E)` 房间对的候选门；
  - 水平向：`E==WALL && W==WALL && N>=0 && S>=0 && N!==S` → 记 `(N,S)` 房间对。
- 单向回卷 `wrapTileId`：一次只允许 wrap 一个轴，换算后按目标面 orientation 旋转。

## 可迁移结论
- 自研 WorldBox-like 的地牢/室内/星球地图可采用“tile id 整数编码 + 面朝向表”，比对象引用更省内存、利于存档。
- 把“房间生长”和“门/连通”解耦成两个可替换阶段，对后续接入不同生成器（浅层地牢/洞穴/城市街区）极有价值。
- 跨面/跨区块的坐标变换应显式建模“位置 + 朝向”；只存位置会在极点/角落产生方向丢失 bug。

## 原文摘录（关键句）
> “The main reason I went with this approach is that I wanted to generate doors independently from rooms. I can put in many different room generators but have them all use the same door system.”（`external/_extracted/42.md:177`）
> “Sometimes, especially in gamedev, it's easier to avoid the hard cases than to solve them.”（`external/_extracted/42.md:314`）

## 抓取备注与局限
交互式 Google Maps 风格 demo 与配图未保留；代码片段经 HTML 抽取带有换行噪声（原文的 `const Tile` 等），引用时已按语义还原缩进，数值与条件以原文为准。
