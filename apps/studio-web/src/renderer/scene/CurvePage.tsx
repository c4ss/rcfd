// F-1422 (ADR 1543 D3, D6): the window of the curves of a scene's probes: one plot for each field, one line for each
// probe, as far as the run has computed. It draws what the project state brings and asks for nothing.
import { useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { ProjectView } from '../../shared/project.js';
import type { StageClock } from '../../shared/stage.js';
import type { SceneWindow } from '../../shared/windows.js';
import '../plots/plots.css';
import { Swatch, xCaptionOf } from '../plots/parts.js';
import { PlotFrame } from '../plots/PlotFrame.js';
import { SlotException, SlotUnit } from '../ui/slots.js';
import { ClockBar, FollowClaude, TakenBack, useShown } from './Clock.js';
import { Curves, type CurveGroup } from './curves.js';
import { ProbeValue, RunMarks, usePin } from './Probe.js';
import { simTime, type TimeUnit } from './simtime.js';
import './scene.css';

/** What stands above and under a drawing: its name, the ticks and the caption (px), and a line of the legend. */
const AROUND = 96;
const LEGEND = 24;

function Plot({ group, version, height, clock, unit }: { readonly group: CurveGroup; readonly version: number; readonly height: number; readonly clock: StageClock | undefined; readonly unit: TimeUnit | null }) {
  // the plot keeps a line by the identity of its data, so a new map with the same lines draws nothing again
  const series = useMemo(() => new Map(group.curves.map((c) => [c.name, { data: c.data, style: c.style }])), [group]);
  return (
    <section className="plot" aria-label={group.field} data-field={group.field} data-x={group.x}>
      <h2 className="plot-head">
        <span data-words="data">{group.field}</span>
        <small>
          <SlotUnit unit={group.unit} />
        </small>
      </h2>
      <PlotFrame series={series} version={version} log={false} xCaption={unit ? `time, ${unit.name}` : xCaptionOf(group.x)} height={height} cursor={clock?.[group.x] ?? null} xPer={unit?.per}>
        {() => (
          <ul className="plot-legend">
            {group.curves.map(({ name, probe, data, style }) => (
              <li key={name} data-probe={name} data-snapshot={probe.snapshot} data-points={data.length} data-of={probe.history!.of} data-end={data.length > 0 ? data.xAt(data.length - 1) : ''}>
                <Swatch style={style} />
                <span className="plot-legend-name" data-words="data">
                  {name}
                </span>
                <ProbeValue name={name} probe={probe} />
              </li>
            ))}
          </ul>
        )}
      </PlotFrame>
    </section>
  );
}

export function CurvePage({ win: latest, project }: { readonly win: SceneWindow; readonly project: ProjectView | null }) {
  const { shown, send, clock } = useShown(latest.name, latest, project?.stage, true);
  const win = shown.win ?? latest;
  const error = project?.sceneWindows?.error ?? null;
  const curves = useRef<Curves | null>(null);
  curves.current ??= new Curves();
  // the project state comes often, with the same histories
  const text = JSON.stringify(win.curves ?? {});
  const { groups, version } = useMemo(() => {
    const groups = curves.current!.take(JSON.parse(text) as NonNullable<SceneWindow['curves']>);
    return { groups, version: curves.current!.version };
  }, [text]);
  const page = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState(0);
  useLayoutEffect(() => {
    const el = page.current!;
    const size = new ResizeObserver(() => setRoom(el.clientHeight));
    size.observe(el);
    return () => size.disconnect();
  }, []);
  const lines = groups.reduce((s, g) => s + Math.ceil(g.curves.length / 2), 0);
  const height = Math.max(60, Math.floor((room - lines * LEGEND) / Math.max(1, groups.length)) - AROUND);
  const { refused, toggle } = usePin(latest.name, latest.pinned === true);
  const errors = [refused, error, ...Object.entries(win.curves ?? {}).map(([n, p]) => (p.error ? `${n}: ${p.error}` : null))].filter((e): e is string => e !== null);
  return (
    <main className="sc" data-window={win.name} data-curves-of={win.curve?.of}>
      <h1 className="sr-only">{win.name}</h1>
      <div className="sc-plots" ref={page}>
        {groups.map((g) => (
          <Plot key={g.key} group={g} version={version} height={height} clock={shown.stage?.clock} unit={g.x === 'time' ? simTime(project, g.curves[0]?.probe.run, g.x, g.curves[0]?.probe.time ?? null).unit : null} />
        ))}
      </div>
      <RunMarks win={win} states={project?.sceneWindows?.states} />
      <TakenBack stage={project?.stage} send={send} />
      <ClockBar shown={shown.stage} stage={project?.stage} project={project} hand={clock} />
      <div className="sc-tools">
        <FollowClaude name={win.name} stage={project?.stage} send={send} />
        {toggle}
      </div>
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
