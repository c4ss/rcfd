// F-1423 (ADR 1556): the parts of the trial that need no window.
//
// - V1 (T8): the camera that a request took comes back as the person had it.
// - V2: the project port takes the person's answers to a request, and nothing else in their shape.
// - V3 (T3): the wing of the flow and the wing of the stress run are one body, of cells with a volume.
// - V4 (T9): the list of requests from a journal.
import { expect, test } from '@playwright/test';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { stageArgv, stageCommand } from '../../src/shared/stage.js';
import type { SceneView } from '../../src/shared/windows.js';
import { cross, dot, sub, type Vec3 } from '../../src/renderer/field/camera.js';
import { SceneCamera } from '../../src/renderer/scene/camera.js';
import { airMesh, requests, wingMesh } from '../../scripts/windows-trial.mjs';

const VIEW: SceneView = { eye: [-3, 4, 5], target: [1, 0.5, 0.5], up: [0, 0, 1], fov: 30 };
const OTHER: SceneView = { eye: [6, -2, 1], target: [0, 0, 0], up: [0, 0, 1], fov: 30 };

test('V1 (T8): the camera that a request took comes back as the person had it', () => {
  for (const ms of [0, 400]) {
    const frames: ((t: number) => void)[] = [];
    const frame = (f: (t: number) => void) => frames.push(f);
    const c = new SceneCamera();
    const at = () => JSON.stringify([c.camera.eye, c.camera.pivot, c.camera.rot, c.camera.fov]);
    c.go(VIEW, ms, frame);
    // never the person's: it stays where it is
    c.again();
    expect([c.camera.eye, c.moved]).toEqual([VIEW.eye, false]);
    c.key('ArrowRight');
    c.key('+');
    const theirs = at();
    c.go(OTHER, ms, frame);
    for (const t of [0, 100]) frames.splice(0).forEach((f) => f(t));
    expect(at()).not.toBe(theirs);
    c.again();
    expect([at(), c.moved, c.gliding]).toEqual([theirs, true, false]);
    frames.splice(0).forEach((f) => f(1000));
    expect(at()).toBe(theirs);
  }
});

test('V2: the project port takes the answers to a request, and nothing else in their shape', () => {
  for (const what of ['seen', 'back'] as const) {
    expect(stageCommand({ what, id: 7 })).toEqual({ what, id: 7 });
    expect(stageArgv('/f', 'wing', { what, id: 7 })).toEqual(['window-answer', '/f', '7', `--${what}`]);
    for (const bad of [{ what }, { what, id: '7' }, { what, id: -1 }, { what, id: 1.5 }, { what, id: 7, control: 'clock' }]) expect(stageCommand(bad)).toBeNull();
  }
});

/** The corners of each cell of a Gmsh 2.2 file, by the name of its zone. */
function cells(text: string): ReadonlyMap<string, readonly Vec3[][]> {
  const lines = text.split('\n');
  const part = (name: string) => {
    const at = lines.indexOf(`$${name}`);
    return lines.slice(at + 2, at + 2 + Number(lines[at + 1]));
  };
  const names = new Map(part('PhysicalNames').map((l) => [l.split(' ')[1]!, l.split('"')[1]!]));
  const nodes = new Map(part('Nodes').map((l) => l.split(' ').map(Number)).map(([n, x, y, z]) => [n!, [x!, y!, z!] as Vec3]));
  const zones = new Map<string, Vec3[][]>();
  for (const l of part('Elements')) {
    const v = l.split(' ');
    if (v[1] !== '5') continue;
    const zone = names.get(v[3]!)!;
    if (!zones.has(zone)) zones.set(zone, []);
    zones.get(zone)!.push(v.slice(5).map((n) => nodes.get(Number(n))!));
  }
  return zones;
}

test('V3 (T3): the wing of the flow and of the stress run are one body, of cells with a volume', () => {
  const [air, body] = [cells(airMesh()), cells(wingMesh())];
  expect([...air.keys()].sort()).toEqual(['air', 'wing']);
  expect([...body.keys()]).toEqual(['wing']);
  expect(body.get('wing')).toEqual(air.get('wing'));
  let least = Infinity;
  for (const zone of air.values())
    for (const c of zone)
      // at each corner of the bottom and the top the three edges make a right-handed box
      for (const [o, a, b] of [[0, 1, 3], [1, 2, 0], [2, 3, 1], [3, 0, 2]] as const)
        for (const k of [0, 4]) least = Math.min(least, dot(cross(sub(c[a + k]!, c[o + k]!), sub(c[b + k]!, c[o + k]!)), sub(c[o + 4]!, c[o]!)));
  expect(least).toBeGreaterThan(0);
});

test('V4 (T9): every request that gave a control back is listed once, with whether it was taken back', () => {
  const dir = test.info().outputPath('project');
  mkdirSync(path.join(dir, '.rcfd'), { recursive: true });
  expect(requests(dir)).toEqual([]);
  const lines = [
    { t: 'a', kind: 'window_clock', request: 'nothing was held' },
    { t: 'b', kind: 'window_clock', request: 'play', gave_back: ['clock'], says: 'one' },
    { t: 'c', kind: 'window_control', request: 'the flow', gave_back: ['camera'], says: 'two' },
    { t: 'd', kind: 'window_control', request: 'the flow', taken_back: true },
    { t: 'e', kind: 'window_control', request: 'play', seen: true },
  ];
  writeFileSync(path.join(dir, '.rcfd', 'edits.jsonl'), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n{"torn`);
  expect(requests(dir)).toEqual([
    { t: 'b', says: 'one', request: 'play', back: false },
    { t: 'c', says: 'two', request: 'the flow', back: true },
  ]);
});
