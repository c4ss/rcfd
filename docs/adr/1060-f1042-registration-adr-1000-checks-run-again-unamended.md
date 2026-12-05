# ADR 1060: F-1042 registration: the checks of ADR 1000 run again, unamended, on the code of 8d03c7a9

Status: **REGISTERED 2026-12-05, written before any code of F-1042 under this record and before any run of its checks.**
This record adds no code and no test: it runs again the checks of [ADR 1000](1000-f1042-registration-wedge6-and-wedge15-elements.md)
on the code that ADR's Addendum 2 measured, with every reference fixed here, so that no amendment stands between the
registration and the run. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1042-wedge-elements.md` ([the brief](briefs/f1042-wedge-elements.md)) and the lead's note of 2026-12-05,
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6, rule 13 (a follow-up of an
item's miss, registered under the item). Branch `f1042-wedge-elements`; scratch folder
`E:/projects/cfd/w49i-work/f1042-wedge-elements-scratch`, cargo target folder `target` in it.

Size (agent): done; 0; 0; 0; 60000

## Why

The lead ruled F-1042 partial under ADR 1000 on the strict reading: (1) ADR 1000's Addendum 1 changed registered
references (G1's comparison commit), on the lead's instruction, which is still an amendment; (2) the mutations M1 and M2
were not caught by every check their rows named (M1 was not seen by W4 and W5, M2 not by W4 and W5). The lead takes ADR
1000's questions 2 (a) and 3 (a) on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always): the CalculiX reader keeps refusing wedges (a follow-up), and the W6 limits keep ADR 1000's estimate as their
source.

## What was read

ADR 1000 in full, with its Addenda 1 and 2; the brief; the rules (version 6); the lead's note. The code is that of commit
`8d03c7a9114d7e2d45bf68ea0d6b8c68150d90c3` (ADR 1000's code commit `715478f2` and its committed mutation patch). No source
outside the repository is used.

## Design

Nothing new. The checks, their tests, their inputs and their limits are those of ADR 1000 (section "Checks"), on the code of
`8d03c7a9`: the tree `crates/` of the commit that holds this record and of every later commit of this work equals that of
`8d03c7a9` (check C0). The run of spaces in the type-13 refusal text of `crates/rcfd-io/src/gmsh_solid.rs` stays as it is;
the lead enters it as a follow-up.

Set-up, before the checks: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` with the scratch folder's
`target`. A failure of it is recorded and stops the run.

Fixed commits: base `41fab0a0f6defa428ff4238e451b0bce39dfc936` (the merge of origin/main of ADR 1000's Addendum 1), code
`8d03c7a9114d7e2d45bf68ea0d6b8c68150d90c3`.

## Checks

Every check runs once, in the release profile, in the worktree at the commit that holds this record (its `crates/` equal to
`8d03c7a9` by C0), with `CARGO_TARGET_DIR` the scratch folder's `target`. Test files: `crates/rcfd-fem/tests/sb_wedge_f1042.rs`
and `crates/rcfd-io/tests/gmsh_wedge_f1042.rs` (ADR 1000), run whole. The estimates are ADR 1000 Addendum 2's measurements
of the same code (the tests are deterministic).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C0 | a8 | `git diff --stat 8d03c7a9 HEAD -- crates` is empty at the run | empty | this record's design (the code measured is that of 8d03c7a9) | empty | 1 | unchanged default output |
| Q0 | a3, a4 | ADR 1000 Q0 (`q0_wedge_rules_integrate_their_degrees`) | relative error `<= 1e-14` | ADR 1000 Q0 (the acceptance's 1e-14) | 5.2e-16 | 19 | code verification |
| W1 | a1 | ADR 1000 W1 (`w1_sum_to_one_and_zero`) | `<= 1e-14` absolute | the acceptance (a1) | 1.8e-15 | 5.6 | code verification |
| W2 | a1 | ADR 1000 W2 (`w2_kronecker_at_the_nodes`) | `<= 1e-14` absolute | the acceptance (a1) | 0 | unbounded (estimate 0) | code verification |
| W3 | a2 | ADR 1000 W3 (`w3_derivatives_against_central_differences`) | `<= 1e-7` absolute | the acceptance (a2) | 1.4e-11 | 7000 | code verification |
| W4 | a3 | ADR 1000 W4 (`w4_stiffness_symmetry_rank_rigid_motions`) | symmetry `<= 1e-13`; rank 12 and 39; rigid motions `<= 1e-11` | the acceptance (a3) | 2.0e-16; 12 and 39; 6.3e-16 | 500; 1; 1.6e4 | code verification |
| W5 | a4 | ADR 1000 W5 (`w5_patch_test_six_strains`) | `<= 1e-10` | the acceptance (a4) | 6.3e-15 | 1.6e4 | code verification |
| W6 | a5 | ADR 1000 W6 (`w6_cantilever_against_beam_theory`) | relative `<= 2e-2` (Wedge15), `<= 5e-2` (Wedge6) | ADR 1000 W6's estimate, kept by question 3 (a) on the maintainer's standing instruction of 2026-11-26 | 6.4e-5; 7.3e-3 | 315; 6.9 | code verification |
| R1 | a6 | ADR 1000 R1 (`r1_prism_files_read_as_wedge6`) | 4 of 4; volume and areas relative `<= 1e-12` | the acceptance (a6); the tolerance table, row "Same discrete problem by two routes" | 4 of 4; 3.3e-16 | 3000 | code verification |
| R2 | a6 | ADR 1000 R2 (`r2_gmsh_wedge_files`) | 3 of 3 equal, 0 differing nodes | the acceptance (a6); ADR 0991 C1 and C2 | 3 of 3 | 1 | code verification |
| R3 | a7 | ADR 1000 R3 (`r3_pyramids_refused_with_ids_and_count`) | 4 of 4 refused with their words | the acceptance (a7) | 4 of 4 | 1 | code verification |
| B1 | a8 | `cargo test -p rcfd-fem --release --test sb_convert`, `-p rcfd-io --test gmsh_shell_solid_f1039`, `--test calculix_f1037`, `--test calculix_same_shape_f1135`, `--test gmsh_samples`, the `--lib` tests of `rcfd-fem` and `rcfd-io` | 0 failed | the acceptance (a8); rule 2; rule 3 | 0 failed | 1 | unchanged default output |
| B2 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| G1 | a8 | `git diff --name-status 41fab0a0f6defa428ff4238e451b0bce39dfc936 8d03c7a9114d7e2d45bf68ea0d6b8c68150d90c3` names only the files of ADR 1000 D5 to D8, its two test files and its mutation patch, and ADR 1000 itself | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |

Then: fmt (`python scripts/fmt_check.py rcfd-fem` and `rcfd-io`) and `cargo clippy -p rcfd-fem -p rcfd-io --all-targets
-- -D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start
1154` on `docs/roadmap/proposals/1060-F-1042.json` and `python scripts/process_report.py --check`, where only a generated
file that is not current may fail.

## Mutations (rule 16)

ADR 1000's mutations, unchanged in their text, each with one named catcher. Each runs once on its own fresh `git archive`
copy of `8d03c7a9` in the scratch folder (`mut1060/<id>/`), with its own fresh target folder (`--target-dir target/mutation`
inside that copy, absent before the run), after a guard that the mutated text is present in the copy and a
`git diff --no-index --stat` of the mutated sources against the worktree's; it is compiled first (`--no-run`), then the named
catcher runs once by its exact test name. Caught means that test fails and prints `MISSED` for its row.

| Id | Mutation | Data that reaches the line | Named catcher |
|---|---|---|---|
| M1 | Wedge15 corner function: the term `- L_i (1 - zeta^2) / 2` given the sign `+` (the committed patch) | every Wedge15 evaluation | W1 (`sb_wedge_f1042` `w1_sum_to_one_and_zero`) |
| M2 | Wedge6 `dN/dzeta` without its factor `1/2` | every Wedge6 evaluation | W3 (`sb_wedge_f1042` `w3_derivatives_against_central_differences`) |
| M3 | the collapsed triangle rule without its Jacobian `(1 - u)` | every wedge integral | Q0 (`sb_wedge_f1042` `q0_wedge_rules_integrate_their_degrees`) |
| M4 | ADR 1000 D6: the top nodes rotated by one (`n[3..6].rotate_left(1)`) | every prism of the R1 files | R1 (`gmsh_wedge_f1042` `r1_prism_files_read_as_wedge6`) |
| M5 | `ConvertOptions::prisms` ignored (`if options.prisms && false`) | the R1 and R2 files | R1 (`gmsh_wedge_f1042` `r1_prism_files_read_as_wedge6`) |
| M6 | the pyramid refusal lists the first id only and counts 1 | R3's pyramid meshes | R3 (`gmsh_wedge_f1042` `r3_pyramids_refused_with_ids_and_count`) |
| M7 | the Wedge15 mid-edge nodes taken in the file's order (`j = k`), not by geometry | the shuffled Wedge15 files | R2 (`gmsh_wedge_f1042` `r2_gmsh_wedge_files`) |
| M8 | `from_mesh` given `ConvertOptions::with_prisms()` | the existing `c7` | B1 (`sb_convert` `c7_prism_pyramid_polyhedron_and_mixed_refused`) |

The committed patch of ADR 1000 (`crates/rcfd-fem/tests/sb_wedge_f1042.mutation.patch`, M1, its `expect-fail` line naming
`w2_kronecker_at_the_nodes`) stays as it is; the lead's push script runs it.

## Decision rule

Done for F-1042 if every check above is met in its registered run and every mutation is caught by its named catcher, with
no amendment of this record; partial otherwise.

## Not covered

As ADR 1000: the CalculiX reader's C3D6 and C3D15 (question 2 (a): a follow-up), Exodus wedges, pyramids, 18-node prisms,
wedges in the VTK output, the solid case file and the shell, cyclic, rotating, contact and nonlinear paths; the type-13
refusal text (a follow-up of the lead).

## Open questions for the maintainer

None.
