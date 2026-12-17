// Shared loaders for jobs.json index -> decoded frames (used by artqa CLI, pack_atlas CLI, bench, tests).

import fs from 'node:fs';
import path from 'node:path';
import { readJson, listFiles } from './fsutil.mjs';
import { decodePng } from './png.mjs';

/** Load job inputs (manifest + decoded PNG frames + missing/extra lists) for artqa. */
export function loadJobsFromIndex(jobsPath, options = {}) {
  const root = path.resolve(options.root || path.dirname(path.resolve(jobsPath)));
  const index = readJson(jobsPath);
  const jobInputs = [];
  for (const entry of index.jobs || []) {
    const jobDir = path.join(root, entry.dir);
    const manifestPath = path.join(root, entry.manifest || path.join(entry.dir, 'manifest.json'));
    const manifest = readJson(manifestPath);
    const frames = [];
    const missing = [];
    for (const meta of manifest.frames) {
      const file = path.join(jobDir, meta.file || `${meta.name}.png`);
      if (!fs.existsSync(file)) {
        missing.push(meta.file || `${meta.name}.png`);
        continue;
      }
      const decoded = decodePng(fs.readFileSync(file));
      frames.push({ meta, actual: { width: decoded.width, height: decoded.height }, data: decoded.data });
    }
    const declared = new Set(manifest.frames.map((m) => m.file || `${m.name}.png`));
    const extra = listFiles(jobDir, (f) => f.toLowerCase().endsWith('.png'))
      .map((f) => path.basename(f))
      .filter((f) => !declared.has(f))
      .sort();
    jobInputs.push({
      id: entry.id,
      kind: entry.kind || manifest.kind,
      dir: entry.dir,
      manifest,
      frames,
      missing,
      extra,
      expected_frame_count: entry.frame_count,
    });
  }
  return jobInputs;
}

/** Load raw frames [{meta, data}] for pack_atlas from a jobs.json index. */
export function loadFramesFromJobs(jobsPath, rootOverride) {
  const root = path.resolve(rootOverride || path.dirname(path.resolve(jobsPath)));
  const index = readJson(jobsPath);
  const frames = [];
  for (const entry of index.jobs || []) {
    const jobDir = path.join(root, entry.dir);
    const manifest = readJson(path.join(root, entry.manifest || path.join(entry.dir, 'manifest.json')));
    for (const meta of manifest.frames) {
      const file = path.join(jobDir, meta.file || `${meta.name}.png`);
      const decoded = decodePng(fs.readFileSync(file));
      frames.push({ meta, data: decoded.data });
    }
  }
  return frames;
}
