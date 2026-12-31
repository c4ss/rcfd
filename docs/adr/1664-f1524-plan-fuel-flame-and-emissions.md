# ADR 1664: F-1524 plan: fuel, flame and emissions, what the core lacks and in which order to add it

Status: RECORDED 2026-12-27, a plan. It registers no check and changes no code. Each item fixes its limits in its own registration. The maintainer asked on
2026-12-27 to scope for the roadmap everything that is missing or partial for designing a petrol engine with rcfd, under one rule: rcfd gets general
abilities, never engine features. This part covers droplets, burning and emissions. The audit is in ADR 1661 (branch `engine-example-plan`) and is not
repeated. Read at 81d4a5fcc under [the rules](../process/agent-rules.md), version 10. Nothing was built or run. Written by Claude Opus 5.6
(`claude-opus-5-6`), a background agent of the lead.

## In short

- Twelve new items, F-1555 to F-1566, each one or two pull requests, each judged on a case that is not an engine.
- F-1514 is split: the gas made of several species comes first, as F-1555. F-1515 stays whole.
- **The first flame in a flow is F-1515**, after F-1555 and F-1514. The first flame compared with a measurement is F-1556, in one dimension; it needs no flow solver and can start now.
- Droplets need F-1555 as well, but no flame. So droplets and flame can go side by side after it.
- NO, CO, soot and unburnt fuel come out as trends with wide limits. The plan says below what cannot be predicted at all.

## What exists, with the lines this plan relies on

Paths are under `crates/`.

| Subject | Exists | The line that stops it |
|---|---|---|
| Gas | variable density with one gas, laminar | one fixed `r` and one fixed `cp`: `rcfd-fv/src/varden.rs:80-86`; species refused: `rcfd-api/src/vd.rs:302` |
| Reactions in a flow | finite rate and eddy models with constant density and constant `cp` | `rcfd-api/src/chemistry.rs:5-7`; `rcfd-reactor/src/cell.rs:1-7` |
| Reactor | constant volume and pressure, equilibrium, ignition delay, species polynomials | works; `rcfd-reactor/src/reactors.rs:228`, `:277`; `equil.rs:238` |
| Flame speed | one reaction rate as a function of one variable, constant diffusivity | `rcfd-reactor/src/progress.rs:67-73`; no flame with full chemistry (gap of F-112 and F-225) |
| Mixture fraction | tables and the averaging over its spread, library only | `rcfd-reactor/src/mixfrac.rs:381`, `:611-621`; no flow carries it (F-129) |
| Droplets | drag, heat, evaporation, breakup by the TAB method, all two-way | only with constant properties: `rcfd-api/src/particles.rs:1066-1069`; gas density is one number: `:1510` |
| Droplets and motion | none | `particles.rs:910-913`; `rcfd-api/src/dynmesh.rs:948-953` |
| Fuel of the droplets | one component, one fixed gas pressure | `rcfd-particles/src/evaporation.rs:20-45` |
| Wall film | thickness, gravity, gas shear, mass | not with two-way coupling or heat: `particles.rs:771-775`; gas shear only at walls at rest: `:842-845`; no evaporation in `rcfd-particles/src/film.rs` |
| NO | a formula on given values, rate constants as input | `rcfd-reactor/src/pollutants.rs:1-6` |
| CO, unburnt fuel, soot, self-ignition in a flow | none | no code found by a search for these words |

## The items, in order

Sizes: small is one pull request, medium two. Full acceptances are in the lead's list `rm20/scope-1664.py` and go to the roadmap from there.

| Order | Item | Size | Needs | Judged on |
|---|---|---|---|---|
| 1 | F-1555 gas of several species with changing density | medium | F-053, F-061, F-112 | two gases mixing in a closed box, closed form |
| 2 | F-1556 flat flame with full chemistry, table of flame speeds | medium | F-112 | measured speed of methane flames |
| - | F-1514 reaction and heat release, from ADR 1661 | medium | on the roadmap; F-1555 first | closed vessel against equilibrium |
| - | F-1515 premixed flame with a start kernel, from ADR 1661 | medium | F-1514 | closed vessel, plane flame |
| 3 | F-1557 turbulent flame speed, also with a moving wall | medium | F-1503, F-1515, F-1556 | measured spherical flames |
| 4 | F-1558 partly premixed flames | medium | F-129, F-1515, F-1556 | a flame crossing two layers, closed forms |
| 5 | F-1559 self-ignition of the unburnt gas | medium | F-112, F-1515 | closed form, rcfd-reactor |
| 6 | F-1560 droplets in gas of changing density | medium | F-326, F-1555 | closed box, two pressures |
| 7 | F-1561 droplets on moving and changing meshes | small | F-1504, F-1509, F-1560 | exact paths |
| - | F-252 measured spray (on the roadmap) | large | F-1560, F-1503, the data choice | open measured spray |
| 8 | F-1562 fuel of several components | small | F-1560 | closed form of two components |
| 9 | F-1563 film that evaporates, on moving walls | medium | F-253, F-292, F-1504, F-1560 | still gas layer, closed form |
| 10 | F-1564 NO and CO behind a flame | medium | F-222, F-1515, F-1556 | rcfd-reactor, measured NO |
| 11 | F-1565 fuel left at cold walls | medium | F-1515, F-1556 | published quenching distance |
| 12 | F-1566 soot as a trend | medium | F-222, F-1514, F-1556 | closed forms, measured ethylene flame |

### Why this way

- **F-1514 split, F-1515 not.** As written, F-1514 needs a new gas law in density, pressure correction and energy, carried species, reactions, and all of it on a moving mesh. That is
  more than two pull requests. The gas law without reactions stands on its own and droplets need it too. F-1515 is one carried quantity, a source and a kernel. Neither entry's title, acceptance or
  dependencies change; a note names the order. On a fixed mesh F-1514 does not have to wait for F-1504.
- **The flame table before the closure.** Every closure needs the laminar speed and thickness at the local pressure and temperature. Without F-1556 they would be typed in by hand. The block solver
  of `flamelet.rs` can serve as a pattern.
- **Turbulent speed and uneven mixture apart.** Each has its own check and either is useful alone. A flame in an even mixture does not need F-1558.
- **Moving mesh inside the flame items, not as an item.** Once F-1504 carries scalars, a flame adds no new motion code. So F-1514, F-1557 and F-1558 each have one row with a moving wall.
- **Droplets: the mesh motion apart.** Finding a droplet's cell after the mesh has moved or changed is its own task with an exact check.
- **No second breakup model yet.** The TAB method exists. If F-252 misses with it and the diagnosis points there, a second model follows as an item of its own.
- **Splash stays in F-284**, which already asks for it.
- **NO and CO in one item**, because both are slow reactions in the same burnt gas and share the check: burnt gas that cools faster than they can follow.

## References, and what was read

"Read" means I read the text or figure named. Nothing was stored in the repository.

| Used for | Source | Licence | What I read |
|---|---|---|---|
| F-1556, F-1564 | Han and others, Combust. Flame 223 (2021) 349, doi 10.1016/j.combustflame.2020.10.010 | CC BY 4.0, on its first page | method, uncertainty (speed below 0.6 cm/s, NO 8.7 percent), the text on Figs. 1 to 5. Not the supplement with the tables |
| F-1557 | Al-Khafaji and others, Combust. Flame 272 (2025) 113907, doi 10.1016/j.combustflame.2024.113907 | CC BY 4.0, on the repository page | method, Table 1, Fig. 10: at 0.5 MPa, 360 K, 30 percent hydrogen, equivalence ratio 1.0 about 1.8 and 3.1 m/s |
| F-1565 | Zirwes and others, Flow Turbul. Combust. (2020), doi 10.1007/s10494-020-00215-0 | CC BY 4.0, at its end | abstract and introduction: 0.17 to 0.20 mm, Péclet number 2.6 to 2.9 for a flame that meets the wall head on. It quotes these from others, which I did not read |
| F-1566 | Camacho and others, Combust. Flame, doi 10.1016/j.combustflame.2015.07.018, manuscript at OSTI 1369837 | none stated in it: values are read, not copied | flame conditions, 40 percent uncertainty, warning against use for models, caption and axes of Fig. 11 |
| F-1566 | Hernández and others, C. R. Mecanique 341 (2013) 238, doi 10.1016/j.crme.2012.11.005 | open to read; no licence found in the text | the equations of a two-quantity soot model and its table of constants, and that the authors had to refit one constant to their mechanism |
| F-1559 | Bradley, Lawes, Materego, ICDERS 2015, eprints.whiterose.ac.uk/87762 | all rights reserved | Eq. 7, the integral. Seven machines scatter widely for the same fuel, so it is no check |
| F-1562 | Millán-Merino and others, J. Fluid Mech. 910 (2021) A11 | CC BY-NC-ND | Fig. 11, droplets of dodecane and hexadecane. **Not used**, because of the licence (question 3) |
| F-1563 | O'Rourke and Amsden, OSTI 373884 (1996) | US Government retained rights; no open licence | film equations; splash is left out there |
| F-252 | Tzanetakis and others, Front. Mech. Eng. (2022), doi 10.3389/fmech.2022.887657 | CC BY, at its end | conditions, fuels, which figures hold what, as summarised by a fetch tool. Injection rate is not given, the data files are not freely available, only the figures |
| F-252 | ECN Spray G, ecn.sandia.gov/data/sandia-spray-g-data | none stated | list of data and conditions, by the same tool |

The closed forms are derived, not quoted. Self-ignition with a delay `a exp(-b t)`: the integral of its reciprocal is `(exp(b t) - 1)/(a b)`, which is 1 at `t = ln(1 + a b)/b`. Two components at
constant temperature with little vapour: each leaves at a rate proportional to its share, so `dm1/dm2 = alpha m1/m2` and `m1/m1(0) = (m2/m2(0))^alpha`. Still layer of height `L`: the flux `rho D/L ln(1 + B)`.

The limits of 10 percent, 30 percent, a factor of 2 and a factor of 3 against measurements are proposals of this plan from the spread the sources report. Each registration gives them a source under rule 15.

Not reached: the City University repository refused the automated request and was left alone; the Durham data set on methanol spray did not answer; the Bologna repository refused.

## What cannot be predicted, and has no item

- **Low-speed pre-ignition.** It starts from oil droplets and deposits by chance. No item, and no hint of it in a report.
- **Particle number** as a legal limit counts it. F-1566 carries a number inside its model, but the report does not give it as an emission.
- **Cycle-to-cycle variation, misfire and the spark itself.** The kernel of F-1515 is stated by the user. Whether a real spark lights the mixture is not decided.
- **The loudness and damage of knock.** F-1559 gives place, time and unburnt mass.
- **Fuel in gaps that the mesh leaves out, in the oil film and in deposits,** often a large part of unburnt fuel. F-1565 covers visible walls only.
- **Absolute emissions, tailpipe values and a catalyst.** Results are trends between two designs. "Compliant" may not be written from them.

Left out for now, though it could be done: flames by a surface equation or by flame area (F-129 keeps them), large-eddy simulation of flames, non-ideal liquid mixtures and boiling inside droplets, droplet collisions, radiation from
soot, prompt NO and N2O in a flow (F-222).

## Notes on existing entries

F-252, F-284, F-1514, F-1515, F-129 and F-222 get one note each, in the lead's list. ADR 1220 called F-1560 E12, F-1561 E14 and the NO part of F-1564 E26; ADR 1661 uses F-1506, F-1507 and F-1519 for them. Those three numbers never reached
the roadmap and stay unused.

## Open questions for the maintainer

1. **Which measured spray for F-252?** Its text leaves this choice to the user. (a) The gasoline spray of Tzanetakis and others, CC BY, one hole, vapour and liquid length, but figures only and no injection rate. (b) ECN Spray G, petrol-like, eight
   holes, data files, no licence stated. Recommended: (a), then (b) with files fetched at run time as for the Sandia flames.
2. **Which mechanism for petrol?** Methane works with GRI-Mech 3.0. For self-ignition of petrol a mechanism of iso-octane, heptane and toluene is needed. A search found several papers and no file with an open licence.
   (a) The user fetches one into the project; (b) rcfd waits for an open one. Recommended: (a). No item depends on it.
3. **May values from a CC BY-NC-ND paper be compared with, without storing them?** It would give F-1562 a measured check. Recommended: no, until an open source is found.
