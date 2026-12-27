// ADR 1625, addendum 2, S1: which start shows the windows of a project only.
import { expect, test } from '@playwright/test';
import { projectArgument } from '../../src/main/project/argv.js';
import { showsScreens } from '../../src/main/screens.js';

test('S1: a folder shows the windows, --pages the home, and no folder the home', () => {
  for (const [args, screens] of [
    [['/p/wing'], true],
    [['--pages', '/p/wing'], false],
    [['/p/wing', '--pages'], false],
    [['--screens', '/p/wing'], true],
    [['--screens', '--pages', '/p/wing'], true],
    [['--engine-dir', '/e', '/p/wing'], true],
    // the value of a switch is no folder
    [['--engine-dir', '/e'], false],
    [['--pages'], false],
    [[], false],
    // it is told that it lacks the folder
    [['--screens'], true],
  ] as const)
    for (const [program, defaultApp] of [
      [['rcfd-studio', '--inspect=0'], false],
      [['electron', '.', '--inspect=0'], true],
    ] as const) {
      const argv = [...program, ...args];
      expect(showsScreens(argv, projectArgument(argv, defaultApp, '/')), argv.join(' ')).toBe(screens);
    }
});
