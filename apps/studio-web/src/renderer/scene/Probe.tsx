// F-1422 (ADR 1543 D6): the parts that the picture's marks and the window of curves share: a probe's value and the
// person's pin.
import { useState } from 'react';
import { runsOf, type RunWorth, type SceneProbe, type SceneWindow, type SceneWindows } from '../../shared/windows.js';
import { fmtGlance } from '../../shared/glance.js';
import { pinWindow } from '../project/door.js';
import { Provenance, probeValue } from '../provenance/index.js';
import { StateMark } from '../ui/index.js';
import { IconToggle } from '../ui/IconToggle.js';
import { SlotValue } from '../ui/slots.js';
import { RUN_STATES, RUNNER_STATES, type MarkState } from '../ui/pictogramPaths.js';

const markOf = (s: string | null | undefined): MarkState | null => [...RUN_STATES, ...RUNNER_STATES].find((m) => m === s) ?? null;

/** The value with its unit, the engine's number behind it, and the state of the run it is from. */
export function ProbeValue({ name, probe: p }: { readonly name: string; readonly probe: SceneProbe }) {
  const v = p.value ?? Number.NaN;
  const mark = markOf(p.state);
  const text = <SlotValue value={v} unit={p.unit} />;
  return (
    <>
      {p.value === null ? (
        text
      ) : (
        <Provenance
          subject={{
            kind: 'number',
            source: probeValue({ run: p.run, probe: name, field: p.field, shown: fmtGlance(v), value: v, unit: p.unit ?? '', cell: p.cell, point: p.point, snapshot: p.snapshot ?? 0, of: p.snapshots ?? 0, step: p.step ?? 0, time: p.time ?? 0 }),
          }}
        >
          {text}
        </Provenance>
      )}
      {mark && <StateMark state={mark} quiet size={10} />}
    </>
  );
}

/** F-1456 (ADR 1595 D7): what the engine says became of a run, in few words; a run that did what its case asked has no mark. */
const WORTH: Readonly<Record<Exclude<RunWorth, 'own_rule_met'>, string>> = {
  running: 'still running',
  stopped_early: 'stopped early',
  own_rule_not_met: 'ended without meeting its own stopping rule',
  ran_away: 'ran away: not a solution',
  not_known: 'state not known',
};

/** One line for each run of the window whose values are not at the end that its case asked for. */
export function RunMarks({ win, states }: { readonly win: SceneWindow | undefined; readonly states: SceneWindows['states'] }) {
  const marks = runsOf(win).flatMap((run) => {
    const s = states?.[run];
    return s && s.state !== 'own_rule_met' ? [{ run, ...s, text: WORTH[s.state] }] : [];
  });
  if (marks.length === 0) return null;
  return (
    <ul className="sc-worth">
      {marks.map((m) => (
        <li key={m.run} data-run={m.run} data-state={m.state} title={m.says}>
          <span data-words="data">{m.run}</span> {m.text}
        </li>
      ))}
    </ul>
  );
}

/** The person's pin of window `name`, and what the engine said when it refused. */
export function usePin(name: string, pinned: boolean) {
  const [refused, setRefused] = useState<string | null>(null);
  const pin = (on: boolean) => void pinWindow(name, on).then((r) => setRefused(r.ok ? null : r.message));
  return { refused, toggle: <IconToggle icon="pin" label="Keep this window open" isSelected={pinned} onChange={pin} /> };
}
