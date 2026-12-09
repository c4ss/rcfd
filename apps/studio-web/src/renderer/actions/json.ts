// The engine's answers as JSON values: what JSON.parse or the port gives back is one already; asJson only tells its type.
import type { JsonValue } from '../../shared/actions/params.js';
import { obj } from '../../shared/json.js';

/** `v` as a JSON value; anything that is not one (undefined, a function) becomes null, as JSON.stringify writes it. */
export function asJson(v: unknown): JsonValue {
  if (v === null || typeof v === 'string' || typeof v === 'boolean') return v;
  if (typeof v === 'number') return Number.isFinite(v) ? v : null;
  if (Array.isArray(v)) return v.map(asJson);
  if (typeof v !== 'object') return null;
  return Object.fromEntries(Object.entries(obj(v)).map(([k, x]) => [k, asJson(x)]));
}

/** `v` as a JSON value, or undefined when it is absent. */
export const asJsonOrUndefined = (v: unknown): JsonValue | undefined => (v === undefined ? undefined : asJson(v));
