// The frame of one line plot: the three.js canvas (linePlot.ts), its hairline grid and its tick labels in HTML,
// and the range rule: the axes are computed from what is drawn, so they hold every value drawn (range.ts). The
// figure carries its range, counts and backend as data attributes, which the tests read back.
import { useLayoutEffect, useRef, useState, type ReactNode, type RefObject } from 'react';
import { LinePlot, PLOT_INSET, type Backend } from './linePlot.js';
import { Extent, linearAxis, logAxis, type Axis } from './range.js';
import type { SeriesData } from './series.js';
import type { LineStyle } from './style.js';
import { lifetime } from '../../shared/lifetime.js';

interface PlotFrameProps {
  /** The series to draw, by name; the map's identity or `version` changes when they change. */
  readonly series: ReadonlyMap<string, { data: SeriesData; style: LineStyle }>;
  readonly version: number;
  readonly log: boolean;
  /** The abscissa's caption ("iteration", "time, s"). */
  readonly xCaption: string;
  /** Height of the drawing area in CSS pixels. */
  readonly height: number;
  /** What stands under the drawing (caption, legend, words), from what is drawn (null: nothing drawn yet). */
  readonly children?: (d: Drawn | null) => ReactNode;
  /**
   * A fixed abscissa axis (the time panel's shared axis), used when it holds every abscissa drawn; otherwise the
   * axis is computed from what is drawn, as without it, so the range rule holds either way.
   */
  readonly xAxis?: Axis;
  /** The abscissa of the cursor (the scrubber's step), drawn as a line across the plot; null or absent: none. */
  readonly cursor?: number | null;
}

export interface Drawn {
  readonly x: Axis;
  readonly y: Axis;
  readonly extent: Extent;
  /** What is drawn of each series (for the legend's counts). */
  readonly perSeries: ReadonlyMap<string, Extent>;
}

type RendererState = { kind: 'starting' } | { kind: 'ready'; backend: Backend } | { kind: 'failed'; reason: string };

const pct = (v: number, a: Axis) => ((v - a.lo) / (a.hi - a.lo)) * 100;

/**
 * One LinePlot per mounted frame (made before the first sync); its renderer starts asynchronously and never blocks the
 * page. `width` is the drawing's width in CSS pixels, rounded to 50 px (the number of x ticks follows it).
 */
function useLinePlot(canvasRef: RefObject<HTMLCanvasElement | null>, areaRef: RefObject<HTMLDivElement | null>, log: boolean) {
  const plotRef = useRef<LinePlot | null>(null);
  const [renderer, setRenderer] = useState<RendererState>({ kind: 'starting' });
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    const area = areaRef.current;
    if (!canvas || !area) return;
    const plot = new LinePlot(canvas, log);
    plotRef.current = plot;
    const size = () => {
      const r = area.getBoundingClientRect();
      plot.resize(r.width, r.height, window.devicePixelRatio || 1);
      setWidth(Math.round(r.width / 50) * 50);
      plot.requestDraw();
    };
    size();
    const ro = new ResizeObserver(size);
    ro.observe(area);
    const life = lifetime();
    plot.init().then(
      (backend) => {
        if (!life.alive()) return;
        setRenderer({ kind: 'ready', backend });
        size();
      },
      (e: unknown) => {
        if (life.alive()) setRenderer({ kind: 'failed', reason: e instanceof Error ? e.message : String(e) });
      },
    );
    return () => {
      life.end();
      ro.disconnect();
      plot.dispose();
      plotRef.current = null;
    };
  }, [canvasRef, areaRef, log]);
  return { plotRef, renderer, width };
}

/** Brings the drawing up to date and computes the axes from what is drawn. */
function syncDrawn(plot: LinePlot, series: PlotFrameProps['series'], log: boolean, width: number, xAxis: Axis | undefined): Drawn {
  const extent = plot.sync(series);
  const perSeries = new Map<string, Extent>();
  for (const name of series.keys()) perSeries.set(name, plot.extentOf(name) ?? new Extent());
  if (extent.empty) return { x: linearAxis(0, 1), y: log ? logAxis(0, 1) : linearAxis(0, 1), extent, perSeries };
  const x =
    xAxis && xAxis.lo <= extent.xlo && extent.xhi <= xAxis.hi ? xAxis : linearAxis(extent.xlo, extent.xhi, Math.max(2, Math.min(10, Math.round(width / 110))));
  const y = log ? logAxis(extent.ylo, extent.yhi) : linearAxis(extent.ylo, extent.yhi, 3);
  plot.setRange({ xlo: x.lo, xhi: x.hi, ylo: y.lo, yhi: y.hi });
  plot.requestDraw();
  return { x, y, extent, perSeries };
}

/** The frame's range, counts, scale and backend, as data attributes for the tests. */
function frameData(drawn: Drawn | null, renderer: RendererState, log: boolean) {
  const shown = drawn && !drawn.extent.empty ? drawn : null;
  return {
    'data-scale': log ? 'log' : 'linear',
    'data-backend': renderer.kind === 'ready' ? renderer.backend : renderer.kind,
    'data-range': shown ? `${shown.x.lo} ${shown.x.hi} ${shown.y.lo} ${shown.y.hi}` : '',
    'data-drawn': drawn?.extent.drawn ?? 0,
    'data-skipped': drawn?.extent.skipped ?? 0,
  };
}

function TickLabels({ axis, side }: { axis: Axis | undefined; side: 'x' | 'y' }) {
  return axis?.ticks.map((t, i) => (
    <span key={t} className={`plot-${side}tick`} style={side === 'x' ? { left: `${pct(t, axis)}%` } : { bottom: `${pct(t, axis)}%` }}>
      {axis.labels[i]}
    </span>
  ));
}

function Cursor({ at, x }: { at: number | null; x: Axis | undefined }) {
  if (!x || at === null || at < x.lo || at > x.hi) return null;
  const inset = PLOT_INSET;
  return (
    <i
      className="plot-cursor"
      aria-hidden="true"
      data-cursor={at}
      style={{ left: `calc(${inset.left}px + (100% - ${inset.left + inset.right}px) * ${(at - x.lo) / (x.hi - x.lo)})` }}
    />
  );
}

export function PlotFrame({ series, version, log, xCaption, height, children, xAxis, cursor = null }: PlotFrameProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const areaRef = useRef<HTMLDivElement>(null);
  const { plotRef, renderer, width } = useLinePlot(canvasRef, areaRef, log);
  const [drawn, setDrawn] = useState<Drawn | null>(null);

  useLayoutEffect(() => {
    const plot = plotRef.current;
    if (plot) setDrawn(syncDrawn(plot, series, log, width, xAxis));
    // `version` tells a change inside the same map; `renderer` a renderer that has started
  }, [plotRef, series, version, log, renderer, width, xAxis]);

  const shown = drawn && !drawn.extent.empty ? drawn : null;
  const inset = PLOT_INSET;
  return (
    <div className="plot-frame" {...frameData(drawn, renderer, log)}>
      <div className="plot-yticks" aria-hidden="true" style={{ height }}>
        <div className="plot-ticks-inner" style={{ top: inset.top, bottom: inset.bottom }} data-words="data">
          <TickLabels axis={shown?.y} side="y" />
        </div>
      </div>
      <div className="plot-area" ref={areaRef} style={{ height }}>
        <div className="plot-grid" aria-hidden="true" style={{ top: inset.top, right: inset.right, bottom: inset.bottom, left: inset.left }}>
          {shown?.y.ticks.map((t) => (
            <i key={t} className="plot-gridline" style={{ bottom: `${pct(t, shown.y)}%` }} />
          ))}
        </div>
        <canvas ref={canvasRef} className="plot-canvas" aria-hidden="true" />
        <Cursor at={cursor} x={shown?.x} />
        {renderer.kind === 'failed' && <p className="plot-failed" data-words="exception">This plot cannot be drawn here: {renderer.reason}. The values are listed under it.</p>}
      </div>
      <div className="plot-xticks" aria-hidden="true">
        <div className="plot-ticks-inner" style={{ left: inset.left, right: inset.right }} data-words="data">
          <TickLabels axis={shown?.x} side="x" />
        </div>
        <span className="plot-xcaption">{xCaption}</span>
      </div>
      {children && <div className="plot-under">{children(drawn)}</div>}
    </div>
  );
}
