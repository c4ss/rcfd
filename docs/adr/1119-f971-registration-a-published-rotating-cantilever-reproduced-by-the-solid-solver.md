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
