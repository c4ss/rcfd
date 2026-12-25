// F-1385 (ADR 1485): the main process's side of closing a window, with parts of the test's own: when it asks, what it
// says, and that in every order of the page's answer and the person's choice exactly one question is left or the choice
// counts (Q3). No order closes the window without one of the two.
import { expect, test } from '@playwright/test';
import { CloseRequest, questionOf, type Choice, type CloseParts, type Question } from '../../src/main/closeQuestion.js';

const TIMES = { ackMs: 30, readMs: 40 };
const CASE = { session: 's1', path: 'cases/a.toml' };
const wait = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
/** All that is due without a timer. */
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};

interface Shown {
  readonly q: Question;
  readonly signal: AbortSignal;
  readonly choose: (c: Choice) => void;
}

function make(over: Partial<CloseParts> = {}, onShow: (n: number) => void = () => undefined) {
  const shown: Shown[] = [];
  const saved: string[] = [];
  let reloads = 0;
  let out: boolean | null = null;
  const parts: CloseParts = {
    cases: () => [CASE],
    changes: async () => ({ count: 1, paths: ['physics.nu'] }),
    save: async (s) => (saved.push(s), null),
    // as Electron's: a question taken away counts as its first choice
    show: (q, signal) =>
      new Promise((choose) => {
        shown.push({ q, signal, choose });
        signal.addEventListener('abort', () => choose('stay'));
        onShow(shown.length);
      }),
    ping: () => new Promise(() => undefined),
    reload: () => void reloads++,
    ...over,
  };
  const request = new CloseRequest(parts, TIMES);
  void request.answer.then((a) => (out = a));
  return { request, shown, saved, answer: () => out, reloads: () => reloads, open: () => shown.filter((s) => !s.signal.aborted) };
}

test('a page that asks by itself is left to it; its answer is the answer', async () => {
  for (const close of [true, false]) {
    const c = make();
    c.request.pageAsks();
    await wait(60);
    expect(c.shown).toHaveLength(0);
    expect(c.answer()).toBe(null);
    c.request.pageAnswers(close);
    expect(await c.request.answer).toBe(close);
  }
});

test('a silent page: asked once, with the changes; Wait keeps the request, a further close asks again', async () => {
  const c = make();
  c.request.again(); // before the page has had its time: nothing
  expect(c.shown).toHaveLength(0);
  await wait(50);
  expect(c.shown).toHaveLength(1);
  const { q } = c.shown[0]!;
  expect(q.detail).toContain('cases/a.toml: 1 change (physics.nu)');
  expect(q.detail).toContain('A value typed and not entered');
  expect(q.buttons.map((b) => b.label)).toEqual(['Wait', 'Save and close', 'Close and lose them']);
  c.request.again(); // one question at a time
  await settle();
  expect(c.shown).toHaveLength(1);
  c.shown[0]!.choose('stay');
  await settle();
  expect(c.answer()).toBe(null);
  c.request.again();
  await settle();
  expect(c.shown).toHaveLength(2);
  c.shown[1]!.choose('lose');
  expect(await c.request.answer).toBe(true);
  expect(c.saved).toEqual([]);
});

test('no case open: a silent and a crashed page let the window close with no question', async () => {
  const silent = make({ cases: () => [] });
  expect(await silent.request.answer).toBe(true);
  const crashed = make({ cases: () => [] });
  crashed.request.pageCrashed();
  expect(await crashed.request.answer).toBe(true);
  expect([...silent.shown, ...crashed.shown]).toHaveLength(0);
});

test('Save and close saves every changed case, then closes; a save that fails closes nothing and is asked again with the reason', async () => {
  const two = [CASE, { session: 's2', path: 'cases/b.toml' }, { session: 's3', path: 'cases/c.toml' }];
  const changes = async (s: string) => ({ count: s === 's2' ? 0 : 1, paths: s === 's2' ? [] : ['physics.nu'] });
  const good = make({ cases: () => two, changes });
  await wait(50);
  good.shown[0]!.choose('save');
  expect(await good.request.answer).toBe(true);
  expect(good.saved).toEqual(['s1', 's3']);

  for (const save of [async () => 'Not saved: cases/a.toml changed outside the Studio.', () => Promise.reject(new Error('changed outside the Studio'))]) {
    const bad = make({ save });
    await wait(50);
    bad.shown[0]!.choose('save');
    await wait(5);
    expect(bad.answer()).toBe(null);
    expect(bad.shown).toHaveLength(2);
    expect(bad.shown[1]!.q.detail).toMatch(/^Nothing was closed\. .*changed outside the Studio/);
    bad.shown[1]!.choose('stay');
  }
});

test('an engine that does not answer or refuses: asked all the same, said so, and no save is offered', async () => {
  for (const changes of [() => new Promise<never>(() => undefined), () => Promise.reject(new Error('refused'))]) {
    const c = make({ changes });
    await wait(TIMES.ackMs + TIMES.readMs + 30);
    expect(c.shown).toHaveLength(1);
    expect(c.shown[0]!.q.detail).toMatch(/cases\/a\.toml: changes could not be read \((the engine does not answer|refused)\)/);
    expect(c.shown[0]!.q.buttons.map((b) => b.label)).toEqual(['Wait', 'Close and lose them']);
    expect(c.answer()).toBe(null);
  }
});

test('Q3: the page answers just as the question opens: one question is left, or the choice counts', async () => {
  // 1. before the changes are read
  const a = make({ changes: () => wait(20).then(() => ({ count: 1, paths: ['physics.nu'] })) });
  await wait(40);
  expect(a.shown, 'forced: still reading').toHaveLength(0);
  a.request.pageAsks();
  await wait(40);
  expect(a.shown).toHaveLength(0);
  expect(a.answer()).toBe(null);

  // 2. read, and the page answers before the question is shown: in the turn in which the reading ends
  let read!: () => void;
  const b = make({ changes: () => new Promise((r) => (read = () => r({ count: 1, paths: ['physics.nu'] }))) });
  await wait(40);
  read();
  b.request.pageAsks();
  await wait(20);
  expect(b.open()).toHaveLength(0);
  expect(b.answer()).toBe(null);

  // 3. during the call that shows it
  const c = make({}, () => c.request.pageAsks());
  await wait(50);
  expect(c.shown).toHaveLength(1);
  expect(c.open()).toHaveLength(0);
  expect(c.answer()).toBe(null);

  // 4. in the same turn as the person's choice, in both orders
  for (const choice of ['lose', 'save', 'stay'] as const) {
    for (const pageFirst of [true, false]) {
      const d = make({
        // the box gives the person's choice although it is taken away
        show: (q, signal) => new Promise((choose) => void d.shown.push({ q, signal, choose })),
      });
      await wait(50);
      if (pageFirst) d.request.pageAsks();
      d.shown[0]!.choose(choice);
      if (!pageFirst) d.request.pageAsks();
      await wait(10);
      expect(d.answer(), `${choice}, page ${pageFirst ? 'first' : 'second'}`).toBe(choice === 'stay' ? null : true);
      expect(d.saved).toEqual(choice === 'save' ? ['s1'] : []);
      expect(d.open()).toHaveLength(0);
    }
  }
  // in 1 to 3 the page's question is the one that is left, and its answer counts
  for (const x of [a, b, c]) {
    x.request.pageAnswers(false);
    expect(await x.request.answer).toBe(false);
  }
});

test('a page that asked and then stopped: a further close asks after the page has not answered a call; one that answers keeps its own question', async () => {
  const stopped = make();
  stopped.request.pageAsks();
  stopped.request.again();
  await settle();
  expect(stopped.shown).toHaveLength(0);
  await wait(50);
  expect(stopped.shown).toHaveLength(1);

  let pings = 0;
  const alive = make({ ping: async () => void pings++ });
  alive.request.pageAsks();
  alive.request.again();
  await wait(50);
  expect(pings).toBe(1);
  expect(alive.shown).toHaveLength(0);

  // it answers the call only when the question is there: the question goes
  let answer!: () => void;
  const late = make({ ping: () => new Promise<void>((r) => (answer = r)) });
  late.request.pageAsks();
  late.request.again();
  await wait(50);
  expect(late.open()).toHaveLength(1);
  answer();
  await settle();
  expect(late.open()).toHaveLength(0);
  expect(late.answer()).toBe(null);
});

test('a crashed page: asked at once; Load the window again keeps everything', async () => {
  for (const before of ['silent', 'asking', 'pinged'] as const) {
    const c = make();
    if (before !== 'silent') c.request.pageAsks();
    if (before === 'pinged') c.request.again();
    c.request.pageCrashed();
    await settle();
    expect(c.open(), before).toHaveLength(1);
    expect(c.shown[0]!.q.buttons[0]!.label).toBe('Load the window again');
    await wait(50);
    expect(c.shown, 'asked once').toHaveLength(1);
    c.shown[0]!.choose('stay');
    expect(await c.request.answer).toBe(false);
    expect(c.reloads()).toBe(1);
  }
});

test('a crash while the question of a silent page is open puts its own in place', async () => {
  const c = make();
  await wait(50);
  c.request.pageCrashed();
  await settle();
  expect(c.shown).toHaveLength(2);
  expect(c.open()).toHaveLength(1);
  expect(c.open()[0]!.q.message).toContain('has failed');
});

test('a page that cannot tell: the main process asks; Keep editing keeps the window', async () => {
  const c = make();
  c.request.pageAsks();
  c.request.pageAnswers(null);
  await settle();
  expect(c.shown).toHaveLength(1);
  expect(c.shown[0]!.q.buttons.map((b) => b.label)).toEqual(['Keep editing', 'Save and close', 'Close and lose them']);
  expect(c.shown[0]!.q.detail).not.toContain('typed');
  c.shown[0]!.choose('stay');
  expect(await c.request.answer).toBe(false);
});

test('a page or a crash that comes while the main process saves: a failed save is always followed by a question', async () => {
  for (const event of ['asks', 'unknown', 'crash'] as const) {
    let fail!: () => void;
    const c = make({ save: () => new Promise((r) => (fail = () => r('Not saved: no'))) });
    await wait(50);
    c.shown[0]!.choose('save');
    await settle();
    if (event === 'asks') c.request.pageAsks();
    if (event === 'unknown') c.request.pageAnswers(null);
    if (event === 'crash') c.request.pageCrashed();
    await settle();
    expect(c.shown).toHaveLength(1);
    fail();
    await settle();
    // the page that is back has its own question on the screen
    expect(c.shown, event).toHaveLength(event === 'asks' ? 1 : 2);
    expect(c.answer()).toBe(null);
  }
});

test('the window is gone, or its page was loaded again: the question goes', async () => {
  for (const close of [true, false]) {
    const c = make();
    await wait(50);
    c.request.end(close);
    expect(await c.request.answer).toBe(close);
    expect(c.open()).toHaveLength(0);
  }
});

test('the words: nothing unsaved that the engine knows of, more than four settings', () => {
  const none = questionOf('silent', [{ ...CASE, count: 0, paths: [] }], null);
  expect(none.detail).toContain('The engine holds no change not saved of cases/a.toml.');
  expect(none.buttons.map((b) => b.label)).toEqual(['Wait', 'Close']);
  const many = questionOf('silent', [{ ...CASE, count: 5, paths: ['a', 'b', 'c', 'd', 'e'] }], null);
  expect(many.detail).toContain('5 changes (a, b, c, d, …)');
});
