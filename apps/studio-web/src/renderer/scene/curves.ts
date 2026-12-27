// F-1422 (ADR 1543 D3): the histories of probes as the plots hold them: one plot for each field, one line for each probe,
// which grows at its end while the run computes. The values are the engine's (G2, G3). Pure: tests/unit/probes-f1422.
import type { SceneProbe } from '../../shared/windows.js';
import { SeriesData } from '../plots/series.js';
import type { LineStyle } from '../plots/style.js';

/** The lines in the order the probes were first seen: ink, then the second ink, each with its own dashes (G8). */
const DASHES = [[], [6, 3], [2, 3], [10, 3], [4, 4], [1, 3], [8, 6], [12, 4]] as const;
export const STYLES: readonly LineStyle[] = (['text', 'text-2'] as const).flatMap((role) => DASHES.map((dash): LineStyle => ({ role, width: 1.75, dash })));

export interface Curve {
  readonly name: string;
  readonly probe: SceneProbe;
  readonly data: SeriesData;
  readonly style: LineStyle;
}

export interface CurveGroup {
  readonly key: string;
  readonly field: string;
  readonly unit: string;
  readonly x: 'time' | 'step';
  readonly curves: readonly Curve[];
}

export class Curves {
  private readonly held = new Map<string, { of: string; data: SeriesData; style: LineStyle }>();
  private seen = 0;
  /** Raised when a sample was added or replaced. */
  version = 0;

  /** The probes as they are now; a line that only grew keeps what is drawn of it. */
  take(probes: Readonly<Record<string, SceneProbe>>): CurveGroup[] {
    const groups = new Map<string, { group: Omit<CurveGroup, 'curves'>; curves: Curve[] }>();
    for (const name of [...this.held.keys()]) if (!probes[name]?.history) this.held.delete(name);
    for (const [name, probe] of Object.entries(probes)) {
      const h = probe.history;
      if (!h) continue;
      const unit = probe.unit ?? '';
      const of = JSON.stringify([probe.run, probe.field, probe.cell, h.x]);
      let line = this.held.get(name);
      if (!line) this.held.set(name, (line = { of: '', data: new SeriesData(name, unit), style: STYLES[this.seen++ % STYLES.length]! }));
      const xs = h[h.x];
      const ys = h.value.map((v) => v ?? Number.NaN);
      const n = line.data.length;
      const grew = line.of === of && n <= xs.length && Array.from(line.data.x).every((x, i) => x === xs[i] && Object.is(line.data.yAt(i), ys[i]));
      if (!grew) line.data.replace(unit, xs, ys);
      else line.data.append(xs, ys, n);
      if (!grew || xs.length > n) this.version++;
      line.of = of;
      const key = JSON.stringify([probe.field, unit, h.x]);
      if (!groups.has(key)) groups.set(key, { group: { key, field: probe.field, unit, x: h.x }, curves: [] });
      groups.get(key)!.curves.push({ name, probe, data: line.data, style: line.style });
    }
    return [...groups.values()].map((g) => ({ ...g.group, curves: g.curves }));
  }
}
