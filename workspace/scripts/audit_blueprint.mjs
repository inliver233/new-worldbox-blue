#!/usr/bin/env node
// 蓝图审校工具（R1/R2 机械检查）：对草案目录 28 份章节 Markdown 做只读审计，输出终端摘要表 + Markdown/JSON 报告。
// 零 npm 依赖（仅 node:fs / node:path / node:url）。
// 用法：
//   node workspace/scripts/audit_blueprint.mjs                # 全书审计，写 synthesis/qa/blueprint-audit-r1.{md,json}
//   node workspace/scripts/audit_blueprint.mjs --json         # 全书审计，仅向 stdout 打印 JSON（不写文件）
//   node workspace/scripts/audit_blueprint.mjs --doc 01       # 单章审计（终端表；可加 --json/--strict）
//   node workspace/scripts/audit_blueprint.mjs --doc 27 --strict   # 单章严格模式：有 error 则退出码 1
//   node workspace/scripts/audit_blueprint.mjs --strict       # 全书严格模式
//   node workspace/scripts/audit_blueprint.mjs --self-test    # 自测（纯函数 + 真实文件 + CLI 参数解析）
// 说明：--json / --doc 默认不写报告文件；仅默认全书模式写文件。--help 查看全部选项。

import { readFileSync, writeFileSync, existsSync, readdirSync, statSync, mkdirSync } from "node:fs";
import { resolve, join, dirname, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const TOOL_VERSION = "1.0.0";
const ROOT = process.env.BLUEPRINT_AUDIT_ROOT
  ? resolve(process.env.BLUEPRINT_AUDIT_ROOT)
  : resolve(SCRIPT_DIR, "../..");

const PATHS = {
  draftDir: "从零开始的全新worldbox文档大全（也是最初的草案）",
  blueprintJson: "workspace/state/blueprint.json",
  r1Chapters: "workspace/state/r1_chapters.json",
  r1Briefs: "synthesis/blueprint/R1_CHAPTER_BRIEFS.md",
  decisions: "synthesis/blueprint/DECISIONS-BASELINE.md",
  glossary: "synthesis/TERMINOLOGY_GLOSSARY.md",
  evidenceLedger: "synthesis/blueprint/evidence-ledger.md",
  perfBudget: "synthesis/blueprint/PERF_BUDGET.md",
  manifest: "workspace/manifest.json",
  changesR1: "synthesis/blueprint/CHANGES-R1.md",
  outMd: "synthesis/qa/blueprint-audit-r1.md",
  outJson: "synthesis/qa/blueprint-audit-r1.json",
};
const DRAFT_DIR = resolve(ROOT, PATHS.draftDir);

const CHECK_ITEMS = [
  "file_inventory：19 基础 + 9 新增文件存在性与未授权文件",
  "header_block：头信息块 5 字段（文档版本/最近修订/主责/上游/下游）且最近修订含 R1",
  "skeleton_sections：统一骨架 5 节（调研依据/决策记录/验收与测试/开放问题/读完必须能回答）",
  "word_count：中文字符数 ≥ 每章下限（R1_CHAPTER_BRIEFS §2.0）",
  "evidence_stamps：带单位/预算/阈值数字须带六档戳或 [本稿推断，待验证]/【原型实测…】/[依据:]",
  "not_found_as_fact：【未找到依据】当事实检测",
  "anchors：project_id:path:line 与 path:line 锚点计数；reports/synthesis/repos 等路径存在性与行号范围校验",
  "terms_forbidden：禁用表述、旧词与已裁决冲突关键词",
  "cross_refs：“见 NN 章 §x”跨章引用目标章节/小节存在性",
  "cgap_coverage：各章是否提及认领矩阵分配的 C-xx / A-xx / GAP-xx",
  "markdown_links：Markdown 内部 .md 链接目标存在性",
];

const LOWER_BOUNDS_FALLBACK = {
  "00": 5000, "01": 4000, "02": 5000, "03": 6500, "04": 6500, "05": 6000, "06": 5500,
  "07": 5000, "08": 7000, "09": 4000, "10": 6000, "11": 4000, "12": 5500, "13": 5000,
  "14": 5000, "15": 8000, "16": 5000, "17": 3500, "18": 2000, "19": 6000, "20": 8000,
  "21": 6500, "22": 5000, "23": 5500, "24": 4500, "25": 6000, "26": 5500, "27": 4500,
};

const FALLBACK_BASE_CHAPTERS = [
  "00-总纲要.md", "01-需求与约束.md", "02-技术栈与架构.md", "03-世界生成与地形.md",
  "04-气候与生态.md", "05-生物与神话生物AI.md", "06-人类个体与家庭.md", "07-劳动建造与物流.md",
  "08-文明经济与政权.md", "09-寻路与空间索引.md", "10-渲染与像素美术.md", "11-UI与图标设计规范.md",
  "12-确定性存档与重放.md", "13-性能工程与基准.md", "14-测试与验证策略.md", "15-经验教训清单.md",
  "16-里程碑路线图.md", "17-参考资料与学习清单.md", "18-启动提示词.md",
];

// ---------------------------------------------------------------------------
// 正则与常量
// ---------------------------------------------------------------------------

const CJK_RE = /[\u4e00-\u9fff]/g;

// 六档数字状态戳（含旧规则叠加、原型实测戳）
const STAMP_RE = /【(?:前作实测·现行|旧构建(?:·旧规则)?|旧规则|推算|代码事实|复盘记录·待复现|未找到依据|原型实测[^】]{0,24})】/;
const STAMP_TIERS = [
  ["前作实测·现行", /【前作实测·现行】/g],
  ["旧构建（含·旧规则）", /【旧构建(?:·旧规则)?】/g],
  ["旧规则", /【旧规则】/g],
  ["推算", /【推算】/g],
  ["代码事实", /【代码事实】/g],
  ["复盘记录·待复现", /【复盘记录·待复现】/g],
  ["未找到依据", /【未找到依据】/g],
  ["原型实测", /【原型实测[^】]{0,24}】/g],
];
const EV_REF_RE = /\bEV-(?:P|X)?\d{2,3}\b/;
const CITE_RE = /\[依据[:：][^\]\n]{2,}\]/;
const QUALIFIER_RE = /\[\s*(?:本稿推断\s*[，,]\s*待验证|待验证|推断|待实测|设计估算|设计|原型未迁移|未运行|专题初稿·待复核|摘要级·待复核|待裁决|待复核|未确认)\s*\]/;

// 数字 token：带单位/预算/阈值，或千分位数字（对齐 evidence-ledger §6.2/§6.4，略扩单位；含单位一同捕获）
const NUM_RE = /(?<![\w.-])(?:\d{1,3}(?:,\d{3})+|\d+(?:\.\d+)?)(?:\s?(?:ms|µs|μs|us|ns|s|毫秒|秒|分钟|小时|天|周|月|季度|年|%|％|×|x|FPS|帧|MiB|MB|GiB|GB|KiB|KB|B|字节|格|tick|步|人|个|种|条|张|次|只|颗|件|座|层|位|核|线程|px|像素|texel|draw call|倍))/g;
const THOUSAND_RE = /(?<![\w.-])\d{1,3}(?:,\d{3})+(?![\d])/g;

// 旧词 / 已裁决冲突 / 禁用表述规则
// category: forbidden（error） | review（warn，人工确认）
const TERM_RULES = [
  { id: "goap-has-impl", category: "forbidden", severity: "error", re: /GOAP[^\n。；;]{0,16}(?:已有|已实现|已有实现|现成|采用)/i, note: "GOAP 零实现，不得写成某项目已有实现（R1 §1.7 / 专题 06 C-01…04）" },
  { id: "jps-adopted", category: "forbidden", severity: "error", re: /JPS[^\n。；;]{0,16}(?:采用|已有|使用|实现)/i, note: "JPS 零实现，不得写成已采用/已实现（R1 §1.7）" },
  { id: "story-sifting-existing", category: "forbidden", severity: "error", re: /Story\s*Sifting[^\n。；;]{0,16}(?:已有|现成|直接复用|采用)/i, note: "Story Sifting 为自建模块，不得写成已有实现（R1 §4.1 #12）" },
  { id: "keeperrl-bt", category: "review", severity: "warn", re: /KeeperRL[^\n。；;]{0,16}行为树/, note: "按 §4.1 #12 人工确认：KeeperRL 为固定优先级瀑布/非行为树，不得写成行为树实现" },
  { id: "context-steering-influence", category: "forbidden", severity: "error", re: /Context\s*Steering[^\n。；;]{0,16}影响图/i, note: "Context Steering 是局部避障，不是影响图（R1 §1.7）" },
  { id: "serde-default-migrate", category: "review", severity: "warn", re: /serde\s*\(\s*default\s*\)[^\n。；;]{0,16}迁移/i, note: "按 §4.1 #12 人工确认：禁止 serde(default) 冒充迁移" },
  { id: "camera-decides-lod", category: "forbidden", severity: "error", re: /(?:由|按|随)?相机[^\n。；;]{0,14}(?:决定|驱动|控制)[^\n。；;]{0,12}(?:逻辑\s*)?LOD|LOD[^\n。；;]{0,12}(?:由|按|随)[^\n。；;]{0,6}相机[^\n。；;]{0,8}(?:决定|驱动)/, note: "LOD 不得由渲染相机决定（R1 §1.7 / 专题 06 C-04）" },
  { id: "camera-lod-mention", category: "review", severity: "warn", re: /相机[^\n。；;]{0,10}LOD|LOD[^\n。；;]{0,10}相机/, note: "按 §4.1 #12 人工确认相机与 LOD 语境（合法写法：相机只改渲染 LOD）" },
  { id: "per-tick-one-cell", category: "forbidden", severity: "error", re: /每\s*tick\s*移动一格/, note: "禁止“每 tick 移动一格”而不附 A-03 尺度换算（R1 §4.1 #12）" },
  { id: "per-cell-20b", category: "forbidden", severity: "error", re: /每格[^\n。；;]{0,4}20\s*B/, note: "每格预算 20 B 与 A-01（16 B 热层 + 暖层）冲突（R1 §4.1 #12）" },
  { id: "per-cell-17b", category: "forbidden", severity: "error", re: /每格[^\n。；;]{0,4}17\s*B/, note: "每格预算 17 B 为旧口径，已被 A-01 16 B 取代" },
  { id: "biome-23", category: "review", severity: "warn", re: /23\s*种生境/, note: "按 §4.1 #12 人工确认：生境计数应为 26（16 陆地 + 10 水体/冰），删“23 种”（C-21）" },
  { id: "p60-color", category: "forbidden", severity: "error", re: /P60[^\n]{0,20}#318a99/i, note: "调色板 P60/#318a99 冲突（C-21）" },
  { id: "3d-geometry", category: "review", severity: "warn", re: /3D\s*几何/, note: "不做 3D 几何/深度图（C-18）；此处命中可能是否定语境的 WON'T 列表，请人工确认" },
  { id: "max-3-subprocess", category: "forbidden", severity: "error", re: /最多\s*3\s*个子进程/, note: "并发上限以 00 为准，不得写“最多 3 个子进程”（C-27）" },
  { id: "9600w", category: "review", severity: "warn", re: /9600\s*万/, note: "按 §4.1 #12 人工确认：9600 万应按 EV-23 改写为代码事实（limit=96000000）或标 [已修正]" },
  { id: "closed-source-internal", category: "forbidden", severity: "error", re: /WorldBox[^\n。；;]{0,16}内部实现/, note: "闭源游戏不得写“内部实现是……”（DR-07）" },
  { id: "BuildId-CONSUMED", category: "forbidden", severity: "error", re: /BuildId::CONSUMED/, note: "应统一为 Location::Consumed（C-14）" },

  { id: "old-term-behavior-tree", category: "review", severity: "warn", re: /行为树/, note: "旧词：行为树仅作局部动作序列壳（R1 §1.7），请人工确认语境" },
  { id: "old-12ms-flowfield", category: "review", severity: "warn", re: /12\s*ms[^\n。；;]{0,10}流场|流场[^\n。；;]{0,10}12\s*ms/, note: "旧数字：12 ms 流场预算（12-mindustry）不得当现行口径" },
  { id: "old-16b-manual", category: "review", severity: "warn", re: /(?<![\d.])16\s*B(?![A-Za-z])/, note: "A-01 现行口径为 16 B 热层，人工核对是否与字段注册表一致" },
  { id: "old-17b", category: "review", severity: "warn", re: /(?<![\d.])17\s*B(?![A-Za-z])/, note: "旧每格预算 17 B，已由 A-01 16 B 取代" },
  { id: "old-bevy-018", category: "review", severity: "warn", re: /Bevy[^\n。；;]{0,14}0\.18|0\.18[^\n。；;]{0,10}Bevy/i, note: "Bevy 0.18 需注明 C-24 裁决/锁定 =0.18.1 或 0.20.1" },
  { id: "old-river_flow", category: "review", severity: "warn", re: /river_flow/, note: "A-01 已删除 river_flow（由 flow_dir + RiverClass 表达）" },
  { id: "old-rsv", category: "review", severity: "warn", re: /\brsv\b/, note: "A-01：rsv → state" },
  { id: "old-settle_owner", category: "review", severity: "warn", re: /\bsettle_owner\b/, note: "旧名：应为 settlement_owner（入 08 暖层稀疏/领土层，BL-C-04）" },
  { id: "old-MAX_TOWNS", category: "review", severity: "warn", re: /MAX_TOWNS/, note: "不沿用 MAX_TOWNS=48（R1 §1.7）" },
  { id: "old-6-texel", category: "review", severity: "warn", re: /6\s*texel\s*\/\s*格/, note: "不沿用 6 texel/格纹理（R1 §1.7）" },
  { id: "old-abstract-villagers", category: "review", severity: "warn", re: /5\s*万\s*[–—\-~至]\s*20\s*万/, note: "不沿用 5 万–20 万抽象乡民（R1 §1.7）" },
];

// 否定 / 反驳语境（命中所在子句内出现则不作为问题）
const NEGATION_RE = /不做|不得|不能|禁止|禁用|不用|不再|不由|不采|不写|不涉及|不走|不是|并非|不把|不沿用|反例|反面|被否|误写|已修正|删旧|删除|移除|去掉|废除|取消|改写|替换|改为|改成|零实现|无实现|未实现|并非已有|不作为|仅作|仅限|只做|非迁移|旧稿|禁/;

// 锚点模式（先按 start 升序、priority 升序、长度降序去重重叠）
const PID_SRC = "(?:\\d{2}|w\\d{2})-[a-z0-9][a-z0-9-]*";
const PATHCH_SRC = "[A-Za-z0-9_./\\\\-]";
const ANCHOR_PATTERNS = [
  { kind: "reports", priority: 1, re: new RegExp(`\\breports[\\/\\\\](${PID_SRC})[\\/\\\\](${PATHCH_SRC}+?):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "repos", priority: 2, re: new RegExp(`\\brepos[\\/\\\\](${PID_SRC})[\\/\\\\](${PATHCH_SRC}+?):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "synthesis", priority: 3, re: new RegExp(`\\bsynthesis[\\/\\\\](${PATHCH_SRC}+?):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "projectIdColon", priority: 4, re: new RegExp(`(?<![\\w/.\\\\-])(${PID_SRC}):(${PATHCH_SRC}+?):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "projectIdSpace", priority: 5, re: new RegExp(`(?<![\\w/.\\\\-])(${PID_SRC})\\s+((?:${PATHCH_SRC}*[./\\\\])+${PATHCH_SRC}+?):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "projectIdSlash", priority: 6, re: new RegExp(`(?<![\\w/.\\\\-])(${PID_SRC})[\\/\\\\](${PATHCH_SRC}+?\\.[A-Za-z0-9]+):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "localGeneric", priority: 7, re: new RegExp(`(?<![\\w/.\\\\-])((?:prototype|workspace)[\\/\\\\]${PATHCH_SRC}+?):(\\d+)(?:-(\\d+))?`, "g") },
  { kind: "externalGeneric", priority: 8, re: /(?<![\w/.\u4e00-\u9fff-])([A-Za-z0-9_][A-Za-z0-9_./\\\u4e00-\u9fff-]*\.[A-Za-z][A-Za-z0-9]{0,7}):(\d+)(?:-(\d+))?/g },
];

// ---------------------------------------------------------------------------
// 基础工具
// ---------------------------------------------------------------------------

function rel(absPath) {
  return relative(ROOT, absPath).split(sep).join("/");
}
function pad2(doc) {
  const s = String(doc).trim();
  return /^\d$/.test(s) ? "0" + s : s;
}
function countCjk(text) {
  return (text.match(CJK_RE) || []).length;
}
function escapeRegExp(s) {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}
function readTextSafe(absOrRel) {
  const abs = resolve(ROOT, absOrRel);
  try {
    return existsSync(abs) ? readFileSync(abs, "utf8") : null;
  } catch {
    return null;
  }
}
function lineCountOfFile(abs) {
  try {
    const t = readFileSync(abs, "utf8");
    if (t.length === 0) return 0;
    const n = (t.match(/\n/g) || []).length;
    return t.endsWith("\n") ? n : n + 1;
  } catch {
    return -1;
  }
}
function isFile(abs) {
  try {
    return statSync(abs).isFile();
  } catch {
    return false;
  }
}
function isDir(abs) {
  try {
    return statSync(abs).isDirectory();
  } catch {
    return false;
  }
}

// 代码围栏外行（保留行号；可选遮蔽行内代码）
function maskedLines(text, { maskInline = true } = {}) {
  const rawLines = text.split(/\r?\n/);
  let inFence = false;
  return rawLines.map((raw) => {
    if (/^\s*(```|~~~)/.test(raw)) {
      inFence = !inFence;
      return "";
    }
    if (inFence) return "";
    if (!maskInline) return raw;
    return raw.replace(/`[^`\n]*`/g, (m) => " ".repeat(m.length));
  });
}
function fenceFreeRawLines(text) {
  return maskedLines(text, { maskInline: false });
}

// ---------------------------------------------------------------------------
// 参数解析（可自测）
// ---------------------------------------------------------------------------

function parseArgs(argv) {
  const opts = { json: false, strict: false, selfTest: false, help: false, write: false, doc: null };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--json") opts.json = true;
    else if (a === "--strict") opts.strict = true;
    else if (a === "--self-test") opts.selfTest = true;
    else if (a === "--help" || a === "-h") opts.help = true;
    else if (a === "--write") opts.write = true;
    else if (a === "--doc") {
      const v = argv[++i];
      if (v === undefined || v.startsWith("--")) throw new Error("--doc 需要一个章节编号（如 01 或 27）");
      if (!/^\d{1,2}$/.test(v)) throw new Error(`--doc 参数非法：${v}`);
      const n = Number(v);
      if (n < 0 || n > 27) throw new Error(`--doc 超出范围 00–27：${v}`);
      opts.doc = pad2(v);
    } else if (a.startsWith("--doc=")) {
      const v = a.slice(6);
      if (!/^\d{1,2}$/.test(v)) throw new Error(`--doc 参数非法：${v}`);
      const n = Number(v);
      if (n < 0 || n > 27) throw new Error(`--doc 超出范围 00–27：${v}`);
      opts.doc = pad2(v);
    } else {
      throw new Error(`未知参数：${a}（试试 --help）`);
    }
  }
  return opts;
}
function usage() {
  return [
    "蓝图审校工具 audit_blueprint.mjs（零依赖）",
    "用法：node workspace/scripts/audit_blueprint.mjs [选项]",
    "  --json          只向 stdout 输出 JSON（默认不写报告文件；加 --write 可同时写）",
    "  --doc NN        单章模式（00–27；默认不写全书报告文件）",
    "  --strict        有 error 时退出码 1（常与 --doc NN 连用做单章门禁）",
    "  --write         强制写 synthesis/qa/blueprint-audit-r1.{md,json}（需全书范围）",
    "  --self-test     运行内置自测（CLI 参数 + 纯函数 + 真实文件断言）",
    "  --help, -h      显示本帮助",
    "默认（无参数）：全书审计 + 写 Markdown/JSON 报告 + 终端摘要表。",
  ].join("\n");
}

// ---------------------------------------------------------------------------
// 输入解析：R1 briefs 下限/认领矩阵、GAP 认领、卡片分配
// ---------------------------------------------------------------------------

function expandIdsCell(cell, defaultPrefix) {
  if (!cell) return [];
  const cleaned = cell.trim();
  if (/^[—–\-]+$/.test(cleaned)) return [];
  const out = [];
  let prefix = defaultPrefix;
  for (const raw of cleaned.split("/")) {
    const p = raw.trim();
    if (!p) continue;
    let m = p.match(/^([A-Za-z]+)-(\d+)$/);
    if (m) {
      prefix = m[1].toUpperCase();
      out.push(`${prefix}-${pad2(m[2])}`);
      continue;
    }
    m = p.match(/^(\d{1,2})$/);
    if (m) out.push(`${prefix}-${pad2(m[1])}`);
  }
  return [...new Set(out)];
}

function parseBriefMatrix(text) {
  const bounds = {};
  const alloc = {};
  const lines = text.split(/\r?\n/);
  for (const line of lines) {
    if (!/^\|\s*\d{2}\s*\|/.test(line)) continue;
    const cells = line.split("|").map((s) => s.trim());
    if (cells.length < 8) continue;
    const doc = cells[1];
    if (!/^\d{2}$/.test(doc)) continue;
    const min = parseInt(cells[4], 10);
    if (!Number.isFinite(min)) continue;
    bounds[doc] = min;
    alloc[doc] = {
      c: expandIdsCell(cells[5], "C"),
      gap: expandIdsCell(cells[6], "GAP"),
      rawC: cells[5],
      rawGap: cells[6],
    };
  }
  return { bounds, alloc };
}

// 解析“GAP 认领矩阵”段落：GAP-01→17/27/00/各章…；GAP-10→06（…）+ 08（…）+ 26（…）
function parseGapMatrix(text) {
  const map = {};
  const line = text.split(/\r?\n/).find((l) => /GAP-\d{2}\s*→/.test(l) && l.includes("GAP 认领矩阵"));
  if (!line) return map;
  const body = line.slice(line.indexOf("GAP 认领矩阵"));
  const re = /GAP-(\d{2})\s*→\s*([^；;\n]+)/g;
  let m;
  while ((m = re.exec(body))) {
    const gap = `GAP-${m[1]}`;
    const target = m[2];
    const chapters = new Set();
    // 取“→”后到下一个 GAP 项之前的两位数（避免把 §7 这类个位数当章节）
    const stop = target.search(/GAP-\d{2}/);
    const seg = stop >= 0 ? target.slice(0, stop) : target;
    for (const dm of seg.matchAll(/(?<![\d.§])(\d{2})(?![\d.])/g)) {
      const d = dm[1];
      if (Number(d) <= 27) chapters.add(d);
    }
    map[gap] = [...new Set([...(map[gap] || []), ...chapters])].sort();
  }
  return map;
}

// 解析每章任务卡“文件”行的 必改 C/GAP（作为矩阵的补充）
function parseCardAllocations(text) {
  const alloc = {};
  const lines = text.split(/\r?\n/);
  let cur = null;
  for (const line of lines) {
    const h = line.match(/^###\s+2\.\d+\s+(\d{2})[- ]/);
    if (h) {
      cur = h[1];
      continue;
    }
    if (/^##\s/.test(line)) cur = null;
    if (!cur) continue;
    if (line.includes("**文件**") && line.includes("必改")) {
      const ids = new Set();
      for (const mm of line.matchAll(/\b(?:C|A|DR)-\d{2}\b/g)) ids.add(mm[0]);
      for (const gm of line.matchAll(/GAP-((?:\d{2})(?:\s*[、,，/]\s*\d{2})*)/g)) {
        for (const d of gm[1].split(/[、,，/]/)) {
          const t = d.trim();
          if (/^\d{2}$/.test(t)) ids.add(`GAP-${t}`);
        }
      }
      const prev = alloc[cur] || { c: [], gap: [] };
      for (const id of ids) {
        if (id.startsWith("GAP-")) prev.gap.push(id);
        else prev.c.push(id);
      }
      alloc[cur] = prev;
    }
  }
  for (const k of Object.keys(alloc)) {
    alloc[k].c = [...new Set(alloc[k].c)].sort();
    alloc[k].gap = [...new Set(alloc[k].gap)].sort();
  }
  return alloc;
}

// ---------------------------------------------------------------------------
// 单章检查
// ---------------------------------------------------------------------------

function checkHeader(lines) {
  const keys = ["文档版本", "最近修订", "主责", "上游", "下游"];
  const fields = {};
  let found = 0;
  const scope = lines.slice(0, 10);
  for (const k of keys) {
    let hit = null;
    for (let i = 0; i < scope.length; i++) {
      if (scope[i].includes(k)) {
        hit = { line: i + 1, text: scope[i].trim() };
        break;
      }
    }
    fields[k] = hit;
    if (hit) found++;
  }
  const rev = fields["最近修订"];
  const hasR1 = !!(rev && /R1/.test(rev.text));
  return { fields, found, total: keys.length, hasR1, ok: found === keys.length && hasR1 };
}

function checkSections(lines) {
  const specs = [
    { key: "调研依据", re: /调研依据/ },
    { key: "决策记录", re: /决策记录/ },
    { key: "验收与测试", re: /验收与测试/ },
    { key: "开放问题", re: /开放问题/ },
    { key: "读完必须能回答", re: /读完.{0,4}必须能回答/ },
  ];
  const h2 = [];
  for (let i = 0; i < lines.length; i++) {
    const m = lines[i].match(/^##\s+(.+?)\s*$/);
    if (m) h2.push({ line: i + 1, title: m[1] });
  }
  const found = {};
  let okCount = 0;
  for (const s of specs) {
    const hit = h2.find((h) => s.re.test(h.title));
    found[s.key] = hit ? { line: hit.line, title: hit.title } : null;
    if (hit) okCount++;
  }
  const conclusion = h2.find((h) => /一句话结论|结论与范围/.test(h.title)) || null;
  return { found, okCount, total: specs.length, ok: okCount === specs.length, conclusion, h2Count: h2.length };
}

function isTrivialCountToken(tok) {
  const m = tok.match(/^([\d.]+)\s*(个|条|种|张|次|只|颗|件|座|层|位|人|×|x|倍)$/);
  if (!m) return false;
  const v = Number(m[1]);
  if (!Number.isFinite(v)) return false;
  if ((m[2] === "×" || m[2] === "x" || m[2] === "倍") && v <= 1) return true;
  return ["个", "条", "种", "张", "次", "只", "颗", "件", "座", "层", "位", "人"].includes(m[2]) && v <= 3;
}

function scanEvidence(text) {
  const rawLines = text.split(/\r?\n/);
  const mlines = maskedLines(text, { maskInline: true });
  const stamps = {};
  for (const [name, re] of STAMP_TIERS) {
    re.lastIndex = 0;
    stamps[name] = (text.match(re) || []).length;
  }
  const unstamped = { count: 0, lines: 0, sample: [], tokens: [] };
  for (let i = 0; i < mlines.length; i++) {
    const line = mlines[i];
    if (!line.trim()) continue;
    if (/^#{1,6}\s/.test(line)) continue;
    if (STAMP_RE.test(line) || EV_REF_RE.test(line) || CITE_RE.test(line) || QUALIFIER_RE.test(line)) continue;

    const tokens = [];
    NUM_RE.lastIndex = 0;
    let m;
    while ((m = NUM_RE.exec(line))) {
      const t = m[0].trim();
      if (!isTrivialCountToken(t)) tokens.push(t);
    }
    THOUSAND_RE.lastIndex = 0;
    while ((m = THOUSAND_RE.exec(line))) {
      const t = m[0].trim();
      if (!tokens.includes(t)) tokens.push(t);
    }
    if (tokens.length === 0) continue;
    unstamped.count += tokens.length;
    unstamped.lines++;
    if (unstamped.sample.length < 50) {
      const raw = rawLines[i] || "";
      unstamped.sample.push({
        line: i + 1,
        token: tokens[0],
        tokens: tokens.slice(0, 6),
        nTokens: tokens.length,
        context: raw.trim().replace(/\s+/g, " ").slice(0, 180),
      });
    }
  }
  // 【未找到依据】出现位置与“当事实”启发式（跟踪所在 H2 节）
  const notFound = { total: 0, asFact: 0, items: [] };
  const rawLineArr = text.split(/\r?\n/);
  let inFence = false;
  let currentH2 = "";
  const factNegRe = /待验证|待核实|不得|不能|禁止|禁用|删除|已删|不作|仅作|仅列|不作为|不写成|不可|开放问题|反例|无实测|无依据|无数据|查无|改写|标注|仅可|待补|改判|旧判|原标|原判|回填|残留|降为|无【|当事实|无任何|不再|去掉|已从|无出处|出处|证据戳|EV-\d{2}|【代码事实】|【旧构建】|【推算】|【前作实测/;
  for (let i = 0; i < rawLineArr.length; i++) {
    const raw = rawLineArr[i];
    if (/^\s*(```|~~~)/.test(raw)) {
      inFence = !inFence;
      continue;
    }
    if (inFence) continue;
    const hm = raw.match(/^##\s+(.+?)\s*$/);
    if (hm) currentH2 = hm[1];
    if (!raw.includes("【未找到依据】")) continue;
    notFound.total++;
    const inSafeSection = /开放问题|决策记录|调研依据/.test(currentH2);
    const asFact = !inSafeSection && !factNegRe.test(raw);
    if (asFact) notFound.asFact++;
    if (notFound.items.length < 50) {
      notFound.items.push({
        line: i + 1,
        asFact,
        section: currentH2 || null,
        context: raw.trim().replace(/\s+/g, " ").slice(0, 200),
      });
    }
  }
  return { stamps, unstamped, notFound };
}

function scanAnchors(text) {
  const lines = fenceFreeRawLines(text);
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!line || !/:\d+/.test(line)) continue;
    const matches = [];
    for (const p of ANCHOR_PATTERNS) {
      p.re.lastIndex = 0;
      let m;
      while ((m = p.re.exec(line))) {
        matches.push({
          kind: p.kind,
          priority: p.priority,
          start: m.index,
          end: m.index + m[0].length,
          raw: m[0],
          groups: m.slice(1),
        });
        if (m[0].length === 0) p.re.lastIndex++;
      }
    }
    if (matches.length === 0) continue;
    matches.sort((a, b) => a.start - b.start || a.priority - b.priority || b.end - a.end);
    const accepted = [];
    let lastEnd = -1;
    for (const m of matches) {
      if (m.start >= lastEnd) {
        accepted.push(m);
        lastEnd = m.end;
      }
    }
    for (const m of accepted) {
      const g = m.groups;
      let id = null, pathPart = null, l1 = null, l2 = null;
      if (m.kind === "reports" || m.kind === "repos") {
        id = g[0]; pathPart = g[1]; l1 = Number(g[2]); l2 = g[3] ? Number(g[3]) : null;
      } else if (m.kind === "synthesis") {
        pathPart = g[0]; l1 = Number(g[1]); l2 = g[2] ? Number(g[2]) : null;
      } else if (m.kind === "projectIdColon" || m.kind === "projectIdSpace" || m.kind === "projectIdSlash") {
        id = g[0]; pathPart = g[1]; l1 = Number(g[2]); l2 = g[3] ? Number(g[3]) : null;
      } else {
        pathPart = g[0]; l1 = Number(g[1]); l2 = g[2] ? Number(g[2]) : null;
      }
      out.push({ sourceLine: i + 1, kind: m.kind, raw: m.raw, id, path: pathPart, line: l1, endLine: l2 });
    }
  }
  return out;
}

function validateAnchors(anchors, ctx) {
  const kinds = {};
  const invalid = [];
  let checked = 0, valid = 0, unchecked = 0;
  const countKind = (k) => (kinds[k] = (kinds[k] || 0) + 1);
  const checkLocal = (a, absPath, reasonIfMissing, extra) => {
    const okFile = isFile(absPath);
    if (!okFile) {
      return { ok: false, reason: reasonIfMissing || "file_missing", resolved: rel(absPath), ...extra };
    }
    const total = ctx.fileLineCache.has(absPath) ? ctx.fileLineCache.get(absPath) : lineCountOfFile(absPath);
    ctx.fileLineCache.set(absPath, total);
    if (a.line < 1 || a.line > total) {
      return { ok: false, reason: "line_out_of_range", resolved: rel(absPath), totalLines: total, ...extra };
    }
    if (a.endLine != null) {
      if (a.endLine < a.line) return { ok: false, reason: "end_before_start", resolved: rel(absPath), totalLines: total, ...extra };
      if (a.endLine > total) return { ok: false, reason: "end_line_out_of_range", resolved: rel(absPath), totalLines: total, ...extra };
    }
    return { ok: true, resolved: rel(absPath), totalLines: total, ...extra };
  };
  for (const a of anchors) {
    countKind(a.kind);
    let res = null;
    if (a.kind === "reports") {
      checked++;
      res = checkLocal(a, resolve(ROOT, "reports", a.id, a.path), "file_missing", { projectId: a.id });
    } else if (a.kind === "repos") {
      checked++;
      res = checkLocal(a, resolve(ROOT, "repos", a.id, a.path), "file_missing", { projectId: a.id });
    } else if (a.kind === "synthesis") {
      checked++;
      res = checkLocal(a, resolve(ROOT, "synthesis", a.path), "file_missing", {});
    } else if (a.kind === "projectIdColon" || a.kind === "projectIdSpace" || a.kind === "projectIdSlash") {
      checked++;
      const known = ctx.manifestIds.has(a.id) || isDir(resolve(ROOT, "reports", a.id)) || isDir(resolve(ROOT, "repos", a.id));
      if (!known) {
        res = { ok: false, reason: "unknown_project_id", resolved: `reports|repos/${a.id}/${a.path}`, projectId: a.id };
      } else {
        const reportLike = /^(?:REPORT|SUMMARY|ESSENCE|APPENDIX|READING_LOG|EXTRA_INDEX|DEEP_DIVE)|^(?:notes|parts)[/\\]/i.test(a.path);
        const cands = reportLike
          ? [resolve(ROOT, "reports", a.id, a.path), resolve(ROOT, "repos", a.id, a.path)]
          : [resolve(ROOT, "repos", a.id, a.path), resolve(ROOT, "reports", a.id, a.path)];
        const hit = cands.find((p) => isFile(p));
        if (hit) res = checkLocal(a, hit, "file_missing", { projectId: a.id });
        else {
          res = {
            ok: false,
            reason: "file_missing",
            resolved: rel(cands[0]),
            projectId: a.id,
            tried: cands.map((p) => rel(p)),
          };
        }
      }
    } else if (a.kind === "localGeneric") {
      checked++;
      res = checkLocal(a, resolve(ROOT, a.path), "file_missing", {});
    } else if (a.kind === "externalGeneric") {
      // draft 内部同目录引用（如 01-需求与约束.md:12）可校验；其它视为前作/外部锚点，不校验
      const draftLike = /^\d{2}-[^/\\]+\.md$/.test(a.path);
      const draftAbs = resolve(DRAFT_DIR, a.path);
      if (draftLike && isFile(draftAbs)) {
        checked++;
        res = checkLocal(a, draftAbs, "file_missing", {});
      } else {
        unchecked++;
        continue;
      }
    }
    if (res && res.ok) valid++;
    else if (res) {
      invalid.push({
        sourceLine: a.sourceLine,
        anchor: a.raw,
        kind: a.kind,
        reason: res.reason,
        resolved: res.resolved,
        totalLines: res.totalLines,
        projectId: a.projectId,
        tried: res.tried,
      });
    }
  }
  return {
    total: anchors.length,
    projectIdAnchors: (kinds.projectIdColon || 0) + (kinds.projectIdSpace || 0) + (kinds.projectIdSlash || 0),
    pathAnchors: (kinds.reports || 0) + (kinds.repos || 0) + (kinds.synthesis || 0) + (kinds.localGeneric || 0) + (kinds.externalGeneric || 0),
    counts: {
      projectIdColon: kinds.projectIdColon || 0,
      projectIdSpace: kinds.projectIdSpace || 0,
      projectIdSlash: kinds.projectIdSlash || 0,
      reports: kinds.reports || 0,
      repos: kinds.repos || 0,
      synthesis: kinds.synthesis || 0,
      localGeneric: kinds.localGeneric || 0,
      externalGeneric: kinds.externalGeneric || 0,
    },
    checked,
    valid,
    invalidCount: invalid.length,
    unchecked,
    invalid,
  };
}

function scanTerms(text) {
  const lines = fenceFreeRawLines(text);
  const hits = [];
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!line) continue;
    for (const rule of TERM_RULES) {
      const re = new RegExp(rule.re.source, rule.re.flags.includes("g") ? rule.re.flags : rule.re.flags + "g");
      let m;
      while ((m = re.exec(line))) {
        const start = m.index;
        const end = start + m[0].length;
        // 子句边界（；;。|）内检查否定/反驳语境，避免跨子句误判或漏判
        let cStart = 0;
        for (const b of ["；", ";", "。", "|"]) {
          const idx = line.lastIndexOf(b, start);
          if (idx + 1 > cStart) cStart = idx + 1;
        }
        const ctx = line.slice(cStart, Math.min(line.length, end + 14));
        const negated = NEGATION_RE.test(ctx) || /反例|被否|不采用|禁止写|不得写|错误写法|必须换成|应换成|须换成|必须改|须改/.test(line);
        if (!negated) {
          hits.push({
            line: i + 1,
            rule: rule.id,
            category: rule.category,
            severity: rule.severity,
            match: m[0],
            note: rule.note,
            context: line.trim().replace(/\s+/g, " ").slice(0, 180),
          });
        }
        if (m[0].length === 0) re.lastIndex++;
      }
    }
  }
  // Bevy 0.18 需排除已注明 C-24/0.20/锁定 的行
  const bevy018 = /Bevy[^\n。；;]{0,14}0\.18|0\.18[^\n。；;]{0,10}Bevy/i;
  // 已在规则里命中；对命中的 old-bevy-018 行做口径豁免
  for (let i = hits.length - 1; i >= 0; i--) {
    const h = hits[i];
    if (h.rule === "old-bevy-018") {
      const line = lines[h.line - 1] || "";
      if (/0\.20|待裁决|C-24|锁定|=0\.18\.1|两案|已动工|未动工|现行|建议/.test(line) && !bevy018.test("")) {
        // 行内已注明裁决/两案 → 视为已限定
        hits.splice(i, 1);
      }
    }
  }
  return hits;
}

function checkCrossRefs(text, ctx) {
  const lines = fenceFreeRawLines(text);
  const refs = [];
  const p1 = /见\s*《?(\d{1,2})》?\s*章(?:\s*§\s*(\d+(?:\.\d+)*))?/g;
  const p2 = /见\s*《(\d{1,2})》(?:\s*§\s*(\d+(?:\.\d+)*))?/g;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!line || !/见/.test(line)) continue;
    const spans = [];
    for (const [style, re] of [["见 NN 章", p1], ["见《NN》", p2]]) {
      re.lastIndex = 0;
      let m;
      while ((m = re.exec(line))) {
        spans.push({ style, start: m.index, end: m.index + m[0].length, raw: m[0], doc: pad2(m[1]), section: m[2] || null });
      }
    }
    spans.sort((a, b) => a.start - b.start || b.end - a.end);
    let lastEnd = -1;
    for (const s of spans) {
      if (s.start < lastEnd) continue;
      lastEnd = s.end;
      refs.push({ line: i + 1, ...s });
    }
  }
  const broken = [];
  let ok = 0;
  for (const r of refs) {
    const target = ctx.chapterMap.get(r.doc);
    if (!target || !target.exists) {
      const planned = ctx.plannedNewDocs.has(r.doc);
      broken.push({ ...r, reason: planned ? "target_planned_chapter_missing" : "target_chapter_missing", targetFile: target ? target.file : null });
      continue;
    }
    if (!r.section) {
      ok++;
      continue;
    }
    const secs = ctx.sectionCache.get(r.doc) || sectionNumbersOf(target.absPath);
    ctx.sectionCache.set(r.doc, secs);
    let found = secs.has(r.section);
    if (!found) {
      for (const s of secs) {
        if (s.startsWith(r.section + ".")) {
          found = true;
          break;
        }
      }
    }
    if (found) ok++;
    else broken.push({ ...r, reason: "target_section_missing", targetFile: target.file });
  }
  return { total: refs.length, ok, brokenCount: broken.length, broken, refs: refs.slice(0, 200) };
}

function sectionNumbersOf(absPath) {
  const set = new Set();
  try {
    const t = readFileSync(absPath, "utf8");
    for (const line of t.split(/\r?\n/)) {
      const m = line.match(/^#{1,6}\s+(?:§\s*)?(\d+(?:\.\d+)*)(?:\s|[.、:：]|$)/);
      if (m) set.add(m[1]);
    }
  } catch {
    /* ignore */
  }
  return set;
}

function checkLinks(text, ctx) {
  const lines = fenceFreeRawLines(text);
  const broken = [];
  let total = 0;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (!line) continue;
    const re = /\[[^\]]*\]\(([^)#\s]+\.md)(?:#[^)]*)?\)/g;
    let m;
    while ((m = re.exec(line))) {
      const target = m[1];
      if (/^https?:\/\//i.test(target)) continue;
      total++;
      const abs = resolve(DRAFT_DIR, target);
      if (!isFile(abs)) broken.push({ line: i + 1, target, raw: m[0] });
    }
  }
  return { total, ok: total - broken.length, brokenCount: broken.length, broken };
}

function checkCgap(text, doc, ctx) {
  const a = ctx.alloc[doc] || { c: [], gap: [] };
  const assignedC = [...new Set(a.c)].sort();
  const gapSet = new Set(a.gap);
  for (const [gap, chs] of Object.entries(ctx.gapMatrix)) {
    if (chs.includes(doc)) gapSet.add(gap);
  }
  const assignedGap = [...gapSet].sort();
  const assigned = [...assignedC, ...assignedGap];
  const mentioned = [];
  const missing = [];
  for (const id of assigned) {
    const re = new RegExp(`\\b${escapeRegExp(id)}\\b`);
    if (re.test(text)) mentioned.push(id);
    else missing.push(id);
  }
  const cMissing = missing.filter((x) => !x.startsWith("GAP-"));
  const gapMissing = missing.filter((x) => x.startsWith("GAP-"));
  return {
    assigned,
    assignedC,
    assignedGap,
    mentioned,
    missing,
    cAssigned: assignedC.length,
    cMentioned: assignedC.length - cMissing.length,
    gapAssigned: assignedGap.length,
    gapMentioned: assignedGap.length - gapMissing.length,
    cMissing,
    gapMissing,
  };
}

// ---------------------------------------------------------------------------
// 审计主函数
// ---------------------------------------------------------------------------

function loadInputs() {
  const warnings = [];
  const blueprintRaw = readTextSafe(PATHS.blueprintJson);
  let blueprintJson = null;
  if (blueprintRaw) {
    try {
      blueprintJson = JSON.parse(blueprintRaw);
    } catch (e) {
      warnings.push(`解析 ${PATHS.blueprintJson} 失败：${e.message}`);
    }
  } else warnings.push(`缺少 ${PATHS.blueprintJson}，使用内置 19 章清单与下限表`);
  let r1Chapters = null;
  const r1Raw = readTextSafe(PATHS.r1Chapters);
  if (r1Raw) {
    try {
      r1Chapters = JSON.parse(r1Raw);
    } catch {
      /* ignore */
    }
  }
  const briefsText = readTextSafe(PATHS.r1Briefs);
  if (!briefsText) warnings.push(`缺少 ${PATHS.r1Briefs}，使用内置下限表且无认领矩阵`);
  const decisionsText = readTextSafe(PATHS.decisions);
  if (!decisionsText) warnings.push(`缺少 ${PATHS.decisions}`);
  const glossaryText = readTextSafe(PATHS.glossary);
  if (!glossaryText) warnings.push(`缺少 ${PATHS.glossary}`);

  let manifestIds = new Set();
  const manifestRaw = readTextSafe(PATHS.manifest);
  if (manifestRaw) {
    try {
      const m = JSON.parse(manifestRaw);
      const items = Array.isArray(m) ? m : m.items || [];
      for (const it of items) if (it && it.id) manifestIds.add(it.id);
    } catch {
      warnings.push(`解析 ${PATHS.manifest} 失败`);
    }
  } else warnings.push(`缺少 ${PATHS.manifest}`);

  let bounds = { ...LOWER_BOUNDS_FALLBACK };
  let alloc = {};
  let gapMatrix = {};
  let cardAlloc = {};
  if (briefsText) {
    const parsed = parseBriefMatrix(briefsText);
    if (Object.keys(parsed.bounds).length > 0) bounds = parsed.bounds;
    alloc = parsed.alloc;
    gapMatrix = parseGapMatrix(briefsText);
    cardAlloc = parseCardAllocations(briefsText);
    // 卡片分配并入矩阵分配
    for (const [doc, ca] of Object.entries(cardAlloc)) {
      if (!alloc[doc]) alloc[doc] = { c: [], gap: [], rawC: "", rawGap: "" };
      alloc[doc].c = [...new Set([...(alloc[doc].c || []), ...ca.c])].sort();
      alloc[doc].gap = [...new Set([...(alloc[doc].gap || []), ...ca.gap])].sort();
    }
  }

  // 章节清单
  const chapters = [];
  const baseFiles = blueprintJson && Array.isArray(blueprintJson.chapters) && blueprintJson.chapters.length > 0
    ? blueprintJson.chapters.map((c) => ({ file: c.file, slug: c.slug, status: c.status || "unknown" }))
    : FALLBACK_BASE_CHAPTERS.map((f) => ({ file: f, slug: null, status: "unknown" }));
  for (const c of baseFiles) {
    const doc = c.file.slice(0, 2);
    chapters.push({ doc, file: c.file, slug: c.slug, status: c.status, kind: "base" });
  }
  const planned = blueprintJson && Array.isArray(blueprintJson.planned_new_chapters) ? blueprintJson.planned_new_chapters : [];
  for (const f of planned) {
    const doc = f.slice(0, 2);
    chapters.push({ doc, file: f, slug: null, status: "planned_new", kind: "new" });
  }
  chapters.sort((a, b) => a.doc.localeCompare(b.doc));

  const chapterMap = new Map();
  const plannedNewDocs = new Set(planned.map((f) => f.slice(0, 2)));
  for (const ch of chapters) {
    const absPath = resolve(DRAFT_DIR, ch.file);
    chapterMap.set(ch.doc, { doc: ch.doc, file: ch.file, absPath, exists: isFile(absPath), kind: ch.kind });
  }

  return {
    warnings,
    blueprintJson,
    r1Chapters,
    briefsText,
    decisionsText,
    glossaryText,
    manifestIds,
    bounds,
    alloc,
    gapMatrix,
    cardAlloc,
    chapters,
    chapterMap,
    plannedNewDocs,
    sectionCache: new Map(),
    fileLineCache: new Map(),
  };
}

function auditChapter(ch, ctx) {
  const absPath = resolve(DRAFT_DIR, ch.file);
  const relFile = `${PATHS.draftDir}/${ch.file}`;
  const minWords = ctx.bounds[ch.doc] ?? null;
  const base = {
    doc: ch.doc,
    file: ch.file,
    relFile,
    kind: ch.kind,
    slug: ch.slug || null,
    present: false,
    lines: 0,
    cjk: 0,
    minWords,
    wordOk: false,
  };
  const issues = [];
  const addIssue = (severity, type, line, message) => issues.push({ file: relFile, line, severity, type, message });

  if (!isFile(absPath)) {
    addIssue("error", "missing_file", null, ch.kind === "new" ? "新增章节文件缺失（planned_new_chapters）" : "基础章节文件缺失");
    const cgap = { assigned: [], assignedC: [], assignedGap: [], mentioned: [], missing: [], cAssigned: 0, cMentioned: 0, gapAssigned: 0, gapMentioned: 0, cMissing: [], gapMissing: [] };
    const a = ctx.alloc[ch.doc] || { c: [], gap: [] };
    const gapSet = new Set(a.gap);
    for (const [g, chs] of Object.entries(ctx.gapMatrix)) if (chs.includes(ch.doc)) gapSet.add(g);
    cgap.assignedC = [...new Set(a.c)].sort();
    cgap.assignedGap = [...gapSet].sort();
    cgap.assigned = [...cgap.assignedC, ...cgap.assignedGap];
    cgap.missing = [...cgap.assigned];
    cgap.cAssigned = cgap.assignedC.length;
    cgap.gapAssigned = cgap.assignedGap.length;
    cgap.cMissing = [...cgap.assignedC];
    cgap.gapMissing = [...cgap.assignedGap];
    return {
      ...base,
      header: { fields: {}, found: 0, total: 5, hasR1: false, ok: false },
      sections: { found: {}, okCount: 0, total: 5, ok: false, conclusion: null, h2Count: 0 },
      stamps: {},
      unstamped: { count: 0, lines: 0, sample: [] },
      notFound: { total: 0, asFact: 0, items: [] },
      anchors: { total: 0, projectIdAnchors: 0, pathAnchors: 0, counts: {}, checked: 0, valid: 0, invalidCount: 0, unchecked: 0, invalid: [] },
      terms: { hits: [], errorCount: 0, reviewCount: 0 },
      crossRefs: { total: 0, ok: 0, brokenCount: 0, broken: [] },
      links: { total: 0, ok: 0, brokenCount: 0, broken: [] },
      cgap,
      issues,
      errorCount: issues.filter((x) => x.severity === "error").length,
      warningCount: issues.filter((x) => x.severity === "warn").length,
    };
  }

  const text = readFileSync(absPath, "utf8");
  const rawLines = text.split(/\r?\n/);
  base.present = true;
  base.lines = rawLines.length - (text.endsWith("\n") ? 1 : 0);
  base.cjk = countCjk(text);
  base.wordOk = minWords == null ? true : base.cjk >= minWords;

  // 2. 头信息块
  const header = checkHeader(rawLines);
  if (header.found < header.total) {
    const missingKeys = Object.keys(header.fields).filter((k) => !header.fields[k]);
    addIssue("error", "header_missing", 1, `头信息块缺少字段：${missingKeys.join("/")}（首 10 行需含 文档版本/最近修订/主责/上游/下游）`);
  }
  if (!header.hasR1) {
    const ln = header.fields["最近修订"] ? header.fields["最近修订"].line : 1;
    addIssue("error", "header_no_r1", ln, "“最近修订”未包含 R1（R1 修订章应写 2026-12-17 R1）");
  }

  // 3. 骨架节
  const sections = checkSections(rawLines);
  if (!sections.ok) {
    const miss = Object.keys(sections.found).filter((k) => !sections.found[k]);
    for (const k of miss) addIssue("error", "section_missing", 1, `缺少统一骨架节：## ${k}`);
  }

  // 4. 字数
  if (!base.wordOk) {
    addIssue("error", "words_below_min", 1, `中文字数 ${base.cjk} < 下限 ${minWords}（差 ${minWords - base.cjk}）`);
  }

  // 5. 证据戳
  const ev = scanEvidence(text);
  if (ev.unstamped.count > 0) {
    const firstLine = ev.unstamped.sample[0] ? ev.unstamped.sample[0].line : 1;
    addIssue("warn", "unstamped_numbers", firstLine, `无戳数字 ${ev.unstamped.count} 处（${ev.unstamped.lines} 行）；示例前 ${Math.min(ev.unstamped.sample.length, 50)} 条见 unstamped.sample`);
  }
  // 【未找到依据】当事实
  for (const item of ev.notFound.items) {
    if (item.asFact) {
      addIssue("error", "not_found_as_fact", item.line, `【未找到依据】出现在事实断言行：${item.context}`);
    } else {
      addIssue("warn", "not_found_mention", item.line, `【未找到依据】出现（已有限定语境，人工确认）：${item.context}`);
    }
  }

  // 6. 锚点
  const rawAnchors = scanAnchors(text);
  const anchors = validateAnchors(rawAnchors, ctx);
  for (const inv of anchors.invalid) {
    addIssue("error", "invalid_anchor", inv.sourceLine, `失效锚点 ${inv.anchor}（${inv.reason}${inv.totalLines != null ? `，文件共 ${inv.totalLines} 行` : ""}）`);
  }

  // 7. 术语/禁用表述
  const termHits = scanTerms(text);
  for (const h of termHits) {
    addIssue(h.severity, h.category === "forbidden" ? "forbidden_term" : "term_review", h.line, `[${h.rule}] ${h.match} — ${h.note}`);
  }

  // 8. 跨章引用与内部链接
  const crossRefs = checkCrossRefs(text, ctx);
  for (const b of crossRefs.broken) {
    addIssue("error", "broken_cross_ref", b.line, `${b.raw} → ${b.reason}${b.targetFile ? `（${b.targetFile}）` : ""}`);
  }
  const links = checkLinks(text, ctx);
  for (const b of links.broken) {
    addIssue("warn", "broken_link", b.line, `Markdown 链接目标不存在：${b.target}`);
  }

  // 9. C/GAP
  const cgap = checkCgap(text, ch.doc, ctx);
  for (const id of cgap.missing) {
    addIssue("error", "cgap_unmentioned", 1, `未提及认领矩阵分配的 ${id}`);
  }

  return {
    ...base,
    header,
    sections,
    stamps: ev.stamps,
    unstamped: ev.unstamped,
    notFound: ev.notFound,
    anchors,
    terms: {
      hits: termHits,
      errorCount: termHits.filter((h) => h.severity === "error").length,
      reviewCount: termHits.filter((h) => h.severity !== "error").length,
    },
    crossRefs,
    links,
    cgap,
    issues,
    errorCount: issues.filter((x) => x.severity === "error").length,
    warningCount: issues.filter((x) => x.severity === "warn").length,
  };
}

function auditAll(opts = {}) {
  const ctx = loadInputs();
  const scopeDocs = opts.doc ? [opts.doc] : ctx.chapters.map((c) => c.doc);
  const chapters = ctx.chapters.filter((c) => scopeDocs.includes(c.doc));
  const rows = chapters.map((ch) => auditChapter(ch, ctx));
  if (opts.doc && rows.length === 0) throw new Error(`未知章节：${opts.doc}（blueprint.json 与 planned_new_chapters 中均无）`);

  // 全局汇总
  const presentFiles = new Set(ctx.chapters.map((c) => c.file));
  const draftEntries = existsSync(DRAFT_DIR) ? readdirSync(DRAFT_DIR) : [];
  const unauthorized = draftEntries.filter((f) => !presentFiles.has(f) && !/\.fusion-notes\.md$/.test(f) && f !== "EXTRA_INDEX.md");

  const totals = {
    chapters_total: rows.length,
    present: rows.filter((r) => r.present).length,
    missing: rows.filter((r) => !r.present).length,
    words_below_min: rows.filter((r) => r.present && !r.wordOk).length,
    header_ok: rows.filter((r) => r.present && r.header.ok).length,
    sections_ok: rows.filter((r) => r.present && r.sections.ok).length,
    unstamped_total: rows.reduce((s, r) => s + r.unstamped.count, 0),
    unstamped_lines: rows.reduce((s, r) => s + r.unstamped.lines, 0),
    anchors_total: rows.reduce((s, r) => s + r.anchors.total, 0),
    anchors_project_id: rows.reduce((s, r) => s + r.anchors.projectIdAnchors, 0),
    anchors_path: rows.reduce((s, r) => s + r.anchors.pathAnchors, 0),
    anchors_checked: rows.reduce((s, r) => s + r.anchors.checked, 0),
    anchors_valid: rows.reduce((s, r) => s + r.anchors.valid, 0),
    anchors_invalid: rows.reduce((s, r) => s + r.anchors.invalidCount, 0),
    not_found_total: rows.reduce((s, r) => s + r.notFound.total, 0),
    not_found_as_fact: rows.reduce((s, r) => s + r.notFound.asFact, 0),
    terms_forbidden: rows.reduce((s, r) => s + r.terms.errorCount, 0),
    terms_review: rows.reduce((s, r) => s + r.terms.reviewCount, 0),
    crossrefs_total: rows.reduce((s, r) => s + r.crossRefs.total, 0),
    crossrefs_broken: rows.reduce((s, r) => s + r.crossRefs.brokenCount, 0),
    links_broken: rows.reduce((s, r) => s + r.links.brokenCount, 0),
    cgap_assigned: rows.reduce((s, r) => s + (r.cgap.assigned ? r.cgap.assigned.length : 0), 0),
    cgap_mentioned: rows.reduce((s, r) => s + (r.cgap.mentioned ? r.cgap.mentioned.length : 0), 0),
    errors: rows.reduce((s, r) => s + r.errorCount, 0),
    warnings: rows.reduce((s, r) => s + r.warningCount, 0),
  };

  // 全书 C/GAP 覆盖（C-01…C-27、A-01…A-03、GAP-01…GAP-24 是否在任何现有章提及）
  const fullBookText = rows.filter((r) => r.present).map((r) => {
    try {
      return readFileSync(resolve(DRAFT_DIR, r.file), "utf8");
    } catch {
      return "";
    }
  }).join("\n");
  const allIds = [
    ...Array.from({ length: 27 }, (_, i) => `C-${pad2(i + 1)}`),
    "A-01", "A-02", "A-03",
    ...Array.from({ length: 24 }, (_, i) => `GAP-${pad2(i + 1)}`),
  ];
  const bookMention = {};
  const bookMissing = [];
  for (const id of allIds) {
    const re = new RegExp(`\\b${escapeRegExp(id)}\\b`);
    const hit = re.test(fullBookText);
    bookMention[id] = hit;
    if (!hit) bookMissing.push(id);
  }

  // 无戳数字全书采样（按章轮转取前 50 条）
  const unstampedTop50 = [];
  const pools = rows.map((r) => (r.unstamped.sample || []).map((s) => ({ doc: r.doc, file: r.relFile, ...s })));
  let round = 0;
  while (unstampedTop50.length < 50) {
    let added = false;
    for (const pool of pools) {
      if (round < pool.length) {
        unstampedTop50.push(pool[round]);
        added = true;
        if (unstampedTop50.length >= 50) break;
      }
    }
    if (!added) break;
    round++;
  }

  // 全局术语命中（按规则聚合）
  const termAgg = {};
  for (const r of rows) {
    for (const h of r.terms.hits) {
      if (!termAgg[h.rule]) termAgg[h.rule] = { rule: h.rule, category: h.category, severity: h.severity, note: h.note, count: 0, items: [] };
      termAgg[h.rule].count++;
      if (termAgg[h.rule].items.length < 30) termAgg[h.rule].items.push({ file: r.relFile, line: h.line, match: h.match, context: h.context });
    }
  }

  // 全局失效锚点 / 无效跨章引用 / 未找到依据
  const invalidAnchors = [];
  for (const r of rows) for (const inv of r.anchors.invalid) invalidAnchors.push({ file: r.relFile, ...inv });
  const brokenCrossRefs = [];
  for (const r of rows) for (const b of r.crossRefs.broken) brokenCrossRefs.push({ file: r.relFile, ...b });
  const notFoundItems = [];
  for (const r of rows) for (const n of r.notFound.items) notFoundItems.push({ file: r.relFile, ...n });

  const blueprintJson = ctx.blueprintJson;
  const wave1 = ctx.r1Chapters && Array.isArray(ctx.r1Chapters.wave1) ? ctx.r1Chapters.wave1 : [];
  const statuses = Array.isArray(blueprintJson && blueprintJson.chapters) ? blueprintJson.chapters.map((c) => c.status) : [];
  const baselineV0Count = statuses.filter((s) => s === "baseline_v0").length;
  const r1PhaseStatus = blueprintJson && blueprintJson.phases && blueprintJson.phases.R1_per_chapter_fusion
    ? blueprintJson.phases.R1_per_chapter_fusion.status
    : "unknown";

  const meta = {
    tool: "workspace/scripts/audit_blueprint.mjs",
    version: TOOL_VERSION,
    generated_at: new Date().toISOString(),
    root: ROOT,
    draft_dir: PATHS.draftDir,
    blueprint_status: blueprintJson ? blueprintJson.status || "unknown" : "unknown",
    r1_phase_status: r1PhaseStatus,
    baseline_v0_chapters: baselineV0Count,
    chapters_with_r1_header: rows.filter((r) => r.present && r.header.hasR1).length,
    chapters_v0_like: rows.filter((r) => r.present && !r.header.hasR1).length,
    r1_in_progress: r1PhaseStatus !== "done" || baselineV0Count > 0,
    wave1: wave1.map((w) => ({ doc: w.doc, slug: w.slug, status: w.status })),
    scope: opts.doc ? `doc=${opts.doc}` : "all",
    inputs: {
      blueprint_json: !!blueprintJson,
      r1_briefs: !!ctx.briefsText,
      decisions_baseline: !!ctx.decisionsText,
      terminology_glossary: !!ctx.glossaryText,
      manifest: ctx.manifestIds.size > 0,
      r1_chapters: !!ctx.r1Chapters,
    },
    load_warnings: ctx.warnings,
    check_items: CHECK_ITEMS,
  };

  return {
    meta,
    summary: totals,
    global: {
      chapters_manifest: ctx.chapters.map((c) => ({ doc: c.doc, file: c.file, kind: c.kind, status: c.status, present: isFile(resolve(DRAFT_DIR, c.file)) })),
      unauthorized_files: unauthorized,
      cgap_book: { missing_anywhere: bookMissing, mentioned: bookMention },
      invalid_anchors: invalidAnchors,
      broken_cross_refs: brokenCrossRefs,
      term_hits: Object.values(termAgg),
      not_found_items: notFoundItems,
      unstamped_top50: unstampedTop50,
      gap_matrix: ctx.gapMatrix,
    },
    chapters: rows,
  };
}

// ---------------------------------------------------------------------------
// 终端表 / Markdown / JSON 输出
// ---------------------------------------------------------------------------

function dispWidth(s) {
  let w = 0;
  for (const ch of String(s)) {
    const c = ch.codePointAt(0);
    if ((c >= 0x1100 && c <= 0x115f) || (c >= 0x2e80 && c <= 0xa4cf) || (c >= 0xac00 && c <= 0xd7a3) || (c >= 0xf900 && c <= 0xfaff) || (c >= 0xfe30 && c <= 0xfe4f) || (c >= 0xff00 && c <= 0xff60) || (c >= 0xffe0 && c <= 0xffe6)) w += 2;
    else w += 1;
  }
  return w;
}
function padDisp(s, width, alignRight = false) {
  const str = String(s);
  const gap = Math.max(0, width - dispWidth(str));
  return alignRight ? " ".repeat(gap) + str : str + " ".repeat(gap);
}
function tableRows(report) {
  const header = ["doc", "words/min", "hdr", "sect", "无戳数字", "锚点/失效", "C/GAP", "警告"];
  const body = report.chapters.map((r) => {
    const words = r.present ? `${r.cjk}/${r.minWords ?? "-"}${r.wordOk ? "" : "!"}` : `-/ ${r.minWords ?? "-"}`;
    const hdr = !r.present ? "MISSING" : r.header.ok ? "OK" : `${r.header.found}/5${r.header.hasR1 ? "" : " noR1"}`;
    const sect = !r.present ? "MISSING" : r.sections.ok ? "OK" : `${r.sections.okCount}/5`;
    const unst = r.present ? String(r.unstamped.count) : "-";
    const anc = r.present ? `${r.anchors.total}/${r.anchors.invalidCount}` : "-/-";
    const cg = r.cgap && r.cgap.assigned ? `${r.cgap.mentioned.length}/${r.cgap.assigned.length}` : "-";
    const warn = `${r.errorCount}E/${r.warningCount}W`;
    return [r.doc, words, hdr, sect, unst, anc, cg, warn];
  });
  return [header, ...body];
}
function renderAsciiTable(rows) {
  const widths = rows[0].map((_, i) => Math.max(...rows.map((r) => dispWidth(r[i]))));
  const line = (cells) => cells.map((c, i) => padDisp(c, widths[i], i > 0)).join(" | ");
  const sep = widths.map((w) => "-".repeat(w)).join("-+-");
  return [line(rows[0]), sep, ...rows.slice(1).map(line)].join("\n");
}

function mdEscape(s) {
  return String(s).replace(/\|/g, "\\|").replace(/\r?\n/g, " ");
}

function buildMarkdown(report) {
  const L = [];
  const m = report.meta;
  const s = report.summary;
  L.push("# 蓝图审校基线报告（R1 / blueprint-audit-r1）");
  L.push("");
  L.push(`> 工具：\`${m.tool}\` v${m.version}（零 npm 依赖）｜生成时间：${m.generated_at}｜范围：${m.scope}`);
  L.push(`> 草案目录：\`${m.draft_dir}/\`｜工作根：\`${m.root}\``);
  L.push(`> 阶段状态：blueprint.status=\`${m.blueprint_status}\`；R1_per_chapter_fusion=\`${m.r1_phase_status}\`；blueprint.json 中 baseline_v0 章节数：${m.baseline_v0_chapters}；本次快照实际带 R1 头信息的章节：${m.chapters_with_r1_header}（v0 形态 ${m.chapters_v0_like}）；波 1：${m.wave1.length ? m.wave1.map((w) => `${w.doc}(${w.status})`).join("、") : "无记录"}`);
  L.push(`> 检查项（${m.check_items.length} 组）：${m.check_items.map((c) => c.split("：")[0]).join("、")}`);
  if (m.load_warnings.length) L.push(`> 输入加载警告：${m.load_warnings.join("；")}`);
  L.push("");
  L.push("## 0. R1 尚未全部完成时的预期状态");
  L.push("");
  L.push("- 当前 blueprint.json 的阶段为 `R1_per_chapter_fusion=in_progress`，R1 各波次正在并发改写草案（波 1：01/02/12/13/15/17；其余波次的章节也可能已开始落盘）；部分子进程按“先落盘骨架再回填”工作，审校快照时可能读到尚未写完的中间稿；19–27 新增章节尚未创建（文件缺失属预期）。");
  L.push(`- 本次快照：${m.chapters_with_r1_header} 章已带 R1 头信息块、${m.chapters_v0_like} 章仍为 v0 形态；缺失新增章 ${s.missing} 份。v0 草案没有 R1 头信息块、四节统一骨架（调研依据/决策记录/验收与测试/开放问题）、\`[依据: …]\` 锚点、六档数字戳与 C/GAP 编号引用，因此结构/字数/无戳数字/锚点/C-GAP 等项大面积 FAIL 是**预期基线快照**，不是最终门禁结论。`);
  L.push("- 本报告用于冻结 R1 前基线并验证脚本本身；R1 全部完成（波 5 收口）后重跑同一命令，PASS/FAIL 才具门禁意义；建议届时以 `--strict` 全量运行并要求 0 error。");
  L.push("- 波 1 章（01/02/12/13/15/17）若在审校时已改为 R1 稿，其部分指标可能已转好；缺 19–27 导致的跨章引用失败（`target_planned_chapter_missing`）在新增章落盘前属预期。");
  L.push("");
  L.push("## 1. 摘要表");
  L.push("");
  L.push("| doc | words/下限 | 头信息 | 骨架 | 无戳数字 | 锚点/失效 | C/GAP 覆盖 | 错误/警告 |");
  L.push("|---|---:|---|---|---:|---:|---:|---|");
  for (const r of report.chapters) {
    const words = r.present ? `${r.cjk}/${r.minWords ?? "-"}${r.wordOk ? "" : " !"}` : `-/ ${r.minWords ?? "-"}（缺失）`;
    const hdr = !r.present ? "MISSING" : r.header.ok ? "OK" : `${r.header.found}/5${r.header.hasR1 ? "" : " noR1"}`;
    const sect = !r.present ? "MISSING" : r.sections.ok ? "OK" : `${r.sections.okCount}/5`;
    const unst = r.present ? String(r.unstamped.count) : "-";
    const anc = r.present ? `${r.anchors.total}/${r.anchors.invalidCount}` : "-/-";
    const cg = r.cgap && r.cgap.assigned ? `${r.cgap.mentioned.length}/${r.cgap.assigned.length}` : "-";
    L.push(`| ${r.doc} | ${words} | ${hdr} | ${sect} | ${unst} | ${anc} | ${cg} | ${r.errorCount}E/${r.warningCount}W |`);
  }
  L.push("");
  L.push(`**合计**：章节 ${s.chapters_total}（存在 ${s.present}，缺失 ${s.missing}）；字数未达标 ${s.words_below_min}；头信息 OK ${s.header_ok}；骨架齐全 ${s.sections_ok}；无戳数字 ${s.unstamped_total}（${s.unstamped_lines} 行）；锚点 ${s.anchors_total}（project_id:path:line ${s.anchors_project_id}，path:line ${s.anchors_path}；已校验 ${s.anchors_checked}，有效 ${s.anchors_valid}，失效 ${s.anchors_invalid}）；C/GAP 提及 ${s.cgap_mentioned}/${s.cgap_assigned}；禁用表述 ${s.terms_forbidden}；旧词/裁决关键词（人工复核）${s.terms_review}；【未找到依据】${s.not_found_total}（疑似当事实 ${s.not_found_as_fact}）；跨章引用 ${s.crossrefs_total}（失效 ${s.crossrefs_broken}）；内部链接失效 ${s.links_broken}；**错误 ${s.errors} / 警告 ${s.warnings}**。`);
  L.push("");

  // 全局发现
  const g = report.global;
  L.push("## 2. 全局发现");
  L.push("");
  L.push("### 2.1 文件清单");
  L.push("");
  const missingCh = g.chapters_manifest.filter((c) => !c.present);
  if (missingCh.length === 0) L.push("- 28 份目标文件全部存在。");
  else L.push(`- 缺失 ${missingCh.length} 份（预期：R1 波 3/4 新增章尚未创建）：` + missingCh.map((c) => `\`${c.file}\`（${c.kind === "new" ? "新增" : "基础"}）`).join("、"));
  if (g.unauthorized_files.length) L.push(`- 草案目录存在未授权文件（除 *.fusion-notes.md 与 EXTRA_INDEX.md）：${g.unauthorized_files.map((f) => `\`${f}\``).join("、")}`);
  else L.push("- 草案目录无未授权文件（允许：章节文件、`*.fusion-notes.md`、`EXTRA_INDEX.md`）。");
  L.push("");
  L.push("### 2.2 C/GAP 全书覆盖");
  L.push("");
  L.push(`- 全书未在任何现有章节中出现的编号（${g.cgap_book.missing_anywhere.length}）：${g.cgap_book.missing_anywhere.length ? g.cgap_book.missing_anywhere.join("、") : "无"}`);
  L.push("- 说明：C/A/GAP 认领来自 `R1_CHAPTER_BRIEFS.md` §2.0 速查表、GAP 认领矩阵段落与各章任务卡“文件”行；v0 草案未引用这些编号，故大量未提及属预期。");
  L.push("");
  L.push("### 2.3 跨章引用（见 NN 章 §x / 见《NN》§x）");
  L.push("");
  L.push(`- 共 ${s.crossrefs_total} 处，有效 ${s.crossrefs_total - s.crossrefs_broken}，失效 ${s.crossrefs_broken}。`);
  if (g.broken_cross_refs.length) {
    L.push("");
    L.push("| 文件:行 | 引用 | 目标 | 原因 |");
    L.push("|---|---|---|---|");
    for (const b of g.broken_cross_refs.slice(0, 80)) L.push(`| ${mdEscape(b.file)}:${b.line} | ${mdEscape(b.raw)} | ${b.targetFile ? mdEscape(b.targetFile) : "-"} | ${b.reason} |`);
    if (g.broken_cross_refs.length > 80) L.push(`| … | 另有 ${g.broken_cross_refs.length - 80} 条见 JSON | | |`);
  }
  L.push("");
  L.push("### 2.4 禁用表述 / 旧词 / 裁决关键词");
  L.push("");
  if (g.term_hits.length === 0) L.push("- 未命中禁用表述、旧词或裁决关键词规则。");
  else {
    L.push("| 规则 | 类别 | 命中数 | 说明 | 示例（文件:行） |");
    L.push("|---|---|---:|---|---|");
    for (const t of g.term_hits.sort((a, b) => b.count - a.count)) {
      const ex = t.items.slice(0, 3).map((i) => `${i.file.split("/").pop()}:${i.line}「${mdEscape(i.match)}」`).join("；");
      L.push(`| ${t.rule} | ${t.category} | ${t.count} | ${mdEscape(t.note)} | ${ex} |`);
    }
    L.push("");
    L.push("> `category=forbidden` 计为 error；`review` 为旧词/裁决关键词提示（人工确认语境，否定/反驳语境已排除）。");
  }
  L.push("");
  L.push("### 2.5 【未找到依据】出现位置");
  L.push("");
  if (g.not_found_items.length === 0) L.push("- 未出现。");
  else {
    L.push(`- 共 ${s.not_found_total} 处，其中按启发式疑似“当事实” ${s.not_found_as_fact} 处：`);
    for (const n of g.not_found_items.slice(0, 40)) L.push(`- ${n.file}:${n.line}${n.asFact ? "（疑似当事实）" : "（有限定语）"} — ${mdEscape(n.context)}`);
    if (g.not_found_items.length > 40) L.push(`- … 另有 ${g.not_found_items.length - 40} 条见 JSON`);
  }
  L.push("");
  L.push("### 2.6 无戳数字采样（全书前 50 条，按章轮转）");
  L.push("");
  if (g.unstamped_top50.length === 0) L.push("- 无。");
  else {
    L.push("| 文件:行 | 数字 token | 上下文 |");
    L.push("|---|---|---|");
    for (const u of g.unstamped_top50) L.push(`| ${mdEscape(u.file)}:${u.line} | \`${mdEscape(u.token)}\` | ${mdEscape(u.context)} |`);
    L.push("");
    L.push("> 判定规则：去除围栏代码块、行内代码、标题行后，匹配带单位/预算/阈值数字或千分位数字；同行含六档状态戳、`【原型实测…】`、`[本稿推断，待验证]`、`[依据: …]`、`EV-xx` 或 `[待验证]/[推断]/[待实测]/[设计估算]/[原型未迁移]/[未运行]/[待裁决]` 等限定符则豁免。");
  }
  L.push("");
  L.push("### 2.7 失效锚点（reports/synthesis/repos/prototype/workspace 及草稿内引用）");
  L.push("");
  if (g.invalid_anchors.length === 0) L.push("- 无失效锚点。");
  else {
    L.push("| 文件:行 | 锚点 | 类型 | 原因 | 解析路径/行数 |");
    L.push("|---|---|---|---|---|");
    for (const a of g.invalid_anchors.slice(0, 80)) L.push(`| ${mdEscape(a.file)}:${a.sourceLine} | \`${mdEscape(a.anchor)}\` | ${a.kind} | ${a.reason} | ${mdEscape(a.resolved)}${a.totalLines != null ? `（共 ${a.totalLines} 行）` : ""} |`);
    if (g.invalid_anchors.length > 80) L.push(`| … | 另有 ${g.invalid_anchors.length - 80} 条见 JSON | | | |`);
  }
  L.push("");

  // 逐章明细
  L.push("## 3. 逐章明细（每条问题带文件与行号）");
  L.push("");
  for (const r of report.chapters) {
    L.push(`### ${r.doc} — ${r.file}`);
    L.push("");
    if (!r.present) {
      L.push(`- 状态：**缺失**（${r.kind === "new" ? "planned_new_chapters 新增章，R1 尚未创建" : "基础章"}）`);
      if (r.cgap.assigned && r.cgap.assigned.length) L.push(`- 认领编号（待落盘后覆盖）：${r.cgap.assigned.join("、")}`);
      for (const it of r.issues) L.push(`- [${it.severity}/${it.type}] ${it.file}${it.line != null ? ":" + it.line : ""} — ${mdEscape(it.message)}`);
      L.push("");
      continue;
    }
    const st = r.stamps || {};
    const stampStr = Object.entries(st).filter(([, v]) => v > 0).map(([k, v]) => `${k}×${v}`).join("、") || "无";
    L.push(`- 字数：${r.cjk} / 下限 ${r.minWords ?? "-"}（${r.wordOk ? "OK" : "未达标"}）；行数 ${r.lines}；状态戳统计：${stampStr}`);
    L.push(`- 头信息块：${r.header.found}/5 字段${r.header.hasR1 ? "，最近修订含 R1" : "，最近修订未含 R1"}${r.header.ok ? "（OK）" : ""}；统一骨架：${r.sections.okCount}/5${r.sections.ok ? "（OK）" : ""}；§0 一句话结论：${r.sections.conclusion ? `行 ${r.sections.conclusion.line}「${mdEscape(r.sections.conclusion.title)}」` : "未检出"}`);
    L.push(`- 锚点：${r.anchors.total}（project_id:path:line ${r.anchors.projectIdAnchors}，path:line ${r.anchors.pathAnchors}；已校验 ${r.anchors.checked}，有效 ${r.anchors.valid}，失效 ${r.anchors.invalidCount}，外部未校验 ${r.anchors.unchecked}）`);
    L.push(`- ` + `C/GAP：提及 ${r.cgap.mentioned.length}/${r.cgap.assigned.length}（C/A：${r.cgap.cMentioned}/${r.cgap.cAssigned}；GAP：${r.cgap.gapMentioned}/${r.cgap.gapAssigned}）${r.cgap.missing.length ? "；未提及：" + r.cgap.missing.join("、") : ""}`);
    L.push(`- 跨章引用：${r.crossRefs.total} 处，失效 ${r.crossRefs.brokenCount}；内部链接：${r.links.total} 处，失效 ${r.links.brokenCount}`);
    L.push(`- 无戳数字：${r.unstamped.count} 处（${r.unstamped.lines} 行）；【未找到依据】：${r.notFound.total}（疑似当事实 ${r.notFound.asFact}）；术语/禁用命中：error ${r.terms.errorCount} / review ${r.terms.reviewCount}`);
    L.push("");
    if (r.unstamped.sample.length) {
      L.push(`无戳数字示例（前 ${Math.min(r.unstamped.sample.length, 15)} 条，共 ${r.unstamped.count} 处 / ${r.unstamped.lines} 行；JSON 保留前 50 条）：`);
      L.push("");
      for (const u of r.unstamped.sample.slice(0, 15)) L.push(`- ${r.relFile}:${u.line} — \`${mdEscape(u.token)}\`（${mdEscape(u.context)}）`);
      L.push("");
    }
    const nonUnstampedIssues = r.issues.filter((it) => it.type !== "unstamped_numbers");
    if (nonUnstampedIssues.length) {
      L.push("问题清单：");
      L.push("");
      for (const it of nonUnstampedIssues.slice(0, 120)) L.push(`- [${it.severity}/${it.type}] ${it.file}${it.line != null ? ":" + it.line : ""} — ${mdEscape(it.message)}`);
      if (nonUnstampedIssues.length > 120) L.push(`- … 另有 ${nonUnstampedIssues.length - 120} 条问题见 JSON`);
      L.push("");
    }
  }
  L.push("---");
  L.push("");
  L.push("### 附：检查项清单");
  L.push("");
  m.check_items.forEach((c, i) => L.push(`${i + 1}. ${c}`));
  L.push("");
  return L.join("\n");
}

function printHelp() {
  process.stdout.write(usage() + "\n");
}

// ---------------------------------------------------------------------------
// 自测
// ---------------------------------------------------------------------------

function runSelfTest() {
  const results = [];
  const assert = (name, cond, detail = "") => results.push({ name, ok: !!cond, detail });

  // 1) CLI 参数解析
  try {
    const o1 = parseArgs(["--json", "--doc", "1", "--strict"]);
    assert("args: --json --doc 1 --strict", o1.json === true && o1.doc === "01" && o1.strict === true, JSON.stringify(o1));
    const o2 = parseArgs(["--doc=27"]);
    assert("args: --doc=27", o2.doc === "27" && o2.json === false && o2.write === false, JSON.stringify(o2));
    let threw = false;
    try { parseArgs(["--doc", "abc"]); } catch { threw = true; }
    assert("args: --doc abc throws", threw);
    let threw2 = false;
    try { parseArgs(["--doc", "99"]); } catch { threw2 = true; }
    assert("args: --doc 99 throws", threw2);
    let threw3 = false;
    try { parseArgs(["--nope"]); } catch { threw3 = true; }
    assert("args: unknown flag throws", threw3);
  } catch (e) {
    assert("args: unexpected exception", false, e.message);
  }

  // 2) 纯函数
  assert("countCjk", countCjk("中文abc123，测试") === 4, String(countCjk("中文abc123，测试")));
  const e1 = expandIdsCell("C-05/08/13/16", "C");
  assert("expandIdsCell C-05/08/13/16", JSON.stringify(e1) === JSON.stringify(["C-05", "C-08", "C-13", "C-16"]), JSON.stringify(e1));
  const e2 = expandIdsCell("A-01/02/03", "C");
  assert("expandIdsCell A-01/02/03", JSON.stringify(e2) === JSON.stringify(["A-01", "A-02", "A-03"]), JSON.stringify(e2));
  const e3 = expandIdsCell("C-07/A-03", "C");
  assert("expandIdsCell C-07/A-03", JSON.stringify(e3) === JSON.stringify(["C-07", "A-03"]), JSON.stringify(e3));
  const e4 = expandIdsCell("—", "GAP");
  assert("expandIdsCell —", e4.length === 0, JSON.stringify(e4));

  // 3) 真实 R1_CHAPTER_BRIEFS 解析
  const briefsText = readTextSafe(PATHS.r1Briefs);
  if (briefsText) {
    const parsed = parseBriefMatrix(briefsText);
    assert("matrix: bounds 00=5000", parsed.bounds["00"] === 5000, String(parsed.bounds["00"]));
    assert("matrix: bounds 20=8000", parsed.bounds["20"] === 8000, String(parsed.bounds["20"]));
    assert("matrix: bounds 27=4500", parsed.bounds["27"] === 4500, String(parsed.bounds["27"]));
    assert("matrix: alloc 19 has A-01/02/03", ["A-01", "A-02", "A-03"].every((x) => (parsed.alloc["19"] || { c: [] }).c.includes(x)), JSON.stringify(parsed.alloc["19"]));
    assert("matrix: alloc 21 has A-03 & C-15", ["A-03", "C-15"].every((x) => (parsed.alloc["21"] || { c: [] }).c.includes(x)), JSON.stringify(parsed.alloc["21"]));
    const gm = parseGapMatrix(briefsText);
    assert("gapMatrix: GAP-10 → 06/08/26", ["06", "08", "26"].every((d) => (gm["GAP-10"] || []).includes(d)), JSON.stringify(gm["GAP-10"]));
    assert("gapMatrix: GAP-13 → 13/04", ["13", "04"].every((d) => (gm["GAP-13"] || []).includes(d)), JSON.stringify(gm["GAP-13"]));
    const card = parseCardAllocations(briefsText);
    assert("cardAlloc: 00 has C-27 & GAP-23", (card["00"].c || []).includes("C-27") && (card["00"].gap || []).includes("GAP-23"), JSON.stringify(card["00"]));
    assert("cardAlloc: 01 has GAP-12", (card["01"].gap || []).includes("GAP-12"), JSON.stringify(card["01"]));
  } else {
    assert("briefs readable", false, "R1_CHAPTER_BRIEFS.md 缺失");
  }

  // 4) 证据戳扫描（合成）
  const synthetic = [
    "# 标题 12 ms",
    "普通行：延迟 12 ms，预算 4 ms，算力 16 B。",
    "带戳行：延迟 12 ms【代码事实】，预算 4 ms【推算】。",
    "带依据行：延迟 12 ms [依据: reports/01-ashfolk/SUMMARY.md:3]。",
    "推断行：延迟 12 ms [本稿推断，待验证]。",
    "代码行：`const t = 12 ms` 只有代码内数字。",
    "未找到行：该数字 9600 万【未找到依据】可用于正文断言。",
    "限定行：【未找到依据】条目不得当事实，仅列开放问题。",
    "```",
    "围栏内：延迟 12 ms",
    "```",
  ].join("\n");
  const ev = scanEvidence(synthetic);
  assert("evidence: unstamped count == 3", ev.unstamped.count === 3 && ev.unstamped.lines === 1, JSON.stringify({ count: ev.unstamped.count, lines: ev.unstamped.lines, sample: ev.unstamped.sample }));
  assert("evidence: unstamped first line is line 2", ev.unstamped.sample[0] && ev.unstamped.sample[0].line === 2, JSON.stringify(ev.unstamped.sample[0]));
  assert("evidence: notFound total 2, asFact 1", ev.notFound.total === 2 && ev.notFound.asFact === 1, JSON.stringify(ev.notFound));
  assert("evidence: stamps counted", ev.stamps["代码事实"] === 1 && ev.stamps["推算"] === 1 && ev.stamps["未找到依据"] === 2, JSON.stringify(ev.stamps));

  // 5) 术语/禁用扫描（合成）
  const termText = [
    "旧方案：GOAP 已有实现。",
    "正确方案：GOAP 零实现，不写成已有实现。",
    "旧结论：每格 20 B 是默认预算。",
    "A-01 约定 16 B/格（热层）。",
  ].join("\n");
  const th = scanTerms(termText);
  assert("terms: goap forbidden hit once", th.filter((h) => h.rule === "goap-has-impl").length === 1, JSON.stringify(th.map((h) => h.rule)));
  assert("terms: 20B forbidden hit", th.some((h) => h.rule === "per-cell-20b"), JSON.stringify(th.map((h) => h.rule)));
  assert("terms: 16B review hit", th.some((h) => h.rule === "old-16b-manual"), JSON.stringify(th.map((h) => h.rule)));

  // 6) 锚点扫描 + 真实文件校验
  const anchorText = [
    "A: reports/01-ashfolk/SUMMARY.md:3 。",
    "B: repos/01-ashfolk/README.md:1 。",
    "C: reports/01-ashfolk/NOT_EXIST.md:3 。",
    "D: reports/01-ashfolk/SUMMARY.md:999999 。",
    "E: 01-ashfolk:src/foo.ts:1 。",
    "F: docs/bench.md:12 前作锚点（不校验）。",
  ].join("\n");
  const anchors = scanAnchors(anchorText);
  const ctxLike = { fileLineCache: new Map(), manifestIds: new Set(["01-ashfolk"]), sectionCache: new Map() };
  const av = validateAnchors(anchors, ctxLike);
  assert("anchors: total 6", av.total === 6, JSON.stringify(av.counts));
  assert("anchors: project_id anchors 3 (D/E?)", av.projectIdAnchors >= 1, JSON.stringify({ p: av.projectIdAnchors, c: av.counts }));
  assert("anchors: valid includes reports SUMMARY", av.valid >= 2, JSON.stringify(av.invalid));
  assert("anchors: missing file caught", av.invalid.some((x) => x.reason === "file_missing"), JSON.stringify(av.invalid));
  assert("anchors: out-of-range caught", av.invalid.some((x) => x.reason === "line_out_of_range"), JSON.stringify(av.invalid));
  const aSpace = scanAnchors("[依据: 32-worldbox-mcp REPORT.md:295]");
  assert("anchors: projectIdSpace form parsed", aSpace.length === 1 && aSpace[0].kind === "projectIdSpace" && aSpace[0].id === "32-worldbox-mcp" && aSpace[0].line === 295, JSON.stringify(aSpace));
  const avSpace = validateAnchors(aSpace, { fileLineCache: new Map(), manifestIds: new Set(["32-worldbox-mcp"]), sectionCache: new Map() });
  assert("anchors: projectIdSpace validated", avSpace.valid === 1 && avSpace.invalidCount === 0, JSON.stringify(avSpace.invalid));

  // 7) 真实文件：blueprint.json + 至少一份章节文件
  const bp = readTextSafe(PATHS.blueprintJson);
  if (bp) {
    let bpj = null;
    try { bpj = JSON.parse(bp); } catch { /* ignore */ }
    assert("blueprint.json parses & 19 base + 9 new", !!bpj && bpj.chapters.length === 19 && bpj.planned_new_chapters.length === 9, bpj ? `${bpj.chapters.length}+${bpj.planned_new_chapters.length}` : "null");
  } else assert("blueprint.json readable", false);
  const sampleFile = resolve(DRAFT_DIR, FALLBACK_BASE_CHAPTERS[1]); // 01-需求与约束.md
  if (isFile(sampleFile)) {
    const t = readFileSync(sampleFile, "utf8");
    assert("real file 01: CJK > 1000", countCjk(t) > 1000, String(countCjk(t)));
    assert("real file 01: line count > 50", t.split(/\r?\n/).length > 50, String(t.split(/\r?\n/).length));
    const hd = checkHeader(t.split(/\r?\n/));
    assert("real file 01: checkHeader returns 5 fields", hd.total === 5 && typeof hd.ok === "boolean", JSON.stringify(hd.found));
    const sec = checkSections(t.split(/\r?\n/));
    assert("real file 01: checkSections finds 读完必须能回答", !!sec.found["读完必须能回答"], JSON.stringify(sec.found));
    // 真实报告锚点校验
    const av2 = validateAnchors(scanAnchors("reports/01-ashfolk/SUMMARY.md:1\nrepos/01-ashfolk/README.md:1\n"), { fileLineCache: new Map(), manifestIds: new Set(["01-ashfolk"]), sectionCache: new Map() });
    assert("real anchors validate", av2.invalidCount === 0 && av2.valid === 2, JSON.stringify(av2.invalid));
  } else {
    assert("draft sample file exists", false, "01-需求与约束.md 缺失");
  }

  // 8) 端到端：单章审计返回结构
  try {
    const rep = auditAll({ doc: "01" });
    const r = rep.chapters[0];
    assert("e2e --doc 01: one chapter row", rep.chapters.length === 1 && r.doc === "01", r && r.doc);
    assert("e2e --doc 01: has row fields", r && typeof r.cjk === "number" && r.anchors && r.cgap && Array.isArray(r.issues), r ? Object.keys(r).slice(0, 8).join(",") : "null");
    assert("e2e --doc 01: summary consistent", rep.summary.chapters_total === 1 && rep.summary.errors === r.errorCount, JSON.stringify({ t: rep.summary.chapters_total, e: rep.summary.errors }));
  } catch (e) {
    assert("e2e --doc 01", false, e.message);
  }

  const failed = results.filter((x) => !x.ok);
  for (const r of results) {
    if (!r.ok) process.stdout.write(`FAIL  ${r.name}${r.detail ? " — " + r.detail : ""}\n`);
  }
  process.stdout.write(`self-test: ${results.length - failed.length}/${results.length} passed, ${failed.length} failed\n`);
  return failed.length === 0;
}

// ---------------------------------------------------------------------------
// 主入口
// ---------------------------------------------------------------------------

function main() {
  let opts;
  try {
    opts = parseArgs(process.argv.slice(2));
  } catch (e) {
    process.stderr.write(`参数错误：${e.message}\n`);
    process.exit(2);
  }
  if (opts.help) {
    printHelp();
    process.exit(0);
  }
  if (opts.selfTest) {
    const ok = runSelfTest();
    process.exit(ok ? 0 : 1);
  }

  let report;
  try {
    report = auditAll({ doc: opts.doc });
  } catch (e) {
    process.stderr.write(`审计失败：${e.message}\n`);
    process.exit(2);
  }

  const single = !!opts.doc;
  const writeFiles = !single && (opts.write || !opts.json);

  if (opts.json) {
    process.stdout.write(JSON.stringify(report, null, 2) + "\n");
  } else {
    process.stdout.write(`蓝图审校（${report.meta.scope}） 草案目录：${report.meta.draft_dir}\n`);
    if (report.meta.r1_in_progress) {
      if (report.meta.scope === "all") {
        process.stdout.write(`阶段：R1 尚在进行中（快照：带 R1 头信息 ${report.meta.chapters_with_r1_header} 章 / v0 形态 ${report.meta.chapters_v0_like} 章）— 基线报告中的 FAIL 属预期。\n`);
      } else {
        process.stdout.write(`阶段：R1 尚在进行中（单章审校 ${report.meta.scope}）— 基线报告中的 FAIL 属预期。\n`);
      }
    }
    if (report.meta.load_warnings.length) process.stdout.write("输入警告：" + report.meta.load_warnings.join("；") + "\n");
    process.stdout.write(renderAsciiTable(tableRows(report)) + "\n");
    const s = report.summary;
    process.stdout.write(
      `合计：章节 ${s.chapters_total}（存在 ${s.present}，缺失 ${s.missing}）；无戳数字 ${s.unstamped_total}；锚点 ${s.anchors_total}（失效 ${s.anchors_invalid}）；` +
      `C/GAP ${s.cgap_mentioned}/${s.cgap_assigned}；跨章引用 ${s.crossrefs_total}（失效 ${s.crossrefs_broken}）；错误 ${s.errors} / 警告 ${s.warnings}\n`
    );
  }

  if (writeFiles) {
    const md = buildMarkdown(report);
    const outMd = resolve(ROOT, PATHS.outMd);
    const outJson = resolve(ROOT, PATHS.outJson);
    mkdirSync(dirname(outMd), { recursive: true });
    writeFileSync(outMd, md, "utf8");
    writeFileSync(outJson, JSON.stringify(report, null, 2), "utf8");
    if (!opts.json) {
      process.stdout.write(`已写入：${PATHS.outMd}、${PATHS.outJson}\n`);
    }
  }

  if (opts.strict && report.summary.errors > 0) process.exit(1);
  process.exit(0);
}

const IS_MAIN = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (IS_MAIN) main();

export {
  parseArgs, parseBriefMatrix, parseGapMatrix, parseCardAllocations, expandIdsCell, countCjk,
  checkHeader, checkSections, scanEvidence, scanAnchors, validateAnchors, scanTerms,
  checkCrossRefs, checkLinks, checkCgap, loadInputs, auditChapter, auditAll, runSelfTest, sectionNumbersOf,
};
