# ADR 1166: F-111 registration: the Sutherland air-viscosity miss and an opt-in Kadoya law

Status: **REGISTERED 2026-12-16, written before any code of F-111 in this work and before any run of its checks.** What
was done before this text: reading (below) and the arithmetic of "Estimates" (a Python script in the scratch folder). No
library code, test, patch or workflow of this work exists yet, and nothing was built or run. Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f111-sutherland-viscosity-miss.md` ([the brief](briefs/f111-sutherland-viscosity-miss.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f111-sutherland-viscosity-miss`,
at the brief's commit 4e585de40 (`4e585de40eaba3e31b20f25f1bf06b3cb3b26c82`), the base B of this work. Scratch folder
`E:/projects/cfd/w49i-work/f111-sutherland-viscosity-miss-scratch` (S below).

Size (agent): partial; 1; 0; 1; 120000

## The item and this part of it

The acceptance of F-111 (read from `docs/roadmap.json` by a script), unchanged:

> Air/water properties within 1 percent of published tables; mixture rules unit-tested; no third-party licensed data (no REFPROP files) is shipped

Its gap names the Sutherland air-viscosity miss (-1.08 % at 400 K, -1.46 % at 500 K), IF97 regions 3 and 5, backward
equations, critical enhancements, case-schema keys, and unverified mixture-rule formulas and PR/RK constants. This
registration covers only the first: **(a)** the diagnosis of the miss, and **(b)** an opt-in air-viscosity law, from a
public source, that meets the 1 % of the first clause for the viscosity of air at 300, 400 and 500 K against the same
table. The 1 % stands; no existing test is edited; the existing `sutherland_air_viscosity_within_1pct_300_to_500_k_known_miss`
stays as it is, a true record of the Sutherland law.

## What was read

- `AGENTS.md`, the rules (version 6) and the brief, in full, before anything else.
- The entry of F-111 in `docs/roadmap.json` (by a script): acceptance, gap and note.
- `crates/rcfd-core/src/fluids.rs`: the air transport laws (`air_viscosity_law`, the cubic fit laws) and the tests
  `air_cp_conductivity_fit_laws_within_1pct_and_sutherland_viscosity_within_1p5pct_300_to_500_k` and
  `sutherland_air_viscosity_within_1pct_300_to_500_k_known_miss`; `crates/rcfd-core/src/materials.rs` (`PropertyLaw`).
- `docs/reference-data.d/0000-base.part`, section "Material property library (F-111)": the reference the existing tests
  compare against, M. L. Huber, "Viscosity of Gases", CRC Handbook of Chemistry and Physics (NIST publication page,
  pub_id 926439), air at 100 kPa: 13.3, 18.5, 23.1, 27.1, 30.8 uPa s at 200, 300, 400, 500, 600 K (3 digits), and the
  measured Sutherland deviations; the row "F-111 Sutherland air viscosity" of the known-miss table of the same file.
- `docs/process/tolerances.md` (provisional version 1).
- **K. Kadoya, N. Matsunaga and A. Nagashima, "Viscosity and Thermal Conductivity of Dry Air in the Gaseous Phase",
  J. Phys. Chem. Ref. Data 14, 947-970 (1985), DOI 10.1063/1.555744**, fetched 2026-12-16 from NIST's public reprint
  `https://srd.nist.gov/jpcrdreprint/1.555744.pdf` (2725186 bytes, sha256
  `985428589472f6316af725b12d5ce1aaf3fed08cd29ff175ddf13e606da5d46e`), read as text and, for Tables 7 and 8, as page
  images (pp. 953, 954). Used: Eq. (3), (3a)-(3d), p. 956; Table 7, p. 953; Table 8, p. 954; Table 3 (dry air 28.9644
  kg/kmol), p. 950; Table 2 (effect of a 1 % density change, at most 0.0012 % for the viscosity at 0.1 MPa above 200 K),
  p. 949; section 3.4, p. 959. It is a journal paper of NIST's reference-data series, not a vendor document and not a
  data file; only its equation and the 13 printed constants are transcribed.
- Tried and not used: E. W. Lemmon and R. T. Jacobsen, Int. J. Thermophys. 25, 21-69 (2004): no copy could be fetched
  (the NIST-hosted PDF answered 404), so nothing of it is used.

## Diagnosis (clause a)

The existing law is Sutherland's two-constant form with the constants 1.716e-5 Pa s at 273.15 K and S = 110.4 K. Against
Huber's table it gives -0.22, -1.08, -1.46 % at 300, 400, 500 K (measured in 2026-10, `0000-base.part`). Against a second,
independent correlation of measurements, Kadoya et al. Eq. (3) at 100 kPa, the same law gives (arithmetic of S)
-0.59, -1.06, -1.59 %. Kadoya's Eq. (3) itself agrees with Huber's table within +0.37, -0.02, +0.13 %. So the miss is not
an artefact of the 3-digit table: two published tables agree with each other within 0.4 % and both lie more than 1 % above
the Sutherland law at 400 and 500 K. It is the law's own error with these constants, which fix the slope from data near
room temperature. Kadoya et al. say of the older correlations, section 3.4 p. 959: most "give systematically lower values
than Eq. (3) at higher temperatures, since these correlations are based on the data shown in Fig. 4" (the older data). A
two-constant Sutherland law cannot be refitted to meet 1 % here without fitting S to the very table it is checked
against (the circularity the cubic fit laws already have); that is not done.

## Design (clause b)

One additive public function in `crates/rcfd-core/src/fluids.rs`, after the existing air laws:

`pub fn air_viscosity_kadoya(t: f64, density: f64) -> f64`, the viscosity of dry air in Pa s by Kadoya et al. Eq. (3):
`eta = H [eta0(Tr) + d_eta(rho_r)]`, `eta0 = A1 Tr + A0.5 Tr^0.5 + sum_{i=-4..0} A_i Tr^i`, `d_eta = sum_{i=1..4} B_i rho_r^i`,
`Tr = T / 132.5 K`, `rho_r = rho / 314.3 kg/m^3`, `H = 6.16090e-6 Pa s`, with A1 0.128517, A0.5 2.60661, A0 -1.00000,
A-1 -0.709661, A-2 0.662534, A-3 -0.197846, A-4 0.00770147, B1 0.465601, B2 1.26469, B3 -0.511425, B4 0.274600 (Table 7).
Valid 85-2000 K, to 100 MPa, gaseous phase (p. 947, Fig. 2); density 0 gives the dilute-gas value. It is opt-in: nothing
calls it but the new tests; `air_viscosity_law`, `PropertyLaw` and every case, schema key and output are untouched. It is
not a `PropertyLaw` variant, because adding a variant changes a public enum that other crates match; a case-schema key for
it is part of the gap's "case-schema keys for the library", not of this part.

The reference values (Kadoya's constants and the Table 8 values used) go in the new fragment
`docs/reference-data.d/1166-F-111.part` (rule 4).

## Estimates (arithmetic done before any code, `S/est.py`)

Density for the tests: ideal gas, `rho = p M / (R T)`, M = 28.9644e-3 kg/mol (Table 3), R = `R_UNIVERSAL`. Kadoya's table
used real-gas densities; air at 0.01 and 0.1 MPa and 300-650 K has |Z - 1| below 1e-3, which by Table 2 moves the
viscosity by less than 1e-5 relative.

- Eq. (3) at 0.01 MPa minus Table 8 (uPa s), 300..650 K by 50 K: -0.0009, -0.0035, -0.0015, -0.0003, -0.0010, +0.0016,
  -0.0010, +0.0007 (max 0.0035); at 0.10 MPa: -0.0013, +0.0048, -0.0043, -0.0039, +0.0048, -0.0032, +0.0038, -0.0049
  (max 0.0049). Table 8 values used: 0.01 MPa 18.56, 20.90, 23.09, 25.16, 27.13, 29.01, 30.82, 32.56; 0.10 MPa 18.57,
  20.90, 23.10, 25.17, 27.13, 29.02, 30.82, 32.57.
- Eq. (3) at 100 kPa against Huber: +0.372 % (300 K), -0.019 % (400 K), +0.128 % (500 K).
- Sutherland (default law) against Huber at 500 K: -1.461 %; against Eq. (3) at 100 kPa: -1.587 %.

## Table of checks

All in the new file `crates/rcfd-core/tests/f111_air_viscosity_kadoya.rs` (header: ADR 1166, F-111), fixed now.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V1 | acceptance clause 1, air viscosity: `kadoya_air_viscosity_within_1pct_of_huber_300_to_500_k`, Eq. (3) at 100 kPa against Huber 18.5, 23.1, 27.1 uPa s at 300, 400, 500 K | \|rel\| <= 1 % at each | acceptance of F-111 ("within 1 percent of published tables"); the 300-500 K range of the 2026-10 registration (`0000-base.part`) | 0.372 % max | 2.7 | validation (against a published table of measured air; the table is itself a correlation of measurements) |
| T1 | transcription: `kadoya_eq3_reproduces_table_8_at_0p01_and_0p1_mpa`, Eq. (3) against the 16 Table 8 values above | \|diff\| <= 0.0051 uPa s at each | tolerances.md row "Agreement with a published value": the published digits where the same problem is reproduced: half a unit of the last printed digit (0.005) plus 1e-4 for the density source (Table 2 bound times 1e-3 in Z, rounded up) | 0.0049 max | 1.04 | code verification |
| N1 | negative control and diagnosis: `sutherland_misses_1pct_at_500_k_against_huber_and_kadoya`, the default `air_viscosity_law()` at 500 K | rel. to Huber <= -1 %, and rel. to Eq. (3) at 100 kPa <= -1 % | the limit of V1, the other way round (tolerances.md, negative controls) | -1.461 %, -1.587 % | 1.46, 1.59 | validation (negative control) |
| D1 | defaults: `git diff --numstat B..H -- crates` shows zero deleted lines; no file under `crates/rcfd-api/tests/baseline_hashes.rs`, a golden, a hash table or an existing test in `git diff --name-only B..H` | exact | rule 3; tolerances.md row "Bit-identity of default output" | 0 deletions | exact | unchanged default output |
| G1 | the registered run (below) | its rule | the brief, task 4 | met | - | all |

No timing check and no ignored test is registered. No shared solver file is touched, so `baseline_hashes` is not run
locally; the gate runs it.

## Negative controls and mutations (rule 16)

N1 above. Mutations, each on a scratch copy of the head, run against the test named:

| Id | Mutation (in `air_viscosity_kadoya`) | Expected to be caught by | Predicted size |
| --- | --- | --- | --- |
| M1 (committed) | sign of A-3 flipped (`+0.197846`) | T1 (and V1) | 0.21 uPa s at T1 |
| M2 | T* 132.5 -> 123.5 | T1, V1 | 1.6 uPa s |
| M3 | sign of the excess term flipped | T1 at 0.1 MPa | 0.023 uPa s |
| M4 | A-4 term dropped | expected NOT caught | 0.0045 (0.01 MPa) and 0.0050 (0.1 MPa) uPa s, under 0.0051 |

M4 is listed to state the sensitivity of T1 honestly: a coefficient whose term is below the printed digits cannot be
checked by the printed table. M1 is committed as `crates/rcfd-core/tests/f111_air_viscosity_kadoya.mutation.patch`,
first line `# expect-fail: cargo test -p rcfd-core --release --test f111_air_viscosity_kadoya kadoya_eq3_reproduces_table_8_at_0p01_and_0p1_mpa`.

## Local runs and the registered run

Locally (CARGO_BUILD_JOBS=2, own CARGO_TARGET_DIR in S, release, one at a time, after a free-memory check):
`cargo check -p rcfd-core`, `cargo fmt -p rcfd-core --check`, `cargo clippy -p rcfd-core --all-targets -- -D warnings`,
the new test file, and M1-M4 against their tests; a link check of this ADR's links by a script;
`python scripts/roadmap_proposals.py check --start 1209`; `python scripts/process_report.py --check`.

The registered run (G1) is one full gate on GitHub on the final head H: `git push origin
HEAD:refs/heads/gate/f111-sutherland-viscosity-miss`, `gh workflow run gate.yml --ref gate/f111-sutherland-viscosity-miss
-f os=windows-latest -f shards=4`, made once. **Base run: 49811001639** (full gate, windows-latest, 4 shards, at
0c0f3f895, an ancestor of B, completed 2026-12-16 with every shard successful: **no failed test**). It is the latest
completed Windows full gate of a commit of main's history at or before B; the brief names it ("had none"). The brief's
task 4 also names 49646095945 at c7260ba40 (main's scheduled gate, three shards failed); main's latest scheduled run
49802544622 at the same commit failed all four shards. Those runs are older in content than B (B contains the fixes of
0c0f3f895), so 49811001639 is the base; it is also the stricter one. **G1 is met** when each of the three tests of this
work appears in the run's test log as `ok` and the run's set of failed tests holds no test that is not failed in the base
run. A failed test outside the base's set is this work's miss until shown otherwise, with the evidence (for example the
same test failed in 49802544622 or 49646095945 on code this work does not touch). The gate branch is deleted after the run
is read.

## Decision rule

Done for the registered part if V1, T1, N1, D1 and G1 hold in the registered run with no amendment, the defaults are
bit-identical and M1-M3 are caught; partial otherwise. F-111 itself stays partial: the rest of its gap is not covered.

## Not covered

IF97 regions 3 and 5, backward equations, critical enhancements; case-schema keys for the library (including a key for
this law); verification of the mixture-rule formulas, the PR/RK constants and the Wilke weight; the air conductivity
(already met by Sutherland); any change of the default air viscosity law, which would change default results and is a
question for the maintainer (below); temperatures outside 300-500 K as an asserted check (200 and 600 K are printed only).

## Open questions for the maintainer

1. Does the first clause count as met for the viscosity of air by an opt-in law, while the library's default
   `air_viscosity_law` (Sutherland) keeps missing it? Options: (a) yes, the library meets it through
   `air_viscosity_kadoya` and the known-miss record stays as the record of the Sutherland law; (b) no, the default must
   change to Eq. (3) (a change of default output in every test that uses the default law, here only `fluids.rs`'s own tests,
   which this agent may not edit); (c) the clause is restated. Recommendation: (a). Not taken: it bears on the item's
   scope (rule 6).

## Amendment 1 (2026-12-16): the cells of rows V1, T1 and G1, as the process report reads them

Written after the code and the local runs of the new test file, before the registered run (G1). It changes no check,
limit, source, case, mutation or decision rule; it restates three rows of the table of checks because
`python scripts/process_report.py --check` reads them wrongly: the escaped bars of `\|rel\|` and `\|diff\|` in the limits
of V1 and T1 split their cells, so the script reads the estimate as the kind, and G1's kind "all" is not one of the four.
The rows as they were meant, with `abs` for the bars:

| Id | Limit | Estimate | Margin |
| --- | --- | --- | --- |
| V1 | abs(rel) <= 1 % at each of 300, 400, 500 K | 0.372 % max | 2.7 |
| T1 | abs(diff) <= 0.0051 uPa s at each of the 16 values | 0.0049 max | 1.04 |
| G1 | the rule of "Local runs and the registered run" | met | - |

| Id | Kind |
| --- | --- |
| V1 | validation (against a published table of measured air; the table is itself a correlation of measurements) |
| T1 | code verification |
| N1 | validation (negative control) |
| D1 | unchanged default output |
| G1 | unchanged default output (the gate's failed set against the base run) |

The script reads the first table of checks of the file, so these rows still fail it until the lead lists them in
`docs/process/exceptions/registration-kind.txt` (the lead's file, as for ADR 0983's amendment 1): the three lines
`1166-f111-registration-the-sutherland-air-viscosity-miss-and-an-opt-in-kadoya-law.md: V1`, `...: T1` and `...: G1`
with the full file name.

## Addendum 1: results (2026-12-16)

Head of the registered run H = 311740f1d (`311740f1d077aab8b497b3482be1278d483ae536`); this addendum is a later,
documentation-only commit. Local runs: release, CARGO_BUILD_JOBS=2, own target directory in S.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| V1 | abs(rel) <= 1 % at 300, 400, 500 K | +0.372 %, -0.019 %, +0.128 % (reported, not asserted: +0.226 % at 200 K, +0.077 % at 600 K) | met |
| T1 | abs(diff) <= 0.0051 uPa s at the 16 values | max 0.00488 (0.1 MPa, 650 K); max at 0.01 MPa 0.00348 (350 K) | met |
| N1 | Sutherland at 500 K <= -1 % against Huber and against Eq. (3) | -1.461 %, -1.587 % | met |
| D1 | no deleted line under `crates/`; no hash table, golden or existing test changed | `git diff --numstat B..H -- crates`: 24/0 `fluids.rs`, 68/0 the new test, 14/0 the patch; no other file under `crates/` | met |
| G1 | the three tests `ok`; no failed test outside the base run's (none) | gate run **49888765994** at H, windows-latest, 4 shards, every shard successful: 6930 passed, 0 failed in the four `test.log`s; the three tests `... ok`; `docs_site_builds_with_no_broken_links ... ok` | met |

Mutations, on a scratch copy of H (`git archive`), each against the named test:

| Id | Test | Result |
| --- | --- | --- |
| M1 | T1 | caught (max diff 0.209 uPa s); the committed patch applied to the copy also fails T1 |
| M2 | T1; V1 | caught (1.597 uPa s); caught (+6.0 % at 300 K) |
| M3 | T1 | caught (0.0227 uPa s) |
| M4 | T1 | not caught, as registered |

fmt of `rcfd-core`: clean. `cargo clippy -p rcfd-core --all-targets -- -D warnings`: exit 0.
`python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1166-F-111.json`: exit 0.
`python scripts/process_report.py --check`: the three rows of amendment 1 (V1, T1, G1) until the lead lists them in
`docs/process/exceptions/registration-kind.txt`, and the generated `docs/adr/index.md` and `docs/reference-data.md` not
current (left to the lead, rule 9).

Deviations: amendment 1 was written after the code and before the run; it changes no check, limit or case. The gate's
base is 49811001639 (no failed test) rather than 49646095945; the stricter of the two. This addendum follows the run.
Not run locally: `--lib` of `rcfd-core`, `baseline_hashes`, `docs_site` (the gate ran them all, none failed).

Size (actual): partial; 1; 0; 1; 160000

Decision by the registered rule: **done for the registered part**: V1, T1, N1, D1 and G1 hold in the registered run,
the defaults are unchanged and M1-M3 are caught. The one amendment changes no check; read strictly ("with no
amendment"), the part is partial. F-111 stays **partial**: the rest of its gap is not covered.

The lead's word of 2026-12-16 on question 1, as relayed to this agent: option (a), taken by the lead on the maintainer's
standing instruction (take the recommendation); not an answer of the maintainer in person.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1166, 2026-12-16, partial: the Sutherland air-viscosity miss is the law's own (it lies -1.06 % and -1.59 % below Kadoya, Matsunaga and Nagashima 1985 Eq. (3) at 400 and 500 K, which agrees with the Huber table within 0.4 %); the opt-in rcfd_core::fluids::air_viscosity_kadoya (Eq. (3), JPCRD 14, 947) meets 1 % of Huber at 300, 400, 500 K (+0.37, -0.02, +0.13 %) and reproduces Table 8 within 0.0049 uPa s; the default Sutherland law and its known-miss record are unchanged.

> Gap: Missing after ADR 1166: the maintainer's word on whether the opt-in Kadoya law meets the air-viscosity clause while the default Sutherland law misses it (ADR 1166 question 1); IF97 regions 3 and 5, backward equations and critical enhancements; case-schema keys for the library (including the Kadoya law); verification of the mixture-rule formulas, the Wilke weight and the PR/RK constants against their papers.
