# ADR 1538: F-1414 registration: symmetry patches in a VOF case

Status: **REGISTERED 2026-12-25, written before any code of F-1414 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1414-vof-symmetry.md) (`docs/adr/briefs/f1414-vof-symmetry.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1414-vof-symmetry` at 34ac1badb (main), called the base.

Size (agent): done; 0; 0; 2; 122816

## Why it is refused today

`vof::check` lets only `fixed` and `zero_gradient` through. Behind it the path is complete: the general set-up builds `bc::Symmetry` for every solver and `VofState::new` hands the field on. ADR 1192 and its successors run the VOF solver with that condition. So the case layer is only a gate, but the solver behind it is not right at such a patch in every term. Read term by term, against the same flow on the mirrored full domain:

| Term | State in the VOF solver | Source |
| --- | --- | --- |
| normal velocity, plane along an axis | right: flux zero, fixed-flux in the pressure equation | `pressure_bc` |
| normal velocity, oblique plane | **lacks**: the plane is open in the pressure equation, fluid passes through it. `VofSettings::oblique_symmetry_flux` closes it, off by default | ADR 1194, ADR 1529 row P3 |
| viscous stress, Laplacian part | right; on an oblique plane the coupling of the components is taken from the last iterate | `bc::Symmetry` |
| viscous stress, transposed part (`viscous_stress = "full"`, the default) | **lacks**: `transposed_stress_source` sums internal faces only. On a wall the share of the face is zero by continuity. On a symmetry plane it is `mu \|S\| (d u_n / d n) n`, which is not zero | below |
| momentum diagonal | right with `component_diagonal = "corrected"`; with `"averaged"` the plane acts partly as a no-slip wall | ADR 0103 |
| curvature, CSF | right: the smoothing counts a missing neighbour as the cell itself, the boundary value is the cell's, the flux of the unit normal through the plane is zero. This is the mirror image, so the contact angle is 90 degrees | `csf_curvature` |
| curvature, height functions (the default on a uniform Cartesian mesh) | **lacks**: a column beyond the plane does not exist, so the cells beside the plane take the mean of their neighbours | `HfGrid::at` |
| alpha gradient and transport | right: zero gradient, zero flux | `AlphaTransport` |
| gravity head | right: no force and no `p_rgh` gradient on a closed face | `force_flux`, `reconstruct` |
| drift flux, mass transfer | right: internal faces only, and the cell's own value on the boundary | `drift_force`, `apply_mass_transfer` |

The transposed share: on a plane with constant normal `n`, `sum_j d_i u_j S_j = |S| d_i (u . n)`. As `u . n = 0` on the plane, only the normal derivative is left, so the share is `mu |S| (n . grad(u . n)) n`.

## Design

**D1, the library.** `VofSettings::symmetry_mirror`, `false` by default. With `true`, on patches of type `symmetry`: (a) the transposed stress gets the share above, with the Green-Gauss gradient of the cell, which is what the interpolation gives on the mirrored domain; (b) a height-function column that leaves the lattice through a symmetry face goes on in the mirrored cell. With `false` no existing expression changes.

**D2, the case layer.** `VofState::new` turns `symmetry_mirror` and `oblique_symmetry_flux` on when a patch has the condition, and only then. There is no key: a symmetry plane that lets fluid through is not one, no case has these planes today, and the variable-density solver has closed such planes at any angle by default since ADR 0005. The single-phase solvers leave an oblique plane open (F-1333, held for the maintainer); they are not touched.

**D3, located errors** beside symmetry: `multiphase.component_diagonal = "averaged"`, at that key; `pressure = "fixed"` on the symmetry patch itself, at its `pressure`, as a closed face would ignore the value and the cavitation and mass-transfer checks would count the patch as an opening. The other velocity conditions stay refused, and the message no longer names symmetry.

**D4.** The rule `bp_mp_velocity` of the feature registry allows `symmetry`. The pages and the schema text say what is allowed. The registry gets no new condition for D3, since its tests fix the number of conditions.

**The words "the library run" of the acceptance.** ADR 1482's run has library defaults, so its side planes, 1 degree off the axis, are open. A case with D2 cannot be that run. Two rows therefore: **A1**, the case as it stands against the library with the two switches on; **A0**, ADR 1482's run with its own settings against the same case whose two switches are set back through `vof_solver_mut`. A0 shows that the case layer brings mesh, properties, conditions and solver settings over; A1 that it brings them over with the closed planes. Whether the pair satisfies the acceptance is question 1.

## Half against full: what can be expected

In 2-D, for a plane along an axis, the half domain is the exact symmetric reduction of the discrete problem: beside the plane the normal component has `2 mu` on its diagonal and the tangential one nothing, where the full domain has `mu` for both. The mean diagonal is the same, and `HbyA` with the corrected diagonal gives `mu` times the mirrored velocity in both. Fluxes, limiter, gradients (the least-squares weights are `1/d^2`) and curvature agree by the table above. What remains are rounding and the linear solvers (relative 1e-13 here). In 3-D the mean over three components differs, by `nu dt / (3 h^2)` in the splitting; the 3-D row uses a `nu` that makes this 3e-10. On an oblique plane the cross coupling lags by one outer iteration, with a factor `nu dt / h^2` = 0.04 per iteration; ten iterations remove it.

## Checks

New test file `crates/rcfd-api/tests/vof_symmetry_f1414.rs`; every flow comes from a case text, the wedge and the turned boxes with a mesh file. Differences are the largest over the cells divided by the largest magnitude of the reference field.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | acceptance | ADR 1482's venturi (6900 cells, `sigma = 0.40`, 2 steps of 1e-5 s, no AMG) from a case, against the library with both switches | p, u, alpha each `<= 1e-9` | roadmap | 0 | exact | code verification |
| A0 | acceptance | the same, both switches set back, against ADR 1482's settings | as A1 | roadmap | 0 | exact | code verification |
| F1 | closed planes | A1: largest flux through a symmetry face over its area and the largest speed | `<= 1e-14` | ADR 1529 row P2 | 1e-16 | 100 | code verification |
| H1 | half = full | gas bubble rising through a liquid under an open top (density 1000 and 100, viscosity 10 and 1, tension 24.5, gravity 0.98), full 32 x 32, half 16 x 32 with the plane through the bubble, 50 steps of 4e-3 s, no-slip walls. Variants: default; `csf`; `laplacian`; `linear_upwind`; drift flux; Hertz-Knudsen evaporation. u, p_rgh, alpha | each `<= 1e-8` | tolerance table, same discrete problem by two routes | 1e-10 | 100 | code verification |
| H2 | half = full | square drop without gravity in a closed box, quarter against full: two planes that meet | as H1 | as H1 | 1e-10 | 100 | code verification |
| H3 | half = full | 3-D bubble, 16 x 16 x 16 against the quarter 8 x 8 x 16, `nu` = 1e-9, 20 steps | as H1 | as H1 | 1e-9 | 10 | code verification |
| H4 | half = full, oblique | H1 on meshes turned by 30 degrees with gravity turned too, 10 outer iterations; the initial alpha is taken over from H1 | as H1 | as H1 | 1e-9 | 10 | code verification |
| F2 | closed planes | H4: as F1 | `<= 1e-14` | as F1 | 1e-16 | 100 | code verification |
| N1 | negative control | H1 default and `csf` with `symmetry_mirror` set back | each: a field `>= 1e-6` | negation of H1, two decades off | 1e-3 | 1e3 | code verification |
| N2 | negative control | F2 with `oblique_symmetry_flux` set back | `>= 1e-6` | ADR 1529 row P3 | 1e-3 | 1e3 | code verification |
| G1 | gravity head | water under air at rest, symmetry on both sides and as the floor, 50 steps; upright and turned by 30 degrees: largest speed over `sqrt(g L)` | `<= 1e-8` | tolerance table, as H1 | 1e-11 | 1e3 | code verification |
| L | located errors | the two errors of D3; `partial_slip`, `shear`, `moving_wall`, `marangoni`, `freestream`; a wave inlet on a symmetry patch. The plain case with symmetry has none | error at the named path; none | acceptance | - | exact | code verification |
| D1 | unchanged | a case without symmetry leaves both switches off | off | rule 3 | off | exact | unchanged default output |
| D2 | unchanged | digests of u, p, p_rgh, flux and alpha, and the case hash, of five cases without symmetry, base against tip, by one test file added to both on gate branches and not kept | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| R | unchanged | `baseline_hashes` unedited; `--lib` of rcfd-fv and rcfd-api; the VOF tests of both crates; `case_schema_page`; the registry tests | 0 failed, but for the lines below | rule 3 | - | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, all mutation patches apply | clean, but for generated pages and the lines below | rule 7 | clean | exact | code verification |

**Recorded, not judged:** A1 against A0; the flux through the planes in A0; the full domain's own asymmetry in H1.

### Existing lines that assert the refusal of today

Not edited here; they fail until the maintainer decides: the row "symmetry boundary" of `f1_located_errors` in `vof_tree.rs`; the seed of `bp_mp_velocity` in `feature_registry_f1140.rs`; the context line of the same rule in `feature_registry_f1140.mutation.patch`.

### Mutations

MA the case layer leaves the planes open: F2. MB the columns are not mirrored: H1. MC the transposed share is dropped: H1. MD the check of `"averaged"` does nothing: L. MA, MB and MC are committed beside the test.

## Decision rule

**done** when A1, A0, F1, H1, H2, H4, F2, N1, N2, L, D1 and D2 are met, R and Q hold but for the three named places, and the mutations are caught. H3 or G1 missed: **partial**, and what it shows is refused or named. A missed A1 or A0: partial.

## Not covered

Cavitation half against full (its source reads the cell's own pressure only); wave zones beside symmetry; a thin wedge at a large diffusion number, which can run away in the VOF solver with closed planes too (ADR 1529); slip walls; the oblique planes of the other solvers (F-1333) and their transposed stress; the CUDA path.

## Amendment 1 (2026-12-25, before any run): two places and a sum

Nothing above is changed. The limits of F1 and N2 are in ADR 1529, table of its Addendum 1, rows P2 (`<= 1e-14`) and P3 (`>= 1e-6`). The bytes of the reading list are 122808; the size line above has a wrong sum. The fourth mutation, MD, is committed as a patch as well.

The thin wedge that runs away with closed planes (ADR 1529): table 4 of that file, in its Amendment 1, row B.

## Amendment 2 (2026-12-25): the first run; H2's set-up; where G1's speed comes from

Hosted run 51707997120, `windows-latest`, commit 1c3dcd2b2 of this branch. Nothing above is changed and no limit moves. Every row of the new test file is met but two.

**H2 measured nothing**: the drop did not move at all. On the straight sides of a square the height-function curvature is zero, and a corner cell without a column takes the mean of its neighbours, zero too. The set-up is defective. The old test stays as an ignored record. In its place, with the same limit: **H2a**, a round drop of radius 0.21 with the default curvature, driven by the errors of its sampled fraction; **H2b**, the square drop with `curvature = "csf"`. Both must move (largest speed above 1e-6, as registered in the test).

**G1 is missed when turned**: 2.4e-5 against 1e-8; upright 1.8e-14. Nothing else in that run points to the planes: H4 has an oblique plane and gravity and agrees to 4e-13. Before a verdict, the same pool is run in these variants, printed at steps 1, 2, 5, 10, 20 and 50, no limit, by a file on the gate branch only:

| Row | Change |
| --- | --- |
| GW | no-slip walls in place of the planes, which a case may have today |
| GO | the planes, both switches set back |
| GT | the planes, `pressure_rel_tol` 1e-14 and `momentum_rel_tol` 1e-14 |
| GR | the planes, `reference_point` on the interface |

Reading: if GW has a speed of the same size, the planes are not its cause, and G1 is a property of the solver on a turned mesh. If GT or GR removes it, that names it as the pressure solve's tolerance or the size of the head. Whatever they show, G1 stays missed at its limit and set-up.

## Amendment 3 (2026-12-25): the speed of G1 comes from the planes in the first step

Hosted run 51711229305, commit of amendment 2. H2a (9.5e-12) and H2b (1.4e-13) are met. Largest speed over `sqrt(g L)`, mesh turned by 30 degrees:

| Row | after step 1 | after step 50 |
| --- | --- | --- |
| G1 planes | 2.81e-5 | 2.70e-5 |
| GW walls instead | 3.2e-14 | 2.6e-14 |
| GO planes, both switches set back | 3.11e-5 | 3.12e-5 |
| GT tighter solvers | 2.81e-5 | 2.70e-5 |
| GR reference point on the interface | 2.8e-15 | 9.1e-15 |

Upright all are below 2e-13. So **the planes are the cause**, not the turned mesh, the tolerances or the two switches of this item. It arises in the first step and stays, as nothing between frictionless planes slows it.

**Hypothesis.** `p_rgh` starts at zero, although the head needs a jump of 4.9 kPa at the interface. The predictor of step 1 therefore throws the air beside the interface at metres per second, and the correctors take that back. On an oblique plane a part of the viscous coupling of the components is held at the value before the step and is not corrected, a fraction of about `nu dt / h^2` = 7e-6 of the predicted speed. With the reference point on the interface the start is already balanced and nothing is thrown. **If this holds, outer iterations remove it**, as in H4. The same pool, turned:

| Id | Check | Limit | Source | Kind |
| --- | --- | --- | --- | --- |
| G1a | G1 upright, a test of its own | `<= 1e-8` | as G1 | code verification |
| G1b | turned, `pimple` with 10 outer iterations, `alpha_u = alpha_p = 1` | `<= 1e-8` | as G1 | code verification |
| G1c | turned, `reference_point` on the interface (seen already as GR) | `<= 1e-8` | as G1 | code verification |

Printed only: 2 and 3 outer iterations; `plane_tensor_rau` (ADR 1529) with one. G1 at its registered set-up becomes an ignored `*_known_miss`; the decision rule stands, so the item is at most partial by it.

## Addendum 1 (2026-12-25): results

Hosted on `windows-latest`: runs 51707997120 (first), 51711229305 (amendment 2) and 51712219292 (amendment 3; the test file as committed, 11 passed, 0 failed, 2 ignored). The gate branch held the workflow, the digest test and the diagnosis; it is not kept.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 the venturi from a case against the library, planes closed | `<= 1e-9` | p, u, alpha: 0, 0, 0 | yes |
| A0 the same with ADR 1482's own settings | `<= 1e-9` | 0, 0, 0 | yes, with the two switches set back in the test, not by a key |
| F1 flux through the planes | `<= 1e-14` | 3.4e-18 | yes |
| H1 half against full, worst of u, p_rgh, alpha | `<= 1e-8` | default 9.3e-14; csf 9.8e-14; laplacian 2.1e-13; linear_upwind 3.0e-13; drift flux 2.8e-13; evaporation 6.9e-13 | yes |
| H2 as registered | `<= 1e-8` | nothing moved, so nothing was measured | defective set-up (amendment 2) |
| H2a, H2b in its place | `<= 1e-8` | 9.5e-12; 1.4e-13 | yes |
| H3 3-D quarter | `<= 1e-8` | 4.2e-10 | yes |
| H4 oblique plane, 10 outer iterations | `<= 1e-8` | 3.7e-13 | yes |
| F2 flux through it | `<= 1e-14` | 2.1e-16 | yes |
| N1 without the mirror | `>= 1e-6` | default 6.0e-2; csf 3.5e-2 | yes |
| N2 the oblique plane open | `>= 1e-6` | 2.2e-1 | yes |
| G1 still water, turned by 30 degrees | `<= 1e-8` | upright 1.8e-14; turned **2.4e-5** (2.7e-5 in the diagnosis) | **no** |
| G1a, G1b, G1c | `<= 1e-8` | 1.8e-14; 3.9e-14; 8.2e-15 | yes |
| L located errors | at the path | eight refused at their path, the plain case accepted | yes |
| D1 | off | off | yes |
| D2 base against tip, five cases | equal | five digests and five case hashes equal | yes |

**G1's hypothesis holds**: two outer iterations give 9.9e-10, three 4.0e-14, ten 3.9e-14. `plane_tensor_rau` of ADR 1529 with one outer iteration gives 2.8e-14, so the library has a remedy without outer iterations. It is not turned on here: it changes the momentum diagonal of the half against that of the full domain, on which H1 to H4 rest, and it would need its own registration. The page says what to do instead.

**Recorded.** ADR 1482's run and the run with closed planes are not the same flow: p differs by 1.0 of its largest value and u by 1.1 after two steps. In ADR 1482's run the flux through the planes reaches 2.4e-2 of the largest speed; with closed planes it is zero. The whole bubble is symmetric in itself to 8.3e-15.

### Deviations

- Amendments 2 and 3 as told there. G1c was known from the diagnosis when its limit was written down.
- The located errors of D3 are not in the feature registry, whose tests fix the number of its conditions.

### What is not proven

What "Not covered" names. Beyond it: a viscous 3-D flow, where half and full differ by the splitting; oblique planes with one outer iteration in motion (only the still pool was measured so); the venturi with closed planes beyond two steps.

### Decision

**partial by the registered rule**, for G1 alone. Every clause of the roadmap's acceptance is met if question 1 is answered as recommended. The rows R and Q and the planted faults run in the pull request; their result is in Addendum 2.

Size (agent), actual: partial; 0; 0; 3; not measured

## Open questions for the maintainer

1. The acceptance asks that the venturi from a case equal the library run. ADR 1482's library run lets fluid out through its side planes; the case closes them. (a) Take A1 and A0 together as the acceptance. (b) Add a case key that opens the planes, so that a case file alone gives ADR 1482's run. Recommended: (a). A key for a leaking symmetry plane serves only this comparison.
2. Three existing lines assert the refusal of today and have to change (named in the registration). Recommended: yes.
3. G1: is the item done with the speed named on the page, or partial until `plane_tensor_rau` is tried for oblique planes? Recommended: done, with the follow-up below. The acceptance does not ask for G1, and two outer iterations meet its limit.

## For the lead: roadmap entries

> ADR 1538, 2026-12-25, partial by its own rule, every clause of the acceptance met subject to question 1: a VOF case takes velocity = "symmetry". The planes are closed at any angle, and curvature and the transposed viscous stress take the mirror image there, which the library did not do (opt-in symmetry_mirror, library defaults unchanged). The wedge venturi of ADR 1482 from a case equals the library run bit for bit, both with closed planes and with ADR 1482's settings. Half a rising bubble equals the whole to 7e-13, in 3-D to 4e-10, at a plane turned by 30 degrees to 4e-13. Refused beside symmetry: component_diagonal = "averaged" and a fixed pressure on the patch. Missed: still water between oblique planes keeps 2.4e-5 sqrt(g L) with piso; two outer iterations or a reference point on the surface remove it.

Follow-up: "Still water between oblique symmetry planes with one pressure iteration", in the proposal file.

## Addendum 2 (2026-12-25): the remaining rows

**The pull request's own test check ran no test.** Its plan stops when a mutation patch does not apply, and `feature_registry_f1140.mutation.patch` does not until its context line is changed. The rows were therefore measured by a selected gate on the branch (run 51714463227, 54 binaries) and on a gate branch that is not kept (runs 51714495911 and 51720347342).

| Row | Measured | Met |
| --- | --- | --- |
| R | 195 passed, 2 failed, 76 ignored; `baseline_hashes` unedited and passed; both failures are the named ones: `f1_located_errors` at "symmetry boundary", and `y2a_registry_fires_on_the_seeds_the_schema_holds` with 73 of 74, `bp_mp_velocity` the one that differs. The library tests passed in the pull request's CI, on Linux (run 51713224160) | yes, but for the named places |
| Q | rustfmt, clippy, `process_report.py --check` and `docs_site` clean; every mutation patch applies but the named one | yes, but for the named place |
| Planted faults | four of four caught, each by an assertion of its own test | yes |

`f1_located_errors` stops at its first miss, so the rows after "symmetry boundary" were not reached. Copies of both tests and of the patch, with the three changes made and under other names, ran on the gate branch: both copies pass and the changed patch is caught. The originals are not edited.

Not run: the other binaries the pull request's check would select (1164 in all) and the other 313 patches of its plan. They run there once the three places are changed.

The decision of Addendum 1 stands: **partial**, for G1 alone.

## Addendum 3 (2026-12-26): the three existing lines, and question 1

The maintainer approved the three test edits of question 2 on 2026-12-26; the approval reached this branch through the lead. They are made as asked, and nothing more: the row "symmetry boundary" is gone from `f1_located_errors` in `vof_tree.rs`; the seed of `bp_mp_velocity` in `feature_registry_f1140.rs` is `partial_slip`; the context line in `feature_registry_f1140.mutation.patch` holds `symmetry`.

Question 1 is answered with (a): A1 and A0 together count for the acceptance. This is the lead's decision, by the maintainer's standing instruction to take the recommended option.

The status stays **partial** by the registered rule, for G1 alone: still water between planes turned by 30 degrees keeps `2.4e-5 sqrt(g L)` against `1e-8` with one outer iteration; two outer iterations or a reference point on the surface meet the limit.

The note for the roadmap, in place of the one above:

> ADR 1538, 2026-12-26, partial by its own rule (row G1), every clause of the acceptance met: a VOF case takes velocity = "symmetry". The planes are closed at any angle, and curvature and the transposed viscous stress take the mirror image there, which the library did not do (opt-in symmetry_mirror, library defaults unchanged). The wedge venturi of ADR 1482 from a case equals the library run bit for bit, both with closed planes and with ADR 1482's settings. Half a rising bubble equals the whole to 7e-13, in 3-D to 4e-10, at a plane turned by 30 degrees to 4e-13. Refused beside symmetry: component_diagonal = "averaged" and a fixed pressure on the patch. Missed: still water between oblique planes keeps 2.4e-5 sqrt(g L) with piso; two outer iterations or a reference point on the surface remove it.

## Addendum 4 (2026-12-26): one more place that expects the refusal

The registration named three existing lines that expect a VOF case to refuse `velocity = "symmetry"`. There is a fourth: `k3_where_the_key_does_not_act` in `symmetry_sink_f1223.rs` tries four conditions in a VOF case and expects each to be refused, and `symmetry` is the first. The pull request's own checks found it (shard 2 of the test list, the only failure of that shard). The edit of that line is the maintainer's to decide and is not in this addendum's commit.

The search was repeated over the tests, mutation patches and stored cases of all crates, the Python and script folders and the Studio specs, as they stand on main today, for files that name both two-phase flow and symmetry. No fifth place was found.

That line stood for a statement about `solver.component_diagonal`: the key does not act in a VOF case. For a VOF case with a symmetry patch nothing tested it once the case was allowed. A new row in `vof_symmetry_f1414.rs`, registered here before its first run:

| Row | Case | Required |
| --- | --- | --- |
| K3 | the VOF case of that test, 10 by 20 cells, with `xmin` a symmetry patch | after 5 steps `u`, `p` and `alpha` have equal bits with `solver.component_diagonal` `"averaged"` and `"corrected"`; no SV305 from `validate_case` or at the start of a run; something moves |

By the code the key is not read there: the VOF solver takes `multiphase.component_diagonal`, and `symmetry_sink` returns nothing for its engine. `multiphase.component_diagonal = "averaged"` is another key and stays refused beside a symmetry patch (D3, row L).

If K3 fails, the key acts and the case needs a warning or a refusal; the limit is not changed.

The maintainer allowed the edit of `k3_where_the_key_does_not_act` on 2026-12-26 at 23:34 UTC: its loop starts at the second condition, and the other three are still refused.
