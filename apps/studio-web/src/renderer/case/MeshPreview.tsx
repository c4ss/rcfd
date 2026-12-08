// The mesh preview of the case editor: the mesh the session's case runs on, drawn before any run. The
// engine builds it and writes it as a mesh-only field store into the
// project's `.rcfd/previews/<mesh hash>/`; the Studio reads that store with its store reader (route local, the reader
// that matches the Rust one bit for bit) and draws its boundary surface on the field canvas, one colour per patch,
// with the mesh grid over it; a 2D mesh is drawn orthographic along its thin axis.
//
// - The session's settings are previewed, saved or not: a preview is asked for when the editor opens and again
//   PREVIEW_DEBOUNCE_MS after the last settings change. A newer request makes the Studio ignore an older reply (the
//   engine call itself runs to its end).
// - A case with [mesh.adapt] shows the mesh the run starts on, says that the first step adapts it, and offers the final
// mesh with its cost said first (the run's adaptive loop: cycles + 1 solves) (a).
// - A mesh whose counts give more cells than the engine's preview limit is refused by the engine; the refusal is shown
//   with Build anyway (force), Q4 (b).
// -: at rest the panel carries no chrome words: its heading is for readers, the counts and patch names are data.
import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { PatchSurfaceData } from '../../shared/data.js';
import type { FieldCanvasApi } from '../field/FieldCanvas.js';
import { isReply, patchRange, previewsDir, shownSurface, thinAxis, type PreviewReply } from './preview.js';
import { dispatch } from '../actions/index.js';
import { loadPatchSurface } from '../data/door.js';
import { colourOf, lutBytes } from '../field/colormap.js';
import { EngineRecovery } from '../help/Recovery.js';
import { Button, StatePictogram } from '../ui/index.js';
import { abortable, beginWork } from '../work/work.js';

const FieldCanvas = lazy(() => import('../field/FieldCanvas.js').then((m) => ({ default: m.FieldCanvas })));

/** Time after the last settings change before the preview is built again. */
const PREVIEW_DEBOUNCE_MS = 500;

interface Shown {
  readonly reply: PreviewReply;
  readonly surface: PatchSurfaceData;
}

interface Failure {
  readonly code: unknown;
  readonly message: string;
  /** Refused by the cell estimate: Build anyway offers `force`. */
  readonly tooLarge: boolean;
}

const LUT = lutBytes();
const hex = (c: readonly number[]) => `#${c.map((x) => x.toString(16).padStart(2, '0')).join('')}`;

const number = (n: number) => n.toLocaleString('en-US');

type Built = { readonly shown: Shown } | { readonly failure: Failure };

/** One build of the preview: the engine's mesh.preview, then its store read back; throws when cancelled. */
async function buildOnce(session: string, folder: string, adapt: 'base' | 'final', force: boolean, signal: AbortSignal): Promise<Built> {
  const r = await abortable(dispatch('mesh.preview', { session, dir: previewsDir(folder), adapt, ...(force ? { force: true } : {}) }), signal);
  if (!r.ok) return { failure: { code: r.error.code, message: r.error.message, tooLarge: r.error.code === 1004 && /pass force: true/.test(r.error.message) } };
  if (!isReply(r.result)) return { failure: { code: 'internal', message: 'the engine’s reply is not a mesh preview', tooLarge: false } };
  const reply = r.result;
  const s = await abortable(loadPatchSurface({ route: 'local', path: reply.path }, { tag: `mesh-preview-${session}` }), signal);
  if (!s.ok) return { failure: { code: s.error.code, message: s.error.message, tooLarge: false } };
  if (s.result.meshHash !== reply.mesh_hash) return { failure: { code: 'store', message: `the store holds mesh ${s.result.meshHash}, not ${reply.mesh_hash}`, tooLarge: false } };
  return { shown: { reply, surface: s.result } };
}

/** The preview built on open and after each settings change; the last mesh that built stays when a later build fails. */
function usePreview(session: string, folder: string, settingsEpoch: number) {
  const [shown, setShown] = useState<Shown | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);
  const [building, setBuilding] = useState(false);
  const [adapt, setAdapt] = useState<'base' | 'final'>('base');
  const generation = useRef(0);

  const build = useCallback(
    async (opts: { adapt: 'base' | 'final'; force: boolean }) => {
      const mine = ++generation.current;
      setBuilding(true);
      const work = beginWork({ kind: 'mesh.preview', scope: 'case-editor', label: `Building the mesh preview of session ${session}`, word: 'Building the mesh' });
      let next: Built | null = null;
      try {
        next = await buildOnce(session, folder, opts.adapt, opts.force, work.signal);
      } catch {
        // cancelled: the reply is dropped, the mesh on screen stays
      } finally {
        work.end();
      }
      if (mine !== generation.current) return; // a newer request: this reply is ignored
      setBuilding(false);
      if (next && 'shown' in next) {
        setShown(next.shown);
        setFailure(null);
      } else if (next) setFailure(next.failure);
    },
    [session, folder],
  );

  // on open, and after each settings change (debounced); a change goes back to the starting mesh of a [mesh.adapt] case,
  // so that an edit never starts the adaptive loop's solves unasked
  const buildRef = useRef(build);
  buildRef.current = build;
  const first = useRef(true);
  const epoch = useRef(settingsEpoch);
  useEffect(() => {
    if (epoch.current !== settingsEpoch && adapt === 'final') {
      epoch.current = settingsEpoch;
      setAdapt('base');
      return;
    }
    epoch.current = settingsEpoch;
    const now = first.current;
    first.current = false;
    const t = setTimeout(() => void buildRef.current({ adapt, force: false }), now ? 0 : PREVIEW_DEBOUNCE_MS);
    return () => clearTimeout(t);
  }, [settingsEpoch, session, adapt]);
  return { shown, failure, building, adapt, setAdapt, build };
}

export function MeshPreview({ session, folder, settingsEpoch }: { session: string; folder: string; settingsEpoch: number }) {
  const { shown, failure, building, adapt, setAdapt, build } = usePreview(session, folder, settingsEpoch);
  /** Hidden patches by name, so a rebuild with the same patches keeps the choice. */
  const [hiddenNames, setHiddenNames] = useState<ReadonlySet<string>>(new Set());
  /** The values the canvas last finished drawing (its first picture of them is on screen). */
  const [painted, setPainted] = useState<Float32Array | null>(null);
  const canvas = useRef<FieldCanvasApi>(null);

  const hidden = useMemo(() => new Set((shown?.reply.patches ?? []).flatMap((p, i) => (hiddenNames.has(p.name) ? [i] : []))), [shown, hiddenNames]);
  const drawn = useMemo(() => (shown ? shownSurface(shown.surface, hidden) : null), [shown, hidden]);
  const range = useMemo(() => patchRange(shown?.reply.patches.length ?? 1), [shown]);

  if (failure?.code === -32601) {
    return (
      <p className="mp-note" data-words="exception">
        This engine has no mesh preview; the Studio starts it with rcfd serve --ui.
      </p>
    );
  }

  return (
    <div className="mp" aria-busy={building} data-mesh-hash={shown?.reply.mesh_hash} data-triangles={drawn ? drawn.values.length : undefined} data-drawn={drawn !== null && painted === drawn.values}>
      {/* an empty view only while the first mesh builds; a failure with nothing built shows the failure alone */}
      {(shown || !failure) && (
        <div className="mp-view">
          {drawn && (
            <Suspense fallback={null}>
              <FieldCanvas
                ref={canvas}
                surface={drawn.surface}
                values={drawn.values}
                valuesPer="triangle"
                range={range}
                grid
                forceWebGL={false}
                onBackend={() => undefined}
                onMoved={() => undefined}
                // A 2D mesh is drawn orthographic, straight along its thin axis, and pans and zooms
                thin={shown?.reply.two_d ? thinAxis(shown.reply.bounds) : null}
                onDrawn={setPainted}
              />
            </Suspense>
          )}
        </div>
      )}
      {shown && (
        <>
          <p className="mp-facts" data-words="data">
            {number(shown.reply.cells)} cells · {number(shown.reply.points)} points{shown.reply.two_d ? ' · 2D' : ''}
            <span className="sr-only"> · mesh {shown.reply.mesh_hash}</span>
          </p>
          <PatchList patches={shown.reply.patches} hiddenNames={hiddenNames} setHiddenNames={setHiddenNames} range={range} />
          {shown.reply.adapt && <AdaptNote adapt={shown.reply.adapt} building={building} setAdapt={setAdapt} />}
        </>
      )}
      {failure && <FailureNote failure={failure} hasShown={shown !== null} building={building} buildAnyway={() => void build({ adapt, force: true })} />}
    </div>
  );
}

function PatchList(p: { patches: PreviewReply['patches']; hiddenNames: ReadonlySet<string>; setHiddenNames: (s: ReadonlySet<string>) => void; range: ReturnType<typeof patchRange> }) {
  return (
    <ul className="mp-patches" aria-label="Patches shown">
      {p.patches.map((patch, i) => (
        <li key={patch.name}>
          <label data-words="data">
            <input
              type="checkbox"
              checked={!p.hiddenNames.has(patch.name)}
              onChange={(e) => {
                const next = new Set(p.hiddenNames);
                if (e.target.checked) next.delete(patch.name);
                else next.add(patch.name);
                p.setHiddenNames(next);
              }}
            />
            <span className="mp-swatch" style={{ background: hex(colourOf(LUT, i, p.range)) }} aria-hidden="true" />
            {patch.name} <span className="mp-faint">{patch.kind} · {number(patch.faces)}</span>
          </label>
        </li>
      ))}
    </ul>
  );
}

function AdaptNote({ adapt: a, building, setAdapt }: { adapt: NonNullable<PreviewReply['adapt']>; building: boolean; setAdapt: (a: 'base' | 'final') => void }) {
  return (
    <div className="mp-adapt">
      {a.pending ? (
        <>
          <p>[mesh.adapt]: the run starts on this mesh and adapts it in its first step.</p>
          <Button variant="chip" onPress={() => setAdapt('final')} isDisabled={building}>
            Show the adapted mesh ({a.cycles + 1} solves)
          </Button>
        </>
      ) : (
        <>
          <p>[mesh.adapt]: the mesh after the run’s first step ({a.solves} solves).</p>
          <Button variant="chip" onPress={() => setAdapt('base')} isDisabled={building}>
            Show the starting mesh
          </Button>
        </>
      )}
    </div>
  );
}

function FailureNote({ failure, hasShown, building, buildAnyway }: { failure: Failure; hasShown: boolean; building: boolean; buildAnyway: () => void }) {
  return (
    <div className="mp-failed" role="alert" data-words="exception">
      <p className="ce-refused">
        <StatePictogram state="failed" />
        <span>
          Mesh preview failed{hasShown ? ' (the mesh shown is the last one that built)' : ''}: {failure.message}
        </span>
      </p>
      <EngineRecovery code={failure.code} />
      {failure.tooLarge && (
        <Button onPress={buildAnyway} isDisabled={building}>
          Build anyway
        </Button>
      )}
    </div>
  );
}
