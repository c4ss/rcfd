// F-995 (ADR 1056, G22 Layer 3): the typed visual slots of a panel or figure. A renderer gives a panel its chrome only
// through these slots: a noun label, a unit, a range of ticks, a key value (kpi), an exception and the provenance. Every
// visible number goes through the one glance formatter (src/shared/glance.ts); the exact value is kept in data-*
// attributes and in the collapsed provenance block (Layer 1). There is no slot for a caption, a note or any other prose:
// the props types refuse them (`caption?: never`), so a renderer cannot pass a standing sentence. An exception is the one
// slot that speaks (G6, G22). No state, no engine call: tests/unit/quiet-f995.spec.ts renders it to markup.
import type { ReactNode } from 'react';
import { fmtGlance } from '../../shared/glance.js';
import { fmtCount, fmtGlanceTick } from '../../shared/glance.js';

/** Prose parameters that no slot accepts (G22 Layer 3): each is typed `never`, so passing one does not compile. */
export interface NoProse {
  readonly caption?: never;
  readonly note?: never;
  readonly description?: never;
  readonly explanation?: never;
  readonly subtitle?: never;
}

/** A key value: a noun label, the value and its unit. */
export interface KpiSlot extends NoProse {
  readonly label: string;
  readonly value: number;
  readonly unit?: string;
}

/** The range a colour bar or an axis shows, with its unit. */
export interface RangeSlot extends NoProse {
  readonly lo: number;
  readonly hi: number;
  readonly unit?: string;
}

/** The audit layer of a panel: facts by name (exact values, paths, hashes, times) and the files they came from. */
export interface ProvenanceSlot extends NoProse {
  readonly facts: Readonly<Record<string, string | number>>;
  readonly sources?: readonly string[];
}

/** Every slot of a panel's chrome. */
export interface PanelSlots extends NoProse {
  /** A short noun label (the panel's title). */
  readonly label?: string;
  readonly unit?: string;
  readonly range?: RangeSlot;
  readonly kpi?: KpiSlot;
  /** A failure, a loss, a conflict, something blocked or unvalidated: the one slot in words. */
  readonly exception?: string | null;
  readonly provenance?: ProvenanceSlot;
}

const exact = (v: number): string => String(v);

/** A noun label. */
export function SlotLabel({ label }: { readonly label: string } & NoProse): ReactNode {
  return <span className="gl-label">{label}</span>;
}

/** A unit beside a value or an axis. */
export function SlotUnit({ unit }: { readonly unit: string } & NoProse): ReactNode {
  return <span className="gl-unit">{unit}</span>;
}

/** A key value: label, glance number, unit; the exact value in data-value. */
export function SlotKpi({ label, value, unit }: KpiSlot): ReactNode {
  return (
    <span className="gl-kpi" data-glance="" data-value={exact(value)} data-unit={unit}>
      <span className="gl-label">{label}</span> <span className="gl-value">{fmtGlance(value)}</span>
      {unit ? <> <span className="gl-unit">{unit}</span></> : null}
    </span>
  );
}

/** A range's two ends as ticks, glance numbers with the unit; the exact ends in data-lo and data-hi. */
export function SlotRange({ lo, hi, unit }: RangeSlot): ReactNode {
  return (
    <span className="gl-range" data-glance="" data-lo={exact(lo)} data-hi={exact(hi)} data-unit={unit}>
      <span className="gl-tick">{fmtGlance(lo)}</span> <span className="gl-tick">{fmtGlance(hi)}</span>
      {unit ? <> <span className="gl-unit">{unit}</span></> : null}
    </span>
  );
}

// F-1152 (ADR 1057 D2): data-glance marks an element whose numbers come from src/shared/glance.ts; the reader of
// tests/support/quiet-glance.ts finds every visible number outside one.

/** A value (with its unit) wherever a view shows a number: glance text, the exact value in data-value. */
export interface ValueSlot extends NoProse {
  readonly value: number;
  readonly unit?: string;
}

export function SlotValue({ value, unit }: ValueSlot): ReactNode {
  return (
    <span className="gl-value" data-glance="" data-value={exact(value)}>
      {fmtGlance(value)}
      {unit ? <> <span className="gl-unit">{unit}</span></> : null}
    </span>
  );
}

/** A whole count of steps or iterations, in full (ADR 1057 addendum 3); the same number in data-value. */
export function SlotSteps({ value }: { readonly value: number } & NoProse): ReactNode {
  return (
    <span className="gl-value" data-glance="" data-value={exact(value)}>
      {fmtCount(value)}
    </span>
  );
}

/** An axis tick: the decimals of the axis' step; the exact position in data-value. */
export interface TickSlot extends NoProse {
  readonly value: number;
  readonly step: number;
}

export function SlotTick({ value, step }: TickSlot): ReactNode {
  return (
    <span className="gl-tick" data-glance="" data-value={exact(value)}>
      {fmtGlanceTick(value, step)}
    </span>
  );
}

/** A text a model composed from glance numbers ("t = 0.5 s · it 25"). */
export interface GlanceSlot extends NoProse {
  readonly children: ReactNode;
}

export function SlotGlance({ children }: GlanceSlot): ReactNode {
  return <span data-glance="">{children}</span>;
}

/** An exception, in words, announced. */
export function SlotException({ text }: { readonly text: string } & NoProse): ReactNode {
  return (
    <p className="gl-exception exception" role="alert" data-words="exception">
      {text}
    </p>
  );
}

/** The audit layer: a collapsed block, one click away, with every fact also in a data-* attribute. */
export function SlotProvenance({ facts, sources }: ProvenanceSlot): ReactNode {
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
      {sources && sources.length > 0 ? (
        <ul>
          {sources.map((s) => (
            <li key={s}>{s}</li>
          ))}
        </ul>
      ) : null}
    </details>
  );
}

/** A panel's chrome around its picture (`children`), every part through its slot. */
export function SlotPanel({ slots, children }: { readonly slots: PanelSlots; readonly children?: ReactNode }): ReactNode {
  const { label, unit, range, kpi, exception, provenance } = slots;
  return (
    <div className="gl-panel">
      {label || unit || provenance ? (
        <div className="gl-head">
          {label ? <SlotLabel label={label} /> : null}
          {unit && !range ? <> <SlotUnit unit={unit} /></> : null}
          {provenance ? <SlotProvenance {...provenance} /> : null}
        </div>
      ) : null}
      {children}
      {range ? <SlotRange {...range} /> : null}
      {kpi ? <SlotKpi {...kpi} /> : null}
      {exception ? <SlotException text={exception} /> : null}
    </div>
  );
}
