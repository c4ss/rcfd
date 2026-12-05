# ADR 1001: F-1028 registration: ADR 0949's checks run again on main unamended, with K2 free of line numbers

Status: **REGISTERED 2026-12-05, written before any code of F-1028 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
`git rev-parse origin/main` gave 8424be61 (the brief's commit, equal to the branch), `df -h /e` gave 482 GB free on E:,
and `git apply --check` of ADR 0949's committed patch (without its first line) passed at 8424be61 ("Hunk #1 succeeded at
1799 (offset 13 lines)"). Every number below that is not a limit is taken from ADR 0949, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1028-node-sets-unamended.md` ([the brief](briefs/f1028-node-sets-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1028-node-sets-unamended`,
at 8424be61. Scratch folder `E:/projects/cfd/w49i-work/f1028-node-sets-unamended-scratch`, with `CARGO_TARGET_DIR` its
`target` and `CARGO_BUILD_JOBS=8`. This is a further registration of F-1028 under rule 13; its parent is
[ADR 0949](0949-f1028-registration-solid-node-sets-by-cylinder-radius-band-and-surface.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 110000

## Checks

ADR 0949's rows with its limits (K1 in the form of its amendment 1, which was written before any run), each run once in
the release profile, and K2 registered anew as K2'' below. The model is ADR 0949's code as merged on main (c83580b5a),
unchanged at 8424be61: `crates/rcfd-api/src/solid_case.rs`, the node set loop of `build`, `selector_errors`,
`select_nodes`, `origin_and_axis` and `axial_radial`. Each test of `crates/rcfd-api/tests/solid_node_set_selectors_f1028.rs`
(T below) prints its rows with `met` or `MISSED` and ends in `ck.done()`, whose one assertion is T line 44; the line of
each test's `ck.done()` at 8424be61 is in the check column. No row is of kind validation: the item claims no agreement
with a measured case. Every limit is exact or a guard far from its estimate, so every margin is 1.

| Id | Clause | Check (test, assertion) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1' | c1, c7 | ADR 0949 K1' (amendment 1): `by` enum and default, the types and defaults of the eight keys, each selector builds, the nine files of `tests/solid_cases/` read (`k1_keys_and_defaults`, T line 178) | 8 of 8 keys; 4 of 4 selectors build; 9 of 9 files read | the acceptance (c1, c7); ADR 0949 K1' | as stated | 1 | code verification |
| K2'' | c1, c5 | the new test below (`k2b_box_by_default_without_line_numbers` of `crates/rcfd-api/tests/solid_node_set_box_default_f1028.rs`, its one assertion) | 9 of 9 files equal in (a), (b) and (c); set-up 14 insertions in 7 files, each inserted set read with `by = "box"` | the acceptance (c1, "default, today's selection"; c5); the tolerance table, row "Bit-identity of default output" (exact) | 9 of 9; 14 in 7 | 1 | unchanged default output |
| B1 | c2 | ADR 0949 B1: the blade's root band, node by node against `hypot(x, y)` (`b1_blade_root_band_node_by_node`, T line 291) | 0 mismatched; guard `>= 1e-9` m; `0 < n < N` | the acceptance (c2); ADR 0949 B1 | 0 of 1921; `1.1e-3` m | 1 | code verification |
| B2 | c1, c2 | ADR 0949 B2: the blade's cylinder, node by node (`b2_blade_cylinder_node_by_node`, T line 312) | 0 mismatched; guard `>= 1e-9` m | ADR 0949 B2 | 0 of 1921 | 1 | code verification |
| G1 | c1 | ADR 0949 G1: the oblique axis and origin, (a) cylinder with `axial`, (b) band, node by node by the test's own route (`g1_oblique_axis_and_origin_node_by_node`, T line 365) | 0 mismatched in (a) and (b); each set neither empty nor all; guards `>= 1e-9` | ADR 0949 G1 | 0 of 729; `3e-5` | 1 | code verification |
| S1 | c3 | ADR 0949 S1: the blade's four surface sets as node sets equal the union of their faces' nodes (`s1_blade_surface_sets_are_the_nodes_of_their_faces`, T line 398) | 4 of 4 equal; 6 nodes per face | the acceptance (c3); ADR 0949 S1 | 4 of 4 | 1 | code verification |
| S2 | c3 | ADR 0949 S2: `solid_blade.msh`, `root` and `wetted` against the file's own groups (`s2_gmsh_surface_sets_match_the_file`, T line 476) | 2 of 2 equal | the acceptance (c3); ADR 0949 S2 | 2 of 2 | 1 | code verification |
| E1 | c4 | ADR 0949 E1: four empty selections, each one diagnostic at its key and the line of that key in its own text (`e1_empty_selections_are_located`, T line 523) | 4 of 4 as stated | the acceptance (c4); ADR 0949 E1 | 4 of 4 | 1 | code verification |
| P1 | c1 | ADR 0949 P1: ten parameter refusals at their key and line (`p1_parameter_refusals`, T line 594) | 10 of 10 | the acceptance (c1); rule 16; ADR 0949 P1 | 10 of 10 | 1 | code verification |
| A1 | c6 | ADR 0949 A1: the schema less the eight keys has F-973's digest `0xa82e677d48228c0a`, the intermediate schema `0xa2522fa6b9efe42a` (`a1_schema_gains_only_the_new_keys`, T line 625) | equal | the acceptance (c6); ADR 0949 A1 | equal | 1 | unchanged default output |
| G2 | c6 | ADR 0949 G2 on the approved golden of main: the five digest files `f616_superelement_case_default_bits`, `solid_case_reduction_keys_f889`, `solid_case_nonlinear_default_bits_f973`, `solid_case_fan_blade_f593`, `solid_case_hyperelastic_f621` | 0 failed | rule 3; ADR 0949 G2 and its answers of 2026-12-04 | 0 failed | 1 | unchanged default output |
| DE | c5, c7 | ADR 0949 DE: `rcfd-api` `--lib` and the named files `sb_solid_case`, `si_solid_case`, `si_solid_case_default_bits`, `feature_registry_f1108`, `native_mesh_f1087`, all unedited | 0 failed | rule 3; the acceptance (c5, c7) | 0 failed | 1 | unchanged default output |
| BH | c5 | `baseline_hashes`, the file unedited | pass | rule 3 | pass | 1 | unchanged default output |
| N1 | c5, c7 | `git diff --stat 8424be61 <head>` names only this ADR, the new test file and `docs/roadmap/proposals/1001-F-1028.json`; the committed patch passes `git apply --check` without its first line at the head | none else; applies | rule 2; rule 3; rule 9 | none else; applies | 1 | unchanged default output |

The two ignored records `k2_box_by_default_known_miss` and `k2_box_by_default_lines_kept_known_miss` of T stay ignored,
unedited and not run (rule 2).

**K2'', defined so that it cannot depend on a line number of a source file.** No test on main checks c1's "default,
today's selection" on the files without depending on line numbers (K2 and K2' are ignored records), so this work writes
one new test file, `crates/rcfd-api/tests/solid_node_set_box_default_f1028.rs` (header `ADR 1001`, `F-1028`), its only
code. For each of the nine files of `crates/rcfd-api/tests/solid_cases/` in name order, read with its `base_dir` there:
the text as it is (O) and the same text with one line `by = "box"` inserted after each line that starts with
`[node_sets.` (W), as K2 made it. Let `shift(L)` be `L` plus the number of `[node_sets.` header lines of O at lines before
`L`: the line of W that holds O's line `L`. Each text is read (`SolidCase::parse_toml_in`), built and run (`run`); then

- (a) the node sets of the two built models are equal, by name and members, and not empty (as K2);
- (b) if both runs give a report: the reports' JSON texts, with `outputs` removed, are equal (as K2); if both give
  diagnostics (at read, build or run): the lists of `(path, message)` are equal in order, the line left out;
- (c) for diagnostics: each line of W's list equals `shift` of the line of O's at the same place (`None` to `None`): the
  line numbers are read from the two texts the test itself made, not from any source file of the repository.

A file whose two texts end differently (one a report, the other diagnostics) is not equal. Set-up conditions, checked by
the same test: the number of insertions is 14 in 7 files (counted beforehand with `grep -n node_sets` on the nine files:
`box_exact_bounds` 4, `cantilever_hex8`, `cantilever_tet10`, `cantilever_tet10_amg`, `cantilever_tet10_amg_1e8`,
`gmsh_uniaxial`, `gmsh_uniaxial_v22` 2 each; `bar_hex8` and `cantilever_f381_hex8` have none and their two texts are
identical), and W parsed as TOML holds `by = "box"` in every `[node_sets.*]` table. Expected from ADR 0949 addendum 1:
eight files run to a report and `cantilever_tet10_amg` is refused at run time with one diagnostic at the line of `[solver]`
(46 in O, 48 in W, `shift(46) = 48`). The test prints each file's two digests and its outcome before its one assertion.

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1028-node-sets-unamended-scratch\target` and `CARGO_BUILD_JOBS=8`, on the
commit that adds the new test file (nothing of the library changes):

0. before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D
   warnings`;
1. `cargo test -p rcfd-api --release --test solid_node_set_selectors_f1028 --test solid_node_set_box_default_f1028 --
   --test-threads=1 --nocapture` (K1', B1, B2, G1, S1, S2, E1, P1, A1, K2'');
2. `cargo test -p rcfd-api --release --lib` (DE);
3. `cargo test -p rcfd-api --release --no-fail-fast --test sb_solid_case --test si_solid_case --test
   si_solid_case_default_bits --test feature_registry_f1108 --test native_mesh_f1087 --test
   f616_superelement_case_default_bits --test solid_case_reduction_keys_f889 --test
   solid_case_nonlinear_default_bits_f973 --test solid_case_fan_blade_f593 --test solid_case_hyperelastic_f621` (DE, G2);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (BH);
5. after the proposal commit: N1 (`git diff --stat 8424be61 HEAD`, and `git apply --check` of the patch without its first
   line); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1144
   docs/roadmap/proposals/1001-F-1028.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

**Defaults (rule 3).** No library code, existing test, golden, hash table or `baseline_hashes.rs` is touched; the files
this work commits are this ADR, the new test file and the proposal file. K2'', A1, G2, DE, BH and N1 are the bit-identity
checks.

## Negative controls and mutations (rule 16)

P1, E1, the guards of B1, B2 and G1 and K2'''s set-up conditions are the negative controls. ADR 0949's M1 to M7, and M8
for K2'', each once on a `git archive` copy of the commit that adds the new test file, in
`E:/projects/cfd/w49i-work/f1028-node-sets-unamended-scratch/mut`, made a git repository there so that `git diff --stat`
is shown before each run (one file, one line changed) and the tree reset after it, with `--target-dir target/mutation`.
Each mutant runs `cargo test -p rcfd-api --release --target-dir target/mutation --test solid_node_set_selectors_f1028
--test solid_node_set_box_default_f1028 -- --test-threads=1` (both files whole; the records stay ignored). The committed
patch (M2) is on main; none is added. The exact texts, all in `crates/rcfd-api/src/solid_case.rs` (S), located by their
text, which occurs once in S unless the function is named:

- **M1** (`origin_and_axis`) `(o, [a[0] / n, a[1] / n, a[2] / n])` becomes `(o, a)`. Reach: every cylinder and band
  selection; only G1 gives an axis whose length is not 1 (`[1, 2, 2]`, length 3), so `h` and `r` are three times too large
  there. Catcher: G1.
- **M2** the committed patch `solid_node_set_selectors_f1028.mutation.patch`: `r_min <= r && r <= r_max` becomes
  `r_min <= r * r && r * r <= r_max`. Reach: every band; B1's band selects by `r^2` (about `5e-4`), which lies below
  `r_min`. Catcher: B1 (the patch's `# expect-fail:` command is that test; here the whole files run).
- **M3** (`select_nodes`) `return mesh.surface_set_nodes(s).map_err(|_| {` becomes `return
  mesh.surface_set_nodes(s).map(|v| { let c: std::collections::BTreeSet<usize> = mesh.surface_set(s).unwrap().iter().flat_map(|&f| mesh.face_nodes(f).into_iter().take(3)).collect(); v.into_iter().filter(|i| c.contains(i)).collect() }).map_err(|_| {`
  (only the first three nodes of each face, the corners of a Tet10 face by `TET10_FACES` of `crates/rcfd-fem/src/mesh.rs`).
  Reach: every surface selection; S1's blade faces are Tet10. Catcher: S1.
- **M4** (`select_nodes`) its `if nodes.is_empty() {` becomes `if false && nodes.is_empty() {`. Reach: E1's first two
  texts, whose selection is empty; `add_node_set` then refuses the empty list at `node_sets.far`, not at `.radius` or
  `.r_min`. Catcher: E1.
- **M5** `Some((h0, h1)) => h0 <= h && h <= h1,` becomes `Some(_) => true,`. Reach: only G1 (a) gives `axial`. Catcher: G1.
- **M6** `let o = if o.len() == 3 { vec3_of(&o) } else { [0.0; 3] };` becomes `let o = if false && o.len() == 3 {
  vec3_of(&o) } else { [0.0; 3] };`. Reach: G1 (origin `[0.1, -0.2, 0.3]`) and E1's first text. Catcher: G1.
- **M7** `let a = if a.len() == 3 { vec3_of(&a) } else { [0.0, 0.0, 1.0] };` has `[0.0, 0.0, 1.0]` replaced by
  `[1.0, 0.0, 0.0]`. Reach: B1, B2 (no axis given). Catcher: B1 and B2.
- **M8** (`build`) `if str_at(v, "by") != "box" {` becomes `if self.given(&format!("node_sets.{name}.by")) {`, so that a
  set that names `by = "box"` takes the selector path (a band of `r_min = r_max = 0`, the nodes on the z axis) while a set
  without `by` keeps the box. Reach: the 14 sets of W in K2'' and the first text of K1'. Catcher: K2'' (and K1').

| Id | Expected to be caught by |
|---|---|
| M1 | G1 |
| M2 | B1 |
| M3 | S1 |
| M4 | E1 |
| M5 | G1 |
| M6 | G1 |
| M7 | B1, B2 |
| M8 | K2'' |

## Decision rule

Done for F-1028 if every row of the checks table holds in its one registered run with no amendment of this ADR, the
defaults are bit-identical (K2'', A1, G2, DE, BH, N1) and each of M1 to M8 is caught by a registered check; partial
otherwise. A mutation that does not compile, or a run not made for lack of disk space, is not a run and makes the item
partial. A check that misses is recorded as a miss with its cause and is not run again; if it can only be corrected by an
edit of an existing test, the work stops there and reports.

## Not covered

As ADR 0949: node sets of a flow mesh, recipes and `define_region` (F-1027); element or surface sets by these selectors;
an `axial` limit on the band; the Studio, the CLI and the MCP tools. No open question of scope was found before the run.
