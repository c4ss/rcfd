// F-1239 (ADR 1244 addendum 3): the packaged Studio with Chromium's DeferRendererTasksAfterInput on (A, as shipped) and off
// (B): the answers to project.queue_case and project.stop_run, typing into the run filter while a case runs, and scrolling
// a long run list while a case runs. The rule is in the addendum and was written before any counted run.
//
//   npm run build && node scripts/package-dir.mjs
//   node scripts/measure-input-defer.mjs --out=<file.json> [--pairs=20] [--smoke]
//
// Each value comes from a Studio, a project copy and a runner of its own, in the temporary folder; only processes started
// here are ended. --smoke: one pair, no check of the machine's load; it checks the script and counts for nothing.
// RCFD_TEST_ELECTRON_ARGS is passed on, as in tests/support/launch.ts (hosted smoke only).
import { _electron as electron } from '@playwright/test';
import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const repo = path.resolve(root, '..', '..');
const arg = (n) => process.argv.find((a) => a.startsWith(`--${n}=`))?.slice(n.length + 3) ?? '';
const smoke = process.argv.includes('--smoke');
const PAIRS = smoke ? 1 : Number(arg('pairs') || 20);
const out = arg('out') ? path.resolve(arg('out')) : '';
if (!out) throw new Error('usage: node scripts/measure-input-defer.mjs --out=<file.json> [--pairs=20] [--smoke]');
const exe = (n) => (process.platform === 'win32' ? `${n}.exe` : n);
const bin = [process.env.RCFD_MCP_BIN && path.dirname(process.env.RCFD_MCP_BIN), process.env.CARGO_TARGET_DIR && path.join(process.env.CARGO_TARGET_DIR, 'release'), path.join(repo, 'target', 'release')].find((d) => d && existsSync(path.join(d, exe('rcfd-mcp'))));
if (!bin) throw new Error('rcfd-mcp not found: cargo build --release, or set RCFD_MCP_BIN');
const { executable } = JSON.parse(readFileSync(path.join(root, 'out', 'packaged.json'), 'utf8'));
const LONG = ['solver.max_iterations=1000000', 'solver.tolerance_u=1e-14', 'solver.tolerance_p=1e-14'];
const FEATURE = 'DeferRendererTasksAfterInput';
const LISTED = 300;
const KEYS = [...'cavity-re100', ...Array(12).fill('Backspace')];
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function until(f, ms, what) {
  for (const end = Date.now() + ms; ; await sleep(25)) {
    const v = await f();
    if (v) return v;
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}`);
  }
}

// ---- the machine
const cpu = () => os.cpus().reduce((s, c) => [s[0] + c.times.idle, s[1] + Object.values(c.times).reduce((a, b) => a + b, 0)], [0, 0]);
async function busy() {
  const a = cpu();
  await sleep(2000);
  const b = cpu();
  return 1 - (b[0] - a[0]) / Math.max(1, b[1] - a[1]);
}

// ---- one Studio with its own project and runner
async function withStudio(side, listed, body) {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1239-'));
  const project = path.join(dir, 'quick-start');
  cpSync(path.join(repo, 'example-projects', 'quick-start'), project, { recursive: true });
  mkdirSync(path.join(project, '.rcfd'), { recursive: true });
  writeFileSync(path.join(project, '.rcfd', 'runner-config.json'), JSON.stringify({ max_runs: 1 }) + '\n');
  const at = new Date().toISOString();
  for (let i = 0; i < listed; i++) {
    const id = `r-20261116T000000-${i.toString(16).padStart(4, '0')}`;
    const run = path.join(project, 'runs', id);
    mkdirSync(run, { recursive: true });
    writeFileSync(path.join(run, 'run.json'), JSON.stringify({ id, case: 'cases/cavity-re100.toml', case_snapshot_hash: 'fnv64:0000000000000000', solver_version: 'rcfd 0.1.0', settings: { mem_mb: null, priority: 0, set: [], threads: 1 }, created: at }, null, 2) + '\n');
    writeFileSync(path.join(run, 'status.json'), JSON.stringify({ state: 'finished', step: 100 + i, time: 0, pid: null, updated: at, reason: 'step limit', exit_code: 0 }, null, 2) + '\n');
  }
  const runnerExe = path.join(bin, exe('rcfd-runner'));
  const cli = (...a) => execFileSync(runnerExe, [...a, '--project', project], { cwd: project, encoding: 'utf8', windowsHide: true }).trim();
  const env = Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith('RCFD_STUDIO_')));
  // one list: a second --disable-features would replace the first
  const off = ['CalculateNativeWinOcclusion', ...(side === 'B' ? [FEATURE] : [])].join(',');
  let app = null;
  let run = null;
  try {
    // no pipe to the runner's starter: the service would inherit it on Windows (ADR 0146)
    if (spawnSync(runnerExe, ['ensure', '--project', project, '--quiet'], { cwd: project, stdio: 'ignore', windowsHide: true }).status !== 0) throw new Error('rcfd-runner ensure failed');
    app = await electron.launch({
      chromiumSandbox: true,
      executablePath: executable,
      args: [...(process.env.RCFD_TEST_ELECTRON_ARGS ?? '').split(' ').filter(Boolean), `--disable-features=${off}`, '--pages'],
      env: { ...env, RCFD_STUDIO_MCP: path.join(bin, exe('rcfd-mcp')), RCFD_STUDIO_RECENT: path.join(dir, 'recent.json'), RCFD_STUDIO_STATE_DIR: path.join(dir, 'state'), RCFD_SITES_FILE: path.join(dir, 'no-sites.toml'), RCFD_STUDIO_CLAUDE: path.join(dir, 'no-claude') },
    });
    const page = await app.firstWindow();
    await page.waitForFunction(() => document.querySelector('h1')?.textContent === 'No project open');
    await app.evaluate(({ BrowserWindow, dialog }, folder) => {
      BrowserWindow.getAllWindows()[0].setContentSize(1440, 900);
      dialog.showOpenDialog = async () => ({ canceled: false, filePaths: [folder] });
    }, project);
    await page.getByRole('button', { name: 'Open project folder…' }).click();
    await page.getByRole('heading', { level: 1, name: /Quick start/ }).waitFor({ timeout: 20_000 });
    await page.getByRole('tab', { name: 'Runs' }).click();
    await page.getByRole('region', { name: 'Start a run' }).waitFor();
    const status = (id) => JSON.parse(readFileSync(path.join(project, 'runs', id, 'status.json'), 'utf8'));
    const running = async (id) => {
      run = id;
      await until(() => existsSync(path.join(project, 'runs', id, 'status.json')) && status(id).state === 'running', 30_000, 'the run to be running');
      await page.locator(`.rv-case[data-run="${id}"][data-state="running"]`).waitFor({ timeout: 15_000 });
      await sleep(1500);
    };
    return await body({ page, cli, running, gpu: await app.evaluate(({ app: a }) => a.getGPUFeatureStatus()) });
  } finally {
    if (run) {
      try {
        cli('cancel', run);
        await until(() => ['cancelled', 'finished', 'failed'].includes(JSON.parse(readFileSync(path.join(project, 'runs', run, 'status.json'), 'utf8')).state), 20_000, 'the run to end');
      } catch {
        // over already, or never written: the runner's shutdown below, then the leftovers are named
      }
    }
    await app?.close().catch(() => undefined);
    try {
      cli('shutdown');
    } catch {
      // not running
    }
    await sleep(500);
    try {
      rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    } catch (e) {
      console.error(`left behind: ${dir} (${e.code})`);
    }
  }
}

// ---- the answers: the page gets the state with the request (received), the note is in the DOM (shown); ms after the
// main process had the engine's answer, as run-control.spec.ts measures them
async function answer(page, action, act) {
  const seq = await page.evaluate(async () => ((await window.studioProject.state()).project.runRequests?.[0]?.seq ?? 0) + 1);
  await page.evaluate((want) => {
    const now = () => performance.timeOrigin + performance.now();
    const w = (window.__f1239 = { recv: null, shown: null });
    const id = window.studioProject.onState((st) => {
      if (w.recv === null && st.project?.runRequests?.some((q) => q.seq === want)) {
        w.recv = now();
        window.studioProject.offState(id);
      }
    });
    const o = new MutationObserver(() => {
      if (document.querySelector(`.rv-table .rc-pending[data-request-seq="${want}"]`)) {
        w.shown = now();
        o.disconnect();
      }
    });
    o.observe(document.body, { subtree: true, childList: true, attributes: true });
  }, seq);
  await act();
  const seen = await until(() => page.evaluate(() => (window.__f1239.recv !== null && window.__f1239.shown !== null ? window.__f1239 : null)), 5000, action).catch(() => page.evaluate(() => window.__f1239));
  const q = await page.evaluate(async (want) => (await window.studioProject.state()).project.runRequests.find((r) => r.seq === want), seq);
  if (!q || q.action !== action || q.outcome !== 'accepted') throw new Error(`${action}: ${JSON.stringify(q)}`);
  return { run: q.run, received: seen.recv === null ? null : seen.recv - q.answeredAt, shown: seen.shown === null ? null : seen.shown - q.answeredAt };
}
const enter = async (target) => {
  await target.focus();
  await target.page().keyboard.press('Enter');
};

const control = (side) =>
  withStudio(side, 0, async ({ page, running, gpu }) => {
    const bar = page.getByRole('region', { name: 'Start a run' });
    await enter(bar.getByRole('button', { name: 'Queue…' }));
    const form = page.getByRole('group', { name: /^Queue / });
    await form.getByRole('textbox', { name: 'Settings for this run' }).focus();
    await page.keyboard.type(LONG.join('\n'));
    const queue = await answer(page, 'project.queue_case', () => enter(form.getByRole('button', { name: 'Add to the queue' })));
    await running(queue.run);

    // typing: the key's own time to the start of the second frame after it (the first one draws the change)
    await page.getByRole('textbox', { name: 'Filter runs by case or run id' }).focus();
    await page.evaluate(() => {
      window.__keys = [];
      document.addEventListener('keydown', (e) => requestAnimationFrame(() => requestAnimationFrame(() => window.__keys.push(performance.now() - e.timeStamp))), true);
    });
    for (let round = 0; round < 3; round++) {
      for (const k of KEYS) {
        await page.keyboard.press(k);
        await sleep(80);
      }
    }
    await sleep(300);
    const typing = await page.evaluate(() => window.__keys);
    if (typing.length !== 3 * KEYS.length) throw new Error(`typing: ${typing.length} keys measured`);

    await page.locator(`.rv-case[data-run="${queue.run}"]`).click();
    const stopButton = page.locator('aside.rv-run .rc-run').getByRole('button', { name: 'Stop…' });
    await enter(stopButton);
    const confirm = page.getByRole('alertdialog');
    await confirm.waitFor();
    const stop = await answer(page, 'project.stop_run', () => enter(confirm.getByRole('button', { name: 'Stop the run' })));
    return { queue, stop, typing, gpu };
  });

const scroll = (side) =>
  withStudio(side, LISTED, async ({ page, cli, running }) => {
    await running(cli('start', 'cases/cavity-re100.toml', '--no-runner', ...LONG.flatMap((s) => ['--set', s])));
    const box = await page.locator('.rv-scroll').boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.evaluate(() => {
      const w = (window.__scroll = { on: true, frames: [], tops: [] });
      const el = document.querySelector('.rv-scroll');
      const f = (t) => {
        w.frames.push(t);
        w.tops.push(el.scrollTop);
        if (w.on) requestAnimationFrame(f);
      };
      requestAnimationFrame(f);
    });
    for (const dy of [60, -60]) {
      for (let i = 0; i < 120; i++) {
        await page.mouse.wheel(0, dy);
        await sleep(16);
      }
    }
    const { frames, tops } = await page.evaluate(() => ((window.__scroll.on = false), window.__scroll));
    if (Math.max(...tops) < 1000) throw new Error(`the run list did not scroll (${Math.max(...tops)} px)`);
    return { frames: frames.slice(1).map((t, i) => t - frames[i]) };
  });

// ---- the numbers of the rule
const q = (v, p) => {
  const s = [...v].sort((a, b) => a - b);
  const x = p * (s.length - 1);
  return s[Math.floor(x)] + (s[Math.ceil(x)] - s[Math.floor(x)]) * (x % 1);
};
let seed = 1239;
const random = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
/** B - A of `stat` over the pooled values of the pairs' launches, and its 95 % interval, the pairs resampled. */
function compare(pairs, values, stat) {
  const ok = pairs.filter((p) => values(p.A).length && values(p.B).length);
  if (ok.length === 0) return { pairs: 0 };
  const d = (ps) => stat(ps.flatMap((p) => values(p.B))) - stat(ps.flatMap((p) => values(p.A)));
  const b = Array.from({ length: 10_000 }, () => d(ok.map(() => ok[Math.floor(random() * ok.length)]))).sort((x, y) => x - y);
  return { pairs: ok.length, A: stat(ok.flatMap((p) => values(p.A))), B: stat(ok.flatMap((p) => values(p.B))), diff: d(ok), low: b[249], high: b[9749] };
}
const one = (f) => (l) => (f(l) === null ? [] : [f(l)]);
const median = (v) => q(v, 0.5);
const p95 = (v) => q(v, 0.95);
const late = (v) => (100 * v.filter((x) => x > 33.4).length) / v.length;

const pairs = [];
const dropped = [];
for (let i = 1; pairs.length < PAIRS && dropped.length <= 4; i++) {
  const pair = { i, load: [] };
  let why = null;
  for (const side of i % 2 ? ['A', 'B'] : ['B', 'A']) {
    const load = await busy();
    pair.load.push(load);
    if (!smoke && load > 0.2) {
      why = `CPU ${(100 * load).toFixed(0)} % busy before side ${side}`;
      break;
    }
    pair[side] = { ...(await control(side)), ...(await scroll(side)) };
  }
  if (why) dropped.push({ i, why });
  else pairs.push(pair);
  console.log(`pair ${i}: ${why ?? 'measured'}`);
  writeFileSync(out, JSON.stringify({ smoke, feature: FEATURE, cpu: os.cpus()[0].model, platform: process.platform, dropped, pairs }, null, 1) + '\n');
}
const result = {
  stopShown: compare(pairs, one((l) => l.stop.shown), median),
  stopReceived: compare(pairs, one((l) => l.stop.received), median),
  queueShown: compare(pairs, one((l) => l.queue.shown), median),
  queueReceived: compare(pairs, one((l) => l.queue.received), median),
  typingMedian: compare(pairs, (l) => l.typing, median),
  typingP95: compare(pairs, (l) => l.typing, p95),
  scrollP95: compare(pairs, (l) => l.frames, p95),
  scrollLatePercent: compare(pairs, (l) => l.frames, late),
};
writeFileSync(out, JSON.stringify({ smoke, feature: FEATURE, cpu: os.cpus()[0].model, platform: process.platform, valid: !smoke && pairs.length === PAIRS, dropped, result, pairs }, null, 1) + '\n');
for (const [k, v] of Object.entries(result)) console.log(k, JSON.stringify(v));
if (!smoke && pairs.length < PAIRS) {
  console.error(`not valid: ${pairs.length} of ${PAIRS} pairs, ${dropped.length} dropped`);
  process.exit(1);
}
