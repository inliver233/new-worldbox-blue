// artgen core — deterministic procedural placeholder sprite generator (prototype).
// Generates:
//   - 16x16 terrain tiles (8 biomes x 4 variants), periodic/seamless, 4-level ramp (<=8 colors)
//   - 32x32 creature frames (4 dirs x 3 anims x 4 frames per creature), 1px P02 outline,
//     binary alpha, 3-step top-left shading; `w` frames are declared horizontal flips of `e`
//   - 32x32 icons (2px transparent border, 1px outline, <=16 colors)
// Everything is seeded and deterministic (same job -> same bytes).

import { Rng, deriveSeed, sha256Hex, canonicalJson } from './prng.mjs';
import { p, OUTLINE, INK, RAMPS, rampRgb } from './palette.mjs';

export const TILE_BIOMES = ['grass', 'dirt', 'water', 'sand', 'stone', 'forest', 'snow', 'lava'];
export const TILE_RAMP_LO = { grass: 2, dirt: 1, water: 2, sand: 1, stone: 1, forest: 1, snow: 1, lava: 2 };
export const CREATURE_ANIMS = ['idle', 'walk', 'attack'];
export const CREATURE_DIRS = ['e', 'n', 's', 'w'];

export const DEFAULT_ANIMS = {
  idle: { frames: 4, loop: true, durations_ms: [250, 250, 250, 250], events: [] },
  walk: { frames: 4, loop: true, durations_ms: [100, 100, 100, 100], events: [[0, 'footstep'], [2, 'footstep']] },
  attack: { frames: 4, loop: false, durations_ms: [100, 100, 60, 90], events: [[2, 'hit']] },
};

// ---------- raster helpers ----------

function makeMask(W, H) {
  return new Uint8Array(W * H);
}
function put(m, W, H, x, y, v) {
  x = Math.round(x);
  y = Math.round(y);
  if (x >= 0 && x < W && y >= 0 && y < H) m[y * W + x] = v;
}
function ell(m, W, H, cx, cy, rx, ry, v) {
  for (let y = Math.floor(cy - ry); y <= Math.ceil(cy + ry); y++) {
    for (let x = Math.floor(cx - rx); x <= Math.ceil(cx + rx); x++) {
      const dx = (x - cx) / rx;
      const dy = (y - cy) / ry;
      if (dx * dx + dy * dy <= 1) put(m, W, H, x, y, v);
    }
  }
}
function rect(m, W, H, x0, y0, w, h, v) {
  for (let y = y0; y < y0 + h; y++) for (let x = x0; x < x0 + w; x++) put(m, W, H, x, y, v);
}
function poly(m, W, H, pts, v) {
  let minY = Infinity;
  let maxY = -Infinity;
  for (const [, y] of pts) {
    if (y < minY) minY = y;
    if (y > maxY) maxY = y;
  }
  for (let y = Math.floor(minY); y <= Math.ceil(maxY); y++) {
    for (let x = 0; x < W; x++) {
      let inside = false;
      for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
        const [xi, yi] = pts[i];
        const [xj, yj] = pts[j];
        if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
      }
      if (inside) put(m, W, H, x, y, v);
    }
  }
}

/**
 * Shade a mask (1=body, 2=ink, 3=accent, 4=light-body) with top-left light and a 1px P02
 * outline ring drawn OUTSIDE the silhouette. Transparent pixels are RGBA (0,0,0,0).
 */
export function shadeAndOutline(m, W, H, rampName, accentId = 'P17') {
  const rgba = Buffer.alloc(W * H * 4);
  const ramp = rampRgb(rampName);
  const n = ramp.length;
  const dark = ramp[Math.max(0, Math.floor((n - 1) * 0.15))];
  const base = ramp[Math.floor((n - 1) * 0.5)];
  const light = ramp[Math.min(n - 1, Math.floor((n - 1) * 0.82))];
  const accent = p(accentId);
  let sx = 0;
  let sy = 0;
  let cnt = 0;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      if (m[y * W + x] > 0) {
        sx += x;
        sy += y;
        cnt++;
      }
    }
  }
  const ccx = cnt ? sx / cnt : W / 2;
  const ccy = cnt ? sy / cnt : H / 2;
  const radius = Math.max(4, Math.min(W, H) * 0.32);
  const solid = (x, y) => x >= 0 && x < W && y >= 0 && y < H && m[y * W + x] > 0;
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const v = m[y * W + x];
      const i = (y * W + x) * 4;
      if (v === 0) {
        // outline ring outside the silhouette
        if (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1)) {
          rgba[i] = OUTLINE.rgb[0];
          rgba[i + 1] = OUTLINE.rgb[1];
          rgba[i + 2] = OUTLINE.rgb[2];
          rgba[i + 3] = 255;
        }
        continue;
      }
      let c;
      if (v === 2) c = INK.rgb;
      else if (v === 3) c = accent;
      else {
        const t = ((x - ccx) * -0.65 + (y - ccy) * -0.76) / radius;
        if (v === 4) c = t > 0 ? light : base;
        else if (t > 0.2) c = light;
        else if (t < -0.2) c = dark;
        else c = base;
      }
      rgba[i] = c[0];
      rgba[i + 1] = c[1];
      rgba[i + 2] = c[2];
      rgba[i + 3] = 255;
    }
  }
  return rgba;
}

export function flipHorizontal(data, W, H) {
  const out = Buffer.alloc(W * H * 4);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const si = (y * W + x) * 4;
      const di = (y * W + (W - 1 - x)) * 4;
      out[di] = data[si];
      out[di + 1] = data[si + 1];
      out[di + 2] = data[si + 2];
      out[di + 3] = data[si + 3];
    }
  }
  return out;
}

// ---------- tiles ----------

function hash2(ix, iy, seed) {
  let h = Math.imul(ix | 0, 0x27d4eb2d) ^ Math.imul(iy | 0, 0x165667b1) ^ (seed | 0);
  h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
function smooth(t) {
  return t * t * (3 - 2 * t);
}
/** Periodic (torus) value noise: period cells across `size` pixels, wraps at edges. */
function periodicNoise(x, y, size, period, seed) {
  const u = (x / size) * period;
  const v = (y / size) * period;
  const x0 = Math.floor(u);
  const y0 = Math.floor(v);
  const fx = smooth(u - x0);
  const fy = smooth(v - y0);
  const xa = ((x0 % period) + period) % period;
  const xb = (xa + 1) % period;
  const ya = ((y0 % period) + period) % period;
  const yb = (ya + 1) % period;
  const a = hash2(xa, ya, seed);
  const b = hash2(xb, ya, seed);
  const c = hash2(xa, yb, seed);
  const d = hash2(xb, yb, seed);
  return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy;
}

export function generateTilePixels(biome, variant, seed) {
  const W = 16;
  const H = 16;
  if (!RAMPS[biome]) throw new Error(`unknown biome ramp: ${biome}`);
  const ramp = rampRgb(biome);
  const rampLen = ramp.length;
  const lo = TILE_RAMP_LO[biome] ?? 1;
  const vseed = deriveSeed(seed, 'tile-noise', biome, variant);
  const rng = new Rng(deriveSeed(seed, 'tile-phase', biome, variant));
  const phase = rng.nextF32() * Math.PI * 2;
  const s2 = vseed;
  const field = new Float32Array(W * H);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      // pixel centers keep the torus sampling symmetric across the wrap edge
      const px = x + 0.5;
      const py = y + 0.5;
      let v;
      if (biome === 'water') {
        v = 0.5 + 0.22 * Math.sin((2 * Math.PI * (py * 2 + px)) / 16 + phase) + 0.25 * (periodicNoise(px, py, 16, 4, s2) - 0.5);
      } else if (biome === 'lava') {
        const n = periodicNoise(px, py, 16, 4, s2);
        v = 0.25 + 0.75 * Math.abs(n - 0.5) * 2 + 0.12 * (periodicNoise(px, py, 16, 8, s2 ^ 0x1234) - 0.5);
      } else if (biome === 'sand') {
        v = 0.5 + 0.2 * Math.sin((2 * Math.PI * (px + py * 2)) / 16 + phase) + 0.2 * (periodicNoise(px, py, 16, 4, s2) - 0.5);
      } else if (biome === 'stone') {
        const n = periodicNoise(px, py, 16, 4, s2);
        v = 0.3 + 0.6 * Math.abs(n - 0.5) * 2 + 0.15 * (periodicNoise(px, py, 16, 8, s2 ^ 0x55aa) - 0.5);
      } else if (biome === 'snow') {
        v = 0.45 + 0.4 * (periodicNoise(px, py, 16, 4, s2) - 0.5) + 0.25 * (periodicNoise(px, py, 16, 8, s2 ^ 0x777) - 0.5);
      } else if (biome === 'forest') {
        v = 0.45 + 0.5 * (periodicNoise(px, py, 16, 4, s2) - 0.5) + 0.25 * (periodicNoise(px, py, 16, 8, s2 ^ 0x333) - 0.5);
      } else {
        v = 0.5 + 0.55 * (periodicNoise(px, py, 16, 4, s2) - 0.5) + 0.3 * (periodicNoise(px, py, 16, 8, s2 ^ 0x555) - 0.5);
      }
      // smooth periodic top-left light bias (keeps torus continuity)
      v += 0.05 * Math.cos((2 * Math.PI * (px + py)) / 16);
      field[y * W + x] = v;
    }
  }
  // periodic 3x3 blur (torus wrap) removes single-pixel noise and keeps the seam continuous
  const data = Buffer.alloc(W * H * 4);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      let sum = 0;
      let wsum = 0;
      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          const wgt = dx === 0 && dy === 0 ? 4 : dx === 0 || dy === 0 ? 2 : 1;
          sum += field[((y + dy + H) % H) * W + ((x + dx + W) % W)] * wgt;
          wsum += wgt;
        }
      }
      const v0 = sum / wsum;
      // edge softening: the outer 1px ring settles to the base tone so opposite edges
      // always meet at the same color (guaranteed seamless join); detail fades in over 2px.
      const edge = Math.min(x, W - 1 - x, y, H - 1 - y);
      const wEdge = edge === 0 ? 0 : edge === 1 ? 0.45 : 1;
      const v = 0.5 + (v0 - 0.5) * wEdge;
      let q = Math.floor(((v - 0.15) / 0.7) * 4);
      q = Math.max(0, Math.min(3, q));
      let color = ramp[Math.min(rampLen - 1, lo + q)];
      if (biome === 'snow' && edge >= 2 && hash2(x, y, s2 ^ 0xbeef) < 0.025) color = ramp[rampLen - 1];
      const i = (y * W + x) * 4;
      data[i] = color[0];
      data[i + 1] = color[1];
      data[i + 2] = color[2];
      data[i + 3] = 255;
    }
  }
  return data;
}

// ---------- creatures ----------

export function poseFor(anim, frame) {
  const t = frame / 4;
  let bob = Math.round(Math.sin(2 * Math.PI * t)); // 0, 1, 0, -1
  let swing = Math.round(Math.cos(2 * Math.PI * t)); // 1, 0, -1, 0
  let liftL = 0;
  let liftR = 0;
  let shiftX = 0;
  let wing = 0;
  let blink = false;
  let jaw = 0;
  let stride = 0;
  if (anim === 'idle') {
    blink = frame === 2;
  } else if (anim === 'walk') {
    const lifts = [
      [0, 2],
      [0, 0],
      [2, 0],
      [0, 0],
    ];
    [liftL, liftR] = lifts[frame % 4];
    stride = [1, -1, -1, 1][frame % 4];
  } else if (anim === 'attack') {
    shiftX = [0, 1, 2, 1][frame % 4];
    bob = [0, 0, -1, 1][frame % 4];
    wing = [0, 1, 1, 0][frame % 4];
    jaw = [0, 1, 1, 0][frame % 4];
    swing = [0, -1, 1, 0][frame % 4];
  }
  return { bob, swing, liftL, liftR, shiftX, wing, blink, jaw, stride };
}

function eye(m, W, H, x, y, blink) {
  if (blink) {
    put(m, W, H, x, y + 1, 2);
    put(m, W, H, x + 1, y + 1, 2);
  } else {
    put(m, W, H, x, y, 2);
    put(m, W, H, x + 1, y, 2);
    put(m, W, H, x, y + 1, 2);
    put(m, W, H, x + 1, y + 1, 2);
  }
}

export function drawCreatureMask(kind, face, anim, frame, pose) {
  const W = 32;
  const H = 32;
  const m = makeMask(W, H);
  const cx = 16 + pose.shiftX;
  const hx = cx + pose.stride; // upper-body stride offset during walk
  const bob = pose.bob;
  if (kind === 'slime') {
    let rx = 9;
    const top = 18 + bob;
    const bottom = 29;
    if (anim === 'walk') rx = [10, 8, 11, 8][frame % 4];
    else if (anim === 'idle' && pose.blink) rx = 8;
    const cy = (top + bottom) / 2;
    const ry = (bottom - top) / 2;
    ell(m, W, H, cx, cy, rx, ry, 1);
    if (anim === 'attack') ell(m, W, H, cx + 7, 25, 3, 3, 1);
    if (face === 's') {
      eye(m, W, H, cx - 4, 21 + bob, pose.blink);
      eye(m, W, H, cx + 3, 21 + bob, pose.blink);
    } else if (face === 'e') {
      eye(m, W, H, cx + 4, 21 + bob, pose.blink);
    } else {
      put(m, W, H, cx - 2, 19 + bob, 4);
      put(m, W, H, cx - 1, 19 + bob, 4);
    }
  } else if (kind === 'goblin') {
    rect(m, W, H, cx - 4, 26, 3, Math.max(1, 4 - pose.liftL), 1);
    rect(m, W, H, cx + 1, 26, 3, Math.max(1, 4 - pose.liftR), 1);
    rect(m, W, H, hx - 5, 16 + bob, 10, 10, 1);
    rect(m, W, H, hx - 5, 22 + bob, 10, 1, 3);
    ell(m, W, H, hx, 12 + bob, 5, 4, 1);
    rect(m, W, H, hx - 7, 10 + bob, 2, 3, 1);
    rect(m, W, H, hx + 5, 10 + bob, 2, 3, 1);
    if (face === 's') {
      eye(m, W, H, hx - 3, 12 + bob, pose.blink);
      eye(m, W, H, hx + 1, 12 + bob, pose.blink);
    } else if (face === 'e') {
      eye(m, W, H, hx + 2, 12 + bob, pose.blink);
    } else if (pose.blink) {
      rect(m, W, H, hx - 2, 19 + bob, 4, 2, 3); // back patch so 'n' idle frames stay distinct
    }
    if (anim === 'attack') {
      const len = [5, 9, 11, 7][frame % 4];
      rect(m, W, H, hx + 6, 25 + bob - len, 2, len, 3);
      rect(m, W, H, hx + 6, 23 + bob - len, 2, 2, 4);
    }
  } else if (kind === 'wolf') {
    if (face === 'n') ell(m, W, H, cx - 10 + pose.swing, 15 + bob, 2, 3, 1);
    else rect(m, W, H, cx - 12 + pose.swing, 18 + bob, 4, 2, 1);
    ell(m, W, H, cx, 22 + bob, 10, 5, 1);
    rect(m, W, H, cx - 6, 26, 2, Math.max(1, 4 - pose.liftL), 1);
    rect(m, W, H, cx + 4, 26, 2, Math.max(1, 4 - pose.liftR), 1);
    if (face === 'e') {
      ell(m, W, H, hx + 7, 19 + bob, 3, 3, 1);
      rect(m, W, H, hx + 5, 14 + bob, 2, 3, 1);
      rect(m, W, H, hx + 9, 14 + bob, 2, 3, 1);
      rect(m, W, H, hx + 9, 20 + bob, 2, 2, 3);
      eye(m, W, H, hx + 6, 18 + bob, pose.blink);
      if (pose.jaw) rect(m, W, H, hx + 9, 22 + bob, 2, 1, 2);
    } else {
      ell(m, W, H, hx, 19 + bob, 5, 4, 1);
      rect(m, W, H, hx - 4, 14 + bob, 2, 3, 1);
      rect(m, W, H, hx + 2, 14 + bob, 2, 3, 1);
      rect(m, W, H, hx - 1, 22 + bob, 2, 2, 3);
      if (face === 's') {
        eye(m, W, H, hx - 3, 18 + bob, pose.blink);
        eye(m, W, H, hx + 1, 18 + bob, pose.blink);
      }
      if (pose.jaw) rect(m, W, H, hx - 1, 24 + bob, 2, 1, 2);
    }
  } else if (kind === 'bird') {
    rect(m, W, H, cx - 9 + pose.swing, 18 + bob, 3, 2, 3);
    ell(m, W, H, cx, 20 + bob, 7, 6, 1);
    const wy = 20 + bob + (pose.wing ? -1 : 0);
    ell(m, W, H, cx - 1, wy, pose.wing ? 7 : 5, pose.wing ? 4 : 3, 4);
    rect(m, W, H, cx - 2, 27, 2, Math.max(1, 3 - pose.liftL), 1);
    rect(m, W, H, cx + 1, 27, 2, Math.max(1, 3 - pose.liftR), 1);
    if (face === 'e') {
      ell(m, W, H, hx + 5, 15 + bob, 3, 3, 1);
      rect(m, W, H, hx + 7, 15 + bob, 2, 2, 3);
      eye(m, W, H, hx + 5, 14 + bob, pose.blink);
      if (pose.jaw) rect(m, W, H, hx + 7, 17 + bob, 2, 1, 2);
    } else {
      ell(m, W, H, hx, 15 + bob, 3, 3, 1);
      rect(m, W, H, hx - 1, 18 + bob, 2, 2, 3);
      if (face === 's') {
        eye(m, W, H, hx - 2, 14 + bob, pose.blink);
        eye(m, W, H, hx + 1, 14 + bob, pose.blink);
      }
      if (pose.jaw) rect(m, W, H, hx - 1, 20 + bob, 2, 1, 2);
    }
  } else {
    throw new Error(`unknown creature kind: ${kind}`);
  }
  return m;
}

const CREATURE_ACCENT = { slime: 'P17', goblin: 'P17', wolf: 'P17', bird: 'P17' };

export function generateCreatureFramePixels(kind, rampName, dir, anim, frame, seed = 0) {
  const face = dir === 'w' ? 'e' : dir;
  const pose = poseFor(anim, frame);
  const mask = drawCreatureMask(kind, face, anim, frame, pose);
  // seed-dependent 2x1 accent marking inside the body (interior, never affects outline/bounds)
  const cx = 16 + pose.shiftX + pose.stride;
  const j = deriveSeed(seed >>> 0, 'mark', kind, face, anim, frame);
  const markX = cx - 2 + (j % 3);
  const markY = Math.round((kind === 'wolf' ? 22 : kind === 'slime' ? 22 : 20) + pose.bob);
  rect(mask, 32, 32, markX, markY, 2, 1, 3);
  const rgba = shadeAndOutline(mask, 32, 32, rampName, CREATURE_ACCENT[kind] || 'P17');
  if (dir === 'w') return flipHorizontal(rgba, 32, 32);
  return rgba;
}

// ---------- icons ----------

function drawIconMask(kind) {
  const W = 32;
  const H = 32;
  const m = makeMask(W, H);
  switch (kind) {
    case 'sword':
      rect(m, W, H, 14, 6, 4, 15, 1);
      poly(m, W, H, [[15.5, 3], [18.5, 6], [12.5, 6]], 4);
      rect(m, W, H, 9, 20, 14, 2, 3);
      rect(m, W, H, 14, 22, 4, 6, 3);
      rect(m, W, H, 13, 27, 6, 2, 1);
      break;
    case 'shield':
      for (let y = 4; y <= 27; y++) {
        let half;
        if (y <= 18) half = 10;
        else half = Math.round(10 - (y - 18) * 0.9);
        if (half < 1) continue;
        for (let x = 16 - half; x < 16 + half; x++) put(m, W, H, x, y, 1);
      }
      rect(m, W, H, 14, 7, 4, 18, 3);
      rect(m, W, H, 8, 13, 16, 4, 3);
      break;
    case 'heart':
      ell(m, W, H, 11, 11, 6, 6, 1);
      ell(m, W, H, 20, 11, 6, 6, 1);
      poly(m, W, H, [[5.5, 13], [26.5, 13], [16, 27]], 1);
      ell(m, W, H, 12, 10, 2, 2, 4);
      break;
    case 'tree':
      rect(m, W, H, 13, 18, 6, 10, 3);
      ell(m, W, H, 16, 11, 10, 8, 1);
      ell(m, W, H, 12, 9, 4, 3, 4);
      break;
    case 'droplet':
      ell(m, W, H, 16, 19, 7, 8, 1);
      poly(m, W, H, [[16, 4], [23, 16], [9, 16]], 1);
      ell(m, W, H, 13, 17, 2, 3, 4);
      break;
    case 'flame':
      ell(m, W, H, 16, 20, 7, 7, 1);
      poly(m, W, H, [[16, 3], [23, 17], [9, 17]], 1);
      ell(m, W, H, 16, 22, 3, 4, 3);
      break;
    case 'mountain':
      poly(m, W, H, [[16, 4], [29, 27], [3, 27]], 1);
      poly(m, W, H, [[16, 4], [21, 13], [11, 13]], 4);
      break;
    case 'star': {
      const pts = [];
      for (let i = 0; i < 10; i++) {
        const r = i % 2 === 0 ? 12 : 5;
        const a = -Math.PI / 2 + (i * Math.PI) / 5;
        pts.push([15.5 + Math.cos(a) * r, 15.5 + Math.sin(a) * r]);
      }
      poly(m, W, H, pts, 1);
      ell(m, W, H, 15, 14, 2, 2, 4);
      break;
    }
    default:
      throw new Error(`unknown icon kind: ${kind}`);
  }
  return m;
}

export const ICON_ACCENTS = {
  sword: 'P26',
  shield: 'P25',
  heart: 'P17',
  tree: 'P41',
  droplet: 'P61',
  flame: 'P19',
  mountain: 'P53',
  star: 'P26',
};

export function generateIconPixels(kind, rampName) {
  const mask = drawIconMask(kind);
  return shadeAndOutline(mask, 32, 32, rampName, ICON_ACCENTS[kind] || 'P17');
}

// ---------- job generation ----------

export function specHashOf(job) {
  const clone = { ...job };
  delete clone.spec_hash;
  return 'sha256:' + sha256Hex(canonicalJson(clone));
}

export function estimateCostUsd(job) {
  // Simulated per-candidate cost for the budget gate (no real API in the prototype).
  return +(Number(job.count || 0) * 0.01).toFixed(4);
}

const FORBIDDEN_PROMPT_PATTERNS = [
  { re: /\bpixel\s*art\b/i, reason: 'prompt must not contain "pixel art" (grid is set by size)' },
  { re: /transparent(\s+background)?/i, reason: 'prompt must not mention transparency' },
  { re: /\b\d+\s*[x×]\s*\d+\b/i, reason: 'prompt must not contain explicit dimensions' },
  { re: /bypass_prompt_expansion/i, reason: 'bypass_prompt_expansion is forbidden (AP-18)' },
  { re: /(worldbox|stardew|sea of stars|hades|terraria|dead cells|octopath|rimworld|eastward)/i, reason: 'commercial game reference is forbidden (AP-18)' },
];
const ALLOWED_SIZES = new Set(['8x8', '10x8', '12x8', '16x12', '16x16', '16x24', '16x20', '20x14', '24x16', '32x32', '48x48', '64x48', '64x64']);
const ALLOWED_KINDS = new Set(['Icon', 'Tile', 'TileFamily', 'Creature', 'Prop', 'UiKit', 'AnimSheet']);

/** Catalog lint + budget gate for an ArtGenJobSpec (prototype subset of ch.25 §6.5). */
export function lintJob(job) {
  const issues = [];
  const err = (field, msg) => issues.push({ level: 'error', field, msg });
  if (!job || typeof job !== 'object') return [{ level: 'error', field: 'job', msg: 'job must be an object' }];
  if (!job.id || typeof job.id !== 'string' || !/^[a-z0-9_]+(\/[a-z0-9_]+)*$/.test(job.id)) err('id', 'id must be path-like lowercase (e.g. tiles/terrain)');
  if (!ALLOWED_KINDS.has(job.kind)) err('kind', `kind ${JSON.stringify(job.kind)} not in ${[...ALLOWED_KINDS].join('|')}`);
  if (!Array.isArray(job.size) || job.size.length !== 2 || !job.size.every((n) => Number.isInteger(n) && n > 0)) err('size', 'size must be [w,h]');
  else if (!ALLOWED_SIZES.has(`${job.size[0]}x${job.size[1]}`)) err('size', `size ${job.size[0]}x${job.size[1]} is not a project canvas spec`);
  if (!Number.isInteger(job.count) || job.count < 1 || job.count > 512) err('count', 'count must be an integer in 1..512 (prototype batch cap)');
  if (typeof job.prompt !== 'string' || job.prompt.trim().length === 0) err('prompt', 'prompt is required');
  if (typeof job.negative !== 'string') err('negative', 'negative must be a string');
  if (!Array.isArray(job.refs)) err('refs', 'refs must be an array (may be empty for procedural backend)');
  else if (job.refs.length > 9) err('refs', 'refs length must be <= 9');
  if (!job.palette_id) err('palette_id', 'palette_id is required');
  if (!Number.isInteger(job.seed)) err('seed', 'seed must be an integer');
  if (typeof job.budget_usd !== 'number' || !(job.budget_usd >= 0)) err('budget_usd', 'budget_usd must be >= 0');
  for (const text of [job.prompt || '', job.negative || '']) {
    for (const { re, reason } of FORBIDDEN_PROMPT_PATTERNS) if (re.test(text)) err('prompt', reason);
  }
  if (typeof job.budget_usd === 'number') {
    const est = estimateCostUsd(job);
    if (est > job.budget_usd) err('budget_usd', `estimated cost $${est.toFixed(2)} exceeds budget_usd $${job.budget_usd.toFixed(2)} (check_cost gate)`);
  }
  return issues;
}

function baseFrameMeta(fields) {
  return {
    name: fields.name,
    file: `${fields.name}.png`,
    group: fields.group,
    kind: fields.kind,
    anim: fields.anim,
    dir: fields.dir ?? null,
    index: fields.index,
    width: fields.width,
    height: fields.height,
    anchor: fields.anchor ?? null,
    duration_ms: fields.duration_ms ?? 100,
    loop: !!fields.loop,
    events: fields.events ?? [],
    flip_of: fields.flip_of ?? null,
    tier: fields.tier || 'T1',
    ...(fields.extra || {}),
  };
}

export function generateJob(job) {
  const seed = job.seed >>> 0;
  const kind = job.kind;
  const frames = [];
  const W = job.size[0];
  const H = job.size[1];
  const tier = job.tier || 'T1';
  let anims = null;
  const params = job.params || {};
  if (kind === 'Tile' || kind === 'TileFamily') {
    const biomes = params.biomes || TILE_BIOMES;
    const variantsPerBiome = params.variantsPerBiome || 4;
    const durations = params.durations_ms || [100];
    for (const biome of biomes) {
      for (let v = 0; v < variantsPerBiome; v++) {
        const data = generateTilePixels(biome, v, seed);
        const name = `tile_${biome}_v${String(v).padStart(2, '0')}`;
        frames.push({
          meta: baseFrameMeta({ name, group: `tiles/${biome}`, kind, anim: 'tile', dir: null, index: v, width: 16, height: 16, anchor: null, duration_ms: durations[0], loop: false, events: [], tier, extra: { biome, variant: v } }),
          data,
        });
      }
    }
  } else if (kind === 'Creature' || kind === 'AnimSheet') {
    const creatures = params.creatures || [{ id: 'slime', ramp: 'slime' }];
    const dirs = params.dirs || CREATURE_DIRS;
    const animsSpec = params.anims || DEFAULT_ANIMS;
    anims = animsSpec;
    const anchor = params.anchor || [16, 30];
    for (const c of creatures) {
      const ramp = c.ramp || c.id;
      for (const anim of Object.keys(animsSpec)) {
        const spec = animsSpec[anim];
        for (const dir of dirs) {
          for (let f = 0; f < spec.frames; f++) {
            const data = generateCreatureFramePixels(c.id, ramp, dir, anim, f, seed);
            const name = `${c.id}_${anim}_${dir}_${String(f).padStart(2, '0')}`;
            const flipOf = dir === 'w' ? `${c.id}_${anim}_e_${String(f).padStart(2, '0')}` : null;
            frames.push({
              meta: baseFrameMeta({
                name,
                group: `species/${c.id}`,
                kind,
                anim,
                dir,
                index: f,
                width: 32,
                height: 32,
                anchor,
                duration_ms: spec.durations_ms[Math.min(f, spec.durations_ms.length - 1)],
                loop: spec.loop,
                events: spec.events || [],
                flip_of: flipOf,
                tier,
                extra: { creature: c.id },
              }),
              data,
            });
          }
        }
      }
    }
  } else if (kind === 'Icon') {
    const icons = params.icons || [{ id: 'sword', category: 'tool', ramp: 'icon_gold' }];
    for (const ic of icons) {
      const data = generateIconPixels(ic.id, ic.ramp || 'icon_gold');
      const name = `icon_${ic.category}_${ic.id}`;
      frames.push({
        meta: baseFrameMeta({ name, group: `icons/${ic.category}`, kind, anim: 'icon', dir: null, index: 0, width: 32, height: 32, anchor: null, duration_ms: 100, loop: false, events: [], tier, extra: { icon: ic.id, category: ic.category } }),
        data,
      });
    }
  } else {
    throw new Error(`generateJob: unsupported kind ${kind}`);
  }
  const spec_hash = specHashOf(job);
  const manifest = {
    job_id: job.id,
    kind,
    tier,
    spec_hash,
    size: [W, H],
    algo: 'procedural-geometric@1',
    frame_count: frames.length,
    frames: frames.map((f) => f.meta),
    ...(anims ? { anims } : {}),
    ...(job.luma_table ? { luma_table: job.luma_table } : {}),
    ...(params.luma_table ? { luma_table: params.luma_table } : {}),
  };
  manifest.content_hash = contentHash(frames);
  return { job, frames, manifest };
}

/** Content hash: sha256 over sorted "<name>:<sha256(rgba)>" lines (independent of PNG container). */
export function contentHash(frames) {
  const lines = frames
    .map((f) => `${f.meta.name}:${sha256Hex(f.data)}`)
    .sort();
  return 'sha256:' + sha256Hex(lines.join('\n'));
}

// ---------- synthetic scale workload (bench) ----------

/**
 * Build a synthetic workload matching ch.25 §9.1 frame profile:
 *   T0: 40 species x 34 frames (32x32), T1: 80 x 18 (16x12), T2: 180 x 7 (16x16) = 4,060 frames.
 * Frames are grouped per species; foot line is constant; palette is fixed per species.
 */
export function generateSyntheticFrames({ t0 = 40, t1 = 80, t2 = 180, seed = 135, maxFrames = 0 } = {}) {
  const frames = [];
  const ramps = ['slime', 'goblin', 'wolf', 'bird', 'icon_green', 'icon_stone'];
  const addSpecies = (prefix, speciesCount, framesPer, W, H) => {
    const ink = INK.rgb;
    const earRange = W - 7; // earX in [2, W-6] with 2px width keeps the outline ring inside [1, W-2]
    const baseBottom = H === 32 ? 28 : H === 16 ? 13 : 9;
    const baseTop = H === 32 ? 8 : H === 16 ? 4 : 3;
    const baseCx = W / 2;
    const rxMin = W === 32 ? 8 : 3;
    const rxCount = W === 32 ? 3 : 2;
    const cxCount = W === 32 ? 3 : 2;
    const cxBase = W === 32 ? baseCx - 1 : baseCx - 1;
    for (let s = 0; s < speciesCount; s++) {
      const rampName = ramps[s % ramps.length];
      const group = `species/${prefix}${String(s + 1).padStart(3, '0')}`;
      const id = `${prefix}${String(s + 1).padStart(3, '0')}`;
      const bottom = baseBottom - (s % 2); // constant per species -> constant foot line / anchor
      const ringBottom = bottom + 1;
      const anchor = [Math.floor(W / 2), ringBottom];
      const ramp = rampRgb(rampName);
      const n = ramp.length;
      const dark = ramp[Math.max(0, Math.floor((n - 1) * 0.15))];
      const base = ramp[Math.floor((n - 1) * 0.5)];
      const light = ramp[Math.min(n - 1, Math.floor((n - 1) * 0.82))];
      for (let i = 0; i < framesPer; i++) {
        // injective mixed-radix encoding of (species, frame) -> silhouette parameters
        const c = s * framesPer + i;
        let rest = c;
        const dig = (radix) => {
          const d = rest % radix;
          rest = Math.floor(rest / radix);
          return d;
        };
        const rxAbs = rxMin + dig(rxCount);
        const cx = cxBase + dig(cxCount);
        const top = baseTop + dig(2);
        const earX = 2 + dig(earRange);
        const earH = 1 + dig(2);
        const tailH = 1 + dig(2);
        const bumpH = dig(4);
        const eyeSide = dig(2);
        const ry = Math.max(2, Math.floor((bottom - top) / 2));
        const cy = (top + bottom) / 2;
        const m = makeMask(W, H);
        ell(m, W, H, cx, cy, rxAbs, ry, 1);
        rect(m, W, H, earX, top - 1, 2, earH, 1); // top bump (2px wide -> never isolated)
        rect(m, W, H, cx - rxAbs - 1, bottom - tailH, 2, tailH, 1); // left tail
        if (bumpH > 0) rect(m, W, H, cx + rxAbs, bottom - bumpH, 2, bumpH, 1); // right bump (outside body edge)
        // 2x1 ink eye inside the body
        const ex = eyeSide ? cx : cx - 2;
        const ey = Math.round(cy);
        put(m, W, H, ex, ey, 2);
        put(m, W, H, ex + 1, ey, 2);
        const rgba = Buffer.alloc(W * H * 4);
        const solid = (x, y) => x >= 0 && x < W && y >= 0 && y < H && m[y * W + x] > 0;
        for (let y = 0; y < H; y++) {
          for (let x = 0; x < W; x++) {
            const idx = (y * W + x) * 4;
            const mv = m[y * W + x];
            if (mv === 0) {
              if (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1)) {
                rgba[idx] = OUTLINE.rgb[0];
                rgba[idx + 1] = OUTLINE.rgb[1];
                rgba[idx + 2] = OUTLINE.rgb[2];
                rgba[idx + 3] = 255;
              }
              continue;
            }
            let c3;
            if (mv === 2) c3 = ink;
            else {
              // row/column band shading: each band is >= 2px wide so no isolated pixels
              const relY = (y - top) / (bottom - top);
              const relX = (x - cx) / rxAbs;
              c3 = relY < 0.34 || relX < -0.55 ? light : relY > 0.66 || relX > 0.55 ? dark : base;
            }
            rgba[idx] = c3[0];
            rgba[idx + 1] = c3[1];
            rgba[idx + 2] = c3[2];
            rgba[idx + 3] = 255;
          }
        }
        const name = `${id}_walk_e_${String(i).padStart(2, '0')}`;
        frames.push({
          meta: baseFrameMeta({ name, group, kind: 'Creature', anim: 'walk', dir: 'e', index: i, width: W, height: H, anchor, duration_ms: 100, loop: false, events: [], tier: prefix === 't0' ? 'T0' : prefix === 't1' ? 'T1' : 'T2' }),
          data: rgba,
        });
      }
    }
  };
  addSpecies('t0', t0, 34, 32, 32);
  addSpecies('t1', t1, 18, 16, 12);
  addSpecies('t2', t2, 7, 16, 16);
  if (maxFrames && frames.length > maxFrames) frames.length = maxFrames;
  const job = { id: 'bench/synthetic', kind: 'Creature', size: [32, 32], count: frames.length, seed, prompt: 'bench synthetic frames', negative: '', refs: [], palette_id: 'P01-P64', budget_usd: 999 };
  const manifest = {
    job_id: job.id,
    kind: 'Creature',
    tier: 'T0',
    spec_hash: specHashOf(job),
    size: [32, 32],
    algo: 'procedural-synthetic@1',
    frame_count: frames.length,
    frames: frames.map((f) => f.meta),
    content_hash: contentHash(frames),
  };
  return { job, frames, manifest };
}
