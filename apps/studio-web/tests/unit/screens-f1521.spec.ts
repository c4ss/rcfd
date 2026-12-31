// F-1521 (ADR 1625 D1, D3, D6): when a Studio of screens only ends, without Electron.
//
// - K6: no open screen for the time of grace ends it, one that comes in that time does not; before the end it stops
//   counting as a Studio and looks once more, and a window of the last moment brings the project back; another Studio that
//   has the project is left to it; a stopped project server is started again once; a failed start says why.
// - The switch and its folder on the command line.
import { expect, test } from '@playwright/test';
import type { ProjectState } from '../../src/shared/project.js';
import { projectArgument } from '../../src/main/project/argv.js';
import { GRACE_MS, RETRY_MS, ScreensLife, screensOnly, type Listed } from '../../src/main/screens.js';
import { until } from '../support/fake-service.js';

const GRACE = 60;

const state = (open: readonly boolean[], more: Record<string, unknown> = {}): ProjectState =>
  ({
    failure: null,
    project: { liveness: { live: true, since: '' }, sceneWindows: { windows: open.map((o, i) => ({ name: `w${i}`, open: o })), raised: null, error: null }, ...more },
  }) as unknown as ProjectState;
const stopped = state([true], { liveness: { live: false, since: '', reason: '', serverStopped: true } });
const failure = (message: string, detail: string | null): ProjectState => ({ project: null, failure: { kind: 'engine', folder: '/p', message, detail } }) as unknown as ProjectState;

/** The rule with what it did, in order. */
function life(listed: Listed | null = { open: 0, studios: 0 }) {
  const did: string[] = [];
  const at = { now: 0 };
  const l = new ScreensLife(
    {
      open: async () => void did.push('open'),
      close: async () => void did.push('close'),
      reconnect: async () => void did.push('reconnect'),
      list: async () => (did.push('list'), listed),
      end: (why) => void did.push(why === null ? 'end' : `end: ${why}`),
      now: () => at.now,
    },
    GRACE,
  );
  return { l, did, at };
}
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const ended = (did: readonly string[]) => until(() => (did.at(-1)?.startsWith('end') ? true : null), 5000, 'the end');

test('K6: it ends when no screen is open, and looks once more before', async () => {
  expect([GRACE_MS, RETRY_MS]).toEqual([10_000, 10_000]);
  // none at the start: closed ones, and one whose file cannot be read, are none
  for (const none of [state([]), state([false, false]), state([], { sceneWindows: undefined }), state([], { sceneWindows: { windows: [{ name: 'a', open: true, error: 'no JSON' }], raised: null, error: null } })]) {
    const { l, did } = life();
    l.update(none);
    l.update(none);
    expect(did).toEqual([]);
    await ended(did);
    expect(did).toEqual(['close', 'list', 'end']);
    l.update(state([true]));
    l.update(failure('late', null));
    expect(did).toHaveLength(3);
  }
});

test('K6: an open screen keeps it, also one that comes while it waits', async () => {
  const { l, did } = life();
  l.update(state([true, false]));
  await wait(3 * GRACE);
  l.update(state([false, false]));
  l.update(state([false, true]));
  await wait(3 * GRACE);
  // a read that failed says nothing of them
  l.update(state([], { sceneWindows: { windows: [], raised: null, error: 'busy' } }));
  await wait(3 * GRACE);
  expect(did).toEqual([]);
  l.update(state([false, false]));
  await ended(did);
  expect(did).toEqual(['close', 'list', 'end']);
});

test('K6: a window of the last moment brings the project back; one that another Studio shows does not', async () => {
  const { l, did } = life({ open: 1, studios: 0 });
  l.update(state([]));
  await until(() => (did.includes('open') ? true : null), 5000, 'the project again');
  expect(did).toEqual(['close', 'list', 'open']);
  l.update(state([true]));
  await wait(3 * GRACE);
  expect(did).toHaveLength(3);
  for (const l2 of [{ open: 1, studios: 1 }, null]) {
    const other = life(l2);
    other.l.update(state([]));
    await ended(other.did);
    expect(other.did).toEqual(['close', 'list', 'end']);
  }
});

test('K6: the project server is started again once in ten seconds', () => {
  const { l, did, at } = life();
  l.update(state([true]));
  l.update(stopped);
  l.update(stopped);
  expect(did).toEqual(['reconnect']);
  l.update(state([true]));
  at.now = RETRY_MS;
  l.update(stopped);
  expect(did).toEqual(['reconnect', 'reconnect']);
  l.update(state([true]));
  at.now += RETRY_MS - 1;
  l.update(stopped);
  expect(did.at(-1)).toMatch(/^end: The engine's project server stopped twice/);
});

test('K6: a failed open ends it with the reason, and with none when another Studio has the windows', () => {
  const a = life();
  a.l.update(failure('/p is not an rcfd project', 'the engine says so'));
  expect(a.did).toEqual(['end: /p is not an rcfd project\nthe engine says so']);
  const b = life();
  b.l.update(failure('ended at start', 'error: --canvas: the canvas registry could not be written: a Studio shows the windows of this project already'));
  expect(b.did).toEqual(['end']);
});

test('the switch stands beside the folder, which is found with and without it', () => {
  for (const [argv, defaultApp] of [
    [['rcfd-studio', '--inspect=0', '--screens', '/p/wing'], false],
    [['electron', '.', '/p/wing', '--screens'], true],
  ] as const) {
    expect(screensOnly(argv)).toBe(true);
    expect(projectArgument(argv, defaultApp, '/')).toBe(projectArgument(['rcfd-studio', '/p/wing'], false, '/'));
  }
  expect(screensOnly(['rcfd-studio', '/p/wing'])).toBe(false);
  expect(projectArgument(['rcfd-studio', '--screens'], false, '/')).toBeNull();
});
