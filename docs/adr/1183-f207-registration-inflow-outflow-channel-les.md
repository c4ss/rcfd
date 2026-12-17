# ADR 1183: F-207 registration: inflow-outflow channel LES at Re_tau 180 recovering the log law after a developing length (part P3)

Status: **REGISTERED 2026-12-16, written before any code of F-207's part P3 and before any run of its checks.** What was
done before this text: reading (below) and the arithmetic of the design in a scratch script (`S/estimate.py`, log
`S/estimate.log`), which evaluates closed forms only; it runs no solver and draws no random number. No code is written in
the worktree. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-207 controller. It answers the brief
`docs/adr/briefs/f207-channel-les.md` ([the brief](briefs/f207-channel-les.md)), part P3 of the scoping record
[ADR 1180](1180-f207-les-catalogue-scoping-record.md), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f207-channel-les`, at the brief's commit 14d176895
(`14d1768953015cc7a63431b1943733adfd854f02`, the finished head of part P1, [ADR 1181](1181-f207-registration-random-fourier-mode-inflow.md)),
named B below. Scratch folder `E:/projects/cfd/w49i-work/f207-channel-les-scratch` (named S below).

Size (agent): partial; 1; 1; 1; 95000

## The clause

F-207's acceptance has three clauses; this part answers the second only: "channel LES recovers the log law within 5
percent after a developing length". Read as ADR 1180's question 1, option (a): a spatially developing (inflow-outflow)
plane channel fed by P1's generator, the log law measured downstream of a developing length fixed here. The synthetic
inflow and the decaying-turbulence clauses are parts P1 and P2 and are not covered.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1180 and the brief, each in full, before any other work; ADR 1181 in full;
`crates/rcfd-turb/src/synthetic_inflow.rs`, `crates/rcfd-turb/src/les.rs`, `crates/rcfd-turb/tests/sgs_taylor_green.rs`,
`crates/rcfd-turb/tests/common/sgs.rs`, `crates/rcfd-fv/src/field.rs`, the `Bc` trait, `Profile` and `FixedValue` of
`crates/rcfd-fv/src/bc.rs` (lines 64 to 181), `PimpleSolver` (struct, `PimpleSettings::piso`, the start of `step_with`,
lines 1150 to 1225 and 1364 to 1445 and 1819 to 2078 of `crates/rcfd-fv/src/pimple.rs`), `pressure_bc`
(`crates/rcfd-fv/src/pressure.rs` lines 46 to 86), `box_mesh`, `channel`, `Grading` and `axis_coords` of
`crates/rcfd-mesh/src/gen.rs`, `TimeScheme` and `ConvScheme`, `docs/process/tolerances.md`, lines 149 to 153 and 1266 to
1274 of `docs/reference-data.d/0000-base.part`, `docs/reference-data.d/1181-F-207.part`, the test step of
`.github/workflows/gate.yml` and the option list of `scripts/gate_test.py` (the gate does not run ignored tests), lines
519 to 592 of `scripts/process_report.py`. Bytes: about 90 000.

Published sources, fetched on 2026-12-16 into `S/src/` and read there:

- **[D]** L. Davidson, "Using isotropic synthetic fluctuations as inlet boundary conditions for unsteady simulations",
  Advances and Applications in Fluid Mechanics 1(1) (2007) 1-35 (the file P1 cites, 331 545 bytes, 35 pages; fetched again
  from the same address, `https://www.cfd-sweden.se/lada/projects/inlet-boundary-conditions/Using-Isotropic-Synthetic-Fluctuations-as-Inlet-Boundary-Conditions-for-Unsteady-Simulations.pdf`;
  pages 10, 11 and 14 rendered as images and read). Read: p. 7, step 2: the fluctuations are generated on an
  equidistant grid of spacing `ymax/N_j`, "set to zero at the wall" and interpolated to the inlet plane; pp. 8 to 9, Eq.
  (6): the inlet velocity is the mean plus the filtered fluctuation; p. 9, Eq. (7): the log law `U+ = ln(y+)/kappa + B`
  for `y+ >= 30`; p. 10 to 11, section 6.1: a DNS of the inflow-outflow channel at `Re_tau = 500`, domain `x_max = 8 pi`,
  `y_max = 2 delta`, `z_max = 0.5 pi`, 256 x 80 x 64 cells, `Delta x+` about 50, `Delta z+` about 12, time step
  `Delta t u_tau/delta = 1.23e-3`, CFL about one; Table 3 (p. 11): baseline length scale `L_1 = 0.11 = L_t`, time scale
  `T_1 = 0.22`, amplitude `u_in,rms = v_in,rms = w_in,rms = 1.5`, and the case `T_1/12` (`a = 0.936`); p. 11: "Neumann
  boundary outlet boundary conditions were initially used but they were found to disturb the solution upstream of the
  outlet"; p. 14 (Fig. 6): with the synthetic fluctuations (`T_1/12`, `L_1`, 1.5) the mean velocity profiles at
  `x = delta`, `10 delta` and `24 delta` "agree very well with DNS data"; p. 14 (Fig. 9): the friction velocity is within
  1 % of its target at about `x = 5 delta` (for `T/4` and `T/12`); p. 17: re-scaling the fluctuations to the DNS rms
  profiles "give much worse profiles than does constant RMS amplitude".
- **[MKM]** Moser, Kim and Mansour, `chan180.means` (7 014 bytes, header: Re_tau 178.12, normalisation u_tau, h), from
  `https://torroja.dmt.upm.es/turbdata/agard/chapter5/PCH10/chan180/profiles/chan180.means`, the file the repository cites
  (`docs/reference-data.d/0000-base.part` line 1270). Read: all 65 rows; used here are the rows y+ = 30.019 (U+ 13.870),
  49.118 (15.264), 98.037 (17.094) and 147.67 (18.103).

From the repository: the log law kappa 0.41, B 5.2 (`docs/reference-data.d/0000-base.part` line 151, verified);
Reichardt's profile `u+ = ln(1 + 0.41 y+)/0.41 + 7.8 [1 - exp(-y+/11) - (y+/11) exp(-y+/3)]` (line 152, verified, within
0.7 to 2.3 % of the DNS at y+ 20 to 150).

The subgrid constant: no published source for the WALE constant could be read here (the author page of [D] now answers
403; F-045's note records Cs 0.17, Cw 0.325 and A+ 25 as not checked). The repository default Cw = 0.325
(`crates/rcfd-turb/src/les.rs` line 219) is used and recorded as **unverified**, as ADR 1180 allows ("or records it as
unverified").

## Design

**D1. The adapter (the only library change).** Appended to `crates/rcfd-turb/src/synthetic_inflow.rs`; nothing of P1's
items changes (their lines are kept byte for byte):

```text
pub struct InflowBc { gen: SyntheticInflow, mean: Vec<[f64; 3]>, scale: Vec<f64> }
InflowBc::new(gen: SyntheticInflow, mean: Vec<[f64; 3]>, scale: Vec<f64>) -> Result<Self, String>   // lengths = faces
InflowBc::next(&mut self) -> rcfd_fv::bc::FixedValue   // one call per time step
```

`next` calls `gen.step()` once and returns `FixedValue(Profile::PerFace(v))` with `v_f[i] = mean_f[i] + scale_f * u'_f[i]`
([D] Eq. 6, with the wall ramp of D3 as `scale`). The caller sets it on the inlet patch before each step with
`VectorField::set_bc`. It uses `rcfd_fv` (an existing dependency of `rcfd-turb`); no new dependency edge, no change to
`PimpleSolver` or any other library source.

**D2. The case (fixed here; units `delta = 1`, `u_tau = 1` of the target).** `nu = 1/178.12` ([MKM] Re_tau). Mesh
`box_mesh([128, 64, 32], [8 pi, 2, pi/2], [Uniform, Symmetric(16.2272), Uniform])`: [D]'s domain in x and z (p. 10); the
wall-normal grading puts the first cell at `Delta y+ = 1.000` (cell centre y+ 0.50) and the centre cells at `Delta y+ =
16.2` (`S/estimate.log`, geometric ratio 1.094057 per cell over 32 cells a half); `Delta x+ = 35.0`, `Delta z+ = 8.74`;
262 144 cells. Patches: `xmin` inlet, `xmax` outlet, `ymin` and `ymax` walls, `zmin`/`zmax` periodic
(`Mesh::set_periodic` both ways). Conditions: velocity `FixedValue` zero on the walls, `InflowBc` on `xmin`, zero gradient
on `xmax` (the solver's default); pressure `FixedValue` 0 on `xmax`, zero gradient elsewhere (default, and forced on the
fixed-velocity faces by `pressure_bc`). The outlet is the solver's Neumann outlet, not [D]'s convective one (p. 11): a
convective outlet would need code outside the owned files; the station (D5) is 12.47 delta upstream of the outlet to keep
clear of it (risk in "Not covered").

**D3. The inflow ([D] Table 3 baseline, the `T_1/12` case of Figs. 6 and 9).** Generator `InflowSpec`: isotropic
`R = 2.25 I` (`u_rms = 1.5`), `length_scale` 0.11, `spacing` = the spanwise cell `pi/64 = 0.049087` (`kappa_max = 64`,
`kappa_e = 6.7905`, `kappa_1 = 3.3953`), `modes` 128 (as P1), `time_scale` `0.22/12 = 0.018333`, `dt` 0.005 (`a =
0.76130`), seed 1. Mean `U_in(y) = u+(y+)` of Reichardt with `y+ = 178.12 d`, `d` the distance of the face centre to the
nearer wall; `V_in = W_in = 0`. Scale (the ramp of [D] p. 7 step 2 and p. 16: zero at the wall, linear over the first
interval of the generation grid): `scale_f = min(1, d/(2/64))`, i.e. full amplitude beyond `d = 0.03125` (y+ 5.57). Constant
amplitude, not re-scaled to DNS profiles ([D] p. 17).

**D4. The LES.** `PimpleSolver` with `PimpleSettings::piso(nu)`, `time_scheme = Bdf2`, `convection = Central` (as the
library pattern `sgs_taylor_green.rs`, with the second-order time scheme for a turbulent run), the Laplacian viscous
form (default; ADR 0026 addendum A1); WALE through `create_model("wale", ctx)` with walls `ymin`, `ymax` (wall-resolved,
`nu_t = 0` on the wall faces), updated before every step (`m.update`, `s.nu_face = Some(m.nu_face())`), Cw 0.325
unverified. `dt = 0.005` (CFL in x about 0.58 at `U_c+ + 3 u_rms`, `S/estimate.log`; [D] ran at CFL about one). Initial
field: the inlet mean `U_in(y)` in every cell, pressure 0.

**D5. Developing length, station, band, window (fixed here).** Developing length `L_d = 10 delta`: [D] p. 14, the mean
profiles with this inflow agree with DNS at `x = 10 delta`, and Fig. 9 has the friction velocity within 1 % from about
`x = 5 delta`. Station: the cells whose centre x is within half a cell of `x_s = 64.5 * 8 pi/128 = 12.6645` (the column
i = 64), 2.66 delta beyond `L_d` and 12.47 delta upstream of the outlet. Run: 3000 steps of 0.005 (15 `delta/u_tau`,
9.2 flow-throughs at the Reichardt bulk velocity 15.488); the first 1000 steps (3.1 flow-throughs) are the transient; the
averaging window is steps 1001 to 3000 (10 `delta/u_tau`, 6.2 flow-throughs), every step. Averages: `<U>(y)` over the
window, the span (32 cells) and the two walls (rows `j` and `63 - j`, equal distances by the symmetric grading); wall
shear `tau_w = nu u_x,c / d_n` of the station's wall faces (`d_n` the face-to-centre distance, the cell value relative to
the zero wall velocity), averaged over the window, the span and both walls; `u_tau = <tau_w>^(1/2)` (from the computed
shear, not the target). `y+ = d u_tau/nu`, `U+ = <U>/u_tau`. The band: every row with `y+ >= 30` ([D] Eq. 7, p. 9) up to
the centre (`d <= 1`); the rows are counted in the result.

**D6. The log-law evaluator (one function, used by H1 and by E1, E2).** Given points `(y+, U+)`, it returns the largest
`|U+/(ln(y+)/0.41 + 5.2) - 1|` over the points with `y+ >= 30` and the number of such points.

**D7. What to expect (the estimate).** [MKM] itself is above the log law by 2.76 %, 3.85 %, 4.34 % and 4.14 % at y+ 30.0,
49.1, 98.0 and 147.7 (`S/estimate.log`): a LES that reproduced the DNS exactly would pass with 0.66 % to spare at y+ 98.
The sampling error of `U+` over the window, from first principles with an integral time scale of 0.2 delta/u_tau taken as
an assumption, three independent spanwise samples and the two walls, is about 1.2 % for `<U>` and 1.6 % for `u_tau`, 2.0 %
combined (`S/estimate.log`). Coarse wall-resolved LES at `Delta x+ = 35` also moves the mean profile by a few percent in a
direction not known here. The expected outcome of H1 is therefore uncertain, with a miss as likely as a pass; the
registration does not tune anything to change that.

**D8. Wall time.** ADR 1180's basis, 17 us per cell-step on one thread (ADR 0363): 4.46 s a step, 3000 steps 3.7 h at one
thread, 1.2 h at three times that speed. The probe P1 (10 steps of the full mesh) gives the measured rate; the updated
estimate goes in addendum 1 before the run is handed to the lead. H1 is **heavy and not started by this part**.

## Checks (rule 14)

The test file is `crates/rcfd-turb/tests/f207_channel_les.rs`, run as
`cargo test -p rcfd-turb --release --test f207_channel_les`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | channel LES recovers the log law within 5 percent after a developing length | `h1_channel_les_recovers_log_law_after_developing_length` (ignored, heavy; run by the lead): the case D2 to D5, 3000 steps; D6 on the station's rows with `y+ >= 30`; also no divergence (`diverged` is `None`) | every row `abs(U+/(ln(y+)/0.41 + 5.2) - 1) <= 0.05`, at least one row in the band | the acceptance of F-207 (5 percent); kappa, B from `0000-base.part` line 151 | largest deviation 0.043 if the LES equals [MKM], with about 0.02 of sampling error (D7) | 1.15 | validation |
| A1 | the adapter returns P1's values (the brief) | `a1_adapter_returns_generator_values_bit_for_bit`: the inlet faces of the D2 mesh, spec of D3; (i) mean 0 and scale 1: 20 calls of `next` equal 20 `step`s of a second generator of the same spec, every component `==`; (ii) the mean and scale of D3: every component's bits equal those of `mean + scale * u'` computed in the test from a third generator; (iii) control: a generator of seed 2 differs in at least one bit | exact | the brief ("bit for bit"); rule 3 | holds | exact | code verification |
| M1 | mass conservation of a short run (the brief) | `m1_short_run_conserves_mass`: the case D2 to D4 on a mesh of 16 x 16 x 8 cells of the same domain, 20 steps; after every step (i) the net boundary flux `abs(sum phi_b)` against the inlet flux `Q = abs(sum_inlet phi_b)`, (ii) the inlet flux against `sum u_f . S_f` of the adapter's values of that step, (iii) no divergence | (i) `<= 3.08e-4 Q`; (ii) relative `<= 1e-12`; (iii) `diverged` is `None` | (i) first principles: the net flux is the sum of the pressure residuals, `<= N^(1/2) 1e-7 ||r_0||`, `||r_0|| <= 4 (n_x + 1) Q` (`S/estimate.log`; `tol_rel` 1e-7 of `PimpleSettings::piso`); (ii) the tolerance table, two routes separated by rounding only (`<= 1e-12`) | (i) about 1e-9 Q; (ii) about 1e-15 | (i) 3e5; (ii) 1e3 | code verification |
| P1 | timing probe (the brief) | `p1_timing_probe_full_mesh`: the D2 mesh and set-up, 10 steps; prints the set-up time and the mean step time of steps 2 to 10 | mean step time `<= 17.8 s` (4 times ADR 1180's one-thread basis of 4.46 s) | the tolerance table, run time as a budget; ADR 1180's cost basis | 1.5 to 4.5 s | 4 to 12 | unchanged default output |
| E1 | the evaluator of H1 | `e1_log_law_evaluator_on_dns_points`: D6 on the four [MKM] points | largest deviation within `1e-5` of 0.043350 (at y+ 98.037), 4 points, verdict pass | the tolerance table, agreement with a closed form exact for the discrete problem (here to the printed digits of the closed form, 1e-5) | 0 | exact | code verification |
| E2 | negative control of E1 | `e2_log_law_evaluator_rejects_a_shifted_profile`: the same points with U+ times 1.02 | largest deviation `>= 0.05` (verdict miss), 0.06422 expected | E1, the other way round | 0.0642 | 1.28 | code verification |
| L1 | defaults unchanged | `git diff --name-only 14d176895 HEAD`: only the owned files; `git diff 14d176895 HEAD -- crates/rcfd-turb/src/synthetic_inflow.rs` removes no line | as stated | rule 3; the brief's owned files | holds | exact | unchanged default output |
| L2 | - | `cargo fmt -p rcfd-turb --check`; `cargo clippy -p rcfd-turb --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1183-F-207.json`; `git apply --check` of the committed patch; every relative link of this ADR resolves | pass each | rules 7, 9, 16 | pass | exact | code verification |
| G | the registered run | one full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/f207-channel-les`, `gh workflow run gate.yml --ref gate/f207-channel-les -f os=windows-latest -f shards=4`; base run 49811001639 at 0c0f3f895 (Windows, shards 4, no failed test) | met when every test this work added and the gate runs (A1, M1, P1, E1, E2) is in its test log as ok, H1 is listed as ignored, and the set of failed tests holds no test that is not failed in the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence | the brief | met | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

`baseline_hashes` is not run: no shared solver file is touched (L1). The brief allows locally only `cargo check`, fmt,
clippy, the new test file and the mutations; `--lib` of `rcfd-turb`, P1's `f207_synthetic_inflow` and `docs_site` run in G.

**Order.** `cargo check -p rcfd-turb --tests`; one local run of the new test file without H1 at the code commit (A1, M1,
P1, E1, E2; recorded; the registered run is G); fmt and clippy; the mutations; the committed patch; addendum 1 with P1's
updated wall-time estimate, the proposal; L1, L2 and P at the head; then G, once, on the final head. H1 is not started. A
miss in the local run is recorded as a miss (rule 2) and is not corrected without an amendment committed before the
corrected run.

The exact command of H1, for the lead (one run, on the merged or the gate head, nothing else heavy beside it):

```text
RAYON_NUM_THREADS=4 cargo test -p rcfd-turb --release --test f207_channel_les h1_channel_les_recovers_log_law_after_developing_length -- --ignored --nocapture
```

It prints `u_tau`, every station row (d, y+, U+, the log law, the deviation) and the verdict; its outcome is recorded in
an addendum of this ADR by whoever reads it.

### Negative controls and mutations (rule 16)

Controls: A1 (iii) and E2. Mutations, each applied to a scratch copy (`S/mut`, a `git archive` copy of the code commit,
built with its own target folder under S) by a scratch script with a guard that the replaced text occurs once, then the
named test, once:

| Id | Mutation | Must be caught by | Expected effect |
|---|---|---|---|
| MU1 | the adapter drops the scale (`mean + u'`) (committed) | A1 (ii) | bits differ on the ramped faces |
| MU2 | the adapter drops the mean (`scale * u'`) | A1 (ii) | bits differ on every face |
| MU3 | the adapter calls `gen.step()` twice per `next` | A1 (i) | the values of call 1 are those of step 2 |
| MU4 | the evaluator's B 5.2 replaced by 5.0 | E1 | largest deviation 0.056244 (at y+ 98.037) |
| MU5 | the harness sets the inlet condition only before the first step | M1 (ii) | the inlet flux of steps 2 to 20 is the first step's |

MU1 is committed as `crates/rcfd-turb/tests/f207_channel_les.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-turb --release --target-dir target/mutation --test f207_channel_les a1_adapter_returns_generator_values_bit_for_bit`.
None of the mutations can be caught by H1 within this part (it is not run here).

## Decision rule

**done** for P3 (the channel-LES clause of F-207) if H1 holds in the lead's run with no amendment, G is met, L1, L2 and P
pass (the defaults bit-identical) and each of MU1 to MU5 is caught by its registered test; **partial** otherwise, naming
what missed or was not run. A check whose run was not made is not met: until the lead's run of H1 is read, P3 is
**partial**, whatever else holds. F-207 itself is done only when its three clauses are met (P1, P2, P3).

## Not covered

- [D]'s convective outlet (p. 11): the Neumann outlet of the solver is used; its upstream influence at 12.47 delta is not
  measured here.
- The WALE constant (unverified, above); Smagorinsky with van Driest is not run.
- The transposed viscous term (the Laplacian form, ADR 0026 A1).
- Grid convergence of the LES, the Reynolds stresses and the friction velocity against [MKM] (the clause names the mean
  profile only); u_tau is reported, not checked.
- Case-tree keys for the synthetic inflow (a follow-up item, ADR 1180 question 3).
- A smaller variant of H1 under 30 minutes: none is registered.

## Addendum 1: results of the local runs (2026-12-16)

Written after the local runs and before the registered run G; nothing above is changed. Written by Claude Opus 5.5
(`claude-opus-5-5`). Commits: a61716a07 (this registration, alone), f246a0426 (the adapter, the test file and the
reference-data part), 11757e1a8 (the committed mutation MU1), 37eba8fed (P1 kept as an ignored known-miss record, rule 2),
1b1af775d (the adapter's method `next` renamed `next_bc`, see deviations), then this addendum with the proposal. Runs in
release, one at a time, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, target folder under S: `cargo check -p rcfd-turb
--tests` (clean); one run of the new test file at f246a0426 (`S/local_run.log`, 4 passed, 1 failed, 1 ignored, 550.7 s
with one test thread); fmt and clippy.

### Checks (local run at f246a0426; the registered run is G)

| Id | Limit | Measured | Met |
|---|---|---|---|
| H1 | every row with `y+ >= 30` within 0.05 of the log law | not run (heavy; the lead schedules it) | not run |
| A1 | exact | (i) 20 calls equal, (ii) every component's bits equal, (iii) seed 2 differs | yes |
| M1 | (i) `<= 3.08e-4 Q`; (ii) `<= 1e-12`; (iii) no divergence | (i) 5.061e-13; (ii) 0 (equal); (iii) none in 20 steps | yes |
| P1 | mean step time `<= 17.8 s` | set-up 108.5 s; step times 37.19, 36.46, 34.12, 35.01, 43.27, 46.81, 62.03, 44.33, 35.50, 43.61 s; mean of steps 2 to 10 **42.349 s**; 3000 steps 35.32 h | **no (missed)** |
| E1 | 0.043350 within 1e-5, 4 points | 0.043350, 4 points | yes |
| E2 | `>= 0.05` | 0.064217 | yes |
| L2 (part) | fmt, clippy | `cargo fmt -p rcfd-turb --check` clean; `cargo clippy -p rcfd-turb --release --all-targets -- -D warnings` failed once at f246a0426 (`should_implement_trait` on `InflowBc::next`), clean at 1b1af775d | yes at 1b1af775d |

**P1's miss (rule 2).** The limit stays 17.8 s. The test is kept as the ignored record
`p1_timing_probe_full_mesh_known_miss` with the measured number in its reason; it is not tuned, and the gate does not run
it, so G cannot show P1 as ok and is missed on that row by its own rule. Not diagnosed here: the measured 42.3 s a step is
9.5 times ADR 1180's one-thread basis of 4.46 s (ADR 0363, a PISO case without a subgrid model, Euler and upwind) on a
machine shared by some twenty agents; the parts of the step (WALE gradient and face viscosity, the central-scheme momentum
solves, BDF2, the pressure solves) were not timed separately. The set-up (108.5 s) is mostly the wall-distance and
nearest-wall search of `WallInfo` over 262 144 cells and 8 192 wall faces (not timed separately either).

**Updated wall time of H1 (D8), for the lead.** At the measured rate on this machine under its load: 108.5 s + 3000 x
42.35 s = **35.3 h** on 4 threads, against ADR 1180's 1.2 to 3.7 h. The mesh and the run are not changed (the brief).

### Mutations

Each run once on `S/mut` (a `git archive` copy of f246a0426), by `S/mutate.py` (the replaced text found once), logs
`S/mutate_MU*.log`, summary `S/mutations.log`:

| Id | Caught by | What failed |
|---|---|---|
| MU1 (committed) | A1 | (ii) the bits of a ramped face (line 189) |
| MU2 | A1 | (ii) the bits (line 189) |
| MU3 | A1 | (i) adapter against the generator (line 166) |
| MU4 | E1 | largest deviation 0.056244 |
| MU5 | M1 | (ii) inlet flux against the adapter 1.445e-2 |

Deviations: (1) `InflowBc::next` of D1 is named `next_bc` (clippy's `should_implement_trait` under `-D warnings`); the
behaviour is the same, the committed patch applies unchanged (`git apply --check`), and A1, M1 were not run locally again
after the rename (G runs them). (2) P1 is an ignored known-miss record (above).

Actual size: partial; 1; 1; 2; 110000.

Decision by the registered rule: **partial** for P3. H1, the clause's check, was not run (heavy, for the lead), P1 missed
its budget, and G cannot be met on its P1 row. A1, M1, E1, E2 and MU1 to MU5 as registered. F-207 stays **partial**.

### Open questions for the maintainer

1. H1 at about 35 h on the shared machine (measured rate). (a) The lead runs it as registered, one run, with nothing heavy
   beside it; (b) first a diagnosis of the step cost, registered under F-207 (rule 13), timing each part of one step of
   the D2 case and comparing with ADR 0363's 17 us per cell-step, then (a); (c) a hosted runner (the 6 h job limit of
   GitHub-hosted runners rules it out at this rate). Recommended: (b) then (a): a cost nine times the basis may be a
   removable overhead, and the run is long enough that knowing it first pays.
2. The WALE constant Cw 0.325 is unverified (no source read). (a) Leave as recorded; (b) a follow-up that sources Cw and
   Cs from a published paper read in full. Recommended: (b), before H1's result is used beyond this clause.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1183, 2026-12-16, partial (part P3 registered, heavy run not made): rcfd_turb::synthetic_inflow::InflowBc feeds P1's generator to an inflow-outflow channel LES (WALE, PISO, BDF2, central) at Re_tau 178 on 128 x 64 x 32 cells, Davidson's inflow (Davidson 2007, section 6.1); the log-law check H1 at 12.7 delta is an ignored heavy test for the lead; adapter bits, mass, evaluator checks and 5 of 5 mutations held, the timing probe missed (42.3 s a step, H1 about 35 h).

> Gap: Met: the synthetic-inflow clause (ADR 1181). Missing: channel LES recovering the log law within 5 percent after a developing length (ADR 1183: case, adapter and check H1 are in place; H1, about 35 h at the measured rate, has not been run) and decaying isotropic turbulence following the Comte-Bellot and Corrsin decay (part P2, ADR 1182). Not delivered: the subgrid and hybrid variants the title lists, case-tree keys for the synthetic inflow.

The same entries are `docs/roadmap/proposals/1183-F-207.json`.

## Addendum 2: the registered run G (2026-12-17)

Written after G was read; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`).

G: gate run 49926008908 (`gate.yml`, windows-latest, shards 4) on 6089a6757 (`6089a6757d132e3691bf64d53d752bb255111bf5`),
dispatched once on the branch `gate/f207-channel-les`, conclusion success; the branch was deleted from origin after the
run was read. Every shard's `gate_test` line reads "0 failed"; the base run 49811001639 at 0c0f3f895 has no failed test
either, so the failed set holds no test outside the base's. The tests of this work, from the logs (shard 1's `times.tsv`
for the ignored ones):

| Test | Line |
|---|---|
| A1 | `ok 6.8s f207_channel_les::a1_adapter_returns_generator_values_bit_for_bit` |
| M1 | `ok 0.8s f207_channel_les::m1_short_run_conserves_mass` |
| E1 | `ok 0.0s f207_channel_les::e1_log_law_evaluator_on_dns_points` |
| E2 | `ok 0.0s f207_channel_les::e2_log_law_evaluator_rejects_a_shifted_profile` |
| H1 | `h1_channel_les_recovers_log_law_after_developing_length ignored` |
| P1 | `p1_timing_probe_full_mesh_known_miss ignored` (the known-miss record of addendum 1) |

G is **missed on its P1 row only**: the registered rule needs P1 ok in the log, and P1 is an ignored known-miss record
since its local miss. Every other condition of G is met. At 6089a6757: L1 (only the owned files; no line of P1's module
removed), L2 (fmt, clippy, the proposal check, `git apply --check` of the patch, the links) passed; P gave two failures,
both generated files that are only not current (`docs/adr/index.md`, `docs/reference-data.md`), left to the lead (rule 7).

The probe P1, for the step-time diagnosis: the D2 case of 262 144 cells (128 x 64 x 32), the set-up of D2 to D4 (WALE,
PISO with two correctors, BDF2, central convection, `InflowBc` inlet), 10 steps of dt 0.005, `RAYON_NUM_THREADS=4`, one
test thread, release, `CARGO_BUILD_JOBS=2`, on the shared local machine under the load of some twenty agents; it timed the
set-up (108.5 s, `case(FULL)`: mesh, geometry, solver, WALE model with its wall search, generator) and each whole step
(`advance`: `next_bc`, `set_bc`, `m.update`, `nu_face`, `s.step`), mean of steps 2 to 10 42.349 s.

Decision by the registered rule: **partial** for P3. H1 was not run (heavy; the lead holds it for a step-time diagnosis),
P1 missed, and G is missed on the P1 row. F-207 stays **partial**.

## Addendum 3: the note entry with the gate run (2026-12-17)

The note of addendum 1 replaced by this one, which names G; the status and the gap are unchanged. The same entry is in
`docs/roadmap/proposals/1183-F-207.json`.

> Note: ADR 1183, 2026-12-16, partial (part P3 registered, heavy run not made): rcfd_turb::synthetic_inflow::InflowBc feeds P1's generator to an inflow-outflow channel LES (WALE, PISO, BDF2, central) at Re_tau 178 on 128 x 64 x 32 cells, Davidson's inflow (Davidson 2007, section 6.1); the log-law check H1 at 12.7 delta is an ignored heavy test for the lead; adapter bits, mass, evaluator checks and 5 of 5 mutations caught in gate run 49926008908, the timing probe missed (42.3 s a step, H1 about 35 h).
