// The mesh grid's edges, computed off the renderer's main thread: the field viewport posts the surface, this
// answers the segments (src/renderer/field/surface.ts, gridEdges), transferred without a copy.
import { gridEdges } from './surface.js';

interface GridRequest {
  readonly id: number;
  readonly points: Float32Array;
  readonly triangles: Uint32Array;
  readonly cells: Uint32Array;
}

// taken once: the unit tests stand in for the worker's global scope only while they import this module
const scope = self;

scope.onmessage = (e: MessageEvent<GridRequest>) => {
  const { id, points, triangles, cells } = e.data;
  const segments = gridEdges({ points, triangles, cells });
  scope.postMessage({ id, segments }, { transfer: [segments.buffer] });
};
