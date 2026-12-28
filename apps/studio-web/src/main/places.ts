// F-1595 (ADR 1680 D7, A3): the windows of two projects on one screen. Each project has a Studio of its own, and without a
// word between them both would put a window exactly over the other's. So a Studio takes a step at a place, the lowest that
// no other running Studio has, and keeps it as long as it has a window there. A step is a file `<place>.<n>` in a folder
// that the Studios of one user share. Studios only add lines to it: the process id when one asks for the step, the same with
// a minus when it gives it back. The first running program that has asked and not given back has the step, so of two that ask
// at once both see the same one, and no file has to be removed. The place `studio` stands for the program itself: with
// another one open, a window's title names its project.
//
// No Electron import: the unit tests drive it with process ids of their own. A folder that cannot be written costs the
// steps, never a window.
import { appendFileSync, mkdirSync, readdirSync, readFileSync, statSync, watch, writeFileSync, type FSWatcher } from 'node:fs';
import path from 'node:path';

/** The most steps at one place; a Studio beyond them stands at step 0. */
export const MAX_STEPS = 16;
/** A file of a step that nobody has begins anew above this size, bytes. */
export const MAX_BYTES = 65_536;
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
      this.giveBack(h.file);
    }
  }

  /** Whether another Studio of this user is open. */
  others(): boolean {
    try {
      return readdirSync(this.dir).some((f) => f.startsWith(`${PROGRAM}.`) && NAME.test(f) && this.byAnother(path.join(this.dir, f)));
    } catch {
      return false;
    }
  }

  /** The program ends. */
  end(): void {
    this.watcher?.close();
    for (const h of this.held.values()) this.giveBack(h.file);
    this.held.clear();
  }

  private claim(place: string): { step: number; file: string | null } {
    try {
      mkdirSync(this.dir, { recursive: true });
      for (let step = 0; step < MAX_STEPS; step++) {
        const file = path.join(this.dir, `${place}.${step}`);
        const now = this.holder(file);
        if (now !== null && now !== this.pid) continue;
        // two that begin a file anew at once may both get the step: their windows lie over each other, no more
        const anew = now === null && (statSync(file, { throwIfNoEntry: false })?.size ?? 0) > MAX_BYTES;
        (anew ? writeFileSync : appendFileSync)(file, `${this.pid}\n`);
        if (this.holder(file) === this.pid) return { step, file };
        // another one was faster
        this.giveBack(file);
      }
    } catch {
      // no folder to write in
    }
    return { step: 0, file: null };
  }

  private giveBack(file: string | null): void {
    try {
      if (file) appendFileSync(file, `-${this.pid}\n`);
    } catch {
      // the next Studio sees when this one no longer runs
    }
  }

  private byAnother(file: string): boolean {
    const pid = this.holder(file);
    return pid !== null && pid !== this.pid;
  }

  /** The running program that has the step of `file`, this one too; null when it is free, -1 when that cannot be read. */
  private holder(file: string): number | null {
    let text: string;
    try {
      text = readFileSync(file, 'utf8');
    } catch (e) {
      return (e as NodeJS.ErrnoException).code === 'ENOENT' ? null : -1;
    }
    let asked: number[] = [];
    for (const line of text.split('\n')) {
      const n = Number(line);
      if (!Number.isInteger(n) || n === 0) continue;
      if (n > 0) asked.push(n);
      else asked = asked.filter((pid) => pid !== -n);
    }
    return asked.find((pid) => pid === this.pid || this.alive(pid)) ?? null;
  }
}

/** The title of a window: its name, and its project as soon as another Studio is open (ADR 1680 D7). */
export const windowTitle = (name: string, project: string | null, others: boolean): string => (others && project ? `${name} · ${project}` : name);
