// F-1382 (ADR 1475, R5b): a queue asked through `workDone` cannot be collected before its answer has come, and can be
// afterwards. The garbage collector is the real one of Node.
import { expect, test } from '@playwright/test';
import { setFlagsFromString } from 'node:v8';
import { runInNewContext } from 'node:vm';
import { workDone } from '../../src/renderer/ui/workDone.js';

setFlagsFromString('--expose-gc');
const gc = runInNewContext('gc') as () => void;

/** Whether the object is gone after a few collections, each in a task of its own (a WeakRef holds it for a task). */
async function collected(ref: WeakRef<object>): Promise<boolean> {
  for (let i = 0; i < 10; i++) {
    await new Promise((next) => setTimeout(next, 5));
    gc();
  }
  await new Promise((next) => setTimeout(next, 5));
  return ref.deref() === undefined;
}

/** A queue nobody here keeps, asked `times` times; its answers are given by the returned functions. */
function ask(how: (queue: { onSubmittedWorkDone(): Promise<void> }) => Promise<void>, times = 1) {
  const answers: { resolve: () => void; reject: (e: Error) => void }[] = [];
  // the promise is made outside the queue, as the page's is: it does not hold the queue
  const make = () => new Promise<void>((resolve, reject) => answers.push({ resolve, reject }));
  const queue = { onSubmittedWorkDone: make };
  const asked = Array.from({ length: times }, () => how(queue));
  return { ref: new WeakRef<object>(queue), answers, asked };
}

test('control: a queue asked directly is collected before its answer', async () => {
  const { ref } = ask((q) => q.onSubmittedWorkDone());
  expect(await collected(ref)).toBe(true);
});

test('R5b: a queue asked by workDone stays until its answer, and goes afterwards', async () => {
  const { ref, answers, asked } = ask(workDone);
  expect(await collected(ref)).toBe(false);
  answers[0]!.resolve();
  await asked[0];
  expect(await collected(ref)).toBe(true);
});

test('R5b: two questions to one queue keep it until both are answered', async () => {
  const { ref, answers, asked } = ask(workDone, 2);
  answers[0]!.resolve();
  await asked[0];
  expect(await collected(ref)).toBe(false);
  answers[1]!.resolve();
  await asked[1];
  expect(await collected(ref)).toBe(true);
});

test('R5b: a refused answer is passed on and lets the queue go', async () => {
  const { ref, answers, asked } = ask(workDone);
  answers[0]!.reject(new Error('device lost'));
  await expect(asked[0]).rejects.toThrow('device lost');
  expect(await collected(ref)).toBe(true);
});
