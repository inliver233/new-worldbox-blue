// ron.test.mjs — 最小 RON 子集解析器：结构体/元组/命名参数变体/列表/注释/数字/字符串/错误定位/确定性
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  parseRon,
  RonError,
  fields,
  str,
  num,
  bool,
  enumName,
  strList,
  numList,
  tupleNums,
  enumList,
  unwrapOption,
  isStruct,
  isTuple,
  isEnum,
  head,
  args,
} from '../tools/lib/ron.mjs';

test('RON: struct with named fields + nested struct + lists + strings', () => {
  const t = `
    // line comment
    CreatureDef(
      id: "deer", /* block comment */
      tags: ["mammal", "herbivore"],
      taxonomy: (niche: Grazer, myth_tier: 0),
      hp: 65,
      ratio: 0.75,
      neg: -3,
    )
  `;
  const n = parseRon(t, 'a.ron');
  assert.equal(n.t, 'struct');
  assert.equal(n.tag, 'CreatureDef');
  assert.equal(str(n.f.id), 'deer');
  assert.deepEqual(strList(n.f.tags), ['mammal', 'herbivore']);
  assert.equal(enumName(n.f.taxonomy.f.niche), 'Grazer');
  assert.equal(num(n.f.hp), 65);
  assert.equal(num(n.f.ratio), 0.75);
  assert.equal(num(n.f.neg), -3);
  assert.equal(n.f.hp.isInt, true);
  assert.equal(n.f.ratio.isInt, false);
});

test('RON: tuple variants, Some/None, unit enums, empty lists', () => {
  const n = parseRon('(x: [Dice(2, 6, 4), Plant("grass"), Some("deer"), None, Seeds, [], (1, 2)])').f.x;
  assert.equal(n.t, 'list');
  assert.equal(n.v.length, 7);
  assert.ok(isTuple(n.v[0], 'Dice'));
  assert.deepEqual(tupleNums(n.v[0]), [2, 6, 4]);
  assert.ok(isTuple(n.v[1], 'Plant'));
  assert.equal(str(n.v[1].v[0]), 'grass');
  assert.ok(isTuple(n.v[2], 'Some'));
  assert.equal(str(n.v[2].v[0]), 'deer');
  assert.ok(isEnum(n.v[3], 'None'));
  assert.equal(unwrapOption(n.v[3]), undefined);
  assert.ok(isEnum(n.v[4], 'Seeds'));
  assert.deepEqual(n.v[5].v, []);
  assert.equal(n.v[6].tag, null);
  assert.deepEqual(tupleNums(n.v[6]), [1, 2]);
});

test('RON: named-argument variant → struct with tag; positional stays tuple', () => {
  const n = parseRon('(r: [Derived(from: "tpl_predation"), PickNeighbor(radius: 1, candidates: 4, require: [Tag("plant_like")], effect: NoOp)])').f.r;
  assert.ok(isStruct(n.v[0], 'Derived'));
  assert.equal(str(n.v[0].f.from), 'tpl_predation');
  assert.ok(isStruct(n.v[1], 'PickNeighbor'));
  assert.equal(num(n.v[1].f.radius), 1);
  assert.equal(n.v[1].f.require.t, 'list');
  assert.equal(head(n.v[1].f.effect), 'NoOp');
});

test('RON: enum lists (immune / layers) + bool helpers', () => {
  const n = parseRon('(m: (immune: [Fire, Poison], layers: [Ground, Air], ok: true, no: false))').f.m;
  assert.deepEqual(enumList(n.f.immune), ['Fire', 'Poison']);
  assert.deepEqual(enumList(n.f.layers), ['Ground', 'Air']);
  assert.equal(bool(n.f.ok), true);
  assert.equal(bool(n.f.no), false);
  // 单枚举（非列表）也接受
  const single = parseRon('(l: Ground)').f.l;
  assert.deepEqual(enumList(single), ['Ground']);
});

test('RON: strings with escapes, unicode, empty string; map syntax', () => {
  const n = parseRon('(s: ["a\\"b", "line\\nbreak", "中文", "", {k: 1, "q": 2}])').f.s;
  assert.equal(str(n.v[0]), 'a"b');
  assert.equal(str(n.v[1]), 'line\nbreak');
  assert.equal(str(n.v[2]), '中文');
  assert.equal(str(n.v[3]), '');
  assert.equal(num(n.v[4].f.k), 1);
  assert.equal(num(n.v[4].f.q), 2);
});

test('RON: args()/fields()/head() helpers on tuple & struct', () => {
  const n = parseRon('(x: If(Hunger(Lt(0.9)), PushIntent("fight", Other, 60), PushIntent("lead_away", Child, 80)))').f.x;
  assert.equal(head(n), 'If');
  assert.equal(args(n).length, 3);
  assert.equal(head(args(n)[1]), 'PushIntent');
  assert.equal(str(args(n)[1].v[0]), 'fight');
  assert.deepEqual(Object.keys(fields(parseRon('(a: (x: 1, y: 2))').f.a)), ['x', 'y']);
});

test('RON: parse error carries file:line:col', () => {
  assert.throws(
    () => parseRon('CreatureDef(\n  id: "ok",\n  hp: [1, 2\n)', 'bad.ron'),
    (e) => e instanceof RonError && e.file === 'bad.ron' && e.line >= 3 && /bad\.ron:\d+:\d+/.test(e.message),
  );
  assert.throws(() => parseRon('a: "unterminated', 'u.ron'), RonError);
  assert.throws(() => parseRon('CreatureDef(id: "x") trailing', 't.ron'), RonError);
});

test('RON: determinism — same input twice produces deep-equal AST', () => {
  const src = 'A(b: [1, 2.5, "x"], c: (d: E, f: Some("g")))';
  assert.deepEqual(parseRon(src), parseRon(src));
});
