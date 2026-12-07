// The renderer's one door to provenance (F-828, src/shared/provenance.ts): the only renderer
// code that asks the provenance part of window.studio (tests/unit/doors-static.spec.ts). Every
// answer is the bridge's own `{ok, result}` or `{ok: false, error}`.
//
// The port is a main-process read through the open project's read-only project server (`read_project_file` of
// runs/<id>/run.json, its case.snapshot and the case file), not a service method, so it has no entry in the action
// registry (G16; reported with F-828, as F-805, F-810 and F-812 report theirs). The engine version of the attached
// service comes from the registry's `service.info` action (../actions), logged like every other read.
import type { ProvenanceReply, RunProvenance } from '../../shared/provenance.js';
import { dispatch } from '../actions/index.js';



/** The provenance of a run of the open project, read again on every call (a run's record never changes; its checks do). */
export function runProvenance(run: string): Promise<ProvenanceReply<RunProvenance>> {
  return window.studio.request('provenance.run', { run });
}

/** Puts text on the clipboard through the main process. */
export function copyText(text: string): Promise<ProvenanceReply<{ readonly chars: number }>> {
  return window.studio.request('provenance.copy', { text });
}

let serviceEngine: Promise<{ name: string; version: string } | null> | null = null;

/**
 * The name and version of the solver service the Studio is attached to (`service.info`), once per page; null when no
 * service answers. Asked only when a provenance is opened.
 */
export function attachedEngine(): Promise<{ name: string; version: string } | null> {
  serviceEngine ??= dispatch('service.info', {}, { undo: false }).then((r) => {
    if (!r.ok) {
      serviceEngine = null; // asked again at the next opening: the service may come up
      return null;
    }
    const o = r.result as { name?: unknown; version?: unknown };
    return typeof o.name === 'string' && typeof o.version === 'string' ? { name: o.name, version: o.version } : null;
  });
  return serviceEngine;
}
