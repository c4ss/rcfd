// A static check over src/renderer: each part of window.studio (src/shared/ipc.ts) is asked by its own door only. The
// data part by src/renderer/data/door.ts, the service by src/renderer/actions/index.ts, the project by
// src/renderer/project/door.ts (and the Claude Code panel), the case by src/renderer/case/door.ts, the run by
// src/renderer/workspace/door.ts, provenance by src/renderer/provenance/door.ts, and the shell's own ops by the few
// files of the shell. Reaching a global by computed name is refused for every renderer file by
// tests/unit/actions-static.spec.ts.
import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { appRoot } from '../support/rcfd.js';

const renderer = path.join(appRoot, 'src', 'renderer');

const DOORS: Readonly<Record<string, readonly string[]>> = {
  app: ['case/closeGuard.tsx', 'project/ProjectHome.tsx', 'studio-settings/StudioSettingsPage.tsx', 'theme/theme.ts'],
  service: ['actions/index.ts'],
  project: ['project/claudeCode.tsx', 'project/door.ts'],
  data: ['data/door.ts'],
  case: ['case/door.ts'],
  run: ['workspace/door.ts'],
  provenance: ['provenance/door.ts'],
};

function sources(dir: string): { file: string; text: string }[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((d) => {
    const p = path.join(dir, d.name);
    if (d.isDirectory()) return sources(p);
    if (!/\.(ts|tsx|js|jsx|mts|cts)$/.test(d.name) || d.name.endsWith('.d.ts')) return [];
    return [{ file: path.relative(renderer, p).split(path.sep).join('/'), text: readFileSync(p, 'utf8') }];
  });
}

/** Comments out of the way (a comment may mention an op; code may not). */
const code = (t: string) => t.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:'"`\\])\/\/.*$/gm, '$1');

/** Every request outside its part's door, and every request whose op is not a literal, as `file: what`. */
function strays(files: readonly { file: string; text: string }[]): string[] {
  const out: string[] = [];
  for (const { file, text } of files) {
    for (const m of code(text).matchAll(/\.request\(\s*(?:['"`](\w+)\.|([^'"`\s]))/g)) {
      const part = m[1];
      if (part === undefined) out.push(`${file}: an op that is not a literal`);
      else if (!(DOORS[part] ?? []).includes(file)) out.push(`${file}: asks the ${part} part`);
    }
  }
  return out;
}

test('each part of window.studio is asked by its own door only', () => {
  const files = sources(renderer);
  expect(files.length).toBeGreaterThan(10);
  expect(strays(files)).toEqual([]);
  // every door asks its part
  const asked = new Set(files.flatMap((f) => [...code(f.text).matchAll(/\.request\(\s*['"`](\w+)\./g)].map((m) => `${m[1]} ${f.file}`)));
  for (const [part, doors] of Object.entries(DOORS)) for (const d of doors) expect(asked.has(`${part} ${d}`), `${d} asks ${part}`).toBe(true);
});

test('the check catches a use outside the door and ignores comments', () => {
  expect(
    strays([
      { file: 'field/X.tsx', text: "await window.studio.request('data.field', { store, snapshot: 0, field: 'p' });" },
      { file: 'field/Y.ts', text: 'await window.studio.request(op, {});' },
      { file: 'field/Z.ts', text: "// window.studio.request('data.field') is reached through ../data/door\nimport { loadField } from '../data/door.js';" },
      { file: 'data/door.ts', text: "window.studio.request('data.open', { store });" },
    ]),
  ).toEqual(['field/X.tsx: asks the data part', 'field/Y.ts: an op that is not a literal']);
});
