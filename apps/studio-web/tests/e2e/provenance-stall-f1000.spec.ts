// F-1000, ADR 0843: KK3, KK2 (c) with the renderer held for 2500 ms at the first of the two late Ctrl+I keys, as a
// loaded machine holds its frames: two keys in flight with the popover of a Runs row open, then Escape, leave the
// popover closed and the focus on the row. The request of a Ctrl+I runs two animation frames and a task after its key
// (afterFocusReturns of src/renderer/commands/CommandPalette.tsx); a record of a pressed key lives 2000 ms and ten frames
// (src/renderer/provenance/registry.ts). The check waits ten frames and 200 ms, then reads the state once.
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
/** Longer than the 2000 ms a record of a pressed key lives by time alone. */
const STALL_MS = 2500;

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
  dir = await mkdtemp(path.join(tmpdir(), 'rcfd-f1000-'));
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

test('KK3: two Ctrl+I in flight on a Runs row, the renderer held 2500 ms at the first, then Escape: the popover stays closed, the focus stays', async () => {
  const { page } = studio!;
  await page.getByRole('tab', { name: 'Runs' }).click();
  await expect(page.getByRole('grid', { name: /^Runs of / })).toBeVisible();
  const row = runRow(page, RE100);
  await page.mouse.move(2, 890);
  await row.focus();
  await expect(row).toBeFocused();
  await page.keyboard.press('Control+i');
  expect(await openName(page)).toBe('iterations');
  // after the registry's own listener (added when the first number mounted): the key is recorded, then the thread held
  await page.evaluate((ms) => {
    const hold = (e: KeyboardEvent) => {
      if (!e.ctrlKey || e.key.toLowerCase() !== 'i') return;
      window.removeEventListener('keydown', hold, true);
      const t = performance.now();
      while (performance.now() - t < ms) {
        // the renderer's thread is held: no frame, no task
      }
    };
    window.addEventListener('keydown', hold, true);
  }, STALL_MS);
  await page.keyboard.press('Control+i');
  await page.keyboard.press('Control+i');
  await page.keyboard.press('Escape');
  await settle(page);
  // read once: a popover a late key opened again would be here now
  expect(await page.locator('.pv-pop').count(), 'held renderer, two keys in flight: a popover open after Escape').toBe(0);
  expect(await row.evaluate((e) => e === document.activeElement), 'held renderer, two keys in flight: the focus back on the row').toBe(true);
});
