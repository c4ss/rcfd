# ADR 1386: F-738 registration: the corrected component diagonal as the default

Status: **REGISTERED 2026-12-23, written before any code of F-738 and before any run of its checks.** Before this text code, tests and records were read and nothing was built or run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f738-corrected-diagonal.md` ([the brief](briefs/f738-corrected-diagonal.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f738-corrected-diagonal` at
a018fda6e. Scratch folder `E:/projects/cfd/w49i-work/f738-scratch` (S below).

Size (agent): partial; 1; 0; 1; 160000

## The two decisions of the maintainer

- **2026-11-17**, on this item: "F-738: flip to corrected diagonal, guarded (option c of ADR 0650 Q1); re-register packed_bed, hashes, goldens; rerun the 11 tests + the un-run t3d test. Approved."
- **2026-11-18**, one day later, on other default changes (F-775, F-694, F-364, F-365 and others; for example [ADR 0254](0254-f355-registration-immersed-second-order-forcing-in-transient-piso.md)): "The default change is not approved now: it moves existing flow results, and it waits until the fan path needs it."

F-738 is not named in the second, so its approval was never withdrawn. The lead does not treat it as sure and asks again. Therefore **this branch does not change the default**. The flip and every re-recorded value are patches in S, applied only on a hosted branch that is named a measurement.

## Acceptance, by clause

| Clause | Text, shortened | Here |
| --- | --- | --- |
| a | the decision on ADR 0650 Q1 is applied | not on this branch: patch `flip.patch` in S |
| b | the transient split is guarded to cells whose component diagonals differ, so that symmetry-free 3-D transient results stay bit-identical | committed: D1, checks G1 to G5 |
| c | packed_bed, hash tables and goldens re-registered with approval | patch `records.patch` in S |
| d | the 11 tests of ADR 0650 B3 and the t3d test are rerun with their limits | hosted runs: E1, E3 |

## Why

The averaged diagonal gives the flow along a symmetry-type plane a sink `(a_P - a_t) u_t`. Known sizes: bulk velocity -73 % in an SST half channel and u_max 12.75 for 50 in a laminar one ([component-diagonal-default.md](../component-diagonal-default.md)); 20 % in velocity and 34 % in pressure on a sliding block, and first order in time where second is documented (F-1313, ADR 1382, quoted from the lead's brief). A case file does not say so.

## Design

**D1, the guard (committed).** In `PimpleSolver`'s corrector and in `lag_map`, `(a_P - a_k) u_k` is added only in cells where the diagonals of the active components are not all bit-equal, as `simple.rs` and `varden.rs` do. Elsewhere `HbyA = H/a_P`, the expression of `averaged`. It is right because a component's diagonal gets the same terms in the same order for every component except the boundary coefficient of a condition that acts on one component. In other cells the split is a rounding error `(a_P - a_k) u_k` of the mean of equal numbers. **It does change the last bits of a case that writes `corrected` in cells away from such planes.** So a recorded bit pattern of such a case can move: G6 looks for them.

**D2, library defaults stay.** `SimpleSolver::new`, `PimpleSettings`, `VdSettings` keep `false`; the case key hands its value over. A library caller chooses, its tests pin the averaged numbers, and no case goes through a library default: `sim.rs`, `vd.rs` set the field always. `design/adjoint.rs` builds its own `SimpleSettings`: it is a two-dimensional duct with walls; to be checked for symmetry planes (E4).

**D3, where `corrected` is refused today.** Three places, one more than the brief names. The rule: none of them may refuse a case that ran yesterday, and none may drop the correction in silence. So each gets support.

| Place | Why refused | Is the refusal needed | Decision |
| --- | --- | --- | --- |
| consistent correctors, `sim.rs`, ADR 0223 E5 | the pair was not derived when the key was wired | no. [ADR 0258](0258-f322-registration-consistent-correctors-one-settings-value-and-extended-combinations.md) X2: the compensation cancels at `p = p*` whatever `HbyA` is, so the pair needs no term; periodic faces the same (ADR 0360). A moving mesh adds the mesh flux and the wall flux to `phiHbyA`, both free of `a_k`, so X2's argument holds there too. It was never tried | library opt-in `consistent_moving_component_diagonal` accepts the pair on a moving mesh (committed, check C1). The case key's refusal goes with the flip: an existing test asserts it |
| mesh adaptation, `sim/adapt.rs`, ADR 0262 | the loop builds a fresh `SimpleSolver` per mesh, and the correction was a field of the solver, not of its settings, so it would have been lost | no, once it is carried | `SimpleSettings::component_diagonal`, taken over by `SimpleSolver::new` (committed, check A1). The refusal, its row in `feature_registry.json` and that row's test go with the flip |
| overset, `rcfd-fv/src/overset.rs`, ADR 0219 S2 | its own corrector loop has no split | no; a `box_2d` background can have symmetry planes | the split with the guard in the loop and in its lag estimate (committed, checks O1, O2) |

**D4, an old and a new run never look identical.** The settings tree holds every default as data.

- *Settings hash and study fingerprint*: they contain the key's value. A file without the key gets another hash after the flip, a study made before refuses with "the base case changed" and its stored evaluations are not reused. A file that writes `averaged` has the hash it had. Nothing to build; checked by H1.
- *Saved cases*: `Case::save` and the container write every value, so a case the tool wrote says `averaged` and keeps its results. Only hand-written files without the key change.
- *Runs of a project*: `run.json` holds the hash of the case **text** and `rcfd <version>`. Both can be equal before and after, and a design study adopts a run by exactly these (ADR 0201 S1). This is a gap. **Built:** `rcfd_project::records::NUMERIC_DEFAULTS`, a counter of changes of default numerics, 0 today. When it is above 0 a new run records `settings.numeric_defaults`; a study adopts a run only if the recorded value (absent = 0) is the present one. The flip sets it to 1. With 0 no byte changes.
- *Restart files*: they hold no numerics. **Built:** `meta.component_diagonal`; the report of `restart_from` gets the field `component_diagonal` with both values when the file's value differs from the run's or is absent and the run has `corrected`. No refusal: a steady restart converges to the solution of its own setting, and a transient one continues with the new setting from the old state, which the report says.

**D5, the lag estimate** uses the frozen matrices with the same split, so it follows the step. With `corrected` it can choose another number of correctors in a case with symmetry planes; nothing else.

**D6, generators and recipes.** No template, example project, tutorial or Python recipe writes a symmetry-type condition (read by search). Shipped files that do: `cases/packed_bed/packed_bed.toml` and `bench/speed/c11_sliding_annulus.toml`.

**A risk, by hand.** In a corrector the component with the large diagonal takes `u <- (H + (a_P - a_n) u)/a_P`. An error of `u_n` is multiplied by `(a_P - a_n)/a_P`, between 0 and **-2** in three dimensions and between 0 and -1 in two. The predictor starts each step at the fixed point, so what is multiplied is the splitting error only, and the next predictor divides it by `a_n dt/V`. With 2 correctors that is at most 4, with 10 it is 1000. G4 measures it on a thin layer.

## Predictions

| What | Prediction | Size |
| --- | --- | --- |
| `baseline_hashes` | the row `packed_bed` alone, (60, 19e53df373637262) to (16, fb46cdfee5d0d781) as in ADR 0650 B1 | u_y 8e-7 to 0; 16 iterations for a stall |
| shipped cases | `packed_bed` and the bench case `c11_sliding_annulus` | c11: up to tens of percent near the planes |
| settings hashes | every case without the key; about 30 to 60 test files hold such a hash or a golden | text only, no flow result |
| tests of ADR 0650 B3 | 9 of the 11 move. c1 and c4 of `consistent_correctors_case_f301` pass, as the refusal is gone | c2 of that file fails instead, on its arm "component diagonal" |
| tests added since | `feature_registry_f1111` (row `am_component_diagonal`); some of the about 45 sliding files of F-1313 with recorded numbers | up to tens of percent |
| `transient_sources` t3d | passes, bit-identical: no symmetry-type condition is expected there | 0 |
| 3-D transient cases without such planes | bit-identical, against 1e-15 in ADR 0650 B2c | 0 |

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1 | b | 3-D box with walls, moving lid, `corrected` against `averaged`, 20 steps: piso Euler, piso BDF2, pimple with 3 relaxed outer iterations; every bit of u, p, phi | equal | tolerances.md, bit identity | equal | exact | unchanged default output |
| G2 | b | G1 on a moving mesh (`step_ale`, the box stretched in x) | equal | as G1 | equal | exact | unchanged default output |
| G3 | b | transient plug beside a symmetry plane, 40 steps, `corrected` | `<= 1e-10` | ADR 0074 A9 | 2e-16 | 5e5 | code verification |
| G3n | b | G3 with `averaged` (negative control) | `>= 0.1` | ADR 0074 (0.79), less a factor of 8 | 0.79 | 8 | code verification |
| G4 | b | one layer of cells between symmetry planes, `4 nu dt/lz^2` = 1, 10, 30, 1e4, uniform in-plane flow with a 1e-3 disturbance of u_z in alternate cells, 2 and 10 correctors, 50 steps: largest velocity component along z at the end, over that at the start | `<= 1` | the disturbance has no source; growth is instability | `<= 1e-10` | 1e10 | code verification |
| G5 | b | pressure-lag estimate of G1's case, `corrected` against `averaged` | equal bits | as G1 | equal | exact | unchanged default output |
| G6 | b | the full gate with D1 to D4 and the default unchanged: failures the base gate does not have | 0 | rule 3 | 0 to 3 (recorded bits of cases that write `corrected`) | none | unchanged default output |
| H | b | exact solutions through a case file that writes `corrected`: laminar half channel, wall shear and u_max against the discrete solution | relative `<= 1e-6` | tolerances.md, closed form | 1e-9 | 1e3 | code verification |
| H1 | c | two cases without and with `averaged` written: equal bits of u, p after 20 iterations and equal hash; with `corrected` another hash | exact | tolerances.md, bit identity | equal | exact | unchanged default output |
| C1 | a | consistent correctors with `corrected` on a moving mesh, from a steady state of the default correctors, against the default correctors: velocity | `<= 1e-10` U0 | ADR 0258 S1D | 4e-12 | 25 | code verification |
| C2 | a | the same pair without the opt-in | refused, as today | ADR 0258 V2 | refused | exact | unchanged default output |
| A1 | a | adaptive steady run of a half channel, `SimpleSettings::component_diagonal`, two cycles: x-velocity against the same solver run on the final mesh with the solver's own flag | `<= 1e-8` relative | tolerances.md, two routes | 1e-10 | 100 | code verification |
| A2 | b | adaptive cavity with walls, on against off | equal bits | as G1 | equal | exact | unchanged default output |
| O1 | a | overset: plug between symmetry planes on the background, component at the flow's speed, `corrected`, 20 steps | `<= 1e-10` | ADR 0074 A9 | 1e-13 | 1e3 | code verification |
| O2 | b | overset with walls only, on against off, with the lag estimate | equal bits | as G1 | equal | exact | unchanged default output |
| R1 | c | restart report: file without the meta key, with `averaged`, with `corrected`, into runs of both values | the field is there in exactly the cases of D4 | D4 | yes | exact | code verification |
| R2 | c | with a counter of 1 a study does not adopt a run without it, and adopts one with it | yes | D4 | yes | exact | code verification |
| E1 | c, d | hosted gate with the flip: every test whose outcome differs from the base gate, with its reason and size | complete list | acceptance | about 60 | none | unchanged default output |
| E2 | c | `baseline_hashes` in E1: rows that move | `packed_bed` alone | the decision of 2026-11-17 | 1 | exact | unchanged default output |
| E3 | d | t3d of `transient_sources` with the flip, its own limits | passes | acceptance | passes | none | unchanged default output |
| E4 | a | places that build a segregated solver outside the case key, by reading | listed | D2 | 3 | none | unchanged default output |

A half channel or plug through the **default** itself is a check of the flip: test file in `flip.patch`, same limits as H and G3.

**Mutations**, each committed as a patch beside its test: M1 the guard removed in the step (G1); M2 the guard inverted, the split only where the diagonals agree (G3); M3 `SimpleSolver::new` ignores the setting (A1); M4 the split left out of the overset loop (O1); M5 the study ignores the counter (R2).

## Order of work

1. Library and tests on the branch, `cargo check` only on this machine until the lead gives room.
2. Hosted gate of the branch as it is (G6).
3. S: `flip.patch` (schema default, the two refusals, registry row, counter), then a hosted gate on `gate/f738-<date>-measurement` (E1 to E3). `records.patch` holds what the decision of 2026-11-17 names; `outside.patch` holds every other edit, for the maintainer.
4. Docs that are true with the default unchanged are committed; the users' passage of the flip is in S.

## Decision rule

**done** only if the maintainer confirms the flip and it is merged. **partial** if every check of b is met, E1 to E3 are reported and the patches are ready: this is what this registration expects. **todo** if G1, G3 or G4 is missed, as the flip would then not be safe to propose.

## Not covered

VOF (its own key, corrected since ADR 0114), the coupled and the density-based solver, the fractional step (no component mean), how well the consistent correctors damp per component with unequal diagonals, user files outside the repository, tests marked ignored.

## Open questions for the maintainer

1. The default, asked by the lead with the result of E1. Options: (a) flip with this guard and support; (b) keep `averaged` and rely on the warning SV305 of F-1223. My recommendation before the run: (a).

## Amendment 1 (2026-12-23, after the first run of the new tests, before any run of O1b)

The first run of the new tests (run 51252196576 at f7dea9b3c) met every row it holds except O1 and R2.

* **O1 is missed**: 3.0e-3 against `<= 1e-10` (averaged: 0.41). A diagnosis run (51253920863) shows that the set-up is not a plug. The same case with `fixed` sides, where the key changes no digit, is 2.9e-3 off the uniform flow with either value, in a cell next to the component's cylinder wall. The registration assumed an exact solution there. The limit stays; the test stays as `o1_overset_plug_between_symmetry_planes_known_miss`, ignored. Why an O-grid cylinder that moves with the flow disturbs it is not examined here; it does not depend on this item.
* **O1b** (new, row a): the uniform flow of ADR 0219 U, whose component has no wall, with `u = (1, 0, 0)`, the component moving at `(1, 0)` and turning at 1 rad/s, `ymin` and `ymax` `Symmetry`, `corrected`, 20 steps of 0.01, over the cells that are not holes: largest velocity deviation `<= 1e-10`, ADR 0219 U1's limit. Control: `averaged` above 1e-4. Prediction: 1e-13. Mutation M4 is caught by O1b instead of O1.
* **R2**'s test wrote a `status.json` without the required fields `step` and `time`, so no run was read. The file is completed; the check and its limit are unchanged. The diagnosis run met it.
