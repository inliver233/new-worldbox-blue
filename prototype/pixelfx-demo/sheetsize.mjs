// Estimate raw RGBA sprite-sheet memory for every pixelfx effect (no trimming, 1x), for budget comparison.
import { allIds, loadEffect } from "../../repos/ext-pixelfx/tools/lib/fxlib.mjs";
const rows = [];
let total = 0;
for (const id of allIds()) {
  const { meta } = await loadEffect(id);
  const [w, h] = meta.size;
  const frames = Math.max(1, Math.round(meta.duration * meta.fps) + (meta.loop ? 0 : 1));
  const bytes = frames * w * h * 4;
  total += bytes;
  rows.push({ id, cat: id.split("/")[0], w, h, frames, mb: +(bytes / 1048576).toFixed(2) });
}
rows.sort((a, b) => b.mb - a.mb);
console.log("TOP15 raw sheet MB:");
for (const r of rows.slice(0, 15)) console.log(`${r.mb.toFixed(2)} MB  ${r.id}  ${r.w}x${r.h} x${r.frames}f`);
const over5 = rows.filter((r) => r.mb > 5).length, over10 = rows.filter((r) => r.mb > 10).length, over2 = rows.filter((r) => r.mb > 2).length;
const byCat = {};
for (const r of rows) byCat[r.cat] = (byCat[r.cat] ?? 0) + r.mb;
console.log("count >2MB:", over2, ">5MB:", over5, ">10MB:", over10, "TOTAL MB:", (total / 1048576).toFixed(1), "mean MB:", (total / 1048576 / rows.length).toFixed(2));
console.log("by category MB:", Object.entries(byCat).map(([k, v]) => `${k}:${v.toFixed(0)}`).join(" "));
const screen = rows.filter((r) => r.w >= 320 && Math.abs(r.w / r.h - 16 / 9) < 0.05);
console.log("16:9 screen effects:", screen.length, "total MB:", screen.reduce((s, r) => s + r.mb, 0).toFixed(1), "max:", Math.max(...screen.map((r) => r.mb)).toFixed(1));
