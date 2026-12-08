// The provenance of each kind of number the Studio shows, as pure functions of what the surface already holds:
// the engine's answer it read the number from. Nothing here reads a file or computes a value; a unit is the engine's
// string or the reason there is none (G2), and the reader named is the one that read the number.
import type { NumberSource, SessionNumberSource } from '../../shared/provenance.js';

/** A number of the run's status.json or its run list entry (steps, time, the solver's process, exit code). */
export function statusValue(o: {
  run: string;
  quantity: string;
  shown: string;
  value: number | null;
  /** The engine's unit when its key says one (elapsed_s), the run's time unit (`time`, ADR 0734), else null with why. */
  unit: { unit: string; from: string } | { why: string } | 'time';
  file?: string;
  readBy?: string;
}): NumberSource {
  return {
    quantity: o.quantity,
    shown: o.shown,
    exact: o.value === null ? null : String(o.value),
    unit: o.unit === 'time' ? { kind: 'time' } : 'unit' in o.unit ? { kind: 'engine', unit: o.unit.unit, from: o.unit.from } : { kind: 'none', why: o.unit.why },
    run: o.run,
    snapshot: { none: 'none: a fact of the run, not of a snapshot' },
    step: null,
    file: o.file ?? `runs/${o.run}/status.json`,
    readBy: o.readBy ?? 'list_runs and run_status (rcfd-mcp, read-only)',
  };
}

/** A final report value of metrics.json; its unit is the series' unit in output/monitors.json. */
export function reportValue(o: { run: string; name: string; shown: string; value: number }): NumberSource {
  return {
    quantity: o.name,
    shown: o.shown,
    exact: String(o.value),
    unit: { kind: 'monitors', name: o.name },
    run: o.run,
    snapshot: { none: 'none: the run’s final report value' },
    step: null,
    file: `runs/${o.run}/metrics.json`,
    readBy: 'list_runs (rcfd-mcp, read-only), metrics.json reports',
  };
}


// ---- numbers of a service session (no run behind them)

const SERVICE = 'rcfd serve (rcfd-service/1)';

/** A setting's value as settings.get answered it; its unit is the case schema's (settings.schema), never the Studio's. */
export function settingValue(o: {
  session: string;
  path: string;
  shown: string;
  value: unknown;
  /** The schema's pattern the key matched (`boundaries.*.velocity`), for where the unit is written. */
  pattern: string;
  /** x-rcfd-unit, else x-rcfd-si-dimension, of the schema node; null when it names neither. */
  unit: { unit: string; kind: 'x-rcfd-unit' | 'x-rcfd-si-dimension' } | null;
  /** Whether the case sets it, or the value is the schema's default. */
  set: boolean;
}): SessionNumberSource {
  return {
    quantity: o.path,
    shown: o.shown,
    exact: o.value === undefined ? null : JSON.stringify(o.value),
    unit: o.unit
      ? { kind: 'engine', unit: o.unit.unit, from: `settings.schema, ${o.unit.kind} of ${o.pattern}` }
      : { kind: 'none', why: `the case schema names no unit for ${o.pattern}` },
    session: o.session,
    at: { none: 'none: a setting of the case, not a value of an iteration' },
    readBy: `settings.get of ${SERVICE}`,
    more: [['Source', o.set ? 'set in the session’s case (settings.get)' : 'not set: the schema’s default (settings.schema)']],
  };
}

/** The latest sample of a residual or monitor series of a session (monitors.get), or its iteration count (run.status). */
export function sessionSeriesValue(o: {
  session: string;
  name: string;
  shown: string;
  value: number;
  /** The abscissa of the sample and what it is (`iteration`, or the time of a transient run as monitors.get names it). */
  x: number;
  xLabel: string;
  /** The series' unit as monitors.get gave it, or null. */
  unit: string | null;
  residual: boolean;
}): SessionNumberSource {
  return {
    quantity: o.name,
    shown: o.shown,
    exact: String(o.value),
    unit:
      o.unit !== null
        ? { kind: 'engine', unit: o.unit, from: 'monitors.get (the series’ unit)' }
        : { kind: 'none', why: o.residual ? 'monitors.get gives no unit for a residual' : `monitors.get gives no unit for ${o.name}` },
    session: o.session,
    at: o.xLabel === 'iteration' ? { iteration: o.x } : { none: `none: the sample is at ${o.xLabel} ${o.x}` },
    readBy: `monitors.get of ${SERVICE}, the latest sample`,
  };
}

/** The session's iteration as run.status answered it. */
export function sessionIterationValue(o: { session: string; iteration: number }): SessionNumberSource {
  return {
    quantity: 'iteration',
    shown: String(o.iteration),
    exact: null,
    unit: { kind: 'none', why: 'a count of the solver’s iterations' },
    session: o.session,
    at: { iteration: o.iteration },
    readBy: `run.status of ${SERVICE} (simulation.iteration)`,
  };
}

/** The latest residual of an equation in the runs table (run_status, the last line of residuals.jsonl). */
export function residualValue(o: { run: string; equation: string; shown: string; value: number }): NumberSource {
  return {
    quantity: `residual of ${o.equation}`,
    shown: o.shown,
    exact: String(o.value),
    unit: { kind: 'monitors', name: `res_${o.equation}` },
    run: o.run,
    snapshot: { none: 'none: the last line of residuals.jsonl, not a snapshot' },
    step: null,
    file: `runs/${o.run}/residuals.jsonl`,
    readBy: `run_status (rcfd-mcp, read-only), last_residual.residuals.${o.equation}, the file’s last line`,
    more: [['Rounded', 'by the Studio, to 3 significant figures']],
  };
}

