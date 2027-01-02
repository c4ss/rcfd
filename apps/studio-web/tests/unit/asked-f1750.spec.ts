// F-1750 (ADR 1806), check S1: a switch shows what was asked of it at once, asks the engine one thing after the other, and
// shows the engine's word again when that is refused or never told.
import { expect, test } from '@playwright/test';
import type { WindowOutcome } from '../../src/shared/windows.js';
import { Asked, TOLD_MS } from '../../src/renderer/scene/asked.js';

const wait = (ms: number) => new Promise((d) => setTimeout(d, ms));

function make(told: boolean) {
  const sent: boolean[] = [];
  const answers: ((r: WindowOutcome) => void)[] = [];
  const s = new Asked(
    told,
    (on) => {
      sent.push(on);
      return new Promise((d) => answers.push(d));
    },
    () => undefined,
  );
  const answer = async (i: number, r: WindowOutcome = { ok: true }) => {
    answers[i]!(r);
    await wait(0);
  };
  return { s, sent, answer };
}

test('S1: two presses during one request are on and off, sent one after the other', async () => {
  const { s, sent, answer } = make(false);
  s.press();
  expect([s.on, sent]).toEqual([true, [true]]);
  s.press();
  expect([s.on, sent]).toEqual([false, [true]]);
  // the engine tells of the first while the second is still to be sent
  s.hear(true);
  expect(s.on).toBe(false);
  await answer(0);
  expect([s.on, sent]).toEqual([false, [true, false]]);
  s.hear(false);
  await answer(1);
  expect(s.on).toBe(false);
  // nothing is held any more: the engine's word counts
  s.hear(true);
  expect([s.on, sent.length]).toEqual([true, 2]);
});

test('S1: three presses during one request need no second one', async () => {
  const { s, sent, answer } = make(false);
  s.press();
  s.press();
  s.press();
  await answer(0);
  expect([s.on, sent]).toEqual([true, [true]]);
  s.hear(true);
  s.hear(false);
  expect(s.on).toBe(false);
});

test('S1: a refusal shows the word of the engine again, and why', async () => {
  const { s, sent, answer } = make(true);
  s.press();
  expect(s.on).toBe(false);
  await answer(0, { ok: false, message: 'no' });
  expect([s.on, s.refused]).toEqual([true, 'no']);
  s.press();
  await answer(1);
  expect([s.on, s.refused, sent]).toEqual([false, null, [false, false]]);
  s.end();
});

test('S1: what is accepted and never told is given up', async () => {
  const { s, answer } = make(false);
  s.press();
  await answer(0);
  expect(s.on).toBe(true);
  await wait(TOLD_MS + 200);
  expect(s.on).toBe(false);
});
