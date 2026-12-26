// F-1239 (ADR 1551): a run folder that the Studio read while it was still being copied is read again when its files are
// whole, though the feed tells nothing of it; a run that stays broken is not read without end. The session runs on a
// real folder; the server stands in for the engine and answers `list_runs` from the files, as rcfd_project does.
import { expect, test } from '@playwright/test';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { ProjectTool } from '../../src/shared/project.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { ProjectSession } from '../../src/main/project/session.js';
import { until } from '../support/fake-service.js';

const ID = 'r-20261225T120000-f123';
const RUN = JSON.stringify({ id: ID, case: 'cases/a.toml', created: '2026-12-25T12:00:00Z' });
const STATUS = JSON.stringify({ state: 'finished', step: 5 });

/** The engine's part: the runs from their files, the unreadable ones in `skipped`; a feed that never has news. */
class FolderServer implements ProjectServerLike {
  readonly info = { name: 'rcfd', version: '0.0.0-test' };
  exited = false;
  lists = 0;
  feeds = 0;
  constructor(readonly folder: string) {}
  onExit(): void {}
  async close(): Promise<void> {
    this.exited = true;
  }
  async call(tool: ProjectTool): Promise<unknown> {
    if (tool === 'read_feed') {
      this.feeds++;
      return { entries: [], cursor: 0, next: null, dropped: 0 };
    }
    if (tool !== 'list_runs') return {};
    this.lists++;
    const runs: unknown[] = [];
    const skipped: unknown[] = [];
    for (const id of readdirSync(path.join(this.folder, 'runs'))) {
      const read = (f: string) => JSON.parse(readFileSync(path.join(this.folder, 'runs', id, f), 'utf8')) as Record<string, unknown>;
      try {
        runs.push({ ...read('run.json'), ...read('status.json') });
      } catch (e) {
        skipped.push({ path: `runs/${id}`, message: String(e) });
      }
    }
    return { runs, total: runs.length, offset: 0, next_offset: null, skipped, skipped_total: skipped.length };
  }
}

let folder = '';
let server: FolderServer;
let session: ProjectSession;
const file = (name: string) => path.join(folder, 'runs', ID, name);

test.beforeEach(async () => {
  folder = await mkdtemp(path.join(tmpdir(), 'rcfd-run-copied-'));
  mkdirSync(path.join(folder, 'runs', ID), { recursive: true });
});
test.afterEach(async () => {
  await session.close();
  await rm(folder, { recursive: true, force: true });
});

async function open(): Promise<void> {
  server = new FolderServer(folder);
  session = await ProjectSession.open(folder, '/e/rcfd-mcp', { startServer: async () => server, listFiles: async () => ({ names: [], total: 0 }), now: () => '', pollMs: 20 }, () => undefined);
  expect(session.view.skippedRuns.map((s) => s.path)).toEqual([`runs/${ID}`]);
}

/** `n` more readings of the feed. */
const feeds = async (n: number) => {
  const to = server.feeds + n;
  await until(async () => (server.feeds >= to ? true : null), 10_000, `${n} readings of the feed`);
};

test('C1a: run.json was empty when the run was read; written whole, the run is listed', async () => {
  writeFileSync(file('status.json'), STATUS);
  writeFileSync(file('run.json'), '');
  await open();
  await feeds(5);
  writeFileSync(file('run.json'), RUN);
  await until(async () => (session.view.runs.items.length === 1 ? true : null), 5000, 'the run in the list');
  expect(session.view.runs.items[0]!.id).toBe(ID);
  expect(session.view.skippedRuns).toEqual([]);
});

test('C1b: status.json was not there yet when the run was read', async () => {
  writeFileSync(file('run.json'), RUN);
  await open();
  await feeds(5);
  writeFileSync(file('status.json'), STATUS);
  await until(async () => (session.view.runs.items.length === 1 ? true : null), 5000, 'the run in the list');
  expect(session.view.skippedRuns).toEqual([]);
});

test('C2: a run that stays broken: the lists are read at most twice more in 30 readings of the feed', async () => {
  writeFileSync(file('run.json'), '{');
  await open();
  const before = server.lists;
  await feeds(30);
  console.log(`C2: ${server.lists - before} more readings of the lists`);
  expect(server.lists - before).toBeLessThanOrEqual(2);
  expect(session.view.skippedRuns).toHaveLength(1);
});
