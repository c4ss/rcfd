// F-995 (ADR 1056, G22 Layers 1 and 3): the one compact number formatter of the glance layer. A visible number is shown
// with 3 or 4 significant digits; the exact value stays in the audit layer (a data-* attribute, a collapsed <details> or
// the provenance popover). The rule is fmt_glance of crates/rcfd-workspace/src/view.rs (the exported page's), decade by
// decade, except from 1000 to 10000, where it shows no decimal (4 digits, where fmt_glance shows one: 5 digits).
// No React, no DOM: tests/unit/quiet-f995.spec.ts imports it.

/** Decimals shown for a magnitude `a` in [1e-3, 1e4): 3 or 4 significant digits by decade. */
function decimals(a: number): number {
  if (a >= 1000) return 0;
  if (a >= 100) return 1;
  if (a >= 10) return 2;
  if (a >= 0.1) return 3;
  if (a >= 0.01) return 4;
  return 5;
}

/** `v` for the glance layer: 3 or 4 significant digits, trailing zeros dropped, exponent form outside [1e-3, 1e4). */
export function fmtGlance(v: number): string {
  if (!Number.isFinite(v)) return '—';
  if (v === 0) return '0';
  const a = Math.abs(v);
  if (a >= 1e-3 && a < 1e4) {
    const raw = v.toFixed(decimals(a));
    if (!raw.includes('.')) return raw === '-0' ? '0' : raw;
    const trimmed = raw.replace(/0+$/, '').replace(/\.$/, '');
    return trimmed === '-0' ? '0' : trimmed;
  }
  return v.toExponential(2).replace('e+', 'e');
}

/** A value with its unit for the glance layer (`1.23 m/s`; no unit, the number alone). */
export function fmtGlanceUnit(v: number, unit: string | null | undefined): string {
  const n = fmtGlance(v);
  return unit ? `${n} ${unit}` : n;
}

/** The significant digits of a number's text: its mantissa's, without leading zeros and, with no point, trailing ones. */
function digitsOf(text: string): number {
  const m = text.replace(/^-/, '').replace(/e.*$/, '');
  return (m.includes('.') ? m.replace('.', '') : m.replace(/0+$/, '')).replace(/^0+/, '').length;
}

/**
 * F-1152 (ADR 1057 D1): an axis tick as text: the decimals of the axis' `step`, so the ticks of one axis agree, exponent
 * form outside [1e-3, 1e5); `fmtGlance(v)` where that text would have more than 4 significant digits.
 */
export function fmtGlanceTick(v: number, step: number): string {
  if (v === 0) return '0';
  const a = Math.abs(v);
  let text: string;
  if (a >= 1e5 || a < 1e-3) {
    const digits = Math.max(0, Math.min(6, Math.floor(Math.log10(a)) - Math.floor(Math.log10(step))));
    text = v.toExponential(digits).replace('e+', 'e');
  } else {
    text = v.toFixed(Math.max(0, Math.min(10, -Math.floor(Math.log10(step)))));
  }
  return digitsOf(text) > 4 ? fmtGlance(v) : text;
}

/** The significant figures `fmtGlance` rounds `v` to: 4 in [1, 1e4), else 3. */
export const glanceFigures = (v: number): 3 | 4 => (Math.abs(v) >= 1 && Math.abs(v) < 1e4 ? 4 : 3);

/**
 * A whole count of steps or iterations, in full (12107, not 1.21e4): the one exception to the four significant digits
 * (ADR 1057 addendum 3). A person compares it with the solver's log and the case's iteration limit, digit by digit. A
 * number that is not whole is the glance formatter's.
 */
export const fmtCount = (n: number): string => (Number.isSafeInteger(n) ? String(n) : fmtGlance(n));
