// F-1521 (ADR 1625): the Studio as screens only, `rcfd-studio <PROJECT_DIR>` (or with --screens, as a tool starts it): no
// main window, only the windows of the project that Claude has opened. This is the rule of its end (D3): with no open screen for GRACE_MS it leaves, so
// no process stays behind that nobody can see. Runs go on without it (G7), and the next open_window starts it again.
//
// Before it ends it closes the project, so that it no longer counts as an open Studio, and only then asks once more for
// open windows: a tool that wrote one at the last moment had counted on this Studio.
//
// A person who starts it with nothing open sees a small window that says how Claude opens one (F-1546, addendum 3, G2).
//
// No Electron import: the unit tests drive it with fakes.
import type { ProjectState } from '../shared/project.js';

/** How long it stays without a screen. */
export const GRACE_MS = 10_000;
/** The project server is started again at most once in this time. */
export const RETRY_MS = 10_000;
/** How long the engine may read the project before a small window says so (F-1689, ADR 1773 D6). */
export const READING_MS = 5_000;

const SWITCH = '--screens';

/** Whether the command line asks for screens only. The folder is projectArgument's (src/main/project/argv.ts). */
export const screensOnly = (argv: readonly string[]): boolean => argv.includes(SWITCH);

const PAGES = '--pages';

/**
 * Whether this start shows the windows of the project and nothing else (ADR 1625, addendum 2, E1): always with the
 * switch, and for a project folder unless the pages are asked for. Without a folder there is no project to show.
 */
export const showsScreens = (argv: readonly string[], folder: string | null): boolean => screensOnly(argv) || (folder !== null && !argv.includes(PAGES));

/** Whether this start shows the small window alone (addendum 3, G1): nothing is asked for. */
export const showsSmall = (argv: readonly string[], folder: string | null): boolean => folder === null && !screensOnly(argv) && !argv.includes(PAGES);

/** What rcfd-mcp says when another Studio shows the windows of the project (crates/rcfd-workspace/src/view.rs). */
const SHOWN_ALREADY = /shows the windows of this project already/;

/** What `rcfd project window-list` says of the project. */
export interface Listed {
  readonly open: number;
  readonly studios: number;
}

export interface ScreensDeps {
  open(): Promise<void>;
  /** Closes the project: from then on this Studio counts as none. */
  close(): Promise<void>;
  /** Starts the project server again. */
  reconnect(): Promise<void>;
  /** null: not known. */
  list(): Promise<Listed | null>;
  /** The small window, for a start by a person. */
  readonly small?: { show(): void; hide(): void };
  /** The small window that says that the project is being read. */
  readonly reading?: { show(): void; hide(): void };
  /** Called once: the program ends, with why when it could not do its work. */
  end(failure: string | null): void;
  /** Milliseconds of a clock that only goes on. */
  now?(): number;
}

/** What comes after a failure that is final (F-1689, ADR 1773 D7). */
export interface FailedDeps {
  /** Closes the project: from then on this Studio counts as none. */
  close(): Promise<void>;
  /** Shows the reason; whether the person wants another try. */
  say(): Promise<boolean>;
  again(): void;
  end(): void;
}

/** The reason never stands on the screen of a Studio that still counts as one with the project open. */
export async function afterFailure(d: FailedDeps): Promise<void> {
  await d.close().catch(() => undefined);
  if (await d.say().catch(() => false)) d.again();
  else d.end();
}

export class ScreensLife {
  private timer: ReturnType<typeof setTimeout> | null = null;
  private retried = -Infinity;
  private retrying = false;
  /** It has closed the project, or is about to. */
  private leaving = false;
  /** The open windows, as last read. */
  private open = 0;
  private over = false;
  /** The small window: not asked for yet, the engine is asked whether a window is open, it stands, it is over. */
  private small: 'none' | 'asked' | 'up' | 'done' = 'none';
  private readTimer: ReturnType<typeof setTimeout> | null = null;
  private readingUp = false;

  constructor(
    private readonly deps: ScreensDeps,
    private readonly graceMs = GRACE_MS,
    private readonly readingMs = READING_MS,
  ) {}

  /** The project state changed. */
  update(s: ProjectState): void {
    if (this.over) return;
    if (s.failure) {
      const text = [s.failure.message, s.failure.detail].filter(Boolean).join('\n');
      // another Studio has them, or had them first when this one came back: nothing is missing
      return this.finish(SHOWN_ALREADY.test(text) ? null : text);
    }
    if (s.opening && !s.project) this.readTimer ??= setTimeout(() => this.stillReading(), this.readingMs);
    else this.readingOver();
    if (this.leaving || !s.project) return;
    const { liveness, sceneWindows } = s.project;
    if (!liveness.live && liveness.serverStopped) return void this.stopped();
    this.retrying = false;
    // a failed read says nothing about which are open
    if (!sceneWindows?.error) this.open = (sceneWindows?.windows ?? []).filter((w) => w.open && !w.error).length;
    if (this.open > 0) {
      this.stay();
      this.smallGone();
    } else if (this.deps.small && this.small === 'none') void this.nothingOpen();
    else if (this.small === 'none' || this.small === 'done') this.timer ??= setTimeout(() => void this.leave(), this.graceMs);
  }

  /** The person closed the small window: there is nothing left to see. */
  smallClosed(): void {
    if (this.over || this.small !== 'up') return;
    this.small = 'done';
    void this.leave();
  }

  /** The person closed the window that says that the project is being read. */
  readingClosed(): void {
    if (this.readingUp) this.finish(null);
  }

  private stillReading(): void {
    if (this.over || !this.deps.reading) return;
    this.readingUp = true;
    this.deps.reading.show();
  }

  private readingOver(): void {
    if (this.readTimer) clearTimeout(this.readTimer);
    this.readTimer = null;
    const up = this.readingUp;
    this.readingUp = false;
    if (up) this.deps.reading?.hide();
  }

  /** The view says nothing of the windows before its first reading, so the engine is asked. */
  private async nothingOpen(): Promise<void> {
    this.small = 'asked';
    const l = await this.deps.list();
    if (this.over || this.small !== 'asked') return;
    if (l && l.open > 0) {
      // the view will bring it; if it does not, the time of grace ends the program
      this.small = 'done';
      this.timer ??= setTimeout(() => void this.leave(), this.graceMs);
      return;
    }
    this.small = 'up';
    this.deps.small?.show();
  }

  private smallGone(): void {
    const up = this.small === 'up';
    this.small = 'done';
    if (up) this.deps.small?.hide();
  }

  private stay(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
  }

  private async stopped(): Promise<void> {
    if (this.retrying) return;
    const now = (this.deps.now ?? (() => performance.now()))();
    if (now - this.retried < RETRY_MS) return this.finish("The engine's project server stopped twice, so the windows of the project cannot be shown.");
    this.retried = now;
    this.retrying = true;
    await this.deps.reconnect();
  }

  private async leave(): Promise<void> {
    this.timer = null;
    this.leaving = true;
    await this.deps.close();
    const l = await this.deps.list();
    if (this.over) return;
    if (!l || l.open === 0 || l.studios > 0) return this.finish(null);
    this.leaving = false;
    await this.deps.open();
  }

  private finish(failure: string | null): void {
    if (this.over) return;
    this.over = true;
    this.stay();
    this.smallGone();
    this.readingOver();
    this.deps.end(failure);
  }
}
