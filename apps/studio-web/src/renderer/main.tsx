// Renderer entry. Browser code only: no Node, no direct file or network access (G10).
//
// Routes (the location hash; navigation stays on app://studio/index.html):
//   (none)             the project home (F-805): no project open, or the open project folder
//   #/dev/primitives   the primitives gallery (F-802), for development and the maintainer's view-and-report
//                      (npm run gallery); loaded on demand, so it costs the project home nothing
//   #/settings[/<id>]  the case settings of a service session (F-825), loaded on demand
//   #/dev/plots        the residual and monitor plots of a service session (F-811), loaded on demand
//   #/dev/field?...    the field viewport on a store (F-808, dev/FieldDev.tsx; npm run field), loaded on demand
//   #/window/<name>    the window of a scene (F-1421, ADR 1533), opened by the main process; loaded on demand
//   #/small[/<name>]   the small window where there is nothing to show (F-1546, ADR 1625 addendum 3), opened by the main
//                      process; <name>: the open project's
//   #/case[/...]       the case editor (F-812): open, edit, check and save a case file of the project; loaded on demand
import { lazy, StrictMode, Suspense, useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import '@fontsource/archivo/400.css';
import '@fontsource/archivo/500.css';
import '@fontsource/archivo/700.css';
import './design/tokens.css';
import './base.css';
import './ui/primitives.css';
import { ProjectHome } from './project/ProjectHome';
// F-831: the command palette and the global shortcuts, beside every route (the palette loads on first use)
import { PaletteHost } from './commands/PaletteHost';
// F-837: save or discard before a close that would lose case changes (the window's close request included)
import { CloseGuardHost } from './case/closeGuard';
import { READING_HASH, SMALL_HASH, WINDOW_HASH } from '../shared/windows';
// F-818: the theme setting, drawn as soon as the main process answers (tokens.css follows the system until then)
import { initTheme } from './theme/theme';
// F-890 (G21): the GPU context of 2D canvases, created when the page is first idle and not when the legend first draws
import { createCanvasContextWhenIdle } from './ui/canvasContext';

initTheme();

const GALLERY_HASH = '#/dev/primitives';

const PrimitivesGallery = lazy(() => import('./dev/PrimitivesGallery'));
const PLOTS_HASH = '#/dev/plots';
const PlotsDev = lazy(() => import('./dev/PlotsDev'));

const SETTINGS_HASH = '#/settings';
const SettingsPage = lazy(() => import('./settings/SettingsPage'));

const FIELD_HASH = '#/dev/field';
const FieldDev = lazy(() => import('./dev/FieldDev'));
const CASE_HASH = '#/case';
// F-818: the Studio's settings (the theme), loaded on demand
const STUDIO_SETTINGS_HASH = '#/studio-settings';
const StudioSettingsPage = lazy(() => import('./studio-settings/StudioSettingsPage'));
const ScenePage = lazy(() => import('./scene/ScenePage'));
const SmallPage = lazy(() => import('./small/SmallPage'));
const CaseEditorPage = lazy(() => import('./case/CaseEditorPage'));

// React Aria's usePress adds a one-rule <style> element unless an element with this id exists; the Content Security
// Policy refuses inline style elements, so the rule is in base.css and this marker stands in for the element.
const PRESSABLE_STYLE_ID = 'react-aria-pressable-style';
if (!document.getElementById(PRESSABLE_STYLE_ID)) {
  const marker = document.createElement('meta');
  marker.id = PRESSABLE_STYLE_ID;
  marker.name = 'react-aria-pressable-style';
  marker.content = 'in base.css';
  document.head.append(marker);
}

function Root() {
  const [hash, setHash] = useState(() => location.hash);
  useEffect(() => {
    const onHash = () => setHash(location.hash);
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);
  if (hash === GALLERY_HASH) {
    return (
      <Suspense fallback={null}>
        <PrimitivesGallery />
      </Suspense>
    );
  }
  if (hash === PLOTS_HASH || hash.startsWith(`${PLOTS_HASH}?`)) {
    return (
      <Suspense fallback={null}>
        <PlotsDev />
      </Suspense>
    );
  }
  if (hash === SETTINGS_HASH || hash.startsWith(`${SETTINGS_HASH}/`)) {
    return (
      <Suspense fallback={null}>
        <SettingsPage />
      </Suspense>
    );
  }
  if (hash === FIELD_HASH || hash.startsWith(`${FIELD_HASH}?`)) {
    return (
      <Suspense fallback={null}>
        <FieldDev hash={hash} />
      </Suspense>
    );
  }
  if (hash === STUDIO_SETTINGS_HASH) {
    return (
      <Suspense fallback={null}>
        <StudioSettingsPage />
      </Suspense>
    );
  }
  if (hash === CASE_HASH || hash.startsWith(`${CASE_HASH}/`)) {
    return (
      <Suspense fallback={null}>
        <CaseEditorPage />
      </Suspense>
    );
  }
  return <ProjectHome />;
}

// F-1421: the window of a scene is that scene alone: no palette, no plots, and nothing to save before a close
const scene = location.hash.startsWith(WINDOW_HASH) ? location.hash.slice(WINDOW_HASH.length) : null;
// F-1546: so is the small window
const small = location.hash === SMALL_HASH || location.hash.startsWith(`${SMALL_HASH}/`) ? decodeURIComponent(location.hash.slice(SMALL_HASH.length + 1)) : null;
// F-1689: and the one that stands while the engine reads the project
const reading = location.hash.startsWith(`${READING_HASH}/`) ? decodeURIComponent(location.hash.slice(READING_HASH.length + 1)) : null;
const alone = scene !== null || small !== null || reading !== null;

// F-1364 (G21): the shaders of the plots' lines, made while the page is idle and not when the workspace opens. Asked for
// in a task of its own, so that it comes after the canvas context below, which must find the graphics process idle.
if (!alone) setTimeout(() => requestIdleCallback(() => void import('./plots/ahead').then((m) => m.makePlotShadersAhead()), { timeout: 2000 }));

const root = document.getElementById('root');
if (!root) throw new Error('index.html has no #root element');

createRoot(root).render(
  <StrictMode>
    {!alone && <Root />}
    {scene !== null && (
      <Suspense fallback={null}>
        <ScenePage name={scene} />
      </Suspense>
    )}
    {(small !== null || reading !== null) && (
      <Suspense fallback={null}>
        <SmallPage project={reading ?? small ?? ''} reading={reading !== null} />
      </Suspense>
    )}
    {!alone && <PaletteHost />}
    {!alone && <CloseGuardHost />}
  </StrictMode>,
);

createCanvasContextWhenIdle();
