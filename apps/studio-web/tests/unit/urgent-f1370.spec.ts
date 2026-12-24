// F-1370 (ADR 1460): the rule that says which project state the window draws at once and which in the background
// (src/renderer/project/urgent.ts), and that ProjectHome follows it. That a background state does not hold up an answer
// is a matter of time and was measured (the ADR); this checks what decides it.
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { isUrgent } from '../../src/renderer/project/urgent.js';
import type { ProjectState } from '../../src/shared/project.js';
import { appRoot } from '../support/rcfd.js';

const state = (over: object = {}, project: object | null = {}): ProjectState =>
  ({
    engine: { configured: true, path: '/bin/rcfd-mcp' },
    recent: [],
    opening: null,
    failure: null,
    project: project && { folder: '/p', runs: { items: [], total: 0, error: null }, runRequests: [{ seq: 3, settled: false }], ...project },
    ...over,
  }) as unknown as ProjectState;

test('at once: the first state, and what a person has just asked for', () => {
  expect(isUrgent(null, state())).toBe(true);
  expect(isUrgent(state(), state({}, { runRequests: [{ seq: 4 }, { seq: 3 }] })), 'the answer to a run control').toBe(true);
  expect(isUrgent(state({}, { runRequests: [] }), state()), 'the first answer').toBe(true);
  expect(isUrgent(state(), state({ opening: '/q' })), 'an opening').toBe(true);
  expect(isUrgent(state({ opening: '/q' }), state({}, { folder: '/q' })), 'another project').toBe(true);
  expect(isUrgent(state(), state({}, null)), 'the project closed').toBe(true);
  expect(isUrgent(state(), state({ failure: { kind: 'engine', folder: '/q', message: 'm', detail: null } })), 'a failure').toBe(true);
  expect(isUrgent(state(), state({ engine: { configured: false, reason: 'r' } })), 'the engine').toBe(true);
});

test('in the background: the lists read again, and what became of a request already shown', () => {
  expect(isUrgent(state(), state())).toBe(false);
  expect(isUrgent(state(), state({}, { runs: { items: [{ id: 'r-1' }], total: 1, error: null } }))).toBe(false);
  expect(isUrgent(state(), state({}, { runRequests: [{ seq: 3, settled: true }] }))).toBe(false);
});

test('the window draws by this rule', () => {
  const home = readFileSync(path.join(appRoot, 'src', 'renderer', 'project', 'ProjectHome.tsx'), 'utf8').replace(/\r\n/g, '\n');
  expect(home).toContain('const urgent = isUrgent(last, s);');
  expect(home).toContain('if (urgent) queueMicrotask(() => flushSync(() => setState(s)));\n      else startTransition(() => setState(s));');
});
