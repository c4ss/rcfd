// F-1370 (ADR 1460): which project states the window must draw at once.
//
// The run list is read again every second, and each reading is a new state that draws the whole window: 17 to 36 ms in
// one piece on a hosted machine, which held up the answer to a run control that came meanwhile. A state that brings
// nothing a person has just asked for is drawn as a React transition (in slices, and overtaken by one that is urgent).
import type { ProjectState } from '../../shared/project.js';

/** What a person waits for: the project that is open or opening, a failure, the engine, the newest run request. */
const asked = (s: ProjectState): string =>
  JSON.stringify([s.project?.folder ?? null, s.project?.runRequests?.[0]?.seq ?? null, s.opening, s.failure, s.engine]);

/** Whether `next` is drawn at once; false: in the background. */
export function isUrgent(last: ProjectState | null, next: ProjectState): boolean {
  return last === null || asked(last) !== asked(next);
}
