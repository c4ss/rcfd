# ADR 1424: F-1348 registration: whether the fallback chain of the elliptic C-grid constructions hangs on the last digit

Status: **REGISTERED 2026-12-23, written before any code of F-1348 and before any run of its checks.** An exploration was made first, with an instrumented copy of the generator in the scratch folder; what it showed is in its own section and is no registered result. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1348-elliptic-fallback.md` ([the brief](briefs/f1348-elliptic-fallback.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1348-elliptic-fallback` at a16e85d69. Scratch folder `E:/projects/cfd/w49i-work/f1348-scratch`.

Size (agent): done; 1; 0; 1; 200000

## The question

[ADR 1422](1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md) found that the largest angle of an `offset_seam` mesh can change by 5 degrees with the last digit of the blade's stagger, and so between operating systems, because one layer's iteration stops or goes on. The other four constructions, `pursuit`, `smoothed`, `camber_seam` and `camber_seam_h`, have another decision: a chain of settings, of which the first that gives an unfolded mesh is taken.

## What the code decides (reading of `fan_cgrid.rs`)

The chain is `configs` in `build_cgrid_mesh_with`:

| Link | Setting | In |
|---|---|---|
| 0 | full smoothing, exact controls near the wall (for `pursuit`: no smoothing) | all four |
| 1 | one-dimensional controls | the three smoothed ones |
| 2 | the same, first quarter of the outer rows held | the three |
| 3, 4, 5 | displacement of the smoothing times 0.5, 0.25, 0 | the three |
| 6, 7 | settings of 0 and 1 from a Laplace-smoothed start | `camber_seam`, `camber_seam_h` |

**One link serves every layer of a mesh**; `CGridMesh::construction_step` records it. So "which link every layer took" is one number for each mesh. A link is left when a quad has no positive area (`folded_quad`), when the mesh is refused for its topology, or when a cell has no positive volume. Each link starts again from the algebraic grid, so a link that blew up leaves nothing behind.

Three decisions could carry a last digit into the mesh:

1. **The link.** An area just above or below zero.
2. **The local untangling before the smoothing**, which makes passes until no quad is folded. One pass more or less changes the control functions of the layer, and with them the whole layer.
3. **The end of the smoothing.** It stops at a move of 1e-12 chords or after 4000 passes. That is continuous: another pass moves nothing by more than the last move.

[ADR 1143](1143-f1191-registration-linux-classes-and-three-flips.md) has a neighbour of this: the refusal text of `camber_seam_h` on `rom_reference()` names another line after a change of one unit in the last place, because the grid it reads has blown up to 1e93. The refusal itself held in all ten runs.

## Exploration before this registration (disclosed, not a result)

Staggers of every station times `1 + k 2.3e-16`, on Windows, with the copy.

- 24 set-ups, `k` = -12 to 12: blade B of ADR 0065 and the third passage of [ADR 1367](1367-f1267-registration-c-grid-fan-passage-angle-and-its-lower-bound.md) with all four constructions, FAN-01 and `ComputerFan::default()` with the two camber-seam ones, two sizes each. All 25 meshes of every set-up have one link and one largest angle to four decimals. The link is 0 in 22 of them, 7 on the finer mesh of the default fan.
- 87 more, `k` = -4 to 4: the same fans and `rom_reference()` with all staggers times 0.6 to 2.0. The same: one link (0, 1, 2 or 7) and one angle each. No node moved by more than 4e-11 m in any of the 111.
- **At a switch of the chain the last digit counts.** Bisected to neighbouring floating-point numbers, blade B with `camber_seam` goes from link 0 (77.42 degrees) to link 7 (82.79) at 1.74598 times its stagger, cleanly: one side has one link, the other the other. The third passage with `camber_seam_h` goes from link 0 (86.17) to link 1 (72.98) at 1.68076, and there the link changes back and forth: of the 25 meshes with `k` = -12 to 12, 15 have link 0 and 10 have link 1. At a relative distance of 1e-13 the two sides are still exchanged, at 1e-12 both have link 0, from 1e-11 on each side has its own.
- `pursuit` and `smoothed` refuse the 120 mm fans (`n_down`).

So the expectation is: the last digit does nothing to an ordinary mesh, and decides the link in a band of about 1e-12 of the stagger beside a switch. No mesh with a switch in its construction can avoid that; what can be shown is how narrow the band is.

## Checks

`crates/rcfd-mesh/tests/c_grid_last_digit_f1348.rs`. No library code is planned. "Changed" means: the link, or built against refused, is not that of `k` = 0; "spread" is the largest less the smallest of the largest non-orthogonalities of the built meshes.

**Known set-ups** (A; the exploration has seen them): blade B (`b`) and the third passage (`t`) with all four constructions, FAN-01 (`f`) and the default fan (`d`) with the camber-seam ones. Counts `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl`, growth 1.2, `front_gap` 0.3:

- `b`, `t`: 8, 16, 8, 10, 4, 1, 14, 7, 2 with 1e-3 m; 12, 24, 12, 15, 6, 1, 20, 9, 3 with 7e-4 m, for `pursuit` 10, 16, 10, 14, 4, 1, 18, 9, 2 with 8e-4 m
- `f`: the same two with 5e-4 and 4e-4 m; `d`: 8, 24, 8, 10, 6, 2, 10, 7, 2 with 1e-4 m; 12, 36, 12, 15, 9, 2, 15, 9, 3 with 7e-5 m

**Held out** (B and C; no probe has touched these blades or counts). Sections NACA 4, camber position 0.4, linear between two stations, sweep and lean 0 at the hub:

| | Blades | `r_hub`, `r_tip`, gap [m] | Chord [m] | Stagger [deg] | Camber | Thickness | Tip sweep, lean [m] |
|---|---|---|---|---|---|---|---|
| N1 | 4 | 0.09, 0.26, 0.009 | 0.09, 0.065 | 28, 14 | 0.03, 0.03 | 0.11, 0.07 | 0.006, 0.003 |
| N2 | 7 | 0.12, 0.28, 0.008 | 0.08, 0.06 | 33, 19 | 0.05, 0.04 | 0.09, 0.06 | 0.008, 0 |

Axial extent 0.7 m, `z_le_root` 0.3 m. Counts H1: 7, 15, 9, 11, 4, 1, 11, 6, 2 with 9e-4 m. H2: 9, 20, 11, 13, 5, 2, 15, 8, 2 with 8e-4 m.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | known set-ups, 24, `k` = -12 to 12: changed | 0 of 25 each | acceptance | 0 | none | code verification |
| A2 | the same: spread | `<= 0.1` degrees | row X1 of ADR 1422 | below 1e-4 | 1000 | code verification |
| B1 | **held out**: N1 and N2 with H1 and H2, four constructions, 16 set-ups, `k` = -12 to 12: changed | 0 of 25 each | acceptance | 0 | none | code verification |
| B2 | the same: spread | `<= 0.1` degrees | as A2 | below 1e-4 | 1000 | code verification |
| B3 | the same: set-ups that are built, for each construction | `>= 1` of 4 | a row of refusals says nothing about the angle | 3 or 4; `pursuit` least sure | | code verification |
| C1 | **held out, beside a switch**: N1 and N2, counts H1, the staggers times 1.00, 1.05 to 2.20. Between the first two neighbours whose links differ (both built; failing that, the first built one beside a refused one) the switch is bisected to neighbouring floating-point factors. At a relative distance of 1e-9 on both sides, `k` = -12 to 12: changed; spread | 0 of 25; `<= 0.1` degrees | the exploration: 1e-11 was enough in both switches; 100 times that | 0; 1e-4 | 100 in the distance | code verification |
| C2 | the same: links and angles on both sides, share of the 25 meshes at the switch with either link, the distances 1e-14 to 1e-10 at which any of the 25 is changed | stated | | band about 1e-12 | | code verification |
| K1 | control: at the switches of C, `k` = -12 to 12: switches with two outcomes | `>= 1` | that the check can see a chain that hangs on the last digit | most | | code verification |
| K2 | control: `offset_seam` on S1 of ADR 1417, default fan, `k` = -12 to 12: spread | `>= 1` degree on Windows | acceptance; row X2 of ADR 1422 | 5.5 | 5 | code verification |
| H1 | no file under `crates/*/src` differs from the base; `baseline_hashes` unedited | none; 0 failed | acceptance: every mesh keeps its hash | none | exact | unchanged default output |
| H2 | `f1191_cgrid_nc1_flip`, `cgrid_e_w34a`, `cgrid_w35d` (their hash rows), `docs_site`, unedited | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |

In the suite: A on the smaller mesh of `b` with all four constructions and of `d` with the two camber-seam ones, `k` = -2 to 2. All else is ignored and run once for this record. The largest mesh has about 40000 cells.

**Mutations** of `fan_cgrid.rs`, each lets a last digit decide: MU1 the chain starts at link 1 when the stagger of the first station has an odd last bit (committed beside the test); MU2 the smoothing makes 3 passes instead of 4000 for such a stagger, so the link stays and the angle moves. Both must fail the suite test, MU1 by the link or a refusal, MU2 by the spread.

## Decision rule

The item is an inquiry: A, B, K1, K2, H1 and H2 met, C1 run and stated, the mutations caught and the page written: **done**. A construction that misses A, B or C1 is named in docs/meshing.md with its number, its row becomes an ignored `*_known_miss` test with the limit intact, and a cure (a new opt-in) is proposed as an item of its own; the item is then still done if the page says it. A missed control (K1, K2) or B3: **partial**. No count, factor or limit is exchanged after the run.

On the page in any case: at a stagger where the chain switches, the last digit decides, by how much the angle then jumps, and how narrow the band is.

## Not covered

- Linux. A change of the last digits on Windows stands in for it, as in ADR 1422; the suite test runs on both in the gate, and prints its angles.
- Changes of other inputs than the stagger, and of `sin` and `cos` in the middle of the construction.
- The constructions S to S'''' without a case value, and `h_slit`.
- How dense the switches are in the space of blades.
- Whether the chain picks the better of two links: it does not (72.98 degrees after a switch from 86.17), and that is not this item's question.

## Open questions

None that needs the maintainer.

## Addendum 1 (2026-12-24): results

Windows, commit 93dab7132, one run of the ignored tests (`reg.log` in the scratch folder). H1, H2 and the suite test on the merge 059ead2b6.

| Id | Result | Limit | Met |
|---|---|---|---|
| A1 | changed: 0 of 25 in each of 24 set-ups | 0 | yes |
| A2 | spread at most 1.3e-8 degrees (FAN-01) | 0.1 | yes |
| B1 | changed: 0 of 25 in each of 16 held-out set-ups | 0 | yes |
| B2 | spread at most 1.4e-10 degrees | 0.1 | yes |
| B3 | 4 of 4 built, each construction | 1 | yes |
| C1 | 7 switches; at a distance of 1e-9 on both sides 0 of 25 changed, spread at most 1.1e-4 degrees | 0; 0.1 | yes |
| K1 | 7 of 7 switches have two outcomes | 1 | yes |
| K2 | `offset_seam`: 22 meshes 62.84, three 68.11 to 68.38 degrees | 1 | yes |
| H1 | no file under `crates/*/src` differs from the lead's branch; `baseline_hashes` 0 failed | none; 0 | yes |
| H2 | 0 failed | 0 | yes |

**Which link the layers took.** One link for all layers of a mesh, as the code says: link 0 in 38 of the 40 set-ups, link 7 (Laplace-smoothed start, one-dimensional controls) in the two of the default fan with 12, 36, 12, 15, 9, 2, 15, 9, 3.

**Held-out angles** at `k` = 0, H1 and H2 [degrees]:

| | `pursuit` | `smoothed` | `camber_seam` | `camber_seam_h` |
|---|---|---|---|---|
| N1 | 80.35, 83.46 | 52.85, 52.81 | 58.39, 57.44 | 58.38, 57.46 |
| N2 | 76.23, 77.32 | 52.65, 53.56 | 59.96, 58.73 | 59.96, 58.73 |

**C2, beside a switch** (counts H1). "Band" is the largest of the distances 1e-14 to 1e-10 at which one of the 25 meshes took the other outcome:

| | Factor of the stagger | Outcomes and angles | At the switch | Band |
|---|---|---|---|---|
| N1 `pursuit` | 1.31783 | link 0 (90.00), refused | 8 and 17 | 1e-12 |
| N1 `smoothed` | 2.10403 | link 0 (90.00), link 1 (89.90) | 9 and 16 | 1e-11 |
| N1 `camber_seam` | 1.94556 | link 0 (75.75), link 1 (74.05) | 4 and 21 | 1e-11 |
| N1 `camber_seam_h` | none from 1.00 to 2.20 | | | |
| N2 `pursuit` | 1.25670 | link 0 (90.00), refused | 15 and 10 | 1e-12 |
| N2 `smoothed` | 1.49552 | link 0 (87.46), link 1 (87.25) | 14 and 11 | **1e-10** |
| N2 `camber_seam` | 1.71471 | link 0 (90.00), link 1 (89.95) | 13 and 12 | below 1e-14 |
| N2 `camber_seam_h` | 1.70593 | link 0 (86.27), link 3 (85.53) | 7 and 18 | 1e-12 |

**The estimate of the band was too small.** The exploration had 1e-12; one switch still has one changed mesh of 25 at 1e-10. The margin of C1 in the distance is therefore 10 and not 100. A stagger that somebody writes down lies in such a band by accident only; a search or an optimisation that closes in on a switch gets there.

**The angle at a switch.** The jumps are at most 1.70 degrees here and 13.2 in the exploration (86.17 to 72.98). All switches found, here and there, lie on meshes above 72 degrees, so rule SV101 (70 degrees) already warns. That is an observation on ten switches (seven here, three in the exploration), no law.

**Mutations** (both on the suite test): MU1, the chain starts at link 1 for an odd last bit: caught, five of the six rows change their link and `pursuit` is refused. MU2, 3 passes for such a stagger: caught, the link stays and the angle spreads by 1.5 to 20 degrees; the `pursuit` row does not see it, since `pursuit` does not smooth.

**Decision.** Every row is met, both mutations are caught, and docs/meshing.md says where the last digit counts: **done**. No construction had to be named for a miss, so no cure is proposed.

**Not proven.** The suite test has not been run on Linux. Only the staggers were changed. The band was measured at seven switches at one mesh size.

Size (agent), actual: done; 1; 0; 1; 200000

### Open questions

None.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1424, 2026-12-24, done: the last digit of the staggers changes neither the link of the fallback chain nor the largest angle of pursuit, smoothed, camber_seam and camber_seam_h meshes. On 40 set-ups (six blades, two sizes each, 25 changes of the last digits; 16 of them on two blades not probed before) no mesh took another link, and the angle moved by at most 1.3e-8 degrees. One link serves all layers of a mesh: 0 everywhere, 7 on the finer mesh of the default 120 mm fan. Exception: beside a stagger at which the chain switches, the last digit decides the link, in a band that reached 1e-10 of the stagger; seven such switches were bisected on the two new blades, with jumps of up to 1.7 degrees (13 in the exploration), all on meshes above 72 degrees. docs/meshing.md says so. Control: offset_seam moves by 5.5 degrees. No library code changed. Linux was not run.

> No follow-up.
