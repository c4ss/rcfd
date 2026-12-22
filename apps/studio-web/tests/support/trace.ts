// F-992 (ADR 1373): a Playwright trace of each failed test, for CI. RCFD_TEST_TRACE:
//   (unset)   no trace, nothing changed
//   steps     the runner's part: steps with their times, errors, attachments
//   windows   also the Studio's window (DOM snapshots around each action, console, requests), but not in WINDOW_OFF
//   all       the window in every file (the measurement of ADR 1373)
//
// Playwright records the contexts of its browser types, and an Electron application's context is in none of them. So
// _electron.launch is wrapped here, once per process (playwright.config.ts imports this file, in the workers too): the
// context joins the set the recorder reads and is announced as a browser's context is. Playwright then starts, cuts and
// drops the trace per test by itself. These names are not public; @playwright/test is pinned, and a version without them
// stops the run here.
import { _electron, chromium, test, type BrowserContext } from '@playwright/test';
import path from 'node:path';

/** Spec files whose window is not traced: the trace costs more than 5 % of their limits (ADR 1373, C1 to C3). */
export const WINDOW_OFF: readonly string[] = [];

const MODES = ['steps', 'windows', 'all'];

/** `use` of playwright.config.ts for RCFD_TEST_TRACE. No screencast: without a GPU the processor draws each of its frames. */
export function traceUse(mode = process.env['RCFD_TEST_TRACE'] ?? ''): object {
  if (mode === '') return {};
  if (!MODES.includes(mode)) throw new Error(`RCFD_TEST_TRACE is ${mode}: one of ${MODES.join(', ')}`);
  if (mode !== 'steps') traceWindows(mode === 'all' ? [] : WINDOW_OFF);
  return { trace: { mode: 'retain-on-failure', snapshots: true, screenshots: false, sources: false } };
}

interface Inside {
  _contexts?: Set<BrowserContext>;
  _instrumentation?: { runAfterCreateBrowserContext?: (c: BrowserContext) => Promise<void> };
}

let wrapped = false;

function traceWindows(off: readonly string[]): void {
  if (wrapped) return;
  wrapped = true;
  const launch = _electron.launch.bind(_electron);
  const contexts = (chromium as unknown as Inside)._contexts;
  if (!(contexts instanceof Set)) throw new Error('tests/support/trace.ts: this @playwright/test has no BrowserType._contexts');
  _electron.launch = async (options) => {
    const app = await launch(options);
    if (off.includes(currentSpec())) return app;
    const context = app.context();
    const announce = (context as unknown as Inside)._instrumentation;
    if (!announce?.runAfterCreateBrowserContext) throw new Error('tests/support/trace.ts: this @playwright/test has no runAfterCreateBrowserContext');
    contexts.add(context);
    context.once('close', () => contexts.delete(context));
    app.once('close', () => contexts.delete(context));
    await announce.runAfterCreateBrowserContext(context);
    return app;
  };
}

function currentSpec(): string {
  try {
    return path.basename(test.info().file);
  } catch {
    return '';
  }
}
