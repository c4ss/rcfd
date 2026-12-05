# ADR 1091: F-1159 registration: the checks of ADR 1087 run again on the final code

Status: **REGISTERED 2026-12-05, written before any code of F-1159 under this record and before any run of its checks.**
This record adds no code and no test. It runs again, once, the checks and mutations of
[ADR 1087](1087-f1159-registration-calculix-wedges-opt-in.md) on the code that will merge. Results go in the addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1159-calculix-wedges-opt-in.md` ([the brief](briefs/f1159-calculix-wedges-opt-in.md)) and the lead's
instruction of 2026-12-05, and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6,
rule 13 (a follow-up of an item's miss, registered under the item). Branch `f1159-calculix-wedges-opt-in`; scratch folder
`E:/projects/cfd/w49i-work/f1159-calculix-wedges-opt-in-scratch`, cargo target folder `target` in it.

Size (agent): done; 0; 0; 0; 40000

## Why

ADR 1087 Addendum 1 met every check and caught M1 to M4 on `4b5d233f`. After that run, Addendum 2 moved the constant
`WEDGE_FACES` (commit `7cdb8b4ffed428ce5a1b8ee176cc6ae069d40437`) so that the patch of ADR 0957 applies again. The lead
counts Addendum 2 as an amendment under ADR 1087's decision rule, so F-1159 is partial, and the registered checks did not
run on the code that will merge. This record runs them on that code.

## What was read

ADR 1087 in full, with its Addenda 1 to 3; the lead's instruction; the brief and the rules (version 6). The code under test
is that of `7cdb8b4ffed428ce5a1b8ee176cc6ae069d40437`; this record changes no code, test or data file.

## Checks

Every check runs once, in the release profile, in the worktree at the commit of this record, with the scratch folder's
`target`, after the set-up `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (a set-up, not a check). The
rows A1 to G1 are ADR 1087's, with their tests, inputs and limits unchanged; D1 compares with the same D0 record of the
base, `crates/rcfd-io/tests/data/calculix_f1159_default_digests.tsv`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C0 | all | `git diff --stat 7cdb8b4ffed428ce5a1b8ee176cc6ae069d40437 HEAD -- crates` | empty | this record (the code is that of 7cdb8b4f) | empty | 1 | unchanged default output |
| A1 | c1 | `calculix_wedge_f1159` `a1_c3d6_and_c3d15_decks_read_as_wedges`, as ADR 1087 | 4 of 4 decks as stated; 0 differing nodes | the acceptance (c1) | 4 of 4; 0 | 1 | code verification |
| A2 | c1 | `a2_wedge_face_labels`, as ADR 1087 | 10 of 10 | the acceptance (c1); S1 page 391 of ADR 1087 | 10 of 10 | 1 | code verification |
| U3 | c1 | `rcfd-io --lib`, `wedge_face_table_is_the_prism_template` | 5 of 5 | S1 page 391 of ADR 1087 | 5 of 5 | 1 | code verification |
| R1 | c1 | `r1_opt_in_refusals`, as ADR 1087 | 4 of 4 refused with their words | the acceptance (c1) | 4 of 4 | 1 | code verification |
| E1 | c3 | `e1_prism_decks_give_the_gmsh_meshes`, as ADR 1087 | 4 of 4 equal | the acceptance (c3, bit for bit); the tolerance table, row "Bit-identity of default output" | 4 of 4 | 1 | code verification |
| N1 | c2 | `n1_default_reader_refuses_the_wedge_decks`, as ADR 1087 | 4 of 4 | the acceptance (c2) | 4 of 4 | 1 | unchanged default output |
| D1 | c2 | `d1_default_reader_keeps_its_output` against the D0 record of ADR 1087 | 18 of 18 equal | rule 3; the tolerance table, row "Bit-identity of default output" | 18 of 18 | 1 | unchanged default output |
| B1 | c2 | `cargo test -p rcfd-io --release` `--test calculix_f1037`, `calculix_same_shape_f1135`, `calculix_every_face_f1037`, `calculix_surface_elements_f1136`, `gmsh_wedge_f1042`, and `--lib` | 0 failed; `r1` and `n3` passed | the acceptance (c2); rule 2; rule 3 | 0 failed | 1 | unchanged default output |
| B2 | c2 | `rcfd-api` `calculix_solid_f1037` and `calculix_flow_f1137`, `rcfd-workspace` `calculix_import_f1037`, `rcfd-cli` `calculix_cli_f1137` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B3 | c2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c2 | `git diff --name-status ba5798913f814f61f25d4b962fbc7c17c89a6a1a HEAD` (fixed commits) | the paths of ADR 1087 G1 and its proposal, and this ADR | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |
| P1 | all | `git apply --check` of every committed `*.mutation.patch` at the head | every patch applies but `canvas-f1150` (known, fails at the base) | rule 16; the brief | as stated | 1 | code verification |

Then fmt (`scripts/fmt_check.py rcfd-io`) and clippy `-D warnings` of `rcfd-io`, `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check --start 1162` on `docs/roadmap/proposals/1091-F-1159.json` and
`python scripts/process_report.py --check` (only a generated file that is not current may fail it).

## Mutations (rule 16)

ADR 1087's M1 to M4, with their texts and named catchers unchanged, each on its own fresh `git archive` copy of
`7cdb8b4ffed428ce5a1b8ee176cc6ae069d40437` in the scratch folder (`mut1091/<id>/`, a path with no `tests` in it, no
`target` before the run), with `--target-dir target/mutation`: the mutation applied by the script `mutate1087.py`, a guard
that the mutated text is present once, `git diff --no-index --stat` of the copy's `crates/rcfd-io/src` against the
worktree's, a compile of the named test (`--no-run`), then one run of the named test. **Caught**: the compile succeeded
and the line `test <name> ... FAILED` is in the output with a non-zero exit.

| Id | Mutation | Named catcher |
|---|---|---|
| M1 | mid-edge node of edge `k` taken in deck order | `calculix_wedge_f1159` `e1_prism_decks_give_the_gmsh_meshes` |
| M2 | the default entry given the flag `true` | `calculix_f1037` `r1_other_types_and_bad_decks_are_refused` |
| M3 | rows 4 and 5 of `WEDGE_FACES` exchanged | `calculix_wedge_f1159` `a2_wedge_face_labels` |
| M4 | the refusal of C3D15 mixed with other 3D types removed | `calculix_wedge_f1159` `r1_opt_in_refusals` |

The committed patch stays `crates/rcfd-io/tests/calculix_wedge_f1159.mutation.patch` (M1); P1 checks that it applies.

## Decision rule

Done for F-1159 if every check above is met and every mutation is caught by its named catcher, with no amendment of this
record; partial otherwise.

## Not covered

As ADR 1087.

## Open questions for the maintainer

None.

## Addendum 1 (2026-12-05): results

Run once, as registered, at `ab57432c0ba8a974284348d202cad77bf8469833` (the commit of this record; its code is that of
`7cdb8b4f`, C0). The set-up build exited 0 before the checks. Logs are in the scratch folder (`run1091/`, `mut1091/`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| C0 | empty | empty | met |
| A1 | 4 of 4; 0 differing | C3D6: 1 Wedge6 block, 32 elements, 45 nodes; three C3D15 decks: 1 Wedge15 block, 32 elements, 165 nodes, the note of 120 mid-edge nodes; 0 differing | met |
| A2 | 10 of 10 | 10 of 10 | met |
| U3 | 5 of 5 | 5 of 5 | met |
| R1 | 4 of 4 | 4 of 4 refused with their words | met |
| E1 | 4 of 4 equal | 4 of 4: `==` true, 0 coordinates differing by bits (45, 165, 165, 165 nodes) | met |
| N1 | 4 of 4 | 4 of 4 | met |
| D1 | 18 of 18 | 18 of 18 equal to the D0 record | met |
| B1 | 0 failed; r1 and n3 passed | `calculix_f1037` 6 (`r1` ok), `calculix_same_shape_f1135` 3 (`n3` ok), `calculix_every_face_f1037` 2, `calculix_surface_elements_f1136` 3, `gmsh_wedge_f1042` 3, `rcfd-io --lib` 39; 0 failed | met |
| B2 | 0 failed | `rcfd-api` 2 and 2, `rcfd-workspace` 1, `rcfd-cli` 3; 0 failed | met |
| B3 | pass | 3 passed, 1 ignored as before | met |
| G1 | as stated | 13 paths: those of ADR 1087 G1, its proposal and this ADR | met |
| P1 | all but canvas-f1150 | 258 patches; only `canvas-f1150` fails | met |

Also run: fmt and clippy `-D warnings` of `rcfd-io` clean; `docs_site` 2 passed.

**Mutations**, each on a fresh `git archive` copy of `7cdb8b4f` under `mut1091/<id>/` (no `target` before the run), the
guard found the mutated text once, `git diff --no-index --stat` 1 file, 1 insertion, 1 deletion, the compile exited 0:

| Id | Named catcher | Result |
|---|---|---|
| M1 | `e1_prism_decks_give_the_gmsh_meshes` | caught: FAILED, exit 101 |
| M2 | `r1_other_types_and_bad_decks_are_refused` | caught: FAILED, exit 101 |
| M3 | `a2_wedge_face_labels` | caught: FAILED, exit 101 |
| M4 | `r1_opt_in_refusals` | caught: FAILED, exit 101 |

Deviations: none. Not run: nothing registered.

Size (actual): done; 0; 0; 0; 40000.

**Decision by the registered rule.** Every check was met and every mutation was caught by its named catcher, with no
amendment of this record: **done**.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Status of F-1159: done.

> Note: ADR 1091, 2026-12-05, done: the checks of ADR 1087 ran again unamended on the final code 7cdb8b4f, every one met (four C3D6 and C3D15 decks read as Wedge6 and Wedge15 equal to their Gmsh twins bit for bit, the default reader unchanged on 18 decks with r1 and n3 unedited, every committed mutation patch applying but canvas-f1150) and M1 to M4 caught by their named catchers.
