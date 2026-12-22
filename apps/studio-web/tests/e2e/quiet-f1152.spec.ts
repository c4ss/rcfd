// F-1152 (ADR 1057): the Studio's views through the quiet slots. The 14 stops of ADR 1056's E1 (quiet-f995.spec.ts, its visits
// copied: that spec is not edited), each read whole with the widened invariant and with the reader of bare numbers
// (tests/support/quiet-glance.ts).
//
// - E0b: the negative controls, injected into the live page: ADR 1056's ten, and four of this work.
// - E1w: no finding of the widened invariant. E1g: no number outside a slot marked data-glance.
// - E4b: 14 stops read, every tab of the view bar visited, a PNG of each stop.
//
// Every stop waits until its text is the same in three readings 500 ms apart. Readings and PNGs go to RCFD_F1152_OUT.
// Needs rcfd and rcfd-mcp; without them the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { copyFileSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { cp, rm } from 'node:fs/promises';
import path from 'node:path';
import { copyExample, emptyProject, findMcp, mcpPids, NO_MCP, repoRoot, scratch, stubDialog } from '../support/project.js';
import { appRoot, findRcfd, killPid, NO_RCFD } from '../support/rcfd.js';
import { launchStudio, type Studio } from '../support/studio.js';
import { collectQuiet, type Collected, type Violation } from '../support/quiet.js';
import { collectGlance, judgeWide, TOKEN, type BareNumber } from '../support/quiet-glance.js';

const mcp = findMcp();
test.skip(findRcfd() === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.describe.configure({ mode: 'serial', timeout: 300_000 });

const OUT = process.env['RCFD_F1152_OUT'] || path.join(appRoot, 'test-results-visual', 'f1152');
const RE100 = 'r-20261028T152641-f8c2';
const RE400 = 'r-20261028T152641-97f1';
const CYL = 'r-20261028T152128-d5cb';
const FAN = 'r-20261030T223519-0489';
const CASE = 'cases/cavity-re100.toml';

let dir = '';
let quick = '';
let empty = '';
let studio: Studio;
let page: Page;

interface Reading {
  readonly stop: string;
  readonly png: string;
  readonly found: boolean;
  readonly violations: Violation[];
  readonly bare: BareNumber[];
}
const readings: Reading[] = [];
let tabsAll: string[] = [];
const tabsSeen: string[] = [];
let controls: { violations: Violation[]; bare: BareNumber[] } | null = null;

/** Waits until the text of `sel` is the same in three readings 500 ms apart (at most 30 s): the view has settled. */
async function settled(pg: Page, sel = 'body'): Promise<void> {
  let last = '';
  let same = 0;
  const end = Date.now() + 30_000;
  while (Date.now() < end && same < 2) {
    await pg.waitForTimeout(500);
    const now = await pg.evaluate((s) => document.querySelector(s)?.textContent ?? '', sel);
    same = now === last ? same + 1 : 0;
    last = now;
  }
}

/** Photographs the window and reads its glance layer, once its text has settled. */
async function stop(pg: Page, group: string, name: string): Promise<void> {
  await pg.mouse.move(1439, 899);
  await settled(pg);
  const png = path.join(OUT, group, `${name}.png`);
  await pg.screenshot({ path: png, scale: 'css' });
  const c = (await pg.evaluate(collectQuiet, 'body')) as Collected;
  const bare = await pg.evaluate(collectGlance, ['body', TOKEN] as const);
  readings.push({ stop: name, png, found: c.found, violations: judgeWide(c), bare });
  console.log(`${name}: ${readings.at(-1)!.violations.length} findings, ${bare.length} bare numbers`);
}

test.beforeAll(async () => {
  mkdirSync(path.join(OUT, 'studio'), { recursive: true });
  dir = await scratch('f1152');
  quick = await copyExample('quick-start', dir);
  empty = await emptyProject(dir, 'An empty project');
  mkdirSync(path.join(quick, 'meshes'), { recursive: true });
  copyFileSync(path.join(repoRoot, 'crates', 'rcfd-io', 'tests', 'data', 'hex_v2.2_ascii.msh'), path.join(quick, 'meshes', 'hex.msh'));
  for (const [p, kase, run] of [
    ['wind-tunnel', 'cylinder-re100.toml', CYL],
    ['axial-fan', 'fan01-passage-upwind.toml', FAN],
  ] as const) {
    const from = path.join(repoRoot, 'example-projects', p);
    await cp(path.join(from, 'cases', kase), path.join(quick, 'cases', kase));
    await cp(path.join(from, 'runs', run), path.join(quick, 'runs', run), { recursive: true });
  }
  // the Studio starts its own engine (rcfd serve --ui, which draws mesh pictures), as export-view-f980.spec.ts has it
  studio = await launchStudio({
    RCFD_STUDIO_MCP: mcp!,
    RCFD_STUDIO_RECENT: path.join(dir, 'recent.json'),
    RCFD_SITES_FILE: path.join(dir, 'sites.toml'),
  });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await expect.poll(() => page.evaluate(() => [innerWidth, innerHeight])).toEqual([1440, 900]);
});

test.afterAll(async () => {
  writeFileSync(path.join(OUT, 'quiet.json'), JSON.stringify({ readings, tabsAll, tabsSeen, controls }, null, 2) + '\n');
  await studio?.app.close();
  for (const f of [quick, empty]) for (const p of mcpPids(f)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

test('visits: the negative controls, then the Studio views, each photographed and read whole', async () => {
  await expect(page.getByRole('button', { name: 'Open project folder…' })).toBeEnabled({ timeout: 30_000 });
  await page.evaluate(() => {
    const d = document.createElement('div');
    d.id = 'f1152-controls';
    d.innerHTML =
      '<p>Plain words</p><span>fnv64:0123abcd</span><span data-words="data">runs/r-20261028</span><span>{"client": "x"}</span>' +
      '<span>pid 4242</span><span>2026-12-05T10:11:12</span><span>0.2231117</span><span>One clause; another</span>' +
      '<span>A whole sentence.</span><details><summary>Audit</summary><p>fnv64:feedbeef pid 1.</p></details>' +
      '<p role="alert">The run failed.</p><span data-glance="">-4.4136e2</span><span>42</span><span data-words="data">7</span>' +
      '<span data-glance="">1.23e4</span>' +
      '<div data-canvas-panel="x"><svg width="400" height="200"></svg><span class="big">WWWWWWWWWWWW</span></div>';
    Object.assign(d.style, { position: 'fixed', left: '0', top: '0', width: '600px', background: 'white', zIndex: '9999' });
    document.body.appendChild(d);
    Object.assign(d.querySelector<HTMLElement>('[data-canvas-panel]')!.style, { width: '400px' });
    Object.assign(d.querySelector<HTMLElement>('svg')!.style, { display: 'block' });
    Object.assign(d.querySelector<HTMLElement>('.big')!.style, { display: 'block', fontSize: '60px', lineHeight: '60px', whiteSpace: 'nowrap' });
  });
  const c = (await page.evaluate(collectQuiet, '#f1152-controls')) as Collected;
  controls = { violations: judgeWide(c), bare: await page.evaluate(collectGlance, ['#f1152-controls', TOKEN] as const) };
  await page.evaluate(() => document.getElementById('f1152-controls')?.remove());
  await settled(page);
  await stop(page, 'studio', 'home-empty');
  await page.keyboard.press('Control+,');
  await expect(page.getByRole('radiogroup', { name: 'Theme' })).toBeVisible();
  await settled(page);
  await stop(page, 'studio', 'studio-settings');
  await page.getByRole('button', { name: 'Close settings' }).click();
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: /Quick start/ })).toBeVisible({ timeout: 60_000 });
  await expect(page.locator('.ph-group[data-group="runs"] tr[data-run]').first()).toBeVisible({ timeout: 30_000 });
  await settled(page);
  await stop(page, 'studio', 'home-open');
  // every tab of the view bar, as the page lists them
  const tabs = page.locator('.ph-views [role="tab"]');
  tabsAll = (await tabs.allTextContents()).map((t) => t.trim());
  for (let i = 0; i < tabsAll.length; i++) {
    const tab = tabs.nth(i);
    const name = (await tab.getAttribute('aria-label')) ?? tabsAll[i] ?? `tab-${i}`;
    await tab.click();
    await expect(tab).toHaveAttribute('aria-selected', 'true');
    await settled(page);
    await stop(page, 'studio', `tab-${name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`);
    tabsSeen.push(tabsAll[i]!);
  }
  // a run selected, and the provenance of its step count
  await page.getByRole('tab', { name: 'Runs' }).click();
  await page.locator(`.rv-case[data-run="${RE100}"]`).click();
  const aside = page.locator(`aside.rv-run[data-run="${RE100}"]`);
  await expect(aside.locator('.rv-history, .rv-empty-line').first()).toBeVisible({ timeout: 30_000 });
  await settled(page);
  await stop(page, 'studio', 'runs-selected');
  await aside.getByRole('button', { name: /^Provenance of (iterations|steps): / }).first().click();
  await expect(page.locator('.pv-cmd')).not.toBeEmpty({ timeout: 30_000 });
  await stop(page, 'studio', 'provenance');
  await page.keyboard.press('Escape');
  // the run workspace on a converged run, then compare mode
  await page.getByRole('tab', { name: 'Workspace' }).click();
  const list = page.getByRole('listbox', { name: 'Runs of the project' });
  await list.locator(`[data-run="${RE100}"]`).click();
  await expect(page.locator('.fv-frame[data-ready]')).toHaveCount(1, { timeout: 60_000 });
  await settled(page, '.ws');
  await stop(page, 'studio', 'workspace-run');
  const toggle = page.getByRole('button', { name: 'Compare runs', exact: true });
  await toggle.click();
  await page.getByRole('button', { name: /Compared run/ }).click();
  await page.locator('.ui-popover').getByRole('option', { name: new RegExp(RE400) }).click();
  await page.getByRole('radio', { name: 'Side by side', exact: true }).click();
  await page.getByRole('slider', { name: /^Time of / }).focus();
  await page.keyboard.press('Home');
  for (let i = 0; i < 7; i++) await page.keyboard.press('ArrowRight');
  await expect(page.locator('.cmp-view[data-view="b"] .fv-frame[data-ready]')).toHaveCount(1, { timeout: 60_000 });
  await settled(page, '.ws');
  await stop(page, 'studio', 'workspace-compare');
  await toggle.click();
  // the command palette
  await page.keyboard.press('Control+K');
  await expect(page.getByRole('dialog', { name: 'Command palette' }).getByRole('option').first()).toBeVisible();
  await stop(page, 'studio', 'palette');
  await page.keyboard.press('Escape');
  // the case editor
  await page.getByRole('tab', { name: 'Home' }).click();
  await page.getByRole('button', { name: `Edit ${CASE}`, exact: true }).click();
  await expect(page.getByRole('heading', { level: 2, name: 'Set in this case' })).toBeVisible({ timeout: 60_000 });
  await settled(page);
  await stop(page, 'studio', 'case-editor');
  // a session's settings, and the decision Close session asks for
  await page.evaluate(() => (location.hash = '#/settings'));
  await page.getByRole('button', { name: 'New session from defaults' }).click();
  await expect(page.getByRole('heading', { level: 2, name: 'Set in this case' })).toBeVisible({ timeout: 60_000 });
  await settled(page);
  await stop(page, 'studio', 'settings');
  await page.getByRole('button', { name: 'Close session' }).click();
  const panel = page.getByRole('alertdialog', { name: /^Close session / });
  await expect(panel).toBeVisible();
  await stop(page, 'studio', 'decision');
  await panel.getByRole('button', { name: 'Keep the session' }).click();
});

// one test, a soft assertion each: in a serial file a miss of one would stop the others
test('E0b, E1w, E1g, E4b: the readings against their registered limits', () => {
  const got = (controls?.violations ?? []).map((v) => (v.rule === 'machine' ? v.what : v.rule)).sort();
  const want = ['hash', 'ink', 'iso time', 'json', 'long float', 'long float', 'paragraph', 'pid', 'run path', 'sentence', 'sentence'].sort();
  expect.soft(got, 'E0b: exactly the negative controls').toEqual(want);
  expect.soft((controls?.bare ?? []).map((b) => b.text), 'E0b: the bare numbers').toEqual(['pid 4242', '0.2231117', '42', '7']);
  const findings = readings.flatMap((r) => r.violations.map((v) => `${r.stop}: ${v.rule}/${v.what}: ${v.text}`));
  expect.soft(findings, 'E1w: every Studio view holds the widened invariant').toEqual([]);
  expect.soft(readings.flatMap((r) => r.bare.map((b) => `${r.stop}: ${b.text} (${b.where})`)), 'E1g: every number is in a slot').toEqual([]);
  expect.soft(readings.length, 'E4b: the stops read').toBe(14);
  expect.soft(readings.every((r) => r.found), 'E4b: every root found').toBe(true);
  expect.soft(tabsAll.length, 'E4b: the view bar has tabs').toBeGreaterThan(0);
  expect.soft(tabsSeen, 'E4b: every tab visited').toEqual(tabsAll);
  expect.soft(readings.filter((r) => existsSync(r.png)).length, 'E4b: a PNG of each stop').toBe(14);
});
