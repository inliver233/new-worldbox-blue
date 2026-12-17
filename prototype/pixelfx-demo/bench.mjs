// Benchmark + inventory harness for ext-pixelfx (analysis only; does not modify the clone).
// Run: node prototype/pixelfx-demo/bench.mjs
import { allIds, loadEffect } from "../../repos/ext-pixelfx/tools/lib/fxlib.mjs";
import { createFrame, clearFrame, createFx, createAct, composite, painterFor, stockActor, actorAlphaOf, Painter, FONTS, PAL } from "../../repos/ext-pixelfx/src/core/index.js";

const pct = (arr, p) => { const a = [...arr].sort((x, y) => x - y); return a[Math.min(a.length - 1, Math.floor(p * (a.length - 1)))]; };
const med = (arr) => pct(arr, 0.5);

const ids = allIds();
const inv = { total: ids.length, loop: 0, once: 0, pure: 0, sim: 0, act: 0, actor: 0, drawBack: 0, withOptions: 0, fps: {}, cats: {}, widthMax: 0, heightMax: 0, durMax: 0, sizeHist: {} };
const metas = [];
for (const id of ids) {
  const { meta, mod } = await loadEffect(id);
  metas.push({ id, meta, mod });
  meta.loop ? inv.loop++ : inv.once++;
  mod.create ? inv.sim++ : inv.pure++;
  if (mod.act) inv.act++;
  if (meta.actor) inv.actor++;
  if (mod.drawBack) inv.drawBack++;
  if (meta.options && Object.keys(meta.options).length) inv.withOptions++;
  inv.fps[meta.fps] = (inv.fps[meta.fps] ?? 0) + 1;
  const cat = id.split("/")[0];
  inv.cats[cat] = (inv.cats[cat] ?? 0) + 1;
  inv.widthMax = Math.max(inv.widthMax, meta.size[0]);
  inv.heightMax = Math.max(inv.heightMax, meta.size[1]);
  inv.durMax = Math.max(inv.durMax, meta.duration);
  const bucket = meta.size[0] >= 320 ? ">=320" : meta.size[0] >= 200 ? "200-319" : meta.size[0] >= 120 ? "120-199" : "<120";
  inv.sizeHist[bucket] = (inv.sizeHist[bucket] ?? 0) + 1;
}
console.log("INVENTORY", JSON.stringify(inv, null, 1));

// Representative benchmark: per-frame cost at meta.fps, 1x, x86-64 CPU, Node 24.11.1, Windows 11.
const picks = [
  "fire/campfire", "fire/torch", "fire/fireball", "water/ripples", "water/waterfall",
  "weather/rain", "weather/storm", "weather/snow", "weather/fog",
  "lightning/lightning-strike", "explosions/small-explosion", "explosions/nuke",
  "transitions/crt-off", "transitions/pixel-dissolve", "ui/level-up", "ui/damage-number",
  "melee/sword-slash", "moves/sword-combo", "status/burning", "critters/slime", "arcane/portal",
];
const rows = [];
for (const id of picks) {
  const fx = await loadEffect(id);
  const { meta, mod } = fx;
  const [W, H] = meta.size;
  const n = meta.loop ? 90 : Math.min(150, Math.max(20, Math.round(meta.duration * meta.fps)));
  const frame = createFrame(W, H);
  const out = new Uint8ClampedArray(W * H * 4);
  const opts = { ...(meta.options ?? {}), seed: meta.options?.seed ?? 1 };
  if (meta.actor) opts.actor = stockActor(meta.actor === 2 ? 2 : 1);
  const inst = createFx(mod, { x: meta.origin[0], y: meta.origin[1], ...opts });
  const dt = 1 / meta.fps, upd = [], drw = [], cmp = [];
  for (let i = 0; i < n; i++) {
    let t0 = performance.now();
    inst.update(dt);
    upd.push(performance.now() - t0);
    t0 = performance.now();
    clearFrame(frame);
    inst.draw(frame);
    drw.push(performance.now() - t0);
    t0 = performance.now();
    composite(frame, out, null);
    cmp.push(performance.now() - t0);
  }
  rows.push({ id, kind: mod.create ? (mod.act ? "sim+act" : "sim") : "pure", size: `${W}x${H}`, px: W * H, frames: n, updateMed: +med(upd).toFixed(3), drawMed: +med(drw).toFixed(3), drawP95: +pct(drw, 0.95).toFixed(3), compositeMed: +med(cmp).toFixed(3), totalMed: +(med(upd) + med(drw) + med(cmp)).toFixed(3) });
}
console.table(rows);

// Act timing (createAct update+draw) for three acted effects
const actRows = [];
for (const id of ["melee/sword-slash", "moves/sword-combo", "ui/level-up", "status/burning"]) {
  const fx = await loadEffect(id), { meta, mod } = fx;
  if (!mod.act) continue;
  const frame = createFrame(320, 220);
  const act = createAct(mod, { x: 120, y: 180 });
  const upd = [], drw = [];
  for (let i = 0; i < 180 && !act.done(); i++) {
    let t0 = performance.now(); act.update(1 / 30); upd.push(performance.now() - t0);
    t0 = performance.now(); act.draw(clearFrame(frame)); drw.push(performance.now() - t0);
  }
  actRows.push({ id, steps: upd.length, updateMed: +med(upd).toFixed(3), drawMed: +med(drw).toFixed(3), drawP95: +pct(drw, 0.95).toFixed(3) });
}
console.table(actRows);

// Composite math check: pure CPU reference of the color+light formula (for Rust port parity)
const f = createFrame(2, 1), p = painterFor(f);
p.px(0, 0, 0xff336699);           // opaque RGBA bytes: A=ff, B=33, G=66, R=99
p.light(0, 0, 0x000000ff, 0.5);   // add red 127
const rgba = composite(f, new Uint8ClampedArray(8), null);
console.log("COMPOSITE_SAMPLE", Array.from(rgba)); // expect ~[255,102,51,255, 0,0,0,0]
const f2 = createFrame(4, 4), p2 = painterFor(f2);
p2.dot(0, 0, 0xffffffff, 0.5); p2.dot(1, 0, 0xffffffff, 0.5); p2.dot(2, 0, 0xffffffff, 0.5); p2.dot(3, 0, 0xffffffff, 0.5);
console.log("BAYER_ROW", [0, 1, 2, 3].map((x) => (f2.color[x] ? 1 : 0)).join("")); // 4x4 Bayer top row thresholds
console.log("FONTS", Object.keys(FONTS).map((k) => `${k}:${FONTS[k].h}px`).join(","), "PALETTES", Object.keys(PAL).length);
