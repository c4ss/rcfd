# Brief: a set-up rule warns when `simple` runs with `solver.alpha_p` at its default of 1 (F-1590, ADR 1672)

From the lead by message, 2026-12-27; the agent put it on record here. The lead gave no size: the Size (lead) line is the sum of the reading list.

Size (lead): not given; -; -; -; 176000

1. First look in `docs/adr` and the validation cases for what is known (cases that run `simple` with `alpha_p` 1 and settle), so that the rule fires only where it is justified, with the known evidence named. If healthy cases run that way, narrow the condition or make it a hint, and say why.
2. The message has the key, the reason and a value to try. No default changes. By the pattern of the latest set-up rules, with a new code in the list and the docs.
3. No edits of existing tests, goldens or mutation patches. If an existing test pins an empty rule list for such a case, stop and write the exact change as a patch for the maintainer.
4. Tests hosted only; a planted fault with a mutation patch.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0077-wave35b-solver-robustness-under-automation.md 45000
- docs/adr/1609-f1477-registration-why-a-strong-vent-fails-with-simplec.md 40000
- crates/rcfd-api/src/rules.rs 45000
- crates/rcfd-api/tests/rules_w19c.rs 30000
