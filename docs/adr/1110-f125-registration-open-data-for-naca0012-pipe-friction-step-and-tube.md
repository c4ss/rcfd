# ADR 1110: F-125 registration: open data for NACA 0012, pipe friction, the backward-facing step and the tube

Status: **REGISTERED 2026-12-16, written before any code of F-125 and before any run of its checks.** Before this text
nothing of this record was written in the repository and nothing of it was compiled or run. Sources were fetched and
read, and the arithmetic below was done, in a scratch folder. Results go in the addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f125-validation-pack-open-data.md` ([the brief](briefs/f125-validation-pack-open-data.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f125-validation-pack-open-data`, fixed base 862fa34c4 (the brief's commit; never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f125-validation-pack-open-data-scratch`, with `CARGO_TARGET_DIR` in it and
`CARGO_BUILD_JOBS=2`.

Size (agent): done; 0; 0; 1; 60000

## The part registered

The gap of F-125 less the compressor and rotor data: the AGARD NACA 0012 data, Armaly's backward-facing-step numbers, the
Moody table and the tube local-Nusselt table, each with a fetch script, checksum and licence record, each source opened
and read, or recorded as not obtainable with what was tried. No solver code. F-125's acceptance: "Each dataset has a
fetch script, checksum and licence record; CI never reads from any proprietary install; validation reports list data
provenance".

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. The F-125 entry of `docs/roadmap.json` (by a script).
[ADR 0064](0064-wave31c-reference-reading.md) sections 2, 4, 5 and 6 and its list of data not obtained (what was tried
before). `validation-data/fetch.py`, the shape of `validation-data/manifest.json`, `crates/rcfd-io/src/datapack.rs`
(`Manifest::validate`), `crates/rcfd-io/tests/datapack.rs`, the head of `crates/rcfd-api/tests/validation_refs_w31c.rs`,
the in-repo Ladson subset `validation-data/reference/w31c_naca0012_ladson1988_80grit_cl_cd.csv`, the
[tolerance table](../process/tolerances.md), and the head of `.github/workflows/gate.yml`.

Sources fetched on 2026-12-16 (none is a vendor's):

1. W. J. McCroskey, "A Critical Assessment of Wind Tunnel Results for the NACA 0012 Airfoil", NASA TM 100019,
   USAAVSCOM TR 87-A-5, October 1987; presented at the AGARD Fluid Dynamics Panel symposium "Aerodynamic Data Accuracy
   and Quality", Naples, 28 September to 2 October 1987 (footnote, p. 1-1), i.e. AGARD CP-429 paper 1. NTRS 19880002254,
   `https://ntrs.nasa.gov/api/citations/19880002254/downloads/19880002254.pdf`, 1063446 bytes, SHA-256
   `9d392eb460a927dff295dda3d11f2a3042eba3b5a85e6b518be6e231fd5f99ef`; NTRS rights determination
   GOV_PUBLIC_USE_PERMITTED. Read from the text and from an image of p. 1-4: Eq. (1)
   `beta Cl_alpha = 0.1025 + 0.00485 log(Re/10^6)` per degree, for `2 x 10^6 < Re < 2 x 10^7`, rms error 0.00024;
   Eq. (2) `Cd0 = 0.0044 + 0.018 Re^-0.15` (Group 1, no trip); Eq. (3) `Cd0 = 0.0017 + 0.91/(log Re)^2.58` (Group 1,
   tripped); Group 2 is data that agree with Eqs. 1 to 3 "to within +-0.0040 for beta Cl_alpha and to within +-0.0010
   for Cd0" (p. 1-4). Fig. 3 plots `beta Cl_alpha = 2 pi` as a separate line, so `beta` is the compressibility factor
   `sqrt(1 - M^2)`. P. 1-7, summary point 1: "In the subsonic range M < 0.5, Cl_alpha is given by Eqn. 1 to within
   +-2%". The footnote of p. 1-13 says the tabulations are available from the author on request: none is printed.
2. J. Nikuradse, "Laws of Flow in Rough Pipes", NACA TM 1292 (1950), translation of VDI-Forschungsheft 361 (1933).
   NTRS 19930093938, `https://ntrs.nasa.gov/api/citations/19930093938/downloads/19930093938.pdf`, 35645027 bytes,
   SHA-256 `34d0c37180c5feeaae052f7bf5ee8763ea6280d749857d818f8d0d7938c026bc`; GOV_PUBLIC_USE_PERMITTED. Tables 2 to 7
   (pp. 31 to 36) read from page images at 250 dpi: per relative roughness r/k = 507, 252, 126, 60, 30.6, 15 the columns
   ū, ν, dp/dx, log Re, log(100 λ), 1/sqrt(λ) - 2 log r/k, log(v* k/ν), with `Re = ū d/ν` and
   `λ = (dp/dx) d / q` (the legend of each table).
3. L. F. Moody, "Friction Factors for Pipe Flow", Trans. ASME 66 (1944) 671; a scanned copy at
   `http://web.archive.org/web/2015/http://www.ipt.ntnu.no/~asheim/TPG4135/Moody.pdf` (the copy Wikipedia cites; ASME
   copyright, so not pinned or redistributed). Pages 671 and 672 read from images: f is given as a function of ε/D and R
   by Fig. 1, a chart drawn on Colebrook's function and Nikuradse's tests. No table is printed on those pages.
4. R. V. Westphal, J. P. Johnston, J. K. Eaton, "Experimental Study of Flow Reattachment in a Single-Sided Sudden
   Expansion", NASA CR 3765 (1984), NTRS 19840010503: a turbulent study that cites Armaly, Durst and Schönung (1980) only.
   Not a source of Armaly's numbers.
5. R. Viskanta, ANL-6441, OSTI 4809736: laminar heat transfer in concentric annuli (analogue computer); no tube table.

Not obtained, with what was tried (each recorded in the manifest as unresolved, with this reason):

* AGARD AR-138 (1979), the data base with the NACA 0012 case: a web search found only a Scribd upload (login) and an
  unofficial download page; no NATO STO, DTIC or NTRS copy. McCroskey (source 1), the AGARD CP-429 assessment of the
  NACA 0012 data, is used instead.
* Armaly et al. (1983) reattachment lengths: the paper (read in ADR 0064 from the washington.edu copy) gives them only in
  figures 4 and 14; Cambridge is paywalled; NASA CR 3765 does not reproduce them; no open tabulation was found.
* A numeric Moody table: the original (source 3) has none; the measured data under its rough-pipe part are Nikuradse's
  (source 2), which this record adds.
* The tube local-Nusselt table: Sellars, Tribus and Klein's report (DTIC ADA280848, Deep Blue 2027.42/7510) answered
  HTTP 403 to a fetch, and a further attempt through Deep Blue and the Internet Archive was refused by this agent's
  permission system; Shah and London is a book; source 5 is for annuli.

## Arithmetic beforehand

On the in-repo Ladson subset (TM 4074, Re = 6 x 10^6, M = 0.15, 80 grit, tripped; ADR 0064 section 6): the least-squares
slope over the five rows with |α| <= 4.04 deg is 0.107991 per degree; `beta = sqrt(1 - 0.15^2) = 0.988686`;
`beta Cl_alpha = 0.106769`. Eq. (1) at Re = 6 x 10^6 gives 0.106274: relative difference 0.47 %. `2 pi` per radian is
0.109662 per degree, 3.19 % from Eq. (1). Eq. (3) at 6 x 10^6 gives Cd0 = 0.008228 against Ladson's 0.00809 at
α = -0.05 deg: 1.4 x 10^-4. Eq. (2) gives 0.006132: 1.96 x 10^-3 from Ladson.

Nikuradse subset: the last four rows of the last block of each of Tables 2 to 7 (24 rows, the highest Re of each r/k).
Identity `log Re = log10(ū d/ν)`, bound per row the sum of the half-units of the printed digits of ū, ν and d carried
through the logarithm plus the half-unit of the printed log Re. Three rows break it as printed: Table 2, ū = 835
(5.929 printed, 5.985 computed; 735 fits), and Table 4, ū = 301 and 326 (ν printed .0081; 5.525 and 5.560 printed, 5.567
and 5.601 computed; .0089 fits both). They are transcribed as printed. The printed column 1/sqrt(λ) - 2 log r/k misses
its printed-digit bound from log(100 λ) by up to 0.012 in five rows (four in Table 2, systematically): the author
evidently computed it from unrounded λ, so no check is registered on that column.

## Design

New files only. Nothing in `crates/*/src`, `cases/`, `validation-data/manifest.json` or any golden changes.

* `validation-data/manifest-f125.json`: an `rcfd-data-manifest` version 1 document, the format of `manifest.json`,
  with five datasets: `f125-mccroskey1987-naca0012-agard` and `f125-nikuradse1933-rough-pipe` (available: the source
  PDF by its NTRS URL with SHA-256 and bytes, and the transcribed CSV as a `local` file with its SHA-256), and
  `f125-agard-ar138-naca0012`, `f125-armaly1983-step-reattachment` and `f125-tube-local-nusselt` (unresolved, with the
  reasons above). Each has a licence record. `case` is null in all five, so `rcfd cases list` is unchanged. The fetch
  script is the existing `validation-data/fetch.py` with `--manifest validation-data/manifest-f125.json`. A separate
  file because `manifest.json` is not a new file and another agent of this wave works on the compressor data; joining
  them is question 1.
* `validation-data/reference/f125_mccroskey1987_naca0012_correlations.csv`: Eqs. (1) to (3) as coefficients, with
  their validity range and page.
* `validation-data/reference/f125_nikuradse1933_rough_pipe_tm1292.csv`: the 24 rows, every printed column but U/ū and
  the 2.83/sqrt(λ) - C column, as printed (leading zeros added), with the table number, r/k, log r/k, k and d of the block.
* `crates/rcfd-io/tests/datapack_f125.rs`: the checks below; std and `rcfd_io::datapack` only, no network.
* `crates/rcfd-io/tests/datapack_f125.mutation.patch`: mutation M1 (rule 16).
* `docs/reference-data.d/1110-F-125.part` (rule 4) and `docs/roadmap/proposals/1110-F-125.json` (rule 9).

## Checks

All in `cargo test -p rcfd-io --release --test datapack_f125`, run locally once and in the registered gate run.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | `c1_manifest_f125_is_valid_with_checksums_and_licences`: `Manifest::validate` of `manifest-f125.json` gives no problem; its five ids are present, two available and three unresolved; each available dataset has one `ntrs.nasa.gov` URL whose SHA-256 and bytes equal those of sources 1 and 2 above, and one `local` CSV that `Manifest::verify` finds Ok; no URL or path names a proprietary install | exact | F-125 acceptance (fetch script, checksum, licence record; no proprietary install); tolerance row 1 (equal hash) | exact | 1 | code verification |
| C2 | `c2_nikuradse_log_re_identity_fails_exactly_on_the_three_misprints`: per row `abs(log10(ū d/ν) - log Re) <= ` the printed-digit bound above; the set of rows that break it is exactly {(2, 835), (4, 301), (4, 326)} | the published digits; that set | tolerance row "Agreement with a published value" (the published digits) | 21 rows within, max 0.0046 of 0.0053; 3 rows out by >= 0.041 | >= 1.15 | code verification |
| C3 | `c3_ladson_lift_slope_within_two_percent_of_mccroskey_eq1`: `beta` times the least-squares slope of the Ladson rows with abs(α) <= 4.04, against Eq. (1) at Re 6 x 10^6 with the CSV's coefficients | relative <= 2 % | McCroskey 1987, p. 1-7, point 1 | 0.47 % | 4.3 | validation |
| C4 | `c4_ladson_cd0_within_group2_band_of_mccroskey_eq3`: Ladson Cd at α = -0.05 against Eq. (3) at Re 6 x 10^6 | abs <= 0.0010 | McCroskey 1987, p. 1-4 (Group 2 band for Cd0) | 1.4 x 10^-4 | 7.3 | validation |
| N1 | `n1_untripped_eq2_misses_ladson_cd0`: Eq. (2) against the same Ladson Cd | abs >= 0.0010 | the row of C4, the other way round | 1.96 x 10^-3 | 1.96 | negative control |
| N2 | `n2_thin_airfoil_slope_misses_eq1`: `2 pi` per radian against Eq. (1) at 6 x 10^6 | relative >= 2 % | the row of C3, the other way round | 3.19 % | 1.6 | negative control |
| D1 | at the head H: `git diff --name-only 862fa34c4 H` names only the owned files below, every one of them added (status A) | exact | rule 3; the brief's owned files | exact | 1 | unchanged default output |
| G1 | the registered run (below) | its rule | the brief | met | 1 | unchanged default output |

C3 and C4 compare one measured data set with a correlation of measured data; they run no solver.

Mutations, each on a scratch copy against the one test named:

* M1 (committed as `datapack_f125.mutation.patch`): Table 6 row ū 934 written as 943 in the Nikuradse CSV; expect C2 to
  fail (`# expect-fail: cargo test -p rcfd-io --release --test datapack_f125 c2_`).
* M2: Eq. (1)'s `b` written 0.0485 in the McCroskey CSV; expect C3 to fail.
* M3: one hex digit of the Nikuradse PDF's SHA-256 changed in `manifest-f125.json`; expect C1 to fail.

Rule 7 locally: the new test file, `cargo fmt -p rcfd-io --check`, `cargo clippy -p rcfd-io --all-targets -- -D
warnings`, `python scripts/roadmap_proposals.py check --start 1184`, `python scripts/process_report.py --check`, and a
link check of this ADR by script. Not run locally, by the brief: `--lib`, `baseline_hashes`, `docs_site`; no solver or
shared file is touched, and the gate runs them.

**The registered run.** One full gate on GitHub on the final head:
`git push origin HEAD:refs/heads/gate/f125-validation-pack-open-data`, then
`gh workflow run gate.yml --ref gate/f125-validation-pack-open-data -f os=windows-latest -f shards=4`, waited for in the
background, read from its jobs, `gate-*` artifacts and logs, then `git push origin --delete
gate/f125-validation-pack-open-data`. Rule G1: the run is met when every test of `datapack_f125` is in its test log as ok
and its set of failed tests holds no test that is not failed in the base run 49646095945 (c7260ba40); a failed test
outside the base's is this work's miss until shown otherwise, with the evidence. It is made once.

**Owned files, and no other:** this ADR; `validation-data/manifest-f125.json`; the two CSVs above;
`crates/rcfd-io/tests/datapack_f125.rs`; `crates/rcfd-io/tests/datapack_f125.mutation.patch`;
`docs/reference-data.d/1110-F-125.part`; `docs/roadmap/proposals/1110-F-125.json`.

## Decision rule

Done for the registered part if C1 to C4, N1, N2 and D1 hold in the registered run with no amendment, G1 is met and M1
to M3 are each caught; partial otherwise. A source recorded as not obtainable with what was tried meets its clause of
this part, as the brief says. F-125 itself stays partial: its compressor and rotor data belong to another brief, and the
four sources not obtained remain a gap.

## Not covered

No solver comparison with the new data (no NACA 0012 or rough-pipe run). The Nikuradse column 1/sqrt(λ) - 2 log r/k
is stored but not checked (see above). Only 24 of Nikuradse's rows are transcribed. The tables of Nikuradse's velocity
profiles (Tables 8 to 13) are not transcribed. AGARD AR-138, Armaly's numbers and the tube local-Nusselt table are not
obtained.

## Amendment 1 (2026-12-16): kinds of N1 and N2, and one citation

Written after the local runs of C1 to C4, N1 and N2 and before the registered run; it changes no check, limit, test,
data file or decision rule. `python scripts/process_report.py --check` named three defects of the text above:

* Rows N1 and N2 give the kind "negative control", which is not one of the four of rule 14. As meant, each takes the
  kind of the check it controls (the [tolerance table](../process/tolerances.md), the paragraph under the table): N1
  (of C4) and N2 (of C3) are of kind validation. The registration cannot be edited, so the lead is asked to list
  `1110-f125-registration-open-data-for-naca0012-pipe-friction-step-and-tube.md: N1` and `...: N2` in
  `docs/process/exceptions/registration-kind.txt`.
* Source 4 names Armaly, Durst and Schönung (1980) only as cited by NASA CR 3765; that paper was not read and is not
  used.

| Id | Kind |
|---|---|
| N1 | validation |
| N2 | validation |

## Addendum 1: results (2026-12-16)

Code head 67de50a9d (registration 5c0482171, data and tests b8d1750a4, mutation patch 911a73110, Amendment 1
67de50a9d). The registered run is gate run 49806872090 on 67de50a9d (windows-latest, 4 shards), made once; the branch
`gate/f125-validation-pack-open-data` was deleted from origin after it was read.

| Id | Limit | Local (release, before the run) | Registered run 49806872090 | Met |
|---|---|---|---|---|
| C1 | exact | ok | ok (shard 3) | met |
| C2 | the published digits; failing set {(2, 835), (4, 301), (4, 326)} | 21 rows within (max 0.0046 of 0.0053), the three rows out by 0.0556, 0.0416, 0.0412 | ok (shard 1) | met |
| C3 | relative <= 2 % | 0.106769 against 0.106274, 0.47 % | ok (shard 2) | met |
| C4 | abs <= 0.0010 | 0.00809 against 0.008228, 1.38 x 10^-4 | ok (shard 4) | met |
| N1 | abs >= 0.0010 | 1.958 x 10^-3 | ok (shard 3) | met |
| N2 | relative >= 2 % | 3.19 % | ok (shard 1) | met |
| D1 | only the owned files, all added | seven files, all A, at 67de50a9d | (same commit) | met |
| G1 | every datapack_f125 test ok; no failed test outside the base 49646095945 | | six of six ok; failed: the base's four (feature_registry_f1112 and f1113 `z3c_solid_files_accepted_and_no_violation`, `rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`) and one more, `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (shard 1) | see below |

The one failure outside the base: N3 of ADR 0834 (F-998), "N3: no partial read: Counts { full: 111, partial: 0,
sharing: 0, absent: 624, other: 0 }". It passed in the base run. Evidence that it is not this work's: the test writes and
reads only files it creates in the temporary folder (`readers::hammer`, lines 41 to 66 of its file) and reads no file of
the repository; `git diff 862fa34c4 67de50a9d` touches no file of `crates/rcfd-project`, no `src` of any crate and no
Cargo file; its outcome needs a reader thread to meet a write half done, which depends on thread timing on the runner.
The run's own attribution names ADR 0834 and earlier merges, none of this work. It is not run again (rule 2).

Mutations, on a scratch copy of 67de50a9d, each against its one test: M1 (Table 6 ū 934 written 943) caught by C2;
M2 (Eq. (1) `b` = 0.0485) caught by C3; M3 (one hex digit of the Nikuradse PDF's SHA-256) caught by C1.

Rule 7, locally: `cargo fmt -p rcfd-io --check` passed after rustfmt laid out the new test file (layout only, before the
commit); `cargo clippy -p rcfd-io --all-targets -- -D warnings` passed. `python validation-data/fetch.py --manifest
validation-data/manifest-f125.json fetch` downloaded both PDFs and verified their SHA-256. Not run locally, by the brief:
`--lib`, `baseline_hashes`, `docs_site` (the gate ran them). `python scripts/process_report.py --check` names the kinds
of N1 and N2 (Amendment 1; for the lead's exceptions list) and two generated pages not current (`docs/adr/index.md`,
`docs/reference-data.md`, left to the lead).

Deviations: Amendment 1 (kinds and one citation; no check changed). This addendum and the proposal file are committed
after the run, which covered the code head.

Size (actual): partial; 0; 0; 2; about 90000.

Decision by the registered rule: **partial**. Every check held in the registered run and every mutation was caught, but
the rule asks for no amendment and Amendment 1 was made; G1 holds only by its clause "until shown otherwise", with the
evidence above. F-125 stays partial in any case.

## Open questions for the maintainer

1. Join `manifest-f125.json` into `manifest.json`? (a) the lead appends the five entries to `manifest.json` at a merge
   after the compressor brief's, so `rcfd data list` shows them; (b) keep two manifests. Recommendation: (a).
2. Read Armaly's reattachment lengths off figures 4 and 14 (digitising, as TMR did for Gregory)? (a) yes, as a new
   item with its own registration; (b) no, wait for a tabulation. Recommendation: (b), since ADR 0064 declined it and a
   digitised figure is not a printed number.

## For the lead: roadmap entries

> F-125: status partial.

> ADR 1110, 2026-12-16, partial: open NTRS copies read and pinned (McCroskey's AGARD CP-429 NACA 0012 correlations, 24 Nikuradse rough-pipe rows with three printed misprints kept) in manifest-f125.json with six checks met in gate run 49806872090; AGARD AR-138, Armaly's lengths and the tube local-Nu table recorded as not obtained; partial for Amendment 1.

> Gap: Hannover compressor data unresolved and Rotor 37 numbers not transcribed (compressor brief). NACA 0012 and compressor data not compared with a solver. Not obtained: AGARD AR-138, Armaly's reattachment lengths (figures only), the tube local-Nu table (Sellars-Tribus-Klein refused, HTTP 403). Moody prints no table; Nikuradse's TM 1292 rows stand in (ADR 1110). manifest-f125.json not yet joined to manifest.json.
