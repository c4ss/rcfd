# ADR 1419: F-1345 registration: a set-up warning for one uniform pressure across the outlet of a rotor with swirl

Status: **REGISTERED 2026-12-23, written before any code of F-1345 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1345-outlet-pressure-warning.md` ([the brief](briefs/f1345-outlet-pressure-warning.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1345-outlet-pressure-warning`, base f199e2d08 (B). Scratch folder `E:/projects/cfd/w49i-work/f1345-scratch`.

Size (agent): done; 0; 0; 0; 150000

## Why

Behind a rotor the flow swirls, and its pressure must grow with the radius. An outlet with one pressure over all radii does not allow that. Two 120 mm fans show what it does:

- `ComputerFan::rom_reference()`: the run never settles; with `radial_equilibrium_outlet` it does ([ADR 1402](1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md)).
- `ComputerFan::default()`: the run settles in both cases, but the static rise is 7.73 Pa in place of 4.08 Pa (ADR 1412, branch `f1338-fan-radial-outlet`, run `default/M`). That is more than the 2.08 Pa from which a change matters there.

The brief names ADR 1407 for the first effect. ADR 1407 is about design tools; the measurement is in ADR 1402, and that number is used.

## The rule RP106

It joins the family of RP101 to RP105, a finding of `validate_case` with severity warning. Its data lie in a rule file of their own, `crates/rcfd-api/rules/rotor_outlet_rules.json`, because the existing unit test `u1` pins the list of `rotor_rules.json` to five rules. `rcfd check` and `rcfd run` do not show this family today, and that stays so.

It fires for a patch when **all** of these hold:

1. The case has a rotor with a rate other than 0: a source `rotating_frame` or `mrf`, or `mesh.sliding`. A rotor whose rate comes from a `motion` is skipped, as RP102 and RP103 skip it.
2. The patch holds one static pressure: `velocity = "zero_gradient"` with `pressure = "fixed"` and no `bc_kind`, or `bc_kind` one of `pressure_outlet` (with `pressure_average = "none"`), `opening`, `target_mass_flow_outlet`.
3. The patch is an annulus about the axis of the rotor: at least 99 % of its area faces along the axis; its inner radius is above 1 % of the outer; and its area is 0.75 to 1.05 of that of the ring, or of the sector for a rotationally periodic mesh. (0.75 lets a ring of few flat cells pass; a square with a hole has 0.64 at most.)
4. **Swirl can matter there.** Air that turns as fast as the rotor, the most that a fan can give it, needs a pressure difference of `rho w^2 (r2^2 - r1^2) / 2` across the ring. If that is below 3 % of the dynamic pressure `rho U^2 / 2` of the mean flow through the patch, the rule is silent. `U` comes from the patches with `velocity = "fixed"` and a constant velocity. If it cannot be formed so, the rule does not use this condition. Source of 3 %: the share from which a change matters in ADR 1412.
5. The advice can be followed: with `radial_equilibrium_outlet` written on the patch, the settings give no error on that patch that they did not give before. So it is silent for compressible, variable-density and `coupled` runs, which refuse this outlet.

**Text.** Path `boundaries.<patch>.pressure` or `.bc_kind`. Message: the patch, the rotor, that the static pressure rise **may** be wrong and the run **may** not settle, and the two measured effects with their ADRs. Suggestion: the keys of the outlet with their values for this case, among them `radial_frame_rate` if a `rotating_frame` covers the patch.

## The existing tests

Addendum 1 of ADR 1412 lists 11 seed files on which a rule might fire, and says that a new finding in them may need an edit. Read again for this registration: their tests ask whether a named code is there or not, never for the whole list, and the one seed that must have no RP finding (`l5`) has no rotor. b05 and b06 name a cell zone that does not exist or is a patch. **So I expect that no existing test needs an edit**, also where the rule fires. T1 checks it. If one fails, it is not edited; its old and new text go to the lead as a patch.

## Checks

`crates/rcfd-api/tests/rotor_outlet_rule_f1345.rs` (F), through `validate_case::validate`.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| F1 the default and the small fan of ADR 1381 (their case with one outlet pressure): RP106 once, warning, at `boundaries.outlet.pressure`; the message holds the patch, `may`, 4.08, 7.73, ADR 1402 and ADR 1412; the suggestion `radial_equilibrium_outlet` | as said, 2 of 2 | acceptance | as said | exact | code verification |
| F2 the suggestion written into both cases: accepted, no RP106 | as said | acceptance | as said | exact | code verification |
| F3 silent: without a source; rate 0; ring too thin or rotor too slow for condition 4, just below the limit; a square outlet; an outlet around the axis (normal to the radius); `pressure_average = "area"`; `coupled` | 7 of 7 | acceptance; conditions 1 to 5 | 7 | exact | code verification (negative controls) |
| F4 fires: just above the limit of condition 4; `pressure_outlet`; `target_mass_flow_outlet`; an `mrf` zone; `mesh.sliding`; a constant velocity that cannot be read | 6 of 6 | conditions 1 to 4 | 6 | exact | code verification |
| C1 every tracked case file (TOML or JSON with a table `mesh`): findings with the rule against without it | RP106 is the only difference | acceptance | equal but for RP106 | exact | unchanged default output |
| C2 the files where RP106 fires, listed; those that are a false alarm, counted | stated | acceptance | 4 shipped fan cases and 6 seeds fire; 2 false alarms | none | code verification |
| C3 the case texts in the Rust sources: every file with a rotor and a uniform outlet, read; whether the rule would fire and whether that would be a false alarm | stated, listed | acceptance | about 80 files, 50 fire, 15 false | none | code verification |
| T1 the existing tests that call `validate_case` or read these seeds: `rotor_rules` unit tests, the `rcfd-mcp` tests `rotor_rules_f1033`, `validate_case_*`, `setup_graph_f1076`, and the `rcfd-api` tests that call `validate_case::validate` and have a rotor | pass unedited; or listed with a patch | acceptance | pass | exact | unchanged default output |
| H1 no result, hash or exit code: the branch changes no file outside `rotor_rules.rs`, the new rule file, the test, docs | as said | acceptance; the solver never calls this module | as said | exact | unchanged default output |

**A false alarm** (C2, C3) is a case on which the rule fires although (a) no blade or moving wall gives the air a swirl, or (b) the uniform pressure is the posed problem of a verification with a known answer. A fan case with a uniform outlet is not one, also when its result is good: the warning says "may".

**Mutations**, on a copy: MU1 condition 4 is left out, F3 must fail (committed); MU2 `opening` and `pressure_outlet` are not seen, F4 must fail; MU3 the annulus is not tested, F3 must fail.

## Decision rule

**Done** if F1 to F4, C1, T1 and H1 are met and C2 and C3 are stated. If T1 needs an edit: done with that edit waiting for the maintainer, and the branch does not land before the answer. **Partial** otherwise.

## Not covered

`rcfd check`, `rcfd run` and Studio's own checks, which do not show this family; a rotor whose rate comes from a motion; an outlet of another shape behind a rotor, such as a round pipe without a hub; swirl from vanes or from an inlet profile.

## Open questions

None.

## Amendment 1 (2026-12-23, before any check ran): the patch before a mixing plane

The upstream patch of a `mixing_plane` is written with `pressure = "fixed"`, but the plane sets its pressure band by band. It does not hold one pressure, so RP106 is silent for it when the plane is enabled. F3 gets this case as its eighth: 8 of 8. Found while the case texts for C3 were read.

## Amendment 2 (2026-12-23, after the first runs of F1 to F4, before C1 to T1)

F1, F2 and F4 were met on the first run. F3 stopped at its last case, before the rule was asked:

- `coupled` refuses a `rotating_frame`, so that control was no valid case. It now uses an `mrf` zone with `transient_coupled = true`, and first asserts that the same case with `simplec` gets the warning. The limit stays: silent.
- `initial.method = "potential"` refuses `radial_equilibrium_outlet` too. Condition 5 as written would leave a fan case silent only because of its start, against the acceptance. The rule now tries the outlet with the start `uniform` and says so in the suggestion. F4 gets this case; with `opening`, which the test also covers, that makes 8 of 8.
