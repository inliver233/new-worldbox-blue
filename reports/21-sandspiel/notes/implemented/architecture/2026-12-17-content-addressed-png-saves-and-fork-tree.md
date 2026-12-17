# Agent Note: 作品以“转置 PNG 即存档 + md5(cells) 内容寻址 + parent_id 树”的方式分享与 Fork

Status: implemented

## Problem

项目目标是让玩家把创作保存、分享，并允许其他人基于某件作品继续修改（Fork）。地图由 90k 个 4 字节格组成（`crate/src/lib.rs:28-36`），需要一种浏览器/对象存储/数据库都能低成本处理的存档格式，同时支持：按内容去重、按 id 公开读取、记录父子关系、支持列表/搜索/投票/举报。若自建二进制协议与版本迁移系统，会显著增加前端/后端代码量；且如果只存效果图，就无法无损恢复 `ra/rb` 等寄存器（决定水极性、燃烧计时、植物能量、颜色）。

## Decision

项目把“世界内存字节”直接变成 PNG，并把内容哈希当作作品 id：

- **存档=PNG**：前端 `upload()` 读取 `cells` 的 `W*H*4` 字节（`js/components/ui.js:173-177`），按 `cell_index=(y+x*height)*4 → img_index=(x+y*width)*4` 转置写入 `ImageData`，A 通道固定 255（丢弃 `clock`）（`ui.js:187-203`），`toDataURL("image/png")` 得到 `.data.png`；另由 `snapshot()` 离屏渲染 150×150 效果图 `.png`（`js/render.js:64-72`）。因此 R/G/B = `species/ra/rb` 原样保存。
- **加载=逆变换回填**：`load()` 以 `location.hash` 为作品 id（`ui.js:326-331`），`GET api/creations/:id` 取得 32 位 `data_id`（`functions/src/index.ts:539-561`），从 GCS `creations/{id}.data.png` 下载（`js/api.js:20-21`、`ui.js:349-362`）；在 300×300 canvas 上 `translate→rotate(-90°)→scale(-1,1)→translate`（`ui.js:372-375`）还原后 `getImageData`，逐字节拷入 `cellsData`（`ui.js:394-396`），`flush_undos(); push_undo(); pause()`。
- **服务端内容寻址**：`POST /api/creations` 在 Firebase ID token 鉴权（`index.ts:64-111`）与词过滤（`122-125`）后，算 `id = md5(cells)`、`publicId = id.slice(0,20)`（`138-139`）；若 `creations` 已存在同 `publicId` 返回 202（`194-199`）；两图经 `uploadPNG` 写入 GCS（`224-242`），`creations(id,data_id,user_id,parent_id,title,score,ip,timestamp)` 入库（`244-257`）；有邮箱验证、封禁、IP 当日报限（40）、用户限（5）等检查（`142-213`）。
- **Fork 树**：提交时 `parent_id = currentSubmission?.data?.id`（32 位 `data_id`，`ui.js:237-242`）；入库后后台 `children = COALESCE(children,0)+1 WHERE id = $1`（`index.ts:270-278`）；列表 `GET /api/creations?parent=<id>` 查子作品（`index.ts:314-328`），`Post.js:27-61` 通过 `fetchParent()`/`fetchChildren()` 组装父子 thread。
- **社区侧**：列表/全文检索/按天/按分/最新（`index.ts:299-489`）、投票（`591-640`）、举报（`642-731`）、管理员裁决/封 IP（`733-836`）、热词（`840-865`）；`votes/reports/bans/rulings` 表与 `creations.tsv` 触发器见 `sandspiel.postgres:1-86`。

## Alternatives considered

- **自定义二进制/JSON 存档 + 版本迁移** — 最强论据：可带 magic、版本号、网格尺寸、RNG 种子、流体状态，支持确定性回放与格式演进；也能校验字段范围。未采用的原因：需要自己写编解码、压缩、内容协商与迁移代码；项目优先“零序列化 + 直接复用 PNG 工具链 + 可当缩略图/可被浏览器显示”。代价是至今没有版本头与校验（见 Consequences）。
- **只存物种层（`species` 一字节/格）的灰度 PNG** — 最强论据：体积更小（~1/3），跨版本更稳定。未采用的原因：会丢失 `ra/rb`（水面极性、燃烧计时、植物能量与颜色、克隆/火箭目标物种），加载后世界行为与外观都会变；因此必须保留 RGB 三通道。
- **服务端存原始二进制 blob 而非双 PNG** — 最强论据：加载无需画布旋转/翻转，避免转置约定；可服务端解析校验。未采用的原因：前端已有渲染/存档共用内存的优势，`Image`/canvas 解码 PNG 是浏览器免费能力；对象存储直接提供下载 URL；效果图 `.png` 还需用于浏览列表缩略图。

## Consequences

- **收益**：存档/加载/分享零自定义协议；重复作品由内容哈希天然去重；Fork 只需带父 id；列表缩略图与数据图同一次上传得到；前后端代码量小（`ui.js:171-294,326-409` + `index.ts:115-295`）。
- **代价与已知上限**：无 `format_version`、无网格尺寸字段（硬编码 300×300）、无校验和；`clock` 不保存、加载后 A=255 可能触发偶发 `clock-generation==1` 跳过（`crate/src/lib.rs:434`）；转置/旋转约定与 x 主序内存布局强耦合（`crate/src/lib.rs:338-340`、`sand.glsl:25-29`），改布局即毁旧档；`publicId` 截断 20 位与 32 位 `data_id` 在 `ui.js:328,360`、`index.ts:139,471,550`、`Post.js:29,40` 之间来回 slice，是易错点；服务端 `validateUpload` 默认放行（`index.ts:15-27`），任意登录用户可上传任意 PNG 作为 `.data.png`，而加载端会把像素逐字节写回 `cells`（`ui.js:394-396`），可能把非法物种/`rb` 注入规则与 `transmute`（`crate/src/species.rs:429,492`）；哈希基于 PNG 字符串，同一世界重新编码可能得到不同 id[推断]。
- **重访信号**：需要格式迁移、跨端（非浏览器）存档、或开放 Mod/外部上传时，应新增带 magic/version/width/height/seed 的容器格式（可仍以 PNG 为 payload）、服务端做尺寸与字段范围校验（默认拒绝未知物种 id 或映射为 Empty）、并统一 id 长度约定。
