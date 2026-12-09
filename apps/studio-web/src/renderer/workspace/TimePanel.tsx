// The time panel of the run workspace (DESIGN.md Run bands, the signature, and Layout: 200px row labels, the
// shared axis, a 380px monitor): every run of the project as one 20px band on one axis of iterations, the selected
// run's residual plot under the bands on the same axis, and one deep ink scrubber line with its own 18px flag lane
// that crosses bands, plot and axis. Moving the line (pointer, arrow keys, Page Up and Down, Home and End, the transport
// buttons, Play, Follow live) moves the field, the residual cursor, the monitor readout and the snapshot counter
// together, directly and with no easing: they all read the same stop.
import { useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode, type RefObject } from 'react';
import type { RunSeries } from '../../shared/run.js';
import { fmt, fmtResidual, Swatch } from '../plots/parts.js';
import { PlotFrame } from '../plots/PlotFrame.js';
import type { Axis } from '../plots/range.js';
import { SeriesData } from '../plots/series.js';
import { MONITOR_STYLE, residualOrder, residualStyles, type LineStyle } from '../plots/style.js';
import { caseName, type RunRow } from '../runs/model.js';
import { Menu, MenuItem, MenuTrigger, Popover } from 'react-aria-components';
import { IconButton, Quiet, Select, StatePictogram, Toggle } from '../ui/index.js';
import { Icon } from '../ui/Pictogram.js';
import { IconToggle } from '../ui/IconToggle.js';
import { useCommandHandlers } from '../commands/host.js';
import '../plots/plots.css';
import type { NumberSource } from '../../shared/provenance.js';
import { Provenance, Traced, counterValue, openMember, seriesValue, type StopFacts } from '../provenance/index.js';
import { PLAY_SPEEDS, counterText, flagText, fraction, labelAfter, nearestPosition, speedText, speedWords, valueText, type Band, type Position, type PlaySpeed } from './model.js';

/** The value of one series at the line's step. */
export type CursorValue =
  | { readonly kind: 'value'; readonly value: number; readonly step: number }
  | { readonly kind: 'none'; readonly step: number }
  | { readonly kind: 'reading'; readonly step: number }
  | { readonly kind: 'error'; readonly step: number; readonly message: string };

interface TimePanelProps {
  readonly rows: readonly RunRow[];
  readonly bands: readonly Band[];
  readonly axis: Axis;
  readonly row: RunRow;
  readonly onSelect: (id: string) => void;
  readonly positions: readonly Position[];
  readonly index: number;
  readonly onMove: (index: number) => void;
  readonly series: RunSeries | null;
  readonly seriesError: string | null;
  readonly version: number;
  readonly cursor: ReadonlyMap<string, CursorValue>;
  readonly running: boolean;
  readonly follow: boolean;
  readonly onFollow: (on: boolean) => void;
  readonly playing: boolean;
  readonly onPlay: (on: boolean) => void;
  /** Play's speed (1 is one snapshot a second), remembered per run by the workspace. */
  readonly speed?: PlaySpeed;
  readonly onSpeed?: (speed: PlaySpeed) => void;
  /** The compared run, whose residual and monitor lines are drawn over the selected run's. */
  readonly compare?: { readonly row: RunRow; readonly series: RunSeries | null; readonly version: number; readonly cursor: ReadonlyMap<string, CursorValue> } | null;
}

/** A compared run's line: the same dashes as the selected run's (one per equation), thinner and in ink-2. */
const comparedStyle = (s: LineStyle): LineStyle => ({ role: 'text-2', width: 1, dash: s.dash });
/** The key of a compared run's series in a plot's map. */
const comparedKey = (run: string, name: string): string => `${run} · ${name}`;

const runName = (r: RunRow): string => caseName(r.case) || r.id;

const pct = (f: number): string => `${(Math.max(0, Math.min(1, f)) * 100).toFixed(4)}%`;

/** The series of one kind as the plots hold them, rebuilt when the run's histories are read again. */
export function useSeriesMap(series: RunSeries | null, version: number, pick: (names: string[]) => Map<string, LineStyle>, kind: 'residual' | 'monitor', only?: string | null) {
  return useMemo(() => {
    const out = new Map<string, { data: SeriesData; style: LineStyle }>();
    if (!series) return out;
    const entries = series.series.filter((s) => (kind === 'residual' ? s.kind === 'residual' : s.kind !== 'residual') && (only === undefined || s.name === only));
    const styles = pick(entries.map((e) => e.name));
    for (const name of kind === 'residual' ? residualOrder(entries.map((e) => e.name)) : entries.map((e) => e.name)) {
      const e = entries.find((x) => x.name === name);
      const style = styles.get(name);
      if (!e || !style) continue;
      const d = new SeriesData(e.name, e.unit ?? '', Math.max(4, e.x.length));
      d.replace(e.unit ?? '', e.x, e.y);
      out.set(name, { data: d, style });
    }
    return out;
    // `version` is raised on every read of the run's histories
  }, [series, version, kind, only]);
}

function valueOf(v: CursorValue | undefined, format: (x: number) => string): string {
  if (!v) return 'no series';
  switch (v.kind) {
    case 'value':
      return format(v.value);
    case 'none':
      return 'no sample here';
    case 'reading':
      return 'reading…';
    case 'error':
      return 'not read';
  }
}

type Lines = Map<string, { data: SeriesData; style: LineStyle }>;

/** The stop every number of the panel belongs to, for its provenance. */
const stopOf = (positions: readonly Position[], index: number): StopFacts | null => {
  const position = positions[index];
  return position ? { ...position, of: positions.length } : null;
};

/** The provenance of a series' value at the line: its run's series, file and unit; words (no sample, reading) have none. */
function valueSource(run: string, series: RunSeries | null, stop: StopFacts | null, n: string, v: CursorValue | undefined, shown: string, kind: 'residual' | 'monitor' | 'other'): NumberSource | null {
  if (v?.kind !== 'value') return null;
  const e = series?.series.find((x) => x.name === n);
  return seriesValue({ run, name: n, kind, shown, value: v.value, stop, step: v.step, unit: e?.unit ?? null, unitsNote: series?.unitsNote ?? null });
}

/** The compared run's residual at the line: its own series, file and unit; the line's snapshot is the selected run's. */
function comparedSource(compare: Compare, n: string, v: CursorValue | undefined): NumberSource | null {
  const s = valueSource(compare.row.id, compare.series, null, n, v, valueOf(v, fmtResidual), 'residual');
  return s ? { ...s, snapshot: { none: 'none: a residual sample of the compared run at the line (the line’s snapshot is the selected run’s)' } } : null;
}
type Compare = NonNullable<TimePanelProps['compare']>;

const monitorStyles = (n: string[]) => new Map(n.map((k) => [k, MONITOR_STYLE]));

/** `own` with the compared run's lines of `other` drawn over it. */
function withCompared(own: Lines, other: Lines, compare: Compare | null): Lines {
  if (!compare || other.size === 0) return own;
  const out = new Map(own);
  for (const [n, e] of other) out.set(comparedKey(compare.row.id, n), { data: e.data, style: comparedStyle(e.style) });
  return out;
}

/** The monitor column's state: the series chosen (per run), its lines with the compared run's, and its log scale. */
function useMonitor(series: RunSeries | null, version: number, row: RunRow, compare: Compare | null) {
  const monitorNames = useMemo(() => (series ? series.series.filter((s) => s.kind !== 'residual').map((s) => s.name) : []), [series]);
  const [monitorChoice, setMonitorChoice] = useState<{ run: string; name: string } | null>(null);
  const monitor = monitorChoice && monitorChoice.run === row.id && monitorNames.includes(monitorChoice.name) ? monitorChoice.name : (monitorNames[0] ?? null);
  const monitorSeries = useSeriesMap(series, version, monitorStyles, 'monitor', monitor);
  const entry = series?.series.find((s) => s.name === monitor) ?? null;
  // The monitor plot on a log scale (the egui Studio's linear/log switch); values not above zero are not drawn
  // there, and how many is said
  const [log, setLog] = useState(false);
  const notPositive = useMemo(() => (entry ? entry.y.filter((v) => !(v > 0)).length : 0), [entry]);
  useCommandHandlers({
    'plots.monitor_log': {
      unavailable: () => (entry ? null : 'The run shows no monitor plot: its case records no monitor besides its residuals.'),
      run: () => setLog((v) => !v),
    },
  });
  const comparedMonitor = useSeriesMap(compare?.series ?? null, compare?.version ?? 0, monitorStyles, 'monitor', monitor ?? '');
  const lines = useMemo(() => withCompared(monitorSeries, comparedMonitor, compare), [monitorSeries, comparedMonitor, compare?.row.id]);
  return { names: monitorNames, monitor, choose: (name: string) => setMonitorChoice({ run: row.id, name }), entry, log, setLog, notPositive, lines };
}

export function TimePanel(props: TimePanelProps) {
  const { rows, bands, axis, row, onSelect, positions, index, series, version, running, compare = null } = props;
  const name = caseName(row.case) || row.id;
  const bandsRef = useRef<HTMLDivElement>(null);
  const residuals = useSeriesMap(series, version, residualStyles, 'residual');
  const monitor = useMonitor(series, version, row, compare);
  // The compared run's residuals, and its line of the same monitor, over the selected run's
  const comparedResiduals = useSeriesMap(compare?.series ?? null, compare?.version ?? 0, residualStyles, 'residual');
  const residualLines = useMemo(() => withCompared(residuals, comparedResiduals, compare), [residuals, comparedResiduals, compare?.row.id]);
  const plotVersion = version * 1000 + (compare?.version ?? 0);

  return (
    <section className="tp" onClick={openMember} aria-label={`Time of ${name}`}>
      <div className="tp-main">
        <div className="tp-head">
          {/* The bands say what they are by their place; the words are for readers */}
          <h2 className="tp-title sr-only">Run bands</h2>
          <Quiet>one band per run on a shared axis of iterations · move the line to move field, residuals and monitor together</Quiet>
        </div>
        <div className="tp-body">
          <div className="tp-lane" aria-hidden="true" />
          <BandRows rows={rows} bands={bands} axis={axis} row={row} compare={compare} comparedKeys={compare ? [...comparedResiduals.keys()].map((n) => `tp-compared-${n}`).join(' ') : undefined} onSelect={onSelect} bandsRef={bandsRef} />
          <ResidualSection {...props} name={name} residuals={residuals} comparedResiduals={comparedResiduals} residualLines={residualLines} plotVersion={plotVersion} />
          <Scrubber name={name} axis={axis} positions={positions} index={index} onMove={props.onMove} running={running} bandsRef={bandsRef} />
        </div>
      </div>
      <MonitorColumn {...props} name={name} monitor={monitor} plotVersion={plotVersion} />
    </section>
  );
}

function ResidualSection(props: TimePanelProps & { name: string; residuals: Lines; comparedResiduals: Lines; residualLines: Lines; plotVersion: number }) {
  const { name, residuals, comparedResiduals, residualLines, plotVersion, axis, bands, row, series, running, compare = null } = props;
  const position = props.positions[props.index] ?? null;
  const comparedName = compare ? runName(compare.row) : '';
  const ownEnd = bands.find((b) => b.id === row.id)?.end ?? 0;
  return (
    <div className="tp-resid">
      <div className="tp-resid-label">
        <span className="tp-resid-title">
          Residuals · <b data-words="data">{name}</b>
          {compare && (
            <span className="tp-resid-compared" data-words="data">
              {' '}
              · {comparedName}
            </span>
          )}
        </span>
        <Quiet>{position ? ` at it ${position.step}, log scale` : ' log scale'}</Quiet>
        <CursorValues
          label={`Residuals of ${name} at the line`}
          className="tp-resid-values"
          lines={residuals}
          cursor={props.cursor}
          source={(n, v) => valueSource(row.id, series, stopOf(props.positions, props.index), n, v, valueOf(v, fmtResidual), 'residual')}
        />
        {compare && (
          <CursorValues
            label={`Residuals of ${comparedName} at the line`}
            className="tp-resid-compare"
            run={compare.row.id}
            lines={comparedResiduals}
            cursor={compare.cursor}
            styleOf={comparedStyle}
            // the compared run's residuals have no tab stop; its band's name opens them by Ctrl+I
            source={(n, v) => comparedSource(compare, n, v)}
            traced="tp-compared-"
          />
        )}
      </div>
      <div className="tp-resid-plot">
        {residuals.size > 0 ? (
          <PlotFrame series={residualLines} version={plotVersion} log xCaption="iteration" height={56} xAxis={axis} cursor={position?.step ?? null} />
        ) : (
          <NoResiduals name={name} row={row} seriesError={props.seriesError} read={series !== null} />
        )}
        {running && ownEnd < axis.hi && residuals.size > 0 && (
          <div className="tp-veil" style={{ left: `calc(var(--tp-x0) + (100% - var(--tp-x0) - var(--tp-x1)) * ${fraction(ownEnd, axis)})` }} aria-hidden="true">
            <span>not computed yet</span>
          </div>
        )}
      </div>
    </div>
  );
}

function NoResiduals({ name, row, seriesError, read }: { name: string; row: RunRow; seriesError: string | null; read: boolean }) {
  const words = seriesError
    ? `The residuals of ${name} could not be read: ${seriesError}`
    : row.state === 'queued'
      ? `No residuals: ${name} has not started.`
      : read
        ? `No residuals: ${name} recorded none${row.state === 'failed' ? ' before it failed' : ' yet'}.`
        : `Reading the residuals of ${name}…`;
  return (
    <p className="tp-empty" role="status" data-words={seriesError || row.state === 'failed' ? 'exception' : 'chrome'}>
      <StatePictogram state={row.state === 'failed' ? 'failed' : 'queued'} />
      {words}
    </p>
  );
}

/** The value of each line at the scrubber's step. */
function CursorValues(p: {
  label: string;
  className: string;
  run?: string;
  lines: Lines;
  cursor: ReadonlyMap<string, CursorValue>;
  styleOf?: (s: LineStyle) => LineStyle;
  source: (n: string, v: CursorValue | undefined) => NumberSource | null;
  /** The key prefix of a value without a tab stop of its own (a compared run's residual). */
  traced?: string;
}) {
  return (
    <ul className={p.className} aria-label={p.label} data-run={p.run} data-words="data">
      {[...p.lines].map(([n, { style }]) => {
        const v = p.cursor.get(n);
        return (
          <li key={n} data-name={n} data-step={v?.step} data-value={v?.kind === 'value' ? String(v.value) : undefined}>
            <Swatch style={p.styleOf ? p.styleOf(style) : style} />
            <span className="tp-resid-name">{n}</span>
            <span className="tp-resid-value">
              <ProvenanceOr source={p.source(n, v)} traced={p.traced === undefined ? undefined : `${p.traced}${n}`}>
                {valueOf(v, fmtResidual)}
              </ProvenanceOr>
            </span>
          </li>
        );
      })}
    </ul>
  );
}

/**
 * The band names select a run from the keyboard too: one Tab stop (the last one focused, else the selected run's
 * name), the Up and Down arrows, Home and End move between them, Enter or Space selects (ARIA's toolbar pattern).
 */
function BandRows(p: { rows: readonly RunRow[]; bands: readonly Band[]; axis: Axis; row: RunRow; compare: Compare | null; comparedKeys: string | undefined; onSelect: (id: string) => void; bandsRef: RefObject<HTMLDivElement | null> }) {
  const { bands, bandsRef } = p;
  const [bandFocus, setBandFocus] = useState<string | null>(null);
  const bandStop = bandFocus !== null && bands.some((b) => b.id === bandFocus) ? bandFocus : p.row.id;
  const onBandKey = (e: KeyboardEvent<HTMLDivElement>) => {
    const names = Array.from(bandsRef.current?.querySelectorAll<HTMLButtonElement>('.tp-band-name') ?? []);
    const at = names.findIndex((n) => n === document.activeElement);
    if (at < 0) return;
    const to: Record<string, number> = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: names.length - 1 };
    const k = to[e.key];
    if (k === undefined || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    names[Math.max(0, Math.min(names.length - 1, k))]?.focus();
  };
  return (
    <div className="tp-bands" ref={bandsRef} role="toolbar" aria-orientation="vertical" aria-label={`Run bands of ${p.rows.length} runs`} onKeyDown={onBandKey}>
      {bands.map((b, i) => {
        const r = p.rows.find((x) => x.id === b.id);
        return r ? (
          <BandRow key={b.id} band={b} i={i} run={r} axis={p.axis} selected={b.id === p.row.id} compared={b.id === p.compare?.row.id} comparedKeys={p.comparedKeys} tabStop={b.id === bandStop} onSelect={p.onSelect} onFocus={setBandFocus} />
        ) : null;
      })}
    </div>
  );
}

function BandRow(p: { band: Band; i: number; run: RunRow; axis: Axis; selected: boolean; compared: boolean; comparedKeys: string | undefined; tabStop: boolean; onSelect: (id: string) => void; onFocus: (id: string) => void }) {
  const { band: b, run: r, selected } = p;
  return (
    <div className={`tp-band-row${selected ? ' tp-band-row--selected' : ''}${p.compared ? ' tp-band-row--compared' : ''}`} data-run={b.id} data-state={r.state}>
      <button
        type="button"
        className="tp-band-name"
        tabIndex={p.tabStop ? 0 : -1}
        aria-current={selected ? 'true' : undefined}
        aria-label={`${caseName(r.case) || b.id}, run ${b.id}`}
        onClick={() => p.onSelect(b.id)}
        onFocus={() => p.onFocus(b.id)}
        title={`${caseName(r.case)} · ${b.id}`}
        data-words="data"
        data-band={b.id}
        data-provenance={p.compared ? p.comparedKeys : undefined}
      >
        {caseName(r.case) || b.id}
      </button>
      <div className={`tp-band${selected || p.compared ? '' : ' tp-band--faded'}`}>
        <div className="tp-track">
          {b.segments.map((s, k) => (
            <span key={`${s.kind}-${k}`} className={`tp-seg tp-seg--${s.kind}${s.cap ? ' tp-seg--cap' : ''}`} data-kind={s.kind} style={segmentStyle(s, p.axis, p.i)} />
          ))}
          <BandEnd band={b} axis={p.axis} />
        </div>
      </div>
    </div>
  );
}

function segmentStyle(s: Band['segments'][number], axis: Axis, i: number) {
  const animationDelay = `calc(var(--motion-band-stagger) * ${i})`;
  return s.cap
    ? { left: `max(0px, calc(${pct(fraction(s.to, axis))} - var(--tp-cap)))`, animationDelay }
    : { left: pct(fraction(s.from, axis)), width: pct(fraction(s.to, axis) - fraction(s.from, axis)), animationDelay };
}

/**
 * A band's end. The live segment is orange and ends in an ink edge; "live" is the end's description and in its tooltip
 * (its name stays the state and where the band ends).
 */
function BandEnd({ band: b, axis }: { band: Band; axis: Axis }) {
  const live = b.segments.some((s) => s.kind === 'live');
  const after = labelAfter(b.end, axis);
  const exception = b.state === 'failed' || b.state === 'cancelled';
  return (
    <span
      className={`tp-end tp-end--${b.state ?? 'other'} ${after ? 'tp-end--after' : 'tp-end--inside'}`}
      data-words={exception ? 'exception' : 'data'}
      role="img"
      aria-label={b.label}
      aria-description={live ? 'live' : undefined}
      title={live ? `${b.label} · live` : b.label}
      data-live={live ? '' : undefined}
      style={after ? { left: `calc(${pct(fraction(b.end, axis))} + var(--space-sm))` } : { right: `calc(${pct(1 - fraction(b.end, axis))} + var(--space-md))` }}
    >
      {b.state && <StatePictogram state={b.state} size={12} />}
      {/* A normal end shows its pictogram and where it ended; the state word is its name and tooltip */}
      {exception || !b.label.includes(' · ') ? b.label : b.label.slice(b.label.indexOf(' · ') + 3)}
    </span>
  );
}

function MonitorColumn(p: TimePanelProps & { name: string; monitor: ReturnType<typeof useMonitor>; plotVersion: number }) {
  const { monitor: m, row, positions, index } = p;
  const position = positions[index] ?? null;
  return (
    <div className="tp-monitor">
      <div className="tp-head">
        <h2 className="tp-title">Monitor</h2>
        {m.names.length > 1 ? (
          <Select aria-label="Monitor series" valueWords="data" className="tp-monitor-select" options={m.names.map((n) => ({ id: n, label: n }))} selected={m.monitor} onChange={m.choose} />
        ) : (
          <small data-words="data">{m.monitor ?? p.name}</small>
        )}
        {m.entry && <IconToggle icon="log-scale" label="Monitor on a log scale" isSelected={m.log} onChange={m.setLog} className="tp-monitor-log" />}
      </div>
      {m.monitor !== null && m.entry ? (
        <MonitorReadout
          name={m.monitor}
          entry={m.entry}
          m={m}
          cursor={p.cursor}
          step={position?.step ?? null}
          plotVersion={p.plotVersion}
          source={(n, v, shown) => valueSource(row.id, p.series, stopOf(positions, index), n, v, shown, m.entry?.kind ?? 'other')}
        />
      ) : (
        <p className="tp-empty tp-empty--monitor" role="status">
          <StatePictogram state={row.state === 'failed' ? 'failed' : 'queued'} />
          {p.series ? `No monitor values: the case of ${p.name} records no monitor besides its residuals.` : `Reading the monitors of ${p.name}…`}
        </p>
      )}
      <Transport {...p} />
      <output className="tp-counter" data-step={position?.step} data-snapshot={position?.snapshot ?? undefined} aria-live="off" data-words="data">
        <Counter row={row} positions={positions} index={index} running={p.running} />
      </output>
    </div>
  );
}

function MonitorReadout(p: {
  name: string;
  entry: RunSeries['series'][number];
  m: ReturnType<typeof useMonitor>;
  cursor: ReadonlyMap<string, CursorValue>;
  step: number | null;
  plotVersion: number;
  source: (n: string, v: CursorValue | undefined, shown: string) => NumberSource | null;
}) {
  const { name, entry, m } = p;
  const v = p.cursor.get(name);
  return (
    <>
      <div className="tp-readout">
        <small>
          <span data-words="data">{entry.unit ? `${name}, ${entry.unit}` : name}</span>
          {entry.unit ? '' : <span data-words="exception">, no unit given</span>}
          <Quiet>{p.step !== null ? ` · at it ${p.step}` : ''}</Quiet>
        </small>
        <output data-words="data" className="tp-readout-value" data-name={name} data-step={v?.step} data-value={v?.kind === 'value' ? String(v.value) : undefined}>
          <ProvenanceOr source={p.source(name, v, valueOf(v, fmt))}>{valueOf(v, fmt)}</ProvenanceOr>
        </output>
      </div>
      <div className="tp-monitor-plot">
        <PlotFrame series={m.lines} version={p.plotVersion} log={m.log} xCaption="iteration" height={36} cursor={p.step} />
      </div>
      {m.log && m.notPositive > 0 && (
        <p className="tp-monitor-skipped" data-words="exception" data-skipped={m.notPositive}>
          {`${m.notPositive} of ${entry.y.length} values are not above zero and are not drawn on a log scale.`}
        </p>
      )}
    </>
  );
}

/** The snapshot counter, with its provenance when the line is at a stop. */
function Counter({ row, positions, index, running }: { row: RunRow; positions: readonly Position[]; index: number; running: boolean }) {
  const stop = stopOf(positions, index);
  const text = counterText(index, positions, running);
  if (!stop) return <>{text}</>;
  return (
    <Provenance pkey="tp-counter" subject={{ kind: 'number', source: counterValue({ run: row.id, shown: text, stop }) }}>
      {text}
    </Provenance>
  );
}

/**
 * A value with its provenance when it is one; words (no sample, reading) stay plain. `traced`: the key of a value
 * without a tab stop of its own (a compared run's residual).
 */
function ProvenanceOr({ source, traced, children }: { source: NumberSource | null; traced?: string | undefined; children: ReactNode }) {
  if (!source) return <>{children}</>;
  if (traced !== undefined) {
    return (
      <Traced pkey={traced} subject={{ kind: 'number', source }}>
        {children}
      </Traced>
    );
  }
  return <Provenance subject={{ kind: 'number', source }}>{children}</Provenance>;
}

/** First, previous, Play, next, Play's speed and Follow live. */
function Transport({ positions, index, onMove, playing, onPlay, speed = 1, onSpeed, running, follow, onFollow }: TimePanelProps) {
  const last = positions.length - 1;
  return (
    <div className="tp-transport" role="group" aria-label="Snapshots">
      <IconButton label="First snapshot" icon="first" isDisabled={last < 0 || index === 0} onPress={() => onMove(0)} />
      <IconButton label="Previous snapshot" icon="back" isDisabled={last < 0 || index === 0} onPress={() => onMove(index - 1)} />
      <IconButton variant="primary" icon={playing ? 'pause' : 'play'} label={playing ? 'Pause' : 'Play'} isDisabled={last < 1 || (!playing && index >= last)} onPress={() => onPlay(!playing)} />
      <IconButton label="Next snapshot" icon="forward" isDisabled={last < 0 || index >= last} onPress={() => onMove(index + 1)} />
      {onSpeed && <SpeedMenu speed={speed} onSpeed={onSpeed} />}
      {running && (
        <Toggle isSelected={follow} onChange={onFollow} className="tp-follow">
          Follow live
        </Toggle>
      )}
    </div>
  );
}

/** Play's speed, a pictogram whose name and tooltip say the speed. */
function SpeedMenu({ speed, onSpeed }: { speed: PlaySpeed; onSpeed: (s: PlaySpeed) => void }) {
  return (
    <MenuTrigger>
      <IconButton label={speedWords(speed)} icon="speed" className="tp-speed" data-speed={speed} />
      <Popover className="ui-popover" offset={2} placement="top start">
        <Menu
          className="ui-listbox"
          aria-label="Play speed"
          selectionMode="single"
          selectedKeys={[String(speed)]}
          onAction={(k) => {
            const s = PLAY_SPEEDS.find((x) => String(x) === String(k));
            if (s !== undefined) onSpeed(s);
          }}
        >
          {PLAY_SPEEDS.map((s) => (
            <MenuItem key={s} id={String(s)} textValue={speedText(s)} className="ui-option" data-speed={s}>
              {({ isSelected }) => (
                <>
                  <span className="ui-option-label">{speedText(s)}</span>
                  {isSelected && <Icon name="check" className="ui-option-check" />}
                </>
              )}
            </MenuItem>
          ))}
        </Menu>
      </Popover>
    </MenuTrigger>
  );
}

/**
 * The scrubber: one line over the bands, the plot and the axis, with its flag in its own lane. A slider to assistive
 * technology (its value in words); the arrow keys move one stop, Page Up and Down ten, Home and End to the ends.
 */
function Scrubber({
  name,
  axis,
  positions,
  index,
  onMove,
  running,
  bandsRef,
}: {
  name: string;
  axis: Axis;
  positions: readonly Position[];
  index: number;
  onMove: (i: number) => void;
  running: boolean;
  bandsRef: RefObject<HTMLDivElement | null>;
}) {
  const [dragging, setDragging] = useState(false);
  const last = positions.length - 1;
  const p = positions[index] ?? null;
  const f = p ? fraction(p.step, axis) : 0;
  const at = (e: PointerEvent<HTMLDivElement>): number => {
    const r = e.currentTarget.getBoundingClientRect();
    const step = axis.lo + ((e.clientX - r.left) / Math.max(1, r.width)) * (axis.hi - axis.lo);
    return nearestPosition(positions, step);
  };
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (last < 0) return;
    const to: Record<string, number> = { ArrowRight: index + 1, ArrowUp: index + 1, ArrowLeft: index - 1, ArrowDown: index - 1, PageUp: index + 10, PageDown: index - 10, Home: 0, End: last };
    const k = to[e.key];
    if (k === undefined) return;
    e.preventDefault();
    onMove(k);
  };
  return (
    <div
      className={`tp-scrubber${dragging ? ' tp-scrubber--dragging' : ''}`}
      role="slider"
      tabIndex={0}
      aria-label={`Time of ${name}`}
      aria-orientation="horizontal"
      aria-valuemin={0}
      aria-valuemax={Math.max(0, last)}
      aria-valuenow={last < 0 ? 0 : index}
      aria-valuetext={valueText(index, positions, running)}
      aria-disabled={last < 0 ? true : undefined}
      data-step={p?.step}
      data-snapshot={p?.snapshot ?? undefined}
      data-provenance="tp-counter"
      onKeyDown={onKeyDown}
      onPointerDown={(e) => {
        if (last < 0 || e.button !== 0) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        setDragging(true);
        onMove(at(e));
      }}
      onPointerMove={(e) => {
        if (dragging) onMove(at(e));
      }}
      onPointerUp={() => setDragging(false)}
      onPointerCancel={() => setDragging(false)}
      onWheel={(e) => {
        if (bandsRef.current) bandsRef.current.scrollTop += e.deltaY;
      }}
    >
      {p && (
        <span className="tp-line" style={{ left: pct(f) }}>
          <span className={`tp-flag${f < 0.18 ? ' tp-flag--right' : ''}`} data-words="data">
            {flagText(p)}
          </span>
        </span>
      )}
    </div>
  );
}
