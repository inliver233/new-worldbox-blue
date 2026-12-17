// 并发克隆全部 git 目标（滑动工作池，默认 32 并发），逐个落盘日志并更新 manifest。
// 用法：node workspace/scripts/clone_all.mjs [--only id1,id2] [--concurrency 32]
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync, writeSync, mkdirSync, existsSync, readdirSync, statSync, openSync, closeSync, rmSync } from "node:fs";
import { resolve, extname, join } from "node:path";

const ROOT = resolve(import.meta.dirname, "../..");
const MANIFEST = resolve(ROOT, "workspace/manifest.json");
const LOG_DIR = resolve(ROOT, "workspace/logs/clone");
mkdirSync(LOG_DIR, { recursive: true });

const args = process.argv.slice(2);
const getId = (flag) => { const i = args.indexOf(flag); return i >= 0 ? args[i + 1] : null; };
const ONLY = getId("--only") ? new Set(getId("--only").split(",")) : null;
const CONCURRENCY = Number(getId("--concurrency") ?? 32);
const PROXY = process.env.CLONE_PROXY || "http://127.0.0.1:7892";
const TIMEOUT_MS = Number(process.env.CLONE_TIMEOUT_MS || 25 * 60 * 1000);

const manifest = JSON.parse(readFileSync(MANIFEST, "utf8"));
const save = () => { manifest.updated_at = new Date().toISOString(); writeFileSync(MANIFEST, JSON.stringify(manifest, null, 2) + "\n", "utf8"); };

function run(cmd, cmdArgs, { cwd = ROOT, env = {}, timeoutMs = TIMEOUT_MS, logFd = null } = {}) {
  return new Promise((resolveP) => {
    const child = spawn(cmd, cmdArgs, { cwd, env: { ...process.env, ...env }, windowsHide: true, stdio: ["ignore", logFd ?? "ignore", logFd ?? "ignore"] });
    let timedOut = false;
    const t = setTimeout(() => { timedOut = true; try { child.kill("SIGKILL"); } catch {} }, timeoutMs);
    child.on("error", (err) => { clearTimeout(t); resolveP({ code: -1, timedOut, error: String(err) }); });
    child.on("close", (code) => { clearTimeout(t); resolveP({ code: code ?? -1, timedOut }); });
  });
}

function dirStats(dir) {
  let bytes = 0, files = 0, dirs = 0;
  const ext = new Map();
  const stack = [dir];
  while (stack.length) {
    const cur = stack.pop();
    let entries;
    try { entries = readdirSync(cur, { withFileTypes: true }); } catch { continue; }
    for (const e of entries) {
      if (e.name === ".git") continue;
      const p = join(cur, e.name);
      if (e.isSymbolicLink()) continue;
      if (e.isDirectory()) { dirs++; stack.push(p); }
      else if (e.isFile()) {
        files++;
        try { bytes += statSync(p).size; } catch {}
        const x = extname(e.name).toLowerCase() || "(none)";
        ext.set(x, (ext.get(x) ?? 0) + 1);
      }
    }
  }
  const top_ext = [...ext.entries()].sort((a, b) => b[1] - a[1]).slice(0, 18);
  return { bytes, mb: +(bytes / 1048576).toFixed(2), files, dirs, top_ext };
}

const queue = manifest.items.filter((it) => it.clone && (it.kind === "git" || it.kind === "git-wiki") && (!ONLY || ONLY.has(it.id)));
console.log(`[clone] queue=${queue.length} concurrency=${CONCURRENCY} proxy=${PROXY}`);

let active = 0, done = 0, failed = 0;
let nextIdx = 0;

async function processItem(it) {
  const start = Date.now();
  const logPath = resolve(LOG_DIR, `${it.id}.log`);
  const logFd = openSync(logPath, "w");
  const env = { https_proxy: PROXY, http_proxy: PROXY, HTTPS_PROXY: PROXY, HTTP_PROXY: PROXY, GIT_LFS_SKIP_SMUDGE: "1", GIT_TERMINAL_PROMPT: "0", GCM_INTERACTIVE: "never", GIT_ASKPASS: "echo" };
  const target = resolve(ROOT, it.local_path);
  let ok = false, lastErr = "";
  try {
    if (existsSync(join(target, ".git"))) {
      const head = await run("git", ["-C", target, "rev-parse", "HEAD"], { logFd, timeoutMs: 20000 });
      if (head.code === 0) { ok = true; it.clone.attempts = 0; }
    }
    if (!ok) {
      for (let attempt = 1; attempt <= 3 && !ok; attempt++) {
        it.clone.attempts = attempt;
        if (existsSync(target)) { try { rmSync(target, { recursive: true, force: true }); } catch {} }
        mkdirSync(resolve(target, ".."), { recursive: true });
        const useProxy = attempt <= 2;
        const gitArgs = ["-c", "http.lowSpeedLimit=1000", "-c", "http.lowSpeedTime=60", "clone", "--depth", "1", "--single-branch", "--no-tags", "--progress", it.clone_url ?? it.source_url, target];
        writeSync(logFd, `\n=== attempt ${attempt} (${useProxy ? "proxy" : "direct"}) ${it.source_url} ===\n`);
        const res = await run("git", gitArgs, { logFd, env: useProxy ? env : { ...env, https_proxy: "", http_proxy: "", HTTPS_PROXY: "", HTTP_PROXY: "" } });
        lastErr = res.timedOut ? `timeout after ${TIMEOUT_MS}ms` : `exit=${res.code}${res.error ? " " + res.error : ""}`;
        if (res.code === 0 && existsSync(join(target, ".git"))) ok = true;
      }
    }
    if (ok) {
      const head = await run("git", ["-C", target, "log", "-1", "--format=%H%x1f%cI%x1f%D"], { logFd: openSync(resolve(LOG_DIR, `${it.id}.meta.log`), "w"), timeoutMs: 20000 });
      it.clone.status = "cloned"; it.clone.error = null; it.status = "cloned";
      it.clone.head_meta = head.code === 0 ? readFileSync(resolve(LOG_DIR, `${it.id}.meta.log`), "utf8").trim() : null;
      it.stats = dirStats(target);
      console.log(`[ok] ${it.id} ${it.stats.mb}MB files=${it.stats.files} ${Math.round((Date.now() - start) / 1000)}s`);
    } else {
      it.clone.status = "failed"; it.clone.error = lastErr; it.status = "clone_failed"; failed++;
      console.log(`[FAIL] ${it.id} ${lastErr}`);
    }
  } catch (e) {
    it.clone.status = "failed"; it.clone.error = String(e); it.status = "clone_failed"; failed++;
    console.log(`[FAIL] ${it.id} ${String(e)}`);
  } finally {
    try { closeSync(logFd); } catch {}
    it.clone.duration_ms = Date.now() - start;
    save();
  }
}

async function worker() {
  while (true) {
    const i = nextIdx++;
    if (i >= queue.length) return;
    active++;
    await processItem(queue[i]);
    active--; done++;
    if (active === 0 && nextIdx >= queue.length) {
      console.log(`[clone] all done: ok=${done - failed} failed=${failed} total=${queue.length}`);
      save();
    }
  }
}

await Promise.all(Array.from({ length: Math.min(CONCURRENCY, queue.length) }, () => worker()));
save();
console.log(`[clone] finished ok=${done - failed} failed=${failed}`);
