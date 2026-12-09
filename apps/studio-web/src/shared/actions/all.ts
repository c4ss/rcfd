// Every action of the Studio in one discriminated union, by `kind`:
//
//   service  a service method of the allow-list (registry.ts), dispatched through the renderer's Dispatcher
//   run      run control of an open project (runs.ts), dispatched by the main process (src/main/project/control.ts)
//   case     a case-file operation (src/shared/case.ts), run by the case editor
//   studio   a view, the project folder, Claude Code or a preference (src/shared/commands/studio.ts)
//
// One list, one lookup; the palette (src/shared/commands/palette.ts) and the renderer's one executor
// (src/renderer/commands/run.ts) switch on `kind`.
import { ACTIONS, type RegisteredAction } from './registry.js';
import { RUN_ACTIONS, type RegisteredRunAction } from './runs.js';
import { CASE_ACTIONS, type CaseAction } from '../case.js';
import { STUDIO_COMMANDS, type StudioCommand } from '../commands/studio.js';

export type Action = RegisteredAction | RegisteredRunAction | CaseAction | StudioCommand;
export type ActionKind = Action['kind'];

export const ALL_ACTIONS: readonly Action[] = [...STUDIO_COMMANDS, ...RUN_ACTIONS, ...CASE_ACTIONS, ...ACTIONS];

const BY_ID = new Map<string, Action>(ALL_ACTIONS.map((a) => [a.id, a]));

/** The action of `id`, when it is of `kind`. */
export function findAction<K extends ActionKind>(id: string, kind: K): Extract<Action, { kind: K }> | undefined {
  const a = BY_ID.get(id);
  return a && isKind(a, kind) ? a : undefined;
}

const isKind = <K extends ActionKind>(a: Action, kind: K): a is Extract<Action, { kind: K }> => a.kind === kind;
