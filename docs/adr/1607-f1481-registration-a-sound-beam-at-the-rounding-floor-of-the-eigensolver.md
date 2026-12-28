# ADR 1607: F-1481 registration: a sound beam at the rounding floor of the eigensolver

Status: **REGISTERED 2026-12-27, written before any code of F-1481 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-27 and under [the rules](../process/agent-rules.md), version 10. Branch `f1481-modal-default-tolerance`. Base: d816b39e1 (origin/main).

Size (agent): done; 0; 0; 0; 250000

Acceptance (the follow-up `modal-default-tolerance` of [ADR 1597](1597-f1460-registration-wrong-set-ups-that-the-engine-must-name.md), word for word): "Every limit not stated here is registered in the ADR before the run. The beam of ADR 1597 (2 m, 0.1 m square, 40 x 2 x 2 Hex8, held at one end) asked for three modes at the default settings gives its frequencies within 1e-8 of those with four modes and residual_test = "backward", or the message names the setting to change. The cause, the last of an equal pair of modes left out or rounding, is shown by a control. Results of cases that converge today keep their bits."

## Where it stands

Known before this record: the beam asked for three modes ends with an error after 200 iterations, a relative residual of 2.7e-10 against the tolerance 1e-10 (section "Amendment 1" of ADR 1597). ADR 0354 gives the floor of the default residual `||A x - mu M x|| / ||A x||` as `c eps ||A|| / mu` and chose to leave the default as it is. The solver already takes a whole cluster into its test (gap 1e-6, ADR 0283 D6), so an equal pair that is cut by the asked number is iterated and tested together. Rounding is therefore the expected cause; the controls decide.

Three case files of `mode_wall_f1051` end the same way today (`coriolis_whirl`, `tet10`, `tet10_flat`; largest residual 4.8e-10); two of them have a twin that differs only in `residual_test = "backward"`.

## Design

- **D1. The rounding bound.** The product `A x` of a row with `p` entries has a rounding error of at most `gamma_p |A| |x|`. A residual with `||r|| <= (p + 2) eps (||A||_inf + |mu| ||M||_inf) ||x||`, with `p` the most entries in a row of `A` or `M`, is not larger than the rounding of its own products: more iterations have nothing left to reduce.
- **D2. Acceptance at the cap.** Only with the default residual test, and only where the solver ends with `NotConverged` today (the last iteration allowed, some wanted pair above the tolerance): if every wanted pair is within the bound of D1 and has a relative residual of at most 100 times the tolerance (1e-8 at the default), the iterate goes on to the Sturm count and is returned as a converged one is. The factor 100 is what the acceptance allows for the frequencies; an asked smaller tolerance keeps its proportion. Nothing is computed before the last iteration, and no line of the way to a converged result changes: such results keep their bits. The report shows such a run by `iterations` = 200 and by its residuals, as they are.
- **D3. The message.** Where every pair is within the bound of D1 but one is above 100 times the tolerance, the error says that the residual is at the rounding of the model and names `residual_test = "backward"`. This is a new variant of `EigenError`; `NotConverged` keeps its form and text for a run that is really not converged.
- The repair is in `lowest_eigenpairs`, so modal, pre-stressed, rotating, cyclic, transformed and superelement modes all have it. The buckling solver has the scale-aware test as its default and is not touched.

## Checks

New tests and programs only, hosted Windows and Linux, each row once. "Base" is the program of d816b39e1.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K0 base: the beam, three modes, default | ends with the error | ADR 1597 | 2.7e-10 | 2.7 | control |
| K1 base: the same with four modes, so that no pair is cut | ends with the error: the cut pair is not the cause. If it converges, the pair is a part of the cause and D2 is reconsidered before any other run | acceptance | error | recorded | control |
| K2 base: section 0.1 x 0.12 m, three modes, no equal pair | recorded, beside K1 | acceptance | error | recorded | control |
| K3 only the rounding removed: the iteration of the solver written in the test with vectors, products and solves in twice the digits; same matrices, start, subspace size, residual test and tolerance | every wanted pair at most 1e-10 within 30 iterations, while the solver itself with that start uses 200 and stays above 1e-10 | D1; ratio of the 4th to the 12th eigenvalue | about 10 iterations; residual under 1e-11 | 3 | control |
| F three modes at the default settings against four with `backward`, and against the values of K3 | relative difference of each frequency at most 1e-8 | acceptance | 1e-10 | 100 | code verification |
| W `tet10_flat` and `coriolis_whirl` against their `_backward` twins by `rcfd solid` | they end without an error; each frequency within 1e-8 | D2 | 1e-10 | 100 | code verification |
| N a pencil that is not at its floor (second differences, n = 200, 2 pairs, 3 vectors) stopped at the iteration where its residual first is under 1e-8 | `NotConverged`, residual between 1e-10 and 1e-8 | D1: the bound is 4.5e-12 there | error | 200 | code verification |
| X the beam 100 m long, three modes | the default ends with an error that names `residual_test = "backward"`; with that setting it gives its modes | D3 | floor 1e-7 to 1e-5 | 10 | input refusal |
| S `rcfd solid`, base against branch, on every case file of `solid_cases`, `solid_cases_si` and `mode_wall_f1051` | every case that ends without an error on the base: equal exit code and bytes of all files; those that change are only the three named above | rule 3; acceptance | equal | exact | unchanged default output |
| T the existing tests of `lowest_eigenpairs` and of modal analysis, unedited; the whole set in the pull request | 0 failed | rule 3 | 0 | exact | unchanged default output |

## Mutations

- MU1 the acceptance of D2 left out: F. **Committed as a patch.**
- MU2 the bound of D1 not asked: N.
- MU3 the factor 100 not asked: X.

## Decision rule

**done** when every row is met and MU1 to MU3 are caught on both systems. **partial** otherwise.

## Not covered

Fewer iterations: such a run still makes all 200. The default residual test itself (ADR 0354 left it to the user). `lowest_buckling_factors` with `residual_test = "relative"`.

## Sources

ADR 0283, 0284, 0354, 1120, 1597, read in the repository. The rounding bound of a product is the standard one and was derived here; no outside source.

## Amendment 1 (2026-12-27, after run 1, 52074383942, before run 2)

No limit changes.

**Read from run 1, the same on both systems.** K0: the base ends with the error, largest residual 2.7e-10. K1: with four modes, so that no pair is cut, it ends with the error too, 2.9e-10. K2: without an equal pair as well, 2.0e-10. The cut pair is not the cause, and the repair of D2 stands. In the test F was met (its message comes after the limit is asked), and N and X were met. That rounding is the cause is not shown yet: K3 stopped on a fault of the test.

**Two faults of the checks.**

- K3: the reduced matrices, symmetric but for rounding, were given to the dense solver, which refuses them. The solver itself takes the mean of the two triangles; the test now does so too.
- S and W compared the base with itself. Both programs were built in one target folder, and cargo took the crates `rcfd-linalg` and `rcfd-fem` of the base for up to date. S of run 1 proves nothing, and W missed. Now each program has its own target folder, the job stops if the two are the same file, and S also compares what the program prints.

**D4, a condition of the lead.** A result taken at the floor says so in words, with the residual reached and the tolerance asked, in the `warnings` of the report and on the command line; no other run gets a byte more. To hold this by construction, `lowest_eigenpairs` takes such pairs only within `taking_at_floor`, whose caller receives each solve that did. The solid case file is the only caller. Any other use of the library ends with the error of D3, which names the setting. A tolerance that the case gives is treated alike: taken only with the sentence.

| Check | Limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- |
| L the beam of F: one warning with the residual reached and the tolerance; with `backward` none; the solver called without `taking_at_floor` | as stated; the error of D3 | met | exact | code verification |
| L with `tolerance = 5e-11`, and with 1e-12, whose hundredfold is under the floor | the sentence names 5e-11; the error names `residual_test = "backward"` | met | exact | code verification |
| L on the command line: K0, K1, K2 and the three files of W by the program of the branch | exit 0, the sentence printed and in the report; on no case of S that ends without an error on the base | met | exact | code verification |

- MU4 the sentence left out of the report: L.

## Addendum 1 (2026-12-27): results

Run 2, [52078710629](https://github.com/c4ss/rcfd/actions/runs/52078710629), Linux and Windows, both green, with the commit 75ea9f276 of this branch. The numbers are the same on both systems. The program of the base was built in a target folder of its own; the job stops if the two programs are the same file, and they are not: they also differ in what K0 to K2 and the three files of W give.

| Check | Limit | Result | |
| --- | --- | --- | --- |
| K0 base, three modes | the error | the error, 2.7e-10 | met |
| K1 base, four modes, no pair cut | the error | the error, 2.9e-10 | met |
| K2 base, no equal pair | recorded | the error, 2.0e-10 | recorded |
| K3 twice the digits | at most 1e-10 within 30 iterations; the solver 200 and above | 3.4e-12 after 7 iterations; the solver with the same start 2.8e-10 after 200 | met |
| F against four modes with `backward`; against K3 | 1e-8 | 1.7e-15; 1.0e-11 | met |
| W `coriolis_whirl`; `tet10_flat` against their twins | 1e-8 | 8.8e-12; 6.7e-16; `tet10`, which has no twin, ends without an error too | met |
| N | `NotConverged` between 1e-10 and 1e-8 | `NotConverged` at 3.5e-9 | met |
| X | the error names the setting; with it the modes | named, at 7.5e-6; with `backward` 2 iterations | met |
| L the beam; 5e-11; 1e-12; the library alone; command line | amendment 1 | the sentence with 2.7e-10 and 1e-10; with 5e-11; the error names the setting; the error; told in 6 of 6 | met |
| S | equal but for the three files | 47 cases: 44 equal in files, exit code and printed text; the 3 of W changed from the error to a result | met |
| T, 14 neighbouring test files | 0 failed | 0 failed | met there; the whole set runs in the pull request |

The cause is rounding: the same iteration with the same matrices and start reaches the tolerance as soon as its vectors, products and solves have twice the digits, and it fails on the base with no pair cut (K1) and with no equal pair (K2).

Mutations, on both systems: MU1 caught by F, L and X; MU2 by N alone; MU3 by X and L; MU4 by L (in the test of F and in its own).

Outcome by the decision rule: **done**, when the pull request's own run has met T.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

Not proven: nothing is said of models whose floor lies above 1e-8; they end with the message (X). The report of a project run has the sentence, its finish message does not.

Size (actual): done; 135 added lines of program, 270 of new tests and the committed patch; two hosted runs, 103 job minutes.

## For the lead: roadmap entries

> F-1481: done with ADR 1607, when the pull request is merged. Studio inventory and coverage: no change.
> The follow-up `modal-default-tolerance` of ADR 1597 is this item.

## Addendum 2 (2026-12-27): an existing test that the selection missed

T was not met in the pull request. Its run [52083954003](https://github.com/c4ss/rcfd/actions/runs/52083954003) failed in one existing test: `k_kt_kr_the_exclusion_corrected` of `crates/rcfd-api/tests/solid_case_load_only_combined_f1122.rs`, row KR of ADR 1285. The other shards are green.

**What it expects.** KR runs a Tet10 bar with a mass at its end at the default settings, once with `excluded_sets` and once on the mesh made by hand. Both had to be refused by the eigensolver with the same message, which showed that the refusal came from the set-up and not from the exclusion. D2 now takes these modes.

**Why it was missed.** The 14 files of T were chosen by name, as neighbours of the solver. Nobody searched for tests that expect a refusal. That search is now made over the tests of api, fem, linalg, mcp, workspace and cli and over the mutation patches. By reading, KR is the only active test whose expectation changes: the other refusals are of the reader, the build or the static solve, or come from a run stopped after 3 iterations or a singular matrix.

**Is the accepted result right?** Run [52097903696](https://github.com/c4ss/rcfd/actions/runs/52097903696), Linux and Windows, both green with the same numbers. The first two residuals are 1.88e-10 and 1.42e-10 after 200 iterations. The limit 1e-8 is that of F and was set before the run. This check (KC) was a program of the gate branch and is not kept.

| KC: the four frequencies of KR at the default settings against | Limit | Largest relative difference |
| --- | --- | --- |
| `residual_test = "backward"` | 1e-8 | 8.3e-14 |
| `backward` with tolerance 1e-14 | 1e-8 | 6.7e-16 |
| the iteration of K3 in twice the digits (7 iterations, residual 5.2e-12) | 1e-8 | 1.2e-12 |

The report has the warning of D4 at the default settings and none with `backward`. The acceptance is right, and the source stays as it is.

**The edit asked of the maintainer.** KR compares both runs as K does: equal `.vtu` bytes and equal reports, with the residuals and the warning in them. In the same run this gave 211881 equal bytes and equal reports. A refusal by the eigensolver is then no longer compared; L1 still compares one of the static solver. When this was written the edit was not approved and not applied.

**The same run also had** 24 existing test files, 169 passed and 0 failed, 29 ignored; and the ignored record `k_kt_the_exclusion_gives_the_bits_of_the_mesh_by_hand` of ADR 1285, which now passes with 24 of 24 members. The reason in its `#[ignore]` is out of date. It is left as it is.

The statement of addendum 1 that the item is done waits for this edit and a green run of the pull request.

## Addendum 3 (2026-12-27): the edit of KR is approved

The maintainer approved the edit of `crates/rcfd-api/tests/solid_case_load_only_combined_f1122.rs` on 2026-12-27 14:42 UTC (point 38 of the lead's list, patch `eb8a9e31da3cee7d`). It is applied as a commit of its own, word for word the edit that run 52097903696 had.

Existing tests edited: this one. Goldens and mutation patches: none.

## Amendment 2 (2026-12-27, before its code has run): the finish message of a project run

A project run of a solid case (F-1472) writes the sentence of D4 into its report only. Its finish event, which the run list shows, now ends with the same sentence after `; warning: `, in both ways of the driver. Only this warning is added: the texts of all other runs stay.

| Check | Limit | Kind |
| --- | --- | --- |
| R the beam of F and `coriolis_whirl` through `rcfd-solid-run` | the finish event is its text of before and the warning of the report, word for word | code verification |
| R the beam with `backward` and `static` of `mode_wall_f1051` | the text of before, nothing added | unchanged default output |
| T the existing tests of project runs of solid cases, in the pull request | 0 failed | unchanged default output |

Mutation MU5: the sentence left out of the finish event: R. Committed as a patch.
