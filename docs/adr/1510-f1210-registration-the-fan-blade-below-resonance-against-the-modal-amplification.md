# ADR 1510: F-1210 registration: the response of the fan blade below resonance against the modal amplification

Status: **REGISTERED 2026-12-24, written before any code of F-1210 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [the brief](briefs/f1210-below-resonance.md); rules:
[agent-rules.md](../process/agent-rules.md), version 7. Branch `f1210-below-resonance`, base B = `2c3754158`.

Size (agent): done; 0; 0; 0; 160000

## The item

Acceptance of F-1210, from `docs/roadmap.json`, unchanged:

> Every limit not stated here is registered in the ADR before the run. On the blade and crossing of ADR 1118 (track 0, engine order 4, zeta = 0.01), the tip amplitude at one tenth of the frequency divided by the static tip amplitude equals the modal amplification sum_r s_r / (1 - 0.01 lambda_1 / lambda_r) + s_res (s_r the modes' shares of the static tip vector, s_res that of the static correction) within 1e-3, and at one twentieth of the frequency the amplitude is within 0.5 percent of the static value.

**F-406 (partial) does not stand in the way.** Its open points are BP2, the response at a tenth of the frequency within 1 percent of the static value,
which is why this item exists; the control NC2 on the hub's harmonic split; and the uncaught mutation MU2 at speed 0. The last two concern the hub
and the path at rest, which are not used here. BP2 stays the known miss it is. One known answer: ADR 1118 measured 1.0238e-2 for the
excess at a tenth of the frequency with the same solver. No value at a twentieth and no reference value exists.

## The formula, derived

Free equations of the clamped blade at the speed of the crossing: `K x + C x. + M x.. = F e^(i w t)`, `K = K_0 + Omega_c^2 (K_sigma,1 - M_perp)`. With
all modes `K phi_r = lambda_r M phi_r`, `phi_r^T M phi_s = delta_rs`, `P_r = phi_r^T F`, and damping `c_r = 2 zeta sqrt(lambda_r)` per mode,

`x(w) = sum_r phi_r (P_r / lambda_r) H_r`, `H_r = 1/(1 - b_r^2 + 2 i zeta b_r)`, `b_r^2 = w^2 / lambda_r`.

At `w = 0` this is `x_0 = K^-1 F`. With `n` modes kept, **the static correction** is the static answer of all the others,
`x_res = x_0 - sum_(r <= n) phi_r P_r / lambda_r`, added with `H = 1`: `x(w) = sum_(r <= n) phi_r (P_r/lambda_r) H_r + x_res`.

Let `T` take the tip mean of a field (three components), `t = T x_0`, `d_r = T phi_r P_r / lambda_r`, `s_r = t.d_r / t.t`, `s_res = t.(T x_res) / t.t`; so
`sum s_r + s_res = 1`. At `w^2 = q lambda_1`, `b_r^2 = q lambda_1 / lambda_r`. The part of `T x(w)` along `t`, without damping, over `|t|` is

`A(q) = sum_r s_r / (1 - q lambda_1 / lambda_r) + s_res`,

the acceptance's formula with `q` = 0.01. The amplitude `|T x(w)| / |t|` differs from it by three things:

1. **Damping.** `|H_1| (1 - b^2) = 1/sqrt(1 + (2 zeta b/(1 - b^2))^2)`. At `b = 0.1`, `zeta = 0.01` it is `1 - 2.04e-6`; at `b = 0.05` it is `1 - 5.0e-7`. That is 0.2 percent
   of the limit 1e-3: **not noticeable.**
2. **The part across `t`.** It adds `e^2/2`, `e <= sum_r |d_r,across| / |t| * b_r^2/(1 - b_r^2)`. Even with all of mode 1 across, `e` is 1.0e-2 and the
   term 5e-5, 5 percent of the limit; expected far less, as mode 1 carries nearly all of `t`.
3. **Truncation.** The correction has `H = 1` in place of `1/(1 - b_s^2)`. The fourth mode is at 1835 Hz and the first at about 200 Hz, so the
   missing part is below `0.01 (200/1835)^2 = 1.2e-4` of `s_res`, itself of order 1e-2: about 1e-6.

A is bound to be about `1/(1 - q)`: 1.0101 at a tenth and 1.0025 at a twentieth (1.01023 and 1.00254 with the shares of a uniform beam, ADR 1118 arithmetic 7).

## Design

New test file `crates/rcfd-fem/tests/si_fan_below_resonance_f1210.rs`; no library change. Blade, material, clamp, modal options and unit pressure of ADR 1118 (D2, D4),
mesh `[12, 2, 8]`, the crossing of track 0 with order 4 from `RotatingPart::campbell` over the same 17 speeds.

- **The solver's side:** `HarmonicSolver` with the four rotating modes and `Ratio(0.01)`, its own correction off, plus `x_res` on the rotating stiffness, exactly as ADR 1118 D4
  (the library's correction does not know the spin softening). Tip amplitude at `sqrt(q lambda_1)`, `q` = 1/100 and 1/400, over that of `x_0` from `SkylineLdlt`.
- **Reference 1, the formula:** evaluated in the test from the mode vectors, with `lambda_r` as Rayleigh quotients of the matrices and its own static solution. It uses
  no function of `harmonic.rs`. It shares the mode vectors with the solver.
- **Reference 2, no modes at all:** `(K - w^2 M) x = F` solved at `w` = 0 and at both frequencies by a conjugate gradient method written in the test, undamped (point 1 above);
  the matrix is positive definite below the first resonance. It contains every mode of the mesh and has no truncation. It shares only `K`, `M`
  and `F` with the solver: an error in those (assembly, pre-stress, spin softening) is not seen here; ADR 1118 CB4 to CB6 and ADR 1507 look at that.
- **Reference 3, the complex sum:** the formula for the vector `T x(w)` with damping, written out in the test: what the solver should give to rounding.

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B0 | the crossing speed against ADR 1118's 313.965 rad/s | <= 5e-4 rad/s | ADR 1118 addendum 1, CB2, half a unit of the last digit | 0 | - | code verification |
| B1 | `q` = 1/100: solver's ratio against reference 1, relative | <= 1e-3 | the acceptance | 5e-6 | 200 | code verification |
| B2 | `q` = 1/400: solver's ratio less 1 | <= 5e-3 | the acceptance | 2.54e-3 | 2.0 | code verification |
| B3 | `q` = 1/100 and 1/400: solver's ratio against reference 2, relative | <= 1e-3 | the acceptance's limit | 5e-6 | 200 | code verification |
| B4 | `q` = 1/100 and 1/400: solver's ratio against reference 3, relative | <= 1e-8 | tolerance table, same discrete problem by two routes | 1e-11 | 1000 | code verification |
| C1 | tip amplitude of `x_0`: conjugate gradients against `SkylineLdlt`, relative | <= 1e-8 | the same row | 1e-10 | 100 | code verification |
| N1 | control: reference 1 with `q` = 0 (that is 1) against the solver's ratio at `q` = 1/100 | >= 1e-3 | B1's limit: B1 can tell the amplification from none | 1.02e-2 | 10 | code verification |
| D | files changed from B | this ADR, the brief, the test, its patch, the fragment and the page generated from it, the proposal | rule 3 | as stated | exact | unchanged default output |

B1's limit is a tenth of the effect itself (1.02e-2), so B1 alone is a weak test; B4 is the sharp one. The excess of the solver over the excess of
references 1 and 2 is printed, without a limit.

**Mutations**, on a copy with its own build folder, one run each: Y1 in `HarmonicSolver::transfer`, `a = l + w2` (committed as
`si_fan_below_resonance_f1210.mutation.patch`), must fail B1 and B3; Y2 there, `w2` halved, must fail B1; Y3 the factor 2 dropped in `ModalDamping::Ratio`, must fail B4
and, by point 1, not B1.

**Decision.** Done if B0 to B4, C1, N1 and D are met and Y1 to Y3 are caught by the rows named; otherwise partial with the misses named. A correction of a defect in the
test's own code, committed as an amendment before the new run with no limit changed, does not prevent done.

**Fast gate.** The whole test is expected to take a few seconds; if it takes more than 20 s, the conjugate gradient rows become an ignored heavy test.

## Addendum 1: results (2026-12-24)

**Registered run**, commit e26911503, one run, no amendment, 63 s. Crossing 313.965339 rad/s; modes at 199.88, 597.77, 1297.43 and 1852.52 Hz; shares of the
static tip 1.014784, -0.007911, -0.007173, 0.001377, static correction -0.001078; the part of mode 1 across the static tip 0.024.

| Ratio to the static tip | Solver | Formula (1) | Without modes (2) | Complex sum (3) |
|---|---|---|---|---|
| one tenth | 1.010237899 | 1.010239947 | 1.010239843 | 1.010237899 |
| one twentieth | 1.002540216 | 1.002540721 | 1.002540690 | 1.002540216 |

| Id | Limit | Measured | |
|---|---|---|---|
| B0 | <= 5e-4 rad/s | 3.4e-4 | met |
| B1 | <= 1e-3 | 2.03e-6 | met |
| B2 | <= 5e-3 | 2.540e-3 | met |
| B3, 1/10; 1/20 | <= 1e-3 | 1.92e-6; 4.7e-7 | met |
| B4, 1/10; 1/20 | <= 1e-8 | 5.1e-12; 1.3e-12 | met |
| C1 | <= 1e-8 | 2.0e-10 | met |
| N1 | >= 1e-3 | 1.02e-2 | met |

What is left between the solver and the formula, 2.03e-6, is the damping: the derivation gave 2.04e-6 before the run. Without a limit: the solver's excess over the static
value is 0.99980 of the formula's and 0.99981 of the solution's without modes. So BP2 of ADR 1118 is explained: the 1.02 percent is the amplification itself.

**Mutations**, on a copy with its own build folder: Y1 (`l + w2`; committed) fails B1 (2.0e-2), B3 and B4; Y2 (`w2` halved) fails B1 (5.1e-3), B3 and B4; Y3 (factor 2 of the damping dropped)
fails B4 (1.5e-6) and leaves B1 met, as derived. All caught by the rows named.

**Fast gate.** 63 s is above the registered 20 s, so B3 and C1, the conjugate gradients, are now the ignored heavy test
`the_blade_below_resonance_against_a_solution_without_modes`; the gate runs B0, B1, B2, B4 and N1 with unchanged limits. There the references take the static solution of the
solver's side, which C1 showed to be the same within 2e-10. The short form does not guard against an error in the mode vectors or in the static solution.

**Not shown:** anything about `K`, `M` or the load, which both sides share; the library's own static correction, which has no spin softening and is off here as in ADR 1118; a real blade: the material is nominal and the damping assumed.

**Size, actual:** done; 0; 0; 0; 160000 (estimate).

**Decision by the registered rule: done.**

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status: done.

> ADR 1510, 2026-12-24, done: at one tenth of its first frequency the demonstration blade answers with 1.010238 times the static tip amplitude, the modal amplification within 2.0e-6 (limit 1e-3), and within 1.9e-6 of a solution without modes; at one twentieth it is 0.254 percent above static (limit 0.5 percent).
