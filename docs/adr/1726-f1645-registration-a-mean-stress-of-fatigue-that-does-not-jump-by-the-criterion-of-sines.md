# ADR 1726: F-1645 registration: a mean stress of fatigue that does not jump, by the criterion of Sines

Status: **REGISTERED 2026-12-28, written before any code of F-1645 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1645-mean-stress-sines](briefs/f1645-mean-stress-sines.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: afacff55e, the branch of F-1640, which is not on main yet.

Size (agent): done; 0; 0; 0; 200000

Read: the files of the brief's reading list, the setup, run and report of `[fatigue]` in `solid_case.rs`, and the source below.

## The source

G. Sines, *Failure of Materials Under Combined Repeated Stresses With Superimposed Static Stresses*, NACA Technical Note 3495, November 1955 (public, [NASA report server](https://ntrs.nasa.gov/citations/19930087814)), read: pages 1 to 18 and the limitations on page 19. It reviews tests of others and adds some of its own. What it says:

- A static pull lowers the alternating stress that a metal stands, a static push raises it, about linearly (page 13).
- A static torsion does not change the alternating torsion or bending, as long as it stays below the yield strength (pages 13 and 14).
- The sum of the static normal stresses explains both: it is the first invariant of the tensor, and it is zero for torsion (page 15).
- The criterion (page 15): `(1/3) sqrt((p1 - p2)^2 + (p1 - p3)^2 + (p2 - p3)^2) <= A - alpha (Sx + Sy + Sz)`, with `p` the amplitudes of the alternating principal stresses, `S` the static normal stresses, and `A` and `alpha` constants of the material for a number of cycles, from two pull tests with different mean stress (page 16).
- It is not for cast iron and other metals with flakes or small cracks (page 19), and not for stresses above the yield strength.

Times `3/sqrt 2` the left side is the von Mises stress of the alternating tensor, and the criterion reads `a <= S - k I`, with `I` the sum of the static normal stresses. For one pulled axis `I` is the mean stress. The Goodman line `a = S (1 - m/s_u)` with `m = I` is this criterion with `k = S/s_u`: the second constant comes from the ultimate strength in the place of a second test.

## Design

- **D1, the value.** `fatigue.equivalent = "sines"`; in the library `Equivalent::Sines`. The amplitude is that of `von_mises`, bit for bit. The mean is the sum of the normal stresses of the mean tensor, with its sign.
- **D2, the correction stays.** `goodman`, `gerber`, `soderberg` and `none` read this mean as they read the other. A mean below zero gives no credit, as today, although Sines's line gives one: the safe side, and the same rule for all measures. So the mean that counts is `max(I, 0)`, which is continuous; the signed von Mises stress is not where `I` passes zero.
- **D3, where.** `[fatigue.states]`, also with tables of strength over temperature, and `mean_loads` with `alternating_loads`. The static case of the latter is what the source calls static stress, and its amplitude at different phases is that of `von_mises`. Beside `[random_vibration]` the key `equivalent` is refused, as today.
- **D4, a history.** `equivalent_history` makes one signed number of a tensor, for counting. This criterion has no such number, since amplitude and mean are different measures. For `Sines` it gives values that are not numbers, which `turning_points`, `rainflow` and `rainflow_periodic` refuse. No case file reaches this.
- **D5, the report.** Only with `sines`: `mean_measure` = `sum of the normal stresses`; in `largest_damage` and `smallest_safety_factor` also `mean_sum_of_normal_stresses` and `mean_signed_von_mises`, both for the pair and the node of the entry; and `nodes_with_larger_signed_mean`. The sentence of the assumptions names the measure. The `.vtu` gets no new array.
- **D6, which nodes are counted.** The lead asked for the nodes where the two means differ in sign. There are none: the signed von Mises stress takes its sign from this very sum. What differs is the size. The von Mises stress is larger than the sum exactly where pull and push are mixed in the mean tensor (the sum of the products of its principal stresses is below zero), and that is where the sign of a small sum carries a large number. The count is of the nodes where the signed von Mises stress is larger in size than the sum by more than one part in a million, for the pair of the life, with the mean above or below zero.
- **D7, a refusal that comes sooner.** A mean at or above the strength of the correction stays refused with its node. Three equal pulls `p` give a sum of `3 p` and a von Mises stress of 0, so near a clamped edge, where the stress grows with every finer mesh, this measure can refuse a case that `von_mises` takes. The message is the present one, which names the node and the value.

## Existing tests that move

The key stands in `intermediate_schema()`, so its digest moves, in the six constants that ADR 1709 lists. None is edited here. Computed from the text of the schema, on top of the values that F-1628 needs:

| File | Constant | With F-1628 | With F-1645 |
| --- | --- | --- | --- |
| `solid_case_nonlinear_default_bits_f973.rs` | `S0[1]` | 0x97a7a9f41773c9c4 | 0xd92cff4d23a33f34 |
| `solid_case_nl_transient_f1142.rs` | `R0_SCHEMAS[1]` | 0x97a7a9f41773c9c4 | 0xd92cff4d23a33f34 |
| `solid_node_set_selectors_f1028.rs` | `S0[1]` | 0x97a7a9f41773c9c4 | 0xd92cff4d23a33f34 |
| `solid_rigid_modes_f1080.rs` | `R0[1]` | 0x97a7a9f41773c9c4 | 0xd92cff4d23a33f34 |
| `solid_keys_in_schema_f1074.rs` | `G1[1]` | 0x64f24c118316fc6e | 0xd4988e9c2840ab9e |
| `solid_case_random_fatigue_f605.rs` | the limit of S1 | 0x579a57de96076cc6 | 0x149f98e6bd18a5b6 |

## Checks

New files `crates/rcfd-fem/tests/fatigue_sines_f1645.rs` and `crates/rcfd-api/tests/solid_case_fatigue_sines_f1645.rs`. The curve is `sigma_f` = 900 MPa, `b` = -0.09, design life 1e6, `S = 900 (2e6)^b` = 243.9 MPa, Goodman with `s_u` = 600 MPa; the safety for `m >= 0` is `S/(a + S m/s_u)`, else `S/a`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A one axis, pulled and pressed, from 0 to `s` and between unequal ends: amplitude, mean, life and safety of `sines` over those of `von_mises`, for a pair and for mean with alternating stress | 1e-12 relative | the sum is the von Mises stress | 1e-15 | 1000 | closed form |
| B two equal axes, 0 to (80, 80, 0) MPa: `a` = 40, mean 80, `von_mises` has 40 | 1e-12 relative | by hand | 1e-15 | 1000 | closed form |
| C mean of pure shear of 100 MPa in each of the three planes, alternating 50 MPa along x: mean 0, life and safety those without a mean; `von_mises` has a mean of 173.2 MPa | mean 0 exact; 1e-12 | by hand; page 14 of the source | 0; 1e-15 | exact; 1000 | closed form |
| D near a sum of zero: mean (50 + e, -50, 0) MPa, alternating 50 MPa, `e` from -10 to 10 MPa in 200 steps: safety against the formula with `max(e, 0)` | 1e-12 relative | by hand | 1e-15 | 1000 | closed form |
| D2 the same for `e` = -1 Pa and 1 Pa: change of the safety; that of `von_mises` | at most 1e-6; above 1 | by hand: 4e-8, and 4.88 - 2.86 = 2.0 | 4e-8; 2.0 | 25; 2 | smoothness |
| E pressure alone, 0 to (-p, -p, -p): amplitude 0, mean -1.5 p, no damage, safety infinite; three equal pulls of 30 MPa as mean with 50 MPa alternating along x: mean 90 MPa | 1e-12; the first exact | by hand | 1e-15 | 1000 | closed form |
| F case file with states: a block with (100, -60, 0) MPa and without load: `a` = 70, mean 20, signed von Mises 70, safety 3.121 against 2.477; both entries of the report, and all nodes counted | 1e-8 relative; exact count | by hand | 1e-12 | 1e4 | closed form |
| F2 the same block with (100, 60, 0) MPa: no node counted; with (-100, 60, 0): the mean is -20 and the safety 3.484 | exact; 1e-8 | by hand | exact; 1e-12 | exact; 1e4 | closed form |
| G case file with `mean_loads` (100, -60, 0) MPa and `alternating_loads` 50 MPa along x, far below the first natural frequency: mean 40, signed 140, all nodes counted | mean 1e-8; amplitude 1e-3 (inertia) | by hand | 1e-12; 1e-5 | 1e4; 100 | closed form |
| H `sines` beside `[random_vibration]` and an unknown value: refused at `fatigue.equivalent` with its line | met | D3 | met | exact | input refusal |
| I a case without the key and with `von_mises`: the same report and `.vtu`, and none of the new names in them | equal bytes | rule 3 | equal | exact | unchanged default output |
| J states with a uniform temperature of 400 K and tables of strength: safety by hand from the strengths at 400 K | 1e-8 relative | by hand | 1e-12 | 1e4 | closed form |
| K a sum at the ultimate strength (three pulls of 200 MPa as mean): refused with the point; `von_mises` takes it | met | D7 | met | exact | input refusal |
| L the history for `Sines` is refused by `rainflow` | met | D4 | met | exact | input refusal |
| M every existing test, unedited but for the six constants above | 0 failed | rule 3 | 0 | exact | unchanged default output |

Mutation: `fatigue_sines_f1645.mutation.patch`, the sum without the third normal stress: E must fail (B, C and D have no third stress).

## Decision rule

**done** when A to M hold in the pull request on every system it runs on and the mutation is caught; **partial** otherwise.

## Not covered

The credit for a mean below zero. A second fatigue test in the place of the ultimate strength. The hydrostatic part of the alternating stress (the criterion of Crossland takes the largest of the cycle; not read, not made). Stress axes that turn between states: the amplitude is that of the difference of the tensors, as before. Metals with flakes, where `max_principal` stands nearer to the tests the source quotes.

For the lead: roadmap entries

- F-1645: the proposal is written with the results.

## Results 1 (2026-12-28, the built program on the case texts of the tests; no test has run yet)

The program was built from this branch and run on this machine on twelve case files of one block. This is no test run: A to E, L and M and the mutation wait for the hosted run.

| Case | Safety, program | By hand | With `von_mises` |
| --- | --- | --- | --- |
| F (100, -60, 0) MPa | 3.121321 | 3.121321 | 2.477022 |
| F2 (100, 60, 0) MPa | 3.204353 | 3.204353 | 3.977876 |
| F2 (-100, 60, 0) MPa | 3.483788 | 3.483788 | 3.483788 |
| J at 400 K | 2.444651 | 2.444651 | not run |
| G mean and alternating loads | 3.680551 | 3.680557 without inertia | not run |

Both means of the report are those by hand, and the counts are 27, 0, 27, 27 and 27 of 27 nodes. In F2 with two equal signs the new measure is the stricter one: the mean is 80 MPa against 43.6 MPa. K: three pulls of 401 MPa, a mean of 601.5 MPa, are refused with the point, and `von_mises` takes them; the case is a little above the 200 MPa mean of the table, because exactly at the strength the rounding of the solve decides. H: an unknown value is refused at its line. I: without the key and with `von_mises` the report and the `.vtu` are equal.

## Results 2 (2026-12-28, Windows, hosted run 52240555802, 19 test files by name)

96 tests passed, 3 are ignored in the source and 7 failed. The mutation was caught, 1 of 1.

- **A to E, K and L of the library, F to K of the case file:** all 12 tests passed.
- **Six failures** are the digests under "Existing tests that move", one in each of the six files, with the values of the last column.
- **The seventh** is `i_the_schema_gains_the_states_and_four_texts` in `solid_case_fatigue_states_f1628.rs`, a new file of F-1628 that is not on the main branch. The registration missed it: the test takes the additions of F-1628 out of the schema and compares the rest with the digest of the main branch, and `sines` was still in it. It gave 0x0fb0cbbf87c13aa8 for 0xaeaf4948b34f74fa.

M stays open: six constants, the older files that this run did not name, and Linux.

## Amendment 1 (2026-12-28, after Results 2): the test of F-1628 takes this value out too

The lead decided it. The test now also takes `sines` out of the values of `equivalent`, where it must be the last one, and puts the old text of the key back. Its digest is not changed. So it still proves that the schema is that of the main branch plus these named things and nothing else, now for F-1628 and F-1645 together.

Two consequences for the order of the pull requests:

- F-1645 goes to the main branch in the same pull request as F-1628 and F-1633. The branch for it is `f1628-f1633-f1645-fatigue`, F-1645 on top of F-1633, without the estimate of F-1632 and the temperature of F-1575 and F-1640.
- Check J needs the tables of strength of F-1640. It moves, unchanged, to `solid_case_fatigue_sines_strength_f1645.rs`, which comes with F-1640. So the base of this ADR is now F-1633, and that of J is F-1640.

## Results 3 (2026-12-28, Windows, hosted runs 52244279583 and 52244283171)

- **The branch for the pull request** (d03cc17de, run 52244279583): `solid_case_fatigue_states_f1628.rs` with amendment 1, `solid_case_fatigue_sines_f1645.rs` and `fatigue_sines_f1645.rs` pass. So the schema without the additions of F-1628 and F-1645 has the digest of the main branch again.
- **The trial merge** with contacts, preloads, friction, temperature and the estimate (466ed6257, run 52244283171): 67 test files by name, all 57 files `solid*` of `rcfd-api` among them. 323 tests passed, 35 are ignored in the source and 6 failed: the digests under "Existing tests that move", one in each of the six files, with the values of the last column. Check J passed there in its own file.

A to L hold. M stays open: the six constants, the rest of the test list and Linux.

## The six checksums (2026-12-28)

The maintainer approved the change of the six stored checksums on 2026-12-28. They have the values of the last column of "Existing tests that move"; in `solid_case_random_fatigue_f605.rs` the printed text beside the constant changes with it. No other line of these files changes. `i_the_schema_gains_the_states_and_four_texts` now shows all three old checksums: with the settings of F-1628 and F-1645 taken out the schema has 0xaeaf4948b34f74fa again, without the four keys of F-605 0x0bb60c9a093c4d8c, and without the other keys of F-1074 0xa2522fa6b9efe42a.
