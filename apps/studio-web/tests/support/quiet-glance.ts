// F-1152 (ADR 1057 D3): the universal quiet invariant of ADR 1056 (./quiet.ts, not edited) with its long-float rule widened to
// any number of more than four significant digits, and the reader of bare numbers: every number of the glance layer comes
// from src/shared/glance.ts, which a slot marks with data-glance (src/renderer/ui/slots.tsx).
//
// - A number token is an optional sign, digits (or groups of three after a comma), an optional fraction and an optional
//   exponent, touching no letter, digit, _ . - / \ or : on either side: a run id, a date, a time, a version and re100
//   hold none. Its significant digits are the mantissa's without leading zeros and, without a point, without trailing zeros.
// - judgeWide(c): judge(c), and one machine/long float for each text the old pattern did not flag that holds a token of
//   more than four significant digits.
// - collectGlance(root) runs in the page (self-contained): every visible, not exempt text node that holds a token and has
//   no [data-glance] above it. What is visible and exempt is quiet.ts's collectQuiet, copied: a page function imports nothing.
import { INK_CEILING, judge, MACHINE, type Collected, type Violation } from './quiet.js';

/** One number token (D3). A string, since collectGlance takes it into the page. */
export const TOKEN = String.raw`(?<![\p{L}\p{N}_.\-/\\:])[-−+]?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?(?:[eE][-−+]?\d+)?(?![\p{L}\p{N}_.\-/\\:])`;

/** The number tokens of `text`. */
export const numberTokens = (text: string): string[] => text.match(new RegExp(TOKEN, 'gu')) ?? [];

/** The significant digits of one token. */
export function significantDigits(token: string): number {
  const mantissa = token.replace(/^[-−+]/, '').replace(/[eE].*$/, '').replace(/,/g, '');
  const digits = mantissa.includes('.') ? mantissa.replace('.', '') : mantissa.replace(/0+$/, '');
  return digits.replace(/^0+/, '').length;
}

const LONG_FLOAT = MACHINE.find(([what]) => what === 'long float')![1];

/** ADR 1056's judge with the long-float rule widened to more than four significant digits. */
export function judgeWide(c: Collected, ceiling = INK_CEILING): Violation[] {
  const out = judge(c, ceiling);
  for (const t of c.texts) {
    if (!LONG_FLOAT.test(t.text) && numberTokens(t.text).some((n) => significantDigits(n) > 4)) out.push({ rule: 'machine', what: 'long float', text: t.text });
  }
  return out;
}

export interface BareNumber {
  readonly text: string;
  /** The classes of the element that holds it and of the two above it. */
  readonly where: string;
}

/** The bare numbers under `rootSel` (default the body). Runs in the page: self-contained; `token` is TOKEN. */
export function collectGlance([rootSel, token]: readonly [string, string]): BareNumber[] {
  const root = document.querySelector(rootSel);
  if (!root) return [];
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
  const number = new RegExp(token, 'u');
  const out: BareNumber[] = [];
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const text = (n.textContent ?? '').replace(/\s+/g, ' ').trim();
    if (!isWord(text) || !number.test(text)) continue;
    const parent = n.parentElement;
    if (!parent || exempt(parent) || !shown(parent) || parent.closest('[data-glance]') !== null) continue;
    const range = document.createRange();
    range.selectNodeContents(n);
    if (!Array.from(range.getClientRects()).some((r) => r.width >= 2 && r.height >= 2) || clipped(parent)) continue;
    const at: string[] = [];
    for (let e: Element | null = parent; e && at.length < 3; e = e.parentElement) at.push(`${e.tagName.toLowerCase()}.${e.getAttribute('class') ?? ''}`);
    out.push({ text, where: at.join(' < ') });
  }
  return out;
}
