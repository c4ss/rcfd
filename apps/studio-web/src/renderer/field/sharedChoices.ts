// The choices a user makes in the field views of a following panel (Canvas.tsx's RunFieldPanel,
// whose two views take turns being shown), shared as ./sharedCamera.ts shares their camera. Pure,
// with no three.js, DOM or React, so tests/unit/canvas-f1151.spec.ts checks it without a window.
//
// The choices are the view's own controls that are not the camera's: the mesh grid, the derived pictures (the cut plane,
// the arrows, the iso-surface's level, the streamlines' rake) and the colour range (its mode and the fixed range's two
// ends). A choice not made by a user in any view of the panel is absent: each view then starts from its own default
// (FieldViewport's, or the picture the panel names), as a view without shared choices does. A view that a user changes
// chooses here; every view of the panel is told and takes the choice; a view made later starts from the choices made.
import type { Rake } from './derived.js';
import type { Cut } from '../../shared/data.js';
import type { RangeMode } from './viewExtras.js';

/** What a user can choose in a field view, beside its camera. */
export interface Choices {
  readonly grid: boolean;
  readonly cut: Cut | null;
  readonly vectors: boolean;
  readonly iso: number | null;
  readonly rake: Rake | null;
  readonly rangeMode: RangeMode;
  readonly fixedLo: number;
  readonly fixedHi: number;
}

export type Choice = keyof Choices;

/** Told of a choice made in any view: which one. */
type ChoiceFollower = (key: Choice) => void;

export class SharedChoices {
  private readonly made: { -readonly [K in Choice]?: { readonly value: Choices[K] } } = {};
  private readonly followers = new Set<ChoiceFollower>();

  /** Whether a user made this choice in a view of the panel. */
  has(key: Choice): boolean {
    return key in this.made;
  }

  /** The choice made, or undefined when none was. */
  get<K extends Choice>(key: K): Choices[K] | undefined {
    return this.made[key]?.value;
  }

  /** The choice made, or `otherwise` when none was. */
  valueOr<K extends Choice>(key: K, otherwise: Choices[K]): Choices[K] {
    const made = this.made[key];
    return made ? made.value : otherwise;
  }

  /** A user's choice in one view: kept, and every follower told. */
  choose<K extends Choice>(key: K, value: Choices[K]): void {
    Object.assign(this.made, { [key]: { value } });
    for (const f of [...this.followers]) f(key);
  }

  /** `f` is told of every choice until the returned function is called. */
  follow(f: ChoiceFollower): () => void {
    this.followers.add(f);
    return () => {
      this.followers.delete(f);
    };
  }
}
