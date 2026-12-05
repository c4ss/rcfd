// F-994 (ADR 1037 D1): writes the Archivo faces the Studio shows (weights 400, 500 and 700) into
// src/renderer/canvas/export-fonts/, where the engine's export_view takes them for its page (crates/rcfd-workspace/src/view.rs).
//
//   npm run fonts:export      (also the first step of npm run build)
//
// From @fontsource/archivo, the three stylesheets src/renderer/main.tsx imports (400.css, 500.css, 700.css, in that order):
// the woff2 file of each @font-face rule, copied byte for byte; archivo.css, the rules with each src reduced to its woff2
// source in this folder; LICENSE, the package's licence (SIL Open Font License 1.1). Every text file is written with LF.
// The files are committed, as design/tokens.css is; a run on an unchanged package writes the same bytes.
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');
const pkgDir = path.dirname(createRequire(import.meta.url).resolve('@fontsource/archivo/package.json'));
const out = path.join(root, 'src', 'renderer', 'canvas', 'export-fonts');
const { version } = JSON.parse(readFileSync(path.join(pkgDir, 'package.json'), 'utf8'));
const lf = (t) => t.replace(/\r\n?/g, '\n');

mkdirSync(out, { recursive: true });
const rules = [];
const files = [];
for (const weight of ['400', '500', '700']) {
  const css = lf(readFileSync(path.join(pkgDir, `${weight}.css`), 'utf8'));
  const src = /src: url\(\.\/files\/([a-z0-9-]+\.woff2)\) format\('woff2'\), url\(\.\/files\/[a-z0-9-]+\.woff\) format\('woff'\);/g;
  const reduced = css.replace(src, (_, file) => {
    files.push(file);
    return `src: url(./${file}) format('woff2');`;
  });
  if (/\.woff\)|\/files\//.test(reduced)) throw new Error(`${weight}.css: a source not of the expected form`);
  rules.push(reduced.trim());
}
for (const f of files) copyFileSync(path.join(pkgDir, 'files', f), path.join(out, f));
const head =
  `/* Written by scripts/write-export-fonts.mjs (npm run fonts:export) from @fontsource/archivo ${version}, 400.css, 500.css\n` +
  '   and 700.css, each source reduced to its woff2 file in this folder. Read by export_view (ADR 1037, F-994). */\n\n';
writeFileSync(path.join(out, 'archivo.css'), `${head}${rules.join('\n\n')}\n`);
writeFileSync(path.join(out, 'LICENSE'), lf(readFileSync(path.join(pkgDir, 'LICENSE'), 'utf8')));
console.log(`wrote ${path.relative(process.cwd(), out)}: archivo.css, LICENSE and ${files.length} woff2 files`);
