# ADR 1106: F-126 registration: the public compressor case of the acceptance, the NASA Low-Speed Centrifugal Compressor

Status: **REGISTERED 2026-12-16, written before any code of F-126 and before any run of its checks.** Before this text no
file of the repository was written, compiled or run for this work. What was done beforehand, in the scratch folder only,
is listed under "What was read" and "Arithmetic done beforehand". Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f126-public-compressor-case.md` ([the brief](briefs/f126-public-compressor-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f126-public-compressor-case`,
base `862fa34c4` (the brief's commit). Scratch folder `E:/projects/cfd/w49i-work/f126-public-compressor-case-scratch`,
cargo target folder `target` in it, used by this work alone. Parents: [ADR 0055](0055-wave29a-rotor-interfaces-bcs.md)
and [ADR 0059](0059-wave30a-wiring-particles-mixing-plane.md) (the interfaces of F-126),
[ADR 0075](0075-wave34d-rotating-machinery-data-and-mesh-study.md) (the earlier attempt on the FAN-01 fan).

Size (agent): partial; 1; 0; 3; 160000

## The item and this part

The acceptance of F-126, read from `docs/roadmap.json` with a script (the item's record only):

> A public low-speed compressor/rotor case reproduces overall pressure ratio and efficiency within published scatter; mass conserved across the interface

Clauses: **a1** the case is public, low-speed, a compressor or rotor; **a2** its overall pressure ratio is reproduced
within published scatter; **a3** its efficiency is reproduced within published scatter; **a4** mass is conserved across
the interface.

This part (the brief): find the case in the open literature, read its source, record its geometry and numbers in the
validation pack with a fetch script, checksum and licence record, and register the comparison before any run. The brief
foresees that the solver cannot yet run the case; then the case and its limits are registered, everything that does not
need the missing pieces is built, and the pieces the run waits for are reported. That is the outcome expected here: a2,
a3 and a4 are registered with their limits and are **not run** by this registration.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The records of F-126 and F-125 in
`docs/roadmap.json` (with a script). `validation-data/fetch.py` (the option `--manifest`), the entries `nasa-rotor37`,
`hannover-compressor` and `w34d-fan01-fau-eaa-axial-fan` of `validation-data/manifest.json`,
`crates/rcfd-io/src/datapack.rs` lines 100 to 215 (`Manifest::load`, `Manifest::validate`),
`crates/rcfd-io/tests/datapack.rs` lines 1 to 60, the head of `crates/rcfd-api/tests/fan01_validation.rs`, the lines of
ADR 0075 that name F-126, `.github/workflows/gate.yml` in full, the [tolerance table](../process/tolerances.md),
`scripts/process_report.py` section r, the shape check of `scripts/roadmap_proposals.py`, ADR 0055 line 344 and ADR 0059
row MP2 (the mass limits). The mesh generators the case tree knows were listed with `grep` in `crates/rcfd-api/src`:
the bladed one is `axial_fan_sector`; none builds a radial impeller.

## Sources read (2026-12-16)

All three are NASA reports on the NASA Technical Reports Server, distribution PUBLIC, determination
`GOV_PUBLIC_USE_PERMITTED`, no third-party material flagged (the record of each read through
`https://ntrs.nasa.gov/api/citations/<id>`). Each PDF was fetched to the scratch folder (`dl/`), its text layer extracted
with `pdftotext`, and the pages named below rendered to images with `pdftoppm` and read as images. None is a vendor's.

- **S1, the case.** M. D. Hathaway, R. M. Chriss, A. J. Strazisar, J. R. Wood, "Laser Anemometer Measurements of the
  Three-Dimensional Rotor Flow Field in the NASA Low-Speed Centrifugal Compressor", NASA Technical Paper 3527
  (ARL-TR-333), June 1995, NTRS 19950025564,
  `https://ntrs.nasa.gov/api/citations/19950025564/downloads/19950025564.pdf`, 10802363 bytes, SHA-256
  `22a1a982386a1d91ba6a6bf6c50cb8422a9e94f8d45d341bbb4a0236383e0d1c`. Printed page = PDF page less 4. Places used:
  - "Test Rotor", printed page 3: backswept impeller followed by a vaneless diffuser; 20 full blades, backsweep 55
    degrees; inlet diameter 0.870 m, inlet blade height 0.218 m, exit diameter 1.524 m, exit blade height 0.141 m; tip
    clearance a constant 2.54 mm; blade surfaces of straight-line elements from hub to tip; design tip speed 153 m/s.
  - "Test Procedure", printed page 4: the research point is the standard-day corrected 30.0 kg/s at 1862 rpm, near the
    design point; the off-design point is 23.6 kg/s (78.7 percent) at the same speed.
  - "Performance Measurements", printed pages 4 and 6, and equation (1), printed page 6: standard day 288.2 K and
    101 325 N/m2 at the plenum; the overall pressure ratio is the energy average of the spanwise total pressures at
    survey station 2 over the plenum total pressure; the temperature ratio is the mass average; the adiabatic efficiency
    `eta_ad = [(P2/P0)^((gamma-1)/gamma) - 1] / (T2/T0 - 1)`; the torque-based efficiency
    `eta_Gamma = m R gamma T0 [(P2/P0)^((gamma-1)/gamma) - 1] / (N (Gamma - Gamma_tare)(gamma - 1))`, the tare torque
    measured with a bare rotor hub without blades. The exponent of `eta_Gamma` is printed as `gamma/(gamma-1)`; the
    isentropic work needs `(gamma-1)/gamma`, as printed in `eta_ad` beside it, and that is used here. Equation (2): the
    downstream total temperature sensor was broken, the tabulated temperatures are from the Euler work.
  - Table I, printed pages 17 to 22: blade surface coordinates `z`, `r`, `theta_1`, `theta_2` at 75 points on six
    surfaces of revolution from hub to blade tip; its head repeats 20 blades, 55 degrees, 1862 rpm, 30 and 23.6 kg/s,
    clearance 0.254 cm.
  - Table II, printed pages 23 and 24: hub and casing flow path, 75 points, from the spinner to the end of the vaneless
    diffuser at `r` = 137.16 cm.
  - Table VII, printed page 31 (design flow) and Table VIII, printed page 32 (78.7 percent flow): the survey at station 2
    (`r` = 81.280 cm) and the overall numbers. Design: energy-averaged total pressure ratio **1.141**, mass-averaged
    total temperature ratio **1.042**, impeller adiabatic efficiency temperature based **0.922**, torque based
    **0.922**. Off-design: 1.169, 1.050, 0.907, 0.931.
  - Table XIV, printed page 37: probe uncertainties: pressure 68.95 N/m2 (0.0007 of the standard pressure), temperature
    0.6 K (0.0019), flow angle 1.5 degrees, mass flow 0.091 kg/s (0.0030).
  - "Data Uncertainty and Reproducibility", printed pages 10 and 11: the uncertainties of Table XIV are a best estimate
    from precision, bias and repeatability; nonrepeatability is the greatest contributor.
  - Figure 17, printed page 44: the characteristic at 1862 rpm with two uncertainty bars for the efficiency. Read from
    the image rendered at 300 dpi (the axis has 85 pixels per 0.02): the torque-based bar is 42 pixels high, 0.0099 in
    all, half-height **0.005**; the total-temperature-based bar is 166 pixels, 0.039 in all, half-height 0.020. The
    reading is good to about 3 pixels, 0.0007.
- **S2.** M. D. Hathaway, R. M. Chriss, J. R. Wood, A. J. Strazisar, "Experimental and Computational Investigation of the
  NASA Low-Speed Centrifugal Compressor Flow Field", NASA TM-4481, 1993, NTRS 19940012913. Its text was searched for
  computed overall performance; none was found, so it gives no estimate for the rows V1 and V2.
- **S3.** C. A. Wasserbauer, H. F. Weaver, R. G. Senyitko, "NASA Low-Speed Axial Compressor for Fundamental Research",
  NASA TM-4635, 1995, NTRS 19950016775. A description of the facility: design values (980 rpm, 12.3 kg/s, pressure ratio
  1.042), no blade coordinates and no measured overall performance. Not usable as the case.

## The choice of the case (a1)

The NASA Low-Speed Centrifugal Compressor (LSCC) of S1: a public report with the blade and flow path as tables, the
overall pressure ratio and two efficiencies at two flows, and a stated uncertainty. It is low-speed (tip speed
`1862 * 2 pi / 60 * 0.762` = 148.6 m/s at the tested speed), a single rotor followed by a vaneless diffuser, built, in the
report's words, for an axisymmetric outflow boundary of an isolated blade row. Passed over: the axial compressor of S3
(no geometry, no measured performance); NASA rotor 37 (already in the pack as a report; transonic, not low-speed); the
Hannover compressor (the pack records no open upstream); FAN-01 (ADR 0075: a fan whose authors give no uncertainty, so
"published scatter" had to be borrowed from another paper).

## Design

No library code. New files only:

- `validation-data/f126-lscc-manifest.json`: a manifest of the form `rcfd-data-manifest` version 1 with the one dataset
  `f126-nasa-lscc-tp3527`: the licence record, the citation, the report as a fetched file (URL, SHA-256, bytes) and the
  four tables below as in-repository files with their SHA-256. The fetch script is the existing
  `validation-data/fetch.py` with `--manifest validation-data/f126-lscc-manifest.json`; `validation-data/manifest.json`
  is not edited (an existing file of F-125, whose agent adds to the pack at the same time; question 2).
- `validation-data/reference/f126_lscc_overall.csv`: the overall numbers of Tables VII and VIII, the operating points,
  the dimensions of "Test Rotor", the uncertainties of Table XIV and the two bars of Figure 17, one quantity per row with
  its place in S1.
- `validation-data/reference/f126_lscc_blade_table1.csv`: Table I, 6 x 75 rows.
- `validation-data/reference/f126_lscc_flowpath_table2.csv`: Table II, 75 rows.
- `validation-data/reference/f126_lscc_station2_tables7_8.csv`: the surveys of Tables VII and VIII, 22 rows each.
- `crates/rcfd-io/tests/f126_lscc_reference.rs` and its mutation patch: the checks C1 to C5, and the comparison rule of
  V1 to V3 as a function `compare` with the limits below as constants, so that the run that comes later calls a rule that
  was fixed and tested here.
- `docs/reference-data.d/1106-F-126.part`, `docs/roadmap/proposals/1106-F-126.json`.

The transcription. Tables I and II are scanned pages. Their text layer was read with `pdftotext -table`, a row at a time;
a row whose text did not parse as its numbers, and every value a screen flagged, was read from the image of the page.
The files say so in their heads; the pinned report is the authority.

The case, fixed now for the run that comes later:

- geometry: one of 20 passages of the impeller of Table I inside the flow path of Table II, tip clearance 0.254 cm, the
  vaneless diffuser of Table II behind it; the impeller zone rotates at 1862 rpm (194.988 rad/s), the diffuser is
  stationary; the interface between them is a surface of revolution between the blade trailing edge (`r` = 76.2 cm) and
  station 2 (`r` = 81.28 cm);
- fluid and state: air as a perfect gas, `gamma` = 1.4, inlet total pressure 101 325 Pa and total temperature 288.2 K,
  mass flow 30.0 kg/s (1.5 kg/s per passage); adiabatic walls;
- compared quantities: `PR` = the energy average of equation (1) of the total pressure at station 2 over the inlet total
  pressure; `eta` = the torque-based efficiency of equation (1), with the torque of the blade surfaces (the tare of the
  report is the torque of the bare hub); mass imbalance = `|m_up - m_down| / m` over the two sides of the interface.
- the mesh, the turbulence model and the interface kind are fixed by the registration of the run, before it; the limits
  are fixed here and are not theirs to change.

## Limits of the comparison, derived

**V1, pressure ratio: `|PR - 1.141| <= 0.0016`.** "Published scatter" is the stated uncertainty of S1. `PR = P2/P0`, each
pressure uncertain by 0.0007 of the standard pressure (Table XIV): `0.0007 sqrt(1 + 1.141^2)` = 0.00106. The mass flow is
uncertain by 0.091 kg/s, and the slope of the characteristic between the two tabulated points is
`(1.169 - 1.141)/(23.6 - 30.0)` = -0.00438 per kg/s: 0.00040. Root sum of squares 0.00113; the tabulated value is rounded
to three decimals, 0.0005 more: 0.0016.

**V2, efficiency: `|eta - 0.922| <= 0.0055`.** The half-height 0.005 of the torque-based uncertainty bar of Figure 17,
and 0.0005 for the rounding of the tabulated value. The effect of the mass-flow uncertainty,
`0.091 (0.931 - 0.922)/6.4` = 0.0001, is below the reading of the bar and is left out.

**V3, mass: `|m_up - m_down| <= 1e-9 m`**, the limit ADR 0055 registered for the flux closure of the interface (line 344)
and ADR 0059 for the total of row MP2.

The tolerance table has no starting value for agreement with a measured case and leaves it to the maintainer; the limits
of V1 and V2 are therefore also question 1.

## Arithmetic done beforehand

In the scratch folder, before this text: the tables were parsed (`tools/parse_t1.py`, `tools/fix_t1.py`,
`tools/screen_t1.py`), so the estimates of C2 to C4 below are known numbers, not predictions. `eta_ad` of equation (1)
with `gamma` = 1.4: design 0.9144, over the rounding of the two ratios 0.9006 to 0.9286; off-design 0.9125, 0.9009 to
0.9243. Dimensions from the tables: `2 r_casing` at the casing leading edge 0.87024 m; `r_tip - r_hub` at point 1,
0.21788 m; `2 r` of the hub section at point 75, 1.52400 m; `z_hub - z_tip` at point 75, 0.14059 m; clearance at the
inlet `43.51200 - 43.25804` = 0.25396 cm, at the exit `32.45885 - 32.20477` = 0.25408 cm. The screen for single wrong
values in Table I (second difference at a point against four times the largest of those two and three points away,
floors 7e-4 cm and 3e-5 rad) gave no flag after the image-read rows were in; it is a reading aid and not a check.

## Checks

Test file `crates/rcfd-io/tests/f126_lscc_reference.rs`; the registered run of C1 to C5 and of D is the gate G.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | a1: the manifest loads, `Manifest::validate` names no problem (licence, citation, checksums of the four tables), its one fetched file is on `ntrs.nasa.gov` (`c1_manifest_validates`) | 0 problems | acceptance of F-125 (fetch script, checksum and licence record); tolerance table, row "Bit-identity of default output" for the checksums | 0 | exact | code verification |
| C2 | the tables are complete and ordered: Table I 6 x 75 rows, per section `z` increasing, `r` not decreasing, `theta_2 <= theta_1`; Table II 75 rows, `r_hub`, `r_casing`, `z_casing` not decreasing; surveys 22 rows each (`c2_tables_are_complete_and_ordered`) | every count equal, 0 violations | S1, Tables I, II, VII, VIII (the counts) | 0 | exact | code verification |
| C3 | the tables give the dimensions of the text: inlet diameter 0.870 m, inlet blade height 0.218 m, exit diameter 1.524 m, exit blade height 0.141 m, each to 0.0005 m; clearance 0.254 cm at inlet and exit to 0.0005 cm; the hub of Table II at its leading edge is point 1 of section 1 (`c3_tables_give_the_published_dimensions`) | 0.0005 m; 0.0005 cm; equal | S1 "Test Rotor", printed page 3, and the head of Table I: half a unit of the last published digit | 0.00041 m (exit blade height, the largest); 0.00008 cm | 1.2; 6 | code verification |
| C4 | the overall numbers agree with one another: the published temperature-based efficiency lies in the range equation (1) gives over the rounding of the pressure and temperature ratios, at both flows; each overall ratio lies between the least and the greatest value of its survey (`c4_overall_numbers_are_consistent`) | inside the range | S1 equation (1), printed page 6, Tables VII and VIII | 0.922 in 0.9006 to 0.9286; 0.907 in 0.9009 to 0.9243 | 1.9 (0.0140 over 0.0076, design) | code verification |
| C5 | the comparison rule: `compare` gives met for the published values and for values 0.99 of each limit away, and a miss for 1.01 of each limit away, one quantity at a time, and for a NaN (`c5_comparison_rule_and_negative_controls`) | as stated | the limits of V1 to V3 above | as stated | exact | code verification |
| F1 | `python validation-data/fetch.py --manifest validation-data/f126-lscc-manifest.json fetch` downloads the report and its SHA-256 is the manifest's; run once on this machine (it needs the network, so it is not in the gate) | exit status 0 | acceptance of F-125 (fetch script and checksum) | 0 | exact | code verification |
| D | defaults: `git diff --name-only 862fa34c4..HEAD` names only new files of the list under "Design" and this ADR; no file under `crates/*/src`, no existing test, golden or hash table | no other file | rule 3; tolerance table, row "Bit-identity of default output" | none | exact | unchanged default output |
| G | the gate: every test of C1 to C5 is in the test log of the run as ok, and the set of failed tests of the run holds no test that is not failed in the base run 49646095945 (at c7260ba40) | as stated | the brief, Task 4 | as stated | exact | unchanged default output |
| V1 | a2: `PR` of the case at the design point, **not run by this registration** | `abs(PR - 1.141) <= 0.0016` | acceptance of F-126 ("within published scatter"); S1 Table VII, printed page 31, and Table XIV, printed page 37, as derived above | none: no run of the case exists and S2 gives no computed value | none | validation |
| V2 | a3: torque-based `eta` of the case at the design point, **not run by this registration** | `abs(eta - 0.922) <= 0.0055` | acceptance of F-126; S1 Table VII, printed page 31, and Figure 17, printed page 44, as derived above | none, as V1 | none | validation |
| V3 | a4: mass imbalance over the interface of the case, **not run by this registration** | `<= 1e-9` relative | acceptance of F-126; ADR 0055 line 344 and ADR 0059 row MP2 | 7e-14 (ADR 0059, MP2, another case) | 1e4 | validation |

The gate G is made once, on the final head: `git push origin HEAD:refs/heads/gate/f126-public-compressor-case`,
`gh workflow run gate.yml --ref gate/f126-public-compressor-case -f os=windows-latest -f shards=4`. A failed test outside
the base's set is this work's miss until shown otherwise, with the evidence. Locally only: `cargo check`, fmt and clippy
of `rcfd-io`, the new test file, each mutation against the test that should catch it, with `CARGO_BUILD_JOBS=2`.
No check needs an ignored test or a timing.

## Negative controls and mutations (rule 16)

Negative controls: the four misses of C5 (pressure ratio, efficiency, mass, NaN).

Mutations, each on a scratch copy of the head, each against the one named test:

- **M1 (committed as `crates/rcfd-io/tests/f126_lscc_reference.mutation.patch`)**: in `f126_lscc_overall.csv` the design
  torque-based efficiency 0.922 becomes 0.932, the manifest unchanged. Expected: `c1_manifest_validates` fails (checksum).
- **M2**: in `f126_lscc_blade_table1.csv` the exit radius of section 6, point 75, has two digits exchanged (76.19990 to
  76.91990), and the manifest's SHA-256 and bytes are set to the mutated file's. Expected:
  `c3_tables_give_the_published_dimensions` fails.
- **M3**: in the test file, `compare` no longer looks at the efficiency. Expected:
  `c5_comparison_rule_and_negative_controls` fails.
- **M4**: in `f126_lscc_overall.csv` the design pressure ratio 1.141 becomes 1.114, the manifest's SHA-256 and bytes set to
  the mutated file's. Expected: `c4_overall_numbers_are_consistent` fails.

Known beforehand and not a mutation: a wrong low digit of a single interior value of Table I, with the checksum set to
match, is caught by no committed test; the checksum pins the file as it was transcribed, and the report is the authority.

## Decision rule

Done for the registered part if every clause holds in the registered run with no amendment, the defaults are bit-identical
and each mutation is caught; partial otherwise. Since V1, V2 and V3 are registered and not run, the expected verdict of
this registration is **partial**; a miss of any of C1 to C5, F1, D or G, or a mutation not caught, is recorded as such.
F-126 itself is done only when its whole acceptance is met: by rule 14 not without a passing row of kind validation.

## Not covered

No run of the case, no mesh of it, no case file, no solver or library change. The off-design point is recorded and not
registered as a comparison. The laser-anemometer velocity data (the report's Appendix A, a magnetic medium) and Tables
III to VI and IX to XIII are not transcribed. `validation-data/manifest.json`, `docs/validation-data.md` and
`rcfd data list` do not show the new dataset (question 2).

What the run waits for, as far as it can be said before any code: (1) a mesh of a radial impeller passage with tip gap
from Tables I and II, which no generator of the case tree builds and no part of F-126 in progress adds (question 3);
(2) MRF on a bladed passage (f126-mrf-bladed-passage); (3) the compressible flow in the rotating zone with rothalpy and
the compressible mixed-out state (f126-mixing-plane-compressible); (4) the interface on the solver that runs it
(f126-interfaces-transient-coupled); (5) the energy average of equation (1) at a station and the blade torque as reports.
The addendum says this again against what was found while building.

## Open questions for the maintainer

1. **The limits of V1 and V2.** The tolerance table leaves agreement with a measured case to the maintainer. Options:
   (a) the stated uncertainty of S1 as derived above, 0.0016 and 0.0055; (b) a wider band the maintainer names, for
   instance the total-temperature bar of Figure 17 (0.020) for the efficiency. Recommendation: (a), which is what
   "within published scatter" says; registered as such, taken on the maintainer's standing instruction of 2026-11-11
   (take the recommendation), and open because rule 6 does not let an agent settle the scope of an acceptance.
2. **Where the dataset is listed.** Options: (a) the lead moves the entry of `f126-lscc-manifest.json` into
   `validation-data/manifest.json` at the merge and adds its line to `docs/validation-data.md`, which edits an existing
   file and may need the existing test `datapack.rs` looked at; (b) the pack keeps a second manifest. Recommendation: (a),
   at the merge, once F-125's part is in.
3. **The mesh of the case.** Options: (a) a new item, a generator for a radial impeller passage from tabulated sections
   and flow path; (b) a mesh made outside and imported, with its file in the pack; (c) another case. Recommendation: (a);
   proposed as a follow-up in the roadmap entries.

## Addendum 1 (2026-12-16): results before the gate

Written after the files were made and the local runs below, and before the gate G; the gate's result and the decision
are Addendum 2. Commits so far: the registration alone (b58075382), then the tables, manifest and test (4659df01f), then
this addendum with the mutation patch and the proposal file. Nothing of the registration was amended. The test file was
not edited after its first run.

Local runs, release profile, `CARGO_BUILD_JOBS=2`, target folder in the scratch folder:

| Id | Check | Limit | Measured | Met |
| --- | --- | --- | --- | --- |
| C1 | `c1_manifest_validates` | 0 problems | 0 problems; one dataset, one fetched file on `ntrs.nasa.gov`, four tables | met (local; the registered run is G) |
| C2 | `c2_tables_are_complete_and_ordered` | counts equal, 0 violations | 6 x 75, 75, 22 and 22 rows; 0 violations | met (local) |
| C3 | `c3_tables_give_the_published_dimensions` | 0.0005 m; 0.0005 cm; equal | inlet diameter 0.87024 against 0.870; inlet blade height 0.21788 against 0.218; exit diameter 1.52398 to 1.52400 over the six sections against 1.524; exit blade height 0.14059 against 0.141; clearance 0.25396 and 0.25408 cm against 0.254; hub leading edge equal | met (local) |
| C4 | `c4_overall_numbers_are_consistent` | inside the range | 0.922 in 0.9006 to 0.9286; 0.907 in 0.9009 to 0.9243; 1.141 in 1.12840 to 1.15140, 1.042 in 1.03852 to 1.04814, 1.169 in 1.15406 to 1.18141, 1.050 in 1.04041 to 1.05454 | met (local) |
| C5 | `c5_comparison_rule_and_negative_controls` | as stated | met inside, a miss outside each limit in both directions and for a NaN | met (local) |
| F1 | `fetch.py --manifest validation-data/f126-lscc-manifest.json fetch` into an empty folder | exit status 0 | exit status 0: the report downloaded (10802363 bytes) and its SHA-256 the manifest's; the four tables ok | met |
| D | `git diff --name-only 862fa34c4..HEAD` | only new files of the list | given in Addendum 2 on the final head | Addendum 2 |
| G | the gate | as registered | not yet run | Addendum 2 |
| V1 | pressure ratio of the case | `abs(PR - 1.141) <= 0.0016` | not run | not run |
| V2 | torque-based efficiency of the case | `abs(eta - 0.922) <= 0.0055` | not run | not run |
| V3 | mass over the interface of the case | `<= 1e-9` relative | not run | not run |

The first local run of the test file gave 5 passed, 0 failed, 0 ignored. `cargo fmt -p rcfd-io -- --check`: exit 0.
`cargo clippy -p rcfd-io --all-targets --locked -- -D warnings`: exit 0.

Mutations, on a scratch copy of 4659df01f (`git archive` of `Cargo.toml`, `Cargo.lock`, `crates`, `rustfmt.toml` and
`validation-data`), where the five tests passed unmutated; each run with `-- --exact <test>`:

| Mutation | Test that must fail | Result |
| --- | --- | --- |
| M1, overall table, torque-based efficiency 0.922 to 0.932, manifest unchanged (the committed patch) | `c1_manifest_validates` | caught: "checksum differs from the manifest" |
| M2, Table I, section 6 point 75, `r` 76.19990 to 76.91990, checksum set to match | `c3_tables_give_the_published_dimensions` | caught: the exit diameter of section 6 |
| M3, `compare` without the efficiency | `c5_comparison_rule_and_negative_controls` | caught: the negative control of the efficiency |
| M4, overall table, pressure ratio 1.141 to 1.114, checksum set to match | `c4_overall_numbers_are_consistent` | caught |

Deviations and things to know:

1. The tables were transcribed in the scratch folder before the registration, as the registration says; the estimates of
   C2 to C4 were known numbers.
2. C3 checks the exit diameter on each of the six sections; the registration's arithmetic named the hub section only. The
   test was written so before its first run.
3. F1 was run once, before the head comment of `f126_lscc_blade_table1.csv` was corrected (it said 31 rows were read from
   the image; 30 were) and its checksum set again. The entry of the report is as F1 checked it; the tables' checksums are
   checked by C1. F1 was not run again.
4. Two more values of Table I than the unparsed rows were found wrong by the screens and read from the image before the
   registration (lost minus signs, sections 4 and 5); five values of Table II likewise. A wrong low digit that the text
   layer may still hold in Table I is not excluded; the files' heads say so.
5. No case file was made: the case tree has no generator for the geometry, and a case that cannot be built would change
   the list of cases.

What the run of V1 to V3 waits for is as listed under "Not covered"; nothing was built that could add to or take from
that list, since no solver code was touched.

Size (agent), actual so far: partial; 1; 0; 3; 230000

### For the lead: roadmap entries

Status proposed for F-126: partial (unchanged). Note entry:

> ADR 1106, 2026-12-16, partial: the public case of the acceptance is chosen and recorded, the NASA Low-Speed Centrifugal Compressor of NASA TP-3527 (blade and flow path tables, overall numbers and stated uncertainty in the validation pack with fetch, checksums and licence record), and its comparison is registered before any run (pressure ratio 1.141 within 0.0016, torque-based efficiency 0.922 within 0.0055, interface mass within 1e-9); the offline checks C1 to C5 and the fetch F1 are met and 4 of 4 mutations caught, with no library change; the case itself is not run (rows V1 to V3).

Gap proposed for F-126 (this part's view; three other parts of F-126 report at the same time):

> The public case is chosen and recorded (NASA Low-Speed Centrifugal Compressor, NASA TP-3527; ADR 1106: pressure ratio 1.141 within 0.0016, torque-based efficiency 0.922 within 0.0055, interface mass 1e-9) but not run. Missing for the run: a mesh of the radial impeller passage with tip gap, MRF on a bladed passage, compressible flow with rothalpy in the rotating zone, the interface on that solver, reports of energy-averaged total pressure and blade torque.

Follow-up item proposed:

> Title: Mesh of a radial impeller passage from tabulated blade sections and flow path (NASA Low-Speed Centrifugal Compressor). Deps: F-125. Acceptance: one of the 20 passages of the NASA Low-Speed Centrifugal Compressor is built from validation-data/reference/f126_lscc_blade_table1.csv and f126_lscc_flowpath_table2.csv with the 0.254 cm tip gap and the vaneless diffuser to r = 137.16 cm; the blade nodes lie on the tabulated sections and the cyclic pair matches, to limits registered in the ADR before the run; the mesh passes the mesh checks of the solver that F-126 runs it on.

The run of the case against V1 to V3 adds no acceptance of its own and is, by rule 13, a registration under F-126.

## Addendum 2 (2026-12-16): the gate, the decision

The registered run G was made once: `git push origin HEAD:refs/heads/gate/f126-public-compressor-case` at 41b5886f2 (the
head with Addendum 1), `gh workflow run gate.yml --ref gate/f126-public-compressor-case -f os=windows-latest -f shards=4`,
run **49807757997**. Its jobs, the artifacts `gate-windows-latest-41b5886f2...-shard-1` to `-shard-4` (`test.log`,
`times.tsv`) and the base run's (49646095945 at c7260ba40) were read; the branch was then deleted from origin. This
addendum is the only commit after the head the gate tested, and it changes this file alone.

| Id | Check | Limit | Measured | Met |
| --- | --- | --- | --- | --- |
| C1 | `c1_manifest_validates` | 0 problems | ok in the gate's log | met |
| C2 | `c2_tables_are_complete_and_ordered` | counts equal, 0 violations | ok | met |
| C3 | `c3_tables_give_the_published_dimensions` | 0.0005 m; 0.0005 cm; equal | ok (numbers in Addendum 1) | met |
| C4 | `c4_overall_numbers_are_consistent` | inside the range | ok (numbers in Addendum 1) | met |
| C5 | `c5_comparison_rule_and_negative_controls` | as stated | ok | met |
| F1 | the fetch, run once locally | exit status 0 | exit status 0 (Addendum 1) | met |
| D | `git diff --name-status 862fa34c4..41b5886f2` | only new files of the list | ten added files, none changed: the test and its patch, this ADR, `docs/reference-data.d/1106-F-126.part`, `docs/roadmap/proposals/1106-F-126.json`, the manifest and the four tables; in the gate `baseline_hashes` 3 ok and 1 ignored as in the base, `datapack` 4 ok, `docs_site` 2 ok | met |
| G | the gate, run 49807757997 | this work's tests ok; no failed test outside the base's | the five tests of `f126_lscc_reference` ok; shards 1 to 4: 1713, 1713, 1714, 1713 passed and 0, 1, 2, 1 failed; the four failed tests are the four of the base run: `feature_registry_f1112` and `feature_registry_f1113` `z3c_solid_files_accepted_and_no_violation`, `rcfd_workspace` `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `sa_beam_opt_ins_default_f672_bits` `b_m_the_record_of_main` | met |
| V1 | pressure ratio of the case | `abs(PR - 1.141) <= 0.0016` | not run | not run |
| V2 | torque-based efficiency of the case | `abs(eta - 0.922) <= 0.0055` | not run | not run |
| V3 | mass over the interface of the case | `<= 1e-9` relative | not run | not run |

The run's conclusion is failure, as the base's is: three of its four shards failed in the step tests, on the base's four
tests. Mutations: 4 of 4 caught (Addendum 1). No amendment was made, no limit changed, no test ignored, removed or run
again to pass. `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1106-F-126.json --start 1184`: exit 0.
`python scripts/process_report.py --check`: two failures, both generated files that are not current and are left to the
lead by rule 9, `docs/adr/index.md` and `docs/reference-data.md`.

**Decision by the registered rule: partial.** Every check that was run is met and every mutation is caught, and the
defaults are untouched; the clauses a2, a3 and a4 of the acceptance (rows V1, V2, V3) are registered and not run, and
rule 14 does not let an item that claims agreement with a measured case be done without a passing validation row. The
roadmap entries of Addendum 1 stand as written. The open questions are the three above, unchanged.

Size (agent), actual: partial; 1; 0; 3; 240000
