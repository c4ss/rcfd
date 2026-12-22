// The field legend (DESIGN.md Field view: an ink-ruled bar with ticks; the Data Owns the Field Rule): the bar is the
// colour table itself, its 256 entries written into a 256 x 1 canvas and stretched without smoothing, so every colour
// of the bar is a colour of the surface. Tick labels are rcfd-studio's (`{:.4e}`), in tabular figures; the unit sits in
// the title (the Tabular Figures Rule).
// F-1153 (ADR 1058 D4; G22 Layers 1 and 3): the visible ticks go through the one glance formatter (3 or 4 significant
// digits), their exact values in their provenance, whose Rounded fact says so; the title is a SlotLabel and a SlotUnit;
// the group's accessible name keeps rcfd-studio's labels (not shown).
import { useEffect, useRef } from 'react';
import { Traced, type ProvenanceSubject } from '../provenance/index.js';
import { LUT_SIZE, tickLabel, ticks } from './colormap.js';
import { fmtGlance } from '../../shared/glance.js';
import { SlotLabel, SlotUnit, type NoProse } from '../ui/slots.js';

/** F-1153 (ADR 1058 D4): the Rounded fact of a tick shown through the glance formatter. */
export const GLANCE_ROUNDED = 'by the Studio, to 3 or 4 significant figures (glance.ts)';

/** A subject with its Rounded fact said as the glance formatter rounds (other facts and subjects unchanged). */
export function glanceRounded(s: ProvenanceSubject | null): ProvenanceSubject | null {
  if (!s || s.kind !== 'number' || !s.source.more) return s;
  return { ...s, source: { ...s.source, more: s.source.more.map(([k, v]) => (k === 'Rounded' ? ([k, GLANCE_ROUNDED] as const) : ([k, v] as const))) } };
}

/** The ticks of a legend (`ticks` of ./colormap.ts gives five). */
export const TICKS = 5;
/** ADR 0795: the keys of a legend's ticks, as the view that shows it names them. */
export const tickKeys = (prefix: string): string => Array.from({ length: TICKS }, (_, i) => `${prefix}-tick-${i}`).join(' ');

/** A tick as its provenance needs it. */
export interface Tick {
  readonly index: number;
  readonly ticks: number;
  readonly value: number;
  readonly shown: string;
  readonly lo: number;
  readonly hi: number;
}

export interface LegendProps extends NoProse {
  readonly lut: Uint8Array;
  readonly quantity: string;
  readonly unit: string;
  readonly lo: number;
  readonly hi: number;
  /** ADR 0795: the provenance of each tick, and the prefix of its key. */
  readonly provenance: { readonly prefix: string; readonly of: (t: Tick) => ProvenanceSubject | null };
}

export function Legend({ lut, quantity, unit, lo, hi, provenance }: LegendProps) {
  const bar = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = bar.current;
    const ctx = c?.getContext('2d');
    if (!c || !ctx) return;
    ctx.putImageData(new ImageData(new Uint8ClampedArray(lut), LUT_SIZE, 1), 0, 0);
  }, [lut]);
  const title = unit ? `${quantity}, ${unit}` : quantity;
  const marks = ticks(lo, hi);
  return (
    <div className="fv-legend" role="group" aria-label={`Colour map viridis, ${title}, from ${tickLabel(lo)} to ${tickLabel(hi)}`}>
      <span className="fv-legend-title" data-words="data">
        <SlotLabel label={quantity} />
        {unit ? (
          <>
            , <SlotUnit unit={unit} />
          </>
        ) : null}
      </span>
      <span className="fv-legend-scale">
        <canvas ref={bar} className="fv-legend-bar" width={LUT_SIZE} height={1} aria-hidden="true" data-legend-bar="" />
        <span className="fv-legend-ticks" aria-hidden="true" data-words="data">
          {marks.map((v, i) => (
            <span key={i}>
              <Traced pkey={`${provenance.prefix}-tick-${i}`} subject={() => glanceRounded(provenance.of({ index: i, ticks: marks.length, value: v, shown: fmtGlance(v), lo, hi }))}>
                <span data-glance="">{fmtGlance(v)}</span>
              </Traced>
            </span>
          ))}
        </span>
      </span>
    </div>
  );
}
