// F-1372, ADR 1463: a number of the selected run opened by Enter or by a click, and Escape before the popover's dialog has
// the focus. The key is about that popover: it closes, and the focus is on the number (askOpen of
// src/renderer/provenance/registry.ts, as Ctrl+I's since ADR 0845). Lost, the popover stays and keeps the page inert, so
// that the next number cannot take the focus. The order is forced (amendment 1): the dialog's own focus() is put off by one
// task, and the Escape comes first in it; or the click and the Escape come in one task, before the popover is mounted.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { killPid } from '../support/rcfd.js';
import { copyExample, findMcp, mcpPids, NO_MCP, stubDialog } from '../support/project.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'default', timeout: 120_000 });

/** quick-start: the lid-driven cavity at Re 100, with its residuals. */
const RE100 = 'r-20261028T152641-f8c2';

let dir = '';
let quick = '';
let studio: Studio | null = null;

const runRow = (page: Page, id: string): Locator => page.getByRole('row').filter({ has: page.locator(`[data-run="${id}"]`) });
const popover = (page: Page): Locator => page.locator('.pv-pop [role="dialog"], .pv-pop[role="dialog"]');
const number = (page: Page, name: RegExp): Locator => page.locator('aside.rv-run').getByRole('button', { name });

/** Ten animation frames, then 200 ms: KK3's settle. */
const settle = (page: Page): Promise<void> =>
  page.evaluate(
    () =>
      new Promise<void>((done) => {
        let n = 0;
        const f = () => (++n >= 10 ? setTimeout(done, 200) : requestAnimationFrame(f));
        requestAnimationFrame(f);
      }),
  );

test.beforeAll(async () => {
  dir = await mkdtemp(path.join(tmpdir(), 'rcfd-f1372-'));
  quick = await copyExample('quick-start', dir);
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  const { app, page } = studio;
  await stubDialog(app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 30_000 });
});

test.afterAll(async () => {
  await studio?.app.close().catch(() => undefined);
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

/** How often a forced order is made. */
const TIMES = 10;

interface Forced {
  readonly popover: boolean;
  readonly inDialog: boolean;
}

/** Puts off the next focus() of a popover's dialog by one task, and sends an Escape first in it; notes the page then. */
async function escapeBeforeFocus(page: Page): Promise<void> {
  await page.evaluate(() => {
    const w = window as unknown as { f1372?: Forced };
    delete w.f1372;
    const own = HTMLElement.prototype.focus;
    HTMLElement.prototype.focus = function (this: HTMLElement, o?: FocusOptions) {
      if (!this.matches('.pv-pop [role="dialog"]')) return own.call(this, o);
      HTMLElement.prototype.focus = own;
      setTimeout(() => {
        const at = document.activeElement ?? document.body;
        w.f1372 = { popover: document.querySelector('.pv-pop') !== null, inDialog: at.closest('.pv-pop') !== null };
        at.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }));
        if (this.isConnected) own.call(this, o);
      }, 0);
    };
  });
}

const forced = (page: Page) => page.evaluate(() => (window as unknown as { f1372?: Forced }).f1372);
const hasFocus = (l: Locator) => l.evaluate((e) => e === document.activeElement);

async function selectRun(page: Page): Promise<{ first: Locator; next: Locator }> {
  await page.getByRole('tab', { name: 'Runs' }).click();
  await expect(page.getByRole('grid', { name: /^Runs of / })).toBeVisible();
  await runRow(page, RE100).click();
  await expect(page.locator('aside.rv-run')).toHaveAttribute('data-run', RE100);
  const first = number(page, /^Provenance of solver time: /);
  const next = number(page, /^Provenance of (iterations|steps): /);
  await expect(first).toHaveCount(1);
  await expect(next).toHaveCount(1);
  return { first, next };
}

const enter = async (page: Page, n: Locator): Promise<void> => {
  await escapeBeforeFocus(page);
  await n.focus();
  await page.keyboard.press('Enter');
};
const click = async (page: Page, n: Locator): Promise<void> => {
  await escapeBeforeFocus(page);
  await n.click();
};
/** The click and the Escape in one task, as a page that was held gets them. */
const inARow = async (_: Page, n: Locator): Promise<void> => {
  await n.focus();
  await n.evaluate((e) => {
    (e as HTMLElement).click();
    (window as unknown as { f1372?: Forced }).f1372 = { popover: document.querySelector('.pv-pop') !== null, inDialog: false };
    (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }));
  });
};

for (const [name, open, mounted] of [
  ['FO1: Enter on a number, Escape before the popover has the focus', enter, true],
  ['FO2: a click on a number, Escape before the popover has the focus', click, true],
  ['FO5: a click on a number and Escape in one task', inARow, false],
] as const) {
  test(`${name}: no popover stays, the focus is on the number, the next number can take it`, async () => {
    const { page } = studio!;
    const { first, next } = await selectRun(page);
    for (let i = 0; i < TIMES; i++) {
      await open(page, first);
      await settle(page);
      expect(await forced(page), `time ${i + 1}: the order was forced`).toEqual({ popover: mounted, inDialog: false });
      // read once: a popover the key did not close is still here
      expect(await popover(page).count(), `time ${i + 1}: a popover open after Escape`).toBe(0);
      expect(await hasFocus(first), `time ${i + 1}: the focus on the number`).toBe(true);
      await next.focus();
      expect(await hasFocus(next), `time ${i + 1}: the next number takes the focus`).toBe(true);
    }
  });
}

test('FO3: Enter on a number, Escape once the dialog has the focus: it closes as before, the focus is on the number', async () => {
  const { page } = studio!;
  const { first } = await selectRun(page);
  await first.focus();
  await page.keyboard.press('Enter');
  await expect(popover(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(popover(page)).toHaveCount(0);
  await expect(first).toBeFocused();
});
