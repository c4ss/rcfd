# ADR 1366: F-1100 registration: the canvas's flow category from the regions and the recipe of the mesh file

Status: **REGISTERED 2026-12-22, written before any code of F-1100 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1100-flow-category.md` and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1100-flow-category` at 6cd356cb3 (the base B), scratch folder
`E:/projects/cfd/w49i-work/f1100-scratch`.

Size (agent): done; 0; 0; 0; 200000

## The acceptance, in clauses

- **a1** `flow_category` gives `internal_flow_and_turbomachinery` for a case whose mesh file provides a rotor cell zone with a rotational periodic pair, the reason naming the region.
- **a2** The same for a mesh file that records the family `axial_fan_sector`.
- **a3** Every case that has a category today keeps it and its reason text; the generator test stays for legacy cases. The lead: shown on all shipped cases before and after.
- **a4** The built fan examples get the category of their generator originals.
- **a5** The lead: a case that merely looks like a rotor is a negative control: a zone named rotor without a rotational pair, a pair without a zone.
- **a6** Defaults keep their bits; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What the code says

1. The rule is [ADR 0817](0817-f977-registration-layouts-chosen-by-the-case-category.md) D1, `flow_category` in `crates/rcfd-workspace/src/view.rs`. Its test 9 reads `mesh.source = generator` and `mesh.generator = axial_fan_sector`. The three shipped fan cases never reach it: each has a source of type `rotating_frame`, which test 7 finds first.
   So their built copies already get the same category and text. Test 9 decides for a fan without that source, and there a built copy falls to test 10 or 11 today.
2. A file that `build_mesh` writes for a fan ([ADR 1253](1253-f1096-registration-axial-fan-passage-recipe-landed-on-main.md)) holds the recipe with `steps[0].family`, a cell zone `rotor` over all cells, and the pair `seam_lo` / `seam_hi`, each patch with its `rotation`.
3. `native_mesh::read_recipe` reads the recipe without the mesh. The section `fv/mesh` begins with its patches and zones as JSON, before the points and faces, so the regions can be read without the mesh too.
4. A rotational pair comes from the file (a native file; Gmsh's `$Periodic`) or, for every format, from the case's `mesh.periodic_pairs` ([ADR 1021](1021-f1029-registration-mesh-periodic-pairs-case-key.md)), which joins two patches of the file.
5. The generators of the repository name the zone `rotor`; no other name is special in the code. `mesh.interfaces.<name>.rotor_zone` is a case key that may name any zone.
6. Of the 240 case files and run snapshots under `cases`, `example-projects`, `example-projects-linux`, `bench` and the crates' `tests` folders, 103 name a mesh file, and 16 of those files are in the repository. None of them holds the word rotor.

## Design

- **D1, the place.** The new test stands directly after test 9 and before the free stream. A built fan then takes the same way through the rule as its generator original, for every setting of the case. Everything above it (a second phase, heat, a rotating frame, a mixing plane) decides first, as for the generator.
- **D2, a rotor zone** is a cell zone with at least one cell whose name has the word `rotor`: the name is split at every character that is no letter, and case is ignored. `rotor`, `Rotor`, `fan_rotor` and `rotor-2` are rotor zones; `rotorcraft` and `stator` are not. A zone listed in `mesh.exclude.zones` is no zone of the flow and does not count.
- **D3, a rotational pair** is a patch of the file with a partner and a rotation, or an entry of `mesh.periodic_pairs` that is rotational and whose two patches the file has. A translational pair is none.
- **D4, the family.** A recipe of form 1 with the single step `build` of family `axial_fan_sector` decides by itself, as the acceptance says.
- **D5, the reasons.** `mesh.file provides the cell zone <zone> with the rotational pair <a> / <b>`; for the family `mesh.file records the family axial_fan_sector`, followed by `: the cell zone <zone> with the rotational pair <a> / <b>` where the file has them. The first zone and the first pair in the file's order are named.
- **D6, reading.** A new module `rcfd_api::rotor_region`. For a native file, `native_mesh::read_regions` reads the patches, and the zones with their cell counts, by seeking; the mesh is not loaded and its checksum is not tested. For a mesh recipe (`*.recipe.json`) and a Gmsh file, and for any other file where the case has a rotational pair,
  the case's mesh is built as its run builds it (`sim::build_mesh`). Any other file cannot have a rotational pair and is not read.
- **D7, no answer.** A file that is missing, does not read or lies outside the project gives no region, and the rule goes on as today. No error is added, because the category of a run must not fail on a mesh that was moved since.

What changes for a case that has a category today: a case on a file with a rotor zone and a rotational pair, or of the fan family, which reaches test 10 or 11. It gets the new reason, and in place of `external_aerodynamics` the internal category where it has a free stream. The acceptance's first clause asks for that; no shipped case is one (6 above; K1).
No numerical method, so no published source is needed (rule 4); no vendor document was read.

## Set-ups

F1 to F3 are the shipped fans `cases/axial_fan_sector`, `cases/axial_fan_cgrid` and `example-projects/axial-fan/cases/fan01-passage-upwind.toml`. A built copy has the file that `build_mesh` writes from the case's `mesh.fan`, and `mesh.source = "file"`; everything else stays.
**S** is F1 without its source; on it only tests 9 and later can decide. **M** is F1's built file with its recipe removed, so that only the regions speak; the plants below change M and nothing else, and the case is S.

## Checks

T is `crates/rcfd-workspace/tests/flow_category_regions_f1100.rs`. "Bit" is the row "Bit-identity of default output" of the [tolerance table](../process/tolerances.md). "Today's" means `boundaries: 5 named, none freestream` and the internal category, except where a free stream is planted: the controls carry one, so that a wrong answer changes the category too.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | a3 | every case file and run snapshot of the six folders above: category and reason against `tests/data/flow_category_f1100.tsv`, which the code of B wrote before the run | equal, 240 of 240 | the lead's words; Bit | equal | 1 | unchanged default output |
| C1 | a4 | F1 to F3 as shipped, original and built copy: category and reason | equal, `sources.frame.type = rotating_frame`, 3 of 3 | the acceptance (a4) | equal | 1 | code verification |
| C2 | a2, a3, a4 | F1 to F3 without the source: the original gives `mesh.generator = axial_fan_sector`, the built copy the same category with D5's family text and `rotor`, `seam_lo / seam_hi` | as stated, 3 of 3 | the acceptance (a2, a3); D5 | as stated | 1 | code verification |
| C3 | a2, a3 | F1 without the source, original and built copy, with each of: `energy.enabled`, `mixing_plane.enabled`, a free stream at the inlet | the same category for both, 3 of 3: heat, internal, internal | D1 | as stated | 1 | code verification |
| Z1 | a1 | on S with a free stream: M; M with the zone named `fan_Rotor-2`; M without rotations but with the case's rotational `mesh.periodic_pairs`; a region recipe over M; the repository's Gmsh sector with its volume named `rotor` | internal, D5's region text with that zone and pair, 5 of 5 | the acceptance (a1); D2, D3, D6 | as stated | 1 | code verification |
| N1 | a5 | on S with a free stream: M with the two seams as plain patches; M without zones; M with a translational pair; the zone named `rotorcraft`; the zone without cells; the zone excluded; the recipe of another family; the file missing; the file outside the sandbox | `external_aerodynamics`, `boundaries.inlet.velocity = freestream`, 9 of 9 | the lead's words (a5); D2 to D7 | as stated | 1 | code verification |
| N2 | a5 | the first two plants of N1 on S as it is | today's category and text, 2 of 2 | the lead's words (a5); Bit | equal | 1 | code verification |
| R1 | a1 | `read_regions` of the files of F1 to F3 against the full read: patches, zone names and cell counts; `None` for a Gmsh file and for the first 100 bytes of a native file | equal, 3 of 3; 2 of 2 | D6 | equal | 1 | code verification |
| V1 | a1, a2 | the layout of a run of the example project whose snapshot is F3's built copy without the source: `category`, `rule` and the first panel | internal, C2's text, a mesh panel | ADR 0817 D2, D3 | as stated | 1 | code verification |
| D1 | a3, a6 | `rcfd-workspace`: the unit tests (`--lib`, which hold ADR 0817's R1 and R2) and `build_mesh_axial_fan_f1096`; `rcfd-mcp`: `canvas_layout_f977`, `canvas_view_f976`; `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, `native_mesh_f1087` | 0 failed, files unedited | the acceptance (a3, a6); rule 3 | 0 | 1 | unchanged default output |

**Before the run**: T's ignored test `write_the_shipped_categories` compiles on B too. After the build word it is run once in a `git archive` of B with T copied in, and writes the table of K1 (path, content hash, category, reason), which is committed and not written again. Preparing it is no run of a check.
A reason that quotes the reader's message (`the case of the run does not read`, `...`) is compared to its first parenthesis, because the message names folders. Later a case file whose content has changed is left out of K1 and printed; at the registered run none may be, and at least half of the rows must always remain.

**The registered run**: T once with `--nocapture`, then D1 once, release profile, `CARGO_BUILD_JOBS=2` in every shell, at most two test threads, on the commit that holds code, test and table, after the lead's build word.
Beside it: `rustfmt --check`, clippy of the changed crates with `-D warnings`, `git apply --check` of every `*.mutation.patch`, `docs_site`, the proposal check and `process_report.py --check`. A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

N1, N2, the two foreign files of R1 and K1 are the controls. Mutations, each on a scratch copy, run once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | a rotor zone without a rotational pair is enough | N1, N2 |
| MU2 | a rotational pair without a rotor zone is enough | N1, N2 |
| MU3 | the test stands after the free stream | C3, Z1 |
| MU4 | the family of the recipe is not read | C2 |
| MU5 | a translational entry of the file counts as a pair | N1 |

## Existing tests

None needs an edit: ADR 0817's tests read generator cases and the example projects, whose files hold no rotor zone.

## Decision rule

All rows met: `done` is proposed. A missed row stays as an ignored `*_known_miss` with its cause, and the item is proposed as `partial`. A defective set-up is corrected by an amendment committed before the corrected run, and the old test stays as an ignored record.

## Not covered

- Whether the pair bounds the rotor zone is not tested: a file with a rotor zone and a rotational pair of another block counts. The acceptance asks for both regions, not for their contact.
- A zone that only `mesh.interfaces.<name>.rotor_zone` calls a rotor (such as `wheel`), and a full annulus with a sliding rotor, which has no pair, keep today's category and text.
- The Studio's drawing is not changed: it shows the view it is given.

## Open questions

None for the maintainer. For the lead: D3 counts a pair that the case makes from two patches of the file, because CGNS, Fluent and Exodus files cannot carry one; if "the mesh file provides" is meant strictly, that half and Z1's third set-up go.

## Amendment 1 (2026-12-22, before any compilation and any run): K1 has a test file of its own

- `read_regions` of row R1 does not exist on B, so T cannot compile there. K1 and the writer of its table stand in `crates/rcfd-workspace/tests/flow_category_shipped_f1100.rs` (T2), which uses nothing that B lacks. T2 is what is copied into the archive of B, and it belongs to the registered run, after T.
- K1's row says six folders; the list above has five: `cases`, `example-projects`, `example-projects-linux`, `bench` and the crates' `tests`. The limit is every row of the table, 240 by the count of the tracked files.
- T2 needs a mutation of its own:

| Id | Mutation | Caught by |
|---|---|---|
| MU6 (committed) | any mesh file that exists makes the case a rotor's | K1 (the NACA 0012 cases) |

No limit changes.

## Amendment 2 (2026-12-22, before any compilation and any run): the lead's decision on the pair of the case

The lead decided the open question: a rotational pair that the case makes with `mesh.periodic_pairs` counts, because the CGNS, Fluent and Exodus readers set no rotational pair. D3 stays as written. The reason says which of the two the pair came from, so D5's texts end with it:

- a pair of the file: `... with the rotational pair <a> / <b> of the file`;
- a pair of the case: `... with the rotational pair <a> / <b> of mesh.periodic_pairs.<name>`.

The family's text ends the same way. Where the file has a rotational pair, that one is named. C2, C3, Z1 and V1 look for these texts, Z1's third set-up for `mesh.periodic_pairs.seam`.

Z1 gets a sixth set-up, and its limit becomes 6 of 6: a region recipe over M without its pair, with the pair made by the case. Such a mesh is built with the case's pairs, so the reason must not call that pair the file's. The other limits stay.

The category that can change is to stand in the roadmap note and stands in `docs/mcp-tools.md`: a run of a rotor passage on a mesh file with a free stream, and with no setting that decides earlier, had `external_aerodynamics` and now has `internal_flow_and_turbomachinery`, as its generator original has.

## Addendum 1 (2026-12-23): results

The table of K1 was written once by the code of 6cd356cb3 (a `git archive` with its own target folder): 240 rows, the tracked files and no other, committed in 4c77992ec before the run. Registered run on 4c77992ec: release, `CARGO_BUILD_JOBS=2`, at most two test threads, the target folder of this worktree alone; it compiled without a warning at the first attempt.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K1 | equal, every row | 240 of 240, none left out: 83 internal, 74 structural, 45 general, 30 external, 8 heat transfer | yes |
| C1 | 3 of 3 | 3 of 3, `sources.frame.type = rotating_frame` | yes |
| C2 | 3 of 3 | 3 of 3 | yes |
| C3 | 3 of 3 | 3 of 3 | yes |
| Z1 | 6 of 6 (amendment 2) | 6 of 6; two pairs of the case, four of the file | yes |
| N1 | 9 of 9 | 9 of 9 | yes |
| N2 | 2 of 2 | 2 of 2 | yes |
| R1 | equal, 3 of 3; 2 of 2 | equal, 3 of 3 (7 patches; the zone `rotor` with 13332, 11536 and 4920 cells); 2 of 2 | yes |
| V1 | as stated | as stated | yes |
| D1 | 0 failed, files unedited | 8 programs, 0 failed; `baseline_hashes` 3 passed. `w48v_case_hashes` holds one ignored printing tool, so it checked nothing | yes |

**Mutations**, on a scratch copy with its own target folder; each log names `rcfd-api` and `rcfd-workspace` as compiled there: MU1 by N1 (7 of 9) and N2; MU2 by N1 (4 of 9) and N2; MU3 by C3 and Z1 (0 of 6); MU4 by C2 (0 of 3), and by C3 and V1; MU5 by N1 (8 of 9); MU6 by K1 (222 of 240).
6 of 6 caught, each by the rows named before the run.

**Beside it**: clippy of `rcfd-io`, `rcfd-api` and `rcfd-workspace`, release, all targets, `-D warnings`: clean; `rcfd-api --lib` 169 and `rcfd-io --lib` 40 passed; after the two changes named below the new tests passed again (7, and K1), as did `errors_catalogue_adr0730` (5) and `native_mesh_f1087` (8); twelve test programs of `rcfd-mcp` on the canvas and on `docs/mcp-tools.md`: 0 failed at the end, where `canvas_process_f978` and `structural_run_f990` had first failed because the new target folder held no `rcfd.exe`; `docs_site` 2 of 2; `rustfmt --check` clean; every `*.mutation.patch` applies.

**Deviations**: two changes after the registered run, neither of them to what the code does. The return type of `read_regions` got a name (`native_mesh::Regions`), because clippy calls the written-out one too complex; the mutations ran before that.
The lines in `docs/mcp-tools.md` moved out of the section that `show_view_section_f1007` compares with a fixed text: they had made its `u1_section_otherwise_as_before` fail, which D1 does not list and the wider tests beside it showed. That test passes again, unedited.

**Not run**: the hosted full gate; the Studio's e2e tests, since nothing of the Studio changed.

Actual size: done; 0 further registrations; 0 heavy runs; 0 questions for the maintainer; the bytes read were not measured.

**Decision by the rule: done.** Every row is met and every mutation is caught.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1366, 2026-12-23, done: flow_category gives internal_flow_and_turbomachinery for a case whose mesh file records the family axial_fan_sector, or holds a cell zone with the word rotor in its name together with a rotational periodic pair, of the file or made by the case's mesh.periodic_pairs; the reason names the zone, the pair and which of the two made it. It is tested where the generator axial_fan_sector was, so a built fan has the category of its original, and the generator test stays. All 240 shipped case files and run snapshots keep category and reason (table written by the code before); 9 of 9 look-alikes keep today's (a zone without a pair, a pair without a zone, a translational pair, rotorcraft and others); 6 of 6 mutations caught. What can change: a run of a rotor passage on a mesh file with a free stream, and with no setting that decides earlier, had external_aerodynamics and now has internal_flow_and_turbomachinery, as its generator original has; no shipped case is one.
