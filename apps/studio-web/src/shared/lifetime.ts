// The lifetime of one effect or subscription: `alive()` turns false at `end()`. A function, not a flag, so a check after
// an await reads the value now (TypeScript keeps a narrowed flag narrowed across the await).
export interface Lifetime {
  readonly alive: () => boolean;
  readonly end: () => void;
}

export function lifetime(): Lifetime {
  let on = true;
  return { alive: () => on, end: () => void (on = false) };
}
