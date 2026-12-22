// F-1153 (ADR 1058 addendum 3, R4; G22 Layer 1): a run id as an element shows it. In the Studio's own views it is the id.
// On a Canvas (canvas/Canvas.tsx provides OnCanvas) the date and time of an id the runner wrote are said to readers only
// and its four last characters are shown, so two runs of one case can still be told apart; the element's text and its
// title are the exact id.
import { createContext, useContext, type ReactNode } from 'react';
import { Quiet } from './Quiet.js';

/** Whether the views below are drawn in a Canvas panel. */
export const OnCanvas = createContext(false);

const RUNNER_ID = /^(r-\d{8}T\d{6}-)([0-9a-f]{4})$/;

export function RunId({ id }: { readonly id: string }): ReactNode {
  const parts = useContext(OnCanvas) ? RUNNER_ID.exec(id) : null;
  if (!parts) return id;
  return (
    <span title={id}>
      <Quiet>{parts[1]}</Quiet>
      {parts[2]}
    </span>
  );
}
