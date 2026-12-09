// The field viewport: one field of one snapshot of a store,
// drawn on the boundary surface of the stored mesh, with its legend, caption and the value under the cursor.
//
// Data comes only through the data door: open the store, its surface once
// per store, then the field. Every request carries this view's tag, and a superseded or cancelled load is cancelled
// by it. What is shown traces to the store: the colours come from the stored values through the table of
// ./colormap.ts, the range is the min and max of the shown values (rcfd-studio's snapshot range), the readout is the
// stored value of the cell under the cursor, and the caption names the store, quantity, unit, snapshot, step and time.
//
// A stored field of a local store comes as surface values, one per triangle (the store reader gathers them
// where it read the whole field, src/main/data/worker.ts), since everything drawn, ranged and read out here is a value
// of a cell that owns a surface triangle; the colour range is the min and max over those same values, and
// the readout at a triangle is its owner cell's stored value, bit for bit. The whole field is read for the service
// route and for a comparison's values (`load`), as before.'s derived pictures are the engine's: the
// cut surface and arrows, the iso-surface and the streamlines come as GLB from `rcfd post derive` (useDerived), so
// none needs the shown field's other cells here. No pick runs while a button is
// held (an orbit or a pan): the readout is cleared at the drag's first move and taken again where the button is let go.
//
// Timing marks (performance.mark / measure, read by scripts/measure-field.mjs for P7): `rcfd:field:open` when a store is
// opened, then the measure `rcfd:field:first-picture` when its first field is drawn, finished on the GPU and one
// animation frame has passed.
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject } from 'react';
import type { ViewPicture } from '../../shared/canvas.js';
import { AXIS_NAMES, storeKeyOf, type Cut, type DataOptions, type DataReply, type DeriveArgs, type FieldInfo, type StoreInfo, type StoreRef, type SurfaceData } from '../../shared/data.js';
import { cancelLoads, loadField, loadSurface, loadSurfaceField, openStore } from '../data/door.js';
import { Button, IconButton, NumberField, Quiet, Toggle } from '../ui/index.js';
import { IconToggle } from '../ui/IconToggle.js';
import { useCommandHandlers } from '../commands/host.js';
import { savePagePng } from '../workspace/door.js';
import { rangeOf, shownRange } from './surface.js';
import { cellsOutside, cellsOutsideOf, domainExtents, domainGlance, domainText, fixedRange, lengthUnitOf, pngName, scaleBar, type RangeMode } from './viewExtras.js';
import { colourRange, f32Text, lutBytes, type ColourRange } from './colormap.js';
import { FieldCanvas, type Backend, type FieldCanvasApi, type Pick } from './FieldCanvas.js';
import type { SharedCamera } from './sharedCamera.js';
import type { Choice, Choices, SharedChoices } from './sharedChoices.js';
import { CutPanel, DerivedControls, IsoPanel, StreamPanel, pictureKey, useDerived } from './DerivedControls.js';
import { availability, middleCut, rakeEnds, startRake, type DerivedContext, type Layers, type Rake } from './derived.js';
import { cutOf, isoOf, linesOf, type EngineCut, type EngineIso } from './glb.js';
import { Legend, glanceRounded, tickKeys, type Tick } from './Legend.js';
import { fmtGlance } from '../../shared/glance.js';
import { Provenance, Traced, cellValue, domainValue, legendTick, openMember, scaleBarValue, snapshotFactValue, type LegendRange, type ProvenanceSubject } from '../provenance/index.js';
import { FieldPrep, type PreparedSurface } from './prepare.js';
import { beginWork, type WorkHandle } from '../work/work.js';
import { WorkProgress } from '../work/WorkProgress.js';
import './field.css';
import { lifetime } from '../../shared/lifetime.js';

/**
 * What a field view is for:
 * - `run`: one run's stored field, its own colour range, legend and derived-picture controls; optionally a picture to
 *   start with, and the hook for a cancelled load;
 * - `follow`: the same, one of a canvas panel's two views that share a camera and the user's choices, and say when they
 *   have finished with a snapshot (`onSettled`: its field and every engine picture drawn, or refused);
 * - `side`: one of a comparison's two views, drawn in the comparison's one range (`onShown` gives its own), no legend;
 *   `names` are the keys of numbers outside the view that Ctrl+I opens from it after its own (the comparison's legend);
 * - `difference`: values that are not a stored field (`load`, named by `loadKey`), no derived pictures; `of` is the run
 *   the values are of and the baseline, for its legend's provenance.
 */
type FieldMode =
  | { readonly kind: 'run'; readonly picture?: ViewPicture | undefined; readonly onCancelled?: (shownSnapshot: number | null) => void; readonly forceWebGL?: boolean }
  | { readonly kind: 'follow'; readonly picture?: ViewPicture | undefined; readonly onSettled: (snapshot: number) => void; readonly camera: SharedCamera; readonly choices: SharedChoices }
  | { readonly kind: 'side'; readonly title: string; readonly range: ColourRange | undefined; readonly onShown: (shown: { readonly snapshot: number; readonly lo: number; readonly hi: number }) => void; readonly names?: string }
  | { readonly kind: 'difference'; readonly title: string; readonly quantity: string; readonly load: FieldLoad; readonly loadKey: string; readonly of?: Difference };

/** The run the values of a difference are of, its snapshot, and the baseline run. */
export interface Difference {
  readonly run: string;
  readonly snapshot: number;
  readonly of: number;
  readonly baseline: string;
}

interface FieldViewportProps {
  readonly store: StoreRef;
  /** 0-based index into the store's snapshots. */
  readonly snapshot: number;
  readonly field: string;
  /**
   * A number that changes when the store may hold more snapshots (a live run): the store's snapshots are read
   * again (the surface is kept while the stored mesh is the same). A snapshot past the known ones waits for that read.
   */
  readonly reopen?: number;
  /** Called when the field of a snapshot is drawn, finished on the GPU and one animation frame has passed. */
  readonly onDrawn?: (snapshot: number) => void;
  readonly mode: FieldMode;
}

/** Values for the viewport instead of a stored field (the difference of two runs, as f32 to draw). */
export type FieldLoad = (snapshot: number, field: string, options: DataOptions) => Promise<DataReply<{ readonly values: Float32Array<ArrayBuffer> }>>;

type Phase =
  | { readonly kind: 'loading'; readonly what: string }
  | { readonly kind: 'error'; readonly message: string; readonly hint: string }
  | { readonly kind: 'ready' };

interface Shown {
  readonly info: StoreInfo;
  readonly fieldInfo: FieldInfo;
  readonly surface: SurfaceData;
  readonly values: Float32Array;
  /** `values` holds one value per cell, or one per triangle of `surface` (surface values). */
  readonly per: 'cell' | 'triangle';
  /** The corner scalars, made off the main thread. */
  readonly scalars: Float32Array;
  readonly range: ColourRange;
  readonly snapshot: number;
  /** What it was loaded for (a repeated request for the same picture loads nothing). */
  readonly key: string;
}

/** The store opened and its surface prepared, with the store's key. */
interface Opened {
  readonly key: string;
  readonly info: StoreInfo;
  readonly surface: SurfaceData;
  readonly prepared: PreparedSurface;
}

/** The parts of a mode the view reads. */
interface ModeParts {
  readonly picture?: ViewPicture | undefined;
  readonly camera?: SharedCamera | undefined;
  readonly choices?: SharedChoices | undefined;
  readonly onSettled?: ((snapshot: number) => void) | undefined;
  readonly onCancelled?: ((shownSnapshot: number | null) => void) | undefined;
  readonly onShown?: ((shown: { readonly snapshot: number; readonly lo: number; readonly hi: number }) => void) | undefined;
  /** A comparison's one range. */
  readonly range?: ColourRange | undefined;
  readonly load?: FieldLoad | undefined;
  readonly loadKey: string;
  readonly title?: string | undefined;
  readonly quantity?: string | undefined;
  readonly names?: string | undefined;
  readonly difference?: Difference | undefined;
}

function modeParts(mode: FieldMode): ModeParts {
  switch (mode.kind) {
    case 'run':
      return { picture: mode.picture, onCancelled: mode.onCancelled, loadKey: '' };
    case 'follow':
      return { picture: mode.picture, camera: mode.camera, choices: mode.choices, onSettled: mode.onSettled, loadKey: '' };
    case 'side':
      return { title: mode.title, range: mode.range, onShown: mode.onShown, loadKey: '', names: mode.names };
    case 'difference':
      return { title: mode.title, quantity: mode.quantity, load: mode.load, loadKey: mode.loadKey, difference: mode.of };
  }
}

let views = 0;

/**
 * One of the view's choices, its own state as before when `shared` is absent. Given `shared`, it
 * starts from the choice made there (else `start`), takes every later choice made there, and `choose` makes it there
 * too; `seed` sets it in this view alone, only while no choice was made (a default the view finds later).
 */
function useChoice<K extends Choice>(shared: SharedChoices | undefined, key: K, start: Choices[K]): [Choices[K], (v: Choices[K]) => void, (v: Choices[K]) => void] {
  const [own, setOwn] = useState<Choices[K]>(() => (shared ? shared.valueOr(key, start) : start));
  useEffect(() => {
    if (!shared) return;
    if (shared.has(key)) setOwn((v) => shared.valueOr(key, v));
    return shared.follow((k) => {
      if (k === key) setOwn((v) => shared.valueOr(key, v));
    });
  }, [shared, key]);
  const choose = useCallback(
    (v: Choices[K]) => {
      setOwn(v);
      shared?.choose(key, v);
    },
    [shared, key],
  );
  const seed = useCallback(
    (v: Choices[K]) => {
      if (!shared?.has(key)) setOwn(v);
    },
    [shared, key],
  );
  return [own, choose, seed];
}

/** The run a store belongs to: the folder above `fields` (runs/<id>/fields), else the last segment. */
function runName(path: string): string {
  const parts = path.split(/[\\/]+/).filter(Boolean);
  const i = parts.lastIndexOf('fields');
  return (i > 0 ? parts[i - 1] : parts[parts.length - 1]) ?? path;
}

const errorText = (e: unknown): string => (e instanceof Error ? e.message : String(e));
const failed = (message: string, hint: string): Phase => ({ kind: 'error', message, hint });

/** What an asynchronous load of the view works with, and how it learns that it should stop. */
interface LoadCtx {
  readonly store: StoreRef;
  readonly tag: string;
  readonly prep: FieldPrep;
  readonly setPhase: (p: Phase) => void;
  /** The effect is not left. */
  readonly alive: () => boolean;
  /** The effect was left, or its work cancelled (then said so): stop here. */
  readonly gone: () => boolean;
}

/** A load's context and its work (shown after PROGRESS_AFTER_MS with Cancel, which cancels the door's requests by tag). */
function startLoad(base: Omit<LoadCtx, 'alive' | 'gone'>, spec: { label: string; word: string; scope: string }, cancelled: () => void) {
  const life = lifetime();
  const work = beginWork({ kind: 'field.load', ...spec, onCancel: () => void cancelLoads(base.tag) });
  const ctx: LoadCtx = {
    ...base,
    alive: life.alive,
    gone: () => {
      if (!life.alive()) return true;
      if (work.cancelled) cancelled();
      return work.cancelled;
    },
  };
  const stop = () => {
    life.end();
    work.end();
    void cancelLoads(base.tag);
  };
  return { ctx, work, stop };
}

/** Opens the store, reads its surface and prepares it; null when stopped or failed (the phase says why). */
async function openSurface(c: LoadCtx): Promise<Omit<Opened, 'key'> | null> {
  const info = await openStore(c.store, { tag: c.tag });
  if (c.gone()) return null;
  if (!info.ok) {
    c.setPhase(failed(`The store could not be opened: ${info.error.message}`, 'Check the folder holds store.rts and is inside a data root, then try again.'));
    return null;
  }
  c.setPhase({ kind: 'loading', what: `Reading the boundary surface of ${info.result.nCells} cells` });
  const surface = await loadSurface(c.store, { tag: c.tag });
  if (c.gone()) return null;
  if (!surface.ok) {
    c.setPhase(failed(`The surface could not be read: ${surface.error.message}`, 'The stored mesh may be damaged; the store’s run can be checked with rcfd.'));
    return null;
  }
  try {
    const prepared = await c.prep.surface(surface.result, info.result.nCells);
    return c.gone() ? null : { info: info.result, surface: surface.result, prepared };
  } catch (e) {
    if (c.alive()) c.setPhase(failed(`The surface could not be prepared: ${errorText(e)}`, 'Try again to open the store.'));
    return null;
  }
}

/** Why the field of `snapshot` cannot be loaded (the phase to show), or its info. */
function fieldCheck(info: StoreInfo, field: string, snapshot: number, waiting: boolean): { readonly fi: FieldInfo } | { readonly phase: Phase } {
  const fi = info.fields.find((f) => f.name === field);
  if (!fi) return { phase: failed(`The store has no field “${field}”.`, `Its fields: ${info.fields.map((f) => f.name).join(', ') || 'none'}.`) };
  if (fi.location !== 'cell') {
    return {
      phase: failed(
        `“${field}” is a point field; the viewport draws cell fields only.`,
        'The surface of data.surface does not name the mesh points it uses, so point values cannot be placed on it yet.',
      ),
    };
  }
  if (snapshot >= 0 && snapshot < info.snapshots.length) return { fi };
  if (waiting) return { phase: { kind: 'loading', what: 'Reading the store’s new snapshots' } };
  return { phase: failed(`The store has no snapshot ${snapshot + 1}.`, `It holds ${info.snapshots.length} snapshots.`) };
}

/** Why values read do not fit the opened store (the phase to show), or null. */
function valuesProblem(per: Shown['per'], result: { readonly values: Float32Array; readonly meshHash?: string }, o: Opened): Phase | null {
  if (per === 'cell' && result.values.length !== o.info.nCells) {
    return failed(`The field has ${result.values.length} values for ${o.info.nCells} cells.`, 'The store does not match its mesh.');
  }
  if (per === 'triangle' && !(result.meshHash === o.info.meshHash && result.values.length === o.surface.cells.length)) {
    return failed('The store’s mesh is not the one its surface was read from.', 'The store was replaced; try again to open it.');
  }
  return null;
}

/** The values of a snapshot's field: a local store's stored field as surface values, else whole (one per cell). */
function readValues(store: StoreRef, snapshot: number, field: string, load: FieldLoad | undefined, tag: string) {
  if (load) return load(snapshot, field, { tag });
  return store.route === 'local' ? loadSurfaceField(store, snapshot, field, { tag }) : loadField(store, snapshot, field, { tag });
}

/**
 * Reads the field of a snapshot and makes its arrays; null when stopped or failed (the phase says why). A local store's
 * stored field comes as surface values (one per triangle); values that are not a stored field (`load`), and a store read
 * through the service, come whole.
 */
async function loadShown(c: LoadCtx, o: Opened, fi: FieldInfo, snapshot: number, load: FieldLoad | undefined, key: string): Promise<Shown | null> {
  const per: Shown['per'] = !load && c.store.route === 'local' ? 'triangle' : 'cell';
  const r = await readValues(c.store, snapshot, fi.name, load, c.tag);
  if (c.gone()) return null;
  if (!r.ok) {
    c.setPhase(failed(r.error.code === 'cancelled' ? 'Loading was cancelled.' : `The field could not be read: ${r.error.message}`, 'Try again to load it.'));
    return null;
  }
  const problem = valuesProblem(per, r.result, o);
  if (problem) {
    c.setPhase(problem);
    return null;
  }
  let made: Awaited<ReturnType<FieldPrep['field']>>;
  try {
    made = per === 'triangle' ? await c.prep.surfaceField(o.prepared, r.result.values) : await c.prep.field(o.prepared, r.result.values);
  } catch (e) {
    if (c.alive()) c.setPhase(failed(`The field could not be prepared: ${errorText(e)}`, 'Try again to load it.'));
    return null;
  }
  if (c.gone()) return null;
  const span = made.range;
  if (!span) {
    c.setPhase(failed('The surface has no triangles to draw.', 'The stored mesh has no boundary faces.'));
    return null;
  }
  return { info: o.info, fieldInfo: fi, surface: o.surface, values: made.values, per, scalars: made.scalars, range: colourRange(span.lo, span.hi), snapshot, key };
}

/**
 * The whole run's range: the min and max of the shown values over every stored snapshot (rcfd-studio's run range),
 * read as surface values (the same values shownRange takes from the whole field). An error in words, or 'stopped'.
 */
async function findRunRange(store: StoreRef, o: Opened, field: string, tag: string, alive: () => boolean, work: WorkHandle): Promise<{ lo: number; hi: number } | { error: string } | 'stopped' | 'cancelled'> {
  let lo = Number.POSITIVE_INFINITY;
  let hi = Number.NEGATIVE_INFINITY;
  // a local store's snapshots as surface values; a store read through the service, whole
  const onSurface = store.route === 'local';
  for (let i = 0; i < o.info.snapshots.length; i++) {
    const r = await readValues(store, i, field, undefined, tag);
    if (!alive()) return 'stopped';
    if (work.cancelled) return 'cancelled';
    if (!r.ok) return { error: `The whole run’s range was not found: snapshot ${i + 1} could not be read (${r.error.message}).` };
    if (onSurface && !('meshHash' in r.result && r.result.meshHash === o.info.meshHash && r.result.values.length === o.surface.cells.length)) {
      return { error: `The whole run’s range was not found: the store’s mesh is not the one its surface was read from.` };
    }
    const span = onSurface ? rangeOf(r.result.values) : shownRange(o.surface.cells, r.result.values);
    if (span) {
      if (span.lo < lo) lo = span.lo;
      if (span.hi > hi) hi = span.hi;
    }
  }
  return lo <= hi ? { lo, hi } : { error: 'The whole run’s range was not found: no snapshot has a value on the surface.' };
}

type SetPhase = (p: Phase) => void;

/** The store: open it and read its surface (once per store, again on `attempt`); `onOpen` clears what was shown. */
function useOpenStore(store: StoreRef, tagBase: string, attempt: number, prep: FieldPrep, setPhase: SetPhase, onOpen: () => void) {
  const [opened, setOpened] = useState<Opened | null>(null);
  const storeKey = storeKeyOf(store);
  const latest = useRef({ store, onOpen });
  latest.current = { store, onOpen };
  useEffect(() => {
    latest.current.onOpen();
    setOpened(null);
    setPhase({ kind: 'loading', what: 'Opening the store' });
    // One work from the open to the surface's arrays
    const { ctx, work, stop } = startLoad(
      { store: latest.current.store, tag: `${tagBase}-store-${attempt}`, prep, setPhase },
      { scope: tagBase, label: `Opening the stored fields of ${runName(latest.current.store.path)}`, word: 'Opening' },
      () => setPhase(failed('Opening was cancelled.', 'Nothing was drawn; try again to open the store.')),
    );
    void openSurface(ctx).then((o) => {
      work.end();
      if (o) setOpened({ key: storeKey, ...o });
    });
    return stop;
    // the store is named by its key; a new object with the same path is the same store
  }, [storeKey, tagBase, attempt, prep, setPhase]);
  return [opened, setOpened] as const;
}

/**
 * The store's snapshots again (a live run writes more); the surface stays while the stored mesh is the same. `waiting`
 * tells a snapshot not read yet from one that does not exist.
 */
function useReopen(store: StoreRef, reopen: number, opened: Opened | null, setOpened: (f: (o: Opened | null) => Opened | null) => void, retry: () => void, tagBase: string) {
  const reopened = useRef(reopen);
  const reopening = useRef(false);
  const latest = useRef({ store, opened, retry });
  latest.current = { store, opened, retry };
  const storeKey = storeKeyOf(store);
  useEffect(() => {
    const was = latest.current.opened;
    if (reopen === reopened.current) return;
    if (!was || was.key !== storeKey) {
      reopened.current = reopen;
      return;
    }
    const life = lifetime();
    const tag = `${tagBase}-reopen-${reopen}`;
    reopening.current = true;
    void openStore(latest.current.store, { tag }).then((info) => {
      if (!life.alive()) return;
      reopening.current = false;
      reopened.current = reopen;
      // a failed read keeps the snapshots read before shown; the next reopen tries again
      if (!info.ok) setOpened((o) => (o ? { ...o } : o));
      else if (info.result.meshHash !== was.info.meshHash) latest.current.retry();
      else setOpened((o) => (o && o.key === storeKey ? { ...o, info: info.result } : o));
    });
    return () => {
      life.end();
      reopening.current = false;
      void cancelLoads(tag);
    };
  }, [reopen, storeKey, tagBase, setOpened]);
  return (now: number) => reopening.current || now !== reopened.current;
}

interface FieldLoadArgs {
  readonly store: StoreRef;
  readonly opened: Opened | null;
  readonly snapshot: number;
  readonly field: string;
  readonly reopen: number;
  readonly attempt: number;
  readonly tagBase: string;
  readonly parts: ModeParts;
  readonly prep: FieldPrep;
  readonly setPhase: SetPhase;
  readonly waiting: (reopen: number) => boolean;
}

/** The field of the snapshot: read, made into arrays, and shown. */
function useFieldLoad(a: FieldLoadArgs) {
  const [shown, setShownState] = useState<Shown | null>(null);
  const shownRef = useRef<Shown | null>(null);
  const setShown = useCallback((s: Shown | null) => {
    shownRef.current = s;
    setShownState(s);
  }, []);
  const drawnFor = useRef<number | null>(null);
  const latest = useRef(a);
  latest.current = a;
  const { opened, snapshot, field, attempt, tagBase } = a;
  const storeKey = storeKeyOf(a.store);
  useEffect(() => {
    const { store, prep, setPhase, waiting, reopen, parts } = latest.current;
    if (!opened || opened.key !== storeKey) return;
    const check = fieldCheck(opened.info, field, snapshot, waiting(reopen));
    if ('phase' in check) {
      setPhase(check.phase);
      return;
    }
    // The same picture asked for again (a host putting its line back after a cancel) loads nothing
    const key = `${storeKey}\u0000${snapshot}\u0000${field}\u0000${attempt}\u0000${opened.info.snapshots.length}`;
    const was = shownRef.current;
    if (was && was.key === key && was.surface === opened.surface) {
      setPhase({ kind: 'ready' });
      return;
    }
    const what = `Reading ${field} of snapshot ${snapshot + 1} of ${opened.info.snapshots.length}`;
    setPhase({ kind: 'loading', what });
    const cancelled = () => {
      // the picture shown before stays as it was (no half-drawn field); the host may put its line back on it
      const before = shownRef.current;
      const kept = before !== null && before.surface === opened.surface;
      setPhase(kept ? { kind: 'ready' } : failed('Loading was cancelled.', 'Nothing was drawn; try again to load it.'));
      latest.current.parts.onCancelled?.(kept ? before.snapshot : null);
    };
    const tag = `${tagBase}-field-${snapshot}-${field}-${attempt}`;
    const { ctx, work, stop } = startLoad({ store, tag, prep, setPhase }, { scope: tagBase, label: what, word: `Reading ${field}` }, cancelled);
    void loadShown(ctx, opened, check.fi, snapshot, parts.load, key).then((s) => {
      work.end();
      if (!s) return;
      drawnFor.current = snapshot;
      latest.current.parts.onShown?.({ snapshot, lo: s.range.lo, hi: s.range.hi });
      setShown(s);
      setPhase({ kind: 'ready' });
    });
    return stop;
    // `store` is named by storeKey; `loadKey` names the values when they are not the stored field
  }, [opened, storeKey, snapshot, field, tagBase, attempt, a.parts.loadKey, setShown]);
  return { shown, shownRef, setShown, drawnFor };
}

/** The whole run's range, found while `on` (a work with Cancel), again when the store holds more snapshots. */
function useRunRange(store: StoreRef, opened: Opened | null, field: string, tagBase: string, on: boolean, onCancel: () => void) {
  const [runRange, setRunRange] = useState<{ key: string; lo: number; hi: number; snapshots: number } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const latest = useRef({ store, onCancel });
  latest.current = { store, onCancel };
  const storeKey = storeKeyOf(store);
  const runKey = opened ? `${opened.key}\u0000${field}\u0000${opened.info.snapshots.length}` : '';
  const fi = opened?.info.fields.find((f) => f.name === field);
  const wanted = on && opened !== null && opened.key === storeKey && runRange?.key !== runKey && fi?.location === 'cell';
  useEffect(() => {
    if (!wanted) return;
    const life = lifetime();
    const n = opened.info.snapshots.length;
    const tag = `${tagBase}-range-${field}-${n}`;
    setError(null);
    const work = beginWork({ kind: 'field.load', scope: tagBase, label: `Finding the range of ${field} over ${n} snapshots`, word: 'Range of the run', onCancel: () => void cancelLoads(tag) });
    void findRunRange(latest.current.store, opened, field, tag, life.alive, work).then((r) => {
      if (r === 'stopped') return;
      if (r === 'cancelled') {
        latest.current.onCancel();
        return;
      }
      work.end();
      if ('error' in r) setError(r.error);
      else setRunRange({ key: runKey, lo: r.lo, hi: r.hi, snapshots: n });
    });
    return () => {
      life.end();
      work.end();
      void cancelLoads(tag);
    };
  }, [wanted, opened, runKey, field, tagBase]);
  return { runRange: runRange?.key === runKey ? runRange : null, error };
}

/** The colour range: of the shown snapshot, of the whole run, or fixed (typed); a comparison's views share one. */
function useColourRange(a: { store: StoreRef; opened: Opened | null; field: string; tagBase: string; parts: ModeParts; shownRef: RefObject<Shown | null> }) {
  const { choices } = a.parts;
  const ranged = a.parts.range === undefined && !a.parts.load;
  const [rangeMode, setRangeMode] = useChoice(choices, 'rangeMode', 'snapshot');
  const [fixedLo, setFixedLo] = useChoice(choices, 'fixedLo', Number.NaN);
  const [fixedHi, setFixedHi] = useChoice(choices, 'fixedHi', Number.NaN);
  const run = useRunRange(a.store, a.opened, a.field, a.tagBase, ranged && rangeMode === 'run', () => setRangeMode('snapshot'));
  const fixed = fixedRange(fixedLo, fixedHi);
  const fixedOk = 'problem' in fixed ? null : fixed;
  const modeRange = useMemo(() => {
    if (!ranged) return null;
    if (rangeMode === 'run' && run.runRange) return colourRange(run.runRange.lo, run.runRange.hi);
    if (rangeMode === 'fixed' && fixedOk) return colourRange(fixedOk.lo, fixedOk.hi);
    return null;
  }, [ranged, rangeMode, run.runRange, fixedOk?.lo, fixedOk?.hi]);
  const chooseRange = (m: RangeMode) => {
    setRangeMode(m);
    // a fixed range starts as the range drawn now
    const shown = a.shownRef.current;
    if (m === 'fixed' && shown && (Number.isNaN(fixedLo) || Number.isNaN(fixedHi))) {
      const r = modeRange ?? shown.range;
      setFixedLo(r.lo);
      setFixedHi(r.hi);
    }
  };
  return { ranged, rangeMode, chooseRange, fixedLo, setFixedLo, fixedHi, setFixedHi, fixed, modeRange, run };
}

type RangeState = ReturnType<typeof useColourRange>;

/** The colour map and range said in the caption. */
function rangeWords(shared: boolean, r: RangeState): string {
  if (shared) return 'viridis, one range for both runs';
  if (r.rangeMode === 'run') {
    return r.modeRange && r.run.runRange ? `viridis, range of the whole run (${r.run.runRange.snapshots} snapshots)` : 'viridis, range of the shown values (the whole run’s is being found)';
  }
  if (r.rangeMode === 'fixed') return r.modeRange ? 'viridis, a fixed range' : 'viridis, range of the shown values (the fixed range is not complete)';
  return 'viridis, range of the shown values';
}

type DerivedPicture = ReturnType<typeof useDerived>;

/** What a user asked the view to draw over the field. */
interface Asked {
  readonly cut: Cut | null;
  readonly vectors: boolean;
  readonly iso: number | null;
  readonly rake: Rake | null;
}

/**
 * The pictures asked for that apply to this store (a picture that does not, another store was opened, is off), and what
 * the engine is asked for of the shown snapshot.
 */
function pictureRequests(ctx: DerivedContext | null, asked: Asked, field: string, picture: ViewPicture | undefined) {
  const ok = (k: Parameters<typeof availability>[0]) => ctx !== null && availability(k, ctx).ok;
  const on: Asked = {
    cut: asked.cut && ok('cut') ? asked.cut : null,
    vectors: asked.vectors && ok('vectors'),
    iso: asked.iso !== null && ok('iso') ? asked.iso : null,
    rake: asked.rake && ok('streamlines') ? asked.rake : null,
  };
  return { cut: on.cut, vectors: on.vectors, isoLevel: on.iso, rake: on.rake, args: engineArgs(ctx, on, field, picture) };
}

/** What the engine is asked for of the shown snapshot, for the pictures on. */
function engineArgs(ctx: DerivedContext | null, on: Asked, field: string, picture: ViewPicture | undefined) {
  const { cut, vectors, iso: isoLevel, rake } = on;
  const layers = ctx?.layers ?? null;
  const cutArgs: DeriveArgs | null = cut || vectors ? { kind: 'cut_surface', ...(cut && { axis: cut.axis, at: cut.at, keep: cut.keep }), ...(vectors && { vectors: true }) } : null;
  const args = {
    cut: cutArgs,
    iso: isoLevel === null ? null : ({ kind: 'iso', field, level: isoLevel } satisfies DeriveArgs),
    stream: rake && layers ? ({ kind: 'streamlines', rake: { ...rakeEnds(layers, rake), n: rake.n }, direction: 'both', maxSteps: 2000 } satisfies DeriveArgs) : null,
    // The engine's slice a picture names
    slice: picture?.kind === 'slice' && ctx?.storedField && ctx.route !== 'service' ? ({ kind: 'slice', field, axis: picture.axis, at: picture.at } satisfies DeriveArgs) : null,
  };
  return args;
}

type Requests = ReturnType<typeof pictureRequests>;

/** A picture and what it was asked with. */
interface Asking {
  readonly pic: DerivedPicture;
  readonly args: DeriveArgs | null;
}

/** Whether a picture is made for the shown snapshot and its arguments (`current`), refused by the engine for them, or neither. */
function stateOf({ pic, args }: Asking, storeKey: string, snapshot: number | null): 'current' | 'refused' | null {
  if (args === null || snapshot === null || pic.kind === 'off' || pic.key !== pictureKey(storeKey, snapshot, args)) return null;
  if (pic.kind === 'error') return 'refused';
  return pic.loading ? null : 'current';
}

/** The engine's pictures of the shown snapshot (`rcfd post derive`), and which of them the canvas draws now. */
function useEnginePictures(store: StoreRef, snapshot: number | null, req: Requests, tagBase: string, pictureDrawn: object | null) {
  const cutPic = useDerived(store, snapshot, req.args.cut, `${tagBase}-cut`, req.cut ? 'The cut plane' : 'The arrows');
  const isoPic = useDerived(store, snapshot, req.args.iso, `${tagBase}-iso`, 'The iso-surface');
  const streamPic = useDerived(store, snapshot, req.args.stream, `${tagBase}-stream`, 'The streamlines');
  const slicePic = useDerived(store, snapshot, req.args.slice, `${tagBase}-slice`, 'The slice');
  const glbOf = (p: DerivedPicture) => (p.kind === 'on' ? p.glb : null);
  const [cutGlb, isoGlb, streamGlb, sliceGlb] = [glbOf(cutPic), glbOf(isoPic), glbOf(streamPic), glbOf(slicePic)];
  const cutAll = useMemo(() => (cutGlb ? cutOf(cutGlb) : null), [cutGlb]);
  const isoAll = useMemo(() => (isoGlb ? isoOf(isoGlb) : null), [isoGlb]);
  const lines = useMemo(() => (streamGlb ? linesOf(streamGlb) : null), [streamGlb]);
  const sliceAll = useMemo(() => (sliceGlb ? isoOf(sliceGlb) : null), [sliceGlb]);
  const drawn = drawnOf(req, cutAll, isoAll, lines?.segments ?? null, sliceAll);
  const { engineCut, engineArrows, iso, slice, streamlines } = drawn;
  const drawnNow = pictureDrawn !== null && pictureDrawn === (engineCut ?? iso ?? slice ?? engineArrows ?? streamlines);
  const asking = { cut: { pic: cutPic, args: req.args.cut }, iso: { pic: isoPic, args: req.args.iso }, stream: { pic: streamPic, args: req.args.stream }, slice: { pic: slicePic, args: req.args.slice } };
  return { asking, cutAll, lines, drawn, drawnNow };
}

/** The last picture made stays while a newer one is made; it is drawn only while its kind is still asked for. */
function drawnOf(req: Requests, cutAll: EngineCut | null, isoAll: EngineIso | null, lines: Float32Array<ArrayBuffer> | null, sliceAll: EngineIso | null): DrawnPictures {
  const iso = req.isoLevel === null ? null : isoAll;
  return {
    engineCut: req.cut ? cutAll : null,
    engineArrows: req.vectors ? (cutAll?.arrows ?? null) : null,
    iso,
    streamlines: req.rake ? lines : null,
    slice: req.args.slice && !iso ? sliceAll : null,
  };
}

interface DrawnPictures {
  readonly engineCut: EngineCut | null;
  readonly engineArrows: Float32Array<ArrayBuffer> | null;
  readonly iso: EngineIso | null;
  readonly streamlines: Float32Array<ArrayBuffer> | null;
  readonly slice: EngineIso | null;
}

type Pictures = ReturnType<typeof useEnginePictures>;

/**
 * Whether the picture a view was given is drawn for the shown snapshot (the frame's attribute of that picture), refused
 * by the engine, or not asked for.
 */
function pictureSettled(kind: ViewPicture['kind'] | undefined, p: Pictures, storeKey: string, snapshot: number | null): boolean {
  if (kind === undefined) return true;
  const { drawn } = p;
  const [a, shown] =
    kind === 'iso'
      ? [p.asking.iso, drawn.iso !== null]
      : kind === 'slice'
        ? [p.asking.slice, drawn.slice !== null]
        : kind === 'cut_surface'
          ? [p.asking.cut, drawn.engineCut !== null || drawn.engineArrows !== null]
          : [p.asking.stream, drawn.streamlines !== null];
  const state = stateOf(a, storeKey, snapshot);
  return a.args === null || state === 'refused' || (state === 'current' && shown && p.drawnNow);
}

/**
 * With shared choices, every engine picture the view draws (the panel's and the user's) is drawn for the shown snapshot
 * or refused; the slice counts only while no iso-surface of the snapshot stands in its place.
 */
function choicesSettled(p: Pictures, storeKey: string, snapshot: number | null): boolean {
  const { cut, iso, stream, slice } = p.asking;
  const isoNow = stateOf(iso, storeKey, snapshot) === 'current';
  const asked = [cut, iso, stream, isoNow ? { ...slice, args: null } : slice].filter((a) => a.args !== null);
  const states = asked.map((a) => stateOf(a, storeKey, snapshot));
  return states.every((s) => s !== null) && (!states.includes('current') || p.drawnNow);
}

/** The frame's attributes of the engine pictures drawn for the shown snapshot (the tests read them). */
function pictureData(p: Pictures, req: Requests, storeKey: string, snapshot: number | null) {
  const on = (a: Asking) => p.drawnNow && stateOf(a, storeKey, snapshot) === 'current';
  const { drawn } = p;
  const cutOn = on(p.asking.cut);
  return {
    'data-arrows': req.vectors && cutOn ? p.cutAll?.arrowCount : undefined,
    'data-cut': req.cut && drawn.engineCut && cutOn ? `${req.cut.axis} ${req.cut.at} ${req.cut.keep}` : undefined,
    'data-iso': drawn.iso && on(p.asking.iso) ? drawn.iso.triangles : undefined,
    'data-streamlines': drawn.streamlines && on(p.asking.stream) ? p.lines?.lines : undefined,
    'data-slice': drawn.slice && on(p.asking.slice) ? drawn.slice.triangles : undefined,
  };
}

/**
 * The unit of the stored mesh's lengths as the engine names it: data.open's on the service route, else the
 * `length_unit` of a derived picture of this store (remembered for the store once named).
 */
function useLengthUnit(opened: Opened | null, storeKey: string, p: Pictures) {
  const [named, setNamed] = useState<{ store: string; unit: string } | null>(null);
  const { cut, iso, stream } = p.asking;
  const pictureUnit = [cut.pic, iso.pic, stream.pic]
    .map((d) => (d.kind === 'on' && d.key.startsWith(`${storeKey}\u0000`) ? d.glb.extras['length_unit'] : undefined))
    .find((u): u is string => typeof u === 'string' && u !== '');
  useEffect(() => {
    if (pictureUnit) setNamed((n) => (n?.store === storeKey && n.unit === pictureUnit ? n : { store: storeKey, unit: pictureUnit }));
  }, [storeKey, pictureUnit]);
  return lengthUnitOf(opened?.info.lengthUnit ?? null, pictureUnit ?? (named?.store === storeKey ? named.unit : null));
}

interface Hover {
  readonly pick: Pick;
  readonly by: 'pointer' | 'keyboard';
}

/** The value under the cursor, or at the centre after a key; the frame's pointer and key handlers. */
function useReadout(api: RefObject<FieldCanvasApi | null>) {
  const [pointerAt, setPointerAt] = useState('');
  const [hover, setHover] = useState<Hover | null>(null);
  // The readout stays while its provenance is open (the pointer leaves the surface for the popover)
  const pinned = useRef(false);
  const readAt = (x: number, y: number) => {
    const pick = api.current?.pickAt(x, y) ?? null;
    setHover(pick ? { pick, by: 'pointer' } : null);
    // Where the readout was taken (the e2e tests wait for the readout of the point they moved to)
    setPointerAt(`${x},${y}`);
  };
  const handlers = {
    onPointerMove: (e: PointerEvent<HTMLDivElement>) => {
      // No pick while a button is held (the view orbits or pans under the cursor): the readout goes at the first
      // move, as it would name a cell that is no longer under the cursor, and comes back where the button is let go
      if (e.buttons !== 0) setHover((h) => (h === null || pinned.current ? h : null));
      else readAt(e.clientX, e.clientY);
    },
    onPointerUp: (e: PointerEvent<HTMLDivElement>) => {
      // a release on the canvas only (a press on a control drawn over the view is the control's)
      if (pinned.current || !(e.target instanceof HTMLCanvasElement)) return;
      const r = e.currentTarget.getBoundingClientRect();
      // released outside the frame (the orbit holds the pointer): nothing is under the cursor there
      if (e.clientX < r.left || e.clientX >= r.right || e.clientY < r.top || e.clientY >= r.bottom) setHover(null);
      else readAt(e.clientX, e.clientY);
    },
    onPointerLeave: () => setHover((h) => (h?.by === 'pointer' && !pinned.current ? null : h)),
    onKeyDown: (e: KeyboardEvent<HTMLDivElement>) => {
      // a chord with Ctrl, Cmd or Alt is someone else's (Ctrl+O opens a folder, Ctrl+0 is the actual size)
      if (e.ctrlKey || e.metaKey || e.altKey || !api.current?.key(e.key)) return;
      e.preventDefault();
      const pick = api.current.pickCentre();
      setHover(pick ? { pick, by: 'keyboard' } : null);
    },
  };
  return { hover, setHover, pointerAt, handlers, pinned };
}

/** The face-on scale of the view, read again when the camera changes (once per frame at most). */
function useScale(api: RefObject<FieldCanvasApi | null>) {
  const [scale, setScale] = useState<ReturnType<FieldCanvasApi['faceScale']>>(null);
  const frame = useRef(0);
  const onView = useCallback(() => {
    if (frame.current) return;
    frame.current = requestAnimationFrame(() => {
      frame.current = 0;
      setScale(api.current?.faceScale() ?? null);
    });
  }, [api]);
  useEffect(() => () => cancelAnimationFrame(frame.current), []);
  return { scale, onView };
}

/**
 * The values the canvas last drew: the view is ready (data-ready) only once the shown field is on screen. The canvas
 * draws after its renderer is initialised (asynchronously, WebGPU or WebGL 2), and until then it has no handle, so a key
 * pressed in the frame would orbit nothing and read out nothing. The first picture after an open is measured.
 */
function useDrawn(onDrawnSnapshot: ((snapshot: number) => void) | undefined, drawnFor: RefObject<number | null>) {
  const [drawnValues, setDrawnValues] = useState<Float32Array | null>(null);
  const firstPicture = useRef(false);
  const cb = useRef(onDrawnSnapshot);
  cb.current = onDrawnSnapshot;
  const onDrawn = useCallback(
    (values: Float32Array) => {
      setDrawnValues(values);
      if (drawnFor.current !== null) cb.current?.(drawnFor.current);
      if (!firstPicture.current) return;
      firstPicture.current = false;
      try {
        performance.measure('rcfd:field:first-picture', 'rcfd:field:open');
      } catch {
        // the mark was cleared by a newer open
      }
    },
    [drawnFor],
  );
  /** A store is opened: its first picture will be measured from now. */
  const opening = useCallback(() => {
    performance.clearMarks('rcfd:field:open');
    performance.clearMeasures('rcfd:field:first-picture');
    performance.mark('rcfd:field:open');
    firstPicture.current = true;
  }, []);
  return { drawnValues, onDrawn, opening };
}

/** Save PNG of the frame with its legend and caption (DESIGN.md: a field is never shown without them). */
async function savePicture(section: HTMLElement | null, name: string | null, setSaved: (s: { ok: boolean; text: string } | null) => void): Promise<string[]> {
  const frame = section?.querySelector('.fv-frame');
  const info = section?.querySelector('.fv-info');
  if (!frame || !info || name === null) throw new Error('Nothing is drawn yet.');
  const a = frame.getBoundingClientRect();
  const b = info.getBoundingClientRect();
  const left = Math.min(a.left, b.left);
  const top = Math.min(a.top, b.top);
  const rect = { x: left, y: top, width: Math.max(a.right, b.right) - left, height: Math.max(a.bottom, b.bottom) - top };
  setSaved(null);
  const r = await savePagePng(rect, name);
  if (!r.ok) {
    setSaved({ ok: false, text: `The picture was not saved: ${r.error.message}` });
    throw new Error(r.error.message);
  }
  if (r.result.path === null) return ['Not saved: the dialog was cancelled.'];
  setSaved({ ok: true, text: r.result.path });
  return [`Saved ${r.result.path} (${r.result.width} by ${r.result.height} pixels).`];
}

const NOTHING = 'No field is drawn yet: open a run in the workspace and wait for its picture.';

/** The store, its surface and the shown field: loaded through the data door, with the phase of that. */
function useFieldData(p: FieldViewportProps, parts: ModeParts, tagBase: string, onOpen: () => void) {
  const { store, snapshot, field, reopen = 0 } = p;
  const [prep] = useState(() => new FieldPrep());
  useEffect(() => () => prep.dispose(), [prep]);
  const [phase, setPhase] = useState<Phase>({ kind: 'loading', what: 'Opening the store' });
  const [attempt, setAttempt] = useState(0);
  const retry = useCallback(() => setAttempt((a) => a + 1), []);
  const opening = useRef(onOpen);
  opening.current = onOpen;
  const [opened, setOpened] = useOpenStore(store, tagBase, attempt, prep, setPhase, () => {
    drawn.opening();
    load.setShown(null);
    opening.current();
  });
  const waiting = useReopen(store, reopen, opened, setOpened, retry, tagBase);
  const load = useFieldLoad({ store, opened, snapshot, field, reopen, attempt, tagBase, parts, prep, setPhase, waiting });
  const drawn = useDrawn(p.onDrawn, load.drawnFor);
  return { phase, retry, opened, shown: load.shown, shownRef: load.shownRef, ...drawn };
}

type FieldData = ReturnType<typeof useFieldData>;

/** The view's choices of the pictures drawn over the field, starting from the picture the view was given. */
function usePictureChoices(choices: SharedChoices | undefined, picture: ViewPicture | undefined, layers: Layers | null) {
  const [grid, setGrid] = useChoice(choices, 'grid', false);
  // The derived pictures (./derived.ts): rcfd-render's cut plane and the vector arrows
  const [cut, setCut] = useChoice(choices, 'cut', picture?.kind === 'cut_surface' ? picture.cut : null);
  const [vectors, setVectors] = useChoice(choices, 'vectors', picture?.kind === 'cut_surface' && picture.vectors);
  // The engine's iso-surface (its level, null for off) and streamlines (their rake, null for off)
  const [iso, setIso] = useChoice(choices, 'iso', picture?.kind === 'iso' ? picture.level : null);
  const [rake, setRake, seedRake] = useChoice(choices, 'rake', null);
  // The streamlines a picture names start once the surface's layers are read (startRake's default)
  const rakeSeeded = useRef(false);
  useEffect(() => {
    if (picture?.kind !== 'streamlines' || rakeSeeded.current || !layers) return;
    rakeSeeded.current = true;
    // The panel's own start, in this view alone (a rake a user chose in a view of the panel stays)
    seedRake({ axis: picture.axis ?? startRake(layers).axis, n: picture.n });
  }, [picture, layers, seedRake]);
  const asked: Asked = { cut, vectors, iso, rake };
  return { grid, setGrid, asked, setCut, setVectors, setIso, setRake };
}

/** The pictures over the field: chosen, asked of the engine, drawn; and when the view has finished with a snapshot. */
function usePictures(p: FieldViewportProps, parts: ModeParts, tagBase: string, d: FieldData, pictureDrawn: object | null) {
  const { store, field } = p;
  const { opened, shown } = d;
  // The layers are made in the worker with the surface's arrays
  const layers = opened?.prepared.layers ?? null;
  const choice = usePictureChoices(parts.choices, parts.picture, layers);
  const derivedCtx = useMemo(
    () => (opened && layers ? { layers, fields: opened.info.fields, nCells: opened.info.nCells, route: store.route, storedField: parts.load ? null : field } : null),
    [opened?.info.fields, opened?.info.nCells, layers, store.route, parts.load, field],
  );
  const req = pictureRequests(derivedCtx, choice.asked, field, parts.picture);
  const shownSnapshot = shown?.snapshot ?? null;
  const pics = useEnginePictures(store, shownSnapshot, req, tagBase, pictureDrawn);
  // The snapshot the view has finished with (onSettled): its field drawn (data-ready) and the picture it was given drawn
  // for it (the frame's attribute of that picture), or refused by the engine; or the field refused
  const fieldDrawn = d.phase.kind === 'ready' && shown !== null && d.drawnValues === shown.values;
  const settled = parts.choices ? choicesSettled(pics, storeKeyOf(store), shownSnapshot) : pictureSettled(parts.picture?.kind, pics, storeKeyOf(store), shownSnapshot);
  const settledAt = d.phase.kind === 'error' ? p.snapshot : fieldDrawn && settled ? shown.snapshot : null;
  const settledCb = useRef(parts.onSettled);
  settledCb.current = parts.onSettled;
  useEffect(() => {
    if (settledAt !== null) settledCb.current?.(settledAt);
  }, [settledAt]);
  const errors = Object.values(pics.asking).flatMap((a) => (a.pic.kind === 'error' ? [a.pic.message] : []));
  return { layers, derivedCtx, choice, req, pics, errors, fieldDrawn, length: useLengthUnit(opened, storeKeyOf(store), pics) };
}

type PictureState = ReturnType<typeof usePictures>;

export function FieldViewport(p: FieldViewportProps) {
  const { mode, field } = p;
  const parts = modeParts(mode);
  const [tagBase] = useState(() => `field-view-${++views}`);
  const [lut] = useState(lutBytes);
  const api = useRef<FieldCanvasApi>(null);
  const readout = useReadout(api);
  const d = useFieldData(p, parts, tagBase, () => readout.setHover(null));
  // the engine picture the canvas last drew, finished on the GPU (data-cut, data-arrows, data-iso, data-streamlines)
  const [pictureDrawn, setPictureDrawn] = useState<object | null>(null);
  const pc = usePictures(p, parts, tagBase, d, pictureDrawn);
  const range = useColourRange({ store: p.store, opened: d.opened, field, tagBase, parts, shownRef: d.shownRef });
  const { scale, onView } = useScale(api);
  const [saved, setSaved] = useState<{ ok: boolean; text: string } | null>(null);
  const [backend, setBackend] = useState<Backend | null>(null);
  const [moved, setMoved] = useState(false);
  const [gridState, setGridState] = useState<'off' | 'computing' | 'on'>('off');
  const sectionRef = useRef<HTMLElement>(null);
  const { shown } = d;
  const quantity = parts.quantity ?? shown?.fieldInfo.name ?? field;
  const name = shown ? pngName(parts.title ?? runName(shown.info.path), quantity, shown.info.snapshots[shown.snapshot]?.step) : null;
  const savePng = () => savePicture(sectionRef.current, name, setSaved);
  const reset = () => {
    api.current?.reset();
    readout.setHover(null);
  };
  // Face on only turns the view (the centre and the zoom stay); Reset view is the full reset
  const faceOn = () => api.current?.faceOn();
  const unavailable = () => (shown ? null : NOTHING);
  useCommandHandlers({
    'field.save_png': { unavailable, run: savePng },
    'field.range': {
      unavailable: () => unavailable() ?? (range.ranged ? null : 'In compare mode both views share one range; leave compare mode first.'),
      run: (args) => range.chooseRange((['snapshot', 'run', 'fixed'] as const).find((m) => m === args['mode']) ?? 'snapshot'),
    },
    'field.face_on': { unavailable, run: faceOn },
    'field.reset_view': { unavailable, run: reset },
  });
  // The range drawn and shown in the legend: a comparison's one range, else the shown values' own, the whole run's, or
  // the fixed one
  const drawnRange = shown ? (parts.range ?? range.modeRange ?? shown.range) : null;
  const v: View = { p, parts, tagBase, lut, api, readout, d, pc, range, scale, onView, saved, quantity, drawnRange, savePng, reset, faceOn, setPictureDrawn, backend, setBackend, moved, setMoved, gridState, setGridState };
  return (
    <section className="fv" onClick={openMember} aria-label={`Field view: ${quantity}`} ref={sectionRef} data-range-mode={range.ranged ? range.rangeMode : 'shared'}>
      <Tools v={v} />
      <Frame v={v} />
      {/* The legend, caption and readout keep their place while loading: the canvas never resizes when data arrives. */}
      <div className="fv-info">{shown && <Info v={v} shown={shown} />}</div>
    </section>
  );
}

/** What the parts of the view's page read. */
interface View {
  readonly p: FieldViewportProps;
  readonly parts: ModeParts;
  readonly tagBase: string;
  readonly lut: Uint8Array;
  readonly api: RefObject<FieldCanvasApi | null>;
  readonly readout: ReturnType<typeof useReadout>;
  readonly d: FieldData;
  readonly pc: PictureState;
  readonly range: RangeState;
  readonly scale: ReturnType<FieldCanvasApi['faceScale']>;
  readonly onView: () => void;
  readonly saved: { ok: boolean; text: string } | null;
  readonly quantity: string;
  readonly drawnRange: ColourRange | null;
  readonly savePng: () => Promise<string[]>;
  readonly reset: () => void;
  readonly faceOn: () => void;
  readonly setPictureDrawn: (picture: object | null) => void;
  readonly backend: Backend | null;
  readonly setBackend: (b: Backend) => void;
  readonly moved: boolean;
  readonly setMoved: (moved: boolean) => void;
  readonly gridState: 'off' | 'computing' | 'on';
  readonly setGridState: (state: 'off' | 'computing' | 'on') => void;
}

const RANGE_TOGGLES = [
  { mode: 'snapshot', icon: 'range-snapshot', label: 'Colour range of the shown snapshot' },
  { mode: 'run', icon: 'range-run', label: 'Colour range of the whole run' },
  { mode: 'fixed', icon: 'range-fixed', label: 'Fixed colour range' },
] as const;

function Note({ text, error }: { text: string; error?: boolean }) {
  return error ? (
    <span className="fv-note fv-note--error" role="alert" data-words="exception">
      {text}
    </span>
  ) : (
    <span className="fv-note">{text}</span>
  );
}

/** The normal renderer is said to readers; the fallback, a loss, is shown. */
function BackendNote({ backend }: { backend: Backend | null }) {
  if (!backend) return null;
  if (backend.kind === 'webgpu') {
    return (
      <span className="fv-backend sr-only" data-backend="webgpu">
        Drawn by WebGPU
      </span>
    );
  }
  return <span className="fv-backend" data-backend="webgl2" data-words="exception">{`Drawn by WebGL 2 (fallback: ${backend.reason})`}</span>;
}

function SavedNote({ saved }: { saved: { ok: boolean; text: string } | null }) {
  if (!saved) return null;
  if (!saved.ok) return <Note text={saved.text} error />;
  return (
    <span className="fv-note" role="status" data-words="data" data-saved={saved.text}>
      {saved.text}
    </span>
  );
}

/** The derived-picture controls, for a view that draws derived pictures. */
function PictureTools({ v }: { v: View }) {
  const { pc, drawnRange } = v;
  const { layers, choice, req } = pc;
  return (
    <DerivedControls
      ctx={pc.derivedCtx}
      cut={req.cut}
      onCut={choice.setCut}
      vectors={req.vectors}
      onVectors={choice.setVectors}
      startCut={layers ? () => middleCut(layers, 0) : null}
      iso={req.isoLevel !== null}
      onIso={(on) => choice.setIso(on && drawnRange ? Math.fround(0.5 * (drawnRange.lo + drawnRange.hi)) : null)}
      streamlines={req.rake !== null}
      onStreamlines={(on) => choice.setRake(on && layers ? startRake(layers) : null)}
    />
  );
}

function Tools({ v }: { v: View }) {
  const { pc, range, d } = v;
  const shown = d.shown !== null;
  const layers = pc.layers;
  return (
    <div className="fv-tools">
      <Toggle isSelected={pc.choice.grid} onChange={pc.choice.setGrid} isDisabled={!shown}>
        Mesh grid
      </Toggle>
      {pc.choice.grid && v.gridState === 'computing' && <Note text="Finding the face edges…" />}
      {v.p.mode.kind !== 'difference' && <PictureTools v={v} />}
      {pc.errors.map((m) => (
        <Note key={m} text={m} error />
      ))}
      {range.ranged && (
        // The colour range of the shown snapshot, of the whole run, or fixed; icons only
        <div className="fv-range" role="group" aria-label="Colour range">
          {RANGE_TOGGLES.map((t) => (
            <IconToggle key={t.mode} icon={t.icon} label={t.label} isSelected={range.rangeMode === t.mode} onChange={() => range.chooseRange(t.mode)} isDisabled={!shown} />
          ))}
        </div>
      )}
      <IconButton
        variant="ghost"
        icon="face-on"
        label={layers?.twoD ? `View face on (along ${AXIS_NAMES[layers.thin]})` : 'View face on (the nearest axis)'}
        onPress={v.faceOn}
        isDisabled={!shown}
        className="fv-face-on"
      />
      <IconButton variant="ghost" icon="image" label="Save the view as PNG…" onPress={() => void v.savePng().catch(() => undefined)} isDisabled={!shown} className="fv-save-png" />
      {range.run.error && <Note text={range.run.error} error />}
      <SavedNote saved={v.saved} />
      <span className="fv-tools-gap" />
      <BackendNote backend={v.backend} />
    </div>
  );
}

/** The frame's attributes: what is drawn, read by the tests. */
function frameData(v: View) {
  const { d, pc, drawnRange } = v;
  const shown = d.shown;
  const bar = scaleBarOf(v);
  return {
    'data-ready': pc.fieldDrawn ? '' : undefined,
    'data-snapshot': shown?.snapshot,
    'data-step': shown?.info.snapshots[shown.snapshot]?.step,
    ...pictureData(pc.pics, pc.req, storeKeyOf(v.p.store), shown?.snapshot ?? null),
    'data-range': drawnRange ? `${drawnRange.lo} ${drawnRange.hi}` : undefined,
    'data-scale': bar?.length,
    // the view names its readout, domain, scale bar and legend's ticks, then the numbers outside it it was given
    'data-provenance': `${v.tagBase}-readout ${v.tagBase}-domain ${v.tagBase}-scalebar ${v.p.mode.kind !== 'side' ? tickKeys(v.tagBase) : ''}${v.parts.names ? ` ${v.parts.names}` : ''}`,
  };
}

/** The scale bar of a face-on 2D view (the egui Studio's rule). */
function scaleBarOf(v: View) {
  const { layers } = v.pc;
  const s = v.scale;
  return layers?.twoD && s && s.axis === layers.thin ? scaleBar(s.perPixel, s.widthPx) : null;
}

function Frame({ v }: { v: View }) {
  const { d, pc, readout } = v;
  const twoD = pc.layers?.twoD === true;
  return (
    <div
      className="fv-frame"
      role="application"
      aria-roledescription="field view"
      aria-label={`${v.quantity} on the boundary surface. ${
        twoD ? 'Arrow keys pan' : 'Arrow keys orbit'
      }, plus and minus zoom, F frames the domain, O turns the view face on, Home resets the view; the value at the centre is read out.`}
      tabIndex={d.shown ? 0 : -1}
      {...readout.handlers}
      {...frameData(v)}
    >
      <Canvas v={v} />
      <FramePanels v={v} />
      <FixedRange v={v} />
      <ScaleBar v={v} />
      <WorkProgress scope={v.tagBase} />
      {v.moved && d.shown && <IconButton icon="reset-view" label="Reset view" onPress={v.reset} className="fv-reset" />}
      {readout.hover?.by === 'keyboard' && <span className="fv-crosshair" aria-hidden="true" />}
      {/* A load's progress is WorkProgress's (above), shown after PROGRESS_AFTER_MS; this box is for errors */}
      {d.phase.kind === 'error' && (
        <div className="fv-status" role="alert" data-words="exception">
          <span className="fv-status-line">{d.phase.message}</span>
          <span className="fv-status-line fv-hint">{d.phase.hint}</span>
          <Button onPress={d.retry}>Try again</Button>
        </div>
      )}
    </div>
  );
}

function Canvas({ v }: { v: View }) {
  const { d, pc } = v;
  const { drawn } = pc.pics;
  const { shown, opened } = d;
  const layers = pc.layers;
  return (
    <FieldCanvas
      ref={v.api}
      surface={opened?.surface ?? null}
      values={shown?.values ?? null}
      valuesPer={shown?.per ?? 'cell'}
      range={v.drawnRange}
      grid={pc.choice.grid}
      forceWebGL={v.p.mode.kind === 'run' && v.p.mode.forceWebGL === true}
      onBackend={v.setBackend}
      onMoved={v.setMoved}
      onView={v.onView}
      onDrawn={d.onDrawn}
      onGridState={v.setGridState}
      cut={pc.req.cut}
      engineCut={drawn.engineCut}
      engineArrows={drawn.engineArrows}
      iso={drawn.iso ?? drawn.slice}
      streamlines={drawn.streamlines}
      onPictureDrawn={v.setPictureDrawn}
      prepared={opened?.prepared ?? null}
      scalars={shown?.scalars ?? null}
      thin={layers?.twoD ? layers.thin : null}
      shared={v.parts.camera}
    />
  );
}

/** The panels of the pictures drawn: the cut plane, the iso-surface's level, the streamlines' rake. */
function FramePanels({ v }: { v: View }) {
  const { pc, drawnRange } = v;
  const { layers, req, choice } = pc;
  const unit = v.d.shown?.fieldInfo.unit ?? '';
  if (!(req.cut || req.isoLevel !== null || req.rake) || !layers || !v.d.shown) return null;
  return (
    <div className="fv-panels">
      {req.cut && <CutPanel cut={req.cut} layers={layers} unit={pc.length.unit} onCut={choice.setCut} />}
      {req.isoLevel !== null && drawnRange && (
        <IsoPanel level={req.isoLevel} lo={drawnRange.lo} hi={drawnRange.hi} quantity={v.quantity} unit={unit} onLevel={(x) => choice.setIso(Math.fround(x))} />
      )}
      {req.rake && <StreamPanel rake={req.rake} layers={layers} onRake={choice.setRake} />}
    </div>
  );
}

/** The fixed range's two ends; keys and pointer stay in the panel (not the orbit). */
function FixedRange({ v }: { v: View }) {
  const { range } = v;
  if (!range.ranged || range.rangeMode !== 'fixed' || !v.d.shown) return null;
  const unit = v.d.shown.fieldInfo.unit;
  const of = unit ? `, ${unit}` : '';
  const keep = (e: { stopPropagation: () => void }) => e.stopPropagation();
  const format = { useGrouping: false, maximumSignificantDigits: 9 };
  return (
    <div className="fv-fixed" role="group" aria-label="Fixed colour range" onKeyDown={keep} onPointerMove={keep} onPointerDown={keep}>
      <NumberField aria-label={`Bottom of the fixed range${of}`} value={range.fixedLo} onChange={range.setFixedLo} formatOptions={format} className="fv-fixed-field" />
      <NumberField aria-label={`Top of the fixed range${of}`} value={range.fixedHi} onChange={range.setFixedHi} formatOptions={format} className="fv-fixed-field" />
      {'problem' in range.fixed && (
        <span className="fv-note fv-note--error" data-words="exception">
          {range.fixed.problem}
        </span>
      )}
    </div>
  );
}

/** The scale bar of a face-on 2D view (the egui Studio's rule), in the picture Save PNG writes. */
function ScaleBar({ v }: { v: View }) {
  const bar = scaleBarOf(v);
  if (!bar) return null;
  const { length } = v.pc;
  return (
    <div className="fv-scalebar" data-length={bar.length} data-length-unit={length.from} title={length.why}>
      <span className="fv-scalebar-bar" style={{ width: `${bar.px}px` }} aria-hidden="true" />
      <span data-words="data">
        <Traced
          pkey={`${v.tagBase}-scalebar`}
          subject={() => (v.d.opened ? { kind: 'number', source: scaleBarValue({ run: runName(v.d.opened.info.path), shown: fmtGlance(bar.length), value: bar.length, unit: length }) } : null)}
        >
          {`${fmtGlance(bar.length)} ${length.unit}`}
        </Traced>
      </span>
    </div>
  );
}

/** A step or a time of the caption as it is shown (nothing for none). */
const glanceOf = (x: number | null | undefined): string => (typeof x === 'number' ? fmtGlance(x) : '');

function Info({ v, shown }: { v: View; shown: Shown }) {
  const { drawnRange } = v;
  const unit = shown.fieldInfo.unit;
  return (
    <>
      {v.p.mode.kind !== 'side' && drawnRange && <Legend lut={v.lut} quantity={v.quantity} unit={unit} lo={drawnRange.lo} hi={drawnRange.hi} provenance={{ prefix: v.tagBase, of: (t) => legendFact(v, shown, t) }} />}
      {/* Not a paragraph; the run's name is said to readers (the panel and the run list name it) */}
      <Caption v={v} shown={shown} />
      <Readout v={v} shown={shown} />
    </>
  );
}

/** Where the range of the legend comes from: a difference's, the whole run's, a typed one, or the snapshot's. */
function legendRange(v: View, shown: Shown): LegendRange {
  const { range } = v;
  const diff = v.parts.difference;
  if (diff) return { kind: 'difference', baseline: diff.baseline, snapshot: shown.snapshot, of: shown.info.snapshots.length };
  if (range.modeRange && range.rangeMode === 'run' && range.run.runRange) return { kind: 'run', snapshots: range.run.runRange.snapshots };
  if (range.modeRange && range.rangeMode === 'fixed') return { kind: 'fixed' };
  return { kind: 'snapshot' };
}

/** The provenance of a tick of the legend; the view names it, after its readout. */
function legendFact(v: View, shown: Shown, t: Tick): ProvenanceSubject {
  const diff = v.parts.difference;
  const snap = shown.info.snapshots[shown.snapshot];
  return {
    kind: 'number',
    source: legendTick({
      ...t,
      run: diff?.run ?? runName(shown.info.path),
      quantity: v.quantity,
      unit: shown.fieldInfo.unit,
      range: legendRange(v, shown),
      snapshot: diff?.snapshot ?? shown.snapshot,
      of: diff?.of ?? shown.info.snapshots.length,
      step: snap?.step ?? null,
      time: snap?.time ?? null,
    }),
  };
}

/** A step or a time of the caption opens its provenance (the store's snapshot record), as the time panel's do. */
function snapFact(shown: Shown, q: 'step' | 'time', x: number | null | undefined): ProvenanceSubject | null {
  const snap = shown.info.snapshots[shown.snapshot];
  if (!snap) return null;
  return {
    kind: 'number',
    source: snapshotFactValue({
      run: runName(shown.info.path),
      quantity: q,
      // the caption shows it through the glance formatter; the exact value stays in `exact`
      shown: glanceOf(x),
      value: x ?? null,
      snapshot: shown.snapshot,
      of: shown.info.snapshots.length,
      step: snap.step,
      time: snap.time,
    }),
  };
}

/** How many surface cells lie outside the fixed range (drawn in its end colours), or null without one. */
function outsideOf(v: View, shown: Shown) {
  const { range } = v;
  if (!range.ranged || range.rangeMode !== 'fixed' || 'problem' in range.fixed) return null;
  return (shown.per === 'triangle' ? cellsOutsideOf : cellsOutside)(shown.surface.cells, shown.values, range.fixed.lo, range.fixed.hi);
}

function Caption({ v, shown }: { v: View; shown: Shown }) {
  const unit = shown.fieldInfo.unit;
  const snap = shown.info.snapshots[shown.snapshot];
  const outside = outsideOf(v, shown);
  return (
    <div className="fv-caption">
      <b className="sr-only" data-words="data">{v.parts.title ?? runName(shown.info.path)}</b> ·{' '}
      <span data-words="data">
        {v.quantity}
        {unit ? `, ${unit}` : ''}
      </span>{' '}
      <Quiet>
        · snapshot {shown.snapshot + 1} of {shown.info.snapshots.length}
      </Quiet>{' '}
      · step{' '}
      <span data-words="data">
        <Provenance subject={() => snapFact(shown, 'step', snap?.step)}>{glanceOf(snap?.step)}</Provenance>
      </span>{' '}
      · t ={' '}
      <span data-words="data">
        <Provenance subject={() => snapFact(shown, 'time', snap?.time)}>{glanceOf(snap?.time)}</Provenance>
      </span>
      {/* The colour map and the mesh size are said to readers (the legend shows the range) */}
      <Quiet>
        {' '}
        · {rangeWords(v.parts.range !== undefined, v.range)} · {shown.surface.cells.length} triangles of {shown.info.nCells} cells
      </Quiet>
      <Domain v={v} shown={shown} />
      {outside && outside.outside > 0 && (
        <span data-words="exception" data-outside={outside.outside}>
          {` · ${outside.outside} of ${outside.of} surface cells outside the fixed range, drawn in its end colours`}
        </span>
      )}
    </div>
  );
}

/**
 * The domain's size (the egui Studio's "domain 2 x 1 m"): the stored mesh's extents in the unit the engine names for
 * them, where it comes from said in the tooltip.
 */
function Domain({ v, shown }: { v: View; shown: Shown }) {
  const { layers, length } = v.pc;
  if (!layers) return null;
  const domainFact = (): ProvenanceSubject | null => {
    const { axes, extents } = domainExtents(layers);
    // shown through the glance formatter, its Rounded fact said so
    return glanceRounded({ kind: 'number', source: domainValue({ run: runName(shown.info.path), shown: domainGlance(extents), unit: length, extents, axes: axes.map((k) => AXIS_NAMES[k] ?? String(k)), twoD: layers.twoD }) });
  };
  return (
    <span className="fv-domain" data-words="data" data-domain={domainText(layers)} data-length-unit={length.from} title={`Domain${layers.twoD ? ' (2D: the two in-plane extents)' : ''}. ${length.why}`}>
      {' · '}
      <Traced pkey={`${v.tagBase}-domain`} subject={domainFact}>
        {`${domainGlance(domainExtents(layers).extents)} ${length.unit}`}
      </Traced>
    </span>
  );
}

function Readout({ v, shown }: { v: View; shown: Shown }) {
  const { hover, pointerAt, pinned } = v.readout;
  const { quantity } = v;
  const unit = shown.fieldInfo.unit;
  const keyboard = hover?.by === 'keyboard';
  return (
    <div className="fv-readout" aria-live={keyboard ? 'polite' : 'off'} data-pointer={pointerAt || undefined}>
      <span className="fv-readout-label">
        <span data-words="data">{quantity}</span>
        <Quiet>{` at the ${keyboard ? 'centre' : 'cursor'}`}</Quiet>
        {unit ? <span data-words="data">{`, ${unit}`}</span> : ''}
      </span>
      {hover ? (
        <>
          <output
            className="fv-readout-value"
            // The stored f32, in the text that reads back as the same f32; shown: its glance
            data-value={f32Text(hover.pick.value)}
            data-cell={hover.pick.cell}
            data-triangle={hover.pick.triangle}
            data-point={hover.pick.point?.join(' ')}
          >
            <Provenance
              // a key of this view's own (two views of a comparison have a readout each)
              pkey={`${v.tagBase}-readout`}
              onOpenChange={(o) => (pinned.current = o)}
              subject={{ kind: 'number', source: { ...readoutValue(shown, quantity, hover.pick), exact: f32Text(hover.pick.value) } }}
            >
              {fmtGlance(hover.pick.value)}
            </Provenance>
          </output>
          <span className="fv-readout-where sr-only" data-words="data">
            cell {hover.pick.cell} · triangle {hover.pick.triangle}
          </span>
        </>
      ) : (
        <Quiet>Point at the surface to read the stored value.</Quiet>
      )}
    </div>
  );
}

/** The stored value of the cell under the cursor, as its provenance gives it. */
function readoutValue(shown: Shown, quantity: string, pick: Pick) {
  const snap = shown.info.snapshots[shown.snapshot];
  return cellValue({
    run: runName(shown.info.path),
    quantity,
    shown: fmtGlance(pick.value),
    value: pick.value,
    unit: shown.fieldInfo.unit,
    cell: pick.cell,
    triangle: pick.triangle,
    snapshot: shown.snapshot,
    of: shown.info.snapshots.length,
    step: snap?.step ?? 0,
    time: snap?.time ?? null,
  });
}
