// The case file panel at the head of the case editor's right column (inside the settings surface's context): the
// file's state, Save and what it answered, the mesh preview, and the case actions (checks, refine, duplicate, close).
import { useEffect, useRef, useState, type RefObject } from 'react';
import type { CaseBinding, CaseStatus, ConflictView, CreatedCase, FileCheck, SaveOutcome } from '../../shared/case.js';
import { findAction } from '../../shared/actions/all.js';
import { arr, numOrNull, obj, str } from '../../shared/json.js';
import { useCommandHandlers } from '../commands/host.js';
import { dispatch } from '../actions/index.js';
import { asJson } from '../actions/json.js';
import { formatValue } from '../settings/schema.js';
import { EngineRecovery } from '../help/Recovery.js';
import { useSettings, type SettingsContext } from '../settings/context.js';
import { Button, Icon, IconButton, Quiet, StatePictogram, TextField } from '../ui/index.js';
import { abortable, beginWork, cancelHook } from '../work/work.js';
import { WorkProgress } from '../work/WorkProgress.js';
import { caseDoor } from './door.js';
import { caseHash, replaceHash } from './hash.js';
import { openPickedFile } from './open.js';
import { RefineResultView, RunEstimate, refineMesh, type RefineResult } from './estimate.js';
import { confirmClose } from './closeGuard.js';
import { MeshPreview } from './MeshPreview.js';

/** Keys of a pending save listed by name; the rest are counted. */
const LISTED_KEYS = 12;
/** The scope of the case editor's works (save, checks) in the work tracker. */
const WORK_SCOPE = 'case-editor';
const BUSY = 'The editor is busy with another case action; wait for it.';

export const plural = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;
export const fileName = (p: string) => p.split('/').pop() ?? p;
export const clock = (iso: string | null) => (iso ? new Date(iso).toLocaleTimeString() : 'not yet');
/** The Claude Code and command-line equivalents of a case action. */
export const caseAction = (id: string) => findAction(id, 'case');

type Notice =
  | { kind: 'saved'; outcome: Extract<SaveOutcome, { kind: 'saved' }> }
  | { kind: 'refused'; outcome: Extract<SaveOutcome, { kind: 'refused' }> }
  | { kind: 'cannot'; outcome: Extract<SaveOutcome, { kind: 'cannot' }> }
  | { kind: 'conflict'; view: Extract<ConflictView, { changed: true }> }
  | { kind: 'nothing' }
  | { kind: 'failed'; message: string; code?: unknown };

type Busy = 'save' | 'close' | 'duplicate' | 'check' | 'mesh-check' | 'refine' | null;

type MeshCheck = { ok: boolean; cells: number | null; patches: string[]; errors: string[]; warnings: string[] } | { failed: string } | null;

/** What the panel's operations need. */
interface Panel {
  readonly status: CaseStatus;
  readonly refresh: () => Promise<void>;
  readonly setBusy: (b: Busy) => void;
  readonly setNotice: (n: Notice | null) => void;
}

/** A value typed but not yet committed (Enter or leaving the field commits it) is committed first. */
async function commitTyping(): Promise<void> {
  const active = document.activeElement;
  if (active instanceof HTMLElement && active.closest('.st-key') && active.matches('input, textarea')) {
    active.blur();
    await new Promise((r) => setTimeout(r, 150));
  }
}

/** Loads the file as it is now: a project file opens again; a file outside a project is read again by the service, then this session is closed. */
function reloadCase(b: CaseBinding, setNotice: (n: Notice | null) => void): void {
  if (b.outside !== true) {
    location.hash = caseHash.open(b.path, b.session);
    return;
  }
  void openPickedFile(b.file).then(async (r) => {
    if (!r.ok) {
      setNotice({ kind: 'failed', message: r.failure.message });
      return;
    }
    await dispatch('session.close', { session: b.session });
    await caseDoor.forget(b.session);
    replaceHash(caseHash.session(r.session));
  });
}

/** The notice of what a save answered; 'reload' when the file is to be loaded again. */
async function noticeOf(o: SaveOutcome, onto: 'opened' | 'current', session: string): Promise<Notice | 'reload'> {
  switch (o.kind) {
    case 'saved':
      return o.reopen ? 'reload' : { kind: 'saved', outcome: o };
    case 'conflict': {
      const c = await caseDoor.conflict(session);
      return c.ok && c.result.changed ? { kind: 'conflict', view: c.result } : { kind: 'failed', message: o.message };
    }
    case 'refused':
      return { kind: 'refused', outcome: o };
    case 'cannot':
      return { kind: 'cannot', outcome: o };
    case 'nothing':
      return onto === 'current' ? 'reload' : { kind: 'nothing' };
  }
}

async function save(p: Panel, onto: 'opened' | 'current'): Promise<void> {
  const b = p.status.binding;
  p.setBusy('save');
  await commitTyping();
  // A save is a work (progress and Cancel after PROGRESS_AFTER_MS); a cancel reaches the main process,
  // which stops the save only while nothing has gone to the engine: either nothing is written, or all of it
  const work = beginWork({ kind: 'case.save', scope: WORK_SCOPE, label: `Saving ${b.path}`, word: 'Saving' });
  const r = await caseDoor.save(b.session, onto, cancelHook(work.signal)).finally(() => work.end());
  p.setBusy(null);
  if (!r.ok) {
    // cancelled: nothing was written, the session's changes stay pending, as before the save. Else the engine's code
    // too, for its catalogue line (a busy edit lock, 1201; a file gone, 1202)
    if (r.error.code === 'cancelled') await p.refresh();
    else p.setNotice({ kind: 'failed', message: r.error.message, code: r.error.code });
    return;
  }
  const next = await noticeOf(r.result, onto, b.session);
  if (next === 'reload') reloadCase(b, p.setNotice);
  else p.setNotice(next);
  if (!(r.result.kind === 'saved' && r.result.reopen)) await p.refresh();
}

async function closeCase(p: Panel): Promise<void> {
  const b = p.status.binding;
  // Changes not saved: save, lose them or keep editing (closeGuard.tsx)
  if (p.status.pending.count > 0 && (await confirmClose({ kind: 'session', session: b.session })) === 'cancel') return;
  p.setBusy('close');
  const r = await dispatch('session.close', { session: b.session });
  p.setBusy(null);
  if (!r.ok && r.error.code !== 1001) {
    p.setNotice({ kind: 'failed', message: r.error.message });
    return;
  }
  await caseDoor.forget(b.session);
  location.hash = '';
}

/** The service has no way to stop a mesh check; a cancelled one's reply is dropped (and the gap recorded). Null when cancelled. */
async function checkMesh(session: string): Promise<MeshCheck> {
  const work = beginWork({ kind: 'mesh.check', scope: WORK_SCOPE, label: `Checking the mesh of session ${session}`, word: 'Checking the mesh' });
  let r: Awaited<ReturnType<typeof dispatch>>;
  try {
    r = await abortable(dispatch('mesh.check', { session }), work.signal);
  } catch {
    return null;
  } finally {
    work.end();
  }
  if (!r.ok) return { failed: r.error.message };
  const x = obj(r.result);
  const report = obj(x['report']);
  const strings = (v: unknown) => arr(v).map((s) => (typeof s === 'string' ? s : JSON.stringify(s)));
  return {
    ok: x['ok'] === true,
    cells: numOrNull(report['n_cells']),
    patches: arr(x['patches']).map((p) => str(obj(p)['name'])),
    errors: strings(report['errors']),
    warnings: strings(report['warnings']),
  };
}

/** Ctrl+S (Cmd+S) saves from anywhere on the page. */
function useSaveShortcut(saveNow: () => void, canSave: boolean): void {
  const saveRef = useRef(saveNow);
  saveRef.current = saveNow;
  const canSaveRef = useRef(canSave);
  canSaveRef.current = canSave;
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 's') {
        e.preventDefault();
        if (canSaveRef.current) saveRef.current();
      }
    };
    // capture: React Aria's fields stop the propagation of the keys they handle
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);
}

/** Why Save cannot be pressed now, or null. */
function saveReasonOf(status: CaseStatus, settings: SettingsContext): string | null {
  if (!status.projectOpen) return `The project ${status.binding.folder} is not open; open it again from the project home to save.`;
  return settings.editable ? null : settings.readOnlyReason;
}

export function CasePanel({ status, refresh, settingsEpoch }: { status: CaseStatus; refresh: () => Promise<void>; settingsEpoch: number }) {
  const settings = useSettings();
  const b = status.binding;
  const [busy, setBusy] = useState<Busy>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  const p: Panel = { status, refresh, setBusy, setNotice };
  const saveReason = saveReasonOf(status, settings);
  const canSave = status.projectOpen && settings.editable && busy === null;
  useSaveShortcut(() => void save(p, 'opened'), canSave);

  // The case actions of this file as commands of the palette (Ctrl+S stays the editor's own key, above)
  useCommandHandlers({
    'case.save': {
      unavailable: () =>
        saveReason ??
        (busy !== null ? BUSY : status.pending.count === 0 ? `Nothing to save: ${b.path} has no change since ${b.savedAt ? 'the last save' : 'it was opened'}.` : null),
      run: () => save(p, 'opened'),
    },
    'case.close': {
      unavailable: () => (busy !== null ? BUSY : null),
      // asks first, naming the changes not saved, as the button does
      run: () => closeCase(p),
    },
  });

  return (
    <>
      <FileSection p={p} busy={busy} notice={notice} canSave={canSave} saveReason={saveReason} onGo={settings.goTo} />
      {/* The mesh the session's case runs on, drawn before any run: its heading is for readers */}
      <section className="ce-panel" aria-labelledby="ce-mesh-title">
        <h2 id="ce-mesh-title" className="sr-only">
          Mesh preview
        </h2>
        <MeshPreview session={b.session} folder={b.folder} settingsEpoch={settingsEpoch} />
      </section>
      <ActionsSection p={p} busy={busy} editable={settings.editable} />
    </>
  );
}

function FileSection(props: { p: Panel; busy: Busy; notice: Notice | null; canSave: boolean; saveReason: string | null; onGo: (path: string) => void }) {
  const { p, busy, notice, saveReason } = props;
  const { binding: b, pending, file } = p.status;
  const noticeRef = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (notice && notice.kind !== 'saved' && notice.kind !== 'nothing') noticeRef.current?.focus();
  }, [notice]);
  const reload = () => reloadCase(b, p.setNotice);
  return (
    <section className="ce-panel" aria-labelledby="ce-file-title">
      <h2 id="ce-file-title" className="ce-file-title" data-words="data">
        {b.path}
      </h2>
      <FileFacts status={p.status} />
      <PendingList status={p.status} />
      <div className="ce-row">
        <Button
          variant="primary"
          icon="check"
          onPress={() => void save(p, 'opened')}
          isDisabled={!props.canSave || pending.count === 0}
          aria-describedby="ce-save-keys"
          aria-keyshortcuts="Control+S"
        >
          {busy === 'save' ? 'Saving' : 'Save'}
        </Button>
        {/* Why a save cannot be made is shown; the shortcut is the button's description (and in the shortcut list) */}
        <span className={saveReason ? 'st-small' : 'st-small sr-only'} id="ce-save-keys" data-words={saveReason ? 'exception' : undefined}>
          {saveReason ?? (pending.count === 0 ? 'Nothing to save. Ctrl+S saves.' : 'Ctrl+S saves.')}
        </span>
      </div>
      {file.state === 'changed' && notice?.kind !== 'conflict' && <ChangedOutside path={b.path} pendingCount={pending.count} onReload={reload} />}
      {file.state === 'missing' && (
        <div className="ce-notice ce-notice--failed" role="alert" data-words="exception">
          <h3 className="ce-notice-title">
            <StatePictogram state="failed" />
            Failed to find {b.path}
          </h3>
          <p>{file.message} The session still holds the settings; duplicate is unavailable, and saving needs the file back.</p>
        </div>
      )}
      {notice && (
        <NoticeView
          notice={notice}
          titleRef={noticeRef}
          path={b.path}
          pendingCount={pending.count}
          onGo={props.onGo}
          onMine={() => void save(p, 'current')}
          onReload={reload}
          onDismiss={() => p.setNotice(null)}
        />
      )}
    </section>
  );
}

/** The file's facts are said to readers; its state is in the header band. */
function FileFacts({ status }: { status: CaseStatus }) {
  const b = status.binding;
  return (
    <dl className="st-facts sr-only">
      <dt>State</dt>
      <dd>
        <FileStateWord status={status} />
      </dd>
      <dt>{b.outside === true ? 'Folder (no project)' : 'Project'}</dt>
      <dd data-words="data">{b.folder}</dd>
      <dt>Opened</dt>
      <dd data-words="data">{clock(b.openedAt)}</dd>
      <dt>Last saved</dt>
      <dd data-words="data">{clock(b.savedAt)}</dd>
      <dt>Read at hash</dt>
      <dd data-words="data">{b.hash}</dd>
    </dl>
  );
}

function PendingList({ status }: { status: CaseStatus }) {
  const { pending, binding: b } = status;
  if (pending.count === 0) return null;
  return (
    <div className="ce-pending" data-words="exception">
      <p>
        {plural(pending.count, 'change', 'changes')} since {b.savedAt ? 'the last save' : 'the file was opened'}; a save writes{' '}
        {plural(pending.paths.length, 'setting', 'settings')}:
      </p>
      <ul aria-label="Settings a save writes">
        {pending.paths.slice(0, LISTED_KEYS).map((p) => (
          <li key={p}>{p}</li>
        ))}
        {pending.paths.length > LISTED_KEYS && <li>and {pending.paths.length - LISTED_KEYS} more</li>}
      </ul>
      {pending.removals.length > 0 && <p className="st-small">Removed: {pending.removals.join(', ')}.</p>}
    </div>
  );
}

function ChangedOutside({ path, pendingCount, onReload }: { path: string; pendingCount: number; onReload: () => void }) {
  return (
    <div className="ce-notice" role="status" data-words="exception">
      <h3 className="ce-notice-title">{path} changed outside the Studio</h3>
      <p>
        Another writer (Claude Code, the CLI or an editor) changed the file after it was read here.{' '}
        {pendingCount === 0 ? 'Load it again to edit it as it is now.' : 'Saving now shows both sides and asks which to keep; nothing is overwritten without your choice.'}
      </p>
      {pendingCount === 0 && (
        <div className="ce-row">
          <Button onPress={onReload}>Load the file as it is now</Button>
        </div>
      )}
    </div>
  );
}

export function FileStateWord({ status }: { status: CaseStatus }) {
  const n = status.pending.count;
  if (status.file.state === 'changed')
    return (
      <span className="ce-word" data-words="exception">
        Changed outside
      </span>
    );
  if (status.file.state === 'missing')
    return (
      <span className="ce-word ce-word--failed" data-words="exception">
        <StatePictogram state="failed" />
        File missing
      </span>
    );
  // Saved is the normal state: the check alone, the word its name and tooltip; changes not saved are shown
  if (n === 0)
    return (
      <span className="ce-word ce-word--quiet" role="img" aria-label="Saved" title="Saved">
        <Icon name="check" />
        <span className="sr-only">Saved</span>
      </span>
    );
  return (
    <span className="ce-word" data-words="exception">
      {plural(n, 'change', 'changes')} not saved
    </span>
  );
}

/** Why the saved file cannot be checked or duplicated now, or null. */
function fileReason(b: CaseBinding, state: CaseStatus['file']['state'], outside: string, missing: string): string | null {
  if (b.outside === true) return outside;
  return state === 'missing' ? `${b.path} is not there: ${missing}` : null;
}

function ActionsSection({ p, busy, editable }: { p: Panel; busy: Busy; editable: boolean }) {
  const { binding: b, pending, file } = p.status;
  const [fileCheck, setFileCheck] = useState<FileCheck | { failed: string } | null>(null);
  const [meshCheck, setMeshCheck] = useState<MeshCheck>(null);
  const [refined, setRefined] = useState<RefineResult | null>(null);
  const outsideFile = b.outside === true;

  const checkFile = async () => {
    p.setBusy('check');
    // A check is a work; cancelled, it shows no result (the one shown before, if any, stays as it was)
    const work = beginWork({ kind: 'case.check', scope: WORK_SCOPE, label: `Checking the saved file ${b.path}`, word: 'Checking' });
    const r = await caseDoor.check(b.path, cancelHook(work.signal)).finally(() => work.end());
    p.setBusy(null);
    if (!r.ok && r.error.code === 'cancelled') return;
    setFileCheck(r.ok ? r.result : { failed: r.error.message });
  };
  const runMeshCheck = async () => {
    p.setBusy('mesh-check');
    const c = await checkMesh(b.session);
    p.setBusy(null);
    if (c !== null) setMeshCheck(c);
  };
  // Refine x2 sets the doubled counts in the session (unsaved changes, undoable); a mesh file is refused
  const refine = async () => {
    p.setBusy('refine');
    const r = await refineMesh(b.session);
    p.setBusy(null);
    setRefined(r);
    await p.refresh();
  };

  useCommandHandlers({
    'case.check_file': {
      unavailable: () =>
        fileReason(b, file.state, 'A case file outside a project has no check of the saved file here; `rcfd run <file> --check-only` checks it.', 'the saved file cannot be checked.') ??
        (busy !== null ? BUSY : null),
      run: () => checkFile(),
    },
    'case.duplicate': {
      unavailable: () => fileReason(b, file.state, 'Duplicate makes a case file in a project; a case file outside a project has none.', 'duplicate needs the saved file.'),
      // its form: the "Duplicate as" field of the case actions
      run: () => document.querySelector<HTMLElement>('.ce-dup input')?.focus(),
    },
  });

  return (
    <section className="ce-panel" aria-labelledby="ce-actions-title">
      <h2 id="ce-actions-title" className="sr-only">
        Case actions
      </h2>
      <div className="ce-row">
        <Button onPress={() => void runMeshCheck()} isDisabled={busy !== null}>
          {busy === 'mesh-check' ? 'Checking the mesh' : 'Check the mesh'}
        </Button>
        {/* The icon with its name as the tooltip */}
        <IconButton icon="refine" label="Refine the mesh x2" onPress={() => void refine()} isDisabled={busy !== null || !editable} />
        {!outsideFile && (
          <Button onPress={() => void checkFile()} isDisabled={busy !== null || file.state === 'missing'}>
            {busy === 'check' ? 'Checking the file' : 'Check the saved file'}
          </Button>
        )}
      </div>
      <WorkProgress scope={WORK_SCOPE} placement="inline" />
      <RunEstimate session={b.session} changes={pending.count} />
      <RefineResultView result={refined} />
      <MeshCheckView check={meshCheck} />
      <FileCheckView check={fileCheck} />
      {!outsideFile && <DuplicateForm p={p} busy={busy} />}
      <div className="ce-close">
        <Button icon="close" onPress={() => void closeCase(p)} isDisabled={busy !== null}>
          Close the session
        </Button>
      </div>
      <Quiet>
        From Claude Code, the same file: {caseAction('case.save')?.mcp} to save, {caseAction('case.check_file')?.mcp} to check. Command line:{' '}
        {caseAction('case.check_file')?.cli}.
      </Quiet>
    </section>
  );
}

function DuplicateForm({ p, busy }: { p: Panel; busy: Busy }) {
  const { binding: b, file } = p.status;
  const [dupName, setDupName] = useState('');
  const [dup, setDup] = useState<{ ok: true; made: CreatedCase } | { ok: false; message: string } | null>(null);
  const duplicate = async () => {
    p.setBusy('duplicate');
    const r = await caseDoor.duplicate(b.path, dupName.trim());
    p.setBusy(null);
    setDup(r.ok ? { ok: true, made: r.result } : { ok: false, message: r.error.message });
  };
  return (
    <div className="ce-dup">
      <TextField
        label="Duplicate as"
        data-words="data"
        description={<Quiet>A new name in cases/: the saved file is copied byte for byte. Changes not saved stay here.</Quiet>}
        value={dupName}
        onChange={setDupName}
        placeholder={`${fileName(b.path).replace(/\.(toml|json)$/i, '')}-copy`}
        onKeyDown={(e) => {
          if (e.key === 'Escape' && dupName !== '') {
            e.preventDefault();
            setDupName('');
          }
          if (e.key === 'Enter' && dupName.trim() !== '') void duplicate();
        }}
      />
      <Button onPress={() => void duplicate()} isDisabled={busy !== null || dupName.trim() === '' || file.state === 'missing'}>
        Duplicate
      </Button>
      {dup?.ok === true && (
        <p role="status">
          Made {dup.made.path} ({dup.made.from}).{' '}
          <Button
            variant="chip"
            onPress={() => {
              location.hash = caseHash.open(dup.made.path);
            }}
          >
            Open {dup.made.path}
          </Button>
        </p>
      )}
      {dup?.ok === false && (
        <p className="ce-refused" role="alert" data-words="exception">
          <StatePictogram state="failed" />
          <span>Failed: {dup.message}</span>
        </p>
      )}
    </div>
  );
}

interface NoticeProps {
  notice: Notice;
  titleRef: RefObject<HTMLHeadingElement | null>;
  path: string;
  pendingCount: number;
  onGo: (path: string) => void;
  onMine: () => void;
  onReload: () => void;
  onDismiss: () => void;
}

function NoticeView(props: NoticeProps) {
  const { notice: n, titleRef } = props;
  switch (n.kind) {
    case 'nothing':
      return (
        <p className="st-small" role="status">
          Nothing to save: the file already holds every change of this session.
        </p>
      );
    case 'saved':
      return <SavedNotice outcome={n.outcome} />;
    case 'failed':
      return (
        <div className="ce-notice ce-notice--failed" role="alert" data-words="exception">
          <h3 className="ce-notice-title" ref={titleRef} tabIndex={-1}>
            <StatePictogram state="failed" />
            Failed to save
          </h3>
          <p>The engine answered: {n.message}</p>
          <EngineRecovery code={n.code} />
          <div className="ce-row">
            <Button onPress={props.onDismiss}>Dismiss</Button>
          </div>
        </div>
      );
    case 'refused':
      return <RefusedNotice outcome={n.outcome} {...props} />;
    case 'cannot':
      return (
        <div className="ce-notice" role="alert" data-words="exception">
          <h3 className="ce-notice-title" ref={titleRef} tabIndex={-1}>
            Not saved: a removed entry
          </h3>
          <p>{n.outcome.message}</p>
          <div className="ce-row">
            <Button onPress={props.onDismiss}>Keep editing</Button>
          </div>
        </div>
      );
    case 'conflict':
      return <ConflictNotice view={n.view} {...props} />;
  }
}

function SavedNotice({ outcome: o }: { outcome: Extract<SaveOutcome, { kind: 'saved' }> }) {
  const keys = Object.keys(o.values);
  return (
    <div className="ce-saved" role="status">
      <p className="st-verdict">
        <Icon name="check" />
        Saved {plural(keys.length, 'setting', 'settings')} to {o.path}
      </p>
      <p className="st-small">
        {o.form === 'minimal' ? 'The changed lines were edited in place; comments and layout kept.' : `Written as ${o.form}.`} Hash {o.newHash}.
        {o.mesh ? (o.mesh.ok ? ' The engine built and checked the edited mesh.' : ' The engine built the edited mesh, and its check failed: check the mesh.') : ''}
      </p>
      <ul className="ce-values" aria-label="Settings written">
        {keys.slice(0, LISTED_KEYS).map((k) => (
          <li key={k}>
            <span>{k}</span>
            <span>{formatValue(asJson(o.values[k])) || 'empty'}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function RefusedNotice({ outcome, titleRef, onGo, onDismiss }: NoticeProps & { outcome: Extract<SaveOutcome, { kind: 'refused' }> }) {
  return (
    <div className="ce-notice ce-notice--failed" role="alert" data-words="exception">
      <h3 className="ce-notice-title" ref={titleRef} tabIndex={-1}>
        <StatePictogram state="failed" />
        Save failed: the engine refused the edit
      </h3>
      <p>{outcome.message}</p>
      {outcome.diagnostics.length > 0 && (
        <ul className="st-diags" aria-label="Problems found by the engine">
          {outcome.diagnostics.map((d, i) => (
            <li key={i}>
              <span>{d.message}</span>
              {d.path !== '' && (
                <Button variant="chip" onPress={() => onGo(d.path)} aria-label={`Go to ${d.path}`}>
                  {d.path}
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
      <p className="st-small">Nothing was written. Change the value the engine names, then save again.</p>
      <div className="ce-row">
        <Button onPress={onDismiss}>Dismiss</Button>
      </div>
    </div>
  );
}

function ConflictNotice({ view: v, titleRef, path, pendingCount, onMine, onReload, onDismiss }: NoticeProps & { view: Extract<ConflictView, { changed: true }> }) {
  return (
    <div className="ce-notice ce-conflict" role="alert" data-words="exception">
      <h3 className="ce-notice-title" ref={titleRef} tabIndex={-1}>
        Not saved: {path} changed outside the Studio
      </h3>
      <p>Another writer changed the file after it was read here, so nothing was written. Your changes and the file as it is now:</p>
      {v.fileError && <p className="st-small">{v.fileError}</p>}
      <table className="ce-conflict-table">
        <thead>
          <tr>
            <th scope="col">Setting</th>
            <th scope="col">Yours</th>
            <th scope="col">In the file now</th>
          </tr>
        </thead>
        <tbody>
          {v.rows.map((r) => (
            <tr key={r.path}>
              <th scope="row">{r.path}</th>
              <td>{formatValue(asJson(r.mine)) || 'empty'}</td>
              <td>{r.inFile ? formatValue(asJson(r.file)) || 'empty' : 'not set'}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {v.removals.length > 0 && <p className="st-small">You also removed {v.removals.join(', ')}.</p>}
      <p>Choose one:</p>
      <div className="ce-choices">
        <Button onPress={onMine} isDisabled={v.currentHash === null}>
          Write my changes into the file as it is now
        </Button>
        <Button onPress={onReload} isDisabled={v.currentHash === null}>
          Load the file as it is now, dropping my {plural(pendingCount, 'change', 'changes')}
        </Button>
        <Button onPress={onDismiss}>Keep editing</Button>
      </div>
      <p className="st-small">Writing yours changes only the settings listed; the other writer's other changes stay in the file.</p>
    </div>
  );
}

function MeshCheckView({ check }: { check: MeshCheck }) {
  if (check === null) return null;
  if ('failed' in check) {
    return (
      <p className="ce-refused" role="status" data-words="exception">
        <StatePictogram state="failed" />
        <span>Mesh check failed: {check.failed}</span>
      </p>
    );
  }
  return (
    <div className="ce-check" role="status">
      <p className={check.ok ? 'st-verdict' : 'st-verdict st-verdict--failed'}>
        {check.ok ? <Icon name="check" /> : <StatePictogram state="failed" />}
        {check.ok ? 'The mesh builds' : 'Mesh check failed'}
        {check.cells !== null ? `: ${check.cells} cells` : ''}
      </p>
      {check.patches.length > 0 && <p className="st-small">Patches (the names boundaries use): {check.patches.join(', ')}</p>}
      {check.errors.map((e, i) => (
        <p key={`e${i}`} className="st-key-error">
          {e}
        </p>
      ))}
      {check.warnings.map((w, i) => (
        <p key={`w${i}`} className="st-small">
          {w}
        </p>
      ))}
    </div>
  );
}

const EXIT_WORDS: Readonly<Record<number, string>> = { 0: 'ok', 3: 'invalid', 4: 'bad mesh' };

function FileCheckView({ check }: { check: FileCheck | { failed: string } | null }) {
  if (check === null) return null;
  if ('failed' in check) {
    return (
      <p className="ce-refused" role="status" data-words="exception">
        <StatePictogram state="failed" />
        <span>The check of the saved file failed to run: {check.failed}</span>
      </p>
    );
  }
  const word = check.exitCode !== null ? EXIT_WORDS[check.exitCode] : undefined;
  return (
    <div className="ce-check" role="status">
      <p className={check.ok ? 'st-verdict' : 'st-verdict st-verdict--failed'}>
        {check.ok ? <Icon name="check" /> : <StatePictogram state="failed" />}
        {check.ok ? 'The saved file checks out' : 'Check of the saved file failed'}
        {check.exitCode !== null ? ` (exit code ${check.exitCode}${word ? `, ${word}` : ''})` : ''}
      </p>
      {check.cells !== null && <p className="st-small">{check.cells} cells.</p>}
      {check.diagnostics.map((d, i) => (
        <p key={`d${i}`} className="st-key-error">
          {d.path ? `${d.path}: ` : ''}
          {d.message}
        </p>
      ))}
      {check.meshErrors.map((e, i) => (
        <p key={`m${i}`} className="st-key-error">
          {e}
        </p>
      ))}
      <p className="st-small">The same from the command line: {caseAction('case.check_file')?.cli}.</p>
    </div>
  );
}
