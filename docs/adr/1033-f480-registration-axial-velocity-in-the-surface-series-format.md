# ADR 1033: F-480 registration: the axial velocity in the surface-series format, and the one-section split of the wave drive

Status: **REGISTERED 2026-12-05, written before any code of F-480 and before any run of its checks.** Before this text
nothing of F-480 was written, compiled or run; the only build made was of the base, unchanged (to fill the target folder),
and the only check run was `python scripts/fmt_check.py rcfd-post` on the base, to test its spelling (exit 0). Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f480-surface-series-axial-velocity.md` ([the brief](briefs/f480-surface-series-axial-velocity.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f480-surface-series-axial-velocity`, at the brief's commit b654c2a0 (`b654c2a0401f4ec2acb080db774b48bf90456f36`), the
base of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f480-surface-series-axial-velocity-scratch`.

## The item

The acceptance of F-480 (read from `docs/roadmap.json` by a script), unchanged:

> An rcfd-surface-series file carrying the axial velocity with the pressure lets a drive built from one section split the entering and returning waves of a duct field within 1 percent of the closed form; files without velocity read and drive bit-identically as before.

Its clauses: **a** a file of one duct section that carries the axial velocity beside the pressure lets a drive built from
that one section split, per harmonic and mode, the wave entering the wave domain and the one returning from it, each within
1 percent of the closed form of the sampled duct field; **b** files without velocity read and drive bit-identically as
before.

It comes from [ADR 0378](0378-f478-registration-wave-drive-with-returning-waves-at-the-sampled-section.md), remaining
question 1, option (b), approved by the maintainer on 2026-11-18 (written into ADR 0378 on 2026-11-19); the lead issued it
on 2026-12-04 (the brief).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, before any other work. ADR 0378 in full (with its addendum
and the maintainer's answers). The F-480 entry of `docs/roadmap.json` (by a script).

Code, on b654c2a0, in full: `crates/rcfd-post/src/surface_series.rs` (the format: `FaceSpec`, `SeriesSpec`,
`validate`, `build`, `to_json`, `pressure_csv`, `from_json`, `parse_pressure_csv`, the adapters);
`crates/rcfd-post/src/wave_drive.rs` (`DuctFrame`, `DriveOptions`, `HarmonicModes`, `SurfaceDrive::from_series`, `synth`,
`state`, `ghost_state`, `MIN_SEPARATION`, `SplitDrive`, `from_sections`, `entering_residual`). In part:
`crates/rcfd-post/src/duct_modes.rs` (`C64` and its operators, lines 15 to 90; `axial_wavenumber`, lines 237 to 244);
`docs/acoustics.md` (the sections on the drive, on returning waves and on the surface-series input, lines 495 to 650);
`scripts/process_report.py` (sections c, r and s); ADR 1016 (the newest registration, for its form).

The existing tests of the surface-series reader and writer and of the wave drive, read in full (rule 2):
`crates/rcfd-post/tests/surface_series.rs` (S1, S2, M5), `crates/rcfd-post/tests/wave_drive_f452.rs` (A1, A1c, A2, A3,
M0, R0, R1, R2), `crates/rcfd-post/tests/wave_drive_f478.rs` (B1, B1c, B2, B3, B3r, B4, E1, E0, N1, M1, M2, R3, Q2). The
other users of `SeriesSpec` were located by a search: `crates/rcfd-cli/src/cmd_fwh.rs` and `cmd_duct_modes.rs` (both call
`SeriesSpec::from_json` only) and their tests `crates/rcfd-cli/tests/fwh_cli.rs` and `duct_modes_f451.rs`, which build
`SeriesSpec` and `FaceSpec` by struct literals. Hence the design below adds **no field** to `FaceSpec` or `SeriesSpec`:
a new field would break those literals and so edit existing tests. No golden file holds the surface-series format (a
search of the repository's JSON and text files for `rcfd-surface-series` finds only the roadmap and an ADR 0783 proposal),
so **no golden is expected to change and no additive golden edit is asked for**.

No published source is used: the split below is derived from the linearised equations of a medium at rest (D1), as the
drive's own impedance was in ADR 0372 D4 and ADR 0351 DR8, which are re-used. Nothing is cited from a source not read.

## Design

**D1. The split of one section (first principles).** In a hard-walled duct with the medium at rest, the linearised
momentum equation is `rho0 du/dt + grad p = 0`. At one harmonic `e^{i omega t}` a mode `q` with section shape `psi_q` and
axial wavenumber `kz_q` (closed form, `axial_wavenumber`, ADR 0351) has

    p(xi) = psi_q (P e^{-i kz (xi - xi_s)} + M e^{+i kz (xi - xi_s)}),

`P` the wave entering the wave domain (towards `+axis`, the drive's direction) and `M` the returning one, both at the
sampling plane `xi_s`. The axial component of the momentum equation, `i omega rho0 u = -dp/dxi`, gives

    u(xi) = psi_q (kz / (rho0 omega)) (P e^{-i kz (xi - xi_s)} - M e^{+i kz (xi - xi_s)}),

the impedance the drive already plays back for the entering wave (`synth`, ADR 0372 D4). The axial velocity has the same
section shape `psi_q`, so its section field is decomposed on the same basis. With `a_q` and `b_q` the modal amplitudes of
the pressure and of the axial velocity at `xi_s`, `a = P + M` and `b = (P - M) / Z` with `Z_q = rho0 omega / kz_q`, so

    P = (a + Z b) / 2,     M = (a - Z b) / 2.

For a cut-off mode `kz = -i alpha` and `Z = i rho0 omega / alpha` (finite); at the cut-on of a mode (`kz = 0`) both waves
have no axial variation and no velocity and cannot be told apart. In the normalised unknowns the system `[a; Z b] =
[[1, 1], [1, -1]] [P; M]` has orthogonal columns: the separation of ADR 0378 D3 (`sigma = sqrt(1 - g^2)`, `g` the normalised
off-diagonal of the normal matrix) is exactly 1 for every mode away from its cut-on. The conditioning is lost only through
`Z` near the cut-on, which D3 refuses.

**D2. The format, additive.** Each face of an `rcfd-surface-series` document may carry `"un"`: the series of the velocity
component along the face's unit normal `n` (m/s), sampled on the face's pressure clock (`t0`, `dt`, the same number of
samples as `p`). The normal velocity is used, not a velocity along an axis named in the file, because the format names no
duct frame; on a duct section (every normal along the axis, already checked by `from_series`) it is the axial velocity up
to the sign of `n . axis`. Either every face carries `un` or none does. The version stays 1: a reader that does not know
the key ignores it (`from_json` reads named keys only). In `crates/rcfd-post/src/surface_series.rs`, added lines only:

- `pub fn normal_velocity_from_json(doc: &Value, spec: &SeriesSpec) -> Result<Option<Vec<Vec<f64>>>, SeriesError>`:
  `None` when no face carries `un`; otherwise the series per face, refused with a located error when a face lacks it
  while another has it (`$.faces[k].un: missing ...`), when its length differs from `spec.samples()` (`$.faces[k].un:
  expected N samples, got M`), when it is not an array, or when a value is not a finite number (`$.faces[k].un[i]: ...`).
- `SeriesSpec::to_json_with_velocity(&self, un: &[Vec<f64>]) -> Result<Value, SeriesError>`: the value of `to_json()`
  with `un` inserted into each face object; refused when the number of series or a length differs.

`FaceSpec`, `SeriesSpec`, `validate`, `build`, `to_json`, `pressure_csv`, `from_json` and every other existing item are
unchanged, so a file without `un` reads to the same bits, and so does a file with it (the key is not read by `from_json`).
No CSV form of the velocity is added (what is not covered).

**D3. The drive from one section, additive.** In `crates/rcfd-post/src/wave_drive.rs`, added lines only:

- `pub const MIN_AXIAL_RATIO: f64 = 1e-6;`
- `SurfaceDrive::from_section_with_velocity(spec: &SeriesSpec, un: &[Vec<f64>], medium, frame, basis, opts) ->
  Result<SplitDrive>`:
  1. the pressure drive `pd = from_series(spec, ...)`, unchanged, with all its refusals;
  2. `un` checked against the faces and the samples (count and lengths, finite values; error paths `$.faces[k].un` and
     `$.faces[k].un[i]`);
  3. a copy of `spec` whose face `k` has `p = s_k un_k`, `s_k = +1` when `n_k . axis > 0` and `-1` otherwise (the axial
     velocity, D2), read by the same `from_series` (errors located `velocity/...`): its modal amplitudes are `b_q` per
     harmonic, with the same DFT on the same clock, the same section fit and the mean dropped;
  4. per harmonic `h` and mode `q`, in that order: refused when `|kz_q| < MIN_AXIAL_RATIO k_h` (`k_h = omega_h / c`),
     naming `harmonic h mode (m, n)` and the word `cut-on` (geometric, applied to every mode of the basis whatever its
     content, as ADR 0378 D3); else `P` and `M` of D1; refused when they are not finite;
  5. returns the `SplitDrive` of ADR 0378 D5 with `drive` = `pd` whose amplitudes are replaced by `P` (its `section_xi`
     stays the plane of the section), `sections_xi = [xi_s]`, `returning` = `M`, `separation` = 1 for every mode and
     `min_separation` = 1 (D1), `reflection` per harmonic as in ADR 0378 D5, `split_residual` = 0 per harmonic (two
     equations, two unknowns).

`from_series`, `from_sections`, `entering_residual`, `state`, `ghost_state` and every existing output are unchanged:
nothing runs the new code unless it calls one of the three new items. `lib.rs` is unchanged.

**D4. The page.** `docs/acoustics.md` gains, after the section on returning waves, a section on the one-section split
with the velocity, and one sentence in the surface-series input section naming the key `un`. No generated section is
touched.

## Set-up (fixed here)

The ADR 0378 set-up, unchanged where not stated: `rho0 = 1.2`, `c = 340`, channel `h = 0.12 m`; frame `origin = (-0.02,
0, 0)`, `axis = +x`, `e1 = +y`, `e2 = +z`; basis `Rectangular { a: h, b: 1 }`, modes `(m, 0)`, `m = 0..7`; fundamental
`f0 = c (pi/h) / (1.2 x 2 pi) = 1180.56 Hz`, `H = 2`, ramp `4 T0`. The field of ADR 0378 with both directions: components
`(h, m, A, R)` = `(1, 0, 0.6 e^{0.4 i}, 0.5 e^{0.7 i})`, `(2, 0, 0.3 e^{2.0 i}, 0.4 e^{-0.3 i})`, `(2, 1, 1.0 e^{-1.1 i},
0.6 e^{1.9 i})`, returning amplitude `B = R A` at `x = 0`, a 3 Pa mean pressure, and its axial velocity by D1:

    p - 3 = sum Re( psi_m(y) (A e^{-i kz x} + B e^{+i kz x}) e^{i h omega0 t} ),
    u_x   = sum Re( psi_m(y) (kz / (rho0 h omega0)) (A e^{-i kz x} - B e^{+i kz x}) e^{i h omega0 t} ).

**The file (section A).** 24 wall-clustered faces at `x = -0.02 m` (the ADR 0378 edges), normal `-x`, `t0 = 0.0137 s`,
`dt = T0/64`, 128 samples; `p` the pressure above with the mean, `un = u . n = -u_x`. Written with
`to_json_with_velocity`, serialised to text and parsed back with `from_json` and `normal_velocity_from_json`; the drive is
built from the parsed values only. The entering-only field (E0) is the same with `B = 0`. Section B (K4 only): the 20
uniform faces at `x = -0.05 m` of ADR 0378, `t0 = 0.0211 s`, 192 samples, pressure only.

## Checks

The new test file is `crates/rcfd-post/tests/wave_drive_one_section_f480.rs` (ADR 1033, F-480); every test in it is an
ordinary test (no heavy record: the one solver run, K3, is ADR 0378's D2, 16 x 100 cells for 12 periods, seconds in
release).

The registered run is made once, in the worktree, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`,
after the commits of the code, the test, the page and the mutation patch:

1. `cargo test -p rcfd-post --release --test wave_drive_one_section_f480 -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-post --release --test surface_series --test wave_drive_f452 --test wave_drive_f478`
3. `cargo test -p rcfd-cli --release --test fwh_cli --test duct_modes_f451`
4. `cargo test -p rcfd-post --release --lib`
5. `cargo test -p rcfd-api --release --test baseline_hashes`
6. `git diff --numstat b654c2a0 <head>` and `git apply --check` of every `*.mutation.patch` of `crates/rcfd-post/tests`
   at the head

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | a | the split of the one-section drive of section A against the closed form (`k1_one_section_split_against_the_closed_form`): per component, `abs(P - A e^{-i kz x_A}) / abs(A)` and `abs(M - B e^{+i kz x_A}) / abs(B)`; for every other harmonic and mode, `abs(P)` and `abs(M)` over the largest `abs(A)` | `<= 1e-2` each | the acceptance of F-480 (within 1 percent of the closed form) | `1e-14` | `1e12` | code verification |
| K2 | a | the state of the split drive (no ramp) against the closed-form entering `(p - 3, u_x)` at the 64 inlet face centres of ADR 0378 B3 at 64 times over `T0` (`k2_split_drive_state_is_the_entering_wave`): max error over max `abs(p_entering)`, of the pressure and of `rho0 c` times the velocity; the transverse velocity | `<= 1e-9`; `<= 1e-9`; 0 | ADR 0378 B3 (the same check of the two-section drive) | `1e-13` | `1e4` | code verification |
| K3 | a | ADR 0378 D2 (16 x 100, 80 steps per period of harmonic 2, 12 periods): the run driven by the split drive's `ghost_state` against the run driven by the closed-form entering wave with the same ramp (`k3_split_drive_run_equals_closed_form_entering_drive`): `max abs(p_split - p_closed) / max abs(p_closed)`, and `max abs(p_closed) > 0.1` | `<= 1e-9` | ADR 0378 B4 | `1e-14` | `1e5` | code verification |
| K4 | a | the one-section split against the ADR 0378 two-section split of sections A and B (pressure only) (`k4_one_section_against_two_sections`): `P` and `M` of every harmonic and mode, max difference over the largest `abs(P)`; the reflection per harmonic against the closed form of ADR 0378 M1 (0.5, 0.58608) relative; `min_separation` and `split_residual` | `<= 1e-9`; `<= 1e-9`; exactly 1 and 0 | ADR 0378 M1 and M2 (the same agreement between two and three sections); D1 and D3 (separation 1, residual 0 by construction) | `1e-14`; `1e-15`; as stated | `1e5`; `1e6`; 1 | code verification |
| E0 | a (control) | the entering-only field with its velocity (`e0_entering_field_has_no_returning_wave`): `abs(M)` over the largest `abs(A)`, every harmonic and mode; `P` against the `from_series` pressure-only drive of the same file, max difference over the largest amplitude | `<= 1e-12`; `<= 1e-12` | ADR 0378 E0 (round-off limit of a split that must vanish) | `1e-15` | `1e3` | code verification |
| N1 | a (negative control) | the pressure-only drive of the same two-way file (`from_series`, the velocity not used) (`n1_pressure_only_drive_takes_the_returning_wave`): at the inlet `abs(a e^{-i kz (0 - x_A)} - A) / abs(A)` per component | equals `abs(R)` (0.5, 0.4, 0.6) within `1e-9` | ADR 0378 N1 | `1e-15` | `1e6` | code verification |
| F1 | b | files without velocity (`f1_files_without_velocity_read_and_drive_as_before`): `normal_velocity_from_json` gives `None` on a document written by `to_json`; the section-A document with `un` and the same document with every `un` removed read by `from_json` to equal `SeriesSpec` values (`==`, bit for bit); their `from_series` drives have bit-equal `section_xi`, `mean`, `unrepresented`, `periods`, residuals and amplitudes (`to_bits`), and bit-equal `ghost_state` values at the 64 inlet faces of K2 at 16 times | all equal, exact | the acceptance of F-480 (clause b: bit-identically) | all equal | 1 | unchanged default output |
| F1c | a, b | the format (`f1c_velocity_round_trips_bit_exact`): `un` written by `to_json_with_velocity`, serialised to text and read back by `normal_velocity_from_json`, bit-exact; `to_json_with_velocity` with every `un` removed equals `to_json()` | exact | D2 (the format is additive) | exact | 1 | code verification |
| F2 | a, b | refusals (`f2_refusals`): (i) `un` on faces 0..23 but face 7 → error with `$.faces[7].un`; (ii) face 3 with 127 values → `$.faces[3].un`; (iii) `faces[2].un[5]` a string → `$.faces[2].un[5]`; (iv) the drive given 23 series → error with `$.faces`; (v) a section at the cut-on, fundamental `c / (2 h)` (`kz / k = 1.8e-8` for mode 1 at harmonic 1), 128 samples of `T/64`, a plane wave of 1 Pa and `un` zero → error containing `cut-on` and `harmonic 1 mode (1, 0)`; (vi) `to_json_with_velocity` with 23 series → error | an error each, with the stated content | D2, D3 | refused | 1 | code verification |
| S1 | b | the existing tests that exercise the reader, the writer and the drive, unedited: commands 2 and 3 (the ignored heavy records not run) and command 4 | 0 failed | rule 2; rule 3 | 0 failed | 1 | unchanged default output |
| B2 | b | `cargo test -p rcfd-api --release --test baseline_hashes` (command 5) | pass | rule 3; the brief's goal line | pass | 1 | unchanged default output |
| S2 | b | `git diff --numstat b654c2a0 <head>` (command 6): 0 deleted lines in `surface_series.rs` and in `wave_drive.rs`; only the files of "Files" below are listed | 0 and 0; as stated | the acceptance of F-480 (clause b); the brief (files owned) | 0 and 0 | 1 | unchanged default output |
| P1 | b | every `*.mutation.patch` of `crates/rcfd-post/tests` applies to the head (`git apply --check`, command 6) | all apply | rule 16 | all apply | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. The margins of K1 to N1 are wide because
the sampled field is the closed form and the split is exact (D1): the limit of K1 is the acceptance's; the others are the
round-off limits of ADR 0378, whose measured numbers were of the same order as the estimates here.

Beside these, by rule 7, before the registered run: `python scripts/fmt_check.py rcfd-post` (the Windows form of `cargo fmt
-p rcfd-post --check`) and `cargo clippy -p rcfd-post --release --all-targets -- -D warnings`. After the addendum: `cargo
test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1148
docs/roadmap/proposals/1033-F-480.json` and `python scripts/process_report.py --check`. Each is made once on a given tree;
an output already shown is not made again.

Files: `crates/rcfd-post/src/surface_series.rs` and `crates/rcfd-post/src/wave_drive.rs` (added lines only, D2 and D3), the
new test `crates/rcfd-post/tests/wave_drive_one_section_f480.rs` and its `.mutation.patch`, `docs/acoustics.md` (D4), this
ADR, `docs/roadmap/proposals/1033-F-480.json`.

## Negative controls and planned mutations

Controls: N1 (the same file without its velocity is off by the reflection factor, so K1 cannot hold by a split that does
not use the velocity) and E0 (no returning wave is invented from an entering field). K4 compares with the two-section
split of ADR 0378, computed by other code from other faces.

Mutations, each applied alone to one `git archive` copy of the branch head (after the patch commit) in the scratch folder,
made a git repository so that `git diff --stat` is shown before each mutant run and after each restore; each mutant is
compiled (`cargo build --release --target-dir target/mutation -p rcfd-post --tests`) before the mutation runs, then
`cargo test -p rcfd-post --release --target-dir target/mutation --test wave_drive_one_section_f480 --no-fail-fast --
--test-threads=1 --nocapture` once. A mutant that does not compile is not a run and is reported as such. "Caught" means a
test named fails.

| Id | Mutation | Reach | Must be caught by |
|---|---|---|---|
| MU1 (committed) | `wave_drive.rs`, D3 step 3: the sign `s_k` dropped (`p = un_k`, the normal velocity taken as the axial one) | every one-section split whose face normals point against the axis (all of the test's) | K1, K2, K3, K4 |
| MU2 | D3 step 4: `Z = rho0 c` for every mode (the plane-wave impedance) | modes with `kz != k`: here `(2, 1)` (`kz / k = 0.8`) and the cut-off modes | K1 (component `(2, 1)`), K2, K3, K4 |
| MU3 | D3 step 4: `P` and `M` swapped (`P = (a - Z b)/2`) | every split | K1, K2, K3, K4, E0 |
| MU4 | D3 step 4: the cut-on refusal removed | a section at a mode's cut-on (F2 (v)); no other test reaches it | F2 |
| MU5 | D2 reader: a face without `un` read as zeros when others carry it | documents with `un` on some faces only (F2 (i)) | F2 |
| MU6 | D2 writer: `to_json_with_velocity` writes the pressure series as `un` | every document written with velocity | F1c, K1 |

MU1 is committed as `crates/rcfd-post/tests/wave_drive_one_section_f480.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-post --test wave_drive_one_section_f480
k1_one_section_split_against_the_closed_form`. That test exists, is not ignored, and needs no binary. Before the mutation
runs the patch is checked to apply to the head and every mutant to compile.

## Size

Size (agent): done; 0; 0; 0; 200000

(Expected done: the split is exact for a sampled closed form (D1), and every change is additive. No further registration;
no heavy run (K3 is seconds). No question needs the maintainer before the merge: the choices of scope taken below are
listed as open questions of scope at the results. Bytes read: the brief's list (about 45000) plus the two source files,
the three existing test files, parts of `duct_modes.rs`, of `docs/acoustics.md`, of `process_report.py` and ADR 1016,
about 200000.)

## Decision rule

- **done** for F-480: every row K1, K2, K3, K4, E0, N1, F1, F1c, F2, S1, B2, S2 and P1 holds in the one registered run,
  with no amendment of this registration; the defaults are bit-identical (F1, S1, B2, S2); and each of MU1 to MU6 is caught
  by a test it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause; held by rule 2 as a `*_known_miss`
  record with its limit, which needs an amendment), a row met only after an amendment, a row not run, or a mutation not
  caught by a test named for it.
- **todo**: the code could not be built or run, or a default byte changed (F1, S1, S2).

## What is not covered

- The velocity is carried inline only; a CSV table of it (as `pressure_csv` for the pressure) is not added. A question of
  scope (open question 1 at the results).
- The key holds the normal velocity `u . n`, not a velocity along an axis named in the file (D2): the format has no duct
  frame. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); listed again at the
  results.
- No case key, CLI option or MCP tool reads the velocity (`rcfd duct-modes` and `rcfd fwh` read the pressure as before,
  and ignore `un`). Wiring is a question of scope (F-451), left open.
- The split uses the hard-walled, medium-at-rest wavenumbers and impedances, as ADR 0378; a section in a flow (refused by
  `from_series`), in a lined or non-uniform duct is not split correctly. A mode at its cut-on is refused (D3).
- The sampled field is the closed form; no field computed by a CFD run was sampled, and no measured case (no validation).
  The duct run K3 shows that the split drive drives the wave solver as the closed-form entering wave does; the accuracy
  of that drive in the duct is ADR 0372's and ADR 0378's (B1), not re-measured here.
- Only the two-dimensional channel was run; the code takes any `DuctShape`.

## For the lead: roadmap entries

Written in the addendum after the run.

## Addendum 1: results (2026-12-05)

Commits: the registration bd192bb4 (alone); the code, the test and the page fb5eaed9; the committed mutation MU1 2ef430a3
(the patch file only); this addendum with the proposal file. Nothing was amended.

Before the run: `python scripts/fmt_check.py rcfd-post` first showed layout differences in the new lines of
`surface_series.rs` and of the new test only; `rustfmt --edition 2021` was applied to those two files before the commit
and the check then gave exit 0. `cargo clippy -p rcfd-post --release --all-targets -- -D warnings`: clean. Every mutant
was compiled before the mutation runs (all six built).

The registered run, made once, at 2ef430a3 (logs `run1.log` to `run5.log` in the scratch folder): command 1, 9 passed;
command 2, `surface_series` 3 passed, `wave_drive_f452` 6 passed and 1 ignored, `wave_drive_f478` 8 passed and 1 ignored
(the heavy records, not run); command 3, `duct_modes_f451` 5 passed, `fwh_cli` 2 passed; command 4, `rcfd-post --lib`
31 passed; command 5, `baseline_hashes` 3 passed, 1 ignored; command 6 below.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | 1e-2 each | entering (1,0) 5.9e-16, (2,0) 5.5e-15, (2,1) 6.5e-16; returning 1.6e-15, 9.4e-15, 4.9e-16; other modes 1.3e-15 | yes |
| K2 | 1e-9; 1e-9; 0 | pressure 1.624e-13; velocity 1.456e-13; transverse 0 | yes |
| K3 | 1e-9 | 1.711e-15 (max p 2.0845) | yes |
| K4 | 1e-9; 1e-9; 1 and 0 | one against two sections 9.9e-15; reflection 4.4e-16 and 0 (values 0.5, 0.586077); min separation 1; split residual 0, 0 | yes |
| E0 | 1e-12; 1e-12 | returning 1.06e-15; against the pressure-only drive 1.06e-15 | yes |
| N1 | equals R within 1e-9 | 0.500000000000, 0.400000000000, 0.600000000000 (equal to 12 digits) | yes |
| F1 | all equal, exact | specs equal; 16 amplitudes, the report and 1024 ghost states bit-equal | yes |
| F1c | exact | 24 series of 128 samples bit-exact; the document without un equals to_json | yes |
| F2 | an error each | (i) `$.faces[7].un` missing; (ii) `$.faces[3].un` 127 samples; (iii) `$.faces[2].un[5]` not a number; (iv) `$.faces` 23 series; (v) cut-on, harmonic 1 mode (1, 0), kz/k 1.821e-8; (vi) `$.faces` 23 series | yes |
| S1 | 0 failed | commands 2, 3, 4: 55 passed, 0 failed, 2 ignored records not run | yes |
| B2 | pass | 3 passed, 1 ignored | yes |
| S2 | 0 and 0; as stated | surface_series.rs 71 added, 0 deleted; wave_drive.rs 105 added, 0 deleted; the files listed are those of "Files" (the proposal comes with this addendum) | yes |
| P1 | all apply | 4 of 4 patches of crates/rcfd-post/tests apply to 2ef430a3 | yes |

**Mutations** (one `git archive` copy of 2ef430a3 made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy; one changed file shown before each run and none after each restore; logs `mut_MU*.log`;
the copy deleted afterwards).

| Id | Must be caught by | Caught by (with its number) | As registered |
| --- | --- | --- | --- |
| MU1 sign of the normal dropped (committed) | K1, K2, K3, K4 | K1 (1,0) entering 0.51; K2 pressure 0.62; K3 0.65; K4 0.56; also E0 (returning 1.0) | yes |
| MU2 plane-wave impedance | K1 (2,1), K2, K3, K4 | K1 (2,1) entering 5.6e-2; K2 3.6e-2; K3 3.6e-2; K4 5.6e-2; also E0 (0.1) | yes |
| MU3 P and M swapped | K1, K2, K3, K4, E0 | K1 0.51; K2 0.62; K3 0.65; K4 0.56; E0 1.0 | yes |
| MU4 cut-on refusal removed | F2 | F2 (v) accepted | yes |
| MU5 missing un read as zeros | F2 | F2 (i) accepted | yes |
| MU6 pressure written as un | F1c, K1 | F1c not bit-exact; K1 305; also K2, K3, K4, E0 | yes |

**Deviations.** None from the registration: no amendment, no limit changed, no test edited, ignored or run again. The fmt
difference above was corrected before any registered run. One blemish found in the output and left as it is (the code
is not changed after the run): the cut-on refusal's message holds a run of spaces between "the" and "entering" (a string
continuation lost its backslash); its content is as registered. The mutant builds ran in their own target folder while
command 1 ran.

What was not run: the ignored heavy records of the named files (rule 2); no duct run measured the split drive in the duct
(not registered; K3 shows it drives as the closed-form entering wave).

Golden rows: none changed; no golden holds the format; nothing waits for an additive golden edit.

Size (actual): done; 0; 0; 0; 210000

**Decision by the registered rule: done.** Every row K1, K2, K3, K4, E0, N1, F1, F1c, F2, S1, B2, S2 and P1 holds in the
one registered run with no amendment, the defaults are bit-identical (F1, S1, B2, S2), and each of MU1 to MU6 is caught by
a test it had to be caught by.

### Open questions for the maintainer

1. **A CSV form of the velocity.** The velocity is inline only. Options: (a) leave it; (b) a follow-up adding a
   `velocity_csv` table as `pressure_csv`. Recommendation (a) until a CFD export needs it. A question of scope, left open.
2. **Wiring.** No case key, CLI option or tool reads the velocity (F-451's `rcfd duct-modes` reads pressure only).
   Options: (a) leave it library only; (b) a follow-up that lets `rcfd duct-modes` split a section that carries `un`.
   Recommendation (a), as F-478. A question of scope, left open.
3. **Normal rather than axial velocity in the file** (D2). Taken on the maintainer's standing instruction of 2026-11-11
   (take the recommendation): the format names no duct frame, so the frame-free normal component is stored.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1033, 2026-12-05, done: an rcfd-surface-series face may carry "un", the normal velocity on the pressure clock (SeriesSpec::to_json_with_velocity, normal_velocity_from_json; from_json ignores it), and SurfaceDrive::from_section_with_velocity splits one section into entering and returning waves per harmonic and mode, P = (a + Z b)/2, M = (a - Z b)/2, Z = rho0 omega / kz, refused at a mode's cut-on; on the ADR 0378 two-way channel field sampled on one 24-face section the split agrees with the closed form within 9.4e-15 (limit 1e-2) and with the two-section split within 9.9e-15, its run equals the closed-form-driven run within 1.7e-15; files without velocity read and drive bit-identically (only lines added, existing tests pass, baseline_hashes unchanged); MU1 to MU6 caught (MU1 committed).
