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
