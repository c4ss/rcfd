// F-1381 (ADR 1472): no overlay of the Studio loses a key pressed right after it opens. The opening and the key are given
// to the window one directly after the other: by its own input in the main process, and by CDP without waiting for an
// answer. The packaged Studio with the real engine. The list of the overlays is held by tests/unit/first-keys-f1381.spec.ts.
//   F1381_ROUNDS   rounds for each row and key (default 2: one for each way; the gate runs 10)
import { expect, test, type Locator, type Page } from '@playwright/test';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { copyExample, findMcp, mcpPids, NO_MCP, scratch, stubDialog } from '../support/project.js';
import { findRcfd, killPid, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';
import { findRunner, NO_RUNNER, Runner } from '../support/runner.js';
import { launchStudio, type Studio } from '../support/studio.js';

const rcfd = findRcfd();
const mcp = findMcp();
const runnerExe = findRunner();
test.skip(rcfd === null, NO_RCFD);
test.skip(mcp === null, NO_MCP);
test.skip(runnerExe === null, NO_RUNNER);

const ROUNDS = Number(process.env.F1381_ROUNDS ?? '2');
test.describe.configure({ mode: 'default', timeout: ROUNDS > 2 ? 900_000 : 180_000 });
const ENDED = 'r-20261028T152641-f8c2';
const RE100 = 'cases/cavity-re100.toml';
const LONG = ['solver.max_iterations=1000000', 'solver.tolerance_u=1e-14', 'solver.tolerance_p=1e-14'];
const PALETTE = '.cp-dialog';
const SEARCH = 'Find a command by its name or its id';

let dir = '';
let quick = '';
let service: RunningRcfd;
let runner: Runner;
let studio: Studio;
let page: Page;

async function launch(): Promise<void> {
  await studio?.app.close();
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${service.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]!.setContentSize(1440, 900));
  await stubDialog(studio.app, quick);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.locator(`tr[data-path="${RE100}"]`)).toBeVisible({ timeout: 30_000 });
  // the keys a person's hand sends that reach the page outside the overlay, and the texts of the fields
  await page.evaluate(() => {
    const w = window as unknown as { __sel: string; __out: string[]; __text: string[] };
    Object.assign(w, { __sel: 'none', __out: [], __text: [] });
    document.addEventListener('keydown', (e) => e.isTrusted && !document.querySelector(w.__sel)?.contains(e.target as Node) && w.__out.push(e.key), true);
    document.addEventListener('input', (e) => w.__text.push((e.target as HTMLInputElement).value), true);
  });
}

test.beforeAll(async () => {
  dir = await scratch('f1381');
  quick = await copyExample('quick-start', dir);
  service = await startRcfd(rcfd!);
  runner = new Runner(runnerExe!, quick);
  await launch();
});

test.afterAll(async () => {
  await studio?.app.close().catch(() => undefined);
  await runner?.endAll();
  await service?.stop();
  for (const p of mcpPids(quick)) killPid(p);
  await rm(dir, { recursive: true, force: true }).catch(() => undefined);
});

// ---- the keys

interface Press {
  readonly key: string;
  readonly ctrl?: boolean;
  /** Held down: this many repeats before it is let go. */
  readonly repeats?: number;
}
type Way = 'window' | 'CDP';
const WAYS: readonly Way[] = ['window', 'CDP'];
/** One round after the other, the ways in turn (K3). */
const TEN = Array.from({ length: ROUNDS }, (_, i) => WAYS[i % 2]!);

/** Every press handed over at once: nothing is waited for between them. */
async function send(way: Way, presses: readonly Press[]): Promise<void> {
  if (way === 'window')
    return studio.app.evaluate(({ BrowserWindow }, list) => {
      const c = BrowserWindow.getAllWindows()[0]!.webContents;
      for (const { key, ctrl, repeats } of list) {
        const keyCode = key === ' ' ? 'Space' : key;
        const text = key === 'Enter' ? '\u000d' : key.length === 1 && !ctrl ? key : null;
        for (let i = 0; i <= (repeats ?? 0); i++) {
          const modifiers: ('control' | 'isautorepeat')[] = [...(ctrl ? (['control'] as const) : []), ...(i > 0 ? (['isautorepeat'] as const) : [])];
          c.sendInputEvent({ type: 'keyDown', keyCode, modifiers });
          if (text !== null) c.sendInputEvent({ type: 'char', keyCode: text, modifiers });
        }
        c.sendInputEvent({ type: 'keyUp', keyCode, modifiers: ctrl ? ['control'] : [] });
      }
    }, presses as Press[]);
  const cdp = await page.context().newCDPSession(page);
  const VK: Record<string, number> = { Enter: 13, Escape: 27, Tab: 9, ' ': 32, '.': 190 };
  const all: Promise<unknown>[] = [];
  for (const { key, ctrl, repeats } of presses) {
    const text = ctrl ? undefined : key === 'Enter' ? '\r' : key.length === 1 ? key : undefined;
    const common = {
      key,
      code: key === ' ' ? 'Space' : key === '.' ? 'Period' : key.length === 1 ? `Key${key.toUpperCase()}` : key,
      windowsVirtualKeyCode: VK[key] ?? key.toUpperCase().charCodeAt(0),
      modifiers: ctrl ? 2 : 0,
    };
    for (let i = 0; i <= (repeats ?? 0); i++) all.push(cdp.send('Input.dispatchKeyEvent', { type: text === undefined ? 'rawKeyDown' : 'keyDown', ...common, ...(text === undefined ? {} : { text }), autoRepeat: i > 0 }));
    all.push(cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', ...common }));
  }
  await Promise.all(all);
  await cdp.detach();
}

const watch = (overlay: string) => page.evaluate((s) => Object.assign(window, { __sel: s, __out: [], __text: [] }), overlay);
const outside = () => page.evaluate(() => (window as unknown as { __out: string[] }).__out);
const texts = () => page.evaluate(() => (window as unknown as { __text: string[] }).__text);
const inside = (overlay: string) => page.evaluate((s) => document.querySelector(s)?.contains(document.activeElement) === true, overlay);
const focusName = () => page.evaluate(() => document.activeElement?.getAttribute('aria-label') || document.activeElement?.textContent || document.activeElement?.tagName || '');
const inert = () => page.evaluate(() => [...document.body.children].some((e) => e.hasAttribute('inert') || e.getAttribute('aria-hidden') === 'true'));

interface Row {
  readonly overlay: string;
  readonly opener: () => Locator;
  /** The opening key; Enter on the opener when it is left out. */
  readonly open?: Press;
  /** The focus after Tab, and what the confirming key does; without `confirm` that key is not tried. */
  readonly tab?: string | RegExp;
  readonly confirm?: { readonly key: string; readonly then: () => Promise<void> };
}
const ENTER: Press = { key: 'Enter' };

async function gone(row: Row): Promise<void> {
  await expect(page.locator(row.overlay)).toHaveCount(0);
  await expect(row.opener()).toBeFocused({ timeout: 500 });
  expect(await inert()).toBe(false);
}
/** Closed with Escape. A tooltip that is open takes the first Escape for itself (React Aria), so it is closed before. */
async function shut(row: Row): Promise<void> {
  const overlay = page.locator(row.overlay);
  const tips = () => page.getByRole('tooltip').allInnerTexts();
  if ((await overlay.count()) > 0) {
    const open = await tips();
    if (open.length > 0) {
      await page.keyboard.press('Escape');
      await expect.poll(tips).toEqual([]);
      await expect(overlay, 'the tooltip took this Escape').toBeVisible();
    }
    await page.keyboard.press('Escape');
    await page.waitForTimeout(300);
    if ((await overlay.count()) > 0) console.log(`still open: ${row.overlay}, tooltips ${JSON.stringify([open, await tips()])}, focus ${await focusName()}`);
  }
  await gone(row);
}

async function check(row: Row, before?: () => Promise<void>): Promise<void> {
  const opening = row.open ?? ENTER;
  for (let i = 0; i < ROUNDS; i++) {
    const way = WAYS[i % 2]!;
    const start = async (key: string) => {
      await before?.();
      await row.opener().focus();
      await watch(row.overlay);
      await send(way, [opening, { key }]);
    };
    const openers = opening.key === 'Enter' ? ['Enter'] : opening.key === 'k' || opening.key === '.' ? [] : [opening.key];
    await test.step(`${way}: Escape`, async () => {
      await start('Escape');
      await gone(row);
      expect((await outside()).filter((k) => k !== 'Control'), 'no key on the page').toEqual(openers);
    });
    await test.step(`${way}: Tab`, async () => {
      await start('Tab');
      await expect(page.locator(row.overlay)).toBeVisible();
      if (row.tab) await expect.poll(focusName).toMatch(row.tab);
      expect(await inside(row.overlay), 'the focus is inside after Tab').toBe(true);
      expect((await outside()).filter((k) => k !== 'Control'), 'no key on the page').toEqual(openers);
      await shut(row);
    });
    if (row.confirm)
      await test.step(`${way}: ${row.confirm.key}`, async () => {
        await start(row.confirm!.key);
        await row.confirm!.then();
        expect((await outside()).filter((k) => k !== 'Control'), 'no key on the page').toEqual(openers);
        await shut(row);
      });
  }
}

/** The focus on the tab selects it, so these rows are on the page Runs. */
const runsTab = () => page.getByRole('tab', { name: 'Runs' });
const paletteStays = async () => {
  await expect(page.getByLabel(SEARCH)).toBeFocused();
};

// ---- the palette

const LIST: Row = { overlay: PALETTE, opener: runsTab, open: { key: 'k', ctrl: true }, tab: /^About this command/, confirm: { key: 'Enter', then: paletteStays } };
const STOP: Row = { overlay: PALETTE, opener: runsTab, open: { key: '.', ctrl: true }, tab: /^Back to commands/ };

test('O2: the first opening of the palette in a window keeps the key', async () => {
  test.setTimeout(ROUNDS > 2 ? 1_800_000 : 300_000);
  // a new window for each key: the palette's file is not loaded yet
  await check(LIST, launch);
  // taken back by Escape: the palette opens at the next request
  await launch();
  await runsTab().focus();
  await send('window', [LIST.open!, { key: 'Escape' }]);
  await page.waitForTimeout(1500);
  await gone(LIST);
  await page.keyboard.press('Control+k');
  await expect(page.getByLabel(SEARCH)).toBeFocused();
  await page.keyboard.press('Escape');
  await gone(LIST);
});

test('O3: the first opening on one command keeps the key', async () => {
  test.setTimeout(ROUNDS > 2 ? 1_800_000 : 300_000);
  await check(STOP, launch);
});

test('O2, O3: later openings', async () => {
  await launch();
  await page.keyboard.press('Control+k');
  await expect(page.getByLabel(SEARCH)).toBeFocused();
  await page.keyboard.press('Escape');
  await check(LIST);
  await check(STOP);
});

test('K11: text typed right after the first Ctrl+K is in the field before Enter acts', async () => {
  const WORDS = 'go.studio';
  const typed = async (way: Way) => {
    await page.getByRole('button', { name: 'Close project' }).focus();
    await watch(PALETTE);
    await send(way, [{ key: 'k', ctrl: true }, ...[...WORDS].map((key) => ({ key })), ENTER]);
    await expect.poll(texts).toContain(WORDS);
    await page.waitForTimeout(700);
    const did = { hash: await page.evaluate(() => location.hash), palette: await page.locator(PALETTE).allInnerTexts() };
    expect((await outside()).filter((k) => k !== 'Control')).toEqual([]);
    return did;
  };
  for (const way of WAYS) {
    await launch();
    await page.keyboard.press('Control+k');
    await expect(page.getByLabel(SEARCH)).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(page.locator(PALETTE)).toHaveCount(0);
    const later = await typed(way);
    await launch();
    const first = await typed(way);
    console.log(`K11 ${way}: ${JSON.stringify(first).slice(0, 200)}`);
    expect(first).toEqual(later);
    expect(first.hash, 'the command was carried out').toMatch(/settings/);
  }
});

// ---- the others

test('O4: the trash of a run', async () => {
  await launch();
  const opener = () => page.getByRole('button', { name: `Move run ${ENDED} to the trash` });
  await expect(opener()).toBeVisible();
  const row: Row = { overlay: '.hi-panel', opener, tab: /^Move to the trash/, confirm: { key: 'Enter', then: () => gone({ overlay: '.hi-panel', opener }) } };
  await check(row);
  // K3: pressed twice, and held down
  for (const presses of [[ENTER, ENTER], [{ key: 'Enter', repeats: 5 }]] as Press[][])
    for (const way of TEN) {
      await opener().focus();
      await send(way, presses);
      await page.waitForTimeout(300);
      await shut(row);
      await expect(opener(), 'the run is still there').toBeVisible();
    }
});

test('O4: the question of Close project, which opens on an answer of the engine, has the focus from the start', async () => {
  await launch();
  await page.getByRole('button', { name: `Edit ${RE100}`, exact: true }).click();
  await expect(page.getByRole('heading', { level: 2, name: RE100, exact: true })).toBeVisible({ timeout: 30_000 });
  await page.getByRole('textbox', { name: 'Find a setting' }).fill('physics.nu');
  const nu = page.locator('.st-key[data-path="physics.nu"]').getByRole('textbox');
  await nu.fill('0.02');
  await nu.press('Enter');
  await expect(page.getByRole('list', { name: 'Settings a save writes' })).toContainText('physics.nu');
  await page.evaluate(() => (location.hash = ''));
  const close = page.getByRole('button', { name: 'Close project' });
  for (let i = 0; i < Math.max(ROUNDS, 5); i++) {
    await close.focus();
    // the observer runs at the end of the task that draws the panel
    await page.evaluate(() => {
      const w = window as unknown as { __at?: boolean };
      delete w.__at;
      const o = new MutationObserver(() => {
        const p = document.querySelector('.hi-panel');
        if (!p) return;
        w.__at = p.contains(document.activeElement);
        o.disconnect();
      });
      o.observe(document.body, { childList: true, subtree: true });
    });
    await page.keyboard.press('Enter');
    await expect(page.getByRole('alertdialog')).toBeVisible();
    expect(await page.evaluate(() => (window as unknown as { __at?: boolean }).__at), `round ${i}`).toBe(true);
    await page.keyboard.press('Escape');
    await gone({ overlay: '.hi-panel', opener: () => close });
  }
});

test('O5: Stop of a run', async () => {
  await launch();
  runner.ensure();
  const id = runner.submit(path.join('cases', 'cavity-re100.toml'), LONG);
  await runsTab().click();
  await expect.poll(() => page.locator(`.rv-case[data-run="${id}"]`).getAttribute('data-state'), { timeout: 60_000 }).toBe('running');
  await page.getByRole('row').filter({ has: page.locator(`[data-run="${id}"]`) }).click();
  const opener = () => page.locator('.rc-run').getByRole('button', { name: 'Stop…' });
  const row: Row = { overlay: '.rc-confirm', opener, tab: /^Stop the run/, confirm: { key: 'Enter', then: () => gone({ overlay: '.rc-confirm', opener }) } };
  await check(row);
  for (const presses of [[ENTER, ENTER], [{ key: 'Enter', repeats: 5 }]] as Press[][])
    for (const way of TEN) {
      await opener().focus();
      await send(way, presses);
      await page.waitForTimeout(300);
      await shut(row);
      expect(runner.status(id).state).toBe('running');
    }
  // Ctrl+. twice and held: the list to choose from, and no more
  for (const presses of [[STOP.open!, STOP.open!], [{ ...STOP.open!, repeats: 5 }]])
    for (const way of TEN) {
      await runsTab().focus();
      await send(way, presses);
      await expect(page.locator(PALETTE)).toBeVisible();
      await expect.poll(() => inside(PALETTE)).toBe(true);
      await shut(STOP);
      expect(runner.status(id).state).toBe('running');
    }
});

test('O6, O9: a list of a field, and the form of Queue…', async () => {
  await launch();
  await runsTab().click();
  await expect(page.getByRole('grid', { name: /^Runs of / })).toBeVisible();
  const state = () => page.getByRole('button', { name: /Run state/ });
  await check({ overlay: '.ui-listbox', opener: state, confirm: { key: 'Enter', then: () => gone({ overlay: '.ui-listbox', opener: state }) } });
  await check({ overlay: '.rc-queue', opener: () => page.getByRole('button', { name: 'Queue…' }) });
});

test('O7: the menu of Play’s speed', async () => {
  await launch();
  await page.getByRole('tab', { name: 'Workspace' }).click();
  const speed = () => page.locator('.tp-speed');
  await expect(speed()).toBeVisible({ timeout: 30_000 });
  await check({ overlay: '.ui-listbox', opener: speed, confirm: { key: 'Enter', then: () => gone({ overlay: '.ui-listbox', opener: speed }) } });
});

test('O8, O11: Remove an entry, and Use with Claude Code', async () => {
  await launch();
  await check({ overlay: '.ph-claude', opener: () => page.getByRole('button', { name: 'Use with Claude Code' }), tab: /^Close Use with Claude Code/ });
  await page.getByRole('button', { name: `Edit ${RE100}`, exact: true }).click();
  await expect(page.getByRole('heading', { level: 2, name: RE100, exact: true })).toBeVisible({ timeout: 30_000 });
  await page.getByRole('listbox', { name: 'Sections of the case' }).getByRole('option', { name: /^boundaries\b/ }).click();
  await page.getByRole('button', { name: /^lid/ }).first().click();
  const remove = () => page.getByRole('button', { name: /^Remove entry / }).first();
  await expect(remove()).toBeVisible();
  const row: Row = { overlay: '.st-confirm', opener: remove, tab: /^Remove$/, confirm: { key: 'Enter', then: () => gone({ overlay: '.st-confirm', opener: remove }) } };
  await check(row);
  // K3: pressed twice, and held down
  const name = await remove().getAttribute('aria-label');
  for (const presses of [[ENTER, ENTER], [{ key: 'Enter', repeats: 5 }]] as Press[][])
    for (const way of TEN) {
      await remove().focus();
      await send(way, presses);
      await page.waitForTimeout(300);
      await shut(row);
      await expect(page.getByRole('button', { name: name!, exact: true }), 'the entry is still there').toBeVisible();
    }
});
