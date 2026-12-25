// F-1421 (ADR 1533 D9): the camera of the window of a scene: the field view's ViewCamera, so the person's controls are the
// field view's. It takes the engine's camera when that has changed and only then: any other change of the scene leaves the
// present camera, moved by hand or not. Pure: tests/unit/windows-f1421.spec.ts drives it without a window.
import type { DrawnObject, SceneView } from '../../shared/windows.js';
import { ORBIT_KEY_RAD, ViewCamera, ZOOM_KEY, lookRotation, sub } from '../field/camera.js';

export class SceneCamera {
  readonly camera = new ViewCamera(30);
  /** The person has moved the camera since the engine's was taken. */
  moved = false;
  /** Called after every change of what is seen. */
  onChange: () => void = () => undefined;
  private engine: SceneView | null = null;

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

  /** Back to the engine's camera. */
  reset(): void {
    const v = this.engine;
    if (!v) return;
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
    this.moved = true;
    this.onChange();
  }
}
