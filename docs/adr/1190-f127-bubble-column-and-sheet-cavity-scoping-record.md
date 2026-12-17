# ADR 1190: F-127, bubble-column void profile and sheet-cavity length trend (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It splits the acceptance of F-127 into parts, names
the published source each part reads, and lists what is out of scope and the questions for the maintainer. Each part's
own registration (ADRs 1191 and 1192) fixes its limits before any code.

Written by the controller of F-127 (Claude Opus 5.5, `claude-opus-5-5`) at main 5e699d995, on the control branch
`ctl-f127-eulerian-multiphase`, by the lead's controller rules of 2026-12-16. The ADR range of this work is 1190 to 1199.

## The item

F-127, "Eulerian-Eulerian and mixture multiphase with interphase forces, plus cavitation mass transfer", partial.
Acceptance: "Bubble-column void-fraction profile and a cavitating hydrofoil/venturi sheet-length trend match
literature". The gap names both comparisons as not made, the full multi-fluid model as not built, and the known misses
N3, N4, N4', N5 and the bitwise tree equality of ADR 0056.

## What exists (main 5e699d995)

- Mixture model with algebraic slip on the VOF host (ADR 0056 A to C): `crates/rcfd-fv/src/mixture.rs` (closure,
  Stokes and Schiller-Naumann drag, `solve_speed` at line 35), the slip flux in the alpha transport and the drift
  stress in `crates/rcfd-fv/src/vof.rs`. Slip is driven by gravity only (no lift, wall lubrication, virtual mass or
  turbulent dispersion). Checks D1 to D6, M1 to M3, M4b pass in `crates/rcfd-fv/tests/mixture_drift.rs` on 1-D
  settling columns (corrected set-ups; a lateral mode at nx >= 4 was not root-caused, ADR 0056 addendum item 5).
- Schnerr-Sauer cavitation (ADR 0056 D), `crates/rcfd-fv/src/cavitation.rs`, coupled implicitly to the pressure
  equation; the model's formulas were read against a second source in ADR 0796 (the mass source differs from that
  source by the divisor `1 + x rho_v/rho_l`, recorded, not repaired).
- A 2-D planar cosine venturi, 80 x 20 cells, laminar (`crates/rcfd-fv/tests/cavitating_venturi.rs`): inception,
  bounds and a periodic growth-collapse cycle are met; N3 at the end of the run, N4, N4' and N5 are ignored known misses.
- The case tree refuses `turbulence.model` with multiphase (`crates/rcfd-api/src/vof.rs` line 303): every multiphase
  run is laminar. There is no axisymmetric formulation; `crates/rcfd-mesh/src/gen.rs` has `warp` (line 967) and
  `circular_duct_ogrid` (line 983, a 3-D O-grid duct).
- `docs/reference-data.md` (from `docs/reference-data.d/0000-base.part`): "Void-fraction profile of a bubble column,
  sheet-cavity length of a hydrofoil: not used, no comparison attempted".

## What the acceptance still asks, and the sources

### Clause 1: bubble-column void-fraction profile

Source chosen (read by the controller on 2026-12-16, files fetched to the controller's scratch folder):
M. M. Mandalahalli, E. C. Wagner, L. M. Portela, R. F. Mudde, "Experimental data: electrolyte effects on hydrodynamics
in an airlift bubble column", 4TU.ResearchData, version 1, 2023, DOI 10.4121/15087255.v1, licence CC0; its paper is
AIChE Journal, DOI 10.1002/aic.16696. What was read: the ReadMe (internal-loop airlift column W x D x H = 300 x 100 x
1000 mm, riser 100 x 100 x 400 mm, two fine-pore spargers 25 x 75 x 25 mm at the riser bottom, gas superficial
velocity 0.8, 1.6, 3.2, 4.8 cm/s, water and four NaCl concentrations, X-ray gas fraction averaged over 15 mm x 4 mm
windows and 15 s at 20 Hz along the depth), and the file `Gas fraction profiles.xlsx`: sheets "Riser bottom",
"Mid-riser (0.25Hr)", "Top-riser", "disengagementzone", "Downer-below recirculation zone", "Downer-mid", each with a
lateral coordinate column and one gas-fraction column per (velocity, liquid), the water column first. The numbers are
in cells, not read off a figure. The ReadMe states an M-shaped lateral profile in the riser with peaks above the two
spargers.

Candidates looked at and not chosen: C. Muilwijk and H. E. A. Van den Akker, Int. J. Multiphase Flow 138 (2021) 103562,
CC BY (gas fractions at two probe positions only, no profile); Hernandez-Alvarado et al., Chem. Eng. Sci. 168 (2017)
403-413 (a co-current downflow microbubble column; licence not stated); the HZDR DN100 bubble-column record on RODARE
(record 283, access restricted); Becker, Sokolichin and Eigenberger (1994, Chem. Eng. Sci. 49, the classic pseudo-2-D
column; not open, not read); Besagni and Inzoli (polimi post-print, radial profiles in figures only, licence not
checked).

The source is an airlift bubble column, not a plain one: question 1.

### Clause 2: cavitating hydrofoil or venturi sheet-length trend

Source chosen (read by the controller on 2026-12-16 from the TU Delft repository copy, green open access, embargo
expired 2018-11-11, reuse "strictly personal" unless an open licence applies; nothing of the paper is kept in the
repository, as in ADR 0796): S. Jahangir, W. Hogendoorn, C. Poelma, "Dynamics of partial cavitation in an
axisymmetric converging-diverging nozzle", Int. J. Multiphase Flow 106 (2018) 34-45, DOI
10.1016/j.ijmultiphaseflow.2018.04.019. Section 2.1: axisymmetric venturi, convergence and divergence angles (2 alpha)
36 and 16 degrees, throat-to-exit area ratio 1:9, water, global static pressure set by a vacuum pump. Section 4.1 and
Fig. 8: the average cavity length at detachment, scaled with the throat diameter d, against the cavitation number;
"cavities grow longer before detachment, up to 12d in the most extreme case", and l/d of order one at the larger
sigma. The values are in a figure only: a part reads them off the figure and records how (question 2). The throat
diameter and the definition of sigma are to be read by the part from Fig. 1 and section 3.

Candidates looked at and not chosen: Barre et al., Eur. J. Mech. B/Fluids 28 (2009) 444-464, HAL hal-00530278 (open;
the 4-degree venturi at one cavitation number, cavity length 70 to 85 mm: no trend); Leroux, Astolfi and Billard,
CAV2001 session B1.002, NACA66 hydrofoil (cavity length against sigma; the CaltechCONF and CORE copies could not be
fetched on 2026-12-16, so not read: a 2-D hydrofoil would fit the planar host better and is the alternative if the
maintainer prefers it); Jahangir's thesis (TU Delft 2020, DOI 10.4233/uuid:a855e51e-368f-4f0e-afc0-07acfe8da2b0, not
read past the abstract).

## The parts

| Part | Branch | ADR | Clause | Starts from | Owned files |
|---|---|---|---|---|---|
| A | `f127-bubble-column-profile` | 1191 | 1 | control head | new test `crates/rcfd-fv/tests/mixture_bubble_column_f127.rs` and its mutation patch; opt-in additions in `crates/rcfd-fv/src/mixture.rs` and `crates/rcfd-fv/src/vof.rs` (defaults bit-identical); `docs/reference-data.d/1191-F-127.part`; ADR 1191; `docs/roadmap/proposals/1191-F-127.json` |
| B | `f127-venturi-sheet-length` | 1192 | 2 | control head | new test `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs` (mesh built in the test with `warp`) and its mutation patch; opt-in additions in `crates/rcfd-fv/src/cavitation.rs`; `docs/reference-data.d/1192-F-127.part`; ADR 1192; `docs/roadmap/proposals/1192-F-127.json`. Not `vof.rs`, `mixture.rs` or `rcfd-mesh`: if B needs a line there it stops and reports the lines |

A and B run at once (no shared file). ADRs 1193 to 1199 are kept for amendments or a follow-up registration the lead
asks for; none is started without a report to the lead first.

### Part A: what it does

Reads the ReadMe, the gas-fraction and bubble-size files of the data set, and the paper as far as it is open. Registers
one water case at one gas superficial velocity (chosen in the registration with its reason), the planar 2-D model of
the column (the X-ray value is a depth average; the riser is 100 mm deep, so the 2-D model is an approximation stated
as such), the sparger as an inflow of gas, the top as a degassing boundary or a free surface, the bubble diameter from
the data set, and the comparison: the time-averaged lateral gas-fraction profile at the sheets' heights against the
water column, with limits sourced from the data set's stated uncertainty or the acceptance (rule 15). Expected outcome:
partial (gravity-only slip, laminar; no lift or turbulent dispersion, which shape real profiles).

Run registered before it starts (mesh, step, simulated time, expected wall time). Estimate at scoping: about 60 x 200
cells over the column, a step of 2e-3 to 5e-3 s set by the flow Courant number, 30 to 45 s simulated (spin-up plus the
15 s averaging window of the experiment), so 6000 to 22000 steps; the expected wall time is not known to better than
10 to 60 min on 4 threads. Part A first measures the cost of 200 steps (registered as a probe, not a check) and scales
it; if the full run is expected above 30 min on 4 threads it stops and reports, for the lead to schedule.

### Part B: what it does

Reads the paper (sections 2 to 4, Fig. 1 and Fig. 8), records the geometry, the sigma definition and the values read
off Fig. 8 with the reading method and its resolution. Models the axisymmetric venturi either as a thin wedge (one cell
in the azimuth, a 3-D mesh made by `warp` of a planar box, symmetry planes on the sides) if the host runs it correctly,
checked first by registered code-verification rows (uniform flow and pipe Poiseuille flow on the wedge), or else as
the 3-D O-grid duct (`circular_duct_ogrid` plus `warp`). Registers the trend check (the cavity length grows as sigma
falls, over the sigma values run) and a magnitude check of l/d against the values read, each with its limit's source.
Expected outcome: partial (laminar host at a throat Reynolds number of order 1e5; the ADR 0056 misses N4 and N5 may
recur).

Runs registered before they start. Estimate at scoping: a wedge of about 300 x 30 cells, a step of 5e-6 to 1e-5 s
(liquid speeds up to 20 to 30 m/s at collapse were seen in ADR 0056, addendum item 4), four sigma values of at least
five shedding cycles each (46 to 189 Hz in the paper's x-t examples, so 0.03 to 0.11 s per value), so 10000 to 20000
steps per value with the inner cavitation iterations. Expected above 30 min on 4 threads in total; the 3-D O-grid
fallback is expected to take hours. **This run is for the lead to schedule.** Part B does the reading, the
registration, the mesh, the code-verification rows and a probe of 200 steps, then stops and reports the expected wall
time; it does not start the validation runs before the lead's word.

## Common to both parts

Local runs: release, one at a time, `CARGO_BUILD_JOBS=2`, own `CARGO_TARGET_DIR` in the part's scratch folder; wall
times measured on 4 threads. Hosted gate: one full gate on GitHub per part (`gate/<part branch>`, windows-latest,
shards=4), dispatched once after the local runs; base run 49802544622 at c7260ba40 (the latest completed Windows gate
of main at or before 5e699d995; all four shards failed: the part names the base's failed tests from its artifacts).
The part hands back WAITING ON GATE while the run is in progress.

## Out of scope

- A full multi-fluid (two-fluid) Euler-Euler model with per-phase momentum and the interphase force catalogue (drag,
  lift, wall lubrication, virtual mass, turbulent dispersion), granular theory, wall boiling, free-surface damping:
  named in the title and the gap, not in the acceptance (question 4).
- Turbulence in the multiphase host (question 5).
- The ADR 0056 known misses N3, N4, N4', N5 and the bitwise tree equality: diagnosis follow-ups, not acceptance.
- The case-tree wiring of new options (library-level checks; a part that adds a case key says which inventory rows it
  would add, and does not edit the Studio inventory golden).

## Questions for the maintainer

1. Clause 1 source. The open data set found is an airlift bubble column (riser profiles, CC0). (a) accept its riser
   profile as the bubble-column clause; (b) the maintainer names or saves a plain-column data set (for example Becker
   et al. 1994), and clause 1 waits. Recommended: (a); it is the only open, licence-free profile found with numbers in
   cells.
2. Clause 2 values come from a figure (Jahangir et al. 2018, Fig. 8). (a) accept values read off the figure, with the
   reading resolution recorded and used in the limit; (b) wait for a tabulated source (for example the authors' data
   or Leroux et al. 2001 once readable). Recommended: (a); the clause asks for a trend.
3. The venturi validation runs are expected above 30 min on 4 threads: when may the lead schedule them (and on how
   many threads)? Recommended: overnight, one at a time, after part B's probe.
4. The title's full Euler-Euler model is not in the acceptance. (a) a new item (number from F-1209) for a two-fluid
   solver with the interphase force catalogue, its acceptance against a published pipe or column profile; (b) widen
   F-127's acceptance; (c) take it out of F-127's title. Recommended: (a).
5. All multiphase runs are laminar, while both experiments are turbulent. (a) record it as a stated limitation of the
   parts; (b) a new item for turbulence in the multiphase host before clause 1 and 2 count. Recommended: (a) now, (b)
   proposed as a follow-up if the parts miss for that reason.
