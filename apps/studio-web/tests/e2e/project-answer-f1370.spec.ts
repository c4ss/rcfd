// F-1370 (ADR 1460; G9 P2, G10): what the main process says on the project port reaches the page by webContents.send.
//
// After a key press Chromium holds the messages of a MessagePort until the next frame, so on a machine that draws in
// software the engine's answer to a run control waited up to 24 ms in the page's queue. A message of webContents.send is
// not held. How long either takes depends on the machine, so this test does not measure time (run-control.spec.ts holds
// the 20 ms): it checks the way. States and replies all come on the one channel, in the order they were said; and each
// carries the number of the page's port, so a page never gets what was said to the page before it.
//
// The window draws an answer after every listener has it and without waiting for a frame, which the same rule of Chromium
// would make React's own render task do (amendments 3 and 4).
//
// Only the Studio's own page gets them: no other window, no frame inside a window, and nothing is sent once the window's
// address is not ours. (ADR 1460 amendment 1)
//
// No engine is needed: the Studio is started without one, and Dismiss gives one state and one reply.
import { expect, test } from '@playwright/test';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { launchStudio, type Studio } from '../support/studio.js';

const CHANNEL = 'studio.project-answer';

interface Said {
  readonly line: number;
  readonly type: string;
}
type Main = typeof globalThis & { __f1370?: Said[] };

let studio: Studio;

test.beforeAll(async () => {
  studio = await launchStudio({}, ['--no-engine']);
});

test.afterAll(async () => {
  await studio?.app.close();
});

/** From now on, notes in the main process what is sent to the window on the channel. */
const record = () =>
  studio.app.evaluate(({ BrowserWindow }, channel) => {
    const contents = BrowserWindow.getAllWindows()[0]!.webContents;
    const said: Said[] = ((globalThis as Main).__f1370 = []);
    const own = Object.getPrototypeOf(contents).send as typeof contents.send;
    contents.send = (c: string, ...args: unknown[]) => {
      if (c === channel) said.push({ line: args[0] as number, type: (args[1] as { type: string }).type });
      own.call(contents, c, ...args);
    };
  }, CHANNEL);

const said = () => studio.app.evaluate(() => (globalThis as Main).__f1370!);

/** Dismiss, and what the page saw of it, in order. */
const dismiss = () =>
  studio.page.evaluate(async () => {
    const seen: string[] = [];
    const id = window.studioProject.onState(() => seen.push('state'));
    const reply = await window.studioProject.dismiss();
    seen.push(reply.ok ? 'reply' : `refused: ${reply.error.message}`);
    window.studioProject.offState(id);
    return seen;
  });

/** Says a state with this number to the page, then asks for a reply; whether the page's listeners got the state. */
async function heard(line: number): Promise<boolean> {
  await studio.page.evaluate(() => {
    const w = window as unknown as { __f1370: number; __f1370id: number };
    w.__f1370 = 0;
    w.__f1370id = window.studioProject.onState(() => w.__f1370++);
  });
  await studio.app.evaluate(
    ({ BrowserWindow }, [channel, n]) => {
      const state = { engine: { configured: false, reason: 'F-1370' }, recent: [], opening: null, failure: null, project: null };
      BrowserWindow.getAllWindows()[0]!.webContents.send(channel as string, n, { type: 'state', state });
    },
    [CHANNEL, line] as const,
  );
  return studio.page.evaluate(async () => {
    const w = window as unknown as { __f1370: number; __f1370id: number };
    // a reply said after it has come, so the state has too, or never will
    await window.studioProject.state();
    window.studioProject.offState(w.__f1370id);
    return w.__f1370 > 0;
  });
}

test('a state and a reply go to the page by the channel no frame holds up, in the order they were said', async () => {
  await record();
  expect(await dismiss()).toEqual(['state', 'reply']);
  const all = await said();
  expect(all.map((m) => m.type)).toEqual(['state', 'reply']);
  expect(new Set(all.map((m) => m.line)).size).toBe(1);
});

test('a page takes only what carries the number of its own port, also after a reload', async () => {
  await record();
  await dismiss();
  const before = (await said())[0]!.line;
  expect(await heard(before)).toBe(true);
  expect(await heard(before + 1)).toBe(false);

  await studio.page.reload();
  await studio.page.waitForFunction(() => document.querySelector('h1')?.textContent === 'No project open');
  await record();
  expect(await dismiss()).toEqual(['state', 'reply']);
  const after = (await said())[0]!.line;
  expect(after).toBeGreaterThan(before);
  expect(await heard(before)).toBe(false);
  expect(await heard(after)).toBe(true);
});

test('200 requests at once right after a key press: the page gets every state and reply in the order they were said', async () => {
  await record();
  const asked = studio.page.evaluate(async () => {
    const seen: string[] = [];
    const id = window.studioProject.onState(() => seen.push('state'));
    const all: Promise<unknown>[] = [];
    await new Promise<void>((go) => {
      document.addEventListener('keydown', () => go(), { once: true });
      (window as unknown as { __ready1370: boolean }).__ready1370 = true;
    }).then(() => {
      // a request that gives a state and a reply, and one that gives a reply only, in turns
      for (let i = 0; i < 200; i++) all.push((i % 2 ? window.studioProject.state() : window.studioProject.dismiss()).then(() => seen.push('reply')));
    });
    await Promise.all(all);
    window.studioProject.offState(id);
    return seen;
  });
  await studio.page.waitForFunction(() => (window as unknown as { __ready1370?: boolean }).__ready1370 === true);
  await studio.page.keyboard.press('Shift');
  const got = await asked;
  expect(got).toHaveLength(300);
  expect(got).toEqual((await said()).map((m) => m.type));
});

test('every listener has a state before the window draws it, and it is drawn without waiting for a frame', async () => {
  await record();
  await dismiss();
  const line = (await said())[0]!.line;
  // this listener comes after the window's own; what the page shows when it is called, and when the microtasks that were
  // waiting then have run (the window's is before the one asked for here)
  await studio.page.evaluate(() => {
    const w = window as unknown as { __drawn1370: { atListener: boolean; after: boolean } | null };
    w.__drawn1370 = null;
    const shown = () => document.body.textContent!.includes('F-1370 not there');
    const id = window.studioProject.onState(() => {
      window.studioProject.offState(id);
      const atListener = shown();
      queueMicrotask(() => (w.__drawn1370 = { atListener, after: shown() }));
    });
  });
  await studio.app.evaluate(
    ({ BrowserWindow }, [channel, n]) => {
      const state = { engine: { configured: true, path: '/bin/rcfd-mcp' }, recent: [], opening: null, failure: { kind: 'not_found', folder: '/f1370', message: 'F-1370 not there', detail: null }, project: null };
      BrowserWindow.getAllWindows()[0]!.webContents.send(channel as string, n, { type: 'state', state });
    },
    [CHANNEL, line] as const,
  );
  await expect.poll(() => studio.page.evaluate(() => (window as unknown as { __drawn1370: unknown }).__drawn1370)).toEqual({ atListener: false, after: true });
});

test('no other window and no inner frame gets them, and nothing is sent to a page that is not ours', async () => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'rcfd-f1370-'));
  const preload = path.join(dir, 'probe.cjs');
  writeFileSync(preload, `const { ipcRenderer } = require('electron');\nipcRenderer.on('${CHANNEL}', () => ipcRenderer.send('f1370.got', process.isMainFrame));\nipcRenderer.send('f1370.here', process.isMainFrame);\n`);
  try {
    // a second window whose own preload script listens on the channel, in its page and in the frame inside it
    await studio.app.evaluate(async ({ BrowserWindow, ipcMain }, file) => {
      const g = globalThis as typeof globalThis & { __probe1370?: { id: number; here: boolean[]; got: boolean[] } };
      const probe = (g.__probe1370 = { id: 0, here: [] as boolean[], got: [] as boolean[] });
      ipcMain.on('f1370.here', (_e, main: boolean) => probe.here.push(main));
      ipcMain.on('f1370.got', (_e, main: boolean) => probe.got.push(main));
      const w = new BrowserWindow({ show: false, webPreferences: { preload: file, sandbox: true, contextIsolation: true, nodeIntegrationInSubFrames: true } });
      probe.id = w.id;
      await w.loadURL('data:text/html,<iframe srcdoc="inner"></iframe>');
    }, preload);
    const probe = () => studio.app.evaluate(() => (globalThis as typeof globalThis & { __probe1370?: { here: boolean[]; got: boolean[] } }).__probe1370!);
    // both listen: the page and the frame in it (a script may run once more for the empty page before)
    await expect.poll(async () => new Set((await probe()).here).size).toBe(2);

    expect(await dismiss()).toEqual(['state', 'reply']);
    // the control, said after them: it arrives, once, in the main frame; so the ones before it would have
    await studio.app.evaluate(({ BrowserWindow }, channel) => {
      const g = globalThis as typeof globalThis & { __probe1370?: { id: number } };
      BrowserWindow.fromId(g.__probe1370!.id)!.webContents.send(channel, 0, {});
    }, CHANNEL);
    await expect.poll(async () => (await probe()).got.length).toBeGreaterThan(0);
    await studio.page.waitForTimeout(200);
    expect((await probe()).got).toEqual([true]);
  } finally {
    await studio.app.evaluate(({ BrowserWindow }) => {
      const g = globalThis as typeof globalThis & { __probe1370?: { id: number } };
      BrowserWindow.fromId(g.__probe1370?.id ?? 0)?.destroy();
    });
    rmSync(dir, { recursive: true, force: true });
  }

  // last: the window says it holds another page, and the line is closed instead of answering it
  await record();
  await studio.app.evaluate(({ BrowserWindow }) => {
    BrowserWindow.getAllWindows()[0]!.webContents.getURL = () => 'https://example.org/';
  });
  await studio.page.evaluate(() => void window.studioProject.dismiss());
  await studio.page.waitForTimeout(500);
  expect(await said()).toEqual([]);
});
