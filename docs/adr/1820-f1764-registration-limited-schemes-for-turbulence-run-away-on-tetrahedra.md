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

## Amendment 1, 2027-01-01: part B, the cure, before its code

On an internal face whose upwind cell has fewer than six faces (tetrahedra, pyramids, prisms), with a limited scheme for `k`, `omega`, `epsilon` or `nuTilda`:

- **B1.** The value further upstream is kept between the lowest and the highest value that flows into the upwind cell, through its internal faces and its boundary. Where nothing flows in, it is the cell's own value. So in a cell below or above all that flows in, the ratio of slopes is not positive and the limiter is zero.
- **B2.** The face value never passes the downwind cell: the limiter times the weight of that cell is at most 1.
- **B3.** The face value is written as `kappa` times the value of the upwind cell, `kappa >= 0`, and goes into the matrix instead of the right-hand side. Every coefficient beside the diagonal is then zero or negative and every column sums to the flow through the boundary, so the convection of a positive field stays positive in every iteration, not at the end only. At a settled state both forms are the same equation.
- **B4.** Cells of six faces and more keep the code path they have, so bricks keep their bits. Also unchanged: momentum and every other equation, periodic faces, the schemes without a limiter, the Reynolds stresses (they can be negative), `periodic_scheme = "internal"` and the sliding annulus.
- No key. On such meshes the limited schemes ran away within a few iterations wherever they were tried, so no good result is known that would move. Existing tests and goldens that use them there are listed from the runs, not edited.

| Row | Check | Limit | Estimate | Kind |
|---|---|---|---|---|
| B-1 | the uniform stream and the plates, `tvd_van_leer`, `tvd_minmod`, `tvd_superbee`: 300 iterations without a runaway, lowest omega | above 1e-6 | 1 | no runaway |
| B-2 | uniform stream: omega against `w0 / (1 + beta w0 x)`, `beta` 0.0828, in the cells further than 0.3 from the wall; largest relative error with `tvd_van_leer` against that with `upwind` | smaller | half | accuracy |
| B-3 | the assembled matrix on the free mesh for a random positive field and a flux without sources: entries beside the diagonal, column sums | at most 0; the boundary flow to 1e-12 | round-off | code verification |
| B-4 | the same: its residual for that field against the deferred form with the same face values | 1e-12 | round-off | code verification |
| B-5 | bricks, graded and not: every number of the matrix equal to that of `convection` | bit for bit | equal | no regression |
| B-6 | `baseline_hashes`, tests of the four models and of the schemes | unedited, green | green | no regression |

**Planted faults:** B1 left out (B-1 or B-2 must fail; which one is not known), and the cure for cells of every shape (B-5 must fail).

**Rows A-3 and A-1 after the cure:** A-3 uses `central` instead of `tvd_van_leer`, which B does not change, so that the test of part A stays true after part B. SV309 keeps sending meshes from a file to `upwind`. The texts that say the limited schemes run away on tetrahedra are changed with part B.

**Beyond the rows:** the two bends with layers of run 53064297505 are repeated. They are reported, not judged.

**Not claimed:** accuracy on meshes with layers, or that no other source of a runaway is left.

## Amendment 2, 2027-01-01: part B behind a key, before its code

Nothing of part B has been compiled or run yet. Meshes of prisms and wedges run today with the limited schemes, and a result without a new setting keeps its bits until the maintainer decides otherwise. So "No key" of amendment 1 is withdrawn:

- **B5.** `turbulence.limited_upstream = "gradient"` (default, as today) or `"bounded"` (B1 to B4). Neither the hash of a case nor a written case changes while it is at its default.
- **B6.** `"bounded"` is refused where nothing would read it: with a `turbulence.convection` that has no limiter, and with a model other than `k_epsilon`, `k_omega_sst`, `k_omega_wilcox` and `spalart_allmaras`.
- **B7.** With `"bounded"` the message of a runaway no longer sends the user to `upwind` because of tetrahedra. SV309 stays as in part A until the rows below are known.
- With the key off nothing changes, so row A-3 keeps `tvd_van_leer`. What amendment 1 says about `central` there is withdrawn.

Rows B-1 to B-4 set the key. New rows:

| Row | Check | Limit | Kind |
|---|---|---|---|
| B-7 | the uniform stream with `tvd_van_leer` and without the key: runs away, as before | away in at most 20 iterations | the default is unchanged |
| B-8 | B6: each refusal is an error at the key; with a limited scheme and each of the four models the case is accepted | all | behaviour |

**Reported, not judged**, after the rows:

- the two bends with layers and free tetrahedra, `tvd_van_leer` with the key, against bricks with `tvd_van_leer`;
- the held log layer of ADR 1816 on its free mesh, `tvd_van_leer` with this key, with and without the key of F-1760;
- for the question whether `"bounded"` should become the default: the same build with the default turned over, on a branch for that run only. Which existing tests change, by how much on prisms and on the wedges at an axis, and whether a mesh of tetrahedra ever gives a result without the key.

## Results of part A, 2027-01-01

Hosted run 53080362740 on `f7a949dba` (Windows): clippy of `rcfd-fv` and `rcfd-api` with their tests is clean.

| Row | Result | Verdict |
|---|---|---|
| A-1 | four schemes, mesh from a file: fix `"upwind"`, the text names tetrahedra, the fix silences the rule | passed |
| A-2 | without a file: fix `"tvd_van_leer"` as before | passed |
| A-3 | omega ran away at iteration 6, in cell 690; the message names tetrahedra and `upwind`; on bricks and with `upwind` it does not | passed |
| A-4 | `turbulence_range_f1340` 8 passed (1 ignored, as before), `runaway_advice_f1486` 4 passed, unedited | passed; `baseline_hashes` and the mutation patches run in the pull request |

The planted fault of part A had not run when this was written; it runs in the pull request too.

Part B was not in that request.

## Results of part B, first hosted run, 2027-01-01

Run 53082042286 (Windows) on the commit of amendment 2's code; clippy of `rcfd-fv`, `rcfd-turb` and `rcfd-api` is clean.

| Row | Result | Limit | Verdict |
|---|---|---|---|
| B-1 | six runs of 300 iterations, no runaway; lowest omega 3.68 (stream) and 3.71 (plates) | above 1e-6 | passed |
| B-2 | largest error 5.56e-2 with `tvd_van_leer`, 4.06e-2 with `upwind` | smaller | **missed** |
| B-3 | no positive entry beside the diagonal, columns 4.3e-16 | 1e-12 | passed |
| B-4 | 1.4e-16 | 1e-12 | passed |
| B-5 | bricks, graded and not | bit for bit | passed |
| B-7 | without the key away at iteration 6 | 20 | passed |
| B-8 | four models accepted; `rsm`, `upwind` and `linear_upwind` refused | all | passed |

B-6: `baseline_hashes`, `case_hashes_w48u`, the pages and defaults of the schema, `f286_default_bits`, `rules_w19c` and `turbulence_range_f1340` are green and unedited. The tests of the four models have not run yet.

**Planted faults:** both are caught. Without B1, B-2 and B-1 fail (omega at 1e-10 between the plates with `tvd_superbee`). With the cure on bricks, B-5 fails.

**The miss of B-2**, looked at by hand in the same cells. Error against the exact decay:

| `turbulence.convection` | largest | rms | mean over slices of 0.25 along the flow, worst |
|---|---|---|---|
| `upwind` | 0.0406 | 0.0092 | 0.0125 |
| `tvd_van_leer`, bounded | 0.0556 | 0.0080 | 0.0016 |
| `tvd_minmod`, bounded | 0.0538 | 0.0078 | 0.0028 |
| `tvd_superbee`, bounded | 0.0584 | 0.0098 | 0.0006 |
| `linear_upwind` | 0.0167 | 0.0017 | 0.0010 |

The smearing along the flow is eight times smaller than with `upwind`, but the scatter from cell to cell is not. The largest value sits in the same cell for all of them, and the row asked for the largest value. So the key takes the runaway away and removes the mean error; **in a single cell it is no more exact than `upwind`**, and far less than `linear_upwind` where that runs. The limit stays and the row is a miss.

The test of B-2 stays as an ignored one that names this miss.

## Prisms and the wedge at an axis, by hand, 2027-01-01

Reported, not judged. Own small cases with the program of run 53082042286, `k_omega_sst`, `simplec`, 3000 iterations; none met its tolerances. The key against the default:

| Case | Scheme | pressure at the inlet | eddy viscosity, largest change over its largest value |
|---|---|---|---|
| pipe as a wedge of 30 degrees, 60 x 16 cells, one layer of prisms at the axis | `tvd_van_leer` | below 0.001 % | 0.01 % |
| | `tvd_superbee` | below 0.001 % | below 0.01 % |
| half channel, every brick of 50 x 12 cut into two prisms | `tvd_van_leer` | +0.53 % | 17 % |
| | `tvd_superbee` | +0.72 % | 23 % |

A wedge of 5 degrees gave no comparison: it diverged with and without the key, and with `upwind` too. The pressure of the channel of prisms is 24 percent below that of bricks of the same size with every scheme, so these numbers do not show which of the two values is the better one.

## What follows, 2027-01-01

The key stays off by default. The run with the key as if it were the default is held back on the lead's word: so far there is no gain that would speak for it. `linear_upwind` had about a fifth of the scatter in the uniform stream, but ran away at iteration 4 between the plates on the same mesh, so the page of the case schema gives both numbers and names `upwind` as the safe choice.

## The held log layer of ADR 1816, 2027-01-01

Reported, not judged. Run 53085042145 (Linux), a run-only build with the key of F-1760 (`turbulence.omega_face_value = "omega_times_distance"`) and this one. Row W1 of ADR 1816: `omega` over its exact value, in cells that touch the wall with an edge or a corner, and in those above up to 300 wall units. 1 is exact.

| `turbulence.convection` | F-1760 | free tetrahedra | bricks cut into tetrahedra |
|---|---|---|---|
| `upwind` | off | 1.89, 2.22 | 1.52, 1.60 |
| `linear_upwind` | off | 1.67, 1.75 | 1.36, 1.90 |
| `tvd_van_leer`, `gradient` | off | 1.35, 1.34 | 1.25, 1.41 |
| `tvd_van_leer`, `bounded` | off | 1.75, 1.99 | 1.39, 1.53 |
| `upwind` | on | 1.05, 1.06 | 1.09, 1.14 |
| `linear_upwind` | on | 1.06, 1.09 | 1.07, 1.09 |
| `tvd_van_leer`, `gradient` | on | 1.01, 1.02 | 1.05, 1.11 |
| `tvd_van_leer`, `bounded` | on | 1.04, 1.04 | 1.05, 1.11 (not settled in 3000 iterations) |

**Near a wall `bounded` loses most of what the limited scheme gains over `upwind`** unless the key of F-1760 is set; with it the two values are within 3 percent of each other. This layer is held, with speed and eddy viscosity given, and there `gradient` does not run away. One run with both keys did not settle to 1e-7.

## Part B on main, and B-6, 2027-01-01

[Run 53100366591](https://github.com/c4ss/rcfd/actions/runs/53100366591) (Windows): 78 test files, 269 tests passed, 0 failed, 156 ignored. In them are all test files of `rcfd-turb`, so the tests of the four models, `baseline_hashes`, the case hashes and the pages of the schema, all unedited. **B-6 passed.** Clippy of the whole workspace is clean in the same run. B-2 stays the one miss.

After that run only changelog lines, this record and the proposal were changed, and `main` was merged.

## The bends of ADR 1803 with a limited scheme for the turbulence, 2027-01-01

Reported, not judged. [Run 53085042145](https://github.com/c4ss/rcfd/actions/runs/53085042145) (Linux): square bend of 90 degrees, Re 1e5, 22 layers on the walls, 20 cells, half model, `k_omega_sst`. Bricks, and tetrahedra with layers of prisms; the tetrahedra with `"bounded"`. Loss coefficient, beside the rows with `upwind` from ADR 1803:

| Radius | Scheme | bricks | tetrahedra | distance |
|---|---|---|---|---|
| 1.0 | `upwind` | 0.4192 | 0.4229 | +0.9 percent |
| 1.0 | `tvd_van_leer` | 0.3847 | 0.3958 | +2.9 percent |
| 1.2 | `upwind` | 0.2891 | 0.2905 | +0.5 percent |
| 1.2 | `tvd_van_leer` | 0.2673 | 0.2736 | +2.4 percent |
| step | `upwind` | 0.130 | 0.132 | +1.7 percent |
| step | `tvd_van_leer` | 0.117 | 0.122 | +4 percent |

Without the key both tetrahedra rows ran away at iteration 5 from a cold start; with it they ran to 4000 iterations, the loss steady in five digits, the residual of the eddy viscosity still at 2e-2 to 3e-2. The limited scheme lowers the loss by 8 percent on bricks and 6 percent on tetrahedra, and the two meshes agree less well than with `upwind`. There is no measured loss here, so this does not say which scheme is nearer to the truth.
