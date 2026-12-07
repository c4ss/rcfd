// The mesh grid's edges, computed off the renderer's main thread: the field viewport posts the surface, this
// answers the segments (src/renderer/field/surface.ts, gridEdges), transferred without a copy.
import { gridEdges } from './surface.js';

interface GridRequest {
  readonly id: number;
  readonly points: Float32Array;
  readonly triangles: Uint32Array;
  readonly cells: Uint32Array;
}

self.addEventListener('message', (e: MessageEvent<GridRequest>) => {
  const { id, points, triangles, cells } = e.data;
  const segments = gridEdges({ points, triangles, cells });
  self.postMessage({ id, segments }, { transfer: [segments.buffer] });
});
