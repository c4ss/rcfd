# ADR 0934: F-1021 registration: the project tool counts of docs/mcp-tools.md kept equal to the golden by a test, and F-118's title without the HDF5 claim

Status: **REGISTERED 2026-11-30, written before any code of F-1021 and before any run of its checks.** Before this text
nothing of this item was written, compiled or run: the files under "What was read" were read and the counts below were
taken by a short script over the two goldens and `SESSION_ONLY`, shown in this conversation. Results go in the addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1021-mcp-doc-counts.md` ([the brief](briefs/f1021-mcp-doc-counts.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1021-mcp-doc-counts`, at the
brief's commit e2943556 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1021-mcp-doc-counts-scratch`. The item was scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`doc-counts-and-hdf5-claim`).

## The item

The acceptance of F-1021 (read from `docs/roadmap.json` by a script), unchanged:

> docs/mcp-tools.md states the number of tools --project adds and the number project mode lists as the project golden tools_list_project_f270.json and SESSION_ONLY of crates/rcfd-mcp/src/lib.rs give them (39 and 60 at d4770c33 by ADR 0932's count, recounted in the registration), and a test fails when the stated numbers and the golden differ; the item's proposal file asks the lead to retitle F-118 so that it no longer claims HDF5 .cas.h5, which crates/rcfd-io/src/fluent.rs refuses, and docs/mesh-import.md and the roadmap agree; no golden, schema or solver output changes.

Its clauses, as read here:

- **c1** `docs/mcp-tools.md` states the number of tools `--project` adds, equal to the count the project golden gives.
- **c2** it states the number project mode lists, equal to the count the project golden and `SESSION_ONLY` give.
- **c3** a test fails when the stated numbers and the golden differ.
- **c4** the proposal file asks the lead to retitle F-118 so that the title no longer claims HDF5 `.cas.h5`; the proposed
  title, `docs/mesh-import.md` and the reader agree that HDF5 is refused.
- **c5** no golden, schema or solver output changes.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0932 in full (its section "The two documentation
mismatches" gives the counts and the line of the refusal); `docs/mcp-tools.md` lines 40 to 80 (the session tools, the
sentence "the other 21 are") and 180 to 330 (the section "Project tools (`--project`)"); `docs/mesh-import.md` in full;
`crates/rcfd-mcp/src/lib.rs` lines 1 to 90 (`SESSION_ONLY` at line 41, 16 names) and lines 581 to 584 and 717
(`create_project`, listed only without a project); `crates/rcfd-io/src/fluent.rs` lines 640 to 660 (`read_bytes`, the HDF5
refusal at lines 650 to 652: "HDF5 (.cas.h5) files are not supported yet; ...") and the names `Options` (line 39, with
`Default` at line 44); the head of `crates/rcfd-mcp/tests/project_list_f270.rs` (lines 1 to 60: the project golden is
compared with the live list, so the live project list is the golden's) and of `crates/rcfd-mcp/tests/tool_list_f275.rs`
(lines 1 to 20 and the asserted counts 16 and 21 at lines 128 and 133); the roadmap entries of F-1021 and F-118 (by a
script); the registration lint of `scripts/process_report.py` (`checks_table`, `sec_r`) and the head of
`scripts/roadmap_proposals.py` (form 1); ADR 0930 for the form.

**The recount (at e2943556).** `git diff --stat d4770c33 e2943556 -- crates/rcfd-mcp/tests/golden crates/rcfd-mcp/src/lib.rs`
is empty, so the count at d4770c33 holds at the branch's base. By a script over the JSON of the goldens: the default golden
`tools_list_default.json` holds 37 tools (without `create_project`, which ADR 0731 added after that golden and which the
project golden does not hold either); the project golden `tools_list_project_f270.json` holds 76 distinct names; 39 of them
are not in the default golden (the tools `--project` adds); the 16 names of `SESSION_ONLY` are all in both goldens; the
project golden less `SESSION_ONLY` is 60 (the tools project mode lists); the default golden less `SESSION_ONLY` is 21. ADR
0932's 39 and 60 are confirmed. The page says 38 and 59 (line 204 and 205): one project tool was added after the sentence
was last written (38 + 21 = 59; 39 + 21 = 60).

## Design

1. **The page.** In `docs/mcp-tools.md`, the sentence at lines 204 and 205 says that `--project` adds 39 tools, leaves out
   the 16 session tools and `create_project`, and lists 60, and names where the numbers come from (the project golden and
   `SESSION_ONLY`, as code paths) and the test that keeps them true. Nothing else on the page changes; the sentence "the
   other 21 are" (line 72) is already true and stays.
2. **The test** `crates/rcfd-mcp/tests/doc_counts_f1021.rs` (new, header `ADR 0934`, `F-1021`). It reads the page, the two
   goldens and the proposal file with `include_str!`, and `rcfd_mcp::SESSION_ONLY`. It takes the numbers out of the page by
   fixed phrases: in the section "## Project tools (`--project`)" (to the next `## `), the integer after
   "`` `rcfd-mcp --project <dir>` adds ``" (followed by " tools"), after "leaves out " (followed by " session tools") and after
   "so it lists "; in the whole page the integer after "the other " (followed by " are."). Each phrase must occur exactly
   once, else the test fails. The expected numbers are computed, never written in the test: added = names of the project
   golden not in the default golden; listed = names of the project golden not in `SESSION_ONLY` (every name of
   `SESSION_ONLY` must be in the project golden); left out = `SESSION_ONLY.len()`; kept = names of the default golden not
   in `SESSION_ONLY`.
3. **F-118's title.** The proposed title, which only replaces the HDF5 claim:
   "Fluent case/mesh import (.cas/.msh, ASCII and binary mesh sections; HDF5 .cas.h5 refused) from public file-structure
   documentation". The proposal file's note asks the lead for it with that string in double quotes. The test holds the
   same string as a constant and checks: the proposal's `note` contains it; it contains "HDF5 .cas.h5 refused" and not
   "mesh only"; `docs/mesh-import.md` lists "HDF5 files (`.cas.h5`)" among what the reader refuses and "HDF5 `.cas.h5`"
   under "Not done"; `rcfd_io::fluent::read_bytes` of the eight-byte HDF5 signature `\x89HDF\r\n\x1a\n` with
   `Options::default()` is an error whose message contains "HDF5". `docs/mesh-import.md` already agrees and is not
   changed. The test cannot read the roadmap's title, which changes only when the lead applies the proposal (rule 9).
4. Nothing else: no library line, no golden, no schema, no existing test.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `python scripts/fmt_check.py rcfd-mcp` and `cargo clippy -p rcfd-mcp --release --all-targets
-- -D warnings` (rule 7):

1. R1 `cargo test -p rcfd-mcp --release --test doc_counts_f1021 --test project_list_f270 --test tool_list_f275 --test
   default_f1 -- --nocapture` (C1, C2, D1, C4, E1),
2. R2 `cargo test -p rcfd-mcp --release --lib` (E2),
3. R3 `cargo test -p rcfd-api --release --test baseline_hashes --test errors_catalogue_adr0730` (B1, E3; the second reads
   `docs/mcp-tools.md`),
4. R4 `git diff e2943556 --stat -- crates docs/roadmap.json docs/process/ledger.tsv docs/mesh-import.md` (G1),
5. R5 `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
   docs/roadmap/proposals/0934-F-1021.json` and `python scripts/process_report.py --check`.

Every check is pass or fail; the estimate is the expected outcome and the margin 1.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | c1 | the integer after "adds" in the project section equals the project golden's names not in the default golden (`c1_stated_added_count_equals_golden`) | equal (39 at e2943556) | the acceptance of F-1021 (c1) | equal, 39 | 1 | code verification |
| C2 | c2 | the integer after "so it lists" equals the project golden's names not in `SESSION_ONLY`, every name of which is in the golden (`c2_stated_listed_count_equals_golden_minus_session_only`) | equal (60 at e2943556) | the acceptance of F-1021 (c2) | equal, 60 | 1 | code verification |
| D1 | c1, c2 | the integer after "leaves out" equals `SESSION_ONLY.len()`, and the integer of "the other N are." equals the default golden's names not in `SESSION_ONLY` (`d1_stated_left_out_and_kept_counts_equal_session_only`) | equal (16; 21) | the acceptance of F-1021 (the numbers the page states, c3) | equal | 1 | code verification |
| C3 | c3 | the mutations MU1, MU2, MU3 and the negative control N1 below each make C1, C2 or D1 fail | each caught | the acceptance of F-1021 (c3) | each caught | 1 | code verification |
| C4 | c4 | the proposal's note holds the new title; the title says refused and not "mesh only"; `docs/mesh-import.md` lists HDF5 as refused and not done; `read_bytes` refuses the HDF5 signature naming HDF5 (`c4_f118_title_mesh_import_and_reader_agree_on_hdf5`) | all four hold | the acceptance of F-1021 (c4) | hold | 1 | code verification |
| E1 | c5 | the existing tool-list tests `project_list_f270`, `tool_list_f275`, `default_f1`, unedited | 0 failed | rule 3; the acceptance of F-1021 (c5) | 0 failed | 1 | unchanged default output |
| E2 | c5 | `rcfd-mcp --lib` | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| E3 | c5 | `errors_catalogue_adr0730` (reads `docs/mcp-tools.md`) | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| B1 | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c5 | R4 lists only `crates/rcfd-mcp/tests/doc_counts_f1021.rs` and `crates/rcfd-mcp/tests/doc_counts_f1021.mutation.patch` | as stated | rule 3; the brief's owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

## Negative controls and planned mutations

"Caught" means the named test fails on the mutant.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | `docs/mcp-tools.md`: "adds 39 tools" back to "adds 38 tools" | C1 |
| MU2 | `docs/mcp-tools.md`: "so it lists 60" to "so it lists 59" | C2 |
| MU3 | `crates/rcfd-mcp/src/lib.rs`: `SESSION_ONLY` gains `"solid_check"` (length 17) | C2, D1 |
| MU4 | `crates/rcfd-io/src/fluent.rs`: the HDF5 refusal of `read_bytes` (lines 650 to 652) removed | C4 |
| MU5 | `docs/roadmap/proposals/0934-F-1021.json`: the note's proposed title replaced by F-118's present title | C4 |
| MU6 | `docs/mesh-import.md`: ", and HDF5 files (`.cas.h5`)" removed from the refusal list | C4 |
| N1 (negative control) | `docs/mcp-tools.md` as at e2943556 (38 and 59) | C1 and C2 both |

MU1 is committed as `crates/rcfd-mcp/tests/doc_counts_f1021.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test doc_counts_f1021
c1_stated_added_count_equals_golden`. That test exists, is not ignored, and reads the line the patch changes.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored before the next, all built in the copy's `target/mutation`. For each, `doc_counts_f1021` is run once with
`--no-fail-fast -- --nocapture`; the failing tests are recorded. MU1 is applied by `git apply` of the committed patch and
its first line's command run there. A mutant that does not compile is not a run and is reported as such. Every committed
`*.mutation.patch` file of `crates/rcfd-mcp/tests/` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 110000

(Expected done: the counts were taken before this text and the reader's refusal is on main. No further registration, no
heavy run (the builds of `rcfd-mcp` and of the mutation copy are the cost), no question for the maintainer expected beyond
the title's wording, which the lead applies. Bytes to read: the reading list's 41822, ADR 0930 for the form and the parts
of the two pages, the code and the scripts named above.)

## Decision rule

- **done** for F-1021: C1, C2, D1, C3, C4 hold in the registered run with no amendment of this registration; the defaults
  are unchanged (E1, E2, E3, B1, G1); each of MU1 to MU6 and N1 is caught by a test it must be caught by; fmt and clippy
  clean.
- **partial**: otherwise, with E1, E2, E3, B1 and G1 met: a row missed (recorded with its cause and held by rule 2), a row
  met only after an amendment, a row not run, or a mutation not caught.
- **todo**: E1, E2, E3, B1 or G1 missed, or the test could not be run.

## What is not covered

- The roadmap's title of F-118 itself: it is the lead's to write (rule 9); the test checks the proposed title, the page and
  the reader, not `docs/roadmap.json`.
- The live tool list: the test counts the goldens and `SESSION_ONLY`, as the acceptance says; `project_list_f270.rs` already
  ties the live project list to the golden.
- The other numbers of `docs/mcp-tools.md` (the rows of its tables) are not counted by the test.

## Addendum 1: results (2026-11-30)

Commits: the registration alone (770932e6); the page, the test and the proposal file (c55da0aa); the committed mutation
patch alone (c5afc826). The registered run was made once at c5afc826 in the worktree (logs `r1.log` to `r5-docs.log` in the
scratch folder), after `python scripts/fmt_check.py rcfd-mcp` (clean; an earlier fmt check during writing found the new
file unformatted, `rustfmt` was applied before the code commit) and `cargo clippy -p rcfd-mcp --release --all-targets --
-D warnings` (clean). No amendment; no limit, test or golden changed.

| Check | Limit | Measured | Met |
|---|---|---|---|
| C1 added count | equal | stated 39, golden 39 | yes |
| C2 listed count | equal | stated 60, golden less `SESSION_ONLY` 60 | yes |
| D1 left out and kept | equal | 16 and 16; 21 and 21 | yes |
| C3 the test fails on drift | each of MU1, MU2, MU3, N1 caught | all four caught (below) | yes |
| C4 title, page and reader agree | all four hold | note true, title true, mesh-import true, reader true ("HDF5 (.cas.h5) files are not supported yet; ...") | yes |
| E1 `project_list_f270`, `tool_list_f275`, `default_f1` | 0 failed | 1, 8 and 2 passed | yes |
| E2 `rcfd-mcp --lib` | 0 failed | 18 passed, 1 ignored (an existing record) | yes |
| E3 `errors_catalogue_adr0730` | 0 failed | 5 passed | yes |
| B1 `baseline_hashes` | pass | 3 passed, 1 ignored (an existing record) | yes |
| G1 `git diff e2943556 --stat` | only the test and the patch | only `doc_counts_f1021.rs` and `doc_counts_f1021.mutation.patch` | yes |

Also: `docs_site` 2 passed; `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0934-F-1021.json` gave
"F-1021: todo -> done", exit 0.

**Mutations** (on a `git archive` copy of c5afc826 in the scratch folder, `target/mutation`, `git diff --stat` shown before
each, restored after each):

| Id | Caught by |
|---|---|
| MU1 (committed patch, applied with `git apply`; its `# expect-fail:` command failed with exit 101) | C1 |
| MU2 | C2 |
| MU3 | C2 and D1 |
| MU4 | C4 (the reader's message became "unexpected data outside a section at byte 0") |
| MU5 | C4 |
| MU6 | C4 |
| N1 (the page of e2943556) | C1 and C2 |

Every mutant compiled. One deviation of the mutation script, not of a check: its first pass did not apply MU4, because
the pattern's `\x89` was written into the script as one byte rather than the four characters of the source; the script
stopped before building, so no MU4 run had been made. The pattern was corrected and MU4 run once. All 176 committed
`*.mutation.patch` files of the repository (23 in `crates/rcfd-mcp/tests/`) still apply to the branch head.

**Not run:** the roadmap's own title of F-118, which changes only when the lead applies the proposal.

**Actual size:** Size (actual): done; 0; 0; 0; 115000.

**Decision by the registered rule: done.** C1, C2, D1, C3 and C4 hold in the registered run with no amendment; E1, E2, E3,
B1 and G1 hold; MU1 to MU6 and N1 are each caught by a test they had to be caught by; fmt and clippy clean.

## Open questions for the maintainer

1. **F-118's new title.** (a) "Fluent case/mesh import (.cas/.msh, ASCII and binary mesh sections; HDF5 .cas.h5 refused)
   from public file-structure documentation", which only replaces the HDF5 claim (recommended: the smallest change, and the
   test of this item holds it); (b) drop the HDF5 part of the title altogether. Taken: (a), on the maintainer's standing
   instruction of 2026-11-11 (take the recommendation); the lead writes the title.

## For the lead: roadmap entries

> Status of F-1021: done.

> ADR 0934, 2026-11-30, done: docs/mcp-tools.md now says --project adds 39 tools and lists 60, the counts of the project golden and SESSION_ONLY, and doc_counts_f1021.rs fails when they differ; the lead is asked to retitle F-118 to "Fluent case/mesh import (.cas/.msh, ASCII and binary mesh sections; HDF5 .cas.h5 refused) from public file-structure documentation", which agrees with docs/mesh-import.md and with the reader's refusal of HDF5 in crates/rcfd-io/src/fluent.rs; no golden, schema or solver output changed.

> F-118 title (the lead's edit, by this item's acceptance): "Fluent case/mesh import (.cas/.msh, ASCII and binary mesh sections; HDF5 .cas.h5 refused) from public file-structure documentation".

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question, option (a); F-118's title is now "Fluent case/mesh import (.cas/.msh, ASCII and binary mesh sections; HDF5 .cas.h5 refused) from public file-structure documentation".

Merged at cd66c1d6.
