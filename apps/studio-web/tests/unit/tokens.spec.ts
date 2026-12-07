// The design tokens: tokens.css is exactly what tokens.ts generates.
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  cssCustomProperties,
  tokensCssText,
} from '../../src/renderer/design/tokens.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (...p: string[]): string => readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const renderer = path.join(root, 'src', 'renderer');

test.describe('tokens.css and tokens.ts', () => {
  test('tokens.css is exactly the output of tokens.ts (npm run tokens:css)', () => {
    const file = read(renderer, 'design', 'tokens.css');
    expect(file, 'tokens.css is stale: run npm run tokens:css').toBe(tokensCssText());
  });

  test('tokens.css declares each custom property once, and every one is a token of tokens.ts', () => {
    // the:root block (DESIGN.md's light theme); the theme blocks after it are tests/unit/theme.spec.ts's
    const file = read(renderer, 'design', 'tokens.css').split('\n}\n')[0]!;
    const declared = [...file.matchAll(/^\s*(--[a-z0-9-]+):\s*(.+);$/gm)].map((m) => [m[1]!, m[2]!] as const);
    expect(declared).toEqual(cssCustomProperties());
    expect(new Set(declared.map(([k]) => k)).size).toBe(declared.length);
  });

});
