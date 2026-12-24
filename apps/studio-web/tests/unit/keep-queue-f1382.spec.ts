// F-1382 (ADR 1475, R5f): what `keepQueue` does when a view's device goes, and that no user of WebGPU goes without it.
import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { setFlagsFromString } from 'node:v8';
import { runInNewContext } from 'node:vm';
import { keepQueue } from '../../src/renderer/ui/keepQueue.js';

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

function promise<T>() {
  let resolve!: (value: T) => void;
  let reject!: (e: Error) => void;
  const promised = new Promise<T>((a, b) => ((resolve = a), (reject = b)));
  return { promised, resolve, reject };
}

/** The objects of a view, in a scope of their own: nothing the test keeps leads to them. */
function make(log: string[], lost: Promise<{ reason: string }>, answered: Promise<void>, webgpu: boolean, keep: boolean, other: boolean): WeakRef<object> {
  const ask = () => {
    log.push('ask');
    return answered;
  };
  const queue = { onSubmittedWorkDone: ask };
  const device = { queue, lost };
  const context = { getConfiguration: () => ({ device: other ? {} : device }), unconfigure: () => void log.push('unconfigure') };
  const renderer = { backend: webgpu ? { isWebGPUBackend: true, device } : {}, domElement: { getContext: () => context } };
  if (keep) keepQueue(renderer);
  return new WeakRef<object>(queue);
}

/** A renderer nobody here keeps; what is done with it is written to `log`. */
function view({ webgpu = true, keep = true, other = false } = {}) {
  const log: string[] = [];
  const lost = promise<{ reason: string }>();
  const answer = promise<void>();
  const ref = make(log, lost.promised, answer.promised, webgpu, keep, other);
  return { log, ref, lose: (reason: string) => lost.resolve({ reason }), answer: (e?: Error) => (e ? answer.reject(e) : answer.resolve()) };
}

test('control: a queue nobody keeps is collected', async () => {
  expect(await collected(view({ keep: false }).ref)).toBe(true);
});

test('the queue is kept while the view lives; its device destroyed, the canvas is unconfigured, then a question asked, and the queue goes with the answer', async () => {
  const v = view();
  expect(await collected(v.ref)).toBe(false);
  expect(v.log).toEqual([]);
  v.lose('destroyed');
  expect(await collected(v.ref)).toBe(false);
  expect(v.log).toEqual(['unconfigure', 'ask']);
  v.answer();
  expect(await collected(v.ref)).toBe(true);
  expect(v.log).toEqual(['unconfigure', 'ask']);
});

test('a refused answer lets the queue go', async () => {
  const v = view();
  v.lose('destroyed');
  v.answer(new Error('device lost'));
  expect(await collected(v.ref)).toBe(true);
});

test('a canvas that has been given to another device is left alone', async () => {
  const v = view({ other: true });
  v.lose('destroyed');
  v.answer();
  expect(await collected(v.ref)).toBe(true);
  expect(v.log).toEqual(['ask']);
});

test('a device lost by itself: the canvas keeps its picture and the queue stays', async () => {
  const v = view();
  v.lose('unknown');
  v.answer();
  expect(await collected(v.ref)).toBe(false);
  expect(v.log).toEqual([]);
});

test('WebGL 2 is left alone', async () => {
  const v = view({ webgpu: false });
  v.lose('destroyed');
  expect(await collected(v.ref)).toBe(true);
  expect(v.log).toEqual([]);
});

test('every renderer of the source is kept right after its start, and nothing else uses WebGPU by itself', () => {
  const src = path.join(import.meta.dirname, '../../src');
  const makers: string[] = [];
  for (const f of readdirSync(src, { recursive: true, encoding: 'utf8' }).filter((n) => /\.tsx?$/.test(n))) {
    const text = readFileSync(path.join(src, f), 'utf8');
    const made = [...text.matchAll(/(\w+) = new (?:THREE\.)?WebGPURenderer\(/g)];
    if (made.length > 0) makers.push(f.replaceAll('\\', '/'));
    expect(text.match(/new (?:THREE\.)?WebGPURenderer\(/g)?.length ?? 0, f).toBe(made.length);
    for (const [, name] of made) expect(text, f).toMatch(new RegExp(`await ${name}\\.init\\(\\);\\s*keepQueue\\(${name}\\);`));
    expect(text, f).not.toMatch(/requestDevice\(|requestAdapter\(|queue\.submit\(|copyExternalImageToTexture\(/);
  }
  expect(makers.sort()).toEqual(['renderer/field/FieldCanvas.tsx', 'renderer/plots/linePlot.ts']);
});
