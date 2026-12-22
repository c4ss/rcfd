---
type: source
tags: [adr-thread, feature-registry, validate-case, rcfd-api]
sources: [adr-thread-validate-case-diagnostics]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the feature registry, its data file and its first groups (F-1108 to F-1113, F-1140, F-1230)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (registrations), 11 ADRs.
**How read:** the design section of ADR 0947 (D1 to D5) was read in full; the rest of it and the ten other ADRs only by digest (title, status, roadmap note, answers).

The feature registry is one data file that names every feature a case can switch on, the regions it attaches to and the settings it needs, with the conditions under which the engine refuses it. The aim is that a tool can ask what a case may contain without reading the solver. The registry records refusals that the engine already makes; it adds none.

## Current state

- **The file is `crates/rcfd-api/rules/feature_registry.json`**, read by `rcfd_api::features` (ADR 0947). An entry holds a name, the kind of case (flow, solid, set-up), a group, the switch (a path, its off value or absence, its on value), the attachments with the kinds of region, the settings, the function that checks it, its requirements and conflicts, and its validation.
- **Requirements and conflicts are conditions in the form of the set-up rules** ([[setup-rules]]), each with the place in the code that enforces it.
- **The loader reports three kinds of problem:** schema, coverage and references. It can also say whether a feature is on in a case and which conditions a case violates.
- **Groups entered:** flow models (F-1109), zones and patches (F-1110), solid analyses (F-1112), solid model data (F-1113), the refusals per patch (F-1140) and the transient coupled keys (F-1230). All six items and F-1108 are done.
- **Group 3, mesh motion, interfaces and coupling (F-1111), is partial** and is on [[adr-thread-validate-case-diagnostics]], with the two tools that use the registry: `validate_case` evaluates its conditions (F-1116) and `list_features` returns its entries (F-1114).

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0947](../../docs/adr/0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md) | 2026-11-30 | registration | F-1108 | The data file and its schema checks | partial, for one amended check only | [0955](../../docs/adr/0955-f1108-registration-adr-0947-checks-run-unamended.md) |
| [0955](../../docs/adr/0955-f1108-registration-adr-0947-checks-run-unamended.md) | 2026-11-30 | registration (re-run) | F-1108 | The checks of 0947 unamended | done |  |
| [0956](../../docs/adr/0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md) | 2026-11-30 | registration | F-1109 | Requirements and conflicts of the flow models | partial: the compressible switch did not make its round trip | [0960](../../docs/adr/0960-f1109-registration-switch-restore-and-adr-0956-checks-again.md) |
| [0960](../../docs/adr/0960-f1109-registration-switch-restore-and-adr-0956-checks-again.md) | 2026-11-30 | registration | F-1109 | A `switch_restore` field, and the checks of 0956 again | done |  |
| [0963](../../docs/adr/0963-f1110-registration-zone-and-patch-feature-conditions-from-the-checks.md) | 2026-11-30 | registration | F-1110 | Conditions of zones and patches | done; its question 1 became F-1140 |  |
| [0965](../../docs/adr/0965-f1112-registration-solid-analysis-conditions-from-the-checks.md) | 2026-11-30 | registration | F-1112 | Conditions of the solid analyses | done |  |
| [0966](../../docs/adr/0966-f1113-registration-solid-model-data-conditions-and-set-kinds-from-the-checks.md) | 2026-11-30 | registration | F-1113 | Conditions and set kinds of the solid model data | partial, for one amended check | [0967](../../docs/adr/0967-f1113-registration-adr-0966-checks-run-unamended.md) |
| [0967](../../docs/adr/0967-f1113-registration-adr-0966-checks-run-unamended.md) | 2026-11-30 | registration (re-run) | F-1113 | The checks of 0966 unamended | done |  |
| [0968](../../docs/adr/0968-f1140-registration-per-patch-refusals-of-the-group-1-checks-in-the-registry.md) | 2026-12-01 | registration | F-1140 | Refusals per patch of the first group | partial | [0969](../../docs/adr/0969-f1140-registration-adr-0968-checks-run-unamended.md) |
| [0969](../../docs/adr/0969-f1140-registration-adr-0968-checks-run-unamended.md) | 2026-12-01 | registration (re-run) | F-1140 | The checks of 0968 unamended | done |  |
| [1238](../../docs/adr/1238-f1230-registration-registry-transient-coupled-keys.md) | 2026-12-18 | registration | F-1230 | The keys of `transient_coupled` (ADR 1109) in the rotating-frame and mixing-plane entries | done |  |

## Key numbers and limits

- The conditions follow the code. Where the engine refuses nothing, the registry says nothing, so an empty list is not a promise that a combination was validated.
- No counts are given here, because the ADRs that hold them were read by digest.

## Open questions

- F-1111's two questions with the maintainer are on [[adr-thread-validate-case-diagnostics]].

## Related

- [[adr-thread-validate-case-diagnostics]], [[setup-rules]], [[rcfd-api]], [[rcfd-mcp]], [[doc-case-schema]], [[adr-thread-solid-case-analyses-and-materials]], [[adr-thread-structural-case-file-and-fan-blade]], [[roadmap-quality-docs-and-validation]]
