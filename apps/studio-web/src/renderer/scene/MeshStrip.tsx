// F-1596 (ADR 1681 D2, D5): what a window of a mesh says under its picture: the stages of the mesh's making, the engine's
// sentences, and the colour of each patch. A script outside rcfd can have written its name and its reason into them, so all
// of it is text, never markup.
import type { DrawnObject, MeshShown } from '../../shared/windows.js';
import { colourOf, colourRange } from '../field/colormap.js';
import { rangeOf } from './load.js';

export function MeshStrip({ mesh }: { readonly mesh: MeshShown }) {
  const { tool, reason } = mesh.making ?? {};
  const says = [...mesh.says, ...(reason ? [reason] : [])];
  if (!mesh.stages && says.length === 0) return null;
  return (
    <div className="sc-making" role="status" data-showing={mesh.showing} data-making={mesh.making?.state} data-words="data">
      {mesh.stages && (
        <ol aria-label={tool ? `Stages of the mesh, by ${tool}` : 'Stages of the mesh'}>
          {mesh.stages.map((s) => (
            <li key={s.stage} data-stage={s.stage} data-state={s.state}>
              {s.says}
            </li>
          ))}
        </ol>
      )}
      {says.map((s, i) => (
        <p key={i}>{s}</p>
      ))}
    </div>
  );
}

const hex = (c: readonly number[]) => `#${c.map((x) => x.toString(16).padStart(2, '0')).join('')}`;

/** The patches of object `n`, each with the colour it has in the picture. */
export function PatchLegend({ n, o, lut }: { readonly n: string; readonly o: DrawnObject; readonly lut: Uint8Array }) {
  const [lo, hi] = rangeOf(o)!;
  const range = colourRange(lo, hi);
  const patches = (o.patches ?? []).map((name, i) => ({ name, i })).filter(({ i }) => typeof o.patch_index !== 'number' || o.patch_index === i);
  return (
    <ul className="sc-patches" aria-label={`Patches of ${n}`} data-object={n} data-field="patch">
      {patches.map(({ name, i }) => (
        <li key={i} data-patch={name} data-words="data">
          <span className="sc-swatch" style={{ background: hex(colourOf(lut, i, range)) }} aria-hidden="true" />
          {name}
        </li>
      ))}
    </ul>
  );
}
