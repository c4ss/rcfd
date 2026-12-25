// F-1369 (ADR 1456): the state of a session (session.list) or a run (list_runs) as the Studio's lists say it.

/**
 * ADR 1534: the sentence of the engine's `turbulence_runaway`, which a reply has only for a run whose turbulence quantities ran
 * away: its numbers are then not a solution, whatever its state says.
 */
export function ranAwayOf(reply: unknown): { ranAway?: string } {
  const r = (reply as { turbulence_runaway?: { message?: unknown } | null } | null | undefined)?.turbulence_runaway;
  return r ? { ranAway: typeof r.message === 'string' ? r.message : 'the engine gave no message.' } : {};
}

/** The engine's state word; "failed, diverged" for a row marked `diverged: true`, "finished, ran away" for one that ran away. */
export const endWord = (row: { readonly state: string; readonly diverged?: boolean | undefined; readonly ranAway?: string | undefined }): string =>
  row.diverged === true ? `${row.state}, diverged` : row.ranAway !== undefined ? `${row.state}, ran away` : row.state;

/** A run as the command palette offers it: "cases/a.toml · failed, diverged · step 10". */
export const runChoice = (r: { readonly case: string; readonly state: string; readonly diverged?: boolean | undefined; readonly ranAway?: string | undefined; readonly step: number }): string =>
  `${r.case} · ${endWord(r)}${r.step > 0 ? ` · step ${r.step}` : ''}`;
