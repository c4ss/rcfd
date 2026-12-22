# ADR 1304: F-1262 registration: BDF2 on the sliding mesh keeps a uniform decaying k and omega uniform

Status: **REGISTERED 2026-12-22, written before any code of F-1262 on the branch and before the registered run.** A probe on a scratch copy came first, as the
brief asks; it is disclosed below with its numbers. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1262-bdf2-uniform-decay.md` ([the brief](briefs/f1262-bdf2-uniform-decay.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1262-bdf2-uniform-decay` at aa1cd0031.
Scratch folder `E:/projects/cfd/w49i-work/f1262-bdf2-uniform-decay-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

[ADR 1302](1302-f1252-registration-k-and-omega-with-the-true-seams-at-the-new-level.md) measured 2.98e-10 of non-uniformity in a decaying free stream on
the sliding sector with BDF2, against 1e-10 and 1e-12, and named the source volume of
[ADR 1286](1286-f1047-registration-bdf2-on-the-sliding-mesh.md) D6 as the probable cause.

## The cause, by derivation

`V1, V0, V00` are the volumes of a cell at the levels `n+1, n, n-1`, `q1, q0, q00` the values, `r = dt/dt_old`, `c0, c1, c2` the BDF2 weights. For uniform fields
the volume balance `sum m3 = (c0 V1 - c1 V0 + c2 V00)/dt` leaves of the discrete equation, with the source rate `R` over a volume `V*`,

    c1 V0 (q1 - q0)/dt - c2 V00 (q1 - q00)/dt = V* R.

On the mesh at rest `R = (c0 q1 - c1 q0 + c2 q00)/dt`. Put into the line above, `V0` times it, `c2 (V0 - V00)(q1 - q00)/dt` is left over. With `V* = (1+r) V0 - r V00` the
residual of the frozen solution is

    r (V0 - V00) (q1 - (1+r) q0 + r q00)/dt,

the departure of q from the straight line through its old levels. **No source volume can remove it**: `V*` would have to depend on `q1, q0, q00`, differently for k and omega.
It is zero for a q linear in time or for `V0 = V00`.

## Probe (disclosed)

The run US with BDF2 on a scratch copy, one thing switched at a time. Largest departure of k from its mean at step 2 and at step 30:

| Switched | step 2 | step 30 |
| --- | --- | --- |
| nothing | 1.3e-10 | 2.5e-10 |
| relative tolerance of the k and omega solves 1e-10, or 1e-15, in place of 1e-14 | 1.3e-10 | 2.5e-10 |
| five Euler steps before BDF2 is switched on (first two three-level steps; last step) | 1.3e-10, 2.2e-10 | 2.5e-10 |
| source volume `V0` | 2.9e-7 | 3.7e-7 |
| source volume `V1` | 3.5e-7 | 4.1e-7 |
| level n with the volume `V1` | 1.3e-3 | 1.7e-3 |
| level n-1 with the volume `V0` | 3.8e-4 | 4.9e-4 |
| the decay replaced by a constant sink, so k and omega are linear in time | 8.8e-15 | 5.6e-15 |
| the term D1 below added | 9.1e-15 | 1.0e-14 |

So neither the tolerance nor the start after Euler matters, the volumes of the old levels and of the source are the right ones, and the remainder is the
curvature of q in time. Volumes change by up to 2.1e-3 of a cell per step. At the same end time the departure is 2.5e-10, 5.0e-11, 1.4e-11 for `dt`, `dt/2`, `dt/4`: second order.
**The rows U below are therefore not blind.** The variable-step row V, the order row O and the flux row C were not run with the term.

## Design

**D1. The term.** On a three-level sliding step the equations of k and omega get `-r (V0 - V00)(q1 - (1+r) q0 + r q00)/dt` on the source side, `q1` implicit. A uniform field
then has `V0` times the equation of the mesh at rest, for every history and step ratio, sweep by sweep.

**D2. Order.** `V0 - V00 = O(dt)` and `q1 - (1+r) q0 + r q00 = O(dt^2)`, so the term is `O(dt^2)` per unit of time for any smooth q, uniform or not: BDF2 stays of second order.
The other exact choice, sources over `V0` with `c2 (V0 - V00)(q1 - q00)/dt`, is only of first order where q also changes by fluxes. Not taken.

**D3. Always on with BDF2 on a sliding step.** BDF2 with `[mesh.sliding]` is a library call without a case key, and the term corrects it. An opt-in would keep an error nobody
wants. No default run changes.

**D4. By name.**

| Case | Decision |
| --- | --- |
| implicit Euler, the first step of BDF2, meshes at rest | same calls, equal bits |
| the monitor and the fluxes of k | unchanged: the term belongs to a cell, no flux changes |
| conservation of the integral of k | the term adds `O(dt^2)` in the interface cells, whose volume alone changes; sources do so already |
| diagonal | gains `r (V0 - V00)/dt`, of either sign, at most 1e-2 of `c0 V1/dt` here; larger volume changes are not claimed |
| deforming mesh with SST | BDF2 stays refused (ADR 1295) |
| momentum | unchanged; its sources are not part of this |
| wall cells with a prescribed omega | the prescribed value wins, as today |

## Set-ups

- **US** of ADR 1302: sector of 60 degrees, `u = (0, 0, 1)`, 20 rad/s, `dt = 0.0021`, 30 steps with one re-imaging, 2 outer iterations, k0 = 1, omega0 = 2, BDF2,
  `periodic_partner = new_level`, tolerance 1e-14, sliding and frozen.
- **V (library)**: the annulus pair of ADR 1286 F1, `u = (1, 0.5, 0)`, 1 rad/s, 3 outer iterations, k0 = 1, omega0 = 2, 24 steps of 0.005, 0.0025, 0.0075 in turn, against the variable-step
  BDF2 recurrence of one cell. *Checked for degeneracy:* the step ratio is never 1 after the first step, the rotor turns, no node comes closer than 1e-4 rad to a coincidence.
- **O (library)**: the order case of ADR 1286 S1 with k-omega SST, rotor at 2 rad/s, `T = 0.5585`, steps `4q, 2q` against `0.5q`. The flow, k and omega are not uniform.
- **C**: FS of ADR 1273 with BDF2, 1 rad/s, 2 outer iterations, 40 steps, `new_level`.

## Checks

U, C and D in `crates/rcfd-api/tests/sst_bdf2_decay_f1262.rs`, V and O in `crates/rcfd-turb/tests/sst_bdf2_decay_f1262.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| U1 | US, every step, sliding: `max abs(q - mean)/mean` for k and omega | `<= 1e-10` | acceptance | 1e-14 (probe) | 1e4 | code verification |
| U2 | US, every step: sliding against frozen, k and omega | `<= 1e-12` relative | acceptance | 6e-15 (probe) | 160 | code verification |
| K | F-1252's missed rows: `u_bdf2_free_stream_on_the_sliding_sector_known_miss`, run with `--ignored`, not edited | passes | the brief | passes | exact | code verification |
| V | V, every step, every cell, against the recurrence | `<= 1e-12` relative | tolerances row 2, rounding only | 1e-14 | 100 | code verification |
| O | O: `e(4q)/e(2q)` of velocity, k, omega | `>= 3.5` each | ADR 1286 O1; there 3.970, 3.718, 4.263 without a limit | the same to 1 % | 1.06 | solution verification |
| C | C, every step: `sliding_k_flux`; wrap pairs present; k, omega positive | `<= 1e-10` | ADR 1273 C1 | 1e-15 | 1e5 | code verification |
| D | hashes of u, p, flux, k, omega after 10 steps of FS from this program and that of aa1cd0031: Euler sliding, Euler frozen, BDF2 frozen | equal | acceptance; rule 3 | equal | exact | unchanged default output |
| D' | the same, BDF2 sliding | differs | control that D sees the change | differs | exact | code verification |
| M | the committed rows of ADR 1286 with SST, S1 and F1 (`sliding_bdf2_sst_f1047`), before and after | recorded; its limits hold | the brief | change below 1 % | none | code verification |
| X | unedited: `baseline_hashes`; `--lib` of rcfd-turb and rcfd-api; rcfd-turb `f286_transient_sst`, `sliding_bdf2_sst_f1047`, `sst_deforming_f1048`, `sst_true_seams_f1252`; rcfd-api `sliding_bdf2_f1047`, `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `sst_true_seams_f1252`, `solved_rotation_implicit_sst_f1067`, `f286_default_bits`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

One registered run of the two new files and of K. No row compares with a measurement.

### Mutations

In a copy with a build folder of its own; the base program of D in another.

- MU1 the term with the opposite sign: U2. Committed beside the library test, where V catches it.
- MU2 the term with `r = 1` in the straight line: V.
- MU3 the straight line replaced by `q0`: U2.
- MU4 the term with `V1 - V0` in place of `V0 - V00`: U2.
- MU5 the sources over `V0`: U2.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**. A row that misses is recorded with its limit and becomes an ignored
`*_known_miss` test, and the item is **partial**.

## What is not covered

The case key of BDF2 on a sliding mesh (held, ADR 1286); volume changes that are not small; the same question for other transported scalars; the planar slider;
agreement with a measured case.

## Amendment 1 (2026-12-22, before any code on the branch and before the registered run)

The statement in V that no node comes closer than 1e-4 rad to a coincidence is false at 1 rad/s: the closest approach is 8.6e-6 rad. V therefore turns at 1.15 rad/s, where it is
5.6e-4 rad (computed from the angles alone, no run). Its steps, limit and comparison are unchanged.

## Amendment 2 (2026-12-22, after the registered run, before the corrected run of V)

In the registered run on 13595a6fb V missed, `6.1e-2` against `1e-12`; every other row was met. **The set-up is defective: its flow diverges.** The eddy viscosity `k0/omega0 = 0.5` with the
step 0.0075 makes the flow solver unstable on the turning annulus. Velocity error of the uniform flow, largest over the cells, at steps 3, 9, 15 and 24, on a scratch copy **without the term of D1**:

| Steps | Scheme | 3 | 9 | 15 | 24 |
| --- | --- | --- | --- | --- | --- |
| 0.005, 0.0025, 0.0075 (V) | BDF2 | 4e-15 | 4e-12 | 2e-7 | 2 |
| the same | Euler | 1e-14 | 5e-8 | 3 | 2 |
| the same, rotor at rest | BDF2 | 1e-15 | 2e-15 | 1e-15 | 2e-15 |
| 0.0075 constant | BDF2; Euler | 3e-14; 8e-13 | 1e-6; 0.1 | 4; 4 | 4; 2 |
| 0.005 constant | BDF2 | 3e-15 | 4e-15 | 4e-15 | 4e-15 |
| 0.003, 0.0015, 0.0045 | BDF2 | 5e-15 | 4e-15 | 4e-15 | 5e-15 |
| the same | Euler | 4e-15 | 4e-15 | 2e-13 | 5e-8 |

Euler and BDF2 both do it, so it is neither the term nor BDF2, and it was there before this item. The cause inside the flow solver was not looked for.

Corrected V: steps 0.003, 0.0015, 0.0045 (the same ratios) and 0.95 rad/s (closest approach to a coincidence 7.7e-4 rad), and the test also asks that the velocity stays uniform within
1e-10 (ADR 1286 U1), so that a diverging flow cannot pass or fail for the wrong reason. The limit of V is unchanged. k and omega of this set-up were not looked at before the run. The first set-up stays as an ignored
record. MU1 and MU2 are run again on the corrected V, because a diverged flow catches anything. **For the decision rule V stays missed in the registered run.**
