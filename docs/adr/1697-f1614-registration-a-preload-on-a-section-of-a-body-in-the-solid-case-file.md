# ADR 1697: F-1614 registration: a preload on a section of a body in the solid case file

Status: **REGISTERED 2026-12-27, written before any code of F-1614 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1614-section-preload](briefs/f1614-section-preload.md) and under [the rules](../process/agent-rules.md), version 10. Branch `bolt-preload`. Base: 88e80732c (F-1576 on `solid-bodies`).

Size (agent): done; 0; 0; 0; 150000

Acceptance (F-1614, from the message of the lead): "A cut section through a body (a surface set or a plane within a named body) with a given force; the bolt is first tightened to that force, then the section is locked at the length found while the loads of the case act, so the report gives the bolt force under load, not only the preload. Several bolts, linear body, with ties and contacts of F-1576; what does not go together is refused at its key." Checks named there: one bar between rigid ends; a bolt and a clamped sleeve as two springs, the added load shared as `k_b/(k_b+k_c)` while closed and the bolt taking all of it after the gap opens; equal force through every section; a planted fault.

## Method

**The section.** The body is cut along faces of its elements. Each node of the section becomes two, `q` on the first side and `p` on the second, with the rows `u_p - u_q = s n` for every pair: `n` is the unit normal and `s` one number for the whole section. The two sides keep their shape against each other and move apart or together along `n` alone. The bolt gets shorter by `-s`.

**Two solves.**

1. *Tightening.* `s` is free. The force `P` pulls the two sides together: `-P n` on `p` and `+P n` on `q` of one pair, whose work is `-P s`; the rows spread it over the section. Loads of the case and prescribed values other than 0 do not act; interferences do, since they belong to the geometry. Bodies are at the reference temperature. All sections are tightened together, so each ends with its own force.
2. *Service.* The rows are locked at the `s` found, and everything of the case acts. The force of a section is `-n . sum_p r_p`, with `r_p` the constraint forces at the nodes `p`.

The bodies are linear and the contact has no friction, so the second solve needs only `s` from the first and starts from zero.

**Which faces make the section does not matter.** Move it by one layer of elements: with the shift `s n` added to the displacements of the nodes between, the stiffness equations are the same ones, since a uniform shift has no strain. So a plane need not follow the mesh. An element belongs to the second side when its centre is on the side of the normal, and the section is the ragged set of faces between. For the force the same holds between two sections with no load between them.

**Published.** The rows are linear multipoint constraints, eliminated by the transformation `u = T q + g`: Cook, Malkus, Plesha and Witt, *Concepts and Applications of Finite Element Analysis*, 4th edition, Wiley 2002, chapter 13 (constraints). A preload by constraint equations on a cut bolt is among the models compared by Kim, Yoon and Kang, "Finite element analysis and modeling of structure with bolted joints", *Applied Mathematical Modelling* 31 (2007) 895-911; the agent knows that paper by its abstract, and took nothing but the idea from it. The two springs of a joint and their share of the load: Budynas and Nisbett, *Shigley's Mechanical Engineering Design*, chapter 8 (tension joints). The argument on the faces is derived here.

## The keys

```text
[preloads.left]
element_set = "bolt.all"       # the body that is cut (required)
origin = [0.0, 0.0, 0.02]      # m: a plane by a point and its normal ...
normal = [0.0, 0.0, 1.0]
# surface = "bolt.mid"         # ... or a named surface inside the body
force = 1.0e4                  # N, above 0: the pull of the bolt after tightening
```

The table joins the four of F-1576 in `bodies_schema`, and works with `[mesh]` too. On a model cut by a symmetry plane the force is that of the part that is in the model.

A surface inside a body comes from a `.msh` file whose physical surface lies between elements. Today such a group is read and then dropped by the conversion. With `[preloads]` it becomes a surface set; without the table nothing changes.

**Refused,** at the key:

- every analysis but the static one, and every table that `[contacts]` refuses there, `[solver]` among them;
- a plane together with a surface, neither of them, a normal of length 0, a force that is not above 0;
- a section that does not leave exactly two connected pieces of the body, so a plane that meets a body twice;
- a named surface with a face that is not between two elements of the body; elements that are not solid;
- a section that shares nodes with another body, another section, a tie or a nodal force, or with a constraint that acts along the normal;
- a piece that nothing holds while the bolt is tightened, by its name, with the check of F-1576. A contact under the head that is open at the start holds nothing.

## The result

`preloads.<name>` in the report: `preload` (the force after tightening, from the first solve, N), `force` (under the loads of the case, N), `shortening` (`-s`, m), `faces` and `area` of the section (projected on the normal, m^2). The nodes of a section are there twice in the `.vtu`, the copies behind all others; the jump between them is the shortening. All else in the result is that of the second solve.

## Library

- New module `rcfd_fem::preload`: the section by plane or by surface, the cut model, the two solves with the solver given by the caller, the forces.
- `convert`: the interior faces of a mesh as sets, a function of its own; `from_mesh` stays.
- Nothing else changes in the solvers. A case without `[preloads]` takes every path it took.

## Closed forms, from first principles

- **Bar between fixed ends.** Force `P` at the section, uniform stress `P/A`, shortening `P L/(E A)`. Warmer by `T` in service: `P - E A a T`. With its own weight `rho g` along `x`: `P + rho g A (L/2 - x)` at the section `x`.
- **Two bolts and a sleeve** between a wall and a stiff flange that moves along the axis alone, `k = E A/L` each. After tightening the clamp force is `C = P1 + P2`. A load `F` pulls the flange by `x = F/(k1 + k2 + kc)`; bolt `i` has `Pi + ki x` and the clamp force is `C - kc x`. It opens at `x = C/kc`. Beyond, `x = (F - C)/(k1 + k2)` and the bolts carry `F` together. The flange has 1e6 times the modulus of the bolts, so the form is a limit, not exact.

## Checks

New tests, run hosted on Windows and Linux. "Table" is the row "agreement with a closed form" of the [tolerance table](../process/tolerances.md): 1e-6 where the form is exact for the discrete problem, 1e-3 where it is not.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 bar, Hex8, nu = 0: preload, shortening, axial stress at every node, force after heating | 1e-6 each | table | 1e-10 | 1e4 | closed form |
| A2 bar with its weight, sections at three places: force | 1e-6 | table | 1e-10 | 1e4 | closed form |
| A3 bar in Tet10, nu = 0.3, from a Gmsh file: three planes that cut elements, one of them with the normal turned round, and a named surface: preload, force without load, shortening, stress at every node | 1e-6 each | table | 1e-9 | 1e3 | closed form |
| S1 two unlike bolts with unlike forces and a sleeve, loads of 0, 0.5, 0.9 and 1.5 times that which opens the joint: both preloads; both forces and the clamp force over C | 1e-6; 1e-3 | table | 1e-9; 1e-5 | 1e3; 100 | closed form |
| L1 the file against the library on S1: displacements | equal bits | acceptance of F-1576 | equal | exact | code verification |
| H1 a bolt whose head touches nothing; one behind an open gap: refused by name | all | acceptance | all | exact | input refusal |
| X1 every refusal above at its key with its line | all | acceptance | all | exact | input refusal |
| D1 the existing tests of solid cases, contact and conversion, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Negative control N1, in S1: at 0.5 the force of each bolt is more than 1e-2 of C away from its preload and from the preload with the bolts' share `ki/(k1 + k2)` of the load, so the check sees the sleeve. Planted fault MU1: the section locked at half the length found; A1 must fail.

Decision: all met: done. Any miss: not merged as done, no limit changed.

## Not covered

Bolts tightened one after another; a preload given as a length or an angle; threads; friction (F-1615); loss of preload by creep or settling; large rotations; bolts as beams; preload in modes and in time.

## Amendment 1, 2026-12-27: the stiff flange of S1 (before any run)

The flange has 1e3 times the modulus of the stiffer bolt, not 1e6. It moves as a whole by about 1e-4 m, and the rounding of `K u` grows with its modulus: at 1e6 it is about 1e-8 of the load by estimate, above the 1e-10 at which the contact solve stops, so that solve would not end. At 1e3 the rounding is about 1e-11, and the flange gives about 2e-4 of the bolts' own stretch. The estimate of S1 becomes 2e-4 and its margin 5. The limit of 1e-3 stays.

## Amendment 2, 2026-12-27: after run 52172476580, S1, L1 and H1 stopped in the contact solve

The run (Linux, commit 1831b058f) met A1 to A3, X1 and the two refusals of H1. S1, N1 and L1, in one test, and the case "all held" of H1 did not finish: the third contact solve ended with "not converged in 30 iterations (relative residual 1.72e-11, energy ratio 2.36e-6)". No value of S1 was seen before this amendment.

Amendment 1 looked at the residual alone, and it was right: 1e-11 estimated, 1.72e-11 found, under the tolerance of 1e-10. What fails is the second test of the solve, on the energy of its corrections, which has no meaning once a solve starts at the rounding of its own forces. That is a defect of the solver. ADR 1677 amendment 3 shows it by numbers and mends it.

The case stays as it is: flange, tolerance of 1e-13 m, loads and limits. L1 now also prints the residuals and energies of the library's solves and the rounding at which one was accepted; this decides nothing.

Planted fault MU3 of ADR 1677 amendment 3 stands here as `solid_case_preload_f1614.rounding.mutation.patch`: without the acceptance, H1 must fail.
