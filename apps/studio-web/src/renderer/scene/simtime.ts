// F-1599 (ADR 1684): the simulated time as the windows say it: whether time passes in a run at all, the one unit of a run,
// the words, how fast the time goes while the run computes, and a time typed. The numbers are the engine's; only the pace is
// worked out here, from the engine's own times. Pure: tests/unit/simtime-f1599.spec.ts.
import { fmtCount, fmtGlance } from '../../shared/glance.js';
import type { ProjectView } from '../../shared/project.js';
import type { RunEnd } from '../../shared/windows.js';
import { runRows, timeNote, type RunRow } from '../runs/model.js';
import { simulatedTime } from '../workspace/model.js';

/** A unit of time: its name, and how many of it are a second. */
export interface TimeUnit {
  readonly name: 's' | 'ms' | 'µs';
  readonly per: number;
}
const UNITS: readonly TimeUnit[] = [
  { name: 's', per: 1 },
  { name: 'ms', per: 1e3 },
  { name: 'µs', per: 1e6 },
];

/** The largest unit in which `span` seconds are at least 1. */
export const unitOf = (span: number): TimeUnit => (span > 0 ? (UNITS.find((u) => span * u.per >= 1) ?? UNITS[2]!) : UNITS[0]!);

export const inUnit = (seconds: number, u: TimeUnit): string => `${fmtGlance(seconds * u.per)} ${u.name}`;

/** Time passes in the run, it is steady, or neither is known. */
export type RunKind = 'time' | 'steady' | 'unknown';

export function kindOf(axis: string | undefined, time: number | null, row: Pick<RunRow, 'state' | 'step' | 'time' | 'detail'> | null): RunKind {
  if (axis === 'time' || (time !== null && simulatedTime(time, row?.detail?.steady ?? null) !== null)) return 'time';
  return row !== null && timeNote({ ...row, time: row.time ?? 0 }) === 'none, steady' ? 'steady' : 'unknown';
}

/** What a window says of the time of one run: the same in every window. */
export interface SimTime {
  readonly kind: RunKind;
  readonly unit: TimeUnit;
  readonly end: RunEnd;
  readonly row: RunRow | null;
}

/** `time`: the latest one that the window itself knows of. */
export function simTime(project: ProjectView | null, run: string | undefined, axis: string | undefined, time: number | null): SimTime {
  const row = project === null || run === undefined ? null : (runRows(project.runs.items.filter((r) => r.id === run), project.runDetails, project.runDetailErrors)[0] ?? null);
  const end = (run === undefined ? undefined : project?.sceneWindows?.ends?.[run]) ?? {};
  return { kind: kindOf(axis, time, row), unit: unitOf(end.time ?? Math.max(row?.time ?? 0, time ?? 0)), end, row };
}

export interface TimeWords {
  readonly main: string;
  /** The end, when the case has one. */
  readonly of: string | null;
  readonly beside: string;
}

export function timeWords({ kind, unit, end }: Pick<SimTime, 'kind' | 'unit' | 'end'>, time: number, step: number): TimeWords {
  const n = fmtCount(step);
  if (kind === 'time') return { main: inUnit(time, unit), of: end.time !== undefined ? `of ${inUnit(end.time, unit)}` : null, beside: `step ${n}` };
  if (kind === 'steady') return { main: `steady, iteration ${n}`, of: end.iterations !== undefined && !end.sooner ? `of ${fmtCount(end.iterations)}` : null, beside: 'no time passes in it' };
  return { main: `step ${n}`, of: null, beside: 'not known whether time passes in it' };
}

/** A stored moment in few words. */
export const momentWords = (s: Pick<SimTime, 'kind' | 'unit'>, m: { readonly time?: number; readonly step?: number }): string =>
  m.time !== undefined && (s.kind === 'time' || m.step === undefined) ? inUnit(m.time, s.unit) : `${s.kind === 'steady' ? 'iteration' : 'step'} ${fmtCount(m.step ?? 0)}`;

/** The least a pace is worked out from, and the most it looks back. */
const FEWEST = 3;
const LEAST_MS = 10_000;
const BACK_MS = 300_000;

/** The simulated seconds that a second brings, from the times of a run's status as they come while it computes. */
export class Pace {
  private run: string | undefined;
  private notes: { readonly time: number; readonly at: number }[] = [];

  /** The run's status as read: its simulated time and when the runner wrote it, ms. */
  take(run: string | undefined, state: string | undefined, time: number | null, at: number): void {
    const last = this.notes.at(-1);
    if (run !== this.run || state !== 'running' || time === null || !Number.isFinite(at) || (last && time < last.time)) this.notes = [];
    this.run = run;
    if (state !== 'running' || time === null || !Number.isFinite(at)) return;
    if (this.notes.length > 0 && at <= last!.at) return;
    this.notes.push({ time, at });
    while (at - this.notes[0]!.at > BACK_MS) this.notes.shift();
  }

  get perSecond(): number | null {
    const [first, last] = [this.notes[0], this.notes.at(-1)];
    if (!first || !last || last.at - first.at < LEAST_MS || new Set(this.notes.map((n) => n.time)).size < FEWEST) return null;
    return ((last.time - first.time) / (last.at - first.at)) * 1e3;
  }
}

/** A duration in words, as the engine's sentence of a chart has it. */
export function spanWords(s: number): string {
  const whole = Math.round(s);
  if (s < 10) return `${Math.round(s * 10) / 10} s`;
  if (whole < 60) return `${whole} s`;
  if (whole < 3600) return `${Math.floor(whole / 60)} min ${whole % 60} s`;
  return `${Math.floor(whole / 3600)} h ${Math.floor((whole % 3600) / 60)} min`;
}

/** The seconds left at `perSecond`; null without an end, or when the run may stop before it. */
export const leftOf = (end: RunEnd, time: number, perSecond: number): number | null => (end.time === undefined || end.sooner || !(perSecond > 0) ? null : Math.max(0, end.time - time) / perSecond);

export function paceWords(perSecond: number, unit: TimeUnit, left: number | null): string {
  return `about ${inUnit(perSecond * 60, unit)} a minute${left === null ? '' : `, about ${spanWords(left)} left`}`;
}

/** The seconds that a person typed, in `unit` where they name none; null for what is no time. */
export function typedTime(text: string, unit: TimeUnit): number | null {
  const m = /^\s*(\d+(?:[.,]\d*)?|[.,]\d+)(e[+-]?\d+)?\s*(s|ms|us|µs|μs)?\s*$/i.exec(text);
  if (!m) return null;
  const name = (m[3] ?? unit.name).toLowerCase();
  const per = name === 's' ? 1 : name === 'ms' ? 1e3 : 1e6;
  const v = Number(m[1]!.replace(',', '.') + (m[2] ?? '')) / per;
  return Number.isFinite(v) ? v : null;
}

/** The snapshot nearest to `t`, the first of two equally near; -1 when there is none. */
export function nearestTo(times: readonly number[], t: number): number {
  let best = -1;
  times.forEach((x, i) => {
    if (best < 0 || Math.abs(x - t) < Math.abs(times[best]! - t)) best = i;
  });
  return best;
}
