# ADR 1202: F-054 registration: the one-step methane mechanism's complete-combustion temperature

Status: **REGISTERED 2026-12-16, written before any code of F-054 and before any run of its checks.** What was done
before this text: reading (below), the fetch of the data sets `gri-mech-30` (`validation-data/fetch.py`) and the two
F-054 sets (`validation-data/fetch_f054.py`) into the git-ignored `validation-data/data/`, the download of the base gate
run's logs, and the arithmetic of `S/prereg_arith.py` (finding 6). No code is written and no check of this registration
was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background subagent started by a controller of the lead. It answers
the brief `docs/adr/briefs/f054-one-step-methane-flame-temperature.md` ([the brief](briefs/f054-one-step-methane-flame-temperature.md),
part 2 of [ADR 1200](1200-f054-f129-combustion-scoping-record.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f054-one-step-methane-flame-temperature`, base 9f172cf21
(`9f172cf21da7757e3d3099291623004d9b0a539b`, part 1's head, [ADR 1201](1201-f054-f129-record-published-flame-references.md));
the brief's commit is e00384be4. Scratch folder `E:/projects/cfd/w49i-work/f054-one-step-methane-flame-temperature-scratch`
(named S below).

Size (agent): partial; 0; 1; 1; 150000

## The item

F-054, acceptance (read from `docs/roadmap.json` by a script), unchanged: "Methane one-step jet flame temperature within
published band". Status partial. As ADR 1200 records, the jet clause cannot run on main (species and heat release live
only in the constant-density solver). This part registers what can proceed: the published one-step methane mechanism read
by the CHEMKIN reader, and its adiabatic complete-combustion temperature against the same NASA-7 polynomials, against
the NIST-JANAF tables and against the published value of ADR 1201. **F-054 stays partial whatever the outcome.**

Two binding additions of the lead (2026-12-16), relayed by the controller, are followed here: (1) the one-step rate is
from a secondary source and the unit of A is unresolved, so no registered check depends on A's value or unit; (2) the
published value's air contains argon, so this work states its air and compares like with like; complete combustion and
equilibrium are different quantities, and a one-step mechanism gives the complete-combustion one. The lead's answer to
ADR 1200 question 3, also relayed: no data file is committed; what is read from fetched data is read at run time and the
test skips when the file is absent.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1200, ADR 1201 and the brief, each in full, before any other work. Then: the
entry of F-054 in `docs/roadmap.json` (by a script); `crates/rcfd-reactor/src/mech.rs` lines 1 to 60, 120 to 460, 500
to 530 and 700 to 950 (the reader, the units, `rates_of_progress`, `convert_a`, `parse_reaction`, `parse_aux`);
`reactors.rs` lines 1 to 330 (`Energy`, `BatchKind`, `Tol`, `batch_rhs`, `run_batch`); `json.rs` lines 1 to 90 and 200 to
260; `toy.rs` lines 1 to 80; the head of `ode.rs`; `crates/rcfd-reactor/tests/combustion.rs` lines 1 to 120 and its
data-gated tests; `crates/rcfd-reactor/tests/reactor.rs` lines 170 to 400 (R5, R7); `docs/process/tolerances.md`;
`.github/workflows/gate.yml`; the parts of `scripts/process_report.py` that lint a registration; the registration of ADR
1149 for its form; `docs/reactor-and-acoustics.md` lines 36 to 42. Of the data: the GRI-Mech 3.0 `berkeley-thermo30.dat`
records of CH4, O2, CO2, H2O, N2 and AR (lines 10, 26, 58, 66, 194 and 198 begin them), and the five NIST-JANAF `.txt`
tables (S7 of ADR 1201), rows 298.15 K and 2000 to 2400 K. Bytes read: about 150 000.

Sources used, all as read and located by ADR 1201: the mechanism from Zhu, Liu and Sirignano, arXiv:2307.04286, p. 5,
Eq. 17 and 18 (S9 of ADR 1201), **a secondary source**: it cites Westbrook and Dryer (1984) for the numbers; that paper and the 1981 paper of the same
authors were not read (ADR 1201, "Sources that could not be read"). The published
temperatures from Marzouk (2023), Table III p. 11441 and Table VII p. 11442, with the mixture of Eq. 5 p. 11439 (S8 of
ADR 1201). The NIST-JANAF tables C-067, O-029, N-023, C-095 and H-064 (S7), read at run time.

## Findings before any code

1. **The reader rejects forward orders.** `parse_aux` returns "auxiliary keyword FORD is not supported" (`mech.rs` lines
   927 to 930), and every reaction's forward rate uses the stoichiometric coefficients as orders (`rates_of_progress`,
   lines 424 to 438). The published orders (-0.3 for CH4, 1.3 for O2) cannot be read without a library change. The brief
   allows one if it is opt-in and every existing result stays bit-identical (D1 to D3 below). `docs/reactor-and-acoustics.md`
   line 39 says `FORD` is rejected; it is updated with the change.
2. **The gate fetches no data.** `.github/workflows/gate.yml` has no fetch step and `validation-data/data/` is ignored
   (`validation-data/.gitignore` line 1), so every test that needs GRI-Mech 3.0 or NIST-JANAF skips in the gate, as the
   existing data-gated tests do (`combustion.rs` line 395, `reactor.rs` line 287). The rows that need data are therefore
   measured in the one local run of the new test file (the brief, step 3, allows it), and the gate shows them as skipped.
   The rows that need no data (A1 to A4, B0, E0) run in both. This is open question 1.
3. **No ignition from 298.15 K.** With E = 202.506 kJ/mol, `k = A exp(-E/(R T))` is 4.3e-27 s^-1 at 298.15 K (A =
   1.3e9 s^-1, finding 6): a reactor started from the cold reactants does not react in any run time. First principles:
   in an adiabatic closed system at constant pressure the specific enthalpy is constant, and the complete-combustion end
   state depends only on the element composition, the pressure and that enthalpy. So the reactor starts from the
   stoichiometric mixture half burnt (progress 0.5: per mole of carbon, CH4 0.5, O2 1, CO2 0.5, H2O 1, with the inerts
   below) at the temperature T0 at which its specific enthalpy equals that of the cold reactants at 298.15 K (T0 by Newton
   in the test). Its end state is the complete-combustion state of the reactants at 298.15 K, 1 atm.
4. **A, its unit and the run time.** S9 prints A = 1.3e9 with the unit s^-1. Arithmetic here (not a source reading):
   with orders summing to -0.3 + 1.3 = 1.0, `q = A [CH4]^-0.3 [O2]^1.3` has the unit of A times a concentration, so A is in
   s^-1 whatever the concentration unit, and the cm-mol-s to SI factor `(1e-6)^(sum of orders - 1)` is 1. ADR 1201 left the
   unit unresolved; the primary was not read, so this stays arithmetic, not a resolution. **No registered check depends on
   A's value or unit**: the end temperature, the element balance and the sum of mass fractions are independent of A once
   the reaction is complete. A sets only how long the reactor must run. The run time is 1 s, against a chemical time of
   about 1/78 s at T0 and 1.1e-5 s at the end temperature with A as read (finding 6); completion is a guard of the run
   (`|Y_CH4|` and `|Y_O2|` at most 1e-10 at the end), asserted before the checks and not a check of the rate. A2 checks the
   code's rate formula against itself, for whatever A the text holds; it makes no claim about A.
5. **The air.** Marzouk (2023) computes its GRI-Mech 3.0 complete-combustion value, 2330.55 K (Table III, p. 11441), for
   CH4 + 2 O2 + 7.42857 N2 + 0.09524 Ar (Eq. 5, p. 11439), air of N2/O2/Ar 78/21/1 % by mole (p. 11439); the CEARUN value
   2326.35 K (Table III) is for CEARUN's air of four species (N2 78.0840, O2 20.9476, Ar 0.9365, CO2 0.0319 % by mole, p.
   11438) and CEA's thermo. **This work's balance uses the air of Eq. 5**, written as N2/O2 = 78/21 and Ar/O2 = 1/21
   (per mole CH4: O2 2, N2 156/21 = 7.428571..., Ar 2/21 = 0.095238...), with the GRI-Mech 3.0 thermo of AR. It is like
   with like for 2330.55 K (the same thermo, the same mixture), and only near-like for 2326.35 K (other air, other
   thermo), which is recorded, not checked. The equilibrium values (2224.25 K and 2156.25 K, Table VII, p. 11442) are a
   different quantity and are not compared: a one-step irreversible mechanism goes to complete combustion. N2 is inert:
   it is not written in the reaction (it appears on both sides of S9's Eq. 17).
6. **Arithmetic before the registration** (`python -I S/prereg_arith.py validation-data/data`, its own NASA-7
   evaluation, R = 8.31446261815324 J/(mol K), Newton): complete combustion of the Eq. 5 mixture at 298.15 K, GRI-Mech 3.0
   polynomials, 2330.5720 K (published 2330.55 K: 0.022 K, of the size of Marzouk's change of N2's low-range a6, ADR 1201
   "Thermodynamic data"); the same with 3.76 N2 per O2 and no argon 2325.5981 K (the argon term is about 5 K, so the air
   matters at the level of the band); NIST-JANAF (column 6 at 298.15 K, column 5 interpolated linearly between rows, Ar by
   `5/2 R (T - 298.15)`), 2332.1545 K; half-burnt start T0 = 1389.2230 K; `k` = 31.6 s^-1 at T0 and 3.76e4 s^-1 at
   2330.6 K. R cancels from the balance (every enthalpy is R times a polynomial).

## Design

**D1. Forward orders in the reader (`mech.rs`).** `Reaction` gains `pub orders: Vec<(usize, f64)>`, the forward
reaction orders; empty means the stoichiometric coefficients, which is every mechanism the reader accepted before (it
rejected `FORD`). The auxiliary line `FORD /<species> <order>/` after an elementary irreversible reaction sets that
species' forward order; the first `FORD` of a reaction fills `orders` from its reactants, so a reactant not named keeps
its coefficient; a species not among the reactants may be named. A is converted from cm-mol-s to SI with the sum of the
forward orders, by dimensional analysis (`q` in mol cm^-3 s^-1 equals A times the product of concentrations in mol cm^-3
to their orders): `A_SI = A (1e-6)^(sum of orders - 1)`; `parse_aux` rescales `arr[0]` by `(1e-6)^(new sum - old sum)`
when the orders change. `FORD` on a reversible, three-body or falloff reaction is an error (a forward order with a reverse
rate from the equilibrium constant would not satisfy detailed balance; first principles), as is an unknown species or an
entry that is not one name and one number.

**D2. The rate (`rates_of_progress`).** When `orders` is empty the forward product is computed by the code that is there
now, unchanged. Otherwise it is the product of `c_k^order` over `orders`, and 0 if any of those `c_k` is at most 0 (no
reaction without one of its reactants; it also keeps `0^-0.3` out of the rate).

**D3. JSON (`json.rs`).** `to_json` writes `"orders": [[index, order]]` only for a reaction with orders, so the JSON of
every existing mechanism keeps its bytes; `from_json` reads the key when present. The JSON stays a lossless image of the
mechanism.

**D4. The tests**, `crates/rcfd-reactor/tests/f054_one_step_methane.rs` (header names ADR 1202 and F-054). The mechanism
text, in the test:

```
ELEMENTS C H O N AR END
SPECIES CH4 O2 CO2 H2O N2 AR END
REACTIONS KJOULES/MOLE
CH4 + 2O2 => CO2 + 2H2O  1.3E9 0.0 202.506
FORD /CH4 -0.3/
FORD /O2 1.3/
END
```

with the parameters as ADR 1201 records them (S9, p. 5): A = 1.3e9 (SI factor 1 by D1, so 1.3e9 in SI), b = 0, E =
202.506 kJ/mol (Ta = 202506 / R K), orders -0.3 and 1.3. Thermo: for A1 to A4 and B0 a constant-`cp` toy thermo
(`toy::thermo_text`, no data); for B1 onward the GRI-Mech 3.0 `berkeley-thermo30.dat`, read at run time from
`validation-data/data/gri-mech-30` (skips when absent). The reactor (B1 onward): `run_batch`, `ConstantPressure`,
`Adiabatic`, p = 101325 Pa, from the half-burnt state at T0 (finding 3), to 1 s, `Tol { rtol: 1e-10, atol_t: 1e-8, atol_y:
1e-14 }` (the tolerances of R5, `reactor.rs` line 201), `Stop::EndTime`. The independent temperature: Newton on
`sum_products n_k h_k(T) = sum_reactants n_k h_k(298.15)` with `h_k` evaluated in the test from each species' stored
NASA-7 coefficients (`low`, `high`, `t_mid`), not by the library's `h_rt`, to `|dT| < 1e-10 K`. NIST-JANAF: from the
`.txt` tables under `validation-data/data/f054-nist-janaf-ch4-air-products` at run time (skips when absent): column 6 at
298.15 K for the enthalpies of formation, column 5 interpolated linearly between rows, Ar by `5/2 R (T - 298.15)`
(monatomic ideal gas; no Ar table was fetched), the temperature by bisection to 1e-9 K.

B0 (data-free): the same mechanism text with the toy thermo `cp/R` = 4.0 (CH4), 3.5 (O2), 5.0 (CO2), 4.0 (H2O), 3.5 (N2),
2.5 (AR), enthalpy offsets `h0` = -48000 K (CO2), -29000 K (H2O), 0 for the rest (`h = R (a1 T + h0)`), reactants of the
Eq. 5 mixture at 1500 K, 1 atm, run to 1 s; closed form `T_end = (sum_r n a1 T0 + sum_r n h0 - sum_p n h0) / sum_p n a1`
(complete combustion, constant `cp`) = 4125.0 K (156/21 and 2/21 exact). These toy numbers are no data of a published mechanism.

**Defaults.** No mechanism read before this work has `FORD` (it was an error), so its `orders` is empty, its rate runs
the unchanged lines and its JSON has the same keys: every existing result is bit-identical. `mech.rs` is reached by the
case chemistry of `rcfd-api`, so `cargo test -p rcfd-api --release --test baseline_hashes` is run once (BH). No golden,
hash table, existing test or `baseline_hashes.rs` is edited.

## Checks (rule 14)

Test file `crates/rcfd-reactor/tests/f054_one_step_methane.rs`, command `cargo test -p rcfd-reactor --release --test
f054_one_step_methane`. Rows B1, E1, E2, C1 and D1 are measured in one test, `bcde_gri_one_step_complete_combustion`,
which prints every number before any assertion; C1 needs the JANAF files as well.

| Id | Check | Test | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | the mechanism text is read: species CH4 O2 CO2 H2O N2 AR in that order; one reaction, irreversible, elementary; reactants (CH4, 1), (O2, 2), products (CO2, 1), (H2O, 2); `orders` (CH4, -0.3), (O2, 1.3); `arr[0]` = 1.3e9 (factor 1 by D1); `arr[1]` = 0; `arr[2]` = 202506 / R; element imbalance 0 | `a1_reader_reads_the_one_step_mechanism` | exact, except `arr[2]` relative `<= 1e-12` | brief task 1(a); tolerance table, "same discrete problem by two routes", `1e-12` where only rounding separates | exact; 2e-16 | 5000 | code verification |
| A2 | forward rate with orders: at T = 1500 K, `c` = 2 (CH4), 3 (O2), 1 (others) mol/m^3, `q` = `arr[0] exp(-arr[2]/T) 2^-0.3 3^1.3`; `q` = 0 exactly at `c_CH4` = 0, at `c_CH4` = -1e-12 and at `c_O2` = 0 | `a2_forward_orders_in_the_rate` | relative `<= 1e-12`; 0 exactly | D2; tolerance table, `1e-12` where only rounding separates | 4e-16 | 2500 | code verification |
| A3a | JSON round trip of the mechanism: `from_json(&to_json(&m))` equals `m`, `orders` included | `a3_json_keeps_the_orders` | equal | D3; `json.rs` line 1 ("a lossless image") | equal | exact | code verification |
| A3b | the JSON of the same text without the `FORD` lines has no key `orders` | `a3_json_keeps_the_orders` | no key | rule 3 | no key | exact | unchanged default output |
| A4 | negative controls of the reader: the text without its `FORD` lines gives empty `orders` and `arr[0]` = 1.3e9 x 1e-12 (stoichiometric order 3); `FORD /XX 1.0/` (unknown species), `FORD` after `CH4 + 2O2 <=> CO2 + 2H2O` (reversible) and `FORD /CH4/` (no number) are errors | `a4_reader_negative_controls` | as stated; `arr[0]` relative `<= 1e-12` | D1; tolerance table, `1e-12` where only rounding separates | as stated | exact | code verification |
| B0 | toy constant-`cp` one-step reactor (data-free): `T_end` against the closed form 4125.0 K | `b0_toy_complete_combustion_closed_form` | relative `<= 1e-6` | tolerance table, "agreement with a closed form", `1e-6` (the start of its range) | 1e-10 | 1e4 | code verification |
| E0 | the same run: largest relative drift of each element over the trajectory; largest `abs(sum Y - 1)` | `b0_toy_complete_combustion_closed_form` | `<= 1e-12` each | tolerance table, `1e-12` where only rounding separates; R5 of ADR 0013 (`reactor.rs` lines 225 to 226) | 1e-15 | 1000 | code verification |
| B1 | brief 1(b): the GRI-thermo reactor from the half-burnt state ends at the complete-combustion temperature the test computes from the same NASA-7 polynomials (estimate 2330.572 K, finding 6) | `bcde_gri_one_step_complete_combustion` | relative `<= 1e-6` | tolerance table, "agreement with a closed form", `1e-6` | 1e-9 | 1000 | code verification |
| E1 | brief 1(e): the same run, largest relative drift of each element (C, H, O, N, AR) over the trajectory | `bcde_gri_one_step_complete_combustion` | `<= 1e-12` | as E0 | 2e-15 (R7, ROADMAP note of F-112) | 500 | code verification |
| E2 | brief 1(e): the same run, largest `abs(sum Y - 1)` over the trajectory | `bcde_gri_one_step_complete_combustion` | `<= 1e-12` | as E0 | 1e-15 | 1000 | code verification |
| C1 | brief 1(c): `abs(T_end - T_JANAF)`, T_JANAF the complete-combustion temperature of the same mixture from NIST-JANAF (estimate 2332.15 K) | `bcde_gri_one_step_complete_combustion` | `<= 4.20 K` | Marzouk (2023), Table III p. 11441: 4.20 K is the spread of the two published complete-combustion values computed with two thermo data sets (CEARUN and GRI-Mech 3.0) | 1.58 K | 2.66 | solution verification (against a temperature computed from the NIST-JANAF tables) |
| D1 | brief 1(d): `abs(T_end - 2330.55 K)`, the published complete-combustion value with the GRI-Mech 3.0 thermo and the same air (finding 5) | `bcde_gri_one_step_complete_combustion` | `<= 4.20 K` | Marzouk (2023), Table III p. 11441, for both the value and the limit (as C1) | 0.022 K | 190 | solution verification (against a published computed value; not validation: no measurement) |
| N1 | negative control of D1: the Newton temperature of the same balance with 3.76 N2 per O2 and no argon (finding 6: 2325.60 K) lies outside D1's limit | `bcde_gri_one_step_complete_combustion` | `abs(T - 2330.55 K) > 4.20 K` | D1's limit | 4.95 K | 1.18 | code verification |
| BH | `cargo test -p rcfd-api --release --test baseline_hashes` once, locally, after the code commit | (existing) | passes | rule 3; the brief, task 2 | passes | exact | unchanged default output |
| G | the registered run: one full gate on GitHub (below); every test this work added is in its test log as ok, and its failed set holds no test that is not failed in the base run 49802544622 | the whole gate | as stated | the brief, task 4 | holds | exact | unchanged default output |
| L | `cargo fmt -p rcfd-reactor --check`; `cargo clippy -p rcfd-reactor --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check`; `python scripts/process_report.py --check` | - | exit 0 each; for the process report, a generated file that is only not current is named and left (rule 7) | rules 7, 9 | as stated | exact | code verification |

Also printed and recorded, not checked: `T_end - 2326.35 K` (CEARUN, not like with like, finding 5), T0, the number of
steps, and the JANAF interpolation rows used.

No row is of kind validation: the jet clause, the only clause that compares with a measured case, is not run.
Not run locally (the brief, step 3): the `--lib` tests of `rcfd-reactor` and the existing test files that exercise
`mech.rs` and `json.rs` (`reactor.rs`, `combustion.rs`, `slices.rs`, `cell.rs`, `accel.rs`) and `docs_site`; the gate runs
them (G).

### The registered run

Each run once, release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under S, one at a time, after a check of the free commit
memory (at least 12 GB):

1. On the code commit, with the data fetched: the new test file once (A1 to A4, B0, E0, B1, E1, E2, C1, D1, N1). The
   whole file is expected under 2 minutes after the build; the GRI test about a second.
2. BH once.
3. The mutations (below), each once against its one test.
4. fmt and clippy (L).
5. The results commit (addendum 1, the mutation patch, the proposal); `roadmap_proposals.py check`, `process_report.py
   --check` (L).
6. **The gate (G)**, once, on that head: `git push origin HEAD:refs/heads/gate/f054-one-step-methane-flame-temperature`,
   `gh workflow run gate.yml --ref gate/f054-one-step-methane-flame-temperature -f os=windows-latest -f shards=4`. The
   base for its failed set is run 49802544622 at c7260ba40, whose four shards failed with these five tests (read from its
   `times.tsv` artifacts, outcome FAILED): `write_new_f998` `n3_negative_control_a_shared_plain_write_is_read_partially`;
   `sa_beam_opt_ins_default_f672_bits` `b_m_the_record_of_main`; `feature_registry_f1112`
   `z3c_solid_files_accepted_and_no_violation`; `feature_registry_f1113` `z3c_solid_files_accepted_and_no_violation`;
   `rcfd_workspace` `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`. In the gate the data are absent, so
   `bcde_gri_one_step_complete_combustion` runs as a skip (its log line "skipped: GRI-Mech data not fetched"); it counts
   as ok for G, and its rows are those of step 1.
7. After the run is read: `git push origin --delete gate/f054-one-step-methane-flame-temperature`, addendum 2 with the
   run's result, committed. That commit changes only this ADR and the proposal, after the run.

### Negative controls and mutations (rule 16)

Negative controls: A4, N1, A2's zeros, A3b. Mutations, each applied by a scratch script with a guard that the replaced
text occurs once, in a `git archive` copy of the code commit in S, each run once against its one test (release, its own
target folder in S):

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | the rate ignores `orders` (the forward product over the reactants, as before) | A2 `a2_forward_orders_in_the_rate` |
| M2 | `FORD` does not rescale `arr[0]` (A stays converted with the stoichiometric order 3) | A1 `a1_reader_reads_the_one_step_mechanism` |
| M3 | the zero guard of D2 removed (a concentration at or below 0 enters the power) | A2 |
| M4 | `batch_rhs` uses `cv_mass` for the constant-pressure heat capacity | B0 `b0_toy_complete_combustion_closed_form` |
| M5 | `to_json` writes no `orders` | A3 `a3_json_keeps_the_orders` |
| M6 | `FORD` is accepted on a reversible reaction | A4 `a4_reader_negative_controls` |

M1 is committed as `crates/rcfd-reactor/tests/f054_one_step_methane.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-reactor --test f054_one_step_methane a2_forward_orders_in_the_rate`.
Its test needs no data, so it fails wherever the patch is applied.

## Decision rule

The registered part is **met** if A1 to A4, B0, E0, B1, E1, E2, C1, D1 and N1 hold in their registered run (step 1)
with no amendment, A1 to A4, B0 and E0 hold again in the gate, BH and G hold, L passes, and each of M1 to M6 is caught.
Otherwise it is **not met**, with each miss recorded as a `*_known_miss` with its number and diagnosed (rule 2). **F-054
stays partial whatever the outcome**: its acceptance is a jet flame temperature, and no jet is run (ADR 1200).

## What this registration does not cover

The jet clause (ADR 1200, F-1209 to F-1211 there). Any check of the one-step rate's value, its ignition time or a flame
speed: they need A, whose primary source was not read. Equilibrium temperatures. Lean or rich mixtures: ADR 1201 records
no published number for them. The library's HP equilibrium. `FORD` on reversible, three-body or falloff reactions, and
`RORD`. The `--lib` tests and the existing test files of `rcfd-reactor` locally (the gate runs them).

## Open questions for the maintainer

1. **Data-gated checks never run in the gate.** The full gate fetches no `validation-data` (finding 2), so B1 to D1 and
   every existing GRI-Mech test (`combustion.rs` B7, P3; `reactor.rs` R3) pass there as skips and are measured only where
   an agent fetched the data. Options: (a) a fetch step in `gate.yml` before the tests (`python validation-data/fetch.py
   fetch gri-mech-30` and `python validation-data/fetch_f054.py`), a change of the lead's workflow; (b) keep the data-gated
   checks local and record their numbers in the ADRs, as now; (c) commit the GRI-Mech thermo records of the six species as
   test data (against the lead's answer to ADR 1200 question 3). Recommended: (a), since the fetch is small (about 8 MB
   with the TNF archive; a few hundred kB for GRI-Mech and JANAF) and a skip that looks like a pass hides a regression.

## Addendum 1: results (2026-12-16)

Commits: a12a7359d (this registration, alone), cbed8ba83 (code: `mech.rs`, `json.rs`, the test file,
`docs/reactor-and-acoustics.md` lines 39 to 40). No amendment. Shared files changed: `crates/rcfd-reactor/src/mech.rs`
(the field `orders` at lines 207 to 208; `rates_of_progress` lines 440 to 452; `build` lines 736 to 756; `parse_reaction`
lines 782 and 873 to 893; `parse_aux`'s `FORD` arm lines 952 to 971) and `crates/rcfd-reactor/src/json.rs` (lines 8 to
9, 58, 76 to 81, 261 to 264).

**Step 1, the registered run of the new test file** (cbed8ba83, release, once; log `S/run1.log`; 6 passed, 0.07 s):

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | exact; `arr[2]` relative `<= 1e-12` | all as stated; `arr` = [1.3e9, 0, 24355.873530282282]; `arr[2]` relative 0 | met |
| A2 | relative `<= 1e-12`; zeros exact | `q` = 3.909708099449393e2, formula the same, relative 0; `q` = 0, 0, 0 | met |
| A3a | equal | equal, orders [(0, -0.3), (1, 1.3)] | met |
| A3b | no key | no key | met |
| A4 | as stated | orders empty, `arr[0]` 1.3e-3 (relative 0); the three texts are errors ("unknown species 'XX' in FORD", "FORD is supported for elementary irreversible reactions only", "FORD needs a species and one number") | met |
| B0 | relative `<= 1e-6` | `T_end` 4125.000000001 K against 4125.0 K, relative 2.538e-13 (1559 steps) | met |
| E0 | `<= 1e-12` each | element drift 3.630e-15, sum Y 9.992e-16 | met |
| B1 | relative `<= 1e-6` | T0 1389.223013 K; `T_end` 2330.572028 K, Newton 2330.572028 K, relative 3.389e-13 (1066 steps) | met |
| E1 | `<= 1e-12` | 1.556e-15 | met |
| E2 | `<= 1e-12` | 3.331e-16 | met |
| C1 | `<= 4.20 K` | T_JANAF 2332.1545 K (rows 2300 and 2400 K), difference 1.5824 K | met |
| D1 | `<= 4.20 K` | `abs(2330.5720 - 2330.55)` = 0.0220 K | met |
| N1 | `> 4.20 K` | 3.76 N2 air: 2325.5981 K, 4.9519 K from 2330.55 K | met |

Recorded, not checked: `T_end - 2326.35 K` (CEARUN, other air and thermo) = 4.2220 K. The completion guard held in both
reactor runs.

**Step 2, BH** (`cargo test -p rcfd-api --release --test baseline_hashes`, once, log `S/bh.log`): 3 passed, 1 ignored
(`rotating_channel_matches_pre_adr0005_hash`, ignored before this work), exit 0. Met.

**Step 3, mutations** (`S/mutate.py` on a `git archive` copy of cbed8ba83, each once, log `S/mutations.log`): M1 caught
by A2 (`a2_forward_orders_in_the_rate`, line 184); M2 caught by A1 (line 156); M3 caught by A2 (line 185); M4 caught by
B0 (line 237); M5 caught by A3 (line 199); M6 caught by A4 (line 217). 6 of 6. M1 is committed as
`crates/rcfd-reactor/tests/f054_one_step_methane.mutation.patch` (`git apply --check` passes at cbed8ba83).

**Step 4, L**: `cargo fmt -p rcfd-reactor --check` exit 0; `cargo clippy -p rcfd-reactor --all-targets -- -D warnings`
exit 0. The proposal check and the process report: below the commit of this addendum, in the conversation's report and
in addendum 2.

**Deviations.** Before the code commit clippy was run once on the uncommitted test file and named one lint
(`type_complexity` of the toy entry type), fixed by a type alias before the commit; no test had been run. Not run
locally (as registered): the `--lib` tests and the existing test files of `rcfd-reactor`, `docs_site`; the gate (G) runs
them. G is addendum 2.

Size (actual): partial; 0; 1; 1; 155000.

**Decision by the registered rule, so far**: every row of step 1, BH, L (fmt, clippy) and the six mutations are met;
the part's verdict waits for G (addendum 2). F-054 stays partial: no jet is run.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1202, 2026-12-16, partial: the CHEMKIN reader takes FORD forward orders (opt-in, defaults bit-identical) and the secondary-source one-step methane mechanism (orders -0.3/1.3, E 202.506 kJ/mol) ends a constant-pressure adiabatic batch reactor at 2330.572 K, the NASA-7 Newton value to 3.4e-13, 0.022 K from the published GRI-Mech complete-combustion 2330.55 K (Marzouk 2023 Table III, same argon air) and 1.58 K from NIST-JANAF; the jet clause is not run.

> Gap: The acceptance (a methane one-step jet flame temperature within a published band) is not attempted: species and heat release live only in the constant-density solver (no variable-density RANS with species, ADR 1200 F-1209 to F-1211). Done in 0D only (ADR 1202): the one-step mechanism, from a secondary source with A's unit unresolved, gives the published complete-combustion temperature. No thickened-flame model, first-order splitting, no tabulation.

## Addendum 2: the gate run (2026-12-16)

Run 49899962574 of `gate.yml` at a23464d49 (`a23464d497e6dd3597a6063f5bd5158f77f6f49d`), windows-latest, 4 shards,
made once; conclusion success, every shard and `complete` success. Tests per shard (passed, failed, ignored): 1736, 0,
1936; 1738, 0, 0; 1742, 0, 0; 1742, 0, 0. Failed set: empty (the base run 49802544622 had the five failures named in
step 6). The six tests of `f054_one_step_methane` are ok in shard `times.tsv`: `a1_` 0.01 s, `a2_` 0.01 s, `a3_` 0.01 s,
`a4_` 0.01 s, `b0_` 0.02 s, `bcde_` 0.01 s. The last ran as a skip: the gate fetches no data (finding 2). So it measures
nothing there, and its rows are those of step 1. **G: met.** A1 to A4, B0 and E0 hold again in the gate. The branch
`gate/f054-one-step-methane-flame-temperature` was deleted from origin after the run was read.

Disclosure: `validation-data/fetch_f054.py` was run by this agent before any code, into the git-ignored
`validation-data/data/` of its own worktree, for C1's JANAF tables. The lead's later note says that script is not to be
run for this work. Nothing it fetched is committed.

**Decision by the registered rule: the registered part is met.** Every check of step 1 held with no amendment, A1 to
A4, B0 and E0 held in the gate, BH, G and L passed, and M1 to M6 were caught. **F-054 stays partial**: no jet is run.
The roadmap entries of addendum 1 stand.
