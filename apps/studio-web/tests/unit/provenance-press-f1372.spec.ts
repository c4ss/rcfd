// F-1372, ADR 1463: FO4, a number opened by its surface's own click (openTrigger, openMember) holds the registry's Escape
// until its dialog has the focus, as one opened by Ctrl+I does (ADR 0845, KK5): src/renderer/provenance/registry.ts in
// node with the stand-in DOM of tests/unit/provenance-focus-f1000.spec.ts.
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
  querySelectorAll(): El[] {
    return [];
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

function key(k: string): { stopped: boolean } {
  const got = { stopped: false };
  const e = new Event('keydown', { cancelable: true });
  Object.assign(e, { key: k, code: k.length === 1 ? `Key${k.toUpperCase()}` : k, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, repeat: false, isComposing: false });
  e.stopPropagation = () => {
    got.stopped = true;
  };
  win.dispatchEvent(e);
  return got;
}
const escape = () => key('Escape');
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

test.describe.configure({ mode: 'default' });

test.beforeAll(async () => {
  for (const [k, v] of Object.entries(GLOBALS)) {
    saved[k] = (globalThis as Record<string, unknown>)[k];
    (globalThis as Record<string, unknown>)[k] = v;
  }
  // a query of its own, as KK6: other specs of this worker import the registry, and it adds its listeners once
  reg = (await import('../../src/renderer/provenance/registry.ts?f1372' as string)) as Registry;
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

const byTrigger = () => expect(reg.openTrigger(nums.A as unknown as Element)).toBe(true);
/** A click on the passive number A in the surface `row`. */
const byMember = () => {
  nums.A.closest = (sel: string) => (sel === '[data-provenance-member]' ? nums.A : null);
  reg.openMember({ target: nums.A as unknown as EventTarget, currentTarget: row as unknown as Element, isDefaultPrevented: () => false, preventDefault: () => undefined });
};

for (const [name, open] of [
  ['openTrigger', byTrigger],
  ['openMember', byMember],
] as const) {
  test(`FO4a (${name}): an Escape after the popover is mounted, before its dialog has the focus, closes it once`, () => {
    open();
    expect(asked).toEqual(['A']);
    expect(mount('A')).toBe(true);
    expect(escape().stopped, 'the key was the popover’s').toBe(true);
    expect(closes).toEqual(['A']);
    expect(escape().stopped, 'the next Escape is the page’s').toBe(false);
    expect(closes).toEqual(['A']);
  });

  test(`FO4b (${name}): an Escape before the popover is mounted cancels it`, () => {
    open();
    expect(escape().stopped).toBe(true);
    expect(mount('A')).toBe(false);
    expect(closes).toEqual([]);
  });

  test(`FO4c (${name}): once the dialog has had the focus the Escape is not the registry’s`, () => {
    open();
    expect(mount('A')).toBe(true);
    focus(pop);
    expect(escape().stopped).toBe(false);
    expect(closes).toEqual([]);
    reg.clearOpened(entries.A);
  });
}
