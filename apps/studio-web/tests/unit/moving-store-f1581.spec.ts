// F-1581 (ADR 1667), check W5: the Studio's reader over a store whose mesh moves. The store is written here byte by byte
// from the description in ADR 1666 D2, for a row of unit cells that is stretched, then gets a cell more (a `NEXT` frame),
// then is stretched again. The surface of each snapshot, its hash and its values must be those written. The last test asks
// through the worker (dist/, `npm run build`).
import { expect, test } from '@playwright/test';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { parseDataRequest } from '../../src/main/data/bridge.js';
import { LocalData } from '../../src/main/data/local.js';
import { DataRoots } from '../../src/main/data/roots.js';
import { fnv64, Store, STORE_FILE } from '../../src/main/data/tsstore.js';
import { appRoot } from '../support/rcfd.js';

const u64s = (v: readonly number[]): Buffer => {
  const b = Buffer.alloc(8 * v.length);
  v.forEach((x, i) => b.writeBigUInt64LE(BigInt(x), 8 * i));
  return b;
};
const f64s = (v: readonly number[]): Buffer => {
  const b = Buffer.alloc(8 * v.length);
  v.forEach((x, i) => b.writeDoubleLE(x, 8 * i));
  return b;
};
const sum = (b: Uint8Array): Buffer => {
  const s = fnv64(b);
  const o = Buffer.alloc(8);
  o.writeUInt32LE(s[0], 0);
  o.writeUInt32LE(s[1], 4);
  return o;
};
const hashBytes = (h: string): Buffer => Buffer.from(h, 'hex').reverse();

/** The length of the row at snapshot `i`, and its cells. */
const LENGTH = [2, 2.7, 3.1, 3.9] as const;
const CELLS = [2, 2, 3, 3] as const;
const HASH = ['00000000000000a0', '00000000000000a1', '00000000000000a2', '00000000000000a3'] as const;
const value = (i: number, c: number): number => 100 * i + c + 0.25;

const points = (i: number): number[] => {
  const n = CELLS[i]!;
  return Array.from({ length: n + 1 }, (_, k) => [[0, 0], [1, 0], [1, 1], [0, 1]].flatMap(([y, z]) => [(LENGTH[i]! * k) / n, y!, z!])).flat();
};

/** The mesh of `n` cells in a row with the points `xyz` (crates/rcfd-io/src/container.rs, `mesh_to_bytes`). */
function meshBytes(n: number, xyz: readonly number[]): Buffer {
  const p = (k: number, c: number): number => 4 * k + (c % 4);
  const across = (k: number): number[] => [0, 1, 2, 3].map((c) => p(k, c));
  const faces: number[][] = [];
  const owner: number[] = [];
  for (let k = 1; k < n; k++) (faces.push(across(k)), owner.push(k - 1));
  for (let k = 0; k < n; k++) for (let c = 0; c < 4; c++) (faces.push([p(k, c), p(k + 1, c), p(k + 1, c + 1), p(k, c + 1)]), owner.push(k));
  faces.push(across(0).reverse(), across(n));
  owner.push(0, n - 1);
  const patch = (name: string, start: number, size: number) => ({ name, start, size });
  const json = Buffer.from(
    JSON.stringify({
      patches: [patch('sides', n - 1, 4 * n), patch('xmin', 5 * n - 1, 1), patch('xmax', 5 * n, 1)],
      cell_zones: [],
      face_zones: [],
      n_points: 4 * (n + 1),
      n_faces: faces.length,
      n_neighbour: n - 1,
      n_face_points: 4 * faces.length,
    }),
  );
  const neighbour = Array.from({ length: n - 1 }, (_, k) => k + 1);
  return Buffer.concat([u64s([json.length]), json, f64s(xyz), u64s(Array.from({ length: faces.length + 1 }, (_, k) => 4 * k)), u64s(faces.flat()), u64s(owner), u64s(neighbour)]);
}

/** The store as bytes, with the offset of its `NEXT` frame; `finished` writes the footer too. */
function moving(finished: boolean): { readonly bytes: Buffer; readonly next: number } {
  const head = Buffer.concat([Buffer.from('RCFDTSS\0', 'latin1'), Buffer.from([1, 0, 0, 0])]);
  let out = Buffer.concat([head, sum(head)]);
  const frame = (kind: string, payload: Buffer): number => {
    const at = out.length;
    const h = Buffer.concat([Buffer.from(kind, 'latin1'), u64s([payload.length]), sum(payload)]);
    out = Buffer.concat([out, h, sum(h), payload]);
    return at;
  };
  const sizes = (i: number): Buffer => Buffer.concat([hashBytes(HASH[i]!), u64s([CELLS[i]!, 4 * (CELLS[i]! + 1)])]);
  const first = frame('MOVE', Buffer.concat([sizes(0), meshBytes(2, points(0))]));
  let mesh = first;
  let next = -1;
  const snaps: [number, number, number, number][] = [];
  for (let i = 0; i < 4; i++) {
    const n = CELLS[i]!;
    let own = false;
    if (i > 0 && n === CELLS[i - 1]) own = true;
    else if (i > 0) {
      const raw = meshBytes(n, points(i));
      const words = Math.ceil(raw.length / 8);
      const whole = Buffer.concat([raw, Buffer.alloc(8 * words - raw.length)]);
      const s = Buffer.alloc(whole.length);
      for (let k = 0; k < words; k++) for (let j = 0; j < 8; j++) s[j * words + k] = whole[8 * k + j]!;
      mesh = next = frame('NEXT', Buffer.concat([sizes(i), u64s([raw.length]), zlib.deflateRawSync(s)]));
    }
    const info = (name: string, unit: string, v: readonly number[]) => ({ name, unit, location: 'cell', n: v.length, precision: 'f64', codec: 'raw', block_values: 1024, blocks: [frame('DATA', f64s(v))] });
    const moved = own ? { points: info('points', 'm', points(i)) } : {};
    const p = info('p', 'Pa', Array.from({ length: n }, (_, c) => value(i, c)));
    const dir = { step: i + 1, time: 0.1 * i, fields: [p], mesh: { at: mesh, hash: HASH[i], ...moved } };
    const at = frame('SNAP', Buffer.from(JSON.stringify(dir)));
    snaps.push([dir.step, dir.time, at, out.length]);
  }
  if (finished) {
    const foot = frame('FOOT', Buffer.from(JSON.stringify({ mesh: first, snapshots: snaps })));
    const t = Buffer.concat([u64s([foot]), Buffer.from('RTSE', 'latin1')]);
    out = Buffer.concat([out, t, sum(t)]);
  }
  return { bytes: out, next };
}

let root = '';
let made = 0;
const store = (bytes: Buffer): string => {
  const dir = path.join(root, `s${made++}`);
  mkdirSync(dir);
  writeFileSync(path.join(dir, STORE_FILE), bytes);
  return dir;
};
test.beforeAll(() => {
  root = mkdtempSync(path.join(os.tmpdir(), 'rcfd-studio-f1581-'));
});
test.afterAll(() => rmSync(root, { recursive: true, force: true }));

/** The greatest x of the triangles of patch `k`. */
const farthest = (s: { points: ArrayBuffer; triangles: ArrayBuffer; patch?: ArrayBuffer }, k: number): number => {
  const [p, t, of] = [new Float32Array(s.points), new Uint32Array(s.triangles), new Uint32Array(s.patch!)];
  return Math.max(...[...t].filter((_, i) => of[Math.floor(i / 3)] === k).map((c) => p[3 * c]!));
};

for (const finished of [true, false]) {
  test(`W5: the surface of each snapshot stands where it was written (${finished ? 'finished' : 'live'} store)`, () => {
    const s = new Store(store(moving(finished).bytes));
    try {
      expect([s.moves, s.indexSource.kind, s.snapshots.length]).toEqual([true, finished ? 'footer' : 'scanned', 4]);
      for (const i of [0, 2, 1, 3]) {
        const surface = s.surface(true, i);
        expect(farthest(surface, 2)).toBe(Math.fround(LENGTH[i]!));
        expect(farthest(surface, 1)).toBe(0);
        expect(new Uint32Array(surface.cells).length).toBe(2 * (4 * CELLS[i]! + 2));
        expect(s.meshHashAt(i)).toBe(HASH[i]);
        expect([...new Float64Array(s.field64(i, 'p'))]).toEqual(Array.from({ length: CELLS[i]! }, (_, c) => value(i, c)));
      }
      expect(() => s.surface(true)).toThrow(/the mesh of this run moves/);
    } finally {
      s.close();
    }
  });
}

test('W5: a changed byte of a later mesh is refused', () => {
  const { bytes, next } = moving(true);
  const at = next + 28 + 40;
  bytes[at] = bytes[at]! ^ 1;
  const s = new Store(store(bytes));
  try {
    expect(() => s.surface(true, 2)).toThrow(/payload checksum mismatch/);
    expect(farthest(s.surface(true, 1), 2)).toBe(Math.fround(LENGTH[1]));
  } finally {
    s.close();
  }
});

test('W5: the data port takes patchSurfaceAt with a snapshot, and the worker gives surface and values of one mesh', async () => {
  const dir = store(moving(true).bytes);
  const ref = { route: 'local', path: dir };
  expect(parseDataRequest({ op: 'patchSurfaceAt', id: 1, store: ref, snapshot: 2 })).toEqual({ ok: true, request: { op: 'patchSurfaceAt', id: 1, store: ref, snapshot: 2 } });
  expect(parseDataRequest({ op: 'patchSurfaceAt', id: 1, store: ref }).ok).toBe(false);
  const worker = new URL(`file:///${path.join(appRoot, 'dist', 'main', 'data', 'worker.js').replace(/\\/g, '/')}`);
  const roots = new DataRoots();
  roots.allow(root);
  const local = new LocalData(roots, worker);
  try {
    for (const i of [0, 2, 3, 1]) {
      const s = await local.patchSurface(dir, i).promise;
      const f = await local.surfaceField(dir, i, 'p').promise;
      if (s.kind !== 'patchSurface' || f.kind !== 'surfaceField') throw new Error(`${s.kind}, ${f.kind}`);
      expect([s.meshHash, f.meshHash]).toEqual([HASH[i], HASH[i]]);
      expect(farthest(s, 2)).toBe(Math.fround(LENGTH[i]!));
      expect([...new Float32Array(f.values)]).toEqual([...new Uint32Array(s.cells)].map((c) => Math.fround(value(i, c))));
    }
    await expect(local.surface(dir).promise).rejects.toThrow(/the mesh of this run moves/);
  } finally {
    await local.close();
  }
});
