// The residuals of the runs table open their provenance, in the packaged Studio against the real engine (KR), by the
// pointer and by the keyboard (KK), each against the engine's own answer asked by a second rcfd-mcp of the test's own.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';
import { killPid } from '../support/rcfd.js';
import { copyExample, findMcp, mcpPids, NO_MCP, stubDialog } from '../support/project.js';
import { findRunner, NO_RUNNER, Runner } from '../support/runner.js';
import { ProjectServer } from '../../src/main/project/server.js';

const mcp = findMcp();
const runnerExe = findRunner();
test.skip(!mcp, NO_MCP);
test.skip(!runnerExe, NO_RUNNER);
// in file order in one window; a test that fails does not stop the others (a new window opens the project again)
test.describe.configure({ mode: 'default', timeout: 180_000 });

/** quick-start: the two lid-driven cavities, on one mesh, with stored fields. */
const RE100 = 'r-20261028T152641-f8c2';
const RE400 = 'r-20261028T152641-97f1';

let dir = '';
let quick = '';
let aside = '';
let studio: Studio | null = null;
const runners: Runner[] = [];
const folders: string[] = [];

type Json = Record<string, unknown>;
type Facts = Record<string, string>;

/** An answer of the engine outside the Studio: a server of the test's own on `folder`. */
async function ask(folder: string, tool: string, args: Json = {}, readOnly = true): Promise<Json> {
  const s = await ProjectServer.start(mcp!, folder, undefined, { readOnly });
  try {
    return (await s.callTool(tool, args, 60_000)) as Json;
  } finally {
    await s.close();
  }
}

const solverOf = (run: string): string => (JSON.parse(readFileSync(path.join(quick, 'runs', run, 'run.json'), 'utf8')) as { solver_version: string }).solver_version;
const bitsOf = (v: number): bigint => new BigInt64Array(new Float64Array([v]).buffer)[0]!;

async function open(folder: string, name: RegExp): Promise<void> {
  const { app, page } = studio!;
  const close = page.getByRole('button', { name: 'Close project' });
  if (await close.isVisible()) await close.click();
  await stubDialog(app, folder);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name })).toBeVisible({ timeout: 30_000 });
}

const popover = (page: Page): Locator => page.locator('.pv-pop [role="dialog"], .pv-pop[role="dialog"]').first();

/** The facts of the popover that is open, once the run's record is read. */
async function read(page: Page): Promise<Facts> {
  const d = popover(page);
  await expect(d).toBeVisible();
  await expect(d.locator('[data-fact="Engine"] dd')).not.toHaveText('reading…');
  await expect(d.locator('[data-fact="Unit"] dd')).not.toHaveText('reading…');
  const facts = await d.locator('[data-fact]').evaluateAll((rows) => Object.fromEntries(rows.map((r) => [r.getAttribute('data-fact')!, r.querySelector('dd')!.textContent ?? ''])));
  return { ...facts, name: ((await d.getAttribute('aria-label')) ?? '').replace(/^Provenance of /, '') };
}

async function shut(page: Page): Promise<void> {
  await page.keyboard.press('Escape');
  await expect(page.locator('.pv-pop')).toHaveCount(0);
}

async function unfocus(page: Page): Promise<void> {
  await page.mouse.move(2, 890);
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
}

/** By the pointer where a click is the row's or the segment's: the pointer on the number and Ctrl+I. */
async function byHover(page: Page, t: Locator): Promise<Facts> {
  await unfocus(page);
  await expect(t).toHaveCount(1);
  await t.hover();
  await page.keyboard.press('Control+i');
  await expect(t).toHaveAttribute('data-provenance-open', '');
  const f = await read(page);
  await shut(page);
  return f;
}

/** By the keyboard: the focus on `host`, Ctrl+I until `t` is open (at most 12 times); Escape gives the focus back. */
async function byKeys(page: Page, host: Locator, t: Locator): Promise<Facts> {
  await unfocus(page);
  await host.focus();
  await expect(host).toBeFocused();
  for (let i = 0; i < 12; i++) {
    await page.keyboard.press('Control+i');
    await expect(popover(page)).toBeVisible();
    await page.evaluate(() => new Promise((d) => requestAnimationFrame(() => requestAnimationFrame(d))));
    if ((await t.getAttribute('data-provenance-open')) !== null) break;
  }
  await expect(t).toHaveAttribute('data-provenance-open', '');
  const f = await read(page);
  await shut(page);
  await expect(host).toBeFocused();
  return f;
}

const exactOf = (f: Facts): number => Number(/\(([^)]*)\)$/.exec(f['Value'] ?? '')?.[1] ?? f['Value']);

const runRow = (page: Page, id: string): Locator => page.getByRole('row').filter({ has: page.locator(`[data-run="${id}"]`) });
const residual = (page: Page, id: string, eq: string): Locator => runRow(page, id).locator(`.rv-res[data-residual="${eq}"] [data-provenance-member]`);

test.beforeAll(async () => {
  dir = await mkdtemp(path.join(tmpdir(), 'rcfd-f828b-'));
  quick = await copyExample('quick-start', dir);
  await mkdir(path.join(dir, 'untouched'));
  aside = await copyExample('quick-start', path.join(dir, 'untouched'));
  folders.push(quick, aside);
  studio = await launchStudio({ RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await expect.poll(() => studio!.page.evaluate(() => [innerWidth, innerHeight])).toEqual([1440, 900]);
  await open(quick, /Quick start/);
});

test.afterAll(async () => {
  await studio?.app.close().catch(() => undefined);
  for (const r of runners) await r.cleanUp(null);
  for (const f of folders) for (const p of mcpPids(f)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('KR KK: the runs table’s residuals are run_status’s of their own run; the row and the cell open them', async () => {
  const { page } = studio!;
  await page.getByRole('tab', { name: 'Runs' }).click();
  await expect(page.getByRole('grid', { name: /^Runs of / })).toBeVisible();
  for (const id of [RE100, RE400]) {
    const st = await ask(quick, 'run_status', { run: id });
    const last = (st['last_residual'] as { residuals: Record<string, number> }).residuals;
    const units = (JSON.parse(readFileSync(path.join(quick, 'runs', id, 'output', 'monitors.json'), 'utf8')) as { series: Record<string, { unit: string }> }).series;
    for (const eq of ['u', 'p']) {
      const t = residual(page, id, eq);
      const cell = runRow(page, id).getByRole('gridcell').filter({ has: page.locator(`[data-residual="${eq}"]`) });
      const unit = units[`res_${eq}`]!.unit;
      for (const f of [await byHover(page, t), await byKeys(page, cell, t), await byKeys(page, runRow(page, id), t)]) {
        expect(f.name).toBe(`residual of ${eq}`);
        expect(bitsOf(exactOf(f))).toBe(bitsOf(last[eq]!));
        expect(f['Run']).toBe(id);
        expect(f['File']).toBe(`runs/${id}/residuals.jsonl`);
        expect(f['Unit']).toBe(unit === '' ? `none, empty in runs/${id}/output/monitors.json` : `${unit}, runs/${id}/output/monitors.json`);
        expect(f['Snapshot']).toMatch(/^none: /);
        expect(f['Read by']).toContain('run_status');
        expect(f['Rounded']).toContain('3 significant figures');
        expect(f['Engine']).toBe(solverOf(id));
      }
    }
  }
  // KK: the row: its own number first, u, p, and round again; a lone number stays; Escape gives the row the focus
  const row = runRow(page, RE100);
  await unfocus(page);
  await row.focus();
  const seen: string[] = [];
  for (let i = 0; i < 4; i++) {
    await page.keyboard.press('Control+i');
    await page.evaluate(() => new Promise((d) => requestAnimationFrame(() => requestAnimationFrame(d))));
    seen.push((await read(page)).name!);
  }
  expect(seen).toEqual(['iterations', 'residual of u', 'residual of p', 'iterations']);
  await shut(page);
  await expect(row).toBeFocused();
  const cell = row.getByRole('gridcell').filter({ has: page.locator('[data-residual="u"]') });
  await cell.focus();
  for (let i = 0; i < 2; i++) {
    await page.keyboard.press('Control+i');
    expect((await read(page)).name).toBe('residual of u');
  }
  await expect(page.locator('.pv-pop')).toHaveCount(1);
  await shut(page);
  await expect(cell).toBeFocused();
  // a click in the cell selects the row, as before, and opens nothing
  await residual(page, RE100, 'u').click();
  await expect(page.locator('aside.rv-run')).toHaveAttribute('data-run', RE100);
  await expect(page.locator('.pv-pop')).toHaveCount(0);
});

