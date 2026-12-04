# ADR 0978: F-427 registration: ADR 0507's checks run again on main, the interference fit in ADR 0513's form and the punch order in ADR 0519's reading; stopped after this registration

Status: **REGISTERED 2026-12-01, written before any code of F-427 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read" were
read, and the numbers below are taken from the addenda of ADRs 0507, 0513 and 0519, not measured again. **This work stops
after this registration** (section "Why this work stops here"): the acceptance's words for the residual order fix a reading
that ADR 0519's corrected form changes, which the brief names as a reason to stop. No run is made, no test file and no patch
is written; the item stays partial and the lead decides.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f427-contact-unamended.md` ([the brief](briefs/f427-contact-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f427-contact-unamended`, at the
brief's commit 1377d2c6. Scratch folder `E:/projects/cfd/w49i-work/f427-contact-unamended-scratch`. This is a further
registration of roadmap item F-427 under rule 13; its parent is
[ADR 0507](0507-f427-registration-frictionless-contact-augmented-lagrangian.md), whose checks it runs again, with the
interference fit of [ADR 0513](0513-f599-registration-interference-fit-through-thickness-variation.md) (F-599) and the
order reading of [ADR 0519](0519-f600-registration-contact-newton-order-reading-for-short-solves.md) (F-600).

Size (agent): partial; 1; 0; 1; 165000

## The item and the lead's decision

The acceptance of F-427 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A bar pushed against a rigid stop across a gap g: the piecewise-linear force-displacement closed form within 1e-8, the penetration after augmentation below 1e-8 L. Two stacked blocks with matching meshes under pressure p: uniform stress and contact pressure p within 1e-8; pulled apart they separate with no tensile contact force (every multiplier >= 0). Elastic sphere on a rigid plane: contact radius (3 F R/(4 E*))^(1/3), peak pressure 3 F/(2 pi a^2) and approach a^2/R within 5, 5 and 3 percent at a/R = 0.1 with at least ten nodes across the contact radius. Interference fit of a ring (outer radius b) on a solid shaft (radius a) of the same material with radial interference d, plane stress: contact pressure E d (b^2 - a^2)/(2 a b^2) within 2 percent, and the hoop stress of the ring that of Lame under that pressure within 2 percent. The contact tangent agrees with central differences within 1e-6 in a fixed active set; the last residuals of a step with a settled active set show an order >= 1.8; an active set that cycles beyond the registered count is an error with the nodes.

Its gap: "Uniform shaft stress in the interference fit missed (7.0e-3 against 1e-6); the note says F-599 explains and
re-registers it as met. The total Lagrangian punch residual order missed (least 0.17 against 1.8); F-600 reads it as a
bound, met. No [[contact]] case-file table exists, and the maintainer must decide on it. Follow-up F-601 is open."

The lead's decision of 2026-11-30 (in the brief): ADR 0507's checks are run again on main, registered from the start, the
interference fit in ADR 0513's form and the punch order in ADR 0519's reading, the acceptance's limits, the other checks and
the mutations as ADR 0507 registered them, limits unchanged, known-miss records left ignored and unedited, no code change and
no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). If the acceptance's own words fix a set-up that the corrected form
changes, or require something no check on main can show, the registration says so and the work stops after it. A
`[[contact]]` case-file table stays out of scope; scope that ADR 0507 names as not covered is not this work's.

ADR 0507's clauses are kept: **a1** the bar against a rigid stop; **a2** the stacked blocks, pressed and pulled apart;
**a3** Hertz; **a4** the interference fit; **a5** the tangent against central differences; **a6** the order of the last
residuals; **a7** cycling is a located error.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0507 in full (the readings, D0 to D10, arithmetic 1 to
6, the check table, the negative controls, MU1 to MU9, the decision rule, amendments 1 to 3, Addendum 1); ADR 0513 in full
(D1 to D4, the probe, the check table, the mutations, Addendum 1); ADR 0519 in full (D1 to D3, the checks, the mutations,
Addendum 1 with its N5 report); [ADR 0975](0975-f653-registration-adr-0580-checks-run-unamended.md) and ADR 0959 for the
form and for a registration that stops; the F-427 entry of `docs/roadmap.json` (by a script); in
`crates/rcfd-fem/tests/`: the list of test functions and their ignore attributes of `sa_contact.rs`,
`sa_contact_fit_f599.rs` (lines 280 to 532), `sa_contact_order.rs` (lines 186 to 289), `sa_contact_default_bits.rs`, the
R1c test of `sa_contact_faces_f601.rs` (lines 540 to 620) and the X1 rows of `sa_scaffold.rs`; in
`crates/rcfd-fem/src/contact.rs`: `ContactOptions::new` (lines 194 to 208), `project_general` and `project` (lines 963 to
1235), the node areas (lines 1355 to 1368), `try_face` (lines 1662 to 1715), `evaluate_all` (lines 1835 to 1850),
`force_and_tangent`, `record` and `update` (lines 1955 to 2040); `NewtonOptions::new` in `nonlinear.rs` (lines 1255 to
1274); ADR 0507's mutation script `w49i-work/f427-scratch/mut` (its nine search texts); the ADR 0540 lines on the default
search; the process report's table and citation checks in `scripts/process_report.py`; the list of committed
`*.mutation.patch` files (none for a `sa_contact*` test).

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of ADR
0507, 0513 or 0519).

## Why this work stops here

**Clause a6.** The acceptance asks that "the last residuals of a step with a settled active set show an order >= 1.8". That
is an observed order with a numerical floor. ADR 0507 registered it as the order of ADR 0404 (a4) and missed it (least
`0.171`, run of 043ee2ea; the record `t2_order_of_the_last_residuals_total_lagrangian_punch_a2_known_miss`, ignored).
ADR 0519 replaced the measure by the bound `r_{k+1} <= max(10 r_k^2, 1e-12)` per Newton solve and says in its own limits
that "the reading is a bound on residuals, not an order: it does not say `p >= 1.8`". Its N5 report on the corrected
driver measured the order of ADR 0404 (a4) on the same punch at `0.984` to `1.157`, below 1.8. So:

1. The acceptance's words fix the reading (an order of at least 1.8) that the corrected form changes (a bound with `C = 10`,
   `F = 1e-12`, no order). Registering ADR 0519's reading for a6 would check another statement than the acceptance's.
2. No check on main shows an order `>= 1.8` on a contact solve with a settled active set: the only test with the
   acceptance's measure is the ignored known-miss record, and ADR 0519's report puts the order near 1 on main's driver.

Both are the brief's conditions to stop. The rest of this registration is written in full so that the run can be made as
it stands if the lead decides so (open question 1); until then nothing below is run.

**Clause a4 does not stop the work.** The acceptance's interference fit is in plane stress and fixes the contact pressure
and the ring's hoop stress (ADR 0507 I1 and I2); those rows keep ADR 0507's plane-stress set-up. The uniform shaft stress
(ADR 0507 I3) is not in the acceptance's words; ADR 0513's form of it (plane strain, the reference `p_s = mean (1 - d/a)
cos(Delta/2)`, ADR 0507's limit `1e-6`) changes no set-up that the acceptance fixes. No clause requires a case-file table.

## Main's code at the checks' paths against what ADRs 0507, 0513 and 0519 measured

ADR 0507 made its mutations and its suite run at 686f84db (the I and S1 copies at bf5fb1e1, the heavy H at f7ce92ab),
ADR 0513 its run at b541a012 (adda693c a clippy alias after it), ADR 0519 its run at 54a1ab4b; all are ancestors of
1377d2c6. On main, by `git log` and `git diff` from those commits:

1. `crates/rcfd-fem/src/contact.rs`: 14 commits since 686f84db (1433 lines in, net), all of later items: ADR 0517 amendment
   1 (the closest point accepted at the rounding floor of a small face), F-615 and F-618 (the supernodal factor, an option),
   F-601 (a bucket search, rigid sphere and cylinder targets, Hex20 and Tet faces; `project_general` for the new face
   shapes), F-623 and F-638 (the mortar contactor, an option), F-572 (arc-length load direction), F-624 (cached analysis),
   F-639 (curvature-free fallback of the total Lagrangian body, `ContactOptions::curvature_fallback`, default off), F-608
   (line search, opt-in), F-780 (`NewtonOptions::indefinite_retry`, default off). Two differ on the checks' default path:
   **`SearchMethod::Buckets` is the default of `ContactOptions::new`** (line 204; ADR 0540 made it the default as equal bit
   for bit to the all-faces loop of ADR 0507, by its checks EQ1, EQ2 and B), and the **Quad4 face projection is
   `project`** (line 1127; `try_face` line 1668 calls it for a Quad4 face) while the new `project_general` (line 963)
   serves Tet and quadratic faces. `NewtonOptions::new` keeps every later option off (lines 1256 to 1273).
2. `nonlinear.rs` (39 commits since 54a1ab4b), `assemble.rs` and `rcfd-linalg/src/sparse_chol.rs` changed by later items
   (options of the Newton driver and the supernodal factor); 8 commits since 686f84db touch `recover.rs`, `tie.rs`,
   `builders.rs` or `sparse_chol.rs`. These differences are why the run would be made, not a reason to change a limit.
3. `crates/rcfd-fem/tests/sa_contact.rs` changed once since 686f84db: F-601 (f5d0c09b, ADR 0540 D9) gave
   `r1_r2_refusals_a2` an ignore attribute ("its Tet4 row fails by design once Tet faces are accepted"), continued in
   `sa_contact_faces_f601.rs::r1c_r2_refusals_f601`, where the Tet4 row reads "R1c Tet4 face accepted". **ADR 0507's R1
   row "a Tet4 contactor face refused" cannot hold on main by design**; R1 and R2 are therefore registered as R1c on main.
   `sa_contact_default_bits.rs` is unchanged since 686f84db, `sa_contact_fit_f599.rs` since adda693c, and
   `sa_contact_order.rs` since 54a1ab4b.
4. The interference fit of ADR 0507 in plane stress (I1, I2, I4, NI) has no test on main that runs: its only test is
   `i1_to_i4_interference_fit_ring_on_a_solid_shaft_a3_known_miss` (ignored, with the original I3 inside). ADR 0513's file
   checks I1pe and I2pe in plane strain against the plane-strain closed form, not the acceptance's plane-stress form. So
   clause a4 would need one new test (below).
5. The mutation sites: the nine search texts of ADR 0507's script occur on main; MU5's and MU9's occur twice each (in
   `project_general`, lines 1041 and 1029, and in `project`, lines 1189 and 1177). The registered sites are those in
   `project`, the Quad4 path of every ADR 0507 model.

## Design

No design of its own. The design is ADR 0507 D1 to D10 with amendments 1 to 3; the library is main's, unchanged. The
existing tests run as they are on main; the ignored records of ADR 0507 (`s1_..._pulled_apart`, `s1_..._a2`,
`i1_to_i4_...`, `i1_to_i4_..._a2`, `i1_to_i4_..._a3_known_miss`, `t2_...`, `t2_..._a2_known_miss`, `r1_r2_refusals`,
`r1_r2_refusals_a2`) are not run and not edited.

**The one new test, if the run is made (clause a4 in plane stress).** A new file
`crates/rcfd-fem/tests/sa_contact_unamended_f427.rs` (header naming ADR 0978 and F-427), one test
`i1_i2_i4_ni_plane_stress_fit`: a copy of `fit_model` of `sa_contact.rs` (lines 688 to 820, the D7 I model, unchanged) and of
the body of `i1_to_i4_interference_fit_ring_on_a_solid_shaft_a3_known_miss` (lines 1597 to 1660) with the I3 row left out,
the I1, I2, I4 and NI rows and their limits as they are. Each row prints its number and `met` or `MISSED` before the single
assertion of `Checks::finish`.

## Checks

The registered run, if the lead lets it be made, is once, in the worktree with `CARGO_TARGET_DIR` in the scratch folder:

1. `cargo test -p rcfd-fem --release --test sa_contact --test sa_contact_fit_f599 --test sa_contact_order --test sa_contact_unamended_f427 --test sa_contact_default_bits -- --test-threads=1 --nocapture` (ignored tests not included), and `cargo test -p rcfd-fem --release --test sa_contact_faces_f601 -- --exact r1c_r2_refusals_f601 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_contact -- --ignored --exact h1_to_h5_hertz_sphere_on_a_rigid_plane --nocapture`, alone on the machine (ADR 0507's heavy record, about 5 minutes and 0.7 GB, run once as ADR 0507 ran it)
3. `cargo test -p rcfd-fem --release --test sa_scaffold x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429`

then once each `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0507's (with amendment 1), or ADR 0513's for its own rows, unchanged. Estimates are the measured numbers
of ADR 0507 Addendum 1, ADR 0513 Addendum 1 and ADR 0519 Addendum 1. Margins are limit over estimate. "Line" is the line of
the call that records the row in `crates/rcfd-fem/tests/sa_contact.rs` unless another file is named; every row fails its
test through the assertion of `Checks::finish` in its file.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a1 | bar, 7 steps: end displacement against min(F L/(E A), g) over g; stop force against max(0, F - E A g/L) over F_max; support reaction against -min(F, E A g/L) over F_max; contact from step 4 (`p1_p2_bar_against_a_rigid_stop`, lines 170 to 175) | `<= 1e-8` each; holds | the acceptance of F-427 (1e-8); ADR 0507 P1 and amendment 1 | `1.11e-11`, `5.54e-12`, `5.52e-12` | 900 | code verification |
| P2 | a1 | bar, every step with contact: largest penetration after the accepted augmentation over L (line 178) | `< 1e-8` | the acceptance of F-427 | `1.10e-13` | 9.1e4 | code verification |
| NP | a1 (control) | pure penalty at k = 7: penetration over L (`np_pure_penalty_penetrates`, line 195) | `>= 1e-8` | ADR 0507 NP | `7.14e-6` | none | code verification |
| B1 | a2 | blocks pressed: every stress component against (0, 0, -p, 0, 0, 0) over p; every node pressure against p; reaction against p (`b1_blocks_pressed`, lines 241 to 264) | `<= 1e-8` each | the acceptance of F-427 | `2.09e-15`, `2.43e-14`, `4.47e-16` | 4.1e5 | code verification |
| S1 | a2 | pressed then apart, 8 steps: multipliers `>= 0`; pressed stress and node pressure over E d/8; touching pressure over E d; apart multipliers exactly 0, gap over d, stress over E d (`s1_blocks_pressed_then_pulled_apart_a3`, lines 1585 to 1591) | `0`; `<= 1e-8` x 3; `0`; `<= 1e-8` x 2 | the acceptance of F-427 (every multiplier >= 0); ADR 0507 S1 | `0`, `1.16e-10`, `1.16e-10`, `4.86e-12`, `0`, `1.73e-15`, `2.15e-15` | 86 | code verification |
| H0 | a3 | Boussinesq's field: Navier residual; traction-free surface; resultant against -F (`h0_boussinesq_field`, lines 429, 436, 449) | `<= 1e-5`, `<= 1e-5`, `<= 1e-4` | ADR 0507 H0 | `2.91e-7`, `2.47e-9`, `4.25e-9` | 34 | code verification |
| H1 | a3 | contact radius by the fit against (3 F R/(4 E*))^(1/3) (`h1_to_h5_hertz_sphere_on_a_rigid_plane`, heavy record, line 637) | `<= 5e-2` | the acceptance of F-427 (5 percent) | `3.03e-4` | 165 | solution verification |
| H2 | a3 | centre node pressure against 3 F/(2 pi a^2) (same test, line 638) | `<= 5e-2` | the acceptance of F-427 (5 percent) | `7.57e-4` | 66 | solution verification |
| H3 | a3 | approach against a^2/R (same test, line 639) | `<= 3e-2` | the acceptance of F-427 (3 percent) | `6.13e-4` | 49 | solution verification |
| H4 | a3 | contactor nodes on y = 0 with a positive force (same test, line 645) | `>= 10` | the acceptance of F-427 (ten nodes) | 13 | 1.3 | solution verification |
| H5 | a3 | penetration after augmentation (same test, line 646) | `<= 1e-8` | ADR 0507 H5 | `2.44e-11` | 410 | code verification |
| NH | a3 (control) | approach with E in place of E* (same test, line 651) | `>= 3e-2` | ADR 0507 NH | `6.04e-2` | none | solution verification |
| HF | a3 (fast) | the coarse Hertz mesh: radius, peak, approach (`hf_hertz_fast_copy`, line 659) | `<= 0.15`, `<= 0.20`, `<= 0.10` | ADR 0507 HF | `5.59e-3`, `4.88e-4`, `1.19e-3` | 27 | solution verification |
| I1 | a4 | plane stress: every ring node pressure and their mean against E d (b^2 - a^2)/(2 a b^2) (`sa_contact_unamended_f427.rs`, `i1_i2_i4_ni_plane_stress_fit`, new) | `<= 2e-2` each | the acceptance of F-427 (2 percent) | `7.96e-3`, `3.42e-3` | 2.5 | solution verification |
| I2 | a4 | plane stress: every ring element's centre hoop stress against Lame's with the measured mean pressure (same test) | `<= 2e-2` | the acceptance of F-427 (2 percent) | `3.62e-3` | 5.5 | solution verification |
| I4 | a4 | plane stress: penetration after augmentation (same test) | `<= 1e-9` | ADR 0507 I4 | `2.33e-10` | 4.3 | code verification |
| NI | a4 (control) | plane stress: the mean against the rigid-shaft form (same test) | `>= 0.2` | ADR 0507 NI | `0.260` | none | solution verification |
| I3pe | a4 | ADR 0513's form of I3: plane strain, every shaft integration point against -p_s, -2 nu p_s, 0; node pressures against the mean; I1pe, I2pe, I4pe and NI3 of the same test (`sa_contact_fit_f599.rs`, `i3pe_plane_strain_fit_uniform_shaft`, lines 509 to 530) | `<= 1e-6`, `<= 1e-6`; ADR 0513's limits | ADR 0507 I3 (1e-6); ADR 0513 I3pe to NI3 | `1.05e-12`, `6.34e-12` | 9.5e5 | code verification |
| I3ps | a4 | ADR 0513's plane-stress rows: DG1, I3ps (shaft against D1's reference), I3ps-r, NPS (`sa_contact_fit_f599.rs`, `dg1_i3ps_adr_0507_plane_stress_fit_rows_and_shaft`, lines 394 to 409) | ADR 0513's limits (I3ps `<= 1e-2`) | ADR 0513 DG1, I3ps, I3ps-r, NPS | `5.41e-3` | 1.8 | solution verification |
| T1 | a5 | warped pair: max abs(K_c - K_fd)/max abs(K_c), the active set fixed (`t1_tangent_against_central_differences`, lines 1002, 1003) | `<= 1e-6` | the acceptance of F-427 | `2.30e-10` | 4.3e3 | code verification |
| T1r | a5 | the same on a rigid plane (same test, lines 1017, 1018) | `<= 1e-6` | the acceptance of F-427 | `5.21e-11` | 1.9e4 | code verification |
| NT | a5 (control) | T1 without the curvature part (same test, line 1005) | `>= 1e-2` | ADR 0507 NT | `0.737` | none | code verification |
| A6 | a6 | ADR 0519's reading of the punch of ADR 0507 T2 and three variants: one set per residual (D1); Q(10, 1e-12) violations (Q1); an informative pair per step (Q2); largest r_{k+1}/r_k^2 (Q3); N3, N4 (`sa_contact_order.rs`, `d1_q1_q2_q3_n3_n4_n5_consistent_tangent`, lines 200 to 264) | 0 violations; `<= 10`; ADR 0519's limits | ADR 0519 D1 to N4; not the acceptance's order (see "Why this work stops here") | 0 violations; `4.378` | 2.3 | code verification |
| C1 | a7 | the oscillating bar, Linear and total Lagrangian: the error names Newton iteration 5 and the four end nodes (`c1_cycling_active_set_is_a_located_error`, lines 1139, 1140) | holds | the acceptance of F-427; ADR 0507 D6 | holds | none | code verification |
| NC | a7 (control) | amplitude 0 converges (same test, line 1152) | holds | ADR 0507 NC | holds | none | code verification |
| C2 | D2 | the augmentation error names the four end nodes (`c2_augmentations_exhausted_name_the_nodes`, line 1171) | holds | ADR 0507 C2 | holds | none | code verification |
| R1c | D1, D3 | refusals as on main: unknown contactor and target sets, penalty and tolerance values; Tet4 face accepted; R2 total Lagrangian with a non-zero model constraint (`sa_contact_faces_f601.rs`, `r1c_r2_refusals_f601`, lines 546 to 610) | hold | ADR 0507 R1 and R2; ADR 0540 D9 for the Tet4 row | hold | none | code verification |
| X1 | D10 | `contact::PENDING` is `None` (`sa_scaffold.rs`, `x1_..._f427_f425_f429`, line 3732) | holds | ADR 0507 X1 | holds | none | code verification |
| B0 | defaults | the five digests of ADR 0507 D9 (`sa_contact_default_bits.rs`, `b0_default_bits`, line 151) | exact | ADR 0507 B0; rule 3 | equal | 1 | unchanged default output |
| B1h | defaults | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-fem --release --lib`; `git diff 1377d2c6 --stat -- crates` lists only the new test file and the committed mutation patch | pass; pass; as stated | ADR 0507 B1h; rule 3 (no library change) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (Hertz, Lame and the bar are closed forms).
Not rows: ADR 0507's I3 in its original form and T2 with the order of ADR 0404 (their known-miss records stay ignored and
unedited); ADR 0507's R1 Tet4 row (superseded by F-601, item 3 above); ADR 0519's N1 and N2, which run only in a mutation
copy (they are MU1 below and a mutation outside ADR 0507's list).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings`, both before the registered run; `cargo test -p rcfd-cli --release --test docs_site`; `python
scripts/roadmap_proposals.py check` on the proposal file; `python scripts/process_report.py --check`.

## Negative controls and planned mutations

The controls are ADR 0507's and are rows above: NP, NH, NI, NT, NC, and ADR 0513's NI3 and NPS inside I3pe and I3ps.

The mutations are ADR 0507's nine, with the search texts of its script, applied to main's `contact.rs` (lines of
1377d2c6), one at a time in one `git archive` copy of the tip in the scratch folder, with `--target-dir target/mutation`
and `--no-fail-fast`, running command 1 above. Before each run `git diff --stat` in the copy (a git repository made of the
archive) must show one changed file, and the log must show `rcfd-fem` compiled; the mutated code is reached when the line's
function is on the path of the checks named (stated per row). The file is restored after each run.

| Id | Mutation (site on main) | Reached by | Must be caught by (at least one) |
|---|---|---|---|
| MU1 | curvature part dropped: `(curvature, &kn.hess)` becomes `(curvature && false, &kn.hess)` (`force_and_tangent`, line 1987) | every contact tangent | T1; A6 (ADR 0519: Q1 on every model) |
| MU2 | no Uzawa update: `update` returns at once (line 2031) | every augmentation | P1 or P2, B1, C2, S1 |
| MU3 | no `max(0, .)`: `(g, trial.max(0.0), trial >= 0.0)` becomes `(g, trial, true)` (`evaluate_all`, line 1847) | every evaluation | S1 (ADR 0507 also saw P1, NP, C1, HF) |
| MU4 | active rule `>` for `>=` (line 1847) | every evaluation | B1 |
| MU5 | face-node gradient with 0.25 in place of N_a (`project`, line 1189) | every deformable target | B1; I1 or I3pe |
| MU6 | node area 0.5 j in place of N_s j (line 1365) | every node pressure | B1; I1 |
| MU7 (committed, rule 16) | cycle detection off: `h.events += 1;` becomes `h.events += 0;` (`record`, line 2008) | C1 | C1 |
| MU8 | the term `g P^T A^-1 P` dropped (`project`, line 1223) | the warped tangent | T1 |
| MU9 | the deformable normal reversed: `cross(a[0], a[1])` becomes `cross(a[1], a[0])` (`project`, line 1177) | every deformable target | B1; I1 |

MU5 and MU9 are made in `project` (the second occurrence of MU5's text, the second of MU9's), the Quad4 path, and the script
asserts that the replaced occurrence lies between the lines of `fn project(` and the next `fn`. MU7 is committed as
`crates/rcfd-fem/tests/sa_contact.mutation.patch` (made with `git diff`), first line `# expect-fail: cargo test --release -p
rcfd-fem --target-dir target/mutation --test sa_contact`: the test that must fail is C1, which exists and runs. No patch is
committed for a `sa_contact*` test, so none is reused.

## Decision rule

- **done** for F-427: every clause holds in its registered run with no amendment (a1 by P1, P2; a2 by B1, S1; a3 by H1 to
  H4; a4 by I1, I2; a5 by T1, T1r; a6 by a check of the acceptance's words, an order `>= 1.8`; a7 by C1), every other row is
  met, the defaults are bit-identical (B0, B1h), and each of MU1 to MU9 is caught by a registered check.
- **partial** otherwise; a miss is recorded with its number and cause, held as rule 2 holds a known miss, and not re-run.

A6 checks ADR 0519's bound, not the acceptance's order, so by this rule clause a6 is not shown and the outcome of the run as
registered would be **partial** whatever it measured. That is why the work stops here (expected outcome in the size line:
partial).

## Not covered

- What ADR 0507 lists as not covered: friction, self-contact, contact in dynamics, large sliding, smoothing of the faceted
  target; rigid cylinder and sphere targets (now F-601's), faces other than Hex8 (now F-601's); the TotalLagrangian refusal
  of non-zero model constraints; Hertz in its half-space idealisation; no case-file key, no CLI or API surface.
- ADR 0513's and ADR 0519's own diagnosis rows (DG2 to DG7, the controls N1 and N2 in their copies) are F-599's and F-600's.
- The `[[contact]]` case-file table (the lead's decision: out of scope).

## Open questions for the maintainer

1. **Clause a6: the acceptance's order against ADR 0519's bound.** This changes the acceptance or the scope of F-427, so
   rule 6 leaves it open. Options: (a) the maintainer restates a6 as ADR 0519's reading ("every Newton solve of a step with
   a settled active set satisfies `r_{k+1} <= max(10 r_k^2, 1e-12)`, with an informative pair in every step") and the lead
   lets this registration run as it stands, A6 then counting for a6; (b) the run is made as registered with a6 unshown, and
   F-427 stays partial with the order gap; (c) a new registration measures an order `>= 1.8` on solves started near the
   solution (the other option of F-600's acceptance), which needs a set-up and a limit not yet derived. Recommendation:
   (a). ADR 0519 showed that the observed order of three residuals is dominated by the pre-asymptotic first residual and the
   rounding floor (order near 1 although `r_{k+1}/r_k^2` stays at most `4.4`), so "order `>= 1.8`" cannot be measured on
   the short solves of contact, while the bound is quadratic convergence with a stated constant and fails for the tangent
   without its curvature part (ratios `7.6e7` to `8.8e8`).
2. **A `[[contact]]` case-file table.** Out of scope by the lead's decision; ADR 0507 open question 4 stays the proposal.
   Recommendation: its own item, as ADR 0507 recommended.

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), the maintainer's answer of 2026-12-04 ("F-1139 yes, F-427 a"). Clause a6 is restated as ADR 0519's reading ("every Newton solve of a step with a settled active set satisfies r_{k+1} <= max(10 r_k^2, 1e-12), with an informative pair in every step"); the lead writes the restatement into the roadmap at the merge, and this registration runs as it stands, A6 counting for a6. The lead's first brief of that day recommended (c) on a wrong account of the measured order; the maintainer chose (a) after the correction. Question 2: the [[contact]] case-file table stays its own item, as ADR 0507 recommended.

## Addendum 1 (2026-12-04): results

**Main before the run.** `git fetch` gave origin/main at 70c3b9a4, 110 commits past the brief's 1377d2c6. None of them
changes a file at the checks' paths: `git diff --name-only 1377d2c6...origin/main` lists nothing under
`crates/rcfd-fem/src`, `crates/rcfd-linalg`, `crates/rcfd-mesh`, `crates/rcfd-core`, the `sa_contact*` tests,
`sa_scaffold.rs`, `baseline_hashes.rs`, `Cargo.toml` or `Cargo.lock` (in `crates/rcfd-fem/tests` only other items' test
files and mutation patches, none for a `sa_contact*` test). So **main was not merged**: the run is at the registered base,
and B1h's diff against 1377d2c6 stays the one the registration states.

**The run.** On the maintainer's answer of 2026-12-04 (option (a)) the registration ran as it stands, each check once, with
`CARGO_TARGET_DIR` in the scratch folder, no amendment, no library change, no limit changed and no test ignored, skipped
or run again. Commits: the registered new test 85d82ae7 (`sa_contact_unamended_f427.rs`), then the MU7 patch 8c7989ef.
Before the run: `python scripts/fmt_check.py rcfd-fem` (398 files in 10 batches, clean) and `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings` (exit 0). Command 1 at 85d82ae7: `sa_contact` 9 passed, 10 ignored (ADR 0507's
records, not run); `sa_contact_default_bits` 1 passed; `sa_contact_fit_f599` 7 passed; `sa_contact_order` 1 passed, 1
ignored (ADR 0519's N1 and N2); `sa_contact_unamended_f427` 1 passed; `r1c_r2_refusals_f601` 1 passed. Command 2 (the
heavy Hertz record): 1 passed in 247.6 s. Command 3 (X1): 1 passed. `cargo test -p rcfd-fem --release --lib`: 17 passed,
1 ignored (its own). `cargo test -p rcfd-api --release --test baseline_hashes`: 3 passed, 1 ignored (its own).

Clause a6 is judged by the maintainer's restated words (every Newton solve of a step with a settled active set satisfies
r_{k+1} <= max(10 r_k^2, 1e-12), with an informative pair in every step), which A6 checks; every other clause by the
acceptance as written.

| Id | Clause | Limit | Measured | Met | Kind |
|---|---|---|---|---|---|
| P1 end displacement; stop force; support reaction; contact from step 4 | a1 | `<= 1e-8` each; holds | `1.105071e-11`; `5.536899e-12`; `5.524606e-12`; from step 4 | yes | code verification |
| P2 penetration after augmentation over L | a1 | `< 1e-8` | `1.104984e-13` | yes | code verification |
| NP pure penalty penetration over L (control) | a1 | `>= 1e-8` | `7.142857e-6` | yes | code verification |
| B1 stress; node pressure; reaction (over p); 9 nodes | a2 | `<= 1e-8` each | `2.086163e-15`; `2.428889e-14`; `4.470348e-16` | yes | code verification |
| S1 multipliers; pressed stress, node pressure; touching pressure; apart multipliers, gap, stress | a2 | `0`; `<= 1e-8` x 3; `0`; `<= 1e-8` x 2 | `0`; `1.160252e-10`, `1.163483e-10`; `4.857207e-12`; `0`, `1.734723e-15`, `2.154133e-15` | yes | code verification |
| H0 Navier residual; traction-free surface; resultant | a3 | `<= 1e-5`, `<= 1e-5`, `<= 1e-4` | `2.911514e-7`; `2.466958e-9`; `4.251159e-9` | yes | code verification |
| H1 contact radius | a3 | `<= 5e-2` | `3.026443e-4` | yes | solution verification |
| H2 peak pressure | a3 | `<= 5e-2` | `7.565648e-4` | yes | solution verification |
| H3 approach | a3 | `<= 3e-2` | `6.130291e-4` | yes | solution verification |
| H4 nodes on y = 0 in contact | a3 | `>= 10` | 13 | yes | solution verification |
| H5 penetration | a3 | `<= 1e-8` | `2.437936e-11` | yes | code verification |
| NH approach with E (control) | a3 | `>= 3e-2` | `6.036234e-2` | yes | solution verification |
| HF radius; peak; approach (coarse) | a3 | `<= 0.15`, `<= 0.20`, `<= 0.10` | `5.592161e-3`; `4.875197e-4`; `1.185400e-3` | yes | solution verification |
| I1 every node pressure; mean (plane stress, 128 nodes) | a4 | `<= 2e-2` each | `7.962145e-3`; `3.421635e-3` | yes | solution verification |
| I2 ring hoop stress against Lame | a4 | `<= 2e-2` | `3.618322e-3` | yes | solution verification |
| I4 penetration | a4 | `<= 1e-9` | `2.329353e-10` | yes | code verification |
| NI rigid-shaft form (control) | a4 | `>= 0.2` | `0.2599765` | yes | solution verification |
| I3pe shaft; node pressures; I1pe; I2pe; I4pe; NI3 | a4 | `<= 1e-6`, `<= 1e-6`; ADR 0513's | `1.049196e-12`; `6.335599e-12`; `3.581179e-3`; `3.729198e-3`; `2.669661e-10`; `2.203339e-3` | yes | code verification |
| I3ps DG1 bottom and top; I3ps; I3ps-r bottom and top; NPS | a4 | ADR 0513's (I3ps `<= 1e-2`) | `0.995572`, `1.004428`; `5.413168e-3`; `1.471269e-4`, `1.400301e-4`; `5.413168e-3` | yes | solution verification |
| T1 warped pair, active set fixed | a5 | `<= 1e-6` | `2.301608e-10` | yes | code verification |
| T1r rigid plane | a5 | `<= 1e-6` | `5.210610e-11` | yes | code verification |
| NT without the curvature part (control) | a5 | `>= 1e-2` | `0.7365924` | yes | code verification |
| A6 D1; Q1 violations M0 to M3; Q2 per step; Q3 largest ratio; N3; N4 | a6 (restated) | 0 violations; `<= 10`; ADR 0519's | D1 holds; 0, 0, 0, 0; [3, 3], [3, 3, 2, 2], [4, 4], [4, 3]; `4.378045`; 3 violations; 4 violations | yes | code verification |
| C1 the error names Newton iteration 5 and nodes 4, 9, 14, 19 (Linear and total Lagrangian) | a7 | holds | holds | yes | code verification |
| NC amplitude 0 converges (control) | a7 | holds | holds | yes | code verification |
| C2 augmentation error names the four end nodes | D2 | holds | holds | yes | code verification |
| R1c refusals; Tet4 face accepted; R2 | D1, D3 | hold | hold (Tet4 face: 4 contactor nodes) | yes | code verification |
| X1 `contact::PENDING` is `None` | D10 | holds | holds | yes | code verification |
| B0 the five digests | defaults | exact | equal | yes | unchanged default output |
| B1h `baseline_hashes`; `--lib`; the diff | defaults | pass; pass; as stated | 3 passed; 17 passed; `git diff 1377d2c6 --stat -- crates`: the new test file and `sa_contact.mutation.patch` only | yes | unchanged default output |

Every number equals ADR 0507's, 0513's or 0519's measured value to the digits they printed. ADR 0519's N5 report on M0
printed orders `0.984` to `1.157` again (reported, not judged).

### Mutations

Each of ADR 0507's nine on one `git archive` copy of 8c7989ef's parent 85d82ae7 (a git repository made of the archive),
`--target-dir target/mutation`, `--no-fail-fast`, command 1, one at a time, the file restored after each. Before every run
`git diff --stat` showed one file, `crates/rcfd-fem/src/contact.rs` (2 lines, 3 for MU2), and the log shows `rcfd-fem`
compiled. Script and logs: `mut/` in the scratch folder.

| Mutation | Site (line on main) | Tests failed | Registered catcher hit |
|---|---|---|---|
| MU1 curvature part dropped | 1987 | T1 (`0.737`), A6 (Q1 18, 32, 21, 19 violations; Q3 `8.8e8`) | T1; A6 |
| MU2 no Uzawa update | 2031 | P1/P2, B1, C2, S1, HF, I1 test, A6, all seven of `sa_contact_fit_f599` | P1, B1, C2, S1 |
| MU3 no max(0, .) | 1847 | S1 (multiplier inf), P1 (`0.714`), NP, C1, HF, A6 | S1 |
| MU4 `>` for `>=` | 1847 | B1, A6 | B1 |
| MU5 0.25 for N_a in `project` | 1189 | B1, S1, T1, A6, DG1/I3ps, DG3, DG6 | B1 (I1 and I3pe passed) |
| MU6 node area 0.5 j | 1365 | B1 (`0.5`), S1, HF, I1 test, I3pe, DG1/I3ps, DG2, A6 | B1; I1 |
| MU7 cycle detection off (committed) | 2008 | C1 (not converged in 30 iterations in place of the located error) | C1 |
| MU8 `g P^T A^-1 P` dropped | 1223 | T1 (`6.65e-2`) | T1 |
| MU9 deformable normal reversed in `project` | 1177 | B1, S1, I1 test, I3pe, A6, all DG rows | B1; I1 |

Nine of nine caught by a registered check. MU7 is committed as `crates/rcfd-fem/tests/sa_contact.mutation.patch`
(8c7989ef, made with `git diff`, `git apply --check` clean), first line `# expect-fail: cargo test --release -p rcfd-fem
--target-dir target/mutation --test sa_contact`.

### Deviations

1. The heavy Hertz record (command 2) was registered "alone on the machine"; two cargo processes of other agents were
   running. Its numbers are deterministic and equal ADR 0507's; only its time (247.6 s) may be affected.
2. The new test differs from the registered copy in two places that change no number: `Checks::less` is left out (unused,
   it would fail clippy), and one `println!` of the ring and shaft element counts reads `Fit::shaft`, which the I3 row
   used and which would otherwise be an unread field.

### Not run

ADR 0507's ignored records and ADR 0519's N1 and N2 (by the registration). No `npm test` (no Studio file touched).

### Size

Size (actual): done; 1; 1 (the heavy Hertz record); 1 (answered 2026-12-04); about 150000

### Decision

**Done** by the registered rule, with a6 as the maintainer restated it: a1 by P1, P2; a2 by B1, S1; a3 by H1 to H4; a4 by
I1, I2 in plane stress; a5 by T1, T1r; a6 by A6; a7 by C1; every other row met; the defaults bit-identical (B0, B1h); each
of MU1 to MU9 caught by a registered check.

## For the lead: roadmap entries

> Proposed status of F-427: done.

> ADR 0978, 2026-12-04, done: ADR 0507's checks run again on main with no amendment and no library change, the interference fit's shaft in ADR 0513's form and clause a6 in the maintainer's restatement of 2026-12-04 (ADR 0519's bound): bar 1.1e-11, blocks 2.4e-14, Hertz radius, peak and approach 3.0e-4, 7.6e-4, 6.1e-4 with 13 nodes, plane-stress fit pressure 8.0e-3 and hoop 3.6e-3 (2 percent), tangent 2.3e-10, 0 violations of r_{k+1} <= max(10 r_k^2, 1e-12) with largest ratio 4.38, cycling located; defaults bit-identical; nine of nine mutations caught (MU7 committed).

The acceptance's sentence for a6 is the lead's to restate at the merge, as the maintainer's answer says. No follow-up.
