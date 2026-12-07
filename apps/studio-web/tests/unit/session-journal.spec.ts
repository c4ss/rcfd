// Session journals on disk: the folder the Studio starts `rcfd serve` with (`--journal-dir <state dir>/journals`), and a
// service so started keeping a session's journal file there. The Studio writes no journal file itself.
//
// The test with the real rcfd needs the binary (tests/support/rcfd.ts says where it is looked for); without it that
// test is skipped with that reason.
import { expect, test } from '@playwright/test';
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { RpcConnection } from '../../src/main/service/rpc.js';
import { journalDirFor, startService } from '../../src/main/service/spawn.js';
import { boxToml, findRcfd, NO_RCFD } from '../support/rcfd.js';

test('the journal folder: <state dir>/journals, left out when a sandbox root does not hold it', () => {
  const state = path.resolve('/studio/state');
  expect(journalDirFor(state, null)).toBe(path.join(state, 'journals'));
  expect(journalDirFor(state, path.resolve('/studio'))).toBe(path.join(state, 'journals'));
  expect(journalDirFor(state, state)).toBe(path.join(state, 'journals'));
  expect(journalDirFor(state, path.resolve('/cases'))).toBeNull();
  expect(journalDirFor(state, path.join(state, 'journals', 'deeper'))).toBeNull();
});

const rcfd = findRcfd();

test('a service the Studio starts keeps each session’s journal in <state dir>/journals', async () => {
  test.skip(rcfd === null, NO_RCFD);
  const state = mkdtempSync(path.join(os.tmpdir(), 'rcfd-adr0735-'));
  const s = await startService(rcfd!, null, state);
  try {
    const c = await RpcConnection.connectTcp(s.host, s.port);
    const info = (await c.request('service.info')) as { journal_dir?: string; methods: string[] };
    const { session } = (await c.request('session.create', { toml: boxToml([3, 3, 3]) })) as { session: string };
    await c.request('settings.set', { session, path: 'solver.max_iterations', value: 7 });
    const reply = await c.request('journal.get', { session });
    c.close();
    const dir = path.join(state, 'journals');
    expect(info.journal_dir).toBe(dir);
    expect(info.methods.at(-1)).toBe('journal.save');
    const names = readdirSync(dir);
    expect(names).toHaveLength(1);
    expect(names[0]).toMatch(new RegExp(`^${session}-\\d{8}T\\d{6}\\.journal\\.json$`));
    const file = path.join(dir, names[0]!);
    expect((reply as { file: string }).file).toBe(file);
    expect(JSON.parse(readFileSync(file, 'utf8'))).toEqual(reply);
  } finally {
    s.child.kill();
    await new Promise((r) => (s.child.exitCode !== null ? r(null) : s.child.once('exit', r)));
    if (existsSync(state)) rmSync(state, { recursive: true, force: true });
  }
});
