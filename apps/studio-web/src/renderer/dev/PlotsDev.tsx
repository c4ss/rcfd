// The plots' development view at #/dev/plots, loaded on demand: the residual plot and the monitor chart of one
// session of the connected service, the way the time panel will hold them (DESIGN.md Layout: the monitor column is
// 380px), with a few run controls to make a session and drive it, and the feed's counters. Every call goes through the
// action door. Not a product surface: places the plots in the time panel and picks the run.
//
//   #/dev/plots                         the sessions of the service; pick one
//   #/dev/plots?session=s1              open on session s1
//   #/dev/plots?case=cases/x.toml       the case file the "New session" button uses (inside the service's sandbox)
import { useCallback, useEffect, useMemo, useState } from 'react';
import { dispatch, watchEvents, watchServiceState } from '../actions/index.js';
import type { ServiceState } from '../../shared/service.js';
import { MonitorPlot, ResidualPlot, runKey, useRunFeed, type RunRef } from '../plots/index.js';
import { pictogramOf } from '../plots/words.js';
import { Button, Select, STATE_WORD, StateMark, StatePictogram, TextField } from '../ui/index.js';
import { Provenance, sessionIterationValue } from '../provenance/index.js';
import './plots-dev.css';
import { lifetime } from '../../shared/lifetime.js';
import { arr, obj, str } from '../../shared/json.js';

interface SessionRow {
  readonly session: string;
  readonly state: string;
}

function query(): URLSearchParams {
  const h = location.hash;
  const q = h.indexOf('?');
  return new URLSearchParams(q >= 0 ? h.slice(q + 1) : '');
}

/** The service's sessions, listed again on every event but iterations. */
function useSessions(connected: boolean, instance: number) {
  const [sessions, setSessions] = useState<SessionRow[]>([]);
  const listSessions = useCallback(async () => {
    const r = await dispatch('session.list', {});
    if (r.ok) setSessions(arr(obj(r.result)['sessions']).map(obj).map((x) => ({ session: str(x['session']), state: str(x['state']) })));
  }, []);
  useEffect(() => {
    if (!connected) return;
    void listSessions();
    let stop: (() => void) | null = null;
    const life = lifetime();
    void watchEvents((b) => {
      if (b.events.some((e) => e.kind !== 'iteration')) void listSessions();
    }).then((r) => {
      if (!life.alive() && r.ok) r.result();
      else if (r.ok) stop = r.result;
    });
    return () => {
      life.end();
      stop?.();
    };
  }, [connected, instance, listSessions]);
  return { sessions, listSessions };
}

/** The session chosen: ?session= at first, and a new ?session= in the address opens that session. */
function useSelected() {
  const [selected, setSelected] = useState<string | null>(() => query().get('session'));
  useEffect(() => {
    const onHash = () => {
      const q = query().get('session');
      if (q) setSelected(q);
    };
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);
  return [selected, setSelected] as const;
}

type Reply = Awaited<ReturnType<typeof dispatch>>;

const RUN_BUTTONS: readonly (readonly [string, string, (session: string) => Promise<Reply>])[] = [
  ['Initialize', 'Initialize', (session) => dispatch('run.initialize', { session })],
  ['Step', 'Step 20', (session) => dispatch('run.step', { session, count: 20 })],
  ['Start', 'Start', (session) => dispatch('run.start', { session })],
  ['Stop', 'Stop', (session) => dispatch('run.stop', { session })],
];

export default function PlotsDev() {
  const [service, setService] = useState<ServiceState | null>(null);
  useEffect(() => watchServiceState(setService), []);
  const connected = service?.status === 'connected';
  const instance = service?.instance ?? 0;
  const { sessions, listSessions } = useSessions(connected, instance);
  const [selected, setSelected] = useSelected();
  const [casePath, setCasePath] = useState(() => query().get('case') ?? 'cases/cavity-re100.toml');
  const [message, setMessage] = useState<string | null>(null);

  const run: RunRef | null = useMemo(() => (connected && selected ? { instance, session: selected } : null), [connected, instance, selected]);

  const act = (what: string, call: () => Promise<Reply>) => {
    setMessage(null);
    void call().then((r) => {
      if (!r.ok) setMessage(`${what} failed: ${r.error.message}`);
      void listSessions();
    });
  };
  const create = () =>
    act('New session', async () => {
      const r = await dispatch('session.create', { path: casePath });
      const id = r.ok ? obj(r.result)['session'] : undefined;
      if (typeof id === 'string') setSelected(id);
      return r;
    });
  const onSession = (what: string, call: (session: string) => Promise<Reply>) => () => {
    if (selected) act(what, () => call(selected));
  };

  return (
    <main className="plots-dev" aria-labelledby="plots-dev-title">
      <header className="plots-dev-head">
        <h1 id="plots-dev-title">Plots</h1>
        <p>Development view: the residual plot and the monitor chart of one session, from the connected service.</p>
      </header>

      <section className="plots-dev-bar" aria-label="Session">
        <span className="plots-dev-service" data-status={service?.status ?? 'unknown'}>
          Service: {service ? `${service.status}${service.address ? ` at ${service.address}` : ''}` : 'reading'}
        </span>
        <Select
          aria-label="Session"
          className="plots-dev-session"
          placeholder={sessions.length ? 'Pick a session' : 'No sessions'}
          options={sessions.map((r) => ({ id: r.session, label: `${r.session} · ${r.state}`, lead: <StatePictogram state={pictogramOf({ session: r.session, state: r.state })} size={12} /> }))}
          selected={selected}
          onChange={setSelected}
          isDisabled={!connected}
        />
        <TextField aria-label="Case file" className="plots-dev-case" value={casePath} onChange={setCasePath} isDisabled={!connected} />
        <Button variant="primary" icon="plus" onPress={create} isDisabled={!connected}>
          New session
        </Button>
        {RUN_BUTTONS.map(([what, label, call]) => (
          <Button key={what} onPress={onSession(what, call)} isDisabled={!selected}>
            {label}
          </Button>
        ))}
      </section>
      {message && (
        <p className="plots-dev-message" role="alert">
          {message}
        </p>
      )}

      {selected && run ? (
        <SessionPlots session={selected} run={run} />
      ) : (
        <p className="plots-dev-none">{connected ? 'Pick a session, or make one from a case file of the service’s sandbox.' : 'No service connected: the plots need a running rcfd serve (the Studio starts its engine’s with the first project; --service attaches to another).'}</p>
      )}

      <footer className="plots-dev-foot">rcfd is early-stage software. It is not validated for engineering decisions or for safety-critical use, and it comes with no warranty.</footer>
    </main>
  );
}

function SessionPlots({ session: s, run }: { session: string; run: RunRef }) {
  const view = useRunFeed(run);
  const stats = view.feed?.stats;
  return (
    <section className="plots-dev-panel" aria-label={`Plots of session ${s}`} data-run={runKey(run)}>
      <div className="plots-dev-state">
        <StateMark state={pictogramOf(view.status)} label={`${STATE_WORD[pictogramOf(view.status)]} · ${view.status?.state ?? 'reading'}`} />
        {view.status?.simulation?.iteration !== undefined && (
          <span>
            iteration{' '}
            <Provenance subject={{ kind: 'session', source: sessionIterationValue({ session: s, iteration: view.status.simulation.iteration }) }}>
              {view.status.simulation.iteration}
            </Provenance>
          </span>
        )}
        {view.status?.state === 'failed' && view.status.error && <span className="plots-dev-fail">{view.status.error}</span>}
        {view.statusError && <span>run.status failed: {view.statusError}</span>}
      </div>
      <div className="plots-dev-plots">
        <ResidualPlot key={`r-${runKey(run)}`} session={s} feed={view.feed} status={view.status} height={150} />
        <MonitorPlot key={`m-${runKey(run)}`} session={s} feed={view.feed} status={view.status} height={64} />
      </div>
      {stats && (
        <p className="plots-dev-stats" data-testid="feed-stats" data-full={stats.full} data-increments={stats.increments} data-resyncs={stats.resyncs} data-first-fetch-ms={stats.firstFetchMs ?? ''}>
          monitors.get: {stats.full} whole, {stats.increments} increments, {stats.discovery} name lists, {stats.resyncs} resyncs
          {stats.firstFetchMs !== null && ` · first fetch ${stats.firstFetchMs.toFixed(1)} ms`}
          {stats.lastPollMs !== null && ` · last poll ${stats.lastPollMs.toFixed(1)} ms, ${stats.lastAdded} samples added`}
        </p>
      )}
    </section>
  );
}
