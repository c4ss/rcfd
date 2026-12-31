// Main process of rcfd Studio: the hardened shell of docs/studio-guardrails.md G10 (F-801).
//
// - Every renderer is sandboxed (app.enableSandbox and the window's own settings), context-isolated, with Node
//   integration off and web security on.
// - The renderer is served from app://studio/ by a protocol handler that only reads the built renderer directory.
//   Each response carries the Content Security Policy header (and src/renderer/index.html repeats it in a <meta>).
// - No remote content: requests to http(s), ws(s), ftp and file are cancelled at the network layer; navigation away
//   from app://studio/ and every window.open are refused; <webview> cannot be attached; permission requests and checks
//   are denied.
// - IPC: one ipcMain.handle per channel of the allow-list in src/shared/ipc.ts, and only for senders that are our own
//   pages.
//
// - The solver service (F-803): this process holds the connections (src/main/service/); after each load of an app page
//   the page's preload script gets one MessagePort on SERVICE_PORT_CHANNEL, and every message on it is checked against
//   the service allow-list of src/shared/service.ts (src/main/service/bridge.ts). The renderer has no other way to it.
// - The project folder (F-805): the same way, a second MessagePort on PROJECT_PORT_CHANNEL (src/main/project/), checked
//   against src/shared/project.ts. The folder is read through the engine's project server (rcfd-mcp, read-only).
// - The case editor (F-812): a third MessagePort on CASE_PORT_CHANNEL (src/main/case/), checked against
//   src/shared/case.ts. Saving and making cases go through a project server started without --read-only, on which this
//   process calls only the tools of CASE_TOOLS.
// - The run workspace (F-810): a MessagePort on RUN_PORT_CHANNEL (src/main/run/), checked against
//   src/shared/run.ts; a run's histories are read by the open project's read-only project server. Opening a project
//   makes its folder a data root, so the workspace reads its runs' stores (runs/<id>/fields) through route local.
// - Claude Code (ADR 0801 Addendum 23): nothing embedded. The project port registers the engine's project server with
//   Claude Code (`claude mcp add --scope local`, src/main/claudecode/) and opens a terminal running `claude` in the folder.
// - Provenance (F-828): a MessagePort on PROVENANCE_PORT_CHANNEL (src/main/provenance/), checked against
//   src/shared/provenance.ts; a run's record is read by the open project's read-only project server, and Copy writes the
//   system clipboard here (the page has no clipboard permission).
// - The theme (F-818): theme.get and theme.set of the allow-list; the setting is kept in the user data
//   (src/main/theme.ts), and nativeTheme.themeSource and each window's background colour follow it, so a dark start
//   shows no white ground before the page paints.
//
// - Screens only (F-1521, ADR 1625): with a project folder and without --pages there is no main window, only the windows of
//   the project that Claude has opened, and the Studio ends by itself without one (src/main/screens.ts). With nothing to
//   show, a person who started it sees one small window that says what this is and how Claude opens something (F-1546).
//
// Service and file I/O live in this process, never in the renderer.
import {
  app,
  BrowserWindow,
  clipboard,
  dialog,
  ipcMain,
  MessageChannelMain,
  nativeTheme,
  protocol,
  screen,
  session,
  shell,
  type IpcMainInvokeEvent,
  type MessagePortMain,
  type WebContents,
} from 'electron';
import { statSync } from 'node:fs';
import { readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { CHANNELS, CLOSE_ANSWERS, CLOSE_REQUEST_CHANNEL, type AppInfo, type Channel, type CloseAnswer, type IpcContract } from '../shared/ipc.js';
import { backgroundOf, preferencesFile, ThemePreference, type ThemeTargets } from './theme.js';
import { SERVICE_PORT_CHANNEL } from '../shared/service.js';
import { PROJECT_ANSWER_CHANNEL, PROJECT_PORT_CHANNEL } from '../shared/project.js';
import { CASE_PORT_CHANNEL } from '../shared/case.js';
import { RUN_PORT_CHANNEL } from '../shared/run.js';
import { RunPortBridge, type RunPortLike } from './run/bridge.js';
import { RunnerBudgetsEngine } from './run/extras.js';
import { CloseRequest, type Choice, type Question } from './closeQuestion.js';
import { endDumping, isDumpingCore } from './coreDump.js';
import { engineSwitches, projectArgument } from './project/argv.js';
import { PROVENANCE_PORT_CHANNEL } from '../shared/provenance.js';
import { ProvenancePortBridge, type ProvenancePortLike } from './provenance/bridge.js';
import { CasePortBridge, type CasePortLike } from './case/bridge.js';
import { CaseEditor } from './case/editor.js';
import { ProjectServer } from './project/server.js';
import { ProjectPortBridge, type ProjectPortLike } from './project/bridge.js';
import { engineConfig, recentFile } from './project/config.js';
import { chooseEngine, defaultEngine, locateClaude } from './engine/locate.js';
import { ClaudeCode } from './claudecode/register.js';
import { launchTerminal, runClaude } from './claudecode/terminal.js';
import { projectCli, rcfdBeside } from './project/create.js';
import { ProjectHome } from './project/home.js';
import { RecentStore } from './project/recent.js';
import { PortBridge, type PortLike } from './service/bridge.js';
import { ServiceClient } from './service/client.js';
import { serviceConfig } from './service/config.js';
import type { KeepRunner, RunnerChoice } from '../shared/runner-lifetime.js';
import { deriveEngine } from './data/derive.js';
import { DataPorts } from './data/port.js';
import { afterFailure, ScreensLife, screensOnly, showsScreens, showsSmall, type Listed } from './screens.js';
import { WindowPlaces, windowTitle } from './places.js';
import { placeRect, SceneWindowSet, type SceneNative } from './windows.js';
import { READING_HASH, SMALL_HASH, WINDOW_HASH } from '../shared/windows.js';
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
/** F-837: `rcfd-studio <PROJECT_DIR>`. */
const asked = projectArgument(process.argv, process.defaultApp === true, process.cwd());
/** F-1521 (ADR 1625): only the project's windows, no main window. */
const SCREENS = showsScreens(process.argv, asked);
const engineChoice = chooseEngine(process.env, switches, defaultEngine(process.env, app.isPackaged, process.resourcesPath, app.getAppPath()), isFile);

/** The solver service (src/main/service/config.ts names the switches and variables that choose it). */
const serviceSetup = serviceConfig(process.env, path.join(app.getPath('userData'), 'service'), engineChoice, switches.service, isFile);
const service = new ServiceClient(serviceSetup);
/** Bulk field data (F-804): R2 reads local stores inside the data roots, R1 goes through the service (src/main/data/). */
const roots = DataRoots.fromEnv(process.env);
// ADR 0738: the engine's rcfd makes the derived pictures of a local store (src/main/data/derive.ts)
const data = new StudioData(service, roots, undefined, deriveEngine(process.env, isFile, engineChoice));
const dataPorts = new DataPorts(data);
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

/** F-1421: the windows that show a scene of the project (src/main/windows.ts); every other one is a main window. */
const sceneNatives = new Set<BrowserWindow>();
const mainWindows = (): BrowserWindow[] => BrowserWindow.getAllWindows().filter((w) => !w.isDestroyed() && !sceneNatives.has(w));

/** The project home (F-805): the engine's project server (src/main/project/config.ts). */
const projects = new ProjectHome({
  engine,
  ...(SCREENS ? { screens: true, startServer: (exe: string, folder: string) => ProjectServer.start(exe, folder, Infinity, { canvas: true, screens: true }) } : {}),
  keepRunner,
  recent: new RecentStore(recentFile(process.env, app.getPath('userData'))),
  // F-848 (ADR 0739 Q8): the Where choice of each project, beside the recent list; the sites file opens in the system's editor
  siteChoicesFile: path.join(path.dirname(recentFile(process.env, app.getPath('userData'))), 'site-choices.json'),
  openPath: (file) => shell.openPath(file),
  pickFolder: async () => {
    const win = BrowserWindow.getFocusedWindow() ?? mainWindows()[0];
    const options = { title: 'Open project folder', properties: ['openDirectory' as const] };
    const r = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options);
    return r.canceled ? null : (r.filePaths[0] ?? null);
  },
  // F-835: the folder of a new project; the dialog can make a new folder (the engine then makes the project in it)
  pickNewFolder: async () => {
    const win = BrowserWindow.getFocusedWindow() ?? mainWindows()[0];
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
    const win = BrowserWindow.getFocusedWindow() ?? mainWindows()[0];
    const options = { title: 'Open a case file', properties: ['openFile' as const], filters: [{ name: 'Case files', extensions: ['toml', 'json'] }] };
    const r = win ? await dialog.showOpenDialog(win, options) : await dialog.showOpenDialog(options);
    return r.canceled ? null : (r.filePaths[0] ?? null);
  },
});
projects.onState(() => caseEditor.projectChanged());
// F-820: an installed Studio's own service starts when a project is first opened (start() runs once)
projects.onState((s) => {
  // F-1521: a window reads its stores and pictures without it
  if (s.project && !SCREENS) service.start();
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

/** Refuses a call that carries arguments: the renderer is not trusted to send the shapes it is typed to send. */
function noArgs(channel: Channel, args: unknown[]): void {
  if (args.length !== 0) throw new Error(`${channel}: takes no arguments`);
}

type Handler<C extends Channel> = (args: unknown[], sender: WebContents) => IpcContract[C]['reply'] | Promise<IpcContract[C]['reply']>;

/** One handler per channel of the allow-list. Each checks its own arguments, which arrive from the renderer untyped. */
const handlers: { [C in Channel]: Handler<C> } = {
  'app.info': (args) => {
    noArgs('app.info', args);
    return appInfo();
  },
  'app.ready': async (args) => {
    noArgs('app.ready', args);
    if (readyReported) return;
    readyReported = true;
    const readyUnixMs = Date.now();
    if (STARTUP_REPORT) {
      await writeFile(STARTUP_REPORT, JSON.stringify({ readyUnixMs, electron: process.versions.electron }));
      setTimeout(() => quitWithoutAsking(), 50);
    }
  },
  'runner.keep.get': (args) => {
    noArgs('runner.keep.get', args);
    return { setting: theme.keepRunner, switch: switches.keepRunner };
  },
  'runner.keep.set': async (args) => {
    if (args.length !== 1) throw new Error('runner.keep.set: takes one argument, true or false');
    return { setting: await theme.setKeepRunner(args[0]), switch: switches.keepRunner };
  },
  'theme.get': (args) => {
    noArgs('theme.get', args);
    return theme.state(themeTargets);
  },
  'theme.set': (args) => {
    if (args.length !== 1) throw new Error('theme.set: takes one argument, the setting');
    return theme.set(args[0], themeTargets);
  },
  'app.closeAnswer': (args, sender) => {
    const [request, answer] = args;
    if (args.length !== 2 || !Number.isSafeInteger(request) || !(CLOSE_ANSWERS as readonly unknown[]).includes(answer)) {
      throw new Error(`app.closeAnswer: takes a request number and one of ${CLOSE_ANSWERS.join(', ')}`);
    }
    closeAnswered(sender, request as number, answer as CloseAnswer);
  },
};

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

/** Only our own pages may call: the sending frame must still be on app://studio/. */
function trusted(event: IpcMainInvokeEvent): boolean {
  const frame = event.senderFrame;
  return frame !== null && isAppUrl(frame.url);
}

function registerIpc(): void {
  for (const channel of CHANNELS) {
    const handler: (args: unknown[], sender: WebContents) => unknown = handlers[channel];
    ipcMain.handle(channel, (event, ...args: unknown[]) => {
      if (!trusted(event)) throw new Error(`${channel}: refused, the sender is not an rcfd Studio page`);
      return handler(args, event.sender);
    });
  }
}

/** The service port of each web contents: replaced on every load, closed when the contents go away. */
const servicePorts = new Map<number, PortBridge>();

const adaptPort = (p: MessagePortMain): PortLike => ({
  postMessage: (m) => p.postMessage(m),
  onMessage: (listener) => {
    p.on('message', (e) => listener(e.data));
  },
  onClose: (listener) => {
    p.on('close', listener);
  },
  close: () => p.close(),
});

/** The project port of each web contents (F-805), like the service port. */
const projectPorts = new Map<number, ProjectPortBridge>();

let nextProjectLine = 1;

/** Requests come over the port; states and replies go by PROJECT_ANSWER_CHANNEL, which no frame holds up (F-1370). */
const adaptProjectPort = (p: MessagePortMain, contents: WebContents, line: number): ProjectPortLike => ({
  postMessage: (m) => {
    // as when the port was handed over: only a page of ours; the bridge closes the line when this throws
    if (contents.isDestroyed() || !isAppUrl(contents.getURL())) throw new Error('the window has no Studio page');
    contents.send(PROJECT_ANSWER_CHANNEL, line, m);
  },
  onMessage: (listener) => {
    p.on('message', (e) => listener(e.data));
  },
  onClose: (listener) => {
    p.on('close', listener);
  },
  close: () => p.close(),
});

function offerProjectPort(contents: WebContents): void {
  projectPorts.get(contents.id)?.dispose();
  projectPorts.delete(contents.id);
  if (contents.isDestroyed() || !isAppUrl(contents.getURL())) return;
  const { port1, port2 } = new MessageChannelMain();
  // the port and its line number first: the bridge says the state at once, and the page must know the line by then
  const line = nextProjectLine++;
  contents.postMessage(PROJECT_PORT_CHANNEL, line, [port2]);
  projectPorts.set(contents.id, new ProjectPortBridge(adaptProjectPort(port1, contents, line), projects, claudeCode));
  port1.start();
}

/** The case port of each web contents (F-812), like the project port. */
const casePorts = new Map<number, CasePortBridge>();

const adaptCasePort = (p: MessagePortMain): CasePortLike => ({
  postMessage: (m) => p.postMessage(m),
  onMessage: (listener) => {
    p.on('message', (e) => listener(e.data));
  },
  onClose: (listener) => {
    p.on('close', listener);
  },
  close: () => p.close(),
});

function offerCasePort(contents: WebContents): void {
  casePorts.get(contents.id)?.dispose();
  casePorts.delete(contents.id);
  if (contents.isDestroyed() || !isAppUrl(contents.getURL())) return;
  const { port1, port2 } = new MessageChannelMain();
  casePorts.set(contents.id, new CasePortBridge(adaptCasePort(port1), caseEditor));
  port1.start();
  contents.postMessage(CASE_PORT_CHANNEL, null, [port2]);
}

/** F-837: the runner's budgets of the open project through the engine (ADR 0733), with this process's last write (for undo). */
const runnerBudgets = new RunnerBudgetsEngine({
  read: () => projects.query('runner_config', {}),
  write: (args) => projects.setRunnerConfig(args),
});

/** The run port of each web contents (F-810), like the case port. */
const runPorts = new Map<number, RunPortBridge>();

const adaptRunPort = (p: MessagePortMain): RunPortLike => ({
  postMessage: (m) => p.postMessage(m),
  onMessage: (listener) => {
    p.on('message', (e) => listener(e.data));
  },
  onClose: (listener) => {
    p.on('close', listener);
  },
  close: () => p.close(),
});

function offerRunPort(contents: WebContents): void {
  runPorts.get(contents.id)?.dispose();
  runPorts.delete(contents.id);
  if (contents.isDestroyed() || !isAppUrl(contents.getURL())) return;
  const { port1, port2 } = new MessageChannelMain();
  runPorts.set(
    contents.id,
    new RunPortBridge(adaptRunPort(port1), {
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
  );
  port1.start();
  contents.postMessage(RUN_PORT_CHANNEL, null, [port2]);
}

/** The provenance port of each web contents (F-828), like the run port. */
const provenancePorts = new Map<number, ProvenancePortBridge>();

const adaptProvenancePort = (p: MessagePortMain): ProvenancePortLike => ({
  postMessage: (m) => p.postMessage(m),
  onMessage: (listener) => {
    p.on('message', (e) => listener(e.data));
  },
  onClose: (listener) => {
    p.on('close', listener);
  },
  close: () => p.close(),
});

function offerProvenancePort(contents: WebContents): void {
  provenancePorts.get(contents.id)?.dispose();
  provenancePorts.delete(contents.id);
  if (contents.isDestroyed() || !isAppUrl(contents.getURL())) return;
  const { port1, port2 } = new MessageChannelMain();
  provenancePorts.set(
    contents.id,
    new ProvenancePortBridge(adaptProvenancePort(port1), {
      project: () => {
        const v = projects.state.project;
        return v ? { query: (tool, args) => projects.query(tool, args), folder: v.folder, engine: { name: v.engine.name, version: v.engine.version } } : null;
      },
      copy: (text) => clipboard.writeText(text),
      now: () => new Date().toISOString(),
    }),
  );
  port1.start();
  contents.postMessage(PROVENANCE_PORT_CHANNEL, null, [port2]);
}

/** After a load of one of our own pages: a new port for its preload script, and the old one closed. */
function offerServicePort(contents: WebContents): void {
  servicePorts.get(contents.id)?.dispose();
  servicePorts.delete(contents.id);
  if (contents.isDestroyed() || !isAppUrl(contents.getURL())) return;
  const { port1, port2 } = new MessageChannelMain();
  servicePorts.set(contents.id, new PortBridge(adaptPort(port1), service));
  port1.start();
  contents.postMessage(SERVICE_PORT_CHANNEL, null, [port2]);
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

/** The small window's size. */
const SMALL = { width: 460, height: 340, useContentSize: true, resizable: false, maximizable: false, fullscreenable: false, autoHideMenuBar: true };

/** `small`: the page of the small window (F-1546). `scene`: the window of a scene (F-1421), with the same settings, preload and ports as the main window. */
function openWindow(scene: { readonly name: string; readonly place: string; readonly step: number } | null = null, small: string | null = null): BrowserWindow {
  /** Not a main window: it has nothing to save, and is not asked before a close. */
  const aside = scene !== null || small !== null;
  const win = new BrowserWindow({
    width: 1280,
    height: 800,
    ...(scene ? { ...placeRect(scene.place, screen.getPrimaryDisplay().workArea, scene.step), autoHideMenuBar: true } : {}),
    ...(small === null ? {} : SMALL),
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
  contents.on('dom-ready', () => {
    offerServicePort(contents);
    offerProjectPort(contents);
    offerCasePort(contents);
    offerRunPort(contents);
    offerProvenancePort(contents);
    dataPorts.offer(contents);
  });
  contents.once('destroyed', () => {
    dataPorts.drop(id);
    servicePorts.get(id)?.dispose();
    servicePorts.delete(id);
    projectPorts.get(id)?.dispose();
    projectPorts.delete(id);
    casePorts.get(id)?.dispose();
    casePorts.delete(id);
    runPorts.get(id)?.dispose();
    runPorts.delete(id);
    provenancePorts.get(id)?.dispose();
    provenancePorts.delete(id);
  });
  if (aside) sceneNatives.add(win);
  // F-837: a close of the window (its close button, Alt+F4, the system's Close) asks the page first, which asks the user
  // when a case has unsaved changes; the quit below asks the same way before anything is stopped
  win.on('close', (e) => {
    if (aside || closeAllowed.has(win)) return;
    e.preventDefault();
    void askToClose(win).then((ok) => closeAnsweredWindow(win, ok));
  });
  if (!aside) {
    watchForCrash(win);
    // F-1421: the last main window takes the scenes' windows with it, and the Studio quits as it did before them
    win.once('closed', () => {
      if (mainWindows().length === 0) scenes.end();
    });
  }
  win.once('ready-to-show', () => {
    // F-1421: the window of a scene never takes the focus
    if (!HEADLESS) return scene ? win.showInactive() : win.show();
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
  void win.loadURL(scene ? `${APP_ENTRY}${WINDOW_HASH}${scene.name}` : `${APP_ENTRY}${small ?? ''}`);
  return win;
}

/** F-1546 (ADR 1625, addendum 3): the one small window where there is nothing to show; `project`: the open one's name. */
function openSmall(project: string | null, hash = SMALL_HASH): BrowserWindow {
  const win = openWindow(null, project === null ? hash : `${hash}/${encodeURIComponent(project)}`);
  win.once('closed', () => sceneNatives.delete(win));
  return win;
}

/** F-1595 (ADR 1680 D7): where the windows of this user's other Studios stand, and whether there is one. */
const places = new WindowPlaces(path.join(app.getPath('userData'), 'window-places'));
app.once('quit', () => places.end());
/** The windows of scenes by name, for their titles. */
const sceneTitles = new Map<BrowserWindow, string>();
let projectName: string | null = null;
function retitle(): void {
  const others = sceneTitles.size > 0 && places.others();
  for (const [win, name] of sceneTitles) {
    const title = windowTitle(name, projectName, others);
    if (!win.isDestroyed() && win.getTitle() !== title) win.setTitle(title);
  }
}

/** F-1421 (ADR 1533 D8): one window of a scene. A page that crashed is loaded again, at most once in SCENE_RELOAD_MS. */
const SCENE_RELOAD_MS = 10_000;
function openScene(name: string, place: string, closed: () => void): SceneNative {
  projects.windowOpened(name);
  const win = openWindow({ name, place, step: places.take(place, name) });
  sceneTitles.set(win, name);
  // the page says its name; the project is added here
  win.on('page-title-updated', (e) => {
    e.preventDefault();
    retitle();
  });
  // F-1423 (ADR 1552 D5): only a hand on the frame sends these, setBounds does not (Windows and macOS; Linux has neither)
  win.on('will-move', () => projects.windowTouched(name));
  win.on('will-resize', () => projects.windowTouched(name));
  let ended = false;
  let reloaded = -Infinity;
  win.once('closed', () => {
    sceneNatives.delete(win);
    sceneTitles.delete(win);
    places.leave(name);
    if (!ended && !closeAllowed.has(win)) closed();
  });
  win.webContents.on('render-process-gone', (_e, details) => {
    if (details.reason === 'clean-exit' || win.isDestroyed() || performance.now() - reloaded < SCENE_RELOAD_MS) return;
    reloaded = performance.now();
    win.webContents.reload();
  });
  return {
    move: (to) => win.setBounds(placeRect(to, screen.getDisplayMatching(win.getBounds()).workArea, places.take(to, name))),
    raise: () => {
      if (win.isMinimized()) win.showInactive();
      win.moveTop();
    },
    // it holds nothing to lose, so it does not wait for its page
    end: () => {
      ended = true;
      if (!win.isDestroyed()) win.destroy();
    },
  };
}
const scenes = new SceneWindowSet({ make: openScene, close: (name) => projects.window('close', name), follows: (name) => projects.windowFollows(name) });
projects.onState((s) => {
  projectName = s.project ? (s.project.info?.name ?? path.basename(s.project.folder)) : null;
  scenes.update(s.project);
  retitle();
});

/** F-1521 (ADR 1625 D3): how long the reason of a failed start stays on the screen. */
const SCREENS_FAILED_MS = 60_000;
/** F-1521: the project's windows and nothing else, until none is open. */
function showScreens(folder: string | null): void {
  const failed = (why: string): Promise<void> => {
    console.error(`rcfd Studio: ${why}`);
    const say = async (): Promise<boolean> => {
      if (HEADLESS) return false;
      const buttons = folder ? ['Try again', 'End'] : ['End'];
      const options = { type: 'error' as const, title: 'rcfd Studio', message: 'The windows of the project cannot be shown.', detail: why, buttons, defaultId: 0, cancelId: buttons.length - 1, signal: AbortSignal.timeout(SCREENS_FAILED_MS) };
      return (await dialog.showMessageBox(options)).response < buttons.length - 1;
    };
    return afterFailure({ close: () => projects.shutdown(), say, again: () => begin(), end: () => app.exit(1) });
  };
  if (!folder) return void failed('--screens needs the project folder: rcfd-studio --screens <PROJECT_DIR>');
  // the folder it was started in, often the project's, is not held
  process.chdir(path.dirname(process.execPath));
  const list = async (): Promise<Listed | null> => {
    if (!engine.configured) return null;
    const r = await projectCli(rcfdBeside(engine.path), ['project', 'window-list', folder]);
    return r.ok ? { open: Number(r.result['open']), studios: Number(r.result['studios']) } : null;
  };
  // a tool has its own answer and starts it for a window; a person sees why there is none (addendum 3, G2)
  let small: BrowserWindow | null = null;
  const smallWindow = {
    show: () => {
      small = openSmall(projectName);
      small.once('closed', () => life.smallClosed());
    },
    hide: () => small?.destroy(),
  };
  // F-1689: also for a tool, since a start that takes minutes looks like none
  let reads: BrowserWindow | null = null;
  const reading = {
    show: () => {
      reads = openSmall(path.basename(folder), READING_HASH);
      reads.once('closed', () => life.readingClosed());
    },
    hide: () => reads?.destroy(),
  };
  const newLife = (): ScreensLife =>
    new ScreensLife({
      open: () => projects.open(folder),
      close: () => projects.close(),
      reconnect: () => projects.refresh(),
      list,
      ...(screensOnly(process.argv) ? {} : { small: smallWindow }),
      reading,
      end: (why) => (why === null ? quitWithoutAsking() : void failed(why)),
    });
  let life = newLife();
  const begin = (): void => {
    life = newLife();
    void projects.open(folder);
  };
  projects.onState((s) => life.update(s));
  void projects.init().then(() => projects.open(folder));
}

void app.whenReady().then(() => {
  hardenSession();
  registerIpc();
  places.begin(retitle);
  // F-818: the native parts in the theme before the window opens; System follows the system's changes
  theme.apply(themeTargets);
  nativeTheme.on('updated', () => {
    if (theme.setting === 'system') themeTargets.setBackground(themeBackground());
  });
  if (SCREENS) return showScreens(asked);
  // its close is the close of the last window, which ends the program
  if (showsSmall(process.argv, asked)) return void openSmall(null);
  // F-820: the engine's own rcfd starts with the first project; at launch only a service left running is found again (G7)
  if (serviceSetup.mode === 'spawn' && serviceSetup.start === 'project') void service.findRunning();
  else service.start();
  // F-837: `rcfd-studio --pages <PROJECT_DIR>` opens that folder (after the recent list is read, so it goes to its head)
  void projects.init().then(() => (asked ? projects.open(asked) : undefined));
  openWindow();
});
// F-1521: without a main window the rule of src/main/screens.ts decides
app.on('window-all-closed', () => {
  if (!SCREENS) app.quit();
});

// ---- F-837: save or discard before closing (the page asks: src/renderer/case/closeGuard.tsx)
//
// A request goes to the page on CLOSE_REQUEST_CHANNEL; the page answers `asking` at once, then `close` or `cancel` once
// the user has chosen (with no unsaved change, `close` straight after). A page that does not say `asking` within
// CLOSE_ACK_MS (slow, hung, not loaded), that crashes, or that answers `unknown` cannot hold the window: with no case
// open it closes, else the main process asks by the system's dialog (F-1385, ./closeQuestion.ts). A page that loads
// again ends the question as a cancel, so a second close asks again.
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
/** The time for the engine's word on changes not saved, when the page does not say (F-1385). */
const CLOSE_READ_MS = 2000;
/** Requests waiting for an answer, by number: the page that was asked, and the request. */
const closeRequests = new Map<number, { contents: WebContents; request: CloseRequest }>();
/** The request in flight per window, shared by its close event and the quit. */
const closeAsks = new Map<BrowserWindow, CloseRequest>();

const systemMessageBox = dialog.showMessageBox;
/** F-1385: the question of the main process, on the window. */
async function showCloseQuestion(win: BrowserWindow, q: Question, signal: AbortSignal): Promise<Choice> {
  // test mode: no dialog of the system on the screen of the person who runs the tests, unless the test has its own
  if (HEADLESS && dialog.showMessageBox === systemMessageBox) return q.buttons.some((b) => b.choice === 'wait') ? 'wait' : 'stay';
  const escape = Math.max(0, q.buttons.findIndex((b) => b.choice === 'wait'));
  const r = await dialog.showMessageBox(win, {
    type: 'warning',
    title: 'rcfd Studio',
    message: q.message,
    detail: q.detail,
    buttons: q.buttons.map((b) => b.label),
    defaultId: 0,
    cancelId: escape,
    noLink: true,
    signal,
  });
  return q.buttons[r.response]?.choice ?? q.buttons[escape]!.choice;
}

/** Why a save of the main process did not write, in the words of the page's own question; null when it did. */
async function saveForClose(session: string): Promise<string | null> {
  const file = caseEditor.state().bindings.find((b) => b.session === session)?.path ?? session;
  const o = await caseEditor.save(session, 'opened');
  if (o.kind === 'saved' || o.kind === 'nothing') return null;
  return o.kind === 'conflict' ? `Not saved: ${file} changed outside the Studio.` : `Not saved: ${file}: ${o.message}`;
}

/** The close of a window after its question: `ok` when it may close. */
async function closeAnsweredWindow(win: BrowserWindow, ok: boolean): Promise<void> {
  if (!ok || win.isDestroyed()) return;
  // G7 as amended 2026-11-17: the last window's close ends the open project's runner as the page's answer says,
  // while the window is still there (Stop runs and close waits for the runs to end)
  if (mainWindows().length === 1) await endRunner();
  if (win.isDestroyed()) return;
  closeAllowed.add(win);
  win.close();
  destroyIfHeld([win]);
}

// ---- F-1402 (ADR 1514): a window whose page has crashed says so
/** How often Linux is asked whether a renderer is dumping core. */
const DUMP_WATCH_MS = 1000;
/** Windows whose renderer has crashed and is dumping core, with the renderer's process. */
const dumping = new Map<BrowserWindow, number>();
/** Windows whose crashed page is being loaded again: the end of its old renderer is no new crash. */
const loadingAgain = new WeakSet<BrowserWindow>();

function watchForCrash(win: BrowserWindow): void {
  const contents = win.webContents;
  contents.on('render-process-gone', (_e, details) => {
    dumping.delete(win);
    if (details.reason !== 'clean-exit') noticeCrash(win);
  });
  if (process.platform !== 'linux') return;
  const watch = setInterval(() => {
    if (contents.isDestroyed()) return clearInterval(watch);
    const pid = contents.getOSProcessId();
    if (dumping.get(win) === pid || !isDumpingCore(pid)) return;
    dumping.set(win, pid);
    noticeCrash(win);
  }, DUMP_WATCH_MS);
  contents.once('destroyed', () => {
    clearInterval(watch);
    dumping.delete(win);
  });
}

/** Asks at once, with F-1385's question for a crash. */
function noticeCrash(win: BrowserWindow): void {
  if (win.isDestroyed() || closeAllowed.has(win) || loadingAgain.has(win) || serviceStopped) return;
  const open = closeAsks.get(win);
  if (open) {
    // a question is open: it hears of the renderer's end by itself (askToClose), but not of a core dump
    if (dumping.has(win)) open.pageCrashed(true);
    return;
  }
  void askToClose(win, true).then((ok) => closeAnsweredWindow(win, ok));
}

/** Loads a crashed page again. A renderer still dumping core is ended first: the person has chosen it (ADR 1514 LC3). */
async function loadAgain(win: BrowserWindow): Promise<void> {
  const contents = win.webContents;
  loadingAgain.add(win);
  try {
    const pid = dumping.get(win);
    if (pid !== undefined) {
      const gone = new Promise<void>((done) => contents.once('render-process-gone', () => done()));
      if (endDumping(pid)) await Promise.race([gone, new Promise((late) => setTimeout(late, CLOSE_ACK_MS))]);
    }
  } finally {
    loadingAgain.delete(win);
  }
  if (!contents.isDestroyed()) contents.reload();
}

/** `notice`: not a close; the main process says that the page has crashed (F-1402). */
function askToClose(win: BrowserWindow, notice = false): Promise<boolean> {
  const open = closeAsks.get(win);
  if (open) {
    open.again();
    return open.answer;
  }
  const contents = win.webContents;
  if (win.isDestroyed() || contents.isDestroyed()) return Promise.resolve(true);
  const n = ++closeSeq;
  const request = new CloseRequest(
    {
      cases: () => caseEditor.state().bindings,
      changes: async (session) => (await caseEditor.status(session)).pending,
      save: saveForClose,
      show: (q, signal) => showCloseQuestion(win, q, signal),
      ping: () => contents.executeJavaScript('0'),
      reload: () => void loadAgain(win),
    },
    { ackMs: CLOSE_ACK_MS, readMs: CLOSE_READ_MS },
    notice,
  );
  const crashed = (): void => request.pageCrashed();
  const reloaded = (): void => request.end(false);
  const gone = (): void => request.end(true);
  contents.once('render-process-gone', crashed);
  contents.once('did-navigate', reloaded);
  contents.once('destroyed', gone);
  closeRequests.set(n, { contents, request });
  closeAsks.set(win, request);
  void request.answer.then((ok) => {
    closeRequests.delete(n);
    closeAsks.delete(win);
    if (ok) closeAgreed.add(win);
    if (contents.isDestroyed()) return;
    contents.off('render-process-gone', crashed);
    contents.off('did-navigate', reloaded);
    contents.off('destroyed', gone);
  });
  if (dumping.has(win)) request.pageCrashed(true);
  else if (notice || contents.isCrashed()) request.pageCrashed();
  else contents.send(CLOSE_REQUEST_CHANNEL, n);
  return request.answer;
}

/** Windows whose close was agreed: by the page, by the person's answer to the question above, or with no case open. */
const closeAgreed = new WeakSet<BrowserWindow>();

/**
 * F-1382 (ADR 1475): close() waits for the page once more, and a page that has stopped never answers. A window that may
 * close and is still there CLOSE_ACK_MS later is destroyed, if nothing can be lost by it: its close was agreed, or no
 * case is open in the editor, or the quit asks nobody (`unasked`).
 */
function destroyIfHeld(windows: readonly BrowserWindow[], unasked = false): void {
  setTimeout(() => {
    for (const w of windows) {
      if (w.isDestroyed()) continue;
      if (unasked || closeAgreed.has(w) || caseEditor.state().bindings.length === 0) w.destroy();
    }
  }, CLOSE_ACK_MS);
}

function closeAnswered(sender: WebContents, n: number, answer: CloseAnswer): void {
  const r = closeRequests.get(n);
  if (!r || r.contents !== sender) return;
  if (answer === 'asking') return r.request.pageAsks();
  if (answer === 'stop-runs' || answer === 'keep-runs') runnerAnswer = answer === 'stop-runs' ? 'stop' : 'keep';
  r.request.pageAnswers(answer === 'unknown' ? null : answer !== 'cancel');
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
  if (quitAsking) {
    // F-1385: a further quit while the windows are asked
    for (const request of closeAsks.values()) request.again();
    return;
  }
  quitAsking = true;
  const windows = BrowserWindow.getAllWindows().filter((w) => !w.isDestroyed());
  // F-1421: the window of a scene has nothing to save, so it is not asked
  const asks = quitWithoutAskingSet ? [] : windows.filter((w) => !closeAllowed.has(w) && !sceneNatives.has(w)).map((w) => askToClose(w));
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
      .finally(() => {
        app.quit();
        destroyIfHeld(windows, quitWithoutAskingSet);
      });
  });
});
