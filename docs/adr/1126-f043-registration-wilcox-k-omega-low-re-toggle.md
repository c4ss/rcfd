# ADR 1126: F-043 registration: the low-Re toggle, as the Wilcox (2006) k-omega model with the published low-Reynolds-number damping

Status: **REGISTERED 2026-12-16, written before any code of F-043 and before any run of its checks.** What was done
before this text: reading (below), the download of the source page and its equation images into the scratch folder, and
the arithmetic of the estimates (a Python script in the scratch folder, `calc/est.py`, which iterates the scalar
recursions written below; not a check). No code of the model or of its tests is written. Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f043-generalised-komega-lowre.md` ([the brief](briefs/f043-generalised-komega-lowre.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f043-generalised-komega-lowre`,
at the brief's commit cc9044dcd (`cc9044dcd8ac4faf1ff63920a2a3f102a735fa01`), the base B of every comparison below.
Scratch folder `E:/projects/cfd/w49i-work/f043-generalised-komega-lowre-scratch` (S below).

Size (agent): done; 0; 0; 1; 70000

## The item and the part registered

The acceptance of F-043 (read from `docs/roadmap.json` by a script): "Flat plate / BFS / NACA0012 validation passes; y+~1
meshes stable". Its gap ends: "generalised k-omega/EARSM and the low-Re toggle not done". The brief gives this work that
last clause and asks to register which of the three it covers. **This registration covers one: the low-Re toggle.**
Generalised k-omega and the explicit algebraic Reynolds-stress closure are not attempted (one done well, as the brief
says); the flat plate, step and NACA0012 clauses belong to the other two parts of F-043 (briefs
`f043-sst-plate-bfs-misses` and `f043-naca0012`).

Why the low-Re toggle, and why on a new model: the only openly readable source found for a low-Reynolds-number damping of
the k-omega family is the NASA Turbulence Modeling Resource page of the Wilcox model, which gives the low-Re version of
Wilcox (2006) (`Wilcox2006-LRN`) as a set of replacements in the standard `Wilcox2006` model. The brief leaves `sst.rs`
and the SST and BSL test files to the other parts of F-043; a damping inside the SST sweep would edit `sst.rs`. A new
model file with its own registry entry is within the files this work owns, and carries both forms, standard and low-Re,
behind one option, which is the toggle.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The F-043 entry of
`docs/roadmap.json` (by a script). `crates/rcfd-turb/src/sst.rs` in full; `crates/rcfd-turb/src/model.rs` lines 1 to 220
and 450 to 944 (the trait, the SST adapter, the registry); `crates/rcfd-turb/src/lib.rs`; of `eddy.rs`
`effective_viscosity`; of `kepsilon.rs` `velocity_gradient`; of `rcfd-fv` `ddt.rs` lines 30 to 110 and the constructors
of `field.rs`; of `rcfd-api` `src/turb.rs` lines 295 to 330 and the lines that build `ModelContext` (`omega0`); of
`rcfd-api/tests/f300_transient_rans.rs` lines 225 to 340 and of `sgs_tree.rs` lines 278 to 286 (the tests that walk the
registry's keys); `docs/process/tolerances.md` (the table); `.github/workflows/gate.yml` (outline); ADR 1101 (form).

**Source (rule 4), opened and read here.** NASA Langley Turbulence Modeling Resource, "The Wilcox k-omega Turbulence
Model", https://tmbwg.github.io/turbmodels/wilcox.html (last updated 10/04/2024 on the page), fetched 2026-12-16; the
page and its equation images are in S (`src/wilcox.html`, `src/wilcox2006_eqns/`, `src/wilcox2006_lrn/`) and were read as
images. The page cites Wilcox, D. C., *Turbulence Modeling for CFD*, 3rd edition, DCW Industries, 2006, and Wilcox,
AIAA J. 46(11), 2008, 2823-2838, doi:10.2514/1.36541; neither was read here, and nothing is taken from them beyond what
the page prints. The locators below are the page's sections and the numbers of its equation images (`eqns/imgN`,
`lrn/imgN`). The NASA page is a government research resource, not a vendor's.

Section "Wilcox (2006) k-omega Two-Equation Model (Wilcox2006)", kinematic form (`rho = 1`, incompressible):

```text
dk/dt + div(u k) = P - beta* omega k + div((nu + sigma_k k/omega) grad k)                         (eqns/img2)
dw/dt + div(u w) = gamma (w/k) P - beta w^2 + div((nu + sigma_w k/omega) grad w)
                   + (sigma_d/w) grad k . grad w                                                   (eqns/img3)
nu_t = k / w^,  w^ = max(w, C_lim sqrt(2 Sb_ij Sb_ij / beta*)),  Sb_ij = S_ij - (1/3) div u delta_ij (eqns/img7-9)
sigma_k 0.6, sigma_w 0.5, beta* 0.09, gamma 13/25, C_lim 7/8, beta = beta_0 f_beta, beta_0 0.0708   (eqns/img17-23)
f_beta = (1 + 85 chi)/(1 + 100 chi), chi = |Om_ij Om_jk Sh_ki / (beta* w)^3|,
Sh_ki = S_ki - (1/2) du_m/dx_m delta_ki, Om_ij = (du_i/dx_j - du_j/dx_i)/2                         (eqns/img24-27)
sigma_d = 0 for grad k . grad w <= 0, 1/8 for grad k . grad w > 0                                   (eqns/img28-29)
k_wall = 0; w_wall -> 6 nu/(beta_0 d^2) as d -> 0                                                   (eqns/img12, img14)
```

The production is taken as `P = nu_t S^2` with `S^2 = 2 S_ij S_ij`, the form the page names `(Wilcox2006m)` ("most
common"). Section "Low Reynolds Number Version of Wilcox (2006) k-omega (Wilcox2006-LRN)": the same model with

```text
beta*  = 0.09 (100 beta_0/27 + (Re_T/R_beta)^4) / (1 + (Re_T/R_beta)^4)                (lrn/img3, in place of img2)
gamma  = 13/25 (alpha_0 + Re_T/R_w)/(1 + Re_T/R_w) (alpha*)^-1                          (lrn/img5, in place of img4)
nu_t   = alpha* k / w^                                                                  (lrn/img7, in place of img6)
w^     = max(w, C_lim sqrt(2 Sb_ij Sb_ij / (beta*_0/alpha*)))                           (lrn/img9, in place of img8)
nu + sigma_k alpha* k/w,  nu + sigma_w alpha* k/w  in the k and w diffusion terms       (lrn/img12, img15)
Re_T = k/(nu w),  alpha* = (alpha*_0 + Re_T/R_k)/(1 + Re_T/R_k)                         (lrn/img16, img17)
R_beta 8, R_k 6, R_w 2.61, alpha_0 1/9, alpha*_0 = beta_0/3, beta_0 0.0708, beta*_0 0.09 (lrn/img18-24)
```

Every other `beta*` of the model (the k destruction, `chi`) is the damped one, since the page says "instead of beta* use"
the damped form; the limiter has `beta*_0/alpha*` as printed in lrn/img9.

## Design

**D1. A new model, `crates/rcfd-turb/src/komega_wilcox.rs`, `KOmegaWilcox`.** The equations above, incompressible and
kinematic, on the same finite-volume pattern as `sst.rs` (whose public helpers and `velocity_gradient` it calls; `sst.rs`
is not edited): `k` then `omega` per sweep, convection `rcfd_fv::convection` (upwind by default), diffusion
`laplacian_opt` with the face diffusivities above (`effective_viscosity` of the cell values `sigma alpha* k/omega`),
destruction implicit on the diagonal (`beta* omega` and `beta omega`), production and cross-diffusion explicit (the
cross-diffusion is non-negative by its `sigma_d`), the omega production written `gamma alpha* (omega/w^) S^2`, which is
`gamma (omega/k) P` without a division by `k`. `Sb` is the trace-free strain; `chi` and `f_beta` as printed (zero in 2-D).
Steady sweeps relax `k`, `omega` and `nu_t` as the SST model does; after `begin_step(dt, scheme)` every sweep adds the
time derivative of `rcfd_fv::ddt::add_ddt` in place of the relaxation and takes the new `nu_t`, as the SST model does
(ADR 0199 D1). Floors `k, omega >= 1e-30` only guard a division (they do not act in the checks below).

**D2. The toggle.** `low_re: bool` on the model, default `false` (the standard `Wilcox2006`); `true` is `Wilcox2006-LRN`.
Through the interface: `set_option("low_re", "on" | "off")`; any other value is refused with the reason. The damping
functions are public free functions (`lrn_alpha_star`, `lrn_beta_star`, `lrn_gamma`) so that they are checked on their
own.

**D3. Walls.** `k = 0` on the wall faces (eqns/img12). For omega the page gives the asymptote `6 nu/(beta_0 d^2)`
(eqns/img14) and says that many codes use Menter's approximate wall condition instead (the SST page: ten times the
asymptote at the first-cell distance). The model fixes `omega = 10 * 6 nu/(beta_0 d_1^2)` on the wall faces, `d_1` the
distance of the first cell centre, the form `sst.rs` uses with this model's `beta_0`: taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation). No wall law: the low-Re model is meant for `y+` of order 1; the wall
`y+` reported is the laminar one (`u_tau = sqrt(nu U/d_1)`), as the SST `LowRe` mode. No check below covers the wall
condition (see "What is not covered").

**D4. Registry entry.** `model.rs` gains one entry, last, under the key `k_omega_wilcox` with the adapter
`WilcoxModel`; no existing entry, its order or its text changes, and `supports_transient` is not changed (it answers
`false` for the new key, as for any plug-in key, so `f300_transient_rans` T1 treats it as a plug-in and is unchanged).
The factory refuses a context with `omega0 <= 0` with the reason (the case tree gives `omega0 = 0` to a plug-in; see
question 1). The coefficients are listed as fixed at the page's values; a different value is refused, as for SST.
`lib.rs` gains `pub mod komega_wilcox;` and a `pub use` of the model. Nothing in `rcfd-api` is changed: no schema key, no
golden, no hash table.

## Checks (rule 14)

All in the new file `crates/rcfd-turb/tests/f043_wilcox_low_re.rs` (header `ADR 1126`, `F-043`), run locally in release
and in the registered gate run. Tolerance rows are those of [tolerances.md](../process/tolerances.md). `B` the brief's
commit, `H` the final head.

| # | Check (test) | Case | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | `c1_damping_functions_limits_and_fixed_point`: `lrn_alpha_star(0) = beta_0/3`, `lrn_beta_star(0) = 0.09 * 100 beta_0/27`, `lrn_gamma(0) = 13/25 alpha_0/alpha*_0` (2.448210922787194), and at `Re_T = 1e15` `alpha* = 1`, `beta* = 0.09`, `gamma = 13/25`; `lrn_beta_star(Re_inf) = beta_0` at `Re_inf = 8 ((2 beta_0/3)/(0.09 - beta_0))^(1/4)` = 10.017288448071971 | closed forms of lrn/img3, img5, img17 | relative `<= 1e-12` | tolerances.md row "Same discrete problem by two routes" (only rounding separates) | 1e-14 | 100 | code verification |
| C3 | `c3_low_re_decay_reaches_the_damping_fixed_point`: decaying turbulence, `u = 0`, `low_re` on, 400 Euler steps of `dt = 1/omega` (cell value at the step's start), from `Re_T = 100` and from `Re_T = 1`; `Re_T` of every cell at the end against `Re_inf` | 4 x 4 box (`box_2d`, no walls), `nu = 1e-3`, `omega_0 = 1e6`, `k_0 = Re_T nu omega_0` | relative `<= 1e-6` for both starts | tolerances.md row "Agreement with a closed form" (exact for the discrete problem: the fixed point of the Euler recursion is `beta*(Re_T) = beta_0`, the same as the continuum's) | 1.8e-7 (from 100), 2.8e-9 (from 1) | 5.7, 350 | solution verification |
| C3n | negative control in C3: the same run with `low_re` off | as C3 | relative distance of `Re_T` from `Re_inf` `>= 0.5` | the claim: the attractor is the damping's | 0.99 | 2 | code verification |
| C4 | `c4_standard_decay_equals_the_discrete_closed_form`: `low_re` off, 50 Euler steps of `dt = 0.5/omega`: `k_n = k_0 (1 + 0.045)^-n`, `omega_n = omega_0 (1 + 0.5 beta_0)^-n` | as C3, `k_0 = 1`, `omega_0 = 10`, `nu = 1e-5` | relative `<= 1e-9` | tolerances.md row "Agreement with a closed form", exact for the discrete problem | 1e-14 | 1e5 | code verification |
| C5 | `c5_standard_decay_converges_first_order_to_the_continuum`: `low_re` off, constant `dt` 0.01, 0.005, 0.0025 to `t = 10`; `k` against `k_0 (1 + beta_0 omega_0 t)^(-beta*/beta_0)`, `omega` against `omega_0/(1 + beta_0 omega_0 t)` | as C4 | (a) observed order of `k` from each pair within 0.5 of 1; (b) `k` error at `dt = 0.0025` `<= 1e-3`; (c) `omega` error `<= 1e-9` at every `dt` | (a) row "Observed order of accuracy"; (b) row "Agreement with a closed form", exact only for the continuum; (c) same row, exact for the discrete problem (the implicit Euler step of `dw/dt = -beta_0 w^2` with `w` lagged once is `1/w_{n+1} = 1/w_n + beta_0 dt`) | (a) 0.999, 0.999; (b) 2.7e-4; (c) 3e-15 | (a) 0.5/0.001; (b) 3.7; (c) 3e5 | solution verification |
| C6 | `c6_eddy_viscosity_and_limiter_both_branches`: one steady sweep on the uniform shear `u = (G y, 0, 0)`; every cell's `nu_t` against `alpha* k/max(omega, C_lim sqrt(G^2/(beta*_0/alpha*)))` (LRN) or `k/max(omega, C_lim sqrt(G^2/0.09))` (standard) of the cell's new `k`, `omega`; `G = 0.1` (the `omega` branch: after the sweep `omega` about 3 against a limiter value about 0.29) and `G = 100` (the limiter branch: `omega` about 180 against about 290), `low_re` on and off | 4 x 4 box periodic in `x`, `u` fixed on `ymin`/`ymax` to the same line (Green-Gauss exact: `2 Sb Sb = G^2`), `nu = 1e-5`, `k_0 = 1`, `omega_0 = 10` | relative `<= 1e-12`, and the active branch is the one named | row "Same discrete problem by two routes" (rounding) | 1e-14 | 100 | code verification |
| C7 | `c7_registry_entry_and_options`: `create_model("k_omega_wilcox", ctx)` builds a model with key `k_omega_wilcox`; `set_option("low_re", "on")` and `"off"` accepted, `"yes"` and an unknown option refused; `omega0 = 0` refused; the registry's first seven keys and docs are those of B in B's order, the new key last; `supports_transient("k_omega_wilcox")` is `false` | none | exact | rule 3 (defaults unchanged) and D2, D4 | exact | n/a | unchanged default output |
| C8 | defaults bit-identical: `crates/rcfd-api/tests/baseline_hashes.rs` in the registered run | the gate | passes, or fails only as in the base run (below) | rule 3 | passes | n/a | unchanged default output |
| C9 | the registered run (below) | the gate | its rule (below) | the brief | met | n/a | unchanged default output |

The roadmap acceptance of F-043 (flat plate, step, NACA0012, y+ stability) has no row: none of its clauses is in this
part; this part adds a row for its gap's low-Re toggle only. No validation row: the part claims no agreement with a
measured case.

**The registered run (the brief, item 4).** On H: `git push origin HEAD:refs/heads/gate/f043-generalised-komega-lowre`,
`gh workflow run gate.yml --ref gate/f043-generalised-komega-lowre -f os=windows-latest -f shards=4`, waited for in the
background; made once. The base is run 49646095945 at c7260ba40. **Rule:** the run is met when every test of
`f043_wilcox_low_re` (the six above) is in its test logs as ok, and its set of failed tests holds no test that is not
failed in the base run; a failed test outside the base's set is this work's miss until shown otherwise, with the
evidence. The branch is deleted from origin when the run is read. Locally only: `cargo check`, `cargo fmt --check` and
`cargo clippy --all-targets -- -D warnings` of `rcfd-turb`, the new test file, and each mutation against the one test
that should catch it, with `CARGO_BUILD_JOBS=2` and a target folder in S.

## Mutations (rule 16)

Each made on a copy of the code (applied in the worktree only for the one run, then reverted; the diff kept in S) and run
against the named test, in release:

| # | Mutation | Expected to fail |
| --- | --- | --- |
| M1 | exponent 4 of `(Re_T/R_beta)` in `lrn_beta_star` made 2 | C1, C3 |
| M2 | `lrn_gamma` multiplied by `alpha*` instead of divided | C1 |
| M3 | the toggle ignored in `beta*` (the sweep always uses 0.09) | C3 (**committed** as `crates/rcfd-turb/tests/f043_wilcox_low_re.mutation.patch`, `# expect-fail: cargo test -p rcfd-turb --release --test f043_wilcox_low_re c3_low_re_decay_reaches_the_damping_fixed_point`) |
| M4 | the LRN limiter uses `beta*_0` instead of `beta*_0/alpha*` | C6 |
| M5 | `alpha*` left out of the LRN `nu_t` | C6 |
| M6 | `beta_0 = 0.075` (SST's `beta_1`) | C4, C5 |

## Decision rule

**Done for the registered part** (the low-Re toggle of the gap) if C1 to C9 hold, in the registered run, with no
amendment, the defaults are bit-identical (C7, C8) and each mutation M1 to M6 is caught by its test; **partial**
otherwise. F-043 itself stays partial: its acceptance (flat plate, step, NACA0012, y+ stability) and the gap's
generalised k-omega and EARSM are not this part's; the proposal file says what it still lacks.

## What is not covered

- Generalised k-omega (coefficients a user calibrates) and the explicit algebraic Reynolds-stress closure: not attempted.
- The wall condition (D3), convection and diffusion of the new model are built but no registered check verifies them: the
  decay cases are uniform (no flux, no gradient) and the shear case checks the eddy viscosity of one sweep. A wall-bounded
  verification (a channel at `y+ ~ 1` against DNS) would be a validation row and is a follow-up.
- The case tree: no schema key (`turbulence.model = "k_omega_wilcox"`, `turbulence.low_re`) and no `omega_initial` for a
  plug-in; a case cannot select the model yet. That is an additive schema golden edit and waits for the maintainer
  (question 1). The transient algorithms of the case tree do not take the key (`supports_transient` unchanged).
- The `chi_w` (Pope) term is built but zero in every check (all cases are 2-D).

## Open questions for the maintainer

1. **Case-tree keys.** Options: (a) add `k_omega_wilcox` to `turbulence.model`, a key `turbulence.low_re` (bool, default
   false) and `omega_initial` for the new model in `rcfd-api` (an additive schema golden edit, with the diff at the merge);
   (b) leave the model in the library and the registry only. Recommendation: (a), as a follow-up with its own channel
   check, after this part is merged.

## Amendment 1 (2026-12-16, before any run): eight shards

Written and committed before the registered run and before any run of a check. The lead's message of 2026-12-16, on the
maintainer's instruction of that day ("use more shards to speed up the gates"): the one registered gate run is dispatched
with `-f shards=8` in place of `-f shards=4`, i.e.
`gh workflow run gate.yml --ref gate/f043-generalised-komega-lowre -f os=windows-latest -f shards=8`. Nothing else
changes: the checks, their limits, the base run 49646095945 and the rule of the run stand as registered above.

## Amendment 2 (2026-12-16, before the registered run): the place of the cited source

Written and committed before the registered run; no check, limit or rule above changes. `python scripts/process_report.py
--check` names "Wilcox (2006)" of the title and of D1 as a citation without a place. The place: every equation and constant
of the model is taken from the NASA TMR Wilcox page, sections "Wilcox (2006) k-omega Two-Equation Model" (equation images
eqns/img2 to img29) and "Low Reynolds Number Version of Wilcox (2006) k-omega" (lrn/img2 to img24), as listed under "What
was read". The book that page cites, Wilcox (2006), *Turbulence Modeling for CFD*, 3rd edition, was not read here, nor the
AIAA paper (doi:10.2514/1.36541).

## Addendum 1: results (2026-12-16)

Code at 354f8ec09 (model, registry entry, tests), the committed mutation at a64e7968e, the proposal at 91ee8249c and
amendment 2 at 05efbd0a9, the head of the registered run. The registered run is gate run 49814965293 (Windows, eight
shards as amendment 1 says), at 05efbd0a97793c2e96adf81d7208ddf462c076a3, conclusion failure: shards 2, 3, 5, 6 and 7
failed. Its test logs (the `times.tsv` of the eight `gate-*` artifacts) hold 6853 ok, 1917 ignored and 5 failed tests.
The base run 49646095945 at c7260ba40 holds 4 failed tests. The gate branch was deleted from origin after the run was
read.

| # | Limit | Measured (registered run; the same numbers locally) | Met |
| --- | --- | --- | --- |
| C1 | relative `<= 1e-12` | worst 5.8e-15 (`alpha*(1e15)`); `Re_inf` 10.017288448071971 exactly | met |
| C3 | relative `<= 1e-6` | 1.763e-7 from `Re_T = 100`, 2.858e-9 from `Re_T = 1` | met |
| C3n | `>= 0.5` | 0.9918 | met |
| C4 | relative `<= 1e-9` | 4.9e-15 | met |
| C5 | (a) order within 0.5 of 1; (b) `<= 1e-3`; (c) `<= 1e-9` | (a) 0.9989, 0.9995; (b) 2.672e-4; (c) at most 2.9e-15 | met |
| C6 | relative `<= 1e-12`, branch as named | worst 6.2e-16; branches as named (omega 7.41 against 0.29 at `G = 0.1`, 72.7 against 291 at `G = 100`) | met |
| C7 | exact | as registered | met |
| C8 | `baseline_hashes` passes or fails only as in the base | passes (3 ok, 1 ignored, as its file declares) | met |
| C9 | every new test ok; no failed test outside the base's | the six tests of `f043_wilcox_low_re` ok; **one failed test outside the base's**: `f300_transient_rans::t1_supports_transient_matches_the_case_tree_on_pimple` | **missed** |

The failed tests of the run are the base's four (`feature_registry_f1112` and `_f1113`
`z3c_solid_files_accepted_and_no_violation`, `rcfd_workspace` `u2_f1006_a_mesh_picture_is_drawn`,
`sa_beam_opt_ins_default_f672_bits` `b_m_the_record_of_main`) and f300 T1.

**Diagnosis of C9 (this work's miss).** The test log: "T1-0 k_omega_wilcox: the base text with its reference lines gave
["turbulence.plugin"]". T1 walks every registry key, and for a key it does not know it writes
`model = "plugin"`, `plugin = "<key>"`. Its `paths` validates the case and then builds `Simulation::new`, which calls
`create_model` with `omega0 = 0` for a plug-in (`rcfd-api/src/turb.rs` line 874). The factory refuses `omega0 <= 0` by
D4, and the case tree reports the refusal at `turbulence.plugin` (lines 908 to 917). D4's statement that T1 would treat the
new key as a plug-in and pass was wrong: the reading of `paths` before the registration stopped at the validation. The
cause is the registry entry together with that refusal; the model itself is not involved. Nothing was changed after the
run: no test was edited or ignored, and the run was not made again.

**Mutations** (scratch copies, release, against the registered tests): M1 caught by C1 and C3; M2 caught by C1; M3
caught by C3 (the committed patch `crates/rcfd-turb/tests/f043_wilcox_low_re.mutation.patch` applies to a64e7968e and
fails C3); M4 caught by C6; M5 caught by C6; **M6 not caught** by C4 or C5, which take `BETA_0` from the crate for their
closed forms, so the reference moves with the mutated constant. One run outside the registration, for diagnosis only:
M6 against C1 fails C1, whose `Re_inf` is a literal.

**Deviations.** (1) The lead's second message of 2026-12-16 withdrew the eight shards ("keep four shards for the pending
runs") and asked for an amendment before the run. It arrived after run 49814965293 had been dispatched with eight shards
under amendment 1 and the lead's first message, which said to leave a dispatched run as it is. The run was neither
cancelled nor made again, so the registered run has eight shards. (2) Before the first test run, one compile error
(`powi` of a `usize`) and, after it, one clippy lint (`neg_cmp_op_on_partial_ord` in the factory's check, rewritten with
the same meaning) were corrected. The six tests were run again on the committed code; no limit or check changed. (3) C6's
omega after the sweep (7.4 and 72.7) differs from the registration's rough figures (about 3 and 180); the branch margins
hold.

**What was not run locally:** the tests of `rcfd-api` and `docs_site` (the brief keeps local runs to the touched crate;
both ran in the gate). Locally: `cargo fmt -p rcfd-turb --check` clean, `cargo clippy -p rcfd-turb --all-targets -- -D
warnings` clean, `cargo test -p rcfd-turb --release --lib` 25 passed, the six new tests passed.

**Shared files changed:** `crates/rcfd-turb/src/model.rs` lines 894 to 898 (one registry entry, last); `crates/rcfd-turb/src/lib.rs` (one
`pub mod` and one `pub use`). New public items: module `rcfd_turb::komega_wilcox` (`KOmegaWilcox`, `WilcoxModel`, the
damping functions and constants). No golden, hash table or existing test is edited.

Size (agent), actual: partial; 1; 0; 2; 95000

**Decision by the registered rule: partial.** C9 missed in the registered run, and M6 was not caught by its registered
tests. F-043 stays partial.

## Open questions for the maintainer

1. **The registry entry fails f300 T1 (C9).** Options: (a) a follow-up under F-043 (rule 13) that takes the entry out of
   the built-in registry until the case tree has keys for the model, so the model stays reachable through the library
   and `register_model`; (b) the factory accepts `omega0 = 0` with a start value of its own, which needs a published
   source for that start value; (c) edit T1 to skip the key, which is an existing-test edit and needs your word.
   Recommendation: (a). Merged as it is, this branch adds a failing test to main.
2. **Case-tree keys** (question 1 of the registration). Recommendation unchanged: (a), the follow-up below, after
   question 1 is settled.
3. **M6.** A test that holds the published constants as literals (C1 already does this for `Re_inf`) would catch a wrong
   `beta_0`. Recommendation: fold it into the rule-13 follow-up of question 1.

## For the lead: roadmap entries

> Status of F-043: partial (unchanged).

> Note: ADR 1126, 2026-12-16, partial: the low-Re toggle is in the library as the Wilcox (2006) k-omega model (registry key k_omega_wilcox, option low_re = on for the Wilcox2006-LRN damping of the NASA TMR Wilcox page); in gate run 49814965293 C1 and C3 to C8 met (decay to the damping's fixed point Re_T 10.0173 within 1.8e-7, standard decay on its discrete closed form within 5e-15, first order 0.999, eddy viscosity and limiter within 1e-15, baseline_hashes passes); C9 missed: f300_transient_rans T1 fails because the factory refuses the omega0 = 0 the case tree gives a plug-in; 5 of 6 mutations caught, M6 (beta_0 0.075) not caught by C4 and C5.

> Gap: Flat plate misses White's 5% band, TMR theory curves and Karman-Schoenherr; y+ spread 3.03 to 3.45% vs 3%; wall-resolved BFS misses 6.16 to 6.36. NACA0012, generalised k-omega and EARSM not done. Low-Re toggle (k_omega_wilcox) in the library only: its registry entry fails f300_transient_rans T1 (ADR 1126 C9), no case-tree key, no wall-bounded check, M6 not caught.

> Follow-up: Wilcox k-omega and its low_re toggle in the case tree, checked on the Re_tau 395 channel; deps F-043; acceptance: Every limit not stated here is registered in the ADR before the run. turbulence.model = "k_omega_wilcox" with turbulence.low_re (default false) and turbulence.omega_initial is accepted by the case tree (an additive schema golden edit, reported with its diff); a case without them keeps its bytes; the wall-resolved Re_tau = 395 channel with low_re on and off is compared with the Moser-Kim-Mansour DNS (the U_c+ and U_b+ of the channel_sst test), limits handed to the registration.

The same entries are in `docs/roadmap/proposals/1126-F-043.json`.

## Registration 2 (rule 13): the model leaves the built-in registry, and the constants as literals

Status: **REGISTERED 2026-12-16, written before any code of this registration and before any run of its checks.** It is a
follow-up of the miss C9 (and of M6) of F-043 under this ADR, as rule 13 says, issued by the lead on 2026-12-16 with
decisions 1 and 3 of Addendum 1 taken at their recommendations (the maintainer's standing instruction of 2026-11-26).
Decision 2 (case-tree keys) stays proposed (F-1185 in the proposal file). Written by Claude Opus 5.5 (`claude-opus-5-5`).
Rules: `docs/process/agent-rules.md`, version 6. Base of the code comparison: 45ac5aadc (Addendum 1).

Size (agent): done; 0; 0; 0; 30000

**What was read (the tests that use the registry).** `git grep -n -e model_keys -e is_registered -e create_model -e
register_model -- crates apps` at 45ac5aadc, and each hit read where it takes a key:

| File | What it does with a key |
| --- | --- |
| `rcfd-api/tests/f300_transient_rans.rs` T1 (lines 278 to 330) | walks **every key** of `model_keys()`; for a key it does not know it writes `model = "plugin"`, `plugin = <key>` and runs `paths`, which validates and then builds `Simulation::new` (so the factory runs with `omega0 = 0`); the cause of C9 |
| `rcfd-api/tests/sgs_tree.rs` line 283 | `model_keys()`: asserts that `smagorinsky`, `wale` and `mixing_length` are among the keys; any other key is ignored |
| `rcfd-api/tests/f294_transient_keps_sa.rs`, `f300_transient_rans.rs`, `f302_seam_diffusivity.rs` (`registry_model`) | `create_model` of the fixed keys `k_epsilon` and `spalart_allmaras` |
| `rcfd-api/tests/gradient_equations_f291.rs` line 473 | `create_model` of a key fixed by its enum `K` |
| `rcfd-api/tests/sgs_tree.rs` line 106 | `create_model` of `smagorinsky` and `wale` |
| `rcfd-api/tests/mixing_length_tree.rs`, `turb_models.rs`, `wall_options.rs` | `register_model` of their own test keys (in their own test binaries) |
| `rcfd-turb/tests/f296_seam_diffusivity.rs` | `create_model` of the six keys of its constant `MODELS` |
| `rcfd-turb/tests/mixing_length.rs`, `rsm.rs`, `sgs_mesh.rs`, `sgs_taylor_green.rs`, `viscous_stress_full.rs` | `create_model` of fixed keys (`mixing_length`, `rsm`, `smagorinsky`, `wale`) |
| `rcfd-turb/tests/f043_wilcox_low_re.rs` C7 | this work's: `create_model("k_omega_wilcox")` and the registry with the new key last |
| `rcfd-api/src/turb.rs` lines 306 to 317, 908 | the case tree: `is_registered` of `turbulence.plugin`, `model_keys` in its message, `create_model` |

Nothing under `apps` uses the registry. Only T1 and `sgs_tree` walk `model_keys()`, and only T1 builds each key.

**Design.** (R1) The entry `k_omega_wilcox` is removed from the built-in registry in `model.rs` (lines 894 to 898 of
45ac5aadc), so the registry is again exactly that of the brief's commit cc9044dcd, and T1 sees the seven keys it saw
there. T1 is not edited. (R2) The model stays a library type: `KOmegaWilcox` and the adapter `WilcoxModel` (key
`k_omega_wilcox`, options and the `omega0 <= 0` refusal unchanged) stay public, and a caller may register it with
`register_model`. (R3) The test C7 asserted the registry with the new key last; that statement is no longer the design.
It stays recorded as it came out in Addendum 1, and the test `c7_registry_entry_and_options` stays in the file as an
ignored record (rule 2: "the old test stays as an ignored record") with the reason "superseded by ADR 1126 registration
2 (R1)"; it is not edited otherwise. This is stated here before the run; it is not done to make a run pass.

| # | Check (test in `crates/rcfd-turb/tests/f043_wilcox_low_re.rs`) | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- | --- |
| C7b | `c7b_registry_holds_the_base_entries_only`: `model_keys()` equals the seven keys and docs of cc9044dcd in their order; `is_registered("k_omega_wilcox")` is false and `create_model("k_omega_wilcox", ..)` is an error; then, in the same test, `register_model("k_omega_wilcox", ..)` of `WilcoxModel` and through it the statements of C7: key, `low_re` on/off accepted, `yes` and an unknown option refused, `omega0 = 0` refused | exact | rule 3; R1, R2 | exact | unchanged default output |
| C10 | `c10_published_constants_as_literals`: `SIGMA_K` 0.6, `SIGMA_W` 0.5, `BETA_STAR_0` 0.09, `GAMMA` 13/25, `C_LIM` 7/8, `BETA_0` 0.0708, `R_BETA` 8, `R_K` 6, `R_W` 2.61, `ALPHA_0` 1/9, `ALPHA_STAR_0` 0.0708/3, each equal to its literal; and `lrn_beta_star(0)` = 0.0236 | equal (`==`) for the constants; relative `<= 1e-12` for `lrn_beta_star(0)` | the TMR page, eqns/img17 to img23 and lrn/img18 to img24 (as listed under "What was read"); tolerances.md row "Same discrete problem by two routes" | exact; 1.5e-16 | code verification |
| C1, C3 to C6 | as registered above, unchanged | as above | as above | as above | as above |
| C8 | `baseline_hashes` passes | as above | rule 3 | passes | unchanged default output |
| C9b | the registered run below | its rule | the lead | met | unchanged default output |

**Mutations.** M6 (`BETA_0 = 0.075`) run again against C10: expected caught. M7: the registry entry put back (the
lines of 45ac5aadc): expected caught by C7b. The committed patch stays the one of M3 against C3.

**The registered run.** One full gate on the final head: `git push origin HEAD:refs/heads/gate/f043-generalised-komega-lowre`,
`gh workflow run gate.yml --ref gate/f043-generalised-komega-lowre -f os=windows-latest -f shards=4`, made once, waited
for in the background, the branch deleted from origin after it is read. Nothing is merged into the branch. Main now holds
the gate fix (bb5f0fecc, Windows run 49811001639 with no failed test), but this branch's base cc9044dcd does not, so the
**expected set of failed tests is exactly the four of base run 49646095945**:
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`. **Rule:** the run is met when every test of
`f043_wilcox_low_re` other than the ignored record C7 is in its logs as ok (C1, C3, C4, C5, C6, C7b, C10), `c7` is
ignored, and its set of failed tests holds no test outside those four. A failed test outside them is this work's miss
until shown otherwise; in particular `f300_transient_rans` T1 must not fail.

**Decision rule of registration 2.** Done for the registered part (the low-Re toggle) if every check of this registration
holds in this run with no amendment and M6 and M7 are caught; partial otherwise. F-043 stays partial (its acceptance,
generalised k-omega, EARSM and the case-tree keys are not this part's).

## Addendum 2: results of registration 2 (2026-12-16)

Registration 2 at a3d429bf7 (alone), its code at 8715e8bc9, the head of the registered run. The registered run is gate
run 49859003271 (windows-latest, four shards, as registration 2 says), at 8715e8bc982670bb2a07e125ee49c53039352939,
conclusion failure (shards 1 to 3 failed, shard 4 succeeded). Its `times.tsv` files (the four `gate-*` artifacts) hold
6855 ok, 1918 ignored and 4 failed tests. **The failed set is exactly the expected four** of base run 49646095945
(`feature_registry_f1112` and `_f1113` `z3c_solid_files_accepted_and_no_violation`, `rcfd_workspace`
`u2_f1006_a_mesh_picture_is_drawn`, `sa_beam_opt_ins_default_f672_bits` `b_m_the_record_of_main`). Nothing outside them
failed, and `f300_transient_rans` T1 is ok. The gate branch was deleted from origin after the run was read.

The run's log keeps no output of a passing test; the numbers below are those of the release runs of the same code on this
machine (`komega_wilcox.rs` is unchanged since 354f8ec09 apart from the clippy line of Addendum 1). In the run, each test
asserted its registered limit and is ok.

| # | Limit | Measured | In run 49859003271 | Met |
| --- | --- | --- | --- | --- |
| C1 | relative `<= 1e-12` | worst 5.8e-15 | ok | met |
| C3 | relative `<= 1e-6`; C3n `>= 0.5` | 1.763e-7, 2.858e-9; 0.9918 | ok | met |
| C4 | relative `<= 1e-9` | 4.9e-15 | ok | met |
| C5 | order within 0.5 of 1; `<= 1e-3`; `<= 1e-9` | 0.9989, 0.9995; 2.672e-4; 2.9e-15 | ok | met |
| C6 | relative `<= 1e-12`, branches as named | 6.2e-16, branches as named | ok | met |
| C7b | exact: registry as at cc9044dcd; the model by `register_model` | exact | ok | met |
| C10 | constants equal their literals; `beta*(0)` `<= 1e-12` | equal; 1.5e-16 | ok | met |
| C8 | `baseline_hashes` passes | 3 ok, 1 ignored (as its file declares) | ok | met |
| C9b | the seven tests ok, `c7` ignored, failed tests only the four | as stated | — | met |

`c7_registry_entry_and_options` is ignored in the run as the record that registration 2 (R3) stated before the run.

**Mutations of registration 2** (release, scratch copies, reverted): M6 (`BETA_0 = 0.075`) caught by C10 (`C10 beta_0:
0.075 (published 0.0708)`); M7 (the registry entry put back) caught by C7b. The committed patch (M3 against C3) still
applies to 8715e8bc9.

**Deviations.** None from registration 2. **Not run locally:** the `rcfd-api` tests and `docs_site` (both ran in the
gate). Locally: `cargo fmt -p rcfd-turb --check` clean, `cargo clippy -p rcfd-turb --all-targets -- -D warnings` clean,
`cargo test -p rcfd-turb --release --lib` 25 passed, the test file 7 passed and 1 ignored.

**Shared files at the head against the brief's commit:** `crates/rcfd-turb/src/model.rs` unchanged; `crates/rcfd-turb/src/lib.rs`
one `pub mod komega_wilcox;` and one `pub use komega_wilcox::KOmegaWilcox;`. New public items: the module
`rcfd_turb::komega_wilcox`.

Size (agent), actual of registration 2: done; 0; 0; 0; 40000

**Decision by the rule of registration 2: done for the registered part** (the low-Re toggle of the gap): every check
held in the registered run with no amendment of registration 2, and M6 and M7 were caught. Registration 1 stays partial
as Addendum 1 recorded. **F-043 stays partial**: its acceptance (flat plate, step, NACA0012, y+ stability), generalised
k-omega, EARSM and the case-tree keys are not this part's.

## Open questions for the maintainer

1. **Case-tree keys** (the earlier question 2, F-1185): `turbulence.model = "k_omega_wilcox"`, `turbulence.low_re` and
   `omega_initial` for it, an additive schema golden edit, with the model's registry entry put back once the case tree
   gives it an initial omega. Options: (a) issue F-1185; (b) keep the model in the library only. Recommendation: (a).

## For the lead: roadmap entries

> Status of F-043: partial (unchanged).

> Note: ADR 1126, 2026-12-16, partial: the low-Re toggle is a library model, KOmegaWilcox with low_re (Wilcox (2006) k-omega and the Wilcox2006-LRN damping of the NASA TMR Wilcox page), done for this part by registration 2 in gate run 49859003271: decay to the damping's fixed point Re_T 10.0173 within 1.8e-7, standard decay on its discrete closed form within 5e-15, first order 0.999, eddy viscosity and limiter within 1e-15, constants as literals, built-in registry as before (the first run's miss of f300 T1 remedied), failed tests only the base's four, all 7 mutations caught (M6 by C10).

> Gap: Flat plate misses White's 5% band, TMR theory curves and Karman-Schoenherr; y+ spread 3.03 to 3.45% vs 3%; wall-resolved BFS misses 6.16 to 6.36. NACA0012, generalised k-omega and EARSM not done. The low-Re toggle (KOmegaWilcox, low_re) is in the library only: no case-tree key and not in the built-in registry (F-1185), no wall-bounded check.

> Follow-up: Wilcox k-omega and its low_re toggle in the case tree, checked on the Re_tau 395 channel; deps F-043; acceptance: Every limit not stated here is registered in the ADR before the run. turbulence.model = "k_omega_wilcox" with turbulence.low_re (default false) and turbulence.omega_initial is accepted by the case tree (an additive schema golden edit, reported with its diff); a case without them keeps its bytes; the wall-resolved Re_tau = 395 channel with low_re on and off is compared with the Moser-Kim-Mansour DNS (the U_c+ and U_b+ of the channel_sst test), limits handed to the registration.

The same entries are in `docs/roadmap/proposals/1126-F-043.json`.
