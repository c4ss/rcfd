# ADR 1121: F-1073 registration: a speed history on the solid case's transient path, with the centrifugal, angular-acceleration, Coriolis and spin-softening terms

Status: **REGISTERED 2026-12-16, written before any code of F-1073 and before any run of its checks.** What was done
before this text: reading (below) and the arithmetic of the scratch file `arith.py` (spectral radii and closed-form
values, section "Arithmetic"). No code of the item is written and no check of this registration was run. Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1073-solid-speed-history.md` ([the brief](briefs/f1073-solid-speed-history.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1073-solid-speed-history`,
at the brief's commit ed79c1f70 (`ed79c1f70e05d69b192ec6e3ed79a00903efbb80`), the base B of every comparison below.
Scratch folder `E:/projects/cfd/w49i-work/f1073-solid-speed-history-scratch` (S below).

Size (agent): partial; 0; 0; 2; 170000

## The item

The acceptance of F-1073 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The solid case's [transient] analysis takes an optional speed history (a table of time and speed about an axis and origin) and applies the centrifugal load scaled by omega(t)^2, the angular-acceleration load rho alpha(t) a x (x - p) scaled by alpha(t), opt-in the Coriolis matrix of F-499 scaled by omega(t) and the spin softening of F-396 scaled by omega(t)^2 (ADR 0941 D6). Checks: a uniform rod clamped at the hub under a ramp slow against its first period gives the axial force rho A omega^2 (R^2 - r^2)/2 at each speed, and under constant alpha the root bending moment rho A alpha int_r0^R r (r - r0) dr, within registered limits (ADR 0941 D10); at a constant speed the run settles to the static centrifugal result within a registered limit; with zero acceleration and no Coriolis the load equals the static centrifugal pattern to 1e-12; a speed history with a non-increasing time is refused with the key. The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval. A solid case without the key keeps its bytes.

Clauses: **c1** the optional speed history of `[transient]` (time, speed, axis, origin); **c2** the centrifugal load scaled
by `omega(t)^2`; **c3** the angular-acceleration load scaled by `alpha(t)`; **c4** opt-in, the Coriolis matrix scaled by
`omega(t)`; **c5** opt-in, the spin softening scaled by `omega(t)^2`; **c6** the rod under a slow ramp: the axial force at
each speed; **c7** the rod under constant `alpha`: the root bending moment; **c8** at a constant speed the run settles to
the static centrifugal result; **c9** with zero acceleration and no Coriolis the load equals the static centrifugal
pattern to 1e-12; **c10** a non-increasing time is refused with the key; **c11** the schema golden gains only the new keys
(an additive edit that needs the maintainer's approval); **c12** a case without the key keeps its bytes. The brief adds:
**c13** register the form of the history so that F-1074 can read it from a file later.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The entries of F-1073, F-1074,
F-403 and F-499 in `docs/roadmap.json` (by a script). Of [ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md)
lines 75 to 199 (the structural side, D1 to D10, the data model's head) and 430 to 443 (the item's scoping). Of
[ADR 0920](0920-f1016-registration-case-file-key-split-campbell.md) lines 80 to 99 (D1, a key read outside the schema).
Of `crates/rcfd-fem/src/transient.rs` lines 1 to 140, 140 to 440, 440 to 500, 640 to 1306 (the integrator, its load
tables, the step and the factor); of `crates/rcfd-fem/src/loads.rs` lines 1 to 345, 392 to 397 and 585 to 615; of
`crates/rcfd-fem/src/rotating.rs` lines 1 to 60 and 100 to 130 (`spin_softening_mass`); of
`crates/rcfd-fem/src/rotating/whirl.rs` lines 40 to 75 (`coriolis_matrix`); of `crates/rcfd-fem/src/gyro.rs` lines 1 to
30; of `crates/rcfd-api/src/solid_case.rs` lines 205 to 230, 560 to 900, 2498 to 2503, 3297 to 3626, 3660 to 3680, 4090
to 4520 and 5380 to 5490; the case file `crates/rcfd-api/tests/solid_cases_si/transient_bar.toml`; of
`crates/rcfd-api/tests/solid_case_nl_transient_f1142.rs` lines 640 to 770, of
`crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs` lines 135 to 175, of
`crates/rcfd-api/tests/solid_node_set_selectors_f1028.rs` lines 595 to 630 and of
`crates/rcfd-mcp/tests/list_features_f1026.rs` lines 40 to 80; `docs/process/tolerances.md` in full; of
`.github/workflows/gate.yml` lines 1 to 35. Bytes read: about 170 000. No published source is needed beyond those the
repository already cites: every formula below is derived here from first principles (rule 4); the generalised-alpha method
is that of Chung and Hulbert (1993) as `transient.rs` lines 6 to 12 state it (ADR 0389 D1), used here as written there.

What the reading shows, before any code:

1. **The transient path.** `run_transient` (`solid_case.rs` 4328 to 4399) builds `Integrator::new(model, loads, options)`
   with the case's loads scaled by a constant table, starts at `t = 0` and steps `steps` times. The integrator
   (`transient.rs`) adds `sum_j table_j(t) pattern_j` at the step times `t_n = t0 + n dt` (lines 865 to 882) and factors
   one symmetric effective matrix once (lines 779 to 783). A load scaled by `omega(t)^2` or `alpha(t)` is therefore a
   load history with a table sampled at the step times; a Coriolis or spin-softening term changes the effective matrix
   with the speed and makes it unsymmetric (the Coriolis matrix is skew), which the symmetric factor cannot take.
2. **The schema digests.** `intermediate_schema()` is held by three existing tests: S0 of
   `solid_case_nonlinear_default_bits_f973.rs`, A1 of `solid_node_set_selectors_f1028.rs` and S1 of
   `solid_case_nl_transient_f1142.rs`. A new field of `[transient]` in that schema fails all three; they are not edited
   (rules 2 and 3). ADR 0920 D1 met the same constraint for `rotating.campbell` by a key read from the raw file by its
   own reader, removed from the copy the schema checks. The same is done here (D1).
3. **Reusable parts.** `coriolis_matrix(model, axis, threads)` (ADR 0411, `G = 2 Omega C`, skew bit for bit) and
   `spin_softening_mass(model, axis, threads)` (ADR 0403 D1, `K_eff = K - Omega^2 M_perp` without the pre-stress) are
   public and are called, not changed. `rcfd_linalg::skyline_lu::EnvelopeLu` (ADR 0560 D4) factors an unsymmetric matrix
   whose symmetric part is positive definite without pivoting. `LoadTable` refuses fewer than two points, a non-finite
   point and a time that does not follow the previous one.

## Design

Everything is opt-in: without `[transient.speed_history]` no line added below runs, and `rcfd-fem` callers that do not
call the new functions run the lines they ran before.

- **D1, the key outside the schema.** `[transient.speed_history]` is taken out of the copy of the tables that
  `intermediate_schema()` checks (as `without_campbell` does, ADR 0920 D1) and read from the raw file by its own reader in
  `solid_case.rs`, which refuses each problem with its key and line. Keys: `times` (s, at least 2, finite, strictly
  increasing; required), `speeds` (rad/s, one per time, finite; required), `axis` (3 numbers, not all zero; required,
  no default, ADR 0941's explicit-axis rule), `origin` (3 lengths, default the origin), `coriolis` (boolean, default
  false), `spin_softening` (boolean, default false). Any other key in the table is refused at its path. The new keys of
  the schema (the additive edit of c11) are **not** made: the diff that would add them to the `[transient]` object of
  `intermediate_schema()` is written in the addendum for the maintainer's approval; with it the three digest tests above
  need re-recording by the lead (question 1).
- **D2, the speed and its derivative.** `omega(t)` is the piecewise linear interpolation of the table. `alpha(t)` is the
  slope of the segment that holds `t`: on `[t_i, t_{i+1})` the slope of that segment, at the last time the slope of the
  last segment (right-continuous; derived: the derivative of a piecewise linear function, taken from the right where it
  jumps). The run must lie in the table: `[0, steps dt]` inside `[times[0], times[last]]`, else refused at
  `transient.speed_history.times` with both intervals.
- **D3, the loads (c2, c3).** With the unit axis `a` and the origin `p`: the centrifugal pattern per unit `omega^2`,
  `P_c = int N^T rho a x ((x - p) x a) dV` = the consistent load of `rho r_perp` (the existing centrifugal load at
  `omega = 1`, on the model without its other loads), and the angular-acceleration pattern per unit `alpha`,
  `P_a = int N^T rho a x (x - p) dV` (new, `rcfd_fem::loads::angular_acceleration_load_vector`; solids and Shell4/Shell3
  with the shell body rule, density per element). Derivation: in the frame turning with `omega(t)` about `a` through
  `p`, a material point at `x` has the d'Alembert body forces `-rho omega^2 a x (a x (x - p)) = rho omega^2 r_perp`
  (centrifugal) and `-rho alpha a x (x - p)` (Euler); the latter is the load on the structure that resists the angular
  acceleration of a hub that drives it, with the sign of ADR 0941 D6, `rho alpha a x (x - p)` as the inertial load the
  supports react: D6 writes it as `rho alpha(t) a x (x - p)` and this registration takes D6's sign. The two patterns are
  load histories of the integrator with tables sampled at the step times `t_n = n dt` (`n = 0 .. steps`), values
  `omega(t_n)^2` and `alpha(t_n)`; the integrator reads the tables only at step times, so the table gives the exact
  factors there. The case's own `[loads]` keep their constant table as before.

  *Sign note, derived here.* For a rod along `+x` turning about `+z`, `a x (x - p) = (-y, x, 0)`: with D6's sign the
  load is `+rho alpha x` along `+y`, the direction of the motion of the hub. A rod dragged by its hub is loaded in the
  direction opposite to its acceleration in the frame of the hub; D6 states the opposite sign. This is recorded as
  question 2 and not changed here: the code and the checks below take D6's sign.
- **D4, Coriolis and spin softening (c4, c5).** `M a + (C_R + 2 omega(t) C) v + (K - omega(t)^2 M_perp) u = f(t)`,
  `C` of `coriolis_matrix` and `M_perp` of `spin_softening_mass`, each on by its key. On the integrator a new opt-in,
  `Integrator::with_rotation(coriolis, softening, speed)` (full matrices reduced to the free equations; refused on the
  transformation path of ADR 0393 and with a speed table that does not cover the run). Derivation for one step of the
  generalised-alpha method as the integrator writes it (with `w_v = (1 - af) vt + af v` and `u_w = (1 - af) ut + af u`):
  the rotating matrices taken at the time of the alpha-point `t_n + (1 - af) dt` with `omega_a = omega` there give the
  effective matrix `S_n = c_M M + c_K K + (1 - af) gamma dt 2 omega_a C - (1 - af) beta dt^2 omega_a^2 M_perp` and the
  right-hand side of the integrator less `2 omega_a C w_v - omega_a^2 M_perp u_w`; the start solves `M a_0 = f_0 - C_R v_0
  - 2 omega_0 C v_0 - (K - omega_0^2 M_perp) u_0`. `S_n` is factored by `EnvelopeLu` at each step whose `omega_a` differs
  in its bits from the previous one, else the factor is kept. A model or call without `with_rotation` runs the unchanged
  lines. The pre-stress (stress stiffening) `K_sigma` of F-396 is not added: the acceptance names the spin softening only
  (not covered, below).
- **D5, the form for F-1074 (c13).** A speed history is the pair of lists `(times, speeds)` with `axis` and `origin`,
  interpolated as D2. The file form F-1074 can read later: a CSV text with the header line `time,speed` and one row per
  point, in s and rad/s, the same refusals as D1 by row; the case names it by a key `file` in the same table, exclusive
  of `times` and `speeds`. Only the table form is built here; the file key is not read (it is refused as an unknown key
  until F-1074).

Files: `crates/rcfd-fem/src/transient.rs` (D4), `crates/rcfd-fem/src/loads.rs` (D3, one new function),
`crates/rcfd-fem/src/model.rs` (one new method, `without_loads`, for `P_c`), `crates/rcfd-api/src/solid_case.rs` (D1,
D2, D3 wiring, one new public function `speed_history_loads`), new tests
`crates/rcfd-api/tests/solid_speed_history_f1073.rs` and `crates/rcfd-fem/tests/transient_rotation_f1073.rs`, this ADR,
`docs/roadmap/proposals/1121-F-1073.json`. Not `rotating.rs`, not `gyro.rs`, no golden, no existing test.

## The cases

**Rod.** The box generator, Hex8, `origin = [0.5, -0.05, -0.05]`, `lengths = [1.0, 0.1, 0.1]`, `divisions = [20, 1, 1]`:
`r0 = 0.5`, `R = 1.5`, `A = 0.01`, `h = 0.05`; steel `E = 2e11`, `nu = 0`, `rho = 7850`; clamped at the hub (`xmin`, all
three components). Axis `[0, 0, 1]` through the origin, so `r_perp = (x, y, 0)` and `a x (x - p) = (-y, x, 0)`. Method
`generalised_alpha` with `rho_inf = 0`, `time_step = 0.01`.

**Arithmetic (S/arith.py).** `c = sqrt(E/rho) = 5047.5 m/s`; first axial frequency of the clamped-free bar `w1 = (pi/2)
c/L = 7928.7 rad/s`; first bending, Euler-Bernoulli `1.8751^2 sqrt(E I/(rho A L^4)) = 512.3 rad/s` (Hex8 with one element
across is stiffer, so this is a lower bound for the model). Spectral radius of the generalised-alpha step with `rho_inf =
0`: 0.392 at `w dt = 5.12` and 0.056 at `w dt = 79.3`; every mode of the rod has `w dt >= 5.12`, so a homogeneous part
decays by at least `0.392^100 = 2.3e-41` in 100 steps. With a load polynomial of degree at most 2 in `t`, the method's
particular solution is the continuum one (derived: its update formulas are exact for a quadratic displacement and its
equilibrium is linear), `x_p = K^-1 f(t) - 2 K^-1 M K^-1 f''/2`: the quasi-static lag, relative `2/(w1 t)^2` = 3.2e-8 at
`t = 1 s`.

**Closed forms (derived here; ADR 0941 D10).** With `c = rho A omega^2/2`, the axial force `N(r) = c (R^2 - r^2)`. The
plane means of `u_x` of this mesh obey exactly the 1D bar of linear elements with consistent loads and mass (derived:
with `nu = 0` and the mesh symmetric about `y = 0` and `z = 0`, the plane sums of the x-equations hold `u_x` only through
`E A d(mean u_x)/dx`, since `sum_a N_a` over a plane is the 1D hat function), whose nodal values are exact for the static
problem; so the slab force `N_k = E A (mean u_x(k+1) - mean u_x(k))/h` equals the slab mean `c (R^2 - r_mid^2 - h^2/12)`
exactly in statics. The root moment about `z` of the reactions at the clamped nodes (`R = (K u - f)` at the clamped
equations, `M_z = -sum (y_n) R_x,n`) equals, in statics, the moment of the consistent angular-acceleration load, which
the element rule integrates exactly (`N_a b` is of degree 2 per direction): `M = rho alpha (A int_r0^R r (r - r0) dr + L
I_z)`, `I_z = w^4/12`; the second term, the section's own, is what D10's line form leaves out: with `alpha = 100` the
line form is 4579.17 N m and the section term 6.54 N m (1.43e-3 of it). The centrifugal load gives no moment about `z` at
the root (`R_x` of it is even in `y`).

## Checks (rule 14)

Kinds: UD unchanged default output, CV code verification, SV solution verification. Limits are from the tolerance table
(`docs/process/tolerances.md`, rows named) or the acceptance.

| id | clause | check (test) | limit | source of the limit | estimate | margin | kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | c1, c2, c6 | rod, history `omega = 100 t` on `[0, 3]`; runs of 100, 200 and 300 steps (`omega` = 100, 200, 300): `max_k |N_k / (c (R^2 - r_mid,k^2 - h^2/12)) - 1|` over the 20 slabs, each speed (`a1_axial_force_at_each_speed`) | `<= 1e-6` | tolerances row "agreement with a closed form", exact for the discrete problem | 1e-7 (lag 3.2e-8 at `t = 1`, larger toward the tip) | 10 | CV |
| B1 | c3, c7 | the same runs: `M_z` the moment about `z` through the root's centre `(r0, 0, 0)` of the support reactions `R = K u - f` at the clamped equations, `M_z = -sum_n y_n R_x,n` (the clamped nodes have `x = r0`); `|M_z / (-rho alpha (A int r (r - r0) dr + L I_z)) - 1|` at each speed, signed (the supports react the load's moment) (`b1_root_moment_under_constant_alpha`) | `<= 1e-6` | the same row | 1e-10 (rounding; the decay is 2e-41) | 1e4 | CV |
| C1 | c8 | rod, history `(0, 0), (1, 100), (2, 100)`, 200 steps: `max |u - u_static| / max |u_static|`, `u_static` by `solve_static` of the model with the centrifugal load at 100 rad/s (`c1_constant_speed_settles_to_static`) | `<= 1e-8` | tolerances row "same discrete problem by two routes" | 1e-12 | 1e4 | CV |
| D1 | c9 | rod, history `(0, 100), (1, 100)`, `coriolis` absent: the load of `speed_history_loads` at `t = 0.5` against `nodal_load_vector` of the model with the centrifugal load at 100 rad/s, `max |diff| / max |static|` (`d1_load_equals_static_centrifugal`) | `<= 1e-12` | the acceptance | 4e-16 | 2500 | CV |
| E1 | c10 | `times = [0.0, 1.0, 1.0]` refused at `transient.speed_history.times` with its line (`e1_non_increasing_time_refused`) | refused, path and line | the acceptance | refused | n/a | CV |
| G1 | c4, c5 | point mass on isotropic springs, `Integrator::from_matrices` with `with_rotation` (`m = 1`, `k = 100`, `Omega = 3`, Coriolis and softening on, Newmark 1/4, 1/2, `dt = 0.01`, 1000 steps), from the forward circle `u = A (cos l t, sin l t)`, `l = w0 - Omega = 7`, and the backward `u = A (cos l t, -sin l t)`, `l = w0 + Omega = 13`: `|u_N - A (cos N th, +/- sin N th)|/A`, `th = 2 atan(l dt/2)` (`g1_point_mass_whirl_circles`, rcfd-fem) | `<= 1e-9` | the same row, exact for the discrete problem | 1e-12 | 1000 | CV |
| G2 | c4, c5 | rod, `coriolis = true`, `spin_softening = true`, history `omega = 100 t`, 50 steps: the case's last displacement against the library run of the same model (`Integrator::new` with the two patterns and `with_rotation` of `coriolis_matrix` and `spin_softening_mass`) (`g2_case_equals_library_with_rotation`) | `max |diff| <= 1e-12 max |u|` | tolerances row "same discrete problem by two routes", rounding only | 0 | n/a | CV |
| U1 | c12 | the existing tests that hold the bytes of case files with `[transient]` and the schema digests pass unedited in the gate run: `b1_case_files_keep_their_bits` and `s1_schemas_gain_only_the_new_keys` (f1142), `b0_case_files_without_the_table` and `s0_schemas_unchanged` (f973), `a1_schema_gains_only_the_new_keys` (f1028), `si_solid_case_dynamic` whole, `baseline_hashes` whole | pass | rule 3 | pass | n/a | UD |
| U2 | c12 | `solid_cases_si/transient_bar.toml` and `transient_bar_fine.toml` run by `run_solid_case_any`: the FNV digests of the report (less `outputs`) and of the `.vtu` bytes, computed as f1142's `digests`, equal that test's R0 values `[0xdd368854a166aba7, 0x25c60e9913afc2c0]` and `[0x1ea51d8c7f1feaa9, 0x83760a19a45060fa]`, run locally and in the gate (`u2_case_files_without_the_key_keep_their_bits`) | 4 of 4 equal | rule 3 | equal | n/a | UD |

c11 (the schema golden edit) is not checked: it is not made (D1, question 1). c13 is a registration of form (D5); the
case's reader of the table form is checked by A1 to G2 and E1.

**Negative controls**, in `e1_non_increasing_time_refused` beside E1, each a refusal with its path: N1 `speeds` of
another length than `times` (`transient.speed_history.speeds`); N2 no `axis` (`transient.speed_history.axis`); N3 a run
beyond the table (`times = [0, 0.5]` with 100 steps of 0.01: `transient.speed_history.times`); N4 an unknown key `file`
(`transient.speed_history.file`); N5 `coriolis = true` with `[supports]` (the transformation path:
`transient.speed_history.coriolis`).

## Mutations (rule 16)

Run on a scratch copy, each against the test that should catch it:

- MU1: the centrifugal table takes `omega(t_n)` instead of `omega(t_n)^2` (expect A1, D1).
- MU2: the angular-acceleration pattern takes `(x - p) x a` instead of `a x (x - p)` (expect B1).
- MU3: the Coriolis term enters with `-2 omega_a` instead of `+2 omega_a` in the effective matrix and the right-hand side
  (expect G1).
- MU4: the spin softening enters with `+omega_a^2` (expect G1).
- MU5: the reader's time check accepts an equal time (`<` for `<=`) (expect E1).

Committed (rule 16): MU1 as `crates/rcfd-api/tests/solid_speed_history_f1073.mutation.patch`, its first line `#
expect-fail: cargo test -p rcfd-api --release --test solid_speed_history_f1073 d1_load_equals_static_centrifugal`.

## The registered run

Locally only: `cargo check`, `cargo fmt -p rcfd-fem -p rcfd-api --check`, `cargo clippy -p rcfd-fem -p rcfd-api
--all-targets -- -D warnings`, the two new test files, the mutations against their tests, `python scripts/roadmap_proposals.py
check --start 1185` and `python scripts/process_report.py --check`; CARGO_BUILD_JOBS=2 and the target folder
`E:/projects/cfd/w49i-work/f1073-solid-speed-history-scratch/target`.

The one registered run is a full gate on GitHub, on the final head: `git push origin
HEAD:refs/heads/gate/f1073-solid-speed-history`, then `gh workflow run gate.yml --ref gate/f1073-solid-speed-history -f
os=windows-latest -f shards=8` (8 shards, not the brief's 4: the lead's message of 2026-12-16 on the maintainer's
instruction of that day, received before this registration), waited for in the background. The base is run 49646095945
at c7260ba40 (shards 1, 3 and 4 failed in the step tests). **Rule of the run:** met when every test this work added is in
its test log as ok and its set of failed tests holds no test that is not failed in the base run; a failed test outside
the base's is this work's miss until shown otherwise, with the evidence. The branch is deleted from origin after the run
is read.

## Decision rule

Done for the registered part if every row A1 to G2 and U1, U2 holds in the registered run with no amendment and each of
MU1 to MU5 is caught; partial otherwise. F-1073 itself stays partial while c11 (the additive schema edit, which needs the
maintainer's approval) is not made.

## Not covered

The pre-stress `K_sigma` of F-396 scaled by `omega^2` (stress stiffening) and the Euler term on the displacement,
`rho alpha a x u` (a skew stiffness of order `alpha u`), are not added; D6 names neither. Beam2 is not taken (the
transient integrator refuses it). The file form of D5 is not read (F-1074). The speed is about one axis through one
origin for the whole model. The report gains nothing.

## Open questions for the maintainer

1. **The schema entry (c11).** Options: (a) add the six keys of `[transient.speed_history]` to `intermediate_schema()`
   as the diff of the addendum and re-record the three digests that hold it (S0 of f973, A1 of f1028, S1 of f1142);
   (b) keep the key outside the schema, as `rotating.campbell`. Recommendation: (a), so that `list_features` and the
   schema pages show the key; it is additive.
2. **The sign of the angular-acceleration load (D3).** Options: (a) keep D6's sign, `+rho alpha a x (x - p)`; (b) the
   d'Alembert sign `-rho alpha a x (x - p)` of a rod driven by its hub. Recommendation: (b), which changes no default; it
   flips the sign of B1's expected moment, so it is a new registration's check, not an edit of this one.

## Amendment 1 (2026-12-16): four shards

Written before any code of this work is committed and before the registered run. The lead's message of 2026-12-16
withdraws the change to eight shards named in "The registered run" above, on the maintainer's later word of that day
("keep four shards for the pending runs"). The registered run is therefore dispatched as the brief writes it:
`gh workflow run gate.yml --ref gate/f1073-solid-speed-history -f os=windows-latest -f shards=4`. Nothing else changes:
the checks, limits, base run 49646095945 and the rule of the run stand as registered.

## Amendment 2 (2026-12-16): the table of checks restated for the process report

Written after the registered run was dispatched (run 49818129258) and before any of its results were read. It changes no
check, limit, estimate, test or decision rule; it restates the table of "Checks (rule 14)" because
`scripts/process_report.py --check` reads its cells wrongly: the absolute values written with `|` inside code spans split
the cells, and the kinds were written as the abbreviations UD and CV. The rows below are the same rows, with `abs()` for
the absolute value and the kinds in full words.

| id | check | limit | source of the limit | estimate | margin | kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | rod under omega = 100 t at 100, 200 and 300 rad/s: max over the 20 slabs of abs(N_k / slab mean of c (R^2 - r^2) - 1) | 1e-6 | tolerances row "agreement with a closed form", exact for the discrete problem | 1e-7 | 10 | code verification |
| B1 | the same runs: abs(M_z / (-rho alpha (A int r (r - r0) dr + L I_z)) - 1), M_z of the support reactions about z through the root's centre | 1e-6 | the same row | 1e-10 | 1e4 | code verification |
| C1 | rod, speed 0 to 100 rad/s over 1 s, then held to 2 s: max abs(u - u_static) / max abs(u_static) | 1e-8 | tolerances row "same discrete problem by two routes" | 1e-12 | 1e4 | code verification |
| D1 | constant 100 rad/s: the load at t = 0.5 s against the static centrifugal load, max abs difference / max abs static | 1e-12 | the acceptance of F-1073 | 4e-16 | 2500 | code verification |
| E1 | times = [0.0, 1.0, 1.0] refused at transient.speed_history.times with its line | refused with path and line | the acceptance of F-1073 | refused | 1 | code verification |
| G1 | point mass on isotropic springs, Coriolis and softening on: forward and backward circles after 1000 steps, error / amplitude | 1e-9 | tolerances row "agreement with a closed form", exact for the discrete problem | 1e-12 | 1000 | code verification |
| G2 | rod with coriolis and spin_softening: the case against the library run, max abs difference / max abs | 1e-12 | tolerances row "same discrete problem by two routes", rounding only | 0 | 1 | code verification |
| U1 | the existing tests named in the table above pass unedited in the gate run | pass | rule 3 | pass | 1 | unchanged default output |
| U2 | transient_bar and transient_bar_fine: 4 digests equal f1142's R0 | 4 of 4 equal | rule 3 | equal | 1 | unchanged default output |

The citation of the method: Chung and Hulbert (1993), the generalised-alpha method, was not read for this registration;
its parameters and equilibrium are used as `crates/rcfd-fem/src/transient.rs` lines 6 to 12 (ADR 0389 D1) state them, and
the one property used here, the spectral radius of a step, was computed from those lines in `arith.py` (section
"Arithmetic"), not taken from the paper.

## Addendum 1: results (2026-12-16)

Commits after the brief's ed79c1f70: 09553cff9 (this registration, alone), 43455ebad (amendment 1), 764befd3f (the code
and tests), 57e23e3df (the committed mutation MU1), f4d92ced3 (amendment 2), then this addendum. The registered run is
gate run 49818129258 on 57e23e3df (`gh workflow run gate.yml --ref gate/f1073-solid-speed-history -f os=windows-latest
-f shards=4`); the branch `gate/f1073-solid-speed-history` was deleted from origin after the run was read.

**The registered run.** Every test this work added is in its test logs as ok: `a1_axial_force_at_each_speed`,
`b1_root_moment_under_constant_alpha`, `c1_constant_speed_settles_to_static`, `d1_load_equals_static_centrifugal`,
`e1_non_increasing_time_refused`, `g2_case_equals_library_with_rotation`, `u2_case_files_without_the_key_keep_their_bits`
(rcfd-api) and `g1_point_mass_whirl_circles` (rcfd-fem). Failed tests (from the `gate-*` test logs): the base run
49646095945 has 4, `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`
and `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`; this run has those 4 and one more,
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (rcfd-project; it counted 0 partial reads in
933 samples of a concurrent plain write). It is shown not to be this work's: `rcfd-project` depends on `rcfd-core` alone,
which this work does not touch, and its test binary has the same hash in both runs (`write_new_f998-210270023ffcb93a`),
so the same code ran; the test counts a race of the runner's file system. By the rule of the run the run is met.

| id | limit | measured (gate run; local run the same) | met |
| --- | --- | --- | --- |
| A1 | 1e-6 | 3.30e-8 (100 rad/s), 8.26e-9 (200), 3.67e-9 (300) | met |
| B1 | 1e-6 | 3.11e-13, 2.46e-13, 8.10e-13 (M_z = -4585.708333 N m, expected the same) | met |
| C1 | 1e-8 | 1.15e-13 | met |
| D1 | 1e-12 | 3.84e-16 | met |
| E1 and N1 to N5 | refused with path and line | each refused at its path and line | met |
| G1 | 1e-9 | 1.37e-15 forward, 2.55e-14 backward | met |
| G2 | 1e-12 | 0 (bit-identical) | met |
| U1 | pass | the five digest tests ok; no test of `baseline_hashes` or `si_solid_case_dynamic` failed | met |
| U2 | 4 of 4 | 4 of 4 | met |

The numbers are those printed by the local release run of 764befd3f's code (the test files of the gate print the same
lines; the gate's logs keep only the pass lines). The D1 margin was as estimated; A1's lag agrees with the arithmetic
(`2/(w1 t)^2` = 3.2e-8 at 1 s).

**Mutations**, on a scratch copy of 57e23e3df, each against its test: MU1 caught by A1, C1 and D1 (0.99); MU2 by B1
(2.0); MU3 by G1; MU4 by G1; MU5 by E1 (the time then reached the integrator's own refusal at `transient`, not the key).
5 of 5 caught. The committed patch is `crates/rcfd-api/tests/solid_speed_history_f1073.mutation.patch` (MU1, against D1).

**Local checks.** `rustfmt --check --edition 2021` of the roots of `rcfd-fem` and `rcfd-api` and the two new test files:
clean (`cargo fmt -p <crate> --check` stops on this machine with "The filename or extension is too long (os error 206)"
before it checks anything, so rustfmt was run on the crate roots, which walk every module). `cargo clippy -p rcfd-fem -p
rcfd-api --all-targets -- -D warnings`: clean (after two findings in the new code were fixed before the code was
committed: a negated comparison and a `vec!` of a fixed size). `python scripts/process_report.py --check`: the nine
`r` rows of this registration's first table (its cells split by `|` in code spans and its kinds abbreviated; amendment 2
restates the table, but the report reads the first table with a column "kind") and `docs/adr/index.md` not current,
which is left to the lead.

**Deviations.** Amendment 1 (four shards after the lead's message of eight) and amendment 2 (the table restated); the
gate ran on 57e23e3df, before amendment 2 and this addendum, which change no code or test. The rule of the run was
applied with one failed test outside the base's, shown not to be this work's above.

**Shared files and public signatures.** `crates/rcfd-fem/src/transient.rs`: the module comment (lines 29 to 33), the
import of `EnvelopeLu`, the private `Rotation` and the field `rotation` of `Integrator`, the new public
`Integrator::with_rotation`, the private `rotating_forces` and `advance_rotating`, the rotating lines of `begin`,
`check_coverage` and `equilibrium_residual`, and `advance_with` now returning `Result<()>` (private; `run` and
`run_with_force` pass its error on). `crates/rcfd-fem/src/loads.rs`: the new public `angular_acceleration_load_vector`.
`crates/rcfd-fem/src/model.rs`: the new public `SolidModel::without_loads`. `crates/rcfd-api/src/solid_case.rs`: the
module `speed_history` and its re-exports `SpeedHistory` and `speed_history_loads`, the new public field
`SolidSetup::speed_history`, the taking out of `transient.speed_history` in `parse_toml_in`, its refusals, and the
argument `history` of the private `run_transient`. New: `crates/rcfd-api/src/solid_case/speed_history.rs`.

Size (actual): partial; 0; 0; 2; 220000

**Decision by the registered rule: partial.** Every row holds in the registered run and every mutation is caught, but the
part was registered with two amendments after it (the rule asks for none), and F-1073's clause c11, the schema entry, is
not made: it needs the maintainer's approval (question 1).

**The schema entry of question 1**, not made: in `dynamic_fields` of `crates/rcfd-api/src/solid_case.rs`, before
`.field("tolerance", tol())` of the `transient` object, the field below, and the removal of the line
`let ext = ext.map(speed_history::without_speed_history);` from `parse_toml_in`; the digests of `intermediate_schema()`
in S0 of f973, A1 of f1028 and S1 of f1142 are then re-recorded by the lead.

```rust
        .field(
            "speed_history",
            Schema::object()
                .doc("A speed history about an axis (ADR 1121): the centrifugal and angular-acceleration loads")
                .field("times", Schema::list(Schema::float(0.0)).doc("The times, s, increasing (required)"))
                .field("speeds", Schema::list(Schema::float(0.0)).doc("The speed at each time, rad/s (required)"))
                .field("axis", Schema::list(Schema::float(0.0)).doc("The axis, 3 numbers (required)"))
                .field("origin", len3().doc("A point on the axis; empty = the origin"))
                .field("coriolis", Schema::boolean(false).doc("The Coriolis matrix scaled by omega(t)"))
                .field("spin_softening", Schema::boolean(false).doc("The spin softening scaled by omega(t)^2"))
                .optional(),
        )
```

## For the lead: roadmap entries

> F-1073 status: partial.

> Note: ADR 1121, 2026-12-16, partial: [transient.speed_history] (times, speeds, axis, origin, coriolis, spin_softening; read outside the schema as rotating.campbell) applies the centrifugal load by omega(t)^2, the angular-acceleration load rho alpha a x (x - p) by alpha(t) and opt-in the Coriolis matrix and spin softening (Integrator::with_rotation); rod slab forces within 3.3e-8 of the closed form at 100 to 300 rad/s, root moment 8.1e-13, constant speed settles to the static result 1.1e-13, load equals the static pattern 3.8e-16, whirl circles 2.5e-14; non-increasing time refused with the key; default case files keep their digests; 5 of 5 mutations caught; gate run 49818129258 met.

> Gap: Missing: the schema entry of [transient.speed_history] (an additive edit with three digests to re-record, needs the maintainer's approval; the key is read outside the schema until then). Open: the sign of the angular-acceleration load (ADR 1121 question 2). Not covered: the centrifugal pre-stress K_sigma and the Euler stiffness term rho alpha a x u; Beam2; the file form for F-1074.

> Follow-up: "Solid transient speed history: the centrifugal pre-stress and the Euler stiffness term", deps F-1073, acceptance: Every limit not stated here is registered in the ADR before the run. With an opt-in key of [transient.speed_history] the transient adds the pre-stress K_sigma of F-396 scaled by omega(t)^2 and the skew term rho alpha(t) a x u; at a constant speed the run settles to the static result of F-396's K_eff within a registered limit; a case without the key keeps its bytes.

## Open questions for the maintainer

Questions 1 and 2 of the registration stand as written there, with their recommendations: 1 (a), add the schema entry
above and re-record the three digests; 2 (b), the d'Alembert sign of the angular-acceleration load, by a new registration.

## Registration 2 (F-1073, question 2 (b)): the d'Alembert sign of the angular-acceleration load

Status: **REGISTERED 2026-12-16, written before any code of this change and before any run of its checks** (rule 13:
it remedies a part of F-1073 and adds no acceptance clause). The lead's answer of 2026-12-16 to question 2 takes option
(b), the d'Alembert sign, on the maintainer's standing instruction of 2026-11-26. Written by Claude Opus 5.5
(`claude-opus-5-5`); rules `docs/process/agent-rules.md`, version 6; base of this registration 2811b6b4c.

Size (agent): partial; 0; 0; 1; 20000

**What the code at 2811b6b4c does.** `angular_acceleration_load_vector` assembles `int N_a rho a x (x - p) dV` and
`speed_history_loads` scales it by `+alpha(t_n)`: the load is `+rho alpha a x (x - p)`, ADR 0941 D6's sign. B1 compared
the support moment with `-rho alpha (A int r (r - r0) dr + L I_z)`, the same sign seen from the supports, so B1 did not fix
the sign independently.

**Derivation of the sign.** In the frame that turns with the hub, angular velocity `omega(t) a` about the axis through
`p`, the acceleration of a material point at `x` (with `r = x - p`, its displacement `u` and relative velocity `v`) in the
inertial frame is `a_rel + alpha x r + omega x (omega x r) + 2 omega x v`, `alpha = alpha(t) a`, `omega = omega(t) a`.
Newton's law per unit volume, `rho (a_rel + alpha x r + omega x (omega x r) + 2 omega x v) = div sigma + b`, gives, with
the frame terms moved to the right as d'Alembert forces: `rho a_rel = div sigma + b - rho alpha x r - rho omega x (omega x
r) - 2 rho omega x v`. So the Euler force per unit volume is `-rho alpha x r = -rho alpha a x (x - p)`; the centrifugal
force `-rho omega x (omega x r) = rho omega^2 r_perp` (the sign the code has) and the Coriolis term `2 rho omega a x v` on
the left (the sign of `C`, ADR 0411, that the code has). Only the Euler term's sign changes. **This departs from ADR 0941
D6**, which writes the load as `+rho alpha(t) a x (x - p)`; ADR 0941 is not edited, and the maintainer is asked to read D6
with this sign.

**Change.** `angular_acceleration_load_vector` (loads.rs) returns `-int N_a rho a x (x - p) dV`, the Euler force per unit
angular acceleration, documented so; nothing else changes.

**Checks of registration 2.**

| id | check | limit | source of the limit | estimate | margin | kind |
| --- | --- | --- | --- | --- | --- | --- |
| H1 | rod of ADR 1121 under omega = 100 t, 100 steps: the mean of u_y over the four nodes of the tip plane (x = 1.5) is negative: the tip lags the hub (`h1_tip_lags_the_hub`) | mean u_y < 0 | the derivation above (a cantilever loaded along -y everywhere deflects to -y); the lead's answer of 2026-12-16 | negative | 1 | code verification |
| B1' | the runs of B1: abs(M_z / (+rho alpha (A int r (r - r0) dr + L I_z)) - 1), M_z as in B1 (`b1b_root_moment_with_the_dalembert_sign`) | 1e-6 | tolerances row "agreement with a closed form", exact for the discrete problem | 1e-12 | 1e6 | code verification |

H1 reads the solver's displacement only, not the load routine's output: the sign of the response is fixed by the physics
of a rod dragged by its hub. The mean over the tip plane removes the centrifugal `u_y`, which is odd in `y`.

**Rows that depended on the sign.** B1 alone (A1, C1 and D1 have no tangential load in the measures they take, G2 compares
two routes through the same routine, U1 and U2 have no speed history). B1's result in the run 49818129258 stays recorded
(addendum 1: `M_z = -4585.708333 N m`, 8.1e-13 from D6's sign); the test `b1_root_moment_under_constant_alpha` stays as an
ignored record (rule 2), its expectation unchanged, and B1' is the new test.

**Mutation.** MU6: the load routine returns `+rho a x (x - p)` again (D6's sign); expected caught by H1 and B1'.

**Registered run.** One full gate on the final head: `git push origin HEAD:refs/heads/gate/f1073-solid-speed-history`,
`gh workflow run gate.yml --ref gate/f1073-solid-speed-history -f os=windows-latest -f shards=4`, the branch deleted after
the run is read. Expected failed set, stated before the run: the base's four
(`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`), and the race control
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` may appear. The run is met when every test of
this work (the eight of addendum 1 less `b1_root_moment_under_constant_alpha`, now ignored, plus H1 and B1') is ok and no
other test fails.

**Decision rule.** Registration 2 is done if H1 and B1' hold in the registered run and MU6 is caught; F-1073 stays
partial while the schema entry (question 1) waits for the maintainer.

### Amendment 3 (to registration 2, before its code and before any run)

Registration 2 kept `b1_root_moment_under_constant_alpha` as an ignored record. The goal of F-1073 forbids an ignored
test, so the test is not ignored: it is this branch's own unmerged test, and its expected value takes the d'Alembert sign
in place (`+rho alpha (A int r (r - r0) dr + L I_z)`), which makes it B1'. No `b1b` test is added. B1's old result stays
recorded only in addendum 1 (`M_z = -4585.708333 N m` against D6's sign, run 49818129258). The work's tests in the
registered run are the eight of addendum 1 plus H1. Nothing else in registration 2 changes.

## Addendum 2: results of registration 2 (2026-12-16)

Code c105e5eb9 (`angular_acceleration_load_vector` returns `-int N_a rho a x (x - p) dV`, the Euler force). Local release
runs and the registered gate run 49866435957 (windows-latest, shards 4) at c105e5eb9.

| id | limit | measured | result |
| --- | --- | --- | --- |
| H1 | mean u_y of the tip plane below 0 | -6.510406e-4 m (the tip lags the hub) | met |
| B1 (restated as B1') | 1e-6 | M_z = +4585.708333 N m; abs(M_z / expected - 1) = 7.1e-13, 1.026e-12, 1.54e-13 at 1, 2, 3 s | met |
| A1 | 1e-6 | 3.302e-8, 8.256e-9, 3.669e-9 | met |
| C1 | 1e-8 | 3.192e-13 | met |
| D1 | 1e-12 | 3.835e-16 | met |
| E1 with N1 to N5 | refused at the key and line | all refused at their key and line | met |
| G1 | 1e-9 | 1.371e-15 forward, 2.548e-14 backward | met |
| G2 | 1e-12 | 0, bit-identical | met |
| U2 | equal digests | 4 of 4 | met |

C1 moved from 1.146e-13 (addendum 1) to 3.192e-13: its history ramps up over the first second, so the Euler load of the
ramp changed sign; both are far inside the limit. B1's earlier result, -4585.708333 N m against D6's sign (run
49818129258), stays recorded in addendum 1.

Mutations, each on a `git archive` copy of c105e5eb9: MU1 caught by A1, C1, D1; MU6 (D6's sign back) caught by H1 (mean
u_y +6.510406e-4) and B1 (2.0); MU3 and MU4 caught by G1; MU5 caught by E1. 5 of 5 caught. MU2 of the registration is
the same edit as MU6 now that the code carries the d'Alembert sign.

Registered run 49866435957: the failed tests are exactly the base's four
(`feature_registry_f1112` and `feature_registry_f1113` `z3c_solid_files_accepted_and_no_violation`,
`view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`),
the stated expectation; the race control n3 did not appear. All nine tests of this work are ok. The gate branch was
deleted after the run was read.

Decision rule of registration 2: met (H1 and B1' hold in the registered run, MU6 caught). Question 2 is closed by
registration 2; ADR 0941 D6's sign is superseded for this path, for the maintainer to note. F-1073 stays partial: the
schema entry (question 1) waits for the maintainer.
