// Unit tests of the action dispatcher (F-827, src/shared/actions/dispatcher.ts) against the fake service, through the
// same path the renderer's calls take (the main process's client, the port bridge and its allow-list checks): dispatch,
// the entries the undo history records, and refused actions never reaching the service.
import { expect, test } from '@playwright/test';
import { Dispatcher } from '../../src/shared/actions/index.js';
import { portTransport } from '../support/action-transport.js';
import { FakeService } from '../support/fake-service.js';

const fixedClock = () => new Date('2026-11-16T12:00:00.000Z');

/** The requests the fake received from the dispatcher (not the client's own service.info and long polls). */
const sent = (fake: FakeService, from: number) =>
  fake.received
    .slice(from)
    .filter((r) => r.method !== 'events.poll')
    .map((r) => ({ method: r.method, params: r.params }));

async function rig() {
  const fake = await FakeService.start();
  const t = await portTransport(fake.port);
  const from = fake.received.length;
  return { fake, t, from, close: async () => (await t.close(), await fake.stop()) };
}

test.describe('dispatch', () => {
  test('makes the engine call, returns its reply as a value with its entry', async () => {
    const { fake, t, from, close } = await rig();
    try {
      const d = new Dispatcher(t.transport, { now: fixedClock });
      const created = await d.dispatch('session.create', { toml: 'title = "x"' });
      expect(created).toMatchObject({ ok: true, result: { session: 's1' } });
      const got = await d.dispatch('settings.get', { session: 's1', path: 'physics.nu' });
      expect(got).toMatchObject({ ok: true, result: { echo: { session: 's1', path: 'physics.nu' } } });
      const invalid = await d.dispatch('settings.validate', { session: 's1' });
      expect(invalid).toMatchObject({ ok: false, error: { code: 1003, message: 'settings failed validation' } });
      const unknown = await d.dispatch('run.pause', { session: 's1' });
      expect(unknown).toMatchObject({ ok: false, error: { code: -32601 } });
      expect(sent(fake, from)).toEqual([
        { method: 'session.create', params: { toml: 'title = "x"' } },
        { method: 'settings.get', params: { session: 's1', path: 'physics.nu' } },
        { method: 'settings.validate', params: { session: 's1' } },
        { method: 'run.pause', params: { session: 's1' } },
      ]);
      const log = [created, got, invalid, unknown].map(({ entry: { ms, ...e } }) => (expect(ms).toBeGreaterThanOrEqual(0), e));
      const at = '2026-11-16T12:00:00.000Z';
      expect(log).toEqual([
        { seq: 1, action: 'session.create', params: { toml: 'title = "x"' }, effect: 'change', origin: 'ui', at, sent: true, ok: true, session: 's1', inverse: [{ action: 'session.close', params: { session: 's1' } }] },
        { seq: 2, action: 'settings.get', params: { session: 's1', path: 'physics.nu' }, effect: 'read', origin: 'ui', at, sent: true, ok: true },
        { seq: 3, action: 'settings.validate', params: { session: 's1' }, effect: 'read', origin: 'ui', at, sent: true, ok: false, error: invalid.ok ? null : invalid.error },
        { seq: 4, action: 'run.pause', params: { session: 's1' }, effect: 'change', origin: 'ui', at, sent: true, ok: false, error: { code: -32601, message: "unknown method 'run.pause'" } },
      ]);
    } finally {
      await close();
    }
  });

  test('an unknown action, bad parameters or an unavailable action never reach the service, and their entries say refused', async () => {
    const { fake, t, from, close } = await rig();
    try {
      let status = 'connected';
      const d = new Dispatcher(t.transport, { context: () => ({ service: { status: status as 'connected', lastError: null } }) });
      const r1 = await d.dispatchCall({ action: 'run.wait', params: { session: 's1' } });
      // @ts-expect-error count is a number
      const r2 = await d.dispatch('run.step', { session: 's1', count: 'two' });
      const r3 = await d.dispatch('run.start', { session: 's1' }, { context: { session: { id: 's1', state: 'running' } } });
      status = 'disconnected';
      const r4 = await d.dispatch('service.info', {});
      const r5 = await d.dispatchCall({ action: 'session.create', params: { toml: 'a', path: 'b' } });
      expect([r1, r2, r3, r4, r5].map((r) => (r.ok ? null : r.error))).toEqual([
        { code: 'unknown_action', message: "'run.wait' is not a registered action" },
        { code: 'bad_request', message: 'run.step: count must be a number' },
        { code: 'unavailable', message: 'A run is in progress in this session; stop it first.' },
        { code: 'unavailable', message: 'The rcfd service is not connected (disconnected).' },
        // the parameters are checked first
        { code: 'bad_request', message: 'session.create: give at most one of toml, settings and path (got toml, path)' },
      ]);
      status = 'connected';
      const r6 = await d.dispatchCall({ action: 'settings.get', params: { session: 's1', path: 7 } });
      expect(r6.ok ? null : r6.error).toEqual({ code: 'bad_request', message: 'settings.get: path must be a string' });
      expect([r1, r2, r3, r4, r5, r6].every((r) => !r.entry.sent && !r.entry.ok)).toBe(true);
      // a moment for anything that might still be on its way
      await new Promise((r) => setTimeout(r, 100));
      expect(sent(fake, from)).toEqual([]);
    } finally {
      await close();
    }
  });

  test('an action with a before-read (settings.set) reads first', async () => {
    const { fake, t, from, close } = await rig();
    try {
      const d = new Dispatcher(t.transport);
      await d.dispatch('session.create', {});
      // the fake answers settings.set with "unknown method": the read still went first
      const r = await d.dispatch('settings.set', { session: 's1', path: 'physics.nu', value: 0.02 });
      expect(r.ok).toBe(false);
      expect(sent(fake, from).map((x) => x.method)).toEqual(['session.create', 'settings.get', 'settings.set']);
      expect(r.entry.action).toBe('settings.set');
    } finally {
      await close();
    }
  });

});
