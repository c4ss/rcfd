# Brief: F-1245, F-1235, F-1236, F-1162 (lead, 2026-12-22)

Branch: scripts-1222c
Items: F-1245, F-1235, F-1236, F-1162
ADR: 1321
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 1; 1; 16039

The lead gave this work in a message; the agent filed the message here, word for word, because no brief file was issued.
The lead gave no size: the Size (lead) line is the agent's, from its registrations, and its last value is the sum of the reading list.

## Goal

/goal The four items meet their acceptances, and the replay shows that no test which once caught a fault would now be left out.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

The machine is at 100 % CPU with push runs, so next comes work that hardly needs it, in this order, each with its own ADR and commits on one new branch scripts-1222c off origin/main (new worktree):

- F-1245 (ADR 1321): lowercase f<digits> patterns match item numbers of any length.
- F-1235 and F-1236 (ADR 1322, both in scripts/select_tests.py): a committed mutation patch selects no Rust binary; a changed integration-test file selects the binaries it is compiled into.
- F-1162 (ADR 1323): errors_catalogue_adr0730 and test sources by their path below crates/. This one needs one small cargo build: CARGO_BUILD_JOBS at most 3, last.

Read each item's acceptance in docs/roadmap.json in full first. These scripts decide which tests the gate runs, so the risk is a test silently left out: for F-1235 and F-1236 register a replay over every first-parent commit since 2026-11-12 which shows, for each commit, what is no longer selected and why nothing is lost
(compare with tests that really failed at those commits, where the ledger records them), and a fault of the selector must still run everything. The replay should finish in minutes: run commits in parallel only as far as it does not add to the load.

Existing tests and scripts/test_push_main.items.mutation.patch: rule 2 holds, except that F-1245's acceptance names a refresh of that patch; put it in its own commit and list it for the maintainer, do not merge it into the others.

Hosted gate: a selected run or the scripts job is enough for the Python work; say which you used and why it covers it.
