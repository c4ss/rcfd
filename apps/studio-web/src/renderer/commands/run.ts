// What the command palette does with each command: whether it is available now and why not, the values a
// parameter can be chosen from, the confirmation it asks for, and the run itself, each through the surface's own
// door: service actions through the dispatcher (../actions), run control and the project folder through
// ../project/door, Claude Code's registration and terminal through ../project/claudeCode, and the commands of a
// mounted surface through its registered handler (./host). Nothing here makes up a value: a session, a case, a run or
// a folder is chosen from what the engine or the main process lists, and an action whose form already exists (New case, Duplicate as) opens it.
import type { ProjectState, ProjectView } from '../../shared/project.js';
import type { ServiceState } from '../../shared/service.js';
import type { JsonObject } from '../../shared/actions/params.js';
import { DEFAULT_CLI_ADDRESS, equivalents } from '../../shared/actions/registry.js';
import { commandLine, runEquivalents, type Confirmation } from '../../shared/actions/runs.js';
import { findAction } from '../../shared/actions/all.js';
import { CHOICE_KINDS, type PaletteEntry, type PaletteParam } from '../../shared/commands/index.js';
import { arr, obj, str, strOrNull } from '../../shared/json.js';
import { availabilityOf, dispatch, dispatchNamed } from '../actions/index.js';
import { projectActions, runActionNamed, runActionAvailability, runActionConfirmation } from '../project/door.js';
import { claudeCodeActions, registrationWords } from '../project/claudeCode.js';
import { caseHash } from '../case/hash.js';
import { closeProject } from '../case/closeGuard.js';
import { commandFact, commandHandler, whenRegistered } from './host.js';
import { setTheme } from '../theme/theme.js';
import { isThemeSetting } from '../../shared/theme.js';

/** What the palette knows of the window when it asks. */
export interface PaletteEnv {
  readonly project: ProjectState | null;
  readonly service: ServiceState | null;
}

/** The values chosen for a command's parameters, JSON as they are dispatched. */
export type Values = JsonObject;

const NO_PROJECT = 'No project is open: open a project folder first (Open project folder…, Ctrl+O).';
const NOT_IN_EDITOR = 'No case file is open in the case editor: open one first (Open a case file, or Edit on a case of Home).';

const view = (env: PaletteEnv): ProjectView | null => env.project?.project ?? null;
const notListed = (id: string): string => `${id} is not in the action registry.`;

/** Why a run action cannot run with these values, null when it can. */
function runReason(id: string, values: Values, v: ProjectView | null): string | null {
  const a = findAction(id, 'run');
  if (!a) return notListed(id);
  const av = runActionAvailability(a.id, values, v);
  return av.available ? null : av.reason;
}

/** Why a service action cannot run with these values in this context, null when it can. */
function serviceReason(id: string, values: Values, context: Parameters<typeof availabilityOf>[2] = {}): string | null {
  const a = findAction(id, 'service');
  if (!a) return notListed(id);
  const av = availabilityOf(a, values, context);
  return av.available ? null : av.reason;
}

/** Why a command cannot run now (before any value is chosen), with the way out; null when it can. */
export function unavailableReason(e: PaletteEntry, env: PaletteEnv): string | null {
  switch (e.kind) {
    case 'service': {
      const svc = env.service;
      return svc && svc.status !== 'connected' ? serviceReason(e.id, {}, { service: svc }) : null;
    }
    case 'run':
      return runReason(e.id, {}, view(env));
    case 'case':
      return caseReason(e.id, env);
    case 'studio':
      return STUDIO_REASONS[e.id]?.(env) ?? null;
  }
}

function caseReason(id: string, env: PaletteEnv): string | null {
  if (id === 'case.new' || id === 'case.open_file') return null;
  if (id === 'case.open') return view(env) ? null : NO_PROJECT;
  const h = commandHandler(id);
  return h ? (h.unavailable?.() ?? null) : NOT_IN_EDITOR;
}

/** Where a surface command is run from, when its surface is not shown. */
const SURFACE_WHERE: Readonly<Record<string, string>> = {
  'runs.log': 'Open Runs (Ctrl+2) and select a run first.',
  'runs.report': 'Open Runs (Ctrl+2) and select a run first.',
  'runs.budgets': 'Open Runs (Ctrl+2) first.',
  'field.save_png': 'Open a run in the workspace first.',
  'field.range': 'Open a run in the workspace first.',
  'field.face_on': 'Open a run in the workspace first.',
  'field.reset_view': 'Open a run in the workspace first.',
  'plots.monitor_log': 'Open a run in the workspace first.',
};

type Reason = (env: PaletteEnv) => string | null;

const needsProject: Reason = (env) => (view(env) ? null : NO_PROJECT);
const engineReason: Reason = (env) => (env.project && !env.project.engine.configured ? env.project.engine.reason : null);
const recentEmpty =
  (words: string): Reason =>
  (env) =>
    env.project && env.project.recent.length === 0 ? words : null;
const opening: Reason = (env) => engineReason(env) ?? (env.project?.opening ? `${env.project.opening} is being opened; wait for it.` : null);

/** Run by the surface that shows them (runs/RunExtras.tsx, field/FieldViewport.tsx, workspace/TimePanel.tsx). */
const surfaceReason =
  (id: string): Reason =>
  (env) => {
    if (!view(env)) return NO_PROJECT;
    const h = commandHandler(id);
    return h ? (h.unavailable?.() ?? null) : (SURFACE_WHERE[id] ?? null);
  };

const NO_PROVENANCE_SURFACE = 'Open Runs or the Workspace of the project first.';

/** Run by the provenance module's handlers (provenance/registry.ts): a number of a service session (the settings, the
 * plots) needs no project, a run's command does. */
function provenanceReason(id: string, env: PaletteEnv): string | null {
  if (id === 'provenance.copy_command' && !view(env)) return NO_PROJECT;
  const h = commandHandler(id);
  if (!h && !view(env)) return NO_PROJECT;
  return h ? (h.unavailable?.() ?? null) : NO_PROVENANCE_SURFACE;
}

/** Why a Studio command cannot run now; a command not listed can always run. */
const STUDIO_REASONS: Readonly<Record<string, Reason>> = {
  'go.home': needsProject,
  'go.runs': needsProject,
  'project.refresh': needsProject,
  'project.close': needsProject,
  'claude_code.register': needsProject,
  'claude_code.open': needsProject,
  'project.open_folder': opening,
  'project.new': opening,
  'project.open_recent': (env) => engineReason(env) ?? recentEmpty('The recent list is empty: the folders you open appear there, the latest first.')(env),
  'project.forget_recent': recentEmpty('The recent list is empty: there is nothing to forget.'),
  'workspace.compare': (env) => {
    const v = view(env);
    if (!v) return NO_PROJECT;
    return v.runs.items.length < 2 ? 'The project has fewer than two runs: there is nothing to compare yet. Run a case again (Run the case, F5).' : null;
  },
  'provenance.show': (env) => provenanceReason('provenance.show', env),
  'provenance.copy_command': (env) => provenanceReason('provenance.copy_command', env),
  ...Object.fromEntries(Object.keys(SURFACE_WHERE).map((id) => [id, surfaceReason(id)])),
};

// ---- choices

export interface Choice {
  readonly value: string;
  readonly label: string;
  readonly detail: string | null;
  /** Why the command cannot run on this value, with the way out; null when it can. */
  readonly reason: string | null;
  /** A word for a choice offered first ("selected in Runs"). */
  readonly mark: string | null;
}

export interface Choices {
  readonly choices: readonly Choice[];
  /** What to say when there is nothing to choose, and what to do. */
  readonly empty: string;
}

/** Whether the palette asks for this parameter by a list of choices (a session, a case, a run, a folder). */
export const isChoice = (p: PaletteParam): boolean => CHOICE_KINDS.has(p.kind);

/** What a parameter can be chosen from now. */
export async function choicesFor(e: PaletteEntry, p: PaletteParam, values: Values, env: PaletteEnv): Promise<Choices> {
  const v = view(env);
  const withValue = (value: string): Values => ({ ...values, [p.name]: value });
  switch (p.kind) {
    case 'session':
      return sessionChoices(e, withValue);
    case 'case':
      if (!v) return { choices: [], empty: NO_PROJECT };
      return {
        choices: v.cases.items.map((c) => ({
          value: c.path,
          label: c.path,
          detail: c.unread ? `the engine could not read it: ${c.unread}` : `${c.runs} ${c.runs === 1 ? 'run' : 'runs'}`,
          reason: e.kind === 'run' ? runReason(e.id, withValue(c.path), v) : null,
          mark: null,
        })),
        empty: 'The project has no case file in cases/: make one first (New case).',
      };
    case 'run':
      return v ? runChoices(e, v, withValue) : { choices: [], empty: NO_PROJECT };
    case 'recent':
      return {
        choices: (env.project?.recent ?? []).map((r) => ({
          value: r.path,
          label: r.path,
          detail: r.exists ? `opened ${r.opened}` : 'not found',
          reason:
            e.id === 'project.open_recent' && !r.exists ? 'The folder is not there any more: it may have been moved, renamed or deleted. Forget it, or open another.' : null,
          mark: null,
        })),
        empty: 'The recent list is empty: the folders you open appear there, the latest first.',
      };
    default:
      return { choices: [], empty: '' };
  }
}

async function sessionChoices(e: PaletteEntry, withValue: (v: string) => Values): Promise<Choices> {
  const r = await dispatch('session.list', {});
  if (!r.ok) return { choices: [], empty: `The service did not list its sessions: ${r.error.message}` };
  const list = arr(obj(r.result)['sessions']).map((s) => ({ session: str(obj(s)['session']), state: str(obj(s)['state']) }));
  return {
    choices: list.map((s) => ({
      value: s.session,
      label: s.session,
      detail: s.state,
      reason: serviceReason(e.id, withValue(s.session), { session: { id: s.session, state: s.state } }),
      mark: null,
    })),
    empty: 'The service holds no session: make one first (New session, or open a case file in the case editor).',
  };
}

function runChoices(e: PaletteEntry, v: ProjectView, withValue: (v: string) => Values): Choices {
  const selected = strOrNull(commandFact('selectedRun'));
  const runs = [...v.runs.items].sort((a, b) => (a.id === selected ? -1 : b.id === selected ? 1 : 0));
  return {
    choices: runs.map((r) => ({
      value: r.id,
      label: r.id,
      detail: `${r.case} · ${r.state}${r.step > 0 ? ` · step ${r.step}` : ''}`,
      // a Studio command on a run applies to every run, except that Compare runs
      // refuses the selected run
      reason: e.kind === 'run' ? runReason(e.id, withValue(r.id), v) : compareReason(e.id, r.id, selected),
      mark: r.id === selected ? 'selected in Runs' : null,
    })),
    empty: 'The project has no run yet: run a case first (Run the case, F5).',
  };
}

/** The run Compare runs compares with must not be the selected run itself. */
function compareReason(id: string, run: string, selected: string | null): string | null {
  return id === 'workspace.compare' && run === selected ? 'This is the selected run, the baseline of the comparison: choose another run to compare with it.' : null;
}

/** Why the command cannot run with these values; null when it can. */
export function valuesReason(e: PaletteEntry, values: Values, env: PaletteEnv): string | null {
  if (e.kind === 'service') return serviceReason(e.id, values);
  if (e.kind === 'run') return runReason(e.id, values, view(env));
  return null;
}

/** The confirmation the command asks for before it is dispatched, or null. */
export function confirmationFor(e: PaletteEntry, values: Values, env: PaletteEnv): Confirmation | null {
  const v = view(env);
  const a = e.kind === 'run' ? findAction(e.id, 'run') : undefined;
  return a && v ? runActionConfirmation(a.id, values, v) : null;
}

// ---- running

export type Outcome =
  /** The palette closes (the focus goes back), then `after` runs: a view change, or a surface's own form. */
  | { readonly kind: 'close'; readonly after: () => unknown }
  | {
      readonly kind: 'done';
      readonly ok: boolean;
      readonly title: string;
      readonly lines: readonly string[];
      /** The engine's reply, as JSON text (shortened when long). */
      readonly reply: string | null;
      /** The same from the CLI and from Claude Code. */
      readonly equivalents: readonly string[];
      /** A run the command made or is about, to follow in Runs. */
      readonly run: string | null;
    };

const REPLY_CHARS = 6000;

function replyText(v: unknown): string {
  const s = v === undefined ? 'null' : JSON.stringify(v, null, 2);
  return s.length > REPLY_CHARS ? `${s.slice(0, REPLY_CHARS)}\n… (${s.length - REPLY_CHARS} more characters; the CLI command prints all of it)` : s;
}

/** Goes to the project home (when another page is shown) and runs a command of the open project's views there. */
async function inProject(id: string, args: Values = {}): Promise<void> {
  if (!commandHandler(id)) location.hash = '';
  const h = await whenRegistered(id);
  await h?.run(args);
}

const close = (after: () => unknown): Outcome => ({ kind: 'close', after });
const toHash = (hash: string): Outcome =>
  close(() => {
    location.hash = hash;
  });
const failed = (title: string, lines: readonly string[], equivalents: readonly string[] = [], run: string | null = null): Outcome => ({
  kind: 'done',
  ok: false,
  title: `Failed: ${title}`,
  lines,
  reply: null,
  equivalents,
  run,
});
const done = (title: string, lines: readonly string[]): Outcome => ({ kind: 'done', ok: true, title: `${title}: done`, lines, reply: null, equivalents: [], run: null });

/** Shows a run in Runs, selected (after a run action, "Show run ... in Runs"). */
export function followRun(run: string): Promise<void> {
  return inProject('go.runs', { run });
}

/** Runs the command with its values. Never throws: a refusal is an outcome in words. */
export async function execute(e: PaletteEntry, values: Values, env: PaletteEnv): Promise<Outcome> {
  try {
    return await executeInner(e, values, env);
  } catch (err) {
    return failed(e.title, [String(err)]);
  }
}

function executeInner(e: PaletteEntry, values: Values, env: PaletteEnv): Outcome | Promise<Outcome> {
  switch (e.kind) {
    case 'service':
      return serviceOutcome(e, values, env);
    case 'run':
      return runOutcome(e, values, env);
    case 'case':
      return caseOutcome(e, values);
    case 'studio':
      return (STUDIO_RUNS[e.id] ?? (() => failed(e.title, [`${e.id} is run by the palette itself.`])))(e, values);
  }
}

const mcpLine = (eq: { readonly mcp: { readonly tool: string; readonly arguments: JsonObject } | null; readonly mcpNote: string | null }): string =>
  eq.mcp ? `Claude Code: ${eq.mcp.tool} ${JSON.stringify(eq.mcp.arguments)}` : `Claude Code: ${eq.mcpNote ?? 'no MCP tool'}`;

async function serviceOutcome(e: PaletteEntry, values: Values, env: PaletteEnv): Promise<Outcome> {
  const a = findAction(e.id, 'service');
  if (!a) return failed(e.title, [notListed(e.id)]);
  const r = await dispatchNamed(e.id, values);
  const eq = equivalents(a, r.entry.params, env.service?.address ?? DEFAULT_CLI_ADDRESS);
  const equivalent = [`Command line: ${commandLine(eq.cli)}`, mcpLine(eq)];
  if (!r.ok) return failed(e.title, [r.error.message], equivalent);
  return { kind: 'done', ok: true, title: `${e.title}: done`, lines: [], reply: replyText(r.result), equivalents: equivalent, run: null };
}

async function runOutcome(e: PaletteEntry, values: Values, env: PaletteEnv): Promise<Outcome> {
  const a = findAction(e.id, 'run');
  if (!a) return failed(e.title, [notListed(e.id)]);
  const v = view(env);
  const r = await runActionNamed(a.id, values);
  const eq = v ? runEquivalents(a, values, v.folder) : null;
  const equivalent = eq ? [`Command line (in ${eq.cli.cwd}): ${commandLine(eq.cli.argv)}`, mcpLine(eq)] : [];
  if (!r.ok) {
    const lines = [r.failure.problem, r.failure.recovery, ...(r.failure.engine ? [`The engine said: ${r.failure.engine.message}`] : [])];
    return failed(e.title, lines, equivalent, r.request?.run ?? null);
  }
  const run = r.request.run;
  return {
    kind: 'done',
    ok: true,
    title: `${e.title}: asked`,
    lines: [`The runner has the request${run ? ` for run ${run}` : ''}; Runs shows what it does with it.`],
    reply: replyText(r.result),
    equivalents: equivalent,
    run,
  };
}

function caseOutcome(e: PaletteEntry, values: Values): Outcome {
  if (e.id === 'case.open') return toHash(caseHash.open(str(values['case'])));
  if (e.id === 'case.new') return toHash(caseHash.new);
  if (e.id === 'case.open_file') return toHash(caseHash.file);
  const h = commandHandler(e.id);
  if (!h) return { kind: 'done', ok: false, title: `Unavailable: ${e.title}`, lines: [NOT_IN_EDITOR], reply: null, equivalents: [], run: null };
  return close(() => h.run(values));
}

type StudioRun = (e: PaletteEntry, values: Values) => Outcome | Promise<Outcome>;

const inProjectRun: StudioRun = (e, values) => close(() => inProject(e.id, values));

/** The palette closes first, so the focus is back on the surface. */
const surfaceRun: StudioRun = (e, values) => {
  const h = commandHandler(e.id);
  return h ? close(() => h.run(values)) : failed(e.title, [SURFACE_WHERE[e.id] ?? 'Open the surface first.']);
};

/** A surface command that answers with lines to show (a report, a saved picture). */
const surfaceLinesRun: StudioRun = async (e, values) => {
  const h = commandHandler(e.id);
  if (!h) return failed(e.title, [SURFACE_WHERE[e.id] ?? 'Open the surface first.']);
  try {
    return done(e.title, arr(await h.run(values)).map((l) => str(l)));
  } catch (err) {
    return failed(e.title, [err instanceof Error ? err.message : String(err)]);
  }
};

/** The theme, applied at once (src/renderer/theme/theme.ts); the palette closes on the new colours. */
const themeRun: StudioRun = (e) => {
  const t = e.id.slice('view.theme_'.length);
  return isThemeSetting(t) ? close(() => setTheme(t)) : failed(e.title, [`${e.id} names no theme.`]);
};

/** Claude Code registered with Claude Code itself: the panel of the project home shows the state, the command to copy, and Register. */
const registerClaudeCode: StudioRun = async (e) => {
  const h = commandHandler('claude_code.show');
  if (h) return close(() => h.run({}));
  const s = await claudeCodeActions.status();
  return failed(e.title, [registrationWords(s), ...(s.command ? [`In the project folder: ${s.command}`] : [])]);
};

const STUDIO_RUNS: Readonly<Record<string, StudioRun>> = {
  'go.home': inProjectRun,
  'go.runs': inProjectRun,
  'workspace.compare': inProjectRun,
  'go.settings': () => toHash('#/settings'),
  'go.studio_settings': () => toHash('#/studio-settings'),
  'go.case_editor': () => toHash(caseHash.index),
  'project.open_folder': () => close(() => projectActions.pick()),
  'project.new': () => close(() => projectActions.create()),
  'project.open_recent': (_e, values) => close(() => projectActions.open(str(values['path']))),
  'project.forget_recent': (e, values) => {
    const path = str(values['path']);
    projectActions.forget(path);
    return done(e.title, [`${path} is off the recent list; the folder is untouched.`]);
  },
  'project.refresh': () => close(() => projectActions.refresh()),
  // Asks first when a case of the project has changes not saved (closeGuard.tsx)
  'project.close': () =>
    close(async () => {
      if (await closeProject()) location.hash = '';
    }),
  'claude_code.register': registerClaudeCode,
  'claude_code.open': async (e) => {
    const r = await claudeCodeActions.open();
    return r.ok ? done(e.title, [r.message]) : failed(e.title, [r.message]);
  },
  'runs.log': surfaceRun,
  'runs.budgets': surfaceRun,
  'field.range': surfaceRun,
  'field.face_on': surfaceRun,
  'field.reset_view': surfaceRun,
  'plots.monitor_log': surfaceRun,
  'view.theme_light': themeRun,
  'view.theme_dark': themeRun,
  'view.theme_contrast': themeRun,
  'view.theme_system': themeRun,
  'runs.report': surfaceLinesRun,
  'field.save_png': surfaceLinesRun,
  // the palette closes first, so the focus is back on the number it was opened from
  'provenance.show': (e, values) => {
    const h = commandHandler(e.id);
    return h ? close(() => h.run(values)) : failed(e.title, [NO_PROVENANCE_SURFACE]);
  },
  'provenance.copy_command': async (e, values) => {
    const h = commandHandler(e.id);
    if (!h) return failed(e.title, [NO_PROVENANCE_SURFACE]);
    const r = obj(await h.run(values));
    const lines = arr(r['lines']).map((l) => str(l));
    return r['ok'] === true ? done(e.title, lines) : failed(e.title, lines.length > 0 ? lines : ['The command could not be copied.']);
  },
};
