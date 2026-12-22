# ADR 1073: F-1157 registration: the Gmsh type-13 refusal text without its run of spaces

Status: **REGISTERED 2026-12-05, written before any code of F-1157 and before any run of its checks.**
What was done before this text: reading (below); `git merge f1042-wedge-elements` into the branch (the lead's
instruction: the wedge work of F-1042 is on that branch, head 909f1b08, not yet on main), which made the merge commit
bfba36c2 (`bfba36c2dfcaea89eb6b9753adf4460382715e0a`), the base of every comparison below; at that base, as step 0,
`python scripts/fmt_check.py rcfd-io` (exit 0), `cargo clippy -p rcfd-io --all-targets -- -D warnings` and the set-up
build S1 (below), neither of them a check. No check of this registration was run. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1157-wedge-refusal-text.md` ([the brief](briefs/f1157-wedge-refusal-text.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1157-wedge-refusal-text`,
made by the lead at 7622ebfb, with the merge above. Scratch folder `E:/projects/cfd/w49i-work/f1157-wedge-refusal-text-scratch`.

## The item

The acceptance of F-1157 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The refusal text of an element of Gmsh type 13 read without the wedge opt-in has no run of two or more spaces and still names the element type and the opt-in; a test asserts the exact text; every other refusal text and every read without the opt-in gives the bytes it gave before.

Clauses: **a0** every limit not stated is registered here before the run; **a1** the refusal text of a Gmsh type-13
element has no run of two or more spaces; **a2** it still names the element type and the opt-in; **a3** a test asserts
the exact text; **a4** every other refusal text gives the bytes it gave before; **a5** every read without the opt-in
gives the bytes it gave before. It comes from deviation (4) of the results of
[ADR 1000](1000-f1042-registration-wedge6-and-wedge15-elements.md), entered by the lead on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always).

**The reading of "read without the wedge opt-in".** The text with the run of spaces (line 297 of
`crates/rcfd-io/src/gmsh_solid.rs` at the base, the line ADR 1000's deviation (4) names) is in `quadratic` inside
`if prisms`: it is reached only on the opt-in entries `read_bytes_with_prisms` and `read_file_with_prisms`. A type-13
element read without the opt-in (`read_bytes`, `read_file`) never reaches it: `from_mesh_with` with the default options
refuses the first prism cell before (`FemError::UnsupportedCell`, `crates/rcfd-fem/src/convert.rs` line 191, its text
`crates/rcfd-fem/src/error.rs` lines 453 to 456), a text that holds no run of spaces and that clause a5 keeps. So a1 to
a3 are read as the refusal of type 13 that the opt-in read gives, the one text the brief's list of owned files names
("the one refusal text"), whose element type 13 is the one prism type the opt-in still refuses. Taken on the
maintainer's standing instruction of 2026-11-11 (take the recommendation); question 1 asks it.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work; ADR 1049 in full (the form of a
registration); of ADR 1000 D6 (lines 146 to 158), the R3 row (line 202) and its results with deviation (4) (lines 320 to
370); of ADR 1060 lines 30 to 40 and 100 to 104 (the run of spaces left as it was); the roadmap entry of F-1157 (by a
script). Of `crates/rcfd-io/src/gmsh_solid.rs` lines 1 to 130 (the entries and `read`) and 250 to 340 (`quadratic`); of
`crates/rcfd-io/src/gmsh.rs` `classify` (lines 153 to 163); of `crates/rcfd-fem/src/convert.rs` lines 165 to 290
(`cell_nodes`, `from_mesh_with`); of `crates/rcfd-fem/src/error.rs` lines 440 to 460; of `crates/rcfd-core/src/error.rs`
`Error::Io`. Rule 2, the existing tests: of `crates/rcfd-io/tests/gmsh_wedge_f1042.rs` lines 1 to 55 and 240 to 420 (the
helpers, `mixed_quadratic_prisms` and `r3_pyramids_refused_with_ids_and_count`, whose third check asks only
`msg.contains("type 13")`); a search of `crates/`, `apps/` and `docs/` for the old text's words (`type 13`, `18-node`,
`are refused; prisms`, `Wedge15) elements`) found no other test or page that reads it; the head of
`crates/rcfd-io/tests/gmsh_shell_solid_f1039.mutation.patch` (the form of a committed patch). No existing test asserts
the old text, so rule 2 does not stop this work. Bytes read: about 100 000. No outside source: the item is a text.

## Design

**D1, the text.** The literal at line 297 of the base is replaced by one literal written over two source lines with a
`\` line continuation (the continuation drops the next line's leading spaces, which is what the base's literal lost),
giving, for `n` type-13 elements:

`{n} volume elements of type 13 (18-node prism) are refused; prisms are read on the opt-in entries (read_bytes_with_prisms, read_file_with_prisms) as 6-node (type 6, Wedge6) or 15-node (type 18, Wedge15) elements (ADR 1000)`

It names the element type (`type 13 (18-node prism)`) and the opt-in by its two entries (a2). With the reader's prefix
the error is `Error::Io("gmsh: " + text)`. Nothing else in any file of a crate changes: not the condition, not the other
refusals, not the doc comment of the module (line 22, which says what the text says). No golden, no hash table and no
`baseline_hashes.rs` is touched; `gmsh_solid.rs` is no shared solver file, and `baseline_hashes` is run because the
brief's goal lists it.

**D2, the test.** A new file `crates/rcfd-io/tests/gmsh_wedge_refusal_f1157.rs` (header `ADR 1073`, `F-1157`) writes two
small `.msh` 2.2 files in memory, by a copy of the helpers `msh22` and `mixed_quadratic_prisms` of `gmsh_wedge_f1042.rs`
(the existing file is not edited) generalised to a type per layer: **P1** two stacked prisms, the lower of type 18 and
the upper of type 13 (the file of R3's third check), and **P2** the same two prisms both of type 13.

## Checks (rule 14)

The test file of D2, two tests. The texts are compared as `String`s (`==`), taken from `rcfd_core::Error::Io` as
`gmsh_wedge_f1042.rs` takes them (`text`).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a1, a2, a3 | `t1_type13_refusal_exact_text`: P1 and P2 by `gmsh_solid::read_bytes_with_prisms` with `SolidImportOptions::default()` | both refused; the text equal to `gmsh: ` and D1's text with n = 1 (P1) and n = 2 (P2); in each, 0 occurrences of two spaces, and it contains `type 13` and `read_bytes_with_prisms` | F-1157 acceptance (a1 to a3) | as stated | exact | code verification |
| T2 | a5 | `t2_reads_without_opt_in_unchanged`: P1 and P2 by `gmsh_solid::read_bytes` (no opt-in) | both refused with the text `cell 0: a prism (5 faces) is not converted to a solid element; only meshes of tetrahedra or of hexahedra are` (the base's text, from `error.rs` lines 453 to 456 and `convert.rs` line 191), and equal to `from_mesh(gmsh::read_bytes(..))`'s error text | F-1157 acceptance (a5) | as stated | exact | unchanged default output |
| D1 | a4, a5 | `git diff -U0 bfba36c2dfcaea89eb6b9753adf4460382715e0a <head> -- crates` | one hunk in `gmsh_solid.rs`, which removes the base's line 297 alone and adds at most 2 lines, both inside D1's literal; the new test file and its mutation patch added; no other file under `crates` | F-1157 acceptance (a4, a5); the brief's list of owned files | as stated | exact | unchanged default output |
| D2 | a4, a5 | `git diff --name-only bfba36c2dfcaea89eb6b9753adf4460382715e0a <head>` | only `gmsh_solid.rs`, the new test, its mutation patch, this ADR and `docs/roadmap/proposals/1073-F-1157.json`: no golden, `baseline_hashes.rs`, existing test, `docs/roadmap.json`, ledger or index | rule 3; the brief's list of owned files | as stated | exact | unchanged default output |
| L1 | a4, a5 | unedited existing tests: `cargo test -p rcfd-io --release --test gmsh_wedge_f1042 --test gmsh_shell_solid_f1039` and `cargo test -p rcfd-io --release --lib` | pass (their own ignored records as written) | rule 2; rule 7 | pass | exact | unchanged default output |
| L2 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | a0 | `python scripts/fmt_check.py rcfd-io`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at bfba36c2dfcaea89eb6b9753adf4460382715e0a --start 1159 docs/roadmap/proposals/1073-F-1157.json`; `git apply --check` of the committed patch | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

The margin is the limit divided by the estimate (rule 14); every limit here is exact. T1 and T2 run as one
`cargo test -p rcfd-io --release --test gmsh_wedge_refusal_f1157`.

### Set-up and order (each step once, every shell with `CARGO_TARGET_DIR` `E:\projects\cfd\w49i-work\f1157-wedge-refusal-text-scratch\target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch folder's `tmp`)

S1 `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, at the base before this text (not a check). Then the
code and the test of D1 and D2 (one commit, fmt and clippy run before it), the committed mutation (one commit), then T1
and T2 in one run, L1, L2, D1, D2 and L3, each once; then the mutations below; then the addendum and the proposal (one
commit, fmt and clippy run before it); `python scripts/process_report.py --check` last, its result reported (rule 7).

### Negative controls and mutations (rule 16)

The negative control is the base itself: its text holds a run of 18 spaces (between `Wedge6)` and `or`) and names no
opt-in entry, so T1 fails on it; M1 is that base text restored. Each mutation is run once on a `git archive` copy of the
code commit's tree in the scratch folder, with its own fresh target folder (`target-m<k>` beside the copy): the scratch
script `mutate.py` replaces the exact text, with a guard that the text it replaces is present once before and that the
mutated text is present after (else it stops and the mutation is recorded as not run); then the test is compiled
(`cargo build --release -p rcfd-io --tests`, exit 0 required, else not run), then the named catcher is run alone.

| Id | Mutation | Must fail (the one named catcher) |
|---|---|---|
| M1 | the base's literal of line 297 restored, with its run of spaces | T1 (`t1_type13_refusal_exact_text`) |
| M2 | D1's text without its opt-in names: ` on the opt-in entries (read_bytes_with_prisms, read_file_with_prisms)` removed | T1 (`t1_type13_refusal_exact_text`) |
| M3 | `fem` of `gmsh_solid.rs` prefixes `gmsh: ` to an `rcfd-fem` refusal (`Error::Io(format!("gmsh: {e}"))`), which changes every read without the opt-in that `from_mesh` refuses | T2 (`t2_reads_without_opt_in_unchanged`) |

M1 is committed as `crates/rcfd-io/tests/gmsh_wedge_refusal_f1157.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test gmsh_wedge_refusal_f1157 -- t1_type13_refusal_exact_text`.

## Size

Size (agent): done; 0; 5; 1; 100000

(Expected outcome done; no further registration; five heavy runs on the shared machine: S1, the run of T1, T2, L1 and
L2, and the three mutation builds counted as three; one question for the maintainer; about 100 000 bytes read.)

## Decision rule

**done** for F-1157 if every clause holds in its registered run with no amendment (T1, T2, D1, D2, L1 to L3 met, clauses
a1 to a3 in the reading registered above), the defaults are bit-identical (T2, D1, D2, L1, L2) and each of M1 to M3 is
caught by its named catcher; **partial** otherwise, naming the check that missed. A missed limit is recorded with its
measurement and held as a `*_known_miss` record (rule 2).

## Not covered

- The refusal of a prism read without the opt-in (rcfd-fem's `UnsupportedCell`): kept byte for byte (a5); it names no
  opt-in (question 1).
- The doc comment of `gmsh_solid.rs` (line 22) and every other text of the reader; `read_file_with_prisms` is reached
  through `read_bytes_with_prisms` (one line, `std::fs::read` then the call) and is not run by the test.

## Open questions for the maintainer

- **Q1. "Read without the wedge opt-in" (scope).** The text with the run of spaces is reached only with the opt-in; a
  type-13 element read without it is refused earlier by rcfd-fem with a text that has no run of spaces and names no
  opt-in. (a) as registered: a1 to a3 apply to the type-13 refusal of the opt-in read, the one text the brief names, and
  the read without the opt-in keeps its bytes (a5); (b) also make the refusal of a prism without the opt-in name the
  opt-in entries, which changes a default refusal text (against a5) in `rcfd-fem`, a file this brief does not own, as a
  follow-up item. Recommendation: (a); (b) only if a user of the default reader is to be pointed to the opt-in.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: 6de6151e (this registration, alone, after the base's merge
commit bfba36c2), 7cbdfa47 (the text and the test), dab624ee (the committed mutation M1), then this addendum with the
proposal. Each check was run once, with no amendment, in the registered order, every shell with the scratch
`CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8` and the scratch `TMP` and `TEMP`. Set-up S1 exit 0 at the base (2 min 15 s).
`fmt_check.py rcfd-io` and clippy of `rcfd-io` exit 0 at step 0 and before each commit.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | P1 and P2 refused with D1's text exactly (n = 1, n = 2); no two spaces; `type 13` and `read_bytes_with_prisms` named | P1: `gmsh: 1 volume elements of type 13 (18-node prism) are refused; prisms are read on the opt-in entries (read_bytes_with_prisms, read_file_with_prisms) as 6-node (type 6, Wedge6) or 15-node (type 18, Wedge15) elements (ADR 1000)`, equal; P2 the same with 2, equal; two spaces found at none of them; `t1_type13_refusal_exact_text` ok | yes |
| T2 | P1 and P2 by `read_bytes` refused with the base's text, equal to `from_mesh`'s | both `cell 0: a prism (5 faces) is not converted to a solid element; only meshes of tetrahedra or of hexahedra are`, equal to `from_mesh`'s; `t2_reads_without_opt_in_unchanged` ok | yes |
| D1 | one hunk in `gmsh_solid.rs`: the base's line 297 removed, at most 2 lines added inside the literal; the test and patch added; nothing else under `crates` | `git diff -U0` of bfba36c2 and dab624ee: `@@ -297 +297,2 @@`, the old literal removed and the two lines of D1's literal added; the new test file and its patch added; no other file | yes |
| D2 | only the owned files changed | `git diff --name-only` of bfba36c2 and dab624ee: `gmsh_solid.rs`, the test, its patch, this ADR; the proposal is added with this addendum and no other file | yes |
| L1 | the unedited tests pass | `gmsh_shell_solid_f1039` 8 passed, `gmsh_wedge_f1042` 3 passed, `rcfd-io --lib` 38 passed; 0 failed, 0 ignored | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored (the file's own record) | yes |
| L3 | each exit 0 | `fmt_check.py rcfd-io` exit 0; clippy `-D warnings` exit 0 (at dab624ee); `docs_site` 2 passed; the proposal check exit 0 (`F-1157: todo -> done; note + 375 characters`); `git apply --check` of the patch exit 0 | yes |

### Mutations

Each run once on a `git archive` copy of 7cbdfa47 in the scratch folder with its own fresh target folder; the guard of
`mutate.py` found the replaced text once and the mutated text after, each time; the build of the copy's tests exit 0
each (1 min 50 s, 1 min 44 s, 50 s); then the named catcher alone.

| Id | Caught by |
|---|---|
| M1 (committed as `gmsh_wedge_refusal_f1157.mutation.patch`) | T1: `t1_type13_refusal_exact_text` failed, both files not equal, two spaces at byte 106 of each text |
| M2 | T1: `t1_type13_refusal_exact_text` failed, both files not equal and not naming `read_bytes_with_prisms` |
| M3 | T2: `t2_reads_without_opt_in_unchanged` failed, both files read as `gmsh: cell 0: a prism ...` |

No process of these runs was left running.

Deviations: none from the registration. Not run: `read_file_with_prisms` itself (as registered); the whole crate's
other integration tests and the workspace suite (rule 7). No golden changed.

Actual size: done; 0; 5; 1; 100000.

Decision by the registered rule: **done**: T1, T2, D1, D2 and L1 to L3 met in their registered runs with no amendment,
clauses a1 to a3 in the reading registered above; the defaults bit-identical (T2, D1, D2, L1, L2); M1 to M3 each caught
by its named catcher. Question 1 asks the maintainer to confirm that reading; under option (b) the item would stay
partial until a follow-up changes the refusal of a prism without the opt-in.

Open questions for the maintainer: Q1 above, unchanged.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1073, 2026-12-05, done: the type-13 refusal of the opt-in prism read is one line with no run of spaces naming read_bytes_with_prisms and read_file_with_prisms, asserted exactly for 1 and 2 elements; reads without the opt-in keep rcfd-fem's prism refusal byte for byte, the diff from the base is that one literal, existing tests and baseline_hashes pass, M1 to M3 caught.

> Follow-ups: none proposed; question 1, option (b), may become an item at the maintainer's word.

The same entries are `docs/roadmap/proposals/1073-F-1157.json`.
