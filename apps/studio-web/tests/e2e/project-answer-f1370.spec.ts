// F-1370 (ADR 1460; G9 P2, G10): what the main process says on the project port reaches the page by webContents.send.
//
// After a key press Chromium holds the messages of a MessagePort until the next frame, so on a machine that draws in
// software the engine's answer to a run control waited up to 24 ms in the page's queue. A message of webContents.send is
// not held. How long either takes depends on the machine, so this test does not measure time (run-control.spec.ts holds
// the 20 ms): it checks the way. States and replies all come on the one channel, in the order they were said; and each
// carries the number of the page's port, so a page never gets what was said to the page before it.
//
// No engine is needed: the Studio is started without one, and Dismiss gives one state and one reply.
import { expect, test } from '@playwright/test';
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
