// helpers.mjs — 测试公共工具
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

export const TEST_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const OUT = path.join(TEST_ROOT, 'out');

export function tmpDir(name) {
  const dir = path.join(OUT, '_tmp', `${name}-${process.pid}`);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  return dir;
}

export function runNode(script, args = [], opts = {}) {
  const res = spawnSync(process.execPath, [path.join(TEST_ROOT, script), ...args], {
    cwd: TEST_ROOT,
    encoding: 'utf8',
    timeout: 120000,
    ...opts,
  });
  return { status: res.status, stdout: res.stdout || '', stderr: res.stderr || '' };
}

export function sha256(s) {
  return crypto.createHash('sha256').update(s).digest('hex');
}

export function readOutJson(name) {
  return JSON.parse(fs.readFileSync(path.join(OUT, name), 'utf8'));
}

/** Deterministic PRNG (mulberry32) for test fixtures. */
export function mulberry32(seed) {
  let a = seed >>> 0;
  return function next() {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export const EXPECT = {
  batch1: 41,
  batch2: 60,
  total: 101,
  rulesContent: 96,
  templates: 8,
  checksMin: 300,
  chain: [0, 1, 2, 3, 4].map((i) => ({ name: `ring_${i}` })),
};
