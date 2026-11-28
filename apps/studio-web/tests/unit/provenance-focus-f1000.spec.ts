// F-1000, ADR 0845: KK5, the registry's Escape held until the provenance dialog has the focus (RD1), and a key pressed
// while an open is in flight (RD2), checked in node: src/renderer/provenance/registry.ts with a stand-in DOM (a window and
// a document that are event targets, elements with closest and contains, animation frames queued and never run). A row
// holds three numbers A, B and C, as a row of the runs table in KK2; a trigger's mount is its effect's setOpened.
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
const saved: Record<string, unknown> = {};
const GLOBALS = { window: win, document: doc, HTMLElement: El, Element: El, requestAnimationFrame: () => 0 };

let reg: Registry;
const asked: string[] = [];
const closes: string[] = [];
const entries = {} as Record<keyof typeof nums, TriggerEntry>;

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
const escape = () => key('Escape');
const ctrlI = () => key('i', true);
/** The focus moves to `el` (a focusin on the document with `el` as its target). */
function focus(el: El): void {
  doc.activeElement = el;
  const e = new Event('focusin');
  Object.defineProperty(e, 'target', { value: el });
  doc.dispatchEvent(e);
}
/** The trigger's effect: its popover mounted; its close is the trigger's own, which clears it. */
const mount = (n: keyof typeof nums): boolean =>
  reg.setOpened(entries[n], () => {
    closes.push(n);
    reg.clearOpened(entries[n]);
  });

test.describe.configure({ mode: 'serial' });

test.beforeAll(async () => {
  for (const [k, v] of Object.entries(GLOBALS)) {
    saved[k] = (globalThis as Record<string, unknown>)[k];
    (globalThis as Record<string, unknown>)[k] = v;
  }
  reg = await import('../../src/renderer/provenance/registry.js');
  for (const n of ['A', 'B', 'C'] as const) {
    entries[n] = { el: () => nums[n] as unknown as HTMLElement, key: null, open: () => asked.push(n) };
    reg.addTrigger(entries[n]);
  }
});

test.afterAll(() => {
  for (const k of Object.keys(GLOBALS)) {
    if (saved[k] === undefined) delete (globalThis as Record<string, unknown>)[k];
    else (globalThis as Record<string, unknown>)[k] = saved[k];
  }
});

test.beforeEach(() => {
  asked.length = 0;
  closes.length = 0;
  focus(row);
});

test('KK5a (RD1): an Escape after the popover took its open, before the dialog has the focus, closes it', () => {
  expect(reg.showNow()).toBe(true);
  expect(asked).toEqual(['A']);
  expect(mount('A')).toBe(true);
  const e = escape();
  expect(closes, 'the registry closed the popover that had no focus yet').toEqual(['A']);
  expect(e.stopped, 'the key was the popover’s').toBe(true);
});

test('KK5b (RD2): a key pressed while a step is in flight, the step then cancelled by Escape: its request opens nothing', () => {
  reg.showNow();
  mount('A');
  focus(pop);
  ctrlI();
  reg.showNow();
  expect(closes, 'the step closed A').toEqual(['A']);
  expect(asked, 'and asked for B').toEqual(['A', 'B']);
  focus(row);
  ctrlI();
  expect(escape().stopped).toBe(true);
  expect(mount('B'), 'B was cancelled before it mounted').toBe(false);
  reg.showNow();
  expect(asked, 'the second key opened nothing').toEqual(['A', 'B']);
});

test('KK5c (RC kept): an Escape before the popover took its open cancels it', () => {
  reg.showNow();
  expect(asked).toEqual(['A']);
  escape();
  expect(mount('A')).toBe(false);
  expect(closes).toEqual([]);
});

test('KK5d (as before): a popover opened by a click, or one whose dialog has had the focus, is not closed by the registry', () => {
  expect(mount('A')).toBe(true);
  const e = escape();
  expect(closes).toEqual([]);
  expect(e.stopped).toBe(false);
  reg.clearOpened(entries.A);
  reg.showNow();
  mount('A');
  focus(pop);
  focus(row);
  const f = escape();
  expect(closes).toEqual([]);
  expect(f.stopped).toBe(false);
  reg.clearOpened(entries.A);
});
