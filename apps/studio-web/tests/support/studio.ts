// Starting the packaged Studio (out/packaged, scripts/package-dir.mjs) for the service tests, with the service chosen by
// environment variables (src/main/service/config.ts), and reading its service state from the page.
import { _electron as electron, test, type ElectronApplication, type Page } from '@playwright/test';
import { mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { ServiceState } from '../../src/shared/service.js';
import { until } from './fake-service.js';
import { launchArgs } from './launch.js';
import { noteLaunch } from './leftovers.js';
import { appRoot } from './rcfd.js';

export interface Studio {
  readonly app: ElectronApplication;
  readonly page: Page;
}

/**
 * Launches the packaged Studio with these service variables (and none inherited from the test's own environment), and
 * these arguments (the engine switches of src/main/project/argv.ts, `--no-engine` for the tests of a Studio without an
 * engine, or a project folder).
 *
 * out/packaged has its engine in resources/bin (scripts/package-dir.mjs, ADR 0801 Addendum 21), so a Studio started
 * here can start an rcfd serve of its own when a project opens. Unless the test names one (RCFD_STUDIO_STATE_DIR, or a
 * whole --user-data-dir), that service's record goes to a fresh temporary folder, never to the user data folder the
 * packaged copy shares with an installed Studio. Unless the test names one, RCFD_STUDIO_CLAUDE names a file that is not
 * there, so no test runs the claude of the machine.
 *
 * F-892 (ADR 0789): the folder that holds this Studio's service record, and then the pid Playwright has for it, go to
 * the run's registry (leftovers.ts), so that the global teardown can end a service this Studio leaves behind.
 */
export async function launchStudio(serviceEnv: Record<string, string>, args: readonly string[] = []): Promise<Studio> {
  const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };
  const env: Record<string, string> = {};
  for (const [k, v] of Object.entries(process.env)) if (v !== undefined && !k.startsWith('RCFD_STUDIO_')) env[k] = v;
  const own: Record<string, string> = serviceEnv['RCFD_STUDIO_STATE_DIR'] || args.some((a) => a.startsWith('--user-data-dir')) ? {} : { RCFD_STUDIO_STATE_DIR: scratchState() };
  // F-848: the user's own sites file never reaches a test; a test of sites names its own
  if (!serviceEnv['RCFD_SITES_FILE'] && !env['RCFD_SITES_FILE']) own['RCFD_SITES_FILE'] = path.join(tmpdir(), 'rcfd-studio-tests-no-sites-file.toml');
  // ADR 0801 Addendum 23: a test never reaches the real claude in the installer's folder; one that needs claude names the
  // fake (tests/support/fake-claude-mcp.mjs) itself
  if (!serviceEnv['RCFD_STUDIO_CLAUDE']) own['RCFD_STUDIO_CLAUDE'] = path.join(tmpdir(), 'rcfd-studio-no-claude', 'claude.exe');
  const all = { ...env, ...own, ...serviceEnv };
  const userData = args.find((a) => a.startsWith('--user-data-dir='))?.slice('--user-data-dir='.length);
  const dir = all['RCFD_STUDIO_STATE_DIR'] || userData || '';
  const spec = currentSpec();
  if (dir) noteLaunch({ dir, ...(spec ? { spec } : {}) });
  const app = await electron.launch({ executablePath: executable, ...launchArgs(args), env: all });
  const pid = app.process().pid;
  if (dir && pid !== undefined) noteLaunch({ dir, studioPid: pid, ...(spec ? { spec } : {}) });
  const page = await app.firstWindow();
  await page.waitForFunction(() => document.querySelector('h1')?.textContent === 'No project open');
  return { app, page };
}

/** The spec file of the test or hook that is running, for the registry; null outside one. */
function currentSpec(): string | null {
  try {
    return path.basename(test.info().file);
  } catch {
    return null;
  }
}

/** out/packaged's engine folder: resources/bin beside the executable (Contents/Resources/bin of the macOS bundle). */
export function packagedBin(): string {
  const { executable } = JSON.parse(readFileSync(path.join(appRoot, 'out', 'packaged.json'), 'utf8')) as { executable: string };
  const exeDir = path.dirname(executable);
  return process.platform === 'darwin' ? path.join(exeDir, '..', 'Resources', 'bin') : path.join(exeDir, 'resources', 'bin');
}

const scratchState = (): string => mkdtempSync(path.join(tmpdir(), 'rcfd-studio-state-'));

export const serviceState = (page: Page): Promise<ServiceState> =>
  page.evaluate(async () => {
    const r = await window.studio.request('service.state', {});
    if (!r.ok) throw new Error(r.error.message);
    return r.result;
  });

/** Waits until the page's service state satisfies `ok`, and returns it. */
export function untilState(page: Page, ok: (s: ServiceState) => boolean, timeoutMs = 15_000, what = 'the service state'): Promise<ServiceState> {
  return until(async () => {
    const s = await serviceState(page);
    return ok(s) ? s : null;
  }, timeoutMs, what);
}

/** In the page: collect every state change and every event batch into window globals the test reads back. */
export async function recordInPage(page: Page, session?: string): Promise<void> {
  const r = await page.evaluate(async (sess) => {
    const w = window as unknown as { __states: unknown[]; __batches: unknown[] };
    w.__states = [];
    w.__batches = [];
    const subscription = 1_000_000;
    window.studio.onPush((p) => {
      if (p.kind === 'service.state') w.__states.push(p.state);
      if (p.kind === 'service.events' && p.subscription === subscription) w.__batches.push({ subscription: p.subscription, instance: p.instance, events: p.events, missed: p.missed });
    });
    return window.studio.request('service.subscribe', { subscription, ...(sess === undefined ? {} : { session: sess }) });
  }, session);
  if (!r.ok) throw new Error(`subscribe failed: ${r.error.message}`);
}

export interface PageEvent {
  seq: number;
  session: string;
  kind: string;
  data: unknown;
  instance: number;
}

export const pageEvents = (page: Page): Promise<PageEvent[]> =>
  page.evaluate(() =>
    (window as unknown as { __batches: { instance: number; events: Omit<PageEvent, 'instance'>[] }[] }).__batches.flatMap((b) =>
      b.events.map((e) => ({ ...e, instance: b.instance })),
    ),
  );

export const pageStates = (page: Page): Promise<ServiceState[]> =>
  page.evaluate(() => (window as unknown as { __states: ServiceState[] }).__states);

/**
 * Quits a Studio whose own service is left running (it holds sessions, G7), without waiting for that service.
 *
 * On Windows a child process inherits every inheritable handle of its parent. Playwright starts the Studio with pipes
 * as its standard streams, so the service the Studio starts holds those pipes open too, and Playwright's `close()`
 * (which waits for the pipes to close) would wait until the service ends. This waits for the Studio's own process to
 * end instead and returns `close()`'s promise, to be awaited after the service is stopped.
 */
export async function quitLeavingService(studio: Studio): Promise<{ closed: Promise<void> }> {
  const pid = studio.app.process().pid!;
  const closed = studio.app.close();
  await until(() => !processAlive(pid), 15_000, 'the Studio process to end');
  return { closed };
}

function processAlive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return (e as NodeJS.ErrnoException).code === 'EPERM';
  }
}
