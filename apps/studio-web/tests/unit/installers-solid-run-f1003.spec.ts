// F-1003 (ADR 0868, U1 to U4): the Studio's packaging and installers carry rcfd-solid-run, the runner's solid driver
// (ADR 0840 D1), beside rcfd-mcp, rcfd and rcfd-runner. One list, ENGINE_BINARIES of scripts/installer-config.mjs, names
// the programs scripts/package-dir.mjs (out/packaged) and scripts/package-installers.mjs (the stage every installer
// copies whole as <resources>/bin) check and copy; the Studio's own lookup (ENGINE_PARTS of src/main/engine/locate.ts)
// is unchanged. Both scripts are run here only with an empty engine folder, so they stop at their check and never
// package or build anything, whatever the list says.
import { expect, test } from '@playwright/test';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { ENGINE_BINARIES, engineBuildCommand, engineFile, missingEngineBinaries } from '../../scripts/installer-config.mjs';
import { ENGINE_PARTS } from '../../src/main/engine/locate.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const repo = path.resolve(root, '..', '..');
const ALL = 'cargo build --release -p rcfd-mcp -p rcfd-cli -p rcfd-runner -p rcfd-workspace';

/** Runs a packaging script with `--engine=<an empty folder>`; its exit code and standard error. */
function refuse(script: string): { status: number | null; stderr: string; empty: string } {
  const empty = mkdtempSync(path.join(tmpdir(), 'rcfd-f1003-empty-engine-'));
  try {
    const env: Record<string, string> = {};
    for (const [k, v] of Object.entries(process.env)) if (v !== undefined && !k.startsWith('RCFD_STUDIO_') && !/CSC_/.test(k)) env[k] = v;
    const r = spawnSync(process.execPath, [path.join(root, 'scripts', script), `--engine=${empty}`], { cwd: root, env, encoding: 'utf8', timeout: 60_000 });
    return { status: r.status, stderr: r.stderr, empty };
  } finally {
    rmSync(empty, { recursive: true, force: true });
  }
}

/** A fingerprint of a folder tree (relative paths, sizes and modification times), or null when it is absent. */
function tree(dir: string): string | null {
  if (!existsSync(dir)) return null;
  const rows: string[] = [];
  const walk = (d: string): void => {
    for (const e of readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      const s = statSync(p);
      rows.push(`${path.relative(dir, p)} ${s.size} ${s.mtimeMs}`);
      if (e.isDirectory()) walk(p);
    }
  };
  walk(dir);
  return rows.sort().join('\n');
}

const files = (platform: NodeJS.Platform) => ENGINE_BINARIES.map((p) => engineFile(p.name, platform));

test('U1: the shipped programs are the Studio\'s three and rcfd-solid-run, and the Studio\'s own lookup is unchanged', () => {
  expect(ENGINE_BINARIES.map((p) => p.name)).toEqual(['rcfd-mcp', 'rcfd', 'rcfd-runner', 'rcfd-solid-run']);
  expect(ENGINE_BINARIES.map((p) => p.pkg)).toEqual(['rcfd-mcp', 'rcfd-cli', 'rcfd-runner', 'rcfd-workspace']);
  expect(ENGINE_BINARIES.slice(0, 3).map((p) => ({ name: p.name, pkg: p.pkg }))).toEqual(ENGINE_PARTS.map((p) => ({ name: p.name, pkg: p.pkg })));
  expect(ENGINE_PARTS.map((p) => p.name)).toEqual(['rcfd-mcp', 'rcfd', 'rcfd-runner']);
  expect(files('win32')).toEqual(['rcfd-mcp.exe', 'rcfd.exe', 'rcfd-runner.exe', 'rcfd-solid-run.exe']);
  expect(files('linux')).toEqual(['rcfd-mcp', 'rcfd', 'rcfd-runner', 'rcfd-solid-run']);
  // the three of the Studio present, the driver not: it alone is missing, and the command that builds it is named
  for (const platform of ['win32', 'linux'] as const) {
    const present = new Set(['rcfd-mcp', 'rcfd', 'rcfd-runner'].map((n) => path.join('E', engineFile(n, platform))));
    const missing = missingEngineBinaries('E', (p) => present.has(p), platform);
    expect(missing.map((p) => p.name)).toEqual(['rcfd-solid-run']);
    expect(engineBuildCommand(missing)).toBe('cargo build --release -p rcfd-workspace');
  }
  expect(engineBuildCommand()).toBe(ALL);
});

test('U2: package-dir.mjs refuses an engine folder without the four programs, naming each and the cargo command, and leaves out/packaged alone', () => {
  const marker = path.join(root, 'out', 'packaged.json');
  const before = existsSync(marker) ? readFileSync(marker) : null;
  const r = refuse('package-dir.mjs');
  console.log(`U2: exit ${r.status}; ${r.stderr.trim().split('\n')[0]}`);
  expect(r.status).toBe(1);
  expect(r.stderr).toContain(`engine: ${files(process.platform).join(', ')} not in ${r.empty}. Build with: ${ALL}`);
  const after = existsSync(marker) ? readFileSync(marker) : null;
  expect(after === null ? null : after.toString('hex')).toBe(before === null ? null : before.toString('hex'));
});

test('U3: package-installers.mjs refuses the same folder before it touches out/stage, naming rcfd-solid-run and its package', () => {
  const stage = path.join(root, 'out', 'stage');
  const before = tree(stage);
  const r = refuse('package-installers.mjs');
  console.log(`U3: exit ${r.status}; ${r.stderr.trim().split('\n')[0]}`);
  expect(r.status).toBe(1);
  expect(r.stderr).toContain(`engine: ${files(process.platform).join(', ')} not in ${r.empty}. Build with: ${ALL}`);
  expect(r.stderr).toContain(engineFile('rcfd-solid-run'));
  expect(r.stderr).toContain('-p rcfd-workspace');
  expect(tree(stage)).toBe(before);
});

test('U4: the installers workflow builds every shipped program and hands that folder to the packaging', () => {
  const yml = readFileSync(path.join(repo, '.github', 'workflows', 'studio-installers.yml'), 'utf8');
  const builds = yml.split('\n').filter((l) => /\bcargo build\b/.test(l));
  expect(builds).toHaveLength(1);
  const line = builds[0]!;
  expect(line).toContain('--release --locked');
  for (const p of ENGINE_BINARIES) expect(line.split(/\s+/)).toContain(p.pkg);
  for (const p of ENGINE_BINARIES) expect(line).toContain(`-p ${p.pkg}`);
  expect(yml).toContain('npm run package:installers -- --engine="$GITHUB_WORKSPACE/target/release"');
});
