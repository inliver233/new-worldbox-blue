// Small fs / path helpers shared by tools and tests.

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const TOOL_DIR = path.dirname(fileURLToPath(import.meta.url)); // .../tools/lib
export const TOOLS_ROOT = path.resolve(TOOL_DIR, '..'); // .../tools
export const PROJECT_ROOT = path.resolve(TOOLS_ROOT, '..'); // .../artqa-pipeline

export function ensureDir(dir) {
  fs.mkdirSync(dir, { recursive: true });
}

export function writeFileEnsured(file, data) {
  ensureDir(path.dirname(file));
  fs.writeFileSync(file, data);
}

export function readJson(file) {
  return JSON.parse(fs.readFileSync(file, 'utf8'));
}

export function writeJson(file, obj, pretty = true) {
  ensureDir(path.dirname(file));
  fs.writeFileSync(file, JSON.stringify(obj, null, pretty ? 2 : 0) + '\n');
}

export function listFiles(dir, filter = () => true) {
  if (!fs.existsSync(dir)) return [];
  const out = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out.push(...listFiles(full, filter));
    else if (filter(full)) out.push(full);
  }
  return out.sort();
}

export function rmrf(dir) {
  // Manual recursive delete: fs.rmSync({recursive:true}) silently no-ops on some Windows
  // volumes (observed on E: here), so unlink/rmdir with retries instead.
  if (!fs.existsSync(dir)) return;
  const retry = (fn) => {
    for (let i = 0; i < 6; i++) {
      try {
        return fn();
      } catch (e) {
        if (i === 5) return;
        const until = Date.now() + 30;
        while (Date.now() < until) {
          /* brief spin for transient Windows locks */
        }
      }
    }
  };
  const walk = (p) => {
    const st = fs.lstatSync(p);
    if (st.isDirectory()) {
      for (const e of fs.readdirSync(p)) walk(path.join(p, e));
      retry(() => fs.rmdirSync(p));
    } else {
      retry(() => fs.unlinkSync(p));
    }
  };
  try {
    walk(dir);
  } catch {
    /* best effort */
  }
}

/** Path relative to a base dir, always forward slashes. */
export function rel(base, file) {
  return path.relative(base, file).split(path.sep).join('/');
}

export function parseArgs(argv) {
  const args = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) {
      const key = a.slice(2);
      if (key.includes('=')) {
        const idx = key.indexOf('=');
        args[key.slice(0, idx)] = key.slice(idx + 1);
      } else if (i + 1 < argv.length && !argv[i + 1].startsWith('--')) {
        args[key] = argv[++i];
      } else {
        args[key] = true;
      }
    } else {
      args._.push(a);
    }
  }
  return args;
}

/** Hardware/context banner used in results files. */
export function hostBanner() {
  const cpus = os.cpus();
  const cpu = cpus.length ? cpus[0].model.trim() : 'unknown-cpu';
  return {
    cpu,
    cores: cpus.length,
    memGiB: +(os.totalmem() / 1024 ** 3).toFixed(1),
    os: `${os.type()} ${os.release()} (${os.arch()})`,
    node: process.version,
    v8: process.versions.v8,
  };
}
