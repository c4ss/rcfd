// F-1000, ADR 0843 amendment 1: KK4, an Escape pressed in the gap of a step: a Ctrl+I pressed while the popover of a Runs
// row is open steps to the row's next number, which empties the popover root at once and mounts the next one a render
// later; the renderer is held in that gap (1500 ms, as a loaded machine holds it), and an Escape pressed meanwhile is
// handled before the next popover mounts. The popover stays closed and the focus on the row. The check waits ten frames
// and 200 ms, then reads the state once.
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
/** The renderer held in the gap of the step; the Escape is sent GAP_ESCAPE_MS after the Ctrl+I, inside the hold. */
const HOLD_MS = 1500;
const GAP_ESCAPE_MS = 300;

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

/** Ten animation frames, then 200 ms: KK2's settle. */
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
  dir = await mkdtemp(path.join(tmpdir(), 'rcfd-f1000-gap-'));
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

test('KK4: Ctrl+I steps on a Runs row, the renderer held in the gap, Escape pressed in it: the popover stays closed, the focus stays', async () => {
  const { page } = studio!;
  await page.getByRole('tab', { name: 'Runs' }).click();
  await expect(page.getByRole('grid', { name: /^Runs of / })).toBeVisible();
  const row = runRow(page, RE100);
  await page.mouse.move(2, 890);
  await row.focus();
  await expect(row).toBeFocused();
  await page.keyboard.press('Control+i');
  expect(await openName(page)).toBe('iterations');
  // at the first popover removed (the step's), the renderer's thread is held: no frame, no task, no render
  await page.evaluate((ms) => {
    const seen = new MutationObserver((records) => {
      const gone = records.some((r) => [...r.removedNodes].some((n) => n instanceof Element && (n.matches('.pv-pop') || n.querySelector('.pv-pop') !== null)));
      if (!gone) return;
      seen.disconnect();
      const t = performance.now();
      while (performance.now() - t < ms) {
        // held in the gap between the removed popover and the next one
      }
    });
    seen.observe(document.body, { subtree: true, childList: true });
  }, HOLD_MS);
  await page.keyboard.press('Control+i');
  await new Promise((r) => setTimeout(r, GAP_ESCAPE_MS));
  await page.keyboard.press('Escape');
  await settle(page);
  // read once: the stepped popover mounted after the Escape would be here now
  expect(await page.locator('.pv-pop').count(), 'Escape in the gap of a step: a popover open after Escape').toBe(0);
  expect(await row.evaluate((e) => e === document.activeElement), 'Escape in the gap of a step: the focus back on the row').toBe(true);
});
