# ADR 1820: F-1764 registration: limited schemes for turbulence run away on tetrahedra

- Status: accepted
- Date: 2027-01-01
- Item: F-1764

## What was seen

`turbulence.convection = "tvd_van_leer"` with `k_omega_sst` runs away within 3 to 7 iterations on tetrahedra: two bends with layers of prisms, and four small cases on a free mesh of tetrahedra (2 x 1 x 0.5, 8 cells to a unit). The rule SV309 tells users of `linear_upwind` to take that scheme.

Runs by hand on the free mesh, `uniform stream` (speed 1 everywhere, wall moves along) and `plates` (inlet to outlet), 300 iterations at most:

| `turbulence.convection` | uniform stream | plates |
|---|---|---|
| `upwind` | runs | runs |
| `linear_upwind` | runs | away at 4 |
| `tvd_van_leer` | away at 6 | away at 3 |
| `tvd_minmod`, `bounded_central` | away at 6 | away at 5 |
| `tvd_superbee` | away at 5 | away at 3 |
| `central` | away at 5 | away at 3 |

The key of F-1760 changes the iteration by at most one.

## The cause

**It is not a face value outside its two cells.** `tvd_minmod` keeps the face value between the two cells, and runs away too. **It is not the slanted part of the diffusion**, which a scheme with a gradient brings along: `central` has no gradient and runs away too.

**It is the ratio of slopes.** The limiter needs the value one cell further upstream. On bricks that is the cell behind. On tetrahedra there is none, and `convection.rs` takes `phi_d - 2 grad(phi_u) . d` for it, with the gradient of the upwind cell `u` and the downwind cell `d`. The gradient contains `d` itself, so the value can lie below everything that flows into `u`.

Uniform stream, `tvd_minmod`, omega in cell 690. Three neighbours flow in, one (579) takes the outflow:

| iteration | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|
| cell 690 | 389 | 130 | 30.9 | 1e-10 | 3.9e8 |
| lowest neighbour that flows in | 405 | 170 | 92 | 61 | |
| cell 579, downstream | 584 | 300 | 167 | 94 | |
| the same cell with `upwind` | 404 | 171 | 94 | 62 | 45 |

The cell lies below all its neighbours, so a limiter must give zero there. It does not, so more omega is carried out than comes in, and the cell sinks to the floor of 1e-10. In the next iteration the cross-diffusion source, divided by omega, throws it to 4e8. That last step is the one of ADR 1415.

`linear_upwind` and `central` have no limiter at all; they run away by the same sinking.

## Part A: the rule and the message, first

- **A1.** SV309 says that the limited schemes ran away on tetrahedra, and to use `upwind` there.
- **A2.** Its fix is `"upwind"` when the mesh comes from a file, since the rule sees the case only and not the cells. For the other sources it stays `"tvd_van_leer"`.
- **A3.** The message of a run that ran away says the same when the mesh has tetrahedra, with every scheme but `upwind`.
- **A4.** `case-schema.md` and `run-control.md` say it where they name `tvd_van_leer`.

| Row | Check | Limit | Kind |
|---|---|---|---|
| A-1 | `k_omega_sst` with each of the four schemes and a mesh from a file: fix `"upwind"`, text names tetrahedra; the fix silences the rule | all | behaviour |
| A-2 | the same without a file: fix `"tvd_van_leer"` as before | all | behaviour |
| A-3 | the uniform stream with `tvd_van_leer` on the free mesh: runs away in at most 20 iterations, and the message names tetrahedra and `upwind`; on bricks a runaway message does not name them | all | behaviour |
| A-4 | `turbulence_range_f1340`, `runaway_advice_f1486`, their patches, `baseline_hashes` | unedited, green | no regression |

**Planted fault:** the fix is `"tvd_van_leer"` for every source. A-1 must fail.

Row A-3 shows the fault and not a cure. When part B cures it, the row changes with its own amendment.

## Part B: the cure

Registered in an amendment before its code. Condition of the lead: the cause is clear and bricks keep their bits; otherwise a warning on meshes with tetrahedra.

## Results of part A, 2027-01-01

Hosted run 53080362740 on `f7a949dba` (Windows): clippy of `rcfd-fv` and `rcfd-api` with their tests is clean.

| Row | Result | Verdict |
|---|---|---|
| A-1 | four schemes, mesh from a file: fix `"upwind"`, the text names tetrahedra, the fix silences the rule | passed |
| A-2 | without a file: fix `"tvd_van_leer"` as before | passed |
| A-3 | omega ran away at iteration 6, in cell 690; the message names tetrahedra and `upwind`; on bricks and with `upwind` it does not | passed |
| A-4 | `turbulence_range_f1340` 8 passed (1 ignored, as before), `runaway_advice_f1486` 4 passed, unedited | passed; `baseline_hashes` and the mutation patches run in the pull request |

The planted fault of part A had not run when this was written; it runs in the pull request too.

Part B is not in this request.
