// F-1153 (ADR 1058 D7): the universal quiet invariant of ADR 1056 (tests/support/quiet.ts, F-995's, not edited) with its
// long-float rule widened to any number of more than four significant digits, and E2o's mask of what other views draw.
//
// - longNumbers(text): every number of more than four significant digits in a text. A number is a run of digits with
//   optional thousands groups, decimals and exponent, not preceded by a letter, a digit or a point; its significant
//   digits are the digits of its mantissa without leading zeros and, for a number without a point, without trailing
//   zeros.
// - judgeWide(c): ADR 1056's judge(c) plus one finding machine/long number per visible text that holds such a number.
// - maskForeign(): runs in the page (self-contained): hides (CSS visibility, so the layout stays) what other views draw
//   in a Canvas panel (.ws, .mp, .plot-frame, .ph-table) and shows again the field view inside them (section.fv), so a
//   reading measures what canvas/ and field/ draw. unmaskForeign() takes it away. ADR 1058 amendment 1: set on each
//   element's own style (the CSSOM), as the Studio's Content Security Policy refuses a style element.
import { judge, INK_CEILING, type Collected, type Violation } from './quiet.js';

/** A number: digits with optional thousands groups, decimals and exponent, not after a letter, a digit or a point. */
const NUMBER = /(?<![\p{L}\p{N}.])(\d+(?:,\d{3})*)(\.\d+)?(?:[eE][+-]?\d+)?/gu;

/** The significant digits of one number as NUMBER matched it (whole part, decimals with their point or undefined). */
function significant(whole: string, decimals: string | undefined): number {
  let digits = whole.replace(/,/g, '') + (decimals ? decimals.slice(1) : '');
  digits = digits.replace(/^0+/, '');
  if (!decimals) digits = digits.replace(/0+$/, '');
  return digits.length;
}

/** Every number of more than four significant digits in `text`, as written there. */
export function longNumbers(text: string): string[] {
  const out: string[] = [];
  for (const m of text.matchAll(NUMBER)) if (significant(m[1]!, m[2]) > 4) out.push(m[0]);
  return out;
}

/** ADR 1056's judge with the long-float rule widened (F-1153's acceptance). */
export function judgeWide(c: Collected, ceiling = INK_CEILING): Violation[] {
  const out = judge(c, ceiling);
  for (const t of c.texts) if (longNumbers(t.text).length > 0) out.push({ rule: 'machine', what: 'long number', text: t.text });
  return out;
}

/**
 * E2o: hides what other views draw in a panel and shows again the field view inside them. Runs in the page. ADR 1058
 * amendment 1: through the CSSOM (each element's own style), since the Studio's Content Security Policy refuses a style
 * element; each element set is marked data-f1153-mask. Gives the number of elements set.
 */
export function maskForeign(): number {
  let n = 0;
  for (const e of Array.from(document.querySelectorAll<HTMLElement>('.ws, .mp, .plot-frame, .ph-table'))) {
    e.style.setProperty('visibility', 'hidden', 'important');
    e.setAttribute('data-f1153-mask', '');
    n++;
  }
  for (const e of Array.from(document.querySelectorAll<HTMLElement>('.ws section.fv'))) {
    e.style.setProperty('visibility', 'visible', 'important');
    e.setAttribute('data-f1153-mask', '');
    n++;
  }
  return n;
}

/** Takes E2o's mask away. Runs in the page. */
export function unmaskForeign(): void {
  for (const e of Array.from(document.querySelectorAll<HTMLElement>('[data-f1153-mask]'))) {
    e.style.removeProperty('visibility');
    e.removeAttribute('data-f1153-mask');
  }
}
