# ADR 0987: F-1139 registration: ADR 0964's checks run again on main with K3 and G1 in their corrected form and no amendment

Status: **REGISTERED 2026-12-04, written before any code of F-1139 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: `origin/main` (70c3b9a4) was merged into the
branch (fb189db6, no conflict), the files under "What was read" were read, and `df -h /e` gave 506 GB free on E:. Every
number below that is not a limit is taken from ADR 0964's Addendum 3, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's instruction of
2026-12-04 that follows the maintainer's second answer in ADR 0964, on the brief
`docs/adr/briefs/f1139-exodus-hdf5-refusal.md` ([the brief](briefs/f1139-exodus-hdf5-refusal.md)), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1139-exodus-hdf5-refusal`, at
fb189db6. Scratch folder `E:/projects/cfd/w49i-work/f1139-rerun-scratch`, a fresh one, with `CARGO_TARGET_DIR` its
`target` and `CARGO_BUILD_JOBS=8`. This is a further registration of F-1139 under rule 13; its parent is
[ADR 0964](0964-f1139-registration-exodus-hdf5-refusal.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 90000

## The item and the decision it carries out

The acceptance of F-1139 (read from `docs/roadmap.json` by a script) and its clauses c1 to c5 are ADR 0964's, unchanged.
On main F-1139 is `todo` (ADR 0964 was not merged). ADR 0964 met every check and caught every mutation, but its Addendum 2
amended K3 and G1 before any code, after the merge of F-1137 that the maintainer's first answer ordered, so its rule gives
partial. The maintainer's second answer of 2026-12-04 (in ADR 0964): F-1139 is run again unamended under this ADR, with K3
in its corrected form and both edits of existing tests registered from the start, and one more edit of an existing test is
approved (E2 below).

## What was read

AGENTS.md; the rules (version 6, in full); ADR 0964 in full, its addenda 2 and 3 and both answer sections included;
[ADR 0980](0980-f624-registration-adr-0566-checks-run-unamended.md) lines 1 to 80, for the form; at fb189db6:
`crates/rcfd-api/src/sim.rs` lines 715 to 780 (`is_hdf5_exodus` and its branch in `build_untransformed_mesh`, after F-1137's
deck branch); `crates/rcfd-api/tests/calculix_flow_f1137.rs` lines 1 to 140 and 260 to 340 (`todays_path` and
`f2_deck_dispatch_keeps_every_other_path`); `crates/rcfd-api/tests/exodus_flow_f1127.rs` lines 100 to 125 and the commit
53066707 (the edit E1); the committed patch `crates/rcfd-api/tests/exodus_hdf5_f1139.mutation.patch`; the list of tests that
read `crates/rcfd-io/tests/data` (by `grep`). `git diff --stat origin/main` at fb189db6 names `sim.rs` (20 lines added),
`exodus_flow_f1127.rs` (E1), ADR 0964, the two new test files, the patch and ADR 0964's proposal. No outside source.

**Finding.** `f2_deck_dispatch_keeps_every_other_path` (ADR 0962, F-1137, merged to main) lists every file of the data
folder and expects for each file that is not a deck "today's path" (`todays_path`: Exodus for a file starting with `CDF`,
else `read_msh_file`). For `exodus_netcdf4_signature.exo` that is the Fluent HDF5 refusal, which c1 changes. This is the
one row E2 edits.

## The two approved edits of existing tests

- **E1** (ADR 0964 question 1, option (a), already on the branch at 53066707): ADR 0958's F2 in
  `crates/rcfd-api/tests/exodus_flow_f1127.rs` gives a file of ADR 0964 D1 the Exodus outcome, as a `CDF` file.
- **E2** (the maintainer's answer of 2026-12-04 to ADR 0964 question 2): in `crates/rcfd-api/tests/calculix_flow_f1137.rs`,
  `todays_path` gives `exodus_netcdf4_signature.exo` (matched by `Path::ends_with`) the Exodus outcome, as a `CDF` file:
  the condition of its `if` (line 111) gains `|| path.ends_with("exodus_netcdf4_signature.exo")` and one comment line names
  this ADR. `todays_path` is called only by F2's row choice, so no other row changes. Committed alone, after this ADR.

No other existing test, ignored record, committed patch, golden or hash table is edited. No code of `crates/*/src` changes
under this registration: the code is ADR 0964's, at c8ec494a, as merged.

## Checks

ADR 0964's rows, run once each in the release profile on the commit after E2, with ADR 0964's limits. K3 is in the form of
ADR 0964 Addendum 2 (A2) and G1 in the form of A3, taken against `origin/main` 70c3b9a4; both are this registration's from
the start. Environment for every command: `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1139-rerun-scratch\target`,
`CARGO_BUILD_JOBS=8`.

| Id | Clause | Check (command) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | c1 | `cargo test -p rcfd-api --release --test exodus_hdf5_f1139 -- h1_flow_case_sends_hdf5_exo_to_the_exodus_reader` | 5 of 5 | the acceptance (c1); ADR 0964 H1 | 5 of 5 | 1 | code verification |
| H2 | c2 | `cargo test -p rcfd-cli --release --test exodus_hdf5_cli_f1139 -- h2_cli_refuses_hdf5_exo_naming_d7` | 6 of 6 | the acceptance (c2); ADR 0964 H2 | 6 of 6 | 1 | code verification |
| K1 | c3, c4 | `cargo test -p rcfd-api --release --test exodus_hdf5_f1139 -- k1_other_hdf5_names_keep_the_fluent_refusal` | 7 of 7 | the acceptance (c3, c4); ADR 0964 K1 | 7 of 7 | 1 | unchanged default output |
| K2 | c3, c4 | `cargo test -p rcfd-cli --release --test exodus_hdf5_cli_f1139 -- k2_cli_keeps_the_other_refusals` | 5 of 5 | the acceptance (c3, c4); ADR 0964 K2 | 5 of 5 | 1 | unchanged default output |
| K3 | c4 | `cargo test -p rcfd-api --release --test exodus_hdf5_f1139 -- k3_every_other_file_keeps_its_path` (decks of ADR 0962 D1 have `calculix::read_file`'s outcome, ADR 0964 A2) | 0 differences, at least one file in each of the three groups, exactly one file of D1 | the acceptance (c4); rule 3; ADR 0964 K3 with A2 | 0 | 1 | unchanged default output |
| K4 | c4 | `cargo test -p rcfd-api --release --test exodus_hdf5_f1139 -- k4_not_the_signature_at_byte_0_keeps_the_old_path` | 2 of 2 | the acceptance; ADR 0951 S6; ADR 0964 K4 | 2 of 2 | 1 | unchanged default output |
| DE | c4, c5 | existing tests, passing, none edited but E1 and E2: `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-cli --release --bins`; `cargo test -p rcfd-api --release` with `--test` each of `exodus_flow_f1127`, `calculix_flow_f1137`, `native_mesh_f1087`, `exodus_solid_f1036`, `case_hashes_w48u`, `w48v_case_hashes`, `case_facts_estimate_files_adr0844`, `case_facts_estimate_adr0812`; `cargo test -p rcfd-io --release --test exodus_f1036`; `cargo test -p rcfd-cli --release` with `--test` each of `exodus_cli_f1127`, `calculix_cli_f1137`, `cli`, `formats`, `fluent` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, the file unedited | rule 3 | pass | 1 | unchanged default output |
| G1 | c4, c5 | `git diff --stat origin/main` (70c3b9a4 or the later main merged) names only `crates/rcfd-api/src/sim.rs`, E1, E2, the two new test files, the patch `exodus_hdf5_f1139.mutation.patch`, ADRs 0964 and 0987 and their proposals; `git apply --check` passes at the tip for the patches of `exodus_flow_f1127`, `calculix_flow_f1137` and `exodus_hdf5_f1139` | none else; 3 apply | rule 3; rule 9; rule 2; ADR 0964 G1 with A3 | none; 3 apply | 1 | unchanged default output |

Rule 7's further runs, not rows of the decision: `python scripts/fmt_check.py rcfd-api rcfd-cli` (or `cargo fmt -p rcfd-api
--check` and `-p rcfd-cli`), `cargo clippy --release -p rcfd-api -p rcfd-cli --all-targets -- -D warnings`, `cargo test -q
-p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1143
docs/roadmap/proposals/0987-F-1139.json` and `python scripts/process_report.py --check`.

## Mutations (rule 16)

ADR 0964's M1 to M4, each once on a `git archive` copy of the tip in
`E:/projects/cfd/w49i-work/f1139-rerun-scratch/mut` (made a git repository there, so that `git diff --stat` is shown before
each run, and reset after it), with `--target-dir target/mutation`. Exact texts in `crates/rcfd-api/src/sim.rs`:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the committed patch `exodus_hdf5_f1139.mutation.patch` (`} else if false && is_hdf5_exodus(&path) {`); its `# expect-fail:` command, then the K3 test and H2 | H1; H2 (the case file); K3 |
| M2 | `    named\n        && std::fs::File::open` becomes `    named.max(true)\n        && std::fs::File::open` (always true) | K1 |
| M3 | `&& head == rcfd_io::exodus::HDF5_SIGNATURE` becomes `&& head[..4] == rcfd_io::exodus::HDF5_SIGNATURE[..4]` | K4 |
| M4 | `e.eq_ignore_ascii_case(x)` becomes `e == *x` | H1 |

M2 to M4 are each run with `cargo test -p rcfd-api --release --target-dir target/mutation --test exodus_hdf5_f1139`.

## Decision rule

Done for F-1139 if every row above holds in its one registered run with no amendment of this ADR, and each of M1 to M4 is
caught by a registered check; partial otherwise. A further edit of an existing test, if one is needed, stops the work
before it is made and is reported.

## Not covered

As ADR 0964: an HDF5 file with another name or with the signature after byte 0 only keeps today's path; the preview's
cell estimate; the help of `check-mesh` and `convert`; an HDF5 reader (ADR 0048 D7 stands).

## Addendum 1: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. Nothing above this addendum is
changed, and this ADR was not amended. Commits after the registration (8ddcdb0c): a2774d06 (E2 alone: in
`crates/rcfd-api/tests/calculix_flow_f1137.rs` line 111 changed and one comment line added above it, now lines 111 and
112). No code under `crates/*/src` changed. Every check ran once, in the release profile, on a2774d06, with the
registered environment (a fresh `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8`). fmt (`python scripts/fmt_check.py rcfd-api
rcfd-cli`) and clippy (`cargo clippy --release -p rcfd-api -p rcfd-cli --all-targets -- -D warnings`) passed before them.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| H1 | 5 of 5 | 5 of 5: the sample, `n4.e`, `N4.EXO`, `n4.E`, `big.exo` each refused with one diagnostic equal to the Exodus outcome, naming ADR 0048 D7, without `HDF5 (.cas.h5)` | met | code verification |
| H2 | 6 of 6 | 6 of 6: `check-mesh` and `convert` of the sample, of `n4.e` and of `case.toml` exit 1 naming ADR 0048 D7, no `out.vtu` | met | code verification |
| K1 | 7 of 7 | 7 of 7: `x.cas.h5`, `x.h5`, `x.cas`, `x.msh`, `x`, `x.exo.bak`, `x.ex` refused by both paths with the same Fluent HDF5 message | met | unchanged default output |
| K2 | 5 of 5 | 5 of 5: `x.cas` and `x.msh` with the Fluent HDF5 message, `x.cas.h5` and `x.h5` with `cannot tell the mesh format of`, the case file naming `x.cas.h5` with `HDF5 (.cas.h5)` | met | unchanged default output |
| K3 | 0 differences, each group present, exactly one file of D1 | 64 files: 35 on the old path, 10 with the `CDF` magic, 1 of D1 (the sample), 18 decks, 0 native; 0 differences | met | unchanged default output |
| K4 | 2 of 2 | 2 of 2: `p4.exo` and `ub.exo` keep the old path | met | unchanged default output |
| DE | 0 failed | `rcfd-api --lib` 160 passed (4 ignored); `exodus_flow_f1127` 2 (F2 with E1: 64 files, 35 without the magic, 11 with it or of D1, 0 differences); `calculix_flow_f1137` 2 (F2 with E2: 66 files, 20 decks, 46 on today's path, 0 differences); `native_mesh_f1087` 8; `exodus_solid_f1036` 2; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (1 ignored); `case_facts_estimate_files_adr0844` 6 (26 ignored); `case_facts_estimate_adr0812` 6 (1 ignored); `rcfd-io` `exodus_f1036` 5; `rcfd-cli --bins` 1, `exodus_cli_f1127` 3, `calculix_cli_f1137` 3, `cli` 8, `formats` 2, `fluent` 2; 0 failed | met | unchanged default output |
| B1 | pass, the file unedited | `baseline_hashes` 3 passed, 0 failed (1 ignored); the file not in the diff | met | unchanged default output |
| G1 | none else; 3 apply | `git diff --stat origin/main` (70c3b9a4) at a2774d06: `sim.rs` (20 lines added), `calculix_flow_f1137.rs` (E2, 2 lines added, 1 removed), `exodus_flow_f1127.rs` (E1), the two new test files, the patch, ADRs 0964 and 0987, the proposal of ADR 0964; nothing else; the patches of `exodus_flow_f1127`, `calculix_flow_f1137` and `exodus_hdf5_f1139` pass `git apply --check` | met | unchanged default output |

The decks of K3 and the files of both F2 tests are more than ADR 0964 counted because main gained F-1136's samples; the
limits do not count files. `cargo test -q -p rcfd-cli --release --test docs_site`: 2 passed. `python
scripts/roadmap_proposals.py check --start 1143 docs/roadmap/proposals/0987-F-1139.json`: "F-1139: todo -> done; note +
560 characters" (on main F-1139 is `todo`, as ADR 0964 is not merged).

Mutations, each once on a `git archive` copy of a2774d06 (made a git repository) with `--target-dir target/mutation`;
`git diff --stat` before each run showed `crates/rcfd-api/src/sim.rs`, 1 insertion and 1 deletion:

| Id | Caught by |
|---|---|
| M1 | the committed patch's `# expect-fail:` command fails (H1 0 of 5); K3 (1 difference, the sample); H2 (4 of 6, the two runs on the case file) |
| M2 | K1 (0 of 7) |
| M3 | K4 (1 of 2, `p4.exo`) |
| M4 | H1 (3 of 5, `N4.EXO` and `n4.E`) |

4 of 4 caught. The mutation copy was deleted afterwards. Deviations: none. Not run: nothing registered was left out.

Size (agent), actual: done; 0; 0; 0; 90000

### Decision

By the registered rule: **done**. Every row held in its one run with no amendment of this ADR, and each of M1 to M4 was
caught by a registered check.

### For the lead: roadmap entries

> Status of F-1139: done.

> ADR 0987, 2026-12-04, done: ADR 0964's checks run again unamended, K3 with F-1137's decks and G1 against main registered from the start and two approved edits of existing tests (ADR 0958's F2, ADR 0962's F2 row of exodus_netcdf4_signature.exo); a file named .exo or .e whose first 8 bytes are the HDF5 signature goes to the Exodus reader's refusal naming ADR 0048 D7 in the flow case (5 of 5) and the command line (6 of 6); other HDF5 names keep their refusals (7 of 7, 5 of 5); 64 data files keep their paths; defaults bit-identical; 4 of 4 mutations caught.
