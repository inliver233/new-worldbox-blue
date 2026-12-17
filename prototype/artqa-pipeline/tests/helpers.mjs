import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { PROJECT_ROOT, rmrf, ensureDir, readJson } from '../tools/lib/fsutil.mjs';

let counter = 0;

/** Temp dir under prototype/artqa-pipeline/out/_tmp (E: drive; never C:). */
export function tmpDir(name) {
  const dir = path.join(PROJECT_ROOT, 'out', '_tmp', `${name}-${process.pid}-${counter++}`);
  rmrf(dir);
  ensureDir(dir);
  return dir;
}

export function cleanup(dir) {
  rmrf(dir);
}

export function runCli(script, args, opts = {}) {
  const res = spawnSync(process.execPath, [path.join(PROJECT_ROOT, script), ...args], {
    cwd: opts.cwd || PROJECT_ROOT,
    encoding: 'utf8',
    timeout: 120000,
  });
  return { status: res.status, stdout: res.stdout || '', stderr: res.stderr || '' };
}

export function loadSpec() {
  return readJson(path.join(PROJECT_ROOT, 'jobs', 'sample-jobs.json'));
}

export function hashTree(dir) {
  const out = {};
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p);
      else out[path.relative(dir, p).split(path.sep).join('/')] = fs.statSync(p).size;
    }
  };
  walk(dir);
  return out;
}
