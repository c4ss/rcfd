// F-1532 (ADR 1637 D2, D8): the plots of a chart as they are drawn: a line for each series, which grows at its end while the
// run computes, and one for each limit. The values are the engine's (G2, G3). Pure: tests/unit/progress-f1532.spec.ts.
import type { Chart, ChartPlot, ChartSeries } from '../../shared/windows.js';
import { SeriesData } from '../plots/series.js';
import type { LineStyle } from '../plots/style.js';
import { STYLES } from './curves.js';
import type { Range } from './zoom.js';

const LIMIT: LineStyle = { role: 'text-2', width: 1, dash: [2, 2] };

export interface ChartLine {
  readonly key: string;
  readonly data: SeriesData;
  readonly style: LineStyle;
  /** The series, or the limit that the line stands for. */
  readonly series?: ChartSeries;
  readonly limit?: ChartPlot['limits'][number];
}

export interface DrawnPlot {
  readonly plot: ChartPlot;
  readonly lines: readonly ChartLine[];
}

/** The ends of the axis that the points of all plots take up; `null` before there are two. */
export function wholeOf(chart: Chart | undefined): Range | null {
  let [lo, hi] = [Infinity, -Infinity];
  for (const p of chart?.plots ?? [])
    for (const s of p.series)
      for (const x of s.points?.x ?? []) {
        if (x === null || !Number.isFinite(x)) continue;
        lo = Math.min(lo, x);
        hi = Math.max(hi, x);
      }
  return lo < hi ? [lo, hi] : null;
}

export class ChartLines {
  private readonly held = new Map<string, SeriesData>();
  /** Raised when a sample was added or replaced. */
  version = 0;

  /** The plots of `chart` in `range` (`null`: all of it); a line that only grew keeps what is drawn of it. */
  take(chart: Chart | undefined, range: Range | null): DrawnPlot[] {
    const seen = new Set<string>();
    const put = (key: string, xs: readonly number[], ys: readonly number[]): SeriesData => {
      seen.add(key);
      const old = this.held.get(key);
      const data = old ?? new SeriesData(key, '');
      if (!old) this.held.set(key, data);
      const n = data.length;
      const grew = n <= xs.length && Array.from({ length: n }, (_, i) => i).every((i) => data.xAt(i) === xs[i] && Object.is(data.yAt(i), ys[i]));
      if (!grew) data.replace('', xs, ys);
      else data.append(xs, ys, n);
      if (!grew || xs.length > n) this.version++;
      return data;
    };
    const ends = range ?? wholeOf(chart);
    const plots = (chart?.plots ?? []).map((plot): DrawnPlot => {
      const lines: ChartLine[] = plot.series.map((series, k) => {
        const at = (series.points?.x ?? []).flatMap((x, i) => (x !== null && (!range || (x >= range[0] && x <= range[1])) ? [i] : []));
        const key = JSON.stringify([chart!.run, plot.name, series.name]);
        const data = put(
          key,
          at.map((i) => series.points!.x[i]!),
          at.map((i) => series.points!.y[i] ?? Number.NaN),
        );
        return { key, data, style: STYLES[k % STYLES.length]!, series };
      });
      for (const limit of ends ? plot.limits : []) {
        const key = JSON.stringify([chart!.run, plot.name, 'limit', limit.name]);
        lines.push({ key, data: put(key, ends!, [limit.value, limit.value]), style: LIMIT, limit });
      }
      return { plot, lines };
    });
    for (const key of [...this.held.keys()]) if (!seen.has(key)) this.held.delete(key);
    return plots;
  }
}
