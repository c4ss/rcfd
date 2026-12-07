// The action layer against the real `rcfd serve` (F-827; G16, G17, G18): every action's method is one the service
// offers; the undo hooks of settings.set and settings.remove restore what was there. No Electron: the requests cross the main
// process's client and port bridge as in the Studio (tests/support/action-transport.ts).
//
// Needs the rcfd binary (tests/support/rcfd.ts); without it the tests are skipped and say why.
import { expect, test } from '@playwright/test';
import { ACTIONS } from '../../src/shared/actions/index.js';
import { RpcConnection } from '../../src/main/service/rpc.js';
import { portTransport, RecordingDispatcher } from '../support/action-transport.js';
import { boxToml, findRcfd, killIfRcfd, NO_RCFD, startRcfd, type RunningRcfd } from '../support/rcfd.js';

const rcfd = findRcfd();
test.skip(rcfd === null, NO_RCFD);

const leftovers = new Set<number>();
test.afterAll(() => {
  for (const pid of leftovers) killIfRcfd(pid);
});

async function serve(): Promise<RunningRcfd> {
  const s = await startRcfd(rcfd!);
  leftovers.add(s.pid);
  return s;
}

test.describe('actions on the real service', () => {
  test('every action calls a method the service offers (data.info only with data.* on)', async () => {
    // restated 2026-11-17 (ADR 0732): the service as the Studio starts it, with --ui, whose methods (help.* of ADR 0730,
    // mesh.preview of ADR 0732) have actions; without it this list also held the --ui methods
    const s = await startRcfd(rcfd!, 0, ['--ui']);
    leftovers.add(s.pid);
    const c = await RpcConnection.connectTcp('127.0.0.1', s.port);
    const info = (await c.request('service.info')) as { methods: string[] };
    c.close();
    await s.stop();
    expect(ACTIONS.map((a) => a.engine.service).filter((m) => !info.methods.includes(m))).toEqual(['data.info']);
  });

  test('undo hooks: the inverse of settings.set and settings.remove restores the old value; of session.create closes it (G18)', async () => {
    const s = await serve();
    const t = await portTransport(s.port);
    try {
      const d = new RecordingDispatcher(t.transport);
      const created = await d.dispatch('session.create', { toml: boxToml([3, 3, 3]) });
      const session = created.ok ? (created.result as { session: string }).session : '';
      const get = async (p: string) => {
        const r = await d.dispatch('settings.get', { session, path: p });
        return r.ok ? (r.result as { value: unknown }).value : r.error;
      };
      /** Dispatches the inverse of an entry in order (what F-829's undo will do): whether each step succeeded. */
      const undo = async (steps: readonly { action: string; params: object }[] | null | undefined) => {
        const out: boolean[] = [];
        for (const c of steps ?? []) {
          const r = await d.dispatchCall(c, { origin: 'undo' });
          out.push(r.ok);
          if (!r.ok) console.log(JSON.stringify(r.error));
        }
        return out;
      };
      const nu = await get('physics.nu');
      const lid = await get('boundaries.ymax');
      expect(nu).toBe(0.01);
      expect(lid).toMatchObject({ velocity: 'fixed', velocity_value: [1, 0, 0] });

      const set = await d.dispatch('settings.set', { session, path: 'physics.nu', value: 0.05 });
      expect(set.entry.inverse).toEqual([{ action: 'settings.set', params: { session, path: 'physics.nu', value: 0.01 } }]);
      expect(await get('physics.nu')).toBe(0.05);
      expect(await undo(set.entry.inverse)).toEqual([true]);
      expect(await get('physics.nu')).toBe(0.01);

      const removed = await d.dispatch('settings.remove', { session, path: 'boundaries.ymax' });
      expect(removed.ok).toBe(true);
      expect(removed.entry.inverse).toEqual(
        Object.entries(lid as object).map(([k, value]) => ({ action: 'settings.set', params: { session, path: `boundaries.ymax.${k}`, value } })),
      );
      expect(await get('boundaries.ymax')).toMatchObject({ code: -32602 });
      expect(await undo(removed.entry.inverse)).toEqual(Object.keys(lid as object).map(() => true));
      expect(await get('boundaries.ymax')).toEqual(lid);
      const v = await d.dispatch('settings.validate', { session });
      expect(v).toMatchObject({ ok: true, result: { ok: true } });

      expect(await undo(created.entry.inverse)).toEqual([true]);
      expect(d.entries.at(-1)).toMatchObject({ action: 'session.close', params: { session }, origin: 'undo', ok: true });
      expect(d.entries.filter((e) => e.origin === 'undo').map((e) => e.action)).toEqual([
        'settings.set',
        ...Object.keys(lid as object).map(() => 'settings.set'),
        'session.close',
      ]);
    } finally {
      await t.close();
      await s.stop();
    }
  });
});
