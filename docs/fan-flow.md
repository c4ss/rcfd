# Fan flow: the outlet, the monitors and which numbers to use

This page is for you if you run the flow through one blade passage of a fan. It says which outlet to set when the flow leaves
with swirl, how to see from the monitors that a run cycles because of its outlet, and which results are not yet good enough to
design from.

> **Warning, 2026-12-27: set `solver.simplec_boundary_compensation = true` in a new case of this kind.** Without it `simplec` leaves out a
> part of the flux at an outlet with a given pressure. In one passage with air flowing back the static rise was 18.7 in place of
> 21.4 Pa. **Small residuals do not show this error:** that run stood still with residuals of 1e-11. Most numbers of this page were
> made without the key. The most used ones have been repeated with it; the table is [below](#the-numbers-repeated-with-the-key).
>
> * **Wrong:** 18.7 Pa, the small fan blowing into a room.
> * **Taken back, now not known:** the wall jet (15.3 Pa) and "3.5 Pa lower than the free jet".
> * **Repeated and changed by less than 0.3 Pa:** the short duct (15.6, 15.9, 16.9, 22.2 and 25.6 Pa; 15.8 Pa changed by 0.33 Pa), the
>   outlet 80 mm behind the frame (18.2 Pa) and the default fan on the advised mesh (54.2 Pa total, 13.7 Pa static).
> * **Not repeated, so not known, and most in doubt because air flows back through the outlet:** the points of the default fan near stall
>   and everything with one outlet pressure in the small fan.
> * **Not repeated, so not known:** the short duct on 342 000 cells (21.2 Pa); the small fan near stall (24.0 and 27.6 Pa);
>   `tvd_minmod` on the finest mesh (22.6 and 15.2 Pa, swinging); the default fan on its other meshes, with one outlet pressure and
>   at other flows; the mesh type `h_slit`.
> * **Not known for another reason:** the static rise of the fan that stands free
>   ([below](#the-fan-that-stands-free-has-no-static-rise-to-quote-yet)).
>
> An outlet with a strong pressure loss can break down with `simplec`; the check of the case warns of it
> ([ADR 1609](adr/1609-f1477-registration-why-a-strong-vent-fails-with-simplec.md)). The runs are in
> [ADR 1590](adr/1590-f1451-registration-the-fan-numbers-again-with-the-boundary-flux-of-simplec.md), the list in
> [ADR 1579](adr/1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md), addendum 1.

Everything here was measured on two 120 mm fans of the library, `ComputerFan::rom_reference()` (small hub, small flow) and
`ComputerFan::default()`, steady, at 3000 rpm, with k-omega SST and, where nothing else is said, `upwind`. No measured data of either fan exist, so nothing here
is validated. The records are [ADR 1381](adr/1381-f1312-registration-first-flow-of-the-computer-fan.md),
[ADR 1397](adr/1397-f1324-registration-convection-scheme-of-the-computer-fan.md),
[ADR 1402](adr/1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md),
[ADR 1412](adr/1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md),
[ADR 1427](adr/1427-f1351-registration-does-the-pressure-rise-of-the-small-fan-converge.md),
[ADR 1501](adr/1501-f1394-registration-the-pressure-rise-of-the-small-fan-with-tvd-minmod.md) and
[ADR 1554](adr/1554-f1431-registration-the-small-fan-in-time.md).

## The numbers repeated with the key

The same mesh and scheme, with `solver.simplec_boundary_compensation = true` ([ADR 1590](adr/1590-f1451-registration-the-fan-numbers-again-with-the-boundary-flux-of-simplec.md)). A change of
less than 0.33 Pa counts as none.

| Number | Without the key | With the key | What it means |
|---|---|---|---|
| short duct, 43 000 cells | 15.60 Pa | 15.66 Pa, the same from two starts | stands |
| short duct, 122 000 cells | 15.88 Pa | 16.10 Pa | stands |
| outlet 80 mm behind the frame | 18.16 Pa | 17.90 Pa | stands, and so does "the place of the outlet moves the result" |
| short duct, 41 000 cells of the second family | 15.80 Pa | 15.47 Pa; total rise 1.3 percent lower | changed a little |
| the same with `tvd_minmod` | 25.61 Pa | 25.60 Pa | stands |
| short duct, 138 000 cells | 16.92 Pa | 16.77 Pa | stands |
| short duct, 460 000 cells | 22.22 Pa | 22.22 Pa; total rise 33.17 and 33.16 Pa | stands, and so does the jump from 16.9 to 22.2 Pa between the meshes |
| 138 000 cells with `tvd_minmod`, from the jet and from the filled duct | 16.3 and 23.0 Pa, both swinging | 16.5 and 23.0 Pa, both swinging | "the start decides" stands; neither is a result |
| the default fan, `n_side` 40 | 13.62 Pa; total rise 54.18 Pa | 13.66 Pa; total rise 54.21 Pa | stands |
| jet along a large plate | 15.3 Pa | 14.4 Pa against almost the same pressure; then the steady room lost this jet | **not known**, and so is "3.5 Pa lower than the free jet" |
| fan in a plate, free jet | 18.7 Pa, wrong | the exchange with the room was not repeated, because the same method did not settle for the free fan | **not known** |
| fan that stands free, fan and room in exchange | 21 Pa, taken back | no common flow after five exchanges | **not known** |

"Stands" speaks of this one error only. The mesh moves these numbers by more, as shown below: with the key the short duct gives 15.5, 16.8
and 22.2 Pa on three meshes, each 1.5 times as fine as the one before. So 22.2 Pa is not the pressure rise of this fan either.

The run on 460 000 cells did not come fully to rest. Its static rise stands still within 0.004 Pa, but the pressure residual rose slowly
to 4e-5 until the time was up. It was started from the flow that fills the duct, and no second start was tried with the key.

## Use `tvd_minmod`, not `upwind`

```toml
[solver]
convection = "tvd_minmod"
```

`upwind` makes swirl that no wall supplies. In `ComputerFan::default()` at 0.065 m^3/s that false part was 11 to 21 percent of the
torque; with `tvd_minmod` it is 0.7 to 1.0 percent, and the run still settles with the default relaxation. The pressure residual
then stops falling near 1e-4, so judge the run by its monitors and not by a tight tolerance.

What `ComputerFan::default()` gives with it:

| Flow [m^3/s] | Cells | Static rise [Pa] | Total rise [Pa] | Torque [N m] | Total efficiency |
|---|---|---|---|---|---|
| 0.065 | 287438 | 8.6 | 51.1 | 0.0131 | 0.81 |
| 0.065 | 102420 | 7.3 | 49.7 | 0.0130 | 0.79 |
| 0.0555 | 102420 | 16.6 | 58.4 | 0.0136 | 0.76 |

At 0.0459 m^3/s the run cycles and gives no number. The static rise is what a data sheet calls static pressure: static at the
outlet less total at the inlet. These runs had one outlet pressure, which falsifies the static rise, and all these figures still depend
on the mesh; read on.

## Use an outlet in radial equilibrium when the flow swirls

Air that turns presses outward: the pressure at the casing must be higher than at the hub. An outlet with one pressure,
`pressure = "fixed"`, does not allow that difference. The air then comes back into the passage along the hub. In the small fan the
difference was about 30 Pa, as large as the total pressure rise.

`radial_equilibrium_outlet` lets the pressure rise with the radius as the swirl demands. For a passage that is solved in the
rotating frame of the blade, turning at 3000 rpm about z:

```toml
[boundaries.outlet]
bc_kind = "radial_equilibrium_outlet"
radial_reference = "area_average"
bc_pressure = 0.0
radial_frame_rate = 314.1592653589793

[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = 314.1592653589793
centrifugal = true
```

* `radial_frame_rate` must be the `angular_velocity` of the frame, in rad/s. Its default 0 is wrong here: the outlet would then
  use the swirl seen from the blade instead of the swirl in the room.
* `centrifugal = true` is needed, so that the pressure is the static pressure.
* `radial_reference = "area_average"` makes `bc_pressure` the mean over the outlet. The static pressure rise then keeps its
  meaning. The default, `hub`, sets the pressure at the hub instead.
* Leave out `velocity` and `pressure` on this patch. The kind sets them.

All keys are in the [case schema](case-schema.md).

A computation in time with this outlet can be stopped and continued (`--checkpoint`, `--continue-from`). One that starts from the
steady result of the same case, with `--restart-from`, begins with the outlet pressure of that result and not with that of still
air; the report names the outlet in `boundary_pressure` ([run control](run-control.md#checkpoints)).

This condition describes a duct that goes on behind the outlet. A fan that blows into a free room is another flow. For the small fan
it was computed with the room as a second domain
([ADR 1413](adr/1413-f1339-registration-the-outlet-for-a-fan-that-blows-into-a-free-room.md),
[ADR 1435](adr/1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md)): the static rise into the room is
18.7 Pa, 3.1 Pa more than with the short duct, at the same torque. The last round between the two domains and a finer room each moved
it by 0.2 Pa.

**Do not use the 18.7 Pa: it is too low by an error of the solver** (the warning at the top). At the same pressure behind the fan `simple`,
from two different starts, and `simplec` with the key all give **21.4 Pa**, with 1.4 in place of 11.7 percent of the air flowing back and 2.2
percent more torque. The exchange with the room was not made again, so 21.4 Pa is not the new number either.

That number holds if the air leaves the fan as a free jet. With the same flow out of the fan the room has a second flow: the jet turns
outwards and runs along the wall that the fan sits in. Runs in time say when which one comes
([ADR 1465](adr/1465-f1374-registration-which-jet-leaves-the-fan-free-or-along-the-wall.md)):

| Fan | Jet | Static rise into the room |
|---|---|---|
| stands free | free, also after a disturbance | **not known**, between about 10 and 21 Pa (below) |
| in a large plate, from still air | free | 18.7 Pa, too low (above) |
| in a large plate, after a disturbance of 0.2 s | along the plate, and it stays there | **not known** |

So use the free jet for a fan that stands free. For a fan in a large plate do not take a static rise from this page: earlier it
said 15.3 Pa for the jet along the plate, 3.5 Pa lower than the free jet. Both are taken back. With the key the fan gives 0.85 Pa less against
almost the same pressure, and the steady room no longer holds the jet along the plate, so there is no pair of fan and room to give a number for
([ADR 1590](adr/1590-f1451-registration-the-fan-numbers-again-with-the-boundary-flux-of-simplec.md), addendum 2). That the jet stays along the plate was seen in runs in time, which were not repeated. Ten
percent more or less swirl did not change the flow. A steady computation of a room behind a fan should say which of the two it found.

#### The fan that stands free has no static rise to quote yet

Earlier this page said "use 21 Pa, up to about 4 Pa lower". Do not: fan and room do not yet agree on one flow, and the number hangs on it.

| The room was given a jet with | Pressure of the room at the hub | The fan against that pressure | Static rise |
|---|---|---|---|
| 12 percent of the air flowing back at the hub | about -12 Pa | no air flows back | 21 Pa |
| no air flowing back | about -4 Pa | 33 percent flows back | about 10 Pa |

Each answer calls for the other flow. The second row was made with `solver.simplec_boundary_compensation = true` and is the same from two
starts, but its residuals stand at 7e-4: it is not a result
([ADR 1548](adr/1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md),
[ADR 1579](adr/1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md), addendum 2).

Fan and room were then let to exchange pressure and jet, both with the key, from each of the two rows
([ADR 1590](adr/1590-f1451-registration-the-fan-numbers-again-with-the-boundary-flux-of-simplec.md), addendum 3). **They did not come to one flow.** The row with 33 percent did not
last: after the first exchange both starts moved between 15 and 22 Pa, with 0 to 20 percent flowing back, and the rise changed by up to 7 Pa from one
exchange to the next. The computing time ended after five. Whether they would settle, or swing without end, is not decided. The 15 to 22 Pa
are the range that was visited, not an error band: the true value can lie outside. No measurement of this fan exists to compare with. And an
exchange is not a time step, so this does not show that the air swings.

**What you can take from it:** the static rise of this fan into a free room depends on the pressure close to the hub, not only on the mean
pressure behind the fan. The mean differed by less than 1 Pa between the two rows. A small change of the hub or of what stands behind it
can move the static rise by many Pa, so compare such designs with care.

The room itself: in 22 s the mean pressure of the jet was -1.5 Pa with a standard error of 0.5 Pa, which is not enough for a mean (0.33 Pa
was asked for). It fell from +0.6 to -2.0 Pa in the first 10 s and then stood still for 12 s; that was seen afterwards and was not a
registered measure. The steady room with the key gives -1.2 Pa in 14 minutes, where the 22 s took 15 hours. Whether it can stand for the mean cannot
be said from this run. Without the key the steady room diverges, by a fault of the solver and not of the air
([ADR 1570](adr/1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md)).

A second-order scheme was not compared. The computation is a slice that is the same all round: it cannot show a jet that leans to one side,
a core that precesses, or a jet that lies on the plate over a part of the circumference. And there are no measured data of this fan.

No case file can couple the two domains today. Use the duct **to compare** fans, always with the same length, and do not quote its
static rise as the rise into a room. Adding the pressure at the casing does not help: it gives 29 Pa.

### Say where the outlet is when you quote a static pressure rise

In the small fan the place of this outlet moved the result:

| Outlet | Static rise | Total rise | Torque |
|---|---|---|---|
| short duct behind the frame | 15.6 Pa | 29.4 Pa | 2.90e-3 N m |
| 80 mm behind the frame | 18.2 Pa | 32.9 Pa | 3.03e-3 N m |

A figure read off this fan therefore depends by 2.6 Pa, 16 percent, on a choice that has nothing to do with the fan. Give the place
of the outlet with the figure, and compare two fans only with the outlet at the same place.

**An outlet through which air flows back sets the flow in front of it: move it away from the hub's wake, or model the room behind it.**

The mesh moves it even more. With the short duct the static rise was 15.6, 15.9 and 21.2 Pa on meshes of 43 000, 122 000 and
342 000 cells. The first two agree by chance: **two meshes that agree do not show that the number is right.** The run on the finest
mesh did not quite settle, so no error band can be given.

A second family of meshes, each 1.5 times as fine as the one before in every direction and at every wall, settles on all three with
`upwind` and shows the same jump
([ADR 1427](adr/1427-f1351-registration-does-the-pressure-rise-of-the-small-fan-converge.md), short duct, `offset_seam_refinable`):

| Cells | Static rise | Total rise | Torque on the walls | Efficiency |
|---|---|---|---|---|
| 41 108 | 15.8 Pa | 30.5 Pa | 2.92e-3 N m | 0.609 |
| 138 168 | 16.9 Pa | 30.3 Pa | 3.05e-3 N m | 0.581 |
| 460 323 | 22.2 Pa | 33.2 Pa | 3.11e-3 N m | 0.624 |
| Uncertainty from the mesh on the finest | 12.7 Pa | 20 percent | 1.8 percent | 17 percent |

So **the pressure rise of this fan is not known on meshes of up to half a million cells**, and neither is its efficiency. Only the
torque comes to rest, and its 1.8 percent do not contain the error of `upwind`: on the coarsest mesh `tvd_minmod` gives 3.42e-3 N m
and 25.6 Pa. Do not design from a pressure rise that one mesh gave.

### The small fan has two flows, and its steady pressure rise swings

The jump from 16.9 to 22.2 Pa is a change of the flow, not a slow drift with the mesh
([ADR 1501](adr/1501-f1394-registration-the-pressure-rise-of-the-small-fan-with-tvd-minmod.md)). Behind the blade the air either
**fills the duct**, with a high static rise, or runs as a **jet along the hub** with still or returning air at the casing, with a low
one. All runs at 0.0184 m^3/s and 3000 rpm in the short duct:

| Cells | Scheme | Start | Flow behind the blade | Static rise | Does it settle? |
|---|---|---|---|---|---|
| 41 108 | `upwind` | uniform | jet at the hub | 15.8 Pa | yes |
| 138 168 | `upwind` | uniform, or the filled duct | jet at the hub | 16.9 Pa | yes |
| 460 323 | `upwind` | uniform | fills the duct | 22.2 Pa | yes |
| 41 108 | `tvd_minmod` | from `upwind` | fills the duct | 25.6 Pa | yes |
| 138 168 | `tvd_minmod` | the jet | jet at the hub | swings, 16.0 to 16.6 Pa | no |
| 138 168 | `tvd_minmod` | the filled duct | fills the duct | swings, 22.7 to 23.2 Pa | no |
| 460 323 | `tvd_minmod` | the filled duct, two fields | fills the duct | swings, 20.5 to 24.2 Pa | no |
| 460 323 | `tvd_minmod` | the jet | jet at the hub | swings, 13.8 to 16.2 Pa | no |

**Both flows also stand in time.** The case on 138 168 cells was computed as a time-dependent flow from each of them, for 16 turns of the
rotor ([ADR 1554](adr/1554-f1431-registration-the-small-fan-in-time.md)):

| Start | Flow at the end | Static rise, mean and range | Torque | With half the time step |
|---|---|---|---|---|
| the filled duct | fills the duct, steady | 23.2 Pa, within 0.01 Pa | 3.13e-3 N m | the same flow, 23.2 Pa |
| the jet | jet at the hub, swings every 3 ms | 16.7 Pa, 16.3 to 17.1 Pa | 3.15e-3 N m | the same flow, 16.8 Pa |

**Every start tried so far leads to the filled duct** ([ADR 1593](adr/1593-f1454-registration-which-flow-the-small-fan-reaches-by-itself.md)). None of these runs came to rest, so they name the kind of flow and
no pressure rise:

| Start in time | Flow at the end | Static rise over the last 130 ms |
|---|---|---|
| speed and flow grow together in 65 ms, then 390 ms at full speed | fills the duct, still moves | between 22.7 and 23.8 Pa |
| the same in 390 ms, then 390 ms | fills the duct, still moves | between 21.3 and 24.0 Pa |
| full speed and flow at once, 520 ms | fills the duct, still moves | between 20.7 and 24.1 Pa |

The jet was also taken to 120 % of the flow and back once. It outlived the detour, then left the hub, and the duct was full when the run
ended 195 ms after the return. The flow was still changing, so by the rule set before the run this is not decided. The way to a lower flow
rate, and what a detour does to the filled duct, were not computed.

So a run in time gives no single pressure rise for this case. Only one passage was computed, so nothing here
shows what a full wheel does.

**What a designer can take from this:**

* **There is no design figure for the pressure rise of this fan.** With `tvd_minmod`, the scheme to use, the steady calculation on the
  finest mesh never comes to rest: in the filled duct the static rise swings by 3.7 Pa every 94 iterations and the torque by 10 percent.
* **The mean of such a swing is not a result of the fan.** On the finest mesh it is 22.6 Pa for the filled duct and 15.2 Pa for the jet. An iteration is not a time step, so the
  mean says nothing about what the fan does over time.
* **The start decides, by 6.7 Pa on the middle mesh and by 7.4 Pa on the finest.** Same case, same mesh, same scheme. A finer mesh does
  not help. The torque differs by only 0.9 and 1.5 percent and gives no hint.
* **Look at the flow behind the blade before you compare two pressure rises.** Compute the mean radius of the flow just before the
  outlet, the mean of the radius weighted with the axial speed. In this fan it was 42 to 46 mm when the air filled the duct and 30 to
  35 mm for the jet, between a hub of 21.5 and a casing of 59 mm. Two designs with different flows there cannot be ranked by their
  pressure rise. Flow back through the outlet alone is not a safe mark: on the coarsest mesh the jet had none.

Which flow a real fan of this kind has is not known, because this fan was never measured. The calculation reaches the filled duct from
every start tried. The longest of them brings the fan to speed in 0.39 s; a real one needs some 1 to 5 s, by estimate. The two flows of the jet in a free room (above) and
the climb of the default fan with the mesh (below) are other findings. Whether they have a cause in common with this one was not
examined.

**For a new study take `c_grid_construction = "offset_seam_settled"`.** It gives the same mesh on Windows and Linux, and the same flow
as `offset_seam_refinable` to 0.02 percent in the one fan and mesh tested. The two older values, `offset_seam` and
`offset_seam_refinable`, are for repeating a recorded result ([Meshing](meshing.md),
[ADR 1470](adr/1470-f1379-registration-the-settled-offset-seam-mesh-in-a-flow.md)).

### If you run a fan passage in time

Set `solver.consistent_correctors.enabled = true`. Without it the small fan diverged within about one millisecond of flow time at every
time step tried, 5e-5 to 2e-4 s, because the cells at the walls are thin. With it, `algorithm = "pimple"`, `time_scheme = "bdf2"`,
`n_outer = 2`, `periodic_partner = "implicit"` and 1e-4 s (1.8 degrees of turn) ran without trouble; 2e-4 s with three outer iterations
and 5e-4 s gave jumps in the torque. On 138 168 cells one turn of the rotor took about 20 to 25 minutes on a hosted runner with 4 threads.

A run in time with `radial_equilibrium_outlet` writes no restart file yet, so it has to finish in one go.

**A rotor that speeds up and `radial_equilibrium_outlet` do not go together in a case file.** The outlet takes the frame's speed from the
constant `radial_frame_rate`, which is then wrong at every other speed, and no check warns you. From Rust,
`Simulation::set_radial_frame_rate` sets it before each step ([ADR 1593](adr/1593-f1454-registration-which-flow-the-small-fan-reaches-by-itself.md)).

### The warning RP106

`validate_case` of the assistant warns with RP106 when a case has a rotor and its ring-shaped outlet holds one pressure. The
suggestion holds the keys above with the values of your case. `rcfd check` and `rcfd run` do not show it.

It is a warning, not an error: the pressure rise may be wrong, and how wrong depends on the swirl, which nobody knows before the
run. You can leave the outlet as it is if no blade or moving wall turns the air, or if a stator has taken the swirl out. The rule is
silent if even air that turns as fast as the rotor would need less than 3 percent of the dynamic pressure of the flow, and in runs
that cannot use `radial_equilibrium_outlet`, such as `coupled` ones. The rule and the cases it was tried on are in
[ADR 1419](adr/1419-f1345-registration-a-set-up-warning-for-one-uniform-outlet-pressure-behind-a-rotor.md).

## How the cycle shows in the monitors

Record the mean pressure at the inlet and the outlet, the moment on the blade and the hub, and the mass flow. A steady run of the
small fan with one outlet pressure looked like this, and more iterations did not change it:

| What you see | One outlet pressure | Radial equilibrium |
|---|---|---|
| Residuals of velocity and pressure | stay between 1e-3 and 1e-2 | fall to 1e-6 |
| Static pressure rise | swings by 17 Pa, always by the same amount, every 164 iterations | stands still after about 800 iterations |
| Torque | swings by 4.5 percent or less | stands still |
| Mass flow in and out | balanced | balanced |
| Flow back through the outlet | 9 to 61 percent of the net flow | 1.3 percent |

The number to watch is the pressure rise. The torque hardly moves and the mass flow is balanced, so both can look settled while the
pressure rise is not.

What did not help: more iterations, the outlet twice as far away, `tvd_minmod` instead of `upwind`, `velocity_correction =
"face_flux"`, `wall_omega = "low_re"`. The period changes with the mesh and the scheme (from 58 to 194 iterations were seen in the small fan).

**The program names this outlet itself.** When a steady run ends unsettled, the message at its end says "a possible cause is the
outlet" with the keys to write, if the case has a rotor, the outlet holds one pressure over a ring about its axis, and flow comes
back in through it. "Unsettled" means that the residuals stand above 5e-4 over the last 500 iterations; a run of fewer than 1000
iterations is not judged ([ADR 1426](adr/1426-f1350-registration-an-unsettled-run-names-one-outlet-pressure-behind-a-rotor.md)).
A run that settles with this outlet gets no message, although its static rise can be wrong too (see below).

**This outlet does not stop every cycle.** All of the above is with `upwind`. With `tvd_minmod` the small fan cycled in radial
equilibrium too, on the middle mesh: every 71 iterations, with a swing of 2.9 Pa in the static rise and 8 percent in the torque. On
the finest mesh a small cycle stayed even with `upwind`. On the second family above `upwind` settled on all three meshes, and
`tvd_minmod` on the coarsest; on the middle one it cycled again, every 57 iterations by 0.65 Pa and 1.8 percent of the torque. The
flow changes most there near the hub, inside and just before the blade passage.

Two mistakes to avoid:

* **Do not take the mean of the cycle as the result.** An iteration is not a time step. With one outlet pressure the mean static rise
  of the cycle was about 7 Pa; in radial equilibrium the settled run on the same mesh gave 15.6 Pa.
* **Do not take a settled run as proof of the outlet.** `ComputerFan::default()` settles at its design point with one outlet
  pressure, and its static rise is still off: 4.1 Pa, against 7.7 Pa in radial equilibrium. Torque and total rise hardly differ, so
  they give no hint.

## Which mesh is enough for the default fan

**Take `n_side` 40 or more.** For `ComputerFan::default()` at 0.065 m^3/s and 3000 rpm, with `tvd_minmod` and the outlet in radial
equilibrium, this is the smallest mesh that was shown to be enough
([ADR 1546](adr/1546-f1429-registration-the-default-fan-with-56-cells-across-the-passage.md)):

```toml
c_grid_construction = "offset_seam_settled"
n_up = 14
n_chord = 30
n_down = 20
n_side = 40        # 56 for more room
n_nose = 4
n_core = 2
n_span = 30
n_gap = 12
n_bl = 4
first_cell_height = 5e-5
growth = 1.2
```

It has 186516 cells and took 76 minutes on a hosted runner with 4 threads. Torque and static rise were already within 0.5 percent of their
end after about 18 minutes. It gives 54.2 Pa total rise, 13.6 Pa static rise and 0.01357 N m. Three meshes, each 1.41 times as fine as the
one before in every direction and at the walls, show where the values end:

| `n_side` | Cells | Static rise [Pa] | Total rise [Pa] | Torque [N m] | Total efficiency | Time |
|---|---|---|---|---|---|---|
| 40, all other counts coarser than above | 87545 | 12.8 | 53.0 | 0.01344 | 0.816 | 32 min |
| 56 | 253716 | 13.8 | 54.5 | 0.01361 | 0.828 | 95 min |
| 79 | 704916 | 14.0 | 54.8 | 0.01363 | 0.832 | 306 min |
| Uncertainty from the mesh on the finest | | 0.2 Pa | 0.8 percent | 0.2 percent | 0.6 percent | |

* Counted with that uncertainty, the mesh above is within 2.0 percent in total rise, 0.7 percent in torque and 0.6 Pa in static rise. The limits
  set before the runs were 3 percent, 3 percent and 2.08 Pa.
* **For a decision that hangs on one percent take `n_side` 56** (95 minutes). The values fall into place faster than the scheme explains, so
  the uncertainty is not a sharp bound. Under the most careful reading `n_side` 40 just misses the limit in total rise, 3.1 percent, and 56 keeps it.
* More cells along the flow or along the span do not help at `n_side` 56: each alone moves the total rise by less than 0.05 Pa.
* This holds for this fan at this point. Another blade, flow or speed needs its own check: run `n_side` 40 and 56 and compare.
* It is about the mesh only. This fan has never been measured, so nothing says how far these numbers are from a real one.

## Why coarser meshes give too little pressure

These are the studies that came before. Their meshes had too few cells from blade to blade.

`ComputerFan::default()` at 0.065 m^3/s and 3000 rpm, with `tvd_minmod` **and** the outlet in radial equilibrium, on four meshes. Each
is 1.41 times as fine as the one before, also at the walls
([ADR 1423](adr/1423-f1344-registration-a-pressure-rise-of-the-computer-fan-independent-of-the-mesh.md)):

| Cells | Static rise [Pa] | Total rise [Pa] | Torque [N m] | Total efficiency |
|---|---|---|---|---|
| 26645 | 10.4 | 49.8 | 0.01305 | 0.790 |
| 77316 | 11.3 | 50.7 | 0.01301 | 0.807 |
| 217576 | 12.5 | 52.4 | 0.01323 | 0.819 |
| 618552 | 13.4 | 53.9 | 0.01345 | 0.830 |
| Uncertainty on the finest | 3.6 Pa | 35 percent | no bound can be given | 5.6 percent |

All four runs settle, and still these meshes alone give no design figure. The last step is almost as large as the one before, so the
meshes do not say where the values end. An uncertainty of 35 percent means just that; it does not mean that the rise may be 35 or
73 Pa. A run that stands still says nothing about its mesh.

**The cells across the passage matter most.** The second mesh was refined in one direction at a time:

| Refined, 1.41 times | Cells | Total rise | Torque | Share of the step to the third mesh, in total rise |
|---|---|---|---|---|
| from blade to blade: `n_side` 14 to 20, `n_core` 2 to 3 | 102864 | +1.33 Pa | +1.6 percent | 80 percent |
| along the flow: `n_up`, `n_chord`, `n_down`, `n_nose` | 119100 | +0.54 Pa | +0.2 percent | 33 percent |
| along the span: `n_span`, `n_gap` | 108619 | +0.15 Pa | +0.3 percent | 9 percent |

**It is the number of cells from blade to blade, and it does come to an end.** On the second mesh, now with `offset_seam_settled`, only
`n_side` was raised ([ADR 1535](adr/1535-f1412-registration-what-the-default-fan-needs-across-the-passage.md)):

| `n_side` | Cells | Static rise [Pa] | Total rise [Pa] | Torque [N m] | Time on a hosted runner with 4 threads |
|---|---|---|---|---|---|
| 14 | 77316 | 11.3 | 50.7 | 0.01301 | 29 min |
| 20 | 102516 | 12.3 | 52.1 | 0.01322 | 43 min |
| 28 | 136116 | 13.1 | 53.4 | 0.01343 | 57 min |
| 40 | 186516 | 13.6 | 54.2 | 0.01357 | 76 min |
| 56 | 253716 | 13.8 | 54.5 | 0.01361 | 95 min |

The last step is 0.5 percent in total rise and 0.3 percent in torque. This row alone did not show that a mesh is enough, since the cells
along the flow and along the span were not refined with it. The section above closes that.

These did **not** move the result, each changed alone at `n_side` 14: a milder growth of the cells towards the middle of the passage, a
first cell of half the height, and `n_core` 3 or 4. All stay within 0.17 Pa of total rise. `linear_upwind` in place of `tvd_minmod` does not
remove the step either.

If you can afford only a few more cells, put them into `n_side`. 28 gives 71 percent of the climb from 14 to 56 with 1.8 times the cells, 40
gives 92 percent with 2.4 times. Two thirds of the change in torque sit in the outer 30 percent of the span. Finer cells near the tip
alone would still leave about 1.5 percent of the torque behind, by an estimate, and `n_side` holds for the whole span anyway.

Keep `turbulence.convection` at `upwind` for this fan. With `tvd_van_leer` two runs diverged within 17 iterations; the cause is not known.

### Older figures for the same fan

Older pages and records give other static rises for this point. They differ because the runs differ, and the table above replaces them:

| Static rise | Mesh | Scheme | Outlet | Run |
|---|---|---|---|---|
| 8.6 Pa | F, 287438 cells | `tvd_minmod` | one pressure | `design/F/T/none`, [ADR 1397](adr/1397-f1324-registration-convection-scheme-of-the-computer-fan.md), addendum 1 |
| 7.3 Pa | M, 102420 cells | `tvd_minmod` | one pressure | `design/M/T/none`, the same |
| 7.7 Pa | M, 102420 cells | `upwind` | radial equilibrium | `default/M` of F-1338, quoted in ADR 1397, addendum 2 |
| 10.9 Pa | M, 102420 cells | `tvd_minmod` | radial equilibrium | `M/T/radial`, ADR 1423, addendum 1 |

## Which numbers are not yet good for design

| Number | Why not |
|---|---|
| Static pressure rise of either fan with one outlet pressure | It hangs on the outlet: 7 against 15.6 Pa in the small fan, 4.1 against 7.7 Pa in the default fan. |
| The pressure rise and the efficiency of the small fan | The static rise changes by 2.6 Pa with the place of the outlet. With `upwind` it goes from 15.8 over 16.9 to 22.2 Pa on three similar meshes, because the flow behind the blade changes. With `tvd_minmod` it never settles on the two finer meshes and hangs on the start: 15.2 or 22.6 Pa in the mean on the finest. |
| Every figure of the default fan with `n_side` below 40, also with `tvd_minmod` and radial equilibrium | Static rise, total rise, torque and efficiency still climb with the cells from blade to blade, even at 618552 cells with `n_side` 28 (section above). The 2.5 percent that an older family of meshes gave for the torque did not hold on the better one. |
| The static rise in the first table of this page | It has the error of one outlet pressure as well: 3.6 Pa on the mesh of 102420 cells. |
| Torque and efficiency with `upwind` | The scheme makes swirl that no wall supplies: 15 to 21 percent of the torque of the default fan, 29 to 53 percent in the small fan. With `tvd_minmod` it was 6 percent there, but that run did not settle. The torque from the pressure and friction on the walls is the better number, and it is probably low. |
| **Any number from the mesh type `h_slit`** | **Do not design with it.** In the small fan it gave half the torque of the C-grid with `c_grid_construction = "offset_seam"` (1.42e-3 against 3.02e-3 N m) and 2.1 instead of 15.9 Pa static rise; in the default fan 27 percent less torque. Its run settles smoothly and shows the highest efficiency, so nothing in the run warns you. |
| The operating point near stall | With one outlet pressure most runs did not settle. In radial equilibrium the small fan settled on the finer mesh (27.6 Pa static) and not on the coarse one (about 24 Pa). |
| Anything compared with a real fan | Neither fan has been measured. |

What you can use today: the comparison of two designs that were run with the same outlet, the same kind of mesh and the same scheme,
as a hint and not as a proof. No study has tested yet how well such a ranking holds.

## Where to go next

* [Case schema](case-schema.md): every key of the outlet and of the frame.
* [Meshing](meshing.md): how the passage meshes are built, and their quality.
* [Fan project breakdown](fan-project-breakdown.md): what is still missing on the way to a computer fan that predicts.
* [Fan measurement protocol](fan-measurement-protocol.md): what to measure on a real fan.
