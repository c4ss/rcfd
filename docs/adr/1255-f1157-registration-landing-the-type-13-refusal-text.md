# ADR 1255: F-1157 registration: landing the Gmsh type-13 refusal text of ADR 1073 on today's main

Status: **REGISTERED 2026-12-21, written before any code of F-1157 on this branch and before any run of its checks.**
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1157-land.md` ([the brief](briefs/f1157-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1157-land`, base
9a7278cef76c457907e84dd1fe9288334e0b5f79 (today's main, "the base" below), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1157-land`, scratch folder `E:/projects/cfd/w49i-work/f1157-land-scratch`.

Size (agent): done; 0; 2; 0; 130000

(Expected outcome done; no further registration; two heavy builds, the worktree's and the mutation copy's; no question;
about 130 000 bytes read.)

## What was done before this text

As the brief orders, the older branch `f1157-wedge-refusal-text` (head ae0ae08d1300269411e1b54ba8aedab17303e37f) was
merged first, giving 65d56bcc507a1c3cc1d0028d1b886814f0631127 ("the merge"). It had no conflict. So the item's code and
test stand on this branch before this registration: they are the commits 7cbdfa472 and dab624ee7 of
[ADR 1073](1073-f1157-registration-type-13-refusal-text-without-a-run-of-spaces.md), registered there before they were
written. No new code is planned here. No test was built or run on the merge before this text. One
`python scripts/process_report.py --check` was run on the merge while reading its usage: 1 failure,
`docs/adr/index.md` not current (the lead's page).

Read: AGENTS.md, the rules and the brief in full; ADR 1073 in full; the acceptance of F-1157 in `docs/roadmap.json`;
`crates/rcfd-io/src/gmsh_solid.rs` lines 1 to 330; `crates/rcfd-fem/src/error.rs` lines 451 to 458; the merge's diff
under `crates` in full; of ADR 1153 the lines on `mesh.prisms`; of ADR 1248 the registration (its form).

## What is taken from ADR 1073 unchanged

Its reading of the clauses a0 to a5, its designs D1 (the text) and D2 (the test), the files P1 and P2, the checks T1,
T2, D1, D2, L1, L2 and L3 with their limits, the mutations M1 to M3 with their named catchers, and its "Not covered".
No limit is changed. Its results are of the old head and are not used as results here.

**The maintainer's answer used**, as the brief gives it: F-1157 is done with the text on the opt-in path (the
maintainer's answer of 2026-12-05, recommended option taken). It answers question 1 of ADR 1073 with option (a): a1 to
a3 apply to the type-13 refusal of the opt-in read. It permits no edit of an existing test or golden, and none is made.

## What changed on main since the old branch's base (bfba36c2dfcaea89eb6b9753adf4460382715e0a)

- `crates/rcfd-io/src/gmsh_solid.rs`, `crates/rcfd-fem/src/convert.rs`, `crates/rcfd-fem/src/error.rs` and the tests
  `gmsh_wedge_f1042.rs` and `gmsh_shell_solid_f1039.rs`: no change (`git diff --stat` names none of them).
- `crates/rcfd-io/src/gmsh.rs`: changed by F-1060 (ADR 1009, opt-in geometric pairing of periodic links); T1 and T2 read
  through its `parse`, so they are run again for that reason.
- A new caller of the opt-in read: the solid case key `mesh.prisms` (F-1160, ADR 1153) calls `read_file_with_prisms`.
  Its test is added to L1 (row L1b). No test on main asserts the old text (`gmsh_wedge_f1042.rs` line 401 asks only
  `type 13`), found by a search of `crates` and `docs` for `type 13`.
- The new test lists no families, features, codes or keys, so there is no list to compare with main's.

## Checks

The base of D1, D2 and L3's proposal check is this branch's base, since ADR 1073's base is no longer the parent.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a1, a2, a3 | `t1_type13_refusal_exact_text` of `crates/rcfd-io/tests/gmsh_wedge_refusal_f1157.rs`, as ADR 1073 T1 | P1 and P2 refused with ADR 1073 D1's text exactly (n = 1, n = 2); no two spaces; `type 13` and `read_bytes_with_prisms` named | F-1157 acceptance (a1 to a3); ADR 1073 T1 | as stated | exact | code verification |
| T2 | a5 | `t2_reads_without_opt_in_unchanged`, as ADR 1073 T2 | P1 and P2 by `read_bytes` refused with the base's text, equal to `from_mesh`'s | F-1157 acceptance (a5); ADR 1073 T2 | as stated | exact | unchanged default output |
| D1 | a4, a5 | `git diff -U0 9a7278cef <head> -- crates` | one hunk in `gmsh_solid.rs`, which removes the base's line 297 alone and adds at most 2 lines, both inside the literal; the new test and its mutation patch added; no other file under `crates` | F-1157 acceptance (a4, a5); ADR 1073 D1 | as stated | exact | unchanged default output |
| D2 | a4, a5 | `git diff --name-only 9a7278cef <head>` | only `gmsh_solid.rs`, the new test, its patch, ADR 1073 and `1073-F-1157.json` (the old branch's records), this ADR and `docs/roadmap/proposals/1255-F-1157.json` | rule 3; ADR 1073 D2 | as stated | exact | unchanged default output |
| L1 | a4, a5 | unedited tests: `gmsh_wedge_f1042`, `gmsh_shell_solid_f1039` and `--lib` of `rcfd-io` | pass | rule 2; rule 7; ADR 1073 L1 | pass | exact | unchanged default output |
| L1b | a5 | unedited test of the caller new on main: `solid_case_prisms_f1160` of `rcfd-api` | pass (its own ignored records as written) | rule 7 | pass | exact | unchanged default output |
| L2 | a5 | `baseline_hashes` of `rcfd-api` | pass (its own ignored record as written) | rule 3; ADR 1073 L2 | pass | exact | unchanged default output |
| L3 | a0 | `python scripts/fmt_check.py rcfd-io`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `docs_site` of `rcfd-cli`; `python scripts/roadmap_proposals.py check --at 9a7278cef docs/roadmap/proposals/1255-F-1157.json`; `git apply --check` of every tracked `*.mutation.patch` | exit 0 each | rules 7, 9 and 16; the brief; ADR 1073 L3 | pass | exact | code verification |

Every limit is exact, so the margin is not a number. These local checks are the registered run; the hosted gate is the
lead's joint gate over the landed branches.

### Set-up and order

Every shell has `CARGO_TARGET_DIR` under the scratch folder and `CARGO_BUILD_JOBS=2`; free memory is looked at before
each build (at least 8 GB). The test binaries are built once in release (`cargo test --release --no-run`), one cargo
command at a time, then each binary is run once from its crate's folder, those that do not depend on each other side by
side. `docs_site` is run after this ADR's addendum is written, since it reads `docs/`; D1 and D2 are taken at the last
commit before the addendum and D2 again by eye on the addendum's own commit. ADR 1073's set-up build S1 (the CLI, runner
and MCP binaries) is no check and no test here needs it; it is left out.

### Negative controls and mutations (rule 16)

As ADR 1073: the negative control is the base's own text, which M1 restores. M1 to M3 are run once each on a
`git archive` copy of the head in the scratch folder, one after the other in the same copy with one target folder of
its own; the script restores the file between them and checks that the text it replaces is present once before and the
mutated text after, else the mutation is recorded as not run. The test must compile (`cargo test --no-run`, exit 0),
then the named catcher is run alone. M1 is applied from the committed patch.

| Id | Mutation | Must fail |
|---|---|---|
| M1 | the committed `gmsh_wedge_refusal_f1157.mutation.patch`: the base's literal with its run of spaces | T1 |
| M2 | ` on the opt-in entries (read_bytes_with_prisms, read_file_with_prisms)` removed from the text | T1 |
| M3 | `fem` of `gmsh_solid.rs` prefixes `gmsh: ` to an `rcfd-fem` refusal | T2 |

## Decision rule

**done** if T1, T2, D1, D2, L1, L1b, L2 and L3 are met in their registered runs with no amendment and M1 to M3 are each
caught by the named catcher; **partial** otherwise, naming the check that missed. A missed limit is recorded with its
measurement (rule 2).

## Not covered

As ADR 1073: the refusal of a prism read without the opt-in keeps its bytes and names no opt-in; `read_file_with_prisms`
is not run by T1 (it reads the file and calls `read_bytes_with_prisms`). The text names the two Rust entries and not the
case key `mesh.prisms`, which came to main after it was written; a user of the key has already opted in.

## Addendum 1: results (2026-12-21)

Nothing above is changed. Head of the runs: a7cb28174 (this registration on the merge 65d56bcc5; no code commit
follows it). Each check was run once.

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | ADR 1073 D1's text exactly (n = 1, n = 2); no two spaces; type 13 and the opt-in named | both files equal to the text with 1 and with 2; two spaces at none; `t1_type13_refusal_exact_text` ok | yes |
| T2 | the base's text, equal to `from_mesh`'s | both `cell 0: a prism (5 faces) is not converted to a solid element; only meshes of tetrahedra or of hexahedra are`, equal to `from_mesh`'s; `t2_reads_without_opt_in_unchanged` ok | yes |
| D1 | one hunk in `gmsh_solid.rs`, line 297 removed, at most 2 lines added; the test and patch added; nothing else under `crates` | `@@ -297 +297,2 @@`; the test and its patch added; no other file | yes |
| D2 | only the named files | `gmsh_solid.rs`, the test, its patch, ADR 1073, `1073-F-1157.json`, this ADR; this addendum's commit adds `1255-F-1157.json` | yes |
| L1 | pass | `gmsh_wedge_f1042` 3 passed, `gmsh_shell_solid_f1039` 8 passed, `rcfd-io --lib` 40 passed; 0 failed, 0 ignored | yes |
| L1b | pass | `solid_case_prisms_f1160` 5 passed; 0 failed, 0 ignored | yes |
| L2 | pass | `baseline_hashes` 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | exit 0 each | `fmt_check.py rcfd-io` 0; clippy 0; `docs_site` 2 passed (run on the tree of this addendum, before the figures of this row were put in); the proposal check 0 (`F-1157: todo -> done; note + 407 characters`); `git apply --check` passes for 354 of 354 patches | yes |

Mutations, each on the copy, built with exit 0, then the named catcher alone: M1 caught by T1 (both files, two spaces
at byte 106); M2 caught by T1 (both files, opt-in not named); M3 caught by T2 (both files, `gmsh: cell 0: ...`).

Deviations: none. Not run: `read_file_with_prisms` by T1 (as registered; `solid_case_prisms_f1160` goes through it), the
other integration tests and the workspace suite (rule 7), a hosted gate (the lead's joint gate). No existing test,
golden or hash table was edited.

Actual size: done; 0; 2; 0; 130000.

Decision by the registered rule: **done**: every check met in its one registered run with no amendment, M1 to M3 caught.

Open questions for the maintainer: none.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1255, 2026-12-21, done: the type-13 refusal text of ADR 1073 landed on today's main unchanged: one line with no run of spaces naming read_bytes_with_prisms and read_file_with_prisms, asserted exactly for 1 and 2 elements; reads without the opt-in keep rcfd-fem's prism refusal byte for byte; ADR 1073's checks, the mesh.prisms test (F-1160) and baseline_hashes pass on the merged head, M1 to M3 caught.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/1255-F-1157.json`. It replaces `1073-F-1157.json`, which came with the old
branch's history and is for the same item: apply 1255's alone.
