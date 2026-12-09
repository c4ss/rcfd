// The Sites section of the Studio's settings: the run sites of the user's sites file as the
// engine lists them (rcfd site list --json), each with whether the user confirmed it; Check starts the site's agent once
// (rcfd site check, no project data goes there) and says whether a run may go there now; a site that needs a yes asks
// in the shared decision panel, and yes is rcfd site check --confirm, which the engine records in the file. The file is
// opened in the system's editor: the Studio does not edit it (no editor here).
//
// P9: the section is not there while the user has no sites file, so the page at rest is the page before.
// The section has its own budget, its heading plus one
// line per site (`studio-settings-sites`, src/shared/word-budget.ts). Site names, hosts and states are data; a site's
// line has one chrome word, Check. The sites file's line is its path, as data, and the path is the Open button.
import { useState } from 'react';
import type { SiteCheck, SiteCheckResult, SitesState } from '../../shared/sites.js';
import { TooltipTrigger } from 'react-aria-components';
import { Button, StateMark, Tooltip } from '../ui/index.js';
import { checkSite, openSitesFile } from '../project/door.js';
import { ConfirmSite, useSites } from '../runs/Sites.js';

const OPEN_SITES_FILE = 'Open the sites file';

type Checked = { readonly name: string; readonly result: SiteCheckResult };

type Asking = { name: string; check: SiteCheck; failure: string | null; busy: boolean };

/** Check of a site, and the yes a site that needs one asks for. */
function useSiteChecks(reload: () => void) {
  const [busy, setBusy] = useState<string | null>(null);
  const [checked, setChecked] = useState<Checked | null>(null);
  const [asking, setAsking] = useState<Asking | null>(null);
  const check = async (name: string) => {
    setBusy(name);
    try {
      const result = await checkSite(name, false);
      setChecked({ name, result });
      if (result.ok && !result.check.admitted && result.check.protocolOk) setAsking({ name, check: result.check, failure: null, busy: false });
    } finally {
      setBusy(null);
    }
  };
  const confirm = async () => {
    const a = asking;
    if (!a) return;
    setAsking({ ...a, busy: true });
    const r = await checkSite(a.name, true);
    if (!r.ok || !r.check.admitted) {
      setAsking({ ...a, busy: false, failure: r.ok ? (r.check.reason ?? 'The engine did not admit the site.') : r.message });
      return;
    }
    setAsking(null);
    setChecked({ name: a.name, result: r });
    reload();
  };
  return { busy, checked, asking, check, confirm, cancel: () => setAsking(null) };
}

export function SitesSection() {
  const { state, reload } = useSites(null);
  const c = useSiteChecks(reload);
  if (!state.exists) return null;
  return (
    <section className="ss-section ss-sites" aria-labelledby="ss-sites">
      <h2 className="ss-section-title" id="ss-sites">
        Sites
      </h2>
      <div className="ss-sites-body">
        {state.error !== null ? (
          <p className="ss-sites-error" role="alert" data-words="exception">
            <StateMark state="failed" label="Failed to read the sites file" /> {state.error}
          </p>
        ) : (
          <ul className="ss-sites-list" aria-label="Run sites">
            {state.sites.map((s) => (
              <SiteLine key={s.name} site={s} result={c.checked?.name === s.name ? c.checked.result : null} busy={c.busy} onCheck={() => void c.check(s.name)} />
            ))}
          </ul>
        )}
        <SitesFile file={state.file} />
      </div>
      {c.asking && (
        <ConfirmSite
          check={c.asking.check}
          site={c.asking.name}
          what={null}
          failure={c.asking.failure}
          busy={c.asking.busy}
          onConfirm={() => void c.confirm()}
          onCancel={c.cancel}
        />
      )}
    </section>
  );
}

function SiteLine({ site: s, result: c, busy, onCheck }: { site: SitesState['sites'][number]; result: SiteCheckResult | null; busy: string | null; onCheck: () => void }) {
  return (
    <li className="ss-site" data-site={s.name} data-confirmed={s.confirmed ? 'true' : 'false'}>
      <span className="ss-site-name" data-words="data">
        {s.name}
      </span>
      <span className="ss-site-where" data-words="data">
        {s.host ?? s.kind}
      </span>
      <span className="ss-site-state" data-words={s.confirmed ? 'data' : 'exception'}>
        {s.confirmed ? 'confirmed' : 'not confirmed'}
      </span>
      <Button onPress={onCheck} isDisabled={busy !== null} aria-label={`Check ${s.name}`}>
        {busy === s.name ? 'Check…' : 'Check'}
      </Button>
      {c && <CheckWords result={c} />}
    </li>
  );
}

function CheckWords({ result: c }: { result: SiteCheckResult }) {
  const admitted = c.ok && c.check.admitted;
  const words = c.ok ? (c.check.admitted ? `ready: ${c.check.engine}` : (c.check.reason ?? 'a run may not go there now')) : c.message;
  return (
    <span className="ss-site-check" role="status" data-words={admitted ? 'data' : 'exception'} data-admitted={admitted ? 'true' : 'false'}>
      {words}
    </span>
  );
}

/** The sites file's path is the button, so the line is data; its name and tooltip say what it does. */
function SitesFile({ file }: { file: string | null }) {
  const [openError, setOpenError] = useState<string | null>(null);
  const open = async () => {
    const m = await openSitesFile();
    setOpenError(m || null);
  };
  return (
    <div className="ss-sites-file">
      <TooltipTrigger delay={600}>
        <Button variant="ghost" className="ss-sites-open" aria-label={`${OPEN_SITES_FILE} ${file}`} onPress={() => void open()}>
          <span className="ss-sites-path" data-words="data">
            {file}
          </span>
        </Button>
        <Tooltip>{OPEN_SITES_FILE}</Tooltip>
      </TooltipTrigger>
      {openError && (
        <span role="alert" data-words="exception">
          {openError}
        </span>
      )}
    </div>
  );
}
