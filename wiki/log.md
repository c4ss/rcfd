---
type: log
---

# Log

Append-only. Newest at the bottom. Entry header: `## [YYYY-MM-DD] <op> | <title>`. Last five: `grep "^## \[" log.md | tail -5`

## [2026-11-22] init | Vault created
- Folders: `raw/`, `raw/assets/`, `sources/`, `entities/`, `concepts/`, `analyses/`, `templates/`, `tools/`.
- Schema: `CLAUDE.md` (ingest / query / lint), `AGENTS.md` pointer.
- Seed pages: [[overview]], [[karpathy-llm-wiki]], [[llm-wiki]].

## [2026-11-22] schema | Ingestion plan for existing repo docs
- Added [[ingest-plan]]: inventory, exclusions, granularity rules (ADR threads, roadmap areas), phases P0-P5, 4 open decisions.

## [2026-11-22] schema | Ingest-plan decisions applied
- Thread pages for ADRs; P0-P1 supervised, P2-P3 batched; wiki public, committed to `main` per phase; loop merges ingest into the wiki.
- `CLAUDE.md`: added Steady-state ingest section. [[ingest-plan]]: decisions + Ingest backlog section.

## [2026-11-22] ingest | P0 skeleton (8 repo docs at origin/main 2e94e5ef)
- Sources: [[doc-readme]], [[doc-product]], [[doc-index]], [[doc-roadmap-overview]], [[doc-architecture]], [[doc-glossary]], [[doc-contributing]], [[doc-process-agent-rules]].
- Entities (24): [[crate-graph]] + 19 crate pages, [[fan-01]], [[studio]], [[roadmap]], [[simulation-milestones]].
- Concepts (20): [[adr]], [[f-item]], [[roadmap-status]], [[wave]], [[gate]], [[registered-limit]], [[known-miss]], [[unverified]], [[clean-room]], [[provenance]], [[bit-identical]], [[registration]], [[case-file]], [[benchmark-descriptor]], [[template]], [[report]], [[mrf]], [[run]], [[field-store]], [[mcp]].
- [[overview]] written.
- Contradictions flagged: sliding mesh available (README) vs not available (roadmap overview); structural solver "does not exist" (PRODUCT.md) vs partly built.
- Found: local `main` was 282 behind; `working-framework.md` moved to `docs/process/`; `docs/adr/index.md` is a generated ADR catalog. [[ingest-plan]] corrected.

## [2026-11-22] ingest | P1 job p1-numerics (snapshot 2e94e5ef)
- Ingested 12 numerics/physics docs (meshing, mesh quality, mesh import, dynamic mesh, structural solver, co-simulation, particles, acoustics, reactor+acoustics, GPU, component diagonal, BFS findings) as `doc-*` source pages at 2e94e5ef.
- New concept pages: mesh-quality, mesh-adaptation, dynamic-mesh, sliding-mesh, overset-mesh, fw-h, lagrangian-particles, component-diagonal, simple, piso.
- New entity pages: mesh-generators, fan-passage-mesh, aeroacoustics, structural-solver, cosimulation-protocol.
- Crate pages rcfd-mesh, rcfd-fem, rcfd-particles, rcfd-gpu, rcfd-reactor, rcfd-post, rcfd-fv, rcfd-io, rcfd-cli filled in from the docs (additive).
- Sliding-mesh contradiction: docs/dynamic-mesh.md sides with README (case tree since F-303 / F-711); callout on [[sliding-mesh]].
- New between-doc contradiction: rcfd-particles layer number (particles.md "layer 2" vs architecture.md layer 3).
- Recorded the open maintainer decision on the component-diagonal default (`averaged` unchanged; only `packed_bed` hash would move).

## [2026-11-22] ingest | P1 job p1-interfaces (snapshot 2e94e5ef)
- Ingested docs/case-schema.md as a hub plus 49 section source pages (keys, defaults, constraints summarised, not copied).
- Ingested 8 interface reference docs (run-control, studies, mcp-tools, service-protocol, interchange-formats, python, udf-abi, solid-case-file) and the 5 tutorials.
- New concepts: exit-codes, status-stream, checkpoint, stop-file, parametric-study, mcp-access-class, udf-sandbox, interchange-formats, setup-rules, located-error, divergence-guard, solid-case-file, executable-tutorials, project-journal.
- New entities: rcfd-service-protocol, rcfd-python.
- Added interface facts to case-file, run, report, template, field-store, mcp and the crate pages rcfd-cli, rcfd-mcp, rcfd-workspace, rcfd-runner, rcfd-api, rcfd-fem.
- Recorded 6 within-repo contradictions (see below).

## [2026-11-22] ingest | P1 job p1-evidence-fan (snapshot 2e94e5ef)
- Ingested docs/reference-data.md as a hub plus 147 section pages (one per `##` section), each with a summary and the section text verbatim (headings demoted, links rebased) so all values stay exact.
- Ingested 14 further evidence and fan docs: validation-data, verification-report, provenance, parity-matrix, test-process, releasing, CHANGELOG, milestone-fan, fan-project-breakdown, fan-measurement-protocol, design-loop, designs/exp-rot, designs/m-fan-b, milestones.json.
- New benchmark entities: lid-driven-cavity, differentially-heated-cavity, cylinder-re100, backward-facing-step, flat-plate, naca0012, dfg-cylinder-benchmark; plus validation-data-pack and computer-fan-target.
- New concepts: verification-vs-validation, gci-richardson, design-loop, design-ledger.
- Additive updates to fan-01, simulation-milestones, provenance, unverified, known-miss, gate, clean-room, benchmark-descriptor.
- Flagged 9 contradictions, all within the repo docs (none against existing wiki pages).

## [2026-11-22] ingest | P1 job p1-studio-process (snapshot 2e94e5ef)
- Ingested 18 Studio and process docs as source pages (P1): ui-restart-plan, studio-guardrails, studio-coverage, design-themes-proposal, DESIGN.md, 7 surface briefs, 3 plugin skills; lead-process, tolerances, framework-reconciliation, handover-2026-11-19, documentation-process-review, the 4 framework-2026-11-17 documents, briefs README, audit-report, 10 partials-audit groups, product-suites, SECURITY.md.
- New entities: studio-guardrails (G1-G22 table), lead, implementation-agent, maintainer, process-ledger, process-report, push-main, claude-plugin, studio-design-system.
- New concepts: tolerance-class, work-streams, maintainer-questions, brief, sources-read-addendum, view-and-report.
- Structural-solver question checked: neither ui-restart-plan nor studio-coverage settles it; the 2026-11-18 review (G12) calls "No structural solver" stale; callout on [[studio]].
- framework-2026-11-17 recorded as a proposal, with the reconciliation's adopted (AGENTS.md, roadmap validation in CI, F-863 measures, F-864 shadow pilot) and not adopted (task contract/closeout, transactional store, second publisher) parts.
- Every claim from docs/audit-report.md carries a `> [!caution]` unreviewed-model-output callout or an inline "unreviewed model output" tag on the pages that reuse it.
- Updated 13 existing pages additively (studio, registration, adr, gate, roadmap, roadmap-status, registered-limit, doc-process-agent-rules, rcfd-project, rcfd-runner, rcfd-tsstore, clean-room, mcp).

## [2026-11-22] ingest | P3 job p3-structural-a (snapshot 2e94e5ef)
- P3 structural (a): 133 ADRs (0354-0518) grouped into 11 thread pages `adr-thread-structural-*`.
- Created concepts cyclic-symmetry, campbell-diagram, mpc-transformation and mutation-testing.
- Wrote the Synthesis of roadmap-structural-solver. The solver library exists and is broad, and its checks are verification only. Many items are partial only by the mutation or amendment rule, with "The maintainer decides done".
- Settled the PRODUCT.md question: the solver library exists. No CLI, MCP or flow-case route reaches it (F-405 and F-404 todo, ADR 0438 Q3).
- New contradiction: the F-593 keys are approved in ADR 0505's answers (2026-11-18), while the roadmap gap and docs/structural-solver.md still say they wait for the maintainer.
- Updated structural-solver, rcfd-fem, solid-case-file and cosimulation-protocol additively.

## [2026-11-22] ingest | P3 job p3-structural-b (snapshot 2e94e5ef)
- Ingested the second 133 rows (132 unique ADRs, 0544 listed twice) of the Structural solver category; 5 new thread pages, 9 job-A thread pages extended with a "Second half" section.
- New concept pages: incompatible-modes-hex8, arc-length-continuation, hyperelastic-materials, beam-warping.
- Largest chain: 28 ADRs on the finite-strain incompatible Hex8 and rule L, ending with the warm-start local update recommended (ADR 0725) and its default switch open for the maintainer (ADR 0727, ADR 0729).
- Two default changes approved 2026-11-18 and made: Beam2 in the cyclic constraint (ADR 0744), hyperelastic structural elements (ADR 0746); lifting the remaining beam-sector opt-ins approved 2026-11-21, not made; stagnation default held (ADR 0619).
- Case-file keys approved 2026-11-18 under the additive-golden class rule but todo: F-616, F-621, F-625, F-842, J-based creep variant (ADR 0568).
- PRODUCT.md "no structural solver" confirmed stale from this half; the Studio has no stress/strain colouring (inventory and Studio sources checked).

## [2026-11-22] ingest | P3 job p3-moving-meshes (snapshot 2e94e5ef)
- Ingested the 77 ADRs of "Moving meshes, rotors and coupling" into 6 thread pages plus the FAN-01 rotating-solve stub thread.
- Settled the sliding-mesh question: ADR 0637 c1 met (case file runs from `rcfd run`), ADR 0646 done; README and docs/dynamic-mesh.md are right, docs/roadmap-overview.md's "not available" is stale (reviewed 2026-11-18, after the ADRs of 2026-11-16).
- New concept pages immersed-solid and strong-fsi-coupling.
- Recorded the pattern of maintainer answers of 2026-11-18: five default changes of this area held "until the fan path needs it" (F-721/F-724, F-364, F-365, F-775).
- Two new within-repo contradictions flagged (strong coupling in the tree; default wall pressure).
- Area page synthesis written.

## [2026-11-22] ingest | P3 job p3-quality-design (snapshot 2e94e5ef)
- ingest | P3 quality and design ADR threads (p3-quality-design): 9 thread pages over 74 ADR files (75 list rows; ADR 0751 names two items).
- Validation headlines: F-868 partial (0 to 16 deg met, 17 deg known miss, unsteady arm issued as ADR 0764); F-869 partial (order 1.387 outside [1.5, 2.5], ADR 0763 Q1 open); F-870 partial and stopped on the band (uncertainty untraced, F-877 needs a person).
- Gate thread: daily CI gate with attribution, four shards from 2026-11-21; edit-lock F-855 still partial until a hosted gate shows F2.
- Test-to-ADR index: 19 ADRs; coverage near complete, reader agreement the recurring miss; primary-ADR definition decided 2026-11-18.
- Design line: all library only until F-702; GP surrogate, fidelity driver, hypothesis record and C-grid constructions on the reduced-order fan only.
- New entity/concept pages: test-to-adr-index, edit-lock, gaussian-process-surrogate, fidelity-management, hypothesis-record, roadmap-proposal.
- Contradictions flagged: 2 (naca0012, test-to-adr-index).

## [2026-11-22] ingest | P3 job p3-physics (snapshot 2e94e5ef)
- P3 physics: 64 ADRs (numerics 24, turbulence 7, heat 2, compressible/acoustics 13, multiphase/particles 8, meshing 9, post 1) compiled into 13 new `adr-thread-*` pages; ADR 0234 added to `adr-thread-immersed-solid`.
- Seven roadmap area pages got their Synthesis and ADR-thread lists.
- New concept pages: `amg`, `k-omega-sst`, `k-epsilon`, `spalart-allmaras`.
- Fourteen existing concept/entity pages extended additively with citations to the thread pages.
- Two contradictions flagged (F-474 gap vs ADR 0743; F-221 roadmap status vs ADR 0226).

## [2026-11-22] ingest | P3 job p3-studio-mcp (snapshot 2e94e5ef)
- P3 job p3-studio-mcp: 24 ADRs of "Studio desktop app" and "Claude and the MCP server" grouped into 5 thread pages (workspace layer, Studio engine entry points, runner records and run sites, Studio Electron, MCP tools), with hubs 0173, 0350, 0800, 0801 read for framing.
- New concept [[run-site]] (ADR 0739, F-848).
- Synthesis written for the three Use-family area pages, including Command line, Python and API (no ADRs; from the generated table and P1 pages).
- 15 existing entity/concept pages extended additively with citations to the thread pages.
- Contradictions flagged: G11 vs ADR 0801 Addendum 23 (embedded Claude Code panel removed); docs/mcp-tools.md "adds 25 tools" vs its own table and ADR 0738; ADR 0801 engine follow-ups table rows still "proposed" while ADRs 0734/0736/0738 are accepted and built.
- Thread pages adr-thread-studio-electron, adr-thread-workspace-layer and adr-thread-mcp-tools are ready for job p3-records-b to add its no-item ADRs (0130-0350 range, 0135, 0308).

## [2026-11-22] ingest | P3 job p3-records-a (snapshot 2e94e5ef)
- P3 records-a: ADRs 0001 to 0129 (founding decisions and waves 13 to 47) grouped by subject into 10 new thread pages; every ADR of the list is on a thread.
- Filled the FAN-01 rotating-solve stub with 24 wave ADRs (MRF ADR 0008 to the wave-45 limiter, cyclic-seam and revolution-sector ADRs) and created the hub entity [[f-126]].
- Created [[adr-thread-founding-decisions]] with a table of the crates created by ADRs 0001 to 0129, and linked the crate pages to their creating ADRs.
- Extended 7 existing threads with their early ADRs (layering 0033/0090/0098, daily gate 0127/0129, design 0067/0118/0119/0121, structural rotordynamics 0120) and added predecessor links to 9 more.
- Created concept [[vof]]; added early-history bullets to [[k-omega-sst]], [[mrf]], [[fan-01]].
- Wrote "Early waves" Synthesis bullets on 12 roadmap area pages; replaced the placeholders of `roadmap-parallel-and-gpu`.

## [2026-11-22] ingest | P3 job p3-records-b (snapshot 2e94e5ef)
- Ingested 130 ADRs without an item in the file name (0130 to 0801) as 6 new thread pages and sections on 7 existing threads; every ADR of the list is now linked from an `adr-thread-*` page.
- Wave 48 (egui Studio) is recorded as history: 18 ADRs, every follow-up "not yet accepted by the maintainer", the crates deleted 2026-11-16.
- The NACA 0012 SA drag chain (48Y to 49H) explains today's defaults: effective wall shear in force and moment reports and the `freestream` far-field role for SA, SST and k-epsilon.
- The wave-48 adaptive PISO correctors and SV301 (ADRs 0154 to 0162) are filed as the prequel of the F-299 consistent-corrector thread.
- FAN-01 wave 49 (ADRs 0174 to 0181): the bladed stall is driven by the convection deferred correction at the blade-root leading edge and the hub trailing-edge pocket; no candidate fix converged it.
- The structural plan thread maps all 66 planned packages to their items, registrations and threads; status 13/5/0 (basic), 7/8/4 (intermediate), 9/17/3 (advanced) done/partial/todo.

## [2026-11-22] ingest | P4 job p4-leftovers (snapshot 2e94e5ef)
- Ingested the 7 `docs/investigations/*/README.md` (f868, job48t, job48y, job49a, job49d, job49e, job49h) as `doc-investigation-*` source pages, with each folder's run-output files listed but not ingested.
- The NACA 0012 chain is now traceable on [[naca0012]]: 48Y (SA drag 1.4-4.6x) -> 49A (two causes) -> 49D (both fixes, slope 0.986 x 2 pi) -> F-868 (bit-for-bit reproduction), with 49E (buffer-layer wall mode) and 49H (trailing-edge divergence) beside it.
- Job 48T recorded on [[cylinder-re100]] and [[piso]]: wall pressure spokes from PISO's lost coupling at large wall diffusion numbers.
- Ingested `example-projects/` (README, manifest, all notes, meshes READMEs) as [[doc-example-projects]] plus three entity pages; `example-projects-linux/` described there, not ingested separately.
- Linked the example projects from [[studio]], [[rcfd-project]], [[run]], [[fan-01]] and the benchmark entities.
- Two contradictions within the repo docs flagged on [[doc-example-projects]], one stale crate path flagged on [[doc-investigation-job48t-cylinder-spokes]].

## [2026-11-22] ingest | P2 roadmap areas (snapshot 2e94e5ef)
- [[doc-roadmap-json]] and 15 `entities/roadmap-*` pages generated by `tools/gen_roadmap_pages.py` (786 items; counts match the overview of 2026-11-18). Synthesis sections written by the P3 jobs.

## [2026-11-22] lint | P5 consolidation
- `tools/unwrap.py` on the whole vault (hard wraps removed; rule added to `CLAUDE.md` and the agent brief). `tools/build_index.py` rebuilt [[index]].
- Coverage: all 760 ADR files under `docs/adr/` are linked from an `adr-thread-*` page; 0 dead ADR links; 0 broken wikilinks.
- Contradiction callout added on [[rcfd-mcp]] (tool count 25/42 vs the 36-row table).
- [[overview]] rewritten; [[ingest-plan]] backlog lists the 11 commits on `origin/main` after the snapshot.

## [2026-11-22] ingest | P6 steps 1-2: foundations map and open-source survey
- P6 step 1 (map): drafted `analyses/foundations-map.md` from the "How rcfd uses it" sections of 32 method concept pages and 5 method-like entity pages; 186 rows in shared roots plus 11 branches, 153 new foundation nodes proposed.
- P6 step 2 (sources): `analyses/foundations-sources.md` lists 56 references; 7 US Government public-use (NTRS: Menter TM-103975, Farassat TM-2007-214853, NACA 1135, Hubbard RP-1258 vol. 1, van Leer ICASE 92-43, Meakin CR-200828), TMR via the CC0 TMBWG repository, 23 copyable now after verification.
- Nothing downloaded into `raw/`.
- The TMR's nasa.gov hosts did not resolve or failed TLS on 2026-11-22; the TMBWG GitHub Pages mirror (already cited by the repo) was used.
- Gaps: no verified copyable primary source for Rhie-Chow/SIMPLE/PISO, unstructured limiters, smoothed-aggregation AMG, MRF/mixing plane, sliding interfaces, immersed boundaries, GCL, VOF compression/CSF, FEM (only CC BY-NC-SA course material), GCI per Celik 2008, NSGA-II/kriging.

## [2026-11-22] ingest | P6 foundations: turbulence (p6-turbulence)

- p6-turbulence: 4 ref source pages (TMR, Menter TM-103975, MIT 2.29 L24-25, Davidson notes) and 20 turbulence foundation concepts, the chain stress/shear/viscosity -> Reynolds stress -> eddy viscosity -> blending + Bradshaw limiter -> k-omega SST.
- Raw copies: 9 TMR pages + CC0 licence in `raw/tmr-turbmodels/`; Menter TM-103975 PDF in `raw/`. MIT and Davidson are cite-only (not copied).
- k-omega-sst, k-epsilon, spalart-allmaras, flat-plate: additive `builds_on` and `## Builds on`; k-omega-sst and k-epsilon got sourced `## In short`.
- One external contradiction recorded on [[wall-distance]] (Davidson "closest wall node" vs TMR "incorrect").
- rcfd's SST constants (doc-reference-data-sst-wall) match TMR SST-2003; no contradiction with repo docs found.

## [2026-11-22] ingest | P6 foundations: shared roots and V&V (p6-roots)

- P6 job p6-roots: wrote the 14 shared-root foundation pages and the 4 new V&V foundation pages, from 11 new `ref-*` source pages, all read on 2026-11-22.
- All references are cite only (CC BY-NC-SA, GFDL, NASA/NIST pages without a licence statement, a DOE release statement, an NETL copyright); nothing copied into `raw/`.
- The Celik et al. GCI procedure, recorded on [[gci-richardson]] as never read, was read from an ASME-hosted copy of the JFE numerical-accuracy policy; rcfd's F-870 form matches its Eq. 7 in absolute units; rcfd's `p_band = min(p, 1)` cap and the cylinder window [1.5, 2.5] are rcfd's own rules.
- Oberkampf and Trucano (SAND2002-0529) read in the parts used: AIAA definitions, code vs calculation verification, MMS (21 mistakes test), E1-E4 decomposition, validation-metric features.
- Updated [[gci-richardson]] and [[verification-vs-validation]] additively with `builds_on` and `## Builds on`.
- Links to nodes of branches not running in this wave (structural, acoustics, multiphase, heat, optimisation) are written as backticked map names, not wikilinks; links to pressure-velocity nodes are left as wikilinks for the running job.

## [2026-11-22] ingest | P6 foundations: pressure-velocity coupling and discretisation (p6-pv-discretisation)

- p6-pv-discretisation: 25 foundation concept pages for pressure-velocity coupling, time stepping, discretisation, gradients and limiters; all map nodes of the two sections covered.
- 7 new source pages: MIT OCW 2.29 numerics (cite only), Jasak 1996 thesis (cite only), Klaij and Vuik 2013 (cite only), Berger-Aftosmis-Murman 2005 (cite only), Venkatakrishnan ICASE 95-3, van Leer ICASE 92-43, Langtangen and Linge 2017.
- Copied to raw/: van-leer-1992-icase-92-43.pdf and venkatakrishnan-1995-icase-95-3.pdf (US Gov public use), langtangen-linge-2017-finite-difference-computing.pdf (CC BY 4.0).
- Rhie-Chow, SIMPLE, PISO and limiter nodes, flagged as gaps by the sources survey, were written from readable cite-only sources (Klaij-Vuik, Jasak, Berger et al.).
- Licence conflicts recorded on two source pages: Jasak (Spiral: CC BY-ND text, CC BY-NC-ND link, "Author Permission: Not Granted") and Berger et al. (NTRS "Public Use Permitted" vs AIAA "All other rights are reserved"); both treated as cite only.
- Existing pages simple, piso, component-diagonal, mesh-quality, mesh-adaptation, divergence-guard got `builds_on` and a `## Builds on` section (additive).

## [2026-11-22] ingest | P6 foundations: linear solvers and rotating frames (p6-linear-rotating)

- P6 branch "Linear solvers" and "Rotating frames and moving meshes" written by p6-linear-rotating: 21 foundation concept pages, 13 `ref-*` source pages.
- Sources read in this job: Shewchuk CG notes (text extracted from the PDF; equations garbled, cited by number), Templates (Barrett et al.), Falgout AMG, MIT OCW 2.29 lectures 5-8, eigenvalue Templates (four sections), Spenke et al. 2020, Cline ch. 12-13, Meakin CR-200828, Chima TM-1998-206613, Liu and Hasegawa 2026, Yao 2026, Banks et al. 2016, Thompkins CR-3560.
- Meakin CR-200828 copied to `raw/meakin-1996-nasa-cr-200828.pdf` (US Gov public use).
- Eight existing rcfd pages got `builds_on` and `## Builds on` (amg, mrf, sliding-mesh, overset-mesh, dynamic-mesh, immersed-solid, fan-passage-mesh, strong-fsi-coupling).
- Saad's book was unreachable (certificate rejected); Templates and the OCW lectures replaced it.
- Two pages left at stub for lack of a source for part of their scope: periodic-and-cyclic-boundaries (vector transformation across a rotational seam), non-conformal-interfaces (face intersection and weighting).

## [2026-11-22] ingest | P6 foundations: compressible flow and acoustics (p6-compressible-acoustics)

- P6 compressible-and-acoustics branch: 15 foundation concept pages from NACA 1135, Farassat 2007, Hubbard RP-1258 vols. 1-2, Liou 2001, Hu 1995 and van Leer 1992, all read in this job (NTRS, US-Gov public use).
- 6 new `ref-*` source pages; 4 PDFs copied to `raw/`; Hubbard volumes left uncopied for size.
- [[fw-h]], [[aeroacoustics]] and [[roadmap-compressible-flow-and-acoustics]] now have `builds_on` and `## Builds on`.
- `structural-sound-radiation` skipped: only a one-line definition of radiation efficiency was found in an open source.
- Concept pages written with LaTeX equations (maintainer rule of 2026-11-22); the six new `ref-*` pages still write equations as ASCII in backticks.

## [2026-11-22] ingest | P6 foundations: optimisation and surrogates (p6-optimisation)

- P6 optimisation branch: 4 `ref-*` source pages (Hansen 2016/2023 CMA-ES tutorial, Frazier 2018 BayesOpt tutorial, Martins and Ning 2021 textbook, Rasmussen and Williams 2006 GPML), all cite only; nothing copied to `raw/`.
- 9 foundation concept pages: optimisation-basics, design-of-experiments, nelder-mead-simplex, evolutionary-algorithms, multi-objective-optimisation, multivariate-normal-and-kernels, maximum-likelihood-estimation, cross-validation, multi-fidelity-modelling; equations in LaTeX with source equation numbers.
- 7 existing rcfd pages got `builds_on` and `## Builds on`: gaussian-process-surrogate, fidelity-management, design-loop, parametric-study, design-ledger, hypothesis-record, computer-fan-target.
- NSGA-II and kriging, reported thin in the survey, are covered from Martins and Ning sec. 9.3.4 and 10.4 (read, cite only).
- Rcfd checks: Hansen eq. (48)-(49) defaults equal the F-260 record; Martins-Ning Nelder-Mead factors equal rcfd's "1, 2, 0.5, 0.5"; the GA tournament constraint rules in Martins-Ning sec. 7.6.3 are the Deb rules rcfd states "as commonly stated".

## [2026-11-22] ingest | P6 foundations: multiphase and heat transfer (p6-multiphase-heat)

- p6-multiphase-heat: 19 foundation concept pages for the multiphase/particles and heat-transfer branches (11 + 8 map rows), all with LaTeX equations and source equation numbers.
- 14 new ref source pages; 5 PDFs copied into `raw/` (4 CC BY, 1 NASA); 2 large CC BY PDFs not copied (Barreiro-Villaverde 2021, Salimnezhad 2025).
- Survey gaps closed: VOF compression and CSF (Barreiro-Villaverde, Sharifi), heat transfer beyond entry level (Lienhard AHTT 6e, cite only), CHT (Monge-Birken), nucleation (Yang 2017), DRW (Marzouk-Huckaby).
- Open secondary sources now state forms that rcfd recorded as recalled from memory/UNVERIFIED: Schnerr-Sauer $\alpha_v = x/(1+x)$ and the Rayleigh growth rate (Folden-Aschmoneit eqs. 43, 45; ADR 0056), and the ε-NTU definition and parallel/counterflow formulas (Lienhard eqs. 3.17, 3.20, 3.21; ADR 0039/0012).
- Additive `builds_on` on vof, lagrangian-particles, differentially-heated-cavity, rcfd-reactor.
- heat-conduction lists [[divergence-theorem]] in `builds_on` (the map says floor), because Lienhard's derivation uses Gauss's theorem.

## [2026-11-22] ingest | P6 foundations: structural mechanics and FEM (p6-structural)

- p6-structural: 12 reference source pages (MIT OCW Roylance and Bathe notes, Felippa IFEM/NFEM, three NASA reports, two arXiv papers, UF contact notes, Wikipedia as secondary).
- 25 structural/FEM foundation concepts created, equations in LaTeX with source equation numbers.
- strain-and-strain-rate gained the solid small-strain tensor (additive).
- 9 existing structural pages gained builds_on links to the new foundations.
- Vendor documentation avoided throughout (clean-room); NC and unlicensed sources cite only, nothing copied to raw/.

## [2026-11-22] lint | P6 foundations complete

- `build_index.py`: 711 pages. `lint.py`: 0 broken links, 0 orphans, 0 missing from index, 0 frontmatter errors.
- Foundation checks: 152 foundation pages, each cites at least one `ref-*` source read in its job; every `builds_on` target exists; every `builds_on` chain reaches a foundation root (13 roots). 43 rcfd pages are wired into the ladders; the 41 rcfd concepts without `builds_on` are process/software ideas (adr, gate, known-miss, mcp, ...).
- Lead check: Martins-Ning eq. 1.4, 7.3-7.5, 10.100-10.102 compared against rendered PDF pages; all match.
- Gaps with no readable open source are listed under "Not ingested" in each `.handoff/p6-*.md` and as Open questions on the pages.
- P7 (LaTeX) running; "Possible math in backticks" at 918 spans in 233 pages before batches 2 and 4 finish.

## [2026-11-22] lint | P7 equations to LaTeX

- 4 jobs (p7-latex-1..4) converted about 5,000 math spans to `$...$`/`$$...$$` across ~330 pages; ASCII forms replaced (P7 rule), no other text changed.
- Checks: no line with an odd `$` count, no `$` in a wikilink; braces balanced (job scripts). `unwrap.py` 0 changes; `lint.py` 0 broken links.
- "Possible math in backticks" 1,770 → 246 spans; the remainder is code by the rule (case keys, TOML paths, signatures, values quoted from the repo). One judgement call to confirm: FENE-P `L2` on the wave27c page rendered as $L^2$ (p7-latex-4).

## [2026-11-22] schema | P8 upkeep tools: open gaps, stale report, local search

- New `tools/build_gaps.py` → [[open-gaps]] (22 jobs, 21 with gaps, 15 with contradictions).
- New `tools/stale.py` → [[stale-report]]: against origin/main 6dddc9e7, 7 source pages changed (55 citing pages), 1 new reference-data section (F-878), 2 new ADRs (0764, 0765), roadmap.json changed. This replaces the hand-made ingest backlog list.
- New `tools/search.py` (Ollama `qwen3-embedding:0.6b` + BM25, cache in `.handoff/`): search, similar, and the [[related-candidates]] report.
- `CLAUDE.md` Query and Lint steps updated to use them.

## [2026-11-22] lint | first embedding index and related-candidates report

- `search.py index`: 711 pages, 4,210 sections, `qwen3-embedding:0.6b`; first build about 50 min (shared GPU), incremental refresh seconds; cache `.handoff/embeddings.json` (45 MB, gitignored).
- Test queries ranked the expected pages first (SST limiter, FAN-01 design point, GCI sources); about 23 s per query, almost all of it the Ollama call.
- [[related-candidates]]: 49 missing-link candidates (capped at 2 per page so the templated crate pages don't fill the list), 25 similar concept pairs, 28 similar pages with no shared source (foundation/rcfd `builds_on` pairs excluded). Not yet worked through; first leads: explicit vs implicit time integration unlinked; `mesh-generators` and `mesh-quality` lack `builds_on` to [[mesh-generation-basics]].

## [2026-11-22] ingest | ADRs 0762-0766, F-878 section (catch-up to origin/main 5b96a1f8)

- ADR 0764 (F-868): at 17 degrees a time-accurate SA run on M1w-far500 settles to a steady attached flow, $c_l$ 1.5516 against 1.6057 (band 0.0803); the maintainer took (a): F-868 done, F-884 entered for the steady route.
- ADR 0763: maintainer answered (c): F-869 done with the order miss kept as a known miss; F-881 entered; the vortex-shedding headline is met.
- ADR 0765 (F-878, partial): LDA profiles miss at 12 of 26 radii in $c_x$ and in $c_t$; the Euler work and the outflow kinetic energy are close to the measured; the missing 52.47 Pa cannot be divided between rotor and installation; F-882 and F-883 entered, F-880 waits on both; F-870 now also compares the rotor quantities.
- ADR 0766 (F-879, partial): check H run on B2 does not decide (outer-rule substitute 43.76 % against 99 %); the site oscillation decays; F-885 entered; the convergence rule of F-870 waits on F-885; the F-879 acceptance reworded to the registered start state.
- ADR 0762: question 4 recorded as answered through ADRs 0765 and 0766.
- New page [[doc-reference-data-f878-fan01-lda-profiles]]; 3 thread pages and 12 entity/concept pages updated.

## [2026-11-22] ingest | changed repo docs (catch-up to origin/main 5b96a1f8)

- Re-ingested CHANGELOG.md, docs/reference-data.md (hub), docs/roadmap.json, docs/roadmap-overview.md, docs/validation-data.md and example-projects/ at 5b96a1f8.
- Roadmap 791 items: 391 done, 297 partial, 103 not started; F-868 and F-869 done on the maintainer's answers of 2026-11-22; F-878, F-879 partial; F-881..F-885 entered.
- Vortex-shedding milestone headline now "met"; NACA 0012 headline still "not met" (F-043 partial) though F-868 is done.
- FAN-01 LDA datum settled by the v6 description (x = 90 mm from the upstream hub face); no LDA uncertainty stated.
- Dependents updated: roadmap-quality-docs-and-validation (Synthesis), f-item, roadmap, verification-vs-validation.

## [2026-11-22] lint | catch-up complete, stale report empty

- Roadmap area pages regenerated by the lead from an export of origin/main 5b96a1f8 (`RCFD_INPUT_DIR`).
- [[stale-report]]: 0 changed sources, 0 new ADRs or sections, roadmap current. Three false positives fixed in `tools/stale.py` (directory origins, sections with a page at a newer commit, roadmap compared against [[doc-roadmap-json]]'s commit).
- `tools/search.py`: 127.0.0.1 instead of localhost cut each Ollama call from 21 s to 0.06 s on Windows; a search now takes about 2 s.
- [[overview]] "Where it stands" revised to 5b96a1f8; ADR 0762 Q4 answered; no maintainer questions left open in ADRs 0762-0766.

## [2026-11-22] lint | judgement pass on related-candidates (lint-related-1)

- `## [2026-11-22] lint | related-candidates judgement pass (lint-related-1)`
- 20 link pairs added with reasons (17 from the report, 3 from the re-run report); 4 `builds_on` added (mesh-generators, mesh-quality ← mesh-generation-basics; f-126 ← frozen-rotor-and-mixing-plane; rcfd-turb ← turbulence).
- 25 concept pairs judged: 23 distinct, 2 overlapping in their rcfd bullets (dynamic-mesh / mesh-motion-smoothing; partitioned-fluid-structure-interaction / strong-fsi-coupling), 0 duplicates.
- 30 no-shared-source pairs compared: no contradictions.
- lint: 0 broken links, 0 orphans; report regenerated (41 missing links, 28 no-shared-source pairs).

## [2026-11-22] schema | merged to local main; raw PDFs in Git LFS

- Maintainer decisions 2026-11-22: overlapping "How rcfd uses it" sections of [[mesh-motion-smoothing]] and [[partitioned-fluid-structure-interaction]] trimmed to cross-references (facts checked present on [[dynamic-mesh]], [[strong-fsi-coupling]], [[cosimulation-protocol]]); `wiki/raw/**/*.pdf` in Git LFS (branch history migrated; backup branch `wiki-ingest-pre-lfs`); the Smart Connections cache `.smart-env/` ignored and purged from the branch history; branch `wiki-ingest` merged into local main (8e4490a1), not pushed.
- From now on the steady-state rule in `CLAUDE.md` applies: each merge to main runs `/wiki-ingest`.

## [2026-11-22] ingest | F-886 entered (loop merge)

- Roadmap item F-886 (sources read for the Schnerr-Sauer model of ADR 0056, the effectiveness-NTU relations of ADR 0039 and the GCI of ADR 0762) entered on main (8ee32b1c) on the maintainer's answer to the wiki's citation question.
- Updated [[doc-roadmap-json]], [[doc-roadmap-overview]], [[doc-changelog]] (origin_commit 8ee32b1c); roadmap area pages regenerated ([[roadmap-quality-docs-and-validation]] 66 items).

## [2026-11-23] ingest | ADRs 0767 to 0785 and 11 changed docs at 09647baa (stale)

- Created: [[doc-reference-data-f883-fan01-wall-pressure]].
- Sources re-read: [[doc-changelog]], [[doc-mcp-tools]], [[doc-milestones-json]], [[doc-reference-data]], [[doc-roadmap-json]], [[doc-roadmap-overview]], [[doc-solid-case-file]], [[doc-structural-solver]], [[doc-test-process]], [[doc-udf-abi]], [[doc-validation-data]] (origin_commit 09647baa).
- Threads: [[adr-thread-fan01-design-point]] (0767 to 0769), [[adr-thread-simulation-milestones-validation]] (0770 to 0772, 0775, 0779), [[adr-thread-daily-gate-and-edit-lock]] (0773), [[adr-thread-mcp-tools]] (0774), [[adr-thread-process-measures-and-roadmap-form]] (0776), [[adr-thread-structural-beam-warping]] (0778), [[adr-thread-structural-case-file-and-fan-blade]] (0780, 0785), [[adr-thread-early-workflow-and-partials]] (0782).
- Roadmap area pages regenerated; 29 entity and concept pages updated; [[overview]] revised (counts, ten milestones, NACA 0012, cylinder, FAN-01, structural).
- Contradictions: ADR 0768 against ADR 0769 on which side of the measured plane holds the missing pressure rise; ADR 0771's proposal names its follow-up F-888, a number `docs/roadmap.json` gives to the Studio quick-run item (the follow-up is not entered; its number is assigned when the maintainer answers).
- Not ingested: the registrations of F-861, F-852, F-451 and F-339 (not on main); `docs/process/lead-process.md` at 18475a78.
- Catch-up done by a subagent on the lead's instruction; index, log and overview by the lead (schema, "Steady-state ingest").

## [2026-11-23] ingest | lead-process 18475a78 and the wiki merge 8732f2ae (loop merge)

- The wiki reached main at 8732f2ae (merge 7dbf459a of `wiki-ingest-1123`; the 14 raw PDFs uploaded to Git LFS after the maintainer raised the budget).
- Sources re-read: [[doc-process-lead-process]] (the lead runs `/wiki-ingest` after each merge, the maintainer's option (a)), [[doc-changelog]], [[doc-roadmap-json]], [[doc-roadmap-overview]] (795 items, 403/299/93, 69 %), origin_commit 8732f2ae.
- Updated: [[lead]], [[overview]].
- Contradiction: the schema's "Steady-state ingest" lets loop subagents draft wiki edits; the lead process of 2026-11-23 says agents do not edit the wiki (noted on [[doc-process-lead-process]]; the schema is the maintainer's to align).

## [2026-11-23] ingest | F-888, ADR 0786 (loop merge)

- Thread: [[adr-thread-studio-electron]] (ADR 0786 row, current state, the three follow-ups under open questions).
- Roadmap area pages regenerated at 930153a4 ([[roadmap-studio-desktop-app]]: F-888 done, 41 / 12 / 6).
- Sources re-read: [[doc-changelog]], [[doc-roadmap-json]], [[doc-roadmap-overview]] (795 items, 404 / 299 / 92, 70 %), origin_commit 930153a4; [[overview]] revised.
- Not ingested: F-861 (ADR 0777), merge parked, `npm test` failed in each of three push runs on Studio tests outside it.

## [2026-11-24] ingest | F-861, F-852, F-451, F-890, F-891, F-892 (ADRs 0777, 0781, 0783, 0787, 0788, 0789) (loop merge)

- Threads: [[adr-thread-studio-electron]] (0781, 0787, 0788, 0789), [[adr-thread-process-measures-and-roadmap-form]] (0777), [[adr-thread-acoustic-wave-solver]] (0783).
- Sources re-read at 709e302e: [[doc-acoustics]], [[doc-changelog]], [[doc-roadmap-json]], [[doc-roadmap-overview]], [[doc-studio-coverage]]; the 15 roadmap area pages regenerated.
- Updated: [[aeroacoustics]], [[rcfd-cli]], [[duct-acoustic-modes]], [[process-report]], [[test-to-adr-index]], [[studio]], [[studio-guardrails]], [[roadmap]], [[f-item]], [[lead]], [[overview]] (798 items, 409 / 300 / 89, 70 %).
- Contradiction: ADR 0781 traces the failures of `data-routes.spec.ts:94` and `data.spec.ts:73` to a stale `f447_bench` binary; ADR 0789 reports them in every run without a cause (callout on [[adr-thread-studio-electron]]).
- Not ingested: F-339 (ADR 0784), not on main; the registration bodies of the six ADRs were read by their headers, designs, decision rules, results and the lead's readings, not line by line.
- Done by a subagent on the lead's instruction; index, log and overview by the lead.

## [2026-11-24] ingest | F-339, ADR 0784 (loop merge)

- Thread: [[adr-thread-mcp-tools]] (ADR 0784 row, current state, open question 1).
- Sources re-read at 975beadb: [[doc-mcp-tools]], [[doc-design-loop]], [[doc-studio-coverage]], [[doc-changelog]], [[doc-roadmap-json]], [[doc-roadmap-overview]]; roadmap area pages regenerated; [[overview]] revised (798 items, 409 / 301 / 88).
- The first additive golden edit by the lead, after a reader's report (ADR 0784).

## [2026-11-24] ingest | F-893, ADR 0790 (loop merge)

- Thread: [[adr-thread-studio-electron]] (ADR 0790 row, current state, key numbers; two open items struck as covered).
- Sources re-read at 2514444c: [[doc-roadmap-json]], [[doc-roadmap-overview]]; roadmap area pages regenerated; [[overview]] revised (799 items, 410 / 301 / 88).

## [2026-11-25] ingest | ADR 0784, the maintainer's answer on open question 1

- Thread: [[adr-thread-mcp-tools]] (open question 1 closed: MCP tools only); roadmap area pages regenerated at a903916c (F-339's gap).

## [2026-11-25] ingest | F-339, ADR 0791 (loop merge)

- Thread: [[adr-thread-mcp-tools]] (ADR 0791 row, current state, a contradiction between `docs/mcp-tools.md` and K1, the open follow-ups).
- Sources re-read at a1fdeb8c: [[doc-mcp-tools]], [[doc-design-loop]], [[doc-roadmap-json]]; roadmap area pages regenerated (counts unchanged).

## [2026-11-25] ingest | F-894, ADR 0792 (loop merge)

- Thread: [[adr-thread-mcp-tools]] (ADR 0792 row, current state, the contradiction of K1 resolved, F-339 done).
- Sources re-read at d2cc5641: [[doc-mcp-tools]], [[doc-design-loop]], [[doc-roadmap-json]], [[doc-roadmap-overview]]; roadmap area pages regenerated; [[overview]] revised (800 items, 412 / 300 / 88).

## [2026-11-25] ingest | docs/process/lead-process.md (the /goal line)

- Source re-read at 1f9c0da9: [[doc-process-lead-process]] ("Issuing" 4: the brief's goal and the start with `claude -p`).

## [2026-11-25] ingest | F-895, ADR 0793 (loop merge)

- Thread: [[adr-thread-mcp-tools]] (ADR 0793 row, current state, finding 7 closed, finding 4 open).
- Sources re-read at 21e04d2e: [[doc-mcp-tools]], [[doc-roadmap-json]], [[doc-roadmap-overview]]; roadmap area pages regenerated; [[overview]] revised (801 items, 413 / 300 / 88).

## [2026-11-25] ingest | the lead's readings of F-270, F-272, F-273, F-275, F-287, F-288, F-465 (loop merge)

- Threads: [[adr-thread-workspace-layer]] (five items done, F-273's gap), [[adr-thread-structural-fsi-coupling]] (F-465 done).
- Sources re-read at 82985b47: [[doc-roadmap-json]], [[doc-roadmap-overview]]; roadmap area pages regenerated; [[overview]] revised (801 items, 419 / 294 / 88).

## [2026-11-25] ingest | F-886, ADR 0796 (loop merge)

- Thread: [[adr-thread-vof-multiphase-particles]] (ADR 0796 row, sources read). Concepts: [[cavitation-and-mass-transfer-models]], [[heat-exchanger-effectiveness-ntu]], [[gci-richardson]].
- Sources re-read at 3b8f12c4: [[doc-reference-data-wave29b-cavitation]], [[doc-reference-data-wave23a-mhd-heat-exchanger]], [[doc-reference-data-f870-fan01-design-point]], [[doc-roadmap-json]], [[doc-roadmap-overview]]; [[overview]] revised (801 items, 420 / 294 / 87).
- Open for the maintainer: whether the wiki keeps its copy of Folden and Aschmoneit (ADR 0796, question 3: arXiv names CC BY 4.0, the PDF's first page personal use only).

## [2026-11-25] ingest | F-889, ADR 0797 (loop merge)

- Thread: [[adr-thread-structural-case-file-and-fan-blade]] (ADR 0797 row, F-889 done).
- Sources re-read at 045708b9: [[doc-solid-case-file]], [[doc-roadmap-json]], [[doc-roadmap-overview]]; [[overview]] revised (801 items, 421 / 294 / 86).

## [2026-12-22] ingest | December slice: moving meshes, mesh recipes, case checking, the fan (d9f1af34a)

- New threads: [[adr-thread-sliding-sst-bdf2-deforming-walls]], [[adr-thread-solved-motion-and-connectors]], [[adr-thread-moving-wall-loads-and-aerodamping]], [[adr-thread-mesh-recipes-and-build-mesh]], [[adr-thread-mesh-file-readers]], [[adr-thread-validate-case-diagnostics]], [[adr-thread-turbomachinery-interfaces-and-blade-passages]].
- Threads extended: [[adr-thread-sliding-mesh-rotor-stator]], [[adr-thread-layering-remeshing-ale]], [[adr-thread-overset]], [[adr-thread-fan01-design-point]], [[adr-thread-mcp-tools]], [[adr-thread-structural-case-file-and-fan-blade]].
- Sources re-read: [[doc-dynamic-mesh]], [[doc-mcp-tools]] (project tools), [[doc-mesh-import]], [[doc-fan-project-breakdown]] (unchanged), [[doc-roadmap-json]]. The roadmap area pages are regenerated.
- Contradictions recorded with a callout: remeshing and overset "not in the tree" ([[doc-dynamic-mesh]]); who writes `.rcfdmesh` ([[doc-mesh-import]]); tool descriptions behind the tools ([[adr-thread-mesh-recipes-and-build-mesh]], [[adr-thread-validate-case-diagnostics]]); roadmap gaps older than the ADRs ([[doc-roadmap-json]]); the fan plan's status tables ([[doc-fan-project-breakdown]]); F-126 and F-1193 ([[adr-thread-turbomachinery-interfaces-and-blade-passages]]).
- Not ingested: the backlog in [[ingest-plan]].

## [2026-12-22] ingest | December slice 2: user documents, the solid case file, structural entry points (d9f1af34a)

- New threads: [[adr-thread-solid-case-analyses-and-materials]], [[adr-thread-solid-case-regions-and-shells]]. New section page: [[doc-case-schema-motions-connectors]]. Twenty new pages of `docs/reference-data.md` sections, copied by a script, listed on [[doc-reference-data]].
- Threads extended with a section "December 2026": [[adr-thread-structural-beams-shells]], [[adr-thread-structural-dynamics-harmonic]], [[adr-thread-structural-modal-buckling-cyclic]], [[adr-thread-structural-fatigue-and-radiated-sound]], [[adr-thread-structural-materials-nonlinear]]; and [[adr-thread-structural-case-file-and-fan-blade]] with the entry points.
- Sources: [[doc-readme]], [[doc-studio-coverage]], [[doc-solid-case-file]] and [[doc-roadmap-overview]] re-read whole; of the others (case schema, structural solver, interchange formats, co-simulation, Python, mesh quality, reactors, acoustics, guardrails, design, changelog, tests, example projects, agent rules, lead process, briefs) the difference since the last reading, in full. Each page says so on its Origin line.
- How the ADRs were read is on each thread: 1270, 1271, 1278, 1279, 1280, 1282, 1287, 1288 and 1293 in full, 1284 and 1285 nearly so, 0873 without its results addendum, the rest by digest.
- Contradictions recorded: README lines 24, 29, 66 and 123 and its milestone table ([[doc-readme]]); `docs/roadmap-overview.md` line 105 ([[doc-roadmap-overview]]); `docs/structural-solver.md` lines 36 and 306 ([[doc-structural-solver]]); sliding on a named pair ([[doc-case-schema-mesh-generators]]); chunked HDF5 data ([[doc-interchange-formats]]).
- Not ingested: the backlog in [[ingest-plan]].

## [2026-12-22] ingest | December slice 3: feature registry, Studio canvas, structural re-runs, turbulence and validation (d9f1af34a)

- New threads: [[adr-thread-feature-registry]], [[adr-thread-studio-canvas]], [[adr-thread-studio-reliability]], [[adr-thread-structural-partials-rerun]], [[adr-thread-validation-turbulence-december]].
- Nine threads brought up to the answers of 2026-11-25: [[adr-thread-daily-gate-and-edit-lock]], [[adr-thread-early-physics-models]], [[adr-thread-early-workflow-and-partials]], [[adr-thread-fan01-rotating-solve]], [[adr-thread-mcp-tools]], [[adr-thread-process-measures-and-roadmap-form]], [[adr-thread-simulation-milestones-validation]], [[adr-thread-studio-electron]], [[adr-thread-vof-multiphase-particles]].
- Status corrected on the structural threads and six concept pages: 73 table rows name the ADR that closed the item. On [[adr-thread-solid-case-analyses-and-materials]] the lost output list is said to be corrected in the batch that lands next.
- Repaired: formulas broken by control characters on four pages.
- How read: ADRs 0803, 0825, 1024, 1125, 1166, 1167, 1182 and 1184 in full, the design section of 0947 and the end of 1289 in full, the additions of 2026-11-25 in full; the rest by digest, and those pages give no numbers from them.
- Contradictions recorded: the count of missed points in ADR 1182 against its gap text ([[adr-thread-validation-turbulence-december]]); the roadmap gap of F-1164 against ADR 1289 ([[adr-thread-studio-reliability]]); the copy that ADR 0796 removes is still in `raw/` ([[adr-thread-vof-multiphase-particles]]).
- Not ingested: the backlog in [[ingest-plan]].

## [2026-12-22] lint | copy of Folden and Aschmoneit (2023) removed

- `raw/` file removed by the maintainer's answer of 2026-11-25 (ADR 0796, answer 3): the arXiv page and the PDF's first page do not agree on the licence. The citation stays on [[ref-folden-aschmoneit-2023-cavitation-models]].

## [2026-12-22] ingest | December slice 4: speed, CGNS and HDF5, new physics records, left-overs, two second readings (d9f1af34a)

- New threads: [[adr-thread-speed]], [[adr-thread-cgns-and-hdf5]], [[adr-thread-bubble-column-and-venturi]], [[adr-thread-combustion-references]], [[adr-thread-engine-milestone]], [[adr-thread-harmonic-balance-and-flutter-plan]], [[adr-thread-python-module-and-fmu]].
- Threads extended: [[adr-thread-mesh-file-readers]] (eleven earlier runs), and one or two ADRs each on [[adr-thread-workspace-layer]], [[adr-thread-studio-electron]], [[adr-thread-structural-dynamics-harmonic]], [[adr-thread-structural-rotordynamics]], [[adr-thread-structural-modal-buckling-cyclic]], [[adr-thread-coupled-periodic-faces]], [[adr-thread-design-hypothesis-record]], [[adr-thread-immersed-solid]], [[adr-thread-acoustic-wave-solver]], [[adr-thread-sliding-mesh-rotor-stator]], [[adr-thread-overset]].
- Read in full and given their numbers: [[adr-thread-structural-partials-rerun]] (66 ADRs, by four reading agents, each number checked against the ADR text by a script) and [[adr-thread-feature-registry]] (11 ADRs).
- How read: of the other ADRs the result sections, amendments and addenda in full, the designs by digest; the exceptions are on each thread.
- Contradictions recorded: the numbers F-1209 to F-1211 in the gap of F-054 ([[adr-thread-combustion-references]]); the gap of F-014 against ADRs 1210 and 1239 ([[adr-thread-cgns-and-hdf5]]); roadmap notes of F-555 and F-419 and ten merge notes on mutations against the ADRs ([[adr-thread-structural-partials-rerun]]).
- Corrected: on [[adr-thread-feature-registry]], `switch_restore` is a function, not a field.
- Not ingested: the backlog in [[ingest-plan]].

## [2026-12-22] ingest | December slice 5: gate, tests and process; second readings of the two Studio threads (d9f1af34a)

- New threads: [[adr-thread-gate-selection-and-run-time]], [[adr-thread-merge-scripts-and-pull-request-check]], [[adr-thread-linux-against-windows-results]], [[adr-thread-studio-ci-job]], [[adr-thread-flaky-tests-and-red-gates]]. They hold the last 46 ADRs that no page linked to.
- Read in full and given their numbers: [[adr-thread-studio-canvas]] (48 ADRs) and [[adr-thread-studio-reliability]] (15 ADRs). Both gained a section on what each ADR found.
- Brought up to date: [[gate]], [[push-main]], [[process-ledger]], [[process-report]], [[edit-lock]], [[mutation-testing]], [[overview]], and [[adr-thread-daily-gate-and-edit-lock]] (F-736, F-764 and F-858 now partial, F-968 done). Links added on five more threads.
- How read: every ADR of the seven threads in full, by reading agents, with amendments and addenda; a script compared the numbers with the ADR texts. The run logs the ADRs cite were opened only where a page says so.
- Corrected on [[adr-thread-studio-canvas]]: the retirement of G19 and the new G23 are the lead's decisions in ADR 0803, not answers of the maintainer; two questions are open with the maintainer (ADRs 1056 and 1057), where the page had said none; F-981 is partial because of a failed test, not because of the case editor.
- Corrected on [[adr-thread-studio-reliability]]: the three popover items have three causes, not one; no measurement shows that the plain write cures the refused replace of F-998; ADRs 0835 and 0853 end as partial, and done is the lead's decision.
- Contradictions recorded: about 45, most of them a roadmap gap, note or acceptance that is older than the ADR; each stands on its thread as a callout.
- A "How read" line added to 41 threads of November that had none. It says that the depth of that reading is not recorded.
- [[ingest-plan]]: nothing is left of the backlog of December.
