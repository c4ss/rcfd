# ADR 1394: F-1322 registration: the convection schemes with a gradient on the coupled faces of a sliding sector

Status: **REGISTERED 2026-12-23, written before any code of F-1322 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1322-gradient-schemes-coupled-faces.md) (`docs/adr/briefs/f1322-gradient-schemes-coupled-faces.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1322-gradient-schemes-coupled-faces` at d73ce1749, scratch folder `E:/projects/cfd/w49i-work/f1322-scratch`.

Size (agent): done; 0; 1; 0; 350000

## The acceptance, by clause

(a) With `sector_as_annulus` and `linear_upwind`, and the other gradient schemes, each named, the sector equals the full annulus within `1e-8` of the rotor speed, laminar and with k-omega SST, on the order case and on the second mesh of [ADR 1357](1357-f1293-registration-case-key-of-a-sliding-sector-that-equals-the-annulus.md); (b) `SV304` no longer fires for them; (c) without the key every case keeps its bits, also with `linear_upwind` on sliding pairs; (d) what is not reached is refused or warned by name; (e) one-change runs tell the gradient, the limiter and the reconstruction to the face apart, and the cause is registered before the remedy; (f) the change in accuracy against a solution that is not only sector against annulus.

## What was read

ADRs 1357, 1350, 0016 (periodic faces), 0205; in the code `convection.rs`, `gradient.rs`, `diffusion.rs`, `geometry.rs`, `pressure.rs` (`CoupledNonOrth`), the momentum predictor of `pimple.rs`, `sst.rs`, `sst/moving.rs`, `sim/sliding.rs`; the tests of F-1293. Nothing was built or run for this item.

**Not blind.** ADR 1357 measured 2.8e-3 with `linear_upwind`, 1.6e-3 with `quick`, 3.7e-3 to 1.8e-2 with the limited schemes, and with SST and `linear_upwind` for k and omega 7.8e-3 of the largest omega.

## What the code says

Between a cell and its partner across a coupled (periodic) face, three things differ from an internal face when the scheme needs a gradient:

- **F, the reconstruction to the face.** `convection` adds the central correction on a coupled face for `linear_upwind`, `quick` and six limited schemes, and none for `high_resolution`, `compressive` and `bounded_central`. An internal face takes the scheme's own value.
- **P, the gradient at the cells beside the face.** `least_squares` takes on a boundary face the face centre and the interpolated face value. For an internal face it takes the neighbour's centre and value. The gradients of the cells beside a coupled face therefore differ, and they enter their internal faces too. `CoupledNonOrth` has the gradient with the partner as the point, but only the diffusion uses it.
- **T, for k and omega only:** a gradient scheme also gives their diffusion a gradient, so its internal faces get the non-orthogonal correction and the coupled faces none. With `upwind`, `central` and `blended` neither has it, which is why those agree today.

**L, the limiter.** The nine limited schemes, and `solver.linear_upwind_limiter`, limit each Cartesian component of the velocity by itself. That is not the same after a turn, unless the turn takes the axes to the axes. So with a pitch of 60 or 120 degrees **the full annulus is not periodic by the pitch itself**, and no treatment of the coupled faces can make a sector equal it. With a pitch of 90 degrees about a coordinate axis it is. `linear_upwind` and `quick` are linear in the field and turn with it at every pitch. k and omega are scalars, for which every scheme does. This follows from the formulas; row L measures it.

## Stage 1: the cause, by one-change runs

In a scratch copy, not committed, with a switch each for F, P and T. Set-up D (below), 20 steps, with the key. What decides:

| Id | Run | What it decides |
| --- | --- | --- |
| X0 | no change; `linear_upwind`, `quick` | the start: near `2.8e-3`, `1.6e-3` |
| XF, XP | one change; the same two schemes | the share of each |
| XFP | both | F and P are the whole cause if `G <= 1e-8` |
| XT | SST, `linear_upwind` for k and omega and for the velocity: F and P in all three equations, with and without T | T is needed if `G`, k or omega is above `1e-8` without it |
| L | the annulus alone against itself turned by 60 and by 90 degrees, every gradient scheme | the limiter keeps a scheme from (a) at a pitch where the annulus alone is above `1e-8` |

An amendment names the cause with these numbers before the library is written. If XFP is above `1e-8`, the remedy waits until the rest is found.

## Stage 2: the remedy, as far as it can be designed now

**D1.** `PimpleSettings::coupled_convection`, default false. Read only with `coupled_non_orth` and a scheme that needs a gradient. The convection then takes the gradient with the partner as the point (P), and on every coupled face the scheme's own value (F): that of an internal face between the owner and the image of the partner, whose value and gradient are turned into the owner's frame. The value is formed from the same iterate as on internal faces, that is, the extrapolated one in the first outer iteration of BDF2. The implicit upwind part stays. A limited gradient (`linear_upwind_limiter`) takes the partner's value for its bounds. The library's options that keep a gradient over the outer iterations are refused with it.

**D2.** The library option `periodic_scheme` = `internal` of k-omega SST: F, P and T for k and omega, when their scheme needs a gradient.

**D3.** `sector_as_annulus = true` sets both. No new case key. For `upwind`, `central` and `blended` nothing changes, bit for bit.

**D4. SV304.** It is silent for `linear_upwind` and `quick`, and for `turbulence.convection`. For the limited schemes and for `linear_upwind_limiter` it is silent only at a pitch of 90 degrees, or 180 for a named pair, about a coordinate axis. At other pitches it says that the annulus itself is not periodic with this scheme, names the schemes that keep the promise and gives the size measured in row N. The full viscous stress, the consistent correctors and the seam's diffusivity keep their warnings. By reading, the cause for the full viscous stress is that `transposed_stress_source` skips rotational pairs, a limitation its comment names.

**D5. One existing test has to change**, and I do not change it. `due_for` of `sector_as_annulus_flow_f1293.rs` says that `SV304` is due for every gradient scheme, the opposite of clause (b); its rows W1, W4 and W5 will fail. The text I propose:

```rust
/// ADR 1394: the gradient schemes hold too, but for the velocity not the limited ones, whose pitch here is 60 degrees.
fn due_for(scheme: &str, path: &'static str) -> Option<&'static str> {
    let limited = !["upwind", "central", "blended", "linear_upwind", "quick"].contains(&scheme);
    (limited && path == "solver.convection").then_some(path)
}
```

## Set-ups

**D** and **O** are those of ADR 1357: 60 degrees on the second mesh with `nu` 0.001, all from case files, and the order case of 120 degrees with the settings of a case; BDF2, three outer iterations. All with `component_diagonal = "corrected"`, because of the symmetry planes ([ADR 1382](1382-f1313-registration-first-order-in-time-of-the-turning-reference.md)). **R** is D with a pitch of 90 degrees, 45 and 33 cells around, four waves, and 80 steps: the interface is imaged again at step 78 (495 node patterns at 6.382 a step). **S** is the steady swirl `u = 2 (4 / (3 r) - r / 3)`, an exact solution of the Navier-Stokes equations between the turning and the resting wall: the sector of 120 degrees, `nu` 0.01, to t = 1 on 48 and 40 x 8 cells with 240 steps and on twice as many cells each way with 480. The swirl goes through the side seams, so it tests F and P there.

`G` is the largest velocity difference from the annulus over the rotor speed, over all steps in D and R, at the end in O.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1 | a | O, `linear_upwind` and `quick`, laminar and SST with the same scheme for k and omega: `G` | `<= 1e-8` | acceptance | 1e-12 | 1e4 | code verification |
| G2 | a | D the same, 60 steps: `G`; k and omega over their largest value | `<= 1e-8` each | acceptance | 1e-12 | 1e4 | code verification |
| G3 | a | D, 20 steps, SST with `linear_upwind` for the velocity and each of the 11 gradient schemes for k and omega: `G`, k, omega | `<= 1e-8` each | acceptance | 1e-12 | 1e4 | code verification |
| G4 | a | R, 80 steps: each of the nine limited schemes, and `linear_upwind` with its limiter, laminar; one of them with SST: `G`, k, omega | `<= 1e-8` each | acceptance | 1e-11 | 1e3 | code verification |
| C1 | a | controls of G1 to G4: the sector without the key | above `1e-8` | tolerances, negative control | 1e-3 | 1e5 | code verification (negative control) |
| L | d, e | the annulus against itself turned by the pitch, D and R: `linear_upwind` and `quick`; the limited schemes on R; the limited schemes on D | `<= 1e-8`; `<= 1e-8`; above `1e-8` | tolerances row 2; acceptance (d) | 1e-13; 1e-12; 1e-3 | 1e4 | code verification |
| N | d | D, the limited schemes with the key: `G` | recorded, for the text of `SV304` | none | 1e-3 | none | solution verification |
| W1 | b, d | `SV304` for all 14 schemes, the limiter and each scheme of k and omega, at 60, 90 and 120 degrees and for a named pair | exactly as D4; the value its text names silences it | acceptance | as stated | exact | code verification |
| K1 | c | with the key and `upwind`, `central` or `blended`: the bits of the two settings of ADR 1357 alone | equal bits | D3 | equal | exact | unchanged default output |
| K2 | c | without the key, by a script: the output files of the base's program and of this one for the sector and the annulus, laminar and SST, with `linear_upwind`, `quick` and `tvd_van_leer`, for the velocity and for k and omega | equal bytes | acceptance | equal | exact | unchanged default output |
| B | c | unedited: the files of row B2 of ADR 1357, `sector_as_annulus_case_f1293`, `carry_defect_case_f1289`, `--lib` of rcfd-fv, rcfd-turb and rcfd-api, the files named in S2 of ADR 1357 that read the rules or the schema | 0 failed; W1, W4 and W5 of `sector_as_annulus_flow_f1293` fail until D5 is decided | rule 3 | as stated | exact | unchanged default output |
| E | f | S on both meshes: the largest and the rms error of the velocity against the exact swirl, over the cells beside the coupled faces and over all, for the annulus, the sector with ADR 1357's two settings and the sector with this item's | recorded; the last equals the annulus's within `1e-8` | acceptance; the equality from (a) | 1e-12 | 1e4 | solution verification |
| V | d | a run with a kept gradient of the library and D1 | refused by name | D1 | refused | exact | code verification |
| Q | | rustfmt, clippy, `process_report.py --check` | clean; the last may name the generated pages it names at the base | rules 7, 9 | clean | exact | code verification |

I expect E to show little: the central value on a seam is second order too. The gain of this item is that the sector is the annulus, not that either is more accurate, and the page will say so unless E shows otherwise.

### Mutations

In a copy with a build folder of its own: MF the coupled faces keep the central correction: G1, G2, G4. MP the convection keeps the face-point gradient: G1, G2, G4. MR the partner's gradient is not turned: G1, G2, G4. MT the diffusion of k and omega lacks the correction on the coupled faces: G2, G3. ML the limiter's bounds take the face value: G4. MS `SV304` does not look at the pitch: W1. MF and MS are committed beside their tests.

## Decision rule

**done** when every row with a limit is met in its one registered run, the cause is registered before the remedy, E and N are recorded and stated on the page, and every mutation is caught. A row that misses becomes an ignored `*_known_miss`, and the item is **partial**. D5 waits for the lead and does not count as a miss. No default changes.

## Not covered

A limiter that turns with the flow, which would make the limited schemes periodic at every pitch and change their results; the full viscous stress and the consistent correctors; the interface flux kept and the defect carried (F-1323); other models than k-omega SST; static sectors, for which no case key sets D1.

## Amendment 1 (2026-12-23): the cause, from stage 1; before any library code on this branch

Stage 1 ran in a scratch copy with switches that are not committed. D, 20 steps, with the key; `G`, and with SST k and omega over their largest value:

| Run | `linear_upwind` | `quick` | SST, `linear_upwind` for all: `G`; k; omega |
| --- | --- | --- | --- |
| X0 no change | 2.9e-3 | 1.7e-3 | 2.6e-3; 3.4e-3; 6.9e-3 |
| XF the reconstruction to the face alone | 6.7e-4 | 2.8e-4 | 6.4e-4; 2.3e-3; 7.9e-3 |
| XP the gradient at the cells beside the face alone | 2.8e-3 | 1.7e-3 | 2.6e-3; 3.7e-3; 7.3e-3 |
| XFP both | **3.6e-13** | **3.9e-13** | 2.4e-8; 2.2e-5; 7.4e-7 |
| XFP and T, the non-orthogonal part of the diffusion of k and omega | the same | the same | **3.4e-13; 6.7e-13; 7.1e-13** |

**The cause.** For the velocity it is the reconstruction to the face, 77 to 84 % of the difference, and the gradient beside the face, which is the rest and shows only when the reconstruction is right. Both are needed. For k and omega T is needed too. No other cause is left.

**The limiter** (L, the annulus alone, 20 steps). Turned by 60 degrees it differs from itself by 1.7e-3 (`linear_upwind` with the Barth-Jespersen limiter) and 4.4e-3 to 6.8e-3 (the nine limited schemes); by 90 degrees by at most 5.2e-13. `linear_upwind` and `quick`: at most 4.2e-13 at both. So the limited schemes cannot meet clause (a) at 60 or 120 degrees, whatever the coupled faces do, because the annulus itself is not periodic by the pitch there.

With F, P and T the sector is 3.8e-3 to 6.8e-3 from the annulus with the limited schemes at 60 degrees, and 1.0e-3 with the limiter: as far as the annulus is from itself. `SV304` gives these sizes.

The remedy is D1 to D4 as registered, with two additions:

- `solver.gradient_equations.turbulence` gives the diffusion of k and omega gradient options that the coupled faces do not take. With a gradient scheme for k and omega this leaves 3.8e-5 of the largest k (`gradient_face_correction`) or 4.1e-6 (`gradient_secondary_limiter`). `SV304` names the selector in that case, and W1 covers it.
- For a named pair the pitch is read from the case: every rotational entry of `mesh.periodic_pairs` needs an angle that is a multiple of 90 degrees and an axis along a coordinate.

**Rows G, L and N are no longer blind** for the runs above. Their limits stay. G1, G2 beyond 20 steps, G4, E, K1, K2, W1 and B have not run.

## Amendment 2 (2026-12-23): one part of G2 missed, because the annulus itself runs away; before the corrected run

The registered run on df9739075 met every row it covers (G1, G3, G4, C1, L, W1, K1, V, E) and three of the four parts of G2. The fourth **missed**: D, 60 steps, SST with `linear_upwind` for the velocity and for k and omega gave `G` 5.0e-1, k 2.0e3 and omega 4.3e8 of the largest value.

**Diagnosis**, by a test that was not committed, step by step:

| Step | `G` | The annulus from itself | Smallest and largest omega of the annulus |
| --- | --- | --- | --- |
| 4 | 1.3e-13 | 1.6e-13 | 1e-10; 88 |
| 22 | 3.1e-13 | 3.6e-13 | 1e-10; 171 |
| 23 | 3.2e-13 | 3.9e-13 | 1e-10; 2.6e10 |
| 24 | 1.5e-2 | 1.5e-2 | 1e-10; 7.1e10 |
| 32 | 3.0e-1 | 2.7e-1 | 1e-10; 7.8e80 |

`linear_upwind` has no limiter. In the full annulus, which has no coupled face, omega undershoots to its floor of 1e-10 by step 4 and runs away at step 23. The two runs agree until then. After it round-off grows, so the annulus is no longer periodic by the pitch either, and there is no solution for the sector to equal. The set-up is defective; the coupled faces are not the cause. No run reports a failure while omega is 1e80.

By rule 2 the part stays, with its limit, as the ignored test `g2_linear_upwind_for_k_and_omega_known_miss`. The other three parts stay as they are.

**G2b, the corrected set-up**: the same 60 steps, with `linear_upwind` for the velocity and `tvd_van_leer` for k and omega, `<= 1e-8` each, with its control C1. Not blind: the diagnosis gave `G` 6.7e-13 and an annulus whose omega stays between 4.7 and 162. `linear_upwind` for k and omega is covered over 20 steps by G3 and over the order case by G1.

By the decision rule above a missed row makes the item **partial**. That rule is not changed here.

## Addendum 1 (2026-12-23): D5 is applied

The lead decided D5: `crates/rcfd-api/tests/sector_as_annulus_flow_f1293.rs` came with F-1293, was never on main, and waits with that item in an unlanded batch, so the lead can approve the edit. I checked that the file is on neither `main` nor `origin/main`. `due_for` now has exactly the text of D5; nothing else in the file changed.

With the old text, W1 failed for `linear_upwind` and `quick` and for the 11 gradient schemes of k and omega, where the warning is now silent, and W5 failed because there is no message to read. Both are the reason registered. **W4 did not fail, against what I registered in D5 and in row B**: it compares the warning with the measured difference and does not read `due_for`.

The edit loosens an expectation, so a planted fault must show that the test still catches a warning that is missing where it is due: MG, `SV304` silent for `tvd_minmod` at 60 degrees. W1 of that file must fail.

**Correction to D5 and to row B (2026-12-23).** They say that W1, W4 and W5 fail until D5 is decided. That is wrong for W4. It does not read `due_for`, it passed with the old text, and it must pass with the new one.

## Amendment 3 (2026-12-23): interior faces keep the code of main; a check that the two paths agree; before any run of it

My code had moved the gradient schemes of `face_value` into a function shared with the coupled faces. The committed mutation patch of F-028 (ADR 1331), which is on main, then no longer applied, and I had refreshed it. That needs the maintainer's word, which there is not. By the lead's decision:

- the patch is again the one of origin/main, byte for byte;
- `face_value` is again that of main. `gradient_scheme_value` serves the coupled faces only. The price is that the formulas stand twice;
- **I1**, new, a unit test in `convection.rs` because the function is not public: on every interior face of a graded sector mesh, for both flow directions and all 11 schemes that need a gradient, `gradient_scheme_value` gives the bits of `face_value`. Kind: code verification; estimate: equal; margin: exact.
- **Mutation MI**: `gradient_scheme_value` with 0.126 for 0.125 in `quick`. I1 must fail.
- The F-028 patch is run again: it must be caught.

The formulas are the same operations in the same order, so I expect no bit to move. Since the library changes, all rows and suites are run again on the new code: G1 to G4, C1, L, N, W1, K1, V, K2 and B. No limit changes. E, the heavy record, is not repeated.

## Addendum 2 (2026-12-23): results

Runs on 0410d80be, the final library before the merge. The first registered run, on df9739075, gave the same digits in every row of G, C1, L and N that both runs have.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| G1 | `1e-8` | `2.9e-13` to `3.1e-13` | yes |
| G2, three parts | `1e-8` | `G` `6.9e-13` to `7.2e-13`; k, omega `5.9e-13` | yes |
| G2, `linear_upwind` for k and omega | `1e-8` | `G` `5.0e-1`; k `2.0e3`; omega `4.3e8` | **no**, known miss, amendment 2 |
| G2b | `1e-8` | `6.7e-13`; `4.0e-13`; `2.9e-13` | yes |
| G3, 11 schemes | `1e-8` | `G` `3.5e-13`; k, omega at most `7.1e-13` | yes |
| G4, nine schemes, the limiter, one with SST | `1e-8` | at most `6.9e-13` | yes |
| C1 | above `1e-8` | `8.3e-4` to `3.1e-2` | yes |
| L | as stated | `3.0e-13` to `5.2e-13` where periodic; `1.7e-3` (limiter), `4.4e-3` to `6.8e-3` (limited) at 60 degrees | yes |
| N | recorded | `3.8e-3` to `6.8e-3`; the limiter `1.0e-3` | |
| W1, K1, V | as stated | as stated | yes |
| I1 | equal bits | equal | yes |
| K2 | equal bytes | 32 cases, all output files equal to those of d73ce1749 | yes |
| B | 0 failed | below | yes |
| E | `1e-8`; errors recorded | `6.5e-13` to `1.4e-12`; below. On df9739075 | yes |
| Q | clean | rustfmt and clippy clean | yes |

**B.** The files of row B2, 134 passed; rcfd-api with its lib tests 944; rcfd-turb 29; rcfd-fv lib 118; rcfd-cli 38; rcfd-mcp 302; rcfd-workspace 42; rcfd-runner 8; `docs_site` 2; 0 failed. The only existing test edited is `due_for`, by D5. The Studio's unit tests were not run: no case key was added; the text of one key changed.

**D5.** With the old text W1 and W5 failed. With the new one all nine tests of the file pass, W4 among them.

**E, against the exact swirl**, largest and rms error over all cells, over the rotor speed:

| Scheme, mesh | Annulus | Sector, this item | Sector, ADR 1357 |
| --- | --- | --- | --- |
| `linear_upwind`, 1 | `1.800e-3`, `5.113e-4` | the same | `1.921e-3`, `5.135e-4` |
| `linear_upwind`, 2 | `4.287e-4`, `1.032e-4` | the same | `4.452e-4`, `1.034e-4` |
| `quick`, 1 | `1.800e-3`, `5.112e-4` | the same | `1.893e-3`, `5.142e-4` |
| `quick`, 2 | `4.287e-4`, `1.032e-4` | the same | `4.406e-4`, `1.034e-4` |

The errors fall by a factor of 4.2 and 5.0 from mesh 1 to mesh 2, with and without this item: second order. The largest error is 3 to 6 % smaller than before, the rms error at most 0.6 %. That is one smooth, steady flow. The gain of this item is that the sector is the annulus.

**Mutations**, ten of ten caught; the control passed first in the same copy.

| Mutation | Failed |
| --- | --- |
| MF, MP, MR | G1, G2, G4 as named; G3 too |
| MT | G2, G3 as named; G1 and G4 too (their parts with SST) |
| ML | G4, at `linear_upwind_limiter` |
| MS | W1 |
| MG, the planted fault of addendum 1 | W1, W4 and W5 of the flow test of F-1293; W1 of this item |
| MI | I1 |
| The two refreshed patches of F-1293 | the tests they name |

The F-028 patch of main is not one of these ten rows. It applies unchanged, and the test it names fails with it.

**Deviations.** Amendments 1 to 3. A first pass of row B was stopped for a pause of the machine; its files were all run again on the final code. The two patches of F-1293, not on main, were made again with the same mutations because the lines around them moved.

**By clause.** (a) G1 to G4: holds, for the limited schemes where the annulus itself is periodic by the pitch. (b) W1. (c) K1, K2, B. (d) W1, V, N. (e) amendment 1. (f) E.

**After the merge** of lead-batch19-1223 at 11a70ef55 (5283e559d, no conflict): the registered rows with the same digits, I1, the sliding, sector, periodic-partner and kept-flux tests, `sliding_backwards_case_f1327`, `baseline_hashes`, `case_hashes_w48u`, `rules_w19c` and the lib tests of rcfd-api, rcfd-fv and rcfd-turb: 525 passed, 0 failed; clippy and rustfmt clean. The other suites were not repeated on the merged tree.

Size (actual): partial; 0; 1; 0; about 600000

**Decision by the rule: partial**, because one part of G2 missed. The miss is the annulus's own. Nothing of the function is missing.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 1394, 2026-12-23, partial by its registered rule (one row missed because of its set-up; the function is complete): with [mesh.sliding] sector_as_annulus = true a periodic face of a sliding sector takes the convection scheme as an internal face does. With linear_upwind, the default, and quick the sector is the full annulus to 7.2e-13 of the rotor speed (limit 1e-8; 3.3e-3 without the key), on the order case and the second mesh of ADR 1357, laminar and with k-omega SST, and with all 11 gradient schemes for k and omega. The nine limited schemes and linear_upwind_limiter hold for the velocity only where the pitch is a multiple of 90 degrees about a coordinate axis (6.9e-13): they limit each Cartesian component by itself, so at 60 degrees the full annulus differs from itself turned by the pitch by 1.7e-3 to 6.8e-3; SV304 says so there and is silent elsewhere. The cause was the value at the periodic face (77 to 84 %), the gradient beside it and, for k and omega, the non-orthogonal part of the diffusion. Against the exact swirl the sector now has the errors of the annulus; with linear_upwind its largest error is 4 to 6 % smaller than before. Without the key the output files are equal byte for byte. In plain words about k and omega: with turbulence.convection = linear_upwind omega can run away on the full annulus too, without any message; in one run it jumped at step 23. Use upwind, the default, or tvd_van_leer. Ten of ten mutations caught.

> Gap: One part of row G2 is a known miss: over 60 steps with linear_upwind for k and omega, omega runs away on the full annulus itself at step 23, so there is no solution for the sector to equal (5.0e-1 of the rotor speed). The corrected set-up with tvd_van_leer is met. The limited schemes at pitches other than multiples of 90 degrees, the full viscous stress and the consistent correctors do not hold; SV304 names them.

> Follow-up `omega-linear-upwind-runaway` (Omega runs away with linear_upwind for k and omega, without a message; after F-1322): Every limit not stated here is registered in the ADR before the run. On the full annulus of ADR 1394 amendment 2 (row G2, no sector, no periodic face) the cause of the runaway of omega at step 23 with turbulence.convection = linear_upwind is found by one-change runs, among them the undershoot to the floor by step 4, the explicit part of the convection, the wall value of omega and the time step. Then either the cause is removed behind an opt-in and omega stays bounded over the 60 steps, or a warning of the case check names the scheme and what to use instead. In either case a run whose omega or k leaves a registered range stops, or says so, instead of finishing without a message. Defaults keep every bit.

> Follow-up `sector-coupled-faces-viscous-stress` (The full viscous stress and the consistent correctors on the periodic faces of a sector; after F-1322): Every limit not stated here is registered in the ADR before the run. With sector_as_annulus = true and solver.viscous_stress = "full" the sector equals the full annulus within 1e-8 of the rotor speed on the second set-up of ADR 1357, laminar and with k-omega SST; today it is 1.0e-2 away, by reading because transposed_stress_source skips rotational pairs, which a one-change run confirms first. For the consistent correctors (3.7e-5) the cause is found by one-change runs and removed in the same way, or named. SV304 is then silent for what holds. Without the key every bit stays.

The same entries are in `docs/roadmap/proposals/1394-F-1322.json`. Its base is lead-batch19-1223 at 11a70ef55, whose roadmap does not have F-1322 yet: the check says unknown item until the item is entered.
