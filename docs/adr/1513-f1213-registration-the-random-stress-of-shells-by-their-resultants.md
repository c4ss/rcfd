# ADR 1513: F-1213 registration: the random stress of shells by their resultants

Status: **REGISTERED 2026-12-24, written before any code of F-1213 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers
`docs/adr/briefs/f1213-shell-random-stress.md` ([the brief](briefs/f1213-shell-random-stress.md)) and follows [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`,
version 7). Branch `f1213-shell-random-stress`, base 9f405c31f37454b7dcf9ace9036c3c37a4b5c08c.
Parents: [ADR 1150](1150-f983-registration-shell-random-response-and-harmonic-stress.md) (F-983, its question 2) and
[ADR 0477](0477-f417-registration-random-vibration-by-modal-superposition.md) (F-417).

Size (agent): done; 0; 0; 0; 162192

## The item

> Every limit not stated here is registered in the ADR before the run. A random response of a model with Shell4 or Shell3 elements gives, as an opt-in, the covariance and the spectral moments of the membrane forces, moments, shear forces and surface stresses of shell::stresses at each element by the modal channels of ADR 0477 D6: the strip of ADR 1150 under a flat spectrum against the one-mode closed form of its root moment within a registered limit, and the densities against the harmonic resultants of ADR 1150 within 1e-8; models without shells keep their bits.

Clauses: **a0** limits registered here; **a1** covariance and moments of the four kinds of result at each element, opt-in, by the
modal channels; **a2** the root moment of the strip against one mode in closed form; **a3** the densities against the harmonic
resultants within 1e-8; **a4** models without shells keep their bits.

F-983 is partial because one of its rows, the Shell4 resultant at a time, missed 1e-12 by the rounding of the thin shell's
shear strain (4.1e-12). That does not stand in the way: nothing here uses the resultant at a time, and the same rounding is
three orders below the 1e-8 of a3.

## What was read

The files of the brief's reading list (of ADR 0477: D1 to D7 and the closed forms; of `random.rs`: from `ModalChannels` to the
end). Also `shell.rs` lines 1834 to 1960 (`ShellStresses`, `stresses`), `harmonic.rs` lines 449 to 487 (`shell_stresses`),
ADR 0798 row F2, and `docs/reference-data.d/0000-base.part` lines 1915 (`I_0`, `I_1`, `I_2`, `I_4`) and 2126 (`s_1`).

## Design

**D1.** `RandomSolver::shell_stress(model, excitation, refinement, densities)` in `random.rs` returns a `RandomShellStress`. It is a
new method, so asking for it is the opt-in; `response` keeps refusing a stress request on a model with shells, as
an existing test asserts.

**D2, the fourteen components.** Per element, in the order and local axes of `shell::stresses`: `N_xx, N_yy, N_xy, M_xx, M_yy, M_xy, Q_x,
Q_y`, then `sigma_xx, sigma_yy, sigma_xy` at the top and at the bottom. Let `S(x)` be the fourteen numbers of every element for a displacement `x`, less
those of `x = 0` (this removes a thermal part, as in ADR 1150 D2). `S` is linear. With the modal forces `q_ra = phi_r^T F_a` and
the static residual `x_s,a` of ADR 0477 D6 the response is `x_a = sum_r phi_r q_ra H_r + x_s,a`, so
`S(x_a) = sum_r S(phi_r) q_ra H_r + S(x_s,a)`: the gains are `S(phi_r) q_ra`, the residuals `S(x_s,a)`. They go through
`spectral_response` (or its cross-spectral form) with the group size 14.

**D3, the result.** The element numbers and axes; the covariances `C_0`, `C_1`, `C_2`, `C_4` (weights 1, f, f^2, f^4), 14 x 14 per
element; the nodes and weights of the quadrature; on request the densities. `moments(element, component)` reads `m_0, m_1, m_2, m_4` off
the diagonals. The quantity is the displacement; under a base acceleration it is the motion relative to the base (ADR 0477 D6).

**D4, shared lines.** What `response` does before its first integration (the check of the numbering and of the pattern lengths, the input,
the modal decomposition) moves unchanged into a private function that both methods call. No arithmetic changes; row B1 checks the bits.

**D5, refusals.** A model without a Shell4 or Shell3 element, and all refusals of `response`.

Files: `crates/rcfd-fem/src/random.rs`; new `crates/rcfd-fem/tests/sa_shells_random_stress_f1213.rs` and its `.mutation.patch`; this ADR,
its brief, the fragment `docs/reference-data.d/1513-F-1213.part`, the page made from it, and the proposal `docs/roadmap/proposals/1513-F-1213.json`.

## Closed forms

**K1.** For one mode without static residual, a load `F` and a flat spectrum `G` on `[0, 10 f_1]`, a component `s` has the gain
`a = S_s(phi) phi^T F`, and `m_k = G f_1^(k+1) a^2 I_k / lambda^2`, `I_k = int_0^10 r^k dr/((1 - r^2)^2 + (2 zeta r)^2)`: put `f = r f_1` in
`int f^k a^2 G/((lambda - omega^2)^2 + (2 zeta omega_1 omega)^2) df`. The four `I_k` at `zeta = 0.02` are recorded in the reference data.

**K2, the continuum.** Euler-Bernoulli cantilever: `W(x) = cosh bx - cos bx - c (sinh bx - sin bx)`, `b = s_1/L`, `omega_1^2 = b^4 E I/(rho A)`.
The bending moment per width is `D w''`, `D = E t^3/12` (`nu = 0`). With the tip force `P`:
`a = D W''(x) W(L) P / (rho A int W^2 dx)`, `W'' = b^2 (cosh bx + cos bx - c (sinh bx + sin bx))`, `m_0 = G f_1 a^2 I_0/omega_1^4`.

**Where the element's moment belongs.** Both elements have rotations linear in the element, so the mean of `M_xx` over the first row of cells is
work-conjugate to a hinge in that row, whose lever arm is measured from the middle of the row. The comparison is therefore at `x = h/2`,
with the mean over the row's elements. A Shell3 element's own value belongs neither to its centroid nor to `h/2`; only
the mean does. One mode makes all elements fully correlated and `M_xx` has one sign along the root, so the mean of the root mean squares is the root mean square of the mean.
A Shell3 element whose first edge is the diagonal has turned axes; its `M_xx` along the strip is
`e1x^2 M_xx + e2x^2 M_yy + 2 e1x e2x M_xy`, whose variance needs the full covariance.

## Arithmetic before this registration (by hand; no program was run)

Error of K2 on S(32), `h = 1/32`. By equilibrium the discrete moment is `lambda` times the first moment of the nodal inertia, whose error is that of
`lambda` (2 x 5.33e-5), of the amplitude (half of 3.72e-5) and of the linear interpolation of `w`,
`(h^2/12) int W'' x dx / int W x dx`. In units of `L`: `int W x = 2/b^2 = 0.569` (from `W'''' = b^4 W` and `W''(0) = 2 b^2`), `int W'' x = W'(L) - W(L) = 2.753 - 2 = 0.753`,
together 1.1e-4. Sum 2.4e-4; with the other half of the amplitude 2.6e-4 for `a`. Then `m_0`, with `a^2/omega_1^3`, is off by at most
`2 x 2.6e-4 + 3 x 5.3e-5 = 6.8e-4` if nothing cancels; the same with ADR 1150's Shell3 numbers gives 5.9e-4. These bounds take the amplitude error over the
strip to be that at the tip.

Rounding: ADR 1150 measured 4e-12 on the worst group (Shell4 shear). The densities are squares: about 1e-11.

## Models

Strips S(32) and S(16), sine load, tip force and modal options of ADR 1150. Damping ratio 0.02. S(16) uses four modes with the static correction on.

## Checks (limits fixed now)

"rel" is per group (membrane forces, moments, shear forces, top, bottom): the largest absolute difference over elements, components and nodes,
divided by the largest reference value of that group; the largest over the groups. For a covariance entry (i, j) the divisor is
`sqrt(max C_ii max C_jj)` over the groups of i and j. A NaN misses. All rows run for Shell4 and Shell3.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 (a1, a2) | S(32), one mode, no static correction, tip force 1 N, `G = 1` on `[0, 10 f_1]`: `m_0, m_1, m_2, m_4` of `M_xx` and of the top `sigma_xx` in each element of the root row against K1 | 1e-5 | ADR 1150 row R1 (the same integral) | 1.1e-7 | 90 | code verification |
| C2 (a2) | the same run: the row mean of the root mean square of `M_xx` along the strip, squared, against K2 at `x = h/2` | 1e-3 | tolerance table, closed form exact only for the continuum | 6.8e-4 (bound) | 1.5 | code verification |
| D1 (a3) | S(16), sine load, flat on `[0, 10 f_1]`: the densities of all components at all nodes against `re^2 + im^2` of `HarmonicResponse::shell_stresses` | 1e-8 | acceptance | 1e-11 | 1000 | code verification |
| D2 (a1) | the same run: `C_0, C_1, C_2, C_4`, every entry, against `sum_k w_k f_k^n Re(z_i conj z_j)` of the harmonic resultants `z` on the same nodes | 1e-8 | tolerance table, two routes | 1e-11 | 1000 | code verification |
| D3 (a1) | S(16), two patterns (sine load, tip force), spectra 1 and 4, correlation 0.5: `C_0` against `sum_k w_k sum_ab G_ab Re(z_ia conj z_jb)` | 1e-8 | tolerance table, two routes | 1e-11 | 1000 | code verification |
| S1 (a1) | the `C_0` of D3: the blocks of the surface stresses against those formed from `N` and `M` by `sigma = N/t +- 6 M/t^2` | 1e-8 | tolerance table, two routes | 1e-13 | 1e5 | code verification |
| T1 (a1) | the run of D1 with a temperature field `10 + 5x` K given to the model: `C_0` against that without it | 1e-8 | tolerance table, two routes | 1e-11 | 1000 | code verification |
| E1 (a1) | S(32), one mode, base acceleration along z, `G = 1` on `[0, 10 f_1]`: `m_0` of `M_xx` in the root row against K1 with `F = -M r` formed in the test from the mass matrix | 1e-5 | ADR 1150 row R1 | 1.1e-7 | 90 | code verification |
| R1 (a4) | refused: a Hex8 bar; a pattern of the wrong length; and, as before, a stress request of `response` on the strip | errors | D1, D5 | errors | n/a | code verification |
| B1 (a4) | existing tests, unedited: `rcfd-fem` `sa_random`, `sa_random_cross`, `sa_random_stress_moments`, `sa_random_default_bits`, `sa_random_cross_default_bits`, `sa_random_stress_default_bits`, `sa_broadband`, `sa_broadband_default_bits`, `sa_shells_random_harmonic_stress_f983`, `sa_shells_linear_dynamics_f630`, `sa_shells_linear_dynamics_bits_f630`; `rcfd-api` `solid_case_random_f565`, `baseline_hashes` | pass | rule 3; tolerance table, bit-identity | pass | n/a | unchanged default output |
| N1 | negative controls: K1 at `zeta = 0.025` is off by more than 0.1; the densities of D1 without static correction by more than 1e-6; `C_0` of D3 with correlation 0 by more than 1e-3; the largest `N_xx` at zero displacement in T1 is above 1.2e5 N/m | as stated | tolerance table, the sentence on negative controls | 0.25; 0.07; 0.1; 3.6e5 | n/a | code verification |

No row is of kind validation; the acceptance claims no agreement with a measured case.

**Runs.** No test runs on the shared machine (the maintainer's word of 2026-12-24). The registered run is one selected Windows run of `gate.yml` on
this branch with the new test and the tests of B1. `cargo check`, `clippy` and `rustfmt` run locally.

## Mutations

Each alone, on a hosted run of a gate branch that applies the patch and expects the new test to fail; the unchanged code is the registered run.

| Id | Change in `shell_stress` | Must fail |
|---|---|---|
| M1 (committed) | the static residual is dropped | D1 |
| M2 | the values at zero displacement are not subtracted | T1 |
| M3 | top and bottom stresses are swapped | D1 |
| M4 | `C_1` and `C_2` are swapped in the result | C1, D2 |

## Decision

**done** if every row holds in the registered run and each mutation is caught; **partial** otherwise.

## What is not covered

- A root mean square von Mises stress or a fatigue rate of a shell surface.
- Transverse shear stress through the thickness, ply stresses of a layup, stresses at the nodes.
- Case-file keys, the Studio and `rcfd-api`; F-983's open row.
- Agreement with a measured plate.

## Addendum 1: results (2026-12-24)

**Registered run**, commit dee0d69b7, `gate.yml` selected run 51581765731 (Windows), one run, no amendment: the 14 binaries of the new test and row B1 passed.
The gate does not keep the printed values of a passing test. The values below come from run 51584673444 (Linux), the same crate sources with the
output shown; its gate branch adds only a workflow file and patch files.

| Id | Limit | Shell4 | Shell3 | |
|---|---|---|---|---|
| C1 | <= 1e-5 | 1.14e-7 | 1.14e-7 | met |
| C2 | <= 1e-3 | +1.50e-4 | -1.65e-5 | met |
| D1 | <= 1e-8 | 2.9e-11 | 2.8e-12 | met |
| D2, worst of `C_0, C_1, C_2, C_4` | <= 1e-8 | 3.4e-13 | 3.2e-14 | met |
| D3 | <= 1e-8 | 7.8e-13 | 9.7e-14 | met |
| S1 | <= 1e-8 | 1.7e-15 | 1.6e-15 | met |
| T1 | <= 1e-8 | 3.1e-13 | 2.7e-13 | met |
| E1 | <= 1e-5 | 1.14e-7 | 1.14e-7 | met |
| R1 | refused | refused | not run | Shell3 open; see below |
| B1 | pass | pass | pass | met |
| N1: zeta; static correction; correlation; `N_xx` | > 0.1; 1e-6; 1e-3; 1.2e5 N/m | 0.25; 1.80; 0.32; 3.56e5 | 0.25; 9.90; 0.32; 3.58e5 | met |

The root mean square root moment is 159.367 (Shell4) and 159.353 N m/m (Shell3); the continuum gives 159.355.

**Mutations**, run 51581864027 (Linux), each alone: M1 (committed) fails D1, D2 and D3; M2 fails T1; M3 fails D1, D2, D3 and S1; M4 fails C1 and D2. All caught
by the rows named. M3 moves the densities of D1 by only 1.5e-3, because each surface is nearly symmetric in bending; the cross terms of D2 move by 2.

**Static checks here:** clippy of `rcfd-fem` (all targets) and `rustfmt` clean; every mutation patch of the repository applies to the changed `random.rs`.

**Deviations.** The strip rows of R1 ran on Shell4 only, although the table says that all rows run on both elements: an omission of the test, not a miss.
The values were read from a second run, as said above.

**Decision:** open until amendment 1 has run.

## Amendment 1 (2026-12-24, written before its run)

The test of R1 runs its strip rows on Shell4 and Shell3. No limit, no other row and no library line changes. One selected Windows run of `gate.yml` with the new
test alone, once; **done** if it passes, else **partial**.

## Addendum 2: amendment 1 (2026-12-24)

Selected Windows run 51585904376 at 23efc5a9d, once: the three tests pass, R1 now on both elements. Every row holds.

**Size, actual:** done; 0; 0; 0; 175000 (estimate).

**Decision by the registered rule: done.**

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status: done.

> ADR 1513, 2026-12-24, done: opt-in RandomSolver::shell_stress gives the 14 x 14 covariances and the spectral moments of the membrane forces, moments, shear forces and surface stresses of each Shell4 and Shell3 element; the root moment of the S(32) strip meets one mode in closed form within 1.2e-7 and Euler-Bernoulli within 1.5e-4 (limit 1e-3), the densities meet the harmonic resultants within 3e-11 (limit 1e-8); existing random and shell tests and baseline_hashes pass unedited.
