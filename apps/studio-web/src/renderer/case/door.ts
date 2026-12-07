// The case editor's one door to the main process (F-812): the only renderer code that asks the case part of window.studio.
// The case files are not reached through the action dispatcher (src/renderer/actions, F-827): opening, saving and making
// cases combine the engine's project-server tools with service methods in the main process (src/shared/case.ts), and the
// registry holds one service method per action. The session actions of the editor (session.create, session.close and the
// settings) do go through the dispatcher.
import type { CaseBridge } from '../../shared/case.js';

/** The case part's operations; every one resolves with a reply, never throws. */
export const caseDoor: CaseBridge = {
  state: () => window.studio.request('case.state', {}),
  sources: () => window.studio.request('case.sources', {}),
  prepare: (path) => window.studio.request('case.prepare', { path }),
  attach: (session, path, hash) => window.studio.request('case.attach', { session, path, hash }),
  status: (session) => window.studio.request('case.status', { session }),
  conflict: (session) => window.studio.request('case.conflict', { session }),
  save: (session, onto, options) => window.studio.request('case.save', { session, onto }, options),
  create: (name, source) => window.studio.request('case.create', { name, source }),
  duplicate: (path, name) => window.studio.request('case.duplicate', { path, name }),
  check: (path, options) => window.studio.request('case.check', { path }, options),
  forget: (session) => window.studio.request('case.forget', { session }),
  pickFile: () => window.studio.request('case.pickFile', {}),
  attachFile: (session, file) => window.studio.request('case.attachFile', { session, path: file }),
};
