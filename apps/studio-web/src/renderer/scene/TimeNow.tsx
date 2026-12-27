// F-1599 (ADR 1684 D4 to D6): the simulated time of a window as its main number, how fast it goes while the run computes,
// and the field that takes a time.
import { useEffect, useRef, useState } from 'react';
import type { SnapshotInfo } from '../../shared/data.js';
import type { ProjectView } from '../../shared/project.js';
import { openStore } from '../data/door.js';
import { TextField } from '../ui/index.js';
import { SlotGlance } from '../ui/slots.js';
import { storePath } from '../workspace/model.js';
import { inUnit, leftOf, nearestTo, Pace, paceWords, timeWords, typedTime, type SimTime } from './simtime.js';

export function TimeNow({ sim, time, step, pace }: { readonly sim: SimTime; readonly time: number; readonly step: number; readonly pace: string | null }) {
  const w = timeWords(sim, time, step);
  return (
    <p className="sc-now" data-kind={sim.kind} data-unit={sim.kind === 'time' ? sim.unit.name : undefined}>
      <strong className="sc-now-main">
        <SlotGlance>{w.main}</SlotGlance>
      </strong>
      {w.of !== null && (
        <span className="sc-now-of">
          <SlotGlance>{w.of}</SlotGlance>
        </span>
      )}
      <span className="sc-now-beside">
        <SlotGlance>{w.beside}</SlotGlance>
      </span>
      {pace !== null && (
        <span className="sc-now-pace">
          <SlotGlance>{pace}</SlotGlance>
        </span>
      )}
    </p>
  );
}

/** How fast the time of the run goes, in words, from its status as the project brings it; null without a basis. */
export function usePace(sim: SimTime): string | null {
  const pace = useRef<Pace | null>(null);
  pace.current ??= new Pace();
  const d = sim.row?.detail ?? null;
  // a note taken twice counts once
  pace.current.take(d?.id, d?.state, sim.kind === 'time' ? (d?.time ?? null) : null, d ? Date.parse(d.updated) : Number.NaN);
  const v = pace.current.perSecond;
  return v === null || d === null || d.time === null ? null : paceWords(v, sim.unit, leftOf(sim.end, d.time, v));
}

/** The stored moments of a run, read again when it has more; null until they are there, or when they cannot be read. */
export function useMoments(project: ProjectView | null, run: string | undefined, snapshots: number | undefined): readonly SnapshotInfo[] | null {
  const [held, setHeld] = useState<{ readonly of: string; readonly all: readonly SnapshotInfo[] } | null>(null);
  const path = project === null || run === undefined ? null : storePath(project.folder, run);
  const wanted = useRef(path);
  wanted.current = path;
  useEffect(() => {
    if (path === null || snapshots === undefined) return;
    void openStore({ route: 'local', path }).then((r) => {
      // an answer for fewer snapshots than there are now still counts: a run may store faster than it is read
      if (r.ok && wanted.current === path) setHeld((h) => (h?.of === path && h.all.length >= r.result.snapshots.length ? h : { of: path, all: r.result.snapshots }));
    });
  }, [path, snapshots]);
  return held !== null && held.of === path ? held.all : null;
}

/** Takes a time and goes to the stored moment nearest to it. */
export function GoToTime({ sim, moments, at, go }: { readonly sim: SimTime; readonly moments: readonly SnapshotInfo[]; readonly at: number; readonly go: (snapshot: number) => void }) {
  const [text, setText] = useState('');
  const [wrong, setWrong] = useState(false);
  const [near, setNear] = useState<{ readonly snapshot: number; readonly says: string } | null>(null);
  return (
    <form
      className="sc-goto"
      onSubmit={(e) => {
        e.preventDefault();
        const t = typedTime(text, sim.unit);
        const i = t === null ? -1 : nearestTo(moments.map((m) => m.time), t);
        setWrong(i < 0);
        if (t === null || i < 0) return;
        const [asked, stored] = [inUnit(t, sim.unit), inUnit(moments[i]!.time, sim.unit)];
        setNear(asked === stored ? null : { snapshot: i, says: `${asked} is not stored, ${stored} is the nearest` });
        setText('');
        go(i);
      }}
    >
      <TextField
        label={`Go to, ${sim.unit.name}`}
        value={text}
        onChange={(v) => {
          setText(v);
          setWrong(false);
        }}
        isInvalid={wrong}
        validationBehavior="aria"
        errorMessage="Give a time, such as 2.5 or 300 us."
      />
      {near !== null && near.snapshot === at && (
        <span role="status">
          <SlotGlance>{near.says}</SlotGlance>
        </span>
      )}
    </form>
  );
}
