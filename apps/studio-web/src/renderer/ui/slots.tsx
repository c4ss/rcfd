// The pieces of a canvas panel's chrome: a noun label, a key value, an exception and the audit block. Every visible
// number goes through the glance formatter; the exact value is kept in data-* attributes and the collapsed audit block.
import type { ReactNode } from 'react';
import { fmtGlance } from '../../shared/glance.js';

export function SlotLabel({ label }: { readonly label: string }): ReactNode {
  return <span className="gl-label">{label}</span>;
}

/** A key value: label, glance number, unit; the exact value in data-value. */
export function SlotKpi({ label, value, unit }: { readonly label: string; readonly value: number; readonly unit?: string }): ReactNode {
  return (
    <span className="gl-kpi" data-value={String(value)} data-unit={unit}>
      <span className="gl-label">{label}</span> <span className="gl-value">{fmtGlance(value)}</span>
      {unit ? <> <span className="gl-unit">{unit}</span></> : null}
    </span>
  );
}

/** An exception, in words, announced. */
export function SlotException({ text }: { readonly text: string }): ReactNode {
  return (
    <p className="gl-exception exception" role="alert" data-words="exception">
      {text}
    </p>
  );
}

/** The audit block: collapsed, one click away, with every fact also in a data-* attribute. */
export function SlotProvenance({ facts }: { readonly facts: Readonly<Record<string, string | number>> }): ReactNode {
  const data: Record<string, string> = {};
  for (const [k, v] of Object.entries(facts)) data[`data-${k.toLowerCase().replace(/[^a-z0-9-]/g, '-')}`] = String(v);
  return (
    <details className="gl-audit" {...data}>
      <summary aria-label="Provenance">ⓘ</summary>
      <dl>
        {Object.entries(facts).map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{String(v)}</dd>
          </div>
        ))}
      </dl>
    </details>
  );
}
