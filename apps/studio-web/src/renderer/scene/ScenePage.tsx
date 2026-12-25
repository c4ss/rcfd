// F-1421 (ADR 1533 D8, D9): the window of a scene, `#/window/<name>`. It draws what the engine's window file says, as the
// project state brings it, and holds nothing but what the person does to the picture by hand. One picture with the named
// objects, a legend for each coloured one, the way back to the engine's camera, and the person's pin.
import { Component, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useThree } from '@react-three/fiber';
import type * as THREE from 'three/webgpu';
import type { ProjectState } from '../../shared/project.js';
import type { DrawnObject } from '../../shared/windows.js';
import { cameraAttributes } from '../field/camera.js';
import { lutBytes } from '../field/colormap.js';
import { attachControls } from '../field/controls.js';
import { FieldCanvas, finished } from '../field/FieldCanvas.js';
import { Legend } from '../field/Legend.js';
import { pinWindow, watchProjectState } from '../project/door.js';
import { legendTick } from '../provenance/index.js';
import { IconButton } from '../ui/index.js';
import { IconToggle } from '../ui/IconToggle.js';
import { SlotException } from '../ui/slots.js';
import { loadPart, partKey, type Part } from './load.js';
import { ScenePicture, type Style } from './picture.js';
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

export default function ScenePage({ name }: { readonly name: string }) {
  const [state, setState] = useState<ProjectState | null>(null);
  useEffect(() => watchProjectState(setState), []);
  useEffect(() => {
    document.title = name;
  }, [name]);
  const folder = state?.project?.folder ?? null;
  const win = state?.project?.sceneWindows?.windows.find((w) => w.name === name && w.open);

  const picture = useMemo(() => new ScenePicture(), []);
  const frame = useRef<HTMLDivElement>(null);
  const [moved, setMoved] = useState(false);
  const [seen, setSeen] = useState<Readonly<Record<string, Seen>>>({});
  const text = textOf(seen);
  const shownText = useRef(text);
  shownText.current = text;
  const drawn = useCallback(() => {
    if (frame.current) frame.current.dataset['drawn'] = shownText.current;
  }, []);

  // the camera's state on the frame, for readers and tests, whether or not the window can draw
  useLayoutEffect(() => {
    const el = frame.current!;
    const show = () => {
      Object.assign(el.dataset, cameraAttributes(picture.camera, picture.moved));
      // the attributes above have six digits; these have all
      el.dataset['view'] = JSON.stringify({ eye: picture.camera.eye, target: picture.camera.pivot });
      setMoved(picture.moved);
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
  }, [picture]);

  // the scene: the camera first, then the objects; a change reads only what it changed
  const wanted = useRef(new Map<string, { readonly key: string; style: Style; ready: boolean }>());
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
    for (const [n, o] of Object.entries(draw)) {
      const key = partKey(o);
      const style: Style = { range: o.range, opacity: scene?.objects[n]?.opacity ?? 1 };
      const have = wanted.current.get(n);
      if (have?.key === key) {
        have.style = style;
        // while the part is read the picture shows the one before it: the colours wait for the part
        if (have.ready) {
          picture.style(n, style);
          setSeen((s) => (s[n] ? { ...s, [n]: { ...s[n], o } } : s));
        }
        continue;
      }
      const want = { key, style, ready: false };
      wanted.current.set(n, want);
      const live = () => wanted.current.get(n) === want;
      loadPart(folder, o).then(
        (part) => {
          if (!live()) return;
          want.ready = true;
          picture.put(n, part, want.style);
          setSeen((s) => ({ ...s, [n]: { key, o: { ...o, range: want.style.range }, part } }));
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

  const [refused, setRefused] = useState<string | null>(null);
  const pin = (on: boolean) => void pinWindow(name, on).then((r) => setRefused(r.ok ? null : r.message));
  const lut = useMemo(lutBytes, []);
  const errors = [
    ...(refused === null ? [] : [refused]),
    ...(state?.project?.sceneWindows?.error ? [state.project.sceneWindows.error] : []),
    ...Object.entries(seen).flatMap(([n, s]) => ('error' in s ? [`${n}: ${s.error}`] : [])),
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
        onKeyDown={(e) => {
          if (e.target === e.currentTarget && !e.ctrlKey && !e.altKey && !e.metaKey && picture.key(e.key)) e.preventDefault();
        }}
      >
        <Drawing>
          <FieldCanvas surface={null} values={null} range={null} grid={false} forceWebGL={false} onMoved={() => undefined} onBackend={(b) => frame.current && (frame.current.dataset['backend'] = b.kind)}>
            <OnCanvas picture={picture} drawn={drawn} />
          </FieldCanvas>
        </Drawing>
        <div className="sc-tools">
          {moved && <IconButton icon="reset-view" label="Reset view" onPress={() => picture.reset()} />}
          <IconToggle icon="pin" label="Keep this window open" isSelected={win?.pinned === true} onChange={pin} />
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
