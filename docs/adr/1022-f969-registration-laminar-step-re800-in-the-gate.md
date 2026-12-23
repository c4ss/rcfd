# ADR 1022 (F-969): never merged, superseded by [ADR 1379](1379-f969-registration-the-laminar-step-at-re-800-with-the-inlet-of-each-source.md), kept as a record

# ADR 1022: F-969 registration: the laminar backward-facing step at Re_D 800 in a test the gate runs

Status: **REGISTERED 2026-12-05, written before any code of F-969 and before any run of its checks.** Before this text
nothing of F-969 was written or run: the files under "What was read" were read, the branch was at aab26428 (the brief's
commit, the fixed base of this work), the two planned solver mutations were compiled on a scratch copy of the base (below),
`df -h /e` gave 448 GB free on E: and the machine had 14 GB of free memory. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f969-bfs-re800-reattachment.md` ([the brief](briefs/f969-bfs-re800-reattachment.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f969-bfs-re800-reattachment`,
based on aab26428e276b9b812346c11835b81536f972491 (main plus the local merges of F-1091 and F-1097 and the lead's briefs).
Scratch folder `E:/projects/cfd/w49i-work/f969-bfs-re800-reattachment-scratch`; `CARGO_TARGET_DIR` is its `target`, used
by no other worktree; `CARGO_BUILD_JOBS=8`; `TMP` and `TEMP` its `tmp`.

Size (agent): done; 0; 3; 0; 230000

## The item

The acceptance of F-969, read from `docs/roadmap.json` by a script, in clauses:

- **a1** Every limit not stated in the acceptance is registered in this ADR before the run.
- **a2** The reattachment length of the step of expansion ratio 2 at Re_D 800 lies within the published values 11.48 to
  12.20 recorded in `docs/reference-data.md`, section "Wave 30B: incompressible validation data actually read".
- **a3** It does so by the checks S1 to S3 of [ADR 0060](0060-wave30b-incompressible-validation.md) or their registered
  successors.
- **a4** On current main.
- **a5** In tests the gate runs.
- **a6** Milestone `backward-facing-step`, headline: the lead's (the milestone file is his, ADR 0775 answer 2); this work
  changes nothing for it.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entry of F-969 (by a script).
[ADR 0775](0775-f871-registration-six-further-simulation-milestones.md) in full (its open question 1 proposes this item
with the acceptance above) and [ADR 0060](0060-wave30b-incompressible-validation.md) in full (R2, case set-up V2, mesh
sequence V2, checks S1 to S3, the addendum "V2 step (all met)"). In [the reference page](../reference-data.md): the section
"Wave 30B: incompressible validation data actually read" (its row "Backward step ER 2, Re_D = 800: ten published x_r/h
values 11.48 to 12.20", from arXiv:2507.16509 Table 2, verified as a quotation, the originals not read), the row of the
section "Laminar backward-facing step" for Re = 800, and the two backward-step rows of the section "Wave 31C". The
reference file `validation-data/reference/bfs_er2_re800_xr_literature.csv` (ten rows: Rogers and Kwak 11.48, Barton 11.51,
Erturk 11.834, Kim and Moin 11.90, Lee and Mateescu 12.00, Guj and Stella 12.05, Grigoriev and Dargush 12.18, Keskar and
Lyn 12.19, Gartling 12.20, Gresho et al. 12.20). The test files `crates/rcfd-api/tests/validation_bfs_step.rs` (whole; its
one test is ignored, "about 10 minutes"), `crates/rcfd-fv/tests/step_laminar.rs` (whole) and
`crates/rcfd-api/tests/validation_common/mod.rs` (lines 1 to 120: `reference_dir`, `read_rows`, `observed_order`,
`gci_fine`, `pct`, `Checks`). Of `crates/rcfd-mesh/src/gen.rs`: `StepSpec` (line 419) and the head of
`backward_step_graded` (line 507). Of `crates/rcfd-fv/src/convection.rs` lines 35 to 55 (`TvdLimiter::psi`); of
`crates/rcfd-fv/src/simple.rs` lines 785 to 845 and every use of `s.nu` and `settings.nu` (lines 795 and 835); of
`crates/rcfd-fv/src/diffusion.rs` `uniform_gamma` (line 281). [The test process](../test-process.md) section 7.4; of
`scripts/gate_test.py` the time limits (lines 100 to 160 and 275 to 285: 3600 s per test without a row) and the head of
`scripts/gate_limits.tsv` ("a test must take at most half its limit"). The times file of the gate of c76b2d81
(`w49i-work/gate-c76b2d81/*/times.tsv`): `validation_blasius_plate` B1 to B4 682 s and `validation_cavity_ghia` C2 433 s
run in the gate, not ignored. [The tolerance table](../process/tolerances.md). For the form: ADR 1008 and ADR 1019 (heads).
No outside source was read in this conversation: the reference values are those the repository records (rule 4), and the
method is ADR 0060's.

**Disclosure of prior knowledge.** ADR 0060's addendum gives x_r/h 11.2393, 11.6720 and 11.7965 on the meshes
[8,160,16,16], [16,320,32,32] and [32,640,64,64] (3640 iterations and 2166 s on the finest). The finest of this work is
the middle one of that sequence, so the measured value on it is known in advance; the limit of S1g is the published range
of the acceptance, not a number of mine. The two coarser meshes below were never run.

## Why a successor of S1 to S3 (a3, a5)

`validation_bfs_step.rs` holds S1 to S3 in one test that is `#[ignore]`d: the gate does not run it, and its finest mesh
took 2166 s (36 min) in ADR 0060, more than the 1800 s that half the gate's per-test limit allows. The acceptance needs a
test the gate runs, so this work registers successors with the same set-up, the same functional, the same convergence
criterion and the same arithmetic, on a sequence whose finest mesh is the [16,320,32,32] of ADR 0060. Rule 7 asks that a
new test of more than about two minutes be ignored; here the clause a5 is the point of the item, and the wave 30B tests of
the cavity and the Blasius plate run in the gate at 433 s and 682 s. The test is therefore not ignored; its run time is a
registered row (R) against the gate's own limit, and the lead is told its time (rule 7 deviation, decided here, before the
run). The existing ignored test is not edited and is not run (it is the heavy record of ADR 0060).

## Design

One new test file, `crates/rcfd-api/tests/validation_bfs_step_f969.rs` (header `ADR 1022`, `F-969`, rule 12), using
`validation_common` unchanged. No library, solver, schema, golden or existing-test change.

**Set-up (V2 of ADR 0060, unchanged).** `rcfd_mesh::gen::backward_step_graded` with `StepSpec { l_in: 2.0, l_out: 40.0,
h_in: 1.0, step: 1.0, depth: 0.1, n }` and `StepGrading::uniform()`; inlet the parabola `6 s (1 - s)` of mean 1 across the
inlet channel; walls no-slip; outlet zero-gradient velocity and fixed pressure 0; `SimpleSettings::new(1/400,
Coupling::Simplec)` (Re_h 400, Re_D = 2 Re_h = 800), `convection = Tvd(VanLeer)`, `h_from_solution = true`; at most 8000
iterations, converged when `max(res_u, res_p) < 1e-7`, stopped when it is not finite or above 1e8. The reattachment length
is the last negative-to-positive crossing of u in the first cell row above the floor, linearly interpolated, minus l_in, in
step heights (the function of `validation_bfs_step.rs`, written again in the new file). The reference range is read from
`bfs_er2_re800_xr_literature.csv` (minimum and maximum of its ten values).

**Mesh sequence (fixed now).** n = [9,180,18,18], [12,240,24,24], [16,320,32,32]: constant refinement ratio r = 4/3 in
both directions (9 x 4/3 = 12, 12 x 4/3 = 16; 180, 240, 320; 18, 24, 32), the cell aspect ratio of ADR 0060 (dx = 2/9,
dy = 1/18 on the first: 4). A ratio of 2 would need a coarsest mesh of 8 cells across the channel, half of ADR 0060's
coarsest; 4/3 keeps the sequence nearer the asymptotic range at a cost of about twice the finest mesh alone. Cells
(inlet block nxu x nyi plus downstream block nxd x (nyi + nys)): 9 x 18 + 180 x 36 = 6642, 12 x 24 + 240 x 48 = 11808,
16 x 32 + 320 x 64 = 20992 (the last equals ADR 0060's count for that mesh). The three run one after another in one test.

**Arithmetic beforehand (estimates, not limits).** From ADR 0060's three values with r = 2: observed order 1.80 and a
Richardson value 11.8467; the error 0.1747 on [16,...] then gives 0.2932 on [12,...] and 0.4921 on [9,...] (factor
(4/3)^1.8 = 1.678 a step), so x_r/h about 11.35, 11.55, 11.67, observed order about 1.8 and GCI_fine = 1.25 x 0.118 /
(11.672 x 0.678) = 1.9 %. Time: ADR 0060's finest took 0.59 s an iteration on 83968 cells; scaled by cells, the three
meshes need about 0.05, 0.08 and 0.15 s an iteration, and at 2000 to 3600 iterations each about 600 s together.

## Checks

All in `crates/rcfd-api/tests/validation_bfs_step_f969.rs` unless named otherwise. The test prints every measured value
with its limit and verdict (`Checks` of `validation_common`) and fails at the end if any of S1g to S3g missed. Commands
(spelling tested on the existing `validation_bfs_step` with `-- --list` before this commit):
`cargo test -p rcfd-api --release --test validation_bfs_step_f969` and, for the list check G,
`cargo test -p rcfd-api --release --test validation_bfs_step_f969 -- --list` and `... -- --list --ignored`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1g | a2, a3 | `s1g_to_s3g_step_re_d_800_reattachment_within_the_published_values`: x_r/h on [16,320,32,32] in the closed range from the smallest to the largest value of `bfs_er2_re800_xr_literature.csv` | within 11.48 to 12.20 | the acceptance of F-969 (a2); ADR 0060 R2 and S1 | 11.67 | 0.19 above the lower end, 0.53 below the upper | validation |
| S2g | a3 | same test: observed order p = ln of the ratio of successive differences over ln(4/3), and GCI_fine of x_r/h (safety factor 1.25, p limited to 1 to 2, `gci_fine` of `validation_common`) on the sequence | p at least 0.9 and GCI_fine at most 3 % | ADR 0060 S2 (the same limits, one sequence coarser) | p 1.8; GCI 1.9 % | 2.0; 1.6 | solution verification |
| S3g | a3 | same test: every run of the sequence converged (`max(res_u, res_p) < 1e-7` within 8000 iterations) | 3 of 3 converged | ADR 0060 S3 | 3 of 3, 2000 to 3600 iterations | about 2 in iterations | solution verification |
| R | a5 | wall time of the test in release on this machine, printed by the test and taken from the cargo output | at most 1800 s | half the gate's per-test limit of 3600 s (`scripts/gate_test.py`, `--timeout-max`; the rule of `scripts/gate_limits.tsv`, ADR 0740); the tolerance table, row "Run time or memory, as a budget" | 600 s | 3 | unchanged default output |
| G | a4, a5 | the S test is in the `--list` of the binary and not in `--list --ignored`, at the head; the file is a test root of `rcfd-api` (no `harness = false`, no `#[ignore]` in it) | listed; not ignored | the acceptance (a5) | as stated | 1 | code verification |
| NC1 | a2 | `nc1_the_band_is_the_published_range_and_rejects_values_outside_it`: the CSV has ten values, its minimum is 11.48 and its maximum 12.20 (exact `f64` equality with the parsed literals), and the band predicate used by S1g rejects 11.47, 12.21 and NaN and accepts 11.48, 11.84 and 12.20 | as stated | rule 16 (negative control); the acceptance (a2) | as stated | 1 | code verification |
| DE | a4 | `cargo test -p rcfd-api --release --test baseline_hashes` unedited; `git diff --stat aab26428 <head>` lists only the added test file, its mutation patch, this ADR, the proposal file and the step's topic page `docs/bfs-convergence-findings.md`; no file under `crates/*/src`, no golden, no existing test | 0 failed; only those files | rule 3; the tolerance table, row "Bit-identity of default output" | as stated | 1 | unchanged default output |
| P | a1 | `cargo fmt -p rcfd-api -- --check`; `cargo clippy -p rcfd-api --all-targets -- -D warnings`; `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1022-F-969.json`; `python scripts/process_report.py --check` | clean; 0 failed; the proposal passes; no failure but a generated file that is only not current | rules 7 and 9 | as stated | 1 | code verification |

On a4: this work runs on its fixed base, which is main plus local merges not yet pushed; "current main" is reached when
the lead merges, and the gate that runs after it is the run on main. The check of the files changed (DE) is against the
fixed commits aab26428 and the head, never against origin/main.

NC2 (reported, not a decision row): the band predicate applied to the coarsest mesh's x_r/h, which the arithmetic above
puts at about 11.35, outside the range: it shows the band can tell a coarse mesh from the finest.

## Mutations (rule 16)

Both change library code on a scratch copy of the base, `E:/projects/cfd/w49i-work/f969-bfs-re800-reattachment-scratch/mut`
(a `git archive` of aab26428), and were compiled there before this commit with both applied:
`cargo check --release -p rcfd-fv` (target `.../scratch/target/mutation`): "Finished `release` profile [optimized] target(s)
in 18.62s".

| Mutation | Change | Reach | Catcher | Expected |
| --- | --- | --- | --- | --- |
| M1 (committed) | `crates/rcfd-fv/src/convection.rs` line 46: `TvdLimiter::VanLeer => 0.0 * (r + r.abs()) / (1.0 + r.abs())`, the van Leer limiter returns 0, so the scheme is first-order upwind | every face of every van Leer transport; the test's momentum convection | S1g | x_r/h far below 11.48 (upwind numerical viscosity of order U dx/2 = 0.06 on the finest mesh, 25 times nu) |
| M2 | `crates/rcfd-fv/src/simple.rs` line 835: `uniform_gamma(&g, 1.25 * s.nu)`, the laminar momentum diffusion 25 % too large (the effective Re_h 320) | the momentum predictor of every `SimpleSolver` without a face viscosity (laminar); line 795 (pseudo-transient only) is not used by the test | S1g | x_r/h below 11.48 (Re_h 320 lies between the Re_h 200 and 400 points of `step_laminar.rs`, about 10) |

M1 is committed as `crates/rcfd-api/tests/validation_bfs_step_f969.mutation.patch`, made with `git diff` after the test
exists, first line `# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test validation_bfs_step_f969 -- s1g_to_s3g_step_re_d_800_reattachment_within_the_published_values`.
Each mutation is run once, after the registered run, on the scratch copy with the new test file copied in, and the
result is recorded as caught by S1g, by another check, or not caught.

## Decision rule

Done for F-969 if S1g, S2g and S3g hold in their registered run with no amendment, R, G, NC1, DE and P hold, the defaults
are bit-identical and M1 and M2 are each caught by a registered check. Partial otherwise; a miss is recorded with its
number and its cause, the limit intact, as an ignored `*_known_miss` record by an amendment, and the run is not made again
to pass.

## What is not covered

The existing ignored test of ADR 0060 (the sequence up to 83968 cells) is not run and not edited. Armaly et al. (1983),
the Gartling and Erturk originals and Re_D below 800: not read, no check. The registry case `backward_step` and its
generator recipe (F-1098 changes it on its branch) are not used: the test calls `backward_step_graded` as main has it.
The ten published values are quotations in arXiv:2507.16509 Table 2 as the repository records them; no new reference value
is entered. The milestone file and the roadmap are the lead's (rule 9).

## Amendment 1 (2026-12-05): the misses of the registered run, and what is run after it

Written after the registered run and before any other run; nothing above is changed. The registered run (commit 30a3cab4,
`cargo test -p rcfd-api --release --test validation_bfs_step_f969 -- --nocapture`, once) gave:

| Mesh | Cells | Iterations | Converged | x_r/h | Time |
| --- | --- | --- | --- | --- | --- |
| [9,180,18,18] | 6642 | 816 | yes | 11.3585 | 18 s |
| [12,240,24,24] | 11808 | 8000 | no | 11.5436 | 197 s |
| [16,320,32,32] | 20992 | 1404 | yes | 11.6720 | 279 s |

S1g met (11.6720 within 11.48 to 12.20, the value ADR 0060 recorded on that mesh to four decimals); S2g missed in its
second half (observed order 1.273, met; GCI_fine 3.110 % against at most 3 %); S3g missed (the middle mesh did not reach
1e-7 within 8000 iterations); R met (495 s for the test); NC1 met; NC2 the coarsest value 11.3585 lies outside the band.
The limits stand. By the registered rule F-969 is now partial whatever follows.

What follows, fixed here before any of it is run:

1. **K (rule 2).** The test `s1g_to_s3g_step_re_d_800_reattachment_within_the_published_values` becomes the ignored
   record `s1g_to_s3g_step_re_d_800_reattachment_within_the_published_values_known_miss`, its body and limits unchanged,
   with an `#[ignore]` reason that gives the two measured misses. It is not run again.
2. **S1f, a gate test of the clause a2 (a5).** A new test `s1f_step_re_d_800_reattachment_on_the_finest_mesh_within_the_published_values`
   in the same file, not ignored: the [16,320,32,32] run of the set-up above alone, with the checks S1g (x_r/h within the
   smallest and largest value of the CSV) and S3g on that mesh (converged below 1e-7 within 8000 iterations), the same
   limits and sources. Estimate 11.6720 in 1404 iterations and about 280 s (R at most 1800 s, the same source). It is the
   test the gate runs for the clause a2; it does not carry S2g, which stays missed. Run once.
3. **Mutations.** The committed patch's `# expect-fail:` line is changed to name S1f (the known-miss record fails with or
   without a mutation, so it cannot catch one); M1 and M2 are run once each on the scratch copy against S1f, catcher S1g of
   S1f, after its run.
4. **D1, a diagnosis of the S3g miss (print only, scratch, no limit).** The middle mesh alone, run to 8000 iterations on a
   scratch copy of the test with the residual `max(res_u, res_p)` and x_r/h printed every 500 iterations, to tell a stall
   or a limit cycle of the residual (x_r/h settled) from a solution still moving. Whether the miss of S2g is the
   unconverged middle value is read from it, not tested. No limit, mesh or setting is changed by its result; a remedy is a
   follow-up under rule 13.

The decision rule is unchanged: partial, since S2g and S3g missed in the registered run.

## Addendum 1: results (2026-12-05)

Commits on aab26428: 2396f90a (this registration, alone), 02b2e867 (the test file), 30a3cab4 (the mutation patch), the
registered run at 30a3cab4, 9de062d5 (amendment 1), fd38d4fc (S1f and the known miss), and the commit of
this addendum with the topic page section and the proposal file. Logs in the scratch folder: `run_registered_kept.log`,
`run_s1f.log`, `d1.log`, `m1.log`, `m2.log`.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1g | 11.48 to 12.20 | 11.6720 on [16,320,32,32] (registered run; the same 11.6720 in S1f) | yes |
| S2g | p at least 0.9; GCI_fine at most 3 % | p 1.273; GCI_fine 3.110 % | p yes; GCI **no** |
| S3g | 3 of 3 converged below 1e-7 within 8000 iterations | 816 and 1404 iterations on the outer meshes; [12,240,24,24] not converged at 8000 | **no** |
| R | at most 1800 s | 495 s (registered test); 240 s (S1f) | yes |
| G | S test listed, not ignored | listed and not in `--list --ignored` at 02b2e867; after amendment 1 S1f and NC1 listed, the known miss alone ignored | yes |
| NC1 | as registered | passed (registered run and S1f run) | yes |
| NC2 | reported | 11.3585 on the coarsest mesh, outside the band | reported |
| S1f (amendment 1) | 11.48 to 12.20; converged below 1e-7 within 8000 | 11.6720, 1404 iterations, 240 s | yes |
| DE | 0 failed; only the named files | `baseline_hashes` 3 passed, 0 failed; `git diff --stat aab26428 <head>` lists the test file, its patch, this ADR, the proposal file and `docs/bfs-convergence-findings.md`, nothing else | yes |
| P | as registered | `rustfmt --check --edition 2021` on the new file exit 0 (`cargo fmt -p rcfd-api -- --check` stops with "The filename or extension is too long. (os error 206)" on this machine, the crate's file list); clippy `-p rcfd-api --all-targets -- -D warnings` clean; `rcfd-api --lib` 160 passed, 0 failed; `docs_site` 2 passed; `roadmap_proposals.py check --start 1145` passes; `process_report.py --check`: in the report | yes, with the fmt note |

**Mutations** (scratch copy of aab26428 with the test file and the base's `docs`, `cases`, `validation-data` and
`example-projects`, which `rcfd-api` includes at compile time; a first attempt without them did not compile and ran no
test). Run against S1f, once each:

| Mutation | x_r/h | Caught by |
| --- | --- | --- |
| M1 (committed): van Leer limiter returns 0 | 10.1552 (1653 iterations, converged) | S1g of S1f |
| M2: laminar momentum diffusion x 1.25 | 10.5514 (1341 iterations, converged) | S1g of S1f |

**D1, the S3g miss.** On [12,240,24,24] the residual `max(res_u, res_p)` falls to 8.6e-3 within the first 500 iterations
and then sits between 1.0e-2 and 1.5e-2 to iteration 8000 (1.51e-2 at 8000), while x_r/h stays within 11.5418 to 11.5470
from iteration 1500 on. The run is in a limit cycle of the residual, not a slow convergence; the reattachment length is
settled to about 0.05 %. The outer meshes of the same set-up converge (816 and 1404 iterations), as did ADR 0060's
[8,160,16,16] and [32,640,64,64]. With the middle value anywhere in its cycle, p runs from 1.19 to 1.43 and GCI_fine from
3.42 % to 2.64 % (arithmetic on the three printed values): the S2g miss is decided by where the cycle was stopped, so it
follows from the S3g miss. The cause of the cycle on that one mesh (the van Leer limiter switching, or the SIMPLEC
coupling at that cell Peclet number) was not diagnosed further: a remedy is a follow-up under rule 13.

**Deviations.** Amendment 1 (written before its runs): the registered S test kept as an ignored known miss, S1f added as
the gate test of a2, the patch retargeted to S1f, D1. The mutations ran against S1f, not the registered S test.
`cargo fmt -p rcfd-api -- --check` could not run (os error 206); `rustfmt --check` on the one changed Rust file was run
instead. Not run: ADR 0060's ignored test (heavy record of 36 minutes); `npm test` (not touched).

Actual size: partial; 0; 4 (the registered run, S1f, D1 and two mutation runs of about 150 s each); 1; about 200000.

Decision by the registered rule: **partial**. S1g holds in a test the gate runs (S1f, 240 s), the defaults are unchanged
and both mutations are caught, but S2g and S3g missed in the registered run, so the clause a3 (S1 to S3 or registered
successors) is not met in the gate.

## Open questions for the maintainer

1. **How to put S2 and S3 in the gate.** Options: (a) a rule 13 registration under F-969 that runs ADR 0060's own
   sequence of ratio 2 ([8,160,16,16], [16,320,32,32], [32,640,64,64], every mesh known to converge, S2 met there with
   GCI_fine 0.53 %) as a new test the gate runs, with a row in `scripts/gate_limits.tsv` (its finest mesh took 2166 s,
   above half the default limit), the existing ignored test left as it is; (b) a rule 13 diagnosis of the limit cycle on
   [12,240,24,24] first, then a sequence chosen by a registered rule; (c) leave F-969 partial with S1 alone in the gate.
   Recommendation: (a), since it is the only sequence measured to converge on every mesh and needs no solver change; the
   gate time is the maintainer's to grant.

## For the lead: roadmap entries

> Status proposed for F-969: partial.

> Note entry: ADR 1022, 2026-12-05, partial: the laminar step of expansion ratio 2 at Re_D 800 (set-up V2 of ADR 0060) gives x_r/h 11.6720 on [16,320,32,32], inside the published 11.48 to 12.20, in the gate test s1f of validation_bfs_step_f969.rs (240 s in release; van Leer to upwind and nu x 1.25 both caught); the registered successors S2g and S3g on the ratio 4/3 sequence missed (GCI_fine 3.11 % against 3 %; the [12,240,24,24] mesh stalls in a residual limit cycle near 1.5e-2 with x_r/h moving 11.542 to 11.547), kept as an ignored known miss.

> Gap: S2 and S3 of ADR 0060, or registered successors, do not hold in a test the gate runs: the ratio 4/3 sequence of ADR 1022 missed GCI_fine (3.11 % against 3 %) and convergence of its middle mesh, whose residual stalls in a limit cycle near 1.5e-2. Only the finest-mesh range check (S1) runs in the gate. ADR 0060's own ratio 2 sequence met S2 and S3 but is ignored (36 minutes on its finest mesh).

The same entries are in `docs/roadmap/proposals/1022-F-969.json` (form 1 of ADR 0755, base
aab26428e276b9b812346c11835b81536f972491).
