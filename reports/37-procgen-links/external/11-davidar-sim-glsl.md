# 外部资料卡 11：David A. Roberts《Simulating worlds on the GPU: Four billion years in four minutes》

- 对应仓库条目：`README.md:50`（World Generation 下落单：`https://davidar.io/post/sim-glsl`，仓库原文标注 “(SimEarth on the GPU (somewhat))”），其下列出 6 个 Shadertoy 衍生链接 `README.md:51-56`
- 作者/站点：David A. Roberts（davidar.io）
- 抓取状态：成功。curl HTTP 200，18648 字节；正文抽取 11721 字符，见 `external/_extracted/50.md`，原始 HTML `external/_raw/50.body`
- 原文链接：https://davidar.io/post/sim-glsl
- 对应自研支柱：网格/环境物理（全流程星球模拟：陨击、板块、侵蚀、气候、生态）、性能与并行（纯 GLSL 片元着色器、60fps）

## 一句话价值
把“一颗类地行星 40 亿年历史”做成全 GLSL 片元着色器、60fps 更新、几分钟跑完的完整参考管线，并提供每一层可直接抄用的公式（陨石坑、板块、河流功率侵蚀、气压/温度/风/降水、Lotka–Volterra 生态）。

## 核心要点（按原文）
1. **总设定**：全程序化、无预渲染纹理；GLSL fragment shaders 实现；整个行星历史数分钟跑完，模拟以 60fps 更新（`external/_extracted/50.md:6`）。
2. **原行星地形**：经纬度转 3D 笛卡尔坐标 `p = 1.5*(sin(lon)cos(lat), sin(lat), cos(lon)cos(lat))`；5 层细节嵌套的陨石坑（尺度 `0.4*2.2^i`）+ 分数布朗运动噪声，权重 `clamp(3*0.4^i,0,1)`，最后 `height = pow(height, 3.)`（`external/_extracted/50.md:12-32`）。
3. **陨石坑函数**：3D 网格（5×5×5 邻域），每个格点用哈希偏移陨石坑中心，权重 `exp(-4*d)`，坑缘为 `sin(2π√d)`，返回 `abs(va/wt)`（`external/_extracted/50.md:34-54`）。
4. **板块构造**：随机种子位置+初速度；用“类似扩散限制聚集但无扩散”的聚合模型让板块随机吸收未归属邻点；板块内像素存板块速度。板块以**整像素离散时间步**移动以避免小数像素边界问题；每块板块随机移动时刻以保持平均速度且避免邻块同时移动。碰撞=边界像素移入对方区域→抬升该处地形，再用简单热侵蚀把高程扩散到邻点（`external/_extracted/50.md:62-70`）。
5. **水力侵蚀**：低分辨率下用 Barnes(2018) 的单像素宽河道模型：每像素看 8 邻域，取高程下降最陡方向（对角线按距离校正）；降雨分配水，逐时间步输运；**流功率定律**侵蚀：`elevation -= 0.05 * pow(water, 0.8) * pow(slope, 2.)`，且高程下降封顶不低过水流去向（`external/_extracted/50.md:72-88`）。
6. **气候**：核心是海平面气压 MSLP 程序化图。以海陆+纬度拟合：
   - 陆地 `mslp = 1012.5 - 6*cos(lat*π/45)`；海洋 `mslp = 1014.5 - 20*cos(lat*π/30)`；
   - 为消除海陆突变做高斯模糊（标准差 10–15°）；
   - 季节差：陆地 `delta = 15*sin(lat*π/90)`；海洋 `delta = 20*sin(lat*π/35)*abs(lat)/90`（`external/_extracted/50.md:90-116`）。
7. **温度与风**：
   - `temp = 40*tanh(2.2*exp(-0.5*((lat+5*season)/30)^2)) - 15 - (mslp-1012)/1.8 + 1.5*land - 4*elevation`；
   - 风：`coriolis = 15*sin(lat*π/180)*vec2(-grad.y, grad.x)`；`velocity = coriolis - grad`；降水用水汽沿海风向量平流（`external/_extracted/50.md:118-136`）。
8. **生命**：植被-食草-食肉三变量 Lotka–Volterra 扩散模型，`dt=0.1`：
   ```
   dx = plant_growth - c.y
   dy = reproduction*c.x - predation*c.z - 1.
   dz = predation*c.y - 1.
   c.xyz += dt * c.xyz * vec3(dx,dy,dz)
   ```
   （`external/_extracted/50.md:138-152`）
9. **人类**：化石燃料燃烧释放 5 万亿吨碳，温室效应使全球均温升近 10°C，赤道大片土地不可居住（`external/_extracted/50.md:154-156`）。

## 关键公式 / 算法 / 参数
见上：侵蚀 `0.05 * water^0.8 * slope^2`；MSLP 常数 1012.5/1014.5、振幅 6/20；温度公式常数 40/2.2/5/30/15/1.8/1.5/4；科里奥利系数 15；Lotka–Volterra `dt=0.1`、predation、reproduction、plant_growth；高斯模糊 σ=10–15°。

## 可迁移结论
- 自研 WorldBox-like 若要做“世界演化层”，这是最完整、公式最现成的参考：可以先照抄气候三件套（MSLP→风→温度/降水），再上生态三变量；无需真实气象学。
- 对 CPU 网格实现，流功率侵蚀也是几十行代码（每格 8 邻域 + 每步水量转移 + 高程扣减），可作为“地形被身体改造”的底层规则。
- 大量廉价近似（周期气压、高斯模糊、热扩散）说明：模拟的“可信度”来自多系统一致耦合，而非单系统物理精确。

## 原文摘录（关键句）
> “The simulation updates at 60 frames per second... simulates the complete history of an earth-like planet in a few minutes”（`external/_extracted/50.md:6`）
> “This requires a little more fiddling to generate realistic values (season oscillates between -1 and 1 throughout the year)”（`external/_extracted/50.md:118`）

## 抓取备注与局限
README 中紧随其后的 6 个 Shadertoy 链接（`README.md:51-56`）直连全部 HTTP 403（Cloudflare 拦截 curl），本次未成功抓取其 GLSL 源码；Wayback 对 `XttcWn` 的 `id_` 原始响应为 gzip 未解压，未纳入正文。本卡内容仅来自 davidar.io 正文，不含 shadertoy。
