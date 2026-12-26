// F-1421 (ADR 1533 D9): the camera of the window of a scene: the field view's ViewCamera, so the person's controls are the
// field view's. It takes the engine's camera when that has changed and only then: any other change of the scene leaves the
// present camera, moved by hand or not. Pure: tests/unit/windows-f1421.spec.ts drives it without a window.
import type { DrawnObject, SceneView } from '../../shared/windows.js';
import { ORBIT_KEY_RAD, ViewCamera, ZOOM_KEY, lookRotation, rotate, sub, type Quat, type Vec3 } from '../field/camera.js';

/** F-1423 (ADR 1552 D9): the way to a new camera of the engine, ms. */
export const GLIDE_MS = 400;

const between = (a: Vec3, b: Vec3, s: number): Vec3 => [a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s, a[2] + (b[2] - a[2]) * s];
/** What is looked at, seen from the eye: in the camera's own axes. */
const ahead = (eye: Vec3, pivot: Vec3, [x, y, z, w]: Quat): Vec3 => rotate([-x, -y, -z, w], sub(pivot, eye));
/** Between two orientations, by the shorter way. */
function turned(a: Quat, b: Quat, s: number): Quat {
  const sign = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0 ? -1 : 1;
  const q = a.map((x, i) => x * (1 - s) + sign * b[i]! * s);
  const l = Math.hypot(...q) || 1;
  return [q[0]! / l, q[1]! / l, q[2]! / l, q[3]! / l];
}

export class SceneCamera {
  readonly camera = new ViewCamera(30);
  /** The person has moved the camera since the engine's was taken. */
  moved = false;
  /** Called after every change of what is seen. */
  onChange: () => void = () => undefined;
  private engine: SceneView | null = null;
  /** Where the person last had it, for the way back (ADR 1556 D5). */
  private own: Pick<ViewCamera, 'eye' | 'pivot' | 'rot' | 'fov'> | null = null;
  /** It has taken a camera of the engine once. */
  get placed(): boolean {
    return this.engine !== null;
  }
  /** It is on its way to the engine's camera. */
  gliding = false;
  private glide = 0;

  /** The box of the objects, for the clip planes and the speed of the controls; the camera stays where it is. */
  domain(objects: readonly DrawnObject[]): void {
    if (objects.length === 0) return;
    const over = (pick: (...v: number[]) => number, of: 'min' | 'max') => [0, 1, 2].map((k) => pick(...objects.map((o) => o.box[of][k]!)));
    const c = this.camera;
    const { eye, rot, pivot } = c;
    c.setDomain({ min: over(Math.min, 'min'), max: over(Math.max, 'max') }, null);
    Object.assign(c, { eye, rot, pivot });
    this.onChange();
  }

  /** The engine's camera, taken when it is another than the one taken last; whether it was. */
  follow(view: SceneView): boolean {
    if (this.engine && JSON.stringify(this.engine) === JSON.stringify(view)) return false;
    this.engine = view;
    this.reset();
    return true;
  }

  /**
   * F-1423 (ADR 1552 D9): the engine's camera when that is another or the person has moved the present one, reached in `ms`;
   * the first one, and with 0, at once. A hand on the camera ends the way where it is.
   */
  go(view: SceneView, ms: number, frame: (step: (t: number) => void) => unknown = requestAnimationFrame): void {
    this.keep();
    if (!this.engine || ms <= 0) {
      if (!this.follow(view) && this.moved) this.reset();
      return;
    }
    if (!this.moved && JSON.stringify(this.engine) === JSON.stringify(view)) return;
    this.halt();
    this.engine = view;
    this.moved = false;
    this.gliding = true;
    const c = this.camera;
    const from = { eye: c.eye, pivot: c.pivot, rot: c.rot, fov: c.fov };
    const rot = lookRotation(sub(view.target, view.eye), view.up);
    const near = ahead(from.eye, from.pivot, from.rot);
    const far = ahead(view.eye, view.target, rot);
    const way = this.glide;
    let began: number | null = null;
    const step = (t: number) => {
      if (way !== this.glide) return;
      began ??= t;
      const x = (t - began) / ms;
      if (x >= 1) return this.reset();
      const s = x * x * (3 - 2 * x);
      // the eye goes round what is looked at, which so stays in view on the way
      c.pivot = between(from.pivot, view.target, s);
      c.rot = turned(from.rot, rot, s);
      c.eye = sub(c.pivot, rotate(c.rot, between(near, far, s)));
      c.fov = from.fov + (view.fov - from.fov) * s;
      this.onChange();
      frame(step);
    };
    frame(step);
  }

  private keep(): void {
    const { eye, pivot, rot, fov } = this.camera;
    if (this.moved) this.own = { eye, pivot, rot, fov };
  }

  /** As the person last had it; it stays where it is when they never had it. */
  again(): void {
    if (this.moved || !this.own) return;
    Object.assign(this.camera, this.own);
    this.byHand();
  }

  private halt(): void {
    this.glide++;
    this.gliding = false;
  }

  /** Back to the engine's camera. */
  reset(): void {
    const v = this.engine;
    if (!v) return;
    this.halt();
    const c = this.camera;
    c.eye = v.eye;
    c.pivot = v.target;
    c.rot = lookRotation(sub(v.target, v.eye), v.up);
    c.fov = v.fov;
    this.moved = false;
    this.onChange();
  }

  /** The person's keys, as in the field view; true when the key was used. */
  key(key: string): boolean {
    const c = this.camera;
    const turn = (dx: number, dy: number) => c.orbit(dx, dy, ORBIT_KEY_RAD);
    switch (key.length === 1 ? key.toUpperCase() : key) {
      case 'ArrowLeft':
        turn(-1, 0);
        break;
      case 'ArrowRight':
        turn(1, 0);
        break;
      case 'ArrowUp':
        turn(0, 1);
        break;
      case 'ArrowDown':
        turn(0, -1);
        break;
      case '+':
      case '=':
        c.zoom(1 / ZOOM_KEY);
        break;
      case '-':
        c.zoom(ZOOM_KEY);
        break;
      case 'F':
        c.frame();
        break;
      case 'O':
        c.faceOn();
        break;
      case 'Home':
      case '0':
        this.reset();
        return true;
      default:
        return false;
    }
    this.byHand();
    return true;
  }

  byHand(): void {
    this.halt();
    this.moved = true;
    this.onChange();
  }
}
