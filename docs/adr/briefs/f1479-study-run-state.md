# Brief: evaluations of a study and exported pages say what became of the runs behind their values (F-1479, ADR 1610)

From the lead, 2026-12-27. The lead gave no size: the Size (lead) line is the agent's, from its registration, and its last value is the
sum of the reading list.

Size (lead): done; 0; 0; 1; 128905

## Reading list

- AGENTS.md 1851
- docs/adr/1595-f1456-registration-every-value-of-a-run-says-its-state.md 15986
- crates/rcfd-workspace/src/value_state.rs 21314
- crates/rcfd-workspace/src/design.rs 62113
- crates/rcfd-api/src/design/store.rs 15491
- crates/rcfd-api/src/design/study_ledger.rs 12150

## Task

The follow-up of F-1456. Acceptance, word for word: "Every limit not stated here is registered in the ADR before the run. The design_* tools that return a value
of a run, and the page written by export_view, carry the record of ADR 1595 for each run behind a value, worked out by the same engine function; on at least
one run of each bad state the state is right; the test that lists the tools without it no longer names them; only additive fields."

1. Three open pull requests are in the same places: 1450 (the counter of numerical defaults goes into the case fingerprint, and `design_journal_f274.tsv`
   changes), 1443 (a run that ran away ends as diverged by default: the state must be right before and after it) and 1446 (export and person release).
2. Additive fields in goldens are approved in general; each golden and its lines are listed. A value that changes in an existing golden needs the maintainer.
3. Evaluations stored before this change have no record: they say `not_known`, never a good state.
4. The size limit of the tool list (99200 bytes, ADR 1599) holds.
5. Tests run on GitHub only, at most two runs at once; `python scripts/process_report.py --check` before the push; no command that waits.
