// F-995 (ADR 1056, G22 Layer 2): the one universal quiet invariant, the same for every rendered view (a Studio view, a
// Canvas layout, an exported page). No surface is registered: the whole page (or the root it is given) is read, and what
// is exempt is decided by kind of element alone, never by data-words="data":
//
//   exempt   <details> (the audit layer, open or not), an exception (role="alert", data-words="exception", .exception,
//            .xv-exception), a disclaimer (data-words="disclaimer", .disclaimer, .xv-disclaimer), user-authored text
//            (pre, textarea, input, select, contenteditable), a provenance dialog (role="dialog" whose aria-label starts
//            with "Provenance", G17's one click away), and script, style, template and title.
//
// collectQuiet runs in the page (page.evaluate), so it is self-contained; judge applies the rules in Node, and the unit
// spec tests/unit/quiet-f995.spec.ts holds its negative controls.

/** One visible text of the glance layer. */
export interface QuietText {
  readonly text: string;
  /** Inside a data-words="data" mark (reported; not exempt). */
  readonly data: boolean;
}

/** A data panel: a Canvas panel (live [data-canvas-panel], exported .cv-panel) with its areas in CSS px². */
export interface QuietPanel {
  readonly name: string;
  readonly area: number;
  readonly textArea: number;
  /** It draws a picture: a visible canvas or svg of at least a quarter of its area. */
  readonly picture: boolean;
}

export interface Collected {
  readonly found: boolean;
  readonly texts: readonly QuietText[];
  /** Visible <p> elements outside the exempt kinds (their opening tags, cut). */
  readonly paragraphs: readonly string[];
  readonly panels: readonly QuietPanel[];
}

export type Rule = 'paragraph' | 'machine' | 'sentence' | 'ink';

export interface Violation {
  readonly rule: Rule;
  readonly what: string;
  readonly text: string;
}

/** The machine strings of G22 Layer 2, each with its pattern. */
export const MACHINE: readonly (readonly [string, RegExp])[] = [
  ['hash', /fnv64:|\b[0-9a-f]{16}\b/i],
  ['run path', /runs[\\/]r-/],
  ['json', /\{\s*"[^"]*"\s*:/],
  ['pid', /\bpid\b/i],
  ['iso time', /T\d\d:\d\d:\d\d|\d{4}-\d\d-\d\dT\d\d/],
  ['long float', /\d\.\d{6,}/],
];

/** Sentence punctuation in a visible label: a semicolon, a trailing full stop (not an ellipsis), or two sentences. */
export const SENTENCE: readonly RegExp[] = [/;/, /(^|[^.])\.$/, /[a-z]\.\s+[A-Z]/];

/** ADR 1056: the data-ink ceiling, visible text area over a picture panel's area. */
export const INK_CEILING = 0.15;

/** Every violation of the invariant in what was collected. */
export function judge(c: Collected, ceiling = INK_CEILING): Violation[] {
  const out: Violation[] = [];
  for (const p of c.paragraphs) out.push({ rule: 'paragraph', what: 'visible <p>', text: p });
  for (const t of c.texts) {
    for (const [what, re] of MACHINE) if (re.test(t.text)) out.push({ rule: 'machine', what, text: t.text });
    if (SENTENCE.some((re) => re.test(t.text))) out.push({ rule: 'sentence', what: 'sentence punctuation', text: t.text });
  }
  for (const p of c.panels) {
    if (!p.picture || p.area <= 0) continue;
    const r = p.textArea / p.area;
    if (r > ceiling) out.push({ rule: 'ink', what: `text ${r.toFixed(3)} of the panel`, text: p.name });
  }
  return out;
}

/** The text share of each picture panel. */
export function inkShares(c: Collected): { name: string; share: number }[] {
  return c.panels.filter((p) => p.picture && p.area > 0).map((p) => ({ name: p.name, share: p.textArea / p.area }));
}

/** Reads the glance layer under `rootSel` (default the body). Runs in the page: self-contained. */
export function collectQuiet(rootSel: string): Collected {
  const root = document.querySelector(rootSel);
  if (!root) return { found: false, texts: [], paragraphs: [], panels: [] };
  const EXEMPT =
    'details, [role="alert"], [data-words="exception"], [data-words="disclaimer"], .exception, .disclaimer, .xv-exception, ' +
    '.xv-disclaimer, pre, textarea, input, select, [contenteditable="true"], script, style, template, title';
  const exempt = (e: Element): boolean => {
    if (e.closest(EXEMPT) !== null) return true;
    for (let d = e.closest('[role="dialog"]'); d; d = d.parentElement?.closest('[role="dialog"]') ?? null) {
      if (/^Provenance\b/.test(d.getAttribute('aria-label') ?? '')) return true;
    }
    return false;
  };
  const shown = (e: Element): boolean => e.checkVisibility({ visibilityProperty: true, opacityProperty: true } as CheckVisibilityOptions);
  const clipped = (e: Element): boolean => {
    for (let a: Element | null = e; a && a !== document.documentElement; a = a.parentElement) {
      const r = a.getBoundingClientRect();
      const cs = getComputedStyle(a);
      if ((cs.overflow !== 'visible' || cs.clipPath !== 'none') && (r.width < 2 || r.height < 2 || cs.clipPath === 'inset(50%)')) return true;
    }
    return false;
  };
  const isWord = (t: string): boolean => /[\p{L}\p{N}]/u.test(t);
  const area = (r: DOMRect): number => Math.max(0, r.width) * Math.max(0, r.height);
  const inter = (a: DOMRect, b: DOMRect): number =>
    Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left)) * Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));

  interface Node1 {
    text: string;
    data: boolean;
    rects: DOMRect[];
    parent: Element;
  }
  const nodes: Node1[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const text = (n.textContent ?? '').replace(/\s+/g, ' ').trim();
    if (!isWord(text)) continue;
    const parent = n.parentElement;
    if (!parent || exempt(parent) || !shown(parent)) continue;
    const range = document.createRange();
    range.selectNodeContents(n);
    const rects = Array.from(range.getClientRects()).filter((r) => r.width >= 2 && r.height >= 2);
    if (rects.length === 0 || clipped(parent)) continue;
    nodes.push({ text, data: parent.closest('[data-words="data"]') !== null, rects, parent });
  }
  const paragraphs: string[] = [];
  for (const p of Array.from(root.querySelectorAll('p'))) {
    if (exempt(p) || !shown(p) || clipped(p)) continue;
    const r = p.getBoundingClientRect();
    if (r.width < 2 || r.height < 2 || !isWord(p.textContent ?? '')) continue;
    paragraphs.push(p.outerHTML.slice(0, 120));
  }
  const panelEls = Array.from(root.querySelectorAll('[data-canvas-panel], .cv-panel'));
  if (root.matches('[data-canvas-panel], .cv-panel')) panelEls.unshift(root);
  const panels: QuietPanel[] = [];
  for (const el of panelEls) {
    if (!shown(el)) continue;
    const box = el.getBoundingClientRect();
    const a = area(box);
    const picture = Array.from(el.querySelectorAll('canvas, svg')).some((g) => shown(g) && area(g.getBoundingClientRect()) >= 0.25 * a);
    let textArea = 0;
    for (const n of nodes) if (el.contains(n.parent)) for (const r of n.rects) textArea += inter(r, box);
    const name = `${el.getAttribute('data-canvas-kind') ?? el.getAttribute('data-kind') ?? 'panel'} ${el.getAttribute('data-canvas-panel') ?? ''}`.trim();
    panels.push({ name, area: a, textArea, picture });
  }
  return { found: true, texts: nodes.map((n) => ({ text: n.text, data: n.data })), paragraphs, panels };
}
