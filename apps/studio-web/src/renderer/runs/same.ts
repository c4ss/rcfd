// F-1403 (ADR 1515): the main process sends the whole project view with each change, so everything in it is a new object
// each time. A list drawn from it is drawn again only where something in it has changed.
import { useRef } from 'react';

/** Whether two values of plain data (what the project port carries) say the same. */
export function sameData(a: unknown, b: unknown): boolean {
  if (Object.is(a, b)) return true;
  if (typeof a !== 'object' || typeof b !== 'object' || a === null || b === null) return false;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a);
  if (ka.length !== Object.keys(b).length) return false;
  return ka.every((k) => Object.hasOwn(b, k) && sameData((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k]));
}

/** `value`, or the object given before while it says the same. */
export function useSameData<T>(value: T): T {
  const kept = useRef(value);
  if (!sameData(kept.current, value)) kept.current = value;
  return kept.current;
}

/** The same for a list of things with an id: each one kept is the object given before while it says the same. */
export function keepSame<T extends { readonly id: string }>(before: readonly T[], now: readonly T[]): readonly T[] {
  const old = new Map(before.map((r) => [r.id, r]));
  const out = now.map((r) => {
    const o = old.get(r.id);
    return o !== undefined && sameData(o, r) ? o : r;
  });
  return out.length === before.length && out.every((r, i) => r === before[i]) ? before : out;
}
export function useSameRows<T extends { readonly id: string }>(now: readonly T[]): readonly T[] {
  const kept = useRef(now);
  kept.current = keepSame(kept.current, now);
  return kept.current;
}
