# ADR 1334: F-1255 registration: [transient] of the solid case with rigid sets

Status: **REGISTERED 2026-12-22, written before any code of F-1255 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-22. The item has no brief of its own; it follows from
[ADR 1280](1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md) (addendum 2, follow-up 2), whose brief is `docs/adr/briefs/f1121-solid-set-rigid.md` ([the brief](briefs/f1121-solid-set-rigid.md)).
Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1255-f1256-solid-small` on e35cf29f3 ("the base"), shared with F-1256 (ADR 1333). Scratch folder
`E:/projects/cfd/w49i-work/f1255-scratch`.

Size (agent): done; 0; 0; 1; 150000

## What was read

F-1255 on the roadmap; ADRs 0389, 0393, 0866, 1280; `rcfd-fem` `transient.rs`, `mpc.rs`, `modal.rs`; `rcfd-api` `solid_case.rs` (`run_transient`), `solid_case/speed_history.rs`; the tests
`si_solid_case_dynamic.rs` and `solid_case_rigid_region_f1121.rs`. No external source; the integrator is that of ADR 0389, unchanged. Nothing was run but a two-line evaluation of Arithmetic 2.

## Why it is refused today

With a rigid set the unknowns are those of the mesh and six more per set, the motion of its reference point. `run_transient` gives the integrator zeros, or a mode, of the length of the mesh's equations.
For a start from rest the length is all that is wrong. **For a start from a mode zeros at the end would not do:** the reference point moves in the mode, and the integrator reads the start from the independent unknowns, which
include the reference point's. It would refuse the vector as not admissible.

## Design

- **D1.** From rest: the start vectors have `Integrator::n_unknowns()` values.
- **D2.** From a mode, with a rigid set: the modes come from `rcfd_fem::mpc::modal_analysis_mpc`, which `modal_analysis` itself calls for such a model, and the start is the mode over all unknowns (`MpcModes::expanded`).
  Without a rigid set the call stays `modal_analysis`.
- **D3.** `q = phi^T M u` and `p = phi^T M v` are taken over the mesh's unknowns, as today: the reference point has no mass of its own. The last displacement and velocity of the run stay one value per mesh equation.
- No key, no schema and no report field is new. A case without a rigid set takes the calls and the vectors it took.
- `[transient.speed_history]` with `coriolis` or `spin_softening` keeps its refusal of the transformation path (ADR 1121); without them it follows D1.

## Arithmetic

The average-acceleration step (Newmark 1/4, 1/2, the default) turns the pair `(q, p/omega)` of a mode by the constant angle `theta = 2 atan(Omega/2)`, `Omega = omega dt`, exactly (the period error `Omega^2/12` of ADR 0389 A3
is its expansion).

1. **From a mode:** `q_n = q_0 cos(n theta)`.
2. **A bar whose first mode is known.** Hex8, all nodes held in y and z, x = 0 clamped, `nu` = 0, `E` = 2e11, `rho` = 7850, section 1; two soft elements of `h` = 0.25, then a rigid region of length 2. For a motion uniform over
   the section there are two unknowns, the middle plane and the region: `K = (E/h) [[2, -1], [-1, 1]]`, `M = (rho h/6) [[4, 1], [1, 2]] + diag(0, 2 rho)`. The smaller root of `det(K - lambda M)` gives `omega` = 4847.4699 rad/s. It is
   the first mode of the whole: a middle plane that does not move as one is stiffer.
3. **From rest under a constant load, one unknown.** The same with one soft element of `h` = 0.5: `k = E/h`, `m = 2 rho + rho h/3`, end traction `t` = 1e6, `u_s = t/k` = 2.5e-6. `u_n = u_s (1 - cos(n theta))`, the strain energy is
   `k u_n^2/2`, the kinetic energy `(k u_s^2/2) sin^2(n theta)`.

## Checks

`crates/rcfd-api/tests/solid_case_transient_rigid_f1255.rs`; the cases are run from their texts by `run_solid_case_any`. Clauses: a1 it runs from rest and from a mode, by `set` and by `element_set`; a2 the closed form of
ADR 0866's check within its limits; a3 the bits of other cases.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a1 | the bar of Arithmetic 3 from rest, 500 steps of `Omega` = 0.2: strain and kinetic energy of every step and the last displacement of the region against the closed form, over their largest values; by `element_set` | <= 1e-9 each | tolerance table, "agreement with a closed form" | 1e-12 | 1e3 | code verification |
| M1 | a1, a2 | the bar of Arithmetic 2 from mode 1, `Omega` = 0.2 (3142 steps) and 0.1 (6284 steps), by `element_set`: `omega` against Arithmetic 2 | <= 1e-9 | tolerance table, "agreement with a closed form" | 1e-13 | 1e4 | code verification |
| T1 | a2 | the same runs: `abs(A_N/A_0 - 1)`, `A = sqrt(q^2 + (p/omega)^2)` | <= 1e-9 each | ADR 0866 T1 | 1e-14 | 1e5 | code verification |
| T2 | a2 | the same runs: `max_n abs(E_n/E_0 - 1)` | <= 1e-10 each | ADR 0866 T2 | 3e-14 | 3e3 | code verification |
| T3 | a2 | the same runs: the period error from the zero crossings of `q` against `Omega^2/12`, `abs(e/(Omega^2/12) - 1)` | <= 0.05 each | ADR 0866 T3 | 2.6e-3, 6.6e-4 | 19, 75 | code verification |
| T4 | a2 | `log2(e(0.2)/e(0.1))` | >= 1.9 | ADR 0866 T4 | 1.997 | 1.05 | code verification |
| T5 | a2 | the same runs: `max_n abs(q_n/q_0 - cos(n theta))` | <= 1e-9 each | tolerance table, "agreement with a closed form" | 1e-12 | 1e3 | code verification |
| T6 | a2 | a block of two materials with `nu` = 0.3, clamped by a thin layer, region rigid by `element_set` and free to turn, from mode 1, `Omega` = 0.2, 3142 steps: T1, T2 and T5 | their limits | as T1, T2, T5 | 1e-12 | 1e3 | code verification |
| K1 | a1 | the bar from rest and from mode 1 (20 steps each), and the block from mode 1: the region by `set` and by `element_set` with the same `reference`: the `.vtu` and the report without `outputs` | equal bytes, 3 of 3 | ADR 1280 a2 | equal | exact | code verification |
| N1 | a2 | negative control of T5: `q_n/q_0` against `cos(n Omega)`, the motion without the step's period error, `Omega` = 0.2 | >= 1e-3 | the row T5 it controls | about 2 | 2e3 | code verification (negative control) |
| B1 | a3 | unedited: `si_solid_case_dynamic`, `si_solid_case_dynamic_default_bits`, `solid_speed_history_prestress_f1211` and the other `solid_speed_history*` files, `solid_reads_motion_history_f1074`, `solid_case_load_only_f1122`, `solid_case_load_only_combined_f1122`, `solid_case_load_only_rigid_f1122`, `solid_case_rigid_excluded_f1121`, `solid_case_rigid_region_f1121` (one test expected red, below), the lib tests of `rcfd-api` | 0 failed but the one named | the acceptance; rule 7 | 0 | exact | unchanged default output |
| Q1 | rule 7 | as Q1 of ADR 1333 | as stated | rule 7 | met | exact | code verification |

**The existing test that expects today's refusal.** `solid_case_rigid_region_f1121.rs`, `b1_modes_and_motion_corrected_3`, asserts by `expect_err("refused")` that `[transient]` refuses the rigid set by key and by hand alike.
It must fail once this item works. It is not edited here; the edit is in the results for the maintainer. What it guards, that key and hand-written table agree, is K1.

**Mutation** (committed as `solid_case_transient_rigid_f1255.mutation.patch`): MU1, the start from a mode takes the mode over the mesh's unknowns with zeros for the reference points. Must be caught by M1's run.

## Decision rule

**Done** if every row holds on one commit and the mutation is caught; **partial** otherwise. The edit of the one test is the maintainer's; until it is made the item is held, not merged.

## Not covered

`[nonlinear]` with a rigid set. A start velocity. The Coriolis and softening terms with a rigid set. An output of the reference point's motion.

## Addendum 1: results, 2026-12-22

Release profile, on c4975335d. Every row was run once and met at the first run.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | 1e-9 each | strain energy 1.3e-14, kinetic energy 2.0e-14, last displacement 5.2e-15 | yes |
| M1 | 1e-9 | below 1e-15 in both runs (`omega` = 4847.469912) | yes |
| T1 | 1e-9 | `Omega` 0.2: 6.4e-15; 0.1: 3.0e-15 | yes |
| T2 | 1e-10 | 1.5e-14; 1.1e-14 | yes |
| T3 | 0.05 | 2.570e-3; 6.639e-4 | yes |
| T4 | >= 1.9 | 1.9972 | yes |
| T5 | 1e-9 | 7.3e-14; 7.0e-14 | yes |
| T6 | as T1, T2, T5 | 0; 4.9e-15; 1.5e-13 | yes |
| K1 | equal bytes, 3 of 3 | 3 of 3 | yes |
| N1 | >= 1e-3 | 1.73 | yes |
| B1 | 0 failed but the one named | the one named and no other | yes |
| Q1 | as stated | as in ADR 1333; clippy and the proposal check again after the merge of `f1256-static-materials-meet` | yes |

In T6 the region does turn: over its end section the x displacement of mode 1 goes from -8.0e-3 to a positive value.

Mutation MU1: caught by M1's run, T6 and K1, each refused with "initial displacement ... is not admissible".

**The edit of the existing test, for the maintainer.** `crates/rcfd-api/tests/solid_case_rigid_region_f1121.rs`, `b1_modes_and_motion_corrected_3`, lines 833 to 842 (the closure `refusal`, its two calls and the row on them) become

```rust
    let a = files("c3_b1_transient_key", &m, &block(1.0, KEY, &march));
    let b = files("c3_b1_transient_hand", &m, &block(1.0, &hand, &march));
    same(&mut c, "B1 transient", &a, &b);
```

Reason: the refusal it asserts is what F-1255 takes away; the row still says that key and hand-written table agree, now by the bytes of the files. Proved on a `git archive` copy: 8 passed, 0 failed, 8 ignored, the row "report.json
459 bytes, result.vtu 5397 bytes equal: true". It is not made on the branch.

Size (actual): done; 0; 0; 1; not measured

**Decision by the rule: done, held** until the edit above is made.

## Open questions for the maintainer

1. The edit of `solid_case_rigid_region_f1121.rs` above. (a) make it; (b) keep `[transient]` refusing rigid sets, which drops the item. Recommendation (a).

## For the lead: roadmap entries

Status proposed: done, in `docs/roadmap/proposals/1334-F-1255.json`, once the edit is made. No follow-up.

> ADR 1334, 2026-12-22, done: [transient] of the solid case runs with rigid sets, by set or by element_set, from rest and from a mode, instead of the refusal of the start vector's length; from a mode the start includes the motion of the reference points. A bar with a rigid region follows ADR 0866's T1 to T4 within their limits (amplitude 6.4e-15 of 1e-9, energy 1.5e-14 of 1e-10, period error 2.6e-3 of 0.05, order 1.997) and the exact step solution to 7.3e-14; from rest under a load 2.0e-14 (1e-9). Cases without a rigid set keep their bits. One existing test asserted the refusal (solid_case_rigid_region_f1121.rs, b1_modes_and_motion_corrected_3); its edit needs the maintainer's approval before the merge.

## Addendum 2 (2026-12-23): the edit is made, the item is done

Approved: the maintainer's answer of 2026-12-23, item 10 (as the lead's list of that day records it). `b1_modes_and_motion_corrected_3` compares the files, with the text of
addendum 1, and the branch is merged (0219957f3). The first commit of the edit, c729f1bab, changed by mistake the
ignored record `..._corrected_2` in place of the named test; d980f9dc7 restores that record byte for byte and makes the edit where it belongs.
The file passes, 8 of 8 that are not ignored; the row "B1 transient" reads "report.json 459 bytes, result.vtu 5397 bytes equal: true".

**Decision by the rule: done.** The status in `docs/roadmap/proposals/1334-F-1255.json` holds.
