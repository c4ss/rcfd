// The project home's one door to the main process (F-805): the only renderer code that asks the project part of window.studio.
// The project folder is not reached through the action dispatcher (src/renderer/actions, F-827): the folder dialog, the
// recent list and the project server's read-only queries are main-process operations behind the project port's
// allow-list (src/shared/project.ts, src/main/project/bridge.ts), not service methods, and have no action-registry
// entry yet (G16; reported with F-805).
// F-807: run control goes over the same part (op `project.action`): every control calls
// `runAction(id, params)`, an action of src/shared/actions/runs.ts, and asks `runActionAvailability` and
// `runActionConfirmation` for its state and words; the main process checks the action again and makes the engine call.
import type { ProjectState, ProjectView, RunActionResult, TrashOutcome, TrashWhat } from '../../shared/project.js';
import {
  contextOf,
  getRunAction,
  runAvailability,
  runConfirmation,
  type Confirmation,
  type RunActionId,
  type RunActionParams,
  type RunAvailability,
} from '../../shared/actions/runs.js';

import { NO_PLAN, type RunnerPlan } from '../../shared/runner-lifetime.js';
import { NO_SITES, SITE_RUN_CASE, type SiteCheckResult, type SitesState } from '../../shared/sites.js';

const NOT_REACHED = 'The request did not reach the Studio’s main process';

/** A run action's reply, or the failure in words when the port could not answer. */
async function dispatchRun(action: string, params: Readonly<Record<string, unknown>>): Promise<RunActionResult> {
  const r = await window.studio.request('project.action', { action, params });
  if (r.ok) return r.result;
  const shape = r.error.code === 'bad_request';
  return {
    ok: false,
    request: null,
    failure: {
      code: shape ? 'bad_request' : 'disconnected',
      problem: `${NOT_REACHED}: ${r.error.message}`,
      recovery: shape ? 'Nothing was sent; the request had the wrong shape.' : 'Reload the window (Ctrl+R); runs are not affected.',
      engine: null,
    },
  };
}

/** Follows the main process's project state; returns the function that stops following. */
export function watchProjectState(listener: (s: ProjectState) => void): () => void {
  let live = true;
  const id = window.studio.onPush((p) => {
    if (live && p.kind === 'project.state') listener(p.state);
  });
  void window.studio.request('project.state', {}).then((r) => {
    if (live && r.ok) listener(r.result);
  });
  return () => {
    live = false;
    window.studio.offPush(id);
  };
}

/**
 * F-832 (G21): the function that cancels the opening asked for last (the project port's `cancel`, handed over by the
 * preload script); the opening shows its progress and Cancel from the state's `opening`.
 */
let cancelLastOpen: (() => void) | null = null;
const keepCancel = { onCancel: (cancel: () => void) => void (cancelLastOpen = cancel) };

/** F-832: cancels the opening that is going (nothing when none is). */
export function cancelOpening(): void {
  cancelLastOpen?.();
}

/** The home's requests; each reply arrives as a new state, so the calls are fire and forget. */
export const projectActions = {
  pick: () => void window.studio.request('project.pick', {}, keepCancel),
  open: (path: string) => void window.studio.request('project.open', { path }, keepCancel),
  forget: (path: string) => void window.studio.request('project.forget', { path }),
  close: () => void window.studio.request('project.close', {}),
  refresh: () => void window.studio.request('project.refresh', {}),
  dismiss: () => void window.studio.request('project.dismiss', {}),
  /** F-835: the engine makes a project in a folder chosen in the folder dialog, then it opens. */
  create: () => void window.studio.request('project.create', { where: 'pick' }, keepCancel),
  /** F-835: the engine makes a project in the folder it has just refused as no project, then it opens. */
  createHere: () => void window.studio.request('project.create', { where: 'here' }, keepCancel),
};

/**
 * G7 as amended 2026-11-17 (src/shared/runner-lifetime.ts): what a close means for the open project's runner. A port
 * that cannot answer gives the plan of a runner the Studio does not own: nothing is asked, and nothing stopped.
 */
export async function runnerPlan(): Promise<RunnerPlan> {
  const r = await window.studio.request('project.runnerPlan', {});
  return r.ok ? r.result : NO_PLAN;
}

/** Close project with the close prompt's answer for the runs (awaited: a stop waits for the runs to end). */
export async function closeProjectWith(runs: 'stop' | 'keep' | null): Promise<void> {
  await window.studio.request('project.close', runs ? { runs } : {});
}

/** F-807: dispatches a run-control action; resolves with the engine's answer or the refusal in words (never rejects). */
export async function runAction<Id extends RunActionId>(id: Id, params: RunActionParams<Id>): Promise<RunActionResult> {
  return dispatchRun(id, params);
}

/** F-807: whether a run-control action is available on this view, and why not. */
export function runActionAvailability<Id extends RunActionId>(id: Id, params: Partial<RunActionParams<Id>>, view: ProjectView | null): RunAvailability {
  const a = getRunAction(id)!;
  const p = params as Record<string, unknown>;
  return runAvailability(a, view ? contextOf(view, p) : { project: false }, p);
}

/** F-807: the words of the confirmation the action asks for (G18), or null. */
export function runActionConfirmation<Id extends RunActionId>(id: Id, params: RunActionParams<Id>, view: ProjectView): Confirmation | null {
  const p = params as Record<string, unknown>;
  return runConfirmation(getRunAction(id)!, contextOf(view, p), p);
}

/**
 * ADR 0736: a trash operation of the engine (move a run, its results or a case file to the project trash, restore an
 * item, empty the trash); resolves with the engine's answer or its refusal in its words (never rejects). The main
 * process makes the engine call; the Studio itself never moves or removes a file (G12).
 */
export async function trashRequest(what: TrashWhat, params: Readonly<Record<string, unknown>>): Promise<TrashOutcome> {
  const r = await window.studio.request('project.trash', { what, params });
  return r.ok ? r.result : { ok: false, code: r.error.code, message: `${NOT_REACHED}: ${r.error.message}`, data: null };
}

// ---- F-848 (ADR 0739): run sites

/** The user's run sites as the engine lists them, and the open project's remembered Where (none: NO_SITES). */
export async function listSites(): Promise<SitesState> {
  const r = await window.studio.request('project.sites.list', {});
  return r.ok ? r.result : { ...NO_SITES, error: `${NOT_REACHED}: ${r.error.message}` };
}

/** `rcfd site check <name>`, or with `confirm` the user's yes recorded by the engine (never rejects). */
export async function checkSite(name: string, confirm: boolean): Promise<SiteCheckResult> {
  const r = confirm ? await window.studio.request('project.sites.confirm', { name }) : await window.studio.request('project.sites.check', { name });
  return r.ok ? r.result : { ok: false, message: `${NOT_REACHED}: ${r.error.message}` };
}

/** Opens the sites file in the system's editor; the message says why not (empty when it opened). */
export async function openSitesFile(): Promise<string> {
  const r = await window.studio.request('project.sites.open', {});
  return r.ok ? r.result.message : `${NOT_REACHED}: ${r.error.message}`;
}

/** F-848: starts a run of a case on a site (the action site.run_case of src/shared/sites.ts; never rejects). */
export async function runOnSite(params: {
  readonly case: string;
  readonly site: string;
  readonly priority?: number;
  readonly threads?: number;
  readonly mem_mb?: number;
  readonly set?: readonly string[];
}): Promise<RunActionResult> {
  return dispatchRun(SITE_RUN_CASE, params);
}
