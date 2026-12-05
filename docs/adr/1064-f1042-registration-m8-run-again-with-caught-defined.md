# ADR 1064: F-1042 registration: mutation M8 run again, with "caught" defined for its catcher sb_convert c7

Status: **REGISTERED 2026-12-05, written before any code of F-1042 under this record and before any run of its checks.**
This record adds no code and no test. It runs again mutation M8 of
[ADR 1000](1000-f1042-registration-wedge6-and-wedge15-elements.md), whose verdict
[ADR 1060](1060-f1042-registration-adr-1000-checks-run-again-unamended.md) could not give in its registered wording. It
defines "caught" in a way the named catcher can meet. Results go in the addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1042-wedge-elements.md` ([the brief](briefs/f1042-wedge-elements.md)) and the lead's choice of option (b)
in ADR 1060's open question 1 (2026-12-05). It follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)),
version 6, rule 13 (a follow-up of an item's miss, registered under the item). Branch `f1042-wedge-elements`; scratch
folder `E:/projects/cfd/w49i-work/f1042-wedge-elements-scratch`.

Size (agent): done; 0; 0; 0; 30000

## Why

ADR 1060 Addendum 1 ran every check of ADR 1000 and met them all. M1 to M7 were caught by their named catchers. M8 made its
catcher `sb_convert` `c7` fail at its prism line. But ADR 1060 defined "caught" as "fails and prints `MISSED`", and `c7`,
an existing test of ADR 0413, prints no such word. The lead took option (b): run M8 again with "caught" defined for `c7`.

## What was read

ADR 1000, ADR 1060 with its Addendum 1, the brief, the rules (version 6), the lead's note. The test
`crates/rcfd-fem/tests/sb_convert.rs`: `expect_cell` (lines 240 to 246) calls `r.expect_err(what)`, and `c7` calls
`expect_cell("prism", from_mesh(&prism), 0, "prism")`. When `from_mesh` returns `Ok(mesh)`, `expect_err` panics with the
message `prism: ` followed by the `Debug` text of the mesh, which begins `SolidMesh {`.

## Design

Nothing new. The code is that of `8d03c7a9114d7e2d45bf68ea0d6b8c68150d90c3`. M8 is ADR 1000's, with its text unchanged: in
`crates/rcfd-fem/src/convert.rs`, `from_mesh_with(mesh, &ConvertOptions::default())` (the body of `from_mesh`) becomes
`from_mesh_with(mesh, &ConvertOptions::with_prisms())`.

**Caught (this record's definition).** M8 is caught when both of these hold:

- the test `c7_prism_pyramid_polyhedron_and_mixed_refused` of `sb_convert` fails (the line `test
  c7_prism_pyramid_polyhedron_and_mixed_refused ... FAILED` and a non-zero exit);
- its failure message shows the assertion the mutation targets, `expect_err("prism")` receiving a mesh: the output contains
  the text `prism: SolidMesh {`.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C0 | a8 | `git diff --stat 8d03c7a9114d7e2d45bf68ea0d6b8c68150d90c3 HEAD -- crates` in the worktree at the run | empty | this record's design (the code is that of 8d03c7a9) | empty | 1 | unchanged default output |
| B1 | a8 | in the worktree, with the scratch folder's `target`: `cargo test -p rcfd-fem --release --test sb_convert`, `-p rcfd-io --test gmsh_shell_solid_f1039`, `--test calculix_f1037`, `--test calculix_same_shape_f1135`, `--test gmsh_samples`, and the `--lib` tests of `rcfd-fem` and `rcfd-io` | 0 failed | the acceptance (a8); rule 2; rule 3 | 0 failed (ADR 1060) | 1 | unchanged default output |
| M8 | a8 | M8 on a fresh `git archive` copy of `8d03c7a9` in the scratch folder (`mut1064/M8/`, no `target` before the run). The guard: the mutated text `from_mesh_with(mesh, &ConvertOptions::with_prisms())` is present in the copy. Then `git diff --no-index --stat` of the copy's `crates/rcfd-fem/src` against the worktree's, a compile (`cargo test --release --target-dir target/mutation -p rcfd-fem --test sb_convert --no-run`), and one run of `cargo test --release --target-dir target/mutation -p rcfd-fem --test sb_convert -- --exact c7_prism_pyramid_polyhedron_and_mixed_refused` | caught as defined above | rule 16; the lead's option (b) | caught (ADR 1060: c7 failed with `prism: SolidMesh {`) | 1 | code verification |

Then `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1154` on
`docs/roadmap/proposals/1064-F-1042.json`, and `python scripts/process_report.py --check`. Only a generated file that is
not current may fail the last.

## Decision rule

Done for F-1042 if M8 is caught as defined above and C0 and B1 are met, with no amendment of this record; partial
otherwise. The other checks and mutations of F-1042 stand as ADR 1060 Addendum 1 recorded them.

## Not covered

As ADR 1000 and ADR 1060. The CalculiX wedges (F-1154 proposed), a solid case key for prisms (F-1155 proposed) and the
type-13 refusal text (a follow-up of the lead).

## Open questions for the maintainer

None.

## Addendum 1 (2026-12-05): results

Run once, as registered, at `4dc67c3c0425c63a6a47c73a36fb0fb8d582fd78` (the commit of this record). The logs are in the
scratch folder (`run1064/`, `mut1064/M8.log`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| C0 | empty | empty | met |
| B1 | 0 failed | `sb_convert` 8 passed, `gmsh_shell_solid_f1039` 8, `calculix_f1037` 6, `calculix_same_shape_f1135` 3, `gmsh_samples` 1, `rcfd-fem --lib` 17 (1 ignored, as before), `rcfd-io --lib` 38; 0 failed | met |
| M8 | caught as defined | the copy had no `target` before the run; the guard found the mutated text once; `git diff --no-index --stat` showed 1 file changed, 1 insertion, 1 deletion; the compile exited 0; `c7_prism_pyramid_polyhedron_and_mixed_refused ... FAILED`, exit 101; the output holds `prism: SolidMesh {` (the panic of `expect_err("prism")` in `sb_convert.rs`, reported at line 242, on a mesh of one Wedge6) | caught |

Deviations: none. Not run: nothing registered.

Size (actual): done; 0; 0; 0; 30000.

**Decision by the registered rule.** M8 was caught as defined, and C0 and B1 were met, with no amendment of this record:
**done**. With ADR 1060 Addendum 1 (every check met, M1 to M7 caught by their named catchers), every check and mutation of
F-1042 now has its verdict in its registered wording.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Status of F-1042: done.

> Note: ADR 1064, 2026-12-05, done: mutation M8 ran again with caught defined for its catcher, and sb_convert c7 failed at expect_err("prism") receiving a Wedge6 mesh; with ADR 1060 (every check of ADR 1000 met unamended on 8d03c7a9, M1 to M7 caught), Wedge6 and Wedge15 and the opt-in prism reading hold every registered check and mutation.

> Follow-up: "Opt-in CalculiX C3D6 and C3D15 reading into Wedge6 and Wedge15"; deps F-1042; acceptance: An opt-in entry of the CalculiX reader reads C3D6 and C3D15 decks into Wedge6 and Wedge15 (mid-edge nodes matched by geometry); the default reader keeps refusing them, so calculix_f1037 r1 and calculix_same_shape_f1135 n3 pass unedited; a deck of prisms gives the mesh of the Gmsh file of the same prisms bit for bit; limits not stated here are registered in the ADR before the run.

> Follow-up: "Solid case key that reads prism meshes through the opt-in wedge entries"; deps F-1042; acceptance: A solid case key, off by default, makes the solid case read its Gmsh mesh with gmsh_solid::read_file_with_prisms; a case without the key keeps its bits (baseline_hashes); a case of prisms with the key solves the cantilever of ADR 1000 W6 within that row's limits; limits not stated here are registered in the ADR before the run.
