// F-1423 (ADR 1552 D7): the person's hand on the clock or on the place selected. A touch counts in the page at once; the
// commands to the engine follow one after the other, and while one is on its way only the last touch after it is kept (a
// slider that is dragged). Pure: tests/unit/clock-f1423.spec.ts.
import type { StageCommand } from '../../shared/stage.js';
import type { WindowOutcome } from '../../shared/windows.js';

export class Hand<At> {
  /** Where the person has put it, until the window shows what the engine made of it. */
  at: At | null = null;
  /** The engine does not know of the touch yet, so its states are older than it. */
  ahead = false;
  /** Why the engine refused the last command. */
  refused: string | null = null;
  private sending = false;
  /** The first state that was read after the last command (ADR 1566). */
  private from = 0;
  private next: StageCommand | null = null;

  constructor(
    private readonly send: (c: StageCommand) => Promise<WindowOutcome>,
    private readonly changed: () => void,
  ) {}

  touch(c: StageCommand, at: At): void {
    this.at = at;
    if (this.sending) this.next = c;
    else void this.go(c);
    this.changed();
  }

  private async go(first: StageCommand): Promise<void> {
    this.sending = true;
    this.ahead = true;
    for (let c: StageCommand | null = first; c; ) {
      const r = await this.send(c);
      this.ahead = false;
      this.refused = r.ok ? null : r.message;
      this.from = (r.ok && r.n) || 0;
      c = this.next;
      this.next = null;
      if (c) this.changed();
    }
    this.sending = false;
    this.changed();
  }

  /** The window shows the engine's last state, number `n`: the engine's word counts again. True when that changes what is seen. */
  settled(n = Infinity): boolean {
    if (this.sending || this.at === null || n < this.from) return false;
    this.at = null;
    return true;
  }
}
