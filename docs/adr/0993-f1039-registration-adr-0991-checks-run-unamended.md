# ADR 0993: F-1039 registration: ADR 0991's checks of the mixed surface and volume Gmsh reader, in their corrected form, run as registered with no amendment

Status: **REGISTERED 2026-12-04, written before any code of F-1039 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, `python --version` (3.9.13) and `python -c "import gmsh; print(gmsh.__version__)"` (4.15.2) were run once, and
the numbers below are taken from ADR 0991's Addendum 1, not measured again. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1039-gmsh-shell-solid-unamended.md` ([the brief](briefs/f1039-gmsh-shell-solid-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1039-gmsh-shell-solid-unamended`, at the brief's commit f9e8f3ce (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f1039-gmsh-shell-solid-unamended-scratch`, cargo target folder `target` in it,
used by this work alone. This is a further registration of roadmap item F-1039 (rule 13); its parent is
[ADR 0991](0991-f1039-registration-gmsh-shell-and-solid-import.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 125000

## The item and the lead's decision

The acceptance of F-1039, read from `docs/roadmap.json` with a script (the item's record only), unchanged:

> Every limit not stated here is registered in the ADR before the run. A Gmsh 2.x or 4.1 file whose physical groups mix volumes and surfaces is read into a SolidMesh: the volume elements become solid blocks (Tet4, Tet10, Hex8, Hex20; for Tet10 and Hex20 the file's mid-edge nodes kept, each matched to its edge by geometry), and the linear triangles and quadrilaterals of the surface groups the caller names become Shell3 and Shell4 blocks with an element set of the group's name; every other surface group gives surface and node sets as today. Checks: a Tet10 mesh and a Hex20 mesh written by a registered script with displaced (curved) mid-edge nodes read back with every node at the file's coordinates bit for bit; a straight-sided Tet10 file gives the bits of the Tet4 file read with quadratic = true; a plate of Shell4 and of Shell3 read from a file gives the displacement of the same plate built in the library within 1e-12; shells and solids that share a point share one node; a quadratic surface element on a shell group, an element outside every physical group of a named set and a name used in two dimensions are refused naming the group and the count; every file read today gives the same SolidMesh bit for bit, and the flow reader's Mesh is unchanged (baseline hashes unchanged).

Its gap: "Every clause of F-1039 held in its registered run (ADR 0991) and every mutation was caught, but Amendment 1,
made before any code, corrected C4's Hex8 count (32 to the 16 of the registration's own D7), and the registered rule
gives partial with any amendment."

The lead's decision of 2026-11-30 (in the brief): ADR 0991's checks are run again on main, in their corrected form
(Amendment 1: C4's Hex8 block of 16 elements), registered from the start, limits unchanged, each check run once and the
mutations as registered; no code change; as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0991's clauses are kept: **a1** the read;
**a2** curved Tet10 and Hex20 files read back bit for bit; **a3** a straight-sided Tet10 file gives the bits of the Tet4
file with `quadratic = true`; **a4** Shell4 and Shell3 plates from a file against the library plate within 1e-12; **a5**
shells and solids that share a point share one node; **a6** the three refusals naming the group and the count; **a7**
every file read today unchanged, the flow reader's Mesh unchanged, `baseline_hashes` unchanged. ADR 0991's reading of
"the surface groups the caller names" (the caller of `rcfd_io::gmsh_solid::read_bytes`) and of "an element outside every
physical group of a named set" is kept.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. ADR 0991 in full (the acceptance and
clauses a1 to a7, D1 to D8, the checks C1 to C6, D1, R1, A1, B1, G1, G2, the mutations M1 to M8, the decision rule,
Amendment 1, Addendum 1 with its numbers, the runs after it, the maintainer's answer).
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) in full for the form of an unamended re-run. The test
file on main `crates/rcfd-io/tests/gmsh_shell_solid_f1039.rs` in full (944 lines) and its committed mutation patch
`gmsh_shell_solid_f1039.mutation.patch` (M1); `crates/rcfd-io/src/gmsh_solid.rs` in full (467 lines);
`crates/rcfd-fem/src/convert.rs` lines 378 to 390 (`project_mid_edge_nodes`: a `None` from the closure keeps the node where
it is); the head and `main` of `crates/rcfd-io/tests/data/gen_gmsh_shell_solid_samples.py` (an output folder as its one
argument); ADR 0991's mutation script `mutate.py` in its scratch folder (the eight replacements, used here as they stand);
the [tolerance table](../process/tolerances.md), rows "Bit-identity of default output" and "Same discrete problem by two
routes"; the roadmap record of F-1039 (by a script). `git diff --stat d54b5bc98 HEAD -- crates/` is empty: the library and
the tests on main are those of ADR 0991's merge, unchanged since.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0991's measured number;
1 for counts and exact equalities).

## Design

No design of its own. The design is ADR 0991's D1 to D8; the code is the library on main and the test file on main, none
changed. No new test is written: every clause has a test on main (the table gives the assertion of each). C4's test on
main checks the Hex8 block of 16 elements (line 385, `kinds == vec![("Hex8", 16), ("Shell4", 8), ("Shell3", 8)]`), the
corrected form of Amendment 1, which is registered here from the start. Each test prints every row with `met` or `MISSED`
(`Checks::holds`, line 22) before its one assertion (`Checks::finish`, line 29), so a miss of one row does not hide the
others.

## Checks

The registered run is, once each, in the worktree, with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-io --release --test gmsh_shell_solid_f1039 -- --test-threads=1 --nocapture` (C1 to C6, D1, R1);
2. `cargo test -p rcfd-io --release --lib --test gmsh_samples --test gmsh_periodic_f1025 --test calculix_surface_elements_f1136 --test exodus_f1036` (A1), and `git apply --check crates/rcfd-io/tests/gmsh_periodic_f1025.mutation.patch` (A1);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. `python crates/rcfd-io/tests/data/gen_gmsh_shell_solid_samples.py <scratch>/gen` and the comparison of G2;
5. after the addendum's commit, `git diff --name-status f9e8f3ce HEAD` (G1).

Every limit is ADR 0991's, unchanged (C4's in its Amendment 1 form). Estimates are ADR 0991's measured numbers of its
registered run. The line is that of the call that records the row in `gmsh_shell_solid_f1039.rs`.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2 | the four curved files (Tet10 and Hex20, formats 2.2 and 4.1) read with no shell group: one Tet10 block of 96 or Hex20 block of 16 elements, as many nodes as the `.nodes` list, every corner and mid-edge node at the bits the list gives for its tags, `mid_edge_nodes` the count of mid tags (`c1_curved_mid_edge_nodes_read_back_bit_for_bit`, line 165) | 4 of 4 files with 0 differing nodes | the acceptance (a2, bit for bit) | 4 of 4, 0 | 1 | code verification |
| C2 | a1, a3 | the straight Tet10 file against `upgrade_to_tet10(from_mesh(gmsh::read_file(tet4 file)))`, the straight Hex20 file against `upgrade_to_hex20` of the Hex8 file; `==` and node bits (`c2_straight_quadratic_files_give_the_upgrade_bits`, lines 196 and 212) | 2 of 2 equal | the acceptance (a3); tolerance table, "Bit-identity of default output" | 2 of 2 | 1 | code verification |
| C3 | a1, a4 | the Shell4 and Shell3 plate files read with `["plate"]` (16 or 32 elements, element set `plate`) against the library plate, shell 0.01, E 2e11, nu 0.3, root fixed, tip force (0, 0, 1) N: max abs difference over max abs of the library's displacement (`c3_plates_from_a_file_give_the_library_displacement`, line 321) | `<= 1e-12` for 2 of 2 | the acceptance (a4) | 0 | unbounded (estimate 0) | code verification |
| C4 | a1, a5 | the hand-written mixed files 2.2 and 4.1 with `["skin", "fin"]` and the Gmsh-written one with `["fin"]`: 0 positions with two nodes, 0 shell nodes apart from the solid node at their position, blocks Hex8 16, Shell4 8, Shell3 8 (hand-written) or Tet4 and Shell3 (Gmsh-written), element sets of the file's counts and no surface set of a shell group, `shared_by_position` 3 or 0, `xmin` as the old path's (`c4_shells_and_solids_share_one_node_per_point`, lines 385 and 397) | 3 of 3 files, 0 positions with two nodes, 0 shell nodes apart from the solid node at their position | the acceptance (a5) | 3 of 3, 0, 0 | 1 | code verification |
| C5 | a6 | the 11 texts refused with their words (quadratic surface in a shell group twice, no physical group in 2.2 and 4.1, a name in two dimensions, and the negative controls: named twice, no surface group, in two shell groups, a mid-edge node on another edge's midpoint, Tet4 with Tet10, a 27-node hexahedron) and the 2 controls that read (`c5_refusals_name_the_group_and_the_count`, line 768) | 11 of 11 refused with their words; 2 of 2 controls read | the acceptance (a6, naming the group and the count) | 11 of 11; 2 of 2 | 1 | code verification |
| C6 | a7 | the new reader with no shell group against `from_mesh(gmsh::read_bytes(..))` on the 32 files of d2bcbae8 listed in `gmsh_f1039_old_path_digests.tsv`: equal or refused alike (`c6_new_reader_without_shell_groups_gives_the_old_path`, line 851) | every such file equal or refused alike | the acceptance (a7); rule 3 | 32 (28 equal, 4 refused alike) | 1 | unchanged default output |
| D1 | a7 | the FNV-1a digests of the flow reader's mesh and report and of `from_mesh` of it, for the 32 files, against the table written on d2bcbae8 (`d1_old_path_digests`, line 873) | 32 of 32 equal, both digests | tolerance table, "Bit-identity of default output"; rule 3 | 32 of 32 | 1 | unchanged default output |
| R1 | a1 | the three Gmsh-written quadratic files read with no shell group: one Tet10 or Hex20 block, the file's node count, max abs of the mid-edge node minus its edge's midpoint over the bounding-box diagonal (`r1_gmsh_written_quadratic_files_put_mid_nodes_on_their_edges`, line 932) | 3 of 3; `<= 1e-12` | tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 3 of 3; 3.626e-16 | 2.8e3 | code verification |
| A1 | a7 | `rcfd-io --lib`, `gmsh_samples`, `gmsh_periodic_f1025`, `calculix_surface_elements_f1136`, `exodus_f1036` (their ignored records not run); `gmsh_periodic_f1025.mutation.patch` applies | 0 failed; applies | the acceptance (a7); rule 3 | 0 failed; applies | 1 | unchanged default output |
| B1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | the acceptance (a7, baseline hashes unchanged); rule 3 | pass | 1 | unchanged default output |
| G1 | a7 | `git diff --name-status f9e8f3ce HEAD` names only this ADR and `docs/roadmap/proposals/0993-F-1039.json` (no file of `crates/`, no golden, no test) | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |
| G2 | a2 | the registered script run with an output folder in the scratch folder: the 14 hand-written files equal the committed ones byte for byte, the 4 Gmsh-written ones equal them with CR removed | 18 of 18 equal | tolerance table, "Bit-identity of default output" | 18 of 18 | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7 and the goal of the brief, each made once: `python scripts/fmt_check.py rcfd-io` (the crate whose
tests run; no source of it changes) and `cargo clippy -p rcfd-io --release --all-targets -- -D warnings`, `cargo test -p
rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check --start 1143`
on the proposal file, and `python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

The negative controls are C5's (the six refusals beyond the acceptance's three, and the two controls that must read).

The mutations are ADR 0991's eight, as its script `mutate.py` writes them, against `crates/rcfd-io/src/gmsh_solid.rs` on
main (line numbers of f9e8f3ce). For each, the data of a registered check that reaches the mutated line:

| Id | Mutation (line) | Data that reaches the line | Must be caught by (at least one) |
|---|---|---|---|
| M1 (committed) | match by file order: `(0..xs.len())` to `(k..k + 1)` (line 317) | every quadratic volume file: the shuffled order of the curved and straight files, Gmsh's own order, C5's Tet10 texts | C1, C2, R1 |
| M2 | the file's mid-edge coordinates not applied: the closure given to `project_mid_edge_nodes` returns `None` instead of `coords[m.node]` (line 348) | the curved files | C1 |
| M3 | sharing by position removed: `match by_pos.get(&key(p))` to `match None::<&usize>` (line 396) | the hand-written mixed files, the 3 fin nodes at `x = 2` with tags of their own | C4 |
| M4 | the quadratic-surface refusal removed: the type test of Gmsh types 9, 10 and 16 replaced by `matches!(e.etype, 0)` (line 186) | C5's first two texts | C5 |
| M5 | the two-dimension refusal removed: `count[1].get(name)` to `None` (line 169) | C5's `part` text | C5 |
| M6 | the no-physical-group refusal removed: `no_group.first()` to `None` (line 175) | C5's two no-group texts | C5 |
| M7 | the shell groups' tags kept on the copy for `assemble_tagged`: `strip(&raw, &shell_tags)` to `raw.clone()` (line 86) | the mixed files (`fin` a face of no cell in `build_mesh`) | C4 |
| M8 | the Shell3 block left out of the group's element set: `members[g].extend(..)` only for Shell4 (line 431) | the Shell3 plate and the mixed files | C3, C4 |

They are applied one at a time by ADR 0991's `mutate.py`, copied unchanged to this scratch folder, to one `git archive`
copy of the registration commit (whose `crates/` is main's) in the scratch folder, the source restored after the last,
each built with `--target-dir target/mutation` in the copy (apart from the worktree's target) and the test file
`gmsh_shell_solid_f1039` run once per mutation; the tests that fail and the rows that print `MISSED` are recorded. M1 is
already committed as `crates/rcfd-io/tests/gmsh_shell_solid_f1039.mutation.patch` (`# expect-fail:` on
`c1_curved_mid_edge_nodes_read_back_bit_for_bit`, a test that exists and runs), so no new patch is committed; the patch is
also applied in the copy with `git apply` and its first line's command run there once, and every committed
`crates/*/tests/*.mutation.patch` is checked to apply to the head (`git apply --check`).

## Decision rule

- **done** for F-1039: every clause (a1 to a7: every row C1 to C6, D1, R1, A1, B1, G1, G2 and C5's controls) holds in its
  registered run with no amendment of this registration; the defaults are bit-identical (C6, D1, A1, B1, G1); and each of
  M1 to M8 is caught by at least one of the checks it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause; held by rule 2), a row met only after
  an amendment, a row not run, or a mutation not caught by a check it must be caught by.
- **todo**: the test file could not be run.

## What is not covered

What ADR 0991 lists under "Not covered", unchanged: a solid-case key naming shell groups or keeping the file's mid-edge
nodes (F-1040, the maintainer's answer to ADR 0991 question 1); sections, thicknesses and layups (F-1040); the solver's
refusal of a shell sharing a node with a solid; prisms, pyramids, 27-node hexahedra, quadratic prisms and pyramids, mixed
tetrahedra and hexahedra (refused); quadratic shells; binary files beyond the shared parse; beams and groups of points
and curves.

## Addendum 1: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above is changed. Commits: the registration cad95c30 (alone);
this addendum with the proposal file `docs/roadmap/proposals/0993-F-1039.json`. No library, test, data or patch file was
changed or added, and nothing was amended. Each registered run was made once, at cad95c30, with the scratch folder's
`target`; no limit was changed, no test ignored, skipped or run again. Logs in the scratch folder: `run1.log`,
`run_a1.log`, `run_b1.log`, `g2_gen.log`, `clippy.log`, `mutations.log`, `mut_M1.log` to `mut_M8.log`,
`patch_expect_fail.log`.

`python scripts/fmt_check.py rcfd-io`: 26 target files in 1 batch, exit 0. `cargo clippy -p rcfd-io --release
--all-targets -- -D warnings`: clean.

Run 1, `gmsh_shell_solid_f1039`: 8 passed, 0 failed, 0 ignored; no row printed `MISSED`. Every number equals ADR 0991's
Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 4 of 4 files with 0 differing nodes | Tet10 2.2 and 4.1: 96 Tet10, 225 nodes (file 225), 180 mid-edge nodes (file 180), 0 differing; Hex20 2.2 and 4.1: 16 Hex20, 141 nodes (file 141), 96 mid-edge nodes (file 96), 0 differing | met |
| C2 | 2 of 2 equal | Tet10 straight against Tet4 with `quadratic = true`: equal (225 nodes, 96 elements); Hex20 straight against `upgrade_to_hex20` of Hex8: equal (141 nodes, 16 elements) | met |
| C3 | `<= 1e-12` for 2 of 2 | Shell4: 16 elements, 150 unknowns, max abs u 1.443659e-4, difference 0.000e0; Shell3: 32 elements, 150 unknowns, max abs u 1.458102e-4, difference 0.000e0 | met |
| C4 | 3 of 3 files, 0 positions with two nodes, 0 shell nodes apart | hand-written 2.2 and 4.1: Hex8 16, Shell4 8, Shell3 8, 51 nodes, 0 and 0, `shared_by_position` 3, sets `skin` 8 and `fin` 8, `xmin` as the old path; Gmsh-written: Tet4 755, Shell3 44, 275 nodes, 0 and 0, `shared_by_position` 0, `fin` 44, `xmin` 44 faces with its nodes | met |
| C5 | 11 of 11 refused with their words; 2 of 2 controls read | 11 of 11; 2 of 2 | met |
| C6 | every such file equal or refused alike | 32 files: 28 equal, 4 refused alike | met |
| D1 | 32 of 32 equal, both digests | 32 of 32 | met |
| R1 | 3 of 3; `<= 1e-12` | Gmsh Tet10 2.2 and 4.1: 1139 Tet10, 2128 nodes (file 2128), 3.626e-16; Gmsh Hex20 4.1: 16 Hex20, 141 nodes (file 141), 0.000e0 | met |
| A1 | 0 failed; applies | `rcfd-io --lib` 38 passed; `calculix_surface_elements_f1136` 3; `exodus_f1036` 5; `gmsh_periodic_f1025` 6 (2 ignored records, not run); `gmsh_samples` 1; 0 failed; `gmsh_periodic_f1025.mutation.patch` applies | met |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored, its own) | met |
| G1 | as stated | run after this addendum's commit; its result is in the report to the lead (an ADR is not edited after its commit) | see the report |
| G2 | 18 of 18 equal | 18 of 18: 14 hand-written files byte for byte, 4 Gmsh-written ones with CR removed (Gmsh 4.15.2, Python 3.9.13) | met |

**Mutations** (ADR 0991's `mutate.py`, copied unchanged, on one `git archive` copy of cad95c30, `--target-dir
target/mutation`; each diff one file, one line changed, M8 three lines for one; the test file run once per mutation; the
source restored and compared after the last):

| Id | Must be caught by | Caught by (failing tests; rows that printed `MISSED`) | As registered |
|---|---|---|---|
| M1 | C1, C2, R1 | C1 (4 files refused: `the edge of nodes 1 and 22 has the mid-edge node 54 here and 49 in an earlier element`), C2 (2 differ), R1 (3 refused), C5 (10 of 11) | yes |
| M2 | C1 | C1 (180 and 96 differing nodes) | yes |
| M3 | C4 | C4 (hand-written files: 54 nodes, 3 positions with two nodes, 6 shell nodes apart, `shared_by_position` 0) | yes |
| M4 | C5 | C5 (9 of 11) | yes |
| M5 | C5 | C5 (10 of 11) | yes |
| M6 | C5 | C5 (9 of 11) | yes |
| M7 | C4 | C4 (3 files: `surface group 'fin' has a face that belongs to no cell`), C5 (a control) | yes |
| M8 | C3, C4 | C3 (`element set 'plate' is empty`), C4 (3 files), C5 (a control) | yes |

8 of 8 caught by a check they had to be caught by. The committed patch `gmsh_shell_solid_f1039.mutation.patch` (M1)
applied in the copy with `git apply` and its `# expect-fail:` command run there once: exit 101,
`c1_curved_mid_edge_nodes_read_back_bit_for_bit` FAILED; the source restored after. All 185 committed
`crates/*/tests/*.mutation.patch` files apply to cad95c30 (`git apply --check`).

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1143`, `python scripts/process_report.py
--check` and G1 are run after this addendum is committed; their results are in the report to the lead.

What was not run: the ignored records of `gmsh_periodic_f1025` (2) and `baseline_hashes` (1), as rule 2 holds them.

Size (actual): done; 0; 0; 0; 125000

**Decision by the registered rule: done.** Every row C1 to C6, D1, R1, A1, B1, G2 and C5's controls holds in its one
registered run with no amendment of this registration (G1 is checked after this commit, see the report); the defaults are
bit-identical (C6 32 files, D1 32 of 32 digests, A1, B1); each of M1 to M8 is caught by a check it had to be caught by.
C4 ran in the corrected form of ADR 0991's Amendment 1 (Hex8 16), registered here from the start.

### Open questions for the maintainer

None. No question of scope came up; the solid-case key stays with F-1040 (the answer to ADR 0991 question 1).

### For the lead: roadmap entries

> Status of F-1039: done.

> ADR 0993, 2026-12-04, done: ADR 0991's checks run again on main as registered, C4 in its corrected form (Hex8 16) from the start, no amendment and no change of library or test; curved Tet10 and Hex20 mid-edge nodes read back bit for bit (4 of 4 files), straight quadratic files give the quadratic = true bits (2 of 2), shell plates from a file equal the library's within 0e0 (limit 1e-12), shells and solids share one node (3 of 3 files), 11 of 11 refusals, 32 of 32 old-path digests, baseline hashes pass, 8 of 8 mutations caught (M1 committed as a patch).

## Answers of the maintainer (2026-12-04), written by the lead

No open questions. Merged at 3a9e5287f; F-1039 recorded done.
