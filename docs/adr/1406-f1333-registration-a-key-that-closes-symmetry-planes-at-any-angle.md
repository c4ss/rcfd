# ADR 1406: F-1333 registration: a key that closes symmetry planes at any angle

REGISTERED 2026-12-23, before any code or run of F-1333. Brief: `docs/adr/briefs/f1333-oblique-symmetry-closed.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1331, F-127.

## The fault

`pressure::pressure_bc` closes a face (prescribed flux, no pressure term) only if the velocity coefficient of the largest component of its normal is below 1e-12. On a symmetry or slip plane that coefficient is `1 - n_k^2`, so a plane that is tilted from an axis by more than 1e-6 rad is open. Known: a channel turned by 45 degrees loses 1.90 % and ends with exit code 0, ramps turned by 5 to 45 degrees run away, one line cures both (ADR 1403); VOF has the cure as a library setting without a case key (ADR 1194).

## Design

**D1, the key.** `solver.oblique_symmetry = "open" | "closed"`, default `"open"`, left out of hash and written text at its default. An enumeration, because `oblique_symmetry_flux = true`, the name of the VOF setting, reads as if it let flow through. `"closed"` holds for every solver, VOF too: one key.

**D2, the place.** `VectorField` gets a flag, `false` by default, that `pressure_bc` reads. Every solver hands its own velocity to `pressure_bc`, and that field lives through mesh motion. So all 20 callers follow, reports included, and none can be forgotten. With the flag off nothing is computed differently. The setting of ADR 1194 stays as it is; either of the two closes the plane.

**D3, `coupled`.** Refuses an oblique plane today, but calls it "an open boundary". It has not been tried closed. With `"closed"` it refuses too, and names the plane and the key. The present message stays.

**D4, SV308** (warning, `solver`, path `solver.oblique_symmetry`, fix `closed`; SV307 is taken by F-1327). It needs the built simulation, like SV306, and is shown at the same places: `rcfd check`, the start of a run, the chain, `run.headless`, `validate_case`. It counts, by patch, the faces of kind `symmetry`, `shear`, `partial_slip` and `marangoni` that the solver in use leaves open. So it is silent where nothing is open: with the key, for `symmetry` in the variable-density solver, which closes it already (ADR 0005), and in the density-based solver. The lead's text says "every face whose normal is not along an axis"; a warning where nothing leaks would name a danger that is not there.

**D5, the maintainer's list.** `flip.patch` outside the branch makes `"closed"` the default. All test suites run once with it. The same run writes down every test that meets an oblique plane.

## What is expected

The first cure closes the flux. The momentum equation still takes the tilted plane's cross terms from the last iterate. So in a transient step a turned case and the aligned one take different ways to the same end: they agree when the flow is steady, and in between only as far as the outer iterations go. ADR 1194 has a case that this may break: a wedge of 2 degrees diverges with its planes closed.

## Set-ups (fixed now)

**C2**, the channel of ADR 1403 at 20 x 10 cells: `wedge_2d` with ramp 0, 4 long, 1 high, viscosity 0.1, inlet speed 1, plane on top, `corrected`. Turned by 0, 30, 45 and 77 degrees. Tight tolerances of the linear solves; steady 1e-11; transient `dt` 0.05 until nothing changes by more than 1e-11 per step.
Arms: `simplec`, `simple`, `piso`, `pimple`, variable density (`ideal_gas`, `simplec`); with `simplec` also k-epsilon and SST (inlet values given), energy, one scalar; plane types `symmetry`, `shear` (stress 0), `partial_slip` (length 0.1).
**C2a**: `simplec` with `averaged`.
**C3**, a box 8 x 5 x 4 cells with two planes that meet at a right angle, wall and lid opposite, turned about the axis (1, 2, 3) by 40 degrees, so that no normal lies near an axis. Library solvers `simple`, `piso` and variable density.
**R**, a full annulus with a turning inner wall and a symmetry plane on the outer cylinder, 24 chords around: every face its own normal. `simplec` and `piso`.
**W**, a wedge of 2 degrees between two planes, `piso`, with `nu dt / h^2` across the wedge of 0.1, 10 and 1000.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Z1 | key `closed`: largest flux through a plane face over speed times face area; C2 all arms and angles, C3, R | `<= 1e-14` | round-off of `u - n (n . u)` | 1e-16 | 100 | code verification |
| Z2 | sum of the fluxes over all patches, over the inflow; the same runs (R: over speed times area of the wall) | `<= 1e-9` | mass balance at tolerance 1e-11 | 1e-11 | 100 | code verification |
| Z3 | negative control, key `open`, C2 `simplec` at 45 degrees: flow lost through the plane | `>= 1e-3` | ADR 1403: 1.9e-2 | 1.9e-2 | 19 | code verification |
| T1 | C2, `corrected`, each arm: turned against aligned, velocity turned back, pressure, and the arm's own fields | `<= 1e-7` relative | two routes, tolerance 1e-11 | 1e-10 | 1e3 | code verification |
| T2 | C3: turned against aligned, the same | `<= 1e-7` | as T1 | 1e-10 | 1e3 | code verification |
| T3 | C2a: distance to `corrected` at 0, 30, 45 degrees falls in this order, and is at 45 | `<= 1e-7` | ADR 1403 (3.3e-2, 1.0e-2, 2e-13 on its mesh) | 1e-10 | 1e3 | code verification |
| T4 | printed, no limit: transient arms after 5 steps, turned against aligned, at `dt` 0.05 and 0.025 | - | the cross terms are lagged | falls with `dt` | - | code verification |
| W1 | W: steps until a value is not finite, at most 200 | none is reached at 0.1 | ADR 1194 | finite at 0.1; open at 10 and 1000 | none | code verification |
| K1 | default and `open` written: equal bits of all fields on C2 at 45 degrees after 40 iterations and steps, `simplec` and `piso`, and equal to the base binary; key not in hash and text | equal | the correction | equal | exact | unchanged default output |
| K2 | shipped cases, base and branch: every file | equal | the correction | equal | exact | unchanged default output |
| K3 | C2 aligned, `closed` against `open`: bits | equal | the plane was closed before | equal | exact | unchanged default output |
| P1 | `coupled` at 45 degrees: refused with either value; with `closed` by name of plane and key; at 0 degrees with `closed` it runs | as said | brief | as said | exact | code verification |
| S1 | SV308 on C2 at 45 degrees for each plane type, by `rcfd check`, run start and `validate_case`: patch, count and largest tilt; silent with `closed`, at 0 and 90 degrees, and for `symmetry` with variable density | as said | the correction | as said | exact | code verification |
| S2 | SV308 on every tracked case file | silent | none has such a plane, by reading | silent | none | code verification |
| X | suites of `rcfd-fv`, `rcfd-api`, `rcfd-cli`, `rcfd-mcp`, `rcfd-workspace` on the branch | 0 failed | gate | 0 | exact | unchanged default output |
| M | the same with `flip.patch`: each test that fails and passes on the branch, with its numbers | complete list | the correction | 0 to 5 | none | unchanged default output |

**Who was hit**: boundary types and callers by reading; tests by the record of the flipped run; lost flow measured on each shipped case with an open plane, if S2 finds one.

**Flow through a closed boundary**: a proposal with its cost, not built.

**Mutations**, committed: M1 the flag is ignored in `pressure_bc` (Z1); M2 only `symmetry` is closed (Z1, `shear`); M3 SV308 is silent (S1). For the gate only: M4 the default is `closed` (K1).

Tests: `crates/rcfd-api/tests/oblique_symmetry_f1333.rs` (C2, K, P, S), `crates/rcfd-fv/tests/oblique_symmetry_f1333.rs` (C3, R, W).

Size (agent): partial; 1; 1; 1; 400000

## Decision rule

**done** if Z1 to Z3, T1 to T3, K1 to K3, P1, S1, X are met and M is complete. A missed T1 or T2 in one solver leaves the key in place for the others, is named on the page, and the item is partial. If K1, K2 or X moves a recorded value, nothing is merged and it is reported with old and new number. W1 decides nothing.

## Not covered

Planes that turn during a run: SV308 looks at the start only, the key acts always. Boundaries that prescribe a direction (`Directed`) are open by intent. The implicit treatment of the cross terms.

## Open question for the maintainer

Shall `"closed"` become the default? Recommended: yes. Results change only where a plane that is meant to be closed leaks. The list and the patch come with the addendum.
