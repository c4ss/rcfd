// ADR 1625, addenda 2 and 3 (F-1546), without Electron.
//
// - S1: which start shows the windows of a project only.
// - S8: which start shows the small window alone.
// - S7: in a project the small window comes once, only with nothing open, and goes when a window opens; its close by hand
//   ends the program at once.
import { expect, test } from '@playwright/test';
import { projectArgument } from '../../src/main/project/argv.js';
import type { ProjectState } from '../../src/shared/project.js';
import { ScreensLife, showsScreens, showsSmall, type Listed } from '../../src/main/screens.js';
import { until } from '../support/fake-service.js';

test('S1: a folder shows the windows, --pages the home, and no folder the home', () => {
  for (const [args, screens] of [
    [['/p/wing'], true],
    [['--pages', '/p/wing'], false],
    [['/p/wing', '--pages'], false],
    [['--screens', '/p/wing'], true],
    [['--screens', '--pages', '/p/wing'], true],
    [['--engine-dir', '/e', '/p/wing'], true],
    // the value of a switch is no folder
    [['--engine-dir', '/e'], false],
    [['--pages'], false],
    [[], false],
    // it is told that it lacks the folder
    [['--screens'], true],
  ] as const)
    for (const [program, defaultApp] of [
      [['rcfd-studio', '--inspect=0'], false],
      [['electron', '.', '--inspect=0'], true],
    ] as const) {
      const argv = [...program, ...args];
      expect(showsScreens(argv, projectArgument(argv, defaultApp, '/')), argv.join(' ')).toBe(screens);
    }
});

test('S8: a start that asks for nothing shows the small window', () => {
  for (const [args, small] of [
    [[], true],
    [['--engine-dir', '/e'], true],
    [['--pages'], false],
    [['--screens'], false],
    [['/p/wing'], false],
    [['--pages', '/p/wing'], false],
  ] as const) {
    const argv = ['rcfd-studio', '--inspect=0', ...args];
    expect(showsSmall(argv, projectArgument(argv, false, '/')), argv.join(' ')).toBe(small);
  }
});

const GRACE = 60;
const state = (open: readonly boolean[] | null): ProjectState =>
  ({
    failure: null,
    project: { liveness: { live: true, since: '' }, ...(open ? { sceneWindows: { windows: open.map((o, i) => ({ name: `w${i}`, open: o })), raised: null, error: null } } : {}) },
  }) as unknown as ProjectState;
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** The rule with what it did, in order; `by`: who started it. */
function life(listed: Listed | null, by: 'person' | 'tool' = 'person') {
  const did: string[] = [];
  const l = new ScreensLife(
    {
      open: async () => void did.push('open'),
      close: async () => void did.push('close'),
      reconnect: async () => void did.push('reconnect'),
      list: async () => (did.push('list'), listed),
      ...(by === 'person' ? { small: { show: () => void did.push('show'), hide: () => void did.push('hide') } } : {}),
      end: (why) => void did.push(why === null ? 'end' : `end: ${why}`),
    },
    GRACE,
  );
  return { l, did };
}
const ended = (did: readonly string[]) => until(() => (did.at(-1)?.startsWith('end') ? true : null), 5000, 'the end');

test('S7: with nothing open the small window comes once and stays, and goes when a window opens', async () => {
  for (const listed of [{ open: 0, studios: 1 }, null]) {
    const { l, did } = life(listed);
    l.update(state(null));
    l.update(state([false]));
    await wait(3 * GRACE);
    l.update(state([false]));
    expect(did).toEqual(['list', 'show']);
    l.update(state([true]));
    l.update(state([true]));
    expect(did).toEqual(['list', 'show', 'hide']);
    // the native window's own word of its end is no close by the person
    l.smallClosed();
    await wait(3 * GRACE);
    expect(did).toHaveLength(3);
    // after a window was shown it does not come back
    l.update(state([false]));
    await ended(did);
    expect(did.slice(3)).toEqual(['close', 'list', 'end']);
  }
});

test('S7: a window that is open, or was, leaves no place for it', async () => {
  const seen = life({ open: 0, studios: 1 });
  seen.l.update(state([true]));
  seen.l.update(state([false]));
  await ended(seen.did);
  expect(seen.did).toEqual(['close', 'list', 'end']);
  // the engine knows of one before the view does
  const known = life({ open: 1, studios: 1 });
  known.l.update(state(null));
  await wait(GRACE / 3);
  known.l.update(state([true]));
  await wait(3 * GRACE);
  expect(known.did).toEqual(['list']);
});

test('S7: its close by hand ends the program at once, and a start by a tool never shows it', async () => {
  const { l, did } = life({ open: 0, studios: 0 });
  l.update(state(null));
  await until(() => (did.includes('show') ? true : null), 5000, 'the small window');
  l.smallClosed();
  await ended(did);
  expect(did).toEqual(['list', 'show', 'close', 'list', 'end']);
  const tool = life({ open: 0, studios: 0 }, 'tool');
  tool.l.update(state(null));
  await ended(tool.did);
  expect(tool.did).toEqual(['close', 'list', 'end']);
});
