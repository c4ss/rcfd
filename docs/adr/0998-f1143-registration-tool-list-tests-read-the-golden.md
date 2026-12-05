# ADR 0998: F-1143 registration: the project tool-list tests read the list and its counts from the golden

Status: **REGISTERED 2026-12-05, written before any code of F-1143 and before any run of its checks.** Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, under the brief
`docs/adr/briefs/f1143-tool-list-tests-from-golden.md` ([the brief](briefs/f1143-tool-list-tests-from-golden.md)), and
following `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1143-tool-list-tests-from-golden`, based on main aa4afb998 (`aa4afb9981759583fdea4e2a2332eb116c02d8c8`). Scratch folder
`E:/projects/cfd/w49i-work/f1143-tool-list-tests-from-golden-scratch`, with its own `CARGO_TARGET_DIR` (`target`, and
`target-copy` for the copy below), `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 0; 0; 160000

## The item

F-1143 (todo, deps F-1026), acceptance as `docs/roadmap.json` holds it, read with a script:

> Every limit not stated here is registered in the ADR before the run. tool_list_f275.rs, project_list_f270.rs, project_w48f.rs and project_runs_w48f.rs, and the committed doc_counts_f1021.mutation.patch, read the project tool list and its counts from the tool-list golden instead of literals, so that a new tool needs only its golden entry; each of the four tests checks the same properties as today (every tool listed, the counts, the read class, the ADDED set) derived from the golden; a tool added to the golden alone passes all four with no other edit, shown by a registered control on a copy; a tool missing from the golden or from the live list fails them, shown by mutation. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **a1** the four tests and the patch read the list and counts from the golden, a new tool needing only its
golden entry; **a2** each test checks the same properties as today, derived from the golden; **a3** a tool added to the
golden alone passes all four (control on a copy); **a4** a tool missing from the golden or from the live list fails them
(mutation); **a5** defaults keep their bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

The edits of the four existing tests and of the patch's context were approved by the maintainer on 2026-12-04 (the
answers to question 1 of [ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md) and of
[ADR 0989](0989-f1026-registration-list-features-catalogue-of-region-features.md)). No other existing test is edited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The F-1143 entry of `docs/roadmap.json`
(by a script). In `crates/rcfd-mcp/tests` at aa4afb998: `tool_list_f275.rs` (496 lines, in full), `project_list_f270.rs`
(613 lines, in full) and its patch, `project_w48f.rs` lines 1 to 200 and 700 to 757 (every line that names the tool list),
`project_runs_w48f.rs` lines 1 to 14, 85 to 112 and 318 to 366, `doc_counts_f1021.rs` (127 lines, in full) and its patch,
`common/mod.rs` lines 1 to 20; the golden `golden/tools_list_project_f270.json` (one line, 80167 bytes, parsed by a
script: 80 entries, the 37 of `golden/tools_list_default.json` first, then 43 project tools); in `crates/rcfd-mcp/src`
`lib.rs` lines 41 and 690 to 725 (`SESSION_ONLY`, `all_tools`) and `project.rs` lines 335 to 350 and 697 to 711;
`docs/mcp-tools.md` lines 202 to 411 (the section the patch edits); `scripts/push_main.py` lines 715 to 735 (how a patch
is applied: `git apply`, no fuzz, no `--unidiff-zero`) and `scripts/process_report.py` lines 485 to 575; the "Answers of
the maintainer" and amendments of ADRs 0988 and 0989; ADR 0996 in full (the newest registration, for its form). No
outside source: the work is a test refactor whose reference is the repository's own golden; no algorithm is involved.

Arithmetic beforehand, from the golden at aa4afb998: 80 entries; the 37 names of the default golden are its first 37;
80 - 37 = 43 project tools; 37 - 16 (ADR 0195 P1, the hidden session tools) = 21 kept session tools; 21 + 43 = 64 listed
under `--project`, the literal 64 of `tool_list_f275.rs` line 144, `project_runs_w48f.rs` lines 108 and 364 and the
`21 + 43` of `project_w48f.rs` line 143. The golden's project tools of class `read` are 24, the 24 names of
`project_w48f.rs` lines 92 to 121. The golden's entries after `export_view` (index 56) are 23, the `ADDED` of
`project_list_f270.rs` lines 107 to 131, in the same order.

## Where the four tests hold the current list or its count today (aa4afb998)

| File | Lines | What | Changes with a new project tool |
|---|---|---|---|
| `tool_list_f275.rs` | 53 to 103, 143 to 144, 166 | `PROJECT_TOOLS`, the 43 project tools in live order; the count 64; names equal to it | yes, all three |
| `project_list_f270.rs` | 107 to 131, 174 | `ADDED`, the 23 golden entries after `export_view`; the golden's tail equal to it | yes, both |
| `project_w48f.rs` | 92 to 124, 143 | the 24 read-class project tools; the count `21 + 43` | yes, both (the first only for a read tool) |
| `project_runs_w48f.rs` | 108, 364 | the count 64, twice | yes, both |
| `doc_counts_f1021.mutation.patch` | 9 to 14 | the hunk edits the line of `docs/mcp-tools.md` that states 43 and has the line that states 64 as context | yes (the page's counts move with the golden, by `doc_counts_f1021.rs` C1, C2) |

Every other literal of these files is a frozen record of a layer of the list (the 16 hidden session tools and the 21 kept
of ADR 0195 P1, the 37 of the default golden, the 17 tools of ADR 0135's table, the 17 read tools of C5-A, the counts 54,
44, 60 and 59 of the F-273 to F-275 layers in `project_list_f270.rs`, the mesh and reason tools) and does not move when a
project tool is added; those stay as they are.

## Design

**D1. A shared helper, `crates/rcfd-mcp/tests/project_golden/mod.rs`** (a module, not a test root; `#![allow(dead_code)]`
as `common/mod.rs`). It reads `golden/tools_list_project_f270.json` and `golden/tools_list_default.json` by `include_str!`
and gives: the golden's entries; `project_tools()`, the golden's entries whose name is not in the default golden, in the
golden's order (asserting that the default golden's names are the golden's first entries, in order, and every name is
once); `project_names()`; `read_names()`, the names of `project_tools()` whose `_meta.rcfd/access` is `read`; and
`listed_count()`, the default golden's names less the 16 hidden session tools of ADR 0195 P1 (a copy of the list in
`tool_list_f275.rs` and `project_list_f270.rs`, held in the helper) plus `project_names().len()`. Nothing in it is written
for a particular project tool.

**D2. `tool_list_f275.rs` C5-L.** The count: `live.len() == kept.len() + project_names().len()` (64 today). The list:
the live project names (after the 21 kept session tools) equal `project_names()` as a set, with no name twice. The order
of today's 43, which the golden does not record (the golden holds the tools added since 7c960bb after `export_view`, not
at their live places): `PROJECT_TOOLS` is kept, renamed `ORDER_0989` and documented as the frozen order of the 43 project
tools at aa4afb998 (ADR 0989), never edited for a new tool; the live project names with every name outside it taken out
equal it. A name outside it (a new tool) comes in the golden's relative order. For today's list these three checks are
together the same as `names == PROJECT_TOOLS`; for a new tool they need no edit. C5-H, C5-S, C5-A, C5-F, C5-I and B1 are
not changed.

**D3. `project_list_f270.rs` A2.** `ADDED` is derived: the golden's entries after `export_view` (still at index 56: the
54 entries of 7c960bb and the three view tools before it are a frozen record). `ADDED` is kept as a frozen record of
today's 23, renamed `ADDED_0989`; the derived names with every name outside it taken out equal it, so each of today's 23
stays in the golden in its order. Each derived entry is compared byte for byte with the live entry of its name and in the
live order, as today. New: before the blocks, the live names equal, as a set and in number, the golden's names less the
16 hidden ones (every tool listed, the count from the golden), with no name twice; after the comparison, each derived
entry outside `ADDED_0989` (a new tool) is taken off the live list, so the blocks below, which hold each historical tool's
neighbours, its class and its schema, see today's list whatever the new tool's place. The blocks and the counts 54, 44,
60 and 59 of the frozen layers are not changed.

**D4. `project_w48f.rs`** F2: the expected read-class set is `read_names()` (24 today) in place of the literal; the
measured set is unchanged (live read-class tools not in the list of a server without a project). F3: the count is
`listed_count()` in place of `21 + 43`. `PROJECT_TOOLS` (ADR 0135's table of 17) and everything else unchanged.
**`project_runs_w48f.rs`** F3/F11 and F13: `listed_count()` in place of 64. Their comments that list the ADRs behind 64
become one line naming the golden.

**D5. `doc_counts_f1021.mutation.patch`.** A patch is applied by `git apply` without fuzz (`scripts/push_main.py`), so a
hunk on the line that states the count breaks whenever the count moves; a patch cannot read the golden. The mutation is
moved to lines that hold no count: it inserts, in the section "Project tools (`--project`)" of `docs/mcp-tools.md` just
before "## Where to go next" (context: the last lines of the edit-hook paragraph, the blank line and that heading), a
second statement of the added count, "`rcfd-mcp --project <dir>` adds 0 tools.". C1 then fails: the page states the added
count twice (its `stated` requires the phrase once) and the second statement disagrees with the golden. The first line,
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test doc_counts_f1021 c1_stated_added_count_equals_golden`,
is unchanged. A tool added to the golden changes the page's count line and its table, not these context lines.

**D6. The committed mutation of this work (rule 16)**, `crates/rcfd-mcp/tests/tool_list_f275.mutation.patch`: in
`crates/rcfd-mcp/src/lib.rs` `all_tools`, `t.extend(project::tools());` becomes
`t.extend(project::tools().into_iter().filter(|x| x.name != "list_features"));`, a project tool missing from the live list.
First line `# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test tool_list_f275 c5l_project_list_has_no_session_only_tool`.

**D7. Choices taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation)**, rule 6: keeping
the frozen order records `ORDER_0989` and `ADDED_0989` (D2, D3), so no property checked today is dropped; the helper's
own copy of the 16 hidden names rather than `rcfd_mcp::SESSION_ONLY` (the expected count then does not come from the code
under test); D5's place of the mutation. None changes a default, a golden or the scope.

Owned files, and no other: the four test files, `doc_counts_f1021.mutation.patch`, the new
`crates/rcfd-mcp/tests/project_golden/mod.rs`, the new `crates/rcfd-mcp/tests/tool_list_f275.mutation.patch`, this ADR
and `docs/roadmap/proposals/0998-F-1143.json`. No golden, no `src` file, no hash table, `docs/roadmap.json` or ledger.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1 | At the code commit, every place of the table "Where the four tests hold" reads the helper (D1 to D4) or is moved as D5; over the four files, `git grep -n -F` with each of `PROJECT_TOOLS: [&str; 43]`, `const ADDED: [`, `21 + 43` and `len(), 64)`, and `git grep -n -x -F` with the line of eight spaces and `64`, find no line | 0 lines | acceptance a1 | 0 | 1 | code verification |
| R1 | a2 | `cargo test -p rcfd-mcp --release --no-fail-fast --test tool_list_f275 --test project_list_f270 --test project_w48f --test project_runs_w48f --test doc_counts_f1021`, at the code commit, after `cargo build --release -p rcfd-cli -p rcfd-runner` | 0 failed, 0 newly ignored (ignored as at aa4afb998) | acceptance a2; rule 2 | 0 failed | 1 | code verification |
| K1 | a3 | On a copy (below): the descriptor of a new read tool `control_probe` (no argument) right after `build_mesh` in `project.rs` and its live entry inserted in the golden right after `build_mesh`'s entry, nothing else changed; the four tests as R1's command without `doc_counts_f1021` | 0 failed | acceptance a3 | 0 failed | 1 | code verification |
| K2 | a1 | On K1's copy with the counts of `docs/mcp-tools.md` moved to 44 and 65: `doc_counts_f1021` passes; `git apply --check` of `doc_counts_f1021.mutation.patch` less its first line passes; applied, `doc_counts_f1021 c1_stated_added_count_equals_golden` fails; removed with `git apply -R` | passes; applies; fails; removed | acceptance a1 | as stated | 1 | code verification |
| M1 | a4 | Mutation on a copy: the golden's `list_features` entry removed; the four tests | each of the four files has a failing test | acceptance a4 | each fails | 1 | code verification |
| M2 | a4 | Mutation on a copy: D6's patch (`list_features` missing from the live list); the four tests | each of the four files has a failing test | acceptance a4; rule 16 | each fails | 1 | code verification |
| M3 | a4 | Mutation on a copy: a golden entry `golden_only_probe` (a copy of `list_features`'s with that name) right after `list_features`'s, not live; the four tests | each of the four files has a failing test | acceptance a4 | each fails | 1 | code verification |
| M4 | a2 | Mutation on a copy: `list_features` `Access::Read` made `Access::WriteFiles` in `project.rs`; the four tests | `project_w48f` `f2_tool_names_are_valid_plugin_tool_names` fails, and `project_list_f270` fails | acceptance a2 (the read class) | both fail | 1 | code verification |
| M5 | a2 | Mutation on a copy: in `all_tools`, after the project tools are added, `case_facts` and `refine_case_mesh` swapped; the four tests | `tool_list_f275` `c5l_project_list_has_no_session_only_tool` fails, and `project_list_f270` fails | acceptance a2 (the order kept by D2, D3) | both fail | 1 | code verification |
| MD | a1 | On a copy at the code commit: `doc_counts_f1021.mutation.patch` applied; `doc_counts_f1021 c1_stated_added_count_equals_golden` | applies; fails | rule 16; ADR 0934's patch | fails | 1 | code verification |
| DE | a5 | `cargo test -p rcfd-api --release --test baseline_hashes --test case_hashes_w48u --test w48v_case_hashes`; `cargo test -p rcfd-mcp --release --lib` | 0 failed; ignored as at aa4afb998 | acceptance a5; rule 3 | 0 failed | 1 | unchanged default output |
| N1 | a5 | `git diff --stat aa4afb998 H`, H the head after the results commit, names only the owned files; `git diff aa4afb998 H -- crates/rcfd-mcp/tests/golden crates/rcfd-api/tests docs/roadmap.json docs/process/ledger.tsv crates/rcfd-mcp/src` is empty | owned files only; empty | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

**Mutations' reach and catchers, named before any run.** M1: the golden is read by D1's helper, so `project_names()`
and `listed_count()` lose `list_features` while the live list keeps it: `tool_list_f275` C5-L (count and set),
`project_list_f270` A2 (the frozen `ADDED_0989` no longer in the derived tail, and the set check), `project_w48f` F2 (the
read set) and F3 (count), `project_runs_w48f` F3/F11 and F13 (count). M2: the live list loses `list_features` with
`--project` (in-process and binary): the same tests by count and set; in A2 the golden tail's `list_features` "is not
listed". M3: a golden entry no server lists: the same tests by count and set; A2 by "is not listed"; F2 by the read set.
M4: the class of one live tool: F2's read set, and A2's byte comparison of the entry with the golden; C5-L does not read
project classes. M5: two of today's tools out of their order: C5-L's frozen order, and A2's block of ADR 0737
(`case_facts` right after `set_runner_config`). MD: c1 by the second statement (D5). K1 is the positive control: the new
tool is placed between two of today's tools that A2's blocks hold as neighbours (`list_features` right after
`build_mesh`), so it also shows D3's taking-off.

**The copy.** `git archive` of the code commit extracted to `<scratch>/copy` (outside the worktree; the copy is not a git
repository; `git apply` works on it as on a tree), its own `CARGO_TARGET_DIR` `<scratch>/target-copy`, first
`cargo build --release -p rcfd-cli -p rcfd-runner` there. Each of K1, M1 to M5 and MD is made once from the copy as
extracted (golden and source files restored from the archive between them, patches removed with `git apply -R`) and runs
`cargo test -p rcfd-mcp --release --no-fail-fast --test tool_list_f275 --test project_list_f270 --test project_w48f
--test project_runs_w48f` (MD and K2: the `doc_counts_f1021` commands of their rows). The committed patches' commands
name `--target-dir target/mutation`; on the copy the same commands run with the copy's target folder instead (the
folder is the only difference). The golden entries of K1 and M3 are spliced into the golden's text by a script in the
scratch folder (K1's entry is the live entry of `control_probe` from the copy's `rcfd-mcp --project` `tools/list`).

**The run, in order, each once.** At the code commit, in the worktree: `cargo build --release -p rcfd-cli -p
rcfd-runner`; R1; DE; `cargo fmt -p rcfd-mcp --check`; `cargo clippy -p rcfd-mcp --all-targets -- -D warnings`; S1.
Then on the copy: MD, M1, M2, M3, M4, M5, K1, K2. Then the results commit (Addendum 1 and the proposal file), and
after it N1, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start
1144 docs/roadmap/proposals/0998-F-1143.json` and `python scripts/process_report.py --check`.

**Defaults (rule 3).** No `src` file, golden, hash table or `baseline_hashes.rs` is edited; only tests, a test helper,
two patch files, this ADR and the proposal. DE and N1 hold that.

## Decision rule

Done for F-1143 if S1, R1, K1, K2, M1 to M5, MD, DE and N1 each meet their limit in their one run with no amendment
(every mutation caught by its registered catchers, the defaults bit-identical); partial otherwise.

## Not covered

A new **session** tool (one of the default golden) still needs the edits of ADR 0195 P1's lists; the item is about the
project tool list. The other tests that read the project golden or hold a tool's neighbours (`golden_every_tool_f1001.rs`,
`build_mesh_f1088.rs`, `define_region_f1027.rs`, `inspect_mesh_f1023.rs`, `inspect_mesh_list_f1023.rs`,
`canvas_view_f976.rs`, `list_features_f1026.rs` and others) are not edited and are not run on the control copy; the
acceptance names the four. The page's counts in `docs/mcp-tools.md` still move with a new tool (that is
`doc_counts_f1021.rs`'s purpose); D5 only makes the patch independent of them.

## Amendment 1 (2026-12-05): S1's second command, written after its registered run and before its corrected run

S1 ran once at the code commit 8a976cf1d. Its first command (`git grep -n -F` with the four strings over the four files)
found no line. Its second command, `git grep -n -x -F` with the line of eight spaces and `64`, did not run: `git grep` has
no switch `-x` ("error: unknown switch `x'", exit 129). The defect is in the command as registered, not in the files.

**S1a**, the corrected second part, registered here before it is made: `git grep -n -E "^        64$" 8a976cf1d --` the
four files (the same line, anchored, eight spaces then `64`), once. Limit: no line, source and kind as S1's. S1 stands as
not run in its second part. By the decision rule, an amendment makes the item partial whatever S1a gives; every other row
is run as registered.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: ef2e107e6 the
registration, alone; 8a976cf1d the code (the four tests, `project_golden/mod.rs`, `doc_counts_f1021.mutation.patch`,
`tool_list_f275.mutation.patch`); 7831ab07b amendment 1, before S1a. Every check below ran once, at 8a976cf1d (the
worktree) or on the `git archive` copy of 8a976cf1d, after `cargo build --release -p rcfd-cli -p rcfd-runner`.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| S1 | 0 lines | first command: no line (exit 1); second command not run (`git grep` has no `-x`, exit 129) | not run in part (amendment 1) | code verification |
| S1a | 0 lines | no line (exit 1); the same pattern at aa4afb998 finds `project_runs_w48f.rs:364` | met | code verification |
| R1 | 0 failed, 0 newly ignored | `doc_counts_f1021` 4, `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed; 0 failed, 0 ignored | met | code verification |
| K1 | 0 failed | `control_probe` after `build_mesh` in `project.rs`, its live entry (347 bytes) after `build_mesh`'s in the golden (80167 to 80514 bytes, 81 entries): `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed, 0 failed | met | code verification |
| K2 | passes; applies; fails; removed | page counts 44 and 65: `doc_counts_f1021` 4 passed; the patch applies (`--check`); applied, c1 fails ("the phrase ... adds  occurs once"); removed | met | code verification |
| M1 | each of the four files fails | golden without `list_features` (79 entries): A2 (live 64 against 63), F3/F11 and F13 (64 against 63), F2 (read set) and F3 (count), C5-L (count) | met (caught by all four) | code verification |
| M2 | each of the four files fails | D6's patch: A2 (63 against 64), F3/F11 and F13, F2 and F3, C5-L (63 against 64) | met (caught by all four) | code verification |
| M3 | each of the four files fails | `golden_only_probe` in the golden: A2, F3/F11 and F13, F2 and F3, C5-L | met (caught by all four) | code verification |
| M4 | F2 fails, A2 fails | F2 (read set without `list_features`); A2 ("list_features differs from the golden"); C5-L and `project_runs_w48f` pass | met | code verification |
| M5 | C5-L fails, A2 fails | C5-L (`ORDER_0989` subsequence); A2 ("refine_case_mesh out of the live order", the live-order check of the golden's tail, before the ADR 0737 block named beforehand); F2, F3, `project_runs_w48f` pass | met | code verification |
| MD | applies; fails | applied; c1 fails at `doc_counts_f1021.rs:39` ("occurs once"); removed | met | code verification |
| DE | 0 failed; ignored as at aa4afb998 | `baseline_hashes` 3 passed, 1 ignored; `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, 1 ignored; `rcfd-mcp --lib` 18 passed, 1 ignored (the counts ADR 0988 records for main) | met | unchanged default output |

`cargo fmt -p rcfd-mcp --check`: clean. `cargo clippy -p rcfd-mcp --all-targets -- -D warnings`: no warning. N1,
`docs_site`, the proposal check and `process_report.py --check` run after this commit and are in the report to the lead.

Deviations: amendment 1 (S1's second command). M5's catcher in A2 is an earlier assertion of the same test than the one
named; the limit names the test, and it failed. The copy ran the committed patches' commands with the copy's target
folder, as registered. Not run: nothing registered was left out.

Size (agent), actual: partial; 1; 0; 1; 200000

### Decision

By the registered rule: **partial**. Every clause held in its run (a1 by S1a, K2 and MD; a2 by R1, M4 and M5; a3 by
K1; a4 by M1 to M3, each caught by all four test files; a5 by DE), but amendment 1 corrected S1's second command, and the
rule gives done only with no amendment.

## Open questions for the maintainer

1. **The amendment for a command that could not run.** Options: (a) an unamended re-run under F-1143 (rule 13), every
   check again with S1a's command from the start; (b) the lead takes this run as it stands. Recommendation: (a), as the
   rules give it; it needs no code change and two builds.

### For the lead: roadmap entries

> Status of F-1143: partial.

> ADR 0998, 2026-12-05, partial: tool_list_f275, project_list_f270, project_w48f and project_runs_w48f read the project tool list, its read class and its counts from the tool-list golden (frozen order records kept), and doc_counts_f1021's patch sits on count-free lines; a new tool with only its golden entry passed all four on a copy, and 6 of 6 mutations were caught; partial for one amendment (a grep command that could not run).

> Gap of F-1143: Every clause held in ADR 0998's runs and 6 of 6 mutations were caught, but amendment 1 replaced S1's second command (git grep has no -x) before its run. An unamended re-run under F-1143 (rule 13), with that command corrected from the start, closes it; no code change.
