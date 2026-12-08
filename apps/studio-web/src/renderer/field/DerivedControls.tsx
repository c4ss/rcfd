// The derived-picture controls of the field viewport: one control per derived
// picture (cut plane, vectors, iso-surface, streamlines), each a pictogram whose name is its accessible name and
// tooltip. One that does not apply to this store is a dashed, focusable chip that says why in its accessible name and
// in the tooltip shown on hover and keyboard focus, not as standing text. When the cut plane is on, a small panel
// in the frame's top left corner sets its axis, its position (a value to act on) and the side that is kept.
//
// The pictures are the engine's (useDerived): `rcfd post derive` of the shown snapshot through the data door
// (data.derive), the GLB read by ./glb.ts, with the view's tag so that a superseded request is cancelled.
// The iso-surface's panel sets its level within the shown field's range; the streamlines' panel the axis their seed
// line runs along and the number of seeds. useArrows (the Studio's own arrows, T3) is kept for the tests' reference.
import { useEffect, useState, type KeyboardEvent, type PointerEvent } from 'react';
import { Focusable, ToggleButton, TooltipTrigger } from 'react-aria-components';
import type { DeriveArgs, StoreRef } from '../../shared/data.js';
import { cancelLoads, loadDerived } from '../data/door.js';
import { readGlb, type Glb } from './glb.js';
import { AXIS_NAMES, storeKeyOf, type Axis, type Cut } from '../../shared/data.js';
import { fmtGlance } from '../../shared/glance.js';
import { IconButton, SegmentedToggle, Slider, Tooltip } from '../ui/index.js';
import {
  availability,
  DERIVED_ICON,
  DERIVED_KINDS,
  DERIVED_NAME,
  type DerivedContext,
  type DerivedKind,
  type Layers,
  type Rake,
} from './derived.js';
import { lifetime } from '../../shared/lifetime.js';

function DerivedIcon({ kind }: { kind: DerivedKind }) {
  return (
    <svg className="ui-icon" width={14} height={14} viewBox="0 0 14 14" aria-hidden="true" focusable="false" data-icon={`derived-${kind}`}>
      <path d={DERIVED_ICON[kind]} />
    </svg>
  );
}

interface DerivedControlsProps {
  /** Null until the store and its surface are read (every control is then unavailable, saying so). */
  readonly ctx: DerivedContext | null;
  readonly cut: Cut | null;
  readonly onCut: (cut: Cut | null) => void;
  readonly vectors: boolean;
  readonly onVectors: (on: boolean) => void;
  /** The cut a new cut plane starts from. */
  readonly startCut: (() => Cut) | null;
  /** The engine's iso-surface and streamlines are on. */
  readonly iso?: boolean;
  readonly onIso?: (on: boolean) => void;
  readonly streamlines?: boolean;
  readonly onStreamlines?: (on: boolean) => void;
}

/** The controls in the viewport's tool row. */
export function DerivedControls({ ctx, cut, onCut, vectors, onVectors, startCut, iso = false, onIso, streamlines = false, onStreamlines }: DerivedControlsProps) {
  const ready: DerivedContext = ctx ?? { layers: null, fields: [], nCells: 0 };
  return (
    <div className="fv-derived" role="group" aria-label="Derived pictures">
      {DERIVED_KINDS.map((kind) => {
        const a = availability(kind, ready);
        const name = DERIVED_NAME[kind];
        if (!a.ok) {
          const words = `${name}, unavailable: ${a.reason}`;
          return (
            <TooltipTrigger key={kind} delay={300}>
              <Focusable>
                <span className="ui-unavailable fv-derived-off" role="button" aria-disabled="true" tabIndex={0} aria-label={words} data-derived={kind}>
                  <DerivedIcon kind={kind} />
                </span>
              </Focusable>
              <Tooltip>{words}</Tooltip>
            </TooltipTrigger>
          );
        }
        const on = kind === 'cut' ? cut !== null : kind === 'vectors' ? vectors : kind === 'iso' ? iso : streamlines;
        const set = (v: boolean) => {
          if (kind === 'cut') onCut(v && startCut ? startCut() : null);
          else if (kind === 'vectors') onVectors(v);
          else if (kind === 'iso') onIso?.(v);
          else onStreamlines?.(v);
        };
        return (
          <TooltipTrigger key={kind} delay={600}>
            <ToggleButton className="ui-segment ui-segment--single fv-derived-on" aria-label={name} isSelected={on} onChange={set} data-derived={kind}>
              <DerivedIcon kind={kind} />
            </ToggleButton>
            <Tooltip>{name}</Tooltip>
          </TooltipTrigger>
        );
      })}
    </div>
  );
}

const AXES = AXIS_NAMES.map((n, i) => ({ id: String(i), label: n }));
const toAxis = (id: string): Axis => (id === '1' ? 1 : id === '2' ? 2 : 0);

/**
 * The cut plane's panel in the frame: axis, position, side kept. Keys
 * and pointer stay in the panel (not the orbit).
 */
export function CutPanel({ cut, layers, unit, onCut }: { cut: Cut; layers: Layers; unit: string; onCut: (cut: Cut) => void }) {
  const lo = layers.min[cut.axis];
  const hi = layers.max[cut.axis];
  const keep = (e: KeyboardEvent | PointerEvent) => e.stopPropagation();
  return (
    <div className="fv-cut" role="group" aria-label="Cut plane" onKeyDown={keep} onPointerMove={keep} onPointerDown={keep}>
      <SegmentedToggle
        aria-label="Cut plane normal axis"
        options={AXES}
        selected={String(cut.axis)}
        onChange={(id) => {
          const axis = toAxis(id);
          onCut({ axis, at: Math.fround(0.5 * (layers.min[axis] + layers.max[axis])), keep: cut.keep });
        }}
      />
      <Slider
        className="fv-cut-slider"
        label={`Plane at ${AXIS_NAMES[cut.axis]}, ${unit}`}
        minValue={lo}
        maxValue={hi}
        step={(hi - lo) / 200 || 1}
        value={cut.at}
        formatOptions={{ maximumSignificantDigits: 6 }}
        onChange={(v) => onCut({ ...cut, at: Math.fround(v) })}
      />
      {/* The value through the glance formatter (the slider's own output is not shown) */}
      <span className="fv-cut-value">{fmtGlance(cut.at)}</span>
      <IconButton
        icon="sort"
        label={cut.keep === 'below' ? `Keep the side above the plane (now below, ${AXIS_NAMES[cut.axis]} up to the plane)` : `Keep the side below the plane (now above)`}
        onPress={() => onCut({ ...cut, keep: cut.keep === 'below' ? 'above' : 'below' })}
      />
    </div>
  );
}

// ----: the engine's derived pictures --------------------------------------------------------------------------

type DerivedPicture =
  | { readonly kind: 'off' }
  | { readonly kind: 'error'; readonly key: string; readonly message: string }
  /** `glb` is the last picture made (it stays shown while a newer one is made); `key` names what it was made for. */
  | { readonly kind: 'on'; readonly key: string; readonly glb: Glb; readonly loading: boolean };

/** The key a picture is made for: the store, the snapshot and the engine's arguments. */
export function pictureKey(storeKey: string, snapshot: number, args: DeriveArgs): string {
  return `${storeKey}\u0000${snapshot}\u0000${JSON.stringify(args)}`;
}

/**
 * One picture the engine makes of a snapshot (`rcfd post derive` through the data door), again whenever the store,
 * snapshot or arguments change; a superseded request is cancelled by its tag. Null arguments give `off`.
 */
export function useDerived(store: StoreRef, snapshot: number | null, args: DeriveArgs | null, tagBase: string, what: string): DerivedPicture {
  const [state, setState] = useState<DerivedPicture>({ kind: 'off' });
  const storeKey = storeKeyOf(store);
  const argsKey = args ? JSON.stringify(args) : '';
  useEffect(() => {
    if (!args || snapshot === null) {
      setState({ kind: 'off' });
      return;
    }
    const life = lifetime();
    const key = pictureKey(storeKey, snapshot, args);
    const tag = `${tagBase}-${args.kind}-${snapshot}`.slice(0, 64);
    setState((s) => (s.kind === 'on' ? { ...s, loading: true } : s));
    void (async () => {
      const r = await loadDerived(store, snapshot, args, { tag });
      if (!life.alive()) return;
      if (!r.ok) {
        if (r.error.code === 'cancelled') return;
        setState({ kind: 'error', key, message: `${what} could not be made by the engine: ${r.error.message}` });
        return;
      }
      let glb: Glb;
      try {
        glb = readGlb(r.result.glb);
      } catch (e) {
        setState({ kind: 'error', key, message: `${what}: the engine's file could not be read (${e instanceof Error ? e.message : String(e)}).` });
        return;
      }
      setState({ kind: 'on', key, glb, loading: false });
    })();
    return () => {
      life.end();
      void cancelLoads(tag);
    };
    // `store` is named by storeKey, `args` by argsKey
  }, [storeKey, snapshot, argsKey, tagBase, what]);
  return state;
}

/** The iso-surface's panel in the frame: its level, in the shown field's range. */
export function IsoPanel({ level, lo, hi, quantity, unit, onLevel }: { level: number; lo: number; hi: number; quantity: string; unit: string; onLevel: (v: number) => void }) {
  const keep = (e: KeyboardEvent | PointerEvent) => e.stopPropagation();
  return (
    <div className="fv-cut fv-iso" role="group" aria-label="Iso-surface" onKeyDown={keep} onPointerMove={keep} onPointerDown={keep}>
      <Slider
        className="fv-cut-slider"
        label={`Level of ${quantity}${unit ? `, ${unit}` : ''}`}
        minValue={lo}
        maxValue={hi}
        step={(hi - lo) / 200 || 1}
        value={level}
        formatOptions={{ maximumSignificantDigits: 6 }}
        onChange={onLevel}
      />
      <span className="fv-cut-value">{fmtGlance(level)}</span>
    </div>
  );
}

/** The streamlines' panel in the frame: the axis their rake runs along and how many seeds it has. */
export function StreamPanel({ rake, layers, onRake }: { rake: Rake; layers: Layers; onRake: (r: Rake) => void }) {
  const keep = (e: KeyboardEvent | PointerEvent) => e.stopPropagation();
  const axes = AXES.filter((a) => !layers.twoD || Number(a.id) !== layers.thin);
  return (
    <div className="fv-cut fv-stream" role="group" aria-label="Streamlines" onKeyDown={keep} onPointerMove={keep} onPointerDown={keep}>
      <SegmentedToggle aria-label="Seed line along" options={axes} selected={String(rake.axis)} onChange={(id) => onRake({ ...rake, axis: toAxis(id) })} />
      <Slider className="fv-cut-slider" label="Seeds" minValue={2} maxValue={60} step={1} value={rake.n} onChange={(v) => onRake({ ...rake, n: Math.round(v) })} />
      <span className="fv-cut-value">{fmtGlance(rake.n)}</span>
    </div>
  );
}
