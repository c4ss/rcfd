// The words of Claude Code's registration and of the activity line, with no DOM and no React,
// so the unit tests check them (the line itself is ./claudeCode.tsx's).
import type { ChangeEntry, ClaudeCodeStatus } from '../../shared/project.js';

/** The registration in words. */
export function registrationWords(s: ClaudeCodeStatus): string {
  switch (s.registration) {
    case 'registered':
      return 'Registered with Claude Code for this folder.';
    case 'not_registered':
      return 'Not registered with Claude Code for this folder.';
    case 'other':
      return 'Registered with a different engine path.';
    case 'none':
      return 'No project is open.';
    case 'unknown':
      return s.claude.found ? 'Claude Code did not say whether it is registered.' : 'Claude Code was not found.';
  }
}

/** The actor client of the engine's own MCP server, when another program than the Studio runs it (Claude Code). */
const MCP_CLIENT = 'mcp';

/** The latest change of the feed (newest first) made through an MCP client other than the Studio, or null. */
export function latestByClaude(changes: readonly ChangeEntry[]): ChangeEntry | null {
  return changes.find((c) => c.source === 'journal' && c.actor?.client === MCP_CLIENT) ?? null;
}

/** Where the activity line's link goes. */
export type ActivityTarget = { readonly kind: 'run'; readonly run: string } | { readonly kind: 'case'; readonly path: string } | { readonly kind: 'path'; readonly path: string } | { readonly kind: 'runs' };

/** The verbs of the commands that change a file, linked to that file. */
const PATH_VERBS: Readonly<Partial<Record<string, string>>> = {
  new_case: 'made',
  edit_case: 'changed',
  refine_case_mesh: 'refined the mesh of',
  write_note: 'wrote',
  import_mesh: 'brought in',
  restore_trash: 'restored',
};

/** The verbs of the commands that act on a run, linked to the run. */
const RUN_VERBS: Readonly<Partial<Record<string, string>>> = {
  start_run: 'started run',
  pause_run: 'paused run',
  resume_run: 'resumed run',
  cancel_run: 'cancelled run',
};

/** The commands that move something to the trash. */
const TRASHED = new Set(['trash_case', 'trash_run', 'trash_results']);

/** The words of one change: the verb, and the thing linked. */
export function activityOf(c: ChangeEntry): { readonly verb: string; readonly thing: string; readonly target: ActivityTarget | null } {
  const run = c.run;
  const p = c.path ?? '';
  const isCase = /^cases\/[^/]+\.(toml|json)$/i.test(p);
  const onPath = (verb: string) => ({ verb, thing: p, target: p ? (isCase ? ({ kind: 'case', path: p } as const) : ({ kind: 'path', path: p } as const)) : null });
  const onRun = (verb: string) => ({ verb, thing: run ?? '', target: run ? ({ kind: 'run', run } as const) : null });
  const who = c.who ?? '';
  const pathVerb = PATH_VERBS[who];
  if (pathVerb !== undefined) return onPath(pathVerb);
  const runVerb = RUN_VERBS[who];
  if (runVerb !== undefined) return onRun(runVerb);
  if (TRASHED.has(who)) return { verb: 'moved to the trash', thing: p, target: p ? { kind: 'path', path: p } : null };
  if (who === 'empty_trash') return { verb: 'emptied the trash', thing: '', target: null };
  if (who === 'set_runner_config') return { verb: 'changed the runner’s budgets', thing: '', target: { kind: 'runs' } };
  if (run) return onRun(`${c.who ?? c.kind} on run`);
  return onPath(`${c.who ?? c.kind}:`);
}

/** The longest reason a write command takes, in characters (Unicode code points). */
export const MAX_REASON = 500;

/**
 * The words of a change's reason (why). Given when the feed's `reason` is a string with a character
 * other than white space; cut after MAX_REASON code points, with an ellipsis. Absent otherwise: "not given". The text is
 * put in the page only as a text node (D3), so markup in a reason shows as its characters.
 */
export function whyOf(reason: unknown): { readonly text: string; readonly given: boolean; readonly cut: boolean } {
  if (typeof reason !== 'string' || reason.trim() === '') return { text: 'not given', given: false, cut: false };
  const points = Array.from(reason);
  if (points.length <= MAX_REASON) return { text: reason, given: true, cut: false };
  return { text: `${points.slice(0, MAX_REASON).join('')}…`, given: true, cut: true };
}
