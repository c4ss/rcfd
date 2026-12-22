# ADR 1350: F-1284 registration: the velocity excess of a sector at the interface seam

Status: **REGISTERED 2026-12-22, written before any code of F-1284 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. The task came as a message of the lead with no brief file of its own; the item before it was issued by `docs/adr/briefs/f1282-sector-order-against-annulus.md`
([the brief](briefs/f1282-sector-order-against-annulus.md)). It follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1284-seam-velocity-excess` at ae5ed9a88 (36440867c with the branch of F-1258 merged in).
Scratch folder `E:/projects/cfd/w49i-work/f1284-scratch`.

Size (agent): done; 0; 0; 0; 350000

## The acceptance

On the order case of [ADR 1341](1341-f1282-registration-the-order-in-time-of-bdf2-on-a-sector-against-the-full-annulus.md) the velocity excess of the implicit run over the annulus, which grows from 0.035 to 0.093 as the steps shrink from 4q to q and is largest in the stator cells at the interface
seam, is (a) traced to a cause by switching each registered candidate alone, the missing non-orthogonal correction on coupled faces ([ADR 0667](0667-f744-registration-non-orthogonal-correction-on-coupled-faces.md)) being one of them. Done when (b) one change brings the excess at the smallest step to at most 0.035 with (c) defaults
bit-identical, or when (d) the cause is measured and recorded with the reason it stays.

## What was read

ADR 1341 and its test; ADR 0667 up to its mutations; of ADR 0661 the parts on its rule for a cause; ADR 1340. Code: `sliding_periodic.rs`, `motion_mesh.rs` (the join), `pimple/moving.rs`, `pimple/sliding_bdf2.rs`, and of `pimple.rs` the predictor, the correctors and the coupled `ddt` term. Nothing was built or run.

**What is known.** The excess `E` (rms of the difference of the two runs' step differences over the rms of the annulus's) is 0.035 for `4q - 2q` and 0.093 for `2q - q`, laminar, and 0.035 and 0.094 with SST. The annulus's own difference falls by about 3.85 between the two, so the excess itself falls only by about 1.45: slower than first
order (2). An error of a fixed size in the discrete operator, smooth in time, would fall by 4.

## The differences between the two runs, from the code

A sector cell and its image on the annulus have the same volumes, faces and neighbours. Read term by term, the coupled faces differ from the annulus's internal faces in two ways with the implicit partner on:

1. **No non-orthogonal correction** in the momentum diffusion and the pressure equation, and a least-squares gradient that takes the face value where the annulus takes the neighbour cell. On the side seams the faces are orthogonal. The wrap pairs are not, and in this case they are up to five sixths of the interface.
2. **No old Rhie-Chow defect** on the side seam pairs. The annulus's internal face in that place carries `phi_old - (u_old)_f . S`; a coupled face gets nothing, and `coupled_ddt_correction` is not read on a moving mesh. The faces of the interface carry none in either run.

Weights, the mean of `rAU`, the Green-Gauss gradients, the mesh flux, the remapped flux and the extrapolated partner of a BDF2 step are the same expressions in both.

## Candidates and what each predicts

`E` is that of `2q - q`. The share of a candidate is `s = 1 - E_X/E_0`, with `E_X` the excess when it alone is switched.

| Id | Candidate | Switch | Prediction if it is the cause | My expectation |
| --- | --- | --- | --- | --- |
| A | the non-orthogonal correction (difference 1) | `coupled_non_orth` on the sector | `E` falls below 0.035; the excess was slow to fall because the overlap pattern on the wrap pairs repeats every 5 or 6 q, so an error made there is not smooth over steps of q to 4q | the cause |
| Am | its momentum part alone | with `coupled_non_orth_without_pressure` | as A when the diffusion makes it, near `E_0` when the pressure does | near A |
| B | the old defect on the side seams (difference 2) | a new setting, below | `E` falls below 0.035; the missing term is `rAU/dt` times a defect, of order one in `dt`, so the excess would be first order and `E` would double when the step is halved | a small part |
| C | the defect of the interface faces (ADR 1340) | `set_carry_interface_defect` on both runs | `E` falls. The two runs drop it alike today, and with the switch a wrap pair still gets none | `E` stays or rises |
| D | the re-imaging step, one in each run | the rotor starts at 40.25 q, not 200.25 q, on both: the same joined annulus, about the same mean share of wrap pairs (0.43 against 0.41), no re-imaging | `E` falls | `E` stays |
| O | the outer iterations, three of them | six, on both | `E` falls by much | `E` stays |
| P | the parts of the interface at coinciding nodes | `coupled: true` in the pair | `E` changes | none: the angle is never at a coincidence, equal bits |

**The new setting for B**, written after this text: `PimpleSettings::sliding_seam_ddt`, default `false`, read in the sliding step only, with `ddt_correction`. Before the step the solver holds the old geometry; for each face of a coupled patch other than the two wrap patches it takes `d0 = phi - (u)_f . S` there, `(u)_f` the pair's
distance-weighted mean, and gives the same face `rAU_f/dt (c1 d0 - c2 d00)` in the flux `phiHbyA`, as an internal face has. `d00` is the `d0` of the step before, used when that step was the last one. The seam faces keep their patch and place from step to step, and the scalar does not turn when the rotor is re-imaged. Off, no line of
the default path changes; on a mesh without side seams it does nothing. A step of another kind does not read it.

## Checks

The runs are those of ADR 1341: 120 degrees against the annulus, `nu = 0.01`, `Omega = 2`, BDF2, three outer iterations, steps 4q, 2q and q to `T = 128 q/Omega`, laminar and with SST, implicit partner. A switch that touches coupled faces only leaves the annulus's run as it is.

`G` is the largest difference in velocity between the sector and its three images on the annulus at the end of the run with step q, over the speed `Omega r_i = 2`. `N = 0` means `non_orth_correctors = 0` in both runs, which removes difference 1 from the pair without `coupled_non_orth`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R0 `E_0` repeats ADR 1341: 0.035 and 0.093 laminar, 0.035 and 0.094 with SST | within 0.0006 | ADR 1341 N3, its digits | 0 | exact | code verification |
| M0 the cells match and the starts are equal | `1e-9` in place, `1e-12` in value | ADR 1341 N0 | 1e-15 | 1e3 | code verification |
| I the share `s` of A, Am, B, C, D, O, P, laminar and SST | `s >= 0.5`: a cause; `abs(s) <= 0.1`: ruled out; else a part | the rule of ADR 0661 | A 0.9; B 0.1; the rest 0 | none | solution verification |
| X `E` of the best single change of A and B, laminar and SST | `<= 0.035` | acceptance | 0.01 | 3 | solution verification |
| X1 the orders of that run against the annulus: velocity; with SST also k and omega | difference `<= 0.1` | ADR 1341 N1 | 0.01 | 10 | solution verification |
| G1 A and B together, laminar: `G` | `<= 1e-8` | tolerance table row 2: the same discrete problem by two routes | 1e-11 | 1e3 | code verification |
| G2 `N = 0` with B, laminar: `G` | `<= 1e-8` | the same | 1e-11 | 1e3 | code verification |
| G3 `N = 0` without B, laminar: `G` | `> 1e-8` | negative control of G2 | 1e-5 | 1e3 | code verification |
| G4 A alone, laminar: `G` | `> 1e-8` | negative control of G1 | 1e-5 | 1e3 | code verification |
| W where `E_0^2` and `E_X^2` sit: cells that own a wrap face, a side seam face, both, or neither; rotor and stator | recorded | acceptance | wrap | none | solution verification |
| L for every run: `E` of both pairs of steps, and `G` | recorded | acceptance | none | none | solution verification |
| V refusals: the new setting with the fractional step in a sliding step, by name | as stated | the refusals of ADR 1286 | as stated | exact | code verification |
| B0 unedited, 0 failed: `baseline_hashes`; `--lib` of rcfd-fv; rcfd-fv `sliding_periodic_f304`, `sliding_reimaging_f704`, `sliding_annulus_inlet_f744`, `sliding_bdf2_f1047`, `coupled_ddt_correction_f754`, `sliding_defect_f1258`; rcfd-turb `sector_order_annulus_f1282`, `sector_bdf2_partner_f1279`; `docs_site` | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |

G1 is the test of the reading above. If the two differences are all there is, the sector with both switches is the annulus to the solvers' tolerance; if G1 misses, there is a third difference, and the cause is not named before it is found. SST is left out of G because the k and omega equations have their own coupled faces, which
neither switch touches; its `G` is recorded.

One registered run of `crates/rcfd-turb/tests/seam_excess_f1284.rs`.

### Mutations

In a copy with a build folder of its own.

- MU1 the seam defect of B with the opposite sign: G1, G2. Committed beside the test.
- MU2 B without its oldest level (`c2 d00`): G1, G2.
- MU3 the partner's gradient of `coupled_non_orth` not turned: G1.
- MU4 the pressure part of `coupled_non_orth` left out: G1. ADR 0667 could not show that part (its MN1 and MN4 were not caught).

## Decision rule

**done** by the first way when X and X1 are met by one change, R0, M0, G1 to G4, V and B0 are met and the four mutations are caught. **done** by the second way when X is missed but G1 is met, so that the differences are known to be complete, and I gives the share of each; the reason why it stays is then recorded. **partial** when G1 is
missed without a cause, when a mutation is not caught, or when another check misses. If A wins, the opt-in exists already and the new setting stays as the one that closes the rest.

If two candidates are each a cause, or none is while A and B together bring `E` to 0.035, that is recorded as the measured cause, not as one change.

## Not covered

One mesh, one Reynolds number, one set of steps. A case key. The k and omega equations on the coupled faces. The lagged partner. The Euler step with the new setting is run only as the first step of a BDF2 run. The planar slider with the new setting. Whether the defaults should change.

## Note 1 (2026-12-22, before any code and any run)

A correction of the text above: the wrap pairs are five sixths of the interface at the start (200.25 q of a pitch of 240 q) and grow to nearly all of it before the re-imaging, not "up to five sixths". No check changes.

`crates/rcfd-turb/tests/seam_excess_f1284.rs` is written after this registration and names `PimpleSettings::sliding_seam_ddt`, which does not exist yet: the file does not compile until that setting is written.

## Note 2 (2026-12-22, the code of B written, before any build and any run)

`sliding_seam_ddt` is written as specified. One thing the text above leaves out: both defects are scaled by the pair's mean of `V_old/V_new`, as the sliding step scales those of an internal face ("as an internal face has"); the cells at the interface change their volume a little when the nodes of the other side pass.
When the step before was not taken with the setting, `d00` is zero.

## Amendment 1 (2026-12-22, after the registered run on 0146359ab, before the mutations)

**X missed**: A alone leaves `E` = 0.0380 laminar and 0.0381 with SST against 0.035. Its limit stays, and X becomes the ignored test `x_one_change_alone_known_miss`; the two `i_` tests keep every other row. The cause of the miss is B: with A and B together `G` is `3.4e-13`, laminar and with SST. No library line changes and there is
no corrected run of X. One row is added with its outcome known, to guard the result: XB, `E` with A and B together `<= 0.035`, laminar and with SST; and G1 is asserted with SST too.

## Addendum 1: results (2026-12-22)

"Registered" is the one run on 0146359ab. After amendment 1 the file ran once more; every row gave the same digits.

| Check | Limit | Registered run | Met |
| --- | --- | --- | --- |
| R0 `E_0`: laminar; SST | 0.035, 0.093; 0.035, 0.094, within 0.0006 | 0.0352, 0.0932; 0.0351, 0.0941 | yes |
| M0 cells and starts | `1e-9`; `1e-12` | asserted, no number printed | yes |
| **X** the best single change, A: laminar; SST | 0.035 | **0.0380; 0.0381** | **no** |
| X1 orders of A against the annulus: laminar; SST u, k, omega | 0.1 each | 1.940 against 1.944; 1.957, 1.825, 2.040 against 1.960, 1.825, 2.042 | yes |
| G1 A and B, laminar | `1e-8` | `3.4e-13` | yes |
| G2 `N = 0` with B | `1e-8` | `3.3e-13` | yes |
| G3 `N = 0` without B | above `1e-8` | `2.6e-4` | yes |
| G4 A alone | above `1e-8` | `2.6e-4` | yes |
| V refusal | as stated | as stated | yes |
| B0 the unedited suites | 0 failed | 0 failed | yes |

rustfmt and clippy of rcfd-fv and rcfd-turb are clean.

**I and L.** `E` of the velocity and `G`; the share `s` is that of `2q - q`.

| Run | laminar `4q - 2q`, `2q - q` | `s` | `G` | SST `4q - 2q`, `2q - q` | `s` | `G` |
| --- | --- | --- | --- | --- | --- | --- |
| as ADR 1341 | 0.0352, 0.0932 | | `2.8e-4` | 0.0351, 0.0941 | | `2.8e-4` |
| A non-orthogonal correction | 0.0132, 0.0380 | 0.59 | `2.6e-4` | 0.0129, 0.0381 | 0.60 | `2.5e-4` |
| Am its momentum part | 0.0344, 0.0785 | 0.16 | `2.6e-4` | 0.0336, 0.0776 | 0.18 | `2.5e-4` |
| B defect on the side seams | 0.0316, 0.0855 | 0.08 | `2.0e-4` | 0.0316, 0.0860 | 0.09 | `2.1e-4` |
| C interface defect carried | 0.0866, 0.2442 | -1.62 | `4.3e-4` | 0.0852, 0.2437 | -1.59 | `4.3e-4` |
| D no re-imaging | 0.0456, 0.1235 | -0.33 | `3.0e-4` | 0.0455, 0.1256 | -0.34 | `2.9e-4` |
| O six outer iterations | 0.0358, 0.0959 | -0.03 | `2.8e-4` | 0.0357, 0.0971 | -0.03 | `2.8e-4` |
| P parts coupled | 0.0352, 0.0932 | 0.00 | `2.8e-4` | 0.0351, 0.0941 | 0.00 | `2.8e-4` |
| **A and B** | `1.3e-10` for `2q - q` | 1.00 | `3.4e-13` | `1.3e-10` for `2q - q` | 1.00 | `3.3e-13` |

**The cause.** The two differences named from the code are all there are: with both removed the sector is the annulus to the solvers' tolerance. The squares of the two parts add up: taking A away removes 83 % of `E_0^2`, taking B away 16 %. So the non-orthogonal correction missing on the wrap pairs is the main cause and the old defect missing on
the side seams the rest. The rule of ADR 0661, which works on the share of `E`, calls B "ruled out" at 0.08; G1 against G4 shows that this is wrong here, and the word is not to be used for B.

**W, where it sits** (laminar, `2q - q`). Of `E_0^2`, 36 % is in the rotor cells that own a wrap face (2 % of the cells) and 15 % in the stator cells at the side seams. With A alone 36 % is in the rotor's cells at the side seams, 20 % in those that own both kinds of face and 20 % in the stator's at the side seams. ADR 1341 named the stator cells at
the seam from the one largest cell; the sum is larger on the rotor's side.

**Why it stays.** The default run keeps both differences because defaults are bit-identical. No single change reaches 0.035, and the two opt-ins together remove the excess.

**Where my expectations were wrong.** Am was to be near A; it has a sixth of `E_0`, so the pressure part of `coupled_non_orth`, which ADR 0667 could not show, matters most here. SST was not expected to agree in `G`; it does, so the k and omega equations have no difference of their own on these faces with the implicit partner. C and D raise the
excess. For C the reason is in the registration: a wrap pair gets no defect where the annulus's interface face now does. For D I have none.

**Mutations**, four of four caught. MU1 (committed): the run with step q diverges at step 109 of 128, which the test reports as cells that do not match, because the rotor stops with the solver; a diagnostic run in the scratch copy showed this. MU2: G1, G2 (above 3) and XB. MU3: G1 (`4.8e-4`), XB. MU4: G1 (`1.1e-4`), XB.

**Deviations.** Amendment 1: X is an ignored known miss; the row XB (`E` with A and B `<= 0.035`: `1.3e-10`, met) and G1 with SST were added with their outcome known.

Size (actual): done; 1; 0; 1; 350000

**Decision by the rule: done, by the second way.** X is missed, G1 is met, so the differences are known to be complete, and I gives the share of each.

## Open questions for the maintainer

1. Should a sliding sector take both opt-ins by default? (a) no, a case key first (the follow-up below); (b) yes, with the changed default results listed. Recommendation: (a). The evidence is one mesh and one Reynolds number, and (b) changes recorded hashes.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1350, 2026-12-22, done: the velocity excess of a sliding sector with the implicit periodic partner over the full annulus on ADR 1341's order case has exactly two causes, both in the coupled faces: the missing non-orthogonal correction on the wrap pairs (ADR 0667's opt-in coupled_non_orth: 0.093 to 0.038 at the smallest step, 83 % of its square) and the old Rhie-Chow defect that the side seam pairs did not get on a moving mesh (new opt-in PimpleSettings::sliding_seam_ddt: 0.093 to 0.086 alone, 16 % of its square). With both on the sector equals the annulus to 3.4e-13 of the rotor speed after 128 steps, laminar and with k-omega SST (limit 1e-8). No single change meets 0.035, so the item is done by its second way: the cause measured and recorded; it stays in default runs because defaults are bit-identical. The outer iterations and the coupling of interface parts are ruled out; without a re-imaging step, or with the interface defect of ADR 1340 carried, the excess is larger. Four of four mutations caught. Library only, no case key.

> Follow-up `sector-exact-coupled-faces-case-key`: Every limit not stated here is registered in the ADR before the run. An optional key of the case file, absent by default, switches on the two opt-ins of ADR 1350 (coupled_non_orth and sliding_seam_ddt) for a [mesh.sliding] sector whose periodic partner is implicit; a case with it equals the full annulus case within 1e-8 of the rotor speed on ADR 1341's order case, laminar and with k_omega_sst; the settings that either opt-in refuses give located errors; a case without the key keeps its bits and its schema output apart from the additive row.

The same entries are in `docs/roadmap/proposals/1350-F-1284.json`.
