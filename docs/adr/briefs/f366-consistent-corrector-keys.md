# Brief: F-366 (lead, 2026-12-23)

Branch: f366-consistent-corrector-keys
Items: F-366
ADR: 1404
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 64646

Written down by the agent from the lead's message of 2026-12-23, which is the order.

## Goal

/goal The case table `[solver.consistent_correctors]` carries every flag of the library, each unsupported combination is refused at its flag, and every existing case keeps hash, text and bits.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0258-f322-registration-consistent-correctors-one-settings-value-and-extended-combinations.md 45629

Then, as needed, ADR 0214, 0223, 0360, 1238, 1357 and 1382, and the item's entry in `docs/roadmap.json`. The base is 889575fa5, the tip of lead-batch19-1223.

## Task

- First write down, key by key, what the table has today and what is missing; drop what is done. If everything is done, report that with the evidence.
- The maintainer's class rule of 2026-11-18 (agent rules version 2, rule 3) covers a schema golden edit that only adds rows for the new keys, and nothing
  else: any other change of an existing test or golden is reported with its exact text.
- Defaults leave every existing hash and result unchanged; the new keys at their default stay out of the hash. The inventory rows of the new keys are approved.
- At least two mutations. 2 build jobs, 2 test threads, an own target folder; no builds while the lead announces a Studio phase. Nothing is pushed.
