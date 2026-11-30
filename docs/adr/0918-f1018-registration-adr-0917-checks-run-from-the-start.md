# ADR 0918: F-1018 registration: ADR 0917's checks run again on main, on the amended test from the start, with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-1018 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the estimates below are the numbers of ADR 0917's corrected run, taken from its Addendum 1 and its log, not
measured again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1018-amended-from-start.md` ([the brief](briefs/f1018-amended-from-start.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1018-amended-from-start`, at
the brief's commit 1eb376be (equal to `origin/main` as seen in the worktree when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1018-amended-from-start-scratch`. This is a further registration of roadmap item F-1018; its
parent is [ADR 0917](0917-f1018-registration-elastic-beside-visco-harmonic.md), whose checks it runs again. The form
follows [ADR 0912](0912-f580-registration-adr-0549-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-1018 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The direct harmonic solve of a model with an elastic block on an opted Hex8 formulation beside a viscoelastic block agrees with the same model solved through the modal route or a closed form, at a limit fixed in advance; the elastic-beside-viscoelastic branch of viscoelastic_parts is reached and a mutation there is caught; no library change; every default unchanged.

Its gap: "The checks of ADR 0917 were met only after its Amendment 1 (the modal route on the complete dense basis, not 119
of 120 modes, which stopped the subspace iteration at set-up); the amended test si_harmonic_elastic_beside_visco and its
mutation patch are on main, and a run of them from the start, with no amendment, is what is missing."

The lead's decision of 2026-11-29 (in the brief), on ADR 0917's question 1, answered (b) on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always): ADR 0917's checks are run again on main, with the
amended test (`ModalBasis::all_modes`, the loss stiffness from the auxiliary elastic model) registered from the start, its
limits ADR 0917's, unchanged, with M1 and M2 as ADR 0917 registered them; no new code and no amendment. Scope ADR 0917
names as not covered is not this work's.

ADR 0917's clauses are kept: **c1** the direct solve of the mixed model agrees with the modal route at a limit fixed in
advance; **c2** the branch is reached and a mutation there is caught; **c3** no library change; **c4** every default
unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0917 in full (the item, the branch, the design,
arithmetic 1 to 6, the checks, the mutations, the decision rule, Amendment 1, Addendum 1 with its numbers, the open
questions and the answers); ADR 0912 in full for the form; the roadmap entry of F-1018 (by a script); on 1eb376be the test
file `crates/rcfd-fem/tests/si_harmonic_elastic_beside_visco.rs` in full (456 lines) and its committed patch
`crates/rcfd-fem/tests/si_harmonic_elastic_beside_visco.mutation.patch`; `crates/rcfd-fem/src/harmonic_direct.rs` lines
537 to 600 (`viscoelastic_parts`); ADR 0917's mutation script
`w49i-work/f1018-elastic-beside-visco-harmonic-scratch/mutate.py` (for the exact texts of M1 and M2; read, not run) and
its scripts and log `run2.sh`, `run2.log`; the classes of [the tolerance table](../process/tolerances.md); the
registration lint of `scripts/process_report.py` (`checks_table`, `sec_r`, `sec_s`). `git diff --stat fcfc1dbb 1eb376be --
crates` is empty: no crate file changed since ADR 0917 was merged.

No reference value is new: the reference is the modal route on every mode of the storage model that the test computes, as
ADR 0917 Amendment 1 derived it. No arithmetic was done for this registration beyond the margins of the check table (limit
over the measured number of ADR 0917's corrected run).

## Design

No design of its own. The design is ADR 0917's with its Amendment 1, registered here from the start; the code is the
library on main and the test file on main, none changed. No new test is written: every clause has a test on main (the
table gives each). The changes from ADR 0917, all fixed here before any run:

1. **The amended test from the start.** The registered run of c1 and c2 is the test
   `c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route_amended`
   (`si_harmonic_elastic_beside_visco.rs` line 406), as the lead decided. The ignored record of ADR 0917's registered run
   (`c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route`, line 222, ignored at line 221) stays
   ignored and is not run.
2. **No new committed patch.** M1 is committed on main already
   (`crates/rcfd-fem/tests/si_harmonic_elastic_beside_visco.mutation.patch`, first line
   `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_harmonic_elastic_beside_visco c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route_amended`,
   a filter that names the amended test, which exists and is not ignored). The brief asks for a committed patch only if
   none is committed yet, so this work commits none, and B3 expects no change under `crates/` at all.
3. **The crate of fmt and clippy.** No crate is touched. fmt and clippy are run on `rcfd-fem`, the crate whose test the run
   uses, as ADR 0917 and ADR 0912 did.

### The test of the run

T-A `c1_c2_direct_harmonic_elastic_block_beside_viscoelastic_against_modal_route_amended` (`si_harmonic_elastic_beside_visco.rs`
line 406): for each of `Incompatible` and `BBar` on block 0, A2 (line 417), A0 (line 422), A1-I or A1-B (line 428); then
N3 (line 434), N1 (line 440), N2 (line 446); O-B printed (line 451); one assert at the end (`Checks::finish`, line 455,
the assert at line 71). Every row prints "met" or "MISSED"; a value that is not finite misses. If the computation panics
(an `unwrap` of a solve or of the dense basis) the rows after it are recorded as not decided.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, by one script, at the commit of this registration:

- R-1: `cargo test -p rcfd-fem --release --test si_harmonic_elastic_beside_visco -- --nocapture` (T-A; the ignored record
  is not run).
- R-2: `cargo test -p rcfd-fem --release --test si_hex8x_linear --test sa_harmonic_visco_default_bits --test sa_harmonic_visco_stress_default_bits`
  (ADR 0917's R-2).
- L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.
- F: `python scripts/fmt_check.py rcfd-fem`; C: `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`.

Every limit is ADR 0917's, unchanged. Estimates are the measured numbers of ADR 0917's corrected run (Addendum 1,
`run2.log`); margins are limit over estimate (for a lower bound, estimate over limit).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A2 | c1 (set-up) | T-A line 417: for `Incompatible` and `BBar`, the basis of the storage model has 120 modes (one per free unknown) | exact | ADR 0917 A2 of Amendment 1 (arithmetic 1: 120 free unknowns) | 120 and 120 | 1 | code verification |
| A0 | c1 (set-up) | T-A line 422: `omega / sqrt(lambda_1) < 0.6`, `lambda_1` the first eigenvalue of that basis, each formulation | `< 0.6` | ADR 0917 A0 (its arithmetic 3, far from resonance) | `0.3823`; `0.2763` | 1.57; 2.17 | code verification |
| A1-I | c1 | T-A line 428: block 0 `Incompatible`, `max abs(X_d - X_m) / max abs(X_m)` | `<= 1e-3` | the acceptance (a limit fixed in advance); ADR 0917 A1-I; tolerance table, "Agreement with a closed form" | `8.04e-10` | 1.2e6 | code verification |
| A1-B | c1 | T-A line 428: block 0 `BBar`, the same | `<= 1e-3` | as A1-I; ADR 0917 A1-B | `2.70e-10` | 3.7e6 | code verification |
| N3 | c2 | T-A line 434: `X_d` with block 0 `Incompatible` against `X_d` with block 0 `Full` | `> 1e-2` | ADR 0917 N3; the tolerance table's note on negative controls (from the row it controls) | `1.688` | 169 | code verification |
| N1 | c1 (control) | T-A line 440: `X_d` `Incompatible` against `X_m` of the model with block 0 `Full` | `> 1e-2` | ADR 0917 N1; as N3 | `1.688` | 169 | code verification |
| N2 | c1 (control) | T-A line 446: `X_d` `Incompatible` against `X_m` without the loss factor of set `e` | `> 5e-3` | ADR 0917 N2; as N3 | `5.53e-2` | 11 | code verification |
| O-B | (observation) | T-A line 451: `X_d` `BBar` against `X_d` `Full`, printed | none | ADR 0917 O-B | `0.337` | none | code verification (observation) |
| T | c1, c2 | R-1: T-A passes (`Checks::finish`, line 455), 1 passed, 1 ignored (the record) | passes | rule 7; ADR 0917 R-1a | passes | 1 | code verification |
| M | c2 | M1 and M2 caught as the mutation table says | caught | the acceptance ("a mutation there is caught"); rule 16; ADR 0917 M | caught | 1 | code verification |
| B1 | c4 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output"; ADR 0917 B1 | 3 passed, 1 ignored | 1 | unchanged default output |
| B2 | c4 | R-2 and L: every test not ignored passes | passes | rule 7; ADR 0917 B2 | `si_hex8x_linear` 14 passed, 3 ignored; the two bit files 1 each; `--lib` 17 passed, 1 ignored | 1 | unchanged default output |
| B3 | c3, c4 | `git diff 1eb376be --stat -- crates` at the end is empty | empty | the acceptance ("no library change"); rule 3; ADR 0917 B3 (narrowed: the test file and its patch are on main) | empty | 1 | unchanged default output |
| F | (rule 7) | F: `fmt_check.py rcfd-fem` exit 0 | exit 0 | rule 7 | exit 0 | 1 | code verification |
| C | (rule 7) | C: clippy of `rcfd-fem`, all targets, `-D warnings`, exit 0 | exit 0 | rule 7 | exit 0 | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7, after the addendum is written: `cargo test -p rcfd-cli --release --test docs_site` (this ADR is
under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file `docs/roadmap/proposals/0918-F-1018.json`,
and `python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are N1, N2 and N3 of the table.

The mutations are ADR 0917's M1 and M2, with the texts of its `mutate.py`, at the lines of 1eb376be. Both sites are in
`viscoelastic_parts`, in the branch of a material that is not viscoelastic beside a viscoelastic one, which T-A reaches
for every formulation (set `e` is elastic, set `v` viscoelastic, so `viscoelastic_parts` takes the line-567 arm for `e`
and the closure at lines 570 to 580 for its elements).

| Id | Mutation (site on 1eb376be) | Must be caught by | Earlier result (ADR 0917 Addendum 1) |
|---|---|---|---|
| M1 (committed on main, rule 16) | ADR 0903's MU10, the committed patch: `harmonic_direct.rs` lines 575 to 579, the closure takes `crate::element::element_for(ctx.kind).stiffness(ctx.coords, &d)` where `d` was `None` | A1-I | A1-I `0.628`, A1-B `0.252`; the patch's own command exit 101 |
| M2 | `harmonic_direct.rs` line 567: `vec![(None, damping[m].clone())]` replaced by `vec![(None, { let _ = &damping; Damping::None })]` (the elastic part without its damping) | A1-I or A1-B | A1-I `5.53e-2`, A1-B `4.86e-2` |

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (the registration's
commit) in the scratch folder, made a git repository, all built in the copy's `target/mutation`. BASE, the copy without a
mutation, runs first and must pass. M1 is applied by `git apply` of the committed patch; M2 by exact text replacement (the
old text checked to occur once, the file written with `open(p, "w", newline="")`). Before each mutant run `git diff --stat`
in the copy must show `harmonic_direct.rs` changed; the source is restored after it (`git checkout -- .`, the diff then
empty). Each runs once: `cargo test -p rcfd-fem --release --target-dir target/mutation --test si_harmonic_elastic_beside_visco -- --nocapture`;
for M1 the patch's first-line command is run as well and must fail. A mutation is caught by a row if that row prints
`MISSED`, or if the test stops inside the computation of that row's measure before the row prints. Each log is checked for
`Compiling rcfd-fem`; a mutant that does not compile is not a run and is reported. The copy's `target/mutation` is deleted
afterwards. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head
(`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 120000

(Expected done: the library and the test file are those of ADR 0917's corrected run, where every row was met with margins
of 11 or more and both mutations were caught, and no crate file has changed since. One heavy run: the first release builds
of `rcfd-fem`, `rcfd-api` and `rcfd-cli` in a fresh target folder, and two mutant builds. No question for the maintainer
is expected. Bytes to read: the brief's reading list 46371, ADR 0912 about 30000, the test file, the site and the scripts
about 40000.)

## Decision rule

- **done** for F-1018 (the brief's rule): every row of the table (A2 to C) holds in its single registered run, with no
  amendment of this registration; the defaults are bit-identical (B1 to B3); and each of M1 and M2 is caught by a row it
  must be caught by.
- **partial**: otherwise, with the test file built and the default bits unchanged: a row missed (recorded as a miss with
  its number and cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a row met only after an amendment, a row not run or not decided, or a mutation
  not caught by a row it must be caught by.
- **todo**: the test file does not build, or a default bit (B1 to B3) changes.

## Open questions for the maintainer

None at registration. Any question of scope that the run raises is added in the addendum with options and a
recommendation.

## What is not covered

- What ADR 0917 lists under "What is not covered": an `Incompatible` block with a viscoelastic material (refused, ADR 0525
  D2) and a `BBar` viscoelastic block beside the elastic one; shifted materials, the stress of the response, modulus
  tables on the elastic set, the transformation path, base motion, more than one elastic material beside the viscoelastic
  one; the multi-set closure without a viscoelastic material.
- The ignored record of ADR 0917's registered run (rule 2), not run.
- The rest of `rcfd-fem`'s integration tests (rule 7; the lead's run).

## Addendum 1: results (2026-11-30)

Commits: the registration a815ba71 (alone); this addendum with the proposal file. No library or test file changed, no
patch was committed (M1's is on main), and nothing was amended. The registered runs, made once each by one script at
a815ba71 (log `f1018-amended-from-start-scratch/run1.log`). Every number below is the one that run printed; each equals
ADR 0917's corrected run (Addendum 1, `run2.log`) to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A2 | 120 modes | `Incompatible` 120, `BBar` 120 | yes |
| A0 | `< 0.6` | `0.38231` (`Incompatible`), `0.27626` (`BBar`) | yes |
| A1-I | `<= 1e-3` | `8.0407e-10` | yes |
| A1-B | `<= 1e-3` | `2.6987e-10` | yes |
| N3 | `> 1e-2` | `1.688481` | yes |
| N1 | `> 1e-2` | `1.688481` | yes |
| N2 | `> 5e-3` | `5.525321e-2` | yes |
| O-B | observation | `0.33701` | observation |
| T | passes | R-1: 1 passed, 1 ignored (the record of ADR 0917, not run) | yes |
| M | caught | see the mutation table | yes |
| B1 | passes | `baseline_hashes` 3 passed, 1 ignored (its own); the file unchanged | yes |
| B2 | passes | `si_hex8x_linear` 14 passed, 3 ignored (its own records); `sa_harmonic_visco_default_bits` 1; `sa_harmonic_visco_stress_default_bits` 1; `--lib` 17 passed, 1 ignored | yes |
| B3 | empty | `git diff 1eb376be --stat -- crates`: empty | yes |
| F | exit 0 | `fmt_check.py rcfd-fem` (390 files in 10 batches): exit 0 | yes |
| C | exit 0 | clippy of `rcfd-fem`, all targets, `-D warnings`: exit 0 | yes |

All 131 committed `crates/*/tests/*.mutation.patch` files apply to the branch head (`git apply --check`).

**Mutations** (one `git archive` copy of a815ba71 made a git repository, `mutate.py` in the scratch folder with ADR 0917's
texts, target `target/mutation` in the copy, logs `mut_BASE.log`, `mut_M1.log`, `mut_M2.log` and `mutations.log`; each
mutant's `git diff --stat` showed `harmonic_direct.rs` changed (M1 4 insertions, M2 4 insertions and 1 deletion), each log
shows `Compiling rcfd-fem`, every mutant compiled, the diff was empty after each restore; each ran once; BASE passed with
the numbers of R-1; the copy's `target/mutation` was deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 (committed; ADR 0903's MU10) | A1-I | A1-I `0.62804`, A1-B `0.25206`; N3 `0` and N1 `1.18e-10` (the opted block assembled as Full); N2 `0.6295` met; the patch's own command exit 101 | yes |
| M2 (no damping on the elastic part) | A1-I or A1-B | A1-I `5.5323e-2`, A1-B `4.8572e-2`; N2 `8.05e-10`; N3 `1.691` and N1 `1.695` met | yes |

**Deviations.** None from the registered runs.

What was not run: the ignored record of ADR 0917's registered run (rule 2); the rest of `rcfd-fem`'s integration tests
(rule 7, as registered). `cargo test -p rcfd-cli --release --test docs_site` is run on this addendum before its commit;
`python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` after it, and their results are
in the report to the lead.

Size (actual): done; 0; 1; 0; 125000

**Decision by the registered rule: done.** Every row A2 to C holds in its single registered run, with no amendment of
this registration; the defaults are bit-identical (B1 to B3); M1 and M2 are each caught by a row they must be caught by
(M1 by A1-I, M2 by A1-I and A1-B).

### Open questions for the maintainer

None. ADR 0917's questions are answered, and the run raised no question of scope.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0918, 2026-11-30, done: ADR 0917's checks run again on main on the amended test from the start (the modal route on every mode of the storage model, with the loss stiffness of the auxiliary elastic model), no amendment and no change of library or test; the direct harmonic solve of the strip with an Incompatible or BBar elastic block (loss factor 0.05) beside a viscoelastic Full block agrees with the modal route to 8.0e-10 and 2.7e-10 (limit 1e-3); controls N1 to N3 met (1.69, 1.69, 5.5e-2); baseline_hashes and the bit files unchanged; ADR 0903's MU10 at the elastic-beside-viscoelastic branch of viscoelastic_parts caught by A1-I (0.63, the committed patch), and the dropped damping of the elastic part caught by A1-I and A1-B (5.5e-2, 4.9e-2).
