// Reading JSON of unknown shape (engine answers, files): a field is taken only when it has the expected type.
export type Obj = Record<string, unknown>;

export const isObj = (v: unknown): v is Obj => typeof v === 'object' && v !== null && !Array.isArray(v);
/** `v` when it is a JSON object, else an empty one. */
export const obj = (v: unknown): Obj => (isObj(v) ? v : {});
export const str = (v: unknown, d = ''): string => (typeof v === 'string' ? v : d);
export const strOrNull = (v: unknown): string | null => (typeof v === 'string' ? v : null);
/** A finite number, else `d`. */
export const num = (v: unknown, d = 0): number => (typeof v === 'number' && Number.isFinite(v) ? v : d);
export const numOrNull = (v: unknown): number | null => (typeof v === 'number' && Number.isFinite(v) ? v : null);
export const bool = (v: unknown, d = false): boolean => (typeof v === 'boolean' ? v : d);
/** `v` when it is an array, else an empty one. */
export const arr = (v: unknown): readonly unknown[] => (Array.isArray(v) ? v : []);
/** Whether `v` is one of `values`: the guard of a string-literal union. */
export const isOneOf = <T extends string>(values: readonly T[], v: unknown): v is T => values.some((x) => x === v);
