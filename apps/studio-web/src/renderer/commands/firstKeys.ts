// The keys pressed between the request for the palette and the moment it can take them (F-1381, ADR 1472). At its first
// opening in a window the palette's file is loaded and the window's state is read; a key pressed then went to the page.
// They are kept here and given to the palette in their order, each in a task of its own, once a control of it has the
// focus. A key pressed meanwhile joins the end of the line. No time is waited for.

import { focusNext } from '../ui/containFocus.js';

const NAMED = new Set(['Enter', 'Tab', 'Escape', 'Backspace', 'Delete', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Home', 'End', 'PageUp', 'PageDown']);

/** The commands that always open the palette. A key after any other command belongs to the page. */
const OPENS = new Set(['palette.open', 'help.shortcuts', 'project.run_case', 'project.stop_run']);
export const opensPalette = (id: string): boolean => OPENS.has(id);

type KeyOf = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'shiftKey' | 'altKey' | 'metaKey'>;

/** A key that an overlay takes: a character or a named key, and no chord (AltGr writes characters). */
export function belongsToOverlay(e: KeyOf & { readonly isComposing: boolean; getModifierState(k: string): boolean }): boolean {
  if (e.isComposing) return false;
  if ((e.ctrlKey || e.altKey || e.metaKey) && !e.getModifierState('AltGraph')) return false;
  return e.key.length === 1 || NAMED.has(e.key);
}

/** An edit in a text field as typing makes it: a script's edit sends no `beforeinput`, by which the list knows typing. */
function edit(at: HTMLElement, inputType: string, command: string, data?: string): void {
  if (at.dispatchEvent(new InputEvent('beforeinput', { inputType, data: data ?? null, bubbles: true, cancelable: true }))) document.execCommand(command, false, data);
}

/** One key given to what has the focus, with what the browser does for it: a script's key has no action of its own. */
function give(k: KeyOf): void {
  const at = (document.activeElement ?? document.body) as HTMLElement;
  const init = { key: k.key, code: k.code, ctrlKey: k.ctrlKey, shiftKey: k.shiftKey, altKey: k.altKey, metaKey: k.metaKey, bubbles: true, cancelable: true };
  if (at.dispatchEvent(new KeyboardEvent('keydown', init))) {
    if (k.key === 'Tab') focusNext(at.closest<HTMLElement>('[role="dialog"]') ?? document.body, k.shiftKey);
    else if (at instanceof HTMLInputElement || at instanceof HTMLTextAreaElement) {
      if (k.key.length === 1) edit(at, 'insertText', 'insertText', k.key);
      else if (k.key === 'Backspace') edit(at, 'deleteContentBackward', 'delete');
      else if (k.key === 'Delete') edit(at, 'deleteContentForward', 'forwardDelete');
    } else if (at.tagName === 'SUMMARY' && (k.key === 'Enter' || k.key === ' ')) at.click();
  }
  (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keyup', init));
}

export class FirstKeys {
  #kept: KeyOf[] = [];
  #state: 'off' | 'keeping' | 'giving' = 'off';

  constructor(
    /** Escape before the palette has opened: the request is taken back. */
    private readonly onCancel: () => void,
    private readonly giveKey: (k: KeyOf) => void = give,
    private readonly nextTask: (f: () => void) => void = (f) => void setTimeout(f, 0),
  ) {}

  start(): void {
    if (this.#state === 'off') this.#state = 'keeping';
  }

  /** The palette is not coming (its file could not be loaded, or it is gone): the keys belong to the page again. */
  stop(): void {
    this.#kept = [];
    this.#state = 'off';
  }

  /** True when the key is kept: the caller lets nobody else have it. */
  take(e: KeyboardEvent): boolean {
    // a key of `give`, or of a script, is not a person's
    if (this.#state === 'off' || !e.isTrusted || !belongsToOverlay(e)) return false;
    if (e.key === 'Escape' && this.#state === 'keeping') {
      this.stop();
      this.onCancel();
      return true;
    }
    this.#kept.push({ key: e.key, code: e.code, ctrlKey: e.ctrlKey, shiftKey: e.shiftKey, altKey: e.altKey, metaKey: e.metaKey });
    return true;
  }

  /** A control of the palette has the focus. */
  ready(): void {
    if (this.#state !== 'keeping') return;
    this.#state = 'giving';
    this.#next();
  }

  #next(): void {
    if (this.#state !== 'giving') return;
    const k = this.#kept.shift();
    if (!k) {
      this.#state = 'off';
      return;
    }
    this.giveKey(k);
    this.nextTask(() => this.#next());
  }
}
