# ADR 1154: F-1199 registration: case keys for the flux of the pressure equation last solved and for the pressure gradient of a turning wall at rest

Status: **REGISTERED 2026-12-16, written before any code of F-1199 and before any run of its checks.** What was done
before this text: reading only (below). No code is written, nothing was built and no test was run. Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1199-flux-and-turning-wall-keys.md` ([the brief](briefs/f1199-flux-and-turning-wall-keys.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1199-flux-and-turning-wall-keys`, at the brief's commit 4ef80ad17, the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f1199-flux-and-turning-wall-keys-scratch`.

Size (agent): done; 0; 0; 1; 200000

## The item

The acceptance of F-1199 (read from `docs/roadmap.json` by a script), unchanged: "Every limit not stated here is
registered in the ADR before the run. A case file can ask for PimpleSettings::conservative_non_orth_flux and for
sliding::turning_surface_gradients on a named wall (ADR 1122); a tree run of ADR 0637's sliding pair with two
non-orthogonal correctors and the keys conserves mass across the interface to 1e-10 relative per step and has a
continuity of at most 1e-9 in every step; a tree run with the keys equals the library run bit for bit; a case without
the keys is bit-identical (baseline hashes and hash tables unchanged, the keys omitted from the hash at their
defaults)."

Clauses: **c1** a case file asks for the two library features; **c2** mass across the interface `<= 1e-10` relative per
step and continuity `<= 1e-9` every step, on ADR 0637's pair, two correctors, the keys on; **c3** the tree run with the
keys equals the library run bit for bit; **c4** a case without the keys is bit-identical, the keys omitted from the hash
at their defaults. This registration is the whole item.

## What was read

In full: `AGENTS.md`, the rules (version 6), the brief, [ADR 1122](1122-f250-registration-sliding-known-misses-two-correctors-and-the-static-wall.md)
(D1, D2, the checks, addenda 1 and 2), [ADR 1123](1123-f250-registration-planar-sliding-and-a-swirl-check-that-sees-the-rotor-mesh-flux.md)
and [ADR 0637](0637-f303-registration-sliding-interface-in-the-case-tree.md) with its amendments and addendum. In part:
`crates/rcfd-api/src/sim/sliding.rs` (all of it), `crates/rcfd-api/tests/sliding_case_f303.rs` lines 1 to 530 (the pair
TP, the settings TS, the tree and library loops), `crates/rcfd-fv/src/pimple.rs` lines 2505 to 2800 (D1 of ADR 1122 and
its refusal), `crates/rcfd-fv/src/sliding.rs` lines 630 to 690 (`turning_surface_gradients`),
`crates/rcfd-fv/tests/sliding_known_misses_f250.rs` (how the library feeds the turning wall: `&st.geom`, the step's new
geometry), `crates/rcfd-core/src/settings.rs` (`Schema`, `hash_omit_default`, `content_hash`, `hash_view`,
`default_value`), `crates/rcfd-api/src/wall_motion.rs` lines 1 to 95 and the boundary schema (`moving_wall`,
`wall_rotation_*`, `wall_velocity_projection`), `apps/studio-web/capabilities/inventory.json` (the `mesh.sliding` rows)
and `apps/studio-web/tests/unit/capabilities.spec.ts` (how leaf keys become rows), [the tolerance
table](../process/tolerances.md), and the list of gate runs (`gh run list --workflow gate.yml`). No source outside the
repository was read and none is cited: the keys wire two library features whose derivations are ADR 1122 D1 and D2. No
vendor code, text or install was used.

What the reading shows:

1. A field of an optional table is absent from the data of every case that does not write the table (ADR 0155), so the
   data, `to_toml` and `content_hash` of such a case are those of B. `hash_view` leaves out a field marked
   `hash_omit_default` while its value equals `Schema::default_value()`, which for an object is the object of its
   non-optional fields' defaults: a written table holding only defaults is then left out of the hash as a whole.
2. `turning_surface_gradients` indexes `dpdn` by `f - n_internal` of the geometry it is given; the faces of a joined mesh
   change from step to step, so the tree must pass the step's new geometry (`st.geom`), as the library test does.
3. A stator wall at rest whose surface turns at `omega_w` is written in the tree as `velocity = "moving_wall"`,
   `wall_rotation_rate = omega_w`, `wall_rotation_axis`, `wall_rotation_origin` (with `wall_velocity_projection =
   "tangential"`, ADR 0072); ADR 0637 D4 refuses that kind only on patches with rotor faces.
4. The latest completed Windows gate of main at or before 4ef80ad17 is run 49811001639 at 0c0f3f895 (an ancestor of
   4ef80ad17): its four Windows shards and `complete` concluded `success`, so its set of failed tests is empty. The brief's
   task 4 names run 49646095945 at c7260ba40 (failed: `z3c_solid_files_accepted_and_no_violation` of
   `feature_registry_f1112` and `_f1113`, `b_m_the_record_of_main`, `u2_f1006_a_mesh_picture_is_drawn`); the brief's
   "what the lead decided" names 49811001639. The later and narrower one is taken (row G).

## Design

**K. The optional table `[mesh.sliding.pressure]`** (in the schema of `[mesh.sliding]`, beside `coincidences` and
`planar`; the table field itself `hash_omit_default`, its two fields too):

- `conservative_non_orth_flux` (boolean, default `false`): sets `PimpleSettings::conservative_non_orth_flux` (ADR 1122
  D1) on the transient solver once, in `new_sliding`, after `Simulation::from_geometry`. Refused at `Simulation::new`,
  located at the key, where the library would panic: `gradient_pressure` set, `coupled_non_orth`,
  `pressure_ic_fallback`, the consistent correctors, an immersed body.
- `turning_walls` (list of patch names, default empty): every step of the annulus loop, after the rotor wall conditions,
  `turning_surface_gradients(&mut dpdn, &st.geom, [patch], origin, axis, omega_w)` for each listed patch, with `omega_w`,
  `axis` and `origin` its own `wall_rotation_rate`, `wall_rotation_axis`, `wall_rotation_origin` (ADR 1122 D2). Refused,
  located at `mesh.sliding.pressure.turning_walls`: a name that is not a patch of the joined mesh; a patch with a rotor
  face (it moves); a patch whose velocity is not `moving_wall` or whose `velocity_value` is not zero (not a pure turning).

The table is for `annulus_3d_cylindrical_interface` only (ADR 0637's pair); on the sector or the planar generator it is a
located error of the static checks. No library change: `crates/rcfd-fv` is not edited. Shared file:
`crates/rcfd-api/src/sim/sliding.rs` only (F-1203 adds a report to the same tree: the hunks are kept small).

**What a case without the table runs.** The data has no `/mesh/sliding/pressure`; the solver's setting stays `false`; the
step's `turning` list is empty and the loop makes the same calls as at B. So the data, the hash, `to_toml`, the run and
its messages are those of B.

## Set-ups

TP and TS of ADR 0637 (`annulus_3d_cylindrical_interface`, 144 x 8 x 1 rotor, 120 x 8 x 1 stator, `r_in = 1`,
`r_interface = 1.5`, `r_out = 2`, `lz = 0.1`; `zmin`, `zmax` symmetry; piso, central, Euler, tolerances `1e-13` /
`1e-16`, 5000 iterations; `dt = 0.00545415391248228`, the rotor pitch over 8), with **`non_orthogonal_correctors = 2`**.

- **RT** (rigid rotation in the tree, ADR 1122's RR on ADR 0637's pair): `[mesh.sliding] angular_velocity = 1`,
  `rotor_walls = "rotating"`; `inner` default (a rotor wall turning at `Omega`); `outer`: `velocity = "moving_wall"`,
  `wall_rotation_rate = 1`, `wall_velocity_projection = "tangential"`; `nu = 0.01`; start `u = Omega a x x`
  (`velocity_expression_x = "-1 [1/s] * y"`, `velocity_expression_y = "1 [1/s] * x"`); 48 steps (6 rotor pitches, 5
  stator pitches). **RT+** is RT with `[mesh.sliding.pressure] conservative_non_orth_flux = true, turning_walls =
  ["outer"]`. **RT0** is RT (no pressure table). **RTd** is RT with the table written at its defaults
  (`conservative_non_orth_flux = false`, `turning_walls = []`). **RTf** is RT with `conservative_non_orth_flux = true`
  only.
- **RL** (the library run): the solver of a Simulation of RT0, never stepped by the tree, with
  `settings.conservative_non_orth_flux = true` set by the test, advanced 48 steps by ADR 0216's loop as ADR 0637's
  `library_loop` writes it (`mesh_at`, the zone `rotor`, `sliding_step`, `rotating_wall_conditions(.., ["inner"], 1,
  dt)`), then `turning_surface_gradients(&mut dpdn, &st.geom, ["outer"], 0, +z, 1)`, then `step_sliding`.

## Checks (rule 14)

All in release, in the new file `crates/rcfd-api/tests/sliding_pressure_keys_f1199.rs` (header `ADR 1154`, `F-1199`).
"Every step" is the largest value over the steps. `U0 = 1 m/s` (ADR 0637 M1's scale; RT's largest speed is `2 m/s`, so
the measure is the stricter one). `A_I` is the sum of the interface face areas of the step's mesh.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | c1 | `k_the_keys_are_read`: RT+ parses; `Simulation::new` is `Ok`; its solver has `conservative_non_orth_flux == true`; RT0's has `false`; an unknown key in the table is a parse error naming `sliding` | as stated | the acceptance (c1) | holds | exact | code verification |
| E1 | c1 | `e_refusals_are_located`: `Simulation::new` (or the static checks) of RT+ with, one at a time, `turning_walls = ["nope"]`, `["inner"]` (rotor faces), `outer` `velocity = "fixed"`; the table on `annulus_3d_sector_cylindrical_interface`: `Err`, a message naming `mesh.sliding.pressure` | as stated | ADR 0637 E1 (located refusals) | holds | exact | code verification |
| M1 | c2 | `m_rt_mass_and_continuity_with_the_keys`: RT+, every step `abs(sliding_interface_flux) / (U0 A_I)` and `continuity` | `<= 1e-10`; `<= 1e-9` | the acceptance of F-1199 | `1e-16` (ADR 1122 R3 `8.1e-17`, ADR 0637 M1c `2.8e-17`); `8e-12` (ADR 1122 R3 `8.03e-12`) | 1e6; 125 | code verification |
| X0 | set-up | the same test: every step `sliding_non_orthogonality`; the final `sliding_angle` against the stator pitch | `<= 70 deg` (ADR 0112); `>= 2 pi / 120` | ADR 0112; F-250's "at least one full cell pitch" | `49 deg`; 5 pitches | 1.4; 5 | code verification |
| N1 (negative control) | c2 | the same test: RT0 (two correctors, no keys), the largest `continuity` | `> 1e-9` (M1 would fail without the keys) | the row of M1, the other way round | `1.4e-8` (ADR 1122 N2 on RR) | 14 | code verification |
| L1 | c3 | `l_tree_equals_library_bit_for_bit`: RT+ against RL after 48 steps: `u`, `p`, `phi` of the two solvers, every value's bits; the face counts equal | equal | the acceptance (c3); tolerance table, bit-identity | equal | exact | code verification |
| N2 (negative control) | c3 | the same test: RTf against RL after 48 steps, `u` | some value's bits differ (L1 sees the turning wall) | the row of L1, the other way round | differ | exact | code verification |
| B1 | c4 | `b_keys_omitted_at_their_defaults`: RT0's data has no `/mesh/sliding/pressure` and its `to_toml` no `pressure`; `content_hash` of RTd equals RT0's; RT+'s differs from RT0's | as stated | the acceptance (c4); tolerance table, bit-identity | holds | exact | unchanged default output |
| B2 | c4 | the same test: RTd against RT0 run 5 steps each through the tree: `u`, `p`, `phi` bits | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| I1 | c4 | `i_inventory_rows_of_mesh_sliding`: the leaf keys under `mesh.sliding` of `case_schema()` (`*` for named entries, `[]` for object items, as `capabilities.spec.ts`) against the `case:mesh.sliding.` rows of `apps/studio-web/capabilities/inventory.json`: no row is missing from the schema, and the schema's keys without a row are among `mesh.sliding.pressure.conservative_non_orth_flux` and `mesh.sliding.pressure.turning_walls` (it holds before and after the maintainer's additive edit of the inventory) | as stated | the brief; rule 3 | holds | exact | unchanged default output |
| B0 | c4 | the gate: `baseline_hashes`, `case_hashes_w48u`, `sliding_case_f303`, every other existing test, unedited, not in the set of failed tests unless the base run has them there | as stated | rule 3; tolerance table, bit-identity | holds | exact | unchanged default output |
| G | - | the registered run: one full gate on GitHub on the final head (below) | every test this work added is in its test log as `ok`; its set of failed tests holds no test that is not failed in the base run 49811001639 (none) | the brief | as stated | exact | unchanged default output |
| L | - | `cargo fmt -p rcfd-api --check`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` | exit 0 each | rule 7 | exit 0 | exact | code verification |
| P | - | `python scripts/roadmap_proposals.py check --start 1204` on the proposal file; `python scripts/process_report.py --check`; the links of this ADR checked by a script | exit 0; no failure but a generated file that is only not current; every link resolves | rules 7, 9; the brief | as stated | exact | code verification |

Printed with the checks, no limit: for RT+, RTf and RT0 the largest rigid-rotation error `abs(u - Omega a x x) / (Omega
r_out)` over the stator cells and over the rotor cells; the largest net interface flux of RT0.

## The runs, registered before any of them

1. **Local run, once.** After `cargo check`, fmt and clippy: `cargo test -p rcfd-api --release --test
   sliding_pressure_keys_f1199 -- --test-threads=2 --nocapture`, once, on the code as first committed, with
   `CARGO_BUILD_JOBS=2` and the target folder `E:/projects/cfd/w49i-work/target-f1199`. Its numbers go in addendum 1 as
   they come out. A limit missed there is a miss and stays one whatever a later run gives: by rule 2 the test is kept
   with its limit as an ignored `*_known_miss` record with the measured number, committed before the gate.
2. **Mutations**, each once, on the final code, against the one test named.
3. **The registered run: one full gate on GitHub, once, on the final head**: `git push origin
   HEAD:refs/heads/gate/f1199-flux-and-turning-wall-keys`, `gh workflow run gate.yml --ref
   gate/f1199-flux-and-turning-wall-keys -f os=windows-latest -f shards=4`, waited for in the background; its jobs,
   `gate-*` artifacts and logs are read, then the branch is deleted from origin. Rule: met when every test this work
   added is in its test log as `ok` and its set of failed tests holds no test that is not failed in the base run
   49811001639 (an empty set); a failed test outside the base's is this work's miss until shown otherwise, with the
   evidence. Commits after the gated head hold only this ADR's addenda and the proposal file.

## Negative controls and mutations (rule 16)

N1 and N2 above. Mutations, each applied alone with `git apply` to the final tree, the named test run once, reverted
with `git apply -R`, the tree checked with `git status --short`:

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| MU1 (committed as `crates/rcfd-api/tests/sliding_pressure_keys_f1199.mutation.patch`) | the tree reads `conservative_non_orth_flux` but does not set it on the solver | `m_rt_mass_and_continuity_with_the_keys` |
| MU2 | the tree's loop skips the turning walls (`turning_surface_gradients` not called) | `l_tree_equals_library_bit_for_bit` |
| MU3 | the table field loses `hash_omit_default` | `b_keys_omitted_at_their_defaults` |

MU1's patch has the first line `# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test
sliding_pressure_keys_f1199 m_rt_mass_and_continuity_with_the_keys`.

## Decision rule

Done if every row of the table holds in the registered run with no amendment, the defaults are bit-identical (B0, B1,
B2, I1) and each mutation is caught; partial otherwise, with the misses named. The inventory's two rows wait for the
maintainer's word at the merge; their absence is not a miss (I1 holds before and after).

## Not covered

The sector and planar sliding pairs (the table is refused there). The refusal of `conservative_non_orth_flux` with the
gradient options, the coupled non-orthogonal correction, the pressure fallback, the consistent correctors or an immersed
body is built but not checked by a test. A turning wall with a translation, or on a patch with rotor faces. CLI and
Studio beyond the schema (the keys are schema data there). Linux values (the gate runs on Windows).

## Open questions for the maintainer

- **Q1. The inventory golden.** The new keys add two rows to `apps/studio-web/capabilities/inventory.json` (and the
  generated `docs/studio-coverage.md`): `case:mesh.sliding.pressure.conservative_non_orth_flux` (`boolean`) and
  `case:mesh.sliding.pressure.turning_walls` (`array`). Options: (a) the lead regenerates it at the merge as an additive
  golden edit (rule 3); (b) leave it until a Studio item maps the keys. Recommendation (a). Not taken here: the brief
  reserves it to the maintainer.

## Amendment 1: B1's text check names the table (2026-12-16)

Written before any code of this work is committed and before any check ran. B1 says that RT0's `to_toml` has "no
`pressure`". Read literally the check cannot hold whatever the code does: every case's `to_toml` holds other keys with
that word (`boundaries.<patch>.pressure`, `solver.pressure_rel_tol`). The check meant is that the table is not in the text:
B1's text part is read as "RT0's `to_toml` holds neither `conservative_non_orth_flux` nor `turning_walls`" (the two keys of
the table, which no other key of the schema contains). The other parts of B1, its limit and every other row are unchanged.

## Amendment 2: E1's set-up reads the refusal where it is made (2026-12-16)

Written after the registered local run (run 1, at 06a2e2272) and before any corrected run. That run missed E1: the test
`e_refusals_are_located` failed. Its first three cases were refused and located as registered (`turning_walls =
["nope"]`, `["inner"]`, `outer` fixed: each `mesh.sliding.pressure.turning_walls: turning wall ...`), but the fourth, the
table on `annulus_3d_sector_cylindrical_interface`, is refused by the static checks when the case is parsed
(`Case::parse_toml` returned `[Diagnostic { path: "mesh.sliding.pressure", line: Some(17), message:
"[mesh.sliding.pressure] is for mesh.generator = \"annulus_3d_cylindrical_interface\" only (ADR 1154); remove the table"
}]`), and the test's helper panics on a parse error instead of reading it. The row said "`Simulation::new` (or the static
checks)"; the test read only the first. A defective set-up, not the code: the refusal is made and located.

By rule 2 the test stays as the ignored record `e_refusals_are_located_known_miss` with its limit, and a corrected test
is registered here, run once:

| Id | Clause | Check | Limit | Source | Kind |
| --- | --- | --- | --- | --- | --- |
| E1c | c1 | `e_refusals_are_located_where_made`: the four cases of E1; for each, the diagnostics of `Case::parse_toml` if it refuses, else of `Simulation::new`: `Err`, a message or path naming `mesh.sliding.pressure` | as stated | ADR 0637 E1 | code verification |

E1c takes E1's place in the decision rule; the decision by the rule as first registered is reported too (E1 missed, so
partial by that letter). Every other row is unchanged.

## Addendum 1: results of the local run and the mutations (2026-12-16)

Written before the gate's result; the gate is addendum 2. No limit was changed. Commits (`git log --reverse
4ef80ad17..HEAD`): the registration 061b46882 (alone); amendment 1 e3bfb3f92 (before any code); the code, the docs
paragraph and the tests 06a2e2272; amendment 2 fafc3c7a2 (after the local run, before the corrected run); the known-miss
record and E1c eb8d950da; the committed mutation 0c4cae85d.

**Built as registered.** `crates/rcfd-api/src/sim/sliding.rs`: the optional table `pressure` in `schema()` with
`pressure_present`; one refusal in `check`; the field `turning` of `SlidingRun`; `pressure_keys` (the flux setting, its
refusals, the turning walls and theirs), called once at the end of `new_sliding`; in `SlidingRun::step` (the annulus arm)
`let mut dpdn` and the loop over the turning walls before `step_sliding`. `crates/rcfd-fv` is not edited. Docs: one
paragraph of `docs/case-schema.md`. New: `crates/rcfd-api/tests/sliding_pressure_keys_f1199.rs` (7 run, 1 ignored record)
and its mutation patch.

**The local run** (run 1): `cargo test -p rcfd-api --release --test sliding_pressure_keys_f1199 -- --test-threads=2
--nocapture`, once, at 06a2e2272, Windows, 3.6 s of tests; before it `cargo check -p rcfd-api` and `cargo clippy -p
rcfd-api --all-targets -- -D warnings` (exit 0) and rustfmt (below). 5 passed, 1 failed (E1). E1c ran once at eb8d950da.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 (c1) | as stated | RT+ setting `true`, RT0 `false`; unknown key: `mesh.sliding.pressure.turning_wall: unknown setting` | yes |
| E1 (c1) | `Err` naming `mesh.sliding.pressure`, 4 cases | 3 located through `Simulation::new`; the sector case refused located at parse, the test panicked | **no** (defective set-up, amendment 2) |
| E1c (c1) | as E1, read where made | 4 of 4 located | yes |
| M1 (c2) | `<= 1e-10`; `<= 1e-9` | net interface flux `8.28e-17`; continuity `3.64e-13` | yes |
| X0 | `<= 70 deg`; `>= 0.05236` rad | `48.56 deg`; `0.261799` rad | yes |
| N1 (negative control) | `> 1e-9` | RT0 continuity `2.237e-9` (net interface flux `7.07e-11`) | held |
| L1 (c3) | equal bits | `u`, `p`, `phi` equal bit for bit after 48 steps | yes |
| N2 (negative control) | bits differ | RTf against RL: largest `abs(du)` `7.29e-2` | held |
| B1 (c4) | as stated (amendment 1) | table absent from data and text; RT0 `0x69abff6f19450f7e` = RTd; RT+ `0x3f34bc2bd7039fa4` | yes |
| B2 (c4) | equal bits | equal after 5 steps | yes |
| I1 (c4) | as stated | no row missing from the schema; the keys without a row are the two new ones | yes |
| L | exit 0 each | clippy 0; `cargo fmt -p rcfd-api --check` cannot run on this machine (`The filename or extension is too long. (os error 206)`, the crate's file list exceeds the Windows command line), so `rustfmt --edition 2021 --check` of the two touched Rust files was run: 0 | yes, by that substitute; the gate's fmt step is the full check |

Printed, no limit: the largest rigid-rotation error over `Omega r_out` is `2.150e-1` (rotor) and `2.647e-1` (stator) in
RT+, RT0 and RTf alike: the rigid rotation is not kept on this one-cell-deep pair with `zmin`, `zmax` symmetry planes,
which is ADR 0637 Q7 (a uniform in-plane flow on the same pair is not kept by those planes, on the frozen join too). It
does not touch the registered checks (mass, continuity, bit-equality); the turning wall's effect on accuracy is not
measured by this item.

Deviation from an estimate, no limit touched: N1's continuity `2.24e-9` against the estimate `1.4e-8` (ADR 1122 N2 on
the library pair RR); the margin over its limit is 2.2, not 14.

### Mutations

Each applied with `git apply` to the final code, the named test run once (`--exact`), reverted with `git apply -R`;
`git status --short` was empty after each.

| Id | Caught by |
| --- | --- |
| MU1 (committed) | `m_rt_mass_and_continuity_with_the_keys`: failed, continuity `2.237e-9`, net `7.07e-11` |
| MU2 | `l_tree_equals_library_bit_for_bit`: failed, bits differ, largest `abs(du)` `7.29e-2` |
| MU3 | `b_keys_omitted_at_their_defaults`: failed, RTd's hash `0x6552ab740efd0d49` against RT0's `0x69abff6f19450f7e` |

## Addendum 2: the registered run, gate 49886528192 (2026-12-16)

The one full gate on GitHub, dispatched once with `-f os=windows-latest -f shards=4` on the branch
`gate/f1199-flux-and-turning-wall-keys` at 0c4cae85d (`0c4cae85de54b623afe0900748133c0dc6a7cb13`), from 19:36 to 21:34
UTC; the branch was deleted from origin after its four `gate-*` artifacts were read. Every job concluded `success`
(`decide`, shards 1 to 4, `complete`). Totals of the four test logs: 6933 passed, 0 failed, 1935 ignored. The base run
49811001639 had no failed test either.

This work's tests in the gate's logs (`tests\sliding_pressure_keys_f1199.rs`, one process per test):
`k_the_keys_are_read`, `i_inventory_rows_of_mesh_sliding`, `b_keys_omitted_at_their_defaults`,
`l_tree_equals_library_bit_for_bit`, `e_refusals_are_located_where_made`, `m_rt_mass_and_continuity_with_the_keys`: `ok`,
6 of 6; `e_refusals_are_located_known_miss`: `ignored`. Correction to addendum 1: the file has 6 tests that run and 1
ignored record, not 7 and 1.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| G | this work's tests ok; no failed test outside the base's (none) | every test of the file ok, the record ignored; 0 failed tests | yes |
| B0 | the existing tests unedited, none newly failed | `baseline_hashes` 3 ok (1 ignored as before), `case_hashes_w48u` 1 ok, `sliding_case_f303` 9 ok (4 ignored as before); no failure anywhere | yes |
| K1, E1c, M1, X0, N1, L1, N2, B1, B2, I1 | as addendum 1 | the tests that carry them passed in the gate; the numbers are those of the local run | as addendum 1 |
| E1 | as registered | missed in the local run (amendment 2); ignored in the gate by rule 2 | **no** |
| P | exit 0; only a generated file not current | below | below |

P: `python scripts/roadmap_proposals.py check --start 1204 docs/roadmap/proposals/1154-F-1199.json`: exit 0 (F-1199
todo to partial); `python scripts/process_report.py --check`: 1 failure, `generated file is not current:
docs/adr/index.md`, left to the lead (rule 9); the links of this ADR resolve (checked by a script). Met.

Actual size: `Size (agent, actual): partial; 0; 0; 1; 200000`.

### Decision by the registered rule

**Partial.** Every acceptance clause holds in the registered run: c1 (K1, E1c), c2 (M1: interface mass `8.3e-17`,
continuity `3.6e-13`, N1 shows the check fails without the keys), c3 (L1 bit for bit, N2), c4 (B0, B1, B2, I1); the
defaults are bit-identical and three of three mutations were caught. By the letter of the rule the part is partial: E1
missed as first registered (a defective set-up, the refusals themselves made and located) and two amendments exist. The
lead may read amendment 2 as a set-up correction that leaves the acceptance met (Q2).

## Open questions for the maintainer (after the run)

- **Q1** (registered above): answered by the maintainer on 2026-12-16; see amendment 3.
- **Q2. Status.** Options: (a) partial by the rule (E1 missed as registered, amendments 1 and 2); (b) done, every clause
  of the acceptance being met in the registered run with the corrected E1c. Recommendation (b), the lead's call; the
  proposal file follows the rule (a).

## For the lead: roadmap entries

> Status: partial (by the rule; see Q2 for done).

> ADR 1154, 2026-12-16, partial: the optional table [mesh.sliding.pressure] on annulus_3d_cylindrical_interface asks for conservative_non_orth_flux (ADR 1122 D1) and turning_walls (moving_wall stator walls at rest, ADR 1122 D2); on ADR 0637's pair with two correctors the tree run keeps interface mass to 8.3e-17 and continuity to 3.6e-13 (2.2e-9 without the keys), equals the library run bit for bit, and a case without the table or with it at its defaults keeps its hash and its bits; gate 49886528192 clean; E1 missed as first registered (a test set-up), corrected by amendment.

> gap: Nothing of the acceptance is missing; F-1199 is partial only by its registration's rule (E1 set-up miss and two amendments, ADR 1154 Q2). The table is refused on the sector and planar pairs, and the turning wall's effect on accuracy is not measured (rigid rotation on the one-cell-deep pair is limited by the symmetry planes, ADR 0637 Q7).

## Amendment 3: the two additive inventory rows, by the maintainer's word (2026-12-16)

Written after addendum 2 and before the inventory is regenerated. Q1 is answered by the maintainer on 2026-12-16, in
the words relayed by the lead: "yes, the inventory rows cover F-1199 and F-312 too" (the lead had asked whether the
earlier approval of additive inventory golden rows covered F-1199's two rows). So the additive golden edit of rule 3 is
made on this branch, in a commit of its own: `apps/studio-web/capabilities/inventory.json` regenerated by `npm run
capabilities` in `apps/studio-web` with `RCFD_BIN` the release `rcfd.exe` built from this branch (with `rcfd-runner` and
`rcfd-mcp` beside it), and the generated `docs/studio-coverage.md` with it. No hosted gate is run for it (the lead's
instruction).

Checks, each once, after the edit:

| Id | Check | Limit |
| --- | --- | --- |
| V1 | the diff of the inventory against 9ceb10a46 | exactly two rows added, `case:mesh.sliding.pressure.conservative_non_orth_flux` (`boolean`) and `case:mesh.sliding.pressure.turning_walls` (`array`), and the counts `case_key` and `total` each raised by 2; no row removed or changed |
| V2 | the diff of `docs/studio-coverage.md` | only the counts that follow from V1 |
| V3 | the inventory the binaries of this branch report now, written again to a scratch copy, against the committed file | equal |
| V4 | `i_inventory_rows_of_mesh_sliding` (release) | passes (no key without a row now) |

## Addendum 3: results of amendment 3 (2026-12-16)

Amendment 3 is committed alone at 1e755f540. The release binaries `rcfd`, `rcfd-runner` and `rcfd-mcp` of 1e755f540 were
built in the target folder `E:/projects/cfd/w49i-work/target-f1199`, and `npm run capabilities` (with `RCFD_BIN` that
`rcfd.exe`) wrote
`{"service_method":69,"mcp_tool":82,"cli_command":55,"cli_option":224,"case_key":963,"monitor_format_key":6,"total":1399}`.
The golden files are committed alone at ec8b3c9fe. Each check ran once.

| Id | Measured | Met |
| --- | --- | --- |
| V1 | `case_key` 961 to 963, `total` 1397 to 1399, and the two rows added (`conservative_non_orth_flux` `boolean`, `turning_walls` `array`); nothing removed or changed | met |
| V2 | `docs/studio-coverage.md`: the case-key count, the total, the section heading and `mesh` (115 to 117), nothing else | met |
| V3 | `npm run capabilities` run again at ec8b3c9fe rewrote both files in place (not to a scratch copy, a deviation of form); `git status --short` was empty afterwards, so the live inventory equals the committed one | met |
| V4 | `i_inventory_rows_of_mesh_sliding` (release): no row missing from the schema, no key without a row | met |

Not run: `tests/unit/capabilities.spec.ts` (Playwright; not registered), and no hosted gate (the lead's instruction). The
decision of addendum 2 (partial by the rule, Q2) and the proposal file are unchanged.

## Answers of the maintainer (2026-12-16)

Q2 (status). The lead reported to the maintainer that by the registered rule F-1199 is partial (E1 missed as first
registered, corrected under amendment 2 as E1c), that this work recommended done because nothing in the acceptance is
lacking, and that moving the status past the rule is the maintainer's to make. The maintainer's answer, verbatim:
"F-1199 as done". The proposal file is changed to done accordingly. Nothing else changes: the E1 known-miss record
`e_refusals_are_located_known_miss` stays as it is, and the decision by the rule recorded in addendum 2 stands as written.

## Addendum 4: the merge of main (batch 4), and the keys on a named interface pair (2026-12-16)

Written after the merge of origin/main 2efb73569 into this branch and before any code or run of the check below. The
lead's message of 2026-12-16: the branch conflicted with batch 4 in `crates/rcfd-api/src/sim/sliding.rs` (F-1031's
named interface pair, ADR 1114), `docs/case-schema.md`, `apps/studio-web/capabilities/inventory.json` and
`docs/studio-coverage.md`. The merge keeps both sides: the schema of `[mesh.sliding]` holds F-1031's `interface` and
this work's `pressure`; F-1031's functions (`provided`, `named`, `check_named`, `named_pair`) and this work's
(`pressure_present`, `pressure_keys`, the turning-wall loop) stand side by side; the case-schema page holds both
paragraphs. The inventory and the coverage page are taken from main in the merge and regenerated afterwards in a commit
of their own (amendment 3's approval; checks V1b to V3b below).

**How the keys behave on a named pair (read from the merged code).** For a mesh file with `interface = <name>`, F-1031's
`check` reads the case as the full annulus (`generator` is taken as `annulus_3d_cylindrical_interface`), so this work's
static refusal of the table on another generator does not fire; `new_sliding` builds the named pair as `Pair::Annulus`,
calls `pressure_keys` as for the generator pair, and steps it through the annulus arm of `SlidingRun::step`, which runs
the turning-wall loop. So the keys are **accepted** on a named pair and act as on the generator pair: the flux setting on
the solver, the turning walls' gradient on the step's new geometry, each wall with its own `wall_rotation_*`. No code is
changed for this; the case-schema paragraph gains one sentence saying so.

The check, registered here before it runs, in a new test of the existing file of this work
(`sliding_pressure_keys_f1199.rs`; no existing test of F-1030 or F-1031 is edited):

| Id | Check | Limit | Source | Kind |
| --- | --- | --- | --- | --- |
| NP1 | `np_the_keys_on_a_named_pair`: F-1031's file F (the generator's two blocks written to one file, patches `inner`, `rotor_side`, `stator_side`, `outer`, `zmin`, `zmax`, zone `rotor`; built in the test as F-1031's `two_blocks`) through `interface = "stage"` with RT+'s keys, settings and boundaries: `Simulation::new` is `Ok` and its solver has `conservative_non_orth_flux == true` | as stated | ADR 1114 (the named pair is the full annulus) | code verification |
| NP2 | the same test: 10 steps of the named run and of the generator run RT+; `ux`, `uy`, `uz`, `p` and the face flux, each `max abs(named - generator) / max abs(generator)` | `<= 1e-12` each | ADR 1114 S1 (the same limit for the same comparison); tolerance table, same discrete problem by two routes | code verification |
| NP3 | the same test: the named run, every step `abs(sliding_interface_flux) / (U0 A_I)` and `continuity` | `<= 1e-10`; `<= 1e-9` | the acceptance of F-1199 (as M1) | code verification |
| NP4 (negative control) | the same test: the named run with `conservative_non_orth_flux` only (no turning wall) against the named run RT+, after 10 steps: some `ux` bit differs | as stated | shows NP2 would see the turning wall missing | code verification |

Re-run after the merge, locally, once each (no hosted gate, the lead's instruction): this work's test file;
`sliding_named_interface_f1031`, `mesh_interfaces_f1030`, `sliding_case_f303`, `case_schema_page`, `case_hashes_w48u`
and `baseline_hashes`, unedited, pass; the committed mutation MU1 still applies and `m_rt_mass_and_continuity_with_the_keys`
fails with it; `rustfmt --check` of the touched files and `cargo clippy -p rcfd-api --all-targets -- -D warnings` clean.
Inventory: V1b, the regenerated inventory against main's (2efb73569): exactly this work's two rows added and the counts
`case_key` and `total` each raised by 2, nothing removed or changed (anything beyond: stop and report); V2b the coverage
page only the counts that follow; V3b writing it again leaves the committed file unchanged; I1 passes.

## Addendum 5: results of addendum 4 (2026-12-16)

Order (`git log --reverse 49dd0e2ea..HEAD`, after the maintainer's answer d0f025a61 and the proposal d3ff26adf): the
merge of origin/main 2efb73569, 390895b87 (both sides kept in `sliding.rs` and `docs/case-schema.md`; main's inventory
and coverage page taken); addendum 4 alone, 5432a3a4d; the NP test and the case-schema sentence, 313ea7a6a, which did not
compile (`String::index`, a slip) and was fixed at 9e2ff2c64 before any run; the regenerated golden files alone,
c04c66776. Each run below was made once, locally, release, `CARGO_BUILD_JOBS=2`; no hosted gate (the lead's instruction).
No existing test was edited.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| NP1 | accepted, setting on | accepted, `conservative_non_orth_flux` `true` | yes |
| NP2 | `<= 1e-12` each | `ux`, `uy`, `uz`, `p`, flux: `0` each (the named run equals the generator run bit for bit) | yes |
| NP3 | `<= 1e-10`; `<= 1e-9` | `8.28e-17`; `2.81e-13` | yes |
| NP4 (negative control) | some bit differs | differs | held |
| this work's file | pass | 7 passed, 1 ignored (the E1 record); every number of addendum 1 the same | yes |
| `sliding_named_interface_f1031` | pass | at 9e2ff2c64, before the regenerated inventory: 7 passed, 1 failed (`k2b_the_inventory_holds_the_new_key`: live 969 rows, committed 967, the two rows of this work missing), 2 ignored; at c04c66776: 8 passed, 2 ignored | yes, after the golden edit |
| `mesh_interfaces_f1030` | pass | the same: `k2b_the_inventory_holds_the_five_keys` failed at 9e2ff2c64 (969 against 967), passed at c04c66776; 10 passed, 1 ignored | yes, after the golden edit |
| `sliding_case_f303` | pass | 7 passed, 4 ignored | yes |
| `case_schema_page` | pass | 2 passed (at c04c66776) | yes |
| `case_hashes_w48u` | pass | 1 passed | yes |
| `baseline_hashes` | pass | 3 passed, 1 ignored | yes |
| MU1 | applies; M1 fails | applies; `m_rt_mass_and_continuity_with_the_keys` failed (continuity `2.237e-9`); reverted, tree clean | caught |
| L | clean | `rustfmt --check` of the touched files 0; `cargo clippy -p rcfd-api --all-targets -- -D warnings` 0 | yes |
| V1b | main's inventory plus exactly the two rows | `case_key` 967 to 969, `total` 1403 to 1405, the two rows added, nothing removed or changed (`git diff origin/main`) | yes |
| V2b | only the counts | the case-key count, the total, the heading and `mesh` in the section line | yes |
| V3b | equal | `npm run capabilities` again at c04c66776: `git status --short` empty | yes |
| I1 | pass | passed | yes |

The keys are accepted on a named interface pair and act there exactly as on the generator pair (NP2 bit for bit). The
decision of addendum 2 and the maintainer's answer (done) are unchanged.
