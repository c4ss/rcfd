// The command palette's key listener (F-831; G20, G8), mounted once beside every route (main.tsx). It binds the global
// shortcuts of the one table (src/shared/commands/shortcuts.ts) on the window, in the capture phase (React Aria's fields
// stop the propagation of the keys they handle), and loads the palette itself on first use, so the project home's cold
// start (P10) does not carry it.
import { lazy, Suspense, useEffect, useRef, useState } from 'react';
import { globalCommandFor } from '../../shared/commands/shortcuts.js';
import { FirstKeys, opensPalette } from './firstKeys.js';
import { onCommandRequest } from './host.js';

/** Set while a host is mounted: the palette's file could not be loaded, so nothing will take the kept keys. */
let onLoadFailed: () => void = () => undefined;
const CommandPalette = lazy(() =>
  import('./CommandPalette.js').catch((e: unknown) => {
    onLoadFailed();
    throw e;
  }),
);

/** A request to the palette: a command id, numbered so the same command twice is two requests. */
export interface PaletteRequest {
  readonly id: string;
  readonly n: number;
}

export function PaletteHost() {
  const [request, setRequest] = useState<PaletteRequest | null>(null);
  const n = useRef(0);
  // F-1381 (ADR 1472): until the palette can take keys for the first time, they are kept for it
  const live = useRef(false);
  const keys = useRef<FirstKeys | null>(null);
  keys.current ??= new FirstKeys(() => setRequest(null));
  useEffect(() => {
    const first = keys.current!;
    onLoadFailed = () => first.stop();
    const ask = (id: string) => {
      if (!live.current && opensPalette(id)) first.start();
      n.current += 1;
      setRequest({ id, n: n.current });
    };
    const onKey = (e: KeyboardEvent) => {
      if (first.take(e)) {
        e.preventDefault();
        e.stopPropagation();
        return;
      }
      if (e.repeat || e.isComposing) return;
      const id = globalCommandFor(e);
      if (id === null) return;
      e.preventDefault();
      e.stopPropagation();
      ask(id);
    };
    window.addEventListener('keydown', onKey, true);
    const off = onCommandRequest(ask);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      off();
      first.stop();
    };
  }, []);
  if (request === null) return null;
  return (
    <Suspense fallback={null}>
      <CommandPalette
        request={request}
        onTakesKeys={() => {
          live.current = true;
          keys.current!.ready();
        }}
      />
    </Suspense>
  );
}
