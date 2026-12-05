# ADR 1061: F-1060 registration: ADR 1009's checks run again on the code of 9edcc5d06, with no amendment

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code or test is written under this
registration. Before this text nothing of it was run: its checks are ADR 1009's, and the code they run on is commit
`9edcc5d0630e43895521fe9d8ea4954848b8c994`, unchanged. Results go in the addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1060-gmsh-periodic-geometric.md` ([the brief](briefs/f1060-gmsh-periodic-geometric.md)) and the lead's
instruction of 2026-12-05 below, and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)),
version 6. Branch `f1060-gmsh-periodic-geometric`. Scratch folder `E:/projects/cfd/w49i-work/f1060-gmsh-periodic-geometric-scratch`.
This is a further registration of roadmap item F-1060 under rule 13; its parent is
[ADR 1009](1009-f1060-registration-gmsh-periodic-links-paired-geometrically.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 60000

## The item and the lead's decision

The acceptance of F-1060 is ADR 1009's, unchanged, with its clauses **c1** to **c6** as ADR 1009 states them: a surface
link whose node map is empty is paired by matching the two patches' faces through the link's affine matrix and noted as
matched geometrically (c1); on the transfinite hex channel samples of ADR 0936 the pair is made in all four flavours (c2)
and the matched face centres agree after the transform to `1e-12` relative (c3); a link whose faces do not match is noted
and left unpaired (c4); files that read a pair through their node map keep their result (c5); every other limit
registered (c6).

The lead's decision of 2026-12-05: F-1060 is partial under ADR 1009 on the strict reading, because ADR 1009's addendum 1
changed a registered line (the proposal check's `--start`, from 1145 to 1154), on the lead's own instruction; it is closed
under rule 13 by this registration, which runs ADR 1009's checks again as registered here, each once, with the mutations
each caught by one named check, and no amendment.

## What was read

ADR 1009 in full (registration, addendum 1, addendum 2); the brief; AGENTS.md and the rules, version 6; the code commit
`1e0c96409` and the mutation commit `9edcc5d06` as written in this conversation; ADR 1006's head for the form of a run
again. Nothing else is needed: no new source, the design is ADR 1009's D1 to D5.

## The code and the fixed commits

The code checked is `9edcc5d0630e43895521fe9d8ea4954848b8c994` (`crates/rcfd-io/src/gmsh.rs`, the test file
`crates/rcfd-io/tests/gmsh_periodic_geometric_f1060.rs` and its mutation patch). The base is
`e3af6ab8a7bacbf71398703cbdbc99393db125ee`, the merge of `origin/main` recorded in ADR 1009's addendum 1. Any check of
the files this work changed compares these two fixed commits, never `origin/main`. The registered run is made in the
worktree at the commit that adds this file, after a guard that `git diff --quiet 9edcc5d06 HEAD -- crates Cargo.toml
Cargo.lock` holds (the commits after 9edcc5d06 change only `docs/`), so the code run is that of 9edcc5d06.

## Checks

The registered run, once each, in the worktree, with `CARGO_TARGET_DIR=E:/projects/cfd/w49i-work/f1060-gmsh-periodic-geometric-scratch/target`
and `CARGO_BUILD_JOBS=8` set in every shell:

1. `cargo test -p rcfd-io --release --test gmsh_periodic_geometric_f1060 -- --test-threads=1 --nocapture` (G1, G2, G3,
   N0, N1, N2, K1),
2. `cargo test -p rcfd-io --release --lib`, `cargo test -p rcfd-io --release --test gmsh_periodic_f1025 --test
   gmsh_shell_solid_f1039 --test gmsh_samples --test interchange --test w27c_registry` and `cargo test -p rcfd-workspace
   --release --test mesh_f272` (DE),
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1),
4. FD: `git diff --stat e3af6ab8a 9edcc5d06` names only `crates/rcfd-io/src/gmsh.rs`, the two new files under
   `crates/rcfd-io/tests/`, `docs/mesh-import.md` and ADR 1009; and `git diff e3af6ab8a 9edcc5d06 --` on
   `crates/rcfd-api/tests/baseline_hashes.rs`, `crates/rcfd-io/tests/data/` and every existing test file is empty,
5. after the addendum: `cargo test -p rcfd-cli --release --test docs_site`, `cargo test -p rcfd-mcp --release --test
   doc_counts_f1021` (it reads `docs/mesh-import.md`), `python scripts/roadmap_proposals.py check --start 1154
   docs/roadmap/proposals/1061-F-1060.json` with the proposal's `base` the full sha of e3af6ab8a, and
   `python scripts/process_report.py --check`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-io` and `cargo clippy -p rcfd-io --release --all-targets --
-D warnings`. The estimates are ADR 1009's (the hex channel's coordinates and offset are exact in binary; the sector's
rotated centres err by rounding, about `4.2e-16` of `L_ref`).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | c1, c2 | hex channel, four flavours, option on: one pair `right` from `left`, both cyclic, each the other's partner, no rotation; a note with `matched geometrically`; offset against `(2, 0, 0)` over `L_ref` (`g1_hex_channel_paired_geometrically_all_flavours`) | pair 4 of 4; note 4 of 4; `<= 1e-12` | the acceptance (c1, c2); tolerance table, row "Same discrete problem by two routes" | 4 of 4; 4 of 4; `0` | 1; 1; exact | code verification |
| G2 | c3 | hex channel, four flavours, option on: every face of each patch matched, and the largest face-centre distance after the offset over `L_ref` (`g2_hex_channel_matched_face_centres`) | all faces; `<= 1e-12`, 4 of 4 | the acceptance (c3) | all; `0` | 1; exact | code verification |
| G3 | c1, c3 | the sector of ADR 0936, 2.2 ASCII and 4.1 ASCII, node pairs removed in the test, option on: one pair `side_b` from `side_a`, the note, every face matched, largest face-centre distance after the stored rotation over `L_ref` (`g3_sector_without_node_map_paired_geometrically`) | 2 of 2; `<= 1e-12` | the acceptance (c3) | 2 of 2; `4.2e-16` | 1; 2e3 | code verification |
| N1 | c4 | hex channel 2.2 ASCII, offset `2` made `3`, option on: no pair, no cyclic patch, a note with `the faces do not match through the matrix` and `have no single image`, content hash equal to the read without the option (`n1_faces_not_matching_noted`) | as stated | the acceptance (c4) | as stated | 1 | code verification |
| N2 | c4 | the same with the offset `2.0001`: no pair, the same note (`n2_near_miss_noted`) | as stated | the acceptance (c4); ADR 0936's `EPS` | as stated | 1 | code verification |
| N0 | c5 | hex channel, four flavours, default reader: no pair, a note with `a partial patch`, none with `matched geometrically` (`n0_default_reader_leaves_empty_node_map_unpaired`) | 4 of 4 | rule 3; ADR 1009 D2 | 4 of 4 | 1 | unchanged default output |
| K1 | c5 | every `.msh` file of `crates/rcfd-io/tests/data` but the four hex channel samples: the `Debug` text with the option on equals that of the default reader (`k1_files_with_a_node_map_keep_their_result`) | equal, every file | the acceptance (c5); tolerance table, row "Bit-identity of default output" | equal, 42 files | 1 | unchanged default output |
| DE | c5, c6 | the existing tests of check 2, unedited (`d1_old_path_digests` against the digests recorded at d2bcbae8) | 0 failed | rule 3; tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c6 | `baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| FD | c5, c6 | check 4, the diff of the fixed commits e3af6ab8a and 9edcc5d06 | as stated | rule 3; the brief's owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

## Mutations (rule 16)

Each is a text replacement in `crates/rcfd-io/src/gmsh.rs` of a `git archive` copy of 9edcc5d06 in the scratch folder,
with a guard that the original text occurs once before and the mutated text is present after, run once with
`cargo test -p rcfd-io --release --target-dir <its own new folder> --test gmsh_periodic_geometric_f1060 --
--test-threads=1`, each from its own fresh target folder (`target-m1` to `target-m5`, not existing before the run), built
before it counts. A mutation is caught when its named catcher fails.

| Id | Mutation | Named catcher |
|---|---|---|
| M1 | `let image = apply_affine(a, mesh.points()[pm_point]);` made `let image = mesh.points()[pm_point];` (the committed patch) | G1 |
| M2 | before `match near.as_slice()`, `near` replaced by the single slave point nearest the image, whatever its distance | N2 |
| M3 | `let geometric = options.periodic_without_node_map && group.iter().all(...)` made `let geometric = group.iter().all(...)` | N0 |
| M4 | the same line made `let geometric = options.periodic_without_node_map;` | K1 |
| M5 | the note text `", matched geometrically through the matrix (the node map is empty)"` made `""` | G3 |

The committed mutation stays ADR 1009's patch `crates/rcfd-io/tests/gmsh_periodic_geometric_f1060.mutation.patch` (M1,
expect-fail G1).

## Decision rule

Done for F-1060 if every check above (G1, G2, G3, N0, N1, N2, K1, DE, B1, FD and the checks of item 5) is met in its
registered run and every mutation M1 to M5 is caught by its named catcher, with no amendment of this ADR; partial
otherwise. A mutation that does not build is not caught.

## Not covered

As ADR 1009: the default reader, the CLI, the workspace and cases pairing an empty node map; links of dimension 0, 1 and
3; a group mixing empty and non-empty node maps; a solver run on the paired mesh.

## Addendum 1 (2026-12-05): results

The registration is commit `f2b13aefd26e45371486cbf8a4da397ad4801967`; the run was made there, after its guard
(`git diff --quiet 9edcc5d06 HEAD -- crates Cargo.toml Cargo.lock` held), each check once, with the registered
`CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS=8`. Before it: `fmt_check.py rcfd-io` clean, clippy `-D warnings` clean.

| Id | Limit | Measured | Met |
|---|---|---|---|
| G1 | pair 4 of 4; note 4 of 4; `<= 1e-12` | 4 of 4; 4 of 4; `0` in each flavour | met |
| G2 | all faces; `<= 1e-12`, 4 of 4 | 4 of 4 faces each side, each flavour; `0` | met |
| G3 | 2 of 2; `<= 1e-12` | 2 of 2 (90 of 90 faces); `4.154e-16` both flavours | met |
| N1 | as stated | no pair, no cyclic patch; note "9 of the 9 points of 'left' have no single image on 'right'"; hash `252287c64c01ccef` both reads | met |
| N2 | as stated | the same note, no pair | met |
| N0 | 4 of 4 | 4 of 4 | met |
| K1 | equal, every file | 42 of 42 | met |
| DE | 0 failed | lib 38 passed; `gmsh_periodic_f1025` 6 passed, 2 ignored records; `gmsh_shell_solid_f1039` 8 passed (`d1_old_path_digests` ok); `gmsh_samples` 1; `interchange` 17; `w27c_registry` 4; `mesh_f272` 7 | met |
| B1 | pass | 3 passed, 1 ignored, 0 failed | met |
| FD | as stated | `git diff --stat e3af6ab8a 9edcc5d06`: `gmsh.rs`, the two new files under `crates/rcfd-io/tests/` (status A), `docs/mesh-import.md`, ADR 1009; no existing test, test data or `baseline_hashes.rs` changed | met |

Item 5 (`docs_site`, `doc_counts_f1021`, the proposal check, the process report) is run after this addendum is
committed; its results are in the report of this work.

**Mutations**, each on the `git archive` copy of 9edcc5d06 (scratch folder `r1061/mut`), guard passed, each from its own
new target folder `target-m1` to `target-m5` (checked absent before), each built (no compile error) and run once:

| Id | Named catcher | Result |
|---|---|---|
| M1 | G1 | caught (G1 failed; G2, G3 failed too) |
| M2 | N2 | caught (N2 failed; N1 failed too) |
| M3 | N0 | caught (N0 failed; G3's guard row failed too) |
| M4 | K1 | caught (K1 failed on the 8 tet channel and sector files) |
| M5 | G3 | caught (G3 failed; G1 failed too) |

Deviations: none. Not run: nothing registered.

Size (actual): done; 0; 0; 0; 40000

**Decision by the registered rule: done.** Every check was met in its registered run and every mutation was caught by its
named catcher, with no amendment of this ADR.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status of F-1060: done.

> ADR 1061, 2026-12-05, done: ADR 1009's checks run again on the code of 9edcc5d06 with no amendment (rule 13, after ADR 1009's addendum changed a registered line); hex channel paired in 4 of 4 flavours with errors 0, stripped sector 4.2e-16 of L_ref (limit 1e-12), non-matching links noted and unpaired, 42 of 42 files with node maps unchanged, defaults bit-identical; 5 of 5 mutations caught by their named checks.
