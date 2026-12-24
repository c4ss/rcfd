// F-1381 (ADR 1472): the keys kept until the palette takes them, and the list of the Studio's overlays.
import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { belongsToOverlay, FirstKeys, opensPalette } from '../../src/renderer/commands/firstKeys.js';
import { appRoot } from '../support/rcfd.js';

const key = (k: string, more: Partial<KeyboardEvent> & { altGraph?: boolean } = {}) =>
  ({ key: k, code: '', ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, isComposing: false, isTrusted: true, getModifierState: (m: string) => m === 'AltGraph' && more.altGraph === true, ...more }) as unknown as KeyboardEvent;

function line() {
  const given: string[] = [];
  const tasks: (() => void)[] = [];
  let cancelled = 0;
  const keys = new FirstKeys(
    () => cancelled++,
    (k) => given.push(k.key),
    (f) => tasks.push(f),
  );
  return { keys, given, tasks, runTask: () => tasks.shift()?.(), cancelled: () => cancelled };
}

test('which keys belong to an overlay', () => {
  for (const k of ['a', ' ', 'é', 'Enter', 'Tab', 'Escape', 'Backspace', 'ArrowDown', 'PageUp']) expect(belongsToOverlay(key(k)), k).toBe(true);
  expect(belongsToOverlay(key('Tab', { shiftKey: true }))).toBe(true);
  expect(belongsToOverlay(key('@', { ctrlKey: true, altKey: true, altGraph: true })), 'AltGr writes a character').toBe(true);
  for (const k of ['Control', 'Shift', 'F5', 'F11']) expect(belongsToOverlay(key(k)), k).toBe(false);
  expect(belongsToOverlay(key('r', { ctrlKey: true }))).toBe(false);
  expect(belongsToOverlay(key('F4', { altKey: true }))).toBe(false);
  expect(belongsToOverlay(key('a', { isComposing: true }))).toBe(false);
});

test('only the commands that always open the palette keep keys', () => {
  expect(['palette.open', 'help.shortcuts', 'project.run_case', 'project.stop_run'].every(opensPalette)).toBe(true);
  expect(['go.home', 'go.runs', 'project.open_folder'].some(opensPalette)).toBe(false);
});

test('keys are given in their order, one in a task, and one pressed meanwhile joins the end', () => {
  const l = line();
  expect(l.keys.take(key('x')), 'nothing asked for: the key is the page’s').toBe(false);
  l.keys.start();
  expect(['r', 'u'].map((k) => l.keys.take(key(k)))).toEqual([true, true]);
  expect(l.keys.take(key('z', { isTrusted: false })), 'a key of a script is not kept').toBe(false);
  expect(l.given).toEqual([]);
  l.keys.ready();
  expect(l.given).toEqual(['r']);
  expect(l.keys.take(key('n'))).toBe(true);
  l.runTask();
  expect(l.given).toEqual(['r', 'u']);
  l.runTask();
  expect(l.given).toEqual(['r', 'u', 'n']);
  l.runTask();
  expect(l.keys.take(key('s')), 'the line is empty: keys go their own way again').toBe(false);
  expect(l.tasks).toEqual([]);
});

test('Escape before the opening takes the request back; a palette that does not come lets the keys go', () => {
  const l = line();
  l.keys.start();
  l.keys.take(key('a'));
  expect(l.keys.take(key('Escape'))).toBe(true);
  expect(l.cancelled()).toBe(1);
  l.keys.ready();
  expect(l.given).toEqual([]);
  expect(l.keys.take(key('b'))).toBe(false);
  l.keys.start();
  l.keys.take(key('c'));
  l.keys.stop();
  expect(l.keys.take(key('d'))).toBe(false);
  expect(l.given).toEqual([]);
});

// The overlays of ADR 1472. A file added here needs its row in tests/e2e/overlay-first-key-f1381.spec.ts, or the reason
// why no key can be lost there.
const OVERLAYS: Readonly<Record<string, string>> = {
  'case/closeGuard.tsx': 'O4',
  'commands/CommandPalette.tsx': 'O2, O3',
  'history/DecisionPanel.tsx': 'O4: the panel itself',
  'history/UndoControls.tsx': 'O4',
  'project/Trash.tsx': 'O4',
  'project/claudeCode.tsx': 'O11',
  'provenance/Provenance.tsx': 'O1: ADR 1442, its own tests',
  'runs/RunControls.tsx': 'O5, O9',
  'runs/Sites.tsx': 'O4',
  'settings/Groups.tsx': 'O8',
  'settings/SettingsPage.tsx': 'O4',
  'settings/SettingsSurface.tsx': 'a list that stands in the page',
  'ui/Select.tsx': 'O6',
  'ui/overlayFocus.ts': 'the shared hook',
  'workspace/RunWorkspace.tsx': 'a list that stands in the page',
  'workspace/TimePanel.tsx': 'O7',
};

test('every file that draws an overlay is in the list of ADR 1472', () => {
  const root = path.join(appRoot, 'src', 'renderer');
  const draws = /(?<!\[)role="(dialog|alertdialog|menu|listbox)"|<(DecisionPanel|Dialog|DialogTrigger|Modal|ModalOverlay|Popover|Menu|MenuTrigger|ComboBox|ListBox)\b|\buseOverlayFocus\(|className="[\w-]*-confirm"/;
  const found = (readdirSync(root, { recursive: true }) as string[])
    .map((f) => f.replaceAll('\\', '/'))
    .filter((f) => /\.tsx?$/.test(f) && draws.test(readFileSync(path.join(root, f), 'utf8').replace(/^\s*(\/\/|\*).*$/gm, '')));
  expect(found.sort()).toEqual(Object.keys(OVERLAYS).sort());
});
