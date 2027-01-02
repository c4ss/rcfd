# Case schema: sections and keys of the case file

This page is the reference for the case file: every section and key, with its default, its allowed values, the combinations that
are refused and what is not delivered. It is for people who write or edit a case and need to know what a key does or why it was
rejected. Sections follow the order of the list below; to find one key, search the page for its dotted path. For a first case
step by step, follow the [command-line quick start](tutorials/quick-start-cli.md); to start from a ready-made case, pick one in the
[example gallery](tutorials/gallery.md); for running, restarting and exit codes, see [run control](run-control.md). The
[glossary](glossary.md) explains the project terms ADR, F-xxx, wave and bit-identical.

On this page:

- Turbulence: models, coefficients, live switching, turbulence boundary keys, outputs and reports
- Mesh generators and boundary-layer inflation
- Compressible density-based solver
- Variable-density solver: ideal gas and real gas
- Other solver and physics settings
- Schemes, wall motion, solution limits
- Tables and profile inputs
- Statistics and output policy
- SIMPLEC non-orthogonal compensation
- Adaptive time stepping
- Rheology viscosity laws
- Block-coupled solver
- Scalars, species and properties, with the material library
- Momentum sources
- Finite-rate and turbulent combustion chemistry
- Lumped zone components
- Grey radiation
- User functions
- Caveats
- Registers and initial patches
- Initialisation methods, zone sources, user transport equations
- Decomposition and postprocessing, with the partition, sample and inflate commands
- Boundary-condition catalogue
- Reactor cases and FW-H surface files
- Conjugate heat transfer: solids, thermal interfaces, electric conduction, phase change, frozen flow, convection boundaries
- Particles
- Mixing plane
- Restart, chain, setup rules
- Study
- Dynamic mesh
- Regions
- Linear solver
- Viscoelastic models and structural load export
- Multiphase, then its mass transfer, waves and reference point, then mixture and cavitation
- Divergence guards of the transient and the steady solvers
- Pressure-lag check of PIMPLE
- Least-squares velocity gradient on periodic faces, and momentum convection on high-aspect wall cells
- Limited linear-upwind extrapolation
- Design-loop files (not part of the case schema)
- Labels, help and the advanced flag (`rcfd schema --ui`)

The case file (TOML or JSON) is a settings tree. `rcfd schema` prints its JSON Schema, the
service returns it from `settings.schema`, and the Studio's case editor and the assistant tools
read the same tree, so every key below is available everywhere. Validation errors from
`rcfd validate` and `Case::parse_toml` name the offending key and, for TOML, its line:

    case.toml: compressible.rk_order (line 22): forward Euler (rk_order 1) is unstable with a limited reconstruction ...

For diagnostics found only while the simulation is built (for example a pinned pressure cell outside the mesh),
`rcfd validate` finds the location in the file text afterwards.

Example cases (all run in seconds to a minute in a debug build):

| File | What it shows |
| --- | --- |
| `cases/channel/kepsilon_channel.toml` | periodic Re_tau 395 channel, standard k-epsilon, y+ report, y+-plateau stop |
| `cases/channel/kepsilon_inlet.toml` | developing channel, RNG k-epsilon, inlet intensity + length scale |
| `cases/channel/sst_channel.toml` | wall-resolved Re_tau 395 channel, k-omega SST, y+ = 1 from `mesh.target_y_plus` with 16 inflation layers |
| `cases/sod/sod.toml` | Sod shock tube, HLLC + van Leer + SSP-RK3 |
| `cases/wedge/wedge.toml` | Mach 2 flow over a 10 degree ramp |

## `turbulence`

| Key | Default | Meaning |
| --- | --- | --- |
| `model` | `laminar` | `laminar`, `k_epsilon`, `k_omega_sst` (Menter 2003), `spalart_allmaras` (SA-noft2) or `plugin` (see below) |
| `variant` | `standard` | `standard`, `rng`, `realizable` (k-epsilon only; rejected for SST) |
| `wall_treatment` | `smooth` | k-epsilon wall cells: `smooth` (compound viscous/log epsilon and blended production, no switch), `hysteresis` (+-10 percent dead band on the y* = 11.225 switch) or `switch` (original hard switch; its nu_t never settles, see docs/bfs-convergence-findings.md) |
| `wall_function` | `standard` | k-epsilon wall treatment: `standard` (log-law wall functions), `scalable` (y* limited below the viscous/log intersection), `enhanced` (two-layer near-wall scales plus Kader's blended law, wall-resolved meshes) or `non_equilibrium` (`standard` with the pressure gradient along the wall in the wall shear and the production; steady algorithms, smooth walls; ADR 1481); k_epsilon only. The y+ range of each is in the table below |
| `wall_epsilon_rows` | `penalty` | how the epsilon of the wall cells is imposed: `penalty` (a diagonal 1e8 times larger, every earlier result) or `exact` (the imposed value alone). `enhanced` needs `exact` to converge on a wall-resolved mesh (ADR 1481); k_epsilon only |
| `roughness_height`, `roughness_constant` | 0, 0 | sand-grain roughness k_s (0: smooth) and constant C_s (0: Nikuradse value derived from `kappa`, `e_wall`); k_epsilon (standard or scalable) and k_omega_sst (`wall_omega = automatic`) |
| `wall_omega` | `automatic` | k_omega_sst: `automatic` or `low_re` (k = 0 on the wall, wall-resolved) |
| `corner_wall` | `first` | which wall counts when two are equally near a cell: `first` or `faster`, see [below](#two-walls-equally-near-a-cell-turbulencecorner_wall-f-1754-adr-1810) |
| `wall_omega_production` | `limited` | k_omega_sst with `wall_omega = automatic`, wall cells with y+ up to 5: `limited` (every earlier result) divides the production of the law of the wall by the eddy viscosity of the cell; when k vanishes there, omega can run away (ADR 1614). `bounded` keeps the production of omega at or below `gamma S^2`, `S` being the gradient of that law (ADR 1616). **It does not cure every finer mesh**: with `bdf2` omega can also fall below zero away from the wall and run away from there; in the sliding cases of ADR 1616 seven of sixteen refined runs still did with the key, six of them at an unrefined time step; `time_fallback` is for that. Opt-in; not with `low_re` |
| `wall_omega_rows` | `penalty` | k_omega_sst with `wall_omega = automatic`: how the omega of the wall cells above y+ 5 is imposed: `penalty` (a diagonal 1e8 times larger, every earlier result; while the wall values move, the linear solve can stop before the other cells are solved) or `exact` (the imposed value alone). Where a run comes to rest both give the same. **Choose `exact`** when a steady run with wall functions stands still above its residual targets: in a bend of bricks that never came to rest the loss was 0.3 % too high with `penalty`, and the velocity residual fell below 1e-4 after 166 iterations in place of 2849. It does not make such a run settle, and it does nothing where all wall cells lie below y+ 5, see [ADR 1850](adr/1850-f1794-registration-the-omega-solve-stops-before-the-interior-is-solved.md) |
| `time_fallback` | `none` | k_omega_sst with `solver.time_scheme = "bdf2"`: `none` (every earlier result) takes `bdf2` in every cell. Where k or omega fell to less than a quarter in one step, the two old values then sum below zero; the result can be negative, is cut to a tiny value, and omega can run away from there. `euler` takes the implicit Euler step in such a cell, for k and for omega each by its own old values, and `bdf2` in all others (ADR 1619). In the sliding cases of ADR 1616 all sixteen refined runs stayed in range with it and `wall_omega_production = "bounded"`. A cell that takes the Euler step is first order in time for that step; the run gives one warning (`time_fallback`) at the first step with such cells, with their number. Opt-in |
| `sst_variant` | `sst` | k_omega_sst: `sst` (Menter 2003) or `bsl` (baseline) |
| `kappa`, `e_wall` | 0.41, 9.8 | log-law constants |
| `convection` | `upwind` | scheme for k and epsilon transport |
| `relax`, `relax_nut` | 0.7, 0.5 | under-relaxation of k/epsilon and of the eddy viscosity |
| `k_initial`, `epsilon_initial` | 0 | initial values; both must be set together, or leave both 0 to derive them |
| `omega_initial` | 0 | k-omega SST only, replaces `epsilon_initial` (`k_initial` and `omega_initial` together, or both 0 to derive them) |
| `initial_intensity`, `initial_viscosity_ratio` | 0.05, 10 | used to derive the initial k, epsilon from the initial velocity when the two above are 0 |

First-cell y+ at which each `wall_function` was within 5 percent of the Prandtl-Schlichting friction of a smooth flat plate
(plate average over Re 5e6 and 1e7, standard variant; ADR 1481). Nothing between or beyond these values was checked.

| `wall_function` | y+ | Conditions |
| --- | --- | --- |
| `standard` | about 30 | -4.0 percent. The wall cells must have y* = C_mu^(1/4) sqrt(k) y / nu above 11.5 from the leading edge on; with a free stream too weak for that (1 percent intensity on the test plate) the first cells run laminar and the average is 6.2 percent low |
| `scalable` | about 1 and about 30 | -4.6 and -4.0 percent |
| `enhanced` | about 1 | -1.1 percent, with `wall_epsilon_rows = "exact"`; at y+ 30 it is not validated |
| `non_equilibrium` | about 30 | -4.2 percent, the same condition as `standard`; its effect in a pressure gradient is not validated against a measured flow |

On a fully rough plate `standard` with `roughness_height` was within 6.4 percent of the fully rough friction law (first cell centre
at two roughness heights).

`k_epsilon` runs with the steady algorithms (`simple`, `simplec`) and with `pimple` (below), needs at least one wall
patch, a positive `physics.nu`, and cannot be combined with `energy.enabled`. Walls must be at
rest (moving walls are rejected). The momentum equation uses the solved-H operator
(`solver.h_operator = from_solution`) automatically unless you choose otherwise.

Transient runs (ADR 0210): with `solver.algorithm = "pimple"` on a static mesh, k and epsilon get the time derivative of
`solver.time_scheme` (`euler`, `bdf2`, `bdf2_bounded`) and one sweep at the start of every outer iteration, whose eddy
viscosity the momentum equation of that outer iteration uses, as for `k_omega_sst` (ADR 0199). Every variant, wall function
and wall treatment is accepted. `turbulence.relax` and `relax_nut` are not used there (the time derivative takes their
place). With `n_outer = 1` the sweep sees only the old time level. `piso`, a dynamic mesh, `solver.error_tolerance` and the
fractional step are located errors.

### `k_omega_sst`

Menter's 2003 k-omega SST ("Ten years of industrial experience with the SST turbulence model",
Menter, Kuntz and Langtry, Turbulence, Heat and Mass Transfer 4, 2003), in the form of the NASA
Turbulence Modeling Resource (TMR) page. The constants and blending functions were checked against it, see
docs/reference-data.md.

Restrictions: the same as `k_epsilon` (a wall patch, no energy; the steady algorithms and `pimple`, below), except that a
fixed wall may move. The wall law uses the cell velocity relative to the wall velocity (ADR 0075), so the stationary casing
of a rotor solved in the rotating frame is allowed. `turbulence = "wall"` must then be set on that patch, because the
automatic role calls a moving fixed-velocity patch an inlet.

Transient runs (ADR 0199): with `solver.algorithm = "pimple"` on a static mesh, k and omega get the time derivative of
`solver.time_scheme` (`euler`, `bdf2`, `bdf2_bounded`) and one sweep at the start of every outer iteration, whose eddy
viscosity the momentum equation of that outer iteration uses. `turbulence.relax` and `relax_nut` are not used there (the time
derivative takes their place). With `n_outer = 1` the sweep sees only the old time level. `piso`, a dynamic mesh,
`solver.error_tolerance` and the fractional step are located errors.

Periodic seams (ADR 0205): by default each face of a periodic (cyclic) pair takes the diffusivity of its own owner cell, so
where the eddy viscosity differs across the seam the diffusive fluxes of k, omega and momentum through the two faces do not
cancel. `turbulence.periodic_seam.diffusivity = "pair"` (an optional table `[turbulence.periodic_seam]`) gives both faces of
every pair one value, `nu + w a_P + (1 - w) a_Q` with `w = dn_g / (dn_f + dn_g)` (the interpolation of an internal face across
the seam), in the momentum face viscosity and in the k and omega diffusivities, on the steady algorithms and on `pimple`, for
translational and rotational seams. A pair that touches a laminar region takes the molecular viscosity on both faces, and the
scalars with a Schmidt number follow the momentum face viscosity. `"owner"` is the default and keeps every earlier result. `pair`
has no effect on a mesh without periodic patches.

The same key applies to the other models (ADR 0212): each diffusivity takes on both faces of a pair the formula of the model's
internal faces with the pair's weight. k-epsilon: the momentum face viscosity and the face eddy viscosity of its k and epsilon
diffusivities. Spalart-Allmaras: the momentum face viscosity and the `nuTilda` diffusivity (which already takes one value per pair
by default, the value at the periodic face; `pair` gives it the internal-face rule, which differs where `nuTilda < 0`). `rsm`: the
momentum face viscosity, the viscosity of its explicit momentum source, and the stress and epsilon diffusivities, with the normal
stress of each owner on its own face. `smagorinsky`, `wale`, `mixing_length`: the momentum face viscosity. A laminar run with a
`rheology` law: the law's face viscosity, `(w mu_P + (1 - w) mu_Q) / rho` before its relaxation. `pair` is a located error with a
laminar run without a viscosity law and with a `plugin` model.

ADR 0227 adds the other laminar face viscosities. A temperature-dependent `properties.viscosity` law takes
`mu(w T_P + (1 - w) T_Q) / rho` on both faces of a pair; by default each face already takes the law at its periodic face
temperature, the same value up to rounding, so `pair` changes its last bits on graded seams only. A user-function viscosity
(`udf.<name>.viscosity`) takes on both faces the module's value at the centre of the pair's face of lower index, with the
temperature and speed interpolated across the seam, and the module is called once per pair; a periodic case needs a function that
is periodic in position. `pair` on a laminar run is accepted with any of the three laws (`rheology`, `properties.viscosity`, a
user-function viscosity) and a located error without one. On `pimple`, k-epsilon and Spalart-Allmaras use the paired values in
the sweep of every outer iteration.

Wall treatment: automatic.

- A Spalding (1961) law of the wall gives the wall shear for any first-cell y+. `kappa` and `e_wall` define this law.
- `omega` on the wall faces is `10 * 6 nu / (beta1 y^2)` (y = first cell-centre distance, the TMR recommendation).
- For y+ > 5, the cell omega follows the blend of the viscous and the log-layer value.

Wall-resolved meshes (y+ about 1) and wall-function-like meshes (y+ 30 to 300) both work. The least accurate range is y+
between about 3 and 20, and `validate_case` of the assistant warns with a y+ estimate.

Convection of k and omega uses `turbulence.convection`. `upwind` is the default. `tvd_van_leer` is of higher order and has a
limiter. `linear_upwind`, `quick`, `central` and `blended` have none, and omega can run away with them (rule SV309 below).
**On a mesh with tetrahedra keep `upwind`:** there `tvd_van_leer` and the other limited schemes ran away within 3 to 7 iterations
([ADR 1820](adr/1820-f1764-registration-limited-schemes-for-turbulence-run-away-on-tetrahedra.md)).
Such a run ends at once with exit code 6, for every model with transport equations
([what counts, and how to switch it off](run-control.md#a-run-whose-turbulence-quantities-ran-away-adr-1415)).

Boundary values: `turbulence_spec = values` takes `k_value` and `omega_value`; the other inlet specifications derive
`omega = epsilon/(beta* k)`.

Outputs add the field `omega`.

### Temperature in a run with `k_omega_sst` (F-1796, ADR 1852)

A steady run of constant density (`simple` or `simplec`) carries a temperature with the turbulent flow:

```toml
[energy]
enabled = true
buoyancy = false                      # must be written: the temperature does not act on a turbulent flow
film_reference_temperature = 300.0    # optional: gives the field film_coefficient

[fluid]
prandtl_turbulent = 0.9               # the default

[boundaries.wall]
velocity = "fixed"
temperature = "fixed"                 # or "heat_flux" with heat_flux_value
temperature_value = 350.0

[reports.heat_of_the_hot_end]
type = "heat_flow"
patch = "wall"

[reports.heat_of_the_hot_end.region]
shape = "box"
box_min = [0.0, -1.0, -1.0]
box_max = [0.1, 1.0, 1.0]
```

- This section is about a fluid of constant density. A gas with `fluid.density = "ideal_gas"` has its own solver with the same law of the
  wall and the same key `prandtl_turbulent` (F-1503); `wall_heat_flux`, `film_coefficient` and a `heat_flow` over a region are not there yet.
- In the flow the heat diffuses with `physics.conductivity / (rho cp) + nu_t / prandtl_turbulent`.
- The equation is solved without the mass error of the flow: a flow that is not settled yet does not heat or cool the fluid, and a
  uniform temperature stays uniform. The price is that the heat balance over the domain closes to the mass error only. The monitor
  `mass_error_heat` (W) is the heat that is missing in it, counted from the mean temperature; compare it with the heat of the walls.
- At a wall the heat flux is that of the law of the wall for heat of [ADR 1646](adr/1646-f1503-registration-sst-in-the-variable-density-solver.md).
  It follows the y+ of the cell, as the friction does: conduction at y+ 1, a wall function at y+ 30. With `turbulence.wall_omega = "low_re"`
  there is conduction only, so the wall has to be resolved.
- **What to expect.** Measured in straight pipes against the correlation of Gnielinski, which is good to about 10 % itself, at a Prandtl
  number near 0.7:
  - Bricks with a wall function (y+ about 30): 1 to 10 % high. Bricks with fine layers from y+ 1: 4 % low far down the pipe, 11 to 13 % low
    at 17 diameters.
  - Tetrahedra in the core with a wall function and `linear_upwind`: 8 % low with four prism layers, 4 % low with seven.
  - **Tetrahedra in the core with fine prism layers from y+ 1: up to a quarter too low**, and the friction 8 % low. The heat balance closes
    all the same, so nothing in the run shows it. In a developed pipe at a Reynolds number of 50 000 the friction was about 9 % and the
    heat about 15 % lower than on bricks with the same layers: k and the eddy viscosity drop in the first tetrahedra above the layers. The
    likely cause, not proven, is false transport of k there; second order for k and omega (`turbulence.convection = "tvd_van_leer"`) takes back
    only a part (F-1808).
  - On bricks too, a first cell with its centre at y+ 1 gave about 7 % too little friction and 4 % too little heat. Finer cells
    at the wall should help, which has not been measured with this program yet.

  Until then use bricks where the value itself matters. On tetrahedra with fine layers read only the ratio of two places, and only where
  both have the same kind of mesh. Flow that separates or turns sharply was not tried.
- A wall with `heat_flux` gets this flux, whatever its y+.
- `solver.convection` is that of the flow. With `"linear_upwind"` the temperature can go beyond the temperatures of the boundaries where it
  changes fast. `solver.linear_upwind_limiter = "barth_jespersen"` limits it together with the flow.
- **`wall_heat_flux`** [W/m2] is the conducted heat through the wall, positive out of the fluid like the report `heat_flow`.
  **`film_coefficient`** [W/(m2 K)] is `wall_heat_flux / (T_ref - T_wall)` with `T_ref = energy.film_reference_temperature`, and 0 where the
  two temperatures are equal. Both are in `solution.vtu` in the cells at the walls (0 elsewhere), face by face in `wall_<patch>.vtp` with
  `postprocessing.derived`, and a `field` of the area reports. Laminar runs of constant density have them too; their `solution.vtu` gets
  them when the reference temperature is set.
- On very slanted cells (about 80 degrees between the normal of a face and the line between its cells) the temperature can grow from iteration
  to iteration. Such a run ends with a message that names the place. **Set `solver.velocity_correction = "face_flux"` on such layers**: with the
  default the flow itself diverges there, with or without temperature. Two cases with faces of 80 and 82 degrees failed with the default and
  settled with `"face_flux"`. On tetrahedra with `linear_upwind` set `solver.linear_upwind_gradient = "point_neighbours"` as well
  ([ADR 1670](adr/1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md)). A lower `energy.relax` can help too.
- A restart file holds the temperature. A file of the same flow without temperature can start a run that has it: the flow is then settled
  from the first iteration on, and the temperature starts from its initial value, which the run says in a warning.

**Developed flow on a short piece of a pipe.** The ends can be a [periodic pair](#periodic-pairs-of-a-mesh-file-meshperiodic_pairsname-f-1029-adr-1021):
a body force drives the flow, and a heat source that follows the speed stands for the heat which the fluid would carry along a long pipe. The
profile here is an estimate of that speed. For a pipe of radius 0.5 m along x, with the mesh 1 m long:

```toml
[mesh.periodic_pairs.ends]
a = "inlet"
b = "outlet"
type = "translational"
offset = [1.0, 0.0, 0.0]

[physics]
body_force = [0.01, 0.0, 0.0]         # m/s2; balances the friction at the wall

[zone_sources.heating]
target = "temperature"
value_expression = "1000 [W/m^3] * (1 - sqrt(y^2 + z^2) / 0.5 [m])^(1/7)"

[boundaries.wall]
velocity = "fixed"
temperature = "fixed"                 # the heat has to leave somewhere
temperature_value = 300.0
```

When the run has settled, the wall gives off what the source puts in.

Refused at `turbulence.model`: other turbulence models, other algorithms, `energy.buoyancy = true`, `[solids]`,
`temperature = "convection"`, `solver.frozen_flow`, radiation, phase change, chemistry, `[properties]`, a conductivity from a user function, and
`turbulence.roughness_height`. Refused at the report: a `conductivity` of its own on `heat_flow`.

### `spalart_allmaras`

Spalart-Allmaras one-equation model, SA-noft2 form of the NASA Turbulence Modeling Resource page
(https://tmbwg.github.io/turbmodels/spalart.html, ADR 0014). The working variable is `nuTilda`, with `nut = nuTilda fv1`.
Coefficients: sigma 2/3, cb1 0.1355, cb2 0.622, kappa 0.41, cw2 0.3, cw3 2, cv1 7.1 (`cw1` derived).

Restrictions: the same as the other RANS models (a wall patch, no energy). With `sa.des = "off"` it runs with the steady
algorithms and with `pimple` (ADR 0210): on a static mesh, `nuTilda` gets the time derivative of `solver.time_scheme` and
one sweep at the start of every outer iteration, as for `k_epsilon` and `k_omega_sst`; `turbulence.relax` and `relax_nut`
are not used there, and `piso` is a located error. With `sa.des = "des"` or `"ddes"` it keeps the once-per-step
implicit-Euler update below.

Extra keys:

| Key | Default | Meaning |
| --- | --- | --- |
| `nutilde_ratio` | 3 | `nuTilda / nu` of the initial field and of inlets without `nutilde_value` (TMR: 3 to 5) |
| `boundaries.<patch>.nutilde_value` | 0 | inlet `nuTilda` in m^2/s (0: use `nutilde_ratio`); `turbulence_spec` and the k/epsilon/omega values are not used |
| `sa.wall_mode` | `auto` | `auto`: Spalding law of the wall for the wall shear, plus a wall-cell `nuTilda` matching the law for wall-cell y+ > 5 (works from y+ about 1 into the log layer); `resolved`: `nuTilda = 0` on the wall and no wall function (y+ of order 1); `auto_sa_law` (opt-in, ADR 0168): see below |
| `sa.limiter` | `allmaras` | `S~` limiter: `allmaras` (Allmaras, Johnson and Spalart 2012, c2 0.7, c3 0.9), `min_0p3` (`S~ >= 0.3 Omega`), `positive` |
| `sa.negative_nutilde` | true | SA-neg treatment of negative `nuTilda` (production `cb1 Omega nuTilda`, destruction `+cw1 (nuTilda/d)^2`, diffusion `nu + fn nuTilda`, `nut = 0`); off: clip at zero |
| `sa.destruction` | `lagged` | Linearisation of the destruction term in the matrix (ADR 1484); the converged solution is the same. `lagged`: `fw` of the sweep before. `newton`: with the derivative of `fw`, never less on the diagonal than `lagged`; it ends the period-2 cycle that `lagged` can fall into on a coarse wall-normal grid, and needs about as many iterations elsewhere. **Choose `newton`** when a steady run stops improving: the forces stand still, but the residual targets are not met and the run goes to its iteration limit. This happens most with `relax` above 0.7, with `relax_nut = 1.0`, close to stall and with `sa.wall_switch = "blend"`. Keep `lagged` when the run converges: `newton` gives the same forces and is not faster. Near stall neither form converges from every start, so if one fails, try the other or another `relax` (ADR 1558). `newton` has not been checked in transient or DES runs |
| `sa.wall_switch` | `step` | How `sa.wall_mode = "auto"` passes from the transport equation to the `nuTilda` of Spalding's law in a wall cell (ADR 1541). `step`: at y+ 5. `blend`: continuously over y+ 5 to 30, so that a cell near y+ 5 does not go back and forth between two states; below 5 and from 30 on it is the same as `step`. Use it with `sa.destruction = "newton"`: with `lagged` a run can still end in a cycle of two iterations. It does not lower the error of the wall friction with the first cell between y+ 4 and 20, up to 20 % on a flat plate in either setting. An error with another model or wall mode |
| `sa.des` | `off` | `off`: RANS length scale `d` (wall distance). `des`: detached-eddy simulation, `d~ = min(d, C_DES Delta)`. `ddes`: delayed DES, `d~ = d - f_d max(0, d - C_DES Delta)`, `f_d = 1 - tanh((8 r_d)^3)`, `r_d = (nu + nut)/(max(sqrt(U_ij U_ij), 1e-10) kappa^2 d^2)`. `des` and `ddes` run with the transient algorithms (`piso`, `pimple`) only and add an implicit-Euler time derivative on `nuTilda` (ADR 0032) |
| `sa.des_delta` | `max_extent` | Grid scale `Delta`: `max_extent` (largest distance between two face centres of the cell, empty directions excluded: `max(dx, dy, dz)` on boxes) or `cbrt_volume` (`V^(1/3)`) |
| `sa.c_des` | 0.65 | `C_DES`, range 0.1 to 2 (value from secondary literature, see `docs/reference-data.md`) |

`convection`, `relax` and `relax_nut` apply as for the other models. The fields `nuTilda`, `nut`, `y_plus` and
`wall_distance` are available. `k_initial`, `epsilon_initial`, `omega_initial`, `variant` and `wall_treatment` are
rejected for this model with a located diagnostic.

Steady runs near stall: `turbulence.relax_nut = 1.0` (the eddy viscosity not relaxed; the default stays 0.5) is the
setting of ADR 0772. On the NACA 0012 at Re 6e6 (mesh M1w-far500, 0 to 17 degrees) every angle ended steady with it, and
the lift at 0 to 16 degrees was that of the default within 0.0016, since the relaxation does not move the converged state.
At 17 degrees it reached the attached state the default did not: cl 1.5514 against the default's oscillating iterations
about 1.05. Its cost: at 13 and 16 degrees the residual targets were no longer met, and the runs went to their iteration
cap (41 and 42 minutes against 3.5 and 9 with the default); ADR 1027 (F-967) diagnoses those stalled residuals and runs the
setting on the flat plate of ADR 0014. Set the key for a steady SA run that oscillates near stall.

Validation (ADR 0014): flat plate Cf(x = 0.97) +3.0 percent from the TMR CFL3D SA value (y+ 0.5 and y+ 30 meshes: +3.0
and +5.8 percent).

DES rules:

- The `sa.des*` keys are errors (located at the key) with any other model.
- `sa.des != "off"` with a steady algorithm is a located error at `turbulence.sa.des`.
- Plain SA (`sa.des = "off"`) runs with the steady algorithms and with `pimple` (ADR 0210, see above), not with `piso`.

With the DES length scale, the model is a hybrid RANS-LES closure on the Spalart-Allmaras equation only. The SA-based DES
and DDES of ADR 0032 are not validated on a separated flow (no case in this version). IDDES, SAS, the Strelets variants
and the DES-SST models are not available.

In a live session, `turbulence.model` cannot be switched while `turbulence.sa.*` differ from their defaults.
`turbulence.sa.des` itself can be switched (`des` to `ddes`) and keeps the flow field.

Far fields (ADR 0164, ADR 0166): with Spalart-Allmaras, a patch with `velocity = "freestream"` and a non-zero
`velocity_value` has the turbulence role `freestream` by default (`boundaries.<patch>.turbulence = "auto"`). `nuTilda` is
fixed at `nutilde_ratio * nu` (or `nutilde_value`) on the faces where `velocity_value` enters the domain, and is
zero-gradient where the flow leaves. This is the TMR far-field practice.

Before ADR 0166 the default was `zero_gradient`: `nuTilda` was fixed on none of the far-field faces and, around a lifting
body, grew far above `nutilde_ratio * nu` (ADR 0159's NACA 0012 at 10 degrees: about 6e4 nu, which tripled the drag).
`turbulence = "zero_gradient"` still gives that behaviour, for example to reproduce ADR 0159.

With k-epsilon and k-omega SST the far field is `freestream` by default too (ADR 0169): k and epsilon / omega are fixed on
the inflow faces, from the patch's inlet specification if it has one, else from `turbulence.initial_intensity` and
`initial_viscosity_ratio` (see `turbulence_spec` below). Before ADR 0169 their default was `zero_gradient`; the explicit
`turbulence = "zero_gradient"` still gives it (the NACA 0012 example runs made before ADR 0169 also need
`component = "total_molecular"` on `cl` and `cd`, ADR 0166). The Reynolds stress model keeps `zero_gradient`: it has no
inlet condition.

Do not use `turbulence = "inlet"` on such a far field. It fixes the value on the outflow faces too, and the convection
operator then carries the fixed value out instead of the cell value, so the quantity cannot leave the domain and
accumulates. In ADR 0164 amendment 1, nuTilda grew to the eddy-viscosity cap of `1e5 nu` in the whole domain within about
1500 iterations.

Wall mode `auto_sa_law` (opt-in, ADR 0168; the default `auto` is unchanged). It addresses wall cells in the buffer layer.
There, `auto` over-predicts the friction (ADR 0164: +20 % on a flat plate at wall-cell y+ 5) because the eddy viscosity
is linearly interpolated to the face between the wall cell and the next cell, across a steep, non-linear profile. The
mode changes four things:
- The wall function uses the SA model's own inner-layer law, `u+ = integral dy+/(1 + kappa y+ fv1(kappa y+))` (log
  intercept about 5.0), instead of Spalding's. This applies to the wall shear, the reported y+ and the wall-face eddy
  viscosity. `turbulence.e_wall` is not used.
- Every wall cell gets `nuTilda = kappa u_tau y`, the model's exact constant-stress solution, at every y+. There is no
  switch at y+ 5 in this mode (ADR 0168 amendment 1).
- The face between a wall cell and its wall-normal neighbour gets the law's series-resistance viscosity
  `nu (y2+ - y1+)/(u+(y2+) - u+(y1+))`. In the velocity gradient of the two cells, that face also takes the law's
  tangential velocity `u_tau u+(y_f+)` instead of the linear interpolation (amendment 1).
- Every other internal face gets `nut` of the linearly interpolated `nuTilda` (`nuTilda_f fv1(nuTilda_f/nu)`).

It assumes the equilibrium inner layer over the first two cells, also where the wall cell resolves the viscous sublayer
and where u_tau tends to zero (stagnation, separation). Its validation is in ADR 0168.

### `k_omega_wilcox` (F-1217, ADR 1126, ADR 1478)

The Wilcox (2006) k-omega model of the NASA Turbulence Modeling Resource, for `simple` and `simplec`.

| Key | Type, default | Meaning |
|---|---|---|
| `turbulence.low_re` | bool, `false` | the low-Reynolds-number form (Wilcox2006-LRN); an error with another model |
| `turbulence.k_initial`, `turbulence.omega_initial` | float, `0` | start values, both or neither; 0 = from `initial_intensity` and `initial_viscosity_ratio`, as for `k_omega_sst` |

- There is no wall law: k is 0 and omega is `60 nu / (0.0708 y^2)` on the wall, with `y` the distance of the first cell
  centre. Use a mesh with y+ of order 1.
- Refused: moving walls, roughness, `wall_function`, `wall_omega`, `sst_variant`, `periodic_seam.diffusivity = "pair"`, and
  the transient algorithms.
- Inlets and free streams take k and omega as with `k_omega_sst`.

### `smagorinsky`, `wale` and `mixing_length` (F-045, F-206, ADR 0026)

These are algebraic eddy-viscosity models: they transport no scalar and compute `nut` from the velocity gradient
(Green-Gauss) of the current field. Fields: `nut` (and `wall_distance`, `y_plus` where a wall exists).

| Model | Algorithms | `nut` |
| --- | --- | --- |
| `smagorinsky` | `piso`, `pimple` only (large-eddy subgrid model; a steady algorithm is a located error at `turbulence.model`) | `(Cs Delta f)^2 sqrt(2 S_ij S_ij)`, `Delta = V^(1/3)` (cell volume), `f` the optional van Driest damping |
| `wale` | `piso`, `pimple` only | Nicoud-Ducros wall-adapting local eddy viscosity `(Cw Delta)^2 (Sd:Sd)^(3/2) / ((S:S)^(5/2) + (Sd:Sd)^(5/4))`; 0 where the denominator is 0; no damping option (it scales as `y^3` at a wall by construction) |
| `mixing_length` | `simple`, `simplec`, `piso`, `pimple` | `l^2 sqrt(2 S_ij S_ij)`; steady runs relax `nut` with `turbulence.relax_nut` (Picard), transient runs evaluate it explicitly each step |

Keys:

- `turbulence.wall_damping`: `none` or `van_driest`. Smagorinsky and mixing length only; needs a wall patch.
  `f = 1 - exp(-y+/A+)`, y+ from the nearest wall face, wall shear from the first cell.
- `turbulence.length_scale` (m): required and positive for `mixing_length`, the half height of a channel or the radius of
  a pipe. A located error at `turbulence.length_scale` for any other model.
- `turbulence.mixing_profile`: `linear`: `l = min(kappa d f, l_max_ratio R)`, or `nikuradse`:
  `l = R (0.14 - 0.08 (1 - d/R)^2 - 0.06 (1 - d/R)^4) f`, the pipe formula; used for a channel it is an analogy.
- Coefficients in `turbulence.coefficients.smagorinsky` (`cs` 0.17 in [0, 0.5], `a_plus` 25), `.wale` (`cw` 0.325 in
  [0, 1]) and `.mixing_length` (`kappa` 0.41, `l_max_ratio` 0.09, `a_plus` 26).

The wall faces carry `nut = 0` (wall resolved; no wall function). Subgrid models need no wall patch unless
`wall_damping = van_driest`. They switch live like the other models (`settings.set turbulence.model`; the flow is kept).

Restrictions: no energy equation, no compressible or variable-density engine; `k_initial`, `epsilon_initial` and the other
transported-model keys are rejected.

**Known limitations:**

- The subgrid-stress divergence is discretised in Laplacian form `div(nu_eff grad u)` as for the RANS models. The
  transposed part `div(nu_t (grad u)^T)` is missing by default, which changes the dissipation of a variable `nu_t` (ADR 0026
  addendum A1). The option `solver.viscous_stress = "full"` adds it, see below.
- No SGS heat or scalar flux.
- DES-class hybrid models other than the SA-based DES / DDES below, dynamic Smagorinsky, Vreman, sigma, wall-modelled LES
  and Pr_t/Sc_t are not available.

Validation: closed-form checks and a Taylor-Green vortex (ADR 0026); mixing length on the periodic Re_tau 395 channel
within 4 percent of the DNS mean velocity (linear, van Driest) and 3 percent (Nikuradse analogy). Decaying isotropic
turbulence and pipe data were not run.

### `solver.viscous_stress`, SA-based DES, `rsm` (F-045, F-207, F-046, ADR 0032)

`solver.viscous_stress` takes `laplacian` (the default) or `full`:

- `laplacian` is the momentum diffusion `div(nu_eff grad u)` of every earlier version (results bit-identical).
- `full` adds the transposed part of the viscous stress, `div(nu_eff (grad u)^T)`, as an explicit source from the previous
  iterate. This part is zero for a constant viscosity and divergence-free velocity, so the laminar results change by the
  discretisation error only: 6e-6 in the tree test. The option exists for the variable-viscosity closures (`smagorinsky`,
  `wale`, `mixing_length`, `rsm`'s eddy viscosity, rheology laws).

Limits of `full`:

- It is available with `piso` and `pimple`, constant density. A steady algorithm or variable density is a located error
  at `solver.viscous_stress`.
- Translationally periodic patches are included. Non-periodic boundary faces and rotationally periodic faces contribute
  nothing to the explicit term (the boundary value of `grad u` is not reconstructed), so near a wall the term is incomplete.

`turbulence.model = "rsm"` is a Reynolds stress transport model: six stress equations and the dissipation rate. `plugin`
with `turbulence.plugin = "rsm"` selects the same model.

Keys:

- `turbulence.rsm.pressure_strain`: `ssg` (default, Speziale-Sarkar-Gatski quadratic with `Ce2` 1.83) or `lrr_ip`
  (Launder-Reece-Rodi isotropisation of production with `Ce2` 1.92).
- Coefficients in `turbulence.coefficients.rsm`: `c1`, `c1s`, `c2`, `c3`, `c3s`, `c4`, `c5`, `c1_lrr`, `c2_lrr`, `ce1`,
  `ce2_ssg`, `ce2_lrr`, `c_s`, `c_eps`, `c_mu`, with ranges.
- `turbulence.k_initial` and `turbulence.epsilon_initial` (or `initial_intensity` and `initial_viscosity_ratio`) set the
  isotropic start `R_ij = 2/3 k delta_ij`.

Fields: `Rxx`, `Ryy`, `Rzz`, `Rxy`, `Rxz`, `Ryz`, `epsilon`, `k` (= trace R / 2) and `nut` (= `c_mu k^2/eps`, added to the
molecular viscosity in the momentum equation).

The divergence of the Reynolds stress enters the momentum equation as an explicit body acceleration `-div R` minus the
implicit eddy-viscosity Laplacian already in `nu_eff`, so the net effect is the stress itself. Stress diffusion is
generalised-gradient with the normal-stress part only (`nu + c_s (k/eps) n.R.n` through each face; the off-diagonal `R_kl`
terms are not implemented).

Restrictions (located errors):

- Transient algorithms (`piso`, `pimple`) only.
- **No wall patch** (no wall treatment, no low-Reynolds terms, no wall reflection: error at
  `boundaries.<patch>.turbulence`).
- No `inlet` turbulence role (no stress inlet condition).
- No energy equation.
- `turbulence.rsm.*` with another model is an error.

Valid configurations are therefore fully periodic boxes (the only configuration tested); other wall-free boundaries are
not validated.

Validation (ADR 0032): term invariants, the homogeneous-shear and isotropic-decay ODEs, the semi-implicit update and the
momentum source to 1e-8 or better; the wall-bounded channel check (C7) was **not delivered**. The decay exponent
`1/(Ce2 - 1)` is a model statement; no comparison with experiment was made.

### Model coefficients, plugin models and live switching (F-044)

`turbulence.coefficients.<model>.<name>` lists the coefficients of every model with their documentation and ranges in the
exported JSON schema:

- `k_epsilon`: `c_mu`, `c1`, `c2`, `sigma_k`, `sigma_e`; 0 keeps the value of the selected `variant`.
- `k_omega_sst`: the eleven Menter 2003 values; **shown, not editable**. A non-default value is rejected because the
  constants are compiled into the model.
- `sa`: `sigma`, `cb1`, `cb2`, `kappa`, `cw2`, `cw3`, `cv1`, `cn1`, `c2`, `c3`.
- `smagorinsky`, `wale`, `mixing_length` and `rsm`: above.

A value outside its range is rejected when it is set. A non-default value in the group of a model that is not selected,
or `k_epsilon.c1` with `variant = "realizable"`, is a validation error at the coefficient's path. Not available:
overriding a coefficient by an expression or a user function.

`turbulence.realizable_a0` (float, default 0): the constant A0 of the Realizable variable `C_mu = 1/(A0 + A_s U* k/eps)`.
The value 0 keeps the default 4.04, a commonly cited commercial-code variant; the original report (Shih et al., NASA
TM-106721, checked against the report text) prints 4.0. Allowed 3 to 5; `turbulence.model = "k_epsilon"` with
`variant = "realizable"` only, otherwise a located error at `turbulence.realizable_a0`. It is a separate key because the
`k_epsilon` coefficient table is fixed at five entries (ADR 0014 K4). The default is unchanged and bit-identical; ADR 0017
records the effect of 4.0 on the step reattachment.

`turbulence.model = "plugin"` with `turbulence.plugin = "<key>"` selects a model registered by the embedding program with
`rcfd_turb::register_model` (trait `rcfd_turb::TurbulenceModel`); an unregistered key is a located error at
`turbulence.plugin`. The plugin's coefficients are set in `turbulence.plugin_coefficients.<name>.value`.

Live switching: in a service session that holds a built simulation in the `ready` or `paused` state, `settings.set` on
any `turbulence.*` path (for example `turbulence.model` from `k_epsilon` to `k_omega_sst` or `spalart_allmaras`, or a
coefficient) rebuilds only the turbulence state. Velocity, pressure, flux, iteration counter and monitors are kept, the
new model starts from the current eddy viscosity, and the next iteration uses it. Errors (unregistered plugin, invalid or
non-editable coefficient, a case the model cannot run) are returned with their path and leave the run unchanged. Switching
from or to `laminar` needs a rebuild (other settings still reset the simulation as before). The session's `run.status`
reports `simulation.turbulence.key`.

### Turbulence boundary keys, outputs and reports

Per-boundary keys (`boundaries.<patch>.`):

* `turbulence` = `auto` (default) | `wall` | `inlet` | `zero_gradient` | `freestream`.
  * `freestream` (ADR 0164; the patch needs `velocity = "freestream"`): the inlet values on the faces where
    `velocity_value` enters the domain, zero gradient where the flow leaves (see the far-field note under
    `spalart_allmaras`). Tested for Spalart-Allmaras (ADR 0164 C4, ADR 0166 T5) and for k-omega SST and k-epsilon
    (ADR 0169 F1-F3). The Reynolds stress model has no inlet condition, so `freestream` is an error with it.
  * `auto`:
    * a fixed zero-velocity patch is a wall;
    * any other fixed-velocity patch is an inlet;
    * a `velocity = "freestream"` far field with a non-zero `velocity_value` is `freestream` with Spalart-Allmaras
      (ADR 0166), k-omega SST and k-epsilon (ADR 0169), and zero gradient with the other models;
    * the rest is zero gradient.
  * `zero_gradient` on such a far field gives the behaviour before ADR 0166 (Spalart-Allmaras) or ADR 0169 (k-omega
    SST, k-epsilon).
* Inlet specification `turbulence_spec`:
  * `intensity_length` (default): `k = 3/2 (I U)^2`, `epsilon = Cmu^(3/4) k^(3/2) / l`, with
    `turbulence_intensity` (0.05) and `turbulence_length` (required, m). `U` is the local inlet
    speed per face, so expression profiles work.
  * `intensity_viscosity_ratio`: same `k`, `epsilon = Cmu k^2 / (ratio nu)` with
    `turbulence_viscosity_ratio` (10).
  * `values`: `k_value`, `epsilon_value`.

The constant `Cmu` is that of the chosen variant (0.09; 0.0845 for `rng`).

Far field under the default spec (ADR 0169): a k-omega SST or k-epsilon `freestream` far field (explicit or by default)
with the default spec `intensity_length` and no `turbulence_length` takes the free-stream values from the initial-field
keys instead:

- `k = 3/2 (I U)^2` with `I = turbulence.initial_intensity` and `U = |velocity_value|`.
- `epsilon = Cmu k^2 / (ratio nu)` with `ratio = turbulence.initial_viscosity_ratio` (SST: `omega = epsilon / (beta* k)`).

With `|velocity_value| = |initial.velocity|` these are the initial values (the far field holds the initial state, the TMR
practice). `k_initial` / `omega_initial` / `epsilon_initial` are not read for the far field, and neither is the patch's
own `turbulence_intensity` under this default spec. To set the far-field intensity on the patch, give it
`turbulence_spec = "intensity_viscosity_ratio"` (or a `turbulence_length`). Any explicit spec on the patch is used as
given. An `inlet` role (or a fixed-velocity inlet) still needs `turbulence_length`.

Outputs:

- Fields `k`, `epsilon`, `nut`, `wall_distance`, `y_plus` (cell field, non-zero in the wall-adjacent cells; boundary value
  `y_plus` on wall faces for reports).
- VTU arrays with the same names.
- A `Turbulence` row in the HTML report.
- A `turbulence` object in the service status (model, variant, wall patches, y+ range, eddy-viscosity change).
- The monitor `res_nut` (maximum relative change of the eddy viscosity per iteration, also required to fall below
  `solver.tolerance_u` for the run to count as converged).

`y_plus` report: `type = "y_plus"`, `patch` = a wall patch, `statistic` = `average` (area weighted, default), `min` or
`max`. It reports `y* = Cmu^(1/4) sqrt(k) y / nu` of the wall-adjacent cells, the quantity the wall functions use. For
`k_omega_sst` the report gives the y+ from the Spalding-law friction velocity, `u_tau y / nu`, of the wall-adjacent cell
centres (the quantity the mesh targets in `mesh.target_y_plus`).

Force parts of `force` and `force_coefficient` reports (ADR 0164, ADR 0166), `reports.<n>.component`:
* `total` (default) and `viscous`:
  * with a turbulence model, the viscous stress with the face viscosity the momentum equation used last (molecular plus
    eddy viscosity, on wall faces the wall-function value). That is the wall shear the solver applies.
  * without one, the molecular `physics.nu`, as before. With constant viscosity that is the same number; with
    `rheology`, a user-function viscosity or temperature-dependent `properties` it is not the face viscosity.
* `total_effective`, `viscous_effective`: always the face viscosity.
* `total_molecular`, `viscous_molecular`: always `physics.nu`. These are the defaults before ADR 0166.
* `pressure`: no viscous part; the same in every case.
* `total_second_order` (ADR 1044): the whole force with second-order wall terms (ADR 1024): the pressure extrapolated
  linearly to the wall from the wall cell and the cell behind it, and the wall-normal velocity derivative from the
  quadratic through the wall and those two cells, with `physics.nu`. On the cylinder at Re = 100 it removes most of the
  first-order bias of the wall terms of the standard integral (about 1 % of the drag, ADR 0771). `force` and
  `force_coefficient` reports only, in laminar flow with constant viscosity on a static mesh; a `moment` report, a
  turbulence model, a viscosity that varies or a dynamic mesh gives an error when the report is evaluated.

Why the face viscosity: the molecular value takes the wall-normal derivative `u_P / dn` of the wall cell. On a
wall-function mesh (wall-cell y+ well above 1) the momentum equation uses `nu + nu_t,w` on the wall face, so that the
shear is `u_tau^2`. The molecular value is only about `u+/y+` of that (about 0.35 at y+ = 40). That is why ADR 0159's
NACA 0012 drag at 0 degrees was about half the measured value, with SA and SST alike (ADR 0164).

`moment` reports always give the moment of the whole wall force (pressure plus viscous); `component` only picks the
viscosity (ADR 0170):
* `total` (default) and `viscous`: the same rule as force reports above, so with a turbulence model the effective wall
  shear. Before ADR 0170 a moment took `physics.nu` here (ADR 0166 D3).
* `total_effective`, `viscous_effective`: always the face viscosity.
* `total_molecular`, `viscous_molecular` and `pressure`: always `physics.nu`, the moment before ADR 0170.

To reproduce numbers made before ADR 0166 (forces) or ADR 0170 (moments) with a turbulence model, set
`component = "total_molecular"` (or `viscous_molecular`). The FAN-01 torques of ADRs 0075 to 0136 are such molecular
moments.

Wave 26C report types (ADR 0048, F-238). Here `field` is any field the existing averages accept and `patch` a boundary
patch; unknown patches are located errors at build time.

- `volume_std`: the volume-weighted standard deviation of a cell field (population form
  `sqrt(sum w (x - mean)^2 / sum w)`, two-pass with a mean-correction term so a large offset does not cancel).
- `area_std`, `area_min` and `area_max`: the area-weighted standard deviation and the smallest / largest face value of a
  boundary field over `patch`.
- `mass_weighted_average`: `sum phi q / sum phi` over `patch`. The signed face flux is the weight, so the value is the same
  on an inflow and an outflow patch. With flow both ways it is the ratio of two net flows and can lie outside the values
  on the patch. When `abs(sum phi)` is less than a third of `sum abs(phi)` it says nothing about them, and the report has
  no value at that step: an empty cell in `monitors.csv`, no sample in `monitors.json`, `null` in the step events,
  `residuals.jsonl` and `metrics.json`, and a stop condition on it is not met (F-1735, ADR 1791).
- `vector_flux`: the net momentum flux `sum phi (u . d)` through `patch` along the unit vector of `direction` (unit N).
  Incompressible fluxes are scaled by `physics.rho`; the compressible flux is already a mass flux. Not available with the
  variable-density solver.

Swirl report (F-1203, ADR 1155): `type = "swirl_max"` gives the largest `abs(u . e_theta)` over the cells of a cell zone,
`e_theta` the azimuthal unit vector about the axis `direction` through `origin` (cells on the axis are passed over; unit
m/s). The optional table `[reports.<n>.swirl]` names the zone with `zone` (such as `rotor` of `[mesh.sliding]`); without
it, or with `zone = ""`, every cell counts. A zone the mesh lacks is a located error at build time. On a flow whose exact
solution has no swirl about the rotor axis it is the check of ADR 1123 that sees the rotor mesh flux of a sliding
interface.

Surfaces (plane, sphere, cylinder, cone and general quadric cuts, iso-clip, offset, rotational / translated instances),
rakes, point clouds and case difference fields are library objects (`rcfd_post::surfaces`, `rcfd_post::compare`) without
case-tree keys. `rcfd post` cuts a finished run along a line, see
[where along a duct the total pressure is lost](run-control.md#where-along-a-duct-the-total-pressure-is-lost).

### Flow through an opening (`[reports.<n>.opening]`, F-1499, ADR 1624)

Two report types measure the flow through an opening, such as an orifice, a nozzle, a valve or a grille. They read a patch by
name, so they work on a mesh of any source, an imported one included. Neither has a unit.

| `type` | Value |
|---|---|
| `discharge_coefficient`, `form = "compressible"` | `mdot sqrt(R T0) / (A p0) (p0/p1)^(1/gamma) {2 gamma/(gamma-1) [1 - (p1/p0)^((gamma-1)/gamma)]}^(-1/2)` (Thobois et al. 2005, Eq. 1) |
| `discharge_coefficient`, `form = "incompressible"` | `Q / (A V0)` with `V0 = sqrt(2 (p0 - p1) / density)`, `A` the narrowest area of the opening (Theodorakakos 2024, Eq. 1) |
| `flow_coefficient` | `Q / (A V0)` with `A` the area of the connection of the opening (the same source) |

`mdot` is the mass flow through `patch`, as `mass_flow` reports it, and `Q = mdot / density`. **No reference value is guessed**: a
key that the type needs and that is not set is an error before the run, and so is one that the type does not use.

| Key | For | Meaning |
|---|---|---|
| `form` | discharge | `compressible` or `incompressible`. `compressible` needs a run whose density varies, and a pressure ratio above the critical one |
| `reference_area` | both | m^2. For a sector or a half model the area of that part |
| `flow` | both | `out` (default) or `in`: which way the flow goes through the patch |
| `upstream_pressure`, `downstream_pressure` | both | Pa, **absolute**; the upstream one is the stagnation pressure in the compressible form. Also absolute in a constant-density run, whose boundary pressures are kinematic: only the difference counts there |
| `upstream_temperature`, `gas_constant`, `gamma` | discharge, compressible | stagnation temperature [K], J/(kg K), ratio of the specific heats |
| `density` | flow; discharge, incompressible | kg/m^3; in a constant-density run it must be `physics.rho` |

```toml
[physics]
rho = 1.2

[reports.cd]
type = "discharge_coefficient"
patch = "outlet"

[reports.cd.opening]
form = "incompressible"
reference_area = 3.1e-4         # the narrowest area, measured on the geometry
upstream_pressure = 101325.0
downstream_pressure = 98825.0
density = 1.2
```

Refused before the run: a missing or unused key, a patch that carries no flow (a wall, a symmetry plane, a side of a periodic
pair) or that the mesh lacks, and a multiphase run. While the run goes, a flow against `flow` makes the report an error that says
so; the run and its other reports go on. The report does not check that the pressures you name are those of the run: compare them
with an `area_average` of `p` on the patches. The numbers are those of the formulas; no agreement with a measured opening is shown
yet.

### Angular momentum (`[reports.<n>.angular_momentum]`, F-1499, ADR 1624)

The type `angular_momentum` says how strongly the gas turns as a whole about an axis: `L = sum m ((x - centre) x u) . axis` over the
cells, in kg m^2/s, with `m` the density times the volume of a cell. With a `reference_speed` it is `L / (I reference_speed)`, `I`
the moment of inertia of the same cells: the ratio to a body that turns at that speed, without a unit. A gas that turns like a body
at the reference speed gives 1. Two halves that turn against each other give 0.

| Key | Meaning |
|---|---|
| `axis` | the axis [x, y, z], any length; needed |
| `centre` | a point on the axis [m]; needed |
| `reference_speed` | rad/s, its sign counts; 0 (default) = no ratio |

The sum takes every cell, or those of a region (next section). On a rotationally periodic sector the axis must be that of the
sector, and `L` is that of the one sector.

### Reports over a part of the volume (`[reports.<n>.region]`, F-1605, ADR 1690)

The types `volume_average`, `mass_average` (the mean of `field` weighted by the mass of the cells) and `angular_momentum` take a part
of the volume with the table `[reports.<n>.region]`. Without it they take every cell.

The types `area_average`, `area_integral`, `area_min`, `area_max` and `heat_flow` take the part of their `patch` in the region (F-1796,
ADR 1852). A face on the edge of a box or a cylinder counts with the part of its area that is inside, a face that lies in a side of the box
is inside, and a zone takes the faces of its cells. A region without a face of the patch is refused.

| `shape` | Keys |
|---|---|
| `"box"` | `box_min`, `box_max`: two corners [x, y, z] [m], sides along the axes |
| `"cylinder"` | `start`, `end`: the ends of its axis [x, y, z] [m]; `radius` [m] |
| `"zone"` | `zone`: name of a cell zone |

```toml
[reports.pressure_at_the_top]
type = "volume_average"
field = "p"

[reports.pressure_at_the_top.region]
shape = "box"
box_min = [0.0, 0.0, 0.07]
box_max = [0.1, 0.1, 0.1]

[reports.turning]
type = "angular_momentum"

[reports.turning.angular_momentum]
axis = [0.0, 0.0, 1.0]
centre = [0.05, 0.05, 0.0]
reference_speed = 100.0

[reports.turning.region]
shape = "cylinder"
start = [0.05, 0.05, 0.02]
end = [0.05, 0.05, 0.1]
radius = 0.04

[convergence.turning_has_settled]
monitor = "turning"
type = "window_range"
window = 20
tolerance = 0.001
```

A cell on the edge of a box or a cylinder counts with the part of its volume that is inside, and with its own value. For cells of
size `h` and a region of length `l`, the mean of a field that changes evenly is wrong by at most `h^2 / (4 l^2)` of its change over
the region: 1.6 % with four cells across, 0.25 % with ten. A mean over a region thinner than a cell is just the value of that cell.

The reports are made after every iteration or step like all others: they are drawn during the run, and a condition of
`[convergence.<n>]` can stop the run on them. A box and a cylinder stand still when the mesh moves, and cells enter and leave them; a
zone moves with its cells. The numbers do not depend on the threads or on `decomposition`. For a mesh of one layer (`box_2d`) the box
must reach through the layer.

Refused before the run: a missing or unused key, a region that no cell of the mesh is in, a zone that the mesh lacks, the table on
another type, and for `mass_average` and `angular_momentum` cells of a solid in the region and a multiphase run.

## Mesh generators and boundary-layer inflation

### Mesh generator parameters

`cavity_2d` is an `nx` x `ny` uniform grid on `lx` x `ly` (patches `lid` = ymax, `walls`, `frontAndBack`). It is square only
when `nx = ny` and `lx = ly`. Before wave 11 it silently built an `nx` x `nx` cavity of side `lx`.

`box_3d` (F-259, ADR 0191) is the uniform box `[0, lx] x [0, ly] x [0, lz]` of `nx` x `ny` x `nz` cells, with the patches
`xmin`, `xmax`, `ymin`, `ymax`, `zmin` and `zmax`, all walls. It has no grading and no periodic pairs. It is the mesh of
`dynamic_mesh.deformation = "layering"` and can also be used on its own.

The optional table `[mesh.box_3d]` (ADR 0257) has one key, `section`, the cells of the box: `"box"` (default) is the
uniform box above; `"rectangles"` gives the same hexahedra in the face order of the extruded layer stack
(`rcfd_mesh::layering::ExtrudedStack`, ADR 0213), which layering with `piso` / `pimple` needs; `"triangles"` cuts every
rectangle of the y-z cross-section into two triangles, so each of the `nx` layers holds `2 ny nz` prisms. The patches are
the same six for all three. `"rectangles"` and `"triangles"` need `nx >= 2` (`mesh.nx`), and the table belongs to
`box_3d` only (`mesh.box_3d.section` with another generator or a mesh file). A case that does not write the table keeps
its text, its hash and its mesh. `build_mesh` builds the same boxes as mesh files (family `box_3d`, `section` a parameter;
F-1094, ADR 1361); a file with at least 2 layers records its layer stack, by which layering takes it.

Options a generator does not apply are rejected with a located diagnostic instead of being ignored:

- `mesh.wall_layers` (`box_2d` and `channel_2d` only)
- `mesh.periodic_x` / `periodic_y` (`box_2d` only)
- `mesh.grading != 1` (not for `cavity_2d`, `wedge_2d`, `nozzle_2d`, `box_3d`)

Since wave 14 (F-233), the mesh quality report returned by `rcfd check-mesh`, `mesh.check` and `run --check-only` has an
extended-measure summary and a poor-mesh list; see `docs/mesh-quality.md`.

### Non-conformal interface (`mesh.generator = "channel_2d_interface"`, F-114)

A `channel_2d` made of two blocks that meet at `x = lx/2`. The first block has `nx` x `ny` cells, the second `nx_right` x
`ny_right` cells (0 = same as the first). Patches: `inlet`, `outlet`, `walls`, `sides`.

When the counts across the channel differ, the interface is non-conformal. It is joined at mesh level
(`rcfd_mesh::non_conformal::join_non_conformal`) into an ordinary mesh with one internal face per overlap of an interface
face of one block with one of the other. Every solver, boundary condition and report therefore works unchanged, and flux
through the interface is conserved to round-off by construction.

The Rust function also joins general planar interfaces in 3-D (convex faces; the patches must cover each other, otherwise
the join is rejected). Use `solver.non_orthogonal_correctors` for accuracy on the skewed interface faces.

### Annulus blocks for rotating-frame zones (`mesh.generator = "annulus_3d"`, `"annulus_3d_interface"`, `"annulus_3d_stage"`, `"annulus_3d_cylindrical_interface"`, `"annulus_3d_sector_cylindrical_interface"`, `"annulus_3d_sector"`, F-031)

`annulus_3d`: a full cylindrical annulus `r_in <= r <= r_out` about the z axis, height `lz`, `nx` cells around, `ny`
radial, `nz` axial; patches `inner`, `outer`, `zmin`, `zmax` (walls unless the case sets other conditions).

`annulus_3d_interface`: two such blocks of height `lz/2` joined at `z = lz/2` through a non-conformal interface. The
upper block has `ny_right` x `nz_right` cells (0 = same as the lower block). Both blocks have `nx` cells around, so the
rim polygons coincide and the radial rings differ.

`annulus_3d_stage` (ADR 0059): the same two blocks WITHOUT any connection: one mesh, one point list, no shared face or
point. Patches `inner`, `outer` (both blocks), `zmin` (inlet of the lower block), `plane_out` (top of the lower block),
`plane_in` (bottom of the upper block), `zmax`. The upper block has `nx_right` x `ny_right` x `nz_right` cells (0 = same as
`nx`, `ny`, `nz`), so the numbers of cells around may differ. The plane is a pair of boundary patches coupled by the
`mixing_plane` section (below), not by the F-114 join.

`annulus_3d_cylindrical_interface` (F-126, ADR 0109 / 0112): a rotor block and a stator block, both of height `lz` from z = 0,
joined on the cylinder `r = r_interface` by the cylindrical non-conformal join (frozen-rotor interface; the counts around and
axially may differ). Patches `inner`, `outer`, `zmin`, `zmax`.

- Rotor block: `r_in <= r <= r_interface` (`nx` around, `ny` radial, `nz` axial; cell zone `rotor`, for an `mrf` source with
  `zone = "cell_zone"`, `cell_zone = "rotor"`).
- Stator block: `r_interface <= r <= r_out` (`nx_right`, `ny_right`, `nz_right`; 0 = same as the rotor block).

`mesh.r_interface` must lie strictly between `r_in` and `r_out`. `mesh.grading` is the size of the interface-adjacent cell
over the wall-adjacent cell in both blocks (1 = uniform).

Pre-flight: after the join the worst non-orthogonality of the interface faces is measured. Above 70 deg the case is rejected
before the run with a diagnostic at `mesh.r_interface` that names the angle, the centre offsets and the factor by which the
radial spacing of the interface cells must grow (ADR 0109 runs diverged at 72.7 deg and above; the largest angle with a
converged run is 48.75 deg).

`mesh.isotropic_interface = true` (default false; conflicts with `mesh.grading`) grades both blocks so that the cells next to
the interface have the radial size at which the geometric bound of that angle is 45 deg (near-isotropic interface cells).
With few cells around this can need a strong radial grading, and a block too thin for that size is a located error.

Known limits: the sum of absolute interface fluxes of a swirling flow is first order in the cell size around (ADR 0109).
The sector form is `annulus_3d_sector_cylindrical_interface` (below).

`mesh.r_interface` and `mesh.isotropic_interface` on any other generator are rejected with a located error.

Sliding interface (F-303, ADR 0637): the optional table `[mesh.sliding]` makes the rotor block turn against the stator block
instead of the frozen join. `angular_velocity` (rad/s, default 0) is the rotor's rate about `+z` (the rotor angle after the
time `t` is `angular_velocity t`); `rotor_walls` (`"rotating"`, default, or `"rest"`) says whether the no-slip walls of the
rotor block turn with it (a hub) or are at rest. Every step the rotor block is turned and joined to the stator again (the
sliding interface of F-250, ADR 0216: the rotor faces' swept volumes, an interface mesh flux that closes the geometric
conservation law of the interface slivers, the old flux projected onto the new interface faces). On a patch that holds rotor
faces, `velocity = "fixed"` with value 0 is a rotor wall (its stator faces stay at rest), a non-zero uniform fixed value,
`symmetry` and `zero_gradient` are kept as written; other conditions there are refused. The run must be transient,
`piso` / `pimple` with `time_scheme = "euler"` or, on the annulus and sector pairs, `"bdf2"` (below), laminar or with k-omega SST (below), without energy, scalars, sources, components, particles, body
forces, expression boundary values, a dynamic mesh (other than rotor walls that deform by `[dynamic_mesh.wall_displacement]`), a mesh rotation or adaptive step control; each is a
located error. A run at constant speed can be stopped and continued ([run control](run-control.md#a-run-on-a-sliding-mesh)); one with a motion, the
planar slider or deforming walls writes no restart file and says why. The monitors `sliding_angle`, `sliding_interface_flux`, `sliding_gcl` and `sliding_non_orthogonality` are
written every step, except for a step that diverged (ADR 1410), and a step whose interface faces exceed 70 deg stops the run. Without the table the case is unchanged.

BDF2 on the sliding mesh (F-1047, ADR 1286, ADR 1308): `solver.time_scheme = "bdf2"` runs with `[mesh.sliding]` on the annulus and
sector pairs, laminar or with k-omega SST, with a constant speed or a motion of `[motions]`; the first step is an Euler step. A located error
at `solver.time_scheme`: the planar slider, `[mesh.sliding.radial_inlet]`, `turning_walls`, `[dynamic_mesh.wall_displacement]`, the consistent
correctors, a named motion while any motion of the case has an `angle_expression`, and `"bdf2_bounded"`.

A rotor at rest (F-1257, ADR 1327, ADR 1292): `keep_interface_flux` (a boolean of `[mesh.sliding]`, default `false`). With `true`, a step in which the rotor does not
turn keeps the old flux and its Rhie-Chow defect on the interface faces, and a rotor at 0 rad/s is the run without `[mesh.sliding]`. A turning step is the
same with and without it, but the first one after a rest gets a pressure pulse that grows as `1/dt`. It runs on the annulus and sector pairs with `"euler"` and
`"bdf2"`, laminar or with k-omega SST. A located error at the key: the planar slider, `solver.rhie_chow.step_consistent = true` and `solver.time_advance = "fractional_step"`.

A rotor that turns (F-1289, ADR 1356, ADR 1340): `carry_interface_defect` (a boolean of `[mesh.sliding]`, default `false`). With `true`, every step gives its new interface
faces the old Rhie-Chow defect of the faces they overlap. Together with `keep_interface_flux = true` a rotor that starts smoothly after a rest has no pressure pulse that grows as
`1/dt`. It runs on the annulus and sector pairs with `"euler"` and `"bdf2"`, laminar or with k-omega SST. A located error at the key: the planar slider,
`[dynamic_mesh.wall_displacement]`, `solver.rhie_chow.step_consistent = true` and `solver.time_advance = "fractional_step"`. What it does to the accuracy of a turning run:
[the topic page](dynamic-mesh.md#the-defect-carried-over-a-turning-step-f-1258-adr-1340-the-case-key-f-1289-adr-1356).

A wall at rest beside a turning one in the rotor block (F-1049, ADR 1571): `resting_walls` (a list of patch names of `[mesh.sliding]`, default empty). The interface
is one cylinder, so the end walls of a housing around a disc belong to the rotor block: the disc then turns with `rotor_walls = "rotating"`, and
`resting_walls = ["end_wall"]` holds the end wall at rest in the laboratory frame while the cells slide along it. Name surfaces of revolution about the pair's
axis only; this is not checked. The wall stays a wall for the wall distance and for k-omega SST, whose wall treatment sees the speed relative to the wall at rest, and it does not load the
motion. It runs on the annulus and sector pairs with `"euler"` and `"bdf2"`. A located error at the key: a name that is no patch, that holds no rotor faces or that is no
no-slip wall (`velocity = "fixed"`, value 0), a name in the motion's `force_patches`, `rotor_walls = "rest"`, the planar slider and `[dynamic_mesh.wall_displacement]`.

A sector that equals the full annulus (F-1293, ADR 1357, ADR 1350): `sector_as_annulus` (a boolean of `[mesh.sliding]`, default `false`). With `true`, the periodic faces of a sector
pair get what the same faces have on the full annulus: the non-orthogonal correction, on the side seams the old Rhie-Chow defect, and the convection scheme's own value and gradient (F-1322, ADR 1394). It needs `solver.periodic_partner = "implicit"`, and the two runs
agree with `solver.convection` `"linear_upwind"` (the default), `"quick"`, `"central"`, `"upwind"` or `"blended"`, with a pitch of 90 degrees also with the limited schemes, and, with k-omega SST, `turbulence.periodic_seam.diffusivity = "pair"`; the warning `SV304` names the settings with which they do not. A located error at the key: a pair that is no sector, the lagged partner, `solver.gradient_equations.momentum` and `.pressure`, the consistent correctors
with `non_orthogonal_correctors > 0`, `solver.time_advance = "fractional_step"`, `keep_interface_flux` and `carry_interface_defect`. How near the two runs come:
[the topic page](dynamic-mesh.md#a-sector-that-equals-the-full-annulus-f-1284-adr-1350-the-case-key-f-1293-adr-1357).

k-omega SST on the sliding mesh (F-1046, ADR 1273): `turbulence.model = "k_omega_sst"` runs with `[mesh.sliding]` on the
annulus and sector pairs, of a generator or named, with `pimple` (one k and omega sweep per outer iteration) and here also
with `piso` (one sweep per step). k and omega are carried by the flux relative to the mesh, both wall treatments
(`turbulence.wall_omega`) see the velocity relative to the rotor wall, and the wall distance is computed again every step,
on a sector also to the walls one pitch away. A solved motion is loaded with the eddy viscosity included. The monitor
`sliding_k_flux` is the k flux lost or gained over the interface, relative to the flux through it (rounding only). Every other
turbulence model is a located error, as are SST on the planar slider and a radial inlet whose patch counts as a wall (set its
`turbulence` role to `inlet` or `zero_gradient`).

The optional table `[mesh.sliding.radial_inlet]` (F-1203, ADR 1155; this generator only) makes the patch `inner`, the
rotor's inner wall, a radial inlet: `velocity` (m/s, default 0) along the unit vector `r_hat` of `(x, y, 0)` at each face
centre, set again at the turned face centres every step and before the start. `boundaries.inner.velocity` must be
`"fixed"` (its value is replaced), and `inner` is then no rotor wall. With an outlet on `outer` it is the radial
through-flow of ADR 1123, whose `swirl_max` report over the zone `rotor` stays near zero.

Sliding on a named interface pair (F-1031, ADR 1114): `mesh.sliding.interface` (a string, default empty) names the pair
that slides. With `mesh.source = "file"` it names the one entry of `mesh.interfaces` (F-1030); its rotor block
(the cells of `rotor_zone`) turns at `angular_velocity` about that entry's `axis` through its `origin` against the stator
block, every step rejoined as above, with the same conditions, refusals and monitors as the full annulus, and the cell
zone `rotor` of the run is the rotor block. The entry's own checks and its 70 deg pre-flight run first, at
`mesh.interfaces.<name>`; an unknown name and a second entry are located errors. On a sliding generator the key is empty
or `rotor`, the fixed name of the generator's own pair; another name is a located error. A mesh file without the key is
refused as before. The sector form is in the next paragraph. The axis may point anywhere (ADR 1262); where it is not along x, y
or z, the end planes with `velocity = "symmetry"` are oblique, and a run agrees with the same run about z only with
the default `solver.component_diagonal = "corrected"` and enough outer iterations of `pimple` (`solver.n_outer`).

Periodic sector sliding on a named pair (F-1092, ADR 1231): when `mesh.periodic_pairs` (F-1029) holds a rotational
entry, the named pair is a sector pair and runs the periodic sliding of `annulus_3d_sector_cylindrical_interface` (F-711):
each block must hold a rotational periodic pair whose two patches are in that block (one entry whose patches span both
blocks, or one entry per block), both of one pitch, else a located error at `mesh.interfaces.<name>`; the rotor sector
takes `angular_velocity >= 0` (checked at parse; for the other sense see the sector generator below), is re-imaged one pitch
back whenever its angle passes one (monitor `sliding_image`), and `[mesh.sliding.coincidences]` is accepted as for the sector generator. F-1030's own
checks and its 70 deg pre-flight run on the mesh as read, without its pairs. No key is added.

The pressure equation of the sliding annulus (F-1199, ADR 1154): the optional table `[mesh.sliding.pressure]`, on
`annulus_3d_cylindrical_interface` and on a named full-annulus pair (below). `conservative_non_orth_flux = true`
(default false) takes the face flux of the pressure equation last solved (ADR 1122 D1), so that with `non_orthogonal_correctors > 0` a step's continuity is the residual
of its last pressure solve; it is refused with the gradient options of the pressure equation, the coupled non-orthogonal
correction, the pressure fallback, the consistent correctors and an immersed body. `turning_walls` (patch names, default
empty) lists stator walls at rest whose surface turns in itself (`velocity = "moving_wall"`, `velocity_value` 0,
`wall_rotation_rate` about `wall_rotation_axis` through `wall_rotation_origin`, usually with `wall_velocity_projection =
"tangential"`): their pressure gradient is that of the wall's centripetal acceleration (ADR 1122 D2) in place of a zero
normal gradient. A name that is not a patch, a patch with rotor faces or another velocity condition is a located error.
On a named interface pair (`mesh.sliding.interface`, F-1031), which runs as the full annulus, the table is accepted and
acts in the same way (ADR 1154 addendum 4). Beside a solved motion (`mesh.sliding.motion`) a turning wall keeps its constant
rate, unless the motion's `force_patches` names it (F-1224, ADR 1263): it is then on the shaft, takes the motion's speed of
the end of each step for its velocity and its pressure gradient, and loads the motion with its fluid torque, as
`force_patches = ["inner", "outer"]` does with the hub and the outer wall. Its `wall_rotation_rate` must then be 0 and its
wall axis the pair's. Without the table the case is unchanged; with it at its defaults the run and the case hash are unchanged.

`annulus_3d_sector_cylindrical_interface` (F-711, ADR 0646): the same rotor and stator blocks cut to a sector of
`sector_angle` degrees (strictly between 0 and 180, required), `nx` and `nx_right` chords around, both of the same pitch,
joined on the cylinder `r = r_interface` by the periodic join of F-304 (ADR 0629). Patches `inner`, `outer`, `zmin`, `zmax`,
the rotationally cyclic pair `theta_min` / `theta_max` (no boundary entry is needed) and the coupled pair `sliding_wrap_a` /
`sliding_wrap_b` that carries the part of the rotor beyond the stator's seam (empty in the frozen join). Cell zone `rotor`,
`grading`, `isotropic_interface` and the 70 deg pre-flight as above. Without `[mesh.sliding]` it is a frozen-rotor sector.
With `[mesh.sliding]` the rotor sector turns against the stator sector any number of pitches (`angular_velocity >= 0`):
every step the joined mesh is built at the turned angle reduced to one pitch, and when the angle passes a whole pitch the
rotor is re-imaged one pitch back (ADR 0634); the monitor `sliding_image` counts the pitches taken off. The rotor's walls
get their wall velocity in the rotor's image; a non-zero fixed value on a patch with rotor faces must be axial (the only
uniform vector periodic under the pitch rotation); the other conditions and refusals are those of the full annulus. Over two
pitches the sector run stays within 1.2e-2 of the full-annulus run of the same pair (ADR 0646). A step that lands on a coincidence of rotor and
stator nodes is not coupled on the sector path by default for a flow without the symmetry of the node sets (ADR 0640); the
optional table `[mesh.sliding.coincidences]` with `coupled = true` (F-730, ADR 0654; default false) couples it through
`periodic_sliding_step_coupled` (ADR 0641) and writes the monitor `sliding_flux_residual` (the remapped old flux's
divergence); off coincidences the run is the same bit for bit. The full annulus is coupled at coincidences always (F-710) and
refuses the table. Without the table, choose the step so that the turned angle avoids multiples of the coincidence spacing.

A sector, of the generator or named, turns backwards by a motion (F-1327, ADR 1398): `mesh.sliding.motion` with an
`angle_expression` or a solved motion, over any number of pitches and with any reversals; the run is the mirror image of the
run of the mirrored geometry that turns the other way. The constant `angular_velocity` is refused below zero; write the speed of
-2 rad/s as `angle_expression = "-2 [rad/s] * t"`, which runs with `time_scheme = "euler"`. `sliding_image` is then negative: it
counts the whole pitches towards zero. In one step the rotor may pass one image at most, and its angle must be finite; a run stops at
the step that breaks this. With a constant speed, a prescribed motion or the planar slider, and a fixed `solver.dt`, it is known before the
run: where the first step already breaks it, the case is refused at the key that gives the motion; where a later one of the first
100 000 steps does, the warning `SV307` names the step and time at which the run would stop, and how to avoid it, and the run starts.

Two faults of earlier versions, both mended by F-1327, stopped runs that only turned forwards. "Interface pre-flight: no interface faces":
a step ended on a whole pitch, or on a whole period of the planar slider, and rounding put the angle just below it, as happens where a whole
number of steps makes a pitch; sectors since F-711 (2026-11-16), the slider since F-729 (2026-12-05). An index error with
`time_scheme = "bdf2"` on a sector, at a step into the next image, for a few step sizes that are a simple fraction of the pitch (3/80 or
7/160 of it), since F-1047 (2026-12-22). A run that ended was not touched by either; its result stays the same, bit for bit.

Planar periodic slider (F-729, ADR 1035): `[mesh.sliding]` on `mesh.generator = "box_2d"` with `periodic_x = true` cuts the
periodic channel at `y = ly / 2` into a slider (the upper half, `nx` x `ny / 2` cells, cell zone `rotor`) and a stator (the
lower half) of the same period `lx`, joined through the planar periodic join of F-304 (patches `xmin` / `xmax` cyclic,
`ymin` the stator's wall, `ymax` the slider's wall, `frontAndBack`, and the wrap pair `sliding_wrap_a` / `sliding_wrap_b`).
The optional table `[mesh.sliding.planar]` sets `slide_velocity` (m/s, at least 0, default 0: the slider's velocity along
`+x`) and `stator_nx` (the stator's cells along `x`, default 0 = `nx`). Every step the joined mesh is built at the turned
offset `slide_velocity t` reduced to one period, and when the offset passes a whole period the slider is re-imaged one
period back (ADR 0634); the monitors are `sliding_offset` (in place of `sliding_angle`) and `sliding_image`. With
`rotor_walls = "rotating"` a `ymax` wall moves with the slider (its velocity is the same vector in every image); a non-zero
fixed value there is kept as written. `ny` must be even, `grading` 1, `wall_layers` 0, `periodic_y` false and
`angular_velocity` 0; `[mesh.sliding.coincidences]` is refused, so choose the step so that the offset avoids the node
coincidences of the two halves. `[mesh.sliding.planar]` on any other generator is a located error. Without
`[mesh.sliding]` a `box_2d` case is unchanged.

`annulus_3d_sector` (ADR 0116): `annulus_3d` cut to a sector `0 <= theta <= sector_angle` (degrees, strictly between 0 and
360, required), `nx` chords around, `ny` radial (`grading` as `annulus_3d`), `nz` axial, height `lz` from z = 0. Patches
`inner`, `outer`, `zmin`, `zmax` and the rotationally cyclic pair `theta_min` / `theta_max` (rotation `sector_angle` about
z; no boundary entry is needed for the pair).

Every face is planar (chord rectangles on the walls), so an `mrf` zone with `cyclic_seams = true` is accepted and its frame
flux closes per cell to round-off. `annulus_3d_sector` is an empty sector (no blade): an MRF zone on the bladed
`axial_fan_sector` passage stays refused at the blade wall.

Errors: `r_out <= r_in` is a located error at `mesh.r_out`, a missing or out-of-range angle at `mesh.sector_angle`.
`mesh.sector_angle` on any other generator is rejected.

### Swept pipe (`mesh.generator = "pipe_sweep"`, F-235)

An all-hex circular pipe of radius `r_out` and length `lz` along z: an `nx` x `nx` Cartesian core (half-width
`core_fraction * r_out`, default 0.5, range 0.2-0.8) inside an O-grid of `ny` rings, swept in `nz` axial layers
(`nx` odd is typical; `nx` = core cells per side). `mesh.grading != 1` grades the rings toward the wall.

Patches: `inlet` (z = 0), `outlet` (z = lz), `wall`. With `mesh.periodic_z = true` the end patches become a cyclic pair for
fully developed flow (use `physics.body_force`).

The cross-section is an inscribed polygon of polygon, see `docs/meshing.md` for the discrete volume and area deficit.

Use `solver.non_orthogonal_correctors = 2`: the core-to-ring corners reach about 35 degrees of non-orthogonality. With the
default SIMPLEC the corrector diverges on this mesh for nz >= 4 (axial mode); set
`solver.simplec_non_orthogonal_compensation = true` (below) to converge it (ADR 0050).

```toml
[mesh]
generator = "pipe_sweep"
nx = 17
ny = 12
nz = 8
r_out = 1.0
lz = 1.0
core_fraction = 0.5
periodic_z = true
```

`mesh.periodic_z` and `mesh.core_fraction` on any other generator are rejected with a located error.

### Axial-fan periodic sector (`mesh.generator = "axial_fan_sector"`, F-133 partial, ADR 0065)

One blade passage of an axial fan as an all-hex periodic sector of angle `2 pi / n_blades`. Settings are in the nested section
`mesh.fan` (hub and tip station with linear variation; angles in degrees; every key has a default, the defaults describe the
five-bladed test fan of the ADR).

Geometry keys: `n_blades`, `r_hub`, `r_tip`, `tip_clearance`, `axial_extent`, `z_le_root`, `family` (`naca4` | `circular_arc`),
`hub_` and `tip_` `chord`, `stagger`, `camber`, `thickness`, `sweep`, `lean`, and `camber_pos`.

Optional station lists (ADR 0075): `station_radius` (first value `r_hub`, last `r_tip`, strictly increasing) with
`station_chord`, `station_stagger` (deg), `station_camber`, `station_thickness` of the same length and the optional
`station_camber_pos`, `station_sweep`, `station_lean` (empty = `camber_pos`, 0, 0). When `station_radius` is not empty they
replace the `hub_`/`tip_` values and the blade varies linearly between neighbouring stations. Unequal lengths are located
errors on `mesh.fan.station_<name>`, station errors of the library on `mesh.fan.station_<name>[i]`.

Mesh keys:

- `n_up`, `n_chord`, `n_down`: axial cells
- `n_side`: pitchwise cells from the seam to the blade
- `n_mid`: across the blunt edge faces
- `n_span`, `n_gap`: radial cells in the blade span and the tip gap
- `n_bl` and `growth`: boundary-layer cells of exact geometric growth on every wall
- `first_cell_height` (or, when 0, `y_plus`, `ref_speed`, `nu` for a flat-plate estimate)
- `trunc_le`, `trunc_te`: chord fractions cut off by the flat blunt edge faces
- `include_blade`: false = empty passage
- `span_grading` (`h_slit` only, ADR 1365): `geometric` (the default) lets the span cells between the wall layers grow by one ratio
  up to mid-span; `capped` stops them at 1.5 times their mean. The default passage then goes from skewness 7.57 and 73.4 degrees
  to inside the limits of SV102 and SV101 with the same cell count, wall layers and smallest cell (docs/meshing.md). Refused with `c_grid`.
  It does not cure the angle of a strongly staggered blade: a 120 mm fan with 40 to 78 degrees of stagger stays near 80 degrees
- `rear_z` (ADR 1563, off by default): the hub ends at z = `axial_extent`, and a duct goes on behind it. Each entry is a distance
  [m] behind that plane, growing; `rear_radius` is the casing radius there, for example of a diffuser, and the last point is the
  new outlet. Needs also `shaft_radius` (between 0 and `r_hub`), `n_rear` (axial cells) and `n_shaft` (radial cells from the hub
  radius to the shaft, at least `2 n_bl + 1`). Works with every `topology` and adds the wall patches `hub_end` and `shaft`, which
  need a `[boundaries]` entry like `hub`. A casing steeper than 45 degrees is refused

Patches: `inlet` (z = 0), `outlet`, `hub`, `shroud`, `blade`, and the cyclic rotational pair `seam_lo` / `seam_hi` (no boundary
entry is needed for the pair). Cell zone: `rotor` (all cells).

Errors in the geometry or the mesh controls carry the path `mesh.fan.<name>` (for example `mesh.fan.stations[1].chord`).
Where the wall layers do not fit the tip gap, the error at `mesh.fan.n_gap` names a `first_cell_height` that fits, or the largest
`n_bl` that does, and the y+ it gives when the case has a rotating frame and a RANS model (F-1325, ADR 1399); `rcfd check` says the same.

The absolute-formulation `mrf` source is refused on this mesh (blade and seam faces are not surfaces of revolution; with
`cyclic_seams = true` the seams are accepted but the hub and shroud faces are not, ADR 0113); use `rotating_frame`.

This is a lower-fidelity mesh with blunt blade edges that misses the registered quality gates; it is NOT validated for fan
performance prediction (docs/meshing.md). Example: `cases/axial_fan_sector/axial_fan_sector.toml`.

`mesh.fan.topology` (`h_slit`, the default, or `c_grid`, ADR 0068) selects the passage mesh. `c_grid` is a body-fitted C-grid
that keeps the true blade edges (rounded leading edge, closed trailing edge) and has exact boundary-layer stacks along the
blade normal. It uses the keys above except `n_mid`, `trunc_le` and `trunc_te` (ignored), and adds:

- `n_nose`: cells from the leading edge to each seam corner; `n_nose + 2 <= n_chord`
- `n_core`: cells across the blade thickness in the tip gap
- `front_gap`: distance of the front edge of the leading-edge fan ahead of the leading edge, in local chords

Unfittable controls give located errors on `mesh.fan.<name>` (a folded leading-edge fan reports `mesh.fan.front_gap`; a tangled
cell family that the fold check does not see reports `mesh.fan.mesh` with the block, indices and layer). The generator is not
robust against arbitrary control changes: most neighbouring combinations of `n_nose`, `n_side` and `n_chord` fold
(docs/meshing.md). Example: `cases/axial_fan_cgrid/axial_fan_cgrid.toml`.

`mesh.fan.c_grid_construction` selects how the `c_grid` lines are placed:

- `pursuit` (the default): the construction above.
- `smoothed` (ADR 0072): relaxes every layer with an elliptic (Winslow) smoother whose seams are periodic interior lines, takes
  the far grid of the thin end-wall layers from a remapped radius so it does not rotate between them, and falls back through a
  fixed chain of weaker settings when a layer would fold. The blade stacks stay exact.
- `camber_seam` (ADR 0079): `smoothed` with seams that follow the camber line inside the chord and the wake downstream (for
  high-solidity hubs whose wake leaves straight seams, as FAN-01), a tip-gap first height fitted to the gap, a radial filter of
  the far grid between layers and two Laplace-start fallback steps. It refuses controls outside its documented range with a
  located error (`0.15 <= n_nose / n_chord <= 0.375`, `max(8, n_bl + 6) <= n_side <= 2 n_chord`, `0.15 <= front_gap <= 1.0`).
- `camber_seam_h` (ADR 0083): `camber_seam` with a second local untangling after the in-plane smoothing and blade wall stacks
  whose wall-normal (not in-plane) thickness is `h1 g^q` on a leaning blade. It checks the same range as `camber_seam`.
- `offset_seam` (F-1300, ADR 1368): for a strongly staggered blade such as a 120 mm computer fan. The periodic seams match with an
  offset along the blade, chosen from pitch and stagger, and the wake strip ends inside the domain (`n_down` is split between it and
  an outlet block). `front_gap` is ignored, `c_grid_grading` must stay `capped`, `n_side` must be at least `n_bl + 2` and `n_down` at
  least 2. A blade on which no offset helps is refused at this key. The quality depends on the counts: see docs/meshing.md.
- `offset_seam_refinable` (F-1347, ADR 1422): `offset_seam` with other rules for the placement of the nodes. Its largest angle is
  smaller and does not grow as the mesh is refined. Options and refusals are those of `offset_seam`.
- `offset_seam_settled` (F-1375, ADR 1466): `offset_seam_refinable` with its nodes placed to rounding, so that Windows and Linux make
  the same mesh. The nodes of the other two differ between the systems, those of `offset_seam` even in the largest angle. Options
  and refusals are those of `offset_seam`. Take this one for a new study, and the other two to repeat a recorded result (ADR 1470). It also builds fine
  meshes with a large `n_side` that the other two refuse as folded (ADR 1549).

`mesh.fan.c_grid_grading` (experimental, ADR 0181, not accepted):

- `capped` (the default): as above
- `radial_geometric`: span layers `h1 rho^min(k, n_span - 1 - k)` with one solved ratio, no stack-to-middle jump
- `wake_geometric`: wake axial cells with one solved ratio from the trailing-edge spacing, no cap
- `radial_wake_geometric`: both

Which one to take (ADR 1367): for a blade that fits between straight seams, `smoothed`. It takes the default passage from 79.6 to
56.7 degrees and the shipped example from 79.7 to 53.8, inside SV101 and SV102, with the same cells and wall layers. `pursuit` stays
the default so that earlier cases keep their mesh. Where the wake leaves the straight seams (`mesh.fan.n_down` is refused), as on
a 120 mm computer fan, `camber_seam_h` builds some blades, but no construction whose seams match node by node gets the angle much below the stagger there;
`offset_seam` does.

Measured quality and robustness are in docs/meshing.md.

### Boundary-layer inflation (`mesh.wall_layers`, F-108)

For `box_2d` and `channel_2d` the y direction can carry geometric wall layers:

| Key | Default | Meaning |
| --- | --- | --- |
| `wall_layers` | 0 | number of inflation layers (0 = off) |
| `first_layer_height` | 0 | height of the wall-adjacent cell; 0 = derive from `target_y_plus` |
| `target_y_plus` | 0 | y+ of the wall-adjacent cell centre: `h1 = 2 y+ nu / u_tau` |
| `layer_growth` | 1.2 | ratio of successive layer heights |
| `layer_walls` | `both` | `both` (needs an even `ny`) or `lower` |
| `layer_u_tau` | 0 | friction velocity for `target_y_plus`; 0 = flat-plate estimate from `layer_reference_velocity` and `layer_reference_length` (White Cf = 0.455/ln^2(0.06 Re_x)) |

After the layers the remaining cells grow smoothly (ratio solved so that the sizes fill `ly`).
Impossible stacks (too many layers, layers thicker than the domain, no height information) are
rejected with located diagnostics. Block meshes only: inflation on unstructured wall patches is
not implemented.

### Mesh transform (`[mesh.transform]`, ADR 0155)

An optional table that rotates the mesh of every source (generator or file) after it is built or read, and after
`mesh.scale`. A case without the table is exactly as before (its settings, written text, hash and mesh are unchanged).

| Key | Default | Meaning |
| --- | --- | --- |
| `rotate_z_deg` | 0.0 | rotation of the mesh about the axis parallel to z through `rotate_origin`, in degrees, a plain number (a unit string is refused: `"-4 deg"` would be read in radians); range [-360, 360]; positive = counter-clockwise seen from +z (x to the right, y up); 0 or a multiple of 360 = no rotation, the mesh is bit-identical |
| `rotate_origin` | `[]` (the origin) | a point `[x, y, z]` of the rotation axis, in m (unit strings such as `"25 cm"` are accepted) |

Only the points move: the cells, faces, patches, zones and their order stay as they are, and every derived quantity
(face areas and normals, cell volumes and centres, wall distance, non-orthogonality) is computed from the rotated points
as for any mesh. The z coordinate is copied unchanged, so a 2D mesh stays 2D.

Nothing else in the case turns: velocities, force and report directions, gravity and body forces stay in world coordinates
by intent. Settings that place something relative to the geometry stay in world coordinates too. `rcfd check`,
`rcfd validate`, `rcfd run` and `--check-only` warn about each of them with the rule id `MT101` (warning, category mesh)
while the rotation is not 0:

- a point, origin, position, centre, box, normal or axis given in the settings (outside `mesh`: sample lines and planes, VOF
  regions, actuator disks, particle injections, dynamic-mesh bodies, ...)
- probe and moment reports
- post-processing samples
- `rotating_frame` and `mrf` sources
- a rotating wall (`wall_rotation_rate`)
- expressions and profile tables in x, y or z
- `dynamic_mesh`
- the mixing plane
- a geometric `decomposition`

Periodic pairs: a translational pair stays matched (its shift is taken from the rotated patches). A rotationally
periodic pair (`annulus_3d_sector`, `axial_fan_sector`, imported cyclic patches with a rotation) only allows a rotation
about its own axis, else the mesh is refused with a located error at `mesh.transform.rotate_origin`.

**How to set the angle of attack** of an aerofoil (chord 1 along +x, leading edge at the origin), two equivalent ways:

* Rotate the mesh, keep the flow along +x (lift along +y, drag along +x): the aerofoil turns nose up, which is clockwise
  seen from +z, so `rotate_z_deg = -alpha`, about the quarter chord:

  ```toml
  [mesh.transform]
  rotate_z_deg = -4.0                # alpha = 4 degrees
  rotate_origin = [0.25, 0.0, 0.0]

  [boundaries.farfield]
  velocity = "freestream"
  velocity_value = [1.0, 0.0, 0.0]

  [reports.cl]
  type = "force_coefficient"
  patch = "airfoil"
  direction = [0.0, 1.0, 0.0]
  ```

* Rotate the flow, keep the mesh: `initial.velocity` and the far-field `velocity_value` = `(cos alpha, sin alpha, 0)`,
  lift direction `(-sin alpha, cos alpha, 0)`, drag direction `(cos alpha, sin alpha, 0)`: four settings that must
  agree. A study can sweep the angle of the first form with one parameter (`study.parameters.<n>.path =
  "mesh.transform.rotate_z_deg"`). The example project `example-projects/wind-tunnel` has both forms at 4 and 2 degrees
  (`naca0012-aoa4.toml`, `naca0012-aoa4-rotated.toml`, ...) with their runs.

### Periodic pairs of a mesh file (`[mesh.periodic_pairs.<name>]`, F-1029, ADR 1021)

The optional table `mesh.periodic_pairs` makes two patches of a mesh file or recipe (`mesh.source = "file"`) a periodic
pair, for a mesh whose file does not pair them (a Gmsh file without `$Periodic`, a mesh written without its pair). Each
entry `mesh.periodic_pairs.<name>` names one pair; the entries are made in name order, after `mesh.scale` and before
`[mesh.transform]`, so their points and offsets are in the coordinates after the scale. A case without the table is
exactly as before (its settings, written text, hash and mesh are unchanged), and the key is refused on a generator, which
makes its own pairs (`mesh.periodic_x`, `mesh.periodic_y`, `mesh.periodic_z` or its fixed pairs).

| Key | Default | Meaning |
| --- | --- | --- |
| `a` | empty | the patch whose faces are mapped onto `b` |
| `b` | empty | the partner patch |
| `type` | `"rotational"` | `rotational`: `b` is `a` rotated by `angle` about `axis` through `origin`; `translational`: `b` is `a` shifted by `offset` |
| `origin` | `[]` (the origin) | a point `[x, y, z]` of the rotation axis, in m (rotational) |
| `axis` | `[]` | the rotation axis `[x, y, z]`, any length but zero (rotational; required) |
| `angle` | 0.0 | the rotation from `a` to `b` in degrees, right-handed about `axis`, a plain number (a unit string is refused); not 0, below 360 in size (rotational) |
| `offset` | `[]` | the shift `[x, y, z]` from `a` to `b`, in m (translational; required, not zero) |
| `tolerance` | 0.0 | the largest mismatch of the mapped face centres accepted, in m; 0 = the solver's own matching tolerance `1e-6 max(shift, V^(1/3))`; a larger value is refused |

Before the pair is made its faces are matched as the solver matches them: each face centre of `a`, mapped by the
transform, must have a face centre of `b` within the tolerance, and each face centre of `b` one of `a`, one to one, with
equal face counts. A pair that does not match is refused before the run, at `mesh.periodic_pairs.<name>`, with the worst
mismatch in m, the tolerance, and the place: the face centre, the patch and the face's index in it. A patch that is not in
the mesh (`mesh.periodic_pairs.<name>.a` or `.b`; the message lists the patches), that the mesh file already pairs, or that
two entries name is refused too. The pair is made by `Mesh::set_periodic_rotation` (rotational, with the angle in radians)
or by `Mesh::set_periodic` both ways (translational), so a sector written to a file without its pair and paired by the key
with the generator's axis and angle is the generator's mesh bit for bit; the solver's periodic coupling, including the
implicit rotational partner of ADR 0664 (`PimpleSettings::rotational_periodic_implicit`), treats such a pair as any other.
An `annulus_3d_sector` of 40 degrees written without its pair is paired by an entry with `a = "theta_min"`,
`b = "theta_max"`, `axis = [0.0, 0.0, 1.0]`, `angle = 40.0`.

### Interface pairs of a mesh file (`[mesh.interfaces.<name>]`, F-1030, ADR 1111)

The optional table `mesh.interfaces` joins the rotor and stator blocks of a mesh file or recipe (`mesh.source = "file"`)
through the frozen non-conformal cylindrical join of `annulus_3d_cylindrical_interface`. Each entry
`mesh.interfaces.<name>` splits the mesh into the rotor block, the cells of a cell zone, and the stator block, every other
cell, and joins the rotor block's interface patch to the stator block's on a cylinder about the axis; the entries are made
in name order, after `mesh.scale` and `mesh.periodic_pairs` and before `[mesh.transform]`. A case without the table is
exactly as before, and the key is refused on a generator, which joins its own blocks.

| Key | Default | Meaning |
| --- | --- | --- |
| `rotor_zone` | empty | the cell zone of the rotor block |
| `rotor_patch` | empty | the rotor block's interface patch |
| `stator_patch` | empty | the stator block's interface patch |
| `origin` | `[]` (the origin) | a point `[x, y, z]` of the cylinder's axis, in m |
| `axis` | `[]` | the cylinder's axis `[x, y, z]`, any length but zero (required) |

The two blocks must share no node: blocks that do (a conformal interface) are refused at `mesh.interfaces.<name>` with the
number of shared nodes and the place of the first. Each block keeps the mesh's order of its cells, faces, points and
patches; the rotor cells come first in the joined mesh, and the cell zones are kept. A joined interface whose faces are
more than 70 degrees non-orthogonal is refused before the run with the message of ADR 0112. A zone, patch or periodic
patch that does not fit is refused at its key. The generator's two blocks written to one file, with a zone `rotor` and the
interface patches `rotor_side` (the rotor's outer wall) and `stator_side` (the stator's inner wall), are joined by an entry
with `rotor_zone = "rotor"`, `rotor_patch = "rotor_side"`, `stator_patch = "stator_side"`, `axis = [0.0, 0.0, 1.0]` into the
generator's mesh. The frozen join of a sector pair is not covered. `mesh.sliding.interface` makes the pair slide, sector pairs
included (F-1031, F-1092; see "Sliding on a named interface pair" above).

### Cell zones excluded from the flow (`[mesh.exclude]`, F-1119, ADR 1281)

The optional table `[mesh.exclude]` removes cell zones from the mesh before the run, for a region the flow does not enter (a
solid body, a void) that the mesh file fills with cells. `mesh.exclude.zones` lists their names; an empty list, or no table,
solves the whole mesh.

```toml
[mesh]
source = "file"
file = "meshes/fan.msh"

[mesh.exclude]
zones = ["hub"]

[boundaries.hub]
velocity = "fixed"
```

The faces between a kept and a removed cell become a patch named after the zone, of kind wall, which needs its `boundaries`
entry like any other patch; without it the run is refused at `boundaries.<zone>`. A cell in two listed zones belongs to the
first. The zone itself is then gone: a source or a solid that names it is refused. Old patches, cell zones, face zones and node
sets are kept without the removed cells and dropped when nothing is left of them. The reduction comes after `mesh.scale`,
`mesh.periodic_pairs` and `mesh.interfaces` and before `[mesh.transform]`, for a mesh file and a generator alike.

Refused at `mesh.exclude.zones`, with the zone named: a zone the mesh does not have or that has no cell, a name listed twice, a
zone with the name of a patch, zones that leave no cell or cut a connected part of the mesh into pieces (cells connect through
faces and periodic pairs), a zone on one patch of a periodic pair without the matching cells on the other, and the key together
with `[mesh.sliding]`, `[mesh.overset]`, `[mesh.adapt]`, `dynamic_mesh.enabled` or `[cosim]`.

An entry can still name what is no longer there. `validate_case` reports VC261 at a pair or coupling with an excluded side
(`mesh.periodic_pairs`, `mesh.interfaces`, `mixing_plane`, `solids`) and VC265 at a `boundaries` entry or a source on an excluded region
([ADR 1301](adr/1301-f1118-registration-checks-of-region-participation.md)); each message names the excluded zone.

### Solution-adaptive steady runs (`[mesh.adapt]`, F-342, ADR 0262)

The optional table `[mesh.adapt]` runs the adaptive loop of `rcfd_fv::adaptive` (ADR 0242, criteria of ADR 0247): a
steady `simple` / `simplec` solve on a lattice of the case's box mesh, then, `cycles` times, an indicator of the solution,
marks, a refinement with hanging nodes (2:1 balanced), the transfer of the velocity and pressure to the new mesh and a
new solve. Writing the table (even empty) turns it on; a case that does not write it keeps its text, its hash, its mesh
and its results. An empty table is ADR 0242's adapted cavity: 2 cycles, level 2, 40 percent of the cells per step by
`|grad U| h`. `cases/cavity/adapt_re100.toml` is that cavity (24 x 24 base, 2799 cells at the end).

| key | default | meaning |
| --- | --- | --- |
| `cycles` | 2 | adaptation steps (`cycles + 1` solves; 0 = one solve on the lattice) |
| `max_level` | 2 | finest level (1 to 10): a base cell is split at most this often along each refined axis |
| `marking` | `"fixed_fraction"` | `fixed_fraction`: refine the `ceil(refine_fraction N)` cells with the largest indicator; `target_count`: refine towards `target_cells` on a geometric schedule (ADR 0247 D2) |
| `refine_fraction` | 0.4 | fraction marked per step (0 to 1) |
| `target_cells` | 0 | cell count of the last step; needed (> 0) with `target_count` |
| `indicator` | `"velocity_gradient"` | `velocity_gradient` = the norm of grad U times the cell length h; `velocity_gradient_unscaled` = the norm of grad U; `edge_length` = the variation of `U` along the cell edges weighted by the cell measure to the power `(r - 1) / d` (ADR 0247 D3) |
| `edge_length_exponent` | 1.0 | `r` of `edge_length` (`1 + d/2` equidistributes the `L2` norm) |
| `register` | `""` | a register name (`[registers.<n>]`, not of type `field`) that confines or drives the refinement |
| `register_use` | `"confine"` | `confine`: marks outside the register are dropped; `refine`: every register cell below `max_level` is refined |
| `balance` | true | 2:1 balance of the refinement |
| `transfer` | `"linear"` | refined cells take the parent value plus its gradient (`linear`) or the parent value (`injection`) |
| `max_iterations` | 20000 | iterations per solve |
| `tolerance` | 1e-7 | a solve stops when the largest velocity change of an iteration is below it and the continuity error below 1e-6 |

The lattice is the mesh of `mesh.generator = "cavity_2d"`, `"box_2d"` or `"box_3d"` (same points and patches, cells in
the lattice's order; 2-D meshes are refined in x and y, `box_3d` in all three directions), or a mesh file that
`build_mesh` wrote for one of them (F-1095, ADR 1364). Such a file records its base lattice (`provided/lattice`) beside its
recipe. The run rebuilds the lattice from the recipe; the record, and the case's mesh bit for bit, must agree with it, so a file
without the record, with one that does not fit, or whose mesh is scaled, paired or changed is a located error at `mesh.source`.
The run gives the bits of the generator case. It changes its mesh in memory only: the file and its records stay as they
are, and the adapted mesh, which the results carry, records no lattice. The mesh must be uniform (no `grading`, `wall_layers`, periodic pairs, `[mesh.box_3d] section` other than `"box"` or
mesh rotation), the flow laminar with constant properties: turbulence, energy, scalars, sources, components, rheology,
properties, user functions, velocity expressions, catalogue conditions, moving meshes, particles, body forces and the
steady-solver options that the loop's solver would not carry (`linear_upwind_limiter`, `periodic_gradient`,
`velocity_correction`, `simplec_boundary_compensation`, `pressure_interpolation`, the pseudo-time keys, `residual_norm`,
`initial.method` other than `uniform`) are located errors, as are `[convergence.*]` conditions
(each solve of the loop stops by `tolerance`; `solver.max_iterations` is not used). Reports are evaluated on the final
mesh. The run is one step for the run-control driver: `rcfd run` writes the final mesh's solution, one monitor row and
the stop reason with each solve's cells and iterations; the run cannot be checkpointed.

### Overset component (`[mesh.overset]`, F-312, ADR 1163)

The optional table `[mesh.overset]` adds one overset (chimera) component to the static mesh of `mesh.generator =
"box_2d"` and runs the overset coupling of F-134 ([ADR 0219](adr/0219-f134-registration-overset-coupling-of-a-moving-component-mesh.md)):
the component is an O-grid about a circular cylinder (the generator `cylinder_ogrid`, of the background's depth `lx / nx`)
that moves rigidly over the background; every step the background cells whose centres lie within `hole_radius` of the
component's axis are holes, the cells around the hole and the component's outer ring are interpolated from the other
mesh, and one offset of the background fringe pressures keeps the mass of the domain. Writing the table (even empty)
turns it on; a case that does not write it keeps its text, its hash, its mesh and its results.

| key | default | meaning |
| --- | --- | --- |
| `n_theta`, `n_r` | 64, 16 | cells of the O-grid around the cylinder and along the radius (`n_theta >= 3`, `n_r >= 2`) |
| `r_in`, `r_out` | 0.5, 1.0 | radius of the cylinder and outer radius of the O-grid (m) |
| `grading` | 1 | ratio of the last to the first radial cell; 1 = uniform |
| `hole_radius` | 0.75 | background cells within this distance of the component's axis are holes (`r_in < hole_radius < r_out`) |
| `centre` | `[]` (origin) | the component's axis at `t = 0` (m) |
| `velocity` | `[]` (at rest) | constant translation velocity (m/s) |
| `angular_velocity` | 0 | turn about +z through the component's axis (rad/s) |

The run's mesh is the background followed by the component, whose patches are `c_cylinder`, `c_farfield` and
`c_frontAndBack`. Write `[boundaries.c_cylinder]` with `velocity = "fixed"` (value 0): it is a wall that moves with the
component; `[boundaries.c_farfield]` takes any condition, its values are interpolated. The flow is transient, laminar,
constant-property `piso` with `time_scheme = "euler"`, convection `upwind`, `central` or `blended` and no non-orthogonal
correctors; periodic backgrounds, a mesh file, a dynamic mesh, `[mesh.sliding]`, `[mesh.adapt]`, the models and sources
refused with `[mesh.sliding]` and restart files are located errors. A step whose component leaves the background, or
whose hole cell is uncovered, stops the run with the library's message. The monitors `overset_holes`,
`overset_fringes`, `overset_changed` (cells whose kind changed), `overset_delta` (the pressure offset) and
`overset_unconverged` are written every step. The mesh preview, case facts and refine tools show the background only.

## `compressible` and `solver.algorithm = "compressible"`

Selecting the algorithm switches to the explicit density-based Euler solver (no viscosity, no heat conduction). Settings:

- `flux`: `rusanov`, `roe`, `hllc`, `ausm_plus`
- `reconstruction`: `first_order` or a TVD limiter name
- `rk_order`: 1 to 3
- `cfl`: 0.01 to 1, default 0.4
- `gamma`, `gas_constant`
- `mode`: `transient` to `solver.end_time`, or `steady` marching until the largest relative density change per step is below
  `steady_tolerance`

Initial condition `compressible.initial`: `mode = uniform` uses `left` everywhere;
`mode = riemann` uses `left` for coordinates below `split_position` along `split_axis` (x, y or
z) and `right` above. Each state has `density`, `velocity` (vector) and `pressure`.
`mode = expression` (F-330, ADR 1429) takes the field at the cell centres from expressions of x, y and z:
`compressible.initial.density_expression`, `compressible.initial.pressure_expression` and
`compressible.initial.velocity_expression_x` (`_y`, `_z`), each with the dimension of its quantity; where one is empty,
`left` holds. The expressions may use the named expressions of the case.

Boundaries: `compressible_bc` = `auto` | `slip` | `extrapolate` | `fixed` | `total_inlet` | `pressure_outlet` |
`farfield` | `nonreflecting` (these four are the characteristic conditions of ADR 0006, below) | `impedance` |
`mass_spring_damper` (the acoustic walls below) | `mass_flow` (ADR 1671, below). `auto` keeps the solver
default by mesh patch kind: outlet patches extrapolate, all others are slip walls. `fixed` needs `density_value`,
`pressure_value` (positive) and optionally `velocity_value` (`temperature_value` may replace `density_value`).

The mesh generator `wedge_2d` (`ramp_start`, `ramp_angle`, plus `lx`, `ly`, `nx`, `ny`) builds the compression-ramp domain.

Characteristic conditions (`docs/adr/0006-compressible-boundary-conditions.md`; one-dimensional
characteristics normal to the face, a boundary face state whose physical flux is used):

| `compressible_bc` | keys | meaning |
|---|---|---|
| `total_inlet` | `total_pressure_value` [Pa], `temperature_value` (total, K), `flow_direction` (vector; empty or zero = against the patch normal) | subsonic inflow; the outgoing invariant `u_n + 2a/(gamma-1)` comes from the interior, `p0`, `T0` and the direction are imposed. Uses `compressible.gas_constant`. |
| `pressure_outlet` | `pressure_value` | static pressure on subsonic outflow; supersonic outflow (normal Mach >= 1) extrapolates. |
| `nonreflecting` | `pressure_value`, `reflection_value` (sigma in [0, 1], default 0.02) | pressure outlet relaxed toward `pressure_value`; sigma 1 = `pressure_outlet`, sigma 0 = no pressure imposed. Only normally incident waves; waves slower than `dx/(sigma a)` are reflected (a 0.03-wide pulse on 400 cells: reflected/incident 0.94 for sigma 1, 0.46 for 0.02, 0.078 for 0.002, 0 for 0). |
| `farfield` | `mach_value`, `flow_angle` (degrees from +x towards +y), `pressure_value`, `temperature_value` (static) | Riemann-invariant free-stream boundary with inflow/outflow and supersonic switching. No vortex correction for lifting bodies. |
| `mass_flow` | `mass_flow_value` [kg/s, >= 0 into the domain], `temperature_value` (total, K) | inflow along the patch normal, evenly over the patch (ADR 1671); the pressure follows from the wave that leaves the domain. No outflow. |

Values over time: `pressure_expression`, `total_pressure_expression`, `temperature_expression`, `mass_flow_expression` and, with
`fixed`, `velocity_expression_x` (`_y`, `_z`) take the place of the constants; see "Boundary values over time" below.

`validate` errors name the key: a missing or non-positive total/static pressure or temperature, a
`flow_direction` that is not 3 components, a `reflection_value` outside [0, 1], a negative
`mach_value`.

Acoustic walls (F-330, ADR 1429; the walls themselves are of ADR 0233 and ADR 0243, described in
[acoustics.md](acoustics.md)). Both act about the ambient pressure `pressure_value` (> 0), which holds a gas at rest in
place; gas may cross the face, because the wall velocity is a transpiration velocity:

| `compressible_bc` | keys | meaning |
|---|---|---|
| `impedance` | `impedance_value` [Pa s/m], >= 0, no default | `p - pressure_value = impedance_value * u_n`. A plane wave at normal incidence returns with `(z - rho c)/(z + rho c)`: 0 = pressure release, `rho c` = no reflection, large = rigid. |
| `mass_spring_damper` | `wall_mass` [kg/m^2], `wall_stiffness` [Pa/m], `wall_damping` [Pa s/m], each >= 0, at least one > 0 | the impedance depends on the frequency, `r + i (omega m - k/omega)`; the resonance is `sqrt(k/m)`. A light mass or a stiff spring shortens the time step. With `dynamic_mesh` it needs `wall_frame`, below. |

Sponge layer (F-330, ADR 1429; ADR 0237): a layer of cells in front of a patch absorbs waves before they reach it. The patch
keeps its own `compressible_bc`.

- `boundaries.<name>.sponge_form`: `none` (default), `plain` (every conserved variable relaxes; quiet at normal incidence,
  also in a flow) or `matched` (a perfectly matched layer for sound about a gas at rest; quiet at oblique incidence too).
- `boundaries.<name>.sponge_thickness` [m], > 0: about 20 cells or more, and for `plain` several wavelengths.
- `boundaries.<name>.sponge_reflection`, between 0 and 1, default 1e-6: the part of a wave at normal incidence that is left
  after two crossings; it sets the damping rate.
- `boundaries.<name>.sponge_frame`: the frame of the layer on a moving mesh, below.

The gas in the layer relaxes to the `left` state of `compressible.initial`, also when the initial field comes from
expressions. The layer is the whole slab of the mesh within `sponge_thickness` of the plane of the patch, also beside
the patch where the domain is wider. The rate of the layer limits the time step. `validate` rejects, at the key: a
thickness that is not positive or that stands without a form, a reflection outside (0, 1), `matched` with a `left`
state that moves, a sponge with `mode = riemann`, and two forms or two frames in one case. When the mesh is known
the run rejects a patch that is not planar, a layer that holds no cell centre or leaves no cell free, and `matched`
layers on patches that are not parallel.

```toml
[boundaries.xmin]
compressible_bc = "slip"
sponge_form = "matched"
sponge_thickness = 0.2

[boundaries.xmax]
compressible_bc = "mass_spring_damper"
pressure_value = 101325.0
wall_mass = 0.5
wall_stiffness = 2.0e5
wall_damping = 200.0
```

On a moving mesh (`dynamic_mesh`, F-1354, ADR 1432) a sponge layer and a mass-spring-damper wall need their frame; with
the default `static` they are refused:

- `boundaries.<name>.sponge_frame = "mesh"`: the layer consists of the cells that are in it at the start and moves with
  them (ADR 0265). The ambient state stays a state of the lab: a gas at rest is at rest whatever the mesh does.
- `boundaries.<name>.sponge_frame = "mesh_lab_memory"`: the same, with the memory of a `matched` layer kept in the frame at
  rest (ADR 0344). Take it for a `matched` layer when the mesh moves along the layer: there `mesh` reflects more and can
  become unstable. For `plain` the two are the same.
- `boundaries.<name>.wall_frame = "mesh"`: spring and damper are fixed to the face, which moves with the mesh, and the wall
  feels the acceleration of the face. The wall starts with the velocity that its face has at the start time.

Both are refused with `dynamic_mesh.deformation` = `layering` or `remeshing`, which replace the mesh during the run. Neither
form of the sponge is matched for oblique waves when the mesh moves towards or away from the layer, and `matched` is not
for a layer that turns (rule SV312 below).

Unsupported combinations that `validate` rejects, each with the key and line:

- forward Euler (`rk_order = 1`) with a limited reconstruction
- a transient run with `end_time <= 0`
- non-positive initial density or pressure
- a `fixed` state without positive pressure and density/temperature
- turbulence
- `energy.enabled`
- `solver.pseudo_mode`
- periodic meshes
- `compressible_bc` without the compressible algorithm
- turbulence keys on a boundary
- velocity expressions
- force, moment, force-coefficient, heat-flow and y+ reports

Output and monitor semantics for this solver:

- Fields: `rho`, `p`, `T`, `mach`, `ux`, `uy`, `uz`, `speed`.
- `res_u` is the largest relative density change per step.
- `res_p` is the largest relative pressure change per step.
- `continuity` is the relative mass drift of the whole domain per step, which is non-zero when fixed or extrapolating
  boundaries let mass through.
- Monitors: `dt`, `courant` and `res_rho`.

In a transient run these are per-step changes and do not tend to zero.

Reports: `mass_flow` reports use the adjacent-cell density and velocity of the boundary face; `p` and `rho` reports carry
pressure and density dimensions (the pressure is the absolute pressure, not kinematic).

## `fluid` variable-density solver: ideal gas and real gas (F-050, F-061, ADR 0005, ADR 0007)

`fluid.density = "constant"` (default) keeps the incompressible solvers. `fluid.density = "ideal_gas"` selects the
steady pressure-based variable-density SIMPLE/SIMPLEC solver (`rcfd_fv::varden`): density rho = p/(R T), momentum
with the density-weighted mass flux, a total-enthalpy energy equation, laminar or with k-omega SST (below). It requires
`solver.algorithm = "simple"` or `"simplec"` (steady) or `"pimple"` (transient, below) and `energy.enabled = true`.
The temperature carries the thermal boundary conditions and `energy.relax` is the enthalpy relaxation. `energy.buoyancy`
and the Boussinesq `physics` settings are ignored: buoyancy follows from the density with `physics.gravity`.

* `fluid.mode`: `compressible` (default; `p` is the absolute pressure, full equation of state, subsonic to
  transonic nozzles, stagnation inlets) or `low_mach` (`p` is the dynamic pressure; the density follows a thermodynamic
  pressure that is uniform and fixed by the mass of a closed domain; large temperature differences).
* `fluid.gas_constant` (287.058), `fluid.gamma` (1.4), `fluid.viscosity` (1.8e-5 Pa s), `fluid.viscosity_model`
  (`constant` | `sutherland` with `sutherland_t_ref` 273 K and `sutherland_s` 110.5 K; `viscosity` is the value at
  `sutherland_t_ref`), `fluid.prandtl` (0.71) and `fluid.conductivity` (0 = mu cp / Pr).
* `fluid.reference_pressure` (101325 Pa; low_mach thermodynamic pressure; in compressible mode the initial pressure
  is `initial.pressure` when positive, else this value), `fluid.density_scheme` (`upwind` | `central` |
  `linear_upwind`), `fluid.relax_density`, `fluid.hydrostatic_init` (start from the hydrostatic state of
  `physics.gravity`).
* `fluid.convective_diagonal` (F-1623, ADR 1704): `net` (default) or `kept`. In a cell that gas enters through a boundary with
  zero-gradient velocity, or that loses more gas than it gets, `net` takes the convective part off the diagonal of the momentum and
  energy equations. At the viscosity of air next to nothing is left, and the run can diverge within a few iterations. This happens
  behind a sudden widening whose flow comes back in through the outlet, and with `linear_upwind` from a start that does not balance
  the mass. `kept` moves both terms to the right-hand side with the previous value. A steady result with gas coming back in can differ
  a little between the two, because it depends on the diagonal. In time (`pimple`) `kept` holds a cell that takes gas in back until
  the inner iterations have caught up: they need about as many as the flow Courant number `u dt / dx` of that cell. With fewer the run
  stays bounded and is **wrong in time**, and says so ([run control](run-control.md)); take shorter steps or more `fluid.inner_iterations`. It does not help a start that is far from balance
  otherwise, such as gas at rest with a pressure step at the outlet. With `simplec` and a boundary of fixed pressure set
  `solver.simplec_boundary_compensation = true` too: without it the converged flow depends strongly on this diagonal.
* `fluid.pressure_upwind` (F-1624, ADR 1705; compressible mode, no effect in low_mach): `predicted` (default) or `flux`. With
  `predicted` the pressure equation can take the old pressure of a face from the other side than its matrix does. A run then
  converges with a small mass error between two neighbouring cells, below 1e-3 of the inlet speed in the cases measured; the
  total balances. `flux` closes the cells to 4e-10 of the largest face flux in a laminar channel from Mach 0.1 to 2.5, in about the
  same number of passes, and moves the results there by 1.3e-3 at most. Take it where the mass of single cells counts. It does not
  close them everywhere: in a shock tube 3e-5 stays open with either value, for a reason not yet known, and at Mach 0.8 one step more
  did not settle (F-1785, ADR 1841).
* Real gas (`fluid.density = "real_gas"`, ADR 0007): the same solver with a cubic equation of state. Keys: `fluid.eos`
  (`peng_robinson` default | `redlich_kwong`) and `fluid.species` (`N2`, `O2`, `AR`, `CO2`, `CH4`, `H2`, `H2O`; the
  critical temperature, pressure, acentric factor and molar mass come from a built-in table). Or leave `species` empty and
  give `fluid.critical_temperature` [K], `fluid.critical_pressure` [Pa], `fluid.molar_mass` [kg/mol] and
  `fluid.acentric_factor` (Peng-Robinson). An explicit non-zero value overrides the table. The gas constant is
  `R_u / molar_mass` (setting `fluid.gas_constant` is an error). `fluid.specific_heat` is the constant ideal-gas
  (zero-pressure) `cp0` [J/kg/K]; 0 uses `gamma R/(gamma-1)` from `fluid.gamma` (set it: the default gamma 1.4 is
  wrong for CO2). Density is the vapour-like root of the cubic, enthalpy is `cp0 T` plus the EOS departure, the
  energy diffusivity uses `k/cp0`, the Mach number uses the real speed of sound, and a stagnation inlet follows the
  real-gas isentrope (`s` and `h + |u|^2/2` conserved). Compressible mode only; no liquid root or phase change
  (a state without a vapour-like root falls back to the ideal gas), `fluid.mode = "low_mach"` and
  `fluid.hydrostatic_init` are errors, `mu` and `k` stay the user inputs (constant or Sutherland). van der Waals
  is not available. All the keys above need `density = "real_gas"`.
* Boundaries: `inlet = "stagnation"` with `total_pressure_value` [Pa] and the total `temperature_value` [K]
  (compressible mode only) replaces the velocity, pressure and temperature settings of the patch (zero-gradient
  velocity, static state from the isentropic relations). `inlet = "mass_flow"` sets the mass flow of the patch (ADR 1671); values
  over time: "Boundary values over time". Fixed `pressure_value` is absolute in compressible mode
  and dynamic in low_mach mode. A symmetry plane uses `velocity = "symmetry"`.
* Mesh: `mesh.generator = "nozzle_2d"` is the upper half of a converging-diverging duct (inlet half-height `ly`,
  `throat_height` at x = lx/2, `exit_height` at xmax, 0 = `ly`; cosine wall; patches xmin, xmax, ymin = centre line,
  ymax = wall).
* Fields: `rho`, `T`, `mach`, `p_abs` (absolute pressure; `p` is the solver pressure), `ux`, `uy`, `speed`.
  Reports: `mass_flow` (kg/s through the patch of the mesh, positive out), `heat_flow` (W, conduction, positive out),
  averages, probes. Monitors: `res_u`, `res_p`, `res_T`, `continuity`.
  `heat_flow` is the conduction of the energy equation, with its part along the wall on slanted cells such as tetrahedra (ADR 1797).
  With `solver.convection` `"upwind"`, `"central"` or `"blended"` the equation itself has no such part, and wall heat on tetrahedra is
  then wrong: take `"linear_upwind"` or a TVD scheme for it.
* Transient (ADR 0009): `solver.algorithm = "pimple"` advances the variable-density equations in time with
  `solver.dt` and `solver.end_time`, `solver.time_scheme = "euler"` (first order) or `"bdf2"` (a second-order scheme, Euler
  first step; what a run reaches: "Order in time" below), including the density time derivative in continuity, momentum and energy. Each time step runs
  SIMPLE-inner iterations until the largest of `|dP|/max P`, `|dT|/max T` and `|du|/max(sound speed)` between two
  inner iterations falls below `fluid.inner_tolerance` (1e-8), at most `fluid.inner_iterations` (30, >= 1). The shorter the step, the tighter
  the tolerance has to be: in a Couette flow of air that warms by 0.8 K the default 1e-8 left the rise 0.006 % short at steps of
  5e-3 s, 0.06 % at 5e-4 s and **0.87 % at 5e-5 s**, where 1e-9 left 0.08 %. So with a step ten times shorter set a tolerance ten times
  smaller: about half a percent of the change of one step over the temperature (0.03 K at 300 K: 5e-7; 3e-4 K: 5e-9). A run that leaves more than 1 %
  [says so](run-control.md) and names the tolerance (ADR 1725). Fixed time
  steps only (`solver.max_courant` > 0 is an error); the relaxation factors `solver.alpha_u`, `solver.alpha_p`,
  `energy.relax` apply to the inner iterations (ADR 0009 registers `alpha_p = 1`, `energy.relax = 1` for its tests).
  In time the result depends on `solver.alpha_u` (0.9 by default), also when every step settles and with shorter steps too: the
  factor then acts on the flow and not only on the iterations. Measured with 0.9 against 1 (F-1793, ADR 1849) in a cavity with a moving
  lid and a channel with a swinging inlet: friction, pressure and heat by at most 0.7 percent, but heat in the cavity by 2.5 percent
  with 16 cells and by 1.2 percent with 32 cells and the shortest step; the speed of the worst cell by 0.2 to 6 percent. A finer mesh makes it smaller. A shorter step does not: in the cavity it made it larger.
  `solver.alpha_u = 1` avoids it in laminar flow, where every step settled. With turbulence single steps did not settle, and with a
  moving valve none did: keep 0.9 there. Compare runs in time only with the same value.
  A closed compressible domain keeps its mass through the equation of state, so no pressure level is pinned.
  `piso` with `fluid.density` is an error ("use pimple"). The monitors `res_T`, `inner_iterations`, `dt` are recorded
  per step; `convergence.*` conditions work as for the other transient runs.
* Turbulence (F-1503, ADR 1646): `turbulence.model = "k_omega_sst"` with `density = "ideal_gas"`, both modes, steady and
  `pimple`. The averages are weighted with the density, and k and omega feel the compression of the gas. The eddy viscosity over
  `fluid.prandtl_turbulent` (0.9; an error without the model) carries heat, and the law of the wall gives friction and wall
  heat from a resolved to a logarithmic first cell. `physics.nu` is not read. `turbulence.kappa`, `e_wall`, `convection`,
  `relax`, `relax_nut`, the start values and the inlet specifications mean what they mean at constant density; a viscosity ratio
  takes `mu/rho` of the start. An `inlet` of `stagnation` or `mass_flow` needs `turbulence_spec = "values"`, because its speed is
  a result. Fields `k`, `omega`, `nut`, `wall_distance`, `y_plus`; report `y_plus`; monitor `res_nut`, which a steady run holds
  against `solver.tolerance_u` too. The production of omega in the wall cells is always the `bounded` one of
  `turbulence.wall_omega_production`, whatever that key says. A cell with two walls equally near takes the one along which the
  gas moves faster. In time, with `linear_upwind` and no limiter, single steps can use up `fluid.inner_iterations` with the eddy
  viscosity of a wall cell still changing by some percent or more; `unsettled_steps` counts them ([run control](run-control.md)). `barth_jespersen` or upwind
  convection avoided it in the box studied. `fluid.convective_diagonal = "kept"` is no cure: a step still did not settle, and in a
  coarse compressible box it changed the friction of a wall face by 11 percent of the largest (ADR 1646, amendment 14).
  On a coarse mesh the friction and heat of a single wall face can hang on the pressure-damping term of the face flux: two forms of it
  differed by 4 to 20 percent of the largest friction in a compressible box of 32 by 32 cells and by 0.3 to 0.5 percent with 128 by
  128. Refine the mesh before you use the values of single wall faces.
  `solver.linear_upwind_limiter` does not act on k and omega. Errors: other models, `real_gas`,
  `sst_variant = "bsl"`, `wall_omega = "low_re"`, `roughness_height`,
  `time_fallback = "euler"`, `solver.time_scheme = "bdf2_bounded"`, laminar regions, moving meshes. Settings of a running
  simulation cannot be changed. The heat transfer has not been compared with measurements yet.
* `energy.viscous_heating` (false): viscous heating in the energy equation, the viscous work `div(tau . u)` of the
  total enthalpy in the compressible mode, the dissipation `tau : grad u` in the low_mach mode; `energy.heat_source`
  (W/m3, 0): a uniform volumetric heat source. Both need `fluid.density = "ideal_gas"` (errors otherwise) and work
  with the steady and the transient solver. With either of them, or in transient runs, an adiabatic wall also removes
  the kinetic-energy diffusion flux through the wall (ADR 0009 section 5); the steady runs without them keep the
  pre-ADR 0009 wall condition so that their results are unchanged.
* `initial.velocity_expression_x`, `_y`, `_z` (m/s, expressions of x, y, z evaluated at the cell centres): a
  non-uniform initial velocity, for example a start that is consistent with an imposed boundary profile
  (`boundaries.<patch>.velocity_expression_*`, which follows the time in transient runs). The
  compressible transient solver diverges from a start that contradicts an imposed end profile (ADR 0009 results).
* Diagnosed as errors (with the setting path): piso, coupled and compressible algorithms, turbulence models other than k-omega SST,
  `rheology`, `properties`, `scalars`/`species`, `sources`, user-function momentum/viscosity, `solver.bulk_velocity`,
  `physics.body_force` (use `physics.gravity`), pseudo-transient modes, periodic meshes, `statistics`,
  `energy.enabled = false`, heat-flux temperature boundaries, stagnation inlets in low_mach mode, `solver.max_courant`
  with pimple, `fluid.inner_*` with a steady algorithm, `energy.viscous_heating` / `energy.heat_source` and any
  `fluid.*` or stagnation setting with `fluid.density = "constant"`.
* Convergence: the momentum residual `res_u` typically floors near 1e-5..1e-6, so the default `tolerance_u` may never be
  met and the run then stops at `max_iterations`. Stop on `convergence.*` conditions (a window on `res_p`, `res_T` or a
  report) or set `tolerance_u` near the floor. `fluid.*` keys are flagged with `density = "constant"` only when they
  differ from their defaults.
* Limits: no non-orthogonal pressure correctors; choked or shock-containing flows need smaller relaxation
  factors and a back-pressure start-up (see ADR 0005 and the heavy nozzle test); no shock-tube or choked transient
  benchmark is claimed (ADR 0009).

## Other solver and physics settings

* `physics.body_force` (m/s^2); steady incompressible algorithms only (rejected with piso, pimple and compressible).
* `solver.bulk_velocity` and `solver.bulk_direction`: mean-velocity driver for periodic channels (steady algorithms only).
* `solver.h_operator` = `default` | `from_solution` | `previous_iterate`.
* `solver.component_diagonal` = `corrected` (default) | `averaged` (ADR 0010, 1386) | `per_component` (below): `corrected` makes the H operator consistent
  with the component-averaged diagonal where a symmetry plane (or any component-specific condition) gives the velocity
  components different diagonals. It applies to the segregated steady/transient constant-density kernels (the transient
  `piso`/`pimple` kernel only since ADR 0074: before, the key was silently ignored there) and to the variable-density
  kernel; MRF zones use it in place of `averaged`. Wall-resolved cells next to a symmetry plane (half channels, symmetry run-ups) need it:
  with `averaged` such a plane acts like a no-slip wall (ADR 0074 part A). `docs/component-diagonal-default.md` lists what
  the change of the default moved. It changes results of cases with symmetry planes (e.g. `cases/packed_bed` converges
  in 16 instead of stalling at 1700 iterations); write `averaged` to repeat a result from before the change. Where
  `averaged` slows the flow noticeably the case gets
  the warning [SV305](#sv305-the-averaged-diagonal-beside-symmetry-planes-f-1223-adr-1385). `corrected` acts only in cells whose component diagonals differ: a
  case without such conditions gives the same bits with either value, transient 3-D cases included (ADR 1386), and it also
  works with `[mesh.overset]`. A run continued from a restart file that was computed with the other value goes on; the
  restart report then has a field `component_diagonal` with both values. A file that names no value was computed with
  `averaged`, or is older than the entry and does not record the value; the report says so.
  **Thin layers: `per_component`** (F-1234, ADR 1506). Between two symmetry planes that are close together (a thin wedge, a
  slice or an annulus one cell high) `averaged` and `corrected` can both run away or never converge, because the pressure acts
  on every velocity component through the mean of the diagonals. `per_component` couples each component with its own. An
  annulus of radii 1 and 2 and height 0.1 converges with it in `simplec`, where the other two values do not converge. Where all
  diagonals are equal the result is that of the default to rounding. For `simple`, `simplec`, `piso`, `pimple` and variable
  density, on fixed and sliding meshes. Located errors: `coupled`, `compressible`, `time_advance = "fractional_step"`, VOF,
  `[mesh.overset]`, `[mesh.adapt]`, `[cosim]`, `[components]`, `consistent_correctors`, `rhie_chow.step_consistent`, and
  variable density with gravity. A `simplec` run with a body force that is continued from a restart file goes on with other
  bits to the same converged state.
  **How to recognise the defect of `averaged` in a steady run** (ADR 1403): the pressure residual falls to round-off, the
  velocity residual stands still at 1e-3 to 1e-1, and the run ends at `max_iterations` with exit code 5. Then the result is wrong, not only the residual:
  that residual is the force of the false wall. A half channel at Reynolds number 10 was off its exact profile by 19, 23 and
  30 percent on 20, 40 and 80 cells across, and by 0.15 percent or less with `corrected`. A finer mesh made it worse, and no
  other `alpha_u`, convection scheme, `residual_norm` or `velocity_correction` helped. Remove `averaged`.
* `solver.oblique_symmetry` = `closed` (default) | `open`: symmetry and slip planes that are not along an axis, see
  [below](#symmetry-planes-at-any-angle-solveroblique_symmetry-f-1333-adr-1406).
* `solver.p_ref_cell`, `solver.p_ref_value`: reference pressure cell for closed domains.
* `solver.momentum_rel_tol`, `momentum_max_iter`, `pressure_rel_tol`, `pressure_max_iter` (0 keeps
  the algorithm default).
* `solver.ddt_correction` (transient Rhie-Chow time-step correction, default on).
* `solver.time_advance` = `iterative` (default, the PISO corrector loop) | `fractional_step` (F-210, ADR 0037): the non-iterative
  projection advance of the transient `piso` algorithm, one momentum predictor and ONE pressure Poisson solve per step.
  `solver.fractional_form` = `incremental` (default; predictor with the old pressure gradient, increment Poisson problem) |
  `chorin` (no pressure in the predictor, full pressure from the projection; a first-order steady state);
  `solver.fractional_boundary` = `kim_moin` (default; boundary velocity of the intermediate field `u_b + dt grad(q)_t` with the
  lagged pressure (increment) q, after Kim and Moin 1985) | `plain`. Euler and `bdf2` time schemes, central and upwind-type
  convection. Located errors at `solver.time_advance` for `pimple`, steady algorithms, `energy`, turbulence, `rheology`,
  `base_body`, `dynamic_mesh`, `solver.viscous_stress = "full"` and `time_scheme = "bdf2_bounded"`; `physics.body_force` is refused
  for `piso` as before. A fractional-step run is not restartable (`supports_restart()` is false; the lagged pressure increment is
  not in the checkpoint). The default `iterative` leaves every existing run bit-identical (ADR 0037 F13).
* `solver.corrector_control` = `fixed` (default: exactly `solver.n_correctors` pressure correctors per outer iteration) |
  `adaptive` (ADR 0156): the transient `piso`/`pimple` solver chooses its own corrector count, at least `n_correctors` and at
  most 10. At the first step (step 2 under `bdf2`/`bdf2_bounded`), every 1000 steps and after the largest pressure change of
  the last corrector grew by more than 1.5 per step on 3 steps in a row, it estimates how much a lagged pressure error is
  amplified per step with N correctors (the ADR 0073 estimate on the step's own matrices, 20 power iterations, on copies) and
  takes the smallest N at which that is at most 0.5 (a safety factor 2 below instability). This keeps a refined mesh
  stable without hand-tuning: refining a graded wall layer at a fixed Courant number raises the wall diffusion number
  `nu dt / dr1^2` like `1/h`, and two correctors then lose the coupling in the thin wall cells (grid-scale pressure spokes or
  divergence, ADR 0154). With a count that stays at `n_correctors` the run is bit-identical to `fixed`. Reported: `correctors`
  and `corrector_cap` in every `iteration` status event, a `correctors` summary in `finish`, a `warning` (`kind`
  `corrector_cap`) when 10 correctors are not enough (lower `solver.dt` then). Located errors at `solver.corrector_control`
  with steady or coupled algorithms, `time_advance = "fractional_step"`, variable density, VOF, `compressible`, `dynamic_mesh`
  and `solver.error_tolerance`. The key at its default does not enter the case hash (`SettingsTree::content_hash`, ADR 0156 D6),
  so every earlier case keeps its `case_hash`.
* `convergence.<name>.monitor = "res_T"` (energy residual), `res_nut`, `res_rho` are valid monitors.
* `solver.min_iterations` (default 0) delays only the `convergence.<name>` conditions: they are evaluated from that
  iteration or step on. It does not hold a run to a count. A steady run still stops when its residual targets are met
  (`tolerance_u`, `tolerance_p`, and `res_nut` with a turbulence model), and any run stops at `max_iterations` or
  `end_time`. For a fixed iteration count, set the residual targets below what the run reaches and let `max_iterations`
  end it (`docs/run-control.md`, ADR 0164 amendment 1).
* New fields in `report.field` and the GUI field list: `y_plus`, `rho`, `mach`; later `wall_heat_flux` and `film_coefficient` (F-1796).

Energy (`energy.*`) and pseudo-transient (`solver.pseudo_*`) settings were already in the schema
and are unchanged.

`heat_flow` reports (constant-density energy equation): `reports.<n>.conductivity` is optional and has no effective default
(0 = unset). Unset, the report uses `physics.conductivity`; a positive value overrides it for that report; a
temperature-dependent `properties.conductivity` law takes precedence over both and is evaluated at the wall temperature.
Before this fix the key defaulted to 1.0 and silently replaced `physics.conductivity` (wave 15A set-up defect E1/E5,
ADR 0019). Cases that relied on that now need an explicit report value to get the old number.

The variable-density solver (`fluid.density = "ideal_gas"` or `"real_gas"`) does not use this key (its heat flux is built
from `fluid.conductivity` or the Prandtl number). A positive `reports.<n>.conductivity` on a `heat_flow` report there is a
located error at `reports.<n>.conductivity` instead of being ignored silently (ADR 0021 item W). `0` or absent is accepted.

`energy.enabled` also works with the transient `piso` and `pimple` algorithms (F-050). The temperature equation is advanced
with the flow's time scheme (implicit Euler or BDF2, one linear solve per step, `energy.relax` unused) on the flux of the
previous step. The flow step then sees the Boussinesq buoyancy of the new temperature (first-order coupling in time; a
steady state is independent of it). Temperature-dependent `properties`, scalars and species stay steady-only.

## Wave 13: schemes, wall motion, solution limits (F-211, F-204, F-208, ADR 0016)

**Convection schemes** (`solver.convection`):

- `blended`: `solver.blend_factor` in 0..1, default 0.75; face value `upwind + f (central - upwind)`; 0 is `upwind`, 1 is
  `central`
- `high_resolution`: Gamma scheme, `solver.high_resolution_beta` in 0.1..0.5, default 0.2
- `compressive`: `solver.compressive_k` in 0..2, default 1.5; k = 0 is upwind, k = 1 minmod-like, k = 2 the sharpest member
- `bounded_central`: normalised-variable form of central differencing; identical to the `tvd_minmod` limiter

The limited schemes are deferred-correction schemes: a steady run converges only if the corrections settle, and the
compressive members can stall in a limit cycle of the limiter switching (ADR 0016 results).

**Time scheme** `solver.time_scheme = "bdf2_bounded"`: per cell, BDF2 blended towards implicit Euler by the ratio of the
last two backward difference quotients, so a temporal extremum or an accelerating front falls back to the monotone Euler
(project-defined, no verified source, ADR 0016 D1).

**Order in time** of `solver.time_scheme = "bdf2"`. The scheme is second order, a run need not be. Measured with laminar
constant-density `piso` and `pimple` runs (ADR 0822, ADR 1382); other solvers were not measured:

| Case, settings | Order |
| --- | --- |
| Taylor-Green vortex, 16, 32, 64 cells a side, ten outer iterations | 1.02, 1.45, 2.04 |
| the same, 16 cells, `solver.rhie_chow.step_consistent = true` | 2.02 |
| the same vortex, 32 cells, `piso` with the defaults | 1.79; with `step_consistent` 1.80 |
| annulus one cell deep between `symmetry` planes, 144 x 64 cells, `piso`, `solver.component_diagonal = "averaged"` | 1.47; with `step_consistent` 1.47 |
| the same annulus, `solver.component_diagonal = "corrected"` (the default since ADR 1386) | 2.28 |
| the same annulus, `pimple`, two outer iterations, no relaxation, `"corrected"`, at rest; turning as a whole | 1.96; 2.00 |

What to do:

* With `symmetry` planes, keep the default `solver.component_diagonal = "corrected"`. With `averaged` the planes brake the flow
  along them, and a smaller step does not cure that: in the annulus above the velocity was off by 20 percent at the
  smallest step.
* On coarse meshes the default face flux adds an error that is first order in the step and falls with the square of the cell
  size. `solver.rhie_chow.step_consistent = true` removes it. It shows only when the outer iterations are enough: with one
  outer iteration the splitting of velocity and pressure can hide the gain, as in the third row.
* To see the order of your own run, run it with `dt`, `dt/2` and `dt/4` to the same time and compare a value `Q`:
  `(Q(dt) - Q(dt/2)) / (Q(dt/2) - Q(dt/4))` is about 4 for second order and about 2 for first order. A ratio of 4 does not
  show that the result is right: a wrong equation converges too.

**Velocity kinds** of `boundaries.<patch>.velocity` are all impermeable and all have `turbulence` role `wall`. The turbulence
wall treatments themselves assume a wall at rest, so a turbulence model together with one of these kinds is a located error.
The exception is `moving_wall` with `k_omega_sst`, whose wall law uses the velocity relative to the wall (ADR 0075 S1,
ADR 0078 S2; give the wall `turbulence = "wall"`). Kinds:

* `moving_wall`: wall velocity `velocity_value` (must be tangential on every face, located error otherwise) plus an optional rotation
  `wall_rotation_rate` [rad/s] about `wall_rotation_axis` (default z) through `wall_rotation_origin`; `u_w = u_t + Omega x (x - x0)`.
  `wall_velocity_projection = "tangential"` (default `"none"`) replaces the velocity of each face by its tangential part instead of
  rejecting it: a wall of revolution that rotates in itself is represented by flat or warped facets whose normals are not exactly
  perpendicular to `Omega x r`, so a prescribed `u_w . S_f` would carry fluid through every facet (ADR 0072: up to 1 % of the wall speed
  on the C-grid fan shroud). Valid only for a wall invariant under its own motion (for example the stationary shroud of a rotating-frame
  passage, `wall_rotation_rate = -Omega`); wrong where the wall's normal motion is real.
* `shear`: tangential traction `shear_stress` [Pa] exerted on the fluid, `mu du_t/dn_out = tau` with `mu = physics.rho * physics.nu`.
* `partial_slip`: Navier slip with `slip_length` [m] (0 is no-slip, large is symmetry) relative to the wall velocity of the
  `moving_wall` keys; alternatively `specularity` in [0, 1) with `mean_free_path` (Maxwell, `l = lambda (1 + s)/(1 - s)`; 1 is a located error).
* `marangoni`: `marangoni_coefficient` = d sigma/d T times the tangential temperature gradient of the boundary cell as a shear stress,
  refreshed every iteration / step; needs `energy.enabled` and one of simple, simplec, piso, pimple.
`shear`, `partial_slip` and `marangoni` behave like a symmetry plane in the momentum matrices: keep the default `solver.component_diagonal = "corrected"`
with the steady algorithms, otherwise the iteration stalls (ADR 0010; reproduced for the existing `symmetry` kind in ADR 0016).

**Solution limits** `limits.temperature.{enabled, min, max}` and `limits.scalar.{enabled, min, max}` (off by default): after every
iteration or step, cells outside the band are clipped to it (temperature needs `energy.enabled`; scalar covers every transported scalar
and species). Clipping breaks conservation locally; the number of clipped cells so far is `clipped_cells` in the run status.

**Wall options** (`turbulence.wall_function`, `wall_omega`, `sst_variant`, `roughness_height`, `roughness_constant`, ADR 0015): the
build path now applies them to the model it creates (`TurbulenceModel::apply_wall_options`), with the equality check of ADR 0015 C5;
they are no longer rejected. Plugin models keep their own settings.

**Gradient options** of F-208 (face-gradient correction, secondary-gradient limiter, boundary treatment): the keys
`solver.gradient_*` of the energy and scalar diffusion term, and the table `[solver.gradient_equations]` that adds momentum, the
pressure equation, turbulence transport and the electric potential, in their own section below (ADR 0190, ADR 0204).

**Pressure-interpolation variants** of the steady kernel (F-246): the key `solver.pressure_interpolation`, in its own section
below (ADR 0193).

## `tables` and profile inputs (F-105)

`tables.<name>` reads a lookup table or profile from CSV (`file`, relative to the case file, or inline
`data`). The first line names the columns, and a unit may follow in brackets (`T [degC], nu [m^2/s]`; values are
converted to SI). The delimiter is a comma, semicolon or tab. Lines that start with `#` are comments.

| Key | Meaning |
| --- | --- |
| `file` / `data` | CSV file or inline CSV text |
| `inputs` | input (coordinate) columns in argument order, 1 to 3 |
| `outputs` | output columns to keep (empty = all others) |
| `units` | `"column = unit"` entries for columns without a unit in the header; `x y z t ux uy uz T heat_flux` default to `m m m s m/s m/s m/s K W/m^2` |
| `extrapolation` | `error` (default: outside the data is an error), `clamp`, or `periodic`: the table repeats along its input `t` (a complete grid whose first and last values along `t` are equal; ADR 1671) |

Interpolation is linear (1 input) or multilinear on a complete rectilinear grid (2 or 3 inputs, rows in any
order). Rows that do not form a grid are interpolated by inverse-distance weighting (power 2, nearest 6 or 8
points) inside their bounding box. Duplicate inputs, non-numeric or non-finite cells, missing columns, unknown
units, an unreadable file, and (with `extrapolation = "error"`) boundary faces outside the data range are
reported as diagnostics naming the table.

Tables are callable from every expression as `<name>(args)` (first output) or `<name>_<column>(args)`. Each
argument must have the dimension of its input column (so inputs need a unit), and the result has the dimension of
the output column.

`boundaries.<patch>.profile = "<table>"` feeds the table's `ux/uy/uz`, `T` and `heat_flux` columns into the matching
fixed-velocity, fixed-temperature and heat-flux conditions (explicit `*_expression` settings win); its inputs must be among
`x, y, z, t`.

Under the service sandbox (`--root`) table files must lie inside the root.

Not implemented: Fluent profile-file syntax, cubic/monotone interpolation, table values that fall outside the range during
a transient run at constant density (they evaluate to NaN; only the t = 0 state is checked at build).

Example: `cases/channel/profile_inlet.toml`.

## Boundary values over time (F-1588, ADR 1671)

In the compressible and the variable-density solver the values of a boundary can be expressions of `x`, `y`, `z` and `t`. A table
over time is called in the expression. An expression takes the place of the constant beside it.

| Key | Compressible solver, `compressible_bc` | Variable-density solver |
| --- | --- | --- |
| `pressure_expression` [Pa] | `fixed`, `pressure_outlet`, `nonreflecting`, `farfield` | `pressure = "fixed"` |
| `total_pressure_expression` [Pa] | `total_inlet` | `inlet = "stagnation"` |
| `temperature_expression` [K] | `fixed`, `farfield`; total temperature of `total_inlet`, `mass_flow` | `temperature = "fixed"`; total temperature of `inlet = "stagnation"` |
| `velocity_expression_x`, `_y`, `_z` [m/s] | `fixed` | `velocity = "fixed"` |
| `mass_flow_expression` [kg/s], of `t` only, >= 0 | `mass_flow` | `inlet = "mass_flow"` |

```toml
[boundaries.mouth]
compressible_bc = "fixed"
temperature_value = 300.0
pressure_expression = "ramp(t)"

[tables.ramp]
inputs = ["t"]
extrapolation = "periodic"
data = """
t, p [Pa]
0, 100000
0.01, 120000
0.02, 100000
"""
```

- Time: the compressible step takes the values at its middle, the variable-density step at its end. Steady runs use `t = 0`.
- A time outside a table ends the run before the step; the message names the key, the time, the table and its range. So do a
  pressure or temperature that is not positive and a negative mass flow.
- `inlet = "mass_flow"` needs the static temperature (`temperature = "fixed"`) and replaces the velocity and the pressure of the patch.
- With `compressible_bc = "fixed"` a temperature expression and `density_value` exclude each other.
- At constant density the three new keys are errors; `velocity_expression_*` follows the time there, `temperature_expression` stays at
  `t = 0`. A `velocity_udf` of the variable-density solver stays at `t = 0` too.

## `statistics` and `output` policy (F-116)

`statistics.enabled`, `start_time` (s) and `fields` (`ux uy uz speed p`) collect the time-weighted mean, rms,
standard deviation, minimum and maximum of transient incompressible runs as fields `<name>_mean` and so on.
`output.write_interval`, `retain_snapshots`, `retain_checkpoints` and `fields` control numbered snapshots, backup
retention and the variables written. Details and limits: `docs/run-control.md` (Output policy and statistics).
`output.store_interval`, `output.store_time_interval` and `output.store_fields` write the time-series field store
`<output directory>/fields/` (ADR 0124; off by default, see `docs/run-control.md`, Field store); `output.store_precision`
(`"f64"` default, or `"f32"`, lossy, ADR 0133) sets its precision.

## `iteration_means` (F-1622, ADR 1703)

Means over the iterations of a **steady** run. The table is optional; without it nothing changes. Use it when a steady run does not
settle but keeps cycling about a value: the last state then depends on where the run happened to stop.

- `iteration_means.from`: the first iteration of the window, which ends with the run.
- `iteration_means.last`: instead of `from`, the last N iterations. For reports only.
- `iteration_means.reports`: names of the reports (empty = all).
- `iteration_means.fields`: cell fields such as `ux`, `uy`, `uz`, `p`, `k` (empty = none). They need `from`.

```toml
[iteration_means]
from = 1001
fields = ["ux", "uy", "uz", "p"]
```

What the run writes, what such a mean is and is not, and what happens at a restart: `docs/run-control.md` (Means over the
iterations of a steady run).

## SIMPLEC non-orthogonal compensation (ADR 0050 Part 1)

`solver.simplec_non_orthogonal_compensation` (bool, default `false`): with `solver.algorithm = "simplec"` and
`solver.non_orthogonal_correctors > 0` the SIMPLEC flux compensation `(rAtU - rAU)_f snGrad(p_old)` also carries the deferred
non-orthogonal secondary-gradient part of the pressure flux. Without it the corrector feeds back with a gain close to
`alpha_u` and an axial mode of a swept mesh grows (diverged at `alpha_u = 0.9`, converged at 0.8 and below).

`false` keeps every existing result bit for bit. The switch is inert without correctors and changes nothing beyond round-off
on an orthogonal mesh. It is not available for the variable-density SIMPLEC, which has no non-orthogonal correctors.

### SIMPLEC on uniformly sheared meshes (ADR 0081 part X, ADR 0084) and `solver.velocity_correction`

On a channel whose cells are uniformly sheared by an angle theta (every face non-orthogonal by theta), SIMPLEC with
`alpha_u = 0.9`, `alpha_p = 1.0` and no non-orthogonal correctors overshoots from 50 degrees and blows up from the impulsive
start from 55 degrees; a doubly periodic box without walls or open boundaries is unstable from 60 degrees. Measured thresholds
on that channel:

| Setting | Threshold |
| --- | --- |
| `alpha_p` 0.7 | 60 degrees |
| `alpha_p` 0.5 | 70 degrees |
| `alpha_p` 0.3 | stable up to 79 degrees |
| SIMPLEC 0.7/0.3 | 75 degrees |
| two correctors with `solver.simplec_non_orthogonal_compensation = true` | 70 degrees |
| two correctors without it | unstable from 15 degrees |

Mechanism (ADR 0084, by linearising one outer iteration): the iteration has a period-two pressure mode whose eigenvalue
passes -1 between 57.5 and 60 degrees at `alpha_p = 1.0` (between 65 and 70 at 0.7). The mode lives in the Stokes part of the
iteration (no convection, wall or open boundary needed): the cell velocity is corrected with the full Green-Gauss gradient of
the pressure change while the face flux is corrected with its orthogonal part only. On the doubly periodic box the mode is a
linear instability of the converged state. On the channel the converged state is stable and the instability is that of the
start-up states.

`solver.velocity_correction` (`gradient` default, `face_flux`; steady `simple` / `simplec` only, a located error otherwise):
`face_flux` corrects the cell velocity with the reconstruction of the face flux correction,
`(1/V) sum_f dphi_f (x_f - x_c)`, so the cell carries only the pressure change the faces carry. The converged solution is the
same (measured to 2e-9 in velocity on the ADR 0084 cases). With `face_flux`, SIMPLEC at `alpha_p` 0.7, 0.5 and 1.0 is stable
up to 79 degrees on the sheared channel and box (ADR 0084 A1-A4). Not tested with turbulence models, moving meshes or face
jumps.

### SIMPLEC boundary compensation (ADR 0102) and `solver.simplec_boundary_compensation`

`solver.simplec_boundary_compensation` (bool, default `false`; steady solver of constant density and, since F-1623 (ADR 1704), the steady variable-density solver; a located error with any
non-steady algorithm, no effect with `simple`): SIMPLEC adds the flux compensation `(rAtU - rAU)_f snGrad(p_old) |S|` on
internal faces only. With the key it is also added on every boundary face whose flux the pressure sets (fixed-pressure faces,
lagged-pressure catalogue conditions such as `vent`, and periodic seam faces), with the same boundary forms the corrected flux
uses. Effects:

* At a fixed point every face carries `rAU`, so the converged SIMPLEC solution equals the SIMPLE solution with the same
  `alpha_u` (measured to 3.5e-12 with a pressure outlet and 4.7e-13 with periodic seams; without the key the default SIMPLEC
  differs from it by 2.6e-3 to 4.8e-3 of the velocity on those ducts, ADR 0102 B1/B2).
* A change of a boundary pressure no longer kicks the cell velocity next to it by `(rAtU - rAU) grad(p_old)`. Without the key,
  a velocity inlet with a forward `vent` (K > 0) diverges unless the loop gain `0.5 (rAtU - rAU) (A/V) K |u|` of the vent cell
  is below 1 (A the vent face area, V the cell volume): plain SIMPLEC diverges from the first iteration, pseudo-time 0.02
  diverges at u = 2 m/s on the X7 duct. With the key that duct settles at every flow, with and without pseudo-time.
* **Set it for a case with an `opening`** and steady `simplec`, in particular a jet or a fan in an open room. Without it the pressure
  of the whole room can swing from one iteration to the next and grow: at once (a box of 20 x 20 cells) or slowly, by 0.5 % an
  iteration after 2500 iterations of an even swing (a room of 88 000 cells). With it both come to rest
  ([ADR 1570](adr/1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md)).
  `velocity_correction = "face_flux"` does not help there. A plain fixed pressure in place of the opening stopped the swing too, but
  a flow through the room then kept rising.
* At the patch of a `network_outlet` the compensation takes the outlet pressure of the iteration before. With the new one the loop of
  outlet pressure and flow has almost no damping, and a duct without a loss of its own blows up
  ([ADR 1587](adr/1587-f1446-registration-the-duct-with-a-resistance-outlet-under-the-boundary-key.md)).

Remaining limit (ADR 0102): with the key, plain SIMPLEC with a strong vent (K = 10) still fails through a transverse mode of
the vent faces that grows from the first iteration (the X7 duct does not settle in 3000 iterations, the F-200 C3 channel is
non-finite at iteration 2767); use pseudo-time there. `false` keeps every earlier result bit for bit.

### simplec with a body force against a wall (`solver.simplec_wall_compensation`, F-1419, ADR 1539)

`solver.simplec_wall_compensation` (`auto` (default), `true` or `false`; `true` is an error with a non-steady algorithm; the default was `false` before). Where a body force pushes against a wall, an inlet or another face of prescribed velocity (gravity on a floor, buoyancy under a ceiling, a momentum user
function, the frame force of an `mrf` zone at a turning wall), `simplec` with `false` gives the cells beside it only a part of the pressure that holds the force. They keep a false flow of about `(1 - r) f h^2 / (4 nu)`, `f` the force along the
normal, `h` the cell size, `1 - r` about 0.5. A fluid at rest then never comes to rest, however long the run. On coarse cells (`f h^3 / nu^2` of 20) the false flow was several times larger.

With `true` the wall pressure balances the whole force and the converged flow is that of `simple` with the same `alpha_u`; `false` gives the results of earlier versions bit for bit. `auto` is `true` except in a case with a face of fixed pressure and without
`solver.simplec_boundary_compensation`: there `simplec` keeps a second false flow, and repairing the walls alone can bring a run that never settled to a false flow that is called converged (a box open at the top, 8 x 8 cells: 0.27 m/s where rest is right). SV313 then names both keys. The key does nothing without a body force, with a force along the walls, with `simple`, or with a `rotating_frame`, `acceleration`,
`actuator_disk` or `lorentz` source, whose wall pressure the solver sets itself. Where the force varies across the wall cells, `simple` and this key keep a smaller error of their own; `solver.pressure_interpolation = "body_force_weighted"` beside the key
removes it. Alone, that setting is no substitute. The key can take more iterations. With a residual target far below the default the momentum residual may stand although the flow has converged: in one rotating sector at 3e-7. There one velocity component
is almost zero, and the default norm divides its rounding noise by its own size; without the key the false flow hides that. The default `solver.residual_norm = "auto"` takes the norm `balance` where this key acts, which removes that stall.

**When the flow is right but the run is never called converged: `solver.residual_norm = "balance"` (F-1428, ADR 1565).** The default `auto` uses it by itself where `simplec_wall_compensation` acts, that is where a body force pushes on a wall, an inlet or another face of prescribed velocity in steady `simplec`; a written value always wins, `reference` too. The norm `reference` divides the imbalance of each velocity component, and of the pressure equation, by the variation of
that component. Where a component, or the whole fluid, is at rest under a force, that is noise divided by noise, and the run goes on to `max_iterations`: a fluid heated from above, a closed box under gravity, gravity across a channel. `balance` is `reference`
with one difference: an imbalance below 1e-12 of the terms that balance (pressure gradient, body force, convection, friction) counts as zero, because rounding cannot resolve it. A slow component is still judged by its own size, so a slow flow beside a large
force is not called converged too early, unless the force that drives it is itself less than about 1e-9 of the other one (at 1e-10 the velocity was 3 % off); then put the large force into the pressure instead. A layer heated from below that does not move satisfies the equations; no residual
norm tells that it is unstable. The norm changes the reported residuals and the end of the run, not the flow.

**When a closed box of one row of cells never converges with `algorithm = "coupled"`: `solver.residual_norm = "speed"` (F-1487, ADR 1615).** `res_p` of this solver is the missing mass over the flux through the faces. In a box one cell deep whose
walls let nothing through there is no flux, so `res_p` stays near 0.1 to 1 however well the case is solved. With `speed` the divisor is at least 1e-4 of what the largest speed would carry through all faces. Where the flux is larger than that, nothing
changes. The value is an error with any other algorithm. It does not help a fluid at rest, nor a run that `res_u` keeps open.

### A steady scalar or temperature that nothing fixes (F-1330, ADR 1401)

Without a boundary value (`fixed`; for the temperature also `convection`), a zone source of `kind = "fixed_value"` or a positive `linear_coefficient`, the
equations of a steady run (`simple`, `simplec`, `coupled`) leave the level of a scalar, species or temperature open: only its start sets it.
The check of a case and the start of a run say so in a warning, `SV310` or `SV311`.

| relaxation factor (`scalars.<name>.relax`, `species.<name>.relax`, `energy.relax`) | what the run keeps |
| --- | --- |
| 1 | the volume mean of the start; for the temperature its heat content |
| below 1, `solver.level_without_value = "relaxed"` (default) | a mean weighted with the matrix. From a uniform start nothing changes; from a start that varies it ends elsewhere: a solid at 400 K with three times the heat capacity beside fluid at 300 K ends at 390 K where 375 K keeps the heat |
| below 1, `solver.level_without_value = "start_mean"` | the mean of the start, as with 1 |

With `radiation.model = "p1"` the temperature belongs to the lower rows whatever the factor. Chemistry, particles, a heat exchanger, a user source, and
P1 beside a wall that is not `symmetry` may set the level by themselves; such an equation is left alone, without a warning.

In a transient run (`piso`, `pimple`) this concerns only a scalar with `equation = "poisson"`, which has no time derivative (F-1352, ADR 1430). The same table and the same
warnings apply: with `relax` 1 every step keeps the volume mean of the start. Its sources and gradients must cancel at every time; if they do not at the start,
the case is refused at their key, and if they stop cancelling later, the run ends at that step and names the key.

A set-up without a steady solution is an error at its key: sources and prescribed fluxes that do not cancel in a closed domain; any of them in a domain with
through-flow whose inlet has no value; P1 without absorption between symmetry planes only; a current into a conductor that no `potential` boundary touches.
Fix a value, balance the sources, or run the case in time.

A scalar or temperature without sources counts as converged when its cells and boundary values agree to 1e-9 of the largest magnitude. The residual in the
history stays large there, since it divides by the variation of the field.

### Wall loads (`[solver.wall_loads]`)

The optional table `[solver.wall_loads]` has two keys. `stress` (F-1271, ADR 1313) says where the loads and the shear of a wall take
the velocity gradient **along** the wall from; `cell_offset` (F-1447, ADR 1583) what the gradient **across** it does on skewed cells.

| `solver.wall_loads.stress` | meaning |
| --- | --- |
| `owner_cell` (default, also without the table) | the wall cell, half a cell inside the fluid; the arrays `wall_shear` and `wall_y_plus` have no such part at all |
| `wall_velocity` | the velocity of the wall itself, exact for every rigid motion of a wall of any shape |

It acts on the reports `force`, `moment` and `force_coefficient`, the fluid load of a solved motion or body, the wall of `[cosim]`,
and `wall_shear` and `wall_y_plus` of `[postprocessing]`. The flow is the same, unless a solved motion follows the load.

Use `wall_velocity` for a curved wall that turns in the frame of the run: a shaft, a turning cylinder, the casing of a fan in the
rotating frame. On a cylinder turning at `Omega` in fluid at rest the stress is `mu (dv/dr - v/r)`, and the written `wall_shear` of the
default lacks `v/r = Omega` on every mesh: 37.5 % of the stress between cylinders of radii 1 and 2. The default's reports are off by
an error of first order in the wall cell (1.6 % there on 128 x 32 cells). A wall at rest in the frame of the run has the same
`wall_shear` with both values. A curved wall that only translates is better served by the default (ADR 1305). With
`wall_velocity_projection = "tangential"` the facets of an irregular surface mesh do not move rigidly, and single faces are less exact.

`wall_velocity` is a located error with the compressible, multiphase and variable-density solvers.

| `solver.wall_loads.cell_offset` | meaning |
| --- | --- |
| `ignored` (default, also without the table) | the gradient across the wall is the difference between wall and wall cell over the normal distance |
| `corrected` | the same without the change of the velocity along the wall, where the centre of the wall cell lies aside of the normal through the centre of the wall face |

On a mesh whose wall cells are not skewed both give the same values up to rounding. On a skewed one the centre lies aside by `e`, at the
normal distance `dn`, and the default's gradient holds `(e/dn) . grad u` too:

- A wall that **moves along itself in the frame of the run** gets the false stress `mu Omega e/dn`, which no finer mesh takes away: a
  shaft or blade on a turning mesh, a casing seen from the rotating frame. Use `corrected` there.
- A wall **at rest**, or in translation: in laminar flow the error falls with the cell size. With a wall function on tetrahedra it does
  not, see the next section.

`corrected` acts on everything `stress` acts on, together with either of its values, and with a turbulence model as well. It also
completes the **momentum equation** where that leaves the same term out at walls and other faces with a fixed velocity: with
`non_orthogonal_correctors = 0` and `convection = "upwind"`, `"central"` or another scheme without a gradient, and with
`algorithm = "coupled"`. The flow then changes. With a corrector or a gradient scheme the equation has the term already, and only the
default's loads and wall shear lack it: with `corrected` they are the ones that the equation applies.

The speed that a wall function reads at the centre of the wall cell is not corrected.

`corrected` does **not** replace a non-orthogonal corrector, and without one it can make the flow worse. Use
`non_orthogonal_correctors = 1` or more with it on a skewed mesh: without one the internal faces keep an error of the same kind, and
the term at the walls alone can bring the flow nearer to the true one or further from it. In a skewed wedge of four rows of cells it
raised the largest error of the velocity from 1.26e-3 to 1.90e-3 m/s (ADR 1583, amendment 2).

#### Friction on tetrahedra (F-1751, ADR 1807)

In a steady channel the friction on the walls equals the force that drives the flow. On a mesh of tetrahedra at the wall, the `force`,
`force_coefficient` and `moment` reports do not show that by default, although the flow is in balance. The centre of such a cell lies
beside its wall face, and the report then leaves out a part that the momentum equation has and adds one that it does not have. Straight
channel, tetrahedra, 8 cells across, steady with `linear_upwind`, reported friction against the driving force:

| | default | both keys |
| --- | --- | --- |
| laminar | 1 % too high | equal to 0.01 % |
| k-omega SST with a wall function | 14 to 16 % too high | equal to 0.1 % |

To report the friction that the flow feels, set both:

    [solver]
    wall_loads = { stress = "wall_velocity", cell_offset = "corrected" }

- One key alone is not enough: in the laminar channel it gives 1.5 % too little or 2.7 % too much.
- Cells that stand upright on the wall, such as bricks or layers of prisms, do not need this.
- This is about what is reported. Whether the flow on tetrahedra is right is a different question.
- In a periodic case with a turbulence model, also set `turbulence.periodic_seam = { diffusivity = "pair" }`. By default the two sides of the
  seam can take different viscosities, which leaves a false force, and the friction cannot balance.
- The hint SV327 names the walls and reports of a case that this concerns.

How much it is on a fan: the passage of `cases/axial_fan_sector` (13 332 cells, laminar, solved in the rotating frame with one
corrector, so that the flow is the same with both values).

| | torque | axial force |
| --- | --- | --- |
| blade and hub, `corrected` against `ignored` | +0.33 % | +0.37 % |
| the blade alone | +0.36 % | +2.5 % (it is 6 % of the axial force of both) |
| blade and hub, against `ignored` with the same flow in the velocities of the laboratory, as a run with a turning mesh has them | +0.40 % | -0.21 % |

With `corrected` the loads from the velocities of the frame and of the laboratory are equal to rounding. As shipped, without a
corrector, the option changes the torque of blade and hub by +0.10 % and the corrector by +3.2 %. The case is laminar and
predicts no real fan; the change grows with the skewness of the wall cells and with the speed of the wall.

`corrected` is a located error with the compressible, multiphase and variable-density solvers, with `[mesh.overset]`, and with
`gradient_boundary = "dropped"` for the momentum equation.

## Landing on `solver.end_time` (ADR 0145)

A fixed-step transient run (`solver.dt`, or the `solver.max_courant` controller without the keys below; incompressible,
prescribed flow, variable density and VOF) adds its steps up to `solver.end_time`, and the added steps carry rounding
errors: 2000 steps of 0.05 reach 99.99999999999646, not 100. The last step depends on the remainder:

* When a step would stop short of the end time by less than 1e-6 of itself, it is lengthened to end exactly on the end
  time, instead of adding a step of a few picoseconds whose pressure is meaningless.
* A larger remainder is still taken as a separate, shorter last step. When that remainder is shorter than 5 % of the step,
  the run reports the warning `short_last_step` (`rcfd run` on stderr, the run's events), because the pressure of a much
  shorter step can be inaccurate: choose `solver.end_time` as a whole number of steps of `solver.dt`.

The adaptive controller below lands on the end time and on write times by its own rule.

A run whose summed steps end within the end tolerance (1e-12) of `solver.end_time` without a separate step (job 48S: 2,567
steps of 3/2567 reach 2.999999999999983) reports `solver.end_time` exactly as its final time: the last `iteration` event, the
`finish` event, the last stored snapshot, the monitors' last abscissa (ADR 0160). Only the time stamp changes: the solver's own
time, every field, the restart file and so a continued run are as before.

## Adaptive time stepping (F-209, ADR 0050 Part 2)

Adaptive time stepping applies to transient incompressible `piso` / `pimple` runs only (a located error otherwise). Every key
is optional.
With all keys unset (sentinel `0` / `false` / empty) the run is the fixed-`solver.dt` run (or the earlier
`solver.max_courant` controller) bit for bit. Setting any of them switches to the controller of ADR 0050, where `solver.dt`
is the first step and, unless `solver.max_dt` is given, the largest step.

| Key | Default | Meaning |
|-----|---------|---------|
| `solver.max_courant` | 0 | MAX Courant target (as before; with the keys below it joins the new controller) |
| `solver.max_courant_rms` | 0 | volume-weighted RMS Courant target; with `max_courant` the smaller step wins |
| `solver.dt_safety` | 0 (0.9) | the step aims at this fraction of the target |
| `solver.dt_growth` | 0 (1.2) | largest growth factor per step (>= 1) |
| `solver.dt_shrink` | 0 (0.5) | smallest factor per step |
| `solver.min_dt`, `solver.max_dt` | 0 (1e-3 dt, dt) | step limits [s] |
| `solver.error_tolerance` | 0 | local-error control by step doubling (implicit Euler, laminar constant density only): accepted when the relative velocity difference per unit time is below it; the global error then grows like tolerance x time |
| `solver.period`, `solver.steps_per_period` | 0 | period-based steps `dt = period / steps_per_period`, not combined with Courant or error control |
| `solver.extrapolate_initial` | false | start each step from the linear extrapolation of the two previous levels (changes the result at the time-error level) |
| `output.write_times` | empty | list of times on which a step lands (relative 1e-12); a numbered snapshot `snapshot_t<time>` is written when the run has an output directory |
| `output.write_time_interval` | 0 | land on every multiple of this interval |

Located errors:

* negative or inconsistent values (`min_dt > max_dt`, `dt_growth < 1`)
* a write time beyond `solver.end_time`
* `steps_per_period` without `period`
* error control with energy, scalars, turbulence, rheology, sources, lumped components, dynamic mesh, statistics,
  expression boundary conditions or `time_scheme` other than `euler`
* any of the keys on a steady run

Restart files of such runs carry the controller state.

Not wired: Aitken relaxation (library `stepctl::Aitken` only), local timescale factors, residual smoothing, the compressible
solver.

## `rheology` viscosity laws (F-110)

`rheology.model` selects `power_law`, `carreau`, `carreau_yasuda`, `cross`, `herschel_bulkley` or `bingham` (default
`newtonian`, which keeps `physics.nu`). The settings carry SI units:

| Setting | Unit |
| --- | --- |
| `zero_shear_viscosity`, `infinite_shear_viscosity`, `min_viscosity`, `max_viscosity` | Pa s (dynamic viscosities) |
| `time_constant`, `regularisation_time` | s |
| `yield_stress` | Pa |
| `consistency_index` | Pa s^n (the plastic viscosity for Bingham) |
| `power_index`, `yasuda_exponent`, `cross_exponent` | dimensionless |

`rheology.shift = "arrhenius"`, `"wlf"` or `"table"` adds a temperature dependence by time-temperature superposition
`mu(g, T) = a_T mu_ref(a_T g)`. The shift needs `energy.enabled`; with `model = "newtonian"` the reference viscosity is
`physics.nu * physics.rho`. Its keys are `reference_temperature`, `activation_temperature`, `wlf_c1` and `wlf_c2`. With
`"table"`, `a_T(T)` comes from `tables.<shift_table>` (input column `T`, output column `a_T`); a temperature outside the table
stops the run with a message unless the table clamps.

The apparent viscosity follows the shear rate `sqrt(2 S:S)` of the current velocity, is clamped to
`[min_viscosity, max_viscosity]`, divided by `physics.rho` and used on the faces of the momentum diffusion term (cell values
interpolated, relaxed with `rheology.relax`).

`rheology` works in steady SIMPLE/SIMPLEC (also with the energy equation) and in transient PISO/PIMPLE runs. It is not
combined with turbulence models, the compressible solver or a user-function viscosity (diagnostics). On a periodic seam each face
takes the viscosity of its own owner cell; `turbulence.periodic_seam.diffusivity = "pair"` gives both faces of a pair one value
(ADR 0212, see `k_omega_sst` above).

Not implemented: the transposed-gradient viscous term of a variable viscosity, yield-stress laws with a temperature shift,
checkpoints that carry the viscosity history.

## `solver.algorithm = "coupled"` block-coupled solver (F-032)

The steady block-coupled solver solves `(u, v[, w], p)` in one linear system per outer (Picard) iteration instead of the
segregated predictor/corrector of SIMPLE. The system has an implicit Green-Gauss pressure gradient in the momentum rows, and
continuity rows with an implicit Rhie-Chow face flux. It is solved by right-preconditioned GMRES with ILU(0) on the momentum
blocks and one AMG V-cycle (aggregation AMG) on the approximate pressure Schur complement.

Keys:

* `solver.alpha_u` is the implicit momentum relaxation (0.95 to 0.98 work on the cavity, where SIMPLEC is limited to about
  0.95). There is no pressure relaxation.
* `solver.pressure_rel_tol` and `solver.pressure_max_iter` control the Krylov solve (defaults 1e-3, 400).
* `solver.pressure_abs_tol` controls the absolute residual floor. It has to fit the size of the flow; a run in time says when it does not ([run-control.md](run-control.md), ADR 1727).

**A mesh one cell deep** (F-1482, [ADR 1608](adr/1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md)). The linear
solve stops when one norm over the momentum and the continuity equations has fallen by `pressure_rel_tol`. On one row of cells with a
large viscosity the momentum equations alone can bring it down, and the mass balance stays unsolved: such a box diverged at the default
1e-3. Set `solver.pressure_rel_tol = 1e-10` there. When three solves in a row have made the mass balance worse and more than a tenth of
the flow is missing, the run gives one `warning` with `kind = "mass_balance_unsolved"` that says so (see
[run-control.md](run-control.md)). The warning changes nothing in the run. The growth starts
from rounding, so such a run can look settled first and diverge later, and a run that ends in between is not warned by this: with one
side of the box moving and `nu = 100` the flow had settled at iteration 31, was 4e-3 of the wall speed away at 200, and was warned at 232.

**`solver.coupled_schur`** (`diagonal`, the default, or `row_sum`; F-1607, [ADR 1692](adr/1692-f1607-registration-the-row-sum-in-the-preconditioner-of-the-coupled-solver.md))
is another way out of the same divergence. In cells taller than about 1.34 times their length the pressure correction computed with the
diagonal of the momentum matrix is too large, and the error grows. `row_sum` computes it with the row sums, as SIMPLEC does. The
converged flow is the same; the number of iterations changes. It is an error with any other algorithm and with `solver.alpha_u = 1`.

Wave 19A (ADR 0029) added open boundaries, body forces, the energy equation and solid zones.

An open boundary is `velocity = "zero_gradient"` with `pressure = "fixed"` and `pressure_value` (outlets, and inlets with a
prescribed pressure). The face flux there follows from the cell velocity, the pressure difference and the Rhie-Chow term
inside the system. An open face with `pressure = "zero_gradient"` is a located error at `boundaries.<patch>.pressure`. With at
least one open face the pressure condition sets the pressure level and `solver.p_ref_cell` is not used.

`physics.body_force`, `physics.gravity` with `energy.buoyancy` (Boussinesq) and `energy.enabled` are accepted. The energy
equation is advanced after the flow in every iteration, as in the steady segregated algorithms (no chemistry heat, components
or zone sources). The balanced-force treatment keeps a hydrostatic or stably stratified fluid at rest.

Solid zones (`solids.<name>`, see the conjugate heat transfer section) may be combined with `coupled` without
`solver.frozen_flow`: the flow is solved in the fluid cells only. Solid cells are removed from the pressure-velocity system
(`u = 0`, `p = 0`), the faces between fluid and solid are no-slip walls with exactly zero flux (no Rhie-Chow bypass leak), and
only the energy equation sees the solids. Located errors:

* `solver.frozen_flow`: solids with a segregated algorithm and no `frozen_flow`, or `coupled` together with `frozen_flow`
* `solver.p_ref_cell`: reference cell inside a solid, closed domain; set a fluid cell explicitly because the default is cell 0
* `solids.<name>.zone`: a closed fluid region split by solids, or a fluid region without an open boundary
* `boundaries.<patch>.velocity`: non-zero prescribed flux through the boundary face of a solid cell
* `sources.<name>.type` and `mixing_plane.enabled`: an MRF zone or a mixing plane with `transient_coupled` together with solids
  ([ADR 1348](adr/1348-f1275-registration-solids-with-the-coupled-algorithm-start-again.md))

Still diagnosed with a located error: turbulence models, rheology, user functions, momentum sources, lumped components,
radiation, property laws, `bc_kind` conditions, zone sources, `solver.bulk_velocity`, `solver.non_orthogonal_correctors`,
periodic patches and scalars or species together with solids.

Known limits:

* steady only (no transient coupled solver)
* with gradient-based convection schemes the least-squares gradient of a fluid cell next to a solid sees the solid cell value
  (use `central`/`upwind` for verification)
* next to a prescribed-flux inlet the pressure shows a decaying odd-even mode (ADR 0029 addendum, A3)

## `scalars`, `species` and `properties` (F-053)

`scalars.<name>` and `species.<name>` transport extra variables on the flow flux of a steady run (`simple`, `simplec`,
`coupled`) or a transient incompressible run (`piso`, `pimple`, wave 15A: one implicit step per time step with
`solver.time_scheme`). Other algorithms are rejected with a located diagnostic. The equation is
`div(phi s) - div(D grad s) = S` with constant density, the momentum convection scheme (`solver.convection`) and the shared
scalar routine that also solves the temperature (`rcfd_fv::scalar`).

Per entry:

* `diffusivity` [m^2/s] or `schmidt` (D = nu/Sc, which follows a temperature-dependent or non-Newtonian face viscosity)
* `initial`
* `source` (value per second, uniform)
* `relax` (default 1): under-relaxation in a steady run. 1 is the fastest and right on most meshes. The problem is linear, but part of
  the diffusion over slanted faces is taken from the iteration before, and where steep cells meet a jump of the diffusivity the scalar
  then grows from one iteration to the next. rcfd lowers `relax` by itself when that happens, see
  [`solver.growth_guard`](#a-carried-quantity-that-grows-solvergrowth_guard). `res_<name>` does **not** show it: it is normalised with
  the size of the values and stays near 1 while they explode. Look at the smallest and largest value, which the log line and the
  status give as `range_<name>`
* `boundaries.<patch>` with `type` = `zero_gradient` (default) | `fixed` | `gradient`, `value` and, for `fixed`, a
  dimensionless `value_expression` of x, y, z (F-104)

Fields appear as `sim.field("<name>")`, in VTU output and in `res_<name>` monitors (usable in `convergence`).

Reports: `scalar_flux` (`scalar`, optional `patch`) is the net discrete outflow through a patch, or the conservation
imbalance of all boundaries minus the integrated source when no patch is given. `scalar_average` is the volume average.

`species.<name>` are mass fractions of a mixture. All but one are transported and the balance species (`remainder = true`,
else the last one by name) is closed by difference `Y_N = 1 - sum Y_i`, so the fractions sum to one to round-off. The balance
species takes no transport data and no boundary conditions (it follows from the others). The initial fractions and the fixed
values on a patch must sum to one (diagnosed).

Every transported species is conserved separately: the net boundary outflow (convection plus diffusion, from the same boundary
coefficients as the matrix) vanishes to round-off. The balance species inherits the flow solver's mass imbalance, which
`solver.pressure_abs_tol` (default tolerance-limited at about 1e-11 of the volume flow) can drive to 1e-16.

Not covered: variable density, mixture-averaged or multicomponent diffusion (a constant diffusivity per species) and reactions
(a first-order sink can be given as a zone source, see "Wave 15A" below).

`properties.viscosity` (dynamic, Pa s), `properties.conductivity` and `properties.specific_heat` each take a `law`:

* `constant` (default): the `physics` value
* `polynomial`: `coefficients` c0, c1, ... of T in kelvin
* `sutherland`: `reference_value`, `reference_temperature`, `sutherland_constant`; value times (T/T_ref)^1.5 (T_ref+S)/(T+S)

The three keys need `energy.enabled` and a steady SIMPLE/SIMPLEC run. The viscosity enters through the face viscosity
`mu(T_f)/rho` (the path of `rheology`, with which and with a turbulence model or a user-function viscosity it is rejected); on a
periodic seam `turbulence.periodic_seam.diffusivity = "pair"` gives both faces of a pair one value (ADR 0227, see `k_omega_sst`
above).
Conductivity and specific heat give the energy-equation diffusivity `k(T_f)/(rho cp(T_f))`, and `heat_flow` reports use the
law at the wall temperature. The density stays constant. No property data is shipped: the constants are inputs (the material
library F-111 provides sourced data).

Wave 21B (F-220, ADR 0036) adds three more laws to the same three keys:

* `law = "piecewise_linear"`: `temperatures` strictly increasing, K, and `values` of the same length; linear interpolation,
  exact at the nodes
* `law = "piecewise_polynomial"`: `breakpoints` (n + 1 strictly increasing range limits [K] of n pieces), `piece_order` m >= 1
  and `piece_coefficients` (n x m coefficients piece by piece, lowest power first, in the absolute temperature T in kelvin);
  the pieces need not join
* `law = "vogel"`: meant for the viscosity, accepted on every key; `vogel_a` > 0, `vogel_b`, `vogel_c` in K:
  `mu = a exp(b / (T - c))`, T > c

Outside the table, `extrapolation` is `clamp` (default; holds the end value), `linear` (continues the end segment) or `error`
(NaN outside the range, which the finiteness checks of the solvers may report; it does not stop the run). Malformed tables are
located errors (`properties.<key>.temperatures[i]`, `.values`, `.piece_coefficients`, `.vogel_a`, ...). The default laws and
all recorded baseline hashes are unchanged.

The library in `rcfd_core::tabular` also has the Tait compressible-liquid density and a pressure-temperature table with
saturation line and phase selection; these are NOT reachable from the case tree because the incompressible solvers keep a
constant density.

### Material library (F-111)

`rcfd_core::fluids` and `rcfd_core::iapws` are Rust APIs (no case keys of their own; the `properties` laws above and the F-105
tables carry their data into a case). They provide:

* NASA-polynomial species (N2, O2, AR, H2O, CO2, CH4, H2)
* mass/mole-fraction conversion
* mass-weighted and ideal-volume mixing
* Wilke's gas-mixture rule
* ideal-gas, Redlich-Kwong and Peng-Robinson equations of state (roots, density, fugacity, residual enthalpy, saturation
  pressure)
* water and steam from IAPWS-IF97 regions 1 and 2 (273.15-1073.15 K, up to 100 MPa, outside region 3) with the IAPWS viscosity
  and conductivity correlations

Ready-to-paste `properties` laws for air at 100 kPa, valid 200-600 K (cubic fits to the CRC/NIST gas tables, see
`docs/reference-data.md`; Sutherland's law with the textbook air constants is within 1 % for the conductivity at 300-500 K but
not for the viscosity, -0.2 % at 300 K, -1.1 % at 400 K, -1.5 % at 500 K):

```toml
[properties.viscosity]
law = "polynomial"
coefficients = [2.6e-7, 7.532142857142829e-8, -5.571428571428524e-11, 2.4999999999999777e-14]
[properties.conductivity]
law = "polynomial"
coefficients = [-9.4e-4, 1.1165476190476213e-4, -8.071428571428652e-8, 4.16666666666674e-11]
```

## `sources` momentum sources (F-031)

`sources.<name>` adds a momentum source in a cell zone of a `simple`, `simplec`, `piso` or `pimple` run (ADR 0045: the
transient algorithms use the same mechanism, evaluated at the start of every outer iteration, so the solution-dependent
Lorentz force and porous sink follow the PIMPLE outer loop; with `piso` it is evaluated once per step from the old-time
velocity). `rotating_frame` sources run with `pimple` on a static mesh (ADR 0183 P-C, below), or in a case with `[cosim]`,
whose wall then moves in the frame (F-1440, [co-simulation](cosimulation-protocol.md)), and are rejected with `piso`;
`mrf` sources, `solver.time_advance = fractional_step`, the `coupled` and compressible /
variable-density algorithms are rejected with a located diagnostic at `sources.<name>.type`. The exception is an `mrf` zone
with `compressible.mrf = true`, below.

`zone` is `all` (default), `box` (cells whose centres lie in `[box_min, box_max]`, metres) or `cell_zone` (a named zone of an
imported mesh). A face belongs to the zone when both its cells do.

`type` selects:

| `type` | Keys | Meaning |
| --- | --- | --- |
| `porous` | `model = ergun`: `porosity` (0 < e < 1), `particle_diameter` [m]. `model = darcy_forchheimer`: `permeability` K [m^2], `inertial_resistance` C2 [1/m] | implicit sink `-(nu/K + C2 \|u\|/2) u` per unit mass, superficial-velocity formulation (the porosity does not enter the transport terms). Ergun maps to `1/K = 150 (1-e)^2/(e^3 d^2)`, `C2 = 3.5 (1-e)/(e^3 d)`; `\|u\|` is lagged one iteration |
| `rotating_frame` | `rotation_axis` (default +z), `rotation_origin`, `angular_velocity` [rad/s], `centrifugal` (default true) | relative-velocity form: `-2 Omega x u - Omega x (Omega x r)`. The centrifugal part is analytic at cell and face centres, the Coriolis part uses the previous iterate (boundary faces: the boundary velocity). Wall velocities are given in the rotating frame. `centrifugal = false` keeps Coriolis only (needed for periodic domains). With `pimple` (ADR 0183 P-C; static mesh, iterative time advance) the acceleration is re-evaluated from the current iterate at the start of every outer iteration, and the body-force flux of periodic faces uses the pair mean of `rAU` (ADR 0080); `piso` is refused |
| `mrf` | `rotation_axis` (default +z), `rotation_origin`, `angular_velocity` [rad/s], `cyclic_seams` (default false) | multiple-reference-frame (frozen rotor) zone, absolute-velocity formulation (ADR 0008): the solved velocity stays absolute, momentum in the zone is convected with the relative flux `phi - (Omega x r).S` and gets the lagged acceleration `-Omega x u`; boundary conditions are absolute (a wall rotating with the zone is given `Omega x r` by `velocity_expression_x/y/z`). The interface to the rest of the mesh (an ordinary internal face set, also a non-conformal one from `annulus_3d_interface`) carries absolute momentum, which is the frozen-rotor treatment. `cyclic_seams = true` (ADR 0113) gives the frame flux also to the faces of a rotationally cyclic pair whose two sides are in the zone (a seam pair is an internal face cut in two; the cyclic rotation must be about the MRF axis, otherwise the pair mismatch `|F_f + F_g|` is a located error) and counts the lagged cyclic partner coefficients in the SIMPLEC `rAtU`; without it a zone with cyclic seams is refused. The case-tree mesh for it is `annulus_3d_sector` (ADR 0116); the `axial_fan_sector` hub, shroud and blade faces fail the revolution check, and a mesh file does not carry the cyclic rotation. |
| `acceleration` | `acceleration` [m/s^2] | constant acceleration in the zone |
| `actuator_disk` | `thrust` [N] (signed), `direction` (required, non-zero), `profile` = `uniform` (default) \| `linear_r` (force density proportional to the distance from the disk axis; needs `disk_centre`), `disk_centre` [m], `disk_axis` (default `direction`), `torque` [N m] about `disk_axis` (0 = no swirl; needs `disk_centre`), `density` [kg/m^3] (0 = `physics.rho`), `distribution` = `smooth` (default) \| `cell` | actuator disk (ADR 0036): the total force `thrust` is spread over the cells of the zone as a body force; the integral is exactly `thrust` (and `torque`) to round-off. `smooth` spreads the loading over one cell layer around the zone so that edge cells carry no unbalanced half force; `cell` is the raw top-hat (a jet of order sqrt(a dx) forms at the disk edge, see ADR 0036 A4c). Momentum-theory helpers are in `rcfd_fv::actuator`. |
| `lorentz` | `magnetic_field` [T] (required, non-zero, uniform), `conductivity` sigma [S/m] (required > 0), `applied_electric_field` [V/m] (default 0), `potential` = `none` (default) \| `solve` | MHD Lorentz force `J x B / rho` of a liquid conductor at low magnetic Reynolds number (ADR 0039), `J = sigma (E_ext - grad phi + u x B)`. `potential = none`: `grad phi = 0`, explicit part `J_c x B / rho` with `J_c = sigma E_ext` plus the implicit sink `sigma B^2/rho` (components of `u` perpendicular to `B`); `solve`: the potential equation `-div(sigma grad phi) = -div(sigma (E_ext + u x B))` is solved each iteration with the `boundaries.<patch>.electric*` conditions of the `electric` section (insulated by default; one cell is pinned when no patch fixes the potential). Output fields `lorentz_force_x/y/z` [m/s^2] and `current_density_x/y/z` [A/m^2]. Steady SIMPLE/SIMPLEC only; Joule heating, varying `B` and the induced field are not modelled (ADR 0039). Closed-form check: Hartmann channel flow, `crates/rcfd-api/tests/mhd.rs` |

A `rotating_frame` zone that ends inside the mesh is refused, because the velocity is relative in the zone and absolute
beside it. Where the zone ends at planes across the axis, one key changes the velocity there (frozen rotor, F-1484,
[ADR 1612](adr/1612-f1484-registration-a-plane-between-a-turning-passage-and-a-resting-room-changes-the-frame.md)):

| Key | Meaning |
| --- | --- |
| `sources.<n>.frame_change` | `true`: the faces between the zone (`box` or `cell_zone`) and the rest become the patches `<n>_frame` and `<n>_room`, joined as a periodic pair, over which the velocity changes its frame and everything else passes. They need no `boundaries` entry. With `simple` and `simplec`, laminar only: every turbulence model is refused, because none has been checked beside it yet ([ADR 1612](adr/1612-f1484-registration-a-plane-between-a-turning-passage-and-a-resting-room-changes-the-frame.md)). `simple` needs `solver.alpha_p` below its default of 1, about 0.3, with or without the plane. Velocities given or read are relative in the zone and absolute outside: a casing that rests is `-Omega x r` as far as the zone reaches and 0 behind it. Refused by name: an edge that is not made of planes across the axis (a cylinder), a second frame or `mrf` zone, motions, energy, scalars, particles, more than one phase, solids, moving, sliding or adapted meshes. `false` (default): no change, and the zone must not end inside the mesh |

**What is shown for the key:** laminar vortices with an exact answer, air at rest and backflow among them, on a sector without
blades. **Not shown:** any passage with blades and any accuracy of a turbulent flow over the plane.

Not refused without the key, because nothing is wrong there: a zone whose edge is made of boundary patches, a frame at rest,
two zones of the same frame side by side, an edge at a solid, a frozen flow.

A `rotating_frame` source on `pimple` can take its speed from a motion of `[motions]` (F-1071, ADR 1259):

| Key | Meaning |
| --- | --- |
| `sources.<n>.motion` | The motion that gives the frame its speed at the end of every step, about the motion's axis through its origin: prescribed (`angular_velocity` or `angle_expression`) or solved (the fluid torque on the walls that turn with the frame, read at the start of the step, and the connectors). In place of `angular_velocity`, `rotation_axis` and `rotation_origin`, which are refused beside it. Empty (default): `angular_velocity` |
| `sources.<n>.laboratory_walls` | With `motion`: the walls at rest in the laboratory, surfaces of revolution about the axis, written `velocity = "fixed"` with value 0. The run gives them the velocity `-Omega x r` at the end of each step, and the static pressure has no normal gradient there. The other walls turn with the frame |

The momentum equation gains `-dOmega/dt x r`, with `dOmega/dt` the time scheme's own difference of the frame's speeds, so
fluid at rest in the laboratory stays at rest in time for any `Omega(t)`. A constant prescribed `angular_velocity` gives the
run of `sources.<n>.angular_velocity` bit for bit. The monitors `frame_angle_<n>` (rad) and `frame_speed_<n>` (rad/s) hold the
motion at the end of each step. An `mrf` zone with a motion is refused (MO006: a frozen rotor), and so is a motion with
`simple` or `simplec`. A solved motion turns one frame, needs `centrifugal = true`, laminar flow and a constant viscosity;
on a sector mesh the torque is multiplied by the number of sectors. A run whose frame speed varies writes no restart file
and refuses `restart.from`; `--continue-from` a transient file is an error that names the motion (F-1473, ADR 1606). An inflow or outflow that is steady in the laboratory must be written in the frame by the user.

MRF validation errors (path `sources.<name>...`):

* zero `rotation_axis`
* non-finite `angular_velocity`
* a zone without cells
* a zone boundary (walls, symmetry planes, the interface) that is not a surface of revolution about the rotation axis (the
  frame flux `(Omega x r).S` must vanish there; planar interfaces perpendicular to the axis and cylindrical ones qualify)
* an MRF zone sharing cells with another MRF zone or a `rotating_frame` source
* transient algorithms (`piso`, `pimple`, `coupled`; the transient `mrf` combinations are not built, ADR 0045 D4)

Pseudo-transient time steps use the absolute flux.

With `compressible.mrf = true` (default `false`) the `mrf` zones also run with `solver.algorithm = "compressible"` and
`compressible.mode = "steady"` (F-1413, ADR 1531); with another algorithm the key changes nothing. The keys of the zone are the
same, and so are the unknowns: the absolute velocity, with absolute states at the boundaries. Differences to the
incompressible zone:

* The slip walls of the zone turn with it, blades included, and may have any shape. A slip wall that is a surface of revolution
  turns or stands still with the same result. No setting gives the walls a speed.
* Open patches, the patches of a mixing plane and the interface to other cells must be surfaces of revolution.
* Refused: `compressible.mode = "transient"` (at `compressible.mrf`), `cyclic_seams = true`, a `sponge_form` and
  `compressible_bc = "mass_spring_damper"` on any patch, a `field` register as the zone.
* A pair of rotationally periodic patches in the zone turns with it, without a key (F-1424, ADR 1540): the pair must turn about
  the axis of the zone, with both sides in it. One blade passage then stands for the row; see below.
* Along a streamline of the zone the rothalpy `H - omega r u_theta` is constant (Wu 1952, eq. (9)). With
  `compressible.mixing_plane` the zone can end at a mixing plane, and the swirl of the row passes to the next one.

Rotationally periodic patches on the compressible solver (F-1424, ADR 1540): a rotational pair of the mesh (generator
`annulus_3d_sector`, or `mesh.periodic_pairs` with `type = "rotational"`) is coupled as an inner face, in steady and transient
runs, with and without an `mrf` zone or a mixing plane. Its patches keep `compressible_bc = "auto"`.

* With `reconstruction = "first_order"` one passage gives the full circle cell by cell. A limited reconstruction acts on the
  Cartesian velocity components, so there this holds for passages of 90 and 180 degrees only; at another angle the two
  differ, as the passages of the circle differ among themselves; the size of that in a real row is not measured.
* The two sides of a mixing plane must cover the same angle, as their band areas are compared.
* Values at open patches (`velocity_value`, `flow_direction`, a far field) are taken as given: one that is not along the axis does
  not repeat from passage to passage. This is not checked.
* Refused: a translational pair (at `mesh`), a condition or a sponge on a periodic patch, a sponge or a `mass_spring_damper`
  wall anywhere beside a pair, `dynamic_mesh`, a periodic patch as a side of the mixing plane.

Not validated: any pump or turbine benchmark, turbulence models or the energy equation with an MRF zone. The checks are in
ADR 0008 and `crates/rcfd-api/tests/mrf.rs`.

Limits:

* `mrf` is steady-only, and `rotating_frame` is steady or `pimple` (the transported RANS models are steady-only, so a
  `pimple` run with it is laminar, LES or mixing length).
* The viscous porous term uses `physics.nu`.
* In transient runs the sources use the velocity of the previous outer iteration (one evaluation per step with `piso`:
  first-order lag of the solution-dependent parts, e.g. the explicit part of the Lorentz force; raise `solver.n_outer` to
  converge it).
* The stability of the transient algorithm at viscous numbers `nu dt/dy^2` above about 3 is a separate limit (ADR 0045
  addendum).
* The non-conformal join of F-114 handles planar interfaces only, so an MRF zone with a non-conformal interface is limited to
  interfaces perpendicular to the axis.

Examples: `cases/packed_bed/packed_bed.toml`, `cases/rotating_channel/rotating_channel.toml`.

## `chemistry` finite-rate and turbulent combustion chemistry (F-054, ADR 0027)

`chemistry` adds reactions between the `species.<name>` mass fractions of a constant-density incompressible case (steady or
transient). Compressible and variable-density engines are refused.

The mechanism is a CHEMKIN-format file (`mechanism`, plus `thermo`) or inline text (`mechanism_text`, `thermo_text`). Every
mechanism species must be a `species` entry and vice versa (species not in the mechanism are refused), located by path, with
the line inside the mechanism text in the message. Files are confined to the sandbox when there is one. No mechanism is
shipped.

| Key | Default | Meaning |
| --- | --- | --- |
| `model` | `off` | `off` \| `finite_rate` (Arrhenius) \| `eddy_dissipation` (irreversible reactions, needs `k_epsilon` or `k_omega_sst`; epsilon = 0.09 k omega for SST) \| `finite_rate_eddy_dissipation` (minimum of the two for a positive kinetic rate) \| `edc` (Eddy Dissipation Concept, fine-structure reactor integrated over tau*) |
| `density` | -1 (unset) | cell density for the rates; required, must equal `physics.rho` (relative 1e-12) |
| `heat_release` | false | couple the enthalpy release to `energy` (constant `cp`: `dT/dt = -sum h_k omega_k / (rho cp)`); requires `energy.enabled` |
| `heat_capacity` | -1 (unset) | required with `heat_release`, must equal `physics.cp` |
| `temperature` | -1 (unset) | fixed temperature of the chemistry (K) when the energy equation is off; refused when it is on |
| `minimum_temperature` | 0 (off) | cells colder than this are not integrated |
| `rtol`, `atol_species`, `atol_temperature` | 1e-8, 1e-14, 1e-8 | tolerances of the stiff cell integrator |
| `eddy_dissipation_a`, `eddy_dissipation_b` | 4.0, 0.5 | Magnussen-Hjertager constants (UNVERIFIED, see `docs/reference-data.md`) |
| `eddy_dissipation_product_limit` | true | include the product-limited term; false is the reactant-only form |
| `edc_c_xi`, `edc_c_tau` | 2.1377, 0.4082 | EDC constants (secondary source, see `docs/reference-data.md`) |
| `acceleration` | off | acceleration of the transient `finite_rate` step (F-223, ADR 0053): `off` (direct integration of every cell), `cluster` (one integration per group of cells within `accel_tolerance` in the scaled max-norm, 100 K and 0.01 in mass fraction; the other cells receive the representative's increment; tolerance 0 is bit-identical to `off`), `isat` (in-situ adaptive tabulation, Pope 1997, tabulation error `accel_tolerance`, table reset when `dt` changes). Located errors: other closures, the steady algorithms, an unset tolerance |
| `accel_tolerance` | -1 (unset) | tolerance of the acceleration; an error when `acceleration` is not `off` and it is unset, an error when given with `off`; `isat` needs a value > 0 |
| `write_rates` | false | also write the cell arrays `wdot_<species>` [mol/m3/s] (net production rate of the closure on the final fields; for `edc` the kinetic rate of the cell state) and, with `heat_release`, `heat_release_rate` [K/s] (the temperature source of the energy balance) to `solution.vtu` (ADR 0037 D2) |

Outputs of the run path (`rcfd run`, service `run.headless`, `write_results`; ADR 0037): `chemistry.json` whenever `model` is
not `off`, with these entries:

* `model`
* `mechanism {species, reactions, elements}`
* per species `{min, max, volume_mean}`
* `mass_fraction_sum {min, max}`
* `temperature {min, max, source}`
* `element_moles` (moles of element atoms in the domain, `sum V rho sum_k Y_k a_ke / W_k`)
* `density`
* `cells`
* only when `acceleration` is not `off`, an `acceleration` object (`cluster`: `steps`, `cells`, `integrations`; `isat`:
  `steps`, `queries`, `retrieved`, `grown`, `added`, `direct`, `records`)

The species themselves are user scalars and are in `solution.vtu`. `Simulation::step` already advanced the chemistry (transient
Lie splitting after the scalar sweeps, steady source form before the scalar solve); the binary and the service therefore give
bit-identical fields to the in-process run (ADR 0037 C1, C2).

Transient runs (`piso`, `pimple`) use Lie operator splitting: after the flow step and the transport sweeps every cell is
advanced by the stiff integrator over `dt` and the species and temperature are written back (first order in `dt`).

Steady runs use a source form: the net rate is an explicit source with a diagonal implicit sink (finite-difference, plus
Patankar's coefficient for negative sources), the heat release a lagged source of the energy equation.

A chemistry failure stops the run with the cell index.

Limits:

* constant density
* sequential cell loop (tabulated or clustered chemistry only through `acceleration` on the transient `finite_rate` step; ISAT
  and DRG are also library tools in `rcfd-reactor`: `isat`, `drg`, `cluster`)
* no Strang splitting
* no thickened-flame or flamelet models
* no comparison with published flames (F-054 stays `partial`)

Library additions in `rcfd-reactor` (F-129, ADR 0053, no case keys; mixture fraction and flamelet quantities are not wired
into the case tree):

* `mixfrac` (mixture fraction, HP equilibrium table, beta-PDF mean, Burke-Schumann)
* `flamelet` (steady laminar flamelet equations, chi_st continuation table)
* `progress` (premixed progress variable, phase-plane front speed)

Further library additions (no case keys):

* `pollutants` (extended Zeldovich thermal NO rate, rate constants as inputs)
* `network` (pre-exponential sensitivities, PSR into plug flow)
* `json` (mechanism interchange, format `rcfd-mechanism` version 1)
* optional NASA nine-coefficient thermodynamics in `Species::nasa9`

## `components` lumped zone components (F-113, ADR 0012)

`components.<name>` adds a lumped component to a constant-density run (`solver.algorithm` `simple`, `simplec`, `piso` or
`pimple`). The coupled solver, ideal-gas runs, `solver.time_advance = fractional_step` and `dynamic_mesh` are a located
diagnostic at `components.<name>.type`.

ADR 0045 evaluates the face jumps and network pressures every outer iteration of the transient algorithms and the
heat-exchanger heat sources once per step from the flux and temperature of the previous step.

`type` selects:

| `type` | Keys | Meaning |
| --- | --- | --- |
| `fan` | `zone` (`all`, `box` with `box_min`/`box_max`, `cell_zone`), `direction` (flow direction, required), `curve_flow` [m^3/s] strictly increasing, `curve_pressure` [Pa], `relax` (default 0.5) | pressure rise `dp(Q)` (piecewise-linear fan curve, end values held) applied as a pressure jump on the internal faces of the downstream boundary of the zone; `Q` is the volume flow through them. The applied rise is under-relaxed (`relax`, first evaluation relaxed from zero) |
| `porous_jump` | `zone`, `direction`, `thickness` t [m], `permeability` alpha [m^2], `inertial_resistance` C2 [1/m] | thin Darcy-Forchheimer jump `dp = (mu/alpha) t v + C2 t rho v^2/2` (`v` = face-normal superficial velocity) on the downstream boundary faces of the zone; the viscous part is implicit, `abs(v)` is lagged |
| `heat_exchanger` | `zone`, `direction`, `mode` = `fixed_duty` (`duty` [W], negative for a radiator) or `effectiveness` (`effectiveness`, `secondary_temperature` [K], `secondary_capacity_rate` [W/K], 0 = infinite) | uniform energy source over the zone volume; effectiveness mode uses `Q = eps C_min (T_secondary - T_in)` with `T_in` the flux-weighted upstream temperature of the zone entry faces. Needs `energy.enabled` |
| `heat_exchanger` (`mode = "ntu"`) | `arrangement` = `counterflow` (default) \| `parallel` \| `crossflow_unmixed` \| `crossflow_cmax_mixed` \| `crossflow_cmin_mixed` \| `shell_and_tube`, `ua` [W/K] (required > 0), `secondary_temperature` [K], `secondary_capacity_rate` [W/K] (0 = infinite), or `dual_cell = true` with a `[components.<n>.secondary]` table (`zone`, `box_min`, `box_max`, `cell_zone`, `direction`, `loss_coefficient`, `loss_linear`) | effectiveness-NTU macro cell (ADR 0039): `C_p = rho cp Q` of the actual zone flow, `NTU = UA/C_min`, `Q = eps(NTU, Cr) C_min (T_s,in - T_p,in)`; with `dual_cell` the secondary stream is a second flow-through zone whose inlet temperature and flow are measured and which receives exactly `-Q` (energy conserved to round-off). Monitors `<n>_eps`, `<n>_ntu`, `<n>_sec_flow`, `<n>_sec_t_in`, `<n>_sec_duty` |
| `heat_exchanger` (any mode) | `loss_coefficient` K, `loss_linear` r1 [Pa s/m] (default 0 = none) | pressure-loss closure on the downstream interior plane of the zone, `dp = K rho v^2/2 + r1 v` (needs an interior plane like `fan`); monitor `<n>_dp` |
| `fan_boundary` | `patch` (fixed-pressure boundary), `curve_flow`, `curve_pressure`, `reference_pressure` [Pa], `relax` | patch static pressure `p_ref + dp(Q_in)` with `Q_in` the volume flow into the domain through the patch (piecewise-linear curve, lagged and relaxed like `network_outlet`, the first evaluation takes the curve value at the initial flow; dynamic head not added). A lossless duct between two pressure boundaries diverges in the segregated iteration: give it a distributed resistance. Vent: `bc_kind = "vent"`; porous jump: `porous_jump` above |
| `network_outlet` | `patch` (fixed-pressure boundary), `reference_pressure` [Pa], `resistance_linear` R1 [Pa s/m^3], `resistance_quadratic` R2 [Pa s^2/m^6], `relax` | the patch pressure follows `p_ref + R1 Q + R2 Q abs(Q)` of the flow through the patch (lagged, relaxed) |

Monitors: `<name>_flow` [m^3/s] and `<name>_dp` [Pa] (fan rise, analytic jump drop at the current flow, network patch
pressure) or `<name>_duty` [W] and `<name>_t_in` [K].

Validation errors are located (`components.<name>.curve_flow`, `.direction`, `.patch`, `.effectiveness`, `.type`, `.zone`,
`.thickness`, ...). A fan or jump zone needs an interior plane on its downstream side. Pressure-driven loops with little
resistance are stiff: use a small `relax` (0.02 in the ADR 0012 network test).

Not done: 1D network coupling beyond the lumped outlet relation, shell-and-tube or porous exchanger domains.

Checks and measured results: ADR 0012, `crates/rcfd-api/tests/lumped.rs`. The NTU exchanger, loss closure, dual cell and
`fan_boundary` (ADR 0039): `crates/rcfd-api/tests/heat_exchanger.rs`, library `rcfd_fv::hx`
(`crates/rcfd-fv/tests/heat_exchanger.rs`).

## `radiation` grey radiation (F-130, F-052, ADR 0012)

`radiation.model` is `none` (default), `rosseland` or `p1`. `rosseland` and `p1` need `energy.enabled = true` and a steady
SIMPLE/SIMPLEC run. Keys: `absorption_coefficient` a, `scattering_coefficient` sigma_s [1/m] (extinction a + sigma_s must be
positive), `refractive_index` n.

* `rosseland` adds the radiative conductivity `16 sigma n^2 T^3 / (3 beta)` to the energy diffusion (optically thick media).
* `p1` solves the incident radiation `G` with Marshak boundary conditions using the wall emissivity
  `boundaries.<patch>.emissivity` in (0, 1] (default 1; patches with `velocity = symmetry` are reflecting), couples
  `a (G - 4 sigma n^2 T^4)` linearised into the energy equation, and exposes the field `G` (`field("G")`) and
  `Simulation::radiative_heat_flow(patch)`.

Conductive wall heat flow is still the `heat_flow` report (set its `conductivity`).

Not done: non-grey band models, WSGG, discrete ordinates, surface-to-surface radiation, transient and ideal-gas runs.

## `udf` user functions (F-122)

`udf.<name>` loads a sandboxed WebAssembly module (`file`, `fuel_per_call`). The module may import nothing.
`momentum_source`, `viscosity` and `monitor` select the roles it plays. `boundaries.<patch>.velocity_udf` names a module whose
`velocity_profile` export supplies a fixed velocity.

Hook catalogue v2 (F-239) adds further roles:

* `conductivity`: thermal conductivity per face
* `energy_source`: W/m^3 per cell
* `initialise`: initial velocity, pressure, temperature per cell
* `at_end`: an integrand evaluated once when the run ends, monitor `udf_end_<name>`

Also in catalogue v2, `boundaries.<patch>.temperature_udf` (with `temperature = "fixed"`) and
`boundaries.<patch>.heat_flux_udf` (with `temperature = "heat_flux"`) supply boundary temperatures and wall heat fluxes per
face, and `scalars.<name>.source_udf` a passive-scalar source.

Source and property roles act in steady SIMPLE/SIMPLEC runs only. The ABI, limits, scope and failure behaviour are in
`docs/udf-abi.md`.

## Caveats

* k-epsilon is steady-only and incompressible, without heat transfer.
* k-omega SST: same limits. Its skin friction and channel velocity depend on the first-cell y+
  (flat plate Cf rises as y+ falls: -10.5 percent against White's formula at y+ 2 down to
  -4.8 percent at y+ 0.1; channel bulk velocity +5.4 percent at y+ 2 to +1.4 percent at 0.25);
  the validated accuracy statements are in the roadmap note of F-043.
* The compressible solver is inviscid and explicit; there is no implicit option.

## `registers` and `initial.patches` (F-124, ADR 0011)

`registers.<name>` defines a named set of cells; see `docs/interchange-formats.md` for the semantics.

| Key | Default | Meaning |
| --- | --- | --- |
| `type` | `box` | `box`, `expression`, `field`, `boundary_adjacent`, `cell_zone` or `combine` |
| `box_min`, `box_max` | none | corners of the box (`box_max` above `box_min` in every component) |
| `expression`, `above`, `below` | none, -1e300, 1e300 | expression of the cell centre x, y, z (lengths with units); selects `above <= value <= below` (SI, inclusive) |
| `field`, `above`, `below` | `velocity_magnitude`, -1e300, 1e300 | `field` (ADR 0095): selects `above <= value <= below` of the initial `velocity_magnitude`, `ux`, `uy`, `uz`, `pressure` (kinematic) or `temperature`, taken after the uniform values, velocity expressions and the user-function initialise hook and before `initial.patches`; evaluated once, not during the run; needs `initial.method = "uniform"`; usable only by `sources.<n>` and `initial.patches` of velocity, pressure or temperature (other uses give a located error at `registers.<n>.type`) |
| `patches`, `layers` | none, 1 | `boundary_adjacent`: patches and number of cell layers |
| `cell_zone` | none | mesh cell zone name |
| `operation`, `operands` | `union`, none | `combine`: union, intersection, difference or complement of the named registers |
| `grow`, `shrink`, `neighbours` | 0, 0, `faces` | dilate / erode the result; adjacency by faces or by points |

`sources.<n>.zone = "register"` with `register = "<name>"` restricts a source.

`initial.patches.<n>` has `register`, `variable` (`velocity`, `pressure`, `temperature`, and the turbulence quantities `k`,
`epsilon`, `omega`, `nutilde`) and `value` (3 numbers for velocity, 1 otherwise) and overwrites the initial field inside the
register. A turbulence variable needs a turbulence model that has it, else a located error at
`initial.patches.<n>.variable`.

Errors name the setting, for example `sources.bed.register: unknown register 'x'
(registers: core)` or `registers.x.patches: the mesh has no patch 'nope' (patches: ...)`.

## Wave 15A: initialisation methods, zone sources, user transport equations (F-205, F-201, F-202, ADR 0019)

### `initial.method` (F-205)

| Key | Default | Meaning |
| --- | --- | --- |
| `initial.method` | `uniform` | `uniform` (the existing start, bit-identical), `potential` or `coarse` |
| `initial.coarse_factor` | 2 | `coarse`: the cell counts of the generated mesh, or of the recipe of a built mesh file, are divided by this factor (2 to 8) |
| `initial.coarse_iterations` | 200 | `coarse`: iteration cap of the coarse pre-solve |

`potential` and `coarse` both apply to the steady `simple` / `simplec` algorithms. The start only changes the initial
field; the converged answer is the one the case defines.

`potential` solves a Laplace problem `div(grad psi) = 0` for a scalar potential. The normal velocity of the velocity boundary
conditions is the Neumann data, and patches with a fixed pressure take `psi = 0`. The run starts from `u = grad psi` and the
Bernoulli pressure `p = H - |u|^2 / 2`. `potential` needs the velocity of every patch or a fixed pressure on it, and balanced
fluxes for a closed set of inlets and walls. It rejects periodic patches. Each failure is a located error at `initial.method`
or the patch.

`coarse` runs the same case with `initial.method = "uniform"` and `solver.max_iterations = coarse_iterations` on a mesh with
the cell counts divided by `coarse_factor`, and interpolates the result (non-conservative) to the fine mesh. It works on
generated meshes (`box_2d`, `channel_2d`, `cavity_2d`, `wedge_2d`, `nozzle_2d`, `cylinder_ogrid`, `annulus_3d`,
`pipe_sweep` and the two interface variants) and on mesh files that `build_mesh` wrote for one of these families, whose
recipe gives the counts; the counts must divide.

Not verified: that a potential start reduces the iterations of a recirculating flow (it did not for the backward-facing step,
ADR 0019 I2).

### `zone_sources.<name>` (F-201)

`zone_sources.<name>` sets a volumetric source or a fixed value for the temperature or a `scalars` / transported `species`
entry in a cell zone. Entries act in the steady `simple` / `simplec` and the transient `piso` / `pimple` runs.

| Key | Default | Meaning |
| --- | --- | --- |
| `target` | `temperature` | `temperature` (needs `energy.enabled`) or a scalar / species name (the balance species is a located error) |
| `kind` | `source` | `source` or `fixed_value` |
| `zone`, `register`, `box_min`, `box_max`, `cell_zone` | `all` | the zone, as for `sources.<n>` |
| `value` | 0 | source: W/m^3 for the temperature (divided by `physics.rho * physics.cp`), value per second for a scalar; fixed_value: K or the scalar's unit |
| `value_expression` | none | expression of x, y, z, t at the cell centres, re-evaluated every step / iteration; overrides `value`. Dimension-checked: temperature source W/m^3, temperature fixed value K, scalar fixed value dimensionless, scalar source dimensionless or 1/s |
| `linear_coefficient`, `reference` | 0, 0 | source only: `S = value - k (phi - reference)` with `k >= 0` [1/s], treated implicitly |

Sources on one target add. A fixed-value cell has its equation replaced by `phi = value`, its column moved to the neighbours'
right-hand sides (a symmetric system stays symmetric) and the solved value overwritten, so it holds the value exactly.

Located errors:

* unknown target
* balance species
* negative `linear_coefficient`
* `fixed_value` with a linear part
* overlapping fixed zones of one target
* a zone without cells
* an expression of the wrong dimension or not finite
* `coupled`, variable density and compressible runs
* temperature sources together with the radiation model

Not delivered:

* mass sources, momentum sources or fixed values by expression (the `sources` of F-031 remain)
* sources and fixed values for turbulence quantities
* the variable-density and compressible engines

### User transport equations in `scalars.<name>` (F-202)

| Key | Default | Meaning |
| --- | --- | --- |
| `equation` | `transport` | `transport` (convection-diffusion-source, steady or transient), `diffusive` (`ds/dt = div(D grad s) + S`, no convection; in a steady run the time derivative is absent and it is the steady diffusion problem), `poisson` (`div(D grad s) + S = 0` solved at every step without a time derivative) or `algebraic` (`s = expression`) |
| `diffusivity_expression` | none | diffusivity [m^2/s] as an expression of x, y, z, t at the face centres; replaces `diffusivity`; not together with `schmidt`; must be finite and positive |
| `source_expression` | none | source (dimensionless or 1/s, read as per second) at the cell centres, added to `source` |
| `initial_expression` | none | dimensionless initial field of x, y, z; replaces `initial` |
| `expression` | none | `algebraic` only: expression of x, y, z, t, `T` (with `energy.enabled`) and the names of the other scalars and species (their latest values); dimensionless result; the variable cannot refer to itself; no boundary conditions |

The Poisson equation uses the sign `-div(D grad s) = S`, like the transport equation. Errors are located at the key
(`scalars.s.diffusivity_expression`, `scalars.s.expression`, ...).

Not delivered: the vector variant (three-component diffusive / Poisson / algebraic variables), feeding user variables into
properties, turbulence or other equations, and species with user equations.

## Wave 16W: `decomposition` and `postprocessing`, `rcfd partition`, `rcfd sample`, `rcfd inflate` (F-236, F-072, F-108, ADR 0021)

These sections and commands surface library features that already existed. The solver does not use the partitions or the
reordering: they are reports and a VTK cell field.

### `decomposition` (F-236)

| Key | Default | Meaning |
|---|---|---|
| `method` | `none` | `none`, `bisection`, `inertial`, `sectors`, `graph` |
| `parts` | 1 | number of parts (at most the cell count; checked when the mesh is built) |
| `rule` | `longest` | bisection split direction: `longest`, `cycle`, `x`, `y`, `z` (bisection only) |
| `sector_kind` | `circumferential` | `sectors` only: `circumferential` or `radial` |
| `origin`, `axis`, `reference` | | `sectors` geometry (centre, rotation axis, zero-angle direction) |
| `weights.mode` | `none` | `box`: cells whose centre is inside `weights.box_min`..`box_max` weigh `weights.inside`, the others `weights.outside` |
| `tolerance`, `max_passes` | 0.03, 20 | boundary smoothing target imbalance and pass limit |
| `smooth` | false | run the boundary smoothing after the partition |
| `reorder` | false | also report the matrix bandwidth natural and with reverse Cuthill-McKee |
| `write_field` | false | add the cell array `partition` (part id) to `solution.vtu`; needs a `method` |

`rcfd partition <case|mesh> [--method m] [--parts n] [--rule r] [--sector-kind k] [--origin x,y,z] [--axis x,y,z]
[--reference x,y,z] [--weights-box x0,y0,z0:x1,y1,z1:inside:outside] [--tolerance t] [--max-passes n] [--smooth]
[--reorder] [--out parts.vtu] [--json] [--parts-vector]` takes the settings of the case section and lets the flags override them.

`--json` prints:

* `method`, `n_parts`, `n_cells`, `part_cells`, `part_weights`
* `imbalance` (weighted, as the library function)
* `edge_cut` (internal faces between different parts)
* `ghost_cells` per part
* with `--reorder`, `bandwidth` (`natural`, `rcm`)

Invalid settings are reported at their path (`decomposition.parts`, `decomposition.method`, ...) with exit code 3. The service
method `mesh.partition` returns the same report (`with_parts` adds the part vector).

### `postprocessing` (F-072)

| Key | Meaning |
|---|---|
| `derived` | list of `vorticity`, `q_criterion`, `total_pressure` (array `p_total`), `mach`, `wall_shear`, `wall_y_plus`, `wall_heat_flux`, `film_coefficient` (the last two with every model that has a temperature at constant density) |
| `wall_patches` | wall patches for the wall quantities (default: every wall patch) |
| `samples.<name>` | `type = "line"` (`p0`, `p1`, `points`) or `"plane"` (`origin`, `e1`, `e2`, `extent1`, `extent2`, `n1`, `n2`); `fields` (default `speed`, `p`; also `ux`, `uy`, `uz`, and for variable density `T`, `rho`, `mach`, ...); `gradient` (default true: linear reconstruction from the cell gradient) |

Outputs:

* `vorticity`, `q_criterion`, `p_total` and `mach` are cell arrays in `solution.vtu`
* wall quantities are written to `wall_<patch>.vtp` (arrays `wall_shear`, `wall_y_plus`, `wall_heat_flux`, `film_coefficient`)
* `wall_shear` is `rho nu` times the normal derivative of the velocity along the wall. A curved wall that turns in the frame of the run
  (a shaft, the casing of a fan in the rotating frame) also has the part `rho nu Omega` from its own turning, which is left out: 37.5 % of the
  stress between cylinders of radii 1 and 2 (ADR 1313). A wall at rest is right. With
  `solver.wall_loads.stress = "wall_velocity"` it is included
* each sample is written to `sample_<name>.csv` (columns `s,x,y,z,<fields>,inside` for lines, `x,y,z,<fields>,inside` for
  planes; `inside` is 0 and the values are empty for points outside the mesh)

Incompressible total pressure uses `rho` times the kinematic pressure; the variable-density case uses the isentropic relation
with `fluid.gamma`.

Located errors at `postprocessing.derived`: unknown names; `mach` without the compressible solver or `fluid.density =
"ideal_gas"`; `total_pressure` with the compressible solver or `real_gas`; `wall_shear` and `wall_y_plus` with a turbulence
model, the compressible or variable-density engines, a `rheology` law or a temperature-dependent viscosity (they use the constant
laminar `physics.nu`).

Other located errors: an unknown or non-wall patch at `postprocessing.wall_patches`; bad sample geometry at
`postprocessing.samples.<name>.points`, `.p1`, `.e2`, `.n1`, `.fields`.

`rcfd sample <case> [--line x0,y0,z0:x1,y1,z1 [--points n]] [--plane o:e1:e2:ext1:ext2:n1:n2] [--fields a,b] [--no-gradient]
[--max-iterations n] [--out file-or-dir]` runs the case (or `n` iterations) and writes the sample; without `--line`/`--plane`
it writes the case's `postprocessing.samples`. The service method `field.sample` samples a live session and returns the CSV.
There is no solution-file reader yet, so `rcfd sample` always runs the case first.

### `rcfd inflate` (F-108)

`rcfd inflate <case|mesh> --patch p --layers n (--first h | --y-plus y --u-tau u --nu nu | --uniform total | --aspect a |
--last-ratio r --first h) [--growth g] [--out inflated.vtu] [--json]` adds prismatic layers to a boundary patch of any mesh
(not only the `mesh.wall_layers` generator layers). It reports `patch`, `sizing`, `cells_before`, `cells_after` and the
library report (first and last heights, thickness, growth, quality). The service method is `mesh.inflate`. There is no
case-tree key that inflates a mesh yet.

Exit codes: 1 for a failure (unknown patch, invalid sizing value), 2 for usage errors, 4 if the inflated mesh has quality
errors.

## Wave 16B: boundary-condition catalogue `bc_kind` (F-200, ADR 0022)

`boundaries.<patch>.bc_kind` selects one of the kinds below for the constant-density segregated algorithms (`simple`,
`simplec`, `piso`, `pimple`). The default `none` reads the entry exactly as before. Compressible, variable-density and
`coupled` runs reject every kind at `boundaries.<patch>.bc_kind`.

A kind owns the velocity and pressure conditions. With a kind set, leave `velocity = "fixed"`, `pressure = "zero_gradient"`
and `velocity_value` zero, and do not give `velocity_expression_*`, `velocity_udf` or `profile` (located errors).
`temperature`, `turbulence` and scalar keys keep their meaning. A key that belongs to other kinds only, with a non-default
value, is a located error that names the kinds. Pressures of the new kinds are in Pa (`bc_pressure`, converted with
`physics.rho`); the older `pressure_value` stays kinematic.

| Kind | Meaning |
|---|---|
| `mass_flow` | Prescribed mass flow (inlet, or outlet when negative). Exact: `rho sum u.S = -mass_flow_value`. |
| `outflow` | Outlet that takes a weighted share of the total inflow (the flow entering through every non-`outflow` patch). |
| `pressure_outlet` | Static pressure `bc_pressure` with backflow options. |
| `opening` | `pressure_outlet` with total-pressure backflow and normal backflow direction (entrainment); no further keys. |
| `vent` | Loss law `p = bc_pressure + K u_n |u_n| / 2` (kinematic, relaxed 0.5), either flow direction. |
| `total_pressure_inlet` | Total pressure `bc_pressure`, direction and swirl; `p = p0 - |u|^2/2` on inflow faces. |
| `radial_equilibrium_outlet` | Outlet pressure profile with `dp/dr = rho w^2 / r` about an axis. |
| `target_mass_flow_outlet` | Uniform outlet pressure updated each iteration toward `target_mass_flow`. |

| Key | Default | Used by |
|---|---|---|
| `mass_flow_value` [kg/s, positive INTO the domain] | 0 | mass_flow |
| `mass_flow_shape_expression` (velocity-dimensioned expression of x, y, z; only the shape counts, non-negative) | "" (uniform) | mass_flow |
| `mass_flow_source_patch`, `mass_flow_fraction` in (0, 1] | "", 1 | mass_flow: recirculation, `m = fraction * max(outward flow of the source patch, 0)`, replaces `mass_flow_value` |
| `flow_direction` | zero = along the inward normal | mass_flow, total_pressure_inlet |
| `swirl_rate` [rad/s], `swirl_axis`, `swirl_origin` | 0, [0,0,1], origin | mass_flow, total_pressure_inlet (axis and origin also radial_equilibrium_outlet) |
| `bc_pressure` [Pa] | 0 | pressure_outlet, opening, vent, total_pressure_inlet, radial_equilibrium_outlet, target_mass_flow_outlet (initial value) |
| `backflow_direction` `normal` or `zero_gradient` | normal | pressure_outlet |
| `backflow_pressure` `static` or `total` | static | pressure_outlet |
| `prevent_reverse_flow` | false | pressure_outlet (backflow faces are closed), outflow (negative shape clipped) |
| `pressure_average` `none` or `area` | none | pressure_outlet: area mean of the applied static pressure equals `bc_pressure` |
| `loss_coefficient` K >= 0 | 0 | vent |
| `flow_rate_weight` > 0 | 1 | outflow |
| `radial_reference` `hub` or `area_average` | hub | radial_equilibrium_outlet |
| `radial_frame_rate` [rad/s] | 0 | radial_equilibrium_outlet: in a `rotating_frame` case (with `centrifugal = true`, so `p` is the static pressure) set it to the frame's angular velocity about `swirl_axis`; the balance then uses the absolute swirl `w_theta + rate r` (ADR 0078 X1). The default balances the solved (relative) swirl, which is wrong in a rotating frame (47 % pressure error on the X1 check). |
| `target_mass_flow` [kg/s, positive OUT], `pressure_update` `bernoulli`, `secant` or `guarded_secant`, `pressure_relax` [0.01, 1] | 0, bernoulli, 0.5 | target_mass_flow_outlet |

Restart: steady and transient runs with any of these kinds write restart files and continue with the same bits (not with a dynamic mesh
or a frame whose speed changes; `[mesh.sliding]` takes none of these kinds), and a transient run that
starts from a steady file takes the outlet pressure of the four kinds that relax it; see [run control](run-control.md#checkpoints)
(F-1455, [ADR 1601](adr/1601-f1455-registration-restart-files-for-runs-in-time-with-an-outlet-that-follows-the-flow.md)).

Signs: `mass_flow_value` is positive into the domain, `target_mass_flow` positive out of the domain, and the `mass_flow` report
positive out.

Located errors (see `bc_cat.rs`):

* a direction that does not enter (`flow_direction`)
* unknown, own, cyclic or doubly given source (`mass_flow_source_patch`)
* fraction outside (0, 1]
* `flow_rate_weight <= 0`
* negative `loss_coefficient`
* a shape expression with a compile error, negative values or zero total
* negative `target_mass_flow`
* a zero `swirl_axis`
* a radial outlet face on the axis
* `initial.method = "potential"` with any kind but `mass_flow`
* a turbulence model on a `total_pressure_inlet` or on a sourced `mass_flow` inlet unless `turbulence_spec = "values"` (their
  speed is a result)

`turbulence = auto` gives the role Inlet to `mass_flow` with a positive value (or sourced) and `total_pressure_inlet`, and
zero gradient to every other kind. The inlet speed for the turbulence helpers is `|m| / (rho A)` of the patch. A turbulence
model whose only inlet speed is a result (total-pressure inlet, sourced or negative mass flow) needs `turbulence.k_initial`
and the initial epsilon / omega.

Practical notes:

* Dynamic-head conditions (total backflow, `total_pressure_inlet`, `vent`, `radial_equilibrium_outlet`) are lagged with a
  fixed relaxation weight 0.5. A `vent` of high `loss_coefficient` can therefore diverge with `simplec`; the warning SV318 says when.
* A frictionless duct driven by two pressure ends does not start from rest with plain under-relaxation (the first iterations
  diverge); use `solver.pseudo_mode = "physical"` with a small `pseudo_dt`.
* Walls that behave as symmetry planes need `solver.component_diagonal = "corrected"` (the default).
* `pressure_update = "secant"` is a known miss (diverges on the registered case, ADR 0022 addendum); use `bernoulli` or
  `guarded_secant` (ADR 0055 D5: the secant slope is taken only when the last mass-flow change is at most half the present
  error and the slope lies within 0.1 to 10 times the dynamic-head slope, else the dynamic-head slope; the registered F1 case
  reaches 4e-16 relative error in 1880 iterations).

Not delivered:

* solid circular-pipe mesh
* compressible, variable-density and coupled support
* temperature of a recirculated stream and per-boundary thermal conditions (F-051)
* time-varying mass flow
* `pressure_average` on other kinds

Convergence controls (ADR 0023):

* `solver.residual_norm` = `auto` (default: `balance` where `simplec_wall_compensation` acts, else `reference`) | `reference` | `backward` | `scaled` | `balance` | `speed` (only `coupled`) selects the normalisation of the monitored
  residuals. `scaled` divides by sum(|A||x| + |b|) (momentum) and by the larger of the pressure-equation scale and half the
  sum of the flux magnitudes (pressure), which stays meaningful for uniform or exactly zero components and does not amplify
  round-off. Use it when `reference` stalls on a converged field: at 1e-12, or far higher where one velocity component is
  almost zero (3e-7 in the sector of ADR 1560). The same target is reached earlier with `scaled`, so set it lower.
* `solver.pseudo_control` = `off` (default) | `ser` | `ser2` scales the pseudo time step automatically (needs
  `solver.pseudo_mode` other than `off`, else a located error).
* `solver.pseudo_scale_max` (default 1000) caps the scale.

The controllers are NOT validated (known misses, ADR 0023 addendum A8); fixed `pseudo_cfl` is the reliable setting.

## Reactor cases and FW-H surface files (F-112, F-136)

`rcfd reactor <case.json>` and `rcfd acoustics <surface.json>` take their own JSON documents, described with
examples in [reactor-and-acoustics.md](reactor-and-acoustics.md); they are not sections of the CFD case file.

## Wave 17B: conjugate heat transfer (F-051, ADR 0024)

Wave 17B adds solid cell zones with their own conductivity, density and specific heat, thermal contact resistance between
materials, and a convection / thin-wall / radiation-to-ambient wall condition. Every new key has an explicit unset sentinel
(`-1`, `""` or an empty list) and a located error when it is needed and unset; none shadows another value. All of it is
additive: a case without these keys behaves bit-identically to before.

The temperature equation is kept in the conductive form normalised by the fluid `physics.rho * physics.cp`. A solid enters
through per-cell conductivity and heat capacity (face conductivity is the distance-weighted harmonic mean, so the interface
flux is exact for equal-sized cells). A conforming interface and a non-conformal one
(`mesh.generator = "channel_2d_interface"`, joined faces are ordinary internal faces) are treated alike. Volumetric heat
generation in a solid is a `zone_sources` entry on the temperature.

### `solids.<name>`

| Key | Default | Meaning |
| --- | --- | --- |
| `zone` | `"unset"` (an error) | `all`, `box`, `cell_zone` or `register`; with `box_min`, `box_max`, `cell_zone`, `register` as for `zone_sources` |
| `conductivity` | `-1` (an error) | W/m/K, constant, isotropic |
| `density` | `-1` (an error) | kg/m^3 |
| `specific_heat` | `-1` (an error) | J/kg/K |
| `initial_temperature` | `-1` = use `initial.temperature` | K |
| `electrical_conductivity` | `-1` = use `electric.conductivity` | S/m; `0` = insulator; only with `electric.enabled` (ADR 0035) |

Solid zones must not overlap; "fluid" is every cell in no solid. Solids need `energy.enabled = true` and either
`solver.frozen_flow = true` (prescribed flow) or `solver.algorithm = "coupled"` (solved flow with the solid cells excluded
from the pressure-velocity system, ADR 0029).

### `thermal_interfaces.<name>`

Keys:

* `solid_a`, `solid_b`: a `solids` name or `"fluid"`; empty is an error; the two must differ
* `resistance`: m^2 K/W, `-1` = unset is an error, `0` = perfect contact

The resistance is added in series on the internal faces between exactly these two materials.

Added in wave 21A (ADR 0035 D1, all optional):

| Key | Default | Meaning |
| --- | --- | --- |
| `layer_thickness` [m], `layer_conductivity` [W/m/K] | empty = no layers | lists of equal length, every entry positive; the steady resistance `sum t_i/k_i` (no thermal capacity) is added to `resistance`. With layers, `resistance` may stay `-1` (counts as 0) |
| `connection` | `closed` | `open` makes the faces adiabatic (a gap); `resistance` and the layer keys must then be absent. In a steady (simple/simplec) problem an open interface that leaves a group of cells with no fixed-temperature or convecting boundary is a located error at `connection` |

Not delivered (F-215 stays partial): layer thermal capacity, in-plane shell conduction, solution-dependent open/closed
switching, interfaces between separate meshes beyond the F-114 join.

### `electric` (F-213, ADR 0035 D2)

`electric` solves quasi-static conduction `div(sigma grad phi) = 0` with the Joule heat `sigma |grad phi|^2` added to the
energy equation. It is available with `solver.frozen_flow = true` and `energy.enabled = true` (prescribed flow; transient and
steady paths), not with the compressible or variable-density solvers. The coupling is lagged: the potential is solved with
the conductivity of the temperature of the previous step (steady: previous sweep).

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | solve the potential |
| `conductivity` | `-1` (an error when enabled) | sigma_0, S/m, of the fluid cells and of solids without `electrical_conductivity` |
| `temperature_coefficient` | `0` | a, 1/K, of `sigma = sigma_0 / (1 + a (T - reference_temperature))`; a cell where `1 + a (T - T_ref) <= 0` stops the run with a message naming this key |
| `reference_temperature` | `-1` (an error when `temperature_coefficient != 0`) | T_ref, K |
| `joule_heating` | `true` | `false` solves the potential only |

Per patch (`boundaries.<patch>`):

* `electric = "insulated"` (default, zero current)
* `"potential"` (needs `electric_potential`, V)
* `"current"` (needs `electric_current`, the TOTAL current in A flowing INTO the domain, spread as a uniform density over the
  patch area)

`electric_potential` and `electric_current` default to the sentinel `-1e30` (unset; any real is a legal value); setting one
that does not match `electric` is a located error. At least one patch must be `potential`; a case with only `current` patches
is a located error at `electric`.

Other located errors:

* `electric.conductivity`
* `electric.reference_temperature`
* `electric.enabled` (not `frozen_flow`, energy off)
* `solids.<n>.electrical_conductivity` (negative other than the `-1` sentinel)
* `boundaries.<p>.electric` (used without `electric.enabled`)

Fields (`probe`, `area_integral`, output):

* in the cells: `electric_potential`, `joule_heat` (W/m^3), `electric_conductivity` (S/m)
* on the boundary faces: `electric_potential` and `electric_current_density` (A/m^2 INTO the domain, so the current through a
  patch is the existing `area_integral` of that boundary field)

On orthogonal meshes the Joule power equals the electrical power input to round-off; on non-orthogonal meshes it holds only
to truncation error (named gap).

Not delivered (F-213 stays partial): Joule heating with a solved flow, magnetic induction, higher-order or iterated coupling
in time, the exact power identity on non-orthogonal meshes.

### `phase_change` (F-212, ADR 0035 D3)

`phase_change` models melting and solidification of a single material with equal phase properties by the enthalpy method:
`h(T) = T + (L/cp) f(T)` with the linear liquid fraction `f` between `solidus` and `liquidus`, implicit Euler, Newton on the
apparent capacity with backtracking.

It is available with `solver.frozen_flow = true` and a ZERO prescribed flux (the melt does not flow),
`solver.algorithm = "piso"` or `"pimple"`, `solver.time_scheme = "euler"`, `energy.enabled = true`.
Temperatures are Kelvin (> 0).

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | |
| `solidus`, `liquidus` | `-1` (errors when enabled) | K; `liquidus > solidus` |
| `latent_heat` | `-1` (an error when enabled) | J/kg, `>= 0` (`0` = sensible only) |
| `momentum_constant` | `-1` | reserved: the Carman-Kozeny damping exists in the library only; setting it is an error |
| `newton_max` | `100` | Newton iteration cap per step; not converging stops the run with a message naming this key |

Field `liquid_fraction` (cells, in [0, 1]).

Located errors:

* `phase_change.solidus`, `.liquidus`, `.latent_heat`, `.momentum_constant`
* `solver.time_scheme`, `solver.algorithm`
* `zone_sources.<n>.kind` (`fixed_value`), `zone_sources.<n>.linear_coefficient` (non-zero)
* at `phase_change.enabled`: no `frozen_flow`, energy off, non-zero prescribed flux, combined with `solids` or `electric`

Not delivered (F-212 stays partial): melt flow and natural convection, the damping in the tree, phase-dependent properties,
convected latent term, steady solidification, BDF2.

### `solver.frozen_flow`

Default `false`. When `true`, momentum and pressure are not solved: the face flux is `u(x_f) . S_f` from `initial.velocity` and
`initial.velocity_expression_x/y/z` evaluated at the FACE centres. Patches whose velocity condition is `symmetry`, a wall type
(`moving_wall`, `shear`, `partial_slip`, `marangoni`) or a `fixed` zero velocity carry no flux.

`frozen_flow` is available with `simple`, `simplec`, `piso`, `pimple`. Steady runs iterate the energy equation
(`solver.tolerance_u` is its residual target); transient runs advance it with `solver.dt`, `solver.time_scheme`.

A solved (pressure or buoyancy driven) flow coupled to solids is available only with `solver.algorithm = "coupled"` and without
`frozen_flow` (steady, laminar, constant properties; ADR 0029). The segregated and transient algorithms still need
`frozen_flow` (named gap of F-051). `coupled` together with `frozen_flow` is a located error.

Located errors:

* the flux does not vanish on a face touching a solid (`initial.velocity_expression_x`)
* the largest cell imbalance exceeds 1e-6 of the largest face flux (`initial.velocity`)
* solids or a prescribed flow combined with `properties` laws, radiation, a turbulence model, the compressible /
  variable-density solvers, `components`, `coupled` (with `frozen_flow`), buoyancy (thermal expansion with gravity), rheology,
  user functions or `fixed_value` zone sources

### `boundaries.<patch>.temperature = "convection"`

| Key | Default | Meaning |
| --- | --- | --- |
| `heat_transfer_coefficient` | `-1` (an error); `0` allowed | W/m^2/K to the free stream |
| `free_stream_temperature` | `-1`; required when `h > 0` | K |
| `wall_thickness`, `wall_conductivity` | empty = no thin wall | lists of equal length: steady series resistance `sum t_i/k_i`, no thermal capacity |
| `wall_emissivity` | `0` = no radiation | emissivity of the external surface in [0, 1]; a separate key from `emissivity` (the P1 radiation wall) so that existing cases keep their meaning |
| `radiation_temperature` | `-1`; required when `wall_emissivity > 0` | ambient K the surface radiates to |

Heat leaves through the chain: half cell `dn/k` (conductivity of the owner cell), wall layers, then `h (Ts - T_inf) + eps sigma (Ts^4 -
Ta^4)` at the external surface. The nonlinear boundary equation is solved by Newton and linearised exactly, so steady runs
iterate to its exact solution.

These keys on a patch whose `temperature` is not `convection` are an error. They take constants only (no expression forms).

`heat_flux` and the `heat_flow` report use the conductivity of the owner cell of each face when solids exist (a report-level
`conductivity` is then an error).

## `particles`

`particles` sets up one-way coupled Lagrangian particle tracking (F-056, ADR 0028, `docs/particles.md`).
`particles.enabled = false` by default; every numeric key has the sentinel `-1` = unset with a located error when needed. The
section is read by `rcfd_api::particles` (`track_frozen`, `track_transient`) and, since ADR 0037, by the run loop itself (see
"Run path" below).

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | enable the section (needs constant `physics.rho`, `physics.nu`; not with the compressible / variable-density solvers) |
| `density` | `-1` | particle density [kg/m^3], must be set (> 0) |
| `drag` | `schiller_naumann` | `schiller_naumann`, `stokes`, `none` |
| `integration` | `analytic` | `analytic`, `euler`, `rk2`, `rk4` |
| `interpolation` | `gradient` | `gradient` (cell value + least-squares gradient) or `cell_centre` |
| `gravity` | `true` | apply `physics.gravity` with buoyancy |
| `dt` | `-1` | tracking step of `track_frozen` (`-1` = `solver.dt`) |
| `end_time` | `-1` | end of tracking [s], must be set |
| `seed` | `1` | random seed |
| `wall_interaction`, `restitution` | `reflect`, `1` | action of wall patches and restitution in [0, 1] |
| `walls.<patch>.interaction`, `.restitution` | `default`, `-1` | per-patch `reflect`, `stick`, `escape`; `-1` = `particles.restitution` |
| `injection.<n>.kind` | `unset` | `point` (`position`) or `surface` (`patch`); `unset` is an error |
| `injection.<n>.rate`, `start_time`, `end_time` | `-1`, `0`, `-1` | parcels/s (must be set), window (`-1` = `particles.end_time`) |
| `injection.<n>.velocity_mode`, `velocity` | `given`, `[]` | initial velocity (empty list = at rest) or the local fluid velocity |
| `injection.<n>.parcel_count` | `1` | real particles per parcel |
| `injection.<n>.distribution` | `constant` | `constant` (`diameter`), `rosin_rammler` (`rr_d_bar`, `rr_n`, optional `d_min`, `d_max`) or `uniform` (diameter uniform in `[d_min, d_max]`, both required; ADR 0057) |
| `injection.<n>.mass_flow` | `-1` | ADR 0057: mass flow [kg/s]; every parcel carries `mass_flow/rate` and its weight (real particles per parcel) follows from its diameter, overriding `parcel_count` (equal-mass parcels, unbiased mass distribution); `-1` = off |
| `injection.<n>.cone_half_angle`, `cone_inner_half_angle`, `cone_axis`, `cone_speed` | `-1`, `0`, `[]`, `-1` | ADR 0057: cone injection. Half angle in degrees in (0, 180], inner half angle in `[0, half)` (hollow cone), non-zero axis, speed > 0; directions uniform in solid angle, overrides `velocity_mode`; `cone_half_angle = -1` = no cone. Positions follow `kind` (point or surface) |
| `dispersion` | `none` | ADR 0057: `none` or `drw` (discrete random walk in homogeneous isotropic turbulence): eddy lifetime exponential with mean `T_L = dispersion_cl k/eps`, eddy length `0.09^0.75 k^1.5/eps`, fluctuation `sqrt(2k/3)` per component |
| `dispersion_k`, `dispersion_epsilon` | `-1`, `-1` | `drw`: k [m^2/s^2] and epsilon [m^2/s^3] (> 0, the same in every cell); located errors when unset; with `dispersion_from_model.enabled` (below) they must stay `-1` (located error) |
| `dispersion_cl`, `dispersion_crossing`, `dispersion_seed` | `0.15`, `true`, `1` | `drw`: `C_L`, limit the interaction time by the eddy crossing time, seed of the dispersion generator (separate from `seed`) |
| `output_file`, `output_every` | `""`, `0` | VTK PolyData file written by the LIBRARY hooks (relative to the working directory), extra files every n tracking steps; the run path writes `particles.vtp` / `particles_<n>.vtp` into the output directory instead |
| `tracks` | `false` | run path: also write `particle_tracks.csv` (`id,time,x,y,z,state`) |
| `track_every` | `1` (>= 1) | `tracks = true`: log a position every n tracking steps while the parcel is active (always at injection, when it leaves, and at the end) |

Two-way coupling (F-128, ADR 0059), all keys additive and inert when unset:

| Key | Default | Meaning |
| --- | --- | --- |
| `two_way` | `false` | give the momentum the parcels receive back to the carrier as a body acceleration `impulse/(rho V T)` with the opposite sign (momentum is conserved); needs `particles.enabled`; with `simple`/`simplec`/`piso`/`pimple` only |
| `two_way_relax` | `0.5` | steady: under-relaxation of the source, `a <- a + beta (a_new - a)` from 0, `0 < beta <= 1` |
| `two_way_every`, `two_way_start` | `1`, `0` | steady: re-track every n iterations from iteration `start` (a fresh tracker over `0..end_time` on the current field; every parcel must leave or deposit by `end_time`, else a located error at `particles.end_time`) |
| `two_way_tolerance` | `1e-6` | steady: the run is converged only if the relative change of the source (monitor `res_particles`) is below this, with at least 2 updates |
| `heat_transfer`, `particle_cp`, `injection.<n>.temperature` | `false`, `-1`, `-1` | Ranz-Marshall lumped heat transfer; with `two_way` the heat the parcels give the carrier enters the temperature equation (needs `energy.enabled`, `physics.cp`, `physics.conductivity`); dissipation is not fed in; `heat_transfer` without `two_way` is a located error |

Steady source: window `W = N/R` (parcels injected per injection over the injection rate; all injections must have the same
rate and window). The source is held fixed between updates.

Transient: the tracker advances over each flow step on the old-level field, and the source of that step is
`impulse/(rho V h)`. The source is cleared when no force is set.

Not delivered: sub-iteration of the transient exchange, the mechanical energy exchange, `heat_transfer` without `two_way`,
`frozen_flow`, `dynamic_mesh` (located errors).

Wall film (F-253, ADR 0192; `docs/particles.md`, "Wall film"). `particles.film` is an optional table: absent, it is not in
the case data and changes nothing (a case that writes it with its defaults keeps its settings hash).

| Key | Default | Meaning |
| --- | --- | --- |
| `film.enabled` | `false` | a parcel that reaches a face of a film patch is absorbed into a thin laminar film on that face (state `film`); the film runs down the wall under gravity and leaves it where no other film face continues it |
| `film.patches` | `[]` | the wall patches that carry the film; required, each once, and without a `particles.walls.<patch>` entry |
| `film.viscosity` | `-1` | dynamic viscosity of the film liquid [Pa s], must be set (> 0); the liquid density is `particles.density` |
| `film.gas_buoyancy` | `false` | gas buoyancy (F-292, ADR 0206): the film is driven by `(rho_l - rho_g) g_t` with `rho_g = physics.rho` |
| `film.gas_shear` | `false` | gas shear (F-292, ADR 0206): the film velocity gains `h tau / (2 mu_l)`, with `tau` the carrier's laminar wall shear at each film face |

Located errors: `particles.film.enabled` without `particles.enabled` or together with `two_way` or `heat_transfer`;
`particles.film.patches` empty, repeated, also in `particles.walls`, or (when the mesh is built) unknown or not a wall;
`particles.film.viscosity` unset; `particles.gravity` false or `physics.gravity` zero (the film is driven by gravity
alone). With the film enabled: `particles.film.gas_buoyancy` with `physics.rho` not below `particles.density`;
`particles.film.gas_shear` with a turbulence model, with `dynamic_mesh.enabled`, with a `rotating_frame` or `mrf` source,
or with a film patch that is not a no-slip wall at rest (`velocity = "fixed"` with `velocity_value = [0, 0, 0]`, no
`velocity_expression_*` and no `velocity_udf`). The two keys are left out of the settings hash at `false`; a case that
writes `[particles.film]` now lists them in its written text.

Dispersion from the turbulence model (F-255, ADR 0208; `docs/particles.md`, "Dispersion from the turbulence model").
`particles.dispersion_from_model` is an optional table: absent, it is not in the case data and changes nothing (a case
that writes it with `enabled = false` keeps its settings hash).

| Key | Default | Meaning |
| --- | --- | --- |
| `dispersion_from_model.enabled` | `false` | `dispersion = "drw"` takes k and epsilon per cell from `turbulence.model` = `k_epsilon` (its epsilon) or `k_omega_sst` (`epsilon = 0.09 k omega`) in place of `dispersion_k` and `dispersion_epsilon`; read when the tracker is built (steady, frozen) and before every tracking step of a transient run (the end of the flow step; the old time level with `two_way`) |

Located errors (with `particles.enabled`): `particles.dispersion_from_model.enabled` with `dispersion` other than `drw`
or with a turbulence model other than `k_epsilon` and `k_omega_sst`; `particles.dispersion_k` or
`particles.dispersion_epsilon` set (not `-1`) together with it.

Erosion and rough walls (F-254, ADR 0194; `docs/particles.md`, "Wall interaction"). `particles.erosion` and
`particles.rough_wall` are optional tables: absent, they are not in the case data and change nothing (a case that writes
one with its defaults keeps its settings hash).

| Key | Default | Meaning |
| --- | --- | --- |
| `erosion.enabled` | `false` | every parcel hit on an erosion patch erodes the mass `m K U^n F(alpha)` (DNV RP O501 eq. 7.1 to 7.3), booked on the face before the wall action; the parcels do not change |
| `erosion.patches` | `[]` | the wall patches where hits are booked; required, each once, not a film patch |
| `erosion.k` | `-1` | `K` [(m/s)^-n], must be set (> 0); DNV Table 7-2 recommends `2.0e-9` for steel grades |
| `erosion.n` | `-1` | velocity exponent, must be set (> 0); DNV Table 7-2 recommends 2.6 for steel grades |
| `erosion.density` | `-1` | density of the wall material [kg/m^3] for the depth rate, must be set (> 0) |
| `erosion.material` | `"none"` | preset of `k`, `n` and `density` (ADR 0197): `"none"` (the three keys are required) or `"dnv_o501_2007_steel"`, the steel grades of DNV RP O501 Rev 4.2-2007 Table 7-2 (`k = 2.0e-9`, `n = 2.6`, `density = 7800.0`). The Table 7-2 values come from a third-party copy of DNV RP O501 Rev 4.2-2007 that has not been checked against the maintainer's edition; a preset gives an indicative, not certified, erosion rate. With a preset, a key written with a value other than -1 overrides it; `k` and `n` are set together or not at all; `density` may be set alone. Left out of the settings hash at its default |
| `rough_wall.enabled` | `false` | a parcel that hits a rough patch reflects about a virtual wall tilted by a Gaussian roughness angle in the plane of incidence |
| `rough_wall.patches` | `[]` | the rough patches; required, each once, reflecting (by `particles.walls.<patch>` or `wall_interaction`) with a restitution above 0, not a film patch |
| `rough_wall.angle_std` | `-1` | standard deviation of the roughness angle [degrees], must be set in `(0, 30]` |
| `rough_wall.seed` | `1` | seed of the roughness random numbers |

Located errors: either table enabled without `particles.enabled`; a patch list empty, with an empty or repeated name, or
naming a film patch; `erosion.k`, `erosion.n` or `erosion.density` unset without a preset; with a preset, `erosion.k`
set and `erosion.n` not (at `erosion.n`) or the reverse (at `erosion.k`), or a written value not above 0 (at its key); an
unknown `erosion.material` (when the case is read); a rough patch that sticks or escapes, or reflects with restitution 0;
`rough_wall.angle_std` outside `(0, 30]`; (when the mesh is built) an unknown patch or one that is not a wall.

Droplet evaporation and breakup (F-326, ADR 0348; `docs/particles.md`, "Droplet feedback in the transient two-way path").
`particles.evaporation` and `particles.breakup` are optional tables: absent, they are not in the case data and change nothing.
They are available with `particles.two_way` and `piso` or `pimple`; evaporation also needs `particles.heat_transfer`. The
liquid is `particles.density` with the specific heat `particles.particle_cp`; the gas properties are those of `physics`.

| Key | Default | Meaning |
| --- | --- | --- |
| `evaporation.enabled` | `false` | evaporation of the parcels (ADR 0224: quasi-steady film model with Bird's correction); the vapour is a source of the named species, the vapour and drag momentum a body acceleration, the sensible heat a source of the temperature equation |
| `evaporation.species` | `""` | the transported species (`species.<name>`, not the balance species) that receives the vapour; required |
| `evaporation.latent_heat`, `boiling_temperature` | `-1`, `-1` | `L_v` [J/kg] and `T_b` [K] at `boiling_pressure`; must be set (> 0) |
| `evaporation.boiling_pressure`, `pressure` | `101325`, `101325` | [Pa] |
| `evaporation.vapour_molar_mass`, `gas_molar_mass` | `-1`, `-1` | `W_f`, `W_b` [kg/mol]; must be set (> 0) |
| `evaporation.diffusivity`, `vapour_cp` | `-1`, `-1` | `D_m` [m^2/s], `c_p,vap` [J/(kg K)]; must be set (> 0) |
| `evaporation.min_diameter`, `max_step_fraction` | `1e-7`, `0.1` | the diameter [m] below which a droplet counts as evaporated; the largest sub-step as a fraction of the thermal time, in `(0, 1]` |
| `breakup.enabled` | `false` | TAB breakup (O'Rourke and Amsden 1987, ADR 0224) |
| `breakup.surface_tension`, `liquid_viscosity` | `-1`, `-1` | `sigma` [N/m] (> 0) and `mu_l` [Pa s] (>= 0); must be set |
| `breakup.c_f`, `c_k`, `c_d`, `c_b`, `k`, `c_v` | `1/3`, `8`, `5`, `1/2`, `10/3`, `1` | the TAB constants |
| `breakup.seed` | `1` | seed of the normal-velocity directions |

Located errors: either table enabled without `particles.enabled`, without `particles.two_way`, or with a steady algorithm;
evaporation without `particles.heat_transfer`; `evaporation.species` empty, not a species, or the balance species; a
required number unset or not positive, `max_step_fraction` outside `(0, 1]`; `breakup.surface_tension` unset,
`breakup.liquid_viscosity` negative, a TAB constant out of range (at `particles.breakup`). At run time a vapour fraction at or
above 1 stops the run.

Run path (F-056, ADR 0037 D1). With `particles.enabled`, `Simulation::new` builds the tracker on the simulation mesh, so an unknown
patch, an injection point outside the mesh or a bad `particles.walls.<n>` is a located error of `Simulation::new`, `rcfd run
--check-only` (exit 3) and `rcfd validate`. `particles` with `dynamic_mesh.enabled` is refused (located at `dynamic_mesh.enabled`
by the dynamic-mesh check).

Transient algorithms (`piso`, `pimple`): the tracker is advanced at the end of every `Simulation::step` over the flow step
(`h = min(dt, end_time - tracker time)`), bit for bit as `track_transient` does, by every driver (`rcfd run`, service
`run.headless`/`workflow`, `run.start`).

Steady algorithms and `solver.frozen_flow`: the final field is tracked once from 0 to `end_time` in steps of `particles.dt`
(`solver.dt` when -1) when the results are written, as `track_frozen` does.

Outputs next to `solution.vtu`:

* `particles.vtp` (final state)
* `particles_<n>.vtp` (every `output_every`-th tracking step, written during the run when the driver has an output directory)
* `particle_report.json` (`time`, `injected`, `counts {active, deposited, escaped, stuck}`, `mean_diameter`, `mass_by_state`,
  `steps`)
* with `tracks`, `particle_tracks.csv`
* with `film.enabled` (ADR 0192): `particle_film.csv`, one row per film face
  (`face,patch,x,y,z,area,thickness,mass,ux,uy,uz`); the report then also has `counts.film`, `mass_by_state.film` and
  `film {faces, held, drained, absorbed, max_thickness, max_reynolds}`. Without the film the report is unchanged
* with `erosion.enabled` (ADR 0194): `particle_erosion.csv`, one row per erosion face
  (`face,patch,x,y,z,area,hits,impact_mass,eroded,rate,depth_rate`; `rate` is `eroded/(area time)` in kg/(m^2 s) over the
  report's `time`, `depth_rate` is `rate/density` in m/s); the report then also has `erosion {faces, hits, impact_mass,
  eroded, max_rate, max_depth_rate}`. With an `erosion.material` preset (ADR 0197), `erosion` also has `material {preset,
  row, source, k, n, density, from {k, n, density}, provenance}` (the values used, each from `"preset"` or `"case"`) and
  `particle_erosion.csv` starts with three `#` lines (the preset, the values used, and the provenance text: the Table 7-2
  values come from a third-party copy of DNV RP O501 Rev 4.2-2007 that has not been checked against the maintainer's
  edition; a preset gives an indicative, not certified, erosion rate) before its header; without a preset both are as
  above. With `rough_wall.enabled` the report has `rough_wall {collisions, redraws, fallbacks, normal_incidence,
  grazing}`. Without them the report is unchanged

A transient run with particles is not restartable (the tracker state is not in the checkpoint; the run-control warning is
emitted). Service method `particles.report` (`session`, optional `with_tracks`) returns the report of the live session (a
steady session is tracked on demand). The flow is never modified: its fields are bit-identical with `particles.enabled` true
or false (ADR 0037 W3).

## `mixing_plane`

`mixing_plane` sets up a stage (mixing-plane) interface between a frozen-rotor zone and a stationary zone in the steady loop
(F-126, ADR 0055, ADR 0059). `mixing_plane.enabled = false` by default; with it off nothing changes (bit-identical). The two
zones are joined only by two boundary patches, typically the mesh generator `annulus_3d_stage`.

Before every `every`-th iteration the upstream outlet faces are circumferentially averaged in radial bands (mass, angular
momentum and normal momentum flux conserved) and the state is passed to the downstream inlet faces as a per-face fixed
absolute velocity. The band pressure of the downstream inlet is passed back to the upstream outlet faces as a per-face fixed
pressure. Both are under-relaxed.

| Key | Default | Meaning |
| --- | --- | --- |
| `enabled` | `false` | switch |
| `upstream_patch` | `""` | outlet patch of the rotor zone; its `[boundaries]` section needs `velocity = "zero_gradient"`, `pressure = "fixed"` (the plane sets the value), no `bc_kind` |
| `downstream_patch` | `""` | inlet patch of the stationary zone; `velocity = "fixed"` (the plane sets the value), no `bc_kind` |
| `axis`, `origin` | `[0, 0, 1]`, `[0, 0, 0]` | rotation axis (non-zero) and a point on it |
| `bands` | `-1` | number of equal radial bands (>= 1), must be set; the bands must coincide with radial cell layers of both sides |
| `r_min`, `r_max` | `-1`, `-1` | band range; `-1` = the vertex radii extremes of the two patches; both or neither, `r_max > r_min >= 0` |
| `relax` | `0.5` | under-relaxation, `0 < relax <= 1` |
| `every` | `1` | exchange interval in iterations (>= 1) |
| `tolerance` | `1e-6` | the run is converged only if the relative change of the exchange (monitor `res_mixing`) is below this, with at least 2 exchanges |

Unequal numbers of cells around are allowed (the passed axial velocity is scaled by the ratio of the two polygon areas).

With `compressible.mixing_plane = true` (default `false`) the plane also runs with `solver.algorithm = "compressible"` and
`compressible.mode = "steady"` (F-1206, ADR 1483); with another algorithm the key changes nothing. Each band then passes the mixed-out state of a perfect gas: four waves enter
the downstream patch, and the upstream patch holds the pressure that makes the two sides agree. In a converged run mass, total
enthalpy and the three momentum fluxes of every band agree on both sides, to about `mixing_plane.tolerance`. The two patches need a `[boundaries]` section
with `compressible_bc` left at `auto` and no sponge; their `velocity` and `pressure` are not read. Refused: a band whose area
differs by more than 5 % between the sides, and at run time a normal velocity at or above the speed of sound. A row turns
as an `mrf` source with `compressible.mrf = true` (F-1413, ADR 1531). A `mass_flow` report on the two patches gives the flux of the adjacent cells.

Located errors:

* unknown or equal patches
* patches without a `[boundaries]` section
* a `bc_kind` on either patch
* wrong velocity or pressure kinds
* `bands` unset
* `r_min >= r_max`
* zero axis
* `relax`, `every`, `tolerance` out of range
* any algorithm other than `simple`/`simplec`
* `solver.frozen_flow`

At run time a band whose flux cancels fails the run with a message starting `mixing_plane:`.

Not delivered:

* transient and coupled solvers
* area-fraction splitting across band edges
* curved or non-aligned interfaces
* sector periodicity
* turbulence or scalar transfer through the plane

## Wave 19C: `restart`, `chain`, setup rules (F-115, F-241, F-240, ADR 0031)

### `restart` (F-115)

`restart` starts the run from the solution in a restart file (the file `rcfd run` writes to `<out>/restart.rcfd`). All
keys have an explicit unset sentinel, so a case without them behaves exactly as before.

| Key | Default | Meaning |
| --- | --- | --- |
| `from` | `""` | restart file (relative to the case file); `""` = fresh start |
| `source_case` | `""` | case that built the mesh of a restart file that does not embed its mesh (files written before ADR 0031); `""` = unset |
| `method` | `gradient` | transfer method when the file is on another mesh: `gradient`, `nearest`, `inverse_distance`, `least_squares`, `conservative` (gradient plus a uniform shift matching the volume average), `conservative_overlap` (axis-aligned box cells only) |

Behaviour of a restart:

* A restart on the same mesh restores the state of the writing engine exactly; what a file lacks is named in a warning
  (F-1317; [run control](run-control.md#checkpoints)). A mesh whose points differ by rounding only, as between Windows and
  Linux, counts as the same mesh, with a warning (F-1353).
* A steady file starts a transient run on the same mesh at time 0; the first step is Euler. Velocity, pressure, flux, the
  temperature and the state of the turbulence model are taken over; scalars and species are not in a steady file and start from
  their initial values, with a warning (F-1620; [run control](run-control.md#a-run-in-time-from-a-steady-one)).
* A restart on another mesh transfers velocity and pressure with `method` and rebuilds the flux from the transferred
  velocity. The report gives `max_flux_imbalance`, which is not zero (a divergence-free projection is not implemented).
* A run with `turbulence.model = "k_epsilon"`, `"k_omega_sst"` or `"k_omega_wilcox"` starts from a file of the same model on the same mesh only
  (F-1314, ADR 1383; [run control](run-control.md#checkpoints)); with any other turbulence model a restart is refused.

Command line:

* `rcfd run --restart-from f [--source-case c] [--method m]`
* `rcfd restart <case> --from f [--mesh m]`

`rcfd run` and the chain honour `restart.from`; the service method `run.headless` does not (use `continue_from` or
`interpolate_*`).

### `chain` (F-241)

Stages run one after the other; each starts from the restart file of the previous one.

| Key | Default | Meaning |
| --- | --- | --- |
| `sequence` | `[]` | stage names in run order; empty = no chain |
| `stages.<name>.set` | `[]` | settings changed for this stage and the following ones, entries `"dotted.path=<JSON value>"`; applied in order on top of the previous stage |
| `stages.<name>.restart` | `auto` | `auto`/`previous`: start from the previous stage's restart file (the first stage uses `restart.from` when set); `none`: fresh start |
| `stages.<name>.method` | `gradient` | transfer method when `set` changes the mesh |
| `stages.<name>.allow_unconverged` | `false` | continue when this steady stage ends at its iteration cap (exit 5); otherwise the chain stops with that exit code |

Every name in `sequence` needs a `[chain.stages.<name>]` table (it may be empty). Example, steady then transient:

```toml
[chain]
sequence = ["steady", "transient"]
[chain.stages.steady]
[chain.stages.transient]
set = ["solver.algorithm=\"piso\"", "solver.dt=0.05", "solver.end_time=1.0"]
```

Results of a stage go to `<out>/<stage>/`. `rcfd run --no-chain` runs the base case alone. See `docs/run-control.md` for
the events.

Located static errors:

* an unknown or repeated stage in `chain.sequence.<i>`
* a malformed entry, an unknown setting path or a value of the wrong type in `chain.stages.<name>.set.<i>`

### Setup rules (F-240)

`rcfd check <case>`, `rcfd validate`, `rcfd run` and `--check-only` evaluate the data-driven rules of
`crates/rcfd-api/rules/setup_rules.json` (format `rcfd-setup-rules` version 1) on the resolved settings and the mesh quality
before anything is solved. Each diagnostic has `id`, `severity` (`error`, `warning`, `info`), `category`, a located `path`, `message`
and sometimes a suggested `fix` (never applied). Errors stop the run with exit 3; warnings go to stderr and to `warning` status events
with the rule id. `rcfd validate` does not evaluate the rules computed from the built simulation (SV301, SV302) and says that `rcfd check` shows them. The 21 rules (SV001-SV013 errors, SV101-SV105 warnings, SV201-SV203 infos) and the grammar are in ADR 0031.
A rule's message can depend on the case (`first_of`, as a path can, ADR 0196 C): SV202 (no boundary conditions) says, when
`solver.algorithm = "compressible"`, that every patch is a slip wall except a patch of kind outlet, which is extrapolated; for
every other solver it says that the case is refused, since each mesh patch that is not empty or cyclic needs a
`boundaries.<patch>` entry, and that an entry without keys is a fixed no-slip wall (ADR 0235 A).

One computed rule needs a built simulation and is not in the rule file: **SV301** (warning, `solver`, path
`solver.corrector_control`, fix `adaptive`; ADR 0156).

SV301 applies to a transient `piso`/`pimple` case with `time_advance = "iterative"`, no dynamic mesh, `n_correctors >= 2`,
`corrector_control = "fixed"` and `pressure_lag_check != "off"`. For such a case, `rcfd check`, `--check-only` and
`rcfd run` let a copy of the solver take its next step with the ADR 0073 pressure-lag estimate (60 power iterations, the
case's correctors; fewer when it is settled that the case is far from the warning, F-1335,
[ADR 1408](adr/1408-f1335-registration-the-pre-run-pressure-lag-estimate-stops-when-settled.md)). They warn when a lagged pressure error is amplified by 1.3 or more per step: the coupling is then
likely unstable (in ADR 0154's cylinder runs every clean set-up was at most 1.166, every spoky or diverged one at least
2.418). The message names the cell of the estimate's largest entry and the remedy
`solver.corrector_control = "adaptive"`.

The estimate changes no result (the solver itself is not touched) and costs at most about 61 steps' worth of linear algebra once.
The trial step uses the viscosity the first step would use (ADR 0160): a rheology law's on the current velocity, else a
turbulence model's present eddy viscosity.

The run service's `run.check` and `run.headless` (MCP `check_case_headless`, `run_headless`) give SV301 too; `run.headless`
only at a run's start (no step taken yet).

ADR 0172 (job 49J) changes three things here:

1. SV301 is evaluated at the *settled* step. When `solver.max_courant`, a `time_control` block or the legacy Courant
   controller will move the step, the estimate uses the step the controller is expected to settle on (its target over
   the initial flow's Courant number, clamped to the step limits; the next proposed step for a start from rest). During
   such a run a watch re-evaluates (at most about a dozen estimates) when the step has moved by a factor 1.5 or has
   settled after moving, and emits one `warning` event if the coupling has become unstable; it is silent after a pre-run
   SV301. A fixed step is evaluated exactly as before.
   The flow can also develop at a fixed step: from a Courant number of 4 (relative to the mesh with `[mesh.sliding]`) the run
   repeats the estimate inside some of its steps, at most 5 and one more per 500 steps (F-1276,
   [ADR 1455](adr/1455-f1276-registration-the-limit-of-two-pressure-correctors.md)). With `[mesh.sliding]`, where the adaptive
   count is refused, SV301 names `solver.n_correctors` plus one instead, with that path and fix.
2. The static rules and the computed ones are one list: `rcfd check`, `rcfd run`, the chain driver, `run.check` and
   `run.headless` (the latter two never refuse because of rule errors) all show it.
3. **SV302** (warning, `solver`, path `solver.linear_upwind_limiter`, no `fix`): a steady `simple`/`simplec` case with
   `convection = "linear_upwind"` and `linear_upwind_limiter = "none"` on a mesh whose wall cells reach
   `aspect ratio x tan(non-orthogonality)` of 3000 or more (wall = a patch with the turbulence role wall that is not
   empty, symmetry or cyclic). It is a risk notice, not a prediction: ADR 0171 found this combination diverging at a
   NACA 0012 trailing edge at 6 degrees while the same mesh was clean at 0 degrees; `barth_jespersen` removes the
   divergence at about +3 % in `cd_eff`. The default is unchanged. The steady divergence guard's message names the
   limiter instead of "lower the relaxation factors" when the failing cell is such a wall cell.

**SV303** (warning, `solver`, path `solver.periodic_partner`, fix `implicit`; ADR 1318) needs the case only: a solved motion
with `coupling.scheme = "implicit"` turns the sector pair of `[mesh.sliding]` while `solver.periodic_partner` is `"lagged"`.

**SV304** (warning, `solver`, at the path of the setting; ADR 1357) needs the case only: `mesh.sliding.sector_as_annulus = true` with a setting that the periodic faces do not treat as internal faces, so that the
sector is not the full annulus. One warning each for a limited scheme in `solver.convection` and for `solver.linear_upwind_limiter`, both only where the pitch is no multiple of 90 degrees about a coordinate axis (ADR 1394: the full annulus itself is then not periodic by the pitch),
`solver.viscous_stress = "full"`, the consistent correctors, and with k-omega SST `turbulence.periodic_seam.diffusivity` other than `"pair"` (fix `pair`) and `solver.gradient_equations.turbulence` beside a `turbulence.convection` that needs a gradient.
The message names the value that makes the two equal (`"linear_upwind"` for a limited scheme) and the measured size of the difference, for a user who accepts it.

**SV308** (warning, `solver`, path `solver.oblique_symmetry`, fix `closed`; ADR 1406) needs a built simulation too and is shown at
the same places as SV306. It names each `symmetry`, `shear`, `partial_slip` or `marangoni` patch that the solver leaves open
because its faces do not lie along an axis, with their number and the largest angle. It looks at the mesh at the start: a plane
that a motion turns later is not seen. It leaves a plane that SV316 names to SV316, whose remedy `symmetry_coupling = "implicit"`
closes the plane too, so a `piso` or `pimple` run gets one warning a plane.

**SV306** (warning, `solver`, path `solver.velocity_correction`, fix `face_flux`; ADR 1393) needs a built simulation, like SV301:
`rcfd check`, the start of a run and `validate_case` show it, `rcfd validate` does not. It looks at a steady incompressible
`simplec` case with `velocity_correction = "gradient"` and counts the internal faces of 55 degrees non-orthogonality or more. It
warns if at least one of them has a Reynolds number `U d / nu` below 0.5 (`d` the distance of the two cell centres, `U` the
largest speed of the start field and of the boundary values, `nu` the molecular viscosity), or if they are a quarter of all
internal faces. There the pressure can begin to swing from iteration to iteration and the run leaves its solution
([the mechanism](#simplec-on-uniformly-sheared-meshes-adr-0081-part-x-adr-0084-and-solvervelocity_correction)). Steep faces
alone are no fault: a C-grid with faces of 80 degrees at a high Reynolds number settles. The rule was fitted to known cases:
it warns on some that settle and can miss one that does not. If the steady divergence guard stops a `simplec` or `simple` run with the gradient
correction on a mesh with any face of 55 degrees or more, its message names `face_flux` in place of lower relaxation factors, which
made this growth faster (ADR 1377).

**SV313** (warning, `solver`, path and fix `solver.simplec_wall_compensation = true`; ADR 1539) needs a built simulation, like SV306. It concerns steady `simplec` whose body force pushes against a face of prescribed velocity, and estimates
[the false flow beside it](#simplec-with-a-body-force-against-a-wall-solversimplec_wall_compensation-f-1419-adr-1539); it warns from 1 % of the largest speed. Before the run it knows `physics.body_force` and the buoyancy of the start temperature; a run looks once
more at its end, with every force and the flow it has then.

**SV314** (warning, `solver`, path and fix `solver.porous_pressure_gradient = true`; ADR 1582) needs a built simulation. It names the patch of prescribed velocity, or the edge inside the mesh, whose cells [a porous zone disturbs](#the-pressure-gradient-of-a-porous-zone-solverporous_pressure_gradient-f-1444-adr-1582)
by more than an estimated 5 %, for `simple`, `simplec`, `piso` and `pimple`.

**SV315, SV316, SV317** (warnings, no key turns them on; ADR 1597) name set-ups that run and give numbers but cannot be meant. They need a built simulation.

* **SV315** (`boundary`, path `boundaries.<patch>`): every patch prescribes its velocity, a wall included, and more flows in than out. An outlet left as a wall is the usual cause; the run can end as converged all the same.
* **SV316** (`solver`, path and fix `solver.symmetry_coupling = "implicit"`): a `piso` or `pimple` run has a [symmetry plane or slip wall that lies along no axis](#symmetry-planes-at-any-angle-solversymmetry_coupling-f-1249-adr-1573).
  It is silent where the key is not available.
* **SV317** (`rotor`, path `sources.<name>.angular_velocity`): on the mesh of `axial_fan_sector` the frame turns the blades with their trailing edge first. A mesh file does not carry the stagger, so there the rule is silent.

**SV307** (warning, `solver`, at the key that gives the motion: `motions.<name>.angle_expression` or `.angular_velocity`, `mesh.sliding.angular_velocity`, `mesh.sliding.planar.slide_velocity`; ADR 1398) needs the case only: the motion of a sector pair or of the planar slider passes more than one image in a step, or is not finite, after the first and within the first 100 000 steps
of a fixed `solver.dt`. The run starts and would stop there; the message names the step, the time, the `end_time` that ends before it and, where one was found, a `solver.dt` that avoids it. No fix.

**SV309** (warning, `solver`, at `turbulence.convection`; ADR 1415) needs the case only: a turbulence model with transport equations and `central`, `blended`, `linear_upwind` or `quick`. These schemes have no limiter, so beside a steep fall a face value can lie
below zero. Omega then fell to its floor and ran away: to 1e80 in a sliding annulus, whatever the time step and the wall treatment, and at iteration 3 of a steady channel of 160 x 64 cells. The fix sets `tvd_van_leer`, or `upwind` when the mesh comes from a file: it may have tetrahedra, and there the limited schemes ran away too (ADR 1820). What `tvd_van_leer` costs, in the wall drag of that
channel against `linear_upwind`: 1.0 % on 40 x 16 and 3.5 % on 80 x 32 cells (`upwind` 1.5 % and 4.3 %, `quick` 0.9 % and 2.2 %), where the finer mesh itself changed the drag by 48 %. A run that does run away says so ([ADR 1415](run-control.md)).
`upwind` is no guarantee either: with `bdf2` omega of `k_omega_sst` ran away in a sliding ring with it, from the cells at the wall ([dynamic-mesh.md](dynamic-mesh.md), F-1486).

**SV312** (warning, `solver`, at `boundaries.<patch>.sponge_form`; ADR 1452) needs the case only: a `matched` sponge layer of the compressible solver on a patch that turns with `dynamic_mesh.rotation_angle_expression` (`deformation = "rigid"`, or `smoothing` with
the patch in `moving_patches`). The matched layer keeps the normal it has at the start, so after a turn it is no longer matched. The fix sets `plain`. An angle that is a plain number gives no warning.

**SV322** (warning, `solver`, at `fluid.inner_tolerance`; [ADR 1725](adr/1725-f1644-registration-a-gas-run-in-time-with-a-loose-inner-tolerance-says-so.md)) needs the case only: a gas run in time (`pimple`) whose
`fluid.inner_tolerance` times the number of steps `solver.end_time / solver.dt` is above 0.01. Each step may leave that part of the temperature and of the speed of sound undone, so the values in time can be wrong by more than 1 %
however much the gas changes. The fix sets a power of ten that passes. Most flows change by less and need less; [the run itself](run-control.md) says so when that is so.

**SV318** (warning, `solver`, at `boundaries.<patch>.loss_coefficient`; [ADR 1609](adr/1609-f1477-registration-why-a-strong-vent-fails-with-simplec.md)) needs the case only: a `vent` with `loss_coefficient` K above `3 / solver.alpha_u`
(3.33 at the default) in a `simplec` case with `pseudo_mode = "off"`. Every face of a vent takes its pressure from the velocity of its own cell, lagged with the weight 0.5; above the limit neighbouring rows of cells can overshoot in
turn and drift apart, also with `simplec_boundary_compensation = true`. The limit is safe on every mesh and not sharp: some meshes settle above it. The way out is `pseudo_mode = "physical"` with
`pseudo_dt` of at most `(h / U) / (K/3 - 1/alpha_u)`, with the cell length `h` along the flow and the speed `U` at the vent. No fix, as the step depends on the flow.

**SV331** (info, `solver`, at `solver.symmetry_face_value`; [ADR 1818](adr/1818-f1762-registration-the-velocity-of-a-symmetry-plane-at-the-centre-of-its-face.md)) needs a built simulation: with
`face_centre`, the number of faces on symmetry planes where the change from the cell to the face is bounded. See [the key](#value-at-symmetry-planes-solversymmetry_face_value-f-1762-adr-1818).

**SV323** (warning, `solver`, at `solver.linear_upwind_limiter`; [ADR 1730](adr/1730-f1649-registration-a-limiter-for-linear-upwind-in-the-variable-density-solver.md)) needs the mesh: a gas of variable density with `convection = "linear_upwind"` and
no limiter, on a mesh with an internal face of 72 degrees or more between its normal and the line between its two cell centres. Of 46 runs on such meshes in the ADR 16 ended early, and none of 68 on milder ones. Set the limiter, or `"tvd_minmod"`, or `"upwind"` (first order).
A run that diverges on such a mesh says the same instead of asking for a smaller time step.

**SV334** (warning, `solver`, at the first key it names; [ADR 1880](adr/1880-f1824-registration-a-limiter-for-what-the-flow-carries.md)) needs the case only: constant density, `solver.linear_upwind_limiter = "barth_jespersen"`, and a
temperature, scalar or species that the flow carries without this limiter. It names each of them and [its key](#a-limiter-for-what-the-flow-carries-f-1824-adr-1880). It offers no fix, since the limiter can also take a quantity further out of its range. It is silent when the key says `none`, and for a scalar that the flow does not carry.

**SV327** (info, `output`, at `solver.wall_loads`; [ADR 1807](adr/1807-f1751-registration-the-reported-wall-friction-is-not-the-applied-one.md)) needs the mesh: a `force`, `force_coefficient` or `moment` report on a wall whose
cells do not stand upright on it, as tetrahedra do, without both keys of `solver.wall_loads`. The friction shown is then not the one that the flow feels. See "Friction on tetrahedra". Reports with `component = "pressure"` are left alone.

**SV319** (warning, `solver`, at `solver.alpha_p`; [ADR 1672](adr/1672-f1590-registration-simple-at-the-default-pressure-relaxation-warns.md)) needs the case only: `algorithm = "simple"` with `alpha_p` at its default of 1 and
`alpha_u` of 0.9 or more. The defaults suit `simplec`; with `simple` the pressure correction is about ten times too large, and every flow on record that had to develop ran away. Try `alpha_u = 0.7` with `alpha_p = 0.3`, or `simplec`. The rule is
silent for a frozen flow, with pseudo-time, with variable density, and where the start is already the flow (air at rest, or a uniform stream that every patch repeats). A lower `alpha_u` with `alpha_p` 1 was not measured, and the rule does not speak there.

#### SV305: the averaged diagonal beside symmetry planes (F-1223, ADR 1385)

**SV305** (warning, `solver`, path `solver.component_diagonal`, fix `corrected`) says that the flow along some patches is slowed
as by a partial wall. A `symmetry`, `shear`, `partial_slip` or `marangoni` patch fixes one velocity component only. With
`solver.component_diagonal = "averaged"` the segregated kernels then brake the other components too, at the rate `s` (1/s) of
the difference between the mean of the component diagonals and the smallest one: `4 nu / (3 dz^2)` in a cell between two such
planes a distance `dz` apart, divided by `alpha_u` in a steady run. Smaller time steps and finer cells do not remove it.

The rule estimates the size, `Da = s / (1/T + K)`, and warns from `Da = 0.01`, one percent of the velocity beside the plane.
`T` is the volume of the domain over its inflow at the start, in a transient run at most `end_time`. `K` is the drag that is
there anyway: porous zones and the laminar friction of the no-slip walls. `Da` is an estimate: the measured change was up to
1.13 times as large in a transient flow, and much smaller in most others. The warning names each patch that reaches the level.

* It reads the value in force, so a case with `corrected` never gets it.
* It applies to `simple`, `simplec`, `piso`, `pimple` and the variable-density solver. It stays silent where the key does not
  act: MRF zones (always corrected), VOF, `coupled`, `compressible`, `time_advance = "fractional_step"`, a prescribed flow.
* `corrected` is refused only where the consistent correctors are on with `solver.consistent_correctors.component_diagonal = false`
  written out. The warning then has no fix. It names the setting and the choice: give that setting up, or take the results
  beside these patches as no more accurate than the size given.
* `validate_case`, `rcfd check`, `rcfd run`, `run.check`, `run.headless` and the chain show it. `rcfd validate` builds no
  simulation and does not.
* A run looks once more at its end and gives the warning then if the start did not. In a turbulent flow the eddy viscosity
  beside the plane can grow by decades after the start, and no check before the run sees that.
* The openings of the `bc_kind` catalogue that prescribe a flow direction also act on single components. They are left out:
  there the flow through the face sets the difference, not a partial wall.

**SV310** (warning, `solver`, path `energy`, `scalars.<name>` or `species.<name>`; ADR 1401) needs the case only: nothing fixes the level of this equation in a steady run, and the
run keeps the mean of its start.

**SV311** (warning, the same paths, fix `solver.level_without_value = "start_mean"`; ADR 1401): nothing fixes the level, and the relaxation keeps a mean weighted with the matrix instead of that of the start;
see [the section on such equations](#a-steady-scalar-or-temperature-that-nothing-fixes-f-1330-adr-1401).

### Feature registry (F-1108)

`crates/rcfd-api/rules/feature_registry.json` (format `rcfd-feature-registry` version 1, read by `rcfd_api::features`)
lists the features of the flow case and of the solid case file. For each feature it gives the existing key that turns it on,
with the value or absence that means off (always the schema default), the keys that name the regions it attaches to (cell
zone, patch, face zone, node, element or surface set), requirements and conflicts written as setup-rule conditions with the
rule or function that enforces each, and its roadmap items. It also lists the tables that are not features, such as
`solver`, `output` and `study`. The registry is data only. No case key, rule or run reads it, and it refuses nothing: the
checks of each section stay the authority. Tests fail when an off value differs from the schema default, when a path is
not in the schema, or when a table of either schema is neither a feature nor listed as not a feature (ADR 0947). The
requirements and conflicts of most features are added by the group items F-1109 to F-1113.

## Wave 20C: `study` (F-095, ADR 0034)

The `study` section holds a parametric study as part of the settings tree; `rcfd study <case>` runs it (see
`docs/studies.md`). An empty `study.parameters` means no study and every older case is unchanged. All keys have explicit
unset values.

| key | type, default | meaning |
| --- | --- | --- |
| `study.outputs` | list of strings, `[]` | report names that become table columns; empty = all reports, sorted |
| `study.combine` | `grid` (default) or `zip` | cartesian product (first parameter name, alphabetically, slowest) or parameters walking together |
| `study.parallel` | int, 1 | design points run at the same time |
| `study.write_results` | bool, true | write each point's result files to `<out>/points/pNNNN/` |
| `study.parameters.<name>.path` | string, `""` | settings path the parameter overrides (any path `--set` accepts) |
| `study.parameters.<name>.kind` | `list` (default), `linspace`, `logspace` | how the values are produced |
| `study.parameters.<name>.values` | list of floats, `[]` | `list`: numeric values |
| `study.parameters.<name>.strings` | list of strings, `[]` | `list`: string values (enums, file names) |
| `study.parameters.<name>.json` | list of strings, `[]` | `list`: values as JSON texts, for vectors and booleans |
| `study.parameters.<name>.start`, `.stop`, `.count` | float, float, int; 0 | `linspace`, `logspace` (geometric between the two values, both > 0) |

Static errors are located (exit 3, nothing runs):

* `study.parameters.<n>.path`: empty, unknown setting, the study's own section, a path swept twice
* `.values.<i>` / `.strings.<i>` / `.json.<i>`: value rejected by the setting's type, enum or range
* `.count` and `.start`: sweep definition
* `study.combine`: zip lengths
* `study.outputs.<i>`: no such report
* `study.parallel`
* `study.parameters`: no parameters for `rcfd study`

`Case::set` now also creates named entries nested deeper than one level (`--set study.parameters.k.path=...`).

## Wave 20B: `dynamic_mesh` (F-063, F-229, ADR 0033)

`dynamic_mesh` moves the mesh in incompressible laminar `piso` / `pimple` runs with `solver.time_scheme = "euler"`, and
since F-259 (ADR 0191) in transient compressible runs (below); see `docs/dynamic-mesh.md`. `turbulence.model = "k_omega_sst"` runs too, with
`deformation` `rigid` or `smoothing` (F-1259, ADR 1309) and any motion, also a six-degree-of-freedom body or a solved motion of `[motions]` (F-1291,
ADR 1354); with layering it is a located error at `dynamic_mesh.enabled`, as every other model is. Every key is inert while
`dynamic_mesh.enabled = false` (the default) and older cases are unchanged. Unset values: empty strings and lists, 0.

| key | type, default | meaning |
| --- | --- | --- |
| `dynamic_mesh.enabled` | bool, false | move the mesh |
| `dynamic_mesh.motion` | `prescribed` (default), `six_dof` | source of the motion of the moving patches |
| `dynamic_mesh.deformation` | `rigid` (default), `smoothing`, `layering`, `remeshing` | all points follow, or the interior is smoothed, or the layer next to the piston `xmax` of a `box_3d` mesh deforms and layers are removed and added (compressible; `piso` / `pimple` with `mesh.box_3d.section = "rectangles"` or `"triangles"`), or the piston `xmax` of the tetrahedral `box_3d` mesh of `[dynamic_mesh.remeshing]` moves with a band of `2 h0` behind it and local operators repair the cells after every step with a conservative remap (compressible only; F-305, ADR 1165, the library of F-247, ADR 0215) |
| `dynamic_mesh.region_motion` | string, `""` | the motion of `[motions]` that moves the moving patches, with the optional table `[dynamic_mesh.region_coupling]` (F-1070, ADR 1258; see "A motion on a dynamic mesh"); empty = `dynamic_mesh.motion` |
| `dynamic_mesh.moving_patches` | list of strings, `[]` | patches that carry the motion (required, except for a rigid prescribed motion, ADR 0183 P-B) |
| `dynamic_mesh.follow_patches` | list of strings, `[]` | patches whose velocity is the mesh velocity (empty = the moving patches); their `velocity` must stay `"fixed"` and their `velocity_value` only sets the initial flux |
| `dynamic_mesh.fixed_patches` | list of strings, `[]` | smoothing: patches whose points do not move; all other non-moving patches slide in their plane |
| `dynamic_mesh.rest_patches` | list of strings, `[]` | `deformation = "rigid"` only: walls at rest on the moving mesh (ADR 0183 P-B); each face gets the velocity `(m_f/abs(S_f)) n_f` (no tangential part; the normal part carries the swept volume, so no relative flux crosses the wall) and the fixed-flux pressure condition of a following wall; not in `moving_patches` or `follow_patches`; `velocity` must stay `"fixed"` with `velocity_value` 0 and no velocity expression (located errors) |
| `dynamic_mesh.displacement_expression_x`, `_y`, `_z` | string, `""` | displacement in m, expression of `t` (e.g. `"1 [m/s^2] * t^2"`); empty = 0 |
| `dynamic_mesh.rotation_angle_expression` | string, `""` | dimensionless angle in radian, expression of `t` |
| `dynamic_mesh.rotation_origin`, `.rotation_axis` | list of 3 floats, `[]` | point on the axis (default origin), axis (default z) |
| `dynamic_mesh.smoothing.method` | `laplacian` (default), `inverse_distance`, `inverse_volume` | diffusivity 1, `1/l^exponent` (distance to the nearest moving face) or `1/V^exponent` (mean initial volume of the two cells of the face, so small cells deform less; ADR 0203) |
| `dynamic_mesh.smoothing.exponent` | float, 1 | exponent of the inverse-distance or inverse-volume diffusivity (0 to 10) |
| `dynamic_mesh.smoothing.substeps` | int, 1 | reserved; only 1 is accepted |
| `dynamic_mesh.smoothing.tolerance` | float, 1e-12 | relative tolerance of the displacement solve |
| `dynamic_mesh.smoothing.solves` | `every_step` (default), `once` | `once`: one solve for each direction of a prescribed motion, at most five in a run, added up at every step (F-1600, ADR 1685); the points agree to the tolerance of the solve. Refused for `six_dof`, solved motions, `[mesh.sliding]` and every other `deformation` |
| `dynamic_mesh.compressible.time_step` | `absolute` (default), `mesh_speed` | optional table `[dynamic_mesh.compressible]` (ADR 0257): the explicit step of a moving compressible run from `abs(u.n) + c`, or from `abs(u.n - w_n) + c` with the normal mesh speed `w_n` of the last step |
| `dynamic_mesh.remeshing.generator` | `tetrahedral` (default, the only value) | optional table `[dynamic_mesh.remeshing]` (F-305, ADR 1165), needed by and only allowed with `deformation = "remeshing"`: the `box_3d` mesh becomes the Delaunay tetrahedral mesh of the box `[0, lx] x [0, ly] x [0, lz]` whose surface is cut into `nx x ny x nz` squares, with size `h0` and 3 quality sweeps (ADR 0215 M0); patches `xmin`, `xmax`, `ymin`, `ymax`, `zmin`, `zmax`, all walls. A case without the table keeps its mesh, text and hash |
| `dynamic_mesh.remeshing.h0` | float, 0 | target edge length in m (`> 0`, a located error otherwise): an event runs when a cell's mean ratio falls below 0.3 or an edge leaves `[0.5 h0, 2 h0]` (ADR 0215 S1). Refused with remeshing (located): another solver than `compressible`, another generator or a mesh file, `moving_patches` other than `["xmax"]`, a y or z displacement or a rotation, `fixed_patches`, `[mesh.box_3d] section`, a `[mesh.transform]` rotation |
| `dynamic_mesh.remeshing.improvement_collapse` | `cavity_edges` (default), `made_edges` | which edges refuse, when longer than `2 h0`, a collapse that would raise the mean ratio of a poor cell: `cavity_edges` counts every edge of the cells the collapse leaves (ADR 0215 amendment 2); `made_edges` counts only the edges the collapse makes, so a long edge that was already there does not hold a poor cell (F-1233, ADR 1243: on ADR 1165's piston with the stroke `T = 4` the default leaves a cell at a mean ratio of 0.140). A case without the key runs as before |
| `dynamic_mesh.remeshing.limit_face_angle` | bool, `true` | repair the first mesh when it has a face above 85 degrees non-orthogonality, the limit of the mesh check (F-1328, ADR 1405): the cells round such a face are filled again, the surface stays; a mesh within the limit is not changed. With `false` the mesh stays as the mesher leaves it, and the error of the mesh check names this key |
| `dynamic_mesh.remeshing.long_edge_split` | `midpoint` (default), `absorbing` | how an edge longer than `2 h0` on an edge of the box is split (F-1237, ADR 1449): `midpoint` splits it at its midpoint, or leaves it while a point beside it is in the way (ADR 0215); `absorbing` then draws that point into the new one, or splits the edge at a point clear of it. On ADR 1165's piston such edges stayed for up to 1751 steps and held cells at a mean ratio of 0.140 (0.204 with `made_edges`). A case without the key runs as before and keeps its text and hash |
| `dynamic_mesh.uneven_steps` | `plain` (default), `corrected` | what a step does that is longer or shorter than the one before, beside a wall that speeds up or slows down (F-1655, [ADR 1736](adr/1736-f1655-registration-the-pressure-on-a-moving-wall-in-a-step-of-another-length.md)): with `plain` the pressure of the acceleration is `(h1 + h2)/(2 h2)` times too large in a step `h2` after a step `h1`, and a run says so once in a warning of the kind `uneven_steps`; with `corrected` it is right. See "Steps of uneven length" in [dynamic-mesh.md](dynamic-mesh.md#steps-of-uneven-length). Also read with `[mesh.overset]`; a located error with `solver.algorithm = "compressible"` and with `[mesh.sliding]` |
| `dynamic_mesh.wall_displacement.x`, `.y`, `.z` | expression strings, `""` | optional table `[dynamic_mesh.wall_displacement]` (F-1044, ADR 1294): the displacement in m, in the rotor frame, of the `moving_patches`, walls of the rotor of `[mesh.sliding]`, as expressions of `x, y, z` (the undeformed position with the rotor at angle 0) and `t`. Only with `[mesh.sliding]` on a full annulus (generator or one declared pair), `enabled = true` and `deformation = "smoothing"`; zero at the interface points. Not with a sector or planar pair, BDF2, the fractional step, a turbulence model, `mesh.sliding.motion`, `turning_walls`, `radial_inlet`, `six_dof`, `region_motion`, the expressions of `t` above, `follow_patches`, `rest_patches` or `[dynamic_mesh.force_reports]`: each is a located error. See `docs/dynamic-mesh.md` |
| `dynamic_mesh.wall_motions.<name>.patches` | list of strings, `[]` | optional table of named entries (F-1554, ADR 1662): several walls, each with its own prescribed motion, on one mesh with `deformation = "smoothing"`, in place of `moving_patches` and the displacement and rotation keys of the section. The patches this motion moves (required). Refused at their keys: a patch in two entries or also in `fixed_patches`, two entries whose walls share a mesh point, an entry that moves nothing, `region_motion`, `motion = "six_dof"`, `[mesh.sliding]` |
| `dynamic_mesh.wall_motions.<name>.displacement_expression_x`, `_y`, `_z`, `.rotation_angle_expression`, `.rotation_origin`, `.rotation_axis` | as the keys of the section | the motion of these patches. The run records the monitors `worst_cell_ratio` and `worst_cell`, and ends before a cell is down to 0.01 of its first size |
| `dynamic_mesh.slide.on` | `shape` (default in the table), `faces` | optional table `[dynamic_mesh.slide]` (F-1593, ADR 1678; absent = `faces`), with `deformation = "smoothing"`: the points of a wall that neither moves nor is fixed stay on its true shape (a plane, cylinder or cone recognised from the first points, else the first triangles), or move across the normals of the first faces, which leaves a curved wall. The table records the monitor `wall_distance` in m |
| `dynamic_mesh.slide.walls.<patch>.shape` | `auto` (default), `plane`, `cylinder`, `cone`, `surface` | the shape of the whole patch, where the recognised one is not right (a round wall of few flat sides). Refused when a first point is farther from it than 1e-3 of the size of the patch |
| `dynamic_mesh.slide.walls.<patch>.point`, `.axis`, `.radius`, `.half_angle` | list of 3, `[]`; float, 0 | where that shape is: a point on the plane or the axis, the normal or the axis, the radius at the point, the half angle in rad of a cone that opens along the axis. None of them = fitted to the first points |
| `dynamic_mesh.meshes.<name>.file`, `.time` | string, `""`; time, 0 | optional table of named entries (F-1509, ADR 1673): meshes that the run changes to on the way, in the order of their times, with `deformation = "smoothing"`, a prescribed motion, laminar flow, `piso` / `pimple` or the variable-density solver with an ideal gas. The file is read as `mesh.file`, holds the mesh as it is at its time, with the walls where the motion has them, and has the patches of the first mesh in the same order. The time lies after 0 and before `solver.end_time`; the steps up to it, and from the last change to the end, are of equal length and at most `solver.dt`, so that one of them ends on it. The run records `mesh_volume_step` and `mesh_pressure_step` at each change. See `docs/dynamic-mesh.md` |
| `dynamic_mesh.meshes.<name>.closes`, `.opens` | list of two walls, empty | the walls on the sides of a narrow gap that this mesh leaves out, or has again (F-1509, ADR 1673 amendment 5). See `docs/dynamic-mesh.md` |
| `dynamic_mesh.meshes.<name>.gap_volume` | float, 0 (m3) | volume of that gap, within 1e-6 of the volume of the mesh |
| `dynamic_mesh.meshes.<name>.separates` | bool, `true` | the gap is the only way between two spaces; `false` = there is a way round it |
| `dynamic_mesh.wall_difference` | float, 1e-6, 0 to 4e-3 | part of the volume by which such a mesh may differ from the one it takes over from, where round walls have other points (F-1509, ADR 1673). A difference elsewhere is refused. A case without the key keeps its text and hash |
| `dynamic_mesh.force_reports.wall_pressure` | `prescribed_gradient` (default since ADR 0346), `boundary_value` | optional table `[dynamic_mesh.force_reports]` (F-440, ADR 0342; absent = `prescribed_gradient`, except with `deformation = "layering"` or the compressible solver, where it is `boundary_value`): the face pressure of the `force`, `moment` and `force_coefficient` reports on the following and resting walls: the face pressure of `rcfd_fv::sixdof::patch_force_moment_wall_gradient` with the fixed-flux gradient of the last step, or the stored face value of the pressure condition (the wall-cell value; low by `1/(2N)` on an accelerated column of `N` cells, ADR 0269; the default before ADR 0346) |
| `dynamic_mesh.six_dof.mass` | float, 0 | kg, must be > 0 for `motion = six_dof` |
| `dynamic_mesh.six_dof.inertia` | list, `[]` | 3 principal moments or 6 components `xx yy zz xy xz yz`, kg m^2 |
| `dynamic_mesh.six_dof.position`, `.velocity`, `.angular_velocity` | list of 3, `[]` | initial centre of mass, velocity, angular velocity. The angular velocity is along the body's axes, which are the world's without `orientation_axis`; with `about_axis` and `hinge` it is the start rate about `axis`, and a part across the axis, or any value with `locked`, is a located error that says what to write (F-1278, ADR 1330). The velocity is along the world's axes. A part along an axis of `translation_locked` is a located error, and so is any velocity of a `hinge` but the one its centre of mass has from the rate about the pivot (F-1307, ADR 1396); the message gives the vector to write |
| `dynamic_mesh.six_dof.orientation_axis`, `.orientation_angle` | list of 3, `[]`; float, 0 | initial orientation (empty axis = identity) |
| `dynamic_mesh.six_dof.translation_locked` | list of bool, `[]` | locked world axes (empty = none) |
| `dynamic_mesh.six_dof.rotation` | `locked` (default), `free`, `about_axis`, `hinge` | rotational freedom |
| `dynamic_mesh.six_dof.axis`, `.pivot` | list of 3, `[]` | axis for `about_axis` / `hinge`; a point on the hinge axis |
| `dynamic_mesh.six_dof.stiffness`, `.damping`, `.rest_position` | list of 3, `[]` | translational spring and damper per world axis |
| `dynamic_mesh.six_dof.torsion_stiffness`, `.torsion_damping`, `.torsion_rest_angle` | float, 0 | torsional spring and damper (single-axis rotation) |
| `dynamic_mesh.six_dof.gravity` | bool, false | weight from `physics.gravity` |
| `dynamic_mesh.six_dof.force_patches` | list of strings, `[]` | patches the flow force is integrated on (empty = moving patches) |
| `dynamic_mesh.six_dof.integrator` | `rk4` (default), `newmark` | body integrator (`newmark` not for free rotation) |
| `dynamic_mesh.six_dof.coupling.scheme` | `loose` (default), `strong` | optional table `[dynamic_mesh.six_dof.coupling]` (F-350, ADR 0266; absent = `loose`): the flow force at the start of the step drives the body (ADR 0033 D7), or every step iterates body, mesh and flow until the force held over the step is converged (`rcfd_fv::fsi::strong_step`, ADR 0250) |
| `dynamic_mesh.six_dof.coupling.relaxation` | `aitken` (default), `fixed` | strong: Aitken's factor, started every step from the factor of `added_mass` and capped at 2, or that factor fixed |
| `dynamic_mesh.six_dof.coupling.added_mass` | float, 0 | strong: estimate `m'` of the added mass in kg (`>= 0`); the factor is `2M/(2M + m')` (ADR 0250 D5); 0 gives 1 |
| `dynamic_mesh.six_dof.coupling.tolerance` | float, 1e-8 | strong: converged when `abs(F_new - F)/max(abs(F_new), force_scale)` and the same for the moment are at most this (`> 0`) |
| `dynamic_mesh.six_dof.coupling.force_scale`, `.moment_scale` | float, 0 | strong: floors of the force (N) and moment (N m) norms in the test (`>= 0`), e.g. the largest spring force |
| `dynamic_mesh.six_dof.coupling.max_iterations` | int, 20 | strong: cap of the flow solves of one step (`>= 1`) |
| `dynamic_mesh.six_dof.coupling.at_cap` | `stop` (default), `continue` | strong: a step that reaches the cap stops the run (`dynamic_mesh: step N, t = ...: dynamic_mesh.six_dof.coupling.max_iterations: ...`), or is kept and the run goes on with one warning event (`kind = "coupling_cap"`) |
| `dynamic_mesh.six_dof.coupling.wall_pressure` | `prescribed_gradient` (default since ADR 0346), `extrapolated` | loose or strong (F-358, ADR 0269; absent = `prescribed_gradient`): the wall pressure of the body force on the following and resting walls: the cell value extrapolated with the normal part from the fixed-flux pressure gradient of the last step (`patch_force_moment_wall_gradient`), or with the cell gradient (`patch_force_moment`; first order there, low by `1/(4N)` on a piston column of `N` cells, ADR 0252; the default before ADR 0346) |

Static errors are located at the key:

* unknown patch names
* expression syntax and dimension
* zero rotation axis with a rotation expression
* negative exponent
* `six_dof` without positive mass and inertia
* wrong list lengths

Combinations that are not implemented are reported at `dynamic_mesh.enabled`:

* `solver.algorithm` other than `piso` / `pimple` / `compressible`
* a `time_scheme` other than `euler` (`piso` / `pimple`)
* turbulence, energy, scalars, particles, momentum sources, rheology, statistics, restart

A mesh that becomes invalid stops the run: `dynamic_mesh: step N, t = ...: mesh error: cell i has non-positive volume ...`.

### Strong body-flow coupling (F-350, ADR 0266)

The loose coupling is unstable when the added mass of the fluid exceeds about twice the body's mass (ADR 0250 D3: a
growth of `sqrt(m_a/(2M))` per step whatever the time step). The optional table `[dynamic_mesh.six_dof.coupling]` with
`scheme = "strong"` runs the sub-iterated step of ADR 0250 instead; a good `added_mass` is the fluid mass the body must
push (for a piston driving a column of length `L` and cross-section `A`, `rho A L`), and a good `force_scale` the largest
spring or weight force. Without the table, or with `scheme = "loose"`, nothing changes. The spring-mounted piston of
ADR 0250 at an added-mass ratio of 4:

```toml
[dynamic_mesh.six_dof.coupling]
scheme = "strong"
relaxation = "aitken"
added_mass = 0.04
tolerance = 1e-8
force_scale = 0.019739208802178716
max_iterations = 20
```

Located static errors (at the key): `scheme = "strong"` with `motion = "prescribed"`, with
`rest_patches` or with `integrator = "newmark"` (at `scheme`); a tolerance that is not positive; a negative
`force_scale`, `moment_scale` or `added_mass`; `max_iterations < 1`. Every strongly coupled step is recorded
(`Simulation::coupling_records`: iterations, converged, last test quantity).

The key `wall_pressure` of the same table (F-358, ADR 0269) acts with either scheme, unlike the other keys, which are
inert under `loose`. The default wall pressure of the body force extrapolates the wall-cell pressure with a
least-squares gradient that sees the stored zero-gradient wall value, while the step's pressure equation used the
prescribed gradient `-n . a_wall` of the moving wall: the gradient of the wall cell comes out half and the force is low by
a quarter cell over the column (1.25 percent of the added mass of a 20-cell piston column, `+0.13` percent in the
frequency of ADR 0211's spring-mounted piston at a mass ratio of 0.2). `prescribed_gradient` takes the normal part from
that gradient, which the driver keeps from step to step (`Simulation::dynamic_wall_gradients`); it is the default since
ADR 0346 (approved by the maintainer on 2026-11-12), so the table below is only needed to state it, and
`wall_pressure = "extrapolated"` gives the old wall pressure bit for bit:

```toml
[dynamic_mesh.six_dof.coupling]
wall_pressure = "prescribed_gradient"
```

A written `wall_pressure = "prescribed_gradient"` with `motion = "prescribed"` is refused at the key (a prescribed
motion has no body force; without the table nothing is refused). The flip of the default moved the result of every
six-DOF case that does not write the key (ADR 0269 lists them; ADR 0346 checks the moves: the spring-mounted piston at a
mass ratio of 0.2 `omega_m/omega` `1.001307` to `1.000264`, at 4 with the strong scheme `1.005081` to `1.000042`). A
coupling table that leaves the key out now holds `wall_pressure = "prescribed_gradient"` in its written text. The force
and moment reports (`[reports.<n>]`) are not changed by this key; the table `[dynamic_mesh.force_reports]` below
selects theirs.

### Force reports on moving walls (F-440, ADR 0342)

The `force`, `moment` and `force_coefficient` reports take the face pressure of the pressure condition, which on a
moving wall is the wall-cell value: on a column of `N` cells accelerated by its wall the pressure force is low by
`1/(2N)` (2.5 percent on 20 cells, ADR 0269 AU1b). The optional table makes them take, on every following and resting
wall, the face pressure of `patch_force_moment_wall_gradient` with the fixed-flux pressure gradient the step's pressure
equation used (the vector `Simulation::dynamic_wall_gradients`; `Simulation::report_pressure_face_values` gives the face
values); on that column the deficit falls to a few `1e-6`. It acts with prescribed and six-DOF motion, for every
component of the reports; other patches and the viscous part are unchanged, and so is the run itself. It is the default
since ADR 0346 (approved by the maintainer on 2026-11-12), so the table below is only needed to state it:

```toml
[dynamic_mesh.force_reports]
wall_pressure = "prescribed_gradient"
```

Before the first step the stored values are used. A written `prescribed_gradient` with `deformation = "layering"` (the
layered step keeps no gradient) or with `solver.algorithm = "compressible"` is refused at the key; without the table those
cases keep the stored values silently. `wall_pressure = "boundary_value"` gives the reports of before ADR 0346 bit for
bit.

### Compressible ALE and layering (F-259, ADR 0191, ADR 0257)

With `solver.algorithm = "compressible"` and `compressible.mode = "transient"`, `dynamic_mesh` moves the mesh of the
explicit density-based solver with the ALE step of ADR 0090. The motion is prescribed (`displacement_expression_*`,
`rotation_angle_expression`) with `deformation = "rigid"` or `"smoothing"` as above. A slip wall that moves carries the mesh
speed itself, so `follow_patches` and `rest_patches` stay empty.

`deformation = "layering"` runs ADR 0090's planar layer stack. The mesh is `box_3d` with `nx >= 2` layers along x, and the
piston is the patch `xmax` (`moving_patches = ["xmax"]`) at `x = lx + d_x(t)` from `displacement_expression_x`. Only the
layer next to the piston deforms. It is merged with its neighbour when its height falls below 0.4 `lx / nx` and split into
`lx / nx` plus the rest above 1.6 `lx / nx` (ADR 0090's registered thresholds, no key). Cell totals of mass, momentum and
energy are carried through every change exactly, and the cell count of the run changes with the layers. With
`[mesh.box_3d] section = "triangles"` the layers are prisms (ADR 0213), with the same piston and thresholds.

By default the time step is the explicit step of the current mesh with the absolute velocity (`|u.n| + c`); the mesh
speed does not enter it, so keep the piston well below the speed of sound. The optional table
`[dynamic_mesh.compressible]` with `time_step = "mesh_speed"` (ADR 0257) takes the mesh-speed step of F-258 (ADR 0207)
instead: the signal speed `|u.n - w_n| + c` relative to each face, with the normal mesh speeds `w_n` of the last step (the
absolute step on the first step and on the step after a layer change). The default is unchanged because the other step
changes the bits of every moving compressible run (ADR 0207 Q2 is open).

Characteristic conditions (`total_inlet`, `pressure_outlet`, `nonreflecting`, `farfield`) may be on patches that move
(ADR 0257; refused until then). They are evaluated in the frame of the moving face (ADR 0207): the switches read the
normal velocity relative to the face, and the far field's free stream and the total inlet's total conditions and
direction are lab-frame data.

Located errors (the path in brackets):

* `compressible.mode = "steady"` (`dynamic_mesh.enabled`)
* `motion = "six_dof"` (`dynamic_mesh.motion`; six-DOF coupling of the compressible solver is F-244)
* a non-empty `follow_patches` or `rest_patches` (that key)
* `time_step = "mesh_speed"` with a solver other than `compressible` (`dynamic_mesh.compressible.time_step`)
* layering with a mesh file that records no layer stack, or one that does not fit the recipe or the mesh of the file
  (`mesh.source`, see below), or another generator (`mesh.generator`), with `moving_patches` other than `["xmax"]`, with a y or z displacement or a rotation (that
  key), with `mesh.nx < 2`, with `fixed_patches`, or with `mesh.transform` (`mesh.transform.rotate_z_deg`)

Layering takes a mesh file that `build_mesh` wrote for the family `box_3d` with at least 2 layers (F-1094, ADR 1361). The
file records its stack (`provided/layer_stack`) with the axis `x`, the number of layers and the piston patch `xmax`
(`provided/layering`). The run uses the stack that the file's recipe builds, never the record alone: the record must say
the same, and the rebuilt mesh must be the case's mesh bit for bit, so `mesh.scale`, a rotation, `mesh.periodic_pairs` or
`mesh.exclude` that changes it is refused. The run then gives the bits of the generator case. With `piso` /
`pimple` the `section` of the build must be `rectangles` or `triangles`; the case has no `[mesh.box_3d]` table.

A piston driven through the last static plane stops the run: `dynamic_mesh: step N, t = ...: mesh error: layering: piston at
... is not beyond the last static plane ...`.

### Layering with `piso` / `pimple` (F-259, ADR 0257)

`deformation = "layering"` also runs on the incompressible transient path (F-257, ADR 0213), on a `box_3d` mesh with
`[mesh.box_3d] section = "rectangles"` or `"triangles"`, or on a mesh file built with one of these sections. The piston is `xmax` (`moving_patches = ["xmax"]`, its velocity
condition `"fixed"`, as for every following patch) at `x = lx + d_x(t)`. Each step moves the piston plane, takes the ALE
step of ADR 0033 and then checks the piston layer against the thresholds 0.4 and 1.6 of `lx / nx`. A layer change carries
the velocity and the pressure over by cell volume and the face flux so that the discrete continuity holds on the new mesh
(ADR 0213 M3, M4). The other rules of the incompressible moving mesh apply (implicit Euler, no turbulence, energy,
scalars, particles, sources, restart).

Located errors: layering with `piso` / `pimple` and `section = "box"` or no table, or with an algorithm other than
`compressible`, `piso` and `pimple` (`dynamic_mesh.deformation`); `motion = "six_dof"` (`dynamic_mesh.motion`); a velocity
expression on a patch, a boundary-condition catalogue entry, lumped components, a Marangoni stress or user functions, which
are sized to the mesh that a layer change replaces (`dynamic_mesh.deformation`); and the layering errors of the list
above.

## `motions` and `connectors` (F-1069, ADR 1241)

Two optional tables of named entries, absent from a case that does not write them (the data model of ADR 0941). A motion
is a rotation of a region about an axis; a connector is a load between the solved rotations. `[mesh.sliding]` takes a
motion with `motion = "<name>"` (the key `mesh.sliding.motion`, default empty) in place of `angular_velocity`; the two
together are a located error. A `rotating_frame` source takes one with `sources.<n>.motion` (F-1071, ADR 1259; see
`sources`). A dynamic mesh takes one with
`dynamic_mesh.region_motion = "<name>"` (F-1070, below).

`[motions.<name>]`:

| Key | Meaning |
| --- | --- |
| `region` | The cell zone the motion moves. For `[mesh.sliding]` it must be the pair's rotor zone: `rotor` on the two generators, the entry's `rotor_zone` on a named pair. For a `rotating_frame` source it is empty or the source's `cell_zone`. Empty: a lumped inertia that moves no mesh |
| `kind` | `"fixed"` (default), `"prescribed"` or `"solved"` |
| `axis`, `origin` | The rotation axis `[x, y, z]`, any length but zero (required unless fixed), through `origin` (m; empty: the origin). For `[mesh.sliding]` they must be the pair's axis |
| `dofs` | Empty or `["rotation"]`: the rotation about `axis`, named `<name>.rotation` by connectors; `["translation"]`: a solved translation along `axis`, named `<name>.translation`, for `dynamic_mesh.region_motion` only (F-1070). One per motion |
| `angular_velocity` or `angle_expression` | prescribed: the constant speed in rad/s (the same run, bit for bit, as `mesh.sliding.angular_velocity` of that speed), or the angle as an expression of `t` in radian, of either sign and sense also on a sector pair (F-1327, ADR 1398) |
| `inertia` or `[motions.<name>.inertia_from]` | solved: the moment of inertia about the axis in kg m^2, of the whole rotor (also on a sector pair, whose fluid torque is multiplied by the number of sectors), or `solid_case` and `set`: the inertia of an element set of a solid case (F-1068). Under the service sandbox (`--root`) and in `validate_case` that file, its mesh file and its superelement files must lie inside the root (F-1261) |
| `mass` | solved translation: the mass in kg, in place of `inertia` (F-1070, [ADR 1306](adr/1306-approved-edits-registration-held-test-golden-and-description-edits.md)) |
| `[motions.<name>.initial]` | solved rotation: `angle` (rad) and `angular_velocity` (rad/s) at `t = 0`; the rotor walls start at that speed. Solved translation: `position` (m, along the unit axis from `origin`) and `velocity` (m/s) at `t = 0` (ADR 1306) |
| `force_patches` | solved: the walls whose fluid torque loads the motion: rotor walls, and turning walls of `[mesh.sliding.pressure]`, which then turn at the motion's speed (F-1224); empty: all the rotor walls (for a `rotating_frame` source the no-slip walls of its zone that are not `laboratory_walls`) |
| `[motions.<name>.coupling]` | solved: `scheme = "explicit"` (default): the fluid torque of the start of the step (ADR 1233), or `"implicit"` (F-1067, below) |

A solved motion is integrated with the fourth-order Runge-Kutta scheme from the fluid torque and the connectors, and
the rotor walls take the speed of the end of each step. Keep `solver.component_diagonal = "corrected"` (the default) where the ends
are symmetry planes, and keep `nu dt / h^2` below about 10 with non-orthogonal correctors (ADR 1233). The angle is the
monitor `sliding_angle`. A solved motion that no technique names is checked and not advanced.

A rotor lighter than the fluid that one step moves is unstable with the explicit scheme. `scheme = "implicit"` iterates
motion and flow within every step until the fluid torque is converged
([ADR 1274](adr/1274-f1067-registration-sub-iterated-coupling-of-a-solved-rotation.md),
[ADR 1306](adr/1306-approved-edits-registration-held-test-golden-and-description-edits.md)), for the motion that
`mesh.sliding.motion` names:

| Key of `[motions.<name>.coupling]` | Default | Meaning |
| --- | --- | --- |
| `relaxation` | `"aitken"` | the update of the torque: `"aitken"` (factor at most 2), `"least_squares"` or `"fixed"` |
| `first_factor` | 0.5 | the factor of a step's first update, or the fixed factor; above 0 and below 2 |
| `tolerance` | 1e-8 | converged when the torque changes by at most `tolerance` times the larger of itself and `torque_scale` |
| `torque_scale` | 0 | that floor, N m on the whole rotor; set it where the torque passes through zero |
| `max_iterations` | 20 | the flow solves of one step; a step that needs more stops the run |

These keys are refused with the explicit scheme. On a sector pair set `solver.periodic_partner = "implicit"` as well. With the
default, `"lagged"`, the velocity across the periodic seams is one iterate behind, and a light rotor's decay is less accurate
than on the full annulus (an error of 4.85e-2 where 2.15e-2 is allowed, in
[ADR 1283](adr/1283-f1067-registration-adr-1274-checks-again-with-the-implicit-periodic-partner-and-sst.md)). The set-up rule
`SV303` warns about it (see [the key](#implicit-periodic-partner-solverperiodic_partner-f-1253-adr-1318)).

`[connectors.<name>]` acts between the DOF `a` (`"<motion>.rotation"` of a solved motion, required) and `b` (a second
one, or `"ground"`, the default). With `d = q_a - q_b` its load `L` acts as `+L` on `a` and `-L` on `b`.

| `type` | Keys |
| --- | --- |
| `"spring"` | `stiffness`, `rest`: `L = -stiffness (d - rest)` |
| `"damper"` | `damping`: `L = -damping d'` |
| `"constant"` | `value` |
| `"table"` | `against` (`"speed"`, `"position"` or `"time"`), `points` (`[[x, y], ...]`, `x` increasing), `extrapolation` (`"refuse"`, the default, or `"hold"`) |
| `"limit"` | `against` (`"speed"` or `"position"`), `min`, `max` (beyond `1e300` in size: none), `action` (`"stop"` or `"end_run"`), `restitution` |
| `"brake"` | `torque`, and `[connectors.<name>.engage]` with `at_speed` or `at_time` (absent: from the start) |
| `"controller"` | `law = "pi"`: `measured` (`"<motion>.rotation.speed"` or `.position`), `setpoint`, `kp`, `ki`, `output_limits` (`[min, max]` or empty); `law = "expression"`: `expression`, of `t` and `<motion>.rotation.speed`, `<motion>.rotation.position` |

Located errors at load, each at its key: an `axis` of zero length; a `region` that is not the pair's rotor zone; a
region named by two motions (both are named); a connector end that is no solved DOF; a key that belongs to another
`kind` or `type`; `inertia` with `inertia_from`; `angular_velocity` with `angle_expression`; a motion that is fixed, or
does not exist, named by `mesh.sliding.motion`; a motion on the planar slider; and every refusal of the connector
library (a table of fewer than two points, a floating DOF), at the entry it names.

`validate_case` gives these refusals as VC101 (MO001 to MO003, MO005 to MO007 and MO103 of ADR 0941's catalogue; a wrong end of a
connector with the `nearest` solved DOFs) and adds, for a case that loads (F-1077,
[ADR 1319](adr/1319-f1077-registration-motion-diagnostics-in-validate-case.md)):

| Code | Severity | Key | Given when |
|---|---|---|---|
| `MO004` | warning | `motions.<n>.region` | no technique names the motion and its region is no cell zone of the mesh |
| `MO005` | warning | `motions.<n>.axis` | the axis line does not meet the box of the region (a sector about that axis is excepted) |
| `MO101` | warning | `motions.<n>.force_patches` | a solved motion of the sliding pair or of the dynamic mesh is loaded by no wall |
| `MO102` | warning | `motions.<n>` | nothing moves a solved motion: no fluid load, load connector, initial rate or spring off its rest, on it or on a motion connected to it |
| `MO104` | warning | `motions.<n>` | a load that does not depend on the state drives a rotation, and no limit, brake, damper, spring to ground, load against the speed or fluid load holds it |
| `MO201` | info | `connectors.<c>` | springs (`connectors`) form a closed loop between solved DOFs without a damper |

For a transient case that loads it also compares `solver.dt` with what moves (F-1081,
[ADR 1480](adr/1480-f1081-registration-time-step-diagnostics-in-validate-case.md)). All are warnings; `dt_limit` is the step that
meets the limit, null where none does:

| Code | Key | Given when |
|---|---|---|
| `TS101` | `solver.dt` | a motion turns the mesh by more than 5 degrees per step at the largest speed that the set-up states: the initial or the constant prescribed one, a bound of a `limit` against the speed, or where a table against the speed balances an estimate of the fluid's friction |
| `TS102` | `solver.dt` | a spring has fewer than 20 steps per period of `sqrt(k/I)` |
| `TS103` | `solver.dt` | the same for the springs of a part together with the fluid's added inertia, and for the lowest mode of the solid case of `inertia_from` |
| `TS104` | `motions.<n>.coupling.scheme`, `dynamic_mesh.region_coupling.scheme` | the coupling is explicit and the inertia is below what the fluid at the walls needs at this step: its potential flow and the layer that a step moves; on a dynamic mesh half of that |
| `TS105` | `solver.n_correctors` | a sliding pair with two pressure correctors and `euler` turns at a Courant number above 6.2 with one outer iteration, 8.2 with three to five and 5.0 with two or with more than five ([ADR 1455](adr/1455-f1276-registration-the-limit-of-two-pressure-correctors.md), [ADR 1480](adr/1480-f1081-registration-time-step-diagnostics-in-validate-case.md)) |

The fluid's inertia is an estimate with the molecular viscosity; its pressure part is left out above 200 000 cells (`pressure_part`),
so a warning can be missing there.

None of these codes is an error, since such a case runs. A rotor that the flow alone drives to runaway gets no MO104: the case does not show
it, the `runaway` outcome below does.

A run whose sliding pair is turned by a motion writes, with its other results, `motions/<name>.csv` in the output
directory for every motion it advances (F-1072, [ADR 1260](adr/1260-f1072-registration-motion-history-and-outcomes.md)):
one row for the start and one per step of `time_s`, `angle_rad`, `speed_rad_s`, `acceleration_rad_s2`,
`fluid_torque_nm` (on the whole rotor, the torque the step was advanced under), `connector.<name>_nm` for each connector
on the motion (its torque on this motion), `power_w` (fluid torque times speed), `coupling_iterations` and
`coupling_residual_nm` (how far the fluid torque moved over the step). `motions/summary.json` holds the outcomes of each
solved motion, each by a fixed rule, with the list `fired`:

| Outcome | It fires when |
| --- | --- |
| `spin_up` | the start speed is at most half the final speed (the balance speed, an oscillation's mean, else the end speed) and the speed, once past half of it, stays there; the times to 0.5, 0.632, 0.9 and 0.95 of it. The final speed is a large enough share of the largest speed (below) |
| `balance` | over the last fifth of the run the speed stays within 1 % of its mean and the mean net torque is within 1 % of the opposing torques; otherwise `steady` is false and `speed` is the predicted balance speed, or null |
| `overspeed` | the speed reaches a bound of a `limit` connector on the speed; the events with their start, end and extreme speed |
| `runaway` | at the end the net torque drives the motion, the speed rises beyond every earlier one, and no balance is predicted inside the range of the tables against speed (without one, within ten times the end speed) |
| `oscillation` | in the last half of the run the speed crosses its mean upwards at least three times with an amplitude of 1 % or more; period, amplitude and mean |

A motion that comes to rest is no spin-up (F-1298, [ADR 1363](adr/1363-f1298-registration-motion-history-on-a-dynamic-mesh.md)): the
final speed must be at least 0.5 of the largest speed of the run, in either direction, when it is the speed at the end of the run, and at least 0.01 of it when
it is a balance speed or an oscillation's mean. Both shares are chosen values, not derived ones. Runs from before this rule can therefore lose the
entry `spin_up`: a motion that comes to rest, and a run that ends, not steady, below half its largest speed, such as a spin-up followed by a
coast-down. The history and `speed.max` still show the earlier rise.

More than one can fire. A run that is too short for a rule can mislead it: a spin-up stopped before about a tenth of its
time constant reads as a runaway.

### A motion on a dynamic mesh (F-1070, ADR 1258)

`dynamic_mesh.region_motion = "<name>"` moves the `moving_patches` of a rigid or smoothed mesh by a motion: a prescribed
rotation, a solved rotation or a solved translation. The motion's `region` stays empty; its `force_patches` are the walls
whose fluid load drives it (empty: the moving patches).

For a translation `mass` (or `inertia`, not both) is the mass in kg and `origin` the reference point (the centre of mass)
at `t = 0`, where it starts at rest. `[motions.<name>.initial]` moves that point by `position` along the unit axis, the mesh
as given being the one at `t = 0`, and gives it the `velocity`. Its position is the coordinate of that point along the unit axis, so a spring's `rest` is such a
coordinate too, and connector values are in m, N, N/m and N s/m.

```toml
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
region_motion = "piston"

[dynamic_mesh.region_coupling]
scheme = "strong"
added_mass = 0.04
force_scale = 0.02

[motions.piston]
kind = "solved"
dofs = ["translation"]
axis = [1.0, 0.0, 0.0]
origin = [0.01, 0.0, 0.0]
inertia = 0.01

[connectors.spring]
type = "spring"
a = "piston.translation"
stiffness = 1.97
```

The optional table `[dynamic_mesh.region_coupling]` has the keys, defaults and checks of
`[dynamic_mesh.six_dof.coupling]`; absent, the coupling is loose. Its `added_mass` is in the unit of `inertia` (kg m^2 for
a rotation). A body with one free degree of freedom gives the same run either way: the falling block and the pistons of
ADR 0211 and ADR 0250 written with a motion and connectors equal their `six_dof` runs bit for bit.

A run with a solved `region_motion` writes the history and the outcomes of its solved motions as a sliding pair does
(`motions/<name>.csv` and `motions/summary.json`, F-1298, ADR 1363; a prescribed motion writes none here). With the strong scheme
`coupling_iterations` is that of the coupling and `coupling_residual_nm` the change of the fluid torque in the last iteration.
The file of a translation has the columns `time_s`, `position_m`, `speed_m_s`, `acceleration_m_s2`, `fluid_force_n`,
`connector.<name>_n`, `power_w`, `coupling_iterations` and `coupling_residual_n`, and its entry of the summary has
`"dof": "translation"` with speeds in m/s.

Located errors: `region_motion` with `motion = "six_dof"` or a key of `[dynamic_mesh.six_dof]`; an unknown or fixed motion;
the compressible solver, layering or remeshing; a displacement or rotation expression beside it; a motion with a `region`;
`region_coupling` without `region_motion`; the strong scheme with a prescribed motion or `rest_patches`. `mesh.sliding.motion`
refuses a translation.

## Wave 21B: `regions` (F-216, ADR 0036)

`regions.<name>` assigns a model to a cell zone. Without any `regions` entry nothing changes (recorded baseline hashes are
bit-identical).

| Key | Default | Meaning |
| --- | --- | --- |
| `zone` | `all` | `all`, `box`, `cell_zone` or `register`, with `box_min`, `box_max`, `cell_zone`, `register` as for `zone_sources` |
| `turbulence` | `model` | `model` (the global `turbulence.model` acts) or `laminar` |

A laminar region sets the momentum-equation face viscosity to the molecular value `physics.nu` on every face that touches
a cell of the region (boundary faces by their owner cell). The turbulence transport equations are still solved there, and
the energy, radiation and species models are not region-scoped.

Located errors:

* `regions.<n>.turbulence`: unknown value, no turbulence model configured, Reynolds stress or plugin model, rheology or a
  temperature-dependent viscosity
* `regions.<n>.zone`: no cells
* `regions.<n>.cell_zone`
* `regions.<n>.register`

## Wave 22: `linear_solver` (F-101, ADR 0038)

`linear_solver` selects where the segregated pressure solve (`simple`, `piso`, `pimple`) runs. See `docs/gpu.md`.

| Key | Value | Meaning |
| --- | --- | --- |
| `linear_solver.device` | `cpu` (default), `cuda`, `auto` | `cpu`: unchanged CPU path (bit-identical to a case without the section). `cuda`: preconditioned CG on an NVIDIA device; a missing device or toolkit is a located error. `auto`: the device for 100000 unknowns or more when one is usable, otherwise the CPU path (the reason is recorded) |
| `linear_solver.preconditioner` | `jacobi` (default), `chebyshev` | preconditioner of the device CG (the CPU path keeps its own preconditioners) |
| `linear_solver.chebyshev_degree` | int, 4 (0..32) | number of Chebyshev terms; only with `preconditioner = "chebyshev"` |

Unset keys keep their default. Errors are located at the key (`linear_solver.device`, `linear_solver.chebyshev_degree`). `device = cuda` or
`auto` with `solver.algorithm = coupled`, a compressible/energy setting or a non-constant density is a semantic error at
`linear_solver.device`. A build without the cargo feature `cuda` reports `device = cuda` at `linear_solver.device`; `auto` falls back to the CPU.

## Wave 27C: viscoelastic models and structural load export (F-135, F-237, ADR 0051)

No case-tree keys were added. The viscoelastic constitutive library and coupled channel solver (`rcfd_fv::viscoelastic`)
and the structural load export (`rcfd_post::structural`, `rcfd_io::nastran`, `rcfd_io::registry`) are library-level APIs
only, so existing cases parse, validate and run exactly as before (baseline hashes unchanged). Their errors are located
by the API argument (model parameter, patch name, element or grid id, deck line number), not by a case key. A case-tree
section is future work.

## Wave 27A: `multiphase` (F-055, ADR 0049)

`multiphase.enabled = true` selects the volume-of-fluid free-surface solver (`rcfd_fv::vof`) in place of the single-phase
transient kernel. Everything is inert and silent while `enabled = false`; setting any `multiphase.*` key then is a located
error. A case without the section is unchanged (baseline hashes bit-identical).

The model:

* two incompressible immiscible fluids
* the phase fraction `alpha` (1 = phase 1), transported with interface compression and a flux-corrected explicit limiter,
  sub-cycled to a Courant number `alpha_courant`
* mixture density and viscosity linear in `alpha`
* CSF surface tension
* well-balanced `p_rgh` gravity

| Key | Default | Meaning |
|-----|---------|---------|
| `multiphase.enabled` | false | solve the two-phase free-surface flow |
| `multiphase.model` | "vof" | only the algebraic volume of fluid |
| `multiphase.density_1/2` | -1 (unset) | phase densities [kg/m^3], required > 0 |
| `multiphase.viscosity_1/2` | -1 (unset) | dynamic viscosities [Pa s], required > 0 |
| `multiphase.surface_tension` | 0 | sigma [N/m]; continuum surface force with the curvature of `multiphase.curvature`, 90 degree contact angle at walls |
| `multiphase.compression` | 1 | compression coefficient `c_alpha` (0 = none) |
| `multiphase.alpha_courant` | 0.25 | largest Courant number of an alpha sub-step |
| `multiphase.curvature_smoothing` | 2 | smoothing passes of alpha before the CSF curvature (`curvature = "csf"` and the CSF fallback) |
| `multiphase.curvature` | "height_function" | interface curvature: `height_function` = height functions on a uniform axis-aligned Cartesian mesh with the CSF estimator on any other mesh, without surface tension and near under-resolved interfaces (ADR 0106, 0108); `csf` = the CSF estimator everywhere (before ADR 0114) |
| `multiphase.viscous_stress` | "full" | `full` = `div(mu (grad u + grad u^T))`, the transposed part explicit, non-zero at the viscosity jump (ADR 0103); `laplacian` = `div(mu grad u)` only (before ADR 0114) |
| `multiphase.pressure_amg` | "auto" | algebraic multigrid for the pressure solve: `auto` = on above 2000 cells, `on`, `off`; set `off` for a cavitating venturi, see [the run time there](#wave-29b-multiphasemixture-and-multiphasecavitation-f-127-adr-0056) (F-1393, ADR 1499). An error with `linear_solver.device = "cuda"`. At `auto` it enters neither the case hash nor the written case text |
| `multiphase.pressure_amg_dominant_rows_out` | false | the multigrid leaves cells whose diagonal outweighs their connections out of its coarser levels, the other way to run a cavitating venturi, see [the run time there](#wave-29b-multiphasemixture-and-multiphasecavitation-f-127-adr-0056) (F-1400, ADR 1509). An error with `pressure_amg = "off"` or `linear_solver.device = "cuda"`; no effect with `"auto"` and at most 2000 cells. At `false` it enters neither the case hash nor the written case text |
| `multiphase.component_diagonal` | "corrected" | `corrected` = `HbyA` consistent with the component diagonals (ADR 0103); `averaged` = mean diagonal only (before ADR 0114) |
| `multiphase.initial.shape` | "unset" | `box` (`box_min`, `box_max`), `sphere` (`centre`, `radius`), `half_space` (`normal`, `point`: the side `n . (x - point) <= 0`); required |
| `multiphase.initial.inside` | "phase_1" | which phase fills the shape; the other fills the rest |

Cells are sub-sampled 10 per direction, so a face-aligned box is exact; in 2-D give the box a z range that covers the mesh
thickness. Gravity is `physics.gravity`; the phase densities replace `physics.rho` and the viscosities `physics.nu`. The
time step is the fixed `solver.dt`; a time step above the capillary limit is flagged in the library (`capillary_dt`), not
in the tree.

The pressure is in Pa. Fields and output:

* `field("p")` is the pressure.
* `field("p_rgh")` is the modified pressure `p - rho g . (x - x_ref)`, also what `pressure()` returns and what a
  `pressure = "fixed"` boundary value sets.
* `field("alpha")` and `field("rho")` are new.
* `alpha`, `p_rgh`, `p`, `rho` are written to `solution.vtu`.

Defaults since wave 44D (ADR 0114, user decision 2026-10-24): `curvature = "height_function"`, `viscous_stress = "full"` and
`component_diagonal = "corrected"`, the library defaults of `VofSettings::new`. Results of a case without these keys therefore differ
from runs before ADR 0114; set `curvature = "csf"`, `viscous_stress = "laplacian"` and `component_diagonal = "averaged"` to get the
earlier solver. The global `solver.viscous_stress` and `solver.component_diagonal` act on the single-phase kernels only.

Located errors (path in the tree) when `multiphase.enabled = true`:

* `solver.algorithm` not `piso`/`pimple` (steady, coupled and compressible are refused)
* `fluid.density` not `constant`
* `turbulence.model`, `energy.enabled`, `rheology.model`, `properties`, `scalars`, `sources`, `components`,
  `radiation.model`, `statistics.enabled`, `dynamic_mesh.enabled`, `particles.enabled`, `chemistry`, `electric.enabled`,
  `phase_change.enabled`, `solids`, `zone_sources`
* `solver.time_advance = fractional_step`
* `solver.max_courant > 0`
* `solver.time_scheme` not `euler`
* `solver.viscous_stress = full` (use `multiphase.viscous_stress`)
* `solver.bulk_velocity`
* `solver.frozen_flow`
* `physics.body_force`
* `mesh.periodic_x/y`
* non-default `physics.rho` / `physics.nu`
* a boundary velocity other than `fixed` (no-slip: value 0), `zero_gradient` or `symmetry` (so no `partial_slip`,
  `marangoni`, `freestream`, `moving_wall`, `shear`)
* a pressure other than `fixed` or `zero_gradient`; `fixed` on a `symmetry` patch, which is closed
* `multiphase.component_diagonal = "averaged"` with a `symmetry` patch: it slows the flow along the plane (ADR 0103)
* a catalogue boundary kind
* unset required keys

Symmetry planes (F-1414, ADR 1538). `velocity = "symmetry"` stands for the mirror image of the flow and of the interface:

* no fluid passes through the plane at any angle to the axes, unlike in the constant-density solvers, which close only planes
  along the axes
* the interface meets it at 90 degrees, and curvature and viscous stress beside it are those of the mirrored domain
* gravity should lie in the plane; across it the patch acts as a frictionless wall

On a thin wedge (a few degrees) with a large viscous time step (`nu dt` far above the square of the cell width) the solver can
run away beside the planes (ADR 1529). Use a smaller `solver.dt` there.

Beside a plane oblique to the axes, a start out of balance leaves a small lasting speed along the plane: water at rest under air
kept 8e-5 m/s in a box 1 m high. Put `multiphase.reference_point` on the still surface, or use `pimple` with `solver.n_outer`
of 2 or more (3e-9 m/s) and `alpha_u = alpha_p = 1`.

Reports that assume one density (force, moment, y_plus, heat_flow, mass_flow, mass_weighted_average, vector_flux) are
refused.

The pressure solve is preconditioned CG, with smoothed-aggregation AMG as the preconditioner above 2000 cells (wave 28A:
the earlier breakdown on the 1000:1 density jump was a zero filtered diagonal in the AMG setup, fixed in `rcfd-linalg`;
ADR 0052 addendum 1).

## Wave 28A: `multiphase.mass_transfer`, `multiphase.waves`, `multiphase.reference_point` (F-226, F-227, ADR 0052)

All of these are inert (silent at their defaults, a located error when set) unless `multiphase.enabled = true` and the model or the
wave section is switched on.

| Key | Default | Meaning |
|-----|---------|---------|
| `multiphase.reference_point` | [] (origin) | `x_ref` of the gravity potential `g . (x - x_ref)`; for a tank with an open top give a point on that boundary so that still water is in equilibrium with `p_rgh = 0` there |
| `multiphase.mass_transfer.model` | "none" | `none`, `lee` or `hertz_knudsen` |
| `multiphase.mass_transfer.liquid_phase` | "phase_1" | which phase is the liquid (the other is its vapour) |
| `multiphase.mass_transfer.saturation_temperature` | -1 (unset) | `T_sat` [K], required > 0 with a model |
| `multiphase.mass_transfer.latent_heat` | -1 (unset) | `h_fg` [J/kg], required > 0 with a model; reported only, see below |
| `multiphase.mass_transfer.temperature` | -1 (unset) | prescribed temperature [K] at `temperature_point`, required > 0 with a model |
| `multiphase.mass_transfer.temperature_gradient` | [] | constant gradient [K/m] `[gx, gy, gz]`; empty = uniform |
| `multiphase.mass_transfer.temperature_point` | [] (origin) | where the temperature equals `temperature` |
| `multiphase.mass_transfer.evaporation_frequency`, `condensation_frequency` | 0 | `lee` only: `c_evap`, `c_cond` [1/s] |
| `multiphase.mass_transfer.accommodation`, `schrage` | 1, false | `hertz_knudsen` only: accommodation coefficient in (0, 1], Schrage factor |
| `multiphase.mass_transfer.molar_mass`, `vapour_pressure`, `saturation_pressure` | -1 (unset) | `hertz_knudsen` only: `M` [kg/mol], vapour-side pressure [Pa], `p_sat` at `T_sat` [Pa]; `p_sat(T)` is Clausius-Clapeyron with the constant `h_fg` |
| `multiphase.waves.inlet_patch` | "" | boundary patch at the smallest `x` that generates the wave; its velocity must be `fixed` (replaced every step) |
| `multiphase.waves.height`, `period`, `depth` | -1 (unset) | wave height `H`, period `T`, still-water depth `h` [m, s, m]; required > 0 with an inlet |
| `multiphase.waves.level` | -1 (= `depth`) | `y` of the still-water surface |
| `multiphase.waves.order`, `phase`, `ramp_periods` | 1, 0, 2 | 1 = Airy, 2 = second-order Stokes; phase offset [rad]; start-up ramp length in periods |
| `multiphase.waves.beach` | "none" | `still_water`: relaxation zone that blends `alpha` and `u` toward still water |
| `multiphase.waves.beach_x_inner`, `beach_x_outer` | 0, 0 | `x` where the computed solution has weight 1 / the target has weight 1; must differ |
| `multiphase.waves.beach_blend`, `beach_exponent` | "exponential", 3.5 | weight shape `1 - (exp(chi^p) - 1)/(e - 1)` or `(1 - chi)^n` |

Mass transfer. The liquid fraction loses `mdot dt / rho_l`. Lee uses the exponential integrator of the frozen-temperature
relaxation `d alpha / dt = -c theta alpha`, `theta = (T - T_sat)/T_sat`, so `alpha` stays in [0, 1]. Hertz-Knudsen uses
the kinetic flux times `|grad alpha|`. The pressure equation receives the volume source
`mdot (1/rho_vapour - 1/rho_liquid)`. The volume has to leave, so at least one boundary needs `pressure = "fixed"`
(located error otherwise).

LIMITATIONS:

* There is NO energy equation in the multiphase path.
* The temperature is a prescribed field (uniform plus a constant gradient).
* The latent heat `h_fg` is used for the Clausius-Clapeyron `p_sat` and for a reported latent power only.
* There is no latent-heat feedback on the temperature.
* No Stefan problem or boiling curve is solved.
* The momentum equation has no phase-change term in `rho phi`.
* The rate is limited by the liquid or vapour available in the cell (clipping, ADR 0052 addendum 2).

Waves. 2-D tank, propagation along +x, gravity along -y (any other gravity is a located error on `physics.gravity`),
phase 1 the water. The inlet sets per-face velocity and `alpha` from the linear or second-order Stokes kinematics
(`rcfd_fv::waves`) with the ramp. The relaxation zone is applied after the pressure correction as
`w * computed + (1 - w) * target` with the weights of the wave library. The volume it adds or removes is reported
(`relax_volume`) so that the volume balance stays an identity. Use `multiphase.reference_point` on the open top.

Not delivered:

* irregular and directional waves in the tree
* a wave-making piston
* three-dimensional tanks
* a relaxation target other than still water in the tree
* a general-direction inlet

## Wave 29B: `multiphase.mixture` and `multiphase.cavitation` (F-127, ADR 0056)

Both sections are additive and inert (silent at their defaults, a located error when set) unless `multiphase.enabled = true` and the model
is not `none`. A case without them is unchanged (baseline hashes bit-identical).

| Key | Default | Meaning |
|-----|---------|---------|
| `multiphase.mixture.model` | "none" | `none` or `drift_flux` (algebraic-slip mixture model) |
| `multiphase.mixture.dispersed_phase` | "phase_2" | which phase is dispersed (particles, droplets, bubbles); the other is continuous |
| `multiphase.mixture.particle_diameter` | -1 (unset) | `d_p` [m], required > 0 with `drift_flux` |
| `multiphase.mixture.drag` | "stokes" | `stokes` or `schiller_naumann` (`C_D = 24/Re (1 + 0.15 Re^0.687)`) |
| `multiphase.cavitation.model` | "none" | `none` or `schnerr_sauer` |
| `multiphase.cavitation.liquid_phase` | "phase_1" | which phase is the liquid (the other is its vapour) |
| `multiphase.cavitation.saturation_pressure` | -1 (unset) | `p_sat` [Pa], required > 0 with a model |
| `multiphase.cavitation.bubble_number_density` | -1 (unset) | `n` per unit volume of liquid [1/m^3], required > 0 with a model |
| `multiphase.cavitation.nucleus_radius` | -1 (unset) | `R_0` [m], required > 0: smallest bubble radius and inception seed |
| `multiphase.cavitation.vaporisation_factor`, `condensation_factor` | 1, 1 | multipliers of the evaporation and condensation rates (>= 0) |

Mixture model. It is NOT a multi-fluid (per-phase momentum) Euler-Euler model. The phase fraction is transported with the
extra slip flux `alpha (1 - alpha) v_12` (Godunov low-order flux, central high-order flux, the existing Zalesak limiter;
the sub-step Courant number includes the slip signal speed). The momentum equation gets the drift mass flux and the drift
stress, `-div(j (x) J + T)`. The slip `v_12` is the gravity-driven single-particle speed with the mixture buoyancy
`(rho_d - rho_m) = (1 - alpha_d)(rho_d - rho_c)` and Stokes or Schiller-Naumann drag (Newton iteration). Zero slip (equal
densities) reduces to the plain VOF path bit for bit.

LIMITATIONS:

* Only gravity drives the slip (no centrifugal or inertial terms).
* The time derivative of the drift mass flux is dropped.
* No turbulent dispersion, lift, virtual mass or wall lubrication.
* No particle-size distribution.

Located errors:

* `multiphase.mixture.particle_diameter`: unset or not positive
* `physics.gravity`: zero
* `multiphase.mixture.model`: with thermal `mass_transfer` or with `cavitation`, both untested combinations

Cavitation. The model is Schnerr-Sauer with a bubble-number density:

* `alpha_v = x/(1 + x)`, `x = n (4/3) pi R^3`
* inertia-controlled growth `R' = sign(p_sat - p) sqrt(2 |p_sat - p|/(3 rho_l))`
* vapour mass source `mdot = rho_v rho_l/rho_m alpha_v (1 - alpha_v) (3/R) R'`

The source is coupled IMPLICITLY to the pressure equation. It is linearised by the chord to the saturation point, the
slope goes on the diagonal of the pressure matrix, and the linearisation is repeated until the delivered source equals the
exact one to 1e-9 of a vapour fraction per step (at most 60 repetitions per pressure correction). So the pressure in a
cavity sits at `p_sat` and the sign of the source is that of `p_sat - p` at the solved pressure.

Within 1e-3 Pa of `p_sat` the source is a straight line through zero in place of the square root. A cell whose pressure
settles there keeps a difference of up to 2.6e-7 to the square root (1e11 nuclei of 1e-5 m per m^3, steps of 1e-5 s), so
all 60 repetitions are used although nothing changes any more. In the library `VofSettings::cavitation_band_law = true`
compares with the straight line there, and `cavitation_band` sets the width (ADR 1493). The defaults are unchanged.

A collapsing cell, whose source ends at its lower bound a little above `p_sat`, can alternate between that bound and
evaporation until the 60 repetitions are used. In the library `VofSettings::cavitation_collapse_chord = true` ends this (ADR
1498). It does not make a run stable whose cavity reaches the outlet at a time step that is too large: the venturi of ADR 0056
was lost with it at 5e-5 s and finished at 2.5e-5 s.

A collapsing cell can also land beyond the pressure where that lower bound begins. The loop then ends, but the flux carries
more than the bound, and the volume balance of the step was off by up to 1.5e-3 of the inflow. In the library
`VofSettings::cavitation_flux_law = true` solves once more (ADR 1526); with it and the two switches above the worst step of the venturi of
ADR 0056 at 2.5e-5 s was 1e-11. The default is unchanged.

A cavity that reaches an open outlet takes in its own vapour when the flow turns back there, because the phase fraction of
the inflow is that of the cell behind the face. The light cells are then accelerated without limit. In the library
`VofSettings::open_inflow_alpha = Some(1.0)` lets liquid (phase 1) in instead (ADR 1525). The default is unchanged.

The phase fraction is transported in advective form, momentum in conservative form. So a condensing cell is sped up and an
evaporating one braked, by about `div(phi) dt` a step, without any force. In the library
`VofSettings::cavitation_momentum_balance = true` takes this off (ADR 1542). The default is unchanged.

Run time. For a cavitating venturi set `multiphase.pressure_amg = "off"` (`VofSettings::amg_pressure = false` in the library). The slope of the source makes the multigrid
hierarchy dense: on the wedge venturi of 6900 cells a step with a cavity took 81 to 147 s with AMG and 0.8 to 1.2 s
without it, with the same pressure to 5e-11 (ADR 1482; one cavitation number, two steps). Without the key a case file
switches AMG on above 2000 cells. A venturi case on the same mesh, read from a file, took 25 s for two steps so and
1.1 s with `"off"` (ADR 1499).

With `multiphase.pressure_amg_dominant_rows_out = true` the multigrid can stay on: it leaves the cells with the steep
source out of its coarser levels, and on the wedge venturi the step then took 0.8 to 1.1 s on the machines where it took 88
to 116 s, with the same pressure to 5e-11 (ADR 1492).

The vapour fraction never leaves `[alpha_floor, 1]`, `alpha_floor = x_0/(1 + x_0)` (every cell starts with the nuclei).
The phase fraction is transported in advective form (`alpha_t + div(alpha phi) - alpha div phi`) when cavitation is on.
The pressure is the absolute `p = p_rgh + rho g . (x - x_ref)`.

LIMITATIONS:

* isothermal (no thermal effect on `p_sat`)
* no vapour compressibility
* no non-condensable gas
* no turbulence correction of the pressure
* no surface tension in the growth law (Rayleigh without Plesset terms)
* no bubble-number transport
* the flow Courant number must stay below about 1 through a cavity collapse (the incompressible liquid slug accelerates
  to several times the inlet speed; the registered `dt` did not)

Located errors:

* `multiphase.cavitation.saturation_pressure`, `bubble_number_density`, `nucleus_radius`: unset or not positive
* `multiphase.cavitation.model`: no `pressure = "fixed"` boundary for the volume to leave through; combined with
  `mass_transfer`

## Divergence guard of the transient solvers (`solver.divergence_courant_limit`)

`solver.divergence_courant_limit` (float, >= 0, default 0) applies to `solver.algorithm = "piso"` and `"pimple"` (ADR 0067).
The solver stops a run at the first step whose velocity, predicted flux, pressure or flux is not finite, or whose Courant number is
not finite or exceeds the limit. The value 0 (unset) means the built-in limit 1e6; a positive value replaces it (`1e300` disables
the Courant criterion in practice; a non-finite state is always fatal). The run ends with the state `diverged`, exit code 6 and
a located message that names the quantity, step, outer iteration, stage and cell. A sub-iterated or strongly coupled step whose
flow is not finite ends the run in the same way; its message names the iteration of the coupling first (F-1358, ADR 1437). For finite runs below the limit the checks only
read the state, so results are bit-identical to runs without the key.

## Values that explode but stay finite (`solver.value_range_guard`)

`solver.value_range_guard` (`warn` default, `stop`, `off`) applies to the variable-density solver (`fluid.density = "ideal_gas"`),
the free-surface solver (`multiphase.enabled`) and `solver.algorithm = "compressible"` (F-1652, ADR 1733). After every iteration or
step the largest speed, temperature, density and mass error are held against 1000 times what the start, the boundary values and the
physics of the case explain: given speeds, the speed of sound, and what pressure differences, gravity and surface tension can drive.
A free-surface run is watched for speed and mass error only, a compressible run not for the mass error.

* `warn`: one `warning` event at the first step outside. If the last step is outside too, the `reason` of the `finish` event says so
  and the event has `value_range`. **State, exit code and results stay as they are**, so a script that looks only at the exit code does
  not see it.
* `stop`: the run ends at the first step outside, with state `diverged` and exit code 6 (`divergence` has `kind` `value_range`).
  Use it for automated runs. A steady run that would have come back is ended too.
* `off`: nothing is looked at.

A drive that the reference does not know, such as a strong momentum or heat source or a user function, can cause a false alarm. For
the other solvers the key has no effect; see the two guards beside this one.

## A carried quantity that grows (`solver.growth_guard`)

`solver.growth_guard` (`relax` default, `stop`, `off`) looks at every carried scalar and species and at the temperature of laminar runs
with constant density (F-1797, ADR 1853), in `simple`, `simplec`, `coupled`, `piso` and `pimple`.

It does **not** look at the temperature of a gas of variable density (`fluid.density`), of the compressible solver or of a turbulent
run; the key changes nothing there. The temperature of a turbulent run of constant density has
[a rule of its own](#temperature-in-a-run-with-k_omega_sst-f-1796-adr-1852), which ends the run and lowers nothing. Scalars and species of
such a run are looked at as everywhere.

**What can happen.** The diffusion through a face has a part along the line between the two cells and a slanted part, taken from the
iteration before. On steep cells (that line is far off the normal of the face) the slanted part is large. If the diffusivity also
jumps there, as the eddy viscosity does where a wall layer meets free tetrahedra, its error can be larger after every iteration than
before, usually with changing sign. Measured on tetrahedra at 82 degrees: a jump of 1 : 100 gives a growth of 1.22 per iteration. With
an even diffusivity it takes about 84.5 degrees. With `solver.convection = "upwind"` the slanted part is left out: nothing grows, but
the diffusion on slanted faces is then wrong.

A second cause was seen in a turbulent flow over flat tetrahedra: `solver.convection = "linear_upwind"` with its gradient from four
neighbours let a scalar grow. With `solver.linear_upwind_gradient = "point_neighbours"` it settled. Without
`solver.velocity_correction = "face_flux"` the flow of that case ran away itself. On such a mesh try these two keys first; the message
names them where SV320 applies.

**What rcfd does.** It compares the largest change of a value in an iteration with a measure: the largest change of the first 10
iterations, or the range of start and set values if that is more, and for a species at least 1. In time it is also at least what the
source adds in a step.

* `relax`: above 3 times the measure in 5 iterations in a row without getting smaller, the `relax` of this quantity is halved, not below
  0.05, and a warning says so. A settled result does not depend on it, but the way there gets long: the example at 1 : 100 needs about
  5000 iterations for a residual of 1e-10. The exception is a quantity whose level nothing fixes
  ([above](#a-steady-scalar-or-temperature-that-nothing-fixes-f-1330-adr-1401)) with a `relax` below 1. If the quantity still grows,
  above 100 times the measure in 10 iterations in a row, the run ends with state `diverged` and exit code 6. Slow growth ends it too:
  values 10 000 times the measure whose changes have still been rising over 50 iterations. Values a million times the measure that still
  change fast end it at once.
* `stop`: only the end of the run. In time there is no relaxation, so `relax` does the same as `stop` there.
* `off`: nothing is looked at.

A run whose values do not grow keeps every bit. Some cases no relaxation cures, such as a jump of 1 : 1000 in the cells above. Then make
these cells less steep, or set `solver.gradient_secondary_limiter = "barth_jespersen"`: it keeps the values bounded, but it changes the
result, also the flux through a wall, where the diffusivity jumps. In time a quantity with a negative `linear_coefficient` is not looked at,
since it may grow for a good reason.

## Divergence guard of the steady solvers (`solver.steady_divergence_guard`)

`solver.steady_divergence_guard` (`on` default, `off`, `residual_growth`) applies to `solver.algorithm = "simple"`, `"simplec"` and
`"coupled"` (ADR 0077). After every iteration the guard checks any non-finite residual, continuity, cell velocity, cell
pressure or face flux (always, also with `off`). With `on`, from the second iteration, the guard also checks:

* the continuity exceeding 1e6 times the larger of its smallest value over the previous 50 iterations and 1e-6 `U_ref`,
* the largest cell speed exceeding 1e6 `U_ref`, or
* the pressure range exceeding 1e12 `P_ref`.

With `on` it also ends a run, from the first iteration, whose velocities are so large (about 1e77 m/s) that the residual of a momentum
solve is infinite: the solve is then skipped and the flow would stand still as if it had settled (kind `non_finite`, quantity
`linear residual`, F-1489).

`U_ref` is the largest cell or boundary-face speed after the first iteration, and
`P_ref = max(U_ref^2, pressure range after the first iteration)`. A zero reference switches its criteria off.

The guard records the first trip: the kind (`non_finite`, `continuity_growth`, `velocity_runaway` or `pressure_runaway`),
the quantity, the cell and its position, the value, the limit, and the last good iteration = the one with the smallest
continuity before the trip.

The run-control driver (`rcfd run`, the `run.headless` service and MCP tool, the design loop) ends the run after that
iteration with state `diverged`, exit code 6, the located message as reason and the record in the `finish` event
(`divergence`, see `docs/run-control.md`). A simulation stepped directly (GUI, library) keeps iterating and exposes the
record (`Simulation::steady_divergence`). The checks only read the state, so results are bit-identical with `on` and
`off`.

`residual_growth` does what `on` does and also ends the run when a flow residual has been above ten times its lowest level for
50 iterations (kind `residual_growth`, ADR 1387). With `on` and `off` such a run goes on and only says so
([run control](run-control.md)).

## Pressure-lag check of PIMPLE (`solver.pressure_lag_check`)

`solver.pressure_lag_check` (`warn` default, `raise`, `off`) applies to `solver.algorithm = "piso"` and `"pimple"` (not
the fractional step; ADR 0073 B4, ADR 0077) with `solver.n_correctors = 1`, the regime of the ADR 0073
model. With more correctors no estimate is made: in two-corrector runs at large diffusion numbers, including a fluid at
rest, the estimate exceeded 1 where nothing grew (ADR 0077 amendment 3). Runs with `[dynamic_mesh]`,
`[mesh.sliding]` and `[mesh.overset]` make the check on their moving steps (ADR 1311, ADR 1316).

The check makes an estimate of the per-step amplification of the lagged pressure error (step 1; step 2 with
`bdf2` and `bdf2_bounded`, whose first step is an implicit Euler step). The estimate costs about as much as 15 steps
(measured on a 48 x 48 PISO cavity). It is made again at a later step when the lag number of some cell, `dt` times the sum of its viscous and outflow
coefficients, is at least 0.8 and has grown enough since the last estimate to carry it past 1: an eddy viscosity that grows, a flow that speeds up, cells that
get thin. A repeated estimate costs a few steps; there are at most five, and one more per 500 steps, and none after a warning (ADR 1316).

* `warn`: an amplification of at least 1 gives a `warning` event (`kind = "pressure_lag"`, `step`, `rho`, `cell`,
  `position`, and a message with the remedy `solver.n_correctors >= 2` or a smaller `solver.dt`); the solution is
  unchanged.
* `raise`: the run stops (state `diverged`, exit 6).
* `off`: no estimate.

A second corrector removes the lag of smooth pressure errors, not of short pressure waves across thin cells (ADR 0214): in thin
gaps and fine wall layers two or more correctors can still be unstable, which the consistent correctors below remove.

## Symmetry planes at any angle: `solver.oblique_symmetry` (F-1333, ADR 1406)

**What a symmetry plane leaves out.** It forbids every flow that is not symmetric, even where the duct is. In a tight square bend
(radius 1.0 duct heights, on a mesh of 20 cells over the height) the full model leaned to one side behind the bend and lost 3 to
4 percent more pressure than the half model, which came to rest as if nothing were missing
([ADR 1803](adr/1803-f1747-record-half-and-full-bend.md)). That figure belongs to this bend; other parts may differ by less. Where
such a difference matters, run the full model once.

No fluid passes a `symmetry` plane or a slip wall (`shear`, `partial_slip`, `marangoni`), whatever its angle. Earlier versions kept
to that only on faces that lie along an axis, to about 1e-6 radian: through any other face fluid left or entered, and a run could
lose flow and still converge with exit code 0, or run away (ADR 1403). `open` repeats such a result.

```toml
[solver]
oblique_symmetry = "open"     # default "closed"
```

In `piso` and `pimple` prefer [`symmetry_coupling = "implicit"`](#symmetry-planes-at-any-angle-solversymmetry_coupling-f-1249-adr-1573) where it is
available: it closes the plane and cures the lag of its force too, which `oblique_symmetry` leaves.

`closed` closes these planes at any angle, face by face, so a curved patch is closed as well. It acts in `simple`, `simplec`,
`piso`, `pimple` and the variable-density solver, with turbulence, energy and scalars. Results of planes along the axes do
not change by one bit. With `open` the warning SV308 names every plane that is open. Keep `solver.component_diagonal` at its default `"corrected"` with it: `averaged` brakes the flow along the plane by an
amount that depends on the angle.

* A mesh from a file can have open planes that look aligned: coordinates rounded to six digits tilt a face by more than the limit.
* `coupled` refuses a case with an oblique plane, with either value. A case with `multiphase.enabled` takes `symmetry` only and closes it at any angle, with either value.
* `pimple` with `alpha_u` below 1: the converged flow still depends on the angle by about 1e-5, because the flux of a relaxed
  outer iteration depends on `alpha_u`. With `alpha_u = 1` it does not.
* A thin wedge (2 degrees, tested) between two such planes runs away in `piso` with either value once `nu dt / h^2` across the
  wedge is 10 or more; at 0.1 it runs.
* The variable-density solver closes `symmetry` at any angle with either value, slip walls with `closed` only. That holds on a moving mesh too.

## Implicit periodic partner (`solver.periodic_partner`, F-1253, ADR 1318)

What a cell at a periodic seam takes from its partner across the seam, in the transient `piso`/`pimple` solver
([ADR 1318](adr/1318-f1253-registration-the-case-key-of-the-implicit-periodic-partner.md)):

| Value | Meaning |
| --- | --- |
| `"lagged"` (default) | the rotated velocity of a rotationally periodic partner, and k and omega of any periodic partner, come from the last iterate, so the seam is one outer iteration behind the internal faces. With both values that is so for the temperature and scalars, unless [`periodic_scheme = "internal"`](#scheme-on-periodic-faces-solverperiodic_scheme-f-1411-adr-1544) |
| `"implicit"` | they are unknowns of the same solve: the velocity as in ADR 0664 and, with `turbulence.model = "k_omega_sst"`, k and omega as in ADR 1302 |

The velocity of a translational partner is implicit with both values (ADR 0046). Use `"implicit"` on a sector with few outer
iterations, and for a light solved rotor on a sector pair with an implicit coupling. It also holds for a cell that is its own partner,
at the axis of a sector or in a sector of one cell around ([ADR 1557](adr/1557-f1432-registration-a-cell-that-is-its-own-rotational-partner.md)).
Without a periodic pair the key changes nothing. Scalars and the temperature keep the lagged partner. `"implicit"` is a located error with steady algorithms,
`compressible`, variable density, VOF, `time_advance = "fractional_step"` and the models `k_epsilon`, `spalart_allmaras`,
`rsm` and `plugin`. The key at its default does not enter the case hash.

## Time term on periodic faces (`solver.periodic_ddt_correction`, F-1397, ADR 1505)

A transient `piso` or `pimple` step keeps, on every internal face, the old difference between the face flux and the velocity of its two
cells (`solver.ddt_correction`). The faces of a periodic pair do not have it by default. **So the place of the seam shows in the flow**:
the same flow, started half a box further, comes out a little different. `periodic_ddt_correction = true` gives the term to the
periodic faces ([ADR 1505](adr/1505-f1397-registration-a-key-for-the-time-term-of-periodic-faces.md)).

```toml
[solver]
algorithm = "piso"
convection = "central"
time_scheme = "bdf2"
periodic_ddt_correction = true
```

* **How large it is.** The largest velocity difference between a run and the same run with the seam elsewhere, over the largest velocity:

  | Flow | without the key | with it |
  | --- | --- | --- |
  | box 32 x 32, `"upwind"` or `"central"`, Euler or `bdf2` | 0.006 to 0.04 | below 2e-14 |
  | 120 degree sector 24 x 12 against the full annulus | 1e-5 to 5e-5 | below 2e-14 |

  Without the key the part from the missing term falls with about the third power of the cell size (box, `nu` 1e-3, `bdf2`, 8, 16, 32 and
  64 cells: 0.15, 0.042, 0.0076, 0.0010) and **does not fall with the time step**. A mesh of 8 to 16 cells between the seams shows it
  most. With `bdf2`, `"central"` and one outer iteration a second part comes on top, which does fall with the step (64 cells: 0.016
  in all with 64 steps, 0.0019 with 512); the key removes both.
* **When to use it.** For a time-dependent run with periodic faces and `convection` `"upwind"`, `"central"` or `"blended"`. On a sector set
  `periodic_partner = "implicit"` too.
* **With `"linear_upwind"` (the default scheme) and `"quick"` it gains little alone.** A seam face takes the central value there, which is a
  larger difference (0.036 on the 32 x 32 box with and without the key). Set
  [`periodic_scheme = "internal"`](#scheme-on-periodic-faces-solverperiodic_scheme-f-1411-adr-1544) too.
* **What it sets.** The library's `coupled_ddt_correction`, `coupled_body_pair_mean` and `periodic_partner_extrapolated`. The first alone
  makes the seam worse when a body force acts across it.
* With `[solver.rhie_chow] step_consistent = true` the seam still shows, about forty times less than without the key.
* **Refused, at the key:** steady algorithms, `ddt_correction = false`, `time_advance = "fractional_step"`, variable density, VOF,
  `[mesh.overset]`, and **every moving mesh**: `[dynamic_mesh]` and `[mesh.sliding]` do not read it. For the side seams of a sliding sector
  use `mesh.sliding.sector_as_annulus`.
* Without a periodic pair it changes nothing. At its default it does not enter the case hash.

## Scheme on periodic faces (`solver.periodic_scheme`, F-1411, ADR 1544)

With a convection scheme that uses a gradient, such as `"linear_upwind"` (the default), a face inside the mesh takes the scheme's own
value. A face of a periodic pair takes the central value by default, and has no non-orthogonal correction, so the place of the seam
shows in the flow ([ADR 1544](adr/1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md)).

| Value | Meaning |
| --- | --- |
| `"central"` (default) | as described above |
| `"internal"` | the momentum convection, its gradients and the non-orthogonal correction of momentum and pressure are those of a face inside the mesh; so are those of the quantities below |

```toml
[solver]
algorithm = "piso"
convection = "linear_upwind"
time_scheme = "bdf2"
periodic_scheme = "internal"
periodic_ddt_correction = true
```

* **How large it is.** The largest velocity difference between a run and the same run with the seam elsewhere, over the largest velocity,
  with `"linear_upwind"` and `bdf2`:

  | Flow | `periodic_ddt_correction` alone | both keys |
  | --- | --- | --- |
  | box 32 x 32, also sheared | 0.020, 0.030 | below 1e-13 |
  | 60 degree sector 24 x 12 against the full annulus | 0.0008 | below 1e-13 |
  | quarter of a box with a square hole, against the whole box | 0.008 | below 1e-13 |

  With `periodic_scheme = "internal"` alone the box keeps 0.0036.
* **When to use it.** For a time-dependent run with periodic faces and `"linear_upwind"` or `"quick"`, together with
  [`periodic_ddt_correction = true`](#time-term-on-periodic-faces-solverperiodic_ddt_correction-f-1397-adr-1505): each removes another part
  of the seam's error, and one alone leaves the other. On a sector set `periodic_partner = "implicit"` too.
* **Limited schemes** (`tvd_*`, `high_resolution` and the like, and `linear_upwind_limiter`) limit each velocity component by itself. On a
  rotational pair the seam then stays visible unless the pitch is 90 or 180 degrees about a coordinate axis; the full annulus is not
  periodic with them either (ADR 1394).
* **Quantities the flow carries** ([ADR 1562](adr/1562-f1433-registration-the-scheme-at-periodic-faces-for-transported-scalars.md)).

  | Quantity | At periodic faces with `"internal"` |
  | --- | --- |
  | temperature, scalars, species | the scheme's own value, the gradient and the non-orthogonal part of a face inside the mesh; the partner's value is an unknown of the same solve, whatever `periodic_partner` says |
  | k and omega of `k_omega_sst` | the same scheme, gradient and non-orthogonal part where `turbulence.convection` uses a gradient (its default `"upwind"` does not and needs nothing). Set `periodic_partner = "implicit"` for the partner's new value and `turbulence.periodic_seam.diffusivity = "pair"` for one diffusivity on both sides |
  | k and epsilon of `k_epsilon`, k and omega of `k_omega_wilcox`, `nuTilda` of `spalart_allmaras`, the stresses and epsilon of `rsm`, the quantities of a plugin model | **unchanged**: the central value and the partner of the last iterate |

  With these settings a channel flow started half a box further, and a 60 degree sector against the full annulus, differ by less than 1e-11
  of each quantity's range, and by 0.001 to 0.04 with `"central"`. For k and omega take
  `turbulence.convection = "tvd_van_leer"`: with `"linear_upwind"`, which has no limiter, omega ran away beside a wall in the full annulus
  too. The warning `SV309` names the schemes without a limiter, `"quick"` among them.
* **What it sets.** The library's `coupled_non_orth` and `coupled_convection`, the option `periodic_scheme` of the k-omega SST model, and
  `coupled` of the temperature and scalar transport.
* **Refused, at the key,** where nothing reads it: steady algorithms, `time_advance = "fractional_step"`, `frozen_flow`, variable density,
  VOF, `[mesh.overset]`, `gradient_equations.momentum` or `.pressure`, `"upwind"`, `"central"` or `"blended"` with
  `non_orthogonal_correctors = 0`, **a mesh without a periodic pair**, and every moving mesh: `[dynamic_mesh]`, and `[mesh.sliding]`, where
  `mesh.sliding.sector_as_annulus` gives the same.
* At its default it does not enter the case hash.

## Consistent pressure correctors (`[solver.consistent_correctors]`, ADR 0214, ADR 0223)

The optional table `[solver.consistent_correctors]` has the key `enabled` (default `false`) and five keys that each accept one
combination, listed below (ADR 0258, ADR 1404). With `enabled = true` the transient
`piso`/`pimple` solver uses SIMPLEC-type pressure correctors (ADR 0214): every corrector takes `rAtU = V/(a_P - H1)`, `H1` the
off-diagonal magnitudes of the momentum matrix, with the compensation of the pressure that drove it, so a converged step is that of
the default correctors. They remove the instability of the default correctors across thin cells: there the first corrector
over-corrects a pressure error by about the cell diffusion number `nu dt / dx^2`, and on the collocated mesh the second does not
remove what is left for a pressure wave of a few cells (grid-scale pressure spokes at a refined wall layer, ADR 0154; divergence in
a narrow gap, ADR 0211). They also apply on periodic patches, with body forces (buoyancy, sources) and on a
dynamic mesh (ADR 0223 E2, E3). Located errors at `solver.consistent_correctors.enabled` with steady algorithms, compressible,
variable density, VOF and `time_advance = "fractional_step"`.

| Key | Default | Accepts | Not with, even when `true` |
| --- | --- | --- | --- |
| `periodic` | `true` | periodic patches | |
| `body_force` | `true` | buoyancy, a momentum UDF, sources other than porous, two-way particles | |
| `non_orthogonal` | `false` | `non_orthogonal_correctors > 0` | `gradient_equations.pressure`, periodic patches, `[dynamic_mesh]`, `[mesh.sliding]` |
| `component_diagonal` | `true` | `component_diagonal = "corrected"`, the default (ADR 1386) | |
| `face_jump` | `false` | lumped `[components]` | periodic patches, `[dynamic_mesh]`, `[mesh.sliding]` |

A case with a combination whose key is `false`, or with one of the last column, is refused with an error at that key; every such
combination is reported, and one more error at `enabled` names the keys. Without `enabled = true` the five keys do nothing. A key
at its default does not enter the case hash or the written case text, and the table absent or `enabled = false` leaves every earlier
result bit for bit.

The sentence "a converged step is that of the default correctors" holds with `alpha_u = 1` or `n_outer = 1`. With velocity
relaxation in the outer iterations (`alpha_u` is 0.9 by default, and `n_outer` above 1) the two settle on slightly different
states: by 1.8e-4 of the inlet velocity on a coarse channel of 20 x 6 cells, and by less than 1e-8 with `alpha_u = 1` (ADR 1404).
The default of `enabled` stays `false` until the maintainer decides it on the benchmark set of ADR 0223.

## Step-consistent face flux (`[solver.rhie_chow]`, ADR 0245, ADR 0352)

The optional table `[solver.rhie_chow]` has one key, `step_consistent` (default `false`). The face flux of the default transient
`piso`/`pimple` step depends on the step size wherever the momentum diagonal differs between the two cells of a face (most of all
next to walls): its steady solution changes with `dt` (by `3.7e-4` of the lid velocity in ADR 0245's lid-driven cavity between
`dt = 0.04` and `0.01`). With `step_consistent = true` the pressure term of the face flux takes the harmonic face value of
`rAU = V/a_P` and the commutator of the lagged pressure gradient (less the body force) is added on internal faces, so the converged
face flux depends on `dt` only through the time scheme and a steady solution is the same for every step size. It acts with the
consistent correctors, with body forces (buoyancy included) and on a dynamic mesh (ADR 0352); periodic faces are left as they are.
Located errors at `solver.rhie_chow.step_consistent` with steady algorithms, compressible, variable density, VOF,
`time_advance = "fractional_step"` (its face coefficient is uniform, so it would change nothing) and lumped components (face jumps).
The table absent or `step_consistent = false` leaves every earlier result bit for bit, and neither enters the case hash or the
written case text.

## A run that does not depend on the mesh numbering (`solver.independent_of_numbering`, F-1309, ADR 1409)

Two mesh files with the same points and cells, but with the nodes in another order, should give the same result. By default they may not: where cells are
tilted against a `symmetry` plane, the last bit of a rounded face normal decides whether a term is taken, and the volume swept by a moving face is cut along a
diagonal chosen by the node numbers. The differences are small, but far above rounding (`docs/dynamic-mesh.md`, ADR 1353).

```toml
[solver]
independent_of_numbering = true
```

takes the forms without that choice; two such files then agree but for rounding. The key makes the library call
`Simulation::set_independent_of_numbering` when the run is built. Default `false`: a case without the key keeps its result.

* It acts with `simple`, `simplec`, `piso`, `pimple` and `compressible`, on a fixed, adapted (`[mesh.adapt]`), sliding or dynamic mesh, and in the coarse
  pre-solve of `initial.method`. The deforming rotor walls of `[dynamic_mesh.wall_displacement]` take most of it without the key; the key adds the smoothing
  of the rotor, which matters when the rotor's cells are tilted against its end planes before it deforms.
* Located errors at the key: `algorithm = "coupled"`, variable density (`fluid.density`), VOF (`multiphase.enabled`), `[mesh.overset]` and `[cosim]`.
* Restart: a restart file has the entry `independent_of_numbering` when its run had the key on; a file without the entry, from an older version too, means off.
  A run continued from a file of the other value goes on with its own value, and the restart report has a field `independent_of_numbering` with `file` and
  `run`. The result then still depends on the numbering through the part computed without the key.

## Symmetry planes at any angle (`solver.symmetry_coupling`, F-1249, ADR 1573)

A symmetry plane or slip wall holds back the velocity normal to it. Where the plane lies along an axis this is one velocity
component, and `piso` and `pimple` treat its force implicitly. Where the plane is oblique the force couples the components,
and by default (`lagged`) the coupling part comes from the last iterate.

```toml
[solver]
algorithm = "piso"
symmetry_coupling = "implicit"
```

* **Which cases need it**: a transient run whose mesh has a symmetry plane or slip wall that is not along an axis, with few
  outer iterations. The aligned mesh gives the right answer with the default; the turned one does not.
  Measured with the default: 0.7 % of the velocity in a sliding annulus turned by 30 degrees, 2 % in a duct turned by 40
  degrees. This lag falls with the time step and is gone once the flow has settled; that the plane is not closed can still
  show then.
* `implicit` makes the whole force implicit and closes the plane, so the same case gives the same result however the mesh is
  turned. A mesh without an oblique plane keeps every bit, and so does every case without the key.
* It costs one coupled solve of the velocity components in place of three separate ones.
* Not available (located errors): `simple`, `simplec`, `coupled`, `compressible`, `fractional_step`, variable density, VOF,
  `mesh.overset`, `mesh.adapt`, `cosim`, `components`, `consistent_correctors`, `rhie_chow.step_consistent`,
  `periodic_partner = "implicit"`, and `component_diagonal` other than `corrected`.
* The warning SV316 names such a plane.

## The pressure gradient of a porous zone (`solver.porous_pressure_gradient`, F-1444, ADR 1582)

Where a porous zone (`[sources]`, `type = "porous"`) begins at a patch with a prescribed velocity, the cells beside that patch come out too slow by default, and the pressure read on the patch is too low.
The flow rate is right. Where a zone begins or ends **inside** the mesh, or two zones of different resistance meet, the cells on both sides of that edge are off as well (F-1445, ADR 1588).

```toml
[solver]
algorithm = "simple"
porous_pressure_gradient = true
```

* **How large**: about `(P/2)/(1+P)` with `P = K h / U`, the resistance `K = nu/k + C2 U/2` (1/s), the cell length `h` along the flow and the speed `U`. With `P = 25` the first cell has 54 to 57 % of the velocity. A finer mesh
  helps only once `P` is well below 1. In `cases/packed_bed` the first cell has 57 %.
* With `true` the pressure slope at the patch is that of the resistance, and the boundary pressure in reports follows it. A channel that is porous from its inlet on then has the same velocity in every cell. It works at any
  angle to the axes, with linear and quadratic resistance, and where a prescribed velocity leaves the zone. Every porous zone of a case resists alike in all directions; the thin `porous_jump` lies inside the mesh and is not concerned.
* **`simplec` beside a face of fixed pressure** needs `simplec_boundary_compensation = true` too. Without it the last cells before that face stay up to 1.5 % off; the cells at the inlet are right.
* **At an edge inside the mesh** the two cells have between 0.56 and 1.44 of the velocity with `P = 25` (`piso` up to 1.72), and the pressure drop of a zone 0.4 m long with cells of 25 mm comes out about 5 % low. With `true` a uniform flow through
  such an edge is exact: the pressure has a kink there, and both the face pressure and the flux of the pressure equation then take it into account. Where the flow also turns, as at a zone over half the width, the key brings no exact result.
* Not repaired: an edge that lies on a periodic seam, and an edge between cells that are not at right angles to it.
* The key needs `component_diagonal = "corrected"` (its default) beside symmetry planes.
* A mesh whose first cells are not at right angles to the patch keeps an error, since the pressure on the patch is read straight ahead of the cell centre.
* `false` (default) keeps every earlier result bit for bit. The warning SV314 speaks where the estimate is above 5 %.
* Not available (located errors): `coupled`, `compressible`, `fractional_step`, variable density, VOF, `mesh.overset`, `mesh.adapt`, `mesh.sliding`, `[dynamic_mesh]`, `[cosim]`, `[components]`, `[mixing_plane]`, sources other
  than `porous` and `mrf`, `pressure_interpolation = "body_force_weighted"`, `consistent_correctors` and `rhie_chow.step_consistent`.

## The floor of the linear solves as a part of the flow (`solver.flow_abs_tol`, F-1647, ADR 1728)

A linear solve ends when its residual has fallen by its relative tolerance, or is below an absolute floor. The built-in floors (1e-14 for the pressure, 1e-12 to 1e-14 for the momentum)
do not know the size of the flow: in a box of 0.1 mm at 1 mm/s they end the solves almost at once. With

```toml
[solver]
flow_abs_tol = 1e-10
```

the floors are this part of the flow through the cells (pressure), and of the momentum that it carries, computed anew before every time step or iteration. A small flow is then
solved as its large likeness is. Use it below about 1 mm or 1 mm/s, or when a run names it.

* Range 0 to 1e-4; 0 (default) leaves the built-in floors. If `solver.pressure_abs_tol` is set too, the smaller of the two holds for the pressure.
* `simple`, `simplec`, `piso`, `pimple` and the fractional step, also with variable density and VOF. Not with `coupled`, the compressible solver or `mesh.overset` (located errors).
* The floors of the energy, scalar and turbulence solves stay as they are.

## Outer iterations by a tolerance (`solver.outer_tolerance`, F-692, ADR 1388)

A `pimple` time step runs `solver.n_outer` outer iterations. With `outer_tolerance` above 0 (default `0` = off) that number is
the cap, and the step ends earlier: once the largest pressure change of an iteration is at most this fraction of a scale, one last
iteration is run. The scale is the largest first-iteration pressure change of the last `outer_scale_window` steps, the present one
included (default `18`; `1` = the change of the step itself). In a periodic flow a step's own change vanishes twice a period, and a
window of 1 then runs to the cap there; 18 suits 100 steps a period (ADR 0617).

```toml
[solver]
algorithm = "pimple"
time_scheme = "bdf2"
n_outer = 50             # the cap; must be above 1
outer_tolerance = 1e-3

[solver.rhie_chow]
step_consistent = true
```

**Second order in time.** One outer iteration leaves the coupling of pressure and velocity unconverged in the step, and `bdf2` then
need not show its order. Measured on the Taylor-Green vortex with `step_consistent = true` (16 and 32 cells across, to `t = 1`,
steps 0.1, 0.05, 0.025 and 0.0125, linear solves to `1e-12`; the order from the last three steps, the relative velocity difference
between the last two):

| Setting | Order, 16 | Order, 32 | Difference, 16 | Difference, 32 | Outer iterations per step (mean over a run) |
| --- | --- | --- | --- | --- | --- |
| `n_outer = 1` | 1.08 | 2.56 | 1.02e-4 | 8.10e-5 | 1 |
| `n_outer = 2` | 2.05 | 2.21 | 1.75e-5 | 1.39e-5 | 2 |
| `outer_tolerance = 1e-2` | 2.02 | 2.01 | 1.73e-5 | 1.31e-5 | 2.6 to 3.6 |
| `outer_tolerance = 1e-3` | 2.02 | 2.01 | 1.73e-5 | 1.31e-5 | 3.2 to 3.8 |
| `outer_tolerance = 1e-4` | 2.02 | 2.01 | 1.73e-5 | 1.31e-5 | 4.1 to 4.6 |
| `outer_tolerance = 1e-6` | 2.02 | 2.01 | 1.73e-5 | 1.31e-5 | 4.9 to 6.1 |
| `outer_tolerance = 1e-8` | 2.02 | 2.01 | 1.73e-5 | 1.31e-5 | 6.0 to 7.5 |

So second order costs about three to four outer iterations a step here, each with its own momentum and pressure solves, and a tighter
tolerance than `1e-3` buys nothing on this flow. The 2.56 of one iteration on 32 cells is not a better scheme: the difference is six
times larger, and with the exact start pressure, which a case cannot give, the order is 1.80. Without `step_consistent` the order is
1.02 on 16 cells however far the iterations are converged. This is one smooth, periodic flow on uniform meshes; in the pulsating
channel of ADR 0451 a tolerance of `1e-8` took 6 to 9 iterations a step on average, 12 at most.

Every `iteration` event of the status stream then has `outer_iterations` and `outer_cap`, and `finish` a summary
([run-control.md](run-control.md)). A step that ends at the cap has not met the tolerance; `finish` counts them as `at_cap`. The
window goes into a checkpoint, so a restart continues bit for bit.

Located errors at the key: another algorithm than `pimple`, `n_outer = 1`, variable density, VOF, `mesh.overset`, a window other than
18 without a tolerance, and a window above 1 with a rotation of `coupling.scheme = "implicit"` (set `outer_scale_window = 1`). At
their defaults the keys enter neither the case hash nor the written case text, and earlier results stay bit for bit.

## BDF2 with central convection (`solver.central_implicit`, F-1380, ADR 1471)

`convection = "central"` and `"blended"` solve the upwind part of the convection in the matrix and add the rest from known
velocities. With `time_scheme = "bdf2"` the first outer iteration takes these from the last two steps, extrapolated. That keeps
second order in time, but without enough viscosity it **grows, at every Courant number**, the slower the smaller the step. More
pressure correctors do not help. With one iteration and no viscosity a disturbance grows by up to 2 % a step at a Courant number of
0.3 and by 15 % at 1.

It does not grow while the cell Peclet number `U dx / nu` stays below this, for a uniform flow on a uniform mesh (`nu` with the eddy
viscosity):

| `n_outer` | Courant 0.1 | 0.2 | 0.3 | 0.5 | 1 | 2 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 210 | 56 | 28 | 13 | 6.9 | 5.1 |
| 2 | 3800 | 580 | 210 | 67 | 22 | 12 |
| 3 | 100000 | 6800 | 1600 | 330 | 62 | 23 |

Three ways out:

* `central_implicit = true` puts the central part into the matrix too. In the same flow it never grows, and second order is kept.
* `algorithm = "pimple"` with `n_outer = 3`, `alpha_u = 1` and `alpha_p = 1`, as far as the table reaches. It costs about three times
  the time.
* `convection = "linear_upwind"` or `"quick"` with `n_outer = 2`. These add numerical damping, which a large-eddy simulation may
  not want.

```toml
[solver]
algorithm = "piso"
convection = "central"
time_scheme = "bdf2"
central_implicit = true
```

**What the key costs.** Nothing in the scheme damps any more, so what grows for another reason, such as an unresolved shear layer,
is not hidden. The momentum diagonal is smaller, so the pressure lags more and a large step needs more: with two correctors, one
outer iteration and Euler a flow between cylinders grew at a Courant number of 7, where the default held to 21. Stay below about 3,
or use 3 outer iterations. On periodic boxes the order in time falls: on 32 cells the last measured order was
1.4 to 1.8 instead of 1.7 to 2.0.

**Why, and what helps** (F-1391, ADR 1497). The faces of a periodic pair lack a term that every internal face has: the old difference
between its flux and the velocity on both sides, which the Rhie-Chow flux carries on. So the seam can be seen in the flow, also
without this key, and a smaller time step does not remove it: on that box with a largest speed of 1.5 the velocity differed by up to
0.03 with the key and 0.01 without it from the same flow started half a box further. The library setting
`PimpleSettings::coupled_ddt_correction` gives the pair the term. With it the order is 1.99 to 2.01 and the seam cannot be seen (2e-14). The case
key is [`solver.periodic_ddt_correction`](#time-term-on-periodic-faces-solverperiodic_ddt_correction-f-1397-adr-1505).

**Which runs of this repository are concerned** (2026-12-24):

| Run | Settings | Grows? |
| --- | --- | --- |
| Channel LES, library test `f207_channel_les.rs` (ADR 1183, 1184) | BDF2, central, one iteration, Courant 0.6 to 1.2 | **Yes.** It stopped as diverged at step 231 on its own mesh of 128 x 64 x 32 cells and at step 299 on two coarser ones; with the key all three ran the 400 steps of the trial. Whether the profile is then right was not looked at. The long run H1 of ADR 1183 was never made |
| Decaying turbulence, library test `f207_decaying_hit.rs` (ADR 1182) | BDF2, central, one iteration, Courant 0.29 | Not visibly. With the subgrid model, three iterations or Euler change the energy at the recorded station by 0.2 points; the miss recorded there has another cause |
| Order case of the sliding mesh (ADR 1286, 1455) with `nu = 1e-5` | BDF2, central | **Yes** (ADR 1455); not at the viscosity of ADR 1286 |
| Cylinder of ADR 0763, NACA 0012 at 15 and 17 degrees | BDF2, `linear_upwind`; one and three iterations | Not expected, by calculation only: `linear_upwind` grows with one iteration from a Courant number of about 1 on, above a cell Peclet number of 24, and not with two or more. The cylinder reaches 1.1 |
| Sliding and rotor cases (`c11_sliding_annulus.toml` and the rotor rules) | Euler | No |
| The computer fan of [fan-flow.md](fan-flow.md) and the noise estimates of [acoustics.md](acoustics.md) | steady, `tvd_minmod`; no transient fan flow is shipped | No. A transient one with BDF2 and `central` or `blended` would need one of the three ways out |

The TVD schemes are treated the same way in time; their limiter bounds the growth, and they were not measured.

Located errors at the key: an algorithm other than `piso` and `pimple`, a convection other than `central` and `blended`, variable
density, VOF and `mesh.overset`. At its default the key enters neither the case hash nor the written case text.

## Co-simulation fluid participant (`[cosim]`, F-444, ADR 0380)

The optional table `[cosim]` makes the case the fluid participant of a co-simulation with a structural solver
([cosimulation-protocol.md](cosimulation-protocol.md)): `rcfd serve --cosim <case>` hosts it under protocol `rcfd-cosim/1`
and a coupler drives it; `rcfd run` refuses the case. Keys: `patch` (the moving wall patch, required), `participant` (the
name it is hosted under, default `"fluid"`), `fixed_patches` (patches whose points the smoothing keeps in place; every other
patch except the moving one slides), `smoothing_method` (`laplacian`, `inverse_distance` or `inverse_volume`, as
`dynamic_mesh.smoothing.method`, or `channel`, below), `smoothing_exponent` (default 1), `smoothing_tolerance` (relative, default `1e-12`; absolute
floor `1e-16`, at most 5000 iterations) and `initial_displacement` (three numbers per point of the patch, in ascending mesh
point index, the order of `cosim.describe`, in m; empty = 0: the flow starts at rest on the mesh moved by it). The case must be
an incompressible `piso` or `pimple` case with nothing else to advance: located errors at `cosim.patch`, `cosim.fixed_patches`,
`cosim.initial_displacement`, `solver.algorithm`, `solver.corrector_control` (adaptive), `dynamic_mesh.enabled` and
`mesh.adapt`, and an error at `cosim` naming any other model the simulation would advance (turbulence, energy, scalars, sources,
time-step control and so on). The coupler gives the step; `solver.dt` and `solver.end_time` are not used. The table absent
leaves every earlier result bit for bit, and it enters neither the case hash nor the written case text.

`smoothing_method = "channel"` (F-404, ADR 0307) solves no equation: it is for a straight channel whose end face is the moving
wall. Every point moves along the axis by the wall's displacement times its distance from the far end over the length, so a
graded mesh keeps its proportions. The axis is the coordinate axis of the patch's normal; the wall's displacement across it is
not followed by the mesh. `fixed_patches` is refused with it, `smoothing_exponent` and `smoothing_tolerance` are not used.

## A flow case coupled with a solid case (`[solid]`, F-404, ADR 0307)

The optional table `[solid]` names the solid a flow case is coupled with. `[cosim]` of the same case names the moving wall
patch and its mesh motion, so `[solid]` needs it.

    [cosim]
    patch = "piston"

    [solid]
    case = "bar.toml"
    surface_set = "tip"

| Key | Default | Meaning |
|---|---|---|
| `case` | required | the solid case file, relative to this case; it needs a `[transient]` table |
| `surface_set` | required | the surface set of the solid that lies on the patch |
| `start` | `"file"` | `file`: the solid starts as `[transient]` says; `release`: at rest in the static solution of its loads, which fall linearly to zero over the first step |
| `mapping` | `"projection"` | `projection`, `bilinear_projection` or `radial_basis` ([cosimulation-protocol.md](cosimulation-protocol.md)) |
| `support_radius` | 0 | the radius of `radial_basis`, m; needed for it, refused without it |
| `max_distance` | 1e-6 | the largest distance of a wall point from the surface set, m |
| `update` | `"aitken"` | `aitken` or `least_squares` |
| `relaxation` | 0.5 | the first relaxation factor |
| `tolerance` | 1e-6 | the change of the interface force over its size at which a step is converged |
| `max_iterations` | 20 | a step that does not converge in them stops the run |
| `force_scale` | 0 | the least size of the interface force in that test, N |

The case is run by the library entry `rcfd_api::solid_coupled::run_coupled_file`; `rcfd run` and `rcfd serve --cosim` refuse it
at `solid`. The steps and the time step are those of the solid case's `[transient]`; `solver.dt` must be the same and
`solver.end_time` is not used. Located errors, with the line: `cosim.patch`, `solid.surface_set`, `solid.case` (the file is
missing or wrong, has no `[transient]`, or has a `[transient.speed_history]`), `solver.dt`, `solid.start`,
`solid.support_radius` and `cosim.initial_displacement`, which the solid gives here. The output files named in the solid case
are not written. The table absent leaves every earlier result bit for bit. In the feature registry the table
is a part of the feature `cosim`: `set_feature` with `cosim` takes `solid.*`, and switching `cosim` off removes both tables.

## Least-squares velocity gradient on periodic faces (`solver.periodic_gradient`)

`solver.periodic_gradient` (`face_value` default, `partner_cell`) applies to the steady `simple`/`simplec` momentum
gradient (used by gradient-based convection schemes and non-orthogonal correctors; ADR 0077 F-H0).

* `face_value` takes the interpolated face value at the face centre. Where the cells on the two sides of a periodic seam
  are not aligned (a skewed blade-passage sector), the gradient of a seam cell is then wrong by O(1) of the gradient even
  for a linear field (0.17 of it on the FAN-01 sector mesh).
* `partner_cell` uses the partner cell mapped into the owner's frame and is exact for linear fields.

Opt-in; not used by the transient kernel, scalars or turbulence equations.

### Momentum convection on high-aspect, strongly non-orthogonal wall cells (ADR 0077 part B)

With the steady solvers, `linear_upwind` and `tvd_van_leer` diverged from the first iterations on the FAN-01 H-slit
sector mesh (13 332 cells, wall cells of aspect ratio up to 944 with face non-orthogonality up to 79 degrees), laminar and
with SST; `upwind` and `tvd_minmod` were stable. The divergence starts in the wall cells with the largest aspect ratio
times the tangent of their non-orthogonality: the unlimited extrapolation `grad(u) . (x_f - x_U)` over the long side of
such a cell turns the near-wall velocity jump into face values tens of times the largest boundary speed. Use `upwind` or
`tvd_minmod` on such meshes, or `linear_upwind` with `solver.linear_upwind_limiter = "barth_jespersen"` (below; ADR 0081).

The same mechanism stops the NACA 0012 O-grid (256 x 128, first cell 1.6e-5 chord, y+ about 2) at 6 degrees in 15
iterations (SA; 16 with SST), at the trailing-edge tip cells 0 and 255 (aspect times tan of the non-orthogonality about
21 000). It needs the angle of attack, since the same mesh at 0 degrees runs clean (ADR 0171). Neither the
pressure-velocity coupling (`face_flux`, `alpha_p`, `simple`) nor the relaxation factors nor the turbulence model changes
it. `barth_jespersen` removes it in every run tried (300 iterations at 0, 6 and 16 degrees, SA and SST, two wall spacings;
8000 iterations at 0 and 6 degrees). The limiter costs about 3 % of `cd_eff` at 0 degrees, all of it in the pressure drag
(ADR 0171 LL4).

## Two walls equally near a cell (`turbulence.corner_wall`, F-1754, ADR 1810)

In the corner of a duct or a box a cell touches two walls, and the law of the wall is taken at the nearer one. When the cells there are
square, both are equally near.

- `first` (default): a plain comparison decides, that is the last digit of the two distances, or in an exact tie the order of the
  boundaries in the case. Shifting the mesh can change the result.
- `faster`: two distances that agree to 1e-6 count as equal, and the cell takes the wall along which it moves faster, relative to that
  wall. The result no longer depends on rounding, on the numbering or on the unit of length.

It acts in `k_epsilon`, `k_omega_sst` and `spalart_allmaras`, and in `smagorinsky` and `mixing_length` with
`wall_damping = "van_driest"`, there in every cell halfway between two walls. Other models refuse it. On a box of 32 x 32 cells the choice
changed the friction of a whole wall by half a per cent with `k_omega_sst` and by less than 1e-4 with the others; single faces near a
corner can change more. Nothing changes where no cell has two equally near walls. See
[ADR 1810](adr/1810-f1754-registration-two-walls-equally-near-a-cell.md).

## Limited linear-upwind extrapolation (`solver.linear_upwind_limiter`)

`solver.linear_upwind_limiter` (`none` default, `barth_jespersen`) applies to `solver.convection = "linear_upwind"` with
`solver.algorithm = "simple"` or `"simplec"` (ADR 0081 part L) and with `"piso"` or `"pimple"`, the moving-mesh step of
`dynamic_mesh` included (ADR 0183 P-A), with constant density, and to a gas of variable density, steady, in time and on a moving mesh
([ADR 1730](adr/1730-f1649-registration-a-limiter-for-linear-upwind-in-the-variable-density-solver.md)). With any other algorithm or scheme, and with
`solver.time_advance = "fractional_step"`, a value other than `none` is a located error. The limiter is opt-in because it
moves every `linear_upwind` result.

`barth_jespersen` multiplies the least-squares gradient of each velocity component by its Barth-Jespersen factor before
the face extrapolation `u_U + grad(u)_U . (x_f - x_U)`, so the face value stays within the range of the upwind cell's own
and neighbour values (boundary values included). The explicit non-orthogonal correction of the momentum Laplacian keeps
the unlimited gradient. At constant density the temperature of a run with `k_omega_sst` takes the limiter too (ADR 1852). The temperature of a laminar run,
scalars and species do not, unless [their own keys](#a-limiter-for-what-the-flow-carries-f-1824-adr-1880) say so; the turbulence quantities never do.

With variable density the limiter acts on momentum, on the energy equation and on the density at the faces. Its range
takes in every cell that shares a point with the cell, not only those across a face, so that a smooth flow on triangles and
tetrahedra is not cut. There it costs nothing against the unlimited scheme (1.00 of its error in the speed, 1.10 in the temperature),
while `"tvd_minmod"` is close to first order (0.9 and 0.7 of the error of `"upwind"`). The speed itself is of first order on triangles with every scheme. It is needed on
very flat cells: there the unlimited scheme can end a run as diverged, with a mesh at rest too. The warning SV323 names such a mesh.
It does not remove every overshoot: a step of the temperature on triangles goes 14 percent of the jump too far (45 without it, none
with `"upwind"`). A steady run can stop falling at a residual near 1e-3.

Measured (ADR 0081):

* Stable on the FAN-01 sector mesh, laminar and with SST, where the unlimited scheme diverges at iteration 7.
* The converging cases checked (a lid cavity, the MRF Taylor-Couette annulus across a non-conformal interface, the shipped
  fan sector) converge or stay stable as without it.
* With the limiter forced on in all 542 steady `linear_upwind` runs of the test suite, no run tripped the divergence guard
  that does not trip without it.
* Second order is kept on the Kovasznay flow (L2 order 2.17 on the finest pair, error within 1 % of the unlimited scheme).

Not checked: smooth flows with interior extrema of a velocity component, where the limiter clips.

## A limiter for what the flow carries (F-1824, ADR 1880)

`solver.linear_upwind_limiter` turns the limiter of the flow. What the flow carries has three keys of its own, for a flow of constant density
with `solver.convection = "linear_upwind"`: `solver.linear_upwind_limiter_temperature`, `solver.linear_upwind_limiter_scalars` and
`solver.linear_upwind_limiter_species`.

| Value | Meaning |
|---|---|
| `auto` (default) | the temperature of a turbulent run as the flow; the temperature of a laminar run, scalars and species none |
| `as_flow` | the value of `solver.linear_upwind_limiter` |
| `none` | no limiter |
| `barth_jespersen` | this limiter, whatever the flow has |

To see what the limiter costs the heat, run the case twice, once with `none` for the temperature. The flow is the same to the last bit, since
without buoyancy the temperature does not act on it.

* **`none` can overshoot**: the values can go outside the range of the boundary values. A run does not warn of that. Compare the smallest and
  largest value in the result with the boundary values.
* **The limiter is no promise either.** It bounds what convection takes to a face, not the slanted part of the diffusion. On 4374 tetrahedra of
  82 degrees with boundary values 0 and 1 the largest temperature was 1.076 with it and 1.036 without.
* **`as_flow` can make a scalar worse.** In that flow (k-omega SST over a floor, the limiter of the flow on, `linear_upwind_gradient =
  "point_neighbours"`, settled) a scalar reached 1.031 with `auto` and 1.076 with `as_flow`. Its lowest value rose from 0.784 to 0.812. So `auto`
  stays nearer to the range there. Use `as_flow` to treat all quantities alike, not to keep a range.
* **To keep a range on flat tetrahedra, try `solver.gradient_secondary_limiter = "barth_jespersen"`**, which limits the slanted part of the diffusion:
  in that flow the largest value fell to 1.002 (1.0001 with `as_flow` too) and the heat of the floor came nearer to that of fine bricks, from 15 to
  18 % too low to 4 to 5 %. That is one flow on one mesh.
* Without it a temperature and a scalar with equal numbers and boundaries agree. With `auto` in a turbulent run with the limiter on they do
  not: there they differed by up to 0.12 of the range. The warning SV334 names such a case.

A value other than `auto` is an error without the quantity, without `linear_upwind`, and with variable density, VOF or the compressible
solver. A limiter is also an error with `solver.periodic_scheme = "internal"` and with solids. See
[ADR 1880](adr/1880-f1824-registration-a-limiter-for-what-the-flow-carries.md).

## Value at symmetry planes (`solver.symmetry_face_value`, F-1762, ADR 1818)

A symmetry plane has no value of its own: the solver takes it from the cell.

- `cell` (default): the value of the cell. It holds straight in front of the cell centre. On tetrahedra the centre of the face lies
  aside of that point, so where the speed changes along the plane the face is wrong, and small flows across it follow.
- `face_centre`: the value at the centre of the face, with the gradient of the cell along the plane. It acts on the velocity, k, omega,
  epsilon, nu tilde, temperature and transported scalars. The pressure keeps the value of the cell.

Nothing changes on bricks. Where thin or uneven cells would carry the value too far, the face differs from its cell by no more than a
neighbour of the cell does; the note SV331 says at how many faces this is so.

What was shown with this key alone: in a laminar channel of free tetrahedra half and whole model agree to 0.02 percent instead of 0.2.
In the turbulent channel of [ADR 1818](adr/1818-f1762-registration-the-velocity-of-a-symmetry-plane-at-the-centre-of-its-face.md) there
was no clear gain, and it was not tried on a large mesh with thin layers.

The key is for the steady solver of constant density (`simple`, `simplec`), with or without turbulence, temperature and scalars. It is an
error with `coupled`, `piso`, `pimple`, `compressible`, variable density, VOF, `mesh.overset`, `mesh.adapt`, `mesh.sliding`, solids, the
Reynolds stress model and plugin models, because it was not tried there. Slip walls (`shear`, `partial_slip`, `marangoni`) and outlets
keep the value of the cell.

## Neighbours of the linear-upwind gradient (`solver.linear_upwind_gradient`, F-1570, ADR 1670)

`linear_upwind` carries a cell value to the face with the gradient of the cell, fitted to neighbouring cells.

- `face_neighbours` (default): the cells across the faces. A tetrahedron has only four, and on such meshes the scheme can make
  waves grow: a steady run can run away, or stand near 1e-3 with `linear_upwind_limiter = "barth_jespersen"`.
- `point_neighbours`: every cell that shares a point with the cell. In the study of
  [ADR 1670](adr/1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md) (laminar flow past two bodies, no
  limiter) the runs then settled in about 155 iterations. That is no promise for other flows: with a limiter, a turbulence model or
  steep faces the residuals can still stop above the tolerance, or the run can still diverge. With
  `solver.linear_upwind_limiter = "barth_jespersen"` the residuals can still stop near 1e-4; `"none"` lets them fall further, but
  the speed can overshoot at corners, so check its largest value.
  At a periodic pair the cells that it touches across the pair count at the place of their images, and a velocity from across a
  rotational pair is turned with it ([ADR 1833](adr/1833-f1777-registration-the-point-neighbours-across-a-periodic-side.md)).
  `solver.periodic_gradient` does not act on this fit.

It acts on the convection of the momentum and of each quantity whose own scheme is `linear_upwind`; `turbulence.convection` is
`upwind` by default and then stays as it is. The diffusion, the pressure gradient, the sources of the turbulence model and the
neighbour values that bound the limiter do not change. Every algorithm but `compressible` takes it, on a moving mesh too, where
the fit follows the cells. It is refused with variable density, `multiphase`, `mesh.overset`, `solids`,
`periodic_scheme = "internal"` and `mesh.sliding.sector_as_annulus`.

The set-up rule SV320 names this key before a run with `convection = "linear_upwind"` when at least half of the cells are
tetrahedra.

## Gradient options of the energy and scalar diffusion term (`solver.gradient_*`)

The diffusion term `-div(gamma grad phi)` has an explicit non-orthogonal (secondary-gradient) part on skewed cells, built from
the interpolated cell gradient. Four keys change how that part is formed (ADR 0016 D2, wired by ADR 0190):

| Key | Values | Effect |
|---|---|---|
| `solver.gradient_face_correction` | `false` (default), `true` | replaces the component of the interpolated face gradient along the cell-centre line by the compact difference `(phi_N - phi_P)/abs(d)` |
| `solver.gradient_secondary_limiter` | `none` (default), `barth_jespersen`, `venkatakrishnan` | limits the cell gradients that enter the secondary part; the convection term is not limited |
| `solver.gradient_limiter_k` | float at least 0, default `5.0` | the constant K of `venkatakrishnan`, `eps^2 = (K V^(1/3))^3` per cell |
| `solver.gradient_boundary` | `owner` (default), `corrected`, `dropped` | on fixed-value boundary faces: the owner-cell gradient, that gradient with its component along the cell-to-face vector replaced by `(phi_b - phi_P)/abs(d)`, or no secondary part |

They act on the energy equation of the incompressible constant-density solvers (steady `simple`/`simplec`, `coupled`, `piso`,
`pimple`, prescribed flow, Rosseland and P1 radiation, conjugate solids) and on the transported scalars and species, and on the
equations `[solver.gradient_equations]` selects (next subsection). They do not act on the energy of the variable-density,
compressible and VOF solvers, or on the enthalpy-method phase change. `solver.periodic_gradient` is unrelated (the momentum
gradient on periodic faces).

Located errors without `[solver.gradient_equations]` (at the first key that is not at its default):

* `solver.convection` = `upwind`, `central` or `blended`: these schemes compute no cell gradient, so the diffusion term has no
  secondary part for the options to act on.
* No equation of the case takes the options: no such energy equation and no scalar or species swept on a solved flow (with
  `solver.frozen_flow` only the energy equation is solved).
* `gradient_limiter_k` other than 5 without `gradient_secondary_limiter = "venkatakrishnan"`.

What is known about them (ADR 0016): on the manufactured problem the options keep second order on skewed, warped and stretched
meshes and cost at most 4.6 % of the error on near-orthogonal meshes, but they do not reduce the error; the face correction
raised it 2.1 times on an affine skewed mesh. No benefit is claimed. Through the tree a run equals the library run with the same
options (ADR 0190).

The `heat_flow` report of a conjugate case (solid zones) forms its face flows with the same options as the solver (F-289,
ADR 0202), so on skewed cells it is the flux the matrix solved: on a skewed conjugate case with a heat source the reports
balance the source to the solver's residual for every option set. The `heat_flow` report of a case without solid zones takes
the wall gradient of the boundary condition only and has no secondary part, with or without the options (ADR 0202 Q1). With
all four keys at their defaults every result is unchanged bit for bit, and the settings hash leaves them out; written case
files list them.

### Further equations (`[solver.gradient_equations]`)

The optional table adds equations that take the same options (ADR 0204). Each selector is a boolean, default `false`:

| Key | The options also act on |
|---|---|
| `solver.gradient_equations.momentum` | the momentum Laplacian of the steady `simple`/`simplec` and the transient `piso`/`pimple` kernels (constant density, the moving-mesh step included; not `time_advance = "fractional_step"`), where the kernel computes the velocity gradient: a gradient-based `solver.convection` or `non_orthogonal_correctors > 0` |
| `solver.gradient_equations.pressure` | the pressure equation of the same kernels, its flux correction (the internal faces and the non-orthogonal part of the fixed-pressure faces, ADR 0221) and the SIMPLEC non-orthogonal compensation; only with `non_orthogonal_correctors > 0` |
| `solver.gradient_equations.turbulence` | the transport equations of `k_epsilon` (k, epsilon), `k_omega_sst` (k, omega) and `spalart_allmaras` (nuTilda), with a gradient-based `turbulence.convection` |
| `solver.gradient_equations.electric_potential` | the potential of `electric.enabled` (its sweep always computes the gradient, whatever `solver.convection`), and with it the boundary current density and the Joule heat, which then use the currents of the solved operator (ADR 0221) |

```text
[solver]
gradient_face_correction = true
non_orthogonal_correctors = 1

[solver.gradient_equations]
momentum = true
pressure = true
```

The energy and scalar terms keep taking the options whenever they have a gradient; a selector cannot take them away from those.
With a selector, the two errors above (no cell gradient, no equation) are replaced by these, each at the selector:

* a selector while `gradient_face_correction`, `gradient_secondary_limiter` and `gradient_boundary` all hold their defaults;
* the equation is not solved with the options: momentum or pressure without the steady or transient constant-density kernel, with
  prescribed flow or with the fractional step; turbulence without a model, with prescribed flow, or with a model whose transport
  does not take them (`rsm`, `smagorinsky`, `wale`, `mixing_length`, plugins); the electric potential without `electric.enabled`;
* no explicit non-orthogonal flux: momentum with `upwind`, `central` or `blended` and no non-orthogonal corrector; pressure
  without a non-orthogonal corrector; turbulence with `turbulence.convection` = `upwind` (its default), `central` or `blended`;
* `pressure` with `solver.pressure_interpolation = "body_force_weighted"`.

With `pressure`, the flux correction also takes the non-orthogonal part that the pressure equation has on a fixed-pressure face
(owner gradient, `corrected`, or none with `dropped`), so that the corrected flux carries the equation's face flux on every face.
Without the selector it does not: on a skewed fixed-pressure outlet with correctors the default flux correction leaves a continuity
error in the outlet cells that does not converge away (on a 30-degree wedge channel, SIMPLE with one corrector, 2.0e-3 of the inflow
in the domain mass balance and 6.8e-4 in one outlet cell; ADR 0221 M). With `electric_potential`, the Joule heat of a cell is half the
power `F_f (phi_o - phi_n)` of each of its internal faces plus `F_b (phi_P - phi_b)` of its boundary faces, `F` the solved currents,
so the total equals the electric power the boundaries deliver up to the solver's residual; without the selector the Joule heat keeps
the orthogonal face power `sigma_f lap_f (phi_o - phi_n)^2`, which on a skewed mesh does not add up to the power (ADR 0221 Q1). A
cell's Joule heat under the options can be negative on a strongly skewed mesh (the face power is not a square).

What stays as it was with the selectors: the PISO/PIMPLE pressure-lag estimate and the SV301 trial, the potential and the current of
a Lorentz source, the SIMPLEC boundary compensation (orthogonal part only), the coupled solver, the fractional step, variable density,
VOF and compressible. Through the tree a run equals the library run with the same options
(ADR 0204); no accuracy benefit is claimed. Absent, or with every selector `false`, the table changes no bit and no settings hash,
and written case files leave it out.

## Pressure interpolation of the steady kernel (`solver.pressure_interpolation`)

The steady `simple` / `simplec` kernel sums face pressures into Green-Gauss cell gradients: the gradient in the momentum source
and the one that corrects the cell velocity after the pressure solve. `solver.pressure_interpolation` chooses those face pressures
(ADR 0193):

| Value | Face pressure |
|---|---|
| `linear` (default) | the linear interpolation of the two cell pressures, which sits where the line between the cell centres meets the face; boundary faces take the pressure condition (zero gradient, or the body force at walls) |
| `skew_corrected` | that value moved to the face centre with the interpolated cell gradient; nothing changes where the two points coincide (orthogonal meshes and affine images of uniform grids) |
| `body_force_weighted` | the same interpolation applied to the pressure minus a local potential of the body force (trapezoid line integrals of the cell accelerations); also at walls, in the least-squares gradients of the non-orthogonal correction and in the body-force part of the face flux |

With `body_force_weighted`, a fluid at rest under a linear conservative body force (a Boussinesq fluid with a linear temperature
profile along gravity) is an exact fixed point of the kernel on meshes of parallelepipeds. With `linear` such a fluid gets a
spurious flow on skewed meshes, because the wall pressure is extrapolated along the wall normal only. When the body force is not
balanced by the pressure, `body_force_weighted` is less accurate near walls than `linear`.

Measured (ADR 0193):

* Stratified fluid at rest on a 38-degree skewed mesh: `body_force_weighted` cut the largest spurious speed from 1.6e-2 to
  3.7e-12 (SIMPLEC with `velocity_correction = "face_flux"`) and from 4.6e-3 to 1.0e-11 (SIMPLE with one non-orthogonal
  corrector), against a buoyancy velocity scale of 100.
* Manufactured flow with a source the pressure does not balance: every variant kept second order in velocity on the skewed and
  stretched meshes, but `body_force_weighted` raised the velocity error by up to 34 percent and the pressure error up to 4.4 times.
  `skew_corrected` changed the velocity error by at most 0.5 percent and the pressure error by at most 3 percent.
* On a strongly warped mesh (about 64 degrees non-orthogonality) the steady kernel diverged from 32 cells per side with every
  variant.

Located errors at `solver.pressure_interpolation`:

* any value other than `linear` without the steady incompressible constant-density kernel: `coupled`, `piso`, `pimple`,
  `compressible`, variable density, VOF or `solver.frozen_flow = true`;
* `body_force_weighted` without a body force: none of `physics.body_force`, Boussinesq buoyancy with gravity, a momentum UDF, a
  source other than `porous`, `solver.bulk_velocity` or two-way particles;
* `body_force_weighted` with a `rotating_frame`, `acceleration`, `actuator_disk` or `lorentz` source, whose wall pressure the
  kernel sets by its own construction (ADR 0071).

With `linear` every result is unchanged bit for bit, and the settings hash leaves the key out; written case files list it.

## Design-loop files (not part of the case schema)

Operating maps (`rcfd map`), design studies and the `design_*` tools do not add a section to the case: a map or a study is a driver
that overrides settings of a base case (`rcfd map <case> --axis path=v1,v2,...`; `study.json` next to `evaluations.jsonl` in a study
directory). Their formats are described in `docs/design-loop.md`. The existing `study` section (ADR 0034) is unchanged.

## Labels, help and the advanced flag (`rcfd schema --ui`)

`rcfd schema --ui`, and `settings.schema {ui: true}` on a service started with `rcfd serve --ui`, add labels and help to
the schema (ADR 0730). They come from `crates/rcfd-api/src/schema_ui.toml`, one entry per dotted path. A node may carry a
short label, one line of help, a display unit, the heading of this page that explains it, and an advanced flag: an
advanced key sits one step away in the Studio, behind "Show all". A usual range is given only with its published source,
as advice; the allowed range is still the key's `minimum` and `maximum`. Where no help is written, the help is the first
sentence of the docs heading, else of the key's description. Validation, parsing, unit conversion and the case hash never
read these keys, and without `--ui` the schema is unchanged.

## Where to go next

- [Run control](run-control.md): launching a case, exit codes, checkpoints, chains and output.
- [Service protocol](service-protocol.md): reading and changing these settings in a live session.
- [User-function ABI](udf-abi.md): the module contract behind the user-function keys.
- [Parametric studies](studies.md): running the study section.
