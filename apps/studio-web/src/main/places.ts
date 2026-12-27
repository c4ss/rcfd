// F-1595 (ADR 1680 D7, A3): the windows of two projects on one screen. Each project has a Studio of its own, and without a
// word between them both would put a window exactly over the other's. So a Studio takes a step at a place, the lowest that
// no other running Studio has, and keeps it as long as it has a window there. A step is a file `<place>.<n>` with the
// process id in it, made only if it is not there, in a folder that the Studios of one user share. The place `studio` stands
// for the program itself: with another one open, a window's title names its project.
//
// No Electron import: the unit tests drive it with process ids of their own. A folder that cannot be written costs the
// steps, never a window.
import { mkdirSync, readdirSync, readFileSync, rmSync, watch, writeFileSync, type FSWatcher } from 'node:fs';
import path from 'node:path';

/** The most steps at one place; a Studio beyond them stands at step 0. */
export const MAX_STEPS = 16;
const PROGRAM = 'studio';
const NAME = /^[a-z-]+\.\d+$/;

/** Whether a process runs; one that may not be asked does. */
export function running(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return (e as NodeJS.ErrnoException).code === 'EPERM';
  }
}

export class WindowPlaces {
  /** The step held at each place, and the windows there. */
  private readonly held = new Map<string, { step: number; file: string | null; names: Set<string> }>();
  private watcher: FSWatcher | null = null;

  constructor(
    private readonly dir: string,
    private readonly pid: number = process.pid,
    private readonly alive: (pid: number) => boolean = running,
  ) {}

  /** This Studio is open; `changed` is called when another one may have come or gone. */
  begin(changed: () => void): void {
    this.take(PROGRAM, PROGRAM);
    try {
      this.watcher = watch(this.dir, { persistent: false }, (_e, name) => {
        if (name === null || String(name).startsWith(`${PROGRAM}.`)) changed();
      });
      this.watcher.on('error', () => undefined);
    } catch {
      // not told: the titles follow with the next window
    }
  }

  /** The step for the window `name` at `place`; the one it had elsewhere is given back. */
  take(place: string, name: string): number {
    this.leave(name, place);
    const mine = this.held.get(place);
    if (mine) {
      mine.names.add(name);
      return mine.step;
    }
    const got = this.claim(place);
    this.held.set(place, { ...got, names: new Set([name]) });
    return got.step;
  }

  /** The window `name` is gone, or stands at `but` now. */
  leave(name: string, but: string | null = null): void {
    for (const [place, h] of this.held) {
      // the program is no window, though a window may have its name
      if (place === but || place === PROGRAM || !h.names.delete(name) || h.names.size > 0) continue;
      this.held.delete(place);
      if (h.file) rmSync(h.file, { force: true });
    }
  }

  /** Whether another Studio of this user is open. */
  others(): boolean {
    try {
      return readdirSync(this.dir).some((f) => f.startsWith(`${PROGRAM}.`) && NAME.test(f) && this.owner(path.join(this.dir, f)) !== null);
    } catch {
      return false;
    }
  }

  /** The program ends. */
  end(): void {
    this.watcher?.close();
    for (const h of this.held.values()) {
      try {
        if (h.file) rmSync(h.file, { force: true });
      } catch {
        // the next Studio sees that this one no longer runs
      }
    }
    this.held.clear();
  }

  private claim(place: string): { step: number; file: string | null } {
    try {
      mkdirSync(this.dir, { recursive: true });
      for (let step = 0; step < MAX_STEPS; step++) {
        const file = path.join(this.dir, `${place}.${step}`);
        if (this.owner(file) !== null) continue;
        // left by a program that has ended
        rmSync(file, { force: true });
        try {
          writeFileSync(file, String(this.pid), { flag: 'wx' });
          return { step, file };
        } catch (e) {
          if ((e as NodeJS.ErrnoException).code !== 'EEXIST') throw e;
          // another one was faster
        }
      }
    } catch {
      // no folder to write in
    }
    return { step: 0, file: null };
  }

  /** The other running program that has `file`; null when it is free. */
  private owner(file: string): number | null {
    let text: string;
    try {
      text = readFileSync(file, 'utf8');
    } catch (e) {
      // there, but it cannot be read now: someone has it
      return (e as NodeJS.ErrnoException).code === 'ENOENT' ? null : -1;
    }
    // made this moment and not yet written: someone has it
    if (text === '') return -1;
    const pid = Number(text);
    return Number.isInteger(pid) && pid > 0 && pid !== this.pid && this.alive(pid) ? pid : null;
  }
}

/** The title of a window: its name, and its project as soon as another Studio is open (ADR 1680 D7). */
export const windowTitle = (name: string, project: string | null, others: boolean): string => (others && project ? `${name} · ${project}` : name);
