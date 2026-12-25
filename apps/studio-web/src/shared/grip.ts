// F-1423 (ADR 1566): the person's hand on a control that the engine keeps the hold of (the camera, the frame of a window). Each
// touch goes to the engine, which puts touches and requests into one order; one command is on its way at a time, and one
// more follows for all touches in between. The answer names the first state that was read after it: from that state on the
// engine's word counts, held or given back, however seldom the states are looked at. Pure: tests/unit/hold-f1423.spec.ts.
import type { WindowOutcome } from './windows.js';

export class Grip {
  /** Why the engine refused the last command. */
  refused: string | null = null;
  private sending = false;
  private next: 'take' | 'give' | null = null;
  /** The first state that knows of the last command. */
  private from = 0;

  constructor(
    private readonly send: (what: 'take' | 'give') => Promise<WindowOutcome>,
    private readonly changed: () => void,
  ) {}

  touch(): void {
    void this.go('take');
  }

  give(): void {
    void this.go('give');
  }

  private async go(what: 'take' | 'give'): Promise<void> {
    if (this.sending) {
      this.next = what;
      return;
    }
    this.sending = true;
    for (let c: 'take' | 'give' | null = what; c; ) {
      const r: WindowOutcome = await this.send(c).catch((e: unknown) => ({ ok: false, message: e instanceof Error ? e.message : String(e) }));
      this.refused = r.ok ? null : r.message;
      // the engine knows nothing of a refused touch: no state gives it back
      this.from = r.ok ? (r.n ?? 0) : c === 'take' ? Infinity : 0;
      c = this.next;
      this.next = null;
    }
    this.sending = false;
    this.changed();
  }

  /** Whether the control follows Claude, by state `n` of the engine, in which the person holds it or not. */
  follows(n: number, held: boolean): boolean {
    return !this.sending && n >= this.from && !held;
  }
}
