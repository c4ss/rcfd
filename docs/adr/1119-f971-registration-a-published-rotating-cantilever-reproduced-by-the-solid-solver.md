# ADR 1119: F-971 registration: a published rotating cantilever (Banerjee and Kennedy 2014, Table 1) read, recorded and reproduced by the solid solver at rest and at speed

Status: **REGISTERED 2026-12-16, written before any code of F-971 and before any run of its checks.** What was done before
this text: reading (below), the download of the source into the scratch folder and its rendering to page images, which
were read; no code, test or data file of the item is written in the worktree and no solver was run. Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f971-published-rotating-blade.md` ([the brief](briefs/f971-published-rotating-blade.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f971-published-rotating-blade`,
at the brief's commit ed79c1f70 (`ed79c1f70e05d69b192ec6e3ed79a00903efbb80`), the base B of every comparison below.
Scratch folder `E:/projects/cfd/w49i-work/f971-published-rotating-blade-scratch` (named S below).

Size (agent): done; 0; 1; 1; 90000

## The item

The acceptance of F-971 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A published case of a rotating blade or a bladed disc with its natural frequencies (measured, or a benchmark solution) is read, and its geometry, material and values are recorded with their place in the source as a fragment under docs/reference-data.d; the solid solver reproduces those frequencies at rest and at speed within a band registered before the run from the stated uncertainty of the source; a source that cannot be obtained is recorded as not obtained and the item stays partial. Milestone fan-structure, headline.

Clauses: **c1** a published case of a rotating blade with its natural frequencies (here a benchmark solution) is read;
**c2** its geometry, material and values are recorded with their place in the source as a fragment under
`docs/reference-data.d` (and, by the brief, as the validation pack records data: file, checksum, licence record, fetch
script); **c3** the solid solver reproduces those frequencies at rest and at speed within a band registered here from the
stated uncertainty of the source; **c4** (a source not obtained) does not arise: the source was obtained and read. The item
is the follow-up of [ADR 0779](0779-f875-registration-a-simulation-milestone-for-the-structure-and-vibration-of-a-fan-rotor.md)
question 1, option (b); the brief issues it on the maintainer's instruction of 2026-12-16 with its dependency F-396 partial.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The F-971, F-387, F-394, F-396,
F-406, F-415 and F-420 entries of `docs/roadmap.json` (by a script); the lines of ADR 0779 that name a published reference
(questions and follow-up); of `crates/rcfd-fem/src/rotating.rs` the options and `RotatingPart` (lines 180 to 500: the
operator `K + Omega^2 (K_sigma,1 - M_perp)`, the pre-stress of one static solve at 1 rad/s, `modes(0)` as the modal
analysis); `crates/rcfd-fem/tests/si_rotating_flap_lag.rs` lines 1 to 230 (ADR 0408: the set-up of a Hex20 radial beam,
the share of the kinetic energy by component); `docs/validation-data.md` lines 1 to 80; `validation-data/manifest.json`
(structure and three entries); `crates/rcfd-io/tests/datapack.rs` in full (the host list of fetched files, the checksum of
every local file); `validation-data/fetch.py` lines 1 to 40; `docs/reference-data.d/README.txt` and the fragment 0919.
Bytes read: about 90 000.

**The source, read.** J. R. Banerjee and D. Kennedy, "Dynamic stiffness method for inplane free vibration of rotating beams
including Coriolis effects", Journal of Sound and Vibration 333(26) (2014) 7299-7312, doi:10.1016/j.jsv.2014.08.019;
the accepted version from City Research Online, https://openaccess.city.ac.uk/id/eprint/14355/ (file
`https://openaccess.city.ac.uk/id/eprint/14355/3/JSV-2014%20Coriolis%20paper-RB%20-DK.pdf`, 500 324 bytes, SHA-256
`31328abfc0e3036f07e9a52258b6556474616bbb18bb6f27fb5b1d0e37d783c6`, downloaded 2026-12-16 into S). Its text was
extracted and pages 5, 6, 14 and 20 (the page numbers printed on the pages) were read as images. Not a vendor's document.
What it states, with its place:

1. A uniform Bernoulli-Euler beam rotating at constant `Omega` about an axis parallel to `Z` through a hub of radius `r_h`,
   lying along `X`, in-plane (lag-wise) motion `v` in `Y`, axial motion `u` (p. 4; Figure 1). Centrifugal tension
   `T(x) = rho A Omega^2 [r_h (L - x) + (L^2 - x^2)/2] + T_0` (Eq. 1, p. 5); kinetic energy
   `(rho A/2) int {(u' - Omega v)^2 + (v' + Omega u)^2} dx` with the dots of time (Eq. 2); potential energy
   `(EA/2) int u'^2 + (EI/2) int v''^2 + (1/2) int T v'^2` (Eq. 3). Equations of motion (p. 6):
   `EA u'' - rho A u.. + 2 rho A Omega v. + rho A Omega^2 u = 0` (Eq. 5),
   `EI v'''' + rho A v.. + 2 rho A Omega u. - rho A Omega^2 v - (T v')' = 0` (Eq. 6).
2. Non-dimensional parameters (Eq. 42, p. 14): `eta = Omega sqrt(rho A L^2/(EA))`, `lambda_i = omega_i sqrt(rho A L^2/(EA))`,
   slenderness `sigma = L sqrt(k_u/k_v)` with `k_u = EA/(rho A)`, `k_v = EI/(rho A)` (Eq. 9), so `sigma = L/r_g`,
   `r_g = sqrt(I/A)`; `r_0 = r_h/L`. Case A includes the Coriolis terms, Case B excludes them (p. 14).
3. **Table 1** (p. 20): the first five in-plane natural frequencies `lambda_1` to `lambda_5` of the cantilever, `r_0 = 0`,
   `sigma = 100`, at `eta` = 0, 0.02, 0.05, 0.1, 0.5, 1.0, 1.5, Case A and Case B, printed to five decimals. In Case B the
   axial frequency `pi/2 = 1.57080` stays fixed (p. 14). The Case B values used here (bending modes 1 and 2):

   | `eta` | `lambda_1` | `lambda_2` |
   |---|---|---|
   | 0.0 | 0.03516 | 0.22035 |
   | 0.02 | 0.03622 | 0.22526 |
   | 0.05 | 0.04074 | 0.24950 |
   | 0.1 | 0.05049 | 0.32120 |

4. The stated precision: Table 1 prints five decimals; Table 2 (p. 21) shows the Case A values of the present theory equal
   to those of an independent method (Huang et al., the paper's ref. 16) in every printed digit for three slendernesses.
   The paper states no other uncertainty. The values are a benchmark solution (exact dynamic stiffness with the
   Wittrick-Williams algorithm, p. 3), not a measurement.

Other candidates seen, not used: arXiv:2401.17519 (a spinning Euler-Bernoulli beam with frequency-ratio tables; seen in a
search result only, NOT read); a CONICET repository paper on a rotating Timoshenko cantilever (the download returned an
HTML page, NOT read).

## Design

**D1. What is compared.** Case B of Table 1 is the in-plane bending of a rotating cantilever with centrifugal stiffening
(the `T` term) and spin softening (`- rho A Omega^2 v`) and without the Coriolis terms: exactly what `RotatingPart::modes`
computes, `K + Omega^2 (K_sigma,1 - M_perp)` with the Coriolis matrix never included (rotating.rs, the doc of
`RotatingOptions::coriolis`). Without the Coriolis term, Eq. 6 holds `v` alone and its coefficients are `EI`, `rho A`, `T`
and `Omega`; dividing by `EI/L^4` and writing `xi = x/L` gives a problem in `omega L^2 sqrt(rho A/(EI))` and
`Omega L^2 sqrt(rho A/(EI))` only (with `r_0` and `T_0 = 0`). With Eq. 42, `omega L^2 sqrt(rho A/(EI)) = lambda sigma`
and `Omega L^2 sqrt(rho A/(EI)) = eta sigma`. So the bending frequencies of Case B are `Lambda_i(nu) = sigma lambda_i`
at `nu = sigma eta`, independent of `sigma`: Table 1 gives `Lambda_1` and `Lambda_2` at `nu` = 0, 2, 5, 10 (the table values
times 100). Modes 3 and 4 are not compared (D4).

**D2. The solid.** A straight cantilever, `L = 1 m`, root face at `x = 0` on the axis (`r_0 = 0`), section `b` in `y` (the
plane of rotation) by `t = 2 b` in `z` (along the axis), clamped on the face `x = 0` (all three components), rotating about
`z` through the origin. Material E = 2.0e11 Pa, nu = 0, rho = 7850 kg/m^3 (the radial beam of ADR 0408); nu = 0 so that the
solid's bending stiffness is `E I` with no Poisson ambiguity. Mesh: `hex_box` with 160 by 2 by 2 cells upgraded to Hex20
(the elements of ADR 0408). In-plane `r_g = b/sqrt(12)`, so `b = sqrt(12) L/sigma`. Speed and frequency:
`Omega = nu sqrt(E/rho)/(sigma L)`, `Lambda = omega sigma L sqrt(rho/E)` with `omega = sqrt(eigenvalue)`. The section 2:1
keeps the out-of-plane (flap) modes, which are not softened, apart from the lag modes (flap at rest at twice the lag
frequency); the two lag modes are the two lowest of the six lowest modes whose kinetic energy is more than half in `y`
(the share of `si_rotating_flap_lag.rs`). Options: `RotatingOptions::new(6)` (stress stiffening and spin softening on,
Coriolis off) with `ModalOptions::new(6)`, backward residual test, tolerance 1e-12.

**D3. The beam limit by extrapolation in the slenderness.** A solid of slenderness `sigma` differs from the
Bernoulli-Euler beam by shear flexibility, rotary inertia, the softening of the axial displacement of a rotating section and
the lateral centrifugal stress. Each is of relative order `(r_g/L)^2 = sigma^-2` (first principles: in the non-dimensional
Timoshenko equations the rotary inertia enters as `r_g^2/L^2` and the shear flexibility as `E r_g^2/(kappa G L^2)`; the
axial displacement of a section in bending is `- y v'`, whose kinetic and softening energy relative to that of `v` is of
order `r_g^2/L^2`); the boundary layer of the clamped face is of order `(r_g/L)^3` or smaller. So
`Lambda(sigma) = Lambda_inf + c sigma^-2 + O(sigma^-3)` and, with two solids at `sigma` and `2 sigma`,
`Lambda_inf(sigma, 2 sigma) = (4 Lambda(2 sigma) - Lambda(sigma))/3` removes the `sigma^-2` term. Three solids are run,
`sigma` = 200, 400, 800 (`b` = 0.0173205, 0.0086603, 0.0043301 m), on the same 160 by 2 by 2 mesh pattern (element length
over half thickness at most 2.9). The compared value is `Lambda_inf(400, 800)`; `Lambda_inf(200, 400)` checks the premise.
The mesh pattern is fixed by a derivation, not by a run: a Hex20 cell represents a linear strain over the section exactly,
and along the length the eigenvalue error of quadratic elements is of order `(beta h)^4` with `beta L` = 4.694 for mode 2,
`h = L/160`: `(0.0293)^4 = 7e-7` times a constant below one.

**D4. The band, from the source.** The source's stated precision is its printed digits (item 4 above): each `lambda` is
given to `0.5e-5`, so each `Lambda = 100 lambda` to `5e-4`. That is the band of every comparison: `|Lambda_inf - Lambda_table|
<= 5e-4`. In relative terms it is 1.4e-4 for `Lambda_1` at rest and 1.6e-5 for `Lambda_2` at `nu = 10`. Modes 3 and 4 are
not compared: their half unit is 8e-6 and 4e-6 relative, below what D3's remainder can be shown to reach without a fourth
solid.

**D5. The record.** New files: `validation-data/reference/f971_banerjee_kennedy_2014_table1.csv` (all 35 rows of Table 1,
Case A and Case B, as printed); a new dataset `f971-banerjee-kennedy-2014-rotating-beam` in `validation-data/manifest.json`
(the CSV as a local file with its SHA-256 and size, the citation, a licence record `LicenseRef-published-numeric-data` as
the Ghia entry, and in its notes the URL, size and SHA-256 of the upstream PDF, which is not vendored); a fetch script
`validation-data/fetch_f971.py` (standard library: downloads the PDF into `validation-data/data/<id>/`, git-ignored, and
verifies its size and SHA-256; it has its own file because the manifest's fetch hosts are fixed by `datapack.rs`, an
existing test, and do not include the source's host); the fragment `docs/reference-data.d/1119-F-971.part`. The test reads
the CSV.

**D6. The test.** `crates/rcfd-fem/tests/si_rotating_published_beam_f971.rs`, one test
`v1_to_v8_p1_to_p8_lag_frequencies_against_banerjee_kennedy_table_1`: builds the three solids, computes `Lambda_1` and
`Lambda_2` at `nu` = 0, 2, 5, 10 on each, forms the extrapolations, prints every number and checks the rows below. No
library code is added or changed.

## Checks (rule 14)

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 to V4 | c3 | `|Lambda_1,inf(400, 800) - 100 lambda_1|` at `nu` = 0, 2, 5, 10 against Table 1 Case B (0.03516, 0.03622, 0.04074, 0.05049) | <= 5e-4 each | Banerjee and Kennedy 2014, Table 1 (p. 20), half a unit of the fifth printed decimal (D4) | 2.5e-4 (the mean rounding of a printed value; the solid's remainder below 1e-5) | 2 | code verification (a published benchmark solution) |
| V5 to V8 | c3 | `|Lambda_2,inf(400, 800) - 100 lambda_2|` at `nu` = 0, 2, 5, 10 against Table 1 Case B (0.22035, 0.22526, 0.24950, 0.32120) | <= 5e-4 each | the same | 2.5e-4 | 2 | code verification (a published benchmark solution) |
| P1 to P8 | c3 | `|Lambda_i,inf(400, 800) - Lambda_i,inf(200, 400)|`, modes 1 and 2 at the four speeds (the premise of D3) | <= 5e-4 each | the same band (D4) | 5e-5 | 10 | solution verification |
| R1 | c2 | the fragment `docs/reference-data.d/1119-F-971.part` holds the eight values of V1 to V8 with their place (Table 1, p. 20); the CSV holds 35 rows of Table 1 and its SHA-256 and size equal those of its manifest entry (`manifest_is_valid_and_covers_the_roadmap_datasets` of `crates/rcfd-io/tests/datapack.rs`, an existing test, in the registered run) | as stated | rule 4; the brief (record as the validation pack does) | holds | exact | code verification |
| F1 | c2 | `python validation-data/fetch_f971.py` run once: downloads the PDF and finds 500 324 bytes and the SHA-256 above | exit 0 | the brief (fetch script, checksum) | exit 0 | exact | code verification |
| D | - | `git diff --name-only` B to the head | only this ADR, the CSV, `validation-data/manifest.json`, `validation-data/fetch_f971.py`, the fragment, the test, its patch and `docs/roadmap/proposals/1119-F-971.json` | rule 3; the brief's owned files | as stated | exact | unchanged default output |
| G | all | the registered run (below) | every test of the new file `ok` in its test log; its set of failed tests holds no test that is not failed in the base run 49646095945 | the brief | met | exact | code verification |

No row is of kind validation: the source is a benchmark solution, not a measured case (the acceptance allows either; open
question 1). No solver file is changed, so the defaults are bit-identical by D and `baseline_hashes` is not run locally (it
is in the registered run); no golden, hash table or `baseline_hashes.rs` is touched.

**Negative controls and mutations (rule 16)**, each on a copy in S (`git archive` of the code commit), each run once
against `si_rotating_published_beam_f971` only, expected to fail it:

- M1: the test's options with `.spin_softening(false)` (the at-speed rows miss: the lag modes take the flap stiffening).
  **Committed** as `crates/rcfd-fem/tests/si_rotating_published_beam_f971.mutation.patch`, first line
  `# expect-fail: cargo test -p rcfd-fem --release --test si_rotating_published_beam_f971`.
- M2: the test's options with `.stress_stiffening(false)`.
- M3: the extrapolation with the exponent 1 in place of 2 (`2 Lambda(2 sigma) - Lambda(sigma)`): expected caught by V5 to
  V8 (the `sigma^-2` term of mode 2 at `sigma` = 400 is of order 1e-3 of 22).
- M4: in the copy's `crates/rcfd-fem/src/rotating.rs`, `RotatingPart::operator` with the geometric stiffness times 0.99.
- M5: in the copy's CSV, Case B `lambda_2` at `eta = 0.1` changed from 0.32120 to 0.32121 (one unit of the last digit).

**Local runs** (brief, task 3), each shell with `CARGO_TARGET_DIR=S/target`, `CARGO_BUILD_JOBS=2`, free commit memory read
before each build (at least 12 GB, else wait): `cargo test -p rcfd-fem --release --test si_rotating_published_beam_f971`
(the run of V, P), F1, the mutations, `cargo fmt -p rcfd-fem --check`, `cargo clippy -p rcfd-fem --all-targets -- -D
warnings`, `python scripts/roadmap_proposals.py check --start 1185`, `python scripts/process_report.py --check`, a script
check of every link of this ADR.

**The registered run.** One full gate on GitHub on the final head, made once: `git push origin
HEAD:refs/heads/gate/f971-published-rotating-blade`, `gh workflow run gate.yml --ref gate/f971-published-rotating-blade -f
os=windows-latest -f shards=4`, waited for in the background. Read: its jobs, its `gate-*` artifacts and logs. Rule
(the brief's): met when every test of `si_rotating_published_beam_f971` is in its test log as `ok` and its set of failed
tests holds no test that is not failed in the base run 49646095945 (at c7260ba40); a failed test outside the base's is this
work's miss until shown otherwise, with the evidence. After it is read, `git push origin --delete
gate/f971-published-rotating-blade`.

## Decision rule

Done for F-971 if V1 to V8, P1 to P8, R1, F1, D and G hold in the registered run and the local runs with no amendment, and
each of M1 to M5 is caught; partial otherwise. A miss is recorded with its number; no limit, set-up or parameter is
changed after a run.

## Not covered

A measured blade or bladed disc (the source is a benchmark solution); the Coriolis case (Case A, the gyroscopic analyses of
F-415 being partial); modes 3 to 5 and the speeds 0.5 to 1.5 of Table 1; a hub radius above zero; a twisted, tapered or
cambered blade. The fan geometry of F-387 and F-406 is not compared with anything here.

## Open questions for the maintainer

1. **Is a benchmark solution of a rotating uniform beam the headline reference of the milestone?** The acceptance allows
   "measured, or a benchmark solution" and "a rotating blade"; the case read is a beam, the idealisation of a rotor blade,
   solved exactly, not a measured blade. Options: (a) accept it as F-971's reference and close the clause; (b) accept it
   and enter a follow-up for a measured rotating blade or bladed disc with an open source; (c) do not accept it. Recommended:
   (b), taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation) only as far as the proposal
   file proposes the follow-up; the status proposed follows the decision rule.

## Amendment 1 (2026-12-16): the registered run with eight shards

Written and committed before the registered run (the gate), after the code commit 83ad02e34. On the maintainer's
instruction of 2026-12-16, sent by the lead ("use more shards to speed up the gates"), the dispatch of the registered run
is `gh workflow run gate.yml --ref gate/f971-published-rotating-blade -f os=windows-latest -f shards=8` in place of
`-f shards=4`. Nothing else changes: the run is made once, its rule, the base run 49646095945 and every limit stay as
registered.

## Addendum 1 (2026-12-16): results of the local runs

Code commit 83ad02e34 (data, manifest entry, fetch script, fragment, test); amendment 1 at 63bcdb318. The registered test
was run once: `cargo test -p rcfd-fem --release --test si_rotating_published_beam_f971` (16.5 s), exit 101.
`Lambda = sigma lambda` of the solids (D2) and the extrapolations (D3):

| Row | Mode | `nu` | `Lambda_inf(400, 800)` | `Lambda_inf(200, 400)` | Table 1 x 100 | Measured | Limit | Met |
|---|---|---|---|---|---|---|---|---|
| V1 / P1 | 1 | 0 | 3.5160146 | 3.5160169 | 3.51600 | 1.46e-5 / 2.3e-6 | 5e-4 | met / met |
| V2 / P2 | 1 | 2 | 3.6217955 | 3.6217985 | 3.62200 | 2.05e-4 / 3.0e-6 | 5e-4 | met / met |
| V3 / P3 | 1 | 5 | 4.0739071 | 4.0738993 | 4.07400 | 9.3e-5 / 7.9e-6 | 5e-4 | met / met |
| V4 / P4 | 1 | 10 | 5.0490215 | 5.0489861 | 5.04900 | 2.15e-5 / 3.5e-5 | 5e-4 | met / met |
| V5 / P5 | 2 | 0 | 22.0347372 | 22.0345446 | 22.03500 | 2.63e-4 / 1.93e-4 | 5e-4 | met / met |
| V6 / P6 | 2 | 2 | 22.5265536 | 22.5263633 | 22.52600 | **5.54e-4** / 1.90e-4 | 5e-4 | **missed** / met |
| V7 / P7 | 2 | 5 | 24.9502421 | 24.9500589 | 24.95000 | 2.42e-4 / 1.83e-4 | 5e-4 | met / met |
| V8 / P8 | 2 | 10 | 32.1199116 | 32.1197300 | 32.12000 | 8.8e-5 / 1.82e-4 | 5e-4 | met / met |

The solids' own values (`sigma` 200, 400, 800), mode 1 at rest 3.5153268, 3.5158444, 3.5159720 and mode 2 at rest
22.0044638, 22.0270244, 22.0328090, are printed by the test with the rest.

**V6 is a miss**, 5.54e-4 against 5e-4; the limit is unchanged and the test is not changed. Diagnosis (not a correction):
for mode 2 the two extrapolations differ by 1.8e-4 to 1.9e-4 at every speed (P5 to P8), against 2e-6 to 3.5e-5 for mode
1, and `Lambda_inf(400, 800)` is the larger in all four. A remainder of order `sigma^-3` would make the later extrapolation
the closer one and their difference shrink; a difference that holds at about 1.9e-4 and is the same at every speed is what
an error growing with `sigma` gives, such as the discretisation of a mesh whose element length over thickness grows with
`sigma` (0.72, 1.4, 2.9 on the fixed 160 by 2 by 2 pattern of D2), which stiffens mode 2 more on the slender solids. So
`Lambda_inf(400, 800)` of mode 2 is likely high by about 2e-4 at every speed; V6 sits 5.5e-4 above the printed value,
whose own rounding allows 5e-4. D3's premise "the mesh error is the same at every `sigma`" did not hold for mode 2 at this
precision. The follow-up proposed below repeats the comparison on solids of fixed element aspect ratio.

**Mutations** (rule 16), each once on a `git archive` copy of 63bcdb318 in S, against `si_rotating_published_beam_f971`.
The unmutated test already fails at V6, so each mutation is listed with the rows it adds:

| Mutation | Caught by |
|---|---|
| M1 spin softening off (committed patch) | V2, V3, V4, V6, V7, V8 (V4 6.15, V8 1.52) |
| M2 stress stiffening off | a loss of stiffness at 126.2 rad/s (the panic of `modes_of`, before any row) |
| M3 exponent 1 in the extrapolation | P4, V5 to V8, P5 to P8 (V5 3.6e-3) |
| M4 geometric stiffness times 0.99 in `RotatingPart::operator` | V2, V3, V4, V6, V7, V8 (V4 0.110) |
| M5 Case B `lambda_2` at `eta = 0.1` 0.32120 to 0.32121 in the CSV | V8 (1.09e-3) |

Five of five caught. The committed patch is `crates/rcfd-fem/tests/si_rotating_published_beam_f971.mutation.patch`
(M1); `git apply --check` exit 0.

**Other checks.** F1 (`python validation-data/fetch_f971.py`) was **not run**: the command was denied to the agent by the
permission system of the session; the PDF's size and SHA-256 in the manifest notes and the script are those of the
download of the reading, made in S before the registration. R1: the fragment holds the eight values with their place, the
CSV 35 rows; `python validation-data/fetch.py verify f971-banerjee-kennedy-2014-rotating-beam` gave `ok`; the
`datapack.rs` check is in the registered run. `cargo clippy -p rcfd-fem --all-targets -- -D warnings`: exit 0.
`cargo fmt -p rcfd-fem --check` fails on this machine before checking anything ("The filename or extension is too long.
(os error 206)", the command line of all of the crate's files); in its place `rustfmt --edition 2021 --check` of the new
test file, with the repository's `rustfmt.toml`: exit 0. D, G, `roadmap_proposals.py` and `process_report.py` are in the
report to the lead, at the head; the registered run (G) is made on the commit of this addendum.

Size (actual): partial; 1; 1; 1; 95000.

**Decision by the registered rule: partial** (V6 missed; F1 not run). F-971's c1 and c2 are met except F1; c3 is met for
15 of 16 rows.

### For the lead: roadmap entries

> Status: partial

> Note entry: ADR 1119, 2026-12-16, partial: Banerjee and Kennedy (2014, J. Sound Vib. 333, Table 1), the in-plane frequencies of a rotating cantilever without Coriolis, read and recorded (fragment, CSV with checksum and licence record, fetch script); the solid solver (Hex20, three slendernesses extrapolated to the beam limit) meets 7 of 8 comparisons at rest and at speed within half a unit of the printed digit and all 8 premise checks; mode 2 at nu = 2 missed (5.5e-4 against 5e-4); the fetch script was not run (denied).

> Gap: Missing: mode 2 at nu = 2 of Table 1 within 5e-4 (5.5e-4; the extrapolation in slenderness leaves about 2e-4 that grows with the element aspect ratio); the fetch script's registered run (denied); a measured rotating blade or bladed disc (the source is a benchmark solution of a uniform beam, ADR 1119 question 1).

> Follow-up (proposed, under F-971 by rule 13 or new, the lead decides): "Structural fan rotor: the published rotating cantilever of ADR 1119 on solids of fixed element aspect ratio", deps F-971; acceptance: Every limit not stated here is registered in the ADR before the run. The comparison of ADR 1119 (Banerjee and Kennedy 2014, Table 1 Case B, modes 1 and 2 at eta = 0, 0.02, 0.05, 0.1, band 5e-4 in sigma lambda) is made again with solids whose element length over section thickness is the same at every slenderness, the remainder of the extrapolation in slenderness measured and registered before the run; all eight comparisons within the band.

> Follow-up (proposed, open question 1, option (b)): "Structural fan rotor: a measured rotating blade or bladed disc from an open source", deps F-971; acceptance: Every limit not stated here is registered in the ADR before the run. A measured case of a rotating blade or bladed disc with its natural frequencies at rest and at speed, from an open source that is read, is recorded as ADR 1119 records its source (fragment, data file with checksum and licence record, fetch script); the solid solver reproduces the measured frequencies within a band registered before the run from the stated measurement uncertainty; a source that cannot be obtained is recorded as not obtained.

The same entries are in `docs/roadmap/proposals/1119-F-971.json`.

## Amendment 2 (2026-12-16): the rows V1 to V8 and P1 to P8 restated without bars

Written before the registered run (the gate). `python scripts/process_report.py --check` reads the table of checks by
splitting each row at `|`; the absolute-value bars of the check cells of rows V1 to V4, V5 to V8 and P1 to P8 split them
into more cells, so the report reads their estimate as their kind. Nothing of a check changes: the same rows, with the
absolute value written `abs(...)`:

- V1 to V4: check `abs(Lambda_1,inf(400, 800) - 100 lambda_1)` at `nu` = 0, 2, 5, 10 against Table 1 Case B; limit <= 5e-4
  each; source Banerjee and Kennedy 2014, Table 1 (p. 20), half a unit of the fifth printed decimal (D4); estimate 2.5e-4;
  margin 2; kind code verification (a published benchmark solution).
- V5 to V8: the same for `Lambda_2`; the same limit, source, estimate, margin and kind.
- P1 to P8: check `abs(Lambda_i,inf(400, 800) - Lambda_i,inf(200, 400))`, modes 1 and 2 at the four speeds; limit <= 5e-4
  each; source the same band (D4); estimate 5e-5; margin 10; kind solution verification.

| Id | Kind |
|---|---|
| V1 to V4 | code verification (a published benchmark solution) |
| V5 to V8 | code verification (a published benchmark solution) |
| P1 to P8 | solution verification |

The report reads the kind column of the first table, which has one, so this table does not change what it reads; the
three rows stay listed by it until the lead names them in `docs/process/exceptions/registration-kind.txt`, which is not
this work's file.

## Amendment 3 (2026-12-16): the missed row V6 kept as an ignored known-miss record

Written and committed alone, before the code it covers, after the registered run 49815654326 (addendum 1 and the report).
On the maintainer's word of 2026-12-16, sent by the lead (a missed check may be kept as an ignored known-miss record, rule
2; it overrides the goal line's "no test ignored" here), the test file is split:

- `v1_to_v8_p1_to_p8_lag_frequencies_against_banerjee_kennedy_table_1` is replaced by
  `v1_to_v5_v7_v8_p1_to_p8_lag_frequencies_against_banerjee_kennedy_table_1`, which checks every row of the table of
  checks but V6, each with its limit 5e-4 unchanged, and runs.
- V6 becomes `v6_mode_2_at_nu_2_against_table_1_known_miss`, `#[ignore]` with the reason "ADR 1119: V6 missed, 5.54e-4
  against 5e-4 in run 49815654326; the extrapolation in slenderness leaves about 2e-4 that grows with the element aspect
  ratio"; it computes the same value and asserts the same limit 5e-4, unchanged.

The set-up, the solids, the extrapolation and every limit stay as registered; no row is loosened. The committed mutation
patch (M1) is made again against the new file, and must make the running test fail. Local runs, each once, with
`CARGO_BUILD_JOBS=2`: the running test without the patch (expected to pass, since its rows were met in the registered
run), and with the patch applied on a copy in S (expected to fail). The ignored record is not run again. No further gate
run is made: the split changes only this work's own new test file.

## Addendum 2 (2026-12-16): the registered run, the known-miss split and the decision

**The registered run** was gate run 49815654326 on ffa0f12e1, windows-latest, **8 shards** (amendment 1; the lead's
later withdrawal of the 8 shards came after the dispatch, and the run was not made again). Shards 2, 5, 6 and 7 failed. Its
failed tests: `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`z3c_solid_files_accepted_and_no_violation` (all three failed in the base run 49646095945),
`v1_to_v8_p1_to_p8_lag_frequencies_against_banerjee_kennedy_table_1` (this work's: V6 5.5358e-4, MISSED; the 15 other rows
bit for bit as in addendum 1) and `rcfd-project/write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`
(not failed in the base; it failed in both of its runs, and the gate's attribution names merges already on main, ADRs 0832
to 0835, not this work, whose diff holds no file of `rcfd-project` or of a crate it depends on). The datapack tests
(`manifest_is_valid_and_covers_the_roadmap_datasets`, `in_repo_tables_match_their_recorded_checksums`), `baseline_hashes`
and `docs_site` passed. G: **missed** (this work's test failed, by V6). The branch `gate/f971-published-rotating-blade` was
deleted from origin after the run was read.

**After the run, by amendment 3** (the maintainer's word of 2026-12-16, sent by the lead): V6 is the ignored record
`v6_mode_2_at_nu_2_against_table_1_known_miss` (limit 5e-4 and assertion unchanged, measured 5.54e-4), and the running test
is `v1_to_v5_v7_v8_p1_to_p8_lag_frequencies_against_banerjee_kennedy_table_1`. Runs, each once, with `CARGO_BUILD_JOBS=2`:
without the patch, `test result: ok. 1 passed; 0 failed; 1 ignored` (exit 0); with the committed patch (M1, made again
against the split file) on a copy in S, V2, V3, V4, V7 and V8 MISSED, `FAILED. 0 passed; 1 failed; 1 ignored` (exit 101).
`cargo clippy -p rcfd-fem --all-targets -- -D warnings`: exit 0; `rustfmt --check` of the file: exit 0. No further gate
run is made: the split changes only this work's own new test file.

**F1** stays not run: the command was denied to the agent by the session's permission system, and it is reported to the
maintainer as it is.

**Open question 1** was answered on the maintainer's word of 2026-12-16, sent by the lead: option (b), the uniform-beam
benchmark is accepted as the published reference of F-971, and a measured rotating blade is a follow-up (the lead records
the answer on main).

Size (actual): partial; 1; 1; 1; 95000.

**Decision by the registered rule: partial**: V6 missed (an ignored known-miss record), F1 not run, G missed by V6.

### For the lead: roadmap entries (they replace those of addendum 1)

> Status: partial

> Note entry: ADR 1119, 2026-12-16, partial: Banerjee and Kennedy (2014, J. Sound Vib. 333, Table 1), the in-plane frequencies of a rotating cantilever without Coriolis, read and recorded (fragment, CSV with checksum and licence record, fetch script) and accepted as the published reference; the solid solver (Hex20, three slendernesses extrapolated to the beam limit) meets 7 of 8 comparisons at rest and at speed within half a unit of the printed digit and all 8 premise checks; mode 2 at nu = 2 missed (5.5e-4 against 5e-4), kept as an ignored known-miss record; the fetch script was not run (denied).

> Gap: Missing: mode 2 at nu = 2 of Table 1 within 5e-4 (5.5e-4, an ignored known-miss record; the extrapolation in slenderness leaves about 2e-4 that grows with the element aspect ratio); the registered run of the fetch script (denied to the agent).

The two follow-ups of addendum 1 stand as written there. The same entries are in `docs/roadmap/proposals/1119-F-971.json`,
checked with `python scripts/roadmap_proposals.py check --start 1192` (F-1192, F-1193).
