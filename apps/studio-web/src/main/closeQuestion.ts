// F-1385 (ADR 1485): the close of a window whose page cannot ask about changes not saved.
//
// The page asks by its own panel (F-837, src/renderer/case/closeGuard.tsx). This is the main process's side of one such
// request: it waits for the page, and when the page says nothing, has crashed or cannot tell, it reads the changes from
// the engine itself and asks by the system's dialog. The changes are in the engine's session, not in the page; only a
// value typed and not yet entered is in the page alone. The window closes only when nothing is open, or by an answer.
//
// No Electron import: the unit tests drive it with parts of their own.

/** Why the main process asks: the page says nothing, has crashed, or is alive and cannot tell. */
export type Why = 'silent' | 'crashed' | 'unknown';

/** What the engine says of one open case; `error` when it could not be read. */
export type CaseChanges = { readonly path: string; readonly session: string } & ({ readonly count: number; readonly paths: readonly string[] } | { readonly error: string });

export type Choice = 'stay' | 'save' | 'lose';

export interface Question {
  readonly message: string;
  readonly detail: string;
  /** The first is the default and Escape's: it loses nothing. */
  readonly buttons: readonly { readonly choice: Choice; readonly label: string }[];
}

export interface CloseParts {
  /** The cases open in the editor. */
  cases(): readonly { readonly session: string; readonly path: string }[];
  /** The changes of one that a save would write. */
  changes(session: string): Promise<{ readonly count: number; readonly paths: readonly string[] }>;
  /** Saves one onto the file as it was opened; null, or why it was not saved. */
  save(session: string): Promise<string | null>;
  /** Shows the question; when `signal` aborts it goes away and counts as `stay`. */
  show(question: Question, signal: AbortSignal): Promise<Choice>;
  /** Resolves when the page answers a call. */
  ping(): Promise<unknown>;
  /** Loads a crashed page again. */
  reload(): void;
}

export interface CloseTimes {
  /** For the page's first word, and for its answer to a call when the window is closed once more. */
  readonly ackMs: number;
  /** For the engine's word on the changes. */
  readonly readMs: number;
}

const plural = (n: number, one: string, many: string): string => `${n} ${n === 1 ? one : many}`;
const messageOf = (e: unknown): string => (e instanceof Error ? e.message : String(e));

/** The words of the question. `failure`: why the save asked for did not happen. */
export function questionOf(why: Why, cases: readonly CaseChanges[], failure: string | null): Question {
  const changed = cases.filter((c) => 'count' in c && c.count > 0);
  const unread = cases.filter((c) => 'error' in c);
  const lines: string[] = [];
  if (failure !== null) lines.push(`Nothing was closed. ${failure}`, '');
  if (changed.length + unread.length > 0) {
    lines.push('Closing without saving loses them:');
    for (const c of cases) {
      if ('error' in c) lines.push(`${c.path}: changes could not be read (${c.error})`);
      else if (c.count > 0) lines.push(`${c.path}: ${plural(c.count, 'change', 'changes')} (${c.paths.slice(0, 4).join(', ')}${c.paths.length > 4 ? ', …' : ''})`);
    }
  } else lines.push(`The engine holds no change not saved of ${cases.map((c) => c.path).join(', ')}.`);
  if (why !== 'unknown') lines.push('', 'A value typed and not entered is not listed, and closing loses it.');
  const lost = changed.length + unread.length > 0;
  return {
    message:
      why === 'silent'
        ? 'The window does not answer. Close rcfd Studio with a case open?'
        : why === 'crashed'
          ? 'The window has failed. Close rcfd Studio with a case open?'
          : 'The window could not check for changes not saved. Close rcfd Studio with a case open?',
    detail: lines.join('\n'),
    buttons: [
      { choice: 'stay', label: why === 'silent' ? 'Wait' : why === 'crashed' ? 'Load the window again' : 'Keep editing' },
      ...(changed.length > 0 ? [{ choice: 'save', label: 'Save and close' } as const] : []),
      { choice: 'lose', label: lost ? 'Close and lose them' : 'Close' },
    ],
  };
}

/** One request to close a window, from the first close to the answer. */
export class CloseRequest {
  /** True: the window may close. False: it stays. */
  readonly answer: Promise<boolean>;
  private settle!: (close: boolean) => void;
  private settled = false;
  /** The page has said its first word, and has not failed to answer a call since. */
  private alive = false;
  private crashed = false;
  private asking: AbortController | null = null;
  /** The page answers, but cannot tell what is not saved. */
  private cannotTell = false;
  private pinging = false;
  private saving = false;
  private readonly timer: ReturnType<typeof setTimeout>;
  private waited = false;

  constructor(
    private readonly parts: CloseParts,
    private readonly times: CloseTimes,
  ) {
    this.answer = new Promise((resolve) => (this.settle = resolve));
    this.timer = setTimeout(() => {
      this.waited = true;
      void this.ask('silent', null);
    }, times.ackMs);
  }

  /** The page is there: it asks by itself, and the system's question goes. */
  pageAsks(): void {
    if (this.crashed) return;
    clearTimeout(this.timer);
    this.waited = true;
    this.alive = true;
    this.withdraw();
  }

  /** The page's answer, or null when it cannot tell. */
  pageAnswers(close: boolean | null): void {
    this.pageAsks();
    if (close !== null) return this.done(close);
    this.cannotTell = true;
    void this.ask('unknown', null);
  }

  pageCrashed(): void {
    clearTimeout(this.timer);
    this.waited = true;
    this.crashed = true;
    this.alive = false;
    this.withdraw();
    void this.ask('crashed', null);
  }

  /** The window is gone, or its page was loaded again (the question ends, and the next close asks anew). */
  end(close: boolean): void {
    this.done(close);
  }

  /** The window is closed once more while this request is open. */
  again(): void {
    if (this.settled || this.asking || this.saving || this.pinging || !this.waited) return;
    if (this.crashed) return void this.ask('crashed', null);
    if (!this.alive) return void this.ask('silent', null);
    // the page said it was asking: is it still there?
    this.pinging = true;
    const late = setTimeout(() => {
      this.pinging = false;
      if (this.crashed) return;
      this.alive = false;
      void this.ask('silent', null);
    }, this.times.ackMs);
    void this.parts
      .ping()
      .then(() => {
        clearTimeout(late);
        this.pinging = false;
        // it was only slow: its own question is on the screen
        if (!this.crashed) this.pageAsks();
      })
      .catch(() => undefined);
  }

  private done(close: boolean): void {
    if (this.settled) return;
    this.settled = true;
    clearTimeout(this.timer);
    this.withdraw();
    this.settle(close);
  }

  private withdraw(): void {
    const a = this.asking;
    this.asking = null;
    a?.abort();
  }

  private async read(): Promise<CaseChanges[]> {
    return Promise.all(
      this.parts.cases().map(async ({ session, path }): Promise<CaseChanges> => {
        let late: ReturnType<typeof setTimeout> | undefined;
        try {
          const limit = new Promise<never>((_, no) => {
            late = setTimeout(() => no(new Error('the engine does not answer')), this.times.readMs);
          });
          const c = await Promise.race([this.parts.changes(session), limit]);
          return { session, path, count: c.count, paths: c.paths };
        } catch (e) {
          return { session, path, error: messageOf(e) };
        } finally {
          clearTimeout(late);
        }
      }),
    );
  }

  private async ask(why: Why, failure: string | null): Promise<void> {
    if (this.settled || this.asking || this.saving) return; // after a save that fails it is asked again
    if (this.parts.cases().length === 0) return this.done(true);
    const mine = new AbortController();
    this.asking = mine;
    const cases = await this.read();
    if (this.settled || mine.signal.aborted) return;
    const choice = await this.parts.show(questionOf(why, cases, failure), mine.signal).catch((): Choice => 'stay');
    if (this.asking === mine) this.asking = null;
    if (this.settled) return;
    // a choice made counts even if the page answered in the same moment; a question taken away counts as `stay`
    if (choice === 'lose') return this.done(true);
    if (choice === 'save') return this.save(cases);
    if (mine.signal.aborted) return;
    if (why === 'silent') return; // the page's own question comes when it is free; a further close asks again
    if (why === 'crashed') this.parts.reload();
    this.done(false);
  }

  private async save(cases: readonly CaseChanges[]): Promise<void> {
    this.saving = true;
    let failure: string | null = null;
    for (const c of cases) {
      if ('count' in c && c.count === 0) continue;
      failure = 'error' in c ? `Not saved: ${c.path}: ${c.error}` : await this.parts.save(c.session).catch((e: unknown) => `Failed to save ${c.path}: ${messageOf(e)}`);
      if (failure !== null) break;
    }
    this.saving = false;
    if (this.settled) return;
    if (failure === null) return this.done(true);
    // a page that has come back meanwhile asks by itself, with what is still not saved
    if (!this.alive || this.cannotTell) void this.ask(this.crashed ? 'crashed' : this.cannotTell ? 'unknown' : 'silent', failure);
  }
}
