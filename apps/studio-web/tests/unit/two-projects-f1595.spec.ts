// F-1595 (ADR 1680 D7, A3): two Studios of one user, without Electron.
//
// - P8 (the rule): the steps at a place: the lowest free one, kept while a window stands there, given back after it, and
//   that of a program that has ended; the rectangle of a step lies in the work area and leaves the close button on the
//   screen; the title names the project only with another Studio open.
// - P10: two Studios write the list of recent projects at the same time, 20 times: it can be read each time.
import { expect, test } from '@playwright/test';
import { mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { MAX_BYTES, running, WindowPlaces, windowTitle } from '../../src/main/places.js';
import { formatRecent, parseRecent, RecentStore, withOpened } from '../../src/main/project/recent.js';
import { placeRect, STEP_PX } from '../../src/main/windows.js';
import { until } from '../support/fake-service.js';
import { scratch } from '../support/project.js';

let dir = '';
test.beforeEach(async () => {
  dir = await scratch('two-f1595');
});
test.afterEach(async () => {
  await rm(dir, { recursive: true, force: true });
});

/** The steps in `at` that a program of `alive` has asked for and not given back. */
const taken = (at: string, alive: ReadonlySet<number>) =>
  readdirSync(at)
    .filter((f) => {
      const lines = readFileSync(path.join(at, f), 'utf8').split('\n');
      return [...alive].some((pid) => lines.lastIndexOf(String(pid)) > lines.lastIndexOf(`-${pid}`));
    })
    .sort();

test('P8: each Studio takes the lowest free step at a place and gives it back', () => {
  const at = path.join(dir, 'window-places');
  const alive = new Set([11, 12, 13]);
  const studio = (pid: number) => new WindowPlaces(at, pid, (p) => alive.has(p));
  const [a, b, c] = [studio(11), studio(12), studio(13)];
  expect(a.take('top-right', 'wing')).toBe(0);
  expect(b.take('top-right', 'keel')).toBe(1);
  // its own second window lies over the first, as without another Studio
  expect(a.take('top-right', 'speed')).toBe(0);
  expect(c.take('top-right', 'mast')).toBe(2);
  expect(c.take('left', 'mast')).toBe(0);
  expect(taken(at, alive)).toEqual(['left.0', 'top-right.0', 'top-right.1']);
  // a step is kept as long as one window is there
  a.leave('wing');
  expect(c.take('top-right', 'mast')).toBe(2);
  a.leave('speed');
  expect(taken(at, alive)).toEqual(['top-right.1', 'top-right.2']);
  expect(a.take('top-right', 'wing')).toBe(0);
  // 12 ends without a word: its step is free
  alive.delete(12);
  c.leave('mast');
  expect(c.take('top-right', 'mast')).toBe(1);
  a.end();
  c.end();
  expect(taken(at, alive)).toEqual([]);
});

test('P8: of two that ask at once the first has the step, and a file does not grow for ever', () => {
  const at = path.join(dir, 'window-places');
  mkdirSync(at);
  const file = path.join(at, 'left.0');
  // 11 has asked before 12, and 13 no longer runs
  writeFileSync(file, '13\n11\n12\n');
  const [a, b] = [11, 12].map((pid) => new WindowPlaces(at, pid, (p) => p !== 13)) as [WindowPlaces, WindowPlaces];
  expect([b.take('left', 'keel'), a.take('left', 'wing')]).toEqual([1, 0]);
  a.end();
  b.end();
  writeFileSync(file, '13\n'.repeat(MAX_BYTES / 3 + 1));
  expect(a.take('left', 'wing')).toBe(0);
  expect(statSync(file).size).toBeLessThan(10);
});

test('P8: another Studio is known while it runs, and the first hears of it', async () => {
  const at = path.join(dir, 'window-places');
  const alive = new Set([11, 12]);
  const [a, b] = [11, 12].map((pid) => new WindowPlaces(at, pid, (p) => alive.has(p))) as [WindowPlaces, WindowPlaces];
  let heard = 0;
  a.begin(() => heard++);
  expect(a.others()).toBe(false);
  // a window with the name of the program does not take the program's place
  a.take('left', 'studio');
  a.leave('studio');
  expect(taken(at, alive)).toEqual(['studio.0']);
  b.begin(() => undefined);
  expect([a.others(), b.others()]).toEqual([true, true]);
  await until(() => (heard > 0 ? true : null), 10_000, 'the first to hear of the second');
  alive.delete(12);
  expect(a.others()).toBe(false);
  alive.add(12);
  b.end();
  expect(a.others()).toBe(false);
  a.end();
  expect(running(process.pid)).toBe(true);
});

test('P8: a folder that cannot be written costs the steps and no window', () => {
  const file = path.join(dir, 'a-file');
  writeFileSync(file, '');
  const p = new WindowPlaces(path.join(file, 'window-places'));
  p.begin(() => undefined);
  expect([p.take('left', 'a'), p.others()]).toEqual([0, false]);
  p.end();
});

test('P8: a step goes to the inside of the work area', () => {
  for (const area of [
    { x: 0, y: 0, width: 1920, height: 1040 },
    { x: -1200, y: 25, width: 1200, height: 1895 },
  ]) {
    for (const place of ['left', 'right', 'top-left', 'top-right', 'bottom-left', 'bottom-right']) {
      const [zero, one, many] = [0, 1, 100].map((n) => placeRect(place, area, n)) as [ReturnType<typeof placeRect>, ReturnType<typeof placeRect>, ReturnType<typeof placeRect>];
      expect(zero, place).toEqual(placeRect(place, area));
      expect(Math.abs(one.x - zero.x), place).toBe(STEP_PX);
      for (const r of [one, many]) {
        expect([r.width, r.height], place).toEqual([zero.width, zero.height]);
        expect(r.x >= area.x && r.y >= area.y && r.x + r.width <= area.x + area.width && r.y + r.height <= area.y + area.height, place).toBe(true);
      }
    }
  }
});

test('P8: the title names the project only beside another Studio', () => {
  expect(windowTitle('wing', 'Boat', false)).toBe('wing');
  expect(windowTitle('wing', 'Boat', true)).toBe('wing · Boat');
  expect(windowTitle('wing', null, true)).toBe('wing');
});

test('P10: two Studios open a project at the same time, 20 times: the list can be read each time', async () => {
  const file = path.join(dir, 'recent.json');
  mkdirSync(dir, { recursive: true });
  writeFileSync(file, formatRecent([]));
  const folders = [path.join(dir, 'boat'), path.join(dir, 'fan')] as const;
  const stores = [new RecentStore(file, 11), new RecentStore(file, 12)] as const;
  let read = 0;
  for (let i = 0; i < 20; i++) {
    // as ProjectHome does it: read, change, write; a write that fails does not stop the Studio
    await Promise.all(stores.map(async (s, k) => s.save(withOpened(await s.load(), folders[k]!, `2026-12-27T00:00:${String(i).padStart(2, '0')}.000Z`)).catch(() => undefined)));
    const list = parseRecent(readFileSync(file, 'utf8'));
    expect(list.length, `round ${i}`).toBeGreaterThan(0);
    expect(list.every((r) => (folders as readonly string[]).includes(r.path)), `round ${i}`).toBe(true);
    read++;
  }
  expect(read).toBe(20);
});
