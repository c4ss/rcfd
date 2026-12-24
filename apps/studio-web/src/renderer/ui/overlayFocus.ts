// The focus of a part that opens over or in the page and takes the keyboard (F-1381, ADR 1472). It is given in the task
// that draws the part, so no key comes between: an effect alone runs in a later task when the part opens on an answer of
// the engine and not on a key or a press. When the part closes with the focus in it, the focus goes back to where it was;
// a person who has gone elsewhere meanwhile is left there.
import { useEffect, useLayoutEffect, useRef, type RefObject } from 'react';

/** Where the focus of a part that is being taken out goes back to: a part that takes its place gives it back there. */
let leaving: HTMLElement | null = null;
const nowhere = () => document.activeElement === null || document.activeElement === document.body;

export function useOverlayFocus(root: RefObject<HTMLElement | null>, target: (root: HTMLElement) => HTMLElement | null | undefined): void {
  const before = useRef<HTMLElement | null>(null);
  const had = useRef(false);
  useLayoutEffect(() => {
    const part = root.current!;
    before.current = nowhere() ? leaving : (document.activeElement as HTMLElement);
    target(part)?.focus();
    return () => {
      had.current = nowhere() || part.contains(document.activeElement);
      if (had.current) leaving = before.current;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  // given back in an effect: React hears no focus event while it takes the part out, so the focus ring would be missing
  useEffect(
    () => () => {
      leaving = null;
      if (had.current && nowhere() && before.current?.isConnected) before.current.focus();
    },
    [],
  );
}
