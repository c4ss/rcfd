// The envelope check of the page's one port (src/main/port.ts): a request is `{ id, op: 'part.name[.what]', args }` and
// reaches its part as the part's own flat request; anything else is answered bad_request (with its id) or dropped.
import { expect, test } from '@playwright/test';
import { MessageChannel, type MessagePort } from 'node:worker_threads';
import { StudioPort, unwrap, type Part, type PartMaker, type PortLike } from '../../src/main/port.js';
import type { PortMessage } from '../../src/shared/ipc.js';
import { until } from '../support/fake-service.js';

test('unwrap: the part and its flat request, or why not', () => {
  expect(unwrap({ id: 3, op: 'data.field', args: { snapshot: 1 } })).toEqual({ ok: true, part: 'data', request: { snapshot: 1, id: 3, op: 'field' } });
  expect(unwrap({ id: 4, op: 'project.sites.check', args: { name: 'a' } })).toEqual({ ok: true, part: 'project', request: { name: 'a', id: 4, op: 'sites', what: 'check' } });
  const refused = (raw: unknown) => {
    const u = unwrap(raw);
    return u.ok ? 'ok' : u.id;
  };
  expect(refused([1])).toBeNull();
  expect(refused({ id: -1, op: 'app.info', args: {} })).toBeNull();
  expect(refused({ id: 1.5, op: 'app.info', args: {} })).toBeNull();
  expect(refused({ id: 5, op: 'app.info' })).toBe(5);
  expect(refused({ id: 5, op: 'app.info', args: {}, extra: 1 })).toBe(5);
  expect(refused({ id: 5, op: 7, args: {} })).toBe(5);
  expect(refused({ id: 5, op: 'shell.open', args: {} })).toBe(5);
  expect(refused({ id: 5, op: 'app', args: {} })).toBe(5);
  expect(refused({ id: 5, op: 'project.sites.check.x', args: {} })).toBe(5);
  expect(refused({ id: 5, op: 'app.info', args: [] })).toBe(5);
  expect(refused({ id: 5, op: 'data.field', args: { id: 9 } })).toBe(5);
  expect(refused({ id: 5, op: 'data.field', args: { op: 'open' } })).toBe(5);
  expect(refused({ id: 5, op: 'project.sites.open', args: { what: 'open' } })).toBe(5);
  expect(refused({ id: 5, op: 'project.trash', args: { what: 'run', params: {} } })).toBe('ok');
  expect(refused({ id: 5, op: '__proto__.x', args: {} })).toBe(5);
});

test('StudioPort routes each request to its part, answers a bad envelope, and disposes every part when the port closes', async () => {
  const { port1, port2 } = new MessageChannel();
  const wrap = (p: MessagePort): PortLike => ({
    postMessage: (m) => p.postMessage(m),
    onMessage: (l) => p.on('message', l),
    onClose: (l) => p.on('close', l),
    close: () => p.close(),
  });
  const seen: [Part, unknown][] = [];
  const disposed: Part[] = [];
  const maker =
    (part: Part): PartMaker =>
    (port) => {
      port.onMessage((m) => {
        seen.push([part, m]);
        port.postMessage({ type: 'reply', id: (m as { id: number }).id, reply: { ok: true, result: part } });
      });
      return { dispose: () => disposed.push(part) };
    };
  const parts = ['app', 'service', 'project', 'data', 'case', 'run', 'provenance'] as const;
  const studio = new StudioPort(wrap(port1), Object.fromEntries(parts.map((p) => [p, maker(p)])) as Record<Part, PartMaker>);
  const got: PortMessage[] = [];
  port2.on('message', (m: PortMessage) => got.push(m));
  port2.postMessage({ id: 1, op: 'run.at', args: { run: 'r', step: 2 } });
  port2.postMessage({ id: 2, op: 'nope.x', args: {} });
  port2.postMessage('junk');
  studio.push({ kind: 'close', request: 7 });
  await until(() => (got.length >= 3 ? true : null), 5_000, 'two replies and a push');
  expect(seen).toEqual([['run', { run: 'r', step: 2, id: 1, op: 'at' }]]);
  expect(got).toHaveLength(3);
  expect(got).toEqual(
    expect.arrayContaining([
      { type: 'reply', id: 1, reply: { ok: true, result: 'run' } },
      { type: 'reply', id: 2, reply: { ok: false, error: { code: 'bad_request', message: "unknown op 'nope.x'" } } },
      { type: 'push', push: { kind: 'close', request: 7 } },
    ]),
  );
  expect(studio.refused).toBe(2);
  studio.dispose();
  expect(disposed.sort()).toEqual([...parts].sort());
  port2.close();
});
