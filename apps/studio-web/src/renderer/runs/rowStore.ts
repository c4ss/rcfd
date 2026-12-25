// The rows of the run list for the cells that show them (F-1403, ADR 1515). The table itself is given only what orders
// and names its rows: when a run goes on by a step, the table would read its whole collection again, which holds the page
// for some tenths of a second with 150 runs. A cell takes its run's row from here and is drawn again only when it changed.
import { useLayoutEffect, useState, useSyncExternalStore } from 'react';
import type { RunRow } from './model.js';

export class RowStore {
  readonly #rows = new Map<string, RunRow>();
  readonly #told = new Map<string, Set<() => void>>();
  readonly #changed = new Set<string>();

  /** Takes the rows; the cells are told by `tell`, after the page has been drawn with them. */
  put(rows: readonly RunRow[]): void {
    for (const r of rows) {
      if (this.#rows.get(r.id) === r) continue;
      this.#rows.set(r.id, r);
      this.#changed.add(r.id);
    }
  }
  tell(): void {
    const ids = [...this.#changed];
    this.#changed.clear();
    for (const id of ids) for (const f of [...(this.#told.get(id) ?? [])]) f();
  }
  /** The latest row of a run; a run that has gone keeps its last one until its cells are gone too. */
  get(id: string): RunRow {
    const r = this.#rows.get(id);
    if (r === undefined) throw new Error(`no row of ${id}`);
    return r;
  }
  subscribe(id: string, f: () => void): () => void {
    const s = this.#told.get(id) ?? new Set();
    this.#told.set(id, s.add(f));
    return () => {
      s.delete(f);
      if (s.size === 0) this.#told.delete(id);
    };
  }
}

/** The store of a list, holding `rows` from this drawing on. */
export function useRowStore(rows: readonly RunRow[]): RowStore {
  const [store] = useState(() => new RowStore());
  store.put(rows);
  useLayoutEffect(() => store.tell(), [store, rows]);
  return store;
}

/** The row of one run, for a cell. */
export function useRow(store: RowStore, id: string): RunRow {
  const [subscribe] = useState(() => (f: () => void) => store.subscribe(id, f));
  return useSyncExternalStore(subscribe, () => store.get(id));
}
