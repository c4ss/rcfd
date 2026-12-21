# ADR 1252: F-1080 registration: diagnostic SD landed on today's main (the design and checks of ADR 1084)

Status: **REGISTERED 2026-12-21, written before any code of F-1080 and before any run of its checks.** ADR 1084 registered
the item on 2026-12-05 and stopped before any code for the maintainer's answer. Nothing of F-1080 has been written,
compiled or run since; this record was written from reading alone (no build was made for it).

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
[docs/adr/briefs/f1080-land.md](briefs/f1080-land.md) and follows [docs/process/agent-rules.md](../process/agent-rules.md),
version 7. Branch `f1080-land`, started at main 9a7278cefa (the brief's commit); the older branch was merged first, as
4f5468e80, which brings [ADR 1084](1084-f1080-registration-solid-rigid-modes-diagnostic.md) and no other file. **The fixed
base of this record is 4f5468e80.** Scratch folder `E:/projects/cfd/w49i-work/f1080-land-scratch`, `CARGO_TARGET_DIR` its
`target`, `CARGO_BUILD_JOBS=2`.

Size (agent): done; 0; 0; 0; 200000

## What is taken from ADR 1084 unchanged

The clauses a1 to a9; the design D1 to D5; the seeds sd01 to sd09 and the cantilever with their arithmetic; the checks C1
to C10, G1, E1, E2, DE with their limits, sources, estimates and kinds; the mutations MU1 to MU6 and the committed patch
(MU2); "Not covered", but for the two pages named below. No limit is changed. ADR 1084 has no results, so nothing of an old
head is carried over: every check is run on this branch, once.

## The maintainer's answers used (as the brief gives them)

- ADR 1084 question 1, option (a), the maintainer's answer of 2026-12-05 (recommended option taken): `analysis.free_free`
  goes into the solid `schema()` and the digest constants of the seven tests ADR 1084 names are re-recorded.
- The eighth, `S0_SCHEMA` of `solid_case_elastic_bbar_f1010.rs` `g_schema_and_page`, too: the maintainer's answer of
  2026-12-07 (recommended option taken).

They reach the digest constants of those eight tests and nothing else. The re-recording is a commit of its own, made after
G1 and G2 have shown that the schema less the new key equals the base and that each of the eight fails at its digest alone.

## What was read, and what changed on main since e11c9b7f (the base of ADR 1084)

Read: AGENTS.md, the rules and the brief in full; ADR 1084 in full; `crates/rcfd-fem/src/constraint.rs` in full;
`validate_case.rs` lines 56 to 215 and 830 to 945; the diff of `validate_case.rs`, `solid_case.rs` and `model.rs` from
e11c9b7f to the base; `solid_case.rs` lines 410 to 610, 1105 to 1300 and 1423 to 1762;
`solid_case/speed_history.rs`; the schema tests named below; the seeds of F-1032 and F-1116.

1. **The pins of the solid schema: eight, no ninth.** Every test file that names `solid_case` and calls `schema()` was
   listed (13 files). Eight compare a digest of `solid_case::schema()`: the seven of ADR 1084 and
   `solid_case_elastic_bbar_f1010.rs` (F-1010, ADR 1066, new since). The other five hold none: `analysis_setup_f1123.rs`,
   `motions_connectors_f1069.rs` and `native_mesh_f1087.rs` read other schemas, `feature_registry_f1108.rs` and
   `list_features_f1026.rs` read this one live. The whole-schema digest is still 0x979a761322874b6d (R0 of ADR 1084) in
   the constants of F-973, F-1142 and F-1010 at the base, so G1 keeps its reference.
2. **A speed history on `[transient]`** (F-1073, ADR 1121): `SolidSetup.speed_history`. It is a centrifugal and an Euler
   body load over the whole model that is not in `model.loads()`. D5 says that a load with no set touches every part; by
   the same rule a case with a speed history has every part touched, so it gives no SD102. SD001 is unchanged. This is the
   one addition to the design; it is checked by C11 and mutation MU7.
3. `validate` now appends the feature registry's rules (VC240, VC250, ADR 1078) after the solid report; the SD codes come
   before them. The line of D2 goes in `solid`, at the place D2 names, unchanged. The seeds of F-1116 and the set-up file of
   F-1123 also reach `solid`: their test files are added (E3).
4. `mesh.prisms` (ADR 1153) and the elastic `formulation` (ADR 1066) change the mesh and material only; `constraint.rs`,
   `error.rs`, `modal.rs`, `mpc.rs` and `crates/rcfd-mcp/src/solid.rs` are the same files as at e11c9b7f.
5. D5 names elastic supports. A model with one uses the transformation and is out of the scope of D3, so the module does
   not read them. The solid case file makes only loads on node sets, on surface sets and on the whole model.

Two topic pages are updated (rule 9), which ADR 1084 left out: the `[analysis]` row of `docs/solid-case-file.md` gains the
key, and the `validate_case` row of `docs/mcp-tools.md` gains the three codes. The tool's own description (a golden) is not
changed.

## Checks

The new file is `crates/rcfd-api/tests/solid_rigid_modes_f1080.rs` (header `ADR 1084`, `ADR 1252`, `F-1080`) with its seed
folder. C1 to C10 and G1 are as in ADR 1084's table, test names included. The rows below are those rows in short, and the
rows that are new or whose wording follows the answers.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 to C10 | a1 to a7 | as ADR 1084 | as ADR 1084 | ADR 1084, table of checks (the acceptance) | as the limit | 1 | code verification |
| C11 | a4 | sd10: sd04 with `[transient]` and `[transient.speed_history]` (`c11_a_speed_history_touches_every_part`) | exactly one SD code: SD001 on B (8 nodes, 6 free) | the acceptance (a4, a part touched by no load); D5 of ADR 1084 | as the limit | 1 | code verification |
| G1 | a9 | as ADR 1084 (`g1_schema_gains_only_the_key`) | 0x979a761322874b6d and 0xa2522fa6b9efe42a, equal both | rule 3; the acceptance (a9) | equal | 1 | unchanged default output |
| G2 | a9 | the eight pinned tests, once on the code commit C | each fails at its digest assertion alone (8 of 8) | rule 3; the acceptance (a9); finding 1 | 8 of 8 | 1 | unchanged default output |
| G3 | a9 | the eight test files, whole, once after the re-recording commit R | 0 failed | rule 3; the maintainer's answers above | 0 failed | 1 | unchanged default output |
| E1 | a8, a1 | `rcfd-mcp`: `solid_tools_f405`, `validate_case_f1032`, `validate_case_corrected_f1032` | 0 failed; passed and ignored equal to the `#[test]` and `#[ignore]` counts of the unedited files | rule 2; rule 7; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| E2 | a8 | `rcfd-api`: `si_solid_case_default_bits`, `si_solid_case_dynamic_default_bits`, `sb_solid_case` | 0 failed | rule 3; [tolerance table](../process/tolerances.md), row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| E3 | a8 | the callers and schema readers new on main: `rcfd-mcp` `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `list_features_f1026`, `doc_counts_f1021`, `show_view_case_forms_f1009`, `show_view_description_f1005`; `rcfd-api` `analysis_setup_f1123`, `feature_registry_f1108`, `solid_speed_history_f1073`, `errors_catalogue_adr0730` | 0 failed | rule 7; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| DE | all | `--lib` of `rcfd-api` and `rcfd-mcp`; `baseline_hashes` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | a9 | at the head: `git diff --stat 4f5468e80 HEAD` names only the owned files; `validate_case.rs` 1 line added, 0 deleted; under `crates/*/tests` the only existing files that differ are the eight, each by its digest constants alone | as stated | rule 2; rule 3; the brief; the maintainer's answers | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case_sd.rs` (new); one line each in
`crates/rcfd-api/src/lib.rs` and `crates/rcfd-api/src/validate_case.rs`; the key and its refusal in
`crates/rcfd-api/src/solid_case.rs`; the new test file, its seed folder and its mutation patch; one row each of
`docs/solid-case-file.md` and `docs/mcp-tools.md`; the digest constants of the eight tests (commit R);
`docs/roadmap/proposals/1252-F-1080.json`.

**The registered run** is local (the lead runs the joint gate); each command once, release profile. Before the code commit
C: `rustfmt --check` on the tracked `.rs` files of `rcfd-api`, and
`cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`. On C: the new file (C1 to C11, G1), G2, E1, E2, E3, DE,
the mutations on a copy. Then R and G3. Last: N1, `git apply --check` of every tracked `*.mutation.patch`,
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check`,
`python scripts/process_report.py --check`. Test programs that do not depend on each other may run side by side after one
build.

## Mutations (rule 16)

MU1 to MU6 of ADR 1084 with their catchers, and MU7: the speed history not read by D5, caught by C11. Each is run on a
`git archive` copy of C in the scratch folder, compiled first, its named catcher only. MU2 is committed as
`crates/rcfd-api/tests/solid_rigid_modes_f1080.mutation.patch` with the first line ADR 1084 gives.

## Decision rule

Done for F-1080 if every check above (C1 to C11, G1 to G3, E1 to E3, DE, N1) is met in its registered run with no amendment,
the defaults are bit-identical, and each mutation MU1 to MU7 is caught by its named check; partial otherwise. A mutation
that does not compile, or a run not made, makes the item partial. A ninth pin found by any run stops the work there and is
reported.

## Not covered

As ADR 1084: cases outside D3, models that use the transformation, nodes of no element, the Studio.

## Open questions for the maintainer

None.

## Addendum 1: results (2026-12-21)

Code commit C = 23f8d95c6, re-recording commit R = ace68c388. Each registered check was run once, in the release profile;
the logs are in the scratch folder (`logs/`).

| Id | Measured | Met |
|---|---|---|
| rustfmt, clippy | before C: 0 files to format in `rcfd-api`; clippy exit 0, no warning | yes |
| C1 | sd01: one SD001 error, node 0, 44 nodes, 6 | yes |
| C2 | sd02: one SD001 error, node 0, 44 nodes, 3 | yes |
| C3 | sd03: one SD001 error, node 8 (on B), 8 nodes, 6 | yes |
| C4 | cantilever: 0 SD codes, 0 errors | yes |
| C5 | sd07 and sd08: one SD001 error each, 0, 44, 6 | yes |
| C6 | sd05: one SD101 warning (0, 44, 6), no SD001; sd06: 0 SD codes | yes |
| C7 | sd04: SD001 and SD102, both node 8 (on B); sd05: one SD102 (0, 44); 0 in the five others | yes |
| C8 | 7 of 7 equal to the solver's error, message included | yes |
| C9 | VS100 at `analysis.free_free`, 0 SD codes; the schema node boolean, default false | yes |
| C10 | 10 seeds validated, 0 files changed, added or removed | yes |
| C11 | sd10: one SD001 error, node 8 (on B), 8 nodes, 6 | yes |
| G1 | less the key 0x979a761322874b6d; intermediate 0xa2522fa6b9efe42a; both equal (whole schema now 0xa68f9a42a7a87791) | yes |
| G2 | 8 of 8 fail, each at its digest alone (the page checks and the intermediate and nonlinear digests in them met) | yes |
| G3 | after R, the eight files: 44 passed, 0 failed, 4 ignored | yes |
| E1 | `solid_tools_f405` 5 passed, 2 ignored (7 tests); `validate_case_f1032` 6 and 4 (10); `validate_case_corrected_f1032` 11 and 0 (11); 0 failed | yes |
| E2 | 1, 1 and 8 passed, 0 failed (4 ignored in `sb_solid_case`) | yes |
| E3 | ten files: 61 passed, 0 failed, 3 ignored | yes |
| DE | `--lib`: `rcfd-api` 161 passed, `rcfd-mcp` 18 passed; `baseline_hashes` 3 passed; 0 failed | yes |

Constants re-recorded in R (12, in eight files, nothing else on their lines): F-616 `S1` 0x6815dd29bda83d62 to
0x9ba8b6704ad39156; F-889 `S1` 0x3ec6a70829a1e5d2 to 0xf862fb8bab2a7b2e; F-593 0xae3c092e547be3ed to 0x63a6750369373db1 and
0x4211527325044547 to 0x651773d18d5ae4d3; F-621 0x72d0c562b8a484fd to 0x53f5197c56f13b31, 0x9dc410d8122f6237 to
0x141ad94ab6711d53, 0xc01afe058f94d1ca to 0xad07dd1bff61e36e and 0x12e2175f7491b4aa to 0xd16716c53a786d56; F-973 `S0[0]`,
F-1142 `R0_SCHEMAS[0]` and F-1010 `S0_SCHEMA` 0x979a761322874b6d to 0xa68f9a42a7a87791; F-1028 `S0[0]` 0xa82e677d48228c0a to
0x8018d20aaa74b236. No ninth pin was found by any run.

Mutations, each on the copy of C, compiled, its named catcher only: MU1 caught by C2 (6 for 3), MU2 by C6 (SD001 for SD101),
MU3 by C6 (sd06 gives SD101 and SD102), MU4 by C7 (SD102 in sd01 and sd03), MU5 by C3 (node 0), MU6 by C5 (none in both), MU7
by C11 (an SD102 on B). 7 of 7. MU2 is the committed patch.

Deviations. (1) The test programs were built by `cargo test --no-run` and then started directly from the crate's folder,
side by side where they are light. (2) The build of the three programs was started while the test build ran and waited on
cargo's lock. (3) The loop of D4 has one guard the design does not name: a part that is held whole and still reported free
(all its nodes on one line) is reported once and ends the loop. No check exercises it.

Size (actual): done; 0; 0; 0; about 200000 bytes read (estimated, not counted).

N1, the patches, `docs_site`, the proposal and the process report are made on the commit of this addendum and recorded in
addendum 2. Decision by the registered rule: **done** for F-1080 if they hold; every other check is met with no amendment.

For the lead: roadmap entries

> F-1080: done

> ADR 1252, 2026-12-21, done (design and checks of ADR 1084): validate_case checks a solid model for free rigid-body motions before any solve with the solver's own check and reports SD001 (static, transient, harmonic), SD101 (modal, not declared analysis.free_free) and SD102 (a part no constraint or load touches); the four models of the acceptance give 6, 3, 6 on the free part only, and nothing, 7 of 7 messages equal the solver's, defaults keep their bits, and the solid schema gains one key with eight pinned digests re-recorded on the maintainer's answers of 2026-12-05 and 2026-12-07.

## Addendum 2: the checks on the commit of addendum 1 (2026-12-21)

On 9cd93a2ef. N1: `git diff --stat 4f5468e80 HEAD` names 29 files, all owned; `validate_case.rs` 1 added, 0 deleted; the only
existing test files that differ are the eight, 12 lines, the digest constants: met. `git apply --check`: 354 patches, 0
refused. `docs_site`: 2 passed, 0 failed. `roadmap_proposals.py check`: "F-1080: todo -> done". `process_report.py --check`:
one failure, `docs/adr/index.md` not current, a generated file left to the lead (rule 9).

Decision by the registered rule: **done** for F-1080. Every check is met with no amendment, and 7 of 7 mutations are caught.

## Addendum 3: the seed sd09 is no longer named .toml (2026-12-21, by the lead)

Written on the merge of the landings, before any push to main. `z3c_solid_files_accepted_and_no_violation` of
`feature_registry_f1112` and `feature_registry_f1113` walks every solid `.toml` file under the crates' tests and expects
each to load. The seed sd09 is refused on purpose (C9), so both tests failed on the merged tree; E1 of this ADR did not name
them, and F-1111's agent found it (ADR 1266). The seed is new in this item and was never on main, so its file is renamed to
`sd09.toml.refused` with its content unchanged, `c9_the_key` reads that name, and
`c10_nothing_is_written` takes both endings, so it still validates the ten seeds. No limit, no expected value and no
existing test changes.
