// F-1369 (ADR 1456), row S1: a run or a session that the engine marks `diverged: true` in a list reads "failed, diverged";
// every other row reads as before.
import { expect, test } from '@playwright/test';
import { runEntry } from '../../src/main/project/runs.js';
import { endWord, runChoice } from '../../src/shared/ends.js';

const row = { id: 'r', case: 'cases/a.toml', created: 't', state: 'failed', step: 10, time: 0.5, metrics: {} };

test('S1 the run entry has the member only when the engine says true', () => {
  expect(runEntry({ ...row, diverged: true })).toEqual({ ...row, diverged: true });
  for (const other of [row, { ...row, diverged: false }, { ...row, diverged: 'true' }]) expect('diverged' in runEntry(other)).toBe(false);
});

test('S1 the words of the lists', () => {
  expect(endWord({ state: 'failed', diverged: true })).toBe('failed, diverged');
  expect(runChoice(runEntry({ ...row, diverged: true }))).toBe('cases/a.toml · failed, diverged · step 10');
  expect(runChoice(runEntry(row))).toBe('cases/a.toml · failed · step 10');
  for (const state of ['defined', 'ready', 'queued', 'running', 'paused', 'finished', 'stopped', 'failed', 'cancelled']) {
    expect(endWord({ state })).toBe(state);
    expect(runChoice({ ...row, state, step: 0 })).toBe(`cases/a.toml · ${state}`);
  }
});
