# ADR 1333: F-1256 registration: the nodal stress per material in a plain static solid case

Status: **REGISTERED 2026-12-22, written before any code of F-1256 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-22. The item has no brief of its own; it follows from
[ADR 1280](1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md) (Q1, follow-up 3), whose brief is `docs/adr/briefs/f1121-solid-set-rigid.md` ([the brief](briefs/f1121-solid-set-rigid.md)).
Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1255-f1256-solid-small` on e35cf29f3 ("the base"), shared with F-1255 (ADR 1334). Scratch folder
`E:/projects/cfd/w49i-work/f1255-scratch`.

Size (agent): done; 0; 0; 1; 150000

## What was read

F-1256 on the roadmap; ADRs 0277, 0278, 0438, 1280; `rcfd-fem` `recover.rs` and `model.rs` (`material_indices`), `rcfd-post` `solid_output.rs`, `rcfd-api` `solid_case.rs` (`run`, `report_json`),
`rcfd-workspace` `solid_run.rs`; the tests that call `nodal_average`. No external source: the item is a rule for an average, and its closed forms are Hooke's law for one axis. Nothing was run.

## Why it is refused today

`solid_fields` averages the stress at the nodes with `nodal_average(.., None)`, which refuses a node whose elements have different materials: across an interface the stress along the interface jumps, and a mean of the
two sides belongs to neither. The refusal ends the run after the solve, before the report and the `.vtu`.

## Design

- **D1.** `rcfd_fem::recover::nodal_average_per_material(model, field, values)`: for every node one average per material that meets there, each over the elements of that material alone and weighted by their
  volumes, in the order of the material tables. Materials count as the same when they are equal, as in `nodal_average` (two tables with equal values average together).
- **D2. One value per node in the files.** The point arrays of the `.vtu` and the report have one value per node. At a node where materials meet it is **the average of the material with the largest von Mises stress**;
  with equal values, the first in the order of the tables. The principal stresses and directions are those of the same tensor. The reason: the largest nodal stress of the report is then never less than the one a
  run of each material alone would show, and no value is a mixture. The order of the elements does not enter. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).
- **D3.** `solid_fields` takes D1 and D2 in place of `nodal_average`. A node of one material has the same sums in the same order, so its bits do not change; a case that runs today has no other nodes.
- **D4.** `nodal_average` keeps its refusal (`sb_recover.rs`, X4, expects it), and `[fatigue]` keeps it with it: a life needs the curve of one material.
- The element stress (cell array, `element_von_mises_max`) was always of one material and does not change. `docs/solid-case-file.md` states D2.

## Arithmetic

With Poisson ratios zero and one axis, `sigma = E du/dx`; linear Hex8 elements hold these fields exactly.

1. **In series.** Bar 2 x 1 x 1 along x, `E_1` = 2e11 for x < 1, `E_2` = 7e10 beyond, clamped at x = 0, traction `t` = 1e6 at x = 2. Every element has `sigma_xx = t`, the rest 0; `u(x) = t x/E_1` up to 1, then
   `t/E_1 + t (x - 1)/E_2`. The stress does not jump, so this bar does not tell averages apart.
2. **In parallel.** The same body pulled along y: `u_y` = 0 at y = 0 and `d` = 1e-6 at y = 1, no other hold but the rigid motions in x and z (`u_x` = 0 at x = 0, `u_z` = 0 at z = 0). Strain `d` everywhere, `sigma_yy = E_i d`:
   2e5 and 7e4 Pa. At the interface x = 1 the per-material averages are these two, D2 shows 2e5. One average over both, with equal volumes, would give 1.35e5: 32.5 % less.

## Checks

`crates/rcfd-api/tests/solid_case_two_materials_f1256.rs`; the cases are run from their texts by `run_solid_case_any`. Clauses: a1 it writes the files, a2 per material, a3 the closed form, a4 the bytes.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | a1 | the bars of Arithmetic 1 and 2 run; `report.json` and the `.vtu` are there | both | the acceptance | both | exact | code verification |
| E1 | a3 | in series: the largest difference of any element stress component to `t` or 0, over `t` | <= 1e-9 | the acceptance | 1e-13 | 1e4 | code verification |
| E2 | a3 | in parallel: the same against `E_i d`, over `E_1 d` | <= 1e-9 | the acceptance | 1e-13 | 1e4 | code verification |
| E3 | a3 | in series: the displacement at the nodes against its closed form, over its largest value | <= 1e-9 | tolerance table, "agreement with a closed form" | 1e-13 | 1e4 | code verification |
| A1 | a2 | in parallel: the nodal stress at every node: `E_1 d` for x <= 1, `E_2 d` beyond, over `E_1 d`; `von_mises_max` of the report against `E_1 d` | <= 1e-9 | the acceptance; D2 | 1e-13 | 1e4 | code verification |
| A2 | a2 | in parallel: at the interface nodes `nodal_average_per_material` gives two values, `E_1 d` and `E_2 d`, elsewhere one | <= 1e-9 | D1 | 1e-13 | 1e4 | code verification |
| A3 | a2 | in parallel with the two tables' names exchanged, so that their order is reversed: the nodal arrays | equal bits | D2 | equal | exact | code verification |
| N1 | a2 | negative control of A1: at the interface the mean over both materials, made by the test from the two values of A2, against `E_1 d` | >= 0.3 | Arithmetic 2 | 0.325 | 1.08 | code verification (negative control) |
| B1 | a4 | one material in one table, and in two tables with equal values: `nodal_average_per_material` against `nodal_average`, on a sheared Hex8 box with Poisson ratio 0.3 | equal bits | the acceptance; rule 3 | equal | exact | unchanged default output |
| B2 | a4 | unedited: `sb_recover`, `sa_estimate_default_bits` (`rcfd-fem`); `sb_solid_output`, `f1191_beam_vtu_text`, `si_beam_output_bytes`, `si_shell_output_bytes` (`rcfd-post`); `sb_solid_case`, `si_solid_case`, `si_solid_case_default_bits`, `solid_case_part2_f435`, `solid_case_fatigue_fields_f533`, `solid_case_excluded_sets_f1120`, `solid_case_load_only_f1122` (`rcfd-api`); `solid_run_f990` (`rcfd-workspace`); the lib tests of the four crates | 0 failed | the acceptance; rule 7 | 0 | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` of the crates touched, `docs_site`, every tracked `*.mutation.patch` applies, the proposal check, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | rule 7 | met | exact | code verification |

Two ignored records (`solid_case_excluded_sets_f1120.rs` `u1`, `solid_case_load_only_f1122.rs` `w1`) say in their reason that this refusal stops them. They are not edited; run by hand they would now pass.

**Mutation** (committed as `solid_case_two_materials_f1256.mutation.patch`): MU1, D2 takes the smallest von Mises stress. Must be caught by A1.

## Decision rule

**Done** if every row holds on one commit and the mutation is caught; **partial** otherwise.

## Not covered

Shells (their stresses are per element). `[fatigue]` with two materials (D4). The per-material values as arrays of their own in the `.vtu`. A better stress at an interface than the volume-weighted average.

## Amendment 1, 2026-12-22: the weights with unequal volumes

Written after the first run, in which every row was met, and before the run of this row. All elements of the bars and of B1 have one volume, and the existing test of the weights (`sb_recover` X3) is on `nodal_average` alone,
so nothing shows that D1 weighs by volume. No limit is changed; a check is added:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B3 | a2 | the body with its inner nodes moved, so that the element volumes differ by more than 10 %, two materials with Poisson ratio 0.3 under a displacement that is not linear: at every node the averages of D1 against `nodal_average` over `left` and over `right` | equal bits | the acceptance ("averaged per material") | equal | exact | code verification |

## Addendum 1: results, 2026-12-22

Release profile, on c4975335d of `f1255-f1256-solid-small` (with F-1255). Every row was met at the first run; B3 was added after it (Amendment 1) and run once, on
`f1256-static-materials-meet`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| W1 | both files | both, for the three cases run | yes |
| E1 | 1e-9 | 9.3e-16 | yes |
| E2 | 1e-9 | 1.5e-16 | yes |
| E3 | 1e-9 | 1.2e-15 | yes |
| A1 | 1e-9 | nodes 1.2e-15; report 1.2e-15 | yes |
| A2 | 1e-9; two values at the interface | 1.2e-15; 9 nodes with two values, the others one | yes |
| A3 | equal bits | 855 of 855 values | yes |
| N1 | >= 0.3 | 0.3250 | yes |
| B1 | equal bits | 45 of 45 nodes with one table, 45 of 45 with two equal ones | yes |
| B3 | equal bits | 45 of 45 nodes; largest volume 1.158 times the smallest | yes |
| B2 | 0 failed | 0 in the files named and the lib tests of the four crates | yes |
| Q1 | as stated | fmt and clippy clean, `docs_site` 2 of 2, every mutation patch applies, the proposal check passes, the process report names only `docs/adr/index.md` | yes |

Mutation MU1: caught by A1 (6.5e-1 against 1e-9).

**Alone.** So that F-1256 can land first, branch `f1256-static-materials-meet` holds it without F-1255. There the item's four tests, `sb_solid_case`, `si_solid_case_default_bits`, `si_solid_case_dynamic` and
`solid_case_rigid_region_f1121` (green, since `[transient]` still refuses) pass and clippy is clean; the other files of B2 and `docs_site` were run on the joint branch only.

Deviation: B3 moves all nodes of the body, not only the inner ones.

Size (actual): done; 0; 0; 0; not measured

**Decision by the rule: done.**

### For the lead: roadmap entries

Status proposed: done, in `docs/roadmap/proposals/1333-F-1256.json`. No follow-up.

> ADR 1333, 2026-12-22, done: a static solid case whose materials share nodes writes its report and .vtu instead of being refused. The nodal stress is averaged over each material alone; where materials meet the files show the one whose average has the largest von Mises stress, the first table if equal (documented on the case page). Two-material bars in series and in parallel: every element stress equals the closed form to 9.3e-16 (limit 1e-9), the nodal stress to 1.2e-15; cases of one material keep their bits. The library's nodal_average and [fatigue] keep their refusal.
