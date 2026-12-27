// F-1423 (ADR 1552 D5 to D8): the clock under a window of a scene or of curves, what the page and the person share of it, and
// "Follow Claude".
import { useCallback, useEffect, useLayoutEffect, useMemo, useReducer, useRef, useState } from 'react';
import { fmtGlance } from '../../shared/glance.js';
import type { ProjectView } from '../../shared/project.js';
import { holds, type Stage, type StageClock, type StageCommand } from '../../shared/stage.js';
import type { SceneWindow, WindowOutcome } from '../../shared/windows.js';
import { runAction, runActionAvailability, runActionConfirmation, sendStage } from '../project/door.js';
import { Confirm } from '../runs/RunControls.js';
import { Button, IconButton, Select, Slider, Toggle } from '../ui/index.js';
import { IconToggle } from '../ui/IconToggle.js';
import { SlotException, SlotGlance } from '../ui/slots.js';
import { Hand } from './hand.js';
import { momentWords, simTime } from './simtime.js';
import { GoToTime, TimeNow, useMoments, usePace } from './TimeNow.js';

/** Where the person has put the clock. */
export interface ClockAt {
  readonly snapshot: number;
  readonly mode: StageClock['mode'];
}

/** What a page shows at one instant. */
export interface Shown {
  readonly win: SceneWindow | undefined;
  readonly stage: Stage | undefined;
}

/**
 * The state a page shows: the last one of the engine once the page has read what it needs for it (`loaded`), all windows
 * have, and no touch of the person is ahead of the engine. `flip` puts the picture to it in the same frame.
 */
export function useShown(name: string, win: SceneWindow | undefined, stage: Stage | undefined, loaded: boolean, flip?: () => void) {
  const [shown, setShown] = useState<Shown>({ win: undefined, stage: undefined });
  const [, again] = useReducer((n: number) => n + 1, 0);
  // the commands of one page go to the engine in the order of the touches
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const send = useCallback(
    (c: StageCommand): Promise<WindowOutcome> => {
      const r = queue.current.then(() => sendStage(name, c));
      queue.current = r;
      return r;
    },
    [name],
  );
  const clock = useMemo(() => new Hand<ClockAt>(send, again), [send]);
  const place = useMemo(() => new Hand<readonly [number, number, number]>(send, again), [send]);

  const n = stage?.n;
  const told = useRef<number | undefined>(undefined);
  useEffect(() => {
    if (!loaded || n === undefined || told.current === n) return;
    told.current = n;
    void sendStage(name, { what: 'ready', n });
  }, [name, loaded, n]);

  const may = loaded && !clock.ahead && (!stage || stage.shown >= stage.n);
  const put = useRef(flip);
  put.current = flip;
  useLayoutEffect(() => {
    if (!may) return;
    put.current?.();
    setShown((s) => (JSON.stringify(s) === JSON.stringify({ win, stage }) ? s : { win, stage }));
    const a = clock.settled(n);
    const b = place.settled(n);
    if (a || b) again();
  });
  return { shown, send, clock, place };
}

const SPEEDS = [1, 2, 5, 10, 20];

/** What the person holds goes back to Claude; only there while they hold something. */
export function FollowClaude({ name, stage, send }: { readonly name: string; readonly stage: Stage | undefined; readonly send: (c: StageCommand) => Promise<WindowOutcome> }) {
  const [refused, setRefused] = useState<string | null>(null);
  if (!holds(stage, name)) return null;
  return (
    <>
      <Button variant="primary" onPress={() => void send({ what: 'give', control: 'all' }).then((r) => setRefused(r.ok ? null : r.message))}>
        Follow Claude
      </Button>
      {refused !== null && <SlotException text={refused} />}
    </>
  );
}

/** ADR 1556 D3, D4: each control that a request gave back, in the engine's words, until the person has answered. */
export function TakenBack({ stage, send }: { readonly stage: Stage | undefined; readonly send: (c: StageCommand) => Promise<WindowOutcome> }) {
  const [refused, setRefused] = useState<string | null>(null);
  const all = stage?.taken ?? [];
  if (all.length === 0) return null;
  const answer = (what: 'seen' | 'back', id: number) => void send({ what, id }).then((r) => setRefused(r.ok ? null : r.message));
  return (
    <div className="sc-taken" role="status">
      {all.map((t) => (
        <div key={t.id} data-taken={t.id} data-controls={t.controls.join()}>
          <span data-words="data">{t.says}</span>
          <Button onPress={() => answer('seen', t.id)}>Seen</Button>
          <Button variant="primary" onPress={() => answer('back', t.id)}>
            Take it back
          </Button>
        </div>
      ))}
      {refused !== null && <SlotException text={refused} />}
    </div>
  );
}

/** Stop, with its question, for a run that can be stopped: in the clock and in a chart (F-1532). */
export function StopRun({ run, project }: { readonly run: string; readonly project: ProjectView | null }) {
  const [asking, setAsking] = useState(false);
  const [refused, setRefused] = useState<string | null>(null);
  const stoppable = project !== null && runActionAvailability('project.stop_run', { run }, project).available && project.runs.items.some((r) => r.id === run);
  const words = asking && project ? runActionConfirmation('project.stop_run', { run }, project) : null;
  return (
    <>
      {stoppable && (
        <Button icon="close" onPress={() => setAsking(true)}>
          Stop…
        </Button>
      )}
      {refused !== null && <SlotException text={refused} />}
      {words && (
        <Confirm
          words={words}
          onKeep={() => setAsking(false)}
          onConfirm={() => {
            setAsking(false);
            void runAction('project.stop_run', { run }).then((r) => setRefused(r.ok ? null : r.failure.problem));
          }}
        />
      )}
    </>
  );
}

export function ClockBar({ shown, stage, project, hand }: { readonly shown: Stage | undefined; readonly stage: Stage | undefined; readonly project: ProjectView | null; readonly hand: Hand<ClockAt> }) {
  const [rate, setRate] = useState<number | null>(null);
  const [loop, setLoop] = useState<boolean | null>(null);
  const c = shown?.clock;
  const { run, snapshots } = c ?? {};
  const sim = simTime(project, run, c?.x, c?.time ?? null);
  const pace = usePace(sim);
  const moments = useMoments(project, run, snapshots);
  if (!c || run === undefined || snapshots === undefined || c.snapshot === undefined) return null;
  const at: ClockAt = hand.at ?? { snapshot: c.snapshot, mode: c.mode };
  const playing = at.mode === 'playing';
  // a replay of Claude's is said as it is; what the person chose is for theirs
  const claudes = playing && hand.at === null && !stage?.held.clock;
  const speed = (claudes ? null : rate) ?? c.rate ?? 1;
  const round = (claudes ? null : loop) ?? c.loop ?? false;
  const seek = (snapshot: number) => hand.touch({ what: 'seek', run, snapshot }, { snapshot, mode: 'held' });
  const play = (r: number, l: boolean) => hand.touch({ what: 'play', run, rate: r, loop: l }, { snapshot: at.snapshot, mode: 'playing' });
  const own = at.snapshot === c.snapshot && c.step !== undefined && c.time !== undefined;
  // while the slider is dragged, the moment under it
  const now = own ? { time: c.time!, step: c.step! } : moments?.[at.snapshot];
  const rates = [...new Set([...SPEEDS, speed])].sort((a, b) => a - b);
  return (
    <div className="sc-clock" role="group" aria-label="Time" data-mode={at.mode} data-snapshot={at.snapshot} data-of={snapshots} data-run={run} data-time={own ? c.time : undefined} data-step={own ? c.step : undefined} data-hand={hand.at !== null}>
      {now && <TimeNow sim={sim} time={now.time} step={now.step} pace={pace} />}
      {/* a pause is at what the person sees */}
      <IconButton icon={playing ? 'pause' : 'play'} label={playing ? 'Pause' : 'Play'} onPress={() => (playing ? seek(at.snapshot) : play(speed, round))} />
      <Slider label="Snapshot" className="sc-slider" minValue={1} maxValue={Math.max(1, snapshots)} step={1} value={at.snapshot + 1} onChange={(v) => seek(v - 1)} isDisabled={snapshots < 2} />
      <span className="sc-time">
        {own && c.between && (
          <span className="sc-between" data-between={c.between.map((b) => b.snapshot).join()}>
            <SlotGlance>
              {momentWords(sim, c.asked ?? {})} is between {c.between.map((b) => momentWords(sim, b)).join(' and ')}
            </SlotGlance>
          </span>
        )}
      </span>
      {sim.kind === 'time' && moments !== null && <GoToTime sim={sim} moments={moments} at={at.snapshot} go={seek} />}
      <Select
        aria-label="Snapshots a second"
        options={rates.map((r) => ({ id: String(r), label: `${fmtGlance(r)}/s`, glance: true }))}
        selected={String(speed)}
        onChange={(id) => {
          setRate(Number(id));
          if (playing) play(Number(id), round);
        }}
      />
      <IconToggle
        icon="rerun"
        label="Loop"
        isSelected={round}
        onChange={(on) => {
          setLoop(on);
          if (playing) play(speed, on);
        }}
      />
      <Toggle isSelected={at.mode === 'live'} onChange={(on) => (on ? hand.touch({ what: 'live', run }, { snapshot: snapshots - 1, mode: 'live' }) : seek(at.snapshot))}>
        Live
      </Toggle>
      {hand.refused !== null && <SlotException text={hand.refused} />}
      <StopRun run={run} project={project} />
    </div>
  );
}
