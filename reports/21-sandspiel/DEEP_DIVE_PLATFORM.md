# 21-sandspiel 社区平台与后端精读（DEEP_DIVE_PLATFORM）

> 锚点相对 `repos/21-sandspiel`；聚焦 `functions/src/index.ts`（881 行）、`sandspiel.postgres`、`js/api.js`、`js/votes.js`、`js/components/ui.js`、`js/components/Post.js`、`js/components/browse.js`（检索）。与 `REPORT.md` §5、§9、§10.4 配套。

## 1. 架构与部署

- 前端：Firebase Web SDK 8（`js/api.js:1-18` `initializeApp` + `firebase.auth()/storage()/functions()`），`functions._url("api/...")` 生成 Cloud Functions HTTP 端点 URL（`ui.js:265,337,427`、`browse.js:143`、`votes.js:14`）。
- 后端：单一 Express app 导出为 `exports.api = functions.runWith({secrets:[pgPassword]}).https.onRequest(app)`（`functions/src/index.ts:879-881`），挂 `cors({origin:true})` 与 `cookieParser()`（`56-62`）。所有路由前缀在 Firebase 配置下为 `/api`（前端注释 `// POST /api/creations`，`index.ts:113`）。
- 数据库：Postgres；`getPool()` 懒创建 `pg.Pool({max:1, user, password, database})`，生产环境 `host=/cloudsql/${PG_CONNECTION_NAME}`（`index.ts:39-54`）；非密参数来自 `functions/.env`（`PG_CONNECTION_NAME/PG_USER/PG_NAME`），密码来自 Secret Manager `PG_PASSWORD`（`29-34`）。
- 对象存储：Firebase Storage（GCS）桶 `sandtable-8d0f7.appspot.com`；作品两文件 `creations/{id}.data.png` 与 `creations/{id}.png`（`index.ts:224-242`、`ui.js:351`）。
- 鉴权：`validateFirebaseIdToken`（`index.ts:64-111`）读 `Authorization: Bearer <token>` 或 cookie `__session`，`getAuth().verifyIdToken` 后写 `req.user`（含 `uid/email` 等）。
- 管理员：`isAdmin(email)` 来自可选模块 `admin-list.ts`，缺失则无人是管理员（`functions/src/admin.ts:1-12`）；用于 `/judge`、`/ban-ip`（`index.ts:738,788`）。
- 禁 IP 段：`src/ranges.ts:1-17` 硬编码 13 个 CIDR/IP（GCP 段、185.104.194.4 等）——未看到其使用点（本文仅确认文件存在与内容，未检索引用[局限]）。

## 2. 上传流程（`POST /creations`，`index.ts:115-295`）

1. 取 `{ title, image, cells, parent_id }`、`ip = req.header("x-appengine-user-ip")`、`uid = req.user.uid`（`116-119`）。
2. `wordfilter.blacklisted(title)` → 418（`122-125`）；`title.slice(0,200)`（`126`）。
3. `validateUpload(image, cells)`（默认 `()=>({valid:true})`）→ 400（`15-27,128-133`）。
4. `md5(cells)` → 32 位 `id`，`publicId = id.slice(0,20)`（`138-139`）。
5. 并行检查（`142-213`，部分 SQL 未逐行读）：
   - `user`：`getAuth().getUser(uid)`；
   - `exists`：`creations` 是否有 `id=publicId` → 有则 202；
   - `banned`：`bans` 是否有 `user_id` → 401 “you're banned for two months”；
   - `ipBanned`：`ip_bans` 是否有 `ip` → 401；
   - `countRows`：该 IP 作品数 >40 → 302；
   - `userCountRows`：该用户作品数 ≥5 → 429；另外 `!user.emailVerified` → 301（`195-198` 附近）。
6. `uploadPNG(pngData, suffix)`（`224-242`）：正则取 mime、去 dataURL 前缀、`Buffer.from(base64)`、`bucket.file("creations/"+id+suffix).save(buffer, {metadata:{contentType:mimeType}, public:true, validation:"md5"})`。
7. `Promise.all([uploadPNG(cells,".data.png"), uploadPNG(image,".png"), INSERT INTO creations(id,data_id,user_id,parent_id,title,score,ip,timestamp) VALUES(...,to_timestamp($8/1000.0))])`（`244-265`）；成功返回 `201 {id}`（`268`）；
8. 后台 `UPDATE creations SET children=COALESCE(children,0)+1 WHERE id=$1`，`parent_id.slice(0,20)`（`271-277`），失败仅 `console.error`。
9. 错误码对照（前端 `ui.js:251-259`）：202 exact creation already posted；301 verify email；302 too many posts from network today；400 invalid upload；401 banned；418 title not allowed；429 posting too fast。

**值得注意的点**：
- 默认无内容校验（`validate-upload.ts` 不在公开仓库）→ 任意登录用户可上传任意 PNG 作为 `.data.png`；而加载端逐字节写入 `cells`（`ui.js:394-396`），可能注入非法 `species`/`rb`（触发 `transmute` UB 风险与 `match` 未覆盖枚举值）。
- 限流计数口径（“当天/并发”`userCountRows` 条件）未逐行核对。
- `id` 与 `data_id` 长度混用：`creations.id` 是 20 位 `publicId`，`creations.data_id` 是 32 位 md5；`parent_id` 存 32 位 `data_id`（`ui.js:240` 传 `currentSubmission?.data?.id`，列表数据 `row.data_id` 为 32 位 `index.ts:471`）；`GET /creations/:id` 返回 `id: data.data_id`（32 位，`559`）；`GET /creations?parent=` 用 32 位比对 `c.parent_id`（`325`）；`Post.js:34,45` 又对父 id 做 `.slice(0,20)` 去调详情。整个链路依赖“char(20)/char(32) 截断与回填”。
- `uploadPNG` 的 `validation:"md5"` 是 GCS 校验，不是内容语义校验。

## 3. 查询与列表（`GET /creations`，`index.ts:299-489`）

- 参数：`user`、`parent`、`title`、`d`、`q`。
- `user`：`WHERE user_id=$1 ORDER BY score DESC, timestamp DESC LIMIT 150`（`305-312`）。
- `parent`：`WHERE parent_id=$1 AND NOT EXISTS(rulings bad) ORDER BY timestamp DESC LIMIT 150`（`314-328`）。
- `title`：`plainto_tsquery($1)` 全文（`tsv @@ q`）+ 隐藏 bad，子集 `LIMIT 150`，外层 `GROUP BY cs.id` 聚合 `reportcount`，按 timestamp 倒序（`330-357`）——标题初值 `title.toString().toLowerCase()`。
- `d`：`parseInt(d)`，限制 1..366 天（`358-360`），最近 N 天、隐藏 bad、且 `timestamp > NOW()-1 year`，子集 `ORDER BY score DESC LIMIT 85`（`361-388`）。
- `q==="score"`：近 1 年、隐藏 bad、`ORDER BY score DESC LIMIT 85`（`389-423`）。
- 默认：隐藏 bad、`ORDER BY timestamp DESC LIMIT 85`（`424-458`）。
- `filteredCreations`：`return true;` 短路了 `return reportcount < 100 || score + 1 > reportcount * 3;`（`460-465`）——自动隐藏低分高举报作品逻辑未生效。
- 映射：`{id: row.id(20位), data:{id: row.data_id(32位), title, score, children, timestamp, parent_id}}`（`467-479`）；`q==="toprecent"` 时按 score 再排序（`481-483`）。
- 详情 `GET /creations/:id`（`539-561`）：`SELECT * FROM creations WHERE id=$1`，返回 `{...data, id: data.data_id}`（32 位），404 返回 `{errorCode:404,errorMessage}`。

## 4. 投票 / 举报 / 审核 / 热词

| 接口 | 要点 | 锚点 |
|---|---|---|
| `GET /votes?ids=a,b,c` | 校验 token；ids 正则 `^[a-f0-9]{20}$`，最多 200；`SELECT id FROM votes WHERE uid=$1 AND id=ANY($2::char(20)[])`；返回 `{ids:[...]}` | `index.ts:563-589` |
| `PUT /creations/:id/vote` | 邮箱未验证 301；已投 301；`INSERT INTO votes(id,uid)`；`UPDATE creations SET score=score+1 RETURNING *`；返回 `{...data,id:data.data_id}` | `591-640` |
| `report_reply(user,id,uid)` | 若举报的是某作品的“子回复”且父作品作者就是举报人（`user_id === uid`），自动写 `rulings(id,bad=true)` | `642-676` |
| `PUT /creations/:id/report` | 邮箱验证；同 `(id,ip)` 已举报 301；同 IP 2 小时举报数 >100 → 302；`INSERT INTO reports(id,ip)`；返回 `{result:"success"}` | `678-731` |
| `PUT /creations/:id/judge` | `isAdmin(email)`；`ruling=2` 转 `"true"` 并 `INSERT INTO bans(user_id)` + 把该用户所有作品写 `rulings(bad=true)`；最后 `INSERT INTO rulings(id,bad) ON CONFLICT DO NOTHING` | `733-783` |
| `PUT /creations/:id/ban-ip` | `isAdmin`；`INSERT INTO ip_bans(ip)` + `bans(user_id)`；该 IP 所有作品写 `rulings(bad=true)`；返回 `{result, ip, banned_count}` | `785-836` |
| `GET /reports` | 列出可处理举报（SQL 未逐行读） | `493-537` |
| `GET /trending` | 最近 1000 条标题，`REGEXP_MATCHES(LOWER(title),'#([^\s.?!]+)','g')`，按 hashtag 计数，`htcount>2 and length>1` | `840-865` |

- `wordfilter` 词表调整在模块加载时执行（`index.ts:867-876`：移除 `homo/crazy/crip/kraut/spook`，加入 `porn/fuck/rape/n i g`）。
- 评论/回复能力：数据模型没有独立评论表，`parent_id` 可指向任意作品形成树；`report_reply` 仅在“父作品作者=举报人”时自动判坏（子回复机制）。

## 5. 数据库详细（`sandspiel.postgres:1-86`）

```sql
CREATE TABLE creations (
    id char(20) CONSTRAINT firstkey PRIMARY KEY NOT NULL UNIQUE,
    ip inet, data_id char(32) NOT NULL, title varchar(220) NOT NULL,
    score integer NOT NULL, children integer, user_id char(32),
    parent_id char(32), timestamp timestamp NOT NULL DEFAULT NOW()
);
ALTER TABLE creations ADD COLUMN parent_id char(32);
ALTER TABLE creations ADD COLUMN tsv tsvector;
CREATE INDEX tsv_idx ON creations USING gin(tsv);
CREATE FUNCTION creations_search_trigger() RETURNS trigger AS $$
begin
  new.tsv := to_tsvector(coalesce(new.title,''));
  return new;
end $$ LANGUAGE plpgsql;
CREATE TRIGGER tsvectorupdate BEFORE INSERT OR UPDATE
  ON creations FOR EACH ROW EXECUTE PROCEDURE creations_search_trigger();
-- 索引: timestamp, score, id, ip, user_id, data_id, parent_id
CREATE TABLE votes (id char(20), uid text);
CREATE UNIQUE INDEX ON votes (id, uid);
CREATE TABLE reports (id char(20) REFERENCES creations(id), ip inet NOT NULL, timestamp timestamp NOT NULL DEFAULT NOW());
CREATE UNIQUE INDEX ON reports (id, ip); CREATE INDEX ON reports (id);
CREATE TABLE bans (user_id char(32), timestamp timestamp NOT NULL DEFAULT NOW()); CREATE INDEX ON bans (user_id);
CREATE TABLE rulings (id char(20) REFERENCES creations(id), bad BOOLEAN NOT NULL); CREATE UNIQUE INDEX ON rulings (id);
```

- 说明：`creations_search_trigger` 仅对 `title` 建 `tsv`（不含正文）；`rulings`/`bans` 无外键到 users 表（Firebase Auth 用户不在 PG 中）。
- 迁移：`functions/migration.ts`（76 行，未读）从命名看为数据库迁移/回填脚本。

## 6. 前端交互与数据流（`ui.js` / `browse.js` / `Post.js` / `votes.js`）

- 路由：`/` 主画布 + UI（`app.js:42`）；`/browse` 作品列表（`BrowseRouter`）；`/admin` 管理；`/login` 登录；`/info/` 说明；`/bench` 性能。
- 主界面状态：`ui.js:66-74` `{submissionMenuOpen, paused, submitting, size:2, dataURL:{}, currentSubmission:null, selectedElement:Species.Water}`；非根路径时 50ms 后自动暂停（`77-82`）。
- hash 加载：`componentDidUpdate` 监听 `location.hash` 变化触发 `load()`（`128-133`）；`load()` 设置 `currentSubmission={id,data}`，`ui.js:360` 用 `id`（hash 的 20 位）而非返回的 32 位 `data.id`，但 `submit()` 的 `parent_id` 取 `currentSubmission?.data?.id`（32 位，`240`）。
- 点赞：`incScore()`（`ui.js:410-462`）要求登录且 `emailVerified`，`PUT api/creations/:id/vote`；301 视为已投；成功更新 `currentSubmission.data` 与 `liked=true`。
- 限流：`rateLimited()` 读 `localStorage.postList`，5 分钟内 ≥3 条即禁用 Submit（`ui.js:213-222`）；`recordPost()` 成功后记录时间戳（3 分钟窗口，`244-249`）。
- 提交错误映射见 §2。
- 浏览列表：`browse.js` 以 `fetch(functions._url("api/creations")+param)` 拉取，带 `requestId` 防竞态（`browse.js:141-155`）；`fetchVotedIds` 批量查已投票（`votes.js:4-26`）。
- 删除/编辑：无。仅能 Reset 本地世界或重新上传；没有作品删除/修改接口（管理端可隐藏）。
- 客户端安全：Firebase Web 配置与 Sentry DSN 硬编码属公开/半公开信息；`api.js` 未暴露 DB 密钥。

## 7. 安全与运维评估（[归纳]）

| 项 | 现状 | 风险/建议 |
|---|---|---|
| 上传内容校验 | 默认 `validateUpload` 放行；依赖未提交模块 | 高：任意 PNG 注入 `cells`；服务端应校验尺寸/通道/物种范围/大小上限，默认拒绝 |
| ID 长度 | 20 位 publicId 与 32 位 data_id 混用、多处 slice | 中：可能查询不一致/碰撞处理不清；统一字段与校验正则 |
| 限流 | 本地 localStorage + 服务端 IP 40/用户 5、举报 2h 100 | 中：`x-appengine-user-ip` 可信度取决于平台；无账号级速率冷却 |
| 鉴权 | ID token（Bearer 或 cookie）；`/creations` 与 `/vote`/`/report` 要求登录 | 低-中：`/judge`、`/ban-ip` 依赖可选 admin 模块，缺失 fail-closed 正确 |
| 词过滤 | `wordfilter` 模块 + 运行时增删词 | 低：标题截断 200，正文仅标题 |
| 数据库 | `pool.max=1`（Serverless 实例内）；参数化查询 | 低：已用参数化；`d` 天数为 parseInt+clamp；`q`/排序字段用字符串模板（`${q==="score"?"score":"timestamp"}`），存在拼接风险[推断]——当前只插入固定字面量，安全 |
| 存储权限 | `storage.rules` 未读 | 未知：建议只允许 Functions 写入、公开读作品图 |
| 隐私 | 作品存 `ip inet`、`user_id`；列表 SQL 剔除 `ip` | 中：`GET /creations/:id` 返回时剔除 `ip,tsv`（`index.ts:551`），列表亦不返回 ip；`/reports` 无鉴权（`493`）——可能暴露举报 IP 数据，建议加管理员鉴权 |
| 死代码 | `filteredCreations` 的 `return true;`；`Tweet` 注释 | 低：功能未生效 |

## 8. 与自研平台的迁移建议（[归纳]）

1. 保留“内容寻址 + 父子树”模型，统一 id 为全量哈希或显式 `public_id`，并加 `format_version`。
2. 上传走“结构化解析 + 白名单校验”，在服务端解析 PNG/存档并拒绝非法物种/尺寸；默认 fail-closed。
3. 把 `/reports` 等管理读接口纳入管理员鉴权；严格区分公开读与私有读。
4. 投票/举报/审核/封禁四张表可原样借鉴；`rulings` 的软删除（列表 `NOT EXISTS bad`）比物理删除更利于审计与恢复。
5. 若要做实时多人或回放，需把模拟改为固定 tick + 确定性 RNG + 事件输入流；本项目的 REST 分享仅适合异步创作社区。
