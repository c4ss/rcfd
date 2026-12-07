// The field canvas: three.js WebGPURenderer, made and initialised
// asynchronously inside react-three-fiber's Canvas, with three's own WebGL 2 back end as the fallback (named on screen by
// FieldViewport). The surface is coloured on the GPU from the raw scalar: a TSL material maps each corner's stored value
// to its entry of the 256-entry viridis table (./colormap.ts, rcfd-render's map) in the vertex stage and reads the entry
// from a 256 x 1 texture with nearest sampling, unlit, so a pixel is exactly a table colour (no tone mapping, no colour
// space conversion, no MSAA). Everything per frame mutates three.js objects outside React.
//
// The hover readout picks on the CPU against the same triangles (three's Raycaster on the drawn geometry): the triangle's
// owner cell and its stored value. The mesh grid is computed in a worker (./grid.worker.ts) the first time it is shown.
//
// The cut plane is rcfd-render's (`View::clip`): the mesh grid (and the `arrows` prop's segments) keep a fragment
// only where `n . p <= d` (`maskNode`, the same test as the shader of the removed rcfd-render).
// The engine's pictures (`rcfd post derive`, ./glb.ts) are drawn as they come, unmasked: its cut surface in
// place of the surface (coloured by the source triangle's value; the pick names that source triangle), its arrows, an
// iso-surface in place of the surface (coloured by its level through the same table), and streamlines in ink over
// everything. The mesh grid keeps the mask. Nothing here moves the camera.
//
// The camera is ./camera.ts's controller (Unity's scene view: right button to look and fly, middle
// to pan, Alt and left to orbit about the point under the cursor, the wheel toward the cursor), in place of three's
// OrbitControls; a 2D case (`thin`) is drawn by an orthographic camera straight along its thin axis, pan and zoom only.
import { forwardRef, useEffect, useImperativeHandle, useMemo, useRef, useState, type Ref } from 'react';
import { Canvas, useThree } from '@react-three/fiber';
import * as THREE from 'three/webgpu';
import { attribute, dot, float, floor, positionWorld, texture, uniform, varying, vec2, vec3 } from 'three/tsl';
import type { SurfaceData } from '../../shared/data.js';
import { palette } from '../design/tokens.js';
import { onThemeChange, themeHex } from '../theme/theme.js';
import { LUT_SIZE, lutBytes, type ColourRange } from './colormap.js';
import { clipPlane } from './derived.js';
import type { Axis, Cut } from '../../shared/data.js';
import type { EngineCut, EngineIso } from './glb.js';
import { bounds, cornerPositions, cornerScalars, cornerScalarsOf, gridEdges } from './surface.js';
import { drawOnDemand } from '../ui/onDemand.js';
import { FLY_KEYS, ORBIT_KEY_RAD, ViewCamera, ZOOM_KEY, cameraAttributes, flyMove, type Vec3 } from './camera.js';
import type { PreparedSurface } from './prepare.js';
import type { SharedCamera } from './sharedCamera.js';
import { lifetime } from '../../shared/lifetime.js';

export type Backend = { readonly kind: 'webgpu' } | { readonly kind: 'webgl2'; readonly reason: string };

export interface Pick {
  /** Triangle of the drawn surface. */
  readonly triangle: number;
  /** Its owner cell in the stored mesh. */
  readonly cell: number;
  /** The stored value of that cell (the f32 the page received). */
  readonly value: number;
  /** Where the pick ray meets the triangle (mesh coordinates). */
  readonly point?: readonly [number, number, number];
}

export interface BenchResult {
  readonly triangles: number;
  readonly uncapped: boolean;
  readonly frameMs: readonly number[];
  /** Uncapped only: from the draw call to the GPU's end of that frame's work (what a frame costs, without pacing). */
  readonly workMs: readonly number[];
  readonly emptyFrameMs: readonly number[];
}

export interface FieldCanvasApi {
  /** Reset view: the starting orientation, the whole domain framed, the pivot at its centre. */
  reset(): void;
  /** F: the whole domain framed, the orientation kept. */
  frame(): void;
  /** The cell under a point of the page (client coordinates), or null off the surface. */
  pickAt(clientX: number, clientY: number): Pick | null;
  /** The cell at the centre of the view (the keyboard's readout). */
  pickCentre(): Pick | null;
  /** Orbit (pan in 2D), zoom, frame, face on and reset from the keyboard; true when the key was used. */
  key(key: string): boolean;
  /**
   * Face on: looks along the nearest principal axis of the view direction (a 2D case: its thin axis),
   * keeping the point at the centre of the view and the zoom; only the orientation changes.
   */
  faceOn(): void;
  /**
   * The axis the camera looks straight along (within 0.1 degree), and the length of one CSS pixel on the surface's
   * face toward the camera there (in the stored mesh's length unit); null when the view looks along no axis.
   */
  faceScale(): { readonly axis: Axis; readonly perPixel: number; readonly widthPx: number } | null;
  /** P8: orbit one turn per 600 frames, `warm` frames, then `frames` timed frame intervals. */
  bench(options: { warm: number; frames: number; uncapped: boolean }): Promise<BenchResult>;
}

interface FieldCanvasProps {
  /** Null while there is nothing to draw (the canvas, its renderer and device stay). */
  readonly surface: SurfaceData | null;
  /** One value per cell (a cell field), or with `valuesPer` 'triangle' one per triangle of `surface` (its owner cell's). */
  readonly values: Float32Array | null;
  /** What `values` is indexed by (default 'cell'); 'triangle' is src/shared/surface-values.ts's gather. */
  readonly valuesPer?: 'cell' | 'triangle';
  readonly range: ColourRange | null;
  readonly grid: boolean;
  readonly forceWebGL: boolean;
  readonly onBackend: (b: Backend) => void;
  /** The view was moved by the user (true) or reset (false). */
  readonly onMoved: (moved: boolean) => void;
  /** The camera changed (any move, fit or resize), for what is drawn over the view (the scale bar). */
  readonly onView?: () => void;
  /**
   * The first picture of this surface, values and range: drawn, finished on the GPU, and one animation frame later. It
   * names the values drawn, so a host knows which of its fields is on screen (and that the view's handle is set).
   */
  readonly onDrawn?: (values: Float32Array) => void;
  readonly onGridState?: (state: 'off' | 'computing' | 'on') => void;
  /** Rcfd-render's cut plane, or null for none. */
  readonly cut?: Cut | null;
  /** The vector arrows as line segments (./derived.ts `vectorGlyphs`), or null for none. */
  readonly arrows?: Float32Array<ArrayBuffer> | null;
  /**
   * The surface's arrays made off the main thread (./prepare.ts); used when made from `surface`, else the
   * canvas makes them itself (the P8 bench page).
   */
  readonly prepared?: PreparedSurface | null;
  /** The corner scalars of `values` made off the main thread (3 per triangle); else the canvas makes them. */
  readonly scalars?: Float32Array | null;
  /** The engine's cut surface, drawn in place of the surface (null: the surface as stored). */
  readonly engineCut?: EngineCut | null;
  /** The engine's arrows (line segments), drawn unmasked (null: none). */
  readonly engineArrows?: Float32Array<ArrayBuffer> | null;
  /** The engine's iso-surface, drawn in place of the surface (null: none). */
  readonly iso?: EngineIso | null;
  /** The engine's streamlines (line segments), in ink over everything (null: none). */
  readonly streamlines?: Float32Array<ArrayBuffer> | null;
  /** The engine's pictures above are drawn, finished on the GPU, and one animation frame has passed. */
  readonly onPictureDrawn?: (picture: object | null) => void;
  /**
   * The thin axis of a 2D case (one cell thick), or null for 3D. A 2D case is drawn orthographic, straight
   * along that axis, and only pans and zooms.
   */
  readonly thin?: Axis | null;
  /**
   * A camera shared with other views (./sharedCamera.ts): this view publishes the user's moves and
   * resets to it, and follows the others' (absent: the view keeps its own camera, as before).
   */
  readonly shared?: SharedCamera | null | undefined;
}

/** A colour of tokens.ts written to the canvas unchanged (the output does no colour space conversion). */
function raw(hex: string): THREE.Color {
  const n = Number.parseInt(hex.slice(1), 16);
  return new THREE.Color().setRGB(((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255, THREE.LinearSRGBColorSpace);
}

const nextFrame = () => new Promise<number>((done) => requestAnimationFrame(done));

/** Resolves when the GPU has finished the work submitted so far: the queue on WebGPU, a fence polled per frame on WebGL 2. */
async function finished(r: THREE.WebGPURenderer): Promise<void> {
  const b = r.backend;
  // three types neither the WebGPU back end's device nor the WebGL one's context: both are checked here (GPUDevice
  // exists only where WebGPU does, so it is looked at only on the WebGPU back end)
  if (b instanceof THREE.WebGPUBackend) {
    const device: unknown = Reflect.get(b, 'device');
    if (device instanceof GPUDevice) await device.queue.onSubmittedWorkDone();
    return;
  }
  const gl: unknown = Reflect.get(b, 'gl');
  if (gl instanceof WebGL2RenderingContext) await fenceDone(gl);
}

async function fenceDone(gl: WebGL2RenderingContext): Promise<void> {
  const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
  if (!sync) return;
  gl.flush();
  try {
    for (let i = 0; i < 600; i++) {
      const s = gl.clientWaitSync(sync, 0, 0);
      if (s === gl.ALREADY_SIGNALED || s === gl.CONDITION_SATISFIED || s === gl.WAIT_FAILED) return;
      await nextFrame();
    }
  } finally {
    gl.deleteSync(sync);
  }
}

/** Draws now and calls `done` once the GPU has finished it and one animation frame has passed; the result cancels that. */
function drawThen(renderer: THREE.WebGPURenderer, scene: THREE.Scene, cam: THREE.Camera, invalidate: () => void, done: () => void): () => void {
  const life = lifetime();
  renderer.render(scene, cam);
  void finished(renderer)
    .then(nextFrame)
    .then(() => {
      if (life.alive()) done();
    });
  invalidate();
  return () => {
    life.end();
  };
}

/** The table as a 256 x 1 texture: raw bytes, nearest sampling, no colour space, no mipmaps. */
function lutTexture(): THREE.DataTexture {
  const tex = new THREE.DataTexture(lutBytes(), LUT_SIZE, 1, THREE.RGBAFormat, THREE.UnsignedByteType);
  tex.colorSpace = THREE.NoColorSpace;
  tex.magFilter = THREE.NearestFilter;
  tex.minFilter = THREE.NearestFilter;
  tex.generateMipmaps = false;
  tex.flipY = false;
  tex.needsUpdate = true;
  return tex;
}

/** Rcfd-render's cut plane as uniforms shared by every material: `on`, the normal `n` and `d`, and the mask. */
function clipUniforms() {
  const on = uniform(0);
  const n = uniform(new THREE.Vector3(1, 0, 0));
  const d = uniform(0);
  // rcfd-render's shader discards where `dot(u.clip.xyz, v.world) > u.clip.w`; this keeps the rest: the mask is true
  // where a fragment is kept (`n . p <= d`, or no cut)
  const mask = on.lessThan(float(0.5)).or(dot(vec3(n), positionWorld).lessThanEqual(d));
  return { on, n, d, mask };
}

/**
 * The TSL material: in the vertex stage k = floor(clamp((scalar - lo) * inv, 0, 1) * 255 + 0.5), passed flat (every
 * corner of a triangle has its cell's value), then the texel at k. `lutIndex` of ./colormap.ts is the same arithmetic.
 */
function fieldMaterial(lut: THREE.DataTexture) {
  const lo = uniform(0);
  const inv = uniform(1);
  const k = floor(attribute('scalar', 'float').sub(lo).mul(inv).clamp(0, 1).mul(LUT_SIZE - 1).add(0.5));
  const entry = varying(k, 'vLutEntry').setInterpolation(THREE.InterpolationSamplingType.FLAT);
  const material = new THREE.MeshBasicNodeMaterial();
  material.colorNode = texture(lut, vec2(entry.add(0.5).div(LUT_SIZE), 0.5)).rgb;
  material.side = THREE.DoubleSide;
  // the mesh grid's lines lie on the surface: push the surface back a little so they win the depth test
  material.polygonOffset = true;
  material.polygonOffsetFactor = 1;
  material.polygonOffsetUnits = 1;
  return { material, lo, inv };
}

function hiddenLines(material: THREE.LineBasicNodeMaterial): THREE.LineSegments<THREE.BufferGeometry, THREE.LineBasicNodeMaterial> {
  const l = new THREE.LineSegments(new THREE.BufferGeometry(), material);
  l.visible = false;
  return l;
}

/** The three.js objects of the canvas, made once. */
function sceneObjects() {
  const lut = lutTexture();
  const clip = clipUniforms();
  // The surface is not masked: a cut surface is the engine's (engineCut), drawn in its place
  const mat = fieldMaterial(lut);
  const mesh = new THREE.Mesh(new THREE.BufferGeometry(), mat.material);
  // The overlays drawn on the field (mesh grid, arrows) keep DESIGN.md's light values in every theme: they sit
  // on the colour map, which is the same in every theme, not on the theme's ground
  const gridMaterial = new THREE.LineBasicNodeMaterial({ color: raw(palette.white), transparent: true, opacity: 0.38, depthWrite: false });
  gridMaterial.maskNode = clip.mask;
  // The vector arrows, deep ink like the other annotations of the field (DESIGN.md Field view), opaque
  const arrowMaterial = new THREE.LineBasicNodeMaterial({ color: raw(palette.ink) });
  arrowMaterial.maskNode = clip.mask;
  // The engine's pictures, unmasked (the engine cut them): its cut surface and iso-surface in the field's
  // table, its arrows in deep ink, its streamlines in deep ink drawn over the surface (they run inside it)
  const engineMat = fieldMaterial(lut);
  const cutMesh = new THREE.Mesh(new THREE.BufferGeometry(), engineMat.material);
  cutMesh.visible = false;
  const isoMesh = new THREE.Mesh(new THREE.BufferGeometry(), engineMat.material);
  isoMesh.visible = false;
  const streamLines = hiddenLines(new THREE.LineBasicNodeMaterial({ color: raw(palette.ink), depthTest: false }));
  streamLines.renderOrder = 2;
  return {
    lut,
    clip,
    mat,
    mesh,
    lines: hiddenLines(gridMaterial),
    arrowLines: hiddenLines(arrowMaterial),
    engineMat,
    cutMesh,
    isoMesh,
    engineArrowLines: hiddenLines(new THREE.LineBasicNodeMaterial({ color: raw(palette.ink) })),
    streamLines,
  };
}

type Objects = ReturnType<typeof sceneObjects>;
type Cam = THREE.PerspectiveCamera | THREE.OrthographicCamera;

function replaceGeometry(o: THREE.Mesh | THREE.LineSegments, g: THREE.BufferGeometry): void {
  const old = o.geometry;
  o.geometry = g;
  old.dispose();
}

function lineGeometry(seg: Float32Array<ArrayBuffer> | null): THREE.BufferGeometry {
  const g = new THREE.BufferGeometry();
  if (seg && seg.length > 0) g.setAttribute('position', new THREE.BufferAttribute(seg, 3));
  return g;
}

/** Line segments onto `l`, shown when there are any and `show`. */
function setLines(l: THREE.LineSegments, seg: Float32Array<ArrayBuffer> | null, show: boolean): void {
  replaceGeometry(l, lineGeometry(seg));
  l.visible = show && seg !== null && seg.length > 0;
}

/** The engine's cut surface: each corner takes the scalar of its source triangle in `from`, the surface's corner scalars. */
function cutGeometry(ec: EngineCut, from: Float32Array | null): THREE.BufferGeometry {
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(ec.positions, 3));
  const sc = new Float32Array(3 * ec.source.length);
  if (from) for (const [i, t] of ec.source.entries()) sc.fill(from[3 * t] ?? 0, 3 * i, 3 * i + 3);
  g.setAttribute('scalar', new THREE.BufferAttribute(sc, 1));
  g.computeBoundingSphere();
  return g;
}

function isoGeometry(iso: EngineIso): THREE.BufferGeometry {
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.BufferAttribute(iso.positions, 3));
  g.setAttribute('scalar', new THREE.BufferAttribute(iso.values, 1));
  g.computeBoundingSphere();
  return g;
}

interface EnginePictures {
  readonly engineCut: EngineCut | null;
  readonly engineArrows: Float32Array<ArrayBuffer> | null;
  readonly iso: EngineIso | null;
  readonly streamlines: Float32Array<ArrayBuffer> | null;
}

/**
 * The engine's pictures onto the objects when `drawable`. The cut surface's corners take the scalar of their source
 * triangle (`scalar`, the surface's), so it is coloured as the surface it was cut from; the iso-surface's corners take
 * the engine's value (its level) through the same range.
 */
function showEngine(o: Objects, p: EnginePictures, drawable: boolean, scalar: Float32Array | null): void {
  const { engineCut, iso } = p;
  if (engineCut && drawable) replaceGeometry(o.cutMesh, cutGeometry(engineCut, scalar));
  o.cutMesh.visible = engineCut !== null && drawable && !iso;
  if (iso && drawable) replaceGeometry(o.isoMesh, isoGeometry(iso));
  o.isoMesh.visible = iso !== null && drawable;
  setLines(o.engineArrowLines, p.engineArrows, drawable);
  setLines(o.streamLines, p.streamlines, drawable);
}

/** The controller's state onto a three.js camera. */
function applyCamera(c: Cam, view: ViewCamera): void {
  c.position.set(...view.eye);
  c.quaternion.set(...view.rot);
  const { near, far } = view.clip;
  c.near = near;
  c.far = far;
  if (c instanceof THREE.OrthographicCamera) {
    const h = view.height / 2;
    c.left = -h * view.aspect;
    c.right = h * view.aspect;
    c.top = h;
    c.bottom = -h;
    c.zoom = 1;
  } else {
    c.fov = view.fov;
    c.aspect = view.aspect;
  }
  c.updateProjectionMatrix();
  c.updateMatrixWorld();
}

/** What the input, the handle and the effects share: the view, and what follows a change of it. */
interface ViewControl {
  readonly view: ViewCamera;
  /** Whether the user has moved the view since it was fitted (a resize refits an unmoved view). */
  moved: boolean;
  /** The view has a domain (its moves are shared from then on). */
  framed: boolean;
  /** The P8 bench drives the camera itself: no input meanwhile. */
  benching: boolean;
  /** Marks the view moved by the user (true) or reset (false), and reports it. */
  setMoved(m: boolean): void;
  /** The controller's state onto the three.js camera, its data attributes on the canvas, and a new frame. */
  apply(): void;
  /** The user's move or reset of this view, to the views sharing its camera (once it has a domain). */
  share(): void;
  /**
   * The point of the drawn picture under a point of the view (normalised device coordinates), or null: the engine's cut
   * surface or iso-surface where one stands in for the surface, else the surface.
   */
  hitAt(x: number, y: number): Vec3 | null;
}

/** What the control reads of the latest render. */
interface Latest {
  readonly cam: Cam;
  readonly invalidate: () => void;
  readonly onMoved: (moved: boolean) => void;
  readonly onView: (() => void) | undefined;
  readonly shared: SharedCamera | null;
}

function viewControl(view: ViewCamera, renderer: THREE.WebGPURenderer, o: Objects, latest: { readonly current: Latest }): ViewControl {
  const ctl: ViewControl = {
    view,
    moved: false,
    framed: false,
    benching: false,
    setMoved(m) {
      ctl.moved = m;
      latest.current.onMoved(m);
    },
    apply() {
      applyCamera(latest.current.cam, view);
      Object.assign(renderer.domElement.dataset, cameraAttributes(view, ctl.moved));
      latest.current.invalidate();
      latest.current.onView?.();
    },
    share() {
      if (ctl.framed) latest.current.shared?.publish(view, ctl.moved);
    },
    hitAt(x, y) {
      const rc = new THREE.Raycaster();
      rc.setFromCamera(new THREE.Vector2(x, y), latest.current.cam);
      const hit = rc.intersectObjects([o.cutMesh, o.isoMesh, o.mesh].filter((m) => m.visible), false)[0];
      return hit ? [hit.point.x, hit.point.y, hit.point.z] : null;
    },
  };
  return ctl;
}

/** A change the user made: marked moved, applied and shared. */
function userChanged(ctl: ViewControl): void {
  if (!ctl.moved) ctl.setMoved(true);
  ctl.apply();
  ctl.share();
}

function listen<K extends keyof HTMLElementEventMap>(el: HTMLElement, type: K, fn: (e: HTMLElementEventMap[K]) => void, options?: AddEventListenerOptions): () => void {
  el.addEventListener(type, fn, options);
  return () => {
    el.removeEventListener(type, fn, options);
  };
}

/** W A S D, Q and E fly while the right button looks (Shift faster): `start` listens, `stop` ends the flight. */
function flyKeys(view: ViewCamera, changed: () => void) {
  const held = new Set<string>();
  let fast = false;
  let raf = 0;
  let last = 0;
  const loop = (t: number) => {
    raf = 0;
    if (held.size === 0) return;
    const dt = Math.min(0.1, Math.max(0, (t - last) / 1000));
    last = t;
    if (view.fly(flyMove(held), dt, fast)) changed();
    raf = requestAnimationFrame(loop);
  };
  const onKey = (e: KeyboardEvent) => {
    fast = e.shiftKey;
    if (!FLY_KEYS.has(e.code)) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.type === 'keyup') held.delete(e.code);
    else if (!held.has(e.code)) {
      held.add(e.code);
      if (!raf) {
        last = performance.now();
        raf = requestAnimationFrame(loop);
      }
    }
  };
  return {
    start() {
      window.addEventListener('keydown', onKey, true);
      window.addEventListener('keyup', onKey, true);
    },
    stop() {
      held.clear();
      cancelAnimationFrame(raf);
      raf = 0;
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('keyup', onKey, true);
    },
  };
}

/**
 * Alt used for an orbit drag does not also move the focus to the window's menu bar when it is let go. Electron toggles
 * the menu bar on an Alt key-up the page did not handle, so the page handles (prevents) that one key-up; a plain Alt
 * press and release still reaches the menu.
 */
function altSwallow(el: HTMLElement) {
  let dragged = false;
  const onAlt = (e: KeyboardEvent) => {
    if (e.key !== 'Alt') return;
    if (e.type === 'keydown') {
      if (!e.repeat) dragged = false;
    } else if (dragged) {
      dragged = false;
      e.preventDefault();
      el.dataset['cameraAltSwallowed'] = String(Number(el.dataset['cameraAltSwallowed'] ?? '0') + 1);
    }
  };
  window.addEventListener('keydown', onAlt, true);
  window.addEventListener('keyup', onAlt, true);
  return {
    orbitStarted() {
      dragged = true;
    },
    detach() {
      window.removeEventListener('keydown', onAlt, true);
      window.removeEventListener('keyup', onAlt, true);
    },
  };
}

type DragMode = 'look' | 'pan' | 'orbit';

/** A 2D case pans with the middle or right button; 3D looks with the right, pans with the middle, orbits with Alt and left. */
function dragModeOf(e: PointerEvent, ortho: boolean): DragMode | null {
  if (ortho) return e.button === 1 || e.button === 2 ? 'pan' : null;
  if (e.button === 2) return 'look';
  if (e.button === 1) return 'pan';
  return e.button === 0 && e.altKey ? 'orbit' : null;
}

/** Pixels per wheel delta unit, by `deltaMode` (pixel, line, page). */
const WHEEL_PX = [1, 16, 100] as const;

/**
 * The pointer and the fly keys (Unity's scene view). Hold the right button: look, and W A S D, Q and E fly
 * (Shift faster); the middle button pans; Alt and the left button orbit about the point under the cursor (else the
 * pivot); the wheel dollies toward the point under the cursor; a double-click puts the pivot there. A 2D case pans with
 * the middle or right button and zooms with the wheel. The plain left button is the readout's (FieldViewport).
 */
function attachCameraInput(el: HTMLCanvasElement, ctl: ViewControl): () => void {
  const { view } = ctl;
  let drag: { mode: DragMode; id: number; x: number; y: number } | null = null;
  const fly = flyKeys(view, () => userChanged(ctl));
  const alt = altSwallow(el);
  const ndc = (e: { clientX: number; clientY: number }): [number, number] => {
    const r = el.getBoundingClientRect();
    return [((e.clientX - r.left) / Math.max(1, r.width)) * 2 - 1, -(((e.clientY - r.top) / Math.max(1, r.height)) * 2 - 1)];
  };
  const onDown = (e: PointerEvent) => {
    const mode = ctl.benching || drag ? null : dragModeOf(e, view.ortho);
    if (!mode) return;
    e.preventDefault();
    if (mode === 'orbit') {
      alt.orbitStarted();
      const p = ctl.hitAt(...ndc(e));
      if (p) view.setPivot(p);
    }
    drag = { mode, id: e.pointerId, x: e.clientX, y: e.clientY };
    el.setPointerCapture(e.pointerId);
    el.dataset['cameraDrag'] = mode;
    if (mode === 'look') fly.start();
  };
  const onMove = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.id) return;
    const dx = e.clientX - drag.x;
    const dy = e.clientY - drag.y;
    drag.x = e.clientX;
    drag.y = e.clientY;
    if (dx === 0 && dy === 0) return;
    if (drag.mode === 'look') view.look(dx, dy);
    else if (drag.mode === 'orbit') view.orbit(dx, dy);
    else view.pan(dx, dy, el.clientHeight);
    userChanged(ctl);
  };
  const onUp = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.id) return;
    if (el.hasPointerCapture(e.pointerId)) el.releasePointerCapture(e.pointerId);
    if (drag.mode === 'look') fly.stop();
    drag = null;
    delete el.dataset['cameraDrag'];
  };
  const onWheel = (e: WheelEvent) => {
    if (ctl.benching) return;
    e.preventDefault();
    const [x, y] = ndc(e);
    view.wheel(e.deltaY * (WHEEL_PX[e.deltaMode] ?? 1), x, y, ctl.hitAt(x, y));
    userChanged(ctl);
  };
  const onDouble = (e: MouseEvent) => {
    const p = ctl.benching || e.button !== 0 ? null : ctl.hitAt(...ndc(e));
    if (!p) return;
    view.setPivot(p);
    ctl.apply();
    ctl.share();
  };
  const off = [
    listen(el, 'pointerdown', onDown),
    listen(el, 'pointermove', onMove),
    listen(el, 'pointerup', onUp),
    listen(el, 'pointercancel', onUp),
    listen(el, 'wheel', onWheel, { passive: false }),
    listen(el, 'dblclick', onDouble),
    listen(el, 'contextmenu', (e) => e.preventDefault()),
    // the middle button's autoscroll is the browser's default of its mousedown
    listen(el, 'mousedown', (e) => {
      if (e.button === 1) e.preventDefault();
    }),
  ];
  return () => {
    fly.stop();
    alt.detach();
    for (const f of off) f();
  };
}

/** What the handle reads of the scene. */
interface ApiScene {
  readonly ctl: ViewControl;
  readonly cam: Cam;
  readonly renderer: THREE.WebGPURenderer;
  readonly scene: THREE.Scene;
  readonly o: Objects;
  readonly surface: SurfaceData | null;
  readonly values: Float32Array | null;
  readonly valuesPer: 'cell' | 'triangle';
  readonly engineCut: () => EngineCut | null;
}

/** The surface triangle under NDC x, y and the hit, on the engine's cut surface (its source triangle) or the surface. */
function hitTriangle(a: ApiScene, x: number, y: number): { triangle: number; hit: THREE.Intersection } | null {
  const raycaster = new THREE.Raycaster();
  raycaster.setFromCamera(new THREE.Vector2(x, y), a.cam);
  const ec = a.engineCut();
  const onCut = ec !== null && a.o.cutMesh.visible;
  if (!onCut && !a.o.mesh.visible) return null;
  const hit = raycaster.intersectObject(onCut ? a.o.cutMesh : a.o.mesh, false)[0];
  if (hit?.faceIndex == null) return null;
  // the readout names the surface triangle the hit piece of the engine's cut surface was cut from
  const triangle = onCut ? ec.source[hit.faceIndex] : hit.faceIndex;
  return triangle === undefined ? null : { triangle, hit };
}

function pickNdc(a: ApiScene, x: number, y: number): Pick | null {
  const { surface, values } = a;
  const h = surface && values ? hitTriangle(a, x, y) : null;
  if (!h || !surface || !values) return null;
  const cell = surface.cells[h.triangle];
  if (cell === undefined) return null;
  // Surface values are the owner cell's value at the triangle's index
  const value = a.valuesPer === 'triangle' ? values[h.triangle] : values[cell];
  if (value === undefined) return null;
  return { triangle: h.triangle, cell, value, point: [h.hit.point.x, h.hit.point.y, h.hit.point.z] };
}

/** P8: the bench drives the perspective camera itself (z up), with the input off; then the view is reset. */
async function bench(a: ApiScene, { warm, frames, uncapped }: { warm: number; frames: number; uncapped: boolean }, reset: () => void): Promise<BenchResult> {
  const { cam, renderer, scene } = a;
  a.ctl.benching = true;
  const target = new THREE.Vector3(...a.ctl.view.pivot);
  const start = cam.position.clone().sub(target);
  cam.up.set(0, 0, 1);
  const radius = Math.hypot(start.x, start.y);
  const height = start.z;
  const empty: number[] = [];
  let last = await nextFrame();
  for (let i = 0; i < 240; i++) {
    const t = await nextFrame();
    empty.push(t - last);
    last = t;
  }
  const out: number[] = [];
  const work: number[] = [];
  let prev = 0;
  for (let f = 0; f < warm + frames + 1; f++) {
    const stamp = await nextFrame();
    const angle = (2 * Math.PI * f) / 600;
    cam.position.set(target.x + radius * Math.cos(angle), target.y + radius * Math.sin(angle), target.z + height);
    cam.lookAt(target);
    const t0 = performance.now();
    renderer.render(scene, cam);
    if (uncapped) {
      await finished(renderer);
      if (f > warm) work.push(performance.now() - t0);
    }
    if (f > warm) out.push(stamp - prev);
    prev = stamp;
  }
  await finished(renderer);
  a.ctl.benching = false;
  reset();
  return { triangles: a.surface ? a.surface.cells.length : 0, uncapped, frameMs: out, workMs: work, emptyFrameMs: empty };
}

/** The keyboard's arrows: a 2D case pans (a twentieth of the view's height a key); 3D orbits ORBIT_KEY_RAD. */
const ARROW_KEYS: Readonly<Record<string, readonly [number, number]>> = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] };

function makeApi(a: ApiScene): FieldCanvasApi {
  const { ctl, renderer } = a;
  const { view } = ctl;
  const changed = () => userChanged(ctl);
  const reset = () => {
    if (!a.surface) return;
    view.reset();
    ctl.setMoved(false);
    ctl.apply();
    ctl.share();
  };
  const moves: Readonly<Record<string, () => void>> = {
    '+': () => view.zoom(1 / ZOOM_KEY),
    '=': () => view.zoom(1 / ZOOM_KEY),
    '-': () => view.zoom(ZOOM_KEY),
    F: () => view.frame(),
    O: () => view.faceOn(),
  };
  const arrow = ([dx, dy]: readonly [number, number]) => {
    const el = renderer.domElement;
    const step = el.clientHeight / 20;
    if (view.ortho) view.pan(dx * step, dy * step, el.clientHeight);
    else view.orbit(-dx, dy, ORBIT_KEY_RAD);
  };
  return {
    reset,
    frame() {
      if (!a.surface) return;
      view.frame();
      changed();
    },
    faceOn() {
      if (!a.surface) return;
      view.faceOn();
      changed();
    },
    faceScale() {
      const el = renderer.domElement;
      const f = view.faceScale(el.clientHeight);
      return f ? { ...f, widthPx: el.clientWidth } : null;
    },
    pickAt(clientX, clientY) {
      const r = renderer.domElement.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) return null;
      return pickNdc(a, ((clientX - r.left) / r.width) * 2 - 1, -(((clientY - r.top) / r.height) * 2 - 1));
    },
    pickCentre: () => pickNdc(a, 0, 0),
    key(key) {
      if (!a.surface) return false;
      // a letter as the shortcut table spells it (upper case)
      const k = key.length === 1 ? key.toUpperCase() : key;
      if (k === 'Home' || k === '0') {
        reset();
        return true;
      }
      const d = ARROW_KEYS[k];
      const move = moves[k];
      if (d) arrow(d);
      else if (move) move();
      else return false;
      changed();
      return true;
    },
    bench: (options) => bench(a, options, reset),
  };
}

interface SceneProps extends Omit<FieldCanvasProps, 'forceWebGL' | 'onBackend'> {
  readonly apiRef: Ref<FieldCanvasApi>;
  readonly renderer: THREE.WebGPURenderer;
}

let gridIds = 0;

/** The mesh grid's segments of `surface`, computed in a worker (here where there is none); `show` gets them. */
function computeGrid(surface: SurfaceData, show: (segments: Float32Array) => void): () => void {
  let worker: Worker | null = null;
  try {
    worker = new Worker(new URL('./grid.worker.ts', import.meta.url), { type: 'module' });
  } catch {
    worker = null;
  }
  const id = ++gridIds;
  if (!worker) {
    show(gridEdges(surface));
    return () => undefined;
  }
  const w = worker;
  w.onmessage = (e: MessageEvent<{ id: number; segments: Float32Array }>) => {
    if (e.data.id === id) show(e.data.segments);
    w.terminate();
  };
  w.onerror = () => {
    w.terminate();
    show(gridEdges(surface));
  };
  // copies: the surface stays with the page
  w.postMessage({ id, points: surface.points.slice(), triangles: surface.triangles.slice(), cells: surface.cells.slice() });
  return () => {
    w.terminate();
  };
}

/** The mesh grid: computed once per surface, in a worker. */
function useMeshGrid(lines: THREE.LineSegments, grid: boolean, surface: SurfaceData | null, invalidate: () => void, onGridState: SceneProps['onGridState']) {
  const gridFor = useRef<SurfaceData | null>(null);
  const report = useRef(onGridState);
  report.current = onGridState;
  useEffect(() => {
    gridFor.current = null;
  }, [surface]);
  useEffect(() => {
    if (!grid || !surface || gridFor.current === surface) {
      lines.visible = grid && surface !== null;
      report.current?.(lines.visible ? 'on' : 'off');
      invalidate();
      return;
    }
    const life = lifetime();
    report.current?.('computing');
    const stop = computeGrid(surface, (segments) => {
      if (!life.alive()) return;
      const g = new THREE.BufferGeometry();
      g.setAttribute('position', new THREE.BufferAttribute(segments, 3));
      replaceGeometry(lines, g);
      lines.visible = true;
      gridFor.current = surface;
      report.current?.('on');
      invalidate();
    });
    return () => {
      life.end();
      stop();
    };
  }, [grid, surface, lines, invalidate]);
}

/** What the surface's effects share: its corner scalars, whether its values are in, whether an engine picture hides it. */
interface SurfaceState {
  scalar: { readonly attr: THREE.BufferAttribute; readonly array: Float32Array<ArrayBuffer> } | null;
  ready: boolean;
  hidden: boolean;
}

/** The surface's geometry: positions, an empty scalar per corner, and its bounds (made off the main thread or here). */
function surfaceGeometry(surface: SurfaceData, prep: PreparedSurface | null): { geometry: THREE.BufferGeometry; scalar: NonNullable<SurfaceState['scalar']> } {
  const g = new THREE.BufferGeometry();
  const array = new Float32Array(surface.triangles.length);
  const attr = new THREE.BufferAttribute(array, 1);
  g.setAttribute('position', new THREE.BufferAttribute(prep ? prep.positions : cornerPositions(surface), 3));
  g.setAttribute('scalar', attr);
  if (prep) {
    g.boundingSphere = new THREE.Sphere(new THREE.Vector3(...prep.centre), prep.radius);
    g.boundingBox = new THREE.Box3(new THREE.Vector3(...prep.min), new THREE.Vector3(...prep.max));
  } else {
    g.computeBoundingSphere();
    g.computeBoundingBox();
  }
  return { geometry: g, scalar: { attr, array } };
}

/** The canvas's perspective camera (3D) and an orthographic one for a 2D case, both following ./camera.ts's controller. */
function useCameras(thin: Axis | null) {
  const { camera, set } = useThree();
  const [persp] = useState(() => (camera instanceof THREE.PerspectiveCamera ? camera : new THREE.PerspectiveCamera(30, 1, 0.01, 1000)));
  // react-three-fiber leaves a manual camera's projection alone on a resize (this file sets it)
  const ortho = useMemo(() => Object.assign(new THREE.OrthographicCamera(-1, 1, 1, -1, 0.01, 100), { manual: true }), []);
  const cam: Cam = thin !== null ? ortho : persp;
  const [view] = useState(() => new ViewCamera(persp.fov));
  useEffect(() => {
    set({ camera: cam });
  }, [cam, set]);
  return { cam, view };
}

interface Drawing {
  readonly o: Objects;
  readonly ctl: ViewControl;
  readonly st: SurfaceState;
  readonly renderer: THREE.WebGPURenderer;
  readonly cam: Cam;
  readonly latest: { readonly current: Latest };
}

/** The surface: new geometry and a fitted view; then its values and range, and the first picture of them. */
function useSurface(d: Drawing, p: SceneProps, prep: PreparedSurface | null, aspect: number) {
  const { o, ctl, st, renderer, cam, latest } = d;
  const { surface, values, range, scalars, valuesPer = 'cell', thin = null } = p;
  const { scene, invalidate } = useThree();
  const prepRef = useRef(prep);
  prepRef.current = prep;
  const aspectRef = useRef(aspect);
  aspectRef.current = aspect;
  useEffect(() => {
    o.lines.visible = false;
    o.mesh.visible = false; // until its values are in
    st.ready = false;
    if (!surface) {
      ctl.framed = false;
      invalidate();
      return;
    }
    const { geometry, scalar } = surfaceGeometry(surface, prepRef.current);
    replaceGeometry(o.mesh, geometry);
    st.scalar = scalar;
    replaceGeometry(o.lines, new THREE.BufferGeometry());
    ctl.view.aspect = aspectRef.current;
    ctl.view.setDomain(prepRef.current ?? bounds(surface.points), thin);
    ctl.framed = true;
    // The pose the user left the views sharing this camera in, if any (else framed, as before)
    ctl.setMoved(latest.current.shared?.adopt(ctl.view) === true);
    ctl.apply();
    // `prep` is made from `surface` (a new surface comes with its own); a 2D case's thin axis comes with its surface
  }, [surface, thin, o, ctl, st, latest, invalidate]);

  const onDrawn = useRef(p.onDrawn);
  onDrawn.current = p.onDrawn;
  useEffect(() => {
    const sc = st.scalar;
    if (!surface || !values || !range || !sc) return;
    if (scalars && scalars.length === sc.array.length) sc.array.set(scalars);
    else if (valuesPer === 'triangle') cornerScalarsOf(values, sc.array);
    else cornerScalars(surface.cells, values, sc.array);
    sc.attr.needsUpdate = true;
    o.mat.lo.value = range.loF32;
    o.mat.inv.value = range.invF32;
    st.ready = true;
    o.mesh.visible = !st.hidden;
    // onDrawn is read when the picture is done; a new callback alone does not redraw
    return drawThen(renderer, scene, cam, invalidate, () => onDrawn.current?.(values));
  }, [surface, values, valuesPer, scalars, range, o, st, renderer, scene, cam, invalidate]);
}

/** The engine's pictures in place of the surface or over it, then the report that they are drawn. */
function useEnginePictures(d: Drawing, p: SceneProps) {
  const { o, st, renderer, cam } = d;
  const { surface, values, range, scalars, engineCut = null, engineArrows = null, iso = null, streamlines = null } = p;
  const { scene, invalidate } = useThree();
  const onPictureDrawn = useRef(p.onPictureDrawn);
  onPictureDrawn.current = p.onPictureDrawn;
  useEffect(() => {
    const drawable = surface !== null && values !== null && range !== null;
    if (range) {
      o.engineMat.lo.value = range.loF32;
      o.engineMat.inv.value = range.invF32;
    }
    showEngine(o, { engineCut, engineArrows, iso, streamlines }, drawable, st.scalar?.array ?? null);
    // the surface goes while the engine's picture stands in for it (it is shown once its values are in)
    o.mesh.visible = st.ready && !st.hidden;
    const picture = engineCut ?? iso ?? engineArrows ?? streamlines;
    return drawThen(renderer, scene, cam, invalidate, () => onPictureDrawn.current?.(drawable ? picture : null));
    // `values` and `scalars` change the cut surface's colours
  }, [engineCut, engineArrows, iso, streamlines, surface, values, scalars, range, o, st, renderer, scene, cam, invalidate]);
}

/** The cut plane's uniforms (rcfd-render's (n, d)) and the vector arrows. */
function useOverlays(o: Objects, cut: Cut | null, arrows: Float32Array<ArrayBuffer> | null) {
  const { invalidate } = useThree();
  useEffect(() => {
    if (cut) {
      const { n, d } = clipPlane(cut);
      o.clip.n.value.set(n[0], n[1], n[2]);
      o.clip.d.value = d;
      o.clip.on.value = 1;
    } else o.clip.on.value = 0;
    invalidate();
  }, [cut, o, invalidate]);
  useEffect(() => {
    setLines(o.arrowLines, arrows, true);
    invalidate();
  }, [arrows, o, invalidate]);
}

/** The objects in the scene while the canvas lives, and the ground in the theme's colour. */
function useSceneSetup(o: Objects, renderer: THREE.WebGPURenderer) {
  const { scene, invalidate } = useThree();
  useEffect(() => {
    const all = [o.mesh, o.lines, o.arrowLines, o.cutMesh, o.isoMesh, o.engineArrowLines, o.streamLines];
    scene.add(...all);
    return () => {
      scene.remove(...all);
      for (const x of all) {
        x.geometry.dispose();
        x.material.dispose();
      }
      o.lut.dispose();
    };
  }, [scene, o]);
  // The viewport's ground follows the theme, drawn again at once
  useEffect(
    () =>
      onThemeChange(() => {
        renderer.setClearColor(raw(themeHex('silver-wash')), 1);
        invalidate();
      }),
    [renderer, invalidate],
  );
}

/** Another view's move or reset of the shared camera, onto this one; a resize frames an unmoved view again. */
function useViewFollow(ctl: ViewControl, shared: SharedCamera | null, aspect: number, cam: Cam, surface: SurfaceData | null) {
  const { view } = ctl;
  useEffect(() => {
    if (!shared) return;
    return shared.follow((from) => {
      if (from === view) return;
      if (shared.adopt(view)) {
        if (!ctl.moved) ctl.setMoved(true);
      } else {
        view.reset();
        if (ctl.moved) ctl.setMoved(false);
      }
      ctl.apply();
    });
  }, [shared, view, ctl]);
  useEffect(() => {
    view.aspect = aspect;
    if (surface && !ctl.moved) view.reset();
    ctl.apply();
  }, [aspect, cam, view, ctl, surface]);
}

function Scene(p: SceneProps) {
  const { surface, values, renderer, shared = null, thin = null } = p;
  // The arrays made off the main thread, when they belong to this surface
  const prep = p.prepared?.surface === surface ? p.prepared : null;
  const { invalidate, size } = useThree();
  const { cam, view } = useCameras(thin);
  const [o] = useState(sceneObjects);
  const latest = useRef<Latest>({ cam, onMoved: p.onMoved, onView: p.onView, shared, invalidate });
  latest.current = { cam, onMoved: p.onMoved, onView: p.onView, shared, invalidate };
  const [ctl] = useState(() => viewControl(view, renderer, o, latest));
  const [st] = useState<SurfaceState>(() => ({ scalar: null, ready: false, hidden: false }));
  // the stored surface is hidden while the engine's cut or iso-surface stands in for it
  st.hidden = p.engineCut != null || p.iso != null;
  const engineCut = useRef(p.engineCut ?? null);
  engineCut.current = p.engineCut ?? null;
  const aspect = size.width / Math.max(1, size.height);
  const d: Drawing = { o, ctl, st, renderer, cam, latest };

  useSceneSetup(o, renderer);
  useOverlays(o, p.cut ?? null, p.arrows ?? null);
  useEffect(() => attachCameraInput(renderer.domElement, ctl), [renderer, ctl]);
  useSurface(d, p, prep, aspect);
  useEnginePictures(d, p);
  useMeshGrid(o.lines, p.grid, surface, invalidate, p.onGridState);
  useViewFollow(ctl, shared, aspect, cam, surface);
  const valuesPer = p.valuesPer ?? 'cell';
  const { scene } = useThree();
  useImperativeHandle(
    p.apiRef,
    () => makeApi({ ctl, cam, renderer, scene, o, surface, values, valuesPer, engineCut: () => engineCut.current }),
    [ctl, cam, renderer, scene, o, surface, values, valuesPer],
  );
  return null;
}

/** The canvas: WebGPURenderer, initialised before the first frame; WebGL 2 when WebGPU is missing or forced. */
export const FieldCanvas = forwardRef(function FieldCanvas({ forceWebGL, onBackend, ...rest }: FieldCanvasProps, ref: Ref<FieldCanvasApi>) {
  const backend = useRef(onBackend);
  backend.current = onBackend;
  const [renderer, setRenderer] = useState<THREE.WebGPURenderer | null>(null);
  return (
    <Canvas
      flat
      linear
      frameloop="demand"
      camera={{ fov: 30, near: 0.01, far: 1000, position: [0, 0, 5] }}
      gl={async (defaults) => {
        const r = new THREE.WebGPURenderer({ ...(defaults.canvas instanceof HTMLCanvasElement && { canvas: defaults.canvas }), antialias: false, alpha: false, forceWebGL });
        await r.init();
        drawOnDemand(r); // No frames asked for at rest (frameloop="demand" draws; three's own loop stops)
        r.outputColorSpace = THREE.LinearSRGBColorSpace;
        r.toneMapping = THREE.NoToneMapping;
        r.setClearColor(raw(themeHex('silver-wash')), 1);
        backend.current(
          r.backend instanceof THREE.WebGPUBackend
            ? { kind: 'webgpu' }
            : {
                kind: 'webgl2',
                reason: forceWebGL ? 'asked for by the view' : 'gpu' in navigator ? 'no WebGPU adapter or device' : 'this window has no WebGPU',
              },
        );
        setRenderer(r);
        return r;
      }}
    >
      {renderer && <Scene {...rest} apiRef={ref} renderer={renderer} />}
    </Canvas>
  );
});
