# ADR 1145: F-1198 registration: the process report reads a registration's table of checks (pipes in code spans, abbreviated kinds, kinds given by an amendment)

Status: REGISTERED 2026-12-16, written before any code of F-1198 and before any run of its checks.

Brief: `docs/adr/briefs/f1198-registration-table-reading.md`. Rules: `docs/process/agent-rules.md`, version 6. Model:
Claude Opus 5.5 (`claude-opus-5-5`). Branch `f1198-registration-table-reading`, base B = 673dc8b5c (the brief's commit;
it contains main c7260ba40). Scratch folder: `E:/projects/cfd/w49i-work/f1198-registration-table-reading-scratch` (S).

The item is the whole of F-1198. Its acceptance, in clauses: (c1) a row of a table of checks with a `|` inside a code
span, escaped or not, is read as the cells written; (c2) a kind is read by the abbreviations registered beforehand as
well as by its full name; (c3) an amendment in the same file gives the kind of a row of a table that has a column
"kind", the later statement winning; (c4) shown by script tests on rows copied from the ADRs named in ADR 1144;
(c5) a committed mutation; (c6) the count of failures of `process_report.py --check` on each waiting branch, before and
after, row by row; (c7) a row that is a check and has none of the four kinds of rule 14 still fails (a negative
control on a real row); (c8) on main the report's result is unchanged file for file; (c9) no line of
`docs/process/exceptions/registration-kind.txt` is removed, and none is added for a row the fix reads.

## What was read

- AGENTS.md, the rules (version 6) and the brief, in full; ADR 1144 in full (its last two sections name the three
  faults); the entry of F-1198 in `docs/roadmap.json` (read by a script); `scripts/process_report.py` in full (the
  table reading is `checks_table`, `kinds_table` and `sec_r`, lines 487 to 572 at B); `scripts/test_process_report.py`
  (its class `NewRules`, lines 281 to 336, pins the present reading: a qualified kind, an exception row, and the
  `| Id | Kind |` table for a table without the column; none of these changes under the design below);
  `docs/process/exceptions/registration-kind.txt` (23 lines, its dated reasons).
- CommonMark spec 0.31.2 (spec.commonmark.org/0.31.2), section 6.1 "Code spans", fetched and read: "A backtick string
  is a string of one or more backtick characters that is neither preceded nor followed by a backtick"; "A code span
  begins with a backtick string and ends with a backtick string of equal length"; "When a backtick string is not
  closed by a matching backtick string, we just have literal backticks"; "backslash escapes do not work in code spans".
- GitHub Flavored Markdown spec, version 0.29-gfm (2019-04-06), section 4.10 "Tables (extension)", example 200,
  fetched and read: "Include a pipe in a cell's content by escaping it, including inside other inline spans". So GFM
  itself splits a cell at an unescaped `|` inside a code span; the acceptance asks the report to read the cells as the
  author wrote them, which is a deliberate departure from GFM's rendering (see "Not covered").

### The failing rows of the waiting branches (before any code)

Each branch was copied by `git archive <commit>` into S/br/<name> (a git repository of its own made there, since
section k calls `git ls-files`), and B's `process_report.py --check --root <copy>` was run. Commits read: f125
3e7599529, f126-mixing-plane-compressible 43318a176, f126-mrf-bladed-passage 79148c21e, f971 2569fca59,
f1073-solid-speed-history c105e5eb9 (its agent may still commit; this commit is the one counted), f1186 0341661e7,
f1191 b83d909b3; main = B. Rows of section r that fail, with the report's reason and the reason found:

| Branch, ADR | Rows (r failures) | The report says | Reason found | Reading meant to read it |
|---|---|---|---|---|
| f125, 1110 | N1, N2 (2) | kind "negative control" | the table has a column kind; amendment's `Id, Kind` table gives "validation" | c3 |
| f126 mixing plane, 1108 | C2, C4, R1, D1 (4) | kinds "1e-14", "`>= 0`; ...", "1e-15", "1e-14" | unescaped bars `abs` in code spans (`\|u\|`, `\|Delta\|`, `\|h0\|`) | c1 |
| f126 MRF, 1107 | A3, A4, N1, R1 (4) | kinds "uz - 1", "S_f", "about 1e-4 ...", "S" | unescaped bars in code spans | c1 |
| f971, 1119 | V1 to V4, V5 to V8, P1 to P8 (3) | kinds "2.5e-4 ...", "2.5e-4", "5e-5" | unescaped bars in code spans | c1 |
| f1073, 1121 | A1, B1, C1, D1, G1, G2 (6) | kinds a number or a backtick | unescaped bars in code spans; the kind is then CV | c1 and c2 |
| f1073, 1121 | E1, U1, U2 (3) | kinds "CV", "UD" | abbreviations, listed in the ADR ("Kinds: UD ..., CV ..., SV ...") | c2 |
| f1186, 1134 | G12 (1) | kind "all" | escaped `\|` in a code span | c1 |
| f1191, 1143 | A1 to D3 (22) | kinds "CV", "UD" | abbreviations, listed in the ADR ("Kinds (rule 14): CV ..., UD ..."); amendment 1's `Id, Kind` table too | c2 (and c3) |

In all 45 rows (2 + 4 + 4 + 3 + 9 + 1 + 22), the matching ADR records the row's kind as one of the four, so every
one of them is meant to be read; none of them is a row that must still fail. The rows that must still fail are
the negative controls of N1 below (real rows from main that are checks without a kind) and any row whose kind is an
unknown abbreviation. Generated-page failures, counted apart and not this work's: f125 2, f126 mixing plane 1,
f126 MRF 1, f971 2, f1073 1, f1186 1, f1191 1 (`docs/adr/index.md`, and `docs/reference-data.md` on f125 and f971).
Main (B): 0 failures.

### Main beforehand (a reading probe in S/probe, not library code)

At B, 337 registrations cite the rules; 15 table rows of them have a `|` inside a code span or an escaped `\|`. Of
those in a table of checks, five are exception rows today (0767 T3, 0806 DG3, 0816 R1, 0909 NA, 0943 A1); the fix
reads them, and they stay passed over by their exception lines, so no failure changes. Read with their true cells,
three of them then show a margin above 3 in the reported list (0806 DG3 1e4, 0909 NA 13.9, 0943 A1 100), whose
count at B is 1002; it is printed but not a failure. ADR 0983's `Id, Kind` table names single ids (LPT, FB0, ...)
and not its rows' keys ("LPT, BFT, ..."), so those rows keep their own cells and their exception lines. ADR 0749 has
the one `Id, Kind` table for a table without the column; it comes after its table of checks.

## Design

All in `scripts/process_report.py`; opt-in in the sense of rule 3 does not apply (no case, mesh or default output);
what must keep its bits is main's report (M1, M2).

1. **Cells.** One function `cells(line)` splits a table line at each `|` that is neither inside a code span nor
   preceded by a backslash, and drops the empty cell before the first and after the last border; each cell is
   stripped. A code span is found by CommonMark 0.31.2 section 6.1: a backtick string opens a span only if a later
   backtick string of the same length closes it; an unmatched one is literal and opens nothing (so a lone backtick
   cannot swallow the rest of a row). Inside a span a `|` is a character whether or not a backslash precedes it
   (c1: "escaped or not"); outside a span `\|` is a character too (GFM 0.29 example 200). The cell text is kept as
   written. `checks_table` and `kinds_table` use `cells` for headers and rows alike.
2. **Abbreviations.** A closed list, registered here, from the legends the waiting registrations wrote before their
   tables (ADR 1121: "UD unchanged default output, CV code verification, SV solution verification"; ADR 1143: "CV
   code verification, UD unchanged default output"): `UD` unchanged default output, `CV` code verification, `SV`
   solution verification, matched case-insensitively as the whole kind or as its first word before a qualifier in
   round or square brackets, as a full name may be qualified today. No other abbreviation is read; no abbreviation
   is given for validation (none was written). An unknown abbreviation fails as before.
3. **Amendments.** `kinds_table` reads every table whose header is exactly `| Id | Kind |` (any case) below the
   header of the table of checks, in file order, into one map; a later row of the same id replaces an earlier one
   (c3, "the later statement winning"). For a table of checks without the column "kind" this map gives the kind of
   each row as today (a row it does not name fails as a row without a kind). For a table with the column, the map's
   kind replaces the row's own cell where the map names the row's first cell; elsewhere the row's cell stands. Other
   forms of an amendment (a restated table, ADR 1108's `Id, Check, Limit, Kind`) are not read.
4. The test of a kind is unchanged: one of the four, alone or with a qualifier in brackets; the exceptions file is
   read as today and not edited (c9).

## Checks (rule 14)

New tests in a new file `scripts/test_process_report_f1198.py` (header names ADR 1145, F-1198); the existing test files
are not edited. Rows copied verbatim from the ADRs named. "Exact" limits have the acceptance of F-1198 as source.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1, c4 | `test_t1_pipes_in_code_spans_are_read_as_the_cells_written`: a registration under the rules holding the header of each source table and the rows 1108 C2, C4, R1, D1; 1107 A3, A4, N1, R1; 1119 V1 to V4, V5 to V8, P1 to P8; 1121 A1, G2 (the last read with c2): each row has as many cells as its header and its kind cell equals the written kind; `sec_r` gives no failure | all cells as written; 0 failures | F-1198 acceptance ("as the cells written") | 0 failures | exact | code verification |
| T2 | c1, c4 | `test_t2_an_escaped_pipe_in_a_code_span_is_read`: ADR 1134's G12 under its header: 8 cells, kind "code verification", 0 failures | as stated | F-1198 acceptance ("escaped or not") | as stated | exact | code verification |
| T3 | c2, c4 | `test_t3_registered_abbreviations_are_read_and_an_unknown_one_fails`: rows 1143 A1 (CV), B1 (UD) and 1121 E1 (CV), U1 (UD), and the same row with `SV` and with `CV (negative control)`: 0 failures; the row with kind `VV`, and with `CVX`: 1 failure each, naming the kind | 0; 1 and 1 | F-1198 acceptance; the brief ("an unknown abbreviation still fails") | as stated | exact | code verification |
| T4 | c3, c4 | `test_t4_an_amendment_gives_the_kind_of_a_table_with_the_column_the_later_winning`: ADR 1110's header and rows N1, N2 (kind "negative control"): 2 failures; with its amendment table (N1, N2 validation): 0; with a second, later table giving N1 "a check": 1 failure naming N1; with a third, later still, giving N1 "validation": 0; an `Id, Kind` table placed above the table of checks is not read (2 failures) | 2, 0, 1, 0, 2 | F-1198 acceptance ("the later statement winning") | as stated | exact | code verification |
| T5 | c1 | `test_t5_a_backtick_without_its_closer_is_literal`: a row whose check cell holds one lone backtick and a bar outside any span: split there, cell count of the header, kind read | as stated | CommonMark 0.31.2 section 6.1 ("we just have literal backticks") | as stated | exact | code verification |
| N1 | c7 | `test_n1_real_rows_that_are_checks_without_a_kind_still_fail`: the rows 0741 "12" (kind "reading, no run") and 0851 R11 (empty kind) under their headers, without an exception line: 1 failure each; ADR 0983's row "FB0, FBP, GP" (kind "code and solution verification") with its amendment table that names FB0, FBP and GP singly: 1 failure | 1, 1, 1 | F-1198 acceptance ("still fails (a negative control on a real row)") | as stated | exact | code verification |
| B1 | c6 | the head's `process_report.py --check --root` on each of the seven branch copies of "What was read": every one of the 45 listed rows absent from the failures; no failure line that is not in the copy's failures at B; generated-page failures as at B (counted apart) | 45 read, 0 new, generated equal | F-1198 acceptance (count before and after, row by row) | 0 remaining | exact | code verification |
| M1 | c8 | `process_report.py --check --root S/br/main` (the tree of B), B's script against the head's: the outputs equal byte for byte | equal | F-1198 acceptance ("unchanged file for file") | equal (0 failures) | exact | unchanged default output |
| M2 | c8 | the default report (no flags) of the same tree, B's script against the head's: the only differing line is section r's "limits with a margin above 3 (reported): 1002", which becomes 1005 (0806 DG3, 0909 NA, 0943 A1, see "Main beforehand") | that one line, 1002 to 1005 | the probe above; F-1198 acceptance | as stated | exact | unchanged default output |
| X1 | c9 | `git diff --stat 673dc8b5c <head> -- docs/process/exceptions/` | empty | F-1198 acceptance | empty | exact | unchanged default output |
| S1 | c4 | `python -m unittest discover -s scripts -p "test_*.py"` at the head against the same at B (run once each): the new file's tests all ok; no failing or erroring test at the head that does not fail or error at B | as stated | rule 2 (existing tests unchanged and passing); the brief | as stated | exact | unchanged default output |
| P1 | rules 7, 9 | `python scripts/process_report.py --check` in the worktree | only generated files not current | rule 7 | `docs/adr/index.md` only | exact | code verification |
| P2 | rule 9 | `python scripts/roadmap_proposals.py check --start 1199 docs/roadmap/proposals/1145-F-1198.json` | exit 0 | rule 9; the brief | exit 0 | exact | code verification |
| D1 | rule 3 | `git diff --name-status 673dc8b5c <head>`: only `scripts/process_report.py` (M), `scripts/test_process_report_f1198.py`, its mutation patch, this ADR and `docs/roadmap/proposals/1145-F-1198.json` (A) | as stated | rule 3; the brief's owned files | as stated | exact | unchanged default output |
| L1 | brief | every relative markdown link of this ADR resolves to a file (a script in S) | 0 broken | the brief ("check the links by a script locally") | 0 | exact | code verification |

No limit here needs a timing or an ignored test. No Rust is changed, so `baseline_hashes`, goldens and hash tables
cannot move (D1 shows it); fmt and clippy have no crate to run on.

## Negative controls and mutations (rule 16)

Negative controls: N1 (real rows), the unknown abbreviations of T3, the first and third states of T4. Mutations, each
on a copy of the head's `process_report.py` in S, against `python scripts/test_process_report_f1198.py`:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed) | `cells` splits at every unescaped `\|`, code spans ignored | T1 |
| MU2 | an escaped `\|` splits like a bare one | T2 |
| MU3 | the abbreviation map removed | T3 |
| MU4 | any word of two capital letters read as code verification | T3 (VV) |
| MU5 | the amendment's kinds not applied to a table with the column (the reading of B) | T4 |
| MU6 | the first statement of an id wins | T4 |
| MU7 | an unmatched backtick opens a span to the end of the line | T5 |

MU1 is committed as `scripts/test_process_report_f1198.mutation.patch`, first line
`# expect-fail: python scripts/test_process_report_f1198.py`.

## The registered run

No Rust, so a full gate run is registered as not needed (the brief, "What the lead decided"; its Task step 4 on a
GitHub gate does not apply to this work, as the lead's goal line for it states). The run is S1, P1, P2 and B1, M1, M2,
X1, D1, L1, made once each on the final head.

## Size

Size (agent): done; 0; 0; 1; 150000

## Decision rule

Done for F-1198 if every row above holds in the registered run with no amendment, main's report is as M1 and M2
register, and each mutation is caught; partial otherwise.

## Not covered

- GitHub's rendering: by GFM 0.29 section 4.10 an unescaped `|` in a code span still splits the rendered cell; the
  pages of ADRs 1107, 1108, 1119 and 1121 render with moved cells. The report reads the cells as written; the pages
  are not changed (ADRs are append-only).
- Amendments in other forms than an `| Id | Kind |` table are not read. Abbreviations other than UD, CV, SV are not
  read.
- Exception lines that the fix makes unnecessary (0767 T3, 0806 DG3, 0816 R1, 0909 NA, 0943 A1) are not removed:
  c9 forbids it here, and the report does not list stale lines of this file.

## Open questions for the maintainer

1. The five exception lines above are no longer needed once this is merged. (a) The lead removes them in a later
   commit on main; (b) keep them as history. Recommended: (a), since the exceptions files only shrink; it is a lead
   edit, not this work's.

## Addendum 1: results (2026-12-16)

Commits after the registration (17d9ef1f1): d167e74d4 the code and the tests, 5944ac558 the committed mutation, and
the commit of this addendum with the proposal file. No amendment was made. The scripts of the run are those of
5944ac558; later commits change only `docs/`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | all cells as written; 0 failures | 1108 (4 rows), 1107 (4), 1119 (3), 1121 A1 and G2: cell counts equal the headers', kinds as written, 0 failures | met |
| T2 | 8 cells, code verification, 0 failures | as stated | met |
| T3 | 0; VV 1; CVX 1 | 0 for 1143 A1, B1, 1121 E1, U1, SV, `CV (negative control)`, cv; VV 1 failure; CVX 1 failure | met |
| T4 | 2, 0, 1, 0, 2 | 2, 0, 1 (N1), 0, 2 | met |
| T5 | as stated | lone backtick literal, cells and kind read | met |
| N1 | 1, 1, 1 | 0741 "12" 1 failure, 0851 R11 1 failure, 0983 "FB0, FBP, GP" 1 failure | met |
| B1 | 45 read, 0 new, generated equal | rows of section r before and after: f125 2 to 0, f126 mixing plane 4 to 0, f126 MRF 4 to 0, f971 3 to 0, f1073 (c105e5eb9) 9 to 0, f1186 1 to 0, f1191 22 to 0; 0 new failure lines; generated-page failures 2, 1, 1, 2, 1, 1, 1 before and after | met |
| M1 | equal | `--check` on the tree of B, B's script and the head's: byte-identical ("0 failure(s)") | met |
| M2 | that one line, 1002 to 1005 | the one differing line is "limits with a margin above 3 (reported)": 1002 to 1005 | met |
| X1 | empty | empty | met |
| S1 | new tests ok; nothing failing at head that passes at B | B: 402 tests, OK (5 skipped); head: 408 tests, OK (5 skipped) | met |
| P1 | only generated files not current | 1 failure: `docs/adr/index.md` not current (generated, left to the lead, rule 9) | met |
| P2 | exit 0 | exit 0 ("F-1198: todo -> partial; gap set") | met |
| D1 | the five owned files | A this ADR, A the proposal, M `scripts/process_report.py`, A the test file, A its patch | met |
| L1 | 0 broken | the ADR has no relative link; 0 broken | met |

Mutations, each on a copy of `scripts/` in S against `python scripts/test_process_report_f1198.py`:

| Id | Caught by |
|---|---|
| MU1 (committed) | T1; the committed patch applied to 5944ac558's tree: the test file exits 1; reversed, OK |
| MU2 | **not caught** |
| MU3 | T1 and T3 |
| MU4 | T3 |
| MU5 | T4 |
| MU6 | T4 |
| MU7 | T5 |

MU2's diagnosis: it was applied as the removal of the escape rule outside code spans. The only escaped bar in the
tests (ADR 1134's G12) lies inside a code span, which the span rule reads whether or not the bar is escaped, so no
test covers the escape rule outside a span. For information only, not a registered row: a variant that makes every
escaped bar split, inside spans too (MU2b), is caught by T2. The miss stands.

Deviations: none in a limit or a test. Two slips while making the committed patch, neither in a result: a first patch
was made before the code was committed (it held the whole change) and was deleted before any commit; making it, a
`git checkout` restored the base's `process_report.py` in the working tree, and the code was put back from its copy in
S before the commit d167e74d4 (the tests above ran on that commit's code).

Not run: a full gate (registered as not needed, no Rust); `docs_site`, fmt and clippy (no crate touched; the brief
runs no cargo for this work, and L1 stands for the link check).

Size (actual): partial; 0; 0; 1; about 170000 bytes read.

Decision by the registered rule: **partial**. Every row holds with no amendment and main's report is as M1 and M2
registered, but mutation MU2 is caught by no test. What F-1198 lacks: a test whose row holds an escaped `\|` outside a
code span, so that MU2 is caught.

## Open questions for the maintainer

1. The five exception lines the fix makes unnecessary (0767 T3, 0806 DG3, 0816 R1, 0909 NA, 0943 A1): (a) the lead
   removes them on main after the merge; (b) keep them. Recommended: (a); the exceptions files only shrink, and
   acceptance clause c9 forbids this work to remove them.
2. MU2: (a) a registration under F-1198 (rule 13) adds one test with an escaped bar outside a code span and runs MU2
   against it; (b) accept the miss as recorded. Recommended: (a), one test row, no code change expected.

## For the lead: roadmap entries

> Status: partial.

> Note entry: ADR 1145, 2026-12-16, partial: scripts/process_report.py reads a `|` inside a code span (escaped or not) as part of its cell, the kinds UD, CV, SV as abbreviations, and kinds given by later `| Id | Kind |` tables also for a table with a kind column, the later winning; the 45 failing rows of the seven waiting branches fall to 0 with no new failure, main's check output is byte-identical, real rows without a kind still fail; partial because mutation MU2 (an escaped bar outside a code span) is caught by no test.

> Gap: Missing: a test that catches mutation MU2 of ADR 1145: an escaped `\|` outside a code span read as a cell border. The reading is in the code; no registered test row has an escaped bar outside a code span, so a fault there would pass the tests.

The same entries are in `docs/roadmap/proposals/1145-F-1198.json`; no follow-up item is proposed (question 2 (a) is a
registration under F-1198 by rule 13).

## Registration 2 (F-1198, rule 13): a test for an escaped bar outside a code span (2026-12-16)

REGISTERED 2026-12-16, written before the test it registers and before its run. The lead's answer of 2026-12-16 to
question 2 of addendum 1 takes option (a): add the test now, on this branch, as a further registration under F-1198.
No code change. If the test shows the code wrong, the work stops and reports. MU2 as it came out in addendum 1 stays
recorded there as a miss. Head before this registration: e04a6975c.

What was searched: every table line of `docs/adr` at e04a6975c with a `\|` left once the code spans are removed (a
script in S, using `cells` and `CODE_SPAN` of the head). It found 37 lines in 15 ADRs. 20 of them are in a table with a
"limit" column. None is in a registration under the rules, and none is in a table with a "kind" column. The row taken
is real: ADR 0176 (`docs/adr/0176-job49m-fan01-blade-passage-as-a-3d-example-project.md`, last changed in 419bb04ed),
table header at line 118 (Id, Check, Limit, Control), row P4 at line 126, copied verbatim. Its limit cell holds six
escaped bars, all outside any code span.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T6 | c1 | `test_t6_an_escaped_pipe_outside_a_code_span_is_read` in `scripts/test_process_report_f1198.py`: `checks_table` of ADR 0176's header and row P4 gives the header (id, check, limit, control) and the one row of four cells: "P4"; "G4: mass balance"; the limit cell exactly as written, its six backslashes kept; and an empty fourth cell | those cells, exactly | F-1198 acceptance ("as the cells written"); GFM 0.29 section 4.10, example 200 | as stated | exact | code verification |
| T6M | c5 | MU2 of addendum 1 (the same edit: the escape replacement removed from `cells`), applied to a copy of `scripts/` in S, run once against the test file | T6 fails | rule 16 | caught | exact | code verification |
| T6S | rule 7 | `python -m unittest discover -s scripts -p "test_*.py"`, `python scripts/process_report.py --check`, `python scripts/roadmap_proposals.py check --start 1199 docs/roadmap/proposals/1145-F-1198.json` on the final head | all tests ok; only a generated file not current; exit 0 | rules 7, 9 | as stated | exact | code verification |

Decision rule of this registration: F-1198 is done if T6 passes, T6M is caught, T6S holds, and addendum 1's results
stand. Otherwise it stays partial. The first MU2 miss is not rewritten. The proposal file is changed by an addendum
commit to say what was decided.

## Addendum 2: results of registration 2 (2026-12-16)

Commits: 1592d2d2e registration 2, alone; 5dc3a1b90 test T6 (only `scripts/test_process_report_f1198.py`; no code
change); then this addendum with the proposal file, which changes only `docs/`.

Correction to registration 2's text (it is append-only): the search found 37 lines in 13 ADRs, not 15. The other
numbers stand (20 lines in a table with a "limit" column, none in a registration under the rules or in a table with a
"kind" column).

| Id | Limit | Measured | Met |
|---|---|---|---|
| T6 | those cells, exactly | header (id, check, limit, control); one row of 4 cells: "P4", "G4: mass balance", the limit cell as written with its six backslashes, "" (the row was checked verbatim against lines 118 and 126 of ADR 0176) | met |
| T6M | T6 fails | MU2 (the same edit as in addendum 1) applied to a copy of `scripts/` in S, run once: exit 1, T6 failed, the only failure | met |
| T6S | all ok; only generated; exit 0 | `unittest discover`: 409 tests, OK (5 skipped); `process_report.py --check`: 1 failure, `docs/adr/index.md` not current (generated, rule 9); `roadmap_proposals.py check --start 1199`: exit 0 ("todo -> done") | met |

MU2 stays recorded in addendum 1 as missed in its first run. Its run against T6 is the one above.

Decision by registration 2's rule: **done**. T6 passed, T6M was caught, T6S held, and the results of addendum 1 stand.
Question 2 of addendum 1 is answered by the lead (2026-12-16, option (a), carried out here). Question 1: the lead
removes the five exception lines on main after the merge.

## For the lead: roadmap entries (replacing those of addendum 1)

> Status: done.

> Note entry: ADR 1145, 2026-12-16, done: scripts/process_report.py reads a `|` in a code span (escaped or not) or escaped outside one as part of its cell, the kinds UD, CV, SV as abbreviations, and later `| Id | Kind |` tables also for a table with a kind column, the later winning; the 45 failing rows of the seven waiting branches fall to 0, no new failure, main's check output byte-identical, real rows without a kind still fail; mutation MU2, missed first, is caught by test T6 of registration 2 (rule 13).

The same entries are in `docs/roadmap/proposals/1145-F-1198.json` (no gap, no follow-up).
