// F-1677 (ADR 1761), check C1: the engine's warning that the project's run service calculates with another build of rcfd
// is in the request the page shows, for a start of a run and for the start of the runner; without one nothing is added.
import { expect, test } from '@playwright/test';
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { ensureRunnerCli, RunControl } from '../../src/main/project/control.js';
import type { ProjectServerLike } from '../../src/main/project/server.js';
import { requestWords } from '../../src/renderer/runs/control-model.js';
import type { ProjectView } from '../../src/shared/project.js';

const WARNING = 'the run service of this project calculates with another rcfd than these tools: /old/rcfd, not /new/rcfd';
const listing = <T>(items: readonly T[]) => ({ items, total: items.length, error: null });
const VIEW = { cases: listing([{ path: 'cases/a.toml', runs: 0, meshes: [], unread: null }]), runs: listing([]) } as unknown as ProjectView;

const control = (service: object | undefined, ensured: { ok: true; warning?: string }) =>
  new RunControl('/p', {
    startControlServer: async () =>
      ({
        info: { name: 'rcfd', version: 'test' },
        exited: false,
        call: async () => ({ run: 'r-1', state: 'queued', ...(service ? { service } : {}) }),
        onExit() {},
        async close() {},
      }) as unknown as ProjectServerLike,
    ensureRunner: async () => ensured,
    now: () => '2026-12-31T12:00:00.000Z',
  });

test('the warning of start_run and of ensure is shown with the request', async () => {
  const rc = control({ running: true, same_build: false, warning: WARNING }, { ok: true, warning: WARNING });
  const start = await rc.dispatch('project.run_case', { case: 'cases/a.toml' }, VIEW);
  const runner = await rc.dispatch('project.start_runner', {}, VIEW);
  for (const r of [start, runner]) {
    expect(r.ok).toBe(true);
    expect(r.request!.serviceWarning).toBe(WARNING);
    expect(requestWords(r.request!)).toContain(`Warning: ${WARNING}.`);
  }
});

test('without a warning the request is that of before', async () => {
  const rc = control(undefined, { ok: true });
  for (const r of [await rc.dispatch('project.run_case', { case: 'cases/a.toml' }, VIEW), await rc.dispatch('project.start_runner', {}, VIEW)]) {
    expect(r.ok).toBe(true);
    expect('serviceWarning' in r.request!).toBe(false);
    expect(requestWords(r.request!)).not.toContain('Warning');
  }
});

test('ensure: a warning on standard error with exit code 0 is read', async () => {
  test.skip(process.platform === 'win32', 'ADR 1761 amendment 5: the stand-in for rcfd-runner is a shell script, which Windows does not start');
  const dir = mkdtempSync(path.join(tmpdir(), 'rcfd-f1677-'));
  try {
    const exe = path.join(dir, 'rcfd-runner');
    writeFileSync(exe, `#!/bin/sh\necho "rcfd-runner: warning: ${WARNING}" >&2\n`);
    chmodSync(exe, 0o755);
    expect(await ensureRunnerCli(exe, dir)).toEqual({ ok: true, warning: WARNING });
    writeFileSync(exe, '#!/bin/sh\nexit 0\n');
    expect(await ensureRunnerCli(exe, dir)).toEqual({ ok: true });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
