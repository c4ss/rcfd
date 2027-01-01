// F-1421 (ADR 1533 D8, D9): the window of a scene, `#/window/<name>`. It draws what the engine's window file says, as the
// project state brings it, and holds nothing but what the person does to the picture by hand. One picture with the named
// objects, a legend for each coloured one, the way back to the engine's camera, and the person's pin.
// F-1422 (ADR 1543 D5, D6): over the picture the probes, each a mark at its place with its name and value. While a run
// computes the state brings its newest snapshot, and picture and values follow. A window of curves is ./CurvePage.tsx.
// F-1423 (ADR 1552): the page reads what the windows' clock stands at, and shows it with the other windows (./Clock.tsx); the
// camera is the person's from their first touch until they give it back.
// F-1597 (ADR 1682): what is read at a place shows here, and the view goes to it (./Readings.tsx).
import { Component, useCallback, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState, type ReactNode } from 'react';
import { useThree } from '@react-three/fiber';
import type * as THREE from 'three/webgpu';
import { Grip, gripState } from '../../shared/grip.js';
import type { ProjectState } from '../../shared/project.js';
import type { StagePlace } from '../../shared/stage.js';
import { viewOf, type DrawnObject, type SceneProbe } from '../../shared/windows.js';
import { cameraAttributes } from '../field/camera.js';
import { lutBytes } from '../field/colormap.js';
import { attachControls } from '../field/controls.js';
import { FieldCanvas, finished } from '../field/FieldCanvas.js';
import { Legend } from '../field/Legend.js';
import { watchProjectState } from '../project/door.js';
import { legendTick, meshTick } from '../provenance/index.js';
import { IconButton } from '../ui/index.js';
import { prefersReducedMotion } from '../ui/motion.js';
import { SlotException } from '../ui/slots.js';
import { GLIDE_MS } from './camera.js';
import { ClockBar, FollowClaude, TakenBack, useShown } from './Clock.js';
import { ChartPage } from './ChartPage.js';
import { CurvePage } from './CurvePage.js';
import { loadPart, partKey, rangeOf, type Part } from './load.js';
import { spread } from './marks.js';
import { MeshStrip, PatchLegend } from './MeshStrip.js';
import { ScenePicture, type Style } from './picture.js';
import { ProbeValue, RunMarks, usePin } from './Probe.js';
import { placesOf, ReadList, ReadMarks, useReads, useShapes } from './Readings.js';
import '../field/field.css';
import './scene.css';

/** What the window shows of one object: the part read, or why it could not be read. */
type Seen = { readonly key: string; readonly o: DrawnObject; readonly part: Part } | { readonly key: string; readonly o: DrawnObject; readonly error: string };

/** The picture's group and camera on the canvas; `drawn` after each finished picture. */
function OnCanvas({ picture, drawn }: { readonly picture: ScenePicture; readonly drawn: () => void }) {
  const { gl, scene, camera, invalidate } = useThree();
  useLayoutEffect(() => {
    const renderer = gl as unknown as THREE.WebGPURenderer;
    let asked = false;
    const show = () => {
      picture.onto(camera as unknown as THREE.PerspectiveCamera);
      invalidate();
      if (asked) return;
      asked = true;
      // the frame asked for above, then the graphics card's end of it
      requestAnimationFrame(() => {
        asked = false;
        requestAnimationFrame(() => void finished(renderer).then(drawn, () => undefined));
      });
    };
    // the canvas's own resize sets the aspect of a camera that is not manual
    (camera as unknown as { manual: boolean }).manual = true;
    scene.add(picture.group as never);
    picture.onDraw = show;
    show();
    return () => {
      picture.onDraw = () => undefined;
      scene.remove(picture.group as never);
    };
  }, [picture, gl, scene, camera, invalidate, drawn]);
  return null;
}

/** A window without a usable graphics device says so; the rest of the page stays. */
class Drawing extends Component<{ readonly children: ReactNode }, { readonly error: string | null }> {
  override state = { error: null as string | null };
  static getDerivedStateFromError(e: unknown) {
    return { error: e instanceof Error ? e.message : String(e) };
  }
  override render() {
    return this.state.error === null ? this.props.children : <SlotException text={`This window cannot draw: ${this.state.error}`} />;
  }
}

const textOf = (seen: Readonly<Record<string, Seen>>): string =>
  Object.entries(seen)
    .flatMap(([n, s]) => ('part' in s ? [`${n}:${s.o.field ?? ''}:${s.part.count}`] : []))
    .join(' ');

/** From a probe's place to its label (px). */
const LABEL_OFF = 8;
/** A press that moves further than this is no click (px). */
const CLICK_PX = 4;
const NO_PROBES: Readonly<Record<string, SceneProbe>> = {};

/** An object as the engine wants it now, and its part once it has been read (or why it was not). */
interface Want {
  readonly key: string;
  readonly o: DrawnObject;
  readonly style: Style;
  readonly read: Promise<unknown>;
  got: Seen | null;
}

/** The place selected as a value at a place, for the mark's text. */
const asProbe = (p: StagePlace): SceneProbe => ({ ...p, field: p.field ?? '', cell: p.cell ?? 0, value: p.value ?? null });
const placeName = (p: StagePlace): string => (p.extreme ? `${p.extreme} ${p.field}` : (p.probe ?? p.object ?? p.field ?? ''));

/** The page of a window: its scene, the curves of another window's probes, or a chart. */
export default function WindowPage({ name }: { readonly name: string }) {
  const [state, setState] = useState<ProjectState | null>(null);
  useEffect(() => watchProjectState(setState), []);
  useEffect(() => {
    document.title = name;
  }, [name]);
  const win = state?.project?.sceneWindows?.windows.find((w) => w.name === name);
  if (win?.curve) return <CurvePage win={win} project={state?.project ?? null} />;
  if (win?.chart) return <ChartPage win={win} project={state?.project ?? null} />;
  return <ScenePage name={name} state={state} />;
}

function ScenePage({ name, state }: { readonly name: string; readonly state: ProjectState | null }) {
  const project = state?.project ?? null;
  const folder = project?.folder ?? null;
  const win = project?.sceneWindows?.windows.find((w) => w.name === name && w.open);
  const stage = project?.stage;

  const picture = useMemo(() => new ScenePicture(), []);
  const frame = useRef<HTMLDivElement>(null);
  const [moved, setMoved] = useState(false);
  const [seen, setSeen] = useState<Readonly<Record<string, Seen>>>({});
  const text = textOf(seen);
  const shownText = useRef(text);
  shownText.current = text;
  // the snapshot in the picture of each object
  const at = Object.entries(seen)
    .flatMap(([n, s]) => ('part' in s ? [`${n}:${s.o.snapshot}`] : []))
    .join(' ');
  const drawn = useCallback(() => {
    if (frame.current) frame.current.dataset['drawn'] = shownText.current;
  }, []);

  // the objects: what the engine wants now is read, and put into the picture when all of it is there and the other windows
  // are ready too; what is there already is not read again
  const wants = useRef(new Map<string, Want>());
  const wanted = useRef('');
  const [, bump] = useReducer((n: number) => n + 1, 0);
  const draw = win?.draw;
  const scene = win?.scene;
  const wish = draw && folder !== null ? JSON.stringify([folder, draw, scene]) : '';
  useLayoutEffect(() => {
    if (wish === '' || wish === wanted.current) return;
    wanted.current = wish;
    const [folder, draw, scene] = JSON.parse(wish) as [string, NonNullable<typeof win>['draw'], NonNullable<typeof win>['scene']];
    const before = wants.current;
    wants.current = new Map(
      Object.entries(draw!).map(([n, o]) => {
        const key = partKey(o);
        const style: Style = { range: rangeOf(o), opacity: scene?.objects[n]?.opacity ?? 1 };
        const have = before.get(n);
        // a failed read is asked again when the scene changes
        if (have?.key === key && !(have.got && 'error' in have.got)) {
          const same: Want = { ...have, o, style, got: have.got && { ...have.got, o } };
          if (!same.got) void have.read.then(() => take(n, same, have.got));
          return [n, same];
        }
        const part = loadPart(folder, o).then(
          (part): Seen => ({ key, o, part }),
          (e: unknown): Seen => ({ key, o, error: e instanceof Error ? e.message : String(e) }),
        );
        const want: Want = { key, o, style, got: null, read: part.then((got) => take(n, want, got)) };
        return [n, want];
      }),
    );
    function take(n: string, want: Want, got: Seen | null): void {
      want.got = got && { ...got, o: want.o };
      if (wants.current.get(n) === want) bump();
    }
    picture.domain(Object.values(draw!));
    bump();
  }, [picture, wish]);
  /** Puts what is wanted and there into the picture, and takes away what is not wanted. */
  const put = useCallback(() => {
    for (const n of Object.keys(inPicture.current)) if (!wants.current.has(n)) picture.drop(n);
    const next: Record<string, Seen> = {};
    for (const [n, { got, style, o }] of wants.current) {
      if (!got) continue;
      const was = inPicture.current[n];
      if ('error' in got) picture.drop(n);
      else if (was && 'part' in was && was.part === got.part) picture.style(n, style);
      else picture.put(n, got.part, style);
      next[n] = { ...got, o };
    }
    inPicture.current = next;
    setSeen(next);
  }, [picture]);
  const inPicture = useRef<Readonly<Record<string, Seen>>>({});
  const read = [...wants.current.values()].filter((w) => w.got).length;
  const loaded = wish !== '' && wish === wanted.current && read === wants.current.size;
  const done = useRef<Map<string, Want> | null>(null);
  const flip = useCallback(() => {
    if (done.current === wants.current) return;
    done.current = wants.current;
    put();
  }, [put]);
  const { shown, send, clock, place } = useShown(name, win, stage, loaded, flip);
  // the first picture grows object by object
  useLayoutEffect(() => {
    if (done.current === null && read > 0) put();
  }, [read, put]);

  // the camera is the person's from the first touch
  const hold = stage?.held.camera?.[name];
  const camera = useMemo(() => new Grip(() => send({ what: 'take', control: 'camera' }), bump), [send]);
  const back = () => void camera.give(() => send({ what: 'give', control: 'camera' }));
  // a reading is judged by a whole picture: an object that is still to come may hide its place (ADR 1790 D1)
  const whole = loaded && done.current === wants.current;
  const reads = useReads({ win, shown: shown.win, stage, picture, ready: whole, folder, send, giveCamera: back });
  const shapes = useShapes(picture, reads.marks);
  const drawShapes = shapes.draw;

  // the marks of the probes follow the camera
  const probes = shown.win?.probes ?? NO_PROBES;
  const chosen = shown.stage?.selection?.window === name ? shown.stage.selection : null;
  const spot = place.at ?? chosen?.point ?? null;
  const readPlaces = placesOf(reads.marks);
  const readText = JSON.stringify([...readPlaces]);
  const held = useRef<readonly [typeof probes, typeof spot, typeof readPlaces]>([probes, spot, readPlaces]);
  const marks = useRef<HTMLDivElement>(null);
  const mark = useCallback(() => {
    const all = marks.current;
    const el = frame.current;
    if (!all || !el) return;
    const each = [...all.children].flatMap((c) => {
      const m = c as HTMLElement;
      const [probes, spot, reads] = held.current;
      const p = 'place' in m.dataset ? spot : 'read' in m.dataset ? reads.get(m.dataset['read']!) : probes[m.dataset['probe']!]?.point;
      const on = p ? picture.onto2d(p) : null;
      m.hidden = on === null;
      return on ? [{ dot: m.children[0] as HTMLElement, label: m.children[1] as HTMLElement, x: ((1 + on[0]) / 2) * el.clientWidth, y: ((1 - on[1]) / 2) * el.clientHeight }] : [];
    });
    for (const { dot, x, y } of each) dot.style.translate = `${x}px ${y}px`;
    // a place of many has no label
    const named = each.filter(({ label }) => label.offsetWidth > 0);
    const boxes = named.map(({ label, x, y }) => ({ x: x + LABEL_OFF, y: y - label.offsetHeight / 2, w: label.offsetWidth, h: label.offsetHeight }));
    const free = spread(boxes, el.clientWidth, el.clientHeight);
    named.forEach(({ label }, i) => {
      label.style.translate = `${free[i]!.x}px ${free[i]!.y}px`;
    });
    drawShapes(el.clientWidth, el.clientHeight);
  }, [picture, drawShapes]);
  useLayoutEffect(() => {
    held.current = [probes, spot, readPlaces];
    mark();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- the places are new whenever their text is
  }, [probes, spot, readText, mark]);

  // a window of a mesh has no camera until its first picture
  const view = viewOf(win);
  const viewText = JSON.stringify(view ?? null);
  // taken back from a request (ADR 1556 D5): the camera as the person had it
  const backSince = hold?.back ? hold.since : null;
  useLayoutEffect(() => {
    if (backSince !== null) picture.again();
  }, [picture, backSince]);
  useLayoutEffect(() => {
    const follows = camera.follows(gripState(stage, 'camera', name));
    if (viewText === 'null') return;
    const engines = JSON.parse(viewText) as NonNullable<typeof view>;
    if (!picture.placed) picture.go(engines, 0);
    reads.settle(viewText, !follows);
    if (follows) picture.go(reads.aim(viewText) ?? engines, prefersReducedMotion() ? 0 : GLIDE_MS);
  });

  // the camera's state on the frame, for readers and tests, whether or not the window can draw
  useLayoutEffect(() => {
    const el = frame.current!;
    const show = () => {
      Object.assign(el.dataset, cameraAttributes(picture.camera, picture.moved));
      // the attributes above have six digits; these have all
      el.dataset['gliding'] = String(picture.gliding);
      el.dataset['faded'] = picture.faded.join(' ');
      el.dataset['lit'] = String(picture.isLit);
      el.dataset['view'] = JSON.stringify({ eye: picture.camera.eye, target: picture.camera.pivot });
      setMoved(picture.moved);
      mark();
      picture.onDraw();
    };
    picture.onChange = show;
    const size = new ResizeObserver(() => {
      picture.camera.aspect = el.clientWidth / Math.max(1, el.clientHeight);
      show();
    });
    size.observe(el);
    const off = attachControls(el, picture.camera, { hit: (x, y) => picture.hit(x, y), changed: () => (picture.byHand(), camera.touch()), pivoted: show, busy: () => false });
    return () => {
      off();
      size.disconnect();
      picture.onChange = () => undefined;
    };
  }, [picture, mark, camera]);

  // the picture on the screen is named after the state above is in
  useEffect(() => picture.onDraw(), [picture, text]);

  const { refused, toggle } = usePin(name, win?.pinned === true);
  const lut = useMemo(lutBytes, []);
  const press = useRef<readonly [number, number] | null>(null);
  const errors = [
    ...[refused, camera.refused, place.refused].filter((e): e is string => e !== null),
    ...(project?.sceneWindows?.error ? [project.sceneWindows.error] : []),
    ...Object.entries(seen).flatMap(([n, s]) => ('error' in s ? [`${n}: ${s.error}`] : [])),
    ...Object.entries(shown.win?.draw ?? {}).flatMap(([n, o]) => (o.behind ? [`${n}: snapshot ${o.behind.snapshot + 1} is not shown: ${o.behind.reason ?? 'no reason given'}`] : [])),
    ...Object.entries(probes).flatMap(([n, p]) => (p.error ? [`${n}: ${p.error}`] : [])),
  ];
  const coloured = Object.entries(seen).flatMap(([n, s]) => ('part' in s && s.o.field !== null && s.o.range ? [{ n, o: s.o, range: s.o.range, field: s.o.field, at: s.part.at }] : []));
  const patched = Object.entries(seen).flatMap(([n, s]) => ('part' in s && s.o.patches ? [{ n, o: s.o }] : []));
  const over = Object.entries(shown.win?.draw ?? {}).flatMap(([n, o]) => (o.edges_over === undefined ? [] : [`${n}: ${o.edges_over} edges are too many to draw; its faces are shown without them`]));
  return (
    <main className="sc" data-window={name}>
      <h1 className="sr-only">{name}</h1>
      <div
        ref={frame}
        className="sc-frame"
        tabIndex={0}
        role="group"
        aria-label={`3D picture ${name}: ${Object.keys(draw ?? {}).join(', ')}`}
        data-shown={text}
        data-at={at}
        onKeyDown={(e) => {
          if (e.target === e.currentTarget && !e.ctrlKey && !e.altKey && !e.metaKey && picture.key(e.key)) {
            e.preventDefault();
            if (picture.moved) camera.touch();
            else {
              reads.leave();
              back();
            }
          }
        }}
        // a plain click selects the place under it; a drag does not
        onPointerDown={(e) => {
          press.current = e.button === 0 && !e.altKey && !(e.target as Element).closest('button, .sc-label') ? [e.clientX, e.clientY] : null;
        }}
        onPointerUp={(e) => {
          const p = press.current;
          press.current = null;
          if (!p || Math.hypot(e.clientX - p[0], e.clientY - p[1]) > CLICK_PX) return;
          const r = e.currentTarget.getBoundingClientRect();
          const on = picture.hitOn(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2);
          if (on) place.touch({ what: 'select', ...on }, on.at);
        }}
      >
        <Drawing>
          <FieldCanvas surface={null} values={null} range={null} grid={false} forceWebGL={false} onMoved={() => undefined} onBackend={(b) => frame.current && (frame.current.dataset['backend'] = b.kind)}>
            <OnCanvas picture={picture} drawn={drawn} />
          </FieldCanvas>
        </Drawing>
        {shapes.layer}
        <div className="sc-probes" ref={marks}>
          {Object.entries(probes).map(([n, p]) => (
            <div key={n} data-probe={n} data-field={p.field} data-cell={p.cell} data-snapshot={p.snapshot}>
              <i className="sc-dot" />
              <span className="sc-label">
                <b data-words="data">{n}</b>
                <ProbeValue name={n} probe={p} />
              </span>
            </div>
          ))}
          <ReadMarks reads={reads} probes={probes} project={project} stage={shown.stage} />
          {spot && (
            <div data-place="" data-field={place.at ? undefined : chosen?.field} data-cell={place.at ? undefined : chosen?.cell} data-snapshot={place.at ? undefined : chosen?.snapshot}>
              <i className="sc-dot sc-dot--place" />
              <span className="sc-label">
                {!place.at && chosen && (
                  <>
                    <b data-words="data">{placeName(chosen)}</b>
                    {chosen.value !== undefined && <ProbeValue name={placeName(chosen)} probe={asProbe(chosen)} />}
                  </>
                )}
              </span>
            </div>
          )}
        </div>
        <div className="sc-tools">
          {moved && (
            <IconButton
              icon="reset-view"
              label="Reset view"
              onPress={() => {
                if (!reads.leave()) picture.reset();
                back();
              }}
            />
          )}
          <FollowClaude name={name} stage={stage} send={(c) => camera.give(() => send(c))} />
          {toggle}
        </div>
      </div>
      {shown.win?.mesh && <MeshStrip mesh={shown.win.mesh} />}
      {over.map((t) => (
        <p key={t} className="sc-note">
          {t}
        </p>
      ))}
      <ReadList reads={reads} project={project} stage={shown.stage} />
      <RunMarks win={shown.win} states={project?.sceneWindows?.states} />
      <TakenBack stage={stage} send={send} />
      {/* a window of a mesh has no time until it shows a run: the clock would be another window's */}
      {(shown.win?.mesh === undefined || shown.win.mesh.showing === 'run') && <ClockBar shown={shown.stage} stage={stage} project={project} hand={clock} />}
      {coloured.length + patched.length > 0 && (
        <div className="sc-legends">
          {patched.map(({ n, o }) => (
            <PatchLegend key={n} n={n} o={o} lut={lut} />
          ))}
          {coloured.map(({ n, o, range, field, at }) => (
            <div key={n} data-object={n} data-field={field} data-lo={range[0]} data-hi={range[1]}>
              <Legend
                lut={lut}
                quantity={`${n}: ${field}`}
                unit={o.unit ?? ''}
                lo={range[0]}
                hi={range[1]}
                provenance={{
                  prefix: `scene-${n}`,
                  of: (t) => {
                    const asked = 'range' in (scene?.objects[n] ?? {});
                    if (o.mesh !== undefined) return { kind: 'project', source: meshTick({ ...t, mesh: o.mesh, quantity: field, unit: o.unit ?? '', asked, folder: folder ?? '', engine: project?.engine ?? null }) };
                    return {
                      kind: 'number',
                      source: legendTick({ ...t, run: o.run ?? '', quantity: field, unit: o.unit ?? '', range: { kind: 'scene', asked }, snapshot: o.snapshot, of: at.of, step: at.step, time: at.time }),
                    };
                  },
                }}
              />
            </div>
          ))}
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
