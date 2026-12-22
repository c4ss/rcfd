# ADR 1352: F-1254 registration: the stress stiffening of a rigid set

Status: **REGISTERED 2026-12-22, written before any code of F-1254 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
[docs/adr/briefs/f1254-rigid-region-stiffening.md](briefs/f1254-rigid-region-stiffening.md) and follows `docs/process/agent-rules.md`, version 7.
Branch `f1254-rigid-region-stiffening`, base be2bcb4f1 (the fixed commit of every comparison), scratch folder
`E:/projects/cfd/w49i-work/f1254-rigid-region-stiffening-scratch`.

Size (agent): partial; 0; 0; 1; 450000

## The item

The acceptance of F-1254 in `docs/roadmap.json`, by clause: (a1) every limit not stated there is registered here before the run; (a2) an opt-in adds to
the pre-stressed, buckling and rotating analyses the second-order term of the loads that act on a rigid set (dead, pressure and
centrifugal loads and the forces of its neighbours); (a3) on the rigid box on springs of [ADR
1280](1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md) at 10 rad/s the eigenvalues of the rotations are 1489.466 and
2525.860 1/s^2 within 1e-6; (a4) the block of ADR 1280 with its modulus raised by 1e3 and 1e6 approaches the rigid result in
`[rotating]` at first order; (a5) without the opt-in every result keeps its bits.

## What was read, and what was computed beforehand

`rcfd-fem`: `geometric.rs`, `buckling.rs`, `mpc.rs`, `rotating.rs`, the callers of `assemble_geometric` in `harmonic_direct.rs`, `follower.rs`,
`beam_warping.rs`, `gyro.rs`; `rcfd-api`: `solid_case.rs` (the tables of ADR 0863), `solid_case/rigid_region.rs`, the test of ADR 1280 and the
tests that pin the schemas; ADRs 1280 and 1307. No external source: the term is derived below from first principles.

Computed beforehand, by a few lines of Python from the closed forms below alone (no code of rcfd, nothing compiled): the root `kL` = 1.0768740 of
the column, and the first tension frequency of T1, 5.474584 rad/s with the term and 4.415535 without.

## Derivation

**The motion.** A rigid set follows its reference point `p` with the translation `t` and the rotation vector `w`. Node `a` at `r_a = x_a - p` moves by
`u_a = t + (exp([w]) - I) r_a = t + w x r_a + 1/2 w x (w x r_a) + O(w^3)`. The library's rows are the first two terms.

**The energy.** Let `W(u)` be the energy of everything else: the elements, the supports and the dead loads, `Pi = W(u(t, w))`. Its second variation is
the first-order motion in the second derivative of `W`, which is `T^T (K + K_sigma) T` as today, and the second-order motion in the first
derivative of `W`. With `f_a = -dW/du_a` at the pre-stressed state, the force on node `a` from everything but the rigid set's own constraint,

`Pi_2 = 1/2 q^T T^T (K + K_sigma) T q - 1/2 sum_a f_a . (w x (w x r_a))`.

With `w x (w x r) = w (w . r) - r (w . w)` the last term is `1/2 w^T H w`,

**`H = sum_a [ (f_a . r_a) I - 1/2 (f_a r_a^T + r_a f_a^T) ]`.**

`f_a` holds the dead, pressure and centrifugal loads, the internal forces of the elements at the node and the springs. An element that lies wholly in
the set has no strain and adds nothing. As `u(t, w)` enters the centrifugal potential in full, its spin softening stays `T^T M_perp T`.

**What it does not depend on.** In equilibrium `sum f_a = 0` and `sum r_a x f_a + sum m_a = 0`, `m_a` the moments on nodes with rotations. Then `H` is the
same for every reference point. Moments add nothing to `H`: a node's rotation unknown is `w` itself, to every order.

**The stiff limit.** For an elastic region with the discrete stress `S`, the linear field `u = w x r` is in the element space, so
`phi^T K_sigma phi = int tr([w] S [w]^T)` and `int S_ij = sum_a f_a,i r_a,j` (the discrete equations tested with a linear field). The two give
`w^T H w`. So `H` is the limit of the region's own `K_sigma` as its modulus grows, on the same mesh, and the error is of first order in
the inverse factor. That is a4, and it is why ADR 1280, Arithmetic 6, saw the difference.

**The loads are dead.** A pressure enters with its nodal forces of the reference state, as it does for an elastic region in the same analyses.
The load stiffness of a follower pressure is another term and is not part of this item.

**Other constraints on the nodes of the set.** With the Lagrangian the same expansion holds with the forces of the other constraints in `f_a`. The
static result gives, per unknown, the sum of all constraint forces `rho = K u - f`. Where a node of the set is prescribed, its reaction `c` is found from
the balance of the set, six equations. Where they leave a combination `n` of reactions open, that combination must add nothing to `H` on the
rotations the constraints admit (it does not on a plane of symmetry); otherwise the case is refused by name. A node of the set
in a linear constraint, in another rigid set or in a cyclic constraint is refused by name.

## Design

**D1. Where.** A new module `crates/rcfd-fem/src/rigid_stiffening.rs` computes `H` of every rigid set from a model and its static result. `Prestress` carries
the term: `Prestress::with_rigid_sets(model, result)` adds it, `scaled` scales it. Without the call nothing is stored and `assemble_geometric`
does what it did. So the pre-stressed modes and the buckling factors have the opt-in through the pre-stress they are given.

**D2. On the mesh unknowns.** The term is put on the unknowns of a few nodes of the set and not on the reference, which the matrices of the library do
not hold. `w = B u` with `B` exact for a rigid motion: the rotation of a node of six unknowns, or else, from three nodes of the set with the
differences `v`, `d` of position and displacement, `w = J^-1 sum v x d`, `J = sum (|v|^2 I - v v^T)`. `G = B^T H B` is added to `K_sigma`; the
transformation then gives `H`. If all nodes lie on one line `e` and none has rotations, `w = v x d/|v|^2`; the balance gives `H e = 0`.

**D3. The rotating part.** `RotatingOptions::rigid_set_stiffening` (default false) adds the term of the static solve at 1 rad/s, which scales with
`Omega^2` as `K_sigma,1` does. It is refused with `stress_stiffening` off, and on a sector. The matrices are brought to one pattern when
`G` has entries outside the stiffness pattern.

**D4. The case key, held.** `rigid_set_stiffening = true` in `[buckling]`, `[prestressed_modal]` and `[rotating]`: a boolean, default false, left out of the
settings text and the hash at the default. It is refused without `[rigid_sets]` and with `stress_stiffening = false`. It changes the digest of
`intermediate_schema()`, which existing tests pin, so it is on a local branch `f1254-held-case-key` on top of this one, not pushed, until the maintainer has
answered. Found by reading: `solid_case_nl_transient_f1142.rs` (`R0_SCHEMAS[1]`), `solid_case_nonlinear_default_bits_f973.rs` (`S0[1]`),
`solid_node_set_selectors_f1028.rs` (`S0[1]`), `solid_rigid_modes_f1080.rs` (`R0[1]`), `solid_keys_in_schema_f1074.rs` (`G1[1]`). None is edited.

## The cases

**The box** of ADR 1280: 3 x 2 x 1 about the origin, 24 nodes, all rigid, `rho` = 7850, `m` = 47100, `I` = 19625, 39250, 51025, springs 1e6, 2e6, 3e6 N/m per node, modulus
2e6 (ADR 1280, Q3). Spinning about z at `W`: `H = W^2 diag(J_yy, J_xx, J_xx + J_yy)` with `J = int rho x x^T`, so the rotation about z is `76e6/I_z` =
1489.466 and that about y `96e6/I_y + 0.8 W^2` = 2525.860, the numbers of the acceptance. Under the end tractions `+-t` along x: `V = t A L_x = 6 t`,
`H = V diag(0, 1, 1)`, so `(76e6 + V)/I_z` and `(96e6 + V)/I_y`, and with `V < 0` the buckling factors `76e6/|V|` and `96e6/|V|`.

**The column with a rigid end.** A clamped beam, length `L`, bending stiffness `EI`, with a rigid extension `c`, a dead force `P` pressing at its far end.
With `delta` the deflection of the loaded point `EI v'' = P (delta - v)`, `v = delta (1 - cos kx)`, `k^2 = P/EI`, `delta = v(L) + c v'(L)`:
`k c tan(kL) = 1`. `L` = 1, `c` = 0.5: `kL` = 1.0768740. Without the term the arm `c` has no part in it: `kL = pi/2`. 16 Beam2, `E` = 2.1e11, `A` = 1e-2,
`I_y` = 1e-8, `I_z` = 2e-8, shear factors 1e6 (no shear deflection).

**The same in tension and compression, vibrating.** `EI v'''' - T v'' = rho A w^2 v`, `v = A_1 (cosh ax - cos bx) + A_2 (sinh ax - (a/b) sin bx)`, `a^2, b^2 = sqrt((T/2EI)^2 +
rho A w^2/EI) +- T/2EI`; at `L`, with the mass `m = rho A c` of the extension: `EI v'' + T c v' = w^2 (m c/2 v + m c^2/3 v')` and `-EI v''' + T v' = w^2 (m v + m c/2 v')`.
`I_y` = 1e-9, `I_z` = 4e-9, `rho` = 7850, `T` = 1050 N and -100 N (the first buckling load is 243.5 N).

**The hinged rigid blade.** A rigid bar from `e` = 0.5 to `e + R` = 1.5 on x, pinned at `e`, rotation springs `k` = 1e5 there, spinning at `W` = 100 about z.
From `I b'' + k b + W^2 int rho A s sin b (e + s cos b) ds = 0`: flap `k/I + W^2 (1 + e S/I)`, lag `k/I + W^2 e S/I`, `S/I = 3/(2R)`. The pin is a prescribed node
of the set. 4 Beam2, `I` = 1e-10, `E` = 2e6.

**The block** of ADR 1280 in `[rotating]`: axis z through (-1, 0.5, 0.5), `W` = 1000 rad/s. `e(f) = |lambda(f)/lambda_rigid - 1|` of the first eigenvalue, with the term on the
rigid side. The region alone moves softly, on six motions: subspace 6, residual test `backward`, 1e-12.

## Checks

New tests: `crates/rcfd-fem/tests/rigid_stiffening_f1254.rs` (B, T, R, I, P, F), `crates/rcfd-api/tests/solid_rigid_stiffening_f1254.rs` (K, E), which builds
its models from case texts and sets the opt-in by the library; on the held branch `solid_case_rigid_stiffening_key_f1254.rs` (S).

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | a3 | the box at `W` = 10: five eigenvalues 409.554, 919.108, 1489.466, 1528.662, 2525.860, each from its formula | `<= 1e-6` relative each | acceptance a3 | 1e-12 | 1e6 | code verification |
| K2 | a2 | the box pre-stressed by `t` = 1e6 Pa: the five lowest eigenvalues | `<= 1e-6` each | tolerance table, "agreement with a closed form" | 1e-12 | 1e6 | code verification |
| K3 | a2 | the box, `t` = -1e6 Pa: two buckling factors 12.6667 and 16 | `<= 1e-6` each | as K2 | 1e-12 | 1e6 | code verification |
| E1 | a4 | the block: order `log10(e(1e3)/e(1e6))/3` | in [0.9, 1.5] | tolerance table, "observed order of accuracy" | 1.0 | 1.1 | solution verification |
| E2 | a4 | `e(1e3)`, `e(1e6)` | `<= 2e-2`, `<= 2e-5` | the limits of ADR 1280, S2, at the same factors | 4e-3, 4e-6 (from its M1) | 5 | solution verification |
| B1 | a2 | the column: two buckling factors, one per plane | `<= 1e-6` each | as K2 | 3e-8 | 30 | code verification |
| T1 | a2 | the vibrating beam, `T` = 1050: first mode of each plane | `<= 1e-5` relative in the eigenvalue | tolerance table, "agreement with a closed form", tighter than its 1e-3 for the continuum | 5e-7 (rotary inertia) | 20 | code verification |
| T2 | a2 | the same, `T` = -100 | as T1 | as T1 | 5e-7 | 20 | code verification |
| R1 | a2 | the blade: lag and flap | `<= 1e-6` each | as K2 | 1e-7 (rotary inertia) | 10 | code verification |
| I1 | a2 | B1 with the reference at (1.3, 0.2, -0.1) against B1 | `<= 1e-8` relative | tolerance table, "same discrete problem by two routes" | 1e-11 | 1e3 | code verification |
| P1 | a2 | the box with the face `z` = -0.5 held in z (many redundant rows), `V` = -6e7: the lowest eigenvalue `(76e6 + V)/I_z` | `<= 1e-6` | as K2 | 1e-12 | 1e6 | code verification |
| F1 | a2 | refusals by name: a node of the set in a linear constraint; in a second rigid set; a cyclic model; a result without reactions; the option with `stress_stiffening` off; two nodes held along their line with rotations free | 6 of 6 | Derivation; D3 | 6 | exact | code verification |
| N1 | a2 | negative control of B1: without the opt-in the factors are those of `kL = pi/2`, and their ratio to B1's | `<= 1e-6`; `>= 2` | the row it controls | 2.13 | 1.06 | code verification (negative control) |
| N2 | a4 | negative control of E1: `e(1e6)` with the term left out of the rigid side | `>= 1e-3` | E2 | 1e-2 | 10 | code verification (negative control) |
| N3 | a3 | negative control of K1: without the opt-in 1389.466 and 2435.860 (ADR 1280, K3) | `<= 1e-6` each | as K1 | 1e-12 | 1e6 | code verification (negative control) |
| D1 | a5 | unedited: `si_geometric`, `si_prestress_mpc`, `si_rotating`, `si_buckling_mechanism`, `sa_geometric_struct_bits`, `sa_geometric_struct_f558_bits`, `sa_prestress_mixed_bits`, `sa_ortho_rotating_default_bits`, `sa_rotating_cyclic_shells_default_bits`, `sa_ortho_cyclic_prestress_default_bits`, `transient_prestress_f1211` (`rcfd-fem`); `solid_case_rigid_region_f1121`, `si_solid_case_default_bits`, `solid_keys_in_schema_f1074`, `solid_speed_history_prestress_f1211` (`rcfd-api`); `rcfd-fem --lib`, `rcfd-api --lib`; `baseline_hashes` | pass | acceptance a5; rule 3 | pass | exact | unchanged default output |
| S1 | a2, held | the case key in the three tables gives K1, K2 and K3 | as those rows | those rows | 1e-12 | 1e6 | code verification |
| S2 | a5, held | `intermediate_schema()` less the three keys has the base's digest 0x0bb60c9a093c4d8c; the settings text and hash of a file without the key are those of the same file on the base tree of defaults (`D1` of `solid_keys_in_schema_f1074`) | equal | rule 3 | equal | exact | unchanged default output |
| S3 | a2, held | refusals at the key with its line: a wrong type, no `[rigid_sets]`, `stress_stiffening = false` | 3 of 3 | D4 | 3 | exact | code verification |
| S4 | held | the five tests of D4 fail at the one digest each and no other test of the four crates that names the solid case fails; the new digests are recorded | 5 of 5; 0 others | D4 | as stated | exact | unchanged default output |
| L1 | rule 7 | `docs_site`; `rustfmt --check` and clippy of the two crates; `git apply --check` of every patch; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check` | 0 failures, generated files that are not current apart | rule 7 | 0 | exact | code verification |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations** (rule 16), each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the sign of `H` | B1 (committed as `rigid_stiffening_f1254.mutation.patch`), K1 |
| MU2 | `H` without `(f . r) I` | K1, B1 |
| MU3 | the reactions of prescribed nodes left out | R1 |
| MU4 | the open combinations of reactions not tested | F1 |
| MU5 | the matrices of the rotating part not brought to one pattern | K1 |
| MU6 | `RotatingOptions::rigid_set_stiffening` ignored | K1, R1 |

## Decision rule

**Done** if every row holds with no amendment, the mutations are caught by the tests named, and the maintainer has approved the edits of D4 and the key is merged with
them. **Partial** if only that approval is missing, or a row is missed, met only after an amendment, or a mutation survives. **Todo** if the run cannot be made.

## What is not covered

Follower loads (the load stiffness of a pressure that turns with the set); sectors; rigid sets joined to linear constraints or to one another; `[transient]` and
`[harmonic]` with a pre-stress; large rotations; the moment terms of the beams' own geometric stiffness (ADR 0508), which stay an option of their own;
a check of the whirl and split modes with the term, whose operator holds it.

## Open questions for the maintainer

1. The case key changes one digest in each of the five tests of D4.
   - (a) Approve these five digests, re-recorded to the values the run gives; the held branch is merged. **Recommended**: S2 shows that the schema gains only the
     three keys.
   - (b) No key: the opt-in stays in the library, and F-1254 stays partial.

## Amendment 1 (2026-12-22, before any build or run): the order of two held changes

Part B of [ADR 1307](1307-f1074-registration-solid-keys-in-the-schema.md) (local branch `f1307-held-main-keys`) waits for the maintainer too, and it moves the
same digests as the key of D4. Read from that branch: the digest of `intermediate_schema()`, today `0x0bb60c9a093c4d8c`, is `0x940f0f625b23ef64` there in
`solid_case_nl_transient_f1142.rs`, `solid_case_nonlinear_default_bits_f973.rs`, `solid_node_set_selectors_f1028.rs` and `solid_rigid_modes_f1080.rs`. In
`solid_keys_in_schema_f1074.rs` part B takes its own keys out before the digest, so `G1[1]` moves by the key of D4 only.

If both are approved, whichever lands second records its values on top of the first and says so in its ADR. For this item that means: the five digests, and
the base digest in S2 (`BASE[0]` of `solid_case_rigid_stiffening_key_f1254.rs`), are those of the tree the key is merged into. The values of the registered run are for
the tree of be2bcb4f1 without part B. The check of S2 stays the same: the schema less the three keys equals the schema before them.

## Amendment 2 (2026-12-22, before any build or run): target folders

Every source tree has a `CARGO_TARGET_DIR` of its own: this branch, the held key branch and each copy (one per mutation, and that of the digest proof). The run script refuses a folder that another tree has used. No row changes.

## Amendment 3 (2026-12-22, after the registered run on b3ef2f834, before the corrected run): two defects of the code

The registered run of the main rows was made once. K3 and one part of L1 were missed; every other main row was met. Both misses are defects of the library code of this item, not of a set-up: no limit and no test changes.

- **K3.** `lowest_buckling_factors` refused with "K_sigma is not symmetric at row 1, column 4". A probe (one extra run of that test, printing the reduced matrix; the print is not kept) shows why. The reduced `K_sigma` of the box is right: -6e6 N m on the rotations about y and z, zero elsewhere, up to entries of 1e-11 to 3e-10
  of rounding. The solver compares `a_rc - a_cr` with 1e-12 times the root of the product of the two diagonals. On a model that is one rigid set the translations have a zero diagonal in `K_sigma`, so any rounding fails the test. An elastic part next to the set gives its unknowns a diagonal, which is why B1 passed.
  Correction, in `buckling.rs`: where the pre-stress holds the term of a rigid set, the reduced `K_sigma` is replaced by the mean of itself and its transpose. The exact matrix is symmetric (`H` and the element matrices are), so this changes rounding only. Without the opt-in nothing is done, so the defaults keep their bits. The solver's test is not changed.
- **L1.** `sa_free_sector_prestress_solids_shells_f683.mutation.patch` no longer applied: the refusal on a sector stood inside the lines the patch needs. It moves above the check of the material axes, so a sector with the option is refused before anything else is read. The patch is not edited.

The corrected run is the whole of the main rows, once, on the commit with both corrections; then the held rows and the mutations. By the decision rule, a row met only after an amendment makes the outcome partial at best; the lead judges that.

## Amendment 4 (2026-12-22, after the corrected run on 5c2b71c5e, before the run of the rows below): the set-up of K3

The corrected run met every main row except K3 (values in the addendum); L1's patch applies again. K3 went past the test of symmetry and was then refused: "the iterated subspace lost rank at iteration 1". Amendment 3 was wrong to call the miss a defect of the code only: the registered set-up cannot be solved by this solver.
`lowest_buckling_factors` iterates `K^{-1} K_sigma` on a subspace of `q` columns, more than the number of factors asked, and needs `q` independent images. The box has 6 unknowns and a `K_sigma` of rank 2 (the rotations about y and z), so `q <= 2`, while two factors need `q >= 3` and the default takes 6.
This holds for any `K_sigma` of so low a rank and is not a property of the new term. The solver is not changed here; that a model with a `K_sigma` of rank below `q` is refused is named in the gap. Limits do not change.

| Id | Replaces | Row | Limit | Expected | Kind |
|---|---|---|---|---|---|
| K3a | K3 | the box of K3, one factor, `subspace_size` 2: 76/6 = 12.6667 (about z) | `<= 1e-6` | 1e-12 | code verification |
| K3b | K3 | the box of K3 with the springs 1e6, 3e6, 2e6 N/m along x, y, z: rotation stiffness 106e6 about z and 66e6 about y, so the lowest factor is 66/6 = 11 (about y) | `<= 1e-6` | 1e-12 | code verification |
| S1a (held) | the buckling part of S1 | the case tables have no subspace size, so the key is tested on a bar 1 m x 0.25 m x 0.3 m of 4 x 1 x 1 `hex8`, E = 2e9 Pa, clamped at x = 0, its nodes from x = 0.5 on in a rigid set, pressed by 1e6 Pa at its end: the two factors of the run with the key against those of the library's opt-in on the same case | `<= 1e-8` relative ("same discrete problem by two routes") | 0 | code verification |
| S1b (held) | - | negative control of S1a: the same without the key, first factor | differs `>= 1e-2` | 1 | code verification (negative control) |

The registered K3 stays in both test files as an ignored record of a defective set-up. The library is that of the corrected run, so only the file with K3a and K3b is run again on the main branch, with `rustfmt` and clippy. K3 as registered counts as missed.

## Amendment 5 (2026-12-22, after the registered held run on 3fa644223, before the runs below): two set-ups of the held run

Met in that run: S2, S3, the rotating and pre-stressed parts of S1, and of S4 the five tests, each at its one digest. Two set-ups were defective; library, limits and rows do not change.

- **S1a, S1b.** The case text gave a node set to `[rigid_sets.r]` without the reference point that form requires, and was refused before any solve. It gets `reference = [0.75, 0.125, 0.15]`.
- **S4.** 19 tests in four files of `rcfd-mcp` (`case_revisions_f1034`, `structural_run_f990`, `validate_case_corrected_f1032`, `validate_case_f1032`) stopped because `rcfd-runner` was not beside `rcfd-mcp` in the new target folder. The run script did not build it. It is built first now, with `rcfd`, and these four files are run again.

Then the proof of the digests: in a copy of the held tree with a target folder of its own, the five values are edited to those of the run, and the five test files must pass whole.

## Addendum 1: results (2026-12-22)

Runs: main rows on b3ef2f834 (registered) and on 5c2b71c5e (corrected, amendment 3); K3a and K3b on f4e009b02 (amendment 4); held rows on 3fa644223 (registered) and on 7b4766213 (amendment 5, the file of S1 to S3 and four files of `rcfd-mcp`);
the digests in a copy of 7b4766213; the mutations on copies of 25e65af0c. Two build jobs, two test threads, one target folder per tree. The library is the same from 5c2b71c5e on.

| # | Limit | Measured (both main runs equal where both gave a value) | |
|---|---|---|---|
| K1 | 1e-6 | five values, at most 2.2e-15 | met |
| K2 | 1e-6 | five values, at most 1.1e-14 | met |
| K3 | 1e-6 | no value: refused in both runs (symmetry; then rank of the subspace) | **missed**, set-up (amendment 4) |
| K3a, K3b | 1e-6 | 4.4e-16; 0 | met, after amendments 3 and 4 |
| E1 | [0.9, 1.5] | 0.99948 | met |
| E2 | 2e-2; 2e-5 | 3.97e-3; 3.99e-6 | met |
| B1 | 1e-6 | 2.85e-8; 2.85e-8 | met |
| T1 | 1e-5 | 5.98e-8; 6.89e-7 | met |
| T2 | 1e-5 | 2.03e-7; 8.07e-7 | met |
| R1 | 1e-6 | lag 5.65e-8; flap 4.41e-8 | met |
| I1 | 1e-8 | 1.0e-11; 3.2e-11 | met |
| P1 | 1e-6 | 6.7e-16 | met |
| F1 | 6 of 6 | 6 of 6 | met |
| N1 | 1e-6; >= 2 | 1.29e-7, 1.31e-7; ratio 2.128 | met |
| N2 | >= 1e-3 | 5.29e-3 | met |
| N3 | 1e-6 | at most 7.1e-15 | met |
| D1 | pass | all listed suites, both libraries and `baseline_hashes`: 0 failures in both runs | met |
| S1 (held) | 1e-6 | rotating and pre-stressed, at most 1.1e-14; buckling as registered not run, as K3 | met without its buckling part |
| S1a, S1b (held) | 1e-8; >= 1e-2 | 0, 0 (factors 49.218 and 63.901); 1.645 (130.19 without the key) | met, after amendments 4 and 5 |
| S2 (held) | equal | equal, three booleans | met |
| S3 (held) | 3 of 3 | 3 of 3 | met |
| S4 (held) | 5 of 5; 0 others | the five tests, each at the one digest. The other failures of that run: S1a (its set-up) and 19 tests of `rcfd-mcp` for want of `rcfd-runner`; both pass in the second run | met, after amendment 5 |
| L1 | 0 | run 1: one patch did not apply; run 2: 0. `docs_site`, `rustfmt`, clippy of both crates on both branches: 0. `process_report` names only the two generated pages | met, after amendment 3 |

**Mutations**: six of six caught, each by every row named for it. MU1: P1, B1, N1, T1, T2, R1, K1, K2, K3a, E1, E2. MU2: the same. MU3: R1. MU4: F1 (5 of 6). MU5: K1 (refused: K not symmetric), E1. MU6: K1, R1, E1, E2.

**The digests.** In the copy, with these five values and no other edit, the five test files pass whole (7, 2, 9, 12 and 4 tests). No edit is made on any branch.

| `crates/rcfd-api/tests/` | today | with the key |
|---|---|---|
| `solid_case_nl_transient_f1142.rs:657` | `0x0bb60c9a093c4d8c` | `0xb9ee51d150226b77` |
| `solid_case_nonlinear_default_bits_f973.rs:143` | `0x0bb60c9a093c4d8c` | `0xb9ee51d150226b77` |
| `solid_node_set_selectors_f1028.rs:13` | `0x0bb60c9a093c4d8c` | `0xb9ee51d150226b77` |
| `solid_rigid_modes_f1080.rs:14` | `0x0bb60c9a093c4d8c` | `0xb9ee51d150226b77` |
| `solid_keys_in_schema_f1074.rs:75` | `0xa2522fa6b9efe42a` | `0x05bda17f8815f423` |

They hold for a tree without part B of ADR 1307 (amendment 1).

**Deviations.** Five amendments, three of them after a run. One extra run of the K3 test with a print of the reduced matrix (amendment 3); it gave no row. Not run: K3 and the buckling part of S1 on their registered set-up beyond the refusals.

**Limitation found.** `lowest_buckling_factors` refuses a `K_sigma` whose rank is below its subspace, that is, below count + 8 columns by default. A model that is one rigid set therefore gets no buckling factor from a case file; from the library it gets one, with `subspace_size` 2. A rigid set with an elastic part beside it, the case the item is for, is not affected (B1, S1a).

Size (actual): partial; 0 further registrations, 5 amendments; 0 heavy runs; 1 new question; about 87000 bytes of diff.

**Decision**, by the registered rule: **partial**. K3 is missed on its registered set-up and met only after amendments, and the maintainer's approval of the five digests is open, so the key is not merged.

### For the lead: roadmap entries

- Status: `partial`.
- Note and gap: as in `docs/roadmap/proposals/1352-F-1254.json`.
- Follow-ups: none proposed. The limitation of the solver above is in the gap.
