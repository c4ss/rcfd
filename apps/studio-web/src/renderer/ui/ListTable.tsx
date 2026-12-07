// A plain listing table of the project's folders (cases, meshes, runs, notes, the trash): one column spec per column,
// the first column the row's header. Not the interactive Runs table (./Table.tsx): no selection, no sorting.
import type { ReactNode } from 'react';

export interface ListColumn<T> {
  /** The column's head; with `hidden`, read to screen readers only (a column of buttons). */
  readonly head: string;
  readonly hidden?: boolean;
  /** A number column: right-aligned (ph-num). */
  readonly num?: boolean;
  /** The class of each cell (the row header's is ph-name-cell). */
  readonly className?: string;
  /** The word class of each cell (data-words), when not the body's. */
  readonly words?: (row: T) => string | undefined;
  readonly cell: (row: T) => ReactNode;
}

export function ListTable<T>({
  rows,
  columns,
  rowKey,
  rowAttrs,
  className = 'ph-table',
}: {
  rows: readonly T[];
  columns: readonly ListColumn<T>[];
  rowKey: (row: T) => string;
  /** The row's data attributes and class (data-path, data-run, a failed row's class). */
  rowAttrs?: (row: T) => Readonly<Record<string, string | undefined>>;
  className?: string;
}) {
  const [first, ...rest] = columns;
  if (!first) return null;
  return (
    <table className={className}>
      <thead>
        <tr>
          {columns.map((c) => (
            <th key={c.head} scope="col" className={c.num ? 'ph-num' : undefined}>
              {c.hidden ? <span className="sr-only">{c.head}</span> : c.head}
            </th>
          ))}
        </tr>
      </thead>
      <tbody data-words="data">
        {rows.map((r) => (
          <tr key={rowKey(r)} {...rowAttrs?.(r)}>
            <th scope="row" className="ph-name-cell">
              {first.cell(r)}
            </th>
            {rest.map((c) => (
              <td key={c.head} className={c.num ? 'ph-num' : c.className} data-words={c.words?.(r)}>
                {c.cell(r)}
              </td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
