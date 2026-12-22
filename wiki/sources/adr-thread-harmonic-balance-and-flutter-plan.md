---
type: source
tags: [adr-thread, harmonic-balance, flutter, aeroelasticity, turbomachinery]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: harmonic balance and the flutter plan (F-138, F-1050 to F-1059)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (one plan and one registration), 2026-11-30 and December 2026.
**How read:** the method and the answers of ADR 0933 were read in full, the rest of it by digest; the result sections, amendments and addenda were read in full, and the numbers here come from them; the designs were read by a script-made digest only.

Both ADRs are about flow that repeats in time. ADR 1112 begins the harmonic balance method, which solves for a few frequencies directly instead of marching through many periods. ADR 0933 plans how to tell whether a blade flutters.

## Current state

- **Harmonic balance is mathematics only so far** (F-138 partial, ADR 1112): the operators, the phase shift between neighbouring blades and a Fourier store for the delayed boundary, checked on a scalar model problem. No flow equation is solved with them. Both comparisons of the acceptance, C1 and C2, were not run.
- **The flutter plan uses the energy method** (ADR 0933). The blade is moved in one of its modes, and the work $W$ that the flow does on it over one cycle is measured. Negative work means the flow damps the motion. The damping ratio is $$\zeta_a = -\frac{W}{4 \pi E}$$ with $E$ the energy of the mode. An onset is reported only where the sign changes between computed points, never by extrapolation.
- **Ten items were entered.** F-1050 (damping of a moving wall) and F-1051 (mode shapes mapped to a flow wall) are partial, on [[adr-thread-moving-wall-loads-and-aerodamping]]. F-1052 to F-1059 are todo.
- **Validation chosen** (answers of 2026-11-30): the pitch damping of the S809 section against open data, with Theodorsen's closed form as verification. Only derived numbers are recorded, with the DOI and the script that derives them.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0933](../../docs/adr/0933-frequency-domain-flutter-milestone-plan.md) | 2026-11-30 | plan, answers | F-1050 to F-1059 | How is flutter of a blade found? | accepted with the recommended options |  |
| [1112](../../docs/adr/1112-f138-registration-harmonic-balance-operators-and-phase-shift.md) | 2026-12-16 | registration | F-138 | Harmonic balance operators, phase shift, Fourier store | partial: no flow equation; R1 missed by a test that is not part of this work |  |

## Key numbers and limits

- **ADR 1112:** H1 3.858e-16, H2 1.133e-12, A1 7.129e-16, F1 4.303e-11; 4 of 4 mutations caught.

## Open questions

- Three questions of ADR 1112, among them the tolerance of the single-stage comparison ([[roadmap-moving-meshes-rotors-and-coupling]]).

## Related

- [[doc-reference-data-f138-whitehead-cascade]], [[campbell-diagram]], [[harmonic-and-random-response]], [[fourier-analysis-and-spectra]]
- [[adr-thread-moving-wall-loads-and-aerodamping]], [[adr-thread-turbomachinery-interfaces-and-blade-passages]], [[adr-thread-structural-rotordynamics]]
- [[adr-thread-structural-dynamics-harmonic]] (the harmonic response of a solid, a different method), [[adr-thread-structural-modal-buckling-cyclic]] (the modes a flutter run needs)
