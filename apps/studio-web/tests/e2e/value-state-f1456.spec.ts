// F-1456 (ADR 1595), V9: a window says when the run whose values it shows is not at the end that its case asked for. The
// packaged Studio and the packaged engine, driven from the command line: a run at its iteration limit, one that still
// computes with its curves beside it, the same one cancelled, and one that met its own stopping rule, which has no line.
import { expect, test, type Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { launchStudio, packagedBin, type Studio } from '../support/studio.js';
import { emptyProject, mcpPids, scratch, stubDialog } from '../support/project.js';
import { killIfRcfd, killPid } from '../support/rcfd.js';
import { endProjectRunner } from '../support/runner.js';
import { until } from '../support/fake-service.js';
import { snapshotDirs } from '../support/rts-decode.js';
import { FLOW_CASE, writeWing } from '../support/wing-f1421.js';
import { engineFile } from '../../scripts/installer-config.mjs';

const bin = packagedBin();
test.skip(!existsSync(path.join(bin, engineFile('rcfd-mcp'))), `out/packaged has no engine (${bin}): packaged with --no-engine`);

const ENGINE_VARS = ['RCFD_BIN', 'RCFD_MCP_BIN', 'RCFD_RUNNER_BIN'] as const;

/** The lines of the page: the state of each run that has one. */
const marks = (page: Page) => page.evaluate(() => Object.fromEntries([...document.querySelectorAll<HTMLElement>('.sc-worth li')].map((e) => [e.dataset['run']!, e.dataset['state']!])));

test('V9: a window marks the run whose values are not at the end its case asked for', async () => {
  test.setTimeout(300_000);
  const saved = ENGINE_VARS.map((k) => [k, process.env[k]] as const);
  for (const k of ENGINE_VARS) delete process.env[k];
  const dir = await scratch('value-state-f1456');
  const project = await emptyProject(dir, 'Wing');
  const userData = path.join(dir, 'user-data');
  let studio: Studio | undefined;
  try {
    writeWing(project);
    const flow = readFileSync(path.join(project, FLOW_CASE), 'utf8');
    const inTime = flow.replace('algorithm = "simplec"', 'algorithm = "piso"').replace('max_iterations = 40', 'dt = 0.01\nend_time = 1000000').replace('store_interval = 20', 'store_interval = 50');
    writeFileSync(path.join(project, 'cases/wing-live.toml'), inTime);
    const engine = (name: string, args: string[]) => execFileSync(path.join(bin, engineFile(name)), args, { cwd: project, encoding: 'utf8', windowsHide: true, timeout: 120_000, stdio: ['ignore', 'pipe', 'inherit'] }).trim();
    // the service inherits a pipe that this command is read through (ADR 0146), so it is started without one
    const start = (file: string, ...more: string[]) => {
      const run = engine('rcfd-runner', ['start', file, ...more, '--no-runner', '--project', project]);
      execFileSync(path.join(bin, engineFile('rcfd-runner')), ['ensure', '--quiet', '--project', project], { cwd: project, windowsHide: true, timeout: 120_000, stdio: 'ignore' });
      return run;
    };
    const status = (run: string) => {
      try {
        return (JSON.parse(readFileSync(path.join(project, 'runs', run, 'status.json'), 'utf8')) as { state: string }).state;
      } catch {
        return '';
      }
    };
    studio = await launchStudio({}, [`--user-data-dir=${userData}`]);
    await stubDialog(studio.app, project);
    await studio.page.getByRole('button', { name: 'Open project folder…' }).click();
    await expect(studio.page.getByRole('heading', { level: 1, name: /Wing/ })).toBeVisible({ timeout: 30_000 });

    const limit = start(FLOW_CASE);
    const met = start(FLOW_CASE, '--set', 'solver.tolerance_u=1', '--set', 'solver.tolerance_p=1', '--set', 'solver.max_iterations=400');
    for (const run of [limit, met]) await until(() => (['finished', 'failed'].includes(status(run)) ? true : null), 120_000, `the end of ${run}`);
    expect([status(limit), status(met)]).toEqual(['finished', 'finished']);
    const live = start('cases/wing-live.toml');
    await until(() => (existsSync(path.join(project, 'runs', live, 'fields', 'store.rts')) && snapshotDirs(path.join(project, 'runs', live, 'fields')).length > 0 ? true : null), 120_000, 'the first snapshot');

    const app = studio.app;
    const open = async (name: string, run: string) => {
      const scene = { version: 1, run, objects: { wing: { show: 'surface', patch: 'wing', field: 'p' } } };
      engine('rcfd', ['project', 'window-open', project, name, '--scene', JSON.stringify(scene)]);
      const page = await until(() => app.windows().find((p) => p.url().endsWith(`#/window/${name}`)) ?? null, 30_000, `the page of ${name}`);
      await page.waitForFunction(() => document.querySelector<HTMLElement>('.sc-frame')?.dataset['shown'], undefined, { timeout: 60_000 });
      return page;
    };
    const atLimit = await open('limit', limit);
    const own = await open('met', met);
    const computing = await open('computing', live);
    const probe = { field: 'p', patch: 'wing', side: 'upstream', curve: 'history' };
    engine('rcfd', ['project', 'window-probe', project, 'computing', 'nose', '--set', JSON.stringify(probe)]);
    const curves = await until(() => app.windows().find((p) => p.url().endsWith('#/window/history')) ?? null, 30_000, 'the page of the curves');

    await expect.poll(() => marks(atLimit), { timeout: 30_000 }).toEqual({ [limit]: 'own_rule_not_met' });
    await expect(atLimit.locator('.sc-worth li')).toContainText('ended without meeting its own stopping rule');
    await expect(atLimit.locator('.sc-worth li')).toBeVisible();
    await expect.poll(() => marks(computing), { timeout: 30_000 }).toEqual({ [live]: 'running' });
    await expect.poll(() => marks(curves), { timeout: 30_000 }).toEqual({ [live]: 'running' });
    expect(await marks(own)).toEqual({});
    await atLimit.screenshot({ path: test.info().outputPath('limit.png') });
    await curves.screenshot({ path: test.info().outputPath('curves.png') });

    engine('rcfd-runner', ['cancel', live, '--project', project]);
    await expect.poll(() => marks(computing), { timeout: 60_000 }).toEqual({ [live]: 'stopped_early' });
    await expect.poll(() => marks(curves), { timeout: 30_000 }).toEqual({ [live]: 'stopped_early' });
    expect(await marks(own)).toEqual({});
  } finally {
    await studio?.app.close().catch(() => undefined);
    for (const p of mcpPids(project)) killPid(p);
    const record = path.join(userData, 'service', 'service.json');
    if (existsSync(record)) {
      const pid = (JSON.parse(readFileSync(record, 'utf8')) as { pid?: number }).pid;
      if (typeof pid === 'number') killIfRcfd(pid);
    }
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
    for (const [k, v] of saved) if (v !== undefined) process.env[k] = v;
  }
});
