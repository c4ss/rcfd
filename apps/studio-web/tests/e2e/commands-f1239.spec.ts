// F-1239 (ADR 1244): Ctrl+K pressed while the palette shows a result puts the focus on the search field in the task of
// the key itself, so a key typed straight after it is not lost. Before, the field took the focus in a later task (two
// passive effects), and `commands.spec.ts:156` typed "run.status" into nothing now and then on a loaded machine.
// The packaged Studio against the fake service (tests/support/fake-service.ts), as commands.spec.ts.
import { expect, test, type Page } from '@playwright/test';
import path from 'node:path';
import { FakeService } from '../support/fake-service.js';
import { launchStudio, untilState, type Studio } from '../support/studio.js';
import { copyExample, findMcp, NO_MCP, scratch } from '../support/project.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);

let fake: FakeService;
let studio: Studio;
let page: Page;

test.beforeAll(async () => {
  const dir = await scratch('f1239-commands');
  await copyExample('quick-start', dir);
  fake = await FakeService.start();
  studio = await launchStudio({ RCFD_STUDIO_SERVICE: `127.0.0.1:${fake.port}`, RCFD_STUDIO_MCP: mcp!, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  page = studio.page;
  await untilState(page, (s) => s.status === 'connected', 15_000, 'connected to the fake service');
});

test.afterAll(async () => {
  await studio?.app.close();
  await fake?.stop();
});

test('Ctrl+K on a result: the search field has the focus before the next key can arrive', async () => {
  const dialog = page.getByRole('dialog', { name: 'Command palette' });
  await page.getByRole('button', { name: 'Open project folder…' }).focus();
  await page.keyboard.press('Control+K');
  await expect(dialog.getByLabel('Find a command by its name or its id')).toBeFocused();
  await page.keyboard.type('session.list');
  await expect
    .poll(() => page.evaluate(() => document.getElementById(document.activeElement?.getAttribute('aria-activedescendant') ?? '')?.getAttribute('data-key') ?? null))
    .toBe('session.list');
  await page.keyboard.press('Enter');
  await expect(dialog.getByRole('heading', { name: 'List sessions: done' })).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Done' })).toBeFocused();
  // the key, then the microtasks of its task and nothing later: no timer, no frame, no other task has run
  const focused = await page.evaluate(async () => {
    document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', code: 'KeyK', ctrlKey: true, bubbles: true, cancelable: true }));
    for (let i = 0; i < 20; i++) await Promise.resolve();
    return document.activeElement?.getAttribute('aria-label') ?? document.activeElement?.tagName ?? null;
  });
  expect(focused).toBe('Find a command by its name or its id');
});
