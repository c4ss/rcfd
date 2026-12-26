# ADR 1559: F-1102 registration: a solid case is known by every material table, in every tool

Status: **REGISTERED 2026-12-25, written before any code of this repair and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text) and under [the rules](../process/agent-rules.md), version 8. A follow-up of F-1102 (key `solid-case-recognised-by-all-material-tables`), which has no number yet. Parents: ADR 0840 D1 (the recognition), ADR 1555 addendum 1 (the finding). Base: `origin/f1102-case-translator` at 4f6b25086; the pull request opens after that branch has merged.

Size (agent): done; 0; 0; 0; 200000

## What was read

A solid case may have its material in `[materials.<name>]`, `[orthotropic_materials.<name>]`, `[viscoelastic_materials.<name>]` or `[creep_materials.<name>]`; one of the four is enough. `rcfd_runner::mesh::solid_case` looks for `materials` only. Four files of `crates/rcfd-api/tests/solid_cases_si/` have none: `ortho_off_axis_30`, `visco_relaxation_cube`, `creep_arrhenius_cube`, `creep_rotating_bar`. Its callers, with what the code makes one expect for such a file:

| Caller | Expected on the base |
|---|---|
| `validate_case` (`revisions::check`) | `kind: "flow"`, `ok: false`, errors about unknown flow settings |
| the kept revision (`Workspace::gate`, `<hash>.validation.json`) | the revision is kept, but its stored check says `flow` and not ok |
| `start_run` (`runs.rs`) | refused with 1003 by the gate, as an invalid flow case; no run |
| `inspect_mesh` (`inventory.rs`) | refused with 1003, "the case is not valid" |
| `set_feature` (`set_feature.rs`) | refused: the feature is one of a solid case, the file "is a flow case" |
| `Runner::program` (`runner.rs`) | the flow solver is chosen; not reached through `start_run`, because the gate refuses first |

`show_view` reads the file with both readers and does not use this function; it is right and stays as it is. `migrate_case` has its own list of the four tables since ADR 1555.

## Design

- **D1, one function.** `rcfd_runner::mesh::solid_case` stays the one place, and the five callers keep their call. `migrate_case` uses it too and loses its own list.
- **D2, the rule.** A text is a solid case when it has a top-level key that is `materials` or ends in `_materials`. `rcfd-runner` does not depend on `rcfd-api`, where the schema is, and gets no new dependency for this. The rule by name needs no list, so a fifth table that follows the naming is known without an edit. That the rule fits the schemas is checked by M1, which takes the material tables from the solid schemas by what they hold (a named collection whose entries have a `density`), not by their names.
- **D3, what changes for others.** A file that is a flow case by its other keys and has by mistake a key such as `orthotropic_materials` was invalid and stays invalid; the errors now come from the solid reader. Every other text is classified as before.

## Checks

"On the base" means: the new tests with the source files of 4f6b25086. The tests print each reply before they judge it.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M0 | on the base, the replies of all callers for the four files | shown per tool; a caller that is right today is named and left alone | the lead's task, point 1 | the table above | none | record |
| M1 | the material tables of the solid schemas against the rule; every top-level key of the flow schema against it | at least the 4 known tables, all recognised; 0 flow keys recognised | the lead's task, point 2 | 4 and 0 | none | code verification |
| M2 | `validate_case` for the four files | kind `solid`, `ok: true`, 4 of 4 | these files run in the tests of ADR 0869, 0872 and 0922 | 4 | none | code verification |
| M3 | `inspect_mesh` for the four files | answers with the sets of the box, 4 of 4 | ADR 0938 | 4 | none | code verification |
| M4 | `set_feature` `loads` on a new pressure at `xmax`, for the four files | written, the new file valid as a solid case, 4 of 4 | ADR 1360 | 4 | none | code verification |
| M5 | `start_run` for the four files with the real runner; the stored check of the kept revision | 4 of 4 queued with the solid driver; `ortho_off_axis_30` finishes with the report of the library's own run; the stored check says `solid`, ok | ADR 0840 S1, ADR 1250 D3' | see below | none | code verification |
| M6 | the classification of every `.toml` and `.json` under `cases/`, `example-projects/*/cases`, `solid_cases`, `solid_cases_si`: new rule against the old one | they differ for the four files and no other | the lead's task, point 3 | 4 | none | unchanged default output |
| M7 | the bytes of the replies of `validate_case` and `inspect_mesh` for the files of M6 without those of `cases/`, base against repaired (compared in the hosted run) | they differ for the four files and no other | the lead's task, point 3 | 0 other | none | unchanged default output |
| M8 | existing tests `structural_run_f990`, `case_revisions_f1034`, `set_feature_f1115`, `solid_run_f990`, `migrate_case_f1102` and the unit tests of `rcfd-runner`, unedited | pass | the lead's task, point 3 | pass | none | unchanged default output |
| M9 | the committed mutation: the rule looks for `materials` only again | M2 fails, on Windows | rule 16 | caught | none | code verification |

**Expected in M5 for the three others.** They have `[time_stepping]`. The solid driver of project runs calls `rcfd_api::solid_case::run`, which refuses every analysis but the static and the modal one ("this case is run by run_solid_case_any"). So their runs are expected to be queued and to end as failed with that message, as a case with `materials` and `[transient]` does today. M5 records it. It is a limit of ADR 0840 and not of the recognition, and it is not changed here.

Decision: `done` if M1 to M9 are met. Hosted: one job at a time, limit 3 job hours.

## Not covered

- Project runs of `[time_stepping]`, `[transient]` and the other analyses that the solid driver refuses.
- A solid case without any material table (load-only and superelement cases, if the reader accepts them): not recognised before and not now.

## Addendum 1 (2026-12-25): results

Hosted run 51802821837 (Windows, release): the new tests first with the sources of 4f6b25086, then with the repair, then the existing tests and the mutation. Run 51807603166 repeats M5 with the comparison of the report, which the first form of the test had left out. No limit was changed.

**M0, what a user got before**, for each of the four files, through the tools:

| Tool | Before | Now |
|---|---|---|
| `validate_case` | a wrong verdict: `kind: "flow"`, not ok, 6 to 8 errors such as "unknown setting 'constraints' (known: title, mesh, physics, ...)" | `solid`, ok |
| the kept revision | the bytes were kept, nothing was lost, but the check stored with them said `flow`, not ok | `solid`, ok |
| `start_run` | refused with 1003 by that wrong check; nothing was queued, so no wrong run | queued with the solid driver; see M5 |
| `inspect_mesh` | refused with 1003, the same flow errors | the sets of the mesh |
| `set_feature` | refused with 1003: "'loads' is a feature of a solid case; ... is a flow case" | written |

None of the five was right, so all five are repaired. They were wrong for one reason, and only the shared function changed. The runner's choice of the program is behind the same function; it was not reached.

| Check | Result | Verdict |
|---|---|---|
| M1 | 4 material tables in the solid schemas, all known (3 of them not known on the base); 0 of 47 flow keys taken | met |
| M2 | 4 of 4 (base 0) | met |
| M3 | 4 of 4 (base 0) | met |
| M4 | 4 of 4 (base 0) | met |
| M5 | 4 of 4 as registered (base 0): `ortho_off_axis_30` finishes, its report equals the library's own run; the three with `[time_stepping]` are queued and end as failed with "this case is run by run_solid_case_any" | met |
| M6 | 65 files, 4 classified anew, the four | met |
| M7 | 48 files, 2 replies each: 44 files equal by hash of the reply, the four differ | met |
| M8 | pass, unedited | met |
| M9 | caught, on Windows | met |

**What stays open for a user:** a viscoelastic or creep case now validates, but its project run fails after it is queued, because the solid driver solves only static and modal cases. The message is in the run's status. A case with `materials` and `[transient]` meets the same refusal in the code; this was read, not run. `rcfd_api::solid_case::run_solid_case_any` solves these cases, and the project driver does not call it.

Existing tests, goldens and mutation patches edited: none. New F ids: none. Hosted: 2 jobs, one after the other, 0.4 job hours of 3.

Size (actual): done; 0; 0; 0; about 150000

Decision by the registered rule: **done**, once the checks of the pull request are green.

## Open questions for the maintainer

1. Should `start_run` run the other analyses of a solid case? Options: (a) an item of its own for the solid driver (which stores, monitors and reports each analysis gives); (b) refuse such a case before it is queued; (c) leave it. Recommendation: (a).

## For the lead: roadmap entries

> A follow-up of F-1102 with the key `solid-case-recognised-by-all-material-tables`, in `docs/roadmap/proposals/1559-F-1102.json`; it is done by this ADR.
