// F-1000, ADR 0850: KK6, RA checked in node: a record of a Show provenance key lives until it is older than 2000 ms and
// has seen ten frames (src/renderer/provenance/registry.ts, showNow). A fake clock and fake frames fix the order of a
// second key and the first key's request, which KK3 (tests/e2e/provenance-stall-f1000.spec.ts) leaves to the timing.
// The registry runs with a stand-in DOM as in KK5 (provenance-focus-f1000.spec.ts): a window and a document that are
// event targets, elements with closest and contains. A key's request is showNow after two frames (afterFocusReturns of
// src/renderer/commands/CommandPalette.tsx); an Escape with the focus in the popover is React Aria's: the trigger's close.
import { expect, test } from '@playwright/test';
import type { TriggerEntry } from '../../src/renderer/provenance/registry.js';

type Registry = typeof import('../../src/renderer/provenance/registry.js');

let order = 0;
class El {
  readonly kids: El[] = [];
  readonly at = order++;
  readonly dataset: Record<string, string> = {};
  readonly tabIndex = -1;
  isConnected = true;
  constructor(
    readonly name: string,
    readonly parent: El | null = null,
    readonly pop = false,
  ) {
    parent?.kids.push(this);
  }
  /** Only the popover's selectors match (the palette and data-provenance are not on this page). */
  closest(sel: string): El | null {
    if (!sel.includes('.pv-pop')) return null;
    for (let e: El | null = this; e; e = e.parent) if (e.pop) return e;
    return null;
  }
  contains(x: El | null): boolean {
    for (let e = x; e; e = e.parent) if (e === this) return true;
    return false;
  }
  compareDocumentPosition(y: El): number {
    return y.at > this.at ? 4 : 2;
  }
  matches(): boolean {
    return false;
  }
}

const body = new El('body');
const row = new El('row', body);
const nums = { A: new El('A', row), B: new El('B', row), C: new El('C', row) };
const pop = new El('dialog', new El('pv-pop', body, true));
const win = new EventTarget();
const doc = Object.assign(new EventTarget(), { activeElement: row as El, body });

/** Fake frames: a callback waits for the next frame(). */
let queued: (() => void)[] = [];
function frame(n = 1): void {
  for (let i = 0; i < n; i++) {
    const now = queued;
    queued = [];
    for (const f of now) f();
  }
}
const GLOBALS = {
  window: win,
  document: doc,
  HTMLElement: El,
  Element: El,
  requestAnimationFrame: (f: () => void) => {
    queued.push(f);
    return queued.length;
  },
};
const saved: Record<string, unknown> = {};

/** The fake clock: the real one plus an offset the test advances, so it never goes back. */
let skew = 0;
const realNow = performance.now.bind(performance);
const advance = (ms: number): void => {
  skew += ms;
};
/** KK3's stall, against the 2000 ms of PRESS_LIFE_MS. */
const STALL_MS = 2500;

let reg: Registry;
const asked: string[] = [];
const entries = {} as Record<keyof typeof nums, TriggerEntry>;
const closes = {} as Record<keyof typeof nums, () => void>;

function key(k: string, ctrl = false): { stopped: boolean } {
  const got = { stopped: false };
  const e = new Event('keydown', { cancelable: true });
  Object.assign(e, { key: k, code: k.length === 1 ? `Key${k.toUpperCase()}` : k, ctrlKey: ctrl, metaKey: false, altKey: false, shiftKey: false, repeat: false, isComposing: false });
  e.stopPropagation = () => {
    got.stopped = true;
  };
  win.dispatchEvent(e);
  return got;
}
const ctrlI = () => key('i', true);
/** The focus moves to `el` (a focusin on the document with `el` as its target). */
function focus(el: El): void {
  doc.activeElement = el;
  const e = new Event('focusin');
  Object.defineProperty(e, 'target', { value: el });
  doc.dispatchEvent(e);
}
/** A key's request: two frames, then showNow (the palette's deferral). */
function request(): boolean {
  frame(2);
  return reg.showNow();
}
/** A opened by Ctrl+I's request, mounted, its dialog focused. */
function openA(): void {
  expect(reg.showNow()).toBe(true);
  expect(asked).toEqual(['A']);
  expect(reg.setOpened(entries.A, closes.A)).toBe(true);
  focus(pop);
}
/** Escape with the focus in the popover: the registry leaves it; React Aria's close is the trigger's close. */
function escapeInPopover(): void {
  expect(key('Escape').stopped, 'the key was React Aria’s').toBe(false);
  closes.A();
  focus(row);
}

test.beforeAll(async () => {
  for (const [k, v] of Object.entries(GLOBALS)) {
    saved[k] = (globalThis as Record<string, unknown>)[k];
    (globalThis as Record<string, unknown>)[k] = v;
  }
  (performance as { now: () => number }).now = () => realNow() + skew;
  // a query of its own: KK5 and provenance-f828 import the registry in this worker, and it adds its listeners once
  reg = (await import('../../src/renderer/provenance/registry.ts?kk6' as string)) as Registry;
  for (const n of ['A', 'B', 'C'] as const) {
    entries[n] = { el: () => nums[n] as unknown as HTMLElement, key: null, open: () => asked.push(n) };
    closes[n] = () => reg.clearOpened(entries[n]);
    reg.addTrigger(entries[n]);
  }
});

test.afterAll(() => {
  delete (performance as { now?: unknown }).now;
  for (const k of Object.keys(GLOBALS)) {
    if (saved[k] === undefined) delete (globalThis as Record<string, unknown>)[k];
    else (globalThis as Record<string, unknown>)[k] = saved[k];
  }
});

test.beforeEach(() => {
  // a token left by an earlier test expires
  frame(12);
  asked.length = 0;
  focus(row);
});

test('KK6a (RA, the frame condition): two keys recorded before the first request, the first older than 2000 ms: neither request opens a number', () => {
  openA();
  ctrlI();
  advance(STALL_MS);
  ctrlI();
  escapeInPopover();
  expect(request()).toBe(true);
  expect(asked, 'the first key’s request opened nothing').toEqual(['A']);
  expect(request()).toBe(true);
  expect(asked, 'the second key’s request opened nothing').toEqual(['A']);
});

test('KK6b (RA, both conditions): a record older than 2000 ms that has seen ten frames is let go; the next key opens the row’s first number', () => {
  openA();
  ctrlI();
  frame(12);
  advance(STALL_MS);
  escapeInPopover();
  ctrlI();
  expect(request()).toBe(true);
  expect(asked, 'the lost record was dropped and the new key opened A').toEqual(['A', 'A']);
});

test('KK6c (RA, the time condition): a record younger than 2000 ms is kept however many frames it has seen', () => {
  openA();
  ctrlI();
  frame(12);
  escapeInPopover();
  expect(request()).toBe(true);
  expect(asked, 'the key was about the popover closed since: nothing opened').toEqual(['A']);
});
