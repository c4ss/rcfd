# ADR 1237: F-1229 registration: the help of rcfd check-mesh and convert names the CalculiX suffix .inp

Status: **REGISTERED 2026-12-18, written before any code of F-1229 and before any run of its checks.** Before this text
nothing of F-1229 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1229-help-names-inp.md` ([the brief](briefs/f1229-help-names-inp.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1229-help-names-inp`, at
the brief's commit 1f6b89bad (the base). Scratch folder `E:/projects/cfd/w49i-work/f1229-help-names-inp-scratch`.
Parents: [ADR 1146](1146-f1138-registration-exodus-suffixes-in-help.md) (F-1138), whose open question 2 was entered as
this item, and [ADR 0962](0962-f1137-registration-calculix-flow-case.md) (F-1137), whose open question 2 it was first.

Size (agent): done; 0; 0; 2; 60000

## The item

The acceptance of F-1229, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. The help text of check-mesh and convert, and the message for a mesh file whose format cannot be told, list .inp (CalculiX) beside the other suffixes; the CLI help gains only that text, an additive edit made in its own commit that waits for the maintainer's approval. Defaults keep their bits: baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** the help text of `check-mesh` lists `.inp` (CalculiX) beside its other suffixes; **c2** the help text of
`convert` does the same; **c3** the message for a mesh file whose format cannot be told does the same; **c4** the CLI help
gains only that text, an additive edit in its own commit that waits for the maintainer's approval; **c5**
`baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 7) and the brief, in full, before any other work; the records of F-1229 and F-1138 in
`docs/roadmap.json` (by a script); ADR 1146 in full (the form followed here; its D1 to D3, its checks and its results);
`docs/roadmap/proposals/1146-F-1138.json`; the head of ADR 0962 and its questions; the head of
`.github/workflows/gate.yml` (its dispatch inputs). Code, at the base:

- `crates/rcfd-cli/src/main.rs` lines 108 to 136 (the constant `USAGE`: lines 113 and 114 the lines of `check-mesh`,
  lines 131 to 134 those of `convert`, each with ADR 1146's Exodus line), 810 to 883 (`is_exodus_input`,
  `is_calculix_deck`: a file with the extension `.inp` whose first byte that is not white space is `*`; `read_mesh`, and at
  line 880 the message `cannot tell the mesh format of '{path}' (expected .msh/.cas, .exo/.e, .toml/.json case, or an
  OpenFOAM directory)`).
- `crates/rcfd-cli/tests/exodus_help_f1138.rs` in full and `exodus_help_f1138.mutation.patch` in full (ADR 1146's tests
  H1 and M and its committed mutation). Line 87 of the test compares stderr with the whole message, suffix list
  included, and the patch has the message's line as its removed line.
- `crates/rcfd-cli/tests/calculix_cli_f1137.rs` lines 140 to 200 (`c3_cli_refusals_and_kept_paths`: a Gmsh file named
  `gmsh_twin.inp` and `x.vtk` give `cannot tell the mesh format of`).
- `git grep` for `cannot tell the mesh format` and `expected .msh/.cas` outside `docs/adr`: `main.rs` line 880; the
  tests `calculix_cli_f1137`, `exodus_cli_f1127`, `exodus_hdf5_cli_f1139` (each only the words `cannot tell the mesh
  format of`); `exodus_help_f1138.rs` line 87 and its patch (the whole message); `docs/mesh-import.md` line 201 (the first
  five words). `git grep` for ADR 1146's help lines finds them in `main.rs` and `exodus_help_f1138.rs` only: there is no
  separate golden file of the CLI help; the help golden is the constant `USAGE` itself (as ADR 1146 found).

No arithmetic and no published source is needed: the change is text. Nothing here comes from a vendor.

## Design

**D1, the help (c1, c2, c4).** Two lines are added to `USAGE`, each indented by 31 spaces like ADR 1146's lines, each
directly under ADR 1146's line of the same command; no line of `USAGE` is removed or changed (rule 3, the class of
additive golden edits):

- after line 114 (`or an Exodus II file (.exo/.e)`): `                               or a CalculiX deck (.inp)`
- after line 132 (`in may also be an Exodus II file (.exo/.e);`): `                               in may also be a CalculiX deck (.inp);`

The lines carry no `--` and are not indented by four spaces, so the Studio's capability inventory gains no command and no
option (ADR 1146, "What was read", `helpCapabilities`). This edit is the last commit of the work, alone (c4); it waits for
the maintainer's approval at the merge.

**D2, the message (c3).** The message of `read_mesh` becomes `cannot tell the mesh format of '{path}' (expected .msh/.cas,
.exo/.e, .inp CalculiX deck, .toml/.json case, or an OpenFOAM directory)`: `.inp CalculiX deck, ` inserted after
`.exo/.e, `. The words "CalculiX deck" are there because a file named `.inp` that is not a deck (first byte not `*`)
still reaches this message (ADR 0962 D1); with the bare suffix the message would name the suffix the file has. The message
is not a golden; it is changed in the code commit. Only refusals of files whose format cannot be told change their text;
no file that was read is read differently.

**D3, the edit of an existing test (needed by c3).** ADR 1146's test `m1_unknown_format_message_names_exodus` compares
stderr with the whole message, so any message that lists `.inp` fails it, and ADR 1146's committed patch no longer
applies once the message's line changes. The acceptance cannot be met without that edit. It is made in its own commit,
after the code commit, and listed for the maintainer (the brief; open question 2):

- `crates/rcfd-cli/tests/exodus_help_f1138.rs` line 87: `.inp CalculiX deck, ` inserted after `.exo/.e, ` in the
  expected message; nothing else in the file (1 line added, 1 removed).
- `crates/rcfd-cli/tests/exodus_help_f1138.mutation.patch`: made again with `git diff` for the same mutation (the
  message without `.exo/.e, `), the first line unchanged.

Between the code commit and that commit ADR 1146's M fails; no check is run there.

**D4, what does not change (c5).** No reader, no dispatch, no flow-case code, no case or mesh hash table, no
`baseline_hashes.rs`, no other existing test, no `Cargo.toml` or `Cargo.lock`.

## Checks (rule 14)

Every local check runs once, in the release profile, with `CARGO_BUILD_JOBS=2` and the target folder
`E:/projects/cfd/w49i-work/f1229-help-names-inp-scratch/target`, on a `git archive` copy of the final head (the help
commit included) in the scratch folder. Each new test prints its result and `met` or `MISSED` before its one assertion.
The new test file is `crates/rcfd-cli/tests/calculix_help_f1229.rs`. "The block of a command" is as in ADR 1146. "The
help commit" is the last commit; "the test-edit commit" the one of D3; "the code commit" the one before that.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | c1, c2 | `rcfd --help` exits 0; the block of `check-mesh` contains the line `or a CalculiX deck (.inp)` and the block of `convert` the line `in may also be a CalculiX deck (.inp);` (trimmed lines compared); `rcfd help` and `rcfd -h` print the same bytes as `rcfd --help` (`h1_help_names_inp`) | 2 of 2 lines found; 3 of 3 outputs equal | the acceptance (c1, c2) | as stated | 1 | code verification |
| M | c3 | the binary in a temporary folder: `check-mesh x.vtk`, `convert x.vtk out.vtu`, `convert x.vtk out.dat` and `check-mesh gmsh_twin.inp` (a copy of `exodus_cantilever_hex8.msh`) each exit 1 with stderr exactly `error: cannot tell the mesh format of '<path>' (expected .msh/.cas, .exo/.e, .inp CalculiX deck, .toml/.json case, or an OpenFOAM directory)` and a newline, and no output file written; controls, unchanged: `check-mesh calculix_cantilever_hex8.inp` exits 0 with no `cannot tell` on stderr, and `check-mesh exodus_cantilever_hex8.msh` exits 0 with empty stderr (`m1_unknown_format_message_names_inp`) | 6 of 6 as stated | the acceptance (c3); ADR 0962 C3 (the controls) | 6 of 6 | 1 | code verification |
| E | c3 | the test-edit commit names only `exodus_help_f1138.rs` (`1 1`) and `exodus_help_f1138.mutation.patch`; on the final head ADR 1146's two tests pass (`--test exodus_help_f1138`), and its patch passes `git apply --check` | as stated; 2 passed, 0 failed | D3; the brief (own commit) | as stated | 1 | code verification |
| G1 | c4 | `git diff --numstat <test-edit commit or later, the parent of the help commit> HEAD` names only `crates/rcfd-cli/src/main.rs` with `2 0`; the two added lines are the two lines of D1, inside `USAGE`, and contain no `--` | as stated | the acceptance (c4); rule 3 (additive class) | as stated | 1 | unchanged default output |
| G2 | c4, c5 | `git diff --numstat 1f6b89bad HEAD` names only: this ADR, `crates/rcfd-cli/src/main.rs` (`3 1`), `calculix_help_f1229.rs`, `calculix_help_f1229.mutation.patch`, the two files of D3 and `docs/roadmap/proposals/1237-F-1229.json`; no golden, hash table, other existing test, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json`, ledger or `docs/adr/index.md` | as stated | rule 3; rule 9; the brief | as stated | 1 | unchanged default output |
| DE | c5 | existing tests, unedited and passing: the unit tests of the binary (`-p rcfd-cli --bins`); `rcfd-cli` test files `cli`, `formats`, `fluent`, `exodus_cli_f1127`, `calculix_cli_f1137`, `exodus_hdf5_cli_f1139`, `ui_cli_adr0730` | 0 failed | rule 3; the [tolerance table](../process/tolerances.md), row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | the acceptance (c5); rule 3 | pass | 1 | unchanged default output |
| G | c5 | the one hosted gate on the final head: `git push origin HEAD:refs/heads/gate/f1229-help-names-inp`, `gh workflow run gate.yml --ref gate/f1229-help-names-inp -f os=windows-latest -f shards=4` (every non-ignored test of the workspace, the case and mesh hash tables among them) | no failed test | the acceptance (c5); the brief | no failed test | 1 | unchanged default output |

`cargo test -p rcfd-cli --release --test docs_site`, `rustfmt --check` on every tracked `.rs` file of `rcfd-cli` (the
brief: `cargo fmt -p` fails here), `cargo clippy -p rcfd-cli --all-targets -- -D warnings`, `git apply --check` of every
tracked `*.mutation.patch` (two known stale by the brief), `python scripts/roadmap_proposals.py check` and
`python scripts/process_report.py --check` run as rule 7 and the brief ask; they are not rows of the decision.

## Negative controls and mutations (rule 16)

Negative controls are in M (a deck is read, a Gmsh file is read with no message). Mutations, each run once on the
`git archive` copy, the mutated line checked with `git diff --stat`, each against the one test that should catch it, the
copy restored after each:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the message of `read_mesh` without `.inp CalculiX deck, ` | M |
| M2 | the added `check-mesh` help line removed | H1 |
| M3 | the added `convert` help line removed | H1 |
| M4 | ADR 1146's patch as made again in D3 (the message without `.exo/.e, `) | ADR 1146's `m1_unknown_format_message_names_exodus` |

M1 is committed as `crates/rcfd-cli/tests/calculix_help_f1229.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-cli --release --target-dir target/mutation --test calculix_help_f1229 -- m1_unknown_format_message_names_inp`.

## Decision rule

Done for F-1229 if every clause holds in its registered run with no amendment (H1, M, E, G1, G2), the defaults are
bit-identical (DE, B1, G) and each mutation is caught by its registered check; partial otherwise. While the hosted gate
has not finished, the proposal is done subject to G. The help commit and the test-edit commit wait for the maintainer's
word at the merge whatever the outcome (open questions 1 and 2); if either is refused, F-1229 is not done.

## Not covered

- The help of the flow case's `mesh.file` (the schema's text) is not touched: the acceptance names the two commands and
  the message.
- `docs/mesh-import.md` is not changed: it quotes only the first five words of the message, which stay.

## Open questions for the maintainer

1. **The help edit.** (a) Approve the help commit, the two lines of D1, as an additive golden edit; (b) refuse it, and
   F-1229 stays partial. Recommended (a): the commands read decks since ADR 0962, and the edit is of the kind of
   F-1138's two lines, approved on 2026-12-17 (the brief). Not taken: rule 3 and the acceptance leave it to the
   maintainer's word.
2. **The edit of ADR 1146's test and patch (D3).** (a) Approve the test-edit commit: one expected string follows the
   message, and the patch is made again for the same mutation; (b) refuse it: the message then cannot list `.inp`, and
   c3 is not met. Recommended (a): the test's subject (the message lists `.exo/.e`) is kept, and nothing is loosened.
   Not taken: rule 2 (existing tests are not edited) and the brief leave it to the maintainer's word.

## Addendum 1: results (2026-12-18)

The registered local run ran once, in the release profile with `CARGO_BUILD_JOBS=2` and its own target folder, on a
`git archive` copy of the commit fe6eae25b (the help commit, then the tip). Its logs are in the scratch folder (`run.out`,
`logs/`). No limit was changed, no test ignored, skipped or run again.

| Id | Measured | Met |
|---|---|---|
| H1 | `rcfd --help` exit 0; the line `or a CalculiX deck (.inp)` in the block of `check-mesh` and `in may also be a CalculiX deck (.inp);` in the block of `convert`: 2 of 2; `rcfd help` and `rcfd -h` equal to `rcfd --help`: 3 of 3 | met |
| M | `check-mesh x.vtk`, `convert x.vtk out.vtu`, `convert x.vtk out.dat`, `check-mesh gmsh_twin.inp`: exit 1, stderr exactly the message of D2, no output file; the deck exit 0 with only its note `keywords not read` on stderr; the twin `.msh` exit 0 with empty stderr: 6 of 6 | met |
| E | the test-edit commit 38382133c: `exodus_help_f1138.rs` 1 1, `exodus_help_f1138.mutation.patch` 4 4 (the index line, the hunk header, the removed and the added line), no other file; `--test exodus_help_f1138` 2 passed, 0 failed; the patch passes `git apply --check` on fe6eae25b | met |
| G1 | `git diff --numstat 38382133c fe6eae25b`: `2 0 crates/rcfd-cli/src/main.rs`; the added lines are the two lines of D1, in `USAGE`, without `--` | met |
| G2 | `git diff --numstat 1f6b89bad fe6eae25b`: `main.rs` 3 1, `calculix_help_f1229.rs` 141 0, `calculix_help_f1229.mutation.patch` 14 0, the two files of D3, this ADR; the proposal file is added with this addendum; no golden, hash table, other existing test, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json`, ledger or `docs/adr/index.md` | met |
| DE | `-p rcfd-cli --bins` 1 passed; `cli` 8, `formats` 2, `fluent` 2, `exodus_cli_f1127` 3, `calculix_cli_f1137` 3, `exodus_hdf5_cli_f1139` 2, `ui_cli_adr0730` 6 passed; 0 failed | met |
| B1 | `baseline_hashes`: 3 passed, 1 ignored (an existing ignored record), 0 failed | met |
| G | not finished when this addendum was written: the hosted gate is started on the final head after this commit; its run id is in the report to the lead | pending |

Rule 7: `rustfmt --check` on every tracked `.rs` file of `rcfd-cli` exit 0 and `python scripts/fmt_check.py rcfd-cli`
exit 0; `cargo clippy -p rcfd-cli --all-targets -- -D warnings` exit 0; `docs_site` 2 passed; `git apply --check` of the
341 tracked `*.mutation.patch` files: 339 apply, the two stale ones are those the brief names
(`canvas-f1150.spec`, `overset_fingerprints_adr0748`); `python scripts/process_report.py --check`: 1 failure, the
generated `docs/adr/index.md` is not current (left to the lead, rule 7).

Mutations, on the same copy, each against its one test, the copy restored after each:

| Id | Caught by | Result |
|---|---|---|
| M1 | M | caught: 2 of 6, the four refusals without `.inp CalculiX deck` |
| M2 | H1 | caught: 1 of 2 lines |
| M3 | H1 | caught: 1 of 2 lines |
| M4 | ADR 1146's `m1_unknown_format_message_names_exodus` | caught: 2 of 5 |

Deviations: so that the help commit stays the last commit, alone, this addendum and the proposal file are committed
before it, and the help commit is placed again on top with the same change; the source tree of the new tip is that of
fe6eae25b with this addendum and the proposal file added, so the local run stands for it. Actual size: done; 0; 0; 2;
about 45000.

Decision by the registered rule: **done, subject to G**. Every clause holds in the registered local run with no
amendment, the local default checks pass and 4 of 4 mutations are caught; the hosted gate has not finished. The help
commit and the test-edit commit wait for the maintainer's word at the merge (open questions 1 and 2); if either is
refused, F-1229 is not done.

The additive help edit, for the lead (`git diff` of the help commit, `crates/rcfd-cli/src/main.rs`), adds exactly:

```
@@ -114 +115 @@ (after "                               or an Exodus II file (.exo/.e)")
+                               or a CalculiX deck (.inp)
@@ -132 +134 @@ (after "                               in may also be an Exodus II file (.exo/.e);")
+                               in may also be a CalculiX deck (.inp);
```

### For the lead: roadmap entries

> Status of F-1229: done.

> ADR 1237, 2026-12-18, done subject to its hosted gate: the help of rcfd check-mesh and convert gains two lines naming the CalculiX deck (.inp), an additive edit in its own last commit that waits for the maintainer's approval at the merge, and the message for a mesh file whose format cannot be told lists ".inp CalculiX deck" beside .exo/.e; ADR 1146's expected message and mutation patch follow it in a commit of their own that also waits for the maintainer; H1 2 of 2 lines, M 6 of 6, the existing help and message tests and baseline_hashes pass, 4 of 4 mutations caught in a local registered run.

## Addendum 2: the hosted gate (2026-12-18)

| Id | Measured | Met |
|---|---|---|
| G | run 50276426185 of `gate.yml` (windows-latest, 4 shards) on `gate/f1229-help-names-inp` at a03909766, the head with the help commit last: conclusion success; `decide`, the four shards and `complete` success (`issues` skipped, as on a green run); no failed test | met |

The run was made once. So that the help commit stays the last commit, alone, this addendum is committed before it and the
help commit is placed again on top with the same change; the tree of the new tip is that of a03909766 with this addendum
and the proposal's note added (no Rust source, test or patch differs), so the gate stands for it. The gate branch is
deleted after this commit.

Decision by the registered rule: **done**. Every clause holds in its registered run with no amendment (H1, M, E, G1, G2),
the defaults are bit-identical (DE, B1, G) and 4 of 4 mutations are caught. The help commit and the test-edit commit still
wait for the maintainer's word at the merge (open questions 1 and 2); if either is refused, F-1229 is not done.

### For the lead: roadmap entries

These replace the entries of addendum 1.

> Status of F-1229: done.

> ADR 1237, 2026-12-18, done: the help of rcfd check-mesh and convert gains two lines naming the CalculiX deck (.inp), an additive edit in its own last commit that waits for the maintainer's approval at the merge, and the message for a mesh file whose format cannot be told lists ".inp CalculiX deck" beside .exo/.e; ADR 1146's expected message and mutation patch follow it in a commit of their own that also waits for the maintainer; H1 2 of 2 lines, M 6 of 6, the existing help and message tests and baseline_hashes pass, 4 of 4 mutations caught, and the hosted gate 50276426185 (windows-latest, 4 shards) has no failed test.
