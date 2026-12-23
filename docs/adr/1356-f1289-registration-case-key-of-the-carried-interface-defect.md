# ADR 1356: F-1289 registration: `[mesh.sliding] carry_interface_defect`, the case key of the carried interface defect, and its accuracy

Status: **REGISTERED 2026-12-22, written before any code of F-1289 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1289-carry-defect-key.md) (`docs/adr/briefs/f1289-carry-defect-key.md`) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1289-carry-defect-key` at be2bcb4f1, scratch folder `E:/projects/cfd/w49i-work/f1289-scratch`.

Size (agent): done; 0; 2; 0; 200000

## The acceptance, by clause

(a) An optional key of `[mesh.sliding]`, absent by default, switches on the opt-in of [ADR 1340](1340-f1258-registration-interface-defect-carried-over-a-turning-step.md); (b) a case with it gives the bits of the library run with
`set_sliding_carry_interface_defect(true)` on the annulus and the sector, alone and beside `keep_interface_flux`; (c) what ADR 1340 refuses gives located errors; (d) a case without the key keeps its bits and its schema output apart from the
additive row; (e) on a turning run with a finer or exact reference the error in velocity and pressure with the option is measured against that without it, at three time steps at least, on both pairs, and the user page states the result, also
when the option does not help; (f), the lead's clause: the carried defect together with `solver.periodic_partner = "implicit"` is checked against the full ring or refused by name at the key.

## What was read

ADRs 1340, 1327 and [1342](1342-f1283-registration-the-kept-interface-flux-with-the-implicit-periodic-partner.md); `sim/sliding.rs`, `SlidingJoin::step_data`, `sliding_defect.rs`, `features.rs`, the registry; the tests of F-1257, F-1258, F-1283. Nothing was built or run.

## Design

**D1. The key is the switch**, as in ADR 1327: `carry_interface_defect`, a boolean, default false, left out of the case hash and of the written case at its default. `new_sliding` calls `set_sliding_carry_interface_defect(true)` after the switch of
`keep_interface_flux`. Nothing in rcfd-fv or rcfd-turb changes.

**D2. The static check** refuses at the key, before any mesh:

| ADR 1340 refuses | In a case |
| --- | --- |
| the planar slider | `[mesh.sliding]` on `box_2d` |
| deforming rotor walls | `[dynamic_mesh.wall_displacement]` |
| the step-consistent Rhie-Chow form | `solver.rhie_chow.step_consistent = true` |
| the fractional step | `solver.time_advance = "fractional_step"` |
| `coupled_ddt_correction` | no case key sets it |

The run with deforming walls is built on a path of its own that never reaches the switch, so there only the static check can refuse; without it the key would be ignored in silence.

**D3. The registry**: one condition `sl_carry_interface_defect` of the feature `sliding` in a list of its own, `conditions_f1289`.

**D4. With the implicit partner: allowed and checked** (clause f), not refused. From the code: the carried defect is an input of the step, the partner a part of its matrix; neither reads the other. But a wrap pair gets no old defect (ADR 1340 D3), while the ring has one on the
same face, so with the correction on (`ddt_correction`) sector and ring cannot agree to rounding, and the part of the interface in wrap pairs grows from nothing to all of it over one pitch. With the correction off the defect is not read at all. So the check has two parts:
a tight one that the carrying touches nothing else, and one with the settings of a case file that asks whether the sector with both keys is nearer to the ring than the sector without carrying. If that fails the combination is refused at the key by an amendment.

**D5. The accuracy reference has no interface.** The walls are at rest while the rotor's mesh turns, so the flow in the annulus does not depend on the rotor's angle. The reference is the same flow on one conformal block (`annulus_3d`), finer in space and time. It has no interface and no Rhie-Chow defect there, so it favours neither
run. Its cells of 0.5 degrees lie whole in the cells of both blocks (2.5 and 3 degrees) whenever the rotor has turned by whole rotor cells; there the reference is averaged by volume over each coarse cell. A cell average differs from a centre value by second order, the same for both runs. The full ring is the reference of
the sector too.

## Set-ups

**A**, accuracy: `r` 1 to 2, interface 1.5, walls at rest, `nu` 0.01, start from the stream function `c (r^2-1)^2 (4-r^2)^2 sin(m theta)`, `m` 3 and `c` 0.1 on the annulus, `m` 6 and `c` 0.05 on the 60 degree sector: no velocity at the walls, about 1 across the interface. Pair 144 x 8 / 120 x 8 (the sector a sixth of it),
rotor at 1 rad/s with walls at rest, `piso`, central convection, six non-orthogonal correctors, Euler and BDF2; `s` = 4, 8, 16 and 32 steps per rotor cell of 2.5 degrees (`dt` 0.0109 to 0.00136), six rotor cells. The rotor always turns, so `keep_interface_flux` has nothing to act on. On the sector a quarter of the interface is in wrap pairs at the end.
References: RF 720 x 64, BDF2, `pimple` with two outer iterations, 16 steps per rotor cell; RC the same with 720 x 32 and 8 steps.

Measure, for velocity and for pressure (its volume mean taken off): the root of the volume-weighted mean square of the difference over that of the reference; then the root mean square over the six times at which the rotor has turned by 1 to 6 cells.
`e0` is without the key, `e1` with it. **F**, beside it: the same measure against the frozen join (the case without `[mesh.sliding]`, same mesh and `dt`), which shows what the turning adds.

**W**, with the partner: T of ADR 1342 on the library pair (120 degree sector and ring, turning through a re-imaging, resting, turning again, one outer iteration), with the kept flux on in every run, laminar and SST, Euler and BDF2.
*tight*: `ddt_correction` off, `coupled_non_orth` on; *plain*: the settings of a case file.

**K**, bits: the cases of ADR 1327.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | a, b | the case with the key against the case without it and the setter called, 12 steps, both pairs, without and with `keep_interface_flux`: turning, Euler and BDF2; stopping and starting, Euler; laminar and SST; a solved motion explicit and sub-iterated; on the sector turning with the implicit partner: velocity, pressure, flux, points, face viscosity, k, omega, nu_t, the motion | equal bits after every step | acceptance; ADR 1327 K1 | equal | exact | code verification |
| K2 | b | negative control of K1: against the case without the key, velocity, pressure and flux differ | differ, each | ADR 1340 T | differ | exact | code verification (negative control) |
| R1 | c | each of the four settings of D2 with the key: the static check and `Simulation::new` give an error at the key that names it; without the key none there | refused | acceptance | refused | exact | code verification |
| R2 | c | the same four without the key, the setter called where the case is built: refused | refused | ADR 1340 E | refused | exact | code verification |
| R4 | c | the registry condition on every case of K1 and R1 fires exactly where the check refuses | agrees | ADR 1327 R4 | agrees | exact | code verification |
| B1 | d | the key written `false`: bits, case hash, written text and JSON of the case without it; written `true` it reads back | equal | acceptance | equal | exact | unchanged default output |
| B2 | d | unedited, 0 failed: the files of row B2 of ADR 1327, `sliding_keep_flux_case_f1257`, `sliding_defect_f1258`, `keep_flux_partner_f1283`, `sliding_deforming_case_f1044`, `inertia_inside_project_f1261` | 0 failed | rule 3 | 0 failed | exact | unchanged default output |
| S1 | d | the published case schema of base and head, by a script | one property more | acceptance | one | exact | unchanged default output |
| S2 | d | the search of ADR 1327 S2 repeated: those files, `--lib` of rcfd-api and rcfd-mcp, `docs_site`, the Studio unit tests | 0 failed | rule 7 | 0 failed | exact | unchanged default output |
| A0 | e | the reference judges: a third of the measure between RC and RF, for velocity and pressure, over the smallest `e0` or `e1` it judges | `<= 0.1` | second order: the error of RF is a third of its distance to RC | 0.05 | 2 | solution verification |
| AN | e | negative control: `e0` on the pair with half the cells each way (72 x 4 / 60 x 4, Euler and BDF2, `s` 32 per 2.5 degrees, the three times at which its rotor has turned by whole cells) over `e0` of the pair at the same times, velocity | `>= 2` | second order gives 4 | 3.5 | 1.7 | solution verification (negative control) |
| AT | e | negative control: the runs with and without the key differ, velocity and pressure, in the measure | `>= 1e-6` each | ADR 1340 T saw 1e-3 | 1e-3 | 1e3 | code verification (negative control) |
| A1 | e | `e0`, `e1` and `e1/e0` for velocity and pressure, both pairs, both schemes, four time steps (32 ratios); and the same for F | no limit: measured, and stated on the user page by the rule below | acceptance | near 1 against the reference | none | solution verification |
| W1 | f | tight, laminar, both schemes, every step: the sector with both against the ring with carrying, velocity over 2; and both runs have the bits of the runs without carrying | `<= 1e-8`; equal | ADR 1342 T1; D4 | 1e-12; equal | 1e4 | code verification |
| W2 | f | plain, laminar and SST, both schemes, every step: the sector with both against the ring with carrying: velocity, k, omega | `<= 2e-2` each | ADR 1342 T4 | 1e-3 | 20 | code verification |
| W3 | f | the velocity difference of W2 over that between the sector with the implicit partner but no carrying and the same ring | below 1, each | D4: carrying must bring the sector nearer to the ring | 0.6 | 1.6 | code verification |
| W4 | f | negative control: the difference of W2 with the lagged partner over that with the implicit one | above 1, each | ADR 1342 T5 (21 to 29) | 10 | 10 | code verification (negative control) |
| Q | | rustfmt, clippy of rcfd-api and rcfd-turb, `process_report.py --check` | clean; the last may name the two generated pages it names at the base | rules 7, 9 | clean | exact | code verification |

**The statement of A1**, fixed now, for each of velocity and pressure over its 16 ratios against the reference: *helps* when every ratio is at most 0.98; *makes it worse* when any is at least 1.02 and none is at most 0.98; *mixed* when there are ratios on both sides; otherwise *makes no difference that this mesh
can show*. The page gives the word and the range of the ratios, and the same for F. If A0 or AN misses there is no word, and the page says that it could not be judged.

K1 to B1 are in `crates/rcfd-api/tests/carry_defect_case_f1289.rs`, A in `carry_defect_accuracy_f1289.rs` beside it (ignored records, run by name), W in `crates/rcfd-turb/tests/sector_carry_partner_f1289.rs`.

### Mutations

- MC1 `new_sliding` does not call the switch: K1. Committed beside the case test.
- MC2 the check leaves out the deforming walls: R1, R4. MC3 the condition leaves out the step-consistent form: R4.
- MC4 the sector's carried defect is zero: W3. Committed beside the test of W.
- MC5 the key does not act (MC1) in the accuracy runs: AT. Committed beside that test.
- MC6 the sector's carried defect has the wrong sign: W3.

## Decision rule

**done** when every row with a limit is met in its one registered run, each mutation is caught and the page states the result of A1, whatever it is. An accuracy that does not improve is a result, not a miss. If W2 or W3 misses, the combination is refused at the key by an amendment and the item can still be done, as clause (f)
allows either. Any other missed row is recorded with its limit, becomes an ignored `*_known_miss` test, and the item is **partial**. No default changes in any case.

## Not covered

Accuracy over a whole turn, at high Reynolds number, with SST, or over a re-imaging step; other cell sizes and the order in space; a flow driven by the rotor's walls.

## Amendment 1 (2026-12-22, before any build or run): details of A fixed while its test was written

No limit changes.

- The references run without under-relaxation (`alpha_u = alpha_p = 1`): the `pimple` of the library takes 0.8 and 0.5, with which two outer iterations are not converged and would add an error of their own.
- Every run of A solves its linear systems to `1e-10` relative.
- Velocities are compared by their radial, circumferential and axial parts, so a sector cell that has turned past the stator's sector is compared at its own angle with the ring, and with the frozen sector at the angle one period back.

## Amendment 2 (2026-12-22, before any build or run): the lead's word on A0

If A0 misses, the reference is not good enough to judge by: the user page then says "not known" and no verdict is drawn from A1. The registration already gave no word in that case, nor when AN misses; the page's text is now fixed as "not known", and the test prints it in place of the verdict in both cases. No limit changes.

## Amendment 3 (2026-12-22, before any build or run of F-1289): a measurement that makes a miss of W3 likely

ADR 1350 (F-1284; branch `f1284-seam-velocity-excess`, a63f5b0ab, results committed 2026-12-22 19:06 UTC) was finished after this registration and before any run here. On a sector with the implicit partner it carried the interface defect in the sector and in the full ring. The excess of the sector over the ring
at its smallest step rose from 0.0932 to 0.2442, 2.6 times (laminar; with SST from 0.0941 to 0.2437), and from 0.0352 to 0.0866 at the step before. The wrap pairs still get no old defect (D4 here), while the ring now has one on the same faces.

So I now expect **W3 to miss**. My estimate of 0.6 was made without that measurement and stands above as it was written, and so does the limit. The two measures are not the same: the excess is the root mean square of the difference of the two runs' step differences over that of the ring's, against a ring that carries only when the sector does. W3 takes
the largest velocity difference, of the sector with carrying and of the sector without it, against the same ring that carries. The factor 2.6 is therefore no prediction of the ratio of W3.

The rule stands: if W2 or W3 misses, `carry_interface_defect` with `solver.periodic_partner = "implicit"` is refused by name at the key, by an amendment, with a test of the refusal. The opt-ins with which ADR 1350 makes the sector equal to the ring get their case key in F-1293, which registers that combination; nothing of it is done here. No check, limit or line of code changes.

## Amendment 4 (2026-12-23, after A stopped, before any number of A): the test's own check of the nesting was too tight

Every row but A is through. **A of the annulus stopped before it printed a number**: `averaged` checks that a cell of the pair begins at a cell of the reference, within `1e-6` of a reference cell, and one cell was off by `1.0e-3`.

**Cause**, from a diagnostic of the places alone, without any error of a field, on a temporary test file that is not committed: only the cells beside the interface are off, by at most `1.5e-3` of a reference cell (`5.6e-3` on the pair with half the cells); all others by at most `1.1e-13`. The join adds the nodes of the other side to the arc of such a cell, so its centroid is not
exactly at its middle angle. The cells nest as registered, and the rounding to the nearest reference cell picks the right ones. The match with the frozen join is within `1.8e-15` and stays as it is.

**Change**, in the test alone: the check allows `0.05` of a reference cell. It guards the bookkeeping and is no row. No set-up, measure, limit or rule of the statement changes. A then has its one registered run.

## Amendment 5 (2026-12-23, after the registered run of A): A0 missed on both pairs, the accuracy is not known

In the registered run of A (a254d7271) AN and AT were met on both pairs and **A0 missed on both**: the error of the reference is 0.268 (velocity) and 0.345 (pressure) of the smallest error it judges on the annulus, 0.207 and 0.212 on the sector, against 0.1. By the rule of the registration and of amendment 2 there is no word, and the user page says "not known". The limits stay; A0 becomes the ignored
`a0_the_reference_judges_known_miss`, and the two records keep AN, AT and the measured A1.

**Cause**, from a diagnostic outside the registered run, on a temporary test file that is not committed: the references of the annulus against each other alone, in the measure of A (velocity, pressure), none against a run of the pair.

| Changed | From, to | Velocity | Pressure |
| --- | --- | --- | --- |
| time | 8 to 16 steps, 64 cells across | 3.25e-2 | 7.19e-2 |
| time | 16 to 32 steps, 64 cells across | 1.63e-2 | 3.58e-2 |
| space | 32 to 64 cells across, 8 steps | 1.48e-2 | 3.24e-2 |
| space | 64 to 128 cells across, 8 steps | 4.21e-2 | 8.07e-2 |

The reference converges with the first order in time, not the second, and at a fixed step it changes more from 64 to 128 cells than from 32 to 64. The third of the distance that A0 takes for its error assumes the second order, so the true error of the reference is larger than A0 says: at 16 steps about the distance to 32 steps, 1.6e-2 in the velocity, more than half of what it was to judge.
A finer reference of the same kind does not mend this. That its two outer iterations of `pimple` do not converge would explain both, but it has not been tried.

Nothing of the key, its checks or the library changes.

## Addendum 1: results (2026-12-23)

The rows K, R, B, S, W ran once on e1d66b9da, A once on a254d7271 after amendment 4. The key and the library have not changed since e1d66b9da.

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| K1 the key against the library run | equal bits | equal in 12 steps of 36 set-ups, 5 to 10 quantities each | yes |
| K2 control: against no key | differ | velocity, pressure and flux differ in each | yes |
| R1, R2 the four refusals | refused | refused at the key, by name; the library's refusals as ADR 1340 E | yes |
| R4 the registry | agrees | agrees on 48 cases | yes |
| B1 the key at `false`; written `true` | equal | equal | yes |
| B2 the files of ADR 1327 and later | 0 failed | 108 passed, 0 failed, 19 ignored, none edited | yes |
| S1 the schema | one property more | one, `mesh.sliding.carry_interface_defect` | yes |
| S2 the files that read the schema or the registry | 0 failed | rcfd-api 757, rcfd-cli 37, rcfd-fv 20, rcfd-io 3, rcfd-mcp 283, `--lib` 187 passed, 0 failed; Studio unit tests 576 passed, 34 skipped, 0 failed | yes |
| W1 tight: velocity | `1e-8`; equal bits | 1.5e-13, 1.5e-13; equal | yes |
| W2 plain: velocity; k; omega | `2e-2` | `<= 6.2e-4`; `<= 1.9e-4`; `<= 1.3e-4` | yes |
| W3 with carrying over without it | below 1 | 0.794, 0.826, 0.808, 0.822 | yes |
| W4 control: the lagged partner | above 1 | 20.4 to 26.1 | yes |
| **A0** annulus: velocity; pressure | `0.1` | **0.268; 0.345** | **no** |
| **A0** sector: velocity; pressure | `0.1` | **0.207; 0.212** | **no** |
| AN annulus; sector (Euler, BDF2) | at least 2 | 2.52, 2.50; 3.16, 3.23 | yes |
| AT the key changes the run | at least `1e-6` | 9.2e-4 to 1.5e-2 | yes |
| Q | clean | rustfmt and clippy clean; `process_report.py --check` names the two pages of the base | yes |

**A1, the measured numbers. No verdict is drawn from them**, since A0 missed (amendment 5). They stand here so that they are not lost, each range over both schemes and four time steps:

| Ratio with over without the key | Against the reference | Against the frozen join (F) |
| --- | --- | --- |
| annulus, velocity | 1.0016 to 1.0020 | 0.834 to 0.996 |
| annulus, pressure | 0.991 to 0.999 | 0.709 to 0.991 |
| sector, velocity | 1.0007 to 1.0012 | 0.961 to 0.999 |
| sector, pressure | 0.880 to 1.000 | 0.776 to 1.002 |

F does not use the reference, but the frozen join is another discrete run and not the truth: being nearer to it is not being more accurate. AN is below the estimate of 3.5, as it would be with the error of the reference in both of its parts.

**W3 was met against my expectation of amendment 3.** The partner stays allowed beside the key.

**Mutations.** All six caught by the rows named for them: MC1 by K1, MC2 by R1 and R4, MC3 by R4, MC4 and MC6 by W3, MC5 by AT. Each control passed first in the same copy.

**The Studio's two generated files** were written by hand with the code; the generator, run with the built engine, gives the same bytes (1052 case keys, 1488 entries).

**Deviations.** S2 first had one failure, `structural_run_f990`, because the script had not built `rcfd-solid-run`; with the program built it passes, and it is counted above. The first start of A stopped at a check of the test itself, before any number (amendment 4). After amendment 5 the two records ran again for the control of MC5, with the same digits. The diagnostic runs of
amendments 4 and 5 were on temporary files that are not committed.

Clause by clause: (a) to (d) hold; (f) holds by the check against the ring. (e) is not fulfilled: the errors were measured at four time steps on both pairs and the page states the outcome, but the reference does not carry a judgement.

Size (actual): partial; 2; 1; 0; about 500000

Decision: **partial** by the registered rule: A0 missed on both pairs.

### For the lead: roadmap entries

> status: partial

> ADR 1356, 2026-12-23, partial by its own rule: [mesh.sliding] carry_interface_defect (a boolean, absent by default) switches on the carried Rhie-Chow defect of ADR 1340 from a case file. A case with it gives the bits of the library run with set_sliding_carry_interface_defect(true) on the annulus and the sector, alone and beside keep_interface_flux, laminar and SST, Euler and BDF2, with solved motions too. The planar slider, deforming rotor walls, the step-consistent Rhie-Chow form and the fractional step are refused at the key. A case without it keeps its bits, its hash and its schema apart from the new key. With solver.periodic_partner = "implicit" it is allowed: the sector stays within 6.2e-4 of the full ring (limit 2e-2) and is nearer to it than without the key (0.79 to 0.83 times). The accuracy of a turning run was measured with and without the key at four time steps on both pairs, but the reference was not good enough to judge it, and the user page says that it is not known.

> gap: Missed: A0, the error of the reference over the smallest error it judges: 0.27 and 0.35 on the annulus, 0.21 and 0.21 on the sector (velocity, pressure; limit 0.1). So whether the key makes a turning run more accurate is not known. The reference (pimple, two outer iterations) converges with the first order in time only, and changes more from 64 to 128 cells than from 32 to 64.

> Follow-up `carry-defect-accuracy-reference` (The accuracy of a turning run with the carried interface defect, against a reference that converges; after F-1289): Every limit not stated here is registered in the ADR before the run. A reference for check A of ADR 1356 that is shown to converge before any pair is compared with it: its own error, from three levels in time and three in space with the observed orders, is at most 0.1 of the smallest error it judges, for velocity and pressure, on the annulus and the sector. It is found first why the reference of ADR 1356 (one conformal block, pimple with two outer iterations and no under-relaxation) changes more from 64 to 128 cells than from 32 to 64 at a fixed step and converges only with the first order in time with BDF2; if that is a fault of the solver and not of the outer iterations, it becomes an item of its own. Then check A runs once with its set-ups, measure and rule of the statement unchanged, and the user page states the result, also when the option does not help.

## Addendum 2 (2026-12-23, from ADR 1382): check A compared runs that share a known fault

Every run of check A, the references and the pairs, has symmetry planes in z and the default `solver.component_diagonal = "averaged"`. That default brakes the flow in the plane at `4 nu / (3 dz^2)`, 1.33 per second here (ADR 0650, ADR 1382). On a block like the reference, with 144 cells around instead of 720, the velocity is off by 20 % and the pressure by 34 % at 32 steps per rotor cell, and this does not fall with the step.

- **What it explains**: the first order in time of the reference and its larger change from 64 to 128 cells (amendment 5). The guess there, that two outer iterations do not converge, is refuted.
- **What it means for A**: the numbers of A0, AN, AT and A1 stand as measured, but they belong to the braked flow. They say nothing on the accuracy for the real one. "Not known" stays the right word, and no statement is withdrawn.
- **What does not change**: K, R, B, S and W compare runs of the same settings with each other. F-1289 stays partial.

A runs again only in stage 2 of F-1313, with `"corrected"` in every run.

## Addendum 3 (2026-12-23): check A with the corrected diagonal

Stage 2 of F-1313 ran check A again with `solver.component_diagonal = "corrected"` in every run and a reference whose error is at most 0.006 of what it judges (ADR 1382, addendum 2). By the rule of the statement above the word is *makes no difference that this mesh can show* for velocity and pressure on both pairs. The pressure on the sector is the exception inside it: ratios 0.82 to 0.96 from 8 steps per rotor cell on, 0.99 to 1.00 at 4. The user page now says so in place of "not known". The averaged runs of this ADR stay unjudged, and `a0_the_reference_judges_known_miss` stays as it is.
