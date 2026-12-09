// The one way between the page and the main process: a MessagePort the main process
// hands the preload script after each load of an app page. Every request is `{ id, op, args }` with `op` one of the
// names of `Ops`; the main process checks it (src/main/port.ts and the check of each part) and answers with a `Reply`.
// The main process also pushes the service's state and events, the project's state and close requests. Shared by all
// three processes, so it uses neither Node nor DOM types.
import type { CaseBinding, CaseDoorState, CaseRequest, CaseSources, CaseStatus, ConflictView, CreatedCase, FileCheck, PreparedCase, SaveOutcome } from './case.js';
import type { DataRequest, DataWireResult } from './data.js';
import type { ClaudeCodeOutcome, ClaudeCodeStatus, PickResult, ProjectRequest, ProjectState, RunActionResult, TrashOutcome } from './project.js';
import type { ProvenanceRequest, RunProvenance } from './provenance.js';
import type { BudgetsOutcome, RunComparison, RunLog, RunnerBudgets, RunRequest, RunSeries, RunValuesAt, SavedPng } from './run.js';
import type { RunnerPlan } from './runner-lifetime.js';
import type { ServiceEventBatch, ServiceState, PortRequest as ServiceRequest } from './service.js';
import type { SiteCheckResult, SitesState } from './sites.js';
import type { ThemeSetting, ThemeState } from './theme.js';

/** The one IPC channel main uses to hand the preload script the port (main -> renderer only). */
export const PORT_CHANNEL = 'studio.port';

/** What `app.info` returns: the shell's identity and the versions it runs on. */
export interface AppInfo {
  readonly name: string;
  readonly version: string;
  readonly electron: string;
  readonly chromium: string;
  readonly node: string;
  readonly platform: string;
  readonly arch: string;
  /** True when started from a packaged copy (not `electron .`). */
  readonly packaged: boolean;
}

/** The setting "Keep the runner going after the Studio closes", and the --keep-runner switch. */
export interface KeepRunnerState {
  readonly setting: boolean;
  readonly switch: boolean;
}

/**
 * The answers to a close request.: `stop-runs` and `keep-runs` close as `close` does,
 * and say what to do with the active runs of a runner the Studio owns (src/shared/runner-lifetime.ts); `close` keeps
 * such a runner (the page did not ask about it) and shuts down one with no active run.
 */
export const CLOSE_ANSWERS = ['asking', 'close', 'cancel', 'stop-runs', 'keep-runs'] as const;
export type CloseAnswer = (typeof CLOSE_ANSWERS)[number];

/** The requests of the shell itself (src/main/index.ts). */
export type AppRequest =
  | { readonly op: 'info'; readonly id: number }
  | { readonly op: 'ready'; readonly id: number }
  | { readonly op: 'closeAnswer'; readonly id: number; readonly request: number; readonly answer: CloseAnswer }
  | { readonly op: 'keepRunner'; readonly id: number }
  | { readonly op: 'setKeepRunner'; readonly id: number; readonly keep: boolean }
  | { readonly op: 'theme'; readonly id: number }
  | { readonly op: 'setTheme'; readonly id: number; readonly setting: ThemeSetting };

/** Any failure: the codes of the part that answered (a string) or of the engine (a number), and the reason in words. */
export interface StudioError {
  readonly code: string | number;
  readonly message: string;
  readonly data?: unknown;
}

export type Reply<T = unknown> = { readonly ok: true; readonly result: T } | { readonly ok: false; readonly error: StudioError };

/** The arguments of one operation of a part: its request without `op` and `id` (and without `what`, which is in the name). */
type A<R extends { readonly op: string }, K extends R['op']> = NonEmpty<Omit<Extract<R, { readonly op: K }>, 'op' | 'id'>>;
type W<R extends { readonly op: string }, K extends R['op']> = NonEmpty<Omit<Extract<R, { readonly op: K }>, 'op' | 'id' | 'what'>>;
/** The arguments of an operation that takes none: `{}`, which nothing else fits. */
type NoArgs = Readonly<Record<string, never>>;
type NonEmpty<T> = [keyof T] extends [never] ? NoArgs : T;
type D<K extends DataWireResult['kind']> = Extract<DataWireResult, { readonly kind: K }>;

/** Every operation: its arguments and its result. `a.b.c` is part `a`, operation `b` with `what` `c`. */
interface Ops {
  'app.info': [A<AppRequest, 'info'>, AppInfo];
  'app.ready': [A<AppRequest, 'ready'>, null];
  'app.closeAnswer': [A<AppRequest, 'closeAnswer'>, null];
  'app.keepRunner': [A<AppRequest, 'keepRunner'>, KeepRunnerState];
  'app.setKeepRunner': [A<AppRequest, 'setKeepRunner'>, KeepRunnerState];
  'app.theme': [A<AppRequest, 'theme'>, ThemeState];
  'app.setTheme': [A<AppRequest, 'setTheme'>, ThemeState];

  'service.call': [A<ServiceRequest, 'call'>, unknown];
  'service.state': [A<ServiceRequest, 'state'>, ServiceState];
  'service.subscribe': [A<ServiceRequest, 'subscribe'>, number];
  'service.unsubscribe': [A<ServiceRequest, 'unsubscribe'>, null];

  'project.state': [A<ProjectRequest, 'state'>, ProjectState];
  'project.pick': [A<ProjectRequest, 'pick'>, PickResult];
  'project.open': [A<ProjectRequest, 'open'>, null];
  'project.forget': [A<ProjectRequest, 'forget'>, null];
  'project.close': [A<ProjectRequest, 'close'>, null];
  'project.runnerPlan': [A<ProjectRequest, 'runnerPlan'>, RunnerPlan];
  'project.refresh': [A<ProjectRequest, 'refresh'>, null];
  'project.dismiss': [A<ProjectRequest, 'dismiss'>, null];
  'project.create': [A<ProjectRequest, 'create'>, PickResult];
  'project.cancel': [A<ProjectRequest, 'cancel'>, { readonly cancelled: boolean }];
  'project.action': [A<ProjectRequest, 'action'>, RunActionResult];
  'project.trash': [A<ProjectRequest, 'trash'>, TrashOutcome];
  'project.sites.list': [W<ProjectRequest, 'sites'>, SitesState];
  'project.sites.check': [W<ProjectRequest, 'sites'> & { readonly name: string }, SiteCheckResult];
  'project.sites.confirm': [W<ProjectRequest, 'sites'> & { readonly name: string }, SiteCheckResult];
  'project.sites.open': [W<ProjectRequest, 'sites'>, { readonly message: string }];
  'project.claudeCode.status': [W<ProjectRequest, 'claudeCode'>, ClaudeCodeStatus];
  'project.claudeCode.register': [W<ProjectRequest, 'claudeCode'>, ClaudeCodeStatus];
  'project.claudeCode.copy': [W<ProjectRequest, 'claudeCode'>, ClaudeCodeStatus];
  'project.claudeCode.open': [W<ProjectRequest, 'claudeCode'>, ClaudeCodeOutcome];

  'data.open': [A<DataRequest, 'open'>, D<'open'>];
  'data.field': [A<DataRequest, 'field'>, D<'field'>];
  'data.surface': [A<DataRequest, 'surface'>, D<'surface'>];
  'data.surfaceField': [A<DataRequest, 'surfaceField'>, D<'surfaceField'>];
  'data.patchSurface': [A<DataRequest, 'patchSurface'>, D<'patchSurface'>];
  'data.difference': [A<DataRequest, 'difference'>, D<'difference'>];
  'data.derive': [A<DataRequest, 'derive'>, D<'derive'>];
  'data.cancel': [A<DataRequest, 'cancel'>, D<'cancel'>];

  'case.state': [A<CaseRequest, 'state'>, CaseDoorState];
  'case.sources': [A<CaseRequest, 'sources'>, CaseSources];
  'case.prepare': [A<CaseRequest, 'prepare'>, PreparedCase];
  'case.attach': [A<CaseRequest, 'attach'>, CaseBinding];
  'case.status': [A<CaseRequest, 'status'>, CaseStatus];
  'case.conflict': [A<CaseRequest, 'conflict'>, ConflictView];
  'case.save': [A<CaseRequest, 'save'>, SaveOutcome];
  'case.create': [A<CaseRequest, 'create'>, CreatedCase];
  'case.duplicate': [A<CaseRequest, 'duplicate'>, CreatedCase];
  'case.check': [A<CaseRequest, 'check'>, FileCheck];
  'case.forget': [A<CaseRequest, 'forget'>, null];
  'case.pickFile': [A<CaseRequest, 'pickFile'>, { readonly file: string } | null];
  'case.attachFile': [A<CaseRequest, 'attachFile'>, CaseBinding];
  'case.cancel': [A<CaseRequest, 'cancel'>, { readonly cancelled: boolean }];

  'run.series': [A<RunRequest, 'series'>, RunSeries];
  'run.at': [A<RunRequest, 'at'>, RunValuesAt];
  'run.compare': [A<RunRequest, 'compare'>, RunComparison];
  'run.log': [A<RunRequest, 'log'>, RunLog];
  'run.openReport': [A<RunRequest, 'openReport'>, { readonly path: string }];
  'run.budgets': [A<RunRequest, 'budgets'>, RunnerBudgets];
  'run.setBudgets': [A<RunRequest, 'setBudgets'>, BudgetsOutcome];
  'run.undoBudgets': [A<RunRequest, 'undoBudgets'>, BudgetsOutcome];
  'run.savePng': [A<RunRequest, 'savePng'>, SavedPng];

  'provenance.run': [A<ProvenanceRequest, 'run'>, RunProvenance];
  'provenance.copy': [A<ProvenanceRequest, 'copy'>, { readonly chars: number }];
}

export type Op = keyof Ops;
export type Args<K extends Op> = Ops[K][0];
export type Result<K extends Op> = Ops[K][1];

/** Preload -> main: one request. */
export type Request = { [K in Op]: { readonly id: number; readonly op: K; readonly args: Args<K> } }[Op];

/** Main -> page, unasked. */
export type Push =
  | { readonly kind: 'service.state'; readonly state: ServiceState }
  | ({ readonly kind: 'service.events' } & ServiceEventBatch)
  | { readonly kind: 'project.state'; readonly state: ProjectState }
  /** The window is about to close; the page answers with app.closeAnswer and this number. */
  | { readonly kind: 'close'; readonly request: number };

/** Main -> preload. */
export type PortMessage = { readonly type: 'reply'; readonly id: number; readonly reply: Reply } | { readonly type: 'push'; readonly push: Push };

export interface RequestOptions {
  /**
   * Called at once with the function that cancels this request (pick, open and create of a project, save
   * and check of a case). An AbortSignal cannot cross contextBridge; functions cross as proxies.
   */
  readonly onCancel?: (cancel: () => void) => void;
}

/** What the preload script puts on `window.studio`. Every request is checked again in main. */
export interface StudioBridge {
  request<K extends Op>(op: K, args: Args<K>, options?: RequestOptions): Promise<Reply<Result<K>>>;
  /** Calls `listener` with every push from now on; returns the number that stops it (offPush). */
  onPush(listener: (push: Push) => void): number;
  offPush(id: number): void;
}
