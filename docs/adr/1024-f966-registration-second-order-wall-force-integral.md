# ADR 1024: F-966 registration: a second-order wall force integral as an option of rcfd-post

Status: **REGISTERED 2026-12-05, written before any code of F-966 and before any run of its checks.** Before this text
nothing of F-966 was written, compiled or run: the files under "What was read" were read, the branch was at ba96ee4a (the
brief's commit, the fixed base of this work, `ba96ee4aa079ef87ce245fe5555386974a1d5991`), `df -h /e` gave 441 GB free
on E: and the machine had 13 GB of free memory. Results go in the addenda at the end; nothing above them is changed after
a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f966-second-order-wall-force.md` ([the brief](briefs/f966-second-order-wall-force.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f966-second-order-wall-force`,
based on ba96ee4a. Scratch folder `E:/projects/cfd/w49i-work/f966-second-order-wall-force-scratch`, with
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` its `tmp`.

Size (agent): done; 0; 1; 1; 140000

## The item

The acceptance of F-966, read from `docs/roadmap.json` by a script, in clauses:

- **a0** "Every limit not stated here is registered in the ADR before the run." (this file)
- **a1** "An opt-in wall force in rcfd-post with the pressure extrapolated linearly to the wall and the wall-normal
  velocity derivative from the wall and the first two cells (ADR 0771, C1)".
- **a2** "every default bit-identical".
- **a3** "exact on a quadratic wall profile to a relative error of at most 1e-9".
- **a4** "gives on the mesh sequence of ADR 0763 an observed order of the mean drag in [1.5, 2.5] (1.777 recorded by ADR
  0771)".

The parent is [ADR 0771](0771-f881-registration-why-the-mean-drag-of-the-cylinder-converges-at-an-order-near-1-4.md)
(F-881): its candidate C1 found that the two first-order wall terms of `wall_force_and_moment` hold the observed order of
the cylinder's mean drag on the sequence of
[ADR 0763](0763-f869-registration-the-mesh-converged-mean-drag-of-the-cylinder-at-re-100.md) at 1.387, and that the
second-order terms on the same fields give 1.777. Its question 1 was answered (a) by the maintainer on 2026-11-25: an
opt-in function, every default bit-identical, with this acceptance.

## What was read

- `AGENTS.md`, `docs/process/agent-rules.md` (version 6) and the brief, whole, before any other work.
- ADR 0771 whole (the brief's reading list): its design of C1, its checks G1 and N1, its addendum 1 (the C1 record
  1.33528, 1.34223, 1.34586 and the order 1.777; the standard record of ADR 0763, 1.32259, 1.33285, 1.33900, reproduced to
  every printed digit) and the maintainer's answer.
- `crates/rcfd-post/src/integrals.rs` whole (the wall force code: `wall_force_and_moment`,
  `wall_force_and_moment_face_viscosity`, the private `force_and_moment`, and their unit tests).
- `crates/rcfd-api/tests/f881_cylinder_drag_order.rs` whole: the set-up B0 of the sequence of ADR 0763 (the mesh
  sequence of the acceptance), the C1 wall terms, the window, the Richardson procedure.
- The entry F-966 of `docs/roadmap.json` (by script); `docs/roadmap/proposals/0771-F-881.json` (the form);
  [`docs/process/tolerances.md`](../process/tolerances.md), its table of classes; the head of ADR 1008 (the style of a
  current registration); `scripts/process_report.py` lines 525 to 575 (what it reads in a registration).
- `crates/rcfd-mesh/src/mesh.rs` lines 600 to 670 (`owner`, `neighbour`, `cell_faces`, `face_area_vectors`);
  `crates/rcfd-fv/src/bc.rs` the signatures of `FaceCoeffs::from_value`, `value`, `gradient`; `crates/rcfd-fv/src/pimple.rs`
  the public fields of `PimpleSolver` and `step`.
- `docs/case-schema.md` lines 415 to 460 and 2530 to 2560 (the force reports) and the places that read the page:
  `crates/rcfd-api/src/ui.rs` line 43 compiles it into the engine (`include_str!`) and `crates/rcfd-api/tests/case_schema_page.rs`
  checks its keys. `docs/architecture.md` heads. No page under `docs/` has a section on the wall force integral itself.
- `git log --oneline d6e44b27..ba96ee4a` on `crates/rcfd-fv`, `rcfd-mesh`, `rcfd-linalg`, `rcfd-core`: 33 commits since
  the base of ADR 0771, among them ADR 0943's speed-up, whose merge states the default path bit-identical. So the records
  of ADR 0763 and ADR 0771 are expected to be reproduced, and R0 and R1 below check it.
- No paper was fetched and no published value is used: the two wall terms are Taylor expansions (first principles), as in
  ADR 0771, and every reference number is a record of this repository (ADRs 0763 and 0771). No reference fragment is
  added.

## Disclosure and the arithmetic done beforehand

Known before the run: every number of ADRs 0763 and 0771. The order of ADR 0771's C1 record by the procedure of ADR 0763
(bisection for unequal ratios, h = N^(-1/2), ratios 1.42539 and 1.41203), by a scratch script (`arith.py` in the scratch
folder): 1.7777, Richardson value 1.35015; with each recorded value moved by its rounding, 5e-6 either way, the order lies
in [1.766, 1.790]. The standard record gives 1.3849. So if the solver still makes the fields of ADR 0771 and the new
function computes C1's terms, the order is 1.78, 0.28 above the lower edge of the range.

## Design

### The function (a1), additive

In `crates/rcfd-post/src/integrals.rs`, new public items only; no existing line of the file is changed or removed:

- `SecondOrderWallFace` (per wall face: `face`, `cell_p`, `cell_q`, `s_p`, `s_q`, `p_wall`, `dn`) and
  `second_order_wall_terms(geom, patch, u, p)` with `p` the cell values of the kinematic pressure;
- `wall_force_and_moment_second_order(geom, patch, u, p, nu, rho, origin) -> Result<(PatchForce, Vec3)>`.

For each face f of the patch, with owner cell P and n the unit outward area vector (out of the fluid, into the wall):

- **The second cell Q.** Among the internal faces of P, the one whose unit area vector oriented out of P has the least
  dot product with n (the face of P opposite the wall); Q is the cell across it. Refused (an error) where P has no
  internal face with a negative dot product, or where the distances below are not `0 < s_P < s_Q`. On the O-grid of the
  cylinder this is the cell of ring 1 on the same ray (ADR 0771 used `P + n_theta` and asserted it is on the normal).
- **Distances** from the face into the fluid along the normal: `s_P = (x_f - x_P) . n`, `s_Q = (x_f - x_Q) . n`.
- **Pressure**, the line through (s_P, p_P) and (s_Q, p_Q) at s = 0: `p_w = p_P - (p_Q - p_P) s_P / (s_Q - s_P)`; exact
  when p is linear in s along the normal.
- **Velocity**, for each Cartesian component k, with the wall value u_w of the velocity condition on the face (its
  `FaceCoeffs::value`, zero on a no-slip wall): the derivative at s = 0 of the quadratic through (0, u_w), (s_P, u_P),
  (s_Q, u_Q), `du/ds = ((u_P - u_w) s_Q^2 - (u_Q - u_w) s_P^2) / (s_P s_Q (s_Q - s_P))`; exact when u is a quadratic in s
  along the normal. The outward-normal derivative is `dn = -du/ds`. With u_w = 0 this is ADR 0771's formula bit for bit
  (`u_P - 0.0` is `u_P`).
- **Force**: the loop of `force_and_moment` (pressure `rho p S`, traction `dn + sum_j n_j (g_j + (dn_j - g_j . n) n)` with
  the least-squares cell gradients g_j, viscous `-rho nu A t`, moment about `origin`) with `p_w` in place of the face
  pressure and the second-order `dn` in place of the condition's `gradient(u_P)`. The loop is written out in the new
  function, not shared, so that `force_and_moment` and its callers keep every line and every bit.

Derivation: for u(s) = u_w + a s + b s^2 the two equations `u_P - u_w = a s_P + b s_P^2`, `u_Q - u_w = a s_Q + b s_Q^2`
give `a = ((u_P - u_w) s_Q^2 - (u_Q - u_w) s_P^2) / (s_P s_Q (s_Q - s_P))` by elimination of b (first principles; the same
formula as ADR 0771's design of C1). For p(s) = c + e s, `p_P - (p_Q - p_P) s_P / (s_Q - s_P) = c + e s_P - e s_P = c`.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): (i) the wall value u_w from the
velocity condition, so that a moving wall is handled and a no-slip wall gives ADR 0771's numbers; (ii) Q by the opposite
face, not by an index rule of one generator; (iii) the documentation goes in the module comment of `integrals.rs` (the
rustdoc of the post-processing crate's wall force), not in `docs/case-schema.md`, because that page is compiled into the
engine (`ui.rs` line 43) and an edit of it changes what the default build carries; no other page under `docs/` has a
wall force section.

### The test file

`crates/rcfd-post/tests/f966_second_order_wall_force.rs` (header: ADR 1024, F-966), its mutation patch
`f966_second_order_wall_force.mutation.patch`. No test data file is needed. The cylinder set-up B0 is ADR 0771's `setup`
for `SetUp::B0` copied unchanged: the same mesh call, initial field, conditions and settings (zero edits of a value);
its `advance`, `crossings`, `mean_coefficient`, window statistics (the last 8 whole periods, halves W1 and W2) and
`richardson` are copied unchanged except that `advance` records two drags (standard and the new function) in place of
ADR 0771's six variants and the force function. The standard drag is taken as ADR 0771 took it (`pressure_bc`,
`boundary_values`, `wall_force_and_moment`).

**The manufactured field of A1 and N1** on ADR 0771's 90 x 70 O-grid (`cylinder_ogrid(90, 70, 0.5, 30, Expansion(150),
0.1)`), with s = r - r_f, r_f = 0.5 cos(pi / 90) (the radius of the wall face centres) and cos t = x / r:
u_k = (a_k + alpha_k cos t) s + b_k s^2 with a = (0.8, -0.3, 0.2), alpha = (0.5, 0.4, -0.1), b = (-5, 7, 3), no-slip
condition on `cylinder`; p = c + g cos t + (e + h cos t) s with c = 0.2, g = 0.5, e = -1.3, h = 0.9. Along a ray t is
fixed, so u is quadratic and p linear in s, and the exact wall values are `dn_k = -(a_k + alpha_k cos t_f)` and `p_w = c +
g cos t_f` with t_f the angle of the face centre. Closed forms of the force (rho 1.2, nu 0.01): the pressure force
`rho sum_f p_w(f) S_f`; the viscous force equals the standard function's viscous force plus `sum_f -rho nu A_f (D + (n .
D) n)`, where D = b s_P is the exact derivative less the code's first-order one, `-(a + alpha cos t_f + b s_P)` (ADR 0771,
G1, met at 1e-9), and s_P = r_P - r_f from the cell centre; this is the independent route of ADR 0771's design of C1.

## Table of checks

Estimates: A1 and E1 from the exactness of the formulas (rounding only); A2, R0, R1 from the records and the arithmetic
above; N1 from the size of the omitted term, h s_P / g with s_P about 0.007 on 90 x 70 (half of the first radial cell
0.0139), about 0.013. Margin: the limit divided by the estimate; for the range of A2 the lower edge against the estimate.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | a3 and a1: on the manufactured field above, for every wall face the derivative `dn` of each component and `p_wall` of `second_order_wall_terms` against the exact values, and the force of `wall_force_and_moment_second_order` (pressure part against its closed form, viscous part against the standard plus the change), test `a1_the_second_order_wall_terms_and_force_are_exact_on_a_quadratic_wall_profile` | relative error at most 1e-9 each (vector norm for the forces) | the acceptance of F-966 (a3); row "Agreement with a closed form" of the tolerance table | 1e-13 | 1e4 | code verification |
| A2 | a4: the observed order of the mean drag by `wall_force_and_moment_second_order` on the sequence of ADR 0763 (B0, 90 x 70, 128 x 100, 181 x 141; window W), heavy record `h1_the_order_of_the_mean_drag_on_the_sequence_of_adr_0763_heavy_record` | in [1.5, 2.5] | the acceptance of F-966 (a4); row "Observed order of accuracy" | 1.78 | 1.19 | solution verification |
| D1 | a2: `git diff ba96ee4a <head> -- crates/rcfd-post/src/integrals.rs` removes no line, and no other source file of a crate is changed (`git diff --stat ba96ee4a <head>`) | 0 removed lines; only the files of this work | the acceptance of F-966 (a2); rule 3; row "Bit-identity of default output" | 0 | n/a | unchanged default output |
| D2 | a2: `cargo test -p rcfd-api --release --test baseline_hashes` | passes | rule 3; row "Bit-identity of default output" | passes | n/a | unchanged default output |
| D3 | a2: `cargo test -p rcfd-post --release --lib` (the unit tests of `integrals.rs`, unedited) and the gate of the named existing test file `cargo test -p rcfd-api --release --test f881_cylinder_drag_order` | pass | rule 7; row "Bit-identity of default output" | pass | n/a | unchanged default output |
| N1 | negative control of A1: the standard `wall_force_and_moment` (face pressure from `pressure_bc`) on the same field, its pressure force against the closed form, test `n1_the_standard_integral_is_not_exact_on_the_quadratic_wall_profile` | relative error at least 1e-4 | rule 16; row "Agreement with a closed form" read the other way | 0.013 | 130 | code verification (negative control) |
| E1 | refusals, test `e1_the_function_refuses_an_unknown_patch_and_a_wall_cell_without_a_second_cell`: an unknown patch; the patch `ymin` of `box_mesh([4, 1, 1], ...)`, whose wall cells have no internal face opposite the wall | an error in both | the design above | errors | n/a | code verification |
| G1 | fast path of the heavy record (gate), test `g1_the_cylinder_set_up_advances_with_both_integrals`: B0 on 90 x 70, 40 steps of dt 0.025 through `advance` | 40 samples of both drags, every value finite, the blow-up guard silent | rule 7 ("a fast test on the same code path") | holds | n/a | code verification |
| X1 | in G1, at every one of the 40 steps: the new function's drag against the standard drag plus ADR 0771's change computed by the test's own copy of ADR 0771's `wall_terms` (Q = P + 90) | relative difference at most 1e-12 | row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 1e-15 | 1e3 | code verification |
| X2 | in G1, negative control: the new drag differs from the standard drag after 40 steps | relative difference at least 1e-8 | row "Same discrete problem by two routes" read the other way (its last paragraph) | 0.007 | 7e5 | code verification (negative control) |
| R0 | in the heavy record: the standard mean drags reproduce ADR 0763's record 1.32259, 1.33285, 1.33900 | each within 1e-5 | row "Agreement with a published value" ("the published digits where the same discrete problem is reproduced"); ADR 0763 addendum 1 | 0 | n/a | solution verification |
| R1 | in the heavy record: the mean drags by the new function reproduce ADR 0771's C1 record 1.33528, 1.34223, 1.34586 | each within 1e-5 | row "Agreement with a published value", as R0; ADR 0771 addendum 1 | 0 | n/a | solution verification |
| K | in the heavy record: sustained shedding in each of the three runs | more than 9 upward zero crossings after t = 60 | ADR 0060, K4 (as ADRs 0763 and 0771) | 17 | 1.9 | solution verification |
| W | in the heavy record, reported: the order on W1 and W2, the Richardson values, St, C_L amplitude and rms, the standard order | none | the brief, task 2 | 1.78, 1.78 | n/a | solution verification (reported) |
| M | the mutations below, each caught by the test named | caught | rule 16 | caught | n/a | code verification (negative control) |
| F | `cargo fmt -p rcfd-post --check`; `cargo clippy -p rcfd-post --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site` | clean; clean; passes | rule 7 | clean | n/a | code verification |
| P | `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1024-F-966.json`; `python scripts/process_report.py --check` | no failure of this work (a generated file only not current is left to the lead) | rules 7 and 9 | the generated index not current | n/a | code verification |

No row is of kind validation: the acceptance compares the code with closed forms and with its own sequence, not with a
measured case.

The heavy record is one process, `cargo test --release -p rcfd-post --test f966_second_order_wall_force -- --ignored
--nocapture --test-threads=1`, the three meshes in three threads (ADR 0771's 3 solves of B0 took about 6150 s beside
other agents); it is run once, in the background. The gate is `cargo test --release -p rcfd-post --test
f966_second_order_wall_force`.

## Negative controls and mutations

N1, X2 and E1 run in the gate. Mutations, each on a scratch copy of the last code commit, release, `--target-dir` under
the scratch folder, run once against the gate tests:

- **M1** (committed): the derivative helper returns the first-order `(u_P - u_w) / s_P` (written so that every argument
  stays used). Reach: `dn` of every wall face. Catcher: `a1_` (the `dn` rows and the viscous force row). Committed as
  `crates/rcfd-post/tests/f966_second_order_wall_force.mutation.patch`, first line `# expect-fail: cargo test --release
  -p rcfd-post --target-dir target/mutation --test f966_second_order_wall_force a1_`, made with `git diff`.
- **M2**: the sign of the pressure extrapolation flipped (`p_P + (p_Q - p_P) s_P / (s_Q - s_P)`). Reach: `p_wall` and the
  pressure force. Catcher: `a1_` (the `p_wall` row and the pressure force row).
- **M3**: in the force loop the transpose correction takes the condition's first-order derivative in place of the
  second-order `dn` (`corr = gradient(u_P)_j - g_j . n`). Reach: the viscous force only; the per-face terms are unchanged.
  Catcher: `a1_` (the viscous force row: the change loses its `(n . D) n` part).
- **M4**: the opposite face chosen by the greatest dot product with n in place of the least. Reach: the choice of Q.
  Catcher: `a1_` (an error, or wrong values, on every face).

## Decision rule

**done** for F-966 if every clause holds in its registered run with no amendment (A1 for a1 and a3, D1 to D3 for a2, A2
for a4), the defaults are bit-identical (D1, D2, D3) and each mutation is caught by a registered check; **partial**
otherwise (the brief's rule). The checks N1, E1, G1, X1, X2, K, F and P are part of "every clause holds in its registered
run": a failure of one makes the item partial. R0 and R1 are reported against their limits and a miss of either alone
does not change the verdict, because the acceptance is the order, not the digits of an earlier run (said now, as ADR
0771 said of its R0a). A run that misses is not repeated and no limit is changed (rule 2); a heavy test that fails
becomes a `*_known_miss` by an amendment written before the test file changes.

## What is not covered

- A case key or report component for the new integral (a `component` of `force` reports): it would add a key to the
  schema golden and text to `docs/case-schema.md`; it is put as an open question below, not done.
- Making the new integral the force of an existing validation test (option (b) of ADR 0771's question 1, not taken).
- Turbulence wall functions and the face-viscosity variant: the new function takes one molecular `nu`, like
  `wall_force_and_moment`.
- Non-orthogonal wall layers: the function takes the distances along the normal, exact for a profile that depends on the
  normal distance alone; how it does on skewed wall cells is not measured.
- Why the order with second-order wall terms is 1.78 and not 2 (ADR 0771 left it open).

## Open questions for the maintainer

1. **Is the second-order integral offered in case files?** Options: (a) a follow-up item adds a report component (for
   example `component = "total_second_order"` of `force` and `force_coefficient` reports), an additive schema key, with
   its page text; (b) it stays a library function for tests and studies. Recommendation: (a), as a later item, since the
   bias of the first-order terms (about 1 % of C_D on ADR 0763's meshes) is what a user of a force report meets; it is not
   taken here because it changes scope and the schema golden (rule 6).

## Addendum 1: results (2026-12-05)

All runs in the release profile with `CARGO_TARGET_DIR` under the scratch folder, beside the work of other agents, at
the code commit 378dbdb8 (the function and the test file; the mutation patch 2cf698d0 touches no code). Each registered
run was made once. No limit, field, mesh, window or set-up was changed, and no amendment was written. Logs in the scratch
folder: `gate_run.log`, `heavy_record.log`, `m1_run.log` to `m4_run.log` (and `m1_build.log` to `m4_build.log`, each
mutation compiled before any run), `checks_run.log`, `docs_site_reg.log`.

The heavy record, one process, three threads: 90 x 70 in 233 s, 128 x 100 in 532 s, 181 x 141 in 1093 s.

| Mesh | Crossings | St | C_D standard on W (W1, W2) | C_D second order on W (W1, W2) | X1 |
| --- | --- | --- | --- | --- | --- |
| 90 x 70 | 17 | 0.16169 | 1.32259 (1.32259, 1.32260) | 1.33528 (1.33528, 1.33529) | 1.3e-15 |
| 128 x 100 | 16 | 0.16395 | 1.33285 (1.33285, 1.33286) | 1.34223 (1.34222, 1.34223) | 1.6e-15 |
| 181 x 141 | 16 | 0.16486 | 1.33900 (1.33900, 1.33901) | 1.34586 (1.34585, 1.34586) | 1.4e-15 |

Orders (h = N^(-1/2)): standard 1.3874 (W1 1.3881, W2 1.3867), Richardson value 1.34901; second order **1.7769** (W1
1.7780, W2 1.7758), Richardson value 1.35014. C_L rms on the fine mesh 0.2412.

### Every check

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | relative error at most 1e-9 | dn 2.8e-13; p_wall 5.4e-14; pressure force 1.7e-16; viscous force 2.6e-15 | yes |
| A2 | order in [1.5, 2.5] | 1.7769 | yes |
| D1 | 0 removed lines; only this work's files | `git diff ba96ee4a HEAD`: integrals.rs +172 -0; the new test file, its patch, this ADR (and the proposal, with this addendum) | yes |
| D2 | `baseline_hashes` passes | 3 passed, 1 ignored | yes |
| D3 | `--lib` and the f881 gate pass | `--lib` 31 passed; f881 gate 4 passed, 4 ignored (its heavy records) | yes |
| N1 | relative error at least 1e-4 | 1.25e-2 | yes |
| E1 | an error in both | `PathNotFound("patch nope")`; "the wall cell 0 has no internal face opposite the wall" | yes |
| G1 | 40 samples, finite, guard silent | yes (C_D after 40 steps 1.54758 standard, as ADR 0771's G4; 1.56300 second order) | yes |
| X1 | at most 1e-12 | 8.9e-16 in the gate; at most 1.6e-15 over the heavy record | yes |
| X2 | at least 1e-8 | 9.97e-3 | yes |
| R0 | each within 1e-5 of ADR 0763's record | 2.5e-6, 5.0e-6, 1.0e-6 | yes |
| R1 | each within 1e-5 of ADR 0771's C1 record | 3.5e-6, 2.0e-6, 3.8e-6 | yes |
| K | more than 9 crossings | 17, 16, 16 | yes |
| M | each mutation caught | M1, M2, M3, M4 caught (below) | yes |
| F | fmt, clippy clean; docs_site passes | fmt clean; clippy clean; docs_site below | yes |
| P | no failure of this work | below | see there |

Mutations, each on a scratch copy of 378dbdb8, run once against the gate:

| Mutation | Caught by | What failed |
| --- | --- | --- |
| M1 derivative first order (committed) | `a1_` (also `g1_` X1) | dn off by 17.8 relative; viscous force 7.1e-2 |
| M2 pressure extrapolation sign | `a1_` (also `g1_` X1) | p_wall off by 6.9; pressure force 2.5e-2 |
| M3 transpose correction with the first-order derivative | `a1_` (also `g1_` X1) | viscous force 2.3e-2; the per-face rows met, as expected |
| M4 the face of greatest dot product | `a1_` and `g1_` | the function refused every face ("no internal face opposite the wall") |

### Reading

The opt-in integral reproduces ADR 0771's C1 to the printed digits on fields that again reproduce ADR 0763 to the
printed digits, and gives the order 1.777 on the sequence, inside [1.5, 2.5]. The default path is untouched by
construction (no line of `integrals.rs` removed) and by its tests.

### Deviations

- The documentation of the function is in the module comment of `integrals.rs`, as registered (no `docs/` page changed
  for it).
- The registration's estimate of the heavy time (about 6150 s) was far above the 1093 s it took.

### What was not run

The whole workspace suite and the other integration tests of `rcfd-post` and `rcfd-api` (rule 7); the lead's
application of the committed patch (checked with `git apply --check`); skewed wall cells; a fourth mesh.

### Size

Size (agent, actual): done; 0; 1; 1; 135000

### Decision by the registered rule

**Done.** Every clause holds in its registered run with no amendment (A1 for a1 and a3, D1 to D3 for a2, A2 for a4),
the defaults are bit-identical, and all four mutations are caught by a registered check; N1, E1, G1, X1, X2, K, R0 and
R1 are met.

## For the lead: roadmap entries

Status proposed: done.

> ADR 1024, 2026-12-05, done: rcfd_post::integrals::wall_force_and_moment_second_order (opt-in; the pressure extrapolated linearly to the wall and the wall-normal velocity derivative from the quadratic through the wall and the first two cells) is exact on a quadratic wall profile to 2.8e-13, leaves every default bit-identical (integrals.rs only gains lines, baseline_hashes passes), and gives the mean drag on the sequence of ADR 0763 an observed order of 1.777 (1.387 by the standard integral), reproducing ADR 0771's C1 to 4e-6; 4 of 4 mutations caught.

> Follow-up (proposed; the maintainer decides by question 1 of ADR 1024): "Second-order wall force as a component of force reports", deps F-966; acceptance: "Every limit not stated here is registered in the ADR before the run. A force and force_coefficient report component that takes the wall force of ADR 1024 (an additive schema key, its text on docs/case-schema.md), every case that does not name it bit-identical, equal to wall_force_and_moment_second_order on the cylinder of ADR 0763 to a relative difference of at most 1e-12."

The same entries are in `docs/roadmap/proposals/1024-F-966.json`. `docs/adr/index.md` is generated and is left to the
lead (rule 9). No reference fragment was added.
