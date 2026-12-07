// The main-process end of the page's one port (src/shared/ipc.ts). A request `{ id, op: 'part.name', args }` is checked
// for its envelope here and handed to its part as `{ ...args, id, op: 'name' }` (`part.name.what` as
// `{ ...args, id, op: 'name', what }`), where the part's own check refuses anything not exactly its request. The parts
// answer with `{ type: 'reply', id, reply }`, and the service and the project push their state (and the service its
// events) the same way.
//
// No Electron import: the port is any object with postMessage and message and close callbacks (the unit tests use
// Node's MessageChannel; src/main/index.ts adapts Electron's MessagePortMain).
import type { PortMessage, Push } from '../shared/ipc.js';

export interface PortLike {
  postMessage(message: PortMessage): void;
  onMessage(listener: (data: unknown) => void): void;
  onClose(listener: () => void): void;
  close(): void;
}

/** The port as one part sees it: its own requests in, its replies and pushes out. */
export type PartPort = PortLike;

export const PARTS = ['app', 'service', 'project', 'data', 'case', 'run', 'provenance'] as const;
export type Part = (typeof PARTS)[number];

/** Makes the server of one part on its port; called once per page load. */
export type PartMaker = (port: PartPort) => { dispose(): void };

const isPlainObject = (v: unknown): v is Record<string, unknown> => {
  if (typeof v !== 'object' || v === null || Array.isArray(v)) return false;
  const proto = Object.getPrototypeOf(v);
  return proto === Object.prototype || proto === null;
};

/** The request a part checks, or why the envelope is refused (with the id when there is one). */
export function unwrap(raw: unknown): { ok: true; part: Part; request: Record<string, unknown> } | { ok: false; id: number | null; message: string } {
  if (!isPlainObject(raw)) return { ok: false, id: null, message: 'a request is a plain object' };
  const id = Number.isSafeInteger(raw['id']) && (raw['id'] as number) >= 0 ? (raw['id'] as number) : null;
  if (id === null) return { ok: false, id, message: "'id' must be a non-negative integer" };
  const keys = Object.keys(raw).sort().join(',');
  if (keys !== 'args,id,op') return { ok: false, id, message: 'a request has exactly id, op and args' };
  const op = raw['op'];
  const args = raw['args'];
  if (typeof op !== 'string') return { ok: false, id, message: "'op' must be a string" };
  const [part, name, what, ...rest] = op.split('.');
  // `what` is named once: in the op (`project.sites.open`) or among the args (`project.trash`, { what: 'run' })
  if (!isPlainObject(args) || 'id' in args || 'op' in args || (what !== undefined && 'what' in args)) return { ok: false, id, message: `${op.slice(0, 40)}: args must be a plain object without id and op (and what, when the op names it)` };
  if (!(PARTS as readonly string[]).includes(part ?? '') || !name || rest.length > 0) return { ok: false, id, message: `unknown op '${op.slice(0, 40)}'` };
  return { ok: true, part: part as Part, request: { ...args, id, op: name, ...(what === undefined ? {} : { what }) } };
}

/** Serves one page's port. Ends when the port closes. */
export class StudioPort {
  private readonly listeners = new Map<Part, (data: unknown) => void>();
  private readonly closers: (() => void)[] = [];
  private readonly parts: { dispose(): void }[] = [];
  private disposed = false;
  /** Requests whose envelope was refused (for tests and diagnostics). */
  refused = 0;

  constructor(
    private readonly port: PortLike,
    makers: Readonly<Record<Part, PartMaker>>,
  ) {
    port.onMessage((data) => this.onMessage(data));
    port.onClose(() => this.dispose());
    for (const part of PARTS) this.parts.push(makers[part](this.partPort(part)));
  }

  /** Sends a push that belongs to no part (a close request). */
  push(push: Push): void {
    this.post({ type: 'push', push });
  }

  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    for (const c of this.closers.splice(0)) c();
    for (const p of this.parts.splice(0)) p.dispose();
    try {
      this.port.close();
    } catch {
      // already closed
    }
  }

  private post(m: PortMessage): void {
    if (this.disposed) return;
    try {
      this.port.postMessage(m);
    } catch {
      this.dispose();
    }
  }

  private partPort(part: Part): PartPort {
    return {
      postMessage: (m) => this.post(m),
      onMessage: (listener) => {
        this.listeners.set(part, listener);
      },
      onClose: (listener) => {
        this.closers.push(listener);
      },
      close: () => this.dispose(),
    };
  }

  private onMessage(data: unknown): void {
    const u = unwrap(data);
    if (!u.ok) {
      this.refused++;
      if (u.id !== null) this.post({ type: 'reply', id: u.id, reply: { ok: false, error: { code: 'bad_request', message: u.message } } });
      return;
    }
    this.listeners.get(u.part)?.(u.request);
  }
}
