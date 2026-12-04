# ADR 0977: F-426 registration: ADR 0456's checks again on main, with the consistent joint couplings of F-543 and the mortar tie

Status: **REGISTERED 2026-12-01, written before any code of F-426 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read" were
read, and the numbers below are taken from the addenda of ADR 0456 and ADR 0460, not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f426-tied-joints-unamended.md` ([the brief](briefs/f426-tied-joints-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f426-tied-joints-unamended`, at
the brief's commit 1377d2c6. Scratch folder `E:/projects/cfd/w49i-work/f426-tied-joints-unamended-scratch`. This is a
further registration of roadmap item F-426 under rule 13; its parent is
[ADR 0456](0456-f426-registration-tied-meshes-joints-cyclic-extensions.md) (work package SA-19 of
[ADR 0310](0310-structural-solver-advanced-tier-plan.md)), whose checks it runs again, and the joint couplings are those of
[ADR 0460](0460-f543-registration-consistent-joint-couplings.md) (F-543).

Size (agent): partial; 1; 0; 1; 160000

**This registration finds that the acceptance's own words fix a set-up that the corrected form changes (section "The
acceptance's words against the corrected form"). By the brief the work stops after this registration: no check is run, the
item stays partial, and the lead decides.** The checks, the run and the mutations below are registered in full so that the
run can be issued as written once the question is answered.

## The item and the lead's decision

The acceptance of F-426 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. With matching meshes the tied model equals the merged one within 1e-10. Flat non-matching interfaces 2:3 and 3:5 under uniaxial stress: far-end displacement within 0.1 percent and interface stress within the registered 3 percent (a one-sided node-to-surface tie does not pass the patch test exactly), the error falling with an observed order >= 1 under refinement. A cantilever cut in two and tied 2:3 (Tet10 to Hex20): tip deflection within 1 percent of the closed form. The constraint forces of a tie have zero resultant and moment within 1e-10. A node farther from every face than the registered tolerance is refused with its id. Joints: a beam continuing a solid bar and a shell continuing a solid plate give the tip deflection of the one-piece cantilever within 1 and 2 percent. Cyclic: the ring sector of F-394 with a 2:3 boundary has its frequencies within 0.5 percent of the matching sector; a solid disc with nodes on the axis, spinning (index 0): centre stress (3 + nu) rho Omega^2 b^2/8 within 1 percent; a rod on the axis at index 1 has the bending frequency of the beam within 1 percent, and at index 2 its axis nodes are held.

Its gap: "The note says the joint clauses are met by F-543's consistent and rigid couplings. The registered unit-weight
couplings still miss: beam continuing a solid bar 2.25 percent (limit 1), shell continuing a solid plate 2.36 percent (limit
2). The node-to-surface tie's local stress error (0.149) does not fall; only the mortar tie meets the 3 percent clause."

The lead's decision of 2026-11-30 (in the brief): ADR 0456's checks run again on main, registered from the start, the joints
with F-543's consistent couplings and the interface-stress clause on the mortar tie, the acceptance's limits, the other checks
and the mutations as ADR 0456 registered them, limits unchanged, the known-miss records left ignored and unedited, no code
change, no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always); and: "If the acceptance's own words fix a set-up that the corrected form
changes, or require something no check on main can show, the registration says so and the work stops after it: the item then
stays partial and the lead decides." Scope that ADR 0456 names as not covered (curved interfaces, mortar fill, one tie per
slave node, the cyclic extensions outside the static and modal paths) is not this work's.

ADR 0456's clauses are kept: **a0** every limit registered; **a1** matching meshes, tied equals merged within `1e-10`; **a2**
flat 2:3 and 3:5 interfaces under uniaxial stress, far-end displacement within 0.1 percent; **a3** interface stress within 3
percent; **a4** the error falling with an observed order `>= 1` under refinement; **a5** the cantilever cut and tied 2:3, Tet10
to Hex20, tip deflection within 1 percent of the closed form; **a6** zero resultant and moment of the tie's constraint forces
within `1e-10`; **a7** a node farther than the tolerance refused with its id; **a8** a beam continuing a solid bar within 1
percent of the one-piece cantilever; **a9** a shell continuing a solid plate within 2 percent; **a10** the F-394 ring sector
with a 2:3 boundary within 0.5 percent of the matching sector; **a11** the spinning disc with axis nodes, centre stress within
1 percent; **a12** the rod on the axis at index 1 within 1 percent of the beam; **a13** at index 2 its axis nodes held.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0456 in full (the acceptance, the correction of the
roadmap's form for a2 to a4, arithmetic 1 to 8, B1 and the prototype P, D1 to D8, the check table, N1 to N6, Mu1 to Mu11, the
decision rule, amendments 1 and 2, Addendum 1 with the diagnosis of J1 and J2, the lead note); ADR 0460 in full; ADR 0975 for
the form; the F-426 and F-543 entries of `docs/roadmap.json` (by a script); in `crates/rcfd-fem/tests/sa_tie.rs` the header,
`Checks` (lines 27 to 64), `t2_mortar_flat_interfaces`, `t4_node_to_surface_against_prototype`,
`t1_matching_meshes_equal_merged`, `t3_t5_cantilever_tet10_to_hex20`, `g1_gap_refused_with_node_id`, `j1_model`, `j2_model`
and the two known-miss records, `c1_ring_sector_with_a_2_3_boundary`, `c2_spinning_disc_with_nodes_on_the_axis`,
`c3c_c4c_rod_on_the_axis`, `setup_sanity`, the list of its tests and ignored records; in
`crates/rcfd-fem/tests/sa_joint.rs` the header, `j1_model`, `j2_model`, `j1_j2_tip_deflections` and the lines of its other
checks; the test lists of `sa_tie_default_bits.rs`, `sa_joint_default_bits.rs` and the current X1 copy of `sa_scaffold.rs`;
in `crates/rcfd-fem/src/tie.rs` `face_points` and `joint_rows` (lines 1092 to 1307) and the lines named by ADR 0456's mutation
script; ADR 0456's scratch script `w49i-work/f426-scratch/mutate.py` and `mutate.sh` (the eleven search texts and the run);
`verify_patch` of `scripts/push_main.py`; [the tolerance table](../process/tolerances.md); the list of committed
`*.mutation.patch` files (none for `sa_tie*` or `sa_joint*`).

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of ADR
0456 or 0460).

## The acceptance's words against the corrected form

**Joints (a8, a9): allowed.** The words are "a beam continuing a solid bar and a shell continuing a solid plate give the tip
deflection of the one-piece cantilever within 1 and 2 percent"; they name no coupling. ADR 0460's `JointCoupling::Consistent`
on ADR 0456's J1 and J2 set-ups (`sa_joint.rs` `j1_model` and `j2_model` are copies of those of `sa_tie.rs`, lines 427 and
486; the node set `B.one` added there is not used by J1 or J2) is a beam continuing a solid bar and a shell continuing a solid
plate. The corrected form changes nothing the words fix.

**The rod's modal tolerance (a12, a13): allowed.** ADR 0456 amendments 1 and 2 changed the subspace iteration's tolerance of
the test (`1e-6`, 600 iterations, `c3c_c4c_rod_on_the_axis`), a set-up choice the words do not mention; registered from the
start here.

**The tie clauses (a3, a4): the words fix the tie, and the corrected form changes it.** The clause reads "interface stress
within the registered 3 percent (a one-sided node-to-surface tie does not pass the patch test exactly), the error falling
with an observed order >= 1 under refinement". Its own parenthesis gives the reason for a registered tolerance in place of an
exact patch test: the one-sided node-to-surface tie. So the words pair one tie, the node-to-surface tie, with an interface
stress within 3 percent and an error that falls with order `>= 1`. ADR 0456 read the words the same way ("The roadmap pairs
the node-to-surface tie with a 3 percent interface stress and an error that falls with refinement"), called its form "a
correction of the roadmap's form", and registered:

- a2 and a3 on the **mortar** tie (T2a, T2b), whose patch test is exact (ADR 0456 arithmetic 2): its errors are rounding
  (measured at most `5.1e-10`), so nothing can fall with an order under refinement;
- a4 on the node-to-surface **far-end displacement** (T4c, order 1.014 and 1.012), a different quantity from the interface
  stress;
- the node-to-surface interface stress as a check that it does **not** fall (T4d, `>= 0.98`; measured 1.0025 and 0.99996),
  because by ADR 0456 arithmetic 1 its error is a fixed fraction of the nodal force at a fixed mesh ratio (0.149 at 2:3 and
  4:6, 0.101 at 3:5 and 6:10, five times 3 percent).

The corrected form the brief asks for (the interface-stress clause on the mortar tie) is that same form: it puts the 3 percent
on a tie the words do not describe, and the falling order on a quantity the words do not pair with it. And what the words
describe cannot be shown by any check on main: the node-to-surface interface stress is neither within 3 percent nor falling
(arithmetic 1, P, T4d), and the mortar interface stress has no discretisation error to fall. This is the case the brief names
("If the acceptance's own words fix a set-up that the corrected form changes, or require something no check on main can show,
the registration says so and the work stops after it"), and both of its conditions hold.

The other reading exists and is recorded: the parenthesis may be read as the reason the 3 percent is a registered tolerance at
all, not as a choice of tie, and "the error" as the far-end displacement error; under that reading ADR 0456's T2a, T2b and T4c
already answer a2 to a4 and the run below would decide F-426. Choosing between the readings changes what the acceptance of
F-426 asks, which rule 6 leaves to the maintainer; it is not taken here. It is question 1 under "Open questions for the
maintainer".

## Main's code at the checks' paths against what ADRs 0456 and 0460 measured

ADR 0456 made its registered run at 11ec84f8, its rod run at fd4158b1 and its mutations at fa5dd679; ADR 0460 its run and
mutations at 61914a96. On main (1377d2c6), by `git diff --stat` and `git log`:

1. `crates/rcfd-fem/src/tie.rs`: unchanged since 61914a96. Between 11ec84f8 and fa5dd679 it differs by a clippy type alias (4
   lines in, 1 out); between fa5dd679 and 61914a96 ADR 0460 appended 341 lines (`JointCoupling`, `face_points`, `joint_rows`,
   `beam_to_solid_with`, `shell_to_solid_with`) and changed one line of module documentation. The tie and the unit-weight
   couplings ADR 0456 measured are therefore line for line those of main.
2. `crates/rcfd-fem/tests/sa_tie.rs` and `sa_tie_default_bits.rs`: unchanged since 489101a6 (ADR 0456's last test commit; it
   added the ignored diagnosis `j2_shell_strip_diagnosis`, 44 lines, after fd4158b1). `sa_joint.rs` and
   `sa_joint_default_bits.rs`: unchanged since 61914a96.
3. Changed since 61914a96 on the checks' paths, by later items: `cyclic.rs` (657 lines in: shells, beams, two-sided edge
   ties, full-rotor beams), `mpc.rs` (295 lines: shell and beam rows, values of the transformation), `model.rs` (441),
   `loads.rs` (264), `solve.rs` (192), `mesh.rs` (94), `modal.rs` (49), `recover.rs` (45), `builders.rs` (135), `beam.rs`,
   `shell.rs`, `convert.rs` (7), `assemble.rs` (27) in `rcfd-fem`, and in `rcfd-linalg` `eigen.rs` (the factorisations of the
   subspace iteration `lowest_eigenpairs` and the buckling restarts; `symmetric_eigen`, which `joint_rows` uses for the null
   space, is not in a changed hunk) and `sparse_chol.rs`. `hex20.rs`, `constraint.rs` and `mass.rs` are unchanged since
   61914a96. These differences are why the run is made, not a reason to change a limit; B1 and the existing default-bit
   records guard the default paths. ADR 0456's eleven mutation search texts each still occur exactly once (tie.rs lines 438,
   678, 656, 550, 416, 945, 966; mpc.rs 835, 938; cyclic.rs 356, 470).

## Design

No design of its own. The design is ADR 0456 D1 to D8 and ADR 0460 D1; the library is main's, unchanged. Every clause has a
test on main, so no new test file is written. The ignored records of `sa_tie.rs` (`j1_beam_continuing_a_solid_bar_known_miss`,
`j2_shell_continuing_a_solid_plate_known_miss`, `c3_c4_rod_on_the_axis`, `c3b_c4b_rod_on_the_axis`, the two diagnosis tests)
are not edited; the two known-miss records are run once with `--ignored` only to read the negative controls N4 and N5 that
live inside them (their J rows miss by design, as recorded; that failure is the record, not a check of this work).

## Checks

The registered run would be, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-fem --release --test sa_tie --test sa_joint --test sa_tie_default_bits --test sa_joint_default_bits -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_tie known_miss -- --ignored --test-threads=1 --nocapture` (N4, N5)
3. `cargo test -p rcfd-fem --release --test si_cyclic --test si_mpc --test si_cyclic_harmonic --test si_rotating_cyclic --test si_modal_mpc --test sa_scaffold`

then once each `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0456's (for J1R, J2R, W1 to W4 and R1, which run in the same test binary as J1 and J2, ADR 0460's),
unchanged. Estimates are the measured numbers of ADR 0456 Addendum 1 (J1, J2 and their companions: ADR 0460 Addendum 1).
Margins are limit over estimate; for a lower bound, estimate over limit. "Line" is the line of the call that records the row in
`crates/rcfd-fem/tests/sa_tie.rs` unless `sa_joint.rs` is named; each row fails its test through the assertion of the file's
`Checks::finish` (`sa_tie.rs` line 63).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a1 | Hex8 and Hex20 bars, NTS and mortar, tied against merged: max abs difference over max abs (`t1_matching_meshes_equal_merged`, line 274) | `<= 1e-10` | the acceptance of F-426 | `4.05e-14` | 2.5e3 | code verification |
| T2a | a2 | mortar, 2:3, 4:6, 3:5, 6:10: abs(far-end error) (`t2_mortar_flat_interfaces`, line 183); also against rounding (line 184) | `<= 1e-3`; `<= 1e-9` | the acceptance (0.1 percent); ADR 0456 T2a | `2.8e-12` | 3.6e8; 357 | code verification |
| T2b | a3 | mortar: largest abs(sigma_xx - 1) at the integration points of the elements touching x = 1 (line 185); also against rounding (line 186) | `<= 0.03`; `<= 1e-9` | the acceptance (3 percent); ADR 0456 T2b | `5.1e-10` | 5.9e7; 2.0 | code verification |
| T2c | a2, a3 | mortar: largest abs of every other stress component there (line 187) | `<= 1e-9` | ADR 0456 T2c | `5.8e-10` | 1.7 | code verification |
| T4a | a2 (NTS) | NTS far-end error against the prototype P, relative (`t4_node_to_surface_against_prototype`, line 202) | `<= 1e-6` | ADR 0456 T4a; tolerance table, "Same discrete problem by two routes" | `2.7e-11` | 3.7e4 | code verification |
| T4b | a3 (NTS) | NTS largest point and element-mean errors against P, relative (lines 207, 208) | `<= 1e-6` | ADR 0456 T4b; tolerance table, "Same discrete problem by two routes" | `3.9e-11` | 2.6e4 | code verification |
| T4c | a4 | NTS far-end error, observed order log2(e1/e2), 2:3 to 4:6 and 3:5 to 6:10 (lines 215, 216) | `>= 1` | the acceptance of F-426 | `1.0142`; `1.0124` | 1.01 | solution verification |
| T4d | a4 (ADR 0456's correction) | NTS largest point error, level 2 over level 1 (lines 217, 218) | `>= 0.98` | ADR 0456 T4d | `1.0025`; `0.99996` | 1.02 | solution verification |
| T3 | a5 | cantilever Hex20 to Tet10 tied 2:3, mortar: rel(delta, delta_T) (`t3_t5_cantilever_tet10_to_hex20`, line 317) | `<= 0.01` | the acceptance of F-426 | `5.77e-5` | 173 | solution verification |
| T3b | a5 | the same, NTS (line 317) | `<= 0.01` | the acceptance of F-426 | `8.36e-5` | 120 | solution verification |
| T5 | a6 | T3 and T3b: resultant and moment of the constraint forces over the interface nodes, normalised (lines 334, 339) | `<= 1e-10` | the acceptance of F-426 | `3.3e-13` | 300 | code verification |
| G1 | a7 | a slave node moved by 0.1 h_m refused as `TieGap` of that node (line 399), distance and tolerance relative (lines 404, 405); moved by 0.02 h_m accepted, distance relative (line 417); both methods | node id; `<= 1e-12` | the acceptance; ADR 0456 G1 | node 62; `8.9e-16` | 1.1e3 | code verification |
| J1 | a8 | ADR 0456's J1 with `beam_to_solid_with(.., Consistent)`: rel(delta, delta_T), L = 2 (`sa_joint.rs` `j1_j2_tip_deflections`, line 352) | `<= 1e-2` | the acceptance of F-426 (1 percent) | `5.44e-6` | 1.8e3 | solution verification |
| J2 | a9 | ADR 0456's J2 with `shell_to_solid_with(.., Consistent)`: rel(delta, delta_T), L = 1 (`sa_joint.rs`, line 368) | `<= 2e-2` | the acceptance of F-426 (2 percent) | `5.56e-4` | 36 | solution verification |
| J1R | a8 (same test) | J1 with `Rigid` (`sa_joint.rs`, line 352) | `<= 1e-3` | ADR 0460 J1R | `9.09e-6` | 110 | solution verification |
| J2R | a9 (same test) | J2 with `Rigid` (`sa_joint.rs`, line 368) | `<= 2e-3` | ADR 0460 J2R | `5.56e-4` | 3.6 | solution verification |
| W1-W4 | a8, a9 (same binary) | dual nodal forces of the consistent couplings against `traction_field_loads` (`sa_joint.rs` `w1_to_w4_consistent_nodal_forces`, lines 263, 269, 281, 298); 13 of 13 face nodes loaded (line 288) | `<= 1e-12`; 13 of 13 | ADR 0460 W1 to W4 | `2.6e-15`; 13 | 380 | code verification |
| R1 | a8, a9 (same binary) | the four couplings exact for the six rigid motions, also the lever N3 of ADR 0460 (`sa_joint.rs` `r1_n3_six_rigid_motions`, line 329) | `<= 1e-12` | ADR 0460 R1 | `1.6e-13` | 6.2 | code verification |
| C1 | a10 | ring sector, two parts tied, mortar interpolation, against the matching sector: max rel frequency, k = 0 to 6 (`c1_ring_sector_with_a_2_3_boundary`, line 657) | `<= 0.005` | the acceptance of F-426 | `3.88e-3` | 1.29 | solution verification |
| C1b | a10 | the same, NTS interpolation (line 657) | `<= 0.005` | the acceptance of F-426 | `3.88e-3` | 1.29 | solution verification |
| C2 | a11 | spinning disc with axis nodes: max over the points of the elements on the axis of abs(sigma - s)/sigma_c, xx and yy (`c2_spinning_disc_with_nodes_on_the_axis`, line 828) | `<= 0.01` | the acceptance of F-426 | `1.00e-3` | 10 | solution verification |
| C2b | a11 | the in-plane unknowns of the axis nodes have empty rows (line 835) | holds | ADR 0456 C2b | 3 nodes | none | code verification |
| C3 | a12 | rod at k = 1 against Beam2, modal tolerance `1e-6`, 600 iterations: rel(f, f_beam) (`c3c_c4c_rod_on_the_axis`, line 1102) | `<= 0.01` | the acceptance of F-426 | `4.24e-3` | 2.36 | solution verification |
| C4 | a13 | rod at k = 2: every axis-node unknown held (line 1112); C4b at k = 1: axial held (line 1132), two of four in-plane free (line 1137) | holds | the acceptance; ADR 0456 C4 | 61 nodes | none | code verification |
| S0 | set-up | every registered model builds its transformation (`setup_sanity`, no assertion of a number) | runs | ADR 0456 D7 | runs | none | code verification |
| B1 | rule 3 | `sa_tie_default_bits` `b1_default_bits` (13 words) and `sa_joint_default_bits` `b1_default_joint_bits` (6 words) against their `BASE`; `baseline_hashes` | equal | rule 3; tolerance table, "Bit-identity of default output" | equal | none | unchanged default output |
| B1e | rule 3 | the existing `si_cyclic`, `si_mpc`, `si_cyclic_harmonic`, `si_rotating_cyclic`, `si_modal_mpc` and `sa_scaffold` pass (their ignored records not run) | pass | ADR 0456 B1 | pass | none | unchanged default output |
| X1 | ADR 0456 D8 | the current X1 copy, `x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429` (`sa_scaffold.rs` line 3710, row `tie` landed at line 3731), passes | passes | ADR 0456 X1 (the copy of the day, ADR 0291 pattern) | passes | none | code verification |

Rule 15: every limit cites the acceptance of F-426, ADR 0456's or ADR 0460's registered limit, or a row of the tolerance
table; none rests on an estimate of this registration.

### Negative controls (rule 16), as ADR 0456 registered them

| Id | Set-up | Expected | Where |
|---|---|---|---|
| N1 | C1's two-part sector with the cyclic constraint without options | refused by `boundary`, key `cyclic` | `c1_ring_sector_with_a_2_3_boundary`, line 669 |
| N2 | C2's sector without `axis_nodes` | refused, key `cyclic` | `c2_spinning_disc_with_nodes_on_the_axis`, line 844 |
| N3 | low set given as high also, `axis_nodes` | refused, "from the axis" | same test, line 856 |
| N4 | J1 without the joint rows | the static solve refused | `j1_beam_continuing_a_solid_bar_known_miss`, line 482 (run 2) |
| N5 | J2 with a shell node moved by 0.01 in y | `shell_to_solid` refused naming the node | `j2_shell_continuing_a_solid_plate_known_miss`, line 547 (run 2) |
| N6 | `full_rotor` of C2 | refused, key `cyclic` | `c2_spinning_disc_with_nodes_on_the_axis`, line 865 |

Run 2 also prints the two known-miss J rows; they are expected at ADR 0456's recorded `+2.25e-2` and `+2.36e-2` and are not
rows of this registration.

### Mutations (rule 16)

ADR 0456's eleven mutations, run again with ADR 0456's search texts (`w49i-work/f426-scratch/mutate.py`, copied to the
scratch folder) except Mu6 and Mu7, on a `git archive` copy of the branch in the scratch folder, `cargo test` with
`--target-dir target/mutation`, one mutation at a time, with run 1's first command per mutation. Before each run `git diff
--stat` (the copy is made a git repository for this) must show the change; that the mutated code is reached is shown by the
catching check, or, for a mutation not caught, by a print added in the copy only. Lines are main's (1377d2c6).

| Id | Mutation | File, line | Expected to catch |
|---|---|---|---|
| Mu1 | NTS weights replaced by the nearest master node (weight 1) | `tie.rs` 438 | T4a |
| Mu2 | mortar `D` lumped | `tie.rs` 678 | T2a, T2b |
| Mu3 | mortar rule: one point per clipped triangle | `tie.rs` 656 | T2b or T1 |
| Mu4 | clipping drops the closing edge | `tie.rs` 550 | T2 or T3 |
| Mu5 | gap check disabled | `tie.rs` 416 | G1 |
| Mu6 | joint: the three rotation rows of the reference node dropped: in `joint_rows`, `if free.contains(&d) {` becomes `if free.contains(&d)` joined with `d % 6 >= 3` by a logical or | `tie.rs` 1275 | J1 (and J2) |
| Mu7 | joint: the solid-node coefficients of the rotation rows negated: in `joint_rows` the line `let coef ... / scale(d);` multiplied by `-1` when `d % 6 >= 3` | `tie.rs` 1296 | J1, J2 |
| Mu8 | cyclic interpolated rows: `s` replaced by `-s` | `mpc.rs` 835 | C1 |
| Mu9 | axis rows not generated | `mpc.rs` 938 | C2b, C4 |
| Mu10 | interpolation: low faces rotated by `R^-1` | `cyclic.rs` 356 | C1 |
| Mu11 | matched cyclic pairs in reverse order | `cyclic.rs` 470 | B1 |

Mu6 and Mu7: ADR 0456 registered them on "the beam joint" and "the shell joint", the rows J1 and J2 measure. In ADR 0456 those
rows came from `tie::coupling` (its script's texts at `tie.rs` 945 and 966); in this registration J1 and J2 run on
`joint_rows` (the consistent coupling), so Mu6 and Mu7 are applied there, in the form ADR 0456 ran them (rotation rows
dropped; rotation coefficients of the solid nodes negated, both joints). ADR 0456's literal texts in `tie::coupling` reach no
check of the table above (only the two ignored known-miss records use that function) and are not run.

**Committed mutation.** No patch is committed for `sa_tie*` or `sa_joint*`. Mu6 would be committed as
`crates/rcfd-fem/tests/sa_joint.mutation.patch` (made with `git diff` of the one-line change), first line
`# expect-fail: cargo test -p rcfd-fem --release --test sa_joint j1_j2_tip_deflections` (the test exists and is not
ignored). Because the work stops after this registration, it is not committed now; it belongs to the run once issued.

## Decision rule

**done** for F-426 if every clause (a1 to a13) holds in its registered run with no amendment, the defaults are bit-identical
(B1, B1e), each negative control is as expected and each mutation is caught by a registered check; **partial** otherwise. If
the work stops after this registration (the finding above), no run is made and F-426 stays **partial**.

## Open questions for the maintainer

1. **What a3 and a4 of F-426 ask.** The acceptance pairs the one-sided node-to-surface tie with an interface stress within 3
   percent and an error falling with order `>= 1`; arithmetic 1 of ADR 0456 shows that tie's interface stress error is about
   0.15 at 2:3 and does not fall, and the mortar tie's error is rounding. Options: (a) read the acceptance as not fixing the
   tie (the parenthesis gives the reason for a registered tolerance; "the error" is the far-end displacement error) and issue
   the run of this registration unchanged; (b) restate the clause in the roadmap as ADR 0456 corrected it ("interface stress
   within 3 percent with a mortar tie; the node-to-surface far-end displacement error falling with order >= 1, its local
   stress error not falling") and then issue the run of this registration unchanged; (c) keep the words and leave F-426
   partial on a3 and a4 (no tie on main can meet them as written; a remedy would be a new tie method, a new item).
   Recommendation: (b): it writes into the acceptance what the arithmetic shows, and the run then decides by numbers alone,
   with no reading of words after the fact. Not taken here: it changes the scope of the acceptance (rule 6).

## What is not covered

ADR 0456's limits stay: curved interfaces, dense mortar rows over large interfaces, one tie per slave node, the cyclic
extensions outside the static and modal paths and outside `full_rotor`, the joints at `nu > 0` (ADR 0460's limit), the shell
drilling rotation at the joint. No library code, no existing test and no golden is changed by this work.

## Addendum 1: stopped after the registration (2026-12-01)

No registered run was made. By the finding of section "The acceptance's words against the corrected form" and the brief, the
work stopped after the registration (commit 03701541). No check, negative control or mutation was run, and no measured number
is reported. No library line, test, ignored record, golden or hash table changed. The Mu6 patch was not committed. The
commands run were these: `cargo test -p rcfd-cli --release --test docs_site` on the registration before its commit (2 passed),
`python scripts/process_report.py --check` (one failure, the generated `docs/adr/index.md` not current, left to the lead by
rule 9), and `python scripts/roadmap_proposals.py check --start 1143` on the proposal file.

Size (actual): partial; 1; 0; 1; 170000

Decision by the registered rule: **partial**. The work stopped after the registration, so F-426 stays partial. Question 1
above is still open and unchanged.

## For the lead: roadmap entries

Proposed status of F-426: **partial** (unchanged).

> ADR 0977, 2026-12-01, partial: a registration that runs ADR 0456's checks again on main with F-543's consistent joint couplings for the joints and the mortar tie for the interface stress, stopped before any run because the acceptance's words pair the one-sided node-to-surface tie with the 3 percent interface stress and an error falling with order >= 1, which the corrected form changes and no check on main can show (that tie's stress error 0.149 does not fall; the mortar tie's error is rounding).

Gap (replaces the previous gap):

> The joints are met only by F-543's couplings outside a registered run of F-426 (unit weights miss 2.25 and 2.36 percent). The acceptance pairs the node-to-surface tie with a 3 percent interface stress falling with order >= 1; that tie's stress error is 0.149 and does not fall, the mortar tie's is rounding. ADR 0977 registers the re-run and waits on the maintainer's reading of that clause (its question 1).

No follow-up items. The same entries are in `docs/roadmap/proposals/0977-F-426.json`.

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (b), clauses a3 and a4 are restated in the roadmap as ADR 0456 corrected them (interface stress within 3 percent with a mortar tie; the node-to-surface far-end displacement error falling with order >= 1, its local stress error not falling), the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day); the lead writes the restatement into the roadmap at the merge, and the run of this registration is issued unchanged.

## Addendum 2: results of the registered run (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, after the maintainer's answer above. The
run of this registration was issued unchanged: no check, limit, set-up or mutation above was changed, and no amendment was
written.

**Main.** `git fetch` gave origin/main 8aa82b72, 60 commits past this branch's base 1377d2c6. Between the two, `git diff
--stat` over `crates/` shows eight files, all new tests or mutation patches of other items (`si_eas_hg15.rs`,
`si_eas_hg6_backtracking_f732.rs` and six `*.mutation.patch` files); nothing in `crates/rcfd-fem/src`,
`crates/rcfd-linalg`, the test files of the run or `baseline_hashes.rs` changed. Main changed nothing at the checks' paths,
so main was **not merged**; the run is on this branch at 781f020f (the code of 1377d2c6).

**How a3 and a4 are judged.** By the maintainer's restatement of 2026-12-04, not by a reading of this work: a3 is "interface
stress within 3 percent with a mortar tie" (rows T2b); a4 is "the node-to-surface far-end displacement error falling with
order >= 1, its local stress error not falling" (rows T4c and T4d). Every other clause is judged by the acceptance as
written.

**Commands**, each run once, with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`: run 1 (the four test
files): 4 + 1 + 9 + 1 passed, 6 ignored records not run, exit 0. Run 2 (`known_miss -- --ignored`): the two records failed as
recorded (J1 `2.2527e-2`, J2 `2.3645e-2`, the known misses of ADR 0456), N4 and N5 met inside them, exit 101 as expected.
Run 3 (`si_cyclic`, `si_mpc`, `si_cyclic_harmonic`, `si_rotating_cyclic`, `si_modal_mpc`, `sa_scaffold`): 11, 18, 9, 7, 10
and 9 passed, their ignored records not run, exit 0. `cargo test -p rcfd-fem --release --lib`: ok, exit 0.
`cargo test -p rcfd-api --release --test baseline_hashes`: 3 passed, 1 ignored, exit 0 (the file unchanged).

### Checks

| Id | Clause | Limit | Measured | Met | Kind |
|---|---|---|---|---|---|
| T1 | a1 | `<= 1e-10` | `4.05e-14` (worst of Hex8 and Hex20, NTS and mortar) | met | code verification |
| T2a | a2 | `<= 1e-3`; `<= 1e-9` | `2.82e-12` (6:10; 2:3, 4:6, 3:5 at most `1.8e-14`) | met | code verification |
| T2b | a3 (restated: mortar) | `<= 0.03`; `<= 1e-9` | `5.13e-10` (6:10; the others at most `3.2e-14`) | met | code verification |
| T2c | a2, a3 | `<= 1e-9` | `5.81e-10` (6:10) | met | code verification |
| T4a | a2 (NTS) | `<= 1e-6` | `2.67e-11` | met | code verification |
| T4b | a3 (NTS) | `<= 1e-6` | `3.94e-11` point, `3.44e-12` element mean | met | code verification |
| T4c | a4 (restated: NTS far-end order) | `>= 1` | `1.014182`; `1.012429` | met | solution verification |
| T4d | a4 (restated: NTS local stress not falling) | `>= 0.98` | `1.002522`; `0.999955` | met | solution verification |
| T3 | a5 | `<= 0.01` | `5.77e-5` (mortar) | met | solution verification |
| T3b | a5 | `<= 0.01` | `8.36e-5` (NTS) | met | solution verification |
| T5 | a6 | `<= 1e-10` | `3.29e-13` (worst of resultant and moment, both ties) | met | code verification |
| G1 | a7 | node id; `<= 1e-12` | node 62 refused (moved 62), both ties; distance `8.9e-16`, tolerance `0`, accepted `8.9e-16` | met | code verification |
| J1 | a8 | `<= 1e-2` | `5.44e-6` (consistent coupling) | met | solution verification |
| J2 | a9 | `<= 2e-2` | `5.56e-4` (consistent coupling) | met | solution verification |
| J1R | a8 (same test) | `<= 1e-3` | `9.09e-6` | met | solution verification |
| J2R | a9 (same test) | `<= 2e-3` | `5.56e-4` | met | solution verification |
| W1-W4 | a8, a9 (same binary) | `<= 1e-12`; 13 of 13 | `2.57e-15` (W4); 13 of 13 | met | code verification |
| R1 | a8, a9 (same binary) | `<= 1e-12` | `1.57e-13` (J2 consistent) | met | code verification |
| C1 | a10 | `<= 0.005` | `3.8768e-3` (mortar interpolation) | met | solution verification |
| C1b | a10 | `<= 0.005` | `3.8763e-3` (NTS interpolation) | met | solution verification |
| C2 | a11 | `<= 0.01` | `1.0028e-3` | met | solution verification |
| C2b | a11 | holds | 3 axis nodes held | met | code verification |
| C3 | a12 | `<= 0.01` | `4.2354e-3` (31.0379 Hz against 30.9070 Hz) | met | solution verification |
| C4 | a13 | holds | k = 2: 61 axis nodes held; k = 1: axial held, two of four in-plane free | met | code verification |
| S0 | set-up | runs | disc 330 nodes, rod 1159 nodes, 61 axis nodes | met | code verification |
| B1 | rule 3 | equal | `b1_default_bits` (13 words) and `b1_default_joint_bits` (6 words) equal to `BASE`; `baseline_hashes` passed | met | unchanged default output |
| B1e | rule 3 | pass | the six files of run 3 passed | met | unchanged default output |
| X1 | ADR 0456 D8 | passes | `x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429` ok | met | code verification |

Negative controls, as registered: N1 (`cyclic` refused, low node 22 with no image), N2 (`cyclic`, node 0 on both
boundaries), N3 (node 1 "0.125 from the axis"), N6 (full rotor refused, key `cyclic`) in run 1; N4 (J1 without the joint rows:
`SingularStiffness` at node 321) and N5 (`shell_to_solid` refused naming shell node 106) in run 2. All six as expected.

### Mutations

On a `git archive` copy of 781f020f in the scratch folder (made a git repository), `--target-dir target/mutation`, one at
a time, run 1's first command each; ADR 0456's search texts except Mu6 and Mu7, applied in `joint_rows` as registered.
Before each run `git diff --stat` showed one file changed: `tie.rs` (Mu1 3 in, 1 out; Mu2, Mu4, Mu5, Mu6, Mu7 1 and 1; Mu3 2
and 2), `mpc.rs` (Mu8, Mu9 1 and 1), `cyclic.rs` (Mu10 2 in, 1 out; Mu11 1 and 1). Mu6 is at `tie.rs` line 1276 (the
registration's 1275 is the line of its `for`), Mu7 at 1296. Because run 1's command stops at the first failing test binary,
`sa_tie_default_bits` ran only where `sa_tie` passed (Mu11).

| Id | Expected | Caught by | Result |
|---|---|---|---|
| Mu1 | T4a | T4a (`3.52` to `12.5` against `1e-6`), T4b, T3b `0.659`, T5 NTS moment `4.8e-2`, C1b `0.437` | caught |
| Mu2 | T2a, T2b | T2a rounding (`3.0e-4`), T2b `4.47e-2` against `0.03`, T2c, T1 mortar `0.323` | caught |
| Mu3 | T2b or T1 | T2b `0.108` against `0.03`, T2a rounding, T2c | caught |
| Mu4 | T2 or T3 | T1 mortar `0.131`, T2a rounding, T2b `9.0e-2`, T2c | caught |
| Mu5 | G1 | G1, both ties: refused `None` | caught |
| Mu6 | J1 (and J2) | J1's test `j1_j2_tip_deflections` fails: the static solve is refused (`SingularStiffness`, node 336, component 3) before the row is recorded; W2 and W4 `1.0` against `1e-12`; R1 test passes with 3 rows | caught |
| Mu7 | J1, J2 | J1 `0.281`, J2 `0.193`; R1 `2.0` | caught |
| Mu8 | C1 | C1 and C1b `0.237` against `0.005` | caught |
| Mu9 | C2b, C4 | C2b, C4, C4b; C2 `0.693` | caught |
| Mu10 | C1 | C1's test: the tied sector refused at set-up (`TieGap`, node 55, distance 0.975); S0 panics too | caught |
| Mu11 | B1 | `b1_default_bits`: "a default path changed its bits"; `sa_tie` passed | caught |

The copy was restored after Mu11 (`git status` shows only the script's `.orig` copies).

**Committed mutation.** Mu6 is committed as `crates/rcfd-fem/tests/sa_joint.mutation.patch`, made with `git diff` of the
one-line change in the worktree and reverted, first line `# expect-fail: cargo test -p rcfd-fem --release --test sa_joint
j1_j2_tip_deflections`; `git apply --check` passes on this branch, and the same change made that test fail on the copy
(Mu6 above).

### Other commands

fmt and clippy: not run, no crate's source was touched (the only file under `crates/` is the patch). `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1143` and `python scripts/process_report.py
--check`: results in the report to the lead; a failure only on the generated `docs/adr/index.md` is left to the lead (rule 9).

### Deviations

None from the registration. Noted: Mu6's line number (1276, not 1275); Mu6 and Mu10 are caught by their expected tests
through a refused solve or a refused set-up rather than through the row's limit; run 1's command stops at the first failing
binary, so B1 ran under Mu11 only (as the registration's command does).

Size (actual): done; 0; 0; 0; 110000

Decision by the registered rule: **done**. Every clause a1 to a13 held in the registered run with no amendment (a3 and a4 by
the maintainer's restatement of 2026-12-04), the defaults are bit-identical (B1, B1e, `baseline_hashes`), the six negative
controls are as expected and each of the eleven mutations is caught by a registered check.

## For the lead: roadmap entries (addendum 2)

Proposed status of F-426: **done**, with clauses a3 and a4 restated in the acceptance as the maintainer answered on
2026-12-04 (the lead writes that restatement at the merge).

> ADR 0977, 2026-12-04, done: ADR 0456's checks run again on main with F-543's consistent joint couplings, every clause met with no amendment (beam joint 5.4e-6, shell joint 5.6e-4, mortar interface stress 5.1e-10, node-to-surface far-end order 1.014 and 1.012), defaults bit-identical and all eleven mutations caught.

No gap (the item is proposed done). No follow-up items. The same entries are in `docs/roadmap/proposals/0977-F-426.json`.

Results of the other commands of addendum 2 (2026-12-04): `cargo test -p rcfd-cli --release --test docs_site` 2 passed;
`python scripts/roadmap_proposals.py check --start 1143` on the proposal gave "F-426: partial -> done; gap removed; note +
317 characters"; `python scripts/process_report.py --check` gave one failure, the generated `docs/adr/index.md` not current,
left to the lead (rule 9).
