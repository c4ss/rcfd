// F-1004, ADR 0871: KK8, the order O3 of KK3's failure in whole npm test runs, made on purpose. With the popover of a
// Runs row open, its dialog loses the focus to no element (as it did just before KK3's first late key in ADR 0851's
// traces); then two Ctrl+I and an Escape reach the page before any frame, as keys queued behind a held renderer do. The
// Escape is about the popover open (RX of src/renderer/provenance/registry.ts): it closes, both late requests are spent,
// and the focus is back on the row. The check waits ten frames and 200 ms (KK3's settle), then reads the state once.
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
const popover = (page: Page): Locator => page.locator('.pv-pop [role="dialog"], .pv-pop[role="dialog"]').first();

/** The name of the popover that is open, once the run's record is read. */
async function openName(page: Page): Promise<string> {
  const d = popover(page);
  await expect(d).toBeVisible();
  await expect(d.locator('[data-fact="Engine"] dd')).not.toHaveText('reading…');
  return ((await d.getAttribute('aria-label')) ?? '').replace(/^Provenance of /, '');
}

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
  dir = await mkdtemp(path.join(tmpdir(), 'rcfd-f1004-'));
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

test('KK8: the focus lost from the popover of a Runs row, two Ctrl+I and Escape before any frame: the popover closes, the focus goes back to the row', async () => {
  const { page } = studio!;
  await page.getByRole('tab', { name: 'Runs' }).click();
  await expect(page.getByRole('grid', { name: /^Runs of / })).toBeVisible();
  const row = runRow(page, RE100);
  await page.mouse.move(2, 890);
  await row.focus();
  await expect(row).toBeFocused();
  await page.keyboard.press('Control+i');
  expect(await openName(page)).toBe('iterations');
  // one task: the focus to no element, then the keys a held renderer gets in a row; only microtasks between them
  const lost = await page.evaluate(async () => {
    (document.activeElement as HTMLElement | null)?.blur();
    const atBody = document.activeElement === document.body && document.querySelectorAll('.pv-pop').length === 1;
    const key = (k: string, ctrl: boolean) =>
      document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key: k, code: k === 'Escape' ? 'Escape' : 'KeyI', ctrlKey: ctrl, bubbles: true, cancelable: true }));
    key('i', true);
    await Promise.resolve();
    key('i', true);
    await Promise.resolve();
    key('Escape', false);
    return atBody;
  });
  expect(lost, 'the focus lost to no element with the popover open').toBe(true);
  await settle(page);
  // read once: the popover a late key stepped to would be here now
  const open = await page.locator('.pv-pop [role="dialog"], .pv-pop[role="dialog"]').evaluateAll((ds) => ds.map((d) => d.getAttribute('aria-label')));
  expect(open, 'the focus lost, two keys in flight: a popover open after Escape').toEqual([]);
  expect(await row.evaluate((e) => e === document.activeElement), 'the focus lost, two keys in flight: the focus back on the row').toBe(true);
});
