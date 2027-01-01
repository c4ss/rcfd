// F-1750 (ADR 1806): what the person asked of a switch, shown at once and kept until the engine says the same; the requests
// go to the engine one after the other. Pure: tests/unit/asked-f1750.spec.ts.
import { useEffect, useReducer, useRef, useState } from 'react';
import type { WindowOutcome } from '../../shared/windows.js';

/** How long an accepted request waits for the engine to say the same (ms). */
export const TOLD_MS = 2000;

export class Asked {
  /** Why the engine refused the last request. */
  refused: string | null = null;
  private asked: boolean | null = null;
  private sending = false;
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private told: boolean,
    private readonly send: (on: boolean) => Promise<WindowOutcome>,
    private readonly changed: () => void,
  ) {}

  /** What the switch shows. */
  get on(): boolean {
    return this.asked ?? this.told;
  }

  /** The person presses the switch: the opposite of what they asked last. */
  press(): void {
    this.asked = !this.on;
    this.changed();
    if (!this.sending) void this.go();
  }

  private async go(): Promise<void> {
    this.sending = true;
    clearTimeout(this.timer);
    for (let sent: boolean | null = null; this.asked !== null && this.asked !== sent; ) {
      sent = this.asked;
      const r = await this.send(sent);
      this.refused = r.ok ? null : r.message;
      if (!r.ok && this.asked === sent) this.asked = null;
    }
    this.sending = false;
    if (this.asked === this.told) this.asked = null;
    if (this.asked !== null) this.timer = setTimeout(() => this.drop(), TOLD_MS);
    this.changed();
  }

  private drop(): void {
    this.asked = null;
    this.changed();
  }

  /** The engine's word, as the page has it now. */
  hear(told: boolean): void {
    this.told = told;
    if (this.sending || this.asked !== told) return;
    clearTimeout(this.timer);
    this.asked = null;
  }

  /** The page goes. */
  end(): void {
    clearTimeout(this.timer);
  }
}

/** The switch for what the engine tells as `told` and `send` asks for. */
export function useAsked(told: boolean, send: (on: boolean) => Promise<WindowOutcome>): Asked {
  const [, again] = useReducer((n: number) => n + 1, 0);
  const now = useRef(send);
  now.current = send;
  const [asked] = useState(() => new Asked(told, (on) => now.current(on), again));
  asked.hear(told);
  useEffect(() => () => asked.end(), [asked]);
  return asked;
}
