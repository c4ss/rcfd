// Unit tests of the home's watch of a folder that is not a project yet: it says what the folder holds, opens it once its
// project file appears, and stops on dismiss.
import { expect, test } from '@playwright/test';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { ProjectTool } from '../../src/shared/project.js';
import { countEntries, PROJECT_FILE, ProjectHome, type RecentLike } from '../../src/main/project/home.js';
import { StartFailure, type ProjectServerLike } from '../../src/main/project/server.js';
import type { StoredRecent } from '../../src/main/project/recent.js';
import { until } from '../support/fake-service.js';


// ---- a folder that is not a project yet

class Server implements ProjectServerLike {
  readonly info = { name: 'rcfd', version: '0.0.0-test' };
  exited = false;
  async call(tool: ProjectTool): Promise<unknown> {
    switch (tool) {
      case 'project_info':
        return {
          name: 'made elsewhere',
          root: '/f',
          schema_version: 1,
          created: '2026-11-16T10:00:00Z',
          solver_version_created: 'rcfd 0.1.0',
          migrated_from: null,
          counts: { cases: 0, meshes: 0, designs: 0, notes: 0, runs: 0, skipped_runs: 0 },
          runs_by_state: {},
          issues: [],
          issues_total: 0,
        };
      case 'list_runs':
        return { runs: [], total: 0, next_offset: null, skipped: [] };
      case 'list_meshes':
        return { meshes: [], total: 0, next_offset: null, unread: [] };
      case 'read_feed':
        return { cursor: 0, entries: [], total: 0 };
      default:
        return {};
    }
  }
  onExit(): void {}
  async close(): Promise<void> {
    this.exited = true;
  }
}

const memoryRecent = (): RecentLike & { list: StoredRecent[] } => {
  const r = {
    list: [] as StoredRecent[],
    load: async () => r.list,
    save: async (l: readonly StoredRecent[]) => {
      r.list = [...l];
    },
  };
  return r;
};

test.describe('the home and a folder that is not a project (nothing written)', () => {
  test('an empty folder: the failure says so; once a project file appears the home opens the folder by itself', async () => {
    const dir = await mkdtemp(path.join(tmpdir(), 'rcfd-first-'));
    try {
      const empty = path.join(dir, 'empty');
      await mkdir(empty);
      const home = new ProjectHome({
        engine: { configured: true, path: '/e/rcfd-mcp', from: 'RCFD_STUDIO_MCP' },
        recent: memoryRecent(),
        pickFolder: async () => empty,
        startServer: async (_e, f) => {
          if (!existsSync(path.join(f, PROJECT_FILE))) throw new StartFailure('not_a_project', 'no', 'error: --project: not an rcfd project folder');
          return new Server();
        },
        listFiles: async () => ({ names: [], total: 0 }),
        pollMs: 50,
        firstWatchMs: 50,
      });
      await home.init();
      await home.pick();
      expect(home.state.failure).toMatchObject({ kind: 'not_a_project', folder: empty, folderState: { entries: 0, watching: true } });
      expect(home.state.project).toBeNull();
      // the test stands in for the command the engine does not have yet: the project file appears
      await writeFile(path.join(empty, PROJECT_FILE), '{}\n');
      await until(async () => (home.state.project?.folder === empty ? true : null), 5000, 'the folder to open by itself');
      expect(home.state.failure).toBeNull();
      await home.shutdown();
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });

  test('a folder with files counts them; dismiss stops the watch; a project file the engine refuses is not watched', async () => {
    const dir = await mkdtemp(path.join(tmpdir(), 'rcfd-first-'));
    try {
      const some = path.join(dir, 'some');
      await mkdir(some);
      await writeFile(path.join(some, 'a.txt'), 'a');
      await writeFile(path.join(some, 'b.txt'), 'b');
      const broken = path.join(dir, 'broken');
      await mkdir(broken);
      await writeFile(path.join(broken, PROJECT_FILE), 'not json');
      let pick = some;
      let starts = 0;
      const home = new ProjectHome({
        engine: { configured: true, path: '/e/rcfd-mcp', from: 'RCFD_STUDIO_MCP' },
        recent: memoryRecent(),
        pickFolder: async () => pick,
        startServer: async () => {
          starts++;
          throw new StartFailure('not_a_project', 'no', 'error: not an rcfd project folder');
        },
        listFiles: async () => ({ names: [], total: 0 }),
        firstWatchMs: 30,
      });
      await home.init();
      await home.pick();
      expect(home.state.failure?.folderState).toEqual({ entries: 2, watching: true });
      home.dismiss();
      await writeFile(path.join(some, PROJECT_FILE), '{}');
      await new Promise((r) => setTimeout(r, 200));
      expect(starts).toBe(1);
      expect(home.state.failure).toBeNull();
      pick = broken;
      await home.pick();
      expect(home.state.failure?.folderState).toEqual({ entries: 1, watching: false });
      await new Promise((r) => setTimeout(r, 150));
      expect(starts).toBe(2);
      expect(await countEntries(path.join(dir, 'no-such'))).toBeNull();
      await home.shutdown();
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  });
});
