// Main process of rcfd Studio: the hardened shell of docs/studio-guardrails.md G10 (F-801).
//
// - Every renderer is sandboxed (app.enableSandbox and the window's own settings), context-isolated, with Node
//   integration off and web security on.
// - The renderer is served from app://studio/ by a protocol handler that only reads the built renderer directory.
//   Each response carries the Content Security Policy header (and src/renderer/index.html repeats it in a <meta>).
// - No remote content: requests to http(s), ws(s), ftp and file are cancelled at the network layer; navigation away
//   from app://studio/ and every window.open are refused; <webview> cannot be attached; permission requests and checks
//   are denied.
// - IPC: no ipcMain channel. After each load of an app page the preload script gets one MessagePort on PORT_CHANNEL
//   (src/main/port.ts, src/shared/ipc.ts); every request on it is `{ id, op, args }` and is checked twice: its envelope
//   by src/main/port.ts and its arguments by the part it is for. The renderer has no other way to this process.
//
// The parts of the port: `app` (this file: info, ready, close answers, the runner setting and the theme, F-818, F-837),
// `service` (F-803, the solver service's allow-list, src/main/service/), `project` (F-805, the folder through the
// engine's read-only project server, run control F-807, sites, and Claude Code, ADR 0801 Addendum 23), `data` (F-804,
// stores read in a worker, src/main/data/), `case` (F-812, saving through a project server that may call only
// CASE_TOOLS), `run` (F-810, a run's histories) and `provenance` (F-828; Copy writes the system clipboard here, the page
// has no clipboard permission). The theme setting is kept in the user data (src/main/theme.ts), and
// nativeTheme.themeSource and each window's background colour follow it, so a dark start shows no white ground.
//
// Service and file I/O live in this process, never in the renderer.
import {
  app,
  BrowserWindow,
  clipboard,
  dialog,
  MessageChannelMain,
  nativeTheme,
  protocol,
  session,
  shell,
  type WebContents,
} from 'electron';
import { statSync } from 'node:fs';
import { readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { CLOSE_ANSWERS, PORT_CHANNEL, type AppInfo, type AppRequest, type CloseAnswer, type Reply } from '../shared/ipc.js';
import { isThemeSetting, THEME_SETTINGS } from '../shared/theme.js';
import { StudioPort, type Part, type PartMaker, type PortLike } from './port.js';
import { DataPortBridge } from './data/bridge.js';
import { backgroundOf, preferencesFile, ThemePreference, type ThemeTargets } from './theme.js';
import { RunPortBridge } from './run/bridge.js';
import { RunnerBudgetsEngine } from './run/extras.js';
import { engineSwitches, projectArgument } from './project/argv.js';
import { ProvenancePortBridge } from './provenance/bridge.js';
import { CasePortBridge } from './case/bridge.js';
import { CaseEditor } from './case/editor.js';
import { ProjectServer } from './project/server.js';
import { ProjectPortBridge } from './project/bridge.js';
import { engineConfig, recentFile } from './project/config.js';
import { chooseEngine, defaultEngine, locateClaude } from './engine/locate.js';
import { ClaudeCode } from './claudecode/register.js';
import { launchTerminal, runClaude } from './claudecode/terminal.js';
import { ProjectHome } from './project/home.js';
import { RecentStore } from './project/recent.js';
import { PortBridge } from './service/bridge.js';
import { ServiceClient } from './service/client.js';
import { serviceConfig } from './service/config.js';
import type { KeepRunner, RunnerChoice } from '../shared/runner-lifetime.js';
import { deriveEngine } from './data/derive.js';
import { DataRoots } from './data/roots.js';
import { StudioData } from './data/studio-data.js';
import {
  APP_ENTRY,
  APP_SCHEME,
  CSP_HEADER,
  contentType,
  isAppUrl,
  isBlockedRequest,
  resolveAppFile,
} from './security.js';

const beside = (rel: string): string => fileURLToPath(new URL(rel, import.meta.url));
const RENDERER_DIR = beside('../renderer/');
const PRELOAD = beside('../preload/index.cjs');

/** P10 measurement only (scripts/measure-cold-start.mjs): write the ready time to this file, then quit. */
const STARTUP_REPORT = process.env['RCFD_STUDIO_STARTUP_REPORT'] ?? '';

const isFile = (p: string): boolean => {
  try {
    return statSync(p).isFile();
  } catch {
    return false;
  }
};
/**
 * The engine, found without setup (ADR 0801 Addendum 21, src/main/engine/locate.ts): --no-engine, then --engine-dir,
 * then the variables, then <resources>/bin when packaged or the checkout's target/release with `electron .`. Never PATH.
 */
const switches = engineSwitches(process.argv, process.defaultApp === true, process.cwd());
for (const p of switches.problems) console.error(`rcfd Studio: ${p}`);
const engineChoice = chooseEngine(process.env, switches, defaultEngine(process.env, app.isPackaged, process.resourcesPath, app.getAppPath()), isFile);

/** The solver service (src/main/service/config.ts names the switches and variables that choose it). */
const serviceSetup = serviceConfig(process.env, path.join(app.getPath('userData'), 'service'), engineChoice, switches.service, isFile);
const service = new ServiceClient(serviceSetup);
/** Bulk field data (F-804): local stores inside the data roots (src/main/data/). */
const roots = DataRoots.fromEnv(process.env);
// ADR 0738: the engine's rcfd makes the derived pictures of a local store (src/main/data/derive.ts)
const data = new StudioData(roots, undefined, deriveEngine(process.env, isFile, engineChoice));
/** P1 and P2 measurement only (scripts/measure-service.mjs): the client, reachable from Playwright's main-process evaluate. */
if (process.env['RCFD_STUDIO_BENCH'] === '1') (globalThis as { rcfdStudioBench?: unknown }).rcfdStudioBench = { service };

const engine = engineConfig(process.env, isFile, engineChoice);

/**
 * ADR 0801 Addendum 23: Claude Code for the open project, from its own terminal. `claude` from RCFD_STUDIO_CLAUDE, then
 * --claude, then its installer's folder (src/main/engine/locate.ts); the registration names this engine's rcfd-mcp.
 */
const claudeCode = new ClaudeCode({
  claude: locateClaude(process.env, switches.claude, isFile),
  engine: () => (engine.configured ? engine.path : null),
  folder: () => projects.state.project?.folder ?? null,
  run: (exe, args, cwd) => runClaude(exe, args, cwd, process.execPath),
  copy: (text) => clipboard.writeText(text),
  launch: (claude, folder) =>
    launchTerminal(claude, folder, {
      env: process.env,
      isFile,
      headless: process.env.RCFD_TEST_HEADLESS === '1',
      record: process.env['RCFD_STUDIO_LAUNCH_RECORD']?.trim() || null,
    }),
  now: () => new Date().toISOString(),
});

/** F-818: the theme setting, read before the first window opens. */
const theme = new ThemePreference(preferencesFile(process.env, app.getPath('userData')));
const themeTargets: ThemeTargets = {
  setSource: (source) => {
    nativeTheme.themeSource = source;
  },
  systemDark: () => nativeTheme.shouldUseDarkColors,
  setBackground: (colour) => {
    for (const w of BrowserWindow.getAllWindows()) if (!w.isDestroyed()) w.setBackgroundColor(colour);
  },
};

/**
 * G7 as amended 2026-11-17 (src/shared/runner-lifetime.ts): the runner the Studio started closes with it, unless the
 * --keep-runner switch or the setting "Keep the runner going after the Studio closes" keeps it.
 */
const keepRunner = (): KeepRunner => (switches.keepRunner ? 'switch' : theme.keepRunner ? 'setting' : null);

/** The project home (F-805): the engine's project server (src/main/project/config.ts). */
const projects = new ProjectHome({
  engine,
  keepRunner,
  recent: new RecentStore(recentFile(process.env, app.getPath('userData'))),
  // F-848 (ADR 0739 Q8): the Where choice of each project, beside the recent list; the sites file opens in the system's editor
  siteChoicesFile: path.join(path.dirname(recentFile(process.env, app.getPath('userData'))), 'site-choices.json'),
  openPath: (file) => shell.openPath(file),
  pickFolder: async () => {
    const win = BrowserWindow.getFocusedWindow() ?? BrowserWindow.getAllWindows()[0];
    const options = { title: 'Open project folder', properties: ['openDirectory' as const] };
    const r = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options);
    return r.canceled ? null : (r.filePaths[0] ?? null);
  },
  // F-835: the folder of a new project; the dialog can make a new folder (the engine then makes the project in it)
  pickNewFolder: async () => {
    const win = BrowserWindow.getFocusedWindow() ?? BrowserWindow.getAllWindows()[0];
    const options = {
      title: 'New project: choose or make its folder',
      buttonLabel: 'Make the project here',
      properties: ['openDirectory' as const, 'createDirectory' as const, 'promptToCreate' as const],
    };
    const r = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options);
    return r.canceled ? null : (r.filePaths[0] ?? null);
  },
});

/** The case editor (F-812): sessions bound to case files of the open project, saved through the engine's edit_case. */
const caseEditor = new CaseEditor({
  project: () => {
    const p = projects.state.project;
    return p ? { folder: p.folder } : null;
  },
  engine: projects.state.engine,
  service,
  startServer: (exe, folder) => ProjectServer.start(exe, folder, undefined, { readOnly: false }),
  // ADR 0737: Open a case file outside a project
  pickFile: async () => {
    const win = BrowserWindow.getFocusedWindow() ?? BrowserWindow.getAllWindows()[0];
    const options = { title: 'Open a case file', properties: ['openFile' as const], filters: [{ name: 'Case files', extensions: ['toml', 'json'] }] };
    const r = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options);
    return r.canceled ? null : (r.filePaths[0] ?? null);
  },
});
projects.onState(() => caseEditor.projectChanged());
// F-820: an installed Studio's own service starts when a project is first opened (start() runs once)
projects.onState((s) => {
  if (s.project) service.start();
});
// F-810: the open project's folder is a data root (roots.ts), so its runs' stores are read by route local
projects.onState((s) => {
  if (s.project) {
    try {
      roots.allow(s.project.folder);
    } catch {
      // not an absolute folder: route local refuses it with the reason
    }
  }
});

// Before ready: the scheme must be privileged to behave like a secure web origin (fetch, CSP 'self', module scripts).
protocol.registerSchemesAsPrivileged([
  { scheme: APP_SCHEME, privileges: { standard: true, secure: true, supportFetchAPI: true } },
]);
app.enableSandbox();

// Every web contents, whoever creates it: no navigation away from the app, no new windows, no <webview>.
app.on('web-contents-created', (_event, contents: WebContents) => {
  const refuseForeign = (e: { preventDefault(): void }, url: string): void => {
    if (!isAppUrl(url)) e.preventDefault();
  };
  contents.on('will-navigate', (e) => refuseForeign(e, e.url));
  contents.on('will-frame-navigate', (e) => refuseForeign(e, e.url));
  contents.on('will-redirect', (e) => refuseForeign(e, e.url));
  contents.on('will-attach-webview', (e) => e.preventDefault());
  contents.setWindowOpenHandler(() => ({ action: 'deny' }));
});

async function serveApp(request: Request): Promise<Response> {
  const file = resolveAppFile(RENDERER_DIR, request.url);
  if (file === null) return new Response('not found', { status: 404, headers: { 'content-type': 'text/plain' } });
  try {
    const body = await readFile(file);
    return new Response(new Uint8Array(body), {
      status: 200,
      headers: {
        'content-type': contentType(file),
        'content-security-policy': CSP_HEADER,
        'x-content-type-options': 'nosniff',
      },
    });
  } catch {
    return new Response('not found', { status: 404, headers: { 'content-type': 'text/plain' } });
  }
}

function hardenSession(): void {
  const ses = session.defaultSession;
  ses.protocol.handle(APP_SCHEME, serveApp);
  ses.webRequest.onBeforeRequest((details, callback) => callback({ cancel: isBlockedRequest(details.url) }));
  ses.webRequest.onHeadersReceived((details, callback) => {
    const headers: Record<string, string[]> = {};
    for (const [k, v] of Object.entries(details.responseHeaders ?? {})) {
      if (k.toLowerCase() !== 'content-security-policy') headers[k] = v;
    }
    headers['Content-Security-Policy'] = [CSP_HEADER];
    callback({ responseHeaders: headers });
  });
  ses.setPermissionRequestHandler((_wc, _permission, callback) => callback(false));
  ses.setPermissionCheckHandler(() => false);
  ses.setDevicePermissionHandler(() => false);
}

let readyReported = false;

function appInfo(): AppInfo {
  return {
    name: 'rcfd Studio',
    version: app.getVersion(),
    electron: process.versions.electron,
    chromium: process.versions.chrome,
    node: process.versions.node,
    platform: process.platform,
    arch: process.arch,
    packaged: app.isPackaged,
  };
}

/** Checks one request of the shell itself; anything not exactly an AppRequest is refused, with the reason. */
function parseAppRequest(raw: Record<string, unknown>): AppRequest | string {
  const id = raw['id'] as number;
  const keys = Object.keys(raw).sort().join(',');
  switch (raw['op']) {
    case 'info':
    case 'ready':
    case 'keepRunner':
    case 'theme':
      return keys === 'id,op' ? { op: raw['op'], id } : `${raw['op']}: takes no arguments`;
    case 'setKeepRunner':
      return keys === 'id,keep,op' && typeof raw['keep'] === 'boolean' ? { op: 'setKeepRunner', id, keep: raw['keep'] } : 'setKeepRunner: takes keep, true or false';
    case 'setTheme':
      return keys === 'id,op,setting' && isThemeSetting(raw['setting']) ? { op: 'setTheme', id, setting: raw['setting'] } : `setTheme: takes setting, one of ${THEME_SETTINGS.join(', ')}`;
    case 'closeAnswer': {
      const { request, answer } = raw;
      if (keys !== 'answer,id,op,request' || !Number.isSafeInteger(request) || !(CLOSE_ANSWERS as readonly unknown[]).includes(answer)) {
        return `closeAnswer: takes a request number and an answer, one of ${CLOSE_ANSWERS.join(', ')}`;
      }
      return { op: 'closeAnswer', id, request: request as number, answer: answer as CloseAnswer };
    }
    default:
      return `unknown op '${String(raw['op']).slice(0, 40)}'`;
  }
}

async function appReply(r: AppRequest, sender: WebContents): Promise<Reply> {
  switch (r.op) {
    case 'info':
      return { ok: true, result: appInfo() };
    case 'ready':
      if (!readyReported) {
        readyReported = true;
        const readyUnixMs = Date.now();
        if (STARTUP_REPORT) {
          await writeFile(STARTUP_REPORT, JSON.stringify({ readyUnixMs, electron: process.versions.electron }));
          setTimeout(() => quitWithoutAsking(), 50);
        }
      }
      return { ok: true, result: null };
    case 'keepRunner':
      return { ok: true, result: { setting: theme.keepRunner, switch: switches.keepRunner } };
    case 'setKeepRunner':
      return { ok: true, result: { setting: await theme.setKeepRunner(r.keep), switch: switches.keepRunner } };
    case 'theme':
      return { ok: true, result: theme.state(themeTargets) };
    case 'setTheme':
      return { ok: true, result: await theme.set(r.setting, themeTargets) };
    case 'closeAnswer':
      closeAnswered(sender, r.request, r.answer);
      return { ok: true, result: null };
  }
}

/** The shell's own part of a page's port. */
const appPart =
  (contents: WebContents): PartMaker =>
  (port) => {
    port.onMessage((data) => {
      const raw = data as Record<string, unknown>;
      const r = parseAppRequest(raw);
      const id = raw['id'] as number;
      const reply =
        typeof r === 'string'
          ? Promise.resolve<Reply>({ ok: false, error: { code: 'bad_request', message: r } })
          : appReply(r, contents).catch((e: unknown): Reply => ({ ok: false, error: { code: 'internal', message: e instanceof Error ? e.message : String(e) } }));
      void reply.then((x) => port.postMessage({ type: 'reply', id, reply: x }));
    });
    return { dispose: () => undefined };
  };

/** F-837: the runner's budgets of the open project through the engine (ADR 0733), with this process's last write (for undo). */
const runnerBudgets = new RunnerBudgetsEngine({
  read: () => projects.query('runner_config', {}),
  write: (args) => projects.setRunnerConfig(args),
});

/** The parts of one page's port (src/main/port.ts). */
function parts(contents: WebContents): Record<Part, PartMaker> {
  return {
    app: appPart(contents),
    service: (port) => new PortBridge(port, service),
    project: (port) => new ProjectPortBridge(port, projects, claudeCode),
    data: (port) => new DataPortBridge(port, data),
    case: (port) => new CasePortBridge(port, caseEditor),
    run: (port) =>
      new RunPortBridge(port, {
        query: () => (projects.state.project ? (tool, args) => projects.query(tool, args) : null),
        now: () => new Date().toISOString(),
        // F-837: the runner's budgets of the open folder, its run's report in the system's program, Save PNG of the page
        extras: {
          folder: () => projects.state.project?.folder ?? null,
          budgets: runnerBudgets,
          openPath: (file) => shell.openPath(file),
          png: {
            capture: async (rect) => {
              const image = await contents.capturePage(rect);
              const size = image.getSize();
              return { png: new Uint8Array(image.toPNG()), width: size.width, height: size.height };
            },
            savePath: async (name) => {
              const win = BrowserWindow.fromWebContents(contents) ?? undefined;
              const options = {
                title: 'Save the field view as PNG',
                defaultPath: path.join(app.getPath('pictures'), name),
                filters: [{ name: 'PNG image', extensions: ['png'] }],
                properties: ['createDirectory' as const, 'showOverwriteConfirmation' as const],
              };
              const r = win ? await dialog.showSaveDialog(win, options) : await dialog.showSaveDialog(options);
              return r.canceled || !r.filePath ? null : r.filePath;
            },
          },
        },
      }),
    provenance: (port) =>
      new ProvenancePortBridge(port, {
        project: () => {
          const v = projects.state.project;
          return v ? { query: (tool, args) => projects.query(tool, args), folder: v.folder, engine: { name: v.engine.name, version: v.engine.version } } : null;
        },
        copy: (text) => clipboard.writeText(text),
        now: () => new Date().toISOString(),
      }),
  };
}

/** The port of each web contents: replaced on every load of one of our own pages, closed when the contents go away. */
const ports = new Map<number, StudioPort>();

function offerPort(contents: WebContents): void {
  ports.get(contents.id)?.dispose();
  ports.delete(contents.id);
  if (contents.isDestroyed() || !isAppUrl(contents.getURL())) return;
  const { port1, port2 } = new MessageChannelMain();
  const adapted: PortLike = {
    postMessage: (m) => port1.postMessage(m),
    onMessage: (listener) => {
      port1.on('message', (e) => listener(e.data));
    },
    onClose: (listener) => {
      port1.on('close', listener);
    },
    close: () => port1.close(),
  };
  ports.set(contents.id, new StudioPort(adapted, parts(contents)));
  port1.start();
  contents.postMessage(PORT_CHANNEL, null, [port2]);
}

/**
 * Test runs only: RCFD_TEST_HEADLESS=1 (set by playwright.config.ts). Electron has no headless mode, a hidden window never
 * paints (screenshots wait for it) and an off-screen one gets other sizes, so the window is shown in place but fully
 * transparent (not on Linux, where a transparent window is not painted: there the tests run under xvfb), passing mouse
 * input through, without a taskbar button and without taking the focus; background throttling is off so its frames and
 * timers run as in a window in front. Unset, the window and its settings are as before.
 */
const HEADLESS = process.env.RCFD_TEST_HEADLESS === '1';

/** The window background of the theme now (nativeTheme says whether the system is dark, for System). */
function themeBackground(): string {
  // the same rule as ThemePreference.apply: resolve System by the system's colours
  return backgroundOf(theme.setting, nativeTheme.shouldUseDarkColors);
}

function openWindow(): void {
  const win = new BrowserWindow({
    width: 1280,
    height: 800,
    show: false,
    // F-818: the theme's ground, so the window is never white before a dark page paints
    backgroundColor: themeBackground(),
    // opacity 0 only off Linux: Chromium on X11 takes a fully transparent window for a hidden one and stops painting it
    // (screenshots time out, frames drop to one a second); Linux test runs use a virtual display (xvfb) instead
    ...(HEADLESS ? { skipTaskbar: true, ...(process.platform === 'linux' ? {} : { opacity: 0 }), focusable: true } : {}),
    webPreferences: {
      ...(HEADLESS ? { backgroundThrottling: false } : {}),
      preload: PRELOAD,
      sandbox: true,
      contextIsolation: true,
      nodeIntegration: false,
      nodeIntegrationInWorker: false,
      nodeIntegrationInSubFrames: false,
      webSecurity: true,
      allowRunningInsecureContent: false,
      webviewTag: false,
      experimentalFeatures: false,
      navigateOnDragDrop: false,
      safeDialogs: true,
    },
  });
  const contents = win.webContents;
  const id = contents.id;
  // dom-ready: the preload script has run and listens for the port; it queues the page's calls until then
  contents.on('dom-ready', () => offerPort(contents));
  contents.once('destroyed', () => {
    ports.get(id)?.dispose();
    ports.delete(id);
  });
  // F-837: a close of the window (its close button, Alt+F4, the system's Close) asks the page first, which asks the user
  // when a case has unsaved changes; the quit below asks the same way before anything is stopped
  win.on('close', (e) => {
    if (closeAllowed.has(win)) return;
    e.preventDefault();
    void askToClose(win).then(async (ok) => {
      if (!ok || win.isDestroyed()) return;
      // G7 as amended 2026-11-17: the last window's close ends the open project's runner as the page's answer says,
      // while the window is still there (Stop runs and close waits for the runs to end)
      if (BrowserWindow.getAllWindows().filter((w) => !w.isDestroyed()).length === 1) await endRunner();
      if (win.isDestroyed()) return;
      closeAllowed.add(win);
      win.close();
    });
  });
  win.once('ready-to-show', () => {
    if (!HEADLESS) return win.show();
    win.setIgnoreMouseEvents(true);
    win.showInactive();
    // a window that never has the system focus fires no focus events; the page is told it has the focus, as headless
    // Chromium does
    try {
      contents.debugger.attach('1.3');
      void contents.debugger.sendCommand('Emulation.setFocusEmulationEnabled', { enabled: true }).catch(() => undefined);
    } catch {
      // another debugger client is attached already: the page runs without focus emulation
    }
  });
  void win.loadURL(APP_ENTRY);
}

void app.whenReady().then(() => {
  hardenSession();
  // F-818: the native parts in the theme before the window opens; System follows the system's changes
  theme.apply(themeTargets);
  nativeTheme.on('updated', () => {
    if (theme.setting === 'system') themeTargets.setBackground(themeBackground());
  });
  // F-820: the engine's own rcfd starts with the first project; at launch only a service left running is found again (G7)
  if (serviceSetup.mode === 'spawn' && serviceSetup.start === 'project') void service.findRunning();
  else service.start();
  // F-837: `rcfd-studio <PROJECT_DIR>` opens that folder (after the recent list is read, so it goes to its head)
  const asked = projectArgument(process.argv, process.defaultApp === true, process.cwd());
  void projects.init().then(() => (asked ? projects.open(asked) : undefined));
  openWindow();
});
app.on('window-all-closed', () => app.quit());

// ---- F-837: save or discard before closing (the page asks: src/renderer/case/closeGuard.tsx)
//
// A request goes to the page on CLOSE_REQUEST_CHANNEL; the page answers `asking` at once, then `close` or `cancel` once
// the user has chosen (with no unsaved change, `close` straight after). A page that does not say `asking` within
// CLOSE_ACK_MS (hung, crashed, not loaded) cannot hold the window: it closes. A page that crashes or goes away while
// asking lets the window close; a page that loads again ends the question as a cancel, so a second close asks again.
//
// Test mode (RCFD_TEST_HEADLESS=1) quits without asking: Playwright's close() is app.quit(), and a test that leaves a
// change unsaved must not hang its teardown. A close of the window itself (BrowserWindow.close(), what the close button
// and Alt+F4 do) still asks there, so the tests can answer it. The P10 measurement's quit does not ask either.
const CLOSE_ACK_MS = 3000;
/** Windows the page let close (or that close as the app quits): their next close event goes through. */
const closeAllowed = new WeakSet<BrowserWindow>();
/** A quit that does not ask the windows (test mode, the P10 measurement); a window's own close still asks. */
let quitWithoutAskingSet = HEADLESS;
let closeSeq = 0;
/** Requests waiting for the page's answer, by number: the page that was asked, and how to settle the request. */
const closeRequests = new Map<number, { contents: WebContents; ack: () => void; done: (ok: boolean) => void }>();
/** The request in flight per window, shared by its close event and the quit. */
const closeAsks = new Map<BrowserWindow, Promise<boolean>>();

function askToClose(win: BrowserWindow): Promise<boolean> {
  const asked = closeAsks.get(win);
  if (asked) return asked;
  const contents = win.webContents;
  if (win.isDestroyed() || contents.isDestroyed() || contents.isCrashed()) return Promise.resolve(true);
  const n = ++closeSeq;
  const p = new Promise<boolean>((resolve) => {
    let settled = false;
    const gone = (): void => done(true);
    const reloaded = (): void => done(false);
    const timer = setTimeout(() => done(true), CLOSE_ACK_MS);
    function done(ok: boolean): void {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      closeRequests.delete(n);
      closeAsks.delete(win);
      if (!contents.isDestroyed()) {
        contents.off('render-process-gone', gone);
        contents.off('did-navigate', reloaded);
        contents.off('destroyed', gone);
      }
      resolve(ok);
    }
    contents.once('render-process-gone', gone);
    contents.once('did-navigate', reloaded);
    contents.once('destroyed', gone);
    closeRequests.set(n, { contents, ack: () => clearTimeout(timer), done });
    ports.get(contents.id)?.push({ kind: 'close', request: n });
  });
  closeAsks.set(win, p);
  return p;
}

function closeAnswered(sender: WebContents, n: number, answer: CloseAnswer): void {
  const r = closeRequests.get(n);
  if (!r || r.contents !== sender) return;
  if (answer === 'asking') return r.ack();
  if (answer === 'stop-runs' || answer === 'keep-runs') runnerAnswer = answer === 'stop-runs' ? 'stop' : 'keep';
  r.done(answer !== 'cancel');
}

// G7 as amended 2026-11-17 (src/shared/runner-lifetime.ts): the page's answer for the active runs of the runner the
// Studio owns. A close that did not ask (test mode's quit, a page that did not answer) is `unasked`: an idle owned
// runner is shut down, one with active runs is kept. Done once, before the project server stops.
let runnerAnswer: RunnerChoice = 'unasked';
let runnerEnded: Promise<void> | null = null;
const RUNNER_END_MS = 60_000;
function endRunner(): Promise<void> {
  runnerEnded ??= Promise.race([projects.endRunner(runnerAnswer), new Promise<void>((done) => setTimeout(done, RUNNER_END_MS))]).catch(() => undefined);
  return runnerEnded;
}

function quitWithoutAsking(): void {
  quitWithoutAskingSet = true;
  app.quit();
}

// Quitting: every window is asked first (F-837), then the open project's runner gets the answer's step (G7 as amended
// 2026-11-17), then the client stops; a service this start of the Studio started is stopped too (with --keep-runner or
// the setting, only when it holds no session, as before; one found running only then, client.ts). A window that cancels
// cancels the quit, and nothing is stopped.
let serviceStopped = false;
let quitAsking = false;
app.on('before-quit', (e) => {
  if (serviceStopped) return;
  e.preventDefault();
  if (quitAsking) return;
  quitAsking = true;
  const windows = BrowserWindow.getAllWindows().filter((w) => !w.isDestroyed());
  const asks = quitWithoutAskingSet ? [] : windows.filter((w) => !closeAllowed.has(w)).map((w) => askToClose(w));
  void Promise.all(asks).then((answers) => {
    quitAsking = false;
    if (!answers.every(Boolean)) return;
    for (const w of windows) closeAllowed.add(w);
    serviceStopped = true;
    // the project server of an open project ends with the Studio: it only reads, and holds no run (G7)
    void endRunner()
      .then(() => {
        const atMost = new Promise((done) => setTimeout(done, 3000));
        return Promise.race([
          Promise.all([service.shutdown({ keepWithSessions: keepRunner() !== null }), projects.shutdown(), caseEditor.shutdown()]),
          atMost,
        ]);
      })
      .catch(() => undefined)
      .finally(() => app.quit());
  });
});
