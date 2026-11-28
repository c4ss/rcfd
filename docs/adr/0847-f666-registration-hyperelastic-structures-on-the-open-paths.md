# ADR 0847: F-666 registration: hyperelastic structural elements on the paths opened by default

Status: **REGISTERED 2026-11-28, written before any code of F-666 under this registration and before any run of its
checks.** Before this text no library or test code of this registration was written and nothing was compiled or run:
the files under "What was read" were read and the arithmetic below was done by hand. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f666-hyper-structures-open-paths.md` ([the brief](briefs/f666-hyper-structures-open-paths.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch
`f666-hyper-structures-open-paths`, at the brief's commit f9e2d16f. Scratch folder
`E:/projects/cfd/w49i-work/f666-hyper-structures-open-paths-scratch`. This is a further registration of roadmap item
F-666; its parents are [ADR 0593](0593-f666-registration-hyperelastic-structural-elements-on-the-cyclic-rotating-cms-and-mpc-paths.md)
(the four paths with the setting) and [ADR 0746](0746-f666-registration-hyperelastic-structural-elements-by-default.md)
(the default lift).

## The item

The acceptance of F-666 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. With a neo-Hookean material on Beam2 and Shell4 elements, the cyclic, rotating, cms and mpc-transformation paths give the results of the isotropic twin of the same small-strain moduli within 1e-10; on the maintainer's approval the refusal of ADR 0555 D3 on structural elements is lifted by default with RF1 retired as a record and its copy accepting.

Its gap, which this registration answers: "Not checked: paths that were never run with a hyperelastic structural element,
even with the setting, are open by default since ADR 0746 (whirl, Campbell, full rotor, cms assembly, beam warping); a
check of each against the isotropic twin is a further registration of this item. rotating.rs still copies the setting,
now without effect, with a stale comment." The lead's decision of 2026-11-28 in the brief: one registration, the five
paths against the twin within `1e-10`, the copy in `rotating.rs` removed with the defaults bit-identical.

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0746 in full (D1 to D4, the checks, Addendum 1, "What is not covered");
ADR 0593 in full (the audit, D2 to D4, arithmetic 1 to 3, Amendment 1 with D5, the mutations); the roadmap entry of
F-666 (by a script). Library at f9e2d16f: `rotating.rs` lines 160 to 445 (`RotatingOptions`, `unit_centrifugal_model` 343
to 380, `RotatingPart::new` 385, `with_unit_prestress`), 590 to 830 (`campbell` 601, `CampbellTable`, `ModeTrack`), 1060
to 1135 (the free-sector copy at 1071, `CyclicCampbell`), the public functions of `RotatingSector`; `rotating/whirl.rs`
lines 1 to 200 (`coriolis_matrix`, `coriolis_matrix_with_shells`, `coriolis_assembly`, `WhirlMode`, `WhirlModes`), 700
to 910 (`RotatingPart::coriolis` 715, `whirl_modes` 731, `whirl_campbell` 881, `RotatingSector::whirl_modes` 909), 1155
to 1180 and 1395 to 1420 (`WhirlCampbell`, `CyclicWhirlCampbell`); `rotating/whirl/state.rs` 60 to 135 and 720 to 760
(`StateWhirl`, `whirl_state` 732); `cyclic.rs` 774 to 800 (`SectorMode`, `HarmonicModes`), 1036 to 1330 (`FullRotor`,
`expand` 1072, `full_rotor` 1216); `cms.rs` 351 to 367 (`check_model`), the public functions, 1200 to 1330 (`Assembly`,
`new` 1218, `eigen` 1325); `cms/superelement.rs` 1 to 80 and its public functions (`new` 166, `add_part` 190,
`solve_static` 377, `modal_analysis` 393); `beam_warping.rs` 1 to 75 (the module doc), 470 to 530, 760 to 900 (`layout`
with RF1 to RF3, `entry_checks` 880), 1200 to 1240 (`buckling_factors` 1230), 1360 to 1370, 1490 to 1560 (`solve_static`
1554), 1765 to 1830 (`modal_analysis` 1795); `beam.rs` 240 to 300, 750 to 900 (`moduli`, `local_stiffness`, `local_mass`,
`field_rows`, `local_spin_softening_mass`, `local_coriolis`, `model_coriolis`); `shell.rs` 55 to 65, 297 to 304, 945 to
967; `material.rs` 505 to 516 (`structural_young_poisson`); `mat_hyper.rs` 47 to 59; `model.rs` 990 to 998 and 1124 to
1138 (the field, the getter, the setter); `element.rs` 463 to 473. Tests: `sa_hyper_structures.rs` in full;
`sa_hyper_structures_default_adr0746.rs` (the head, `Checks`, the materials, the builders, the measures, the path rows,
the rotating sector row, the wheel module) and its mutation patch; `sa_cyclic_beams_default_adr0744.rs` (the list of
functions); `sa_beam_warping_f626.rs` 1 to 120; `sa_cms.rs` 200 to 250; `sa_superelement.rs` 1 to 30 and 250 to 330.
Searches of `crates/rcfd-fem/src`: every reader of `hyperelastic_structures`; every `material.<method>(` and
`Material::` on the five paths; every caller of `structural_young_poisson`, `beam::moduli`, `shell::moduli` and
`field_rows`; the mutation patches that touch `rotating.rs` (none). About 330 000 bytes.

## Audit of the five paths (before any code)

Where the paths read the material. A search of `rotating.rs`, `rotating/whirl.rs`, `rotating/whirl/*`, `cms.rs`,
`cms/superelement.rs` and `beam_warping.rs` for a method call on a material finds only `density()` (rotating.rs 132,
whirl.rs 94 and 99, beam_warping.rs 1365) and one `material.clone()` (rotating.rs 363, the copy). Every elastic constant
of a Beam2, Shell4 or Shell3 element is read through `Material::structural_young_poisson` (material.rs 510), which for
`Material::Hyperelastic` returns `mat_hyper::small_strain_young_poisson` and otherwise `(youngs_modulus(),
poisson_ratio())`: by `beam::moduli` (beam.rs 244; callers `local_stiffness` 274, `local_mass` 293, 450, 477,
`axial_force` 752, `field_rows` 759) and `shell::moduli` (shell.rs 301; Shell3 through `shell::model_section`), and by
`beam_warping::local_stiffness` (beam_warping.rs 480) through `beam::moduli`. `field_rows` is called by the spin
softening mass (beam.rs 794), the beam Coriolis matrix (847) and the centrifugal load (955). The shell Coriolis matrices
read the density and the thickness only (shell.rs 957 to 966, `shell3::element_coriolis`). `youngs_modulus()` is called
outside `material.rs` and the `mat_*` files only in `model.rs` 468 (the getter itself) and `rotor.rs` 542 (the rotor
shaft, which refuses a non-isotropic material, key `material`; not one of the five paths).

| Path | Entry points (file, line) | Beam2 | Shell4, Shell3 |
|---|---|---|---|
| whirl | `RotatingPart::whirl_modes` (rotating/whirl.rs 731), `RotatingPart::whirl_state` (rotating/whirl/state.rs 732), `RotatingSector::whirl_modes` (rotating/whirl.rs 909); the matrix by `RotatingPart::coriolis` (rotating/whirl.rs 715) | part: with `RotatingOptions::beams` (ADR 0598), refused without it by the solid-routine placeholder (beam.rs 51) for every material; sector: with `CyclicOptions::shells` (ADR 0799) | part: with `RotatingOptions::shells` (ADR 0561), refused without it by the placeholder (shell.rs 60) for every material; sector: with `CyclicOptions::shells` |
| Campbell | `RotatingPart::campbell` (rotating.rs 601), `RotatingPart::whirl_campbell` (rotating/whirl.rs 881), `RotatingSector::campbell` (rotating.rs 1464), `RotatingSector::whirl_campbell` (rotating/whirl.rs 1080) | taken as `RotatingPart::new` takes it (ADR 0593); the whirl tables as the whirl row | taken; the whirl tables as the whirl row |
| full rotor | `cyclic::full_rotor` (cyclic.rs 1216), `FullRotor::expand` (cyclic.rs 1072); the full model then on the linear paths | with `CyclicOptions::shells` (ADR 0601, ADR 0799) | with `CyclicOptions::shells` (ADR 0561) |
| cms assembly | `cms::Assembly::new` (cms.rs 1218), `Assembly::eigen` (cms.rs 1325); `SuperelementModel::new` (cms/superelement.rs 166), `add_part` (190), `solve_static` (377), `modal_analysis` (393) | the parts of `cms::reduce` (taken, ADR 0593); the host by `stiffness_with_materials` | the same |
| beam warping | `beam_warping::solve_static` (beam_warping.rs 1554), `modal_analysis` (1795), `buckling_factors` (1230); entry `entry_checks` (880), `layout` (RF1 to RF3) | the element of a warping block | taken as blocks outside the warping blocks that share no node with them (RF2); a shell block named as a warping block is refused (RF1, "only a beam takes the warping unknown") for every material |

`full_rotor` and `FullRotor::expand` read no material: the mesh is copied and a sector mode expanded by rotations and
phases. The material reaches the full-rotor path through the sector modes that are expanded and through the full
model built on the copied mesh. `Assembly::new` reads no material: it adds the dense matrices of the parts.

So no path refuses a Beam2, Shell4 or Shell3 element because its material is hyperelastic, and on each path the
hyperelastic model and its twin build every element matrix from the same `(E, nu)` (the same expression on the same
`(G, K)`, `mat_hyper.rs` 55 to 59, as the test's twin) and the same density. No library change is needed for the five
paths; none is made. The refusals for every material (the whirl of a part without its options, a shell block as a
warping block) are registered below as rows that compare the two outcomes, not changed.

**The copy in `rotating.rs`.** `unit_centrifugal_model` (rotating.rs 343) builds the model of the unit centrifugal
pre-stress, and its lines 345 and 346 are the comment "ADR 0593 D5: the copy keeps the opt-in of ADR 0584 D1 (default
false, the copy of before)." and `copy.set_hyperelastic_structures(model.hyperelastic_structures());`. Since ADR 0746 D2
the field is read by no path: the only reader of `hyperelastic_structures` in the library is this line (a search of
`crates/rcfd-fem/src`, and of the whole workspace for the getter). The copy is local to `RotatingPart::new` (rotating.rs
389) and `free_sector_unit_static` (rotating.rs 1071): it is solved and dropped, and neither `Prestress` nor
`RotatingPart` keeps it. Removing the two lines therefore changes no result of any model, with or without the setting.

## Design

**D1 (the cleanup).** Lines 345 and 346 of `rotating.rs` are removed; nothing else of the library changes. The other
copied settings and their comments stay.

**D2 (materials).** As ADR 0593 D2 and ADR 0746: NHc `neo_hookean(1e6, 1e7)`, density 1000, by default (the setter is
never called); its twin `isotropic_elastic(9 K G / s, (3K - 2G) / (2 s), 1000, 0)`, `(G, K) = small_strain_moduli`, `s =
3K + G`, written out in the test; the perturbed twin of `neo_hookean(1e6 (1 + 1e-6), 1e7)` for the controls. Only the
neo-Hookean energy (the acceptance names it).

**D3 (set-ups, fixed now).** Copies of `sa_hyper_structures_default_adr0746.rs`: Beam B (10 Beam2 elements along `x`,
`L = 1`, `rectangle_section(0.05, 0.03, 2.6e-7, 5/6)`, orientation `[0, 1, 0]`, clamped at `x0`), the plates P4 and P3
(`[0, 1] x [0, 0.6]`, `10 x 6` cells, `shell(0.01)`, the column `x = 0` clamped), their loads, the frustum sectors Q4
and Q3 (axis `(1, 2, 2)/3`, origin `(0.3, -0.2, 0.5)`, `N = 6`, `CyclicOptions::new().shells(true)`), the wheel sector W
of ADR 0744 (Beam2 ring and spoke, hub clamped, the shells option alone). Modal options everywhere
`ModalOptions::new(n).residual_test(ResidualTest::Backward)` (default tolerance), `n = 6` on a part, `n = 3` per harmonic
on a sector. New set-ups:

- **Rotating options.** `RotatingOptions::new(n).modal(<modal options>)`, both effects on; on the whirl and whirl-table
  rows also `.coriolis(true)`, with `.beams(true)` for Beam B and `.shells(true)` for P4 and P3 (a sector takes neither).
  Axis `z` through the origin for the parts. Speed `Omega = 0.2 sqrt(lambda_1)`, `lambda_1` the lowest eigenvalue at rest
  of the reference model of the row (the twin, or the perturbed twin for a control) by `RotatingPart::modes(0)`; for a
  sector the smallest of the lowest rest eigenvalues of `k = 0 .. 3` (ADR 0593 D3). The Campbell speeds `[0, Omega / 2,
  Omega]`; the sector tables for the harmonics `[0, 1, 2, 3]`.
- **Full rotor.** `full_rotor` of the unloaded sector (Q4, Q3, W). The full model: `SolidModel::new` of the full mesh, the
  material on the element set `all`, the six components of `clamp` (Q) or `hub` (W) held; the full model is built twice,
  with NHc and with the twin, on the full mesh of the hyperelastic sector. Measured: `modal_analysis` of the full model
  (6 modes) and the expansion by `FullRotor::expand` of every mode of `modal_analysis_harmonic` of the sector at `k = 0`
  and `k = 3`, each sector with its own full rotor and the full model's numbering.
- **cms assembly.** Beam B cut at `x = 0.5` into half A (nodes `x = 0 .. 0.5`, clamped at `x = 0`, interface node set
  `xr` at `x = 0.5`, gravity) and half B (nodes `x = 0.5 .. 1`, interface `xl` at `x = 0.5`, no support, at `x = 1` the
  force `[0.1, 0.2, 0.3]` and the moment `[0.01, 0.02, 0.03]`, gravity); the plates the same, cut at the column `x = 0.5`
  (half A columns 0 to 5 with the column `x = 0` clamped, half B columns 5 to 10, the corner loads of P4 at `(1, 0.6)`).
  Gravity `[0, 0, -9.81]`. Assembly: `Assembly::new(vec![reduce(A, "xr", 4 modes), reduce(B, "xl", 4 modes)])`.
  Superelement: the host is half A, the part `reduce(B, "xl", 4 modes)` attached by `add_part`.
- **Beam warping.** Beam Bw: 10 Beam2 elements along `x`, `L = 1`, the section and warping section of
  `WarpingSection::doubly_symmetric_i(0.1, 0.01, 0.18, 0.006, 5/6)`, orientation `[0, 1, 0]`, `Warping::new().block(0,
  <warping section>).restrain("x0")`, clamped at `x0`; static loads at `xl` the force `[0.1, 0.2, 0.3]`, the moment
  `[0.01, 0.02, 0.03]`, gravity. Buckling: Bw as the fork of `sa_beam_warping_f626.rs` (components 0 to 3 held at `x0`,
  1 to 3 at `xl`, the warping free), the pre-stress `Prestress::from_static` of the six-unknown `solve_static` with the
  force `[-1, 0, 0]` at `xl`, `BucklingOptions::new(2)`. The mixed models Bw-P4, Bw-P3: Bw and the plate P4 or P3
  translated to `z = 1` in one mesh (block 0 the beam, block 1 the plate, no shared node, the element set `all` over
  both), the plate's column `x = 0` clamped, the loads of Bw and gravity; the warping block is block 0.

**D4 (measures).** As ADR 0593 D4: `e_u = max |a_i - b_i| / max |b_i|`; `e_lambda = max |lambda_h / lambda_t - 1|`;
`e_phi` the sign-aligned shape difference of ADR 0584, on a part and on the single harmonics `k = 0, 3` only. New:
`e_omega = max |omega_h / omega_t - 1|` over the whirl modes; `e_kappa = max |kappa_h - kappa_t|` (absolute: `kappa` lies
in `[-1, 1]`); `e_w = max_k e_u(re ++ im)` the whirl shape difference, without sign alignment (a whirl mode is normalised
with its entry of largest modulus real and positive); `e_s` the `e_u` of the state eigenvalues `[Re s, Im s]`
flattened; on a Campbell table `e_lambda` over every (track, speed) with a value, the same tracks having values at the
same speeds, and `e_mac = max |mac_h - mac_t|` (absolute). A non-finite value, an error where a result is expected, a
loss of stiffness or a length that differs is a miss.

**D5 (one test file).** `crates/rcfd-fem/tests/sa_hyper_structures_open_paths_adr0847.rs` (header: ADR 0847, F-666),
its builders copied as listed, one test per row group below, and the committed mutation patch beside it.

## Arithmetic (by hand)

1. **Expected difference.** By the audit both models of a row build every element matrix, load and constraint row from
   the same bits and every path runs the same operations in the same order: expected 0 on every row, as ADR 0584, ADR
   0593 and ADR 0746 measured on every row. Should an ulp differ, the bound of ADR 0593 arithmetic 1 (`<= 1e-13` on these
   small models) is the estimate; the dense whirl and state solvers on at most 420 reduced unknowns (P4: 77 nodes, 7
   clamped, six components) keep it. Limits `1e-10` (the acceptance).
2. **Sizes.** The largest dense problems: the whirl of P4 and P3 (420 unknowns, below `MAX_WHIRL_UNKNOWNS = 1500`), the
   state matrix of P4 and P3 (840), the full rotors (Q4: 6 copies of 12 nodes less the 4 shared boundary nodes per copy,
   48 nodes; W: 6 x 6 + 1 = 37 nodes), the cms halves (at most 42 nodes). Seconds in release; no heavy run.
3. **Controls.** As ADR 0593 arithmetic 3: `G (1 + 1e-6)` changes `E` by `0.97e-6` and `nu` by `-4.7e-8`; displacements,
   eigenvalues and stiffness blocks by `~5e-7 .. 1e-6` (measured `9.4e-7 .. 1.0e-6` in ADR 0593 and ADR 0746); a whirl
   frequency `omega ~ sqrt(lambda)` by about half of that, `~5e-7`. Limit `> 1e-8` on each.

## Checks

Limits `1e-10` are the acceptance of F-666; exact limits are the tolerance table's row "Bit-identity of default output"
([tolerances](../process/tolerances.md)); the control limit `1e-8` is that of ADR 0593 (its controls C). Margins as ADR
0746 wrote them: the limit over the bound `1e-13`.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| WH | whirl of a part by default against the twin at `Omega`: Beam B (`beams`), P4, P3 (`shells`), `whirl_modes`: `e_omega`, `e_kappa`, `e_w`; `whirl_state`: `e_s` | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| WS | whirl of a sector by default: Q4, Q3, W, `RotatingSector::whirl_modes(k, Omega)`, `k = 0 .. 3`: `e_omega`, `e_kappa` (every `k`), `e_w` (`k = 0, 3`) | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| CA | Campbell of a part by default: Beam B, P4, P3, `campbell` (no Coriolis): `e_lambda`, `e_mac`; `whirl_campbell` (the options of WH): `e_lambda`, `e_mac` of its table and `e_kappa` of its whirl numbers | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| CS | Campbell of a sector by default: Q4, Q3, W, `RotatingSector::campbell` and `whirl_campbell`, `k = 0 .. 3`: `e_lambda` and `e_mac` of each family's table; of the whirl families also `e_kappa` and the `e_lambda` measure on the stationary frequencies | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| FR | full rotor by default: Q4, Q3, W: the full model's `modal_analysis` `e_lambda`; the expanded sector modes of `k = 0` and `k = 3`, `e_u` per mode | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| AS | cms assembly by default: Beam B, P4, P3 halves: `Assembly` `stiffness()`, `mass()`, `load()` `e_u`; `eigen()` `e_lambda` | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| SE | superelement by default: Beam B, P4, P3: `solve_static` coordinates and host displacement `e_u`; `modal_analysis` (6 modes) `e_lambda` and the `e_phi` of its vectors | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| BW | beam warping by default: Bw `solve_static` `e_u` (every equation, the warping ones included); `modal_analysis` (6 modes) `e_lambda`, `e_phi`; the fork's `buckling_factors` (2) `e_lambda`; Bw-P4 and Bw-P3 `solve_static` `e_u` and `modal_analysis` `e_lambda`, `e_phi` | `<= 1e-10` each | acceptance of F-666 | 0 (`<= 1e-13`) | 1000 | code verification |
| N | refusals for every material, compared: the whirl of Beam B without `beams` and of P4 without `shells` (`whirl_modes` at `Omega` with the Coriolis matrix); Bw-P4 with block 1 named as the warping block (`solve_static`): the hyperelastic model and the twin both refused, with the same error text, which does not name the hyperelastic material | holds (4 rows) | the audit (ADR 0561, ADR 0598, ADR 0546 RF1) | holds | 1 | code verification (negative control) |
| C | the comparison sees a wrong twin, by default against the perturbed twin: WH Beam B `e_omega`; CA P4 `campbell` `e_lambda`; FR Q4 full `e_lambda`; AS Beam B `e_u` of `stiffness()`; BW Bw static `e_u` | `> 1e-8` each | ADR 0593 (controls C) | `5e-7 .. 1e-6` | 50 | code verification (negative control) |
| D | D1 made: `crates/rcfd-fem/src/rotating.rs` contains no `hyperelastic_structures` (read by the test with `include_str!`), and Beam B by default against Beam B with `set_hyperelastic_structures(true)`: the bits of `whirl_modes` at `Omega` (every `omega`, `kappa`, `re`, `im`) and of `campbell` (every eigenvalue) | holds; bits equal | D1; tolerance table, "Bit-identity of default output" | holds; equal | 1 | unchanged default output |
| B1 | defaults: `cargo test -p rcfd-fem --release --lib` and the existing test files that run the changed function: `sa_hyper_structures_default_adr0746` (its E rows: the setting against the default on the rotating paths), `sa_hyper_structures_f666` (the rotating rows with the setting), `si_rotating`, `sa_geometric_struct`, `sa_free_sector_prestress_f680` (the copy at rotating.rs 1071) | 0 failures | rule 7; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B2 | defaults, the rotating bit records: `sa_geometric_struct_bits`, `sa_ortho_rotating_default_bits`, `sa_rotating_cyclic_shells_default_bits`, `sa_gyro_default_bits`, `sa_gyro_sector_default_bits` | 0 failures | tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B3 | defaults: `cargo test -p rcfd-api --release --test baseline_hashes` (`rotating.rs` is a shared solver file) | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the acceptance claims agreement with the isotropic twin computed by the same code, not
with a measured case.

The registered run of the new file is `cargo test -p rcfd-fem --release --test sa_hyper_structures_open_paths_adr0847 --
--test-threads=1 --nocapture`, once. Then B1, B2 and B3 once each, then the checks of rule 7.

### Negative controls and planned mutations

Controls: C (a twin wrong by `1e-6` is seen on each path), N (the refusals for every material stay the same for both
materials). Mutations, each on a scratch copy of the tree with its own target directory, the new file run once for
each:

| Id | Mutation | Must be caught by |
|---|---|---|
| Z1 | `mat_hyper::small_strain_young_poisson`: `9 K G / s` -> `9 K G / (3K + 2G)` | every row WH, WS, CA, CS, FR, AS, SE, BW; not D (both of its models are hyperelastic) |
| Z2 | `beam::field_rows`: `moduli(material)` -> `(material.youngs_modulus(), material.youngs_modulus() / (2.0 * (1.0 + material.poisson_ratio())))` (NaN for the hyperelastic material) | the Beam2 rows on the rotating paths: WH Beam B, WS W, CA Beam B, CS W, C (WH Beam B); not the shell rows, not FR, AS, SE, BW |
| Z3 (committed, rule 16) | `beam_warping::local_stiffness`: `beam::moduli(material)` -> the getters as Z2. Patch `crates/rcfd-fem/tests/sa_hyper_structures_open_paths_adr0847.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_hyper_structures_open_paths_adr0847 bw_` | BW (every row) and C's BW row; no other row |
| Z4 | `shell::moduli`: `material.structural_young_poisson()` -> `(material.youngs_modulus(), material.poisson_ratio())` | every shell row (P4, P3, Q4, Q3, Bw-P4, Bw-P3) of WH, WS, CA, CS, FR, AS, SE, BW, and C's CA and FR rows; not the rows of Beam B, W and Bw alone |

The cleanup D1 has no mutation that a check can catch: the copied value is read by nothing (the audit), so putting the
line back, or setting `true` on the copy, is an equivalent mutation; D's source row is its check, and B1 to B3 show that
nothing changed.

## Size

Size (agent): done; 0; 0; 0; 330000

## Decision rule

- **done** for F-666: every row WH to B3 is met in its one registered run (each path gives the twin's results within
  `1e-10` for each element it takes, and the refusals of N are the same for both materials), the copy in `rotating.rs`
  is gone with the defaults bit-identical (D, B1 to B3), and each of Z1 to Z4 is caught as registered.
- **partial**: a row is missed (recorded by rule 2 as a `*_known_miss` record with its limit) or not run, or a mutation
  escapes. A path whose result differs from the twin is an open question for the maintainer, not fixed here.
- **todo**: the cleanup cannot be made without a changed default result, a changed registered hash or an edit of a golden
  or a hash table; the work then stops and is reported.

## What is not covered

- The rotor shaft (`rotor.rs`), the corotated shells, the hyperelastic ply, the fracture functions and the other refusals
  of a hyperelastic material that ADR 0746 lists: unchanged.
- The sparse whirl solvers (`WhirlSolver::Sparse`, `whirl_state_sparse`), the split modes of a sector, the whirl
  stability tables and the nodal springs of a rotating part: they run the same matrices through other eigensolvers; not
  run.
- The harmonic and transient paths of beam warping and of the superelement, the warping pre-stress of the warping static
  solve and the load heights: the same element matrices; not run.
- Large rotations and finite strain of beams and shells (the linearised material is the small-strain tangent).
- The Mooney-Rivlin energy (run with the setting by ADR 0584 through the same functions).

## Amendment 1 (2026-11-28, written and committed before the test code and before any run)

Row N of the table of checks gives its limit as "holds (4 rows)" and lists three comparisons: the whirl of Beam B
without `beams`, the whirl of P4 without `shells`, and Bw-P4 with block 1 named as the warping block. The count is a
slip of the registration: row N has those three comparisons, each with the limit "holds", and no fourth is added. No
other check, limit, set-up or mutation changes.

## Addendum 1: results (2026-11-28)

Built as registered: the registration 03cd099e, Amendment 1 f81fd07d, then the code and the tests f37dd535, then the
runs. Library change: the shared solver file `crates/rcfd-fem/src/rotating.rs`, lines 345 and 346 of f9e2d16f removed
(the comment of ADR 0593 D5 and `copy.set_hyperelastic_structures(model.hyperelastic_structures());`), nothing else.
New test file `crates/rcfd-fem/tests/sa_hyper_structures_open_paths_adr0847.rs` (11 tests) and its mutation patch. All
runs in the release profile, each registered run made once; logs `run1.log`, `b1b2.log`, `b3.log`, `mutations.log` and
`mutation-Z1.log` to `mutation-Z4.log` in the scratch folder.

The registered run (`cargo test -p rcfd-fem --release --test sa_hyper_structures_open_paths_adr0847 --
--test-threads=1 --nocapture`): 11 passed, 0 failed, 13.2 s.

| # | Limit | Measured | Met |
|---|---|---|---|
| WH | `<= 1e-10` each | 12 rows (Beam B, P4, P3: `e_omega`, `e_kappa`, `e_w`, state `e_s`), each 0; no loss of stiffness. Omega 0.32788 rad/s (B), 0.11712 (P4), 0.11702 (P3) | yes |
| WS | `<= 1e-10` each | 30 rows (Q4, Q3, W, `k = 0 .. 3`), each 0. Omega 6.1786 rad/s (Q4), 6.1440 (Q3), 0.28921 (W) | yes |
| CA | `<= 1e-10` each | 15 rows (B, P4, P3: `campbell` `e_lambda`, `e_mac`; `whirl_campbell` `e_lambda`, `e_mac`, `e_kappa`), each 0 | yes |
| CS | `<= 1e-10` each | 63 rows (Q4, Q3, W: both tables per `k = 0 .. 3`, the stationary frequencies), each 0 | yes |
| FR | `<= 1e-10` each | 9 rows (Q4, Q3, W: full `e_lambda`, expanded `k = 0` and `k = 3` `e_u`), each 0; full meshes of 48, 48 and 36 nodes | yes |
| AS | `<= 1e-10` each | 12 rows (B, P4, P3: stiffness, mass, load `e_u`, eigen `e_lambda`), each 0; 14, 50 and 50 unknowns | yes |
| SE | `<= 1e-10` each | 12 rows (B, P4, P3: coordinates and host displacement `e_u`, `e_lambda`, `e_phi`), each 0 | yes |
| BW | `<= 1e-10` each | 10 rows (Bw static, modes `e_lambda`, `e_phi`, buckling; Bw-P4 and Bw-P3 static and modes), each 0; buckling factors 46.9808 and 69.4290, equal to the last bit | yes |
| N | holds (3 rows) | the whirl of Beam B without `beams` and of P4 without `shells`: both models refused with the same text, an `Element` error of element 0 with the source `NotYetSupported { item: "element kind", variant: "Beam2" }` (or `"Shell4"`), location "element routines"; Bw-P4 with block 1 as the warping block: both `InvalidValue { key: "warping" }`, "block 1 is not a Beam2 block with a Beam property: only a beam takes the warping unknown" | yes |
| C | `> 1e-8` each | C-WH-B `e_omega` 5.00e-7, C-CA-P4 `e_lambda` 9.86e-7, C-FR-Q4 `e_lambda` 9.88e-7, C-AS-B stiffness `e_u` 1.00e-6, C-BW-Bw static `e_u` 9.68e-7 | yes |
| D | holds; bits equal | `rotating.rs` names no `hyperelastic_structures`; `whirl_modes` at Omega (804 values) and `campbell` (18 eigenvalues) equal in bits between the default and `set_hyperelastic_structures(true)` | yes |
| B1 | 0 failures | `--lib` 17 passed (1 ignored before); `sa_hyper_structures_default_adr0746` 14; `sa_hyper_structures_f666` 9 (5 ignored before); `si_rotating` 9 (1 ignored before); `sa_geometric_struct` 9 (2 ignored before); `sa_free_sector_prestress_f680` 5 | yes |
| B2 | 0 failures | `sa_geometric_struct_bits` 1, `sa_ortho_rotating_default_bits` 1, `sa_rotating_cyclic_shells_default_bits` 1, `sa_gyro_default_bits` 1 (1 ignored before), `sa_gyro_sector_default_bits` 1 (1 ignored before) | yes |
| B3 | pass | `baseline_hashes`: 3 passed, 1 ignored (as before) | yes |

All 163 acceptance rows are exactly 0, as arithmetic 1 expected. The controls lie at `5.0e-7 .. 1.0e-6`, as arithmetic
3 estimated (the whirl frequency moves by half the eigenvalue change).

### Mutations (scratch copy of f37dd535, target directory `mut-target`, the new file run once for each)

| Id | Registered to be caught by | Caught by |
|---|---|---|
| Z1, `E = 9KG/(3K + 2G)` | every row WH to BW; not D | the 8 acceptance tests fail (152 rows missed); D, N and C pass, as registered |
| Z2, `field_rows` on the getters | WH B, WS W, CA B, CS W, C-WH-B; not the shell rows, FR, AS, SE, BW | those rows, and also D (both of its models are hyperelastic and the beam pre-stress is not finite) and N-WH-B (the hyperelastic part is refused before the Coriolis matrix, with another text); 7 tests fail; the shell rows, FR, AS, SE and BW pass |
| Z3 (committed), `beam_warping::local_stiffness` on the getters | BW and C-BW only | BW (all five set-ups) and C-BW-Bw; 2 tests fail, the other 9 pass |
| Z4, `shell::moduli` on the getters | every shell row, C-CA, C-FR; not Beam B, W or Bw alone | those rows (22 rows missed), and also N-WH-P4 (refused for the non-finite pre-stress before the Coriolis matrix); 10 tests fail; no row of Beam B, W or Bw alone is missed |

Four of four caught. The committed patch `crates/rcfd-fem/tests/sa_hyper_structures_open_paths_adr0847.mutation.patch`
is Z3 with `--target-dir target/mutation`; it and the 99 committed patches of the repository apply to this tree
(`git apply --check`).

### Deviations

1. Amendment 1: row N has three comparisons; "(4 rows)" of the table was a slip, corrected before the code.
2. Z2 and Z4 were also caught by rows not named for them (D, N). Every registered row was caught, and no row registered
   as one that must not catch a mutation caught it.
3. D's speed is taken from the hyperelastic part (its row has no twin).

### Not run, not done

- What "What is not covered" lists.
- The whole workspace suite and the other integration tests of `rcfd-fem` (the lead's gate); `npm test` (no Studio file
  touched).

### Size

Size (agent): done; 0; 0; 0; about 380000

### Decision

By the registered rule: **done**. Every row WH to B3 is met in its one registered run: the whirl, Campbell, full-rotor,
cms-assembly and superelement, and beam-warping paths give the results of the isotropic twin with difference exactly 0
(limit `1e-10`) for each element they take (Beam2, Shell4, Shell3), the refusals for every material are the same for
both materials, the copy of the setting in `rotating.rs` is gone with the defaults bit-identical (D, B1 to B3), and four
of four mutations are caught. This registration needed no library fix beyond its registered cleanup.

## Open questions for the maintainer

None. The paths of "What is not covered" (the sparse whirl solvers, the split modes, the harmonic and transient paths of
beam warping and of the superelement) read the same element matrices; whether they need their own check is the lead's
call when the item is closed.

## For the lead: roadmap entries

Status proposed for F-666: done.

> ADR 0847, 2026-11-28, done: by default a neo-Hookean material on Beam2, Shell4 and Shell3 gives the isotropic twin with difference exactly 0 (limit 1e-10, 163 rows) on the whirl (part and sector, whirl modes and state), the Campbell tables (part and sector, with and without Coriolis), the full rotor (full modes, expanded sector modes), the cms assembly and superelement, and beam warping (static, modes, buckling, with shells beside); the twin with G (1 + 1e-6) is seen at 5.0e-7 to 1.0e-6; the copy of the setting in rotating.rs is removed with the baseline hashes and five rotating bit records unchanged; four of four mutations caught.

No gap and no follow-up item are proposed. The same entries are in `docs/roadmap/proposals/0847-F-666.json`.

## Addendum 2: the checks of rule 7 (2026-11-28)

`cargo clippy -p rcfd-fem --all-targets -- -D warnings`, first run after the registered run: one error in the new test
file, `clippy::single_match` in `n_refusals_for_every_material` (a `match` on `part_speed` with an empty `None` arm).
It was rewritten as the equivalent `if let` (the same call on `Some`, nothing on `None`); no check, limit, set-up or
measure changed. The registered run was not made again; the test file as committed differs from the one of the
registered run (f37dd535) by that rewrite only. Second clippy run: clean.

Format: `cargo fmt -p rcfd-fem -- --check` cannot run on this machine (os error 206, "The filename or extension is too
long"); `rustfmt --edition 2021 --check` on `crates/rcfd-fem/src/rotating.rs` (with its submodules) and on the new test
file: clean.

`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0847-F-666.json` (it gave "F-666: partial -> done; gap removed; note + 640 characters", exit 0)
and `python scripts/process_report.py --check`: their results are given in the report to the lead; they are run after
this addendum is written, since they read it.

## Answers of the maintainer (2026-11-28), written by the lead

No open questions. On the status rule's earlier clause (ADR 0593's run needed a library fix): this registration needed none beyond its registered cleanup, so the lead takes the item as done by the registered rule. Merged at 62de855f and pushed at aeecf4a5.
