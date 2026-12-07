// Preload script of the Studio window: `window.studio` (src/shared/ipc.ts), the page's one way to the main process
// (docs/studio-guardrails.md G10). The main process hands this script a MessagePort on PORT_CHANNEL after each load of
// the page; the port stays here. `request` sends `{ id, op, args }` on it and resolves with the reply; the checks are the
// main process's (src/main/port.ts and each part's), so a page cannot get round them by calling differently. Pushes
// (the service's state and events, the project's state, close requests) go to the listeners of `onPush`.
//
// CommonJS (.cts, emitted as .cjs) because a sandboxed preload cannot be an ES module, and a single file because a
// sandboxed preload can only require 'electron' and a few built-ins: the shared module is imported for its types only,
// and the constant below is typed by its, so a change there fails to compile here.
import { contextBridge, ipcRenderer, type IpcRendererEvent } from 'electron';
import type { Args, Op, PORT_CHANNEL as Channel, PortMessage, Push, Reply, Request, RequestOptions, Result, StudioBridge } from '../shared/ipc.js';

const PORT_CHANNEL: typeof Channel = 'studio.port';
/** The longest a request waits for main, beyond its own `timeoutMs`; requests that wait for the user wait without one. */
const WAIT_MS = 600_000;
const USER_WAITS: ReadonlySet<string> = new Set(['project.pick', 'project.create', 'case.pickFile', 'run.savePng']);

type Port = IpcRendererEvent['ports'][number];
let port: Port | null = null;
let nextId = 1;
let nextListener = 1;
const queued: Request[] = [];
const pending = new Map<number, { resolve: (r: Reply) => void; timer: ReturnType<typeof setTimeout> | null }>();
const listeners = new Map<number, (p: Push) => void>();

const settle = (id: number, reply: Reply): void => {
  const p = pending.get(id);
  if (!p) return;
  pending.delete(id);
  if (p.timer) clearTimeout(p.timer);
  p.resolve(reply);
};

const post = (req: Request): void => {
  try {
    port?.postMessage(req);
  } catch (e) {
    // a value the structured clone refuses (a function, a DOM node): never reaches main
    settle(req.id, { ok: false, error: { code: 'bad_request', message: `the request cannot be sent: ${String(e)}` } });
  }
};

const send = (req: Request): Promise<Reply> =>
  new Promise((resolve) => {
    const own = typeof (req.args as { timeoutMs?: unknown }).timeoutMs === 'number' ? (req.args as { timeoutMs: number }).timeoutMs : 0;
    const timer = USER_WAITS.has(req.op)
      ? null
      : setTimeout(() => {
          settle(req.id, {
            ok: false,
            error: port ? { code: 'timeout', message: `no answer from the Studio's main process within ${WAIT_MS + own} ms` } : { code: 'no_port', message: 'the Studio has not connected this window' },
          });
        }, WAIT_MS + own);
    pending.set(req.id, { resolve, timer });
    if (port) post(req);
    else queued.push(req);
  });

ipcRenderer.on(PORT_CHANNEL, (event) => {
  const p = event.ports[0];
  if (!p) return;
  port?.close();
  port = p;
  p.onmessage = (e: { data: unknown }) => {
    const m = e.data as PortMessage;
    if (m.type === 'reply') return settle(m.id, m.reply);
    for (const l of listeners.values()) {
      try {
        l(m.push);
      } catch {
        // the page's listener failed; others still run
      }
    }
  };
  for (const req of queued.splice(0)) post(req);
});

const studio: StudioBridge = {
  request: <K extends Op>(op: K, args: Args<K>, options?: RequestOptions): Promise<Reply<Result<K>>> => {
    const id = nextId++;
    const hook = options?.onCancel;
    if (typeof hook === 'function') {
      // a cancel names the request it cancels (a case's save or check) or cancels what the part is doing (a project's open)
      const cancel = { id: nextId++, op: `${op.split('.')[0]}.cancel`, args: op.startsWith('case.') ? { target: id } : {} } as Request;
      try {
        hook(() => void send(cancel));
      } catch {
        // the page's hook failed; the request goes on as if it had passed none
      }
    }
    return send({ id, op, args } as Request) as Promise<Reply<Result<K>>>;
  },
  onPush: (listener) => {
    const id = nextListener++;
    if (typeof listener === 'function') listeners.set(id, listener);
    return id;
  },
  offPush: (id) => {
    listeners.delete(id);
  },
};

contextBridge.exposeInMainWorld('studio', studio);
