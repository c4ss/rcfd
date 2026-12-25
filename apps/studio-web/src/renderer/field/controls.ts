// The person's controls of a 3D picture: the pointer, the wheel and the fly keys, turned into calls of ./camera.ts.
// Moved here from FieldCanvas.tsx unchanged (F-1421, ADR 1533 D9), so that the window of a scene has the field view's own.
// ADR 0801 Addendum 22: the pointer and the fly keys (Unity's scene view). Hold the right button: look, and W A S D, Q and E fly
// (Shift faster); the middle button pans; Alt and the left button orbit about the point under the cursor (else the
// pivot); the wheel dollies toward the point under the cursor; a double-click puts the pivot there. A 2D case pans with
// the middle or right button and zooms with the wheel. The plain left button is the readout's (FieldViewport).
import { FLY_KEYS, flyMove, type Vec3, type ViewCamera } from './camera.js';

export interface ControlsHost {
  /** The point of the drawn picture under a point of the view (normalised device coordinates), or null off it. */
  hit(x: number, y: number): Vec3 | null;
  /** The person has moved the view. */
  changed(): void;
  /** The pivot was put elsewhere; the view did not move. */
  pivoted(): void;
  /** No input meanwhile. */
  busy(): boolean;
}

/** Follows the person's input on `el`; returns the function that stops it. */
export function attachControls(el: HTMLElement, view: ViewCamera, at: ControlsHost): () => void {
  let drag: { mode: 'look' | 'pan' | 'orbit'; id: number; x: number; y: number } | null = null;
  const held = new Set<string>();
  let fast = false;
  let raf = 0;
  let last = 0;
  const ndc = (e: { clientX: number; clientY: number }): [number, number] => {
    const r = el.getBoundingClientRect();
    return [((e.clientX - r.left) / Math.max(1, r.width)) * 2 - 1, -(((e.clientY - r.top) / Math.max(1, r.height)) * 2 - 1)];
  };
  const loop = (t: number) => {
    raf = 0;
    if (!drag || drag.mode !== 'look' || held.size === 0) return;
    const dt = Math.min(0.1, Math.max(0, (t - last) / 1000));
    last = t;
    if (view.fly(flyMove(held), dt, fast)) at.changed();
    raf = requestAnimationFrame(loop);
  };
  const onKeyDown = (e: KeyboardEvent) => {
    fast = e.shiftKey;
    if (!FLY_KEYS.has(e.code)) return;
    e.preventDefault();
    e.stopPropagation();
    if (!held.has(e.code)) {
      held.add(e.code);
      if (!raf) {
        last = performance.now();
        raf = requestAnimationFrame(loop);
      }
    }
  };
  const onKeyUp = (e: KeyboardEvent) => {
    fast = e.shiftKey;
    if (!FLY_KEYS.has(e.code)) return;
    e.preventDefault();
    e.stopPropagation();
    held.delete(e.code);
  };
  // Q-A22-2 (the maintainer, 2026-11-17): Alt used for an orbit drag does not also move the focus to the window's menu
  // bar when it is let go. Electron toggles the menu bar on an Alt key-up the page did not handle, so the page handles
  // (prevents) that one key-up; a plain Alt press and release still reaches the menu.
  let altDragged = false;
  const onAlt = (e: KeyboardEvent) => {
    if (e.key !== 'Alt') return;
    if (e.type === 'keydown') {
      if (!e.repeat) altDragged = false;
    } else if (altDragged) {
      altDragged = false;
      e.preventDefault();
      el.dataset['cameraAltSwallowed'] = String(Number(el.dataset['cameraAltSwallowed'] ?? '0') + 1);
    }
  };
  const endFly = () => {
    held.clear();
    cancelAnimationFrame(raf);
    raf = 0;
    window.removeEventListener('keydown', onKeyDown, true);
    window.removeEventListener('keyup', onKeyUp, true);
  };
  const onDown = (e: PointerEvent) => {
    if (at.busy() || drag) return;
    let mode: 'look' | 'pan' | 'orbit' | null = null;
    if (view.ortho) mode = e.button === 1 || e.button === 2 ? 'pan' : null;
    else if (e.button === 2) mode = 'look';
    else if (e.button === 1) mode = 'pan';
    else if (e.button === 0 && e.altKey) mode = 'orbit';
    if (!mode) return;
    e.preventDefault();
    if (mode === 'orbit') {
      altDragged = true;
      const p = at.hit(...ndc(e));
      if (p) view.setPivot(p);
    }
    drag = { mode, id: e.pointerId, x: e.clientX, y: e.clientY };
    el.setPointerCapture(e.pointerId);
    el.dataset['cameraDrag'] = mode;
    if (mode === 'look') {
      window.addEventListener('keydown', onKeyDown, true);
      window.addEventListener('keyup', onKeyUp, true);
    }
  };
  const onMove = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.id) return;
    const dx = e.clientX - drag.x;
    const dy = e.clientY - drag.y;
    drag.x = e.clientX;
    drag.y = e.clientY;
    if (dx === 0 && dy === 0) return;
    if (drag.mode === 'look') view.look(dx, dy);
    else if (drag.mode === 'orbit') view.orbit(dx, dy);
    else view.pan(dx, dy, el.clientHeight);
    at.changed();
  };
  const onUp = (e: PointerEvent) => {
    if (!drag || e.pointerId !== drag.id) return;
    if (el.hasPointerCapture(e.pointerId)) el.releasePointerCapture(e.pointerId);
    if (drag.mode === 'look') endFly();
    drag = null;
    delete el.dataset['cameraDrag'];
  };
  const onWheel = (e: WheelEvent) => {
    if (at.busy()) return;
    e.preventDefault();
    const px = e.deltaY * (e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 100 : 1);
    const [x, y] = ndc(e);
    view.wheel(px, x, y, at.hit(x, y));
    at.changed();
  };
  const onDouble = (e: MouseEvent) => {
    if (at.busy() || e.button !== 0) return;
    const p = at.hit(...ndc(e));
    if (!p) return;
    view.setPivot(p);
    at.pivoted();
  };
  const noMenu = (e: Event) => e.preventDefault();
  // the middle button's autoscroll is the browser's default of its mousedown
  const noAutoscroll = (e: MouseEvent) => {
    if (e.button === 1) e.preventDefault();
  };
  el.addEventListener('pointerdown', onDown);
  el.addEventListener('pointermove', onMove);
  el.addEventListener('pointerup', onUp);
  el.addEventListener('pointercancel', onUp);
  el.addEventListener('wheel', onWheel, { passive: false });
  el.addEventListener('dblclick', onDouble);
  el.addEventListener('contextmenu', noMenu);
  el.addEventListener('mousedown', noAutoscroll);
  window.addEventListener('keydown', onAlt, true);
  window.addEventListener('keyup', onAlt, true);
  return () => {
    endFly();
    window.removeEventListener('keydown', onAlt, true);
    window.removeEventListener('keyup', onAlt, true);
    el.removeEventListener('pointerdown', onDown);
    el.removeEventListener('pointermove', onMove);
    el.removeEventListener('pointerup', onUp);
    el.removeEventListener('pointercancel', onUp);
    el.removeEventListener('wheel', onWheel);
    el.removeEventListener('dblclick', onDouble);
    el.removeEventListener('contextmenu', noMenu);
    el.removeEventListener('mousedown', noAutoscroll);
  };
}
