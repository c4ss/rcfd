# ADR 1122: F-250 registration: the three known misses of the sliding interface (two correctors, the static wall)

Status: **REGISTERED 2026-12-16, written before any code of F-250 and before any run of its checks.** What was done
before this text: reading only (below) and the arithmetic of the estimates. No code is written, nothing was built and no
test was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f250-sliding-known-misses.md` ([the brief](briefs/f250-sliding-known-misses.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f250-sliding-known-misses`, at
the brief's commit cc9044dcd, the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f250-sliding-known-misses-scratch`.

Size (agent): partial; 1; 0; 1; 200000

## The item and this part

The acceptance of F-250 (read from `docs/roadmap.json` by a script), unchanged: (A1) a rotor-stator case with a sliding
interface, the mesh sliding by at least one full cell pitch, conserves mass across the interface to 1e-10 relative per
step summed over all interface faces; (A2) rigid rotation of a fluid across the interface differs from the same case on a
conforming mesh by no more than 1.5 times the conforming-mesh velocity error; (A3) a Taylor-Couette torque across the
interface is within 2 percent of the closed form; (A4) a case without the interface is bit-identical (baseline hashes
unchanged).

This part is the three known misses of the item's gap, each a check registered in
[ADR 0216](0216-f250-registration-sliding-interface-on-a-cylinder.md) and not restated:

- **c1** S1 (acceptance A1) on the set-up SF: `1.51e-10` against `1e-10` with two non-orthogonal correctors;
- **c2** the continuity of S3 (SF), T5 (TC), R3 (RR) and D3 (DM): `1.8e-9` to `1.7e-8` against `1e-9` with two
  correctors;
- **c3** R1b on RR: `5.939e-4` against 1.5 times the rotating conforming controls (`2.153e-5`).

For each: the cause from the code, then an opt-in change on which the check holds as written with two correctors. The
other parts of the gap (the case-tree wiring, planar and sector sliding, a flow check that sees the rotor mesh flux) are
not in this registration.

## What was read

In full: `AGENTS.md`, the rules, the brief, ADR 0216 with its two amendments and addendum. In part:
[ADR 0033](0033-wave20b-dynamic-mesh.md) D3 (the boundary treatment on a moving mesh); `crates/rcfd-fv/src/pressure.rs`
lines 40 to 110 and 170 to 810; `crates/rcfd-fv/src/pimple.rs` lines 2590 to 2990 and the settings; `pimple/moving.rs`
lines 20 to 100; `crates/rcfd-fv/src/sliding.rs` lines 540 to 660; `crates/rcfd-fv/tests/sliding_interface_f250.rs`
(the set-ups); `docs/process/tolerances.md`; `.github/workflows/gate.yml`. ADRs 0637 and 0638 were not read (the case
tree and the coinciding nodes are not touched). No source outside the repository was read and none is cited; what is
used below is derived here from the discrete equations of the code. No vendor code, text or install was used.

## The causes, from the code (at B)

**F. The lagged non-orthogonal flux (c1, c2).** `pressure::solve_pressure_inner` (pressure.rs, the loop
`for pass in 0..=ctl.non_orth_correctors`) makes `n + 1` passes with `n` correctors. Pass `k` takes the cell gradient
`g_k = G(p_k)` of the pressure it starts from (the least-squares gradient with the boundary values of the pressure
conditions), assembles `A p = b(g_k)` with the explicit non-orthogonal part `gamma_f k_f . (g_k)_f` of every internal
face on the right-hand side, and solves it for `p_(k+1)`. So the last equation solved says, for every cell `c`,

    sum_f sigma_cf [ phiHbyA_f - gamma_f lap_f (p_(n+1),N - p_(n+1),P) - gamma_f k_f . (g_n)_f ] = r_c

with `r_c` the residual of the linear solve. `PimpleSolver::step_with` then forms the flux by
`pressure::corrected_flux(.., &p_new, .., non_orth)` (pimple.rs, after the solve), which computes the gradient again from
the final pressure: `g_(n+1) = G(p_(n+1))`. The divergence of the step's flux is therefore

    div_c(phi) = r_c + sum_f sigma_cf gamma_f k_f . (g_n - g_(n+1))_f

the change of the explicit term over the last pass. It vanishes only when the passes have converged. ADR 0216 amendment 2
(b) measured it: continuity `3.8e-9` with two correctors and `3.1e-13` with six or with none (TC, 60 steps). S1 is the
sum of this divergence over the rotor cells (the flux through the interface less the inflow), so it has the same cause.
The cause is the code (the flux is not the flux of the equation that was solved), not the registered check.

**W. The static stator wall (c3).** `pressure::pressure_bc` gives every face with a prescribed normal velocity the
pressure condition `{a: 1, b: 0}`: zero normal gradient, boundary value equal to the cell value. A moving-mesh step
replaces it on the faces with a finite entry of `wall_dpdn` (`AleStep::apply_wall_gradients`, with
`AleStep::add_wall_flux` cancelling the Neumann term in the pressure equation); `sliding::rotating_wall_conditions` fills
those entries for walls on the rotor only, from the change of the wall velocity of a face that moves. The stator wall of
RR is at rest in space and carries the tangential velocity `Omega a x x_f`; its faces do not move, so no entry is filled
and the pressure there has zero normal gradient, while the flow has `dp/dr = Omega^2 r`. The Green-Gauss gradient of the
wall cell then lacks `Omega^2 r d / dr` (`d` the distance from the cell centre to the wall face, half the radial spacing
`dr`), about half of `Omega^2 r`, and the cell velocity `HbyA - rAU grad p` takes a radial error. ADR 0216 amendment 2 (d)
located the largest error of the sliding run (`5.939e-4`) and of the static control C120 (`5.935e-4`) in the outermost
cell at `r = 1.968`; the rotating controls have no such wall. Whether this is the whole of the miss is what c3 checks:
amendment 2 (d) also gives `5.03e-4` as the largest error over the rotor cells, which this cause does not explain.

## Design

Two opt-in changes in `crates/rcfd-fv`; with neither asked for, no instruction on any existing path changes.

**D1. `PimpleSettings::conservative_non_orth_flux: bool`, default `false`.** Read in the PISO/PIMPLE corrector only, with
`non_orth_correctors > 0`: the pressure solve is made by `pressure::solve_pressure_parts_grad` with a gradient function
that computes the same least-squares gradient as the default and keeps the last one it returned (`g_n`, the gradient the
last pass was assembled with); the flux is `pressure::corrected_flux_with(.., &p_new, .., Some(g_n))`. The pressure is the
default's, bit for bit; the velocity correction keeps the gradient of the final pressure, as before. By F,
`div_c(phi) = r_c`: the continuity of the step is the residual of the last linear solve, whatever the number of
correctors. The price is that the non-orthogonal part of the flux is one pass older than the pressure; both converge to
the same flux. Refused (a panic naming the setting, as `coupled_non_orth` refuses) with `gradient_pressure`,
`coupled_non_orth`, an immersed volume source, `pressure_ic_fallback` and the consistent correctors (whose pressure
equation carries a part the flux does not, ADR 0258 X1). Not read by the fractional step, the pressure-lag estimate or
the steady solver. `pressure.rs` is not edited.

**D2. `sliding::turning_surface_gradients(dpdn, geom, patches, origin, axis, omega_w)`.** For walls at rest in space
whose surface turns in itself at `omega_w` about the axis (the velocity condition `omega_w a x (x_f - o)` on faces that do
not move). Derivation: by no-slip the fluid at the wall has the acceleration of the wall's material point, which moves on
a circle: `a_w = omega_w^2 a x (a x (x_f - o))`, `a` the unit axis. The normal momentum balance at the wall is
`n . grad p = -n . a_w + nu n . lap u`; the viscous part is left out, as the fixed-flux condition of ADR 0033 D3 and ADR
0216 M6 leaves it out (for a swirl `u_theta(r)` about the axis it is zero: the vector Laplacian of `u_theta e_theta` has
no radial part). So `dp/dn = -n_f . a_w` at the face centre, `omega_w^2 r_f` on a cylinder about the axis with the normal
outward. The function writes that value into `dpdn[f - n_internal]` for every face of the listed patches (an empty `dpdn`
is first sized to the boundary faces with `NaN`), leaves the other entries as they are, and returns `Err` for a patch that
does not exist, a zero axis or a `dpdn` of another length. The caller passes `dpdn` to `PimpleSolver::step_sliding` (or
`step_ale_with_walls`), which already honours a finite entry on any fixed-velocity face. A caller that does not call it
gets what it got before.

No case-schema key, no CLI or Studio change, no new crate, no unsafe code. `baseline_hashes.rs`, the hash tables and the
goldens are not touched and no additive golden edit is asked for.

## Set-ups

The set-ups SF, TC, RR and DM, the pair P, the controls C144 and C120, the settings PS (two non-orthogonal correctors)
and the loop SL are those of ADR 0216, copied into the new test file `crates/rcfd-fv/tests/sliding_known_misses_f250.rs`
(the existing file is not edited). "On" means `conservative_non_orth_flux = true` in every solver of the set-up, the
controls too, and, in RR, the stator wall `farfield` given `turning_surface_gradients` with `omega_w = Omega` in every
step of the sliding run; the rotating controls have no wall at rest and the static controls of R1 keep the wall
condition they had in ADR 0216 (R1 is checked as written). "Off" is ADR 0216's set-up unchanged. Each test function
builds only the runs it needs (the gate runs one process per test).

## Checks (rule 14)

All in release. Two correctors in every row. The estimates of the rows "as ADR 0216" are its measured values with two or
six correctors, which did not differ to the printed digits.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | A1, c1 | `c1_sf_interface_mass_with_two_correctors`: SF on, every step `abs(Q_I - Q_in) / Q_in` | `<= 1e-10` | the acceptance of F-250 (A1) | `3e-15` (ADR 0216 SF6) | 3e4 | code verification |
| R1 | A2 | `k_rr_rigid_rotation_against_static_controls`: RR on, `e_sliding <= 1.5 max(e_C144, e_C120)`, static controls | as stated (`8.90e-4` in ADR 0216) | the acceptance of F-250 (A2), reading A of ADR 0216 | at most `5.94e-4` | 1.5 | code verification |
| T1 to T4 | A3 | `k_tc_torques_with_the_option`: TC on, T1, T2, T3 and the set-up check T4 as ADR 0216 | `<= 2e-2` each; T4 `<= 1e-4` | the acceptance of F-250 (A3); ADR 0216 T4 | `1.41e-2`, `1.34e-2`, `1.0e-3`; `8e-6` | 1.42, 1.49, 19; 12 | solution verification |
| B0 | A4 | the gate: `baseline_hashes`, `case_hashes_w48u`, `sliding_interface_f250_records` (R1 to R3 of ADR 0216, R3 with two correctors on the joined pair) and every other existing test, unedited, are not in the set of failed tests unless the base run has them there | as stated | rule 3; tolerance table, bit-identity of default output | holds | exact | unchanged default output |
| B1 | A4 | `b_default_is_off_and_the_option_is_inert_without_correctors`: `PimpleSettings::piso` has the option `false`; SF, 5 steps, `non_orth_correctors = 0`, on against off: the bits of `u`, `p`, `phi` | equal | tolerance table, bit-identity of default output | equal | exact | unchanged default output |
| S2 | c1 | the test of S1: SF on, every step `abs(Q_out - Q_in) / Q_in` | `<= 1e-10` | ADR 0216 S2 | `3e-15` | 3e4 | code verification |
| S3 | c2 | `c2_sf_continuity_with_two_correctors`: SF on, every step's `continuity`; with it S4, the GCL residual | `<= 1e-9`; `<= 1e-12` | ADR 0216 S3, S4 (ADR 0101) | `3e-13` (ADR 0216 amendment 2 (b), no explicit part); `1.2e-14` | 3e3; 86 | code verification |
| T5 | c2 | `c2_tc_continuity_with_two_correctors`: TC on, every step the net interface flux, the GCL residual, `continuity` | `<= 1e-10`, `<= 1e-12`, `<= 1e-9` | ADR 0216 T5 | `2e-15`, `1.2e-14`, `3e-13` | 5e4, 83, 3e3 | code verification |
| R3 | c2 | `c2_rr_continuity_with_two_correctors`: RR on, every step as T5 | as T5 | ADR 0216 R3 | `1e-15`, `1.4e-14`, `1e-12` | 1e5, 71, 1e3 | code verification |
| D3 | c2 | `c2_dm_continuity_with_two_correctors`: DM on, every step the GCL residual and `continuity` | `<= 1e-12`, `<= 1e-9` | ADR 0216 D3 | `1.2e-14`, `4e-13` | 83, 2.5e3 | code verification |
| R1b | c3 | `c3_rr_rigid_rotation_against_rotating_controls`: RR on, `e_sliding <= 1.5 max(e_C144,rot, e_C120,rot)`, the rotating controls on | as stated (`2.153e-5` in ADR 0216) | ADR 0216 R1b | between `1.2e-6` (the wall cell alone, below) and `5.0e-4` (the rotor cells of ADR 0216 amendment 2 (d), if this cause does not reach them) | 18 to 0.04 | code verification |
| D1 | c2 | `k_dm_decay_rate_with_the_option`: DM on, `abs(lambda_m / lambda - 1)` | `<= 2e-2` | ADR 0216 D1 | `4.1e-3` | 4.9 | solution verification |
| W1 | c3 | `w1_turning_surface_gradient_is_the_closed_form`: P at 0.0123 rad, `omega_w = 0.7`, patch `farfield`: every face `abs(dpdn - omega_w^2 (x_f - o)_perp . n_f)` relative to `omega_w^2 r_o`; the entries of the other patches `NaN`; an entry set beforehand on another patch kept; a patch that does not exist, a zero axis and a wrong length: `Err` | `<= 1e-12`; exact | tolerance table, agreement with a closed form (exact for the discrete problem; tighter) | `1e-15` | 1e3 | code verification |
| N1 (negative control) | c1 | `n_the_misses_without_the_option`: SF off, the largest `abs(Q_I - Q_in) / Q_in` | `>= 1e-11` | the row of S1, the other way round, a factor ten below the limit | `1.51e-10` (ADR 0216) | 15 | code verification |
| N2 (negative control) | c2 | the same test: RR off, the largest `continuity` | `>= 1e-9` | the row of R3, the other way round | `1.42e-8` (ADR 0216) | 14 | code verification |
| N3 (negative control) | c3 | the same test: RR off, `e_sliding > 1.5 max(e_C144,rot, e_C120,rot)`, the rotating controls off | as stated | the row of R1b, the other way round | `5.939e-4` against `2.153e-5` | 28 | code verification |
| G | - | the registered run: one full gate on GitHub on the final head (below) | every test this work added that is not an ignored record is in its test log as ok; its set of failed tests holds no test that is not failed in the base run 49646095945 | the brief | as stated | exact | unchanged default output |
| L | - | `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` | exit 0 each | rule 7 | exit 0 | exact | code verification |
| P | - | `python scripts/roadmap_proposals.py check --start 1185`; `python scripts/process_report.py --check` | exit 0; 0 failures except a generated file that is only not current | rules 7, 9 | as stated | exact | code verification |

The estimate of R1b's lower end: with the gradient the wall face value is `p_c + p'(r_w) d`, which exceeds the exact value
by `p'' d^2 / 2 = Omega^2 dr^2 / 8`, the same amount by which the linear interpolation on the cell's inner face exceeds
its exact value, so the two cancel in the cell's gradient for `p = Omega^2 r^2 / 2`; what is left is the error of the
rotating controls (`1.4e-5`) or less in that cell. The upper end is the rotor cells' largest error of ADR 0216. No
derivation done here decides between them; the expected outcome is a miss of R1b (the size line says partial).

Printed with the checks, no limit: in RR on and off, the largest error and its radius over four sets of cells (rotor and
stator, with and without an interface face); the errors of C144 and C120 run as static controls with
`turning_surface_gradients` on both walls (a moving-mesh step with no motion), the like-for-like static controls. These
are for the diagnosis of R1b and decide nothing.

## The runs, registered before any of them

1. **Local run (the brief's step 3), once.** After `cargo check`, fmt and clippy, `cargo test -p rcfd-fv --release --test
   sliding_known_misses_f250` runs once on the code as first committed, with `CARGO_BUILD_JOBS=2` and its own target
   folder. Its numbers are recorded in addendum 1 as they come out. A limit missed there is a miss of this registration
   and stays one whatever a later run gives: by rule 2 the test that carries it is kept with its limit as an ignored
   record named `*_known_miss` with the measured number, committed before the gate; no limit, set-up or other test is
   changed. A negative control that does not hold, or a mutation that is not caught, is reported as that.
2. **Mutations**, each once, on a scratch copy, against the one test named.
3. **The registered run: one full gate on GitHub, once, on the final head**: `git push origin
   HEAD:refs/heads/gate/f250-sliding-known-misses`, `gh workflow run gate.yml --ref gate/f250-sliding-known-misses -f
   os=windows-latest -f shards=4`, waited for; its jobs, `gate-*` artifacts and logs are read, then the branch is deleted
   from origin. Row G is met by the rule in the table; a failed test outside the base's is this work's miss until shown
   otherwise, with the evidence. The base is run 49646095945 at c7260ba40 (three of four shards failed in the step tests).
   Commits after the gated head hold only this ADR's addenda and the proposal file; their links are checked by a script.

## Negative controls and mutations (rule 16)

N1 to N3 above. Mutations, applied alone to the final tree in a copy under the scratch folder:

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| M1 (committed as `crates/rcfd-fv/tests/sliding_known_misses_f250.mutation.patch`) | with the option, the flux takes the gradient of the final pressure (the default's flux) | `c2_rr_continuity_with_two_correctors` |
| M2 | with the option, the flux takes the gradient of the first pass, not the last | `c2_rr_continuity_with_two_correctors` |
| M3 | `turning_surface_gradients` returns the gradient with the opposite sign | `w1_turning_surface_gradient_is_the_closed_form` |

## Decision rule

Done for the registered part if every row of the table holds in the registered run with no amendment, the defaults are
bit-identical (B0, B1) and each mutation is caught; partial otherwise, with the misses named. F-250 itself is done only
when its whole acceptance is met; the proposal file says what it still lacks after this part.

## Not covered

The case tree, CLI and Studio (the option is a library setting; F-303 and F-1031 own the wiring). The fractional step,
the steady solver and the overset path. D2 of ADR 0216 (the decay rate against controls) and the set-ups U2, U3 and RR=,
which had no miss. A wall at rest with a tangential velocity that is not a rigid rotation about one axis. The viscous
part of the wall pressure gradient. Linux values (the gate runs on Windows).

## Open questions for the maintainer

None before the runs. If R1b misses with the wall's cause removed, the addendum puts it to the maintainer with options
and a recommendation, as the brief asks.

## Amendment 1: the gate runs in eight shards (2026-12-16)

Written before any code of this work and before any run. The lead's message of 2026-12-16, on the maintainer's instruction
of that day ("use more shards to speed up the gates"): the one registered gate run is dispatched with `-f shards=8`
instead of `-f shards=4`. So the dispatch of run 3 above is `gh workflow run gate.yml --ref
gate/f250-sliding-known-misses -f os=windows-latest -f shards=8`. Nothing else changes: the rule of row G, the base run
49646095945 (four shards) and its set of failed tests are as registered; the comparison is by test name, which does not
depend on the split.

## Amendment 2: the gate runs in four shards, as the brief says (2026-12-16)

Written before the gate is pushed or dispatched. The lead's second message of 2026-12-16, on the maintainer's later word
of that day ("keep four shards for the pending runs"), withdraws the first: amendment 1 no longer applies, and the one
registered gate run is dispatched as the registration says, `gh workflow run gate.yml --ref
gate/f250-sliding-known-misses -f os=windows-latest -f shards=4`. The rule of row G and the base run are unchanged.

## Addendum 1: results of the local run, the mutations and the diagnosis (2026-12-16)

Written before the gate; the gate's result is addendum 2. No limit was changed. Commits: the registration e6d88ee8c
(alone), amendment 1 d49189f78, the code and the tests 0ce9b93ff, the known-miss record 39699cef9, amendment 2
e5de219c5, the committed mutation 68529bea1.

**Built as registered.** `PimpleSettings::conservative_non_orth_flux` (D1; `crates/rcfd-fv/src/pimple.rs`: the field
after `fractional_body_force`, its default in `piso`, and in the corrector of `step_with` one guarded arm of the pressure
solve and one of the flux, 51 lines added, none changed) and `sliding::turning_surface_gradients` (D2;
`crates/rcfd-fv/src/sliding.rs`, 41 lines added before the unit tests). `pressure.rs`, `pimple/moving.rs` and every
existing test are not edited. New: `crates/rcfd-fv/tests/sliding_known_misses_f250.rs` (12 tests: 11 run, 1 ignored
known miss) and its mutation patch.

**The local run** (run 1 of the registration): `cargo test -p rcfd-fv --release --test sliding_known_misses_f250 --
--test-threads=2 --nocapture`, once, at 0ce9b93ff, Windows, rustc 1.99.0, 35 s; before it `cargo check`, `cargo fmt -p
rcfd-fv --check` (exit 0) and `cargo clippy -p rcfd-fv --all-targets -- -D warnings` (exit 0). 11 passed, 1 failed (R1b).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 (A1, c1) | `<= 1e-10` | `3.53e-15` | yes |
| S2 | `<= 1e-10` | `2.83e-15` | yes |
| S3 with S4 (c2) | `<= 1e-9`; `<= 1e-12` | `1.47e-15`; `1.16e-14` | yes |
| T5 (c2) | `<= 1e-10`, `<= 1e-12`, `<= 1e-9` | `9.18e-17`, `1.20e-14`, `3.51e-13` | yes |
| R3 (c2) | `<= 1e-10`, `<= 1e-12`, `<= 1e-9` | `8.13e-17`, `1.38e-14`, `8.03e-12` | yes |
| D3 (c2) | `<= 1e-12`, `<= 1e-9` | `1.20e-14`, `3.51e-13` | yes |
| R1b (c3) | `<= 1.5 x 1.435e-5 = 2.153e-5` | `5.026e-4` | **no** |
| R1 (A2) | `<= 1.5 x 5.935e-4 = 8.902e-4` | `5.026e-4` (static controls C144 `5.753e-4`, C120 `5.935e-4`) | yes |
| T1 to T3 (A3); T4 | `<= 2e-2` each; `<= 1e-4` | `+1.410e-2`, `-1.344e-2`, `-1.033e-3`; `8.07e-6` | yes |
| D1 | `<= 2e-2` | `-4.065e-3` (rate `1.017657927` against `1.021811334`) | yes |
| W1 | `<= 1e-12`; exact | `1.13e-16` over 120 faces; other entries `NaN`, the set entry kept, an empty `dpdn` sized and equal, three refusals | yes |
| B1 | equal | default `false`; bits equal | yes |
| N1 (negative control) | `>= 1e-11` | `1.51e-10` | held |
| N2 (negative control) | `>= 1e-9` | `1.42e-8` | held |
| N3 (negative control) | above `2.153e-5` | `5.939e-4` | held |
| L | exit 0 each | fmt 0, clippy 0 (again at the gated head, addendum 2) | yes |
| B0, G, P | | addendum 2 | |

Deviation from an estimate, no limit touched: R3's continuity is `8.03e-12`, not `1e-12`; it is what the linear solve
leaves at its tolerance on RR (ADR 0216 measured `7.99e-12` with six correctors).

**c1 and c2 are closed in the library.** With the flux of the equation last solved, two correctors give S1 `3.5e-15` and
a continuity of `1.5e-15` to `8.0e-12` in the four set-ups, against `1.51e-10` and `1.42e-8` without it (N1, N2). The
torques, the decay rate and the rigid-rotation error did not move to the printed digits.

**c3: R1b is missed, and by rule 2 it is a known miss.** The test is kept with its limit as
`c3_rr_rigid_rotation_against_rotating_controls_known_miss`, ignored, with the measured number (39699cef9, before the
gate; the name and the ignore line are the only change). The wall's cause is removed and is not the whole of the miss.
Printed by the run, largest error in `Omega r_o` and its radius:

| Cells | RR off | RR on |
| --- | --- | --- |
| rotor, no interface face | `2.546e-4` at 1.4061 | `2.544e-4` at 1.4061 |
| rotor, at the interface | `5.028e-4` at 1.4686 | `5.026e-4` at 1.4686 |
| stator, no interface face | `5.939e-4` at 1.9682 (the wall cell) | `1.019e-4` at 1.5934 |
| stator, at the interface | `2.996e-4` at 1.5310 | `2.996e-4` at 1.5310 |

The stator wall cell's error is gone (`5.939e-4` to below `1.0e-4`), and the static controls with the gradient on both
walls fall from `5.753e-4` and `5.935e-4` to `3.887e-7` (C144) and `4.834e-7` (C120). What remains is in the cells at the
interface and decays away from it. One scratch diagnostic was run after the local run (disclosed; a test appended to a
copy of the test file under the scratch folder, not committed): RR's start on the static joined pair P at 0.0123 rad, no
sliding, the gradient on both walls, 200 steps: rotor cells at the interface `4.130e-4` (azimuthal `-4.12e-4`, radial
`2.4e-5`), stator cells at the interface `2.329e-4` (radial `-2.31e-4`), rotor cells away from it `2.07e-4`, stator
`6.4e-5`. So the error is that of the non-conformal join itself (the cells with the merged polygon and the overlap
faces, ADR 0109), present without any rotor motion; the sliding adds about a fifth. It is not the wall, not the
correctors and not the registered check: R1b asks the sliding run to stay within 1.5 times a conforming mesh that turns
as a whole, and the join's cells carry 35 times that. Removing it is work on the join's discretisation (the gradient
and the face interpolation of the interface cells), which is outside the pressure-corrector treatment this part owns.

### Mutations

Each applied alone to a `git archive` copy of the tree under the scratch folder by an exact text replacement that occurs
once, the one named test run once (`--exact`), the file restored and compared.

| Id | Caught by |
| --- | --- |
| M1 (committed) | `c2_rr_continuity_with_two_correctors`: failed, continuity `1.42e-8`, net `6.20e-11` |
| M2 | `c2_rr_continuity_with_two_correctors`: failed, continuity `4.05e-6`, net `2.60e-8` |
| M3 | `w1_turning_surface_gradient_is_the_closed_form`: failed, `2.00` of `omega_w^2 r_o` |

The first attempt at M3 stopped before any build because its search text was not in the file as rustfmt laid it out; it
was run once with the text as formatted.

### Not run, and deviations

The gate is addendum 2. The measured numbers above are those of the local run: the gate's log holds a line per test and
not what a passing test prints. The lead's two messages on the number of shards are amendments 1 and 2. Actual size:

Size (agent, actual): partial; 0; 0; 3; 200000

### Decision by the registered rule

**Partial**: R1b missed (c3 is not closed); every other row of the local run was met, the negative controls held and
three of three mutations were caught. Whether B0 and G hold is in addendum 2.

## Open questions for the maintainer

- **Q1. R1b after this part.** Its remaining cause is the error of the cells at the non-conformal join (`4.1e-4` on the
  static joined pair), not the wall. Options: (a) a follow-up registration under F-250 (rule 13) that finds the term in
  the interface cells' gradient or face interpolation and removes it by an opt-in change, with R1b as written as its
  check and RR on the static joined pair as its first measure; (b) keep R1b as a recorded miss outside the acceptance
  (ADR 0216 Q2 (a) reads A2 against the static controls) and take it out of the item's gap; (c) (a), with the gap naming
  R1b until it lands. Recommendation: (c).
- **Q2. The controls of A2.** R1 is met as written (`5.03e-4` against `8.90e-4`), but the static controls owe their
  `5.9e-4` to the wall's zero pressure gradient; with `turning_surface_gradients` on their walls they are at `4.8e-7`,
  and like for like the sliding run is a thousand times its control. Options: (a) keep reading A as registered in ADR
  0216, with this finding in the item's note; (b) read A2 against like-for-like controls, which makes A2 a miss until Q1
  (a) is done. Recommendation: (a) for the status now, since the acceptance was fixed by the maintainer on 2026-10-22,
  and Q1 (a) as the work that would let (b) hold.
- **Q3. The flux option as the default of the sliding path.** It is opt-in and only in the library; a case file cannot
  ask for it. Options: (a) stay opt-in, and a case key for it and for the turning wall's gradient as the follow-up item
  below; (b) make it the default of `step_sliding`, which changes the bits of every sliding case with non-orthogonal
  correctors (the tables of F-303) and needs the maintainer's approval of those re-records. Recommendation: (a).

## For the lead: roadmap entries

Status proposed: partial.

> ADR 1122, 2026-12-16, partial: two of the three known misses closed in the library with two non-orthogonal correctors by the opt-in PimpleSettings::conservative_non_orth_flux (the face flux of the pressure equation last solved): interface mass 3.5e-15 (limit 1e-10; 1.51e-10 without it), continuity 1.5e-15 to 8.0e-12 on SF, TC, RR and DM (limit 1e-9; up to 1.4e-8 without it), torques, decay rate and rigid-rotation error unchanged. R1b still missed: sliding::turning_surface_gradients removes the static stator wall's error (5.94e-4 to 1.0e-4 in the stator, static controls 4.8e-7 with it), but the cells at the non-conformal join carry 5.03e-4 against 2.15e-5, and 4.1e-4 on the static joined pair. Three of three mutations caught; defaults bit-identical.

> gap: Not delivered: the case-tree, CLI and Studio wiring (ADR 0216 Q1), planar and sector sliding, a flow check that sees the rotor mesh flux. Known miss: R1b against rotating conforming controls, 5.03e-4 against 2.15e-5 with the stator wall's pressure gradient given; the error is in the cells at the non-conformal join (ADR 1122 Q1). Interface mass and continuity hold with two correctors only with the library option conservative_non_orth_flux; no case key reaches it.

> Follow-up: title "Case keys for the flux of the pressure equation last solved and for the pressure gradient of a turning wall at rest"; deps F-250, F-303; acceptance "Every limit not stated here is registered in the ADR before the run. A case file can ask for PimpleSettings::conservative_non_orth_flux and for sliding::turning_surface_gradients on a named wall (ADR 1122); a tree run of ADR 0637's sliding pair with two non-orthogonal correctors and the keys conserves mass across the interface to 1e-10 relative per step and has a continuity of at most 1e-9 in every step; a tree run with the keys equals the library run bit for bit; a case without the keys is bit-identical (baseline hashes and hash tables unchanged, the keys omitted from the hash at their defaults)."

## Addendum 2: the registered run, gate 49816680520 (2026-12-16)

The one full gate on GitHub, dispatched once with `-f os=windows-latest -f shards=4` (amendment 2) on the branch
`gate/f250-sliding-known-misses` at f00de3f33 (`f00de3f338037146f318a6befbf35f55dc191472`, the head with addendum 1),
from 14:12 to 17:49 UTC. The branch was deleted from origin after the artifacts were read. fmt and clippy passed in all
four shards; the test step failed in all four (the base run 49646095945 at c7260ba40: in three). Totals of the test
logs: 6865 passed, 5 failed, 1918 ignored (base: 6855, 4, 1917; the differences are this work's 11 tests and 1 ignored
record, and one failure).

| Failed test | Base run | This run |
| --- | --- | --- |
| `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` | failed | failed |
| `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` | failed | failed |
| `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` | failed | failed |
| `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (unit) | failed | failed |
| `rcfd-project/write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` | ok | **failed** |

The one failure outside the base's set is shown not to be this work's: it is the negative control of ADR 0834 in
`rcfd-project`, which expects readers hammering a file to catch at least one partial read of a plain write (a race
against the runner's disk) and caught none (`Counts { full: 172, partial: 0, sharing: 0, absent: 750, other: 0 }`); the
gate's own attribution (artifact `gate-attribution-...-shard-1`, ADR 0653) re-ran it and records `ok (flaky)`;
`cargo tree -p rcfd-project` does not hold `rcfd-fv`, and this work changes only `crates/rcfd-fv`, this ADR and the
proposal file.

This work's tests in the gate's logs (`tests\sliding_known_misses_f250.rs`, one process per test, over the four shards):
`b_default_is_off_and_the_option_is_inert_without_correctors`, `c1_sf_interface_mass_with_two_correctors`,
`c2_dm_continuity_with_two_correctors`, `c2_rr_continuity_with_two_correctors`, `c2_sf_continuity_with_two_correctors`,
`c2_tc_continuity_with_two_correctors`, `k_dm_decay_rate_with_the_option`,
`k_rr_rigid_rotation_against_static_controls`, `k_tc_torques_with_the_option`, `n_the_misses_without_the_option`,
`w1_turning_surface_gradient_is_the_closed_form`: `ok`, 11 of 11;
`c3_rr_rigid_rotation_against_rotating_controls_known_miss`: `ignored`.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| G | this work's tests ok; no failed test outside the base's | 11 of 11 ok; one failed test outside the base's, a flaky test of `rcfd-project` that the change does not reach (above) | yes, with that one failure shown not to be this work's |
| B0 | the existing tests unedited, none newly failed | `baseline_hashes` 3 ok (1 ignored as before), `case_hashes_w48u` 1 ok, `sliding_interface_f250_records` 3 ok, `sliding_interface_f250` 14 ok (4 ignored as before); no other new failure | yes |
| S1 to D1, W1, B1, N1 to N3 | as addendum 1 | the tests that carry them passed in the gate; the numbers are those of the local run | as addendum 1 |
| R1b | `<= 2.153e-5` | `5.026e-4` (the local run; ignored in the gate by rule 2) | **no** |
| L | exit 0 each | at f00de3f33, locally: `cargo fmt -p rcfd-fv --check` 0, `cargo clippy -p rcfd-fv --all-targets -- -D warnings` 0; in the gate: fmt and clippy of the workspace passed | yes |
| P | exit 0; only a generated file not current | `python scripts/roadmap_proposals.py check --start 1185 docs/roadmap/proposals/1122-F-250.json`: exit 0 (F-250 partial to partial, F-1185 new); `python scripts/process_report.py --check`: 1 failure, `generated file is not current: docs/adr/index.md`, left to the lead (rule 9) | yes |

**Decision by the registered rule: partial.** R1b (c3) missed and is recorded as a miss; every other row held, the
defaults are bit-identical in the gate, and three of three mutations were caught. This addendum is a document only and
was not gated again.
