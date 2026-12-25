// F-1369 (ADR 1456): the state of a session (session.list) or a run (list_runs) as the Studio's lists say it.

/** The engine's state word, and "failed, diverged" for a row the engine marks `diverged: true`. */
export const endWord = (row: { readonly state: string; readonly diverged?: boolean | undefined }): string => (row.diverged === true ? `${row.state}, diverged` : row.state);

/** A run as the command palette offers it: "cases/a.toml · failed, diverged · step 10". */
export const runChoice = (r: { readonly case: string; readonly state: string; readonly diverged?: boolean | undefined; readonly step: number }): string =>
  `${r.case} · ${endWord(r)}${r.step > 0 ? ` · step ${r.step}` : ''}`;
