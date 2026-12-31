// F-1423 (ADR 1556): the trial of the windows in one command. It builds the engine and the Studio, makes a project with one
// wing that has a flow in time and a stress run, starts the Studio on it and says how to start Claude there. The guide is
// docs/windows-trial.md. The numbers of this project are for trying the windows, not for design.
//
//   node apps/studio-web/scripts/windows-trial.mjs [--folder=<project>] [--no-build] [--no-open]
//   node apps/studio-web/scripts/windows-trial.mjs --requests [--folder=<project>]
//
// What is there already is kept: a second call builds what has changed and computes nothing again. --requests lists every
// request that gave a control back to Claude, from the project's journal. Needs Node, npm and Rust; no package.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import readline from 'node:readline';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { engineBuildCommand, engineFile } from './installer-config.mjs';

const studio = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const repo = path.resolve(studio, '..', '..');

export const FLOW_CASE = 'cases/wing-gust.toml';
export const SOLID_CASE = 'cases/wing-stress.toml';
const JOURNAL = '.rcfd/edits.jsonl';

// ---- the body and its meshes

const SPAN = 1;
const CHORD = 0.4;
/** Half the thickness, and the height of its middle (m). */
const HALF = 0.05;
const MID = 0.05;
/** The block of air ends this far above and below the middle (m). */
const FAR = 1.05;
/** The part of the full thickness at a part of the chord: a round nose, a thin tail; coarse, no named aerofoil. */
const SECTION = [[0, 0.4], [0.08, 0.75], [0.2, 0.95], [0.35, 1], [0.55, 0.88], [0.75, 0.62], [0.9, 0.36], [1, 0.18]];

const even = (a, b, n) => Array.from({ length: n + 1 }, (_, i) => a + ((b - a) * i) / n);
/** From a to b in n steps, the first `first` long, each longer by one factor. */
function growing(a, b, n, first) {
  let [lo, hi] = [1, 10];
  const sum = (q) => Array.from({ length: n }, (_, i) => first * q ** i).reduce((x, y) => x + y, 0);
  for (let i = 0; i < 80; i++) {
    const q = (lo + hi) / 2;
    if (sum(q) < Math.abs(b - a)) lo = q;
    else hi = q;
  }
  const at = [a];
  for (let i = 0; i < n - 1; i++) at.push(at[i] + Math.sign(b - a) * first * lo ** i);
  return [...at, b];
}
const X = [...even(0, SPAN, 10), ...growing(SPAN, 2, 5, 0.1).slice(1)];
const Y = [...growing(0, -1.5, 8, 0.04).slice(1).reverse(), ...SECTION.map(([c]) => c * CHORD), ...growing(CHORD, 2.5, 12, 0.04).slice(1)];
/** Above the middle: two layers of the wing's half, then air. */
const UP = [0, HALF / 2, HALF, ...growing(HALF, FAR, 9, 0.025).slice(1)];
const Z = [...UP.slice(1).map((z) => -z).reverse(), ...UP];

function thickness(y) {
  const c = y / CHORD;
  if (c <= 0) return SECTION[0][1] + (1 - SECTION[0][1]) * Math.min(1, -c / 1.5);
  if (c >= 1) return SECTION.at(-1)[1] + (1 - SECTION.at(-1)[1]) * Math.min(1, (c - 1) / 2.5);
  const i = SECTION.findIndex(([d]) => d >= c);
  const [[a, p], [b, q]] = [SECTION[i - 1], SECTION[i]];
  return p + ((q - p) * (c - a)) / (b - a);
}
/** The height of a node whose straight height over the middle is z. */
function bent(y, z) {
  const half = HALF * thickness(y);
  const up = Math.abs(z) <= HALF ? (Math.abs(z) / HALF) * half : half + ((Math.abs(z) - HALF) * (FAR - half)) / (FAR - HALF);
  return MID + Math.sign(z) * up;
}

const eps = 1e-9;
const inWing = (i, j, k) => X[i + 1] <= SPAN + eps && Y[j] >= -eps && Y[j + 1] <= CHORD + eps && Z[k] >= -HALF - eps && Z[k + 1] <= HALF + eps;

/** A Gmsh 2.2 file of the cells that `take` keeps: `quads` gives [name, corners] for the faces with a name. */
function msh(names, take, faces) {
  const [nx, ny, nz] = [X.length, Y.length, Z.length];
  const number = new Map();
  const nodes = [];
  const node = (i, j, k) => {
    const at = i + nx * (j + ny * k);
    if (!number.has(at)) {
      number.set(at, nodes.length + 1);
      nodes.push(`${nodes.length + 1} ${X[i]} ${Y[j]} ${bent(Y[j], Z[k])}`);
    }
    return number.get(at);
  };
  const elements = [];
  const add = (type, name, at) => {
    const tag = names.findIndex(([, n]) => n === name) + 1;
    elements.push(`${elements.length + 1} ${type} 2 ${tag} ${tag} ${at.map((a) => node(...a)).join(' ')}`);
  };
  for (const [name, at] of faces) add(3, name, at);
  for (let k = 0; k < nz - 1; k++)
    for (let j = 0; j < ny - 1; j++)
      for (let i = 0; i < nx - 1; i++) {
        const name = take(i, j, k);
        const quad = (l) => [[i, j, l], [i + 1, j, l], [i + 1, j + 1, l], [i, j + 1, l]];
        if (name) add(5, name, [...quad(k), ...quad(k + 1)]);
      }
  return [
    '$MeshFormat\n2.2 0 8\n$EndMeshFormat',
    `$PhysicalNames\n${names.length}\n${names.map(([dim, n], i) => `${dim} ${i + 1} "${n}"`).join('\n')}\n$EndPhysicalNames`,
    `$Nodes\n${nodes.length}\n${nodes.join('\n')}\n$EndNodes`,
    `$Elements\n${elements.length}\n${elements.join('\n')}\n$EndElements\n`,
  ].join('\n');
}

/** The faces of the box of cells i0..i1, j0..j1, k0..k1, each with the name that `name(axis, end)` gives. */
function sides([i0, i1], [j0, j1], [k0, k1], name) {
  const all = [];
  for (let k = k0; k < k1; k++)
    for (let j = j0; j < j1; j++) for (const [e, i] of [i0, i1].entries()) all.push([name(0, e), [[i, j, k], [i, j + 1, k], [i, j + 1, k + 1], [i, j, k + 1]]]);
  for (let k = k0; k < k1; k++)
    for (let i = i0; i < i1; i++) for (const [e, j] of [j0, j1].entries()) all.push([name(1, e), [[i, j, k], [i + 1, j, k], [i + 1, j, k + 1], [i, j, k + 1]]]);
  for (let j = j0; j < j1; j++)
    for (let i = i0; i < i1; i++) for (const [e, k] of [k0, k1].entries()) all.push([name(2, e), [[i, j, k], [i + 1, j, k], [i + 1, j + 1, k], [i, j + 1, k]]]);
  return all;
}

/** The block of air with the wing's cells as a zone of their own. */
export const airMesh = () =>
  msh(
    [[2, 'inlet'], [2, 'outlet'], [2, 'far'], [3, 'air'], [3, 'wing']],
    (i, j, k) => (inWing(i, j, k) ? 'wing' : 'air'),
    sides([0, X.length - 1], [0, Y.length - 1], [0, Z.length - 1], (axis, end) => (axis === 1 ? ['inlet', 'outlet'][end] : 'far')),
  );

/** The wing alone, of the same nodes. */
export function wingMesh() {
  const range = (all, lo, hi) => [all.findIndex((v) => v >= lo - eps), all.findLastIndex((v) => v <= hi + eps)];
  const [i, j, k] = [range(X, 0, SPAN), range(Y, 0, CHORD), range(Z, -HALF, HALF)];
  return msh([[2, 'root'], [2, 'tip'], [2, 'skin'], [3, 'wing']], (a, b, c) => (inWing(a, b, c) ? 'wing' : null), sides(i, j, k, (axis, end) => (axis === 0 ? ['root', 'tip'][end] : 'skin')));
}

// ---- the project

const GUST = '0.35 [m/s] * exp(-pow((t - 1.5 [s]) / 0.45 [s], 2))';
const wind = (patch) => `[boundaries.${patch}]
velocity = "fixed"
velocity_value = [0.0, 1.0, 0.0]
velocity_expression_z = "${GUST}"
`;
export const FLOW = `title = "A wing in a gust (coarse: for trying the windows, not for design)"

[mesh]
source = "file"
file = "../meshes/wing-air.msh"

[mesh.exclude]
zones = ["wing"]

[physics]
nu = 0.002
rho = 1.0

[initial]
velocity = [0.0, 1.0, 0.0]

${wind('inlet')}
${wind('far')}
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.wing]
velocity = "fixed"

[solver]
algorithm = "piso"
convection = "linear_upwind"
dt = 0.01
end_time = 3.0

[output]
store_interval = 10
store_precision = "f32"
store_fields = ["ux", "uy", "uz", "p"]

[reports.lift]
type = "force"
patch = "wing"
direction = [0.0, 0.0, 1.0]
component = "total"
`;
export const SOLID = `title = "The same wing, held at its root and pushed up at its tip (coarse: not for design)"

[mesh]
source = "file"
file = "../meshes/wing-body.msh"

[materials.aluminium]
element_set = "all"
youngs_modulus = 7.0e10
poisson_ratio = 0.33
density = 2700.0

[constraints.root]
set = "root"
components = ["x", "y", "z"]

[loads.tip]
kind = "traction"
set = "tip"
traction = [0.0, 0.0, 1.0e5]

[analysis]
type = "static"

[solver]
method = "direct"

[output]
vtu = "wing.vtu"
report = "wing.json"
`;
const NOTE = `# The wing of the trial

Made by apps/studio-web/scripts/windows-trial.mjs; the guide is docs/windows-trial.md of the repository. One wing: a flow in time
through one gust (cases/wing-gust.toml) and the same body held at its root and loaded at its tip (cases/wing-stress.toml).

**The numbers are for trying the windows, not for design.** The meshes are coarse, the section is no named aerofoil, and the load
of the stress case does not come from the flow.
`;

/** The engine beside the packaged Studio. */
function packaged() {
  const file = path.join(studio, 'out', 'packaged.json');
  if (!existsSync(file)) return null;
  const { executable } = JSON.parse(readFileSync(file, 'utf8'));
  const dir = path.dirname(executable);
  return { executable, bin: process.platform === 'darwin' ? path.join(dir, '..', 'Resources', 'bin') : path.join(dir, 'resources', 'bin') };
}

function must(command, args, cwd, shell = false) {
  console.log(`\n> ${[command, ...args].join(' ')}`);
  const r = spawnSync(command, args, { cwd, stdio: 'inherit', shell });
  if (r.status !== 0) throw new Error(`${command} ${args[0] ?? ''} failed${r.error ? `: ${r.error.message}` : ''}`);
}

function build() {
  const [cargo, ...args] = engineBuildCommand().split(' ');
  must(cargo, args, repo);
  // npm is a script on Windows, so it needs the shell; its arguments are fixed words
  const npm = (...a) => must('npm', a, studio, process.platform === 'win32');
  const [lock, have] = ['package-lock.json', 'node_modules/.package-lock.json'].map((f) => path.join(studio, f));
  if (!existsSync(have) || statSync(have).mtimeMs < statSync(lock).mtimeMs) npm('ci');
  npm('run', 'build');
  npm('run', 'package:dir');
}

/** The project's files; what is there already stays. */
function make(folder, bin) {
  if (!existsSync(path.join(folder, 'rcfd-project.json'))) {
    mkdirSync(path.dirname(folder), { recursive: true });
    must(path.join(bin, engineFile('rcfd')), ['project', 'init', folder, '--name', 'Wing trial'], repo);
  }
  const claude = { mcpServers: { 'rcfd-project': { type: 'stdio', command: path.join(bin, engineFile('rcfd-mcp')), args: ['--project', folder, '--root', folder] } } };
  for (const [name, text] of [
    ['meshes/wing-air.msh', airMesh],
    ['meshes/wing-body.msh', wingMesh],
    [FLOW_CASE, () => FLOW],
    [SOLID_CASE, () => SOLID],
    ['notes/README.md', () => NOTE],
    ['.mcp.json', () => `${JSON.stringify(claude, null, 2)}\n`],
  ]) {
    const file = path.join(folder, name);
    if (existsSync(file)) continue;
    mkdirSync(path.dirname(file), { recursive: true });
    writeFileSync(file, text());
  }
}

/** The tools of the project over stdio, as Claude calls them. */
class Tools {
  constructor(bin, folder) {
    this.child = spawn(path.join(bin, engineFile('rcfd-mcp')), ['--project', folder, '--root', folder], { cwd: folder, stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true });
    this.waiting = new Map();
    this.n = 0;
    readline.createInterface({ input: this.child.stdout }).on('line', (l) => {
      const m = JSON.parse(l);
      this.waiting.get(m.id)?.resolve(m);
      this.waiting.delete(m.id);
    });
    const ended = (why) => {
      for (const w of this.waiting.values()) w.reject(new Error(`rcfd-mcp ended: ${why}`));
      this.waiting.clear();
    };
    this.child.on('error', (e) => ended(e.message));
    this.child.on('exit', (code) => ended(`exit ${code}`));
  }
  send(m) {
    this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', ...m })}\n`);
  }
  request(method, params) {
    const id = ++this.n;
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.send({ id, method, params });
    });
  }
  async start() {
    await this.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'windows-trial', version: '0' } });
    this.send({ method: 'notifications/initialized' });
  }
  async call(name, args) {
    const { result, error } = await this.request('tools/call', { name, arguments: args });
    if (error || result.isError) throw new Error(`${name}: ${JSON.stringify(error ?? result.structuredContent)}`);
    return result.structuredContent;
  }
}

const read = (file) => {
  try {
    return JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    return null;
  }
};
const ENDED_WELL = ['finished', 'converged'];

/** The run of a case that has ended well, if there is one. */
export function runOf(folder, name) {
  const runs = path.join(folder, 'runs');
  const ids = existsSync(runs) ? readdirSync(runs).sort() : [];
  return ids.find((id) => read(path.join(runs, id, 'run.json'))?.case === name && ENDED_WELL.includes(read(path.join(runs, id, 'status.json'))?.state)) ?? null;
}

async function compute(folder, bin) {
  const todo = [FLOW_CASE, SOLID_CASE].filter((c) => !runOf(folder, c));
  if (todo.length === 0) return;
  const tools = new Tools(bin, folder);
  try {
    await tools.start();
    const began = performance.now();
    for (const name of todo) {
      const t0 = performance.now();
      const { run } = await tools.call('start_run', { case: name, reason: 'the trial of the windows' });
      console.log(`${name}: computing (${run})`);
      let w = {};
      while (w.terminal !== true) w = await tools.call('wait_run', { run, timeout_s: 60 });
      if (!ENDED_WELL.includes(w.state)) throw new Error(`${name}: ${w.state}; see ${path.join(folder, 'runs', run, 'log.txt')}`);
      console.log(`${name}: ${w.state} after ${((performance.now() - t0) / 1000).toFixed(1)} s`);
    }
    console.log(`computed in ${((performance.now() - began) / 1000).toFixed(1)} s`);
  } finally {
    tools.child.stdin.end();
  }
}

/** Every request that gave a control back, from the journal: `{t, says, request, back}`. */
export function requests(folder) {
  const file = path.join(folder, JOURNAL);
  const lines = existsSync(file) ? readFileSync(file, 'utf8').split('\n') : [];
  const all = [];
  for (const text of lines) {
    let l;
    try {
      l = JSON.parse(text);
    } catch {
      continue;
    }
    if (l.gave_back) all.push({ t: l.t, says: l.says, request: l.request, back: false });
    // the same words count once, so they name the entry
    if (l.taken_back) for (const r of all) if (r.request === l.request) r.back = true;
  }
  return all;
}

async function main() {
  const known = ['folder', 'no-build', 'no-open', 'requests'];
  const flags = new Map(process.argv.slice(2).map((a) => [a.replace(/^--/, '').split('=')[0], a.includes('=') ? a.slice(a.indexOf('=') + 1) : true]));
  for (const f of flags.keys()) if (!known.includes(f)) throw new Error(`--${f} is no option (possible: ${known.map((k) => `--${k}`).join(', ')})`);
  if (flags.get('folder') === true || flags.get('folder') === '') throw new Error('--folder=<project> needs a folder');
  const folder = path.resolve(flags.get('folder') ?? path.join(studio, 'out', 'windows-trial'));
  if (flags.has('requests')) {
    const all = requests(folder);
    for (const [i, r] of all.entries()) console.log(`${i + 1}. ${r.t}  ${r.says}${r.back ? '  (you took it back)' : ''}`);
    console.log(`${all.length} request(s) gave a control back to Claude. Count those you never made.`);
    return;
  }
  if (!flags.has('no-build')) build();
  const studioApp = packaged();
  if (!studioApp || !existsSync(studioApp.bin)) throw new Error('the Studio is not packaged with its engine: leave --no-build out');
  make(folder, studioApp.bin);
  await compute(folder, studioApp.bin);
  console.log(`\nThe project: ${folder}`);
  if (!flags.has('no-open')) {
    spawn(studioApp.executable, ['--pages', folder], { detached: true, stdio: 'ignore' }).unref();
    console.log('The Studio is starting on it.');
  }
  console.log(`Now start Claude Code in another terminal, without a shell or file tools, so that it has only the project's tools:

  cd "${folder}"
  claude --disallowedTools Bash PowerShell Edit Write NotebookEdit

and follow docs/windows-trial.md.`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href)
  main().catch((e) => {
    console.error(`windows-trial: ${e.message}`);
    process.exitCode = 1;
  });
