# ADR 1144: A merge-request process (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It states the process the lead proposed for
merging work through pull requests, what already exists for it, and the items the lead entered from it (F-1195,
F-1196, F-1197); each item's own registration fixes its limits before any code.

Written by the lead (Claude Fable 5.2, `claude-fable-5-2`) at main 1c314b481 from its own reading of the repository
and of the day's agent reports. No scout ran. The numbers quoted from agents' reports are unverified by the lead.

## The maintainer's request

The maintainer (2026-12-16): "figure out a way for us to move to an MR process after our test tickets we scoped and
ran today, with a robust but minimal test process if we can figure out how to update the roadmap with a done/partial
where appropriate". The lead described the process below and asked "Shall I scope this as a roadmap item (one scoping
ADR and an item for the pull-request workflow, the post-merge roadmap job and the CODEOWNERS file)?" The maintainer:
"yes, change that test and scope the merge-request process" (the first half answers another question, on
`scripts/test_gate_schedule_only.py`).

## What exists

- `.github/workflows/ci.yml` runs on every pull request already: fmt, clippy of the workspace, unit tests (`--lib
  --bins`), the scripts' self-tests, `process_report.py --check`, cargo deny, the Studio's checks. It runs no
  integration test, not `baseline_hashes`, and no committed mutation.
- `scripts/push_main.py` (F-1163) is what stands between a branch and main today: it runs on the lead's machine, runs
  the tests of the changed crates within a budget, every committed mutation it finds for them, the process check, and
  writes the ledger line and the generated pages. On 2026-12-16 its mutation step refused a batch that a green hosted
  gate had passed: the merge of F-1131 left the mutation of `vof_dambreak_amg` uncaught.
- F-1186: a selector of the test binaries a change affects (branch `f1186-test-selector`; its agent reports 14 of 14
  past gate failures selected in replay and a median selected share of 0.63 % of the test time), and inputs `only` and
  `select_base` of `gate.yml` for a selected run (branch `f1186-gate-selection-input`; its agent reports a build of
  about 6 min against 24 to 38 min per shard of a full gate). Neither was on main when this was written.
- F-1187: the run of what a merge left out, and gate results in the ledger. F-1189: a weekly tier.
- `docs/roadmap/proposals/<ADR>-<item>.json` (form 1) holds a work's verdict (`status`, `note`, `gap`,
  `follow_ups`), and `scripts/roadmap_proposals.py apply` writes it to `docs/roadmap.json`. Applying nine of them by
  hand on 2026-12-16 met three faults: follow-up items numbered alike on parallel branches, a proposal refused as
  stale because the lead had edited its item since the branch's base, and conflicts in generated pages.
- main is not a protected branch; there is no CODEOWNERS file.

## The process proposed

1. A work's branch is a pull request against main. It holds the code, the ADR and the proposal file; it does not edit
   `docs/roadmap.json` or a generated page.
2. One required check on the pull request, beside `ci.yml`: the integration tests the selector selects from the
   pull request's diff (a selector fault selects all), `baseline_hashes` whatever is selected, and the committed
   mutations of the changed crates.
3. A CODEOWNERS file names what needs the maintainer's review: `crates/rcfd-api/tests/baseline_hashes.rs`, goldens,
   `docs/process/exceptions/`, and a change to a test file that exists on main. Anything else may merge on a green
   check. This puts agent rule 2 (existing tests are the maintainer's) where GitHub enforces it.
4. A job on each push to main, one at a time, applies the proposals that push brought, numbers their follow-up items
   from the next free number, regenerates the pages, writes the ledger line and commits. It is the only writer of
   `docs/roadmap.json` statuses.
5. The daily full gate, the left-out run and the weekly tier stay as the backstop for what selection leaves out.

## What is new logic

- The done/partial rule: a proposal that says `done` is refused in the pull request's check when its ADR records a
  missed check or an amendment. Whether the ADRs' result tables can be read for this reliably is not established: on
  2026-12-16 about 45 rows of seven branches failed `process_report.py --check` on `|` inside code spans and on
  abbreviated kinds, and an amendment cannot re-type a row of a table with a kind column.
- A stale proposal on main opens an issue and leaves main as it is.

## Not in the proposal

- A merge queue: two pull requests that pass apart and fail together are found by the daily gate, after the merge.
- A full gate per branch: it stops being the route to main (on 2026-12-16 some twenty were queued at once).

## The items

- F-1195: the pull request's required check (step 2).
- F-1196: the job on main that applies proposals (step 4), with the done/partial rule.
- F-1197: CODEOWNERS and the settings of main (step 3), and the retirement of `push_main.py`.

## Questions for the maintainer

1. The settings only the maintainer can make: protection of main with the check required, the job's right to commit
   to main, review by code owners required. Recommended: make them when F-1195 and F-1196 have each shown one green
   run on a pull request.
2. May the job on main commit to main by itself (a), or does it open a pull request with the roadmap change (b)?
   Recommended: (a); (b) needs a human or a second automation for every merge.
3. The registration-table parser (pipes in code spans, abbreviated kinds, amendments of a table with a kind column):
   fix it as part of F-1196 (a), as its own item first (b), or add exception rows (c)? Recommended: (b), since seven
   branches wait on it now.

## The maintainer's answer (2026-12-16)

To the three questions, each put with its recommendation: "yes to all three recommendations, scope the parser fix
item". So: (1) the maintainer makes the settings of main when F-1195 and F-1196 have each shown one green run on a
pull request; (2) the job on main commits to main by itself; (3) the registration-table parser is fixed as its own
item first.

## The parser item (F-1198)

`scripts/process_report.py` splits a row of a registration's table of checks at every `|` (lines 495 to 520 at main
1c314b481), so a `|` inside a code span, escaped or not, moves the cells and the row's kind is read from the wrong
one; it knows a kind only by its full name; and an amendment can give kinds (`kinds_table`) only to a table that has
no column "kind", so a row of a table with that column cannot be corrected by the ADR itself, which is append-only.
`docs/process/exceptions/registration-kind.txt` held 23 lines for such rows when this was written. On 2026-12-16 the
agents of ADRs 1107, 1108, 1110 (F-125), 1119, 1121, 1134 and 1143 reported about 45 rows that fail for these three
reasons (the agents' counts, not the lead's), and their branches wait.

The item fixes the reading, not the rule: a row that is a check still needs one of the four kinds of agent rule 14.
