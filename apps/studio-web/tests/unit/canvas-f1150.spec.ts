// F-1150 (ADR 1052), U1: the camera shared by the two field views of a following panel (src/renderer/field/sharedCamera.ts)
// as pure maths, without a window. Two controllers of ./camera.ts on the same domain with different aspects, the second
// following the first as FieldCanvas.tsx makes it follow (adopt the shared pose, or reset when there is none):
//
// - 3D: after an orbit, a pan and a wheel of the first, published, the second has the same eye, orientation and pivot
//   (exactly) and the same camera attributes as the canvas writes them, its own aspect kept; a reset published resets
//   the second to its own framed start;
// - 2D (orthographic): after a pan and a zoom, the same eye, pivot and height;
// - a view whose surface is set later (setDomain, then adopt) takes the pose; with no pose it is framed as before;
// - a follower no longer following is not told.
import { expect, test } from '@playwright/test';
import { ViewCamera, cameraAttributes } from '../../src/renderer/field/camera.js';
import type { Axis } from '../../src/shared/data.js';
import { SharedCamera } from '../../src/renderer/field/sharedCamera.js';

/** The box of tests/unit/field-camera.spec.ts, and its 2D case (one cell, 0.01, thick in z). */
const BOX = { min: [0, 0, 0], max: [6, 5, 4] };
const FLAT = { min: [0, 0, 0], max: [1, 1, 0.01] };

function cam(box: typeof BOX, thin: Axis | null, aspect: number): ViewCamera {
  const c = new ViewCamera(30);
  c.aspect = aspect;
  c.setDomain(box, thin);
  return c;
}

/** `view` follows `shared` as FieldCanvas.tsx's follower does: the shared pose adopted, else reset. */
function follow(shared: SharedCamera, view: ViewCamera): { told: number; stop: () => void } {
  const s = { told: 0, stop: () => {} };
  s.stop = shared.follow((from) => {
    if (from === view) return;
    s.told++;
    if (!shared.adopt(view)) view.reset();
  });
  return s;
}

const state = (c: ViewCamera) => ({ eye: c.eye, rot: c.rot, pivot: c.pivot, height: c.height });

test('U1: 3D, an orbit, a pan and a wheel of one view are the other view\'s pose, its aspect kept; a reset resets both', () => {
  const shared = new SharedCamera();
  const a = cam(BOX, null, 1.6);
  const b = cam(BOX, null, 1.0);
  const fresh = cam(BOX, null, 1.0);
  const f = follow(shared, b);
  follow(shared, a);
  a.orbit(120, -40);
  a.pan(30, 20, 600);
  a.wheel(-300, 0.1, -0.2, null);
  shared.publish(a, true);
  expect(f.told).toBe(1);
  expect(shared.pose).not.toBeNull();
  expect(state(b)).toEqual(state(a));
  expect(b.aspect).toBe(1.0);
  expect(cameraAttributes(b, true)).toEqual(cameraAttributes(a, true));
  // and the view moved: not its framed start
  expect(state(b)).not.toEqual(state(fresh));
  shared.publish(a, false);
  expect(f.told).toBe(2);
  expect(shared.pose).toBeNull();
  expect(state(b)).toEqual(state(fresh));
});

test('U1: 2D (orthographic), a pan and a zoom of one view are the other view\'s eye, pivot and height', () => {
  const shared = new SharedCamera();
  const a = cam(FLAT, 2, 1.4);
  const b = cam(FLAT, 2, 0.9);
  follow(shared, b);
  a.pan(40, -20, 500);
  a.zoom(1 / 1.1);
  a.wheel(-240, 0.2, 0.3, null);
  shared.publish(a, true);
  expect(state(b)).toEqual(state(a));
  expect(cameraAttributes(b, true)).toEqual(cameraAttributes(a, true));
  expect(b.aspect).toBe(0.9);
});

test('U1: a view whose domain is set later takes the shared pose; with none it is framed; an ended follower is not told', () => {
  const shared = new SharedCamera();
  const a = cam(BOX, null, 1.6);
  const late = new ViewCamera(30);
  late.aspect = 1.2;
  late.setDomain(BOX, null);
  const framed = state(late);
  expect(shared.adopt(late)).toBe(false);
  expect(state(late)).toEqual(framed);
  a.orbit(-60, 25);
  shared.publish(a, true);
  expect(shared.adopt(late)).toBe(true);
  expect(state(late)).toEqual(state(a));
  const b = cam(BOX, null, 1.0);
  const f = follow(shared, b);
  f.stop();
  const before = state(b);
  a.pan(10, 10, 400);
  shared.publish(a, true);
  expect(f.told).toBe(0);
  expect(state(b)).toEqual(before);
});
