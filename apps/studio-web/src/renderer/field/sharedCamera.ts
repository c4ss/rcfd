// F-1150 (ADR 1052): one camera shared by the field views of a following panel (Canvas.tsx's RunFieldPanel, whose two
// views of ADR 1049 take turns being shown). Pure, with no three.js, DOM or React, so tests/unit/canvas-f1150.spec.ts
// checks it without a window.
//
// The shared state is the pose of ./camera.ts's controller that the user's moves change: the eye, the orientation, the
// pivot and the orthographic height (a perspective view's zoom is its eye's distance to the pivot). Each view keeps its
// own aspect, so a view of another size frames the same pose with its own width. No pose (null) means that no view
// has been moved by the user since the last reset: each view then frames its domain itself, as a view without a
// shared camera does.
//
// A view publishes its pose after each move or reset the user makes in it; every other view of the same shared camera
// is told and adopts it (or resets, when the pose is null); a view whose surface is set adopts the pose there is.
import type { Quat, Vec3, ViewCamera } from './camera.js';

/** The part of a ViewCamera's state that the user's moves change. */
export interface Pose {
  readonly eye: Vec3;
  readonly rot: Quat;
  readonly pivot: Vec3;
  readonly height: number;
}

/** Told of a publication by another view: `from` is the controller that published. */
export type Follower = (from: ViewCamera) => void;

export class SharedCamera {
  private current: Pose | null = null;
  private readonly followers = new Set<Follower>();

  /** The pose the user left the views in; null when none was moved since the last reset. */
  get pose(): Pose | null {
    return this.current;
  }

  /** A view's camera after a move by the user (`moved`) or a reset (not `moved`); every follower is told. */
  publish(from: ViewCamera, moved: boolean): void {
    this.current = moved ? { eye: from.eye, rot: from.rot, pivot: from.pivot, height: from.height } : null;
    for (const f of [...this.followers]) f(from);
  }

  /** Puts the shared pose on `view`; false (and `view` untouched) when there is none. */
  adopt(view: ViewCamera): boolean {
    const p = this.current;
    if (!p) return false;
    view.eye = p.eye;
    view.rot = p.rot;
    view.pivot = p.pivot;
    view.height = p.height;
    return true;
  }

  /** `f` is told of every publication until the returned function is called. */
  follow(f: Follower): () => void {
    this.followers.add(f);
    return () => {
      this.followers.delete(f);
    };
  }
}
