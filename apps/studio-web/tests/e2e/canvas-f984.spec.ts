// Derived pictures and a mesh picture as panels of Claude's canvas, driven from the rcfd-mcp binary.
// The packaged Studio has a copy of the axial-fan example open, with meshes/hex.msh (a Gmsh hex mesh of rcfd-io's tests)
// added; the test is the MCP client Claude Code would be: it spawns `rcfd-mcp --project <folder>` and shows the picture
// view P: an iso-surface, a slice, a cut with arrows and streamlines of the run's pressure, and the picture of the mesh.
//
// - E1: within 1.6 s of show_view's result the canvas has P's id and 5 panels: 4 field views and the mesh preview.
// - E2: each picture drawn, waiting at most 120 s: the iso-surface's and the slice's triangles, the cut and its arrows
//   equal to what derive_picture gives the client for the same arguments; streamlines from the 10 seeds; the mesh drawn
//   with its 64 cells (amendment 1).
// - E3: the theme: the field view's and the mesh preview's font and ink are the canvas's; Canvas.tsx names no colour.
// - E4: a view with an iso level outside the field's range is refused at panels[0].level; 1.6 s later the canvas still
//   shows E1's view.
//
// Needs rcfd-mcp, with rcfd beside it (tests/support/project.ts); without rcfd-mcp the tests are skipped.
import { expect, test, type Page } from '@playwright/test';
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { type Studio } from '../support/studio.js';
import { copyExample, findMcp, NO_MCP, repoRoot, scratch } from '../support/project.js';
import { FEED_POLL_MS } from '../../src/shared/project.js';
import { closeWithClient, McpClient, openWithClient } from '../support/mcp-client.js';

const mcp = findMcp();
test.skip(!mcp, NO_MCP);
test.describe.configure({ mode: 'serial' });

/** 4 periods of the Studio's feed poll. */
const LIMIT_MS = 4 * FEED_POLL_MS;
/** The bound of the wait for the pictures (not a limit of the acceptance). */
const DRAWN_MS = 120_000;
const FAN = 'r-20261030T223519-0489';
const VIEW = {
  version: 1,
  layout: { columns: 2 },
  panels: [
    { kind: 'picture', run: FAN, field: 'p', picture: 'iso', level: 0 },
    { kind: 'picture', run: FAN, field: 'p', picture: 'slice', axis: 'z', at: 0.2 },
    { kind: 'picture', run: FAN, field: 'p', picture: 'cut_surface', axis: 'z', at: 0.2, keep: 'below', vectors: true },
    { kind: 'picture', run: FAN, field: 'p', picture: 'streamlines', seeds: 10 },
    { kind: 'mesh_picture', mesh: 'meshes/hex.msh' },
  ],
};

let dir = '';
let fan = '';
let studio: Studio;
let page: Page;
let client: McpClient | null = null;
let shownId = '';


const panel = (i: number) => `[data-canvas-panel="${i}"]`;

test.beforeAll(async () => {
  dir = await scratch('canvas-f984');
  fan = await copyExample('axial-fan', dir);
  copyFileSync(path.join(repoRoot, 'crates', 'rcfd-io', 'tests', 'data', 'hex_v2.2_ascii.msh'), path.join(fan, 'meshes', 'hex.msh'));
  writeFileSync(path.join(fan, 'meshes', 'box.msh'), '$MeshFormat\n2.2 0 8\n$EndMeshFormat\n');
  ({ studio, page, client } = await openWithClient(mcp!, dir, fan, /Axial fan/));
});

test.afterAll(async () => {
  await closeWithClient(client, studio, fan, dir);
});

test('E1: the picture view is shown with its five existing views within 1.6 s', async () => {
  const r = await client!.ok('show_view', { view: VIEW, reason: 'F-984 e2e' });
  const t0 = Date.now();
  expect(r['studios']).toBe(1);
  shownId = String(r['id']);
  await page.waitForFunction(
    (id) => {
      const root = document.querySelector(`[data-canvas-view="${id}"]`);
      if (!root || root.getAttribute('data-panels') !== '5') return false;
      const fv = [0, 1, 2, 3].every((i) => !!document.querySelector(`[data-canvas-panel="${i}"][data-canvas-kind="picture"] .fv`));
      return fv && !!document.querySelector('[data-canvas-panel="4"][data-canvas-kind="mesh_picture"] .cv-mesh');
    },
    shownId,
    { polling: 10, timeout: 30_000 },
  );
  const ms = Date.now() - t0;
  console.log(`E1: view ${shownId} shown with its 5 views ${ms} ms after the tool's result (limit ${LIMIT_MS} ms)`);
  expect(ms).toBeLessThanOrEqual(LIMIT_MS);
});

test('E2: each picture is drawn as the engine gives it', async () => {
  test.setTimeout(DRAWN_MS + 120_000);
  const at = Math.fround(0.2);
  const iso = await client!.ok('derive_picture', { run: FAN, kind: 'iso', field: 'p', level: 0 });
  const slice = await client!.ok('derive_picture', { run: FAN, kind: 'slice', field: 'p', axis: 'z', at: 0.2 });
  const cut = await client!.ok('derive_picture', { run: FAN, kind: 'cut_surface', axis: 'z', at, keep: 'below', vectors: true });
  const arrows = (cut['stats'] as { vectors: { arrows: number } }).vectors.arrows;
  const frame = (i: number) => page.locator(`${panel(i)} .fv-frame`);
  const t0 = Date.now();
  const drawn = async (what: string, cond: () => Promise<void>) => {
    await cond();
    console.log(`E2: ${what} drawn ${Date.now() - t0} ms after the derive_picture calls (recorded)`);
  };
  await drawn('the iso-surface', () => expect(frame(0)).toHaveAttribute('data-iso', String(iso['triangles']), { timeout: DRAWN_MS }));
  await drawn('the slice', () => expect(frame(1)).toHaveAttribute('data-slice', String(slice['triangles']), { timeout: DRAWN_MS }));
  await drawn('the cut', () => expect(frame(2)).toHaveAttribute('data-cut', `2 ${at} below`, { timeout: DRAWN_MS }));
  await expect(frame(2)).toHaveAttribute('data-arrows', String(arrows), { timeout: DRAWN_MS });
  await drawn('the streamlines', () => expect(frame(3)).toHaveAttribute('data-streamlines', /^\d+$/, { timeout: DRAWN_MS }));
  const lines = Number(await frame(3).getAttribute('data-streamlines'));
  console.log(`E2: iso ${String(iso['triangles'])} triangles, slice ${String(slice['triangles'])}, arrows ${arrows}, streamlines ${lines}`);
  expect(lines).toBeGreaterThanOrEqual(1);
  expect(lines).toBeLessThanOrEqual(20);
  await drawn('the mesh', () => expect(page.locator(`${panel(4)} .mp`)).toHaveAttribute('data-drawn', 'true', { timeout: DRAWN_MS }));
  const facts = (await page.locator(`${panel(4)} .mp-facts`).textContent()) ?? '';
  console.log(`E2: the mesh: ${facts}`);
  expect(facts.startsWith('64 cells')).toBe(true);
});

test('E3: the new panels are drawn in the Studio theme', async () => {
  const style = (sel: string) =>
    page.evaluate((s) => {
      const el = document.querySelector(s);
      if (!el) return null;
      const c = getComputedStyle(el);
      return { font: c.fontFamily, color: c.color };
    }, sel);
  const root = await style('.cv');
  const fv = await style(`${panel(0)} .fv`);
  const mp = await style(`${panel(4)} .mp`);
  console.log(`E3: canvas ${JSON.stringify(root)}, field view ${JSON.stringify(fv)}, mesh preview ${JSON.stringify(mp)}`);
  expect(root).not.toBeNull();
  expect(fv).toEqual(root);
  expect(mp).toEqual(root);
  const src = readFileSync(path.join(repoRoot, 'apps', 'studio-web', 'src', 'renderer', 'canvas', 'Canvas.tsx'), 'utf8');
  expect(src.match(/#[0-9a-fA-F]{3,8}\b|rgba?\(|hsla?\(/g)).toBeNull();
});

test('E4: an invalid picture view is refused at its key and the shown view stays', async () => {
  const bad = structuredClone(VIEW);
  (bad.panels[0] as { level: number }).level = 500;
  const r = await client!.call('show_view', { view: bad });
  const e = r.content['error'] as { code: number; data: { errors: { key: string; reason: string }[] } };
  console.log(`E4: ${JSON.stringify(e).slice(0, 300)}`);
  expect(r.isError).toBe(true);
  expect(e.code).toBe(1003);
  expect(e.data.errors[0]!.key).toBe('panels[0].level');
  await page.waitForTimeout(LIMIT_MS);
  await expect(page.locator(`[data-canvas-view="${shownId}"]`)).toHaveAttribute('data-panels', '5');
});
