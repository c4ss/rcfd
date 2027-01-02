# ADR 1886: F-1830 registration: the gradient over point neighbours for gases of variable density

- Status: registered 2027-01-02, before the code and before any run of it
- Item: F-1830
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Brief: `docs/adr/briefs/f1830-point-gradient-gas.md` ([the brief](briefs/f1830-point-gradient-gas.md))
- Branch `f1830-point-gradient-gas`

Size (agent): medium; one place in the gas solver for each gradient, one for the velocity, two checks of the case, tests

## The gap

A user checked a mesh of tetrahedra at constant density with `linear_upwind`, its limiter, `linear_upwind_gradient = "point_neighbours"` ([ADR 1670](1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md)) and `velocity_correction = "face_flux"` ([ADR 0084](0084-wave37a-sheared-mesh-simplec-linearisation.md)). For a gas of variable density both keys are refused, so the checked set-up cannot be taken over. No new key and no changed default.

## Part 1: `point_neighbours`

One key means one scheme. Every value that the gas solver carries to a face with `linear_upwind` takes the gradient over the point neighbours: the velocity, the energy (total enthalpy or temperature), the density at the faces, and k and omega with `turbulence.convection = "linear_upwind"`. As at constant density, the diffusion, the pressure gradient, the sources of the model and the slopes for the wall heat keep their gradient, and the limiter keeps its bounds and only takes the other gradient.

| Case | Answer |
|---|---|
| ideal gas and real gas, `compressible` and `low_mach`, `simple`, `simplec`, `pimple` | served |
| `solver.convection = "upwind"` and `fluid.density_scheme = "linear_upwind"` (its default) | served: the density takes it |
| no scheme of the case is `linear_upwind` | refused, as before |
| moving mesh, list of meshes | served; the fit is formed again from the moved or new cells; a mesh without the fit is an error |
| periodic sides, turned ones too, sectors, scalars and species | refused by the gas solver itself, as before |
| `solver.algorithm = "compressible"`, VOF, overset, solids | refused, as before |

SV320 speaks for gases as well.

## Part 2: `face_flux`

`u = HbyA - rAtU grad(p_old) + (1/V) sum_f (x_f - x_c) dq_f`, where `dq_f` is the change of the volume flux by the pressure change of this pass, without the part by the change of density. In a settled state `dq_f = 0`, and the velocity is that of `gradient`. Served: steady `simple` and `simplec`. Refused with a message: runs in time, and gravity, with which the gas solver already forms the velocity from the faces in another way.

## Rows

| Row | Measured | Limit | Kind |
|---|---|---|---|
| G1 | a linear density, velocity and temperature on tetrahedra: the slope, and the density at the inner faces | 1e-10 of the size | acceptance |
| G2 | with one scheme at a time on `linear_upwind` (velocity, energy, density, k and omega): the key changes the result | above 1e-7 of the size, each | acceptance |
| G3 | gas of almost one temperature and low Mach number against constant density, same mesh of tetrahedra, both settled, both with the key: distance of the velocities | 1e-3 of the largest speed, and a tenth of what the key changes at constant density | acceptance |
| G4 | the key left out against `face_neighbours`; a mesh without the fit | same bits | acceptance |
| G5 | a run stopped, written and read again against one without the stop, with the key | the same difference as without the key allows: same bits if the run without the key has them, else 1e-9 | acceptance |
| G6 | moving mesh: uniform gas stays uniform; the fit equals one formed from the moved mesh | 1e-9; 1e-10 | acceptance |
| G7 | SV320 for a gas on tetrahedra; the refusals above | as written | acceptance |
| G8 | a small gas flow on tetrahedra with the limiter and both keys settles | residuals below 1e-6 | acceptance |
| F1 | `face_flux` against `gradient`, both settled, on a mesh where both settle | 1e-6 of the largest speed, pressure and temperature range | acceptance |
| F2 | sheared channel, `simplec`, `alpha_p = 1`: an angle at which `gradient` runs away and `face_flux` settles | as at constant density, looked for at 60 and 70 degrees | acceptance |
| F3 | `face_flux` in time and with gravity | located errors | acceptance |

Planted faults: the old gradient put back at the velocity, at the energy, at the density and at k and omega, each found by G2; `dq_f` with the wrong sign, found by F1 or F2.

G8 and F2 may be tried on a small case of one's own before the hosted run; the limits stay. Only hosted runs count.

Not covered: that a user's large case settles. The key takes one cause away (ADR 1670), not every cause. The set-up rule SV306 for steep faces stays with constant density, where it was fitted.

## Recommendations

Put to the lead.
