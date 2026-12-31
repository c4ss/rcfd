// F-1532 (ADR 1637 D7, D8): the window of a chart, which shows a run while it computes: the state in a sentence, what is
// unusual, and the plots over one axis with their limits. It draws what the project state brings and knows nothing of
// residuals, so that a chart of something else is the same page. The part of the axis shown is the person's.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { ProjectView } from '../../shared/project.js';
import type { Chart, ChartPlot, ChartSeries, SceneWindow } from '../../shared/windows.js';
import { fmtGlance } from '../../shared/glance.js';
import '../plots/plots.css';
import { PLOT_INSET } from '../plots/linePlot.js';
import { Swatch, xCaptionOf } from '../plots/parts.js';
import { PlotFrame } from '../plots/PlotFrame.js';
import type { Axis } from '../plots/range.js';
import { chartValue, Provenance } from '../provenance/index.js';
import { IconButton } from '../ui/index.js';
import { SlotException, SlotGlance, SlotUnit, SlotValue } from '../ui/slots.js';
import { ChartLines, wholeOf, type DrawnPlot } from './charts.js';
import { FollowClaude, StopRun, TakenBack, useShown } from './Clock.js';
import { usePin } from './Probe.js';
import { paceWords, simTime, type TimeUnit } from './simtime.js';
import { TimeNow } from './TimeNow.js';
import { axisOf, onKey, select, zoomAbout, type Range } from './zoom.js';
import './scene.css';

/** What stands above and under a drawing: its name, the ticks, the caption and the legend (px). */
const AROUND = 112;

interface Zoom {
  readonly range: Range | null;
  readonly whole: Range | null;
  readonly put: (f: (now: Range | null, whole: Range) => Range | null) => void;
}

/** A plot that the wheel, a drag and the keys zoom. */
function Zoomed({ name, zoom, children }: { readonly name: string; readonly zoom: Zoom; readonly children: React.ReactNode }) {
  const box = useRef<HTMLDivElement>(null);
  const [band, setBand] = useState<{ from: number; to: number } | null>(null);
  const put = useRef(zoom.put);
  put.current = zoom.put;

  /** The place of the axis under the pointer, by the range that is drawn. */
  const at = (clientX: number): { x: number; px: number; left: number } | null => {
    const area = box.current?.querySelector('.plot-area')?.getBoundingClientRect();
    const [lo, hi] = (box.current?.querySelector<HTMLElement>('.plot-frame')?.dataset['range'] ?? '').split(' ').map(Number);
    if (!area || lo === undefined || hi === undefined || !(lo < hi)) return null;
    const width = area.width - PLOT_INSET.left - PLOT_INSET.right;
    const px = Math.min(Math.max(clientX - area.left - PLOT_INSET.left, 0), width);
    return { x: lo + ((hi - lo) * px) / width, px: px + PLOT_INSET.left + area.left - box.current!.getBoundingClientRect().left, left: area.left };
  };

  // the wheel is the plot's, not the page's, so its listener must be able to say so
  useEffect(() => {
    const el = box.current!;
    const wheel = (e: WheelEvent) => {
      if (!(e.target as Element).closest('.plot-area')) return;
      e.preventDefault();
      const p = at(e.clientX);
      if (p) put.current((now, whole) => zoomAbout(now, whole, p.x, Math.exp(Math.sign(e.deltaY) * Math.min(Math.abs(e.deltaY), 100) * 0.003)));
    };
    el.addEventListener('wheel', wheel, { passive: false });
    return () => el.removeEventListener('wheel', wheel);
  }, []);

  const start = useRef<{ x: number; px: number } | null>(null);
  return (
    <div
      ref={box}
      className="sc-zoom"
      role="group"
      tabIndex={0}
      aria-label={`${name}: plus and minus zoom, the arrows move, 0 shows all`}
      onKeyDown={(e) => {
        if (e.ctrlKey || e.metaKey || e.altKey || e.target !== e.currentTarget || !zoom.whole || onKey(e.key, zoom.range, zoom.whole) === undefined) return;
        e.preventDefault();
        zoom.put((now, whole) => onKey(e.key, now, whole) ?? null);
      }}
      onPointerDown={(e) => {
        const p = e.button === 0 && (e.target as Element).closest('.plot-area') ? at(e.clientX) : null;
        if (!p) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        start.current = p;
      }}
      onPointerMove={(e) => {
        const p = start.current && at(e.clientX);
        if (p) setBand({ from: Math.min(start.current!.px, p.px), to: Math.max(start.current!.px, p.px) });
      }}
      onPointerUp={(e) => {
        const from = start.current;
        const p = from && at(e.clientX);
        start.current = null;
        setBand(null);
        // a click is no drag
        if (from && p && Math.abs(p.px - from.px) >= 4) zoom.put((now, whole) => select(now, whole, from.x, p.x));
      }}
      onPointerCancel={() => {
        start.current = null;
        setBand(null);
      }}
    >
      {children}
      {band && <i className="sc-band" aria-hidden="true" style={{ left: band.from, width: band.to - band.from }} />}
    </div>
  );
}

function Value({ chart, plot, series }: { readonly chart: Chart; readonly plot: ChartPlot; readonly series: ChartSeries }) {
  if (series.value === null) return <SlotValue value={Number.NaN} />;
  return (
    <Provenance
      subject={{
        kind: 'number',
        source: chartValue({ run: chart.run, name: series.name, shown: fmtGlance(series.value), value: series.value, unit: plot.unit, step: chart.step ?? 0 }),
      }}
    >
      <SlotValue value={series.value} {...(plot.unit ? { unit: plot.unit } : {})} />
    </Provenance>
  );
}

function Plot({ chart, drawn, version, height, zoom, xAxis, unit }: { readonly chart: Chart; readonly drawn: DrawnPlot; readonly version: number; readonly height: number; readonly zoom: Zoom; readonly xAxis: Axis | undefined; readonly unit: TimeUnit | null }) {
  const { plot, lines } = drawn;
  // the plot keeps a line by the identity of its data, so a new map with the same lines draws nothing again
  const series = useMemo(() => new Map(lines.map((l) => [l.key, { data: l.data, style: l.style }])), [lines]);
  return (
    <section className="plot" aria-label={plot.name} data-plot={plot.name}>
      <h2 className="plot-head">
        <span data-words="data">{plot.name}</span>
        <small>{plot.unit ? <SlotUnit unit={plot.unit} /> : plot.log ? 'log scale' : null}</small>
      </h2>
      <Zoomed name={plot.name} zoom={zoom}>
        <PlotFrame series={series} version={version} log={plot.log} xCaption={unit ? `time, ${unit.name}` : xCaptionOf(chart.x?.name ?? null)} height={height} xPer={unit?.per} {...(xAxis ? { xAxis } : {})}>
          {() => (
            <ul className="plot-legend">
              {lines.map((l) => (
                <li key={l.key} data-series={l.series?.name} data-limit={l.limit?.name} data-points={l.data.length} data-of={l.series?.points?.of} data-end={l.series?.x ?? undefined}>
                  <Swatch style={l.style} />
                  <span className="plot-legend-name" data-words="data">
                    {l.series?.name ?? l.limit?.name}
                  </span>
                  {l.series ? <Value chart={chart} plot={plot} series={l.series} /> : <SlotValue value={l.limit!.value} {...(plot.unit ? { unit: plot.unit } : {})} />}
                </li>
              ))}
            </ul>
          )}
        </PlotFrame>
      </Zoomed>
    </section>
  );
}

export function ChartPage({ win: latest, project }: { readonly win: SceneWindow; readonly project: ProjectView | null }) {
  const { shown, send } = useShown(latest.name, latest, project?.stage, true);
  const win = shown.win ?? latest;
  // the project state comes often, with the same chart
  const text = JSON.stringify(win.chart ?? null);
  const chart = useMemo(() => (JSON.parse(text) ?? undefined) as Chart | undefined, [text]);
  const whole = useMemo(() => wholeOf(chart), [chart]);
  const [asked, setRange] = useState<{ readonly of: string; readonly range: Range | null }>({ of: '', range: null });
  // a part of one run's axis says nothing about another's
  const of = JSON.stringify([chart?.of, chart?.run, chart?.x?.name]);
  const range = asked.of === of ? asked.range : null;
  const lines = useRef<ChartLines | null>(null);
  lines.current ??= new ChartLines();
  const { plots, version } = useMemo(() => {
    const plots = lines.current!.take(chart, range);
    return { plots, version: lines.current!.version };
  }, [chart, range]);
  const sim = simTime(project, chart?.run, chart?.x?.name, chart?.time ?? null);
  // the engine's time left is at the mean speed so far: the pace is that one, so that the two agree
  const left = chart?.left?.to === 'end_time' && chart.left.seconds > 0 ? chart.left.seconds : null;
  const pace = left !== null && sim.end.time !== undefined && typeof chart?.time === 'number' ? (sim.end.time - chart.time) / left : null;
  const xAxis = useMemo(() => (range ? axisOf(range) : undefined), [range]);
  const zoom: Zoom = {
    range,
    whole,
    put: (f) =>
      setRange((s) => {
        const now = s.of === of ? s.range : null;
        return whole ? { of, range: f(now, whole) } : s;
      }),
  };
  const page = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState(0);
  useLayoutEffect(() => {
    const el = page.current!;
    const size = new ResizeObserver(() => setRoom(el.clientHeight));
    size.observe(el);
    return () => size.disconnect();
  }, []);
  const height = Math.max(60, Math.floor(room / Math.max(1, plots.length)) - AROUND);
  const { refused, toggle } = usePin(latest.name, latest.pinned === true);
  const errors = [refused, project?.sceneWindows?.error ?? null, chart?.error ?? null].filter((e): e is string => e !== null);
  return (
    <main className="sc" data-window={win.name} data-chart={chart?.of} data-run={chart?.run} data-state={chart?.state} data-step={chart?.step ?? undefined} data-zoom={range?.join(' ')}>
      <h1 className="sr-only">{win.name}</h1>
      <header className="sc-says">
        {typeof chart?.step === 'number' && <TimeNow sim={sim} time={chart.time ?? 0} step={chart.step} pace={pace !== null && pace > 0 ? paceWords(pace, sim.unit, null) : null} />}
        <p>
          <span data-words="data">{chart?.run}</span> <SlotGlance>{chart?.says}</SlotGlance>
        </p>
        {(chart?.unusual?.length ?? 0) > 0 && (
          <ul className="sc-unusual">
            {chart!.unusual!.map((u) => (
              <li key={u} data-words="exception">
                {u}
              </li>
            ))}
          </ul>
        )}
      </header>
      <div className="sc-plots" ref={page}>
        {chart && plots.map((d) => <Plot key={d.plot.name} chart={chart} drawn={d} version={version} height={height} zoom={zoom} xAxis={xAxis} unit={sim.kind === 'time' ? sim.unit : null} />)}
        {(chart?.left_out?.length ?? 0) > 0 && (
          <p className="plot-note">
            Not shown: <span data-words="data">{chart!.left_out!.join(', ')}</span>
          </p>
        )}
      </div>
      <TakenBack stage={project?.stage} send={send} />
      <div className="sc-tools">
        {range && <IconButton icon="reset-view" label="Reset view" onPress={() => setRange({ of, range: null })} />}
        <FollowClaude name={win.name} stage={project?.stage} send={send} />
        {toggle}
      </div>
      {chart && (
        <div className="sc-stop">
          <StopRun run={chart.run} project={project} />
        </div>
      )}
      {errors.length > 0 && (
        <div className="sc-errors">
          {errors.map((e) => (
            <SlotException key={e} text={e} />
          ))}
        </div>
      )}
    </main>
  );
}
