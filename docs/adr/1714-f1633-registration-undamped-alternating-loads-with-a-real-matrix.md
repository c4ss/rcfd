# ADR 1714: F-1633 registration: undamped alternating loads with a real matrix

Status: **REGISTERED 2026-12-28, written before any code of F-1633 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1633-real-alternating](briefs/f1633-real-alternating.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the head of `f1628-fatigue-states`, ADR 1709.

Size (agent): done; 0; 0; 0; 150000

Read: the files of the brief's reading list, `harmonic_direct.rs` (the entries of the matrix, both solves), `complex.rs`, `mpc.rs` (`expand`, `transpose_times`), `solve_part2` in `solid_case.rs`.

## What is there

The alternating case of `[fatigue]` solves `(K - w^2 M) x = F` with a complex factor. Without damping every imaginary part is zero. On a part of 49 thousand nodes the complex factor takes 7.0 GB and about 23 minutes, a real one 3.5 GB and about 4 minutes (calculated by ADR 1713). `[solver]` beside `mean_loads` and `alternating_loads` is neither read nor refused.

## Are the numbers the same?

Both factors take the same reverse Cuthill-McKee order of the same pattern, and their loops do the same operations in the same order (`skyline.rs`, `cskyline.rs`). What is left are the signs of zeros, because `a c - b d` and Smith's division also add zeros. Followed through the loops:

- The entries of the matrix are sums that start at +0, so no entry and no imaginary part is -0. The sums of `cdot4` start at +0 too. So `u`, `d` and `t` have the real values bit for bit and the imaginary part +0.
- With a pivot above zero, `l` and the result of the division have the real value and the imaginary part +0. In the back substitution an unknown is never -0 before the subtraction, so the product's zero does not matter. The imaginary part of the solution is +0 everywhere.
- A load entry of -0 becomes +0 in the complex division. The real way adds +0 to the right-hand side first.
- With a pivot below zero, zeros of either sign come up. This happens only above the first natural frequency.

So for a matrix with positive pivots the two ways give the same bits, zeros included.

## Design

- **D1, the option.** `DirectHarmonicOptions::real_undamped` (default `false`). With it, a frequency at which every entry of the matrix and of the right-hand side has the imaginary part zero is solved by the real envelope factor with positive pivots. The imaginary part of the answer is set to +0. This holds on the plain path and on the transformation path. The supernodal factor is not changed.
- **D2, everything else as before.** With damping, a complex load or any refusal of the real factor, the complex solve of today runs. So a frequency above the first mode and a resonance give the results and the messages of today, for the price of the real attempt.
- **D3, the resonance test.** The complex factor refuses a pivot `d <= tau s`, with `s = |a_ii| + sum |u l|`. The real factor gets the same test by a new function `SkylineLdlt::factor_relative(a, options, tau)`; `factor_with` is the same with `tau = 0`.
- **D4, `[fatigue]`** sets the option. No other analysis does, so a sweep of `[direct_harmonic]` above the first mode does not pay for the attempt.
- **D5, `[solver]`.** `method = "direct"`, which is also the default, is what the two solves do: accepted, nothing moves. `method = "cg"` beside `mean_loads` and `alternating_loads` is **refused** at `solver.method`. To honour it would move the results of a file that has the key today within the tolerance of the iteration, and `K - w^2 M` is not positive definite above the first mode, which CG needs. The message names `[fatigue.states]`, which reads the key (ADR 1709 D14).

A file that has `cg` there today ran and will be refused. No file in the repository has it.

## Checks

New files `crates/rcfd-fem/tests/harmonic_real_f1633.rs` and `crates/rcfd-api/tests/solid_case_fatigue_solver_f1633.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A real way against the complex way: a bar of Hex8 and of Tet10, two materials, a rigid set with a spring; at 0, 0.3 and 0.95 of the first mode; a load with entries -0 | the same bits of the real and the imaginary part | the section above | equal | exact | unchanged default output |
| B above the first mode, with a loss factor, and with a complex load | the same bits | D2 | equal | exact | unchanged default output |
| C at 0.999 of the first mode with a resonance limit of 1e-2: refused both ways, on both paths | the same message | D3 | equal | exact | input refusal |
| D `SkylineLdlt::factor_relative` with `tau = 0` against `factor`; with a limit above and below the smallest relative pivot | the same factor; refused; accepted | D3 | met | exact | code verification |
| E time of the real way over the complex way, about 20 000 equations with a mean width of 1500 | at most 0.5 | tolerance table, a ratio where a speed-up is the claim | 0.4 | 1.25 | code verification |
| F `[fatigue]` of the repository's case: the response of the run against `DirectHarmonic` with the default options | the same bits | D4 | equal | exact | unchanged default output |
| G `[solver]`: `direct` gives the report and the `.vtu` of a file without the key; `cg` is refused at its key and line; `cg` with states is taken | equal; refused; taken | D5 | met | exact | input refusal |
| H every existing test, unedited | 0 failed | D1 | 0 | exact | unchanged default output |

E is heavy: an ignored test, run once by name on a hosted machine.

Mutation: the real factor ignores `tau`. C must fail. Committed as a patch.

## Decision rule

**done** when A to H hold and the mutation is caught. If A or F fails, the option is taken out of `[fatigue]` and the item is **partial**.

## Not covered

A real solve for `[direct_harmonic]`, for frequencies above the first mode, and with the supernodal factor. An iterative solve of the alternating case.

For the lead: roadmap entries

- F-1633: the proposal is `docs/roadmap/proposals/1714-F-1633.json`; its status holds only after A to H and the mutation have run.

## Results 1 (2026-12-28, Windows, hosted run 52203365466, only the new test files)

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| A | 0 of 378 (Hex8, two materials, rigid set with a spring) and 0 of 486 (Tet10) values differ in a bit, at every frequency, on both vectors | the same bits | yes |
| B | 0 values differ in a bit: above the first mode, with a loss factor, with a complex load | the same bits | yes |
| C | refused both ways with the same message, on both paths | the same message | yes |
| D | met | exact | yes |
| F | the same bits | the same bits | yes |
| G | met; the message names `solver.method`, its line and `[fatigue.states]` | met | yes |

E is an ignored test that times the run alone on a machine; it, H and the mutation have not run.

## Results 2 (2026-12-28, Windows, hosted run 52230854189, 88 test files by name)

The run took 72 older test files, those that a solid case can touch, and the 16 new ones of this and the neighbouring items, on a branch that holds all of them (F-1575, F-1628, F-1633, F-1632 and F-1640). Of the older files 332 tests passed, 54 are ignored in the source and 6 failed. All six are tests of the digests of the schemas, in the files named under "Existing tests that move" of ADR 1709. They give the values that were computed for them before the run: 0x97a7a9f41773c9c4 in four files, 0x64f24c118316fc6e in `solid_keys_in_schema_f1074.rs` and 0x579a57de96076cc6 in `solid_case_random_fatigue_f605.rs`. No other test failed.

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| H | 0 failed beside the six constants of ADR 1709, which this item does not move, in 72 files | 0 failed, every existing test | for these files; the others have not run |
| Mutation (`harmonic_real_f1633.mutation.patch`) | `c_a_resonance_is_refused_with_the_same_words` fails | must fail | yes |

E, the time, has not run: it is an ignored test that needs a run by its name.
