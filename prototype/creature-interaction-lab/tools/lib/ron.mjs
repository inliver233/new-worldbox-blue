// ron.mjs — 最小 RON 子集解析器（零依赖，Node 24）
// 覆盖 content/ 与 blueprint sample 实际用到的语法：
//   - 结构体：Tag(field: value, ...) 与匿名 (field: value, ...)
//   - 元组变体：Plant("grass") / Dice(1, 8, 2) / Some("deer")
//   - 命名参数变体：Derived(from: "tpl_x") / PickNeighbor(radius: 1, ...) → struct with tag
//   - 列表：[...]；map：{...}；字符串（含转义）；整数/浮点/负号；枚举单元名（Stat, Fruit, Handwritten, none）
//   - 注释：// 行注释、/* 块注释 */（可嵌套不支持，与 RON 默认一致）
// 返回 AST 节点：
//   { t:'struct', tag:string|null, f:Record<string,Node>, line }
//   { t:'tuple',  tag:string|null, v:Node[], line }
//   { t:'list',   v:Node[], line }
//   { t:'str',    v:string, line }
//   { t:'num',    v:number, isInt:boolean, raw:string, line }
//   { t:'enum',   name:string, line }
//   { t:'map',    f:Record<string,Node>, line }
// 解析失败抛 RonError（带 file:line:col）。

export class RonError extends Error {
  constructor(message, file, line, col) {
    super(`${file}:${line}:${col}: ${message}`);
    this.name = 'RonError';
    this.file = file;
    this.line = line;
    this.col = col;
  }
}

/**
 * @param {string} text
 * @param {string} [file]
 * @returns {import('./ron.mjs').RonNode}
 */
export function parseRon(text, file = '<mem>') {
  let i = 0;
  let line = 1;
  let lineStart = 0;

  const col = () => i - lineStart + 1;
  const fail = (msg) => {
    throw new RonError(msg, file, line, col());
  };
  const peek = (k = 0) => text[i + k];

  function skip() {
    for (;;) {
      while (i < text.length && /\s/.test(text[i])) {
        if (text[i] === '\n') {
          line++;
          lineStart = i + 1;
        }
        i++;
      }
      if (text[i] === '/' && text[i + 1] === '/') {
        while (i < text.length && text[i] !== '\n') i++;
        continue;
      }
      if (text[i] === '/' && text[i + 1] === '*') {
        i += 2;
        let closed = false;
        while (i < text.length) {
          if (text[i] === '*' && text[i + 1] === '/') {
            i += 2;
            closed = true;
            break;
          }
          if (text[i] === '\n') {
            line++;
            lineStart = i + 1;
          }
          i++;
        }
        if (!closed) fail('unterminated block comment');
        continue;
      }
      break;
    }
  }

  function parseString() {
    i++; // opening "
    let out = '';
    while (i < text.length) {
      const c = text[i];
      if (c === '"') {
        i++;
        return out;
      }
      if (c === '\\') {
        const n = text[i + 1];
        i += 2;
        if (n === 'n') out += '\n';
        else if (n === 't') out += '\t';
        else if (n === 'r') out += '\r';
        else if (n === '0') out += '\0';
        else if (n === '\\') out += '\\';
        else if (n === '"') out += '"';
        else if (n === "'") out += "'";
        else if (n === 'u') {
          out += String.fromCharCode(parseInt(text.slice(i, i + 4), 16));
          i += 4;
        } else out += n;
        continue;
      }
      if (c === '\n') {
        line++;
        lineStart = i + 1;
      }
      out += c;
      i++;
    }
    fail('unterminated string');
  }

  function parseNumber() {
    const m = /^[-+]?(?:0x[0-9a-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][-+]?\d+)?)/.exec(text.slice(i));
    if (!m) fail('bad number');
    const raw = m[0];
    i += raw.length;
    const isInt = !/[.eE]/.test(raw) && !/^[-+]?0x/.test(raw);
    const v = /^[-+]?0x/.test(raw) ? parseInt(raw.replace(/_/g, ''), 16) : Number(raw.replace(/_/g, ''));
    if (Number.isNaN(v)) fail(`bad number '${raw}'`);
    return { t: 'num', v, isInt, raw, line };
  }

  function parseIdent() {
    const m = /^[A-Za-z_][A-Za-z0-9_]*/.exec(text.slice(i));
    if (!m) fail(`bad identifier at '${text.slice(i, i + 16)}'`);
    i += m[0].length;
    return m[0];
  }

  // at '(' — returns {named:boolean, items:[Node|{key,val}]}
  function parseParenBody() {
    i++;
    skip();
    const items = [];
    let named = false;
    if (text[i] === ')') {
      i++;
      return { named: false, items };
    }
    for (;;) {
      skip();
      if (text[i] === ')') {
        i++;
        break;
      }
      let key = null;
      if (/[A-Za-z_]/.test(text[i])) {
        const m = /^[A-Za-z_][A-Za-z0-9_]*\s*:/.exec(text.slice(i));
        if (m) {
          key = m[0].replace(/\s*:$/, '');
          i += m[0].length;
          named = true;
        }
      }
      const val = parseValue();
      items.push(key === null ? val : { key, val });
      skip();
      if (text[i] === ',') {
        i++;
        continue;
      }
      if (text[i] === ')') {
        i++;
        break;
      }
      fail(`expected ',' or ')' in paren body, got '${text[i] ?? 'EOF'}'`);
    }
    return { named, items };
  }

  function parseList() {
    const startLine = line;
    i++;
    const out = [];
    for (;;) {
      skip();
      if (text[i] === ']') {
        i++;
        break;
      }
      out.push(parseValue());
      skip();
      if (text[i] === ',') {
        i++;
        continue;
      }
      if (text[i] === ']') {
        i++;
        break;
      }
      fail(`expected ',' or ']' in list, got '${text[i] ?? 'EOF'}'`);
    }
    return { t: 'list', v: out, line: startLine };
  }

  function parseMap() {
    const startLine = line;
    i++;
    const f = {};
    for (;;) {
      skip();
      if (text[i] === '}') {
        i++;
        break;
      }
      const key = text[i] === '"' ? parseString() : parseIdent();
      skip();
      if (text[i] !== ':') fail("expected ':' in map");
      i++;
      f[key] = parseValue();
      skip();
      if (text[i] === ',') {
        i++;
        continue;
      }
      if (text[i] === '}') {
        i++;
        break;
      }
      fail(`expected ',' or '}' in map, got '${text[i] ?? 'EOF'}'`);
    }
    return { t: 'map', f, line: startLine };
  }

  function parseValue() {
    skip();
    const c = text[i];
    if (c === undefined) fail('unexpected EOF');
    const startLine = line;
    if (c === '"') return { t: 'str', v: parseString(), line: startLine };
    if (c === '[') return parseList();
    if (c === '(') {
      const b = parseParenBody();
      if (b.named) {
        const f = {};
        for (const it of b.items) f[it.key] = it.val;
        return { t: 'struct', tag: null, f, line: startLine };
      }
      return { t: 'tuple', tag: null, v: b.items, line: startLine };
    }
    if (c === '{') return parseMap();
    if (c === '-' || c === '+' || (c >= '0' && c <= '9')) return parseNumber();
    const id = parseIdent();
    // lookahead past whitespace/comments for '('
    const save = { i, line, lineStart };
    skip();
    if (text[i] === '(') {
      const b = parseParenBody();
      if (b.named) {
        const f = {};
        for (const it of b.items) f[it.key] = it.val;
        return { t: 'struct', tag: id, f, line: startLine };
      }
      return { t: 'tuple', tag: id, v: b.items, line: startLine };
    }
    i = save.i;
    line = save.line;
    lineStart = save.lineStart;
    return { t: 'enum', name: id, line: startLine };
  }

  const v = parseValue();
  skip();
  if (i < text.length) fail(`trailing garbage at '${text.slice(i, i + 24)}'`);
  return v;
}

// ───────────────────────── AST 访问助手 ─────────────────────────
export const isStruct = (n, tag) => !!n && n.t === 'struct' && (tag === undefined || n.tag === tag);
export const isTuple = (n, tag) => !!n && n.t === 'tuple' && (tag === undefined || n.tag === tag);
export const isEnum = (n, name) => !!n && n.t === 'enum' && (name === undefined || n.name === name);
export const isStr = (n) => !!n && n.t === 'str';
export const isNum = (n) => !!n && n.t === 'num';
export const isList = (n) => !!n && n.t === 'list';

/** Unwrap Some(x) → x; None → undefined; otherwise node. */
export function unwrapOption(n) {
  if (!n) return undefined;
  if (isTuple(n, 'Some')) return n.v[0];
  if (isEnum(n, 'None')) return undefined;
  return n;
}

/** struct fields as plain object; returns {} for non-struct. */
export function fields(n) {
  if (!n) return {};
  if (n.t === 'struct') return n.f;
  if (n.t === 'map') return n.f;
  return {};
}

export function str(n, dflt = undefined) {
  const u = unwrapOption(n);
  return u && u.t === 'str' ? u.v : dflt;
}
export function num(n, dflt = undefined) {
  const u = unwrapOption(n);
  return u && u.t === 'num' ? u.v : dflt;
}
export function bool(n, dflt = undefined) {
  const u = unwrapOption(n);
  if (!u) return dflt;
  if (u.t === 'enum') {
    if (u.name === 'true' || u.name === 'True') return true;
    if (u.name === 'false' || u.name === 'False') return false;
  }
  return dflt;
}
export function enumName(n, dflt = undefined) {
  const u = unwrapOption(n);
  if (!u) return dflt;
  if (u.t === 'enum') return u.name;
  if (u.t === 'struct' && u.tag) return u.tag;
  if (u.t === 'tuple' && u.tag) return u.tag;
  return dflt;
}
export function list(n) {
  const u = unwrapOption(n);
  if (!u) return [];
  if (u.t === 'list') return u.v;
  if (u.t === 'tuple' && u.tag === null) return u.v;
  return [];
}
export function strList(n) {
  return list(n)
    .map((x) => (x && x.t === 'str' ? x.v : null))
    .filter((x) => x !== null);
}
export function numList(n) {
  return list(n)
    .map((x) => (x && x.t === 'num' ? x.v : null))
    .filter((x) => x !== null);
}
export function tupleNums(n) {
  const u = unwrapOption(n);
  if (!u) return [];
  if (u.t === 'tuple') return u.v.map((x) => (x && x.t === 'num' ? x.v : NaN));
  if (u.t === 'list') return u.v.map((x) => (x && x.t === 'num' ? x.v : NaN));
  return [];
}

/** List of enum names / strings → string[] (e.g. [Ground, Air], [Fire, Poison]). */
export function enumList(n) {
  const u = unwrapOption(n);
  if (!u) return [];
  const items = u.t === 'list' ? u.v : u.t === 'tuple' && u.tag === null ? u.v : [u];
  const out = [];
  for (const x of items) {
    if (!x) continue;
    if (x.t === 'enum') out.push(x.name);
    else if (x.t === 'str') out.push(x.v);
  }
  return out;
}

/** Head name of a node: struct tag / tuple tag / enum name / null. */
export function head(n) {
  if (!n) return null;
  if (n.t === 'struct' || n.t === 'tuple') return n.tag;
  if (n.t === 'enum') return n.name;
  return null;
}

/** Positional args of tuple (or struct named fields in declaration order). */
export function args(n) {
  if (!n) return [];
  if (n.t === 'tuple') return n.v;
  if (n.t === 'struct') return Object.values(n.f);
  return [];
}
