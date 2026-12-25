// F-1421 (ADR 1533 D8, D9): the window of a scene, `#/window/<name>`. It draws what the engine's window file says, as the
// project state brings it, and holds nothing but what the person does to the picture by hand. One picture with the named
// objects, a legend for each coloured one, the way back to the engine's camera, and the person's pin.
// F-1422 (ADR 1543 D5, D6): over the picture the probes, each a mark at its place with its name and value. While a run
// computes the state brings its newest snapshot, and picture and values follow. A window of curves is ./CurvePage.tsx.
import { Component, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useThree } from '@react-three/fiber';
import type * as THREE from 'three/webgpu';
import type { ProjectState } from '../../shared/project.js';
import type { DrawnObject, SceneProbe } from '../../shared/windows.js';
import { cameraAttributes } from '../field/camera.js';
import { lutBytes } from '../field/colormap.js';
import { attachControls } from '../field/controls.js';
import { FieldCanvas, finished } from '../field/FieldCanvas.js';
import { Legend } from '../field/Legend.js';
import { watchProjectState } from '../project/door.js';
import { legendTick } from '../provenance/index.js';
import { IconButton } from '../ui/index.js';
import { SlotException } from '../ui/slots.js';
import { CurvePage } from './CurvePage.js';
import { loadPart, partKey, type Part } from './load.js';
import { spread } from './marks.js';
import { ScenePicture, type Style } from './picture.js';
import { ProbeValue, usePin } from './Probe.js';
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
const NO_PROBES: Readonly<Record<string, SceneProbe>> = {};

/** One read of an object's part; a later snapshot of the same object waits until it is there. */
interface Want {
  readonly key: string;
  style: Style;
  ready: boolean;
  next: DrawnObject | null;
}

const but = (o: DrawnObject): string => partKey({ ...o, snapshot: 0 });

/** The page of a window: its scene, or the curves of another window's probes. */
export default function WindowPage({ name }: { readonly name: string }) {
  const [state, setState] = useState<ProjectState | null>(null);
  useEffect(() => watchProjectState(setState), []);
  useEffect(() => {
    document.title = name;
  }, [name]);
  const win = state?.project?.sceneWindows?.windows.find((w) => w.name === name);
  if (win?.curve) return <CurvePage win={win} error={state?.project?.sceneWindows?.error ?? null} />;
  return <ScenePage name={name} state={state} />;
}

function ScenePage({ name, state }: { readonly name: string; readonly state: ProjectState | null }) {
  const folder = state?.project?.folder ?? null;
  const win = state?.project?.sceneWindows?.windows.find((w) => w.name === name && w.open);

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

  // the marks of the probes follow the camera
  const probes = win?.probes ?? NO_PROBES;
  const held = useRef(probes);
  const marks = useRef<HTMLDivElement>(null);
  const mark = useCallback(() => {
    const all = marks.current;
    const el = frame.current;
    if (!all || !el) return;
    const each = [...all.children].flatMap((c) => {
      const m = c as HTMLElement;
      const p = held.current[m.dataset['probe']!];
      const on = p ? picture.onto2d(p.point) : null;
      m.hidden = on === null;
      return on ? [{ dot: m.children[0] as HTMLElement, label: m.children[1] as HTMLElement, x: ((1 + on[0]) / 2) * el.clientWidth, y: ((1 - on[1]) / 2) * el.clientHeight }] : [];
    });
    const boxes = each.map(({ label, x, y }) => ({ x: x + LABEL_OFF, y: y - label.offsetHeight / 2, w: label.offsetWidth, h: label.offsetHeight }));
    const free = spread(boxes, el.clientWidth, el.clientHeight);
    each.forEach(({ dot, label, x, y }, i) => {
      dot.style.translate = `${x}px ${y}px`;
      label.style.translate = `${free[i]!.x}px ${free[i]!.y}px`;
    });
  }, [picture]);
  useLayoutEffect(() => {
    held.current = probes;
    mark();
  }, [probes, mark]);

  // the camera's state on the frame, for readers and tests, whether or not the window can draw
  useLayoutEffect(() => {
    const el = frame.current!;
    const show = () => {
      Object.assign(el.dataset, cameraAttributes(picture.camera, picture.moved));
      // the attributes above have six digits; these have all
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
    const off = attachControls(el, picture.camera, { hit: (x, y) => picture.hit(x, y), changed: () => picture.byHand(), pivoted: show, busy: () => false });
    return () => {
      off();
      size.disconnect();
      picture.onChange = () => undefined;
    };
  }, [picture, mark]);

  // the scene: the camera first, then the objects; a change reads only what it changed
  const wanted = useRef(new Map<string, Want>());
  const reading = useRef(new Map<string, string>());
  const sent = useRef('');
  const draw = win?.draw;
  const scene = win?.scene;
  const view = win?.view;
  useEffect(() => {
    if (!draw || !view || folder === null) return;
    // the project state comes often; the scene changes seldom
    const text = JSON.stringify([folder, draw, scene, view]);
    if (text === sent.current) return;
    sent.current = text;
    picture.domain(Object.values(draw));
    picture.follow(view);
    for (const n of [...wanted.current.keys()]) {
      if (n in draw) continue;
      wanted.current.delete(n);
      picture.drop(n);
    }
    setSeen((s) => Object.fromEntries(Object.entries(s).filter(([n]) => n in draw)));
    const styleOf = (n: string, o: DrawnObject): Style => ({ range: o.range, opacity: scene?.objects[n]?.opacity ?? 1 });
    for (const [n, o] of Object.entries(draw)) {
      const key = partKey(o);
      const style = styleOf(n, o);
      const have = wanted.current.get(n);
      if (have?.key === key) {
        have.style = style;
        have.next = null;
        // while the part is read the picture shows the one before it: the colours wait for the part
        if (have.ready) {
          picture.style(n, style);
          setSeen((s) => (s[n] ? { ...s, [n]: { ...s[n], o } } : s));
        }
        continue;
      }
      // a run that stores faster than its parts are read: each part read is shown, and then the newest is read
      if (have && !have.ready && reading.current.get(n) === but(o)) {
        have.next = o;
        continue;
      }
      read(n, o, style);
    }
    function read(n: string, o: DrawnObject, style: Style): void {
      const key = partKey(o);
      const want: Want = { key, style, ready: false, next: null };
      wanted.current.set(n, want);
      reading.current.set(n, but(o));
      const live = () => wanted.current.get(n) === want;
      loadPart(folder!, o).then(
        (part) => {
          if (!live()) return;
          want.ready = true;
          picture.put(n, part, want.style);
          setSeen((s) => ({ ...s, [n]: { key, o: { ...o, range: want.style.range }, part } }));
          if (want.next) read(n, want.next, { ...want.style, range: want.next.range });
        },
        (e: unknown) => {
          if (!live()) return;
          // asked again when the scene changes
          wanted.current.delete(n);
          picture.drop(n);
          setSeen((s) => ({ ...s, [n]: { key, o, error: e instanceof Error ? e.message : String(e) } }));
        },
      );
    }
  }, [picture, folder, draw, scene, view]);
  // the picture on the screen is named after the state above is in
  useEffect(() => picture.onDraw(), [picture, text]);

  const { refused, toggle } = usePin(name, win?.pinned === true);
  const lut = useMemo(lutBytes, []);
  const errors = [
    ...(refused === null ? [] : [refused]),
    ...(state?.project?.sceneWindows?.error ? [state.project.sceneWindows.error] : []),
    ...Object.entries(seen).flatMap(([n, s]) => ('error' in s ? [`${n}: ${s.error}`] : [])),
    ...Object.entries(draw ?? {}).flatMap(([n, o]) => (o.behind ? [`${n}: snapshot ${o.behind.snapshot + 1} is not shown: ${o.behind.reason ?? 'no reason given'}`] : [])),
    ...Object.entries(probes).flatMap(([n, p]) => (p.error ? [`${n}: ${p.error}`] : [])),
  ];
  const coloured = Object.entries(seen).flatMap(([n, s]) => ('part' in s && s.o.field !== null && s.o.range ? [{ n, o: s.o, range: s.o.range, field: s.o.field, at: s.part.at }] : []));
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
          if (e.target === e.currentTarget && !e.ctrlKey && !e.altKey && !e.metaKey && picture.key(e.key)) e.preventDefault();
        }}
      >
        <Drawing>
          <FieldCanvas surface={null} values={null} range={null} grid={false} forceWebGL={false} onMoved={() => undefined} onBackend={(b) => frame.current && (frame.current.dataset['backend'] = b.kind)}>
            <OnCanvas picture={picture} drawn={drawn} />
          </FieldCanvas>
        </Drawing>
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
        </div>
        <div className="sc-tools">
          {moved && <IconButton icon="reset-view" label="Reset view" onPress={() => picture.reset()} />}
          {toggle}
        </div>
      </div>
      {coloured.length > 0 && (
        <div className="sc-legends">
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
                  of: (t) => ({
                    kind: 'number',
                    source: legendTick({ ...t, run: o.run, quantity: field, unit: o.unit ?? '', range: { kind: 'scene', asked: 'range' in (scene?.objects[n] ?? {}) }, snapshot: o.snapshot, of: at.of, step: at.step, time: at.time }),
                  }),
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
