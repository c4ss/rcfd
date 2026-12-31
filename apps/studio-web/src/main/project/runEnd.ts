// F-1599 (ADR 1684 D2): where a run will end, by the case it was started with: `solver.end_time` and
// `solver.max_iterations` of runs/<id>/case.snapshot, with the settings of run.json over them. Both files come through the
// engine's `read_project_file`. This is no reader of cases: a number that is not written plainly is no end, and a page then
// names none. No Electron import: tests/unit/simtime-f1599.spec.ts drives it.
import type { RunEnd } from '../../shared/windows.js';
import { readWhole } from '../provenance/record.js';
import type { Query } from '../run/series.js';

const KEYS = { 'solver.end_time': 'time', 'solver.max_iterations': 'iterations' } as const;
type Key = keyof typeof KEYS;
const isKey = (k: string): k is Key => k in KEYS;

type Obj = Record<string, unknown>;
const obj = (v: unknown): Obj => (typeof v === 'object' && v !== null && !Array.isArray(v) ? (v as Obj) : {});

/** A number as TOML or JSON writes it, above 0; null for all else. */
function positive(text: string): number | null {
  if (!/^\+?\d[\d_]*(\.[\d_]+)?([eE][+-]?\d+)?$/.test(text)) return null;
  const v = Number(text.replaceAll('_', ''));
  return Number.isFinite(v) && v > 0 ? v : null;
}

/** The two settings as the case writes them. A chain of stages has an end for each, so none is taken. */
function written(text: string): Map<Key, number | null> {
  const out = new Map<Key, number | null>();
  if (text.trimStart().startsWith('{')) {
    const all = obj(JSON.parse(text));
    if ('chain' in all) return out;
    const solver = obj(all['solver']);
    for (const k of Object.keys(KEYS) as Key[]) {
      const v = solver[k.slice('solver.'.length)];
      if (v !== undefined) out.set(k, positive(String(v)));
    }
    return out;
  }
  let table = '';
  for (const line of text.replace(/"""[\s\S]*?"""|'''[\s\S]*?'''/g, '""').split(/\r?\n/)) {
    const head = /^\s*\[+\s*([^\]]+?)\s*\]+\s*(#.*)?$/.exec(line);
    const pair = /^\s*([\w.-]+)\s*=\s*([^#]*?)\s*(#.*)?$/.exec(line);
    if (head) table = `${head[1]}.`;
    const key = table + (head ? '' : (pair?.[1] ?? ''));
    if (key.startsWith('chain.')) return new Map();
    if (!head && pair && isKey(key)) out.set(key, positive(pair[2]!));
  }
  return out;
}

/** The end of a run from the text of its case and its run.json. */
export function runEnd(kase: string, record: string): RunEnd {
  const settings = obj(obj(JSON.parse(record))['settings']);
  const all = written(kase);
  for (const s of Array.isArray(settings['set']) ? (settings['set'] as unknown[]) : []) {
    const [, key, value] = /^\s*([^=\s]+)\s*=\s*([\s\S]*?)\s*$/.exec(String(s)) ?? [];
    if (key === undefined || value === undefined) continue;
    if (key === 'solver' || key === 'chain' || key.startsWith('chain.')) return {};
    if (isKey(key)) all.set(key, positive(value));
  }
  const time = all.get('solver.end_time') ?? null;
  const iterations = all.get('solver.max_iterations') ?? null;
  return {
    ...(time !== null ? { time } : {}),
    ...(iterations !== null && Number.isInteger(iterations) ? { iterations } : {}),
    ...(settings['max_steps'] !== undefined && settings['max_steps'] !== null ? { sooner: true as const } : {}),
  };
}

/** The ends of the runs that windows show; each run's files are read once, since they do not change once they are there. */
export class RunEnds {
  private readonly known = new Map<string, Promise<RunEnd>>();

  /** By run, those that have one; undefined when none has. A read that fails costs its run's end only. */
  async of(query: Query, runs: Iterable<string>): Promise<Readonly<Record<string, RunEnd>> | undefined> {
    const out: Record<string, RunEnd> = {};
    for (const run of runs) {
      let end = this.known.get(run);
      if (!end) this.known.set(run, (end = this.read(query, run)));
      // files that are still being written are read again at the next look
      const e = await end.catch((): RunEnd => {
        if (this.known.get(run) === end) this.known.delete(run);
        return {};
      });
      if (Object.keys(e).length > 0) out[run] = e;
    }
    return Object.keys(out).length > 0 ? out : undefined;
  }

  private async read(query: Query, run: string): Promise<RunEnd> {
    const kase = await readWhole(query, `runs/${run}/case.snapshot`);
    const record = await readWhole(query, `runs/${run}/run.json`);
    return runEnd(kase.text, record.text);
  }
}
