// The case settings page at #/settings and #/settings/<session>: the header band with the session in use, the
// schema-driven surface for that session, and the disclaimer footer. It reads the engine's schema once per service
// instance (settings.schema), lists the service's sessions (session.list), makes a session from the engine's defaults
// (session.create), and passes the service's events on to the surface so a change made by another writer shows.
// Loaded on demand from main.tsx.: undo and redo of the session's edits in the header band, and Close session,
// which cannot be undone, asks first in words that name what is lost.: when the
// session holds case-editor changes not saved, Close session asks with the shared save-or-discard prompt
// (../case/closeGuard.tsx: Save and close, Close and lose them, Keep editing) instead of that question.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { ServiceEventBatch, ServiceState } from '../../shared/service.js';
import { arr, obj, str } from '../../shared/json.js';
import { dispatch, history, watchEvents, watchServiceState } from '../actions/index.js';
import { NO_INVERSE, statusFacts } from '../../shared/actions/loss.js';
import { DecisionPanel } from '../history/DecisionPanel.js';
import { UndoControls } from '../history/UndoControls.js';
import { Button, IconButton, Quiet, Select } from '../ui/index.js';
import { caseModel, type CaseModel } from './schema.js';
import { SettingsSurface } from './SettingsSurface.js';
import { STUDIO_SETTINGS_HASH } from '../studio-settings/hash.js';
import { confirmClose } from '../case/closeGuard.js';
import { caseDoor } from '../case/door.js';
import './settings.css';
import { lifetime } from '../../shared/lifetime.js';

export const SETTINGS_HASH = '#/settings';

/** The session named by the location hash, or null. */
function sessionFromHash(hash: string): string | null {
  const m = /^#\/settings\/(.+)$/.exec(hash);
  return m?.[1] ? decodeURIComponent(m[1]) : null;
}

const STATE_KINDS = new Set(['created', 'initialized', 'started', 'paused', 'resumed', 'stopped', 'finished', 'error', 'closed', 'chunk_done']);

interface SessionRow {
  readonly session: string;
  readonly state: string;
}

const choose = (id: string) => {
  location.hash = `${SETTINGS_HASH}/${encodeURIComponent(id)}`;
};

/** The session named by the location hash, followed. */
function useHashSession(): string | null {
  const [session, setSession] = useState<string | null>(() => sessionFromHash(location.hash));
  useEffect(() => {
    const onHash = () => setSession(sessionFromHash(location.hash));
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);
  return session;
}

/** The engine's case schema and the service's sessions, read once per service instance (a restarted service may be another engine version). */
function useSchemaAndSessions(connected: boolean, instance: number) {
  const [model, setModel] = useState<CaseModel | null>(null);
  const [schemaError, setSchemaError] = useState<string | null>(null);
  const [sessions, setSessions] = useState<readonly SessionRow[] | null>(null);

  const listSessions = useCallback(async () => {
    const r = await dispatch('session.list', {});
    if (r.ok) setSessions(arr(obj(r.result)['sessions']).map(obj).map((x) => ({ session: str(x['session']), state: str(x['state']) })));
  }, []);

  useEffect(() => {
    if (!connected) return;
    const life = lifetime();
    void dispatch('settings.schema', { ui: true }).then((r) => {
      if (!life.alive()) return;
      if (!r.ok) {
        setSchemaError(r.error.message);
        return;
      }
      try {
        setModel(caseModel(r.result));
        setSchemaError(null);
      } catch (e) {
        setSchemaError(e instanceof Error ? e.message : String(e));
      }
    });
    void listSessions();
    return () => {
      life.end();
    };
  }, [connected, instance, listSessions]);
  return { model, schemaError, sessions, listSessions };
}

/** What a batch of the service's events changed for the session shown: its settings, its run state, the list of sessions. */
function batchChanges(batch: ServiceEventBatch, session: string | null): { settings: boolean; state: boolean; list: boolean } {
  const missed = batch.missed > 0;
  const mine = batch.events.filter((e) => e.session === session);
  return {
    settings: missed || mine.some((e) => e.kind === 'setting_changed'),
    state: missed || mine.some((e) => STATE_KINDS.has(e.kind)),
    list: missed || batch.events.some((e) => e.kind === 'created' || e.kind === 'closed'),
  };
}

// the service's events: settings changes of the session in use (from anyone), run states, sessions made and closed.
// One subscription per connection and service instance, whatever session is shown: the listener
// reads the session through a reference. Subscribing again at each change of session left an interval in which a
// batch the main process had already posted to the old subscription found no listener here and was lost, and with it
// the `created` of the session Redo had just made, so the page kept saying that session was not on the service.
function useEpochs(connected: boolean, instance: number, session: string | null, listSessions: () => Promise<void>) {
  const [epochs, setEpochs] = useState({ settings: 0, state: 0 });
  const shown = useRef(session);
  shown.current = session;
  useEffect(() => {
    if (!connected) return;
    let stop: (() => void) | null = null;
    const life = lifetime();
    void watchEvents((batch) => {
      const { settings, state, list } = batchChanges(batch, shown.current);
      if (settings || state) setEpochs((x) => ({ settings: x.settings + (settings ? 1 : 0), state: x.state + (state ? 1 : 0) }));
      if (list) void listSessions();
    }).then((r) => {
      if (!r.ok) return;
      if (life.alive()) stop = r.result;
      else r.result();
    });
    return () => {
      life.end();
      stop?.();
    };
  }, [connected, instance, listSessions]);
  return epochs;
}

/** New session, and Close session with the question of what it loses. */
function useSessionActions(listSessions: () => Promise<void>) {
  const [createError, setCreateError] = useState<string | null>(null);
  /** Close session asked: what closing loses, in words. */
  const [closing, setClosing] = useState<{ session: string; loss: string } | null>(null);
  const [closeError, setCloseError] = useState<string | null>(null);

  const create = async () => {
    setCreateError(null);
    const r = await dispatch('session.create', {});
    if (!r.ok) {
      setCreateError(r.error.message);
      return;
    }
    const id = obj(r.result)['session'];
    if (typeof id === 'string') {
      await listSessions();
      choose(id);
    }
  };

  const close = async (id: string) => {
    setClosing(null);
    const r = await dispatch('session.close', { session: id });
    if (!r.ok && r.error.code !== 1001) {
      setCloseError(r.error.message);
      return;
    }
    await listSessions();
    location.hash = SETTINGS_HASH;
  };

  const askClose = async (id: string) => {
    setCloseError(null);
    // Unsaved case edits of this session are asked about by the shared prompt; a choice there is the answer
    const guard = await confirmClose({ kind: 'session', session: id });
    if (guard === 'cancel') return;
    if (guard !== 'clean') {
      await close(id);
      await caseDoor.forget(id);
      return;
    }
    const st = await dispatch('run.status', { session: id });
    const facts = { ...(st.ok ? statusFacts(st.result) : {}), edits: history().view(id).titles };
    setClosing({ session: id, loss: NO_INVERSE['session.close']({ session: id }, facts) ?? '' });
  };
  return { create, createError, close, askClose, closing, setClosing, closeError, setCloseError };
}

type SessionActions = ReturnType<typeof useSessionActions>;

export default function SettingsPage() {
  const [service, setService] = useState<ServiceState | null>(null);
  useEffect(() => watchServiceState(setService), []);
  const session = useHashSession();
  const connected = service?.status === 'connected';
  const { model, schemaError, sessions, listSessions } = useSchemaAndSessions(connected, service?.instance ?? 0);
  const epochs = useEpochs(connected, service?.instance ?? 0, session, listSessions);
  const acts = useSessionActions(listSessions);
  const known = session !== null && sessions !== null && sessions.some((s) => s.session === session);

  const surface =
    connected && known && model !== null ? (
      <SettingsSurface model={model} session={session} address={service.address} settingsEpoch={epochs.settings} stateEpoch={epochs.state} />
    ) : null;

  return (
    <div className="st-page">
      <TopBar service={service} sessions={sessions} session={session} known={known} acts={acts} />
      <CloseQuestions acts={acts} />
      {/* the surface renders its own three columns; the states before it fill the body */}
      {surface ?? (
        <div className="st-body st-body--single">
          <BeforeSurface service={service} schemaError={schemaError} ready={model !== null && sessions !== null} sessions={sessions ?? []} session={session} acts={acts} />
        </div>
      )}
      <footer className="st-foot">
        <span data-words="disclaimer">
          rcfd is early-stage software. It is not validated for engineering decisions or for safety-critical use, and it
          comes with no warranty.
        </span>
        <Quiet>Values, defaults, ranges and messages come from the engine's schema and replies.</Quiet>
      </footer>
    </div>
  );
}

/** Why the connection is not there, in words. */
function serviceWords(service: ServiceState | null): string {
  if (service === null) return 'Reading the connection state.';
  const error = service.lastError ? `: ${service.lastError}` : '';
  switch (service.status) {
    case 'off':
      return `This Studio has no rcfd service${error || '.'} To use one started elsewhere, start the Studio with --service host:port.`;
    case 'waiting':
      return 'The rcfd service starts when a project is opened. Open a project folder first.';
    default:
      return `The connection is ${service.status}${error}. The settings appear when it is back.`;
  }
}

/** The page's body before the surface: not connected, the schema not read, or no session chosen. */
function BeforeSurface(p: { service: ServiceState | null; schemaError: string | null; ready: boolean; sessions: readonly SessionRow[]; session: string | null; acts: SessionActions }) {
  if (p.service?.status !== 'connected') {
    return (
      <div className="st-empty" role="status" data-words="exception">
        <h2>{p.service?.status === 'off' ? 'No rcfd service' : 'Not connected to the rcfd service'}</h2>
        <p>{serviceWords(p.service)}</p>
      </div>
    );
  }
  if (p.schemaError) {
    return (
      <div className="st-empty" role="status" data-words="exception">
        <h2>The case schema could not be read</h2>
        <p>The engine answered: {p.schemaError}</p>
      </div>
    );
  }
  if (!p.ready) {
    return (
      <div className="st-empty" role="status">
        <h2>Reading the case schema from the engine</h2>
      </div>
    );
  }
  return <ChooseSession sessions={p.sessions} session={p.session} acts={p.acts} />;
}

function ChooseSession({ sessions, session, acts }: { sessions: readonly SessionRow[]; session: string | null; acts: SessionActions }) {
  return (
    <div className="st-empty">
      <h2>{session === null ? 'Choose a session' : `Session ${session} is not on the service`}</h2>
      <p>
        Settings belong to a session of the rcfd service. Pick one the service holds, or make a new one from the
        engine's defaults.
      </p>
      {sessions.length > 0 && (
        <ul className="st-session-list" aria-label="Sessions of the service">
          {sessions.map((s) => (
            <li key={s.session}>
              <Button onPress={() => choose(s.session)}>Open {s.session}</Button>
              <span>{s.state}</span>
            </li>
          ))}
        </ul>
      )}
      <Button variant="primary" icon="plus" onPress={() => void acts.create()}>
        New session from defaults
      </Button>
      {acts.createError && <p className="st-key-error">The engine answered: {acts.createError}</p>}
    </div>
  );
}

function TopBar(p: { service: ServiceState | null; sessions: readonly SessionRow[] | null; session: string | null; known: boolean; acts: SessionActions }) {
  const { service, sessions, session, acts } = p;
  const connected = service?.status === 'connected';
  const options = useMemo(() => (sessions ?? []).map((s) => ({ id: s.session, label: `${s.session} (${s.state})` })), [sessions]);
  const where = service ? `Service ${service.status}${service.address ? `, ${service.address}` : ''}` : '';
  return (
    <header className="st-top">
      <div className="st-brand">
        rcfd <span>Studio</span>
      </div>
      <h1 className="st-title">Case settings</h1>
      <div className="st-top-right">
        {/* A connected service is the normal state and is said to readers; any other state is shown */}
        {service && !connected ? (
          <span className="st-conn" data-words="exception">
            {where}
          </span>
        ) : (
          <Quiet>{where}</Quiet>
        )}
        {connected && options.length > 0 && (
          <Select aria-label="Session" valueWords="data" options={options} selected={p.known ? session : null} onChange={choose} onBand placeholder="Choose a session" />
        )}
        {connected && (
          <Button variant="ghost" icon="plus" onPress={() => void acts.create()}>
            New session
          </Button>
        )}
        {connected && p.known && session !== null && <IconButton variant="ghost" icon="close" label="Close session" onPress={() => void acts.askClose(session)} />}
        {connected && <UndoControls scope={session} onRenamed={(_from, to) => choose(to)} />}
        {/* The Studio's settings (the theme among them), an icon with no word at rest */}
        <IconButton
          variant="ghost"
          icon="settings"
          label="Settings"
          onPress={() => {
            location.hash = STUDIO_SETTINGS_HASH;
          }}
        />
      </div>
    </header>
  );
}

function CloseQuestions({ acts }: { acts: SessionActions }) {
  const { closing, closeError, setClosing, setCloseError } = acts;
  return (
    <>
      {closing && (
        <DecisionPanel
          title={`Close session ${closing.session}?`}
          onCancel={() => setClosing(null)}
          choices={[
            { label: 'Keep the session', onPress: () => setClosing(null), safe: true },
            { label: `Close ${closing.session} and lose it`, onPress: () => void acts.close(closing.session) },
          ]}
        >
          <p>{closing.loss}</p>
        </DecisionPanel>
      )}
      {closeError && (
        <DecisionPanel title="Failed to close the session" failed onCancel={() => setCloseError(null)} choices={[{ label: 'Dismiss', onPress: () => setCloseError(null), safe: true }]}>
          <p>The engine answered: {closeError}</p>
        </DecisionPanel>
      )}
    </>
  );
}
