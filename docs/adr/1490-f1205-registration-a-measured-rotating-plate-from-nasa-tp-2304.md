# ADR 1490: F-1205 registration: the measured rotating flat plate of NASA TP-2304 recorded and compared with the solid solver at rest and at speed

Status: **REGISTERED 2026-12-24, written before any code of F-1205 and before any run of its checks.** Done before this
text: the search and the reading below. No solver was run on this plate. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief:
[the brief](briefs/f1205-measured-rotating-blade.md); rules: [agent-rules.md](../process/agent-rules.md), version 7.
Branch `f1205-measured-rotating-blade`, base B = `8a02ab7360280b8a9ead89a4eb446498c570fe9c`.

Size (agent): partial; 0; 0; 2; 330000

## The item

Acceptance of F-1205, from `docs/roadmap.json`, unchanged:

> Every limit not stated here is registered in the ADR before the run. A measured case of a rotating blade or bladed disc with its natural frequencies at rest and at speed, from an open source that is read, is recorded as ADR 1119 records its source (fragment, data file with checksum and licence record, fetch script); the solid solver reproduces the measured frequencies within a band registered before the run from the stated measurement uncertainty; a source that cannot be obtained is recorded as not obtained.

Clauses: **c1** the measured case is read and recorded; **c2** the solver reproduces the measured frequencies within the
registered bands; **c3** sources not obtained are named.

## The source, read

G. V. Brown, R. E. Kielb, E. H. Meyn, R. E. Morris, S. J. Posta, "Lewis Research Center Spin Rig and Its Use in Vibration
Analysis of Rotating Systems", NASA TP-2304, May 1984, NTRS 19840016510,
https://ntrs.nasa.gov/api/citations/19840016510/downloads/19840016510.pdf (5 515 206 bytes, SHA-256
`34d671ebe818f31ba68ac1455dc690972e8ffb805ab8170f872db16782cffde9`, downloaded 2026-12-24). The NTRS record says
distribution PUBLIC, determination GOV_PUBLIC_USE_PERMITTED, no third-party material. The numbers are stored; the PDF is
not vendored (it is fetched). Pages 1 to 5 and 11 to 16 were read, pages 11 to 15 as images. What it states (printed pages):

1. Two unshrouded flat steel plates on a hub (p. 12, fig. 24 p. 13); 15 x 5 x 0.25 cm (6 x 2 x 0.1 in), aspect ratio 3,
   chord over thickness 20 (p. 12, figs. 25 and 26); vacuum below 1 torr (p. 1).
2. For the rotating data: "Blade in plane of rotation; root 10 cm (4 in.) from axis of rotation" (Table III, p. 15). The
   root is drawn clamped (fig. 25). No sweep or setting angle other than this has rotating data in the report.
3. Rest frequencies, Hz (Table I, p. 13), by holography / bench / rig: 1B 93.0 / 94.2 / 94.2; 1T 572 / 573 / 572; 2B 586 /
   586 / 586; 3B 1628 / 1638 / 1632 and 1655; 2T 1793 / 1795 / 1795. Table III (p. 15) prints again for the rig: 94.5, 573,
   587, 1640 (mean of two), 1796.
4. Southwell coefficients `S` of `(w/w0)^2 = 1 + S (Omega/w0)^2` (eq. 1, p. 14), fitted to the measurements, with the
   uncertainty the source states (Table III): 1B 2.16 +- 0.03; 1T 3.15 +- 0.1; 2B 12.3 +- 0.1; 2T 13.9 +- 0.1; 3B "30, 42",
   a double peak without an uncertainty that "will require further investigation" (p. 15).
5. Fourteen resonances excited by an air jet at printed rotational speeds of 16 to 122 Hz (Table II, p. 14).
6. How the source says the calculations of others did (Table III): beam 2.21, 3.25, 12.2, 14.8; finite elements 2.18, 2.93,
   11.9, 13.7. The finite elements of the source therefore miss the stated band in 1T, 2B and 2T.

**Not stated by the source:** the steel, its modulus, density and Poisson ratio; the tolerances of the dimensions; the
stiffness of the clamp; the meaning of "+-" (a standard error or a range). D2 says what is done instead.

**The source is not consistent with itself to its stated precision.** At 71 Hz the fit of item 4 gives 139.2 to 141.3 Hz for 1B
and Table II prints 142; at 122 Hz 724.6 to 727.4 Hz for 2B against 732; at 83.5 Hz 1819.6 to 1823.0 Hz for 2T against 1840.
Six of the 14 rows, taken with the uncertainties of D4, do not overlap with the fit; the gap is at most 1.0 % (1B at 26 Hz).
This scatter enters the band (D4).

Poisson ratio of a steel, read: J. A. Salem, A. Singh, NASA/TM-2005-213843, Table 3 (p. 9): 0.31, 0.32, 0.32 for a maraging
steel, measured by resonance. NTRS 20050215125.

Also read in part: NASA RP-1150 (1985, NTRS 19860001112), the companion set of plates: aluminium, not rotating,
repeatability of a frequency within 0.5 % (p. 3). NASA TM-89906 (1987), which says the rotating phase of that work was still
under way.

**Not obtained (c3):** the later report with the other setting and sweep angles that p. 16 of TP-2304 announces ("to be
reported elsewhere") was not found on NTRS; NTRS 19970026138 (spinning composite plates) and Southampton eprints 428883 and
399569 (a rotating cantilever rig) did not come as PDF files. None of them is used.

## Design

**D1. The solid.** One plate, 6 in x 2 in x 0.1 in (0.1524 x 0.0508 x 0.00254 m), from `x` = 4 in to 10 in, chord in `y`,
thickness in `z`, all components zero on `x` = 4 in, rotating about `z` through the origin, so that the plate lies in the plane
of rotation. The metric and the inch figures of the source have the same ratios (3, 20 and root radius over length 2/3).
`RotatingOptions` with stress stiffening and spin softening, no Coriolis term (its default). Hex20 cells: 72 x 24 x 2, and
36 x 12 x 1 for the mesh rows.

**D2. The material.** The Poisson ratio is 0.31 (above), the density 7850 kg/m^3 as in ADR 1119. Neither the modulus nor the
density can be read, but the problem depends only on `E/rho`: `E` is set once so that 1B at rest is 94.2 Hz, the bench and rig
value. The source does the same with its own finite elements (Table I, note b). So 1B at rest is **used, not predicted**; no
other measured value enters the model. `E` that results is printed: it takes up errors of thickness and clamp and is no
measured modulus.

**D3. The modes.** Eight lowest modes per speed. A mode is out of plane if more than half of its kinetic energy is in `z`; it is
bending if `w` has the same sign at both corners of the tip and torsion if not. In rising order these are 1B, 2B, 3B and 1T, 2T.
The edgewise mode, not in the source, drops out. Speeds: 0 and the 13 different speeds of Table II, 16 to 122 Hz. The computed
`S` is the least-squares slope through the origin of `(w/w0)^2 - 1` against `(Omega/w0)^2` over the 13 speeds; the source does
not describe its fit and its own speeds reach 130 Hz (fig. 26).

**D4. The bands, from the source.**

- `S`: the stated `+-`, nothing added.
- Frequency at rest, as a ratio to 1B at rest, because the scale of the model comes from 1B: from (lowest measured value of the
  mode)/94.5 to (highest)/93.0, over all values of Tables I and III.
- Frequency at speed, as a ratio to 1B at rest: the lowest and highest of what the source gives for that speed, again over 94.5
  and 93.0. What it gives is (a) Table II with a half unit of its printed speed (0.25 Hz, since it prints half hertz) times the
  engine order and (b) its fit, the rest values of the mode with `S` and its `+-`. These bands are 1.5 to 6 % wide because of the
  scatter of 1B at rest; the rows on `S` are the sharp ones.
- 3B at speed has no stated uncertainty: printed, no limit.
- Nothing is added for the Poisson ratio, the dimensions or the clamp, which would only widen the bands.

**D5. The record.** `validation-data/reference/f1205_nasa_tp2304_tables.csv` (Tables I to III as printed), the dataset
`f1205-nasa-tp2304-rotating-plate` in `validation-data/manifest.json` (that file, and the PDF as a fetched file: its host is on
the list of `validation-data/fetch.py`, so no script of its own is needed), the fragment `docs/reference-data.d/1490-F-1205.part`.

**D6. The test.** `crates/rcfd-fem/tests/si_rotating_measured_plate_f1205.rs` reads the bands from the CSV. No library code changes.

## Checks (rule 14)

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | c2 | `S` of 1B | 2.13 to 2.19 | TP-2304 Table III, 2.16 +- 0.03 | 2.18 (its finite elements) | 1.5 | validation |
| S2 | c2 | `S` of 1T | 3.05 to 3.25 | the same, 3.15 +- 0.1 | 3.2 (tension on a bar with a sine twist: 3.23) | 2 | validation |
| S3 | c2 | `S` of 2B | 12.2 to 12.4 | the same, 12.3 +- 0.1 | 12.1 (between its two calculations) | 0.5 | validation |
| S4 | c2 | `S` of 2T | 13.8 to 14.0 | the same, 13.9 +- 0.1 | 13.7 (its finite elements) | 0.5 | validation |
| R1 | c2 | 1T over 1B, at rest | 6.0529 to 6.1613 | Tables I and III (D4) | 6.10 | 1 | validation |
| R2 | c2 | 2B over 1B, at rest | 6.2011 to 6.3118 | the same | 6.24 | 1 | validation |
| R3 | c2 | 3B over 1B, at rest | 17.2275 to 17.7957 | the same | 17.5 | 1 | validation |
| R4 | c2 | 2T over 1B, at rest | 18.9735 to 19.3118 | the same | 19.17 | 1 | validation |
| T1 to T5 | c2 | 1B at 71, 37, 26, 20, 16 Hz over 1B at rest | 1.4734 to 1.5323; 1.1380 to 1.2016; 1.0629 to 1.1290; 1.0315 to 1.0887; 1.0000 to 1.0484 | Tables I, II, III (D4) | 1.498; 1.158; 1.081; 1.048; 1.031 | 1.5 | validation |
| T6 to T9 | c2 | 1T at 122, 100, 84.5, 73.5 Hz over 1B at rest | 6.4418 to 6.5996; 6.3288 to 6.4677; 6.2407 to 6.3790; 6.2011 to 6.3441 | the same | inside | 1 | validation |
| T10 to T13 | c2 | 2B at 122, 96, 82, 63 Hz over 1B at rest | 7.6673 to 7.8871; 7.0926 to 7.2837; 6.9021 to 7.0753; 6.6238 to 6.8011 | the same | inside | 1 | validation |
| T14 | c2 | 2T at 83.5 Hz over 1B at rest | 19.2554 to 19.8118 | the same | 19.45 | 1 | validation |
| M1 | c2 | change of `S` from 36 x 12 x 1 to 72 x 24 x 2 cells: 1B; 1T, 2B, 2T | <= 0.005; <= 0.05 | half a unit of the last digit printed in Table III | 0.002; 0.02 | 2.5 | solution verification |
| M2 | c2 | relative change of the rest ratios of R1 to R4 between the meshes | <= 8.7e-4; 8.5e-4; 3.1e-4; 2.8e-4 | half a hertz, the last digit printed in Table I, over the frequency | 2e-4 | 1.4 | solution verification |
| F1 | c1 | `python validation-data/fetch.py fetch` and `verify` for the new dataset | exit 0, size and SHA-256 as above | the acceptance | exit 0 | exact | code verification |
| F2 | c1 | `cargo test -p rcfd-io --test datapack` | no failure | the acceptance (record as ADR 1119) | met | exact | code verification |
| D | - | files changed from B | only this ADR, the brief, the CSV, the manifest, the fragment and the page generated from it, the test, its patch, the proposal | rule 3 | as stated | exact | unchanged default output |

The estimates of S3 and S4 lie outside or at the edge of the stated band: a miss there is likely and stays on record as an
ignored `*_known_miss` test with the same limit.

**Mutations** (each on the test or a copy, run once): X1 the rotation axis along the chord (`y`; the plate then stands parallel to
the axis; committed as `si_rotating_measured_plate_f1205.mutation.patch`); X2 stress stiffening off; X3 the root on the axis; X4
in `RotatingPart::operator` the geometric stiffness times 0.97. Each must fail at least one row that the real run meets.

**Reported without a limit:** `S` and the rest ratios for Poisson ratios 0.28 and 0.32, and for a root radius of 4.05 in (on the
coarse mesh, in a scratch copy), so that a reader sees how much the values the source does not state could matter.

**Decision.** Done if every row is met. If a row of S, R or T is missed: partial, with the miss named. Missing M1 or M2 makes the
mesh the first suspect: one finer mesh by an amendment before its run.

## Addendum 1: first run and amendment 1, a finer mesh (2026-12-24, written before the second run)

**First run** (commit 60647607a, 36 x 12 x 1 and 72 x 24 x 2 cells, 325 s). Fine mesh: `S` 1B **2.220** (2.13 to 2.19, missed),
1T 3.175 (met), 2B 12.207 (met), 2T **15.08** (13.8 to 14.0, missed); 3B 34.2 (no limit). R1 6.0554, R2 6.2396, R3 17.491,
R4 19.016: met. T1 to T14: met. M1: 0.0030; 0.0033, 0.016, 0.023: met. **M2 missed** in three of four: 1T 1.74e-3 (8.7e-4), 3B
7.2e-4 (3.1e-4), 2T 1.89e-3 (2.8e-4); 2B 2.4e-4 met.

The two misses of `S` are 2 and 11 times the stated uncertainty from the measured value, while the mesh moves `S` by 0.003 and
0.02: the mesh is not their cause. The rest ratios are not converged to M2's limit, and R1 is met by only 0.0025 with a mesh
change of 0.0105 in the direction of a miss, so R1 is not decided by this run.

**Amendment 1**, by the registered decision rule (one finer mesh). The change is in torsion and falls slowly, as expected from the
stress singularity along the edges of the clamped face, which cells of 0.083 in do not resolve against a thickness of 0.1 in.
New meshes, coarse 48 x 8 x 2 and fine 96 x 16 x 4 cells: uniform in `y` and `z`, graded in `x` as
`x = 4 in + 6 in sinh(3 s)/sinh(3)`, `s` uniform in 0 to 1. The first cell is 0.037 in and 0.019 in long, the last 0.37 in and
0.19 in. **No limit changes, and the rows of this run replace those of the first**, whatever they give; a row met in the first
run and missed in this one counts as missed. There is no third mesh.
