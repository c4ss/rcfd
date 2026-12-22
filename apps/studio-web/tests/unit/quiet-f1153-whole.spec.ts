// F-1153 (ADR 1058 addendum 3, U7): RunId (src/renderer/ui/RunId.tsx) outside and inside a Canvas: the element's text is the
// exact id in every case, and only inside a Canvas, and only for an id of the runner's form, is its date part out of sight.
import { expect, test } from '@playwright/test';
import { createElement, type ComponentType, type Provider } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';

// by a computed name: the tests' tsconfig compiles no JSX, Playwright does
const MODULE: string = '../../src/renderer/ui/RunId.js';
const { OnCanvas, RunId } = (await import(MODULE)) as { OnCanvas: { Provider: Provider<boolean> }; RunId: ComponentType<{ id: string }> };

const RUNNER = 'r-20261028T152641-3900';
const OTHER = 'my-run-20261028';
const markup = (id: string, onCanvas: boolean): string => renderToStaticMarkup(createElement(OnCanvas.Provider, { value: onCanvas }, createElement(RunId, { id })));
const text = (html: string): string => html.replace(/<[^>]*>/g, '');
const visible = (html: string): string => text(html.replace(/<span class="sr-only">[^<]*<\/span>/g, ''));

test('U7: the exact id is the text everywhere; on a Canvas the date part of a runner id is for readers only', () => {
  for (const id of [RUNNER, OTHER]) for (const on of [false, true]) expect(text(markup(id, on)), `${id} ${on}`).toBe(id);
  expect(visible(markup(RUNNER, true))).toBe('3900');
  expect(markup(RUNNER, true)).toContain(`title="${RUNNER}"`);
  expect(markup(RUNNER, false)).toBe(RUNNER);
  expect(markup(OTHER, true)).toBe(OTHER);
});
