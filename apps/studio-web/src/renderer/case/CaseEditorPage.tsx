// The case editor: a case file of the open project
// opened into a service session, edited with the settings surface, checked and saved back through the engine.
// Loaded on demand from main.tsx for the routes of hash.ts.
//
// Every value, message, template and example name is the engine's. The session actions (session.create,
// session.close, settings.*, mesh.check) go through the dispatcher; the case-file actions (bind, save, new,
// duplicate, check the saved file) through the case port (door.ts), whose main-process side calls the engine's project
// server (src/main/case/editor.ts). The mesh preview draws the session's mesh before any run.
import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import type { CaseDoorState, CaseSources, CaseStatus } from '../../shared/case.js';
import type { ProjectState } from '../../shared/project.js';
import type { ServiceState } from '../../shared/service.js';
import { dispatch, watchEvents, watchServiceState } from '../actions/index.js';
import { watchProjectState } from '../project/door.js';
import { caseModel, type CaseModel } from '../settings/schema.js';
import { EngineRecovery } from '../help/Recovery.js';
import { SettingsSurface } from '../settings/SettingsSurface.js';
import { UndoControls } from '../history/UndoControls.js';
import { Button, IconButton, Quiet, SegmentedToggle, Select, StatePictogram, TextField } from '../ui/index.js';
import { caseDoor } from './door.js';
import { caseHash, caseRoute, replaceHash, type CaseRoute } from './hash.js';
import { openCase, openCaseFile, type OpenFailure } from './open.js';
import { caseAction, CasePanel, clock, fileName, FileStateWord } from './CasePanel.js';
import '../settings/settings.css';
import './case.css';
import { lifetime } from '../../shared/lifetime.js';

const STATE_KINDS = new Set(['created', 'initialized', 'started', 'paused', 'resumed', 'stopped', 'finished', 'error', 'closed', 'chunk_done']);

const goTo = (hash: string) => {
  location.hash = hash;
};

function useRoute(): CaseRoute | null {
  const [route, setRoute] = useState(() => caseRoute(location.hash));
  useEffect(() => {
    const on = () => setRoute(caseRoute(location.hash));
    window.addEventListener('hashchange', on);
    return () => window.removeEventListener('hashchange', on);
  }, []);
  return route;
}

function useProject(): ProjectState | null {
  const [s, setS] = useState<ProjectState | null>(null);
  useEffect(() => watchProjectState(setS), []);
  return s;
}

/** The connection and the engine's schema, once per service instance. */
function useEngine(): { service: ServiceState | null; model: CaseModel | null; schemaError: string | null } {
  const [service, setService] = useState<ServiceState | null>(null);
  const [model, setModel] = useState<CaseModel | null>(null);
  const [schemaError, setSchemaError] = useState<string | null>(null);
  useEffect(() => watchServiceState(setService), []);
  const connected = service?.status === 'connected';
  const instance = service?.instance ?? 0;
  useEffect(() => {
    if (!connected) return;
    const life = lifetime();
    void dispatch('settings.schema', { ui: true }).then((r) => {
      if (!life.alive()) return;
      if (!r.ok) { setSchemaError(r.error.message); return; }
      try {
        setModel(caseModel(r.result));
        setSchemaError(null);
      } catch (e) {
        setSchemaError(e instanceof Error ? e.message : String(e));
      }
    });
    return () => {
      life.end();
    };
  }, [connected, instance]);
  return { service, model, schemaError };
}

/** The page's title for a route other than the editor's. */
function routeTitle(route: CaseRoute | null): string {
  switch (route?.kind) {
    case 'new':
      return 'New case';
    case 'file':
      return 'Open a case file';
    case 'open':
      return `Opening ${fileName(route.path)}`;
    default:
      return 'Case editor';
  }
}

function RouteBody(p: { route: CaseRoute | null; project: ProjectState | null; engine: ReturnType<typeof useEngine>; setTitle: (t: string) => void; setStateWord: (n: ReactNode) => void }) {
  const { route, project } = p;
  switch (route?.kind) {
    case undefined:
    case 'index':
      return <IndexView project={project} />;
    case 'new':
      return <NewCaseView project={project} />;
    case 'file':
      return <FileOpenView />;
    case 'open':
      return <OpenView key={`${route.path}|${route.replaces ?? ''}`} path={route.path} replaces={route.replaces} />;
    case 'session':
      return <EditorView key={route.session} session={route.session} engine={p.engine} project={project} setTitle={p.setTitle} setStateWord={p.setStateWord} />;
  }
}

/** A connected service is the normal state and is said to readers; any other state is shown. */
function ServiceWord({ service }: { service: ServiceState | null }) {
  const words = service ? `Service ${service.status}${service.address ? `, ${service.address}` : ''}` : '';
  return service && service.status !== 'connected' ? (
    <span className="st-conn" data-words="exception">
      {words}
    </span>
  ) : (
    <Quiet>{words}</Quiet>
  );
}

export default function CaseEditorPage() {
  const route = useRoute();
  const project = useProject();
  const engine = useEngine();
  const [title, setTitle] = useState<string>('Case editor');
  const [stateWord, setStateWord] = useState<ReactNode>(null);

  const editing = route?.kind === 'session';
  useEffect(() => {
    if (!editing) {
      setTitle(routeTitle(route));
      setStateWord(null);
    }
  }, [editing, route]);

  return (
    <div className="st-page">
      <header className="st-top">
        <div className="st-brand">
          rcfd <span>Studio</span>
        </div>
        {/* The page's heading, for readers only (axe page-has-heading-one); the tab beside it shows the title */}
        <h1 className="sr-only">{title === 'Case editor' ? title : `Case editor: ${title}`}</h1>
        <div className="ce-tab" title={title} data-words={editing ? 'data' : undefined}>
          {title}
        </div>
        <div className="ce-top-actions">
          <Button variant="ghost" icon="back" onPress={() => goTo('')}>
            Project home
          </Button>
          {project?.project && route?.kind !== 'new' && (
            <Button variant="ghost" icon="plus" onPress={() => goTo(caseHash.new)}>
              New case
            </Button>
          )}
          {/* One case file outside a project: the icon, its name the tooltip */}
          <IconButton variant="ghost" icon="open-file" label="Open a case file outside a project…" onPress={() => goTo(caseHash.file)} />
        </div>
        <div className="st-top-right">
          {/* Undo and redo of this file's session edits; saving is the file's own step (hash guarded) */}
          {editing && <UndoControls scope={route.session} />}
          {stateWord}
          <ServiceWord service={engine.service} />
        </div>
      </header>
      <RouteBody route={route} project={project} engine={engine} setTitle={setTitle} setStateWord={setStateWord} />
      <footer className="st-foot">
        <span data-words="disclaimer">
          rcfd is early-stage software. It is not validated for engineering decisions or for safety-critical use, and it
          comes with no warranty.
        </span>
        <Quiet>The case file is read, checked and written by the engine.</Quiet>
      </footer>
    </div>
  );
}

function Single({ children }: { children: ReactNode }) {
  return <div className="st-body st-body--single">{children}</div>;
}

// ---- #/case: the sessions open on case files

function IndexView({ project }: { project: ProjectState | null }) {
  const [state, setState] = useState<CaseDoorState | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void caseDoor.state().then((r) => (r.ok ? setState(r.result) : setError(r.error.message)));
  }, []);
  return (
    <Single>
      <div className="st-empty">
        <h2>Case files open in the editor</h2>
        {error && <p className="st-key-error">{error}</p>}
        {state && state.bindings.length === 0 && (
          <p>
            No case file is open. Open one from the project home (Edit beside a case), or make a new case
            {project?.project ? '' : ' once a project is open'}.
          </p>
        )}
        {state && state.bindings.length > 0 && (
          <ul className="st-session-list" aria-label="Case files open in the editor">
            {state.bindings.map((b) => (
              <li key={b.session}>
                <Button onPress={() => goTo(caseHash.session(b.session))}>Edit {b.path}</Button>
                <span>
                  session {b.session}, opened {clock(b.openedAt)}
                </span>
              </li>
            ))}
          </ul>
        )}
        <div className="ce-row">
          {project?.project && (
            <Button variant="primary" icon="plus" onPress={() => goTo(caseHash.new)}>
              New case
            </Button>
          )}
          <Button icon="open-file" onPress={() => goTo(caseHash.file)}>
            Open a case file…
          </Button>
        </div>
      </div>
    </Single>
  );
}

// ---- #/case/file:, one case file outside a project

function FileOpenView() {
  const [failure, setFailure] = useState<OpenFailure | null>(null);
  const started = useRef(false);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void openCaseFile().then((r) => {
      if (r === null) { replaceHash(caseHash.index); return; }
      if (!r.ok) { setFailure(r.failure); return; }
      replaceHash(caseHash.session(r.session));
    });
  }, []);
  return (
    <Single>
      <div className="st-empty" role="status">
        {failure === null ? (
          <h2>Opening a case file</h2>
        ) : (
          <>
            <h2 className="ce-failed-title">
              <StatePictogram state="failed" />
              Failed to open the case file
            </h2>
            <OpenFailureText failure={failure} path="the file" />
            <div className="ce-row">
              <Button onPress={() => replaceHash(caseHash.index)}>Back</Button>
            </div>
          </>
        )}
      </div>
    </Single>
  );
}

// ---- #/case/open/<path>: opening a case file

function OpenView({ path, replaces }: { path: string; replaces: string | null }) {
  const [failure, setFailure] = useState<OpenFailure | null>(null);
  const started = useRef(false);
  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void openCase(path).then(async (r) => {
      if (!r.ok) { setFailure(r.failure); return; }
      if (replaces && replaces !== r.session) {
        await dispatch('session.close', { session: replaces });
        await caseDoor.forget(replaces);
      }
      replaceHash(caseHash.session(r.session));
    });
  }, [path, replaces]);
  return (
    <Single>
      <div className="st-empty" role="status">
        {failure === null ? (
          <h2>Opening {path}</h2>
        ) : (
          <>
            <h2 className="ce-failed-title">
              <StatePictogram state="failed" />
              Failed to open {path}
            </h2>
            <OpenFailureText failure={failure} path={path} />
            <div className="ce-row">
              <Button onPress={() => replaceHash(caseHash.open(path, replaces ?? undefined))}>Try again</Button>
              <Button variant="ghost" onPress={() => goTo('')}>
                Project home
              </Button>
            </div>
          </>
        )}
      </div>
    </Single>
  );
}

function OpenFailureText({ failure, path }: { failure: OpenFailure; path: string }) {
  if (failure.diagnostics.length > 0) {
    return (
      <>
        <p>The engine does not accept {path} as a case. Fix the file in a text editor, or ask Claude Code, then try again:</p>
        <ul className="st-diags" aria-label="Problems found by the engine">
          {failure.diagnostics.map((d, i) => (
            <li key={i}>
              <strong>
                {d.path || 'the file'}
                {d.line !== null ? `, line ${d.line}` : ''}
              </strong>
              <span>{d.message}</span>
            </li>
          ))}
        </ul>
      </>
    );
  }
  if (failure.code === 1004) {
    return (
      <p>
        The engine answered: {failure.message}. The solver service only reads files inside its sandbox; start the Studio with a
        service whose sandbox (RCFD_STUDIO_SERVICE_ROOT) holds the project folder, or none.
      </p>
    );
  }
  return (
    <>
      <p>The engine answered: {failure.message}</p>
      <EngineRecovery code={failure.code} />
    </>
  );
}

// ---- #/case/new

/** The engine's templates and shipped examples for a new case of the open project. */
function useSources(folder: string) {
  const [sources, setSources] = useState<CaseSources | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void caseDoor.sources().then((r) => (r.ok ? setSources(r.result) : setError(r.error.message)));
  }, [folder]);
  return { sources, error };
}

function NewCaseView({ project }: { project: ProjectState | null }) {
  const open = project?.project ?? null;
  if (!open) {
    return (
      <Single>
        <div className="st-empty">
          <h2>No project open</h2>
          <p>A new case is a file in the cases folder of a project. Open the project folder from the project home first.</p>
        </div>
      </Single>
    );
  }
  return (
    <Single>
      <NewCaseForm folder={open.folder} title={open.info?.name ?? open.folder} />
    </Single>
  );
}

type SourceKind = 'template' | 'example';

const listOf = (sources: CaseSources, k: SourceKind) => (k === 'template' ? sources.templates : sources.examples);

function NewCaseForm({ folder, title }: { folder: string; title: string }) {
  const { sources, error } = useSources(folder);
  const [kind, setKind] = useState<SourceKind>('template');
  const [from, setFrom] = useState<string | null>(null);
  const [name, setName] = useState('');
  const [busy, setBusy] = useState(false);
  const [refused, setRefused] = useState<string | null>(null);
  useEffect(() => {
    if (!sources) return;
    setFrom(sources.templates[0] ?? sources.examples[0] ?? null);
    if (sources.templates.length === 0) setKind('example');
  }, [sources]);
  const create = async () => {
    if (!from) return;
    setBusy(true);
    setRefused(null);
    const r = await caseDoor.create(name.trim(), { kind, name: from });
    setBusy(false);
    if (r.ok) goTo(caseHash.open(r.result.path));
    else setRefused(r.error.message);
  };
  return (
    <form
      className="ce-new"
      aria-labelledby="ce-new-title"
      onSubmit={(e) => {
        e.preventDefault();
        void create();
      }}
    >
      <h2 id="ce-new-title">New case in {title}</h2>
      <p>
        The engine writes the new file into cases/, checks it first and never replaces a file. It then opens here for
        editing.
      </p>
      {error && <p className="st-key-error">The engine answered: {error}</p>}
      {sources && (
        <>
          <TextField
            label="Case name"
            description={sources.nameHelp || undefined}
            value={name}
            onChange={setName}
            placeholder="my-cavity"
            autoFocus
            onKeyDown={(e) => {
              if (e.key === 'Escape' && name !== '') {
                e.preventDefault();
                setName('');
              }
            }}
          />
          <SourceFields sources={sources} kind={kind} setKind={setKind} from={from} setFrom={setFrom} />
          <div className="ce-row">
            <Button variant="primary" icon="plus" type="submit" isDisabled={busy || !from || name.trim() === ''}>
              {busy ? 'Making the case' : 'Make the case'}
            </Button>
            {name.trim() === '' && <span className="st-small">Type a name first.</span>}
          </div>
          {refused && (
            <p className="ce-refused" role="alert" data-words="exception">
              <StatePictogram state="failed" />
              <span>Failed: {refused}</span>
            </p>
          )}
          <p className="st-small">From Claude Code: the project tool {caseAction('case.new')?.mcp}.</p>
        </>
      )}
    </form>
  );
}

/** Where the new case starts from: a template or a shipped example, and which. */
function SourceFields(p: { sources: CaseSources; kind: SourceKind; setKind: (k: SourceKind) => void; from: string | null; setFrom: (f: string | null) => void }) {
  const { sources, kind } = p;
  return (
    <>
      <div className="ce-field">
        <span className="ui-label" aria-hidden="true">
          Start from
        </span>
        <SegmentedToggle
          aria-label="Start from"
          options={[
            { id: 'template', label: `A template (${sources.templates.length})` },
            { id: 'example', label: `A shipped example (${sources.examples.length})` },
          ]}
          selected={kind}
          onChange={(k) => {
            const next: SourceKind = k === 'example' ? 'example' : 'template';
            p.setKind(next);
            p.setFrom(listOf(sources, next)[0] ?? null);
          }}
        />
        <span className="st-small">{kind === 'template' ? sources.templateHelp : sources.exampleHelp}</span>
      </div>
      <Select
        label={kind === 'template' ? 'Template' : 'Shipped example'}
        options={listOf(sources, kind).map((x) => ({ id: x, label: x }))}
        selected={p.from}
        onChange={p.setFrom}
        placeholder="Choose one"
      />
    </>
  );
}

// ---- #/case/<session>: the editor

interface EditorProps {
  session: string;
  engine: ReturnType<typeof useEngine>;
  project: ProjectState | null;
  setTitle: (t: string) => void;
  setStateWord: (n: ReactNode) => void;
}

/** The case file's state from the main process, read again on each change of its settings or of the file. */
function useCaseStatus(session: string, settingsEpoch: number) {
  const [status, setStatus] = useState<CaseStatus | null>(null);
  const [statusError, setStatusError] = useState<{ code: unknown; message: string } | null>(null);
  const refresh = useCallback(async () => {
    const r = await caseDoor.status(session);
    if (r.ok) {
      setStatus(r.result);
      setStatusError(null);
    } else {
      setStatusError(r.error);
    }
  }, [session]);
  useEffect(() => {
    void refresh();
  }, [refresh, settingsEpoch]);
  return { status, statusError, refresh };
}

/** The service's events of this session: its settings (from any writer) and its run state. */
function useSessionEpochs(connected: boolean, instance: number | undefined, session: string) {
  const [epochs, setEpochs] = useState({ settings: 0, state: 0 });
  useEffect(() => {
    if (!connected) return;
    let stop: (() => void) | null = null;
    const life = lifetime();
    void watchEvents((batch) => {
      const mine = batch.events.filter((e) => e.session === session);
      const settings = batch.missed > 0 || mine.some((e) => e.kind === 'setting_changed');
      const state = batch.missed > 0 || mine.some((e) => STATE_KINDS.has(e.kind));
      if (settings || state) setEpochs((x) => ({ settings: x.settings + (settings ? 1 : 0), state: x.state + (state ? 1 : 0) }));
    }, session).then((r) => {
      if (!r.ok) return;
      if (life.alive()) stop = r.result;
      else r.result();
    });
    return () => {
      life.end();
      stop?.();
    };
  }, [connected, instance, session]);
  return epochs;
}

/** The engine's change feed of the project: a change of this file (by anyone) reads its state again. */
function useFileChanges(project: ProjectState | null, path: string | null, refresh: () => Promise<void>): void {
  const seen = useRef(-1);
  useEffect(() => {
    if (!path) return;
    const changes = project?.project?.changes ?? [];
    const latest = changes.find((c) => c.path === path)?.n ?? 0;
    if (seen.current >= 0 && latest > seen.current) void refresh();
    seen.current = latest;
  }, [project, path]);
}

function EditorView({ session, engine, project, setTitle, setStateWord }: EditorProps) {
  const { service, model, schemaError } = engine;
  const connected = service?.status === 'connected';
  const epochs = useSessionEpochs(connected, service?.instance, session);
  const { status, statusError, refresh } = useCaseStatus(session, epochs.settings);
  useFileChanges(project, status?.binding.path ?? null, refresh);

  useEffect(() => {
    if (status) setTitle(fileName(status.binding.path));
    setStateWord(status ? <FileStateWord status={status} /> : null);
  }, [status, setTitle, setStateWord]);

  if (statusError && !status) return <NotBound session={session} error={statusError} />;
  if (!connected || schemaError || model === null || status === null) {
    return <EditorWaiting service={service} schemaError={schemaError} reading={status?.binding.path ?? `session ${session}`} />;
  }
  return (
    <SettingsSurface
      model={model}
      session={session}
      address={service.address}
      settingsEpoch={epochs.settings}
      stateEpoch={epochs.state}
      aside={<CasePanel status={status} refresh={refresh} settingsEpoch={epochs.settings} />}
    />
  );
}

function EditorWaiting({ service, schemaError, reading }: { service: ServiceState | null; schemaError: string | null; reading: string }) {
  const connected = service?.status === 'connected';
  return (
    <Single>
      <div className="st-empty" role="status">
        <h2>{!connected ? 'Not connected to the rcfd service' : schemaError ? 'The case schema could not be read' : `Reading ${reading}`}</h2>
        {schemaError && <p>The engine answered: {schemaError}</p>}
        {!connected && service && (
          <p>
            The connection is {service.status}
            {service.lastError ? `: ${service.lastError}` : ''}. The editor appears when it is back.
          </p>
        )}
      </div>
    </Single>
  );
}

function NotBound({ session, error }: { session: string; error: { code: unknown; message: string } }) {
  return (
    <Single>
      <div className="st-empty">
        <h2>{error.code === 'not_bound' ? `Session ${session} is not open on a case file` : 'The case file could not be read'}</h2>
        <p>{error.message}</p>
        <div className="ce-row">
          <Button onPress={() => goTo('')}>Project home</Button>
          <Button variant="ghost" onPress={() => goTo(`#/settings/${encodeURIComponent(session)}`)}>
            The session's settings
          </Button>
        </div>
      </div>
    </Single>
  );
}
