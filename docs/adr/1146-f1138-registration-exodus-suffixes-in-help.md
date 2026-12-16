# ADR 1146: F-1138 registration: the help of rcfd check-mesh and convert names the Exodus suffixes .exo and .e

Status: **REGISTERED 2026-12-16, written before any code of F-1138 and before any run of its checks.** Before this text
nothing of F-1138 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1138-exodus-suffixes-in-help.md` ([the brief](briefs/f1138-exodus-suffixes-in-help.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1138-exodus-suffixes-in-help`,
at the brief's commit 0f060bf39 (the base). Scratch folder `E:/projects/cfd/w49i-work/f1138-exodus-suffixes-in-help-scratch`.
Parent: [ADR 0958](0958-f1127-registration-exodus-flow-case.md) (F-1127), whose open question 1 was answered (a) and
entered as this item.

Size (agent): done; 0; 0; 2; 60000

## The item

The acceptance of F-1138, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. The help text of check-mesh and convert, and the message for a mesh file whose format cannot be told, list .exo and .e beside the other suffixes; the CLI help golden gains only that text, an additive edit made in its own commit that waits for the maintainer's approval. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** the help text of `check-mesh` lists `.exo` and `.e` beside its other suffixes; **c2** the help text of
`convert` does the same; **c3** the message for a mesh file whose format cannot be told does the same; **c4** the CLI help
gains only that text, an additive edit in its own commit that waits for the maintainer's approval; **c5** every other call
gives the bytes it gave before, and `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; the record of F-1138 in
`docs/roadmap.json` (by a script); ADR 0958 lines 1 to 100 and the lines a search for its checks, questions and answers
gave (107 to 111, 121 to 129, 146 to 165, 172 to 210) (its D4, the reading of `.exo`, `.e` and `CDF` files by
`check-mesh` and `convert`; its C3 negative controls; its open question 1, option (a): "an additive edit of the help lines
of `check-mesh` and `convert` naming `.exo/.e (Exodus II)`, in a separate commit after the maintainer's word"); ADR 0962
lines 1 to 40, 110 to 182 and 275 to 290 (its question 2, `.inp` in this help edit, left with F-1138 without an answer);
ADR 0964 line 163; the [tolerance table](../process/tolerances.md) row "Bit-identity of default output". Code, at the base:

- `crates/rcfd-cli/src/main.rs` lines 40 to 145 (the constant `USAGE`, printed by `rcfd --help`, `rcfd -h` and `rcfd help`;
  line 113 the line of `check-mesh`, lines 130 to 132 those of `convert`), 808 to 881 (`is_exodus_input`, `read_mesh`, the
  message `cannot tell the mesh format of '{path}' (expected .msh/.cas, .toml/.json case, or an OpenFOAM directory)` at
  line 878), 883 to 975 (`cmd_check_mesh`, `cmd_convert`: both print a `read_mesh` error as `error: <message>` and exit 1).
- `crates/rcfd-cli/src/convert_formats.rs` lines 37 to 56 (`try_convert`: for an output `.stl`, `.dat` or `.xmf` the same
  `read_mesh` is called).
- The existing tests that read the help or the message: `cli.rs` (`help_and_version_and_unknown_command`: the help
  contains each command name), `ui_cli_adr0730.rs` (`help_alone_is_the_usage`: `rcfd help` equals `rcfd --help`), the
  `--help` tests of `duct_modes_f451`, `map_warm_f329`, `project_init_f835`, `project_trash_adr0736`,
  `serve_loopback_adr0739`, `cosim_serve_f444`, and `exodus_cli_f1127`, `calculix_cli_f1137`, `exodus_hdf5_cli_f1139`
  (each asserts only that stderr contains `cannot tell the mesh format of`). `git grep` finds the help's text and the
  message's suffix list in no other file: there is no separate golden file of the CLI help; the help golden is the
  constant `USAGE` itself.
- `apps/studio-web/tests/support/capabilities.ts` lines 183 to 234 (`helpCapabilities`: the Studio's capability
  inventory takes commands from lines indented by exactly four spaces and options from `--flag` tokens; a line indented
  further with no `--` adds nothing).

No arithmetic and no published source is needed: the change is text. Nothing here comes from a vendor.

## Design

**D1, the help (c1, c2, c4).** Two lines are added to `USAGE`, each indented by 31 spaces like the description lines
around them, and no line of `USAGE` is removed or changed (the rules' rule 3, the class of additive golden edits):

- after the line of `check-mesh` (line 113): `                               or an Exodus II file (.exo/.e)`
- after the first line of `convert` (line 130): `                               in may also be an Exodus II file (.exo/.e);`

Each stands directly under the line that lists the command's input suffixes, so `.exo` and `.e` are listed beside them in
the help's own `a/b` form. A line added rather than an existing line extended keeps the edit in the class of rule 3 that
removes or changes no line. The lines carry no `--` and are not indented by four spaces, so the Studio's inventory gains no
command and no option. This edit is the last commit of the work, alone (c4); it waits for the maintainer's approval at the
merge.

**D2, the message (c3).** The message of `read_mesh` becomes `cannot tell the mesh format of '{path}' (expected .msh/.cas,
.exo/.e, .toml/.json case, or an OpenFOAM directory)`: `.exo/.e, ` inserted after `.msh/.cas, `. The message is not a
golden; it is changed in the code commit. Only refusals of files whose format cannot be told change their text; no file
that was read is read differently, and no refusal by a reader changes (a file named `.exo` or `.e` never reaches this
message, since `is_exodus_input` takes it first).

**D3, what does not change (c5).** No reader, no dispatch, no flow-case code, no case or mesh hash table, no
`baseline_hashes.rs`, no existing test, no `Cargo.toml` or `Cargo.lock`. The `.inp` suffix of CalculiX (ADR 0962 question
2) is outside the acceptance ("gains only that text") and is not added (open question 2).

## Checks (rule 14)

The registered run is local, by the brief: the hosted runners are saturated (some twenty full gates queued on
2026-12-16), so a full gate run on GitHub is registered as **not needed** for this work, and nothing is pushed. Every check
below runs once, in the release profile, with `CARGO_BUILD_JOBS=2` and the target folder
`E:/projects/cfd/w49i-work/f1138-exodus-suffixes-in-help-scratch/target`, on the final head (the help commit included).
Each new test prints its result and `met` or `MISSED` before its one assertion. The new test file is
`crates/rcfd-cli/tests/exodus_help_f1138.rs`. "The block of a command" in `rcfd --help` is its line (indented by four
spaces) and the following lines up to the next line indented by exactly four spaces and a letter. "The help commit" is the
last commit; "the code commit" the one before it.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | c1, c2 | `rcfd --help` exits 0; the block of `check-mesh` contains the line `or an Exodus II file (.exo/.e)` and the block of `convert` the line `in may also be an Exodus II file (.exo/.e);` (trimmed lines compared); `rcfd help` and `rcfd -h` print the same bytes as `rcfd --help` (`exodus_help_f1138.rs`, `h1_help_names_exodus_suffixes`) | 2 of 2 lines found; 3 of 3 outputs equal | the acceptance (c1, c2); ADR 0958 question 1 (a) | as stated | 1 | code verification |
| M | c3 | the binary on a file `x.vtk` (any bytes) in a temporary folder: `check-mesh x.vtk`, `convert x.vtk out.vtu` and `convert x.vtk out.dat` each exit 1 with stderr exactly `error: cannot tell the mesh format of '<path>' (expected .msh/.cas, .exo/.e, .toml/.json case, or an OpenFOAM directory)` and a newline, and no output file written; negative controls, unchanged: `check-mesh` of a copy of `exodus_cantilever_hex8.msh` named `twin.exo` exits 1 with stderr containing `no 'CDF' magic` and not `cannot tell`, and `check-mesh` of `exodus_cantilever_hex8.msh` exits 0 with empty stderr (`m1_unknown_format_message_names_exodus`) | 5 of 5 as stated | the acceptance (c3); ADR 0958 C3 (the controls' messages) | 5 of 5 | 1 | code verification |
| G1 | c4 | `git diff --numstat <code commit> HEAD` names only `crates/rcfd-cli/src/main.rs` with `2 0` (2 added, 0 removed); the two added lines are the two lines of D1, inside `USAGE`, and contain no `--` | as stated | the acceptance (c4, "gains only that text", "in its own commit"); rule 3 (additive class) | as stated | 1 | unchanged default output |
| G2 | c4, c5 | `git diff --numstat 0f060bf39 HEAD` names only: this ADR, `crates/rcfd-cli/src/main.rs` (`3 1`: the two help lines and the message line), `crates/rcfd-cli/tests/exodus_help_f1138.rs`, `crates/rcfd-cli/tests/exodus_help_f1138.mutation.patch` and `docs/roadmap/proposals/1146-F-1138.json`; no golden, hash table, existing test, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json`, ledger or `docs/adr/index.md` | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |
| DE | c5 | existing tests, unedited and passing: the unit tests of the binary (`-p rcfd-cli --bins`); `rcfd-cli` test files `cli`, `formats`, `fluent`, `exodus_cli_f1127`, `calculix_cli_f1137`, `exodus_hdf5_cli_f1139`, `ui_cli_adr0730`; the help tests `duct_modes_f451::u1_usage_errors_and_h1_help_lines`, `map_warm_f329::b4_help_names_the_flag`, `project_init_f835::help_names_project_init`, `project_trash_adr0736::c4_usage_errors_and_help`, `serve_loopback_adr0739::help_names_the_flag`, `cosim_serve_f444::h2_a_bad_case_stops_rcfd_serve_with_a_located_error` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief | pass | 1 | unchanged default output |

The documentation check `cargo test -p rcfd-cli --release --test docs_site`, fmt (`python scripts/fmt_check.py rcfd-cli`),
clippy (`cargo clippy -p rcfd-cli --all-targets -- -D warnings`), `python scripts/roadmap_proposals.py check --start 1199`
and `python scripts/process_report.py --check` run as rule 7 and the brief ask; they are not rows of the decision.

## Negative controls and mutations (rule 16)

Negative controls are in M (an Exodus-named Gmsh file keeps the Exodus reader's refusal, a Gmsh file keeps its read with
no message). Mutations, each run once on a `git archive` copy of the final head in the scratch folder, the mutated line
checked with `git diff --stat`, each against the one test that should catch it:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the message of `read_mesh` back to its base text (no `.exo/.e, `) | M |
| M2 | the added `check-mesh` help line removed | H1 |
| M3 | the added `convert` help line removed | H1 |

M1 is committed as `crates/rcfd-cli/tests/exodus_help_f1138.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-cli --release --target-dir target/mutation --test exodus_help_f1138 -- m1_unknown_format_message_names_exodus`.
It is committed with the code, before the help commit; `git apply --check` of it on the final head is part of G2's run.

## Decision rule

Done for F-1138 if every clause holds in its registered run with no amendment (H1, M, G1, G2), the defaults are
bit-identical (DE, B1) and each mutation is caught by its registered check; partial otherwise. The help commit waits for
the maintainer's approval at the merge whatever the outcome (open question 1); if it is refused, the lead drops that
commit, H1 then fails, and F-1138 is not done.

## Not covered

- `.inp` (CalculiX, ADR 0962) is not added to the help or the message (open question 2).
- The help of the flow case's `mesh.file` (the schema's text) is not touched: the acceptance names the two commands and
  the message.
- No full gate run on GitHub (the brief, above).

## Open questions for the maintainer

1. **The help edit.** (a) Approve the help commit, the two lines of D1, as an additive golden edit; (b) refuse it, and
   F-1138 stays partial. Recommended (a): the commands read these files since ADR 0958. Not taken: rule 3 and the
   acceptance leave it to the maintainer's word.
2. **`.inp` in the same help and message.** (a) A follow-up item adds `.inp (CalculiX)` the same way; (b) leave it.
   Recommended (a), since `check-mesh` and `convert` read decks since ADR 0962. Not taken: outside this acceptance (scope,
   rule 6).

## Addendum 1: results (2026-12-16)

The registered run ran once, locally, in the release profile with `CARGO_BUILD_JOBS=2` and its own target folder, on the
commit 4d324714 (the help commit, then the tip). Its logs are in the scratch folder. Every check below is as registered;
no limit was changed, no test ignored, skipped or run again.

| Id | Measured | Met |
|---|---|---|
| H1 | `rcfd --help` exit 0; the line `or an Exodus II file (.exo/.e)` in the block of `check-mesh` and `in may also be an Exodus II file (.exo/.e);` in the block of `convert`: 2 of 2; `rcfd help` and `rcfd -h` equal to `rcfd --help`: 3 of 3 | met |
| M | `check-mesh x.vtk`, `convert x.vtk out.vtu`, `convert x.vtk out.dat`: exit 1, stderr exactly `error: cannot tell the mesh format of '<path>' (expected .msh/.cas, .exo/.e, .toml/.json case, or an OpenFOAM directory)`, no output file; `twin.exo` exit 1 with `no 'CDF' magic`; the twin `.msh` exit 0 with empty stderr: 5 of 5 | met |
| G1 | `git diff --numstat a46f8162 4d324714`: `2 0 crates/rcfd-cli/src/main.rs`; the added lines are the two lines of D1, in `USAGE`, without `--` | met |
| G2 | `git diff --numstat 0f060bf39 4d324714`: `main.rs` 3 1, `exodus_help_f1138.rs` 132 0, `exodus_help_f1138.mutation.patch` 14 0, this ADR; the proposal file `docs/roadmap/proposals/1146-F-1138.json` is added with this addendum; no golden, hash table, existing test, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json`, ledger or `docs/adr/index.md`; the patch passes `git apply --check` on 4d324714 | met |
| DE | `-p rcfd-cli --bins` 1 passed; `cli` 3, `formats` 8, `fluent` 2, `exodus_cli_f1127` 3, `calculix_cli_f1137` 2, `exodus_hdf5_cli_f1139` 2, `ui_cli_adr0730` 2 passed; the six named help tests 1 passed each; 0 failed | met |
| B1 | `baseline_hashes`: 3 passed, 1 ignored (an existing ignored record), 0 failed | met |

Rule 7: `python scripts/fmt_check.py rcfd-cli` exit 0; `cargo clippy -p rcfd-cli --all-targets -- -D warnings` exit 0;
`docs_site` 6 passed; `python scripts/roadmap_proposals.py check --start 1199` exit 0 (F-1138 todo to done, F-1199 new).

Mutations, on a `git archive` copy of 4d324714 in the scratch folder, each against its one test:

| Id | Caught by | Result |
|---|---|---|
| M1 | M (`m1_unknown_format_message_names_exodus`) | caught: 2 of 5, the three refusals without `.exo/.e` |
| M2 | H1 | caught: 1 of 2 lines |
| M3 | H1 | caught: 1 of 2 lines |

Deviations: so that the help commit stays the last commit, alone, this addendum and the proposal file are committed
before it, and the help commit is placed again on top with the same change; the source tree of the new tip is that of
4d324714 with this addendum and the proposal file added, so the run above stands for it. Not run: a gate on GitHub
(registered as not needed). Actual size: done; 0; 0; 2; about 70000.

Decision by the registered rule: **done**. Every clause holds in the registered run with no amendment, the defaults are
bit-identical and 3 of 3 mutations are caught. The help commit waits for the maintainer's approval at the merge (open
question 1); refused, it is dropped and F-1138 is not done.

The additive help edit, for the lead (`git diff` of the help commit, `crates/rcfd-cli/src/main.rs`), adds exactly:

```
@@ -113 +114 @@ (after "    check-mesh <mesh|case>     quality report for a .msh file, an OpenFOAM polyMesh directory or a case")
+                               or an Exodus II file (.exo/.e)
@@ -130 +132 @@ (after "    convert <in> <out>         convert a mesh: in = .msh, Plot3D grid (.x/.xyz/.p3d/.grd, --block n) or OpenFOAM dir;")
+                               in may also be an Exodus II file (.exo/.e);
```

### For the lead: roadmap entries

> Status of F-1138: done.

> ADR 1146, 2026-12-16, done: the help of rcfd check-mesh and convert gains two lines naming Exodus II (.exo/.e), an additive edit in its own last commit that waits for the maintainer's approval at the merge, and the message for a mesh file whose format cannot be told lists .exo/.e beside .msh/.cas; H1 2 of 2 lines, M 5 of 5, the existing help and message tests and baseline_hashes pass unedited, 3 of 3 mutations caught, in a local registered run (no gate on GitHub, the runners saturated).

> Follow-up (key inp-in-help): "The help of rcfd check-mesh and convert, and the message for a mesh file of unknown format, name the CalculiX suffix .inp"; deps F-1138, F-1137; acceptance: Every limit not stated here is registered in the ADR before the run. The help text of check-mesh and convert, and the message for a mesh file whose format cannot be told, list .inp (CalculiX) beside the other suffixes; the CLI help gains only that text, an additive edit made in its own commit that waits for the maintainer's approval. Defaults keep their bits: baseline_hashes.rs and the case and mesh hash tables pass unedited.
