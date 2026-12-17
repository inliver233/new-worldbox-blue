// Deterministic 32-bit PRNG (splitmix32 seeding + sfc32 stream) and hashing helpers.
// Pure JS (no npm deps); 32-bit integer ops are platform independent.

import { createHash } from 'node:crypto';

export function splitmix32(seed) {
  let a = seed >>> 0;
  return function next() {
    a = (a + 0x9e3779b9) | 0;
    let t = a ^ (a >>> 16);
    t = Math.imul(t, 0x21f0aaad);
    t = t ^ (t >>> 15);
    t = Math.imul(t, 0x735a2d97);
    return ((t = t ^ (t >>> 15)) >>> 0);
  };
}

export class Rng {
  constructor(seed) {
    const sm = splitmix32(seed >>> 0);
    this.a = sm();
    this.b = sm();
    this.c = sm();
    this.d = sm();
    // warm up
    for (let i = 0; i < 12; i++) this.nextU32();
  }
  nextU32() {
    let t = (this.a + this.b) | 0;
    this.a = this.b ^ (this.b >>> 9);
    this.b = (this.c + (this.c << 3)) | 0;
    this.c = (this.c << 21) | (this.c >>> 11);
    this.d = (this.d + 1) | 0;
    t = (t + this.d) | 0;
    this.c = (this.c + t) | 0;
    return t >>> 0;
  }
  /** float in [0,1) */
  nextF32() {
    return this.nextU32() / 4294967296;
  }
  /** integer in [0,n) */
  int(n) {
    return this.nextU32() % n;
  }
  /** integer in [lo, hi] inclusive */
  range(lo, hi) {
    return lo + this.int(hi - lo + 1);
  }
  pick(arr) {
    return arr[this.int(arr.length)];
  }
}

export function sha256Hex(data) {
  return createHash('sha256').update(data).digest('hex');
}

/** Derive a deterministic 32-bit seed from a base seed and string parts. */
export function deriveSeed(baseSeed, ...parts) {
  const h = sha256Hex(`${baseSeed >>> 0}|${parts.join('|')}`);
  return parseInt(h.slice(0, 8), 16) >>> 0;
}

/** Canonical JSON (sorted object keys) for spec hashing. */
export function canonicalJson(value) {
  if (value === null || typeof value !== 'object') return JSON.stringify(value);
  if (Array.isArray(value)) return '[' + value.map((v) => canonicalJson(v)).join(',') + ']';
  const keys = Object.keys(value).sort();
  return '{' + keys.map((k) => JSON.stringify(k) + ':' + canonicalJson(value[k])).join(',') + '}';
}
