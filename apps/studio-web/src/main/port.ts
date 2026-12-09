// The main-process end of the page's one port (src/shared/ipc.ts). A request `{ id, op: 'part.name', args }` is checked
// for its envelope here and handed to its part as `{ ...args, id, op: 'name' }` (`part.name.what` as
// `{ ...args, id, op: 'name', what }`), where the part's own check refuses anything not exactly its request. The parts
// answer with `{ type: 'reply', id, reply }`, and the service and the project push their state (and the service its
// events) the same way.
//
// No Electron import: the port is any object with postMessage and message and close callbacks (the unit tests use
// Node's MessageChannel; src/main/index.ts adapts Electron's MessagePortMain).
import type { PortMessage, Push } from '../shared/ipc.js';
import { isObj, isOneOf, type Obj } from '../shared/json.js';

export interface PortLike {
  postMessage(message: PortMessage): void;
  onMessage(listener: (data: unknown) => void): void;
  onClose(listener: () => void): void;
  close(): void;
}

/** The port as one part sees it: its own requests in, its replies and pushes out. */
export type PartPort = PortLike;

const PARTS = ['app', 'service', 'project', 'data', 'case', 'run', 'provenance'] as const;
export type Part = (typeof PARTS)[number];

/** Makes the server of one part on its port; called once per page load. */
export type PartMaker = (port: PartPort) => { dispose(): void };

/** A JSON-like object straight from a message: an object whose prototype is Object's or none. */
export const isPlainObject = (v: unknown): v is Obj => {
  if (!isObj(v)) return false;
  const proto: unknown = Object.getPrototypeOf(v);
  return proto === Object.prototype || proto === null;
};

/** A request id: a non-negative safe integer. */
export const isId = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;

/** Why `o` does not have exactly the `required` keys and some of the `optional` ones, or null. */
export const exactKeys = (o: Obj, required: readonly string[], optional: readonly string[]): string | null => {
  for (const k of required) if (!Object.hasOwn(o, k)) return `missing '${k}'`;
  for (const k of Object.keys(o)) if (!required.includes(k) && !optional.includes(k)) return `unexpected '${k}'`;
  return null;
};

/** Why a request is refused: thrown by `need` while a part reads a request, caught by `readRequest`. */
class Refused extends Error {}

/** Refuses the request being read with `message` unless `ok`. */
export function need(ok: boolean, message: string): asserts ok {
  if (!ok) throw new Refused(message);
}

/** What `read` makes of a request, or the message of the refusal (`need`) it ran into. */
export function readRequest<T>(read: () => T): { readonly ok: true; readonly value: T } | { readonly ok: false; readonly message: string } {
  try {
    return { ok: true, value: read() };
  } catch (e) {
    if (e instanceof Refused) return { ok: false, message: e.message };
    throw e;
  }
}

type Unwrapped = { ok: true; part: Part; request: Obj } | { ok: false; id: number | null; message: string };

/** `what` is named once: in the op (`project.sites.open`) or among the args (`project.trash`, { what: 'run' }). */
const argsOk = (args: unknown, what: string | undefined): args is Obj =>
  isPlainObject(args) && !('id' in args) && !('op' in args) && (what === undefined || !('what' in args));

/** The request a part checks, or why the envelope is refused (with the id when there is one). */
export function unwrap(raw: unknown): Unwrapped {
  if (!isPlainObject(raw)) return { ok: false, id: null, message: 'a request is a plain object' };
  const id = isId(raw['id']) ? raw['id'] : null;
  const fail = (message: string): Unwrapped => ({ ok: false, id, message });
  if (id === null) return fail("'id' must be a non-negative integer");
  if (Object.keys(raw).sort().join(',') !== 'args,id,op') return fail('a request has exactly id, op and args');
  const { op, args } = raw;
  if (typeof op !== 'string') return fail("'op' must be a string");
  const [part, name, what, ...rest] = op.split('.');
  if (!argsOk(args, what)) return fail(`${op.slice(0, 40)}: args must be a plain object without id and op (and what, when the op names it)`);
  if (!isOneOf(PARTS, part) || !name || rest.length > 0) return fail(`unknown op '${op.slice(0, 40)}'`);
  return { ok: true, part, request: { ...args, id, op: name, ...(what === undefined ? {} : { what }) } };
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
