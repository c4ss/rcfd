// F-1421 (ADR 1533 D6, D8): the native windows of the project's named windows. The engine says which are open and where
// (`list_windows`, in the project state); this makes, moves and closes the native windows to match, never the other way
// round. Only a close by the person goes back, by the engine's commands. A close of the main window or a change of
// project closes them here without a word to the engine, so they are there again when the project is opened.
//
// No Electron import: the native window is passed in, so the unit tests drive this with fakes.
import type { ProjectView } from '../shared/project.js';
import type { WindowOutcome } from '../shared/windows.js';

export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

/** What is asked of one native window. */
export interface SceneNative {
  move(place: string): void;
  /** To the front, without the focus. */
  raise(): void;
  /** Closes it; `closed` below is not called for it. */
  end(): void;
}

export interface SceneWindowsDeps {
  /** Makes the native window without taking the focus; `closed` is called when the person has closed it. */
  make(name: string, place: string, closed: () => void): SceneNative;
  /** Tells the engine that the person closed it. */
  close(name: string): Promise<WindowOutcome>;
  /** Whether Claude leads its frame, asked with every state; while the person does it is not moved, and its new place waits (F-1423, ADR 1566). */
  follows?(name: string): boolean;
}

/** How far one step moves a window, so that the one below can be seen and taken hold of. */
export const STEP_PX = 32;

/**
 * The rectangle of a place in the work area (ADR 1533 D6): half its width, and never higher than wide. `step`: that many
 * steps to the inside, off the windows of the other Studios there (F-1595, ADR 1680 A3).
 */
export function placeRect(place: string, area: Rect, step = 0): Rect {
  const width = Math.floor(area.width / 2);
  const full = place === 'left' || place === 'right';
  const height = Math.min(width, full ? area.height : Math.floor(area.height / 2));
  const [right, down] = [Math.min(step * STEP_PX, area.width - width), Math.min(step * STEP_PX, area.height - height)];
  return {
    x: place === 'left' || place.endsWith('-left') ? area.x + right : area.x + area.width - width - right,
    y: place.startsWith('bottom') ? area.y + area.height - height - down : area.y + down,
    width,
    height,
  };
}

export class SceneWindowSet {
  private readonly shown = new Map<string, { native: SceneNative; place: string }>();
  /** Closed by the person; the engine has not been read since. */
  private readonly closing = new Set<string>();
  private folder: string | null = null;
  private raised = 0;
  private ended = false;
  private last: ProjectView | null = null;

  constructor(private readonly deps: SceneWindowsDeps) {}

  /** The project state changed: the native windows follow it. */
  update(project: ProjectView | null): void {
    if (this.ended) return;
    this.last = project;
    const scenes = project?.sceneWindows ?? null;
    if ((project?.folder ?? null) !== this.folder) {
      this.closeAll();
      this.closing.clear();
      this.folder = project?.folder ?? null;
      this.raised = scenes?.raised?.n ?? 0;
    }
    // a failed read says nothing about which are open
    if (scenes?.error) return;
    const open = new Map((scenes?.windows ?? []).filter((w) => w.open && !w.error).map((w) => [w.name, w.place ?? 'top-right']));
    for (const [name, s] of this.shown) {
      if (open.has(name)) continue;
      this.shown.delete(name);
      s.native.end();
    }
    for (const [name, place] of open) {
      if (this.closing.has(name)) continue;
      const s = this.shown.get(name);
      const follows = !s || (this.deps.follows?.(name) ?? true);
      if (!s) this.shown.set(name, { native: this.deps.make(name, place, () => void this.byHand(name)), place });
      else if (follows && s.place !== place) {
        s.place = place;
        s.native.move(place);
      }
    }
    const r = scenes?.raised;
    if (r && r.n !== this.raised) {
      this.raised = r.n;
      this.shown.get(r.name)?.native.raise();
    }
  }

  private async byHand(name: string): Promise<void> {
    if (this.ended || !this.shown.delete(name)) return;
    this.closing.add(name);
    // the answer comes after the engine's windows were read again: a refused close shows the window again
    await this.deps.close(name).catch(() => undefined);
    this.closing.delete(name);
    this.update(this.last);
  }

  private closeAll(): void {
    const all = [...this.shown.values()];
    this.shown.clear();
    for (const s of all) s.native.end();
  }

  /** The main window is gone: the others go with it, and none is made again. */
  end(): void {
    this.ended = true;
    this.closeAll();
  }
}
