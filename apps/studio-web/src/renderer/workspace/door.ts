// The run workspace's one door to a runner run's histories (F-810, src/shared/run.ts): the only renderer code
// that asks the run part of window.studio (tests/unit/doors-static.spec.ts). Every answer is the port's `{ok, result}` or `{ok: false, error}`.
//
// The run port is a main-process read through the open project's read-only project server (`read_residuals`,
// `read_project_file`), not a service method of SERVICE_METHODS, so it has no entry in the action registry (G16;
// reported with F-810, as F-805 and F-812 report theirs).
import type { BudgetKey, BudgetsOutcome, PageRect, RunComparison, RunLog, RunnerBudgets, RunReply, RunSeries, RunValuesAt, SavedPng } from '../../shared/run.js';



/** The residual and monitor series of a run of the open project. */
export function runSeries(run: string): Promise<RunReply<RunSeries>> {
  return window.studio.request('run.series', { run });
}

/** The value of each series of a run at one step. */
export function runValuesAt(run: string, step: number): Promise<RunReply<RunValuesAt>> {
  return window.studio.request('run.at', { run, step });
}

/** F-815: the engine's compare_runs of the baseline run and the compared run. */
export function runComparison(run: string, other: string): Promise<RunReply<RunComparison>> {
  return window.studio.request('run.compare', { run, other });
}

// ---- F-837 (the same port; the run list and the field view reach it through here)

/** The end of a run's log.txt, its last events (warnings named) and whether its report.html is there. */
export function runLog(run: string): Promise<RunReply<RunLog>> {
  return window.studio.request('run.log', { run });
}

/** Opens the run's output/report.html in the system's program for HTML. */
export function openRunReport(run: string): Promise<RunReply<{ readonly path: string }>> {
  return window.studio.request('run.openReport', { run });
}

/** The runner's budgets of the open project. */
export function runnerBudgets(): Promise<RunReply<RunnerBudgets>> {
  return window.studio.request('run.budgets', {});
}

/** The runner sets (number) or clears (null) budgets, if the file still has `base`; `replace`: every key, over an unreadable file. */
export function setRunnerBudgets(values: Readonly<Partial<Record<BudgetKey, number | null>>>, base: string | null, replace = false): Promise<RunReply<BudgetsOutcome>> {
  return window.studio.request('run.setBudgets', { values, base, replace });
}

/** Sets the keys of this window's last budgets write back to their values before it. */
export function undoRunnerBudgets(force: boolean): Promise<RunReply<BudgetsOutcome>> {
  return window.studio.request('run.undoBudgets', { force });
}

/** Saves a picture of a rectangle of the page as a PNG the user names. */
export function savePagePng(rect: PageRect, name: string): Promise<RunReply<SavedPng>> {
  return window.studio.request('run.savePng', { rect, name });
}
