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

## Addendum 1 (2026-12-23): the results

**With the key a symmetry or slip plane is closed at any angle in every solver that takes one, except that relaxed `pimple` keeps a dependence on the angle of about 1e-5.** The default stays open and keeps every bit.

Hosted run 51305583207: tests on `windows-latest`, shipped cases on `ubuntu-24.04`, at commit 089a7f175. Later commits change the page, and put one source line back that the mutation patch of ADR 1194 needs, with the same meaning. After that, run again on Windows: both test files of this item, `baseline_hashes`, `steep_faces_f1316`, `oblique_symmetry_pressure_f127`, `wedge_diagnosis_f127`, `w34c_symmetry`, `docs_site` and the first two mutations: same results, and the K1 hashes are the same bits. The suites as a whole were not run again.

| Row | Limit | Measured | Met |
|---|---|---|---|
| Z1 flux through the plane | `<= 1e-14` | at most 2.6e-16, all arms, angles, C3 and R | yes |
| Z2 balance over all patches | `<= 1e-9` | at most 6.2e-15 | yes |
| Z3 key open, 45 degrees | `>= 1e-3` | 3.75 % of the flow is lost | yes |
| T1 `simplec`, `simple`, `piso`, variable density, k-epsilon, SST, energy, scalar, `shear`, `partial_slip` | `<= 1e-7` | at most 1.0e-11 | yes |
| T1 `pimple`, `alpha_u` 0.9 | `<= 1e-7` | 1.5e-5, 2.1e-5, 6.1e-6 at 30, 45, 77 degrees | **no** |
| T2 3-D, three solvers | `<= 1e-7` | at most 8.5e-11 | yes |
| T3 `averaged` at 0, 30, 45 degrees | falls; `<= 1e-7` | 0.169, 0.054, 1.3e-13 | yes |
| T4 after 0.25 s, `dt` 0.05 and 0.025 | printed | `piso` 3.2e-2, 1.6e-2; `pimple` 1.1e-4, 7.9e-5 | - |
| W1 wedge of 2 degrees at 0.1 | finite | finite, speed 1.4 | yes |
| K1, K3 default and aligned planes | equal bits | equal; key not in hash and text; result files equal to the base binary | yes |
| K2 27 case files, at most 300 steps each | equal | every file equal | yes |
| P1 `coupled` | refused by name | as said | yes |
| S1, S2 SV308 | as said | as said; silent on all tracked cases | yes |
| X suites | 0 failed | 4953 passed (`rcfd-api` 2708, `rcfd-fv` 1369, `rcfd-cli`, `rcfd-mcp`, `rcfd-workspace` and `rcfd-runner` 876), 1 failed in `rcfd-api` | **no** |
| M flipped default | complete list | below | yes |

**Mutations**: flag ignored: 14 tests fail; slip kinds left out: 3; rule silent: 1; default closed: 4. All caught.

### What is missed

**T1, `pimple`.** The flux of a relaxed outer iteration depends on `alpha_u` even when converged (F-885, ADR 0811), and the lagged cross terms of a tilted plane make that depend on the angle. Shown by two comparisons that were not registered: with `alpha_u = alpha_p = 1` the difference is 8e-14, with the library option `alpha_free_face_flux` 4e-13; more outer iterations do not help. The plane itself is closed. The registered test is kept, ignored, with its limit.

**X, `rotor_walls_f1250`, `w1_w3_the_values_of_rotor_walls_are_no_patches`.** It records a digest of the warnings of ten cases. The "named pair, turned" stands at 30 degrees, its end planes are open, and SV308 says so. Two digests go from `0x09612b07b5ecb5a5` (no warning) to `0x9acf8bb801eb5fac`. No flow moves. Not edited; the choices:

1. The turned case gets `oblique_symmetry = "closed"` (`held-1-rotor_walls_f1250.patch`, one line). Tried: all ten digests are as recorded. **Recommended**: the case does have open planes.
2. SV308 is left out of what the test compares.
3. The default becomes `"closed"`: the test passes untouched.

### Corrections to the registration

* D1 says the key holds for VOF. A case with `multiphase.enabled` takes no symmetry or slip patch at all, so there is nothing for it to act on. The library setting of ADR 1194 is untouched.
* The registration left the height of R open. At 0.1, `simplec` ran away, and does so with a plain wall outside as well, so the key is not the cause; at 1 it converges. The test uses 1. A follow-up is proposed.
* W1 asks for "finite", which is too weak: at diffusion numbers 10 and 1000 the wedge stays finite but reaches speeds of 7e8 and 1e7. It runs away, with the key open too (3e8, 6e4). The key does not cure thin wedges.
* The energy arm cannot meet its stop test at 1e-11, its residual stands on round-off. It is taken as steady when a step moves T by less than 1e-10 K.
* K2 was run for at most 300 steps a case.

### Who was hit, and since when

Since the first commit, f71f6e2cb (2026-10-13), for `symmetry`; e75d64707 of the same day widened the test for "along an axis" from exact zero to 1e-12. Slip walls since they exist, 606cfec24 (2026-10-15).

By reading, all callers of `pressure_bc`: `simple`, `simplec`, `piso`, `pimple`, the fractional step, moving and sliding meshes, the face-consistent and the immersed start, overset, the mixing plane, and the report of open boundaries. Not run with the key: overset, immersed start, fractional step, mixing plane.

| Boundary | Hit |
|---|---|
| `symmetry` | yes; not in variable density, which closes it itself (ADR 0005) |
| `shear`, `partial_slip`, `marangoni` | yes, variable density too |
| walls, inlets with a given velocity | no, their coefficient is zero at any angle |
| sector planes | periodic pairs are coupled and not touched; a sector cut with `symmetry` is hit |
| `freestream`, `directed`, `zero_gradient` | open by intent |
| moving and sliding meshes | yes, and a plane can become oblique **during** a run |
| density-based solver, VOF cases | no |

**Shipped cases: none**, so no shipped result is wrong. Tests with such a plane, from the record of the flipped run; the flow through the plane is over largest speed times area:

| Test | Plane | Flow through it, open | What moves with `closed` |
|---|---|---|---|
| `sliding_turned_axis_f1209` | `zmin`, `zmax` at 30 degrees | up to 4.9e-3 in and out, net 1e-16 | S1 differences 2.323e-11 to 2.290e-11 and 9.77e-14 to 9.81e-14; passes |
| `region_motion_f1070`, hinged plate | `ymax`, one face, turned up to 0.13 degrees by the motion | up to 1.7e-2 net | frequency ratio 1.000403 to 1.001204, H1 4.0e-4 to 1.2e-3 (limit 2e-2); passes |
| `rotor_walls_f1250` | as the first | not run, only checked | the two digests above |
| `motion_diagnostics_f1077` | `inner`, a curved patch | nothing moves in it | nothing |
| `variable_density`, `real_gas`, `postprocessing` | nozzle walls at 4.4 degrees | closed already | nothing |

In `rcfd-fv` the wedges of F-127 have such planes on purpose (`cavitation_venturi_sheet_f127` by reading; `oblique_symmetry_pressure_f127`, `per_component_rau_f127`, `wedge_diagnosis_f127`, `wedge_thin_angle_f127`), and so have the nozzles of the variable-density solver, which are closed already. They set the library, not the key.

### The list for the maintainer

If `"closed"` becomes the default (`flip.patch`):

* Shipped cases: none moves. `baseline_hashes`: none moves.
* Existing tests that fail: none in `rcfd-api` (2705 passed). None in `rcfd-cli`, `rcfd-mcp`, `rcfd-workspace`, `rcfd-runner`, `rcfd-post` (1277 passed). `rcfd-fv` does not read the schema.
* The library field `VectorField::oblique_closed` need not change with the key. Tried all the same (`gate/fliplib.patch`), three existing tests of `rcfd-fv` that state that default fail: `k0_option_off_reproduces_adr_1193_k` (open faces 320, 0, 320, 171, 6900, 6900 become 0), `nc_qr_option_off_diverges` (stays finite), `w0_reproduces_adr_1192_v1` (1.128e-2, 5.343e-2 become 7.743e-3, 1.874e-2). Recommended: leave the library as it is.
* `rotor_walls_f1250` passes again without an edit.
* New tests of this item that state the old default and are turned round: K1, Z3, P1, S1.
* Users: every case with an oblique plane gives another result. **Its case hash stays the same**, because the default is left out of the hash. The counter `NUMERIC_DEFAULTS` of ADR 1386 is made for this.

Recommended: yes. Not taken by standing instruction, since the lead reserves it for the maintainer. Patches, outside the branch, in `E:/projects/cfd/w49i-work/f1333-oblique-symmetry-closed-scratch`: `gate/flip.patch`, `held-1-rotor_walls_f1250.patch`.

### Should a run report flow through a closed boundary?

Yes, at the end of a run, not in `rcfd check`: SV308 says there what can be known. The hinged plate shows the need: its plane is aligned at the start and leaks later. One pass over the boundary faces at the end; the work is the swept flux of moving walls, one warning in the status stream and the goldens that list warnings. About 120000 tokens. Proposed below, not built.

**Additive golden edits**: one row and the counts in `apps/studio-web/capabilities/inventory.json` (1056 to 1057 keys) and `docs/studio-coverage.md`.

Size (actual): partial; 0 further registrations; 0; 1; 330000

**Decision: partial** by the registered rule: T1 is missed in one solver, and X has one failure. Nothing recorded is changed. The rule says that nothing is merged if X moves a recorded value: the merge waits for the answer on `rotor_walls_f1250`.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1406, 2026-12-23, partial. solver.oblique_symmetry = "closed" closes symmetry and slip planes at any angle in simple, simplec, piso, pimple and variable density, with k-epsilon, SST, energy and scalars, in 2-D, 3-D and on a curved patch: flux through the plane at most 3e-16, turned and aligned runs equal to 1e-10. The default stays "open" and keeps every bit; coupled refuses by name. The warning SV308 names every open plane before a run. No shipped case has one; the fault is as old as the first commit. With the default flipped no existing test fails. Relaxed pimple misses T1 (2.1e-5 against 1e-7). Open to the maintainer: make "closed" the default (recommended).

Gap:

> T1 is missed by pimple with alpha_u below 1: turned and aligned differ by up to 2.1e-5 (limit 1e-7), because the flux of a relaxed outer iteration depends on alpha_u (F-885). One existing test, rotor_walls_f1250 w1_w3, fails because SV308 rightly warns on its turned pair; the one-line edit is held for the maintainer.

Follow-up `oblique-symmetry-default`, "oblique_symmetry = "closed" becomes the default", deps F-1333:

> Only after the maintainer's yes. flip.patch of ADR 1406 is applied; the four tests of oblique_symmetry_f1333 that state the old default are turned round; no other test, golden or hash moves, which ADR 1406 measured and which is measured again on the merged tree. The case hash does not change with the flip although the result of a case with an oblique plane does: the counter NUMERIC_DEFAULTS of ADR 1386 is raised if it is merged by then. The page of the key says so.

Follow-up `closed-boundary-flow-report`, "The end of a run reports flow through a closed boundary", deps F-1333:

> At the end of a run, and in run.headless, a warning names each wall, symmetry or slip patch whose flux, less the flux swept by a moving wall, exceeds 1e-9 of the flow through the domain, with the amount. It is silent on every shipped case. It catches a plane that a motion turns after the start, which SV308 does not see, shown on the hinged plate of region_motion_f1070 with the key open. The exit code does not change. Cost: one pass over the boundary faces per run, and one new warning in the status stream; goldens that list warnings are named before the edit.

Follow-up `simplec-thin-symmetry-layer`, "simplec in a thin layer between two symmetry planes", deps F-1331:

> Measured in ADR 1406: an annulus one cell and 0.1 high between two aligned symmetry planes runs away in simplec with component_diagonal corrected, also with a plain wall outside and no oblique plane; 1 high it converges in 125 iterations, and piso runs in both. The cause is found by a registered comparison, with the ratio of the component diagonals as first candidate; then a cure behind a key, or a set-up rule that names the layer. Defaults keep their bits.

Follow-up `alpha-free-flux-case-key`, "pimple's flux free of alpha_u as a case key", deps F-885, F-1333:

> The library option alpha_free_face_flux of ADR 0811 gets a case key, default off and out of the hash. With it the channel of ADR 1406 turned by 30, 45 and 77 degrees equals the aligned one within 1e-7 in pimple with alpha_u 0.9; ADR 1406 measured 4e-13 at 30 degrees through the library. t1_pimple_known_miss then has a passing counterpart.

## Addendum 2 (2026-12-27): brought onto today's main

The branch waited since 2026-12-23. It is merged with the main of 2026-12-27 and with the change of defaults of F-1428 ([ADR 1565](1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md), addenda 2 and 3). **Compiled, not run: no test of this item has run on the merged code.** The numbers above are those of 2026-12-23.

**SV308 and SV316 are two warnings.** SV316 ([ADR 1597](1597-f1460-registration-wrong-set-ups-that-the-engine-must-name.md)) came to main in between:

| | SV316 | SV308 |
|---|---|---|
| Fault | the force of the plane is one iterate behind | the plane is open, fluid passes it |
| Solvers | `piso`, `pimple`, where `symmetry_coupling = "implicit"` is available | every one that leaves the plane open, steady ones included |
| Remedy | `symmetry_coupling = "implicit"`, which closes the plane too ([ADR 1573](1573-f1249-registration-symmetry-planes-that-do-not-depend-on-the-orientation.md)) | `oblique_symmetry = "closed"` |

Both stay. A plane gets one of them, as ADR 1573 proposed: SV308 leaves out a plane that SV316 names, and SV316 now adds that fluid can pass it, unless `closed` is set. SV308 is also silent with `symmetry_coupling = "implicit"`, which closes the plane.

**Departure from row S1**, decided before any run: for `piso` with today's default diagonal the row asked for SV308; the test now asks for SV316 without SV308, and for SV308 with `averaged`, where the remedy of SV316 is refused.

**`rotor_walls_f1250` needs no edit any more.** Its turned pair runs `piso`, so SV316 names the planes, and the test leaves SV316 out by its approved line. By reading; the held patch is dropped.

**VOF.** Since [ADR 1538](1538-f1414-registration-symmetry-patches-in-a-vof-case.md) a VOF case takes `symmetry` planes and closes them at any angle by a switch of its own. The key does not act there, and SV308 is silent. So the controls of `vof_symmetry_f1414`, which set that switch back, still see an open plane if the default changes.

**The averaged diagonal** is written out in row T3's test, since `corrected` has become the default (ADR 1386).
