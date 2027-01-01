// F-1597 (ADR 1682 D6, D7): over the picture of a scene the places that were read, the newest stressed; under it all that is
// kept of its runs; and the view that goes to each new one until the person takes the camera. Which marks and words there
// are, and where the view goes, is ./reads.ts.
import { useCallback, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState } from 'react';
import type { ProjectView } from '../../shared/project.js';
import type { Stage, StageCommand } from '../../shared/stage.js';
import type { Reading, SceneProbe, SceneView, SceneWindow, WindowOutcome } from '../../shared/windows.js';
import { fmtGlance } from '../../shared/glance.js';
import type { Vec3 } from '../field/camera.js';
import { Provenance, readingMean } from '../provenance/index.js';
import { Button, IconButton, Toggle } from '../ui/index.js';
import { prefersReducedMotion } from '../ui/motion.js';
import { SlotException, SlotGlance, SlotValue } from '../ui/slots.js';
import { useAsked, type Asked } from './asked.js';
import { GLIDE_MS } from './camera.js';
import { loadPart } from './load.js';
import type { ScenePicture } from './picture.js';
import { ProbeValue } from './Probe.js';
import { aimOf, canPin, Following, labelled, marked, pinName, placeNote, reasonOf, shapeOf, valueOf, valueWords, viewTo, wellSeen, whatWords, whenWords, type ReadMark } from './reads.js';
import { simTime } from './simtime.js';

type Send = (c: StageCommand) => Promise<WindowOutcome>;

/** What the page and the marks share of the readings of one window. */
export interface Reads {
  readonly all: readonly Reading[];
  readonly marks: readonly ReadMark[];
  readonly on: boolean;
  readonly paused: boolean;
  readonly refused: string | null;
  /** The snapshot of `run` that the window shows. */
  readonly shownOf: (run: string) => number | undefined;
  /** The camera of the last reading gone to, as long as the engine's is still the one of then. */
  readonly aim: (engine: string) => SceneView | null;
  /** Once after each change: go to what is new, unless the person holds the camera. */
  readonly settle: (engine: string, held: boolean) => void;
  readonly look: (r: Reading) => void;
  readonly resume: () => void;
  /** The switch "Follow readings", which shows what the person asked at once (F-1750). */
  readonly follow: Asked;
  readonly pin: (r: Reading, i: number) => void;
  /** The engine's camera again, where the view has gone to a reading; whether it had. */
  readonly leave: () => boolean;
}

const NONE: readonly Reading[] = [];

export function useReads(o: { readonly win: SceneWindow | undefined; readonly shown: SceneWindow | undefined; readonly stage: Stage | undefined; readonly picture: ScenePicture; readonly ready: boolean; readonly folder: string | null; readonly send: Send; readonly giveCamera: () => void }): Reads {
  const { win, shown, stage, picture, ready, folder, send, giveCamera } = o;
  const all = win?.readings ?? NONE;
  const on = stage?.follow !== false;
  const rule = useMemo(() => new Following(), []);
  const [, again] = useReducer((n: number) => n + 1, 0);
  const [refused, setRefused] = useState<string | null>(null);
  const [held, setHeld] = useState(false);
  const goal = useRef<{ readonly of: string; readonly view: SceneView } | null>(null);
  const engine = useRef('');
  const last = useRef<number | undefined>(undefined);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);

  const shownOf = (run: string) => Object.values(shown?.draw ?? {}).find((d) => d.run === run)?.snapshot;
  /** The reading that something is faint for; only at the time it was read at (ADR 1790 D3). */
  const freed = useRef<Reading | null>(null);
  const isNow = (r: Reading) => (shownOf(r.run) ?? r.snapshot) === r.snapshot;
  const free = (r: Reading, names: readonly string[]) => {
    freed.current = r;
    picture.fade(isNow(r) ? names : []);
  };

  /** Whether the view has to move for `r`; what lies before it is made faint. */
  const goTo = (r: Reading, may: boolean): boolean => {
    const { places, normal } = aimOf(r);
    if (places.length === 0) return false;
    const c = picture.camera;
    const seen = labelled(r).map((i) => r.samples[i]!.point!);
    const now = picture.before(c.eye, seen);
    // a hidden place in the middle needs no move: the same direction would not free it (ADR 1790 D2)
    if (!may || (!picture.gliding && wellSeen(c, places, normal))) {
      free(r, now);
      return false;
    }
    const view = viewTo(c, places, normal);
    free(r, picture.before(view.eye, seen));
    goal.current = { of: engine.current, view };
    picture.go(view, prefersReducedMotion() ? 0 : GLIDE_MS);
    return true;
  };

  const settle = (view: string, held: boolean) => {
    engine.current = view;
    setHeld(held);
    if (!ready) return;
    if (freed.current && !isNow(freed.current)) {
      freed.current = null;
      picture.fade([]);
    }
    const now = Date.now();
    const step = rule.next(all, { on, held, now });
    clearTimeout(timer.current);
    if (step && 'wait' in step) timer.current = setTimeout(again, step.wait);
    else if (step) {
      if (goTo(step.go, true)) rule.moved(now);
    } else if (last.current !== all.at(-1)?.n) picture.fade([]);
    if (!step || !('wait' in step)) last.current = all.at(-1)?.n;
  };

  const marks = marked(all, rule.looked);
  const first = marks[0]?.reading;
  // the surface of a patch, at the time shown
  const patch = first?.draw && folder !== null ? JSON.stringify([folder, first.draw]) : null;
  useEffect(() => {
    picture.light(null);
    if (patch === null) return;
    let live = true;
    const [folder, draw] = JSON.parse(patch) as [string, NonNullable<Reading['draw']>];
    loadPart(folder, { ...draw, field: null, range: null }).then(
      (part) => live && picture.light(part),
      // its label stands without it
      () => undefined,
    );
    return () => void (live = false);
  }, [picture, patch]);

  const follow = useAsked(on, (on) => send({ what: 'follow', on }));
  const said = (r: Promise<WindowOutcome>) => void r.then((r) => setRefused(r.ok ? null : r.message));
  return {
    all,
    marks,
    on,
    paused: rule.paused(all, { on, held }),
    refused: refused ?? follow.refused,
    shownOf,
    aim: (view) => (goal.current?.of === view ? goal.current.view : null),
    settle,
    look: (r) => {
      rule.look(r.n, all);
      goTo(r, !held);
      again();
    },
    resume: () => {
      rule.resume();
      if (held) giveCamera();
      again();
    },
    follow,
    pin: (r, i) => said(send({ what: 'probe', probe: pinName(r, i), at: r.samples[i]!.point!, field: r.field, run: shown?.scene?.run === r.run ? null : r.run })),
    leave: () => {
      const had = goal.current !== null;
      goal.current = null;
      picture.fade([]);
      if (had) again();
      return had;
    },
  };
}

/** The key of a place's mark. */
const keyOf = (r: Reading, i: number) => `${r.n}:${i}`;

/** Every place of the readings with marks, by its mark's key. */
export const placesOf = (marks: readonly ReadMark[]): ReadonlyMap<string, Vec3> => new Map(marks.flatMap(({ reading: r }) => r.samples.flatMap((s, i) => (s.point ? [[keyOf(r, i), s.point] as const] : []))));

function When({ r, reads, project, stage }: { readonly r: Reading; readonly reads: Reads; readonly project: ProjectView | null; readonly stage: Stage | undefined }) {
  const c = stage?.clock;
  const sim = simTime(project, r.run, c?.run === r.run ? c.x : undefined, r.time);
  const shown = reads.shownOf(r.run);
  return (
    <span className="sc-read-when" data-read-at={r.snapshot} data-now={shown === undefined || shown === r.snapshot}>
      <SlotGlance>{whenWords(r, sim, shown)}</SlotGlance>
    </span>
  );
}

/** The value of one place, with where it is from. */
function ReadValue({ r, i, of }: { readonly r: Reading; readonly i: number; readonly of: number }) {
  const s = r.samples[i]!;
  const v = valueOf(r, s);
  if (v === null) return null;
  if (r.what === 'plane' || r.what === 'patch') {
    const source = readingMean({ run: r.run, field: r.field, over: r.patch !== undefined ? `patch ${r.patch}` : 'a section', shown: fmtGlance(v), value: v, unit: r.unit, area: s.area ?? null, snapshot: r.snapshot, of, step: r.step, time: r.time });
    return (
      <>
        mean{' '}
        <Provenance subject={{ kind: 'number', source }}>
          <SlotValue value={v} unit={r.unit} />
        </Provenance>
      </>
    );
  }
  const probe: SceneProbe = { field: r.field, point: s.point ?? [0, 0, 0], cell: s.cell ?? 0, run: r.run, value: v, unit: r.unit, snapshot: r.snapshot, snapshots: of, step: r.step, time: r.time };
  return <ProbeValue name="the place read" probe={probe} />;
}

/** The marks, as children of the layer of the probes; the page puts them at their places. */
export function ReadMarks({ reads, probes, project, stage }: { readonly reads: Reads; readonly probes: Readonly<Record<string, SceneProbe>>; readonly project: ProjectView | null; readonly stage: Stage | undefined }) {
  return reads.marks.flatMap(({ reading: r, step }) => {
    const named = new Set(labelled(r));
    const reason = Math.min(...named);
    const c = stage?.clock;
    const of = (c?.run === r.run ? c.snapshots : undefined) ?? r.snapshot + 1;
    // a probe in the scene has its own mark, with the value of the time shown; this one adds why
    const own = r.probe !== undefined && probes[r.probe] !== undefined;
    return r.samples.flatMap((s, i) =>
      s.point === undefined || (own && r.reason === undefined)
        ? []
        : [
            <div key={keyOf(r, i)} data-read={keyOf(r, i)} data-step={step} data-value={valueOf(r, s) ?? undefined}>
              <i className="sc-dot sc-dot--read" />
              <span className="sc-label">
                {named.has(i) && (
                  <>
                    {!own && (
                      <>
                        <b data-words="data">{r.field}</b>
                        <ReadValue r={r} i={i} of={of} />
                        {placeNote(r, s)}
                        <When r={r} reads={reads} project={project} stage={stage} />
                      </>
                    )}
                    {i === reason && (
                      <span className="sc-read-why" data-words="data">
                        {reasonOf(r)}
                      </span>
                    )}
                    {step === 0 && canPin(r, s) && <IconButton icon="pin" label="Make this place a probe" onPress={() => reads.pin(r, i)} />}
                  </>
                )}
              </span>
            </div>,
          ],
    );
  });
}

/** The lines and outlines of the readings with marks; `draw` puts them where the camera sees them. */
export function useShapes(picture: ScenePicture, marks: readonly ReadMark[]) {
  const ref = useRef<SVGSVGElement>(null);
  const shapes = marks.map(({ reading, step }) => ({ n: reading.n, step, ...shapeOf(reading) })).filter((s) => s.lines.length > 0);
  const now = useRef(shapes);
  now.current = shapes;
  const draw = useCallback(
    (width: number, height: number) => {
      const all = ref.current;
      if (!all) return;
      now.current.forEach((s, i) => {
        const d = s.lines.map((l) => {
          const at = picture.allOnto2d(l);
          return at === null ? '' : `M${at.map(([x, y]) => `${((1 + x) / 2) * width} ${((1 - y) / 2) * height}`).join('L')}${s.closed ? 'Z' : ''}`;
        });
        all.children[i]?.setAttribute('d', d.join(''));
      });
    },
    [picture],
  );
  const text = shapes.map((s) => `${s.n}:${s.step}:${s.lines.length}`).join();
  useLayoutEffect(() => {
    const at = ref.current;
    if (at) draw(at.clientWidth, at.clientHeight);
  }, [draw, text]);
  const layer = (
    <svg className="sc-shapes" ref={ref} aria-hidden="true">
      {shapes.map((s) => (
        <path key={s.n} data-shape={s.n} data-step={s.step} data-closed={s.closed} />
      ))}
    </svg>
  );
  return { draw, layer };
}

/** Under the picture: the switch, the way through the readings, and all that are kept, the newest first. */
export function ReadList({ reads, project, stage }: { readonly reads: Reads; readonly project: ProjectView | null; readonly stage: Stage | undefined }) {
  const { all, marks, on, paused } = reads;
  const first = marks[0]?.reading;
  if (!first) return null;
  const i = all.indexOf(first);
  const to = (r: Reading | undefined) => r && reads.look(r);
  return (
    <section className="sc-reads" aria-label="Readings" data-follow={on} data-paused={paused}>
      <div className="sc-reads-head">
        <IconButton icon="back" label="Earlier reading" isDisabled={i <= 0} onPress={() => to(all[i - 1])} />
        <IconButton icon="forward" label="Later reading" isDisabled={i >= all.length - 1} onPress={() => to(all[i + 1])} />
        <Toggle isSelected={reads.follow.on} onChange={() => reads.follow.press()}>
          Follow readings
        </Toggle>
        {paused && (
          <Button variant="primary" onPress={reads.resume}>
            Resume following
          </Button>
        )}
      </div>
      {reads.refused !== null && <SlotException text={reads.refused} />}
      <ol>
        {[...all].reverse().map((r) => (
          <li key={r.n} data-reading={r.n} data-looked={r === first}>
            <button type="button" aria-pressed={r === first} onClick={() => reads.look(r)}>
              <b data-words="data">{r.field}</b> <SlotGlance>{valueWords(r)}</SlotGlance> <SlotGlance>{whatWords(r)}</SlotGlance> <When r={r} reads={reads} project={project} stage={stage} /> <span data-words="data">{reasonOf(r)}</span>
            </button>
          </li>
        ))}
      </ol>
    </section>
  );
}
