// Runs a command in a temporary root of its own, which is deleted afterwards, and fails when something is left in Temp
// (scripts/run_root.py of the repository; F-1471, ADR 1602). By hand it runs Playwright:
//   node scripts/run-root.mjs test [--project=unit] [playwright's arguments]
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const app = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/** The exit code of `node <args>` in a run root; `options` are those of run_root.py's `run`. */
export function inRunRoot(args, options = []) {
  const names = process.platform === 'win32' ? ['python', 'py'] : ['python3', 'python'];
  const python = names.find((p) => spawnSync(p, ['--version'], { stdio: 'ignore' }).status === 0);
  if (!python) throw new Error('Python 3 is needed for scripts/run_root.py');
  const tool = path.resolve(app, '..', '..', 'scripts', 'run_root.py');
  return spawnSync(python, [tool, 'run', ...options, '--', process.execPath, ...args], { stdio: 'inherit' }).status ?? 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exit(inRunRoot([path.join(app, 'node_modules', '@playwright', 'test', 'cli.js'), ...process.argv.slice(2)], ['--lane', 'studio-web']));
}
