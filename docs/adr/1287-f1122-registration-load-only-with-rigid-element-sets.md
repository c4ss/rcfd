# ADR 1287: F-1122 registration: a load-only set together with a rigid element set

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers two messages of the lead of this day
that extend the brief `docs/adr/briefs/f1122-solid-set-load-only.md` ([the brief](briefs/f1122-solid-set-load-only.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1122-solid-set-load-only`, base e0839ec62,
which holds ADR 1282, ADR 1285 and F-1121 (ADRs 1280 and 1284). F-1122 stays done for its own acceptance; this ADR has a status of its own.

Size (agent): done; 0; 0; 0; 150000

## The question

`rigid_sets.<name>.element_set` (F-1121) and `[load_only.<name>]` were made apart. Each combination must be refused at a key with its line, or
equal the model with the rigid set written by hand as nodes, or a model without the block.

## What was read

The rules again; ADRs 1280 and 1284 (design and results); `solid_case/rigid_region.rs`, `solid_case/load_only.rs`, `build_on` in
`solid_case.rs`; the page `docs/solid-case-file.md`. No published source is needed: the item adds no method. No vendor document was read. Nothing
was built or run on the combined code before this text.

## What the code does, by reading

`rigid_region_sets` puts the region's nodes on the whole mesh as a node set; `load_only` then replaces the mesh by the one without the load-only
elements and restricts every set; `add_rigid_region` makes the rigid set from what is left. `load_only_held`, which refuses a set that loses
members, looks at the key `set` alone. So:

- **The same set, or a region inside a load-only set: wrong.** The element set is no longer in the mesh, `add_rigid_region` returns without a
  word, and the case runs with no rigid set.
- **A region that shares some elements: wrong.** The rigid set is made from a part of the region without a word, and a default reference is
  the centre of that part.
- **A region beside a load-only set, sharing only nodes: right.** All its nodes stay. The block's point masses and its mapped loads sit on nodes that follow the
  rigid set, so they act on the rigid body. The default reference is the centre of mass of the region's own elements, without the
  block. The reference is only the point the motion is written about, so its place does not change the result.

## Design

**D1.** In `load_only_held`, an entry of `rigid_sets` with `element_set` is refused at `rigid_sets.<name>.element_set` when any element of the set is
load-only. The test is on elements, not on nodes: an element cannot be both rigid and without stiffness, also where all its nodes stay. A region
whose elements are all deformable loses no node. **D2.** The page says this and what the reference is. The change is in `load_only.rs` alone;
`rigid_region.rs` and `solid_case.rs` are not touched. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## The set-ups

The bar of ADR 1282: 1.2 x 0.1 x 0.1, `E` = 2e11, `nu` = 0, density 7850 up to x = 1 and 39250 beyond, 48 x 3 x 2 equal Hex8, clamped at x = 0. `block`
(x > 1) is load-only. Element sets: `stub` 0.9 to 1, the rigid region beside the block; `link` 0.95 to 1.1; `far` 1.1 to 1.2; `most` x > 0.5.

*Closed form.* The bar deforms over `L` = 0.9 and carries at its end the rigid stub (`m` = 7.85 kg) and the block (`M` = 78.5 kg). Under 1 MPa on the block's
end (`F` = 1e4 N, central) and gravity 9.81 along x, every node of the stub has `u = rho g L^2/(2E) + (m + M) g L/(E A) + F L/(E A)` and no
rotation. The first axial mode has `kL tan(kL) = rho A L/(m + M)` = 0.8181818.

*By hand*: the same text with a node set by box (0.9 to 1) under `set` and with the reference printed to 17 digits from `set_mass_properties`, which the test
calls on the mesh.

## Checks

Test `crates/rcfd-api/tests/solid_case_load_only_rigid_f1122.rs`. Tolerance rows are those of `docs/process/tolerances.md`.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B | `stub` rigid beside the block, reference left out and given as (0.9, 0, 0), static (oblique traction on the block's side, gravity along -z) and modal (4 modes), against the case by hand: `.vtu` bytes and report without `outputs` | equal, 4 of 4 | the lead's message ("bytes"); ADR 1280 a2 | equal | exact | code verification |
| R | the reference of the rigid set in the built model, left out, against the centre of the stub (0.95, 0.05, 0.05), largest difference in m | `<= 1e-12` | tolerances: only rounding separates the two | 1e-16 | 1e4 | code verification |
| C1 | static closed form: largest relative error of the x displacement over the 24 nodes at x = 0.9 and 1 | `<= 1e-9` | tolerances: closed form exact for the discrete problem | 1e-12 | 1e3 | code verification |
| C2 | the frequency of 8 modes nearest to the closed form, relative | `<= 1e-3` | tolerances: closed form exact for the continuum | 5e-6 | 200 | code verification |
| Y | refused at `rigid_sets.r.element_set` with its line, no file: the region `block` itself; `far`, inside it; `link`, sharing elements; `most`, which holds it, with a reference given | 4 of 4 | the lead's message ("refused at a key and line") | 4 | exact | code verification |
| N | negative control of Y: the same four regions without `[load_only]` build | 4 of 4 | the row Y it controls | 4 | exact | code verification (negative control) |
| V | `validate_case`: `block` rigid and load-only: one `VC260` on it with both paths, and `VS110` at the key of the rigid set with its line; `link`: no `VC260`, the same `VS110` | as stated | the lead's message; ADR 1276 (a role is by name) | as stated | exact | code verification |
| X | unedited: `rcfd-api`: `solid_case_rigid_region_f1121`, `solid_case_rigid_excluded_f1121`, `solid_case_load_only_f1122`, `solid_case_load_only_combined_f1122`, `--lib`; `rcfd-mcp`: `rigid_role_f1121`, `load_only_role_f1122`; `rcfd-cli`: `docs_site` | pass | rule 3, rule 7 | pass | exact | unchanged default output |

No row is a validation: no agreement with a measured case is claimed.

**Mutations**, on a `git archive` copy with a target folder of its own:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the check of D1 removed (the code before this ADR) | Y (committed as `solid_case_load_only_rigid_f1122.mutation.patch`) |
| MU2 | refused only when every element of the region is load-only | Y |
| MU3 | the point masses left off the structure | C1 |
| MU4 | the default reference moved by 0.01 m | R |

**The run.** Release, `CARGO_BUILD_JOBS=2`; clippy on the new test first; one build, each test once; the mutations; `rustfmt --check` on the tracked `.rs` files
of `rcfd-api`; clippy of `rcfd-api` with `--all-targets -- -D warnings`; `git apply --check` on every tracked `*.mutation.patch`; `roadmap_proposals.py check`;
`process_report.py --check`. No hosted gate: the lead's joint gate covers it.

## Decision rule

**Done** if every row is met in the one run and every mutation is caught by what it names. **Partial** if a row is missed or a mutation survives. A correction of
a faulty test set-up only is reported beside the result and leaves the decision to the lead.

## What is not covered

The three keys together; Tet10 (ADR 1280 has it for the rigid key, ADR 1282 for the load-only one); the other analyses. Regions of different names that share elements get no
`VC260` (a role is by name); the build refuses them.

## Addendum 1: B and R were not measured in the first run; the corrected test (2026-12-22)

Written after the one run of every registered test (code of 84b1b5133) and before the corrected run and any mutation. C1, C2, Y, N, V and X were met. The
test of **B and R stopped before its first case**: its own helper calls `set_mass_properties` on the whole mesh with a material on `bar` alone, and the library
asks for a material on every element (`MaterialUnassigned`, element 40, in the block). No case was run, so nothing of B and R is measured.

Correction, in the test alone: the helper gives the block its material too, which the centre of the stub does not depend on. No limit and no library code
changes. `b_r_a_rigid_region_beside_the_block` stays as an ignored record; `b_r_a_rigid_region_beside_the_block_corrected` has every member of both rows
and is run once.
