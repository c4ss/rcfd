// Which number "Show provenance" (Ctrl+I, the command palette) opens (F-828). Every provenance trigger on screen
// registers itself here while it is mounted; the command takes, in order:
//
//   1. the trigger that has the focus;
//   2. the trigger inside the focused element (a row of the runs table, whose number is not a tab stop of its own);
//   3. the triggers an element names with `data-provenance="<key> <key>..."` (the time panel's scrubber names the snapshot
//      counter, the field view its readout, its domain, its scale bar and its legend's ticks), when the focus is in it;
//   4. the members (ADR 0795: the passive numbers of a dense row, `member`) inside the focused element;
//   5. the trigger under the pointer, or the one the element under the pointer names (the field view names its readout);
//   6. the run selected in Runs or the workspace: its own provenance (the record and the reproduce command).
//
// ADR 0795: 1 to 4 can be several numbers (a legend's five ticks have no tab stop each). Ctrl+I opens the first; pressed
// again while one of them is open it opens the next, and comes round to the first. A number alone stays open.
//
// While the command palette is open, "the focus" is the element that had it before the palette took it.
//
// The palette commands `provenance.show` and `provenance.copy_command` (src/shared/commands/studio.ts) are run here, as
// registered handlers (../commands/host.ts), so the palette needs no provenance code of its own.
import { commandFact, registerCommand } from '../commands/host.js';
import { globalCommandFor } from '../../shared/commands/shortcuts.js';
import { copyText, runProvenance } from './door.js';

export interface TriggerEntry {
  readonly el: () => HTMLElement | null;
  /** The key an element can name with data-provenance. */
  readonly key: string | null;
  readonly open: () => void;
  /** ADR 0795: a passive number of a dense row or a row of ticks: it comes after what its row opens first. */
  readonly member?: boolean;
}

const triggers = new Set<TriggerEntry>();
let hovered: TriggerEntry | null = null;
/** Opens the selected run's own provenance; set by the run-level trigger that is mounted (the selected run's id). */
const runOpeners = new Map<string, () => void>();
/** The number whose popover is open, how to close it, and the numbers Ctrl+I steps through from it (ADR 0795). */
let opened: { entry: TriggerEntry; close: () => void } | null = null;
let group: readonly TriggerEntry[] = [];
/**
 * F-988, ADR 0813: one record per Show provenance key pressed, the oldest first: the popover open at the press, and its
 * time. A key's request runs a few frames later (the palette's afterFocusReturns), and two can be in flight; if the
 * popover a key was pressed on has closed before its request runs (Escape), the key was about it, and is spent
 * (amendment 4, V2).
 */
let pressedOn: { readonly at: { entry: TriggerEntry; close: () => void } | null; readonly t: number; frames?: number; via?: Opening }[] = [];
/** A record older than this has lost its request (the deferral is two frames and a task). */
const PRESS_LIFE_MS = 2000;
/**
 * F-1000, ADR 0843 (RA): and that has seen this many frames since its press; a loaded machine can hold the frames of a
 * request's deferral for longer than PRESS_LIFE_MS, so time alone would drop a record whose request is still to run.
 */
const PRESS_LIFE_FRAMES = 10;
/** Counts the frames a record sees, up to PRESS_LIFE_FRAMES, then lets it go. */
function countFrames(r: { frames?: number }, last?: () => void): void {
  r.frames ??= 0;
  requestAnimationFrame(() => {
    const n = (r.frames ?? 0) + 1;
    r.frames = n;
    if (n < PRESS_LIFE_FRAMES) countFrames(r, last);
    else last?.();
  });
}
/**
 * F-1000, ADR 0843 amendment 1 (RC): an open asked for (Ctrl+I, or a number pressed: F-1372) that has not reached setOpened yet. A step closes
 * the open popover at once and mounts the next a render later; an Escape pressed in between met no popover, and cancels
 * the open instead. It lives PRESS_LIFE_FRAMES frames if no popover takes it.
 * ADR 0845 (RD1): the popover that takes it (`claimed`) holds it until its dialog has the focus, since until then an
 * Escape reaches the number, not the popover; the registry then closes that popover.
 */
interface Opening {
  cancelled: boolean;
  frames: number;
  claimed: { entry: TriggerEntry; close: () => void } | null;
}
let opening: Opening | null = null;
function askOpen(open: () => void): void {
  const o: Opening = { cancelled: false, frames: 0, claimed: null };
  opening = o;
  countFrames(o, () => {
    if (opening === o && o.claimed === null) opening = null;
  });
  open();
}
/**
 * F-1372, ADR 1463 (FP1): opens a number that was pressed (Enter, Space, a click). It is asked for as Ctrl+I's is, so
 * that an Escape pressed before the dialog has the focus is about it.
 */
export const openPressed = (t: TriggerEntry): void => askOpen(t.open);

export function addTrigger(t: TriggerEntry): () => void {
  listen();
  triggers.add(t);
  return () => {
    triggers.delete(t);
    if (hovered === t) hovered = null;
  };
}

export function setHovered(t: TriggerEntry | null, leaving?: TriggerEntry): void {
  if (t === null && leaving !== undefined && hovered !== leaving) return;
  hovered = t;
}

export function addRunOpener(run: string, open: () => void): () => void {
  runOpeners.set(run, open);
  return () => {
    if (runOpeners.get(run) === open) runOpeners.delete(run);
  };
}

const live = (): TriggerEntry[] => [...triggers].filter((t) => t.el()?.isConnected);

/** The element last under the pointer (the field view while it is pointed at: its readout is the number shown). */
let pointed: Element | null = null;
/** The element that had the focus before the command palette took it: the palette's Show provenance is about it. */
let lastFocus: HTMLElement | null = null;
const PALETTE = '.cp-dialog';
/** The provenance popover: its focus is not the number's. */
const POPOVER = '.pv-host, .pv-pop';
let listening = false;
function listen(): void {
  if (listening || typeof document === 'undefined') return;
  listening = true;
  document.addEventListener('pointerover', (e) => (pointed = e.target instanceof Element ? e.target : null), true);
  document.addEventListener('pointerout', (e) => {
    if (e.relatedTarget === null) pointed = null;
  }, true);
  // on the window in the capture phase, as PaletteHost's: its stopPropagation would hide the key from the document
  window.addEventListener('keydown', (e) => {
    if (!e.repeat && !e.isComposing && globalCommandFor(e) === 'provenance.show') pressedOn.push({ at: opened, t: performance.now() });
  }, true);
  document.addEventListener('focusin', (e) => {
    if (e.target instanceof HTMLElement && !e.target.closest(`${PALETTE}, ${POPOVER}`)) lastFocus = e.target;
  }, true);
  // F-1000, ADR 0843: after the key's record above, the frames it sees (RA); an Escape cancels an open not yet mounted (RC)
  window.addEventListener('keydown', (e) => {
    if (e.repeat || e.isComposing) return;
    if (globalCommandFor(e) === 'provenance.show') {
      const r = pressedOn[pressedOn.length - 1];
      if (r !== undefined && r.frames === undefined) {
        countFrames(r);
        // ADR 0845 (RD2): a key pressed while an open is in flight is about that open
        if (opening) r.via = opening;
      }
    } else if (e.key === 'Escape' && opening) {
      // ADR 0845 (RD1): with the focus in the popover the key is React Aria's
      if (document.activeElement?.closest(POPOVER)) return;
      const o = opening;
      if (o.claimed === null) o.cancelled = true;
      else if (o.claimed === opened) {
        opening = null;
        o.claimed.close();
      } else return;
      e.stopPropagation();
      e.preventDefault();
    } else if (e.key === 'Escape' && !opening && opened && (document.activeElement === null || document.activeElement === document.body)) {
      // F-1004, ADR 0871 amendments 1 and 2 (RX''): no open in flight, a popover open and the focus lost from it to no element
      // (the rest of the page is inert while it is open), so React Aria never sees this key; it is about that popover
      opened.close();
      e.stopPropagation();
      e.preventDefault();
    }
  }, true);
  // ADR 0845 (RD1): the dialog has the focus; an Escape is its own from now on
  document.addEventListener('focusin', (e) => {
    if (opening?.claimed && e.target instanceof Element && e.target.closest(POPOVER)) opening = null;
  }, true);
}

/** The keys a `data-provenance` names: one key as it is written (it may hold spaces), else a list of them. */
const keysOf = (all: readonly TriggerEntry[], text: string): readonly string[] => (all.some((x) => x.key === text) ? [text] : text.split(/\s+/).filter((k) => k !== ''));

/** The triggers the nearest `data-provenance` at or above `el` names, in its order. */
function named(all: readonly TriggerEntry[], el: Element | null): TriggerEntry[] {
  const text = el?.closest<HTMLElement>('[data-provenance]')?.dataset['provenance'];
  if (!text) return [];
  return keysOf(all, text).flatMap((k) => all.find((x) => x.key === k) ?? []);
}

const inDocumentOrder = (a: TriggerEntry, b: TriggerEntry): number => {
  const x = a.el();
  const y = b.el();
  return x && y && x !== y && (x.compareDocumentPosition(y) & 4) !== 0 ? -1 : 1;
};

/** The numbers of a focused element, in the order Ctrl+I steps through them (1 to 4 above). */
export function numbersOf(all: readonly TriggerEntry[], active: Element): TriggerEntry[] {
  const own = all.find((t) => t.el() === active);
  if (own) return [own];
  const inside = all.filter((t) => {
    const e = t.el();
    return e !== null && active.contains(e);
  });
  return [...new Set([...inside.filter((t) => !t.member), ...named(all, active), ...inside.filter((t) => t.member).sort(inDocumentOrder)])];
}

/** The numbers "Show provenance" opens now, the first of them first; none when there is none. */
function targets(): readonly TriggerEntry[] {
  const all = live();
  const focused = document.activeElement;
  // while the palette is open its search field has the focus: the number meant is the one focused before it opened
  const active = focused instanceof HTMLElement && focused.closest(PALETTE) ? (lastFocus?.isConnected ? lastFocus : null) : focused;
  if (active instanceof HTMLElement && active !== document.body) {
    const of = numbersOf(all, active);
    if (of.length > 0) return of;
  }
  if (hovered && all.includes(hovered)) return [hovered];
  return named(all, pointed?.isConnected ? pointed : null);
}

/** The trigger "Show provenance" opens now, or null. */
export const target = (): TriggerEntry | null => targets()[0] ?? null;

/**
 * ADR 0795: a popover opened; Ctrl+I steps on from it through the numbers of the element that has the focus now. False
 * (F-1000, RC) when an Escape cancelled this open before it mounted: the trigger shows nothing. ADR 0845 (RD1): the open
 * asked for keeps its token, claimed by this popover, until the dialog has the focus.
 */
export function setOpened(entry: TriggerEntry, close: () => void): boolean {
  const o = opening;
  if (o?.cancelled) {
    opening = null;
    return false;
  }
  opened = { entry, close };
  if (o) {
    if (o.claimed === null) o.claimed = opened;
    else opening = null;
  }
  if (group.includes(entry)) return true;
  const a = document.activeElement;
  const of = a instanceof HTMLElement && a !== document.body ? numbersOf(live(), a) : [];
  group = of.includes(entry) ? of : [entry];
  return true;
}

export function clearOpened(entry: TriggerEntry): void {
  if (opened?.entry === entry) {
    if (opening?.claimed === opened) opening = null;
    opened = null;
  }
}

const FOCUSABLE = 'button, input, [tabindex="0"]';

/**
 * ADR 0795: a click on a passive number (a member) opens it, with the focus on the element that names it, which takes the
 * focus back when the popover closes. Called by the surface's own click handler; a click in a button or a grid's row is
 * theirs (the segment is chosen, the row selected): there the number opens by Ctrl+I with the pointer on it.
 */
export function openMember(e: { readonly target: EventTarget; readonly currentTarget: Element; isDefaultPrevented(): boolean; preventDefault(): void }): void {
  if (e.isDefaultPrevented() || !(e.target instanceof Element)) return;
  const el = e.target.closest('[data-provenance-member]');
  if (!el || !e.currentTarget.contains(el) || el.closest('button, [role="row"]')) return;
  const all = live();
  const entry = all.find((t) => t.el() === el);
  if (!entry) return;
  const names = Array.from(e.currentTarget.querySelectorAll<HTMLElement>('[data-provenance]')).find((x) => entry.key !== null && keysOf(all, x.dataset['provenance']!).includes(entry.key));
  const host = names ? (names.tabIndex >= 0 || names.matches('button') ? names : names.querySelector<HTMLElement>(FOCUSABLE)) : null;
  host?.focus({ preventScroll: true });
  e.preventDefault();
  openPressed(entry);
}

const selectedRun = (): string | null => commandFact<string | null>('selectedRun') ?? null;

/** Opens the trigger drawn by `el` (a host's own click on a passive number); false when none is. */
export function openTrigger(el: Element): boolean {
  const t = live().find((x) => x.el() === el);
  if (t) openPressed(t);
  return t !== undefined;
}

/** Why "Show provenance" cannot open anything now, or null. */
export function showUnavailable(): string | null {
  if (opened || target()) return null;
  const run = selectedRun();
  if (run !== null && runOpeners.has(run)) return null;
  return 'No number to show: focus or point at a number (in Runs, the Workspace, a field view, the settings or the plots), or select a run, then Show provenance (Ctrl+I).';
}

export function showNow(): boolean {
  // F-988, ADR 0813: a key pressed while a popover was open, that popover closed since: nothing opens
  const now = performance.now();
  pressedOn = pressedOn.filter((r) => now - r.t <= PRESS_LIFE_MS || (r.frames ?? 0) < PRESS_LIFE_FRAMES);
  const pressed = pressedOn.shift();
  if (pressed !== undefined && pressed.at !== null && pressed.at !== opened) return true;
  if (opened) {
    // ADR 0795: the next number of the same element; the only one stays open
    const at = opened.entry;
    const all = live();
    const rest = group.filter((t) => t === at || all.includes(t));
    const next = rest[(rest.indexOf(at) + 1) % rest.length];
    if (next && next !== at) {
      opened.close();
      askOpen(next.open);
    }
    return true;
  }
  // ADR 0845 (RD2): a key pressed while an open was in flight, cancelled since or its popover closed since: nothing opens
  if (pressed?.via && (pressed.via.cancelled || pressed.via.claimed !== null)) return true;
  const of = targets();
  const t = of[0];
  if (t) {
    group = of;
    askOpen(t.open);
    return true;
  }
  const run = selectedRun();
  const open = run === null ? undefined : runOpeners.get(run);
  if (open) {
    askOpen(open);
    return true;
  }
  return false;
}

/** Copies the reproduce command of a run; the words of the outcome (the gaps go with it). */
export async function copyCommandOf(run: string): Promise<{ ok: boolean; lines: string[] }> {
  const r = await runProvenance(run);
  if (!r.ok) return { ok: false, lines: [`The provenance of ${run} could not be read: ${r.error.message}`] };
  const rep = r.result.reproduce;
  if (!rep.text) return { ok: false, lines: [`No command reproduces ${run}:`, ...rep.gaps] };
  const c = await copyText(rep.text);
  if (!c.ok) return { ok: false, lines: [`The command could not be copied: ${c.error.message}`, rep.text] };
  return { ok: true, lines: [rep.text, ...rep.gaps.map((g) => `Not reproduced exactly: ${g}`)] };
}

let registered = false;

/** Registers the palette's provenance commands once per page (they stay for the page's life). */
export function registerProvenanceCommands(): void {
  if (registered) return;
  registered = true;
  registerCommand('provenance.show', { unavailable: showUnavailable, run: () => void showNow() });
  registerCommand('provenance.copy_command', {
    unavailable: () => null,
    run: async (args) => {
      const run = typeof args['run'] === 'string' ? args['run'] : selectedRun();
      return run === null ? { ok: false, lines: ['Choose a run first.'] } : copyCommandOf(run);
    },
  });
}
