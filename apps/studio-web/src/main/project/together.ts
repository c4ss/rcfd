// F-1423 (ADR 1552 D6): the windows change together. Each state of the windows has a number; a page reads what it needs for
// it and says that it is ready, and when all have, the number may be shown. A page that has never been ready (it has just
// opened) or that was too late the last time is not waited for. Pure but for the timer: tests/unit/clock-f1423.spec.ts.

/** The longest that windows wait for the slowest of them. */
export const TOGETHER_MS = 5000;

export class Together {
  /** The last state, and the last that may be shown. */
  n = 0;
  shown = 0;
  /** Pages that take part, with the last state each is ready for. */
  private readonly pages = new Map<string, number>();
  private timer: NodeJS.Timeout | null = null;
  private holds = 0;

  constructor(
    private readonly show: () => void,
    private readonly limitMs = TOGETHER_MS,
  ) {}

  get waiting(): boolean {
    return this.shown < this.n;
  }

  /** A new state; `open`: the names of the open windows. */
  next(open: readonly string[]): void {
    this.n++;
    for (const name of [...this.pages.keys()]) if (!open.includes(name)) this.pages.delete(name);
    this.stop();
    if (this.complete()) this.shown = this.n;
    else this.wait();
  }

  ready(name: string, n: number): void {
    this.pages.set(name, Math.max(n, this.pages.get(name) ?? 0));
    if (this.waiting && this.complete()) this.settle();
  }

  /** The person has moved the clock: no state is let through until one is read that the engine has made of it. */
  hold(): void {
    this.holds++;
  }
  /** F-1775: what is waiting is shown if all are ready; else the time to wait begins again, as it may have run out meanwhile. */
  release(): void {
    this.holds--;
    if (!this.waiting || this.holds > 0) return;
    if (this.complete()) this.settle();
    else this.wait();
  }

  stop(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
  }

  private wait(): void {
    this.stop();
    this.timer = setTimeout(() => this.late(), this.limitMs);
  }

  private complete(): boolean {
    return this.holds === 0 && [...this.pages.values()].every((n) => n >= this.n);
  }

  private late(): void {
    if (this.holds > 0) return;
    for (const [name, n] of this.pages) if (n < this.n) this.pages.delete(name);
    this.settle();
  }

  private settle(): void {
    this.stop();
    this.shown = this.n;
    this.show();
  }
}
