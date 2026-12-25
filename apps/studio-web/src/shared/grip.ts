// F-1423 (ADR 1566): the person's hand on a control that the engine keeps the hold of (the camera, the frame of a window). The
// first touch is told to the engine. Its answer names the first state that was read after it, and from that state on the
// engine's word counts, however seldom the states are looked at. Where a state has no hold any more, the last touch is
// compared with the time of the request that gave it back: an earlier one belongs to the hold that has ended, a later one
// is a new hold. Pure: tests/unit/hold-f1423.spec.ts.
import type { StageState } from './stage.js';
import type { WindowOutcome } from './windows.js';

/** What a state of the engine says of one control. */
export interface GripState {
  /** The state's number. */
  readonly n: number;
  readonly held: boolean;
  /** When a request last gave it back (ms), as far as the engine still says so. */
  readonly gave: number | null;
}

export function gripState(s: (StageState & { readonly n: number }) | undefined, control: 'camera' | 'window', window: string): GripState {
  const gave = (s?.taken ?? []).filter((t) => t.window === window && t.controls.includes(control)).map((t) => t.at ?? 0);
  return { n: s?.n ?? 0, held: !!s?.held[control]?.[window], gave: gave.length > 0 ? Math.max(...gave) : null };
}

type Command = () => Promise<WindowOutcome>;

export class Grip {
  /** Why the engine refused the last command. */
  refused: string | null = null;
  /** The last touch, while it is not settled whose the control is after it. */
  private touched: number | null = null;
  /** A state that has the hold has come after the last touch. */
  private known = false;
  /** The last request that the last such state knew of. */
  private old: number | null = null;
  private sending = false;
  private next: Command | null = null;
  /** The first state that knows of the last command. */
  private from = 0;
  private last: GripState = { n: 0, held: false, gave: null };

  constructor(
    private readonly take: Command,
    private readonly changed: () => void,
    private readonly now: () => number = Date.now,
  ) {}

  touch(): void {
    this.touched = this.now();
    this.known = false;
    // while a command is on its way, or the hold stands, the next states say what became of it
    if (this.refused !== null || (this.settled && !this.last.held)) this.go(this.take);
  }

  /** The person gives it back, by `command`. */
  give(command: Command): Promise<WindowOutcome> {
    this.touched = null;
    return new Promise((done) =>
      this.go(async () => {
        const r = await command();
        done(r);
        return r;
      }),
    );
  }

  /** Whether the control follows Claude, by the engine's last state. */
  follows(s: GripState): boolean {
    this.last = s;
    if (!this.settled) return false;
    if (s.held) {
      this.known = true;
      this.old = s.gave;
      return false;
    }
    // without a request of its own the hold was ended by the person; the same ms counts as later, so that Claude waits
    const later = s.gave !== null && s.gave !== this.old ? (this.touched ?? 0) >= Math.floor(s.gave) : !this.known;
    if (this.touched !== null && later) {
      this.go(this.take);
      return false;
    }
    this.touched = null;
    return true;
  }

  private get settled(): boolean {
    return !this.sending && this.last.n >= this.from;
  }

  private go(command: Command): void {
    if (this.sending) this.next = command;
    else void this.run(command);
  }

  private async run(first: Command): Promise<void> {
    this.sending = true;
    for (let c: Command | null = first; c; ) {
      const r: WindowOutcome = await c().catch((e: unknown) => ({ ok: false, message: e instanceof Error ? e.message : String(e) }));
      this.refused = r.ok ? null : r.message;
      // the engine knows nothing of a refused command, so no state answers it
      this.from = r.ok ? (r.n ?? 0) : this.touched === null ? 0 : Infinity;
      c = this.next;
      this.next = null;
    }
    this.sending = false;
    this.changed();
  }
}
